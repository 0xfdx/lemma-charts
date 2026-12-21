# Benchmarks

This page says how Lemma Charts was measured next to two other chart libraries, what came out and what the numbers can not tell you. Every number here comes from a saved run that you can open and repeat.

- **Tool:** [`benchmarks/`](../../benchmarks/README.md)
- **Saved runs:** [`docs/benchmarks/results/`](results/)
- **Charts of the newest run:** the [benchmark page](https://0xfdx.github.io/lemma-charts/benchmarks/) of the website

<!-- results:start -->
## Results of the newest saved run

**Run:** [`2026-12-21-apple-m1-pro`](results/2026-12-21-apple-m1-pro/) · 2026-12-21 · commit `2f1beb05751a`

| | |
| --- | --- |
| Computer | Apple M1 Pro, 10 cores, 16 GB, macOS 27.2.1, on Battery Power |
| Browser | Chrome 159.0.8154.110, headless |
| Graphics | ANGLE (Apple, ANGLE Metal Renderer: Apple M1 Pro, Unspecified Version), WebGPU available |
| Screen | 1200 by 600 CSS pixels, 1 real pixel for each CSS pixel, a frame every 16.67 ms |
| Versions | lightweight-charts 5.4.0, echarts 6.1.0, Node v20.19.3, rustc 1.100.0 |
| Lemma Charts build | `release: opt-level z, lto true, codegen-units 1, lemma-chart-core opt-level 3, lemma-chart-render opt-level 3, lemma-chart-web opt-level 3`, WebAssembly file 1,551,271 bytes |
| Trials | 5 for each setup, seed 1, a new browser for every trial, 30.6 minutes in all |

Each cell is the middle value of the trials. Lower is better unless the column says otherwise. "–" means there is no number. All raw numbers are in [`raw.json`](results/2026-12-21-apple-m1-pro/raw.json) and [`summary.csv`](results/2026-12-21-apple-m1-pro/summary.csv).

### First picture

Milliseconds from handing over the data to the picture on screen.

| Setup | 10,000 candles, newest 200 | 10,000, all bars | 100,000 candles, newest 200 | 100,000, all bars | 1,000,000 candles, newest 200 | 1,000,000, all bars |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | 34 | 34 | 33 | 33 | 150 | 145 |
| Lemma Charts (WebGL2) | – | – | – | – | 149 | 150 |
| Lemma Charts (packed input) | 33 | 33 | 33 | 33 | 84 | 84 |
| Lightweight Charts | 40 | 41[^1] | 117 | 115[^2] | 1,095 | 1,061[^2] |
| Lightweight Charts (dense) | – | 41 | – | 110 | – | 1,026 |
| Lightweight Charts (dense, precomputed) | – | – | – | – | – | 979 |
| Apache ECharts | 51 | 101 | 133 | 683 | 1,017 | 6,500 |

### Pan and zoom

1,000,000 candles, a fixed path of 12 seconds. A frame has 16.67 ms.

| Setup | Frames a second (higher is better) | Dropped frames | Main-thread ms for a step, middle | 95 of 100 under | 99 of 100 under | Slowest | Unfinished frames | Showed all bars |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | 60.0 | 0 | 1.6 | 1.9 | 2.8 | 4.7 | 0 | yes |
| Lemma Charts (WebGL2) | 60.0 | 0 | 1.4 | 1.9 | 2.8 | 3.9 | 0 | yes |
| Lightweight Charts | 60.0 | 0 | 2.4 | 6.0 | 6.3 | 17 | 0 | no[^3] |
| Lightweight Charts (dense) | 55.0 | 60 | 2.9 | 8.9 | 51 | 394 | 0 | yes |
| Lightweight Charts (dense, precomputed) | 56.7 | 40 | 2.9 | 8.6 | 40 | 268 | 0 | yes |
| Apache ECharts | 60.0 | 0 | 6.7 | 9.4 | 15 | 16 | 365 | yes |

The same path with two real pixels for each CSS pixel, as on most laptops and phones:

| Setup | Frames a second (higher is better) | Dropped frames | Main-thread ms for a step, middle | 95 of 100 under | 99 of 100 under | Slowest | Unfinished frames | Showed all bars |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | 60.0 | 0 | 1.6 | 1.9 | 3.3 | 5.4 | 0 | yes |
| Lightweight Charts (dense) | 55.3 | 57 | 3.4 | 9.0 | 49 | 355 | 0 | yes |
| Apache ECharts | 60.0 | 0 | 6.7 | 9.5 | 14 | 17 | 365 | yes |

### Live updates

100,000 candles loaded, then single prices for 10 seconds.

| Setup | Prices a second sent | Prices a second that went in (higher is better) | Missed | Age of the newest price when a frame is shown, ms | 95 of 100 under | Frames a second (higher is better) | Long tasks (over 50 ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | 100 | 100.1 | 0 | 6.6 | 13 | 60.0 | 0 |
| Lightweight Charts | 100 | 99.9 | 1 | 25 | 36 | 50.1 | 14 |
| Apache ECharts | 100 | 99.4 | 5 | 63 | 82 | 23.2 | 136 |
| Lemma Charts | 1,000 | 999.6 | 2 | 2.6 | 4.8 | 60.0 | 0 |
| Lightweight Charts | 1,000 | 388.0 | 6,112 | 3,137 | 5,850 | 31.6 | 0 |
| Apache ECharts | 1,000 | 993.9 | 18 | 61 | 77 | 23.4 | 140 |

Lemma Charts builds candles from single prices itself. For the other two, host code written for this benchmark builds the candle.

### Indicators

100,000 candles. Main-thread milliseconds: the call plus the work in the frame that draws the result.

| Setup | Indicator | Who does the math | Add it | One new candle, middle | One new candle, 95 of 100 under |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | EMA | the library | 21 | 1.8 | 2.1 |
| Lightweight Charts | EMA | host code of this benchmark | 76 | 42 | 76 |
| Apache ECharts | EMA | host code of this benchmark | 121 | 128 | 141 |
| Lemma Charts | RSI | the library | 33 | 1.8 | 2.2 |
| Lightweight Charts | RSI | host code of this benchmark | 76 | 42 | 77 |
| Apache ECharts | RSI | host code of this benchmark | 122 | 122 | 146 |
| Lemma Charts | SMA | the library | 21 | 1.8 | 2.1 |
| Lightweight Charts | SMA | host code of this benchmark | 83 | 42 | 76 |
| Apache ECharts | SMA | host code of this benchmark | 125 | 129 | 145 |

### Drawings

1,000 trend lines on screen. Main-thread milliseconds.

| Setup | What is drawn | Add all | Draw again | Pan: frames a second (higher is better) | Pan: ms for a step | Select one with a click |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | drawings the user can select and move | 19 | 9.3 | 60.0 | 8.8 | 9.0 |
| Lightweight Charts | no built-in drawing objects | not supported | – | – | – | – |
| Apache ECharts | fixed mark lines | 88 | 14 | 60.0 | 14 | not supported |

### Memory

Megabytes. "Growth" is the size with the chart filled minus the size before. The columns overlap, so do not add them up.

| Setup | Candles | JavaScript heap growth | WebAssembly memory | Page processes growth | Highest page processes growth while loading | Graphics process growth | JavaScript heap after destroy, growth | Page processes after destroy, growth |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | 100,000 | 0.8 | 16.9 | 52.3 | 52.3 | 7.4 | 1.5 | 54.9 |
| Lemma Charts (packed input) | 100,000 | 0.8 | 16.9 | 48.6 | 48.6 | 7.6 | 1.5 | 44.9 |
| Lightweight Charts | 100,000 | 53.7 | – | 90.8 | 143.1 | 1.5 | 1.6 | 23.5 |
| Apache ECharts | 100,000 | 41.5 | – | 70.6 | 88.7 | 0.5 | 1.8 | 32.8 |
| Lemma Charts | 1,000,000 | 0.8 | 157.7 | 200.1 | 397.9 | 0.7 | 1.5 | 151.9 |
| Lemma Charts (packed input) | 1,000,000 | 0.8 | 157.7 | 188.1 | 188.5 | 7.6 | 1.5 | 190.7 |
| Lightweight Charts | 1,000,000 | 525.2 | – | 561.2 | 687.5 | -15.5 | 1.6 | 23.0 |
| Apache ECharts | 1,000,000 | 393.8 | – | 400.2 | 588.2 | -14.3 | 1.8 | 6.8 |

A small minus number is noise: the browser gave some memory back while the test ran.

### Start-up

One page that loads the library and draws 1,000 candles. The server is on the same machine, so the times hold no real network.

| Setup | Cache | Bytes over the network (gzip) | Size unpacked | Files | Library loaded, ms | Chart made, ms | First picture, ms | Compile the WebAssembly file, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Lemma Charts | empty | 568 kB | 1,656 kB | 4 | 37 | 55 | 74 | 1.9 |
| Lightweight Charts | empty | 62 kB | 195 kB | 1 | 24 | 28 | 68 | – |
| Apache ECharts | empty | 362 kB | 1,095 kB | 1 | 56 | 58 | 104 | – |
| Lemma Charts | filled | 0 kB | 1,656 kB | 4 | 21 | 45 | 66 | 2.0 |
| Lightweight Charts | filled | 0 kB | 195 kB | 1 | 25 | 29 | 68 | – |
| Apache ECharts | filled | 0 kB | 1,095 kB | 1 | 63 | 64 | 105 | – |

The times count from the start of the page load.

### Checks of this run

- 71 setups, 355 trials.
- No setup failed or ran out of time.
- Every chart held the data it was sent and drew candles in both colors.
- Lightweight Charts has no feature for the drawings job.

[^1]: Asked to show all bars. The library showed 2,287 bars. The time is for that smaller picture.
[^2]: Asked to show all bars. The library showed 2,279 bars. The time is for that smaller picture.
[^3]: The path asks for all 1,000,000 bars on screen at its widest. The library showed 2,279 bars.
<!-- results:end -->

## Run it yourself

```sh
git clone https://github.com/0xfdx/lemma-charts.git
cd lemma-charts
rustup target add wasm32-unknown-unknown   # once, to build the library
npm ci && npm run build
npm ci --prefix benchmarks
node benchmarks/run.mjs
```

The run takes about 50 minutes. It writes a new folder under `docs/benchmarks/results/` with the raw numbers. Then make the tables on this page and the file for the website again:

```sh
node benchmarks/report.mjs docs/benchmarks/results/<your folder>
```

`node benchmarks/run.mjs --quick` is a short run with small data, for a first look.

## What is compared

| Library | Version | How it draws | Setup |
| --- | --- | --- | --- |
| Lemma Charts | this repository, at the commit in `env.json` | On the graphics card: WebGPU, or WebGL2 | Public API from `index.js`, built-in toolbar off |
| [Lightweight Charts](https://github.com/tradingview/lightweight-charts) | 5.4.0 | Canvas 2D | Standalone production build from npm |
| [Apache ECharts](https://github.com/apache/echarts) | 6.1.0 | Canvas 2D | Full minified build from npm, set up like the official [large candlestick example](https://echarts.apache.org/examples/en/editor.html?c=candlestick-large) |

Each library is used the way its own documentation shows. The code that talks to each one is short: see [`benchmarks/adapters/`](../../benchmarks/adapters/).

Some rows have a second setup of the same library:

- **Lemma Charts, packed input.** The same candles as one `Float64Array` in place of one object for each candle.
- **Lemma Charts, WebGL2.** WebGPU switched off with `forceWebGL`.
- **Lightweight Charts, dense.** With its default settings the library stops zooming out at two bars for each pixel, so it can not show all bars of a big data set at once. The "dense" setup lifts that limit (`minBarSpacing`) and turns on the library's own joining of thin bars (`enableConflation`). "Dense, precomputed" also sets `precomputeConflationOnInit`.

## How it is kept fair

1. **Same data.** All candles come from one seeded maker, [`benchmarks/lib/data.js`](../../benchmarks/lib/data.js). The fingerprint of the data is saved with every trial. Making the data is not timed.
2. **Same view.** Each chart is 1200 by 600 CSS pixels with the same colors. Each job asks every library to show the same bars. The view that the library really showed is saved. If a library can not show the bars it was asked for, the row says so.
3. **Each library gets its own input form.** Lightweight Charts takes objects with a time in seconds. ECharts takes rows. Lemma Charts takes objects or a packed array. Changing the shared data into that form is not timed, and its time is saved apart (`prepareMs`).
4. **Checks after each job.** The tool reads back how many candles the chart holds and the newest candle, and compares them with what it sent. It takes a screenshot and counts pixels in the two candle colors. A chart that drew nothing, or that holds the wrong data, is marked.
5. **No zero for "can not do".** A job that a library has no feature for is saved as `unsupported`. A job that does not end is saved as `timeout`. Neither is written as a number.
6. **A new browser for every trial.** No trial can warm up the next one. The trials go round by round: every setup once, then every setup again. So a slow minute of the computer does not hit one library only.
7. **Middle values.** Each setup runs five times. The tables show the middle value (the median). The summary files also hold the lowest and the highest.

## The jobs

### First picture

The chart is made and empty. Then the data is handed over. The clock runs from that call to the start of the frame after the one in which the library drew. By then the picture has been handed to the screen.

Sizes: 10,000, 100,000 and 1,000,000 candles. Two views: the newest 200 bars, and all bars at once.

ECharts draws big data in pieces over several frames. For ECharts the clock runs until its `finished` event, so the time is for the full picture.

### Pan and zoom

One million candles are loaded. Then the view follows a fixed path for 12 seconds: slide a window of 300 bars, zoom out until all bars are on screen, slide a wide window, zoom back in. The path is in [`benchmarks/lib/trace.js`](../../benchmarks/lib/trace.js). The view is set through the API of each library once in each frame.

What is saved:

- **Frames a second** and **dropped frames**, from the times between frames.
- **Main-thread time for each step**: the call that moves the view, plus the work in the frame that draws it. This shows how much of the 16.7 ms of a 60 Hz frame is used.
- **Time from the call to the end of the frame that drew it.**
- **Unfinished frames**: frames that were shown while the library still had pieces to draw. Only ECharts reports this, because only ECharts draws in pieces.

### Live updates

100,000 candles are loaded. Then single price updates come in at 100 or 1,000 a second for 10 seconds. A new candle starts once a second.

Lemma Charts builds candles from single prices itself (`chart.tick`). The other two take whole candles only, so a small piece of host code builds the candle and calls `series.update` (Lightweight Charts) or `setOption` (ECharts). For ECharts the host code calls `setOption` once in each frame, not once for each price. That is what a careful app would do.

What is saved: how many updates went in, how many were late or missed, the time of each call, how old the newest price is when a frame is shown, frames a second and long tasks.

### Indicators

100,000 candles are loaded. Then SMA 20, EMA 20 or RSI 14 is added, and after that 30 new candles come in one by one.

Lemma Charts has these indicators built in. The other two do not, so the tool uses plain JavaScript for the math ([`benchmarks/lib/indicators.js`](../../benchmarks/lib/indicators.js)) and gives the result to the library as a line. For each new candle that code updates the newest value only. The rows for those two libraries measure **this host code plus the drawing of the line**, not a feature of the library.

The value that each chart shows for the newest candle is compared with the same math done apart.

### Drawings

100,000 candles are loaded and 2,000 are on screen. Then 1,000 trend lines are added in one go.

- Lemma Charts: through `restoreDrawings`, as real drawings that the user can select and move.
- ECharts: as `markLine` items. These are fixed lines. The user can not select or move them, so there is no selection time.
- Lightweight Charts: no built-in drawing objects, so the row is `unsupported`. A host can write its own with the plugin API.

What is saved: time to add them, time to draw them again, frames while panning, and for Lemma Charts the time of a real mouse click that selects a line.

### Memory

For 100,000 and 1,000,000 candles: memory is read after the library is loaded, after the chart is filled and has settled, and after the chart is destroyed. The page drops its own copy of the data after it handed it over, as an app would.

Four numbers are saved apart and **never added up**, because some of them contain the others:

- **JavaScript heap** in use, after a forced clean-up.
- **WebAssembly memory** (Lemma Charts only). This memory can grow but it never gets smaller, also after the chart is destroyed. A new chart uses it again.
- **Memory of the page processes** (resident size from `ps`). It contains the two numbers above.
- **Memory of the graphics process** of the browser.

The highest size of the page processes while the data went in is saved too.

### Start-up

A page loads one library and draws 1,000 candles. First in a new browser with an empty cache, then again with the cache filled.

What is saved: the bytes that came over the network for the library files (the test server uses gzip, like GitHub Pages), their size after unpacking, and the times until the library is loaded, the chart is made and the first picture is there. For Lemma Charts the time to compile the WebAssembly file is measured apart.

The test server is on the same machine. **The times do not contain a real network.** On a real connection the bytes decide: more bytes take longer.

## What these numbers can not tell you

- **One machine.** The saved run is from one laptop. Other chips, graphics cards, browsers and screen sizes give other numbers. Run the tool on the hardware you care about.
- **A headless browser at 60 frames a second.** Chrome ran without a window, with the real graphics card. A screen with 120 Hz gives each frame half the time.
- **Main-thread time only.** The tool times work on the main thread. Work in the graphics process of the browser is not timed. It shows up only when it makes frames late.
- **The view is moved by code.** Pan and zoom go through the API of each library, not through real mouse or touch events. The delay of an input device is not in the numbers. Only the click that selects a drawing is a real input.
- **Indicators and drawings are not like for like.** Only Lemma Charts has them built in. For the other libraries the tool measures host code or a nearest feature, and says so in each row.
- **ECharts draws in pieces.** Its frame times during pan and zoom are for one piece. Look at "unfinished frames" and at the first-picture time for all bars next to them.
- **Default settings.** Each library has options that can make it faster or slower. Apart from the setups named above, defaults were used.
- **Memory is rough.** Process memory from `ps` contains shared pages and depends on when the browser gives memory back.
- **No test of real phones, Firefox or Safari.**
- **Start-up times are local.** See the note above.

## Rules for using these numbers

- Say the machine, the browser, the versions and the date with every number. They are in `env.json`.
- Do not say "faster" without the job and the size. Lemma Charts is ahead in some jobs and behind in others.
- When the code of a library changes, run again before you repeat a number.
