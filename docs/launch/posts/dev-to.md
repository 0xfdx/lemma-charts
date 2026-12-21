# Dev.to article

**Status: an outline with rough text. Not posted.**

> **Write this article yourself.** This file was made with an AI tool. Dev.to allows AI-assisted articles only when the article says so, and says such articles should not promote your own project. A hand-written article is the safe form. Use this file as an outline and a list of facts. See [rules.md](rules.md).

An article works best when it teaches something, also to a reader who never uses the library. So this outline is about the build, not about features. The text under each heading is rough. Write each part again in your own words. Parts in *[brackets]* only you can write.

## Title

```
How I built a browser-based charting engine in Rust
```

Tags: `rust`, `webassembly`, `javascript`, `opensource`

Cover picture: `docs/brand/social-preview.png`

## Text

I built [Lemma Charts](https://github.com/0xfdx/lemma-charts), an open-source candlestick chart library. The engine is Rust and runs in the browser as WebAssembly. This post is about four choices in the design, what each one gave me and what it cost.

You can try the result here, with made-up prices: https://0xfdx.github.io/lemma-charts/playground/

*[Two or three sentences on why you started. What did you need that you could not find?]*

### 1. The engine does not know what a browser is

All chart logic is in one Rust crate: data, zoom and pan, drawing tools, indicators. It has no browser code. Its output for one frame is a plain value, a "scene":

```rust
let mut chart = Chart::new(960.0, 540.0, 1.0);
chart.set_bars(&bars);
chart.add_indicator("sma");

let mut scene = Scene::new();
chart.build(&mut scene);

scene.rects;   // colored rectangles
scene.labels;  // texts with a position
```

What it gave me: tests are normal Rust tests. No browser, no mock. And the same engine can draw to a file. The repository has an example that writes an SVG.

What it cost: every feature needs a thin bridge function for JavaScript. I keep that layer small on purpose.

### 2. Everything is a rectangle

A candle is two rectangles. A grid line is a row of small ones. An indicator line and a trend line are many thin ones. So the graphics side has one job: draw a list of rectangles. It does that with one draw call. WebGPU goes through wgpu. WebGL2 is a small path written by hand. The shader is 55 lines.

Text is the exception. The browser is good at text, so the engine only says where each label goes and the browser writes it on a second canvas on top.

What it gave me: a tiny renderer that works the same with WebGPU and WebGL2.

What it cost: *[What was hard about lines or curves as rectangles? One real detail.]*

### 3. Do not draw what nobody can see

With a million candles on a screen 1,200 pixels wide, most candles are far thinner than a pixel. The engine keeps the raw candles and, above them, levels where neighbors are joined into one. When you zoom out it draws from the level whose candles are still wide enough to see.

Measured on my laptop (M1 Pro, Chrome 159): the first picture of a million candles takes about 150 ms, and panning and zooming over them drops no frames. The method and all raw numbers are on the [benchmark page](https://0xfdx.github.io/lemma-charts/benchmarks/).

### 4. Indicator scripts run once, not once for each candle

I wanted users to write their own indicators without a build step. A script language inside a chart sounds slow. The trick is that a script does not loop over candles. It describes how its lines are made:

```
indicator("My average");
let length = input("Length", 20, 2, 500);
plot(sma(close, length));
```

Running it once gives a short plan: "take the close, take the mean of the last 20". The engine then works the plan out for each candle in Rust. When a new price comes in, only the newest value is worked out again.

The script language is [Rhai](https://rhai.rs/). A script can not reach the network or the page, and it is stopped after a fixed number of steps. You can try the editor here: https://0xfdx.github.io/lemma-charts/rhai/

### What it cost overall

The WebAssembly file is 1.5 MB, or 0.55 MB when the server sends it with gzip. With the JavaScript around it, a first visit downloads about 570 kB. That is about 9 times the size of Lightweight Charts. For a small chart on a page that must load fast, that is the wrong trade. Making it smaller still is on the [roadmap](https://github.com/0xfdx/lemma-charts/blob/main/ROADMAP.md).

*[One thing that surprised you, or one thing you would do in another way next time.]*

### Try it

```sh
npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz
```

```js
import { createChart } from 'lemma-charts';
const chart = await createChart(document.querySelector('#chart'));
chart.setData(candles);
```

The code is under the Apache 2.0 license: https://github.com/0xfdx/lemma-charts

If you try the quick start, tell me where you got stuck. That helps more than anything else.

## Before you post

- Write the article again in your own words. Fill in every part in brackets, or cut it.
- If any AI-written sentence stays in, say so in the article. Dev.to asks for that, for example with the line "This article was created with the help of AI".
- The article must stand on its own. Dev.to does not allow a post that only points at a link.
- Check each number against the benchmark page on the day.
