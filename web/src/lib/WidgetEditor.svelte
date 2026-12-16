<script lang="ts">
  import { t } from './i18n.svelte';
  import type { Widget } from './types';
  let { widget }: { widget: Widget } = $props();
</script>

<div class="we">
  {#if widget.type === 'timer'}
    <p class="hint">{t('timerPresetsHint')}</p>
    {#each widget.presets as p, i}
      <div class="row">
        <input bind:value={p.label} maxlength="40" placeholder={t('timerName')} />
        <input type="number" min="1" max="10080" bind:value={p.minutes} class="num" /> min
        <button class="danger" onclick={() => widget.type === 'timer' && widget.presets.splice(i, 1)}>✕</button>
      </div>
    {/each}
    <button onclick={() => widget.type === 'timer' && widget.presets.push({ label: t('timerNew'), minutes: 10 })} disabled={widget.presets.length >= 12}>{t('timerAddPreset')}</button>
  {:else if widget.type === 'checklist'}
    <p class="hint">{t('checklistHint')}</p>
    <textarea
      value={widget.items.join('\n')}
      oninput={(e) => {
        if (widget.type === 'checklist') widget.items = (e.currentTarget as HTMLTextAreaElement).value.split('\n').map((s) => s.slice(0, 120)).filter((s) => s.trim()).slice(0, 40);
      }}
    ></textarea>
  {:else}
    <p class="hint">{t('notesHint')}</p>
  {/if}
</div>

<style>
  .we {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    border: 2px dashed color-mix(in srgb, var(--accent) 50%, transparent);
    border-radius: var(--radius);
    background: var(--surface);
  }
  .row {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  input,
  textarea {
    font: inherit;
    color: var(--text);
    background: var(--bg);
    border: 1px solid color-mix(in srgb, var(--accent) 45%, transparent);
    border-radius: 6px;
    padding: 6px 8px;
    flex: 1;
  }
  textarea {
    min-height: 140px;
  }
  .num {
    flex: 0 0 6em;
  }
  button {
    font: inherit;
    color: var(--text);
    padding: 6px 12px;
    border-radius: 6px;
    border: 1px solid var(--accent);
    background: transparent;
    align-self: flex-start;
  }
  .danger {
    border-color: #ff5b5b;
    color: #ff8a80;
    align-self: auto;
  }
  .hint {
    margin: 0;
    font-size: 0.8rem;
    opacity: 0.65;
  }
</style>
