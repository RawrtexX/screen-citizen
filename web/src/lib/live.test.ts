import { describe, expect, it } from 'vitest';
import { currentShip, layoutForMode, realState } from './live';
import { SAMPLE } from './displays';
import type { Button, GameState, LayoutSummary, SdkLive } from './types';

const live = (x: Partial<SdkLive> = {}): SdkLive => ({ live: true, stale: false, ship: null, mode: null, switches: {}, readings: SAMPLE, ...x });
const game = { ship: { class: 'DRAK_Cutlass_Black', name: null, pilot: false } } as unknown as GameState;

describe('live', () => {
  it('nimmt das gesteuerte Schiff, sonst das aus der Game.log', () => {
    const sdk = live({ ship: { name: 'Aegis Gladius', class: 'AEGS_Gladius' } });
    expect(currentShip(game, sdk)?.class).toBe('AEGS_Gladius');
    expect(currentShip(game, live())?.class).toBe('DRAK_Cutlass_Black');
    expect(currentShip(game, { ...sdk, live: false })?.class).toBe('DRAK_Cutlass_Black');
    expect(currentShip(null, live())).toBeNull();
    // Unbekannte Klasse: über den Namen finden.
    expect(currentShip(null, live({ ship: { name: 'Aegis Gladius', class: 'AEGS_Gladius_Neu' } }))?.class).toBe('AEGS_Gladius');
  });

  it('kennt nur Schalter, die das Spiel meldet', () => {
    const b = (action?: string, then?: unknown[]) => ({ action, then }) as unknown as Button;
    const sdk = live({ switches: { v_lights: false } });
    expect(realState(sdk, b('v_lights'))).toBe(false);
    expect(realState(sdk, b('v_look_ahead_enable'))).toBeUndefined();
    expect(realState(sdk, b())).toBeUndefined();
    expect(realState(sdk, b('v_lights', [{}]))).toBeUndefined();
    expect(realState({ ...sdk, live: false }, b('v_lights'))).toBeUndefined();
    expect(realState(null, b('v_lights'))).toBeUndefined();
  });

  it('wählt das Layout zur Betriebsart', () => {
    const l = (id: string, mode?: LayoutSummary['mode'], ships: string[] = []) => ({ id, name: id, description: '', ships, mode });
    const list = [l('standard'), l('mining', 'mining', ['MISC_Prospector']), l('mole', 'mining', ['ARGO_MOLE']), l('aus', 'none')];
    expect(layoutForMode(list, 'mining', 'ARGO_MOLE', 'standard')).toBe('mole');
    expect(layoutForMode(list, 'mining', 'ARGO_MOLE', 'mining')).toBe('mining');
    expect(layoutForMode(list, 'mining', 'DRAK_Cutlass_Black', 'standard')).toBe('mining');
    expect(layoutForMode([...list, l('frei', 'mining')], 'mining', null, 'standard')).toBe('frei');
    expect(layoutForMode(list, 'scan', null, 'standard')).toBeUndefined();
    expect(layoutForMode(list, null, null, 'standard')).toBeUndefined();
  });
});
