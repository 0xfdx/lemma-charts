#!/usr/bin/env node
// Install the packed library in an empty project outside the repository
// and check that it works there, the way a new user would use it.
//
//   node tools/consumer-test.mjs [dist/lemma-charts.tgz] [--software] [--keep]
//
// It checks:
//   - the files and the entry points of the package,
//   - the TypeScript types, in strict mode,
//   - a plain HTML page with no bundler, served under a sub-path,
//   - a project built with a bundler (Vite), served under a sub-path,
//   - that the WebAssembly file comes with the right content type,
//   - that destroy() leaves no canvas and no listener behind.
//
// --software lets Chrome draw on the CPU (for CI). --keep leaves the
// test project on disk so you can look at it.
import {chromium} from 'playwright-core';
import {execFileSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {cp, copyFile, mkdir, mkdtemp, readdir, readFile, rm, stat, writeFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {extname, join, resolve} from 'node:path';
import assert from 'node:assert/strict';

const args = process.argv.slice(2);
const tarball = resolve(args.find(arg => !arg.startsWith('--')) ?? 'dist/lemma-charts.tgz');
const software = args.includes('--software');
assert.ok(existsSync(tarball), `No package at ${tarball}. Run "npm run build && npm run site" first.`);
const BASE = '/some/sub/path/';
const TYPES = {'.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css',
  '.wasm': 'application/wasm', '.json': 'application/json', '.svg': 'image/svg+xml'};

const work = await mkdtemp(join(tmpdir(), 'lemma-consumer-'));
const run = (command, commandArgs, cwd = work) => execFileSync(command, commandArgs, {cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe']});
const step = text => console.log('ok   ' + text);

function serveFolder(folder) {
  const seen = [];
  const server = createServer(async (req, res) => {
    const path = decodeURIComponent(req.url.split('?')[0]);
    let file = join(folder, path.startsWith(BASE) ? path.slice(BASE.length) : '\0');
    try {
      if ((await stat(file)).isDirectory()) file = join(file, 'index.html');
      const type = TYPES[extname(file)] ?? 'application/octet-stream';
      seen.push({path, type});
      res.writeHead(200, {'content-type': type}).end(await readFile(file));
    } catch {
      res.writeHead(404).end('Not found');
    }
  });
  return new Promise(done => server.listen(0, '127.0.0.1', () => done({server, seen, url: () => `http://127.0.0.1:${server.address().port}${BASE}`})));
}

/** Open a page that sets `window.ready` after its chart is drawn, and test the chart there. */
async function checkPage(browser, url, name) {
  const context = await browser.newContext({viewport: {width: 900, height: 600}});
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => {
    const kind = message.type();
    if (kind !== 'error' && kind !== 'warning') return;
    if (message.location().url.endsWith('favicon.ico')) return;
    if (kind === 'warning') {
      // When Chrome draws on the CPU, its graphics driver prints its own warnings.
      // They say nothing about the library, so only errors count in that mode.
      if (software) return;
      // Chrome prints this line by itself when the machine has no WebGPU.
      // The chart then draws with WebGL2. That is fine.
      if (message.text() === 'No available adapters.') return;
    }
    errors.push(`${kind}: ${message.text()}`);
  });
  page.on('response', response => { if (response.status() >= 400 && !response.url().endsWith('favicon.ico')) errors.push(`${response.status()} ${response.url()}`); });
  const session = await context.newCDPSession(page);
  /** The kinds of listeners on `window`, like "resize resize". */
  const listeners = async () => {
    const {result} = await session.send('Runtime.evaluate', {expression: 'window'});
    const found = (await session.send('DOMDebugger.getEventListeners', {objectId: result.objectId})).listeners;
    return found.map(item => item.type).sort().join(' ');
  };
  await page.goto(url);
  await page.waitForFunction(() => window.ready || window.failed, null, {timeout: 30_000});
  assert.equal(await page.evaluate(() => window.failed ?? null), null, name + ': the page failed');
  // The chart is alive now and listens for a change of the window size.
  const alive = await listeners();
  assert.equal(alive.split(' ').filter(type => type === 'resize').length, 1, name + ': one resize listener for one chart');
  const result = await page.evaluate(async () => {
    const chart = window.chart;
    const out = {count: chart.viewport().count, canvases: document.querySelectorAll('#chart canvas').length,
      indicators: chart.indicators().rows.length, width: document.querySelector('#chart canvas').width};
    // A second chart is on its own: its data does not touch the first.
    const second = await window.createChart(document.querySelector('#second'), {controls: false});
    second.setData([{time: 0, open: 1, high: 2, low: 1, close: 2}]);
    out.secondCount = second.viewport().count;
    out.firstCountAfter = chart.viewport().count;
    second.destroy();
    chart.destroy();
    chart.destroy(); // a second call must do no harm
    out.canvasesAfter = document.querySelectorAll('canvas').length;
    let threw = false;
    try { chart.setData([]); } catch { threw = true; }
    out.throwsAfterDestroy = threw;
    return out;
  });
  assert.deepEqual(result, {count: 100, canvases: 3, indicators: 1, width: result.width, secondCount: 1,
    firstCountAfter: 100, canvasesAfter: 0, throwsAfterDestroy: true}, name);
  assert.ok(result.width > 100, name + ': the canvas has a size');
  // After destroy() only the listeners of the test tool itself may be left.
  assert.equal(await listeners(), alive.split(' ').filter(type => type !== 'resize').join(' '), name + ': destroy() left listeners on window');
  assert.deepEqual(errors, [], name + ': the browser reported problems');
  await context.close();
}

// The page code that both the plain HTML test and the bundler test use.
const PAGE_SCRIPT = importFrom => `
import { createChart } from '${importFrom}';
try {
  const chart = await createChart(document.querySelector('#chart'));
  const start = Date.UTC(2026, 0, 1);
  chart.setData(Array.from({ length: 100 }, (_, i) => ({
    time: start + i * 60_000, open: 100 + i, high: 102 + i, low: 99 + i, close: 101 + i, volume: 1000 + i
  })));
  chart.addIndicator('rsi');
  await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
  Object.assign(window, { chart, createChart, ready: true });
} catch (error) {
  window.failed = String(error?.message ?? error);
}
`;
const PAGE_HTML = script => `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Lemma Charts consumer test</title>
<div id="chart" style="height:420px"></div>
<div id="second" style="height:200px"></div>
${script}
</html>
`;

let browser, servers = [];
try {
  // ---- Install ----
  await writeFile(join(work, 'package.json'), JSON.stringify({name: 'consumer', private: true, type: 'module'}, null, 2));
  // npm remembers a file by its name. A fresh name makes sure this exact file is used.
  const copy = join(work, `lemma-charts-${Date.now()}.tgz`);
  await copyFile(tarball, copy);
  run('npm', ['install', '--no-audit', '--no-fund', copy, 'typescript@5.9.3', 'vite@8.4.4']);
  const installed = join(work, 'node_modules', 'lemma-charts');
  for (const file of ['index.js', 'controls.js', 'index.d.ts', 'pkg/lemma_charts.js', 'pkg/lemma_charts_bg.wasm', 'LICENSE', 'README.md', 'package.json']) {
    assert.ok(existsSync(join(installed, file)), 'the installed package has no ' + file);
  }
  assert.ok(!existsSync(join(installed, 'crates')) && !existsSync(join(installed, 'benchmarks')) && !existsSync(join(installed, 'site')),
    'source folders must not be in the package');
  step('installs in an empty project without Rust');

  // ---- Entry points ----
  const probe = run('node', ['--input-type=module', '-e',
    `const m = await import('lemma-charts'); const wasm = import.meta.resolve('lemma-charts/wasm');
     console.log(JSON.stringify({names: Object.keys(m), wasm: wasm.endsWith('pkg/lemma_charts_bg.wasm')}));`]);
  assert.deepEqual(JSON.parse(probe), {names: ['createChart', 'createChartLayout'], wasm: true});
  step('exports createChart, createChartLayout and the lemma-charts/wasm path');

  // ---- Types ----
  await writeFile(join(work, 'types.ts'), `import { createChart, createChartLayout, type ChartLayout, type Candle, type Chart, type Options, type Plugin, type Source } from 'lemma-charts';
const options: Options = { intervalMs: 60_000, decimals: 2, controls: false, timeframes: [60_000, 300_000] };
const candle: Candle = { time: 0, open: 1, high: 2, low: 1, close: 2 };
const source: Source = {
  load: async ({ signal }) => (signal.aborted ? [] : [candle]),
  subscribe(push, { signal }) { const id = setInterval(() => push(candle), 1000); signal.addEventListener('abort', () => clearInterval(id)); }
};
const plugin: Plugin = chart => chart.addOverlay((ctx, c) => ctx.fillRect(0, c.priceToY(1), c.viewport().width, 1));
export async function demo(el: HTMLElement): Promise<Chart> {
  const chart = await createChart(el, options);
  const loaded: number = chart.setData(new Float64Array([0, 1, 2, 1, 2, 0]));
  const changed: boolean = chart.update(candle) && chart.tick(60_000, 2, 1);
  await chart.setSource(source);
  const id: number | undefined = chart.addIndicator('sma');
  if (id !== undefined) chart.setInputs(id, [30]);
  const off = chart.use(plugin);
  const first: string | undefined = chart.signals(0, 10)[0]?.label;
  const x: number | undefined = chart.timeToX(0);
  chart.setTimeframe(chart.timeframes[0]);
  const saved: string = chart.saveDrawings();
  chart.restoreDrawings(saved);
  off();
  void [loaded, changed, first, x];
  return chart;
}
export async function split(el: HTMLElement): Promise<ChartLayout> {
  const pair = await createChartLayout(el, { ...options, periods: [60_000, 300_000] });
  await pair.setSource(source);
  pair.setLayout({ direction: 'rows', active: 1, drawings: true });
  pair.charts[1].setTimeframe(60_000);
  // @ts-expect-error only two panes exist
  pair.setLayout({ active: 2 });
  return pair;
}
// @ts-expect-error a candle needs a close price
export const bad: Candle = { time: 0, open: 1, high: 2, low: 1 };
`);
  run(join(work, 'node_modules', '.bin', 'tsc'), ['--noEmit', '--strict', '--target', 'es2022', '--module', 'esnext',
    '--moduleResolution', 'bundler', '--lib', 'es2022,dom', '--skipLibCheck', 'false', 'types.ts']);
  step('types compile in strict mode');

  browser = await chromium.launch({
    executablePath: [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
      '/usr/bin/google-chrome', '/usr/bin/chromium'].find(path => path && existsSync(path)),
    args: software ? ['--enable-unsafe-swiftshader', '--use-angle=swiftshader'] : []
  });

  // ---- Plain HTML, no bundler ----
  const plain = join(work, 'plain');
  await mkdir(join(plain, 'vendor', 'lemma-charts'), {recursive: true});
  for (const file of ['index.js', 'controls.js']) await copyFile(join(installed, file), join(plain, 'vendor', 'lemma-charts', file));
  await cp(join(installed, 'pkg'), join(plain, 'vendor', 'lemma-charts', 'pkg'), {recursive: true});
  await writeFile(join(plain, 'index.html'), PAGE_HTML(`<script type="module">${PAGE_SCRIPT('./vendor/lemma-charts/index.js')}</script>`));
  const plainServer = await serveFolder(plain);
  servers.push(plainServer.server);
  await checkPage(browser, plainServer.url(), 'plain HTML');
  const wasm = plainServer.seen.find(item => item.path.endsWith('.wasm'));
  assert.equal(wasm?.type, 'application/wasm', 'the WebAssembly file was not asked for, or had the wrong type');
  assert.ok(wasm.path.startsWith(BASE), 'the WebAssembly file was asked for outside the sub-path');
  step('plain HTML page works under a sub-path, WebAssembly sent as application/wasm');

  // ---- With a bundler ----
  const app = join(work, 'bundled');
  await mkdir(app, {recursive: true});
  await writeFile(join(app, 'index.html'), PAGE_HTML('<script type="module" src="./main.js"></script>'));
  await writeFile(join(app, 'main.js'), PAGE_SCRIPT('lemma-charts'));
  run(join(work, 'node_modules', '.bin', 'vite'), ['build', '--base', './', '--outDir', 'dist', '--logLevel', 'error'], app);
  const built = await readdir(join(app, 'dist', 'assets'));
  assert.ok(built.some(name => name.endsWith('.wasm')), 'the bundler did not copy the WebAssembly file');
  const appServer = await serveFolder(join(app, 'dist'));
  servers.push(appServer.server);
  await checkPage(browser, appServer.url(), 'bundled app');
  step('Vite build works under a sub-path with no extra setup');

  console.log('Consumer test passed for ' + tarball);
} finally {
  await browser?.close();
  for (const server of servers) server.close();
  if (args.includes('--keep')) console.log('kept ' + work);
  else await rm(work, {recursive: true, force: true});
}
