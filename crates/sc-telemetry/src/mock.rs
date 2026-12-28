//! Ein nachgebildetes Spiel: derselbe Dienst wie in Star Citizen, mit einstellbarem Zustand.
//! Für Tests und zum Entwickeln ohne laufendes Spiel (`cargo run -p sc-telemetry --example mock_game
//! --features mock`).

use crate::messages::{Action, ActionList, Actor, ActorState, Empty, Location, Vitals, Weapons, TrackedContract, Trigger, TriggerResult, Frame, Game, Header, Vehicle, VehicleState, IN_GAME};
use crate::rpc::game_telemetry_service_server::{GameTelemetryService, GameTelemetryServiceServer};
use std::net::{Ipv4Addr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio_stream::wrappers::{ReceiverStream, TcpListenerStream};
use tokio_stream::Stream;
use tonic::{Request, Response, Status};

struct World {
    passphrase: String,
    ship: Option<VehicleState>,
    operator_mode: Option<i32>,
    contract: Option<TrackedContract>,
    vitals: Option<Vitals>,
    location: Option<Location>,
    weapons: Option<Weapons>,
    /// Antwort auf Aktionen: Status wie im Spiel, `None` = im Spiel ausgeschaltet.
    answer: Option<i32>,
    triggered: Vec<(String, Option<u32>)>,
    actions: Vec<Action>,
    sequence: u64,
    frozen: bool,
    calls: u32,
}

pub struct MockGame {
    world: Arc<Mutex<World>>,
    pub addr: SocketAddr,
    server: tokio::task::JoinHandle<()>,
}

impl MockGame {
    /// Port 0 sucht einen freien Port.
    pub async fn start(port: u16, passphrase: &str) -> std::io::Result<Self> {
        let action = |name: &str, category: &str, holdable| Action { name: name.into(), category: category.into(), holdable };
        let world = Arc::new(Mutex::new(World {
            passphrase: passphrase.into(),
            ship: None,
            operator_mode: None,
            contract: None,
            vitals: None,
            location: None,
            weapons: None,
            answer: Some(1),
            triggered: Vec::new(),
            actions: vec![
                action("v_lights", "lights_controller", false),
                action("v_toggle_landing_system", "spaceship_movement", false),
                action("v_invoke_ping", "spaceship_radar", true),
                action("v_set_scan_mode", "seat_general", false),
            ],
            sequence: 0,
            frozen: false,
            calls: 0,
        }));
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
        let addr = listener.local_addr()?;
        let service = GameTelemetryServiceServer::new(Service(world.clone()));
        let server = tokio::spawn(async move {
            let incoming = TcpListenerStream::new(listener);
            let _ = tonic::transport::Server::builder().add_service(service).serve_with_incoming(incoming).await;
        });
        Ok(MockGame { world, addr, server })
    }

    /// In ein Schiff steigen (Anzeigename, Klasse) oder mit `None` aussteigen.
    pub fn set_ship(&self, ship: Option<(&str, &str)>) {
        self.world.lock().unwrap().ship = ship.map(|(n, c)| VehicleState { name: n.into(), class_name: c.into(), ..Default::default() });
    }

    /// Zustand des Schiffs ändern (Licht, Fahrwerk, Strom …). Ohne Schiff passiert nichts.
    pub fn edit_ship(&self, edit: impl FnOnce(&mut VehicleState)) {
        if let Some(ship) = &mut self.world.lock().unwrap().ship {
            edit(ship);
        }
    }

    /// Betriebsart am Platz, siehe [`ActorState::operator_mode`].
    pub fn set_operator_mode(&self, mode: Option<i32>) {
        self.world.lock().unwrap().operator_mode = mode;
    }

    /// Verfolgter Auftrag. Die Angaben dazu kommen wie im Spiel nur ein einziges Mal.
    pub fn set_contract(&self, contract: Option<TrackedContract>) {
        self.world.lock().unwrap().contract = contract;
    }

    /// Werte der Spielfigur und der Ort, an dem sie ist.
    pub fn set_player(&self, vitals: Option<Vitals>, location: Option<Location>) {
        let mut w = self.world.lock().unwrap();
        w.vitals = vitals;
        w.location = location;
    }

    pub fn set_weapons(&self, weapons: Option<Weapons>) {
        self.world.lock().unwrap().weapons = weapons;
    }

    /// Wie das Spiel auf Aktionen antwortet, siehe [`TriggerResult::status`]. `None`: Aktionen sind
    /// in den Optionen ausgeschaltet.
    pub fn answer_actions(&self, status: Option<i32>) {
        self.world.lock().unwrap().answer = status;
    }

    /// Bisher ausgelöste Aktionen mit Haltezeit.
    pub fn triggered(&self) -> Vec<(String, Option<u32>)> {
        self.world.lock().unwrap().triggered.clone()
    }

    /// Wie „Regenerate“ im Spiel: offene Verbindungen enden.
    pub fn set_passphrase(&self, passphrase: &str) {
        self.world.lock().unwrap().passphrase = passphrase.into();
    }

    /// Das Spiel hängt: Es kommt immer wieder dasselbe Bild.
    pub fn freeze(&self, frozen: bool) {
        self.world.lock().unwrap().frozen = frozen;
    }

    /// Zahl der Anfragen bisher, auch abgewiesene.
    pub fn calls(&self) -> u32 {
        self.world.lock().unwrap().calls
    }
}

impl Drop for MockGame {
    fn drop(&mut self) {
        self.server.abort();
    }
}

struct Service(Arc<Mutex<World>>);

impl Service {
    /// Prüft die Passphrase und gibt sie zurück, damit ein Strom eine Erneuerung bemerkt.
    #[allow(clippy::result_large_err)]
    fn check<T>(&self, req: &Request<T>) -> Result<String, Status> {
        let mut world = self.0.lock().unwrap();
        world.calls += 1;
        let given = req.metadata().get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
        match given {
            Some(g) if g == world.passphrase => Ok(g.to_string()),
            _ => Err(Status::unauthenticated("wrong passphrase")),
        }
    }
}

#[tonic::async_trait]
impl GameTelemetryService for Service {
    type TelemetryStreamStream = Pin<Box<dyn Stream<Item = Result<Frame, Status>> + Send>>;

    async fn telemetry_stream(&self, req: Request<Empty>) -> Result<Response<Self::TelemetryStreamStream>, Status> {
        let passphrase = self.check(&req)?;
        let world = self.0.clone();
        let (tx, rx) = tokio::sync::mpsc::channel(4);
        tokio::spawn(async move {
            loop {
                let item = {
                    let mut w = world.lock().unwrap();
                    if w.passphrase == passphrase { Ok(frame(&mut w)) } else { Err(Status::unauthenticated("new passphrase")) }
                };
                let last = item.is_err();
                if tx.send(item).await.is_err() || last {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        });
        Ok(Response::new(Box::pin(ReceiverStream::new(rx))))
    }

    async fn list_triggerable_actions(&self, req: Request<Empty>) -> Result<Response<ActionList>, Status> {
        self.check(&req)?;
        Ok(Response::new(ActionList { actions: self.0.lock().unwrap().actions.clone() }))
    }

    async fn trigger_game_action(&self, req: Request<Trigger>) -> Result<Response<TriggerResult>, Status> {
        self.check(&req)?;
        let mut w = self.0.lock().unwrap();
        let Some(status) = w.answer else {
            return Err(Status::permission_denied("actions are off"));
        };
        let t = req.into_inner();
        if status == 1 {
            // Damit man die Wirkung sieht: Licht und Fahrwerk schalten wirklich um.
            if let Some(ship) = &mut w.ship {
                match t.action.as_str() {
                    "v_lights" => ship.lights_enabled = !ship.lights_enabled,
                    "v_toggle_landing_system" => {
                        if let Some(gear) = ship.flight.as_mut().and_then(|f| f.state.as_mut()).and_then(|s| s.gear.as_mut()) {
                            *gear = if *gear == 3 { 1 } else { 3 };
                        }
                    }
                    _ => {}
                }
            }
            w.triggered.push((t.action, t.hold_ms));
        }
        Ok(Response::new(TriggerResult { status }))
    }
}

fn frame(w: &mut World) -> Frame {
    if !w.frozen {
        w.sequence += 1;
    }
    let contract = w.contract.clone();
    if let Some(c) = &mut w.contract {
        c.details = None;
    }
    Frame {
        header: Some(Header { sequence: w.sequence }),
        vehicle: w.ship.clone().map(|state| Vehicle { state: Some(state) }),
        actor: Some(Actor { vitals: w.vitals, state: Some(ActorState { operator_mode: w.operator_mode, contract, location: w.location.clone(), crime_stat: 0 }) }),
        weapons: w.weapons.clone(),
        game: Some(Game { state: IN_GAME }),
        ..Default::default()
    }
}
