# Rust community forums

**Status: notes only. Not posted.**

> **Do not paste text from this file.** This file was made with an AI tool. The Rust users forum treats pasted chatbot text as spam, and This Week in Rust does not take articles written by an AI tool. Write the post yourself. Use this file only as a list of facts. See [rules.md](rules.md).

## Where

- **Rust users forum**, category "announcements". It is muted for everyone by default since September 2026, so few people will see a post there. Post once. Do not post the same thing in two topics.
- **This Week in Rust** no longer takes project news by pull request. It takes it from r/rust. A hand-written article about how the engine is built can be sent by pull request to another part of the newsletter.

## Angle from the launch plan

"Technical deep dive, profiling lessons and specific contributor invitations."

## Facts for the layout

| Crate | Job | Depends on |
| --- | --- | --- |
| `lemma-chart-core` | Data, view, gestures, drawing tools, indicators. Builds a `Scene` for each frame. | `bytemuck`, `rhai` |
| `lemma-chart-render` | Draws a `Scene` on a `wgpu` surface. | `wgpu`, core |
| `lemma-chart-web` | `wasm-bindgen` exports and text drawing on a 2D canvas. | `wasm-bindgen`, `web-sys`, the two above |

- The core has no browser types. `cargo run -p lemma-chart-core --example svg_chart` runs it natively.
- It is not on crates.io. The Rust API is not stable.

## Technical facts

- A scene is a `Vec<Rect>` (`#[repr(C)]`, `Pod`) and a `Vec<Label>`. The rectangles are drawn as instances with one draw call. The WGSL is 55 lines. WebGL2 comes from the `webgl` feature of wgpu.
- Prices and times stay `f64`. They become `f32` pixel positions only at the graphics card.
- Above the raw bars, each level joins two bars of the level below. The chart draws from the lowest level whose bars are wide enough.
- An indicator script runs once and gives a plan of steps (`Mean`, `Ema`, `Highest` and so on). The plan is worked out bar by bar in Rust. Only the end is worked out again when the newest bar changes.
- Rhai is built with `no_time`, `no_module` and `no_custom_syntax`, with a limit of 200,000 operations.

## Measured facts

One laptop (M1 Pro), Chrome 159, middle of five trials. Link: https://github.com/0xfdx/lemma-charts/tree/main/docs/benchmarks

- First picture of 1,000,000 candles: 150 ms.
- Pan and zoom over 1,000,000 candles: no dropped frames, 3.4 ms main-thread time for the slowest 1 in 100 steps.
- WebAssembly memory after loading 1,000,000 candles: about 158 MB. It does not shrink after the chart is destroyed.

## Only you can add

Profiling lessons. What was slow at first, how you found it and what fixed it. Only real findings.

## Help you can ask for

1. **Binary size.** The `.wasm` file is 4.6 MB (1.6 MB with gzip), built with `opt-level = 3`, LTO and one codegen unit. What takes the space has not been measured yet.
2. **Memory while loading.** Loading a big history makes temporary copies. Loading in pieces would lower the highest size.
3. **A second look at the script limits** from someone who knows Rhai well.
