import { describe, expect, it } from 'vitest';
import { duration, eventText, isFresh, placeName, shipByChannelName, shipClassOf } from './game';

describe('game', () => {
  it('findet das Schiff zum Kanalnamen', () => {
    expect(shipByChannelName('RSI Constellation Mk V Centaurus')?.class).toBe('RSI_Constellation_Mk5_Centaurus');
    expect(shipByChannelName('Unbekanntes Ding')).toBeUndefined();
    expect(shipClassOf({ class: null, name: 'RSI Constellation Mk V Centaurus', pilot: false })).toBe(
      'RSI_Constellation_Mk5_Centaurus',
    );
  });

  it('macht Orte und Ereignisse lesbar', () => {
    expect(placeName('rs_ext_cru-leo1')).toBe('CRU-LEO1');
    expect(eventText({ time: '', kind: 'seat', detail: 'RSI_Constellation_Mk5_Centaurus' })).toContain('Centaurus');
    expect(eventText({ time: '', kind: 'shipLost', detail: 'MISC_Razor_LX_PU_AI_CRIM' })).toContain('Razor');
  });

  it('formatiert Zeiten', () => {
    const now = Date.parse('2026-12-15T12:00:00Z');
    expect(duration('2026-12-15T10:37:00Z', now)).toBe('1:23 h');
    expect(duration(null, now)).toBe('–');
    expect(isFresh({ time: '2026-12-15T11:59:55Z', kind: 'x', detail: '' }, now)).toBe(true);
    expect(isFresh({ time: '2026-12-15T11:00:00Z', kind: 'x', detail: '' }, now)).toBe(false);
  });
});
