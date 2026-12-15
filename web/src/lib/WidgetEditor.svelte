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
  {:else if widget.type === 'notes'}
    <p class="hint">{t('notesHint')}</p>
  {:else}
    <p class="hint">{t('widgetNoSettings')}</p>
  {/if}
</div>

<style>
  .we {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    border: 1px dashed color-mix(in srgb, var(--accent) 45%, transparent);
    border-radius: var(--r-lg);
    background: var(--card);
  }
  .row {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  input,
  textarea {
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
    padding: 6px 12px;
    align-self: flex-start;
  }
  .danger {
    align-self: auto;
  }
  .hint {
    margin: 0;
    font-size: 0.8rem;
    color: var(--label-2);
  }
</style>
