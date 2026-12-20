# Pictures and the clip

**Status: draft list.** Every picture and the clip show made-up prices. Never use real market data in launch material.

| File | What it shows | Use it for |
| --- | --- | --- |
| [`docs/demo.gif`](../demo.gif) | 15 seconds: live candles, a zoom, a trend line, an RSI added, a switch to 15-minute candles | README, Hacker News text posts do not take pictures, so link the demo there |
| [`docs/launch/media/demo.mp4`](media/demo.mp4) | The same clip as a video file | X, LinkedIn, Dev.to |
| [`docs/demo-still.png`](../demo-still.png) | One frame of the clip | Places that take one picture |
| [`docs/brand/social-preview.png`](../brand/social-preview.png) | The logo next to the chart, 1280 by 640 | The card that shows when a link is shared. Upload it in the repository settings too. |
| [`docs/playground.png`](../playground.png) | A channel, a moving average and volume | Posts about drawing tools |
| [`docs/fibonacci.png`](../fibonacci.png) | A Fibonacci retracement | Posts about drawing tools |
| [`docs/indicators.png`](../indicators.png) | Bollinger Bands, RSI and MACD | Posts about indicators |
| [`docs/signals.png`](../signals.png) | Marks where two averages cross | Posts about scripts |
| [`docs/mobile.png`](../mobile.png) | The chart on a phone | Posts about touch |

## Make them again

```sh
npm run build
node tools/screenshots.mjs   # the five gallery pictures
node tools/demo.mjs          # the clip and its still (needs ffmpeg)
node tools/brand.mjs         # the banners and the preview card
```

Look at each file before you use it. Check that no real symbol, name or account shows.

## Short clips for X

Three ideas, each under 15 seconds. Record them from the playground the same way `tools/demo.mjs` does.

1. **Draw.** Open the toolbar, draw a Fibonacci retracement, change its color.
2. **Zoom.** Load the million-candle setup from the benchmark page and zoom from 200 bars to all bars and back.
3. **Script.** In the script editor, change the length of a moving average and press Run.

Add one line of text and one number with its source to each clip. For example: "1,000,000 candles, first picture in 150 ms on an M1 Pro laptop. Method and raw numbers: (link to the benchmark page)."
