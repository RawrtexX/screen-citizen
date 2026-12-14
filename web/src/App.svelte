<script lang="ts">
  import { Api, Connection, resolveToken, themeVars, type ConnectionState } from './lib/api';
  import type { Button, Info, Layout, LayoutSummary } from './lib/types';
  import PanelButton from './lib/PanelButton.svelte';
  import ConnectDialog from './lib/ConnectDialog.svelte';
  import ButtonEditor from './lib/ButtonEditor.svelte';
  import { copyLayout, move, newButton, newGroup, newPage } from './lib/editor';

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

  const connection = token ? new Connection(token, (s) => (conn = s), notify) : null;

  async function loadLayouts() {
    if (!api) return;
    try {
      const list = await api.layouts();
      summaries = list.layouts;
      fileErrors = list.errors;
      const wanted = localStorage.getItem('sc-layout');
      const id = (summaries.find((s) => s.id === wanted) ?? summaries.find((s) => s.id === 'standard') ?? summaries[0])?.id;
      if (id) await selectLayout(id);
    } catch (e) {
      notify(`Layouts konnten nicht geladen werden: ${e}`);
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
      notify('Keine Verbindung zum PC');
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
    if (layout) draft = structuredClone($state.snapshot(layout)) as Layout;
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
      notify('Gespeichert');
    } catch (e) {
      notify(`Nicht gespeichert: ${e instanceof Error ? e.message : e}`);
    } finally {
      saving = false;
    }
  }

  function copyAsNewShip() {
    if (!draft) return;
    const name = prompt('Name des neuen Schiffs-Layouts', `${draft.name} (Kopie)`);
    if (!name) return;
    draft = copyLayout($state.snapshot(draft) as Layout, name, summaries.map((s) => s.id));
  }

  async function deleteLayout() {
    if (!api || !draft || !summaries.some((s) => s.id === draft!.id)) return;
    if (!confirm(`Layout „${draft.name}“ wirklich löschen?`)) return;
    try {
      await api.deleteLayout(draft.id);
      draft = null;
      localStorage.removeItem('sc-layout');
      await loadLayouts();
    } catch (e) {
      notify(`Nicht gelöscht: ${e instanceof Error ? e.message : e}`);
    }
  }

  function addPage() {
    if (!draft) return;
    const p = newPage(draft);
    draft.pages.push(p);
    selectPage(p.id);
  }

  function removePage() {
    if (!draft || !page || draft.pages.length <= 1) return;
    if (!confirm(`Seite „${page.title}“ löschen?`)) return;
    draft.pages = draft.pages.filter((p) => p.id !== page!.id);
    selectPage(draft.pages[0].id);
  }

  function addButton(gi: number) {
    if (!draft || !page) return;
    page.groups[gi].buttons.push(newButton(draft));
    selected = { g: gi, b: page.groups[gi].buttons.length - 1 };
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
    <p>Kein Zugangsschlüssel. Bitte den QR-Code aus der Screen-Citizen-App auf dem PC scannen.</p>
  </main>
{:else}
  <header>
    <select
      aria-label="Schiff / Layout"
      disabled={!!draft}
      value={layout?.id}
      onchange={(e) => selectLayout((e.currentTarget as HTMLSelectElement).value)}
    >
      {#each summaries as s (s.id)}
        <option value={s.id}>{s.name}</option>
      {/each}
    </select>
    <nav>
      {#each shown?.pages ?? [] as p (p.id)}
        <button class="tab" class:current={p.id === page?.id} onclick={() => selectPage(p.id)}>{p.title}</button>
      {/each}
      {#if draft}<button class="tab" onclick={addPage} title="Seite hinzufügen">＋</button>{/if}
    </nav>
    <div class="tools">
      {#if !draft}
        <button class="icon" title="Layout bearbeiten" onclick={startEdit}>✎</button>
        <button class="icon" title="Anzeigen zurücksetzen" onclick={resetToggles}>⟲</button>
      {/if}
      <button class="icon" title="Gerät verbinden" onclick={() => (showConnect = true)}>⧉</button>
      <span class="dot {conn}" title={conn === 'online' ? 'Verbunden' : conn === 'connecting' ? 'Verbinde…' : 'Getrennt'}></span>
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
        <label>Name <input bind:value={draft.name} maxlength="60" /></label>
        <label>Hintergrund <input type="color" bind:value={draft.theme.background} /></label>
        <label>Knöpfe <input type="color" bind:value={draft.theme.surface} /></label>
        <label>Akzent <input type="color" bind:value={draft.theme.accent} /></label>
        <label>Text <input type="color" bind:value={draft.theme.text} /></label>
        <label>Ecken <input type="range" min="0" max="24" bind:value={draft.theme.radius} /></label>
      </div>
      {#if page}
        <div class="fields">
          <label>Seite <input bind:value={page.title} maxlength="30" /></label>
          <label>Spalten <input type="number" min="1" max="12" bind:value={page.columns} /></label>
          <button onclick={() => page!.groups.push(newGroup())}>＋ Gruppe</button>
          <button onclick={removePage} disabled={draft.pages.length <= 1}>Seite löschen</button>
        </div>
      {/if}
      <div class="fields">
        <button onclick={copyAsNewShip}>Als neues Schiff kopieren</button>
        <button class="danger" onclick={deleteLayout}>Layout löschen</button>
        <span class="spacer"></span>
        <button onclick={cancelEdit}>Verwerfen</button>
        <button class="primary" onclick={saveDraft} disabled={saving}>{saving ? 'Speichere…' : 'Speichern'}</button>
      </div>
    </div>
  {/if}

  <main class:editing={!!draft}>
    {#if page && shown}
      {#each page.groups as group, gi (gi)}
        <section>
          {#if draft}
            <div class="grouphead">
              <input class="grouptitle" bind:value={group.title} placeholder="Gruppenname (optional)" />
              <button onclick={() => move(page!.groups, gi, -1)} title="Gruppe nach oben">▲</button>
              <button onclick={() => move(page!.groups, gi, 1)} title="Gruppe nach unten">▼</button>
              <button class="danger" onclick={() => page!.groups.splice(gi, 1)} title="Gruppe löschen">✕</button>
            </div>
          {:else if group.title}<h2>{group.title}</h2>{/if}
          <div class="grid" style:grid-template-columns="repeat({page.columns}, minmax(0, 1fr))">
            {#each group.buttons as b, bi (b.id)}
              <PanelButton
                button={b}
                active={!draft && !!toggles[`${shown.id}/${b.id}`]}
                onpress={() => (draft ? (selected = { g: gi, b: bi }) : press(b))}
                onrelease={() => release(b)}
              />
            {/each}
            {#if draft}<button class="addbtn" onclick={() => addButton(gi)}>＋ Knopf</button>{/if}
          </div>
        </section>
      {/each}
    {/if}
  </main>

  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
  {#if draft && page && selected && page.groups[selected.g]?.buttons[selected.b]}
    {@const list = page.groups[selected.g].buttons}
    <ButtonEditor
      button={list[selected.b]}
      onclose={() => (selected = null)}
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
    flex: 1;
    overflow-x: auto;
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
  .grid {
    display: grid;
    gap: 10px;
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
  main.editing :global(.btn) {
    border-style: dashed;
  }
  .addbtn {
    min-height: 84px;
    border: 2px dashed color-mix(in srgb, var(--accent) 50%, transparent);
    border-radius: var(--radius);
    background: transparent;
    opacity: 0.8;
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
</style>
