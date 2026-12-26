<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/banner-dark.png">
    <img src="docs/brand/banner-light.png" alt="Lemma Charts: open-source financial charts for the web, built with Rust and WebAssembly" width="640">
  </picture>
</p>

# Lemma Charts

**An open-source financial charting library built with Rust and WebAssembly. Bring your own data, build your own indicators and run everything in the browser.**

[![Build and browser tests](https://github.com/0xfdx/lemma-charts/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/0xfdx/lemma-charts/actions/workflows/ci.yml)
[Apache 2.0 license](LICENSE) · [Live demo](https://0xfdx.github.io/lemma-charts/) · [Docs](https://0xfdx.github.io/lemma-charts/docs/) · [Examples](examples/README.md) · [Benchmarks](docs/benchmarks/README.md) · [Roadmap](ROADMAP.md) · [Contribute](CONTRIBUTING.md)

<a href="https://0xfdx.github.io/lemma-charts/playground/">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/demo-still.png">
    <img src="docs/demo.gif" alt="The playground: live candles, a zoom, a trend line drawn by hand, an RSI indicator added from the list and a switch to 15-minute candles" width="760">
  </picture>
</a>

**Try it in the [playground](https://0xfdx.github.io/lemma-charts/playground/).** Press Play to stream made-up prices. Draw a trend line. Add an indicator. No account and no API key.

## Quick start

Install the package. It is already built, so you do not need Rust.

```sh
npm install lemma-charts
```

Give a container a height and make the chart.

```html
<div id="chart" style="height:420px"></div>
```

```js
import { createChart } from 'lemma-charts';

const chart = await createChart(document.querySelector('#chart'));
const start = Date.UTC(2026, 0, 1);
chart.setData(Array.from({ length: 100 }, (_, i) => ({
  time: start + i * 60_000,
  open: 100 + i,
  high: 102 + i,
  low: 99 + i,
  close: 101 + i,
  volume: 1000 + i
})));
chart.addIndicator('rsi');
// Call chart.destroy() when the view goes away.
```

That is all. A few things to know:

- The newest build of the `main` branch is also a file on GitHub Pages. Use it to try something that is not released yet: `npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz`. That file changes with every deploy.
- Vite 8 and Next.js find the WebAssembly file by themselves. Vite 7 and older need one setting for the dev server. Angular needs the file copied and its address passed in. The [documentation](https://0xfdx.github.io/lemma-charts/docs/#with-a-bundler) has the steps, and each [example](examples/README.md) shows them.
- No bundler? Copy `index.js`, `controls.js` and the `pkg/` folder from the package next to your page and import `./index.js`. See [`examples/vanilla`](examples/vanilla).

Next: the [documentation](https://0xfdx.github.io/lemma-charts/docs/), the [API reference](https://0xfdx.github.io/lemma-charts/api/) or an [example for your framework](#examples).

## What you get

- **Your data, your way.** Candle objects, a packed number array, single prices, or a [data source](#connect-any-data-source) with `load` and `subscribe`. The library never opens a connection by itself.
- **73 drawing tools with a toolbar.** Trend lines, channels, Fibonacci tools, patterns, shapes, notes and price alerts. Drawings can go in folders and save to JSON.
- **Indicators you can read and write.** Nine built in, from moving averages to a TPO market profile. Each is a short script. Save a set of indicators as a template and put it on again. Write your own in the [Rhai](https://rhai.rs/) script language and see it right away in the [script editor](https://0xfdx.github.io/lemma-charts/rhai/).
- **Timeframes without loading again.** Load one-minute candles once and show them as 5-minute, hourly or daily candles, or as a length the user picks, like 7 minutes.
- **Mouse, touch and keyboard.** Drag, scroll, pinch. The toolbar fits a phone.
- **Drawn on the graphics card.** WebGPU where the browser has it, WebGL2 where it does not.
- **TypeScript types** in the package.

It does **not** connect to exchanges or brokers, hold logins or place orders. Your app owns those.

## Gallery

All pictures use the same made-up price history. Select one to see it at full size.

<table>
<tr>
<td width="75%"><a href="docs/indicators.png"><img src="docs/indicators.png" alt="One-minute candles with Bollinger Bands over them, an RSI pane and a MACD pane with a histogram below"></a><br><strong>Indicators</strong> · Bollinger Bands, RSI and MACD</td>
<td rowspan="2" width="25%"><a href="docs/mobile.png"><img src="docs/mobile.png" alt="The chart on a phone screen: five-minute candles with an exponential moving average, a volume pane, an RSI pane and the toolbar with touch controls"></a><br><strong>Phone</strong> · EMA, volume and RSI</td>
</tr>
<tr>
<td><a href="docs/fibonacci.png"><img src="docs/fibonacci.png" alt="A Fibonacci retracement drawn over a rising price move, with a labeled line at each level, and an exponential moving average"></a><br><strong>Drawing tools</strong> · Fibonacci retracement</td>
</tr>
<tr>
<td colspan="2"><a href="docs/playground.png"><img src="docs/playground.png" alt="The playground with the drawing toolbar open: a parallel channel around a rising trend, a 20-bar moving average and volume bars"></a><br><strong>Channel and volume</strong> · a parallel channel, SMA 20 and volume</td>
</tr>
<tr>
<td colspan="2"><a href="docs/signals.png"><img src="docs/signals.png" alt="Fifteen-minute candles with two moving averages, labeled marks where they cross, volume bars and the two scroll markers"></a><br><strong>Signals</strong> · marks where a fast and a slow average cross</td>
</tr>
</table>

The pictures are real screenshots. `node tools/screenshots.mjs` makes them again.

## Measured performance

Lemma Charts was measured next to [Lightweight Charts](https://github.com/tradingview/lightweight-charts) 5.4.0 and [Apache ECharts](https://github.com/apache/echarts) 6.1.0 on the same made-up candles. These are middle values of five trials on one laptop (Apple M1 Pro, Chrome 159, 21 December 2026).

| Job | Lemma Charts | Lightweight Charts | Apache ECharts |
| --- | ---: | ---: | ---: |
| First picture of 1,000,000 candles, newest 200 on screen | **150 ms** | 1,095 ms | 1,017 ms |
| First picture with all 1,000,000 candles on screen | **145 ms** | 1,026 ms ¹ | 6,500 ms |
| Pan and zoom 1,000,000 candles: dropped frames in 12 seconds | **0** | 60 ¹ | **0** ² |
| Pan and zoom: main-thread time of the slowest 1 in 100 steps | **2.8 ms** | 51 ms ¹ | 15 ms |
| Memory for 1,000,000 candles (growth of the page processes) | **200 MB** | 561 MB | 400 MB |
| Download on a first visit, with gzip | 568 kB | **62 kB** | 362 kB |

¹ With its "dense" setup. With default settings Lightweight Charts stops zooming out at two bars for each pixel, so it can not show a million bars at once.
² ECharts draws big data in pieces. About half of its frames on this path were shown before all pieces were drawn.

**Where Lemma Charts is behind:** the download is about 9 times larger than Lightweight Charts, because it ships a WebAssembly engine. Its WebAssembly memory also does not shrink after a chart is destroyed. For a small chart on a page that must load fast, a smaller library is the better choice today.

Every number above is in the [benchmark report](docs/benchmarks/README.md), with the method, the raw results of all 355 trials, screenshots of what each library drew, and a list of what the numbers can not tell you. One command runs it again on your machine. The [benchmark page](https://0xfdx.github.io/lemma-charts/benchmarks/) shows the same results as charts.

## How it compares

| | Lemma Charts | Lightweight Charts 5.4 | Apache ECharts 6.1 | KLineChart 10.1 |
| --- | --- | --- | --- | --- |
| Draws with | WebGPU or WebGL2 | Canvas 2D | Canvas 2D or SVG | Canvas 2D |
| Builds candles from single prices | Built in | Not found in its docs | Not found in its docs | Separate package |
| Shows loaded bars at a longer timeframe | Built in | No, load other data | Not found in its docs | No, load other data |
| Indicators in the package | 8 | None, examples to copy | None | 27 |
| Your own indicators | A script language | JavaScript | JavaScript | JavaScript |
| Drawing tools for the user | 73, with a toolbar | Not built in, 2 plugins | None | 16, no toolbar in the core |
| Save and load drawings | Built in | No | No drawings | No ready call |
| Other chart types | No | Yes | Many | A few |
| On the npm registry | Yes | Yes | Yes | Yes |
| License | Apache-2.0 | Apache-2.0, with a notice and a link to show | Apache-2.0 | Apache-2.0 |

Checked on 20 December 2026. The [full table](docs/COMPARISON.md) has a link to the documentation of each library for every cell, more rows, the things Lemma Charts does not do well yet and a short guide on when to pick which.

## Examples

Each one is a small project you can run and copy. Each one is built and tested in Chrome on every change.

| Setup | Folder | What it shows |
| --- | --- | --- |
| Plain JavaScript | [`examples/vanilla`](examples/vanilla) | One HTML file, no build step |
| TypeScript | [`examples/typescript`](examples/typescript) | Strict types, a typed data source and plugin |
| React | [`examples/react`](examples/react) | A ref, effects and clean-up that survives Strict Mode |
| Next.js | [`examples/nextjs`](examples/nextjs) | A client component, nothing runs on the server |
| Vue | [`examples/vue`](examples/vue) | Mount, unmount and a watcher for the data source |
| Svelte | [`examples/svelte`](examples/svelte) | An effect that mounts, reacts and cleans up |
| Angular | [`examples/angular`](examples/angular) | A standalone component that starts in the browser only |
| Web Components | [`examples/web-components`](examples/web-components) | A `<lemma-chart>` element, two on one page |
| Rust | [`examples/rust`](examples/rust) | The engine with no browser, drawing to an SVG file |

In every framework the one thing to get right is clean-up, because making a chart is async:

```js
let gone = false, chart;
createChart(container).then(made => {
  if (gone) made.destroy(); // the component left while the chart was loading
  else chart = made;
});
// when the component unmounts:
gone = true;
chart?.destroy();
```

## Connect any data source

Times are the start of each candle in UTC milliseconds. Candles are in order, oldest first, and no two have the same time. Volume is optional. For a lot of data, one `Float64Array` with six numbers for each candle (time, open, high, low, close, volume) is faster to hand over.

| Call | What it does |
| --- | --- |
| `setData(candles)` | Replaces all candles and shows the newest. |
| `prepend(candles)` | Adds older candles in front. The view stays on the same bars. |
| `update(candle)` | Replaces the newest candle or adds a newer one. An older one is ignored and returns `false`. |
| `tick(time, price, volume)` | Takes one single price and builds the candle from it. |

If a candle in a batch is not valid, the call throws and the chart keeps the data it had.

A data source wraps any file reader, network client or store. `load` returns the history. `subscribe` gets a `push` function for new candles.

```js
function source(url, events) {
  return {
    async load({ signal }) {
      const response = await fetch(url, { signal });
      if (!response.ok) throw new Error('History unavailable');
      return response.json();
    },
    subscribe(push, { signal }) {
      events.addEventListener('bar', event => push(event.detail), { signal });
    }
  };
}
await chart.setSource(source('/history.json', events));
```

The chart loads the history first and subscribes after. When you set another source, the old one is stopped and its late answers are thrown away. If `load` fails, the old data stays and the promise rejects. `await chart.setSource(null)` stops the source.

## Two linked charts

Run `npm run dev` and open `/playground/?split` to try two views of the same data. Drag the divider, stack the charts or maximize one. Below 640 CSS pixels the chart buttons switch between views.

```js
import { createChartLayout } from 'lemma-charts';

const pair = await createChartLayout(document.querySelector('#chart'), {
  intervalMs: 60_000,
  periods: [60_000, 900_000],
  layout: { drawings: true, indicators: true }
});
await pair.setSource(source);
pair.charts[1].setTimeframe(300_000);
```

One subscription supplies both views. Each chart builds its own candles in Rust. Turn off **Link time** to drag the overview band on the longer timeframe. For a host-controlled replay, use `pair.setData(revealedRows)` to start or rewind and `pair.update(nextBar)` to advance. Supply only the candles visible so far. Call `pair.destroy()` when leaving the page.

## Timeframes and drawing tools

The chart comes with a toolbar for timeframes, drawing tools and indicators. Pass `controls: false` to hide it and build your own.

```js
chart.setTimeframe(15 * 60_000);
chart.setChartShift(true);  // keep room to the right of the newest candle
chart.setAutoScroll(false); // hold the view when new candles come in
```

`intervalMs` is the length of the candles you load. `chart.timeframes` lists what can be shown: the loaded length and its whole multiples from 1m, 5m, 15m, 1h, 4h and 1d. Set your own list with the `timeframes` option. Joined candles start on fixed UTC boundaries. To join candles yourself, for example for trading sessions, pass `timeframes: []`.

People can add a timeframe of their own with the **+** button, and your code can call `chart.addTimeframe(7 * 60_000)`. A length like 7 minutes, that does not fit into a day evenly, starts again at each UTC midnight. The chart fires `timeframeschange` with the new list, so your app can keep it.

Press the pencil button to open the drawing tools. Select a drawing to change its color, label, line style, Fibonacci levels or the timeframes it shows on. In the list of drawings, put drawings in folders, and hide or lock a whole folder. Save and load drawings as one JSON string, one set for each instrument:

```js
localStorage.setItem('drawings:' + symbol, chart.saveDrawings());
chart.restoreDrawings(localStorage.getItem('drawings:' + symbol));
```

A price alert that the user drew fires an event: `chart.element.addEventListener('chartalert', event => console.log(event.detail))`. All tools are listed on the [drawing tools page](https://0xfdx.github.io/lemma-charts/drawing-tools/).

## Indicators and scripts

```js
const id = chart.addIndicator('sma');
if (id !== undefined) chart.setInputs(id, [30]);
```

Built in: `sma`, `ema`, `bollinger`, `rsi`, `macd`, `stochastic`, `atr`, `volume` and `tpo` (a market profile for each UTC day). Their settings and formulas are on the [indicators page](https://0xfdx.github.io/lemma-charts/indicators/).

Save the indicators on the chart as a template and put them on again later:

```js
const template = chart.saveIndicators();
chart.restoreIndicators(template, { add: true }); // or leave out { add: true } to replace them
```

The **Indicators** window of the toolbar can save templates by name. Pass them in the `indicatorTemplates` option and keep new ones from the `indicatortemplateschange` event.

Your own indicator is a short script. A script that starts with `strategy` can also put marks on candles:

```js
chart.registerIndicator('crossings', `
  strategy("Crossings");
  let fast = ema(close, 10);
  let slow = ema(close, 30);
  signal("Cross up", cross_up(fast, slow));
  signal("Cross down", cross_down(fast, slow));
  plot(fast, "Fast");
  plot(slow, "Slow");
`);
chart.addIndicator('crossings');
console.log(chart.signals(0, 100)); // [{ id, time, price, label }, ...]
```

![Fifteen-minute candles with marks where two moving averages cross, volume bars and both scroll markers](docs/signals.png)

A signal on a candle that is still forming can go away again when the next price comes in. Signals are marks only: the library has no orders and no accounts. The names `buy_when`, `sell_when`, `close_buy_when` and `close_sell_when` make marks too, nothing more.

A script can not reach the network, the page or the clock, and it is stopped after 200,000 steps. Still, treat a script from another person as code and only run scripts you trust. Try scripts in the [script editor](https://0xfdx.github.io/lemma-charts/rhai/).

## Extend the chart

A plugin gets the chart and may return a clean-up function. An overlay draws on a canvas on top of the chart, in CSS pixels, after every change of the view.

```js
const remove = chart.use(c => c.addOverlay((ctx, view) => {
  ctx.fillStyle = '#ffb454';
  ctx.fillRect(0, view.priceToY(100), view.viewport().width, 1);
}));
// Call remove() to take it off early. chart.destroy() also cleans up.
```

Use `timeToX`, `xToTime`, `priceToY` and `yToPrice` to move between data and pixels. Call `invalidate()` when data of your overlay changed.

Every option and method is in the [API reference](https://0xfdx.github.io/lemma-charts/api/) and in [`index.d.ts`](index.d.ts).

## Help and community

- **Questions and bugs:** [open an issue](https://github.com/0xfdx/lemma-charts/issues/new/choose). A small example with made-up candles helps the most.
- **What comes next:** the [roadmap](ROADMAP.md).
- **Changes:** the [changelog](CHANGELOG.md) and the [version rules](docs/VERSIONING.md).
- **Security:** [how to report a problem in private](SECURITY.md).
- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md) takes you from a clone to a pull request.

## Build from source

You only need this to change the library. To use it, the [quick start](#quick-start) is enough.

You need stable [Rust](https://rustup.rs/) with `cargo` on your PATH, Node.js 20.19 or newer, and Chrome or Chromium for the tests.

```sh
git clone https://github.com/0xfdx/lemma-charts.git
cd lemma-charts
rustup target add wasm32-unknown-unknown
npm ci
npm run build
npm run dev
```

`rustup target add wasm32-unknown-unknown` installs the part of Rust that builds for the browser. [`wasm32-unknown-unknown`](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) is the name of that build target. You run the command once. People who use the built package can skip it.

Open http://127.0.0.1:4178/playground/ and press Play. Add `?webgl` to the address to use WebGL2.

```sh
npm test             # native tests and browser tests
npm run site         # packs the library and builds the website into dist/
node tests/site.mjs  # tests every page of the website
```

Set `CHROME` to the browser path if the tests do not find it.

## Code layout

| Path | What it holds |
| --- | --- |
| `crates/chart-core` | The engine in plain Rust: data, timeframes, the view, drawings, indicators, and what to draw for each frame. |
| `crates/chart-render` | Drawing on the graphics card, and the shaders. |
| `crates/chart-web` | The bridge between Rust and the browser, and the text on the chart. |
| `index.js`, `controls.js` | The JavaScript API, pointer and key input, and the toolbar. |
| `examples/` | The playground and a project for each framework. |
| `site/` | The pages of the website. |
| `benchmarks/` | The benchmark tool. Its results are in `docs/benchmarks/`. |

## License

[Apache License 2.0](LICENSE). If you pass the library on to others, keep the [NOTICE](NOTICE) file with it.
