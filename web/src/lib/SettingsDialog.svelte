<script lang="ts">
  import CertGuide from './CertGuide.svelte';
  // Einstellungen: Spielordner (für den ganzen PC), Bedienung und Anzeige (für dieses Gerät),
  // Sprache und Stream-Overlay.
  import type { Api } from './api';
  import Icon from './Icon.svelte';
  import { lang, setLang, t } from './i18n.svelte';
  import { prefs, savePrefs, wakeLockSupported, applyWakeLock, feedback } from './prefs.svelte';
  import { copyText } from './share';
  import type { GameStatus, Info } from './types';

  let { api, info, onclose, oninfo }: { api: Api; info: Info | null; onclose: () => void; oninfo?: (i: Info) => void } = $props();

  let status = $state<GameStatus | null>(null);
  let folder = $state('');
  let busy = $state(false);
  let error = $state<string | null>(null);
  let rotated = $state<string | null>(null);
  const overlayUrl = $derived(rotated ?? info?.overlayUrl ?? '');
  let copied = $state<string | null>(null);
  const onPc = location.hostname === '127.0.0.1' || location.hostname === 'localhost';

  $effect(() => {
    api.gameStatus().then((s) => {
      status = s;
      folder = s.folder ?? '';
    }).catch(() => {});
  });

  async function apply() {
    busy = true;
    error = null;
    try {
      status = await api.setGameFolder(folder.trim() || null);
      folder = status.folder ?? '';
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function auto() {
    busy = true;
    error = null;
    try {
      status = await api.setGameFolder(null);
      folder = '';
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  function set<K extends keyof typeof prefs>(k: K, v: (typeof prefs)[K]) {
    prefs[k] = v;
    savePrefs();
    if (k === 'wakeLock') applyWakeLock(!!v);
    if (k === 'vibrate' || k === 'sound') feedback();
  }

  async function copy(text: string, what: string) {
    copied = (await copyText(text)) ? what : 'fail';
    setTimeout(() => (copied = null), 2500);
  }

  async function newOverlay() {
    try {
      rotated = await api.rotateOverlay();
      if (info) oninfo?.({ ...info, overlayUrl: rotated });
    } catch (e) {
      error = String(e);
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('settings')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="titlebar">
      <h2>{t('settings')}</h2>
      <button class="icon" onclick={onclose} aria-label={t('close')}><Icon name="close" size={18} /></button>
    </div>

    {#if location.protocol === 'https:'}
      <section>
        <h3>{t('certTitle')}</h3>
        <CertGuide fingerprint={info?.caFingerprint ?? null} />
      </section>
    {/if}

    <section>
      <h3>{t('setGame')}</h3>
      {#if status?.mode === 'off'}
        <p class="hint">{t('logOff')}</p>
      {:else}
        {#if status?.logPath}
          <div class="ok"><Icon name="check" size={18} /> <span>{t('setGameFound')}{status.folder ? ` · ${t('setGameManual')}` : ''}</span></div>
          <code>{status.logPath}</code>
          <p class="small">{t('setGameKeys')}: {status.actionmaps ?? t('setGameKeysNone')}</p>
        {:else if status}
          <div class="missing">{t('setGameNotFound')}</div>
        {/if}
        {#if status?.mode === 'auto'}
          <p class="hint">{t('setGameHint')}</p>
          <div class="row">
            <input bind:value={folder} placeholder={t('setGamePlaceholder')} spellcheck="false" autocapitalize="off" onkeydown={(e) => e.key === 'Enter' && apply()} />
            <button class="primary" onclick={apply} disabled={busy || !folder.trim()}>{busy ? t('setGameSearching') : t('setGameApply')}</button>
          </div>
          {#if error}<p class="err">{error}</p>{/if}
          <div class="row">
            <button onclick={auto} disabled={busy}>{t('setGameAuto')}</button>
            <span class="small">{t('setGameTip')}</span>
          </div>
        {/if}
      {/if}
    </section>

    <section>
      <h3>{t('setTouch')}</h3>
      <label class="sw"><input type="checkbox" checked={prefs.vibrate} onchange={(e) => set('vibrate', e.currentTarget.checked)} /> {t('setVibrate')}</label>
      <label class="sw"><input type="checkbox" checked={prefs.sound} onchange={(e) => set('sound', e.currentTarget.checked)} /> {t('setSound')}</label>
      <label class="sw" class:disabled={!wakeLockSupported}
        ><input type="checkbox" checked={prefs.wakeLock} disabled={!wakeLockSupported} onchange={(e) => set('wakeLock', e.currentTarget.checked)} />
        {t('setWake')}{#if !wakeLockSupported}<small> ({t('setWakeUnsupported')})</small>{/if}</label
      >
      <label class="sw"><input type="checkbox" checked={prefs.autoLayout} onchange={(e) => set('autoLayout', e.currentTarget.checked)} /> {t('setAutoLayout')}</label>
      <label class="sw"><input type="checkbox" checked={prefs.autoReset} onchange={(e) => set('autoReset', e.currentTarget.checked)} /> {t('setAutoReset')}</label>
    </section>

    <section>
      <h3>{t('setDisplay')}</h3>
      <label class="slider">{t('setBrightness')} <input type="range" min="30" max="100" step="5" value={prefs.brightness} oninput={(e) => set('brightness', Number(e.currentTarget.value))} /> <span>{prefs.brightness} %</span></label>
      <label class="sw"><input type="checkbox" checked={prefs.night} onchange={(e) => set('night', e.currentTarget.checked)} /> {t('setNight')}</label>
      <div class="row lang">
        {t('setButtonSize')}:
        {#each [['small', 'sizeSmall'], ['medium', 'sizeMedium'], ['large', 'sizeLarge']] as const as [v, k] (v)}
          <button class:sel={prefs.buttonSize === v} onclick={() => set('buttonSize', v)}>{t(k)}</button>
        {/each}
      </div>
      <label class="sw"><input type="checkbox" checked={prefs.phoneClassic} onchange={(e) => set('phoneClassic', e.currentTarget.checked)} /> {t('setPhoneClassic')}</label>
      <label class="sw"><input type="checkbox" checked={prefs.buttonsOnly} onchange={(e) => set('buttonsOnly', e.currentTarget.checked)} /> {t('setButtonsOnly')}</label>
      <div class="row lang">
        {t('language')}:
        <button class:sel={lang() === 'de'} onclick={() => setLang('de')}>Deutsch</button>
        <button class:sel={lang() === 'en'} onclick={() => setLang('en')}>English</button>
      </div>
    </section>

    {#if overlayUrl}
      <section>
        <h3>{t('setOverlay')}</h3>
        <p class="hint">{t('setOverlayText')}</p>
        {#if !onPc}<p class="small">{t('setOverlayPcOnly')}</p>{/if}
        <code>{overlayUrl}</code>
        <div class="row">
          <button class="primary" onclick={() => copy(overlayUrl, 'overlay')}>{copied === 'overlay' ? t('copied') : t('setOverlayCopy')}</button>
          <button onclick={newOverlay}>{t('setOverlayNew')}</button>
        </div>
        {#if copied === 'fail'}<p class="err">{t('copyFailed')}</p>{/if}
        <p class="small">{t('setOverlayNewHint')}</p>
      </section>
    {/if}
  </div>
</div>

<style>
  .dialog {
    width: min(560px, 94vw);
    max-height: 90vh;
    overflow-y: auto;
    padding: 18px 22px 22px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 1.25rem;
  }
  .icon {
    width: 34px;
    height: 34px;
    padding: 0;
    border-radius: 50%;
    display: grid;
    place-items: center;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 16px;
    border-radius: var(--r-lg);
    background: var(--fill);
  }
  h3 {
    margin: 0;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--label-2);
  }
  .ok {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--green);
    font-weight: 600;
  }
  .missing {
    color: var(--orange);
    font-weight: 600;
  }
  code {
    display: block;
    padding: 8px 10px;
    border-radius: var(--r-sm);
    background: var(--fill);
    font-size: 0.78rem;
    word-break: break-all;
    user-select: all;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .row input {
    flex: 1;
    min-width: 12em;
    padding: 9px 10px;
  }
  .hint,
  .small {
    margin: 0;
    font-size: 0.82rem;
  }
  .small {
    color: var(--label-3);
  }
  .err {
    margin: 0;
    color: var(--red);
    font-size: 0.85rem;
  }
  .sw {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 36px;
    font-size: 0.95rem;
  }
  .sw input {
    width: 22px;
    height: 22px;
    accent-color: var(--accent);
  }
  .sw.disabled {
    color: var(--label-3);
  }
  .slider {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .slider input {
    flex: 1;
    accent-color: var(--accent);
  }
  .slider span {
    width: 3.5em;
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--label-2);
  }
  .lang button.sel {
    background: var(--tint-2);
    color: color-mix(in srgb, var(--accent) 55%, white);
  }
</style>
