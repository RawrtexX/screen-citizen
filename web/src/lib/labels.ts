// Beschriftungen der mitgelieferten Layouts folgen der Sprache der Oberfläche.
// Die Wörterbücher entstehen beim Bauen aus den Layout-Paaren in layouts/ (gleiche Knopf-IDs
// auf Deutsch und Englisch). Selbst eingetippte Beschriftungen kommen dort nicht vor
// und bleiben unverändert.
import { lang } from './i18n.svelte';

interface Raw {
  lang?: string;
  pages: { title?: string; groups?: { title?: string; buttons?: { id: string; label?: string; then?: { label?: string }[] }[] }[]; buttons?: { id: string; label?: string; then?: { label?: string }[] }[] }[];
}

const files = Object.values(import.meta.glob<Raw>('../../../layouts/*.json', { eager: true, import: 'default' }));

type Dict = Map<string, string | null>;
const toEn: Dict = new Map();
const toDe: Dict = new Map();

function add(dict: Dict, from?: string, to?: string) {
  if (!from || !to || from === to) return;
  const old = dict.get(from);
  // Zwei verschiedene Übersetzungen für dieselbe Quelle: lieber gar nicht übersetzen.
  if (old === undefined) dict.set(from, to);
  else if (old !== to) dict.set(from, null);
}

function pair(de: string | undefined, en: string | undefined) {
  add(toEn, de, en);
  add(toDe, en, de);
}

/** Alle Texte eines Layouts in fester Reihenfolge: Seiten, Gruppen, Knöpfe, Makroschritte. */
function texts(l: Raw): { key: string; text?: string }[] {
  const out: { key: string; text?: string }[] = [];
  for (const p of l.pages) {
    out.push({ key: 'page', text: p.title });
    const groups = p.groups ?? [{ title: undefined, buttons: p.buttons }];
    for (const g of groups) {
      out.push({ key: 'group', text: g.title });
      for (const b of g.buttons ?? []) {
        out.push({ key: `b:${b.id}`, text: b.label });
        for (const s of b.then ?? []) out.push({ key: `s:${b.id}`, text: s.label });
      }
    }
  }
  return out;
}

const de = files.filter((l) => l.lang === 'de');
const en = files.filter((l) => l.lang === 'en');
for (const a of de) {
  const ta = texts(a);
  // Das englische Gegenstück hat dieselbe Folge von Knöpfen und Seiten.
  const b = en.find((e) => {
    const tb = texts(e);
    return tb.length === ta.length && tb.every((x, i) => x.key === ta[i].key);
  });
  if (!b) continue;
  const tb = texts(b);
  ta.forEach((x, i) => pair(x.text, tb[i].text));
}

/** Beschriftung eines mitgelieferten Layouts in der aktuellen Sprache (sonst unverändert). */
export function translate(text: string, to: 'de' | 'en'): string {
  return (to === 'en' ? toEn : toDe).get(text) ?? text;
}

export function tr(text: string): string {
  return translate(text, lang());
}
