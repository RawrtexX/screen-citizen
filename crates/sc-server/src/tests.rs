use super::*;
use futures_util::{SinkExt, StreamExt};
use sc_core::Key;
use std::sync::Mutex;
use std::time::Duration;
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

async fn start_test_server() -> (Running, Arc<Recorder>, String, PathBuf) {
    let dir = std::env::temp_dir().join(format!("sc-srv-{}-{}", std::process::id(), random_token()));
    let config = Config { port: 0, layouts_dir: dir.clone(), localhost_only: true, token: "geheim".into() };
    let rec = Arc::new(Recorder::default());
    let running = start(config, rec.clone()).await.unwrap();
    let base = format!("127.0.0.1:{}", running.addr.port());
    (running, rec, base, dir)
}

async fn http_get(base: &str, path: &str) -> (u16, String) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut s = tokio::net::TcpStream::connect(base).await.unwrap();
    let req = format!("GET {path} HTTP/1.1\r\nHost: {base}\r\nConnection: close\r\n\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut buf = String::new();
    s.read_to_string(&mut buf).await.unwrap();
    let status = buf[9..12].parse().unwrap();
    let body = buf.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
    (status, body)
}

#[tokio::test]
async fn api_requires_token() {
    let (_srv, _rec, base, dir) = start_test_server().await;
    assert_eq!(http_get(&base, "/api/layouts").await.0, 401);
    assert_eq!(http_get(&base, "/api/layouts?token=falsch").await.0, 401);
    let (status, body) = http_get(&base, "/api/layouts?token=geheim").await;
    assert_eq!(status, 200);
    assert!(body.contains("\"standard\""), "{body}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn websocket_presses_keys_from_layout() {
    let (_srv, rec, base, dir) = start_test_server().await;
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{base}/ws?token=geheim")).await.unwrap();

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
    std::fs::remove_dir_all(dir).unwrap();
}
