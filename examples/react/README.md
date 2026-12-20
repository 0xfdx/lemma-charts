# Lemma Charts in React

A small React app with one chart component. It loads made-up candles, streams updates, switches between two made-up symbols and cleans up when the chart is removed.

![The React example with a candlestick chart](screenshot.png)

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
| [`src/LemmaChart.jsx`](src/LemmaChart.jsx) | The chart component: a ref for the container, one effect that makes and destroys the chart, one effect that sets the data source. |
| [`src/App.jsx`](src/App.jsx) | A page that shows, hides and resizes the chart and changes its symbol. |
| [`src/feed.js`](src/feed.js) | The made-up data source. Put your own `fetch` and socket code in its place. |
| [`vite.config.js`](vite.config.js) | One setting for the WebAssembly file in development. Vite 7 needs it. Vite 8 also works without it. |

## Clean-up

`createChart` is async. React can remove the component before the chart is ready, and Strict Mode does so on purpose in development. The effect handles both cases:

```jsx
useEffect(() => {
  let gone = false;
  let made;
  createChart(container.current).then(result => {
    if (gone) result.destroy();   // removed while loading
    else { made = result; setChart(result); }
  });
  return () => {
    gone = true;
    made?.destroy();              // stops the feed, removes listeners, frees memory
  };
}, []);
```

You do not stop the data source yourself. `destroy()` does it, and `setSource()` stops the old source when it gets a new one.

## Checked automatically

From the repository root, `node examples/verify.mjs react` builds this example outside the repository and tests it in Chrome: mount, live updates, resize, a change of symbol, unmount, and unmount while the chart is still loading.
