import { describe, expect, it } from 'vitest';
import { applyShip, componentsForShip, findShip, powerFor, sameShip, searchShips, shipData } from './ships';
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
    expect(m.components.find((c) => c.id === 'coolers')!.max).toBe(6);
  });

  it('adds missing systems', () => {
    const ship = { class: 'X', name: 'X', maker: '', total: 10, max: { radar: 3, mining: 1 } };
    const ids = componentsForShip(powerTemplate(), ship).components.map((c) => c.id);
    expect(ids).toContain('radar');
    expect(ids).toContain('mining');
  });
});

describe('einzelne Kühler', () => {
  const ship = { class: 'X', name: 'X', maker: '', total: 18, max: { coolers: 6, weapons: 5 }, items: { coolers: [3, 3] } };
  it('teilt Kühler ohne Tasten in einzelne Einträge', () => {
    const m = applyShip(
      { id: 'p', total: 12, components: [{ id: 'weapons', label: '', icon: 'weapons', max: 6, start: 3, up: 'F5' }, { id: 'coolers', label: '', icon: 'coolers', max: 6, start: 2 }] },
      ship,
    );
    expect(m.components.map((c) => [c.id, c.max])).toEqual([['weapons', 5], ['coolers-1', 3], ['coolers-2', 3]]);
  });
  it('legt im Editor einzelne Kühler an', () => {
    const m = componentsForShip({ id: 'p', total: 12, components: [] }, ship);
    expect(m.components.map((c) => c.id)).toEqual(['weapons', 'coolers-1', 'coolers-2']);
  });
  it('teilt auch Einträge mit Vorsilbe in der ID, aber nur einmal', () => {
    const base = { id: 'p', total: 12, components: [{ id: 'pw_coolers', label: '', icon: 'coolers', max: 6, start: 2 }] };
    const once = applyShip(base, ship);
    expect(once.components.map((c) => c.id)).toEqual(['coolers-1', 'coolers-2']);
    expect(applyShip(once, ship).components.map((c) => c.id)).toEqual(['coolers-1', 'coolers-2']);
  });
  it('powerFor zeigt mit auto alle Systeme des Schiffs, sonst das Modul wie gespeichert', () => {
    const m = { id: 'p', total: 12, auto: true, components: [{ id: 'weapons', label: '', icon: 'weapons', max: 6, start: 3, up: 'F5' }] };
    const full = powerFor(m, { ...ship, max: { ...ship.max, radar: 8, lifesupport: 2 } });
    const ids = full.components.map((c) => c.id);
    for (const id of ['weapons', 'radar', 'lifesupport', 'coolers-1', 'coolers-2']) expect(ids).toContain(id);
    const fixed = { ...m, auto: false };
    expect(powerFor(fixed, ship)).toBe(fixed);
    expect(powerFor(m, undefined)).toBe(m);
  });
});
