//! Nachgebildetes Spiel zum Entwickeln ohne Star Citizen. Spielt alle 10 Sekunden die nächste Szene
//! ab. Passphrase: `test` (oder erstes Argument), Dauer je Szene in Sekunden: zweites Argument.

use sc_telemetry::messages::{Assist, Flight, FlightSettings, FlightState, Power};
use sc_telemetry::mock::MockGame;
use std::time::Duration;

const FLIGHT: Option<i32> = Some(2);
const SCAN: Option<i32> = Some(6);
const MINING: Option<i32> = Some(7);

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let passphrase = args.next().unwrap_or_else(|| "test".into());
    let seconds = args.next().and_then(|s| s.parse().ok()).unwrap_or(10);
    let game = MockGame::start(sc_telemetry::DEFAULT_PORT, &passphrase).await?;
    println!("Testspiel läuft auf {}, Passphrase: {passphrase}", game.addr);
    let scenes = [
        ("Gladius, gelandet", Some(("Aegis Gladius", "AEGS_Gladius")), true, FLIGHT),
        ("Gladius, im Flug", Some(("Aegis Gladius", "AEGS_Gladius")), false, FLIGHT),
        ("Cutlass, Mining", Some(("Drake Cutlass Black", "DRAK_Cutlass_Black")), false, MINING),
        ("Cutlass, Scannen", Some(("Drake Cutlass Black", "DRAK_Cutlass_Black")), false, SCAN),
        ("zu Fuß", None, false, None),
    ];
    for (name, ship, landed, mode) in scenes.into_iter().cycle() {
        println!("Szene: {name}");
        game.set_ship(ship);
        game.set_operator_mode(mode);
        game.edit_ship(|s| {
            let assist = |active| Some(Assist { enabled: true, active });
            s.lights_enabled = landed;
            s.power = Some(Power { powerplants: true, engines: !landed, weapons: !landed, shield_generators: true });
            s.flight = Some(Flight {
                state: Some(FlightState { gear: Some(if landed { 3 } else { 1 }), vtol: None }),
                settings: Some(FlightSettings { coupled: assist(landed), cruise: assist(!landed), ..Default::default() }),
            });
        });
        tokio::time::sleep(Duration::from_secs(seconds)).await;
    }
    Ok(())
}
