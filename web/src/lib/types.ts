// Spiegelt das Layout-Format aus crates/sc-core/src/layout.rs.

export type PressMode = 'tap' | 'hold' | 'long';

export interface Theme {
  background: string;
  surface: string;
  accent: string;
  text: string;
  radius: number;
  font: string;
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
}

export interface PowerComponent {
  id: string;
  label: string;
  icon: string;
  max: number;
  start: number;
  up?: string;
  down?: string;
}

export interface PowerModule {
  id: string;
  total: number;
  reset?: string;
  /** Gesamt und Maxima vom erkannten Schiff übernehmen. */
  auto?: boolean;
  components: PowerComponent[];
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

export interface Layout {
  id: string;
  name: string;
  description: string;
  theme: Theme;
  /** Schiffe (Klassennamen), bei denen das Panel automatisch zu diesem Layout wechselt. */
  ships?: string[];
  pages: Page[];
}

export interface LayoutSummary {
  id: string;
  name: string;
  description: string;
  ships: string[];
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
