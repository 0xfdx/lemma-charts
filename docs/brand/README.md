# Brand files

The logo, the banners and the preview card of Lemma Charts.

| File | What it is for |
| --- | --- |
| `logo-mark.svg` | The mark alone, on its tile. Also the favicon of the website. |
| `logo-mark-light.svg` | The same picture. It is kept so old links to it still work. |
| `logo-dark.svg` | The mark with the name in light letters, for dark pages. |
| `logo-light.svg` | The mark with the name in dark letters, for light pages. |
| `banner-dark.png`, `banner-light.png` | The banner at the top of the README, 1280 by 320. |
| `social-preview.png` | The picture that shows when someone shares a link, 1280 by 640. Upload it under **Settings → Social preview** of the GitHub repository. The website uses the same picture. |
| `favicon-32.png`, `apple-touch-icon.png` | Small icons for browsers that do not take an SVG icon. |

## The idea

The mark is a white letter **L** that is also the two axes of a chart, with three candles inside it. It sits on a tile that goes from pink (`#dc3086`) over purple (`#9136d1`) to violet (`#604bfa`). The same tile is used on light and on dark pages.

The colors of the pictures are the colors of the chart and the website: `#0b0a14` for the ground, `#f2f0ff` for text, `#7b6cf6` for violet, `#32d28d` for rising and `#f0485f` for falling.

## Change it

The SVG files are the sources. Edit them by hand or in any vector editor. Then make the PNG files again:

```sh
node tools/brand.mjs
```

The script draws the pictures with Chrome. The preview card uses `docs/playground.png`, which is a real screenshot of the chart.

## License

The logo and these pictures were made for this project and are under the same [Apache 2.0 license](../../LICENSE) as the code.

The name is set in Plus Jakarta Sans. The script reads that font from [`site/assets/fonts/`](../../site/assets/fonts/README.md), so the PNG pictures look the same on every machine. The font has its own license, the SIL Open Font License 1.1. The SVG logos hold the name as plain text. A viewer without the font shows Helvetica Neue, Helvetica or Arial.
