# Documentation

Lemma Charts is a JavaScript candlestick chart library. The engine is written in Rust and runs in the browser as WebAssembly. Your app gives it candles. The chart draws them, lets people pan, zoom and draw, and shows technical indicators.

This page takes you from install to clean-up. For every option and method, see the [API reference](../api/).

## Install

The package is on the npm registry.

```sh
npm install lemma-charts
```

You do not need Rust to use the package. The WebAssembly file is already built.

The newest build of the `main` branch is also a file on GitHub Pages. Use it to try something that is not released yet:

```sh
npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz
```

That address always points at the newest build. If you need the same file every time, download the tarball once, keep it with your project and install it from there. Your lockfile then also holds a checksum of the file.

### With a bundler

```js
import { createChart } from 'lemma-charts';
```

The package finds its WebAssembly file by its place next to the package script. What your build tool must do for that depends on the tool. These setups are tested on every change:

| Tool | What you need to do |
| --- | --- |
| Vite 8 | Nothing. |
| Vite 7 and older | For the dev server, add `optimizeDeps: { exclude: ['lemma-charts'] }` to the Vite config. The build needs nothing. |
| Next.js 16 | Nothing for the file. Load the library in the browser only, for example with `await import('lemma-charts')` inside an effect. |
| Angular 21 | Copy the file with the `assets` option and pass its address as the `wasm` option. See the [Angular example]({{repo}}/tree/main/examples/angular#the-webassembly-file). |

For any other tool: if the browser asks for `lemma_charts_bg.wasm` and gets a 404, the tool did not copy the file. Copy `node_modules/lemma-charts/pkg/lemma_charts_bg.wasm` to your public folder and give its address when you make the first chart:

```js
const chart = await createChart(el, { wasm: '/assets/lemma_charts_bg.wasm' });
```

In Vite you can also ask for the address of the file:

```js
import wasmUrl from 'lemma-charts/wasm?url';
const chart = await createChart(el, { wasm: wasmUrl });
```

### Plain HTML, no bundler

Copy `index.js`, `controls.js` and the `pkg` folder from the package to your site. Keep them next to each other. Then import from the copied file:

```html
<div id="chart" style="height:420px"></div>
<script type="module">
  import { createChart } from './lemma-charts/index.js';
  const chart = await createChart(document.querySelector('#chart'));
</script>
```

The server should send `.wasm` files with the type `application/wasm`. Most servers do. With another type the chart still starts, but slower, and the browser console shows a warning. Opening the HTML file straight from disk (`file://`) does not work, because browsers block module imports there. Use any small web server.

## Make a chart

The chart fills its container. **The container must have a height.** A `div` with no height is 0 pixels tall and shows nothing.

```html
<div id="chart" style="height:420px"></div>
```

```js
import { createChart } from 'lemma-charts';

const chart = await createChart(document.querySelector('#chart'), {
  intervalMs: 60_000, // one candle is one minute
  decimals: 2         // digits after the point in prices
});
```

`createChart` is async. It loads the WebAssembly file on the first call and sets up the graphics card. It uses WebGPU when the browser has it and WebGL2 when it does not. If the browser has neither, the promise rejects.

## Give it candles

A candle is an object with a start time and four prices. Volume is optional.

```js
chart.setData([
  { time: 1767225600000, open: 98,  high: 102, low: 97, close: 101, volume: 80 },
  { time: 1767225660000, open: 101, high: 103, low: 99, close: 100, volume: 60 }
]);
```

The rules for data are short:

- `time` is the start of the candle in **UTC milliseconds**, the same unit as `Date.now()`.
- Candles are in order, oldest first. No two candles have the same time.
- All prices are real numbers. `high` is the highest and `low` is the lowest of the four.
- Volume is zero or more.

If one candle breaks a rule, `setData` throws and the chart keeps the data it had before. It never shows half of a bad batch.

### Many candles at once

For large data, a packed array is faster to hand over. Use one `Float64Array` with six numbers for each candle: time, open, high, low, close, volume.

```js
const packed = new Float64Array(count * 6);
// fill it: packed[i * 6] = time, packed[i * 6 + 1] = open, ...
chart.setData(packed);
```

### Four ways to change the data

| Call | What it does |
| --- | --- |
| `setData(candles)` | Replaces all candles and shows the newest ones. |
| `prepend(candles)` | Adds older candles in front. The view stays on the same bars. Returns how many were added. |
| `update(candle)` | A candle with the time of the newest one replaces it. A later time adds a new candle. An older time is ignored and returns `false`. |
| `tick(time, price, volume)` | Takes one single price. The chart builds the candle from it, using `intervalMs`. |

```js
chart.update({ time: 1767225720000, open: 100, high: 104, low: 100, close: 103 });
chart.tick(Date.now(), 103.4, 2);
```

## Connect a data source

A data source is an object with two functions. `load` returns the history. `subscribe` gets a `push` function and calls it for each new candle.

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

What the chart does for you:

- It calls `load` first and `subscribe` after the history is in.
- When you set another source, it aborts the `signal` of the old one. A late answer from the old source is thrown away.
- `subscribe` may return a function. The chart calls it to stop the feed.
- If `load` fails, the old data stays on screen and the promise from `setSource` rejects.
- `await chart.setSource(null)` stops the source. After that you can use `setData` and `update` by hand again.

The library never opens a connection by itself. Fetching, logins and API keys stay in your code.

## Timeframes

`intervalMs` is the length of the candles you load. The chart can show them joined into longer candles without loading again.

```js
chart.timeframes;            // for one-minute data: [60000, 300000, 900000, 3600000, 14400000, 86400000]
chart.setTimeframe(900_000); // show 15-minute candles
chart.timeframe();           // 900000
```

Only whole multiples of `intervalMs` are offered. Joined candles start on fixed UTC boundaries. Set your own list with the `timeframes` option. Pass `timeframes: []` if you want to join candles yourself, for example for trading sessions.

People can add a timeframe of their own with the **+** button next to the timeframes, like 7 minutes or 2 hours. Your code can do the same:

```js
chart.addTimeframe(7 * 60_000);    // true: 7m is in the list now
chart.removeTimeframe(7 * 60_000); // true: it is gone again
```

A length that does not fit into a day evenly, like 7 minutes, starts again at each UTC midnight. So the last candle of a day can be shorter.

The chart keeps nothing after the page closes. To keep the timeframes the user made, save the list from the `timeframeschange` event and pass it back in the `timeframes` option. The [events](../api/#events) part of the API page shows how.

## Keyboard navigation

Click the chart, or move to it with Tab. When no drawing is selected, these keys move the view. See [all keys](../api/#keys).

| Key | Action |
| --- | --- |
| Left arrow, Right arrow | Pan to earlier or later candles. |
| `+`, `=`, `-` | Zoom in or out around the middle of the plot. |
| Home | Return to the newest candles at the starting zoom, like `chart.reset()`. |

When a drawing is selected, the arrow keys move the drawing. Press Escape to deselect it.

## Indicators

Add a built-in indicator by name. The call returns an id.

```js
const id = chart.addIndicator('sma');
chart.setInputs(id, [30]);      // length 30
chart.addIndicator('rsi');
chart.removeIndicator(id);
```

The names are on the [indicators page](../indicators/). You can also write your own in a small script language. See [scripts](../rhai/).

### Templates

A template is a set of indicators with their settings, colors and panes. Save the indicators on the chart as text and put them on again later, or on another chart:

```js
const template = chart.saveIndicators();          // JSON text
chart.restoreIndicators(template);                // in place of the indicators on the chart
chart.restoreIndicators(template, { add: true }); // next to them
```

`restoreIndicators` puts all of the indicators on, or none. If one can not go on, it throws with a plain message and the chart keeps what it had.

In the toolbar, the **Indicators** window has a **Templates** part. People can save the indicators on the chart under a name and put a template on with **Replace** or **Add**. Pass saved templates in the `indicatorTemplates` option, and keep the ones people save from the `indicatortemplateschange` event.

## Drawings

People draw with the toolbar. Your code can pick a tool, and save and load what was drawn.

```js
chart.setTool(1);                       // 1 is the trend line, 0 is the pointer
const saved = chart.saveDrawings();     // a JSON string
localStorage.setItem('drawings:BTC', saved);

chart.restoreDrawings(localStorage.getItem('drawings:BTC'));
```

Keep one saved set for each instrument. A drawing is tied to times and prices, so it only makes sense on the data it was made on. The list of tools is on the [drawing tools page](../drawing-tools/).

In the list of drawings, people can put drawings in folders, and folders in folders, like `London/Breakouts`. A folder can be hidden or locked with all of its drawings. Folders are saved with the drawings.

Set `controls: false` when you make the chart to hide the built-in toolbar and build your own.

## Draw your own layer

An overlay is a function that draws on a canvas on top of the chart. The chart calls it after every change of the view. Positions are in CSS pixels.

```js
const remove = chart.addOverlay((ctx, c) => {
  const y = c.priceToY(100);
  ctx.fillStyle = '#ffb454';
  ctx.fillRect(0, y, c.viewport().width, 1);
});
// later: remove();
```

Use `timeToX`, `xToTime`, `priceToY` and `yToPrice` to move between data and pixels. Call `chart.invalidate()` when your own data changed and the overlay must be drawn again.

A plugin is a function that gets the chart and may return a clean-up function. `chart.use(plugin)` runs it now and runs the clean-up when the chart is destroyed.

## Colors and size

The chart starts with its own dark colors: a near-black violet ground, green outlines for rising candles and red for falling ones. Set a theme to use your own. Colors are numbers like `0x32d28d`.

```js
// A light theme.
chart.setTheme({
  background: 0xffffff, grid: 0xc9c4e6,
  up: 0x0f8a5a, down: 0xc9304a,
  crosshair: 0x8a84b5, text: 0x55517a,
  hollow: false // true draws rising candles as outlines
});
```

The built-in toolbar asks for two fonts by name: Plus Jakarta Sans for text and JetBrains Mono for numbers. The library does not load them. A page that has them shows them, and any other page gets the fonts of the system.

You never call a resize function. The chart watches its container and follows it. It also follows a change of the screen scale, for example when a window moves to another monitor.

## Clean up

Call `destroy()` when the chart leaves the page. It stops the data source, removes every listener and frees the WebAssembly memory of that chart.

```js
chart.destroy();
```

In a framework, call it when the component unmounts. Take care of one case: the component can unmount **before** `createChart` has finished. Then destroy the chart as soon as it arrives:

```js
let gone = false, chart;
createChart(el).then(c => {
  if (gone) c.destroy();
  else chart = c;
});

// when the component unmounts:
gone = true;
chart?.destroy();
```

The [examples](../examples/) show this for React, Next.js, Vue, Svelte, Angular and Web Components.

Do not call a chart after `destroy()`. Methods that change it throw `Chart destroyed`.

## Browser support

The chart needs WebAssembly and one of WebGPU or WebGL2. All current versions of Chrome, Edge, Firefox and Safari have WebGL2. To test the WebGL2 path in a browser that has WebGPU, pass `forceWebGL: true`.

On a server (Node.js, server-side rendering) there is no canvas. Import and create the chart in browser code only. The Next.js and Angular examples show how.

## When something goes wrong

| What you see | Likely reason | What to do |
| --- | --- | --- |
| An empty box | The container has no height. | Give it a height in CSS. |
| `Failed to fetch` or a 404 for a `.wasm` file | The WebAssembly file is not where the script looks for it. This is common on a site under a sub-path. | Keep `pkg/` next to `index.js`, or pass the right address in the `wasm` option. |
| A console warning about `application/wasm` | The server sends `.wasm` with the wrong type. The chart still works but starts slower. | Set the type to `application/wasm`. |
| A security policy error about WebAssembly | The page has a strict Content-Security-Policy. | Add `'wasm-unsafe-eval'` to `script-src`. |
| `Candles require increasing timestamps...` | A candle is out of order, or `high` or `low` does not fit the other prices. | Sort by time and check the four prices. |
| `Invalid chart configuration` | An option is out of range, for example `decimals: 20`. | See the limits in the [API reference](../api/). |
| `Chart destroyed` | Code called the chart after `destroy()`. | Stop timers and feeds before you destroy the chart. |
| The chart looks wrong only in one browser | A difference between WebGPU and WebGL2. | Try `forceWebGL: true` and [report it](https://github.com/0xfdx/lemma-charts/issues/new/choose) with both results. |
