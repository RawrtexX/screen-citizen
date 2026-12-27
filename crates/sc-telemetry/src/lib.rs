//! Eigener Client für die offizielle Telemetrie-Schnittstelle von Star Citizen.
//!
//! Das Spiel öffnet auf dem PC einen lokalen gRPC-Dienst, wenn der Spieler ihn in den Optionen
//! einschaltet. Dieser Client verbindet sich ausschließlich mit 127.0.0.1: Die Verbindung selbst
//! ist unverschlüsselt und darf den Rechner deshalb nie verlassen.

mod client;
pub mod messages;
#[cfg(feature = "mock")]
pub mod mock;
mod passphrase;
mod readings;
mod switches;

mod rpc {
    #![allow(clippy::all, unused)]
    include!(concat!(env!("OUT_DIR"), "/sc.game.telemetry.v1.GameTelemetryService.rs"));
}

pub use client::{Client, Outcome, Ship, State, Status};
pub use readings::Readings;
pub use switches::{Mode, Switches};
pub use passphrase::{Passphrase, PassphraseError, PassphraseFile};

/// Port, auf dem das Spiel ab Werk lauscht.
pub const DEFAULT_PORT: u16 = 2942;
