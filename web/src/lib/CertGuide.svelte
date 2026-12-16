<script lang="ts">
  // Anleitung: eigene Zertifizierungsstelle einmal auf dem Handy installieren. Danach warnt der
  // Browser nicht mehr, und das Panel lässt sich als App auf den Startbildschirm legen.
  import { t } from './i18n.svelte';

  let { fingerprint, qr = null }: { fingerprint: string | null; qr?: string | null } = $props();
  const ua = navigator.userAgent;
  const apple = /iPhone|iPad|iPod|Macintosh/.test(ua) && 'ontouchend' in document;
  let os = $state<'android' | 'ios'>(apple ? 'ios' : 'android');
</script>

<div class="guide">
  <p>{t('certIntro')}</p>
  <div class="seg" role="group">
    <button class:sel={os === 'android'} onclick={() => (os = 'android')}>Android</button>
    <button class:sel={os === 'ios'} onclick={() => (os = 'ios')}>iPhone / iPad</button>
  </div>
  <ol>
    <li>
      {#if qr}
        {t('certScan')}
        <img class="qr" src={qr} alt="QR" width="160" height="160" />
      {:else}
        <a class="dl" href="/ca.crt" download="screen-citizen.crt">{t('certDownload')}</a>
      {/if}
    </li>
    {#if os === 'android'}
      <li>{t('certAndroid1')}</li>
      <li>{t('certAndroid2')}</li>
    {:else}
      <li>{t('certIos1')}</li>
      <li>{t('certIos2')}</li>
    {/if}
    <li>{t('certDone')}</li>
  </ol>
  {#if fingerprint}
    <p class="hint">{t('certFingerprint')}</p>
    <code>{fingerprint}</code>
  {/if}
  <p class="hint">{t('certSafe')}</p>
</div>

<style>
  .guide {
    text-align: left;
    font-size: 0.9rem;
  }
  .qr {
    display: block;
    margin: 6px 0;
    background: white;
    border-radius: 6px;
  }
  .guide p {
    margin: 6px 0;
  }
  ol {
    margin: 8px 0;
    padding-left: 22px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .seg {
    display: inline-flex;
    gap: 2px;
    padding: 3px;
    border-radius: 999px;
    background: var(--fill);
  }
  .seg button {
    border-radius: 999px;
    background: transparent;
    padding: 6px 14px;
    color: var(--label-2);
  }
  .seg button.sel {
    background: color-mix(in srgb, var(--surface) 90%, var(--text) 10%);
    color: var(--text);
    font-weight: 600;
  }
  .dl {
    display: inline-block;
    padding: 8px 14px;
    border-radius: var(--r-sm);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
    text-decoration: none;
  }
  code {
    display: block;
    font-size: 0.75rem;
    word-break: break-all;
    color: var(--label-2);
  }
  .hint {
    font-size: 0.8rem;
    color: var(--label-2);
  }
</style>
