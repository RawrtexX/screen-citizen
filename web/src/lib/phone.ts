// Handy-Oberfläche: freies Raster im Format 16:9 ohne Gruppen. Hier die Logik dazu.
import { placeAll, rowsUsed } from './grid';
import { allIds, uniqueId } from './editor';
import type { Button, Layout, PhoneLayout, PhonePage } from './types';

export const PHONE_COLUMNS = { min: 8, max: 24, normal: 16 } as const;
export const PHONE_MAX_PAGES = 8;

/** Zeilen bei `columns` Spalten: quadratische Felder im Format 16:9 (wie im Server). */
export function phoneRows(columns: number): number {
  return Math.floor((columns * 9 + 8) / 16);
}

/** Standardgröße eines neuen Knopfs in Feldern: etwa 3 × 2 bei 16 Spalten, mitwachsend. */
export function defaultSize(columns: number): { span: number; rows: number } {
  const f = columns / 16;
  return { span: Math.max(1, Math.round(3 * f)), rows: Math.max(1, Math.round(2 * f)) };
}

/** Ein Knopf ohne Farbe (keine Linie) und ohne Symbol. */
export function phoneButton(layout: Layout, over: Partial<Button> & { label: string }, size: { span: number; rows: number }): Button {
  const id = uniqueId('ph-' + (over.id ?? 'knopf').replace(/[^a-z0-9_-]/gi, '').toLowerCase().slice(0, 40), allIds(layout));
  return { key: 'F1', mode: 'tap', holdMs: 1000, toggle: false, ...over, id, span: size.span, rows: size.rows };
}

/**
 * Handy-Oberfläche aus dem PC-Layout ableiten (solange noch keine eigene gestaltet wurde):
 * die Knöpfe jeder Seite in PC-Reihenfolge, ohne Gruppen, in das 16:9-Raster gepackt.
 * Überlaufende Knöpfe kommen auf eine Folgeseite. Gruppen mit Power-Modul/Hilfsmitteln entfallen.
 */
export function derivePhone(layout: Layout, columns: number = PHONE_COLUMNS.normal): PhoneLayout {
  const rows = phoneRows(columns);
  const taken = new Set(allIds(layout));
  const pages: PhonePage[] = [];
  const unique = (base: string) => {
    const id = uniqueId(base, taken);
    taken.add(id);
    return id;
  };
  for (const p of layout.pages) {
    const src = p.groups.flatMap((g) => g.buttons);
    if (!src.length) continue;
    const f = Math.max(1, Math.floor(columns / 16) * (p.columns > 5 ? 2 : 3));
    const fy = Math.max(1, Math.floor(columns / 16) * 2);
    const ordered = src
      .map((b, i) => ({ b, i, gi: 0 }))
      .sort((x, y) => (x.b.row ?? 0) - (y.b.row ?? 0) || (x.b.col ?? 0) - (y.b.col ?? 0) || x.i - y.i);
    let part: Button[] = [];
    let n = 1;
    const flush = () => {
      if (!part.length) return;
      pages.push({ id: unique(`${p.id}-handy${n > 1 ? '-' + n : ''}`), title: n > 1 ? `${p.title} ${n}` : p.title, buttons: part });
      n++;
      part = [];
    };
    for (const { b } of ordered) {
      const c: Button = JSON.parse(JSON.stringify(b));
      c.id = unique('ph-' + b.id);
      c.span = Math.min(columns, b.span * f);
      c.rows = Math.min(rows, b.rows * fy);
      c.col = c.row = undefined;
      part.push(c);
      placeAll(part, columns);
      if (rowsUsed(part) > rows) {
        part.pop();
        placeAll(part, columns);
        flush();
        c.col = c.row = undefined;
        part.push(c);
        placeAll(part, columns);
      }
    }
    flush();
  }
  if (!pages.length) pages.push({ id: unique('handy'), title: 'Handy', buttons: [] });
  return { columns, pages: pages.slice(0, PHONE_MAX_PAGES) };
}

/** Die Handy-Oberfläche eines Layouts: die gestaltete, sonst eine abgeleitete. */
export function phoneOf(layout: Layout): PhoneLayout {
  return layout.phone ?? derivePhone(layout);
}

/**
 * Hochformat: Das 16:9-Raster passt nicht auf einen hohen Bildschirm. Darum wird es auf die
 * halbe Auflösung gebracht (halb so viele Spalten, Knöpfe halb so groß) und von oben nach
 * unten neu angeordnet. Liefert Kopien, ändert nichts am Original.
 */
export function portraitCells(buttons: Button[], columns: number): { cols: number; cells: { col: number; row: number; span: number; rows: number }[] } {
  const cols = Math.max(4, Math.ceil(columns / 2));
  const order = buttons
    .map((b, i) => ({ b, i }))
    .sort((x, y) => (x.b.row ?? 1) - (y.b.row ?? 1) || (x.b.col ?? 1) - (y.b.col ?? 1) || x.i - y.i);
  const cells = buttons.map((b) => ({ col: undefined as number | undefined, row: undefined as number | undefined, span: Math.min(cols, Math.max(1, Math.ceil(b.span / 2))), rows: Math.max(1, Math.ceil(b.rows / 2)) }));
  placeAll(order.map(({ i }) => cells[i]), cols);
  return { cols, cells: cells as { col: number; row: number; span: number; rows: number }[] };
}

/** Raster auf eine andere Spaltenzahl umrechnen: Plätze und Größen wachsen/schrumpfen mit. */
export function rescale(page: PhonePage, from: number, to: number): void {
  if (from === to) return;
  const f = to / from;
  const rows = phoneRows(to);
  for (const b of page.buttons) {
    b.span = Math.max(1, Math.min(to, Math.round(b.span * f)));
    b.rows = Math.max(1, Math.min(rows, Math.round(b.rows * f)));
    b.col = Math.max(1, Math.min(to - b.span + 1, Math.round(((b.col ?? 1) - 1) * f) + 1));
    b.row = Math.max(1, Math.min(rows - b.rows + 1, Math.round(((b.row ?? 1) - 1) * f) + 1));
  }
  placeAll(page.buttons, to);
}

/** Schriftgröße für einen Knopf in Pixeln, nach der kleineren Kante. */
export function fontFor(w: number, h: number): number {
  return Math.max(9, Math.min(17, Math.round(Math.min(w, h) * 0.27)));
}
