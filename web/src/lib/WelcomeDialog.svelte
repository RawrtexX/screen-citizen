<script lang="ts">
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';
  import { lang, setLang, t } from './i18n.svelte';

  let {
    onclose,
    onconnect,
    onkeys,
    onedit,
  }: { onclose: () => void; onconnect: () => void; onkeys: () => void; onedit: () => void } = $props();

  const steps = $derived([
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
          {#if s.action}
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
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.65);
    display: grid;
    place-items: center;
    z-index: 20;
    padding: 12px;
  }
  .dialog {
    background: var(--surface);
    border: 1px solid var(--accent);
    border-radius: calc(var(--radius) + 4px);
    padding: 22px;
    width: min(640px, 96vw);
    max-height: 92vh;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
    box-shadow: 0 20px 60px #000a, 0 0 40px color-mix(in srgb, var(--accent) 15%, transparent);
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
    padding: 4px 8px;
    font-size: 0.8rem;
    opacity: 0.6;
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
    opacity: 0.75;
    line-height: 1.35;
  }
  button {
    font: inherit;
    color: var(--text);
    padding: 8px 12px;
    border-radius: 8px;
    border: 1px solid var(--accent);
    background: transparent;
    white-space: nowrap;
    cursor: pointer;
  }
  .primary {
    background: var(--accent);
    color: var(--bg);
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
    opacity: 0.6;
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
