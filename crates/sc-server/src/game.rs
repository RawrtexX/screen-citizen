//! Wo liegt das Spiel? Automatische Suche beim Start, oder ein Ordner, den der Nutzer im
//! Panel einstellt (wird gespeichert). Daraus ergeben sich die `Game.log` für das Live-Panel
//! und die `actionmaps.xml` für den Tastenimport.

use crate::{gamelog, AppState, GameLog};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    /// Vom Nutzer eingestellter Ordner (oder Datei), wie eingegeben.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    game_folder: Option<String>,
}

pub struct GameDirs {
    settings_file: PathBuf,
    mode: GameLog,
    folder: RwLock<Option<PathBuf>>,
    found: RwLock<Vec<PathBuf>>,
}

impl GameDirs {
    pub fn load(data_dir: &Path, mode: GameLog) -> Self {
        let settings_file = data_dir.join("settings.json");
        let settings: Settings =
            std::fs::read_to_string(&settings_file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        GameDirs {
            settings_file,
            mode,
            folder: RwLock::new(settings.game_folder.map(PathBuf::from)),
            found: RwLock::new(Vec::new()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.mode != GameLog::Off
    }

    /// Kanalordner des Spiels (`…\StarCitizen\LIVE` usw.).
    pub fn channels(&self) -> Vec<PathBuf> {
        match &self.mode {
            GameLog::Off => Vec::new(),
            GameLog::Path(p) => p.parent().map(|d| vec![d.to_path_buf()]).unwrap_or_default(),
            GameLog::Auto => match &*self.folder.read().unwrap() {
                Some(f) => gamelog::resolve_user_path(f),
                None => self.found.read().unwrap().clone(),
            },
        }
    }

    /// Mögliche `Game.log`-Dateien; die neueste wird gelesen.
    pub fn log_candidates(&self) -> Vec<PathBuf> {
        match &self.mode {
            GameLog::Path(p) => vec![p.clone()],
            _ => gamelog::logs_in(&self.channels()),
        }
    }

    /// Automatische Suche (blockiert; in `spawn_blocking` aufrufen).
    pub fn rescan(&self) {
        if self.mode != GameLog::Auto {
            return;
        }
        let found = gamelog::discover();
        if !found.is_empty() {
            tracing::info!(?found, "Star-Citizen-Ordner gefunden");
        }
        *self.found.write().unwrap() = found;
    }

    /// Muss gesucht werden? Nur, wenn nichts eingestellt und nichts gefunden ist.
    pub fn needs_scan(&self) -> bool {
        self.mode == GameLog::Auto && self.folder.read().unwrap().is_none() && self.found.read().unwrap().is_empty()
    }

    fn save(&self, folder: Option<&Path>) -> std::io::Result<()> {
        let s = Settings { game_folder: folder.map(|p| p.display().to_string()) };
        let json = serde_json::to_string_pretty(&s).map_err(std::io::Error::other)?;
        crate::security::write_private(&self.settings_file, &json)?;
        *self.folder.write().unwrap() = folder.map(Path::to_path_buf);
        Ok(())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStatus {
    /// `auto`, `file` (fest per Kommandozeile) oder `off`.
    mode: &'static str,
    /// Vom Nutzer eingestellter Ordner.
    folder: Option<String>,
    /// Gefundene Kanalordner.
    channels: Vec<String>,
    /// Gelesene Game.log (die neueste).
    log_path: Option<String>,
    /// Gefundene actionmaps.xml.
    actionmaps: Option<String>,
}

fn status(state: &AppState) -> GameStatus {
    let g = &state.game;
    GameStatus {
        mode: match g.mode {
            GameLog::Auto => "auto",
            GameLog::Path(_) => "file",
            GameLog::Off => "off",
        },
        folder: g.folder.read().unwrap().as_ref().map(|p| p.display().to_string()),
        channels: g.channels().iter().map(|p| p.display().to_string()).collect(),
        log_path: gamelog::newest(&g.log_candidates()).map(|p| p.display().to_string()),
        actionmaps: crate::keybinds::find(state).map(|p| p.display().to_string()),
    }
}

pub(crate) async fn get(State(state): State<Arc<AppState>>) -> Json<GameStatus> {
    Json(status(&state))
}

#[derive(Deserialize)]
pub(crate) struct SetFolder {
    folder: Option<String>,
}

/// Ordner einstellen (`null` = wieder automatisch suchen).
pub(crate) async fn put(State(state): State<Arc<AppState>>, Json(req): Json<SetFolder>) -> Response {
    let folder = req.folder.map(|f| f.trim().trim_matches('"').to_string()).filter(|f| !f.is_empty());
    if let Some(f) = &folder {
        if f.len() > 1024 {
            return (StatusCode::BAD_REQUEST, "Pfad zu lang").into_response();
        }
        let path = PathBuf::from(f);
        let found = tokio::task::spawn_blocking(move || gamelog::resolve_user_path(&path)).await.unwrap_or_default();
        if found.is_empty() {
            return (StatusCode::UNPROCESSABLE_ENTITY, "Dort wurde kein Star Citizen gefunden.").into_response();
        }
    }
    if let Err(e) = state.game.save(folder.as_deref().map(Path::new)) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    if folder.is_none() {
        let s = state.clone();
        let _ = tokio::task::spawn_blocking(move || s.game.rescan()).await;
    }
    tracing::info!(?folder, "Spielordner eingestellt");
    Json(status(&state)).into_response()
}

/// Jetzt neu suchen.
pub(crate) async fn scan(State(state): State<Arc<AppState>>) -> Json<GameStatus> {
    let s = state.clone();
    let _ = tokio::task::spawn_blocking(move || s.game.rescan()).await;
    Json(status(&state))
}
