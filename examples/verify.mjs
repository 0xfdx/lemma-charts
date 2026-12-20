#!/usr/bin/env node
// Check that an example really works, the way a new user would use it.
//
//   node examples/verify.mjs react              one example
//   node examples/verify.mjs all                every example
//   node examples/verify.mjs react --screenshot also save examples/react/screenshot.png
//   node examples/verify.mjs --sync             copy shared/feed.js into every example
//
// For each example the script:
//   1. copies the folder to an empty place outside the repository,
//   2. installs it with the Lemma Charts package built from this checkout
//      (dist/lemma-charts.tgz, or the file given with --package),
//   3. builds it and serves the result under a sub-path, like GitHub Pages,
//   4. opens it in Chrome and checks mount, live updates, resize, a change
//      of data source, unmount, and unmount while the chart still loads.
//
// Options: --package <file.tgz>  --software (draw on the CPU, for CI)  --keep (leave the copy)
import {chromium} from 'playwright-core';
import {execFileSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {cp, copyFile, mkdtemp, readFile, rm, stat, writeFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {extname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';

const here = fileURLToPath(new URL('.', import.meta.url));
const root = join(here, '..');

/**
 * What the script must know about each example.
 * `out` is the folder to serve after the build. `feed` is where the copy
 * of shared/feed.js lives. `charts` is how many charts the page shows.
 */
export const EXAMPLES = {
  vanilla: {out: '.', build: false, feed: 'feed.js'},
  typescript: {out: 'dist', feed: 'src/feed.js'},
  react: {out: 'dist', feed: 'src/feed.js'},
  nextjs: {out: 'out', feed: 'app/feed.js', env: {NEXT_PUBLIC_BASE_PATH: '/nested/app'}},
  vue: {out: 'dist', feed: 'src/feed.js'},
  svelte: {out: 'dist', feed: 'src/feed.js'},
  angular: {out: 'dist/browser', feed: 'src/app/feed.js'},
  'web-components': {out: '.', build: false, feed: 'feed.js', charts: 2}
};
/** Every example is served under this path, to catch asset addresses that only work at the top of a site. */
const BASE = '/nested/app/';
const TYPES = {'.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript',
  '.css': 'text/css', '.json': 'application/json', '.wasm': 'application/wasm', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.ico': 'image/x-icon', '.txt': 'text/plain', '.map': 'application/json'};

const args = process.argv.slice(2);
const flag = name => args.includes('--' + name);
const value = name => args.includes('--' + name) ? args[args.indexOf('--' + name) + 1] : null;
const names = args.filter((arg, i) => !arg.startsWith('--') && args[i - 1] !== '--package');

async function syncFeed(write) {
  const shared = await readFile(join(here, 'shared', 'feed.js'), 'utf8');
  for (const [name, config] of Object.entries(EXAMPLES)) {
    const copy = join(here, name, config.feed);
    if (!existsSync(join(here, name))) continue;
    if (write) await writeFile(copy, shared);
    else assert.equal(await readFile(copy, 'utf8'), shared,
      `examples/${name}/${config.feed} differs from examples/shared/feed.js. Run: node examples/verify.mjs --sync`);
  }
}

function run(command, commandArgs, cwd, env = {}) {
  execFileSync(command, commandArgs, {cwd, env: {...process.env, ...env}, stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8'});
}

function serveFolder(folder) {
  const server = createServer(async (req, res) => {
    const path = decodeURIComponent(req.url.split('?')[0]);
    if (!path.startsWith(BASE)) return res.writeHead(404).end('Outside the sub-path: ' + path);
    let file = join(folder, path.slice(BASE.length));
    try {
      if (!resolve(file).startsWith(resolve(folder))) throw new Error('outside');
      if ((await stat(file)).isDirectory()) file = join(file, 'index.html');
      res.writeHead(200, {'content-type': TYPES[extname(file)] ?? 'application/octet-stream'}).end(await readFile(file));
    } catch {
      res.writeHead(404).end('Not found: ' + path);
    }
  });
  return new Promise(done => server.listen(0, '127.0.0.1', () => done(server)));
}

async function check(name, config, url) {
  const executablePath = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/usr/bin/google-chrome', '/usr/bin/chromium'].find(path => path && existsSync(path));
  const browser = await chromium.launch({executablePath,
    args: flag('software') ? ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'] : []});
  try {
    const context = await browser.newContext({viewport: {width: 900, height: 640}});
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push('page error: ' + error.message));
    page.on('console', message => {
      // A page with no icon file gives a 404 for favicon.ico. That is not a fault of the example.
      if (message.type() === 'error' && !message.location().url.endsWith('favicon.ico')) errors.push('console: ' + message.text());
    });
    page.on('response', response => { if (response.status() >= 400 && !response.url().endsWith('favicon.ico')) errors.push(`${response.status()} ${response.url()}`); });
    const charts = config.charts ?? 1;
    const id = testid => `[data-testid="${testid}"]`;
    /** Count canvases (also inside shadow roots), running feeds and loaded candles. */
    const probe = () => page.evaluate(() => {
      const canvases = [];
      (function walk(node) {
        for (const el of node.querySelectorAll('*')) {
          if (el.tagName === 'CANVAS') canvases.push(el);
          if (el.shadowRoot) walk(el.shadowRoot);
        }
      })(document);
      return {
        canvases: canvases.length,
        width: canvases[0]?.width ?? 0,
        feeds: globalThis.__lemmaExample?.active ?? -1,
        loads: globalThis.__lemmaExample?.loads ?? -1,
        count: Number((document.querySelector('[data-testid="count"]')?.textContent ?? '').replace(/\D/g, '') || 0)
      };
    });
    const until = async (what, test, ms = 20_000) => {
      const end = Date.now() + ms;
      let last;
      while (Date.now() < end) {
        last = await probe();
        if (test(last)) return last;
        await page.waitForTimeout(100);
      }
      throw new Error(`${what}. Last state: ${JSON.stringify(last)}`);
    };
    const session = await context.newCDPSession(page);
    /** How many listeners sit on `window`. It must not grow when charts come and go. */
    const windowListeners = async () => {
      const {result} = await session.send('Runtime.evaluate', {expression: 'window'});
      const {listeners} = await session.send('DOMDebugger.getEventListeners', {objectId: result.objectId});
      return listeners.length;
    };

    await page.goto(url);
    // 1. Mount: each chart has three canvases, one feed and its candles.
    const mounted = await until('The chart did not show up', s => s.canvases === 3 * charts && s.count >= 500 && s.feeds === charts);
    assert.equal(mounted.loads, charts, 'each chart loads its history once');
    // 2. Update: the feed starts a new candle every few seconds.
    await until('No new candle came in', s => s.count > mounted.count);
    if (flag('screenshot')) await page.screenshot({path: join(here, name, 'screenshot.png')});
    // 3. Resize: the canvas follows its container.
    await page.click(id('size'));
    const resized = await until('The canvas did not follow the new size', s => s.width !== mounted.width && s.width > 0);
    assert.equal(resized.canvases, 3 * charts, 'a resize makes no extra canvas');
    await page.click(id('size'));
    // 4. Another data source: the old feed stops, the new one starts.
    await page.selectOption(id('symbol'), {index: 1});
    await until('The data source did not change cleanly', s => s.loads === 2 * charts && s.feeds === charts && s.count >= 500);
    // 5. Unmount: nothing is left.
    await page.click(id('toggle'));
    await until('Something was left after unmount', s => s.canvases === 0 && s.feeds === 0);
    const listeners = await windowListeners();
    // 6. Mount and unmount again right away, while the chart is still loading.
    for (let i = 0; i < 3; i++) {
      await page.click(id('toggle'));
      await page.click(id('toggle'));
    }
    await page.waitForTimeout(1500);
    const quiet = await probe();
    assert.deepEqual({canvases: quiet.canvases, feeds: quiet.feeds}, {canvases: 0, feeds: 0}, 'unmount while loading leaves nothing behind');
    assert.equal(await windowListeners(), listeners, 'no listener stays on window after unmount');
    // 7. Mount once more: exactly one set again.
    await page.click(id('toggle'));
    await until('The chart did not come back', s => s.canvases === 3 * charts && s.feeds === charts && s.count >= 500);
    assert.deepEqual(errors, [], 'the page reported errors');
  } finally {
    await browser.close();
  }
}

async function verify(name, packageFile) {
  const config = EXAMPLES[name];
  assert.ok(config, `Unknown example "${name}". Known: ${Object.keys(EXAMPLES).join(', ')}`);
  const work = await mkdtemp(join(tmpdir(), `lemma-example-${name}-`));
  let server;
  try {
    // A copy outside the repository proves that the folder stands on its own.
    await cp(join(here, name), work, {recursive: true,
      filter: source => !/(^|[\\/])(node_modules|dist|out|\.next|\.angular|\.svelte-kit|screenshot\.png)$/.test(source)});
    const manifest = JSON.parse(await readFile(join(work, 'package.json'), 'utf8'));
    assert.ok(manifest.dependencies?.['lemma-charts'], 'the example must depend on lemma-charts');
    manifest.dependencies['lemma-charts'] = 'file:' + packageFile;
    await writeFile(join(work, 'package.json'), JSON.stringify(manifest, null, 2));
    run('npm', ['install', '--no-audit', '--no-fund', '--no-package-lock'], work);
    if (config.build !== false) run('npm', ['run', 'build'], work, config.env);
    server = await serveFolder(join(work, config.out));
    await check(name, config, `http://127.0.0.1:${server.address().port}${BASE}`);
    console.log('ok  ', name);
  } catch (error) {
    const detail = [error.message, error.stdout, error.stderr].filter(Boolean).join('\n').trim();
    throw new Error(`Example "${name}" failed:\n${detail.split('\n').slice(-40).join('\n')}`);
  } finally {
    server?.close();
    if (flag('keep')) console.log('kept', work);
    else await rm(work, {recursive: true, force: true});
  }
}

if (flag('sync')) {
  await syncFeed(true);
  console.log('Copied examples/shared/feed.js into every example.');
} else {
  await syncFeed(false);
  const list = names.includes('all') || !names.length ? Object.keys(EXAMPLES) : names;
  let packageFile = value('package') ? resolve(value('package')) : join(root, 'dist', 'lemma-charts.tgz');
  assert.ok(existsSync(packageFile), `Package not found at ${packageFile}. Run "npm run build && npm run site" first, or pass --package.`);
  // npm keeps a hash of a file it installed. A copy with a new name avoids a stale one.
  const copy = join(await mkdtemp(join(tmpdir(), 'lemma-package-')), `lemma-charts-${Date.now()}.tgz`);
  await copyFile(packageFile, copy);
  let failed = 0;
  for (const name of list) {
    try { await verify(name, copy); }
    catch (error) { failed++; console.error(error.message); }
  }
  await rm(join(copy, '..'), {recursive: true, force: true});
  if (failed) process.exit(1);
  console.log(`${list.length} example${list.length === 1 ? '' : 's'} checked`);
}
