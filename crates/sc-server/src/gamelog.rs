//! Spielgeschehen aus der `Game.log` von Star Citizen.
//!
//! Wir lesen nur die Textdatei, die das Spiel selbst schreibt. Kein Zugriff auf den
//! Spielspeicher, keine Änderung an Spieldateien.
//!
//! Was die Datei verrät (geprüft an echten Logs, Spielversion 4.x, Dezember 2026):
//! - Schiff betreten/verlassen: HUD-Meldung `You have joined channel '<Schiffsname> : <Besitzer>'`
//!   bzw. `You have left the channel '…'`.
//! - Pilotensitz: Navigationszeilen `[ItemNavigation] … | <Klasse>_<Nummer>[<Nummer>]|…`
//!   (außer „Local Route Guard“, die kommt auch für fremde Schiffe) und,
//!   in älteren Versionen, `granted control token for '<Klasse>_<Nummer>'`. Beim Aufstehen
//!   `releasing control token for '…'`.
//! - Schiff zerstört (`<Vehicle Destroyed>`), eigener Tod (`<[ActorState] Dead>`,
//!   `<Actor Death>`), Aufträge, Zonen (Armistice, Monitored Space), Quantum-Sprünge, Server.

use serde::Serialize;
use std::collections::VecDeque;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

/// Ein ausgewertetes Ereignis aus einer Zeile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogEvent {
    /// Angemeldet als (Name, Spieler-ID).
    Player { name: String, id: String },
    /// Mit einem Spielserver verbunden.
    Server(String),
    /// Schiff betreten (Anzeigename wie „RSI Constellation Mk V Centaurus“).
    Board(String),
    /// Schiff verlassen.
    Leave(String),
    /// Auf dem Pilotensitz dieses Schiffs (Klassenname).
    Seat(String),
    /// Pilotensitz verlassen.
    Unseat(String),
    /// Ein Schiff wurde zerstört: Klasse, Besitzer-ID, Verursacher, Grund.
    VehicleDestroyed { class: String, owner: String, killer: String, reason: String },
    /// Ein Spieler ist gestorben (Name).
    Dead(String),
    /// Jemand wurde getötet: Opfer, Täter.
    Kill { victim: String, killer: String },
    MedBed,
    Armistice(bool),
    Monitored(bool),
    Jurisdiction(String),
    ContractAccepted(String),
    ContractComplete(String),
    ContractFailed(String),
    ObjectiveNew(String),
    ObjectiveComplete(String),
    QuantumTarget(String),
    QuantumArrived,
}

/// Zeitstempel am Zeilenanfang, z. B. `2026-12-12T21:35:27.730Z`.
fn timestamp(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('<')?;
    let end = rest.find('>')?;
    let ts = &rest[..end];
    (ts.len() >= 19 && ts.as_bytes()[4] == b'-').then_some(ts)
}

/// Text zwischen `start` und dem nächsten `end`.
fn between<'a>(line: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let i = line.find(start)? + start.len();
    let rest = &line[i..];
    Some(&rest[..rest.find(end)?])
}

/// Wertet eine einzelne Zeile aus.
pub fn parse_line(line: &str) -> Option<LogEvent> {
    // Häufigste Zeilen zuerst ausschließen: alles Wichtige ist eine [Notice]-Zeile.
    if !line.contains("[Notice]") {
        return None;
    }
    if let Some(text) = notification(line) {
        return parse_notification(text);
    }
    if line.contains("<AccountLoginCharacterStatus_Character>") {
        let id = between(line, "geid ", " ")?.to_string();
        let name = between(line, " name ", " ")?.to_string();
        return Some(LogEvent::Player { name, id });
    }
    if line.contains("<Join PU>") {
        return between(line, "shard[", "]").map(|s| LogEvent::Server(s.to_string()));
    }
    if line.contains("<Vehicle Control Flow>") {
        if let Some(name) = between(line, "granted control token for '", "'") {
            return non_empty(ship_class(name)).map(LogEvent::Seat);
        }
        if let Some(name) = between(line, "releasing control token for '", "'") {
            return non_empty(ship_class(name)).map(LogEvent::Unseat);
        }
        return None;
    }
    if line.contains("[ItemNavigation]") {
        // „Local Route Guard“ meldet auch fremde Schiffe in der Nähe: nicht verwenden.
        if line.contains("<Local Route Guard") {
            return None;
        }
        if line.contains("Quantum Drive Arrived") {
            return Some(LogEvent::QuantumArrived);
        }
        if line.contains("<Player Selected Quantum Target") {
            return between(line, "has selected point ", " as").map(|d| LogEvent::QuantumTarget(d.to_string()));
        }
        // `| NOT AUTH | RSI_Constellation_Mk5_Centaurus_980414565877[980414565877]|…`
        let seg = line.split('|').map(str::trim).find(|s| s.ends_with(']') && s.contains('_') && s.contains('['))?;
        let name = &seg[..seg.find('[')?];
        return non_empty(ship_class(name)).filter(|c| c.contains('_')).map(LogEvent::Seat);
    }
    if line.contains("<Vehicle Destroyed>") {
        let class = between(line, "class '", "'")?.to_string();
        let owner = between(line, "owner player [", "]").unwrap_or("0").to_string();
        let killer = between(line, "killer '", "'").unwrap_or("").to_string();
        let reason = between(line, "reason [", "]").unwrap_or("").to_string();
        // Nur „ganz zerstört“ (Stufe 2) zählt, nicht „lahmgelegt“ (Stufe 1).
        if !line.contains("-> [2]") {
            return None;
        }
        return Some(LogEvent::VehicleDestroyed { class, owner, killer, reason });
    }
    if line.contains("<[ActorState] Dead>") {
        return between(line, "Actor '", "'").map(|n| LogEvent::Dead(n.to_string()));
    }
    if line.contains("<Actor Death>") {
        let victim = between(line, "CActor::Kill: '", "'")?.to_string();
        let killer = between(line, "killed by '", "'").unwrap_or("").to_string();
        return Some(LogEvent::Kill { victim, killer });
    }
    None
}

fn non_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

/// Text einer HUD-Meldung: `Added notification "…" [3] to queue`.
fn notification(line: &str) -> Option<&str> {
    if !line.contains("<SHUDEvent_OnNotification>") {
        return None;
    }
    let i = line.find("Added notification \"")? + "Added notification \"".len();
    let rest = &line[i..];
    // Mehrzeilige Meldungen enden in dieser Zeile ohne schließendes Anführungszeichen.
    Some(rest.find("\" [").map(|e| &rest[..e]).unwrap_or(rest))
}

/// `"Contract Accepted:  Cargo Hauling: "` → `"Cargo Hauling"`
fn detail(text: &str, prefix: &str) -> Option<String> {
    let rest = text.strip_prefix(prefix)?;
    let rest = rest.trim().trim_end_matches(':').trim();
    Some(rest.to_string())
}

fn parse_notification(text: &str) -> Option<LogEvent> {
    let t = text.trim();
    if let Some(ch) = t.strip_prefix("You have joined channel '") {
        return ship_from_channel(ch).map(LogEvent::Board);
    }
    if let Some(ch) = t.strip_prefix("You have left the channel '") {
        return ship_from_channel(ch).map(LogEvent::Leave);
    }
    if t.starts_with("Entering Armistice Zone") {
        return Some(LogEvent::Armistice(true));
    }
    if t.starts_with("Leaving Armistice Zone") {
        return Some(LogEvent::Armistice(false));
    }
    if t.starts_with("Entered Monitored Space") {
        return Some(LogEvent::Monitored(true));
    }
    if t.starts_with("Exited Monitored Space") {
        return Some(LogEvent::Monitored(false));
    }
    if t.starts_with("Medical Bed:") {
        return Some(LogEvent::MedBed);
    }
    if let Some(rest) = t.strip_prefix("Entered ") {
        if let Some(j) = rest.trim_end_matches(':').trim().strip_suffix(" Jurisdiction") {
            return Some(LogEvent::Jurisdiction(j.to_string()));
        }
    }
    type Make = fn(String) -> LogEvent;
    let pairs: [(&str, Make); 5] = [
        ("Contract Accepted:", LogEvent::ContractAccepted),
        ("Contract Complete:", LogEvent::ContractComplete),
        ("Contract Failed:", LogEvent::ContractFailed),
        ("New Objective:", LogEvent::ObjectiveNew),
        ("Objective Complete:", LogEvent::ObjectiveComplete),
    ];
    for (prefix, make) in pairs {
        if let Some(d) = detail(t, prefix) {
            return Some(make(d));
        }
    }
    None
}

/// `RSI Constellation Mk V Centaurus : RawrtexX'.` → `RSI Constellation Mk V Centaurus`.
/// Andere Kanäle (Gruppe, Org) haben kein „ : “ mit Besitzer und werden ignoriert.
fn ship_from_channel(ch: &str) -> Option<String> {
    let ch = ch.trim_end_matches(['.', '\'', ' ', ':']);
    let ch = ch.strip_suffix('\'').unwrap_or(ch);
    let (ship, _owner) = ch.rsplit_once(" : ")?;
    non_empty(ship.trim().to_string())
}

/// `AEGS_Gladius_1234567890` → `AEGS_Gladius`. Die Nummer am Ende ist die Instanz im Spiel.
pub fn ship_class(name: &str) -> String {
    match name.rsplit_once('_') {
        Some((head, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => head.to_string(),
        _ => name.to_string(),
    }
}

// ---------------------------------------------------------------------------------------
// Zustand
// ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ship {
    /// Klassenname (z. B. `AEGS_Gladius`), sobald bekannt.
    pub class: Option<String>,
    /// Anzeigename aus dem Schiffs-Funkkanal (z. B. `Aegis Gladius`).
    pub name: Option<String>,
    /// Auf dem Pilotensitz.
    pub pilot: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// Zeitpunkt der ersten Zeile dieser Spielsitzung.
    pub started: Option<String>,
    pub deaths: u32,
    pub kills: u32,
    pub ships_destroyed: u32,
    pub ships_lost: u32,
    pub contracts_done: u32,
    pub contracts_failed: u32,
    pub jumps: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub time: String,
    /// Art, z. B. `board`, `death`, `contractComplete`. Das Panel übersetzt sie.
    pub kind: &'static str,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    /// Gelesene Datei, oder null, wenn keine gefunden wurde.
    pub log_path: Option<String>,
    pub player: Option<String>,
    #[serde(skip)]
    pub player_id: Option<String>,
    pub server: Option<String>,
    pub ship: Option<Ship>,
    pub armistice: bool,
    pub monitored: Option<bool>,
    pub jurisdiction: Option<String>,
    pub quantum: Option<String>,
    /// Schiffs-Funkkanäle, in denen man ist (z. B. Skylark im Hangar der Constellation).
    /// Der letzte ist das Schiff, in dem man gerade ist.
    #[serde(skip)]
    pub aboard: Vec<String>,
    pub session: Session,
    /// Letzte Ereignisse, neueste zuerst.
    pub events: VecDeque<Event>,
}

/// So viele Ereignisse behalten.
pub const MAX_EVENTS: usize = 40;

impl GameState {
    fn push(&mut self, time: &str, kind: &'static str, detail: impl Into<String>) {
        self.events.push_front(Event { time: time.to_string(), kind, detail: detail.into() });
        self.events.truncate(MAX_EVENTS);
    }

    fn is_me(&self, name: &str) -> bool {
        self.player.as_deref().is_some_and(|p| p.eq_ignore_ascii_case(name))
    }

    /// Wendet ein Ereignis an.
    pub fn apply(&mut self, time: &str, ev: LogEvent) {
        if self.session.started.is_none() && !time.is_empty() {
            self.session.started = Some(time.to_string());
        }
        match ev {
            LogEvent::Player { name, id } => {
                self.player = Some(name);
                self.player_id = Some(id);
            }
            LogEvent::Server(shard) => {
                self.server = Some(shard.clone());
                self.ship = None;
                self.aboard.clear();
                self.push(time, "server", shard);
            }
            LogEvent::Board(name) => {
                self.aboard.retain(|n| n != &name);
                self.aboard.push(name.clone());
                let same = self.ship.as_ref().is_some_and(|s| s.name.as_deref() == Some(name.as_str()));
                if !same {
                    self.ship = Some(Ship { class: None, name: Some(name.clone()), pilot: false });
                    self.push(time, "board", name);
                }
            }
            LogEvent::Leave(name) => {
                let was_current = self.aboard.last() == Some(&name);
                self.aboard.retain(|n| n != &name);
                if was_current || self.ship.as_ref().is_some_and(|s| s.name.is_none()) {
                    // Zurück ins Schiff darunter (z. B. aus der Skylark in die Constellation), sonst zu Fuß.
                    self.ship = self.aboard.last().map(|n| Ship { class: None, name: Some(n.clone()), pilot: false });
                    self.push(time, "leave", name);
                }
            }
            LogEvent::Seat(class) => {
                let ship = self.ship.get_or_insert_with(Ship::default);
                if ship.class.as_deref() != Some(class.as_str()) && ship.class.is_some() {
                    // Anderes Schiff als gedacht: Name passt nicht mehr.
                    ship.name = None;
                }
                let new_seat = !ship.pilot || ship.class.as_deref() != Some(class.as_str());
                ship.class = Some(class.clone());
                ship.pilot = true;
                if new_seat {
                    self.push(time, "seat", class);
                }
            }
            LogEvent::Unseat(class) => {
                if let Some(ship) = &mut self.ship {
                    if ship.pilot {
                        ship.pilot = false;
                        ship.class.get_or_insert(class.clone());
                        self.push(time, "unseat", class);
                    }
                }
            }
            LogEvent::VehicleDestroyed { class, owner, killer, reason } => {
                let mine = self.player_id.as_deref() == Some(owner.as_str());
                if mine {
                    self.session.ships_lost += 1;
                    if self.ship.as_ref().is_some_and(|s| s.class.as_deref().is_none_or(|c| c == class)) {
                        self.ship = None;
                        self.aboard.pop();
                    }
                    self.push(time, "shipLost", format!("{class} ({reason})"));
                } else if self.is_me(&killer) {
                    self.session.ships_destroyed += 1;
                    self.push(time, "shipKill", class);
                }
            }
            LogEvent::Dead(name) => {
                if self.is_me(&name) {
                    self.session.deaths += 1;
                    self.ship = None;
                    self.aboard.clear();
                    self.quantum = None;
                    self.push(time, "death", "");
                }
            }
            LogEvent::Kill { victim, killer } => {
                if self.is_me(&victim) {
                    // Dieselbe Sache wie `Dead`, aber mit Täter. Nicht doppelt zählen,
                    // wenn beide Zeilen kommen: nur zählen, wenn das letzte Ereignis kein Tod war.
                    if self.events.front().is_none_or(|e| e.kind != "death") {
                        self.session.deaths += 1;
                        self.ship = None;
                        self.aboard.clear();
                        self.push(time, "death", killer);
                    }
                } else if self.is_me(&killer) {
                    self.session.kills += 1;
                    self.push(time, "kill", victim);
                }
            }
            LogEvent::MedBed => self.push(time, "medbed", ""),
            LogEvent::Armistice(inside) => {
                if self.armistice != inside {
                    self.armistice = inside;
                    self.push(time, if inside { "armisticeIn" } else { "armisticeOut" }, "");
                }
            }
            LogEvent::Monitored(on) => {
                if self.monitored != Some(on) {
                    self.monitored = Some(on);
                    self.push(time, if on { "monitoredIn" } else { "monitoredOut" }, "");
                }
            }
            LogEvent::Jurisdiction(j) => {
                if self.jurisdiction.as_deref() != Some(j.as_str()) {
                    self.jurisdiction = Some(j.clone());
                    self.push(time, "jurisdiction", j);
                }
            }
            LogEvent::ContractAccepted(t) => self.push(time, "contractAccepted", t),
            LogEvent::ContractComplete(t) => {
                self.session.contracts_done += 1;
                self.push(time, "contractComplete", t);
            }
            LogEvent::ContractFailed(t) => {
                self.session.contracts_failed += 1;
                self.push(time, "contractFailed", t);
            }
            LogEvent::ObjectiveNew(t) => self.push(time, "objectiveNew", t),
            LogEvent::ObjectiveComplete(t) => self.push(time, "objectiveComplete", t),
            LogEvent::QuantumTarget(d) => {
                self.quantum = Some(d.clone());
                self.push(time, "quantumTarget", d);
            }
            LogEvent::QuantumArrived => {
                self.session.jumps += 1;
                let d = self.quantum.take().unwrap_or_default();
                self.push(time, "quantumArrived", d);
            }
        }
    }

    /// Wertet einen Block vollständiger Zeilen aus. Gibt `true` zurück, wenn sich etwas geändert hat.
    pub fn feed(&mut self, text: &str) -> bool {
        let before = self.clone();
        for line in text.lines() {
            if let Some(ev) = parse_line(line) {
                self.apply(timestamp(line).unwrap_or(""), ev);
            }
        }
        *self != before
    }
}

// ---------------------------------------------------------------------------------------
// Spielordner finden
// ---------------------------------------------------------------------------------------

/// Kanäle im Spielordner (`…\StarCitizen\LIVE` usw.).
pub const CHANNELS: &[&str] = &["LIVE", "PTU", "EPTU", "HOTFIX", "TECH-PREVIEW"];

/// Übliche Installationsorte auf einem Laufwerk (ohne Suche).
fn usual_roots(drive: &Path) -> Vec<PathBuf> {
    [
        "Program Files\\Roberts Space Industries\\StarCitizen",
        "Roberts Space Industries\\StarCitizen",
        "Games\\Roberts Space Industries\\StarCitizen",
        "StarCitizen",
        "RSI\\StarCitizen",
        "Games\\StarCitizen",
    ]
    .iter()
    .map(|p| p.split('\\').fold(drive.to_path_buf(), |acc, part| acc.join(part)))
    .collect()
}

/// Ist das ein Kanalordner des Spiels (enthält `Game.log`, `Data.p4k` oder `Bin64`)?
pub fn is_channel_dir(dir: &Path) -> bool {
    ["Game.log", "Data.p4k", "Bin64", "StarCitizen_Launcher.exe"].iter().any(|f| dir.join(f).exists())
}

/// Kanäle in einem `StarCitizen`-Ordner.
fn channels_in(root: &Path) -> Vec<PathBuf> {
    CHANNELS.iter().map(|c| root.join(c)).filter(|d| is_channel_dir(d)).collect()
}

/// Ordner, die bei der Suche übersprungen werden (groß und sicher ohne Spiel).
fn skip_dir(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with('$')
        || n.starts_with('.')
        || matches!(
            n.as_str(),
            "windows" | "system volume information" | "programdata" | "users" | "recovery" | "perflogs"
                | "msocache" | "intel" | "amd" | "nvidia" | "node_modules" | "windowsapps" | "steamapps"
        )
}

/// Sucht unter `roots` bis `depth` Ebenen tief nach Ordnern namens `StarCitizen` mit
/// einem Kanal darin. Liefert die Kanalordner.
pub fn scan(roots: &[PathBuf], depth: u32) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for root in roots {
        walk(root, depth, &mut found);
    }
    found.sort();
    found.dedup();
    found
}

fn walk(dir: &Path, depth: u32, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if name.eq_ignore_ascii_case("StarCitizen") {
            found.extend(channels_in(&path));
        } else if depth > 1 && !skip_dir(&name) {
            walk(&path, depth - 1, found);
        }
    }
}

/// Alle Laufwerke (Windows) bzw. nichts (andere Systeme).
fn drives() -> Vec<PathBuf> {
    if cfg!(windows) {
        (b'A'..=b'Z').map(|d| PathBuf::from(format!("{}:\\", d as char))).filter(|p| p.exists()).collect()
    } else {
        Vec::new()
    }
}

/// Spielordner automatisch finden: erst übliche Orte, dann alle Laufwerke drei Ebenen tief.
pub fn discover() -> Vec<PathBuf> {
    let drives = drives();
    let mut found: Vec<PathBuf> = drives.iter().flat_map(|d| usual_roots(d)).flat_map(|r| channels_in(&r)).collect();
    if found.is_empty() {
        found = scan(&drives, 3);
    }
    found.sort();
    found.dedup();
    found
}

/// Aus einer Eingabe des Nutzers (Game.log, Kanalordner, StarCitizen-Ordner oder ein
/// Ordner darüber) die Kanalordner machen.
pub fn resolve_user_path(input: &Path) -> Vec<PathBuf> {
    let p = if input.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Game.log")) {
        input.parent().map(Path::to_path_buf).unwrap_or_default()
    } else {
        input.to_path_buf()
    };
    if is_channel_dir(&p) {
        return vec![p];
    }
    let direct = channels_in(&p);
    if !direct.is_empty() {
        return direct;
    }
    scan(&[p], 3)
}

/// Die Game.log-Kandidaten zu Kanalordnern.
pub fn logs_in(channels: &[PathBuf]) -> Vec<PathBuf> {
    channels.iter().map(|d| d.join("Game.log")).collect()
}

/// Die zuletzt geänderte vorhandene Datei.
pub fn newest(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok().and_then(|m| m.modified().ok()).map(|t| (t, p)))
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p.clone())
}

// ---------------------------------------------------------------------------------------
// Mitlesen
// ---------------------------------------------------------------------------------------

/// Liefert die aktuellen Kandidaten (kann sich ändern, wenn der Nutzer den Ordner einstellt).
pub type Candidates = Arc<dyn Fn() -> Vec<PathBuf> + Send + Sync>;

/// Liest die Datei fortlaufend mit, wie `tail -f`. Startet das Spiel neu, wird die Datei
/// neu angelegt (kleiner als vorher); dann lesen wir von vorn.
pub async fn watch_log(candidates: Candidates, tx: watch::Sender<GameState>, every: Duration) {
    let mut path: Option<PathBuf> = None;
    let mut offset: u64 = 0;
    let mut state = GameState::default();
    let mut partial = String::new();
    loop {
        // Bei jedem Durchlauf neu suchen, falls der Spieler z. B. von LIVE auf PTU wechselt.
        let found = newest(&candidates());
        if found != path {
            if let Some(p) = &found {
                tracing::info!(path = %p.display(), "Game.log gefunden");
            }
            path = found;
            offset = 0;
            partial.clear();
            state = GameState { log_path: path.as_ref().map(|p| p.display().to_string()), ..Default::default() };
            tx.send_replace(state.clone());
        }
        if let Some(p) = &path {
            match read_new(p, &mut offset) {
                Ok(Some(chunk)) => {
                    partial.push_str(&chunk);
                    let complete = partial.rfind('\n').map(|i| i + 1).unwrap_or(0);
                    if state.feed(&partial[..complete]) {
                        tx.send_replace(state.clone());
                    }
                    partial.drain(..complete);
                }
                Ok(None) => {
                    // Datei ist geschrumpft: neue Spielsitzung.
                    partial.clear();
                    state = GameState { log_path: state.log_path.clone(), ..Default::default() };
                    tx.send_replace(state.clone());
                }
                Err(_) => {}
            }
        }
        tokio::time::sleep(every).await;
    }
}

/// Liest alles ab `offset`. `Ok(None)`, wenn die Datei kürzer geworden ist.
fn read_new(path: &Path, offset: &mut u64) -> std::io::Result<Option<String>> {
    let mut f = std::fs::File::open(path)?;
    let len = f.metadata()?.len();
    if len < *offset {
        *offset = 0;
        return Ok(None);
    }
    // Höchstens 8 MiB pro Durchlauf, damit eine riesige alte Datei nichts blockiert.
    let take = (len - *offset).min(8 * 1024 * 1024);
    f.seek(SeekFrom::Start(*offset))?;
    let mut buf = Vec::with_capacity(take as usize);
    f.take(take).read_to_end(&mut buf)?;
    *offset += buf.len() as u64;
    Ok(Some(String::from_utf8_lossy(&buf).into_owned()))
}

#[cfg(test)]
mod tests;
