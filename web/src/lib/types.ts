// Spiegelt das Layout-Format aus crates/sc-core/src/layout.rs.

export type PressMode = 'tap' | 'hold' | 'long';

export interface Theme {
  background: string;
  surface: string;
  accent: string;
  text: string;
  radius: number;
  font: string;
  /** MFD-Farbthema: `auto` (nach Schiff), ein Hersteller (z. B. `drake`) oder leer für eigene Farben. */
  mfd?: string;
}

export interface Button {
  id: string;
  label: string;
  key: string;
  mode: PressMode;
  holdMs: number;
  toggle: boolean;
  color?: string;
  span: number;
  rows: number;
  col?: number;
  row?: number;
  /** Symbol (z. B. Emoji), höchstens 8 Zeichen. */
  icon?: string;
  /** Aktion im Spiel, z. B. v_toggle_landing_system. */
  action?: string;
  /** Makro: weitere Tasten nach `key`, der Reihe nach. */
  then?: MacroStep[];
  /** Anzeige statt Knopf: zeigt Werte aus dem Spiel und löst nichts aus. */
  show?: Show;
  /** Aktion ohne Taste: geht nur direkt über das verbundene Spiel, `key` ist nur ein Platzhalter. */
  direct?: boolean;
}

export type Show = 'shields' | 'hull' | 'fuel' | 'quantum' | 'warnings' | 'contract' | 'flight' | 'countermeasures' | 'vitals' | 'place';
export type WarningName = 'power' | 'weapons' | 'thrusters' | 'shields' | 'coolers' | 'quantum' | 'radar' | 'proximity' | 'hit' | 'missile';

/** Messwerte aus der offiziellen Schnittstelle (crates/sc-telemetry/src/readings.rs), Füllstände in Prozent. */
export interface Readings {
  /** `faces`: vorn, hinten, links, rechts; je nach Schiff 1, 2 oder 4 Werte. */
  shields: { level: number; faces: number[] } | null;
  hull: number | null;
  hydrogen: number | null;
  quantumFuel: number | null;
  quantum: {
    state: 'off' | 'ready' | 'aligning' | 'traveling' | 'cooldown';
    spool: number;
    calibration: number;
    destination: string | null;
    etaSeconds: number | null;
  } | null;
  warnings: Partial<Record<WarningName, 'ok' | 'off' | 'minor' | 'major'>>;
  /** Hat die Systemgruppe Strom? Schlüssel wie `PowerComponent.icon`. */
  power: Record<string, boolean>;
  contract: { title: string; objective: string | null; done: number; total: number; endsAtMs: number | null } | null;
  /** Meter pro Sekunde und Meter; Boost in Prozent. */
  flight: { speed: number; altitude: number | null; boost: number | null; mode: 'nav' | 'scm' | 'stealth' | null } | null;
  countermeasures: { decoys: number; noise: number } | null;
  /** In Prozent, bei Essen und Trinken heißt 100 satt. */
  vitals: { health: number | null; oxygen: number | null; food: number | null; drink: number | null } | null;
  place: { name: string | null; within: string | null; armistice: boolean; crimeStat: number } | null;
}

/** Warum ein Knopfdruck nichts bewirkt hat. */
export type Refusal = 'notNow' | 'unclear' | 'needsGame';

export interface MacroStep {
  /** Pause vor diesem Schritt (ms). */
  delayMs: number;
  key: string;
  /** Haltezeit; ohne Angabe ein kurzer Tipp. */
  holdMs?: number;
  action?: string;
  label?: string;
}

export interface PowerComponent {
  id: string;
  label: string;
  icon: string;
  max: number;
  start: number;
  up?: string;
  down?: string;
  upAction?: string;
  downAction?: string;
}

export interface PowerModule {
  id: string;
  total: number;
  reset?: string;
  /** Gesamt und Maxima vom erkannten Schiff übernehmen. */
  auto?: boolean;
  resetAction?: string;
  components: PowerComponent[];
}

export interface TimerPreset {
  label: string;
  minutes: number;
}

export interface Group {
  title: string;
  buttons: Button[];
  power?: PowerModule;
}

export interface Page {
  id: string;
  title: string;
  columns: number;
  groups: Group[];
}

/** Eigene Handy-Oberfläche: freies Raster im Format 16:9, ohne Gruppen. */
export interface PhonePage {
  id: string;
  title: string;
  /** Seite für unterwegs zu Fuß: steht vor den Schiffsseiten, das Handy springt beim Aussteigen hierher. */
  foot?: boolean;
  buttons: Button[];
}

export interface PhoneLayout {
  /** Spalten (8–24); die Zeilen folgen aus 16:9 (quadratische Felder). */
  columns: number;
  pages: PhonePage[];
}

/** `none`: bewusst keine (sonst gilt bei mitgelieferten Vorlagen deren Betriebsart). */
export type LayoutMode = 'none' | 'mining' | 'salvage' | 'scan';

export interface Layout {
  id: string;
  name: string;
  description: string;
  theme: Theme;
  /** Schiffe (Klassennamen), bei denen das Panel automatisch zu diesem Layout wechselt. */
  ships?: string[];
  lang?: string;
  /** Layout für unterwegs zu Fuß: Verlässt man das Schiff, wechselt das Panel hierher. */
  onFoot?: boolean;
  /** Betriebsart, bei der automatisch zu diesem Layout gewechselt wird. */
  mode?: LayoutMode;
  pages: Page[];
  phone?: PhoneLayout;
}

export interface LayoutSummary {
  id: string;
  name: string;
  description: string;
  ships: string[];
  lang?: string | null;
  onFoot?: boolean;
  mode?: LayoutMode | null;
}

export interface LayoutList {
  layouts: LayoutSummary[];
  /** Layout, das alle Geräte gerade zeigen. */
  active?: string | null;
  errors: { file: string; message: string }[];
}

export interface Info {
  version: string;
  backend: string;
  lanUrl: string | null;
  tlsFingerprint: string | null;
  caFingerprint: string | null;
  layoutsDir: string;
  /** Adresse für ein Stream-Overlay (nur auf dem PC, nur lesen). */
  overlayUrl: string;
}

/** Spielgeschehen aus der Game.log (crates/sc-server/src/gamelog.rs). */
export interface GameShip {
  class: string | null;
  name: string | null;
  pilot: boolean;
}

export interface GameEvent {
  time: string;
  kind: string;
  detail: string;
}

export interface GameSession {
  started: string | null;
  deaths: number;
  kills: number;
  shipsDestroyed: number;
  shipsLost: number;
  contractsDone: number;
  contractsFailed: number;
  jumps: number;
}

export interface GameState {
  logPath: string | null;
  player: string | null;
  server: string | null;
  ship: GameShip | null;
  armistice: boolean;
  monitored: boolean | null;
  jurisdiction: string | null;
  quantum: string | null;
  session: GameSession;
  events: GameEvent[];
}

export interface GameStatus {
  mode: 'auto' | 'file' | 'off';
  folder: string | null;
  channels: string[];
  logPath: string | null;
  actionmaps: string | null;
}

/** Verbindung zur offiziellen Schnittstelle des Spiels (crates/sc-server/src/sdk.rs). */
export interface SdkStatus {
  status: 'off' | 'connecting' | 'offline' | 'notReady' | 'rejected' | 'incompatible' | 'connected' | 'stale';
  /** Eine Passphrase ist hinterlegt. */
  configured: boolean;
  inGame: boolean;
  ship: { name: string; class: string } | null;
  actions: number;
  /** Das Spiel nimmt gerade keine Aktionen an, Tasten springen ein. */
  actionsBlocked: boolean;
}

/** Echter Zustand aus der offiziellen Schnittstelle. Ohne Verbindung ist `live` falsch und alles leer. */
export interface SdkLive {
  live: boolean;
  /** Das Spiel schickt gerade nichts Neues, die Werte sind alt. */
  stale: boolean;
  /** Schiff, das man gerade steuert. */
  ship: { name: string; class: string } | null;
  mode: Exclude<LayoutMode, 'none'> | null;
  /** Schalterstellungen je Spielaktion. Was das Spiel nicht meldet, fehlt. */
  switches: Record<string, boolean>;
  readings: Readings;
}

export interface KeybindAction {
  action: string;
  label: string;
  category: string;
  key: string | null;
  input: string | null;
  mode: string;
  custom: boolean;
  /** Hat keine Taste, das verbundene Spiel nimmt sie aber direkt an. */
  direct?: boolean;
}

export interface KeybindList {
  source: string | null;
  defaultsVersion: string;
  actions: KeybindAction[];
}

export interface BindingReport {
  changed: [string, string][];
  unchanged: number;
  unbound: string[];
  unknown: string[];
}

export interface ImportResult {
  source: string | null;
  changed: number;
  layouts: { id: string; name: string; lang?: string | null; report: BindingReport }[];
}

/** Ein eigenes Preset: gesicherter Stand eines Layouts. */
export interface PresetSummary {
  id: string;
  name: string;
  layoutId: string;
  layoutName: string;
  /** Sekunden seit 1970. */
  savedAt: number;
}
