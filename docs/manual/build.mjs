// Baut die PDF-Anleitung (Deutsch und Englisch) aus den Bildern von capture.mjs.
// Aufruf: node build.mjs <Bilder-Ordner mit de/ und en/> <Ausgabe-Ordner>
import { chromium } from 'playwright-core';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { TEXT } from './text.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const [shots, out] = process.argv.slice(2);
const logo = readFileSync(join(here, '..', '..', 'branding', 'logo.svg'), 'utf8').replace(/width="\d+" height="\d+"/, '');
const version = JSON.parse(readFileSync(join(here, '..', '..', 'app', 'src-tauri', 'tauri.conf.json'), 'utf8')).version ?? '';

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/** Bild mit Pfeilen und kurzen Beschriftungen. notes: [[ziel, text, richtung | [x, y], abstand?]] */
function figure(lang, name, notes, opts = {}) {
  const boxes = JSON.parse(readFileSync(join(shots, lang, 'boxes.json'), 'utf8'));
  const { w, h, t } = boxes[name];
  const data = readFileSync(join(shots, lang, `${name}.png`)).toString('base64');
  const fs = opts.font ?? Math.round(w / 52);
  const parts = [];
  for (const [target, text, dir, dist = 90] of notes) {
    const b = t[target];
    if (!b) throw new Error(`${lang}/${name}: Ziel ${target} fehlt`);
    const cx = b.x + b.w / 2, cy = b.y + b.h / 2;
    const tw = text.length * fs * 0.56 + fs * 1.4, th = fs * 1.9;
    let ex, ey, rx, ry;
    if (Array.isArray(dir)) {
      // Feste Position: [x, y] ist die Mitte der Beschriftung, der Pfeil zeigt auf die nächste Kante des Ziels.
      const [lx, ly] = dir;
      rx = lx - tw / 2; ry = ly - th / 2;
      ex = Math.max(b.x + 4, Math.min(b.x + b.w - 4, lx));
      ey = ly > b.y + b.h ? b.y + b.h + 4 : ly < b.y ? b.y - 4 : cy;
    } else {
      const v = { l: [-1, 0], r: [1, 0], t: [0, -1], b: [0, 1], tl: [-0.7, -0.7], tr: [0.7, -0.7], bl: [-0.7, 0.7], br: [0.7, 0.7] }[dir];
      // Startpunkt am Rand des Ziels
      ex = cx + v[0] * (b.w / 2 + 4); ey = cy + v[1] * (b.h / 2 + 4);
      const lx = ex + v[0] * dist, ly = ey + v[1] * dist;
      rx = lx - tw / 2; ry = ly - th / 2;
      if (v[0] < 0) rx = lx - tw; else if (v[0] > 0) rx = lx;
      if (v[1] < 0 && v[0] === 0) ry = ly - th; else if (v[1] > 0 && v[0] === 0) ry = ly;
    }
    // Beschriftung im Bild halten
    rx = Math.max(6, Math.min(w - tw - 6, rx));
    ry = Math.max(6, Math.min(h - th - 6, ry));
    // Pfeil vom nächsten Punkt der Beschriftung zum Ziel
    const ax = Math.max(rx, Math.min(rx + tw, ex)), ay = Math.max(ry, Math.min(ry + th, ey));
    parts.push(`<line x1="${ax}" y1="${ay}" x2="${ex}" y2="${ey}" class="ar" marker-end="url(#head)"/>`);
    parts.push(`<rect x="${b.x - 3}" y="${b.y - 3}" width="${b.w + 6}" height="${b.h + 6}" rx="8" class="hl"/>`);
    parts.push(`<g><rect x="${rx}" y="${ry}" width="${tw}" height="${th}" rx="${th / 2}" class="lb"/><text x="${rx + tw / 2}" y="${ry + th / 2}" font-size="${fs}" class="lt">${esc(text)}</text></g>`);
  }
  return `<figure class="${opts.cls ?? ''}"><div class="fig"><img src="data:image/png;base64,${data}"><svg viewBox="0 0 ${w} ${h}" preserveAspectRatio="none">
  <defs><marker id="head" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="${fs / 5}" markerHeight="${fs / 5}" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="#ffb547"/></marker></defs>
  ${parts.join('\n')}</svg></div>${opts.caption ? `<figcaption>${opts.caption}</figcaption>` : ''}</figure>`;
}

const css = `
@page{size:A4;margin:16mm 15mm 18mm}
@page cover{margin:0}
*{box-sizing:border-box}
body{font-family:Inter,'Segoe UI',system-ui,sans-serif;color:#15232e;font-size:10.5pt;line-height:1.5;margin:0}
h1{font-size:22pt;margin:0 0 8px;color:#0b2a3a}
h2{font-size:15pt;margin:0 0 6px;color:#0b2a3a;display:flex;align-items:center;gap:10px}
h2 .n{display:inline-grid;place-items:center;width:28px;height:28px;border-radius:50%;background:#36c6f4;color:#fff;font-size:12pt}
h3{font-size:11.5pt;margin:14px 0 4px;color:#0b2a3a}
p{margin:4px 0 8px}
section{break-before:page}
section.first{break-before:auto}
.lead{font-size:11.5pt;color:#38505f}
figure{margin:10px 0 12px;break-inside:avoid}
.fig{position:relative;border-radius:10px;overflow:hidden;box-shadow:0 2px 10px #0003;border:1px solid #c9dbe5}
.fig img{display:block;width:100%}
.fig svg{position:absolute;inset:0;width:100%;height:100%}
.ar{stroke:#ffb547;stroke-width:3.5;fill:none}
.hl{fill:none;stroke:#ffb547;stroke-width:3;stroke-dasharray:8 5}
.lb{fill:#ffb547;filter:drop-shadow(0 2px 3px #0008)}
.lt{fill:#1a1206;font-weight:700;text-anchor:middle;dominant-baseline:central;font-family:Inter,'Segoe UI',system-ui,sans-serif}
figcaption{font-size:9pt;color:#5a7080;margin-top:4px}
figure.phone{width:42%;float:right;margin:0 0 10px 16px}
ol.steps{padding-left:0;list-style:none;counter-reset:s}
ol.steps li{counter-increment:s;position:relative;padding-left:34px;margin:6px 0}
ol.steps li:before{content:counter(s);position:absolute;left:0;top:0;width:24px;height:24px;border-radius:50%;background:#e6f6fd;color:#0b6c90;font-weight:700;display:grid;place-items:center;font-size:9.5pt}
.tip{background:#eef9fe;border-left:4px solid #36c6f4;padding:8px 12px;border-radius:6px;margin:10px 0;break-inside:avoid}
.warn{background:#fff6e8;border-left:4px solid #ffb547;padding:8px 12px;border-radius:6px;margin:10px 0;break-inside:avoid}
kbd{font-family:ui-monospace,Consolas,monospace;font-size:9pt;background:#eef3f6;border:1px solid #c9d6de;border-bottom-width:2px;border-radius:4px;padding:0 5px}
code{font-family:ui-monospace,Consolas,monospace;font-size:8.8pt;background:#eef3f6;padding:1px 4px;border-radius:4px;word-break:break-all}
table{border-collapse:collapse;width:100%;margin:6px 0 10px;font-size:9.5pt}
td,th{border-bottom:1px solid #dbe6ec;padding:5px 6px;text-align:left;vertical-align:top}
th{color:#0b2a3a}
.cover{page:cover;position:relative;box-sizing:border-box;width:210mm;height:297mm;break-after:page;display:flex;flex-direction:column;justify-content:center;align-items:flex-start;gap:18px;background:
  radial-gradient(500px 300px at 85% 15%,#36c6f433,transparent 70%),linear-gradient(160deg,#07121b,#03070b);color:#d7f2ff;margin:0;padding:0 22mm}
.cover svg{width:96px;height:96px}
.cover h1{color:#d7f2ff;font-size:38pt;line-height:1}
.cover h1 b{color:#36c6f4}
.cover .sub{font-size:16pt;opacity:.85}
.cover .meta{font-size:10pt;opacity:.6;margin-top:40px}
.cover .disc{position:absolute;left:22mm;bottom:16mm;font-size:8pt;color:#8fb3c6;max-width:166mm}
.toc li{margin:3px 0}
.clear{clear:both}
`;

const b = await chromium.launch({ executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', args: ['--no-sandbox'] });
mkdirSync(out, { recursive: true });
for (const lang of ['de', 'en']) {
  const T = TEXT[lang];
  const fig = (name, notes, opts) => figure(lang, name, notes, opts);
  const body = T.build({ fig, logo, version, esc });
  const html = `<!doctype html><html lang="${lang}"><head><meta charset="utf-8"><title>${T.title}</title><style>${css}</style></head><body>${body}</body></html>`;
  writeFileSync(join(out, `anleitung-${lang}.html`), html);
  const p = await b.newPage();
  await p.setContent(html, { waitUntil: 'load' });
  const file = join(out, lang === 'de' ? 'Screen-Citizen-Anleitung.pdf' : 'Screen-Citizen-Manual.pdf');
  await p.pdf({
    path: file, format: 'A4', printBackground: true, preferCSSPageSize: true,
    displayHeaderFooter: true, headerTemplate: '<span></span>',
    footerTemplate: `<div style="font-size:8px;width:100%;padding:0 15mm;color:#8aa;display:flex;justify-content:space-between;font-family:sans-serif"><span>Screen Citizen · ${T.title}</span><span><span class="pageNumber"></span> / <span class="totalPages"></span></span></div>`,
  });
  await p.close();
  console.log('PDF:', file);
}
await b.close();
