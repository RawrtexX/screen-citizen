// Nimmt die Bilder für die Anleitung auf und merkt sich, wo die erklärten Elemente liegen.
// Aufruf: node capture.mjs <Panel-URL> <Ausgabe-Ordner> <de|en>   (braucht playwright-core + Chrome)
import { chromium } from 'playwright-core';
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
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
async function pick(p, text) {
  const v = await p.locator('header select option', { hasText: text }).first().getAttribute('value');
  await p.locator('header select').first().selectOption(v);
  await p.waitForTimeout(600);
}
const now = () => new Date().toISOString();
const notify = (text) => `<${now()}> [Notice] <SHUDEvent_OnNotification> Added notification "${text}" [1] to queue. New queue size: 1, MissionId: [00000000-0000-0000-0000-000000000000], ObjectiveId: [] [Team_CoreGameplayFeatures][Missions][Comms]\n`;
// Echte (anonymisierte) Spielrunde, zeitlich so verschoben, dass sie gerade eben zu Ende ging.
function replaySession() {
  const here = dirname(fileURLToPath(import.meta.url));
  const lines = readFileSync(join(here, '..', '..', 'crates', 'sc-server', 'testdata', 'game-sample.log'), 'utf8').trimEnd().split('\n');
  const times = lines.map((l) => Date.parse((l.match(/^<([^>]+Z)>/) ?? [])[1] ?? '')).filter(isFinite);
  const shift = Date.now() - 120000 - Math.max(...times);
  appendFileSync(log, lines.map((l) => l.replace(/^<([^>]+Z)>/, (_, t) => `<${new Date(Date.parse(t) + shift).toISOString()}>`)).join('\n') + '\n');
}

writeFileSync(log, '');
// 1 Willkommen
let p = await open(false);
await snap(p, 'welcome', { steps: p.locator('.dialog ol'), lang: p.locator('.dialog .lang'), go: p.locator('.dialog .primary') });
await p.close();

// 2 Oberfläche
appendFileSync(log, notify("You have joined channel 'Aegis Gladius : Pilot'. "));
p = await open();
await p.waitForTimeout(4500);
await p.locator('.btn', { hasText: DE ? 'Fahrwerk' : 'Landing gear' }).first().click();
await snap(p, 'overview', {
  layout: p.locator('header select'), tabs: p.locator('nav'), ship: p.locator('.ship'),
  edit: tool(p, 0), reset: tool(p, 1), keys: tool(p, 2), connect: tool(p, 3), settings: tool(p, 4), help: tool(p, 5), dot: p.locator('.dot'),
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
// Makro: der Knopf „Startklar + Freigabe“
await p.locator('.dialog .primary').last().click().catch(() => {});
await p.keyboard.press('Escape');
await p.waitForTimeout(300);
await p.locator('main .cell', { hasText: DE ? 'Startklar' : 'Ready +' }).first().click({ force: true });
await p.waitForTimeout(400);
await p.locator('details.macro').evaluate((d) => { d.open = true; d.scrollIntoView({ block: 'center' }); });
await snap(p, 'macro', {
  steps: p.locator('details.macro .step').first(), wait: p.locator('details.macro .row3 label').nth(1),
  add: p.locator('details.macro > button').last(),
});
await p.close();

// 5b Spielgeschehen und Loadout
replaySession();
p = await open();
await p.waitForTimeout(3000);
await pick(p, 'Standard');
await tab(p, 'Info', 'Info').click();
await p.waitForTimeout(1500);
await snap(p, 'info', { ship: p.locator('.log .shipcard'), chips: p.locator('.log .chips'), stats: p.locator('.log .stats'), events: p.locator('.log .events') });
appendFileSync(log, notify("You have joined channel 'RSI Constellation Mk V Centaurus : Pilot'. "));
await p.waitForTimeout(2500);
await p.locator('.lo .stats').scrollIntoViewIfNeeded();
await p.evaluate(() => window.scrollBy(0, 120));
await p.waitForTimeout(4500);
await snap(p, 'loadout', { stats: p.locator('.lo .stats'), parts: p.locator('.lo .parts') });

// 5c Handel und Mining (Preise von UEX)
await pick(p, 'Standard');
await tab(p, 'Handel', 'Trade').click();
await p.locator('.routes li').first().waitFor({ timeout: 30000 });
await snap(p, 'trade', { form: p.locator('.trade .form'), route: p.locator('.routes li .legs').first(), profit: p.locator('.routes .profit').first() });
await pick(p, 'Mining');
await tab(p, 'Raffinerie', 'Refinery').click();
await p.locator('.mining .top button').first().waitFor({ timeout: 30000 });
await p.locator('.mining .top button', { hasText: 'Quantainium' }).first().click();
await p.waitForTimeout(600);
await snap(p, 'mining', {
  ore: p.locator('.mining .form label').first(), value: p.locator('.mining .value'),
  refineries: p.locator('.mining .cols section').nth(0), sells: p.locator('.mining .cols section').nth(1),
});

// 5d Einstellungen und Layout hinzufügen
await tool(p, 4).click();
await p.waitForTimeout(800);
await snap(p, 'settings', { folder: p.locator('.dialog section').nth(0), touch: p.locator('.dialog section').nth(1), display: p.locator('.dialog section').nth(2) });
await p.mouse.click(5, H - 5);
await p.waitForTimeout(300);
await p.locator('header select').first().selectOption('__add');
await p.waitForTimeout(600);
await snap(p, 'library', { cards: p.locator('.dialog .cards'), code: p.locator('.dialog textarea') });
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
