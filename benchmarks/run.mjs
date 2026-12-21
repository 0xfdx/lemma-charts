#!/usr/bin/env node
// Run the benchmark jobs in Chrome and save the numbers.
//
//   node benchmarks/run.mjs                 the full run (about 40 minutes)
//   node benchmarks/run.mjs --quick         small data, two trials (about 3 minutes)
//   node benchmarks/run.mjs --only initial,panzoom --libs lemma,echarts --trials 3
//
// Every trial starts a new browser, so one trial can not help or hurt the
// next. Results go to a new folder under docs/benchmarks/results/ unless
// --out names another folder.
import {execFileSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {mkdir, readFile, stat, writeFile} from 'node:fs/promises';
import {cpus, totalmem, platform, release, arch, homedir} from 'node:os';
import {fileURLToPath} from 'node:url';
import {join, resolve} from 'node:path';
import {serve} from './server.mjs';
import {WASM_PACK_ARGS} from '../tools/build.mjs';
import {chromePath, launchArgs, withBrowser, timeout, openPage, picture, pageJob} from './lib/chrome.mjs';
import {summarize, toCsv} from './lib/summarize.mjs';

const here = fileURLToPath(new URL('.', import.meta.url));
const root = join(here, '..');
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

// ---- What to run ----

function options(argv) {
  const out = {quick: false, headed: false, software: false, trials: null, only: null, libs: null,
    out: null, dpr: 1, timeoutMs: 240_000, seed: 1, webgl: false, label: null};
  for (let i = 2; i < argv.length; i++) {
    const [name, inline] = argv[i].split('=');
    const value = () => inline ?? argv[++i];
    if (name === '--quick') out.quick = true;
    else if (name === '--headed') out.headed = true;
    else if (name === '--software') out.software = true;
    else if (name === '--webgl') out.webgl = true;
    else if (name === '--trials') out.trials = Number(value());
    else if (name === '--only') out.only = value().split(',');
    else if (name === '--libs') out.libs = value().split(',');
    else if (name === '--out') out.out = value();
    else if (name === '--label') out.label = value();
    else if (name === '--dpr') out.dpr = Number(value());
    else if (name === '--seed') out.seed = Number(value());
    else if (name === '--timeout') out.timeoutMs = Number(value()) * 1000;
    else throw new Error('Unknown option ' + name);
  }
  return out;
}

const ALL_LIBS = ['lemma', 'lightweight', 'echarts'];

/** The list of test setups. Each one is run `trials` times. */
function plan(opt) {
  const libs = opt.libs ?? ALL_LIBS;
  const q = opt.quick;
  const jobs = [];
  const add = (workload, lib, config) => jobs.push({workload, lib, config: {seed: opt.seed, webgl: opt.webgl, ...config}});
  const big = q ? 100_000 : 1_000_000;
  for (const size of q ? [10_000] : [10_000, 100_000, 1_000_000]) {
    for (const view of ['recent', 'all']) {
      for (const lib of libs) {
        add('initial', lib, {size, view, format: lib === 'lemma' ? 'objects' : undefined});
        // Lemma Charts also takes one packed number array. That is a
        // second way in, so it is measured as its own row.
        if (lib === 'lemma') add('initial', lib, {size, view, format: 'packed'});
        // With its default settings Lightweight Charts stops zooming out
        // at two bars for each pixel. The "dense" row lifts that limit and
        // turns on the library's own joining of thin bars.
        if (lib === 'lightweight' && view === 'all') add('initial', lib, {size, view, variant: 'dense'});
        if (size === big && !q) {
          if (lib === 'lemma') add('initial', lib, {size, view, format: 'objects', variant: 'webgl2'});
          if (lib === 'lightweight' && view === 'all') add('initial', lib, {size, view, variant: 'dense-precomputed'});
        }
      }
    }
  }
  for (const lib of libs) {
    const config = {size: big, durationMs: q ? 4000 : 12_000};
    add('panzoom', lib, config);
    if (lib === 'lemma') add('panzoom', lib, {...config, variant: 'webgl2'});
    if (lib === 'lightweight') {
      add('panzoom', lib, {...config, variant: 'dense'});
      if (!q) add('panzoom', lib, {...config, variant: 'dense-precomputed'});
    }
  }
  // The same path once more on a screen with two real pixels for each CSS pixel.
  if (!q) {
    for (const lib of libs) add('panzoom', lib, {size: big, durationMs: 12_000, dpr: 2, variant: lib === 'lightweight' ? 'dense' : undefined});
  }
  for (const rate of [100, 1000]) {
    for (const lib of libs) add('stream', lib, {size: q ? 10_000 : 100_000, rate, durationMs: q ? 3000 : 10_000});
  }
  for (const kind of ['sma', 'ema', 'rsi']) {
    for (const lib of libs) add('indicators', lib, {size: q ? 10_000 : 100_000, kind, updates: q ? 10 : 30, decimals: 6});
  }
  for (const lib of libs) add('drawings', lib, {size: q ? 10_000 : 100_000, objects: 1000});
  for (const size of q ? [100_000] : [100_000, 1_000_000]) {
    for (const lib of libs) {
      add('memory', lib, {size, format: lib === 'lemma' ? 'objects' : undefined});
      if (lib === 'lemma') add('memory', lib, {size, format: 'packed'});
    }
  }
  for (const lib of libs) add('startup', lib, {});
  return opt.only ? jobs.filter(job => opt.only.includes(job.workload)) : jobs;
}

// ---- One trial of the two jobs that need more than one page call ----

/** Memory of the Chrome processes, in MB, read with `ps`. Not on Windows. */
async function processMemory(browserSession) {
  if (platform() === 'win32') return {};
  const {processInfo} = await browserSession.send('SystemInfo.getProcessInfo');
  const ids = processInfo.map(item => item.id);
  const text = execFileSync('ps', ['-o', 'pid=,rss=', '-p', ids.join(',')], {encoding: 'utf8'});
  const rss = new Map(text.trim().split('\n').map(line => line.trim().split(/\s+/).map(Number)));
  const sum = type => processInfo.filter(item => item.type === type).reduce((total, item) => total + (rss.get(item.id) ?? 0), 0);
  const mb = kb => Math.round(kb / 102.4) / 10;
  return {rendererRssMb: mb(sum('renderer')), gpuRssMb: mb(sum('GPU')), browserRssMb: mb(sum('browser'))};
}

async function memoryJob(opt, base, job) {
  return withBrowser(opt, async (browser, context) => {
    const {page} = await openPage(context, base + '/page/run.html');
    await page.waitForFunction(() => window.__ready);
    const session = await context.newCDPSession(page);
    const browserSession = await browser.newBrowserCDPSession();
    const mb = bytes => Math.round(bytes / 1048576 * 10) / 10;
    async function measure() {
      // Clean up twice with a pause, so memory that is free is given back first.
      await session.send('HeapProfiler.collectGarbage');
      await sleep(400);
      await session.send('HeapProfiler.collectGarbage');
      await sleep(400);
      const heap = await session.send('Runtime.getHeapUsage');
      return {heapUsedMb: mb(heap.usedSize), backingStoreMb: mb(heap.backingStorageSize ?? 0), ...await processMemory(browserSession)};
    }
    const library = await page.evaluate(lib => bench.memory.load(lib), job.lib);
    const baseline = await measure();
    let peak = baseline.rendererRssMb ?? null, sampling = true;
    const sampler = (async () => {
      while (sampling) {
        const now = await processMemory(browserSession).catch(() => ({}));
        if (now.rendererRssMb > peak) peak = now.rendererRssMb;
        await sleep(100);
      }
    })();
    const filled = await timeout(page.evaluate(config => bench.memory.fill(config), job.config), opt.timeoutMs);
    sampling = false;
    await sampler;
    const steady = await measure();
    // A fast load can end between two samples. The settled size counts as a sample too.
    if (steady.rendererRssMb > peak) peak = steady.rendererRssMb;
    steady.wasmMb = filled.wasmBytes == null ? null : mb(filled.wasmBytes);
    const shot = await picture(page);
    const gone = await page.evaluate(() => bench.memory.destroy());
    const afterDestroy = await measure();
    afterDestroy.wasmMb = gone.wasmBytes == null ? null : mb(gone.wasmBytes);
    const round = value => Math.round(value * 10) / 10;
    const growth = Object.fromEntries(['heapUsedMb', 'backingStoreMb', 'rendererRssMb', 'gpuRssMb']
      .filter(name => steady[name] != null)
      .map(name => [name, round(steady[name] - baseline[name])]));
    if (peak != null) growth.peakRendererRssMb = round(peak - baseline.rendererRssMb);
    // What stays after destroy(), counted from the size before the chart was made.
    const left = Object.fromEntries(['heapUsedMb', 'rendererRssMb'].filter(name => afterDestroy[name] != null)
      .map(name => [name, round(afterDestroy[name] - baseline[name])]));
    return {library, backend: filled.backend, size: job.config.size, baseline, peakRendererRssMb: peak, steady,
      afterDestroy, growth, left, picture: shot, check: {count: filled.count, expectedCount: job.config.size, ok: filled.count === job.config.size}};
  });
}

/** Load the start page two times in one browser: first with an empty cache, then with a filled one. */
async function startupJob(opt, base, job) {
  return withBrowser(opt, async (browser, context) => {
    const out = {};
    for (const cache of ['cold', 'warm']) {
      const page = await context.newPage();
      const session = await context.newCDPSession(page);
      await session.send('Network.enable');
      const requests = new Map();
      session.on('Network.responseReceived', event => requests.set(event.requestId, {
        path: new URL(event.response.url).pathname, status: event.response.status,
        fromCache: !!(event.response.fromDiskCache || event.response.fromPrefetchCache), bytes: 0, decoded: 0}));
      session.on('Network.requestServedFromCache', event => { const r = requests.get(event.requestId); if (r) r.fromCache = true; });
      session.on('Network.dataReceived', event => { const r = requests.get(event.requestId); if (r) r.decoded += event.dataLength; });
      session.on('Network.loadingFinished', event => { const r = requests.get(event.requestId); if (r) r.bytes = event.encodedDataLength; });
      await page.goto(base + '/page/startup.html?lib=' + job.lib);
      await timeout(page.waitForFunction(() => window.__startup, null, {timeout: 0}), opt.timeoutMs);
      const marks = await page.evaluate(() => window.__startup);
      if (marks.error) throw new Error(marks.error);
      await sleep(200);
      // Count the files of the chart library only, not the test page around it.
      const list = [...requests.values()].filter(r => r.path.startsWith('/lemma/') || r.path.startsWith('/vendor/'));
      const shot = await picture(page);
      out[cache] = {...marks, picture: shot,
        libraryRequests: list.length,
        libraryRequestsFromCache: list.filter(r => r.fromCache).length,
        libraryTransferredBytes: list.reduce((sum, r) => sum + (r.fromCache ? 0 : r.bytes), 0),
        libraryRawBytes: list.reduce((sum, r) => sum + r.decoded, 0),
        files: list.map(r => ({path: r.path, transferred: r.fromCache ? 0 : r.bytes, raw: r.decoded, fromCache: r.fromCache})),
        wasmCompileMs: await page.evaluate(() => window.__compileProbe?.() ?? null),
        check: {count: marks.count, expectedCount: 1000, ok: marks.count === 1000}};
      await page.close();
    }
    return out;
  });
}

// ---- Facts about this computer and this run ----

/** The release settings of Cargo.toml in one line. They are read from the file, so this text is never out of date. */
async function cargoProfile() {
  const parts = [];
  let section = '';
  for (const line of (await readFile(join(root, 'Cargo.toml'), 'utf8')).split('\n')) {
    const head = line.match(/^\[(.+)\]$/);
    if (head) { section = head[1]; continue; }
    const pair = line.match(/^([a-z-]+)\s*=\s*"?([^"#]+?)"?\s*(#.*)?$/);
    if (!pair || !section.startsWith('profile.release')) continue;
    const crate = section.replace(/^profile\.release(\.package\.)?/, '');
    parts.push(`${crate ? crate + ' ' : ''}${pair[1]} ${pair[2]}`);
  }
  return 'release: ' + parts.join(', ');
}

function quiet(command, args) {
  try { return execFileSync(command, args, {encoding: 'utf8', cwd: root, stdio: ['ignore', 'pipe', 'ignore']}).trim(); }
  catch { return null; }
}

async function environment(opt, base, jobs, trials) {
  const lock = JSON.parse(await readFile(join(here, 'package-lock.json'), 'utf8'));
  const version = name => lock.packages?.['node_modules/' + name]?.version ?? null;
  const rootPackage = JSON.parse(await readFile(join(root, 'package.json'), 'utf8'));
  const page = await withBrowser(opt, async (browser, context) => {
    const {page} = await openPage(context, base + '/page/run.html');
    await page.waitForFunction(() => window.__ready);
    return {browser: 'Chrome ' + browser.version(), ...await page.evaluate(() => bench.environment())};
  });
  const wasm = await stat(join(root, 'pkg', 'lemma_charts_bg.wasm'));
  const power = platform() === 'darwin' ? {
    source: quiet('pmset', ['-g', 'batt'])?.split('\n')[0]?.replace(/^Now drawing from /, '').replaceAll("'", '') ?? null,
    lowPowerMode: /lowpowermode\s+1/.test(quiet('pmset', ['-g']) ?? '')
  } : {source: null, lowPowerMode: null};
  return {
    date: new Date().toISOString(),
    label: opt.label,
    commit: quiet('git', ['rev-parse', 'HEAD']),
    // True when files differ from that commit. A clean tree is best for results you publish.
    uncommittedChanges: !!quiet('git', ['status', '--porcelain', '--', 'crates', 'index.js', 'controls.js', 'benchmarks', 'Cargo.lock', 'Cargo.toml']),
    seed: opt.seed,
    trials,
    profile: opt.quick ? 'quick' : 'full',
    computer: {
      os: platform() === 'darwin' ? 'macOS ' + (quiet('sw_vers', ['-productVersion']) ?? release()) : platform() + ' ' + release(),
      arch: arch(),
      cpu: cpus()[0]?.model ?? null,
      cores: cpus().length,
      memoryGb: Math.round(totalmem() / 2 ** 30),
      power
    },
    browser: {
      name: page.browser,
      headless: !opt.headed,
      launchArgs: launchArgs(opt),
      gpu: page.webglRenderer,
      softwareRendering: page.softwareRendering,
      webgpu: page.webgpu,
      devicePixelRatio: page.devicePixelRatio,
      viewport: page.viewport,
      chartSize: page.chartSize,
      refreshMs: page.refreshMs,
      cacheState: 'A new browser with an empty profile for every trial.'
    },
    versions: {
      'lemma-charts': rootPackage.version + ' (this checkout, commit above)',
      'lightweight-charts': version('lightweight-charts'),
      echarts: version('echarts'),
      node: process.version,
      'playwright-core': JSON.parse(await readFile(join(root, 'node_modules', 'playwright-core', 'package.json'), 'utf8')).version,
      rustc: quiet('rustc', ['--version']) ?? quiet(join(homedir(), '.cargo', 'bin', 'rustc'), ['--version'])
    },
    lemmaBuild: {
      command: 'wasm-pack ' + WASM_PACK_ARGS.join(' '),
      cargoProfile: await cargoProfile(),
      wasmBytes: wasm.size,
      forcedWebGL2: opt.webgl
    },
    jobs: jobs.length
  };
}

// ---- Main ----

const opt = options(process.argv);
if (!chromePath) throw new Error('Chrome not found. Set CHROME to its path.');
if (!existsSync(join(root, 'pkg', 'lemma_charts_bg.wasm'))) throw new Error('Build the library first: npm run build');
if (!existsSync(join(here, 'node_modules', 'echarts'))) throw new Error('Install the other libraries first: npm ci --prefix benchmarks');

const jobs = plan(opt);
const trials = opt.trials ?? (opt.quick ? 2 : 5);
const server = await serve();
const base = 'http://127.0.0.1:' + server.address().port;
const stamp = new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-');
const outDir = opt.out ? resolve(process.cwd(), opt.out) : join(root, 'docs', 'benchmarks', 'results', stamp + (opt.quick ? '-quick' : ''));
await mkdir(join(outDir, 'pictures'), {recursive: true});

const env = await environment(opt, base, jobs, trials);
console.log(`${jobs.length} test setups × ${trials} trials · ${env.browser.name} · ${env.browser.gpu}`);
if (env.browser.softwareRendering) console.log('Note: the browser draws on the CPU (software rendering). Do not use these numbers as GPU results.');

const raw = [];
const started = Date.now();
// Trials go round by round: every setup once, then every setup again.
// So a slow minute of the computer does not hit one library only.
for (let trial = 1; trial <= trials; trial++) {
  for (const job of jobs) {
    const name = [job.workload, job.lib, ...Object.entries(job.config)
      .filter(([key, value]) => !['seed', 'webgl', 'decimals', 'updates', 'durationMs'].includes(key) && value != null && value !== false)
      .map(([key, value]) => key + '=' + value)].join(' ');
    const entry = {workload: job.workload, lib: job.lib, config: job.config, trial};
    const begin = Date.now();
    const shot = trial === 1 && job.workload === 'initial'
      ? join(outDir, 'pictures', [job.lib, job.config.variant, job.config.size, job.config.view, job.config.format === 'packed' ? 'packed' : null]
        .filter(Boolean).join('-') + '.png') : null;
    try {
      if (job.workload === 'memory') entry.result = await memoryJob(opt, base, job);
      else if (job.workload === 'startup') {
        // One browser gives two rows: the first load and the second load.
        const both = await startupJob(opt, base, job);
        for (const cache of ['cold', 'warm']) {
          raw.push({...entry, config: {...job.config, cache}, status: 'ok', result: both[cache]});
        }
        console.log(`[${trial}/${trials}] ${name}: cold ${Math.round(both.cold.firstPictureMs)} ms, warm ${Math.round(both.warm.firstPictureMs)} ms`);
        continue;
      } else entry.result = await pageJob(opt, base, job, shot);
      entry.status = entry.result.supported === false ? 'unsupported' : 'ok';
      if (entry.result.note) entry.note = entry.result.note;
    } catch (error) {
      entry.status = error.message === 'timeout' ? 'timeout' : 'error';
      entry.note = error.message === 'timeout' ? `No result after ${opt.timeoutMs / 1000} seconds.` : String(error.message).slice(0, 400);
    }
    entry.seconds = Math.round((Date.now() - begin) / 100) / 10;
    raw.push(entry);
    const checks = entry.status !== 'ok' ? '' : entry.result.check?.ok === false ? ' · DATA CHECK FAILED'
      : entry.result.picture?.drawn === false ? ' · NOTHING DRAWN' : entry.result.viewReached === false ? ' · view not reached' : '';
    console.log(`[${trial}/${trials}] ${name}: ${entry.status}${checks} (${entry.seconds} s)`);
  }
}
server.close();

const rows = summarize(raw);
env.wallClockMinutes = Math.round((Date.now() - started) / 6000) / 10;
await writeFile(join(outDir, 'env.json'), JSON.stringify(env, null, 2) + '\n');
await writeFile(join(outDir, 'raw.json'), JSON.stringify(raw) + '\n');
await writeFile(join(outDir, 'summary.json'), JSON.stringify({env, rows}, null, 2) + '\n');
await writeFile(join(outDir, 'summary.csv'), toCsv(rows));
const bad = rows.filter(row => row.status !== 'ok' && row.status !== 'unsupported');
const wrong = rows.filter(row => !row.checksOk || !row.picturesOk);
console.log(`\nSaved ${raw.length} trials to ${outDir}`);
console.log(`${rows.length} setups: ${rows.length - bad.length} ran, ${bad.length} failed or timed out, ${wrong.length} with a failed check.`);
for (const row of [...bad, ...wrong]) console.log('  look at:', row.workload, row.lib, JSON.stringify(row.params), row.status, row.note ?? '');
