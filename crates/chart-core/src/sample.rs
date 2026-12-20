//! Made-up price data for the demo page and for tests.
//!
//! The numbers come from a fixed seed, so the same seed always gives the same data.

use crate::series::Bar;

/// A small random number maker. The same seed always gives the same numbers.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A number that is most often near 0, between -1.5 and 1.5.
    pub fn bell(&mut self) -> f64 {
        self.unit() + self.unit() + self.unit() - 1.5
    }
}

/// Start time of the sample data: 1 January 2024, 00:00 UTC.
pub const SAMPLE_START_MS: i64 = 1_704_067_200_000;
/// Length of one sample bar: one minute.
pub const SAMPLE_STEP_MS: i64 = 60_000;
/// Price the sample data starts at.
pub const SAMPLE_START_PRICE: f64 = 1.0842;

/// Make `count` sample bars, one per minute.
pub fn sample_bars(count: usize, seed: u64) -> Vec<Bar> {
    let mut rng = Rng::new(seed);
    let mut bars = Vec::with_capacity(count);
    let mut price = SAMPLE_START_PRICE;
    let mut drift = 0.0;
    for i in 0..count {
        let size = price * 0.00035;
        if i % 240 == 0 {
            drift = (rng.unit() - 0.5) * size * 0.2;
        }
        let bar = next_bar(
            &mut rng,
            SAMPLE_START_MS + i as i64 * SAMPLE_STEP_MS,
            price,
            drift,
        );
        price = bar.close;
        bars.push(bar);
    }
    bars
}

fn next_bar(rng: &mut Rng, time: i64, open: f64, drift: f64) -> Bar {
    let size = open * 0.00035;
    let close = (open + drift + rng.bell() * size).max(open * 0.5);
    let high = open.max(close) + rng.unit() * size * 0.7;
    let low = open.min(close) - rng.unit() * size * 0.7;
    let volume = 40.0 + rng.unit() * 60.0 + (close - open).abs() / size * 30.0;
    Bar {
        time,
        open,
        high,
        low,
        close,
        volume,
    }
}

/// Makes live price updates for the demo page.
#[derive(Clone, Debug)]
pub struct LiveSim {
    rng: Rng,
    ticks_in_bar: u32,
}

/// What one live price update did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tick {
    /// The newest bar changed.
    Update(Bar),
    /// A new bar started.
    NewBar(Bar),
}

impl LiveSim {
    pub fn new(seed: u64) -> Self {
        LiveSim {
            rng: Rng::new(seed),
            ticks_in_bar: 0,
        }
    }

    /// Make the next price update, given the newest bar. After `ticks_per_bar`
    /// updates a new bar starts.
    pub fn next(&mut self, last: Bar, ticks_per_bar: u32) -> Tick {
        let size = last.close * 0.00008;
        let price = last.close + self.rng.bell() * size;
        self.ticks_in_bar += 1;
        if self.ticks_in_bar >= ticks_per_bar.max(1) {
            self.ticks_in_bar = 0;
            return Tick::NewBar(Bar {
                time: last.time + SAMPLE_STEP_MS,
                open: last.close,
                high: last.close.max(price),
                low: last.close.min(price),
                close: price,
                volume: 1.0 + self.rng.unit() * 3.0,
            });
        }
        Tick::Update(Bar {
            time: last.time,
            open: last.open,
            high: last.high.max(price),
            low: last.low.min(price),
            close: price,
            volume: last.volume + 1.0 + self.rng.unit() * 3.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_bars() {
        assert_eq!(sample_bars(200, 5), sample_bars(200, 5));
        assert_ne!(sample_bars(200, 5), sample_bars(200, 6));
    }

    #[test]
    fn every_bar_is_a_valid_bar() {
        for b in sample_bars(5000, 9) {
            assert!(b.high >= b.open && b.high >= b.close);
            assert!(b.low <= b.open && b.low <= b.close);
            assert!(b.low > 0.0 && b.volume > 0.0);
        }
    }

    #[test]
    fn live_updates_keep_the_bar_valid_and_start_new_bars() {
        let mut sim = LiveSim::new(1);
        let mut last = sample_bars(1, 1)[0];
        let mut new_bars = 0;
        for _ in 0..100 {
            match sim.next(last, 10) {
                Tick::Update(b) => {
                    assert_eq!(b.time, last.time);
                    last = b;
                }
                Tick::NewBar(b) => {
                    assert_eq!(b.time, last.time + SAMPLE_STEP_MS);
                    assert_eq!(b.open, last.close);
                    new_bars += 1;
                    last = b;
                }
            }
            assert!(last.high >= last.close && last.low <= last.close);
        }
        assert_eq!(new_bars, 10);
    }
}
