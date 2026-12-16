// Hilfsfunktionen für den Layout-Editor. Ändern immer eine Kopie des Layouts.
import type { Layout } from './types';

/** Aus einem Namen eine gültige ID machen: „Cutlass Black“ → „cutlass-black“. */
export function slugify(name: string): string {
  const map: Record<string, string> = { ä: 'ae', ö: 'oe', ü: 'ue', ß: 'ss' };
  return (
    name
      .toLowerCase()
      .replace(/[äöüß]/g, (c) => map[c])
      .normalize('NFKD')
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '')
      .slice(0, 64) || 'neu'
  );
}

/** `base`, oder `base-2`, `base-3` …, falls schon vergeben. */
export function uniqueId(base: string, taken: Iterable<string>): string {
  const set = new Set(taken);
  if (!set.has(base)) return base;
  for (let i = 2; ; i++) if (!set.has(`${base}-${i}`)) return `${base}-${i}`;
}

function allButtonIds(layout: Layout): string[] {
  return [
    ...layout.pages.flatMap((p) => p.groups.flatMap((g) => g.buttons.map((b) => b.id))),
    ...(layout.phone?.pages ?? []).flatMap((p) => p.buttons.map((b) => b.id)),
  ];
}

export function allIds(layout: Layout): string[] {
  return [
    ...allButtonIds(layout),
    ...layout.pages.flatMap((p) => p.groups.flatMap((g) => (g.power ? [g.power.id, ...g.power.components.map((c) => c.id)] : []))),
  ];
}

/** Kopie eines Layouts als neues Schiff. */
export function copyLayout(layout: Layout, name: string, takenIds: string[]): Layout {
  const copy: Layout = structuredClone(layout);
  copy.name = name;
  copy.id = uniqueId(slugify(name), takenIds);
  // Eine Kopie ist ein eigenes Layout für ein Schiff: Zuordnungen nicht mitkopieren.
  delete copy.ships;
  delete copy.lang;
  return copy;
}
