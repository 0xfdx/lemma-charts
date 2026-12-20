# Lemma Charts in plain JavaScript

One HTML file with no framework and no build step. It imports the package straight from `node_modules`. It loads made-up candles, streams updates, switches between two made-up symbols and cleans up when the chart is removed.

![The plain JavaScript example with a candlestick chart](screenshot.png)

## Run it

```sh
npm install
npm run dev
```

Open http://127.0.0.1:4180. Set `PORT` to use another port. You need Node.js 20 or newer. You do not need Rust.

`npm run dev` starts [`serve.mjs`](serve.mjs), a small web server for this folder. Any other web server works too. Opening `index.html` straight from the disk does not work. The browser must get the files from a web server.

There is nothing to build. The page uses relative addresses, so the folder also works under a sub-path.

## What to look at

| File | What it shows |
| --- | --- |
| [`index.html`](index.html) | The whole example: the import from `node_modules`, the chart, the four controls and the clean-up. |
| [`feed.js`](feed.js) | The made-up data source. Put your own `fetch` and socket code in its place. |
| [`serve.mjs`](serve.mjs) | A small web server that needs nothing but Node.js. It sends each file with the right type. |

The import in the page is a plain file path:

```js
import { createChart } from './node_modules/lemma-charts/index.js';
```

The package finds its WebAssembly file by itself. That file sits in the `pkg` folder next to `index.js`, and the package loads it from there. So there is nothing to set up for it.

## Without a data source

The page gives the chart a data source with `chart.setSource()`. You can also hand the candles to the chart yourself:

```js
const chart = await createChart(document.querySelector('#chart'), { intervalMs: 60_000 });

// All candles at once. `time` is the start of the candle, in UTC milliseconds.
chart.setData([
  { time: 1735689600000, open: 98, high: 102, low: 97, close: 101, volume: 80 },
  { time: 1735689660000, open: 101, high: 103, low: 99, close: 100, volume: 60 }
]);

// One candle from a stream. It replaces the last candle or adds a newer one.
chart.update({ time: 1735689720000, open: 100, high: 104, low: 99, close: 103, volume: 40 });

// One trade from a stream: time, price, volume. The chart puts it into the right candle.
chart.tick(1735689750000, 102.5, 5);
```

## With no npm at all

Download the [package file](https://0xfdx.github.io/lemma-charts/lemma-charts.tgz) and unpack it. Copy three things from it next to your HTML file:

- `index.js`
- `controls.js`
- the `pkg` folder

Then import from `./index.js` in your page:

```js
import { createChart } from './index.js';
```

Your web server should send `.wasm` files as `application/wasm`. With another type the chart still starts, but it starts slower and the browser prints a warning.

## Clean-up

`createChart` is async. The user can remove the chart before it is ready. The page handles both cases:

```js
function mount() {
  const container = document.createElement('div');
  frame.append(container);
  let gone = false;
  createChart(container).then(result => {
    if (gone) result.destroy();   // removed while loading
    else chart = result;
  });
  return () => {
    gone = true;
    chart?.destroy();             // stops the feed, removes listeners, frees memory
    chart = null;
    container.remove();
  };
}
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

## Checked automatically

From the repository root, `node examples/verify.mjs vanilla` installs this example outside the repository and tests it in Chrome: mount, live updates, resize, a change of symbol, unmount, and unmount while the chart is still loading.
