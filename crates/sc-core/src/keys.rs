//! Tastennamen ↔ Scancodes (Set 1), wie sie DirectInput-Spiele wie Star Citizen erwarten.
//!
//! Eine Tastenkombination wird als Text geschrieben, z. B. `"N"`, `"LAlt+N"` oder `"RCtrl+F1"`.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Eine einzelne Taste als Scancode. `extended` steht für das Präfix 0xE0
/// (rechte Alt/Strg, Pfeiltasten, Einfg/Entf usw.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    pub scancode: u16,
    pub extended: bool,
}

const fn k(scancode: u16) -> Key {
    Key { scancode, extended: false }
}
const fn e(scancode: u16) -> Key {
    Key { scancode, extended: true }
}

/// Bekannte Tastennamen. Buchstaben folgen dem US-Layout der Scancodes,
/// so wie Star Citizen sie in seinen Keybind-Dateien benennt (z. B. `y` ist die Taste rechts neben `t`).
const KEYS: &[(&str, Key)] = &[
    ("Esc", k(0x01)),
    ("1", k(0x02)), ("2", k(0x03)), ("3", k(0x04)), ("4", k(0x05)), ("5", k(0x06)),
    ("6", k(0x07)), ("7", k(0x08)), ("8", k(0x09)), ("9", k(0x0A)), ("0", k(0x0B)),
    ("Minus", k(0x0C)), ("Equals", k(0x0D)), ("Backspace", k(0x0E)), ("Tab", k(0x0F)),
    ("Q", k(0x10)), ("W", k(0x11)), ("E", k(0x12)), ("R", k(0x13)), ("T", k(0x14)),
    ("Y", k(0x15)), ("U", k(0x16)), ("I", k(0x17)), ("O", k(0x18)), ("P", k(0x19)),
    ("LBracket", k(0x1A)), ("RBracket", k(0x1B)), ("Enter", k(0x1C)), ("LCtrl", k(0x1D)),
    ("A", k(0x1E)), ("S", k(0x1F)), ("D", k(0x20)), ("F", k(0x21)), ("G", k(0x22)),
    ("H", k(0x23)), ("J", k(0x24)), ("K", k(0x25)), ("L", k(0x26)), ("Semicolon", k(0x27)),
    ("Apostrophe", k(0x28)), ("Grave", k(0x29)), ("LShift", k(0x2A)), ("Backslash", k(0x2B)),
    ("Z", k(0x2C)), ("X", k(0x2D)), ("C", k(0x2E)), ("V", k(0x2F)), ("B", k(0x30)),
    ("N", k(0x31)), ("M", k(0x32)), ("Comma", k(0x33)), ("Period", k(0x34)), ("Slash", k(0x35)),
    ("RShift", k(0x36)), ("NumMultiply", k(0x37)), ("LAlt", k(0x38)), ("Space", k(0x39)),
    ("CapsLock", k(0x3A)),
    ("F1", k(0x3B)), ("F2", k(0x3C)), ("F3", k(0x3D)), ("F4", k(0x3E)), ("F5", k(0x3F)),
    ("F6", k(0x40)), ("F7", k(0x41)), ("F8", k(0x42)), ("F9", k(0x43)), ("F10", k(0x44)),
    ("NumLock", k(0x45)), ("ScrollLock", k(0x46)),
    ("Num7", k(0x47)), ("Num8", k(0x48)), ("Num9", k(0x49)), ("NumMinus", k(0x4A)),
    ("Num4", k(0x4B)), ("Num5", k(0x4C)), ("Num6", k(0x4D)), ("NumPlus", k(0x4E)),
    ("Num1", k(0x4F)), ("Num2", k(0x50)), ("Num3", k(0x51)), ("Num0", k(0x52)),
    ("NumPeriod", k(0x53)), ("F11", k(0x57)), ("F12", k(0x58)),
    ("NumEnter", e(0x1C)), ("RCtrl", e(0x1D)), ("NumDivide", e(0x35)), ("RAlt", e(0x38)),
    ("Home", e(0x47)), ("Up", e(0x48)), ("PageUp", e(0x49)), ("Left", e(0x4B)),
    ("Right", e(0x4D)), ("End", e(0x4F)), ("Down", e(0x50)), ("PageDown", e(0x51)),
    ("Insert", e(0x52)), ("Delete", e(0x53)),
];

/// Weitere Schreibweisen, u. a. die aus Star Citizens `actionmaps.xml` (`lalt`, `np_1`, `f1` …).
const ALIASES: &[(&str, &str)] = &[
    ("escape", "Esc"), ("return", "Enter"), ("lcontrol", "LCtrl"), ("rcontrol", "RCtrl"),
    ("ctrl", "LCtrl"), ("alt", "LAlt"), ("shift", "LShift"), ("altgr", "RAlt"),
    ("np_0", "Num0"), ("np_1", "Num1"), ("np_2", "Num2"), ("np_3", "Num3"), ("np_4", "Num4"),
    ("np_5", "Num5"), ("np_6", "Num6"), ("np_7", "Num7"), ("np_8", "Num8"), ("np_9", "Num9"),
    ("np_add", "NumPlus"), ("np_subtract", "NumMinus"), ("np_multiply", "NumMultiply"),
    ("np_divide", "NumDivide"), ("np_period", "NumPeriod"), ("np_enter", "NumEnter"),
    ("pgup", "PageUp"), ("pgdn", "PageDown"), ("del", "Delete"), ("ins", "Insert"),
    ("backspace", "Backspace"), ("space", "Space"), ("tab", "Tab"),
];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KeyError {
    #[error("unbekannte Taste: {0:?}")]
    Unknown(String),
    #[error("leere Tastenkombination")]
    Empty,
}

pub fn parse_key(name: &str) -> Result<Key, KeyError> {
    let name = name.trim();
    let canonical = ALIASES
        .iter()
        .find(|(alias, _)| alias.eq_ignore_ascii_case(name))
        .map(|(_, canon)| *canon)
        .unwrap_or(name);
    KEYS.iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(canonical))
        .map(|(_, key)| *key)
        .ok_or_else(|| KeyError::Unknown(name.to_string()))
}

/// Eine Kombination wie `LAlt+N`: alle Tasten werden der Reihe nach gedrückt
/// und in umgekehrter Reihenfolge losgelassen.
/// Kanonischer Name einer Taste (z. B. `N`, `LAlt`).
pub fn key_name(key: Key) -> Option<&'static str> {
    KEYS.iter().find(|(_, k)| *k == key).map(|(n, _)| *n)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyCombo {
    text: String,
    pub keys: Vec<Key>,
}

impl FromStr for KeyCombo {
    type Err = KeyError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() {
            return Err(KeyError::Empty);
        }
        let keys = s.split('+').map(parse_key).collect::<Result<Vec<_>, _>>()?;
        Ok(KeyCombo { text: s.to_string(), keys })
    }
}

impl fmt::Display for KeyCombo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Serialize for KeyCombo {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.text)
    }
}

impl<'de> Deserialize<'de> for KeyCombo {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_key_case_insensitive() {
        assert_eq!(parse_key("n").unwrap(), k(0x31));
        assert_eq!(parse_key("F1").unwrap(), k(0x3B));
    }

    #[test]
    fn parses_extended_and_aliases() {
        assert_eq!(parse_key("RAlt").unwrap(), e(0x38));
        assert_eq!(parse_key("np_enter").unwrap(), e(0x1C));
        assert_eq!(parse_key("lalt").unwrap(), k(0x38));
    }

    #[test]
    fn parses_combo() {
        let c: KeyCombo = "LAlt + N".parse().unwrap();
        assert_eq!(c.keys, vec![k(0x38), k(0x31)]);
    }

    #[test]
    fn rejects_unknown() {
        assert!(matches!("LAlt+Foo".parse::<KeyCombo>(), Err(KeyError::Unknown(_))));
        assert_eq!("".parse::<KeyCombo>(), Err(KeyError::Empty));
    }
}
