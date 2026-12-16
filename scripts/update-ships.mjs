// Lädt die Energiewerte aller Schiffe aus der Star Citizen Wiki API und schreibt sie nach
// web/src/data/ships.json, dazu Ausstattung und Kennzahlen nach web/src/data/loadouts.json.
// Die Dateien werden mit ins Repo eingecheckt, damit das Panel ohne Internetverbindung
// funktioniert. Aufruf: node scripts/update-ships.mjs
//
// Datenquelle: https://api.star-citizen.wiki (Star Citizen Wiki, star-citizen.wiki).
// Nutzung nicht-kommerziell und mit Quellenangabe.

import { writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const API = 'https://api.star-citizen.wiki/api/vehicles';
const OUT = join(dirname(fileURLToPath(import.meta.url)), '..', 'web', 'src', 'data', 'ships.json');
// Ausstattung (Komponenten, Kennzahlen) getrennt, damit das Panel sie erst bei Bedarf lädt.
const OUT_LOADOUT = join(dirname(OUT), 'loadouts.json');

// Komponenten, die die Loadout-Ansicht zeigt (Typ in der Wiki-API → Kurzname).
const PARTS = {
  PowerPlant: 'power',
  Cooler: 'coolers',
  Shield: 'shields',
  QuantumDrive: 'quantum',
  Radar: 'radar',
  MissileLauncher: 'missiles',
  WeaponMining: 'mining',
  SalvageHead: 'salvage',
  TractorBeam: 'tractor',
};

const round = (n, d = 0) => (typeof n === 'number' && isFinite(n) ? Math.round(n * 10 ** d) / 10 ** d : undefined);

/** Gleiche Teile zusammenfassen: [[Name, Größe, Anzahl], …]. */
function count(items) {
  const m = new Map();
  for (const [name, size] of items) {
    const k = `${name}|${size}`;
    m.set(k, (m.get(k) ?? 0) + 1);
  }
  return [...m.entries()].map(([k, n]) => {
    const [name, size] = k.split('|');
    return [name, Number(size) || 0, n];
  });
}

export function toLoadout(v) {
  if (!v.class_name) return null;
  const parts = {};
  const walk = (ports) => {
    for (const p of ports ?? []) {
      const e = p.equipped_item;
      const kind = PARTS[e?.type ?? p.type];
      if (kind && e?.name) (parts[kind] ??= []).push([e.name, e.size ?? p.sizes?.max ?? 0]);
      walk(p.ports);
      walk(e?.ports);
    }
  };
  walk(v.ports);
  const out = {};
  for (const [k, list] of Object.entries(parts)) out[k] = count(list);
  const guns = v.weaponry?.fixed_weapons?.weapons ?? [];
  if (guns.length) out.weapons = count(guns.map((w) => [w.name, Number(/_S(\d+)$/.exec(w.class_name ?? '')?.[1] ?? 0)]));
  const turrets = [...(v.turrets?.manned ?? []), ...(v.turrets?.remote ?? [])].length;
  const stats = {
    role: v.role ?? undefined,
    crew: v.crew?.max ?? v.crew?.min ?? undefined,
    cargo: round(v.cargo_capacity),
    hp: round(v.health),
    shieldHp: round(v.shield?.hp ?? v.shield_hp),
    scm: round(v.speed?.scm),
    max: round(v.speed?.max),
    qtRangeGm: round((v.quantum?.quantum_range ?? 0) / 1e9, 1) || undefined,
    hydrogen: round(v.fuel?.capacity, 1),
    quantumFuel: round(v.quantum?.quantum_fuel_capacity, 1),
    dps: round(v.weaponry?.pilot_dps),
    missiles: v.weaponry?.missiles?.count || undefined,
    turrets: turrets || undefined,
  };
  return { stats, parts: out };
}

// Gruppen der Wiki-API → Komponenten-IDs im Power-Modul.
const GROUPS = {
  WeaponGun: 'weapons',
  Shield: 'shields',
  FlightController: 'thrusters',
  Cooler: 'coolers',
  Radar: 'radar',
  LifeSupportGenerator: 'lifesupport',
  TractorBeam: 'tractor',
  QuantumDrive: 'quantum',
  WeaponMining: 'mining',
  SalvageHead: 'salvage',
};

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function getJson(url) {
  for (let attempt = 1; ; attempt++) {
    const res = await fetch(url, { headers: { accept: 'application/json' } });
    if (res.ok) return res.json();
    if (attempt >= 4 || (res.status !== 429 && res.status < 500)) {
      throw new Error(`${url}: HTTP ${res.status}`);
    }
    await sleep(2000 * attempt);
  }
}

// Diese Systeme zeigt das Spiel pro Bauteil einzeln (z. B. „Kühler 1“, „Kühler 2“).
const SPLIT = { Cooler: 'coolers' };

/** Energiebedarf (Segmente) der einzelnen Bauteile einer Gruppe, z. B. [3, 3] für zwei Kühler. */
export function splitItems(v) {
  const out = {};
  const walk = (ports) => {
    for (const p of ports ?? []) {
      const e = p.equipped_item;
      const id = e && SPLIT[e.type];
      // Die Liste der API enthält den Verbrauch je Bauteil nicht immer; dann gleich aufteilen (unten).
      const max = e?.resource_network?.usage?.power?.max ?? e?.resource_network?.usage?.power?.maximum ?? 0;
      if (id) (out[id] ??= []).push(max > 0 ? Math.round(max) : 0);
      walk(p.ports);
      walk(e?.ports);
    }
  };
  walk(v.ports);
  const grouped = v.power?.used_segments_grouped ?? {};
  for (const [type, k] of Object.entries(SPLIT)) {
    const list = out[k];
    if (!list || list.length < 2) {
      delete out[k];
      continue;
    }
    const total = Math.ceil((grouped[type] ?? 0) - 0.15);
    if (list.some((n) => n <= 0)) out[k] = list.map(() => Math.max(1, Math.round(total / list.length)));
  }
  return out;
}

export function toShip(v) {
  const p = v.power;
  if (!p || !(p.generation_segments > 0) || !v.class_name) return null;
  const max = {};
  for (const [group, value] of Object.entries(p.used_segments_grouped ?? {})) {
    const id = GROUPS[group];
    if (id && value > 0) max[id] = Math.max(1, Math.ceil(value - 0.15));
  }
  if (Object.keys(max).length === 0) return null;
  const items = splitItems(v);
  return {
    class: v.class_name,
    name: v.name ?? v.class_name,
    maker: v.manufacturer?.name ?? v.manufacturer?.code ?? '',
    total: p.generation_segments,
    max,
    ...(Object.keys(items).length ? { items } : {}),
  };
}

async function main() {
  const ships = [];
  const loadouts = {};
  let version = '';
  for (let page = 1; ; page++) {
    const data = await getJson(`${API}?page%5Bsize%5D=50&page%5Bnumber%5D=${page}`);
    for (const v of data.data) {
      const s = toShip(v);
      if (s) ships.push(s);
      const l = s && toLoadout(v);
      if (l) loadouts[v.class_name] = l;
      if (v.version && v.version > version) version = v.version;
    }
    if (page >= data.meta.last_page) break;
    await sleep(1100); // höchstens etwa 60 Anfragen pro Minute
  }
  // Pro Klasse nur einen Eintrag, sortiert nach Name.
  const byClass = new Map(ships.map((s) => [s.class, s]));
  const list = [...byClass.values()].sort((a, b) => a.name.localeCompare(b.name));
  mkdirSync(dirname(OUT), { recursive: true });
  const file = {
    source: 'Star Citizen Wiki API (api.star-citizen.wiki)',
    gameVersion: version,
    ships: list,
  };
  writeFileSync(OUT, JSON.stringify(file, null, 1) + '\n');
  // Nur Schiffe, die auch in ships.json stehen; kompakt (eine Zeile pro Schiff).
  const lines = list.filter((s) => loadouts[s.class]).map((s) => `  ${JSON.stringify(s.class)}: ${JSON.stringify(loadouts[s.class])}`);
  writeFileSync(OUT_LOADOUT, `{\n${lines.join(',\n')}\n}\n`);
  console.log(`${list.length} Schiffe nach ${OUT} geschrieben (Spielversion ${version || 'unbekannt'})`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch((e) => {
    console.error(e);
    process.exit(1);
  });
}
