// Anzeigen mit Werten aus der offiziellen Telemetrie: Arten, Beispielwerte, fertige Seite.
import { uniqueId, allIds } from './editor';
import { PHONE_COLUMNS, phoneButton, rescale } from './phone';
import type { Layout, PhonePage, Readings, Show, WarningName } from './types';

export const SHOWS: Show[] = ['shields', 'hull', 'fuel', 'quantum', 'warnings', 'contract'];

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
};

/** Größe einer neuen Anzeige: etwa ein Drittel der Breite. */
export function displaySize(columns: number): { span: number; rows: number } {
  const f = columns / 16;
  return { span: Math.max(2, Math.round(5 * f)), rows: Math.max(2, Math.round(4 * f)) };
}

/** Fertige Seite mit allen Anzeigen. */
export function statusPage(layout: Layout, title: string, columns: number): PhonePage {
  const places: Record<Show, [col: number, row: number, span: number, rows: number]> = {
    shields: [1, 1, 6, 5],
    hull: [7, 1, 4, 3],
    fuel: [11, 1, 6, 3],
    quantum: [7, 4, 5, 3],
    contract: [12, 4, 5, 3],
    warnings: [7, 7, 10, 3],
  };
  const page: PhonePage = { id: uniqueId('status', [...allIds(layout), ...(layout.phone?.pages ?? []).map((p) => p.id)]), title, buttons: [] };
  for (const show of SHOWS) {
    const [col, row, span, rows] = places[show];
    page.buttons.push({ ...phoneButton(layout, { label: '', id: `show-${show}`, show }, { span, rows }), col, row });
  }
  page.buttons.find((b) => b.show === 'shields')!.rows = 9;
  rescale(page, PHONE_COLUMNS.normal, columns);
  return page;
}
