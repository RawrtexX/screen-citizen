//! Zugangsschutz: Zugangsschlüssel, Bremse gegen Durchprobieren, Sicherheits-Header.

use axum::http::{header, HeaderMap, HeaderValue};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;

/// 128 Bit Zufall, hexadezimal.
pub fn random_token() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("Zufallszahlen nicht verfügbar");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Der Zugangsschlüssel. Wird in einer Datei gespeichert, damit verbundene Geräte einen
/// Neustart überleben, und kann jederzeit erneuert werden (sperrt alle Geräte aus).
pub struct TokenStore {
    path: Option<PathBuf>,
    current: RwLock<String>,
}

impl TokenStore {
    /// Nur im Speicher, für Tests.
    pub fn fixed(token: &str) -> Self {
        TokenStore { path: None, current: RwLock::new(token.to_string()) }
    }

    /// Lädt den Schlüssel aus `path` oder legt einen neuen an.
    pub fn load_or_create(path: &Path) -> std::io::Result<Self> {
        let existing = std::fs::read_to_string(path).ok().map(|s| s.trim().to_string());
        let token = match existing {
            Some(t) if t.len() == 32 && t.bytes().all(|b| b.is_ascii_hexdigit()) => t,
            _ => {
                let t = random_token();
                write_private(path, &t)?;
                t
            }
        };
        Ok(TokenStore { path: Some(path.to_path_buf()), current: RwLock::new(token) })
    }

    pub fn get(&self) -> String {
        self.current.read().unwrap().clone()
    }

    /// Vergleich in konstanter Zeit, damit die Antwortzeit nichts über den Schlüssel verrät.
    pub fn matches(&self, given: &str) -> bool {
        let current = self.current.read().unwrap();
        current.len() == given.len() && bool::from(current.as_bytes().ct_eq(given.as_bytes()))
    }

    pub fn rotate(&self) -> std::io::Result<String> {
        let t = random_token();
        if let Some(path) = &self.path {
            write_private(path, &t)?;
        }
        *self.current.write().unwrap() = t.clone();
        Ok(t)
    }
}

/// Schreibt eine Datei, die nur der eigene Benutzer lesen soll.
pub fn write_private(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    // Unter Windows liegt die Datei in %APPDATA%, das nur der eigene Benutzer lesen kann.
    Ok(())
}

/// Bremst Geräte, die falsche Schlüssel durchprobieren: höchstens `MAX_FAILS` Fehlversuche
/// pro Minute und IP-Adresse, danach wird die Adresse bis zum Ende der Minute abgewiesen.
pub struct FailLimiter {
    fails: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

pub const MAX_FAILS: u32 = 10;
const WINDOW: Duration = Duration::from_secs(60);

impl Default for FailLimiter {
    fn default() -> Self {
        FailLimiter { fails: Mutex::new(HashMap::new()) }
    }
}

impl FailLimiter {
    pub fn blocked(&self, ip: IpAddr) -> bool {
        let mut fails = self.fails.lock().unwrap();
        match fails.get(&ip) {
            Some((_, start)) if start.elapsed() > WINDOW => {
                fails.remove(&ip);
                false
            }
            Some((n, _)) => *n >= MAX_FAILS,
            None => false,
        }
    }

    pub fn record_fail(&self, ip: IpAddr) {
        let mut fails = self.fails.lock().unwrap();
        fails.retain(|_, (_, start)| start.elapsed() <= WINDOW);
        let entry = fails.entry(ip).or_insert((0, Instant::now()));
        entry.0 += 1;
    }
}

/// Seite darf nur Inhalte vom eigenen Server laden, nicht in fremde Seiten eingebettet werden
/// und gibt die Adresse (mit Schlüssel) nie an andere Seiten weiter.
pub fn add_security_headers(headers: &mut HeaderMap) {
    let set = |h: &mut HeaderMap, k: header::HeaderName, v: &'static str| {
        h.insert(k, HeaderValue::from_static(v));
    };
    set(
        headers,
        header::CONTENT_SECURITY_POLICY,
        "default-src 'self'; connect-src 'self' https://api.uexcorp.uk; img-src 'self' data:; style-src 'self' 'unsafe-inline'; \
         script-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'",
    );
    set(headers, header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    set(headers, header::REFERRER_POLICY, "no-referrer");
    set(headers, header::X_FRAME_OPTIONS, "DENY");
    set(headers, header::HeaderName::from_static("cross-origin-opener-policy"), "same-origin");
    set(headers, header::HeaderName::from_static("cross-origin-resource-policy"), "same-origin");
}

/// Schutz vor fremden Webseiten, die im Browser des Nutzers eine WebSocket-Verbindung zum
/// Panel aufbauen wollen: Wenn der Browser einen `Origin` mitschickt, muss er zum `Host` passen.
pub fn same_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return true; // Kein Browser (z. B. Tests, Kommandozeile): Schlüssel reicht.
    };
    let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let origin_host = origin.split_once("://").map(|(_, rest)| rest).unwrap_or("");
    origin_host.eq_ignore_ascii_case(host)
}

/// Nur Geräte aus dem eigenen Netz zulassen (privat, Loopback, Link-Local).
/// Schützt, falls der Port versehentlich im Router freigegeben wurde.
pub fn is_local_network(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local() || is_cgnat(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_local_network(IpAddr::V4(v4));
            }
            let seg0 = v6.segments()[0];
            v6.is_loopback()
                || (seg0 & 0xfe00) == 0xfc00 // Unique Local fc00::/7
                || (seg0 & 0xffc0) == 0xfe80 // Link-Local fe80::/10
        }
    }
}

/// 100.64.0.0/10 (z. B. Tailscale). Zählt als eigenes Netz.
fn is_cgnat(ip: std::net::Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 100 && (64..128).contains(&o[1])
}

/// Begrenzt Nachrichten pro Verbindung (Schutz vor Überflutung mit Tastendrücken).
pub struct RateLimit {
    capacity: f64,
    per_sec: f64,
    tokens: f64,
    last: Instant,
}

impl RateLimit {
    pub fn new(capacity: u32, per_sec: u32) -> Self {
        RateLimit { capacity: capacity as f64, per_sec: per_sec as f64, tokens: capacity as f64, last: Instant::now() }
    }

    pub fn allow(&mut self) -> bool {
        let now = Instant::now();
        self.tokens = (self.tokens + now.duration_since(self.last).as_secs_f64() * self.per_sec).min(self.capacity);
        self.last = now;
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_is_128_bit_hex_and_compares() {
        let t = random_token();
        assert_eq!(t.len(), 32);
        let store = TokenStore::fixed(&t);
        assert!(store.matches(&t));
        assert!(!store.matches(&t[..31]));
        assert!(!store.matches(""));
    }

    #[test]
    fn token_persists_and_rotates() {
        let dir = std::env::temp_dir().join(format!("sc-token-{}", random_token()));
        let path = dir.join("token.txt");
        let a = TokenStore::load_or_create(&path).unwrap().get();
        let store = TokenStore::load_or_create(&path).unwrap();
        assert_eq!(store.get(), a);
        let b = store.rotate().unwrap();
        assert_ne!(a, b);
        assert!(!store.matches(&a));
        assert_eq!(TokenStore::load_or_create(&path).unwrap().get(), b);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn limiter_blocks_after_max_fails() {
        let l = FailLimiter::default();
        let ip: IpAddr = "192.168.1.20".parse().unwrap();
        for _ in 0..MAX_FAILS {
            assert!(!l.blocked(ip));
            l.record_fail(ip);
        }
        assert!(l.blocked(ip));
        assert!(!l.blocked("192.168.1.21".parse().unwrap()));
    }

    #[test]
    fn origin_check() {
        let mut h = HeaderMap::new();
        assert!(same_origin(&h));
        h.insert(header::HOST, HeaderValue::from_static("192.168.1.5:7878"));
        h.insert(header::ORIGIN, HeaderValue::from_static("https://192.168.1.5:7878"));
        assert!(same_origin(&h));
        h.insert(header::ORIGIN, HeaderValue::from_static("https://evil.example"));
        assert!(!same_origin(&h));
    }

    #[test]
    fn local_network_only() {
        for ok in ["127.0.0.1", "192.168.1.20", "10.0.0.5", "172.16.3.4", "169.254.1.1", "100.100.1.1", "::1", "fe80::1", "fd12::1", "::ffff:192.168.0.2"] {
            assert!(is_local_network(ok.parse().unwrap()), "{ok}");
        }
        for bad in ["8.8.8.8", "203.0.113.5", "2001:db8::1", "::ffff:1.1.1.1"] {
            assert!(!is_local_network(bad.parse().unwrap()), "{bad}");
        }
    }

    #[test]
    fn rate_limit_blocks_bursts() {
        let mut r = RateLimit::new(5, 1);
        assert!((0..5).all(|_| r.allow()));
        assert!(!r.allow());
    }
}
