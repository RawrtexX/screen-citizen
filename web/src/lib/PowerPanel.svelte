<script lang="ts">
  import Icon from './Icon.svelte';
  import { t, type Key } from './i18n.svelte';
  import { clamp, initialLevels, step, used, type Levels } from './power';
  import type { PowerModule } from './types';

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
    navigator.vibrate?.(10);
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

  function compLabel(label: string, icon: string): string {
    if (label) return label;
    const k = `comp_${icon || 'other'}` as Key;
    try {
      return t(k);
    } catch {
      return icon;
    }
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
        <button class="pm" disabled={!c.up} onpointerdown={(e) => { e.preventDefault(); change(c.id, 1); }} aria-label="+ {compLabel(c.label, c.icon)}">+</button>
        <div class="bar" class:blink={flash?.startsWith(`${c.id}:`)}>
          {#each Array(c.max) as _, i}
            <span class="seg" class:on={c.max - 1 - i < lvl}></span>
          {/each}
        </div>
        <div class="lvl">{lvl}/{c.max}</div>
        <Icon name={c.icon} />
        <div class="name">{compLabel(c.label, c.icon)}</div>
        <button class="pm" disabled={!c.down} onpointerdown={(e) => { e.preventDefault(); change(c.id, -1); }} aria-label="− {compLabel(c.label, c.icon)}">−</button>
      </div>
    {/each}
  </div>
  {#if flash}<div class="flash">{flash.split(':').slice(1).join(':')}</div>{/if}
  <p class="hint">{t('powerEstimate')}</p>
</div>

<style>
  .power {
    background: var(--surface);
    border: 2px solid color-mix(in srgb, var(--accent) 45%, transparent);
    border-radius: var(--radius);
    padding: 12px;
    position: relative;
  }
  .summary {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }
  .title {
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .totalbar {
    flex: 1;
    display: flex;
    gap: 3px;
    height: 16px;
  }
  .totalbar .seg {
    flex: 1;
  }
  .count {
    font-variant-numeric: tabular-nums;
    min-width: 4.5em;
    text-align: right;
  }
  .seg {
    display: block;
    border-radius: 2px;
    background: color-mix(in srgb, var(--text) 12%, transparent);
  }
  .seg.on {
    background: var(--accent);
    box-shadow: 0 0 6px color-mix(in srgb, var(--accent) 60%, transparent);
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
    gap: 6px;
    min-width: 72px;
    flex: 1;
  }
  .bar {
    display: flex;
    flex-direction: column;
    gap: 3px;
    width: 34px;
    height: 180px;
  }
  .bar .seg {
    flex: 1;
  }
  .bar.blink .seg {
    outline: 1px solid #ff5b5b;
  }
  .lvl {
    font-size: 0.8rem;
    opacity: 0.7;
    font-variant-numeric: tabular-nums;
  }
  .name {
    font-size: 0.8rem;
    text-align: center;
  }
  .pm {
    width: 100%;
    max-width: 90px;
    height: 52px;
    font-size: 1.6rem;
    border-radius: var(--radius);
    border: 2px solid color-mix(in srgb, var(--accent) 50%, transparent);
    background: color-mix(in srgb, var(--accent) 10%, var(--surface));
    touch-action: none;
  }
  .pm:active {
    background: color-mix(in srgb, var(--accent) 35%, var(--surface));
  }
  .pm:disabled {
    opacity: 0.3;
  }
  .reset {
    padding: 8px 14px;
    border-radius: var(--radius);
    border: 1px solid var(--accent);
    background: transparent;
  }
  .hint {
    font-size: 0.72rem;
    opacity: 0.55;
    margin: 10px 0 0;
  }
  .flash {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    background: var(--bg);
    border: 1px solid #ff5b5b;
    padding: 8px 14px;
    border-radius: var(--radius);
  }
</style>
