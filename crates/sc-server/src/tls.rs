//! Verschlüsselung für Geräte im WLAN: TLS 1.3 mit einer eigenen Mini-Zertifizierungsstelle
//! pro Installation.
//!
//! Ein Heim-PC bekommt kein öffentliches Zertifikat. Deshalb erzeugt das Programm einmalig eine
//! eigene Zertifizierungsstelle („Screen Citizen – dieser PC“) und stellt damit das Zertifikat
//! für die WLAN-Adresse aus. Ohne weiteres warnt der Browser beim ersten Verbinden. Wer die
//! Zertifizierungsstelle einmal auf dem Handy installiert (`/ca.crt`), bekommt danach keine
//! Warnung mehr und kann das Panel als App auf den Startbildschirm legen.
//!
//! Damit das gefahrlos ist, darf diese Stelle nur Zertifikate für private Netzwerkadressen
//! (10.x, 172.16–31.x, 192.168.x, 127.x, fe80::/fc00::) und `localhost` ausstellen
//! (Name Constraints). Für echte Webseiten taugt sie nicht, und ihr Schlüssel verlässt den PC nie.

use rcgen::{
    BasicConstraints, CertificateParams, CidrSubnet, DistinguishedName, DnType, ExtendedKeyUsagePurpose, GeneralSubtree,
    IsCa, Issuer, KeyPair, KeyUsagePurpose, NameConstraints,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use std::path::Path;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

pub struct TlsMaterial {
    pub cert_der: Vec<u8>,
    pub key_der: Vec<u8>,
    /// Zertifikat der eigenen Zertifizierungsstelle (zum Installieren auf Handy/Tablet).
    pub ca_der: Vec<u8>,
    /// SHA-256 des Server-Zertifikats, als `AB:CD:…`.
    pub fingerprint: String,
    /// SHA-256 der Zertifizierungsstelle (bleibt gleich, auch wenn sich die IP ändert).
    pub ca_fingerprint: String,
}

/// Gültigkeit des Server-Zertifikats. Apple-Geräte verlangen höchstens 825 Tage; wir
/// erneuern deutlich früher.
const LEAF_DAYS: i64 = 365;
const RENEW_BEFORE_DAYS: i64 = 30;

fn ca_params(name: &str) -> CertificateParams {
    let mut p = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, name);
    dn.push(DnType::OrganizationName, "Screen Citizen");
    p.distinguished_name = dn;
    p.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign, KeyUsagePurpose::DigitalSignature];
    let v4 = |a: [u8; 4], m: [u8; 4]| GeneralSubtree::IpAddress(CidrSubnet::V4(a, m));
    let mut fe80 = [0u8; 16];
    fe80[0] = 0xfe;
    fe80[1] = 0x80;
    let mut fe80_mask = [0u8; 16];
    fe80_mask[0] = 0xff;
    fe80_mask[1] = 0xc0;
    let mut fc00 = [0u8; 16];
    fc00[0] = 0xfc;
    let mut fc00_mask = [0u8; 16];
    fc00_mask[0] = 0xfe;
    let mut lo6 = [0u8; 16];
    lo6[15] = 1;
    p.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![
            v4([10, 0, 0, 0], [255, 0, 0, 0]),
            v4([172, 16, 0, 0], [255, 240, 0, 0]),
            v4([192, 168, 0, 0], [255, 255, 0, 0]),
            v4([127, 0, 0, 0], [255, 0, 0, 0]),
            v4([169, 254, 0, 0], [255, 255, 0, 0]),
            v4([100, 64, 0, 0], [255, 192, 0, 0]), // CGNAT, z. B. Tailscale
            GeneralSubtree::IpAddress(CidrSubnet::V6(fe80, fe80_mask)),
            GeneralSubtree::IpAddress(CidrSubnet::V6(fc00, fc00_mask)),
            GeneralSubtree::IpAddress(CidrSubnet::V6(lo6, [0xff; 16])),
            GeneralSubtree::DnsName("localhost".into()),
            GeneralSubtree::DnsName("local".into()),
        ],
        excluded_subtrees: vec![],
    });
    let now = OffsetDateTime::now_utc();
    p.not_before = now - Duration::days(1);
    p.not_after = now + Duration::days(3650);
    p
}

/// Lädt die Zertifizierungsstelle aus `dir` oder legt eine neue an.
fn load_or_create_ca(dir: &Path) -> anyhow::Result<(Vec<u8>, KeyPair, String)> {
    let cert_path = dir.join("ca.der");
    let key_path = dir.join("ca-key.der");
    let name_path = dir.join("ca-name.txt");
    if let (Ok(cert), Ok(key), Ok(name)) = (std::fs::read(&cert_path), std::fs::read(&key_path), std::fs::read_to_string(&name_path)) {
        if let Ok(kp) = KeyPair::try_from(key.as_slice()) {
            return Ok((cert, kp, name));
        }
    }
    let name = format!("Screen Citizen – dieser PC ({})", &crate::security::random_token()[..6]);
    let key = KeyPair::generate()?;
    let cert = ca_params(&name).self_signed(&key)?;
    std::fs::create_dir_all(dir)?;
    crate::security::write_private(&key_path, "")?;
    std::fs::write(&key_path, key.serialize_der())?;
    std::fs::write(&cert_path, cert.der())?;
    std::fs::write(&name_path, &name)?;
    tracing::info!("Eigene Zertifizierungsstelle erzeugt");
    Ok((cert.der().to_vec(), key, name))
}

/// Lädt Zertifikat und Schlüssel aus `dir` oder stellt neue aus (ECDSA P-256). Ein neues
/// Zertifikat gibt es auch, wenn sich die Adressen geändert haben (z. B. neue IP im WLAN)
/// oder das alte bald abläuft.
pub fn load_or_create(dir: &Path, hosts: &[String]) -> anyhow::Result<TlsMaterial> {
    let (ca_der, ca_key, ca_name) = load_or_create_ca(dir)?;
    let cert_path = dir.join("cert.der");
    let key_path = dir.join("key.der");
    let hosts_path = dir.join("hosts.txt");
    // Erste Zeile: Ausstellungstag (Unix-Zeit), danach die Adressen.
    let wanted_hosts = hosts.join("\n");
    let now = OffsetDateTime::now_utc();

    let existing = (|| {
        let stored = std::fs::read_to_string(&hosts_path).ok()?;
        let (issued, stored_hosts) = stored.split_once('\n')?;
        let issued = OffsetDateTime::from_unix_timestamp(issued.parse().ok()?).ok()?;
        if stored_hosts != wanted_hosts || now > issued + Duration::days(LEAF_DAYS - RENEW_BEFORE_DAYS) {
            return None;
        }
        Some((std::fs::read(&cert_path).ok()?, std::fs::read(&key_path).ok()?))
    })();

    let (cert_der, key_der) = match existing {
        Some(pair) => pair,
        None => {
            let issuer = Issuer::new(ca_params(&ca_name), ca_key);
            let mut params = CertificateParams::new(hosts.to_vec())?;
            params.distinguished_name.push(DnType::CommonName, "Screen Citizen");
            params.is_ca = IsCa::ExplicitNoCa;
            params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
            params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
            params.use_authority_key_identifier_extension = true;
            params.not_before = now - Duration::days(1);
            params.not_after = now + Duration::days(LEAF_DAYS);
            let key = KeyPair::generate()?;
            let cert = params.signed_by(&key, &issuer)?;
            let cert_der = cert.der().to_vec();
            let key_der = key.serialize_der();
            std::fs::write(&cert_path, &cert_der)?;
            crate::security::write_private(&key_path, "")?; // Rechte zuerst setzen …
            std::fs::write(&key_path, &key_der)?; // … dann den Inhalt schreiben.
            std::fs::write(&hosts_path, format!("{}\n{wanted_hosts}", now.unix_timestamp()))?;
            tracing::info!("Neues TLS-Zertifikat ausgestellt");
            (cert_der, key_der)
        }
    };
    Ok(TlsMaterial { fingerprint: fingerprint(&cert_der), ca_fingerprint: fingerprint(&ca_der), cert_der, key_der, ca_der })
}

pub fn fingerprint(der: &[u8]) -> String {
    aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, der)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// Server-Konfiguration: nur TLS 1.3, Schlüsselaustausch bevorzugt hybrid post-quanten-sicher
/// (X25519MLKEM768, sonst X25519), nur HTTP/1.1 (nötig für WebSockets).
pub fn server_config(material: &TlsMaterial) -> anyhow::Result<Arc<rustls::ServerConfig>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(material.cert_der.clone()), CertificateDer::from(material.ca_der.clone())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(material.key_der.clone())),
        )?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(config))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_reuses_and_renews_certificate() {
        let dir = std::env::temp_dir().join(format!("sc-tls-{}", crate::security::random_token()));
        let hosts = vec!["localhost".to_string(), "192.168.1.5".to_string()];
        let a = load_or_create(&dir, &hosts).unwrap();
        assert_eq!(a.fingerprint.len(), 32 * 3 - 1);
        let b = load_or_create(&dir, &hosts).unwrap();
        assert_eq!(a.fingerprint, b.fingerprint, "gleiche Adressen: Zertifikat bleibt");
        let c = load_or_create(&dir, &["localhost".to_string(), "192.168.1.9".to_string()]).unwrap();
        assert_ne!(a.fingerprint, c.fingerprint, "neue IP: neues Zertifikat");
        assert_eq!(a.ca_fingerprint, c.ca_fingerprint, "Zertifizierungsstelle bleibt");
        // Ein Gerät, das der Zertifizierungsstelle vertraut, akzeptiert das Server-Zertifikat …
        let verify = |m: &TlsMaterial, host: &str| {
            let mut roots = rustls::RootCertStore::empty();
            roots.add(CertificateDer::from(m.ca_der.clone())).unwrap();
            let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
            let v = rustls::client::WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider).build().unwrap();
            let name = rustls::pki_types::ServerName::try_from(host.to_string()).unwrap();
            use rustls::client::danger::ServerCertVerifier;
            v.verify_server_cert(&CertificateDer::from(m.cert_der.clone()), &[], &name, &[], rustls::pki_types::UnixTime::now())
                .map(|_| ())
        };
        verify(&c, "192.168.1.9").expect("gültig für die WLAN-Adresse");
        verify(&c, "localhost").expect("gültig für localhost");
        assert!(verify(&c, "192.168.1.5").is_err(), "alte Adresse nicht mehr");
        // … aber die Stelle kann nichts für öffentliche Adressen ausstellen (Name Constraints).
        let public = load_or_create(&dir, &["example.com".to_string(), "8.8.8.8".to_string()]).unwrap();
        assert!(verify(&public, "example.com").is_err(), "öffentlicher Name wird abgelehnt");
        assert!(verify(&public, "8.8.8.8").is_err(), "öffentliche IP wird abgelehnt");
        server_config(&c).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
