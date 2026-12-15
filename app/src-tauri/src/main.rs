//! Desktop-App: startet den lokalen Server und öffnet das Panel in einem Fenster,
//! das man auf den Touch-Monitor schiebt.
//!
//! Unter Windows bekommt das Fenster den Stil `WS_EX_NOACTIVATE`: Antippen soll dem Spiel
//! nicht den Fokus wegnehmen, sonst landen die Tastendrücke im Panel statt in Star Citizen.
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
            let url: tauri::Url = running.local_url().parse()?;
            let window = WebviewWindowBuilder::new(app, "panel", WebviewUrl::External(url))
                .title("Screen Citizen")
                .inner_size(1024.0, 640.0)
                .focused(false)
                .build()?;

            #[cfg(windows)]
            no_activate::apply(&window)?;
            #[cfg(not(windows))]
            let _ = window;
            app.manage(running);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Screen Citizen konnte nicht gestartet werden");
}

#[cfg(windows)]
mod no_activate {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE,
    };

    /// Fenster kann angetippt werden, ohne aktiv zu werden.
    pub fn apply(window: &tauri::WebviewWindow) -> Result<(), Box<dyn std::error::Error>> {
        let hwnd = window.hwnd()?.0 as HWND;
        // SAFETY: gültiges Fensterhandle aus Tauri; nur der erweiterte Stil wird ergänzt.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE as isize);
        }
        Ok(())
    }
}
