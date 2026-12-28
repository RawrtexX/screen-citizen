<script lang="ts">
  // Anzeige auf der Handy-Oberfläche: Werte aus der offiziellen Telemetrie, nur zum Ansehen.
  import { t, type Key } from './i18n.svelte';
  import { SAMPLE, WARNINGS, height, remaining, tone } from './displays';
  import type { SdkLive, Show } from './types';

  let { kind, live, sample = false }: { kind: Show; live: SdkLive | null; /** Beispielwerte (im Baukasten). */ sample?: boolean } = $props();

  const r = $derived(sample ? SAMPLE : live?.live ? live.readings : null);
  const faces = $derived(r?.shields?.faces ?? []);
  const FACE_KEYS: Key[] = ['faceFront', 'faceBack', 'faceLeft', 'faceRight'];

  // Restzeit des Auftrags läuft weiter, auch wenn das Spiel nichts Neues meldet.
  let now = $state(Date.now());
  const ends = $derived(kind === 'contract' ? (r?.contract?.endsAtMs ?? null) : null);
  $effect(() => {
    if (ends === null) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });
</script>

{#snippet bar(label: string, value: number)}
  <div class="row">
    <span class="k">{label}</span>
    <span class="track"><span class="fill {tone(value)}" style:width="{value}%"></span></span>
    <span class="v">{value} %</span>
  </div>
{/snippet}

<div class="tile {kind}" class:old={!sample && live?.stale} role="group" aria-label={t(`show_${kind}`)}>
  <span class="head">{t(`show_${kind}`)}</span>
  {#if kind === 'shields' && r?.shields}
    {#if faces.length === 2 || faces.length === 4}
      <div class="faces" class:four={faces.length === 4}>
        {#each faces as f, i}
          <span class="face f{i} {tone(f)}" style:--v="{f}%"><small>{t(FACE_KEYS[i])}</small> {f} %</span>
        {/each}
        <b class="mid">{r.shields.level} %</b>
      </div>
    {:else}
      <b class="big {tone(r.shields.level)}">{r.shields.level} %</b>
      <span class="track"><span class="fill {tone(r.shields.level)}" style:width="{r.shields.level}%"></span></span>
    {/if}
  {:else if kind === 'hull' && r && r.hull !== null}
    <b class="big {tone(r.hull)}">{r.hull} %</b>
    <span class="track"><span class="fill {tone(r.hull)}" style:width="{r.hull}%"></span></span>
  {:else if kind === 'fuel' && r && r.hydrogen !== null}
    {@render bar(t('fuelHydrogen'), r.hydrogen)}
    {#if r.quantumFuel !== null}{@render bar(t('fuelQuantum'), r.quantumFuel)}{/if}
  {:else if kind === 'quantum' && r?.quantum}
    {@const q = r.quantum}
    <b class="mid">{t(`qt_${q.state}`)}</b>
    {#if q.destination}<span class="text">{q.destination}</span>{/if}
    {#if q.state === 'aligning'}
      {@render bar(t('qtSpool'), q.spool)}
      {@render bar(t('qtCalibration'), q.calibration)}
    {:else if q.etaSeconds !== null}
      <span class="time">{remaining(q.etaSeconds)}</span>
    {/if}
  {:else if kind === 'warnings' && r && Object.keys(r.warnings).length}
    <div class="lamps">
      {#each WARNINGS.filter((w) => r.warnings[w]) as w (w)}
        <span class="lamp {r.warnings[w]}">{t(`warn_${w}`)}{#if r.warnings[w] === 'off'}<small>{t('sdkOffShort')}</small>{/if}</span>
      {/each}
    </div>
  {:else if kind === 'contract' && r?.contract}
    {@const c = r.contract}
    <b class="title">{c.title}</b>
    {#if c.objective}<span class="text">{c.objective}</span>{/if}
    <span class="foot">
      {#if c.total}<span>{t('contractDone', { n: String(c.done), m: String(c.total) })}</span>{/if}
      {#if ends !== null}<span class="time">{remaining((ends - now) / 1000)}</span>{/if}
    </span>
  {:else if kind === 'flight' && r?.flight}
    {@const f = r.flight}
    <b class="big">{f.speed} <small>m/s</small></b>
    <span class="foot">
      {#if f.mode}<b class="chip">{f.mode === 'stealth' ? t('modeStealth') : f.mode.toUpperCase()}</b>{/if}
      {#if f.altitude !== null}<span>{t('altitude')} {height(f.altitude)}</span>{/if}
      {#if f.boost !== null}<span class="nowrap">Boost {f.boost} %</span>{/if}
    </span>
  {:else if kind === 'countermeasures' && r?.countermeasures}
    <span class="pair"><span>{t('cmDecoys')}</span><b class:empty={!r.countermeasures.decoys}>{r.countermeasures.decoys}</b></span>
    <span class="pair"><span>{t('cmNoise')}</span><b class:empty={!r.countermeasures.noise}>{r.countermeasures.noise}</b></span>
  {:else if kind === 'vitals' && r?.vitals}
    {@const v = r.vitals}
    {#if v.health !== null}{@render bar(t('vitHealth'), v.health)}{/if}
    {#if v.oxygen !== null}{@render bar(t('vitOxygen'), v.oxygen)}{/if}
    {#if v.food !== null}{@render bar(t('vitFood'), v.food)}{/if}
    {#if v.drink !== null}{@render bar(t('vitDrink'), v.drink)}{/if}
  {:else if kind === 'place' && r?.place}
    {@const p = r.place}
    <b class="title">{p.name ?? t('placeUnknown')}</b>
    {#if p.within}<span class="text">{p.within}</span>{/if}
    <span class="foot">
      {#if p.armistice}<b class="chip">{t('armistice')}</b>{/if}
      {#if p.crimeStat}<b class="chip crime">CrimeStat {p.crimeStat}</b>{/if}
    </span>
  {:else}
    <span class="none">{kind === 'contract' && r ? t('contractNone') : t('showNone')}</span>
  {/if}
</div>

<style>
  .tile {
    container-type: size;
    height: 100%;
    width: 100%;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 3%;
    padding: 6px 10px;
    overflow: hidden;
    border-radius: var(--radius);
    background: var(--card);
    box-shadow: inset 0 0 0 0.5px var(--separator);
    font-size: 12px;
    line-height: 1.2;
    text-align: center;
    transition: opacity 300ms;
  }
  .old {
    opacity: 0.45;
  }
  .head {
    font-size: clamp(11px, 11cqmin, 15px);
    font-weight: 600;
    color: var(--label-2);
  }
  .big {
    font-size: clamp(16px, min(34cqh, 24cqw), 72px);
    font-variant-numeric: tabular-nums;
    line-height: 1.1;
    white-space: nowrap;
  }
  .mid,
  .title {
    font-size: clamp(12px, 15cqmin, 26px);
  }
  .title,
  .text {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }
  .text {
    font-size: clamp(12px, 12cqmin, 19px);
    color: var(--label-2);
  }
  .time {
    font-size: clamp(12px, 17cqmin, 34px);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .foot {
    display: flex;
    justify-content: center;
    align-items: baseline;
    gap: 1.2em;
    font-size: clamp(12px, 12cqmin, 19px);
  }
  .foot {
    flex-wrap: wrap;
    column-gap: 1em;
    row-gap: 2px;
  }
  .foot:empty {
    display: none;
  }
  .big small {
    font-size: 0.5em;
    font-weight: 600;
    color: var(--label-2);
  }
  .nowrap {
    white-space: nowrap;
  }
  .chip {
    padding: 0.1em 0.6em;
    border-radius: 999px;
    background: var(--fill);
  }
  .chip.crime {
    background: var(--red);
    color: #000;
  }
  .pair {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
    font-size: clamp(12px, min(13cqmin, 9cqw), 19px);
    color: var(--label-2);
  }
  .pair b {
    font-size: 1.7em;
    line-height: 1.1;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .pair b.empty {
    color: var(--red-text);
  }
  .none {
    color: var(--label-2);
    font-size: clamp(12px, 12cqmin, 17px);
  }
  .track {
    display: block;
    flex: 1;
    max-height: 14px;
    min-height: 6px;
    border-radius: 999px;
    background: var(--fill);
    overflow: hidden;
  }
  .fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width 200ms linear;
  }
  .fill.warn {
    background: var(--yellow);
  }
  .fill.bad {
    background: var(--red);
  }
  .big.warn {
    color: var(--yellow);
  }
  .big.bad {
    color: var(--red-text);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: clamp(12px, min(14cqmin, 7.5cqw), 19px);
  }
  .row .k {
    width: 34%;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--label-2);
  }
  .row .v {
    min-width: 3.4em;
    text-align: right;
    font-variant-numeric: tabular-nums;
    font-weight: 600;
  }
  .row .track {
    height: 10px;
  }
  /* Schmal (Handy hochkant): Zahl vor Balken. */
  @container (max-width: 230px) {
    .row {
      justify-content: space-between;
      font-size: 12px;
    }
    .row .track {
      display: none;
    }
    .row .k {
      width: auto;
    }
  }
  .faces {
    flex: 1;
    min-height: 0;
    display: grid;
    gap: 4px;
    grid-template-columns: 1fr;
    grid-template-rows: 1fr auto 1fr;
    align-items: stretch;
  }
  .faces.four {
    grid-template-columns: 1fr 1fr 1fr;
    grid-template-rows: 1fr 1fr 1fr;
  }
  .face {
    --c: var(--accent);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.4em;
    flex-wrap: wrap;
    min-width: 0;
    border-radius: 8px;
    font-size: clamp(11px, 9cqmin, 18px);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    background: linear-gradient(90deg, color-mix(in srgb, var(--c) 42%, transparent) var(--v), var(--fill) var(--v));
  }
  .face small {
    font-size: 0.85em;
    font-weight: 500;
  }
  .face.warn {
    --c: var(--yellow);
  }
  .face.bad {
    --c: var(--red);
  }
  .f0 {
    grid-row: 1;
    grid-column: 1 / -1;
  }
  .f1 {
    grid-row: 3;
    grid-column: 1 / -1;
  }
  .f2 {
    grid-row: 2;
    grid-column: 1;
  }
  .f3 {
    grid-row: 2;
    grid-column: 3;
  }
  .faces .mid {
    grid-row: 2;
    grid-column: 1 / -1;
    align-self: center;
  }
  .faces.four .mid {
    grid-column: 2;
  }
  .lamps {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(max(56px, 19cqw), 1fr));
    grid-auto-rows: 1fr;
    gap: 4px;
  }
  .lamp {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-width: 0;
    border-radius: 7px;
    font-size: clamp(11px, 11cqmin, 16px);
    background: var(--fill);
    color: var(--label-2);
  }
  .lamp.minor {
    background: var(--yellow);
    color: #000;
    font-weight: 700;
  }
  .lamp.major {
    background: var(--red);
    color: #000;
    font-weight: 700;
  }
</style>
