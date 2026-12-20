# X

**Status: notes and a rough draft. Not posted.**

> This file was made with an AI tool. No rule of X about AI-written text was found, but the posts will sound more like you if you rewrite them. Do not post the same or nearly the same text more than once. See [rules.md](rules.md).

Short posts, one idea each, each with a clip or a picture. Post them over several days, not all at once. Do not post the same text twice.

## Post 1: what it is

> I built an open-source financial chart library in Rust and WebAssembly.
>
> 73 drawing tools. Indicators you can script. Bring your own data.
>
> Try it in the browser, no account:
> https://0xfdx.github.io/lemma-charts/

Attach: `docs/launch/media/demo.mp4`

## Post 2: one measurement

> 1,000,000 candles. First picture in about 150 ms on an M1 Pro laptop. No dropped frames while zooming.
>
> How it was measured, the raw numbers, and where it loses (download size):
> https://0xfdx.github.io/lemma-charts/benchmarks/

Attach: a clip of the zoom from 200 bars to all bars.

## Post 3: drawing

> Trend lines, channels, Fibonacci tools, notes, price alerts. 73 tools in the library, with undo and save to JSON.
>
> https://0xfdx.github.io/lemma-charts/drawing-tools/

Attach: a clip of drawing a Fibonacci retracement.

## Post 4: scripts

> Indicators here are short scripts. Change one in the browser and press Run.
>
> https://0xfdx.github.io/lemma-charts/rhai/

Attach: a clip of the script editor.

## Post 5: the honest one

> What Lemma Charts is bad at today: download size. About 1.6 MB with gzip, because it ships a WebAssembly engine.
>
> If you need a small simple chart, use Lightweight Charts.
> If you need drawing tools, scripts and a long history, try this.
>
> https://github.com/0xfdx/lemma-charts

## Notes

- Every clip shows made-up prices. Say so if someone asks.
- A number always comes with the machine and a link to the benchmark page.
- No "please retweet", no tagging of people who did not ask.
