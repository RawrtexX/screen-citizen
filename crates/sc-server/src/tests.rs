use super::*;
use futures_util::{SinkExt, StreamExt};
use sc_core::Key;
use std::sync::Mutex;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio_tungstenite::tungstenite::Message as TMsg;

#[derive(Default)]
struct Recorder(Mutex<Vec<(u16, bool)>>);

impl InputBackend for Recorder {
    fn name(&self) -> &'static str {
        "recorder"
    }
    fn key(&self, key: Key, down: bool) -> std::io::Result<()> {
        self.0.lock().unwrap().push((key.scancode, down));
        Ok(())
    }
}

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

struct TestServer {
    running: Running,
    rec: Arc<Recorder>,
    base: String,
    dir: PathBuf,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn start_test_server(lan: bool) -> TestServer {
    start_test_server_with(lan, crate::GameLog::Off).await
}

async fn start_test_server_with(lan: bool, game_log: crate::GameLog) -> TestServer {
    start_test_server_sdk(lan, game_log, 1).await
}

async fn start_test_server_sdk(lan: bool, game_log: crate::GameLog, sdk_port: u16) -> TestServer {
    let dir = std::env::temp_dir().join(format!("sc-srv-{}", security::random_token()));
    let config = Config { port: 0, local_port: 0, layouts_dir: dir.join("layouts"), data_dir: dir.clone(), lan, game_log, actionmaps: Some(dir.join("actionmaps.xml")), sdk_port };
    let rec = Arc::new(Recorder::default());
    let running = start_with_token(config, rec.clone(), TokenStore::fixed(TOKEN)).await.unwrap();
    let base = format!("127.0.0.1:{}", running.local_addr.port());
    TestServer { running, rec, base, dir }
}

async fn raw_get<S: AsyncRead + AsyncWrite + Unpin>(mut s: S, host: &str, path: &str, extra: &str) -> (u16, String, String) {
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n{extra}Connection: close\r\n\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    let _ = s.read_to_end(&mut buf).await; // TLS-Gegenstelle schließt evtl. ohne close_notify
    let buf = String::from_utf8_lossy(&buf).to_string();
    let status = buf[9..12].parse().unwrap();
    let (head, body) = buf.split_once("\r\n\r\n").unwrap_or((&buf, ""));
    (status, head.to_lowercase(), body.to_string())
}

async fn http_send(base: &str, method: &str, path: &str, body: &str) -> (u16, String) {
    let mut s = tokio::net::TcpStream::connect(base).await.unwrap();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {base}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).await.unwrap();
    let buf = String::from_utf8_lossy(&buf).to_string();
    (buf[9..12].parse().unwrap(), buf.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default())
}

async fn http_get(base: &str, path: &str) -> (u16, String, String) {
    let s = tokio::net::TcpStream::connect(base).await.unwrap();
    raw_get(s, base, path, "").await
}

#[tokio::test]
async fn api_requires_token_and_sends_security_headers() {
    let srv = start_test_server(false).await;
    assert_eq!(http_get(&srv.base, "/api/layouts").await.0, 401);
    assert_eq!(http_get(&srv.base, "/api/layouts?token=falsch").await.0, 401);
    let (status, head, body) = http_get(&srv.base, &format!("/api/layouts?token={TOKEN}")).await;
    assert_eq!(status, 200);
    assert!(body.contains("\"standard\""), "{body}");
    assert!(head.contains("content-security-policy:"), "{head}");
    assert!(head.contains("referrer-policy: no-referrer"), "{head}");
    assert!(head.contains("cache-control: no-store"), "{head}");
}

#[tokio::test]
async fn web_files_are_cached_and_compressed() {
    let srv = start_test_server(false).await;
    let get = |path: &str, extra: &str| {
        let (base, path, extra) = (srv.base.clone(), path.to_string(), extra.to_string());
        async move { raw_get(tokio::net::TcpStream::connect(&base).await.unwrap(), &base, &path, &extra).await }
    };
    let (status, head, _) = get("/", "").await;
    assert_eq!(status, 200);
    assert!(head.contains("cache-control: no-cache"), "{head}");
    let etag = head.lines().find_map(|l| l.strip_prefix("etag: ")).expect("ETag fehlt").to_string();
    // Unverändert: 304 ohne Inhalt.
    let (status, _, body) = get("/", &format!("If-None-Match: {etag}\r\n")).await;
    assert_eq!(status, 304);
    assert!(body.is_empty());
    // Dateien mit Hash im Namen bleiben im Browser.
    if let Some(js) = WebAssets::iter().find(|p| p.starts_with("assets/") && p.ends_with(".js")) {
        let (status, head, _) = get(&format!("/{js}"), "Accept-Encoding: gzip, br\r\n").await;
        assert_eq!(status, 200);
        assert!(head.contains("immutable"), "{head}");
        assert!(head.contains("content-encoding: gzip"), "{head}");
    }
}

#[tokio::test]
async fn brute_force_is_throttled() {
    let srv = start_test_server(false).await;
    for _ in 0..security::MAX_FAILS {
        assert_eq!(http_get(&srv.base, "/api/info?token=x").await.0, 401);
    }
    // Danach wird auch der richtige Schlüssel von dieser Adresse eine Minute lang abgewiesen.
    assert_eq!(http_get(&srv.base, &format!("/api/info?token={TOKEN}")).await.0, 429);
}

#[tokio::test]
async fn foreign_origin_is_rejected() {
    let srv = start_test_server(false).await;
    let s = tokio::net::TcpStream::connect(&srv.base).await.unwrap();
    let (status, _, _) =
        raw_get(s, &srv.base, &format!("/api/info?token={TOKEN}"), "Origin: https://evil.example\r\n").await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn rotating_token_locks_out_old_token() {
    let srv = start_test_server(false).await;
    srv.running.rotate_token().unwrap();
    assert_eq!(http_get(&srv.base, &format!("/api/info?token={TOKEN}")).await.0, 401);
    let url = srv.running.local_url();
    let new = url.split("token=").nth(1).unwrap();
    assert_eq!(http_get(&srv.base, &format!("/api/info?token={new}")).await.0, 200);
}

#[tokio::test]
async fn websocket_presses_keys_from_layout() {
    let srv = start_test_server(false).await;
    let rec = &srv.rec;
    let (mut ws, _) =
        tokio_tungstenite::connect_async(format!("ws://{}/ws?token={TOKEN}", srv.base)).await.unwrap();
    // Zuerst meldet der Server das aktuelle Schiff (hier: keins).
    let hello = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(hello.starts_with(r#"{"t":"game","#) && hello.contains(r#""ship":null"#), "{hello}");
    let layouts = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(ws.next().await.unwrap().unwrap().into_text().unwrap().starts_with(r#"{"t":"sdk","live":false"#));
    assert!(layouts.starts_with(r#"{"t":"layouts","#), "{layouts}");

    // Tap: Fahrwerk (N = 0x31) wird gedrückt und wieder losgelassen.
    ws.send(TMsg::text(r#"{"t":"down","layout":"standard","button":"landing_gear"}"#)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(ws::TAP_MS + 100)).await;
    assert_eq!(*rec.0.lock().unwrap(), vec![(0x31, true), (0x31, false)]);
    rec.0.lock().unwrap().clear();

    // Unbekannter Knopf: Fehlermeldung statt Tastendruck.
    ws.send(TMsg::text(r#"{"t":"down","layout":"standard","button":"gibtsnicht"}"#)).await.unwrap();
    let reply = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(reply.contains("error"), "{reply}");
    assert!(rec.0.lock().unwrap().is_empty());

    // Hold: Taste bleibt gedrückt, bis die Verbindung abbricht.
    ws.send(TMsg::text(r#"{"t":"down","layout":"standard","button":"free_look"}"#)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(rec.0.lock().unwrap().len(), 1);
    drop(ws);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let events = rec.0.lock().unwrap().clone();
    assert_eq!(events.len(), 2);
    assert!(events[0].1 && !events[1].1, "{events:?}");
}

#[tokio::test]
async fn websocket_closes_after_token_rotation() {
    let srv = start_test_server(false).await;
    let (mut ws, _) =
        tokio_tungstenite::connect_async(format!("ws://{}/ws?token={TOKEN}", srv.base)).await.unwrap();
    // Zuerst meldet der Server das aktuelle Schiff (hier: keins).
    let hello = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(hello.starts_with(r#"{"t":"game","#) && hello.contains(r#""ship":null"#), "{hello}");
    let layouts = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(ws.next().await.unwrap().unwrap().into_text().unwrap().starts_with(r#"{"t":"sdk","live":false"#));
    assert!(layouts.starts_with(r#"{"t":"layouts","#), "{layouts}");
    srv.running.rotate_token().unwrap();
    ws.send(TMsg::text(r#"{"t":"down","layout":"standard","button":"landing_gear"}"#)).await.unwrap();
    let msg = ws.next().await;
    assert!(matches!(msg, Some(Ok(TMsg::Close(_))) | None | Some(Err(_))), "{msg:?}");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(srv.rec.0.lock().unwrap().is_empty(), "nach Erneuerung keine Tasten mehr");
}

/// Prüft das Zertifikat nur über den Fingerabdruck (wie ein Nutzer, der ihn vergleicht).
#[derive(Debug)]
struct PinnedCert {
    fingerprint: String,
    provider: Arc<rustls::crypto::CryptoProvider>,
}

impl rustls::client::danger::ServerCertVerifier for PinnedCert {
    fn verify_server_cert(
        &self,
        end_entity: &rustls::pki_types::CertificateDer<'_>,
        _: &[rustls::pki_types::CertificateDer<'_>],
        _: &rustls::pki_types::ServerName<'_>,
        _: &[u8],
        _: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        if tls::fingerprint(end_entity) == self.fingerprint {
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("Fingerabdruck passt nicht".into()))
        }
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("TLS 1.2 nicht erlaubt".into()))
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

fn tls_client(fingerprint: &str, versions: &[&'static rustls::SupportedProtocolVersion]) -> tokio_rustls::TlsConnector {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(versions)
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(PinnedCert { fingerprint: fingerprint.into(), provider }))
        .with_no_client_auth();
    tokio_rustls::TlsConnector::from(Arc::new(config))
}

#[tokio::test]
async fn lan_access_is_tls13_only() {
    let srv = start_test_server(true).await;
    let port = srv.running.lan_addr.unwrap().port();
    let fp = srv.running.fingerprint.clone().unwrap();
    let host = format!("127.0.0.1:{port}");
    let name = rustls::pki_types::ServerName::try_from("localhost").unwrap();

    // TLS 1.3 mit passendem Zertifikat: funktioniert, Schlüssel wird weiterhin verlangt.
    let tcp = tokio::net::TcpStream::connect(&host).await.unwrap();
    let tls = tls_client(&fp, &[&rustls::version::TLS13]).connect(name.clone(), tcp).await.unwrap();
    assert_eq!(tls.get_ref().1.protocol_version(), Some(rustls::ProtocolVersion::TLSv1_3));
    let group = tls.get_ref().1.negotiated_key_exchange_group().unwrap().name();
    assert_eq!(group, rustls::NamedGroup::X25519MLKEM768, "hybrider, post-quanten-sicherer Schlüsselaustausch");
    assert_eq!(raw_get(tls, &host, "/api/info", "").await.0, 401);
    let tcp = tokio::net::TcpStream::connect(&host).await.unwrap();
    let tls = tls_client(&fp, &[&rustls::version::TLS13]).connect(name.clone(), tcp).await.unwrap();
    let (status, head, _) = raw_get(tls, &host, &format!("/api/info?token={TOKEN}"), "").await;
    assert_eq!(status, 200, "{head}");

    // TLS 1.2 wird abgelehnt.
    let tcp = tokio::net::TcpStream::connect(&host).await.unwrap();
    assert!(tls_client(&fp, &[&rustls::version::TLS12]).connect(name.clone(), tcp).await.is_err());

    // Unverschlüsseltes HTTP auf dem WLAN-Port bekommt keine Antwort vom Panel.
    let tcp = tokio::net::TcpStream::connect(&host).await.unwrap();
    let mut tcp = tcp;
    tcp.write_all(format!("GET /api/info?token={TOKEN} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(2), tcp.read_to_end(&mut buf)).await;
    assert!(!String::from_utf8_lossy(&buf).contains("\"version\""));
}

#[tokio::test]
async fn layouts_can_be_saved_and_deleted() {
    let srv = start_test_server(false).await;
    let t = format!("?token={TOKEN}");
    let json = r#"{"name":"Cutlass","pages":[{"id":"p","title":"P","groups":[{"buttons":[{"id":"g","label":"Gear","key":"N"}]}]}]}"#;

    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/layouts/cutlass{t}"), json).await.0, 200);
    assert!(srv.dir.join("layouts/cutlass.json").exists());
    let (_, _, list) = http_get(&srv.base, &format!("/api/layouts{t}")).await;
    assert!(list.contains("Cutlass"), "{list}");

    // Ungültig: falsche Taste, unsichere ID, ohne Schlüssel.
    let (status, body) = http_send(&srv.base, "PUT", &format!("/api/layouts/cutlass{t}"), &json.replace("\"N\"", "\"Hyper\"")).await;
    assert_eq!(status, 400);
    assert!(body.contains("Hyper"), "{body}");
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/layouts/..%2Fx{t}"), json).await.0, 400);
    assert_eq!(http_send(&srv.base, "PUT", "/api/layouts/cutlass", json).await.0, 401);

    // Neuer Knopf ist sofort per WebSocket nutzbar.
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws{t}", srv.base)).await.unwrap();
    ws.send(TMsg::text(r#"{"t":"down","layout":"cutlass","button":"g"}"#)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(ws::TAP_MS + 100)).await;
    assert_eq!(srv.rec.0.lock().unwrap().len(), 2);

    assert_eq!(http_send(&srv.base, "DELETE", &format!("/api/layouts/cutlass{t}"), "").await.0, 204);
    assert!(!srv.dir.join("layouts/cutlass.json").exists());
    assert_eq!(http_send(&srv.base, "DELETE", &format!("/api/layouts/cutlass{t}"), "").await.0, 404);
}

#[tokio::test]
async fn keybinds_import_from_local_file_and_upload() {
    let srv = start_test_server(false).await;
    // Ohne Datei: Standardbelegung, Beispiel-Layouts stimmen schon.
    let (status, body) = http_send(&srv.base, "POST", &format!("/api/keybinds/import?token={TOKEN}"), "").await;
    assert_eq!(status, 200, "{body}");
    assert!(body.contains(r#""source":null"#), "{body}");
    assert!(body.contains(r#""changed":0"#), "{body}");

    // Spieler hat Fahrwerk auf LAlt+G und Waffen-Energie auf Num8 gelegt.
    let xml = r#"<ActionMaps><ActionProfiles profileName="default"><actionmap name="spaceship_movement">
        <action name="v_toggle_landing_system"><rebind input="kb1_lalt+g"/></action>
        <action name="v_engineering_assignment_weapons_increase"><rebind input="kb1_np_8"/></action>
        </actionmap></ActionProfiles></ActionMaps>"#;
    std::fs::write(srv.dir.join("actionmaps.xml"), xml).unwrap();
    let (status, body) = http_send(&srv.base, "POST", &format!("/api/keybinds/import?token={TOKEN}"), "").await;
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("actionmaps.xml"), "{body}");
    let (_, _, layout) = http_get(&srv.base, &format!("/api/layouts/standard?token={TOKEN}")).await;
    assert!(layout.contains(r#""key":"LAlt+G""#), "{layout}");
    assert!(layout.contains(r#""up":"Num8""#), "{layout}");

    // Hochgeladene Datei, nur für ein Layout.
    let upload = serde_json::json!({ "xml": xml.replace("kb1_lalt+g", "kb1_j"), "layout": "mining" }).to_string();
    let (status, body) = http_send(&srv.base, "POST", &format!("/api/keybinds/import?token={TOKEN}"), &upload).await;
    assert_eq!(status, 200, "{body}");
    assert!(body.contains(r#""source":"upload""#) && !body.contains(r#""id":"standard""#), "{body}");

    // Kaputtes XML wird abgelehnt, nichts geändert.
    let bad = serde_json::json!({ "xml": "<nope" }).to_string();
    let (status, _) = http_send(&srv.base, "POST", &format!("/api/keybinds/import?token={TOKEN}"), &bad).await;
    assert_eq!(status, 422);

    // Liste aller Aktionen mit aufgelöster Taste.
    let (status, _, list) = http_get(&srv.base, &format!("/api/keybinds?token={TOKEN}")).await;
    assert_eq!(status, 200);
    assert!(list.contains(r#""action":"v_toggle_landing_system""#));
}

#[tokio::test]
async fn macro_runs_steps_in_order() {
    let srv = start_test_server(false).await;
    let layout = r#"{"name":"M","pages":[{"id":"p","title":"P","groups":[{"buttons":[
        {"id":"ready","label":"Startklar","key":"U","then":[{"key":"I","delayMs":50},{"key":"N","delayMs":50,"holdMs":120}]}]}]}]}"#;
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/layouts/makro?token={TOKEN}"), layout).await.0, 200);
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws?token={TOKEN}", srv.base)).await.unwrap();
    let _hello = ws.next().await;
    ws.send(TMsg::text(r#"{"t":"down","layout":"makro","button":"ready"}"#)).await.unwrap();
    // Zweiter Druck, während das Makro läuft: wird ignoriert.
    ws.send(TMsg::text(r#"{"t":"down","layout":"makro","button":"ready"}"#)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(700)).await;
    // U = 0x16, I = 0x17, N = 0x31
    assert_eq!(*srv.rec.0.lock().unwrap(), vec![(0x16, true), (0x16, false), (0x17, true), (0x17, false), (0x31, true), (0x31, false)]);
}

#[tokio::test]
async fn overlay_token_can_only_watch() {
    let srv = start_test_server(false).await;
    let (_, _, info) = http_get(&srv.base, &format!("/api/info?token={TOKEN}")).await;
    let overlay = info.split("?overlay=").nth(1).unwrap().split('"').next().unwrap().to_string();
    // Kein Zugriff auf die API mit dem Overlay-Schlüssel …
    assert_eq!(http_get(&srv.base, &format!("/api/layouts?token={overlay}")).await.0, 401);
    // … aber die WebSocket-Verbindung zum Mitlesen geht, Knopfdrücke werden ignoriert.
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws?token={overlay}", srv.base)).await.unwrap();
    let hello = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(hello.starts_with(r#"{"t":"game","#));
    ws.send(TMsg::text(r#"{"t":"down","layout":"standard","button":"landing_gear"}"#)).await.unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(srv.rec.0.lock().unwrap().is_empty(), "Overlay darf keine Tasten auslösen");
    // Neuer Overlay-Schlüssel: alter geht nicht mehr.
    assert_eq!(http_send(&srv.base, "POST", &format!("/api/overlay/rotate?token={TOKEN}"), "").await.0, 200);
    assert!(tokio_tungstenite::connect_async(format!("ws://{}/ws?token={overlay}", srv.base)).await.is_err());
}

#[tokio::test]
async fn game_folder_can_be_set_and_cleared() {
    let srv = start_test_server_with(false, crate::GameLog::Auto).await;
    let live = srv.dir.join("Spiele").join("StarCitizen").join("LIVE");
    std::fs::create_dir_all(&live).unwrap();
    std::fs::write(live.join("Game.log"), "x\n").unwrap();
    let url = format!("/api/game?token={TOKEN}");
    let (status, _, body) = http_get(&srv.base, &url).await;
    assert_eq!(status, 200);
    assert!(body.contains(r#""mode":"auto""#) && body.contains(r#""logPath":null"#), "{body}");
    // Falscher Ordner: freundliche Fehlermeldung, nichts gespeichert.
    let bad = serde_json::json!({ "folder": srv.dir.join("leer").display().to_string() }).to_string();
    assert_eq!(http_send(&srv.base, "PUT", &url, &bad).await.0, 422);
    // Der Nutzer gibt einen Ordner über dem Spiel an: wird gefunden und gespeichert.
    let good = serde_json::json!({ "folder": srv.dir.join("Spiele").display().to_string() }).to_string();
    let (status, body) = http_send(&srv.base, "PUT", &url, &good).await;
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("Game.log"), "{body}");
    assert!(std::fs::read_to_string(srv.dir.join("settings.json")).unwrap().contains("Spiele"));
    // Zurück auf automatisch.
    let (status, body) = http_send(&srv.base, "PUT", &url, r#"{"folder":null}"#).await;
    assert_eq!(status, 200);
    assert!(body.contains(r#""folder":null"#), "{body}");
}

#[tokio::test]
async fn templates_are_listed_and_valid() {
    let srv = start_test_server(false).await;
    let (status, _, body) = http_get(&srv.base, &format!("/api/templates?token={TOKEN}")).await;
    assert_eq!(status, 200);
    let list: Vec<serde_json::Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(list.len(), layouts::BUNDLED.len(), "alle Vorlagen gültig");
    assert!(list.iter().any(|l| l["onFoot"] == true));
}

/// Community-Layouts der Galerie (`gallery/layouts/*.json`) müssen gültige Layouts sein.
#[test]
fn gallery_layouts_are_valid() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../gallery/layouts");
    let Ok(entries) = std::fs::read_dir(&dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let file: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let obj = file.as_object().unwrap_or_else(|| panic!("{}: kein Objekt", path.display()));
        for key in obj.keys() {
            assert!(key == "author" || key == "layout", "{}: unbekanntes Feld {key}", path.display());
        }
        let id = path.file_stem().unwrap().to_string_lossy();
        sc_core::Layout::from_json(&id, &obj["layout"].to_string()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
}

#[tokio::test]
async fn active_layout_is_shared_and_announced() {
    let srv = start_test_server(false).await;
    let t = format!("?token={TOKEN}");
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws{t}", srv.base)).await.unwrap();
    let game = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(game.starts_with(r#"{"t":"game""#), "{game}");
    let first = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(first.starts_with(r#"{"t":"layouts""#), "{first}");
    // Daran merkt ein Gerät nach einem Update, dass es neu laden muss.
    assert!(first.contains(&format!(r#""build":"{}""#, crate::web_build())), "{first}");
    let sdk = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(sdk.starts_with(r#"{"t":"sdk""#), "{sdk}");

    // Speichern macht das Layout zum aktiven und meldet es allen Geräten.
    let json = r#"{"name":"Cutlass","pages":[{"id":"p","title":"P","groups":[{"buttons":[{"id":"g","label":"Gear","key":"N"}]}]}]}"#;
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/layouts/cutlass{t}"), json).await.0, 200);
    let msg = ws.next().await.unwrap().unwrap().into_text().unwrap();
    assert!(msg.contains(r#""active":"cutlass""#), "{msg}");
    let (_, _, list) = http_get(&srv.base, &format!("/api/layouts{t}")).await;
    assert!(list.contains(r#""active":"cutlass""#), "{list}");

    // Umschalten, Unbekanntes wird abgelehnt, und die Wahl überlebt einen Neustart der Liste.
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/active{t}"), r#"{"id":"standard"}"#).await.0, 204);
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/active{t}"), r#"{"id":"gibtsnicht"}"#).await.0, 404);
    assert_eq!(http_send(&srv.base, "PUT", "/api/active", r#"{"id":"standard"}"#).await.0, 401);
    let (_, _, list) = http_get(&srv.base, &format!("/api/layouts{t}")).await;
    assert!(list.contains(r#""active":"standard""#), "{list}");
    assert!(srv.dir.join("active-layout.txt").exists());
}

#[tokio::test]
async fn presets_can_be_saved_listed_restored_and_deleted() {
    let srv = start_test_server(false).await;
    let t = format!("?token={TOKEN}");
    let layout = r#"{"name":"Mein Stand","pages":[{"id":"p","title":"P","groups":[{"buttons":[{"id":"g","label":"Gear","key":"N"}]}]}]}"#;
    let body = format!(r#"{{"name":"Vor dem Umbau","layoutId":"cutlass","layout":{layout}}}"#);

    let (status, created) = http_send(&srv.base, "POST", &format!("/api/presets{t}"), &body).await;
    assert_eq!(status, 200, "{created}");
    assert!(created.contains(r#""id":"vor-dem-umbau""#), "{created}");
    // Gleicher Name: eigene ID, nichts wird überschrieben.
    let (_, again) = http_send(&srv.base, "POST", &format!("/api/presets{t}"), &body).await;
    assert!(again.contains(r#""id":"vor-dem-umbau-2""#), "{again}");

    let (_, _, list) = http_get(&srv.base, &format!("/api/presets{t}")).await;
    assert!(list.contains("Vor dem Umbau") && list.contains("Mein Stand"), "{list}");
    assert!(srv.dir.join("presets/vor-dem-umbau.json").exists());

    let (status, _, got) = http_get(&srv.base, &format!("/api/presets/vor-dem-umbau{t}")).await;
    assert_eq!(status, 200);
    assert!(got.contains(r#""name":"Mein Stand""#) && !got.contains(r#""id":"cutlass""#), "{got}");

    // Ungültig: leerer Name, kaputtes Layout, ohne Schlüssel, Pfadtricks.
    assert_eq!(http_send(&srv.base, "POST", &format!("/api/presets{t}"), &body.replace("Vor dem Umbau", " ")).await.0, 400);
    assert_eq!(http_send(&srv.base, "POST", &format!("/api/presets{t}"), &body.replace("\"N\"", "\"Hyper\"")).await.0, 400);
    assert_eq!(http_send(&srv.base, "POST", "/api/presets", &body).await.0, 401);
    assert_eq!(http_get(&srv.base, &format!("/api/presets/..%2Fx{t}")).await.0, 404);

    assert_eq!(http_send(&srv.base, "DELETE", &format!("/api/presets/vor-dem-umbau{t}"), "").await.0, 204);
    assert_eq!(http_send(&srv.base, "DELETE", &format!("/api/presets/vor-dem-umbau{t}"), "").await.0, 404);
}

#[tokio::test]
async fn sdk_connects_with_the_pasted_passphrase() {
    let game = sc_telemetry::mock::MockGame::start(0, "geheim-123").await.unwrap();
    game.set_ship(Some(("Aegis Gladius", "AEGS_Gladius")));
    let srv = start_test_server_sdk(false, crate::GameLog::Off, game.addr.port()).await;
    let path = format!("/api/sdk?token={TOKEN}");
    let (status, _, body) = http_get(&srv.base, &path).await;
    assert_eq!(status, 200);
    assert!(body.contains("\"status\":\"off\"") && body.contains("\"configured\":false"), "{body}");

    assert_eq!(http_send(&srv.base, "PUT", &path, r#"{"passphrase":"grün"}"#).await.0, 400);
    assert_eq!(http_send(&srv.base, "PUT", &path, r#"{"passphrase":" geheim-123 "}"#).await.0, 200);
    let mut body = String::new();
    for _ in 0..50 {
        body = http_get(&srv.base, &path).await.2;
        if body.contains("\"connected\"") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(body.contains("\"connected\"") && body.contains("Aegis Gladius") && body.contains("\"actions\":4"), "{body}");
    assert!(!body.contains("geheim"), "Die Passphrase darf nie zurückkommen: {body}");
    assert!(srv.dir.join("sdk-passphrase.bin").exists());

    // Trennen löscht auch die gespeicherte Passphrase.
    let (status, body) = http_send(&srv.base, "PUT", &path, r#"{"passphrase":null}"#).await;
    assert_eq!(status, 200);
    assert!(body.contains("\"off\"") && !body.contains("Gladius"), "{body}");
    assert!(!srv.dir.join("sdk-passphrase.bin").exists());
}

#[tokio::test]
async fn real_state_reaches_the_phone_but_not_the_overlay() {
    let game = sc_telemetry::mock::MockGame::start(0, "geheim-123").await.unwrap();
    game.set_ship(Some(("Aegis Gladius", "AEGS_Gladius")));
    let srv = start_test_server_sdk(false, crate::GameLog::Off, game.addr.port()).await;
    let (_, _, info) = http_get(&srv.base, &format!("/api/info?token={TOKEN}")).await;
    let overlay = info.split("?overlay=").nth(1).unwrap().split('"').next().unwrap().to_string();
    let (mut phone, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws?token={TOKEN}", srv.base)).await.unwrap();
    let (mut stream, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws?token={overlay}", srv.base)).await.unwrap();
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/sdk?token={TOKEN}"), r#"{"passphrase":"geheim-123"}"#).await.0, 200);

    let mut wait_for = async |part: &str| {
        let found = async {
            loop {
                let msg = phone.next().await.unwrap().unwrap().into_text().unwrap();
                if msg.starts_with(r#"{"t":"sdk""#) && msg.contains(part) {
                    return;
                }
            }
        };
        tokio::time::timeout(Duration::from_secs(10), found).await.unwrap_or_else(|_| panic!("{part} kam nicht an"));
    };
    wait_for(r#""v_lights":false"#).await;
    game.edit_ship(|s| s.lights_enabled = true);
    wait_for(r#""v_lights":true"#).await;
    game.set_operator_mode(Some(7));
    wait_for(r#""mode":"mining""#).await;
    assert!(srv.rec.0.lock().unwrap().is_empty(), "Telemetrie darf nie eine Taste auslösen");

    // Das Overlay ist im Stream zu sehen: Dort kommt nichts davon an.
    while let Ok(Some(Ok(msg))) = tokio::time::timeout(Duration::from_millis(300), stream.next()).await {
        let msg = msg.into_text().unwrap();
        assert!(!msg.contains(r#""t":"sdk""#) && !msg.contains("Gladius"), "{msg}");
    }
}

#[test]
fn sdk_setup_is_only_for_this_pc() {
    assert!(sdk::from_this_pc("127.0.0.1".parse().unwrap()));
    assert!(sdk::from_this_pc("::1".parse().unwrap()));
    assert!(sdk::from_this_pc("::ffff:127.0.0.1".parse().unwrap()));
    assert!(!sdk::from_this_pc("192.168.1.20".parse().unwrap()));
}

#[tokio::test]
async fn buttons_act_directly_and_the_key_steps_in() {
    let game = sc_telemetry::mock::MockGame::start(0, "geheim-123").await.unwrap();
    let srv = start_test_server_sdk(false, crate::GameLog::Off, game.addr.port()).await;
    let t = format!("?token={TOKEN}");
    let json = r#"{"name":"D","pages":[{"id":"p","title":"P","groups":[{"buttons":[
        {"id":"licht","label":"L","key":"L","action":"v_lights"},
        {"id":"ping","label":"P","key":"Tab","mode":"hold","action":"v_invoke_ping"},
        {"id":"lang","label":"P","key":"Tab","mode":"long","holdMs":700,"action":"v_invoke_ping"},
        {"id":"scan","label":"S","key":"V","action":"v_toggle_scan_mode"},
        {"id":"anzeige","label":"","key":"F1","show":"shields"},
        {"id":"scanmodus","label":"","key":"F1","action":"v_set_scan_mode","direct":true},
        {"id":"ohne","label":"","key":"F1","action":"v_gibt_es_nicht","direct":true},
        {"id":"makro","label":"M","key":"L","action":"v_lights","then":[{"key":"U","delayMs":1},{"key":"G","delayMs":1,"action":"v_toggle_landing_system"}]}]}]}]}"#;
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/layouts/d{t}"), json).await.0, 200);
    assert_eq!(http_send(&srv.base, "PUT", &format!("/api/sdk{t}"), r#"{"passphrase":"geheim-123"}"#).await.0, 200);
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws{t}", srv.base)).await.unwrap();
    let wait_for = async |ws: &mut tokio_tungstenite::WebSocketStream<_>, part: &str| {
        let found = async { while !ws.next().await.unwrap().unwrap().into_text().unwrap().contains(part) {} };
        tokio::time::timeout(Duration::from_secs(10), found).await.unwrap_or_else(|_| panic!("{part} kam nicht an"));
    };
    wait_for(&mut ws, r#""live":true"#).await;
    let press = async |ws: &mut tokio_tungstenite::WebSocketStream<_>, id: &str| {
        ws.send(TMsg::text(format!(r#"{{"t":"down","layout":"d","button":"{id}"}}"#))).await.unwrap();
        tokio::time::sleep(Duration::from_millis(ws::TAP_MS + 120)).await;
    };
    let keys = || std::mem::take(&mut *srv.rec.0.lock().unwrap());

    press(&mut ws, "licht").await;
    press(&mut ws, "lang").await;
    assert_eq!(game.triggered(), [("v_lights".to_string(), None), ("v_invoke_ping".to_string(), Some(700))]);
    press(&mut ws, "anzeige").await;
    assert!(keys().is_empty(), "direkt ausgelöst, also keine Taste");

    // Makro: Jeder Schritt geht direkt, wenn das Spiel ihn anbietet, sonst über seine Taste.
    press(&mut ws, "makro").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let direct: Vec<String> = game.triggered().into_iter().skip(2).map(|(a, _)| a).collect();
    assert_eq!(direct, ["v_lights", "v_toggle_landing_system"]);
    assert_eq!(keys().iter().filter(|k| k.1).count(), 1);

    // Aktion ohne Taste: nur direkt, die Platzhalter-Taste wird nie gedrückt.
    press(&mut ws, "scanmodus").await;
    assert_eq!(game.triggered().last().unwrap().0, "v_set_scan_mode");
    press(&mut ws, "ohne").await;
    assert!(keys().is_empty());
    wait_for(&mut ws, r#"{"t":"refused","reason":"needsGame"}"#).await;

    // Bietet das Spiel die Aktion nicht an oder soll gehalten werden, geht es über die Taste.
    press(&mut ws, "scan").await;
    press(&mut ws, "ping").await;
    let k = keys();
    assert_eq!((k.len(), k[0].1, k[1].1, k[2].1), (3, true, false, true), "{k:?}");
    ws.send(TMsg::text(r#"{"t":"up","layout":"d","button":"ping"}"#)).await.unwrap();

    // Aktionen im Spiel ausgeschaltet: Taste.
    game.answer_actions(None);
    press(&mut ws, "licht").await;
    assert_eq!(keys().iter().filter(|k| k.1).count(), 1);
    // Vom Spiel gesperrt: keine Taste, sondern eine Meldung. Ein Makro endet an dieser Stelle.
    game.answer_actions(Some(7));
    press(&mut ws, "licht").await;
    wait_for(&mut ws, r#"{"t":"refused","reason":"notNow"}"#).await;
    press(&mut ws, "makro").await;
    wait_for(&mut ws, r#"{"t":"refused","reason":"notNow"}"#).await;
    assert!(keys().is_empty());

    // Die Liste für den Baukasten kommt vom laufenden Spiel.
    let (status, list) = http_send(&srv.base, "GET", &format!("/api/sdk/actions{t}"), "").await;
    assert!(status == 200 && list.contains(r#"{"name":"v_set_scan_mode","category":"seat_general"}"#), "{status} {list}");
}
