import { describe, expect, it } from 'vitest';
import { defaultSize, derivePhone, fontFor, phoneRows, phoneSlides, portraitCells, rescale, withFoot } from './phone';
import type { Button, Layout, PhonePage } from './types';

const btn = (id: string, o: Partial<Button> = {}): Button => ({ id, label: id, key: 'N', mode: 'tap', holdMs: 1000, toggle: false, span: 1, rows: 1, ...o });
const layout = (buttons: Button[], columns = 4): Layout => ({
  id: 't',
  name: 'T',
  description: '',
  theme: { background: '#000', surface: '#111', accent: '#fff', text: '#fff', radius: 8, font: 'x' },
  pages: [{ id: 'a', title: 'A', columns, groups: [{ title: 'G', buttons }] }],
});

describe('Handy-Raster', () => {
  it('Zeilen folgen aus 16:9', () => {
    expect([8, 12, 16, 24].map(phoneRows)).toEqual([5, 7, 9, 14]);
  });
  it('Standardgröße wächst mit dem Raster', () => {
    expect(defaultSize(16)).toEqual({ span: 3, rows: 2 });
    expect(defaultSize(24)).toEqual({ span: 5, rows: 3 });
    expect(defaultSize(8)).toEqual({ span: 2, rows: 1 });
  });
  it('leitet Handy-Seiten aus dem PC-Layout ab, ohne Gruppen und mit neuen IDs', () => {
    const l = layout([btn('a'), btn('b'), btn('c', { color: '#f00' })]);
    const p = derivePhone(l);
    expect(p.columns).toBe(16);
    expect(p.pages).toHaveLength(1);
    const ids = p.pages[0].buttons.map((b) => b.id);
    expect(ids).toEqual(['ph-a', 'ph-b', 'ph-c']);
    expect(p.pages[0].buttons[2].color).toBe('#f00');
    for (const b of p.pages[0].buttons) expect(b.col! + b.span - 1).toBeLessThanOrEqual(16);
  });
  it('legt überlaufende Knöpfe auf eine Folgeseite', () => {
    const many = Array.from({ length: 40 }, (_, i) => btn('b' + i));
    const p = derivePhone(layout(many));
    expect(p.pages.length).toBeGreaterThan(1);
    expect(p.pages.flatMap((x) => x.buttons)).toHaveLength(40);
    for (const pg of p.pages) for (const b of pg.buttons) expect(b.row! + b.rows - 1).toBeLessThanOrEqual(9);
  });
  it('Hochformat halbiert die Auflösung und ordnet neu an', () => {
    const bs = [btn('a', { col: 1, row: 1, span: 3, rows: 2 }), btn('b', { col: 4, row: 1, span: 3, rows: 2 })];
    const { cols, cells } = portraitCells(bs, 16);
    expect(cols).toBe(8);
    expect(cells[0]).toMatchObject({ col: 1, row: 1, span: 2, rows: 1 });
    expect(cells[1]).toMatchObject({ col: 3, row: 1 });
    expect(bs[0].span).toBe(3); // Original bleibt unverändert
  });
  it('rescale bleibt im Raster und überlappt nicht', () => {
    const page: PhonePage = { id: 'p', title: 'p', buttons: [btn('a', { col: 15, row: 8, span: 2, rows: 2 }), btn('b', { col: 1, row: 1, span: 3, rows: 2 })] };
    for (const to of [8, 12, 24, 16]) {
      const from = page.buttons.length ? (to === 8 ? 16 : to === 12 ? 8 : to === 24 ? 12 : 24) : 16;
      rescale(page, from, to);
      for (const b of page.buttons) {
        expect(b.col! + b.span - 1).toBeLessThanOrEqual(to);
        expect(b.row! + b.rows - 1).toBeLessThanOrEqual(phoneRows(to));
      }
    }
  });
  it('rescale vergrößert Knöpfe nicht (Hin und zurück)', () => {
    const bs = [btn('a', { col: 1, row: 1, span: 3, rows: 2 }), btn('b', { col: 4, row: 1, span: 3, rows: 2 }), btn('c', { col: 7, row: 3, span: 2, rows: 1 })];
    const page: PhonePage = { id: 'p', title: 'p', buttons: bs.map((b) => ({ ...b })) };
    rescale(page, 16, 24);
    // breiter in Feldern, aber derselbe Anteil der Fläche: 3/16 ≈ 4,5/24
    expect(page.buttons[0].span).toBeGreaterThanOrEqual(4);
    expect(page.buttons[0].span).toBeLessThanOrEqual(5);
    rescale(page, 24, 16);
    for (let i = 0; i < bs.length; i++) {
      expect(Math.abs(page.buttons[i].span - bs[i].span)).toBeLessThanOrEqual(1);
      expect(Math.abs(page.buttons[i].rows - bs[i].rows)).toBeLessThanOrEqual(1);
    }
  });
  it('rescale lässt nichts überlappen, auch beim Vergröbern', () => {
    const buttons: Button[] = [];
    for (let r = 1; r <= 14; r++) for (let c = 1; c <= 24; c += 2) buttons.push(btn(`b${r}-${c}`, { col: c, row: r, span: 2, rows: 1 }));
    const page: PhonePage = { id: 'p', title: 'p', buttons };
    const lost = rescale(page, 24, 8);
    expect(page.buttons.length + lost.length).toBe(buttons.length);
    const cells = new Set<string>();
    for (const b of page.buttons)
      for (let x = 0; x < b.span; x++)
        for (let y = 0; y < b.rows; y++) {
          const k = `${b.col! + x}/${b.row! + y}`;
          expect(cells.has(k)).toBe(false);
          cells.add(k);
        }
  });
  it('Energie ist Seite 2', () => {
    const pages: PhonePage[] = [{ id: 'a', title: 'A', buttons: [] }, { id: 'b', title: 'B', buttons: [] }];
    expect(phoneSlides(pages, true, 'E').map((s) => s.id)).toEqual(['a', '__power', 'b']);
    expect(phoneSlides(pages, false, 'E').map((s) => s.id)).toEqual(['a', 'b']);
    expect(phoneSlides(pages.slice(0, 1), true, 'E').map((s) => s.id)).toEqual(['a', '__power']);
  });
  it('Reihenfolge: zu Fuß, Schiff, Energie', () => {
    const pages: PhonePage[] = [
      { id: 'ship', title: 'Schiff', buttons: [] },
      { id: 'more', title: 'Mehr', buttons: [] },
      { id: 'foot', title: 'Zu Fuß', foot: true, buttons: [] },
    ];
    const s = phoneSlides(pages, true, 'E');
    expect(s.map((x) => x.id)).toEqual(['foot', 'ship', '__power', 'more']);
    expect(s.map((x) => !!x.foot)).toEqual([true, false, false, false]);
    // nur Zu-Fuß-Seiten: Energie folgt trotzdem
    expect(phoneSlides([pages[2]], true, 'E').map((x) => x.id)).toEqual(['foot', '__power']);
  });
  it('Zu-Fuß-Seite aus dem Zu-Fuß-Layout, wenn das Layout keine eigene hat', () => {
    const lay = (id: string, onFoot = false, phone?: { columns: number; pages: PhonePage[] }) =>
      ({ id, name: id, description: '', theme: {}, onFoot, pages: [{ id: 'p', title: 'P', columns: 4, groups: [{ buttons: [{ id: `${id}-b`, label: 'b', key: 'N', mode: 'tap', holdMs: 1000, toggle: false, span: 1, rows: 1 }] }] }], phone }) as unknown as Layout;
    const ship = lay('ship');
    const foot = lay('foot', true);
    const own = withFoot(derivePhone(ship), ship, foot);
    expect(own.pages[0].foot).toBe(true);
    expect(own.pages[0].id).toBe('foot-' + derivePhone(foot).pages[0].id);
    expect(own.pages.length).toBe(derivePhone(ship).pages.length + derivePhone(foot).pages.length);
    // eigene Zu-Fuß-Seite hat Vorrang, das Zu-Fuß-Layout selbst bekommt nichts dazu
    const mine = { columns: 16, pages: [{ id: 'm', title: 'M', foot: true, buttons: [] }] };
    expect(withFoot(mine, ship, foot)).toBe(mine);
    const plain = derivePhone(foot);
    expect(withFoot(plain, foot, foot)).toBe(plain);
    expect(withFoot(derivePhone(ship), ship, null).pages.some((p) => p.foot)).toBe(false);
  });
  it('Schrift skaliert mit dem Knopf', () => {
    expect(fontFor(30, 30)).toBeLessThan(fontFor(60, 60));
    expect(fontFor(10, 10)).toBe(9);
    expect(fontFor(400, 400)).toBe(24);
  });
});
