# Draft issues for new contributors

**Status: draft. Nothing here is posted.** The maintainer reads these first, changes what is wrong and then opens the ones that fit. Each draft names real files and has steps to check the work.

Labels to create first: `good first issue`, `help wanted`, `accessibility`, `types`, `performance`, `api`.

---

## 1. Pan and zoom the chart with the keyboard

Labels: `good first issue`, `accessibility`

**Today.** The arrow keys move a selected drawing. When no drawing is selected they do nothing. A person who does not use a mouse can not move the chart.

**Wanted.** When the chart has focus and no drawing is selected:

- Left and Right move the view by a few bars.
- `+` and `-` zoom in and out around the middle of the chart.
- Home goes back to the newest bars, like the Reset button.

**Where.** `index.js`, the `keydown` handler in `interactions()` (near line 316). It already has the arrow keys. The engine calls to use are `engine.pan`, `engine.zoom` and `engine.reset`. Add the keys to the README part about controls.

**Check.** Add a case to `tests/chart.mjs`: focus the chart, press ArrowLeft and see that `demo.viewport().right` got smaller. Press `+` and see that `barWidth` got bigger. Run `npm run build` and `node tests/chart.mjs`.

**Out of scope.** New Rust code. Changes to how drawings react to keys.

---

## 2. Give `indicators()` its full type

Labels: `good first issue`, `types`

**Today.** `index.d.ts` says a row of `chart.indicators()` has `id`, `name`, `script` and `inputs`. The chart really returns more: `pane`, `movable`, `place`, `places`, `x`, `y`, `settings` and `plots` (each with `name`, `line`, `color`, `css`, `width`, `value`). Next to `rows` there are also `trying`, `full` and `panes`. TypeScript users can not reach these without a cast.

**Wanted.** The `Indicator` type and the return type of `indicators()` list every field, each with a one-line comment that says what it is.

**Where.** `index.d.ts` (near line 59). The fields are written in `indicators_json` in `crates/chart-core/src/indicators/mod.rs`. Copy the meaning from the comments there.

**Check.** In `examples/typescript`, read `chart.indicators().rows[0].plots[0].value` with no cast and run `npm run build` in that folder. It must compile in strict mode.

**Out of scope.** Changing what the chart returns.

---

## 3. Give the `chartalert` event a type

Labels: `good first issue`, `types`

**Today.** A price alert fires `chartalert` on `chart.element` with the message in `event.detail` (`index.js` line 64). TypeScript sees a plain `Event`, so `event.detail` is an error.

**Wanted.** `chart.element.addEventListener('chartalert', event => event.detail)` compiles, and `detail` is a `string`.

**Where.** `index.d.ts`. One way is a small interface for the element with typed `addEventListener` overloads. Another is a `declare global` block that adds `chartalert` to `HTMLElementEventMap`. Pick the one that does not change types for people who do not use the event, and say why in the pull request.

**Check.** Add the listener to `examples/typescript/src/main.ts` and build it. Add one line about the event type to the API page of the website.

---

## 4. Write a comment for every member of `index.d.ts`

Labels: `good first issue`, `types`

**Today.** Only `Candle.time` has a comment. An editor shows no help text for the options and methods.

**Wanted.** Each option and each method has a short comment in plain words. Say the unit where there is one: CSS pixels, UTC milliseconds, bar index.

**Where.** `index.d.ts`. The README and the API page of the website already describe each member. Use the same meaning.

**Check.** Open `examples/typescript/src/main.ts` in an editor and hover over `chart.prepend`. The help text shows up. `npm run build` in that folder still passes.

**Out of scope.** Changing any type.

---

## 5. Let the host set the color of signal marks

Labels: `help wanted`, `api`

**Today.** Signal marks are drawn in `index.js` (near line 81) with a fixed color `#ffca64` and a fixed font. A host with a light theme can not change them.

**Wanted.** A way to set the color. First write in the issue which way you suggest: a new optional `signal` color in `Theme`, or an option of `createChart`. Wait for a yes from the maintainer, then build it.

**Where.** `index.js`, `index.d.ts`, README, the API page, `tests/chart.mjs`.

**Check.** A browser test sets the color, adds the `ma_cross` indicator and reads a pixel of a mark from the overlay canvas.

---

## 6. Read candles and indicator values from code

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

## 7. Make the WebAssembly file smaller still

Labels: `help wanted`, `performance`

**Today.** `pkg/lemma_charts_bg.wasm` is 1,551,271 bytes. With gzip it is about 545 kB, with brotli about 410 kB. It was 4,628,415 bytes before two changes: the WebGL2 path is now written by hand and no longer comes from `wgpu`, and the other crates are built for size.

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

## 8. Add an indicator script

Labels: `good first issue`

**Today.** There are eight built-in indicators. Each is a short Rhai script.

**Wanted.** One more well-known indicator, for example a weighted moving average, Donchian channels or the Williams %R. One indicator in one pull request.

**Where.** A new file in `crates/chart-core/src/indicators/scripts`, one new entry in `BUILT_IN` in `crates/chart-core/src/indicators/script.rs` (the list has a fixed length, so raise the number), the list in the README and the indicators page of the website.

**Check.** A Rust test that compares a few values with numbers worked out by hand. `cargo test --locked --workspace`, then `npm run build` and add it in the playground.

---

## 9. Let the Cmd key turn the magnet around on a Mac

Labels: `good first issue`

**Today.** While drawing, holding Ctrl turns the magnet around for one point. The toolbar hint says "Hold Ctrl or Cmd", and the engine comment says the same. But `index.js` only passes `e.ctrlKey` to `engine.drawing_keys`, so Cmd does nothing.

**Wanted.** Cmd works like Ctrl for the magnet.

**Where.** `index.js`, the two calls to `engine.drawing_keys` in `interactions()` (in the `pointerdown` and `pointermove` handlers). Pass `e.ctrlKey || e.metaKey`.

**Check.** In `tests/chart.mjs`, place a trend line point with the Meta key held and the magnet off. The saved price of that point must be a high, low, open or close of the candle under it. Run `npm run build` and `node tests/chart.mjs`.

---

## 10. Use less memory while a big history loads

Labels: `help wanted`, `performance`

**Today.** After one million candles are loaded, the WebAssembly memory of the page is about 158 MB. The candles themselves need about 48 MB. The rest is copies that are made on the way in and thrown away after: the browser copies the input array into WebAssembly memory, `write` in `crates/chart-web/src/lib.rs` builds a `Vec<Bar>` from it, and then `Series::from_bars` builds its own columns and the levels of joined bars. WebAssembly memory can grow but never shrinks, so the page keeps the highest size for as long as it lives.

**Wanted.** A lower highest size for a big `setData` call, with the same checks of the data (a bad candle must still leave the old data in place).

**Ideas to measure.**

- Check the input and build the series in one pass, with no `Vec<Bar>` in between.
- Take the data in pieces, so no copy of the full input is needed inside WebAssembly memory.

**Where.** `write` in `crates/chart-web/src/lib.rs`, `Series::from_bars` in `crates/chart-core/src/series.rs`, `Timeframes::set` in `crates/chart-core/src/timeframes.rs`, and `pack` in `index.js`.

**Check.** Rust tests for the series stay green and a new one covers a bad candle in the middle of a batch. Then run `node benchmarks/run.mjs --only memory,initial --libs lemma` before and after, and put the two memory tables in the pull request.
