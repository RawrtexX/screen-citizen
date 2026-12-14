<script lang="ts">
  import { Api, Connection, resolveToken, themeVars, type ConnectionState } from './lib/api';
  import type { Button, Info, Layout, LayoutSummary } from './lib/types';
  import PanelButton from './lib/PanelButton.svelte';
  import ConnectDialog from './lib/ConnectDialog.svelte';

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

  const page = $derived(layout?.pages.find((p) => p.id === pageId) ?? layout?.pages[0] ?? null);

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
    if (!layout) return;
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
    if (layout && b.mode === 'hold') connection?.send('up', layout.id, b.id);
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
      value={layout?.id}
      onchange={(e) => selectLayout((e.currentTarget as HTMLSelectElement).value)}
    >
      {#each summaries as s (s.id)}
        <option value={s.id}>{s.name}</option>
      {/each}
    </select>
    <nav>
      {#each layout?.pages ?? [] as p (p.id)}
        <button class="tab" class:current={p.id === page?.id} onclick={() => selectPage(p.id)}>{p.title}</button>
      {/each}
    </nav>
    <div class="tools">
      <button class="icon" title="Anzeigen zurücksetzen" onclick={resetToggles}>⟲</button>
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

  <main>
    {#if page && layout}
      {#each page.groups as group, gi (gi)}
        <section>
          {#if group.title}<h2>{group.title}</h2>{/if}
          <div class="grid" style:grid-template-columns="repeat({page.columns}, minmax(0, 1fr))">
            {#each group.buttons as b (b.id)}
              <PanelButton
                button={b}
                active={!!toggles[`${layout.id}/${b.id}`]}
                onpress={() => press(b)}
                onrelease={() => release(b)}
              />
            {/each}
          </div>
        </section>
      {/each}
    {/if}
  </main>

  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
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
    background: #2b0f12;
    border: 1px solid #ff5b5b;
    padding: 10px 16px;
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
