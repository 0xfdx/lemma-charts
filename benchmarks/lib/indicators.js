// Plain JavaScript moving averages and RSI.
//
// Two uses. First, a chart library with no built-in indicators needs host
// code like this, so the benchmark times it for those libraries. Second,
// the numbers are compared with the built-in indicators of Lemma Charts to
// check that both sides did the full work.
//
// Each maker returns `{values, push}`. `values` holds one number for each
// candle (NaN while there are too few candles). `push(close)` adds the
// value for one more candle without going over the old ones again.

/** Simple moving average: the mean of the last `length` closes. */
export function sma(closes, length) {
  const values = new Float64Array(closes.length).fill(NaN);
  let sum = 0;
  for (let i = 0; i < closes.length; i++) {
    sum += closes[i];
    if (i >= length) sum -= closes[i - length];
    if (i >= length - 1) values[i] = sum / length;
  }
  const window = Array.from(closes.slice(-length));
  return {
    values,
    push(close) {
      window.push(close);
      sum += close;
      if (window.length > length) sum -= window.shift();
      return window.length === length ? sum / length : NaN;
    }
  };
}

/** Exponential moving average. It starts from the simple mean of the first `length` closes. */
export function ema(closes, length) {
  const values = new Float64Array(closes.length).fill(NaN);
  const k = 2 / (length + 1);
  let value = NaN, sum = 0;
  for (let i = 0; i < closes.length; i++) {
    if (i < length) {
      sum += closes[i];
      if (i === length - 1) value = sum / length;
    } else value = closes[i] * k + value * (1 - k);
    if (i >= length - 1) values[i] = value;
  }
  return {values, push(close) { return value = close * k + value * (1 - k); }};
}

/** Relative strength index with Wilder smoothing, from 0 to 100. */
export function rsi(closes, length) {
  const values = new Float64Array(closes.length).fill(NaN);
  let rise = 0, fall = 0, last = closes[0];
  const point = () => rise + fall > 0 ? 100 * rise / (rise + fall) : 50;
  for (let i = 1; i < closes.length; i++) {
    const step = closes[i] - closes[i - 1];
    const up = Math.max(step, 0), down = Math.max(-step, 0);
    if (i <= length) {
      rise += up / length;
      fall += down / length;
    } else {
      rise = (rise * (length - 1) + up) / length;
      fall = (fall * (length - 1) + down) / length;
    }
    if (i >= length) values[i] = point();
    last = closes[i];
  }
  return {
    values,
    push(close) {
      const step = close - last;
      last = close;
      rise = (rise * (length - 1) + Math.max(step, 0)) / length;
      fall = (fall * (length - 1) + Math.max(-step, 0)) / length;
      return point();
    }
  };
}

export const makers = {sma, ema, rsi};
export const LENGTHS = {sma: 20, ema: 20, rsi: 14};
