//! Lokaler Server: liefert die Panel-Web-App aus, stellt die Layouts bereit und
//! nimmt über WebSocket Knopfdrücke entgegen, die als Tastendrücke ans System gehen.

mod layouts;
mod ws;

pub use layouts::{default_dir as default_layouts_dir, ensure_dir as ensure_layouts_dir};

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use rust_embed::RustEmbed;
use sc_core::{InputBackend, Layout};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

#[derive(RustEmbed)]
#[folder = "../../web/dist"]
#[allow_missing = true]
struct WebAssets;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub layouts_dir: PathBuf,
    /// Nur vom eigenen PC erreichbar (kein Tablet/Handy im WLAN).
    pub localhost_only: bool,
    /// Zugangsschlüssel. Ohne Schlüssel kann niemand im WLAN Tasten auslösen.
    pub token: String,
}

impl Config {
    pub fn new(port: u16) -> Self {
        Config {
            port,
            layouts_dir: layouts::default_dir(),
            localhost_only: false,
            token: random_token(),
        }
    }
}

pub fn random_token() -> String {
    let mut bytes = [0u8; 12];
    getrandom::fill(&mut bytes).expect("Zufallszahlen nicht verfügbar");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) struct AppState {
    pub config: Config,
    pub backend: Arc<dyn InputBackend>,
    pub layouts: RwLock<BTreeMap<String, Layout>>,
    pub lan_url: Option<String>,
}

impl AppState {
    fn reload(&self) -> Vec<(String, String)> {
        let result = layouts::load_all(&self.config.layouts_dir);
        *self.layouts.write().unwrap() = result.layouts;
        result.errors
    }
}

/// Ein laufender Server.
pub struct Running {
    pub local_url: String,
    pub lan_url: Option<String>,
    pub addr: SocketAddr,
    pub task: tokio::task::JoinHandle<std::io::Result<()>>,
}

/// Startet den Server im aktuellen Tokio-Runtime und kehrt sofort zurück.
pub async fn start(config: Config, backend: Arc<dyn InputBackend>) -> anyhow::Result<Running> {
    layouts::ensure_dir(&config.layouts_dir)?;
    let ip = if config.localhost_only { IpAddr::V4(Ipv4Addr::LOCALHOST) } else { IpAddr::V4(Ipv4Addr::UNSPECIFIED) };
    let listener = tokio::net::TcpListener::bind((ip, config.port)).await?;
    let addr = listener.local_addr()?;
    let local_url = format!("http://127.0.0.1:{}/?token={}", addr.port(), config.token);
    let lan_url = if config.localhost_only {
        None
    } else {
        local_ip_address::local_ip()
            .ok()
            .map(|ip| format!("http://{ip}:{}/?token={}", addr.port(), config.token))
    };
    let state = Arc::new(AppState {
        backend,
        layouts: RwLock::new(BTreeMap::new()),
        lan_url: lan_url.clone(),
        config,
    });
    state.reload();
    let app = router(state);
    let task = tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(Running { local_url, lan_url, addr, task })
}

fn router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/api/info", get(info))
        .route("/api/layouts", get(list_layouts))
        .route("/api/layouts/{id}", get(get_layout))
        .route("/api/qr.svg", get(qr_svg))
        .route("/ws", get(ws::handler))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), require_token));
    api.fallback(static_file).with_state(state)
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
}

async fn require_token(
    State(state): State<Arc<AppState>>,
    Query(q): Query<TokenQuery>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let header_token = req
        .headers()
        .get("x-screen-citizen-token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let given = q.token.or(header_token);
    if given.as_deref() == Some(state.config.token.as_str()) {
        next.run(req).await
    } else {
        (StatusCode::UNAUTHORIZED, "Zugangsschlüssel fehlt oder ist falsch. Bitte den QR-Code neu scannen.")
            .into_response()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    version: &'static str,
    backend: &'static str,
    lan_url: Option<String>,
    layouts_dir: String,
}

async fn info(State(state): State<Arc<AppState>>) -> Json<Info> {
    Json(Info {
        version: env!("CARGO_PKG_VERSION"),
        backend: state.backend.name(),
        lan_url: state.lan_url.clone(),
        layouts_dir: state.config.layouts_dir.display().to_string(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LayoutSummary {
    id: String,
    name: String,
    description: String,
}

#[derive(Serialize)]
struct LayoutList {
    layouts: Vec<LayoutSummary>,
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
        .map(|l| LayoutSummary { id: l.id.clone(), name: l.name.clone(), description: l.description.clone() })
        .collect();
    Json(LayoutList {
        layouts,
        errors: errors.into_iter().map(|(file, message)| LayoutFileError { file, message }).collect(),
    })
}

async fn get_layout(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    match state.layouts.read().unwrap().get(&id) {
        Some(layout) => Json(layout.clone()).into_response(),
        None => (StatusCode::NOT_FOUND, "Layout nicht gefunden").into_response(),
    }
}

async fn qr_svg(State(state): State<Arc<AppState>>) -> Response {
    let Some(url) = &state.lan_url else {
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

async fn static_file(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    let file = WebAssets::get(path).or_else(|| WebAssets::get("index.html"));
    match file {
        Some(f) => {
            let mime = f.metadata.mimetype().to_string();
            ([(header::CONTENT_TYPE, mime)], f.data).into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            "Web-Oberfläche fehlt. Bitte zuerst im Ordner web/ `npm run build` ausführen.",
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests;
