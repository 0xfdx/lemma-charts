#!/usr/bin/env node
// Turn a saved run into the tables on docs/benchmarks/README.md and into
// docs/benchmarks/latest.json, the file the website draws its charts from.
//
//   node benchmarks/report.mjs docs/benchmarks/results/<folder>
//
// The tables are made from summary.json only. No number is typed by hand.
import {readFile, writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {basename, join, resolve} from 'node:path';

const root = fileURLToPath(new URL('..', import.meta.url));
const folder = resolve(process.argv[2] ?? '');
if (!process.argv[2]) throw new Error('Give the folder of a saved run: node benchmarks/report.mjs docs/benchmarks/results/<folder>');
const {env, rows} = JSON.parse(await readFile(join(folder, 'summary.json'), 'utf8'));
const name = basename(folder);

// ---- Names and number formats ----

const NAMES = {lemma: 'Lemma Charts', lightweight: 'Lightweight Charts', echarts: 'Apache ECharts'};
/** A row's library with its setup, like "Lightweight Charts (dense)". */
export function label(row) {
  const extra = [];
  if (row.params.format === 'packed') extra.push('packed input');
  if (row.params.variant === 'webgl2') extra.push('WebGL2');
  if (row.params.variant === 'dense') extra.push('dense');
  if (row.params.variant === 'dense-precomputed') extra.push('dense, precomputed');
  return NAMES[row.lib] + (extra.length ? ` (${extra.join(', ')})` : '');
}
const ORDER = ['lemma', 'lightweight', 'echarts'];
const sorted = list => [...list].sort((a, b) => ORDER.indexOf(a.lib) - ORDER.indexOf(b.lib) || label(a).length - label(b).length);
const find = (workload, test = () => true) => sorted(rows.filter(row => row.workload === workload && test(row)));
const value = (row, metric) => row?.metrics?.[metric]?.median;
/** A number for a table. A missing number is a dash, never a zero. */
function num(number, digits = 0) {
  if (number == null || !Number.isFinite(number)) return '–';
  return number.toLocaleString('en', {minimumFractionDigits: digits, maximumFractionDigits: digits});
}
const ms = number => number == null ? '–' : number < 10 ? num(number, 1) : num(number);
const kb = bytes => bytes == null ? '–' : num(bytes / 1024) + ' kB';
const count = number => number.toLocaleString('en');
const state = row => row.status === 'unsupported' ? 'not supported' : row.status === 'ok' ? null : row.status;
const table = (head, lines) => [`| ${head.join(' | ')} |`, `| ${head.map((cell, i) => i ? '---:' : '---').join(' | ')} |`,
  ...lines.map(line => `| ${line.join(' | ')} |`)].join('\n');

// ---- The tables ----

const notes = [];
const mark = text => { if (!notes.includes(text)) notes.push(text); return `[^${notes.indexOf(text) + 1}]`; };
const out = [];

out.push(`## Results of the newest saved run

**Run:** [\`${name}\`](results/${name}/) · ${env.date.slice(0, 10)} · commit \`${env.commit.slice(0, 12)}\`${env.uncommittedChanges ? ' with uncommitted changes' : ''}

| | |
| --- | --- |
| Computer | ${env.computer.cpu}, ${env.computer.cores} cores, ${env.computer.memoryGb} GB, ${env.computer.os}, on ${env.computer.power.source ?? 'unknown power'}${env.computer.power.lowPowerMode ? ', low power mode on' : ''} |
| Browser | ${env.browser.name}${env.browser.headless ? ', headless' : ''} |
| Graphics | ${env.browser.gpu}${env.browser.softwareRendering ? ' (**software rendering**)' : ''}${env.browser.webgpu ? ', WebGPU available' : ', no WebGPU'} |
| Screen | ${env.browser.chartSize.width} by ${env.browser.chartSize.height} CSS pixels, ${env.browser.devicePixelRatio} real pixel for each CSS pixel, a frame every ${env.browser.refreshMs} ms |
| Versions | lightweight-charts ${env.versions['lightweight-charts']}, echarts ${env.versions.echarts}, Node ${env.versions.node}${env.versions.rustc ? ', ' + env.versions.rustc.replace(/ \(.*/, '') : ''} |
| Lemma Charts build | \`${env.lemmaBuild.cargoProfile}\`, WebAssembly file ${count(env.lemmaBuild.wasmBytes)} bytes |
| Trials | ${env.trials} for each setup, seed ${env.seed}, a new browser for every trial, ${env.wallClockMinutes} minutes in all |

Each cell is the middle value of the trials. Lower is better unless the column says otherwise. "–" means there is no number. All raw numbers are in [\`raw.json\`](results/${name}/raw.json) and [\`summary.csv\`](results/${name}/summary.csv).`);

// First picture.
{
  const all = find('initial', row => !row.params.dpr);
  const sizes = [...new Set(all.map(row => row.params.size))].sort((a, b) => a - b);
  const setups = [...new Map(all.map(row => [label(row), row])).keys()];
  const lines = setups.map(setup => [setup, ...sizes.flatMap(size => ['recent', 'all'].map(view => {
    const row = all.find(item => label(item) === setup && item.params.size === size && item.params.view === view);
    if (!row) return '–';
    if (state(row)) return state(row);
    if (!row.viewReached) return ms(value(row, 'paintMs')) + mark(row.note.replace(/^Asked for [\d,]+ bars on screen\. /, 'Asked to show all bars. ') + ' The time is for that smaller picture.');
    return ms(value(row, 'paintMs'));
  }))]);
  out.push(`### First picture

Milliseconds from handing over the data to the picture on screen.

${table(['Setup', ...sizes.flatMap(size => [`${count(size)} candles, newest 200`, `${count(size)}, all bars`])], lines)}`);
}

// Pan and zoom.
{
  const line = row => [label(row), state(row) ?? num(value(row, 'fps'), 1), num(value(row, 'dropped')),
    ms(value(row, 'busyMs.median')), ms(value(row, 'busyMs.p95')), ms(value(row, 'busyMs.p99')), ms(value(row, 'busyMs.max')),
    num(value(row, 'unfinishedFrames')), row.viewReached ? 'yes' : 'no' + mark(row.note)];
  const head = ['Setup', 'Frames a second (higher is better)', 'Dropped frames', 'Main-thread ms for a step, middle', '95 of 100 under', '99 of 100 under', 'Slowest', 'Unfinished frames', 'Showed all bars'];
  const normal = find('panzoom', row => !row.params.dpr), sharp = find('panzoom', row => row.params.dpr === 2);
  out.push(`### Pan and zoom

${count(normal[0]?.params.size ?? 0)} candles, a fixed path of ${(normal[0]?.params.durationMs ?? 0) / 1000} seconds. A frame has ${env.browser.refreshMs} ms.

${table(head, normal.map(line))}`);
  if (sharp.length) out.push(`The same path with two real pixels for each CSS pixel, as on most laptops and phones:

${table(head, sharp.map(line))}`);
}

// Live updates.
{
  const list = find('stream').sort((a, b) => a.params.rate - b.params.rate);
  out.push(`### Live updates

${count(list[0]?.params.size ?? 0)} candles loaded, then single prices for ${(list[0]?.params.durationMs ?? 0) / 1000} seconds.

${table(['Setup', 'Prices a second sent', 'Prices a second that went in (higher is better)', 'Missed', 'Age of the newest price when a frame is shown, ms', '95 of 100 under', 'Frames a second (higher is better)', 'Long tasks (over 50 ms)'],
    list.map(row => [label(row), num(row.params.rate), state(row) ?? num(value(row, 'achievedPerSecond'), 1), num(value(row, 'missed')),
      ms(value(row, 'newestPriceAgeAtFrameMs.median')), ms(value(row, 'newestPriceAgeAtFrameMs.p95')),
      num(value(row, 'fps'), 1), num(value(row, 'longTasks'))]))}

Lemma Charts builds candles from single prices itself. For the other two, host code written for this benchmark builds the candle.`);
}

// Indicators.
{
  const list = find('indicators').sort((a, b) => a.params.kind.localeCompare(b.params.kind));
  out.push(`### Indicators

${count(list[0]?.params.size ?? 0)} candles. Main-thread milliseconds: the call plus the work in the frame that draws the result.

${table(['Setup', 'Indicator', 'Who does the math', 'Add it', 'One new candle, middle', 'One new candle, 95 of 100 under'],
    list.map(row => [label(row), row.params.kind.toUpperCase(), row.lib === 'lemma' ? 'the library' : 'host code of this benchmark',
      state(row) ?? ms(value(row, 'addBusyMs')), ms(value(row, 'updateBusyMs.median')), ms(value(row, 'updateBusyMs.p95'))]))}`);
}

// Drawings.
{
  const list = find('drawings');
  out.push(`### Drawings

${count(list[0]?.params.objects ?? 0)} trend lines on screen. Main-thread milliseconds.

${table(['Setup', 'What is drawn', 'Add all', 'Draw again', 'Pan: frames a second (higher is better)', 'Pan: ms for a step', 'Select one with a click'],
    list.map(row => state(row)
      ? [label(row), 'no built-in drawing objects', state(row), '–', '–', '–', '–']
      : [label(row), row.lib === 'lemma' ? 'drawings the user can select and move' : 'fixed mark lines',
        ms(value(row, 'createBusyMs')), ms(value(row, 'redrawBusyMs.median')), num(value(row, 'pan.fps'), 1), ms(value(row, 'pan.busyMs.median')),
        value(row, 'selectBusyMs.median') == null ? 'not supported' : ms(value(row, 'selectBusyMs.median'))]))}`);
}

// Memory.
{
  const list = find('memory').sort((a, b) => a.params.size - b.params.size);
  out.push(`### Memory

Megabytes. "Growth" is the size with the chart filled minus the size before. The columns overlap, so do not add them up.

${table(['Setup', 'Candles', 'JavaScript heap growth', 'WebAssembly memory', 'Page processes growth', 'Highest page processes growth while loading', 'Graphics process growth', 'JavaScript heap after destroy, growth', 'Page processes after destroy, growth'],
    list.map(row => [label(row), count(row.params.size), state(row) ?? num(value(row, 'growth.heapUsedMb'), 1), num(value(row, 'steady.wasmMb'), 1),
      num(value(row, 'growth.rendererRssMb'), 1), num(value(row, 'growth.peakRendererRssMb'), 1), num(value(row, 'growth.gpuRssMb'), 1),
      num(value(row, 'left.heapUsedMb'), 1), num(value(row, 'left.rendererRssMb'), 1)]))}

A small minus number is noise: the browser gave some memory back while the test ran.`);
}

// Start-up.
{
  const list = find('startup').sort((a, b) => (a.params.cache === 'cold' ? 0 : 1) - (b.params.cache === 'cold' ? 0 : 1));
  out.push(`### Start-up

One page that loads the library and draws 1,000 candles. The server is on the same machine, so the times hold no real network.

${table(['Setup', 'Cache', 'Bytes over the network (gzip)', 'Size unpacked', 'Files', 'Library loaded, ms', 'Chart made, ms', 'First picture, ms', 'Compile the WebAssembly file, ms'],
    list.map(row => [label(row), row.params.cache === 'cold' ? 'empty' : 'filled', state(row) ?? kb(value(row, 'libraryTransferredBytes')),
      kb(value(row, 'libraryRawBytes')), num(value(row, 'libraryRequests')), ms(value(row, 'libraryLoadedMs')), ms(value(row, 'chartCreatedMs')),
      ms(value(row, 'firstPictureMs')), value(row, 'wasmCompileMs') == null ? '–' : ms(value(row, 'wasmCompileMs'))]))}

The times count from the start of the page load.`);
}

// Checks.
{
  const bad = rows.filter(row => !['ok', 'unsupported'].includes(row.status));
  const wrong = rows.filter(row => !row.checksOk || !row.picturesOk);
  out.push(`### Checks of this run

- ${rows.length} setups, ${rows.reduce((sum, row) => sum + row.trials, 0)} trials.
- ${bad.length ? bad.length + ' setups failed or ran out of time: ' + bad.map(row => `${row.workload} ${label(row)} (${row.status})`).join(', ') + '.' : 'No setup failed or ran out of time.'}
- ${wrong.length ? wrong.length + ' setups had a failed data or picture check: ' + wrong.map(row => `${row.workload} ${label(row)}`).join(', ') + '.' : 'Every chart held the data it was sent and drew candles in both colors.'}
- ${rows.filter(row => row.status === 'unsupported').map(row => `${label(row)} has no feature for the ${row.workload} job.`).join(' ') || 'No job was unsupported.'}`);
}

if (notes.length) out.push(notes.map((note, i) => `[^${i + 1}]: ${note}`).join('\n'));

// ---- Write the page and the file for the website ----

const page = join(root, 'docs', 'benchmarks', 'README.md');
const text = await readFile(page, 'utf8');
const start = '<!-- results:start -->', end = '<!-- results:end -->';
if (!text.includes(start) || !text.includes(end)) throw new Error('docs/benchmarks/README.md has lost its result marks');
await writeFile(page, text.slice(0, text.indexOf(start) + start.length) + '\n' + out.join('\n\n') + '\n' + text.slice(text.indexOf(end)));

const site = {run: name, env, rows: rows.map(row => ({...row, label: label(row),
  metrics: Object.fromEntries(Object.entries(row.metrics).map(([key, item]) => [key, [item.median, item.min, item.max]]))}))};
await writeFile(join(root, 'docs', 'benchmarks', 'latest.json'), JSON.stringify(site) + '\n');
console.log(`Wrote the tables to docs/benchmarks/README.md and ${site.rows.length} rows to docs/benchmarks/latest.json`);
