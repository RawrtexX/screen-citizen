<script lang="ts">
  import { TOKEN_KEY, type Api } from './api';
  import type { Info } from './types';
  import CertGuide from './CertGuide.svelte';
  import { lang, setLang, t } from './i18n.svelte';

  let { api, info, onclose }: { api: Api; info: Info | null; onclose: () => void } = $props();

  let confirmRotate = $state(false);
  let rotateError = $state<string | null>(null);
  const secure = location.protocol === 'https:' || location.hostname === '127.0.0.1' || location.hostname === 'localhost';

  async function rotate() {
    try {
      const token = await api.rotateToken();
      localStorage.setItem(TOKEN_KEY, token);
      location.reload();
    } catch (e) {
      rotateError = String(e);
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('connectTitle')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <h2>{t('connectTitle')}</h2>
    {#if info?.lanUrl}
      <p>{t('connectScan')}</p>
      <img src={api.qrUrl()} alt={t('qrAlt')} width="240" height="240" />
      <code>{info.lanUrl.replace(/token=.*/, 'token=…')}</code>
      <div class="sec">
        <strong>{t('encrypted')}</strong>
        <p>{t('certWarning')}</p>
        {#if info.caFingerprint ?? info.tlsFingerprint}<code class="fp">{info.caFingerprint ?? info.tlsFingerprint}</code>{/if}
      </div>
      <p class="hint">{t('homescreenTip')}</p>
      <details class="cert">
        <summary>{t('certTitle')}</summary>
        <CertGuide fingerprint={info.caFingerprint ?? null} qr={api.qrUrl('ca')} />
      </details>
    {:else}
      <p>{t('localOnly')}</p>
    {/if}
    {#if !secure}
      <p class="warn">{t('notEncrypted')}</p>
    {/if}

    <div class="rotate">
      {#if !confirmRotate}
        <button onclick={() => (confirmRotate = true)}>{t('rotateToken')}</button>
      {:else}
        <p>{t('rotateWarn')}</p>
        <button class="danger" onclick={rotate}>{t('rotateConfirm')}</button>
        <button onclick={() => (confirmRotate = false)}>{t('cancel')}</button>
      {/if}
      {#if rotateError}<p class="warn">{rotateError}</p>{/if}
    </div>

    {#if info}
      <p class="hint">{t('layoutsFolder')}: <code class="inline">{info.layoutsDir}</code> · {t('input')}: {info.backend} · v{info.version}</p>
    {/if}
    <div class="lang">
      {t('language')}:
      <button class:sel={lang() === 'de'} onclick={() => setLang('de')}>Deutsch</button>
      <button class:sel={lang() === 'en'} onclick={() => setLang('en')}>English</button>
    </div>
    <button class="close" onclick={onclose}>{t('close')}</button>
  </div>
</div>

<style>
  .dialog {
    padding: 20px 24px;
    max-width: min(520px, 92vw);
    text-align: center;
    margin: 20px 0;
  }
  h2 {
    margin-top: 0;
    font-size: 1.2rem;
  }
  img {
    background: white;
    border-radius: 6px;
  }
  code {
    display: block;
    word-break: break-all;
    font-size: 0.8rem;
    opacity: 0.8;
    margin: 8px 0;
  }
  code.inline {
    display: inline;
  }
  code.fp {
    font-size: 0.75rem;
    letter-spacing: 0.02em;
  }
  .sec {
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    border-radius: var(--radius);
    padding: 8px 12px;
    font-size: 0.85rem;
    text-align: left;
  }
  .sec p {
    margin: 6px 0;
  }
  .hint {
    font-size: 0.8rem;
    color: var(--label-2);
  }
  .warn {
    color: var(--red);
    font-size: 0.85rem;
  }
  .rotate {
    margin: 12px 0;
    font-size: 0.85rem;
  }
  button {
    padding: 10px 18px;
    margin: 4px;
  }
  .lang {
    font-size: 0.85rem;
  }
  .lang .sel {
    background: var(--accent);
    color: var(--bg);
  }
</style>
