<script lang="ts">
  // Startseite der Desktop-App: Hier wird gestaltet und nachgeschlagen; gespielt wird am Handy oder Tablet.
  // Oben die Editoren, darunter die Zusatzfunktionen (Handelsrouten, Mining, Schiffsdaten …).
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  import TradeWidget from './TradeWidget.svelte';
  import MiningWidget from './MiningWidget.svelte';
  import LoadoutWidget from './LoadoutWidget.svelte';
  import LogWidget from './LogWidget.svelte';
  import TimerWidget from './TimerWidget.svelte';
  import NotesWidget from './NotesWidget.svelte';
  import ChecklistWidget from './ChecklistWidget.svelte';
  import { sdkText, sdkTone } from './sdk';
  import type { GameState, SdkStatus } from './types';

  let {
    layoutName,
    game,
    gameFound,
    shipClass,
    shipCargo,
    ondesign,
    onkeys,
    onlibrary,
    onconnect,
    sdk,
    onsdk,
    onsetup,
    onnotify,
  }: {
    layoutName: string;
    game: GameState | null;
    gameFound: boolean | null;
    shipClass: string | null;
    shipCargo: number | null;
    ondesign: () => void;
    onkeys: () => void;
    onlibrary: () => void;
    onconnect: () => void;
    sdk: SdkStatus | null;
    onsdk: () => void;
    onsetup: () => void;
    onnotify: (msg: string) => void;
  } = $props();

  type Tool = 'trade' | 'mining' | 'loadout' | 'log' | 'timer' | 'notes' | 'checklist';
  const TOOLS: { id: Tool; label: () => string }[] = [
    { id: 'trade', label: () => t('newTradeGroup') },
    { id: 'mining', label: () => t('newMiningGroup') },
    { id: 'loadout', label: () => t('newLoadoutGroup') },
    { id: 'log', label: () => t('newLogGroup') },
    { id: 'timer', label: () => t('newTimerGroup') },
    { id: 'notes', label: () => t('newNotesGroup') },
    { id: 'checklist', label: () => t('newChecklistGroup') },
  ];
  let tool = $state<Tool>((localStorage.getItem('sc-desktop-tool') as Tool) || 'trade');
  $effect(() => localStorage.setItem('sc-desktop-tool', tool));
  const TIMERS = [
    { label: '5 min', minutes: 5 },
    { label: '15 min', minutes: 15 },
    { label: '1 h', minutes: 60 },
  ];
</script>

<main class="home">
  <section class="editors" aria-label={t('dhEditors')}>
    <h2>{t('dhEditors')}</h2>
    <div class="cards">
      <button class="card main" onclick={ondesign}>
        <Icon name="phone" size={28} />
        <strong>{t('dhDesign')}</strong>
        <span>{t('dhDesignSub', { name: layoutName })}</span>
      </button>
      <button class="card" onclick={onlibrary}>
        <Icon name="plus" size={28} />
        <strong>{t('addLayout')}</strong>
        <span>{t('dhLibrarySub')}</span>
      </button>
      <button class="card" onclick={onkeys}>
        <Icon name="keyboard" size={28} />
        <strong>{t('importKeys')}</strong>
        <span>{t('dhKeysSub')}</span>
      </button>
      <button class="card" onclick={onconnect}>
        <Icon name="connect" size={28} />
        <strong>{t('connectDevice')}</strong>
        <span>{t('dhConnectSub')}</span>
      </button>
      <button class="card" onclick={onsdk}>
        <Icon name="ship" size={28} />
        <strong>{t('sdkTitle')}</strong>
        <span>{t('dhSdkSub')}</span>
        {#if sdk?.configured}<span class="sdk {sdkTone(sdk.status)}">{sdkText(sdk.status)}</span>{/if}
      </button>
    </div>
  </section>

  <section class="tools" aria-label={t('dhTools')}>
    <h2>{t('dhTools')}</h2>
    <div class="tabs" role="tablist">
      {#each TOOLS as x (x.id)}
        <button role="tab" aria-selected={tool === x.id} class:cur={tool === x.id} onclick={() => (tool = x.id)}>{x.label()}</button>
      {/each}
    </div>
    <div class="body">
      {#if tool === 'trade'}
        <TradeWidget storageKey="sc-trade/desktop" {shipCargo} />
      {:else if tool === 'mining'}
        <MiningWidget storageKey="sc-mining/desktop" />
      {:else if tool === 'loadout'}
        <LoadoutWidget {shipClass} />
      {:else if tool === 'log'}
        <LogWidget {game} enabled={gameFound !== null || !!game} {onsetup} />
      {:else if tool === 'timer'}
        <TimerWidget presets={TIMERS} {onnotify} />
      {:else if tool === 'notes'}
        <NotesWidget storageKey="sc-notes/desktop" />
      {:else}
        <ChecklistWidget items={['Flight Ready']} storageKey="sc-check/desktop" />
      {/if}
    </div>
  </section>
</main>

<style>
  .home {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 18px max(20px, env(safe-area-inset-right)) 28px max(20px, env(safe-area-inset-left));
    display: flex;
    flex-direction: column;
    gap: 22px;
    max-width: 1100px;
    width: 100%;
    margin: 0 auto;
  }
  h2 {
    margin: 0 0 10px;
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 10px;
  }
  .card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding: 14px 16px;
    text-align: left;
    border-radius: var(--r-lg);
    background: var(--card);
    box-shadow: inset 0 0 0 0.5px var(--separator);
    min-height: 112px;
  }
  .card :global(svg) {
    color: var(--accent);
  }
  .card strong {
    font-weight: 600;
  }
  .card span {
    font-size: 0.8rem;
    color: var(--label-2);
    line-height: 1.35;
  }
  .card .sdk {
    font-weight: 600;
  }
  .card .sdk.good {
    color: var(--green);
  }
  .card .sdk.warn {
    color: var(--orange);
  }
  .card .sdk.bad {
    color: var(--red);
  }
  .card:hover {
    background: color-mix(in srgb, var(--accent) 9%, var(--card));
  }
  .card.main {
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 55%, transparent);
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 12px;
  }
  .tabs button {
    padding: 7px 14px;
    border-radius: 999px;
    font-size: 0.88rem;
  }
  .tabs button.cur {
    background: var(--tint-2);
    color: var(--accent);
  }
  .body {
    min-height: 200px;
  }
</style>
