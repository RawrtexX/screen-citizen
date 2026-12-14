//! Startet den Screen-Citizen-Server ohne Fenster. Das Panel öffnet man dann im Browser,
//! auf dem Tablet oder Handy per QR-Code.

use anyhow::Context;
use std::path::PathBuf;

const HELP: &str = "screen-citizen-server [--port N] [--layouts ORDNER] [--localhost-only] [--log-only]

  --port N           Port (Standard 7878)
  --layouts ORDNER   Ordner mit Layout-Dateien (Standard: Nutzer-Konfigurationsordner)
  --localhost-only   Nur vom eigenen PC erreichbar, kein Tablet/Handy
  --log-only         Keine echten Tastendrücke, nur protokollieren (zum Testen)";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let mut config = sc_server::Config::new(7878);
    let mut log_only = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => config.port = args.next().context("--port braucht eine Zahl")?.parse()?,
            "--layouts" => config.layouts_dir = PathBuf::from(args.next().context("--layouts braucht einen Ordner")?),
            "--localhost-only" => config.localhost_only = true,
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
    let layouts_dir = config.layouts_dir.clone();
    let running = sc_server::start(config, backend).await?;

    println!("\nScreen Citizen läuft.");
    println!("  Layouts:    {}", layouts_dir.display());
    println!("  Dieser PC:  {}", running.local_url);
    if let Some(lan) = &running.lan_url {
        println!("  Tablet/Handy (gleiches WLAN): {lan}\n");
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

    tokio::select! {
        res = running.task => { res??; }
        _ = tokio::signal::ctrl_c() => {}
    }
    Ok(())
}
