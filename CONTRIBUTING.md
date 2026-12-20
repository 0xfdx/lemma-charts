# Contributing to Lemma Charts

Start with the [local playground](README.md#build-and-run-from-source). A generated series makes examples and bug reports reproducible without credentials.

## Report a problem

[Open an issue](https://github.com/0xfdx/lemma-charts/issues/new) with your browser, OS, chart options and the smallest set of candles that reproduces the issue. Include the expected behavior and what happened instead. For rendering issues, mention whether opening the playground with `?webgl` changes the result. Remove tokens and private market data from examples.

## Send a change

Keep the chart independent of any data provider. Implement calculations in chart-core, graphics in chart-render and browser bindings in chart-web. Keep index.js and index.d.ts aligned. Add a Rust test for calculation changes or a browser test for pointer, rendering and adapter behavior.

Run these checks from the repository root with the prerequisites in the README.

```sh
npm ci
cargo fmt --all --check
npm run build
npm test
npm run site
```

Open a pull request against main. [GitHub Actions](.github/workflows/ci.yml) checks Rust formatting, runs native tests, builds WASM, tests Chrome at desktop and touch sizes, and validates the installable package. A successful main build deploys the demo and package to GitHub Pages. Pull requests do not deploy.
