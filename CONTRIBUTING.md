# Contributing to Lemma Charts

Thank you for helping. This page takes you from a fresh clone to a pull request. All examples and tests use made-up data, so you need no account and no API key.

## Ways to help

- **Report a bug** with the [bug form](https://github.com/0xfdx/lemma-charts/issues/new?template=bug.yml). The smallest set of candles that shows the bug helps the most.
- **Ask for a feature** with the [feature form](https://github.com/0xfdx/lemma-charts/issues/new?template=feature.yml). Look at the [roadmap](ROADMAP.md) first.
- **Pick a task.** Issues with the label [`good first issue`](https://github.com/0xfdx/lemma-charts/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) are small and name the files to change. Issues with [`help wanted`](https://github.com/0xfdx/lemma-charts/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22) are bigger. Write a comment on the issue before you start, so two people do not do the same work.
- **Report a security problem** in private. See [SECURITY.md](SECURITY.md).

## Set up

You need:

- [Rust](https://rustup.rs/), the stable version, with `cargo` on your PATH
- Node.js 20.19 or newer, with npm
- Chrome or Chromium for the browser tests. Set `CHROME` to its path if the tests do not find it.

```sh
git clone https://github.com/0xfdx/lemma-charts.git
cd lemma-charts
rustup target add wasm32-unknown-unknown
npm ci
npm run build
npm run dev
```

`rustup target add wasm32-unknown-unknown` lets Rust build for the browser. You run it once. People who only use the built package never need it.

`npm run dev` starts a local server on http://127.0.0.1:4178/. The home page of the website is at `/` and the playground is at `/playground/`. Add `?webgl` to an address to use WebGL2 in place of WebGPU.

## Where code goes

The library has four layers. Put a change in the lowest layer that can hold it.

| Folder | What belongs there |
| --- | --- |
| `crates/chart-core` | All chart logic in plain Rust: data, timeframes, the view, gestures, drawings, indicators, and the list of things to draw for one frame. It has no browser code, so its tests run natively. |
| `crates/chart-render` | Drawing on the graphics card and the shaders. Must keep working with WebGPU and with WebGL2. |
| `crates/chart-web` | The bridge between Rust and the browser, and the text on the chart. Keep it thin. |
| `index.js`, `controls.js` | Page work: pointer and key input, sizes, the frame loop, data sources, plugins and the toolbar. |

Rules that keep the library useful for everyone:

- The library knows no data provider. No exchange code, no logins, no orders. The host app owns those.
- Times are UTC milliseconds. The public API uses CSS pixels.
- When a public method changes, change `index.d.ts`, the README, `site/pages/api.md` and the tests in the same pull request. The site build fails if the API page misses a method.
- Saved drawings from older versions must still load. See [docs/VERSIONING.md](docs/VERSIONING.md).
- An indicator that can be written in Rhai is a script in `crates/chart-core/src/indicators/scripts`, not new Rust code.

## Check your change

Run these from the repository root. They are the same checks that run on GitHub.

```sh
cargo fmt --all --check
cargo test --locked --workspace
npm run build            # after any Rust change, before the browser tests
node tests/chart.mjs     # the chart in Chrome, desktop and touch
npm run site             # packs the library, builds the website, checks every link
node tests/site.mjs      # every page of the website, desktop and phone
git diff --check
```

More checks for some kinds of change:

| You changed | Also run |
| --- | --- |
| The package contents or how it loads | `node tools/consumer-test.mjs` (installs the packed file in an empty project) |
| A file in `examples/` | `node examples/verify.mjs <name>` |
| `examples/shared/feed.js` | `node examples/verify.mjs --sync`, then `node examples/verify.mjs all` |
| A drawing tool or an indicator | `npm run catalog` (makes the lists for the website again) |
| Something you can see on the chart | `node tools/screenshots.mjs`, then look at the five pictures in `docs/` and commit only the ones that should change |
| `benchmarks/` | `node benchmarks/smoke.mjs` |

Write a test with your change. A Rust test for chart math and state: think of empty data, an update at the newest time, and data that is out of order. A browser test in `tests/chart.mjs` for pointer, touch, drawing and data source behavior.

Do not commit the folders `pkg/`, `dist/`, `target/` and `node_modules/`. They are made by the build.

## Send a pull request

1. Make a branch from `main`.
2. Keep the change to one topic. A second topic is a second pull request.
3. Add a line under **Unreleased** in [CHANGELOG.md](CHANGELOG.md) if users can notice the change.
4. Open the pull request against `main` and fill in the checklist.

GitHub Actions then checks formatting, runs the native and browser tests, builds the website, installs the package in an empty project and builds every example. Pull requests never deploy. A green `main` deploys the website and the package file to GitHub Pages.

### The rules of the main branch

A GitHub ruleset protects `main`. It holds for everyone, the maintainer too:

- `main` can not be deleted.
- History on `main` can not be rewritten. A forced push is refused.
- History stays a straight line. There are no merge commits.
- A commit can only go to `main` after the check **All checks passed** is green on that same commit. So every change is first pushed to another branch, where a pull request runs the checks.

The rules are also kept as a file, [.github/rulesets/main.json](.github/rulesets/main.json). Change the file and the ruleset on GitHub together.

## The website, examples and benchmark

- **Website.** Pages are Markdown or HTML files in `site/pages/`. `site/build.mjs` wraps them in the layout. Write short sentences and plain words.
- **Examples.** Each folder in `examples/` stands on its own. All of them share one made-up data source and the same four buttons, so one script can test them all. See [examples/README.md](examples/README.md).
- **Benchmark.** The tool is in `benchmarks/`. Results are saved under `docs/benchmarks/results/`. Never change a saved result by hand. See [docs/benchmarks/README.md](docs/benchmarks/README.md) for the method.

## Versions and releases

Version numbers follow [docs/VERSIONING.md](docs/VERSIONING.md). The package is on the npm registry. Only the maintainer makes a release, by hand. The steps are in [docs/RELEASING.md](docs/RELEASING.md).
