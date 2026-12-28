//! WebSocket-Protokoll zwischen Panel und Server.
//!
//! Panel → Server: `{"t":"down","layout":"standard","button":"gear"}` und `{"t":"up",…}`.
//! Server → Panel: `{"t":"error","message":"…"}` bei Problemen und
//! `{"t":"game", …}` mit dem Spielgeschehen aus der Game.log (Schiff, Ereignisse, Statistik,
//! siehe [`crate::gamelog::GameState`]). `{"t":"sdk", …}` ist der echte Zustand aus der offiziellen
//! Telemetrie (siehe [`crate::sdk::Live`]). Gleich nach dem Verbinden kommt einmal der aktuelle Stand.
//!
//! Nimmt das Spiel die Aktion eines Knopfs direkt an, geht sie dorthin, sonst wird die Taste gedrückt.
//! `{"t":"refused","reason":"…"}` heißt, dass ein Knopfdruck nichts bewirkt hat.
//!
//! Mit dem Overlay-Schlüssel ist die Verbindung nur zum Mitlesen: Knopfdrücke werden ignoriert, und
//! Daten der offiziellen Telemetrie kommen dort nicht an, weil das Overlay im Stream zu sehen ist.
//!
//! Das Panel schickt nur Knopf-IDs, keine Tasten. Der Server entscheidet anhand der
//! Layout-Datei, welche Taste gedrückt wird. So kann ein Gerät im WLAN nur Knöpfe auslösen,
//! die im Layout stehen.

use crate::AppState;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::Extension;
use axum::response::Response;
use sc_core::input::{combo_down, combo_up};
use sc_core::{Button, PressMode};
use sc_telemetry::Outcome;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// Wie lange eine Taste bei einem kurzen Tipp gehalten wird.
/// Manche Spiele übersehen Tastendrücke, die kürzer als ein Frame sind.
pub const TAP_MS: u64 = 60;

const LIVE_PAUSE: Duration = Duration::from_millis(100);

#[derive(Debug, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum ClientMsg {
    Down { layout: String, button: String },
    Up { layout: String, button: String },
}

#[derive(Debug, Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum ServerMsg<'a> {
    Error { message: String },
    Game(&'a crate::gamelog::GameState),
    Sdk(&'a crate::sdk::Live),
    Refused { reason: Refusal },
    /// Layouts oder aktives Layout haben sich geändert: Geräte laden neu. `build` ist der Stand der
    /// Oberfläche: Ändert er sich, läuft auf dem Gerät noch eine alte Seite.
    Layouts { rev: u64, active: Option<String>, build: &'static str },
}

/// Warum ein Knopfdruck nichts bewirkt hat. Das Gerät zeigt den Text in seiner Sprache.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Refusal {
    /// Das Spiel erlaubt die Aktion gerade nicht.
    NotNow,
    /// Das Spiel hat nicht geantwortet.
    Unclear,
    /// Für diese Aktion gibt es keine Taste, und das Spiel ist nicht verbunden oder bietet sie nicht an.
    NeedsGame,
}

fn json(msg: &ServerMsg) -> Message {
    Message::Text(serde_json::to_string(msg).unwrap_or_default().into())
}

/// Markiert eine Verbindung mit dem Overlay-Schlüssel: nur mitlesen.
#[derive(Clone, Copy)]
pub struct ReadOnly;

pub async fn handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    read_only: Option<Extension<ReadOnly>>,
) -> Response {
    // Der Schlüssel wurde vorher geprüft. Wir merken ihn uns, damit die Verbindung endet,
    // sobald der Schlüssel erneuert wird.
    let read_only = read_only.is_some();
    let token = if read_only { state.overlay_token.get() } else { state.token.get() };
    ws.max_message_size(16 * 1024).on_upgrade(move |socket| session(socket, state, token, read_only))
}

async fn session(mut socket: WebSocket, state: Arc<AppState>, token: String, read_only: bool) {
    // Knöpfe im Modus „hold“, die dieses Gerät gerade gedrückt hält.
    let mut held: HashMap<(String, String), Button> = HashMap::new();
    let mut game = state.game_state.clone();
    let mut game_alive = true;
    let mut rev = state.layouts_rev.subscribe();
    // Höchstens 40 Nachrichten am Stück, danach 20 pro Sekunde.
    let mut rate = crate::security::RateLimit::new(40, 20);
    let current = json(&ServerMsg::Game(&game.borrow_and_update()));
    if socket.send(current).await.is_err() {
        return;
    }
    let layouts_msg = |state: &AppState, rev: u64| json(&ServerMsg::Layouts { rev, active: state.active_id(), build: crate::web_build() });
    let first = *rev.borrow_and_update();
    if socket.send(layouts_msg(&state, first)).await.is_err() {
        return;
    }
    let mut sdk = state.sdk.watch();
    // Meldungen von Aktionen, die im Hintergrund laufen.
    let (refuse, mut refused) = tokio::sync::mpsc::channel::<Refusal>(8);
    let mut live = crate::sdk::Live::from(&*sdk.borrow_and_update());
    if !read_only && socket.send(json(&ServerMsg::Sdk(&live))).await.is_err() {
        return;
    }
    let token_ok = |state: &AppState| {
        if read_only { state.overlay_token.matches(&token) } else { state.token.matches(&token) }
    };
    // Messwerte ändern sich ständig: höchstens 10 Nachrichten pro Sekunde.
    let mut next_live = tokio::time::Instant::now();
    loop {
        tokio::select! {
            Some(reason) = refused.recv() => {
                if socket.send(json(&ServerMsg::Refused { reason })).await.is_err() {
                    break;
                }
            }
            msg = socket.recv() => {
                let Some(Ok(msg)) = msg else { break };
                if !token_ok(&state) {
                    let _ = socket.send(Message::Close(None)).await;
                    break;
                }
                let Message::Text(text) = msg else { continue };
                if read_only || !rate.allow() {
                    continue;
                }
                let reply = match serde_json::from_str::<ClientMsg>(&text) {
                    Ok(m) => handle(&state, m, &mut held, &refuse).err(),
                    Err(e) => Some(format!("Unbekannte Nachricht: {e}")),
                };
                if let Some(message) = reply {
                    if socket.send(json(&ServerMsg::Error { message })).await.is_err() {
                        break;
                    }
                }
            }
            changed = rev.changed() => {
                if changed.is_err() {
                    break;
                }
                let n = *rev.borrow_and_update();
                if socket.send(layouts_msg(&state, n)).await.is_err() {
                    break;
                }
            }
            changed = async { tokio::time::sleep_until(next_live).await; sdk.changed().await }, if !read_only => {
                if changed.is_err() || !token_ok(&state) {
                    let _ = socket.send(Message::Close(None)).await;
                    break;
                }
                let new = crate::sdk::Live::from(&*sdk.borrow_and_update());
                if new == live {
                    continue;
                }
                live = new;
                next_live = tokio::time::Instant::now() + LIVE_PAUSE;
                if socket.send(json(&ServerMsg::Sdk(&live))).await.is_err() {
                    break;
                }
            }
            changed = game.changed(), if game_alive => {
                if changed.is_err() {
                    // Keine Game.log-Auswertung aktiv.
                    game_alive = false;
                    continue;
                }
                if !token_ok(&state) {
                    let _ = socket.send(Message::Close(None)).await;
                    break;
                }
                let msg = json(&ServerMsg::Game(&game.borrow_and_update()));
                if socket.send(msg).await.is_err() {
                    break;
                }
            }
        }
    }
    // Verbindung weg (z. B. WLAN-Abbruch): alles loslassen, damit keine Taste hängen bleibt.
    for (_, button) in held.drain() {
        let _ = combo_up(state.backend.as_ref(), &button.key);
    }
}

fn handle(
    state: &Arc<AppState>,
    msg: ClientMsg,
    held: &mut HashMap<(String, String), Button>,
    refuse: &tokio::sync::mpsc::Sender<Refusal>,
) -> Result<(), String> {
    match msg {
        ClientMsg::Down { layout, button } => {
            let b = find_button(state, &layout, &button)?;
            if b.show.is_some() {
                return Ok(());
            }
            if !b.then.is_empty() {
                spawn_macro(state, layout, button, b, refuse.clone());
                return Ok(());
            }
            if let Some((action, hold)) = state.sdk.direct(&b) {
                spawn_direct(state, b, action, hold, refuse.clone());
                return Ok(());
            }
            if b.direct {
                let _ = refuse.try_send(Refusal::NeedsGame);
                return Ok(());
            }
            match b.mode {
                PressMode::Tap => spawn_press(state, b, TAP_MS),
                PressMode::Long => {
                    let ms = b.hold_ms;
                    spawn_press(state, b, ms)
                }
                PressMode::Hold => {
                    if let std::collections::hash_map::Entry::Vacant(e) = held.entry((layout, button)) {
                        combo_down(state.backend.as_ref(), &b.key).map_err(|e| e.to_string())?;
                        e.insert(b);
                    }
                }
            }
            Ok(())
        }
        ClientMsg::Up { layout, button } => {
            if let Some(b) = held.remove(&(layout, button)) {
                combo_up(state.backend.as_ref(), &b.key).map_err(|e| e.to_string())?;
            }
            Ok(())
        }
    }
}

fn find_button(state: &AppState, layout: &str, button: &str) -> Result<Button, String> {
    let layouts = state.layouts.read().unwrap();
    let l = layouts.get(layout).ok_or_else(|| format!("Layout {layout:?} nicht gefunden"))?;
    l.button(button).ok_or_else(|| format!("Knopf {button:?} nicht gefunden"))
}

/// Knopf direkt im Spiel auslösen. Die Taste springt nur ein, wenn sicher nichts passiert ist, sonst
/// würde ein Schalter zweimal umgelegt.
fn spawn_direct(state: &Arc<AppState>, b: Button, action: String, hold: Option<u64>, refuse: tokio::sync::mpsc::Sender<Refusal>) {
    let state = state.clone();
    tokio::spawn(async move {
        let ms = if b.mode == PressMode::Long { b.hold_ms } else { TAP_MS };
        let key = (!b.direct).then_some(&b.key);
        if let Err(reason) = act(&state, Some((action, hold)), key, ms).await {
            let _ = refuse.try_send(reason);
        }
    });
}

/// Eine Aktion auslösen: direkt, wenn das Spiel sie annimmt, sonst über die Taste.
/// `Err`: Es ist nichts passiert, oder es ist nicht sicher.
async fn act(state: &AppState, direct: Option<(String, Option<u64>)>, key: Option<&sc_core::KeyCombo>, ms: u64) -> Result<(), Refusal> {
    if let Some((action, hold)) = direct {
        match state.sdk.trigger(&action, hold).await {
            Outcome::Done => {
                // So lange hält das Spiel die Aktion. Der nächste Schritt eines Makros kommt danach.
                tokio::time::sleep(Duration::from_millis(hold.unwrap_or(0))).await;
                return Ok(());
            }
            Outcome::TooFast => return Ok(()),
            Outcome::NotNow => return Err(Refusal::NotNow),
            Outcome::Unclear => return Err(Refusal::Unclear),
            Outcome::UseKey => {}
        }
    }
    let key = key.ok_or(Refusal::NeedsGame)?;
    press(state, key, ms).await;
    Ok(())
}

async fn press(state: &AppState, key: &sc_core::KeyCombo, ms: u64) {
    let backend = state.backend.as_ref();
    if let Err(e) = combo_down(backend, key) {
        tracing::error!(error = %e, "Taste konnte nicht gesendet werden");
    }
    tokio::time::sleep(Duration::from_millis(ms)).await;
    if let Err(e) = combo_up(backend, key) {
        tracing::error!(error = %e, "Taste konnte nicht losgelassen werden");
    }
}

fn spawn_press(state: &Arc<AppState>, button: Button, ms: u64) {
    let state = state.clone();
    tokio::spawn(async move { press(&state, &button.key, ms).await });
}

/// Makro: erster Schritt wie eingestellt, dann die weiteren mit ihren Pausen. Jeder Schritt geht
/// direkt über das Spiel, wenn es ihn annimmt, sonst über die Taste. Lehnt das Spiel einen Schritt
/// ab, endet das Makro dort. Läuft dasselbe Makro schon, wird der zweite Druck ignoriert.
fn spawn_macro(state: &Arc<AppState>, layout: String, button: String, b: Button, refuse: tokio::sync::mpsc::Sender<Refusal>) {
    let id = (layout, button);
    if !state.running_macros.lock().unwrap().insert(id.clone()) {
        return;
    }
    let state = state.clone();
    tokio::spawn(async move {
        if let Err(reason) = run_macro(&state, &b).await {
            let _ = refuse.try_send(reason);
        }
        state.running_macros.lock().unwrap().remove(&id);
    });
}

async fn run_macro(state: &AppState, b: &Button) -> Result<(), Refusal> {
    let first_ms = if b.mode == PressMode::Long { b.hold_ms } else { TAP_MS };
    act(state, state.sdk.direct(b), (!b.direct).then_some(&b.key), first_ms).await?;
    for step in &b.then {
        tokio::time::sleep(Duration::from_millis(step.delay_ms)).await;
        // Erst jetzt nachsehen: Die Verbindung kann in der Pause kommen oder gehen.
        let direct = state.sdk.offered(step.action.as_deref(), step.hold_ms);
        act(state, direct, Some(&step.key), step.hold_ms.unwrap_or(TAP_MS).max(TAP_MS)).await?;
    }
    Ok(())
}
