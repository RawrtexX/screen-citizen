//! Layout-Format: ein Layout beschreibt ein Panel (z. B. für ein Schiff) mit Seiten,
//! Gruppen und Knöpfen sowie dem Farbschema.

use crate::keys::KeyCombo;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Layout {
    /// Kurzer, eindeutiger Name, z. B. `cutlass-black`. Wird aus dem Dateinamen gesetzt.
    #[serde(default)]
    pub id: String,
    /// Anzeigename, z. B. „Drake Cutlass Black“.
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub theme: Theme,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Theme {
    pub background: String,
    pub surface: String,
    pub accent: String,
    pub text: String,
    /// Eckenradius der Knöpfe in Pixeln.
    pub radius: u32,
    pub font: String,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            background: "#071019".into(),
            surface: "#10212e".into(),
            accent: "#36c6f4".into(),
            text: "#d7f2ff".into(),
            radius: 10,
            font: "system-ui, sans-serif".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Page {
    pub id: String,
    pub title: String,
    /// Anzahl Spalten im Knopf-Raster.
    #[serde(default = "default_columns")]
    pub columns: u32,
    pub groups: Vec<Group>,
}

fn default_columns() -> u32 {
    4
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Group {
    #[serde(default)]
    pub title: String,
    pub buttons: Vec<Button>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Button {
    pub id: String,
    pub label: String,
    /// Tastenkombination, z. B. `N` oder `LAlt+N`.
    pub key: KeyCombo,
    #[serde(default)]
    pub mode: PressMode,
    /// Nur für `mode: "long"`: wie lange die Taste gehalten wird.
    #[serde(default = "default_hold_ms")]
    pub hold_ms: u64,
    /// Knopf merkt sich optisch „an/aus“. Der echte Zustand im Spiel ist nicht bekannt.
    #[serde(default)]
    pub toggle: bool,
    /// Eigene Akzentfarbe für diesen Knopf.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Breite im Raster (Anzahl Spalten).
    #[serde(default = "default_span")]
    pub span: u32,
}

fn default_hold_ms() -> u64 {
    1000
}
fn default_span() -> u32 {
    1
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PressMode {
    /// Kurz drücken.
    #[default]
    Tap,
    /// Taste bleibt gedrückt, solange der Finger auf dem Knopf liegt.
    Hold,
    /// Taste wird für `holdMs` gehalten (für Aktionen, die im Spiel langes Drücken brauchen).
    Long,
}

#[derive(Debug, thiserror::Error)]
pub enum LayoutError {
    #[error("ungültiges JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Knopf-ID doppelt: {0}")]
    DuplicateButton(String),
    #[error("Seiten-ID doppelt: {0}")]
    DuplicatePage(String),
    #[error("Seite {0}: Spaltenzahl muss zwischen 1 und 12 liegen")]
    Columns(String),
    #[error("Layout hat keine Seiten")]
    NoPages,
}

impl Layout {
    pub fn from_json(id: &str, json: &str) -> Result<Layout, LayoutError> {
        let mut layout: Layout = serde_json::from_str(json)?;
        layout.id = id.to_string();
        layout.validate()?;
        Ok(layout)
    }

    pub fn validate(&self) -> Result<(), LayoutError> {
        if self.pages.is_empty() {
            return Err(LayoutError::NoPages);
        }
        let mut pages = HashSet::new();
        let mut buttons = HashSet::new();
        for page in &self.pages {
            if !pages.insert(page.id.as_str()) {
                return Err(LayoutError::DuplicatePage(page.id.clone()));
            }
            if !(1..=12).contains(&page.columns) {
                return Err(LayoutError::Columns(page.id.clone()));
            }
            for button in page.groups.iter().flat_map(|g| &g.buttons) {
                if !buttons.insert(button.id.as_str()) {
                    return Err(LayoutError::DuplicateButton(button.id.clone()));
                }
            }
        }
        Ok(())
    }

    pub fn button(&self, id: &str) -> Option<&Button> {
        self.pages
            .iter()
            .flat_map(|p| &p.groups)
            .flat_map(|g| &g.buttons)
            .find(|b| b.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"{
        "name": "Test",
        "pages": [{ "id": "a", "title": "A", "groups": [
            { "buttons": [
                { "id": "gear", "label": "Fahrwerk", "key": "N" },
                { "id": "exit", "label": "Aussteigen", "key": "Y", "mode": "long", "holdMs": 1500 }
            ]}
        ]}]
    }"#;

    #[test]
    fn parses_with_defaults() {
        let l = Layout::from_json("test", MINIMAL).unwrap();
        assert_eq!(l.id, "test");
        assert_eq!(l.pages[0].columns, 4);
        let gear = l.button("gear").unwrap();
        assert_eq!(gear.mode, PressMode::Tap);
        assert_eq!(gear.span, 1);
        assert_eq!(l.button("exit").unwrap().hold_ms, 1500);
        assert_eq!(l.theme.accent, Theme::default().accent);
    }

    #[test]
    fn rejects_duplicate_buttons() {
        let json = MINIMAL.replace("\"exit\"", "\"gear\"");
        assert!(matches!(Layout::from_json("t", &json), Err(LayoutError::DuplicateButton(_))));
    }

    #[test]
    fn rejects_bad_key() {
        let json = MINIMAL.replace("\"key\": \"N\"", "\"key\": \"Hyper+N\"");
        assert!(matches!(Layout::from_json("t", &json), Err(LayoutError::Json(_))));
    }

    #[test]
    fn rejects_unknown_fields() {
        let json = MINIMAL.replace("\"label\": \"Fahrwerk\"", "\"lable\": \"Fahrwerk\"");
        assert!(Layout::from_json("t", &json).is_err());
    }
}
