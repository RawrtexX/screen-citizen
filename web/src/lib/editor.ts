// Hilfsfunktionen für den Layout-Editor. Ändern immer eine Kopie des Layouts.
import type { Button, Group, Layout, Page } from './types';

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

export function allButtonIds(layout: Layout): string[] {
  return layout.pages.flatMap((p) => p.groups.flatMap((g) => g.buttons.map((b) => b.id)));
}

export function newButton(layout: Layout): Button {
  return {
    id: uniqueId('knopf', allButtonIds(layout)),
    label: 'Neuer Knopf',
    key: 'F1',
    mode: 'tap',
    holdMs: 1000,
    toggle: false,
    span: 1,
  };
}

export function newGroup(): Group {
  return { title: 'Neue Gruppe', buttons: [] };
}

export function newPage(layout: Layout): Page {
  return { id: uniqueId('seite', layout.pages.map((p) => p.id)), title: 'Neue Seite', columns: 4, groups: [newGroup()] };
}

/** Verschiebt ein Element um `delta` Plätze, innerhalb der Grenzen. */
export function move<T>(list: T[], index: number, delta: number): void {
  const to = Math.max(0, Math.min(list.length - 1, index + delta));
  if (to === index) return;
  const [item] = list.splice(index, 1);
  list.splice(to, 0, item);
}

/** Kopie eines Layouts als neues Schiff. */
export function copyLayout(layout: Layout, name: string, takenIds: string[]): Layout {
  const copy: Layout = structuredClone(layout);
  copy.name = name;
  copy.id = uniqueId(slugify(name), takenIds);
  return copy;
}
