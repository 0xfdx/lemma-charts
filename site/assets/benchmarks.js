// The charts and the table on the benchmark page. Everything is drawn from
// results.json, the summary of the newest saved run. No number is typed
// into this file.
const holder = document.getElementById('bench-charts');
const tip = document.getElementById('bench-tip');
const el = (tag, props = {}, ...children) => {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
};
const number = (value, digits = 0) => value.toLocaleString('en', {minimumFractionDigits: digits, maximumFractionDigits: digits});
const UNITS = {
  ms: value => (value < 10 ? number(value, 1) : number(value)) + ' ms',
  mb: value => number(value, 1) + ' MB',
  kb: value => number(value / 1024) + ' kB',
  count: value => number(value)
};

/**
 * The charts. Each one compares one number across the setups of one job.
 * `pick` chooses the rows, `metric` the number, `unit` how to write it.
 */
const CHARTS = [
  {title: 'First picture: 1,000,000 candles, newest 200 on screen', sub: 'Time from handing over the data to the picture.',
    pick: row => row.workload === 'initial' && row.params.size === 1e6 && row.params.view === 'recent', metric: 'paintMs', unit: 'ms'},
  {title: 'First picture: 1,000,000 candles, all on screen', sub: 'The same, zoomed out until every candle is in view.',
    pick: row => row.workload === 'initial' && row.params.size === 1e6 && row.params.view === 'all', metric: 'paintMs', unit: 'ms'},
  {title: 'First picture: 100,000 candles, newest 200 on screen', sub: 'A more common amount of data.',
    pick: row => row.workload === 'initial' && row.params.size === 1e5 && row.params.view === 'recent', metric: 'paintMs', unit: 'ms'},
  {title: 'Pan and zoom: main-thread time for one step', sub: '1,000,000 candles. The slowest 1 in 100 steps. A frame has 16.7 ms.',
    pick: row => row.workload === 'panzoom' && !row.params.dpr, metric: 'busyMs.p99', unit: 'ms'},
  {title: 'Pan and zoom: dropped frames', sub: '1,000,000 candles, a path of 12 seconds (720 frames).',
    pick: row => row.workload === 'panzoom' && !row.params.dpr, metric: 'dropped', unit: 'count', zeroIsValue: true},
  {title: 'Live updates: age of the newest price in a frame', sub: '1,000 prices a second into 100,000 candles.',
    pick: row => row.workload === 'stream' && row.params.rate === 1000, metric: 'newestPriceAgeAtFrameMs.median', unit: 'ms'},
  {title: 'Indicator: one new candle with an EMA 20 on the chart', sub: '100,000 candles. Main-thread time. Only Lemma Charts has the indicator built in.',
    pick: row => row.workload === 'indicators' && row.params.kind === 'ema', metric: 'updateBusyMs.median', unit: 'ms'},
  {title: 'Drawings: add 1,000 trend lines', sub: 'Main-thread time. ECharts draws fixed mark lines that can not be selected.',
    pick: row => row.workload === 'drawings', metric: 'createBusyMs', unit: 'ms'},
  {title: 'Memory: 1,000,000 candles', sub: 'Growth of the page processes after the chart is filled.',
    pick: row => row.workload === 'memory' && row.params.size === 1e6, metric: 'growth.rendererRssMb', unit: 'mb'},
  {title: 'Download on a first visit', sub: 'Bytes of the library over the network, with gzip.',
    pick: row => row.workload === 'startup' && row.params.cache === 'cold', metric: 'libraryTransferredBytes', unit: 'kb'}
];

const ORDER = ['lemma', 'lightweight', 'echarts'];
const NAMES = {initial: 'First picture', panzoom: 'Pan and zoom', stream: 'Live updates', indicators: 'Indicators',
  drawings: 'Drawings', memory: 'Memory', startup: 'Start-up'};

function showTip(event, lines) {
  tip.replaceChildren(el('b', {textContent: lines[0]}), ...lines.slice(1).filter(Boolean).map(text => el('span', {textContent: text})));
  tip.hidden = false;
  const box = event.currentTarget.getBoundingClientRect();
  const x = event.clientX ?? box.left + 40, y = event.clientY ?? box.bottom;
  tip.style.left = Math.max(8, Math.min(x + 14, innerWidth - tip.offsetWidth - 8)) + 'px';
  tip.style.top = Math.max(8, Math.min(y + 16, innerHeight - tip.offsetHeight - 8)) + 'px';
}

function chart(spec, rows) {
  const list = rows.filter(spec.pick).sort((a, b) => ORDER.indexOf(a.lib) - ORDER.indexOf(b.lib) || a.label.length - b.label.length);
  if (!list.length) return null;
  const write = UNITS[spec.unit];
  const shown = list.map(row => ({row, numbers: row.metrics[spec.metric]}));
  const most = Math.max(...shown.map(item => item.numbers?.[0] ?? 0), 1e-9);
  const bars = el('dl', {className: 'bars'});
  for (const {row, numbers} of shown) {
    const line = el('dd', {tabIndex: 0});
    let lines;
    if (row.status === 'unsupported') {
      line.append(el('span', {className: 'none', textContent: 'not supported'}));
      lines = ['Not supported', row.note];
    } else if (!numbers) {
      line.append(el('span', {className: 'none', textContent: row.status === 'ok' ? 'no number' : row.status}));
      lines = ['No number', row.note];
    } else {
      const [middle, low, high] = numbers;
      const bar = el('span', {className: 'bar'});
      // Leave room at the end of the row for the number.
      bar.style.flex = `0 0 calc((100% - 92px) * ${Math.max(middle / most, 0).toFixed(4)})`;
      bar.style.background = `var(--${row.lib})`;
      const partly = row.viewReached === false;
      line.append(bar, el('span', {className: 'val', textContent: write(middle) + (partly ? ' *' : '')}));
      lines = [write(middle), row.label, `Lowest ${write(low)} · highest ${write(high)} · ${row.ok} trials`, partly ? row.note : null];
    }
    line.setAttribute('aria-label', `${row.label}: ${lines[0]}. ${lines.slice(2).filter(Boolean).join('. ')}`);
    for (const type of ['pointermove', 'focus']) line.addEventListener(type, event => showTip(event, lines));
    for (const type of ['pointerleave', 'blur']) line.addEventListener(type, () => { tip.hidden = true; });
    bars.append(el('dt', {textContent: row.label}), line);
  }
  const card = el('section', {className: 'chart'}, el('h3', {textContent: spec.title}), el('p', {className: 'sub', textContent: spec.sub}), bars);
  if (shown.some(item => item.row.viewReached === false)) {
    card.append(el('p', {className: 'sub', style: 'margin:10px 0 0', textContent: '* This setup did not show the bars it was asked for, so it did less work. Point at the bar for the details.'}));
  }
  return card;
}

function table(rows) {
  const body = document.querySelector('#bench-table tbody');
  const lines = [];
  for (const row of rows) {
    const settings = Object.entries(row.params).filter(([key]) => !['durationMs', 'variant', 'format'].includes(key))
      .map(([key, value]) => `${key} ${typeof value === 'number' ? number(value) : value}`).join(', ');
    const metrics = Object.entries(row.metrics);
    const state = row.status + (row.viewReached === false ? ', view not reached' : '') + (row.checksOk && row.picturesOk ? '' : ', check failed');
    if (!metrics.length) lines.push([NAMES[row.workload], row.label, settings, '–', '–', '–', '–', state]);
    for (const [key, [middle, low, high]] of metrics) lines.push([NAMES[row.workload], row.label, settings, key, number(middle, 2), number(low, 2), number(high, 2), state]);
  }
  const draw = filter => {
    const words = filter.toLowerCase().split(/\s+/).filter(Boolean);
    body.replaceChildren(...lines.filter(line => words.every(word => line.join(' ').toLowerCase().includes(word))).slice(0, 600).map(line =>
      el('tr', {}, ...line.map((text, i) => el('td', {textContent: text, className: i >= 4 && i <= 6 ? 'num' : ''})))));
  };
  draw('');
  document.getElementById('bench-filter').addEventListener('input', event => draw(event.target.value));
}

try {
  const data = await (await fetch(new URL('results.json', location.href))).json();
  holder.replaceChildren(...CHARTS.map(spec => chart(spec, data.rows)).filter(Boolean));
  table(data.rows);
} catch (error) {
  holder.replaceChildren(el('p', {className: 'muted', textContent: 'The results could not be loaded here. The tables on GitHub have every number.'}));
  console.warn(error);
}
