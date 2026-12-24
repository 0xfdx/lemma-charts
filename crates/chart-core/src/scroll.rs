//! Auto scroll and chart shift, and their two small markers.
//!
//!
//!
//! Auto scroll: every new price takes the chart to the newest bar, also
//! when the user moved it far to the left. To look at older bars, the user
//! switches auto scroll off. The chart then stays where the user put it.
//!
//! Chart shift: this says where the newest bar sits when the chart shows
//! it. With chart shift off, it sits at the right edge of the chart. With
//! chart shift on, it sits under a small marker on the upper edge, and the
//! room to the right of it stays empty. The user drags the marker to pick
//! how much room.
//!
//! With auto scroll off, a second marker shows on the lower edge. The time
//! under that marker stays in place when the bar length changes, so the
//! user does not lose the place they look at. When older bars must be
//! loaded for that, the page covers the chart with a loading window until
//! the place is there (see [`Chart::seek_info`]).
//!
//! While a marker is dragged, the time of the bar under it is shown on the
//! time axis, in the same box as the time of the crosshair.
//!
//! Nothing here knows about the page. The page has two switches, and it
//! saves what [`Chart::scroll`] gives.

use crate::chart::Chart;
use crate::gesture::Drag;
use crate::scene::{Color, LabelKind, Scene, mix};
use crate::series::Bar;

/// Said when the chart goes to an older time, so auto scroll goes off.
/// The page shows a "Turn on" button with it.
pub const AUTO_SCROLL_OFF: &str = "Auto scroll is off.";

/// The least and the most room chart shift leaves, as a part of the plot width.
pub const SHIFT_LEAST: f64 = 0.10;
pub const SHIFT_MOST: f64 = 0.50;
/// The room chart shift leaves before the user moved the marker.
pub const SHIFT_AT_START: f64 = 0.20;
/// Where the lower marker sits before the user moved it: in the middle.
pub const FIXED_AT_START: f64 = 0.50;
/// How close to the left and the right edge the lower marker may go.
pub const FIXED_LEAST: f64 = 0.03;
pub const FIXED_MOST: f64 = 0.97;
/// Width and height of a marker, in layout pixels.
const MARK_W: f64 = 13.0;
const MARK_H: f64 = 7.0;
/// How close to a marker a press must be to take hold of it, in layout pixels.
const MARK_REACH_MOUSE: f64 = 9.0;
const MARK_REACH_TOUCH: f64 = 22.0;
/// The lower marker is small and has a quiet color, so it is easy to miss.
/// Right after auto scroll was switched off, it shows itself: it is amber
/// and it beats this many times. One beat takes this many milliseconds. It
/// is the same beat as the "look here" of a button on the page.
const FLASH_BEATS: f64 = 3.0;
const FLASH_BEAT_MS: f64 = 900.0;
/// How many times its usual size the marker is at the top of a beat.
const FLASH_SIZE: f64 = 2.0;
/// The most older bars that are loaded to get back to a time after the bar
/// length changed, until the user picks another number. A time further
/// back than that is given up. It is the same number as the most bars the
/// chart keeps at the start. With bars of one minute it reaches back about
/// 139 days on a market that never closes.
pub const SEEK_MOST_BARS: usize = 200_000;
/// The least and the most the user can set that number to. A million bars
/// need about 68 MB.
pub const SEEK_MOST_LEAST: usize = 1_000;
pub const SEEK_MOST_LIMIT: usize = 1_000_000;
/// How many older bars the page asks the source for in one go, until the
/// user picks another number. And the least and the most it can be set to.
pub const PER_LOAD_AT_START: usize = 1_000;
pub const PER_LOAD_LEAST: usize = 100;
pub const PER_LOAD_LIMIT: usize = 5_000;
/// A conservative request used to find out whether a source rejected only
/// the configured batch size. A failed large request is not called a size
/// limit until this smaller request succeeds.
pub const OLDER_FALLBACK_BARS: usize = 1_000;
/// How long a failed source is left alone before another older-history
/// request. The browser supplies its current time; Rust owns the retry policy.
pub const OLDER_RETRY_MS: f64 = 5_000.0;

/// How older bars are loaded. The user sets both numbers in the chart options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OlderBars {
    /// How many older bars the page asks the source for in one go. This
    /// counts when the user scrolls back, and when the chart goes back to a
    /// time. A source may give fewer than it is asked for.
    pub per_load: usize,
    /// The most older bars that are loaded to get back to a time after the
    /// bar length changed.
    pub most: usize,
}

impl Default for OlderBars {
    fn default() -> Self {
        OlderBars {
            per_load: PER_LOAD_AT_START,
            most: SEEK_MOST_BARS,
        }
    }
}

/// What the loading window says while the chart is on its way back to a time.
#[derive(Clone, Debug, PartialEq)]
pub struct SeekInfo {
    /// The time the chart goes back to, as a text.
    pub time: String,
    /// How many older bars were loaded for it so far.
    pub loaded: usize,
    /// How much of the way back in time the loaded bars cover, from 0 to 99.
    pub percent: u32,
}

/// One request for older candles. The browser performs the asynchronous
/// source call; Rust decides its size and whether its response is still current.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OlderRequest {
    /// How many candles to ask the source for. Zero means no request.
    pub count: usize,
    /// Identifies the seek that caused the request.
    pub generation: u32,
}

/// What Rust learned after an older-history response succeeded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OlderResult {
    /// False when the answer belonged to a request which has since been cancelled.
    pub current: bool,
    /// True when the source returned no new candles.
    pub exhausted: bool,
    /// The rejected large size, once a smaller retry proves the size was the problem.
    pub limited_from: usize,
    /// The confirmed working size. Zero when no new limit was learned.
    pub limited_to: usize,
}

/// Per-source decisions for loading older candles. The asynchronous network
/// call stays in the browser, while retry, cooldown, learned batch size and
/// end-of-history rules live here.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct OlderSource {
    confirmed_limit: Option<usize>,
    fallback_probe: Option<(u32, usize, usize)>,
    exhausted: bool,
    exhausted_before: Option<i64>,
    retry_after_ms: f64,
}

/// One of the two markers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The marker on the upper edge. The newest bar sits under it.
    Shift,
    /// The marker on the lower edge. The time under it stays in place.
    Fixed,
}

/// The lower marker showing itself for a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flash {
    /// The time of the screen refresh it started at. Nothing until the
    /// first refresh after auto scroll was switched off.
    start: Option<f64>,
    /// The time of the last screen refresh.
    now: f64,
}

/// What the user picked for auto scroll and chart shift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scroll {
    /// The chart follows the newest bar.
    pub auto: bool,
    /// The newest bar sits under the upper marker.
    pub shift: bool,
    /// Where the upper marker is: how far from the right edge of the plot,
    /// as a part of the plot width.
    pub shift_part: f64,
    /// Where the lower marker is: how far from the left edge of the plot,
    /// as a part of the plot width.
    pub fixed_part: f64,
}

impl Default for Scroll {
    /// A new chart follows the newest bar and has no chart shift, like a
    /// new chart by default.
    fn default() -> Self {
        Scroll {
            auto: true,
            shift: false,
            shift_part: SHIFT_AT_START,
            fixed_part: FIXED_AT_START,
        }
    }
}

impl Scroll {
    /// The same settings, with both markers inside their limits. A number
    /// that makes no sense gets its starting value.
    pub fn checked(self) -> Scroll {
        let part = |value: f64, start: f64, least: f64, most: f64| {
            if value.is_finite() {
                value.clamp(least, most)
            } else {
                start
            }
        };
        Scroll {
            shift_part: part(self.shift_part, SHIFT_AT_START, SHIFT_LEAST, SHIFT_MOST),
            fixed_part: part(self.fixed_part, FIXED_AT_START, FIXED_LEAST, FIXED_MOST),
            ..self
        }
    }
}

/// A time the chart is on its way back to, after the bar length changed.
/// The new bars did not go back that far, so older ones are being loaded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Seek {
    /// The time that must sit under the lower marker.
    time: i64,
    /// How many older bars were loaded for it so far.
    loaded: usize,
}

impl Chart {
    fn clear_seek(&mut self) -> bool {
        if self.seek.take().is_none() {
            return false;
        }
        self.seek_generation = self.seek_generation.wrapping_add(1);
        true
    }

    pub(crate) fn start_seek(&mut self, time: i64) {
        self.seek_generation = self.seek_generation.wrapping_add(1);
        self.seek = Some(Seek { time, loaded: 0 });
    }

    /// What the user picked for auto scroll and chart shift, and where the
    /// two markers are.
    pub fn scroll(&self) -> Scroll {
        self.scroll
    }

    /// How older bars are loaded: how many in one go, and the most that are
    /// loaded to get back to a time.
    pub fn older_bars(&self) -> OlderBars {
        self.older
    }

    /// Set how older bars are loaded. Returns false, and changes nothing,
    /// when one of the two numbers is outside its limits.
    pub fn set_older_bars(&mut self, per_load: usize, most: usize) -> bool {
        if !(PER_LOAD_LEAST..=PER_LOAD_LIMIT).contains(&per_load)
            || !(SEEK_MOST_LEAST..=SEEK_MOST_LIMIT).contains(&most)
        {
            return false;
        }
        self.older = OlderBars { per_load, most };
        true
    }

    /// Bring saved settings back. The chart does not jump: only a chart
    /// that already shows the newest bar moves it to its new place.
    pub fn set_scroll(&mut self, scroll: Scroll) {
        let scroll = scroll.checked();
        if scroll == self.scroll {
            return;
        }
        let at_end = self.at_end();
        self.scroll = scroll;
        // Settings that come back from a saved project are not a press of
        // the user. The marker does not show itself for them.
        self.mark_flash = None;
        self.sync_shift_room();
        if scroll.auto {
            self.clear_seek();
        }
        if at_end || scroll.auto {
            self.go_home();
        }
        self.dirty = true;
    }

    /// Tell the view how much empty room chart shift needs to the right of
    /// the newest bar. The view then allows that room at every zoom. So the
    /// newest bar can sit under its marker also on a chart that is zoomed
    /// far out, where the view allows no empty room otherwise.
    fn sync_shift_room(&mut self) {
        self.view.right_room = if self.scroll.shift {
            self.scroll.shift_part
        } else {
            0.0
        };
        self.keep_view_in_range();
    }

    /// Switch auto scroll on or off. Switched on, the chart goes to the
    /// newest bar and follows it from there. Switched off, it stays where
    /// it is, and the lower marker shows. The marker is amber and beats a
    /// few times, so the user sees where it is.
    pub fn set_auto_scroll(&mut self, on: bool) {
        if self.scroll.auto == on {
            return;
        }
        self.scroll.auto = on;
        if on {
            self.mark_flash = None;
            self.clear_seek();
            self.slide = None;
            self.go_home();
        } else {
            self.start_flash();
        }
        self.dirty = true;
    }

    /// The user asked their computer for less motion, or took that back.
    /// With less motion the lower marker does not beat. It is amber for the
    /// same time and stands still.
    pub fn set_less_motion(&mut self, on: bool) {
        if self.less_motion != on {
            self.less_motion = on;
            self.dirty = true;
        }
    }

    /// The page says that something covers the lower marker, or that it is
    /// free again. On a phone the switch for auto scroll is in the chart
    /// options, and they lie over the chart. The marker would beat behind
    /// them and nobody would see it. So it waits, and it beats when the
    /// options are closed.
    pub fn set_mark_covered(&mut self, on: bool) {
        self.mark_covered = on;
    }

    /// The lower marker shows itself from now on, for a moment.
    pub(crate) fn start_flash(&mut self) {
        self.mark_flash = Some(Flash {
            start: None,
            now: 0.0,
        });
        self.dirty = true;
    }

    /// True while the lower marker shows itself.
    pub fn mark_is_flashing(&self) -> bool {
        self.mark_flash.is_some()
    }

    /// How many times its usual size the lower marker is drawn now. It is
    /// 1 when the marker does not show itself. Tests of the page read it.
    pub fn mark_flash_size(&self) -> f64 {
        self.flash_look(self.theme.plain)
            .map_or(1.0, |(_, size)| size)
    }

    /// Time went on to `time_ms`, the time of a screen refresh. The marker
    /// is drawn again while it shows itself, and once more when it is done.
    pub(crate) fn step_flash(&mut self, time_ms: f64) {
        let Some(flash) = self.mark_flash else { return };
        if self.mark_covered {
            // Nobody can see it now. It starts when it is free again.
            if flash.start.is_some() {
                self.mark_flash = Some(Flash {
                    start: None,
                    now: 0.0,
                });
                self.dirty = true;
            }
            return;
        }
        let start = flash.start.unwrap_or(time_ms);
        let passed = time_ms - start;
        // A clock that went back ends it too, so it can never hang.
        if !(0.0..FLASH_BEATS * FLASH_BEAT_MS).contains(&passed) {
            self.mark_flash = None;
            self.dirty = true;
            return;
        }
        self.mark_flash = Some(Flash {
            start: Some(start),
            now: time_ms,
        });
        // With less motion nothing changes until the end.
        self.dirty |= !self.less_motion || flash.start.is_none();
    }

    /// How the lower marker looks while it shows itself: its color, and how
    /// many times its usual size it is. Nothing while it does not.
    fn flash_look(&self, quiet: Color) -> Option<(Color, f64)> {
        let flash = self.mark_flash?;
        let amber = self.theme.notice;
        // How many beats are over. Before the first screen refresh: none.
        let beats = flash
            .start
            .map_or(0.0, |start| (flash.now - start) / FLASH_BEAT_MS);
        if self.less_motion {
            return Some((amber, 1.0));
        }
        // In each beat the marker grows and gets small again, smoothly.
        let swell = 0.5 - 0.5 * (beats * core::f64::consts::TAU).cos();
        // It is amber all the time. In the second half of the last beat
        // the color goes back to the quiet one, so the end is smooth too.
        let left = ((FLASH_BEATS - beats) * 2.0).clamp(0.0, 1.0);
        Some((
            mix(quiet, amber, left as f32),
            1.0 + (FLASH_SIZE - 1.0) * swell,
        ))
    }

    /// Switch chart shift on or off.
    ///
    /// Switched on, the chart goes to the newest bar and puts it under the
    /// upper marker. It does so with auto scroll on and with auto scroll
    /// off, and also from far back.
    ///
    /// Switched off, a chart that shows the newest bar moves it to the
    /// right edge. With auto scroll off, a chart that shows only older bars
    /// stays where it is.
    pub fn set_chart_shift(&mut self, on: bool) {
        if self.scroll.shift == on {
            return;
        }
        let at_end = self.at_end();
        self.scroll.shift = on;
        self.sync_shift_room();
        if on || at_end || self.scroll.auto {
            self.slide = None;
            self.stop_seeking();
            self.go_home();
        }
        self.dirty = true;
    }

    /// The page asks the chart to stay where it is for a while, also with
    /// auto scroll on. It does so while the user picks the bar that a bar
    /// replay starts from: they must be able to go back to an old bar and
    /// click it, while new prices keep coming.
    pub fn hold_place(&mut self, on: bool) {
        self.scroll_hold = on;
    }

    /// A new price came in. With auto scroll on, the chart goes to the
    /// newest bar,  under the upper marker with chart
    /// shift on, at the right edge with chart shift off. So a chart that
    /// the user moved away comes back with the next price.
    ///
    /// While the user holds the chart with a press or with two fingers, it
    /// stays where it is held. It goes back with the first price after the
    /// press is lifted. With auto scroll off the chart never moves by itself.
    pub(crate) fn follow_price(&mut self) {
        if !self.scroll.auto
            || self.held_by_other()
            || self.scroll_hold
            || matches!(self.drag, Some(Drag::Pan { .. } | Drag::Pinch))
        {
            return;
        }
        self.slide = None;
        self.go_home();
    }

    /// True while the user drags one of the two markers.
    pub fn dragging_mark(&self) -> bool {
        matches!(self.drag, Some(Drag::Mark { .. }))
    }

    /// Pixel position of the upper marker, counted from the left.
    pub fn shift_x(&self) -> f64 {
        self.view.plot_w() * (1.0 - self.scroll.shift_part)
    }

    /// Pixel position of the lower marker, counted from the left.
    pub fn fixed_x(&self) -> f64 {
        self.view.plot_w() * self.scroll.fixed_part
    }

    /// True when the newest bar is on the screen, or left of the screen.
    fn at_end(&self) -> bool {
        self.view.right >= self.series.len() as f64
    }

    /// Where the right edge of the view is when the chart shows the newest
    /// of `count` bars. With chart shift on, the middle of the newest bar
    /// sits under the upper marker. With chart shift off, the newest bar
    /// sits at the right edge of the chart.
    pub(crate) fn home_right(&self, count: usize) -> f64 {
        let n = count as f64;
        if !self.scroll.shift {
            return n;
        }
        let room = self.view.plot_w() * self.scroll.shift_part / self.view.bar_width;
        (n - 0.5 + room).max(n)
    }

    /// Show the newest bars, at the zoom the chart has now.
    pub(crate) fn go_home(&mut self) {
        let n = self.series.len();
        self.view.right = self.home_right(n);
        self.keep_view_in_range();
        self.dirty = true;
    }

    /// True when the chart sits where `go_home` would put it.
    pub(crate) fn at_home(&self) -> bool {
        let n = self.series.len();
        let mut home = self.view;
        home.right = self.home_right(n);
        home.keep_in_range(n);
        ((self.view.right - home.right) * self.view.bar_width).abs() <= 1.5 * self.view.scale
    }

    /// Zoom from the keyboard. With auto scroll off, the bar under the
    /// lower marker stays in place. With auto scroll on, the bar at pixel
    /// `middle_x` does.
    pub fn zoom_keys(&mut self, factor: f64, middle_x: f64) {
        let anchor = if self.scroll.auto {
            middle_x
        } else {
            self.fixed_x()
        };
        self.zoom(factor, anchor);
    }

    /// The time at pixel `x`. A place inside a bar gives a time inside that
    /// bar. A place left of the oldest bar gives the start of the oldest
    /// bar, and a place right of the newest bar gives the end of the newest
    /// bar. `None` when the chart has no bars.
    pub fn time_at_x(&self, x: f64) -> Option<i64> {
        let n = self.series.len();
        if n == 0 {
            return None;
        }
        let at = self.view.index_at(x).clamp(0.0, n as f64);
        let index = (at.floor() as usize).min(n - 1);
        let part = at - index as f64;
        Some(self.series.time(index) + (part * self.bar_step() as f64).round() as i64)
    }

    /// Replace all the data after the bar length changed: the same market,
    /// with longer or shorter bars.
    ///
    /// With auto scroll on, the chart shows the newest bars, like
    /// [`Chart::set_bars`].
    ///
    /// With auto scroll off, the time under the lower marker stays there,
    /// and a bar stays as wide as it was. When the new bars do not go back
    /// to that time, the chart shows the oldest of them and asks for older
    /// bars (see [`Chart::needs_older_bars`]) until the time is there.
    pub fn set_bars_new_length(&mut self, bars: &[Bar]) {
        self.resume_older_loading();
        let time = if self.scroll.auto {
            None
        } else {
            self.time_at_x(self.fixed_x())
        };
        let bar_width = self.view.bar_width;
        self.set_bars_keep_zoom(bars);
        let Some(time) = time else { return };
        if self.series.is_empty() {
            return;
        }
        self.view.bar_width = bar_width;
        self.keep_view_in_range();
        self.start_seek(time);
        self.seek_step();
    }

    /// Put the time the chart is on its way back to under the lower
    /// marker, if the bars go back that far by now. If they do not, show
    /// the oldest bars, so the page loads older ones. The page covers the
    /// chart meanwhile, so the user does not see it move from load to load.
    pub(crate) fn seek_step(&mut self) {
        let Some(seek) = self.seek else { return };
        let n = self.series.len();
        if n == 0 {
            self.clear_seek();
            return;
        }
        // How many bars fit between the lower marker and the right edge.
        let right_of_mark = (self.view.plot_w() - self.fixed_x()) / self.view.bar_width;
        if seek.time >= self.series.time(0) {
            let index = self.series.index_at_time(seek.time).unwrap_or(0);
            let part = ((seek.time - self.series.time(index)) as f64
                / self.bar_step().max(1) as f64)
                .clamp(0.0, 1.0);
            self.view.right = index as f64 + part + right_of_mark;
            self.clear_seek();
        } else {
            self.view.right = right_of_mark;
        }
        self.keep_view_in_range();
        self.slide = None;
        self.dirty = true;
    }

    /// Older bars were put in front of the data. A chart that is on its
    /// way back to a time looks again if the time is there now.
    pub(crate) fn seek_loaded(&mut self, added: usize) {
        let Some(mut seek) = self.seek else { return };
        seek.loaded = seek.loaded.saturating_add(added);
        self.seek = Some(seek);
        let reached = seek.time >= self.series.time(0);
        if !reached && seek.loaded >= self.older.most {
            self.clear_seek();
            self.scroll_notices.push(not_enough_text(self.older.most));
            return;
        }
        self.seek_step();
    }

    /// The page says that the source has no older bars to give. A chart
    /// that was on its way back to a time stops at the oldest bars.
    pub fn no_older_bars(&mut self) {
        if self.clear_seek() {
            self.scroll_notices.push(
                "There are no candles that far back. The chart shows the oldest ones.".to_string(),
            );
            self.dirty = true;
        }
    }

    /// True while the chart is on its way back to a time, and loads older
    /// bars for it.
    pub fn is_seeking(&self) -> bool {
        self.seek.is_some()
    }

    /// Forget what was learned about the previous source. Call this when a
    /// new feed is attached to the chart.
    pub fn reset_older_source(&mut self) {
        self.older_source = OlderSource::default();
    }

    /// The next older-history request. Zero means the source is cooling down
    /// after a failure, or has already said there is nothing older. While
    /// seeking, the request never exceeds the remaining configured maximum.
    pub fn older_request(&mut self, now_ms: f64) -> OlderRequest {
        if !now_ms.is_finite() || now_ms < self.older_source.retry_after_ms {
            return OlderRequest {
                count: 0,
                generation: self.seek_generation,
            };
        }
        if self.older_source.exhausted {
            let oldest = (!self.series.is_empty()).then(|| self.series.time(0));
            let old_bars_were_dropped = match (oldest, self.older_source.exhausted_before) {
                (Some(now), Some(before)) => now > before,
                _ => false,
            };
            if old_bars_were_dropped {
                self.older_source.exhausted = false;
                self.older_source.exhausted_before = None;
            } else {
                return OlderRequest {
                    count: 0,
                    generation: self.seek_generation,
                };
            }
        }
        let mut count = self.older.per_load;
        if let Some(limit) = self.older_source.confirmed_limit {
            count = count.min(limit);
        }
        if let Some(seek) = self.seek {
            count = count.min(self.older.most.saturating_sub(seek.loaded));
        }
        OlderRequest {
            count,
            generation: self.seek_generation,
        }
    }

    /// Decide what to do after a source request failed. A large first failure
    /// gets one smaller probe. Any ordinary failure, or a failed probe, starts
    /// the cooldown. The returned count is zero when the browser should stop.
    pub fn older_request_failed(
        &mut self,
        generation: u32,
        count: usize,
        now_ms: f64,
    ) -> OlderRequest {
        let none = OlderRequest {
            count: 0,
            generation: self.seek_generation,
        };
        if !self.older_request_is_current(generation) {
            return none;
        }
        if self
            .older_source
            .fallback_probe
            .is_some_and(|(g, _, fallback)| g == generation && fallback == count)
        {
            self.older_source.fallback_probe = None;
            self.older_source.retry_after_ms = now_ms.max(0.0) + OLDER_RETRY_MS;
            return none;
        }
        let mut fallback = count.min(OLDER_FALLBACK_BARS);
        if let Some(seek) = self.seek {
            fallback = fallback.min(self.older.most.saturating_sub(seek.loaded));
        }
        if fallback > 0 && fallback < count {
            self.older_source.fallback_probe = Some((generation, count, fallback));
            return OlderRequest {
                count: fallback,
                generation,
            };
        }
        self.older_source.retry_after_ms = now_ms.max(0.0) + OLDER_RETRY_MS;
        none
    }

    /// Record a successful response. This confirms a smaller probe, or marks
    /// the source exhausted when it supplied no new candles.
    pub fn older_request_succeeded(
        &mut self,
        generation: u32,
        count: usize,
        added: usize,
    ) -> OlderResult {
        if !self.older_request_is_current(generation) {
            return OlderResult::default();
        }
        self.finish_older_request(count, added)
    }

    /// Validate and prepend one asynchronous older-history response as one
    /// engine operation. Reaching the sought time can itself change the
    /// generation, so the response is checked before the bars are applied.
    pub fn older_bars_response(
        &mut self,
        generation: u32,
        count: usize,
        bars: &[Bar],
    ) -> (usize, OlderResult) {
        if !self.older_request_is_current(generation) {
            return (0, OlderResult::default());
        }
        let added = self.prepend_bars(bars);
        (added, self.finish_older_request(count, added))
    }

    fn finish_older_request(&mut self, count: usize, added: usize) -> OlderResult {
        self.older_source.retry_after_ms = 0.0;
        let mut result = OlderResult {
            current: true,
            ..OlderResult::default()
        };
        if let Some((_, large, fallback)) = self.older_source.fallback_probe {
            if fallback == count {
                self.older_source.confirmed_limit = Some(fallback);
                self.older_source.fallback_probe = None;
                result.limited_from = large;
                result.limited_to = fallback;
            }
        }
        if added == 0 {
            self.older_source.exhausted = true;
            self.older_source.exhausted_before =
                (!self.series.is_empty()).then(|| self.series.time(0));
            self.no_older_bars();
            result.exhausted = true;
        }
        result
    }

    /// True if an asynchronous older-history response still belongs to the
    /// seek that requested it.
    pub fn older_request_is_current(&self, generation: u32) -> bool {
        self.seek_generation == generation
    }

    /// While the chart is on its way back to a time: that time as a text,
    /// how many older bars were loaded for it so far, and how much of the
    /// way they cover. The page shows this in a loading window that covers
    /// the chart, so the user sees the chart again only when it shows the
    /// right place.
    pub fn seek_info(&self) -> Option<SeekInfo> {
        let seek = self.seek?;
        let n = self.series.len();
        // The way is counted in time: from the newest bar back to the time
        // that is wanted. So a weekend with no bars does not slow it down.
        let percent = if n == 0 {
            0
        } else {
            let newest = self.series.time(n - 1);
            let covered =
                (newest - self.series.time(0)) as f64 / (newest - seek.time).max(1) as f64;
            (covered * 100.0).floor().clamp(0.0, 99.0) as u32
        };
        Some(SeekInfo {
            time: self.written(seek.time).full(),
            loaded: seek.loaded,
            percent,
        })
    }

    /// Stop going back to a time. The user moved the chart themselves, or
    /// pressed "Stop" in the loading window. The chart stays where it is:
    /// at the oldest bars that were loaded so far.
    pub fn stop_seeking(&mut self) {
        if self.clear_seek() {
            self.dirty = true;
        }
    }

    /// The loading window's Stop button ends the seek and prevents ordinary
    /// left-buffer prefetch from immediately starting again. Moving or
    /// zooming the chart resumes older-history loading.
    pub fn pause_older_loading(&mut self) {
        self.stop_seeking();
        self.older_loading_paused = true;
    }

    pub(crate) fn resume_older_loading(&mut self) {
        self.older_loading_paused = false;
    }

    /// The marker that a press at this point takes hold of, if one is shown
    /// there. `touch` is true for a finger, which needs a bigger target.
    pub(crate) fn mark_at(&self, x: f64, y: f64, touch: bool) -> Option<Mark> {
        let s = self.view.scale;
        let ph = self.view.plot_h();
        let reach = if touch {
            MARK_REACH_TOUCH
        } else {
            MARK_REACH_MOUSE
        } * s;
        let tall = MARK_H * s + reach;
        if self.scroll.shift && (x - self.shift_x()).abs() <= reach && y >= 0.0 && y <= tall {
            return Some(Mark::Shift);
        }
        if !self.scroll.auto
            && (x - self.fixed_x()).abs() <= reach
            && y >= ph - reach * 0.5
            && y <= ph + tall
        {
            return Some(Mark::Fixed);
        }
        None
    }

    /// Take hold of a marker with a press at pixel `x`. The distance from
    /// the press to the marker is kept, so the marker does not jump.
    pub(crate) fn mark_drag(&self, mark: Mark, x: f64) -> Drag {
        let at = match mark {
            Mark::Shift => self.shift_x(),
            Mark::Fixed => self.fixed_x(),
        };
        Drag::Mark {
            mark,
            offset: at - x,
        }
    }

    /// Move a marker to pixel `x`. It stops at its limits.
    pub(crate) fn mark_move(&mut self, mark: Mark, x: f64) {
        let pw = self.view.plot_w();
        if pw < 1.0 {
            return;
        }
        match mark {
            Mark::Shift => {
                let part = (1.0 - x / pw).clamp(SHIFT_LEAST, SHIFT_MOST);
                if part != self.scroll.shift_part {
                    // The newest bar goes with the marker, if it is on
                    // screen, or if the next price would bring it there.
                    let at_end = self.at_end();
                    self.scroll.shift_part = part;
                    self.sync_shift_room();
                    if at_end || self.scroll.auto {
                        self.go_home();
                    }
                }
            }
            Mark::Fixed => self.scroll.fixed_part = (x / pw).clamp(FIXED_LEAST, FIXED_MOST),
        }
        self.dirty = true;
    }

    /// Draw the markers that are shown now: the upper one while chart shift
    /// is on, the lower one while auto scroll is off. A marker under the
    /// pointer is brighter. A marker that is dragged has a dashed line down
    /// the chart, so the user sees which bar it points at. The lower marker
    /// is amber and beats right after auto scroll was switched off.
    pub(crate) fn draw_scroll_marks(&self, scene: &mut Scene) {
        let view = self.view;
        let s = view.scale;
        let ph = view.plot_h();
        let line = s.round().max(1.0);
        let held = match self.drag {
            Some(Drag::Mark { mark, .. }) => Some(mark),
            _ => None,
        };
        let under_pointer = self.pointer.and_then(|(x, y)| self.mark_at(x, y, false));
        let quiet = mix(self.theme.ground, self.theme.plain, 0.6);
        let flash = self.flash_look(quiet);
        let mut draw = |mark: Mark, x: f64, y: f64, tip_down: bool| {
            let x = x.round();
            if held == Some(mark) {
                scene.dashes_down(
                    x,
                    0.0,
                    ph,
                    line,
                    (5.0 * s).round().max(1.0),
                    (4.0 * s).round().max(1.0),
                    self.theme.plain,
                );
                // The time of the bar under the marker, on the time axis,
                // in the same box as the time of the crosshair.
                let n = self.series.len();
                if n > 0 {
                    let index = (view.index_at(x).floor().max(0.0) as usize).min(n - 1);
                    let at = self.written(self.series.time(index));
                    scene.label(
                        LabelKind::CrosshairTime,
                        x,
                        view.time_axis_mid(),
                        at.full(),
                        self.theme.crosshair,
                    );
                }
            }
            // A marker the user has found needs no flash any more.
            let found = held == Some(mark) || under_pointer == Some(mark);
            let (color, size) = match flash {
                Some(look) if mark == Mark::Fixed && !found => look,
                _ => (if found { self.theme.plain } else { quiet }, 1.0),
            };
            triangle(scene, x, y, tip_down, s * size, color);
        };
        if self.scroll.shift {
            draw(Mark::Shift, self.shift_x(), 0.0, true);
        }
        if !self.scroll.auto {
            draw(Mark::Fixed, self.fixed_x(), ph + line, false);
        }
    }
}

/// What the user is told when the most older bars that may be loaded were
/// not enough to get back to a time. It names the setting to raise, as the
/// chart options call it: "Most candles to go back". When that number is
/// already as high as it can be, it says to use longer bars.
fn not_enough_text(most: usize) -> String {
    let what_to_do = if most < SEEK_MOST_LIMIT {
        "Raise \"Most candles to go back\" in the chart options, then change the bar length again."
    } else {
        "This number cannot be set higher. Use longer bars to look at that time."
    };
    format!(
        "The chart may load at most {} older candles, and that is not enough to go back to that time. {what_to_do} For now the chart shows the oldest candles it loaded.",
        most.to_string()
    )
}

/// A small triangle, made of thin rows. Its middle is at `x`. With
/// `tip_down` the flat side is on top at row `y` and the tip is below it.
/// Without, the tip is at row `y` and the flat side is below it.
fn triangle(scene: &mut Scene, x: f64, y: f64, tip_down: bool, scale: f64, color: Color) {
    let rows = (MARK_H * scale).round().max(2.0) as usize;
    let half = MARK_W * scale * 0.5;
    for row in 0..rows {
        // Rows counted from the tip. The row at the tip is one pixel wide.
        let from_tip = if tip_down { rows - row } else { row + 1 };
        let side = (half * from_tip as f64 / rows as f64 - 0.5)
            .round()
            .max(0.0);
        scene.rect(x - side, y + row as f64, side * 2.0 + 1.0, 1.0, color);
    }
}
