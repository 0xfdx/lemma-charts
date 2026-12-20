# Lemma Charts in Angular

A small Angular app with one chart component. It loads made-up candles, streams updates, switches between two made-up symbols and cleans up when the chart is removed.

![The Angular example with a candlestick chart](screenshot.png)

## Run it

```sh
npm install
npm run dev
```

Open the address that Angular prints. You need Node.js 20.19 or newer. You do not need Rust.

The example uses Angular 21 and not 22, because Angular 22 needs Node.js 22.22 or newer and this repository must also work with Node.js 20.19.

`npm run build` makes a static site in `dist/browser/`. It uses relative addresses, so it also works under a sub-path.

## What to look at

| File | What it shows |
| --- | --- |
| [`src/app/lemma-chart.component.ts`](src/app/lemma-chart.component.ts) | The chart component: it makes the chart in the browser only, sets the data source in an effect and destroys the chart when it goes away. |
| [`src/app/app.component.ts`](src/app/app.component.ts) | A page that shows, hides and resizes the chart and changes its symbol. |
| [`src/app/feed.js`](src/app/feed.js) | The made-up data source. Put your own `fetch` and socket code in its place. |
| [`angular.json`](angular.json) | One `assets` entry that copies the WebAssembly file of the package into the build. |
| [`tsconfig.json`](tsconfig.json) | `allowJs`, so TypeScript reads the types of `feed.js` from the comments in that file. |

## Browser only

The chart draws on a canvas, and a server has no canvas. So the component makes the chart inside `afterNextRender`. Angular runs that function only in the browser, also when a server makes the first HTML of the page.

## The WebAssembly file

The engine of the chart is one WebAssembly file inside the package, `lemma_charts_bg.wasm`. Angular does not copy it into the build by itself. Two small steps fix that.

`angular.json` copies the file next to `index.html`:

```json
"assets": [
  { "glob": "lemma_charts_bg.wasm", "input": "node_modules/lemma-charts/pkg" }
]
```

The component tells the chart where the file is:

```ts
const wasm = new URL('lemma_charts_bg.wasm', document.baseURI);
createChart(container, { wasm });
```

`document.baseURI` is the address of the folder of the page. The `<base href="./">` tag in `src/index.html` sets it. So the same line works in `npm run dev`, in the build and under a sub-path.

## Clean-up

`createChart` is async. Angular can remove the component before the chart is ready. The component handles both cases:

```ts
let gone = false;

afterNextRender(() => {
  createChart(this.container().nativeElement, { wasm }).then(made => {
    if (gone) made.destroy();   // removed while loading
    else this.chart.set(made);
  });
});

inject(DestroyRef).onDestroy(() => {
  gone = true;
  this.chart()?.destroy();      // stops the feed, removes listeners, frees memory
});
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

## Checked automatically

From the repository root, `node examples/verify.mjs angular` builds this example outside the repository and tests it in Chrome: mount, live updates, resize, a change of symbol, unmount, and unmount while the chart is still loading.
