//! Übersetzt ein Bild in Schalterstellungen: Name der Spielaktion → an oder aus.
//!
//! Damit zeigt ein Knopf mit dieser Aktion den echten Zustand. Was das Spiel nicht meldet, fehlt in
//! der Liste, statt als „aus“ zu gelten.

use crate::messages::{Assist, Frame};
use serde::Serialize;
use std::collections::BTreeMap;

pub type Switches = BTreeMap<&'static str, bool>;

/// Betriebsart, zu der ein eigenes Layout passen kann.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Scan,
    Mining,
    Salvage,
}

fn operator_mode(frame: &Frame) -> Option<i32> {
    // 0 heißt „nicht angegeben“.
    frame.actor.as_ref()?.state.as_ref()?.operator_mode.filter(|m| *m != 0)
}

pub fn mode(frame: &Frame) -> Option<Mode> {
    match operator_mode(frame)? {
        6 => Some(Mode::Scan),
        7 => Some(Mode::Mining),
        11 => Some(Mode::Salvage),
        _ => None,
    }
}

/// Bewegliches Teil: ausgefahren oder auf dem Weg dorthin.
fn deployed(state: Option<i32>) -> Option<bool> {
    match state? {
        1 | 4 => Some(false),
        2 | 3 => Some(true),
        _ => None,
    }
}

pub fn read(frame: &Frame) -> Switches {
    let mut out = Switches::new();
    let mut set = |action, on: Option<bool>| {
        if let Some(on) = on {
            out.insert(action, on);
        }
    };
    let active = |a: Option<Assist>| a.map(|a| a.active);

    if operator_mode(frame).is_some() {
        let mode = mode(frame);
        set("v_toggle_scan_mode", Some(mode == Some(Mode::Scan)));
        set("v_cycle_industrial_mode", Some(matches!(mode, Some(Mode::Mining | Mode::Salvage))));
    }
    // Im Geschützturm gilt der Restlichtverstärker des Turms, sonst der des Piloten.
    set("v_light_amplification_toggle", frame.turret.map(|t| t.light_amplification));

    let Some(ship) = frame.vehicle.as_ref().and_then(|v| v.state.as_ref()) else {
        return out;
    };
    set("v_lights", Some(ship.lights_enabled));
    set("v_toggle_all_portlocks", ship.doors.and_then(|d| match d.lock {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }));
    // Der Knopf heißt „Gimbal“: an, wenn die Waffen frei schwenken.
    set("v_weapon_gimbals_state_toggle", frame.weapons.as_ref().and_then(|w| w.settings).map(|s| !s.gimbals_locked));
    if let Some(p) = ship.power {
        set("v_power_toggle", Some(p.powerplants));
        set("v_power_toggle_thrusters", Some(p.engines));
        set("v_power_toggle_weapons", Some(p.weapons));
        set("v_power_toggle_shields", Some(p.shield_generators));
    }
    if let Some(s) = ship.flight.and_then(|f| f.state) {
        set("v_toggle_landing_system", deployed(s.gear));
        set("v_vtol_toggle", deployed(s.vtol));
    }
    if let Some(s) = ship.flight.and_then(|f| f.settings) {
        // Der Knopf heißt „Entkoppelt“, das Spiel meldet „gekoppelt“.
        set("v_ifcs_vector_decoupling_toggle", active(s.coupled).map(|on| !on));
        set("v_ifcs_toggle_esp", active(s.esp));
        set("v_ifcs_gravity_compensation_toggle", active(s.gravity_compensation));
        set("v_ifcs_toggle_gforce_safety", active(s.g_safe));
        set("v_ifcs_throttle_swap_mode", active(s.cruise));
        set("v_ifcs_speed_limiter_toggle", active(s.speed_limiter));
        set("v_ifcs_proximity_assist_toggle", active(s.proximity));
        set("v_ifcs_stability_toggle", active(s.stability));
        set("v_ifcs_core_toggle", active(s.core));
        set("v_ifcs_wind_compensation_toggle", active(s.wind));
        set("v_ifcs_command_toggle", active(s.command));
        if frame.turret.is_none() {
            set("v_light_amplification_toggle", Some(s.light_amplification));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::messages::*;

    fn ship(state: VehicleState) -> Frame {
        Frame { vehicle: Some(Vehicle { state: Some(state) }), ..Default::default() }
    }

    #[test]
    fn unknown_is_not_off() {
        assert!(read(&Frame::default()).is_empty());
        // Schiff ohne Fahrwerk, VTOL, Türen und ohne Angaben zu Strom und Flughilfen.
        let s = read(&ship(VehicleState { flight: Some(Flight { state: Some(FlightState::default()), settings: None, ..Default::default() }), ..Default::default() }));
        assert_eq!(s.keys().copied().collect::<Vec<_>>(), ["v_lights"]);
    }

    #[test]
    fn moving_parts_show_where_they_are_going() {
        for (state, on) in [(0, None), (1, Some(false)), (2, Some(true)), (3, Some(true)), (4, Some(false))] {
            let flight = Flight { state: Some(FlightState { gear: Some(state), vtol: None }), settings: None, ..Default::default() };
            let s = read(&ship(VehicleState { flight: Some(flight), ..Default::default() }));
            assert_eq!(s.get("v_toggle_landing_system").copied(), on, "Stellung {state}");
        }
    }

    #[test]
    fn decoupled_and_gimbal_are_inverted() {
        let on = Some(Assist { enabled: true, active: true });
        let settings = FlightSettings { coupled: on, cruise: on, ..Default::default() };
        let mut f = ship(VehicleState { flight: Some(Flight { state: None, settings: Some(settings), ..Default::default() }), ..Default::default() });
        f.weapons = Some(Weapons { settings: Some(WeaponSettings { gimbals_locked: true }), ..Default::default() });
        let s = read(&f);
        assert!(!s["v_ifcs_vector_decoupling_toggle"] && !s["v_weapon_gimbals_state_toggle"]);
        assert!(s["v_ifcs_throttle_swap_mode"]);
    }

    #[test]
    fn operator_mode_works_without_a_ship() {
        let with = |m| Frame { actor: Some(Actor { state: Some(ActorState { operator_mode: m, ..Default::default() }), ..Default::default() }), ..Default::default() };
        assert_eq!(mode(&with(Some(7))), Some(Mode::Mining));
        assert_eq!(mode(&with(Some(2))), None);
        assert!(read(&with(Some(11)))["v_cycle_industrial_mode"]);
        assert!(!read(&with(Some(2)))["v_toggle_scan_mode"]);
        assert!(read(&with(Some(0))).is_empty() && read(&with(None)).is_empty());
    }

    #[test]
    fn turret_light_amplification_wins() {
        let flight = Flight { state: None, settings: Some(FlightSettings { light_amplification: true, ..Default::default() }), instruments: None };
        let mut f = ship(VehicleState { flight: Some(flight), ..Default::default() });
        assert!(read(&f)["v_light_amplification_toggle"]);
        f.turret = Some(Turret { light_amplification: false });
        assert!(!read(&f)["v_light_amplification_toggle"]);
    }
}
