//! Laden der Layout-Dateien aus dem Layout-Ordner.

use sc_core::{Layout, LayoutMode};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Mitgelieferte Beispiel-Layouts. Werden beim ersten Start in den Layout-Ordner kopiert,
/// danach gehören die Dateien dem Nutzer.
pub const BUNDLED: &[(&str, &str)] = &[
    ("standard.json", include_str!("../../../layouts/standard.json")),
    ("standard-en.json", include_str!("../../../layouts/standard-en.json")),
    ("mining.json", include_str!("../../../layouts/mining.json")),
    ("mining-en.json", include_str!("../../../layouts/mining-en.json")),
    ("salvage.json", include_str!("../../../layouts/salvage.json")),
    ("salvage-en.json", include_str!("../../../layouts/salvage-en.json")),
    ("zu-fuss.json", include_str!("../../../layouts/zu-fuss.json")),
    ("on-foot.json", include_str!("../../../layouts/on-foot.json")),
];

/// Ordner für Schlüssel, Zertifikat und Layouts.
pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("", "", "Screen Citizen")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn default_dir() -> PathBuf {
    data_dir().join("layouts")
}

/// Erlaubte Layout-IDs (= Dateinamen): Kleinbuchstaben, Ziffern, `-` und `_`.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Speichert ein Layout als formatiertes JSON. Schreibt erst in eine Hilfsdatei und
/// benennt sie dann um, damit bei einem Absturz keine halbe Datei übrig bleibt.
pub fn save(dir: &Path, layout: &Layout) -> std::io::Result<()> {
    let mut value = serde_json::to_value(layout).map_err(std::io::Error::other)?;
    if let Some(obj) = value.as_object_mut() {
        obj.remove("id"); // Die ID ist der Dateiname.
    }
    let json = serde_json::to_string_pretty(&value).map_err(std::io::Error::other)?;
    let tmp = dir.join(format!(".{}.json.tmp", layout.id));
    std::fs::write(&tmp, json + "\n")?;
    std::fs::rename(tmp, dir.join(format!("{}.json", layout.id)))
}

pub fn delete(dir: &Path, id: &str) -> std::io::Result<()> {
    std::fs::remove_file(dir.join(format!("{id}.json")))
}

/// Legt den Ordner an und kopiert die Beispiele hinein, wenn er noch leer ist.
pub fn ensure_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let has_json = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .any(|e| e.path().extension().is_some_and(|x| x == "json"));
    if !has_json {
        for (name, content) in BUNDLED {
            std::fs::write(dir.join(name), content)?;
        }
        tracing::info!(dir = %dir.display(), "Beispiel-Layouts angelegt");
    }
    Ok(())
}

pub struct LoadResult {
    pub layouts: BTreeMap<String, Layout>,
    /// Dateien, die nicht geladen werden konnten, mit Fehlermeldung.
    pub errors: Vec<(String, String)>,
}

/// Kopien der Vorlagen aus älteren Versionen kennen die Betriebsart noch nicht.
fn bundled_mode(id: &str) -> Option<LayoutMode> {
    match id {
        "mining" | "mining-en" => Some(LayoutMode::Mining),
        "salvage" | "salvage-en" => Some(LayoutMode::Salvage),
        _ => None,
    }
}

pub fn load_all(dir: &Path) -> LoadResult {
    let mut layouts = BTreeMap::new();
    let mut errors = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            errors.push((dir.display().to_string(), e.to_string()));
            return LoadResult { layouts, errors };
        }
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let Some(id) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else {
            continue;
        };
        let file = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|json| Layout::from_json(&id, &json).map_err(|e| e.to_string()))
        {
            Ok(mut layout) => {
                if layout.mode.is_none() {
                    layout.mode = bundled_mode(&id);
                }
                layouts.insert(id, layout);
            }
            Err(e) => {
                tracing::warn!(%file, error = %e, "Layout konnte nicht geladen werden");
                errors.push((file, e));
            }
        }
    }
    LoadResult { layouts, errors }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_layouts_are_valid() {
        for (name, json) in BUNDLED {
            let id = name.trim_end_matches(".json");
            Layout::from_json(id, json).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }

    #[test]
    fn ids_are_restricted_to_safe_file_names() {
        assert!(valid_id("cutlass-black_2"));
        assert!(!valid_id(""));
        assert!(!valid_id("../etc"));
        assert!(!valid_id("Cutlass"));
        assert!(!valid_id("a b"));
    }

    #[test]
    fn save_round_trips() {
        let dir = std::env::temp_dir().join(format!("sc-save-{}", crate::security::random_token()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut layout = Layout::from_json("standard", BUNDLED[0].1).unwrap();
        layout.id = "kopie".into();
        layout.name = "Kopie".into();
        save(&dir, &layout).unwrap();
        let loaded = load_all(&dir);
        assert!(loaded.errors.is_empty(), "{:?}", loaded.errors);
        assert_eq!(loaded.layouts["kopie"].name, "Kopie");
        delete(&dir, "kopie").unwrap();
        assert!(load_all(&dir).layouts.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn old_copies_of_bundled_layouts_get_their_mode() {
        let dir = std::env::temp_dir().join(format!("sc-mode-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, json) in BUNDLED {
            let id = name.trim_end_matches(".json");
            let mut l = Layout::from_json(id, json).unwrap();
            assert_eq!(l.mode, bundled_mode(id), "{name}");
            l.mode = None;
            save(&dir, &l).unwrap();
        }
        let mut layouts = load_all(&dir).layouts;
        assert_eq!(layouts["mining"].mode, Some(LayoutMode::Mining));
        assert_eq!(layouts["standard"].mode, None);
        // Bewusst abgeschaltet bleibt abgeschaltet.
        let l = layouts.get_mut("mining").unwrap();
        l.mode = Some(LayoutMode::None);
        save(&dir, l).unwrap();
        assert_eq!(load_all(&dir).layouts["mining"].mode, Some(LayoutMode::None));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn ensure_dir_copies_bundled_once_and_load_reports_errors() {
        let dir = std::env::temp_dir().join(format!("sc-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        ensure_dir(&dir).unwrap();
        std::fs::write(dir.join("kaputt.json"), "{").unwrap();
        ensure_dir(&dir).unwrap();
        let result = load_all(&dir);
        assert_eq!(result.layouts.len(), BUNDLED.len());
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].0, "kaputt.json");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
