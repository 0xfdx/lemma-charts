# Changelog

Changes that a user of the library can notice are listed here, newest first. The layout follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The version numbers follow the rules in [docs/VERSIONING.md](docs/VERSIONING.md).

Version 0.1.0 is the first release on the npm registry. The package file on GitHub Pages is built from the `main` branch, so it can be newer than the newest release.

## Unreleased

Nothing yet.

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
