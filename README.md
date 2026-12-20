# Lemma Charts — JavaScript candlestick charts powered by Rust

[![Build and browser tests](https://github.com/0xfdx/lemma-charts/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/0xfdx/lemma-charts/actions/workflows/ci.yml)
[MIT license](LICENSE) · [Interactive demo](https://0xfdx.github.io/lemma-charts/) · [Gallery](#chart-gallery) · [Quick start](#embed-a-chart) · [TypeScript API](index.d.ts) · [Contribute](CONTRIBUTING.md)

Embed a financial chart in a JavaScript or TypeScript app. Give it historical candles, stream live ticks, and let users draw and zoom with a mouse or touch screen. The renderer runs in the browser using **Rust, WebAssembly and WebGPU**, with a WebGL2 fallback.

[![Interactive Lemma Charts demo showing a parallel channel, 20-bar moving average and volume](docs/playground.png)](https://0xfdx.github.io/lemma-charts/)

**Try it in the [playground](https://0xfdx.github.io/lemma-charts/).** Press Play to stream simulated prices, add an SMA, then choose Trend line and place two points. No login or API key is needed.

- **Bring your own data.** Use OHLCV objects, packed arrays, individual ticks or a [custom data adapter](#connect-any-data-source).
- **Add technical analysis.** Choose from eight built-in indicators, write Rhai scripts or [draw custom overlays](#extend-the-chart).
- **Keep drawings between sessions.** Export drawings as JSON and restore them per instrument. Your application chooses where they live.

## Embed a chart

Install the prebuilt package from the latest successful main deployment. This URL follows main. For reproducible builds, keep the downloaded tarball and your lockfile. The package is not published on the npm registry.

```sh
npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz
```

Add a container with a height, then run the module below in the browser with a bundler that serves WebAssembly assets.

```html
<div id="chart" style="height:420px"></div>
```

```js
import { createChart } from 'lemma-charts';

const chart = await createChart(document.querySelector('#chart'), {
  intervalMs: 60_000,
  decimals: 2,
  data: [
    { time: 1735689600000, open: 98, high: 102, low: 97, close: 101, volume: 80 },
    { time: 1735689660000, open: 101, high: 103, low: 99, close: 100, volume: 60 }
  ]
});
chart.tick(1735689690000, 102, 5);
chart.update({ time: 1735689720000, open: 102, high: 104, low: 101, close: 103 });
```

The container must have a height. Call `chart.destroy()` on unmount. If your bundler relocates the binary, pass its URL as the `wasm` option when creating the first chart. The package exports the binary as `lemma-charts/wasm`.

### Plain HTML without a bundler

Copy `index.js`, `controls.js` and the `pkg/` folder from the [downloadable package](https://0xfdx.github.io/lemma-charts/lemma-charts.tgz) beside your HTML file. Put the example in a `<script type="module">` and change the import to `import { createChart } from './index.js'`. Serve the folder over HTTP with `application/wasm` for .wasm files. See the [full browser example](examples/index.html).

## Chart gallery

All five screenshots use the same simulated price history. Select an image to see it at full size.

<table>
<tr>
<td width="75%"><a href="docs/indicators.png"><img src="docs/indicators.png" alt="Bollinger Bands over one-minute candles with separate RSI and MACD panes"></a><br><strong>Technical indicators</strong> · Bollinger Bands, RSI and MACD</td>
<td rowspan="2" width="25%"><a href="docs/mobile.png"><img src="docs/mobile.png" alt="Phone layout with touch controls, an exponential moving average, volume and RSI"></a><br><strong>Mobile</strong> · EMA, volume and RSI</td>
</tr>
<tr>
<td><a href="docs/fibonacci.png"><img src="docs/fibonacci.png" alt="Fibonacci retracement levels over a rising price series with an exponential moving average"></a><br><strong>Drawing tools</strong> · Fibonacci retracement and EMA</td>
</tr>
</table>

Recreate the indicator layout after loading your candles.

```js
for (const name of ['bollinger', 'rsi', 'macd']) chart.addIndicator(name);
```

The [gallery script](tools/screenshots.mjs) captures the playground in Chrome. Run `node tools/screenshots.mjs` after a local build to regenerate the images.

## Timeframes and drawing tools

The default chart includes an expandable drawing toolbar, timeframe controls and an indicator editor. Set `controls: false` when creating a chart to provide your own interface. The demo streams simulated one-minute candles. Try **15m**, enable **Chart shift** and drag the upper triangle to leave space on the right. Turn **Auto scroll** off and drag the lower triangle to hold a particular time while switching intervals.

```js
chart.setTimeframe(15 * 60_000);
chart.setChartShift(true);
chart.setAutoScroll(false);
```

`intervalMs` is the source interval. The available display intervals are the source plus compatible multiples from 1m, 5m, 15m, 1h, 4h and 1d. Customize them with `timeframes` in milliseconds. Read `chart.timeframes` for valid choices. Aggregation uses fixed UTC boundaries and retains the original bars while a higher interval is selected. Missing intervals stay empty. Supply aligned source candles. For session-specific intervals, aggregate in your adapter and pass `timeframes: []`.

Select the pencil icon, then the arrow beside a group to browse its tools. Select a drawing to edit its color, label, line style, Fibonacci levels or timeframe visibility. The drawing list lets you hide, lock or remove individual items. Listen for price alerts with `chart.element.addEventListener('chartalert', event => console.log(event.detail))`.

## Connect any data source

Use UTC Unix milliseconds for candle start times. Supply finite numbers in strictly increasing time order. Volume is optional and nonnegative. For bulk data, a Float64Array uses six values per bar in time, open, high, low, close, volume order.

- `setData(rows)` replaces the series and resets the view.
- `prepend(rows)` adds older history without moving the current bars.
- `update(bar)` replaces the newest bar or appends a newer one. Older updates return false.
- `tick(time, price, volume)` aggregates single prices using intervalMs. Use complete bars for custom sessions or irregular intervals.

An adapter can wrap any file reader, network client, simulator or in-memory store. For example, this function accepts a URL returning a JSON array and an EventTarget emitting normalized candles.

```js
function source(url, events) {
  return {
    async load({signal}) {
      const response = await fetch(url, {signal});
      if (!response.ok) throw new Error('History unavailable');
      return response.json();
    },
    subscribe(push, {signal}) {
      events.addEventListener('bar', event => push(event.detail), {signal});
    }
  };
}
const events = new EventTarget();
await chart.setSource(source('/history.json', events));
```

The chart loads the snapshot before subscribing. For a continuous feed, buffer events in your adapter during loading or resume from the last timestamp. A subscription may also return a cleanup function. Switching adapters aborts the previous signal and ignores stale snapshots and late messages. Use `await chart.setSource(null)` before returning to manual updates. On load failure, the previous data stays visible and the promise rejects.

## Extend the chart

Plugins receive the public chart API and can return a cleanup function. This plugin draws a horizontal guide in CSS pixels. The chart automatically redraws it after navigation or resizing.

```js
const remove = chart.use(c => c.addOverlay((ctx, view) => {
  ctx.fillStyle = '#ffb454';
  ctx.fillRect(0, view.priceToY(100), view.viewport().width, 1);
}));
// Call remove() to detach early, or let chart.destroy() clean up.
```

Use `invalidate()` when external plugin state changes. Convert between coordinates and data with timeToX, xToTime, priceToY and yToPrice. The chart element also accepts standard DOM event listeners.

```js
const id = chart.addIndicator('sma');
if (id !== undefined) chart.setInputs(id, [30]);
chart.registerIndicator('midpoint', 'indicator("Midpoint"); plot((high + low) / 2);');
chart.addIndicator('midpoint');
```

Built-ins include sma, ema, bollinger, rsi, macd, stochastic, atr and volume. See [indicator scripts](crates/chart-core/src/indicators/scripts) for Rhai examples. Use trusted scripts.

Build a picker from `chart.drawingTools` and call `chart.setTool(tool.tool)`. Use 0 for the pointer. Save the JSON string from `saveDrawings()` wherever your app stores settings. Call `restoreDrawings(json)` on the corresponding series. Keep a separate drawing set per instrument.

See [index.d.ts](index.d.ts) for options, theme colors, viewport and plugin types, and [examples/index.html](examples/index.html) for a working integration.

## Rhai indicators and signal scripts

Open **Indicators** to add a study or inspect its source with **Code**. Use **Rhai** to create a custom script. The indicator picker also includes two signal examples, **MA cross** and **Breakout**. Script definitions live in the chart instance. Your app can read them with `chart.scripts()` and keep its own copies.

![A 15-minute chart with moving average crossover signals, volume and both scroll markers](docs/signals.png)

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
console.log(chart.signals(0, 100));
```

Signal scripts share the indicator engine. They mark conditions on candles and return records with an indicator ID, UTC time, price and label. The optional index range includes the start and excludes the end. An unfinished bar can change its signals. The four EA condition names `buy_when`, `sell_when`, `close_buy_when` and `close_sell_when` produce labels only. The library has no execution engine, account state or order management.

## Build and run from source

Skip this section if you installed the prebuilt package above. To change the Rust engine, use stable Rust with Cargo on PATH, Node.js 20+ and npm.

`wasm32-unknown-unknown` is Rust’s [WebAssembly target](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html). It produces 32-bit WebAssembly without assuming a particular vendor or operating system. The two `unknown` fields are literal. Run the rustup command once per Rust toolchain.

```sh
git clone https://github.com/0xfdx/lemma-charts.git
cd lemma-charts
rustup target add wasm32-unknown-unknown
npm ci
npm run build
npm run dev
```

Open http://127.0.0.1:4178/ and press Play. The demo generates prices locally. Drag to pan, scroll or pinch to zoom, or select a tool and place its anchors. Esc returns to the pointer.

Run `npm test` after building. The browser tests use Chrome or Chromium. Set `CHROME` to its executable if needed. Run `cargo test --workspace` for native tests alone.

Run `npm run site` after building to assemble the static demo and a verified tarball in `dist/`. Run `npm pack` for a local npm tarball only.

## Code layout

- crates/chart-core owns series, navigation, drawings, indicators, scales and scene generation.
- crates/chart-render contains the GPU renderer and shaders.
- crates/chart-web exposes the engine to the browser through wasm-bindgen and renders text.
- index.js handles the browser lifecycle, pointer controls and extension API.

## License

[MIT](LICENSE)
