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
    #[prost(message, optional, tag = "4")]
    pub weapons: Option<Weapons>,
    #[prost(message, optional, tag = "6")]
    pub actor: Option<Actor>,
    /// Nur vorhanden, solange man einen Geschützturm steuert.
    #[prost(message, optional, tag = "8")]
    pub turret: Option<Turret>,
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
    #[prost(bool, tag = "5")]
    pub lights_enabled: bool,
    #[prost(message, optional, tag = "6")]
    pub doors: Option<Doors>,
    #[prost(message, optional, tag = "8")]
    pub flight: Option<Flight>,
    #[prost(message, optional, tag = "9")]
    pub power: Option<Power>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Doors {
    /// 1 = entriegelt, 2 = verriegelt.
    #[prost(int32, tag = "2")]
    pub lock: i32,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Flight {
    #[prost(message, optional, tag = "1")]
    pub state: Option<FlightState>,
    #[prost(message, optional, tag = "2")]
    pub settings: Option<FlightSettings>,
}

/// Bewegliche Teile: 1 = eingefahren, 2 = fährt aus, 3 = ausgefahren, 4 = fährt ein.
/// Fehlt die Angabe, hat das Schiff dieses Teil nicht.
#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct FlightState {
    #[prost(int32, optional, tag = "2")]
    pub gear: Option<i32>,
    #[prost(int32, optional, tag = "3")]
    pub vtol: Option<i32>,
}

/// Flughilfe: vorhanden (`enabled`) und gerade an (`active`).
#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Assist {
    #[prost(bool, tag = "1")]
    pub enabled: bool,
    #[prost(bool, tag = "2")]
    pub active: bool,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct FlightSettings {
    #[prost(message, optional, tag = "1")]
    pub coupled: Option<Assist>,
    #[prost(message, optional, tag = "2")]
    pub esp: Option<Assist>,
    #[prost(message, optional, tag = "3")]
    pub gravity_compensation: Option<Assist>,
    #[prost(message, optional, tag = "4")]
    pub g_safe: Option<Assist>,
    #[prost(message, optional, tag = "5")]
    pub cruise: Option<Assist>,
    #[prost(message, optional, tag = "7")]
    pub speed_limiter: Option<Assist>,
    #[prost(message, optional, tag = "8")]
    pub proximity: Option<Assist>,
    #[prost(message, optional, tag = "10")]
    pub stability: Option<Assist>,
    #[prost(message, optional, tag = "11")]
    pub core: Option<Assist>,
    #[prost(message, optional, tag = "16")]
    pub wind: Option<Assist>,
    #[prost(message, optional, tag = "18")]
    pub command: Option<Assist>,
    #[prost(bool, tag = "19")]
    pub light_amplification: bool,
}

/// Welche Systemgruppen Strom haben.
#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Power {
    #[prost(bool, tag = "1")]
    pub powerplants: bool,
    #[prost(bool, tag = "2")]
    pub engines: bool,
    #[prost(bool, tag = "3")]
    pub weapons: bool,
    #[prost(bool, tag = "8")]
    pub shield_generators: bool,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Weapons {
    #[prost(message, optional, tag = "1")]
    pub settings: Option<WeaponSettings>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct WeaponSettings {
    #[prost(bool, tag = "8")]
    pub gimbals_locked: bool,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Turret {
    #[prost(bool, tag = "1")]
    pub light_amplification: bool,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Actor {
    #[prost(message, optional, tag = "2")]
    pub state: Option<ActorState>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct ActorState {
    /// Betriebsart am Platz, z. B. 6 = Scannen, 7 = Mining, 11 = Bergung. Fehlt zu Fuß.
    #[prost(int32, optional, tag = "5")]
    pub operator_mode: Option<i32>,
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
