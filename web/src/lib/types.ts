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
}

export interface Group {
  title: string;
  buttons: Button[];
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
  pages: Page[];
}

export interface LayoutSummary {
  id: string;
  name: string;
  description: string;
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
