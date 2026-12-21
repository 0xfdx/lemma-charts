# r/algotrading

**Status: notes only. On hold. Not posted.**

> **Hold this one.** This file was made with an AI tool. The live rules of r/algotrading could not be read by the tool. Copies of its wiki speak of "strict rules on self promotion" with bans, and nothing confirms an exception for free open-source tools. Read the [rules](https://www.reddit.com/r/algotrading/about/rules) and **ask the moderators before you post**. If they say yes, write the post yourself and use this file only as a list of facts. See [rules.md](rules.md).

## Angle from the launch plan

"A provider-independent financial charting library with custom data adapters". Readers here build their own tools and often need a chart that is not tied to one data vendor.

## Facts you can use

- It is free and under the Apache 2.0 license. There is nothing to sell.
- What it is: a chart for your own web app. You feed it candles from wherever you have them.
- What it is not: it does not connect to a broker or an exchange, it has no account, it places no orders and it does not backtest.
- A data source is an object with two functions, `load` and `subscribe`. Times are UTC milliseconds. Single prices go in with `chart.tick(time, price, volume)`.
- One-minute bars can be shown as 5m, 15m, 1h, 4h or 1d without loading again. Joined bars start on fixed UTC boundaries.
- 73 drawing tools. Drawings save to JSON, one set for each instrument.
- A script can mark bars where a condition is true. Code reads the marks with `chart.signals()`.
- A mark on the bar that is still forming can go away again when the next price comes in.
- One million one-minute bars: first picture in about 150 ms on an M1 Pro laptop. Method: https://0xfdx.github.io/lemma-charts/benchmarks/

Code samples are fine to copy:

```js
const source = {
  async load({ signal }) {
    return myHistory;                      // [{ time, open, high, low, close, volume }, ...]
  },
  subscribe(push, { signal }) {
    return myFeed.onBar(bar => push(bar)); // return a function that stops the feed
  }
};
await chart.setSource(source);
```

```
strategy("Crossings");
let fast = ema(close, 10);
let slow = ema(close, 30);
signal("Cross up", cross_up(fast, slow));
signal("Cross down", cross_down(fast, slow));
plot(fast, "Fast");
plot(slow, "Slow");
```

## Things to say with care

- The marks are only marks. Acting on them is the reader's own code and own risk.
- This is not trading advice. All examples use made-up data.
- Limits: a 0.x version, candlesticks only, times in UTC only, no log price scale, a download of about 570 kB with gzip.
