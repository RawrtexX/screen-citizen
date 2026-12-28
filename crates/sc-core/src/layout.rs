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
    /// Schiffe (Klassennamen wie `AEGS_Gladius`), für die dieses Layout gedacht ist.
    /// Erkennt der Server eines davon in der Game.log, wechselt das Panel hierher.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ships: Vec<String>,
    /// Sprache der Beschriftungen (`de`, `en`). Das Panel zeigt in der Auswahl nur Layouts
    /// ohne Sprache oder in der eingestellten Sprache.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Layout für unterwegs zu Fuß: Verlässt man das Schiff, wechselt das Panel hierher.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_foot: bool,
    /// Betriebsart, bei der das Panel hierher wechselt. Bekannt nur mit der offiziellen
    /// Telemetrie des Spiels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<LayoutMode>,
    pub pages: Vec<Page>,
    /// Eigene Handy-Oberfläche: freies Raster im Format 16:9, ohne Gruppen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<PhoneLayout>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LayoutMode {
    /// Ausdrücklich keine. Fehlt die Angabe bei einer mitgelieferten Vorlage, gilt deren Betriebsart.
    None,
    Mining,
    Salvage,
    Scan,
}

/// Mindest- und Höchstzahl Spalten der Handy-Oberfläche. Die Zeilenzahl ergibt sich aus 16:9.
pub const PHONE_COLUMNS: std::ops::RangeInclusive<u32> = 8..=24;
pub const PHONE_MAX_PAGES: usize = 8;
pub const PHONE_MAX_BUTTONS: usize = 300;

/// Zeilen des Handy-Rasters bei `columns` Spalten (quadratische Felder, 16:9).
pub fn phone_rows(columns: u32) -> u32 {
    (columns * 9 + 8) / 16
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PhoneLayout {
    /// Spalten des Rasters (8–24); die Zeilen folgen aus dem Format 16:9.
    #[serde(default = "default_phone_columns")]
    pub columns: u32,
    pub pages: Vec<PhonePage>,
}

fn default_phone_columns() -> u32 {
    16
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PhonePage {
    pub id: String,
    pub title: String,
    /// Seite für unterwegs zu Fuß: Das Handy springt hierher, wenn man das Schiff verlässt.
    /// Solche Seiten stehen immer vor den Schiffsseiten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub foot: bool,
    #[serde(default)]
    pub buttons: Vec<Button>,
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
    /// MFD-Farbthema: `auto` (folgt dem erkannten Schiff), ein Hersteller wie `drake`,
    /// oder leer für die eigenen Farben oben.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mfd: Option<String>,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            background: "#030609".into(),
            surface: "#1f262e".into(),
            accent: "#4aa8ff".into(),
            text: "#e7eff8".into(),
            radius: 14,
            font: "-apple-system, BlinkMacSystemFont, 'Inter Variable', 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif".into(),
            mfd: Some("auto".into()),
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
    /// Frühere Spaltenzahl der Handy-Ansicht. Wird ignoriert und nicht mehr gespeichert.
    #[serde(default, skip_serializing, rename = "phoneColumns")]
    pub _legacy_phone_columns: Option<serde_json::Value>,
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
    #[serde(default)]
    pub buttons: Vec<Button>,
    /// Optionales Power-Modul (Energieverteilung) in dieser Gruppe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<PowerModule>,
    /// Frühere Hilfsmittel (Timer, Notizen …) im Layout. Gibt es nicht mehr: alte Dateien werden
    /// gelesen, das Feld wird ignoriert und beim nächsten Speichern weggelassen.
    #[serde(default, skip_serializing, rename = "widget")]
    pub _legacy_widget: Option<serde_json::Value>,
}

/// Energieverteilung: eine Säule pro Komponente mit + und −.
///
/// Star Citizen meldet den echten Stand nicht nach außen. Das Panel zählt deshalb mit, was
/// gedrückt wurde, und begrenzt die Anzeige auf `total` und die Maxima aus dem Fitting.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PowerModule {
    #[serde(default = "default_power_id")]
    pub id: String,
    /// Segmente, die das Kraftwerk (Power Plant) liefert.
    pub total: u32,
    /// Taste, die im Spiel die Verteilung zurücksetzt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset: Option<KeyCombo>,
    /// Gesamt und Maxima automatisch aus den Schiffsdaten des erkannten Schiffs nehmen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
    /// Aktion im Spiel für „Zurücksetzen“ (z. B. `v_engineering_assignment_reset`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_action: Option<String>,
    pub components: Vec<PowerComponent>,
}

fn default_power_id() -> String {
    "power".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PowerComponent {
    pub id: String,
    pub label: String,
    /// Symbol: weapons, shields, thrusters, quantum, coolers, lifesupport, radar, tractor, other.
    #[serde(default)]
    pub icon: String,
    /// Höchstens nutzbare Segmente mit dem aktuellen Fitting.
    pub max: u32,
    /// Stand nach dem Einsteigen bzw. nach „Zurücksetzen“.
    #[serde(default)]
    pub start: u32,
    /// Taste für „mehr Energie“.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up: Option<KeyCombo>,
    /// Taste für „weniger Energie“.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub down: Option<KeyCombo>,
    /// Aktion im Spiel für „mehr“ (z. B. `v_engineering_assignment_weapons_increase`).
    /// Beim Import der Tastenbelegung wird daraus `up`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up_action: Option<String>,
    /// Aktion im Spiel für „weniger“.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub down_action: Option<String>,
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
    /// Eigene Akzentfarbe für diesen Knopf (Linie am oberen Rand). Ohne Angabe keine Linie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Symbol statt (oder vor) der Beschriftung, z. B. ein Emoji. Höchstens 8 Zeichen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Breite im Raster (Anzahl Spalten).
    #[serde(default = "default_span")]
    pub span: u32,
    /// Höhe im Raster (Anzahl Zeilen).
    #[serde(default = "default_span")]
    pub rows: u32,
    /// Feste Position im Raster (Spalte/Zeile, ab 1). Ohne Angabe wird der Knopf automatisch platziert.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub col: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row: Option<u32>,
    /// Frühere eigene Handy-Position am Knopf. Wird ignoriert und nicht mehr gespeichert.
    #[serde(default, skip_serializing, rename = "phone")]
    pub _legacy_phone: Option<serde_json::Value>,
    /// Aktion im Spiel (z. B. `v_toggle_landing_system`). Beim Import der Tastenbelegung
    /// wird daraus `key` (und bei Bedarf `mode`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Makro: weitere Tasten, die nach `key` der Reihe nach gedrückt werden.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub then: Vec<MacroStep>,
    /// Anzeige statt Knopf: zeigt Werte aus der offiziellen Telemetrie und löst nie etwas aus.
    /// `key` steht nur da, weil jeder Knopf eine Taste hat, und wird nicht gedrückt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<Show>,
    /// Aktion ohne Taste: geht nur direkt über die offizielle Schnittstelle. `key` ist dann nur
    /// ein Platzhalter und wird nie gedrückt.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub direct: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Show {
    Shields,
    Hull,
    Fuel,
    Quantum,
    Warnings,
    Contract,
    Flight,
    Countermeasures,
    Vitals,
    Place,
}

/// Ein weiterer Schritt eines Makros.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MacroStep {
    /// Pause vor diesem Schritt in Millisekunden.
    #[serde(default = "default_step_delay")]
    pub delay_ms: u64,
    pub key: KeyCombo,
    /// Wie lange die Taste gehalten wird. Ohne Angabe ein kurzer Tipp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_ms: Option<u64>,
    /// Aktion im Spiel; beim Import der Tastenbelegung wird daraus `key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Beschriftung für die Anzeige im Editor.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// Höchstens so viele weitere Schritte pro Makro.
pub const MAX_STEPS: usize = 20;
/// Längste Pause bzw. Haltezeit pro Schritt.
pub const MAX_STEP_MS: u64 = 10_000;
/// Längste Gesamtdauer eines Makros.
pub const MAX_MACRO_MS: u64 = 30_000;

fn default_step_delay() -> u64 {
    300
}

impl Button {
    /// Gesamtdauer des Makros (Pausen und Haltezeiten), ohne den ersten Tastendruck.
    pub fn macro_ms(&self) -> u64 {
        self.then.iter().map(|s| s.delay_ms + s.hold_ms.unwrap_or(0)).sum()
    }

    fn validate(&self) -> Result<(), LayoutError> {
        let err = |m: &str| Err(LayoutError::Macro(self.id.clone(), m.to_string()));
        if self.icon.as_deref().is_some_and(|i| !valid_icon(i)) {
            return Err(LayoutError::Icon(self.id.clone()));
        }
        if self.then.is_empty() {
            return Ok(());
        }
        if self.mode == PressMode::Hold {
            return err("ein Makro kann nicht „gedrückt halten“ sein");
        }
        if self.then.len() > MAX_STEPS {
            return err("höchstens 20 weitere Tasten");
        }
        if self.then.iter().any(|s| s.delay_ms > MAX_STEP_MS || s.hold_ms.unwrap_or(0) > MAX_STEP_MS || s.label.len() > 60) {
            return err("Pause und Haltezeit je höchstens 10 Sekunden");
        }
        if self.macro_ms() > MAX_MACRO_MS {
            return err("ein Makro darf höchstens 30 Sekunden dauern");
        }
        Ok(())
    }
}

/// Symbol: `ic:<name>` aus dem mitgelieferten Set oder höchstens 8 Zeichen (z. B. ein Emoji).
fn valid_icon(i: &str) -> bool {
    match i.strip_prefix("ic:") {
        Some(name) => (1..=24).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
        None => i.chars().count() <= 8,
    }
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
    #[error("Power-Modul {0}: {1}")]
    Power(String, String),
    #[error("ungültiger Schiffsname: {0}")]
    Ship(String),
    #[error("ungültiges Farbthema: {0}")]
    Mfd(String),
    #[error("Makro {0}: {1}")]
    Macro(String, String),
    #[error("Knopf {0}: Symbol höchstens 8 Zeichen")]
    Icon(String),
    #[error("Handy-Ansicht: {0}")]
    Phone(String),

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
        if self.ships.len() > 32 {
            return Err(LayoutError::Ship("höchstens 32 Schiffe pro Layout".into()));
        }
        for ship in &self.ships {
            let ok = !ship.is_empty()
                && ship.len() <= 64
                && ship.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
            if !ok {
                return Err(LayoutError::Ship(ship.clone()));
            }
        }
        if let Some(mfd) = &self.theme.mfd {
            let ok = !mfd.is_empty() && mfd.len() <= 24 && mfd.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            if !ok {
                return Err(LayoutError::Mfd(mfd.clone()));
            }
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
            for group in &page.groups {
                for id in group.buttons.iter().map(|b| b.id.clone()).chain(group.power.iter().flat_map(power_ids)) {
                    if !buttons.insert(id.clone()) {
                        return Err(LayoutError::DuplicateButton(id));
                    }
                }
                if let Some(power) = &group.power {
                    power.validate()?;
                }
                for b in &group.buttons {
                    b.validate()?;
                }
            }
        }
        if let Some(phone) = &self.phone {
            let err = |m: String| Err(LayoutError::Phone(m));
            if !PHONE_COLUMNS.contains(&phone.columns) {
                return err("Spaltenzahl muss zwischen 8 und 24 liegen".into());
            }
            if phone.pages.is_empty() || phone.pages.len() > PHONE_MAX_PAGES {
                return err("1 bis 8 Seiten".into());
            }
            let rows = phone_rows(phone.columns);
            let mut phone_pages = HashSet::new();
            for page in &phone.pages {
                if !phone_pages.insert(page.id.as_str()) {
                    return Err(LayoutError::DuplicatePage(page.id.clone()));
                }
                if page.buttons.len() > PHONE_MAX_BUTTONS {
                    return err(format!("Seite {}: höchstens {PHONE_MAX_BUTTONS} Knöpfe", page.id));
                }
                for b in &page.buttons {
                    if !buttons.insert(b.id.clone()) {
                        return Err(LayoutError::DuplicateButton(b.id.clone()));
                    }
                    b.validate()?;
                    let (col, row) = (b.col.unwrap_or(1), b.row.unwrap_or(1));
                    let fits = b.span >= 1 && b.rows >= 1 && col >= 1 && row >= 1 && col + b.span - 1 <= phone.columns && row + b.rows - 1 <= rows;
                    if !fits {
                        return err(format!("Knopf {} liegt außerhalb des Rasters", b.id));
                    }
                }
            }
        }
        Ok(())
    }

    /// Knopf mit dieser ID. Die + / − / Zurücksetzen-Knöpfe eines Power-Moduls haben
    /// die IDs `<komponente>.up`, `<komponente>.down` und `<modul>.reset`.
    pub fn button(&self, id: &str) -> Option<Button> {
        if let Some(b) = self.phone.iter().flat_map(|p| &p.pages).flat_map(|p| &p.buttons).find(|b| b.id == id) {
            return Some(b.clone());
        }
        let groups = self.pages.iter().flat_map(|p| &p.groups);
        for group in groups {
            if let Some(b) = group.buttons.iter().find(|b| b.id == id) {
                return Some(b.clone());
            }
            if let Some(power) = &group.power {
                if let Some(b) = power.button(id) {
                    return Some(b);
                }
            }
        }
        // Solange keine Handy-Oberfläche gestaltet wurde, leitet die Oberfläche sie aus den Seiten
        // ab. Die abgeleiteten Knöpfe heißen `ph-<Original>` und lösen denselben Knopf aus.
        if self.phone.is_none() {
            if let Some(original) = id.strip_prefix("ph-") {
                return self.button(original);
            }
        }
        None
    }
}

/// Ergebnis von [`Layout::apply_bindings`].
#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BindingReport {
    /// Knöpfe, deren Taste sich geändert hat: (Knopf-ID, neue Taste).
    pub changed: Vec<(String, String)>,
    /// Knöpfe, deren Aktion bekannt ist, die Taste aber schon stimmte.
    pub unchanged: usize,
    /// Knöpfe, deren Aktion im Spiel keine (sendbare) Taste hat.
    pub unbound: Vec<String>,
    /// Knöpfe mit einer Aktion, die wir nicht kennen.
    pub unknown: Vec<String>,
}

impl Layout {
    /// Tasten aller Knöpfe mit `action` an die Belegung im Spiel anpassen.
    pub fn apply_bindings(&mut self, actions: &std::collections::BTreeMap<String, crate::bindings::ResolvedAction>) -> BindingReport {
        let mut report = BindingReport::default();
        let mut resolve = |id: String, action: &Option<String>, current: Option<&KeyCombo>| -> Option<Option<KeyCombo>> {
            let action = action.as_ref()?;
            let Some(a) = actions.get(action) else {
                report.unknown.push(id);
                return None;
            };
            let Some(combo) = a.key.as_deref().and_then(|k| k.parse::<KeyCombo>().ok()) else {
                report.unbound.push(id);
                return None;
            };
            if current.map(|c| c.to_string()) == Some(combo.to_string()) {
                report.unchanged += 1;
                return None;
            }
            report.changed.push((id, combo.to_string()));
            Some(Some(combo))
        };
        type Resolve<'a> = &'a mut dyn FnMut(String, &Option<String>, Option<&KeyCombo>) -> Option<Option<KeyCombo>>;
        fn fix_button(
            b: &mut Button,
            actions: &std::collections::BTreeMap<String, crate::bindings::ResolvedAction>,
            resolve: Resolve,
        ) {
            let bound = b.action.as_deref().and_then(|a| actions.get(a)).is_some_and(|a| a.key.is_some());
            if b.direct && !bound {
                return;
            }
            if let Some(Some(k)) = resolve(b.id.clone(), &b.action, Some(&b.key)) {
                b.key = k;
                // Der Spieler hat dafür jetzt selbst eine Taste belegt.
                b.direct = false;
                if let Some((mode, ms)) = b.action.as_deref().and_then(|a| actions.get(a)).and_then(|a| crate::bindings::press_mode_for(&a.mode)) {
                    b.mode = mode;
                    // Ein Makro bleibt ein Tipp bzw. langer Druck; „halten“ geht dort nicht.
                    if !b.then.is_empty() && b.mode == PressMode::Hold {
                        b.mode = PressMode::Tap;
                    }
                    if ms > 0 {
                        b.hold_ms = ms;
                    }
                }
            }
            for (i, step) in b.then.iter_mut().enumerate() {
                if let Some(Some(k)) = resolve(format!("{}#{}", b.id, i + 2), &step.action, Some(&step.key)) {
                    step.key = k;
                    if let Some((PressMode::Long, ms)) = step.action.as_deref().and_then(|a| actions.get(a)).and_then(|a| crate::bindings::press_mode_for(&a.mode)) {
                        step.hold_ms = Some(ms);
                    }
                }
            }
        }
        for b in self.phone.iter_mut().flat_map(|p| p.pages.iter_mut()).flat_map(|p| p.buttons.iter_mut()) {
            fix_button(b, actions, &mut resolve);
        }
        for group in self.pages.iter_mut().flat_map(|p| p.groups.iter_mut()) {
            for b in &mut group.buttons {
                fix_button(b, actions, &mut resolve);
            }
            if let Some(power) = &mut group.power {
                if let Some(k) = resolve(format!("{}.reset", power.id), &power.reset_action, power.reset.as_ref()) {
                    power.reset = k;
                }
                for c in &mut power.components {
                    if let Some(k) = resolve(format!("{}.up", c.id), &c.up_action, c.up.as_ref()) {
                        c.up = k;
                    }
                    if let Some(k) = resolve(format!("{}.down", c.id), &c.down_action, c.down.as_ref()) {
                        c.down = k;
                    }
                }
            }
        }
        report
    }
}

fn power_ids(power: &PowerModule) -> Vec<String> {
    let mut ids = vec![format!("{}.reset", power.id)];
    for c in &power.components {
        ids.push(format!("{}.up", c.id));
        ids.push(format!("{}.down", c.id));
    }
    ids
}

impl PowerModule {
    fn validate(&self) -> Result<(), LayoutError> {
        let err = |msg: String| Err(LayoutError::Power(self.id.clone(), msg));
        if !(1..=64).contains(&self.total) {
            return err("total muss zwischen 1 und 64 liegen".into());
        }
        if self.components.is_empty() || self.components.len() > 16 {
            return err("1 bis 16 Komponenten erlaubt".into());
        }
        for c in &self.components {
            if !(1..=32).contains(&c.max) {
                return err(format!("{}: max muss zwischen 1 und 32 liegen", c.id));
            }
            if c.start > c.max {
                return err(format!("{}: start ist größer als max", c.id));
            }
        }
        Ok(())
    }

    fn button(&self, id: &str) -> Option<Button> {
        let synth = |key: &KeyCombo| Button {
            id: id.to_string(),
            label: id.to_string(),
            key: key.clone(),
            mode: PressMode::Tap,
            hold_ms: default_hold_ms(),
            toggle: false,
            color: None,
            icon: None,
            span: 1,
            rows: 1,
            col: None,
            row: None,
            _legacy_phone: None,
            action: None,
            then: Vec::new(),
            show: None,
            direct: false,
        };
        if id == format!("{}.reset", self.id) {
            return self.reset.as_ref().map(synth);
        }
        let (comp, dir) = id.rsplit_once('.')?;
        let c = self.components.iter().find(|c| c.id == comp)?;
        match dir {
            "up" => c.up.as_ref().map(synth),
            "down" => c.down.as_ref().map(synth),
            _ => None,
        }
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

    const POWER: &str = r#"{
        "name": "Power",
        "pages": [{ "id": "p", "title": "P", "groups": [{
            "power": { "total": 11, "reset": "F8", "components": [
                { "id": "weapons", "label": "Waffen", "icon": "weapons", "max": 6, "start": 3, "up": "F5", "down": "LAlt+F5" },
                { "id": "shields", "label": "Schilde", "max": 5, "up": "F7" }
            ]}
        }]}]
    }"#;

    #[test]
    fn power_module_buttons() {
        let l = Layout::from_json("p", POWER).unwrap();
        assert_eq!(l.button("weapons.up").unwrap().key.to_string(), "F5");
        assert_eq!(l.button("weapons.down").unwrap().key.to_string(), "LAlt+F5");
        assert!(l.button("shields.down").is_none(), "ohne Taste kein Knopf");
        assert_eq!(l.button("power.reset").unwrap().key.to_string(), "F8");
        assert!(l.button("weapons.sideways").is_none());
    }

    #[test]
    fn power_module_validation() {
        assert!(Layout::from_json("p", &POWER.replace("\"start\": 3", "\"start\": 9")).is_err());
        assert!(Layout::from_json("p", &POWER.replace("\"total\": 11", "\"total\": 0")).is_err());
        let clash = POWER.replace("\"id\": \"shields\"", "\"id\": \"weapons\"");
        assert!(matches!(Layout::from_json("p", &clash), Err(LayoutError::DuplicateButton(_))));
    }

    #[test]
    fn rejects_unknown_fields() {
        let json = MINIMAL.replace("\"label\": \"Fahrwerk\"", "\"lable\": \"Fahrwerk\"");
        assert!(Layout::from_json("t", &json).is_err());
    }

    #[test]
    fn ships_and_auto_power_roundtrip() {
        let json = r#"{"name":"G","ships":["AEGS_Gladius"],"pages":[{"id":"p","title":"P","groups":[
            {"title":"E","power":{"total":16,"auto":true,"components":[{"id":"w","label":"","icon":"weapons","max":2}]}}]}]}"#;
        let l = Layout::from_json("g", json).unwrap();
        assert_eq!(l.ships, vec!["AEGS_Gladius"]);
        assert!(l.pages[0].groups[0].power.as_ref().unwrap().auto);
        let out = serde_json::to_string(&l).unwrap();
        assert!(out.contains("\"auto\":true") && out.contains("AEGS_Gladius"));
        let bad = json.replace("AEGS_Gladius", "../x");
        assert!(matches!(Layout::from_json("g", &bad), Err(LayoutError::Ship(_))));
    }

    #[test]
    fn legacy_widgets_and_phone_places_are_ignored_and_dropped() {
        let json = r#"{"name":"W","pages":[{"id":"p","title":"P","phoneColumns":3,"groups":[
            {"title":"T","widget":{"type":"timer","presets":[{"label":"Raffinerie","minutes":90}]}},
            {"buttons":[{"id":"a","label":"A","key":"N","phone":{"col":1,"row":1,"span":2,"rows":2}}]}]}]}"#;
        let l = Layout::from_json("w", json).unwrap();
        let out = serde_json::to_string(&l).unwrap();
        assert!(!out.contains("widget") && !out.contains("phone") && !out.contains("timer"), "{out}");
    }

    #[test]
    fn macro_steps_validate_and_roundtrip() {
        let json = r#"{"name":"M","onFoot":true,"pages":[{"id":"p","title":"P","groups":[{"buttons":[
            {"id":"start","label":"Startklar","key":"U","then":[{"key":"I","delayMs":500},{"key":"N","holdMs":1200,"action":"v_toggle_landing_system"}]}]}]}]}"#;
        let l = Layout::from_json("m", json).unwrap();
        assert!(l.on_foot);
        let b = l.button("start").unwrap();
        assert_eq!(b.then.len(), 2);
        assert_eq!(b.then[0].delay_ms, 500);
        assert_eq!(b.then[1].delay_ms, 300, "Standardpause");
        assert_eq!(b.macro_ms(), 500 + 300 + 1200);
        let out = serde_json::to_string(&l).unwrap();
        assert!(out.contains(r#""onFoot":true"#) && out.contains(r#""then":["#));
        assert!(matches!(Layout::from_json("m", &json.replace("1200", "20000")), Err(LayoutError::Macro(..))));
        let hold = json.replace(r#""key":"U","#, r#""key":"U","mode":"hold","#);
        assert!(matches!(Layout::from_json("m", &hold), Err(LayoutError::Macro(..))));
        let plain = r#"{"name":"P","pages":[{"id":"p","title":"P","groups":[{"buttons":[{"id":"a","label":"A","key":"U"}]}]}]}"#;
        let out = serde_json::to_string(&Layout::from_json("p", plain).unwrap()).unwrap();
        assert!(!out.contains("then") && !out.contains("onFoot"), "leere Felder nicht speichern");
    }

    #[test]
    fn mfd_theme_roundtrip_and_validate() {
        let json = r##"{"name":"M","theme":{"background":"#000","surface":"#111","accent":"#f80","text":"#fff","radius":12,"font":"x","mfd":"drake"},
            "pages":[{"id":"p","title":"P","groups":[]}]}"##;
        let l = Layout::from_json("m", json).unwrap();
        assert_eq!(l.theme.mfd.as_deref(), Some("drake"));
        assert!(serde_json::to_string(&l).unwrap().contains(r#""mfd":"drake""#));
        let bad = json.replace("drake", "<script>");
        assert!(matches!(Layout::from_json("m", &bad), Err(LayoutError::Mfd(_))));
        let none = json.replace(r#","mfd":"drake""#, "");
        assert!(Layout::from_json("m", &none).unwrap().theme.mfd.is_none());
    }

    #[test]
    fn phone_pages_can_be_marked_as_on_foot() {
        let with = MINIMAL.replace("\"pages\"", r#""phone": { "columns": 16, "pages": [
            { "id": "f", "title": "Zu Fuß", "foot": true, "buttons": [{ "id": "ph-a", "label": "a", "key": "F2" }]},
            { "id": "s", "title": "Schiff", "buttons": [{ "id": "ph-b", "label": "b", "key": "F3" }]}]}, "pages""#);
        let l = Layout::from_json("t", &with).unwrap();
        let pages = &l.phone.as_ref().unwrap().pages;
        assert!(pages[0].foot && !pages[1].foot);
        let out = serde_json::to_string(&l).unwrap();
        assert_eq!(out.matches("\"foot\":true").count(), 1, "{out}");
    }

    #[test]
    fn derived_phone_buttons_resolve_until_a_phone_view_is_designed() {
        let l = Layout::from_json("t", MINIMAL).unwrap();
        assert_eq!(l.button("ph-gear").unwrap().label, "Fahrwerk");
        assert!(l.button("ph-nope").is_none());
        // mit eigener Handy-Oberfläche zählen nur deren Knöpfe
        let with = MINIMAL.replace("\"pages\"", r#""phone": { "columns": 16, "pages": [{ "id": "p1", "title": "x", "buttons": [{ "id": "ph-own", "label": "a", "key": "F2" }]}]}, "pages""#);
        let l = Layout::from_json("t", &with).unwrap();
        assert!(l.button("ph-gear").is_none());
        assert_eq!(l.button("ph-own").unwrap().label, "a");
    }

    #[test]
    fn phone_layout_validates_and_is_searchable() {
        let with = |phone: &str| MINIMAL.replace("\"pages\"", &format!("\"phone\": {phone}, \"pages\""));
        let ok = with(r##"{ "columns": 16, "pages": [{ "id": "p1", "title": "Flug", "buttons": [
            { "id": "ph-gear", "label": "Fahrwerk", "icon": "🛬", "key": "N", "col": 3, "row": 2, "span": 2, "rows": 2, "color": "#ff9a2e" }
        ]}]}"##);
        let l = Layout::from_json("t", &ok).unwrap();
        assert_eq!(l.button("ph-gear").unwrap().icon.as_deref(), Some("🛬"));
        assert_eq!(phone_rows(16), 9);
        assert_eq!(phone_rows(24), 14);
        // außerhalb des Rasters (16:9 bei 16 Spalten = 9 Zeilen)
        let out = with(r#"{ "columns": 16, "pages": [{ "id": "p1", "title": "x", "buttons": [
            { "id": "a", "label": "a", "key": "N", "col": 1, "row": 9, "span": 1, "rows": 2 } ]}]}"#);
        assert!(Layout::from_json("t", &out).is_err());
        // doppelte ID auch über PC- und Handy-Ansicht hinweg
        let dup = with(r#"{ "pages": [{ "id": "p1", "title": "x", "buttons": [{ "id": "gear", "label": "a", "key": "N" }]}]}"#);
        assert!(matches!(Layout::from_json("t", &dup), Err(LayoutError::DuplicateButton(_))));
        let cols = with(r#"{ "columns": 40, "pages": [{ "id": "p1", "title": "x" }]}"#);
        assert!(Layout::from_json("t", &cols).is_err());
        let icon = with(r#"{ "pages": [{ "id": "p1", "title": "x", "buttons": [{ "id": "i", "label": "a", "key": "N", "icon": "123456789" }]}]}"#);
        assert!(Layout::from_json("t", &icon).is_err());
        let set = |v: &str| with(&format!(r#"{{ "pages": [{{ "id": "p1", "title": "x", "buttons": [{{ "id": "i", "label": "a", "key": "N", "icon": "{v}" }}]}}]}}"#));
        assert!(Layout::from_json("t", &set("ic:landing-gear")).is_ok());
        assert!(Layout::from_json("t", &set("ic:Bad Name")).is_err());
        assert!(Layout::from_json("t", &set("ic:")).is_err());
    }
}
