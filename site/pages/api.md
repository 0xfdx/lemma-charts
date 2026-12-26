# API reference

Everything the package exports, in one page. The types are in [`index.d.ts`]({{repo}}/blob/main/index.d.ts) and ship with the package.

Units used on this page:

- **Time** is UTC milliseconds, like `Date.now()`.
- **Positions and sizes** are CSS pixels, counted from the top left corner of the chart.
- **Bar index** counts candles from 0, the oldest loaded candle.

## createChart

```ts
createChart(container: HTMLElement, options?: Options): Promise<Chart>
```

Makes a chart inside `container` and resolves when it is ready to take data. The container must have a height.

The first call loads the WebAssembly file. Later calls reuse it. Each chart is independent: its own data, drawings, indicators and listeners.

It rejects when the browser has no WebGPU and no WebGL2, or when the WebAssembly file can not be loaded. It throws `RangeError: Invalid chart configuration` for an option that is out of range.

## Options

Every option can be left out.

| Option | Type | Starts as | Meaning |
| --- | --- | --- | --- |
| `intervalMs` | number | `60000` | Length of one loaded candle in milliseconds. A whole number above 0. |
| `decimals` | number | `2` | Digits after the point in prices. From 0 to 12. |
| `data` | `Data` | none | Candles to show right away. Same as calling `setData` after. |
| `theme` | `Theme` | dark colors | Colors. See [Theme](#theme). |
| `controls` | boolean | `true` | Show the built-in toolbar: timeframes, drawing tools, indicators. `false` leaves only the chart. |
| `timeframes` | number[] | 1m, 5m, 15m, 1h, 4h, 1d | The timeframes to offer, in milliseconds. Only whole multiples of `intervalMs` are kept. `[]` offers `intervalMs` only. To keep the ones the user made, pass the list from the `timeframeschange` event. |
| `indicatorTemplates` | `IndicatorTemplate[]` | none | Indicator templates for the built-in toolbar to offer: `{ name, indicators }`, where `indicators` is text from `saveIndicators()`. See [Events](#events) to keep the ones the user saves. |
| `autoScroll` | boolean | `true` | Follow the newest candle when new data comes in. |
| `chartShift` | boolean | `false` | Keep empty room to the right of the newest candle. |
| `maxBars` | number | `0` | When more candles than this pile up from live updates, old ones far to the left are dropped. `0` keeps all. Candles given in one `setData` call are always kept. |
| `reducedMotion` | boolean | from the system setting | `true` keeps things still that move only to be seen: the scroll marker does not beat when it shows itself. The chart still slides on after a flick. |
| `label` | string | `'Candlestick chart'` | The name screen readers say for the chart. |
| `forceWebGL` | boolean | `false` | Use WebGL2 even when WebGPU works. For testing. |
| `wasm` | string, URL or `WebAssembly.Module` | found by itself | Where the WebAssembly file is. Only the first chart on a page reads it. |

## Data types

### Candle

```ts
interface Candle {
  time: number;   // start of the candle, UTC milliseconds
  open: number;
  high: number;
  low: number;
  close: number;
  volume?: number; // zero or more; 0 when left out
}
```

### Data

```ts
type Data = readonly Candle[] | Float64Array;
```

A `Float64Array` holds six numbers for each candle, in this order: time, open, high, low, close, volume.

### Source

```ts
interface Source {
  load(options: { signal: AbortSignal }): Data | Promise<Data>;
  subscribe?(push: (bar: Candle) => void, options: { signal: AbortSignal }):
    void | Dispose | Promise<void | Dispose>;
}
```

`load` returns the history. `subscribe` is called after the history is in. It calls `push` for each new or changed candle. The `signal` is aborted when the source is replaced or the chart is destroyed. A function returned from `subscribe` is called at that moment too.

### Theme

```ts
interface Theme {
  background: number; // each color is 0xRRGGBB
  grid: number;
  up: number;         // rising candles
  down: number;       // falling candles
  crosshair: number;
  text: number;
  hollow?: boolean;   // true draws rising candles as outlines
}
```

### Viewport

```ts
interface Viewport {
  width: number;    // width of the candle area, without the price scale
  height: number;   // height of the price pane, without indicator panes and the time scale
  from: number;     // time of the first candle on screen
  to: number;       // time of the last candle on screen
  count: number;    // how many candles are loaded at the shown timeframe
  barWidth: number; // width of one candle
  right: number;    // bar index at the right edge; can have a fraction
}
```

`from` and `to` are `NaN` while the chart has no candles.

### Other types

`Dispose` is `() => void`, a function that undoes something. `Plugin` is `(chart: Chart) => void | Dispose`. `Overlay` is `(ctx: CanvasRenderingContext2D, chart: Chart) => void`.

## Chart: data

| Member | Returns | What it does |
| --- | --- | --- |
| `setData(data)` | number | Replaces all candles and shows the newest. Returns how many were loaded. Throws if a candle is not valid; the old data then stays. |
| `prepend(data)` | number | Adds older candles in front. The view stays on the same candles. Returns how many were added. Candles that are not older than the oldest loaded one are skipped. |
| `update(bar)` | boolean | Same time as the newest candle: replaces it. Later time: adds it. Older time: does nothing and returns `false`. |
| `tick(time, price, volume?)` | boolean | Adds one price. The chart puts it into the candle that `time` falls in. Throws `TypeError: Invalid tick` for a bad value. |
| `setSource(source)` | Promise | Stops the current source, loads the new one and subscribes to it. `null` only stops. Rejects if `load` fails; the old data then stays. |

## Chart: view

| Member | Returns | What it does |
| --- | --- | --- |
| `viewport()` | `Viewport` | What is on screen now. |
| `pan(dx)` | nothing | Moves the view by `dx` pixels. A positive number shows older candles. |
| `zoom(factor, x?)` | nothing | Makes candles wider (`factor` above 1) or thinner. The candle under `x` stays in place. `x` starts as the middle. |
| `reset()` | nothing | Goes back to the newest candles at the starting zoom. |
| `timeToX(time)` | number or undefined | Middle of the candle that `time` falls in. `undefined` if the chart can not place that time, for example when it has no candles. |
| `xToTime(x)` | number or undefined | Time of the candle under `x`. `undefined` if there is none. |
| `priceToY(price)` | number | The row of a price in the price pane. |
| `yToPrice(y)` | number | The price at a row. |
| `setTheme(theme)` | nothing | Changes the colors. |
| `invalidate()` | nothing | Asks for a new frame. Call it when data of your overlay changed. |
| `element` | HTMLDivElement | The element that takes pointer and key input. Listen for DOM events here. |

## Chart: timeframes and scrolling

| Member | Returns | What it does |
| --- | --- | --- |
| `timeframes` | number[] | The timeframes that can be shown, in milliseconds, from short to long. It changes when one is added or removed. |
| `timeframe()` | number | The timeframe shown now. |
| `setTimeframe(ms)` | nothing | Shows another timeframe. Throws `RangeError: Unsupported timeframe` if `ms` is not in `timeframes`. |
| `addTimeframe(ms)` | boolean | Adds a timeframe to `timeframes`, like 7 minutes: `420000`. `false` if it is there already. Throws `RangeError: Unsupported timeframe` if `ms` is not a whole multiple of `intervalMs`. |
| `removeTimeframe(ms)` | boolean | Takes a timeframe out of `timeframes`. `false` for `intervalMs`, for the timeframe shown now, and for one that is not in the list. |
| `scroll()` | object | `{ autoScroll, chartShift, fixedX, shiftX }`. The two positions are where the scroll markers sit. |
| `setAutoScroll(on)` | nothing | Follow the newest candle, or hold the view. |
| `setChartShift(on)` | nothing | Keep room to the right of the newest candle, or not. |

## Chart: indicators and scripts

| Member | Returns | What it does |
| --- | --- | --- |
| `addIndicator(name)` | number or undefined | Adds a built-in indicator or a registered script. Returns its id. `undefined` if the name is not known or the chart is full ({{limits.indicatorsOnChart}} indicators). |
| `setInputs(id, inputs)` | boolean | Sets the settings of an indicator, in the order the script declares them. `false` if a value is out of range. |
| `removeIndicator(id)` | boolean | Removes one indicator from the chart. |
| `indicators()` | `{ rows }` | The indicators on the chart with their names, settings and the value of each line at the bar under the pointer. |
| `registerIndicator(name, script)` | nothing | Saves a Rhai script under `name`. Throws with a plain message, like `Line 3: no function “smaa”. Did you mean sma?`, if the script is not valid. |
| `removeScript(name)` | boolean | Removes a script that was registered. |
| `scripts()` | array | All scripts: `{ name, title, about, source, custom, strategy }`. `custom` is `false` for built-in ones. `strategy` is `true` for signal scripts. |
| `signals(start?, end?)` | array | Signal marks for the bar indexes from `start` up to, but not including, `end`: `{ id, time, price, label }`. Starts as all bars. |
| `saveIndicators()` | string | The indicators on the chart as JSON text: a template. It holds the name of each script, its settings, the color and width of its lines, and its pane. |
| `restoreIndicators(json, options?)` | nothing | Puts the indicators of a template on the chart, in place of the ones it has. With `{ add: true }` they are added, and one that is on the chart with the same settings is left out. Either all of them go on or none: it throws with a plain message, like `This template has no indicators that can be used.`, and the chart keeps its indicators. A template that uses a registered script needs that script first. |

A signal on a candle that is still forming can go away again when the next price comes in.

## Chart: drawings

| Member | Returns | What it does |
| --- | --- | --- |
| `drawingTools` | array | The tool groups for a toolbar of your own: `{ name, tools }`. Each tool has `name`, `tool` (its number), `about`, `section`, `keys`, `code` and `shift`. |
| `setTool(number)` | nothing | Picks a drawing tool. `0` is the pointer. |
| `activeTool()` | number | The tool in use. `0` for the pointer. |
| `setMagnet(on)` | nothing | When on, a new point jumps to the nearest price of the candle. |
| `undo()` | boolean | Takes back the last change to the drawings. `false` if there was nothing to take back. |
| `redo()` | boolean | Does it again. |
| `removeSelected()` | boolean | Deletes the selected drawing. `false` if none is selected. |
| `saveDrawings()` | string | All drawings as JSON text. |
| `restoreDrawings(json)` | boolean | Replaces the drawings with saved ones. `false` if the text is not a valid drawings file; the drawings then stay as they were. |

## Chart: extend and clean up

| Member | Returns | What it does |
| --- | --- | --- |
| `addOverlay(draw)` | `Dispose` | Calls `draw(ctx, chart)` after each frame. The canvas is already scaled, so draw in CSS pixels. Call the returned function to remove it. |
| `use(plugin)` | `Dispose` | Runs `plugin(chart)` now. If the plugin returns a function, it runs when you call the returned function or when the chart is destroyed, whichever comes first. |
| `destroy()` | nothing | Stops the source, removes listeners and elements, and frees the memory of this chart. Safe to call more than once. |

After `destroy()`, methods that change the chart throw `Error: Chart destroyed`. Do not call the others either.

## Events

The chart fires these events of its own, on `chart.element`:

| Event | `event.detail` | When |
| --- | --- | --- |
| `chartalert` | The message, a string | The price reached an alert that the user drew on the chart. |
| `timeframeschange` | The new `timeframes` list | A timeframe was added or removed, by the user in the toolbar or by your code. |
| `indicatortemplateschange` | The templates of the toolbar, `IndicatorTemplate[]` | The user saved or deleted an indicator template in the toolbar. |

```js
chart.element.addEventListener('chartalert', event => console.log(event.detail));
```

The library keeps nothing after the page closes. To keep what the user made in the toolbar, save it when it changes and pass it back next time:

```js
const saved = key => JSON.parse(localStorage.getItem(key) ?? 'null') ?? undefined;
const chart = await createChart(element, {
  timeframes: saved('timeframes'),
  indicatorTemplates: saved('templates')
});
chart.element.addEventListener('timeframeschange', event =>
  localStorage.setItem('timeframes', JSON.stringify(event.detail)));
chart.element.addEventListener('indicatortemplateschange', event =>
  localStorage.setItem('templates', JSON.stringify(event.detail)));
```

`chart.element` also gets the normal DOM events, such as `pointermove` and `keydown`.

## Keys

When the chart has focus:

| Key | What it does |
| --- | --- |
| Esc | Back to the pointer, and nothing selected. |
| Delete or Backspace | Deletes the selected drawing. |
| Enter | Ends a drawing with many points, such as a path. |
| Arrow keys | Move the selected drawing: left and right by one bar, up and down by a small price step. |
| Left or Right arrow, nothing selected | Moves the chart to older or newer candles. |
| `+`, `=` or `-`, nothing selected | Zooms in or out around the middle of the chart. |
| Home, nothing selected | Goes back to the newest candles at the starting zoom. |
| Ctrl+Z or Cmd+Z | Undo. With Shift: redo. |
| Shift while drawing | Snaps a line to level, upright or 45 degrees. |
| Ctrl while drawing | Turns the magnet around for as long as it is held. |

Some tools have their own keys. They are on the [drawing tools page](../drawing-tools/).

## Package paths

| Import | What it is |
| --- | --- |
| `lemma-charts` | `createChart` and the types. |
| `lemma-charts/wasm` | The WebAssembly file, for tools that need its address. |

## Limits

| What | Limit |
| --- | --- |
| Indicators on one chart | {{limits.indicatorsOnChart}} |
| Indicator panes under the candles | {{limits.panes}} |
| Saved scripts in one chart | {{limits.savedScripts}} |
| Length of one script | {{limits.scriptCharacters}} characters |
| Drawings in one saved file | 10,000 |

## createChartLayout

```ts
createChartLayout(container: HTMLElement, options?: LayoutOptions): Promise<ChartLayout>
```

The layout takes the same options as `createChart`. Set `periods` to two available timeframes in milliseconds. The default uses the base interval and the next available interval. Use `charts[0]`, `charts[1]` or `activeChart` for individual chart methods.

- `setSource(source)` loads once and streams to both panes. Pass `null` to disconnect. For separate instruments, create the layout with `sameInstrument: false` and use each chart's own `setSource` instead. This keeps the time cursor and disables price, drawing and indicator links.
- `setData`, `prepend`, `update`, `tick` and `reset` apply to both panes and return nothing.
- `layout()` returns the current layout settings. Pass them as `options.layout` on another visit or change individual settings with `setLayout({split: 0.6})`. Save each chart's timeframe, drawings and indicators separately.
- `direction` accepts `columns` or `rows`. The first pane's `split` is between 0.2 and 0.8. Set `active` to 0 or 1 and `maximized` to show just the active pane. Below 640 CSS pixels only one pane is visible.
- `time`, `crosshair` and `band` start enabled. The time link also shares auto scroll and chart shift. Turn off the time link to drag the overview band.
- `drawings` and `indicators` start disabled. Enabling either link copies the first pane's settings to the second. Turning off drawing sync restores the second pane's independent drawings. Turning off indicator sync leaves the current indicators in both panes. Register custom scripts on both charts before linking.
- `destroy()` releases both charts and their subscriptions. Destroying either child also closes the layout.
