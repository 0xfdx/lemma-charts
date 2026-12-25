# Roadmap

This page says what Lemma Charts can do today, what comes next and where help is welcome. It is a plan, not a promise. There are no dates. If something here matters to you, open an issue and say why. That moves it up.

## Works today

- Candlestick charts drawn with Rust and WebAssembly on the graphics card. WebGPU is used when the browser has it, WebGL2 when it does not.
- Data from the host app: candle objects, packed number arrays, single prices, or a data source with `load` and `subscribe`.
- Mouse and touch: pan, zoom, pinch, crosshair, keyboard shortcuts for drawings.
- Timeframes: one-minute data can be shown as 5m, 15m, 1h, 4h or 1d without loading it again, or as a length the user adds, like 7m.
- 73 drawing tools in a toolbar. Drawings can go in folders, and can be saved as JSON and loaded again.
- Nine built-in indicators (SMA, EMA, Bollinger Bands, RSI, MACD, Stochastic, ATR, Volume, TPO market profile) and two signal examples.
- Indicator templates: save the indicators on a chart and put them on again.
- Your own indicators and signals in the Rhai script language, with an editor in the chart.
- Plugins and overlays that draw on top of the chart.
- TypeScript types.
- Examples for plain JavaScript, TypeScript, React, Next.js, Vue, Svelte, Angular, Web Components and native Rust.
- A [benchmark](docs/benchmarks/README.md) that anyone can run again.
- A package on the npm registry with fixed version numbers: `npm install lemma-charts`.

## Next

These are the next things to work on. Each one comes from a gap that was measured or seen.

| What | Why | Size |
| --- | --- | --- |
| A still smaller WebAssembly file | The file is 1.5 MB (0.55 MB when sent with gzip). That is a third of what it was, but the other libraries in the benchmark still send less. The script engine is now the biggest part. See the start-up numbers in the benchmark. | Medium |
| Less memory while a big history loads | Loading 1,000,000 candles leaves about 158 MB of WebAssembly memory in use, about three times what the candles need. The memory is not given back after the chart is destroyed. | Medium |
| Read candles and indicator values from code | A host can not ask the chart for the candle at an index or for the values of an indicator line. The benchmark had to use a work-around. | Medium |
| Keyboard pan and zoom | Arrow keys move a selected drawing but do not move the chart. People who do not use a mouse need this. | Small |
| Full types for `indicators()` and for the `chartalert` event | The type file lists fewer fields than the chart returns, and the event has no type. | Small |

## Later

Ideas that fit the library but have no plan yet:

- A price scale in log steps and in percent.
- Line, area and Heikin-Ashi views of the same candles.
- Times shown in a time zone that the host picks. Today all times are shown in UTC.
- Text in other languages for the toolbar and the hints.
- A light theme that ships with the library, next to the colors a host can set today.
- More built-in indicators. Each one is a short Rhai script.
- A way to share a script by a short id, with a clear question to the user before it runs.

## Not planned

The host app owns these, and they stay out of the library:

- Connections to exchanges, brokers or data vendors.
- Logins, accounts and API keys.
- Placing orders, managing positions and backtests of trading results. Signal scripts only put marks on the chart.

## Where to help

- Pick an issue with the label `good first issue` or `help wanted`.
- Add an indicator script in `crates/chart-core/src/indicators/scripts`.
- Add or improve an example in `examples/`.
- Run the benchmark on your machine and share the result folder.
- Tell us where the quick start was not clear.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before you start.
