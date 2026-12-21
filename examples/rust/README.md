# Lemma Charts from Rust

The engine of Lemma Charts is a plain Rust crate, `crates/chart-core`. It has no browser code. This page shows how to use it natively and how it becomes the WebAssembly file that the JavaScript package ships.

## Run the native example

```sh
cargo run -p lemma-chart-core --example svg_chart
```

The example is [`crates/chart-core/examples/svg_chart.rs`](../../crates/chart-core/examples/svg_chart.rs). It:

1. makes a chart of 960 by 540 pixels,
2. loads 2,000 made-up candles,
3. adds a moving average and an RSI by name,
4. adds a trend line between two points in time and price,
5. applies a live update and one single price,
6. builds the scene for one frame and writes it to `target/lemma-chart.svg`.

Open the SVG file in a browser to see the chart.

![The chart that the native example writes](svg-chart.png)

## The idea: a scene, not pixels

`chart-core` does not draw. It turns data, the view and the settings into a `Scene`:

```rust
let mut chart = Chart::new(960.0, 540.0, 1.0); // width, height, pixels for each layout pixel
chart.set_bars(&bars);
chart.add_indicator("sma");

let mut scene = Scene::new();
chart.tick(0.0);        // let time-based things move on
chart.build(&mut scene);

scene.rects;            // colored rectangles, in pixels
scene.labels;           // texts with a position and a kind
```

Whoever holds the scene decides how to put it on screen. The example writes SVG. In the browser, `chart-render` sends the rectangles to the graphics card, and `chart-web` writes the labels on a canvas.

Because the engine has no browser code, its tests are normal Rust tests:

```sh
cargo test -p lemma-chart-core
```

## From Rust to the browser

| Crate | Job |
| --- | --- |
| `crates/chart-core` | The engine. Plain Rust. |
| `crates/chart-render` | Draws a scene on the graphics card: WebGPU with `wgpu`, or WebGL2 with a small path written by hand. |
| `crates/chart-web` | Makes the engine callable from JavaScript with `wasm-bindgen`. |

Build the WebAssembly file and its JavaScript glue:

```sh
rustup target add wasm32-unknown-unknown   # once: lets Rust build for the browser
npm ci
npm run build
```

`npm run build` runs `wasm-pack build crates/chart-web --target web --release`. The result is the `pkg/` folder: `lemma_charts_bg.wasm` and `lemma_charts.js`. The file `index.js` in the repository root wraps that in the public JavaScript API.

To add a function that JavaScript can call:

1. Write the logic in `chart-core`, with a test.
2. Add a thin method to `CandleChart` in [`crates/chart-web/src/lib.rs`](../../crates/chart-web/src/lib.rs). `#[wasm_bindgen]` makes it visible to JavaScript.
3. Call it from `index.js`, add its type to `index.d.ts` and describe it in the docs.

## Not on crates.io

The crates are not published. To try the engine in your own Rust project, point at the repository:

```toml
[dependencies]
lemma-chart-core = { git = "https://github.com/0xfdx/lemma-charts" }
```

The Rust API is not stable yet and can change in any version. The stable API is the JavaScript one.
