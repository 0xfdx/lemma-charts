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
export interface IndicatorTemplate {
  name: string;
  /** Text from `saveIndicators()`. */
  indicators: string;
}
export interface Options {
  intervalMs?: number;
  decimals?: number;
  maxBars?: number;
  autoScroll?: boolean;
  controls?: boolean;
  chartShift?: boolean;
  timeframes?: readonly number[];
  indicatorTemplates?: readonly IndicatorTemplate[];
  reducedMotion?: boolean;
  label?: string;
  forceWebGL?: boolean;
  theme?: Theme;
  wasm?: string | URL | WebAssembly.Module;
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
  addTimeframe(ms:number): boolean;
  removeTimeframe(ms:number): boolean;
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
  saveIndicators(): string;
  restoreIndicators(json: string, options?: {add?: boolean}): void;
  addOverlay(draw: Overlay): Dispose;
  use(plugin: Plugin): Dispose;
  invalidate(): void;
  destroy(): void;
}
export function createChart(container: HTMLElement, options?: Options): Promise<Chart>;

export interface LayoutState {
  direction: 'columns' | 'rows';
  split: number;
  active: 0 | 1;
  maximized: boolean;
  time: boolean;
  crosshair: boolean;
  band: boolean;
  drawings: boolean;
  indicators: boolean;
}
export interface LayoutOptions extends Options {
  periods?: readonly [number,number];
  layout?: Partial<LayoutState>;
  sameInstrument?: boolean;
}
export interface ChartLayout {
  readonly charts: readonly [Chart,Chart];
  readonly activeChart: Chart;
  layout(): LayoutState;
  setLayout(layout: Partial<LayoutState>): void;
  setSource(source: Source | null): Promise<void>;
  setData(rows: Data): void;
  prepend(rows: Data): void;
  update(bar: Candle): void;
  tick(time:number, price:number, volume?:number): void;
  reset(): void;
  destroy(): void;
}
export function createChartLayout(container: HTMLElement, options?: LayoutOptions): Promise<ChartLayout>;
