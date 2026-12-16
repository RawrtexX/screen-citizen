import { describe, expect, it } from 'vitest';
import { darkFrom, effectiveTheme, mfdForShip, mix } from './mfd';
import { shipData } from './ships';

const base = { background: '#123456', surface: '#222222', accent: '#00ff00', text: '#ffffff', radius: 12, font: 'x' };

describe('MFD-Farbthemen', () => {
  it('erkennt den Hersteller am Klassennamen', () => {
    expect(mfdForShip('DRAK_Cutlass_Black')?.id).toBe('drake');
    expect(mfdForShip('AEGS_Gladius')?.id).toBe('aegis');
    expect(mfdForShip('MISC_Fury', 'Mirai')?.id).toBe('mirai');
    expect(mfdForShip('XYZ_Unbekannt')).toBeUndefined();
  });

  it('hat für jedes Schiff aus den Wiki-Daten ein Thema', () => {
    const missing = shipData.ships.filter((s) => !mfdForShip(s.class, s.maker)).map((s) => s.class);
    // Einzelne Alien-Schiffe (Vanduul) dürfen ohne Thema bleiben.
    expect(missing.filter((c) => !c.startsWith('VNCL_'))).toEqual([]);
  });

  it('mischt Farben', () => {
    expect(mix('#000000', '#ffffff', 0.5)).toBe('#808080');
    expect(mix('#fff', '#000', 0)).toBe('#ffffff');
  });

  it('wählt die Farben nach Modus', () => {
    expect(effectiveTheme(base, { cls: 'DRAK_Cutlass_Black' })).toBe(base); // ohne mfd: eigene Farben
    expect(effectiveTheme({ ...base, mfd: 'auto' }, { cls: 'DRAK_Cutlass_Black' }).accent).toBe('#ff9a2e');
    expect(effectiveTheme({ ...base, mfd: 'auto' }, null).accent).toBe('#00ff00'); // kein Schiff: Layout-Farben
    expect(effectiveTheme({ ...base, mfd: 'origin' }, { cls: 'DRAK_Cutlass_Black' }).accent).toBe('#e6cf9c');
    const dark = darkFrom('#ff9a2e', base);
    expect(dark.radius).toBe(12);
    expect(parseInt(dark.background.slice(1, 3), 16)).toBeLessThan(16);
  });
});
