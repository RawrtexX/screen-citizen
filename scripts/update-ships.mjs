// Lädt die Energiewerte aller Schiffe aus der Star Citizen Wiki API und schreibt sie nach
// web/src/data/ships.json. Die Datei wird mit ins Repo eingecheckt, damit das Panel ohne
// Internetverbindung funktioniert. Aufruf: node scripts/update-ships.mjs
//
// Datenquelle: https://api.star-citizen.wiki (Star Citizen Wiki, star-citizen.wiki).
// Nutzung nicht-kommerziell und mit Quellenangabe.

import { writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const API = 'https://api.star-citizen.wiki/api/vehicles';
const OUT = join(dirname(fileURLToPath(import.meta.url)), '..', 'web', 'src', 'data', 'ships.json');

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

export function toShip(v) {
  const p = v.power;
  if (!p || !(p.generation_segments > 0) || !v.class_name) return null;
  const max = {};
  for (const [group, value] of Object.entries(p.used_segments_grouped ?? {})) {
    const id = GROUPS[group];
    if (id && value > 0) max[id] = Math.max(1, Math.ceil(value - 0.15));
  }
  if (Object.keys(max).length === 0) return null;
  return {
    class: v.class_name,
    name: v.name ?? v.class_name,
    maker: v.manufacturer?.name ?? v.manufacturer?.code ?? '',
    total: p.generation_segments,
    max,
  };
}

async function main() {
  const ships = [];
  let version = '';
  for (let page = 1; ; page++) {
    const data = await getJson(`${API}?page%5Bsize%5D=50&page%5Bnumber%5D=${page}`);
    for (const v of data.data) {
      const s = toShip(v);
      if (s) ships.push(s);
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
  console.log(`${list.length} Schiffe nach ${OUT} geschrieben (Spielversion ${version || 'unbekannt'})`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch((e) => {
    console.error(e);
    process.exit(1);
  });
}
