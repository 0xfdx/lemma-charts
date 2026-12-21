# Brand files

The logo, the banners and the preview card of Lemma Charts.

| File | What it is for |
| --- | --- |
| `logo-mark.svg` | The mark alone, on a dark square. Also the favicon of the website. |
| `logo-mark-light.svg` | The mark on a white square, for light pages. |
| `logo-dark.svg` | The mark with the name in light letters, for dark pages. |
| `logo-light.svg` | The mark with the name in dark letters, for light pages. |
| `banner-dark.png`, `banner-light.png` | The banner at the top of the README, 1280 by 320. |
| `social-preview.png` | The picture that shows when someone shares a link, 1280 by 640. Upload it under **Settings → Social preview** of the GitHub repository. The website uses the same picture. |
| `favicon-32.png`, `apple-touch-icon.png` | Small icons for browsers that do not take an SVG icon. |

## The idea

The mark is a letter **L** that is also the two axes of a chart, with three candles inside it. The colors are the colors of the chart: `#51dec3` for rising, `#ff7981` for falling, `#0c1017` for the background.

## Change it

The SVG files are the sources. Edit them by hand or in any vector editor. Then make the PNG files again:

```sh
node tools/brand.mjs
```

The script draws the pictures with Chrome. The preview card uses `docs/playground.png`, which is a real screenshot of the chart.

## License

The logo and these pictures were made for this project and are under the same [Apache 2.0 license](../../LICENSE) as the code.

No font file is part of the repository. The SVG logos hold the name as plain text in a common font stack (Helvetica Neue, Helvetica, Arial). The PNG pictures are drawn with the same stack on the machine that runs the script.
