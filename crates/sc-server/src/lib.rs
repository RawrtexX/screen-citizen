//! Lokaler Server: liefert die Panel-Web-App aus, stellt die Layouts bereit und
//! nimmt über WebSocket Knopfdrücke entgegen, die als Tastendrücke ans System gehen.
//!
//! Zwei Zugänge:
//! - **WLAN** (Tablet/Handy): HTTPS mit TLS 1.3 auf `Config::port` (Standard 7878).
//! - **Dieser PC** (Panel-Fenster der Desktop-App): HTTP nur auf 127.0.0.1, `Config::local_port`
//!   (Standard 7877). Verlässt den Rechner nicht und braucht daher kein TLS.
//!
//! Beide verlangen den Zugangsschlüssel. Details: SECURITY.md.

mod game;
mod layouts;
mod presets;
mod sdk;
pub mod gamelog;
pub mod keybinds;
pub mod security;
pub mod tls;
mod ws;

pub use layouts::{default_dir as default_layouts_dir, ensure_dir as ensure_layouts_dir};

use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{header, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rust_embed::RustEmbed;
use sc_core::{InputBackend, Layout};
use security::{FailLimiter, TokenStore};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

#[derive(RustEmbed)]
#[folder = "../../web/dist"]
#[allow_missing = true]
struct WebAssets;

#[derive(Debug, Clone)]
pub struct Config {
    /// HTTPS-Port für Geräte im WLAN.
    pub port: u16,
    /// HTTP-Port nur für diesen PC (127.0.0.1).
    pub local_port: u16,
    /// Ordner für Schlüssel und Zertifikat.
    pub data_dir: PathBuf,
    pub layouts_dir: PathBuf,
    /// Geräte im WLAN zulassen. Aus: nur dieser PC.
    pub lan: bool,
    /// Wo die `Game.log` für die Schiffserkennung gesucht wird.
    pub game_log: GameLog,
    /// Feste `actionmaps.xml` für den Import der Tastenbelegung. Ohne: übliche Orte.
    pub actionmaps: Option<PathBuf>,
    /// Port der offiziellen Telemetrie-Schnittstelle des Spiels auf diesem PC.
    pub sdk_port: u16,
}

/// Quelle für die Schiffserkennung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameLog {
    /// Übliche Installationsorte durchsuchen.
    Auto,
    /// Genau diese Datei lesen.
    Path(PathBuf),
    /// Keine Schiffserkennung.
    Off,
}

impl Config {
    pub fn new() -> Self {
        let data_dir = layouts::data_dir();
        Config { port: 7878, local_port: 7877, layouts_dir: data_dir.join("layouts"), data_dir, lan: true, game_log: GameLog::Auto, actionmaps: None, sdk_port: sc_telemetry::DEFAULT_PORT }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) struct AppState {
    pub backend: Arc<dyn InputBackend>,
    pub layouts_dir: PathBuf,
    pub layouts: RwLock<BTreeMap<String, Layout>>,
    pub token: TokenStore,
    pub limiter: FailLimiter,
    /// WLAN-Adresse ohne Schlüssel, z. B. `https://192.168.1.5:7878`.
    pub lan_base: Option<String>,
    pub local_base: String,
    pub fingerprint: Option<String>,
    /// Eigene Zertifizierungsstelle (DER), zum Installieren auf Handy/Tablet.
    pub ca_der: Option<Vec<u8>>,
    pub ca_fingerprint: Option<String>,
    /// Spielgeschehen aus der Game.log (Schiff, Ereignisse, Statistik).
    pub game_state: tokio::sync::watch::Receiver<gamelog::GameState>,
    /// Wo das Spiel liegt.
    pub game: game::GameDirs,
    /// Fest eingestellte actionmaps.xml (Kommandozeile), sonst aus den Spielordnern.
    pub actionmaps: Option<PathBuf>,
    /// Schlüssel nur zum Mitlesen (Stream-Overlay). Kann keine Tasten auslösen.
    pub overlay_token: TokenStore,
    /// Makros, die gerade laufen (Layout, Knopf), damit Doppeltippen sie nicht doppelt startet.
    pub running_macros: std::sync::Mutex<std::collections::HashSet<(String, String)>>,
    /// Das Layout, das gerade auf allen Geräten gezeigt wird (Handy folgt dem PC und umgekehrt).
    pub active: RwLock<Option<String>>,
    active_file: PathBuf,
    /// Eigene Presets (gesicherte Layout-Stände).
    pub presets_dir: PathBuf,
    /// Zählt jede Änderung an Layouts oder am aktiven Layout; Geräte laden dann neu.
    pub layouts_rev: tokio::sync::watch::Sender<u64>,
    /// Verbindung zur offiziellen Schnittstelle des Spiels.
    pub sdk: sdk::Sdk,
}

impl AppState {
    fn reload(&self) -> Vec<(String, String)> {
        let result = layouts::load_all(&self.layouts_dir);
        *self.layouts.write().unwrap() = result.layouts;
        result.errors
    }

    /// Das aktive Layout, falls es noch existiert.
    pub(crate) fn active_id(&self) -> Option<String> {
        let id = self.active.read().unwrap().clone()?;
        self.layouts.read().unwrap().contains_key(&id).then_some(id)
    }

    /// Meldet allen verbundenen Geräten, dass sich Layouts oder das aktive Layout geändert haben.
    pub(crate) fn bump_layouts(&self) {
        self.layouts_rev.send_modify(|n| *n += 1);
    }

    fn set_active(&self, id: &str) {
        if self.active.read().unwrap().as_deref() == Some(id) {
            return;
        }
        *self.active.write().unwrap() = Some(id.to_string());
        if let Err(e) = std::fs::write(&self.active_file, id) {
            tracing::warn!("Aktives Layout konnte nicht gespeichert werden: {e}");
        }
        self.bump_layouts();
    }

    fn with_token(base: &str, token: &str) -> String {
        format!("{base}/?token={token}")
    }

    fn lan_url(&self) -> Option<String> {
        self.lan_base.as_deref().map(|b| Self::with_token(b, &self.token.get()))
    }

    fn local_url(&self) -> String {
        Self::with_token(&self.local_base, &self.token.get())
    }

    /// Adresse für das Stream-Overlay (nur auf diesem PC, nur lesen).
    fn overlay_url(&self) -> String {
        format!("{}/?overlay={}", self.local_base, self.overlay_token.get())
    }
}

/// Ein laufender Server.
pub struct Running {
    state: Arc<AppState>,
    pub local_addr: SocketAddr,
    pub lan_addr: Option<SocketAddr>,
    /// SHA-256-Fingerabdruck des TLS-Zertifikats.
    pub fingerprint: Option<String>,
    pub tasks: Vec<tokio::task::JoinHandle<std::io::Result<()>>>,
}

impl Running {
    /// Adresse für diesen PC, mit Schlüssel.
    pub fn local_url(&self) -> String {
        self.state.local_url()
    }
    /// Adresse für Geräte im WLAN, mit Schlüssel.
    pub fn lan_url(&self) -> Option<String> {
        self.state.lan_url()
    }
    /// Neuen Schlüssel erzeugen. Alle verbundenen Geräte müssen neu scannen.
    pub fn rotate_token(&self) -> std::io::Result<()> {
        self.state.token.rotate().map(|_| ())
    }
}

/// Startet den Server im aktuellen Tokio-Runtime und kehrt sofort zurück.
pub async fn start(config: Config, backend: Arc<dyn InputBackend>) -> anyhow::Result<Running> {
    let token = TokenStore::load_or_create(&config.data_dir.join("token.txt"))?;
    start_with_token(config, backend, token).await
}

pub async fn start_with_token(
    config: Config,
    backend: Arc<dyn InputBackend>,
    token: TokenStore,
) -> anyhow::Result<Running> {
    layouts::ensure_dir(&config.layouts_dir)?;

    let local_listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, config.local_port)).await?;
    let local_addr = local_listener.local_addr()?;

    let mut lan = None;
    if config.lan {
        let listener = std::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, config.port))?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let ip = local_ip_address::local_ip().ok();
        let mut hosts = vec!["localhost".to_string(), "127.0.0.1".to_string()];
        if let Some(ip) = ip {
            hosts.push(ip.to_string());
        }
        let material = tls::load_or_create(&config.data_dir.join("tls"), &hosts)?;
        let base = ip.map(|ip| format!("https://{ip}:{}", addr.port()));
        lan = Some((listener, addr, material, base));
    }

    let (game_tx, game_rx) = tokio::sync::watch::channel(gamelog::GameState::default());
    let overlay_token = TokenStore::load_or_create(&config.data_dir.join("overlay-token.txt"))?;
    let state = Arc::new(AppState {
        backend,
        layouts_dir: config.layouts_dir.clone(),
        layouts: RwLock::new(BTreeMap::new()),
        token,
        limiter: FailLimiter::default(),
        lan_base: lan.as_ref().and_then(|l| l.3.clone()),
        local_base: format!("http://127.0.0.1:{}", local_addr.port()),
        fingerprint: lan.as_ref().map(|l| l.2.fingerprint.clone()),
        ca_der: lan.as_ref().map(|l| l.2.ca_der.clone()),
        ca_fingerprint: lan.as_ref().map(|l| l.2.ca_fingerprint.clone()),
        game_state: game_rx,
        game: game::GameDirs::load(&config.data_dir, config.game_log.clone()),
        actionmaps: config.actionmaps.clone(),
        overlay_token,
        running_macros: Default::default(),
        active: RwLock::new(std::fs::read_to_string(config.data_dir.join("active-layout.txt")).ok().map(|s| s.trim().to_string()).filter(|s| layouts::valid_id(s))),
        active_file: config.data_dir.join("active-layout.txt"),
        presets_dir: config.data_dir.join("presets"),
        layouts_rev: tokio::sync::watch::channel(0).0,
        sdk: sdk::Sdk::start(&config.data_dir, config.sdk_port),
    });
    state.reload();
    let app = router(state.clone());

    let mut tasks = Vec::new();
    tokio::task::spawn_blocking(precompress_web);
    let local_app = app.clone().into_make_service_with_connect_info::<SocketAddr>();
    tasks.push(tokio::spawn(async move { axum::serve(local_listener, local_app).await }));

    if state.game.enabled() {
        // Spielordner suchen: sofort beim Start, danach jede Minute, solange keiner gefunden ist.
        let s = state.clone();
        tasks.push(tokio::spawn(async move {
            loop {
                if s.game.needs_scan() {
                    let s2 = s.clone();
                    let _ = tokio::task::spawn_blocking(move || s2.game.rescan()).await;
                }
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            }
        }));
        let s = state.clone();
        let candidates: gamelog::Candidates = Arc::new(move || s.game.log_candidates());
        tasks.push(tokio::spawn(async move {
            gamelog::watch_log(candidates, game_tx, std::time::Duration::from_secs(1)).await;
            Ok(())
        }));
    }

    let mut lan_addr = None;
    let mut fingerprint = None;
    if let Some((listener, addr, material, _)) = lan {
        let rustls = axum_server::tls_rustls::RustlsConfig::from_config(tls::server_config(&material)?);
        let server = axum_server::from_tcp_rustls(listener, rustls)?;
        let service = app.into_make_service_with_connect_info::<SocketAddr>();
        tasks.push(tokio::spawn(async move { server.serve(service).await }));
        lan_addr = Some(addr);
        fingerprint = Some(material.fingerprint);
    }

    Ok(Running { state, local_addr, lan_addr, fingerprint, tasks })
}

fn router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/api/info", get(info))
        .route("/api/layouts", get(list_layouts))
        .route("/api/layouts/{id}", get(get_layout).put(put_layout).delete(delete_layout))
        .route("/api/active", axum::routing::put(put_active))
        .route("/api/presets", get(presets::list).post(presets::create))
        .route("/api/presets/{id}", get(presets::get).delete(presets::delete))
        .route("/api/qr.svg", get(qr_svg))
        .route("/api/token/rotate", post(rotate_token))
        .route("/api/keybinds", get(keybinds::list))
        .route("/api/keybinds/import", post(keybinds::import))
        .route("/api/templates", get(templates))
        .route("/api/game", get(game::get).put(game::put))
        .route("/api/game/scan", post(game::scan))
        .route("/api/sdk", get(sdk::get).put(sdk::put))
        .route("/api/sdk/actions", get(sdk::actions))
        .route("/api/overlay/rotate", post(rotate_overlay))
        .route("/ws", get(ws::handler))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), require_token));
    // Nach route_layer angehängt: ohne Zugangsschlüssel erreichbar.
    let api = api.route("/ca.crt", get(ca_cert));
    api.fallback(static_file)
        .layer(axum::middleware::map_response(|mut res: Response| async move {
            security::add_security_headers(res.headers_mut());
            res
        }))
        .with_state(state)
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
}

async fn require_token(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Query(q): Query<TokenQuery>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let ip = peer.ip();
    if !security::is_local_network(ip) {
        tracing::warn!(%ip, "Zugriff von außerhalb des eigenen Netzes abgelehnt");
        return (StatusCode::FORBIDDEN, "Nur aus dem eigenen Netzwerk erreichbar").into_response();
    }
    if state.limiter.blocked(ip) {
        return (StatusCode::TOO_MANY_REQUESTS, "Zu viele falsche Versuche. Bitte eine Minute warten.")
            .into_response();
    }
    if !security::same_origin(req.headers()) {
        return (StatusCode::FORBIDDEN, "Fremde Herkunft").into_response();
    }
    let header_token = req
        .headers()
        .get("x-screen-citizen-token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let given = q.token.or(header_token).unwrap_or_default();
    // Der Overlay-Schlüssel öffnet nur die WebSocket-Verbindung, und die nur zum Mitlesen.
    if req.uri().path() == "/ws" && state.overlay_token.matches(&given) {
        let mut req = req;
        req.extensions_mut().insert(ws::ReadOnly);
        return next.run(req).await;
    }
    if !state.token.matches(&given) {
        state.limiter.record_fail(ip);
        tracing::warn!(%ip, "Falscher Zugangsschlüssel");
        return (StatusCode::UNAUTHORIZED, "Zugangsschlüssel fehlt oder ist falsch. Bitte den QR-Code neu scannen.")
            .into_response();
    }
    let mut res = next.run(req).await;
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    version: &'static str,
    backend: &'static str,
    lan_url: Option<String>,
    tls_fingerprint: Option<String>,
    /// Fingerabdruck der eigenen Zertifizierungsstelle (zum Vergleichen beim Installieren).
    ca_fingerprint: Option<String>,
    layouts_dir: String,
    /// Adresse für ein Stream-Overlay in OBS (nur auf diesem PC, nur lesen).
    overlay_url: String,
}

async fn info(State(state): State<Arc<AppState>>) -> Json<Info> {
    Json(Info {
        version: env!("CARGO_PKG_VERSION"),
        backend: state.backend.name(),
        lan_url: state.lan_url(),
        tls_fingerprint: state.fingerprint.clone(),
        ca_fingerprint: state.ca_fingerprint.clone(),
        layouts_dir: state.layouts_dir.display().to_string(),
        overlay_url: state.overlay_url(),
    })
}

/// Neuer Overlay-Schlüssel, z. B. wenn die Adresse im Stream zu sehen war.
async fn rotate_overlay(State(state): State<Arc<AppState>>) -> Response {
    match state.overlay_token.rotate() {
        Ok(_) => Json(serde_json::json!({ "overlayUrl": state.overlay_url() })).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Serialize)]
struct Rotated {
    token: String,
}

/// Neuer Schlüssel: alle anderen Geräte verlieren den Zugang, bis sie neu scannen.
async fn rotate_token(State(state): State<Arc<AppState>>) -> Response {
    match state.token.rotate() {
        Ok(token) => {
            tracing::info!("Zugangsschlüssel erneuert");
            Json(Rotated { token }).into_response()
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LayoutSummary {
    id: String,
    name: String,
    description: String,
    ships: Vec<String>,
    lang: Option<String>,
    on_foot: bool,
    mode: Option<sc_core::LayoutMode>,
}

#[derive(Serialize)]
struct LayoutList {
    layouts: Vec<LayoutSummary>,
    /// Das Layout, das alle Geräte gerade zeigen sollen.
    active: Option<String>,
    errors: Vec<LayoutFileError>,
}

#[derive(Serialize)]
struct LayoutFileError {
    file: String,
    message: String,
}

/// Lädt die Layouts bei jedem Aufruf neu, damit Änderungen an den Dateien sofort wirken.
async fn list_layouts(State(state): State<Arc<AppState>>) -> Json<LayoutList> {
    let errors = state.reload();
    let layouts = state
        .layouts
        .read()
        .unwrap()
        .values()
        .map(|l| LayoutSummary {
            id: l.id.clone(),
            name: l.name.clone(),
            description: l.description.clone(),
            ships: l.ships.clone(),
            lang: l.lang.clone(),
            on_foot: l.on_foot,
            mode: l.mode,
        })
        .collect();
    Json(LayoutList {
        layouts,
        active: state.active_id(),
        errors: errors.into_iter().map(|(file, message)| LayoutFileError { file, message }).collect(),
    })
}

async fn get_layout(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    match state.layouts.read().unwrap().get(&id) {
        Some(layout) => Json(layout.clone()).into_response(),
        None => (StatusCode::NOT_FOUND, "Layout nicht gefunden").into_response(),
    }
}

/// Speichert ein Layout (neu oder geändert). Ungültige Layouts werden mit Fehlermeldung abgelehnt.
async fn put_layout(State(state): State<Arc<AppState>>, Path(id): Path<String>, body: String) -> Response {
    if !layouts::valid_id(&id) {
        return (StatusCode::BAD_REQUEST, "Ungültige ID: nur a–z, 0–9, - und _ erlaubt").into_response();
    }
    if body.len() > 256 * 1024 {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Layout zu groß").into_response();
    }
    {
        let store = state.layouts.read().unwrap();
        if !store.contains_key(&id) && store.len() >= 200 {
            return (StatusCode::CONFLICT, "Höchstens 200 Layouts").into_response();
        }
    }
    let layout = match Layout::from_json(&id, &body) {
        Ok(l) => l,
        Err(e) => return (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    };
    if let Err(e) = layouts::save(&state.layouts_dir, &layout) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    tracing::info!(%id, "Layout gespeichert");
    state.layouts.write().unwrap().insert(id.clone(), layout.clone());
    // Wer ein Layout speichert, will es auch sehen: es wird zum aktiven Layout aller Geräte.
    state.set_active(&id);
    state.bump_layouts();
    Json(layout).into_response()
}

#[derive(Deserialize)]
struct ActiveBody {
    id: String,
}

/// Stellt das Layout ein, das alle Geräte zeigen (z. B. nach einem Wechsel am PC oder am Handy).
async fn put_active(State(state): State<Arc<AppState>>, Json(body): Json<ActiveBody>) -> Response {
    if !state.layouts.read().unwrap().contains_key(&body.id) {
        return (StatusCode::NOT_FOUND, "Layout nicht gefunden").into_response();
    }
    state.set_active(&body.id);
    StatusCode::NO_CONTENT.into_response()
}

async fn delete_layout(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if !layouts::valid_id(&id) || !state.layouts.read().unwrap().contains_key(&id) {
        return (StatusCode::NOT_FOUND, "Layout nicht gefunden").into_response();
    }
    if state.layouts.read().unwrap().len() <= 1 {
        return (StatusCode::CONFLICT, "Das letzte Layout kann nicht gelöscht werden").into_response();
    }
    if let Err(e) = layouts::delete(&state.layouts_dir, &id) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    tracing::info!(%id, "Layout gelöscht");
    state.layouts.write().unwrap().remove(&id);
    state.bump_layouts();
    StatusCode::NO_CONTENT.into_response()
}

/// Mitgelieferte Vorlagen für die Galerie im Panel (immer verfügbar, auch wenn der Nutzer
/// seine Kopien längst geändert oder gelöscht hat).
async fn templates() -> Json<Vec<Layout>> {
    Json(
        layouts::BUNDLED
            .iter()
            .filter_map(|(file, json)| Layout::from_json(file.trim_end_matches(".json"), json).ok())
            .collect(),
    )
}

#[derive(Deserialize)]
struct QrQuery {
    /// `ca`: Adresse des Zertifikats statt der Panel-Adresse (zum Installieren auf dem Handy).
    what: Option<String>,
}

async fn qr_svg(State(state): State<Arc<AppState>>, Query(q): Query<QrQuery>) -> Response {
    let url = if q.what.as_deref() == Some("ca") {
        state.lan_base.as_ref().map(|b| format!("{b}/ca.crt"))
    } else {
        state.lan_url()
    };
    let Some(url) = url else {
        return (StatusCode::NOT_FOUND, "Kein Netzwerkzugriff aktiviert").into_response();
    };
    match qrcode::QrCode::new(url.as_bytes()) {
        Ok(code) => {
            let svg = code
                .render::<qrcode::render::svg::Color>()
                .min_dimensions(240, 240)
                .quiet_zone(true)
                .build();
            ([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response()
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

/// Zertifikat der eigenen Zertifizierungsstelle. Öffentlich (enthält keinen Schlüssel), damit
/// ein Handy es vor dem ersten Scannen laden kann.
async fn ca_cert(State(state): State<Arc<AppState>>) -> Response {
    match &state.ca_der {
        Some(der) => (
            [
                (header::CONTENT_TYPE, "application/x-x509-ca-cert"),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"screen-citizen.crt\""),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            der.clone(),
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "Nur im WLAN-Modus").into_response(),
    }
}

/// Gepackte Fassungen der eingebauten Dateien, beim ersten Abruf erzeugt.
static GZIP_CACHE: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, axum::body::Bytes>>> =
    std::sync::LazyLock::new(Default::default);

fn compressible(mime: &str) -> bool {
    mime.starts_with("text/")
        || mime.contains("javascript")
        || mime.contains("json")
        || mime.contains("svg")
        || mime.contains("manifest")
}

fn gzip(path: &str, data: &[u8]) -> axum::body::Bytes {
    use std::io::Write;
    let mut cache = GZIP_CACHE.lock().unwrap();
    cache
        .entry(path.to_string())
        .or_insert_with(|| {
            let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
            let _ = enc.write_all(data);
            axum::body::Bytes::from(enc.finish().unwrap_or_default())
        })
        .clone()
}

/// Packt alle Textdateien vorab (im Hintergrund beim Start), damit schon der erste
/// Seitenaufruf nicht auf das Packen warten muss.
fn precompress_web() {
    for path in WebAssets::iter() {
        if let Some(f) = WebAssets::get(&path) {
            if compressible(f.metadata.mimetype()) && f.data.len() > 1024 {
                gzip(&path, &f.data);
            }
        }
    }
}

/// Kennung der eingebauten Oberfläche. `index.html` nennt die Dateien samt Inhalts-Hash, ändert sich
/// also mit jeder neuen Fassung.
pub(crate) fn web_build() -> &'static str {
    static BUILD: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let hash = WebAssets::get("index.html").map(|f| f.metadata.sha256_hash()).unwrap_or_default();
        hash.iter().take(8).map(|b| format!("{b:02x}")).collect()
    });
    &BUILD
}

/// Liefert die Web-Oberfläche. Dateien unter `assets/` tragen einen Inhalts-Hash im Namen
/// und dürfen dauerhaft im Browser bleiben; `index.html` wird jedes Mal kurz nachgefragt
/// (ETag, Antwort 304 ohne Inhalt, wenn sich nichts geändert hat). Text wird gepackt (gzip).
async fn static_file(uri: Uri, headers: axum::http::HeaderMap) -> Response {
    let path = uri.path().trim_start_matches('/');
    let mut path = if path.is_empty() { "index.html" } else { path };
    let file = match WebAssets::get(path) {
        Some(f) => f,
        None => match WebAssets::get("index.html") {
            Some(f) => {
                path = "index.html";
                f
            }
            None => {
                return (
                    StatusCode::NOT_FOUND,
                    "Web-Oberfläche fehlt. Bitte zuerst im Ordner web/ `npm run build` ausführen.",
                )
                    .into_response()
            }
        },
    };
    let etag = format!(
        "\"{}\"",
        file.metadata.sha256_hash()[..12].iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    let cache = if path.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
    let mut res_headers = axum::http::HeaderMap::new();
    res_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    res_headers.insert(header::VARY, HeaderValue::from_static("accept-encoding"));
    if let Ok(v) = HeaderValue::from_str(&etag) {
        res_headers.insert(header::ETAG, v);
    }
    let not_modified = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    if not_modified {
        return (StatusCode::NOT_MODIFIED, res_headers).into_response();
    }
    let mime = file.metadata.mimetype().to_string();
    let wants_gzip = headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|e| e.trim().starts_with("gzip")));
    if let Ok(v) = HeaderValue::from_str(&mime) {
        res_headers.insert(header::CONTENT_TYPE, v);
    }
    if wants_gzip && compressible(&mime) && file.data.len() > 1024 {
        res_headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        let body = gzip(path, &file.data);
        return (res_headers, body).into_response();
    }
    (res_headers, file.data).into_response()
}

#[cfg(test)]
mod tests;
