import { describe, expect, it } from 'vitest';
import { firstFree, fits, moveTo, placeAll, resize, rowsUsed, phonePlaces } from './grid';
import { clamp, initialLevels, step, used } from './power';
import type { Button, PowerModule } from './types';

const b = (id: string, extra: Partial<Button> = {}): Button => ({
  id, label: id, key: 'N', mode: 'tap', holdMs: 1000, toggle: false, span: 1, rows: 1, ...extra,
});

describe('grid', () => {
  it('placeAll füllt Lücken und behält feste Positionen', () => {
    const list = [b('a', { col: 2, row: 1 }), b('b', { span: 2 }), b('c')];
    placeAll(list, 3);
    expect([list[0].col, list[0].row]).toEqual([2, 1]);
    expect([list[1].col, list[1].row]).toEqual([1, 2]); // 2 breit passt in Zeile 1 nicht
    expect([list[2].col, list[2].row]).toEqual([1, 1]);
  });

  it('placeAll löst Überschneidungen auf', () => {
    const list = [b('a', { col: 1, row: 1 }), b('b', { col: 1, row: 1 })];
    placeAll(list, 2);
    expect([list[1].col, list[1].row]).toEqual([2, 1]);
  });

  it('moveTo verschiebt in freie Zelle und tauscht mit belegter', () => {
    const list = [b('a'), b('b')];
    placeAll(list, 3);
    expect(moveTo(list, 0, 3, 2, 3)).toBe(true);
    expect([list[0].col, list[0].row]).toEqual([3, 2]);
    expect(moveTo(list, 0, 2, 1, 3)).toBe(true); // Platz von b → Tausch
    expect([list[0].col, list[0].row, list[1].col, list[1].row]).toEqual([2, 1, 3, 2]);
  });

  it('resize nur in freien Platz', () => {
    const list = [b('a'), b('b')];
    placeAll(list, 3);
    expect(resize(list, 0, 2, 1, 3)).toBe(false); // b steht daneben
    expect(resize(list, 0, 1, 2, 3)).toBe(true);
    expect(rowsUsed(list)).toBe(2);
    expect(firstFree(list, 3)).toEqual({ col: 3, row: 1 });
  });
});

const m: PowerModule = {
  id: 'power',
  total: 5,
  components: [
    { id: 'w', label: 'W', icon: 'weapons', max: 3, start: 2 },
    { id: 's', label: 'S', icon: 'shields', max: 3, start: 2 },
  ],
};

describe('power', () => {
  it('begrenzt auf Max, Gesamt und 0', () => {
    let l = initialLevels(m);
    expect(used(m, l)).toBe(4);
    let r = step(m, l, 'w', 1);
    expect(r.changed).toBe(true);
    l = r.levels;
    expect(step(m, l, 's', 1)).toMatchObject({ changed: false, reason: 'full' });
    expect(step(m, l, 'w', 1)).toMatchObject({ changed: false, reason: 'max' });
    r = step(m, { w: 0, s: 0 }, 'w', -1);
    expect(r).toMatchObject({ changed: false, reason: 'min' });
  });

  it('clamp passt alte Stände an neue Werte an', () => {
    expect(clamp({ ...m, total: 3 }, { w: 3, s: 3 })).toEqual({ w: 3, s: 0 });
  });
});

describe('Handy-Plätze', () => {
  it('leitet Plätze aus der PC-Anordnung ab', () => {
    const bs = [
      { span: 2, rows: 1, col: 1, row: 1 },
      { span: 1, rows: 1, col: 3, row: 1 },
      { span: 1, rows: 1, col: 1, row: 2 },
    ];
    const p = phonePlaces(bs, 3);
    expect(p[0]).toMatchObject({ col: 1, row: 1, span: 2 });
    expect(p[1]).toMatchObject({ col: 3, row: 1, span: 1 });
    expect(p[2]).toMatchObject({ col: 1, row: 2 });
  });
  it('kürzt zu breite Knöpfe auf die Spaltenzahl', () => {
    expect(phonePlaces([{ span: 6, rows: 1 }], 4)[0].span).toBe(4);
  });
});

describe('Raster mit Zeilengrenze', () => {
  it('verschiebt und vergrößert nur innerhalb des Rasters', () => {
    const bs = [{ span: 2, rows: 2, col: 1, row: 1 }];
    expect(moveTo(bs, 0, 1, 9, 8, 4)).toBe(true);
    expect(bs[0].row).toBe(3); // unten angestoßen: 3 + 2 - 1 = 4
    expect(resize(bs, 0, 2, 5, 8, 4)).toBe(false);
    expect(resize(bs, 0, 3, 2, 8, 4)).toBe(true);
  });
  it('fits prüft freien Platz', () => {
    const bs = [{ span: 2, rows: 2, col: 1, row: 1 }];
    expect(fits(bs, { col: 2, row: 1, span: 1, rows: 1 }, 8, 4)).toBe(false);
    expect(fits(bs, { col: 3, row: 1, span: 1, rows: 1 }, 8, 4)).toBe(true);
    expect(fits(bs, { col: 2, row: 1, span: 1, rows: 1 }, 8, 4, 0)).toBe(true);
    expect(fits(bs, { col: 3, row: 4, span: 1, rows: 2 }, 8, 4)).toBe(false);
  });
});
