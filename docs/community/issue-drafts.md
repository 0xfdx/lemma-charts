# Draft issues for new contributors

Some drafts on this page are open as issues now. The others are still drafts. The maintainer reads a draft first, changes what is wrong and then opens it. Each draft names real files and has steps to check the work.

## Open as issues

These were opened on 2026-12-21 with the label `good first issue`. The text now lives in the issue. Change it there.

| Issue | What it asks for |
| --- | --- |
| [#8](https://github.com/0xfdx/lemma-charts/issues/8) | Add an indicator script |
| [#9](https://github.com/0xfdx/lemma-charts/issues/9) | Give `indicators()` its full type |
| [#10](https://github.com/0xfdx/lemma-charts/issues/10) | Give the `chartalert` event a type |
| [#11](https://github.com/0xfdx/lemma-charts/issues/11) | Pan and zoom the chart with the keyboard |
| [#12](https://github.com/0xfdx/lemma-charts/issues/12) | Give the line style list in the drawing settings a name |
| [#13](https://github.com/0xfdx/lemma-charts/issues/13) | Write a comment for every member of `index.d.ts` |
| [#14](https://github.com/0xfdx/lemma-charts/issues/14) | Let the Cmd key turn the magnet around on a Mac |

Issue #12 was written on that day and never was a draft here.

## Still drafts

**Nothing below is posted.** These four need a word from the maintainer first, because each one changes the public API or needs measuring. The labels `performance` and `api` do not exist yet. Use `help wanted` and `enhancement` until they do.

---

### 5. Let the host set the color of signal marks

Labels: `help wanted`, `api`

**Today.** Signal marks are drawn in `index.js` (near line 81) with a fixed color `#e6a34a` and a fixed font. A host with a light theme can not change them.

**Wanted.** A way to set the color. First write in the issue which way you suggest: a new optional `signal` color in `Theme`, or an option of `createChart`. Wait for a yes from the maintainer, then build it.

**Where.** `index.js`, `index.d.ts`, README, the API page, `tests/chart.mjs`.

**Check.** A browser test sets the color, adds the `ma_cross` indicator and reads a pixel of a mark from the overlay canvas.

---

### 6. Read candles and indicator values from code

Labels: `help wanted`, `api`

**Today.** A host can give candles to the chart but can not ask for them back. It also can not read the values of an indicator line. The benchmark had to read the newest candle through a signal script, and it reads indicator values from legend text.

**Wanted.** A small, read-only API. A sketch to discuss, not a final design:

```ts
chart.bar(index: number): Candle | undefined;
chart.indicatorValues(id: number, start?: number, end?: number): {name: string; values: Float64Array}[];
```

**Where.** A narrow export in `crates/chart-web/src/lib.rs` that reads from `chart-core`, then `index.js`, `index.d.ts`, README, the API page and tests. Keep the calculation in Rust.

**Check.** A Rust test for empty data, one bar, and a range past the end. A browser test that compares `indicatorValues` for `sma` with a plain JavaScript mean. Then replace the two work-arounds in `benchmarks/adapters/lemma.js`.

---

### 7. Make the WebAssembly file smaller still

Labels: `help wanted`, `performance`

**Today.** `pkg/lemma_charts_bg.wasm` is 1,550,295 bytes. With gzip it is about 545 kB, with brotli about 410 kB. It was 4,628,415 bytes before two changes: the WebGL2 path is now written by hand and no longer comes from `wgpu`, and the other crates are built for size.

**What takes the space now.** Counted for each crate, before the last tidy-up step of the build: the script engine `rhai` about 36%, `chart-core` about 18%, Rust's own `core` about 14%, `alloc` about 6%.

**Wanted.** A smaller file with the same features and no clear loss of speed. Share numbers for each step you try.

**Ideas to measure.**

- The script engine starts with every built-in function of Rhai (`Engine::new()`). Indicator scripts use few of them. Try `Engine::new_raw()` with only the packages that are needed. Say which script functions go away.
- Check which features of `serde_json` are compiled in.
- Look at the biggest functions of `chart-core` and see if they can share code.

**Where.** `crates/chart-core/src/indicators/script.rs` (`engine_for`), `crates/chart-core/Cargo.toml`, `Cargo.toml` (`[profile.release]`).

**Check.** `npm run build`, `npm test`, `node tools/size-report.mjs`, then the quick benchmark before and after. `npm run site` fails when the file is over its size limit. When you win space, lower that limit in `tools/site.mjs`. Put the file sizes (raw, gzip, brotli) and the benchmark summary in the pull request.

**Out of scope.** Dropping WebGL2 or the script engine. Turning the `webgl` feature of `wgpu` back on.

---

### 10. Use less memory while a big history loads

Labels: `help wanted`, `performance`

**Today.** After one million candles are loaded, the WebAssembly memory of the page is about 158 MB. The candles themselves need about 48 MB. The rest is copies that are made on the way in and thrown away after: the browser copies the input array into WebAssembly memory, `write` in `crates/chart-web/src/lib.rs` builds a `Vec<Bar>` from it, and then `Series::from_bars` builds its own columns and the levels of joined bars. WebAssembly memory can grow but never shrinks, so the page keeps the highest size for as long as it lives.

**Wanted.** A lower highest size for a big `setData` call, with the same checks of the data (a bad candle must still leave the old data in place).

**Ideas to measure.**

- Check the input and build the series in one pass, with no `Vec<Bar>` in between.
- Take the data in pieces, so no copy of the full input is needed inside WebAssembly memory.

**Where.** `write` in `crates/chart-web/src/lib.rs`, `Series::from_bars` in `crates/chart-core/src/series.rs`, `Timeframes::set` in `crates/chart-core/src/timeframes.rs`, and `pack` in `index.js`.

**Check.** Rust tests for the series stay green and a new one covers a bad candle in the middle of a batch. Then run `node benchmarks/run.mjs --only memory,initial --libs lemma` before and after, and put the two memory tables in the pull request.
