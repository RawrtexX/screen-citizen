// Einstellungen dieses Geräts (Tablet, Handy, PC-Fenster). Bleiben im Browser gespeichert.

export interface Prefs {
  vibrate: boolean;
  sound: boolean;
  wakeLock: boolean;
  autoLayout: boolean;
  autoReset: boolean;
  /** Helligkeit 30–100 %. */
  brightness: number;
  night: boolean;
  /** Nur Knöpfe zeigen, Werkzeuge (Handel, Mining, Timer …) auf diesem Gerät ausblenden. */
  buttonsOnly: boolean;
  /** Am Handy die klassische Ansicht (mit Energie und Werkzeugen) statt der Handy-Oberfläche. */
  phoneClassic: boolean;
  /** Knopfgröße auf diesem Gerät. */
  buttonSize: 'small' | 'medium' | 'large';
}

const KEY = 'sc-prefs';

export const DEFAULT_PREFS: Prefs = {
  vibrate: true,
  sound: false,
  wakeLock: true,
  autoLayout: true,
  autoReset: true,
  brightness: 100,
  night: false,
  buttonsOnly: false,
  phoneClassic: false,
  buttonSize: 'medium',
};

export function parsePrefs(raw: string | null): Prefs {
  try {
    const p = JSON.parse(raw ?? '{}') as Partial<Prefs>;
    const out = { ...DEFAULT_PREFS };
    for (const k of Object.keys(DEFAULT_PREFS) as (keyof Prefs)[]) {
      if (typeof p[k] === typeof DEFAULT_PREFS[k]) (out as Record<string, unknown>)[k] = p[k];
    }
    out.brightness = Math.max(30, Math.min(100, Math.round(out.brightness)));
    if (!['small', 'medium', 'large'].includes(out.buttonSize)) out.buttonSize = 'medium';
    return out;
  } catch {
    return { ...DEFAULT_PREFS };
  }
}

export const prefs = $state<Prefs>(parsePrefs(typeof localStorage === 'undefined' ? null : localStorage.getItem(KEY)));

export function savePrefs() {
  localStorage.setItem(KEY, JSON.stringify(prefs));
}

/** Abdunkeln: Deckkraft einer schwarzen Ebene über allem (0 = aus). */
export function dimOpacity(p: Pick<Prefs, 'brightness'>): number {
  return Math.round((1 - p.brightness / 100) * 100) / 100;
}

// ---------------------------------------------------------------------------------------
// Rückmeldung beim Tippen
// ---------------------------------------------------------------------------------------

let audio: AudioContext | null = null;

/** Kurzes, leises Klicken. */
function click() {
  try {
    audio ??= new AudioContext();
    const now = audio.currentTime;
    const osc = audio.createOscillator();
    const gain = audio.createGain();
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(1800, now);
    osc.frequency.exponentialRampToValueAtTime(600, now + 0.03);
    gain.gain.setValueAtTime(0.12, now);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.05);
    osc.connect(gain).connect(audio.destination);
    osc.start(now);
    osc.stop(now + 0.06);
  } catch {
    /* kein Ton möglich */
  }
}

/** Rückmeldung für einen Knopfdruck, je nach Einstellung. */
export function feedback(strong = false) {
  if (prefs.vibrate && 'vibrate' in navigator) navigator.vibrate(strong ? [12, 40, 12] : 12);
  if (prefs.sound) click();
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
