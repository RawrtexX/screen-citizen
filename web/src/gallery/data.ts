// Inhalt der Galerie: mitgelieferte Vorlagen (layouts/) und Community-Layouts (gallery/layouts/).
import type { Layout } from '../lib/types';

export interface Entry {
  id: string;
  layout: Layout;
  author: string | null;
  official: boolean;
}

interface CommunityFile {
  author?: string;
  layout: Omit<Layout, 'id'>;
}

const official = import.meta.glob<Omit<Layout, 'id'>>('../../../layouts/*.json', { eager: true, import: 'default' });
const community = import.meta.glob<CommunityFile>('../../../gallery/layouts/*.json', { eager: true, import: 'default' });

const idOf = (path: string) => path.split('/').pop()!.replace(/\.json$/, '');

export function entries(): Entry[] {
  const list: Entry[] = [];
  for (const [path, layout] of Object.entries(official)) {
    list.push({ id: idOf(path), layout: { ...layout, id: idOf(path) } as Layout, author: null, official: true });
  }
  for (const [path, file] of Object.entries(community)) {
    list.push({ id: `c-${idOf(path)}`, layout: { ...file.layout, id: idOf(path) } as Layout, author: file.author ?? null, official: false });
  }
  return list;
}

/** Zahl der Knöpfe und welche Werkzeuge vorkommen. */
export function stats(l: Layout): { buttons: number; pages: number; tools: string[]; macros: number } {
  let buttons = 0;
  let macros = 0;
  const tools = new Set<string>();
  for (const p of l.pages)
    for (const g of p.groups) {
      buttons += g.buttons?.length ?? 0;
      macros += (g.buttons ?? []).filter((b) => b.then?.length).length;
      if (g.power) tools.add('power');
      if (g.widget) tools.add(g.widget.type);
    }
  return { buttons, pages: l.pages.length, tools: [...tools], macros };
}

/** Passt das Layout zur Suche (Name, Beschreibung, Schiffe, Autor)? */
export function matches(e: Entry, query: string, shipNames: (cls: string) => string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  const hay = [e.layout.name, e.layout.description, e.author ?? '', ...(e.layout.ships ?? []).flatMap((s) => [s, shipNames(s)])]
    .join(' ')
    .toLowerCase();
  return q.split(/\s+/).every((w) => hay.includes(w));
}
