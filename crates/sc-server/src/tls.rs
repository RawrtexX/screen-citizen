//! Verschlüsselung für Geräte im WLAN: TLS 1.3 mit einem eigenen Zertifikat pro Installation.
//!
//! Das Zertifikat ist selbst signiert, weil ein Heim-PC kein öffentliches Zertifikat bekommen
//! kann. Der Browser warnt deshalb beim ersten Verbinden. Zur Kontrolle zeigt das Panel den
//! SHA-256-Fingerabdruck an, den man mit der Anzeige im Browser vergleichen kann.

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use std::path::Path;
use std::sync::Arc;

pub struct TlsMaterial {
    pub cert_der: Vec<u8>,
    pub key_der: Vec<u8>,
    /// SHA-256 des Zertifikats, als `AB:CD:…`.
    pub fingerprint: String,
}

/// Lädt Zertifikat und Schlüssel aus `dir` oder erzeugt neue (ECDSA P-256). Ein neues Zertifikat
/// wird auch erzeugt, wenn sich die Adressen geändert haben (z. B. neue IP im WLAN).
pub fn load_or_create(dir: &Path, hosts: &[String]) -> anyhow::Result<TlsMaterial> {
    let cert_path = dir.join("cert.der");
    let key_path = dir.join("key.der");
    let hosts_path = dir.join("hosts.txt");
    let wanted_hosts = hosts.join("\n");

    let existing = (|| {
        let stored_hosts = std::fs::read_to_string(&hosts_path).ok()?;
        if stored_hosts != wanted_hosts {
            return None;
        }
        Some((std::fs::read(&cert_path).ok()?, std::fs::read(&key_path).ok()?))
    })();

    let (cert_der, key_der) = match existing {
        Some(pair) => pair,
        None => {
            let generated = rcgen::generate_simple_self_signed(hosts.to_vec())?;
            let cert_der = generated.cert.der().to_vec();
            let key_der = generated.signing_key.serialize_der();
            std::fs::create_dir_all(dir)?;
            std::fs::write(&cert_path, &cert_der)?;
            crate::security::write_private(&key_path, "")?; // Rechte zuerst setzen …
            std::fs::write(&key_path, &key_der)?; // … dann den Inhalt schreiben.
            std::fs::write(&hosts_path, &wanted_hosts)?;
            tracing::info!("Neues TLS-Zertifikat erzeugt");
            (cert_der, key_der)
        }
    };
    let fingerprint = fingerprint(&cert_der);
    Ok(TlsMaterial { cert_der, key_der, fingerprint })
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
            vec![CertificateDer::from(material.cert_der.clone())],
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
        server_config(&c).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
