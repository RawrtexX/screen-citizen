//! Startet den Screen-Citizen-Server ohne Fenster. Das Panel öffnet man dann im Browser,
//! auf dem Tablet oder Handy per QR-Code.

use anyhow::Context;
use std::path::PathBuf;

const HELP: &str = "screen-citizen-server [OPTIONEN]

  --port N           HTTPS-Port für Geräte im WLAN (Standard 7878)
  --local-port N     HTTP-Port nur für diesen PC (Standard 7877)
  --data ORDNER      Ordner für Schlüssel, Zertifikat und Layouts
  --layouts ORDNER   Ordner mit Layout-Dateien (Standard: <data>/layouts)
  --localhost-only   Nur vom eigenen PC erreichbar, kein Tablet/Handy
  --game-log DATEI    Pfad zur Game.log, falls sie nicht automatisch gefunden wird
  --actionmaps DATEI  Pfad zur actionmaps.xml für den Tasten-Import
  --no-game-log      Keine Schiffserkennung
  --sdk-port N       Port der Telemetrie im Spiel (Standard 2942)
  --new-token        Neuen Zugangsschlüssel erzeugen (alle Geräte müssen neu scannen)
  --log-only         Keine echten Tastendrücke, nur protokollieren (zum Testen)";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let mut config = sc_server::Config::new();
    let mut log_only = false;
    let mut new_token = false;
    let mut layouts_set = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => config.port = args.next().context("--port braucht eine Zahl")?.parse()?,
            "--local-port" => config.local_port = args.next().context("--local-port braucht eine Zahl")?.parse()?,
            "--data" => config.data_dir = PathBuf::from(args.next().context("--data braucht einen Ordner")?),
            "--layouts" => {
                config.layouts_dir = PathBuf::from(args.next().context("--layouts braucht einen Ordner")?);
                layouts_set = true;
            }
            "--localhost-only" => config.lan = false,
            "--game-log" => {
                let p = args.next().context("--game-log braucht eine Datei")?;
                config.game_log = sc_server::GameLog::Path(PathBuf::from(p));
            }
            "--actionmaps" => {
                let p = args.next().context("--actionmaps braucht eine Datei")?;
                config.actionmaps = Some(PathBuf::from(p));
            }
            "--no-game-log" => config.game_log = sc_server::GameLog::Off,
            "--sdk-port" => config.sdk_port = args.next().context("--sdk-port braucht eine Zahl")?.parse()?,
            "--new-token" => new_token = true,
            "--log-only" => log_only = true,
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            other => anyhow::bail!("Unbekannte Option {other}\n\n{HELP}"),
        }
    }

    let backend: std::sync::Arc<dyn sc_core::InputBackend> = if log_only {
        std::sync::Arc::new(sc_core::input::LogBackend)
    } else {
        sc_core::default_backend()
    };
    if !layouts_set {
        config.layouts_dir = config.data_dir.join("layouts");
    }
    let layouts_dir = config.layouts_dir.clone();
    let running = sc_server::start(config, backend).await?;
    if new_token {
        running.rotate_token()?;
    }

    println!("\nScreen Citizen läuft.");
    println!("  Layouts:    {}", layouts_dir.display());
    println!("  Dieser PC:  {}", running.local_url());
    if let Some(lan) = running.lan_url() {
        println!("  Tablet/Handy (gleiches WLAN, verschlüsselt): {lan}");
        if let Some(fp) = &running.fingerprint {
            println!("  Zertifikat (SHA-256): {fp}");
        }
        println!("  Der Browser warnt beim ersten Verbinden, weil das Zertifikat selbst erstellt ist.\n");
        if let Ok(code) = qrcode::QrCode::new(lan.as_bytes()) {
            let qr = code
                .render::<qrcode::render::unicode::Dense1x2>()
                .dark_color(qrcode::render::unicode::Dense1x2::Light)
                .light_color(qrcode::render::unicode::Dense1x2::Dark)
                .build();
            println!("{qr}");
        }
    }
    println!("Beenden mit Strg+C.");

    let servers = futures_util::future::select_all(running.tasks);
    tokio::select! {
        (res, _, _) = servers => { res??; }
        _ = tokio::signal::ctrl_c() => {}
    }
    Ok(())
}
