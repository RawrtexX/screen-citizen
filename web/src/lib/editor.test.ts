import { describe, expect, it } from 'vitest';
import { copyLayout, move, newButton, slugify, uniqueId } from './editor';
import type { Layout } from './types';

const layout: Layout = {
  id: 'standard',
  name: 'Standard',
  description: '',
  theme: { background: '#000', surface: '#111', accent: '#0af', text: '#fff', radius: 8, font: 'x' },
  pages: [
    {
      id: 'p',
      title: 'P',
      columns: 4,
      groups: [{ title: '', buttons: [{ id: 'knopf', label: 'A', key: 'N', mode: 'tap', holdMs: 1000, toggle: false, span: 1, rows: 1 }] }],
    },
  ],
};

describe('editor', () => {
  it('slugify', () => {
    expect(slugify('Drake Cutlass Black')).toBe('drake-cutlass-black');
    expect(slugify('Größe & Übung')).toBe('groesse-uebung');
    expect(slugify('!!!')).toBe('neu');
  });

  it('uniqueId', () => {
    expect(uniqueId('a', ['b'])).toBe('a');
    expect(uniqueId('a', ['a', 'a-2'])).toBe('a-3');
  });

  it('newButton bekommt freie ID', () => {
    expect(newButton(layout).id).toBe('knopf-2');
  });

  it('move bleibt in den Grenzen', () => {
    const l = [1, 2, 3];
    move(l, 0, -1);
    expect(l).toEqual([1, 2, 3]);
    move(l, 0, 1);
    expect(l).toEqual([2, 1, 3]);
    move(l, 2, 5);
    expect(l).toEqual([2, 1, 3]);
  });

  it('copyLayout ändert das Original nicht', () => {
    const c = copyLayout(layout, 'Standard', ['standard']);
    expect(c.id).toBe('standard-2');
    c.pages[0].title = 'X';
    expect(layout.pages[0].title).toBe('P');
  });
});
