//! Nachgebildetes Spiel zum Entwickeln ohne Star Citizen. Wechselt alle 10 Sekunden zwischen
//! zwei Schiffen und „zu Fuß“. Passphrase: `test` (oder erstes Argument).

use sc_telemetry::mock::MockGame;
use std::time::Duration;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let passphrase = std::env::args().nth(1).unwrap_or_else(|| "test".into());
    let game = MockGame::start(sc_telemetry::DEFAULT_PORT, &passphrase).await?;
    println!("Testspiel läuft auf {}, Passphrase: {passphrase}", game.addr);
    let ships = [Some(("Aegis Gladius", "AEGS_Gladius")), Some(("Drake Cutlass Black", "DRAK_Cutlass_Black")), None];
    for ship in ships.into_iter().cycle() {
        println!("Schiff: {}", ship.map_or("zu Fuß", |s| s.0));
        game.set_ship(ship);
        tokio::time::sleep(Duration::from_secs(10)).await;
    }
    Ok(())
}
