// Ausstattung der Schiffe (scripts/update-ships.mjs). Wird erst geladen, wenn sie gebraucht wird.

export interface Loadout {
  stats: {
    role?: string;
    crew?: number;
    cargo?: number;
    hp?: number;
    shieldHp?: number;
    scm?: number;
    max?: number;
    qtRangeGm?: number;
    hydrogen?: number;
    quantumFuel?: number;
    dps?: number;
    missiles?: number;
    turrets?: number;
  };
  /** Teil → [[Name, Größe, Anzahl], …] */
  parts: Record<string, [string, number, number][]>;
}

let cache: Promise<Record<string, Loadout>> | null = null;

export function loadLoadouts(): Promise<Record<string, Loadout>> {
  cache ??= import('../data/loadouts.json').then((m) => m.default as unknown as Record<string, Loadout>);
  return cache;
}

/** Frachtraum eines Schiffs in SCU, falls bekannt. */
export async function cargoOf(cls: string | null): Promise<number | null> {
  if (!cls) return null;
  const all = await loadLoadouts();
  return all[cls]?.stats.cargo || null;
}
