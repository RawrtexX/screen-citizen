// Raster-Logik für Knöpfe: feste Positionen (Spalte/Zeile ab 1), Breite `span`, Höhe `rows`.

/** Alles mit Platz im Raster: Knöpfe, aber auch ihre Handy-Plätze. */
export interface Cell {
  col?: number;
  row?: number;
  span: number;
  rows?: number;
}

interface Rect {
  col: number;
  row: number;
  w: number;
  h: number;
}

function rect(b: Cell): Rect {
  return { col: b.col ?? 1, row: b.row ?? 1, w: b.span, h: b.rows ?? 1 };
}

function overlaps(a: Rect, b: Rect): boolean {
  return a.col < b.col + b.w && b.col < a.col + a.w && a.row < b.row + b.h && b.row < a.row + a.h;
}

function inside(r: Rect, columns: number, maxRows?: number): boolean {
  return r.col >= 1 && r.row >= 1 && r.col + r.w - 1 <= columns && (maxRows === undefined || r.row + r.h - 1 <= maxRows);
}

function free(r: Rect, others: Rect[], columns: number, maxRows?: number): boolean {
  return inside(r, columns, maxRows) && others.every((o) => !overlaps(r, o));
}

/**
 * Gibt allen Knöpfen eine feste, überschneidungsfreie Position. Vorhandene Positionen bleiben,
 * soweit sie passen; der Rest wird der Reihe nach in die erste freie Lücke gesetzt.
 */
export function placeAll(buttons: Cell[], columns: number): void {
  const placed: Rect[] = [];
  const pending: Cell[] = [];
  for (const b of buttons) {
    b.span = Math.max(1, Math.min(b.span || 1, columns));
    b.rows = Math.max(1, Math.min(b.rows || 1, 6));
    if (b.col !== undefined && b.row !== undefined) {
      b.col = Math.min(Math.max(1, b.col), columns - b.span + 1);
      const r = rect(b);
      if (free(r, placed, columns)) {
        placed.push(r);
        continue;
      }
    }
    pending.push(b);
  }
  for (const b of pending) {
    for (let row = 1; ; row++) {
      let done = false;
      for (let col = 1; col + b.span - 1 <= columns; col++) {
        const r = { col, row, w: b.span, h: b.rows ?? 1 };
        if (free(r, placed, columns)) {
          b.col = col;
          b.row = row;
          placed.push(r);
          done = true;
          break;
        }
      }
      if (done) break;
    }
  }
}

/** Erste freie Zelle für einen neuen Knopf der Größe 1×1. */
export function firstFree(buttons: Cell[], columns: number): { col: number; row: number } {
  const others = buttons.map(rect);
  for (let row = 1; ; row++)
    for (let col = 1; col <= columns; col++) if (free({ col, row, w: 1, h: 1 }, others, columns)) return { col, row };
}

/** Ist der Platz `r` im Raster (mit Zeilenobergrenze) frei? */
export function fits(buttons: Cell[], r: { col: number; row: number; span: number; rows: number }, columns: number, maxRows: number, ignore = -1): boolean {
  return free({ col: r.col, row: r.row, w: r.span, h: r.rows }, buttons.filter((_, i) => i !== ignore).map(rect), columns, maxRows);
}

/**
 * Verschiebt Knopf `index` nach (col,row). Ist das Ziel belegt, tauscht er den Platz mit dem
 * Knopf dort, wenn beide danach passen. Liefert false, wenn nichts geändert wurde.
 */
export function moveTo(buttons: Cell[], index: number, col: number, row: number, columns: number, maxRows?: number): boolean {
  const me = buttons[index];
  const target: Rect = { col: Math.min(Math.max(1, col), columns - me.span + 1), row: Math.min(Math.max(1, row), maxRows === undefined ? Infinity : maxRows - (me.rows ?? 1) + 1), w: me.span, h: me.rows ?? 1 };
  const others = buttons.filter((_, i) => i !== index);
  if (free(target, others.map(rect), columns, maxRows)) {
    me.col = target.col;
    me.row = target.row;
    return true;
  }
  const hit = others.filter((o) => overlaps(target, rect(o)));
  if (hit.length !== 1) return false;
  const other = hit[0];
  const old = rect(me);
  const otherNew: Rect = { col: Math.min(old.col, columns - other.span + 1), row: old.row, w: other.span, h: other.rows ?? 1 };
  const rest = others.filter((o) => o !== other).map(rect);
  if (!free(target, rest, columns, maxRows) || !free(otherNew, [...rest, target], columns, maxRows)) return false;
  me.col = target.col;
  me.row = target.row;
  other.col = otherNew.col;
  other.row = otherNew.row;
  return true;
}

/** Ändert Breite/Höhe, wenn der Platz frei ist. */
export function resize(buttons: Cell[], index: number, w: number, h: number, columns: number, maxRows?: number): boolean {
  const me = buttons[index];
  const r: Rect = { col: me.col ?? 1, row: me.row ?? 1, w: Math.max(1, w), h: Math.max(1, Math.min(h, maxRows ?? 6)) };
  if (!free(r, buttons.filter((_, i) => i !== index).map(rect), columns, maxRows)) return false;
  me.span = r.w;
  me.rows = r.h;
  return true;
}

/** Anzahl genutzter Zeilen. */
export function rowsUsed(buttons: Cell[]): number {
  return buttons.reduce((n, b) => Math.max(n, (b.row ?? 1) + (b.rows ?? 1) - 1), 0);
}

/** Spalten der Handy-Ansicht im klassischen Panel: wie die Seite, höchstens 4. */
export function phoneColumnsOf(page: { columns: number }): number {
  return Math.min(page.columns, 4);
}

/**
 * Plätze für das klassische Panel am Handy: aus der PC-Anordnung abgeleitet (gleiche
 * Reihenfolge, Breite höchstens die Spaltenzahl). Liefert Kopien.
 */
export function phonePlaces(buttons: { col?: number; row?: number; span: number; rows?: number }[], columns: number): Required<Cell>[] {
  const order = buttons
    .map((b, i) => ({ b, i }))
    .sort((x, y) => (x.b.row ?? 0) - (y.b.row ?? 0) || (x.b.col ?? 0) - (y.b.col ?? 0) || x.i - y.i);
  const cells: Cell[] = buttons.map((b) => ({ span: Math.min(b.span, columns), rows: b.rows ?? 1 }));
  placeAll(order.map(({ i }) => cells[i]), columns);
  return cells as Required<Cell>[];
}
