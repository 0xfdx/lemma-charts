# Lemma Charts in TypeScript

A small page in strict TypeScript with no framework. It shows the types of the library: a typed data source and a typed plugin that draws a line at the last close price. It loads made-up candles, streams updates, switches between two made-up symbols and cleans up when the chart is removed.

![The TypeScript example with a candlestick chart and a line at the last close price](screenshot.png)

## Run it

```sh
npm install
npm run dev
```

Open the address that Vite prints. You need Node.js 20.19 or newer. You do not need Rust.

`npm run build` checks the types first. Then it makes a static site in `dist/`. It uses relative addresses, so it also works under a sub-path.

## What to look at

| File | What it shows |
| --- | --- |
| [`src/source.ts`](src/source.ts) | A function that returns a `Source`, with typed `load` and `subscribe`. It wraps the made-up feed and reports the newest close price. |
| [`src/plugin.ts`](src/plugin.ts) | A `Plugin` that adds an `Overlay`. It draws the line and the label with `priceToY` and `viewport()`, and it returns its clean-up function. |
| [`src/main.ts`](src/main.ts) | The page, built with plain DOM code. It has a typed `Theme` and typed `Options`, and it mounts and unmounts the chart. |
| [`src/feed.js`](src/feed.js) | The made-up data source. It is plain JavaScript. TypeScript reads its types from the comments. Put your own `fetch` and socket code in its place. |
| [`tsconfig.json`](tsconfig.json) | The compiler settings: `strict`, and `noUncheckedIndexedAccess` for items taken from a list. |
| [`vite.config.js`](vite.config.js) | One setting for the WebAssembly file in development. Vite 7 needs it. Vite 8 also works without it. |

The types come with the package. You do not install anything extra for them.

## What the types catch

The compiler finds these mistakes before the page runs. `npm run build` stops with the message.

A candle with no `close`:

```ts
chart.update({ time: Date.now(), open: 1, high: 2, low: 1 });
// Property 'close' is missing in type '{ time: number; open: number; high: number; low: number; }'
// but required in type 'Candle'.
```

A timeframe as text. The chart wants milliseconds, like `15 * 60_000`:

```ts
chart.setTimeframe('15m');
// Argument of type 'string' is not assignable to parameter of type 'number'.
```

A position that can be missing. `timeToX` returns nothing for a time that the chart does not have:

```ts
const x: number = chart.timeToX(Date.now());
// Type 'number | undefined' is not assignable to type 'number'.
```

## Clean-up

`createChart` is async. The page can remove the chart before it is ready. The code handles both cases:

```ts
let gone = false;
let chart: Chart | undefined;

createChart(container, options).then((made: Chart) => {
  if (gone) made.destroy();     // removed while loading
  else { chart = made; made.use(line.plugin); }
});

function unmount(): void {
  gone = true;
  chart?.destroy();             // stops the feed, removes listeners, frees memory
  container.remove();
}
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

A plugin returns its own clean-up function. `destroy()` calls it too:

```ts
const plugin: Plugin = (target: Chart): Dispose => {
  const remove: Dispose = target.addOverlay(draw);
  return () => remove();
};
```

## Checked automatically

From the repository root, `node examples/verify.mjs typescript` checks the types and builds this example outside the repository. Then it tests it in Chrome: mount, live updates, resize, a change of symbol, unmount, and unmount while the chart is still loading.
