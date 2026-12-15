<script lang="ts">
  // Beste Handelsrouten für Laderaum und Budget (Daten von UEX).
  import { lang, t } from './i18n.svelte';
  import { bestRoutes, loadMarket, money, systems, type Market } from './uex';

  let { storageKey, shipCargo = null }: { storageKey: string; shipCargo?: number | null } = $props();

  type Saved = { cargo: number; budget: number; system: string };
  function load(): Saved {
    try {
      const v = JSON.parse(localStorage.getItem(storageKey) ?? '{}') as Partial<Saved>;
      return { cargo: v.cargo ?? shipCargo ?? 32, budget: v.budget ?? 100_000, system: v.system ?? '' };
    } catch {
      return { cargo: shipCargo ?? 32, budget: 100_000, system: '' };
    }
  }
  const form = $state<Saved>(load());
  $effect(() => {
    localStorage.setItem(storageKey, JSON.stringify(form));
  });

  let market = $state<Market | null>(null);
  let error = $state(false);
  let loading = $state(false);

  async function refresh(force = false) {
    loading = true;
    error = false;
    try {
      market = await loadMarket(force);
    } catch {
      error = true;
    } finally {
      loading = false;
    }
  }
  $effect(() => {
    refresh();
  });

  const routes = $derived(market ? bestRoutes(market, { cargo: form.cargo, budget: form.budget, system: form.system || undefined }) : []);
  const time = $derived(market ? new Date(market.loaded).toLocaleTimeString(lang() === 'de' ? 'de-DE' : 'en-US', { hour: '2-digit', minute: '2-digit' }) : '');
</script>

<div class="trade">
  <div class="form">
    <label>{t('tradeCargo')} <input type="number" min="1" max="100000" inputmode="numeric" bind:value={form.cargo} /></label>
    <label>{t('tradeBudget')} <input type="number" min="1" step="1000" inputmode="numeric" bind:value={form.budget} /></label>
    <label
      >{t('tradeSystem')}
      <select bind:value={form.system}>
        <option value="">{t('tradeAll')}</option>
        {#each market ? systems(market) : [] as s}<option value={s}>{s}</option>{/each}
      </select>
    </label>
    {#if shipCargo && shipCargo !== form.cargo}
      <button class="ghost" onclick={() => (form.cargo = shipCargo!)}>{t('tradeUseShip', { scu: String(shipCargo) })}</button>
    {/if}
  </div>

  {#if error}
    <p class="msg bad">{t('tradeError')} <button onclick={() => refresh(true)}>{t('tradeRefresh')}</button></p>
  {:else if !market}
    <p class="msg">{t('tradeLoading')}</p>
  {:else if !routes.length}
    <p class="msg">{t('tradeNone')}</p>
  {:else}
    <ol class="routes">
      {#each routes as r, i (r.commodity.id + '-' + r.from.id + '-' + r.to.id)}
        <li>
          <div class="top">
            <span class="rank">{i + 1}</span>
            <strong class="ware">{r.commodity.name}</strong>
            <span class="units">{t('tradeUnits', { n: String(r.units) })}</span>
            <span class="profit">+{money(r.profit, lang())}</span>
          </div>
          <div class="legs">
            <div class="leg"><span class="tag buy">{t('tradeBuy')}</span><span class="where">{r.from.name}</span><span class="place">{r.from.place}</span><span class="price">{money(r.buy, lang())}</span></div>
            <div class="leg"><span class="tag sell">{t('tradeSell')}</span><span class="where">{r.to.name}</span><span class="place">{r.to.place}</span><span class="price">{money(r.sell, lang())}</span></div>
          </div>
          <div class="foot">{t('tradeInvest')}: {money(r.invest, lang())} aUEC</div>
        </li>
      {/each}
    </ol>
  {/if}
  <p class="source">
    {t('tradeSource')}
    {#if time}· {t('tradeUpdated', { time })}{/if}
    <button class="link" onclick={() => refresh(true)} disabled={loading}>{t('tradeRefresh')}</button>
  </p>
</div>

<style>
  .trade {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .form {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 14px;
    align-items: flex-end;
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
    width: 9em;
    padding: 9px 10px;
    font-size: 1rem;
  }
  .ghost {
    padding: 9px 12px;
    font-size: 0.85rem;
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
  .routes {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 10px;
  }
  .routes li {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px;
    border-radius: var(--r-lg);
    background: var(--card);
    box-shadow: var(--shadow), inset 0 0.5px 0 var(--separator);
  }
  .top {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .rank {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--tint);
    color: var(--accent);
    font-size: 0.75rem;
    font-weight: 700;
    flex: none;
    align-self: center;
  }
  .ware {
    flex: 1;
    font-size: 1rem;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .units {
    color: var(--label-2);
    font-size: 0.8rem;
  }
  .profit {
    color: var(--green);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  .legs {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .leg {
    display: grid;
    grid-template-columns: auto 1fr auto;
    grid-template-areas: 'tag where price' 'tag place price';
    column-gap: 10px;
    align-items: center;
    font-size: 0.85rem;
  }
  .tag {
    grid-area: tag;
    font-size: 0.75rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    padding: 3px 7px;
    border-radius: 6px;
    min-width: 6em;
    text-align: center;
  }
  .tag.buy {
    background: var(--fill);
    color: var(--label-2);
  }
  .tag.sell {
    background: color-mix(in srgb, var(--green) 15%, transparent);
    color: var(--green);
  }
  .where {
    grid-area: where;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .place {
    grid-area: place;
    color: var(--label-3);
    font-size: 0.75rem;
  }
  .price {
    grid-area: price;
    font-variant-numeric: tabular-nums;
    color: var(--label-2);
  }
  .foot {
    font-size: 0.75rem;
    color: var(--label-3);
  }
  .source {
    margin: 0;
    font-size: 0.75rem;
    color: var(--label-3);
  }
  .link {
    padding: 2px 10px;
    font-size: 0.8rem;
    background: transparent;
    color: color-mix(in srgb, var(--accent) 55%, white);
  }
</style>
