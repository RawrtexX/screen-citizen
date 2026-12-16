//! Eigene Presets: gesicherte Stände eines Layouts, getrennt von den Layouts selbst.
//!
//! Ein Preset ist eine Kopie des ganzen Layouts mit einem Namen. Man legt es im Gestalter an
//! und kann später den Stand wiederherstellen, auch wenn das Layout inzwischen anders aussieht.

use crate::layouts::valid_id;
use crate::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use sc_core::Layout;
use serde::{Deserialize, Serialize};
use std::path::Path as FsPath;
use std::sync::Arc;

const MAX_PRESETS: usize = 100;
const MAX_BYTES: usize = 256 * 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    name: String,
    /// Layout, aus dem das Preset stammt (nur zur Anzeige).
    layout_id: String,
    /// Zeitpunkt (Sekunden seit 1970).
    saved_at: u64,
    layout: serde_json::Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    id: String,
    name: String,
    layout_id: String,
    layout_name: String,
    saved_at: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBody {
    name: String,
    layout_id: String,
    layout: serde_json::Value,
}

fn read(dir: &FsPath, id: &str) -> Option<Stored> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{id}.json"))).ok()?).ok()
}

fn ids(dir: &FsPath) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|e| {
            let p = e.path();
            (p.extension()? == "json").then(|| p.file_stem()?.to_str().map(str::to_string))?
        })
        .filter(|id| valid_id(id))
        .collect();
    out.sort();
    out
}

/// ID aus dem Namen: Kleinbuchstaben, Ziffern und `-`; bei Doppelung wird gezählt.
fn make_id(name: &str, taken: &[String]) -> String {
    let mut base: String = name
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'ä' => "ae".to_string(),
            'ö' => "oe".to_string(),
            'ü' => "ue".to_string(),
            'ß' => "ss".to_string(),
            c if c.is_ascii_alphanumeric() => c.to_string(),
            _ => "-".to_string(),
        })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    base.truncate(40);
    if base.is_empty() {
        base = "preset".into();
    }
    let mut id = base.clone();
    let mut n = 2;
    while taken.contains(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

pub async fn list(State(state): State<Arc<AppState>>) -> Json<Vec<Summary>> {
    let mut out: Vec<Summary> = ids(&state.presets_dir)
        .into_iter()
        .filter_map(|id| {
            let s = read(&state.presets_dir, &id)?;
            let layout_name = s.layout.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
            Some(Summary { id, name: s.name, layout_id: s.layout_id, layout_name, saved_at: s.saved_at })
        })
        .collect();
    out.sort_by_key(|p| std::cmp::Reverse(p.saved_at));
    Json(out)
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    match valid_id(&id).then(|| read(&state.presets_dir, &id)).flatten() {
        Some(s) => Json(s.layout).into_response(),
        None => (StatusCode::NOT_FOUND, "Preset nicht gefunden").into_response(),
    }
}

/// Legt ein neues Preset an und liefert dessen Eintrag.
pub async fn create(State(state): State<Arc<AppState>>, Json(body): Json<SaveBody>) -> Response {
    let layout_id = body.layout_id.clone();
    let name = body.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 60 {
        return (StatusCode::BAD_REQUEST, "Name: 1 bis 60 Zeichen").into_response();
    }
    if !valid_id(&layout_id) {
        return (StatusCode::BAD_REQUEST, "Ungültige Layout-ID").into_response();
    }
    let json = body.layout.to_string();
    if json.len() > MAX_BYTES {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Layout zu groß").into_response();
    }
    let layout = match Layout::from_json(&layout_id, &json) {
        Ok(l) => l,
        Err(e) => return (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    };
    if let Err(e) = std::fs::create_dir_all(&state.presets_dir) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    let taken = ids(&state.presets_dir);
    if taken.len() >= MAX_PRESETS {
        return (StatusCode::CONFLICT, "Höchstens 100 Presets").into_response();
    }
    let id = make_id(&name, &taken);
    let saved_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut value = match serde_json::to_value(&layout) {
        Ok(v) => v,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    // Das Layout im Preset trägt keine ID: beim Wiederherstellen gilt die ID des Ziels.
    if let Some(o) = value.as_object_mut() {
        o.remove("id");
    }
    let stored = Stored { name: name.clone(), layout_id: layout.id.clone(), saved_at, layout: value };
    let text = match serde_json::to_string_pretty(&stored) {
        Ok(t) => t,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    let tmp = state.presets_dir.join(format!(".{id}.json.tmp"));
    if let Err(e) = std::fs::write(&tmp, text + "\n").and_then(|_| std::fs::rename(&tmp, state.presets_dir.join(format!("{id}.json")))) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    tracing::info!(%id, "Preset gespeichert");
    Json(Summary { id, name, layout_id: layout.id.clone(), layout_name: layout.name.clone(), saved_at }).into_response()
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if !valid_id(&id) || std::fs::remove_file(state.presets_dir.join(format!("{id}.json"))).is_err() {
        return (StatusCode::NOT_FOUND, "Preset nicht gefunden").into_response();
    }
    StatusCode::NO_CONTENT.into_response()
}
