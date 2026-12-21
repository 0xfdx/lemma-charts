# The pitch

**Status: draft.** Change anything that does not sound like you.

## One sentence

Lemma Charts is an open-source financial charting library built with Rust and WebAssembly: bring your own data, build your own indicators and run everything in the browser.

## Three sentences

Lemma Charts is an open-source candlestick chart library for JavaScript and TypeScript. It comes with 73 drawing tools, indicators that users can write themselves in a small script language, and timeframes built from the bars you already loaded. The engine is Rust compiled to WebAssembly and draws on the graphics card, so a million candles stay smooth.

## Links

| What | Address |
| --- | --- |
| Live demo | https://0xfdx.github.io/lemma-charts/ |
| Playground | https://0xfdx.github.io/lemma-charts/playground/ |
| Script editor | https://0xfdx.github.io/lemma-charts/rhai/ |
| Benchmarks | https://0xfdx.github.io/lemma-charts/benchmarks/ |
| Docs | https://0xfdx.github.io/lemma-charts/docs/ |
| Source | https://github.com/0xfdx/lemma-charts |

## The code sample

```sh
npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz
```

```js
import { createChart } from 'lemma-charts';

const chart = await createChart(document.querySelector('#chart'));
chart.setData(candles);          // [{ time, open, high, low, close, volume }, ...]
chart.addIndicator('rsi');
chart.tick(Date.now(), 101.25);  // a live price
```

## Numbers you may quote

All from the saved run [`2026-12-20-apple-m1-pro`](../benchmarks/results/2026-12-20-apple-m1-pro/): Apple M1 Pro laptop, Chrome 159, middle value of five trials. Always say the machine and link to the [benchmark page](https://0xfdx.github.io/lemma-charts/benchmarks/).

| Job | Lemma Charts | Lightweight Charts 5.4.0 | Apache ECharts 6.1.0 |
| --- | ---: | ---: | ---: |
| First picture of 1,000,000 candles, newest 200 on screen | 150 ms | 1,095 ms | 1,017 ms |
| First picture with all 1,000,000 candles on screen | 145 ms | 1,026 ms (dense setup) | 6,500 ms |
| Pan and zoom 1,000,000 candles, dropped frames in 12 s | 0 | 60 (dense setup) | 0, but about half the frames not fully drawn |
| Memory for 1,000,000 candles | 200 MB | 561 MB | 400 MB |
| Download on a first visit, gzip | 568 kB | 62 kB | 362 kB |

If you run the benchmark again, change the numbers here and in every post before you use them.

## Weak spots to say out loud

People trust a project more when it names its own limits. Say these before someone else does.

- **The download is bigger than the others:** about 570 kB with gzip, about 9 times Lightweight Charts.
- **It is new:** version 0.1.0, one maintainer, not on the npm registry yet.
- **Candlesticks only.** No line or area view, no log scale, times in UTC only.
- **Measured on one laptop.** No real phones, no Firefox or Safari numbers yet.
- **Memory is not given back** to the browser after a chart is destroyed. The next chart uses it again.
- **Indicators and drawings in the benchmark are not like for like,** because the other two libraries do not have them built in.

## What to ask for

Not stars and not votes. Ask for one of these:

- "Try the quick start and tell me where you got stuck."
- "Run the benchmark on your machine and send me the result folder."
- "What would stop you from using this in a real project?"
