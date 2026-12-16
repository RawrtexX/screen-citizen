//! Laden der Layout-Dateien aus dem Layout-Ordner.

use sc_core::Layout;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Mitgelieferte Beispiel-Layouts. Werden beim ersten Start in den Layout-Ordner kopiert,
/// danach gehören die Dateien dem Nutzer.
pub const BUNDLED: &[(&str, &str)] = &[
    ("standard.json", include_str!("../../../layouts/standard.json")),
    ("mining.json", include_str!("../../../layouts/mining.json")),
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
            Ok(layout) => {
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
