<script lang="ts">
  // Offizielle Schnittstelle des Spiels einrichten: drei Schritte im Spiel, Passphrase einfügen,
  // Stand der Verbindung ansehen. Nur am PC.
  import type { Api } from './api';
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  import { sdkText, sdkTone, switchList } from './sdk';
  import type { SdkLive, SdkStatus } from './types';

  let { api, status, live, onstatus, onclose }: { api: Api; status: SdkStatus | null; live: SdkLive | null; onstatus: (s: SdkStatus) => void; onclose: () => void } = $props();

  const switches = $derived(switchList(live));
  let passphrase = $state('');
  let show = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function set(value: string | null) {
    busy = true;
    error = null;
    try {
      onstatus(await api.setSdkPassphrase(value));
      passphrase = '';
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('sdkTitle')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="titlebar">
      <h2>{t('sdkTitle')}</h2>
      <button class="icon" onclick={onclose} aria-label={t('close')}><Icon name="close" size={18} /></button>
    </div>

    <p>{t('sdkIntro')}</p>

    {#if status}
      <div class="state {sdkTone(status.status)}" role="status">
        <strong>{sdkText(status.status)}</strong>
        {#if status.status === 'connected'}
          <span>{status.ship ? t('sdkShip', { ship: status.ship.name }) : status.inGame ? t('sdkNoShip') : t('sdkMenu')}</span>
          <span>{t('sdkActions', { n: String(status.actions) })}</span>
          {#if status.actionsBlocked}<span class="blocked">{t('sdkBlocked')}</span>{/if}
          {#if switches.length}
            <span class="switches" aria-label={t('sdkSwitches')}>
              {#each switches as s (s.id)}<span class:on={s.on}>{s.label}: {s.on ? t('sdkOn') : t('sdkOffShort')}</span>{/each}
            </span>
          {/if}
        {/if}
      </div>
    {/if}

    <ol>
      <li>{t('sdkStep1')}</li>
      <li>{t('sdkStep2')}</li>
      <li>{t('sdkStepActions')}</li>
      <li>{t('sdkStep3')}</li>
    </ol>
    <form
      class="row"
      onsubmit={(e) => {
        e.preventDefault();
        if (passphrase.trim()) set(passphrase);
      }}
    >
      <input
        type={show ? 'text' : 'password'}
        bind:value={passphrase}
        placeholder={status?.configured ? t('sdkReplace') : t('sdkPassphrase')}
        aria-label={t('sdkPassphrase')}
        autocomplete="off"
        spellcheck="false"
      />
      <button type="button" onclick={() => (show = !show)}>{show ? t('sdkHide') : t('sdkShow')}</button>
      <button class="primary" disabled={busy || !passphrase.trim()}>{t('sdkConnect')}</button>
    </form>
    {#if error}<p class="err">{error}</p>{/if}

    <p class="small">{t('sdkPrivacy')}</p>
    <p class="small">{t('sdkUnofficial')}</p>
    {#if status?.configured}
      <div><button onclick={() => set(null)} disabled={busy}>{t('sdkDisconnect')}</button></div>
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
  p {
    margin: 0;
    line-height: 1.45;
  }
  ol {
    margin: 0;
    padding-left: 1.3em;
    display: flex;
    flex-direction: column;
    gap: 6px;
    line-height: 1.4;
  }
  .icon {
    width: 34px;
    height: 34px;
    padding: 0;
    border-radius: 50%;
    display: grid;
    place-items: center;
  }
  .state {
    --tone: var(--label-2);
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 12px 14px;
    border-radius: var(--r-lg);
    background: color-mix(in srgb, var(--tone) 13%, transparent);
    font-size: 0.9rem;
  }
  .blocked {
    color: var(--orange);
  }
  .switches {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-top: 6px;
  }
  .switches span {
    padding: 3px 9px;
    border-radius: 999px;
    background: var(--fill);
    color: var(--label-2);
    font-size: 0.8rem;
  }
  .switches .on {
    background: color-mix(in srgb, var(--green) 24%, transparent);
    color: var(--text);
  }
  .state strong {
    color: var(--tone);
  }
  .state.good {
    --tone: var(--green);
  }
  .state.warn {
    --tone: var(--orange);
  }
  .state.bad {
    --tone: var(--red);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .row input {
    flex: 1;
    min-width: 12em;
    padding: 9px 10px;
  }
  .small {
    font-size: 0.82rem;
    color: var(--label-2);
  }
  .err {
    color: var(--red);
    font-size: 0.85rem;
  }
</style>
