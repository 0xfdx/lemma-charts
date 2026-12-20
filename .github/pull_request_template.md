## What does this change?

<!-- One or two plain sentences. Say what a user of the library will notice. -->

## Why?

<!-- The problem it solves. Link an issue if there is one. -->

## How was it checked?

<!-- The commands you ran and what they printed. Add a picture for a change you can see. -->

## Checklist

- [ ] The change does one thing. Other clean-ups are in their own pull request.
- [ ] Chart logic is in `crates/chart-core`, drawing on the graphics card is in `crates/chart-render`, and browser glue is in `crates/chart-web` or `index.js`.
- [ ] There is a test for the change: a Rust test for chart math, or a browser test in `tests/chart.mjs` for pointer, drawing and data source behavior.
- [ ] If a public method changed, `index.d.ts`, the README and the API page of the website changed with it.
- [ ] Saved drawings from older versions still load, or the pull request says how to move them.
- [ ] `CHANGELOG.md` has a line under "Unreleased" for a change that users can notice.
- [ ] No data provider code, no credentials and no real market data are in the change.
- [ ] These pass on my machine: `cargo fmt --all --check`, `cargo test --locked --workspace`, `npm run build`, `npm test`, `npm run site`.
