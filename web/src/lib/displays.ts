// Anzeigen mit Werten aus der offiziellen Telemetrie: Arten, Beispielwerte, fertige Seite.
import { uniqueId, allIds } from './editor';
import { PHONE_COLUMNS, phoneButton, rescale } from './phone';
import type { Layout, PhonePage, Readings, Show, WarningName } from './types';

export const SHOWS: Show[] = ['shields', 'hull', 'fuel', 'quantum', 'warnings', 'contract', 'flight', 'countermeasures', 'vitals', 'place'];

/** Was auf der fertigen Statusseite steht, mit Platz im Raster mit 16 Spalten. */
const STATUS: Partial<Record<Show, [col: number, row: number, span: number, rows: number]>> = {
  shields: [1, 1, 6, 6],
  hull: [7, 1, 3, 3],
  fuel: [10, 1, 4, 3],
  countermeasures: [14, 1, 3, 3],
  quantum: [7, 4, 5, 3],
  contract: [12, 4, 5, 3],
  flight: [1, 7, 6, 3],
  warnings: [7, 7, 10, 3],
};

/** Reihenfolge der Warnleuchten: das Dringende zuerst. */
export const WARNINGS: WarningName[] = ['missile', 'hit', 'proximity', 'shields', 'power', 'weapons', 'thrusters', 'coolers', 'quantum', 'radar'];

/** Farbe zu einem Füllstand in Prozent. */
export function tone(percent: number): 'good' | 'warn' | 'bad' {
  return percent < 25 ? 'bad' : percent < 50 ? 'warn' : 'good';
}

/** Restzeit als `m:ss` oder `h:mm:ss`. */
export function remaining(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  const two = (n: number) => String(n).padStart(2, '0');
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return h ? `${h}:${two(m)}:${two(s % 60)}` : `${m}:${two(s % 60)}`;
}

/** Beispielwerte, damit man beim Gestalten sieht, wie es aussieht. */
export const SAMPLE: Readings = {
  shields: { level: 78, faces: [92, 41, 100, 80] },
  hull: 86,
  hydrogen: 72,
  quantumFuel: 38,
  quantum: { state: 'traveling', spool: 100, calibration: 100, destination: 'Port Tressler', etaSeconds: 95 },
  warnings: { missile: 'ok', hit: 'ok', proximity: 'ok', shields: 'minor', power: 'ok', weapons: 'off', thrusters: 'ok', coolers: 'ok', quantum: 'ok', radar: 'ok' },
  power: {},
  contract: { title: 'Hauling: Port Tressler', objective: 'Deliver 3/5 boxes', done: 1, total: 3, endsAtMs: null },
  flight: { speed: 212, altitude: 8240, boost: 90, mode: 'scm' },
  countermeasures: { decoys: 24, noise: 6 },
  vitals: { health: 100, oxygen: 98, food: 61, drink: 38 },
  place: { name: 'Area18', within: 'ArcCorp', armistice: true, crimeStat: 0 },
};

/** Höhe kurz: `143 m`, ab 10 km `12.3 km`. */
export function height(m: number): string {
  return Math.abs(m) < 10_000 ? `${m} m` : `${(m / 1000).toFixed(1)} km`;
}

/** Größe einer neuen Anzeige: etwa ein Drittel der Breite. */
export function displaySize(columns: number): { span: number; rows: number } {
  const f = columns / 16;
  return { span: Math.max(2, Math.round(5 * f)), rows: Math.max(2, Math.round(4 * f)) };
}

/** Fertige Seite mit den Anzeigen fürs Schiff. */
export function statusPage(layout: Layout, title: string, columns: number): PhonePage {
  const page: PhonePage = { id: uniqueId('status', [...allIds(layout), ...(layout.phone?.pages ?? []).map((p) => p.id)]), title, buttons: [] };
  for (const [show, [col, row, span, rows]] of Object.entries(STATUS) as [Show, [number, number, number, number]][]) {
    page.buttons.push({ ...phoneButton(layout, { label: '', id: `show-${show}`, show }, { span, rows }), col, row });
  }
  rescale(page, PHONE_COLUMNS.normal, columns);
  return page;
}
