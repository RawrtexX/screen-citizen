import { describe, expect, it } from 'vitest';
import { decodeLayout, encodeLayout, idFromName, PREFIX } from './share';
import type { Layout } from './types';

const layout = {
  id: 'meins',
  name: 'Drake Cutlass Black',
  description: 'Test',
  theme: { background: '#000', surface: '#111', accent: '#f80', text: '#fff', radius: 12, font: '', mfd: 'drake' },
  ships: ['DRAK_Cutlass_Black'],
  pages: [{ id: 'p', title: 'Flug', columns: 4, groups: [{ title: 'A', buttons: [{ id: 'g', label: 'Fahrwerk', key: 'N', mode: 'tap', holdMs: 1000, toggle: true, span: 1, rows: 1 }] }] }],
} as Layout;

describe('share', () => {
  it('round-trips a layout as a short code without its id', async () => {
    const code = await encodeLayout(layout);
    expect(code.startsWith(PREFIX)).toBe(true);
    expect(code).not.toMatch(/[+/=\s]/);
    const back = await decodeLayout(`  ${code}\n`);
    expect(back.name).toBe('Drake Cutlass Black');
    expect(back.id).toBe('');
    expect(back.pages[0].groups[0].buttons[0].key).toBe('N');
    expect(back.ships).toEqual(['DRAK_Cutlass_Black']);
  });

  it('accepts plain JSON and rejects garbage', async () => {
    expect((await decodeLayout(JSON.stringify(layout))).name).toBe('Drake Cutlass Black');
    await expect(decodeLayout('hallo')).rejects.toThrow();
    await expect(decodeLayout('SC1:!!!')).rejects.toThrow();
    await expect(decodeLayout('{"name":1}')).rejects.toThrow();
  });

  it('makes free ids from names', () => {
    expect(idFromName('Drake Cutlass Black', [])).toBe('drake-cutlass-black');
    expect(idFromName('Zu Fuß', ['zu-fuss'])).toBe('zu-fuss-2');
    expect(idFromName('!!!', [])).toBe('layout');
  });
});
