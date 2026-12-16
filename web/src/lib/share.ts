// Layouts teilen: als kurzer Text-Code (zum Kopieren in Discord o. Ä.) oder als Datei.
// Der Code ist das Layout als JSON, komprimiert und in Base64url, mit Kennung „SC1:“ vorn.
import type { Layout } from './types';

export const PREFIX = 'SC1:';

async function pipe(data: Uint8Array, stream: CompressionStream | DecompressionStream): Promise<Uint8Array> {
  const out = new Blob([data as BlobPart]).stream().pipeThrough(stream);
  return new Uint8Array(await new Response(out).arrayBuffer());
}

function toBase64Url(bytes: Uint8Array): string {
  let s = '';
  for (const b of bytes) s += String.fromCharCode(b);
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function fromBase64Url(text: string): Uint8Array {
  const b64 = text.replace(/-/g, '+').replace(/_/g, '/');
  const bin = atob(b64 + '='.repeat((4 - (b64.length % 4)) % 4));
  return Uint8Array.from(bin, (c) => c.charCodeAt(0));
}

/** Layout ohne ID (die vergibt der Empfänger) als JSON-Text. */
export function layoutJson(layout: Layout): string {
  const { id: _id, ...rest } = layout;
  return JSON.stringify(rest, null, 2);
}

export async function encodeLayout(layout: Layout): Promise<string> {
  const json = new TextEncoder().encode(JSON.stringify(JSON.parse(layoutJson(layout))));
  return PREFIX + toBase64Url(await pipe(json, new CompressionStream('deflate-raw')));
}

/** Code oder JSON-Text → Layout. Wirft bei ungültiger Eingabe. */
export async function decodeLayout(input: string): Promise<Layout> {
  const text = input.trim();
  let json: string;
  if (text.startsWith('{')) {
    json = text;
  } else {
    const code = text.replace(/\s+/g, '');
    if (!code.startsWith(PREFIX)) throw new Error('kein Code');
    if (code.length > 400_000) throw new Error('zu groß');
    json = new TextDecoder().decode(await pipe(fromBase64Url(code.slice(PREFIX.length)), new DecompressionStream('deflate-raw')));
  }
  const data = JSON.parse(json) as Partial<Layout>;
  if (typeof data !== 'object' || !data || typeof data.name !== 'string' || !Array.isArray(data.pages)) {
    throw new Error('kein Layout');
  }
  return { theme: undefined, description: '', ...data, id: '' } as unknown as Layout;
}

/** Freie ID aus dem Namen, z. B. „Drake Cutlass“ → `drake-cutlass-2`. */
export function idFromName(name: string, taken: string[]): string {
  const base =
    name
      .toLowerCase()
      .normalize('NFKD')
      .replace(/[̀-ͯ]/g, '')
      .replace(/ß/g, 'ss')
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '')
      .slice(0, 48) || 'layout';
  let id = base;
  for (let i = 2; taken.includes(id); i++) id = `${base}-${i}`;
  return id;
}

/** Datei zum Herunterladen anbieten. */
export function download(name: string, text: string) {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

/** In die Zwischenablage; `false`, wenn der Browser es nicht erlaubt. */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}
