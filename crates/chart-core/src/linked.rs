//!
//! - The pointer. When the pointer is on one chart, the other chart shows a
//!   dashed cross at the same time. It has a price line only when both
//!   charts show the same market: a price of one market means nothing on
//!   another.
//! - The time. When the user moves one chart in time, the other chart goes
//!   to the same time. The time that is matched is the time at the place
//!   where the newest bar sits when the chart shows it: the right edge, or
//!   the upper marker with chart shift on. So two charts that show their
//!   newest bars match, whatever their bar lengths. A chart that shows its
//!   newest bars takes the other one to its newest bars too.
//! - The band. The chart with the longer bars shows the time that the other
//!   chart shows, as a light band. So the user sees where the short bars are
//!   in the longer story.
//!   The user can drag the band when the time link is off: the other
//!   chart moves with it.
use crate::chart::Chart;
use crate::scene::{LabelKind, Scene, mix};
use crate::ticks::interval_text;

/// A band thinner than this is still easy to take hold of. In layout pixels.
const BAND_REACH: f64 = 4.0;

/// What a chart shows of the other chart.
#[derive(Clone, Debug, Default)]
pub(crate) struct Linked {
    /// The cross of the other chart: a time, and a price when both charts
    /// show the same market.
    pub(crate) pointer: Option<(i64, Option<f64>)>,
    /// The time the other chart shows, from its left edge to its right edge.
    /// Only the chart with the longer bars has it.
    pub(crate) band: Option<(i64, i64)>,
    /// The other chart put this chart at an older time. A new price then
    /// does not take it back to the newest bar, so the two charts stay on
    /// the same time. It ends when the chart shows its newest bars again.
    pub(crate) held: bool,
    /// Where this chart and the other one were after the last match. A chart
    /// whose place changed since then was moved, and the other one follows.
    pub(crate) last: Option<(Place, Place)>,
    /// The bar length of the other chart, for the words on the band.
    pub(crate) band_length: i64,
}
/// The place of a chart in time, for the time link.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// The time at the place where the newest bar sits when the chart shows it.
    time: i64,
    /// True when the chart shows its newest bars.
    home: bool,
}

impl Chart {
    /// Where the pointer is, as a time and a price: the time under the
    /// pointer, and the price when the pointer is on the price pane. `None`
    /// when the pointer is not on the bars.
    pub fn pointer_place(&self) -> Option<(i64, Option<f64>)> {
        let (px, py) = self.pointer?;
        let (pw, ph) = (self.view.plot_w(), self.view.plot_h());
        if self.series.is_empty() || px < 0.0 || px >= pw || py < 0.0 || py >= self.panes_bottom() {
            return None;
        }
        let time = self.time_at_x(px)?;
        Some((time, (py < ph).then(|| self.price.price_at(py))))
    }

    /// Show the cross of the `other` chart on this one. `same_market` is
    /// true when both charts show the same market: only then the cross has
    /// a price line.
    pub fn show_pointer_of(&mut self, other: &Chart, same_market: bool) {
        let next = other
            .pointer_place()
            .map(|(time, price)| (time, price.filter(|_| same_market)));
        if self.linked.pointer != next {
            self.linked.pointer = next;
            self.dirty = true;
        }
    }

    /// Show on this chart the time the `other` chart shows, when the other
    /// chart has shorter bars. If not, no band shows.
    pub fn show_band_of(&mut self, other: &Chart) {
        let n = other.series.len();
        let shorter = n > 0 && !self.series.is_empty() && other.bar_step() < self.bar_step();
        let next = if shorter {
            other
                .time_at_x(0.0)
                .zip(other.time_at_x(other.view.plot_w()))
                .filter(|(from, to)| from < to)
        } else {
            None
        };
        let length = other.bar_step();
        if self.linked.band != next || (next.is_some() && self.linked.band_length != length) {
            self.linked.band = next;
            self.linked.band_length = length;
            self.dirty = true;
        }
    }

    /// True when the point `x`, `y` is on the band (see `show_band_of`).
    pub fn band_at(&self, x: f64, y: f64) -> bool {
        let Some((from, to)) = self.linked.band else {
            return false;
        };
        if !(x >= 0.0 && x < self.view.plot_w() && y >= 0.0 && y < self.view.plot_h()) {
            return false;
        }
        let reach = BAND_REACH * self.view.scale;
        let left = self.view.x_of(self.index_of_time(from));
        let right = self.view.x_of(self.index_of_time(to));
        x >= left - reach && x <= right + reach
    }

    /// The band on this chart was dragged by `dx` pixels: move the `other`
    /// chart by the same time. A drag to the right shows later bars there.
    pub fn drag_band(&self, other: &mut Chart, dx: f64) {
        if self.linked.band.is_none() || !dx.is_finite() || self.view.bar_width <= 0.0 {
            return;
        }
        let time = dx / self.view.bar_width * self.bar_step() as f64;
        other.move_by_time(time);
    }

    /// Move the chart in time by `ms` milliseconds: later for a number over
    /// zero. Like a drag of the chart, auto scroll may take it back to the
    /// newest bar with the next price.
    pub fn move_by_time(&mut self, ms: f64) {
        let step = self.bar_step();
        if self.series.is_empty() || step <= 0 || !ms.is_finite() {
            return;
        }
        let right = self.view.right + ms / step as f64;
        if ((right - self.view.right) * self.view.bar_width).abs() < 0.5 {
            return;
        }
        self.view.right = right;
        self.keep_view_in_range();
        self.slide = None;
        self.dirty = true;
    }

    pub fn forget_other(&mut self) {
        self.dirty |= self.linked.pointer.is_some() || self.linked.band.is_some();
        self.linked = Linked::default();
    }

    /// Apply a pair's links after input. Return a redraw bit for each chart.
    pub fn sync_pair(
        &mut self,
        first: &mut Chart,
        time: bool,
        cross: bool,
        band: bool,
        same: bool,
        active_second: bool,
    ) -> u8 {
        if time {
            if active_second {
                first.follow_scroll_of(self)
            } else {
                self.follow_scroll_of(first)
            }
            self.link_time(first);
        } else {
            self.forget_other_time();
            first.forget_other_time();
        }
        for (chart, active) in [(&mut *self, active_second), (&mut *first, !active_second)] {
            if (!cross || active) && chart.linked.pointer.take().is_some() {
                chart.dirty = true;
            }
            if !band && chart.linked.band.take().is_some() {
                chart.dirty = true;
            }
        }
        if cross {
            if active_second {
                first.show_pointer_of(self, same)
            } else {
                self.show_pointer_of(first, same)
            }
        }
        if band {
            self.show_band_of(first);
            first.show_band_of(self);
        }
        first.dirty as u8 | ((self.dirty as u8) << 1)
    }

    pub fn copy_annotations(&mut self, from: &Chart) -> bool {
        if self.drawings == from.drawings || self.drawing_drag.is_some() {
            return false;
        }
        self.put_drawings(from.drawings.clone());
        true
    }
    /// Stop following the time of the other chart. Its cross and its band
    /// stay.
    pub fn forget_other_time(&mut self) {
        self.linked.held = false;
        self.linked.last = None;
    }

    /// Keep this chart and the `other` chart on the same time. The chart
    /// that the user moved since the last call leads, and the other one
    /// goes to its time. When both moved, the `other` chart leads. The
    /// first call takes this chart to the time of the `other`.
    pub fn link_time(&mut self, other: &mut Chart) {
        let (Some(mine), Some(theirs)) = (self.link_place(), other.link_place()) else {
            self.linked.last = None;
            return;
        };
        match self.linked.last {
            Some((_, was)) if was != theirs => self.go_to_place(theirs),
            Some((was, _)) if was != mine => other.go_to_place(mine),
            None => self.go_to_place(theirs),
            _ => {}
        }
        for chart in [&mut *self, &mut *other] {
            if chart.at_home() {
                chart.linked.held = false;
            }
        }
        self.linked.last = self.link_place().zip(other.link_place());
    }

    /// Take the auto scroll and chart shift of the `other` chart. The two
    /// switches are in the top bar: they are for the whole screen.
    pub fn follow_scroll_of(&mut self, other: &Chart) {
        let theirs = other.scroll;
        let mine = &mut self.scroll;
        if (mine.auto, mine.shift, mine.shift_part, mine.fixed_part)
            == (
                theirs.auto,
                theirs.shift,
                theirs.shift_part,
                theirs.fixed_part,
            )
        {
            return;
        }
        let home = self.at_home();
        let mine = &mut self.scroll;
        mine.auto = theirs.auto;
        mine.shift = theirs.shift;
        mine.shift_part = theirs.shift_part;
        mine.fixed_part = theirs.fixed_part;
        if home {
            self.go_home();
        }
        self.dirty = true;
    }

    /// True while the other chart holds this one at an older time.
    pub(crate) fn held_by_other(&self) -> bool {
        self.linked.held
    }

    /// The place where the newest bar sits when the chart shows it.
    fn link_x(&self) -> f64 {
        if self.scroll.shift {
            self.shift_x()
        } else {
            self.view.plot_w()
        }
    }

    fn link_place(&self) -> Option<Place> {
        let time = self.time_at_x(self.link_x())?;
        Some(Place {
            time,
            home: self.at_home(),
        })
    }

    /// Go to the place of the other chart.
    fn go_to_place(&mut self, place: Place) {
        if place.home {
            self.linked.held = false;
            if !self.at_home() {
                self.slide = None;
                self.go_home();
            }
            return;
        }
        if self.series.is_empty() {
            return;
        }
        let right = self.index_of_time(place.time)
            + (self.view.plot_w() - self.link_x()) / self.view.bar_width;
        // Less than half a pixel: nothing would move.
        if ((right - self.view.right) * self.view.bar_width).abs() < 0.5 {
            return;
        }
        self.view.right = right;
        self.keep_view_in_range();
        self.slide = None;
        self.linked.held = true;
        self.dirty = true;
    }

    /// The bar number of a time, with a fraction for a time inside a bar.
    /// A time before the oldest bar gives 0. A time after the newest bar
    /// gives the end of the newest bar.
    fn index_of_time(&self, time: i64) -> f64 {
        let Some(index) = self.series.index_at_time(time) else {
            return 0.0;
        };
        let part = (time - self.series.time(index)) as f64 / self.bar_step().max(1) as f64;
        index as f64 + part.clamp(0.0, 1.0)
    }

    /// Draw the band of the time the other chart shows. It goes under the
    /// bars.
    pub(crate) fn draw_band(&self, scene: &mut Scene, line: f64) {
        let Some((from, to)) = self.linked.band else {
            return;
        };
        let pw = self.view.plot_w();
        let ph = self.view.plot_h();
        let left = self.view.x_of(self.index_of_time(from)).round();
        let right = self.view.x_of(self.index_of_time(to)).round();
        let (x0, x1) = (left.clamp(0.0, pw), right.clamp(0.0, pw));
        if x1 - x0 < 1.0 {
            return;
        }
        let theme = self.theme;
        scene.rect(
            x0,
            0.0,
            x1 - x0,
            ph,
            mix(theme.ground, theme.crosshair, 0.10),
        );
        let edge = mix(theme.ground, theme.crosshair, 0.5);
        for x in [left, right] {
            if x >= 0.0 && x < pw {
                scene.rect(x, 0.0, line, ph, edge);
            }
        }
        // Which chart the band is for, at its top, when there is room for the words.
        let s = self.view.scale;
        if self.linked.band_length > 0 && x1 - x0 >= 96.0 * s {
            let words = format!("On the {} chart", interval_text(self.linked.band_length));
            scene.label(
                LabelKind::Mark,
                x0 + 6.0 * s,
                ph - 14.0 * s,
                words,
                mix(theme.ground, theme.crosshair, 0.7),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::series::Bar;

    const MINUTE: i64 = 60_000;
    const HOUR: i64 = 60 * MINUTE;

    fn bars(count: usize, length: i64) -> Vec<Bar> {
        (0..count)
            .map(|i| {
                let p = 100.0 + (i % 7) as f64;
                Bar {
                    time: i as i64 * length,
                    open: p,
                    high: p + 1.0,
                    low: p - 1.0,
                    close: p + 0.5,
                    volume: 1.0,
                }
            })
            .collect()
    }

    fn chart(length: i64) -> Chart {
        let mut chart = Chart::new(1000.0, 600.0, 1.0);
        chart.set_bar_length(length);
        // Ten days: 240 bars of one hour, or 2880 bars of five minutes.
        chart.set_bars(&bars((240 * HOUR / length) as usize, length));
        chart
    }

    #[test]
    fn the_cross_of_one_chart_shows_on_the_other_at_the_same_time() {
        let mut hours = chart(HOUR);
        let mut minutes = chart(5 * MINUTE);
        minutes.pointer_move(500.0, 100.0);
        let (time, price) = minutes.pointer_place().unwrap();
        hours.show_pointer_of(&minutes, true);
        assert_eq!(hours.linked.pointer, Some((time, price)));
        assert!(price.is_some(), "the pointer is on the price pane");
        // Another market: the time only.
        hours.show_pointer_of(&minutes, false);
        assert_eq!(hours.linked.pointer, Some((time, None)));
        // The pointer left: the cross goes.
        minutes.pointer_leave();
        hours.show_pointer_of(&minutes, true);
        assert_eq!(hours.linked.pointer, None);
    }

    #[test]
    fn moving_one_chart_in_time_moves_the_other() {
        let mut first = chart(HOUR);
        let mut second = chart(5 * MINUTE);
        second.link_time(&mut first);
        assert!(
            first.at_home() && second.at_home(),
            "both show their newest bars"
        );

        // The user drags the first chart back in time.
        first.pan(300.0);
        second.link_time(&mut first);
        let wanted = first.link_place().unwrap().time;
        let got = second.link_place().unwrap().time;
        assert!(
            (wanted - got).abs() <= 5 * MINUTE,
            "the second chart is at {got}, the first at {wanted}"
        );
        assert!(second.held_by_other());
        // A new price does not take it back to its newest bars, also with auto scroll on.
        let before = second.view.right;
        let mut last = second.series.last().unwrap();
        last.close += 0.5;
        second.update_last(last);
        assert_eq!(
            second.view.right, before,
            "the second chart stays on the time of the first"
        );

        // Now the user drags the second chart: the first one follows.
        second.pan(-200.0);
        second.link_time(&mut first);
        let wanted = second.link_place().unwrap().time;
        let got = first.link_place().unwrap().time;
        assert!(
            (wanted - got).abs() <= HOUR,
            "the first chart is at {got}, the second at {wanted}"
        );

        // Back to the newest bars on one chart: both are there.
        first.reset_view();
        second.link_time(&mut first);
        assert!(second.at_home());
        assert!(!second.held_by_other());

        // New data on the second chart, like another bar length: it goes to
        // the time of the first, and the first stays where it is.
        first.pan(400.0);
        second.link_time(&mut first);
        let place = first.link_place().unwrap();
        second.set_bars(&bars(240 * 4, 15 * MINUTE));
        second.link_time(&mut first);
        assert_eq!(
            first.link_place().unwrap(),
            place,
            "the first chart did not move"
        );
        let got = second.link_place().unwrap().time;
        assert!(
            (place.time - got).abs() <= 15 * MINUTE,
            "the second chart is at {got}, the first at {}",
            place.time
        );
    }

    /// Twenty weeks of bars, only at the hours when `open` says the market is open.
    fn market(length: i64, open: fn(day: i64, hour: i64) -> bool) -> Chart {
        let mut chart = Chart::new(1000.0, 600.0, 1.0);
        chart.set_bar_length(length);
        let mut all = bars((140 * 24 * HOUR / length) as usize, length);
        all.retain(|bar| open(bar.time / (24 * HOUR) % 7, bar.time / HOUR % 24));
        chart.set_bars(&all);
        chart
    }

    #[test]
    fn linked_charts_keep_together_over_weekends_and_other_market_hours() {
        type Open = fn(i64, i64) -> bool;
        let always: Open = |_, _| true;
        let week: Open = |day, _| day < 5;
        let morning: Open = |day, hour| day < 5 && (8..12).contains(&hour);
        let evening: Open = |day, hour| day < 5 && (18..22).contains(&hour);
        for (one, two) in [
            (week, week),
            (always, week),
            (week, always),
            (morning, evening),
            (evening, morning),
        ] {
            let mut first = market(HOUR, one);
            let mut second = market(15 * MINUTE, two);
            second.link_time(&mut first);
            // The charts lead in turn, with moves that end in and around the closed hours.
            for step in 0..60 {
                let first_leads = step % 3 != 2;
                let leader = if first_leads { &mut first } else { &mut second };
                leader.pan(23.0);
                let place = leader.link_place().unwrap();
                second.link_time(&mut first);
                let (leader, other) = if first_leads {
                    (&first, &second)
                } else {
                    (&second, &first)
                };
                assert_eq!(
                    leader.link_place().unwrap(),
                    place,
                    "the chart that was moved stays there"
                );
                // The other chart is at its newest bar that is not after that
                // time. A closed market shows its last bar before it closed.
                if place.home {
                    assert!(
                        other.at_home(),
                        "step {step}: newest bars on one chart, newest bars on both"
                    );
                } else if let Some(index) = other.series.index_at_time(place.time) {
                    let bar = other.series.time(index);
                    let got = other.link_place().unwrap().time;
                    // The end of that bar is the same place on the screen as the start of the next one.
                    let next = if index + 1 < other.series.len() {
                        other.series.time(index + 1)
                    } else {
                        bar
                    };
                    let near = |time: i64| (got - time).abs() <= other.bar_step();
                    assert!(
                        near(place.time.min(bar + other.bar_step()))
                            || (place.time >= bar + other.bar_step() && near(next)),
                        "step {step}: at {got}, not {}",
                        place.time
                    );
                }
                // Many screen refreshes with no move: neither chart goes on by itself.
                let still = (first.view.right, second.view.right);
                for _ in 0..5 {
                    second.link_time(&mut first);
                }
                assert_eq!(
                    (first.view.right, second.view.right),
                    still,
                    "step {step}: the charts do not chase each other"
                );
            }
        }
    }

    #[test]
    fn the_band_can_be_dragged_and_moves_the_other_chart() {
        let mut hours = chart(HOUR);
        let mut minutes = chart(5 * MINUTE);
        hours.show_band_of(&minutes);
        let (from, to) = hours.linked.band.unwrap();
        let middle = hours.view.x_of(hours.index_of_time(from + (to - from) / 2));
        assert!(hours.band_at(middle, 100.0));
        assert!(!hours.band_at(1.0, 100.0), "far left of the band");
        let before = minutes.time_at_x(minutes.view.plot_w()).unwrap();
        // Two bars of the 1h chart to the left: two hours earlier on the 5m chart.
        hours.drag_band(&mut minutes, -2.0 * hours.view.bar_width);
        let after = minutes.time_at_x(minutes.view.plot_w()).unwrap();
        assert!(
            (before - after - 2 * HOUR).abs() <= 5 * MINUTE,
            "{before} {after}"
        );
        // A chart with no band moves nothing.
        let mut other = chart(HOUR);
        minutes.drag_band(&mut other, 100.0);
        assert!(other.at_home());
    }

    #[test]
    fn the_chart_with_longer_bars_shows_the_time_of_the_other() {
        let mut hours = chart(HOUR);
        let mut minutes = chart(5 * MINUTE);
        hours.show_band_of(&minutes);
        let (from, to) = hours.linked.band.expect("the hour chart shows a band");
        assert_eq!(Some(from), minutes.time_at_x(0.0));
        assert!(to > from);
        // The chart with the shorter bars shows none.
        minutes.show_band_of(&hours);
        assert_eq!(minutes.linked.band, None);
        // The cross and the band go when the link is switched off.
        hours.forget_other();
        assert_eq!(hours.linked.band, None);
    }
}
