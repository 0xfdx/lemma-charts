// Apache ECharts, minified ES module build from npm, canvas renderer.
// The setup follows the official "Large Scale Candlestick" example:
// one dataset, a category axis, an inside data zoom and default
// large-data settings. https://echarts.apache.org/examples/en/editor.html?c=candlestick-large
import * as echarts from '/vendor/echarts/dist/echarts.esm.min.mjs';
import {COLORS} from './theme.js';
import {makers, LENGTHS} from '../lib/indicators.js';

export const info = {
  id: 'echarts',
  name: 'Apache ECharts',
  version: echarts.version,
  drawsWith: 'Canvas 2D',
  nativeTicks: false,
  nativeIndicators: false,
  nativeDrawings: false
};

/** One row for each candle: time, open, high, low, close. */
export function prepare(data) {
  const rows = new Array(data.length / 6);
  for (let i = 0, o = 0; i < rows.length; i++, o += 6) {
    rows[i] = [data[o], data[o + 1], data[o + 2], data[o + 3], data[o + 4]];
  }
  return rows;
}

const clock = value => new Date(Number(value)).toISOString().slice(11, 16);

export async function create(el) {
  const chart = echarts.init(el, null, {renderer: 'canvas', width: el.clientWidth, height: el.clientHeight});
  let rows = [], finished = null, dirty = false, extra = [];
  let range = null;
  const candle = {
    type: 'candlestick',
    encode: {x: 0, y: [1, 4, 3, 2]},
    itemStyle: {color: COLORS.up, color0: COLORS.down, borderColor: COLORS.up, borderColor0: COLORS.down}
  };
  const base = () => ({
    animation: false,
    backgroundColor: COLORS.background,
    grid: {left: 8, right: 76, top: 8, bottom: 28},
    dataset: {source: rows},
    xAxis: {type: 'category', axisLine: {lineStyle: {color: COLORS.grid}},
      axisLabel: {color: COLORS.text, formatter: clock}, splitLine: {show: false}},
    yAxis: [{scale: true, position: 'right', axisLabel: {color: COLORS.text},
      splitLine: {lineStyle: {color: COLORS.grid}}},
      {scale: true, position: 'left', show: false}],
    dataZoom: [{type: 'inside', ...(range ? {startValue: range.from, endValue: range.to - 1} : {})}],
    series: [candle, ...extra]
  });
  /** Resolves when ECharts says all drawing is done, also the drawing in pieces. */
  const waitFinished = () => finished ??= new Promise(resolve => {
    const done = () => { chart.off('finished', done); finished = null; resolve(); };
    chart.on('finished', done);
  });
  /** A host calls this once in each frame, so many updates cost one setOption. */
  function flush() {
    if (!dirty) return;
    dirty = false;
    waitFinished();
    chart.setOption({dataset: {source: rows}, series: [{}, ...extra.map(item => ({data: item.data}))]});
  }
  return {
    backend: 'canvas2d',
    element: el,
    /** The window goes into the same option as the data, so ECharts draws once. */
    setData(next, window) {
      rows = next;
      range = window ?? null;
      waitFinished();
      chart.setOption(base(), true);
    },
    settled: () => finished ?? Promise.resolve(),
    /** True while ECharts still has pieces of the last change to draw. */
    pending: () => finished != null,
    setWindow(from, to) {
      range = {from, to};
      waitFinished();
      chart.dispatchAction({type: 'dataZoom', dataZoomIndex: 0, startValue: from, endValue: to - 1});
    },
    window() {
      const zoom = chart.getOption().dataZoom[0];
      return {from: zoom.startValue, to: zoom.endValue + 1};
    },
    /** New data goes in with setOption. That is the documented way. */
    update(bar) {
      const row = [bar.time, bar.open, bar.high, bar.low, bar.close];
      if (rows.length && rows[rows.length - 1][0] === bar.time) rows[rows.length - 1] = row;
      else rows.push(row);
      dirty = true;
      return true;
    },
    flush,
    count: () => rows.length,
    last() {
      const row = rows[rows.length - 1];
      return row ? {time: row[0], close: row[4]} : null;
    },
    indicator: {
      /** Host code works out the values. The library draws them as a line. */
      add(kind, closes) {
        const made = makers[kind](closes, LENGTHS[kind]);
        const data = Array.from(made.values, value => Number.isNaN(value) ? '-' : value);
        extra.push({type: 'line', name: kind, data, made, showSymbol: false, yAxisIndex: kind === 'rsi' ? 1 : 0,
          lineStyle: {width: 1, color: COLORS.line}, value: made.values[closes.length - 1]});
        waitFinished();
        chart.setOption({series: [{}, ...extra.map(({made, value, ...rest}) => rest)]});
      },
      update(bar) {
        rows.push([bar.time, bar.open, bar.high, bar.low, bar.close]);
        for (const item of extra) {
          item.value = item.made.push(bar.close);
          item.data.push(item.value);
        }
        dirty = true;
        flush();
      },
      value: kind => extra.find(item => item.name === kind)?.value ?? null
    },
    drawings: {
      /** Mark lines are fixed notes on the chart. The user can not select or move them. */
      add(lines) {
        const start = rows[0][0], step = rows[1][0] - start;
        const at = time => Math.round((time - start) / step);
        waitFinished();
        chart.setOption({series: [{markLine: {silent: true, symbol: 'none', animation: false,
          lineStyle: {color: COLORS.line, type: 'solid', width: 1}, label: {show: false},
          data: lines.map(([t1, p1, t2, p2]) => [{coord: [at(t1), p1]}, {coord: [at(t2), p2]}])}}]});
        this.total = lines.length;
      },
      total: 0,
      count() { return this.total; },
      canSelect: false
    },
    destroy: () => chart.dispose()
  };
}
