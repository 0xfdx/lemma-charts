# Questions that will come, with facts for your answers

**Status: draft.** This file was made with an AI tool. Use it to have the facts ready. On Hacker News and on the Rust forum, write each reply yourself: those places do not allow text that an AI tool wrote or edited. Change anything that is not true on the day. Short, plain answers work best in a thread.

## What is it?

A candlestick chart library for the browser. You give it price candles from your own source. It draws them, lets people pan, zoom and draw on the chart, and shows indicators. The engine is Rust compiled to WebAssembly and draws on the graphics card.

## Why another chart library?

Three things I wanted in one open-source library:

1. Drawing tools that are part of the library, not a paid add-on or a weekend project: 73 of them, with save and load.
2. Indicators that users can read and write themselves, in a small script language, with no build step.
3. An engine that stays smooth with a very long price history.

## How does it compare with Lightweight Charts, ECharts and KLineChart?

There is a [feature table](../COMPARISON.md) with a link to the docs of each library for every cell, and a [benchmark](../benchmarks/README.md) with saved raw numbers.

In short: Lightweight Charts is much smaller to download and is a great fit when you want a simple chart. ECharts is a general chart library with a candlestick type. KLineChart has built-in indicators and drawing shapes too. Lemma Charts is the heaviest download of the four and brings the most built in.

## Is it fast?

It depends on the job, so here is what was measured, on one laptop:

- Loading a long history and showing the first picture: Lemma Charts was ahead.
- Panning and zooming a million candles: Lemma Charts dropped no frames and used the least main-thread time.
- Download size: Lemma Charts is far behind. It ships a WebAssembly engine.

The numbers, the method and the limits are on the [benchmark page](https://0xfdx.github.io/lemma-charts/benchmarks/). Please run it on your machine and tell me if you get something else.

## The download is bigger than other chart libraries. Why?

Yes. A first visit downloads about 570 kB with gzip. Most of that is the WebAssembly file: about 1.5 MB, and about 0.55 MB when the server sends it with gzip. It holds the chart engine and a script engine for indicators. It was three times this size at first. Making it smaller still is on the [roadmap](../../ROADMAP.md). If your page must load fast on a slow phone and needs only a simple chart, a smaller library is the better choice today.

## Why Rust and WebAssembly?

The chart logic is one plain Rust crate with no browser code. That gives two things. The tests are normal native tests, with no browser needed. And the same code that draws in the browser can draw to a file on a server; there is an example that writes an SVG.

## Why WebGPU? Does it work without it?

WebGPU is used when the browser has it. When it does not, the chart uses WebGL2, which every current browser has. The benchmark has rows for both.

## Can I use it with React, Next.js, Vue, Svelte or Angular?

Yes. There is a small, tested example for each, and one for a custom element and for plain HTML. The one thing to get right is clean-up, because making a chart is async. Each example shows it. Angular needs two small steps for the WebAssembly file; the example shows them.

## Is it on npm?

Not yet. Today you install a file from GitHub Pages:

```sh
npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz
```

That file follows the main branch. A registry release with fixed versions is planned.

## Does it connect to exchanges or brokers?

No, and it will not. The library takes candles from your code. It has no network code, no login and no API keys. You write a small data source with two functions, `load` and `subscribe`.

## Can it place orders or run backtests?

No. A signal script can put a mark on a candle, for example where two averages cross. That is all. There are no orders, no positions and no account.

## What is Rhai? Why not JavaScript or Pine Script?

[Rhai](https://rhai.rs/) is a small script language written in Rust. It can be shut in tightly: a script gets the candles and nothing else. It can not reach the network, the page or the clock, and it is stopped after a fixed number of steps. Pine Script belongs to TradingView and is not open. Scripts here look a bit like Pine, but they are not compatible with it.

## Is it ready for production?

It is version 0.1.0. The JavaScript API can still change before 1.0, and the [version rules](../VERSIONING.md) say how changes are announced. Saved drawings will keep loading in newer versions. Try it on something real and tell me what breaks.

## What is the license? Do I have to show a logo?

Apache 2.0. No logo and no link is required. If you pass the library on to others, keep its `LICENSE` and `NOTICE` files with it.

## Does it work on phones?

Yes: drag, pinch and a toolbar that fits a narrow screen. The tests run at a phone size with touch. It has not been measured on real phones yet.

## How do I know the benchmark is fair?

You do not have to trust it. Every trial, the facts about the machine and screenshots of what each library drew are saved in the repository. After each job the tool reads back what the chart holds and checks a screenshot, so a library can not look fast by skipping work. A job that a library has no feature for is marked "not supported", not zero. The page also lists what the numbers can not tell you.

## Did you use AI tools to write it?

*[Answer this yourself, and truthfully. Commits in the history carry co-author lines, so people will see them and ask. Say what you used the tools for and what you checked by hand.]*

## How can I help?

Try the quick start and tell me where it was not clear. Run the benchmark on your hardware. Pick a task with the label "good first issue". Add an indicator script.
