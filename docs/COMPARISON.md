# How Lemma Charts compares

This page puts Lemma Charts next to three other open-source chart libraries that can draw candlesticks. It is about features. Speed and size are measured on the [benchmark page](benchmarks/README.md).

**Checked on 20 December 2026.** Every cell about another library comes from that library's own documentation, repository or npm package, and has a link. Libraries change. If a cell is out of date, please [open an issue](https://github.com/0xfdx/lemma-charts/issues/new/choose).

| | Lemma Charts | [Lightweight Charts](https://github.com/tradingview/lightweight-charts) | [Apache ECharts](https://github.com/apache/echarts) | [KLineChart](https://github.com/klinecharts/KLineChart) |
| --- | --- | --- | --- | --- |
| Version looked at | this repository, 0.1.0 | 5.4.0 (9 Dec 2026) | 6.1.0 (19 May 2026) | 10.1.1 (16 Nov 2026) |
| What it is | A financial chart library | A financial chart library | A general chart library with a candlestick type | A financial chart library |
| License | Apache-2.0 | Apache-2.0, and you must show a notice and a link to TradingView [¹](#notes) | Apache-2.0 | Apache-2.0 |
| How it draws | WebGPU, or WebGL2 | Canvas 2D [²](#notes) | Canvas 2D or SVG [³](#notes) | Canvas 2D [⁴](#notes) |
| Candlesticks | Built in | [Built in](https://tradingview.github.io/lightweight-charts/docs/series-types#candlestick) | [Built in](https://echarts.apache.org/en/option.html#series-candlestick) | [Built in](https://klinecharts.com/en-US/guide/styles) |
| Update the newest candle | Built in: `update` | [Built in](https://tradingview.github.io/lightweight-charts/docs/api/interfaces/ISeriesApi#update): `series.update` | Call [`setOption`](https://echarts.apache.org/handbook/en/how-to/data/dynamic-data/) again with the data | [Built in](https://klinecharts.com/en-US/guide/data-integration): data loader |
| Build candles from single prices | Built in: `tick` | Not found in the docs | Not found in the docs | A [separate package](https://github.com/klinecharts/data-aggregator) |
| Show loaded bars at a longer timeframe | Built in: `setTimeframe` | No: [load other data](https://tradingview.github.io/lightweight-charts/docs/product-comparison) | Not found in the docs | No: [load other data](https://klinecharts.com/en-US/api/instance/setPeriod) |
| Indicators in the package | 8, and 2 signal examples | None. [11 examples](https://tradingview.github.io/lightweight-charts/tutorials/analysis-indicators) to copy, not on npm | None. The [official example](https://echarts.apache.org/examples/en/editor.html?c=candlestick-sh) works out its averages in its own code | [27](https://klinecharts.com/en-US/guide/indicator) |
| Your own indicators | A script language (Rhai), with an editor in the chart | JavaScript: work out values, add a series, or write a [plugin](https://tradingview.github.io/lightweight-charts/docs/plugins/intro) | JavaScript: work out values, add a series | JavaScript: [`registerIndicator`](https://klinecharts.com/en-US/api/chart/registerIndicator) |
| Drawing tools for the user | 73, with a toolbar | Not built in. [Two official plugins](https://tradingview.github.io/lightweight-charts/plugins) (price line, vertical line) and examples to copy | None. [`graphic`](https://echarts.apache.org/en/option.html#graphic) and `markLine` are set by the developer | [16](https://klinecharts.com/en-US/guide/overlay), started from code. No toolbar in the core package. 18 more in a separate package |
| Save and load drawings | Built in: one JSON string | [No](https://tradingview.github.io/lightweight-charts/docs/product-comparison) | No drawings to save | No ready call. Read [`getOverlays`](https://klinecharts.com/en-US/api/instance/getOverlays) and make each one again |
| More than one pane | Built in, up to 4 under the candles | [Built in](https://tradingview.github.io/lightweight-charts/docs/panes) | [Built in](https://echarts.apache.org/en/option.html#grid): several grids | [Built in](https://klinecharts.com/en-US/guide/indicator) |
| Touch: drag and pinch | Built in | [Built in](https://tradingview.github.io/lightweight-charts/docs/api/interfaces/HandleScaleOptions) | [Built in](https://echarts.apache.org/en/option.html#dataZoom-inside) | [Built in](https://klinecharts.com/en-US/) |
| TypeScript types | In the package | In the package | In the package | In the package |
| Framework help | Tested examples: React, Next.js, Vue, Svelte, Angular, Web Components | [Guides](https://tradingview.github.io/lightweight-charts/tutorials): React, Vue, Web Components | None from the project itself | [Snippets](https://klinecharts.com/en-US/guide/quick-start): React, Vue, Angular, Preact, Solid, Svelte |
| Other chart types | No. Candlesticks only | Line, area, bar, baseline, histogram | Many: line, bar, pie, map and more | An OHLC bar view and an area view of the prices |
| On the npm registry | Not yet. A file on GitHub Pages | Yes | Yes | Yes |
| Size of the main file, with gzip [⁵](#notes) | 568 kB in 4 files | 62 kB | 362 kB (full build) | 60 kB |

"Not found in the docs" means the documentation and the type file show no such feature. No page says that it is missing.

## What Lemma Charts does not do well yet

- **It is big.** The download is many times larger than Lightweight Charts or KLineChart. See the start-up numbers in the [benchmark](benchmarks/README.md).
- **It is young.** Version 0.1.0, one maintainer, no release on the npm registry. The other three have years of use behind them.
- **Candlesticks only.** No line, area or Heikin-Ashi view of the price, and no price scale in log steps or percent.
- **Times are shown in UTC.** There is no setting for a time zone.
- **The toolbar text is English only.**
- **Fewer built-in indicators than KLineChart.** 8 against 27.
- **Not tested on real phones, Firefox or Safari** by the automatic tests. They run in Chrome.

## When to pick which

- You want a small, simple price chart and will add little to it: **Lightweight Charts**.
- You need many chart types on one page and candlesticks are one of them: **ECharts**.
- You want indicators and drawing shapes in a small Canvas 2D library: **KLineChart**.
- You want drawing tools with a toolbar, indicators that users can script, timeframes from loaded data and a long history that stays smooth, and the bigger download is fine: **Lemma Charts**.

## Notes

1. From the [README of Lightweight Charts 5.4.0](https://github.com/tradingview/lightweight-charts/blob/v5.4.0/README.md#license): "This license requires specifying TradingView as the product creator. You shall add the "attribution notice" from the NOTICE file and a link to https://www.tradingview.com/ to the page of your website or mobile application that is available to your users." The chart option `attributionLogo` is on by default and meets the link rule.
2. [Product comparison page](https://tradingview.github.io/lightweight-charts/docs/product-comparison) of Lightweight Charts: "it draws financial data on a canvas".
3. [Canvas or SVG](https://echarts.apache.org/handbook/en/best-practices/canvas-vs-svg/) in the ECharts handbook. The separate `echarts-gl` package draws with WebGL but has no candlestick type.
4. [Environment page](https://klinecharts.com/en-US/guide/environment) of KLineChart: "The chart is built on HTML5 Canvas".
5. Lemma Charts, Lightweight Charts and ECharts: bytes over the network in the saved [benchmark run](benchmarks/README.md#start-up), from a server with gzip. KLineChart was not in the benchmark; its number is the gzip size of `dist/umd/klinecharts.min.js` from npm 10.1.1, measured on 20 December 2026. The pages of the libraries give other numbers for their own size, for other builds or ways of packing. They are not repeated here.
