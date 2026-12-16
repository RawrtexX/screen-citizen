import { expect, it } from 'vitest';
import { DEFAULT_PREFS, parsePrefs } from './prefs.svelte';

it('parses stored prefs safely', () => {
  expect(parsePrefs(null)).toEqual(DEFAULT_PREFS);
  expect(parsePrefs('kaputt')).toEqual(DEFAULT_PREFS);
  const p = parsePrefs(JSON.stringify({ autoLayout: false, night: true, fremd: 1 }));
  expect(p.autoLayout).toBe(false);
  expect('night' in p).toBe(false);
  expect('fremd' in p).toBe(false);
});
