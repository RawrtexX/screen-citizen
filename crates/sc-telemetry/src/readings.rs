//! Messwerte für die Anzeigen. Gerundet, damit nur weitergegeben wird, was man auch sieht: Das Spiel
//! schickt 20 Bilder pro Sekunde.

use crate::messages::{ContractDetails, Frame};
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
    let Some(ship) = frame.vehicle.as_ref().and_then(|v| v.state.as_ref()) else {
        return out;
    };
    out.shields = ship.shields.as_ref().map(|s| Shields { level: percent(s.level), faces: s.faces.iter().map(|f| percent(*f)).collect() });
    out.hull = ship.health.map(percent);
    if let Some(i) = ship.flight.and_then(|f| f.instruments) {
        out.hydrogen = Some(percent(i.hydrogen_fuel));
        out.quantum_fuel = i.quantum_fuel.map(percent);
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
        Frame { actor: Some(Actor { state: Some(ActorState { contract, ..Default::default() }) }), ..Default::default() }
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
