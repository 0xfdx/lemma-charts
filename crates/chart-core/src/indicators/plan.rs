//! A plan: the steps that turn price bars into the lines of an indicator.
//!
//! A script does not see single bars. It says how its lines are made, like
//! "the mean of the last 20 closing prices". Running the script gives a
//! plan: a short list of steps, each made from the steps before it. This
//! file works a plan out, bar by bar, in plain Rust. So a script costs
//! nothing while the chart runs, however slow the script language is.
//!
//! When only the newest bar changed, or new bars came at the end, only the
//! end is worked out again. This is what `prev_calculated` does by hand in
//! an external indicator. Here every indicator gets it for free.
//!
//! A value only looks at its own bar and the bars before it. So during a
//! bar replay an indicator never knows a bar that was not shown yet.
//!
//! "Not a number" means "no value": the first bars of a moving average
//! have none. A step that looks back over some bars has no value while one
//! of them has none.

use crate::series::{Bar, Series};

/// The longest stretch of bars one step may look back over.
pub const MOST_LOOK_BACK: usize = 5000;
/// The most steps one plan may have.
pub const MOST_STEPS: usize = 400;

/// One number of a price bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Open,
    High,
    Low,
    Close,
    Volume,
}

impl Field {
    fn of(self, bar: Bar) -> f64 {
        match self {
            Field::Open => bar.open,
            Field::High => bar.high,
            Field::Low => bar.low,
            Field::Close => bar.close,
            Field::Volume => bar.volume,
        }
    }
}

/// One step of a plan. A number in a step names an earlier step: the line
/// it works with. The second number of a step that looks back is how many
/// bars it looks back over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// A number of the price bar.
    Field(Field),
    /// The same number for every bar.
    Number(f64),
    Negate(usize),
    Abs(usize),
    Add(usize, usize),
    Subtract(usize, usize),
    Multiply(usize, usize),
    Divide(usize, usize),
    /// The bigger of two values, and the smaller.
    Max(usize, usize),
    Min(usize, usize),
    /// 1 where the first value is above the second, 0 where it is not.
    Above(usize, usize),
    /// 1 where the first value is below the second, 0 where it is not.
    Below(usize, usize),
    /// The second line where the first is not 0, the third line where it is.
    Pick(usize, usize, usize),
    /// The value some bars back.
    Back(usize, usize),
    /// The sum of the last bars, and their mean (a simple moving average).
    Sum(usize, usize),
    Mean(usize, usize),
    /// How far the last bars are spread around their mean (standard deviation).
    Spread(usize, usize),
    /// The highest and the lowest value of the last bars.
    Highest(usize, usize),
    Lowest(usize, usize),
    /// A moving average that gives the newest bars more weight (EMA).
    Ema(usize, usize),
    /// The moving average of Wilder, as the RSI uses it (RMA).
    Rma(usize, usize),
}

impl Step {
    /// The earlier steps this one works with.
    fn parts(self) -> [Option<usize>; 3] {
        match self {
            Step::Field(_) | Step::Number(_) => [None; 3],
            Step::Negate(a) | Step::Abs(a) => [Some(a), None, None],
            Step::Add(a, b)
            | Step::Subtract(a, b)
            | Step::Multiply(a, b)
            | Step::Divide(a, b)
            | Step::Max(a, b)
            | Step::Min(a, b)
            | Step::Above(a, b)
            | Step::Below(a, b) => [Some(a), Some(b), None],
            Step::Pick(a, b, c) => [Some(a), Some(b), Some(c)],
            Step::Back(a, _)
            | Step::Sum(a, _)
            | Step::Mean(a, _)
            | Step::Spread(a, _)
            | Step::Highest(a, _)
            | Step::Lowest(a, _)
            | Step::Ema(a, _)
            | Step::Rma(a, _) => [Some(a), None, None],
        }
    }

    /// The line this step reads at older bars, if it does that. Such a
    /// line must be kept in full.
    fn reads_back(self) -> Option<usize> {
        match self {
            Step::Back(a, _)
            | Step::Sum(a, _)
            | Step::Mean(a, _)
            | Step::Spread(a, _)
            | Step::Highest(a, _)
            | Step::Lowest(a, _) => Some(a),
            _ => None,
        }
    }

    /// The same step, with each earlier step it works with renamed.
    fn moved(self, to: impl Fn(usize) -> usize) -> Step {
        match self {
            Step::Field(_) | Step::Number(_) => self,
            Step::Negate(a) => Step::Negate(to(a)),
            Step::Abs(a) => Step::Abs(to(a)),
            Step::Add(a, b) => Step::Add(to(a), to(b)),
            Step::Subtract(a, b) => Step::Subtract(to(a), to(b)),
            Step::Multiply(a, b) => Step::Multiply(to(a), to(b)),
            Step::Divide(a, b) => Step::Divide(to(a), to(b)),
            Step::Max(a, b) => Step::Max(to(a), to(b)),
            Step::Min(a, b) => Step::Min(to(a), to(b)),
            Step::Above(a, b) => Step::Above(to(a), to(b)),
            Step::Below(a, b) => Step::Below(to(a), to(b)),
            Step::Pick(a, b, c) => Step::Pick(to(a), to(b), to(c)),
            Step::Back(a, n) => Step::Back(to(a), n),
            Step::Sum(a, n) => Step::Sum(to(a), n),
            Step::Mean(a, n) => Step::Mean(to(a), n),
            Step::Spread(a, n) => Step::Spread(to(a), n),
            Step::Highest(a, n) => Step::Highest(to(a), n),
            Step::Lowest(a, n) => Step::Lowest(to(a), n),
            Step::Ema(a, n) => Step::Ema(to(a), n),
            Step::Rma(a, n) => Step::Rma(to(a), n),
        }
    }

    /// How many bars the step looks back over, if it has such a number.
    fn look_back(self) -> Option<usize> {
        match self {
            Step::Back(_, n)
            | Step::Sum(_, n)
            | Step::Mean(_, n)
            | Step::Spread(_, n)
            | Step::Highest(_, n)
            | Step::Lowest(_, n)
            | Step::Ema(_, n)
            | Step::Rma(_, n) => Some(n),
            _ => None,
        }
    }
}

/// The steps of one indicator, and which of them are shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    steps: Vec<Step>,
    /// The steps whose lines are drawn. Their values are kept for every bar.
    shown: Vec<usize>,
}

impl Plan {
    pub fn new() -> Plan {
        Plan::default()
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// How many bars each drawn line needs before it can have a value.
    /// This follows the plan itself, so it also works when the chart does
    /// not currently have enough bars to produce that line.
    pub fn shown_warmups(&self) -> Vec<usize> {
        let mut needed: Vec<usize> = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            let bars = match *step {
                Step::Field(_) | Step::Number(_) => 1,
                Step::Negate(a) | Step::Abs(a) => needed[a],
                Step::Add(a, b)
                | Step::Subtract(a, b)
                | Step::Multiply(a, b)
                | Step::Divide(a, b)
                | Step::Max(a, b)
                | Step::Min(a, b)
                | Step::Above(a, b)
                | Step::Below(a, b) => needed[a].max(needed[b]),
                Step::Pick(test, yes, no) => needed[test].max(needed[yes]).max(needed[no]),
                Step::Back(a, count) => needed[a].saturating_add(count),
                Step::Sum(a, count)
                | Step::Mean(a, count)
                | Step::Spread(a, count)
                | Step::Highest(a, count)
                | Step::Lowest(a, count)
                | Step::Ema(a, count)
                | Step::Rma(a, count) => needed[a].saturating_add(count.saturating_sub(1)),
            };
            needed.push(bars);
        }
        self.shown.iter().map(|step| needed[*step]).collect()
    }

    /// Add a step and give back its number. An error, in plain words, if
    /// the step names a step that is not there, looks back too far, or if
    /// the plan is full.
    pub fn add(&mut self, step: Step) -> Result<usize, String> {
        if self.steps.len() >= MOST_STEPS {
            return Err(format!(
                "The script is too big. It may have at most {MOST_STEPS} steps."
            ));
        }
        if step
            .parts()
            .into_iter()
            .flatten()
            .any(|part| part >= self.steps.len())
        {
            return Err("A step uses a line that is not there.".to_string());
        }
        if let Some(n) = step.look_back()
            && !(1..=MOST_LOOK_BACK).contains(&n)
        {
            return Err(format!(
                "A length must be from 1 to {MOST_LOOK_BACK} bars. It is {n}."
            ));
        }
        if let Step::Number(value) = step
            && !value.is_finite()
        {
            return Err("A number in the script is not a real number.".to_string());
        }
        // The same step again is the same line. A script often names a line twice.
        if let Some(found) = self.steps.iter().position(|other| *other == step) {
            return Ok(found);
        }
        self.steps.push(step);
        Ok(self.steps.len() - 1)
    }

    /// Copy the steps of another plan into this one, for a script that uses
    /// another indicator. Steps that are here already are not copied twice.
    /// Returns the numbers the drawn lines of the other plan have here, in
    /// the order it draws them. They are not drawn here.
    pub fn absorb(&mut self, other: &Plan) -> Result<Vec<usize>, String> {
        let mut here: Vec<usize> = Vec::with_capacity(other.steps.len());
        for step in &other.steps {
            let moved = step.moved(|part| here[part]);
            here.push(self.add(moved)?);
        }
        Ok(other.shown.iter().map(|step| here[*step]).collect())
    }

    /// Say that the line of this step is drawn. Returns its place among the
    /// drawn lines.
    pub fn show(&mut self, step: usize) -> Option<usize> {
        if step >= self.steps.len() {
            return None;
        }
        if let Some(place) = self.shown.iter().position(|shown| *shown == step) {
            return Some(place);
        }
        self.shown.push(step);
        Some(self.shown.len() - 1)
    }

    /// True for a step whose values are kept for every bar: a line that is
    /// drawn, or one that a later step reads at
    /// older bars. A number of the price bar and a fixed number are never
    /// kept. They are just read.
    fn kept(&self, step: usize) -> bool {
        !matches!(self.steps[step], Step::Field(_) | Step::Number(_))
            && (self.shown.contains(&step)
                || self
                    .steps
                    .iter()
                    .any(|other| other.reads_back() == Some(step)))
    }
}

/// The numbers a step carries from one bar to the next. What they mean
/// depends on the step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Carry {
    a: f64,
    b: f64,
    c: f64,
}

/// The values of a plan for the bars of a chart.
#[derive(Default)]
pub struct Worked {
    /// The kept values of each step, one for each bar. Empty for a step
    /// that is not kept.
    lines: Vec<Vec<f64>>,
    /// Which steps are kept.
    kept: Vec<bool>,
    /// How many bars the values are for.
    len: usize,
    /// The time of the oldest bar when the values were worked out.
    first_time: i64,
    /// The bar before the newest one, as it was then, and the carried
    /// numbers after it. The newest bar may still change. This one may not.
    before_newest: Option<Bar>,
    carry: Vec<Carry>,
}

impl Worked {
    /// How many bars the values are for.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The values of a drawn line, one for each bar. `place` is its place
    /// among the drawn lines of the plan. A line that is a number of the
    /// price bar, or a fixed number, has no kept values: use [`Worked::value`].
    pub fn line<'a>(&'a self, plan: &Plan, place: usize) -> &'a [f64] {
        plan.shown
            .get(place)
            .and_then(|step| self.lines.get(*step))
            .map_or(&[], Vec::as_slice)
    }

    /// The value of a drawn line at one bar.
    pub fn value(&self, plan: &Plan, place: usize, series: &Series, bar: usize) -> f64 {
        self.step_value(plan, plan.shown.get(place).copied(), series, bar)
    }

    fn step_value(&self, plan: &Plan, step: Option<usize>, series: &Series, bar: usize) -> f64 {
        let Some(step) = step else {
            return f64::NAN;
        };
        if bar >= self.len || bar >= series.len() {
            return f64::NAN;
        }
        match plan.steps[step] {
            Step::Field(field) => field.of(series.bar(bar)),
            Step::Number(value) => value,
            _ => self.lines[step].get(bar).copied().unwrap_or(f64::NAN),
        }
    }

    /// Make the values fit the bars. Only the end is worked out again when
    /// the bars before the newest one are the same as last time. Returns
    /// the first bar that was worked out.
    pub fn fit(&mut self, plan: &Plan, series: &Series) -> usize {
        let n = series.len();
        let count = plan.steps.len();
        let kept: Vec<bool> = (0..count).map(|step| plan.kept(step)).collect();
        let same_plan = self.kept == kept && self.lines.len() == count && self.carry.len() == count;
        let same_start = same_plan
            && self.len >= 2
            && n >= self.len
            && self.first_time == series.time(0)
            && self.before_newest == Some(series.bar(self.len - 2));
        let start = if same_start { self.len - 1 } else { 0 };
        if !same_start {
            self.lines = vec![Vec::new(); count];
            self.carry = vec![Carry::default(); count];
            self.kept = kept;
        }
        for (step, line) in self.lines.iter_mut().enumerate() {
            if self.kept[step] {
                line.truncate(start);
                line.reserve(n - start);
            }
        }
        // The carried numbers to go on from: the ones after the bar before `start`.
        let mut carry = self.carry.clone();
        // The values of all steps at the bar that is worked out.
        let mut now = vec![f64::NAN; count];
        for i in start..n {
            if i + 1 == n {
                self.carry.clone_from(&carry);
            }
            let bar = series.bar(i);
            for (step, kind) in plan.steps.iter().enumerate() {
                let value = one_step(
                    *kind,
                    i,
                    bar,
                    &now,
                    &mut carry[step],
                    &|line: usize, at: usize| match plan.steps[line] {
                        Step::Field(field) => field.of(series.bar(at)),
                        Step::Number(value) => value,
                        _ => self.lines[line][at],
                    },
                );
                now[step] = value;
            }
            for (step, line) in self.lines.iter_mut().enumerate() {
                if self.kept[step] {
                    line.push(now[step]);
                }
            }
        }
        self.len = n;
        self.first_time = if n > 0 { series.time(0) } else { 0 };
        self.before_newest = (n >= 2).then(|| series.bar(n - 2));
        start
    }
}

/// Work out one step at bar `i`. `now` holds the values of the earlier
/// steps at this bar. `past` gives the value of a line at an older bar.
fn one_step(
    step: Step,
    i: usize,
    bar: Bar,
    now: &[f64],
    carry: &mut Carry,
    past: &dyn Fn(usize, usize) -> f64,
) -> f64 {
    let truth = |yes: bool| if yes { 1.0 } else { 0.0 };
    match step {
        Step::Field(field) => field.of(bar),
        Step::Number(value) => value,
        Step::Negate(a) => -now[a],
        Step::Abs(a) => now[a].abs(),
        Step::Add(a, b) => now[a] + now[b],
        Step::Subtract(a, b) => now[a] - now[b],
        Step::Multiply(a, b) => now[a] * now[b],
        Step::Divide(a, b) => now[a] / now[b],
        // With one value missing, there is no bigger or smaller one.
        Step::Max(a, b) => {
            if now[a].is_nan() || now[b].is_nan() {
                f64::NAN
            } else {
                now[a].max(now[b])
            }
        }
        Step::Min(a, b) => {
            if now[a].is_nan() || now[b].is_nan() {
                f64::NAN
            } else {
                now[a].min(now[b])
            }
        }
        Step::Above(a, b) => {
            if now[a].is_nan() || now[b].is_nan() {
                f64::NAN
            } else {
                truth(now[a] > now[b])
            }
        }
        Step::Below(a, b) => {
            if now[a].is_nan() || now[b].is_nan() {
                f64::NAN
            } else {
                truth(now[a] < now[b])
            }
        }
        Step::Pick(test, yes, no) => {
            if now[test].is_nan() {
                f64::NAN
            } else if now[test] != 0.0 {
                now[yes]
            } else {
                now[no]
            }
        }
        Step::Back(a, n) => {
            if i >= n {
                past(a, i - n)
            } else {
                f64::NAN
            }
        }
        Step::Sum(a, n) | Step::Mean(a, n) | Step::Spread(a, n) => {
            // `a` is the sum of the values in the window, `c` the sum of
            // their squares, and `b` counts the bars in it with no value.
            let add = now[a];
            if add.is_finite() {
                carry.a += add;
                carry.c += add * add;
            } else {
                carry.b += 1.0;
            }
            if i >= n {
                let gone = past(a, i - n);
                if gone.is_finite() {
                    carry.a -= gone;
                    carry.c -= gone * gone;
                } else {
                    carry.b -= 1.0;
                }
            }
            if i + 1 < n || carry.b != 0.0 {
                return f64::NAN;
            }
            let count = n as f64;
            match step {
                Step::Sum(..) => carry.a,
                Step::Mean(..) => carry.a / count,
                _ => {
                    let mean = carry.a / count;
                    (carry.c / count - mean * mean).max(0.0).sqrt()
                }
            }
        }
        Step::Highest(a, n) | Step::Lowest(a, n) => {
            if i + 1 < n {
                return f64::NAN;
            }
            let highest = matches!(step, Step::Highest(..));
            let mut best = now[a];
            for at in (i + 1 - n)..i {
                let value = past(a, at);
                if value.is_nan() || best.is_nan() {
                    return f64::NAN;
                }
                best = if highest {
                    best.max(value)
                } else {
                    best.min(value)
                };
            }
            best
        }
        Step::Ema(a, n) | Step::Rma(a, n) => {
            // The first value is the mean of the first `n` values there
            // are. Until then `a` is their sum and `b` counts them. After
            // that `a` is the value of the bar before, and each bar moves
            // it a part of the way to its own value. A bar with no value
            // gives no value, and the carried one stays.
            let value = now[a];
            if !value.is_finite() {
                return f64::NAN;
            }
            let count = n as f64;
            if carry.b < count {
                carry.a += value;
                carry.b += 1.0;
                if carry.b < count {
                    return f64::NAN;
                }
                carry.a /= count;
            } else if matches!(step, Step::Ema(..)) {
                carry.a += (value - carry.a) * 2.0 / (count + 1.0);
            } else {
                carry.a = (carry.a * (count - 1.0) + value) / count;
            }
            carry.a
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::sample_bars;

    fn bars_with(closes: &[f64]) -> Series {
        let bars: Vec<Bar> = closes
            .iter()
            .enumerate()
            .map(|(i, close)| Bar {
                time: i as i64 * 60_000,
                open: *close,
                high: close + 1.0,
                low: close - 1.0,
                close: *close,
                volume: 10.0 + i as f64,
            })
            .collect();
        Series::from_bars(&bars)
    }

    /// A plan with one drawn line, made by `make` from the closing price.
    fn plan_of(make: impl Fn(&mut Plan, usize) -> usize) -> Plan {
        let mut plan = Plan::new();
        let close = plan.add(Step::Field(Field::Close)).unwrap();
        let line = make(&mut plan, close);
        plan.show(line).unwrap();
        plan
    }

    fn line_of(plan: &Plan, closes: &[f64]) -> Vec<f64> {
        let series = bars_with(closes);
        let mut worked = Worked::default();
        worked.fit(plan, &series);
        (0..closes.len())
            .map(|bar| worked.value(plan, 0, &series, bar))
            .collect()
    }

    fn same(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()))
    }

    #[test]
    fn a_mean_is_the_mean_of_the_last_closes() {
        let closes: Vec<f64> = (1..=10).map(f64::from).collect();
        let values = line_of(
            &plan_of(|plan, close| plan.add(Step::Mean(close, 3)).unwrap()),
            &closes,
        );
        assert!(
            values[0].is_nan() && values[1].is_nan(),
            "no value before there are 3 bars"
        );
        assert_eq!(&values[2..], [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        assert_eq!(
            line_of(
                &plan_of(|plan, close| plan.add(Step::Mean(close, 10)).unwrap()),
                &closes
            )[9],
            5.5
        );
        assert!(
            line_of(
                &plan_of(|plan, close| plan.add(Step::Mean(close, 11)).unwrap()),
                &closes
            )
            .iter()
            .all(|value| value.is_nan())
        );
        assert_eq!(
            &line_of(
                &plan_of(|plan, close| plan.add(Step::Sum(close, 2)).unwrap()),
                &closes
            )[1..4],
            [3.0, 5.0, 7.0]
        );
    }

    #[test]
    fn an_ema_starts_at_the_mean_and_then_follows_the_price() {
        let values = line_of(
            &plan_of(|plan, close| plan.add(Step::Ema(close, 3)).unwrap()),
            &[10.0, 11.0, 12.0, 11.0, 13.0, 14.0, 12.0],
        );
        assert!(values[0].is_nan() && values[1].is_nan());
        assert_eq!(&values[2..], [11.0, 11.0, 12.0, 13.0, 12.5]);
        // The moving average of Wilder moves a smaller part of the way: one third here.
        let values = line_of(
            &plan_of(|plan, close| plan.add(Step::Rma(close, 3)).unwrap()),
            &[3.0, 6.0, 9.0, 12.0, 6.0],
        );
        assert_eq!(&values[2..], [6.0, 8.0, (8.0 * 2.0 + 6.0) / 3.0]);
    }

    #[test]
    fn looking_back_and_the_highest_and_lowest() {
        let closes = [5.0, 3.0, 8.0, 6.0, 9.0, 2.0];
        let back = line_of(
            &plan_of(|plan, close| plan.add(Step::Back(close, 2)).unwrap()),
            &closes,
        );
        assert!(back[0].is_nan() && back[1].is_nan());
        assert_eq!(&back[2..], [5.0, 3.0, 8.0, 6.0]);
        assert_eq!(
            &line_of(
                &plan_of(|plan, close| plan.add(Step::Highest(close, 3)).unwrap()),
                &closes
            )[2..],
            [8.0, 8.0, 9.0, 9.0]
        );
        assert_eq!(
            &line_of(
                &plan_of(|plan, close| plan.add(Step::Lowest(close, 3)).unwrap()),
                &closes
            )[2..],
            [3.0, 3.0, 6.0, 2.0]
        );
        // How far 2, 4, 4, 4, 5, 5, 7, 9 are spread around their mean of 5: by 2.
        let spread = line_of(
            &plan_of(|plan, close| plan.add(Step::Spread(close, 8)).unwrap()),
            &[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0],
        );
        assert_eq!(spread[7], 2.0);
    }

    #[test]
    fn plain_math_and_picking_one_of_two_lines() {
        let closes = [4.0, 9.0, 1.0];
        let plan = plan_of(|plan, close| {
            let five = plan.add(Step::Number(5.0)).unwrap();
            let above = plan.add(Step::Above(close, five)).unwrap();
            let twice = plan.add(Step::Add(close, close)).unwrap();
            let less = plan.add(Step::Negate(close)).unwrap();
            plan.add(Step::Pick(above, twice, less)).unwrap()
        });
        assert_eq!(line_of(&plan, &closes), [-4.0, 18.0, -1.0]);
        let math = |step: fn(usize, usize) -> Step| {
            line_of(
                &plan_of(|plan, close| {
                    let two = plan.add(Step::Number(2.0)).unwrap();
                    plan.add(step(close, two)).unwrap()
                }),
                &closes,
            )
        };
        assert_eq!(math(Step::Subtract), [2.0, 7.0, -1.0]);
        assert_eq!(math(Step::Divide), [2.0, 4.5, 0.5]);
        assert_eq!(math(Step::Max), [4.0, 9.0, 2.0]);
        assert_eq!(math(Step::Min), [2.0, 2.0, 1.0]);
        assert_eq!(math(Step::Below), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn a_step_with_a_missing_value_in_its_window_has_no_value() {
        // The mean of a mean: the first has no value for 2 bars, so the second has none for 4.
        let plan = plan_of(|plan, close| {
            let first = plan.add(Step::Mean(close, 3)).unwrap();
            plan.add(Step::Mean(first, 3)).unwrap()
        });
        let values = line_of(&plan, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
        assert!(values[..4].iter().all(|value| value.is_nan()));
        assert_eq!(&values[4..], [3.0, 4.0, 5.0]);
        // An EMA of a line that starts late starts late too, with the mean of its first values.
        let plan = plan_of(|plan, close| {
            let back = plan.add(Step::Back(close, 2)).unwrap();
            plan.add(Step::Ema(back, 2)).unwrap()
        });
        let values = line_of(&plan, &[4.0, 8.0, 0.0, 0.0, 0.0]);
        assert!(values[..3].iter().all(|value| value.is_nan()));
        assert_eq!(values[3], 6.0);
        // A hole in the middle: 0 / 0 has no value. The sum has none while the hole is in its window, and comes back after.
        let plan = plan_of(|plan, close| {
            let ratio = plan.add(Step::Divide(close, close)).unwrap();
            plan.add(Step::Sum(ratio, 2)).unwrap()
        });
        let values = line_of(&plan, &[1.0, 2.0, 0.0, 3.0, 4.0]);
        assert_eq!(values[1], 2.0);
        assert!(values[2].is_nan() && values[3].is_nan());
        assert_eq!(values[4], 2.0);
    }

    #[test]
    fn only_lines_that_are_needed_later_are_kept() {
        let mut plan = Plan::new();
        let close = plan.add(Step::Field(Field::Close)).unwrap();
        let fast = plan.add(Step::Ema(close, 12)).unwrap();
        let slow = plan.add(Step::Ema(close, 26)).unwrap();
        let gap = plan.add(Step::Subtract(fast, slow)).unwrap();
        let signal = plan.add(Step::Ema(gap, 9)).unwrap();
        let mean = plan.add(Step::Mean(signal, 5)).unwrap();
        plan.show(gap).unwrap();
        plan.show(mean).unwrap();
        assert_eq!(
            (0..6).map(|step| plan.kept(step)).collect::<Vec<_>>(),
            [false, false, false, true, true, true]
        );
        // The same step again is the same line, and showing a line twice shows it once.
        assert_eq!(plan.add(Step::Ema(close, 12)).unwrap(), fast);
        assert_eq!(plan.show(gap), Some(0));
        assert_eq!(plan.steps().len(), 6);
        // The price itself can be drawn without keeping anything.
        let mut plan = Plan::new();
        let close = plan.add(Step::Field(Field::Close)).unwrap();
        plan.show(close).unwrap();
        let series = bars_with(&[7.0, 8.0]);
        let mut worked = Worked::default();
        worked.fit(&plan, &series);
        assert!(worked.line(&plan, 0).is_empty());
        assert_eq!(worked.value(&plan, 0, &series, 1), 8.0);
        assert!(
            worked.value(&plan, 0, &series, 2).is_nan()
                && worked.value(&plan, 1, &series, 0).is_nan()
        );
    }

    #[test]
    fn a_plan_can_take_in_another_one() {
        let other = plan_of(|plan, close| {
            let mean = plan.add(Step::Mean(close, 3)).unwrap();
            plan.add(Step::Subtract(close, mean)).unwrap()
        });
        let mut plan = Plan::new();
        let close = plan.add(Step::Field(Field::Close)).unwrap();
        let ten = plan.add(Step::Number(10.0)).unwrap();
        let lines = plan.absorb(&other).unwrap();
        assert_eq!(lines.len(), 1);
        // The close of the other plan is the close of this one.
        assert_eq!(
            plan.steps()[..2],
            [Step::Field(Field::Close), Step::Number(10.0)]
        );
        assert_eq!(
            plan.steps()
                .iter()
                .filter(|step| **step == Step::Field(Field::Close))
                .count(),
            1
        );
        let shown = plan.add(Step::Add(lines[0], ten)).unwrap();
        plan.show(shown);
        let closes = [1.0, 2.0, 3.0, 4.0, 5.0];
        let series = bars_with(&closes);
        let mut worked = Worked::default();
        worked.fit(&plan, &series);
        // close - mean of 3, plus 10: at bar 4 that is 5 - 4 + 10.
        assert_eq!(worked.value(&plan, 0, &series, 4), 11.0);
        assert_eq!(close, 0);
    }

    #[test]
    fn a_plan_refuses_steps_that_make_no_sense() {
        let mut plan = Plan::new();
        let close = plan.add(Step::Field(Field::Close)).unwrap();
        assert!(
            plan.add(Step::Mean(close, 0))
                .unwrap_err()
                .contains("from 1 to 5000")
        );
        assert!(plan.add(Step::Mean(close, 5001)).is_err());
        assert!(
            plan.add(Step::Add(close, 7))
                .unwrap_err()
                .contains("not there")
        );
        assert!(plan.add(Step::Number(f64::NAN)).is_err());
        assert_eq!(plan.show(9), None);
        for i in 0..MOST_STEPS - 1 {
            plan.add(Step::Number(i as f64)).unwrap();
        }
        assert!(
            plan.add(Step::Number(-1.0))
                .unwrap_err()
                .contains("too big")
        );
    }

    /// A plan with a bit of everything, for the checks of working out the end only.
    fn busy_plan() -> Plan {
        let mut plan = Plan::new();
        let close = plan.add(Step::Field(Field::Close)).unwrap();
        let high = plan.add(Step::Field(Field::High)).unwrap();
        let volume = plan.add(Step::Field(Field::Volume)).unwrap();
        let mean = plan.add(Step::Mean(close, 20)).unwrap();
        let spread = plan.add(Step::Spread(close, 20)).unwrap();
        let two = plan.add(Step::Number(2.0)).unwrap();
        let wide = plan.add(Step::Multiply(spread, two)).unwrap();
        let upper = plan.add(Step::Add(mean, wide)).unwrap();
        let ema = plan.add(Step::Ema(close, 9)).unwrap();
        let rma = plan.add(Step::Rma(ema, 14)).unwrap();
        let top = plan.add(Step::Highest(high, 30)).unwrap();
        let back = plan.add(Step::Back(rma, 3)).unwrap();
        let sum = plan.add(Step::Sum(volume, 5)).unwrap();
        for step in [upper, rma, top, back, sum] {
            plan.show(step).unwrap();
        }
        plan
    }

    #[test]
    fn warmups_follow_nested_plan_steps_without_needing_price_bars() {
        assert_eq!(busy_plan().shown_warmups(), [20, 22, 30, 25, 5]);
    }

    #[test]
    fn working_out_only_the_end_gives_the_same_as_all_of_it() {
        let plan = busy_plan();
        let all = sample_bars(600, 11);
        let mut series = Series::from_bars(&all[..400]);
        let mut worked = Worked::default();
        assert_eq!(worked.fit(&plan, &series), 0);
        // The newest bar changes, new bars come, and sometimes two things
        // happen before the values are fitted again.
        for (round, bar) in all[400..].iter().enumerate() {
            let mut changed = *bar;
            changed.close += 0.5;
            changed.high = changed.high.max(changed.close);
            series.push(changed);
            if round % 3 != 0 {
                // It goes on from the bar that was the newest one at the last fit.
                let had = worked.len();
                assert_eq!(worked.fit(&plan, &series), had - 1, "only the end");
            }
            series.update_last(*bar);
            if round % 4 != 0 {
                worked.fit(&plan, &series);
            }
        }
        worked.fit(&plan, &series);
        let mut fresh = Worked::default();
        fresh.fit(&plan, &series);
        for place in 0..5 {
            assert!(
                same(worked.line(&plan, place), fresh.line(&plan, place)),
                "line {place}"
            );
            assert_eq!(worked.line(&plan, place).len(), 600);
        }
    }

    #[test]
    fn other_bars_before_the_end_work_everything_out_again() {
        let plan = busy_plan();
        let all = sample_bars(900, 5);
        let mut series = Series::from_bars(&all[300..]);
        let mut worked = Worked::default();
        worked.fit(&plan, &series);
        let fresh = |series: &Series| {
            let mut fresh = Worked::default();
            fresh.fit(&plan, series);
            (0..5)
                .map(|place| fresh.line(&plan, place).to_vec())
                .collect::<Vec<_>>()
        };
        let check = |worked: &Worked, series: &Series, what: &str| {
            for (place, line) in fresh(series).iter().enumerate() {
                assert!(
                    same(worked.line(&plan, place), line),
                    "{what}, line {place}"
                );
            }
        };
        // Older bars in front.
        series.prepend(&all[..300]);
        assert_eq!(worked.fit(&plan, &series), 0);
        check(&worked, &series, "older bars");
        // The oldest bars dropped.
        series.drop_oldest(100);
        assert_eq!(worked.fit(&plan, &series), 0);
        check(&worked, &series, "dropped bars");
        // Fewer bars: a replay hides the later ones. Then they come back.
        series.truncate(500);
        assert_eq!(worked.fit(&plan, &series), 0);
        check(&worked, &series, "fewer bars");
        series.replace_from(500, &all[600..]);
        assert_eq!(
            worked.fit(&plan, &series),
            499,
            "bars that came back at the end are an end like any other"
        );
        check(&worked, &series, "bars back");
        // Other data with the same times and as many bars.
        let mut other = sample_bars(series.len(), 77);
        for (i, bar) in other.iter_mut().enumerate() {
            bar.time = series.time(i);
        }
        let series = Series::from_bars(&other);
        assert_eq!(worked.fit(&plan, &series), 0);
        check(&worked, &series, "other data");
        // No bars, and one bar.
        let empty = Series::from_bars(&[]);
        worked.fit(&plan, &empty);
        assert!(worked.is_empty() && worked.line(&plan, 0).is_empty());
        let one = Series::from_bars(&all[..1]);
        worked.fit(&plan, &one);
        assert_eq!(worked.len(), 1);
        // Another plan for the same bars starts again too.
        let series = Series::from_bars(&all);
        worked.fit(&plan, &series);
        let other_plan = plan_of(|plan, close| plan.add(Step::Mean(close, 3)).unwrap());
        assert_eq!(worked.fit(&other_plan, &series), 0);
    }
}
