<script lang="ts">
  import type { Button } from './types';

  let {
    button,
    onclose,
    ondelete,
    onmove,
  }: { button: Button; onclose: () => void; ondelete: () => void; onmove: (delta: number) => void } = $props();
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label="Knopf bearbeiten" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>Knopf bearbeiten</h2>
    <label>Beschriftung <input bind:value={button.label} maxlength="40" /></label>
    <label>
      Taste
      <input bind:value={button.key} placeholder="z. B. N oder LAlt+N" autocapitalize="off" spellcheck="false" />
    </label>
    <p class="hint">Namen wie N, F1, LAlt+N, RCtrl+Num5. Liste: docs/layouts.md</p>
    <label>
      Verhalten
      <select bind:value={button.mode}>
        <option value="tap">Kurz drücken</option>
        <option value="hold">Halten, solange der Finger drauf ist</option>
        <option value="long">Lang drücken (feste Dauer)</option>
      </select>
    </label>
    {#if button.mode === 'long'}
      <label>Dauer in ms <input type="number" min="100" max="10000" step="100" bind:value={button.holdMs} /></label>
    {/if}
    <label class="row"><input type="checkbox" bind:checked={button.toggle} /> An/Aus anzeigen</label>
    <label>Breite (Spalten) <input type="number" min="1" max="12" bind:value={button.span} /></label>
    <div class="row">
      <label class="row">
        <input type="checkbox" checked={!!button.color} onchange={(e) => (button.color = (e.currentTarget as HTMLInputElement).checked ? '#36c6f4' : undefined)} />
        Eigene Farbe
      </label>
      {#if button.color}<input type="color" bind:value={button.color} />{/if}
    </div>
    <div class="actions">
      <button onclick={() => onmove(-1)} title="Nach links">◀</button>
      <button onclick={() => onmove(1)} title="Nach rechts">▶</button>
      <button class="danger" onclick={ondelete}>Löschen</button>
      <button class="primary" onclick={onclose}>Fertig</button>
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
