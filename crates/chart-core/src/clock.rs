const MINUTE_MS: i64 = 60_000;
const DAY_MS: i64 = 86_400_000;
/// No clock is further from UTC than this, in minutes.
const MOST_AHEAD: i32 = 18 * 60;

/// One clock: how far it is ahead of UTC, and from when.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    name: String,
    /// From which moment (UTC, in milliseconds) the clock is how many
    /// minutes ahead of UTC. The oldest comes first. The first entry also
    /// counts for all time before it.
    periods: Vec<(i64, i32)>,
}

impl Zone {
    pub fn utc() -> Zone {
        Zone::fixed("UTC", 0)
    }

    /// A clock that is always the same number of minutes ahead of UTC.
    pub fn fixed(name: &str, minutes: i32) -> Zone {
        Zone {
            name: name.to_string(),
            periods: vec![(i64::MIN, minutes.clamp(-MOST_AHEAD, MOST_AHEAD))],
        }
    }

    /// A clock from its periods. `None` if there is none, if they are not
    /// in the order of time, or if one is too far from UTC.
    pub fn new(name: &str, periods: Vec<(i64, i32)>) -> Option<Zone> {
        if periods.is_empty()
            || periods
                .iter()
                .any(|(_, minutes)| minutes.abs() > MOST_AHEAD)
            || periods.windows(2).any(|pair| pair[0].0 >= pair[1].0)
        {
            return None;
        }
        let mut kept: Vec<(i64, i32)> = Vec::with_capacity(periods.len());
        for period in periods {
            if kept.last().is_none_or(|last| last.1 != period.1) {
                kept.push(period);
            }
        }
        Some(Zone {
            name: name.to_string(),
            periods: kept,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The same clock under another name, moved ahead by some minutes.
    pub fn moved(&self, name: &str, minutes: i32) -> Zone {
        Zone {
            name: name.to_string(),
            periods: self
                .periods
                .iter()
                .map(|(from, ahead)| (*from, (ahead + minutes).clamp(-MOST_AHEAD, MOST_AHEAD)))
                .collect(),
        }
    }

    /// How far the clock is ahead of UTC at a moment, in milliseconds.
    fn ahead_at(&self, utc_ms: i64) -> i64 {
        let after = self.periods.partition_point(|(from, _)| *from <= utc_ms);
        self.periods[after.saturating_sub(1)].1 as i64 * MINUTE_MS
    }

    /// What this clock shows at a moment. The answer is a number that
    /// reads like a time in UTC, so the usual date math works on it.
    pub fn local(&self, utc_ms: i64) -> i64 {
        utc_ms.saturating_add(self.ahead_at(utc_ms))
    }

    /// The moment (UTC) at which this clock shows `local_ms`.
    ///
    /// When the clock is set back in autumn, one hour comes twice. Then
    /// one of the two moments is given. When it is set ahead in spring, one
    /// hour does not come at all. Then a moment close to it is given.
    pub fn utc_of(&self, local_ms: i64) -> i64 {
        let guess = local_ms.saturating_sub(self.ahead_at(local_ms));
        let better = local_ms.saturating_sub(self.ahead_at(guess));
        if self.local(better) == local_ms {
            better
        } else {
            local_ms.saturating_sub(self.ahead_at(better))
        }
    }
}

/// The clock of the source and the clock to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clock {
    source: Option<Zone>,
    shown: Option<Zone>,
}

impl Clock {
    /// `source` is `None` while the clock of the source is not known.
    /// `shown` is `None` to write times as the source sends them.
    pub fn new(source: Option<Zone>, shown: Option<Zone>) -> Clock {
        Clock { source, shown }
    }

    /// True when it is known which clock the source counts on.
    pub fn source_known(&self) -> bool {
        self.source.is_some()
    }

    /// True when times are written on another clock than the source sends.
    pub fn converts(&self) -> bool {
        self.source.is_some() && self.shown.is_some()
    }

    /// The name of the clock that times are written on. Empty when they
    /// are written as the source sends them.
    pub fn shown_name(&self) -> &str {
        match (&self.source, &self.shown) {
            (Some(_), Some(shown)) => shown.name(),
            _ => "",
        }
    }

    /// A time of the source, as it is written for the user. The answer
    /// reads like a time in UTC.
    pub fn shown(&self, ms: i64) -> i64 {
        match (&self.source, &self.shown) {
            (Some(source), Some(shown)) => shown.local(source.utc_of(ms)),
            _ => ms,
        }
    }

    /// The other way around: a time the user typed or picked, as the
    /// source would send it.
    pub fn source_of(&self, shown_ms: i64) -> i64 {
        match (&self.source, &self.shown) {
            (Some(source), Some(shown)) => source.local(shown.utc_of(shown_ms)),
            _ => shown_ms,
        }
    }

    /// A time of the source in real UTC. `None` while the clock of the
    /// source is not known.
    pub fn utc(&self, ms: i64) -> Option<i64> {
        self.source.as_ref().map(|source| source.utc_of(ms))
    }

    /// The time now, as the source would send it. `utc_ms` is the real
    /// time. While the clock of the source is not known it is used as it is.
    pub fn now(&self, utc_ms: i64) -> i64 {
        self.source
            .as_ref()
            .map_or(utc_ms, |source| source.local(utc_ms))
    }

    /// A real time in UTC, as the source would send it. `None` while the
    /// clock of the source is not known.
    pub fn source_time(&self, utc_ms: i64) -> Option<i64> {
        self.source.as_ref().map(|source| source.local(utc_ms))
    }

    /// The start of the day of a time of the source, on the clock that is
    /// shown. The answer is a time of the source again.
    pub fn day_start(&self, ms: i64) -> i64 {
        self.source_of(self.shown(ms).div_euclid(DAY_MS) * DAY_MS)
    }

    /// The time of the source that is `days` whole days after `ms`, on the
    /// clock that is shown. So a day with a change to summer time, which is
    /// 23 or 25 hours long, still counts as one day.
    pub fn add_days(&self, ms: i64, days: i64) -> i64 {
        self.source_of(self.shown(ms).saturating_add(days.saturating_mul(DAY_MS)))
    }
}
