//! The chart engine.
//!
//! Input goes in: price data, resize, pan, zoom, pointer moves.
//! A scene comes out: the list of rectangles and text labels for one frame.
//!
//! There is no browser code and no graphics card code here. That is why the
//! same engine can run in a browser, in a desktop app, and in plain tests.

use crate::clock::Clock;
use crate::drawings::{Anchor, Drawing, DrawingDrag, DrawingKind, DrawingsStep, Look};
use crate::gesture::{Drag, Slide};
use crate::indicators::Indicators;
use crate::scene::{LabelKind, Scene, Stats, Theme};
use crate::scroll::{Flash, OlderBars, OlderSource, Scroll, Seek};
use crate::series::{Bar, Series};
use crate::ticks::{DateTime, format_price, nice_bar_step, nice_step};
use crate::view::{PriceScale, View};

const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;
/// The grid lines are thin dotted lines: a small dot, then a longer gap.
/// The two lines of the crosshair are dashed, so they are told apart from
/// the grid at a glance. All four sizes are in layout pixels.
const GRID_DOT: f64 = 1.0;
const GRID_GAP: f64 = 5.0;
const CROSSHAIR_DASH: f64 = 5.0;
const CROSSHAIR_GAP: f64 = 4.0;
/// How many of the newest bars are looked at to find the bar the grid is counted from.
const GRID_ANCHOR_SEARCH: usize = 5000;

/// The most bars the chart keeps, unless the page sets another number.
/// 200,000 bars need about 14 MB.
pub const MOST_BARS_AT_START: usize = 200_000;
/// Bars this far to the left of the screen are never dropped, and neither
/// are the bars of two more screens. So a scroll back or a zoom out finds
/// its bars still there.
const KEEP_LEFT_OF_SCREEN: f64 = 2000.0;

pub struct Chart {
    read_only: bool,
    pub(crate) series: Series,
    pub(crate) view: View,
    pub(crate) price: PriceScale,
    /// Where the pointer is, in real pixels, if it is over the chart.
    pub(crate) linked: crate::linked::Linked,
    pub(crate) pointer: Option<(f64, f64)>,
    pub(crate) theme: Theme,
    /// Digits after the point when prices are written.
    pub(crate) decimals: usize,
    /// True when something changed and the chart must be drawn again.
    pub(crate) dirty: bool,
    /// How much the user stretched the price scale. 1 means it just fits the bars on screen.
    pub(crate) price_stretch: f64,
    /// Where the legend starts, in layout pixels from the top.
    pub(crate) legend_top: f64,
    /// What the pressed pointer is dragging, if anything.
    pub(crate) drag: Option<Drag>,
    /// The chart sliding on after a flick.
    pub(crate) slide: Option<Slide>,
    /// Length of one bar in milliseconds. It is used to build bars from single prices.
    pub(crate) bar_ms: i64,
    /// The most bars to keep. 0 means every bar is kept.
    pub(crate) most_bars: usize,
    /// How many bars the page gave in one piece the last time. That many
    /// are always kept, even if it is more than `most_bars`.
    pub(crate) bars_given: usize,
    /// The clock of the source and the clock to show. See `clock.rs`.
    pub(crate) clock: Clock,
    /// What the user drew on the chart. See `drawings.rs`.
    pub(crate) drawings: Vec<Drawing>,
    pub(crate) drawing_tool: Option<DrawingKind>,
    /// The first point of a line or a box, while the second is still to come.
    pub(crate) drawing_start: Option<Anchor>,
    /// The second point of a drawing that needs three, while the third is still to come.
    pub(crate) drawing_mid: Option<Anchor>,
    /// The third and later points that are set, of a drawing with many points.
    pub(crate) drawing_more: Vec<Anchor>,
    /// The points of a stroke of the brush, while the pointer is still pressed.
    pub(crate) drawing_stroke: Option<Vec<Anchor>>,
    pub(crate) drawing_selected: Option<usize>,
    /// The drawing under the pointer. It is drawn with a glow.
    pub(crate) drawing_hover: Option<usize>,
    pub(crate) drawing_drag: Option<DrawingDrag>,
    /// The drawings as they were before each change, for undo and redo.
    pub(crate) drawing_undo: Vec<DrawingsStep>,
    pub(crate) drawing_redo: Vec<DrawingsStep>,
    /// The drawing that "copy" took, for "paste".
    pub(crate) drawing_copied: Option<Drawing>,
    /// A look the user tries on a drawing before keeping it: which
    /// drawing, and the look.
    pub(crate) drawing_look_try: Option<(usize, Look)>,
    /// The tool stays on after a drawing is made.
    pub(crate) drawing_keep_tool: bool,
    /// The spot on the selected drawing that the user pressed last, as a bar
    /// number and a price. The settings of the drawing show up next to it.
    pub(crate) drawing_focus: Option<(f64, f64)>,
    /// Shift is held: a line snaps to level, upright or 45 degrees.
    pub(crate) drawing_level: bool,
    /// The magnet switch, and the key that turns it around while it is held.
    pub(crate) drawing_magnet: bool,
    pub(crate) drawing_magnet_key: bool,
    /// While this is on, no drawing can be moved.
    pub(crate) drawing_lock_all: bool,
    /// While this is on, the drawings are not shown.
    pub(crate) drawing_hide_all: bool,
    /// The look the user gave each kind of drawing last. A new drawing of that kind starts with it.
    pub(crate) drawing_looks: Vec<(DrawingKind, Look)>,
    /// The newest price that the alerts were checked against.
    pub(crate) alert_last: Option<f64>,
    /// Messages of alerts that the price crossed, until the page takes them.
    pub(crate) alert_notices: Vec<String>,
    pub(crate) partial_price_line: bool,
    /// The start time of the bar that the upright grid lines are counted
    /// from. See [`Chart::grid_anchor_index`].
    pub(crate) grid_anchor: Option<i64>,
    /// Auto scroll and chart shift, and where their two markers are. See `scroll.rs`.
    pub(crate) scroll: Scroll,
    /// A time the chart is on its way back to, after the bar length changed.
    pub(crate) seek: Option<Seek>,
    /// Changes whenever a seek starts or ends. The browser gives this
    /// number back with an older-history response, so a response that was
    /// already in flight when the user pressed Stop can be discarded.
    pub(crate) seek_generation: u32,
    /// The loading window's Stop button pauses automatic older-history
    /// requests until the user moves or zooms the chart again.
    pub(crate) older_loading_paused: bool,
    /// What was learned from the current source while asking for older bars.
    pub(crate) older_source: OlderSource,
    /// Messages about going back to a time, until the page takes them.
    pub(crate) scroll_notices: Vec<String>,
    /// The page asked the chart to stay where it is, also with auto scroll on.
    pub(crate) scroll_hold: bool,
    /// The lower marker shows itself for a moment, right after auto scroll
    /// was switched off. See `scroll.rs`.
    pub(crate) mark_flash: Option<Flash>,
    /// The page says that something covers the lower marker now. A marker
    /// that wants to show itself waits until it can be seen.
    pub(crate) mark_covered: bool,
    /// The user asked their computer for less motion. Nothing on the chart
    /// then moves only to be seen.
    pub(crate) less_motion: bool,
    /// How older bars are loaded: how many in one go, and the most that
    /// are loaded to get back to a time. The user sets both.
    pub(crate) older: OlderBars,
    /// The indicators: their scripts, their values and their panes. See `indicators/mod.rs`.
    pub(crate) indicators: Indicators,
}

impl Chart {
    pub fn read_only(&self) -> bool {
        self.read_only
    }
    pub fn set_read_only(&mut self, on: bool) {
        self.read_only = on;
    }
    /// Make an empty chart. `width` and `height` are in real pixels. `scale` is
    /// how many real pixels one layout pixel is.
    pub fn new(width: f64, height: f64, scale: f64) -> Self {
        let view = View::new(width, height, scale);
        Chart {
            read_only: false,
            series: Series::new(),
            view,
            price: PriceScale::fit(0.0, 1.0, view.plot_h()),
            linked: Default::default(),
            pointer: None,
            theme: Theme::default(),
            decimals: 5,
            dirty: true,
            price_stretch: 1.0,
            legend_top: 12.0,
            drag: None,
            slide: None,
            bar_ms: 60_000,
            most_bars: MOST_BARS_AT_START,
            bars_given: 0,
            clock: Clock::default(),
            drawings: Vec::new(),
            drawing_tool: None,
            drawing_start: None,
            drawing_mid: None,
            drawing_more: Vec::new(),
            drawing_stroke: None,
            drawing_selected: None,
            drawing_hover: None,
            drawing_drag: None,
            drawing_undo: Vec::new(),
            drawing_redo: Vec::new(),
            drawing_copied: None,
            drawing_look_try: None,
            drawing_keep_tool: false,
            drawing_focus: None,
            drawing_level: false,
            drawing_magnet: false,
            drawing_magnet_key: false,
            drawing_lock_all: false,
            drawing_hide_all: false,
            drawing_looks: Vec::new(),
            alert_last: None,
            alert_notices: Vec::new(),
            // The line of the newest price starts at the newest bar. It does
            // not run over the old candles. The user can switch that off.
            partial_price_line: true,
            grid_anchor: None,
            scroll: Scroll::default(),
            seek: None,
            seek_generation: 0,
            older_loading_paused: false,
            older_source: OlderSource::default(),
            scroll_notices: Vec::new(),
            scroll_hold: false,
            mark_flash: None,
            mark_covered: false,
            less_motion: false,
            older: OlderBars::default(),
            indicators: Indicators::default(),
        }
    }

    /// The bar that the upright grid lines are counted from. The chart must
    /// have bars.
    ///
    /// The grid has a line every so many bars, so the lines are always the
    /// same distance apart. They are counted from one fixed bar, and that
    /// bar is remembered by its time. So when older bars are loaded, or the
    /// oldest are dropped, the lines stay on the same candles.
    ///
    /// The bar is picked once: the newest bar that starts a day. If there
    /// is none, one that starts an hour. If there is none, the newest bar.
    /// Then the times under the lines are round where the data has no break.
    /// The day and the hour are those of the clock the times are written
    /// on. A new bar is picked only when the old one is not in the data
    /// any more, and when that clock changes.
    /// How many bars lie between two upright grid lines, at this zoom.
    fn grid_every(&self) -> i64 {
        nice_bar_step(110.0 * self.view.scale / self.view.bar_width) as i64
    }

    fn grid_anchor_index(&mut self) -> usize {
        let n = self.series.len();
        let kept = self.grid_anchor.and_then(|time| {
            self.series
                .index_at_time(time)
                .filter(|index| self.series.time(*index) == time)
        });
        if let Some(index) = kept {
            return index;
        }
        let from = n.saturating_sub(GRID_ANCHOR_SEARCH);
        let keeps_date = self.bar_step() >= DAY_MS;
        let written = |index: usize| {
            if keeps_date {
                self.series.time(index)
            } else {
                self.clock.shown(self.series.time(index))
            }
        };
        let newest_on = |unit: i64| {
            (from..n)
                .rev()
                .find(|index| written(*index).rem_euclid(unit) == 0)
        };
        let index = newest_on(DAY_MS)
            .or_else(|| newest_on(HOUR_MS))
            .unwrap_or(n - 1);
        self.grid_anchor = Some(self.series.time(index));
        index
    }

    /// Replace all the data and show the newest bars.
    pub fn set_bars(&mut self, bars: &[Bar]) {
        self.set_bars_with_zoom(bars, false);
    }

    /// Replace all the data and show the newest bars without changing how
    /// wide a candle is. This is for moving from one market to another while
    /// keeping the zoom the user chose.
    pub fn set_bars_keep_zoom(&mut self, bars: &[Bar]) {
        self.set_bars_with_zoom(bars, true);
    }

    fn set_bars_with_zoom(&mut self, bars: &[Bar], keep_zoom: bool) {
        self.forget_other_time();
        let bar_width = self.view.bar_width;
        self.resume_older_loading();
        self.stop_seeking();
        // The old data is let go first, so the old and the new are never both held.
        self.series = Series::new();
        self.series = Series::from_bars(bars);
        self.bars_given = self.series.len();
        self.view.reset(self.series.len());
        if keep_zoom {
            self.view.bar_width = bar_width;
        }
        // The newest bar goes to its place: under the upper marker when
        // chart shift is on.
        self.go_home();
        self.price_stretch = 1.0;
        self.drag = None;
        self.slide = None;
        self.check_alerts();
        self.dirty = true;
    }

    /// Replace all the data, but keep looking at the same place, counted
    /// from the newest bar. This is for loading the data again after the
    /// link to the price source was lost for a while.
    pub fn replace_bars(&mut self, bars: &[Bar]) {
        let from_end = self.series.len() as f64 - self.view.right;
        self.series = Series::new();
        self.series = Series::from_bars(bars);
        self.bars_given = self.series.len();
        self.view.right = self.series.len() as f64 - from_end;
        self.view.keep_in_range(self.series.len());
        self.check_alerts();
        self.dirty = true;
    }

    /// Put older bars in front of the data. The view stays on the same bars.
    /// Only bars older than the oldest loaded bar are used. Returns how many
    /// bars were added.
    pub fn prepend_bars(&mut self, bars: &[Bar]) -> usize {
        let oldest = if self.series.is_empty() {
            i64::MAX
        } else {
            self.series.time(0)
        };
        // Most often every bar is older, and the list is used as it is.
        let filtered: Vec<Bar>;
        let older: &[Bar] = if bars.iter().all(|b| b.time < oldest) {
            bars
        } else {
            filtered = bars.iter().copied().filter(|b| b.time < oldest).collect();
            &filtered
        };
        let added = older.len();
        if added == 0 {
            return 0;
        }
        self.series.prepend(older);
        self.view.right += added as f64;
        self.view.keep_in_range(self.series.len());
        // A chart that is on its way back to a time looks if it is there now.
        self.seek_loaded(added);
        self.check_alerts();
        self.dirty = true;
        added
    }

    /// Take a bar from a live price source. A bar with the same time as the
    /// newest bar replaces it. A bar with a later time is added. An older
    /// bar is ignored. Returns true if the chart changed.
    pub fn apply_bar(&mut self, bar: Bar) -> bool {
        match self.series.last() {
            Some(last) if bar.time < last.time => return false,
            Some(last) if bar.time == last.time => self.update_last(bar),
            _ => self.push_bar(bar),
        }
        true
    }

    /// How long one bar of the chart is, in milliseconds.
    pub fn bar_length(&self) -> i64 {
        self.bar_ms
    }

    /// Say how long one bar is, in milliseconds. This is only needed for a
    /// source that sends single prices (see [`Chart::apply_tick`]).
    pub fn set_bar_length(&mut self, ms: i64) {
        if ms > 0 {
            self.bar_ms = ms;
        }
    }

    /// Take one price from a source that sends single prices and no
    /// ready-made bars. The chart builds the bars itself: a price inside the
    /// time of the newest bar changes that bar, and a later price starts a
    /// new bar. A price older than the newest bar is ignored. Returns true
    /// if the chart changed.
    pub fn apply_tick(&mut self, time_ms: i64, price: f64, volume: f64) -> bool {
        if !price.is_finite() {
            return false;
        }
        let volume = if volume.is_finite() && volume > 0.0 {
            volume
        } else {
            0.0
        };
        let length = self.bar_ms;
        match self.series.last() {
            Some(last) if time_ms < last.time => false,
            Some(mut last) if time_ms < last.time + length => {
                last.high = last.high.max(price);
                last.low = last.low.min(price);
                last.close = price;
                last.volume += volume;
                self.update_last(last);
                true
            }
            newest => {
                // New bars start on the same time grid as the bars before them.
                let start = match newest {
                    Some(last) => last.time + (time_ms - last.time) / length * length,
                    None => time_ms.div_euclid(length) * length,
                };
                self.push_bar(Bar {
                    time: start,
                    open: price,
                    high: price,
                    low: price,
                    close: price,
                    volume,
                });
                true
            }
        }
    }

    /// How many whole bars are missing between the newest bar and a live
    /// price that came at `time_ms`. 0 when the price belongs to the newest
    /// bar, or to the bar right after it.
    ///
    /// A page asks this for the first live price after a load. The first
    /// load of some sources ends well before their live prices start. For
    /// example a source that counts time on its own clock, hours ahead of
    /// the clock of the page. The page then loads the bars in between,
    /// before it lets the live prices in. Without that, the chart would show
    /// a jump in time with hours of bars missing.
    pub fn bars_missing_before(&self, time_ms: i64) -> usize {
        match self.series.last() {
            Some(last) => ((time_ms - last.time) / self.bar_ms - 1).max(0) as usize,
            _ => 0,
        }
    }

    /// How many bars are to the left of the screen. A page uses this to
    /// know when to load older bars.
    pub fn bars_left_of_view(&self) -> f64 {
        self.view.left().max(0.0)
    }

    /// Prefetch until two plot widths of bars are available to the left.
    /// A chart that is on its way back to a time needs older bars until it
    /// is there (see `scroll.rs`).
    pub fn needs_older_bars(&self) -> bool {
        !self.older_loading_paused
            && !self.series.is_empty()
            && (self.seek.is_some() || self.bars_left_of_view() < 2.0 * self.view.bars_across())
    }

    /// Add a new bar at the end. With auto scroll on, the chart goes to the
    /// newest bar. With auto scroll off the view stays where it is.
    pub fn push_bar(&mut self, bar: Bar) {
        self.series.push(bar);
        self.keep_view_in_range();
        self.follow_price();
        self.check_alerts();
        self.dirty = true;
        self.drop_far_old_bars();
    }

    /// Set the most bars the chart keeps. 0 means every bar is kept.
    ///
    /// When more bars than this pile up, the oldest ones are dropped, but
    /// only bars far to the left of the screen. A page that loads older bars
    /// when the user scrolls back gets asked for them again in the same way.
    /// Bars that the page gave in one piece are always kept, however many.
    pub fn set_most_bars(&mut self, most: usize) {
        self.most_bars = most;
    }

    pub fn most_bars(&self) -> usize {
        self.most_bars
    }

    /// Drop the oldest bars when too many are kept. Returns how many were dropped.
    ///
    /// Nothing is dropped while the user holds or slides the chart, or
    /// during a replay. Bars on the screen, and a good piece to the left of
    /// it, always stay. So while the user looks at old bars, more than
    /// `most_bars` can be kept. They go when the user is back at newer bars.
    pub(crate) fn drop_far_old_bars(&mut self) -> usize {
        let n = self.series.len();
        let most = self.most_bars.max(self.bars_given);
        // Dropping costs some work, so it waits until a good number of bars is over.
        let over = (most / 8).max(1);
        if self.most_bars == 0 || n <= most + over {
            return 0;
        }
        if self.drag.is_some() || self.slide.is_some() {
            return 0;
        }
        let keep_from = self.view.left() - self.view.bars_across() * 2.0 - KEEP_LEFT_OF_SCREEN;
        let count = (n - most).min(keep_from.floor().max(0.0) as usize);
        if count < over {
            return 0;
        }
        self.series.drop_oldest(count);
        // The view stays on the same bars. Their numbers are now lower.
        self.view.right -= count as f64;
        self.keep_view_in_range();
        self.dirty = true;
        count
    }

    /// Replace the newest bar. This is what a live price update does.
    pub fn update_last(&mut self, bar: Bar) {
        self.series.update_last(bar);
        // With auto scroll on, every new price takes the chart to the newest bar.
        self.follow_price();
        self.check_alerts();
        self.dirty = true;
    }

    /// The chart area changed size, or moved to a screen with another scale.
    pub fn resize(&mut self, width: f64, height: f64, scale: f64) {
        if width == self.view.width && height == self.view.height && scale == self.view.scale {
            return;
        }
        // A chart that sits at the newest bar stays there.
        let home = (self.scroll.auto || self.scroll.shift) && self.at_home();
        // Keep bars the same size for the eye when only the screen scale changes.
        self.view.bar_width *= scale / self.view.scale;
        self.view.width = width;
        self.view.height = height;
        self.view.scale = scale;
        // The panes of the indicators take a part of the new height.
        self.sync_panes();
        self.view.keep_in_range(self.series.len());
        if home {
            self.go_home();
        }
        self.dirty = true;
    }

    /// Move the view sideways by `dx` real pixels.
    pub fn pan(&mut self, dx: f64) {
        self.resume_older_loading();
        self.slide = None;
        self.stop_seeking();
        let before = self.view;
        self.pan_view(dx);
        self.dirty |= self.view != before;
    }

    /// Move the view using the range rule of the current mode.
    pub(crate) fn pan_view(&mut self, dx: f64) {
        let count = self.series.len();
        self.view.pan(dx, count);
    }

    /// Keep the view inside its data. A replay may leave empty room when it
    /// zooms beyond all of its currently loaded candles.
    pub(crate) fn keep_view_in_range(&mut self) {
        let count = self.series.len();
        self.view.keep_in_range(count);
    }

    /// Zoom by `factor`, keeping the bar under pixel `anchor_x` in place.
    /// With auto scroll or chart shift on, a chart that sits at the newest
    /// bar keeps that bar in its place: at the right edge, or under the
    /// upper marker.
    pub fn zoom(&mut self, factor: f64, anchor_x: f64) {
        self.resume_older_loading();
        self.slide = None;
        self.stop_seeking();
        let before = self.view;
        let home = (self.scroll.auto || self.scroll.shift) && self.at_home();
        self.view.zoom(factor, anchor_x, self.series.len());
        if home {
            self.go_home();
        }
        self.dirty |= self.view != before;
    }

    /// Go back to the newest bars at the starting zoom, with the price scale fitted to the bars.
    pub fn reset_view(&mut self) {
        self.resume_older_loading();
        self.stop_seeking();
        self.view.reset(self.series.len());
        self.go_home();
        self.price_stretch = 1.0;
        self.slide = None;
        self.dirty = true;
    }

    /// The pointer moved to this position, in real pixels.
    pub fn pointer_move(&mut self, x: f64, y: f64) {
        if self.pointer != Some((x, y)) {
            self.pointer = Some((x, y));
            self.dirty = true;
        }
    }

    /// The pointer left the chart.
    pub fn pointer_leave(&mut self) {
        if self.pointer.take().is_some() {
            self.dirty = true;
        }
    }

    pub fn set_decimals(&mut self, decimals: usize) {
        self.decimals = decimals;
        self.dirty = true;
    }

    /// Where the legend starts, in layout pixels from the top. A page that puts
    /// its own buttons in the top left corner moves the legend below them.
    pub fn set_legend_top(&mut self, layout_px: f64) {
        self.legend_top = layout_px.max(0.0);
        self.dirty = true;
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.dirty = true;
    }

    pub fn theme(&self) -> Theme {
        self.theme
    }

    pub fn series(&self) -> &Series {
        &self.series
    }

    /// Set the clock of the source and the clock to show (see `clock.rs`).
    /// The times of the bars and of the trades stay as they are. Only how
    /// a time is written changes.
    pub fn set_clock(&mut self, clock: Clock) {
        if self.clock == clock {
            return;
        }
        self.clock = clock;
        // The grid lines go to round times of the new clock.
        self.grid_anchor = None;
        self.dirty = true;
    }

    pub fn clock(&self) -> &Clock {
        &self.clock
    }

    /// The time of a bar, as it is written on the chart.
    ///
    /// A bar of one day or longer keeps the date the source gives it. Such
    /// a bar stands for one day of the market. Another clock must not move
    /// it to the day before.
    pub(crate) fn written(&self, ms: i64) -> DateTime {
        DateTime::from_ms(if self.bar_step() >= DAY_MS {
            ms
        } else {
            self.clock.shown(ms)
        })
    }

    /// A time of the source, as the chart writes it: "24 Nov 2026 09:05".
    pub fn time_text(&self, ms: i64) -> String {
        self.written(ms).full()
    }

    /// From when to when, as the chart writes it: "12 Dec 2026 23:40 →
    /// 13 Dec 13:50". The second time leaves out what it shares with the first.
    pub fn span_text(&self, from: i64, to: i64) -> String {
        let (from, to) = (self.written(from), self.written(to));
        format!("{} → {}", from.full(), to.full())
    }

    /// Move the view so that the bar of this time is in the middle. Returns
    /// false if the chart has no bar that old. The view then stays as it is.
    ///
    /// With auto scroll on, the next price would take the chart back to the
    /// newest bar. So auto scroll is switched off here, and the user is told.
    pub fn show_time(&mut self, time_ms: i64) -> bool {
        let Some(index) = self.series.index_at_time(time_ms) else {
            return false;
        };
        self.stay_at_time();
        self.view.right = index as f64 + self.view.bars_across() / 2.0;
        self.keep_view_in_range();
        self.slide = None;
        self.stop_seeking();
        self.dirty = true;
        true
    }

    /// The chart goes to an older time and should stay there. With auto
    /// scroll on, the next price would take it back to the newest bar, so
    /// auto scroll is switched off, and the user is told.
    pub(crate) fn stay_at_time(&mut self) {
        if self.scroll.auto {
            self.scroll.auto = false;
            // The lower marker comes up now. It shows itself for a moment.
            self.start_flash();
            self.scroll_notices
                .push(crate::scroll::AUTO_SCROLL_OFF.to_string());
        }
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// The price scale used by the last frame.
    pub fn price_scale(&self) -> PriceScale {
        self.price
    }

    /// True when something changed since the last `build`.
    pub fn needs_draw(&self) -> bool {
        self.dirty
    }

    /// Ask for the chart to be drawn again, even if nothing changed.
    pub fn request_draw(&mut self) {
        self.dirty = true;
    }

    /// Fill `scene` with everything to draw for this frame.
    pub fn build(&mut self, scene: &mut Scene) {
        scene.clear();
        scene.background = self.theme.ground;
        self.dirty = false;

        let view = self.view;
        let theme = self.theme;
        let s = view.scale;
        let (pw, ph) = (view.plot_w(), view.plot_h());
        let n = self.series.len();
        scene.stats.bars_total = n;
        if pw < 1.0 || ph < 1.0 {
            return;
        }
        // The values of the indicators for the bars as they are now.
        self.work_out_indicators();
        // The bar the upright grid lines are counted from.
        let grid_anchor = if n > 0 {
            self.grid_anchor_index() as i64
        } else {
            0
        };
        // Thickness of a thin line: one layout pixel, as a whole number of real pixels.
        let line = s.round().max(1.0);
        // The dots of the grid and the dashes of the crosshair, in whole real pixels.
        let whole = |layout_px: f64| (layout_px * s).round().max(1.0);
        let (dot, dot_gap) = (whole(GRID_DOT), whole(GRID_GAP));
        let (dash, dash_gap) = (whole(CROSSHAIR_DASH), whole(CROSSHAIR_GAP));

        // Pick the level to draw from, so one drawn bar is at least one pixel wide.
        let k = self.series.level_for(view.bar_width, 1.0);
        let step = 1usize << k;
        let bw = view.bar_width * step as f64;
        let j1 =
            ((view.right / step as f64).ceil().max(0.0) as usize).min(self.series.level_len(k));
        let j0 = ((view.left() / step as f64).floor().max(0.0) as usize).min(j1);

        // Fit the price scale to the bars on screen.
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for j in j0..j1 {
            let b = self.series.get(k, j);
            low = low.min(b.low);
            high = high.max(b.high);
        }
        if j0 < j1 {
            self.price = PriceScale::fit(low, high, ph).stretched(self.price_stretch);
        } else {
            self.price.height = ph;
        }
        let price = self.price;

        // Flat grid lines, at round prices.
        let rows = (ph / (64.0 * s)).max(2.0);
        let price_step = nice_step((price.top - price.bottom) / rows);
        let first_row = (price.bottom / price_step).ceil() as i64;
        let last_row = (price.top / price_step).floor() as i64;
        for i in first_row..=last_row {
            let p = i as f64 * price_step;
            let y = price.y(p).round();
            if y < 0.0 || y >= ph {
                continue;
            }
            scene.dashes(0.0, pw, y, line, dot, dot_gap, theme.grid);
            if y > 10.0 * s && y < ph - 10.0 * s {
                scene.label(
                    LabelKind::PriceAxis,
                    view.width - 8.0 * s,
                    y,
                    format_price(p, self.decimals),
                    theme.ground,
                );
            }
        }

        // Upright grid lines, every round number of bars. They are always
        // the same distance apart. They are counted from one fixed bar (see
        // `grid_anchor_index`), not from the first loaded bar. So loading
        // older bars does not move them.
        self.draw_band(scene, line);
        let mut grid_columns = Vec::new();
        if n > 0 {
            let every = self.grid_every();
            let tick_ms = self.bar_step().saturating_mul(every).max(1);
            let first = view.left().max(0.0).floor() as i64;
            let mut previous: Option<DateTime> = None;
            for i in grid_bars(grid_anchor, every, first, n) {
                let x = view.x_of(i as f64 + 0.5).round();
                if x > pw {
                    break;
                }
                let at = self.written(self.series.time(i));
                scene.dashes_down(x, 0.0, ph, line, dot, dot_gap, theme.grid);
                // The line goes on through the panes under the price pane.
                grid_columns.push(x);
                if x > 30.0 * s && x < pw - 30.0 * s {
                    let new_day = previous.is_some_and(|p| !p.same_day(&at));
                    let text = if tick_ms >= 200 * DAY_MS {
                        at.month_year()
                    } else if tick_ms >= DAY_MS || new_day {
                        at.day_month()
                    } else {
                        at.clock()
                    };
                    scene.label(
                        LabelKind::TimeAxis,
                        x,
                        view.time_axis_mid(),
                        text,
                        theme.ground,
                    );
                }
                previous = Some(at);
            }
        }

        // The indicators that were moved over the price chart, like the
        // volume. They are in the lower part of the price pane, under the candles.
        self.draw_overlays(scene);

        // Bars. Wide bars are drawn as candles with a body and a wick.
        // Thin bars are drawn as one upright line from low to high.
        let wide = bw >= 4.0;
        let body_w = if wide {
            let mut w = (bw * 0.72).floor().max(line);
            // The wick sits in the exact middle only if body and wick are both odd or both even.
            if (w - line) as i64 % 2 != 0 {
                w -= 1.0;
            }
            w.max(line)
        } else {
            bw.floor().max(1.0)
        };
        let left_of = |j: usize| (view.x_of((j * step) as f64) + (bw - body_w) * 0.5).round();

        // No volume bars are drawn on the price chart. Volume will be an
        // indicator of its own. The bars still carry their volume.
        for j in j0..j1 {
            let x = left_of(j);
            if x + body_w < 0.0 || x > pw {
                continue;
            }
            let b = self.series.get(k, j);
            let up = b.close >= b.open;
            let color = if up { theme.up } else { theme.down };
            let y_high = price.y(b.high).round();
            let y_low = price.y(b.low).round();
            if !wide {
                scene.rect(x, y_high, body_w, (y_low - y_high).max(line), color);
                continue;
            }
            scene.rect(
                x + (body_w - line) * 0.5,
                y_high,
                line,
                (y_low - y_high).max(line),
                color,
            );
            let y_top = price.y(b.open.max(b.close)).round();
            let y_bottom = price.y(b.open.min(b.close)).round();
            let body_h = (y_bottom - y_top).max(line);
            scene.rect(x, y_top, body_w, body_h, color);
            if up && theme.hollow_up && body_w >= 3.0 * line && body_h >= 3.0 * line {
                scene.rect(
                    x + line,
                    y_top + line,
                    body_w - 2.0 * line,
                    body_h - 2.0 * line,
                    theme.ground,
                );
            }
        }

        // The indicators that sit over the price bars, like a moving
        // average. They are over the candles and under everything else.
        self.draw_price_indicators(scene);

        // A line at the newest price.
        if let Some(last) = self.series.last() {
            let y = price.y(last.close).round();
            if y >= 0.0 && y < ph {
                let start = if self.partial_price_line {
                    view.x_of(n as f64 - 0.5).clamp(0.0, pw)
                } else {
                    0.0
                };
                if self.partial_price_line {
                    scene.dashes(start, pw, y, line, 4.0 * s, 2.0 * s, theme.last_line);
                } else {
                    scene.rect(start, y, pw - start, line, theme.last_line);
                }
                let color = if last.close >= last.open {
                    theme.up
                } else {
                    theme.down
                };
                scene.label(
                    LabelKind::LastPrice,
                    pw,
                    y,
                    format_price(last.close, self.decimals),
                    color,
                );
            }
        }

        self.draw_user_drawings(scene, line);

        // The crosshair. The upright line snaps to the middle of a bar.
        let mut legend_bar = self.series.last();
        // The bar whose values the names of the indicators show, and the
        // crosshair for the panes under the price pane. The pointer can be
        // in the price pane or in one of those.
        let mut shown_bar = n.checked_sub(1);
        let mut cross = None;
        if let Some((px, py)) = self.pointer {
            if n > 0 && px >= 0.0 && px < pw && py >= 0.0 && py < self.panes_bottom() {
                let index = (view.index_at(px).floor().max(0.0) as usize).min(n - 1);
                let x = view.x_of(index as f64 + 0.5).round();
                scene.dashes_down(x, 0.0, ph, line, dash, dash_gap, theme.crosshair);
                if py < ph {
                    let y = py.round();
                    scene.dashes(0.0, pw, y, line, dash, dash_gap, theme.crosshair);
                    scene.label(
                        LabelKind::CrosshairPrice,
                        pw,
                        y,
                        format_price(price.price_at(py), self.decimals),
                        theme.crosshair,
                    );
                }
                let at = self.written(self.series.time(index));
                scene.label(
                    LabelKind::CrosshairTime,
                    x,
                    view.time_axis_mid(),
                    at.full(),
                    theme.crosshair,
                );
                legend_bar = Some(self.series.bar(index));
                shown_bar = Some(index);
                cross = Some((x, py));
            }
        }
        // The cross of the other chart, when the pointer is there. It is
        // drawn like the own cross, so it reads the same way. See `linked.rs`.
        // A time before the oldest bar of this chart shows nothing.
        let other_cross = self
            .linked
            .pointer
            .and_then(|(time, at_price)| Some((self.series.index_at_time(time)?, at_price)));
        if cross.is_none() && n > 0 {
            if let Some((index, at_price)) = other_cross {
                let x = view.x_of(index as f64 + 0.5).round();
                if x >= 0.0 && x < pw {
                    scene.dashes_down(x, 0.0, ph, line, dash, dash_gap, theme.crosshair);
                    if let Some(p) = at_price {
                        let y = price.y(p).round();
                        if y >= 0.0 && y < ph {
                            scene.dashes(0.0, pw, y, line, dash, dash_gap, theme.crosshair);
                            scene.label(
                                LabelKind::CrosshairPrice,
                                pw,
                                y,
                                format_price(p, self.decimals),
                                theme.crosshair,
                            );
                        }
                    }
                    let at = self.written(self.series.time(index));
                    scene.label(
                        LabelKind::CrosshairTime,
                        x,
                        view.time_axis_mid(),
                        at.full(),
                        theme.crosshair,
                    );
                    legend_bar = Some(self.series.bar(index));
                    shown_bar = Some(index);
                    // Above every pane: the panes show the upright line only.
                    cross = Some((x, -1.0));
                }
            }
        }
        self.show_indicator_values_of(shown_bar);

        // The two axes cover anything that was drawn past the plot edge.
        scene.rect(pw, 0.0, view.width - pw, view.height, theme.ground);
        scene.rect(0.0, ph, view.width, view.height - ph, theme.ground);
        scene.rect(pw, 0.0, line, ph, theme.edge);
        scene.rect(0.0, ph, view.width, line, theme.edge);
        // The panes of the indicators, between the price pane and the time axis.
        self.draw_lower_panes(
            scene,
            line,
            &grid_columns,
            (dot, dot_gap),
            (dash, dash_gap),
            cross,
        );
        // Where the name of an indicator that is dragged would go.
        self.draw_indicator_drop(scene);
        // The markers of chart shift and of auto scroll, on the two edges.
        self.draw_scroll_marks(scene);

        if let Some(b) = legend_bar {
            let d = self.decimals;
            let text = format!(
                "O {}   H {}   L {}   C {}",
                format_price(b.open, d),
                format_price(b.high, d),
                format_price(b.low, d),
                format_price(b.close, d)
            );
            scene.label(
                LabelKind::Legend,
                12.0 * s,
                self.legend_top * s,
                text,
                theme.ground,
            );
        }

        // Hide axis labels that would sit under a boxed label.
        let near_y = (16.0 * s) as f32;
        let near_x = (100.0 * s) as f32;
        let price_boxes: Vec<f32> = scene
            .labels
            .iter()
            .filter(|l| {
                matches!(
                    l.kind,
                    LabelKind::LastPrice | LabelKind::CrosshairPrice | LabelKind::DrawnPrice
                )
            })
            .map(|l| l.y)
            .collect();
        let time_boxes: Vec<f32> = scene
            .labels
            .iter()
            .filter(|l| matches!(l.kind, LabelKind::CrosshairTime | LabelKind::DrawnTime))
            .map(|l| l.x)
            .collect();
        scene.labels.retain(|l| match l.kind {
            LabelKind::PriceAxis => !price_boxes.iter().any(|y| (l.y - y).abs() < near_y),
            LabelKind::TimeAxis => !time_boxes.iter().any(|x| (l.x - x).abs() < near_x),
            _ => true,
        });

        scene.stats = Stats {
            bars_total: n,
            bars_drawn: j1 - j0,
            level: k,
        };
    }
}

/// The bars that get an upright grid line: every `every`-th bar, counted
/// from the bar `anchor`. It starts at the bar `first` or right of it, and
/// ends before `count`.
fn grid_bars(anchor: i64, every: i64, first: i64, count: usize) -> impl Iterator<Item = usize> {
    let every = every.max(1);
    let start = first + (anchor - first).rem_euclid(every);
    (start..count as i64)
        .step_by(every as usize)
        .map(|i| i as usize)
}
