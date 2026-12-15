import { expect, it } from 'vitest';
import { DEFAULT_PREFS, dimOpacity, parsePrefs } from './prefs.svelte';

it('parses stored prefs safely', () => {
  expect(parsePrefs(null)).toEqual(DEFAULT_PREFS);
  expect(parsePrefs('kaputt')).toEqual(DEFAULT_PREFS);
  const p = parsePrefs(JSON.stringify({ vibrate: false, brightness: 5, night: 'ja', fremd: 1 }));
  expect(p.vibrate).toBe(false);
  expect(p.brightness).toBe(30);
  expect(p.night).toBe(false);
  expect('fremd' in p).toBe(false);
});

it('dims by brightness', () => {
  expect(dimOpacity({ brightness: 100 })).toBe(0);
  expect(dimOpacity({ brightness: 40 })).toBe(0.6);
});
