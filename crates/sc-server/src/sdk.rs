//! Verbindung zur offiziellen Telemetrie-Schnittstelle des Spiels: einrichten und Stand zeigen.
//!
//! Nur vom PC selbst aus erreichbar. Handy und Tablet können die Passphrase weder setzen noch
//! löschen, und zurückgegeben wird sie nie.

use crate::AppState;
use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use sc_telemetry::{Client, Mode, Outcome, Passphrase, PassphraseFile, Readings, Ship, State as SdkState, Status, Switches};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use sc_core::{Button, PressMode};
use std::sync::Arc;
use tokio::sync::watch;

pub struct Sdk {
    client: Client,
    file: PassphraseFile,
}

impl Sdk {
    /// Verbindet sofort, wenn schon eine Passphrase gespeichert ist. Sonst passiert nichts.
    pub fn start(data_dir: &Path, port: u16) -> Self {
        let file = PassphraseFile::new(data_dir.join("sdk-passphrase.bin"));
        let client = Client::spawn(port, file.load());
        Sdk { client, file }
    }

    pub(crate) fn watch(&self) -> watch::Receiver<SdkState> {
        self.client.state()
    }

    /// Geht dieser Knopf direkt über das Spiel statt über eine Taste? Dann mit welcher Haltezeit?
    pub(crate) fn direct(&self, b: &Button) -> Option<(String, Option<u64>)> {
        // „Gedrückt halten“ geht nur mit der Taste: Das Spiel will die Dauer schon vorher wissen.
        if b.mode == PressMode::Hold {
            return None;
        }
        self.offered(b.action.as_deref(), (b.mode == PressMode::Long).then_some(b.hold_ms))
    }

    /// Nimmt das Spiel diese Aktion gerade direkt an? Dann mit welcher Haltezeit?
    pub(crate) fn offered(&self, action: Option<&str>, hold_ms: Option<u64>) -> Option<(String, Option<u64>)> {
        let name = action?;
        let state = self.client.state();
        let state = state.borrow();
        let action = state.offers(name)?;
        Some((name.to_string(), hold_ms.filter(|_| action.holdable)))
    }

    pub(crate) async fn trigger(&self, action: &str, hold_ms: Option<u64>) -> Outcome {
        self.client.trigger(action, hold_ms).await
    }

    fn status(&self) -> SdkStatus {
        let state = self.client.state();
        let state = state.borrow();
        SdkStatus {
            status: state.status,
            configured: self.client.configured(),
            in_game: state.in_game,
            ship: state.ship.clone(),
            actions: state.actions.len(),
            actions_blocked: state.actions_blocked,
        }
    }
}

/// Was die Geräte vom echten Zustand anzeigen. Nur Anzeige: Daraus wird nie ein Tastendruck.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Live {
    /// Verbunden. Sonst sind alle Angaben leer, und es gilt wieder die Game.log.
    live: bool,
    /// Das Spiel schickt gerade nichts Neues, die Werte sind also alt.
    stale: bool,
    ship: Option<Ship>,
    mode: Option<Mode>,
    switches: Switches,
    readings: Readings,
}

impl From<&SdkState> for Live {
    fn from(s: &SdkState) -> Self {
        Live {
            live: matches!(s.status, Status::Connected | Status::Stale),
            stale: s.status == Status::Stale,
            ship: s.ship.clone(),
            mode: s.mode,
            switches: s.switches.clone(),
            readings: s.readings.clone(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SdkStatus {
    status: Status,
    /// Eine Passphrase ist hinterlegt.
    configured: bool,
    in_game: bool,
    ship: Option<Ship>,
    /// Zahl der Aktionen, die das Spiel annimmt.
    actions: usize,
    /// Das Spiel nimmt gerade keine Aktionen an, Tasten springen ein.
    actions_blocked: bool,
}

pub(crate) fn from_this_pc(ip: IpAddr) -> bool {
    ip.to_canonical().is_loopback()
}

fn pc_only() -> Response {
    (StatusCode::FORBIDDEN, "Nur am PC möglich").into_response()
}

pub(crate) async fn get(State(state): State<Arc<AppState>>, ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Response {
    if !from_this_pc(peer.ip()) {
        return pc_only();
    }
    Json(state.sdk.status()).into_response()
}

#[derive(Serialize)]
struct Offered {
    name: String,
    category: String,
}

/// Aktionen, die das laufende Spiel direkt annimmt, für den Baukasten. Ohne Verbindung leer.
pub(crate) async fn actions(State(state): State<Arc<AppState>>, ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Response {
    if !from_this_pc(peer.ip()) {
        return pc_only();
    }
    let sdk = state.sdk.watch();
    let list: Vec<Offered> = sdk.borrow().actions.iter().map(|a| Offered { name: a.name.clone(), category: a.category.clone() }).collect();
    Json(list).into_response()
}

#[derive(Deserialize)]
pub(crate) struct SetPassphrase {
    passphrase: Option<String>,
}

/// Passphrase speichern und verbinden (`null` = trennen und löschen).
pub(crate) async fn put(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Json(req): Json<SetPassphrase>,
) -> Response {
    if !from_this_pc(peer.ip()) {
        return pc_only();
    }
    let passphrase = match req.passphrase.as_deref().map(Passphrase::parse).transpose() {
        Ok(p) => p,
        Err(e) => return (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    };
    let stored = match &passphrase {
        Some(p) => state.sdk.file.save(p),
        None => state.sdk.file.delete(),
    };
    if let Err(e) = stored {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    tracing::info!(connect = passphrase.is_some(), "SDK-Verbindung geändert");
    // Die Verbindung wechselt gleich im Hintergrund. Hier schon den neuen Stand melden, nicht den alten.
    let configured = passphrase.is_some();
    let status = if configured { Status::Connecting } else { Status::Off };
    state.sdk.client.set_passphrase(passphrase);
    Json(SdkStatus { status, configured, in_game: false, ship: None, actions: 0, actions_blocked: false }).into_response()
}
