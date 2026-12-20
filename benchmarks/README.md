# Benchmark tool

This folder measures Lemma Charts next to two other chart libraries on the same made-up candles:

- [TradingView Lightweight Charts](https://github.com/tradingview/lightweight-charts) 5.4.0
- [Apache ECharts](https://github.com/apache/echarts) 6.1.0

The versions are fixed in `package.json` and `package-lock.json`. Nothing in this folder is part of the library package.

The method, the limits and the saved results are in [docs/benchmarks](../docs/benchmarks/README.md).

## Run it again

You need Node.js 20 or newer, Chrome or Chromium, and a built library (`npm ci && npm run build` in the repository root). Set `CHROME` to the browser path if it is not found.

```sh
npm ci --prefix benchmarks      # the two other libraries, at fixed versions
node benchmarks/run.mjs         # the full run, about 45 minutes
```

The run prints one line for each trial and saves four files and some pictures to a new folder under `docs/benchmarks/results/`:

| File | What is in it |
| --- | --- |
| `env.json` | The computer, the browser, the graphics card, the versions, the commit and the date. |
| `raw.json` | Every trial with every number. |
| `summary.json` | One row for each test setup: the middle value, the lowest and the highest. |
| `summary.csv` | The same rows for a spreadsheet. |
| `pictures/` | A screenshot of each first-picture setup, to see what was drawn. |

Close other heavy programs first. Plug in a laptop and turn off low power mode.

### Useful options

```sh
node benchmarks/run.mjs --quick                      # small data, two trials, about 4 minutes
node benchmarks/run.mjs --only initial,panzoom       # some jobs only
node benchmarks/run.mjs --libs lemma,echarts         # some libraries only
node benchmarks/run.mjs --trials 3                   # fewer or more trials (default 5)
node benchmarks/run.mjs --out my-results             # another folder for the results
node benchmarks/run.mjs --headed                     # show the browser window
node benchmarks/run.mjs --software                   # draw on the CPU; never publish these as GPU results
```

The jobs are `initial`, `panzoom`, `stream`, `indicators`, `drawings`, `memory` and `startup`.

## Try one job by hand

```sh
node benchmarks/server.mjs
```

Open the address it prints. Pick a library and a job and press Run. The page shows the numbers for your browser. This is good for a first look and for a profiler. Use the command-line run for numbers you want to share.

## The small check for CI

```sh
node benchmarks/smoke.mjs --software
```

It runs every job once for every library with a few thousand candles. It checks that each chart holds the right data and drew candles. It does not judge speed, because times on a shared CI machine change too much from run to run.

## How it is built

| Path | Job |
| --- | --- |
| `lib/data.js` | Makes the candles and the live updates from a seed. Same seed, same numbers. |
| `lib/trace.js` | The pan and zoom path: which bars are on screen at each moment. |
| `lib/indicators.js` | Plain JavaScript SMA, EMA and RSI. Used as host code for libraries without indicators, and to check the built-in ones. |
| `adapters/*.js` | One file for each library. Each gives the harness the same few functions. |
| `page/harness.js` | The jobs. Runs inside the page. |
| `page/index.html` | The page to try one job by hand. |
| `run.mjs` | Starts Chrome, runs every setup several times, saves the results. |
| `smoke.mjs` | The small check for CI. |
| `server.mjs` | Serves the pages with gzip, like GitHub Pages does. |

## Add a library

1. Add it to `package.json` with an exact version and run `npm install --prefix benchmarks`.
2. Copy `adapters/lightweight.js`, change it to the new library and keep the same function names. Leave out `tick`, `indicator` or `drawings` if the library has no such feature. The harness then uses host code or marks the job as not supported.
3. Add the name to `LIBRARIES` in `page/harness.js`, to `ALL_LIBS` in `run.mjs` and to `libs` in `smoke.mjs`.
4. Run `node benchmarks/smoke.mjs` until it passes, then the full run.

Only add a library if the comparison is fair: it must draw candlesticks and take the same data.
