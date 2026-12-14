<script lang="ts">
  import { t } from './i18n.svelte';
  let { storageKey }: { storageKey: string } = $props();
  let text = $state('');
  $effect(() => {
    text = localStorage.getItem(storageKey) ?? '';
  });
  let saveTimer: ReturnType<typeof setTimeout>;
  function changed() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => localStorage.setItem(storageKey, text), 300);
  }
</script>

<textarea bind:value={text} oninput={changed} placeholder={t('notesPlaceholder')} maxlength="20000"></textarea>

<style>
  textarea {
    width: 100%;
    min-height: 180px;
    resize: vertical;
    font: inherit;
    line-height: 1.45;
    color: var(--text);
    background: var(--surface);
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    border-radius: var(--radius);
    padding: 12px;
    box-sizing: border-box;
  }
</style>
