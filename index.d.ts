export interface Candle {
  /** Unix milliseconds at the start of the candle. */
  time: number;
  open: number;
  high: number;
  low: number;
  close: number;
  volume?: number;
}
export type Data = readonly Candle[] | Float64Array;
export type Dispose = () => void;
export interface Source {
  load(options: {signal: AbortSignal}): Data | Promise<Data>;
  subscribe?(push: (bar: Candle) => void, options: {signal: AbortSignal}):
    void | Dispose | Promise<void | Dispose>;
}
export interface Theme {
  background: number;
  grid: number;
  up: number;
  down: number;
  crosshair: number;
  text: number;
  hollow?: boolean;
}
export interface Options {
  /** Length of one loaded candle in milliseconds, a whole number above 0. Starts as 60000. */
  intervalMs?: number;
  /** Digits after the point in prices, from 0 to 12. Starts as 2. */
  decimals?: number;
  /** When more candles than this pile up from live updates, old ones far to the left are dropped. 0 (the start) keeps all; candles given in one setData call are always kept. */
  maxBars?: number;
  /** Follow the newest candle when new data comes in. Starts as true. */
  autoScroll?: boolean;
  /** Show the built-in toolbar (timeframes, drawing tools, indicators). false leaves only the chart. Starts as true. */
  controls?: boolean;
  /** Keep empty room to the right of the newest candle. Starts as false. */
  chartShift?: boolean;
  /** The timeframes to offer, in milliseconds. Only whole multiples of intervalMs are kept; [] offers intervalMs only. Starts as 1m, 5m, 15m, 1h, 4h, 1d. */
  timeframes?: readonly number[];
  /** true turns off sliding after a flick and other motion. Starts from the system setting. */
  reducedMotion?: boolean;
  /** The name screen readers say for the chart. Starts as 'Candlestick chart'. */
  label?: string;
  /** Use WebGL2 even when WebGPU works. For testing. Starts as false. */
  forceWebGL?: boolean;
  /** Colors. Starts as the dark colors. See Theme. */
  theme?: Theme;
  /** Where the WebAssembly file is. Only the first chart on a page reads it; by itself it is found automatically. */
  wasm?: string | URL | WebAssembly.Module;
  /** Candles to show right away. Same as calling setData after. */
  data?: Data;
}
export interface Viewport {
  width: number;
  height: number;
  from: number;
  to: number;
  count: number;
  barWidth: number;
  right: number;
}
export interface DrawingTool {
  name: string;
  tool: number;
  about: string;
  section: string;
  code: string;
  shift: boolean;
  keys: string;
}
export interface Indicator {
  id: number;
  name: string;
  script: string;
  inputs: {name:string; value:number; least:number; most:number; whole:boolean}[];
}
export type Plugin = (chart: Chart) => void | Dispose;
export type Overlay = (ctx: CanvasRenderingContext2D, chart: Chart) => void;
export interface Chart {
  readonly timeframes: readonly number[];
  timeframe(): number;
  setTimeframe(ms:number): void;
  scroll(): {autoScroll:boolean; chartShift:boolean; fixedX:number; shiftX:number};
  setAutoScroll(on:boolean):void;
  setChartShift(on:boolean):void;
  removeScript(name:string):boolean;
  scripts(): {name:string;title:string;about:string;source:string;custom:boolean;strategy:boolean}[];
  signals(start?:number,end?:number): {id:number;time:number;label:string;price:number}[];
  readonly element: HTMLDivElement;
  readonly drawingTools: {name:string; tools:DrawingTool[]}[];
  setSource(source: Source | null): Promise<void>;
  setData(data: Data): number;
  prepend(data: Data): number;
  update(bar: Candle): boolean;
  tick(time: number, price: number, volume?: number): boolean;
  setTheme(theme: Theme): void;
  viewport(): Viewport;
  timeToX(time: number): number | undefined;
  xToTime(x: number): number | undefined;
  priceToY(price: number): number;
  yToPrice(y: number): number;
  zoom(factor: number, x?: number): void;
  pan(dx: number): void;
  reset(): void;
  setTool(id: number): void;
  activeTool(): number;
  setMagnet(on: boolean): void;
  undo(): boolean;
  redo(): boolean;
  removeSelected(): boolean;
  saveDrawings(): string;
  restoreDrawings(json: string): boolean;
  addIndicator(name: string): number | undefined;
  setInputs(id: number, inputs: number[] | Float64Array): boolean;
  removeIndicator(id: number): boolean;
  registerIndicator(name: string, script: string): void;
  indicators(): {rows: Indicator[]};
  addOverlay(draw: Overlay): Dispose;
  use(plugin: Plugin): Dispose;
  invalidate(): void;
  destroy(): void;
}
export function createChart(container: HTMLElement, options?: Options): Promise<Chart>;
