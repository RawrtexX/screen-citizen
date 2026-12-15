<script lang="ts">
  // Standardausstattung und Kennzahlen des erkannten Schiffs (Star Citizen Wiki).
  import Icon from './Icon.svelte';
  import { lang, t, type Key } from './i18n.svelte';
  import { findShip, shipData } from './ships';
  import { loadLoadouts, type Loadout } from './loadouts';

  let { shipClass }: { shipClass: string | null } = $props();

  let all = $state<Record<string, Loadout> | null>(null);
  $effect(() => {
    loadLoadouts().then((l) => (all = l));
  });

  const ship = $derived(findShip(shipClass));
  const data = $derived(all && shipClass ? (all[shipClass] ?? (ship ? Object.entries(all).find(([c]) => findShip(c)?.name === ship.name)?.[1] : undefined)) : undefined);
  const nf = (n: number | undefined, d = 0) => (n === undefined ? '–' : n.toLocaleString(lang() === 'de' ? 'de-DE' : 'en-US', { maximumFractionDigits: d }));

  const stats = $derived(
    data
      ? [
          { k: 'loadoutRole', v: data.stats.role ?? '–' },
          { k: 'loadoutCrew', v: nf(data.stats.crew) },
          { k: 'loadoutCargo', v: data.stats.cargo ? `${nf(data.stats.cargo)} SCU` : '–' },
          { k: 'loadoutShield', v: nf(data.stats.shieldHp) },
          { k: 'loadoutHull', v: nf(data.stats.hp) },
          { k: 'loadoutSpeed', v: `${nf(data.stats.scm)} / ${nf(data.stats.max)} m/s` },
          { k: 'loadoutQt', v: data.stats.qtRangeGm ? `${nf(data.stats.qtRangeGm, 1)} Gm` : '–' },
          { k: 'loadoutDps', v: nf(data.stats.dps) },
          { k: 'loadoutMissiles', v: nf(data.stats.missiles) },
          { k: 'loadoutTurrets', v: nf(data.stats.turrets) },
        ].filter((s) => s.v !== '–' && s.v !== '– / – m/s')
      : [],
  );
  const ORDER = ['power', 'shields', 'coolers', 'quantum', 'radar', 'weapons', 'missiles', 'mining', 'salvage', 'tractor'];
  const ICON: Record<string, string> = { power: 'other', missiles: 'weapons', mining: 'weapons', salvage: 'tractor' };
  const parts = $derived(data ? ORDER.filter((p) => data.parts[p]?.length).map((p) => ({ id: p, items: data.parts[p] })) : []);
</script>

<div class="lo">
  {#if !shipClass}
    <p class="msg">{t('loadoutNoShip')}</p>
  {:else if all && !data}
    <p class="msg">{ship?.name ?? shipClass}: {t('loadoutNoData')}</p>
  {:else if data}
    <div class="head">
      <Icon name="ship" size={22} />
      <div>
        <strong>{ship?.name ?? shipClass}</strong>
        <span>{ship?.maker}</span>
      </div>
    </div>
    <div class="stats">
      {#each stats as s}
        <div class="stat"><span class="v">{s.v}</span><span class="l">{t(s.k as Key)}</span></div>
      {/each}
    </div>
    <div class="parts">
      {#each parts as p}
        <section>
          <h3><Icon name={ICON[p.id] ?? p.id} size={15} /> {t(`part_${p.id}` as Key)}</h3>
          <ul>
            {#each p.items as [name, size, n]}
              <li><span>{n > 1 ? `${n} × ` : ''}{name}</span>{#if size}<small>S{size}</small>{/if}</li>
            {/each}
          </ul>
        </section>
      {/each}
    </div>
    <p class="source">{t('loadoutSource', { version: shipData.gameVersion })}</p>
  {/if}
</div>

<style>
  .lo {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .msg {
    margin: 0;
    padding: 14px;
    border-radius: var(--r-lg);
    background: var(--card);
    color: var(--label-2);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 12px;
    color: var(--accent);
  }
  .head div {
    display: flex;
    flex-direction: column;
  }
  .head strong {
    color: var(--text);
    font-size: 1.1rem;
  }
  .head span {
    color: var(--label-2);
    font-size: 0.8rem;
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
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
    min-width: 0;
  }
  .stat .v {
    font-weight: 700;
    font-size: 1.05rem;
    font-variant-numeric: tabular-nums;
    line-height: 1.2;
    overflow-wrap: anywhere;
  }
  .stat .l {
    font-size: 0.75rem;
    color: var(--label-2);
  }
  .parts {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 10px;
  }
  section {
    padding: 10px 14px;
    border-radius: var(--r-lg);
    background: var(--card);
    box-shadow: var(--shadow), inset 0 0.5px 0 var(--separator);
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 6px;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--accent);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 4px 0;
    font-size: 0.88rem;
  }
  li small {
    color: var(--label-3);
    font-variant-numeric: tabular-nums;
  }
  .source {
    margin: 0;
    font-size: 0.75rem;
    color: var(--label-3);
  }
</style>
