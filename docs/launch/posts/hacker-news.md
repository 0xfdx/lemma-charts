# Hacker News: Show HN

**Status: notes only. Not posted.**

> **Do not paste text from this file.** This file was made with an AI tool. Hacker News does not allow generated or AI-edited text in posts or comments: "Write your text by hand. Don't use an LLM to generate any of it (not even a tiny bit, including to edit or spruce it up)." Write the post and every reply yourself. Use this file only as a list of facts. See [rules.md](rules.md).

## Title

The plan for this launch suggests: `Show HN – I built a financial charting library in Rust and WebAssembly`. The title must begin with "Show HN". Keep it plain: no "fastest", no "best", no exclamation mark.

## Link

Link to https://0xfdx.github.io/lemma-charts/ so people can try it at once. Show HN is for things people can play with. Give the repository address in your first comment.

## Facts you may want to cover in your first comment

Write them in your own words and in your own order. Leave out what you do not care about.

- You are the author. It is under the Apache 2.0 license and free. No company is behind it.
- What it is: a candlestick chart library for the browser. The host app brings the data.
- Why you built it. Only you know this. People will ask.
- What is in it: 73 drawing tools with save and load, eight indicators, user scripts in Rhai, timeframes built from loaded bars.
- How it is built: one plain Rust crate with no browser code makes a list of rectangles and labels for each frame. A second crate draws all rectangles in one draw call (WebGPU with wgpu, or WebGL2 with a small path written by hand). The browser writes the text on a canvas on top.
- Measured on your laptop (M1 Pro, Chrome 159): first picture of one million candles in about 150 ms, against about 1 second for Lightweight Charts and ECharts. No dropped frames while zooming a million candles.
- Where it is worse: the download is about 570 kB with gzip, about 9 times Lightweight Charts. It is a 0.x version, first released in December 2026, and candlesticks only.
- The benchmark saves every trial and lists its own limits: https://0xfdx.github.io/lemma-charts/benchmarks/
- It does not connect to exchanges and places no orders.
- A real question for readers, for example what would stop them from using it.

## On the day

- Stay near the thread for some hours and answer by hand.
- If a number is wrong, fix the page first, then say so.
- Do not ask anyone to upvote or to comment.
- If someone asks whether AI tools were used to build the project, answer plainly and truthfully. The commit history shows co-author lines.
