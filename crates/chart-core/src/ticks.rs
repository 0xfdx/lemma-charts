//! Picking round numbers for the grid lines, and writing prices and times as text.

/// Round `raw` up to a "nice" step: 1, 2, 2.5 or 5 times a power of ten.
pub fn nice_step(raw: f64) -> f64 {
    if !(raw.is_finite() && raw > 0.0) {
        return 1.0;
    }
    let power = 10f64.powf(raw.log10().floor());
    for m in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if m * power >= raw * (1.0 - 1e-12) {
            return m * power;
        }
    }
    10.0 * power
}

/// Round a number of bars up to 1, 2 or 5 times a power of ten. Never less than 1.
pub fn nice_bar_step(raw: f64) -> usize {
    if !(raw.is_finite() && raw > 1.0) {
        return 1;
    }
    let power = 10f64.powf(raw.log10().floor());
    for m in [1.0, 2.0, 5.0, 10.0] {
        if m * power >= raw * (1.0 - 1e-12) {
            return (m * power).round() as usize;
        }
    }
    (10.0 * power).round() as usize
}

/// Write a price with a fixed number of digits after the point.
pub fn format_price(price: f64, decimals: usize) -> String {
    format!("{price:.decimals$}")
}

/// A short bar length such as `1m`, `4h` or `1d`, in milliseconds.
/// Unknown text uses one minute, which is the chart's starting interval.
pub fn interval_ms(text: &str) -> i64 {
    let text = if text.is_empty() { "1m" } else { text };
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return 60_000;
    }
    let amount = text
        .get(..digits)
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0)
        .max(1);
    let unit = text[digits..].trim_start().chars().next();
    let one = match unit {
        Some('s') => 1_000,
        Some('m') => 60_000,
        Some('h') => 3_600_000,
        Some('d') => 86_400_000,
        Some('w') => 604_800_000,
        Some('M') => 2_592_000_000,
        _ => return 60_000,
    };
    amount.saturating_mul(one)
}

/// A bar length in milliseconds as short text, the other way of
/// [`interval_ms`]: `15m`, `4h`, `1d`. The biggest unit that fits evenly is used.
pub fn interval_text(ms: i64) -> String {
    const UNITS: [(i64, char); 6] = [
        (2_592_000_000, 'M'),
        (604_800_000, 'w'),
        (86_400_000, 'd'),
        (3_600_000, 'h'),
        (60_000, 'm'),
        (1_000, 's'),
    ];
    let ms = ms.max(1_000);
    let (one, unit) = UNITS
        .iter()
        .copied()
        .find(|(one, _)| ms % one == 0)
        .unwrap_or((1_000, 's'));
    format!("{}{unit}", ms / one)
}

/// A date and time of day, in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateTime {
    pub year: i64,
    /// 1 is January.
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

impl DateTime {
    /// Turn milliseconds since 1 January 1970 (UTC) into a date and time.
    pub fn from_ms(ms: i64) -> Self {
        let seconds = ms.div_euclid(1000);
        let days = seconds.div_euclid(86_400);
        let in_day = seconds.rem_euclid(86_400);

        // Count days from 1 March of year 0. Starting the year in March puts
        // the leap day at the very end, which keeps the math simple.
        // The calendar repeats every 400 years, which is 146,097 days.
        let shifted = days + 719_468;
        let cycle = shifted.div_euclid(146_097);
        let day_of_cycle = shifted.rem_euclid(146_097);
        let year_of_cycle = (day_of_cycle - day_of_cycle / 1460 + day_of_cycle / 36_524
            - day_of_cycle / 146_096)
            / 365;
        let day_of_year =
            day_of_cycle - (365 * year_of_cycle + year_of_cycle / 4 - year_of_cycle / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
        let month = if month_from_march < 10 {
            month_from_march + 3
        } else {
            month_from_march - 9
        };
        let year = year_of_cycle + cycle * 400 + if month <= 2 { 1 } else { 0 };

        DateTime {
            year,
            month: month as u32,
            day: day as u32,
            hour: (in_day / 3600) as u32,
            minute: (in_day % 3600 / 60) as u32,
        }
    }

    /// For example "09:05".
    pub fn clock(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// For example "24 Nov".
    pub fn day_month(&self) -> String {
        format!("{} {}", self.day, MONTHS[(self.month - 1) as usize])
    }

    /// For example "Nov 2026".
    pub fn month_year(&self) -> String {
        format!("{} {}", MONTHS[(self.month - 1) as usize], self.year)
    }

    /// For example "24 Nov 2026 09:05".
    pub fn full(&self) -> String {
        format!("{} {} {}", self.day_month(), self.year, self.clock())
    }

    pub fn same_day(&self, other: &DateTime) -> bool {
        self.year == other.year && self.month == other.month && self.day == other.day
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_length_is_written_back_as_short_text() {
        for text in ["1m", "15m", "1h", "4h", "1d", "1w", "1M", "30s", "90m"] {
            assert_eq!(interval_text(interval_ms(text)), text);
        }
        assert_eq!(interval_text(2 * 3_600_000), "2h");
    }

    #[test]
    fn nice_steps_are_round_numbers() {
        assert_eq!(nice_step(0.7), 1.0);
        assert_eq!(nice_step(1.0), 1.0);
        assert_eq!(nice_step(1.2), 2.0);
        assert_eq!(nice_step(2.2), 2.5);
        assert_eq!(nice_step(3.0), 5.0);
        assert_eq!(nice_step(7.0), 10.0);
        assert!((nice_step(0.00013) - 0.0002).abs() < 1e-12);
        assert_eq!(nice_step(430.0), 500.0);
        assert_eq!(nice_step(0.0), 1.0);
    }

    #[test]
    fn bar_steps_are_whole_round_numbers() {
        assert_eq!(nice_bar_step(0.2), 1);
        assert_eq!(nice_bar_step(1.0), 1);
        assert_eq!(nice_bar_step(1.4), 2);
        assert_eq!(nice_bar_step(13.75), 20);
        assert_eq!(nice_bar_step(55_000.0), 100_000);
        assert_eq!(nice_bar_step(49_000.0), 50_000);
    }

    #[test]
    fn prices_are_written_with_fixed_digits() {
        assert_eq!(format_price(1.0842, 5), "1.08420");
        assert_eq!(format_price(151.4, 3), "151.400");
        assert_eq!(format_price(2650.0, 2), "2650.00");
    }

    #[test]
    fn known_moments_turn_into_the_right_date() {
        let zero = DateTime::from_ms(0);
        assert_eq!(
            zero,
            DateTime {
                year: 1970,
                month: 1,
                day: 1,
                hour: 0,
                minute: 0
            }
        );

        // 1,000,000,000 seconds after the start is 9 September 2001, 01:46 UTC.
        let a = DateTime::from_ms(1_000_000_000_000);
        assert_eq!(
            a,
            DateTime {
                year: 2001,
                month: 9,
                day: 9,
                hour: 1,
                minute: 46
            }
        );

        // 1,700,000,000 seconds after the start is 14 November 2023, 22:13 UTC.
        let b = DateTime::from_ms(1_700_000_000_000);
        assert_eq!(
            b,
            DateTime {
                year: 2023,
                month: 11,
                day: 14,
                hour: 22,
                minute: 13
            }
        );

        // A leap day: 29 February 2024, 12:00 UTC.
        let leap = DateTime::from_ms(1_709_208_000_000);
        assert_eq!(
            leap,
            DateTime {
                year: 2024,
                month: 2,
                day: 29,
                hour: 12,
                minute: 0
            }
        );

        // One second before the start is still 1969.
        let before = DateTime::from_ms(-1000);
        assert_eq!(
            before,
            DateTime {
                year: 1969,
                month: 12,
                day: 31,
                hour: 23,
                minute: 59
            }
        );
    }

    #[test]
    fn times_are_written_as_text() {
        let t = DateTime::from_ms(1_700_000_000_000);
        assert_eq!(t.clock(), "22:13");
        assert_eq!(t.day_month(), "14 Nov");
        assert_eq!(t.month_year(), "Nov 2023");
        assert_eq!(t.full(), "14 Nov 2023 22:13");
    }

    #[test]
    fn short_bar_lengths_are_parsed_in_rust() {
        assert_eq!(interval_ms("1m"), 60_000);
        assert_eq!(interval_ms("4h"), 14_400_000);
        assert_eq!(interval_ms("1M"), 2_592_000_000);
        assert_eq!(interval_ms("nonsense"), 60_000);
        assert_eq!(
            interval_ms("M15"),
            60_000,
            "a unit without a leading number is not an interval"
        );
    }
}
