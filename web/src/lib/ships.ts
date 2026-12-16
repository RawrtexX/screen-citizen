// Energiewerte der Schiffe aus der Star Citizen Wiki API (siehe scripts/update-ships.mjs).
import data from '../data/ships.json';
import type { PowerComponent, PowerModule } from './types';

export interface ShipPower {
  class: string;
  name: string;
  maker: string;
  total: number;
  max: Record<string, number>;
  /** Systeme, die das Spiel pro Bauteil einzeln zeigt, z. B. `{ coolers: [3, 3] }`. */
  items?: Record<string, number[]>;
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
  const n = itemIndex(c);
  if (n !== undefined) return ship.items?.[c.icon]?.[n];
  return ship.max[c.id] ?? ship.max[c.icon];
}

/** `coolers-2` → 1 (Index des einzelnen Bauteils), sonst undefined. */
export function itemIndex(c: { id: string; icon: string }): number | undefined {
  const m = new RegExp(`^${c.icon}-(\\d+)$`).exec(c.id);
  return m ? Number(m[1]) - 1 : undefined;
}

/**
 * Wie im Spiel: Systeme mit mehreren Bauteilen (z. B. zwei Kühler) einzeln zeigen.
 * Nur für Einträge ohne eigene Tasten, denn das Spiel hat für einzelne Kühler keine.
 */
function splitItems(list: PowerComponent[], ship: ShipPower): PowerComponent[] {
  const out: PowerComponent[] = [];
  for (const c of list) {
    const items = ship.items?.[c.icon];
    if (items && items.length > 1 && itemIndex(c) === undefined && !c.up && !c.down) {
      items.forEach((max, i) =>
        out.push({ ...c, id: `${c.icon}-${i + 1}`, max, start: Math.min(max, Math.ceil(c.start / items.length)) }),
      );
    } else out.push(c);
  }
  return out;
}

/** Modul mit Gesamt und Maxima des Schiffs. Komponenten ohne Daten behalten ihre Werte. */
export function applyShip(m: PowerModule, ship: ShipPower): PowerModule {
  const total = Math.max(1, Math.min(64, ship.total));
  return {
    ...m,
    total,
    components: splitItems(m.components, ship).map((c) => {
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
  const extra: PowerComponent[] = ORDER.filter((id) => ship.max[id] && !have.has(id)).flatMap((id) => {
    const items = ship.items?.[id];
    if (items && items.length > 1) {
      return items.map((max, i) => ({ id: `${id}-${i + 1}`, label: '', icon: id, max: Math.min(32, max), start: 0 }));
    }
    return [{ id, label: '', icon: ICON[id] ?? id, max: Math.min(32, ship.max[id]), start: 0 }];
  });
  return { ...applied, components: [...applied.components, ...extra].slice(0, 16) };
}

/**
 * Energieanzeige für das erkannte (oder eingetragene) Schiff: mit „auto“ alle Systeme des Schiffs,
 * einzelne Bauteile getrennt, mit den Maxima aus den Schiffsdaten. Ohne Schiff bleibt das Modul wie gespeichert.
 */
export function powerFor(m: PowerModule, ship: ShipPower | undefined): PowerModule {
  return m.auto && ship ? componentsForShip(m, ship) : m;
}
