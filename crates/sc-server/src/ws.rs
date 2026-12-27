//! WebSocket-Protokoll zwischen Panel und Server.
//!
//! Panel → Server: `{"t":"down","layout":"standard","button":"gear"}` und `{"t":"up",…}`.
//! Server → Panel: `{"t":"error","message":"…"}` bei Problemen und
//! `{"t":"game", …}` mit dem Spielgeschehen aus der Game.log (Schiff, Ereignisse, Statistik,
//! siehe [`crate::gamelog::GameState`]). `{"t":"sdk", …}` ist der echte Zustand aus der offiziellen
//! Telemetrie (siehe [`crate::sdk::Live`]). Gleich nach dem Verbinden kommt einmal der aktuelle Stand.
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
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// Wie lange eine Taste bei einem kurzen Tipp gehalten wird.
/// Manche Spiele übersehen Tastendrücke, die kürzer als ein Frame sind.
pub const TAP_MS: u64 = 60;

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
    /// Layouts oder aktives Layout haben sich geändert: Geräte laden neu. `build` ist der Stand der
    /// Oberfläche: Ändert er sich, läuft auf dem Gerät noch eine alte Seite.
    Layouts { rev: u64, active: Option<String>, build: &'static str },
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
    let mut live = crate::sdk::Live::from(&*sdk.borrow_and_update());
    if !read_only && socket.send(json(&ServerMsg::Sdk(&live))).await.is_err() {
        return;
    }
    let token_ok = |state: &AppState| {
        if read_only { state.overlay_token.matches(&token) } else { state.token.matches(&token) }
    };
    loop {
        tokio::select! {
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
                    Ok(m) => handle(&state, m, &mut held).err(),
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
            changed = sdk.changed(), if !read_only => {
                if changed.is_err() || !token_ok(&state) {
                    let _ = socket.send(Message::Close(None)).await;
                    break;
                }
                let new = crate::sdk::Live::from(&*sdk.borrow_and_update());
                if new == live {
                    continue;
                }
                live = new;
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
) -> Result<(), String> {
    match msg {
        ClientMsg::Down { layout, button } => {
            let b = find_button(state, &layout, &button)?;
            if !b.then.is_empty() {
                spawn_macro(state, layout, button, b);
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

fn spawn_press(state: &Arc<AppState>, button: Button, ms: u64) {
    let state = state.clone();
    tokio::spawn(async move {
        let backend = state.backend.as_ref();
        if let Err(e) = combo_down(backend, &button.key) {
            tracing::error!(error = %e, "Taste konnte nicht gesendet werden");
        }
        tokio::time::sleep(Duration::from_millis(ms)).await;
        if let Err(e) = combo_up(backend, &button.key) {
            tracing::error!(error = %e, "Taste konnte nicht losgelassen werden");
        }
    });
}

/// Makro: erste Taste wie eingestellt, dann die weiteren Schritte mit ihren Pausen.
/// Läuft dasselbe Makro schon, wird der zweite Druck ignoriert.
fn spawn_macro(state: &Arc<AppState>, layout: String, button: String, b: Button) {
    let key = (layout, button);
    if !state.running_macros.lock().unwrap().insert(key.clone()) {
        return;
    }
    let state = state.clone();
    tokio::spawn(async move {
        let backend = state.backend.as_ref();
        let press = |combo: &sc_core::KeyCombo, ms: u64| {
            let combo = combo.clone();
            async move {
                if let Err(e) = combo_down(backend, &combo) {
                    tracing::error!(error = %e, "Taste konnte nicht gesendet werden");
                }
                tokio::time::sleep(Duration::from_millis(ms)).await;
                let _ = combo_up(backend, &combo);
            }
        };
        let first_ms = if b.mode == PressMode::Long { b.hold_ms } else { TAP_MS };
        press(&b.key, first_ms).await;
        for step in &b.then {
            tokio::time::sleep(Duration::from_millis(step.delay_ms)).await;
            press(&step.key, step.hold_ms.unwrap_or(TAP_MS).max(TAP_MS)).await;
        }
        state.running_macros.lock().unwrap().remove(&key);
    });
}
