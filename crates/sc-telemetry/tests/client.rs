use sc_telemetry::mock::MockGame;
use sc_telemetry::{Client, Mode, Passphrase, State, Status};
use std::time::Duration;

fn pass(s: &str) -> Option<Passphrase> {
    Some(Passphrase::parse(s).unwrap())
}

async fn wait(client: &Client, what: &str, ok: impl FnMut(&State) -> bool) -> State {
    let mut rx = client.state();
    let result = tokio::time::timeout(Duration::from_secs(12), rx.wait_for(ok)).await;
    match result {
        Ok(state) => state.unwrap().clone(),
        Err(_) => panic!("{what}: Stand ist {:?}", client.state().borrow().clone()),
    }
}

#[tokio::test]
async fn follows_the_ship() {
    let game = MockGame::start(0, "geheim").await.unwrap();
    let client = Client::spawn(game.addr.port(), pass("geheim"));
    let s = wait(&client, "verbinden", |s| s.status == Status::Connected).await;
    assert!(s.in_game && s.ship.is_none());
    assert_eq!(s.actions.len(), 3);
    game.set_ship(Some(("Aegis Gladius", "AEGS_Gladius")));
    let s = wait(&client, "einsteigen", |s| s.ship.is_some()).await;
    assert_eq!(s.ship.unwrap().class, "AEGS_Gladius");
    game.set_ship(None);
    wait(&client, "aussteigen", |s| s.ship.is_none()).await;
}

#[tokio::test]
async fn follows_switches_and_mode() {
    let game = MockGame::start(0, "geheim").await.unwrap();
    game.set_ship(Some(("Aegis Gladius", "AEGS_Gladius")));
    let client = Client::spawn(game.addr.port(), pass("geheim"));
    wait(&client, "Licht aus", |s| s.switches.get("v_lights") == Some(&false)).await;
    game.edit_ship(|s| s.lights_enabled = true);
    wait(&client, "Licht an", |s| s.switches.get("v_lights") == Some(&true)).await;
    game.set_operator_mode(Some(7));
    wait(&client, "Mining", |s| s.mode == Some(Mode::Mining)).await;
    game.set_ship(None);
    game.set_operator_mode(None);
    wait(&client, "ausgestiegen", |s| s.switches.is_empty() && s.mode.is_none()).await;
}

#[tokio::test]
async fn stays_silent_without_passphrase() {
    let game = MockGame::start(0, "geheim").await.unwrap();
    let client = Client::spawn(game.addr.port(), None);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(client.state().borrow().status, Status::Off);
    assert_eq!(game.calls(), 0);
}

#[tokio::test]
async fn wrong_passphrase_is_tried_only_once() {
    let game = MockGame::start(0, "geheim").await.unwrap();
    let client = Client::spawn(game.addr.port(), pass("falsch"));
    wait(&client, "abgewiesen", |s| s.status == Status::Rejected).await;
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert_eq!(game.calls(), 1);
    client.set_passphrase(pass("geheim"));
    wait(&client, "neu verbunden", |s| s.status == Status::Connected).await;
}

#[tokio::test]
async fn regenerated_passphrase_and_disconnect() {
    let game = MockGame::start(0, "alt").await.unwrap();
    game.set_ship(Some(("Aegis Gladius", "AEGS_Gladius")));
    let client = Client::spawn(game.addr.port(), pass("alt"));
    wait(&client, "verbinden", |s| s.ship.is_some()).await;
    game.set_passphrase("neu");
    let s = wait(&client, "erneuert", |s| s.status == Status::Rejected).await;
    assert!(s.ship.is_none(), "alte Angaben dürfen nicht stehen bleiben");
    client.set_passphrase(pass("neu"));
    wait(&client, "verbinden", |s| s.status == Status::Connected).await;
    client.set_passphrase(None);
    wait(&client, "getrennt", |s| s.status == Status::Off).await;
}

#[tokio::test]
async fn reconnects_when_the_game_restarts() {
    let game = MockGame::start(0, "geheim").await.unwrap();
    let port = game.addr.port();
    drop(game);
    let client = Client::spawn(port, pass("geheim"));
    wait(&client, "Spiel aus", |s| s.status == Status::Offline).await;
    let _game = MockGame::start(port, "geheim").await.unwrap();
    wait(&client, "Spiel an", |s| s.status == Status::Connected).await;
}

#[tokio::test]
async fn frozen_game_is_reported_as_stale() {
    let game = MockGame::start(0, "geheim").await.unwrap();
    let client = Client::spawn(game.addr.port(), pass("geheim"));
    wait(&client, "verbinden", |s| s.status == Status::Connected).await;
    game.freeze(true);
    wait(&client, "hängt", |s| s.status == Status::Stale).await;
    game.freeze(false);
    wait(&client, "läuft wieder", |s| s.status == Status::Connected).await;
}
