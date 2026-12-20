# Working on Lemma Charts

This repository contains a standalone, browser-based candlestick chart library. Read [README.md](README.md) for the public API and [CONTRIBUTING.md](CONTRIBUTING.md) for the local checks. Check Git status before editing and preserve changes outside your task.

## Keep the chart independent

- The host application owns symbols, data access, credentials, persistence and trading. Keep provider protocols, login flows, order execution and backtesting out of the library. Use generated data in tests and examples.
- Accept historical OHLCV candles, ticks and host-defined sources. Keep timestamps in UTC Unix milliseconds. Validate batches before replacing data. Preserve the visible candles when prepending history.
- A source can finish loading after the user changes feeds. Ignore stale snapshots and updates. Abort requests and unsubscribe when switching sources or destroying a chart.
- Keep independent chart instances isolated. Release listeners, observers, animation frames, plugins and WASM resources when the chart is destroyed.

## Choose the right layer

- Prefer Rust for chart behavior. Use `crates/chart-core` for series, aggregation, viewport math, gestures, drawing geometry, indicators and scene generation. Keep it usable in native tests without browser APIs.
- Put GPU work and WGSL shaders in `crates/chart-render`. Preserve WebGPU and WebGL2 support. Keep GPU coordinates in physical pixels.
- Use `crates/chart-web` for wasm-bindgen exports, the canvas bridge and browser text rendering. Expose narrow operations instead of duplicating chart calculations in JavaScript.
- Use `index.js` for DOM input, sizing, scheduling, data adapters and plugins. The public coordinate API uses CSS pixels. Apply device pixel ratio once at the boundary.
- For an indicator expressible in Rhai, follow the scripts in `crates/chart-core/src/indicators/scripts`. Keep custom scripts independent of host credentials and network access.
- When changing a public method, update `index.d.ts`, the README and relevant tests together. Preserve saved drawing JSON compatibility or document an explicit migration.

## Build and verify

Use stable Rust, Node.js 20 or newer, npm and Chrome or Chromium. Set `CHROME` to the executable path if needed.

```sh
rustup target add wasm32-unknown-unknown
npm ci
cargo fmt --all --check
cargo test --locked --workspace
npm run build
node tests/chart.mjs
npm run site
```

The rustup command installs the browser WebAssembly target once per toolchain. Rebuild after Rust edits before running browser tests. After a build, `npm test` runs both native and browser tests. For documentation-only changes, check links, commands and the relevant rendered content.

- Add focused Rust tests for changes to chart math and state. Cover empty inputs, updates at the last timestamp and out-of-order data where relevant.
- For browser behavior, test desktop and touch interaction, resizing and high pixel density. Use `npm run dev` for the local playground. Open `/?webgl` to force WebGL2.
- For visible changes, run `node tools/screenshots.mjs` after building, review the four images in `docs/` and commit only intentional changes. Keep the gallery based on actual renders.
- Keep playground imports relative so the demo works under a GitHub Pages subpath. The site build validates the npm archive and assembles `dist/`. Do not edit or commit generated `pkg/`, `dist/`, `target/`, `node_modules/` or tarballs.

## Git and deployment

- For maintainer work in `0xfdx/lemma-charts`, verify the repository-local author, committer and authenticated push identity are `0xfdx`. Never fall back to another account or change global Git settings. External contributors use their own identities and forks.
- Stage only intended files and run `git diff --cached --check`. Never commit credentials or local account settings.
- The [workflow](.github/workflows/ci.yml) verifies pull requests and deploys passing main builds to GitHub Pages. Keep pull requests read-only, grant deployment permissions only to the deploy job and use standard GitHub-hosted runners.
- The downloadable package is served from Pages. Keep npm and Cargo registry publishing disabled unless the maintainer explicitly requests a release.
