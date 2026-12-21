# r/rust

**Status: notes only. Not posted.**

> **Do not paste text from this file.** This file was made with an AI tool. The live rules of r/rust could not be read by the tool, and its rules for project posts became stricter in 2026. Open the [rules](https://www.reddit.com/r/rust/about/rules) and the post ["No more code dumps"](https://www.reddit.com/r/rust/comments/1wkmzun/no_more_code_dumps/) first. Third-party copies say that posts which look AI-written are removed. Write the post yourself and use this file only as a list of facts. See [rules.md](rules.md).

## Angle from the launch plan

"Building an interactive financial chart engine with Rust and WebGPU". Readers here want to know how it is built and what was hard. Ask for feedback on the design, not for attention.

## Technical facts you can use

Each one can be checked in the code.

- **Three crates.** `chart-core` holds all chart logic and has two dependencies, `bytemuck` and `rhai`. It has no browser code, so its tests are plain `cargo test`. `chart-render` draws WebGPU with `wgpu` and WebGL2 with a small path written by hand. `chart-web` is a thin `wasm-bindgen` layer.
- **A scene is only rectangles.** For each frame the core builds a `Vec` of colored rectangles and a `Vec` of text labels. Candles, grid dots, indicator lines and drawings all become rectangles. The renderer draws them with one instanced draw call. The shader is 55 lines of WGSL, with a GLSL twin for WebGL2.
- **Text is not drawn on the graphics card.** The browser writes it on a second canvas on top.
- **The engine runs natively.** `cargo run -p lemma-chart-core --example svg_chart` writes a chart as an SVG file.
- **Levels of joined bars.** Above the raw bars, each level joins two bars of the level below. Zoomed out, the chart draws from the lowest level whose bars are wide enough to see.
- **Indicator scripts run once.** A Rhai script does not loop over bars. It gives back a plan, a short list of steps. The plan is worked out bar by bar in Rust, and only the end is worked out again when the newest bar changes.
- **Script limits.** Rhai is built with `no_time`, `no_module` and `no_custom_syntax`. A script is stopped after 200,000 operations.
- **`f64` until the last step.** Positions become `f32` only when they go to the graphics card.

## Numbers you can use

From the saved run named in [`pitch.md`](../pitch.md). Always say the machine and link to the benchmark page.

- First picture of 1,000,000 candles: 150 ms. Lightweight Charts and ECharts: about 1 second.
- Pan and zoom over 1,000,000 candles: no dropped frames, 2.8 ms main-thread time for the slowest 1 in 100 steps.

## Weak spots to name yourself

- The `.wasm` file is 1.5 MB, or 0.55 MB with gzip. The script engine is the biggest part of it, about a third.
- WebAssembly memory does not shrink after a chart is destroyed. A million bars leave about 158 MB in use.
- Candlesticks only. A 0.x version. It is on npm, but the crates are not on crates.io.

## Only you can add

- Why you started it.
- One thing you learned while building or profiling it. A real detail is worth more than any number.

## Help you can ask for

- Advice on making Rhai smaller in a web build.
- A read-only API for candles and indicator values.
- More indicator scripts.

Links: https://0xfdx.github.io/lemma-charts/ and https://github.com/0xfdx/lemma-charts
