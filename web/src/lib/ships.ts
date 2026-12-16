// Energiewerte der Schiffe aus der Star Citizen Wiki API (siehe scripts/update-ships.mjs).
import data from '../data/ships.json';
import type { PowerComponent, PowerModule } from './types';

export interface ShipPower {
  class: string;
  name: string;
  maker: string;
  total: number;
  max: Record<string, number>;
}

export const shipData = data as unknown as { source: string; gameVersion: string; ships: ShipPower[] };
const byClass = new Map(shipData.ships.map((s) => [s.class.toLowerCase(), s]));

export function findShip(cls: string | null | undefined): ShipPower | undefined {
  return cls ? byClass.get(cls.toLowerCase()) : undefined;
}

/** Anzeigename für einen Klassennamen, z. B. „Aegis Dynamics Gladius“. */
export function shipLabel(cls: string): string {
  const s = findShip(cls);
  return s ? `${s.name}${s.maker ? ` (${s.maker})` : ''}` : cls;
}

/** Suche nach Name, Hersteller oder Klassenname. */
export function searchShips(query: string, limit = 30): ShipPower[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  // Varianten mit gleichem Namen (Lackierungen, Ausstellungsmodelle) nur einmal zeigen,
  // und zwar die mit dem kürzesten Klassennamen (meist das Grundmodell).
  const best = new Map<string, ShipPower>();
  for (const s of shipData.ships) {
    if (!(s.name.toLowerCase().includes(q) || s.class.toLowerCase().includes(q) || s.maker.toLowerCase().includes(q))) continue;
    const prev = best.get(s.name);
    if (!prev || s.class.length < prev.class.length) best.set(s.name, s);
  }
  return [...best.values()].slice(0, limit);
}

/**
 * Passt ein erkanntes Schiff zu einem Eintrag im Layout? Gleiche Klasse, oder eine
 * Variante mit demselben Namen (z. B. `DRAK_Cutlass_Black_BIS2950` zu `DRAK_Cutlass_Black`).
 */
export function sameShip(detected: string, listed: string): boolean {
  if (detected.toLowerCase() === listed.toLowerCase()) return true;
  const a = findShip(detected);
  const b = findShip(listed);
  return !!a && !!b && a.name === b.name;
}

function maxFor(c: PowerComponent, ship: ShipPower): number | undefined {
  return ship.max[c.id] ?? ship.max[c.icon];
}

/** Modul mit Gesamt und Maxima des Schiffs. Komponenten ohne Daten behalten ihre Werte. */
export function applyShip(m: PowerModule, ship: ShipPower): PowerModule {
  const total = Math.max(1, Math.min(64, ship.total));
  return {
    ...m,
    total,
    components: m.components.map((c) => {
      const max = maxFor(c, ship);
      if (max === undefined) return c;
      const clamped = Math.max(1, Math.min(32, max));
      return { ...c, max: clamped, start: Math.min(c.start, clamped) };
    }),
  };
}

const ORDER = ['weapons', 'thrusters', 'shields', 'quantum', 'coolers', 'radar', 'lifesupport', 'tractor', 'mining', 'salvage'];
const ICON: Record<string, string> = { mining: 'other', salvage: 'other' };

/**
 * Komponentenliste passend zum Schiff: vorhandene Komponenten bleiben mit ihren Tasten,
 * fehlende Systeme des Schiffs kommen dazu (ohne Tasten, die trägt der Spieler ein).
 */
export function componentsForShip(m: PowerModule, ship: ShipPower): PowerModule {
  const applied = applyShip(m, ship);
  const have = new Set(applied.components.flatMap((c) => [c.id, c.icon]));
  const extra: PowerComponent[] = ORDER.filter((id) => ship.max[id] && !have.has(id)).map((id) => ({
    id,
    label: '',
    icon: ICON[id] ?? id,
    max: Math.min(32, ship.max[id]),
    start: 0,
  }));
  return { ...applied, components: [...applied.components, ...extra].slice(0, 12) };
}
