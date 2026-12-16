<script lang="ts">
  import { Api, Connection, resolveToken, themeVars, type ConnectionState } from './lib/api';
  import type { Button, Info, Layout, LayoutSummary } from './lib/types';
  import GridGroup from './lib/GridGroup.svelte';
  import PowerPanel from './lib/PowerPanel.svelte';
  import PowerEditor from './lib/PowerEditor.svelte';
  import { lang, t } from './lib/i18n.svelte';
  import { firstFree, placeAll } from './lib/grid';
  import { powerTemplate } from './lib/power';
  import ConnectDialog from './lib/ConnectDialog.svelte';
  import KeybindDialog from './lib/KeybindDialog.svelte';
  import WelcomeDialog from './lib/WelcomeDialog.svelte';
  import TimerWidget from './lib/TimerWidget.svelte';
  import NotesWidget from './lib/NotesWidget.svelte';
  import ChecklistWidget from './lib/ChecklistWidget.svelte';
  import WidgetEditor from './lib/WidgetEditor.svelte';
  import Icon from './lib/Icon.svelte';
  import Logo from './lib/Logo.svelte';
  import type { Widget } from './lib/types';
  import type { KeybindAction } from './lib/types';
  import ButtonEditor from './lib/ButtonEditor.svelte';
  import ShipPicker from './lib/ShipPicker.svelte';
  import { applyShip, findShip, sameShip, shipLabel } from './lib/ships';
  import type { PowerModule } from './lib/types';
  import { allIds, copyLayout, move, newButton, newGroup, newPage, uniqueId } from './lib/editor';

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
  let showConnect = $state(false);
  let showKeys = $state(false);
  let showWelcome = $state(!localStorage.getItem('sc-welcomed'));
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
  const page = $derived(shown?.pages.find((p) => p.id === pageId) ?? shown?.pages[0] ?? null);

  let toastTimer: ReturnType<typeof setTimeout>;
  function notify(msg: string) {
    toast = msg;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 4000);
  }

  // Schiff aus der Game.log (Klassenname) und die passenden Energiewerte.
  let shipClass = $state<string | null>(null);
  const detected = $derived(findShip(shipClass));

  function onShip(cls: string | null) {
    const changed = cls !== shipClass;
    shipClass = cls;
    if (!cls || !changed) return;
    notify(t('shipDetected', { ship: shipLabel(cls) }));
    // Passendes Layout öffnen, aber nicht mitten im Bearbeiten.
    const match = summaries.find((s) => s.ships?.some((c) => sameShip(cls, c)));
    if (match && !draft && match.id !== layout?.id) selectLayout(match.id);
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

  const connection = token ? new Connection(token, (s) => (conn = s), notify, onShip) : null;

  async function loadLayouts() {
    if (!api) return;
    try {
      const list = await api.layouts();
      summaries = list.layouts;
      fileErrors = list.errors;
      const wanted = layout?.id ?? localStorage.getItem('sc-layout');
      const preferred = lang() === 'en' ? 'standard-en' : 'standard';
      const id = (summaries.find((s) => s.id === wanted) ?? summaries.find((s) => s.id === preferred) ?? summaries.find((s) => s.id === 'standard') ?? summaries[0])?.id;
      if (id) await selectLayout(id);
    } catch (e) {
      notify(`${t('layoutsFailed')}: ${e}`);
    }
  }

  async function selectLayout(id: string) {
    if (!api) return;
    layout = await api.layout(id);
    localStorage.setItem('sc-layout', id);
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

  $effect(() => {
    if (!api) return;
    api.info().then((i) => (info = i)).catch(() => {});
    loadLayouts();
  });

  $effect(() => {
    document.documentElement.setAttribute('style', layout ? themeVars(layout.theme) : '');
    document.querySelector('meta[name=theme-color]')?.setAttribute('content', layout?.theme.background ?? '#071019');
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
      onchange={(e) => selectLayout((e.currentTarget as HTMLSelectElement).value)}
    >
      {#each visibleSummaries as s (s.id)}
        <option value={s.id}>{s.name}</option>
      {/each}
    </select>
    <nav>
      {#each shown?.pages ?? [] as p (p.id)}
        <button class="tab" class:current={p.id === page?.id} onclick={() => selectPage(p.id)}>{p.title}</button>
      {/each}
      {#if draft}<button class="tab" onclick={addPage} title={t('addPage')}>＋</button>{/if}
    </nav>
    <div class="tools">
      <span class="ship" class:none={!shipClass} title={shipClass ? t('shipDetected', { ship: shipLabel(shipClass) }) : t('noShip')}>
        <Icon name="ship" size={14} /> <span class="shipname">{shipClass ? (detected?.name ?? shipClass) : '–'}</span>
      </span>
      {#if !draft}
        <button class="icon" title={t('editLayout')} aria-label={t('editLayout')} onclick={startEdit}><Icon name="edit" size={20} /></button>
        <button class="icon optional" title={t('resetDisplay')} aria-label={t('resetDisplay')} onclick={resetToggles}><Icon name="reset" size={20} /></button>
        <button class="icon" title={t('importKeys')} aria-label={t('importKeys')} onclick={() => (showKeys = true)}><Icon name="keyboard" size={20} /></button>
      {/if}
      <button class="icon" title={t('connectDevice')} aria-label={t('connectDevice')} onclick={() => (showConnect = true)}><Icon name="connect" size={20} /></button>
      <button class="icon" title={t('help')} aria-label={t('help')} onclick={() => (showWelcome = true)}><Icon name="help" size={20} /></button>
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
        <label>{t('background')} <input type="color" bind:value={draft.theme.background} /></label>
        <label>{t('buttons')} <input type="color" bind:value={draft.theme.surface} /></label>
        <label>{t('accent')} <input type="color" bind:value={draft.theme.accent} /></label>
        <label>{t('text')} <input type="color" bind:value={draft.theme.text} /></label>
        <label>{t('corners')} <input type="range" min="0" max="24" bind:value={draft.theme.radius} /></label>
      </div>
      <div class="fields">
        <span>{t('layoutShips')}:</span>
        {#each draft.ships ?? [] as cls, i (cls)}
          <span class="chip">{findShip(cls)?.name ?? cls} <button onclick={() => draft!.ships!.splice(i, 1)} title="✕">✕</button></span>
        {/each}
        <ShipPicker onpick={(s) => addLayoutShip(s.class)} current={detected ?? null} label={t('shipAdd')} />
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
          <button onclick={removePage} disabled={draft.pages.length <= 1}>{t('deletePage')}</button>
        </div>
      {/if}
      <div class="fields">
        <button onclick={copyAsNewShip}>{t('copyAsShip')}</button>
        <button class="danger" onclick={deleteLayout}>{t('deleteLayout')}</button>
        <span class="spacer"></span>
        <button onclick={cancelEdit}>{t('discard')}</button>
        <button class="primary" onclick={saveDraft} disabled={saving}>{saving ? t('saving') : t('save')}</button>
      </div>
      <p class="hint">{t('dragHint')}</p>
    </div>
  {/if}

  <main class:editing={!!draft}>
    {#if page && shown}
      {#each page.groups as group, gi (gi)}
        <section>
          {#if draft}
            <div class="grouphead">
              <input class="grouptitle" bind:value={group.title} placeholder={t('groupName')} />
              <button onclick={() => move(page!.groups, gi, -1)} title={t('groupUp')}>▲</button>
              <button onclick={() => move(page!.groups, gi, 1)} title={t('groupDown')}>▼</button>
              <button class="danger" onclick={() => page!.groups.splice(gi, 1)} title={t('groupDelete')}>✕</button>
            </div>
          {:else if group.title}<h2>{group.title}</h2>{/if}
          {#if group.power}
            {#if draft}
              <PowerEditor module={group.power} takenIds={() => allIds(draft!)} ship={detected ?? findShip(draft.ships?.[0]) ?? null} />
            {:else}
              {#if group.power.auto}
                {@const src = detected ?? findShip(shown.ships?.[0])}
                <p class="autohint">{src ? t('powerAutoActive', { ship: src.name }) : t('noShip')}</p>
              {/if}
              <PowerPanel module={effectivePower(group.power)} storageKey={`sc-power/${shown.id}/${group.power.id}`} send={sendId} />
            {/if}
          {/if}
          {#if group.widget}
            {#if draft}
              <WidgetEditor widget={group.widget} />
            {:else if group.widget.type === 'timer'}
              <TimerWidget presets={group.widget.presets} onnotify={notify} />
            {:else if group.widget.type === 'notes'}
              <NotesWidget storageKey={`sc-notes/${shown.id}/${page.id}/${gi}`} />
            {:else if group.widget.type === 'checklist'}
              <ChecklistWidget items={group.widget.items} storageKey={`sc-check/${shown.id}/${page.id}/${gi}`} />
            {/if}
          {/if}
          {#if !group.power && !group.widget && (group.buttons.length || draft)}
            <GridGroup
              buttons={group.buttons}
              columns={page.columns}
              editing={!!draft}
              isActive={(b) => !draft && !!toggles[`${shown.id}/${b.id}`]}
              onpress={press}
              onrelease={release}
              onselect={(bi) => (selected = { g: gi, b: bi })}
              onaddAt={(col, row) => addButtonAt(gi, col, row)}
            />
          {/if}
        </section>
      {/each}
    {/if}
  </main>

  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
  {#if draft && page && selected && page.groups[selected.g]?.buttons[selected.b]}
    {@const list = page.groups[selected.g].buttons}
    <ButtonEditor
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
      onmove={(d) => {
        const to = Math.max(0, Math.min(list.length - 1, selected!.b + d));
        move(list, selected!.b, d);
        selected = { g: selected!.g, b: to };
      }}
    />
  {/if}
  {#if showWelcome}
    <WelcomeDialog
      onclose={closeWelcome}
      onconnect={() => (showConnect = true)}
      onkeys={() => (showKeys = true)}
      onedit={startEdit}
    />
  {/if}
  {#if showKeys && api}
    <KeybindDialog
      {api}
      onclose={() => (showKeys = false)}
      ondone={async () => {
        await loadLayouts();
      }}
    />
  {/if}
  {#if showConnect && api}<ConnectDialog {api} {info} onclose={() => (showConnect = false)} />{/if}
{/if}

<style>
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    padding-top: max(10px, env(safe-area-inset-top));
    border-bottom: 1px solid color-mix(in srgb, var(--accent) 35%, transparent);
    background: color-mix(in srgb, var(--surface) 60%, var(--bg));
    flex-wrap: wrap;
    position: sticky;
    top: 0;
    z-index: 5;
    backdrop-filter: blur(8px);
  }
  select {
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent);
    border-radius: var(--radius);
    padding: 8px 10px;
    max-width: 40vw;
  }
  nav {
    display: flex;
    gap: 6px;
    flex: 1 1 0;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tools {
    margin-left: auto;
  }
  @media (max-width: 1280px) {
    nav {
      order: 3;
      flex-basis: 100%;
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
      gap: 4px;
    }
    .tools .icon {
      width: 36px;
      height: 36px;
    }
    .tools .optional,
    .ship .shipname {
      display: none;
    }
  }
  .tab {
    padding: 8px 16px;
    border-radius: var(--radius);
    border: 1px solid transparent;
    background: transparent;
    opacity: 0.7;
    white-space: nowrap;
  }
  .tab.current {
    opacity: 1;
    border-color: var(--accent);
    color: var(--accent);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .icon {
    width: 40px;
    height: 40px;
    border-radius: var(--radius);
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    background: transparent;
    font-size: 1.2rem;
  }
  .dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #888;
  }
  .dot.online {
    background: #4ee38a;
    box-shadow: 0 0 8px #4ee38a;
  }
  .dot.connecting {
    background: #f2c94c;
  }
  .dot.offline {
    background: #ff5b5b;
  }
  main {
    padding: 14px;
    padding-bottom: max(14px, env(safe-area-inset-bottom));
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 0.78rem;
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: var(--accent);
    opacity: 0.8;
  }
  .editbar {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 14px;
    border-bottom: 1px dashed var(--accent);
    background: color-mix(in srgb, var(--accent) 8%, var(--bg));
    font-size: 0.85rem;
  }
  .fields {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .fields label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .editbar input:not([type='color']):not([type='range']),
  .grouptitle {
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 1px solid color-mix(in srgb, var(--accent) 45%, transparent);
    border-radius: 6px;
    padding: 6px 8px;
    width: 12em;
  }
  .editbar input[type='number'] {
    width: 4.5em;
  }
  .editbar button,
  .grouphead button {
    padding: 7px 12px;
    border-radius: 6px;
    border: 1px solid var(--accent);
    background: transparent;
  }
  .editbar .primary {
    background: var(--accent);
    color: var(--bg);
  }
  .danger {
    border-color: #ff5b5b !important;
    color: #ff8a80;
  }
  .spacer {
    flex: 1;
  }
  .grouphead {
    display: flex;
    gap: 6px;
    margin-bottom: 8px;
  }
  .grouptitle {
    flex: 1;
    max-width: 24em;
  }
  .editbar .hint {
    margin: 0;
    opacity: 0.65;
    font-size: 0.78rem;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .empty {
    max-width: 480px;
    margin: 15vh auto;
    text-align: center;
  }
  .toast {
    position: fixed;
    bottom: 20px;
    left: 50%;
    transform: translateX(-50%);
    background: var(--surface);
    border: 1px solid var(--accent);
    padding: 10px 16px;
    z-index: 20;
    border-radius: var(--radius);
  }
  .file-errors {
    margin: 10px 14px 0;
    padding: 8px 12px;
    border: 1px solid #ff5b5b;
    border-radius: var(--radius);
    font-size: 0.85rem;
  }
  .brand {
    display: grid;
    flex: none;
  }
  .icon {
    display: grid;
    place-items: center;
    color: var(--text);
  }
  .icon:hover {
    background: color-mix(in srgb, var(--accent) 15%, transparent);
  }
  .ship {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 0.8rem;
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid var(--accent);
    white-space: nowrap;
  }
  .ship.none {
    opacity: 0.45;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 4px 2px 10px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
  }
  .chip button {
    padding: 0 6px;
    border: none;
  }
  .autohint {
    margin: 0 0 6px;
    font-size: 0.75rem;
    opacity: 0.65;
  }
</style>
