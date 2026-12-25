//! Aggregate fixed durations on UTC boundaries. Retain the underlying
//! candles only while a coarser display interval is active.
use crate::{Bar, Chart};

const DAY: i64 = 86_400_000;

pub struct Timeframes {
    base: i64,
    raw: Option<Vec<Bar>>,
}

/// The start of the candle that `time` belongs to. A candle shorter than
/// a day starts again at each UTC midnight, so 7-minute candles start at
/// 00:00, 00:07 and so on every day. A length that fits evenly into a day
/// gets the same starts as before. A day or longer counts from 1970.
fn bucket(time: i64, ms: i64) -> i64 {
    if ms < DAY && DAY % ms != 0 {
        let day = time.div_euclid(DAY) * DAY;
        day + (time - day).div_euclid(ms) * ms
    } else {
        time.div_euclid(ms) * ms
    }
}
fn merge(a: &mut Bar, b: Bar) {
    a.high = a.high.max(b.high);
    a.low = a.low.min(b.low);
    a.close = b.close;
    a.volume += b.volume;
}
fn aggregate(rows: &[Bar], ms: i64) -> Vec<Bar> {
    let mut out = Vec::<Bar>::new();
    for &bar in rows {
        let time = bucket(bar.time, ms);
        match out.last_mut() {
            Some(last) if last.time == time => merge(last, bar),
            _ => out.push(Bar { time, ..bar }),
        }
    }
    out
}
impl Timeframes {
    pub fn new(base: i64) -> Self {
        assert!(base > 0);
        Self { base, raw: None }
    }
    pub fn select(&mut self, c: &mut Chart, ms: i64) -> bool {
        if ms < self.base || ms % self.base != 0 {
            return false;
        }
        if ms == c.bar_length() {
            return true;
        }
        let rows = self
            .raw
            .take()
            .unwrap_or_else(|| (0..c.series().len()).map(|i| c.series().bar(i)).collect());
        c.set_bar_length(ms);
        if ms == self.base {
            c.set_bars_new_length(&rows)
        } else {
            c.set_bars_new_length(&aggregate(&rows, ms));
            self.raw = Some(rows);
        }
        true
    }
    pub fn set(&mut self, c: &mut Chart, rows: Vec<Bar>) {
        if self.raw.is_some() {
            c.set_bars(&aggregate(&rows, c.bar_length()));
            self.raw = Some(rows);
        } else {
            c.set_bars(&rows)
        }
    }
    pub fn prepend(&mut self, c: &mut Chart, mut rows: Vec<Bar>) -> usize {
        let Some(raw) = self.raw.as_mut() else {
            return c.prepend_bars(&rows);
        };
        if let Some(oldest) = raw.first() {
            rows.truncate(rows.partition_point(|b| b.time < oldest.time))
        }
        let n = rows.len();
        if n > 0 {
            rows.append(raw);
            *raw = rows;
            c.replace_bars(&aggregate(raw, c.bar_length()));
        }
        n
    }
    pub fn update(&mut self, c: &mut Chart, bar: Bar) -> bool {
        let Some(raw) = self.raw.as_mut() else {
            return c.apply_bar(bar);
        };
        match raw.last_mut() {
            Some(last) if last.time > bar.time => return false,
            Some(last) if last.time == bar.time => *last = bar,
            _ => raw.push(bar),
        }
        // A replacement may lower the high or revise the volume.
        let start = bucket(bar.time, c.bar_length());
        let first = raw.partition_point(|b| b.time < start);
        let mut current = Bar {
            time: start,
            ..raw[first]
        };
        for &b in &raw[first + 1..] {
            merge(&mut current, b)
        }
        c.apply_bar(current);
        if c.most_bars() > 0 && !c.series().is_empty() {
            let oldest = c.series().time(0);
            raw.drain(..raw.partition_point(|b| b.time < oldest));
        }
        true
    }
    pub fn tick(&mut self, c: &mut Chart, time: i64, price: f64, volume: f64) -> bool {
        let Some(raw) = self.raw.as_ref() else {
            return c.apply_tick(time, price, volume);
        };
        let mut time_start = bucket(time, self.base);
        if let Some(&last) = raw.last() {
            if time < last.time {
                return false;
            }
            time_start = last.time + (time - last.time) / self.base * self.base;
            if last.time == time_start {
                return self.update(
                    c,
                    Bar {
                        high: last.high.max(price),
                        low: last.low.min(price),
                        close: price,
                        volume: last.volume + volume,
                        ..last
                    },
                );
            }
        }
        self.update(
            c,
            Bar {
                time: time_start,
                open: price,
                high: price,
                low: price,
                close: price,
                volume,
            },
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn b(t: i64, p: f64) -> Bar {
        Bar {
            time: t * 60000,
            open: p,
            high: p,
            low: p,
            close: p,
            volume: 1.,
        }
    }
    #[test]
    fn switching_and_live_corrections() {
        let mut c = Chart::new(800., 600., 1.);
        c.set_bar_length(60000);
        let mut f = Timeframes::new(60000);
        f.set(&mut c, vec![b(2, 5.), b(3, 10.)]);
        assert!(!f.select(&mut c, 90000));
        assert!(f.select(&mut c, 300000));
        assert_eq!(f.prepend(&mut c, vec![b(0, 1.), b(2, 2.)]), 1);
        assert!(f.update(&mut c, b(3, 4.)));
        assert!(!f.update(&mut c, b(2, 7.)));
        assert_eq!(
            c.series().bar(0),
            Bar {
                open: 1.,
                low: 1.,
                high: 5.,
                volume: 3.,
                ..b(0, 4.)
            }
        );
        f.tick(&mut c, 210000, 3., 1.);
        f.tick(&mut c, 600000, 12., 2.);
        assert_eq!(c.series().len(), 2);
        assert_eq!(c.series().bar(0).volume, 4.);
        f.select(&mut c, 60000);
        assert_eq!(c.series().len(), 4);
        assert_eq!(c.series().bar(2).close, 3.);
        assert_eq!(c.series().bar(3).time, 600000);
    }

    #[test]
    fn custom_lengths_start_again_at_midnight() {
        // 1440 is midnight of day 1. 1435 is the last 7-minute start of day 0.
        assert_eq!(bucket(1439 * 60000, 7 * 60000), 1435 * 60000);
        assert_eq!(bucket(1440 * 60000, 7 * 60000), 1440 * 60000);
        assert_eq!(bucket(1446 * 60000, 7 * 60000), 1440 * 60000);
        assert_eq!(bucket(1447 * 60000, 7 * 60000), 1447 * 60000);
        // A length that fits into a day keeps the starts it always had.
        assert_eq!(bucket(1439 * 60000, 15 * 60000), 1425 * 60000);
        // Before 1970 too: 23:59 of the day before is in the candle of 23:55.
        assert_eq!(bucket(-60000, 7 * 60000), -5 * 60000);
        let mut c = Chart::new(800., 600., 1.);
        c.set_bar_length(60000);
        let mut f = Timeframes::new(60000);
        f.set(&mut c, (1430..1450).map(|t| b(t, t as f64)).collect());
        assert!(f.select(&mut c, 7 * 60000));
        let times: Vec<i64> = (0..c.series().len())
            .map(|i| c.series().time(i) / 60000)
            .collect();
        assert_eq!(times, [1428, 1435, 1440, 1447]);
        assert_eq!(c.series().bar(1).close, 1439.);
        f.tick(&mut c, 1451 * 60000, 7., 1.);
        assert_eq!(c.series().len(), 4);
        assert_eq!(c.series().bar(3).close, 7.);
        f.tick(&mut c, 1454 * 60000, 8., 1.);
        assert_eq!(c.series().bar(4).time, 1454 * 60000);
    }
}
