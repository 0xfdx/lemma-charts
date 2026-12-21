// Test the built website the way GitHub Pages serves it: from dist/, under
// the path /lemma-charts/. Run "npm run site" first.
//
// Every page is opened at a desktop size and at a phone size. The test
// fails on a missing file, a script error, a page with no heading, or two
// pages with the same title. Then it uses the pages that hold a chart:
// the home page, the playground, the script editor and the benchmark page.
import {chromium} from 'playwright-core';
import {existsSync} from 'node:fs';
import {readFile, stat} from 'node:fs/promises';
import {createServer} from 'node:http';
import {extname, join, resolve} from 'node:path';
import assert from 'node:assert/strict';
import {PAGES, BASE, ORIGIN} from '../site/build.mjs';

const dist = resolve('dist');
assert.ok(existsSync(join(dist, 'index.html')), 'dist/ is missing. Run "npm run site" first.');
const TYPES = {'.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json',
  '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.xml': 'application/xml',
  '.mp4': 'video/mp4', '.tgz': 'application/gzip'};
const server = createServer(async (req, res) => {
  const path = decodeURIComponent(req.url.split('?')[0]);
  try {
    if (!path.startsWith(BASE)) throw new Error('outside');
    let file = join(dist, path.slice(BASE.length));
    if ((await stat(file)).isDirectory()) file = join(file, 'index.html');
    res.writeHead(200, {'content-type': TYPES[extname(file)] ?? 'application/octet-stream'}).end(await readFile(file));
  } catch {
    // GitHub Pages answers a wrong address with 404.html.
    res.writeHead(404, {'content-type': 'text/html'}).end(await readFile(join(dist, '404.html')));
  }
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const origin = 'http://127.0.0.1:' + server.address().port;
const executablePath = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/chromium'].find(path => path && existsSync(path));
const browser = await chromium.launch({executablePath, args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader']});

async function open(context, path) {
  const page = await context.newPage();
  const problems = [];
  page.on('pageerror', error => problems.push('script error: ' + error.message));
  page.on('console', message => { if (message.type() === 'error') problems.push('console: ' + message.text()); });
  page.on('response', response => { if (response.status() >= 400) problems.push(`${response.status()} ${response.url()}`); });
  await page.goto(origin + BASE + path);
  return {page, problems};
}

try {
  const titles = new Map(), descriptions = new Map();
  for (const mobile of [false, true]) {
    const context = await browser.newContext(mobile
      ? {viewport: {width: 390, height: 800}, hasTouch: true, deviceScaleFactor: 2}
      : {viewport: {width: 1280, height: 800}});
    for (const item of PAGES) {
      const path = item.slug ? item.slug + '/' : '';
      const {page, problems} = await open(context, path + '?webgl');
      const facts = await page.evaluate(() => ({
        title: document.title,
        description: document.querySelector('meta[name=description]')?.content ?? '',
        canonical: document.querySelector('link[rel=canonical]')?.href ?? '',
        h1: document.querySelectorAll('h1').length,
        lang: document.documentElement.lang,
        wide: document.documentElement.scrollWidth > innerWidth + 1,
        imagesWithoutAlt: [...document.images].filter(image => !image.hasAttribute('alt')).length
      }));
      assert.equal(facts.h1, 1, `${path}: a page needs one main heading`);
      assert.equal(facts.lang, 'en', `${path}: the page language is set`);
      assert.equal(facts.canonical, ORIGIN + BASE + path, `${path}: canonical address`);
      assert.ok(facts.description.length >= 50 && facts.description.length <= 200, `${path}: description of a useful length`);
      assert.equal(facts.imagesWithoutAlt, 0, `${path}: every picture has an alt text`);
      assert.ok(!facts.wide, `${path}: the page is wider than the ${mobile ? 'phone' : 'desktop'} screen`);
      if (!mobile) {
        assert.ok(!titles.has(facts.title), `${path} and ${titles.get(facts.title)} have the same title`);
        assert.ok(!descriptions.has(facts.description), `${path} has the same description as another page`);
        titles.set(facts.title, path);
        descriptions.set(facts.description, path);
      }
      await page.waitForLoadState('networkidle');
      assert.deepEqual(problems, [], `${path} (${mobile ? 'phone' : 'desktop'})`);
      await page.close();
    }

    // The home page: text first, then the live chart takes the place of the picture.
    {
      const {page, problems} = await open(context, '?webgl');
      assert.ok(await page.locator('h1').isVisible());
      await page.waitForFunction(() => globalThis.home?.viewport().count === 3000, null, {timeout: 30_000});
      assert.equal(await page.locator('#stage img').count(), 0, 'the picture goes when the chart is ready');
      await page.click('#live-play');
      await page.waitForFunction(() => globalThis.home.viewport().count > 3000, null, {timeout: 15_000});
      assert.deepEqual(problems, [], 'home page');
      await page.close();
    }

    // The playground keeps working at its new address.
    {
      const {page, problems} = await open(context, 'playground/?webgl');
      await page.waitForFunction(() => window.demo?.viewport().count === 91000, null, {timeout: 30_000});
      assert.deepEqual(problems, [], 'playground');
      await page.close();
    }

    // The script editor.
    {
      const {page, problems} = await open(context, 'rhai/?webgl');
      // The page has an element with the id "lab", and a browser makes that a global
      // name too. So wait until the page script has put its own object there.
      await page.waitForFunction(() => typeof globalThis.lab?.row === 'function' && globalThis.lab.row(), null, {timeout: 30_000});
      const state = () => page.evaluate(() => ({
        name: lab.row()?.name ?? null,
        rows: lab.chart.indicators().rows.length,
        scripts: lab.chart.scripts().filter(script => script.custom).length,
        error: document.querySelector('#lab-error').hidden ? null : document.querySelector('#lab-error').textContent,
        status: document.querySelector('#lab-status').textContent
      }));
      const runCode = async code => {
        if (mobile) await page.click('[data-show=code]');
        await page.fill('#lab-code', code);
        await page.click('#lab-run');
        return state();
      };
      // Every ready-made script runs and ends up on the chart.
      for (const id of await page.evaluate(() => Object.keys(lab.TEMPLATES))) {
        if (mobile) await page.click('[data-show=code]');
        await page.selectOption('#lab-template', id);
        const now = await state();
        assert.equal(now.error, null, `template ${id} has an error: ${now.error}`);
        assert.deepEqual([now.rows, now.scripts], [1, 1], `template ${id} is on the chart once`);
      }
      assert.ok(await page.evaluate(() => lab.chart.signals().length > 0), 'the breakout script makes signal marks');
      const good = await state();
      // A typing mistake: a plain message, and the chart keeps the last good script.
      let now = await runCode('indicator("Typo");\nplot(smaa(close, 5));');
      assert.match(now.error, /Line 2/, 'the message names the line');
      assert.match(now.error, /sma/, 'the message suggests the right name');
      assert.equal(now.name, good.name, 'the chart still shows the last script that worked');
      // Not a script at all.
      now = await runCode('this is not a script {{{');
      assert.ok(now.error, 'broken text gives an error');
      assert.equal(now.name, good.name);
      // A loop that never ends is stopped, and the page stays alive.
      const before = Date.now();
      now = await runCode('indicator("Loop");\nlet i = 0;\nwhile true { i += 1; }\nplot(close);');
      assert.ok(now.error, 'an endless loop gives an error');
      assert.ok(Date.now() - before < 5000, 'an endless loop is stopped quickly');
      assert.equal(now.name, good.name);
      // A script that uses itself.
      now = await runCode('indicator("Circle");\nplot(use_indicator("playground")[0]);');
      assert.ok(now.error, 'a script that uses itself gives an error');
      assert.deepEqual([now.name, now.rows], [good.name, 1], 'the chart still shows the last script that worked');
      // Too long.
      now = await runCode('indicator("Long");\n' + '// filler\n'.repeat(3000) + 'plot(close);');
      assert.ok(now.error, 'a script over the length limit gives an error');
      // Many edits in a row leave one indicator and one saved script.
      for (let i = 0; i < 25; i++) {
        now = await runCode(`indicator("Edit ${i}");\nlet length = input("Length", ${5 + i}, 2, 500);\nplot(ema(close, length));`);
        assert.equal(now.error, null);
      }
      assert.deepEqual([now.name, now.rows, now.scripts], ['Edit 24 29', 1, 1], 'repeated edits do not pile up');
      // A setting field changes the indicator.
      if (mobile) await page.click('[data-show=chart]');
      await page.fill('#lab-inputs input', '40');
      await page.locator('#lab-inputs input').blur();
      assert.equal((await state()).name, 'Edit 24 40');
      // On a phone the code and the chart take turns.
      if (mobile) {
        assert.ok(!await page.locator('#lab-code').isVisible() && await page.locator('#lab-chart').isVisible());
        await page.click('[data-show=code]');
        assert.ok(await page.locator('#lab-code').isVisible() && !await page.locator('#lab-chart').isVisible());
      }
      assert.deepEqual(problems, [], 'script editor');
      await page.close();
      // A link can only name a ready-made script. Anything else gives the first one.
      for (const [query, wanted] of [['?example=breakout', 'breakout'], ['?example=%3Cscript%3E', 'average'], ['?example=constructor', 'average']]) {
        const linked = await open(context, 'rhai/' + query + '&webgl');
        await linked.page.waitForFunction(() => typeof globalThis.lab?.row === 'function' && globalThis.lab.row(), null, {timeout: 30_000});
        assert.equal(await linked.page.inputValue('#lab-template'), wanted, query);
        await linked.page.close();
      }
    }

    // The benchmark page draws its charts from the saved results.
    {
      const {page, problems} = await open(context, 'benchmarks/');
      await page.waitForSelector('#bench-charts .chart', {timeout: 15_000});
      assert.ok(await page.locator('#bench-charts .chart').count() >= 6, 'the benchmark page shows charts');
      assert.ok(await page.locator('#bench-charts .bar').count() >= 15, 'the charts have bars');
      assert.ok(await page.locator('#bench-table tbody tr').count() > 10, 'the benchmark page shows the table of all setups');
      assert.deepEqual(problems, [], 'benchmark page');
      await page.close();
    }

    // Search finds a heading, and every code block gets a copy button.
    if (!mobile) {
      const {page} = await open(context, 'docs/');
      await page.fill('.search input', 'prepend');
      await page.waitForSelector('.search li a');
      assert.match(await page.locator('.search li a').first().getAttribute('href'), /docs\/#|api\/#/);
      assert.equal(await page.locator('pre').count(), await page.locator('pre .copy').count());
      await page.close();
    }
    await context.close();
    console.log(mobile ? 'Phone' : 'Desktop', 'site pages passed');
  }

  // A wrong address gets the "not found" page with working links.
  const context = await browser.newContext();
  const page = await context.newPage();
  const response = await page.goto(origin + BASE + 'no/such/page/');
  assert.equal(response.status(), 404);
  await page.click('main a >> nth=1');
  assert.equal(new URL(page.url()).pathname, BASE + PAGES[1].slug + '/');
  await context.close();
  // The sitemap lists every page once.
  const sitemap = await readFile(join(dist, 'sitemap.xml'), 'utf8');
  assert.equal(sitemap.match(/<loc>/g).length, PAGES.length);
} finally {
  await browser.close();
  server.close();
}
