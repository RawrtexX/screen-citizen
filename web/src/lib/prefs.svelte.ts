// Einstellungen dieses Geräts (Tablet, Handy, PC-Fenster). Bleiben im Browser gespeichert.

export interface Prefs {
  /** Am PC: Layout passend zum erkannten Schiff automatisch wählen. */
  autoLayout: boolean;
}

const KEY = 'sc-prefs';

export const DEFAULT_PREFS: Prefs = {
  autoLayout: true,
};

export function parsePrefs(raw: string | null): Prefs {
  try {
    const p = JSON.parse(raw ?? '{}') as Partial<Prefs>;
    const out = { ...DEFAULT_PREFS };
    for (const k of Object.keys(DEFAULT_PREFS) as (keyof Prefs)[]) {
      if (typeof p[k] === typeof DEFAULT_PREFS[k]) (out as Record<string, unknown>)[k] = p[k];
    }
    return out;
  } catch {
    return { ...DEFAULT_PREFS };
  }
}

export const prefs = $state<Prefs>(parsePrefs(typeof localStorage === 'undefined' ? null : localStorage.getItem(KEY)));

export function savePrefs() {
  localStorage.setItem(KEY, JSON.stringify(prefs));
}

/** Rückmeldung für einen Knopfdruck: kurzes Vibrieren, wo das Gerät es kann. */
export function feedback(strong = false) {
  if ('vibrate' in navigator) navigator.vibrate(strong ? [12, 40, 12] : 12);
}

// ---------------------------------------------------------------------------------------
// Bildschirm anlassen
// ---------------------------------------------------------------------------------------

let lock: WakeLockSentinel | null = null;

export const wakeLockSupported = typeof navigator !== 'undefined' && 'wakeLock' in navigator;

/** Bildschirm an lassen (oder wieder freigeben). Muss nach dem Zurückkehren zur Seite neu angefordert werden. */
export async function applyWakeLock(on: boolean) {
  if (!wakeLockSupported) return;
  try {
    if (on && document.visibilityState === 'visible' && !lock) {
      lock = await navigator.wakeLock.request('screen');
      lock.addEventListener('release', () => (lock = null));
    } else if (!on && lock) {
      await lock.release();
      lock = null;
    }
  } catch {
    /* z. B. Akku-Sparmodus */
  }
}
