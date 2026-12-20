# Examples

Each example is a small project in the [`examples`]({{repo}}/tree/main/examples) folder. You can copy one folder out of the repository and run it on its own. None of them needs Rust or an account.

All of them do the same four things, so you can compare the frameworks:

1. Mount a chart in a component.
2. Load made-up candles through a small data source and keep streaming updates.
3. Switch between two made-up instruments. The old feed is stopped, the new one starts.
4. Destroy the chart when the component goes away, also when that happens before the chart finished loading.

## Run one

```sh
git clone https://github.com/0xfdx/lemma-charts.git
cd lemma-charts/examples/react   # or another folder
npm install
npm run dev
```

`npm install` gets the built Lemma Charts package from GitHub Pages.

## The list

| Example | Folder | What to look at |
| --- | --- | --- |
| Plain JavaScript | [`examples/vanilla`]({{repo}}/tree/main/examples/vanilla) | One HTML file. No build step. The WebAssembly file is found by its place next to the script. |
| TypeScript | [`examples/typescript`]({{repo}}/tree/main/examples/typescript) | Strict types, a typed data source and a typed plugin that draws on the chart. |
| React | [`examples/react`]({{repo}}/tree/main/examples/react) | A ref for the container, one effect, and clean-up that also works in Strict Mode. |
| Next.js | [`examples/nextjs`]({{repo}}/tree/main/examples/nextjs) | A client component. The chart code never runs on the server. Works under a base path. |
| Vue | [`examples/vue`]({{repo}}/tree/main/examples/vue) | `onMounted`, `onBeforeUnmount` and a `watch` that swaps the data source. |
| Svelte | [`examples/svelte`]({{repo}}/tree/main/examples/svelte) | An effect that mounts the chart, reacts to a prop and cleans up. |
| Angular | [`examples/angular`]({{repo}}/tree/main/examples/angular) | A standalone component that starts the chart in the browser only and destroys it with the component. |
| Web Components | [`examples/web-components`]({{repo}}/tree/main/examples/web-components) | A `<lemma-chart>` element. Two of them on one page, each on its own. |
| Rust | [`examples/rust`]({{repo}}/tree/main/examples/rust) | The engine with no browser: it draws a chart to an SVG file. Also how the Rust code becomes WebAssembly. |

The full [playground](../playground/) is plain JavaScript too. Its source is [`examples/index.html`]({{repo}}/blob/main/examples/index.html).

## The pattern every framework needs

Making a chart is async. Taking a component off the page is not. So the component can go away while the chart is still loading. Every example handles that the same way:

```js
let gone = false;
let chart;

createChart(container).then(made => {
  if (gone) made.destroy(); // the component left while we were loading
  else chart = made;
});

function cleanup() {
  gone = true;
  chart?.destroy(); // stops the feed, removes listeners, frees memory
}
```

Call `cleanup` from the unmount hook of your framework. You do not need to stop the data source yourself. `destroy()` does it.

## A data source in twenty lines

The examples share one made-up feed. It has the same shape a real one has:

```js
export function createFeed() {
  let last;
  return {
    async load({ signal }) {
      const bars = await getHistory({ signal }); // your fetch goes here
      last = bars[bars.length - 1];
      return bars;
    },
    subscribe(push, { signal }) {
      const stop = onPrice(price => {            // your socket goes here
        last = { ...last, close: price, high: Math.max(last.high, price), low: Math.min(last.low, price) };
        push(last);
      });
      return stop; // the chart calls this when the feed is replaced
    }
  };
}

await chart.setSource(createFeed());
```

## How the examples are checked

`node examples/verify.mjs <name>` copies one example to an empty folder outside the repository, installs it with the package built from this checkout, builds it and opens it in Chrome. The check then:

- waits for the chart and for new candles,
- changes the size of the container,
- switches the instrument and looks that only one feed is running,
- takes the component off the page and looks that no canvas, feed or listener is left,
- mounts and unmounts quickly, to hit the case where the chart is still loading.

GitHub Actions runs this for every example on each pull request.
