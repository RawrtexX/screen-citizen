<script lang="ts">
  import { feedback } from './prefs.svelte';
  import Icon from './Icon.svelte';
  import { t, type Key } from './i18n.svelte';
  import { clamp, initialLevels, step, used, type Levels } from './power';
  import type { PowerModule } from './types';
  import { itemIndex } from './ships';

  let {
    module,
    storageKey,
    send,
  }: { module: PowerModule; storageKey: string; send: (buttonId: string) => boolean } = $props();

  function load(): Levels {
    try {
      const saved = JSON.parse(localStorage.getItem(storageKey) ?? 'null');
      return saved ? clamp(module, saved) : initialLevels(module);
    } catch {
      return initialLevels(module);
    }
  }

  let levels = $state<Levels>(load());
  let flash = $state<string | null>(null);

  $effect(() => {
    // Neu laden, wenn ein anderes Layout/Modul angezeigt wird oder sich Werte ändern.
    storageKey;
    levels = load();
  });

  function save() {
    localStorage.setItem(storageKey, JSON.stringify(levels));
  }

  function change(id: string, delta: 1 | -1) {
    const c = module.components.find((c) => c.id === id)!;
    const key = delta > 0 ? c.up : c.down;
    if (!key) {
      blink(id, t('powerNoKey'));
      return;
    }
    const r = step(module, levels, id, delta);
    // Taste wird immer gesendet: der echte Stand im Spiel kann von der Anzeige abweichen.
    if (!send(`${id}.${delta > 0 ? 'up' : 'down'}`)) return;
    feedback();
    if (r.changed) {
      levels = r.levels;
      save();
    } else if (r.reason === 'full') blink(id, t('powerFull'));
  }

  function reset() {
    if (module.reset && !send(`${module.id}.reset`)) return;
    levels = initialLevels(module);
    save();
  }

  let flashTimer: ReturnType<typeof setTimeout>;
  function blink(id: string, msg: string) {
    flash = `${id}:${msg}`;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flash = null), 1200);
  }

  const total = $derived(used(module, levels));

  function compLabel(c: { id: string; label: string; icon: string }): string {
    if (c.label) return c.label;
    const n = itemIndex(c);
    const k = `comp_${c.icon || 'other'}${n !== undefined ? '_one' : ''}` as Key;
    let name: string;
    try {
      name = t(k);
    } catch {
      name = c.icon;
    }
    return n !== undefined ? `${name} ${n + 1}` : name;
  }
</script>

<div class="power">
  <div class="summary">
    <span class="title">{t('power')}</span>
    <div class="totalbar" role="meter" aria-valuemin="0" aria-valuemax={module.total} aria-valuenow={total}>
      {#each Array(module.total) as _, i}
        <span class="seg" class:on={i < total}></span>
      {/each}
    </div>
    <span class="count">{total} / {module.total}</span>
    <button class="reset" onclick={reset}>{t('powerReset')}</button>
  </div>

  <div class="cols">
    {#each module.components as c (c.id)}
      {@const lvl = levels[c.id] ?? 0}
      <div class="col">
        <button class="pm" disabled={!c.up} onclick={() => change(c.id, 1)} aria-label="+ {compLabel(c)}">+</button>
        <div class="bar" class:blink={flash?.startsWith(`${c.id}:`)}>
          {#each Array(c.max) as _, i}
            <span class="seg" class:on={c.max - 1 - i < lvl}></span>
          {/each}
        </div>
        <div class="lvl">{lvl}/{c.max}</div>
        <Icon name={c.icon} />
        <div class="name">{compLabel(c)}</div>
        <button class="pm" disabled={!c.down} onclick={() => change(c.id, -1)} aria-label="− {compLabel(c)}">−</button>
      </div>
    {/each}
  </div>
  {#if flash}<div class="flash">{flash.split(':').slice(1).join(':')}</div>{/if}
  <p class="hint">{t('powerEstimate')}</p>
</div>

<style>
  .power {
    position: relative;
    padding: 16px 18px 14px;
    border-radius: var(--r-lg);
    background:
      radial-gradient(120% 80% at 50% 0%, color-mix(in srgb, var(--accent) 7%, transparent), transparent 70%),
      var(--card);
    box-shadow: var(--shadow), inset 0 0.5px 0 color-mix(in srgb, var(--text) 14%, transparent), inset 0 0 0 0.5px var(--separator);
  }
  .summary {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 18px;
  }
  .title {
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--accent);
    text-shadow: var(--glow);
  }
  .totalbar {
    flex: 1;
    display: flex;
    gap: 3px;
    height: 10px;
  }
  .totalbar .seg {
    flex: 1;
    border-radius: 3px;
  }
  .totalbar .seg:first-child {
    border-radius: 6px 3px 3px 6px;
  }
  .totalbar .seg:last-child {
    border-radius: 3px 6px 6px 3px;
  }
  .count {
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    font-size: 1.05rem;
    min-width: 4.5em;
    text-align: right;
    letter-spacing: -0.01em;
  }
  .seg {
    display: block;
    border-radius: 4px;
    background: var(--fill);
    transition: background-color 240ms var(--ease), box-shadow 240ms var(--ease);
  }
  .seg.on {
    background: linear-gradient(180deg, color-mix(in srgb, var(--accent) 80%, white), var(--accent));
    box-shadow: 0 0 10px color-mix(in srgb, var(--accent) 55%, transparent);
  }
  .cols {
    display: flex;
    gap: 10px;
    justify-content: space-around;
    overflow-x: auto;
  }
  .col {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    min-width: 76px;
    flex: 1;
    color: var(--label-2);
  }
  .bar {
    display: flex;
    flex-direction: column;
    gap: 3px;
    width: 38px;
    height: 180px;
    padding: 3px;
    border-radius: 10px;
    background: rgb(0 0 0 / 0.25);
    box-shadow: inset 0 0 0 0.5px var(--separator);
  }
  .bar .seg {
    flex: 1;
  }
  .bar.blink {
    animation: shake 360ms var(--ease);
    box-shadow: inset 0 0 0 1px var(--red);
  }
  @keyframes shake {
    25% {
      transform: translateX(-3px);
    }
    75% {
      transform: translateX(3px);
    }
  }
  .lvl {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .name {
    font-size: 0.78rem;
    text-align: center;
  }
  .pm {
    width: 54px;
    height: 54px;
    padding: 0;
    border-radius: 50%;
    font-size: 1.6rem;
    font-weight: 400;
    line-height: 1;
    background: var(--fill-2);
    color: var(--text);
    touch-action: manipulation;
    box-shadow: inset 0 0.5px 0 color-mix(in srgb, var(--text) 15%, transparent);
  }
  .pm:active:not(:disabled) {
    background: var(--tint-2);
    color: var(--accent);
    transform: scale(0.92);
  }
  .reset {
    padding: 7px 14px;
    border-radius: 999px;
    font-size: 0.85rem;
  }
  .hint {
    font-size: 0.75rem;
    color: var(--label-3);
    margin: 14px 0 0;
  }
  .flash {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    padding: 10px 18px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--surface) 85%, transparent);
    -webkit-backdrop-filter: blur(24px);
    backdrop-filter: blur(24px);
    box-shadow: var(--shadow-sheet), inset 0 0 0 1px color-mix(in srgb, var(--red) 60%, transparent);
    font-weight: 500;
    animation: sheet-in 260ms var(--spring);
  }
</style>
