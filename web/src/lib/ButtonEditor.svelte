<script lang="ts">
  import type { Button, KeybindAction } from './types';
  import { t } from './i18n.svelte';
  import { assignAction, searchActions } from './actions';

  let {
    button,
    actions = [],
    onclose,
    ondelete,
    onmove,
  }: {
    button: Button;
    actions?: KeybindAction[];
    onclose: () => void;
    ondelete: () => void;
    onmove: (delta: number) => void;
  } = $props();

  let query = $state('');
  const hits = $derived(searchActions(actions, query, 10));
  const current = $derived(button.action ? actions.find((a) => a.action === button.action) : undefined);
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('editButton')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>{t('editButton')}</h2>
    <div class="action">
      <span class="lbl">{t('gameAction')}</span>
      {#if button.action}
        <div class="cur">
          <span>{current?.label || button.action}{#if current?.custom} <em>{t('customBinding')}</em>{/if}</span>
          <button class="x" onclick={() => (button.action = undefined)} title={t('removeAction')}>✕</button>
        </div>
      {/if}
      <input bind:value={query} placeholder={t('searchAction')} autocapitalize="off" spellcheck="false" />
      {#if hits.length}
        <ul>
          {#each hits as a (a.action)}
            <li>
              <button onclick={() => { assignAction(button, a); query = ''; }}>
                <span>{a.label}</span><small>{a.category}</small><kbd>{a.key}</kbd>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      <p class="hint">{t('gameActionHint')}</p>
    </div>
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
  .action {
    display: flex;
    flex-direction: column;
    gap: 6px;
    position: relative;
  }
  .lbl {
    font-size: 0.85rem;
    opacity: 0.8;
  }
  .cur {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 10px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .cur em {
    font-style: normal;
    font-size: 0.75rem;
    color: var(--accent);
  }
  .x {
    padding: 2px 8px;
  }
  .action ul {
    list-style: none;
    margin: 0;
    padding: 4px;
    max-height: 14em;
    overflow-y: auto;
    border: 1px solid var(--accent);
    border-radius: 8px;
    background: var(--bg);
  }
  .action li button {
    width: 100%;
    display: grid;
    grid-template-columns: 1fr auto;
    text-align: left;
    border: none;
    gap: 0 8px;
    padding: 6px 8px;
  }
  .action li button:hover {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
  }
  .action small {
    opacity: 0.6;
    font-size: 0.75rem;
  }
  .action kbd {
    grid-row: 1 / span 2;
    grid-column: 2;
    align-self: center;
    font-family: ui-monospace, monospace;
    font-size: 0.8rem;
    padding: 2px 6px;
    border: 1px solid color-mix(in srgb, var(--accent) 60%, transparent);
    border-radius: 4px;
  }
</style>
