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
  /** Aktion im Spiel, z. B. v_toggle_landing_system. */
  action?: string;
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

export type Widget =
  | { type: 'timer'; presets: TimerPreset[] }
  | { type: 'notes' }
  | { type: 'checklist'; items: string[] };

export interface Group {
  title: string;
  buttons: Button[];
  power?: PowerModule;
  widget?: Widget;
}

export interface Page {
  id: string;
  title: string;
  columns: number;
  groups: Group[];
}

export interface Layout {
  id: string;
  name: string;
  description: string;
  theme: Theme;
  /** Schiffe (Klassennamen), bei denen das Panel automatisch zu diesem Layout wechselt. */
  ships?: string[];
  lang?: string;
  pages: Page[];
}

export interface LayoutSummary {
  id: string;
  name: string;
  description: string;
  ships: string[];
  lang?: string | null;
}

export interface LayoutList {
  layouts: LayoutSummary[];
  errors: { file: string; message: string }[];
}

export interface Info {
  version: string;
  backend: string;
  lanUrl: string | null;
  tlsFingerprint: string | null;
  layoutsDir: string;
}

export interface KeybindAction {
  action: string;
  label: string;
  category: string;
  key: string | null;
  input: string | null;
  mode: string;
  custom: boolean;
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
