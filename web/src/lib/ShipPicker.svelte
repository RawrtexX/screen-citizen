<script lang="ts">
  import { t } from './i18n.svelte';
  import { searchShips, type ShipPower } from './ships';

  let {
    onpick,
    current = null,
    label,
  }: { onpick: (ship: ShipPower) => void; current?: ShipPower | null; label: string } = $props();

  let query = $state('');
  const results = $derived(searchShips(query, 8));

  function pick(s: ShipPower) {
    onpick(s);
    query = '';
  }
</script>

<div class="picker">
  <input bind:value={query} placeholder={t('shipSearch')} aria-label={t('shipSearch')} />
  {#if current}
    <button type="button" onclick={() => pick(current!)} title={t('shipCurrent')}>⌖ {current.name}</button>
  {/if}
  {#if results.length}
    <ul>
      {#each results as s (s.class)}
        <li>
          <button type="button" onclick={() => pick(s)}>
            <span>{s.name}</span><small>{s.maker} · {s.total} ⚡</small>
            <em>{label}</em>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .picker {
    position: relative;
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    align-items: center;
  }
  input {
    padding: 5px 8px;
    min-width: 14em;
  }
  button {
    padding: 5px 10px;
  }
  ul {
    position: absolute;
    top: 100%;
    left: 0;
    z-index: 20;
    list-style: none;
    margin: 4px 0 0;
    padding: 4px;
    min-width: 22em;
    max-height: 18em;
    overflow-y: auto;
    background: color-mix(in srgb, var(--surface) 88%, transparent);
    -webkit-backdrop-filter: blur(30px) saturate(180%);
    backdrop-filter: blur(30px) saturate(180%);
    border-radius: var(--r-sm);
    box-shadow: var(--shadow-sheet);
    animation: sheet-in 220ms var(--ease);
  }
  li button {
    width: 100%;
    display: grid;
    grid-template-columns: 1fr auto;
    text-align: left;
    gap: 0 8px;
    padding: 7px 10px;
    border-radius: 8px;
    background: transparent;
  }
  li button:hover {
    background: var(--tint);
  }
  small {
    grid-column: 1;
    color: var(--label-3);
  }
  em {
    grid-row: 1 / span 2;
    grid-column: 2;
    align-self: center;
    font-style: normal;
    color: var(--accent);
    font-size: 0.8em;
  }
</style>
