<script lang="ts">
  import type { Button, KeybindAction } from './types';
  import { t } from './i18n.svelte';
  import { assignAction, pressModeFor, searchActions } from './actions';
  import type { MacroStep } from './types';

  let {
    button,
    actions = [],
    phone = false,
    onclose,
    ondelete,
    onmove = () => {},
  }: {
    button: Button;
    actions?: KeybindAction[];
    /** Aus dem Handy-Gestalter: Größe und Reihenfolge stellt dort das Raster ein. */
    phone?: boolean;
    onclose: () => void;
    ondelete: () => void;
    onmove?: (delta: number) => void;
  } = $props();

  let query = $state('');
  const hits = $derived(searchActions(actions, query, 10));
  const current = $derived(button.action ? actions.find((a) => a.action === button.action) : undefined);

  // Makro: weitere Tasten nach dieser.
  let stepQuery = $state<string[]>([]);
  let holdNote = $state(false);
  function addStep() {
    button.then ??= [];
    button.then.push({ delayMs: 500, key: '' });
    if (button.mode === 'hold') {
      button.mode = 'tap';
      holdNote = true;
    }
  }
  function removeStep(i: number) {
    button.then?.splice(i, 1);
    stepQuery.splice(i, 1);
    if (!button.then?.length) button.then = undefined;
  }
  function pickStep(st: MacroStep, i: number, a: KeybindAction) {
    st.action = a.action;
    if (a.key) st.key = a.key;
    st.label = a.label;
    const m = pressModeFor(a.mode);
    st.holdMs = m?.mode === 'long' ? m.holdMs : undefined;
    stepQuery[i] = '';
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('editButton')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>{t('editButton')}</h2>
    <div class="action">
      <span class="lbl">{t('gameAction')}</span>
      {#if button.action}
        <div class="cur">
          <span>{current?.label || button.action}{#if current?.custom} <em>{t('customBinding')}</em>{/if}</span>
          <button class="x" onclick={() => (button.action = undefined)} title={t('removeAction')} aria-label={t('removeAction')}>✕</button>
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
    <details class="macro" open={!!button.then?.length}>
      <summary>{t('macroTitle')}{#if button.then?.length} <span class="count">{button.then.length}</span>{/if}</summary>
      <p class="hint">{t('macroHint')}</p>
      {#if holdNote}<p class="note">{t('macroNoHold')}</p>{/if}
      {#each button.then ?? [] as st, i}
        {@const hits = searchActions(actions, stepQuery[i] ?? '', 6)}
        <div class="step">
          <div class="stephead">
            <span class="num">{i + 2}</span>
            <strong>{st.label || st.action || t('macroStep', { n: String(i + 2) })}</strong>
            <button class="x" onclick={() => removeStep(i)} title={t('macroRemove')} aria-label={t('macroRemove')}>✕</button>
          </div>
          {#if actions.length}
            <input bind:value={stepQuery[i]} placeholder={t('macroPickAction')} autocapitalize="off" spellcheck="false" />
            {#if hits.length}
              <ul>
                {#each hits as a (a.action)}
                  <li><button onclick={() => pickStep(st, i, a)}><span>{a.label}</span><small>{a.category}</small><kbd>{a.key}</kbd></button></li>
                {/each}
              </ul>
            {/if}
          {/if}
          <div class="row3">
            <label>{t('key')} <input bind:value={st.key} placeholder={t('keyPlaceholder')} autocapitalize="off" spellcheck="false" /></label>
            <label>{t('macroWait')} <input type="number" min="0" max="10000" step="100" bind:value={st.delayMs} /></label>
            <label
              >{t('macroHoldMs')}
              <input
                type="number"
                min="0"
                max="10000"
                step="100"
                placeholder={t('macroTap')}
                value={st.holdMs ?? ''}
                oninput={(e) => {
                  const v = (e.currentTarget as HTMLInputElement).value;
                  st.holdMs = v ? Number(v) : undefined;
                }}
              /></label
            >
          </div>
        </div>
      {/each}
      <button onclick={addStep} disabled={(button.then?.length ?? 0) >= 20}>{t('macroAdd')}</button>
    </details>
    <label class="row"><input type="checkbox" bind:checked={button.toggle} /> {t('showOnOff')}</label>
    {#if !phone}<div class="row2"><label>{t('width')} <input type="number" min="1" max="12" bind:value={button.span} /></label><label>{t('height')} <input type="number" min="1" max="6" bind:value={button.rows} /></label></div>{/if}
    <div class="row">
      <label class="row">
        <input type="checkbox" checked={!!button.color} onchange={(e) => (button.color = (e.currentTarget as HTMLInputElement).checked ? '#36c6f4' : undefined)} />
        {t('ownColor')}
      </label>
      {#if button.color}<input type="color" bind:value={button.color} />{/if}
    </div>
    <div class="actions">
      {#if !phone}
        <button onclick={() => onmove(-1)} title={t('moveBack')} aria-label={t('moveBack')}>◀</button>
        <button onclick={() => onmove(1)} title={t('moveForward')} aria-label={t('moveForward')}>▶</button>
      {/if}
      <button class="danger" onclick={ondelete}>{t('delete')}</button>
      <button class="primary" onclick={onclose}>{t('done')}</button>
    </div>
  </div>
</div>

<style>
  .macro {
    border-radius: var(--r-sm);
    background: var(--fill);
    padding: 8px 12px;
  }
  .macro summary {
    cursor: pointer;
    font-weight: 600;
    font-size: 0.9rem;
    padding: 4px 0;
  }
  .macro .count {
    display: inline-grid;
    place-items: center;
    min-width: 20px;
    height: 20px;
    border-radius: 10px;
    background: var(--tint-2);
    color: var(--accent);
    font-size: 0.75rem;
  }
  .macro > .hint,
  .macro > .note {
    margin: 4px 0 8px;
    font-size: 0.78rem;
  }
  .note {
    color: var(--orange);
  }
  .step {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 0 10px;
    border-top: 0.5px solid var(--separator);
  }
  .stephead {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .stephead strong {
    flex: 1;
    font-size: 0.85rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .num {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--tint);
    color: var(--accent);
    font-size: 0.75rem;
    font-weight: 700;
    flex: none;
  }
  .row3 {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr) minmax(0, 1fr);
    align-items: end;
    gap: 8px;
  }
  .row3 label {
    font-size: 0.75rem;
  }
  .row3 label {
    min-width: 0;
  }
  .row3 input {
    min-width: 0;
    width: 100%;
    box-sizing: border-box;
  }
  .dialog {
    padding: 18px 22px;
    width: min(460px, 92vw);
    max-height: 92vh;
    overflow-y: auto;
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
    color: var(--label-2);
  }
  .actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    margin-top: 6px;
  }
  button {
    padding: 9px 14px;
  }
  .danger {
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
    background: var(--tint);
  }
  .cur em {
    font-style: normal;
    font-size: 0.75rem;
    color: var(--accent);
  }
  .x {
    padding: 2px 8px;
  }
  .action ul,
  .step ul {
    list-style: none;
    margin: 0;
    padding: 4px;
    max-height: 14em;
    overflow-y: auto;
    border-radius: var(--r-sm);
    background: var(--fill);
  }
  .action li button,
  .step li button {
    width: 100%;
    display: grid;
    grid-template-columns: 1fr auto;
    text-align: left;
    gap: 0 8px;
    padding: 6px 8px;
    border-radius: 8px;
    background: transparent;
  }
  .action li button:hover,
  .step li button:hover {
    background: var(--tint);
  }
  .action small,
  .step small {
    color: var(--label-3);
    font-size: 0.75rem;
  }
  .action kbd,
  .step kbd {
    grid-row: 1 / span 2;
    grid-column: 2;
    align-self: center;
    font-family: ui-monospace, monospace;
    font-size: 0.8rem;
    padding: 2px 7px;
    border-radius: 6px;
    background: var(--fill-2);
  }
</style>
