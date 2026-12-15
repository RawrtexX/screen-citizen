<script lang="ts">
  // Layout teilen: Code zum Kopieren oder Datei.
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  import { copyText, download, encodeLayout, layoutJson } from './share';
  import type { Layout } from './types';

  let { layout, onclose }: { layout: Layout; onclose: () => void } = $props();

  let code = $state('');
  let copied = $state<boolean | null>(null);
  $effect(() => {
    encodeLayout(layout).then((c) => (code = c));
  });

  async function copy() {
    copied = await copyText(code);
    setTimeout(() => (copied = null), 2500);
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('share')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="titlebar">
      <h2>{t('shareTitle', { name: layout.name })}</h2>
      <button class="icon" onclick={onclose} aria-label={t('close')}><Icon name="close" size={18} /></button>
    </div>
    <p class="hint">{t('shareCodeHint')}</p>
    <textarea readonly rows="4" value={code} onfocus={(e) => e.currentTarget.select()}></textarea>
    <div class="row">
      <button class="primary" onclick={copy} disabled={!code}>{copied ? t('copied') : t('shareCopy')}</button>
      <button onclick={() => download(`${layout.id || 'layout'}.json`, layoutJson(layout))}>{t('shareFile')}</button>
    </div>
    {#if copied === false}<p class="err">{t('copyFailed')}</p>{/if}
  </div>
</div>

<style>
  .dialog {
    width: min(520px, 94vw);
    padding: 18px 22px 22px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  h2 {
    margin: 0;
    font-size: 1.15rem;
  }
  .icon {
    width: 34px;
    height: 34px;
    padding: 0;
    border-radius: 50%;
    display: grid;
    place-items: center;
    flex: none;
  }
  .hint {
    margin: 0;
    font-size: 0.85rem;
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    padding: 10px;
    font-family: var(--font-mono);
    font-size: 0.75rem;
    word-break: break-all;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .err {
    margin: 0;
    color: var(--red);
  }
</style>
