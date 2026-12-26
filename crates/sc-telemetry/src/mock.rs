//! Ein nachgebildetes Spiel: derselbe Dienst wie in Star Citizen, mit einstellbarem Zustand.
//! Für Tests und zum Entwickeln ohne laufendes Spiel (`cargo run -p sc-telemetry --example mock_game
//! --features mock`).

use crate::messages::{Action, ActionList, Empty, Frame, Game, Header, Vehicle, VehicleState, IN_GAME};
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
    ship: Option<(String, String)>,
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
            actions: vec![
                action("v_lights", "lights_controller", false),
                action("v_toggle_landing_system", "spaceship_movement", false),
                action("v_invoke_ping", "spaceship_radar", true),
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
        self.world.lock().unwrap().ship = ship.map(|(n, c)| (n.into(), c.into()));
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
    fn check(&self, req: &Request<Empty>) -> Result<String, Status> {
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
}

fn frame(w: &mut World) -> Frame {
    if !w.frozen {
        w.sequence += 1;
    }
    Frame {
        header: Some(Header { sequence: w.sequence }),
        vehicle: w.ship.clone().map(|(name, class_name)| Vehicle { state: Some(VehicleState { name, class_name }) }),
        game: Some(Game { state: IN_GAME }),
    }
}
