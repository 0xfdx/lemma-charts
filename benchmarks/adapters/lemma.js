// Lemma Charts, used through its public API only (index.js).
import {createChart} from '/lemma/index.js';
import init from '/lemma/pkg/lemma_charts.js';
import {COLORS, hex} from './theme.js';
import {LENGTHS} from '../lib/indicators.js';

export const info = {
  id: 'lemma',
  name: 'Lemma Charts',
  version: 'this checkout',
  drawsWith: 'GPU (WebGPU, or WebGL2 when WebGPU is missing)',
  nativeTicks: true,
  nativeIndicators: true,
  nativeDrawings: true
};

/** `packed` keeps the Float64Array. `objects` makes one object for each candle. */
export function prepare(data, format = 'objects') {
  if (format === 'packed') return data;
  const rows = new Array(data.length / 6);
  for (let i = 0, o = 0; i < rows.length; i++, o += 6) {
    rows[i] = {time: data[o], open: data[o + 1], high: data[o + 2], low: data[o + 3], close: data[o + 4], volume: data[o + 5]};
  }
  return rows;
}

export async function create(el, {follow = false, webgl = false, decimals = 2, variant = 'default'} = {}) {
  if (variant === 'webgl2') webgl = true;
  const chart = await createChart(el, {
    controls: false,
    autoScroll: follow,
    decimals,
    forceWebGL: webgl,
    reducedMotion: true,
    theme: {background: hex(COLORS.background), grid: hex(COLORS.grid), up: hex(COLORS.up),
      down: hex(COLORS.down), crosshair: hex(COLORS.text), text: hex(COLORS.text)}
  });
  // The chart draws on the first canvas. If that canvas gives back a
  // WebGPU context, WebGPU is in use. If not, it is WebGL2.
  const backend = el.querySelector('canvas').getContext('webgpu') ? 'webgpu' : 'webgl2';
  const indicators = new Map();
  return {
    backend,
    element: chart.element,
    setData(rows, window) {
      chart.setData(rows);
      if (window) this.setWindow(window.from, window.to);
    },
    setWindow(from, to) {
      // The public API moves the view with zoom and pan. First make the
      // bars the right width, then slide the right edge to `to`.
      let v = chart.viewport();
      chart.zoom(v.width / (to - from) / v.barWidth, v.width);
      v = chart.viewport();
      chart.pan((v.right - to) * v.barWidth);
    },
    window() {
      const v = chart.viewport();
      return {from: v.right - v.width / v.barWidth, to: v.right};
    },
    update: bar => chart.update(bar),
    tick: (time, price, volume) => chart.tick(time, price, volume),
    count: () => chart.viewport().count,
    /** Read the newest candle back through a signal script. Do this after timing only. */
    last() {
      const n = chart.viewport().count;
      chart.registerIndicator('bench_last', 'strategy("Last"); signal("x", above(close, 0));');
      const id = chart.addIndicator('bench_last');
      const [mark] = chart.signals(n - 1, n);
      chart.removeIndicator(id);
      chart.removeScript('bench_last');
      return mark ? {time: mark.time, close: mark.price} : null;
    },
    indicator: {
      add(kind) {
        const id = chart.addIndicator(kind);
        if (id == null) throw new Error('Indicator not added: ' + kind);
        chart.setInputs(id, [LENGTHS[kind]]);
        indicators.set(kind, id);
      },
      // The built-in indicator follows the candles on its own.
      update: bar => chart.update(bar),
      /** The value at the newest candle, as the chart shows it in its legend. */
      value(kind) {
        const row = chart.indicators().rows.find(row => row.id === indicators.get(kind));
        return row ? Number(row.plots[0].value) : null;
      }
    },
    drawings: {
      /** `lines` is a list of [time1, price1, time2, price2]. */
      add(lines) {
        const json = JSON.stringify({version: 2, drawings: lines.map(line => [1, ...line])});
        if (!chart.restoreDrawings(json)) throw new Error('Drawings refused');
      },
      count: () => JSON.parse(chart.saveDrawings()).drawings.length,
      canSelect: true,
      point: line => ({x: (chart.timeToX(line[0]) + chart.timeToX(line[2])) / 2,
        y: (chart.priceToY(line[1]) + chart.priceToY(line[3])) / 2}),
      hasSelection: () => chart.removeSelected()
    },
    /** Size of the WebAssembly memory. It can grow but it never gets smaller. */
    async wasmBytes() {
      return (await init()).memory.buffer.byteLength;
    },
    destroy: () => chart.destroy()
  };
}
