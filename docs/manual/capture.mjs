// Nimmt die Bilder für die Anleitung auf und merkt sich, wo die erklärten Elemente liegen.
// Aufruf: node capture.mjs <Panel-URL> <Ausgabe-Ordner> <de|en>   (braucht playwright-core + Chrome)
// Gezeigt wird die Desktop-App (Adresse mit app=1) und das Handy (nur Anzeige und Vollbild-Knopf).
import { chromium, devices } from 'playwright-core';
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
const [url, out, lang] = process.argv.slice(2);
const DE = lang === 'de';
const log = process.env.GAME_LOG ?? '/tmp/e2e/sc/Game.log';
const W = 1280, H = 800;
const b = await chromium.launch({ executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', args: ['--no-sandbox'] });
const boxes = {};
const appUrl = url + (url.includes('?') ? '&' : '?') + 'app=1';

async function open(welcomed = true, w = W, h = H) {
  const ctx = await b.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1.5, locale: DE ? 'de-DE' : 'en-US' });
  if (welcomed) await ctx.addInitScript(() => localStorage.setItem('sc-welcomed', '1'));
  const p = await ctx.newPage();
  await p.goto(appUrl);
  await p.waitForTimeout(900);
  return p;
}
async function box(loc) {
  if (!(await loc.count())) return null;
  const r = await loc.first().boundingBox();
  return r ? { x: r.x, y: r.y, w: r.width, h: r.height } : null;
}
async function snap(p, name, targets) {
  await p.waitForTimeout(350);
  const vp = p.viewportSize();
  const t = {};
  for (const [k, loc] of Object.entries(targets)) t[k] = await box(loc);
  const missing = Object.entries(t).filter(([, v]) => !v).map(([k]) => k);
  if (missing.length) console.warn(`! ${name}: nicht gefunden: ${missing.join(', ')}`);
  boxes[name] = { w: vp.width, h: vp.height, t };
  await p.screenshot({ path: `${out}/${name}.png` });
}
const L = DE
  ? { settings: 'Einstellungen', help: 'Hilfe', layoutSettings: 'Layout-Einstellungen', presets: 'Eigene Presets', more: 'Taste & Aktion ändern', saveBtn: 'Sichern', share: 'Teilen', copy: 'Als neues Schiff kopieren' }
  : { settings: 'Settings', help: 'Help', layoutSettings: 'Layout settings', presets: 'My presets', more: 'Change key & action', saveBtn: 'Save', share: 'Share', copy: 'Copy as new ship' };
const card = (p, i) => p.locator('.home .card').nth(i);
const htab = (p, i) => p.locator('.home .tabs button').nth(i);
async function pickLayout(p, text) {
  const v = await p.locator('header select option', { hasText: text }).first().getAttribute('value');
  await p.locator('header select').first().selectOption(v);
  await p.waitForTimeout(600);
}
// Dialog schließen: ein Klick auf den abgedunkelten Rand.
async function closeDialog(p) {
  await p.mouse.click(4, 4);
  await p.waitForTimeout(350);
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

// 2 Startseite der Desktop-App
appendFileSync(log, notify("You have joined channel 'Aegis Gladius : Pilot'. "));
p = await open();
await p.waitForTimeout(4500);
await pickLayout(p, DE ? 'Standard (alle' : 'Standard (all ships');
await snap(p, 'overview', {
  layout: p.locator('header select'), ship: p.locator('header .ship'), settings: p.locator(`header button[aria-label="${L.settings}"]`),
  help: p.locator(`header button[aria-label="${L.help}"]`), dot: p.locator('header .dot'),
  design: card(p, 0), library: card(p, 1), keys: card(p, 2), connect: card(p, 3), sdk: card(p, 4),
  tabs: p.locator('.home .tabs'), tool: p.locator('.home .body'),
});

// 3 Gestalter
await card(p, 0).click();
await p.locator('.designer .canvas').waitFor();
await p.waitForTimeout(700);
await p.locator('.kit input').fill('shield');
await p.waitForTimeout(400);
await p.locator('.canvas .item').nth(1).click();
await p.locator('.icons button[aria-label="shield"]').click();
await p.locator('.colors .sw').nth(1).click();
await snap(p, 'designer', {
  settings: p.locator('.top button', { hasText: L.layoutSettings }), presets: p.locator('.top button', { hasText: L.presets }),
  pages: p.locator('.top .pages'), grid: p.locator('.top .seg'), kit: p.locator('.kit .list'), blank: p.locator('.kit .blank'),
  canvas: p.locator('.canvas'), item: p.locator('.canvas .item.sel'), handle: p.locator('.canvas .handle'),
  label: p.locator('.inspect label').first(), icons: p.locator('.inspect .icons'), colors: p.locator('.inspect .colors'),
  size: p.locator('.inspect .steps'), more: p.locator('.inspect button', { hasText: L.more }), save: p.locator('.bottom .primary'),
  power: p.locator('.top .auto').last(), foot: p.locator('.top .chk'),
});

// 3b Knopf bearbeiten und Makro
await p.locator('.inspect button', { hasText: L.more }).click();
await p.waitForTimeout(400);
await p.locator('.dialog .action input').fill('landing');
await snap(p, 'button-editor', {
  action: p.locator('.dialog .cur'), search: p.locator('.dialog .action ul'), key: p.locator('.dialog > label').first(), mode: p.locator('.dialog select').first(),
});
await closeDialog(p);
// Der Knopf „Startklar + Freigabe“ ist ein Makro
await p.locator('.canvas .item', { hasText: DE ? 'Startklar' : 'Ready +' }).first().click({ force: true });
await p.locator('.inspect button', { hasText: L.more }).click();
await p.waitForTimeout(400);
await p.locator('details.macro').evaluate((d) => { d.open = true; d.scrollIntoView({ block: 'center' }); });
await snap(p, 'macro', {
  steps: p.locator('details.macro .step').first(), wait: p.locator('details.macro .row3 label').nth(1),
  add: p.locator('details.macro > button').last(),
});
await closeDialog(p);

// 3c Layout-Einstellungen
await p.locator('.top button', { hasText: L.layoutSettings }).click();
await p.waitForTimeout(500);
await snap(p, 'layout-settings', {
  name: p.locator('.dialog .f').first(), colors: p.locator('.dialog section').nth(1), ships: p.locator('.dialog section').nth(2),
  power: p.locator('.dialog section').nth(3), actions: p.locator('.dialog .actions'),
});
await closeDialog(p);

// 3d Eigene Presets: eines sichern
await p.locator('.top button', { hasText: L.presets }).click();
await p.waitForTimeout(500);
await p.locator('.dialog input').first().fill(DE ? 'Mein Mining-Aufbau' : 'My mining setup');
await p.locator('.dialog .primary').click();
await p.waitForTimeout(700);
await snap(p, 'presets', {
  save: p.locator('.dialog section').first(), list: p.locator('.dialog ul'), restore: p.locator('.dialog ul button').first(),
  del: p.locator('.dialog ul button').nth(1),
});
await p.close();

// 4 Spielgeschehen, Loadout, Handel, Mining, Werkzeuge (Zusatzfunktionen der Desktop-App)
replaySession();
p = await open();
await p.waitForTimeout(3500);
await pickLayout(p, DE ? 'Standard (alle' : 'Standard (all ships');
await htab(p, 3).click();
await p.waitForTimeout(1500);
await snap(p, 'info', { ship: p.locator('.log .shipcard'), chips: p.locator('.log .chips'), stats: p.locator('.log .stats'), events: p.locator('.log .events') });
appendFileSync(log, notify("You have joined channel 'RSI Constellation Mk V Centaurus : Pilot'. "));
await p.waitForTimeout(3000);
await htab(p, 2).click();
await p.waitForTimeout(1200);
await p.locator('.lo .stats').scrollIntoViewIfNeeded();
await snap(p, 'loadout', { stats: p.locator('.lo .stats'), parts: p.locator('.lo .parts') });

await htab(p, 0).click();
await p.locator('.routes li').first().waitFor({ timeout: 30000 });
await snap(p, 'trade', { form: p.locator('.trade .form'), route: p.locator('.routes li .legs').first(), profit: p.locator('.routes .profit').first() });
await htab(p, 1).click();
await p.locator('.mining .top button').first().waitFor({ timeout: 30000 });
await p.locator('.mining .top button', { hasText: 'Quantainium' }).first().click();
await p.waitForTimeout(600);
await snap(p, 'mining', {
  ore: p.locator('.mining .form label').first(), value: p.locator('.mining .value'),
  refineries: p.locator('.mining .cols section').nth(0), sells: p.locator('.mining .cols section').nth(1),
});
await htab(p, 4).click();
await p.locator('.presets button').nth(1).click();
await p.locator('.presets button').nth(2).click();
await snap(p, 'tools', { presets: p.locator('.presets'), custom: p.locator('.custom'), running: p.locator('.timer ul') });

// 5 Dialoge: Einstellungen, Layout hinzufügen, Tasten, Verbinden
await p.locator(`header button[aria-label="${L.settings}"]`).click();
await p.waitForTimeout(800);
await snap(p, 'settings', { folder: p.locator('.dialog section').nth(0), layouts: p.locator('.dialog section').nth(1), overlay: p.locator('.dialog section').nth(2) });
await closeDialog(p);
await card(p, 1).click();
await p.waitForTimeout(600);
await snap(p, 'library', { cards: p.locator('.dialog .cards'), code: p.locator('.dialog textarea') });
await closeDialog(p);
await card(p, 2).click();
await p.locator('.dialog .primary').click();
await snap(p, 'keys', { btn: p.locator('.dialog .primary'), result: p.locator('.dialog .result'), other: p.locator('.dialog .more summary') });
await closeDialog(p);
await card(p, 3).click();
await p.waitForTimeout(600);
await p.locator('.dialog details summary').first().click().catch(() => {});
await p.waitForTimeout(400);
await snap(p, 'connect', { qr: p.locator('.dialog img').first(), fp: p.locator('.dialog .fp'), rotate: p.locator('.dialog .rotate button').first(), cert: p.locator('.dialog details').first() });
await p.close();

// 6 Handy und Tablet: nur Anzeige, unten rechts der Vollbild-Knopf
async function phone(name, dev, act) {
  const ctx = await b.newContext({ ...dev, locale: DE ? 'de-DE' : 'en-US' });
  await ctx.addInitScript(() => localStorage.setItem('sc-welcomed', '1'));
  const q = await ctx.newPage();
  await q.goto(url);
  await q.waitForTimeout(4500);
  if (act) await act(q);
  await snap(q, name, { fs: q.locator('.bar .fs'), dots: q.locator('.dots'), grid: q.locator('.stage .grid'), power: q.locator('.powerpage'), dot: q.locator('.bar .link') });
  await ctx.close();
}
await phone('phone-land', devices['Pixel 7 landscape'], async (q) => {
  await q.locator(`.dots button[aria-label="${DE ? 'Flug' : 'Flight'}"]`).click();
  await q.waitForTimeout(3500);
  await q.locator('.btn', { hasText: DE ? 'Fahrwerk' : 'Landing gear' }).first().click().catch(() => {});
});
await phone('phone-foot', devices['Pixel 7 landscape'], async (q) => {
  await q.locator(`.dots button[aria-label="${DE ? 'Zu Fuß' : 'On foot'}"]`).first().click();
  await q.waitForTimeout(3500);
});
await phone('phone-power', devices['Pixel 7 landscape'], async (q) => {
  await q.locator(`.dots button[aria-label="${DE ? 'Energie' : 'Power'}"]`).click();
  await q.waitForTimeout(3500);
  await q.locator('.powerpage .pm').nth(0).click().catch(() => {});
  await q.locator('.powerpage .pm').nth(4).click().catch(() => {});
});
await phone('phone-port', devices['Pixel 7']);

// 7 Mit dem Spiel verbinden: braucht das nachgebildete Spiel (Beispiel mock_game, Passphrase „test“).
p = await open();
await pickLayout(p, DE ? 'Standard (alle' : 'Standard (all ships');
await card(p, 4).click();
await p.locator('.dialog form input').fill('test');
await p.locator('.dialog form .primary').click();
await p.locator('.dialog .state', { hasText: 'Gladius' }).locator('.switches').waitFor({ timeout: 60000 });
await snap(p, 'sdk', { state: p.locator('.dialog .state'), form: p.locator('.dialog form') });
await closeDialog(p);
await card(p, 0).click();
await p.locator('.designer .canvas').waitFor();
await p.locator('.kit .tabs button').nth(2).click();
await p.locator('.kit .whole').click();
await snap(p, 'shows', { whole: p.locator('.kit .whole'), list: p.locator('.kit .list .chip').nth(3) });
await p.locator('.bottom .primary').click();
await p.waitForTimeout(800);
{
  const ctx = await b.newContext({ ...devices['Pixel 7 landscape'], locale: DE ? 'de-DE' : 'en-US' });
  const q = await ctx.newPage();
  await q.goto(url);
  await q.locator('.live').waitFor({ state: 'attached' });
  await q.waitForTimeout(1500);
  await q.locator('.dots button').last().click();
  // Im Flug gibt es am meisten zu sehen. Erst die Landung abwarten, damit der Flug gerade beginnt.
  await q.locator('.tile.quantum', { hasText: DE ? 'Bereit' : 'Ready' }).waitFor({ timeout: 60000 });
  await q.getByText('Port Tressler', { exact: true }).waitFor({ timeout: 60000 });
  await q.waitForTimeout(3300);
  await snap(q, 'phone-status', { live: q.locator('.live') });
  await ctx.close();
}
await card(p, 4).click();
await p.locator('.dialog button', { hasText: DE ? 'Trennen' : 'Disconnect' }).click();
await p.waitForTimeout(500);
await p.close();

writeFileSync(`${out}/boxes.json`, JSON.stringify(boxes, null, 1));
await b.close();
console.log('ok', Object.keys(boxes).join(' '));
