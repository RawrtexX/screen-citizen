<script lang="ts">
  // „Layout hinzufügen“: Vorlagen-Galerie, Code von Freunden, Datei oder leeres Layout.
  import type { Api } from './api';
  import Icon from './Icon.svelte';
  import { lang, t } from './i18n.svelte';
  import { decodeLayout, idFromName } from './share';
  import type { Layout } from './types';

  let { api, taken, onclose, onadded }: { api: Api; taken: string[]; onclose: () => void; onadded: (id: string, name: string) => void } = $props();

  let templates = $state<Layout[]>([]);
  let code = $state('');
  let error = $state<string | null>(null);
  let busy = $state(false);

  $effect(() => {
    api.templates().then((list) => (templates = list)).catch(() => {});
  });
  // Vorlagen in der eingestellten Sprache zuerst; die andere Sprache ausblenden.
  const shown = $derived(templates.filter((l) => !l.lang || l.lang === lang()));

  async function add(layout: Layout) {
    busy = true;
    error = null;
    try {
      const id = idFromName(layout.name, taken);
      const saved = await api.saveLayout(id, { ...layout, id });
      onadded(saved.id, saved.name);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function addCode(text: string) {
    try {
      await add(await decodeLayout(text));
    } catch {
      error = t('importBad');
    }
  }

  async function addFile(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    if (file.size > 256 * 1024) {
      error = t('fileTooBig');
      return;
    }
    await addCode(await file.text());
  }

  function empty() {
    const de = lang() === 'de';
    add({
      id: '',
      name: de ? 'Mein Layout' : 'My layout',
      description: '',
      lang: lang(),
      theme: { background: '#030609', surface: '#1f262e', accent: '#4aa8ff', text: '#e7eff8', radius: 14, font: '', mfd: 'auto' },
      pages: [{ id: 'page', title: de ? 'Seite 1' : 'Page 1', columns: 4, groups: [{ title: '', buttons: [] }] }],
    });
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('addLayout')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="titlebar">
      <h2>{t('addLayout')}</h2>
      <button class="icon" onclick={onclose} aria-label={t('close')}><Icon name="close" size={18} /></button>
    </div>

    <section>
      <h3>{t('importGallery')}</h3>
      <p class="hint">{t('importGalleryHint')}</p>
      <div class="cards">
        {#each shown as l (l.id)}
          <button class="card" onclick={() => add(l)} disabled={busy}>
            <span class="swatch" style:background={l.theme?.accent}></span>
            <strong>{l.name}</strong>
            <span class="desc">{l.description}</span>
            {#if l.onFoot}<span class="badge">{t('onFootBadge')}</span>{/if}
            <span class="plus">＋</span>
          </button>
        {/each}
        <button class="card" onclick={empty} disabled={busy}>
          <span class="swatch empty"></span>
          <strong>{t('importEmpty')}</strong>
          <span class="desc">{t('importEmptyText')}</span>
          <span class="plus">＋</span>
        </button>
      </div>
    </section>

    <section>
      <h3>{t('importPaste')}</h3>
      <textarea bind:value={code} placeholder={t('importPastePlaceholder')} rows="3" spellcheck="false"></textarea>
      <div class="row">
        <button class="primary" onclick={() => addCode(code)} disabled={busy || !code.trim()}>{t('importAdd')}</button>
        <label class="file">{t('importFromFile')}<input type="file" accept=".json,application/json,text/plain" onchange={addFile} /></label>
      </div>
    </section>
    {#if error}<p class="err">{error}</p>{/if}
  </div>
</div>

<style>
  .dialog {
    width: min(720px, 94vw);
    max-height: 90vh;
    overflow-y: auto;
    padding: 18px 22px 22px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 1.25rem;
  }
  .icon {
    width: 44px;
    height: 44px;
    padding: 0;
    border-radius: 50%;
    display: grid;
    place-items: center;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  h3 {
    margin: 0;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--label-2);
  }
  .hint {
    margin: 0;
    font-size: 0.85rem;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 10px;
  }
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 14px 14px 14px 16px;
    border-radius: var(--r-lg);
    background: var(--fill);
    text-align: left;
    min-height: 110px;
  }
  .swatch {
    width: 26px;
    height: 6px;
    border-radius: 3px;
    margin-bottom: 4px;
  }
  .swatch.empty {
    background: var(--label-3);
  }
  .card strong {
    font-size: 0.95rem;
    padding-right: 20px;
  }
  .desc {
    font-size: 0.78rem;
    color: var(--label-2);
    font-weight: 400;
  }
  .badge {
    margin-top: auto;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--tint);
    color: var(--accent);
    font-size: 0.7rem;
    font-weight: 600;
  }
  .plus {
    position: absolute;
    top: 10px;
    right: 12px;
    color: var(--accent);
    font-size: 1.2rem;
  }
  textarea {
    width: 100%;
    padding: 10px;
    font-family: var(--font-mono);
    font-size: 0.8rem;
    resize: vertical;
    box-sizing: border-box;
  }
  .row {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
  }
  .file {
    position: relative;
    padding: 8px 14px;
    border-radius: var(--r-sm);
    background: var(--fill-2);
    cursor: pointer;
    font-weight: 500;
  }
  .file input {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }
  .err {
    margin: 0;
    color: var(--red);
  }
</style>
