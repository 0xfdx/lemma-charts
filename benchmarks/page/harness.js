// The benchmark jobs. This file runs inside the browser page.
//
// Each job loads one chart library through its adapter, gives it the same
// made-up candles, and measures one thing. The command-line runner
// (run.mjs) calls `bench.run(config)` and saves what comes back. The page
// (index.html) calls the same function when you press Run.
import {candles, ticks, tickBars, checksum, candleAt, STEP_MS} from '../lib/data.js';
import {summary} from '../lib/stats.js';
import {makers, LENGTHS} from '../lib/indicators.js';
import {windowAt, NEAR} from '../lib/trace.js';

export const LIBRARIES = ['lemma', 'lightweight', 'echarts'];
/** How many newest bars the "recent" view shows. */
export const RECENT = 200;

const now = () => performance.now();
const nextFrame = () => new Promise(resolve => requestAnimationFrame(resolve));
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

/**
 * Wait for the next frame. Gives back when the frame started and when its
 * work on the main thread was done.
 */
function afterFrame() {
  return new Promise(resolve => requestAnimationFrame(start => {
    const {port1, port2} = new MessageChannel();
    port1.onmessage = () => resolve({start, end: now()});
    port2.postMessage(0);
  }));
}

/**
 * Wait until the chart has drawn what it was last given.
 * `work` is when the main thread finished the frame that drew it.
 * `shown` is the start of the frame after that one. By then the drawn
 * frame has been handed to the screen.
 * `frameMs` is how long the main thread worked in the drawing frame. The
 * wait for the screen is not in it.
 */
async function painted(chart) {
  await chart.settled?.();
  const frame = await afterFrame();
  await nextFrame();
  return {work: frame.end, shown: now(), frameMs: Math.max(0, frame.end - frame.start)};
}

async function frames(count) {
  for (let i = 0; i < count; i++) await nextFrame();
}

function host() {
  let el = document.querySelector('#chart');
  if (!el) {
    el = document.createElement('div');
    el.id = 'chart';
    document.body.append(el);
  }
  el.replaceChildren();
  return el;
}

async function load(lib) {
  if (!LIBRARIES.includes(lib)) throw new Error('Unknown library ' + lib);
  const start = now();
  const adapter = await import(`../adapters/${lib}.js`);
  return {adapter, loadMs: now() - start};
}

/** Make the data, hand it to the library and wait for the first picture. */
async function open(config, {follow = false, view = 'recent'} = {}) {
  const {adapter, loadMs} = await load(config.lib);
  const data = candles(config.size, config.seed);
  let start = now();
  const native = adapter.prepare(data, config.format);
  const prepareMs = now() - start;
  start = now();
  const chart = await adapter.create(host(), {follow, webgl: !!config.webgl, decimals: config.decimals, variant: config.variant});
  const createMs = now() - start;
  await frames(3);
  const n = config.size;
  const range = view === 'all' ? {from: 0, to: n} : {from: Math.max(0, n - RECENT), to: n};
  start = now();
  chart.setData(native, range);
  const submitMs = now() - start;
  const {work, shown, frameMs} = await painted(chart);
  return {adapter, chart, data, start, range,
    timing: {loadMs, prepareMs, createMs, submitMs, frameMs, workMs: work - start, paintMs: shown - start},
    base: {library: adapter.info, backend: chart.backend, size: n, seed: config.seed, dataChecksum: checksum(data),
      devicePixelRatio}};
}

/** What the library holds after the job, next to what it should hold. */
function check(chart, expected, count) {
  const last = chart.last();
  return {
    count: chart.count(), expectedCount: count,
    last, expectedLast: {time: expected.time, close: expected.close},
    ok: chart.count() === count && !!last && last.time === expected.time &&
      Math.abs(last.close - expected.close) <= Math.abs(expected.close) * 1e-9
  };
}

/** True when the library shows the bars it was asked to show, give or take 2%. */
function reached(window, asked) {
  if (!window) return false;
  const slack = Math.max(2, (asked.to - asked.from) * 0.02);
  return Math.abs(window.from - asked.from) <= slack && Math.abs(window.to - asked.to) <= slack;
}

// ---- 1. First picture ----

async function initial(config) {
  const {chart, data, range, timing, base} = await open(config, {view: config.view});
  const window = chart.window();
  const result = {...base, view: config.view, format: config.format ?? 'default', asked: range, window,
    viewReached: reached(window, range), ...timing};
  if (!result.viewReached) result.note = `Asked for ${Math.round(range.to - range.from).toLocaleString('en')} bars on screen. `
    + `The library showed ${Math.round(window.to - window.from).toLocaleString('en')} bars.`;
  result.check = check(chart, candleAt(data, config.size - 1), config.size);
  globalThis.__chart = chart;
  return result;
}

// ---- 2. Pan and zoom ----

/** Measure how long one frame takes on this screen when nothing happens. */
async function refreshInterval() {
  const stamps = [];
  for (let i = 0; i < 40; i++) stamps.push(await nextFrame());
  const gaps = stamps.slice(1).map((t, i) => t - stamps[i]).sort((a, b) => a - b);
  return gaps[Math.floor(gaps.length / 2)];
}

/**
 * Drive the chart along a path of windows for `durationMs`. `windowFor`
 * gives the window for a progress from 0 to 1. Returns frame gaps, the time
 * each window call took, and the time from each call to the end of the
 * frame that drew it.
 */
function drive(chart, durationMs, windowFor) {
  const gaps = [], calls = [], latency = [], parts = [], busy = [];
  let unfinished = 0;
  return new Promise(resolve => {
    const channel = new MessageChannel();
    let start, last = null, pending = null, frameStart = 0;
    channel.port1.onmessage = () => {
      const t = now();
      if (pending != null) {
        latency.push(t - pending);
        // Main-thread time for this step: the window call plus the work in the frame that drew it.
        busy.push(calls[calls.length - 1] + Math.max(0, t - frameStart));
        // A library that draws in pieces may show this frame before all pieces are drawn.
        if (chart.pending?.()) unfinished++;
      }
      pending = null;
      const progress = (t - start) / durationMs;
      if (progress >= 1) return resolve({gaps, calls, latency, parts, busy, unfinished});
      const w = windowFor(progress);
      const before = now();
      chart.setWindow(w.from, w.to);
      calls.push(now() - before);
      parts.push(w.part ?? 0);
      pending = before;
      requestAnimationFrame(tick);
    };
    function tick(stamp) {
      if (last != null) gaps.push(stamp - last);
      last = stamp;
      frameStart = stamp;
      channel.port2.postMessage(0);
    }
    start = now();
    requestAnimationFrame(tick);
  });
}

/** Turn frame gaps into the numbers people ask for. */
function frameReport(gaps, refresh) {
  const total = gaps.reduce((a, b) => a + b, 0);
  let dropped = 0;
  for (const gap of gaps) dropped += Math.max(0, Math.round(gap / refresh) - 1);
  return {frames: gaps.length, fps: total ? Math.round(gaps.length / total * 1e5) / 100 : null,
    dropped, frameMs: summary(gaps)};
}

async function panzoom(config) {
  const n = config.size;
  const {chart, data, timing, base} = await open(config);
  const refresh = await refreshInterval();
  // Warm up: half a second of the same kind of work, not measured.
  await drive(chart, 500, p => windowAt(p * 0.05, n));
  const run = await drive(chart, config.durationMs, p => windowAt(p, n));
  await painted(chart);
  const NAMES = ['pan near', 'zoom out', 'pan wide', 'zoom in'];
  const byPart = NAMES.map((name, part) => {
    // gaps[i] ends at the frame that drew call i, so they line up with parts[i].
    const mine = run.gaps.filter((_, i) => run.parts[i] === part);
    return {part: name, ...frameReport(mine, refresh),
      busyMs: summary(run.busy.filter((_, i) => run.parts[i] === part)),
      latencyMs: summary(run.latency.filter((_, i) => run.parts[i] === part))};
  });
  const end = chart.window();
  // After the timed part: ask for all bars once and see what the library shows.
  chart.setWindow(0, n);
  await painted(chart);
  const widest = chart.window();
  const allReached = reached(widest, {from: 0, to: n});
  chart.setWindow(n - NEAR, n);
  await painted(chart);
  const result = {...base, durationMs: config.durationMs, refreshMs: Math.round(refresh * 100) / 100,
    loadPaintMs: timing.paintMs, ...frameReport(run.gaps, refresh),
    callMs: summary(run.calls), busyMs: summary(run.busy), latencyMs: summary(run.latency),
    unfinishedFrames: run.unfinished, parts: byPart,
    endWindow: end, expectedEndWindow: {from: n - NEAR, to: n}, widestWindow: widest, viewReached: allReached};
  if (!allReached) result.note = `The path asks for all ${n.toLocaleString('en')} bars on screen at its widest. `
    + `The library showed ${Math.round(widest.to - widest.from).toLocaleString('en')} bars.`;
  result.check = check(chart, candleAt(data, n - 1), n);
  result.check.windowOk = !!end && Math.abs(end.to - n) < 2 && Math.abs((end.to - end.from) - NEAR) < NEAR * 0.05;
  globalThis.__chart = chart;
  return result;
}

// ---- 3. Live updates ----

async function stream(config) {
  const n = config.size, rate = config.rate, durationMs = config.durationMs;
  const {adapter, chart, data, base} = await open(config, {follow: true});
  const total = Math.round(rate * durationMs / 1000);
  // One new one-minute candle starts for each second of the test.
  const lastCandle = candleAt(data, n - 1);
  const feed = ticks(total, lastCandle.time, lastCandle.close, STEP_MS / rate, config.seed + 1);
  // A library that only takes whole candles gets them from this host code.
  const hostBars = tickBars();
  const apply = chart.tick
    ? i => chart.tick(feed[i * 3], feed[i * 3 + 1], feed[i * 3 + 2])
    : i => chart.update(hostBars.add(feed[i * 3], feed[i * 3 + 1], feed[i * 3 + 2]));
  const refresh = await refreshInterval();
  const calls = new Float64Array(total), late = new Float64Array(total);
  const gaps = [], age = [];
  let applied = 0, running = true, lastStamp = null, longTasks = 0, longTaskMs = 0;
  const watcher = new PerformanceObserver(list => {
    for (const entry of list.getEntries()) { longTasks++; longTaskMs += entry.duration; }
  });
  try { watcher.observe({type: 'longtask'}); } catch { /* not in every browser */ }
  const start = now();
  const due = i => start + i * 1000 / rate;
  const channel = new MessageChannel();
  // After each frame: how old is the newest price that the frame could show?
  channel.port1.onmessage = () => { if (applied) age.push(now() - due(applied - 1)); };
  function tick(stamp) {
    if (!running) return;
    chart.flush?.();
    if (lastStamp != null) gaps.push(stamp - lastStamp);
    lastStamp = stamp;
    channel.port2.postMessage(0);
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
  await new Promise(resolve => {
    const again = new MessageChannel();
    again.port1.onmessage = pump;
    function pump() {
      const sliceEnd = now() + 8;
      // Apply every update that is due. Stop after 8 ms so frames can be drawn.
      while (applied < total && due(applied) <= now() && now() < sliceEnd && now() - start < durationMs) {
        const before = now();
        apply(applied);
        const after = now();
        calls[applied] = after - before;
        late[applied] = after - due(applied);
        applied++;
      }
      if (now() - start >= durationMs || applied >= total) return resolve();
      // Behind: go on at once, but as a new task, like the next message
      // from a socket. On time: sleep until the next update is due.
      if (due(applied) <= now()) again.port2.postMessage(0);
      else setTimeout(pump, due(applied) - now());
    }
    pump();
  });
  const elapsed = now() - start;
  chart.flush?.();
  await painted(chart);
  running = false;
  watcher.disconnect();
  // Work out what the chart must hold now from the updates that went in.
  const reference = tickBars();
  let newBars = 0, lastBar = null;
  for (let i = 0; i < applied; i++) {
    const bar = reference.add(feed[i * 3], feed[i * 3 + 1], feed[i * 3 + 2]);
    if (!lastBar || bar.time !== lastBar) newBars++;
    lastBar = bar.time;
  }
  const result = {...base, rate, durationMs, refreshMs: Math.round(refresh * 100) / 100,
    nativeTicks: !!adapter.info.nativeTicks, scheduled: total, applied, missed: total - applied,
    achievedPerSecond: Math.round(applied / elapsed * 1e5) / 100,
    lateOver50ms: Array.from(late.subarray(0, applied)).filter(ms => ms > 50).length,
    callMs: summary(calls.subarray(0, applied)), lateMs: summary(late.subarray(0, applied)),
    newestPriceAgeAtFrameMs: summary(age), ...frameReport(gaps, refresh), longTasks,
    longTaskMs: Math.round(longTaskMs)};
  result.check = applied ? check(chart, reference.last(), n + newBars) : {ok: false};
  globalThis.__chart = chart;
  return result;
}

// ---- 4. Indicators ----

async function indicators(config) {
  const n = config.size, kind = config.kind;
  const {adapter, chart, data, base} = await open(config, {follow: true});
  const closes = new Float64Array(n), times = new Float64Array(n);
  for (let i = 0; i < n; i++) { times[i] = data[i * 6]; closes[i] = data[i * 6 + 4]; }
  const reference = makers[kind](closes, LENGTHS[kind]);
  let expected = reference.values[n - 1];
  // First time: ask for the indicator and wait for the frame that shows it.
  let start = now();
  chart.indicator.add(kind, closes, times);
  const addCallMs = now() - start;
  let done = await painted(chart);
  const addMs = done.shown - start;
  // The call itself plus the work in the frame that drew the line.
  const addBusyMs = addCallMs + done.frameMs;
  const firstValue = chart.indicator.value(kind);
  const firstOk = close(firstValue, expected, kind);
  // Then: one new candle at a time.
  const steps = config.updates ?? 30;
  const more = ticks(steps, times[n - 1], closes[n - 1], STEP_MS, config.seed + 1);
  const callMs = [], busyMs = [];
  let lastBar = null;
  for (let i = 0; i < steps; i++) {
    const price = more[i * 3 + 1], open = lastBar ? lastBar.close : closes[n - 1];
    lastBar = {time: more[i * 3], open, high: Math.max(open, price), low: Math.min(open, price), close: price, volume: 1};
    expected = reference.push(price);
    start = now();
    chart.indicator.update(lastBar);
    const call = now() - start;
    callMs.push(call);
    done = await painted(chart);
    busyMs.push(call + done.frameMs);
  }
  const value = chart.indicator.value(kind);
  const result = {...base, kind, length: LENGTHS[kind], builtIn: !!adapter.info.nativeIndicators,
    addCallMs, addBusyMs, addMs, updates: steps, updateCallMs: summary(callMs), updateBusyMs: summary(busyMs),
    firstValue, value, expectedValue: expected};
  result.check = {...check(chart, lastBar, n + steps), valueOk: firstOk && close(value, expected, kind)};
  result.check.ok &&= result.check.valueOk;
  globalThis.__chart = chart;
  return result;
}

/** The chart shows RSI with two digits and prices with six, so compare loosely. */
function close(value, expected, kind) {
  return Number.isFinite(value) && Math.abs(value - expected) <= (kind === 'rsi' ? 0.006 : 1e-5);
}

// ---- 5. Drawings ----

/** `count` trend lines over the bars from `from` to `to`, always the same ones. */
export function trendLines(data, count, from, to) {
  const lines = [];
  const span = to - from;
  for (let i = 0; i < count; i++) {
    const a = from + Math.floor((i * 7919) % (span - 60));
    const b = a + 20 + (i * 31) % 40;
    lines.push([data[a * 6], data[a * 6 + 4], data[b * 6], data[b * 6 + 2]]);
  }
  return lines;
}

async function drawings(config) {
  const n = config.size, count = config.objects;
  const {adapter, chart, data, base} = await open(config);
  const view = {from: n - 2000, to: n};
  chart.setWindow(view.from, view.to);
  await painted(chart);
  if (!chart.drawings) {
    globalThis.__chart = chart;
    return {...base, objects: count, supported: false,
      note: 'No built-in drawing objects. A host must write its own with the plugin API.'};
  }
  const refresh = await refreshInterval();
  const lines = trendLines(data, count, view.from + 100, view.to);
  let start = now();
  chart.drawings.add(lines);
  const createCallMs = now() - start;
  let done = await painted(chart);
  const createMs = done.shown - start;
  const createBusyMs = createCallMs + done.frameMs;
  // Draw again without a change of data: move the view by one bar and back.
  const redraw = [];
  for (let i = 0; i < 30; i++) {
    start = now();
    chart.setWindow(view.from - (i % 2), view.to - (i % 2));
    const call = now() - start;
    done = await painted(chart);
    redraw.push(call + done.frameMs);
  }
  // Pan: slide the view by 60 bars and back, for two seconds. All lines stay on screen.
  const run = await drive(chart, 2000, p => {
    const shift = 60 * (1 - Math.abs(1 - 2 * p));
    return {from: view.from - shift, to: view.to - shift};
  });
  chart.setWindow(view.from, view.to);
  await painted(chart);
  const result = {...base, objects: count, supported: true, builtIn: !!adapter.info.nativeDrawings,
    canSelect: !!chart.drawings.canSelect, held: chart.drawings.count(), createCallMs, createBusyMs, createMs,
    redrawBusyMs: summary(redraw), pan: {...frameReport(run.gaps, refresh), busyMs: summary(run.busy), latencyMs: summary(run.latency)},
    refreshMs: Math.round(refresh * 100) / 100};
  result.check = {...check(chart, candleAt(data, n - 1), n), drawingsOk: result.held === count};
  result.check.ok &&= result.check.drawingsOk;
  globalThis.__chart = chart;
  globalThis.__lines = lines;
  return result;
}

/**
 * Selection needs a real click, so the runner does it. This gives the place
 * to click for line `index` and starts a timer. The timer adds up the time
 * the chart spends in its press and release handlers and the work in the
 * frame after the click.
 */
function armSelection(index) {
  const chart = globalThis.__chart;
  const point = chart.drawings.point(globalThis.__lines[index]);
  const box = chart.element.getBoundingClientRect();
  globalThis.__selection = new Promise(resolve => {
    let handlers = 0, began = 0, pressed = 0;
    // The first listener runs before the chart sees the event, the second after.
    for (const name of ['pointerdown', 'pointerup']) {
      addEventListener(name, event => {
        began = now();
        if (name === 'pointerdown') pressed = began;
      }, {once: true, capture: true});
      addEventListener(name, async () => {
        handlers += now() - began;
        if (name !== 'pointerup') return;
        const frame = await afterFrame();
        resolve({busyMs: handlers + Math.max(0, frame.end - frame.start), totalMs: frame.end - pressed,
          selected: chart.drawings.hasSelection()});
      }, {once: true});
    }
  });
  return {x: box.left + point.x, y: box.top + point.y};
}

// ---- 6. Memory (the runner calls these one by one and measures between them) ----

const memory = {
  async load(lib) {
    globalThis.__adapter = (await load(lib)).adapter;
    return globalThis.__adapter.info;
  },
  async fill(config) {
    const adapter = globalThis.__adapter;
    let data = candles(config.size, config.seed);
    let native = adapter.prepare(data, config.format);
    const chart = await adapter.create(host(), {webgl: !!config.webgl, variant: config.variant});
    await frames(3);
    chart.setData(native, {from: config.size - RECENT, to: config.size});
    await painted(chart);
    const count = chart.count();
    // The host lets go of its own copies, as an app does after loading.
    data = native = null;
    globalThis.__chart = chart;
    return {count, backend: chart.backend, wasmBytes: await chart.wasmBytes?.() ?? null};
  },
  async wasmBytes() {
    return await globalThis.__chart?.wasmBytes?.() ?? null;
  },
  async destroy() {
    const chart = globalThis.__chart;
    const wasm = chart.wasmBytes ? chart.wasmBytes : null;
    chart.destroy();
    globalThis.__chart = null;
    host();
    await frames(3);
    return {wasmBytes: wasm ? await wasm() : null};
  }
};

// ---- Facts about this browser and screen ----

export async function environment() {
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2');
  const ext = gl?.getExtension('WEBGL_debug_renderer_info');
  let webgpu = null;
  try {
    const adapter = await navigator.gpu?.requestAdapter();
    if (adapter) webgpu = {vendor: adapter.info?.vendor, architecture: adapter.info?.architecture,
      description: adapter.info?.description, softwareFallback: !!adapter.info?.isFallbackAdapter};
  } catch { /* stays null */ }
  const renderer = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : null;
  return {
    userAgent: navigator.userAgent,
    webglRenderer: renderer,
    softwareRendering: /swiftshader|llvmpipe|software/i.test(renderer ?? ''),
    webgpu,
    devicePixelRatio,
    viewport: {width: innerWidth, height: innerHeight},
    chartSize: {width: host().clientWidth, height: host().clientHeight},
    refreshMs: Math.round(await refreshInterval() * 100) / 100,
    cores: navigator.hardwareConcurrency
  };
}

const JOBS = {initial, panzoom, stream, indicators, drawings};

export async function run(config) {
  const job = JOBS[config.workload];
  if (!job) throw new Error('Unknown workload ' + config.workload);
  return {workload: config.workload, ...await job({seed: 1, ...config})};
}

/** Remove the chart that the last job left on the page. */
export function clear() {
  globalThis.__chart?.destroy();
  globalThis.__chart = null;
}

globalThis.bench = {run, clear, environment, memory, armSelection, LIBRARIES};
