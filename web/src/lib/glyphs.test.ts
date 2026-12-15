import { describe, expect, it } from 'vitest';
import { GLYPHS, GLYPH_NAMES, glyphName, suggestGlyph } from './glyphs';

describe('Symbol-Set', () => {
  it('hat gültige Namen und nur Linienformen', () => {
    expect(GLYPH_NAMES.length).toBeGreaterThan(50);
    for (const [name, svg] of Object.entries(GLYPHS)) {
      expect(name).toMatch(/^[a-z0-9-]{1,24}$/);
      expect(svg).not.toMatch(/<script|on\w+=|href/i);
      // Jedes Element ist selbstschließend.
      const open = (svg.match(/<[a-z]+/g) ?? []).length;
      const closed = (svg.match(/\/>/g) ?? []).length;
      expect(closed, name).toBe(open);
      // Keine verdächtigen Zahlen wie 1.500.
      expect(svg, name).not.toMatch(/\d\.\d00\b/);
    }
  });
  it('erkennt Symbolwerte', () => {
    expect(glyphName('ic:shield')).toBe('shield');
    expect(glyphName('ic:gibtsnicht')).toBeNull();
    expect(glyphName('🛬')).toBeNull();
    expect(glyphName(undefined)).toBeNull();
  });
  it('schlägt Symbole zu Funktionen vor', () => {
    expect(suggestGlyph('Landing System', 'v_toggle_landing_system')).toBe('ic:landing-gear');
    expect(suggestGlyph('Schilde')).toBe('ic:shield');
    expect(suggestGlyph('Quantum Travel')).toBe('ic:quantum');
    expect(suggestGlyph('Irgendwas')).toBeUndefined();
    for (const h of ['Fahrwerk', 'Tempomat', 'Entkoppelt', 'Licht', 'Andocken']) {
      const g = suggestGlyph(h)!;
      expect(glyphName(g), h).not.toBeNull();
    }
  });
});
