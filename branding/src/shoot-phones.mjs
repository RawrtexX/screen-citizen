// Nimmt die Handy-Bilder für die Werbegrafiken auf (quer gehalten): phone-flight und phone-systems.
// Aufruf: node shoot-phones.mjs <Panel-URL> <Ausgabe-Ordner> <de|en>   (Server mit Testdaten, siehe docs/manual)
import { chromium, devices } from 'playwright-core';
const [url, out, lang] = process.argv.slice(2);
const b = await chromium.launch({ executablePath: process.env.CHROME ?? '/usr/bin/google-chrome', args: ['--no-sandbox'] });
const ctx = await b.newContext({ ...devices['Pixel 7 landscape'], deviceScaleFactor: 2, locale: lang === 'de' ? 'de-DE' : 'en-US' });
await ctx.addInitScript(() => localStorage.setItem('sc-welcomed', '1'));
const p = await ctx.newPage();
await p.goto(url);
await p.waitForTimeout(4500);
const de = lang === 'de';
// Seitenfolge am Handy: Zu Fuß, Schiff (Flug), Energie
await p.locator(`.dots button[aria-label="${de ? 'Flug' : 'Flight'}"]`).click();
await p.waitForTimeout(3500);
await p.screenshot({ path: `${out}/phone-flight.png` });
await p.locator(`.dots button[aria-label="${de ? 'Energie' : 'Power'}"]`).click();
await p.waitForTimeout(3500);
await p.screenshot({ path: `${out}/phone-systems.png` });
await b.close();
