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
    .filter((a) => a.key && a.label)
    .filter((a) => {
      const hay = `${a.label} ${a.category} ${a.action}`.toLowerCase();
      return words.every((w) => hay.includes(w));
    })
    .slice(0, limit);
}

/** Aktion auf einen Knopf legen: Taste, Modus und (wenn leer) Beschriftung übernehmen. */
export function assignAction(b: Button, a: KeybindAction) {
  b.action = a.action;
  if (a.key) b.key = a.key;
  const m = pressModeFor(a.mode);
  if (m) {
    b.mode = m.mode;
    if (m.holdMs) b.holdMs = m.holdMs;
  } else if (b.mode === 'long' || b.mode === 'hold') {
    b.mode = 'tap';
  }
  if (!b.label.trim() || b.label === 'Neuer Knopf' || b.label === 'New button') b.label = a.label.replace(/\s*\((Toggle|Tap|Hold|Long Press)\)\s*/gi, ' ').trim();
}
