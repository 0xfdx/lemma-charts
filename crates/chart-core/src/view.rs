//! The view: which part of the data is on screen, and how prices and bar
//! numbers turn into pixel positions.
//!
//! All sizes here are in real screen pixels. All math is done with 64-bit
//! numbers. Only the final pixel positions are handed to the graphics card as
//! 32-bit numbers, so big prices and times do not lose detail.

/// Width of the price axis on the right, in layout pixels (before the screen scale).
pub const PRICE_AXIS_W: f64 = 76.0;
/// Height of the time axis at the bottom, in layout pixels.
pub const TIME_AXIS_H: f64 = 28.0;
/// Bar width right after loading data, in layout pixels.
pub const START_BAR_W: f64 = 8.0;
/// The widest one bar may get, in layout pixels.
pub const MAX_BAR_W: f64 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Full width of the chart, in real pixels.
    pub width: f64,
    /// Full height of the chart, in real pixels.
    pub height: f64,
    /// How many real pixels one layout pixel is. 2.0 on most modern laptop screens.
    pub scale: f64,
    /// Width of one raw bar, in real pixels. This is the zoom.
    pub bar_width: f64,
    /// The bar number at the right edge of the plot. It can have a fraction,
    /// and it can be past the last bar, which leaves empty room on the right.
    pub right: f64,
    /// How much of the plot may always stay empty to the right of the newest
    /// bar, as a part of the plot width. 0 means no such room is promised.
    ///
    /// The chart sets this to the room of chart shift (see `scroll.rs`). The
    /// newest bar can then sit under its marker at every zoom, also on a
    /// chart that is zoomed far out.
    pub right_room: f64,
    /// Height of the panes under the price pane, all together, in real
    /// pixels. 0 when there are none. The chart sets this from its
    /// indicators (see `indicators.rs`): volume and RSI each have a pane.
    pub panes_h: f64,
}

impl View {
    pub fn new(width: f64, height: f64, scale: f64) -> Self {
        View {
            width,
            height,
            scale,
            bar_width: START_BAR_W * scale,
            right: 0.0,
            right_room: 0.0,
            panes_h: 0.0,
        }
    }

    /// Width of the area where bars are drawn.
    pub fn plot_w(&self) -> f64 {
        (self.width - PRICE_AXIS_W * self.scale).max(0.0)
    }

    /// Height of the area where bars are drawn. This is the price pane. The
    /// panes of indicators are under it, and the time axis is under those.
    pub fn plot_h(&self) -> f64 {
        (self.axis_top() - self.panes_h).max(0.0)
    }

    /// The row where the time axis starts: under the price pane and under
    /// the panes of indicators.
    pub fn axis_top(&self) -> f64 {
        (self.height - TIME_AXIS_H * self.scale).max(0.0)
    }

    /// The row in the middle of the time axis. Its labels sit there.
    pub fn time_axis_mid(&self) -> f64 {
        self.axis_top() + TIME_AXIS_H * self.scale * 0.5
    }

    /// How many raw bars fit across the plot.
    pub fn bars_across(&self) -> f64 {
        self.plot_w() / self.bar_width
    }

    /// Pixel position of the left edge of bar number `index`.
    pub fn x_of(&self, index: f64) -> f64 {
        self.plot_w() - (self.right - index) * self.bar_width
    }

    /// The bar number at pixel position `x`.
    pub fn index_at(&self, x: f64) -> f64 {
        self.right - (self.plot_w() - x) / self.bar_width
    }

    /// The bar number at the left edge of the plot.
    pub fn left(&self) -> f64 {
        self.index_at(0.0)
    }

    /// Move the view sideways by `dx` pixels. A positive `dx` moves the bars
    /// to the right, which shows older data.
    pub fn pan(&mut self, dx: f64, bar_count: usize) {
        self.pan_with_limit(dx, bar_count, true);
    }

    fn pan_with_limit(&mut self, dx: f64, bar_count: usize, fit_all: bool) {
        self.right -= dx / self.bar_width;
        self.keep_in_range_with_limit(bar_count, fit_all);
    }

    /// Zoom by `factor`, keeping the bar under pixel `anchor_x` in place.
    /// A factor above 1 makes bars wider.
    pub fn zoom(&mut self, factor: f64, anchor_x: f64, bar_count: usize) {
        self.zoom_with_limit(factor, anchor_x, bar_count, true);
    }

    fn zoom_with_limit(&mut self, factor: f64, anchor_x: f64, bar_count: usize, fit_all: bool) {
        if !(factor.is_finite() && factor > 0.0) {
            return;
        }
        let anchor = anchor_x.clamp(0.0, self.plot_w());
        let index = self.index_at(anchor);
        let (min_w, max_w) = self.bar_width_limits(bar_count, fit_all);
        self.bar_width = (self.bar_width * factor).clamp(min_w, max_w);
        self.right = index + (self.plot_w() - anchor) / self.bar_width;
        self.keep_in_range_with_limit(bar_count, fit_all);
    }

    /// Show the newest bars at the starting zoom, with a little empty room on the right.
    pub fn reset(&mut self, bar_count: usize) {
        self.bar_width = START_BAR_W * self.scale;
        self.right = bar_count as f64 + 5.0;
        self.keep_in_range(bar_count);
    }

    /// The thinnest and the widest one bar may be. Thinnest is when all the
    /// data fits in about 80% of the plot. When more room than that is
    /// promised to the right of the newest bar (see `right_room`), all the
    /// data must fit in what is left of the plot.
    fn bar_width_limits(&self, bar_count: usize, fit_all: bool) -> (f64, f64) {
        let max_w = MAX_BAR_W * self.scale;
        let fit_width =
            self.plot_w() * (1.0 - self.right_room).min(0.8) / (bar_count.max(1) as f64);
        let min_w = if fit_all {
            fit_width.min(max_w).max(1e-9)
        } else {
            self.scale.min(max_w).max(1e-9)
        };
        (min_w, max_w)
    }

    /// Stop the view from leaving the data. Some bars must always stay on screen.
    pub fn keep_in_range(&mut self, bar_count: usize) {
        self.keep_in_range_with_limit(bar_count, true);
    }

    fn keep_in_range_with_limit(&mut self, bar_count: usize, fit_all: bool) {
        let (min_w, max_w) = self.bar_width_limits(bar_count, fit_all);
        self.bar_width = self.bar_width.clamp(min_w, max_w);
        let across = self.bars_across();
        let n = bar_count as f64;
        // How much empty room is allowed past each end of the data. It is up to
        // 60% of the plot when there is much more data than fits. It shrinks to
        // nothing as the view zooms out to where all the data fits, so a fully
        // zoomed-out chart always shows all of its bars.
        let room = across * 0.6 * (n / across.max(1e-9) - 1.0).clamp(0.0, 1.0);
        let lowest = n.min(across - room);
        // The room that is promised to the right of the newest bar is always allowed.
        let highest = across.max(n + room).max(n + self.right_room * across);
        self.right = self.right.clamp(lowest, highest);
    }
}

/// Turns prices into pixel rows and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScale {
    /// Price at the top edge of the plot.
    pub top: f64,
    /// Price at the bottom edge of the plot.
    pub bottom: f64,
    /// Height of the plot in real pixels.
    pub height: f64,
}

impl PriceScale {
    /// Make a scale that shows prices from `low` to `high`, with empty room
    /// above and extra room below for the volume bars.
    pub fn fit(low: f64, high: f64, height: f64) -> Self {
        let (low, high) = if low.is_finite() && high.is_finite() && high >= low {
            (low, high)
        } else {
            (0.0, 1.0)
        };
        // A flat line still needs some height to draw.
        let span = (high - low).max(high.abs() * 1e-4).max(1e-9);
        PriceScale {
            top: high + span * 0.10,
            bottom: low - span * 0.24,
            height,
        }
    }

    /// The same scale, stretched around its middle. A factor above 1 makes
    /// price moves look taller. A factor below 1 squeezes them.
    pub fn stretched(self, factor: f64) -> Self {
        if !(factor.is_finite() && factor > 0.0) || factor == 1.0 {
            return self;
        }
        let middle = (self.top + self.bottom) * 0.5;
        let half = (self.top - self.bottom) * 0.5 / factor;
        PriceScale {
            top: middle + half,
            bottom: middle - half,
            height: self.height,
        }
    }

    /// Pixel row of `price`. Row 0 is the top of the plot.
    pub fn y(&self, price: f64) -> f64 {
        (self.top - price) / (self.top - self.bottom) * self.height
    }

    /// Price at pixel row `y`.
    pub fn price_at(&self, y: f64) -> f64 {
        self.top - y / self.height * (self.top - self.bottom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> View {
        let mut v = View::new(1076.0, 628.0, 1.0);
        v.reset(10_000);
        v
    }

    #[test]
    fn the_plot_leaves_room_for_both_axes() {
        let v = View::new(1076.0, 628.0, 1.0);
        assert_eq!(v.plot_w(), 1000.0);
        assert_eq!(v.plot_h(), 600.0);
        let v2 = View::new(2152.0, 1256.0, 2.0);
        assert_eq!(v2.plot_w(), 2000.0);
        assert_eq!(v2.plot_h(), 1200.0);
    }

    #[test]
    fn panes_under_the_price_pane_take_their_room_from_it() {
        let mut v = View::new(1076.0, 628.0, 1.0);
        v.panes_h = 200.0;
        assert_eq!(v.plot_h(), 400.0);
        // The time axis stays at the bottom, and the plot is as wide as before.
        assert_eq!(v.axis_top(), 600.0);
        assert_eq!(v.time_axis_mid(), 614.0);
        assert_eq!(v.plot_w(), 1000.0);
        // Panes that are taller than the chart leave no price pane, and no number below zero.
        v.panes_h = 5000.0;
        assert_eq!(v.plot_h(), 0.0);
    }

    #[test]
    fn bar_numbers_and_pixels_turn_into_each_other() {
        let v = view();
        for x in [0.0, 1.0, 333.3, 999.0] {
            assert!((v.x_of(v.index_at(x)) - x).abs() < 1e-9);
        }
        assert!((v.x_of(v.right) - v.plot_w()).abs() < 1e-9);
    }

    #[test]
    fn zoom_keeps_the_bar_under_the_pointer_in_place() {
        let mut v = view();
        v.pan(3000.0, 10_000);
        for (factor, anchor) in [(1.3, 250.0), (0.6, 700.0), (2.0, 10.0)] {
            let before = v.index_at(anchor);
            v.zoom(factor, anchor, 10_000);
            assert!(
                (v.index_at(anchor) - before).abs() < 1e-6,
                "factor {factor}"
            );
        }
    }

    #[test]
    fn pan_moves_by_the_same_pixels_as_the_pointer() {
        let mut v = view();
        let index = v.index_at(400.0);
        v.pan(150.0, 10_000);
        assert!((v.x_of(index) - 550.0).abs() < 1e-9);
    }

    #[test]
    fn the_view_cannot_leave_the_data() {
        let mut v = view();
        v.pan(1e12, 10_000);
        assert!(v.right > 0.0, "some bars stay on screen at the old end");
        assert!(v.x_of(0.0) < v.plot_w());
        v.pan(-1e12, 10_000);
        assert!(
            v.x_of(10_000.0) > 0.0,
            "some bars stay on screen at the new end"
        );
    }

    #[test]
    fn zoom_out_stops_when_all_the_data_fits() {
        let mut v = view();
        for _ in 0..200 {
            v.zoom(0.5, 500.0, 10_000);
        }
        let all = 10_000.0 * v.bar_width;
        assert!(all <= v.plot_w() + 1e-6 && all >= v.plot_w() * 0.79);
        // Fully zoomed out, every bar is on screen, wherever the pointer was.
        assert!(
            v.left() <= 0.0 && v.right >= 10_000.0,
            "left {} right {}",
            v.left(),
            v.right
        );
        v.pan(1e9, 10_000);
        assert!(v.left() <= 1e-9 && v.right >= 10_000.0 - 1e-9);
        v.pan(-1e9, 10_000);
        assert!(v.left() <= 1e-9 && v.right >= 10_000.0 - 1e-9);
        for _ in 0..200 {
            v.zoom(2.0, 500.0, 10_000);
        }
        assert_eq!(v.bar_width, MAX_BAR_W);
    }

    #[test]
    fn promised_room_right_of_the_newest_bar_is_allowed_at_every_zoom() {
        // A fifth of the plot is promised. Without it, a view that shows
        // nearly all of its 1000 bars has no room on the right.
        let mut v = View::new(1076.0, 628.0, 1.0);
        v.bar_width = 1.0;
        v.right = 1200.0;
        v.keep_in_range(1000);
        assert_eq!(v.right, 1000.0, "no room is promised");
        v.right_room = 0.2;
        v.right = 1200.0;
        v.keep_in_range(1000);
        assert_eq!(v.right, 1200.0, "200 of the 1000 bars across stay empty");
        v.right = 1300.0;
        v.keep_in_range(1000);
        assert_eq!(v.right, 1200.0, "but not more than was promised");

        // Half of the plot is promised. The bars can get thin enough for all
        // of them to fit in the other half.
        v.right_room = 0.5;
        for _ in 0..200 {
            v.zoom(0.5, 500.0, 1000);
        }
        assert!((v.bar_width - 0.5).abs() < 1e-9);
        v.right = 2000.0;
        v.keep_in_range(1000);
        assert!(
            (v.right - 2000.0).abs() < 1e-9 && v.left().abs() < 1e-9,
            "all bars are in the left half"
        );
    }

    #[test]
    fn prices_and_rows_turn_into_each_other() {
        let s = PriceScale::fit(1.05, 1.10, 600.0);
        assert!(s.y(1.10) > 0.0 && s.y(1.05) < 600.0);
        for p in [1.05, 1.0777, 1.10] {
            assert!((s.price_at(s.y(p)) - p).abs() < 1e-12);
        }
        // A flat price range still gives a usable scale.
        let flat = PriceScale::fit(2.0, 2.0, 600.0);
        assert!(flat.top > flat.bottom);
    }

    #[test]
    fn stretching_keeps_the_middle_price_in_place() {
        let s = PriceScale::fit(1.05, 1.10, 600.0);
        let middle = s.price_at(300.0);
        let tall = s.stretched(2.0);
        assert!((tall.price_at(300.0) - middle).abs() < 1e-12);
        assert!(((tall.top - tall.bottom) * 2.0 - (s.top - s.bottom)).abs() < 1e-12);
        let flat = s.stretched(0.5);
        assert!(flat.top > s.top && flat.bottom < s.bottom);
        // A factor that makes no sense changes nothing.
        assert_eq!(s.stretched(0.0), s);
        assert_eq!(s.stretched(f64::NAN), s);
    }
}
