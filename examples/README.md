# Examples

Small projects that show Lemma Charts in different setups. Each folder stands on its own: copy it anywhere, run `npm install` and `npm run dev`. You do not need Rust for the JavaScript examples.

| Folder | Setup | What to look at |
| --- | --- | --- |
| [`index.html`](index.html) | Plain JavaScript | The full playground of the website: 91,000 candles, a live feed, an overlay. |
| [`vanilla`](vanilla) | Plain JavaScript, no build step | One HTML file that imports the package from `node_modules`. |
| [`typescript`](typescript) | TypeScript, strict | A typed data source and a typed plugin. |
| [`react`](react) | React and Vite | A ref, two effects, clean-up that survives Strict Mode. |
| [`nextjs`](nextjs) | Next.js | A client component. The chart never runs on the server. |
| [`vue`](vue) | Vue and Vite | `onMounted`, `onBeforeUnmount`, a `watch` for the data source. |
| [`svelte`](svelte) | Svelte and Vite | An effect that mounts, reacts and cleans up. |
| [`angular`](angular) | Angular | A standalone component that starts the chart in the browser only. |
| [`web-components`](web-components) | A custom element, no framework | Two `<lemma-chart>` elements on one page, each on its own. |
| [`rust`](rust) | Native Rust | The engine with no browser, and how it becomes WebAssembly. |

## What every example does

They all show the same page, so you can compare:

- **Remove chart / Show chart** takes the chart component off the page and puts it back.
- **Symbol** switches between two made-up instruments. The chart gets a new data source and stops the old one.
- **Narrow / Full width** changes the size of the container. The chart follows.
- **Candles** shows how many candles are loaded. It goes up when the feed starts a new candle.

## Where the package comes from

Each `package.json` installs Lemma Charts from the file on GitHub Pages:

```json
"lemma-charts": "https://0xfdx.github.io/lemma-charts/lemma-charts.tgz"
```

That file follows the `main` branch and changes with every deploy. A lockfile would hold the checksum of one build and fail on the next. So the examples have no lockfile (`.npmrc` turns it off), and the other packages have exact version numbers in `package.json`. When the library is on the npm registry, this becomes a normal version number.

## The shared data source

[`shared/feed.js`](shared/feed.js) makes made-up candles from a seed and streams updates on a timer. Each example has a copy of it, so the folder works when you copy it out of the repository. After a change to the shared file, update the copies:

```sh
node examples/verify.mjs --sync
```

For your own app, write a file with the same two functions, `load` and `subscribe`, and put your `fetch` and socket code inside.

## How the examples are checked

```sh
npm ci && npm run build && npm run site   # once, to make dist/lemma-charts.tgz
node examples/verify.mjs react            # one example
node examples/verify.mjs all              # all of them
```

For each example the script:

1. copies the folder to an empty place outside the repository,
2. installs it with the package built from this checkout,
3. builds it and serves the result under a sub-path, like GitHub Pages does,
4. opens it in Chrome and checks:
   - the chart shows up with three canvases and one running feed,
   - a new candle comes in,
   - the canvas follows a change of size,
   - after a change of symbol only one feed runs,
   - after unmount no canvas, no feed and no extra listener on `window` is left,
   - mounting and unmounting three times in a row, while the chart is still loading, leaves nothing behind.

GitHub Actions runs this for every example on each pull request.

## Add an example

1. Make a folder with a `package.json` that depends on `lemma-charts` as above.
2. Copy `shared/feed.js` into it and use `createFeed` as the data source.
3. Give the four controls these attributes: `data-testid="toggle"`, `data-testid="symbol"` (a `select` with the ids from `SYMBOLS`), `data-testid="size"` and `data-testid="count"`.
4. Add the folder to `EXAMPLES` in [`verify.mjs`](verify.mjs) and to the `examples` job in `.github/workflows/ci.yml`.
5. Run `node examples/verify.mjs <name> --screenshot` and add a short README.
