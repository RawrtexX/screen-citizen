import { describe, expect, it } from 'vitest';
import { assignAction, pressModeFor, searchActions, withOffered } from './actions';
import type { Button, KeybindAction } from './types';

const A = (action: string, label: string, key: string | null, mode = 'tap'): KeybindAction => ({
  action, label, category: 'Flight', key, input: null, mode, custom: false,
});

describe('actions', () => {
  it('maps activation modes', () => {
    expect(pressModeFor('delayed_press')?.mode).toBe('long');
    expect(pressModeFor('hold')?.mode).toBe('hold');
    expect(pressModeFor('tap')).toBeNull();
  });

  it('searches all words, skips unbound', () => {
    const all = [A('v_lights', 'Headlights (Toggle)', 'L'), A('x', 'Lights hidden', null)];
    expect(searchActions(all, 'head light').map((a) => a.action)).toEqual(['v_lights']);
    expect(searchActions(all, '')).toEqual([]);
  });

  it('offers actions without a key while the game accepts them', () => {
    const all = withOffered([A('v_lights', 'Headlights', 'L'), A('v_lights_on', '', null), A('x', 'Lights hidden', null)], [
      { name: 'v_lights', category: 'lights_controller' },
      { name: 'v_lights_on', category: 'lights_controller' },
      { name: 'v_set_scan_mode', category: 'seat_general' },
    ]);
    expect(searchActions(all, 'lights').map((a) => a.action)).toEqual(['v_lights', 'v_lights_on']);
    const b: Button = { id: 'b', label: '', key: 'F1', mode: 'long', holdMs: 1000, toggle: false, span: 1, rows: 1 };
    assignAction(b, searchActions(all, 'scan')[0]);
    expect(b).toMatchObject({ action: 'v_set_scan_mode', label: 'Set scan mode', direct: true, mode: 'tap', key: 'F1' });
    assignAction(b, all[0]);
    expect(b.direct).toBeUndefined();
  });

  it('assigns key, mode and label', () => {
    const b: Button = { id: 'b', label: '', key: 'X', mode: 'tap', holdMs: 1000, toggle: false, span: 1, rows: 1 };
    assignAction(b, A('v_autoland', 'Autoland', 'N', 'delayed_press'));
    expect(b).toMatchObject({ action: 'v_autoland', key: 'N', mode: 'long', holdMs: 800, label: 'Autoland' });
    b.label = 'Meins';
    assignAction(b, A('v_lights', 'Headlights (Toggle)', 'L'));
    expect(b).toMatchObject({ key: 'L', mode: 'tap', label: 'Meins' });
  });
});
