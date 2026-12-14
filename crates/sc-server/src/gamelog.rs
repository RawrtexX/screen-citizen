//! Schiffserkennung aus der `Game.log` von Star Citizen.
//!
//! Wir lesen nur die Textdatei, die das Spiel selbst schreibt. Kein Zugriff auf den
//! Spielspeicher, keine Änderung an Spieldateien.
//!
//! Setzt sich der Spieler auf einen Pilotensitz, schreibt das Spiel eine Zeile mit
//! `granted control token for '<Klasse>_<Nummer>'`, beim Aufstehen
//! `releasing control token for '…'`. Aus `<Klasse>` (z. B. `AEGS_Gladius`) wird das Schiff.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::watch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogEvent {
    /// Spieler hat die Steuerung dieses Schiffs übernommen.
    Enter(String),
    /// Spieler hat die Steuerung abgegeben.
    Exit(String),
}

/// Wertet eine einzelne Zeile aus.
pub fn parse_line(line: &str) -> Option<LogEvent> {
    const GRANT: &str = "granted control token for '";
    const RELEASE: &str = "releasing control token for '";
    let (rest, enter) = if let Some(i) = line.find(GRANT) {
        (&line[i + GRANT.len()..], true)
    } else if let Some(i) = line.find(RELEASE) {
        (&line[i + RELEASE.len()..], false)
    } else {
        return None;
    };
    let name = &rest[..rest.find('\'')?];
    let class = ship_class(name);
    if class.is_empty() {
        return None;
    }
    Some(if enter { LogEvent::Enter(class) } else { LogEvent::Exit(class) })
}

/// `AEGS_Gladius_1234567890` → `AEGS_Gladius`. Die Nummer am Ende ist die Instanz im Spiel.
pub fn ship_class(name: &str) -> String {
    match name.rsplit_once('_') {
        Some((head, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => head.to_string(),
        _ => name.to_string(),
    }
}

/// Merkt sich das aktuelle Schiff anhand der Ereignisse.
#[derive(Debug, Default)]
pub struct ShipTracker {
    pub current: Option<String>,
}

impl ShipTracker {
    /// Gibt `true` zurück, wenn sich das Schiff geändert hat.
    pub fn apply(&mut self, ev: LogEvent) -> bool {
        let next = match ev {
            LogEvent::Enter(c) => Some(c),
            // Nur abgeben, was wir auch für das aktuelle Schiff halten.
            LogEvent::Exit(c) if self.current.as_deref() == Some(c.as_str()) => None,
            LogEvent::Exit(_) => return false,
        };
        let changed = next != self.current;
        self.current = next;
        changed
    }
}

/// Übliche Spielordner je Kanal (`…\\StarCitizen\\LIVE` usw.).
pub fn channel_dirs() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for drive in ["C", "D", "E", "F", "G"] {
        roots.push(PathBuf::from(format!("{drive}:\\Program Files\\Roberts Space Industries\\StarCitizen")));
        roots.push(PathBuf::from(format!("{drive}:\\Roberts Space Industries\\StarCitizen")));
        roots.push(PathBuf::from(format!("{drive}:\\Games\\Roberts Space Industries\\StarCitizen")));
        roots.push(PathBuf::from(format!("{drive}:\\StarCitizen")));
    }
    let mut out = Vec::new();
    for root in roots {
        for channel in ["LIVE", "PTU", "EPTU", "HOTFIX", "TECH-PREVIEW"] {
            out.push(root.join(channel));
        }
    }
    out
}

/// Übliche Installationsorte. Die neueste vorhandene `Game.log` gewinnt.
pub fn default_candidates() -> Vec<PathBuf> {
    channel_dirs().into_iter().map(|d| d.join("Game.log")).collect()
}

/// Die zuletzt geänderte vorhandene Datei.
pub fn newest(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok().and_then(|m| m.modified().ok()).map(|t| (t, p)))
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p.clone())
}

/// Liest die Datei fortlaufend mit, wie `tail -f`. Startet das Spiel neu, wird die Datei
/// neu angelegt (kleiner als vorher); dann lesen wir von vorn.
pub async fn watch_log(candidates: Vec<PathBuf>, tx: watch::Sender<Option<String>>, every: Duration) {
    let mut path: Option<PathBuf> = None;
    let mut offset: u64 = 0;
    let mut tracker = ShipTracker::default();
    let mut partial = String::new();
    let mut announced = false;
    loop {
        // Bei jedem Durchlauf neu suchen, falls der Spieler z. B. von LIVE auf PTU wechselt.
        let found = newest(&candidates);
        if found != path {
            if let Some(p) = &found {
                tracing::info!(path = %p.display(), "Game.log gefunden");
            }
            path = found;
            offset = 0;
            partial.clear();
            tracker = ShipTracker::default();
            tx.send_replace(None);
        } else if path.is_none() && !announced {
            tracing::info!("Keine Game.log gefunden, Schiffserkennung wartet");
            announced = true;
        }
        if let Some(p) = &path {
            match read_new(p, &mut offset) {
                Ok(Some(chunk)) => {
                    partial.push_str(&chunk);
                    let complete = partial.rfind('\n').map(|i| i + 1).unwrap_or(0);
                    for line in partial[..complete].lines() {
                        if let Some(ev) = parse_line(line) {
                            if tracker.apply(ev) {
                                tracing::info!(ship = ?tracker.current, "Schiff erkannt");
                                tx.send_replace(tracker.current.clone());
                            }
                        }
                    }
                    partial.drain(..complete);
                }
                Ok(None) => {
                    // Datei ist geschrumpft: neue Spielsitzung.
                    partial.clear();
                    tracker = ShipTracker::default();
                    tx.send_replace(None);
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
mod tests {
    use super::*;

    const ENTER: &str = "<2026-12-14T20:01:02.345Z> [Notice] <Vehicle Control Flow> CVehicleMovementBase::SetDriver: Local client node [123] granted control token for 'AEGS_Gladius_8204761234567' [8204761234567] [Team_VehicleFeatures][Vehicle]";
    const EXIT: &str = "<2026-12-14T20:09:00.000Z> [Notice] <Vehicle Control Flow> CVehicleMovementBase::ClearDriver: Local client node [123] releasing control token for 'AEGS_Gladius_8204761234567' [8204761234567] [Team_VehicleFeatures][Vehicle]";

    #[test]
    fn parses_enter_and_exit() {
        assert_eq!(parse_line(ENTER), Some(LogEvent::Enter("AEGS_Gladius".into())));
        assert_eq!(parse_line(EXIT), Some(LogEvent::Exit("AEGS_Gladius".into())));
        assert_eq!(parse_line("<…> [Notice] irgendwas anderes"), None);
        assert_eq!(parse_line("granted control token for '"), None);
    }

    #[test]
    fn strips_instance_number() {
        assert_eq!(ship_class("RSI_Constellation_Andromeda_123"), "RSI_Constellation_Andromeda");
        assert_eq!(ship_class("ANVL_F7A_Hornet_Mk_II_42"), "ANVL_F7A_Hornet_Mk_II");
        assert_eq!(ship_class("MISC_Prospector"), "MISC_Prospector");
    }

    #[test]
    fn tracker_ignores_foreign_exit() {
        let mut t = ShipTracker::default();
        assert!(t.apply(LogEvent::Enter("A".into())));
        assert!(!t.apply(LogEvent::Exit("B".into())));
        assert_eq!(t.current.as_deref(), Some("A"));
        assert!(t.apply(LogEvent::Exit("A".into())));
        assert_eq!(t.current, None);
    }

    #[tokio::test]
    async fn follows_growing_file() {
        let dir = std::env::temp_dir().join(format!("sc-gamelog-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Game.log");
        std::fs::write(&file, "start\n").unwrap();
        let (tx, mut rx) = watch::channel(None);
        let task = tokio::spawn(watch_log(vec![file.clone()], tx, Duration::from_millis(20)));

        let append = |s: &str| {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(&file).unwrap();
            writeln!(f, "{s}").unwrap();
        };
        append(ENTER);
        tokio::time::timeout(Duration::from_secs(5), rx.wait_for(|v| v.as_deref() == Some("AEGS_Gladius")))
            .await
            .unwrap()
            .unwrap();
        append(EXIT);
        tokio::time::timeout(Duration::from_secs(5), rx.wait_for(|v| v.is_none())).await.unwrap().unwrap();
        task.abort();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
