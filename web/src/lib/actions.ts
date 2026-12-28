// Aktionen des Spiels für den Editor (Daten kommen vom Server: /api/keybinds).
import type { Button, KeybindAction, PressMode } from './types';

/** Wie press_mode_for in crates/sc-core/src/bindings.rs. */
export function pressModeFor(mode: string): { mode: PressMode; holdMs?: number } | null {
  if (mode === 'delayed_press' || mode === 'delayed_hold') return { mode: 'long', holdMs: 800 };
  if (mode === 'delayed_press_medium') return { mode: 'long', holdMs: 1500 };
  if (mode === 'delayed_press_long' || mode === 'delayed_hold_long') return { mode: 'long', holdMs: 2500 };
  if (['hold', 'hold_no_retrigger', 'hold_toggle', 'delayed_hold_no_retrigger'].includes(mode)) return { mode: 'hold' };
  return null;
}

export function searchActions(all: KeybindAction[], query: string, limit = 12): KeybindAction[] {
  const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return [];
  return all
    .filter((a) => (a.key || a.direct) && a.label)
    .filter((a) => {
      const hay = `${a.label} ${a.category} ${a.action}`.toLowerCase();
      return words.every((w) => hay.includes(w));
    })
    .slice(0, limit);
}

/** `v_set_scan_mode` → „Set scan mode“ */
function readable(action: string): string {
  const s = action.replace(/^v_/, '').replace(/([a-z])([A-Z])/g, '$1 $2').replace(/_/g, ' ').toLowerCase();
  return s.charAt(0).toUpperCase() + s.slice(1);
}

/** Aktionen ergänzen, die keine Taste haben, die das verbundene Spiel aber direkt annimmt. */
export function withOffered(all: KeybindAction[], offered: { name: string; category: string }[]): KeybindAction[] {
  const names = new Set(offered.map((o) => o.name));
  const known = new Set(all.map((a) => a.action));
  return [
    ...all.map((a) => (!a.key && names.has(a.action) ? { ...a, label: a.label || readable(a.action), direct: true } : a)),
    ...offered
      .filter((o) => !known.has(o.name))
      .map((o) => ({ action: o.name, label: readable(o.name), category: readable(o.category), key: null, input: null, mode: 'tap', custom: false, direct: true })),
  ];
}

/** Aktion auf einen Knopf legen: Taste, Modus und (wenn leer) Beschriftung übernehmen. */
export function assignAction(b: Button, a: KeybindAction) {
  b.action = a.action;
  if (a.key) b.key = a.key;
  b.direct = a.direct || undefined;
  const m = a.direct ? null : pressModeFor(a.mode);
  if (m) {
    b.mode = m.mode;
    if (m.holdMs) b.holdMs = m.holdMs;
  } else if (b.mode === 'long' || b.mode === 'hold') {
    b.mode = 'tap';
  }
  if (!b.label.trim() || b.label === 'Neuer Knopf' || b.label === 'New button') b.label = a.label.replace(/\s*\((Toggle|Tap|Hold|Long Press)\)\s*/gi, ' ').trim();
}
