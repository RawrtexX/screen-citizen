import { describe, expect, it } from 'vitest';
import { resolveToken, themeVars } from './api';

function memoryStorage() {
  const data = new Map<string, string>();
  return {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => void data.set(k, v),
  };
}

describe('resolveToken', () => {
  it('nimmt den Schlüssel aus der Adresse und merkt ihn sich', () => {
    const s = memoryStorage();
    expect(resolveToken('?token=abc', s)).toBe('abc');
    expect(resolveToken('', s)).toBe('abc');
  });

  it('liefert null ohne Schlüssel', () => {
    expect(resolveToken('', memoryStorage())).toBeNull();
  });
});

describe('themeVars', () => {
  it('erzeugt CSS-Variablen', () => {
    const css = themeVars({ background: '#000', surface: '#111', accent: '#f00', text: '#fff', radius: 6, font: 'x' });
    expect(css).toContain('--accent:#f00');
    expect(css).toContain('--radius:6px');
  });
});
