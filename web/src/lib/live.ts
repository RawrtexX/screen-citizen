// Echter Zustand aus der offiziellen Schnittstelle, mit der Game.log als Rückfall.
import { shipByChannelName } from './game';
import { findShip, sameShip } from './ships';
import type { Button, GameShip, GameState, LayoutSummary, SdkLive } from './types';

/** Schiff, das zählt: das gerade gesteuerte, sonst das, in dem man laut Game.log an Bord ist. */
export function currentShip(game: GameState | null, sdk: SdkLive | null): GameShip | null {
  if (!sdk?.live || !sdk.ship) return game?.ship ?? null;
  const { name, class: cls } = sdk.ship;
  return { name, class: findShip(cls) ? cls : (shipByChannelName(name)?.class ?? cls), pilot: true };
}

/** Echte Stellung des Schalters hinter einem Knopf. `undefined`: nicht bekannt. */
export function realState(sdk: SdkLive | null, b: Button): boolean | undefined {
  // Ein Makro schaltet mehreres, da passt keine einzelne Stellung.
  if (!sdk?.live || !b.action || b.then?.length) return undefined;
  return sdk.switches[b.action];
}

/**
 * Layout zur Betriebsart. Passt das jetzige schon, bleibt es. Sonst zuerst eines für dieses Schiff,
 * dann eines ohne feste Schiffe, dann irgendeines.
 */
export function layoutForMode(list: LayoutSummary[], mode: string | null | undefined, ship: string | null, current: string | undefined): string | undefined {
  if (!mode) return undefined;
  const fits = list.filter((s) => s.mode === mode);
  return (
    fits.find((s) => s.id === current) ??
    fits.find((s) => ship && s.ships?.some((c) => sameShip(ship, c))) ??
    fits.find((s) => !s.ships?.length) ??
    fits[0]
  )?.id;
}
