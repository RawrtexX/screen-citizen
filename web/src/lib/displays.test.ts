import { describe, expect, it } from 'vitest';
import { height, remaining, statusPage, tone } from './displays';
import { fits } from './grid';
import { phoneRows } from './phone';
import type { Layout } from './types';

describe('displays', () => {
  it('formatiert Restzeiten', () => {
    expect(remaining(95)).toBe('1:35');
    expect(remaining(3725)).toBe('1:02:05');
    expect(remaining(-3)).toBe('0:00');
  });
  it('kürzt Höhen', () => {
    expect([143, 8240, -20, 12_350].map(height)).toEqual(['143 m', '8240 m', '-20 m', '12.3 km']);
  });
  it('färbt nach Füllstand', () => {
    expect([100, 50, 49, 25, 24].map(tone)).toEqual(['good', 'good', 'warn', 'warn', 'bad']);
  });
  it('die fertige Seite passt in jedes Raster, ohne Überlappung und mit eigenen Kennungen', () => {
    const layout = { id: 'x', name: 'X', description: '', theme: {}, pages: [{ id: 'status', title: '', columns: 4, groups: [{ title: '', buttons: [{ id: 'ph-show-hull' }] }] }] } as unknown as Layout;
    for (const cols of [12, 16, 24]) {
      const page = statusPage(layout, 'Status', cols);
      expect(new Set([...page.buttons.map((b) => b.id), 'ph-show-hull']).size).toBe(9);
      page.buttons.forEach((b, i) => expect(fits(page.buttons, { col: b.col!, row: b.row!, span: b.span, rows: b.rows }, cols, phoneRows(cols), i), `${cols} ${b.show}`).toBe(true));
    }
  });
});
