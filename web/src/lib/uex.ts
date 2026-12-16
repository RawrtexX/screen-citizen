// Handels- und Mining-Daten von UEX (https://uexcorp.space). Kostenlos, ohne Konto.
// Das Gerät holt die Daten direkt bei UEX und merkt sie sich kurz, damit nicht jeder Wechsel
// der Seite neu lädt. Preise werden von Spielern gemeldet und sind Richtwerte.

const API = 'https://api.uexcorp.uk/2.0';

export interface Commodity {
  id: number;
  name: string;
  code: string;
  /** Raffiniertes Gegenstück zum Roherz bzw. umgekehrt. */
  parent: number;
  raw: boolean;
  refined: boolean;
  mineral: boolean;
  illegal: boolean;
}

export interface Terminal {
  id: number;
  name: string;
  system: string;
  /** Planet, Mond oder Station, z. B. „Hurston“. */
  place: string;
}

export interface Price {
  commodity: number;
  terminal: number;
  buy: number;
  sell: number;
  /** Bestand zum Kaufen bzw. Bedarf zum Verkaufen (SCU), 0 = unbekannt. */
  stock: number;
  demand: number;
}

export interface RefineryYield {
  commodity: number;
  terminal: string;
  system: string;
  /** Bonus in Prozent (z. B. 5 oder −3). */
  value: number;
}

export interface RefineryMethod {
  name: string;
  yield: number;
  cost: number;
  speed: number;
}

export interface Market {
  commodities: Commodity[];
  terminals: Map<number, Terminal>;
  prices: Price[];
  yields: RefineryYield[];
  methods: RefineryMethod[];
  /** Zeitpunkt der Preise (ms). */
  loaded: number;
}

type Row = Record<string, unknown>;
const num = (v: unknown) => (typeof v === 'number' && isFinite(v) ? v : Number(v) || 0);
const str = (v: unknown) => (typeof v === 'string' ? v : '');

export function toCommodity(r: Row): Commodity {
  return {
    id: num(r.id),
    name: str(r.name),
    code: str(r.code),
    parent: num(r.id_parent),
    raw: num(r.is_raw) === 1,
    refined: num(r.is_refined) === 1,
    mineral: num(r.is_mineral) === 1,
    illegal: num(r.is_illegal) === 1,
  };
}

export function toTerminal(r: Row): Terminal {
  const place = str(r.moon_name) || str(r.planet_name) || str(r.orbit_name) || str(r.space_station_name);
  return { id: num(r.id), name: str(r.displayname) || str(r.nickname) || str(r.name), system: str(r.star_system_name), place };
}

export function toPrice(r: Row): Price {
  return {
    commodity: num(r.id_commodity),
    terminal: num(r.id_terminal),
    buy: num(r.price_buy),
    sell: num(r.price_sell),
    stock: num(r.scu_buy) || num(r.scu_buy_avg),
    demand: num(r.scu_sell_stock) || num(r.scu_sell_stock_avg),
  };
}

async function fetchRows(path: string, fetcher: typeof fetch): Promise<Row[]> {
  const res = await fetcher(`${API}/${path}`, { headers: { accept: 'application/json' } });
  if (!res.ok) throw new Error(`UEX ${path}: HTTP ${res.status}`);
  const body = (await res.json()) as { status?: string; data?: Row[] };
  if (!Array.isArray(body.data)) throw new Error(`UEX ${path}: ${body.status ?? 'keine Daten'}`);
  return body.data;
}

/** Preise gelten 15 Minuten, danach wird neu geladen. */
export const PRICE_TTL = 15 * 60 * 1000;

let cached: Market | null = null;
let pending: Promise<Market> | null = null;

/** Alle Daten laden (oder aus dem Zwischenspeicher). */
export function loadMarket(force = false, fetcher: typeof fetch = fetch): Promise<Market> {
  if (!force && cached && Date.now() - cached.loaded < PRICE_TTL) return Promise.resolve(cached);
  if (pending) return pending;
  pending = (async () => {
    const [c, t, p, y, m] = await Promise.all([
      fetchRows('commodities', fetcher),
      fetchRows('terminals', fetcher),
      fetchRows('commodities_prices_all', fetcher),
      fetchRows('refineries_yields', fetcher).catch(() => [] as Row[]),
      fetchRows('refineries_methods', fetcher).catch(() => [] as Row[]),
    ]);
    const terminals = new Map(
      t.filter((r) => num(r.is_available_live) !== 0 || r.is_available_live === undefined).map((r) => [num(r.id), toTerminal(r)]),
    );
    const market: Market = {
      commodities: c.map(toCommodity),
      terminals,
      prices: p.map(toPrice).filter((x) => terminals.has(x.terminal)),
      yields: y.map((r) => ({
        commodity: num(r.id_commodity),
        terminal: str(r.space_station_name) || str(r.terminal_name),
        system: str(r.star_system_name),
        value: num(r.value),
      })),
      methods: m.map((r) => ({ name: str(r.name), yield: num(r.rating_yield), cost: num(r.rating_cost), speed: num(r.rating_speed) })),
      loaded: Date.now(),
    };
    cached = market;
    return market;
  })().finally(() => (pending = null));
  return pending;
}

/** Systeme, in denen es Terminals gibt. */
export function systems(m: Market): string[] {
  return [...new Set([...m.terminals.values()].map((t) => t.system).filter(Boolean))].sort();
}

export interface Route {
  commodity: Commodity;
  from: Terminal;
  to: Terminal;
  buy: number;
  sell: number;
  units: number;
  invest: number;
  profit: number;
}

/**
 * Beste Handelsrouten für Laderaum und Budget. Pro Ware höchstens `perCommodity` Routen,
 * damit die Liste abwechslungsreich bleibt.
 */
export function bestRoutes(
  m: Market,
  opts: { cargo: number; budget: number; system?: string; limit?: number; perCommodity?: number; legalOnly?: boolean },
): Route[] {
  const { cargo, budget, system, limit = 8, perCommodity = 1, legalOnly = true } = opts;
  if (cargo <= 0 || budget <= 0) return [];
  const inSystem = (t: Terminal) => !system || t.system === system;
  const byCommodity = new Map<number, Price[]>();
  for (const p of m.prices) {
    const list = byCommodity.get(p.commodity);
    if (list) list.push(p);
    else byCommodity.set(p.commodity, [p]);
  }
  const routes: Route[] = [];
  for (const c of m.commodities) {
    if (legalOnly && c.illegal) continue;
    const prices = byCommodity.get(c.id);
    if (!prices) continue;
    const buys = prices.filter((p) => p.buy > 0 && inSystem(m.terminals.get(p.terminal)!));
    const sells = prices.filter((p) => p.sell > 0 && inSystem(m.terminals.get(p.terminal)!));
    const found: Route[] = [];
    for (const b of buys) {
      for (const s of sells) {
        if (s.terminal === b.terminal || s.sell <= b.buy) continue;
        let units = Math.min(cargo, Math.floor(budget / b.buy));
        if (b.stock > 0) units = Math.min(units, b.stock);
        if (s.demand > 0) units = Math.min(units, s.demand);
        if (units <= 0) continue;
        found.push({
          commodity: c,
          from: m.terminals.get(b.terminal)!,
          to: m.terminals.get(s.terminal)!,
          buy: b.buy,
          sell: s.sell,
          units,
          invest: units * b.buy,
          profit: units * (s.sell - b.buy),
        });
      }
    }
    found.sort((a, b) => b.profit - a.profit);
    routes.push(...found.slice(0, perCommodity));
  }
  return routes.sort((a, b) => b.profit - a.profit).slice(0, limit);
}

/** Erze (Roherz) für die Mining-Auswahl, alphabetisch. */
export function ores(m: Market): Commodity[] {
  return m.commodities.filter((c) => c.raw && c.mineral).sort((a, b) => a.name.localeCompare(b.name));
}

export interface Offer {
  terminal: Terminal;
  price: number;
}

/** Beste Verkaufsorte einer Ware (höchster Preis zuerst). */
export function bestSells(m: Market, commodity: number, limit = 5, system?: string): Offer[] {
  return m.prices
    .filter((p) => p.commodity === commodity && p.sell > 0)
    .map((p) => ({ terminal: m.terminals.get(p.terminal)!, price: p.sell }))
    .filter((o) => !system || o.terminal.system === system)
    .sort((a, b) => b.price - a.price)
    .slice(0, limit);
}

/** Raffinerien mit dem besten Bonus für ein Roherz. */
export function bestRefineries(m: Market, commodity: number, limit = 5, system?: string): RefineryYield[] {
  return m.yields
    .filter((y) => y.commodity === commodity && (!system || y.system === system))
    .sort((a, b) => b.value - a.value)
    .slice(0, limit);
}

/** Raffiniertes Gegenstück zu einem Roherz. */
export function refinedOf(m: Market, ore: Commodity): Commodity | undefined {
  return m.commodities.find((c) => c.id === ore.parent && c.refined) ?? m.commodities.find((c) => c.parent === ore.id && c.refined);
}

/** 1234567 → „1,23 Mio.“ / „1.23M“ */
export function money(n: number, lang: string): string {
  const abs = Math.abs(n);
  const fmt = (v: number, d: number) => v.toLocaleString(lang === 'de' ? 'de-DE' : 'en-US', { maximumFractionDigits: d });
  if (abs >= 1e6) return `${fmt(n / 1e6, 2)} ${lang === 'de' ? 'Mio.' : 'M'}`;
  if (abs >= 1e4) return `${fmt(n / 1e3, 1)}k`;
  return fmt(n, 0);
}
