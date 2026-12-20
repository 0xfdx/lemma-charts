# Lemma Charts in Next.js

A small Next.js app with one chart component. The server makes the text of the page. The chart starts in the browser. It loads made-up candles, streams updates, switches between two made-up symbols and cleans up when the chart is removed.

![The Next.js example with a candlestick chart](screenshot.png)

## Run it

```sh
npm install
npm run dev
```

Open the address that Next.js prints. You need Node.js 20.9 or newer. You do not need Rust.

`npm run build` makes a static site in `out/`. Any web server can host it.

Next.js can not write addresses that work in every folder. So if the site will live in a folder of a domain, name that folder before the build:

```sh
NEXT_PUBLIC_BASE_PATH=/docs/chart npm run build
```

Next.js then puts `/docs/chart` in front of every script, style and WebAssembly address. Leave the variable unset for a site at the top of a domain.

## The chart runs in the browser only

The chart needs a canvas. A server has no canvas. So the chart can not be drawn on the server.

Next.js has two kinds of components:

- A **server component** runs on the server only. [`app/page.jsx`](app/page.jsx) is one. It makes the heading and the note under it.
- A **client component** starts with the line `'use client'`. Next.js still runs it once on the server to make the first HTML. Then it runs it again in the browser. [`app/ChartPanel.jsx`](app/ChartPanel.jsx) and [`app/LemmaChart.jsx`](app/LemmaChart.jsx) are client components.

So `'use client'` alone does not keep code away from the server. An `import` at the top of a client component is also loaded there. For that reason `LemmaChart.jsx` loads the library inside an effect:

```jsx
useEffect(() => {
  async function start() {
    const { createChart } = await import('lemma-charts');
    // ...
  }
  start();
}, []);
```

Effects run in the browser only. So the server never loads the library. The first HTML has an empty `<div>` where the chart will be. The browser fetches the library as its own file when the chart is needed, so the first scripts of the page stay small.

## The WebAssembly file

You do not need to set up anything. The package finds its WebAssembly file next to its own script. The bundler of Next.js sees that, copies the file to `_next/static/media/` and fills in the right address, with the base path in front. This works in `npm run dev` and in `npm run build`. You do not need the `wasm` option of `createChart`.

## What to look at

| File | What it shows |
| --- | --- |
| [`app/page.jsx`](app/page.jsx) | A server component. It makes the text of the page and places the chart panel. |
| [`app/ChartPanel.jsx`](app/ChartPanel.jsx) | A client component that shows, hides and resizes the chart and changes its symbol. |
| [`app/LemmaChart.jsx`](app/LemmaChart.jsx) | The chart component: a ref for the container, one effect that loads the library and makes and destroys the chart, one effect that sets the data source. |
| [`app/feed.js`](app/feed.js) | The made-up data source. Put your own `fetch` and socket code in its place. |
| [`next.config.mjs`](next.config.mjs) | The static site, the base path, and two things that Next.js does by itself and the example turns off. |

## What the config turns off

Next.js 16.5 does two things by itself that this example does not need. [`next.config.mjs`](next.config.mjs) turns them off:

- It sends anonymous usage numbers to its makers. Next.js calls this telemetry.
- `next dev` writes a file named `AGENTS.md` with notes for AI coding tools.

One thing stays on: Next.js asks the npm registry if this Next.js version has a known security problem. That warning is useful, so the example keeps it.

## Clean-up

`import()` and `createChart` are both async. React can remove the component before the chart is ready, and Strict Mode does so on purpose in development. Next.js has Strict Mode on by default. The effect handles all cases:

```jsx
useEffect(() => {
  let gone = false;
  let made;
  async function start() {
    const { createChart } = await import('lemma-charts');
    if (gone) return;             // removed while the library was loading
    const result = await createChart(container.current);
    if (gone) result.destroy();   // removed while the chart was loading
    else { made = result; setChart(result); }
  }
  start();
  return () => {
    gone = true;
    made?.destroy();              // stops the feed, removes listeners, frees memory
  };
}, []);
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

## Checked automatically

From the repository root, `node examples/verify.mjs nextjs` builds this example outside the repository with the base path `/nested/app`, serves it under that path and tests it in Chrome: mount, live updates, resize, a change of symbol, unmount, and unmount while the chart is still loading.
