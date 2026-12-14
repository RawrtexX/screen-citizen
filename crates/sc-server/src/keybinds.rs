//! Import der Tastenbelegung aus der `actionmaps.xml` von Star Citizen.
//!
//! Die Datei liegt unter `<Spielordner>\user\client\0\Profiles\default\actionmaps.xml`.
//! Wir lesen sie nur. Knöpfe mit einer Aktion (`action`) bekommen die Taste, die der Spieler
//! im Spiel dafür eingestellt hat (oder die Standardtaste).

use crate::{gamelog, layouts, AppState, GameLog};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use sc_core::bindings::{self, ResolvedAction};
use sc_core::layout::BindingReport;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const PROFILE: &[&str] = &["user", "client", "0", "Profiles", "default", "actionmaps.xml"];

fn in_channel(dir: &Path) -> PathBuf {
    PROFILE.iter().fold(dir.to_path_buf(), |p, s| p.join(s))
}

/// Wo nach der `actionmaps.xml` gesucht wird.
pub fn candidates(explicit: Option<&Path>, game_log: &GameLog) -> Vec<PathBuf> {
    if let Some(p) = explicit {
        return vec![p.to_path_buf()];
    }
    let mut out = Vec::new();
    if let GameLog::Path(log) = game_log {
        if let Some(dir) = log.parent() {
            out.push(in_channel(dir));
        }
    }
    out.extend(gamelog::channel_dirs().iter().map(|d| in_channel(d)));
    out
}

/// Belegung aller Aktionen: Standard plus Änderungen aus der Datei (falls vorhanden).
pub fn resolve_from(xml: Option<&str>) -> Result<BTreeMap<String, ResolvedAction>, String> {
    let rebinds = match xml {
        Some(x) => bindings::parse_actionmaps(x).map_err(|e| e.to_string())?,
        None => HashMap::new(),
    };
    Ok(bindings::resolve(&rebinds))
}

fn read_local(state: &AppState) -> Option<(PathBuf, String)> {
    let path = gamelog::newest(&state.actionmaps)?;
    let meta = std::fs::metadata(&path).ok()?;
    if meta.len() > 4 * 1024 * 1024 {
        return None;
    }
    std::fs::read_to_string(&path).ok().map(|s| (path, s))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeybindList {
    /// Gefundene actionmaps.xml (nur der Dateiname-Pfad für die Anzeige) oder null.
    source: Option<String>,
    defaults_version: &'static str,
    actions: Vec<ResolvedAction>,
}

pub(crate) async fn list(State(state): State<Arc<AppState>>) -> Response {
    let local = read_local(&state);
    match resolve_from(local.as_ref().map(|(_, x)| x.as_str())) {
        Ok(all) => Json(KeybindList {
            source: local.map(|(p, _)| p.display().to_string()),
            defaults_version: bindings::defaults_version(),
            actions: all.into_values().collect(),
        })
        .into_response(),
        Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, e).into_response(),
    }
}

#[derive(Deserialize, Default)]
pub struct ImportRequest {
    /// Inhalt einer hochgeladenen actionmaps.xml. Ohne: Datei auf diesem PC suchen.
    xml: Option<String>,
    /// Nur dieses Layout ändern. Ohne: alle.
    layout: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LayoutResult {
    id: String,
    name: String,
    lang: Option<String>,
    report: BindingReport,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ImportResult {
    /// "upload", Pfad der gefundenen Datei, oder null (nur Standardbelegung).
    source: Option<String>,
    layouts: Vec<LayoutResult>,
    changed: usize,
}

pub(crate) async fn import(State(state): State<Arc<AppState>>, body: String) -> Response {
    if body.len() > 4 * 1024 * 1024 {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Datei zu groß").into_response();
    }
    let req: ImportRequest = if body.trim().is_empty() {
        ImportRequest::default()
    } else {
        match serde_json::from_str(&body) {
            Ok(r) => r,
            Err(e) => return (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
        }
    };
    let (source, xml) = match req.xml {
        Some(x) => (Some("upload".to_string()), Some(x)),
        None => match read_local(&state) {
            Some((p, x)) => (Some(p.display().to_string()), Some(x)),
            None => (None, None),
        },
    };
    let actions = match resolve_from(xml.as_deref()) {
        Ok(a) => a,
        Err(e) => return (StatusCode::UNPROCESSABLE_ENTITY, e).into_response(),
    };

    let mut results = Vec::new();
    let mut changed = 0;
    let mut store = state.layouts.write().unwrap();
    for (id, layout) in store.iter_mut() {
        if req.layout.as_ref().is_some_and(|l| l != id) {
            continue;
        }
        let mut next = layout.clone();
        let report = next.apply_bindings(&actions);
        if !report.changed.is_empty() {
            if let Err(e) = next.validate() {
                // z. B. dieselbe Taste doppelt ist erlaubt; ein ungültiges Ergebnis wird nicht gespeichert.
                tracing::warn!(%id, error = %e, "Import ergibt ungültiges Layout, übersprungen");
                continue;
            }
            if let Err(e) = layouts::save(&state.layouts_dir, &next) {
                return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
            }
            changed += report.changed.len();
            *layout = next;
        }
        results.push(LayoutResult { id: id.clone(), name: layout.name.clone(), lang: layout.lang.clone(), report });
    }
    tracing::info!(?source, changed, "Tastenbelegung importiert");
    Json(ImportResult { source, layouts: results, changed }).into_response()
}
