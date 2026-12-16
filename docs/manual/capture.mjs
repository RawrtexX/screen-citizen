// Nimmt die Bilder für die Anleitung auf und merkt sich, wo die erklärten Elemente liegen.
// Aufruf: node capture.mjs <Panel-URL> <Ausgabe-Ordner> <de|en>   (braucht playwright-core + Chrome)
import { chromium } from 'playwright-core';
import { appendFileSync, writeFileSync } from 'node:fs';
const [url, out, lang] = process.argv.slice(2);
const DE = lang === 'de';
const log = process.env.GAME_LOG ?? '/tmp/e2e/sc/Game.log';
const W = 1180, H = 780;
const b = await chromium.launch({ executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', args: ['--no-sandbox'] });
const boxes = {};

async function open(welcomed = true, w = W, h = H) {
  const ctx = await b.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1.5, locale: DE ? 'de-DE' : 'en-US' });
  if (welcomed) await ctx.addInitScript(() => localStorage.setItem('sc-welcomed', '1'));
  const p = await ctx.newPage();
  await p.goto(url);
  await p.waitForTimeout(800);
  return p;
}
async function box(p, loc) {
  const r = await loc.first().boundingBox();
  return r ? { x: r.x, y: r.y, w: r.width, h: r.height } : null;
}
async function snap(p, name, targets) {
  await p.waitForTimeout(350);
  const vp = p.viewportSize();
  const t = {};
  for (const [k, loc] of Object.entries(targets)) t[k] = await box(p, loc);
  boxes[name] = { w: vp.width, h: vp.height, t };
  await p.screenshot({ path: `${out}/${name}.png` });
}
const tab = (p, de, en) => p.locator('nav .tab', { hasText: DE ? de : en }).first();
const tool = (p, i) => p.locator('.tools .icon').nth(i);

writeFileSync(log, '');
// 1 Willkommen
let p = await open(false);
await snap(p, 'welcome', { steps: p.locator('.dialog ol'), lang: p.locator('.dialog .lang'), go: p.locator('.dialog .primary') });
await p.close();

// 2 Oberfläche
appendFileSync(log, "<2026-12-14T20:01:02.345Z> [Notice] <Vehicle Control Flow> CVehicleMovementBase::SetDriver: Local client node [1] granted control token for 'AEGS_Gladius_8204761234567' [8204761234567]\n");
p = await open();
await p.waitForTimeout(4500);
await p.locator('.btn', { hasText: DE ? 'Fahrwerk' : 'Landing gear' }).first().click();
await snap(p, 'overview', {
  layout: p.locator('header select'), tabs: p.locator('nav'), ship: p.locator('.ship'),
  edit: tool(p, 0), reset: tool(p, 1), keys: tool(p, 2), connect: tool(p, 3), help: tool(p, 4), dot: p.locator('.dot'),
  button: p.locator('.btn', { hasText: DE ? 'Fahrwerk' : 'Landing gear' }), key: p.locator('.btn .key').nth(2),
});

// 3 Energie
await tab(p, 'Systeme', 'Systems').click();
const plus = p.locator('.power .col .pm:first-child');
for (const i of [0, 2, 2]) await plus.nth(i).click();
await snap(p, 'power', {
  source: p.locator('.autohint'), bar: p.locator('.power .totalbar'), total: p.locator('.power .count'),
  resetbtn: p.locator('.power .reset'), plus: plus.nth(2), minus: p.locator('.power .col .pm:last-child').nth(2),
  column: p.locator('.power .col .bar').nth(1), name: p.locator('.power .col .name').nth(0),
});

// 4 Werkzeuge
await tab(p, 'Werkzeuge', 'Tools').click();
await p.locator('.presets button').nth(1).click();
await p.locator('.presets button').nth(4).click();
await p.locator('.cl li button').nth(0).click();
await p.locator('textarea').fill(DE ? 'Hurston: Laranite 34,2 aUEC' : 'Hurston: Laranite 34.2 aUEC');
await snap(p, 'tools', { presets: p.locator('.presets'), custom: p.locator('.custom'), running: p.locator('.timer ul'), checklist: p.locator('.cl ul'), notes: p.locator('textarea') });

// 5 Editor
await tab(p, 'Flug', 'Flight').click();
await tool(p, 0).click();
await p.waitForTimeout(500);
await snap(p, 'editor', {
  colors: p.locator('.editbar .fields').first(), ships: p.locator('.editbar .fields').nth(1),
  addrow: p.locator('.editbar .fields').nth(2), save: p.locator('.editbar .primary'),
  handle: p.locator('.handle').first(), empty: p.locator('.empty').first(), cell: p.locator('main .cell').nth(1),
});
await p.locator('main .cell').nth(1).click();
await p.waitForTimeout(300);
await p.locator('.dialog .action input').fill(DE ? 'landing' : 'landing');
await snap(p, 'button-editor', {
  action: p.locator('.dialog .cur'), search: p.locator('.dialog .action ul'), label: p.locator('.dialog > label').first(),
  key: p.locator('.dialog > label').nth(1), mode: p.locator('.dialog select'),
});
await p.close();

// 6 Tasten importieren
p = await open();
await p.waitForTimeout(4500);
await tool(p, 2).click();
await p.locator('.dialog .primary').click();
await snap(p, 'keys', { btn: p.locator('.dialog .primary'), result: p.locator('.dialog .result'), other: p.locator('.dialog .more summary') });
await p.close();

// 7 Verbinden
p = await open();
await p.waitForTimeout(4500);
await tool(p, 3).click();
await p.waitForTimeout(500);
await snap(p, 'connect', { qr: p.locator('.dialog img').first(), fp: p.locator('.dialog .fp'), rotate: p.locator('.dialog .rotate button').first() });
await p.close();

// 8 Handy
p = await open(true, 390, 820);
await p.waitForTimeout(4500);
await snap(p, 'phone', { header: p.locator('header'), grid: p.locator('main section').first() });
await p.close();

writeFileSync(`${out}/boxes.json`, JSON.stringify(boxes, null, 1));
await b.close();
console.log('ok', Object.keys(boxes).join(' '));
