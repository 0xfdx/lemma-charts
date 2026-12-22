pub mod plan;
pub mod script;
mod templates;

use crate::chart::Chart;
use crate::json::{Fields, list_of, text};
use crate::scene::{Color, LabelKind, Scene, mix, with_alpha};
use crate::ticks::{format_price, nice_step};
use crate::view::TIME_AXIS_H;
use plan::Worked;
use script::{
    BUILT_IN, Described, Library, PlotKind, SCRIPT_HELP, Scale, about_of, describe_with,
    plain_number,
};

/// The most indicators one chart holds.
pub const MOST_INDICATORS: usize = 12;
/// The most panes under the price pane.
pub const MOST_PANES: usize = 4;
/// The most scripts of the user that a chart keeps.
pub const MOST_SCRIPTS: usize = 40;
/// The longest name of a script of the user.
pub const LONGEST_SCRIPT_NAME: usize = 40;
/// The widest line, in layout pixels. The thinnest is 1.
pub const WIDTH_MOST: u8 = 4;
/// The colors a line can get with one press. A new line gets the first
/// one that no other line has.
pub const INDICATOR_PALETTE: [u32; 8] = [
    0x38BDF8, 0xFACC15, 0xFB923C, 0x2DD4BF, 0xA3E635, 0xF472B6, 0xC4B5FD, 0xE5E7EB,
];
/// What the box for a new script of the user starts with.
pub const EXAMPLE_SCRIPT: &str = "// My indicator: say in one line what it shows.\nindicator(\"Mine\");\nlet length = input(\"Length\", 10, 2, 500);\nplot(sma(close, length));\n";

/// How much of the chart height one lower pane takes, and how much all of
/// them may take together. So the price pane always keeps a good part.
const PANE_SHARE: f64 = 0.22;
const PANES_SHARE_MOST: f64 = 0.60;
/// Room at the top of a lower pane for its name, in layout pixels.
const PANE_NAME_ROOM: f64 = 24.0;
/// The part of the price pane, from its bottom, where the indicators that
/// were moved over the price chart are drawn.
const OVERLAY_SHARE: f64 = 0.25;
/// Empty room over and under the lines of a pane, in layout pixels.
const PANE_PAD: f64 = 8.0;
/// How strong the color of a bar of an indicator is next to the ground.
const BAR_STRENGTH: f32 = 0.38;

/// Where the names start, and how far apart two names are, in layout pixels.
const NAME_LEFT: f64 = 12.0;
const NAME_STEP: f64 = 20.0;

/// The color and the width of one drawn line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// The color, as 0xRRGGBB.
    pub color: u32,
    /// The width in layout pixels.
    pub width: u8,
}

impl Look {
    fn ok(self) -> bool {
        self.color <= 0xFF_FFFF && (1..=WIDTH_MOST).contains(&self.width)
    }
}

/// The settings of one indicator. This is what is saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndicatorSpec {
    /// The name of its script: a built-in one like "sma", or one of the user.
    pub script: String,
    /// The value of each setting of the script, in the order the script asks for them.
    pub inputs: Vec<f64>,
    /// The look of each drawn line, in the order the script draws them.
    pub looks: Vec<Look>,
    /// The pane it is in, for an indicator that has a pane. Indicators with
    /// the same number share a pane. 0 is over the price chart. `None` is
    /// a pane of its own, and is always so for one that is drawn on the
    /// price scale, like a moving average.
    pub pane: Option<u32>,
}

/// The most pane numbers a saved file may use.
const MOST_PANE_NUMBER: u32 = 10_000;

/// Where an indicator with a pane can be put.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A pane of its own, under the others.
    Own,
    /// A pane of its own, over the others, right under the price pane.
    OwnTop,
    /// Over the price chart, in its lower part.
    Price,
    /// Into the pane of the indicator with this number.
    With(u32),
}

impl Place {
    /// A place as a page names it: "own", "price" or "with:3".
    pub fn parse(text: &str) -> Option<Place> {
        match text {
            "own" => Some(Place::Own),
            "own-top" => Some(Place::OwnTop),
            "price" => Some(Place::Price),
            _ => text.strip_prefix("with:")?.parse().ok().map(Place::With),
        }
    }

    pub fn id(self) -> String {
        match self {
            Place::Own => "own".to_string(),
            Place::OwnTop => "own-top".to_string(),
            Place::Price => "price".to_string(),
            Place::With(id) => format!("with:{id}"),
        }
    }
}

/// True for settings that a saved file may hold: not too many of anything,
/// and every number a real number. The chart checks the rest when it puts
/// them on, because only the script knows which values it can take.
pub fn specs_ok(specs: &[IndicatorSpec]) -> bool {
    specs.len() <= MOST_INDICATORS
        && specs.iter().all(|spec| {
            script_name_ok(&spec.script)
                && spec.inputs.len() <= script::MOST_INPUTS
                && spec.inputs.iter().all(|value| value.is_finite())
                && spec.looks.len() <= script::MOST_PLOTS
                && spec.looks.iter().all(|look| look.ok())
                && spec.pane.is_none_or(|pane| pane <= MOST_PANE_NUMBER)
        })
}

/// Several saved lists as one list: every indicator of any of them, each
/// one once.
///
/// Until 2026-12-10 a market kept a list for each bar length on its own.
/// Now it keeps one list, so nothing goes away when the bar length
/// changes. This brings the lists of such an older file together.
///
/// Two entries are the same indicator when they have the same script and
/// the same values of its settings. The first one is kept, with its looks.
/// Indicators that shared a pane in one list still share it. Panes of two
/// lists are not put together. The list holds no more than a chart can.
pub fn together(lists: &[Vec<IndicatorSpec>]) -> Vec<IndicatorSpec> {
    let mut all: Vec<IndicatorSpec> = Vec::new();
    let mut panes = 0;
    for specs in lists {
        // The pane numbers of this list, and the numbers they get in the one list.
        let mut moved: Vec<(u32, u32)> = Vec::new();
        for spec in specs {
            if all.len() >= MOST_INDICATORS {
                return all;
            }
            if all
                .iter()
                .any(|kept| kept.script == spec.script && kept.inputs == spec.inputs)
            {
                continue;
            }
            let pane = match spec.pane {
                None | Some(0) => spec.pane,
                Some(old) => Some(match moved.iter().find(|(from, _)| *from == old) {
                    Some((_, to)) => *to,
                    None => {
                        panes += 1;
                        moved.push((old, panes));
                        panes
                    }
                }),
            };
            all.push(IndicatorSpec {
                pane,
                ..spec.clone()
            });
        }
    }
    all
}

/// A script that the user wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomScript {
    pub name: String,
    pub text: String,
}

/// True for a name a script may have.
pub fn script_name_ok(name: &str) -> bool {
    !name.is_empty()
        && name == name.trim()
        && name.chars().count() <= LONGEST_SCRIPT_NAME
        && !name.chars().any(char::is_control)
}

/// True for scripts that a saved library may hold.
pub fn scripts_ok(scripts: &[CustomScript]) -> bool {
    scripts.len() <= MOST_SCRIPTS
        && scripts.iter().enumerate().all(|(place, one)| {
            script_name_ok(&one.name)
                && one.text.chars().count() <= script::MOST_SOURCE
                && !BUILT_IN.iter().any(|built_in| built_in.name == one.name)
                && !scripts[..place].iter().any(|other| other.name == one.name)
        })
}

/// One indicator on the chart.
struct OnChart {
    /// The number a page names it by.
    id: u32,
    spec: IndicatorSpec,
    /// What its script said, with the settings it has.
    described: Described,
    /// Its values for the bars of the chart.
    worked: Worked,
    /// The number of its pane. Indicators with the same number share a
    /// pane. 0 is over the price chart. It means nothing for one that is
    /// drawn on the price scale.
    group: u32,
}

impl OnChart {
    /// True for one that has a pane: one that says `pane()` in its script.
    fn has_pane(&self) -> bool {
        self.described.scale != Scale::Price
    }

    fn movable(&self) -> bool {
        self.has_pane()
    }

    /// True for one that is in a pane under the price pane.
    fn in_pane(&self) -> bool {
        self.has_pane() && self.group != 0
    }

    /// True for one with a pane that was moved over the price chart.
    fn over_price(&self) -> bool {
        self.has_pane() && self.group == 0
    }

    /// Put it into a pane, and write that down in its settings.
    fn seat(&mut self, group: u32) {
        self.group = if self.has_pane() { group } else { 0 };
        self.spec.pane = self.has_pane().then_some(self.group);
    }

    fn has_bars(&self) -> bool {
        self.described
            .plots
            .iter()
            .any(|plot| plot.kind != PlotKind::Line)
    }
}

/// The indicators of a chart.
#[derive(Default)]
pub(crate) struct Indicators {
    list: Vec<OnChart>,
    /// The scripts of the user.
    scripts: Vec<CustomScript>,
    last_id: u32,
    /// Settings that are tried out on one indicator. They are drawn in
    /// place of its own, but not kept until the user says so.
    trial: Option<OnChart>,
    /// The list changed since the page last asked. The page then saves it.
    changed: bool,
    /// The same for the scripts of the user.
    scripts_changed: bool,
    /// The bar whose values the names show: the one under the pointer, or the newest.
    shown_bar: Option<usize>,
    /// Messages for the user, until the page takes them.
    pub(crate) notices: Vec<String>,
    /// The last pane number that was given out.
    last_group: u32,
    /// The indicator whose name is dragged, and where it would go now.
    drag: Option<(u32, Option<Place>)>,
}

impl Indicators {
    /// The scripts there are, built in and of the user, by name. A script
    /// that uses another indicator finds it here.
    fn library(&self) -> Library {
        Self::library_of(self.scripts.clone())
    }

    /// The built-in scripts and these scripts of the user, by name.
    fn library_of(own: Vec<CustomScript>) -> Library {
        std::rc::Rc::new(move |name: &str| {
            BUILT_IN
                .iter()
                .find(|script| script.name == name)
                .map(|script| script.source.to_string())
                .or_else(|| {
                    own.iter()
                        .find(|script| script.name == name)
                        .map(|script| script.text.clone())
                })
        })
    }

    /// Run a script with the scripts there are.
    fn describe(&self, source: &str, given: &[f64]) -> Result<Described, String> {
        describe_with(source, given, self.library())
    }

    /// Run a script the way it will run once it is kept under `name`. A
    /// script it uses then sees this new text under that name, not the old
    /// one. So a script that uses itself, or two scripts that use each
    /// other, are found before anything is kept.
    fn describe_as(&self, name: &str, source: &str) -> Result<Described, String> {
        let mut scripts = self.scripts.clone();
        match scripts.iter_mut().find(|script| script.name == name) {
            Some(script) => script.text = source.to_string(),
            None => scripts.push(CustomScript {
                name: name.to_string(),
                text: source.to_string(),
            }),
        }
        describe_with(source, &[], Self::library_of(scripts))
    }

    /// The text of a script, built in or of the user.
    fn source_of(&self, name: &str) -> Option<&str> {
        BUILT_IN
            .iter()
            .find(|script| script.name == name)
            .map(|script| script.source)
            .or_else(|| {
                self.scripts
                    .iter()
                    .find(|script| script.name == name)
                    .map(|script| script.text.as_str())
            })
    }

    /// Run the script of some settings and make an indicator of it. A
    /// setting or a look that is missing, or that the script cannot take,
    /// gets its starting value. A line with no color gets the first color
    /// of the palette that no other line has.
    fn make(&self, id: u32, spec: &IndicatorSpec) -> Result<OnChart, String> {
        let Some(source) = self.source_of(&spec.script) else {
            return Err(format!(
                "There is no indicator with the name \"{}\".",
                spec.script
            ));
        };
        let described = self.describe(source, &spec.inputs)?;
        let mut taken: Vec<u32> = self
            .list
            .iter()
            .filter(|other| other.id != id)
            .flat_map(|other| {
                other
                    .spec
                    .looks
                    .iter()
                    .zip(&other.described.plots)
                    .filter(|(_, plot)| plot.kind == PlotKind::Line)
                    .map(|(look, _)| look.color)
            })
            .collect();
        let mut looks = Vec::new();
        for (place, plot) in described.plots.iter().enumerate() {
            let look = if plot.kind != PlotKind::Line {
                // Bars have the colors of the candles, or of their side of 0.
                Look { color: 0, width: 1 }
            } else if let Some(given) = spec.looks.get(place).copied().filter(|look| look.ok()) {
                given
            } else {
                let free = INDICATOR_PALETTE
                    .into_iter()
                    .find(|color| !taken.contains(color))
                    .unwrap_or(INDICATOR_PALETTE[taken.len() % INDICATOR_PALETTE.len()]);
                Look {
                    color: plot.color.unwrap_or(free),
                    width: 1,
                }
            };
            if plot.kind == PlotKind::Line {
                taken.push(look.color);
            }
            looks.push(look);
        }
        let spec = IndicatorSpec {
            script: spec.script.clone(),
            inputs: described.values.clone(),
            looks,
            pane: None,
        };
        Ok(OnChart {
            id,
            spec,
            described,
            worked: Worked::default(),
            group: 0,
        })
    }

    /// The numbers of the panes under the price pane, from the top one
    /// down. A pane is where its first indicator is in the list.
    fn lower_groups(&self) -> Vec<u32> {
        let mut groups = Vec::new();
        for indicator in self.list.iter().filter(|indicator| indicator.in_pane()) {
            if !groups.contains(&indicator.group) {
                groups.push(indicator.group);
            }
        }
        groups
    }

    /// The names of the indicators in one pane, like "RSI 14 and Stoch 14 3 3".
    fn names_in(&self, group: u32, without: u32) -> String {
        let names: Vec<String> = self
            .list
            .iter()
            .filter(|indicator| {
                indicator.has_pane() && indicator.group == group && indicator.id != without
            })
            .map(|indicator| indicator.described.label())
            .collect();
        match names.len() {
            0 => String::new(),
            1 => names[0].clone(),
            n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
        }
    }

    /// Give a new indicator its pane. `wanted` is the pane it should be in,
    /// or `None` for a pane of its own. When there is no room for one more
    /// pane, it goes into the last one. Then the answer is a message that
    /// says so.
    fn seat_new(&mut self, made: &mut OnChart, wanted: Option<u32>) -> Option<String> {
        if !made.has_pane() {
            made.seat(0);
            return None;
        }
        let groups = self.lower_groups();
        match wanted {
            Some(group) if group == 0 || groups.contains(&group) => {
                made.seat(group);
                None
            }
            _ if groups.len() < MOST_PANES => {
                self.last_group += 1;
                made.seat(self.last_group);
                None
            }
            _ => {
                let last = *groups.last()?;
                made.seat(last);
                Some(format!(
                    "There is room for {MOST_PANES} panes under the chart. {} is put into the pane of {}. Its settings can move it.",
                    made.described.label(),
                    self.names_in(last, made.id)
                ))
            }
        }
    }
}

/// A lower pane: which indicator it holds, and its rows in real pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pane {
    /// The place of the indicator in the list.
    pub slot: usize,
    pub top: f64,
    pub bottom: f64,
}

/// How the values of a lower pane turn into pixel rows.
#[derive(Clone, Copy, Debug)]
struct PaneScale {
    /// The value at the row `first`, and the value at the row `last`.
    high: f64,
    low: f64,
    first: f64,
    last: f64,
    /// True for a fixed scale, like 0 to 100. It only names its levels.
    fixed: bool,
}

/// How much bigger the range of two indicators together may be than the
/// smaller of their own two ranges, for them to share one scale.
const SHARE_MOST: f64 = 10.0;

/// The values of one indicator, or of a group of them, on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach {
    low: f64,
    high: f64,
    /// True when every one of them has a fixed scale.
    fixed: bool,
    /// True when one of them draws bars.
    bars: bool,
}

impl Reach {
    /// How far the values go. A flat line still counts as a small height.
    fn span(&self) -> f64 {
        (self.high - self.low)
            .max(self.high.abs().max(self.low.abs()) * 0.01)
            .max(1e-12)
    }

    fn with(&self, other: &Reach) -> Reach {
        Reach {
            low: self.low.min(other.low),
            high: self.high.max(other.high),
            fixed: self.fixed && other.fixed,
            bars: self.bars || other.bars,
        }
    }

    /// True when the two are of a similar size and sit close together, so
    /// one scale shows both well.
    fn fits_with(&self, other: &Reach) -> bool {
        self.with(other).span() <= SHARE_MOST * self.span().min(other.span())
    }
}

impl PaneScale {
    fn row(&self, value: f64) -> f64 {
        self.first + (self.high - value) / (self.high - self.low) * (self.last - self.first)
    }

    fn value_at(&self, row: f64) -> f64 {
        self.high - (row - self.first) / (self.last - self.first) * (self.high - self.low)
    }
}

/// A number in a short form: 950, 1.25K, 3.4M, 2.01B.
pub fn short_number(value: f64) -> String {
    if !value.is_finite() {
        return "—".to_string();
    }
    let size = value.abs();
    let (shown, unit) = if size >= 1e9 {
        (value / 1e9, "B")
    } else if size >= 1e6 {
        (value / 1e6, "M")
    } else if size >= 1e3 {
        (value / 1e3, "K")
    } else {
        (value, "")
    };
    let mut number = format!("{shown:.2}");
    if number.contains('.') {
        number = number
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
    }
    format!("{number}{unit}")
}

/// A color number like 0x38BDF8 as a color to draw with.
fn solid(color: u32) -> Color {
    [
        ((color >> 16) & 0xFF) as f32 / 255.0,
        ((color >> 8) & 0xFF) as f32 / 255.0,
        (color & 0xFF) as f32 / 255.0,
        1.0,
    ]
}

/// One straight piece of a line, cut to the columns from 0 to `right` and
/// to the rows from `top` to `bottom`. It is built from small rectangles,
/// one for each layout pixel along its longer side. `strip` is the size of
/// a layout pixel in real pixels.
#[allow(clippy::too_many_arguments)]
fn piece(
    scene: &mut Scene,
    a: (f64, f64),
    b: (f64, f64),
    thickness: f64,
    strip: f64,
    right: f64,
    top: f64,
    bottom: f64,
    color: Color,
) {
    // Cut it to the area first. `from` and `to` are parts of the way from
    // `a` to `b`. A value far outside the pane must not cost any work.
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (start, change, low, high) in [(a.0, dx, 0.0, right), (a.1, dy, top, bottom)] {
        if change == 0.0 {
            if start < low || start > high {
                return;
            }
        } else {
            let (one, other) = ((low - start) / change, (high - start) / change);
            from = from.max(one.min(other));
            to = to.min(one.max(other));
        }
    }
    if from.is_nan() || to.is_nan() || from > to {
        return;
    }
    let (mut a, mut b) = (
        (a.0 + dx * from, a.1 + dy * from),
        (a.0 + dx * to, a.1 + dy * to),
    );
    let half = thickness * 0.5;
    let sideways = (b.0 - a.0).abs() >= (b.1 - a.1).abs();
    // Go from left to right, or from the top down.
    if (sideways && b.0 < a.0) || (!sideways && b.1 < a.1) {
        std::mem::swap(&mut a, &mut b);
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let longer = if sideways { dx } else { dy };
    let steps = (longer / strip).ceil().max(1.0) as usize;
    let size = longer / steps as f64;
    for i in 0..steps {
        let middle = (i as f64 + 0.5) / steps as f64;
        if sideways {
            let row = a.1 + dy * middle;
            let (first, last) = ((row - half).max(top), (row + half).min(bottom));
            if last > first {
                scene.rect(
                    a.0 + size * i as f64,
                    first,
                    size.max(0.0),
                    last - first,
                    color,
                );
            }
        } else {
            let column = a.0 + dx * middle;
            let (first, last) = ((column - half).max(0.0), (column + half).min(right));
            if last > first {
                scene.rect(
                    first,
                    a.1 + size * i as f64,
                    last - first,
                    size.max(0.0),
                    color,
                );
            }
        }
    }
}

impl Chart {
    // ---- The scripts ----

    /// The scripts of the user.
    pub fn scripts(&self) -> &[CustomScript] {
        &self.indicators.scripts
    }

    /// Keep a script of the user under this name, or put a new text in
    /// place of the one it has. The script is run once to check it. An
    /// error says in plain words what is wrong, and nothing is kept.
    /// Indicators on the chart that use the script get the new text.
    pub fn set_script(&mut self, name: &str, source: &str) -> Result<(), String> {
        if self.read_only() {
            return Err("Chart is read-only".to_string());
        }
        let name = name.trim();
        if !script_name_ok(name) {
            return Err(format!(
                "A script needs a name of 1 to {LONGEST_SCRIPT_NAME} letters."
            ));
        }
        if BUILT_IN
            .iter()
            .any(|built_in| built_in.name.eq_ignore_ascii_case(name))
        {
            return Err(format!(
                "\"{name}\" is the name of a built-in indicator. Pick another name."
            ));
        }
        self.indicators.describe_as(name, source)?;
        let scripts = &mut self.indicators.scripts;
        match scripts.iter().position(|script| script.name == name) {
            Some(place) => scripts[place].text = source.to_string(),
            None if scripts.len() >= MOST_SCRIPTS => {
                return Err(format!(
                    "The chart keeps at most {MOST_SCRIPTS} scripts. Remove one first."
                ));
            }
            None => scripts.push(CustomScript {
                name: name.to_string(),
                text: source.to_string(),
            }),
        }
        self.indicators.scripts_changed = true;
        self.remake_indicators_of(name);
        Ok(())
    }

    /// Take a script of the user out of the library, and its indicators
    /// off the chart. False if there is none with this name.
    pub fn remove_script(&mut self, name: &str) -> bool {
        if self.read_only() {
            return false;
        }
        let Some(place) = self
            .indicators
            .scripts
            .iter()
            .position(|script| script.name == name)
        else {
            return false;
        };
        self.indicators.scripts.remove(place);
        self.indicators.scripts_changed = true;
        self.remake_indicators_of(name);
        true
    }

    /// Put these scripts in place of the library. This is for bringing a
    /// saved library back. False, and nothing changes, if it cannot be one.
    /// A script that does not run is kept, so the user can mend it.
    pub fn set_scripts(&mut self, scripts: &[CustomScript]) -> bool {
        if !scripts_ok(scripts) {
            return false;
        }
        if self.read_only() {
            return false;
        }
        self.indicators.scripts = scripts.to_vec();
        true
    }

    /// True once after the user changed a script. A page then saves the library.
    pub fn take_scripts_changed(&mut self) -> bool {
        !self.read_only() && std::mem::take(&mut self.indicators.scripts_changed)
    }

    /// Make the indicators of one script again, after its text changed. The
    /// other scripts of the user are made again too, because one of them
    /// may use this one. An indicator whose script is gone, or does not
    /// run any more, comes off, with a message.
    fn remake_indicators_of(&mut self, script: &str) {
        self.indicators.trial = None;
        let mut slot = 0;
        while slot < self.indicators.list.len() {
            let name = &self.indicators.list[slot].spec.script;
            if name != script && BUILT_IN.iter().any(|built_in| built_in.name == name) {
                slot += 1;
                continue;
            }
            let (id, spec, group) = (
                self.indicators.list[slot].id,
                self.indicators.list[slot].spec.clone(),
                self.indicators.list[slot].group,
            );
            self.indicators.changed = true;
            match self.indicators.make(id, &spec) {
                Ok(mut made) => {
                    // It keeps its pane. A script that has a pane now, and
                    // had none before, gets one.
                    let before = self.indicators.list.remove(slot);
                    let wanted = before.has_pane().then_some(group);
                    if let Some(message) = self.indicators.seat_new(&mut made, wanted) {
                        self.indicators.notices.push(message);
                    }
                    self.indicators.list.insert(slot, made);
                    slot += 1;
                }
                Err(error) => {
                    let gone = self.indicators.list.remove(slot);
                    // The script that was taken away is gone with its indicators. That needs no message.
                    if gone.spec.script != script {
                        self.indicators.notices.push(format!(
                            "{} is taken off the chart. {error}",
                            gone.described.label()
                        ));
                    }
                }
            }
        }
        self.sync_panes();
    }

    // ---- The list ----

    /// The settings of all indicators on the chart, in the order they were
    /// added. This is what is saved.
    pub fn indicator_specs(&self) -> Vec<IndicatorSpec> {
        // The pane numbers are written as 1, 2, 3 from the top pane down.
        let groups = self.indicators.lower_groups();
        self.indicators
            .list
            .iter()
            .map(|indicator| {
                let pane = indicator.has_pane().then(|| {
                    groups
                        .iter()
                        .position(|group| *group == indicator.group)
                        .map_or(0, |place| place as u32 + 1)
                });
                IndicatorSpec {
                    pane,
                    ..indicator.spec.clone()
                }
            })
            .collect()
    }

    /// The numbers a page names the indicators by, in the same order.
    pub fn indicator_ids(&self) -> Vec<u32> {
        self.indicators
            .list
            .iter()
            .map(|indicator| indicator.id)
            .collect()
    }

    /// Put an indicator on the chart, with the starting settings of its
    /// script. `script` is the name of a built-in script like "sma", or of
    /// one of the user. Returns the number of the indicator. `None`, with
    /// a message for the user, when it cannot be put on.
    pub fn add_indicator(&mut self, script: &str) -> Option<u32> {
        if self.read_only() {
            return None;
        }
        let id = self.indicators.last_id + 1;
        let made = self.indicators.make(
            id,
            &IndicatorSpec {
                script: script.to_string(),
                ..IndicatorSpec::default()
            },
        );
        let list = &self.indicators.list;
        let refused = match &made {
            Err(error) => Some(error.clone()),
            Ok(_) if list.len() >= MOST_INDICATORS => Some(format!(
                "The chart holds at most {MOST_INDICATORS} indicators. Remove one first."
            )),
            // An indicator with no settings looks the same every time. Twice is one too many.
            Ok(made)
                if made.described.inputs.is_empty()
                    && list
                        .iter()
                        .any(|other| other.spec.script == made.spec.script) =>
            {
                Some(format!("{} is on the chart already.", made.described.title))
            }
            Ok(_) => None,
        };
        if let Some(message) = refused {
            self.indicators.notices.push(message);
            // A page takes the messages after a frame, so one is asked for.
            self.dirty = true;
            return None;
        }
        let mut made = made.ok()?;
        // A pane of its own, or the last pane when there is no room for one more.
        if let Some(message) = self.indicators.seat_new(&mut made, None) {
            self.indicators.notices.push(message);
            self.dirty = true;
        }
        self.indicators.last_id = id;
        self.indicators.list.push(made);
        self.indicators.changed = true;
        self.sync_panes();
        Some(id)
    }

    /// Take an indicator off the chart. False if there is none with this number.
    pub fn remove_indicator(&mut self, id: u32) -> bool {
        if self.read_only() {
            return false;
        }
        let Some(slot) = self
            .indicators
            .list
            .iter()
            .position(|indicator| indicator.id == id)
        else {
            return false;
        };
        self.indicators.list.remove(slot);
        if self
            .indicators
            .trial
            .as_ref()
            .is_some_and(|trial| trial.id == id)
        {
            self.indicators.trial = None;
        }
        self.indicators.changed = true;
        self.sync_panes();
        true
    }

    /// Update inputs while keeping line styles.
    pub fn set_inputs(&mut self, id: u32, inputs: &[f64]) -> bool {
        let Some(now) = self.indicators.list.iter().find(|item| item.id == id) else {
            return false;
        };
        let looks = now.spec.looks.clone();
        self.set_indicator(id, inputs, &looks)
    }

    /// An indicator with new settings: the value of each setting of its
    /// script, and the look of each of its lines. `None` if there is no
    /// such indicator, if a value is one the script cannot take, or if
    /// there are not as many values and looks as the script has.
    fn with_settings(&self, id: u32, inputs: &[f64], looks: &[Look]) -> Option<OnChart> {
        let now = self
            .indicators
            .list
            .iter()
            .find(|indicator| indicator.id == id)?;
        let described = &now.described;
        let fits = inputs.len() == described.inputs.len()
            && inputs
                .iter()
                .zip(&described.inputs)
                .all(|(value, input)| input.takes(*value))
            && looks.len() == described.plots.len()
            && looks
                .iter()
                .zip(&described.plots)
                .all(|(look, plot)| plot.kind != PlotKind::Line || look.ok());
        if !fits {
            return None;
        }
        let group = now.group;
        let mut made = self
            .indicators
            .make(
                id,
                &IndicatorSpec {
                    script: now.spec.script.clone(),
                    inputs: inputs.to_vec(),
                    looks: looks.to_vec(),
                    pane: None,
                },
            )
            .ok()?;
        // New settings keep the pane.
        made.seat(group);
        Some(made)
    }

    /// Give an indicator new settings and keep them. False, and nothing
    /// changes, if they are not ones its script can take. Settings that
    /// were only tried out are dropped.
    pub fn set_indicator(&mut self, id: u32, inputs: &[f64], looks: &[Look]) -> bool {
        if self.read_only() {
            return false;
        }
        let Some(mut made) = self.with_settings(id, inputs, looks) else {
            return false;
        };
        self.indicators.trial = None;
        if let Some(indicator) = self
            .indicators
            .list
            .iter_mut()
            .find(|indicator| indicator.id == id)
        {
            if indicator.spec != made.spec {
                self.indicators.changed = true;
            }
            // The same plan has the same values. They need not be worked out again.
            if indicator.described.plan == made.described.plan {
                made.worked = std::mem::take(&mut indicator.worked);
            }
            *indicator = made;
        }
        self.sync_panes();
        true
    }

    /// Show an indicator with these settings, to try them out. Nothing is
    /// kept until [`Chart::set_indicator`] is called. So a settings box can
    /// show every change at once, and still wait for "Apply".
    pub fn try_indicator(&mut self, id: u32, inputs: &[f64], looks: &[Look]) -> bool {
        if self.read_only() {
            return false;
        }
        let Some(made) = self.with_settings(id, inputs, looks) else {
            return false;
        };
        self.indicators.trial = Some(made);
        self.sync_panes();
        true
    }

    /// Drop the settings that were tried out. The indicator shows its own again.
    pub fn end_indicator_trial(&mut self) {
        if self.indicators.trial.take().is_some() {
            self.sync_panes();
        }
    }

    /// Put these indicators on the chart in place of the ones it has. This
    /// is for bringing saved settings back. One that cannot be put on is
    /// left out, with a message for the user: its script may be gone, or
    /// there may be no room. Returns how many are on the chart.
    pub fn set_indicators(&mut self, specs: &[IndicatorSpec]) -> usize {
        if self.read_only() {
            return self.indicators.list.len();
        }
        self.put_indicators(specs)
    }

    pub(crate) fn put_indicators(&mut self, specs: &[IndicatorSpec]) -> usize {
        self.indicators.trial = None;
        self.indicators.list.clear();
        // The pane numbers of the file, and the numbers they get here.
        let mut groups: Vec<(u32, u32)> = Vec::new();
        for spec in specs.iter().take(MOST_INDICATORS) {
            let id = self.indicators.last_id + 1;
            match self.indicators.make(id, spec) {
                Ok(mut made) => {
                    let wanted = match spec.pane {
                        Some(0) => Some(0),
                        Some(saved) => groups
                            .iter()
                            .find(|(from, _)| *from == saved)
                            .map(|(_, to)| *to),
                        None => None,
                    };
                    if let Some(message) = self.indicators.seat_new(&mut made, wanted) {
                        self.indicators.notices.push(message);
                    }
                    if let Some(saved) = spec.pane.filter(|saved| *saved != 0 && made.has_pane()) {
                        if !groups.iter().any(|(from, _)| *from == saved) {
                            groups.push((saved, made.group));
                        }
                    }
                    self.indicators.last_id = id;
                    self.indicators.list.push(made);
                }
                Err(error) => self.indicators.notices.push(format!(
                    "The saved indicator \"{}\" is left out. {error}",
                    spec.script
                )),
            }
        }
        self.sync_panes();
        self.indicators.list.len()
    }

    /// True once after the user changed the list or the settings. A page
    /// asks this after each frame and saves the indicators when it is true.
    pub fn take_indicators_changed(&mut self) -> bool {
        !self.read_only() && std::mem::take(&mut self.indicators.changed)
    }

    /// The indicator in a place of the list as it is drawn: with the
    /// settings that are tried out, or with its own.
    fn drawn(&self, slot: usize) -> &OnChart {
        let own = &self.indicators.list[slot];
        match &self.indicators.trial {
            Some(trial) if trial.id == own.id => trial,
            _ => own,
        }
    }

    // ---- The panes ----

    /// Give the panes under the price pane their room. Each takes a part of
    /// the chart height. All of them together never take more than a set
    /// part, so the price pane stays the biggest.
    pub(crate) fn sync_panes(&mut self) {
        let count = self.indicators.lower_groups().len();
        let room = (self.view.height - TIME_AXIS_H * self.view.scale).max(0.0);
        let share = (PANE_SHARE * count as f64).min(PANES_SHARE_MOST);
        let each = if count == 0 {
            0.0
        } else {
            (room * share / count as f64).floor()
        };
        self.view.panes_h = each * count as f64;
        self.dirty = true;
    }

    /// The panes under the price pane, from the top one down. Each names
    /// the first indicator that is in it.
    pub(crate) fn lower_panes(&self) -> Vec<Pane> {
        let groups = self.indicators.lower_groups();
        if groups.is_empty() || self.view.panes_h <= 0.0 {
            return Vec::new();
        }
        let each = self.view.panes_h / groups.len() as f64;
        let first = self.view.plot_h();
        let list = &self.indicators.list;
        groups
            .into_iter()
            .enumerate()
            .filter_map(|(place, group)| {
                let slot = list
                    .iter()
                    .position(|indicator| indicator.in_pane() && indicator.group == group)?;
                Some(Pane {
                    slot,
                    top: first + place as f64 * each,
                    bottom: first + (place + 1) as f64 * each,
                })
            })
            .collect()
    }

    /// The places in the list of the indicators that share a pane with the
    /// one at `slot`, that one too, in the order of the list.
    fn pane_members(&self, slot: usize) -> Vec<usize> {
        let group = self.indicators.list[slot].group;
        (0..self.indicators.list.len())
            .filter(|other| {
                self.indicators.list[*other].in_pane()
                    && self.indicators.list[*other].group == group
            })
            .collect()
    }

    /// The places in the list of the indicators that were moved over the price chart.
    fn overlay_members(&self) -> Vec<usize> {
        (0..self.indicators.list.len())
            .filter(|slot| self.indicators.list[*slot].over_price())
            .collect()
    }

    /// The rows of the part of the price pane where the indicators that
    /// were moved over the price chart are drawn.
    fn overlay_rows(&self) -> (f64, f64) {
        let ph = self.view.plot_h();
        (
            (ph * (1.0 - OVERLAY_SHARE)).round(),
            ph - PANE_PAD * self.view.scale,
        )
    }

    // ---- Moving an indicator to another pane ----

    /// Move an indicator: into a pane of its own, over the price chart, or
    /// into the pane of another indicator. False, with nothing changed, if
    /// there is no such indicator, if it has no pane (like a moving
    /// average), or if there is no room for one more pane.
    pub fn move_indicator(&mut self, id: u32, place: Place) -> bool {
        if self.read_only() {
            return false;
        }
        let Some(slot) = self
            .indicators
            .list
            .iter()
            .position(|indicator| indicator.id == id)
        else {
            return false;
        };
        if !self.indicators.list[slot].movable() {
            return false;
        }
        let group = self.indicators.list[slot].group;
        let alone = self
            .indicators
            .list
            .iter()
            .all(|other| other.id == id || !other.in_pane() || other.group != group);
        match place {
            Place::Own | Place::OwnTop => {
                let top = place == Place::OwnTop;
                let groups = self.indicators.lower_groups();
                // Alone in its pane already: only the place of the pane among the others changes.
                let keeps_pane = group != 0 && alone;
                if keeps_pane {
                    let at = groups.iter().position(|one| *one == group);
                    if at == Some(if top { 0 } else { groups.len() - 1 }) {
                        return true;
                    }
                } else if groups.len() >= MOST_PANES {
                    self.indicators.notices.push(format!("There is room for {MOST_PANES} panes under the chart. Move {} into the pane of another indicator.", self.indicators.list[slot].described.label()));
                    self.dirty = true;
                    return false;
                }
                let mut indicator = self.indicators.list.remove(slot);
                if !keeps_pane {
                    self.indicators.last_group += 1;
                    indicator.seat(self.indicators.last_group);
                }
                // The panes are in the order of their first indicator in the list.
                if top {
                    self.indicators.list.insert(0, indicator);
                } else {
                    self.indicators.list.push(indicator);
                }
            }
            Place::Price => {
                if group == 0 {
                    return true;
                }
                self.indicators.list[slot].seat(0);
            }
            Place::With(other) => {
                let Some(target) = self
                    .indicators
                    .list
                    .iter()
                    .find(|indicator| {
                        indicator.id == other && indicator.id != id && indicator.movable()
                    })
                    .map(|indicator| indicator.group)
                else {
                    return false;
                };
                if target == group {
                    return true;
                }
                let mut indicator = self.indicators.list.remove(slot);
                indicator.seat(target);
                // It goes after the last indicator of that pane, so the names of a pane stay together.
                let after = self
                    .indicators
                    .list
                    .iter()
                    .rposition(|other| other.has_pane() && other.group == target)
                    .map_or(self.indicators.list.len(), |at| at + 1);
                self.indicators.list.insert(after, indicator);
            }
        }
        self.indicators.trial = None;
        self.indicators.changed = true;
        self.sync_panes();
        true
    }

    /// Where an indicator would go if its name were let go at row `y`, in
    /// real pixels: over a lower pane into that pane, over the price pane
    /// into a pane of its own at the top of the panes, and over the time
    /// axis into a pane of its own at the bottom. A drag never puts an
    /// indicator over the price chart. Only lines like a moving average
    /// belong there. `None` where nothing would change.
    pub fn indicator_drop_at(&self, id: u32, y: f64) -> Option<Place> {
        let slot = self
            .indicators
            .list
            .iter()
            .position(|indicator| indicator.id == id)?;
        let me = &self.indicators.list[slot];
        if !me.movable() || !y.is_finite() {
            return None;
        }
        let alone = me.in_pane() && self.pane_members(slot).len() == 1;
        let groups = self.indicators.lower_groups();
        let place = if y < self.view.plot_h() {
            Place::OwnTop
        } else if y >= self.panes_bottom() {
            Place::Own
        } else {
            let pane = self
                .lower_panes()
                .into_iter()
                .find(|pane| y >= pane.top && y < pane.bottom)?;
            Place::With(self.indicators.list[pane.slot].id)
        };
        let same = match place {
            Place::Price => me.over_price(),
            // Alone in the top pane, or in the bottom pane, it is there already.
            Place::OwnTop => alone && groups.first() == Some(&me.group),
            Place::Own => alone && groups.last() == Some(&me.group),
            Place::With(other) => {
                self.indicators.list.iter().any(|indicator| {
                    indicator.id == other && indicator.group == me.group && me.in_pane()
                }) && (other != me.id || alone)
            }
        };
        // Its own pane, under itself, is where it is.
        let same = same || matches!(place, Place::With(other) if other == me.id);
        (!same).then_some(place)
    }

    /// The name of an indicator is dragged, and the pointer is at row `y`.
    /// Returns a few words for the user: where it would go. Empty where
    /// nothing would change.
    pub fn drag_indicator(&mut self, id: u32, y: f64) -> String {
        if self.read_only() {
            return String::new();
        }
        let place = self.indicator_drop_at(id, y);
        if self.indicators.drag != Some((id, place)) {
            self.indicators.drag = Some((id, place));
            self.dirty = true;
        }
        match place {
            None => String::new(),
            Some(Place::Own | Place::OwnTop) => {
                let alone = self
                    .indicators
                    .list
                    .iter()
                    .find(|indicator| indicator.id == id)
                    .is_some_and(|me| {
                        me.in_pane()
                            && self.indicators.list.iter().all(|other| {
                                other.id == id || !other.in_pane() || other.group != me.group
                            })
                    });
                let top = place == Some(Place::OwnTop);
                match (alone, top) {
                    (true, true) => "Its pane goes to the top".to_string(),
                    (true, false) => "Its pane goes to the bottom".to_string(),
                    (false, true) => "Into a pane of its own, at the top".to_string(),
                    (false, false) => "Into a pane of its own, at the bottom".to_string(),
                }
            }
            Some(Place::Price) => "Over the price chart".to_string(),
            Some(Place::With(other)) => {
                let group = self
                    .indicators
                    .list
                    .iter()
                    .find(|indicator| indicator.id == other)
                    .map_or(0, |indicator| indicator.group);
                format!("Into the pane of {}", self.indicators.names_in(group, id))
            }
        }
    }

    /// The name is let go at row `y`. Returns true if the indicator moved.
    pub fn drop_indicator(&mut self, id: u32, y: f64) -> bool {
        let place = self.indicator_drop_at(id, y);
        self.end_indicator_drag();
        place.is_some_and(|place| self.move_indicator(id, place))
    }

    /// The drag ended without a move.
    pub fn end_indicator_drag(&mut self) {
        if self.indicators.drag.take().is_some() {
            self.dirty = true;
        }
    }

    /// Show where a dragged name would go: a light box over that place.
    pub(crate) fn draw_indicator_drop(&self, scene: &mut Scene) {
        let Some((_, Some(place))) = self.indicators.drag else {
            return;
        };
        let s = self.view.scale;
        let width = self.view.plot_w();
        let tint = with_alpha(self.theme.accent, 0.10);
        let edge = with_alpha(self.theme.accent, 0.9);
        let (top, bottom) = match place {
            Place::Price => self.overlay_rows(),
            Place::Own | Place::OwnTop => {
                // A new pane comes in at the bottom of the panes, or at their
                // top, right under the price pane. A bright line shows where.
                let thick = (3.0 * s).round();
                let y = if place == Place::OwnTop {
                    self.view.plot_h() - thick
                } else {
                    self.panes_bottom() - thick
                };
                scene.rect(0.0, y, width, thick, edge);
                return;
            }
            Place::With(other) => {
                let Some(pane) = self.lower_panes().into_iter().find(|pane| {
                    self.indicators.list[pane.slot].group
                        == self
                            .indicators
                            .list
                            .iter()
                            .find(|indicator| indicator.id == other)
                            .map_or(u32::MAX, |indicator| indicator.group)
                }) else {
                    return;
                };
                (pane.top, pane.bottom)
            }
        };
        scene.rect(0.0, top, width, bottom - top, tint);
        let line = s.round().max(1.0);
        scene.rect(0.0, top, width, line, edge);
        scene.rect(0.0, bottom - line, width, line, edge);
    }

    /// The row where the panes end and the time axis starts.
    pub(crate) fn panes_bottom(&self) -> f64 {
        self.view.plot_h() + self.view.panes_h
    }

    // ---- The values ----

    /// Make the values of every indicator fit the bars. A frame calls this
    /// before it draws. Only the end is worked out again where it can be.
    pub(crate) fn work_out_indicators(&mut self) {
        let indicators = &mut self.indicators;
        let trying = indicators.trial.as_ref().map(|trial| trial.id);
        for indicator in indicators
            .list
            .iter_mut()
            .filter(|indicator| Some(indicator.id) != trying)
        {
            indicator
                .worked
                .fit(&indicator.described.plan, &self.series);
        }
        if let Some(trial) = &mut indicators.trial {
            trial.worked.fit(&trial.described.plan, &self.series);
        }
    }

    /// The bar whose values the names of the indicators show. A frame sets
    /// it: the bar under the pointer, or the newest bar.
    pub(crate) fn show_indicator_values_of(&mut self, bar: Option<usize>) {
        self.indicators.shown_bar = bar;
    }

    /// A value of an indicator as a text: a number of 1 or more in a short
    /// form for bars, two digits after the point on a fixed scale like 0
    /// to 100, and the digits of the price for everything else.
    fn value_text(&self, indicator: &OnChart, bars: bool, value: f64) -> String {
        if !value.is_finite() {
            // The first bars of a line have no value: there are not enough bars before them.
            "—".to_string()
        } else if bars && (value.abs() >= 1.0 || value == 0.0) {
            // Volume is a big number. Small bars, like the ones of a MACD, need the digits of the price.
            short_number(value)
        } else if matches!(indicator.described.scale, Scale::Fixed(..)) {
            format!("{value:.2}")
        } else {
            format_price(value, self.decimals)
        }
    }

    // ---- What a page shows ----

    /// How many bars the indicators on the chart need before all their
    /// drawn lines can have a value. This follows the compiled plan, so
    /// nested/custom indicators are not guessed from a setting name and
    /// it still works when the chart itself has too few bars. Trading
    /// scripts are left out of the setup hint.
    pub fn indicator_warmups(&self) -> Vec<(String, usize)> {
        self.indicators
            .list
            .iter()
            .enumerate()
            .filter_map(|(slot, _)| {
                let drawn = self.drawn(slot);
                let needed = drawn
                    .described
                    .plan
                    .shown_warmups()
                    .into_iter()
                    .max()
                    .unwrap_or(0);
                (needed > 1).then(|| (drawn.described.label(), needed))
            })
            .collect()
    }

    /// The names of the indicators, as JSON, for a page to show over the
    /// chart. Each row has the number of the indicator, its name like
    /// "SMA 20", the value of each of its lines at the bar under the
    /// pointer, its settings and its lines, and where the name goes: `x`
    /// and `y` in layout pixels from the top left corner of the chart. An
    /// indicator over the price bars has its name under the legend. One
    /// with a pane of its own has its name in the top left corner of it.
    pub fn indicators_json(&self) -> String {
        let scale = self.view.scale.max(0.01);
        let panes = self.lower_panes();
        let bar = self
            .indicators
            .shown_bar
            .filter(|bar| *bar < self.series.len());
        let list = &self.indicators.list;
        let mut over_price = 0usize;
        let rows: Vec<String> = (0..list.len())
            .map(|slot| {
                let indicator = self.drawn(slot);
                let described = &indicator.described;
                // In a pane the names are under each other in its top left
                // corner. Over the price chart they are under the legend.
                let pane = (indicator.in_pane())
                    .then(|| {
                        panes
                            .iter()
                            .find(|pane| list[pane.slot].group == indicator.group)
                    })
                    .flatten();
                let y = {
                    match pane {
                        Some(pane) => {
                            let place = self
                                .pane_members(pane.slot)
                                .iter()
                                .position(|other| *other == slot)
                                .unwrap_or(0);
                            pane.top / scale + 5.0 + NAME_STEP * place as f64
                        }
                        None => {
                            over_price += 1;
                            self.legend_top + 14.0 + NAME_STEP * (over_price - 1) as f64
                        }
                    }
                };
                let (place, places) = self.places_of(slot);
                let inputs =
                    described
                        .inputs
                        .iter()
                        .zip(&described.values)
                        .map(|(input, value)| {
                            Fields::new()
                                .text("name", &input.name)
                                .number("value", *value)
                                .number("least", input.least)
                                .number("most", input.most)
                                .flag("whole", input.whole)
                                .end()
                        });
                let plots = described
                    .plots
                    .iter()
                    .zip(&indicator.spec.looks)
                    .enumerate()
                    .map(|(place, (plot, look))| {
                        let bars = plot.kind != PlotKind::Line;
                        let value = bar.map_or(f64::NAN, |bar| {
                            indicator
                                .worked
                                .value(&described.plan, place, &self.series, bar)
                        });
                        Fields::new()
                            .text("name", &plot.name)
                            .flag("line", !bars)
                            .number("color", look.color as f64)
                            .text(
                                "css",
                                &if bars {
                                    String::new()
                                } else {
                                    format!("#{:06x}", look.color)
                                },
                            )
                            .number("width", look.width as f64)
                            .text("value", &self.value_text(indicator, bars, value))
                            .end()
                    });
                Fields::new()
                    .number("id", indicator.id as f64)
                    .text("script", &indicator.spec.script)
                    .text("name", &described.label())
                    .flag("pane", indicator.in_pane())
                    // Where it can be moved, and where it is now. Empty for
                    // one that is drawn on the price scale.
                    .flag("movable", indicator.movable())
                    .text("place", &place)
                    .raw("places", &places)
                    .number("x", NAME_LEFT)
                    .number("y", y.round())
                    .flag(
                        "settings",
                        !described.inputs.is_empty()
                            || described
                                .plots
                                .iter()
                                .any(|plot| plot.kind == PlotKind::Line)
                            || indicator.movable(),
                    )
                    .raw("inputs", &list_of(inputs))
                    .raw("plots", &list_of(plots))
                    .end()
            })
            .collect();
        Fields::new()
            .raw("rows", &list_of(rows.into_iter()))
            .number(
                "trying",
                self.indicators
                    .trial
                    .as_ref()
                    .map_or(0.0, |trial| trial.id as f64),
            )
            .flag("full", self.indicators.list.len() >= MOST_INDICATORS)
            // How high the panes under the price pane are, all together, in
            // layout pixels. A page keeps its own boxes out of them.
            .number("panes", (self.view.panes_h / scale).round())
            .end()
    }

    /// Where the indicator at `slot` is, and where it can go, for the list
    /// "Pane" of its settings box: the id of its place now, and the places
    /// as JSON, each with its id and its words.
    fn places_of(&self, slot: usize) -> (String, String) {
        let list = &self.indicators.list;
        let me = &list[slot];
        if !me.movable() {
            return (String::new(), "[]".to_string());
        }
        let alone = me.in_pane() && self.pane_members(slot).len() == 1;
        let mut places = vec![(Place::Own.id(), "Its own pane".to_string())];
        let mut now = if me.over_price() {
            Place::Price.id()
        } else {
            Place::Own.id()
        };
        for group in self.indicators.lower_groups() {
            if group == me.group && alone {
                continue;
            }
            // A pane is named by its first indicator that is not this one.
            let Some(first) = list
                .iter()
                .find(|other| other.in_pane() && other.group == group && other.id != me.id)
            else {
                continue;
            };
            let id = Place::With(first.id).id();
            if group == me.group {
                now = id.clone();
            }
            places.push((
                id,
                format!("With {}", self.indicators.names_in(group, me.id)),
            ));
        }
        places.push((Place::Price.id(), "Over the price chart".to_string()));
        let json = list_of(
            places
                .into_iter()
                .map(|(id, label)| Fields::new().text("id", &id).text("label", &label).end()),
        );
        (now, json)
    }

    /// The scripts there are, built in and of the user, as JSON: for each
    /// its name, the title and the one line that says what it is, and for
    /// a script of the user its text. A script of the user that does not
    /// run has its error. With them come the colors of the palette, the
    /// limits, and a small script to start a new one from. A page builds
    /// its menu and its boxes from this.
    pub fn indicator_scripts_json(&self) -> String {
        let built_in = BUILT_IN
            .iter()
            .map(|script| (script.name, script.source, false));
        let own = self
            .indicators
            .scripts
            .iter()
            .map(|script| (script.name.as_str(), script.text.as_str(), true));
        let scripts = built_in.chain(own).map(|(name, source, custom)| {
            let run = self.indicators.describe(source, &[]);
            let mut fields = Fields::new()
                .text("name", name)
                .text(
                    "title",
                    run.as_ref()
                        .map_or(name, |described| described.title.as_str()),
                )
                .text("about", &about_of(source))
                .flag(
                    "strategy",
                    run.as_ref().is_ok_and(|v| !v.signals.is_empty()),
                )
                .text("source", source)
                .flag("custom", custom);
            if custom {
                fields = fields
                    .text("text", source)
                    .text("error", &run.err().unwrap_or_default());
            }
            fields.end()
        });
        let palette = INDICATOR_PALETTE.into_iter().map(|color| {
            Fields::new()
                .number("color", color as f64)
                .text("css", &format!("#{color:06x}"))
                .end()
        });
        Fields::new()
            .raw("scripts", &list_of(scripts.collect::<Vec<_>>().into_iter()))
            .raw("palette", &list_of(palette))
            .number("widthMost", WIDTH_MOST as f64)
            .number("nameMost", LONGEST_SCRIPT_NAME as f64)
            .number("textMost", script::MOST_SOURCE as f64)
            .flag("scriptsFull", self.indicators.scripts.len() >= MOST_SCRIPTS)
            .text("example", EXAMPLE_SCRIPT)
            .text("help", SCRIPT_HELP)
            .end()
    }

    /// The indicators as the text of a saved list: one entry for each, with
    /// the name of its script, the values of its settings and the looks of its lines.
    /// While a shared chart is looked at, these are the user's own, which wait aside.
    pub fn indicators_text(&self) -> String {
        let specs = self.indicator_specs();
        list_of(specs.iter().map(|spec| {
            let looks = spec.looks.iter().map(|look| {
                Fields::new()
                    .number("color", look.color as f64)
                    .number("width", look.width as f64)
                    .end()
            });
            let fields = Fields::new()
                .text("script", &spec.script)
                .raw(
                    "inputs",
                    &list_of(spec.inputs.iter().map(|value| plain_number(*value))),
                )
                .raw("looks", &list_of(looks));
            // The pane, for an indicator that has one: 1, 2, 3 from the top
            // pane down, and 0 for over the price chart.
            match spec.pane {
                Some(pane) => fields.number("pane", pane as f64).end(),
                None => fields.end(),
            }
        }))
    }

    /// The scripts of the user as the text of a saved library. While a
    /// shared chart is looked at, these are the user's own, which wait aside.
    pub fn scripts_text(&self) -> String {
        let scripts = &self.indicators.scripts;
        list_of(scripts.iter().map(|script| {
            Fields::new()
                .raw("name", &text(&script.name))
                .raw("text", &text(&script.text))
                .end()
        }))
    }

    // ---- Drawing ----

    /// Draw one line. `value` gives its value at a bar, and `row` turns a
    /// value into a pixel row. The line is cut to the rows from `top` to
    /// `bottom`.
    ///
    /// Wide bars get a straight piece from one bar to the next. When many
    /// bars share one column of pixels, each column gets one upright piece
    /// from its lowest to its highest value. So the work depends on the
    /// width of the screen, not on how many bars there are.
    #[allow(clippy::too_many_arguments)]
    fn draw_values(
        &self,
        scene: &mut Scene,
        value: &dyn Fn(usize) -> f64,
        row: &dyn Fn(f64) -> f64,
        top: f64,
        bottom: f64,
        thickness: f64,
        color: Color,
    ) {
        let view = self.view;
        let pw = view.plot_w();
        let n = self.series.len();
        let strip = view.scale.round().max(1.0);
        if n == 0 || pw < 1.0 || bottom <= top {
            return;
        }
        if view.bar_width >= strip {
            let first = (view.left().floor() - 1.0).max(0.0) as usize;
            let last = ((view.right.ceil() + 1.0).max(0.0) as usize).min(n);
            let mut before: Option<(f64, f64)> = None;
            for bar in first..last {
                let now = value(bar);
                if !now.is_finite() {
                    before = None;
                    continue;
                }
                let point = (view.x_of(bar as f64 + 0.5), row(now));
                if let Some(from) = before {
                    piece(scene, from, point, thickness, strip, pw, top, bottom, color);
                }
                before = Some(point);
            }
            return;
        }
        let half = thickness * 0.5;
        let columns = (pw / strip).ceil() as usize;
        // The row where the column before ended, so the two are joined.
        let mut joined: Option<f64> = None;
        for column in 0..columns {
            let x = column as f64 * strip;
            let from = (view.index_at(x).floor().max(0.0) as usize).min(n);
            let to = (view.index_at(x + strip).ceil().max(0.0) as usize).min(n);
            let (mut low, mut high, mut end) = (f64::INFINITY, f64::NEG_INFINITY, None);
            for bar in from..to.max(from) {
                let now = value(bar);
                if now.is_finite() {
                    let y = row(now);
                    low = low.min(y);
                    high = high.max(y);
                    end = Some(y);
                }
            }
            let Some(end) = end else {
                joined = None;
                continue;
            };
            if let Some(y) = joined {
                low = low.min(y);
                high = high.max(y);
            }
            joined = Some(end);
            let (first, last) = ((low - half).max(top), (high + half).min(bottom));
            if last > first {
                scene.rect(x, first, strip.min(pw - x), last - first, color);
            }
        }
    }

    /// Draw the indicators that go over the price bars, like a moving average.
    pub(crate) fn draw_price_indicators(&self, scene: &mut Scene) {
        let price = self.price;
        let ph = self.view.plot_h();
        for slot in 0..self.indicators.list.len() {
            let indicator = self.drawn(slot);
            // One with a pane is in its pane, or in the lower part of the price pane.
            if indicator.has_pane() {
                continue;
            }
            if let Some(spec) = indicator.described.profile {
                self.draw_profiles(scene, spec);
            }
            for (place, look) in indicator.spec.looks.iter().enumerate() {
                let thickness = (look.width as f64 * self.view.scale).round().max(1.0);
                let value = |bar: usize| {
                    indicator
                        .worked
                        .value(&indicator.described.plan, place, &self.series, bar)
                };
                self.draw_values(
                    scene,
                    &value,
                    &|value| price.y(value),
                    0.0,
                    ph,
                    thickness,
                    solid(look.color),
                );
            }
        }
    }

    /// The bars of the price pane that are on screen, joined the same way
    /// as the candles: the level, how many raw bars one drawn bar holds,
    /// and the first and the last drawn bar.
    fn drawn_bars(&self) -> (usize, usize, usize, usize) {
        let view = self.view;
        let k = self.series.level_for(view.bar_width, 1.0);
        let step = 1usize << k;
        let j1 =
            ((view.right / step as f64).ceil().max(0.0) as usize).min(self.series.level_len(k));
        let j0 = ((view.left() / step as f64).floor().max(0.0) as usize).min(j1);
        (k, step, j0, j1)
    }

    /// The values of the indicator at `slot` on screen: the lowest and the
    /// highest, whether its scale is fixed, and whether it draws bars. A
    /// fixed scale, like 0 to 100, counts in full. `None` when it has no
    /// value on screen.
    fn reach_of(&self, slot: usize) -> Option<Reach> {
        let indicator = self.drawn(slot);
        let bars = indicator.has_bars();
        match indicator.described.scale {
            Scale::Price => None,
            Scale::Fixed(low, high) => Some(Reach {
                low,
                high,
                fixed: true,
                bars,
            }),
            Scale::Fit => {
                let n = self.series.len();
                let first_bar = (self.view.left().floor().max(0.0) as usize).min(n);
                let last_bar = (self.view.right.ceil().max(0.0) as usize).min(n);
                // Bars start at 0, so 0 is always there.
                let (mut low, mut high) = if bars {
                    (0.0, 0.0)
                } else {
                    (f64::INFINITY, f64::NEG_INFINITY)
                };
                let mut any = false;
                for place in 0..indicator.described.plots.len() {
                    for bar in first_bar..last_bar {
                        let value = indicator.worked.value(
                            &indicator.described.plan,
                            place,
                            &self.series,
                            bar,
                        );
                        if value.is_finite() {
                            low = low.min(value);
                            high = high.max(value);
                            any = true;
                        }
                    }
                }
                any.then_some(Reach {
                    low,
                    high,
                    fixed: false,
                    bars,
                })
            }
        }
    }

    /// The indicators at `members`, put into groups that share one scale,
    /// each group with its scale. Indicators of a similar size share a
    /// scale, like RSI and Stochastic, which both go from 0 to 100. One that
    /// is much smaller or bigger, like a MACD next to an RSI, gets a scale
    /// of its own, so it fills the pane and does not lie flat. The first
    /// group is the one of the first indicator. The numbers on the side
    /// belong to it. `name_room` is kept free at the top for the names.
    fn scale_groups(
        &self,
        members: &[usize],
        top: f64,
        bottom: f64,
        name_room: f64,
    ) -> Vec<(Vec<usize>, PaneScale)> {
        let mut groups: Vec<(Vec<usize>, Reach)> = Vec::new();
        for slot in members {
            let Some(reach) = self.reach_of(*slot) else {
                continue;
            };
            match groups
                .iter_mut()
                .find(|(_, shared)| shared.fits_with(&reach))
            {
                Some((slots, shared)) => {
                    slots.push(*slot);
                    *shared = shared.with(&reach);
                }
                None => groups.push((vec![*slot], reach)),
            }
        }
        groups
            .into_iter()
            .filter_map(|(slots, reach)| {
                self.scale_for(reach, top, bottom, name_room)
                    .map(|scale| (slots, scale))
            })
            .collect()
    }

    /// How values from `reach.low` to `reach.high` turn into rows.
    fn scale_for(&self, reach: Reach, top: f64, bottom: f64, name_room: f64) -> Option<PaneScale> {
        let s = self.view.scale;
        let Reach {
            mut low,
            mut high,
            fixed,
            bars,
        } = reach;
        if !(low.is_finite() && high.is_finite()) {
            return None;
        }
        let scale = if fixed {
            PaneScale {
                high,
                low,
                first: top + PANE_PAD * s,
                last: bottom - PANE_PAD * s,
                fixed,
            }
        } else {
            if high <= low {
                // A flat line still needs some height to draw.
                let room = low.abs().max(1.0) * 0.01;
                (low, high) = if bars && low == 0.0 {
                    (0.0, 1.0)
                } else {
                    (low - room, high + room)
                };
            }
            // Bars that all go up stand on the bottom edge.
            let last = if bars && low >= 0.0 {
                bottom
            } else {
                bottom - PANE_PAD * s
            };
            PaneScale {
                high,
                low,
                first: top + name_room,
                last,
                fixed,
            }
        };
        (scale.last > scale.first).then_some(scale)
    }

    /// Draw the bars of one indicator, or its lines, with a scale, cut to
    /// the rows from `top` to `bottom`.
    fn draw_member(
        &self,
        scene: &mut Scene,
        slot: usize,
        scale: &PaneScale,
        top: f64,
        bottom: f64,
        lines: bool,
    ) {
        let view = self.view;
        let theme = self.theme;
        let s = view.scale;
        let line = s.round().max(1.0);
        let pw = view.plot_w();
        let n = self.series.len();
        let indicator = self.drawn(slot);
        let described = &indicator.described;
        for (place, plot) in described
            .plots
            .iter()
            .enumerate()
            .filter(|(_, plot)| (plot.kind == PlotKind::Line) == lines)
        {
            let value = |bar: usize| {
                indicator
                    .worked
                    .value(&described.plan, place, &self.series, bar)
            };
            if plot.kind == PlotKind::Line {
                let look = indicator.spec.looks[place];
                let thickness = (look.width as f64 * s).round().max(1.0);
                self.draw_values(
                    scene,
                    &value,
                    &|value| scale.row(value),
                    top,
                    bottom,
                    thickness,
                    solid(look.color),
                );
                continue;
            }
            // The same widths as the candles over them. A drawn bar that
            // joins several raw bars shows the value that is farthest from 0.
            let (k, step, j0, j1) = self.drawn_bars();
            let bw = view.bar_width * step as f64;
            let body_w = if bw >= 4.0 {
                (bw * 0.72).floor().max(line)
            } else {
                bw.floor().max(1.0)
            };
            let zero = scale.row(0.0).round().clamp(top, bottom);
            for j in j0..j1 {
                let mut tall = f64::NAN;
                for bar in (j * step)..((j + 1) * step).min(n) {
                    let now = value(bar);
                    if now.is_finite() && (tall.is_nan() || now.abs() > tall.abs()) {
                        tall = now;
                    }
                }
                let x = (view.x_of((j * step) as f64) + (bw - body_w) * 0.5).round();
                let (left, right) = (x.max(0.0), (x + body_w).min(pw));
                if !tall.is_finite() || tall == 0.0 || right <= left {
                    continue;
                }
                let end = scale.row(tall).round().clamp(top, bottom);
                let (first, last) = if end < zero {
                    (end.min(zero - line), zero)
                } else {
                    (zero, end.max(zero + line))
                };
                // Bars have the color of their candle. The bars of a
                // histogram have the color of their side of 0.
                let rising = if plot.kind == PlotKind::Histogram {
                    tall >= 0.0
                } else {
                    let candle = self.series.get(k, j);
                    candle.close >= candle.open
                };
                let color = if rising { theme.up } else { theme.down };
                scene.rect(
                    left,
                    first.max(top),
                    right - left,
                    last.min(bottom) - first.max(top),
                    mix(theme.ground, color, BAR_STRENGTH),
                );
            }
        }
    }

    /// A number on the side of a pane. A pane with one indicator writes it
    /// the way that indicator writes its values. A shared pane writes a
    /// number of 1 or more short, like 100 or 1.5K, and a smaller one with
    /// the digits of the price.
    fn axis_text(&self, members: &[usize], value: f64) -> String {
        match members {
            [one] => {
                let indicator = self.drawn(*one);
                self.value_text(indicator, indicator.has_bars(), value)
            }
            _ if value.abs() >= 1.0 || value == 0.0 => short_number(value),
            _ => format_price(value, self.decimals),
        }
    }

    /// The levels of the indicators at `members`, each once.
    fn levels_of(&self, members: &[usize]) -> Vec<f64> {
        let mut levels: Vec<f64> = Vec::new();
        for slot in members {
            for level in &self.drawn(*slot).described.levels {
                if !levels.contains(level) {
                    levels.push(*level);
                }
            }
        }
        levels
    }

    /// Draw the indicators that were moved over the price chart, in the
    /// lower part of the price pane. They are drawn before the candles, so
    /// the candles stay on top. They share one scale. The price axis
    /// belongs to the price, so they have no numbers there.
    pub(crate) fn draw_overlays(&self, scene: &mut Scene) {
        let members = self.overlay_members();
        if members.is_empty() {
            return;
        }
        let (top, bottom) = self.overlay_rows();
        let groups = self.scale_groups(&members, top, bottom, 0.0);
        let s = self.view.scale;
        let line = s.round().max(1.0);
        let faint = mix(self.theme.ground, self.theme.plain, 0.25);
        for (slots, scale) in &groups {
            for level in self.levels_of(slots) {
                let y = scale.row(level).round();
                if y > top && y < bottom {
                    scene.dashes(0.0, self.view.plot_w(), y, line, 4.0 * s, 4.0 * s, faint);
                }
            }
        }
        for lines in [false, true] {
            for (slots, scale) in &groups {
                for slot in slots {
                    self.draw_member(scene, *slot, scale, top, bottom, lines);
                }
            }
        }
    }

    /// Draw the panes under the price pane, with what is in them. `grid`
    /// holds the columns of the upright grid lines, which go on through the
    /// panes. `cross` is the crosshair: its column, and the row of the pointer.
    pub(crate) fn draw_lower_panes(
        &self,
        scene: &mut Scene,
        line: f64,
        grid: &[f64],
        dots: (f64, f64),
        dashes: (f64, f64),
        cross: Option<(f64, f64)>,
    ) {
        let panes = self.lower_panes();
        if panes.is_empty() {
            return;
        }
        let view = self.view;
        let theme = self.theme;
        let s = view.scale;
        let pw = view.plot_w();
        let guide = mix(theme.ground, theme.plain, 0.4);
        for pane in &panes {
            let members = self.pane_members(pane.slot);
            for x in grid {
                scene.dashes_down(*x, pane.top, pane.bottom, line, dots.0, dots.1, theme.grid);
            }
            // Each name needs a row at the top. Not more than a third of the pane.
            let name_room = ((PANE_NAME_ROOM + NAME_STEP * (members.len() - 1) as f64) * s)
                .min((pane.bottom - pane.top) * 0.35);
            // Indicators of a similar size share a scale. The numbers on
            // the side belong to the scale of the first one.
            let groups = self.scale_groups(&members, pane.top, pane.bottom, name_room);
            let main = groups.first().map(|(slots, scale)| (slots.clone(), *scale));
            if let Some((main_slots, scale)) = &main {
                // The numbers of the scale. A fixed scale only names its
                // levels. A fitted one gets a few round numbers.
                if !scale.fixed {
                    let step = nice_step((scale.high - scale.low) / 2.5);
                    let mut value = (scale.low / step).ceil() * step;
                    while value <= scale.high {
                        // A sum of steps can miss 0 by a hair. It is 0, not "-0".
                        let at = if value.abs() < step * 1e-6 {
                            0.0
                        } else {
                            value
                        };
                        let y = scale.row(at).round();
                        if y > pane.top + PANE_NAME_ROOM * s * 0.5 && y < pane.bottom - 6.0 * s {
                            scene.dashes(0.0, pw, y, line, dots.0, dots.1, theme.grid);
                            scene.label(
                                LabelKind::PriceAxis,
                                view.width - 8.0 * s,
                                y,
                                self.axis_text(main_slots, at),
                                theme.ground,
                            );
                        }
                        value += step;
                    }
                }
            }
            // The levels of each group, on its own scale. Only the levels of
            // the first group are named on the side.
            for (place, (slots, scale)) in groups.iter().enumerate() {
                for level in self.levels_of(slots) {
                    let y = scale.row(level).round();
                    if y > pane.top && y < pane.bottom {
                        scene.dashes(0.0, pw, y, line, 4.0 * s, 4.0 * s, guide);
                        if place == 0 {
                            scene.label(
                                LabelKind::PriceAxis,
                                view.width - 8.0 * s,
                                y,
                                plain_number(level),
                                theme.ground,
                            );
                        }
                    }
                }
            }
            // Bars first, so the lines are drawn over them.
            for lines in [false, true] {
                for (slots, scale) in &groups {
                    for slot in slots {
                        self.draw_member(scene, *slot, scale, pane.top, pane.bottom, lines);
                    }
                }
            }
            // The crosshair: its upright line goes through every pane. The
            // pane under the pointer also gets the flat line, with the value at that row.
            if let Some((x, y)) = cross {
                scene.dashes_down(
                    x,
                    pane.top,
                    pane.bottom,
                    line,
                    dashes.0,
                    dashes.1,
                    theme.crosshair,
                );
                if y >= pane.top && y < pane.bottom {
                    scene.dashes(
                        0.0,
                        pw,
                        y.round(),
                        line,
                        dashes.0,
                        dashes.1,
                        theme.crosshair,
                    );
                    if let Some((main_slots, scale)) = &main {
                        let value = scale.value_at(y).clamp(scale.low, scale.high);
                        scene.label(
                            LabelKind::CrosshairPrice,
                            pw,
                            y.round(),
                            self.axis_text(main_slots, value),
                            theme.crosshair,
                        );
                    }
                }
            }
            // The edge over the pane.
            scene.rect(0.0, pane.top, view.width, line, theme.edge);
        }
        // The price axis goes on beside the panes, and the time axis starts under them.
        let (first, last) = (view.plot_h(), self.panes_bottom());
        scene.rect(pw, first, line, last - first, theme.edge);
        scene.rect(0.0, last, view.width, line, theme.edge);
    }
}

impl Chart {
    pub fn signal_marks(&mut self, from: usize, to: usize) -> Vec<(u32, i64, f64, String)> {
        let mut out = Vec::new();
        for item in &mut self.indicators.list {
            let desc = &item.described;
            if desc.signals.is_empty() {
                continue;
            }
            item.worked.fit(&desc.plan, &self.series);
            for i in from..to.min(self.series.len()) {
                for (label, place) in &desc.signals {
                    let value = item.worked.value(&desc.plan, *place, &self.series, i);
                    if value.is_finite() && value > 0. {
                        let b = self.series.bar(i);
                        out.push((item.id, b.time, b.close, label.clone()));
                    }
                }
            }
        }
        out
    }
}
#[test]
fn signals_track_revised_bars_without_execution() {
    let mut chart = Chart::new(600., 400., 1.);
    chart
        .set_script("test", r#"strategy("Test"); buy_when(above(close,open));"#)
        .unwrap();
    let id = chart.add_indicator("test").unwrap();
    let b = crate::Bar {
        time: 0,
        open: 2.,
        high: 3.,
        low: 1.,
        close: 3.,
        volume: 0.,
    };
    chart.set_bars(&[b]);
    assert_eq!(
        chart.signal_marks(0, 1),
        vec![(id, 0, 3., "buy_when".into())]
    );
    chart.apply_bar(crate::Bar { close: 1., ..b });
    assert!(chart.signal_marks(0, 1).is_empty());
    assert!(chart.add_indicator("ma_cross").is_some());
    assert!(chart.add_indicator("breakout").is_some());
    assert!(
        chart
            .set_script(
                "bad",
                r#"strategy("Test"); stop_loss(5); buy_when(above(close,open));"#
            )
            .is_err()
    );
}
