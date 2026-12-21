# Fonts

The website and the playground use two fonts.

- `plus-jakarta-sans-latin.woff2`: Plus Jakarta Sans, for normal text.
- `jetbrains-mono-latin.woff2`: JetBrains Mono, for code and for the numbers on the chart.

Each file has the Latin letters only, in weights 400 to 700. Both files came from Google Fonts on 2026-11-26.

The pages load them from this folder, not from another website.

The npm package does not hold these files. The chart asks for the two fonts by name. A page that has them shows them. Any other page gets the fonts of the system.

Both fonts are free to use and to ship under the SIL Open Font License 1.1. The license of each font is in the file next to it: `plus-jakarta-sans-OFL.txt` and `jetbrains-mono-OFL.txt`.
