//! Hält die Verbindung zum Spiel: verbinden, Zustand mitlesen, nach Abbrüchen neu versuchen.

use crate::messages::{Action, Empty, Frame, IN_GAME};
use crate::passphrase::Passphrase;
use crate::switches::{self, Mode, Switches};
use crate::rpc::game_telemetry_service_client::GameTelemetryServiceClient;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::{sleep, timeout};
use tonic::metadata::{Ascii, MetadataValue};
use tonic::transport::Endpoint;
use tonic::{Code, Request};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const CALL_TIMEOUT: Duration = Duration::from_secs(5);
/// Kommt so lange kein neues Bild, gilt die Anzeige als veraltet.
const STALE_AFTER: Duration = Duration::from_secs(5);
const RETRY_MIN: Duration = Duration::from_secs(2);
const RETRY_MAX: Duration = Duration::from_secs(15);
/// Nach falschen Passphrasen weist das Spiel bis zu eine Sekunde lang alles ab.
const REJECT_PAUSE: Duration = Duration::from_millis(1100);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    /// Nicht eingerichtet: keine Passphrase hinterlegt.
    #[default]
    Off,
    Connecting,
    /// Niemand antwortet: Spiel aus oder Telemetrie nicht eingeschaltet.
    Offline,
    /// Das Spiel antwortet, nimmt aber noch keine Anfragen an.
    NotReady,
    /// Falsche oder erneuerte Passphrase. Es wird erst mit einer neuen wieder versucht.
    Rejected,
    /// Auf dem Port antwortet etwas, das die Schnittstelle nicht kennt.
    Incompatible,
    Connected,
    /// Verbunden, aber das Spiel schickt gerade nichts Neues (z. B. beim Laden).
    Stale,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ship {
    pub name: String,
    pub class: String,
}

/// Was gerade über das Spiel bekannt ist. Ohne Verbindung sind alle Angaben leer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub status: Status,
    /// Spielwelt geladen (nicht Menü oder Ladebildschirm).
    pub in_game: bool,
    /// Schiff oder Fahrzeug, das man gerade steuert.
    pub ship: Option<Ship>,
    /// Betriebsart am Platz, soweit sie für die Anzeige zählt.
    pub mode: Option<Mode>,
    /// Echte Schalterstellungen, je Aktion des Spiels.
    pub switches: Switches,
    /// Aktionen, die das Spiel annimmt.
    pub actions: Arc<[Action]>,
}

/// Zugriff auf die laufende Verbindung. Wird er verworfen, endet sie.
pub struct Client {
    passphrase: watch::Sender<Option<Passphrase>>,
    state: watch::Receiver<State>,
}

impl Client {
    /// Startet die Verbindung im Hintergrund. Ziel ist immer dieser PC (127.0.0.1).
    pub fn spawn(port: u16, passphrase: Option<Passphrase>) -> Self {
        let (pass_tx, pass_rx) = watch::channel(passphrase);
        let (state_tx, state_rx) = watch::channel(State::default());
        tokio::spawn(run(port, pass_rx, state_tx));
        Client { passphrase: pass_tx, state: state_rx }
    }

    /// Neue Passphrase verwenden; `None` trennt die Verbindung.
    pub fn set_passphrase(&self, passphrase: Option<Passphrase>) {
        self.passphrase.send_replace(passphrase);
    }

    pub fn configured(&self) -> bool {
        self.passphrase.borrow().is_some()
    }

    pub fn state(&self) -> watch::Receiver<State> {
        self.state.clone()
    }
}

async fn run(port: u16, mut passphrase: watch::Receiver<Option<Passphrase>>, state: watch::Sender<State>) {
    let mut retry = RETRY_MIN;
    // Erster Versuch mit dieser Passphrase. Danach bleibt der letzte Grund stehen, sonst flackert
    // die Anzeige bei jedem neuen Versuch.
    let mut first = true;
    loop {
        let current = passphrase.borrow_and_update().clone();
        let Some(current) = current else {
            set_status(&state, Status::Off);
            if passphrase.changed().await.is_err() {
                return;
            }
            first = true;
            continue;
        };
        if std::mem::take(&mut first) {
            set_status(&state, Status::Connecting);
            retry = RETRY_MIN;
        }
        let ended = tokio::select! {
            changed = passphrase.changed() => {
                if changed.is_err() {
                    return;
                }
                first = true;
                continue;
            }
            ended = session(port, &current, &state) => ended,
        };
        if matches!(state.borrow().status, Status::Connected | Status::Stale) {
            retry = RETRY_MIN;
        }
        tracing::debug!(?ended, "SDK-Verbindung beendet");
        set_status(&state, ended);
        // Eine abgewiesene Passphrase noch einmal zu senden kann nur wieder scheitern.
        let pause = async {
            match ended {
                Status::Rejected => std::future::pending().await,
                _ => sleep(retry).await,
            }
        };
        tokio::select! {
            changed = passphrase.changed() => {
                if changed.is_err() {
                    return;
                }
                if ended == Status::Rejected {
                    set_status(&state, Status::Connecting);
                    sleep(REJECT_PAUSE).await;
                }
                first = true;
            }
            _ = pause => retry = (retry * 2).min(RETRY_MAX),
        }
    }
}

/// Setzt den Status und vergisst dabei alle Angaben der alten Verbindung.
fn set_status(state: &watch::Sender<State>, status: Status) {
    state.send_if_modified(|s| {
        let new = State { status, ..State::default() };
        let changed = *s != new;
        *s = new;
        changed
    });
}

/// Eine Verbindung vom Aufbau bis zum Ende. Liefert den Grund, warum sie endete.
async fn session(port: u16, passphrase: &Passphrase, state: &watch::Sender<State>) -> Status {
    let Ok(endpoint) = Endpoint::from_shared(format!("http://127.0.0.1:{port}")) else {
        return Status::Offline;
    };
    let Ok(channel) = endpoint.connect_timeout(CONNECT_TIMEOUT).connect().await else {
        return Status::Offline;
    };
    let Ok(mut bearer) = format!("Bearer {}", passphrase.as_str()).parse::<MetadataValue<Ascii>>() else {
        return Status::Rejected;
    };
    bearer.set_sensitive(true);
    let mut game = GameTelemetryServiceClient::with_interceptor(channel, move |mut req: Request<()>| {
        req.metadata_mut().insert("authorization", bearer.clone());
        Ok(req)
    });

    let actions: Arc<[Action]> = match timeout(CALL_TIMEOUT, game.list_triggerable_actions(Empty {})).await {
        Ok(Ok(list)) => list.into_inner().actions.into(),
        Ok(Err(e)) => return reason(e.code()),
        Err(_) => return Status::NotReady,
    };
    let mut frames = match timeout(CALL_TIMEOUT, game.telemetry_stream(Empty {})).await {
        Ok(Ok(stream)) => stream.into_inner(),
        Ok(Err(e)) => return reason(e.code()),
        Err(_) => return Status::NotReady,
    };

    let mut sequence = None;
    let mut fresh = tokio::time::Instant::now();
    loop {
        match tokio::time::timeout_at(fresh + STALE_AFTER, frames.message()).await {
            Ok(Ok(Some(frame))) => {
                // Dasselbe Bild noch einmal zählt nicht als Lebenszeichen.
                let number = frame.header.map(|h| h.sequence);
                if number.is_some() && number == sequence {
                    continue;
                }
                sequence = number;
                fresh = tokio::time::Instant::now();
                publish(state, &frame, &actions);
            }
            Ok(Ok(None)) => return Status::Offline,
            Ok(Err(e)) => return if e.code() == Code::Unauthenticated { Status::Rejected } else { Status::Offline },
            Err(_) => {
                state.send_if_modified(|s| std::mem::replace(&mut s.status, Status::Stale) != Status::Stale);
                fresh = tokio::time::Instant::now();
            }
        }
    }
}

fn reason(code: Code) -> Status {
    match code {
        Code::Unauthenticated => Status::Rejected,
        Code::Unimplemented => Status::Incompatible,
        _ => Status::NotReady,
    }
}

/// Gibt ein Bild weiter, aber nur, wenn sich für uns etwas geändert hat (es kommen 20 pro Sekunde).
fn publish(state: &watch::Sender<State>, frame: &Frame, actions: &Arc<[Action]>) {
    let ship = frame
        .vehicle
        .as_ref()
        .and_then(|v| v.state.as_ref())
        .map(|v| Ship { name: v.name.clone(), class: v.class_name.clone() });
    let new = State {
        status: Status::Connected,
        in_game: frame.game.is_some_and(|g| g.state == IN_GAME),
        ship,
        mode: switches::mode(frame),
        switches: switches::read(frame),
        actions: actions.clone(),
    };
    state.send_if_modified(|s| {
        let changed = *s != new;
        if changed {
            *s = new;
        }
        changed
    });
}
