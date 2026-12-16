<script lang="ts">
  // Eigene Presets: den Stand eines Layouts sichern und später wiederherstellen,
  // getrennt vom Layout selbst. Bei mitgelieferten Layouts auch zurück auf den Auslieferungsstand.
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  import type { Api } from './api';
  import type { Layout, PresetSummary } from './types';

  let {
    api,
    layout,
    onrestore,
    onclose,
  }: {
    api: Api;
    /** Aktueller Stand im Gestalter (auch ungespeicherte Änderungen). */
    layout: Layout;
    onrestore: (l: Layout) => void;
    onclose: () => void;
  } = $props();

  let presets = $state<PresetSummary[]>([]);
  let original = $state<Layout | null>(null);
  let name = $state('');
  $effect.pre(() => {
    if (!name) name = `${layout.name} · ${new Date().toLocaleDateString(undefined, { day: '2-digit', month: '2-digit' })}`;
  });
  let busy = $state(false);
  let error = $state<string | null>(null);
  let info = $state<string | null>(null);

  async function refresh() {
    try {
      presets = await api.presets();
    } catch (e) {
      error = String(e);
    }
  }
  $effect(() => {
    refresh();
    api.templates().then((list) => (original = list.find((l) => l.id === layout.id) ?? null)).catch(() => {});
  });

  async function save() {
    busy = true;
    error = null;
    try {
      await api.createPreset(name.trim(), $state.snapshot(layout) as Layout);
      info = t('presetSaved');
      await refresh();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function restore(p: PresetSummary) {
    if (!confirm(t('presetRestoreConfirm', { name: p.name }))) return;
    try {
      onrestore(await api.preset(p.id));
      onclose();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  async function remove(p: PresetSummary) {
    if (!confirm(t('presetDeleteConfirm', { name: p.name }))) return;
    try {
      await api.deletePreset(p.id);
      await refresh();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  function resetToOriginal() {
    if (!original || !confirm(t('presetOriginalConfirm', { name: original.name }))) return;
    onrestore(structuredClone($state.snapshot(original)) as Layout);
    onclose();
  }

  const when = (s: number) => new Date(s * 1000).toLocaleString(undefined, { dateStyle: 'short', timeStyle: 'short' });
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('presets')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="titlebar">
      <h2>{t('presets')}</h2>
      <button class="icon" onclick={onclose} aria-label={t('close')}><Icon name="close" size={18} /></button>
    </div>
    <p class="hint">{t('presetsHint')}</p>

    <section>
      <h3>{t('presetSave')}</h3>
      <div class="row">
        <input bind:value={name} maxlength="60" placeholder={t('presetName')} onkeydown={(e) => e.key === 'Enter' && name.trim() && save()} />
        <button class="primary" onclick={save} disabled={busy || !name.trim()}>{t('presetSaveBtn')}</button>
      </div>
      {#if info}<p class="ok">{info}</p>{/if}
    </section>

    <section>
      <h3>{t('presetList')}</h3>
      {#if !presets.length}
        <p class="hint">{t('presetNone')}</p>
      {:else}
        <ul>
          {#each presets as p (p.id)}
            <li>
              <div class="what">
                <strong>{p.name}</strong>
                <span>{p.layoutName} · {when(p.savedAt)}</span>
              </div>
              <button onclick={() => restore(p)}>{t('presetRestore')}</button>
              <button class="icon" onclick={() => remove(p)} aria-label={t('presetDelete')} title={t('presetDelete')}><Icon name="close" size={16} /></button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    {#if original}
      <section>
        <h3>{t('presetOriginal')}</h3>
        <p class="hint">{t('presetOriginalHint')}</p>
        <button onclick={resetToOriginal}>{t('presetOriginalBtn')}</button>
      </section>
    {/if}
    {#if error}<p class="err">{error}</p>{/if}
  </div>
</div>

<style>
  .dialog {
    width: min(560px, 94vw);
    padding: 18px 22px 22px;
    max-height: 90vh;
    overflow-y: auto;
  }
  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 1.2rem;
  }
  h3 {
    margin: 0 0 8px;
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--accent);
  }
  section {
    margin-top: 18px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .row input {
    flex: 1;
    min-width: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: var(--r-sm);
    background: var(--fill);
  }
  .what {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .what span {
    font-size: 0.78rem;
    color: var(--label-2);
  }
  .ok {
    color: var(--green);
    font-size: 0.85rem;
  }
  .err {
    color: var(--red);
    font-size: 0.85rem;
  }
</style>
