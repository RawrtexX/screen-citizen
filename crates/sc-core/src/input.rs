//! Eingabe-Backends: schicken Tastendrücke an das Betriebssystem.
//!
//! Wichtig: Es wird nur simuliert, was eine echte Tastatur auch kann. Kein Zugriff auf den
//! Spielprozess, keine Injektion.

use crate::keys::{Key, KeyCombo};
use std::sync::Arc;

pub trait InputBackend: Send + Sync {
    fn name(&self) -> &'static str;
    fn key(&self, key: Key, down: bool) -> std::io::Result<()>;
}

/// Drückt alle Tasten einer Kombination der Reihe nach.
pub fn combo_down(backend: &dyn InputBackend, combo: &KeyCombo) -> std::io::Result<()> {
    for key in &combo.keys {
        backend.key(*key, true)?;
    }
    Ok(())
}

/// Lässt alle Tasten einer Kombination in umgekehrter Reihenfolge los.
pub fn combo_up(backend: &dyn InputBackend, combo: &KeyCombo) -> std::io::Result<()> {
    let mut result = Ok(());
    for key in combo.keys.iter().rev() {
        // Auch bei Fehlern alle Tasten loslassen, damit nichts „hängen“ bleibt.
        if let Err(e) = backend.key(*key, false) {
            result = Err(e);
        }
    }
    result
}

/// Schreibt Tastendrücke nur ins Log. Für Tests und für Systeme ohne echtes Backend.
#[derive(Default)]
pub struct LogBackend;

impl InputBackend for LogBackend {
    fn name(&self) -> &'static str {
        "log"
    }
    fn key(&self, key: Key, down: bool) -> std::io::Result<()> {
        tracing::info!(
            scancode = format_args!("{:#04x}", key.scancode),
            extended = key.extended,
            "{}",
            if down { "Taste runter" } else { "Taste hoch" }
        );
        Ok(())
    }
}

#[cfg(windows)]
pub use windows_backend::SendInputBackend;

#[cfg(windows)]
mod windows_backend {
    use super::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    };

    /// Windows `SendInput` mit Scancodes. DirectInput-Spiele lesen Scancodes,
    /// virtuelle Tastencodes würden ignoriert.
    #[derive(Default)]
    pub struct SendInputBackend;

    impl InputBackend for SendInputBackend {
        fn name(&self) -> &'static str {
            "windows-sendinput"
        }

        fn key(&self, key: Key, down: bool) -> std::io::Result<()> {
            let mut flags = KEYEVENTF_SCANCODE;
            if key.extended {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if !down {
                flags |= KEYEVENTF_KEYUP;
            }
            let input = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: key.scancode,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };
            // SAFETY: ein gültiges INPUT-Array der Länge 1 mit korrekter Strukturgröße.
            let sent = unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) };
            if sent == 1 {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error())
            }
        }
    }
}

/// Das passende Backend für dieses System.
pub fn default_backend() -> Arc<dyn InputBackend> {
    #[cfg(windows)]
    {
        Arc::new(SendInputBackend)
    }
    #[cfg(not(windows))]
    {
        tracing::warn!("Kein Eingabe-Backend für dieses System, Tastendrücke werden nur protokolliert");
        Arc::new(LogBackend)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    pub struct Recorder(pub Mutex<Vec<(u16, bool)>>);

    impl InputBackend for Recorder {
        fn name(&self) -> &'static str {
            "recorder"
        }
        fn key(&self, key: Key, down: bool) -> std::io::Result<()> {
            self.0.lock().unwrap().push((key.scancode, down));
            Ok(())
        }
    }

    #[test]
    fn combo_presses_in_order_and_releases_reversed() {
        let rec = Recorder::default();
        let combo: KeyCombo = "LAlt+N".parse().unwrap();
        combo_down(&rec, &combo).unwrap();
        combo_up(&rec, &combo).unwrap();
        assert_eq!(
            *rec.0.lock().unwrap(),
            vec![(0x38, true), (0x31, true), (0x31, false), (0x38, false)]
        );
    }
}
