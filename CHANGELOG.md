# Changelog

Changes that a user of the library can notice are listed here, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The version numbers follow the rules in [docs/VERSIONING.md](docs/VERSIONING.md).

The package is on the npm registry since version 0.1.0. The package file on GitHub Pages is built from the `main` branch, so it can be newer than the newest release.

## Unreleased

### Added

- With the chart focused and no drawing selected, use the left and right arrows to pan, `+`, `=` and `-` to zoom, and Home to return to the newest candles.
- Timeframes of your own. The toolbar has a **+** button next to the timeframes, for a length like 7 minutes or 2 hours. Code can call `addTimeframe(ms)` and `removeTimeframe(ms)`. The chart fires `timeframeschange` with the new list.
- Indicator templates. `saveIndicators()` gives the indicators on the chart as JSON text, and `restoreIndicators(json, { add })` puts them on again: all of them, or none. The **Indicators** window has a **Templates** part to save, replace, add and delete them by name. Pass saved ones in the new `indicatorTemplates` option. The toolbar fires `indicatortemplateschange` when the user saves or deletes one.
- Drawing folders. In the list of drawings, people can put drawings in folders, and folders in folders. A folder can be hidden, locked, renamed and folded shut. Folders are saved with the drawings.
- A TPO market profile indicator, `tpo`. It draws one profile for each UTC day, with the price visited most and the value area. Scripts can draw one too with `time_profile(minutes, rows, area)`.

### Changed

- A candle length that does not fit into a day evenly, like 7 minutes, now starts again at each UTC midnight. Lengths that fit, like 5 minutes or 1 hour, are joined as before.
- `timeframes` can now change after the chart is made.
- When the timeframe buttons do not fit in the toolbar, the timeframe menu takes their place. Before, the buttons pushed **Indicators** and **Scripts** out of view.
- The list of drawings shows small picture buttons to hide, lock, move to a folder and delete. Before, these were words.
- A drawings file with folders can not be read by version 0.2.1 and older. Files without folders are the same as before.

## 0.2.1 - 2026-12-21

### Fixed

- The WebAssembly file no longer holds folder names of the machine that built it.

## 0.2.0 - 2026-12-21

A new look. Your code does not need a change.

### Changed

- The built-in toolbar has a new look in the colors of the chart: violet for what you press and for what is picked. The timeframes sit in one group. Auto scroll and chart shift are two picture buttons with a tip. The lists and the settings open in a rounded window.
- The toolbar button for your own scripts is now named **Scripts**. Before, it was named **Rhai**.
- The toolbar is 48 pixels high. Before, it was 40.
- On WebGL2, see-through fills are now mixed the same way as on WebGPU. Fills of drawings like Fibonacci bands and channels are lighter on WebGL2 than before. Both ways of drawing now give the same picture.
- Volume bars and histogram bars are lighter, so the candles stand out more.
- The toolbar asks for the font Plus Jakarta Sans by name, and the chart asks for JetBrains Mono, as before. The library does not load a font. A page that has these fonts shows them. Any other page gets the fonts of the system.
- The chart draws its text again when the page has finished loading a font.
- The playground, the website and the examples have the same new look. There is a new logo.

## 0.1.0 - 2026-12-21

The first release on the npm registry: `npm install lemma-charts`.

### Added

- Candlestick charts drawn with WebGPU, with WebGL2 when WebGPU is missing.
- `createChart` with candles as objects or as a packed `Float64Array`, `setData`, `prepend`, `update`, `tick` and `setSource`.
- Pan, zoom and pinch with mouse and touch.
- Timeframe switching from the loaded bars, auto scroll, chart shift and scroll markers.
- 73 drawing tools with a toolbar, undo and redo, and save and load as JSON.
- Built-in indicators: SMA, EMA, Bollinger Bands, RSI, MACD, Stochastic, ATR and Volume.
- Rhai scripts for custom indicators and signal marks, with two signal examples.
- Plugins, overlays and theme colors.
- TypeScript types.
- A benchmark tool in `benchmarks/` that compares Lemma Charts with Lightweight Charts and Apache ECharts on the same made-up data, with saved raw results.
- Runnable examples for plain JavaScript, TypeScript, React, Next.js, Vue, Svelte, Angular, Web Components and native Rust.
- A static website with documentation, an API reference, lists of indicators and drawing tools, and a page to try Rhai scripts.
- A logo, a favicon and a preview picture for links.
- Issue forms, a pull request checklist, a security policy, a roadmap and release rules.
- A dry-run release workflow that builds the package once, tests that exact file and writes release notes. It does not publish.

### Changed since the first builds on GitHub Pages

Before this release the package was only a file on GitHub Pages that followed `main`. If you used that file, these things are different now:

- The license is now Apache 2.0. Before, it was MIT. Builds you got from GitHub Pages before this change stay under the MIT license they came with.
- The WebAssembly file is a third of its old size: 1.5 MB, down from 4.6 MB. With gzip it is 0.55 MB, down from 1.6 MB. The chart draws the same picture as before, on WebGPU and on WebGL2.
- The local playground now opens at `/playground/`. The home page of the website is at `/`.
- The README starts with a short example and moves the build steps for contributors lower down.

### Fixed

- A script that uses itself, or two scripts that use each other, is now refused with a message. Before, such a script was saved and its indicator dropped off the chart.
