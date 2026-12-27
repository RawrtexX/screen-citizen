//! Erzeugt das gRPC-Gerüst aus der Beschreibung unten. Bewusst ohne `.proto`-Dateien: Die
//! Nachrichten sind in `src/messages.rs` selbst geschrieben, im Repo liegt kein Code von CIG.

use tonic_build::manual::{Builder, Method, Service};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let method = |name: &str, route: &str, input: &str, output: &str| {
        Method::builder()
            .name(name)
            .route_name(route)
            .input_type(format!("crate::messages::{input}"))
            .output_type(format!("crate::messages::{output}"))
            .codec_path("tonic_prost::ProstCodec")
    };
    let service = Service::builder()
        .package("sc.game.telemetry.v1")
        .name("GameTelemetryService")
        .method(method("telemetry_stream", "TelemetryStream", "Empty", "Frame").server_streaming().build())
        .method(method("list_triggerable_actions", "ListTriggerableActions", "Empty", "ActionList").build())
        .method(method("trigger_game_action", "TriggerGameAction", "Trigger", "TriggerResult").build())
        .build();
    Builder::new()
        .build_server(std::env::var_os("CARGO_FEATURE_MOCK").is_some())
        .build_transport(false)
        .compile(&[service]);
}
