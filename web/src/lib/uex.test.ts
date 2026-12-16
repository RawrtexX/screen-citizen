import { describe, expect, it } from 'vitest';
import { bestRefineries, bestRoutes, bestSells, loadMarket, money, ores, refinedOf, type Market } from './uex';

const t = (id: number, name: string, system = 'Stanton') => ({ id, name, system, place: 'X' });

function market(): Market {
  return {
    commodities: [
      { id: 1, name: 'Agricium', code: 'AGRI', parent: 2, raw: false, refined: true, mineral: true, illegal: false },
      { id: 2, name: 'Agricium (Ore)', code: 'AGRI', parent: 1, raw: true, refined: false, mineral: true, illegal: false },
      { id: 3, name: 'Widow', code: 'WIDO', parent: 0, raw: false, refined: false, mineral: false, illegal: true },
    ],
    terminals: new Map([
      [10, t(10, 'Lorville')],
      [11, t(11, 'Area 18')],
      [12, t(12, 'Ruin Station', 'Pyro')],
    ]),
    prices: [
      { commodity: 1, terminal: 10, buy: 100, sell: 0, stock: 50, demand: 0 },
      { commodity: 1, terminal: 11, buy: 0, sell: 150, stock: 0, demand: 0 },
      { commodity: 1, terminal: 12, buy: 0, sell: 300, stock: 0, demand: 10 },
      { commodity: 3, terminal: 10, buy: 10, sell: 0, stock: 0, demand: 0 },
      { commodity: 3, terminal: 11, buy: 0, sell: 1000, stock: 0, demand: 0 },
    ],
    yields: [
      { commodity: 2, terminal: 'CRU-L1', system: 'Stanton', value: 3 },
      { commodity: 2, terminal: 'ARC-L1', system: 'Stanton', value: -2 },
    ],
    methods: [],
    loaded: 0,
  };
}

describe('bestRoutes', () => {
  it('limits by cargo, budget, stock and demand', () => {
    const r = bestRoutes(market(), { cargo: 100, budget: 1e6 });
    // Pyro: 10 SCU Bedarf × 200 Gewinn = 2000; Area 18: 50 SCU Bestand × 50 = 2500.
    expect(bestRoutes(market(), { cargo: 100, budget: 1e6, perCommodity: 2 }).map((x) => [x.to.name, x.units, x.profit])).toEqual([
      ['Area 18', 50, 2500],
      ['Ruin Station', 10, 2000],
    ]);
    expect(bestRoutes(market(), { cargo: 100, budget: 1000 })[0].units).toBe(10);
    expect(bestRoutes(market(), { cargo: 0, budget: 1000 })).toEqual([]);
  });

  it('filters by system and skips illegal goods unless asked', () => {
    expect(bestRoutes(market(), { cargo: 100, budget: 1e6, system: 'Stanton' }).map((x) => x.to.name)).toEqual(['Area 18']);
    expect(bestRoutes(market(), { cargo: 100, budget: 1e6, legalOnly: false })[0].commodity.name).toBe('Widow');
  });
});

describe('mining helpers', () => {
  it('lists ores, refined product, sells and refineries', () => {
    const m = market();
    expect(ores(m).map((o) => o.name)).toEqual(['Agricium (Ore)']);
    expect(refinedOf(m, ores(m)[0])?.name).toBe('Agricium');
    expect(bestSells(m, 1).map((o) => o.price)).toEqual([300, 150]);
    expect(bestSells(m, 1, 5, 'Stanton').map((o) => o.price)).toEqual([150]);
    expect(bestRefineries(m, 2).map((y) => y.terminal)).toEqual(['CRU-L1', 'ARC-L1']);
  });
});

describe('loadMarket', () => {
  it('parses the UEX format and caches', async () => {
    let calls = 0;
    const rows: Record<string, unknown[]> = {
      commodities: [{ id: 1, name: 'Gold', code: 'GOLD', id_parent: 0, is_raw: 0, is_refined: 1, is_mineral: 1, is_illegal: 0 }],
      terminals: [{ id: 5, displayname: 'TDD Area 18', star_system_name: 'Stanton', planet_name: 'ArcCorp', is_available_live: 1 }],
      commodities_prices_all: [{ id_commodity: 1, id_terminal: 5, price_buy: 0, price_sell: 6000, scu_buy: 0, scu_sell_stock: 12 }],
      refineries_yields: [],
      refineries_methods: [{ name: 'Dinyx', rating_yield: 3, rating_cost: 1, rating_speed: 1 }],
    };
    const fake = (async (url: string) => {
      calls++;
      const path = url.split('/').pop()!;
      return new Response(JSON.stringify({ status: 'ok', data: rows[path] }));
    }) as unknown as typeof fetch;
    const m = await loadMarket(true, fake);
    expect(m.terminals.get(5)).toEqual({ id: 5, name: 'TDD Area 18', system: 'Stanton', place: 'ArcCorp' });
    expect(m.prices[0]).toMatchObject({ sell: 6000, demand: 12 });
    expect(m.methods[0].name).toBe('Dinyx');
    await loadMarket(false, fake);
    expect(calls).toBe(5);
  });
});

it('formats money', () => {
  expect(money(1234567, 'de')).toBe('1,23 Mio.');
  expect(money(25300, 'en')).toBe('25.3k');
  expect(money(950, 'en')).toBe('950');
});
