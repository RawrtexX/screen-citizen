// Stand der offiziellen Schnittstelle (crates/sc-server/src/sdk.rs) in Worten und Farbe.
import { lang, t, type Key } from './i18n.svelte';
import type { SdkLive, SdkStatus } from './types';

const TEXT: Record<SdkStatus['status'], Key> = {
  off: 'sdkOff',
  connecting: 'connecting',
  offline: 'sdkOffline',
  notReady: 'sdkNotReady',
  rejected: 'sdkRejected',
  incompatible: 'sdkIncompatible',
  connected: 'connected',
  stale: 'sdkStale',
};

export function sdkText(status: SdkStatus['status']): string {
  return t(TEXT[status]);
}

export function sdkTone(status: SdkStatus['status']): 'good' | 'warn' | 'bad' | 'none' {
  if (status === 'connected') return 'good';
  if (status === 'rejected' || status === 'incompatible') return 'bad';
  if (status === 'offline' || status === 'notReady' || status === 'stale') return 'warn';
  return 'none';
}

/** Beschriftung der Schalter, die das Spiel melden kann (crates/sc-telemetry/src/switches.rs). */
const SWITCHES: Record<string, [de: string, en: string]> = {
  v_toggle_landing_system: ['Fahrwerk', 'Landing gear'],
  v_vtol_toggle: ['VTOL', 'VTOL'],
  v_lights: ['Licht', 'Lights'],
  v_light_amplification_toggle: ['Restlicht', 'Light amplification'],
  v_power_toggle: ['Strom', 'Power'],
  v_power_toggle_thrusters: ['Triebwerke', 'Engines'],
  v_power_toggle_weapons: ['Waffen', 'Weapons'],
  v_power_toggle_shields: ['Schilde', 'Shields'],
  v_toggle_all_portlocks: ['Türen verriegelt', 'Doors locked'],
  v_weapon_gimbals_state_toggle: ['Gimbal', 'Gimbal'],
  v_toggle_scan_mode: ['Scannen', 'Scanning'],
  v_cycle_industrial_mode: ['Mining oder Bergen', 'Mining or salvage'],
  v_ifcs_vector_decoupling_toggle: ['Entkoppelt', 'Decoupled'],
  v_ifcs_throttle_swap_mode: ['Tempomat', 'Cruise'],
  v_ifcs_toggle_esp: ['ESP', 'ESP'],
  v_ifcs_gravity_compensation_toggle: ['Schwerkraftausgleich', 'Gravity compensation'],
  v_ifcs_toggle_gforce_safety: ['G-Safe', 'G-Safe'],
  v_ifcs_speed_limiter_toggle: ['Tempolimit', 'Speed limiter'],
  v_ifcs_proximity_assist_toggle: ['Abstandshilfe', 'Proximity assist'],
  v_ifcs_stability_toggle: ['Stabilisierung', 'Stability'],
  v_ifcs_core_toggle: ['Flugcomputer', 'Flight computer'],
  v_ifcs_wind_compensation_toggle: ['Windausgleich', 'Wind compensation'],
  v_ifcs_command_toggle: ['Lagehilfe', 'Command assist'],
};

/** Gemeldete Schalter in fester Reihenfolge, zum Vergleichen mit dem Spiel. */
export function switchList(live: SdkLive | null): { id: string; label: string; on: boolean }[] {
  if (!live?.live) return [];
  const i = lang() === 'en' ? 1 : 0;
  return Object.keys(SWITCHES).filter((id) => id in live.switches).map((id) => ({ id, label: SWITCHES[id][i], on: live.switches[id] }));
}
