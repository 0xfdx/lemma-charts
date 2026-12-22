//! The TPO market profile: for each UTC day, how often the price was at
//! each price. A day is cut into periods, like 30 minutes. Each period
//! that touched a row of prices puts one block into that row.
use crate::scene::{LabelKind, hex, with_alpha};
use crate::ticks::format_price;
use crate::{Bar, Chart, Scene};
use std::ops::Range;

const DAY: i64 = 86_400_000;
/// The color of the blocks, and of the value area lines.
const BLOCKS: u32 = 0x2DD4BF;
/// The color of the price with the most blocks: the point of control.
const PEAK: u32 = 0xFACC15;

/// What a TPO script asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spec {
    /// The length of one period, in minutes. It fits evenly into a day.
    pub minutes: i64,
    /// How many rows of prices one day has.
    pub rows: usize,
    /// The value area: the part of all blocks around the peak, in percent.
    pub area: f64,
}

struct Profile {
    low: f64,
    step: f64,
    bins: Vec<f64>,
    peak: usize,
    bottom: usize,
    top: usize,
}

/// One block for each period and row the price touched. A row counts once
/// for each period, and only the rows a bar really touched count: the gap
/// between two bars that do not meet stays empty.
fn blocks(
    bars: impl Iterator<Item = Bar> + Clone,
    rows: usize,
    area: f64,
    period: i64,
) -> Option<Profile> {
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for bar in bars.clone() {
        low = low.min(bar.low);
        high = high.max(bar.high);
    }
    if !(low <= high) {
        return None;
    }
    let rows = if low == high { 1 } else { rows.max(1) };
    let step = if low == high {
        1.0
    } else {
        (high - low) / rows as f64
    };
    let row = |price: f64| (((price - low) / step).floor().max(0.0) as usize).min(rows - 1);
    let mut visited = vec![None; rows];
    let mut bins = vec![0.0; rows];
    for bar in bars {
        let at = bar.time.div_euclid(period);
        for i in row(bar.low)..=row(bar.high) {
            if visited[i] != Some(at) {
                bins[i] += 1.0;
                visited[i] = Some(at);
            }
        }
    }
    summarize(low, step, bins, area)
}

/// Find the peak, and the value area: the rows around the peak that hold
/// `area` percent of all blocks. The area grows to the side with more.
fn summarize(low: f64, step: f64, bins: Vec<f64>, area: f64) -> Option<Profile> {
    let rows = bins.len();
    let peak = (0..rows).max_by(|&i, &j| bins[i].total_cmp(&bins[j]))?;
    if bins[peak] <= 0.0 {
        return None;
    }
    let goal = bins.iter().sum::<f64>() * area / 100.0;
    let (mut bottom, mut top, mut sum) = (peak, peak, bins[peak]);
    while sum < goal && (bottom > 0 || top + 1 < rows) {
        if bottom > 0 && (top + 1 == rows || bins[bottom - 1] >= bins[top + 1]) {
            bottom -= 1;
            sum += bins[bottom];
        } else {
            top += 1;
            sum += bins[top];
        }
    }
    Some(Profile {
        low,
        step,
        bins,
        peak,
        bottom,
        top,
    })
}

impl Chart {
    /// Draw one profile for each UTC day that is on screen. A day that is
    /// only partly on screen is still worked out from all its bars.
    pub(crate) fn draw_profiles(&self, scene: &mut Scene, spec: Spec) {
        let s = self.view.scale;
        let period = spec.minutes * 60_000;
        // At the right of the plot, so the drawing tools at the left do
        // not cover it. The text font has letters of one width, about 7 pixels.
        let note = |scene: &mut Scene, text: String| {
            let width = text.chars().count() as f64 * 7.0 * s;
            scene.label(
                LabelKind::Mark,
                (self.view.plot_w() - width - 12.0 * s).max(12.0 * s),
                self.view.plot_h() - 20.0 * s,
                text,
                self.theme.plain,
            );
        };
        if self.bar_ms > period || period % self.bar_ms != 0 {
            let mut message = format!("TPO: pick a timeframe that fits into {}m", spec.minutes);
            if (message.len() as f64 * 7.0 + 24.0) * s > self.view.plot_w() {
                message = format!("TPO: bars must divide {}m", spec.minutes);
            }
            note(scene, message);
            return;
        }
        let n = self.series.len();
        let first = self.view.left().floor().max(0.0) as usize;
        let end = (self.view.right.ceil().max(0.0) as usize).min(n);
        if first >= end {
            return;
        }
        let day = |i: usize| self.series.time(i).div_euclid(DAY) * DAY;
        let mut start = self
            .series
            .index_at_time(day(first) - 1)
            .map_or(0, |i| i + 1);
        while start < end {
            let next = self
                .series
                .index_at_time(day(start) + DAY - 1)
                .map_or(n, |i| i + 1)
                .max(start + 1);
            // A day narrower than a few pixels has no room for blocks.
            if (next - start) as f64 * self.view.bar_width >= 4.0 * s {
                self.paint_day(scene, start..next, spec);
            }
            start = next;
        }
    }

    fn paint_day(&self, scene: &mut Scene, range: Range<usize>, spec: Spec) {
        let v = self.view;
        let (s, h) = (v.scale, v.plot_h());
        // From the left edge of the first candle of the day to the right edge of its last.
        let l = v.x_of(range.start as f64).max(0.0);
        let r = v.x_of(range.end as f64).min(v.plot_w());
        if r <= l {
            return;
        }
        let bars = range.map(|i| self.series.bar(i));
        let Some(p) = blocks(bars, spec.rows, spec.area, spec.minutes * 60_000) else {
            return;
        };
        let width = ((r - l) * 0.40).min(240.0 * s);
        let edge = |i: usize| p.low + p.step * i as f64;
        let color = hex(BLOCKS);
        let gold = hex(PEAK);
        for (i, &count) in p.bins.iter().enumerate() {
            if count <= 0.0 {
                continue;
            }
            let y = self.price.y(edge(i + 1));
            let bottom = self.price.y(edge(i));
            let len = width * count / p.bins[p.peak];
            let tint = if i == p.peak {
                with_alpha(gold, 0.82)
            } else if (p.bottom..=p.top).contains(&i) {
                with_alpha(color, 0.50)
            } else {
                with_alpha(color, 0.21)
            };
            let top = y.max(0.0);
            let height = (bottom - y).max(s);
            let gap = if height > 3.0 * s { s } else { 0.0 };
            let low_edge = (y + height - gap).min(h);
            if top >= h || low_edge <= top {
                continue;
            }
            let cell = len / count;
            if cell >= 2.0 * s {
                // One block for each period, with a thin gap between them.
                for j in 0..count as usize {
                    scene.rect(l + j as f64 * cell, top, cell - s, low_edge - top, tint);
                }
            } else {
                scene.rect(l, top, len, low_edge - top, tint);
            }
        }
        let peak = edge(p.peak) + p.step * 0.5;
        for (text, price, tint) in [
            ("POC", peak, gold),
            ("VAH", edge(p.top + 1), color),
            ("VAL", edge(p.bottom), color),
        ] {
            let y = self.price.y(price);
            if y < 0.0 || y + s > h {
                continue;
            }
            if text == "POC" {
                scene.rect(l, y, r - l, s, gold);
            } else if (y - self.price.y(peak)).abs() > s {
                scene.dashes(l, r, y, s, 4.0 * s, 4.0 * s, with_alpha(tint, 0.8));
            } else {
                continue;
            }
            if r - l > 110.0 * s
                && y > 18.0 * s
                && (text == "POC" || (y - self.price.y(peak)).abs() > 17.0 * s)
            {
                let label = format!("{} {}", text, format_price(price, self.decimals));
                let size = label.len() as f64 * 8.0 * s;
                if size + width + 10.0 * s < r - l {
                    scene.label(
                        LabelKind::Mark,
                        l + width + 5.0 * s,
                        y - 9.0 * s,
                        label,
                        tint,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(time: i64, low: f64, high: f64) -> Bar {
        Bar {
            time,
            open: low,
            high,
            low,
            close: high,
            volume: 0.0,
        }
    }

    #[test]
    fn a_period_counts_once_and_gaps_stay_empty() {
        let period = 30 * 60_000;
        let bars = [
            bar(0, 1.0, 1.0),
            bar(60_000, 1.0, 1.0),
            bar(120_000, 5.0, 5.0),
            bar(3 * period, 1.0, 1.0),
        ];
        let first = blocks(bars[..3].iter().copied(), 4, 70.0, period).unwrap();
        assert_eq!(first.bins, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(first.peak, 3);
        let all = blocks(bars.into_iter(), 4, 70.0, period).unwrap();
        assert_eq!(all.bins, [2.0, 0.0, 0.0, 1.0]);
        assert_eq!(all.peak, 0);
        // Volume does not count: a bar with none still makes blocks.
        assert!(blocks([bar(0, 2.0, 2.0)].into_iter(), 4, 70.0, period).is_some());
    }

    #[test]
    fn each_utc_day_gets_its_own_profile() {
        let mut chart = Chart::new(1200.0, 640.0, 1.0);
        chart.set_bar_length(60_000);
        let bars: Vec<Bar> = (0..120)
            .map(|i| bar(DAY + (i - 60) * 60_000, 10.0, 11.0 + (i % 7) as f64))
            .collect();
        chart.set_bars(&bars);
        chart.view.bar_width = 8.0;
        chart.view.right = bars.len() as f64;
        chart.price = crate::PriceScale::fit(9.0, 18.0, chart.view.plot_h());
        let spec = Spec {
            minutes: 30,
            rows: 12,
            area: 70.0,
        };
        let mut scene = Scene::new();
        chart.draw_profiles(&mut scene, spec);
        let pocs = scene
            .labels
            .iter()
            .filter(|label| label.text.starts_with("POC"))
            .count();
        assert_eq!(pocs, 2, "one profile before midnight and one after");
        // Candles longer than the period can not be counted.
        chart.set_bar_length(3_600_000);
        let mut scene = Scene::new();
        chart.draw_profiles(&mut scene, spec);
        assert!(scene.labels[0].text.starts_with("TPO: pick a timeframe"));
        for scale in [1.0, 2.0] {
            chart.resize(320.0 * scale, 640.0 * scale, scale);
            scene.clear();
            chart.draw_profiles(&mut scene, spec);
            let label = &scene.labels[0];
            assert_eq!(
                label.text,
                format!("TPO: bars must divide {}m", spec.minutes)
            );
            assert!(
                label.x as f64 + (label.text.len() as f64 * 7.0 + 3.0) * scale
                    <= chart.view.plot_w()
            );
        }
        assert!(scene.rects.is_empty());
    }
}
