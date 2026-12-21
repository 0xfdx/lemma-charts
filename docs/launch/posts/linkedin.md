# LinkedIn

**Status: notes and a rough draft. Not posted.**

> This file was made with an AI tool. No rule of LinkedIn about AI-written text was found, but rewrite it in your own voice. Do not arrange likes or re-shares with other people ahead of time. See [rules.md](rules.md).

Readers here care about the decisions and the trade-offs more than about code. Parts in *[brackets]* are for you to write.

## Text

I have been building an open-source project and it is ready for people to try: Lemma Charts, a financial charting library for the web.

*[One or two sentences on why you started it.]*

Three decisions shaped it:

**1. The engine is Rust, and it knows nothing about the browser.**
All chart logic is one Rust library. In the browser it runs as WebAssembly. The gain: it is tested like any other Rust code, and it could draw on a server too. The price: a bigger download.

**2. Users can write their own indicators.**
Each indicator is a short script. A user can open one, change it and see the result at once, with no build step. Scripts are shut in tightly: they get the price data and nothing else.

**3. Measure, then say what you found, also where you lose.**
I wrote a benchmark that compares the library with two well-known ones on the same data. It saves all raw numbers so anyone can check them. On my laptop, a million candles show up in about 150 ms, several times faster than the other two. But the download is about 9 times bigger than the smallest of them. Both facts are on the same page.

The trade-off is clear: this library is for apps that need drawing tools, custom indicators and long price histories. For a small simple chart, a smaller library is the better choice, and I say so in the README.

It is free, under the Apache 2.0 license, and has no company behind it. It does not connect to any broker or exchange. Your app brings the data.

Try it: https://0xfdx.github.io/lemma-charts/
Source: https://github.com/0xfdx/lemma-charts

If you build trading tools or dashboards, I would value your view: what would you need before you could use this at work?

Attach: `docs/launch/media/demo.mp4` or `docs/brand/social-preview.png`
