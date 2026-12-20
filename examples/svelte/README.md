# Lemma Charts in Svelte

A small Svelte 5 app with one chart component. It loads made-up candles, streams updates, switches between two made-up symbols and cleans up when the chart is removed. It is plain Svelte with Vite, without SvelteKit.

![The Svelte example with a candlestick chart](screenshot.png)

## Run it

```sh
npm install
npm run dev
```

Open the address that Vite prints. You need Node.js 20.19 or newer. You do not need Rust.

The Svelte plugin prints `no Svelte config found` when it starts. That is fine. This example needs no `svelte.config.js`.

`npm run build` makes a static site in `dist/`. It uses relative addresses, so it also works under a sub-path.

## What to look at

| File | What it shows |
| --- | --- |
| [`src/LemmaChart.svelte`](src/LemmaChart.svelte) | The chart component: `bind:this` for the container, one effect that makes and destroys the chart, one effect that sets the data source. |
| [`src/App.svelte`](src/App.svelte) | A page that shows, hides and resizes the chart and changes its symbol. |
| [`src/feed.js`](src/feed.js) | The made-up data source. Put your own `fetch` and socket code in its place. |
| [`vite.config.js`](vite.config.js) | One setting that makes the Vite dev server load the package as it is, next to its WebAssembly file. |

## Clean-up

`createChart` is async. Svelte can remove the component before the chart is ready. The effect handles this:

```js
let container;                // filled by bind:this
let chart = $state.raw(null);

$effect(() => {
  let gone = false;
  let made;
  createChart(container).then(result => {
    if (gone) result.destroy();   // removed while loading
    else { made = result; chart = result; }
  });
  return () => {
    gone = true;
    made?.destroy();              // stops the feed, removes listeners, frees memory
  };
});
```

This effect reads no state, so Svelte runs it once, when the component is on the page. Svelte calls the returned function when the component goes away.

The chart is kept in `$state.raw`, so Svelte holds the same object that `createChart` returned and does not wrap it to watch every field inside.

A second effect reads `chart` and `symbol`. Svelte runs it again when one of them changes, and it gives the chart a new data source:

```js
$effect(() => {
  if (!chart) return;
  const { seed, price } = SYMBOLS.find(item => item.id === symbol);
  chart.setSource(createFeed({ seed, price, onCount })).catch(console.error);
});
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

## Checked automatically

From the repository root, `node examples/verify.mjs svelte` builds this example outside the repository and tests it in Chrome: mount, live updates, resize, a change of symbol, unmount, and unmount while the chart is still loading.
