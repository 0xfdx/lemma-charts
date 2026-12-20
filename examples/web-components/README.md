# Lemma Charts as a custom element

A `<lemma-chart>` element with no framework and no build step. A custom element is an HTML tag of your own that the browser runs like a built-in one. The page shows two of them. Each one loads made-up candles, streams updates, follows its `symbol` attribute and cleans up when it is taken off the page.

![The custom element example with two candlestick charts side by side](screenshot.png)

## Run it

```sh
npm install
npm run dev
```

Open http://127.0.0.1:4181. Set `PORT` to use another port. You need Node.js 20 or newer. You do not need Rust.

`npm run dev` starts [`serve.mjs`](serve.mjs), a small web server for this folder. Any other web server works too. It should send `.wasm` files as `application/wasm`.

There is nothing to build. The page uses relative addresses, so the folder also works under a sub-path.

## What to look at

| File | What it shows |
| --- | --- |
| [`lemma-chart.js`](lemma-chart.js) | The element: it makes the chart when it is put on a page, destroys it when it is taken off, and sets the data source when the `symbol` attribute changes. |
| [`index.html`](index.html) | A page with two elements. It shows, hides and resizes them and changes their symbol. |
| [`feed.js`](feed.js) | The made-up data source. Put your own `fetch` and socket code in its place. |
| [`serve.mjs`](serve.mjs) | A small web server that needs nothing but Node.js. It sends each file with the right type. |

The element imports the library with a plain file path:

```js
import { createChart } from './node_modules/lemma-charts/index.js';
```

The package finds its WebAssembly file by itself, because that file sits next to the package's script.

## Use the element

```html
<script type="module" src="lemma-chart.js"></script>

<lemma-chart symbol="ALPHA"></lemma-chart>
```

- **The `symbol` attribute** picks the data. Change it with `element.setAttribute('symbol', 'BETA')`. The chart stays and gets a new data source.
- **The `count` event** tells you that the number of loaded candles changed. The number is in `event.detail`.
- **The size** is 440px high and as wide as the place the element sits in. Change it with normal CSS, for example `lemma-chart { height: 100%; }`. The chart follows the size of the element.

The chart sits in a shadow root. That is a private part of the page that belongs to the element. Style rules of your page, like `div { height: auto; }`, do not apply inside it. So they can not break the chart.

## Two charts on one page

Both elements show the same symbol. But each one has its own chart, its own feed and its own view. Zoom, scroll or draw in one chart. The other one does not change.

## Clean-up

The browser tells the element when it is put on a page and when it is taken off. `createChart` is async, so the element can be off the page again before the chart is ready. The element handles both cases:

```js
connectedCallback() {
  const stay = this.#stay = {};   // a mark for this stay on the page
  createChart(this.shadowRoot.getElementById('chart')).then(chart => {
    if (this.#stay !== stay) chart.destroy();   // taken off while loading
    else this.#chart = chart;
  });
}

disconnectedCallback() {
  this.#stay = null;
  this.#chart?.destroy();         // stops the feed, removes listeners, frees memory
  this.#chart = null;
}
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

## Checked automatically

From the repository root, `node examples/verify.mjs web-components` installs this example outside the repository and tests it in Chrome with both charts: mount, live updates, resize, a change of symbol, unmount, and unmount while the charts are still loading.
