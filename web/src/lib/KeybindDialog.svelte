<script lang="ts">
  import type { Api } from './api';
  import { lang, t } from './i18n.svelte';
  import type { ImportResult } from './types';

  let { api, onclose, ondone }: { api: Api; onclose: () => void; ondone: () => void } = $props();

  let busy = $state(false);
  let result = $state<ImportResult | null>(null);
  let error = $state<string | null>(null);
  let fileInput: HTMLInputElement;

  async function run(xml?: string) {
    busy = true;
    error = null;
    try {
      result = await api.importKeybinds(xml);
      ondone();
    } catch (e) {
      error = String(e instanceof Error ? e.message : e);
    } finally {
      busy = false;
    }
  }

  async function pickFile(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    if (file.size > 4 * 1024 * 1024) {
      error = t('fileTooBig');
      return;
    }
    await run(await file.text());
  }

  const unbound = $derived(result ? result.layouts.flatMap((l) => l.report.unbound.map((b) => `${l.name}: ${b}`)) : []);
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('importKeys')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>⌨ {t('importKeys')}</h2>
    <p>{t('importKeysText')}</p>

    <button class="primary big" onclick={() => run()} disabled={busy}>{busy ? t('importing') : t('importNow')}</button>

    {#if result}
      <div class="result ok">
        <strong>{result.changed > 0 ? t('importChanged', { n: String(result.changed) }) : t('importUpToDate')}</strong>
        <div class="src">
          {result.source === 'upload' ? t('importFromUpload') : result.source ? t('importFrom', { path: result.source }) : t('importDefaults')}
        </div>
        {#if result.changed > 0}
          <ul>
            {#each result.layouts.filter((l) => l.report.changed.length && (!l.lang || l.lang === lang())) as l}
              <li><b>{l.name}</b>: {t('importKeysCount', { n: String(l.report.changed.length) })}</li>
            {/each}
          </ul>
        {/if}
        {#if unbound.length}
          <details>
            <summary>{t('importUnbound', { n: String(unbound.length) })}</summary>
            <ul>{#each unbound as u}<li>{u}</li>{/each}</ul>
          </details>
        {/if}
      </div>
    {/if}
    {#if error}<div class="result err">{error}</div>{/if}

    <details class="more">
      <summary>{t('importOther')}</summary>
      <p class="hint">{t('importFileHint')}</p>
      <code>…\StarCitizen\LIVE\user\client\0\Profiles\default\actionmaps.xml</code>
      <input bind:this={fileInput} type="file" accept=".xml,text/xml" onchange={pickFile} hidden />
      <button onclick={() => fileInput.click()} disabled={busy}>{t('chooseFile')}</button>
    </details>

    <div class="actions"><button onclick={onclose}>{t('done')}</button></div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.6);
    display: grid;
    place-items: center;
    z-index: 10;
  }
  .dialog {
    background: var(--surface);
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    padding: 20px 24px;
    width: min(520px, 94vw);
    max-height: 90vh;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  h2 {
    margin: 0;
    font-size: 1.2rem;
  }
  p {
    margin: 0;
    opacity: 0.85;
    line-height: 1.4;
  }
  button {
    font: inherit;
    color: var(--text);
    padding: 8px 14px;
    border-radius: 8px;
    border: 1px solid var(--accent);
    background: transparent;
    cursor: pointer;
  }
  .primary {
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }
  .big {
    padding: 14px;
    font-size: 1.05rem;
  }
  .result {
    border-radius: 8px;
    padding: 10px 12px;
    font-size: 0.9rem;
  }
  .ok {
    background: color-mix(in srgb, #3ddc84 14%, transparent);
    border: 1px solid color-mix(in srgb, #3ddc84 50%, transparent);
  }
  .err {
    background: color-mix(in srgb, #ff5b5b 14%, transparent);
    border: 1px solid #ff5b5b;
  }
  .src {
    opacity: 0.7;
    font-size: 0.8rem;
    word-break: break-all;
    margin-top: 2px;
  }
  ul {
    margin: 6px 0 0;
    padding-left: 18px;
  }
  .more {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .more summary {
    cursor: pointer;
    opacity: 0.8;
  }
  code {
    display: block;
    font-size: 0.75rem;
    opacity: 0.7;
    word-break: break-all;
    margin: 6px 0;
  }
  .hint {
    font-size: 0.8rem;
    margin-top: 6px;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
  }
</style>
