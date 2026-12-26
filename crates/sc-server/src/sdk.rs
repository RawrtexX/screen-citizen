//! Verbindung zur offiziellen Telemetrie-Schnittstelle des Spiels: einrichten und Stand zeigen.
//!
//! Nur vom PC selbst aus erreichbar. Handy und Tablet können die Passphrase weder setzen noch
//! löschen, und zurückgegeben wird sie nie.

use crate::AppState;
use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use sc_telemetry::{Client, Passphrase, PassphraseFile, Ship, Status};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::Arc;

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

    fn status(&self) -> SdkStatus {
        let state = self.client.state();
        let state = state.borrow();
        SdkStatus {
            status: state.status,
            configured: self.client.configured(),
            in_game: state.in_game,
            ship: state.ship.clone(),
            actions: state.actions.len(),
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
    Json(SdkStatus { status, configured, in_game: false, ship: None, actions: 0 }).into_response()
}
