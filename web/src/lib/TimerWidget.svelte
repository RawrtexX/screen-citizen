<script lang="ts">
  import Icon from './Icon.svelte';
  import { t } from './i18n.svelte';
  import { formatRemaining, loadTimers, newlyDone, parseMinutes, saveTimers, startTimer, type RunningTimer } from './timers';
  import type { TimerPreset } from './types';

  let { presets, onnotify }: { presets: TimerPreset[]; onnotify: (msg: string) => void } = $props();

  let timers = $state<RunningTimer[]>(loadTimers());
  let now = $state(Date.now());
  let custom = $state('');
  let customLabel = $state('');

  function persist() {
    saveTimers(timers);
  }

  function beep() {
    try {
      const ctx = new AudioContext();
      for (const [i, f] of [880, 1320, 880].entries()) {
        const o = ctx.createOscillator();
        const g = ctx.createGain();
        o.frequency.value = f;
        g.gain.setValueAtTime(0.15, ctx.currentTime + i * 0.25);
        g.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + i * 0.25 + 0.22);
        o.connect(g).connect(ctx.destination);
        o.start(ctx.currentTime + i * 0.25);
        o.stop(ctx.currentTime + i * 0.25 + 0.23);
      }
    } catch {
      /* kein Ton möglich */
    }
  }

  $effect(() => {
    const id = setInterval(() => {
      now = Date.now();
      const done = newlyDone(timers, now);
      if (done.length) {
        timers = timers.map((x) => (done.some((d) => d.id === x.id) ? { ...x, done: true } : x));
        persist();
        for (const d of done) onnotify(t('timerDone', { name: d.label }));
        navigator.vibrate?.([200, 100, 200]);
        beep();
      }
    }, 1000);
    return () => clearInterval(id);
  });

  function start(label: string, minutes: number) {
    timers = startTimer(timers, label, minutes);
    persist();
  }

  function startCustom() {
    const m = parseMinutes(custom);
    if (!m || m > 7 * 24 * 60) {
      onnotify(t('timerInvalid'));
      return;
    }
    start(customLabel.trim() || formatRemaining(m * 60_000), m);
    custom = '';
    customLabel = '';
  }

  function remove(id: string) {
    timers = timers.filter((x) => x.id !== id);
    persist();
  }
</script>

<div class="timer">
  <div class="presets">
    {#each presets as p}
      <button onclick={() => start(p.label, p.minutes)}>
        <Icon name="timer" size={18} />
        <span>{p.label}</span>
        {@const dur = p.minutes >= 60 ? `${+(p.minutes / 60).toFixed(1)} h` : `${p.minutes} min`}
        {#if dur !== p.label}<small>{dur}</small>{/if}
      </button>
    {/each}
  </div>
  <form class="custom" onsubmit={(e) => { e.preventDefault(); startCustom(); }}>
    <input bind:value={customLabel} placeholder={t('timerName')} maxlength="40" />
    <input bind:value={custom} placeholder={t('timerDuration')} inputmode="text" class="dur" />
    <button type="submit" class="go">{t('timerStart')}</button>
  </form>
  {#if timers.length}
    <ul>
      {#each timers as x (x.id)}
        {@const left = x.end - now}
        {@const pct = Math.min(100, Math.max(0, ((now - x.start) / (x.end - x.start)) * 100))}
        <li class:done={left <= 0}>
          <div class="bar" style:width="{pct}%"></div>
          <span class="name">{x.label}</span>
          <span class="left">{left <= 0 ? t('timerFinished') : formatRemaining(left)}</span>
          <button class="x" onclick={() => remove(x.id)} aria-label={t('delete')}><Icon name="close" size={16} /></button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="empty">{t('timerEmpty')}</p>
  {/if}
</div>

<style>
  .timer {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .presets {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 8px;
  }
  .presets button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 12px 8px;
    min-height: 74px;
    border-radius: var(--radius);
    border: 2px solid color-mix(in srgb, var(--accent) 40%, transparent);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-weight: 600;
  }
  .presets button:active {
    transform: scale(0.97);
    background: color-mix(in srgb, var(--accent) 25%, var(--surface));
  }
  small {
    opacity: 0.6;
    font-weight: 400;
  }
  .custom {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  input {
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    border-radius: 8px;
    padding: 8px 10px;
    flex: 1;
    min-width: 8em;
  }
  .dur {
    flex: 0 1 9em;
  }
  .go {
    font: inherit;
    padding: 8px 16px;
    border-radius: 8px;
    border: none;
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--surface);
    overflow: hidden;
  }
  .bar {
    position: absolute;
    inset: 0 auto 0 0;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    transition: width 1s linear;
  }
  .name,
  .left,
  .x {
    position: relative;
  }
  .name {
    flex: 1;
    font-weight: 600;
  }
  .left {
    font-variant-numeric: tabular-nums;
    font-size: 1.25rem;
    font-weight: 700;
    color: var(--accent);
  }
  li.done {
    animation: blink 1s infinite;
  }
  li.done .left {
    color: #3ddc84;
  }
  @keyframes blink {
    50% {
      background: color-mix(in srgb, #3ddc84 25%, var(--surface));
    }
  }
  .x {
    background: none;
    border: none;
    color: var(--text);
    opacity: 0.6;
    padding: 4px;
  }
  .empty {
    margin: 0;
    opacity: 0.5;
    font-size: 0.85rem;
  }
</style>
