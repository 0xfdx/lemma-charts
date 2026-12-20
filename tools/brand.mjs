// Make the PNG pictures of the brand from the SVG sources in docs/brand/:
// the favicon sizes, the two README banners and the preview card for links.
//
//   node tools/brand.mjs
//
// The preview card uses docs/playground.png, a real screenshot of the
// chart. Run tools/screenshots.mjs first if the chart changed.
import {chromium} from 'playwright-core';
import {existsSync} from 'node:fs';
import {readFile, writeFile} from 'node:fs/promises';

const dir = new URL('../docs/brand/', import.meta.url);
const executablePath = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/chromium'].find(path => path && existsSync(path));
const uri = (text, type) => `data:${type};base64,${Buffer.from(text).toString('base64')}`;
const mark = uri(await readFile(new URL('logo-mark.svg', dir)), 'image/svg+xml');
const markLight = uri(await readFile(new URL('logo-mark-light.svg', dir)), 'image/svg+xml');
const shot = uri(await readFile(new URL('../playground.png', dir)), 'image/png');
const FONT = `'Helvetica Neue', Helvetica, Arial, sans-serif`;
const TAGLINE = 'Open-source financial charts for the web, built with Rust and WebAssembly';

const banner = dark => `<body style="margin:0;width:1280px;height:320px;display:flex;align-items:center;gap:44px;padding:0 72px;box-sizing:border-box;
  background:${dark ? '#0c1017' : '#ffffff'};font-family:${FONT}">
  <img src="${dark ? mark : markLight}" width="168" height="168" alt="">
  <div>
    <div style="font-size:84px;font-weight:700;letter-spacing:-2.5px;line-height:1;color:${dark ? '#e9eef8' : '#17202b'}">Lemma Charts</div>
    <div style="font-size:31px;margin-top:22px;color:${dark ? '#94a5bc' : '#4d5c70'}">${TAGLINE}</div>
  </div>
</body>`;

// The name sits in the middle 640 pixels. Some apps cut the card to a
// square, and the name must still be whole then.
const card = `<body style="margin:0;width:1280px;height:640px;background:#0c1017;font-family:${FONT};overflow:hidden;position:relative;text-align:center">
  <div style="position:absolute;left:320px;top:52px;width:640px">
    <img src="${mark}" width="92" height="92" alt="">
    <div style="font-size:74px;font-weight:700;letter-spacing:-2.2px;line-height:1.05;color:#e9eef8;margin-top:14px">Lemma Charts</div>
    <div style="font-size:30px;line-height:1.3;color:#94a5bc;margin-top:12px">Open-source financial charts for the web</div>
    <div style="font-size:23px;color:#51dec3;margin-top:12px;letter-spacing:.3px">Rust · WebAssembly · WebGPU</div>
  </div>
  <div style="position:absolute;left:140px;top:338px;width:1000px;height:400px;border:2px solid #232b38;border-radius:16px;overflow:hidden;
    box-shadow:0 -10px 60px #0008">
    <img src="${shot}" style="width:1000px;display:block;margin-top:-62px" alt="">
  </div>
</body>`;

const browser = await chromium.launch({executablePath});
try {
  async function render(name, html, width, height, omitBackground = false) {
    const page = await browser.newPage({viewport: {width, height}, deviceScaleFactor: 1});
    await page.setContent(`<!doctype html><html>${html}</html>`);
    await page.waitForFunction(() => [...document.images].every(image => image.complete));
    await writeFile(new URL(name, dir), await page.screenshot({omitBackground}));
    await page.close();
    console.log('wrote docs/brand/' + name);
  }
  const icon = size => `<body style="margin:0"><img src="${mark}" width="${size}" height="${size}" style="display:block" alt=""></body>`;
  await render('favicon-32.png', icon(32), 32, 32, true);
  await render('apple-touch-icon.png', icon(180), 180, 180, true);
  await render('banner-dark.png', banner(true), 1280, 320);
  await render('banner-light.png', banner(false), 1280, 320);
  await render('social-preview.png', card, 1280, 640);
} finally {
  await browser.close();
}
