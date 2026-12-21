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
// The two fonts of the website, read from the repository. They go into
// each picture as data, so the machine does not need to have them.
const font = async file => `url(data:font/woff2;base64,${(await readFile(new URL('../../site/assets/fonts/' + file, dir))).toString('base64')}) format('woff2')`;
const FACES = `<style>
  @font-face { font-family: 'Plus Jakarta Sans'; font-weight: 400 700; src: ${await font('plus-jakarta-sans-latin.woff2')}; }
  @font-face { font-family: 'JetBrains Mono'; font-weight: 400 700; src: ${await font('jetbrains-mono-latin.woff2')}; }
</style>`;
const FONT = `'Plus Jakarta Sans', 'Helvetica Neue', Helvetica, Arial, sans-serif`;
const MONO = `'JetBrains Mono', ui-monospace, Menlo, monospace`;
const TAGLINE = 'Open-source financial charts for the web, built with Rust and WebAssembly';
// A soft violet light from the top right, and a faint grid, as on the website.
const ground = dark => dark
  ? `background-color:#0b0a14;background-image:radial-gradient(70% 150% at 88% -30%, rgba(123,108,246,.34), transparent 62%),linear-gradient(rgba(242,240,255,.035) 1px, transparent 1px),linear-gradient(90deg, rgba(242,240,255,.035) 1px, transparent 1px);background-size:100% 100%,48px 48px,48px 48px`
  : `background-color:#ffffff;background-image:radial-gradient(70% 150% at 88% -30%, rgba(111,95,245,.16), transparent 62%)`;

const banner = dark => `${FACES}<body style="margin:0;width:1280px;height:320px;display:flex;align-items:center;gap:44px;padding:0 76px;box-sizing:border-box;
  ${ground(dark)};font-family:${FONT}">
  <img src="${dark ? mark : markLight}" width="156" height="156" alt="" style="border-radius:34px;box-shadow:0 24px 60px -18px rgba(111,95,245,.75)">
  <div>
    <div style="font-size:86px;font-weight:700;letter-spacing:-3.4px;line-height:1;color:${dark ? '#f2f0ff' : '#14122b'}">Lemma Charts</div>
    <div style="font-size:30px;line-height:1.35;margin-top:20px;max-width:900px;text-wrap:balance;color:${dark ? '#a9a5c8' : '#55517a'}">${TAGLINE}</div>
  </div>
</body>`;

// The name sits in the middle 640 pixels. Some apps cut the card to a
// square, and the name must still be whole then.
const pill = text => `<span style="display:inline-block;padding:7px 16px;border:1px solid #3a3566;border-radius:999px;background:#141324;color:#9b90fb;font:500 19px ${MONO}">${text}</span>`;
const card = `${FACES}<body style="margin:0;width:1280px;height:640px;${ground(true)};font-family:${FONT};overflow:hidden;position:relative;text-align:center">
  <div style="position:absolute;left:320px;top:44px;width:640px">
    <img src="${mark}" width="84" height="84" alt="" style="border-radius:19px;box-shadow:0 18px 44px -14px rgba(111,95,245,.8)">
    <div style="font-size:74px;font-weight:700;letter-spacing:-2.8px;line-height:1.05;color:#f2f0ff;margin-top:14px">Lemma Charts</div>
    <div style="font-size:29px;line-height:1.3;color:#a9a5c8;margin-top:10px">Open-source financial charts for the web</div>
    <div style="display:flex;gap:10px;justify-content:center;margin-top:18px">${pill('Rust')}${pill('WebAssembly')}${pill('WebGPU')}</div>
  </div>
  <div style="position:absolute;left:140px;top:352px;width:1000px;height:400px;border:1px solid #3a3566;border-radius:18px;overflow:hidden;
    box-shadow:0 -30px 120px -30px rgba(111,95,245,.55)">
    <img src="${shot}" style="width:1000px;display:block;margin-top:-44px" alt="">
  </div>
</body>`;

const browser = await chromium.launch({executablePath});
try {
  async function render(name, html, width, height, omitBackground = false) {
    const page = await browser.newPage({viewport: {width, height}, deviceScaleFactor: 1});
    await page.setContent(`<!doctype html><html>${html}</html>`);
    await page.waitForFunction(() => [...document.images].every(image => image.complete));
    await page.evaluate(() => document.fonts.ready);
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
