//! Nachgebildetes Spiel zum Entwickeln ohne Star Citizen. Spielt alle 10 Sekunden die nächste Szene
//! ab. Passphrase: `test` (oder erstes Argument), Dauer je Szene in Sekunden: zweites Argument.

use sc_telemetry::messages::*;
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
    game.set_contract(Some(TrackedContract {
        revision: 1,
        details: Some(ContractDetails {
            title: "Hauling: Port Tressler".into(),
            objective: Some(Objective { text: "Deliver 3/5 boxes".into() }),
            done: 1,
            total: 3,
            ends_at_ms: None,
        }),
    }));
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
        game.set_weapons(ship.map(|_| Weapons {
            countermeasures: vec![Countermeasure { kind: 1, amount: 24 }, Countermeasure { kind: 2, amount: 6 }],
            ..Default::default()
        }));
        let gauge = |current| Some(Gauge { current, max: 100.0 });
        game.set_player(
            Some(Vitals { health: gauge(100.0), oxygen: gauge(98.0), hunger: gauge(61.0), thirst: gauge(38.0) }),
            Some(Location {
                hierarchy: ["Stanton", "ArcCorp", "Area18"].map(|n| Place { name: n.into() }).to_vec(),
                jurisdiction: None,
                armistice: ship.is_none(),
            }),
        );
        game.edit_ship(|s| {
            let assist = |active| Some(Assist { enabled: true, active });
            s.lights_enabled = landed;
            s.power = Some(Power { powerplants: true, engines: !landed, weapons: !landed, coolers: true, life_support: true, sensors: true, shield_generators: true });
            s.flight = Some(Flight {
                state: Some(FlightState { gear: Some(if landed { 3 } else { 1 }), vtol: None }),
                settings: Some(FlightSettings { coupled: assist(landed), cruise: assist(!landed), ..Default::default() }),
                instruments: Some(Instruments {
                    speed: if landed { 0.0 } else { 212.0 },
                    hydrogen_fuel: 0.82,
                    quantum_fuel: Some(0.34),
                    boost: Some(Boost { reserves: 0.9 }),
                    altitude: Some(if landed { 143.0 } else { 8_240.0 }),
                }),
            });
            s.master_mode = Some(MasterMode { mode: if landed { 1 } else { 2 } });
            s.health = Some(if landed { 1.0 } else { 0.71 });
            s.shields = Some(Shields { level: 0.8, faces: if landed { vec![1.0] } else { vec![0.9, 0.35, 1.0, 0.1] } });
            let bad = |state| if landed { 1 } else { state };
            s.warnings = Some(Warnings { power: 1, weapons: if landed { 2 } else { 1 }, thrusters: 1, shields: bad(4), coolers: 1, quantum: 1, radar: 1, proximity: 1, hit: 1, missile: bad(5) });
            s.quantum = Some(QuantumTravel {
                state: if landed { 2 } else { 4 },
                destination: (!landed).then(|| Place { name: "Port Tressler".into() }),
                eta_seconds: (!landed).then_some(95.0),
                ..Default::default()
            });
        });
        tokio::time::sleep(Duration::from_secs(seconds)).await;
    }
    Ok(())
}
