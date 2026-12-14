// Laufende Timer, auf dem Gerät gespeichert (überstehen Neuladen und Layoutwechsel).
export interface RunningTimer {
  id: string;
  label: string;
  start: number;
  end: number;
  done?: boolean;
}

const KEY = 'sc-timers';

export function loadTimers(storage: Pick<Storage, 'getItem'> = localStorage): RunningTimer[] {
  try {
    const v = JSON.parse(storage.getItem(KEY) ?? '[]');
    return Array.isArray(v) ? v.filter((t) => typeof t?.end === 'number') : [];
  } catch {
    return [];
  }
}

export function saveTimers(list: RunningTimer[], storage: Pick<Storage, 'setItem'> = localStorage) {
  storage.setItem(KEY, JSON.stringify(list));
}

export function startTimer(list: RunningTimer[], label: string, minutes: number, now = Date.now()): RunningTimer[] {
  const t: RunningTimer = { id: `${now}-${Math.random().toString(36).slice(2, 7)}`, label, start: now, end: now + minutes * 60_000 };
  return [...list, t].sort((a, b) => a.end - b.end);
}

/** „1:02:03“ bzw. „4:05“. */
export function formatRemaining(ms: number): string {
  const s = Math.max(0, Math.ceil(ms / 1000));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const pad = (n: number) => String(n).padStart(2, '0');
  return h > 0 ? `${h}:${pad(m)}:${pad(sec)}` : `${m}:${pad(sec)}`;
}

/** Timer, die gerade abgelaufen sind (und noch nicht gemeldet wurden). */
export function newlyDone(list: RunningTimer[], now = Date.now()): RunningTimer[] {
  return list.filter((t) => !t.done && t.end <= now);
}

/** „90“ → 90, „1:30“ → 90, „2h“ → 120, „45m“ → 45. */
export function parseMinutes(text: string): number | null {
  const s = text.trim().toLowerCase().replace(',', '.');
  let m: RegExpMatchArray | null;
  if ((m = s.match(/^(\d+):(\d{1,2})$/))) return +m[1] * 60 + +m[2];
  if ((m = s.match(/^(\d+(?:\.\d+)?)\s*h$/))) return Math.round(+m[1] * 60);
  if ((m = s.match(/^(\d+(?:\.\d+)?)\s*(m|min)?$/))) return Math.round(+m[1]);
  return null;
}
