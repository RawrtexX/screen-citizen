<script lang="ts">
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';
  import { lang, setLang, t } from './i18n.svelte';

  let {
    onclose,
    onconnect,
    onkeys,
    onedit,
    onsettings,
    gameFound = null,
  }: { onclose: () => void; onconnect: () => void; onkeys: () => void; onedit: () => void; onsettings: () => void; gameFound?: boolean | null } = $props();

  const steps = $derived([
    gameFound
      ? { icon: 'check', title: t('welcomeGameTitle'), text: t('welcomeGameFound'), ok: true }
      : { icon: 'ship', title: t('welcomeGameTitle'), text: gameFound === false ? t('welcomeGameMissing') : t('setGameSearching'), action: onsettings, cta: t('logSetFolder') },
    { icon: 'keyboard', title: t('welcomeKeysTitle'), text: t('welcomeKeysText'), action: onkeys, cta: t('importKeys') },
    { icon: 'connect', title: t('welcomeConnectTitle'), text: t('welcomeConnectText'), action: onconnect, cta: t('connectDevice') },
    { icon: 'ship', title: t('welcomeShipTitle'), text: t('welcomeShipText') },
    { icon: 'edit', title: t('welcomeEditTitle'), text: t('welcomeEditText'), action: onedit, cta: t('editLayout') },
  ]);
</script>

<div class="backdrop" role="presentation" onclick={onclose}>
  <div class="dialog" role="dialog" aria-label={t('welcomeTitle')} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
    <div class="hero">
      <Logo size={56} />
      <div>
        <h2>{t('welcomeTitle')}</h2>
        <p>{t('welcomeText')}</p>
      </div>
      <div class="lang">
        <button class:on={lang() === 'de'} onclick={() => setLang('de')}>DE</button>
        <button class:on={lang() === 'en'} onclick={() => setLang('en')}>EN</button>
      </div>
    </div>
    <ol>
      {#each steps as s, i}
        <li>
          <span class="num">{i + 1}</span>
          <span class="ic"><Icon name={s.icon} size={26} /></span>
          <div class="txt"><strong>{s.title}</strong><span>{s.text}</span></div>
          {#if 'ok' in s}
            <span class="okmark"><Icon name="check" size={22} /></span>
          {:else if s.action}
            <button onclick={() => { onclose(); s.action!(); }}>{s.cta}</button>
          {/if}
        </li>
      {/each}
    </ol>
    <div class="foot">
      <span class="hint">{t('welcomeHint')}</span>
      <button class="primary" onclick={onclose}>{t('welcomeGo')}</button>
    </div>
  </div>
</div>

<style>
  .okmark {
    color: var(--green);
    display: grid;
    place-items: center;
    padding: 0 8px;
  }
  .dialog {
    padding: 22px;
    width: min(640px, 96vw);
    max-height: 92vh;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .hero {
    display: flex;
    gap: 16px;
    align-items: center;
  }
  .hero > div:nth-child(2) {
    flex: 1;
  }
  h2 {
    margin: 0 0 4px;
    font-size: 1.4rem;
  }
  p {
    margin: 0;
    opacity: 0.8;
    line-height: 1.4;
  }
  .lang {
    display: flex;
    gap: 4px;
    align-self: flex-start;
  }
  .lang button {
    padding: 4px 12px;
    font-size: 0.85rem;
    color: var(--label-2);
  }
  .lang button.on {
    opacity: 1;
    background: var(--accent);
    color: var(--bg);
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  li {
    display: grid;
    grid-template-columns: auto auto 1fr auto;
    align-items: center;
    gap: 12px;
    padding: 12px;
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--bg) 55%, transparent);
  }
  .num {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-weight: 700;
    font-size: 0.85rem;
    background: var(--accent);
    color: var(--bg);
  }
  .ic {
    color: var(--accent);
    display: grid;
  }
  .txt {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .txt span {
    font-size: 0.85rem;
    color: var(--label-2);
    line-height: 1.35;
  }
  button {
    padding: 8px 12px;
    white-space: nowrap;
  }
  .primary {
    font-weight: 700;
    padding: 10px 20px;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .hint {
    font-size: 0.8rem;
    color: var(--label-2);
  }
  @media (max-width: 520px) {
    li {
      grid-template-columns: auto 1fr;
    }
    .ic {
      display: none;
    }
    li button {
      grid-column: 1 / -1;
    }
  }
</style>
