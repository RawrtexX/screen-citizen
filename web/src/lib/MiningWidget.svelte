<script lang="ts">
  // Mining: Erz wählen → beste Raffinerien, Verkaufsorte und ungefährer Wert (Daten von UEX).
  import { lang, t } from './i18n.svelte';
  import { bestRefineries, bestSells, loadMarket, money, ores, refinedOf, systems, type Market } from './uex';

  let { storageKey }: { storageKey: string } = $props();

  type Saved = { ore: number; scu: number; system: string };
  function load(): Saved {
    try {
      const v = JSON.parse(localStorage.getItem(storageKey) ?? '{}') as Partial<Saved>;
      return { ore: v.ore ?? 0, scu: v.scu ?? 32, system: v.system ?? '' };
    } catch {
      return { ore: 0, scu: 32, system: '' };
    }
  }
  const form = $state<Saved>(load());
  $effect(() => {
    localStorage.setItem(storageKey, JSON.stringify(form));
  });

  let market = $state<Market | null>(null);
  let error = $state(false);
  async function refresh(force = false) {
    error = false;
    try {
      market = await loadMarket(force);
    } catch {
      error = true;
    }
  }
  $effect(() => {
    refresh();
  });

  const list = $derived(market ? ores(market) : []);
  const ore = $derived(list.find((o) => o.id === form.ore) ?? null);
  const refined = $derived(market && ore ? refinedOf(market, ore) : undefined);
  const sys = $derived(form.system || undefined);
  const refineries = $derived(market && ore ? bestRefineries(market, ore.id, 5, sys) : []);
  const sells = $derived(market && refined ? bestSells(market, refined.id, 5, sys) : []);
  const rawSells = $derived(market && ore ? bestSells(market, ore.id, 3, sys) : []);
  const best = $derived(sells[0]?.price ?? 0);
  // Ohne Auswahl: die wertvollsten Erze zum Antippen.
  const top = $derived(
    market
      ? list
          .map((o) => {
            const r = refinedOf(market!, o);
            return { o, price: bestSells(market!, r?.id ?? o.id, 1, sys)[0]?.price ?? 0 };
          })
          .filter((x) => x.price > 0)
          .sort((a, b) => b.price - a.price)
          .slice(0, 8)
      : [],
  );
</script>

<div class="mining">
  <div class="form">
    <label
      >{t('miningOre')}
      <select bind:value={form.ore}>
        <option value={0} disabled>{t('miningPick')}</option>
        {#each list as o (o.id)}<option value={o.id}>{o.name}</option>{/each}
      </select>
    </label>
    <label>{t('miningScu')} <input type="number" min="1" max="10000" inputmode="numeric" bind:value={form.scu} /></label>
    <label
      >{t('tradeSystem')}
      <select bind:value={form.system}>
        <option value="">{t('tradeAll')}</option>
        {#each market ? systems(market) : [] as s}<option value={s}>{s}</option>{/each}
      </select>
    </label>
  </div>

  {#if error}
    <p class="msg bad">{t('tradeError')} <button onclick={() => refresh(true)}>{t('tradeRefresh')}</button></p>
  {:else if !market}
    <p class="msg">{t('tradeLoading')}</p>
  {:else if !ore}
    <p class="msg">{t('miningTop')}</p>
    <div class="top">
      {#each top as x (x.o.id)}
        <button onclick={() => (form.ore = x.o.id)}><span>{x.o.name}</span><small>{money(x.price, lang())}/SCU</small></button>
      {/each}
    </div>
  {:else}
    {#if best}
      <div class="value">{t('miningValue', { value: money(best * form.scu, lang()) })} <small>({refined?.name}, {money(best, lang())}/SCU)</small></div>
    {/if}
    <div class="cols">
      <section>
        <h3>{t('miningRefineries')}</h3>
        {#if refineries.length}
          <ul>
            {#each refineries as r}
              <li><span>{r.terminal}</span><small>{r.system}</small><b class:neg={r.value < 0}>{r.value > 0 ? '+' : ''}{r.value} %</b></li>
            {/each}
          </ul>
        {:else}<p class="hint">{t('miningNoData')}</p>{/if}
      </section>
      <section>
        <h3>{t('miningSell')}</h3>
        {#if sells.length}
          <ul>
            {#each sells as s}
              <li><span>{s.terminal.name}</span><small>{s.terminal.place}</small><b>{money(s.price, lang())}</b></li>
            {/each}
          </ul>
        {:else}<p class="hint">{t('miningNoData')}</p>{/if}
        {#if rawSells.length}
          <h3>{t('miningSellRaw')}</h3>
          <ul>
            {#each rawSells as s}
              <li><span>{s.terminal.name}</span><small>{s.terminal.place}</small><b>{money(s.price, lang())}</b></li>
            {/each}
          </ul>
        {/if}
      </section>
      {#if market.methods.length}
        <section>
          <h3>{t('miningMethods')}</h3>
          <table>
            <thead><tr><th></th><th>{t('miningMethodYield')}</th><th>{t('miningMethodCost')}</th><th>{t('miningMethodSpeed')}</th></tr></thead>
            <tbody>
              {#each market.methods as m}
                <tr><td>{m.name}</td><td>{'●'.repeat(m.yield)}</td><td>{'●'.repeat(m.cost)}</td><td>{'●'.repeat(m.speed)}</td></tr>
              {/each}
            </tbody>
          </table>
        </section>
      {/if}
    </div>
  {/if}
  <p class="source">{t('tradeSource')}</p>
</div>

<style>
  .top {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 8px;
  }
  .top button {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 12px 14px;
    min-height: 56px;
    border-radius: var(--r-sm);
    background: var(--card);
    text-align: left;
  }
  .top small {
    color: var(--label-2);
  }
  .mining {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .form {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 14px;
  }
  .form label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.78rem;
    color: var(--label-2);
  }
  .form input,
  .form select {
    min-width: 9em;
    padding: 9px 10px;
    font-size: 1rem;
  }
  .msg {
    margin: 0;
    padding: 14px;
    border-radius: var(--r-lg);
    background: var(--card);
    color: var(--label-2);
  }
  .msg.bad {
    color: var(--red);
  }
  .value {
    padding: 12px 16px;
    border-radius: var(--r-lg);
    background: color-mix(in srgb, var(--green) 14%, transparent);
    color: var(--green);
    font-weight: 700;
    font-size: 1.1rem;
  }
  .value small {
    font-weight: 500;
    color: var(--label-2);
    font-size: 0.8rem;
  }
  .cols {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 10px;
  }
  section {
    padding: 12px 14px;
    border-radius: var(--r-lg);
    background: var(--card);
    box-shadow: var(--shadow), inset 0 0.5px 0 var(--separator);
  }
  h3 {
    margin: 0 0 6px;
    font-size: 0.72rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--label-2);
  }
  h3:not(:first-child) {
    margin-top: 12px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: grid;
    grid-template-columns: 1fr auto;
    grid-template-areas: 'n v' 's v';
    padding: 6px 0;
    font-size: 0.88rem;
  }
  li + li {
    border-top: 0.5px solid var(--separator);
  }
  li span {
    grid-area: n;
    font-weight: 600;
  }
  li small {
    grid-area: s;
    color: var(--label-3);
  }
  li b {
    grid-area: v;
    align-self: center;
    color: var(--green);
    font-variant-numeric: tabular-nums;
  }
  li b.neg {
    color: var(--red);
  }
  table {
    width: 100%;
    font-size: 0.8rem;
    border-collapse: collapse;
  }
  th {
    text-align: left;
    font-weight: 500;
    color: var(--label-3);
  }
  td {
    padding: 3px 0;
    color: var(--accent);
    letter-spacing: 1px;
  }
  td:first-child {
    color: var(--text);
    letter-spacing: 0;
  }
  .hint {
    margin: 0;
    font-size: 0.8rem;
  }
  .source {
    margin: 0;
    font-size: 0.72rem;
    color: var(--label-3);
  }
</style>
