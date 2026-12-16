//! Tastenbelegung von Star Citizen: Standardbelegung plus die eigenen Änderungen des
//! Spielers aus seiner `actionmaps.xml`.
//!
//! Die `actionmaps.xml` enthält nur, was der Spieler geändert hat. Für alles andere gilt die
//! Standardbelegung des Spiels, die als Tabelle beiliegt (`data/sc-default-bindings.json`).

use crate::keys::parse_key;
use crate::layout::PressMode;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct DefaultAction {
    pub map: String,
    pub action: String,
    /// Eingabe im Format des Spiels ohne `kb1_`, z. B. `lalt+n`.
    pub input: String,
    /// Aktivierungsmodus des Spiels (`tap`, `press`, `hold`, `delayed_press`, …).
    pub mode: String,
    pub category: String,
    pub label: String,
}

#[derive(Deserialize)]
struct DefaultFile {
    #[serde(rename = "gameVersion")]
    game_version: String,
    actions: Vec<DefaultAction>,
}

fn default_file() -> &'static DefaultFile {
    static FILE: OnceLock<DefaultFile> = OnceLock::new();
    FILE.get_or_init(|| {
        serde_json::from_str(include_str!("../data/sc-default-bindings.json")).expect("Standardbelegung ist gültig")
    })
}

/// Alle Aktionen der Standardbelegung (nur Tastatur).
pub fn defaults() -> &'static [DefaultAction] {
    &default_file().actions
}

/// Spielversion, aus der die Standardbelegung stammt.
pub fn defaults_version() -> &'static str {
    &default_file().game_version
}

const MODIFIERS: &[(&str, &str)] =
    &[("lctrl", "LCtrl"), ("rctrl", "RCtrl"), ("lshift", "LShift"), ("rshift", "RShift"), ("lalt", "LAlt"), ("ralt", "RAlt")];

/// Eingabe des Spiels (`lalt+n`, `kb1_f5+lalt`) in unsere Schreibweise (`LAlt+N`).
/// `None` für Maus, Mausrad, Achsen und Tasten, die wir nicht senden können.
pub fn sc_input_to_combo(input: &str) -> Option<String> {
    let input = input.trim();
    let input = input.strip_prefix("kb1_").or_else(|| input.strip_prefix("kb2_")).unwrap_or(input);
    if input.is_empty() {
        return None;
    }
    let mut mods = Vec::new();
    let mut keys = Vec::new();
    for raw in input.split('+') {
        let token = raw.trim().to_ascii_lowercase();
        if let Some((_, name)) = MODIFIERS.iter().find(|(t, _)| *t == token) {
            mods.push(name.to_string());
            continue;
        }
        let name = match token.as_str() {
            "]" => "RBracket".to_string(),
            "[" => "LBracket".to_string(),
            t => {
                let key = parse_key(t).ok()?;
                // Kanonischen Namen aus der Tabelle verwenden (z. B. "n" → "N").
                crate::keys::key_name(key)?.to_string()
            }
        };
        keys.push(name);
    }
    // Eine Kombination nur aus Modifikatoren (z. B. "lshift") ist eine normale Taste.
    if keys.is_empty() {
        keys = std::mem::take(&mut mods);
    }
    if keys.len() != 1 {
        return None;
    }
    mods.extend(keys);
    Some(mods.join("+"))
}

/// Passender Drück-Modus für einen Aktivierungsmodus des Spiels.
/// `None`: einfacher Tipp genügt, den Modus des Knopfs nicht ändern.
pub fn press_mode_for(mode: &str) -> Option<(PressMode, u64)> {
    match mode {
        "delayed_press" | "delayed_hold" => Some((PressMode::Long, 800)),
        "delayed_press_medium" => Some((PressMode::Long, 1500)),
        "delayed_press_long" | "delayed_hold_long" => Some((PressMode::Long, 2500)),
        "hold" | "hold_no_retrigger" | "hold_toggle" | "delayed_hold_no_retrigger" => Some((PressMode::Hold, 0)),
        _ => None,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BindingsError {
    #[error("actionmaps.xml ist kein gültiges XML: {0}")]
    Xml(#[from] roxmltree::Error),
    #[error("actionmaps.xml enthält kein Profil")]
    NoProfile,
}

/// Tastatur-Änderungen aus einer `actionmaps.xml`: Aktion → neue Eingabe
/// (`None` = im Spiel bewusst ohne Taste).
pub fn parse_actionmaps(xml: &str) -> Result<HashMap<String, Option<String>>, BindingsError> {
    let opts = roxmltree::ParsingOptions { allow_dtd: false, ..Default::default() };
    let doc = roxmltree::Document::parse_with_options(xml, opts)?;
    let profiles: Vec<_> = doc.descendants().filter(|n| n.has_tag_name("ActionProfiles")).collect();
    let profile = profiles
        .iter()
        .find(|p| p.attribute("profileName") == Some("default"))
        .or(profiles.first())
        .ok_or(BindingsError::NoProfile)?;
    let mut out = HashMap::new();
    for action in profile.descendants().filter(|n| n.has_tag_name("action")) {
        let Some(name) = action.attribute("name") else { continue };
        for rebind in action.children().filter(|n| n.has_tag_name("rebind")) {
            let Some(input) = rebind.attribute("input") else { continue };
            if !input.starts_with("kb") {
                continue;
            }
            let rest = input.split_once('_').map(|(_, r)| r.trim()).unwrap_or("");
            out.insert(name.to_string(), if rest.is_empty() { None } else { Some(rest.to_string()) });
        }
    }
    Ok(out)
}

/// Aufgelöste Belegung einer Aktion.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedAction {
    pub action: String,
    pub label: String,
    pub category: String,
    /// Taste in unserer Schreibweise, `None` wenn ohne Taste oder nicht sendbar (Maus).
    pub key: Option<String>,
    /// Eingabe so, wie das Spiel sie schreibt.
    pub input: Option<String>,
    pub mode: String,
    /// Vom Spieler geändert (aus der actionmaps.xml).
    pub custom: bool,
}

/// Standardbelegung mit den Änderungen des Spielers.
pub fn resolve(rebinds: &HashMap<String, Option<String>>) -> BTreeMap<String, ResolvedAction> {
    let mut out = BTreeMap::new();
    for d in defaults() {
        if out.contains_key(&d.action) {
            continue;
        }
        let (input, custom) = match rebinds.get(&d.action) {
            Some(r) => (r.clone(), true),
            None => (Some(d.input.clone()), false),
        };
        out.insert(
            d.action.clone(),
            ResolvedAction {
                action: d.action.clone(),
                label: d.label.clone(),
                category: d.category.clone(),
                key: input.as_deref().and_then(sc_input_to_combo),
                input,
                mode: d.mode.clone(),
                custom,
            },
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_inputs() {
        assert_eq!(sc_input_to_combo("n").as_deref(), Some("N"));
        assert_eq!(sc_input_to_combo("lalt+n").as_deref(), Some("LAlt+N"));
        assert_eq!(sc_input_to_combo("f5+lalt").as_deref(), Some("LAlt+F5"));
        assert_eq!(sc_input_to_combo("kb1_np_5").as_deref(), Some("Num5"));
        assert_eq!(sc_input_to_combo("lshift").as_deref(), Some("LShift"));
        assert_eq!(sc_input_to_combo("ralt+K").as_deref(), Some("RAlt+K"));
        assert_eq!(sc_input_to_combo("mouse1"), None);
        assert_eq!(sc_input_to_combo("lalt+mwheel_up"), None);
        assert_eq!(sc_input_to_combo(""), None);
    }

    #[test]
    fn defaults_load_and_most_are_sendable() {
        let all = defaults();
        assert!(all.len() > 300);
        let sendable = all.iter().filter(|a| sc_input_to_combo(&a.input).is_some()).count();
        assert!(sendable * 10 > all.len() * 8, "{sendable} von {}", all.len());
        assert!(all.iter().any(|a| a.action == "v_toggle_landing_system" && a.input == "n"));
    }

    const XML: &str = r#"<?xml version="1.0"?>
<ActionMaps>
 <ActionProfiles version="1" optionsVersion="2" rebindVersion="2" profileName="default">
  <deviceoptions name="x"/>
  <actionmap name="spaceship_movement">
   <action name="v_toggle_landing_system">
    <rebind input="kb1_lalt+g"/>
   </action>
   <action name="v_autoland">
    <rebind input="kb1_ "/>
   </action>
   <action name="v_strafe_up">
    <rebind input="js1_button3"/>
   </action>
  </actionmap>
 </ActionProfiles>
</ActionMaps>"#;

    #[test]
    fn parses_rebinds_and_merges() {
        let r = parse_actionmaps(XML).unwrap();
        assert_eq!(r.get("v_toggle_landing_system"), Some(&Some("lalt+g".to_string())));
        assert_eq!(r.get("v_autoland"), Some(&None));
        assert!(!r.contains_key("v_strafe_up"), "Joystick wird ignoriert");
        let all = resolve(&r);
        let gear = &all["v_toggle_landing_system"];
        assert_eq!(gear.key.as_deref(), Some("LAlt+G"));
        assert!(gear.custom);
        assert_eq!(all["v_autoland"].key, None);
        assert_eq!(all["v_power_toggle"].key.as_deref(), Some("U"));
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_actionmaps("kein xml").is_err());
        assert!(matches!(parse_actionmaps("<ActionMaps/>"), Err(BindingsError::NoProfile)));
        // Keine externen Entitäten / DTDs.
        assert!(parse_actionmaps(r#"<!DOCTYPE x [<!ENTITY a "b">]><ActionMaps/>"#).is_err());
    }
}
