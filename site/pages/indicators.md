# Technical indicators

Lemma Charts has {{indicator_count}} built-in indicators and {{signal_count}} signal examples. Each one is a short script that ships inside the engine. You add one by name:

```js
const id = chart.addIndicator('rsi');
chart.setInputs(id, [21]); // the settings, in the order shown below
```

People can also add them from the **Indicators** button of the toolbar, change the settings there and read the script with **Code**.

## All built-in indicators

{{indicator_table}}

## What "warm-up" means

An indicator needs some bars before it can give its first value. A 20-bar average has no value on the first 19 bars, because there are not yet 20 prices to average. Those first bars are the warm-up. The chart draws nothing for them.

The warm-up grows with the settings. An SMA with length 50 needs 50 bars. When one indicator feeds another, the warm-ups add up: MACD needs the slow average first and then the signal average on top of it.

If you load fewer bars than the warm-up, the indicator stays empty. It fills in when you add older bars with `prepend`.

## How values follow live data

When a new price changes the newest candle, only the newest value of each indicator is worked out again. The values of older bars are kept. So an update costs about the same with 1,000 bars as with 1,000,000 bars.

## Details of each indicator

{{indicator_cards}}

## Limits

- At most {{limits.indicatorsOnChart}} indicators on one chart.
- At most {{limits.panes}} panes under the candles. An extra indicator goes into a pane that is already there.
- A length setting can look back at most {{limits.lookBackBars}} bars.

## Write your own

An indicator is a script of a few lines. This one draws the middle between the high and the low:

```js
chart.registerIndicator('midpoint', 'indicator("Midpoint"); plot((high + low) / 2);');
chart.addIndicator('midpoint');
```

The [scripts page](../rhai/) has an editor to try this in the browser, and the list of everything a script can use.
