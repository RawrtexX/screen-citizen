//! Die Passphrase aus den Spieloptionen: prüfen und geschützt auf dem PC ablegen.

use std::fmt;
use std::io;
use std::path::PathBuf;

const MAX_LEN: usize = 128;

/// Geprüfte Passphrase. Erscheint nie im Klartext in Protokollen.
#[derive(Clone, PartialEq, Eq)]
pub struct Passphrase(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PassphraseError {
    #[error("Die Passphrase ist leer.")]
    Empty,
    #[error("Die Passphrase ist länger als {MAX_LEN} Zeichen.")]
    TooLong,
    #[error("Die Passphrase enthält Zeichen, die das Spiel nicht verwendet.")]
    BadCharacter,
}

impl Passphrase {
    /// Leerraum am Rand entsteht leicht beim Kopieren und wird entfernt.
    pub fn parse(text: &str) -> Result<Self, PassphraseError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(PassphraseError::Empty);
        }
        if !text.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
            return Err(PassphraseError::BadCharacter);
        }
        if text.len() > MAX_LEN {
            return Err(PassphraseError::TooLong);
        }
        Ok(Passphrase(text.to_string()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Passphrase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Passphrase(…)")
    }
}

/// Datei mit der Passphrase. Unter Windows verschlüsselt (DPAPI): Nur das eigene Windows-Konto
/// auf diesem PC kann sie lesen. Auf anderen Systemen nur über die Dateirechte geschützt.
pub struct PassphraseFile {
    path: PathBuf,
}

impl PassphraseFile {
    pub fn new(path: PathBuf) -> Self {
        PassphraseFile { path }
    }

    /// `None`, wenn nichts gespeichert oder die Datei nicht lesbar ist (z. B. von einem anderen PC
    /// kopiert). Dann muss die Passphrase neu eingefügt werden.
    pub fn load(&self) -> Option<Passphrase> {
        let bytes = std::fs::read(&self.path).ok()?;
        let plain = match protect::open(&bytes) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("Gespeicherte SDK-Passphrase ist nicht lesbar: {e}");
                return None;
            }
        };
        Passphrase::parse(std::str::from_utf8(&plain).ok()?).ok()
    }

    pub fn save(&self, passphrase: &Passphrase) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let sealed = protect::seal(passphrase.as_str().as_bytes())?;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        io::Write::write_all(&mut options.open(&self.path)?, &sealed)
    }

    pub fn delete(&self) -> io::Result<()> {
        match std::fs::remove_file(&self.path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(not(windows))]
mod protect {
    use std::io;

    pub fn seal(plain: &[u8]) -> io::Result<Vec<u8>> {
        Ok(plain.to_vec())
    }
    pub fn open(sealed: &[u8]) -> io::Result<Vec<u8>> {
        Ok(sealed.to_vec())
    }
}

#[cfg(windows)]
mod protect {
    use std::io;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    pub fn seal(plain: &[u8]) -> io::Result<Vec<u8>> {
        convert(plain, true)
    }
    pub fn open(sealed: &[u8]) -> io::Result<Vec<u8>> {
        convert(sealed, false)
    }

    fn convert(data: &[u8], seal: bool) -> io::Result<Vec<u8>> {
        let len = u32::try_from(data.len()).map_err(io::Error::other)?;
        let input = CRYPT_INTEGER_BLOB { cbData: len, pbData: data.as_ptr().cast_mut() };
        let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY: `input` zeigt für die Dauer des Aufrufs auf `data` und wird nur gelesen, alle
        // weiteren Zeiger dürfen laut Windows-API null sein.
        let ok = unsafe {
            if seal {
                CryptProtectData(&input, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
            } else {
                CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
            }
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: Windows hat `output` mit `cbData` gültigen Bytes gefüllt; der Speicher gehört
        // uns und wird genau einmal mit `LocalFree` freigegeben.
        unsafe {
            let result = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            LocalFree(output.pbData.cast());
            Ok(result)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_trims_and_rejects() {
        assert_eq!(Passphrase::parse(" abc 1\n").unwrap().as_str(), "abc 1");
        assert_eq!(Passphrase::parse("  "), Err(PassphraseError::Empty));
        assert_eq!(Passphrase::parse("grün"), Err(PassphraseError::BadCharacter));
        assert_eq!(Passphrase::parse(&"x".repeat(129)), Err(PassphraseError::TooLong));
        assert!(Passphrase::parse(&"x".repeat(128)).is_ok());
    }

    #[test]
    fn debug_hides_the_passphrase() {
        assert!(!format!("{:?}", Passphrase::parse("geheim").unwrap()).contains("geheim"));
    }

    #[test]
    fn file_saves_loads_and_deletes() {
        let path = std::env::temp_dir().join(format!("sc-sdk-{}", std::process::id())).join("pass.bin");
        let file = PassphraseFile::new(path.clone());
        assert!(file.load().is_none());
        let p = Passphrase::parse("geheim").unwrap();
        file.save(&p).unwrap();
        assert_eq!(file.load(), Some(p));
        #[cfg(windows)]
        assert!(!String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains("geheim"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
        file.delete().unwrap();
        file.delete().unwrap();
        assert!(file.load().is_none());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
