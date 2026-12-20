//! Price data, stored as one array per column.
//!
//! The series also keeps smaller, ready-made copies of itself, called levels.
//! Level 0 holds the raw bars. Each bar in level 1 is two bars of level 0
//! joined into one. Each bar in level 2 is two bars of level 1, and so on.
//!
//! When the chart is zoomed far out, it draws from a higher level. This way
//! the work for one frame depends on the width of the screen, not on how many
//! bars are loaded.
//!
//! Level 0 is kept as 64-bit numbers, so the raw bars are exact. The higher
//! levels are kept as 32-bit numbers, which take half the room. A 32-bit
//! number keeps about 7 digits. The higher levels are only drawn when one raw
//! bar is thinner than a pixel, so the rounding cannot be seen. A high is
//! always rounded up and a low is always rounded down, so a joined bar never
//! hides a price that was reached.

/// One bar of price data. `time` is in milliseconds since 1 January 1970 (UTC).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

impl Bar {
    /// A bar as a price source sends it, checked. Returns `None` if a price
    /// or the time is not a real number. A high or a low that does not hold
    /// the open and the close is widened so it does. A broken volume becomes 0.
    pub fn checked(
        time: f64,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
        volume: f64,
    ) -> Option<Bar> {
        if ![time, open, high, low, close].iter().all(|v| v.is_finite()) {
            return None;
        }
        Some(Bar {
            time: time.round() as i64,
            open,
            high: high.max(open).max(close),
            low: low.min(open).min(close),
            close,
            volume: if volume.is_finite() && volume > 0.0 {
                volume
            } else {
                0.0
            },
        })
    }
}

/// Make bars from one array per column, as a price source sends them.
///
/// Returns `None` if the arrays do not all have the same length. A bar with
/// a broken number is left out. A bar that is not later than the bar before
/// it is left out too, so the result is always in time order.
pub fn bars_from_columns(
    time: &[f64],
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
) -> Option<Vec<Bar>> {
    let n = time.len();
    if [open.len(), high.len(), low.len(), close.len(), volume.len()]
        .iter()
        .any(|len| *len != n)
    {
        return None;
    }
    let mut bars: Vec<Bar> = Vec::with_capacity(n);
    for i in 0..n {
        let Some(bar) = Bar::checked(time[i], open[i], high[i], low[i], close[i], volume[i]) else {
            continue;
        };
        if bars.last().is_none_or(|last| bar.time > last.time) {
            bars.push(bar);
        }
    }
    Some(bars)
}

/// Make bars from columns when a source is allowed to send the rows in
/// either order. Broken rows are left out, then the bars are sorted and a
/// repeated time is kept once.
///
/// This is deliberately separate from [`bars_from_columns`]: live and
/// incremental chart data must stay in the order in which it arrived, while
/// a paged history response can legitimately be newest first.
pub fn bars_from_columns_unordered(
    time: &[f64],
    open: &[f64],
    high: &[f64],
    low: &[f64],
    close: &[f64],
    volume: &[f64],
) -> Option<Vec<Bar>> {
    let n = time.len();
    if [open.len(), high.len(), low.len(), close.len(), volume.len()]
        .iter()
        .any(|len| *len != n)
    {
        return None;
    }
    let mut bars: Vec<Bar> = (0..n)
        .filter_map(|i| Bar::checked(time[i], open[i], high[i], low[i], close[i], volume[i]))
        .collect();
    bars.sort_by_key(|bar| bar.time);
    bars.dedup_by_key(|bar| bar.time);
    Some(bars)
}

/// The price and volume values of one bar, without the time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ohlcv {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

impl From<Bar> for Ohlcv {
    fn from(b: Bar) -> Self {
        Ohlcv {
            open: b.open,
            high: b.high,
            low: b.low,
            close: b.close,
            volume: b.volume,
        }
    }
}

/// A number as it is kept in a column: 64-bit for the raw bars, 32-bit for
/// the higher levels.
trait Cell: Copy {
    fn read(self) -> f64;
    /// The nearest number of this kind.
    fn near(value: f64) -> Self;
    /// The nearest number of this kind that is not below `value`.
    fn not_below(value: f64) -> Self;
    /// The nearest number of this kind that is not above `value`.
    fn not_above(value: f64) -> Self;
}

impl Cell for f64 {
    fn read(self) -> f64 {
        self
    }
    fn near(value: f64) -> f64 {
        value
    }
    fn not_below(value: f64) -> f64 {
        value
    }
    fn not_above(value: f64) -> f64 {
        value
    }
}

impl Cell for f32 {
    fn read(self) -> f64 {
        self as f64
    }
    fn near(value: f64) -> f32 {
        value as f32
    }
    fn not_below(value: f64) -> f32 {
        let near = value as f32;
        if (near as f64) < value {
            near.next_up()
        } else {
            near
        }
    }
    fn not_above(value: f64) -> f32 {
        let near = value as f32;
        if (near as f64) > value {
            near.next_down()
        } else {
            near
        }
    }
}

/// Make room for `extra` more values. A `Vec` on its own doubles its room
/// when it is full, so almost half of it can sit empty. This adds one eighth.
fn make_room<T>(column: &mut Vec<T>, extra: usize) {
    if column.capacity() - column.len() < extra {
        column.reserve_exact(extra.max(column.len() / 8).max(16));
    }
}

/// Give room back when a column holds much more of it than it needs.
fn give_back_room<T>(column: &mut Vec<T>) {
    let n = column.len();
    if column.capacity() > n + n / 2 + 64 {
        column.shrink_to(n + n / 8);
    }
}

/// Empty a column and leave it with room for `count` values.
fn start_again<T>(column: &mut Vec<T>, count: usize) {
    column.clear();
    let room = column.capacity();
    if room < count || room > count + count / 2 + 64 {
        // The old room is given back first, so the old and the new room are
        // never both held.
        *column = Vec::new();
        *column = Vec::with_capacity(if room < count {
            count.max(room + room / 8)
        } else {
            count + count / 8
        });
    }
}

/// Put values in front of a column.
fn insert_front<T>(column: &mut Vec<T>, values: impl ExactSizeIterator<Item = T>) {
    make_room(column, values.len());
    column.splice(0..0, values);
}

/// One level of the series: one array per column.
#[derive(Clone)]
struct Columns<T> {
    open: Vec<T>,
    high: Vec<T>,
    low: Vec<T>,
    close: Vec<T>,
    volume: Vec<T>,
}

impl<T: Cell> Columns<T> {
    fn new() -> Self {
        Columns {
            open: Vec::new(),
            high: Vec::new(),
            low: Vec::new(),
            close: Vec::new(),
            volume: Vec::new(),
        }
    }

    fn all(&mut self) -> [&mut Vec<T>; 5] {
        [
            &mut self.open,
            &mut self.high,
            &mut self.low,
            &mut self.close,
            &mut self.volume,
        ]
    }

    fn len(&self) -> usize {
        self.open.len()
    }

    /// The bytes this level holds, with the room that is not filled yet.
    fn bytes(&self) -> usize {
        let room = self.open.capacity()
            + self.high.capacity()
            + self.low.capacity()
            + self.close.capacity()
            + self.volume.capacity();
        room * core::mem::size_of::<T>()
    }

    fn get(&self, j: usize) -> Ohlcv {
        Ohlcv {
            open: self.open[j].read(),
            high: self.high[j].read(),
            low: self.low[j].read(),
            close: self.close[j].read(),
            volume: self.volume[j].read(),
        }
    }

    fn push(&mut self, v: Ohlcv) {
        for column in self.all() {
            make_room(column, 1);
        }
        self.open.push(T::near(v.open));
        self.high.push(T::not_below(v.high));
        self.low.push(T::not_above(v.low));
        self.close.push(T::near(v.close));
        self.volume.push(T::near(v.volume));
    }

    /// Write bar `j`. If `j` is one past the end, the bar is added.
    fn set(&mut self, j: usize, v: Ohlcv) {
        if j == self.len() {
            self.push(v);
        } else {
            self.open[j] = T::near(v.open);
            self.high[j] = T::not_below(v.high);
            self.low[j] = T::not_above(v.low);
            self.close[j] = T::near(v.close);
            self.volume[j] = T::near(v.volume);
        }
    }

    /// Join bars `2j` and `2j + 1` of this level into one bar.
    /// If bar `2j + 1` does not exist yet, the result is just bar `2j`.
    fn joined(&self, j: usize) -> Ohlcv {
        let a = self.get(2 * j);
        if 2 * j + 1 >= self.len() {
            return a;
        }
        let b = self.get(2 * j + 1);
        Ohlcv {
            open: a.open,
            high: a.high.max(b.high),
            low: a.low.min(b.low),
            close: b.close,
            volume: a.volume + b.volume,
        }
    }

    /// Empty this level and leave it with room for `count` bars.
    fn start_again(&mut self, count: usize) {
        for column in self.all() {
            start_again(column, count);
        }
    }

    fn insert_front(&mut self, bars: &[Bar]) {
        insert_front(&mut self.open, bars.iter().map(|b| T::near(b.open)));
        insert_front(&mut self.high, bars.iter().map(|b| T::not_below(b.high)));
        insert_front(&mut self.low, bars.iter().map(|b| T::not_above(b.low)));
        insert_front(&mut self.close, bars.iter().map(|b| T::near(b.close)));
        insert_front(&mut self.volume, bars.iter().map(|b| T::near(b.volume)));
    }

    /// Keep only the first `count` bars, and add `bars` after them.
    fn replace_from(&mut self, count: usize, bars: &[Bar]) {
        for column in self.all() {
            column.truncate(count);
            make_room(column, bars.len());
        }
        self.open.extend(bars.iter().map(|b| T::near(b.open)));
        self.high.extend(bars.iter().map(|b| T::not_below(b.high)));
        self.low.extend(bars.iter().map(|b| T::not_above(b.low)));
        self.close.extend(bars.iter().map(|b| T::near(b.close)));
        self.volume.extend(bars.iter().map(|b| T::near(b.volume)));
        for column in self.all() {
            give_back_room(column);
        }
    }

    fn drop_front(&mut self, count: usize) {
        for column in self.all() {
            column.drain(..count);
            give_back_room(column);
        }
    }
}

/// All bars of one symbol and timeframe.
pub struct Series {
    time: Vec<i64>,
    /// Level 0: the raw bars, exact.
    raw: Columns<f64>,
    /// Level 1 and up. The first one here is level 1.
    small: Vec<Columns<f32>>,
}

impl Default for Series {
    fn default() -> Self {
        Self::new()
    }
}

impl Series {
    pub fn new() -> Self {
        Series {
            time: Vec::new(),
            raw: Columns::new(),
            small: Vec::new(),
        }
    }

    /// Build a series from a list of bars. The bars must be in time order.
    pub fn from_bars(bars: &[Bar]) -> Self {
        let mut series = Series::new();
        series.extend(bars);
        series
    }

    /// Make every level again from level 0. The arrays that are already
    /// there are used again, so this needs no second copy of the data.
    fn rebuild_levels(&mut self) {
        let mut count = self.raw.len();
        let mut k = 0;
        while count >= 2 {
            count = count.div_ceil(2);
            if k == self.small.len() {
                self.small.push(Columns::new());
            }
            let (below, rest) = self.small.split_at_mut(k);
            let level = &mut rest[0];
            level.start_again(count);
            match below.last() {
                Some(below) => (0..count).for_each(|j| level.push(below.joined(j))),
                None => (0..count).for_each(|j| level.push(self.raw.joined(j))),
            }
            k += 1;
        }
        self.small.truncate(k);
    }

    /// Number of raw bars.
    pub fn len(&self) -> usize {
        self.time.len()
    }

    /// Rough number of bytes the price data holds, counting every level and
    /// the room that is not filled yet.
    pub fn memory_bytes(&self) -> usize {
        let levels: usize = self.small.iter().map(|level| level.bytes()).sum();
        self.time.capacity() * core::mem::size_of::<i64>() + self.raw.bytes() + levels
    }

    pub fn is_empty(&self) -> bool {
        self.time.is_empty()
    }

    /// Number of levels. Level 0 is the raw data.
    pub fn level_count(&self) -> usize {
        1 + self.small.len()
    }

    /// Number of bars in level `k`.
    pub fn level_len(&self, k: usize) -> usize {
        if k == 0 {
            self.raw.len()
        } else {
            self.small[k - 1].len()
        }
    }

    /// Bar `j` of level `k`. One bar of level `k` covers `2^k` raw bars.
    /// Above level 0 the prices are rounded to about 7 digits.
    pub fn get(&self, k: usize, j: usize) -> Ohlcv {
        if k == 0 {
            self.raw.get(j)
        } else {
            self.small[k - 1].get(j)
        }
    }

    /// Raw bar `i`.
    pub fn bar(&self, i: usize) -> Bar {
        let v = self.raw.get(i);
        Bar {
            time: self.time[i],
            open: v.open,
            high: v.high,
            low: v.low,
            close: v.close,
            volume: v.volume,
        }
    }

    /// The newest raw bar, if there is one.
    pub fn last(&self) -> Option<Bar> {
        if self.is_empty() {
            None
        } else {
            Some(self.bar(self.len() - 1))
        }
    }

    /// Start time of raw bar `i`.
    pub fn time(&self, i: usize) -> i64 {
        self.time[i]
    }

    /// The number of the raw bar that holds `time`: the newest bar that
    /// started at or before it. `None` if `time` is before the oldest bar.
    pub fn index_at_time(&self, time: i64) -> Option<usize> {
        self.time
            .partition_point(|start| *start <= time)
            .checked_sub(1)
    }

    /// Add a new bar at the end.
    pub fn push(&mut self, bar: Bar) {
        make_room(&mut self.time, 1);
        self.time.push(bar.time);
        self.raw.push(bar.into());
        self.refresh_from(self.len() - 1);
    }

    /// Replace the newest bar. This is what a live price update does.
    /// If the series is empty, the bar is added.
    pub fn update_last(&mut self, bar: Bar) {
        if self.is_empty() {
            self.push(bar);
            return;
        }
        let i = self.len() - 1;
        self.time[i] = bar.time;
        self.raw.set(i, bar.into());
        self.refresh_from(i);
    }

    /// Add bars at the end. They must be in time order, and later than the
    /// newest bar here.
    pub fn extend(&mut self, bars: &[Bar]) {
        self.replace_from(self.len(), bars);
    }

    /// Keep only the `count` oldest bars.
    pub fn truncate(&mut self, count: usize) {
        self.replace_from(count, &[]);
    }

    /// Keep only the `count` oldest bars, and add `bars` after them. `bars`
    /// must be in time order, and later than the bars that are kept.
    pub fn replace_from(&mut self, count: usize, bars: &[Bar]) {
        let count = count.min(self.len());
        if count == self.len() && bars.is_empty() {
            return;
        }
        self.time.truncate(count);
        make_room(&mut self.time, bars.len());
        self.time.extend(bars.iter().map(|b| b.time));
        give_back_room(&mut self.time);
        self.raw.replace_from(count, bars);
        self.rebuild_levels();
    }

    /// Put older bars in front. They must be in time order, and older than
    /// the oldest bar here.
    pub fn prepend(&mut self, bars: &[Bar]) {
        if bars.is_empty() {
            return;
        }
        insert_front(&mut self.time, bars.iter().map(|b| b.time));
        self.raw.insert_front(bars);
        self.rebuild_levels();
    }

    /// Drop the `count` oldest bars.
    pub fn drop_oldest(&mut self, count: usize) {
        let count = count.min(self.len());
        if count == 0 {
            return;
        }
        self.time.drain(..count);
        give_back_room(&mut self.time);
        self.raw.drop_front(count);
        self.rebuild_levels();
    }

    /// After raw bar `i` changed, fix the one bar in each higher level that covers it.
    fn refresh_from(&mut self, i: usize) {
        let mut below_len = self.raw.len();
        let mut k = 0;
        while below_len >= 2 {
            if k == self.small.len() {
                self.small.push(Columns::new());
            }
            let j = i >> (k + 1);
            let joined = if k == 0 {
                self.raw.joined(j)
            } else {
                self.small[k - 1].joined(j)
            };
            self.small[k].set(j, joined);
            below_len = self.small[k].len();
            k += 1;
        }
    }

    /// Pick the level to draw from.
    ///
    /// `bar_width` is the width of one raw bar on screen, in pixels. The result
    /// is the lowest level whose bars are at least `min_px` pixels wide.
    pub fn level_for(&self, bar_width: f64, min_px: f64) -> usize {
        let mut k = 0;
        let mut width = bar_width;
        while width < min_px && k + 1 < self.level_count() {
            width *= 2.0;
            k += 1;
        }
        k
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bars_from_a_price_source_are_checked() {
        use super::{Bar, bars_from_columns};
        let nan = f64::NAN;
        // The fourth bar has a broken price. The fifth is older than the one before it.
        let time = [1000.0, 2000.0, 3000.0, 4000.0, 2500.0, 5000.0];
        let open = [1.0, 2.0, 3.0, nan, 5.0, 6.0];
        let high = [1.5, 1.0, 3.5, 4.5, 5.5, 6.5];
        let low = [0.5, 1.5, 2.5, 3.5, 4.5, 5.5];
        let close = [1.2, 2.2, 3.2, 4.2, 5.2, 6.2];
        let volume = [10.0, nan, -3.0, 1.0, 1.0, 7.0];
        let bars = bars_from_columns(&time, &open, &high, &low, &close, &volume).unwrap();
        let times: Vec<i64> = bars.iter().map(|b| b.time).collect();
        assert_eq!(times, [1000, 2000, 3000, 5000]);
        // The second bar had its high below its low. Both now hold the open and the close.
        assert_eq!((bars[1].high, bars[1].low), (2.2, 1.5));
        assert_eq!(
            (bars[1].volume, bars[2].volume, bars[3].volume),
            (0.0, 0.0, 7.0)
        );

        assert!(bars_from_columns(&time, &open[..3], &high, &low, &close, &volume).is_none());
        assert_eq!(
            bars_from_columns(&[], &[], &[], &[], &[], &[])
                .unwrap()
                .len(),
            0
        );
        assert!(Bar::checked(f64::INFINITY, 1.0, 1.0, 1.0, 1.0, 1.0).is_none());
    }

    use super::*;
    use crate::sample::sample_bars;

    #[test]
    fn unordered_columns_are_sorted_checked_and_deduplicated() {
        let time = [180_000.0, 60_000.0, 120_000.0, 120_000.0, f64::NAN];
        let open = [3.0, 1.0, 2.0, 9.0, 5.0];
        let high = [3.2, 1.2, 2.2, 9.2, 5.2];
        let low = [2.8, 0.8, 1.8, 8.8, 4.8];
        let close = [3.1, 1.1, 2.1, 9.1, 5.1];
        let volume = [3.0, 1.0, 2.0, 9.0, 5.0];
        let bars = bars_from_columns_unordered(&time, &open, &high, &low, &close, &volume).unwrap();
        assert_eq!(
            bars.iter().map(|bar| bar.time).collect::<Vec<_>>(),
            [60_000, 120_000, 180_000]
        );
        assert_eq!(bars[1].open, 2.0, "the first copy of a repeated time stays");
        assert!(
            bars_from_columns_unordered(&time, &open[..4], &high, &low, &close, &volume).is_none()
        );
    }

    /// Sample bars with every price made `factor` times bigger, to try
    /// prices of other sizes: a coin at 60,000 or a token at 0.00000002.
    fn scaled_bars(count: usize, seed: u64, factor: f64) -> Vec<Bar> {
        let mut bars = sample_bars(count, seed);
        for b in &mut bars {
            b.open *= factor;
            b.high *= factor;
            b.low *= factor;
            b.close *= factor;
        }
        bars
    }

    /// Join raw bars `from..to` the slow, simple way.
    fn join_slow(s: &Series, from: usize, to: usize) -> Ohlcv {
        let first = s.bar(from);
        let mut out: Ohlcv = first.into();
        for i in from + 1..to {
            let b = s.bar(i);
            out.high = out.high.max(b.high);
            out.low = out.low.min(b.low);
            out.close = b.close;
            out.volume += b.volume;
        }
        out
    }

    fn check_all_levels(s: &Series) {
        // A 32-bit number is off by less than this part of its size.
        let near = |got: f64, want: f64| (got - want).abs() <= want.abs() * 2e-7;
        for k in 0..s.level_count() {
            let step = 1usize << k;
            assert_eq!(
                s.level_len(k),
                s.len().div_ceil(step),
                "length of level {k}"
            );
            for j in 0..s.level_len(k) {
                let want = join_slow(s, j * step, ((j + 1) * step).min(s.len()));
                let got = s.get(k, j);
                if k == 0 {
                    assert_eq!(got, want, "the raw bars are exact");
                    continue;
                }
                assert!(
                    near(got.open, want.open),
                    "open {} for {}",
                    got.open,
                    want.open
                );
                assert!(
                    near(got.close, want.close),
                    "close {} for {}",
                    got.close,
                    want.close
                );
                // A joined bar never hides a price that was reached.
                assert!(
                    got.high >= want.high && near(got.high, want.high),
                    "high {} for {}",
                    got.high,
                    want.high
                );
                assert!(
                    got.low <= want.low && near(got.low, want.low),
                    "low {} for {}",
                    got.low,
                    want.low
                );
                assert!((got.volume - want.volume).abs() <= want.volume * 1e-5);
            }
        }
    }

    /// Two series hold the same bars, and the same numbers in every level.
    fn assert_same(a: &Series, b: &Series) {
        assert_eq!(a.len(), b.len());
        assert_eq!(a.level_count(), b.level_count());
        for i in 0..a.len() {
            assert_eq!(a.bar(i), b.bar(i));
        }
        for k in 0..a.level_count() {
            assert_eq!(a.level_len(k), b.level_len(k));
            for j in 0..a.level_len(k) {
                assert_eq!(a.get(k, j), b.get(k, j), "level {k}, bar {j}");
            }
        }
    }

    #[test]
    fn levels_match_a_slow_join() {
        for n in [0usize, 1, 2, 3, 7, 8, 9, 100, 1000, 1023, 1025] {
            let s = Series::from_bars(&sample_bars(n, 7));
            assert_eq!(s.len(), n);
            check_all_levels(&s);
        }
    }

    #[test]
    fn levels_hold_for_very_big_and_very_small_prices() {
        // A price like 60,123.45 has more digits than a 32-bit number keeps.
        for factor in [55_000.0, 1e9, 2.3e-8, 1.0 / 3.0] {
            let s = Series::from_bars(&scaled_bars(3000, 5, factor));
            check_all_levels(&s);
        }
    }

    #[test]
    fn pushing_one_by_one_gives_the_same_levels() {
        let bars = scaled_bars(777, 3, 55_000.0);
        let mut s = Series::new();
        for b in &bars {
            s.push(*b);
        }
        check_all_levels(&s);
        assert_same(&s, &Series::from_bars(&bars));
    }

    #[test]
    fn updating_the_last_bar_fixes_every_level() {
        let mut s = Series::from_bars(&sample_bars(500, 11));
        let mut last = s.last().unwrap();
        last.high += 5.0;
        last.close += 4.0;
        last.volume += 10.0;
        s.update_last(last);
        check_all_levels(&s);
        // The very top level is one bar that covers everything, so it must see the new high.
        let top = s.get(s.level_count() - 1, 0);
        assert!((top.close - last.close).abs() < 1e-6);
        assert!(top.high >= last.high);
    }

    #[test]
    fn changing_either_end_gives_the_same_as_building_again() {
        let bars = scaled_bars(5000, 9, 55_000.0);
        for (from, to) in [
            (0usize, 5000usize),
            (1, 4999),
            (1000, 3001),
            (2499, 2500),
            (2500, 2500),
        ] {
            // Older bars in front.
            let mut s = Series::from_bars(&bars[from..to]);
            s.prepend(&bars[..from]);
            assert_same(&s, &Series::from_bars(&bars[..to]));
            check_all_levels(&s);

            // The oldest bars dropped.
            let mut s = Series::from_bars(&bars);
            s.drop_oldest(from);
            assert_same(&s, &Series::from_bars(&bars[from..]));

            // Only the oldest bars kept, and then the rest added again.
            let mut s = Series::from_bars(&bars);
            s.truncate(to);
            assert_same(&s, &Series::from_bars(&bars[..to]));
            s.extend(&bars[to..]);
            assert_same(&s, &Series::from_bars(&bars));

            // Both in one go, as the end of a replay does.
            let mut s = Series::from_bars(&bars[..to]);
            s.replace_from(from, &bars[from..]);
            assert_same(&s, &Series::from_bars(&bars));
        }

        // Dropping more bars than there are leaves an empty series that still works.
        let mut s = Series::from_bars(&bars[..10]);
        s.drop_oldest(99);
        assert!(s.is_empty());
        assert_eq!(s.level_count(), 1);
        s.push(bars[0]);
        s.push(bars[1]);
        assert_same(&s, &Series::from_bars(&bars[..2]));
    }

    #[test]
    fn the_levels_take_less_than_half_the_room_of_the_raw_data() {
        // Raw data is 48 bytes a bar (one 64-bit time plus five 64-bit
        // values). All the levels together add about 20 bytes a bar, so the
        // whole thing is about 68 bytes a bar. If this grows a lot, something is wrong.
        for n in [10_000usize, 100_000, 1_000_000] {
            let bytes = Series::from_bars(&sample_bars(n, 1)).memory_bytes();
            let per_bar = bytes as f64 / n as f64;
            assert!(
                (66.0..70.0).contains(&per_bar),
                "{n} bars used {per_bar:.1} bytes a bar"
            );
        }
        assert_eq!(Series::new().memory_bytes(), 0);
    }

    #[test]
    fn little_room_sits_empty_however_the_bars_came() {
        let bars = sample_bars(100_000, 1);
        let most = 68.0 * 1.2;

        // One by one, as live bars come.
        let mut live = Series::new();
        for (i, b) in bars.iter().enumerate() {
            live.push(*b);
            if i > 1000 && i % 997 == 0 {
                let per_bar = live.memory_bytes() as f64 / live.len() as f64;
                assert!(
                    per_bar < most,
                    "{} live bars used {per_bar:.1} bytes a bar",
                    live.len()
                );
            }
        }

        // In pieces at the old end, as a user who scrolls back loads them.
        let mut back = Series::from_bars(&bars[99_000..]);
        for piece in (0..99).rev() {
            back.prepend(&bars[piece * 1000..(piece + 1) * 1000]);
            let per_bar = back.memory_bytes() as f64 / back.len() as f64;
            assert!(
                per_bar < most,
                "{} bars used {per_bar:.1} bytes a bar",
                back.len()
            );
        }
        assert_same(&back, &live);

        // After most bars are dropped, the room they used is given back.
        back.drop_oldest(90_000);
        let per_bar = back.memory_bytes() as f64 / back.len() as f64;
        assert!(
            per_bar < most,
            "{} bars left used {per_bar:.1} bytes a bar",
            back.len()
        );
        live.truncate(10_000);
        let per_bar = live.memory_bytes() as f64 / live.len() as f64;
        assert!(
            per_bar < most,
            "{} bars left used {per_bar:.1} bytes a bar",
            live.len()
        );
    }

    #[test]
    fn the_level_gets_higher_as_bars_get_thinner() {
        let s = Series::from_bars(&sample_bars(100_000, 1));
        assert_eq!(s.level_for(8.0, 1.0), 0);
        assert_eq!(s.level_for(1.0, 1.0), 0);
        assert_eq!(s.level_for(0.5, 1.0), 1);
        assert_eq!(s.level_for(0.26, 1.0), 2);
        // It never goes past the top level.
        assert_eq!(s.level_for(1e-12, 1.0), s.level_count() - 1);
    }
}
