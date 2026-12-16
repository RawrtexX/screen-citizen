// Mitgezählter Stand der Energieverteilung (das Spiel meldet ihn nicht).
import type { PowerModule } from './types';

export type Levels = Record<string, number>;

export function initialLevels(m: PowerModule): Levels {
  return Object.fromEntries(m.components.map((c) => [c.id, Math.min(c.start, c.max)]));
}

export function used(m: PowerModule, levels: Levels): number {
  return m.components.reduce((sum, c) => sum + (levels[c.id] ?? 0), 0);
}

export type StepResult = { levels: Levels; changed: boolean; reason?: 'full' | 'max' | 'min' };

/** Ein Segment mehr (+1) oder weniger (−1) für eine Komponente, begrenzt auf Max und Gesamt. */
export function step(m: PowerModule, levels: Levels, id: string, delta: 1 | -1): StepResult {
  const c = m.components.find((c) => c.id === id);
  if (!c) return { levels, changed: false };
  const cur = levels[id] ?? 0;
  if (delta > 0 && cur >= c.max) return { levels, changed: false, reason: 'max' };
  if (delta > 0 && used(m, levels) >= m.total) return { levels, changed: false, reason: 'full' };
  if (delta < 0 && cur <= 0) return { levels, changed: false, reason: 'min' };
  return { levels: { ...levels, [id]: cur + delta }, changed: true };
}

/** Stand an geänderte Maxima anpassen (z. B. nach dem Bearbeiten). */
export function clamp(m: PowerModule, levels: Levels): Levels {
  const out: Levels = {};
  let sum = 0;
  for (const c of m.components) {
    const v = Math.max(0, Math.min(levels[c.id] ?? c.start, c.max, m.total - sum));
    out[c.id] = v;
    sum += v;
  }
  return out;
}

/** Vorlage für ein neues Power-Modul. Werte sind Beispiele und müssen ans Fitting angepasst werden. */
export function powerTemplate(): PowerModule {
  return {
    id: 'power',
    total: 12,
    auto: true,
    reset: 'F8',
    resetAction: 'v_engineering_assignment_reset',
    components: [
      { id: 'weapons', label: '', icon: 'weapons', max: 6, start: 3, up: 'F5', down: 'LAlt+F5', upAction: 'v_engineering_assignment_weapons_increase', downAction: 'v_engineering_assignment_weapons_decrease' },
      { id: 'thrusters', label: '', icon: 'thrusters', max: 6, start: 3, up: 'F6', down: 'LAlt+F6', upAction: 'v_engineering_assignment_engine_increase', downAction: 'v_engineering_assignment_engine_decrease' },
      { id: 'shields', label: '', icon: 'shields', max: 6, start: 3, up: 'F7', down: 'LAlt+F7', upAction: 'v_engineering_assignment_shields_increase', downAction: 'v_engineering_assignment_shields_decrease' },
      { id: 'coolers', label: '', icon: 'coolers', max: 6, start: 2 },
    ],
  };
}
