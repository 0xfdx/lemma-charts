// Made-up candles and a small data source for the examples.
//
// Every example folder has a copy of this file as `src/feed.js`, so a
// folder still works when you copy it out of the repository. Change the
// file here and run `node examples/verify.mjs --sync` to update the copies.
//
// Nothing here talks to a server. The prices come from a seed, so the same
// seed always gives the same candles.

/** Length of one candle: one minute, in milliseconds. */
export const INTERVAL_MS = 60_000;

/** The made-up instruments of the examples. Each one has its own seed. */
export const SYMBOLS = [
  {id: 'ALPHA', seed: 587, price: 140},
  {id: 'BETA', seed: 91, price: 62}
];

/**
 * Counters that the automatic check of the examples reads: how many feeds
 * are running now, and how many histories were loaded. Your own app does
 * not need this.
 */
const stats = globalThis.__lemmaExample ??= {active: 0, loads: 0};

/** A small random number maker. Returns numbers from 0 up to 1. */
function random(seed) {
  let state = seed % 2147483647 || 1;
  return () => (state = state * 16807 % 2147483647) / 2147483647;
}

/**
 * A data source for `chart.setSource()`.
 *
 * `load` returns `count` candles that end at the start of this minute.
 * `subscribe` then sends a price update every `everyMs` milliseconds. Each
 * sixth update starts a new candle.
 *
 * `onCount` is called with the number of candles after the history is
 * loaded and each time a new candle starts. The examples show that number
 * on the page.
 *
 * @param {{seed?: number, price?: number, count?: number, everyMs?: number, onCount?: (candles: number) => void}} [options]
 * @returns {{
 *   load(options: {signal: AbortSignal}): Promise<{time: number, open: number, high: number, low: number, close: number, volume: number}[]>,
 *   subscribe(push: (bar: {time: number, open: number, high: number, low: number, close: number, volume: number}) => void, options: {signal: AbortSignal}): () => void
 * }}
 */
export function createFeed({seed = 587, price = 140, count = 500, everyMs = 400, onCount} = {}) {
  const next = random(seed);
  let last, total = 0;
  return {
    async load({signal}) {
      // A real app would fetch here and pass `signal` to fetch().
      await new Promise(resolve => setTimeout(resolve, 30));
      if (signal.aborted) return [];
      stats.loads++;
      const end = Math.floor(Date.now() / INTERVAL_MS) * INTERVAL_MS;
      const bars = [];
      let close = price;
      for (let i = 0; i < count; i++) {
        const open = close;
        close = open + (price - open) * 0.01 + (next() - 0.5) * price * 0.01;
        bars.push({
          time: end - (count - 1 - i) * INTERVAL_MS,
          open,
          high: Math.max(open, close) + next() * price * 0.002,
          low: Math.min(open, close) - next() * price * 0.002,
          close,
          volume: 100 + Math.round(next() * 900)
        });
      }
      last = bars[bars.length - 1];
      total = bars.length;
      onCount?.(total);
      return bars;
    },
    subscribe(push, {signal}) {
      stats.active++;
      let updates = 0;
      const timer = setInterval(() => {
        const close = last.close + (next() - 0.5) * price * 0.004;
        const starts = ++updates % 6 === 0;
        last = starts
          ? {time: last.time + INTERVAL_MS, open: last.close, high: Math.max(last.close, close),
            low: Math.min(last.close, close), close, volume: 10}
          : {...last, high: Math.max(last.high, close), low: Math.min(last.low, close), close,
            volume: last.volume + 10};
        push(last);
        if (starts) onCount?.(++total);
      }, everyMs);
      // The chart calls this when the feed is replaced or the chart is destroyed.
      return () => {
        clearInterval(timer);
        stats.active--;
      };
    }
  };
}
