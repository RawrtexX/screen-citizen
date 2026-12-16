// Rendert Logo-PNGs und Werbegrafiken aus HTML. Entwickler-Werkzeug, nicht Teil der App.
// Aufruf: node render.mjs <Screenshot-Ordner mit de/ und en/> <Ausgabe-Ordner>
// Braucht playwright-core und Chrome.
import { chromium } from 'playwright-core';
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const [shots, out] = process.argv.slice(2);
const logo = readFileSync(join(here, '..', 'logo.svg'), 'utf8');
const appIcon = readFileSync(join(here, '..', 'app-icon.svg'), 'utf8');
// Schrift Inter (OFL) aus dem Panel einbetten.
const inter = readFileSync(join(here, '..', '..', 'web', 'node_modules', '@fontsource-variable', 'inter', 'files', 'inter-latin-wght-normal.woff2')).toString('base64');
// Als data:-URL einbetten (setContent darf keine file:-Adressen laden).
const img = (lang, name) => `data:image/png;base64,${readFileSync(join(shots, lang, `${name}.png`)).toString('base64')}`;

const T = {
  de: {
    tagline: 'Dein kostenloses Touch-Panel für Star Citizen',
    short: 'Touch-Panel für Star Citizen',
    bullets: ['Energieverteilung mit echten Schiffswerten', 'Tastenbelegung mit einem Klick übernehmen', 'Erkennt dein Schiff, Farben wie seine MFDs', 'Handy-Raster frei gestalten, per Drag and Drop'],
    badges: ['Kostenlos', 'Open Source', 'Verschlüsselt'],
    free: 'Kostenlos & Open Source',
    disclaimer: 'Inoffizielles Fan-Projekt. Nicht mit Cloud Imperium Games verbunden. Star Citizen® ist eine Marke von Cloud Imperium Rights LLC.',
    f: [
      ['Energie im Griff', 'Waffen, Schilde, Triebwerke: Segmente per Fingertipp verteilen. Maximalwerte kommen automatisch für über 300 Schiffe.', 'systems'],
      ['Ein Klick, alle Tasten', 'Liest deine Belegung aus Star Citizen und passt alle Knöpfe an. Kein Abtippen von Tasten.', 'keybinds'],
      ['Dein Schiff, dein Layout', 'Setz dich ins Cockpit: Das Panel erkennt das Schiff, zeigt das passende Layout und leuchtet in den MFD-Farben des Herstellers.', 'editor'],
      ['Dein Handy, dein Raster', 'Gestalte am PC per Drag and Drop, das Handy zeigt es sofort. Eigene Symbole, mehrere Seiten, Presets zum Sichern.', 'designer'],
    ],
    thumb: ['KOSTENLOSES', 'TOUCH-PANEL', 'für Star Citizen'],
  },
  en: {
    tagline: 'Your free touch panel for Star Citizen',
    short: 'Touch panel for Star Citizen',
    bullets: ['Power distribution with real ship values', 'Import your key bindings in one click', 'Detects your ship, colours like its MFDs', 'Design your phone grid with drag and drop'],
    badges: ['Free', 'Open source', 'Encrypted'],
    free: 'Free & open source',
    disclaimer: 'Unofficial fan project. Not affiliated with Cloud Imperium Games. Star Citizen® is a trademark of Cloud Imperium Rights LLC.',
    f: [
      ['Power at your fingertips', 'Weapons, shields, thrusters: assign segments with a tap. Maximum values for 300+ ships are built in.', 'systems'],
      ['One click, all keys', 'Reads your bindings from Star Citizen and updates every button. No typing keys by hand.', 'keybinds'],
      ['Your ship, your layout', 'Sit in the cockpit: the panel detects your ship, shows the matching layout and glows in the maker\'s MFD colours.', 'editor'],
      ['Your phone, your grid', 'Design on the PC with drag and drop, the phone shows it right away. Own icons, several pages, presets to save.', 'designer'],
    ],
    thumb: ['FREE', 'TOUCH PANEL', 'for Star Citizen'],
  },
};

const css = `
@font-face{font-family:'Inter Variable';font-weight:100 900;src:url(data:font/woff2;base64,${inter}) format('woff2')}
*{box-sizing:border-box;margin:0}
body{font-family:'Inter Variable',-apple-system,'Segoe UI',system-ui,sans-serif;color:#f5f5f7;background:#000;overflow:hidden;letter-spacing:-.01em;font-feature-settings:'cv11','ss03';-webkit-font-smoothing:antialiased}
.bg{position:absolute;inset:0;background:
  radial-gradient(900px 520px at 50% -180px, #ff9a2e2e, transparent 70%),
  radial-gradient(700px 420px at 105% 110%, #4aa8ff1e, transparent 70%),
  radial-gradient(600px 400px at -10% 100%, #7fe08a14, transparent 70%),
  linear-gradient(180deg,#0b0d10,#000)}
.stars{position:absolute;inset:0;opacity:.6;background-image:
  radial-gradient(1px 1px at 20% 30%,#fff8,transparent),radial-gradient(1px 1px at 70% 15%,#fff6,transparent),
  radial-gradient(1.5px 1.5px at 85% 60%,#fff5,transparent),radial-gradient(1px 1px at 40% 80%,#fff4,transparent),
  radial-gradient(1px 1px at 55% 45%,#fff3,transparent),radial-gradient(1.5px 1.5px at 10% 10%,#fff5,transparent),
  radial-gradient(1px 1px at 92% 88%,#fff4,transparent),radial-gradient(1px 1px at 30% 55%,#fff3,transparent)}
.brand{display:flex;align-items:center;gap:18px}
.brand svg{width:var(--ls,72px);height:var(--ls,72px);flex:none}
.name{font-weight:700;letter-spacing:-.03em;font-size:var(--ns,48px);line-height:1}
.name b{font-weight:700;background:linear-gradient(90deg,#ffc47e,#ff9a2e);-webkit-background-clip:text;background-clip:text;color:transparent}
.tag{font-size:var(--ts,26px);color:#a1a1a6;line-height:1.25;font-weight:500;letter-spacing:-.015em}
.device{position:absolute;border-radius:30px;padding:12px;background:linear-gradient(180deg,#2a2d31,#0d0e10);box-shadow:0 50px 100px #000e,0 0 0 1px #3a3d42,inset 0 1px 0 #ffffff22}
.device img{display:block;width:100%;border-radius:19px}
.phone{border-radius:46px;padding:9px}
.phone img{border-radius:38px}
ul{list-style:none;padding:0;display:flex;flex-direction:column;gap:14px}
li{display:flex;gap:14px;align-items:center;font-size:var(--bs,22px);color:#e8e8ed;font-weight:500}
li:before{content:'';width:10px;height:10px;border-radius:50%;flex:none;background:var(--c,#ff9a2e);box-shadow:0 0 12px var(--c,#ff9a2e)}
li:nth-child(2){--c:#4aa8ff}li:nth-child(3){--c:#7fe08a}li:nth-child(4){--c:#e6cf9c}
.badges{display:flex;gap:10px}
.badge{background:#ffffff14;color:#f5f5f7;border-radius:999px;padding:8px 16px;font-weight:600;font-size:var(--gs,18px);box-shadow:inset 0 0 0 1px #ffffff1a;-webkit-backdrop-filter:blur(20px);backdrop-filter:blur(20px)}
.disc{position:absolute;font-size:12px;color:#6e6e73}
.arrow{color:#4aa8ff}
`;

const brand = (n = 48, l = 72) => `<div class="brand" style="--ns:${n}px;--ls:${l}px">${logo}<div class="name">Screen <b>Citizen</b></div></div>`;

const designs = {
  'github-social': [1280, 640, (t, L) => `
    <div class="bg"></div><div class="stars"></div>
    <div style="position:absolute;left:64px;top:70px;width:560px;display:flex;flex-direction:column;gap:28px">
      ${brand(52, 76)}
      <div class="tag" style="--ts:28px">${t.tagline}</div>
      <ul style="--bs:21px">${t.bullets.map((b) => `<li>${b}</li>`).join('')}</ul>
      <div class="badges">${t.badges.map((b) => `<span class="badge">${b}</span>`).join('')}</div>
    </div>
    <div class="device" style="left:660px;top:90px;width:700px;transform:rotate(-4deg)"><img src="${img(L, 'systems')}"></div>
    <div class="disc" style="left:64px;bottom:18px;width:560px">${t.disclaimer}</div>`],
  'banner-1500x500': [1500, 500, (t, L) => `
    <div class="bg"></div><div class="stars"></div>
    <div style="position:absolute;left:70px;top:150px;display:flex;flex-direction:column;gap:20px;width:620px">
      ${brand(58, 84)}<div class="tag" style="--ts:28px">${t.tagline}</div>
      <div class="badges">${t.badges.map((b) => `<span class="badge">${b}</span>`).join('')}</div>
    </div>
    <div class="device" style="left:760px;top:60px;width:560px;transform:rotate(-5deg)"><img src="${img(L, 'flight')}"></div>
    <div class="device phone" style="left:1090px;top:250px;width:360px;transform:rotate(5deg)"><img src="${img(L, 'phone-systems')}"></div>`],
  'square-1080': [1080, 1080, (t, L) => `
    <div class="bg"></div><div class="stars"></div>
    <div style="position:absolute;left:70px;top:70px;right:70px;display:flex;flex-direction:column;gap:22px">
      ${brand(64, 92)}<div class="tag" style="--ts:34px">${t.tagline}</div>
    </div>
    <div class="device" style="left:60px;top:360px;width:760px;transform:rotate(-3deg)"><img src="${img(L, 'systems')}"></div>
    <div class="device phone" style="left:610px;top:700px;width:420px;transform:rotate(5deg)"><img src="${img(L, 'phone-flight')}"></div>
    <div class="badges" style="position:absolute;left:70px;bottom:70px;--gs:22px">${t.badges.map((b) => `<span class="badge">${b}</span>`).join('')}</div>`],
  'thumbnail-1280x720': [1280, 720, (t, L) => `
    <div class="bg"></div><div class="stars"></div>
    <div style="position:absolute;left:60px;top:70px;display:flex;flex-direction:column;gap:6px">
      <div style="font-size:88px;font-weight:800;letter-spacing:-.04em;line-height:.95;background:linear-gradient(90deg,#ffc47e,#ff9a2e);-webkit-background-clip:text;color:transparent">${t.thumb[0]}</div>
      <div style="font-size:88px;font-weight:800;letter-spacing:-.04em;line-height:.95">${t.thumb[1]}</div>
      <div style="font-size:40px;font-weight:600;color:#a1a1a6;margin-top:12px">${t.thumb[2]}</div>
    </div>
    <div style="position:absolute;left:60px;bottom:60px">${brand(40, 60)}</div>
    <div class="device" style="left:720px;top:300px;width:640px;transform:rotate(-6deg)"><img src="${img(L, 'systems')}"></div>`],
  'hero-1920x1080': [1920, 1080, (t, L) => `
    <div class="bg"></div><div class="stars"></div>
    <div style="position:absolute;left:110px;top:200px;width:720px;display:flex;flex-direction:column;gap:34px">
      ${brand(76, 110)}<div class="tag" style="--ts:40px">${t.tagline}</div>
      <ul style="--bs:28px">${t.bullets.map((b) => `<li>${b}</li>`).join('')}</ul>
      <div class="badges" style="--gs:22px">${t.badges.map((b) => `<span class="badge">${b}</span>`).join('')}</div>
    </div>
    <div class="device" style="left:900px;top:170px;width:900px;transform:rotate(-3deg)"><img src="${img(L, 'systems')}"></div>
    <div class="device phone" style="left:1420px;top:640px;width:430px;transform:rotate(5deg)"><img src="${img(L, 'phone-flight')}"></div>
    <div class="disc" style="left:110px;bottom:30px;font-size:15px">${t.disclaimer}</div>`],
};

// Funktionskarten 1080x1080
for (let i = 0; i < 4; i++) {
  designs[`feature-${i + 1}`] = [1080, 1080, (t, L) => {
    const [title, text, shot] = t.f[i];
    return `
    <div class="bg"></div><div class="stars"></div>
    <div style="position:absolute;left:70px;top:64px">${brand(34, 52)}</div>
    <div style="position:absolute;left:70px;top:160px;right:70px;display:flex;flex-direction:column;gap:18px">
      <div style="font-size:64px;font-weight:700;letter-spacing:-.035em;line-height:1.05">${title}</div>
      <div style="font-size:28px;color:#a1a1a6;line-height:1.35;font-weight:500">${text}</div>
    </div>
    <div class="device" style="left:90px;top:470px;width:900px;transform:rotate(-2deg)"><img src="${img(L, shot)}"></div>
    <div class="badge" style="position:absolute;right:70px;top:68px;--gs:20px">${t.free}</div>`;
  }];
}

const b = await chromium.launch({ executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', args: ['--no-sandbox'] });
mkdirSync(out, { recursive: true });
for (const lang of ['de', 'en']) {
  for (const [name, [w, h, fn]] of Object.entries(designs)) {
    const p = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: 1 });
    await p.setContent(`<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head><body style="width:${w}px;height:${h}px;position:relative">${fn(T[lang], lang)}</body></html>`, { waitUntil: 'load' });
    await p.screenshot({ path: join(out, `${name}-${lang}.png`) });
    await p.close();
  }
}
// Logo-PNGs
for (const [name, svg, sizes] of [['logo', logo, [64, 128, 256, 512, 1024]], ['app-icon', appIcon, [32, 64, 128, 256, 512, 1024]]]) {
  for (const s of sizes) {
    const p = await b.newPage({ viewport: { width: s, height: s } });
    await p.setContent(`<html><body style="margin:0;background:transparent">${svg.replace(/width="\d+" height="\d+"/, `width="${s}" height="${s}"`)}</body></html>`);
    await p.screenshot({ path: join(out, `${name}-${s}.png`), omitBackground: true });
    await p.close();
  }
}
// Wortmarke hell/dunkel
for (const [bg, fg, suffix] of [['#000000', '#f5f5f7', 'dark'], ['#ffffff', '#1d1d1f', 'light']]) {
  const p = await b.newPage({ viewport: { width: 1200, height: 300 }, deviceScaleFactor: 2 });
  const mark = suffix === 'light' ? readFileSync(join(here, '..', 'logo-light.svg'), 'utf8') : logo;
  await p.setContent(`<html><head><style>${css}</style></head><body style="width:1200px;height:300px;background:${bg};color:${fg};display:grid;place-items:center">${brand(110, 160).replace(logo, mark)}</body></html>`);
  await p.screenshot({ path: join(out, `wordmark-${suffix}.png`) });
  await p.close();
}
await b.close();
console.log('fertig:', out);
