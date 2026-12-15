// Spielgeschehen aus der Game.log: Schiff auflösen, Ereignisse beschriften, Zeiten formatieren.
import { shipData, type ShipPower } from './ships';
import type { GameEvent, GameShip } from './types';
import { t, type Key } from './i18n.svelte';

/**
 * Schiff zum Namen aus dem Funkkanal, z. B. „RSI Constellation Mk V Centaurus“ →
 * `RSI_Constellation_Mk5_Centaurus`. Der Kanal hat den Hersteller vorn, die Schiffsdaten nicht.
 */
export function shipByChannelName(name: string | null | undefined): ShipPower | undefined {
  if (!name) return undefined;
  const n = name.trim().toLowerCase();
  let best: ShipPower | undefined;
  for (const s of shipData.ships) {
    const sn = s.name.toLowerCase();
    if (n !== sn && !n.endsWith(` ${sn}`)) continue;
    // Längster passender Name gewinnt („Mk V Centaurus“ vor „Centaurus“), bei Gleichstand
    // der kürzeste Klassenname (Grundmodell statt Ausstellungsstück).
    if (!best || sn.length > best.name.length || (sn.length === best.name.length && s.class.length < best.class.length)) best = s;
  }
  return best;
}

/** Klassenname des aktuellen Schiffs: aus dem Log, sonst über den Namen. */
export function shipClassOf(ship: GameShip | null | undefined): string | null {
  if (!ship) return null;
  return ship.class ?? shipByChannelName(ship.name)?.class ?? null;
}

/** Symbol (Name in Icon.svelte bzw. Emoji-freies Kürzel) und Farbe je Ereignisart. */
export const EVENT_STYLE: Record<string, { icon: string; tone: 'good' | 'bad' | 'info' | 'warn' }> = {
  board: { icon: 'ship', tone: 'info' },
  leave: { icon: 'ship', tone: 'info' },
  seat: { icon: 'ship', tone: 'good' },
  unseat: { icon: 'ship', tone: 'info' },
  shipLost: { icon: 'shields', tone: 'bad' },
  shipKill: { icon: 'weapons', tone: 'good' },
  death: { icon: 'lifesupport', tone: 'bad' },
  kill: { icon: 'weapons', tone: 'good' },
  medbed: { icon: 'lifesupport', tone: 'good' },
  armisticeIn: { icon: 'shields', tone: 'good' },
  armisticeOut: { icon: 'shields', tone: 'warn' },
  monitoredIn: { icon: 'radar', tone: 'info' },
  monitoredOut: { icon: 'radar', tone: 'warn' },
  jurisdiction: { icon: 'radar', tone: 'info' },
  contractAccepted: { icon: 'check', tone: 'info' },
  contractComplete: { icon: 'check', tone: 'good' },
  contractFailed: { icon: 'check', tone: 'bad' },
  objectiveNew: { icon: 'notes', tone: 'info' },
  objectiveComplete: { icon: 'check', tone: 'good' },
  quantumTarget: { icon: 'quantum', tone: 'info' },
  quantumArrived: { icon: 'quantum', tone: 'good' },
  server: { icon: 'connect', tone: 'info' },
};

/** Schiffsklasse oder Kanalname lesbar machen. */
function shipName(detail: string): string {
  const cls = detail.replace(/\s*\(.*\)$/, '');
  const known = shipData.ships.find((s) => s.class.toLowerCase() === cls.toLowerCase());
  if (known) return known.name;
  // KI-Schiffe: `MISC_Razor_LX_PU_AI_CRIM` → „Razor LX“
  const base = cls.replace(/_PU_AI.*$|_AI_.*$/, '');
  const hit = shipData.ships.find((s) => s.class.toLowerCase() === base.toLowerCase());
  return hit?.name ?? base.replace(/^[A-Z]{3,4}_/, '').replace(/_/g, ' ');
}

/** Ziel einer Quantum-Reise lesbar machen (`rs_ext_cru-leo1` → `CRU-LEO1`). */
export function placeName(code: string): string {
  if (!code) return '';
  const c = code.replace(/^LOC_/i, '').replace(/^rs_ext_/i, '');
  if (/^orbtl_|_occu_/i.test(c)) return t('evOrbitalPoint');
  return c.replace(/_/g, ' ').toUpperCase();
}

/** Text zu einem Ereignis in der eingestellten Sprache. */
export function eventText(e: GameEvent): string {
  const key = `ev_${e.kind}` as Key;
  let detail = e.detail;
  if (['seat', 'unseat', 'shipKill', 'shipLost'].includes(e.kind)) detail = shipName(e.detail);
  if (e.kind === 'quantumTarget' || e.kind === 'quantumArrived') detail = placeName(e.detail);
  if (e.kind === 'board' || e.kind === 'leave') detail = shipByChannelName(e.detail)?.name ?? e.detail;
  try {
    const text = t(key, { detail });
    if (text) return text;
  } catch {
    /* unbekannte Art */
  }
  return detail || e.kind;
}

/** „vor 5 Min.“ / „5 min ago“ */
export function ago(iso: string, now = Date.now()): string {
  const ms = now - Date.parse(iso);
  if (!isFinite(ms)) return '';
  const min = Math.floor(ms / 60000);
  if (min < 1) return t('agoNow');
  if (min < 60) return t('agoMin', { n: String(min) });
  const h = Math.floor(min / 60);
  if (h < 24) return t('agoHour', { n: String(h) });
  return t('agoDay', { n: String(Math.floor(h / 24)) });
}

/** Spielzeit seit `iso`: „1:23 h“ bzw. „12 min“. */
export function duration(iso: string | null, now = Date.now()): string {
  if (!iso) return '–';
  const min = Math.max(0, Math.floor((now - Date.parse(iso)) / 60000));
  if (!isFinite(min)) return '–';
  if (min < 60) return `${min} min`;
  return `${Math.floor(min / 60)}:${String(min % 60).padStart(2, '0')} h`;
}

/** Ist das Ereignis „frisch“ (in den letzten Sekunden)? Dann darf es eine Meldung zeigen. */
export function isFresh(e: GameEvent, now = Date.now(), withinMs = 15000): boolean {
  const ts = Date.parse(e.time);
  return isFinite(ts) && now - ts < withinMs;
}
