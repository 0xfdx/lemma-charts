// Made-up price data for the benchmark. The same seed always gives the
// same numbers, in the browser and in Node. Every chart library in the
// benchmark gets its data from this one file.

/** A small random number maker (mulberry32). Returns numbers from 0 up to 1. */
export function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export const START_MS = Date.UTC(2024, 0, 1);
export const STEP_MS = 60_000;

/**
 * Make `count` one-minute candles. The result is one Float64Array with six
 * numbers for each candle: time, open, high, low, close, volume. Time is in
 * UTC milliseconds.
 */
export function candles(count, seed = 1) {
  const next = rng(seed);
  const out = new Float64Array(count * 6);
  let price = 100;
  for (let i = 0; i < count; i++) {
    const open = price;
    // A small step up or down, with a weak pull back to 100 so the price
    // stays in a sane range over a million candles.
    price = open * (1 + (next() - 0.5) * 0.004) + (100 - open) * 0.0005;
    const close = price;
    const high = Math.max(open, close) * (1 + next() * 0.001);
    const low = Math.min(open, close) * (1 - next() * 0.001);
    out.set([START_MS + i * STEP_MS, open, high, low, close, 100 + next() * 900], i * 6);
  }
  return out;
}

/**
 * Make `count` single price updates that follow the candles. Each update
 * moves the clock forward by `stepMs`, so a new one-minute candle starts
 * every `60000 / stepMs` updates. The result has three numbers for each
 * update: time, price, volume.
 */
export function ticks(count, lastTime, lastClose, stepMs, seed = 2) {
  const next = rng(seed);
  const out = new Float64Array(count * 3);
  let price = lastClose;
  for (let i = 0; i < count; i++) {
    price *= 1 + (next() - 0.5) * 0.0008;
    out.set([lastTime + STEP_MS + i * stepMs, price, 1 + Math.floor(next() * 9)], i * 3);
  }
  return out;
}

/**
 * Turn single price updates into candles, the way a host app must do it for
 * a chart library that only takes whole candles. Call `add` for each update.
 * It returns the candle that changed.
 */
export function tickBars(stepMs = STEP_MS) {
  let bar = null;
  return {
    add(time, price, volume) {
      const start = Math.floor(time / stepMs) * stepMs;
      if (!bar || start > bar.time) {
        bar = {time: start, open: price, high: price, low: price, close: price, volume};
      } else {
        if (price > bar.high) bar.high = price;
        if (price < bar.low) bar.low = price;
        bar.close = price;
        bar.volume += volume;
      }
      return bar;
    },
    last: () => bar
  };
}

/** A short fingerprint of the data, to prove two runs used the same input. */
export function checksum(values) {
  const bytes = new Uint8Array(values.buffer, values.byteOffset, values.byteLength);
  let hash = 0x811c9dc5;
  for (let i = 0; i < bytes.length; i++) {
    hash ^= bytes[i];
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return hash.toString(16).padStart(8, '0');
}

/** Read one candle out of the packed array. */
export function candleAt(data, i) {
  const o = i * 6;
  return {time: data[o], open: data[o + 1], high: data[o + 2], low: data[o + 3], close: data[o + 4], volume: data[o + 5]};
}
