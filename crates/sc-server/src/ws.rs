//! WebSocket-Protokoll zwischen Panel und Server.
//!
//! Panel → Server: `{"t":"down","layout":"standard","button":"gear"}` und `{"t":"up",…}`.
//! Server → Panel: `{"t":"error","message":"…"}` bei Problemen.
//!
//! Das Panel schickt nur Knopf-IDs, keine Tasten. Der Server entscheidet anhand der
//! Layout-Datei, welche Taste gedrückt wird. So kann ein Gerät im WLAN nur Knöpfe auslösen,
//! die im Layout stehen.

use crate::AppState;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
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
enum ServerMsg {
    Error { message: String },
}

pub async fn handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> Response {
    // Der Schlüssel wurde vorher geprüft. Wir merken ihn uns, damit die Verbindung endet,
    // sobald der Schlüssel erneuert wird.
    let token = state.token.get();
    ws.max_message_size(16 * 1024).on_upgrade(move |socket| session(socket, state, token))
}

async fn session(mut socket: WebSocket, state: Arc<AppState>, token: String) {
    // Knöpfe im Modus „hold“, die dieses Gerät gerade gedrückt hält.
    let mut held: HashMap<(String, String), Button> = HashMap::new();
    while let Some(Ok(msg)) = socket.recv().await {
        if !state.token.matches(&token) {
            let _ = socket.send(Message::Close(None)).await;
            break;
        }
        let Message::Text(text) = msg else { continue };
        let reply = match serde_json::from_str::<ClientMsg>(&text) {
            Ok(m) => handle(&state, m, &mut held).err(),
            Err(e) => Some(format!("Unbekannte Nachricht: {e}")),
        };
        if let Some(message) = reply {
            let json = serde_json::to_string(&ServerMsg::Error { message }).unwrap_or_default();
            if socket.send(Message::Text(json.into())).await.is_err() {
                break;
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
            match b.mode {
                PressMode::Tap => spawn_press(state, b, TAP_MS),
                PressMode::Long => {
                    let ms = b.hold_ms;
                    spawn_press(state, b, ms)
                }
                PressMode::Hold => {
                    let key = (layout, button);
                    if !held.contains_key(&key) {
                        combo_down(state.backend.as_ref(), &b.key).map_err(|e| e.to_string())?;
                        held.insert(key, b);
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
    l.button(button).cloned().ok_or_else(|| format!("Knopf {button:?} nicht gefunden"))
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
