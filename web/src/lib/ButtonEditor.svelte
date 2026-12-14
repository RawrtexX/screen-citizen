<script lang="ts">
  import type { Button } from './types';
  import { t } from './i18n.svelte';

  let {
    button,
    onclose,
    ondelete,
    onmove,
  }: { button: Button; onclose: () => void; ondelete: () => void; onmove: (delta: number) => void } = $props();
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('editButton')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>{t('editButton')}</h2>
    <label>{t('label')} <input bind:value={button.label} maxlength="40" /></label>
    <label>
      {t('key')}
      <input bind:value={button.key} placeholder={t('keyPlaceholder')} autocapitalize="off" spellcheck="false" />
    </label>
    <p class="hint">{t('keyHint')}</p>
    <label>
      {t('behaviour')}
      <select bind:value={button.mode}>
        <option value="tap">{t('modeTap')}</option>
        <option value="hold">{t('modeHold')}</option>
        <option value="long">{t('modeLong')}</option>
      </select>
    </label>
    {#if button.mode === 'long'}
      <label>{t('durationMs')} <input type="number" min="100" max="10000" step="100" bind:value={button.holdMs} /></label>
    {/if}
    <label class="row"><input type="checkbox" bind:checked={button.toggle} /> {t('showOnOff')}</label>
    <div class="row2"><label>{t('width')} <input type="number" min="1" max="12" bind:value={button.span} /></label><label>{t('height')} <input type="number" min="1" max="6" bind:value={button.rows} /></label></div>
    <div class="row">
      <label class="row">
        <input type="checkbox" checked={!!button.color} onchange={(e) => (button.color = (e.currentTarget as HTMLInputElement).checked ? '#36c6f4' : undefined)} />
        {t('ownColor')}
      </label>
      {#if button.color}<input type="color" bind:value={button.color} />{/if}
    </div>
    <div class="actions">
      <button onclick={() => onmove(-1)} title="◀">◀</button>
      <button onclick={() => onmove(1)} title="▶">▶</button>
      <button class="danger" onclick={ondelete}>{t('delete')}</button>
      <button class="primary" onclick={onclose}>{t('done')}</button>
    </div>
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
    padding: 18px 22px;
    width: min(420px, 92vw);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h2 {
    margin: 0 0 4px;
    font-size: 1.1rem;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.85rem;
  }
  .row {
    flex-direction: row;
    align-items: center;
    gap: 8px;
  }
  input:not([type='checkbox']):not([type='color']),
  select {
    font: inherit;
    color: var(--text);
    background: var(--bg);
    border: 1px solid color-mix(in srgb, var(--accent) 45%, transparent);
    border-radius: 6px;
    padding: 8px;
  }
  .row2 {
    display: flex;
    gap: 12px;
  }
  .row2 label {
    flex: 1;
  }
  .hint {
    margin: -4px 0 0;
    font-size: 0.75rem;
    opacity: 0.6;
  }
  .actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    margin-top: 6px;
  }
  button {
    padding: 9px 14px;
    border-radius: 6px;
    border: 1px solid var(--accent);
    background: transparent;
  }
  .primary {
    background: var(--accent);
    color: var(--bg);
  }
  .danger {
    border-color: #ff5b5b;
    color: #ff8a80;
    margin-right: auto;
  }
</style>
