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
    line-height: 1.45;
    padding: 14px 16px;
    border-radius: var(--radius);
    background: var(--card);
    box-shadow: inset 0 0 0 0.5px var(--separator);
    box-sizing: border-box;
  }
</style>
