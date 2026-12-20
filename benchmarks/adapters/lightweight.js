// TradingView Lightweight Charts, standalone production build from npm.
import {createChart, CandlestickSeries, LineSeries, version}
  from '/vendor/lightweight-charts/dist/lightweight-charts.standalone.production.mjs';
import {COLORS} from './theme.js';
import {makers, LENGTHS} from '../lib/indicators.js';

export const info = {
  id: 'lightweight',
  name: 'Lightweight Charts',
  version: version(),
  drawsWith: 'Canvas 2D',
  nativeTicks: false,
  nativeIndicators: false,
  nativeDrawings: false
};

const toRow = (t, o, h, l, c) => ({time: t / 1000, open: o, high: h, low: l, close: c});

/** The library takes one object for each candle, with the time in seconds. */
export function prepare(data) {
  const rows = new Array(data.length / 6);
  for (let i = 0, o = 0; i < rows.length; i++, o += 6) {
    rows[i] = toRow(data[o], data[o + 1], data[o + 2], data[o + 3], data[o + 4]);
  }
  return rows;
}

/**
 * `variant` "dense" lets the chart show more than two bars for each pixel
 * and turns on the library's own way to join bars that are too thin to
 * see ("conflation"). With the default settings the chart stops zooming
 * out at half a pixel for each bar.
 */
export async function create(el, {follow = false, variant = 'default'} = {}) {
  const dense = variant === 'dense' ? {minBarSpacing: 0.0005, enableConflation: true}
    : variant === 'dense-precomputed' ? {minBarSpacing: 0.0005, enableConflation: true, precomputeConflationOnInit: true} : {};
  const chart = createChart(el, {
    width: el.clientWidth,
    height: el.clientHeight,
    layout: {background: {color: COLORS.background}, textColor: COLORS.text},
    grid: {vertLines: {color: COLORS.grid}, horzLines: {color: COLORS.grid}},
    timeScale: {timeVisible: true, secondsVisible: false, shiftVisibleRangeOnNewBar: follow, ...dense}
  });
  const series = chart.addSeries(CandlestickSeries, {
    upColor: COLORS.up, downColor: COLORS.down, borderVisible: false,
    wickUpColor: COLORS.up, wickDownColor: COLORS.down
  });
  const scale = chart.timeScale();
  const lines = new Map();
  let count = 0, lastTime = null;
  return {
    backend: 'canvas2d',
    element: el,
    setData(rows, window) {
      series.setData(rows);
      count = rows.length;
      lastTime = rows.length ? rows[rows.length - 1].time * 1000 : null;
      if (window) this.setWindow(window.from, window.to);
    },
    // Bar number i is drawn around the whole number i, so half a bar is
    // taken off both ends to show the bars from `from` up to `to`.
    setWindow: (from, to) => scale.setVisibleLogicalRange({from: from - 0.5, to: to - 0.5}),
    window() {
      const range = scale.getVisibleLogicalRange();
      return range && {from: range.from + 0.5, to: range.to + 0.5};
    },
    update(bar) {
      series.update(toRow(bar.time, bar.open, bar.high, bar.low, bar.close));
      if (bar.time !== lastTime) count++;
      lastTime = bar.time;
      return true;
    },
    count: () => count,
    last() {
      const row = series.dataByIndex(count - 1);
      return row ? {time: row.time * 1000, close: row.close} : null;
    },
    indicator: {
      /** Host code works out the values. The library draws them as a line. */
      add(kind, closes, times) {
        const made = makers[kind](closes, LENGTHS[kind]);
        const points = [];
        for (let i = 0; i < closes.length; i++) {
          if (!Number.isNaN(made.values[i])) points.push({time: times[i] / 1000, value: made.values[i]});
        }
        const line = chart.addSeries(LineSeries, {color: COLORS.line, lineWidth: 1,
          priceLineVisible: false, lastValueVisible: false}, kind === 'rsi' ? 1 : 0);
        line.setData(points);
        lines.set(kind, {line, made, value: made.values[closes.length - 1]});
      },
      update(bar) {
        series.update(toRow(bar.time, bar.open, bar.high, bar.low, bar.close));
        count++;
        lastTime = bar.time;
        for (const item of lines.values()) {
          item.value = item.made.push(bar.close);
          item.line.update({time: bar.time / 1000, value: item.value});
        }
      },
      value: kind => lines.get(kind)?.value ?? null
    },
    drawings: null,
    destroy: () => chart.remove()
  };
}
