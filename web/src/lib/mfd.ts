// Farbthemen im Stil der MFDs der Schiffshersteller.
// Die Farben sind nachempfunden (keine Originaldateien aus dem Spiel) und lassen sich im Editor überschreiben.
import type { Theme } from './types';

export interface MfdTheme {
  id: string;
  name: string;
  /** Präfixe der Klassennamen (z. B. `DRAK` für `DRAK_Cutlass_Black`). */
  prefixes: string[];
  /** Leuchtfarbe der Anzeigen. */
  accent: string;
}

export const MFD_THEMES: MfdTheme[] = [
  { id: 'rsi', name: 'Roberts Space Industries', prefixes: ['RSI'], accent: '#4aa8ff' },
  { id: 'aegis', name: 'Aegis Dynamics', prefixes: ['AEGS'], accent: '#5fd8f0' },
  { id: 'anvil', name: 'Anvil Aerospace', prefixes: ['ANVL'], accent: '#7fe08a' },
  { id: 'drake', name: 'Drake Interplanetary', prefixes: ['DRAK'], accent: '#ff9a2e' },
  { id: 'origin', name: 'Origin Jumpworks', prefixes: ['ORIG'], accent: '#e6cf9c' },
  { id: 'misc', name: 'MISC', prefixes: ['MISC'], accent: '#3fe0b8' },
  { id: 'crusader', name: 'Crusader Industries', prefixes: ['CRUS'], accent: '#9cc4ff' },
  { id: 'argo', name: 'Argo Astronautics', prefixes: ['ARGO'], accent: '#ffd23f' },
  { id: 'cnou', name: 'Consolidated Outland', prefixes: ['CNOU'], accent: '#b4e05a' },
  { id: 'esperia', name: 'Esperia', prefixes: ['ESPR', 'VNCL'], accent: '#ff6a55' },
  { id: 'aopoa', name: 'Aopoa', prefixes: ['XIAN', 'XNAA'], accent: '#b58cff' },
  { id: 'banu', name: 'Banu', prefixes: ['BANU'], accent: '#e8b84f' },
  { id: 'gatac', name: 'Gatac Manufacture', prefixes: ['GAMA'], accent: '#d17bff' },
  { id: 'mirai', name: 'Mirai', prefixes: ['MRAI'], accent: '#6ff0ff' },
  { id: 'kruger', name: 'Kruger Intergalactic', prefixes: ['KRIG'], accent: '#ff7d4a' },
  { id: 'greycat', name: 'Greycat / Tumbril', prefixes: ['GRIN', 'TMBL', 'GLSN'], accent: '#f2c14e' },
];

const byId = new Map(MFD_THEMES.map((m) => [m.id, m]));

/** Hersteller-Thema zu einem Klassennamen. Mirai-Schiffe mit MISC-Präfix werden über den Namen erkannt. */
export function mfdForShip(cls: string | null | undefined, maker?: string): MfdTheme | undefined {
  if (!cls) return undefined;
  if (maker === 'Mirai') return byId.get('mirai');
  const prefix = cls.split('_')[0].toUpperCase();
  return MFD_THEMES.find((m) => m.prefixes.includes(prefix));
}

export function mfdById(id: string | undefined): MfdTheme | undefined {
  return id ? byId.get(id) : undefined;
}

function hex(c: string): [number, number, number] {
  let h = c.replace('#', '');
  if (h.length === 3) h = [...h].map((x) => x + x).join('');
  const n = parseInt(h.slice(0, 6), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

/** Mischt zwei Farben; `t` = Anteil von `b`. */
export function mix(a: string, b: string, t: number): string {
  const [r1, g1, b1] = hex(a);
  const [r2, g2, b2] = hex(b);
  const f = (x: number, y: number) => Math.round(x + (y - x) * t).toString(16).padStart(2, '0');
  return `#${f(r1, r2)}${f(g1, g2)}${f(b1, b2)}`;
}

/** Dunkles Farbschema aus einer Leuchtfarbe: fast schwarzer Grund, getönte Flächen, leicht getönte Schrift. */
export function darkFrom(accent: string, base: Theme): Theme {
  return {
    ...base,
    background: mix('#000000', accent, 0.035),
    surface: mix('#1c1c1e', accent, 0.07),
    accent,
    text: mix('#f5f5f7', accent, 0.08),
  };
}

/**
 * Das Farbschema, das das Panel gerade zeigt.
 * `mfd: 'auto'` folgt dem erkannten (oder im Layout eingetragenen) Schiff,
 * ein Hersteller-Kürzel nimmt immer dessen Farben, ohne `mfd` gelten die eigenen Farben des Layouts.
 */
export function effectiveTheme(theme: Theme, ship?: { cls: string; maker?: string } | null): Theme {
  if (!theme.mfd) return theme;
  const m = theme.mfd === 'auto' ? mfdForShip(ship?.cls, ship?.maker) : mfdById(theme.mfd);
  return m ? darkFrom(m.accent, theme) : theme;
}
