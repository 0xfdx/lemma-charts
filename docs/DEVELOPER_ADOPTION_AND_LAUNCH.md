# Lemma Charts developer adoption and launch plan

**Coding agent handoff · 20 December 2026 · Baseline `dc7ec9e`**

[Repository](https://github.com/0xfdx/lemma-charts) · [Playground](https://0xfdx.github.io/lemma-charts/) · [CI and deployment](https://github.com/0xfdx/lemma-charts/actions/workflows/ci.yml)

## Assignment

Make Lemma Charts easy to discover, evaluate, install and extend. A developer landing on GitHub should understand the project in five seconds, try it without an account and render their own candles in a few minutes. Aim for genuine adoption. [GitHub Trending](https://github.com/trending) is an aspiration with no guaranteed ranking or star threshold.

**Start with a reproducible benchmark.** Use the evidence to decide which strengths to lead with. Then work through the remaining milestones in order, keeping each independently reviewable. If you receive only this file, clone the repository, read `AGENTS.md`, `README.md` and `CONTRIBUTING.md`, and compare the current branch with this baseline before editing. Keep improvements made since this handoff.

### Suggested positioning

> Lemma Charts is an open-source financial charting library built with Rust and WebAssembly. Bring your own data, build your own indicators and run everything in the browser.

Lead with a working example. A developer can stream OHLCV candles, annotate the chart and write a custom indicator without a broker account or application backend. Avoid speed claims until the measurements support them.

## What already exists

| Area | Baseline to preserve |
| --- | --- |
| Engine | Apache 2.0 license, Rust, WASM, wgpu, WebGPU and WebGL2 fallback. |
| Browser API | JavaScript ES module, TypeScript definitions, historical candles, ticks, source adapters, plugins and overlays. |
| Interaction | Desktop and touch navigation, six default intervals for one-minute data, draggable scroll markers, expandable toolbar with 73 tools, drawing JSON import and export. |
| Studies | Eight built-in indicators, two signal examples, Rhai editor and signal markers. Scripts do not execute trades. |
| Discovery | GitHub About description, website link, 14 topics, README quick start and five real screenshots. The older agent instructions mention four screenshots. Reconcile this when refreshing the gallery. |
| Delivery | GitHub Actions checks Rust, WASM, browser behavior and package contents. Passing main builds deploy the demo and tarball to GitHub Pages. npm registry publishing is disabled. |

Verify counts and behavior against the checked-out version before using them in promotional material.

## Engineering and publishing boundaries

- Keep the engine provider-independent. No exchange connections, broker credentials, order execution, account management or trading backtests. Use deterministic synthetic data in demonstrations.
- Keep calculations in `crates/chart-core`, rendering in `crates/chart-render`, and browser bindings in `crates/chart-web`. Keep DOM and host integration in JavaScript. Update `index.js`, `index.d.ts`, examples and tests together.
- Keep the existing static Pages deployment under `/lemma-charts/`. Use relative asset paths, standard Linux runners, minimal permissions, short artifact retention and cancellation of superseded runs. Pull requests must never deploy or receive release secrets.
- Use only **0xfdx** for maintainer commits and pushes. Check repository-local author, committer, remote and authenticated account before writing history. Preserve the repository’s existing Git object format. Never switch global identities or fall back to another account.
- This brief authorizes preparation of implementation work. Follow the maintainer’s instructions for commits and pushes. Obtain explicit approval before publishing packages, creating public releases, posting to communities, contacting people or spending money. Keep launch materials as drafts until approved.
- Do not buy engagement, automate stars, solicit coordinated voting, scrape user identities or spam communities. Do not invent benchmarks, endorsements, usage numbers or rankings.

## Delivery sequence

| Order | Milestone | Priority | Completion evidence |
| --- | --- | --- | --- |
| 1 | Benchmarks | Critical | Repeatable run, raw data, comparison and limitations |
| 2 | Identity and README | Critical | Reviewed visual assets, demonstration and working links |
| 3 | Installation and releases | Critical | Clean consumer install and dry-run release |
| 4 | Framework examples | Critical | Runnable integrations with build and cleanup checks |
| 5 | Developer website | High | Accessible, searchable static pages |
| 6 | Interactive Rhai playground | High | Tested examples, live feedback and safe failure handling |
| 7 | Community infrastructure | High | Contribution path, issue templates and roadmap |
| 8 | Public launch | Critical | Reviewed drafts, verified links and measurement plan |

## 1. Measure performance first

Build a standalone benchmark page and command-line runner. Suggested locations are `benchmarks/` and `docs/benchmarks/`. Compare Lemma Charts with TradingView Lightweight Charts and Apache ECharts using pinned versions. Include other libraries only when there is a fair comparison. Keep benchmark dependencies out of the distributed library.

| Workload | Inputs | Report |
| --- | --- | --- |
| Initial render | 10,000, 100,000 and 1,000,000 candles | Time from data submission to first painted frame |
| Memory | 100,000 and 1,000,000 candles | Baseline, peak, steady state and memory after destroy |
| Pan and zoom | 1,000,000 loaded candles | Frame time distribution, FPS, dropped frames and input latency |
| Streaming | 100 and 1,000 ticks per second | Achieved throughput, update latency, missed updates and UI responsiveness |
| Indicators | 100,000 candles | Initial computation and incremental update time for matching SMA, EMA or RSI settings |
| Drawings | 1,000 visible objects | Creation, redraw, pan and selection latency where supported |
| Startup | Cold and warm cache | Transferred bytes, WASM compilation, initialization and first chart render |

### Method

1. Share a seeded OHLCV generator and the same input trace across libraries. Use identical viewport dimensions, pixel ratio, visible range, candle count, interaction duration and comparable styling. Exclude dataset generation from render timing.
2. Separate library loading, initialization, ingestion, computation and paint. Verify that the chart actually rendered. Record the last candle, number of updates and indicator values to detect incorrect shortcuts.
3. Report browser, OS, hardware, GPU, graphics backend, power mode, dependency versions, build flags, commit, date, seed, run count and cache state. Label software rendering explicitly. Use real hardware for headline GPU results.
4. Warm up steady-state tests. Run multiple independent trials, publish medians and tail latency where sample sizes allow, and retain raw JSON or CSV. Separate JS heap, WASM memory and process memory where measurable. Identify missing metrics and avoid double-counting.
5. Mark unavailable features as unsupported. Record timeouts, failures and cases where another library performs better. Never substitute zero for missing results. Explain any non-equivalent implementation.
6. Provide a one-command reproduction path, an interactive chart of results and a small deterministic CI smoke test. Keep expensive million-bar runs manual. Do not use noisy hosted-runner timings as hard regression gates.

**Done when** a second developer can reproduce the run from a clean checkout, inspect raw results and trace every public performance claim to a documented measurement.

## 2. Improve identity, README and social previews

- Create an original, legible logo with light and dark variants, a favicon and a compact banner. Keep editable source assets and document their licenses.
- Open the README with the project name, one-sentence positioning, live demo, quick start, license and CI status. Put the first working code sample before source-build prerequisites.
- Capture a short, optimized animation from the real playground. Show a feed update, zoom, a drawing, an indicator and a timeframe switch. Provide a still image and reduced-motion alternative. Avoid heavy media on first load.
- Refresh the five screenshots with `node tools/screenshots.mjs` after visible changes. Review the channel and volume view, Fibonacci retracement, multi-pane indicators, mobile layout and crossover signals. Add descriptive alt text and full-size links.
- Add a feature matrix against relevant chart libraries. Link to primary documentation, record versions and dates, and separate native capabilities from plugins. Include known limitations and links to measured performance.
- Preserve the public roadmap, examples and contributor links. Prepare a [GitHub social preview](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview) and matching website Open Graph and social card metadata. Check the actual rendered cards and mobile crop.

**Done when** a first-time visitor can identify the use case, launch the demo, find installation instructions and assess the evidence without scrolling through build internals.

## 3. Make installation and releases predictable

The current working install is:

```sh
npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz
```

The target experience after an approved npm publication is:

```sh
npm install lemma-charts
```

Check name availability and ownership first. If unavailable, propose a scoped name for approval. Keep the current tarball instructions until the registry install succeeds in a clean project.

```html
<div id="chart" style="height:420px"></div>
```

```js
import { createChart } from 'lemma-charts';

const chart = await createChart(document.querySelector('#chart'));
const start = Date.UTC(2026, 0, 1);
chart.setData(Array.from({ length: 100 }, (_, i) => ({
  time: start + i * 60_000,
  open: 100 + i,
  high: 102 + i,
  low: 99 + i,
  close: 101 + i,
  volume: 1000 + i
})));
chart.addIndicator('rsi');
// Call chart.destroy() when the view unmounts.
```

- Test the packed archive in a clean consumer app. Verify ES module exports, types, controls, WASM loading, correct MIME type, a nested base URL and unmount cleanup. Include a plain HTML path and a bundler example.
- Add semantic versioning, a changelog and a release checklist. Prepare a dry-run workflow that builds once, tests the exact artifact, reports size and generates release notes.
- Keep registry publication disabled until approved. For an approved release, use protected tags or a reviewed environment, least-privilege trusted publishing where available and immutable versioned artifacts. Document recovery for a broken release.
- Keep `rustup target add wasm32-unknown-unknown` under contributor setup. Explain that this installs the browser WebAssembly target for Rust and prebuilt-package users can skip it.

**Done when** a new consumer can install and render a chart without installing Rust. Version and registry claims must match what is actually available.

## 4. Ship runnable integrations

Start from one shared synthetic dataset and a minimal source adapter. Each example needs installation and run commands, a screenshot or demo link, explicit cleanup and a small verification test. Keep framework dependencies outside the core package.

| Integration | Priority | Key behavior to demonstrate |
| --- | --- | --- |
| Vanilla JavaScript | Existing | Standalone HTML, relative WASM assets, direct data and streaming |
| TypeScript | Existing types | Strictly typed runnable example with source adapter and plugin |
| React | High | Ref-based mounting, Strict Mode and async cleanup |
| Next.js | High | Client-only initialization, server rendering boundary and asset URLs |
| Vue | High | Mounted and unmounted lifecycle, reactive data updates |
| Rust | High | Native chart-core example and the Rust-to-WASM build path |
| Web Components | High | Custom element, independent instances, resizing and disconnection |
| Svelte | Medium | Mount, reactive updates and disposal |
| Angular | Medium | Browser-only initialization and destruction |

**Done when** each advertised integration builds independently and survives mount, update, resize and unmount without duplicate canvases, listeners or subscriptions. Test unmounting before asynchronous setup completes.

## 5. Build a static developer portal

Keep the existing playground URL working. Provide stable, shareable URLs under the Pages project path. Suggested navigation:

| Page | Developer task |
| --- | --- |
| Home | Understand the library and choose a demo or quick start |
| Playground | Explore data, indicators, drawing tools and touch controls |
| Documentation | Install, configure, update, resize and destroy a chart |
| Examples | Copy working integrations and data adapters |
| Indicators | Inspect built-ins, inputs, formulas and warm-up behavior |
| Drawing tools | Browse groups, edit styles, save drawings and restore them |
| Rhai scripting | Learn the language subset and create a signal or indicator |
| Benchmarks | Inspect methodology, results, raw files and reproduction commands |
| API reference | Look up options, types, methods, events and lifecycle |
| Roadmap | See shipped features, planned work and contribution opportunities |

- Prefer static HTML for documentation so text, headings and links work before WASM loads. Load the chart only on pages that need it. Preserve mobile performance and keyboard navigation.
- Give each page a unique title, concise description, canonical URL, semantic headings and useful internal links. Use natural phrases such as “JavaScript candlestick chart”, “Rust WebAssembly chart library”, “OHLCV streaming” and “custom technical indicators” where relevant.
- Generate a sitemap for the deployed URLs. Check indexing directives, social preview images, alt text, code copy buttons and links. Avoid duplicate pages, keyword stuffing and fabricated reviews or ratings.
- Keep the About description, homepage, repository topics and package metadata aligned. Verify URLs on the deployed site instead of relying on localhost.
- Test direct navigation and refresh on nested paths. Verify WASM, fonts and scripts load without 404s under `/lemma-charts/`. Include link checks in CI.

**Done when** all advertised links work on desktop and mobile, documentation is readable without running the chart, and developers can navigate from a search landing page to a working example.

## 6. Extend the existing Rhai editor

The chart already exposes an editor, source inspection, indicator inputs and signal examples. Turn this into a learn-by-doing experience.

- Offer editable templates for a moving average, RSI, a custom overlay, moving-average crossover and a breakout. Explain inputs, output panes, warm-up bars and signal labels.
- Show code beside the chart on desktop and switchable code/chart views on mobile. Provide Run, Reset, Copy and readable errors. Preserve the last valid chart when a script fails.
- Use explicit execution or debounced previews with bounded evaluation. Test malformed scripts, excessive work, recursive references and repeated edits. Never execute untrusted shared code automatically.
- Explain that signals can change while a bar is forming. Keep the signal layer independent of execution and accounts. Show how a host reads `chart.signals()`.
- Consider shareable examples using curated example IDs. If arbitrary user scripts can be shared later, require explicit consent before execution and limit payloads.

**Done when** a visitor can edit an indicator, see its effect, recover from an error and copy working code without signing in.

## 7. Prepare the repository for contributors

- Update existing `CONTRIBUTING.md` and `AGENTS.md` where needed. Add issue forms for bugs and feature requests, a pull request checklist, a security reporting path and a public roadmap.
- Draft small, actionable “good first issue” and “help wanted” tasks with relevant files, expected behavior, test steps and scope. Avoid placeholder tasks. Prepare GitHub Discussions categories for questions, examples and ideas.
- Add a changelog, version policy and release notes template. Explain how API compatibility, serialized drawings and breaking changes are handled.
- Review proposed public issues, Discussions and repository setting changes with the maintainer before making them public.

**Done when** an unfamiliar developer can build locally, pick a real task, reproduce a bug and submit a focused pull request using the documented steps.

## 8. Prepare a coordinated public launch

Create a draft launch kit with a short pitch, demo link, code sample, screenshots, short video, verified benchmark links, limitations, FAQs and a clear invitation to try the library or share feedback. Use only synthetic data in media. Adapt each draft to its audience and check current community rules before submission.

| Channel | Suggested headline or angle |
| --- | --- |
| Hacker News | Show HN – I built a financial charting library in Rust and WebAssembly |
| r/rust | Building an interactive financial chart engine with Rust and WebGPU |
| r/webdev | An open-source candlestick chart with 73 drawing tools and scripting |
| r/algotrading | A provider-independent financial charting library with custom data adapters |
| Dev.to | How I built a browser-based charting engine in Rust |
| X | Short clips of drawing, zooming and editing indicators, plus one reproducible measurement |
| LinkedIn | The engineering journey, architecture decisions and trade-offs |
| Rust community forums | Technical deep dive, profiling lessons and specific contributor invitations |

Use first-person language only where it accurately represents the author. Disclose affiliation. Avoid identical cross-posts. Do not ask for votes or promise a Trending placement.

### Launch cadence

- **Before launch:** verify package installation, demo, mobile layout, social cards, documentation and benchmarks. Record baseline metrics. Ask a few willing developers to follow the quick start and capture friction.
- **Launch day:** after explicit approval, share the most relevant demonstration with the appropriate community. Keep time available for technical questions, bug reports and corrections.
- **Next 48 hours:** reproduce reported issues, fix onboarding blockers and publish accurate follow-ups. Stagger community-specific posts according to their rules.
- **After 7 and 30 days:** summarize what people tried, where they got stuck and which improvements matter most. Use the findings to refine the roadmap.

### Measurement

Record GitHub unique visitors, referring sites, clones, stars, forks, issue quality, external pull requests and repeat contributors where available. Track installs or downloads only when a reliable metric exists. Record demo success and time to first chart in usability tests. Compare seven-day windows against the baseline. Keep observations separate from attribution guesses. Do not add analytics or tracking by default.

## Verification and handoff

The current local verification path uses stable Rust, Node.js 20+ and Chrome or Chromium. Run the applicable checks from the repository root. Set `CHROME` if the browser executable is in a nonstandard location.

```sh
rustup target add wasm32-unknown-unknown
npm ci
cargo fmt --all --check
cargo test --locked --workspace
npm run build
node tests/chart.mjs
npm run site
git diff --check
```

After visual changes, run `node tools/screenshots.mjs`, review each capture and rebuild the site. Test the packed distribution outside the repository. After an authorized push, verify GitHub Actions, Pages and the deployed installation instructions. Never report a check as passing if it was skipped.

For each milestone, return:

1. What changed and which user problem it addresses.
2. Files, runnable commands and links to evidence.
3. Checks run, results and any unresolved failures or assumptions.
4. Any decision needed from the maintainer, especially public releases, identity, branding or promotional posts.
5. The next highest-value task.

## First prompt for the coding agent

> Read this brief and the repository instructions. Start with milestone 1. Build the seeded benchmark harness, run the scenarios supported by the current machine, and save reproducible results and limitations. Keep benchmarks separate from the runtime package. Do not claim a performance advantage before measuring it. Then proceed through the remaining milestones in order within the authorization you have. Prepare publication and outreach materials as drafts. Report each milestone with test evidence and clearly state what remains.
