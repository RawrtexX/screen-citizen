<script lang="ts">
  import { Api, Connection, resolveToken, themeVars, type ConnectionState } from './lib/api';
  import type { Button, Info, Layout, LayoutSummary, Page } from './lib/types';
  import GridGroup from './lib/GridGroup.svelte';
  import Lazy from './lib/Lazy.svelte';
  import { lazy, preloadLazy } from './lib/lazy';
  import PowerPanel from './lib/PowerPanel.svelte';
  import { lang, t } from './lib/i18n.svelte';
  import { firstFree, phoneColumnsOf, placeAll } from './lib/grid';
  import PhonePanel from './lib/PhonePanel.svelte';
  import DesktopHome from './lib/DesktopHome.svelte';
  import { derivePhone, phoneOf, phoneSlides } from './lib/phone';
  import { view } from './lib/viewport.svelte';
  import { powerTemplate } from './lib/power';
  import TimerWidget from './lib/TimerWidget.svelte';
  import NotesWidget from './lib/NotesWidget.svelte';
  import ChecklistWidget from './lib/ChecklistWidget.svelte';
  import Icon from './lib/Icon.svelte';
  import Logo from './lib/Logo.svelte';
  import type { Widget } from './lib/types';
  import type { KeybindAction } from './lib/types';
  import { applyShip, findShip, sameShip, shipLabel } from './lib/ships';
  import type { PowerModule } from './lib/types';
  import { allIds, copyLayout, move, newButton, newGroup, newPage, uniqueId } from './lib/editor';
  import { MFD_THEMES, effectiveTheme, mfdById, mfdForShip } from './lib/mfd';
  import LogWidget from './lib/LogWidget.svelte';
  import TradeWidget from './lib/TradeWidget.svelte';
  import MiningWidget from './lib/MiningWidget.svelte';
  import LoadoutWidget from './lib/LoadoutWidget.svelte';
  import type { GameState } from './lib/types';
  import { shipClassOf } from './lib/game';
  import { applyWakeLock, dimOpacity, feedback, prefs, savePrefs } from './lib/prefs.svelte';
  import { cargoOf } from './lib/loadouts';

  /** Desktop-App (Tauri-Fenster): nur Editoren und Zusatzfunktionen, gespielt wird am Handy/Tablet. */
  const desktop = (() => {
    const q = new URLSearchParams(location.search).get('app');
    if (q === '1') sessionStorage.setItem('sc-desktop', '1');
    return sessionStorage.getItem('sc-desktop') === '1';
  })();

  const token = resolveToken(location.search, localStorage);
  // Schlüssel nicht sichtbar in der Adresszeile stehen lassen.
  if (location.search.includes('token=')) history.replaceState(null, '', location.pathname);

  const api = token ? new Api(token) : null;

  let info = $state<Info | null>(null);
  let summaries = $state<LayoutSummary[]>([]);
  let fileErrors = $state<{ file: string; message: string }[]>([]);
  let layout = $state<Layout | null>(null);
  let pageId = $state<string | null>(localStorage.getItem('sc-page'));
  let conn = $state<ConnectionState>('connecting');
  let toast = $state<string | null>(null);
  /** Handy-Oberfläche: Seite, Menü (Kopfzeile ausgeklappt) und das Gestaltungsfenster am PC. */
  let phoneIdx = $state(Number(localStorage.getItem('sc-phone-page')) || 0);
  let headerOpen = $state(false);
  let showDesigner = $state(false);
  let showConnect = $state(false);
  let showKeys = $state(false);
  let showWelcome = $state(!localStorage.getItem('sc-welcomed'));
  let showSettings = $state(false);
  let showLibrary = $state(false);
  let showShare = $state(false);
  /** Erhöht sich, wenn Anzeigen (Power, Schalter) zurückgesetzt werden: Module laden neu. */
  let resetCount = $state(0);
  let gameFound = $state<boolean | null>(null);
  function closeWelcome() {
    showWelcome = false;
    localStorage.setItem('sc-welcomed', '1');
  }

  function addWidget(widget: Widget, title: string) {
    if (!page) return;
    page.groups.push({ title, buttons: [], widget });
  }
  let gameActions = $state<KeybindAction[]>([]);
  // Nur Layouts ohne Sprache oder in der eingestellten Sprache anbieten.
  const visibleSummaries = $derived(summaries.filter((s) => !s.lang || s.lang === lang() || s.id === layout?.id));
  /** Optischer An/Aus-Zustand der Toggle-Knöpfe, je Layout. Der echte Zustand im Spiel ist unbekannt. */
  let toggles = $state<Record<string, boolean>>(JSON.parse(localStorage.getItem('sc-toggles') ?? '{}'));

  /** Bearbeitungsmodus: Änderungen an einer Kopie, erst „Speichern“ schreibt sie auf den PC. */
  let draft = $state<Layout | null>(null);
  let selected = $state<{ g: number; b: number } | null>(null);
  let saving = $state(false);
  const shown = $derived(draft ?? layout);
  /** Seiten, die dieses Gerät zeigt („Nur Knöpfe“ blendet reine Werkzeug-Seiten aus). */
  const pages = $derived(
    draft || !prefs.buttonsOnly ? (shown?.pages ?? []) : (shown?.pages ?? []).filter((p) => p.groups.some((g) => !g.widget)),
  );
  const page = $derived(pages.find((p) => p.id === pageId) ?? pages[0] ?? null);
  /** Am Handy (auch quer) die eigene Handy-Oberfläche statt des klassischen Panels. */
  const usePhone = $derived(!desktop && view.phone && !draft && !prefs.phoneClassic && !!layout);
  const phoneLayout = $derived(usePhone && layout ? phoneOf(layout) : null);
  const phoneHeader = $derived(view.phone && !draft);
  /** Energieverteilung für die Handy-Seite 2: das erste Power-Modul des Layouts. */
  const phonePowerGroup = $derived(layout?.pages.flatMap((p) => p.groups).find((g) => g.power));
  const phonePower = $derived(phonePowerGroup?.power ? effectivePower(phonePowerGroup.power) : undefined);
  const phoneSlideList = $derived(phoneLayout ? phoneSlides(phoneLayout.pages, !!phonePower, t('power')) : []);
  $effect(() => {
    if (phoneLayout) localStorage.setItem('sc-phone-page', String(phoneIdx));
  });
  function selectPhonePage(i: number) {
    phoneIdx = i;
    headerOpen = false;
  }
  function phoneToolsToggle() {
    prefs.phoneClassic = !prefs.phoneClassic;
    savePrefs();
    headerOpen = false;
  }

  // Vollbild (Android, Tablets, PC-Browser). Als installierte App ist es ohnehin Vollbild.
  const standalone = matchMedia('(display-mode: fullscreen), (display-mode: standalone)').matches;
  const canFullscreen = !standalone && !!document.fullscreenEnabled;
  let isFullscreen = $state(!!document.fullscreenElement);
  document.addEventListener('fullscreenchange', () => (isFullscreen = !!document.fullscreenElement));
  function toggleFullscreen() {
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
    else document.documentElement.requestFullscreen({ navigationUI: 'hide' }).catch(() => {});
  }

  let toastTimer: ReturnType<typeof setTimeout>;
  function notify(msg: string) {
    toast = msg;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 4000);
  }

  // Spielgeschehen aus der Game.log: Schiff (Klassenname), Ereignisse, Statistik.
  let game = $state<GameState | null>(null);
  const shipClass = $derived(shipClassOf(game?.ship));
  const detected = $derived(findShip(shipClass));
  /** Zuletzt gesehenes Ereignis, damit nur neue Ereignisse etwas auslösen. */
  let lastEvent: string | null = null;
  let contextApplied = false;

  const eventKey = (e: { time: string; kind: string; detail: string }) => `${e.time}|${e.kind}|${e.detail}`;

  function onGame(g: GameState) {
    const first = game === null;
    const prevCls = shipClassOf(game?.ship);
    const wasAboard = !!game?.ship;
    game = g;
    if (g.logPath) gameFound = true;
    const cls = shipClassOf(g.ship);

    // Neue Ereignisse seit dem letzten Stand (neueste zuerst).
    const fresh: string[] = [];
    for (const e of g.events) {
      if (eventKey(e) === lastEvent) break;
      fresh.push(e.kind);
    }
    lastEvent = g.events[0] ? eventKey(g.events[0]) : null;
    if (first) return applyContext();

    // Tod oder Schiff verloren: neues Schiff kommt mit Grundeinstellungen.
    if (prefs.autoReset && fresh.some((k) => k === 'death' || k === 'shipLost')) {
      resetAll();
      notify(t('autoResetDone'));
    }
    if (cls && cls !== prevCls) {
      notify(t('shipDetected', { ship: shipLabel(cls) }));
      switchForShip(cls);
    } else if (!g.ship && wasAboard) {
      switchToFoot();
    }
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
  function switchForShip(cls: string) {
    autoSelect(preferred().find((s) => s.ships?.some((c) => sameShip(cls, c)))?.id);
  }
  function switchToFoot() {
    autoSelect(preferred().find((s) => s.onFoot)?.id);
  }
  /** Nach dem Laden: Layout passend zum aktuellen Stand im Spiel. */
  function applyContext() {
    if (!game || !summaries.length || contextApplied) return;
    if (shipClass) switchForShip(shipClass);
    contextApplied = true;
  }

  /** Power-Modul mit den Werten des erkannten (oder im Layout eingetragenen) Schiffs. */
  function effectivePower(m: PowerModule): PowerModule {
    if (!m.auto) return m;
    const ship = detected ?? findShip(shown?.ships?.[0]);
    return ship ? applyShip(m, ship) : m;
  }

  function addLayoutShip(cls: string) {
    if (!draft) return;
    draft.ships ??= [];
    if (!draft.ships.includes(cls)) draft.ships.push(cls);
  }

  /** Zuletzt gemeldeter Stand der Layouts auf dem PC; ändert er sich, wird neu geladen. */
  let layoutsRev: number | null = null;
  let activeId: string | null = null;
  let followPending = $state(false);
  function onLayouts(rev: number, active: string | null) {
    activeId = active;
    const changed = layoutsRev !== null && rev !== layoutsRev;
    layoutsRev = rev;
    if (!changed) return;
    // Beim Bearbeiten nichts überschreiben; nach dem Speichern oder Verwerfen wird nachgeholt.
    if (draft) followPending = true;
    else loadLayouts(true);
  }

  $effect(() => {
    if (!draft && followPending) {
      followPending = false;
      loadLayouts(true);
    }
  });

  const connection = token ? new Connection(token, (s) => (conn = s), notify, onGame, onLayouts) : null;

  /** `follow`: dem PC folgen (aktives Layout), sonst bei dem bleiben, was gerade gezeigt wird. */
  async function loadLayouts(follow = false) {
    if (!api) return;
    try {
      const list = await api.layouts();
      summaries = list.layouts;
      fileErrors = list.errors;
      activeId = list.active ?? null;
      // Beim Start und bei Änderungen zählt das gemeinsame Layout des PCs, nicht die Erinnerung dieses Geräts.
      const wanted = follow || !layout ? (list.active ?? layout?.id ?? localStorage.getItem('sc-layout')) : layout.id;
      const preferred = lang() === 'en' ? 'standard-en' : 'standard';
      const id = (summaries.find((s) => s.id === wanted) ?? summaries.find((s) => s.id === preferred) ?? summaries.find((s) => s.id === 'standard') ?? summaries[0])?.id;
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

  function selectPage(id: string) {
    pageId = id;
    localStorage.setItem('sc-page', id);
  }

  function press(b: Button) {
    if (!layout || draft) return;
    if (!connection?.send('down', layout.id, b.id)) {
      notify(t('noConnection'));
      return;
    }
    feedback(!!b.then?.length);
    if (b.toggle) {
      const k = `${layout.id}/${b.id}`;
      toggles[k] = !toggles[k];
      localStorage.setItem('sc-toggles', JSON.stringify(toggles));
    }
  }

  function release(b: Button) {
    if (layout && !draft && b.mode === 'hold') connection?.send('up', layout.id, b.id);
  }

  function startEdit() {
    if (!layout) return;
    const d = structuredClone($state.snapshot(layout)) as Layout;
    // Alle Knöpfe bekommen feste Rasterplätze, damit man sie verschieben kann.
    for (const p of d.pages) for (const g of p.groups) placeAll(g.buttons, p.columns);
    draft = d;
    if (api && !gameActions.length) api.keybinds().then((k) => (gameActions = k.actions)).catch(() => {});
  }

  /** Taste für einen Knopf ohne eigene Knopf-Oberfläche (z. B. Power + / −). */
  function sendId(buttonId: string): boolean {
    if (!layout || draft) return false;
    if (!connection?.send('down', layout.id, buttonId)) {
      notify(t('noConnection'));
      return false;
    }
    return true;
  }

  function addPower() {
    if (!draft || !page) return;
    const m = powerTemplate();
    const taken = allIds(draft);
    m.id = uniqueId('power', taken);
    for (const c of m.components) c.id = uniqueId(c.id, [...taken, ...m.components.filter((x) => x !== c).map((x) => x.id)]);
    page.groups.push({ title: t('power'), buttons: [], power: m });
  }

  /** Handy gestalten: eigenes Fenster mit 16:9-Raster und Baukasten (öffnet auch ohne laufende Bearbeitung). */
  function openDesigner() {
    if (!layout) return;
    if (!draft) startEdit();
    if (!draft) return;
    draft.phone ??= derivePhone(draft);
    showDesigner = true;
  }

  function addButtonAt(gi: number, col?: number, row?: number) {
    if (!draft || !page) return;
    const g = page.groups[gi];
    const b = newButton(draft, t('newButton'));
    const pos = col !== undefined && row !== undefined ? { col, row } : firstFree(g.buttons, page.columns);
    b.col = pos.col;
    b.row = pos.row;
    g.buttons.push(b);
    selected = { g: gi, b: g.buttons.length - 1 };
  }

  function cancelEdit() {
    draft = null;
    selected = null;
    showDesigner = false;
  }

  async function saveDraft() {
    if (!api || !draft) return;
    saving = true;
    try {
      const saved = await api.saveLayout(draft.id, $state.snapshot(draft) as Layout);
      await loadLayouts();
      await selectLayout(saved.id);
      draft = null;
      selected = null;
      showDesigner = false;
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
      await loadLayouts();
    } catch (e) {
      notify(`${t('notDeleted')}: ${e instanceof Error ? e.message : e}`);
    }
  }

  function addPage() {
    if (!draft) return;
    const p = newPage(draft, t('newPage'), t('newGroup'));
    draft.pages.push(p);
    selectPage(p.id);
  }

  function removePage() {
    if (!draft || !page || draft.pages.length <= 1) return;
    if (!confirm(t('confirmDeletePage', { name: page.title }))) return;
    draft.pages = draft.pages.filter((p) => p.id !== page!.id);
    selectPage(draft.pages[0].id);
  }

  function resetToggles() {
    if (!layout) return;
    for (const k of Object.keys(toggles)) if (k.startsWith(`${layout.id}/`)) delete toggles[k];
    localStorage.setItem('sc-toggles', JSON.stringify(toggles));
  }

  /** Alle Anzeigen zurück auf Anfang: Schalter und Energieverteilung aller Layouts. */
  function resetAll() {
    for (const k of Object.keys(toggles)) delete toggles[k];
    localStorage.setItem('sc-toggles', JSON.stringify(toggles));
    for (const k of Object.keys(localStorage)) if (k.startsWith('sc-power/')) localStorage.removeItem(k);
    resetCount++;
  }

  // Frachtraum des Schiffs für den Handelsrechner.
  let shipCargo = $state<number | null>(null);
  $effect(() => {
    const cls = shipClass ?? shown?.ships?.[0] ?? null;
    cargoOf(cls).then((c) => (shipCargo = c));
  });

  // Bildschirm anlassen (muss nach dem Zurückkehren zur Seite neu angefordert werden).
  $effect(() => {
    const on = prefs.wakeLock;
    applyWakeLock(on);
    const again = () => applyWakeLock(on);
    document.addEventListener('visibilitychange', again);
    return () => document.removeEventListener('visibilitychange', again);
  });

  $effect(() => {
    if (!api) return;
    api.info().then((i) => (info = i)).catch(() => {});
    api.gameStatus().then((s) => (gameFound = s.mode === 'off' ? null : !!s.logPath)).catch(() => {});
    loadLayouts();
    preloadLazy();
  });

  /** Schiff, nach dem sich das Farbthema richtet: erkannt, sonst das erste im Layout eingetragene. */
  const themeShip = $derived.by(() => {
    const cls = shipClass ?? shown?.ships?.[0];
    return cls ? { cls, maker: findShip(cls)?.maker } : null;
  });
  const theme = $derived(shown ? effectiveTheme(shown.theme, themeShip) : null);
  /** Name des aktiven MFD-Themas für die Anzeige im Editor. */
  const mfdName = $derived.by(() => {
    const m = shown?.theme.mfd;
    if (!m) return null;
    return (m === 'auto' ? mfdForShip(themeShip?.cls, themeShip?.maker) : mfdById(m))?.name ?? null;
  });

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
  {#if headerOpen && phoneHeader}<div class="scrim" role="presentation" onclick={() => (headerOpen = false)}></div>{/if}
  <header class:phonehdr={phoneHeader} class:open={headerOpen}>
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
    {#if desktop && !draft}
      <span class="spacer"></span>
    {:else}
    <nav>
      {#if phoneLayout}
        {#each phoneSlideList as p, i (p.id)}
          <button class="tab" class:current={i === phoneIdx} onclick={() => selectPhonePage(i)}>{p.title}</button>
        {/each}
      {:else}
        {#each pages as p (p.id)}
          <button class="tab" class:current={p.id === page?.id} onclick={() => selectPage(p.id)}>{p.title}</button>
        {/each}
      {/if}
      {#if draft}<button class="tab" onclick={addPage} title={t('addPage')}>＋</button>{/if}
    </nav>
    {/if}
    <div class="tools">
      <span class="ship" class:none={!shipClass} title={shipClass ? t('shipDetected', { ship: shipLabel(shipClass) }) : t('noShip')}>
        <Icon name="ship" size={14} /> <span class="shipname">{shipClass ? (detected?.name ?? shipClass) : '–'}</span>
      </span>
      {#if !draft}
        <button class="icon desk" title={t('phoneDesign')} aria-label={t('phoneDesign')} onclick={openDesigner}><Icon name="phone" size={20} /></button>
        <button class="icon desk" title={t('editLayout')} aria-label={t('editLayout')} onclick={startEdit}><Icon name="edit" size={20} /></button>
        {#if !desktop}<button class="icon optional" title={t('resetDisplay')} aria-label={t('resetDisplay')} onclick={resetToggles}><Icon name="reset" size={20} /></button>{/if}
        <button class="icon desk" title={t('importKeys')} aria-label={t('importKeys')} onclick={() => (showKeys = true)}><Icon name="keyboard" size={20} /></button>
      {/if}
      {#if view.phone && !draft}
        <button class="icon" title={prefs.phoneClassic ? t('phoneBack') : t('phoneTools')} aria-label={prefs.phoneClassic ? t('phoneBack') : t('phoneTools')} onclick={phoneToolsToggle}><Icon name={prefs.phoneClassic ? 'plus' : 'tools'} size={20} /></button>
      {/if}
      {#if canFullscreen && !desktop}
        <button class="icon" title={isFullscreen ? t('fullscreenExit') : t('fullscreen')} aria-label={isFullscreen ? t('fullscreenExit') : t('fullscreen')} onclick={toggleFullscreen}><Icon name={isFullscreen ? 'fullscreen-exit' : 'fullscreen'} size={20} /></button>
      {/if}
      <button class="icon desk" title={t('connectDevice')} aria-label={t('connectDevice')} onclick={() => (showConnect = true)}><Icon name="connect" size={20} /></button>
      <button class="icon" title={t('settings')} aria-label={t('settings')} onclick={() => (showSettings = true)}><Icon name="settings" size={20} /></button>
      <button class="icon optional" title={t('help')} aria-label={t('help')} onclick={() => (showWelcome = true)}><Icon name="help" size={20} /></button>
      <span class="dot {conn}" title={conn === 'online' ? t('connected') : conn === 'connecting' ? t('connecting') : t('disconnected')}></span>
    </div>
  </header>

  {#if fileErrors.length}
    <div class="file-errors">
      {#each fileErrors as err}
        <div><strong>{err.file}</strong>: {err.message}</div>
      {/each}
    </div>
  {/if}

  {#if draft}
    <div class="editbar">
      <div class="fields">
        <label>{t('name')} <input bind:value={draft.name} maxlength="60" /></label>
        <label
          >{t('mfdTheme')}
          <select
            value={draft.theme.mfd ?? ''}
            onchange={(e) => {
              const v = (e.currentTarget as HTMLSelectElement).value;
              draft!.theme.mfd = v || undefined;
            }}
          >
            <option value="auto">{t('mfdAuto')}</option>
            {#each MFD_THEMES as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
            <option value="">{t('mfdCustom')}</option>
          </select>
        </label>
        {#if draft.theme.mfd}
          <span class="swatch" style:--sw={theme?.accent}></span>
          <span class="hint inline">{mfdName ?? t('mfdNoShip')}</span>
        {:else}
          <label>{t('background')} <input type="color" bind:value={draft.theme.background} /></label>
          <label>{t('buttons')} <input type="color" bind:value={draft.theme.surface} /></label>
          <label>{t('accent')} <input type="color" bind:value={draft.theme.accent} /></label>
          <label>{t('text')} <input type="color" bind:value={draft.theme.text} /></label>
        {/if}
        <label>{t('corners')} <input type="range" min="0" max="24" bind:value={draft.theme.radius} /></label>
      </div>
      <div class="fields">
        <span>{t('layoutShips')}:</span>
        {#each draft.ships ?? [] as cls, i (cls)}
          <span class="chip">{findShip(cls)?.name ?? cls} <button onclick={() => draft!.ships!.splice(i, 1)} title="✕">✕</button></span>
        {/each}
        <Lazy load={lazy.shipPicker} onpick={(s: { class: string }) => addLayoutShip(s.class)} current={detected ?? null} label={t('shipAdd')} />
      </div>
      <p class="hint">{t('layoutShipsHint')}</p>
      {#if page}
        <div class="fields">
          <label>{t('page')} <input bind:value={page.title} maxlength="30" /></label>
          <label>{t('columns')} <input type="number" min="1" max="12" bind:value={page.columns} onchange={() => page!.groups.forEach((g) => placeAll(g.buttons, page!.columns))} /></label>
          <button onclick={() => page!.groups.push(newGroup(t('newGroup')))}>{t('addGroup')}</button>
          <button onclick={addPower}>{t('addPower')}</button>
          <button onclick={() => addWidget({ type: 'timer', presets: [{ label: '5 min', minutes: 5 }, { label: '15 min', minutes: 15 }, { label: '1 h', minutes: 60 }] }, t('newTimerGroup'))}>{t('addTimer')}</button>
          <button onclick={() => addWidget({ type: 'notes' }, t('newNotesGroup'))}>{t('addNotes')}</button>
          <button onclick={() => addWidget({ type: 'checklist', items: ['Flight Ready'] }, t('newChecklistGroup'))}>{t('addChecklist')}</button>
          <button onclick={() => addWidget({ type: 'log' }, t('newLogGroup'))}>{t('addLog')}</button>
          <button onclick={() => addWidget({ type: 'loadout' }, t('newLoadoutGroup'))}>{t('addLoadout')}</button>
          <button onclick={() => addWidget({ type: 'trade' }, t('newTradeGroup'))}>{t('addTrade')}</button>
          <button onclick={() => addWidget({ type: 'mining' }, t('newMiningGroup'))}>{t('addMining')}</button>
          <button onclick={removePage} disabled={draft.pages.length <= 1}>{t('deletePage')}</button>
        </div>
      {/if}
      <div class="fields">
        <button class="primary" onclick={openDesigner}><Icon name="phone" size={16} /> {t('phoneDesign')}</button>
        <button onclick={copyAsNewShip}>{t('copyAsShip')}</button>
        <button onclick={() => (showShare = true)}>{t('share')}</button>
        <label class="onfoot"><input type="checkbox" bind:checked={draft.onFoot} /> {t('onFootBadge')}</label>
        <button class="danger" onclick={deleteLayout}>{t('deleteLayout')}</button>
        <span class="spacer"></span>
        <button onclick={cancelEdit}>{t('discard')}</button>
        <button class="primary" onclick={saveDraft} disabled={saving}>{saving ? t('saving') : t('save')}</button>
      </div>
      <p class="hint">{t('dragHint')}</p>
    </div>
  {/if}

  {#if desktop && !draft}
    <DesktopHome
      layoutName={layout?.name ?? ''}
      {game}
      {gameFound}
      shipClass={shipClass ?? layout?.ships?.[0] ?? null}
      {shipCargo}
      onedit={startEdit}
      ondesign={openDesigner}
      onkeys={() => (showKeys = true)}
      onlibrary={() => (showLibrary = true)}
      onconnect={() => (showConnect = true)}
      onsetup={() => (showSettings = true)}
      onnotify={notify}
    />
  {:else if phoneLayout}
    <main class="phonemain">
      <PhonePanel
        phone={phoneLayout}
        bind:index={phoneIdx}
        landscape={view.landscape}
        conn={conn}
        isActive={(b) => !!toggles[`${layout!.id}/${b.id}`]}
        onpress={press}
        onrelease={release}
        onmenu={() => (headerOpen = !headerOpen)}
        ontitle={notify}
        power={phonePower}
        powerKey={phonePowerGroup && layout ? `sc-power/${layout.id}/${phonePowerGroup.power!.id}` : ''}
        {sendId}
      />
    </main>
  {:else}
  <main class:editing={!!draft}>
    {#if page && shown}
      {#each page.groups as group, gi (gi)}
        {#if draft || !(prefs.buttonsOnly && group.widget)}
        <section>
          {#if draft}
            <div class="grouphead">
              <input class="grouptitle" bind:value={group.title} placeholder={t('groupName')} />
              <button onclick={() => move(page!.groups, gi, -1)} title={t('groupUp')} aria-label={t('groupUp')}>▲</button>
              <button onclick={() => move(page!.groups, gi, 1)} title={t('groupDown')} aria-label={t('groupDown')}>▼</button>
              <button class="danger" onclick={() => page!.groups.splice(gi, 1)} title={t('groupDelete')} aria-label={t('groupDelete')}>✕</button>
            </div>
          {:else if group.title}<h2>{group.title}</h2>{/if}
          {#if group.power}
            {#if draft}
              <Lazy load={lazy.powerEditor} module={group.power} takenIds={() => allIds(draft!)} ship={detected ?? findShip(draft.ships?.[0]) ?? null} />
            {:else}
              {#if group.power.auto}
                {@const src = detected ?? findShip(shown.ships?.[0])}
                <p class="autohint">{src ? t('powerAutoActive', { ship: src.name }) : t('noShip')}</p>
              {/if}
              {#key resetCount}
                <PowerPanel module={effectivePower(group.power)} storageKey={`sc-power/${shown.id}/${group.power.id}`} send={sendId} />
              {/key}
            {/if}
          {/if}
          {#if group.widget}
            {#if draft}
              <Lazy load={lazy.widgetEditor} widget={group.widget} />
            {:else if group.widget.type === 'timer'}
              <TimerWidget presets={group.widget.presets} onnotify={notify} />
            {:else if group.widget.type === 'notes'}
              <NotesWidget storageKey={`sc-notes/${shown.id}/${page.id}/${gi}`} />
            {:else if group.widget.type === 'checklist'}
              <ChecklistWidget items={group.widget.items} storageKey={`sc-check/${shown.id}/${page.id}/${gi}`} />
            {:else if group.widget.type === 'log'}
              <LogWidget {game} enabled={gameFound !== null || !!game} onsetup={() => (showSettings = true)} />
            {:else if group.widget.type === 'trade'}
              <TradeWidget storageKey={`sc-trade/${shown.id}/${page.id}/${gi}`} {shipCargo} />
            {:else if group.widget.type === 'mining'}
              <MiningWidget storageKey={`sc-mining/${shown.id}/${page.id}/${gi}`} />
            {:else if group.widget.type === 'loadout'}
              <LoadoutWidget shipClass={shipClass ?? shown.ships?.[0] ?? null} />
            {/if}
          {/if}
          {#if !group.power && !group.widget && (group.buttons.length || draft)}
            <GridGroup
              buttons={group.buttons}
              columns={page.columns}
              phoneColumns={phoneColumnsOf(page)}
              editing={!!draft}
              isActive={(b) => !draft && !!toggles[`${shown.id}/${b.id}`]}
              onpress={press}
              onrelease={release}
              onselect={(bi) => (selected = { g: gi, b: bi })}
              onaddAt={(col, row) => addButtonAt(gi, col, row)}
            />
          {/if}
        </section>
        {/if}
      {/each}
    {/if}
  </main>
  {/if}

  {#if showDesigner && draft}
    <Lazy load={lazy.phoneDesigner} layout={draft} actions={gameActions} {saving} onsave={saveDraft} oncancel={cancelEdit} />
  {/if}

  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
  {#if draft && page && selected && page.groups[selected.g]?.buttons[selected.b]}
    {@const list = page.groups[selected.g].buttons}
    <Lazy load={lazy.buttonEditor}
      button={list[selected.b]}
      actions={gameActions}
      onclose={() => {
        placeAll(list, page!.columns);
        selected = null;
      }}
      ondelete={() => {
        list.splice(selected!.b, 1);
        selected = null;
      }}
      onmove={(d: number) => {
        const to = Math.max(0, Math.min(list.length - 1, selected!.b + d));
        move(list, selected!.b, d);
        selected = { g: selected!.g, b: to };
      }}
    />
  {/if}
  {#if showSettings && api}
    <Lazy load={lazy.settings}
      {api}
      {info}
      oninfo={(i: Info) => (info = i)}
      onclose={() => {
        showSettings = false;
        api.gameStatus().then((s) => (gameFound = s.mode === 'off' ? null : !!s.logPath)).catch(() => {});
      }}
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
  <div class="dim" style:opacity={dimOpacity(prefs)} aria-hidden="true"></div>
  {#if prefs.night}<div class="night" aria-hidden="true"></div>{/if}
  {#if showWelcome}
    <Lazy load={lazy.welcome}
      {gameFound}
      onsettings={() => (showSettings = true)}
      onclose={closeWelcome}
      onconnect={() => (showConnect = true)}
      onkeys={() => (showKeys = true)}
      onedit={startEdit}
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
  {#if showConnect && api}<Lazy load={lazy.connect} {api} {info} onclose={() => (showConnect = false)} />{/if}
{/if}

<style>
  /* ---------- Kopfzeile: Glas-Material mit Haarlinie ---------- */
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 16px;
    padding-top: max(10px, env(safe-area-inset-top));
    flex-wrap: wrap;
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
  /* Segmentierte Steuerung für die Seiten */
  nav {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: 999px;
    background: var(--fill);
    min-width: 0;
    max-width: 100%;
    overflow-x: auto;
    scrollbar-width: none;
    margin-right: auto;
  }
  nav::-webkit-scrollbar {
    display: none;
  }
  .tools {
    margin-left: auto;
  }
  @media (max-width: 1280px) {
    nav {
      order: 3;
      flex-basis: 100%;
      margin-right: 0;
    }
  }
  @media (max-width: 640px) {
    header {
      gap: 8px;
      padding: 8px 10px;
    }
    select {
      max-width: 46vw;
      flex: 1;
    }
    .tools {
      gap: 2px;
    }
    .tools .icon {
      width: 36px;
      height: 36px;
    }
    /* Handy: Bearbeiten, Tastenimport und QR-Code gehören an den PC. */
    .tools .optional,
    .tools .desk,
    .ship .shipname {
      display: none;
    }
  }
  .tab {
    flex: 1 0 auto;
    padding: 7px 18px;
    border-radius: 999px;
    background: transparent;
    color: var(--label-2);
    font-weight: 500;
    white-space: nowrap;
    transition:
      background-color 260ms var(--ease),
      color 200ms var(--ease),
      box-shadow 260ms var(--ease),
      transform 260ms var(--spring);
  }
  @media (hover: hover) {
    .tab:hover:not(.current) {
      background: var(--fill);
      color: var(--text);
    }
  }
  .tab.current {
    background: color-mix(in srgb, var(--surface) 90%, var(--text) 10%);
    color: var(--text);
    font-weight: 600;
    box-shadow:
      0 1px 3px rgb(0 0 0 / 0.35),
      inset 0 0.5px 0 color-mix(in srgb, var(--text) 18%, transparent);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: 4px;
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

  /* ---------- Inhalt: gruppierte Karten ---------- */
  main {
    padding: 20px 16px;
    padding-bottom: max(24px, env(safe-area-inset-bottom));
    display: flex;
    flex-direction: column;
    gap: 26px;
    max-width: 1600px;
    margin: 0 auto;
  }
  /* Handy-Oberfläche: das Raster füllt den ganzen Bildschirm, die Kopfzeile klappt nur auf Wunsch aus. */
  main.phonemain {
    padding: 0;
    gap: 0;
    max-width: none;
    height: 100vh;
    height: 100dvh;
    overflow: hidden;
  }
  header.phonehdr:not(.open) {
    display: none;
  }
  header.phonehdr.open {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 36;
    max-height: 100dvh;
    overflow-y: auto;
    background: color-mix(in srgb, var(--surface) 92%, var(--bg));
    box-shadow: var(--shadow-sheet);
    animation: drop 240ms var(--ease);
  }
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 35;
    background: rgb(0 0 0 / 0.4);
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-12px);
    }
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    animation: rise 420ms var(--ease) both;
  }
  section:nth-child(2) {
    animation-delay: 40ms;
  }
  section:nth-child(3) {
    animation-delay: 80ms;
  }
  section:nth-child(n + 4) {
    animation-delay: 120ms;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  h2 {
    margin: 0 0 2px 4px;
    font-size: 0.75rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--label-2);
    display: flex;
    align-items: center;
    gap: 8px;
  }
  h2::before {
    content: '';
    width: 3px;
    height: 0.9em;
    border-radius: 2px;
    background: var(--accent);
    box-shadow: var(--glow);
  }
  .autohint {
    margin: -4px 0 2px 4px;
    font-size: 0.75rem;
    color: var(--label-3);
  }

  /* ---------- Editor ---------- */
  .editbar {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 14px 16px 0;
    padding: 14px 16px;
    border-radius: var(--r-lg);
    background: var(--card);
    box-shadow: var(--shadow), inset 0 0.5px 0 var(--separator);
    font-size: 0.85rem;
    animation: rise 320ms var(--ease);
  }
  .editbar .fields + .fields {
    padding-top: 10px;
    border-top: 0.5px solid var(--separator);
  }
  .fields {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }
  .fields label {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--label-2);
  }
  .editbar input:not([type='color']):not([type='range']):not([type='checkbox']),
  .grouptitle {
    width: 12em;
    padding: 6px 10px;
  }
  .editbar select {
    max-width: 18em;
    padding-top: 6px;
    padding-bottom: 6px;
    font-weight: 500;
    border-radius: var(--r-sm);
  }
  .editbar label input[type='number'][min] {
    width: 4.5em;
  }
  .editbar button,
  .grouphead button {
    padding: 7px 13px;
  }
  .swatch {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--sw);
    box-shadow: 0 0 10px var(--sw);
  }
  .hint.inline {
    font-size: 0.8rem;
  }
  .spacer {
    flex: 1;
  }
  .grouphead {
    display: flex;
    gap: 6px;
    margin-bottom: 2px;
  }
  .grouptitle {
    flex: 1;
    max-width: 24em;
    font-weight: 600;
  }
  .editbar .hint {
    margin: 0;
    font-size: 0.78rem;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 4px 3px 11px;
    border-radius: 999px;
    background: var(--tint);
    color: var(--accent);
    font-weight: 500;
  }
  .chip button {
    padding: 1px 7px;
    border-radius: 999px;
    background: transparent;
    color: inherit;
  }

  /* ---------- Helligkeit und Nachtmodus: Ebenen über allem, lassen Tipps durch ---------- */
  .dim,
  .night {
    position: fixed;
    inset: 0;
    z-index: 100;
    pointer-events: none;
  }
  .dim {
    background: #000;
    transition: opacity 200ms;
  }
  .night {
    background: #ff2a1a;
    mix-blend-mode: multiply;
  }
  .onfoot {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--label-2);
  }

  /* ---------- Sonstiges ---------- */
  .empty {
    max-width: 480px;
    margin: 15vh auto;
    text-align: center;
  }
  .toast {
    position: fixed;
    bottom: max(24px, env(safe-area-inset-bottom));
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
