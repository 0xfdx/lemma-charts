//! Draw a chart with no browser: load made-up candles, add two indicators
//! and one trend line, and write the picture as an SVG file.
//!
//! ```sh
//! cargo run -p lemma-chart-core --example svg_chart
//! ```
//!
//! This shows the part of Lemma Charts that is plain Rust. The engine turns
//! data and settings into a `Scene`: a list of colored rectangles and a list
//! of text labels. In the browser, `chart-render` sends the rectangles to
//! the graphics card and `chart-web` writes the labels on a canvas. Here the
//! same scene is written as SVG instead.

use lemma_chart_core::drawings::{Anchor, Drawing, DrawingKind};
use lemma_chart_core::{Bar, Chart, Color, LabelKind, Scene};
use std::fmt::Write as _;

const WIDTH: f64 = 960.0;
const HEIGHT: f64 = 540.0;
const START_MS: i64 = 1_767_225_600_000; // 1 January 2026, 00:00 UTC
const STEP_MS: i64 = 60_000;

/// Made-up one-minute candles. The same seed always gives the same candles.
fn made_up_bars(count: usize, mut seed: u64) -> Vec<Bar> {
    let mut unit = move || {
        // A small random number maker (xorshift). Returns 0 up to 1.
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut price = 100.0;
    (0..count)
        .map(|i| {
            let open = price;
            price = open * (1.0 + (unit() - 0.5) * 0.004) + (100.0 - open) * 0.002;
            let close = price;
            Bar {
                time: START_MS + i as i64 * STEP_MS,
                open,
                high: open.max(close) * (1.0 + unit() * 0.001),
                low: open.min(close) * (1.0 - unit() * 0.001),
                close,
                volume: 100.0 + unit() * 900.0,
            }
        })
        .collect()
}

fn css(color: Color) -> String {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "rgba({},{},{},{:.3})",
        byte(color[0]),
        byte(color[1]),
        byte(color[2]),
        color[3]
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

/// Write a scene as SVG. Rectangles first, then the text.
fn to_svg(scene: &Scene, text_color: Color) -> String {
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH} {HEIGHT}\" width=\"{WIDTH}\" height=\"{HEIGHT}\" font-family=\"ui-monospace, Menlo, monospace\" font-size=\"11\">\n"
    );
    let _ = writeln!(
        svg,
        "<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>",
        css(scene.background)
    );
    for r in &scene.rects {
        let _ = writeln!(
            svg,
            "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"/>",
            r.x,
            r.y,
            r.w,
            r.h,
            css(r.color)
        );
    }
    for label in &scene.labels {
        let anchor = match label.kind {
            LabelKind::PriceAxis | LabelKind::LastPrice => "end",
            LabelKind::TimeAxis => "middle",
            _ => "start",
        };
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
            label.x,
            label.y,
            css(text_color),
            escape(&label.text)
        );
    }
    svg.push_str("</svg>\n");
    svg
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. A chart of 960 by 540 pixels, at one real pixel for each layout pixel.
    let mut chart = Chart::new(WIDTH, HEIGHT, 1.0);
    chart.set_decimals(2);

    // 2. Data. A host app would read this from a file or a server.
    let bars = made_up_bars(2_000, 587);
    chart.set_bars(&bars);

    // 3. Indicators are added by name. Settings are plain numbers.
    let sma = chart.add_indicator("sma").ok_or("no sma")?;
    chart.set_inputs(sma, &[30.0]);
    chart.add_indicator("rsi").ok_or("no rsi")?;

    // 4. A drawing is two points in time and price.
    let (from, to) = (bars[bars.len() - 90], bars[bars.len() - 15]);
    let line = Drawing::checked(
        DrawingKind::Trend,
        Anchor {
            time: from.time,
            price: from.low,
        },
        Anchor {
            time: to.time,
            price: to.high,
        },
    )
    .ok_or("bad trend line")?;
    chart.set_drawings(vec![line]);

    // 5. A live update: the newest candle changes, then a new candle starts.
    let last = *bars.last().ok_or("no bars")?;
    chart.apply_bar(Bar {
        close: last.close * 1.001,
        high: last.high.max(last.close * 1.001),
        ..last
    });
    chart.apply_tick(last.time + STEP_MS, last.close * 1.002, 5.0);

    // 6. Build the scene for one frame and write it out.
    let mut scene = Scene::new();
    chart.tick(0.0);
    chart.build(&mut scene);
    let svg = to_svg(&scene, chart.theme().plain);

    let dir = std::env::var("OUT_DIR_SVG").unwrap_or_else(|_| "target".to_string());
    std::fs::create_dir_all(&dir)?;
    let path = format!("{dir}/lemma-chart.svg");
    std::fs::write(&path, &svg)?;

    println!("bars loaded      {}", scene.stats.bars_total);
    println!("bars drawn       {}", scene.stats.bars_drawn);
    println!("rectangles       {}", scene.rects.len());
    println!("text labels      {}", scene.labels.len());
    println!("indicators       {}", chart.indicator_ids().len());
    println!("drawings         {}", chart.drawings().len());
    println!("wrote            {path}");

    // A quick check, so `cargo run` fails loudly if the engine drew nothing.
    if scene.stats.bars_total != bars.len() + 1
        || scene.rects.len() < 200
        || scene.labels.is_empty()
    {
        return Err("the scene is not what this example expects".into());
    }
    Ok(())
}
