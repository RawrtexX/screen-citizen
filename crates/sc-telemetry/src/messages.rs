//! Die Nachrichten der Schnittstelle, soweit Screen Citizen sie braucht. Selbst geschrieben nach
//! der öffentlichen Dokumentation (Stand SDK 5.0.4). Unbekannte Felder überspringt `prost`, neue
//! Felder im Spiel stören also nicht.

/// Anfragen ohne Inhalt.
#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Empty {}

/// Ein Bild des Spielzustands, etwa 20-mal pro Sekunde.
#[derive(Clone, PartialEq, prost::Message)]
pub struct Frame {
    #[prost(message, optional, tag = "1")]
    pub header: Option<Header>,
    /// Nur vorhanden, solange man ein Fahrzeug steuert.
    #[prost(message, optional, tag = "3")]
    pub vehicle: Option<Vehicle>,
    #[prost(message, optional, tag = "9")]
    pub game: Option<Game>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Header {
    /// Zählt mit jedem neuen Bild hoch. Bleibt die Zahl stehen, hängt das Spiel.
    #[prost(uint64, tag = "1")]
    pub sequence: u64,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Vehicle {
    #[prost(message, optional, tag = "2")]
    pub state: Option<VehicleState>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct VehicleState {
    /// Anzeigename, z. B. „RSI Aurora Mk I MR“.
    #[prost(string, tag = "1")]
    pub name: String,
    /// Klassenname, z. B. `RSI_Aurora_MR`.
    #[prost(string, tag = "2")]
    pub class_name: String,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Game {
    /// Siehe [`IN_GAME`].
    #[prost(int32, tag = "1")]
    pub state: i32,
}

/// Wert von [`Game::state`], wenn die Spielwelt geladen ist (sonst Menü oder Ladebildschirm).
pub const IN_GAME: i32 = 3;

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActionList {
    #[prost(message, repeated, tag = "1")]
    pub actions: Vec<Action>,
}

/// Eine Aktion, die das Spiel von außen annimmt.
#[derive(Clone, PartialEq, prost::Message)]
pub struct Action {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(string, tag = "2")]
    pub category: String,
    #[prost(bool, tag = "3")]
    pub holdable: bool,
}
