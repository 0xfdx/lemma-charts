// Build the pages of the website in memory. `tools/site.mjs` writes them
// to `dist/`. `tools/serve.mjs` serves them straight from here, so a
// change to a page shows up on the next reload.
//
// A page is a Markdown or HTML file in `site/pages/`. This file wraps it
// in the shared layout, fills in the lists that come from the engine
// (`site/data/catalog.json`) and makes the search list and the sitemap.
import {readFile} from 'node:fs/promises';
import {marked} from 'marked';

export const ORIGIN = 'https://0xfdx.github.io';
export const BASE = '/lemma-charts/';
export const REPO = 'https://github.com/0xfdx/lemma-charts';
const root = new URL('../', import.meta.url);
const read = path => readFile(new URL(path, root), 'utf8');

/**
 * Every page. `slug` is its folder on the site ('' is the home page).
 * `nav` is its name in the menu. Leave `nav` out to keep it off the menu.
 */
export const PAGES = [
  {slug: '', file: 'site/pages/home.html', nav: 'Home', wide: true,
    title: 'Lemma Charts: JavaScript candlestick chart library built with Rust and WebAssembly',
    description: 'Open-source financial charts for the web. Stream OHLCV candles, draw on the chart and write custom technical indicators. Runs in the browser with WebGPU or WebGL2.'},
  {slug: 'playground', nav: 'Playground', copy: 'examples/index.html',
    title: 'Playground: try the candlestick chart in your browser',
    description: 'Stream made-up prices, switch timeframes, add indicators and draw on a live candlestick chart. No account needed.'},
  {slug: 'docs', file: 'site/pages/docs.md', nav: 'Docs',
    title: 'Documentation: install, load data, update and clean up a chart',
    description: 'How to install Lemma Charts, give it OHLCV candles, stream live updates, switch timeframes, save drawings and destroy the chart.'},
  {slug: 'examples', file: 'site/pages/examples.md', nav: 'Examples',
    title: 'Examples for React, Next.js, Vue, Svelte, Angular, Web Components, TypeScript and Rust',
    description: 'Small projects you can run and copy. Each one mounts a chart, streams made-up candles and cleans up when the view goes away.'},
  {slug: 'indicators', file: 'site/pages/indicators.md', nav: 'Indicators',
    title: 'Technical indicators: SMA, EMA, Bollinger Bands, RSI, MACD, Stochastic, ATR and Volume',
    description: 'The built-in indicators of Lemma Charts with their settings, formulas and warm-up bars, and how to add your own.'},
  {slug: 'drawing-tools', file: 'site/pages/drawing-tools.md', nav: 'Drawing tools',
    title: 'Drawing tools: trend lines, Fibonacci, channels, patterns and notes',
    description: 'Every drawing tool in Lemma Charts by group, with keyboard shortcuts, and how to style, save and load drawings.'},
  {slug: 'rhai', file: 'site/pages/rhai.html', nav: 'Scripts', wide: true,
    title: 'Write a custom indicator in Rhai and see it on a live chart',
    description: 'Edit a moving average, RSI, crossover or breakout script in the browser. Run it on made-up candles, read the signals and copy the code.'},
  {slug: 'benchmarks', file: 'site/pages/benchmarks.html', nav: 'Benchmarks', wide: true,
    title: 'Benchmarks: Lemma Charts next to Lightweight Charts and Apache ECharts',
    description: 'Measured load time, pan and zoom, live updates, memory and download size on the same made-up candles, with raw results and the steps to run it again.'},
  {slug: 'api', file: 'site/pages/api.md', nav: 'API',
    title: 'API reference: options, methods, events and types',
    description: 'Every option of createChart and every method of the chart object, with units, return values and errors.'},
  {slug: 'roadmap', file: 'ROADMAP.md', nav: 'Roadmap',
    title: 'Roadmap: what works today and what comes next',
    description: 'What Lemma Charts can do now, the next planned work and where contributors can help.'}
];

/**
 * Files of the site that live somewhere else in the repository: the place
 * on the site, then the place in the repository. The build copies them and
 * the local server reads them from there.
 */
export const COPIES = {
  'assets/logo-mark.svg': 'docs/brand/logo-mark.svg',
  'assets/favicon.svg': 'docs/brand/logo-mark.svg',
  'assets/favicon-32.png': 'docs/brand/favicon-32.png',
  'assets/apple-touch-icon.png': 'docs/brand/apple-touch-icon.png',
  'assets/social-card.png': 'docs/brand/social-preview.png',
  'assets/home-chart.png': 'docs/playground.png',
  // The old address of the preview picture keeps working.
  'playground.png': 'docs/playground.png',
  'benchmarks/results.json': 'docs/benchmarks/latest.json'
};

const escape = text => String(text).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const slugify = text => text.toLowerCase().replace(/<[^>]+>/g, '').replace(/&[a-z]+;/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const plain = html => html.replace(/<(script|style)[\s\S]*?<\/\1>/g, ' ').replace(/<[^>]+>/g, ' ')
  .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&').replace(/\s+/g, ' ').trim();

/** Path from a page back to the top of the site: '' for home, '../' for the others. */
const up = page => page.slug ? '../' : '';
const urlOf = page => ORIGIN + BASE + (page.slug ? page.slug + '/' : '');

function layout(page, body) {
  const rel = up(page);
  const links = PAGES.filter(item => item.nav && item.slug).map(item =>
    `<li><a href="${rel}${item.slug}/"${item.slug === page.slug ? ' aria-current="page"' : ''}>${item.nav}</a></li>`).join('');
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escape(page.title)}</title>
<meta name="description" content="${escape(page.description)}">
<link rel="canonical" href="${urlOf(page)}">
<meta name="robots" content="index,follow">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Lemma Charts">
<meta property="og:url" content="${urlOf(page)}">
<meta property="og:title" content="${escape(page.title)}">
<meta property="og:description" content="${escape(page.description)}">
<meta property="og:image" content="${ORIGIN + BASE}assets/social-card.png">
<meta property="og:image:width" content="1280">
<meta property="og:image:height" content="640">
<meta property="og:image:alt" content="Lemma Charts logo next to a candlestick chart with a moving average and volume bars">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="${rel}assets/favicon.svg" type="image/svg+xml">
<link rel="icon" href="${rel}assets/favicon-32.png" sizes="32x32" type="image/png">
<link rel="apple-touch-icon" href="${rel}assets/apple-touch-icon.png">
<meta name="theme-color" content="#0b0a14">
<link rel="stylesheet" href="${rel}assets/site.css">
${page.head ?? ''}</head>
<body>
<a class="skip" href="#main">Skip to the content</a>
<header class="top"><div class="top-in">
  <a class="brand" href="${rel || './'}"${page.slug ? '' : ' aria-current="page"'}><img src="${rel}assets/logo-mark.svg" alt="" width="26" height="26">Lemma Charts</a>
  <nav aria-label="Main"><ul class="nav">${links}</ul></nav>
  <div class="search" role="search" hidden><input type="search" placeholder="Search  /" aria-label="Search the documentation" autocomplete="off"></div>
  <a class="btn small" href="${REPO}">GitHub</a>
</div></header>
<main id="main"><div class="prose${page.wide ? ' wide' : ''}">
${body}
</div></main>
<footer class="foot"><div class="foot-in">
  <span>Lemma Charts is open source under the <a href="${REPO}/blob/main/LICENSE">Apache 2.0 license</a>.</span>
  <a href="${REPO}">Source on GitHub</a>
  <a href="${REPO}/issues">Report a problem</a>
  <a href="${REPO}/blob/main/CONTRIBUTING.md">Contribute</a>
  <a href="${REPO}/blob/main/CHANGELOG.md">Changelog</a>
  <span>All data on this site is made up.</span>
</div></footer>
<script type="module" src="${rel}assets/site.js"></script>
</body>
</html>
`;
}

// ---- Lists that come from the engine ----

function indicatorCards(catalog) {
  return catalog.indicators.map(item => {
    const inputs = item.inputs.length
      ? '<div class="table-wrap"><table><thead><tr><th>Setting</th><th class="num">Starts at</th><th class="num">Least</th><th class="num">Most</th></tr></thead><tbody>'
        + item.inputs.map(input => `<tr><td>${escape(input.name)}</td><td class="num">${input.start}</td><td class="num">${input.least}</td><td class="num">${input.most}</td></tr>`).join('')
        + '</tbody></table></div>'
      : '<p class="muted">No settings.</p>';
    const place = item.place === 'price' ? 'Over the candles, on the price scale'
      : item.place === 'pane' ? 'In its own pane under the candles'
      : 'In its own pane, with a scale from ' + item.place.replace('pane ', '');
    const lines = item.profile ? 'A time profile (TPO) for each UTC day' : item.plots.map(plot => (plot.name || item.title) + (plot.kind === 'line' ? '' : ` (${plot.kind})`)).join(', ');
    const signals = item.signals.length ? `<tr><th scope="row">Signal marks</th><td>${item.signals.map(escape).join(', ')}</td></tr>` : '';
    const levels = item.levels.length ? `<tr><th scope="row">Level lines</th><td>${item.levels.join(', ')}</td></tr>` : '';
    return `<section>
<h3 id="${item.name.replace(/_/g, '-')}">${escape(item.title)} <code>${escape(item.name)}</code></h3>
<p>${escape(item.about)}</p>
<div class="table-wrap"><table><tbody>
<tr><th scope="row">Where it is drawn</th><td>${place}</td></tr>
<tr><th scope="row">What it draws</th><td>${escape(lines)}</td></tr>
${signals}${levels}<tr><th scope="row">Warm-up</th><td>${item.warmup} ${item.warmup === 1 ? 'bar' : 'bars'} with the starting settings</td></tr>
</tbody></table></div>
${inputs}
<details><summary>Script (the formula)</summary><pre><code>${escape(item.source.trim())}</code></pre></details>
</section>`;
  }).join('\n');
}

function indicatorTable(catalog) {
  return '<div class="table-wrap"><table><thead><tr><th>Name to use in code</th><th>Shown as</th><th>What it shows</th><th class="num">Warm-up bars</th></tr></thead><tbody>'
    + catalog.indicators.map(item => `<tr><td><a href="#${item.name.replace(/_/g, '-')}"><code>${escape(item.name)}</code></a></td><td>${escape(item.label)}</td><td>${escape(item.about)}</td><td class="num">${item.warmup}</td></tr>`).join('')
    + '</tbody></table></div>';
}

function toolLists(catalog) {
  return catalog.tools.map(group => {
    const count = group.sections.reduce((sum, section) => sum + section.tools.length, 0);
    const sections = group.sections.map(section => {
      const rows = section.tools.map(tool => `<tr><td>${escape(tool.name)}</td><td class="num">${tool.number}</td><td>${tool.keys ? `<kbd>${escape(tool.keys)}</kbd>` : ''}</td><td>${escape(tool.about ? tool.about[0].toUpperCase() + tool.about.slice(1) : '')}${tool.about && !/[.!?]$/.test(tool.about) ? '.' : ''}</td></tr>`).join('');
      const heading = group.sections.length > 1 ? `<h4>${escape(section.name)}</h4>` : '';
      return `${heading}<div class="table-wrap"><table><thead><tr><th>Tool</th><th class="num">Number</th><th>Keys</th><th>Notes</th></tr></thead><tbody>${rows}</tbody></table></div>`;
    }).join('\n');
    return `<h3 id="${slugify(group.name)}">${escape(group.name)} <span class="tag">${count} tools</span></h3>\n${sections}`;
  }).join('\n');
}

/**
 * A short list of measured numbers for the home page and the benchmark
 * page. It is written from the summary of the newest saved run, so the
 * text can not drift away from the data. The lowest number of each line
 * is in bold. Rows that did a different job are left out of a line.
 */
function benchHighlights(data, rel) {
  if (!data) return '<p class="muted">There is no saved benchmark run yet.</p>';
  const NAMES = {lemma: 'Lemma Charts', lightweight: 'Lightweight Charts', echarts: 'Apache ECharts'};
  const find = (workload, lib, test = () => true) => data.rows.find(row => row.workload === workload && row.lib === lib && test(row));
  const plain = row => !row.params.variant && !row.params.dpr && row.params.format !== 'packed';
  const ms = value => (value < 10 ? value.toFixed(1) : Math.round(value).toLocaleString('en')) + ' ms';
  const mb = value => Math.round(value).toLocaleString('en') + ' MB';
  const kb = value => Math.round(value / 1024).toLocaleString('en') + ' kB';
  /** One line: the same number for each library, the lowest in bold. */
  const line = (intro, picks, metric, write) => {
    const items = picks.map(([lib, row, extra]) => ({lib, extra, value: row?.metrics?.[metric]?.[0]})).filter(item => item.value != null);
    if (items.length < 2) return '';
    const best = Math.min(...items.map(item => item.value));
    return `<li>${intro} ` + items.map(item => `${NAMES[item.lib]}${item.extra ? ' ' + item.extra : ''} ${item.value === best ? '<strong>' + write(item.value) + '</strong>' : write(item.value)}`).join(', ') + '.</li>';
  };
  const size = 1_000_000, is = (view) => row => row.params.size === size && row.params.view === view;
  const dense = row => row.params.variant === 'dense';
  const lwDefault = find('initial', 'lightweight', row => is('all')(row) && plain(row));
  const pan = lib => find('panzoom', lib, lib === 'lightweight' ? row => dense(row) && !row.params.dpr : plain);
  const out = [
    line('<strong>First picture of 1,000,000 candles</strong>, newest 200 on screen:',
      ORDER.map(lib => [lib, find('initial', lib, row => is('recent')(row) && plain(row))]), 'paintMs', ms),
    line('<strong>First picture with all 1,000,000 candles on screen:</strong>',
      [['lemma', find('initial', 'lemma', row => is('all')(row) && plain(row))],
        ['lightweight', find('initial', 'lightweight', row => is('all')(row) && dense(row)), '(dense setup)'],
        ['echarts', find('initial', 'echarts', row => is('all')(row) && plain(row))]], 'paintMs', ms)
      .replace('</li>', lwDefault && lwDefault.viewReached === false ? ` With its default settings Lightweight Charts does not zoom out that far. ${escape(lwDefault.note.replace(/^Asked[^.]*\. /, '').replace(/^The library showed ([\d,]+)( bars)?\.$/, 'It showed $1 bars.'))}</li>` : '</li>'),
    line('<strong>Pan and zoom over 1,000,000 candles</strong>, main-thread time for the slowest 1 in 100 steps (a frame has 16.7 ms):',
      ORDER.map(lib => [lib, pan(lib), lib === 'lightweight' ? '(dense setup)' : '']), 'busyMs.p99', ms),
    line('<strong>Dropped frames</strong> on that path of 12 seconds:',
      ORDER.map(lib => [lib, pan(lib), lib === 'lightweight' ? '(dense setup)' : '']), 'dropped', value => String(Math.round(value)))
      .replace('</li>', (() => {
        const frames = pan('echarts')?.metrics?.unfinishedFrames?.[0];
        return frames ? ` ECharts draws big data in pieces: ${Math.round(frames)} of its frames were shown before all pieces were drawn.</li>` : '</li>';
      })()),
    line('<strong>Memory for 1,000,000 candles</strong>, growth of the page processes:',
      ORDER.map(lib => [lib, find('memory', lib, row => row.params.size === size && plain(row))]), 'growth.rendererRssMb', mb),
    line('<strong>Download on a first visit</strong>, with gzip:',
      ORDER.map(lib => [lib, find('startup', lib, row => row.params.cache === 'cold')]), 'libraryTransferredBytes', kb)
      .replace('</li>', ' Here Lemma Charts is clearly the heaviest, because it ships a WebAssembly engine.</li>')
  ].filter(Boolean);
  const env = data.env;
  return `<ul>\n${out.join('\n')}\n</ul>
<p class="muted" style="font-size:14.5px">Measured on ${escape(env.computer.cpu)} with ${escape(env.browser.name)} on ${env.date.slice(0, 10)}. Each number is the middle value of ${env.trials} trials. Only Lemma Charts has built-in indicators and drawings, so those jobs are not like for like. <a href="${rel}benchmarks/">See all charts, the method and the limits</a>.</p>`;
}
const ORDER = ['lemma', 'lightweight', 'echarts'];

function fill(text, catalog, page, bench, version) {
  const toolCount = catalog.tools.reduce((sum, group) => sum + group.sections.reduce((n, section) => n + section.tools.length, 0), 0);
  const values = {
    indicator_table: () => indicatorTable(catalog),
    indicator_cards: () => indicatorCards(catalog),
    tool_lists: () => toolLists(catalog),
    tool_count: () => toolCount,
    group_count: () => catalog.tools.length,
    indicator_count: () => catalog.indicators.filter(item => !item.signals.length).length,
    signal_count: () => catalog.indicators.filter(item => item.signals.length).length,
    script_help: () => escape(catalog.scriptHelp),
    bench_highlights: () => benchHighlights(bench, up(page)),
    repo: () => REPO,
    version: () => escape(version)
  };
  return text.replace(/\{\{([a-z_.A-Z]+)\}\}/g, (all, name) => {
    if (name.startsWith('limits.')) {
      const value = catalog.limits[name.slice(7)];
      if (value == null) throw new Error('Unknown limit ' + name);
      return Number(value).toLocaleString('en');
    }
    if (!values[name]) throw new Error('Unknown value {{' + name + '}}');
    return values[name]();
  });
}

/** Give headings an id and a link, and let wide tables scroll sideways. */
function polish(html) {
  const seen = new Set();
  return html
    .replace(/<h([23])>([\s\S]*?)<\/h\1>/g, (all, level, inner) => {
      let id = slugify(inner) || 'part';
      while (seen.has(id)) id += '-2';
      seen.add(id);
      return `<h${level} id="${id}">${inner}<a class="anchor" href="#${id}" aria-label="Link to this part">#</a></h${level}>`;
    })
    .replace(/<table>/g, '<div class="table-wrap"><table>').replace(/<\/table>/g, '</table></div>');
}

/** Links between Markdown files in the repository become links between pages. */
function siteLinks(html, page) {
  const rel = up(page);
  const map = {'CONTRIBUTING.md': REPO + '/blob/main/CONTRIBUTING.md', 'docs/benchmarks/README.md': rel + 'benchmarks/',
    'README.md': REPO + '#readme', 'CHANGELOG.md': REPO + '/blob/main/CHANGELOG.md'};
  return html.replace(/href="([^"#:]+)(#[^"]*)?"/g, (all, path, hash = '') =>
    map[path] ? `href="${map[path]}${hash}"` : all);
}

function searchEntries(page, html) {
  const out = [];
  const body = html.slice(html.indexOf('<main'), html.indexOf('</main>'));
  const parts = body.split(/(?=<h[23] id=")/);
  for (const part of parts) {
    const head = part.match(/^<h[23] id="([^"]+)">([\s\S]*?)<\/h[23]>/);
    const text = plain(head ? part.slice(head[0].length) : part).slice(0, 600);
    if (!text && !head) continue;
    out.push({title: page.nav, url: (page.slug ? page.slug + '/' : '') + (head ? '#' + head[1] : ''),
      heading: head ? plain(head[2]).replace(/#$/, '').trim() : '', text});
  }
  return out;
}

/**
 * Build every page. Returns a Map from a path on the site (like
 * 'docs/index.html') to its text.
 */
export async function buildSite() {
  const catalog = JSON.parse(await read('site/data/catalog.json'));
  const bench = await read('docs/benchmarks/latest.json').then(JSON.parse, () => null);
  const {version} = JSON.parse(await read('package.json'));
  const out = new Map(), search = [];
  for (const page of PAGES) {
    const target = (page.slug ? page.slug + '/' : '') + 'index.html';
    if (page.copy) {
      out.set(target, await read(page.copy));
      continue;
    }
    let source = fill(await read(page.file), catalog, page, bench, version);
    let body = page.file.endsWith('.md') ? marked.parse(source, {gfm: true}) : source;
    // A page can carry extra tags for the head between these two marks.
    const head = body.match(/<!--head-->([\s\S]*?)<!--\/head-->/);
    if (head) body = body.replace(head[0], '');
    const html = layout({...page, head: head?.[1]}, siteLinks(polish(body), page));
    out.set(target, html);
    search.push(...searchEntries(page, html));
  }
  search.push({title: 'Playground', url: 'playground/', heading: 'Playground', text: PAGES[1].description});
  out.set('search.json', JSON.stringify(search));
  out.set('sitemap.xml', `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n`
    + PAGES.map(page => `  <url><loc>${urlOf(page)}</loc></url>`).join('\n') + '\n</urlset>\n');
  out.set('404.html', notFound());
  return out;
}

/** GitHub Pages shows this for any wrong address, so its links start at the site root. */
function notFound() {
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Page not found · Lemma Charts</title>
<meta name="robots" content="noindex">
<link rel="icon" href="${BASE}assets/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="${BASE}assets/site.css">
</head>
<body>
<main id="main"><div class="prose">
<h1>This page is not here</h1>
<p class="lead">The address may be old or have a typing mistake.</p>
<ul>
${PAGES.map(page => `<li><a href="${BASE}${page.slug ? page.slug + '/' : ''}">${page.nav}</a></li>`).join('\n')}
</ul>
</div></main>
</body>
</html>
`;
}
