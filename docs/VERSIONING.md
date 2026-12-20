# Version rules

Lemma Charts uses three-part version numbers, like `0.4.2`. The parts are **major**, **minor** and **patch**. This follows [Semantic Versioning](https://semver.org/).

## What the numbers mean

| You see | It means |
| --- | --- |
| The patch number goes up: `0.4.2` to `0.4.3` | Bug fixes only. Your code keeps working. |
| The minor number goes up: `0.4.3` to `0.5.0` | New features. Before version 1.0 this can also break your code. The changelog says so under **Breaking**. |
| The major number goes up: `1.6.0` to `2.0.0` | From version 1.0 on, only a major version may break your code. |

So before 1.0, pin the minor version, for example `~0.4.0`. From 1.0 on, `^1.0.0` is safe.

## What counts as the public API

A change to one of these in a way that breaks existing code is a breaking change:

1. Everything that `index.js` exports, as written in [`index.d.ts`](../index.d.ts): `createChart`, the options, and every method and field of the chart object.
2. The import paths `lemma-charts` and `lemma-charts/wasm`.
3. The `chartalert` event on the chart element.
4. The JSON text from `saveDrawings()`.
5. The functions that a Rhai script can call, and the names of the built-in indicators (`sma`, `ema`, `bollinger`, `rsi`, `macd`, `stochastic`, `atr`, `volume`, `ma_cross`, `breakout`).

These are **not** public. They can change in any version:

- The files in `pkg/` and the methods of the WebAssembly object. Use the chart object from `createChart` instead.
- The Rust crates. They are not published.
- The HTML and the ids inside the built-in toolbar.
- The exact pixels of a drawn chart.

## Saved drawings

People keep saved drawings for a long time, so the rule is strict:

- A newer version of the library always reads the files of older versions.
- The file has a `version` number. It goes up when the layout changes.
- If a change ever makes old files unreadable, it is a breaking change. The changelog must then give the steps to move old files to the new layout.

## How a breaking change is announced

1. The changelog has a **Breaking** part for that version. It says what changed and what to write instead.
2. Where it can be done, the old way keeps working for one minor version and prints a warning in the browser console.
3. The release notes repeat the steps.
