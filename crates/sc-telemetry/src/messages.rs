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
    #[prost(message, optional, tag = "7")]
    pub warnings: Option<Warnings>,
    #[prost(message, optional, tag = "8")]
    pub flight: Option<Flight>,
    #[prost(message, optional, tag = "9")]
    pub power: Option<Power>,
    #[prost(message, optional, tag = "10")]
    pub shields: Option<Shields>,
    /// Zustand des Schiffs, 1 = unbeschädigt.
    #[prost(float, optional, tag = "11")]
    pub health: Option<f32>,
    #[prost(message, optional, tag = "12")]
    pub master_mode: Option<MasterMode>,
    #[prost(message, optional, tag = "13")]
    pub quantum: Option<QuantumTravel>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct MasterMode {
    /// 1 = NAV, 2 = SCM, 3 = Tarnung.
    #[prost(int32, tag = "1")]
    pub mode: i32,
}

/// Warnleuchten: 1 = in Ordnung, 2 = aus, 3 und 4 = kleines Problem, 5 und 6 = großes Problem.
#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Warnings {
    #[prost(int32, tag = "1")]
    pub power: i32,
    #[prost(int32, tag = "2")]
    pub weapons: i32,
    #[prost(int32, tag = "3")]
    pub thrusters: i32,
    #[prost(int32, tag = "4")]
    pub shields: i32,
    #[prost(int32, tag = "5")]
    pub coolers: i32,
    #[prost(int32, tag = "6")]
    pub quantum: i32,
    #[prost(int32, tag = "7")]
    pub radar: i32,
    #[prost(int32, tag = "8")]
    pub proximity: i32,
    #[prost(int32, tag = "9")]
    pub hit: i32,
    #[prost(int32, tag = "10")]
    pub missile: i32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Shields {
    #[prost(float, tag = "1")]
    pub level: f32,
    /// Je Seite, in der Reihenfolge vorn, hinten, links, rechts. Je nach Schiff 1, 2 oder 4 Werte.
    #[prost(float, repeated, tag = "2")]
    pub faces: Vec<f32>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct QuantumTravel {
    /// 1 = aus, 2 = bereit, 3 = richtet aus, 4 = unterwegs, 5 = kühlt ab.
    #[prost(int32, tag = "1")]
    pub state: i32,
    #[prost(float, tag = "2")]
    pub spool: f32,
    #[prost(float, tag = "3")]
    pub calibration: f32,
    #[prost(message, optional, tag = "4")]
    pub destination: Option<Place>,
    #[prost(float, optional, tag = "5")]
    pub eta_seconds: Option<f32>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Place {
    /// Name, wie ihn der Spieler sieht.
    #[prost(string, tag = "2")]
    pub name: String,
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
    #[prost(message, optional, tag = "3")]
    pub instruments: Option<Instruments>,
}

/// Füllstände von 0 bis 1, Längen in Metern.
#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Instruments {
    #[prost(float, tag = "1")]
    pub speed: f32,
    #[prost(float, tag = "2")]
    pub hydrogen_fuel: f32,
    #[prost(float, optional, tag = "3")]
    pub quantum_fuel: Option<f32>,
    #[prost(message, optional, tag = "5")]
    pub boost: Option<Boost>,
    /// Höhe über dem Meeresspiegel. Nur in der Nähe eines Planeten vorhanden.
    #[prost(float, optional, tag = "6")]
    pub altitude: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Boost {
    #[prost(float, tag = "3")]
    pub reserves: f32,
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
    #[prost(bool, tag = "4")]
    pub coolers: bool,
    #[prost(bool, tag = "5")]
    pub life_support: bool,
    #[prost(bool, tag = "7")]
    pub sensors: bool,
    #[prost(bool, tag = "8")]
    pub shield_generators: bool,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Weapons {
    #[prost(message, optional, tag = "1")]
    pub settings: Option<WeaponSettings>,
    /// Je Werfer ein Eintrag.
    #[prost(message, repeated, tag = "5")]
    pub countermeasures: Vec<Countermeasure>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Countermeasure {
    /// 1 = Täuschkörper (Decoy), 2 = Störkörper (Noise).
    #[prost(int32, tag = "1")]
    pub kind: i32,
    #[prost(uint32, tag = "2")]
    pub amount: u32,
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

#[derive(Clone, PartialEq, prost::Message)]
pub struct Actor {
    #[prost(message, optional, tag = "1")]
    pub vitals: Option<Vitals>,
    #[prost(message, optional, tag = "2")]
    pub state: Option<ActorState>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Vitals {
    #[prost(message, optional, tag = "1")]
    pub health: Option<Gauge>,
    #[prost(message, optional, tag = "2")]
    pub oxygen: Option<Gauge>,
    /// Sinkt mit der Zeit, 0 = am Verhungern.
    #[prost(message, optional, tag = "3")]
    pub hunger: Option<Gauge>,
    /// Sinkt mit der Zeit, 0 = am Verdursten.
    #[prost(message, optional, tag = "4")]
    pub thirst: Option<Gauge>,
}

#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct Gauge {
    #[prost(float, tag = "1")]
    pub current: f32,
    #[prost(float, tag = "2")]
    pub max: f32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Location {
    /// Von außen nach innen: System, Planet, Mond, Ort. Leer, solange der Ort nicht bekannt ist.
    #[prost(message, repeated, tag = "1")]
    pub hierarchy: Vec<Place>,
    #[prost(message, optional, tag = "2")]
    pub jurisdiction: Option<Place>,
    #[prost(bool, tag = "3")]
    pub armistice: bool,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActorState {
    /// Betriebsart am Platz, z. B. 6 = Scannen, 7 = Mining, 11 = Bergung. Fehlt zu Fuß.
    #[prost(int32, optional, tag = "5")]
    pub operator_mode: Option<i32>,
    #[prost(message, optional, tag = "6")]
    pub location: Option<Location>,
    /// Nur vorhanden, solange man einen Auftrag verfolgt.
    #[prost(message, optional, tag = "7")]
    pub contract: Option<TrackedContract>,
    /// 0 = nicht gesucht.
    #[prost(uint32, tag = "8")]
    pub crime_stat: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TrackedContract {
    #[prost(uint32, tag = "1")]
    pub revision: u32,
    /// Kommt nur einmal je Änderung. Danach gilt die letzte Angabe weiter.
    #[prost(message, optional, tag = "2")]
    pub details: Option<ContractDetails>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ContractDetails {
    #[prost(string, tag = "2")]
    pub title: String,
    #[prost(message, optional, tag = "4")]
    pub objective: Option<Objective>,
    #[prost(uint32, tag = "5")]
    pub done: u32,
    #[prost(uint32, tag = "6")]
    pub total: u32,
    /// Ende der Frist in Millisekunden seit 1970 (UTC).
    #[prost(int64, optional, tag = "7")]
    pub ends_at_ms: Option<i64>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Objective {
    #[prost(string, tag = "1")]
    pub text: String,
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

/// Auftrag an das Spiel, eine Aktion auszulösen.
#[derive(Clone, PartialEq, prost::Message)]
pub struct Trigger {
    #[prost(string, tag = "1")]
    pub action: String,
    /// So lange halten. Nur bei Aktionen erlaubt, die `holdable` sind.
    #[prost(uint32, optional, tag = "2")]
    pub hold_ms: Option<u32>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TriggerResult {
    /// 1 = ausgeführt, 2 = unbekannt, 3 = hier nicht verfügbar, 4 = zu schnell, 5 = fehlgeschlagen,
    /// 6 = Halten nicht erlaubt, 7 = vom Spiel gerade gesperrt.
    #[prost(int32, tag = "1")]
    pub status: i32,
}
