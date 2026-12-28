import type { GameState, GameStatus, ImportResult, Info, KeybindList, Layout, LayoutList, PresetSummary, Refusal, SdkLive, SdkStatus, Theme } from './types';

export const TOKEN_KEY = 'screen-citizen-token';

/**
 * Liest den Zugangsschlüssel aus der Adresse (vom QR-Code) und merkt ihn sich,
 * damit das Panel auch als Homescreen-App ohne Schlüssel in der Adresse startet.
 */
export function resolveToken(search: string, storage: Pick<Storage, 'getItem' | 'setItem'>): string | null {
  const fromUrl = new URLSearchParams(search).get('token');
  if (fromUrl) {
    storage.setItem(TOKEN_KEY, fromUrl);
    return fromUrl;
  }
  return storage.getItem(TOKEN_KEY);
}

/** CSS-Variablen für ein Farbschema. */
export function themeVars(theme: Theme): string {
  return [
    `--bg:${theme.background}`,
    `--surface:${theme.surface}`,
    `--accent:${theme.accent}`,
    `--text:${theme.text}`,
    `--radius:${theme.radius}px`,
    // Altes Standard-Schriftbild durch die Systemschrift des Panels ersetzen.
    `--font:${!theme.font || theme.font === 'system-ui, sans-serif' ? 'var(--font-ui)' : theme.font}`,
  ].join(';');
}

export class Api {
  constructor(private token: string) {}

  private async get<T>(path: string): Promise<T> {
    // Schlüssel im Header, nicht in der Adresse (taucht so in keinem Verlauf auf).
    const res = await fetch(path, { headers: { 'x-screen-citizen-token': this.token } });
    if (!res.ok) throw new Error(await res.text());
    return res.json() as Promise<T>;
  }

  info() {
    return this.get<Info>('/api/info');
  }
  layouts() {
    return this.get<LayoutList>('/api/layouts');
  }
  layout(id: string) {
    return this.get<Layout>(`/api/layouts/${encodeURIComponent(id)}`);
  }
  keybinds() {
    return this.get<KeybindList>('/api/keybinds');
  }
  /** Tasten aller Layouts an die Belegung im Spiel anpassen. Ohne xml: Datei auf dem PC suchen. */
  async importKeybinds(xml?: string, layout?: string): Promise<ImportResult> {
    const res = await fetch('/api/keybinds/import', {
      method: 'POST',
      headers: { 'x-screen-citizen-token': this.token, 'content-type': 'application/json' },
      body: JSON.stringify({ xml, layout }),
    });
    if (!res.ok) throw new Error(await res.text());
    return res.json() as Promise<ImportResult>;
  }
  /** Neuer Zugangsschlüssel; alle anderen Geräte verlieren den Zugang. */
  async rotateToken(): Promise<string> {
    const res = await fetch('/api/token/rotate', {
      method: 'POST',
      headers: { 'x-screen-citizen-token': this.token },
    });
    if (!res.ok) throw new Error(await res.text());
    return ((await res.json()) as { token: string }).token;
  }
  async saveLayout(id: string, layout: Layout): Promise<Layout> {
    const res = await fetch(`/api/layouts/${encodeURIComponent(id)}`, {
      method: 'PUT',
      headers: { 'x-screen-citizen-token': this.token, 'content-type': 'application/json' },
      body: JSON.stringify({ ...layout, id }),
    });
    if (!res.ok) throw new Error(await res.text());
    return res.json() as Promise<Layout>;
  }
  /** Eigene Presets (gesicherte Layout-Stände). */
  presets() {
    return this.get<PresetSummary[]>('/api/presets');
  }
  preset(id: string) {
    return this.get<Layout>(`/api/presets/${encodeURIComponent(id)}`);
  }
  async createPreset(name: string, layout: Layout): Promise<PresetSummary> {
    const res = await fetch('/api/presets', {
      method: 'POST',
      headers: { 'x-screen-citizen-token': this.token, 'content-type': 'application/json' },
      body: JSON.stringify({ name, layoutId: layout.id, layout }),
    });
    if (!res.ok) throw new Error(await res.text());
    return res.json() as Promise<PresetSummary>;
  }
  async deletePreset(id: string): Promise<void> {
    const res = await fetch(`/api/presets/${encodeURIComponent(id)}`, {
      method: 'DELETE',
      headers: { 'x-screen-citizen-token': this.token },
    });
    if (!res.ok) throw new Error(await res.text());
  }
  /** Dieses Layout auf allen Geräten zeigen (Handy und PC folgen einander). */
  async setActive(id: string): Promise<void> {
    const res = await fetch('/api/active', {
      method: 'PUT',
      headers: { 'x-screen-citizen-token': this.token, 'content-type': 'application/json' },
      body: JSON.stringify({ id }),
    });
    if (!res.ok) throw new Error(await res.text());
  }
  async deleteLayout(id: string): Promise<void> {
    const res = await fetch(`/api/layouts/${encodeURIComponent(id)}`, {
      method: 'DELETE',
      headers: { 'x-screen-citizen-token': this.token },
    });
    if (!res.ok) throw new Error(await res.text());
  }
  /** Wo das Spiel liegt (für Game.log und Tastenimport). */
  gameStatus() {
    return this.get<GameStatus>('/api/game');
  }
  /** Spielordner einstellen; null = wieder automatisch suchen. */
  async setGameFolder(folder: string | null): Promise<GameStatus> {
    const res = await fetch('/api/game', {
      method: 'PUT',
      headers: { 'x-screen-citizen-token': this.token, 'content-type': 'application/json' },
      body: JSON.stringify({ folder }),
    });
    if (!res.ok) throw new Error(await res.text());
    return res.json() as Promise<GameStatus>;
  }
  async scanGame(): Promise<GameStatus> {
    return this.post<GameStatus>('/api/game/scan');
  }
  /** Offizielle Schnittstelle des Spiels (nur am PC). */
  sdkStatus() {
    return this.get<SdkStatus>('/api/sdk');
  }
  /** Aktionen, die das laufende Spiel direkt annimmt. Ohne Verbindung leer. */
  sdkActions() {
    return this.get<{ name: string; category: string }[]>('/api/sdk/actions');
  }
  /** Passphrase aus dem Spiel speichern und verbinden; null = trennen und löschen. */
  async setSdkPassphrase(passphrase: string | null): Promise<SdkStatus> {
    const res = await fetch('/api/sdk', {
      method: 'PUT',
      headers: { 'x-screen-citizen-token': this.token, 'content-type': 'application/json' },
      body: JSON.stringify({ passphrase }),
    });
    if (!res.ok) throw new Error(await res.text());
    return res.json() as Promise<SdkStatus>;
  }
  /** Mitgelieferte Vorlagen (Galerie). */
  templates() {
    return this.get<Layout[]>('/api/templates');
  }
  /** Neuer Link für das Stream-Overlay. */
  async rotateOverlay(): Promise<string> {
    return (await this.post<{ overlayUrl: string }>('/api/overlay/rotate')).overlayUrl;
  }
  private async post<T>(path: string): Promise<T> {
    const res = await fetch(path, { method: 'POST', headers: { 'x-screen-citizen-token': this.token } });
    if (!res.ok) throw new Error(await res.text());
    return res.json() as Promise<T>;
  }
  qrUrl(what?: 'ca') {
    return `/api/qr.svg?token=${encodeURIComponent(this.token)}${what ? `&what=${what}` : ''}`;
  }
}

export type ConnectionState = 'connecting' | 'online' | 'offline';

/** WebSocket mit automatischem Neuverbinden. */
export class Connection {
  private ws: WebSocket | null = null;
  private retry = 0;
  private closed = false;
  private build: string | undefined;

  constructor(
    private token: string,
    private onState: (s: ConnectionState) => void,
    private onError: (msg: string) => void,
    private onGame: (state: GameState) => void = () => {},
    private onLayouts: (rev: number, active: string | null) => void = () => {},
    private onSdk: (live: SdkLive) => void = () => {},
    /** Der PC hat eine neue Fassung der Oberfläche: Diese Seite ist veraltet. */
    private onOutdated: () => void = () => location.reload(),
    private onRefused: (reason: Refusal) => void = () => {},
  ) {
    this.open();
  }

  private open() {
    const proto = location.protocol === 'https:' ? 'wss' : 'ws';
    this.onState('connecting');
    const ws = new WebSocket(`${proto}://${location.host}/ws?token=${encodeURIComponent(this.token)}`);
    ws.onopen = () => {
      this.retry = 0;
      this.onState('online');
    };
    ws.onmessage = (ev) => {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.t === 'error') this.onError(msg.message);
        else if (msg.t === 'game') {
          delete msg.t;
          this.onGame(msg as GameState);
        } else if (msg.t === 'layouts') {
          // Die Seite bleibt offen, während der PC aktualisiert wird, und würde Neues nicht verstehen.
          if (this.build && msg.build !== this.build) this.onOutdated();
          this.build = msg.build;
          this.onLayouts(Number(msg.rev), msg.active ?? null);
        } else if (msg.t === 'sdk') {
          delete msg.t;
          this.onSdk(msg as SdkLive);
        } else if (msg.t === 'refused') {
          this.onRefused(msg.reason);
        }
      } catch {
        /* ignorieren */
      }
    };
    ws.onclose = () => {
      this.ws = null;
      this.onState('offline');
      if (!this.closed) {
        const delay = Math.min(5000, 500 * 2 ** this.retry++);
        setTimeout(() => this.open(), delay);
      }
    };
    this.ws = ws;
  }

  send(t: 'down' | 'up', layout: string, button: string): boolean {
    if (this.ws?.readyState !== WebSocket.OPEN) return false;
    this.ws.send(JSON.stringify({ t, layout, button }));
    return true;
  }

  close() {
    this.closed = true;
    this.ws?.close();
  }
}
