//! Messwerte für die Anzeigen. Gerundet, damit nur weitergegeben wird, was man auch sieht: Das Spiel
//! schickt 20 Bilder pro Sekunde.

use crate::messages::{ContractDetails, Frame, Gauge};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readings {
    pub shields: Option<Shields>,
    /// Zustand des Schiffs in Prozent.
    pub hull: Option<u8>,
    pub hydrogen: Option<u8>,
    pub quantum_fuel: Option<u8>,
    pub quantum: Option<Quantum>,
    /// Warnleuchten je System, soweit gemeldet.
    pub warnings: BTreeMap<&'static str, Warning>,
    /// Welche Systemgruppen Strom haben, benannt wie die Symbole der Energieverteilung.
    pub power: BTreeMap<&'static str, bool>,
    pub contract: Option<Contract>,
    pub flight: Option<Flight>,
    pub countermeasures: Option<Countermeasures>,
    pub vitals: Option<Vitals>,
    pub place: Option<Place>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Flight {
    /// Meter pro Sekunde.
    pub speed: u32,
    /// Meter über dem Meeresspiegel, nur in der Nähe eines Planeten.
    pub altitude: Option<i32>,
    pub boost: Option<u8>,
    pub mode: Option<MasterMode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MasterMode {
    Nav,
    Scm,
    Stealth,
}

/// Vorrat über alle Werfer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Countermeasures {
    pub decoys: u32,
    pub noise: u32,
}

/// In Prozent. Bei Essen und Trinken heißt 100: satt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vitals {
    pub health: Option<u8>,
    pub oxygen: Option<u8>,
    pub food: Option<u8>,
    pub drink: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// Der genaueste bekannte Ort.
    pub name: Option<String>,
    /// Was ihn umgibt, z. B. der Planet.
    pub within: Option<String>,
    pub armistice: bool,
    pub crime_stat: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shields {
    pub level: u8,
    /// Vorn, hinten, links, rechts; je nach Schiff 1, 2 oder 4 Werte.
    pub faces: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Warning {
    Ok,
    Off,
    Minor,
    Major,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum QuantumState {
    Off,
    Ready,
    Aligning,
    Traveling,
    Cooldown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quantum {
    pub state: QuantumState,
    pub spool: u8,
    pub calibration: u8,
    pub destination: Option<String>,
    pub eta_seconds: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contract {
    pub title: String,
    pub objective: Option<String>,
    pub done: u32,
    pub total: u32,
    pub ends_at_ms: Option<i64>,
}

impl From<&ContractDetails> for Contract {
    fn from(d: &ContractDetails) -> Self {
        Contract {
            title: d.title.clone(),
            objective: d.objective.as_ref().map(|o| o.text.clone()),
            done: d.done,
            total: d.total,
            ends_at_ms: d.ends_at_ms,
        }
    }
}

/// Merkt sich den Auftrag, denn das Spiel schickt ihn nur bei Änderungen.
#[derive(Default)]
pub(crate) struct ContractMemory {
    revision: Option<u32>,
    contract: Option<Contract>,
}

impl ContractMemory {
    fn update(&mut self, frame: &Frame) -> Option<Contract> {
        let Some(tracked) = frame.actor.as_ref().and_then(|a| a.state.as_ref()).and_then(|s| s.contract.as_ref()) else {
            *self = Self::default();
            return None;
        };
        if let Some(d) = &tracked.details {
            self.contract = Some(d.into());
            self.revision = Some(tracked.revision);
        }
        // Bei einer neuen Fassung gilt die alte noch, bis die Angaben kurz darauf kommen.
        self.contract.clone()
    }
}

fn percent(ratio: f32) -> u8 {
    // NaN wird zu 0.
    (ratio.clamp(0.0, 1.0) * 100.0).round() as u8
}

fn gauge(g: Option<Gauge>) -> Option<u8> {
    g.filter(|g| g.max > 0.0).map(|g| percent(g.current / g.max))
}

/// Höhe so genau, wie man sie abliest: ab 1000 m reichen Zehner.
fn meters(m: f32) -> i32 {
    if m.abs() < 1000.0 { m.round() as i32 } else { (m / 10.0).round() as i32 * 10 }
}

fn warning(state: i32) -> Option<Warning> {
    match state {
        1 => Some(Warning::Ok),
        2 => Some(Warning::Off),
        3 | 4 => Some(Warning::Minor),
        5 | 6 => Some(Warning::Major),
        _ => None,
    }
}

pub(crate) fn read(frame: &Frame, memory: &mut ContractMemory) -> Readings {
    let mut out = Readings { contract: memory.update(frame), ..Default::default() };
    if let Some(v) = frame.actor.as_ref().and_then(|a| a.vitals) {
        let vitals = Vitals { health: gauge(v.health), oxygen: gauge(v.oxygen), food: gauge(v.hunger), drink: gauge(v.thirst) };
        let any = vitals.health.or(vitals.oxygen).or(vitals.food).or(vitals.drink).is_some();
        out.vitals = any.then_some(vitals);
    }
    if let Some(s) = frame.actor.as_ref().and_then(|a| a.state.as_ref()) {
        out.place = s.location.as_ref().map(|l| {
            let mut names = l.hierarchy.iter().rev().map(|p| p.name.clone()).filter(|n| !n.is_empty());
            Place { name: names.next(), within: names.next(), armistice: l.armistice, crime_stat: s.crime_stat }
        });
    }
    if let Some(pods) = frame.weapons.as_ref().map(|w| &w.countermeasures).filter(|p| !p.is_empty()) {
        let sum = |kind| pods.iter().filter(|p| p.kind == kind).map(|p| p.amount).sum();
        out.countermeasures = Some(Countermeasures { decoys: sum(1), noise: sum(2) });
    }
    let Some(ship) = frame.vehicle.as_ref().and_then(|v| v.state.as_ref()) else {
        return out;
    };
    out.shields = ship.shields.as_ref().map(|s| Shields { level: percent(s.level), faces: s.faces.iter().map(|f| percent(*f)).collect() });
    out.hull = ship.health.map(percent);
    if let Some(i) = ship.flight.and_then(|f| f.instruments) {
        out.hydrogen = Some(percent(i.hydrogen_fuel));
        out.quantum_fuel = i.quantum_fuel.map(percent);
        out.flight = Some(Flight {
            speed: i.speed.max(0.0).round() as u32,
            altitude: i.altitude.map(meters),
            boost: i.boost.map(|b| percent(b.reserves)),
            mode: match ship.master_mode.map(|m| m.mode) {
                Some(1) => Some(MasterMode::Nav),
                Some(2) => Some(MasterMode::Scm),
                Some(3) => Some(MasterMode::Stealth),
                _ => None,
            },
        });
    }
    out.quantum = ship.quantum.as_ref().and_then(|q| {
        let state = match q.state {
            1 => QuantumState::Off,
            2 => QuantumState::Ready,
            3 => QuantumState::Aligning,
            4 => QuantumState::Traveling,
            5 => QuantumState::Cooldown,
            _ => return None,
        };
        Some(Quantum {
            state,
            spool: percent(q.spool),
            calibration: percent(q.calibration),
            destination: q.destination.as_ref().map(|d| d.name.clone()).filter(|n| !n.is_empty()),
            eta_seconds: q.eta_seconds.map(|s| s.max(0.0).round() as u32),
        })
    });
    if let Some(w) = ship.warnings {
        let all = [
            ("power", w.power),
            ("weapons", w.weapons),
            ("thrusters", w.thrusters),
            ("shields", w.shields),
            ("coolers", w.coolers),
            ("quantum", w.quantum),
            ("radar", w.radar),
            ("proximity", w.proximity),
            ("hit", w.hit),
            ("missile", w.missile),
        ];
        out.warnings = all.into_iter().filter_map(|(name, state)| Some((name, warning(state)?))).collect();
    }
    if let Some(p) = ship.power {
        out.power = BTreeMap::from([
            ("weapons", p.weapons),
            ("shields", p.shield_generators),
            ("thrusters", p.engines),
            ("coolers", p.coolers),
            ("lifesupport", p.life_support),
            ("radar", p.sensors),
        ]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::messages::*;

    fn with_contract(contract: Option<TrackedContract>) -> Frame {
        Frame { actor: Some(Actor { state: Some(ActorState { contract, ..Default::default() }), ..Default::default() }), ..Default::default() }
    }

    #[test]
    fn contract_is_remembered_until_it_is_gone() {
        let mut m = ContractMemory::default();
        let details = ContractDetails { title: "Fracht".into(), total: 3, ..Default::default() };
        assert_eq!(read(&with_contract(Some(TrackedContract { revision: 1, details: None })), &mut m).contract, None);
        let c = read(&with_contract(Some(TrackedContract { revision: 1, details: Some(details.clone()) })), &mut m).contract.unwrap();
        assert_eq!((c.title.as_str(), c.total), ("Fracht", 3));
        assert!(read(&with_contract(Some(TrackedContract { revision: 1, details: None })), &mut m).contract.is_some());
        let newer = ContractDetails { done: 1, ..details };
        assert_eq!(read(&with_contract(Some(TrackedContract { revision: 2, details: Some(newer) })), &mut m).contract.unwrap().done, 1);
        assert_eq!(read(&with_contract(None), &mut m).contract, None);
        assert_eq!(read(&with_contract(Some(TrackedContract { revision: 2, details: None })), &mut m).contract, None);
    }

    #[test]
    fn player_place_and_countermeasures() {
        let place = |n: &str| crate::messages::Place { name: n.into() };
        let frame = Frame {
            actor: Some(Actor {
                vitals: Some(crate::messages::Vitals { health: Some(Gauge { current: 50.0, max: 200.0 }), oxygen: Some(Gauge::default()), ..Default::default() }),
                state: Some(ActorState {
                    location: Some(Location { hierarchy: vec![place("Stanton"), place("ArcCorp"), place("Area18")], jurisdiction: None, armistice: true }),
                    crime_stat: 2,
                    ..Default::default()
                }),
            }),
            weapons: Some(Weapons {
                countermeasures: [(1, 20), (2, 4), (1, 5)].map(|(kind, amount)| Countermeasure { kind, amount }).to_vec(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let r = read(&frame, &mut ContractMemory::default());
        assert_eq!(r.vitals, Some(super::Vitals { health: Some(25), oxygen: None, food: None, drink: None }));
        assert_eq!(r.place, Some(super::Place { name: Some("Area18".into()), within: Some("ArcCorp".into()), armistice: true, crime_stat: 2 }));
        assert_eq!(r.countermeasures, Some(Countermeasures { decoys: 25, noise: 4 }));
        assert_eq!((meters(999.4), meters(12_346.0), meters(-3.6)), (999, 12_350, -4));
    }

    #[test]
    fn missing_values_stay_empty_and_ratios_are_clamped() {
        let ship = |s| Frame { vehicle: Some(Vehicle { state: Some(s) }), ..Default::default() };
        let mut m = ContractMemory::default();
        assert_eq!(read(&ship(VehicleState::default()), &mut m), Readings::default());
        let r = read(
            &ship(VehicleState {
                health: Some(1.2),
                shields: Some(crate::messages::Shields { level: 0.504, faces: vec![f32::NAN, 1.0] }),
                warnings: Some(Warnings { missile: 5, power: 1, ..Default::default() }),
                quantum: Some(QuantumTravel { state: 4, eta_seconds: Some(12.6), ..Default::default() }),
                ..Default::default()
            }),
            &mut m,
        );
        assert_eq!(r.hull, Some(100));
        assert_eq!(r.shields.unwrap(), super::Shields { level: 50, faces: vec![0, 100] });
        assert_eq!(r.warnings, BTreeMap::from([("missile", Warning::Major), ("power", Warning::Ok)]));
        assert_eq!(r.quantum.unwrap().eta_seconds, Some(13));
    }
}
