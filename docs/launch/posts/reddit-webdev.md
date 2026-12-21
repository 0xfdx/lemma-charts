# r/webdev

**Status: notes only. Not posted.**

> **Do not paste text from this file.** This file was made with an AI tool. The live rules of r/webdev could not be read by the tool. A third-party copy says that your own project may only be shared on "Showoff Saturday", that posts on other days are removed, and that AI-written posts are removed as low effort. Open the [rules](https://www.reddit.com/r/webdev/about/rules) first. Then write the post yourself and use this file only as a list of facts. See [rules.md](rules.md).

## Angle from the launch plan

"An open-source candlestick chart with 73 drawing tools and scripting". Readers here build front ends. They care about how it fits into an app, the download size and the examples.

## Facts you can use

- Try it with no account: https://0xfdx.github.io/lemma-charts/playground/
- Pan, zoom and pinch on desktop and phone.
- 73 drawing tools with a toolbar. Drawings save to JSON.
- Eight built-in indicators. Users can write their own in a script editor: https://0xfdx.github.io/lemma-charts/rhai/
- The app brings the data: an array of candles, single prices, or an object with `load` and `subscribe`.
- Tested examples for React, Next.js, Vue, Svelte, Angular, Web Components and plain HTML: https://github.com/0xfdx/lemma-charts/tree/main/examples
- The one thing every framework needs is clean-up, because making the chart is async.

A code sample is fine to copy, because it is code and not prose:

```js
import { createChart } from 'lemma-charts';

const chart = await createChart(document.querySelector('#chart'));
chart.setData(candles);
chart.addIndicator('rsi');
```

## The trade-off to say plainly

The engine is Rust compiled to WebAssembly. The download is about 570 kB with gzip. Lightweight Charts is about 62 kB. In return a million candles load in about 150 ms on an M1 Pro laptop. For a small chart on a page that must load fast, a smaller library is the better pick. Numbers and method: https://0xfdx.github.io/lemma-charts/benchmarks/

It is a 0.x version. The first release on npm was in December 2026.

## Questions you could ask readers

- Was the quick start clear? Where did you stop?
- Is the download size a deal breaker?
- What does your framework need that the examples do not show?
