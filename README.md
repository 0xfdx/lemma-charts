# Lemma Charts

An embeddable candlestick chart for browsers. Rust builds the chart and indicators, and wgpu renders through WebGPU or WebGL2. A small JavaScript module handles the DOM, input and data adapters. The host owns all data access and persistence. The chart needs no account, credentials or backend.

## Run the playground

Use current stable Rust with Cargo on PATH, Node.js 20+ and npm.

```sh
rustup target add wasm32-unknown-unknown
npm ci
npm run build
npm run dev
```

Open http://127.0.0.1:4178/ and press Play. The demo generates prices locally. Drag to pan, scroll or pinch to zoom, or select a tool and place its anchors. Esc returns to the pointer.

Run `npm test` after building. The browser tests use Chrome or Chromium. Set `CHROME` to its executable if needed. Run `cargo test --workspace` for native tests alone.

## Embed a chart

After building, run `npm pack` and install the resulting tarball in your app with `npm install /path/to/lemma-charts-0.1.0.tgz`. For a static site, copy index.js and the pkg directory together and import from the relative path to index.js. Serve .wasm files as application/wasm.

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
```

The container must have a height. Call `chart.destroy()` on unmount. If your bundler relocates the binary, pass its URL as the `wasm` option when creating the first chart. The package exports the binary as `lemma-charts/wasm`.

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

## Code layout

- crates/chart-core owns series, navigation, drawings, indicators, scales and scene generation.
- crates/chart-render contains the GPU renderer and shaders.
- crates/chart-web exposes the engine to the browser through wasm-bindgen and renders text.
- index.js handles the browser lifecycle, pointer controls and extension API.

## License

[MIT](LICENSE)
