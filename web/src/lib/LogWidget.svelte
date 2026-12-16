<script lang="ts">
  // Live-Anzeige aus der Game.log: Schiff, Ort, Statistik der Sitzung, letzte Ereignisse.
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  import { EVENT_STYLE, ago, duration, eventText, placeName, shipByChannelName, shipClassOf } from './game';
  import { findShip } from './ships';
  import type { GameState } from './types';

  let {
    game,
    enabled = true,
    compact = false,
    onsetup,
  }: { game: GameState | null; enabled?: boolean; compact?: boolean; onsetup?: () => void } = $props();

  // Uhr für „vor 5 Min.“ und die Spielzeit.
  let now = $state(Date.now());
  $effect(() => {
    const id = setInterval(() => (now = Date.now()), 20_000);
    return () => clearInterval(id);
  });

  const cls = $derived(shipClassOf(game?.ship));
  const shipName = $derived(findShip(cls)?.name ?? shipByChannelName(game?.ship?.name)?.name ?? game?.ship?.name ?? cls ?? null);
  const s = $derived(game?.session);
  const stats = $derived(
    s
      ? [
          { label: t('statPlaytime'), value: duration(s.started, now) },
          { label: t('statDeaths'), value: s.deaths },
          { label: t('statKills'), value: s.kills + s.shipsDestroyed },
          { label: t('statShipsLost'), value: s.shipsLost },
          { label: t('statContracts'), value: s.contractsFailed ? `${s.contractsDone} / ${s.contractsFailed}✗` : s.contractsDone },
          { label: t('statJumps'), value: s.jumps },
        ]
      : [],
  );
  const events = $derived((game?.events ?? []).slice(0, compact ? 6 : 12));
</script>

<div class="log" class:compact>
  {#if !enabled}
    <p class="hint">{t('logOff')}</p>
  {:else if !game?.logPath}
    <div class="setup">
      <Icon name="ship" size={26} />
      <div>
        <strong>{t('logNoFile')}</strong>
        <p class="hint">{t('logNoFileText')}</p>
      </div>
      {#if onsetup}<button class="primary" onclick={onsetup}>{t('logSetFolder')}</button>{/if}
    </div>
  {:else}
    <div class="now">
      <div class="shipcard" class:none={!game.ship}>
        <Icon name="ship" size={22} />
        <div class="shipinfo">
          <strong>{game.ship ? shipName : t('logOnFoot')}</strong>
          {#if game.ship}<span class="sub">{game.ship.pilot ? t('logPilot') : t('logAboard')}</span>{/if}
        </div>
      </div>
      <div class="chips">
        {#if game.armistice}<span class="chip good">{t('logArmistice')}</span>{/if}
        {#if game.monitored !== null}<span class="chip" class:warn={!game.monitored}>{game.monitored ? t('logMonitored') : t('logUnmonitored')}</span>{/if}
        {#if game.jurisdiction}<span class="chip">{game.jurisdiction}</span>{/if}
        {#if game.quantum}<span class="chip accent"><Icon name="quantum" size={13} /> {placeName(game.quantum)}</span>{/if}
      </div>
    </div>

    <div class="stats" aria-label={t('logSession')}>
      {#each stats as st}
        <div class="stat"><span class="v">{st.value}</span><span class="l">{st.label}</span></div>
      {/each}
    </div>

    {#if events.length}
      <ul class="events" aria-label={t('logRecent')}>
        {#each events as e, i (`${i}|${e.time}|${e.kind}`)}
          {@const style = EVENT_STYLE[e.kind] ?? { icon: 'other', tone: 'info' }}
          <li class={style.tone}>
            <span class="ic"><Icon name={style.icon} size={15} /></span>
            <span class="txt">{eventText(e)}</span>
            <span class="when">{ago(e.time, now)}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="hint">{t('logNoEvents')}</p>
    {/if}
  {/if}
</div>

<style>
  .log {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .setup {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 16px;
    border-radius: var(--r-lg);
    background: var(--card);
    box-shadow: var(--shadow), inset 0 0.5px 0 var(--separator);
    color: var(--accent);
    flex-wrap: wrap;
  }
  .setup div {
    flex: 1;
    min-width: 14em;
    color: var(--text);
  }
  .setup p {
    margin: 4px 0 0;
    font-size: 0.85rem;
  }
  .now {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .shipcard {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    border-radius: var(--r-lg);
    background: var(--tint);
    color: var(--accent);
    min-width: 0;
  }
  .shipcard.none {
    background: var(--fill);
    color: var(--label-2);
  }
  .shipinfo {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .shipinfo strong {
    color: var(--text);
    font-size: 1.05rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sub {
    font-size: 0.75rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 5px 11px;
    border-radius: 999px;
    background: var(--fill);
    color: var(--label-2);
    font-size: 0.8rem;
    font-weight: 600;
  }
  .chip.good {
    background: color-mix(in srgb, var(--green) 16%, transparent);
    color: var(--green);
  }
  .chip.warn {
    background: color-mix(in srgb, var(--orange) 16%, transparent);
    color: var(--orange);
  }
  .chip.accent {
    background: var(--tint);
    color: var(--accent);
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 8px;
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 10px 12px;
    border-radius: var(--r-sm);
    background: var(--card);
    box-shadow: inset 0 0.5px 0 var(--separator);
  }
  .stat .v {
    font-size: 1.35rem;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }
  .stat .l {
    font-size: 0.75rem;
    color: var(--label-2);
  }
  .events {
    list-style: none;
    margin: 0;
    padding: 4px 0;
    border-radius: var(--r-lg);
    background: var(--card);
    box-shadow: inset 0 0.5px 0 var(--separator);
  }
  .events li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 14px;
    font-size: 0.88rem;
  }
  .events li + li {
    border-top: 0.5px solid var(--separator);
  }
  .ic {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--fill);
    color: var(--label-2);
    flex: none;
  }
  .good .ic {
    color: var(--green);
    background: color-mix(in srgb, var(--green) 15%, transparent);
  }
  .bad .ic {
    color: var(--red);
    background: color-mix(in srgb, var(--red) 15%, transparent);
  }
  .warn .ic {
    color: var(--orange);
    background: color-mix(in srgb, var(--orange) 15%, transparent);
  }
  .txt {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .when {
    color: var(--label-3);
    font-size: 0.75rem;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .hint {
    margin: 0;
    font-size: 0.85rem;
  }
  .compact .stats {
    grid-template-columns: repeat(3, 1fr);
  }
</style>
