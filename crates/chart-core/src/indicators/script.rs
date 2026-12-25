use super::plan::{Field, MOST_LOOK_BACK, Plan, Step};
use rhai::{Array, Dynamic, Engine, EvalAltResult, FLOAT, INT, Scope};
use std::cell::RefCell;
use std::rc::Rc;

/// The longest script, in characters.
pub const MOST_SOURCE: usize = 20_000;
/// The most settings, drawn lines and levels one script may have.
pub const MOST_INPUTS: usize = 12;
pub const MOST_PLOTS: usize = 8;
pub const MOST_LEVELS: usize = 8;
/// How many steps of the script language one run may take.
pub const MOST_SCRIPT_STEPS: u64 = 200_000;
/// The longest name of an indicator, a setting or a line.
const LONGEST_NAME: usize = 40;
/// How deep scripts may use each other: an indicator that uses one that
/// uses another, and so on. A circle stops here.
const MOST_DEPTH: usize = 4;

/// Gives the text of a script by its name: a built-in one, or one of the
/// user. A script that uses another indicator finds it with this.
pub type Library = Rc<dyn Fn(&str) -> Option<String>>;

/// The built-in scripts only, for a script that is checked without the
/// scripts of the user.
pub fn built_in_library() -> Library {
    Rc::new(|name: &str| {
        BUILT_IN
            .iter()
            .find(|script| script.name == name)
            .map(|script| script.source.to_string())
    })
}
/// A short list of what a script has and can use, for the box where the
/// user writes one.
pub const SCRIPT_HELP: &str = "A script has four parts, from top to bottom.

1. What it is       indicator(\"Name\");
                    pane();  or  pane(0, 100);   for a pane of its own
2. Its settings     let length = input(\"Length\", 14, 2, 500);
3. Its lines        open  high  low  close  volume   with  + - * /
                    sma  ema  rma  sum  highest  lowest  stdev   (line, bars)
                    prev(line)  line[1]  change(line)  max  min  abs
                    above(a, b)  below(a, b)  pick(test, yes, no)
                    use_indicator(\"rsi\", [14])[0]   the line of another indicator
4. What is drawn    plot(line);  plot(line, \"Name\", \"#38bdf8\");
                    bars(line);  histogram(line);  level(70);
                    time_profile(30, 36, 70);   TPO: period minutes, rows, value area %";
/// What a script is told when it does not start the way it must.
pub const START_RULE: &str = "Start with indicator(\"Name\").";

/// A built-in indicator: its name in saved files, and its script.
pub struct BuiltIn {
    pub name: &'static str,
    pub source: &'static str,
}

/// The built-in scripts, in the order a menu shows them: the indicators
pub const BUILT_IN: [BuiltIn; 11] = [
    BuiltIn {
        name: "volume",
        source: include_str!("scripts/volume.rhai"),
    },
    BuiltIn {
        name: "sma",
        source: include_str!("scripts/sma.rhai"),
    },
    BuiltIn {
        name: "ema",
        source: include_str!("scripts/ema.rhai"),
    },
    BuiltIn {
        name: "bollinger",
        source: include_str!("scripts/bollinger.rhai"),
    },
    BuiltIn {
        name: "rsi",
        source: include_str!("scripts/rsi.rhai"),
    },
    BuiltIn {
        name: "macd",
        source: include_str!("scripts/macd.rhai"),
    },
    BuiltIn {
        name: "stochastic",
        source: include_str!("scripts/stochastic.rhai"),
    },
    BuiltIn {
        name: "ma_cross",
        source: include_str!("scripts/ma_cross.rhai"),
    },
    BuiltIn {
        name: "breakout",
        source: include_str!("scripts/breakout.rhai"),
    },
    BuiltIn {
        name: "atr",
        source: include_str!("scripts/atr.rhai"),
    },
    BuiltIn {
        name: "tpo",
        source: include_str!("scripts/tpo.rhai"),
    },
];

/// One setting of an indicator, as its script asks for it.
#[derive(Clone, Debug, PartialEq)]
pub struct InputDef {
    pub name: String,
    /// The value it starts with.
    pub start: f64,
    pub least: f64,
    pub most: f64,
    /// True for a setting that is a whole number, like a length in bars.
    pub whole: bool,
}

impl InputDef {
    /// True for a value this setting can have.
    pub fn takes(&self, value: f64) -> bool {
        value.is_finite()
            && value >= self.least
            && value <= self.most
            && (!self.whole || value.fract() == 0.0)
    }
}

/// How a line is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlotKind {
    Line,
    /// Upright bars from 0, in the colors of the candles.
    Bars,
    /// Upright bars from 0, in the color of their own side: one color for
    /// the bars over 0, the other for the bars under it.
    Histogram,
}

/// One drawn line of an indicator.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotDef {
    pub name: String,
    pub kind: PlotKind,
    /// The color the script asks for, as 0xRRGGBB. `None`: the chart picks one.
    pub color: Option<u32>,
}

/// Where an indicator is drawn, and with which scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// Over the price bars, on the price scale.
    Price,
    /// In a pane of its own. The scale fits the values on screen.
    Fit,
    /// In a pane of its own, with a scale from the first number to the second.
    Fixed(f64, f64),
}

/// What running a script gives: everything the chart needs to know about
/// the indicator.
#[derive(Clone, Debug, PartialEq)]
pub struct Described {
    /// The short name on the chart, like "RSI".
    pub title: String,
    pub scale: Scale,
    pub inputs: Vec<InputDef>,
    /// The value each setting had in this run.
    pub values: Vec<f64>,
    pub plots: Vec<PlotDef>,
    pub signals: Vec<(String, usize)>,
    pub levels: Vec<f64>,
    pub plan: Plan,
    /// The TPO profile the script draws, if it draws one.
    pub(crate) profile: Option<crate::profile::Spec>,
}

impl Described {
    /// The name on the chart: the title and the values of the settings,
    /// like "SMA 20" or "MACD 12 26 9".
    pub fn label(&self) -> String {
        let mut label = self.title.clone();
        for value in &self.values {
            label.push(' ');
            label.push_str(&plain_number(*value));
        }
        label
    }

    /// True when the script draws a time profile (TPO).
    pub fn has_profile(&self) -> bool {
        self.profile.is_some()
    }
}

/// A number without needless zeros: 20, 2.5.
pub fn plain_number(value: f64) -> String {
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The first comment of a script: one line that says what the indicator is.
pub fn about_of(source: &str) -> String {
    source
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .and_then(|line| line.strip_prefix("//"))
        .map(|text| text.trim().to_string())
        .unwrap_or_default()
}

/// What a script has said so far, while it runs.
struct Draft {
    plan: Plan,
    title: Option<String>,
    scale: Scale,
    inputs: Vec<InputDef>,
    values: Vec<f64>,
    plots: Vec<PlotDef>,
    strategy: bool,
    signals: Vec<(String, usize)>,
    levels: Vec<f64>,
    profile: Option<crate::profile::Spec>,
    /// The values the user gave the settings, in order.
    given: Vec<f64>,
}

type Shared = Rc<RefCell<Draft>>;
type Fallible<T> = Result<T, Box<EvalAltResult>>;

/// A line of values, as a script holds it: the number of its step in the plan.
#[derive(Clone)]
struct Line {
    step: usize,
}

fn fail<T>(text: impl Into<String>) -> Fallible<T> {
    Err(text.into().into())
}

/// The first rule of the interface: nothing of the chart can be used
/// before the script has said what it is.
fn started(draft: &Shared) -> Fallible<()> {
    if draft.borrow().title.is_none() {
        fail(START_RULE)
    } else {
        Ok(())
    }
}

/// Add a step to the plan and give back the line it makes.
fn line(draft: &Shared, step: Step) -> Fallible<Line> {
    started(draft)?;
    match draft.borrow_mut().plan.add(step) {
        Ok(step) => Ok(Line { step }),
        Err(text) => fail(text),
    }
}

/// A fixed number as a line.
fn number(draft: &Shared, value: f64) -> Fallible<usize> {
    line(draft, Step::Number(value)).map(|line| line.step)
}

/// A number the script gave, whole or not.
fn as_number(value: &Dynamic) -> Option<f64> {
    value
        .as_float()
        .ok()
        .or_else(|| value.as_int().ok().map(|whole| whole as f64))
}

/// The step of a value that is a line or a number.
fn step_of(draft: &Shared, value: Dynamic, what: &str) -> Fallible<usize> {
    if let Some(value) = as_number(&value) {
        return number(draft, value);
    }
    match value.try_cast::<Line>() {
        Some(line) => Ok(line.step),
        None => fail(format!("{what} must be a line or a number.")),
    }
}

/// A length in bars, as a script gave it.
fn length(n: INT) -> usize {
    usize::try_from(n).unwrap_or(0)
}

fn short_name(name: &str, what: &str) -> Fallible<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_NAME {
        return fail(format!(
            "{what} must have a name of 1 to {LONGEST_NAME} letters."
        ));
    }
    Ok(name.to_string())
}

/// A color like "#38bdf8" as a number.
fn color_of(text: &str) -> Fallible<u32> {
    let digits = text.trim().strip_prefix('#').unwrap_or("");
    match (digits.len(), u32::from_str_radix(digits, 16)) {
        (6, Ok(color)) => Ok(color),
        _ => fail(format!(
            "\"{text}\" is not a color. Write it like \"#38bdf8\"."
        )),
    }
}

/// Teach the script language one thing that works with two values, each a
/// line or a number: `+`, `max`, `above` and so on.
fn remember_name(names: &mut Vec<&'static str>, name: &'static str) {
    if name
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
        && !names.contains(&name)
    {
        names.push(name);
    }
}

macro_rules! register_script_fn {
    ($engine:expr, $names:expr, $name:expr, $function:expr) => {{
        let name: &'static str = $name;
        remember_name($names, name);
        ($engine).register_fn(name, $function);
    }};
}

fn two_values(
    engine: &mut Engine,
    names: &mut Vec<&'static str>,
    draft: &Shared,
    name: &'static str,
    make: fn(usize, usize) -> Step,
) {
    let d = draft.clone();
    register_script_fn!(engine, names, name, move |a: Line, b: Line| line(
        &d,
        make(a.step, b.step)
    ));
    let d = draft.clone();
    register_script_fn!(engine, names, name, move |a: Line, b: INT| line(
        &d,
        make(a.step, number(&d, b as f64)?)
    ));
    let d = draft.clone();
    register_script_fn!(engine, names, name, move |a: Line, b: FLOAT| line(
        &d,
        make(a.step, number(&d, b)?)
    ));
    let d = draft.clone();
    register_script_fn!(engine, names, name, move |a: INT, b: Line| line(
        &d,
        make(number(&d, a as f64)?, b.step)
    ));
    let d = draft.clone();
    register_script_fn!(engine, names, name, move |a: FLOAT, b: Line| line(
        &d,
        make(number(&d, a)?, b.step)
    ));
}

/// Teach the script language one thing that looks back over some bars of a
/// line: `sma(x, n)` and so on.
fn over_bars(
    engine: &mut Engine,
    names: &mut Vec<&'static str>,
    draft: &Shared,
    name: &'static str,
    make: fn(usize, usize) -> Step,
) {
    let d = draft.clone();
    register_script_fn!(engine, names, name, move |x: Line, n: INT| line(
        &d,
        make(x.step, length(n))
    ));
}

fn add_input(
    draft: &Shared,
    name: &str,
    start: f64,
    least: f64,
    most: f64,
    whole: bool,
) -> Fallible<f64> {
    started(draft)?;
    let name = short_name(name, "A setting")?;
    let mut draft = draft.borrow_mut();
    if draft.inputs.len() >= MOST_INPUTS {
        return fail(format!("A script may have at most {MOST_INPUTS} settings."));
    }
    if draft.inputs.iter().any(|input| input.name == name) {
        return fail(format!("Two settings have the name \"{name}\"."));
    }
    let input = InputDef {
        name,
        start,
        least,
        most,
        whole,
    };
    if !(least.is_finite() && most.is_finite() && least <= most && input.takes(start)) {
        return fail(format!(
            "The setting \"{}\" must start with a value from its least to its most.",
            input.name
        ));
    }
    // The value the user gave, if it is one this setting can have.
    let value = draft
        .given
        .get(draft.inputs.len())
        .copied()
        .filter(|value| input.takes(*value))
        .unwrap_or(start);
    draft.inputs.push(input);
    draft.values.push(value);
    Ok(value)
}

fn add_plot(
    draft: &Shared,
    x: Line,
    name: &str,
    kind: PlotKind,
    color: Option<u32>,
) -> Fallible<()> {
    started(draft)?;
    let name = if name.trim().is_empty() {
        String::new()
    } else {
        short_name(name, "A line")?
    };
    let mut draft = draft.borrow_mut();
    if draft.plots.len() >= MOST_PLOTS {
        return fail(format!("A script may draw at most {MOST_PLOTS} lines."));
    }
    // Each drawn line has its own place. The same line twice would share one.
    let place = draft.plots.len();
    if draft.plan.show(x.step) != Some(place) {
        return fail("The same line is drawn twice. Draw each line once.");
    }
    draft.plots.push(PlotDef { name, kind, color });
    Ok(())
}

/// The lines of the indicator with the name `name`, worked out with the
/// settings `given`. Its steps are copied into the plan of this script.
fn use_indicator(
    draft: &Shared,
    library: &Library,
    depth: usize,
    name: &str,
    given: &[f64],
) -> Fallible<Array> {
    started(draft)?;
    if depth >= MOST_DEPTH {
        return fail(
            "use_indicator goes too deep. An indicator may use another one, but not in a circle.",
        );
    }
    let Some(source) = library(name) else {
        return fail(format!(
            "use_indicator: there is no indicator with the name \"{name}\"."
        ));
    };
    let used = describe_at(&source, given, library.clone(), depth + 1)
        .map_err(|error| format!("use_indicator(\"{name}\"): {error}"))?;
    if !used.signals.is_empty() {
        return fail("use_indicator requires an indicator.");
    }
    if given.len() > used.inputs.len() {
        return fail(format!(
            "use_indicator(\"{name}\"): it has {} settings, not {}.",
            used.inputs.len(),
            given.len()
        ));
    }
    // A value the indicator cannot take is said, not changed quietly.
    if let Some((input, value)) = used
        .inputs
        .iter()
        .zip(given)
        .find(|(input, value)| !input.takes(**value))
    {
        return fail(format!(
            "use_indicator(\"{name}\"): the setting \"{}\" cannot be {}. It goes from {} to {}.",
            input.name,
            plain_number(*value),
            plain_number(input.least),
            plain_number(input.most)
        ));
    }
    let lines = draft.borrow_mut().plan.absorb(&used.plan);
    match lines {
        Ok(lines) => Ok(lines
            .into_iter()
            .map(|step| Dynamic::from(Line { step }))
            .collect()),
        Err(text) => fail(text),
    }
}

/// The line that is 1 at the bar where `a` goes to the other side of `b`.
/// `side` is `Step::Above` for going over it and `Step::Below` for going under.
fn crossing(
    draft: &Shared,
    a: Dynamic,
    b: Dynamic,
    side: fn(usize, usize) -> Step,
) -> Fallible<Line> {
    let (a, b) = (
        step_of(draft, a, "The first line of a cross")?,
        step_of(draft, b, "The second line of a cross")?,
    );
    let now = line(draft, side(a, b))?;
    let (a_before, b_before) = (
        line(draft, Step::Back(a, 1))?,
        line(draft, Step::Back(b, 1))?,
    );
    let before = line(draft, side(a_before.step, b_before.step))?;
    let not_before = line(draft, Step::Subtract(number(draft, 1.0)?, before.step))?;
    line(draft, Step::Min(now.step, not_before.step))
}

/// The script language, with everything an indicator can use. `library`
/// finds the indicators a script may use, and `depth` says how deep in
/// such uses this script is.
fn add_signal(d: &Shared, label: &str, condition: Line) -> Fallible<()> {
    started(d)?;
    let name = short_name(label, "A signal")?;
    let mut draft = d.borrow_mut();
    if !draft.strategy {
        return fail("Use strategy(...) for signal scripts.");
    }
    if draft.signals.len() >= 8 || draft.signals.iter().any(|(key, _)| *key == name) {
        return fail("Use up to eight signals with distinct names.");
    }
    draft.signals.push((name, condition.step));
    Ok(())
}

fn engine_for(draft: &Shared, library: &Library, depth: usize) -> (Engine, Vec<&'static str>) {
    let mut engine = Engine::new();
    let mut names = Vec::new();
    // A script that never ends, or that builds something huge, is stopped.
    engine.set_max_operations(MOST_SCRIPT_STEPS);
    engine.set_max_call_levels(32);
    engine.set_max_expr_depths(64, 32);
    engine.set_max_string_size(4_000);
    engine.set_max_array_size(2_000);
    engine.set_max_map_size(500);
    engine.disable_symbol("eval");
    engine.on_print(|_| {});
    engine.on_debug(|_, _, _| {});
    engine.register_type_with_name::<Line>("Line");

    two_values(&mut engine, &mut names, draft, "+", Step::Add);
    two_values(&mut engine, &mut names, draft, "-", Step::Subtract);
    two_values(&mut engine, &mut names, draft, "*", Step::Multiply);
    two_values(&mut engine, &mut names, draft, "/", Step::Divide);
    two_values(&mut engine, &mut names, draft, "max", Step::Max);
    two_values(&mut engine, &mut names, draft, "min", Step::Min);
    two_values(&mut engine, &mut names, draft, "above", Step::Above);
    two_values(&mut engine, &mut names, draft, "below", Step::Below);
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "-", move |x: Line| line(
        &d,
        Step::Negate(x.step)
    ));
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "abs", move |x: Line| line(
        &d,
        Step::Abs(x.step)
    ));
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "pick",
        move |test: Dynamic, yes: Dynamic, no: Dynamic| {
            let step = Step::Pick(
                step_of(&d, test, "What pick tests")?,
                step_of(&d, yes, "The first choice of pick")?,
                step_of(&d, no, "The second choice of pick")?,
            );
            line(&d, step)
        }
    );

    over_bars(&mut engine, &mut names, draft, "sma", Step::Mean);
    over_bars(&mut engine, &mut names, draft, "ema", Step::Ema);
    over_bars(&mut engine, &mut names, draft, "rma", Step::Rma);
    over_bars(&mut engine, &mut names, draft, "sum", Step::Sum);
    over_bars(&mut engine, &mut names, draft, "highest", Step::Highest);
    over_bars(&mut engine, &mut names, draft, "lowest", Step::Lowest);
    over_bars(&mut engine, &mut names, draft, "stdev", Step::Spread);
    over_bars(&mut engine, &mut names, draft, "prev", Step::Back);
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "prev", move |x: Line| line(
        &d,
        Step::Back(x.step, 1)
    ));
    let d = draft.clone();
    engine
        .register_indexer_get(move |x: &mut Line, n: INT| line(&d, Step::Back(x.step, length(n))));
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "change", move |x: Line| {
        let before = line(&d, Step::Back(x.step, 1))?;
        line(&d, Step::Subtract(x.step, before.step))
    });
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "change", move |x: Line, n: INT| {
        let before = line(&d, Step::Back(x.step, length(n)))?;
        line(&d, Step::Subtract(x.step, before.step))
    });

    // Another indicator: the list of its lines.
    let (d, lib) = (draft.clone(), library.clone());
    register_script_fn!(
        &mut engine,
        &mut names,
        "use_indicator",
        move |name: &str| use_indicator(&d, &lib, depth, name, &[])
    );
    let (d, lib) = (draft.clone(), library.clone());
    register_script_fn!(
        &mut engine,
        &mut names,
        "use_indicator",
        move |name: &str, settings: Array| -> Fallible<Array> {
            let Some(values) = settings.iter().map(as_number).collect::<Option<Vec<f64>>>() else {
                return fail(
                    "The settings of use_indicator must be numbers, like [14] or [12, 26, 9].",
                );
            };
            use_indicator(&d, &lib, depth, name, &values)
        }
    );

    // Rules: a line that is 1 where something is so, and 0 where not.
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "cross_up",
        move |a: Dynamic, b: Dynamic| crossing(&d, a, b, Step::Above)
    );
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "cross_down",
        move |a: Dynamic, b: Dynamic| crossing(&d, a, b, Step::Below)
    );
    for name in ["both", "&"] {
        let d = draft.clone();
        register_script_fn!(&mut engine, &mut names, name, move |a: Line, b: Line| line(
            &d,
            Step::Min(a.step, b.step)
        ));
    }
    for name in ["either", "|"] {
        let d = draft.clone();
        register_script_fn!(&mut engine, &mut names, name, move |a: Line, b: Line| line(
            &d,
            Step::Max(a.step, b.step)
        ));
    }
    for name in ["not", "!"] {
        let d = draft.clone();
        register_script_fn!(&mut engine, &mut names, name, move |a: Line| line(
            &d,
            Step::Subtract(number(&d, 1.0)?, a.step)
        ));
    }

    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "strategy",
        move |text: &str| -> Fallible<()> {
            let name = short_name(text, "A signal script")?;
            let mut draft = d.borrow_mut();
            if draft.title.is_some() {
                return fail("Declare one indicator or strategy per script.");
            }
            draft.title = Some(name);
            draft.strategy = true;
            Ok(())
        }
    );
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "signal",
        move |label: &str, test: Line| add_signal(&d, label, test)
    );
    // Compatibility with existing condition names. These produce labels only.
    for word in ["buy_when", "sell_when", "close_buy_when", "close_sell_when"] {
        let d = draft.clone();
        register_script_fn!(&mut engine, &mut names, word, move |test: Line| add_signal(
            &d, word, test
        ));
    }
    let d = draft.clone();
    // The first line of every script: what it is, and its short name.
    register_script_fn!(
        &mut engine,
        &mut names,
        "indicator",
        move |text: &str| -> Fallible<()> {
            let name = short_name(text, "An indicator")?;
            let mut draft = d.borrow_mut();
            if draft.title.is_some() {
                return fail("indicator(...) says what the script is. It can be there only once.");
            }
            draft.title = Some(name);
            Ok(())
        }
    );
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "pane", move || -> Fallible<()> {
        started(&d)?;
        d.borrow_mut().scale = Scale::Fit;
        Ok(())
    });
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "pane", move |low: Dynamic,
                                                               high: Dynamic|
          -> Fallible<()> {
        started(&d)?;
        match (as_number(&low), as_number(&high)) {
            (Some(low), Some(high)) if low.is_finite() && high.is_finite() && low < high => {
                d.borrow_mut().scale = Scale::Fixed(low, high);
                Ok(())
            }
            _ => fail("pane needs two numbers: the lowest value of its scale, then the highest."),
        }
    });

    // A setting that is a whole number, and one that is not. Each with and
    // without its least and its most.
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "input",
        move |name: &str, start: INT| -> Fallible<INT> {
            Ok(add_input(&d, name, start as f64, 1.0, MOST_LOOK_BACK as f64, true)? as INT)
        }
    );
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "input",
        move |name: &str, start: INT, least: INT, most: INT| -> Fallible<INT> {
            Ok(add_input(&d, name, start as f64, least as f64, most as f64, true)? as INT)
        }
    );
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "input",
        move |name: &str, start: FLOAT| add_input(&d, name, start, -1e9, 1e9, false)
    );
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "input", move |name: &str,
                                                                start: FLOAT,
                                                                least: Dynamic,
                                                                most: Dynamic|
          -> Fallible<
        FLOAT,
    > {
        match (as_number(&least), as_number(&most)) {
            (Some(least), Some(most)) => add_input(&d, name, start, least, most, false),
            _ => fail("The least and the most of a setting must be numbers."),
        }
    });

    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "plot", move |x: Line| add_plot(
        &d,
        x,
        "",
        PlotKind::Line,
        None
    ));
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "plot",
        move |x: Line, name: &str| add_plot(&d, x, name, PlotKind::Line, None)
    );
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "plot",
        move |x: Line, name: &str, color: &str| add_plot(
            &d,
            x,
            name,
            PlotKind::Line,
            Some(color_of(color)?)
        )
    );
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "bars", move |x: Line| add_plot(
        &d,
        x,
        "",
        PlotKind::Bars,
        None
    ));
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "bars",
        move |x: Line, name: &str| add_plot(&d, x, name, PlotKind::Bars, None)
    );
    let d = draft.clone();
    register_script_fn!(&mut engine, &mut names, "histogram", move |x: Line| {
        add_plot(&d, x, "", PlotKind::Histogram, None)
    });
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "histogram",
        move |x: Line, name: &str| add_plot(&d, x, name, PlotKind::Histogram, None)
    );
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "level",
        move |value: Dynamic| -> Fallible<()> {
            started(&d)?;
            let Some(value) = as_number(&value).filter(|value| value.is_finite()) else {
                return fail("level needs a number.");
            };
            let mut draft = d.borrow_mut();
            if draft.levels.len() >= MOST_LEVELS {
                return fail(format!("A script may mark at most {MOST_LEVELS} levels."));
            }
            draft.levels.push(value);
            Ok(())
        }
    );
    let d = draft.clone();
    register_script_fn!(
        &mut engine,
        &mut names,
        "time_profile",
        move |minutes: Dynamic, rows: Dynamic, area: Dynamic| -> Fallible<()> {
            started(&d)?;
            let whole = |value: f64| value.fract() == 0.0;
            let Some(minutes) = as_number(&minutes)
                .filter(|n| (1.0..=1440.0).contains(n) && whole(*n) && 1440.0 % n == 0.0)
            else {
                return fail(
                    "Use a whole number of minutes that fits evenly into a day, like 15, 30 or 60.",
                );
            };
            let Some(rows) = as_number(&rows).filter(|n| (4.0..=120.0).contains(n) && whole(*n))
            else {
                return fail("Use 4 to 120 rows.");
            };
            let Some(area) = as_number(&area).filter(|n| (1.0..=100.0).contains(n)) else {
                return fail("Use a value area from 1 to 100 percent.");
            };
            let mut draft = d.borrow_mut();
            if draft.profile.is_some() {
                return fail("A script draws at most one profile.");
            }
            draft.profile = Some(crate::profile::Spec {
                minutes: minutes as i64,
                rows: rows as usize,
                area,
            });
            Ok(())
        }
    );
    (engine, names)
}

/// A mistake in a script in plain words, with its line first: "Line 2: no
/// function “smaa”. Did you mean sma?".
fn plain_error(mut error: Box<EvalAltResult>, names: &[&str]) -> String {
    let at = error.take_position();
    let text = match &*error {
        // The engine writes the call with its kinds of values: "smaa (Line, i64)".
        EvalAltResult::ErrorFunctionNotFound(call, _) => {
            let name = call.split([' ', '(']).next().unwrap_or(call);
            match closest_name(name, names) {
                Some(near) => format!("no function “{name}”. Did you mean {near}?"),
                None => format!("no function “{name}”."),
            }
        }
        _ => error.to_string(),
    };
    match at.line() {
        Some(line) => format!("Line {line}: {text}"),
        None => text,
    }
}

/// The name a script can call that is nearest to `name`: at most two
/// letters added, taken away or changed. `None` when no name is that near.
fn closest_name<'a>(name: &str, names: &'a [&str]) -> Option<&'a str> {
    names
        .iter()
        .copied()
        .filter(|known| *known != name)
        .map(|known| (letters_apart(name, known), known))
        .filter(|(apart, _)| *apart <= 2)
        .min_by_key(|(apart, known)| (*apart, known.len()))
        .map(|(_, known)| known)
}

/// How many letters must be added, taken away or changed to make one word
/// out of the other.
fn letters_apart(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let mut last: Vec<usize> = (0..=other.len()).collect();
    for (i, a) in one.chars().enumerate() {
        let mut now = vec![i + 1];
        for (j, b) in other.iter().enumerate() {
            now.push(
                (last[j] + usize::from(a != *b))
                    .min(last[j + 1] + 1)
                    .min(now[j] + 1),
            );
        }
        last = now;
    }
    last[other.len()]
}

/// Run a script and give back what it describes. `given` holds the values
/// the user gave the settings, in the order the script asks for them. A
/// value that is missing, or that the setting cannot have, is replaced by
/// the starting value. An error says in plain words what is wrong, with
/// the line of the script where that can be told.
pub fn describe(source: &str, given: &[f64]) -> Result<Described, String> {
    describe_with(source, given, built_in_library())
}

/// The same as [`describe`], for a script that may use the indicators of
/// `library`: the built-in ones and the ones of the user.
pub fn describe_with(source: &str, given: &[f64], library: Library) -> Result<Described, String> {
    describe_at(source, given, library, 0)
}

fn describe_at(
    source: &str,
    given: &[f64],
    library: Library,
    depth: usize,
) -> Result<Described, String> {
    if source.chars().count() > MOST_SOURCE {
        return Err(format!(
            "The script is too long. It may have at most {MOST_SOURCE} characters."
        ));
    }
    let draft: Shared = Rc::new(RefCell::new(Draft {
        plan: Plan::new(),
        title: None,
        scale: Scale::Price,
        inputs: Vec::new(),
        values: Vec::new(),
        plots: Vec::new(),
        strategy: false,
        signals: Vec::new(),
        levels: Vec::new(),
        profile: None,
        given: given.to_vec(),
    }));
    let run = {
        let (engine, names) = engine_for(&draft, &library, depth);
        let mut scope = Scope::new();
        for (name, field) in [
            ("open", Field::Open),
            ("high", Field::High),
            ("low", Field::Low),
            ("close", Field::Close),
            ("volume", Field::Volume),
        ] {
            let step = draft.borrow_mut().plan.add(Step::Field(field))?;
            scope.push_constant(name, Line { step });
        }
        engine
            .run_with_scope(&mut scope, source)
            .map_err(|error| plain_error(error, &names))
        // The engine and the lines of the script end here. Only the draft is left.
    };
    run?;
    let mut draft = Rc::try_unwrap(draft)
        .map_err(|_| "The script kept a line it should have let go.".to_string())?
        .into_inner();
    let Some(title) = draft.title else {
        return Err(START_RULE.to_string());
    };
    if draft.strategy && draft.signals.is_empty() {
        return Err("A strategy requires a signal condition.".into());
    }
    // Allocate signal columns after plot columns so plot indices stay stable.
    for (_, step) in &mut draft.signals {
        *step = draft.plan.show(*step).ok_or("Invalid signal")?;
    }
    if !draft.strategy && draft.plots.is_empty() && draft.profile.is_none() {
        return Err("An indicator must draw at least one plot.".into());
    }
    if draft.profile.is_some() && (draft.scale != Scale::Price || draft.strategy) {
        return Err("time_profile(...) draws over the price chart. Leave out pane() and use indicator(...).".into());
    }
    if draft.scale == Scale::Price && draft.plots.iter().any(|plot| plot.kind != PlotKind::Line) {
        return Err(
            "bars(...) and histogram(...) need a pane of their own. Add pane() to the script."
                .to_string(),
        );
    }
    // A line with no name gets the title, or the title and its place.
    let many = draft.plots.len() > 1;
    let plots = draft
        .plots
        .into_iter()
        .enumerate()
        .map(|(place, plot)| PlotDef {
            name: if !plot.name.is_empty() {
                plot.name
            } else if many {
                format!("{title} {}", place + 1)
            } else {
                title.clone()
            },
            ..plot
        })
        .collect();
    Ok(Described {
        title,
        scale: draft.scale,
        inputs: draft.inputs,
        values: draft.values,
        plots,
        levels: draft.levels,
        plan: draft.plan,
        signals: draft.signals,
        profile: draft.profile,
    })
}
