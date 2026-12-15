use super::*;

/// Ausschnitt aus einer echten Game.log (Spielversion 4.x), Namen und IDs ersetzt.
const SAMPLE: &str = include_str!("../../testdata/game-sample.log");

const SEAT: &str = "<2026-12-14T20:01:02.345Z> [Notice] <Vehicle Control Flow> CVehicleMovementBase::SetDriver: Local client node [123] granted control token for 'AEGS_Gladius_8204761234567' [8204761234567] [Team_VehicleFeatures][Vehicle]";
const UNSEAT: &str = "<2026-12-14T20:09:00.000Z> [Notice] <Vehicle Control Flow> CVehicleMovementBase::ClearDriver: Local client node [123] releasing control token for 'AEGS_Gladius_8204761234567' [8204761234567] [Team_VehicleFeatures][Vehicle]";

#[test]
fn parses_control_tokens() {
    assert_eq!(parse_line(SEAT), Some(LogEvent::Seat("AEGS_Gladius".into())));
    assert_eq!(parse_line(UNSEAT), Some(LogEvent::Unseat("AEGS_Gladius".into())));
    assert_eq!(parse_line("<…> [Notice] irgendwas anderes"), None);
    assert_eq!(parse_line("[Notice] <Vehicle Control Flow> granted control token for '"), None);
}

#[test]
fn strips_instance_number() {
    assert_eq!(ship_class("RSI_Constellation_Andromeda_123"), "RSI_Constellation_Andromeda");
    assert_eq!(ship_class("ANVL_F7A_Hornet_Mk_II_42"), "ANVL_F7A_Hornet_Mk_II");
    assert_eq!(ship_class("MISC_Prospector"), "MISC_Prospector");
}

#[test]
fn parses_real_lines() {
    let lines: Vec<&str> = SAMPLE.lines().collect();
    let find = |needle: &str| parse_line(lines.iter().find(|l| l.contains(needle)).unwrap());
    assert_eq!(find("joined channel"), Some(LogEvent::Board("RSI Constellation Mk V Centaurus".into())));
    assert_eq!(find("left the channel"), Some(LogEvent::Leave("RSI Constellation Mk V Centaurus".into())));
    assert_eq!(find("Failed to get starmap"), Some(LogEvent::Seat("RSI_Constellation_Mk5_Centaurus".into())));
    assert_eq!(find("Player Selected Quantum"), Some(LogEvent::QuantumTarget("rs_ext_cru-leo1".into())));
    assert_eq!(find("Entered Crusader"), Some(LogEvent::Jurisdiction("Crusader Industries".into())));
    assert_eq!(find("Contract Accepted"), Some(LogEvent::ContractAccepted("Cargo Hauling Opportunity with Ling Hauling".into())));
    assert_eq!(find("AccountLogin"), Some(LogEvent::Player { name: "TestPilot".into(), id: "100000000001".into() }));
    assert_eq!(find("<Join PU>"), Some(LogEvent::Server("pub_euw1b_13165946_520".into())));
    assert_eq!(find("[ActorState] Dead"), Some(LogEvent::Dead("TestPilot".into())));
}

#[test]
fn replays_a_real_session() {
    let mut s = GameState::default();
    assert!(s.feed(SAMPLE));
    assert_eq!(s.player.as_deref(), Some("TestPilot"));
    assert_eq!(s.session.started.as_deref(), Some("2026-12-12T21:18:23.939Z"));
    assert_eq!(s.session.deaths, 1);
    assert_eq!(s.session.ships_lost, 1, "eigene Constellation abgestürzt");
    assert_eq!(s.session.ships_destroyed, 0, "fremdes Schiff, nicht von uns zerstört");
    assert_eq!(s.session.jumps, 2);
    assert_eq!(s.server.as_deref(), Some("pub_euw1b_13165946_460"));
    // Nach dem Serverwechsel am Ende kein Schiff mehr.
    assert!(s.ship.is_none());
    assert_eq!(s.jurisdiction.as_deref(), Some("Hurston Dynamics"));
    assert_eq!(s.monitored, Some(true));
    assert!(s.events.len() <= MAX_EVENTS);
    assert_eq!(s.events.front().unwrap().kind, "jurisdiction", "neueste zuerst");
}

#[test]
fn ship_and_seat_follow_the_log() {
    let mut s = GameState::default();
    let sample: Vec<&str> = SAMPLE.lines().collect();
    // Bis kurz nach dem ersten Einsteigen.
    let upto = sample.iter().position(|l| l.contains("Player Selected Quantum")).unwrap();
    s.feed(&sample[..=upto].join("\n"));
    let ship = s.ship.clone().unwrap();
    assert_eq!(ship.name.as_deref(), Some("RSI Constellation Mk V Centaurus"));
    assert_eq!(ship.class.as_deref(), Some("RSI_Constellation_Mk5_Centaurus"));
    assert!(ship.pilot);
    // Aufstehen: noch an Bord, aber nicht mehr Pilot.
    s.feed(UNSEAT.replace("AEGS_Gladius_8204761234567", "RSI_Constellation_Mk5_Centaurus_1").as_str());
    let ship = s.ship.clone().unwrap();
    assert!(!ship.pilot);
    assert_eq!(ship.class.as_deref(), Some("RSI_Constellation_Mk5_Centaurus"));
    // Verlassen.
    let leave = sample.iter().find(|l| l.contains("left the channel")).unwrap();
    s.feed(leave);
    assert!(s.ship.is_none());
    // Älteres Format: Platz nehmen ohne Funkkanal.
    s.feed(SEAT);
    assert_eq!(s.ship.as_ref().unwrap().class.as_deref(), Some("AEGS_Gladius"));
}

#[test]
fn kills_and_deaths_from_actor_death_lines() {
    let mut s = GameState::default();
    s.feed(SAMPLE.lines().next().unwrap()); // Anmeldung als TestPilot
    let kill = "<2026-12-14T20:00:00.000Z> [Notice] <Actor Death> CActor::Kill: 'NPC_Pirate_1' [5] in zone 'x' killed by 'TestPilot' [100000000001] using 'gun' [Class x] with damage type 'Bullet'";
    let died = "<2026-12-14T20:01:00.000Z> [Notice] <Actor Death> CActor::Kill: 'TestPilot' [100000000001] in zone 'x' killed by 'Bandit' [7] using 'gun' [Class x] with damage type 'Bullet'";
    s.feed(kill);
    s.feed(died);
    assert_eq!(s.session.kills, 1);
    assert_eq!(s.session.deaths, 1);
    assert_eq!(s.events[0].detail, "Bandit");
}

#[test]
fn finds_game_folders() {
    let root = std::env::temp_dir().join(format!("sc-scan-{}", std::process::id()));
    let live = root.join("RSI").join("SC").join("StarCitizen").join("LIVE");
    let ptu = root.join("RSI").join("SC").join("StarCitizen").join("PTU");
    std::fs::create_dir_all(&live).unwrap();
    std::fs::create_dir_all(&ptu).unwrap();
    std::fs::write(live.join("Game.log"), "x").unwrap();
    std::fs::create_dir_all(root.join("Windows").join("StarCitizen").join("LIVE").join("Bin64")).unwrap();
    // Suche über Laufwerke: findet LIVE (mit Game.log), nicht PTU (leer), nicht unter Windows.
    assert_eq!(scan(std::slice::from_ref(&root), 3), vec![live.clone()]);
    assert!(scan(std::slice::from_ref(&root), 2).is_empty(), "zu flach");
    // Eingaben des Nutzers: Datei, Kanal, StarCitizen-Ordner oder ein Ordner darüber.
    for input in [live.join("Game.log"), live.clone(), live.parent().unwrap().to_path_buf(), root.join("RSI")] {
        assert_eq!(resolve_user_path(&input), vec![live.clone()], "{}", input.display());
    }
    assert!(resolve_user_path(&root.join("gibtsnicht")).is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn follows_growing_file() {
    let dir = std::env::temp_dir().join(format!("sc-gamelog-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Game.log");
    std::fs::write(&file, "start\n").unwrap();
    let (tx, mut rx) = watch::channel(GameState::default());
    let f = file.clone();
    let task = tokio::spawn(watch_log(Arc::new(move || vec![f.clone()]), tx, Duration::from_millis(20)));

    let append = |s: &str| {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&file).unwrap();
        writeln!(f, "{s}").unwrap();
    };
    let class = |s: &GameState| s.ship.as_ref().and_then(|s| s.class.clone());
    append(SEAT);
    tokio::time::timeout(Duration::from_secs(5), rx.wait_for(|v| class(v).as_deref() == Some("AEGS_Gladius")))
        .await
        .unwrap()
        .unwrap();
    assert!(rx.borrow().log_path.as_deref().unwrap().ends_with("Game.log"));
    append(UNSEAT);
    tokio::time::timeout(Duration::from_secs(5), rx.wait_for(|v| v.ship.as_ref().is_some_and(|s| !s.pilot)))
        .await
        .unwrap()
        .unwrap();
    task.abort();
    std::fs::remove_dir_all(dir).unwrap();
}

/// Eigene Game.log prüfen: `SC_GAME_LOG=Pfad cargo test -p sc-server real_log -- --ignored --nocapture`
#[test]
#[ignore]
fn real_log() {
    let path = std::env::var("SC_GAME_LOG").expect("SC_GAME_LOG setzen");
    let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
    let mut s = GameState::default();
    s.feed(&text);
    println!("{}", serde_json::to_string_pretty(&s).unwrap());
}

#[test]
fn ignores_route_guard_of_other_ships() {
    let line = "<2026-12-07T20:30:33.120Z> [Notice] <Local Route Guard - Server Rerouted> [ItemNavigation][CL][30312] | NOT AUTH | ANVL_Lightning_F8C_Exec_975395097497[975395097497]|CSCItemNavigation::PostInitialize::<lambda_1>::operator ()|FinalStop=2 [Team_CGP4][QuantumTravel]";
    assert_eq!(parse_line(line), None);
}

#[test]
fn snub_ship_inside_carrier() {
    let n = |t: &str| format!("<2026-12-04T18:54:29.000Z> [Notice] <SHUDEvent_OnNotification> Added notification \"{t}");
    let mut s = GameState::default();
    s.feed(&n("You have joined channel 'RSI Constellation Mk V Centaurus : TestPilot'."));
    s.feed(&n("You have joined channel 'RSI Skylark : TestPilot'."));
    assert_eq!(s.ship.as_ref().unwrap().name.as_deref(), Some("RSI Skylark"));
    s.feed(&n("You have left the channel 'RSI Skylark : TestPilot'."));
    assert_eq!(s.ship.as_ref().unwrap().name.as_deref(), Some("RSI Constellation Mk V Centaurus"), "zurück in der Constellation");
    s.feed(&n("You have left the channel 'RSI Constellation Mk V Centaurus : TestPilot'."));
    assert!(s.ship.is_none());
}

/// Tempo messen: `SC_GAME_LOG=Pfad cargo test --release -p sc-server bench_feed -- --ignored --nocapture`
#[test]
#[ignore]
fn bench_feed() {
    let path = std::env::var("SC_GAME_LOG").expect("SC_GAME_LOG setzen");
    let text = String::from_utf8_lossy(&std::fs::read(path).unwrap()).into_owned();
    // Wie im Betrieb: in Häppchen von 64 KiB an Zeilengrenzen.
    let mut chunks = Vec::new();
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let mut end = rest.len().min(64 * 1024);
        while !rest.is_char_boundary(end) {
            end += 1;
        }
        let cut = rest[..end].rfind('\n').map(|i| i + 1).unwrap_or(end);
        chunks.push(&rest[..cut]);
        rest = &rest[cut..];
    }
    let t = std::time::Instant::now();
    let mut s = GameState::default();
    for c in &chunks {
        s.feed(c);
    }
    let el = t.elapsed();
    let mb = text.len() as f64 / 1_048_576.0;
    println!("BENCH {mb:.1} MiB in {:.1} ms = {:.0} MiB/s, {} Ereignisse", el.as_secs_f64() * 1000.0, mb / el.as_secs_f64(), s.events.len());
}
