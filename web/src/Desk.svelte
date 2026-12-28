<script lang="ts">
  import { withOffered } from './lib/actions';
  // Desktop-App: hier wird gestaltet. Einziger Editor ist der Baukasten für die Oberfläche von
  // Handy und Tablet; dazu kommen die Zusatzfunktionen (Handelsrouten, Mining …).
  import { Api, Connection, resolveToken, themeVars, type ConnectionState } from './lib/api';
  import type { GameState, Info, KeybindAction, Layout, LayoutSummary, SdkLive, SdkStatus } from './lib/types';
  import Lazy from './lib/Lazy.svelte';
  import { lazy, preloadLazy } from './lib/lazy';
  import DesktopHome from './lib/DesktopHome.svelte';
  import Icon from './lib/Icon.svelte';
  import Logo from './lib/Logo.svelte';
  import { lang, t } from './lib/i18n.svelte';
  import { derivePhone } from './lib/phone';
  import { findShip, sameShip, shipLabel } from './lib/ships';
  import { copyLayout } from './lib/editor';
  import { effectiveTheme } from './lib/mfd';
  import { shipClassOf } from './lib/game';
  import { currentShip, layoutForMode } from './lib/live';
  import { prefs } from './lib/prefs.svelte';
  import { cargoOf } from './lib/loadouts';

  const token = resolveToken(location.search, localStorage);
  // Schlüssel nicht sichtbar in der Adresszeile stehen lassen.
  if (location.search.includes('token=')) history.replaceState(null, '', location.pathname);
  const api = token ? new Api(token) : null;

  let info = $state<Info | null>(null);
  let summaries = $state<LayoutSummary[]>([]);
  let fileErrors = $state<{ file: string; message: string }[]>([]);
  let layout = $state<Layout | null>(null);
  let conn = $state<ConnectionState>('connecting');
  let toast = $state<string | null>(null);
  let game = $state<GameState | null>(null);
  let gameFound = $state<boolean | null>(null);
  let gameActions = $state<KeybindAction[]>([]);
  let showConnect = $state(false);
  let showSdk = $state(false);
  let sdk = $state<SdkStatus | null>(null);
  let showKeys = $state(false);
  let showWelcome = $state(!localStorage.getItem('sc-welcomed'));
  let showSettings = $state(false);
  let showLibrary = $state(false);
  let showShare = $state(false);

  /** Gestalten: Änderungen an einer Kopie, erst „Speichern“ schreibt sie auf den PC. */
  let draft = $state<Layout | null>(null);
  let saving = $state(false);

  // Nur Layouts ohne Sprache oder in der eingestellten Sprache anbieten.
  const visibleSummaries = $derived(summaries.filter((s) => !s.lang || s.lang === lang() || s.id === layout?.id));

  function closeWelcome() {
    showWelcome = false;
    localStorage.setItem('sc-welcomed', '1');
  }

  let toastTimer: ReturnType<typeof setTimeout>;
  function notify(msg: string) {
    toast = msg;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 4000);
  }

  // ---------- Spielgeschehen: Schiff erkennen, Layout danach wählen ----------
  let live = $state<SdkLive | null>(null);
  const shipClass = $derived(shipClassOf(currentShip(game, live)));
  const detected = $derived(findShip(shipClass));
  let contextApplied = false;

  function onGame(g: GameState) {
    const first = game === null;
    const prevCls = shipClass;
    game = g;
    if (g.logPath) gameFound = true;
    if (first) return applyContext();
    if (boarded(prevCls)) followGame(true);
    // Beim Aussteigen bleibt das Layout: Das Handy springt selbst zur Zu-Fuß-Seite.
  }
  function onSdk(s: SdkLive) {
    const prevCls = shipClass;
    const prevMode = live?.mode ?? null;
    live = s;
    if (!contextApplied) return applyContext();
    const ship = boarded(prevCls);
    if (ship || s.mode !== prevMode) followGame(ship);
  }
  /** Anderes Schiff als vorher? Dann auch Bescheid sagen. */
  function boarded(prevCls: string | null): boolean {
    if (!shipClass || (prevCls && sameShip(shipClass, prevCls))) return false;
    notify(t('shipDetected', { ship: shipLabel(shipClass) }));
    return true;
  }

  /** Layouts in der eingestellten Sprache zuerst. */
  function preferred() {
    return [...visibleSummaries, ...summaries];
  }
  function autoSelect(id: string | undefined) {
    if (!prefs.autoLayout || !id || draft || id === layout?.id) return;
    const s = summaries.find((x) => x.id === id);
    selectLayout(id);
    if (s && contextApplied) notify(t('autoSwitched', { name: s.name }));
  }
  /** Layout für dieses Schiff; `undefined`, wenn das jetzige bleiben soll. */
  function layoutForShip(cls: string, current: LayoutSummary | undefined): string | undefined {
    const own = preferred().find((s) => s.ships?.some((c) => sameShip(cls, c)))?.id;
    if (own) return own;
    // Kein eigenes Layout für dieses Schiff: vom Layout eines anderen Schiffs oder dem Zu-Fuß-Layout
    // zurück zum Standard.
    if (current && (current.onFoot || current.ships?.length)) return preferred().find((s) => s.id === (lang() === 'en' ? 'standard-en' : 'standard'))?.id ?? preferred().find((s) => !s.onFoot && !s.ships?.length)?.id;
  }
  /** Wegen einer Betriebsart (Mining …) gewechselt: wohin, und wohin danach zurück. */
  let modeSwitch: { from: string | undefined; to: string } | null = null;
  /** Layout nach Schiff und Betriebsart wählen. */
  function followGame(shipChanged: boolean) {
    // Hat der Nutzer inzwischen selbst ein anderes Layout gewählt, gilt seine Wahl.
    if (modeSwitch?.to !== layout?.id) modeSwitch = null;
    let base = modeSwitch ? modeSwitch.from : layout?.id;
    if (shipChanged && shipClass) base = layoutForShip(shipClass, summaries.find((s) => s.id === base)) ?? base;
    const to = layoutForMode(preferred(), live?.mode, shipClass, base);
    if (to && to !== base) {
      modeSwitch = { from: base, to };
      return autoSelect(to);
    }
    // Betriebsart ohne eigenes Layout, z. B. Scannen beim Mining: nichts ändern.
    if (live?.mode && !to && !shipChanged) return;
    modeSwitch = null;
    autoSelect(base);
  }
  /** Nach dem Laden: Layout passend zum aktuellen Stand im Spiel. */
  function applyContext() {
    if (!game || !summaries.length || contextApplied) return;
    if (shipClass || live?.mode) followGame(true);
    contextApplied = true;
  }

  // ---------- Layouts: der PC bestimmt, alle Geräte folgen ----------
  let layoutsRev: number | null = null;
  let activeId: string | null = null;
  let followPending = $state(false);
  function onLayouts(rev: number, active: string | null) {
    activeId = active;
    const changed = layoutsRev !== null && rev !== layoutsRev;
    layoutsRev = rev;
    if (!changed) return;
    // Beim Gestalten nichts überschreiben; danach wird nachgeholt.
    if (draft) followPending = true;
    else loadLayouts(true);
  }
  $effect(() => {
    if (!draft && followPending) {
      followPending = false;
      loadLayouts(true);
    }
  });

  const connection = token ? new Connection(token, (s) => (conn = s), notify, onGame, onLayouts, onSdk, () => {
    // Ungespeichertes nicht verwerfen.
    if (!draft) location.reload();
  }) : null;
  void connection;

  /** `follow`: dem gemeinsamen Layout folgen, sonst bei dem bleiben, was gerade gezeigt wird. */
  async function loadLayouts(follow = false) {
    if (!api) return;
    try {
      const list = await api.layouts();
      summaries = list.layouts;
      fileErrors = list.errors;
      activeId = list.active ?? null;
      const wanted = follow || !layout ? (list.active ?? layout?.id ?? localStorage.getItem('sc-layout')) : layout.id;
      const preferredId = lang() === 'en' ? 'standard-en' : 'standard';
      const id = (summaries.find((s) => s.id === wanted) ?? summaries.find((s) => s.id === preferredId) ?? summaries.find((s) => s.id === 'standard') ?? summaries[0])?.id;
      if (id) await selectLayout(id, false);
      applyContext();
    } catch (e) {
      notify(`${t('layoutsFailed')}: ${e}`);
    }
  }

  async function selectLayout(id: string, share = true) {
    if (!api) return;
    layout = await api.layout(id);
    localStorage.setItem('sc-layout', id);
    // Alle Geräte zeigen dasselbe Layout: der PC merkt sich die Wahl und sagt sie weiter.
    if (share && id !== activeId) {
      activeId = id;
      api.setActive(id).catch(() => {});
    }
  }

  // ---------- Gestalten ----------
  function openDesigner() {
    if (!layout) return;
    const d = structuredClone($state.snapshot(layout)) as Layout;
    d.phone ??= derivePhone(d);
    draft = d;
    // Jedes Mal frisch: Was das Spiel direkt annimmt, hängt davon ab, ob es gerade läuft.
    if (api) Promise.all([api.keybinds(), api.sdkActions().catch(() => [])]).then(([k, offered]) => (gameActions = withOffered(k.actions, offered))).catch(() => {});
  }

  function cancelEdit() {
    draft = null;
  }

  async function saveDraft() {
    if (!api || !draft) return;
    saving = true;
    try {
      const saved = await api.saveLayout(draft.id, $state.snapshot(draft) as Layout);
      await loadLayouts();
      await selectLayout(saved.id);
      draft = null;
      notify(t('saved'));
    } catch (e) {
      notify(`${t('notSaved')}: ${e instanceof Error ? e.message : e}`);
    } finally {
      saving = false;
    }
  }

  function copyAsNewShip() {
    if (!draft) return;
    const name = prompt(t('newShipName'), `${draft.name} (${t('copySuffix')})`);
    if (!name) return;
    draft = copyLayout($state.snapshot(draft) as Layout, name, summaries.map((s) => s.id));
  }

  async function deleteLayout() {
    if (!api || !draft || !summaries.some((s) => s.id === draft!.id)) return;
    if (!confirm(t('confirmDeleteLayout', { name: draft.name }))) return;
    try {
      await api.deleteLayout(draft.id);
      draft = null;
      localStorage.removeItem('sc-layout');
      await loadLayouts(true);
    } catch (e) {
      notify(`${t('notDeleted')}: ${e instanceof Error ? e.message : e}`);
    }
  }

  /** Stand aus einem Preset oder dem Original übernehmen (Kennung und Handy-Ansicht bleiben heil). */
  function restoreDraft(l: Layout) {
    if (!draft) return;
    const next = structuredClone($state.snapshot(l)) as Layout;
    next.id = draft.id;
    next.phone ??= derivePhone(next);
    draft = next;
  }

  /** Das „Zu Fuß“-Layout, dessen Seite das Handy zeigt, wenn das gestaltete Layout keine eigene hat. */
  const footName = $derived(visibleSummaries.find((s) => s.onFoot && s.id !== draft?.id)?.name ?? summaries.find((s) => s.onFoot && s.id !== draft?.id)?.name ?? null);

  // Frachtraum des Schiffs für den Handelsrechner.
  let shipCargo = $state<number | null>(null);
  $effect(() => {
    const cls = shipClass ?? layout?.ships?.[0] ?? null;
    cargoOf(cls).then((c) => (shipCargo = c));
  });

  $effect(() => {
    if (!api) return;
    api.info().then((i) => (info = i)).catch(() => {});
    api.gameStatus().then((s) => (gameFound = s.mode === 'off' ? null : !!s.logPath)).catch(() => {});
    loadLayouts();
    preloadLazy();
  });

  // Stand der offiziellen Schnittstelle, solange das Fenster sichtbar ist.
  $effect(() => {
    if (!api) return;
    const a = api;
    const poll = () => {
      if (!document.hidden) a.sdkStatus().then((s) => (sdk = s)).catch(() => (sdk = null));
    };
    poll();
    const timer = setInterval(poll, 2000);
    return () => clearInterval(timer);
  });

  // Farbthema des gezeigten Layouts.
  const shown = $derived(draft ?? layout);
  const themeShip = $derived.by(() => {
    const cls = shipClass ?? shown?.ships?.[0];
    return cls ? { cls, maker: findShip(cls)?.maker } : null;
  });
  const theme = $derived(shown ? effectiveTheme(shown.theme, themeShip) : null);
  $effect(() => {
    document.documentElement.setAttribute('style', theme ? themeVars(theme) : '');
    document.querySelector('meta[name=theme-color]')?.setAttribute('content', theme?.background ?? '#030609');
  });
</script>

{#if !token}
  <main class="empty">
    <h1>Screen Citizen</h1>
    <p>{t('noToken')}</p>
  </main>
{:else}
  <header>
    <span class="brand" title="Screen Citizen"><Logo size={30} /></span>
    <select
      aria-label={t('shipLayout')}
      disabled={!!draft}
      value={layout?.id}
      onchange={(e) => {
        const el = e.currentTarget as HTMLSelectElement;
        if (el.value === '__add') {
          el.value = layout?.id ?? '';
          showLibrary = true;
        } else selectLayout(el.value);
      }}
    >
      {#each visibleSummaries as s (s.id)}
        <option value={s.id}>{s.name}</option>
      {/each}
      <option value="__add">＋ {t('addLayout')} …</option>
    </select>
    <span class="spacer"></span>
    <span class="ship" class:none={!shipClass} title={shipClass ? t('shipDetected', { ship: shipLabel(shipClass) }) : t('noShip')}>
      <Icon name="ship" size={14} /> <span>{shipClass ? (detected?.name ?? shipClass) : '–'}</span>
    </span>
    <button class="icon" title={t('settings')} aria-label={t('settings')} onclick={() => (showSettings = true)}><Icon name="settings" size={20} /></button>
    <button class="icon" title={t('help')} aria-label={t('help')} onclick={() => (showWelcome = true)}><Icon name="help" size={20} /></button>
    <span class="dot {conn}" title={conn === 'online' ? t('connected') : conn === 'connecting' ? t('connecting') : t('disconnected')}></span>
  </header>

  {#if fileErrors.length}
    <div class="file-errors">
      {#each fileErrors as err}
        <div><strong>{err.file}</strong>: {err.message}</div>
      {/each}
    </div>
  {/if}

  <DesktopHome
    layoutName={layout?.name ?? ''}
    {game}
    {gameFound}
    shipClass={shipClass ?? layout?.ships?.[0] ?? null}
    {shipCargo}
    ondesign={openDesigner}
    onkeys={() => (showKeys = true)}
    onlibrary={() => (showLibrary = true)}
    onconnect={() => (showConnect = true)}
    {sdk}
    onsdk={() => (showSdk = true)}
    onsetup={() => (showSettings = true)}
    onnotify={notify}
  />

  {#if draft && api}
    <Lazy
      load={lazy.phoneDesigner}
      layout={draft}
      actions={gameActions}
      {saving}
      {api}
      {detected}
      canDelete={summaries.some((s) => s.id === draft!.id)}
      onsave={saveDraft}
      oncancel={cancelEdit}
      oncopy={copyAsNewShip}
      onshare={() => (showShare = true)}
      ondelete={deleteLayout}
      onrestore={restoreDraft}
      footName={footName}
    />
  {/if}

  {#if toast}<div class="toast" role="status">{toast}</div>{/if}

  {#if showSettings && api}
    <Lazy load={lazy.settings}
      {api}
      {info}
      onclose={() => {
        showSettings = false;
        api.gameStatus().then((s) => (gameFound = s.mode === 'off' ? null : !!s.logPath)).catch(() => {});
      }}
      oninfo={(i: Info) => (info = i)}
    />
  {/if}
  {#if showLibrary && api}
    <Lazy load={lazy.library}
      {api}
      taken={summaries.map((s) => s.id)}
      onclose={() => (showLibrary = false)}
      onadded={async (id: string, name: string) => {
        showLibrary = false;
        await loadLayouts();
        await selectLayout(id);
        notify(t('importAdded', { name }));
      }}
    />
  {/if}
  {#if showShare && draft}
    <Lazy load={lazy.share} layout={$state.snapshot(draft) as Layout} onclose={() => (showShare = false)} />
  {/if}
  {#if showWelcome}
    <Lazy load={lazy.welcome}
      {gameFound}
      onsettings={() => (showSettings = true)}
      onclose={closeWelcome}
      onconnect={() => (showConnect = true)}
      onkeys={() => (showKeys = true)}
      onedit={openDesigner}
    />
  {/if}
  {#if showKeys && api}
    <Lazy load={lazy.keybinds}
      {api}
      onclose={() => (showKeys = false)}
      ondone={async () => {
        await loadLayouts();
      }}
    />
  {/if}
  {#if showSdk && api}<Lazy load={lazy.sdk} {api} status={sdk} {live} onstatus={(s: SdkStatus) => (sdk = s)} onclose={() => (showSdk = false)} />{/if}
  {#if showConnect && api}<Lazy load={lazy.connect} {api} {info} onclose={() => (showConnect = false)} />{/if}
{/if}

<style>
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 16px;
    position: sticky;
    top: 0;
    z-index: 5;
    background: var(--material);
    -webkit-backdrop-filter: blur(28px) saturate(180%);
    backdrop-filter: blur(28px) saturate(180%);
    box-shadow: 0 0.5px 0 var(--separator);
  }
  select {
    font-weight: 600;
    max-width: 40vw;
    background-color: var(--fill);
    border-radius: 999px;
    padding: 8px 32px 8px 14px;
  }
  .spacer {
    flex: 1;
  }
  .icon {
    width: 40px;
    height: 40px;
    padding: 0;
    border-radius: 50%;
    background: transparent;
    display: grid;
    place-items: center;
    color: var(--label-2);
  }
  @media (hover: hover) {
    .icon:hover:not(:disabled) {
      background: var(--fill);
      color: var(--text);
    }
  }
  .dot {
    width: 8px;
    height: 8px;
    margin: 0 6px 0 4px;
    border-radius: 50%;
    background: var(--label-3);
    transition: background-color 300ms, box-shadow 300ms;
  }
  .dot.online {
    background: var(--green);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--green) 22%, transparent);
  }
  .dot.connecting {
    background: var(--yellow);
    animation: pulse 1.2s ease-in-out infinite;
  }
  .dot.offline {
    background: var(--red);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--red) 22%, transparent);
  }
  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }
  .brand {
    display: grid;
    flex: none;
  }
  .ship {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-right: 6px;
    font-size: 0.8rem;
    font-weight: 600;
    padding: 5px 11px;
    border-radius: 999px;
    background: var(--tint);
    color: var(--accent);
    white-space: nowrap;
    transition: background-color 400ms var(--ease), color 400ms var(--ease);
  }
  .ship.none {
    background: var(--fill);
    color: var(--label-3);
  }
  .empty {
    max-width: 480px;
    margin: 15vh auto;
    text-align: center;
  }
  .toast {
    position: fixed;
    bottom: 24px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 40;
    padding: 11px 20px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--surface) 80%, transparent);
    -webkit-backdrop-filter: blur(30px) saturate(180%);
    backdrop-filter: blur(30px) saturate(180%);
    box-shadow: var(--shadow-sheet);
    font-weight: 500;
    font-size: 0.9rem;
    white-space: nowrap;
    max-width: 92vw;
    overflow: hidden;
    text-overflow: ellipsis;
    animation: toast-in 420ms var(--spring);
  }
  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translate(-50%, 20px) scale(0.92);
    }
  }
  .file-errors {
    margin: 12px 16px 0;
    padding: 10px 14px;
    border-radius: var(--r-sm);
    background: color-mix(in srgb, var(--red) 12%, transparent);
    color: color-mix(in srgb, var(--red) 70%, white);
    font-size: 0.85rem;
  }
</style>
