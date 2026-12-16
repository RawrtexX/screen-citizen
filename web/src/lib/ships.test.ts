import { describe, expect, it } from 'vitest';
import { applyShip, componentsForShip, findShip, sameShip, searchShips, shipData } from './ships';
import { powerTemplate } from './power';

describe('ships', () => {
  it('has bundled data', () => {
    expect(shipData.ships.length).toBeGreaterThan(100);
    expect(findShip('aegs_gladius')?.total).toBeGreaterThan(0);
  });

  it('searches by name and maker', () => {
    expect(searchShips('gladius').some((s) => s.class === 'AEGS_Gladius')).toBe(true);
    expect(searchShips('')).toEqual([]);
    const names = searchShips('cutlass black').map((s) => s.name);
    expect(new Set(names).size).toBe(names.length);
  });

  it('matches paint variants to the base ship', () => {
    expect(sameShip('DRAK_Cutlass_Black_BIS2950', 'DRAK_Cutlass_Black')).toBe(true);
    expect(sameShip('drak_cutlass_black', 'DRAK_Cutlass_Black')).toBe(true);
    expect(sameShip('DRAK_Cutlass_Black_Exec_Military', 'DRAK_Cutlass_Black')).toBe(false);
  });

  it('applies maxima and keeps keys', () => {
    const ship = { class: 'X', name: 'X', maker: '', total: 10, max: { weapons: 2, shields: 5 } };
    const m = applyShip(powerTemplate(), ship);
    expect(m.total).toBe(10);
    const w = m.components.find((c) => c.id === 'weapons')!;
    expect(w.max).toBe(2);
    expect(w.start).toBe(2);
    expect(w.up).toBe('F5');
    // Ohne Daten bleibt der Wert.
    expect(m.components.find((c) => c.id === 'quantum')!.max).toBe(4);
  });

  it('adds missing systems', () => {
    const ship = { class: 'X', name: 'X', maker: '', total: 10, max: { radar: 3, mining: 1 } };
    const ids = componentsForShip(powerTemplate(), ship).components.map((c) => c.id);
    expect(ids).toContain('radar');
    expect(ids).toContain('mining');
  });
});
