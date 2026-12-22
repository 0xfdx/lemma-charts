# Working on Lemma Charts

This repository contains a standalone, browser-based candlestick chart library. Read [README.md](README.md) for the public API and [CONTRIBUTING.md](CONTRIBUTING.md) for the local checks. Check Git status before editing and preserve changes outside your task.

## Keep the chart independent

- The host application owns symbols, data access, credentials, persistence and trading. Keep provider protocols, login flows, order execution and backtesting out of the library. Use generated data in tests and examples.
- Accept historical OHLCV candles, ticks and host-defined sources. Keep timestamps in UTC Unix milliseconds. Validate batches before replacing data. Preserve the visible candles when prepending history.
- A source can finish loading after the user changes feeds. Ignore stale snapshots and updates. Abort requests and unsubscribe when switching sources or destroying a chart.
- Keep independent chart instances isolated. Release listeners, observers, animation frames, plugins and WASM resources when the chart is destroyed.

## Choose the right layer

- Prefer Rust for chart behavior. Use `crates/chart-core` for series, aggregation, viewport math, gestures, drawing geometry, indicators and scene generation. Keep it usable in native tests without browser APIs.
- Put GPU work and shaders in `crates/chart-render`. Preserve WebGPU and WebGL2 support. Keep GPU coordinates in physical pixels.
- WebGPU is drawn with `wgpu` and `rects.wgsl`. WebGL2 is drawn by hand in `webgl2.rs` with `rects.vert` and `rects.frag`. Change the shaders together. Do not turn on the `webgl` feature of `wgpu` for the browser build. It makes the WebAssembly file more than twice as big.
- Build the WebAssembly file with `npm run build`, never with `wasm-pack` by hand. The Rust compiler writes folder names of the build machine into the file, and they hold the user name of the person who builds. `tools/build.mjs` puts made-up folders in their place. `tools/check-package.mjs` runs after each build and before each pack, and stops a file that still holds a folder of the machine.
- The release profile in `Cargo.toml` builds other crates to be small and our three crates to be fast. `npm run site` fails when the WebAssembly file is over its size limit. After a change to dependencies, features or the profile, run `node tools/size-report.mjs`.
- Use `crates/chart-web` for wasm-bindgen exports, the canvas bridge and browser text rendering. Expose narrow operations instead of duplicating chart calculations in JavaScript.
- The look is one set of colors and two fonts. The engine has it in `Theme::default()` in `crates/chart-core/src/scene.rs`, the toolbar in `controls.js`, the playground in `examples/index.html` and the website in `site/assets/site.css`. Change them together. The font files in `site/assets/fonts/` are for the website and the playground only. Keep them out of the npm package.
- Use `index.js` for DOM input, sizing, scheduling, data adapters and plugins. The public coordinate API uses CSS pixels. Apply device pixel ratio once at the boundary.
- For an indicator expressible in Rhai, follow the scripts in `crates/chart-core/src/indicators/scripts`. Keep custom scripts independent of host credentials and network access.
- When changing a public method, update `index.d.ts`, the README and relevant tests together. Preserve saved drawing JSON compatibility or document an explicit migration.

## Build and verify

Use stable Rust, Node.js 20.19 or newer, npm and Chrome or Chromium. Set `CHROME` to the executable path if needed.

```sh
rustup target add wasm32-unknown-unknown
npm ci
cargo fmt --all --check
cargo test --locked --workspace
npm run build
node tests/chart.mjs
npm run site
node tests/site.mjs
```

The rustup command installs the browser WebAssembly target once per toolchain. Rebuild after Rust edits before running browser tests. After a build, `npm test` runs both native and browser tests. For documentation-only changes, check links, commands and the relevant rendered content.

- Add focused Rust tests for changes to chart math and state. Cover empty inputs, updates at the last timestamp and out-of-order data where relevant.
- For browser behavior, test desktop and touch interaction, resizing and high pixel density. `node tests/chart.mjs` also checks that WebGPU and WebGL2 draw the same picture. That part needs a browser with WebGPU and prints `skipped` when there is none. Use `npm run dev` for the local site. The playground is at `/playground/`. Open `/playground/?webgl` to force WebGL2.
- For visible changes, run `node tools/screenshots.mjs` after building, review the five images in `docs/` and commit only intentional changes. Keep the gallery based on actual renders. Run `node tools/brand.mjs` when the logo or the playground picture changed.
- Keep playground and site links relative so they work under a GitHub Pages subpath. `npm run site` validates the npm archive, assembles `dist/` and checks every link. `node tests/site.mjs` loads every page under `/lemma-charts/`. Do not edit or commit generated `pkg/`, `dist/`, `target/`, `node_modules/` or tarballs.
- After changing a drawing tool, an indicator script or a script limit, run `npm run catalog`. The site build fails when `site/data/catalog.json` is stale. It also fails when `site/pages/api.md` misses a member of `index.d.ts`.
- After changing what the package contains or how it loads, run `node tools/consumer-test.mjs`. It installs the packed file in an empty project outside the repository.
- After changing an example, run `node examples/verify.mjs <name>`. Edit `examples/shared/feed.js`, never a copy, then run `node examples/verify.mjs --sync`.

## Benchmarks, website and launch material

- The benchmark tool lives in `benchmarks/` with its own `package.json`. Keep its dependencies out of the library package. `node benchmarks/smoke.mjs` checks correctness on small data and never judges speed. Do not add timing limits to CI.
- Saved results in `docs/benchmarks/results/` are evidence. Never edit them by hand. Add a new folder with `node benchmarks/run.mjs`, then run `node benchmarks/report.mjs <folder>` to update the tables and `docs/benchmarks/latest.json`.
- Every public performance statement must point at a saved result and name the machine, the browser and the date. Report the jobs where another library is ahead too. Write `unsupported` for a missing feature, never zero.
- Website pages are in `site/pages/` and are built by `site/build.mjs`. Text must be readable before WebAssembly loads. Load the chart only on pages that show one.
- Files in `docs/launch/` and `docs/community/discussions.md` are drafts. Do not post them or change repository settings without the maintainer's approval. `docs/community/issue-drafts.md` lists the issues for new contributors that are open. Open more of them only when the maintainer asks, and check every fact in the text against the code first.
- Write documentation, comments and commit messages in short sentences with plain words.

## Git and deployment

- For maintainer work in `0xfdx/lemma-charts`, verify the repository-local author, committer and authenticated push identity are `0xfdx`. Never fall back to another account or change global Git settings. External contributors use their own identities and forks.
- Stage only intended files and run `git diff --cached --check`. Never commit credentials or local account settings.
- A GitHub ruleset protects `main`. Its copy is `.github/rulesets/main.json`. `main` can not be deleted or force-pushed, history stays a straight line, and a commit only gets in after the check `All checks passed` is green on it. So work on a branch, open a pull request and wait for green. Then move `main` forward with `git push origin <branch>:main`, which keeps the commit hashes, or use squash or rebase on GitHub. Never try to get around the rules. Change the ruleset only when the maintainer asks.
- The [workflow](.github/workflows/ci.yml) verifies pull requests and deploys passing main builds to GitHub Pages. Keep pull requests read-only, grant deployment permissions only to the deploy job and use standard GitHub-hosted runners.
- The package is on the npm registry as `lemma-charts`. The newest build of `main` is also served from Pages. Only the maintainer makes a release, by hand, with the steps in [docs/RELEASING.md](docs/RELEASING.md). Never run `npm publish` or `cargo publish`, and never add a registry token or a workflow that publishes, unless the maintainer explicitly asks for it. The [release dry run](.github/workflows/release-dry-run.yml) never publishes. The Rust crates stay off crates.io (`publish = false`).
