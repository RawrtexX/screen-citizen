// Handy-Oberfläche: freies Raster im Format 16:9 ohne Gruppen. Hier die Logik dazu.
import { fits, placeAll, rowsUsed } from './grid';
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

/**
 * Raster auf eine andere Spaltenzahl umrechnen. Die Kanten jedes Knopfs wandern mit dem Raster
 * (gleicher Anteil der Fläche), nur auf ganze Felder gerundet; so bleibt er etwa gleich groß und
 * Nachbarn überlappen nicht. Was trotzdem nicht passt, wird auf freie Plätze verteilt (notfalls
 * kleiner). Liefert die Knöpfe, für die auf dieser Seite kein Platz mehr blieb.
 */
export function rescale(page: PhonePage, from: number, to: number): Button[] {
  if (from === to) return [];
  const rowsFrom = phoneRows(from);
  const rowsTo = phoneRows(to);
  const fx = to / from;
  const fy = rowsTo / rowsFrom;
  const edge = (start: number, size: number, f: number, max: number) => {
    const a = Math.min(max - 1, Math.max(0, Math.round((start - 1) * f)));
    const e = Math.min(max, Math.max(a + 1, Math.round((start - 1 + size) * f)));
    return { pos: a + 1, size: e - a };
  };
  const order = page.buttons
    .map((b, i) => ({ b, i }))
    .sort((x, y) => (x.b.row ?? 1) - (y.b.row ?? 1) || (x.b.col ?? 1) - (y.b.col ?? 1) || x.i - y.i);
  const done: Button[] = [];
  const lost: Button[] = [];
  for (const { b } of order) {
    const x = edge(b.col ?? 1, b.span, fx, to);
    const y = edge(b.row ?? 1, b.rows, fy, rowsTo);
    let r = { col: x.pos, row: y.pos, span: x.size, rows: y.size };
    if (!fits(done, r, to, rowsTo)) {
      // erst verkleinern (Breite/Höhe um eins), dann irgendwo frei suchen
      const tries: { span: number; rows: number }[] = [];
      for (let s = r.span; s >= 1; s--) for (let h = r.rows; h >= 1; h--) tries.push({ span: s, rows: h });
      tries.sort((p, q) => q.span * q.rows - p.span * p.rows);
      let found: typeof r | null = null;
      for (const t of tries) {
        for (let row = 1; row + t.rows - 1 <= rowsTo && !found; row++)
          for (let col = 1; col + t.span - 1 <= to && !found; col++) {
            const c = { col, row, span: t.span, rows: t.rows };
            if (fits(done, c, to, rowsTo)) found = c;
          }
        if (found) break;
      }
      if (!found) {
        lost.push(b);
        continue;
      }
      r = found;
    }
    b.col = r.col;
    b.row = r.row;
    b.span = r.span;
    b.rows = r.rows;
    done.push(b);
  }
  page.buttons = done;
  return lost;
}

export interface Slide {
  id: string;
  title: string;
  /** Fehlt bei der Energie-Seite. */
  page?: PhonePage;
  /** Zu-Fuß-Seite. */
  foot?: boolean;
}

/** Seiten in Wischreihenfolge: erst die Zu-Fuß-Seiten, dann Schiff; die Energie folgt auf die erste Schiffsseite. */
export function phoneSlides(pages: PhonePage[], withPower: boolean, powerTitle: string): Slide[] {
  const foot = pages.filter((p) => p.foot);
  const ship = pages.filter((p) => !p.foot);
  const slide = (p: PhonePage): Slide => ({ id: p.id, title: p.title, page: p, foot: !!p.foot });
  const list: Slide[] = [...foot.map(slide), ...ship.map(slide)];
  if (withPower) list.splice(Math.min(foot.length + 1, list.length), 0, { id: POWER_SLIDE, title: powerTitle });
  return list;
}

export const POWER_SLIDE = '__power';

/** Zu-Fuß-Seiten aus einem anderen Layout (dem „Zu Fuß“-Layout), falls dieses Layout keine eigenen hat. */
export function footPagesOf(foot: Layout): PhonePage[] {
  return phoneOf(foot).pages.map((p) => ({ ...p, id: `foot-${p.id}`, foot: true }));
}

/** Handy-Oberfläche mit Zu-Fuß-Seiten ergänzen, wenn das Layout selbst keine hat. */
export function withFoot(phone: PhoneLayout, own: Layout, footLayout: Layout | null): PhoneLayout {
  if (own.onFoot || !footLayout || footLayout.id === own.id || phone.pages.some((p) => p.foot)) return phone;
  const extra = footPagesOf(footLayout).slice(0, Math.max(0, PHONE_MAX_PAGES - phone.pages.length));
  return extra.length ? { ...phone, pages: [...extra, ...phone.pages] } : phone;
}

/** Schriftgröße für einen Knopf in Pixeln, nach der kleineren Kante. */
export function fontFor(w: number, h: number): number {
  return Math.max(9, Math.min(17, Math.round(Math.min(w, h) * 0.27)));
}
