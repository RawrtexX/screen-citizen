//! Desktop-App: startet den lokalen Server und zeigt in einem normalen Fenster die Editoren
//! (Layout, Handy-Oberfläche) und die Zusatzfunktionen (Handelsrouten, Mining, Schiffsdaten …).
//! Gespielt wird am Handy oder Tablet: Dort öffnet man die Adresse aus „Gerät verbinden“.
//!
//! Position, Größe, Monitor und Vollbild des Fensters werden beim Beenden gespeichert und beim
//! nächsten Start wiederhergestellt. Fehlt der Monitor inzwischen, öffnet es auf dem Hauptmonitor.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_window_state::StateFlags;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    tauri::Builder::default()
        // Sichtbarkeit nicht merken: das Panel soll beim Start immer erscheinen.
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::all() & !StateFlags::VISIBLE)
                .build(),
        )
        .setup(|app| {
            let config = sc_server::Config::new();
            let ports = (config.port, config.local_port);
            let running = tauri::async_runtime::block_on(sc_server::start(config, sc_core::default_backend()))
                .map_err(|e| format!("Server konnte nicht starten (Port {} oder {} belegt?): {e}", ports.0, ports.1))?;
            if let Some(fp) = &running.fingerprint {
                tracing::info!("TLS-Zertifikat (SHA-256): {fp}");
            }

            // Das Fenster nutzt den lokalen Zugang (127.0.0.1), der den PC nie verlässt.
            // `app=1` schaltet die Oberfläche auf Desktop-Betrieb (nur Editoren und Zusatzfunktionen).
            let url: tauri::Url = format!("{}&app=1", running.local_url()).parse()?;
            WebviewWindowBuilder::new(app, "panel", WebviewUrl::External(url))
                .title("Screen Citizen")
                .inner_size(1180.0, 760.0)
                .min_inner_size(760.0, 520.0)
                .build()?;
            app.manage(running);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Screen Citizen konnte nicht gestartet werden");
}
