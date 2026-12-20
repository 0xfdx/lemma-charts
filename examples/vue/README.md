# Lemma Charts in Vue

A small Vue app with one chart component. It loads made-up candles, streams updates, switches between two made-up symbols and cleans up when the chart is removed.

![The Vue example with a candlestick chart](screenshot.png)

## Run it

```sh
npm install
npm run dev
```

Open the address that Vite prints. You need Node.js 20.19 or newer. You do not need Rust.

`npm run build` makes a static site in `dist/`. It uses relative addresses, so it also works under a sub-path.

## What to look at

| File | What it shows |
| --- | --- |
| [`src/LemmaChart.vue`](src/LemmaChart.vue) | The chart component: `onMounted` makes the chart, `onBeforeUnmount` destroys it, a `watch` on the `symbol` prop sets the data source. |
| [`src/App.vue`](src/App.vue) | A page that shows, hides and resizes the chart and changes its symbol. |
| [`src/feed.js`](src/feed.js) | The made-up data source. Put your own `fetch` and socket code in its place. |
| [`vite.config.js`](vite.config.js) | One setting for the WebAssembly file in development. Vite 7 needs it. Vite 8 also works without it. |

## Clean-up

`createChart` is async. Vue can remove the component before the chart is ready, for example when a `v-if` turns false right away. The component handles both cases:

```js
let chart = null;   // a plain variable, not ref()
let gone = false;

onMounted(async () => {
  const made = await createChart(container.value);
  if (gone) made.destroy();   // removed while loading
  else chart = made;
});

onBeforeUnmount(() => {
  gone = true;
  chart?.destroy();           // stops the feed, removes listeners, frees memory
});
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

Do not put the chart into `ref()` or `reactive()`: Vue would wrap it in a proxy, which is a stand-in object that watches every read and write, and the chart does not need that. Keep it in a plain variable, or in `shallowRef()` if your template must know when the chart is ready.

## Checked automatically

From the repository root, `node examples/verify.mjs vue` builds this example outside the repository and tests it in Chrome: mount, live updates, resize, a change of symbol, unmount, and unmount while the chart is still loading.
