//! What the user draws on the chart: lines, boxes and markers.
//!
//! Every drawing is tied to a time and a price, not to a place on the
//! screen. So it stays on the same candles when the chart is moved, zoomed,
//! or shown with another bar length.
//!
//! All the rules are here: what a click does, what a press takes hold of,
//! what Shift and the magnet do, and what undo takes back. The page only
//! reports the pointer and the keys.

pub mod folders;

use crate::scene::{Color, LabelKind, hex, with_alpha};
use crate::shapes::{TAG_H, TAG_PAD, Tag, fill_area, fill_band};
use crate::ticks::format_price;
use crate::{Chart, Scene};

/// The color of a new drawing. No order line uses it, so a drawing is not
/// taken for an order.
pub const DRAWING_COLOR: u32 = 0x4CC2FF;
/// The two colors new drawings had in the first saved format. They looked
/// like a buy order line and like a stop loss line.
pub const OLD_LINE_COLOR: u32 = 0xAC96FF;
pub const OLD_ALERT_COLOR: u32 = 0xF2A65A;
/// The colors of a new arrow mark: one that shows up, and one that shows down.
pub const ARROW_UP_COLOR: u32 = 0x089981;
pub const ARROW_DOWN_COLOR: u32 = 0xF23645;

/// The colors the user can pick for a drawing. The first one is the color
/// of a new drawing.
pub const DRAWING_PALETTE: [u32; 16] = [
    DRAWING_COLOR,
    0x3B82F6,
    0x2DD4BF,
    0x4ADE80,
    0xFACC15,
    0xFB923C,
    0xF87171,
    0xF472B6,
    0xA78BFA,
    0x818CF8,
    0x94A3B8,
    0xF2F0FF,
    0xFDE68A,
    0xFDBA74,
    0xFCA5A5,
    0x86EFAC,
];

/// How many steps back "undo" can go.
const UNDO_STEPS: usize = 100;
/// How far right of the newest bar a drawing can reach, in bars.
const MOST_BARS_AHEAD: i64 = 100_000;
/// How close a press must be to take hold of a drawing, in layout pixels.
const REACH_MOUSE: f64 = 7.0;
const REACH_TOUCH: f64 = 15.0;
/// Side of the small square on each end of the selected drawing, in layout pixels.
const HANDLE: f64 = 9.0;
/// How far the soft glow reaches past a line, in layout pixels.
const GLOW: f64 = 3.0;
/// How far a copy sits from the drawing it was made from, in layout pixels.
const COPY_SHIFT: f64 = 16.0;

/// The settings of the selected drawing sit next to it. This is how far
/// from the pressed spot they start, how much room stays between them and
/// the drawing, and how the search for a free spot widens. In layout pixels.
const PANEL_GAP: f64 = 14.0;
const PANEL_KEEP_OFF: f64 = 8.0;
const PANEL_STEP: f64 = 22.0;
const PANEL_TRIES: usize = 30;

/// The parts of a drawing that a press can take hold of.
const BODY: u8 = 0;
const FIRST: u8 = 1;
const SECOND: u8 = 2;
/// The corner of a box at the time of the first end and the price of the second.
const CORNER_A: u8 = 3;
/// The corner of a box at the time of the second end and the price of the first.
const CORNER_B: u8 = 4;
/// The stop loss of a position.
const STOP: u8 = 5;
/// The third point of a drawing that is placed with three clicks.
const THIRD: u8 = 6;
/// The fourth point of a drawing with more points. The fifth is one more, and so on.
const POINT_4: u8 = 7;

/// The part that stands for point number `index` of a drawing. 0 is the first point.
fn part_of_point(index: usize) -> u8 {
    match index {
        0 => FIRST,
        1 => SECOND,
        2 => THIRD,
        more => POINT_4 + (more - 3) as u8,
    }
}

/// The number of the point that a part stands for. `None` for the body, a
/// corner of a box, or the stop of a position.
fn point_of_part(part: u8) -> Option<usize> {
    match part {
        FIRST => Some(0),
        SECOND => Some(1),
        THIRD => Some(2),
        more if more >= POINT_4 => Some((more - POINT_4) as usize + 3),
        _ => None,
    }
}
/// The least width of a Fibonacci retracement or a position, in layout pixels.
pub(crate) const LEAST_BOX_W: f64 = 90.0;
/// The most points a path or a polyline can have.
pub const MOST_PATH_POINTS: usize = 200;
/// The most points one stroke of the brush or the highlighter can have.
pub const MOST_STROKE_POINTS: usize = 4000;
/// A stroke gets a new point when the pointer has moved this far, in layout pixels.
const STROKE_STEP: f64 = 2.0;
/// When a stroke is done, points that change its line by less than this
/// are left out. In layout pixels.
const STROKE_SMOOTH: f64 = 0.6;
/// A click this close to the last point of a path ends the path. For a
/// polyline, a click this close to its first point closes it. In layout pixels.
const END_REACH: f64 = 10.0;
/// How far the middle of a new curve is off the straight line between
/// its two ends, as a part of the length of that line.
const CURVE_BEND: f64 = 0.25;
/// How far right of its point a text note starts, in layout pixels.
const NOTE_SHIFT: f64 = 9.0;
/// The width of one letter of the small chart text, in layout pixels. The
/// text has letters of one width, so the room a text takes can be worked out.
pub(crate) const LETTER_W: f64 = 6.6;

/// One end of a drawing: a time and a price.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub time: i64,
    pub price: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingKind {
    /// A line from one point to another.
    Trend,
    /// A level line across the whole chart.
    Horizontal,
    /// An upright line across the whole chart.
    Vertical,
    /// A line that starts at one point and goes on past the second.
    Ray,
    Rectangle,
    Alert,
    /// A level line that starts at one point and goes on to the right.
    HorizontalRay,
    /// A line that goes on past both of its points.
    Extended,
    /// A level line and an upright line through one point.
    Cross,
    /// Levels between two prices, at the Fibonacci ratios.
    Fib,
    /// An entry, a target and a stop loss. The target lies over the entry
    /// for a long position and under it for a short one.
    Position,
    /// A short text at a place on the chart.
    Text,
    /// A box that says how far two points are apart.
    Measure,
    /// Levels for how far a move can go on, counted from the end of a
    /// pullback. Three points: the start and the end of the move, then the
    /// end of the pullback.
    FibExtension,
    /// Lines beside a trend line, at the Fibonacci ratios of a width. Three
    /// points: two for the trend line, one for the width.
    FibChannel,
    /// Upright lines at 1, 2, 3, 5, 8, 13 ... times a length of time. Two
    /// points: where it starts, and one length further.
    FibTimeZone,
    /// Lines from one point through the Fibonacci levels of a move.
    FibFan,
    /// Upright lines at the Fibonacci ratios of a length of time. Three
    /// points: two for the length, one for where to count from.
    FibTime,
    /// Circles around the first point. The circle of ratio 1 goes through the second.
    FibCircles,
    /// A spiral around the first point that grows by the golden ratio with
    /// each quarter turn. It goes through the second point.
    FibSpiral,
    /// Half circles around the first point, on the side of the second.
    FibArcs,
    /// Arcs between two sides that start at one point. Three points: the
    /// tip, then one point on each side.
    FibWedge,
    /// Lines from the first point through the Fibonacci parts of the line
    /// between the second and the third point.
    Pitchfan,
    /// A box with lines at parts of its height and of its width.
    GannBox,
    /// A square of 5 by 5 fields, with lines and arcs from its first corner.
    /// It stays a square on the screen.
    GannSquareFixed,
    /// The same with any height and width.
    GannSquare,
    /// Lines from the first point at set slopes. The line of 1/1 goes through the second point.
    GannFan,
    /// A pattern of five points: X, A, B, C, D.
    Xabcd,
    /// A pattern of five points, with the ratios of the cypher pattern.
    Cypher,
    /// Seven points: two shoulders with a head between them, over a neckline.
    HeadShoulders,
    /// A pattern of four points: A, B, C, D.
    Abcd,
    /// Four points between two lines that run together.
    Triangle,
    /// Seven points: three moves the same way, with a pullback after each.
    ThreeDrives,
    /// Six points of an Elliott wave: 0, 1, 2, 3, 4, 5.
    ElliottImpulse,
    /// Four points: 0, A, B, C.
    ElliottCorrection,
    /// Six points: 0, A, B, C, D, E.
    ElliottTriangle,
    /// Four points: 0, W, X, Y.
    ElliottDouble,
    /// Six points: 0, W, X, Y, X, Z.
    ElliottTriple,
    /// Two lines that run side by side, with a dashed line in the middle.
    /// Three points: two for the first line, one for the width.
    ParallelChannel,
    /// The straight line that fits the closing prices between two bars
    /// best, with one line over it and one under it.
    RegressionTrend,
    /// A sloped line and a level line over the same bars. Three points:
    /// two for the sloped line, one for the price of the level line.
    FlatTopBottom,
    /// Two lines over the same bars. The second leans the other way than
    /// the first, like in a mirror. Three points: two for the first line,
    /// one for the end of the second.
    DisjointChannel,
    /// A middle line with lines beside it. Three points: the start, then
    /// the two ends of the far line. The middle line goes from the start
    /// through the middle of the far line.
    Pitchfork,
    /// A pitchfork whose middle line starts at the bar of the first point,
    /// at the price halfway between the first and the second point.
    SchiffPitchfork,
    /// A pitchfork whose middle line starts halfway between the first and
    /// the second point.
    ModifiedSchiff,
    /// A pitchfork whose lines aim from halfway between the first two
    /// points at the third point.
    InsidePitchfork,
    /// A line drawn by hand, with one stroke of the pointer.
    Brush,
    /// A wide see-through line drawn by hand.
    Highlighter,
    /// A line with an arrow head at its second point.
    Arrow,
    /// A circle around the first point. It goes through the second point.
    Circle,
    /// Three points: the two ends of the ellipse, and one for its width.
    Ellipse,
    /// A shape with three corners.
    TriangleShape,
    /// A box that can lean. Three points: the middles of two sides that
    /// lie across from each other, and one for the width.
    RotatedRectangle,
    /// A line through as many points as the user picks, with an arrow head at its end.
    Path,
    /// A shape with as many corners as the user picks.
    Polyline,
    /// Half of an ellipse. Three points: its two ends, and one for how far it bends.
    Arc,
    /// A bent line. Its two ends are picked. The third point is put in the
    /// middle and can be pulled to bend the line. The line goes through it.
    Curve,
    /// A line that also says how far its two ends are apart: in price, in
    /// percent, in bars and in time, and at which angle it runs on the screen.
    InfoLine,
    /// A line with the angle it has on the screen, counted from a level line.
    TrendAngle,
    /// Upright lines with the same gap between them. Two points: the first
    /// line and the second. The others follow.
    CyclicLines,
    /// Half circles side by side. Each is as wide as the gap between the two points.
    TimeCycles,
    /// A wave. Two points: one turn of the wave, and the next turn the other way.
    SineLine,
    /// How far two prices are apart.
    PriceRange,
    /// How far two times are apart.
    DateRange,
    /// A wide arrow from the first point to the second.
    ArrowMarker,
    /// A small arrow under its point. It shows up at the point.
    ArrowUp,
    /// A small arrow over its point. It shows down at the point.
    ArrowDown,
    /// A small mark with a text. The text shows while the pointer is on
    /// the mark, and while the mark is selected.
    Note,
    /// A pin with a text. The text shows like the text of a note.
    Pin,
    /// A text in a box, with a line to the point it is about. Two points:
    /// that point, then the place of the box.
    Callout,
    /// A box that shows the price of its point.
    PriceLabel,
    /// A small flag that stands on its point.
    FlagMark,
    /// A line that bends twice, like the letter S. Its two ends are picked.
    /// Two more points are put on it and can be pulled. The line goes through both.
    DoubleCurve,
}

/// The levels of a Fibonacci retracement. 0 is at the end of the move, 1 at its start.
pub const FIB_LEVELS: [f64; 7] = [0.0, 0.236, 0.382, 0.5, 0.618, 0.786, 1.0];
/// The levels of a trend-based fib extension: how far the next move goes, in lengths of the first move.
pub const FIB_EXTENSION_LEVELS: [f64; 6] = [0.0, 0.382, 0.618, 1.0, 1.618, 2.618];
/// The lines of a fib channel, in widths of the channel.
pub const FIB_CHANNEL_LEVELS: [f64; 5] = [0.0, 0.382, 0.618, 1.0, 1.618];
/// The lines of a fib time zone, in lengths of time.
pub const FIB_ZONE_STEPS: [i64; 11] = [0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89];
/// The lines of a fib speed resistance fan, as parts of the move.
pub const FIB_FAN_LEVELS: [f64; 5] = [0.25, 0.382, 0.5, 0.618, 0.75];
/// The lines of a trend-based fib time, in lengths of time.
pub const FIB_TIME_LEVELS: [f64; 8] = [0.0, 0.382, 0.618, 1.0, 1.382, 1.618, 2.0, 2.618];
/// The circles of the fib circles, in lengths of the line between its two points.
pub const FIB_CIRCLE_LEVELS: [f64; 6] = [0.382, 0.5, 0.618, 1.0, 1.618, 2.618];
/// The half circles of the fib speed resistance arcs, and the arcs of the fib wedge.
pub const FIB_ARC_LEVELS: [f64; 6] = [0.236, 0.382, 0.5, 0.618, 0.786, 1.0];
/// The lines of a pitchfan, as parts of the way from the middle to each end.
pub const PITCHFAN_LEVELS: [f64; 6] = [0.25, 0.382, 0.5, 0.618, 0.75, 1.0];
/// The lines of a Gann box, as parts of its height and of its width.
pub const GANN_BOX_LEVELS: [f64; 7] = [0.0, 0.25, 0.382, 0.5, 0.618, 0.75, 1.0];
/// The lines of a Gann fan: parts of the price, parts of the time, and the
/// name. 2/1 rises twice as fast as 1/1.
pub const GANN_FAN_LINES: [(f64, f64, &str); 9] = [
    (1.0, 8.0, "1/8"),
    (1.0, 4.0, "1/4"),
    (1.0, 3.0, "1/3"),
    (1.0, 2.0, "1/2"),
    (1.0, 1.0, "1/1"),
    (2.0, 1.0, "2/1"),
    (3.0, 1.0, "3/1"),
    (4.0, 1.0, "4/1"),
    (8.0, 1.0, "8/1"),
];
/// How many fields a Gann square has along each side.
pub const GANN_SQUARE_FIELDS: usize = 5;
/// How strong the soft fill between two level lines is. 0 is none, 1 is
/// full color. It is low, because the screen mixes colors in a way that
/// makes a light color over a dark ground look stronger than its number.
const LEVEL_FILL: f32 = 0.06;

/// The most levels a Fibonacci tool can have.
pub const MOST_LEVELS: usize = 24;
/// A level can not be further from 0 than this.
pub const MOST_LEVEL: f64 = 50.0;
/// The most bar lengths a drawing can be tied to.
pub const MOST_BAR_LENGTHS: usize = 40;

/// The levels a tool of this kind has until the user picks others. Empty
/// for a kind whose levels can not be changed.
pub fn default_levels(kind: DrawingKind) -> &'static [f64] {
    match kind {
        DrawingKind::Fib => &FIB_LEVELS,
        DrawingKind::FibExtension => &FIB_EXTENSION_LEVELS,
        DrawingKind::FibChannel => &FIB_CHANNEL_LEVELS,
        DrawingKind::FibFan => &FIB_FAN_LEVELS,
        DrawingKind::FibTime => &FIB_TIME_LEVELS,
        DrawingKind::FibCircles => &FIB_CIRCLE_LEVELS,
        DrawingKind::FibArcs | DrawingKind::FibWedge => &FIB_ARC_LEVELS,
        DrawingKind::Pitchfan => &PITCHFAN_LEVELS,
        DrawingKind::GannBox => &GANN_BOX_LEVELS,
        _ => &[],
    }
}

/// A level as it is kept: three places after the point are enough.
fn rounded_level(ratio: f64) -> f64 {
    (ratio * 1000.0).round() / 1000.0
}

/// Put levels in canonical order: lowest ratio first, each rounded ratio
/// once. `None` for levels that are not allowed.
pub fn normalize_levels(levels: &[(f64, u32)]) -> Option<Vec<(f64, u32)>> {
    if levels.len() > MOST_LEVELS
        || !levels.iter().all(|(ratio, color)| {
            ratio.is_finite() && ratio.abs() <= MOST_LEVEL && *color <= 0xFFFFFF
        })
    {
        return None;
    }
    let mut tidy: Vec<(f64, u32)> = levels
        .iter()
        .map(|(ratio, color)| (rounded_level(*ratio), *color))
        .collect();
    tidy.sort_by(|a, b| a.0.total_cmp(&b.0));
    tidy.dedup_by(|later, first| later.0 == first.0);
    Some(tidy)
}

/// Canonicalize the active rows of the settings editor. A row whose ratio
/// is incomplete or outside the allowed range is ignored while it is being
/// edited; the limits and ordering still have one Rust implementation.
pub fn normalize_entered_levels(levels: &[(f64, u32)]) -> Option<Vec<(f64, u32)>> {
    let usable: Vec<_> = levels
        .iter()
        .copied()
        .filter(|(ratio, color)| {
            ratio.is_finite() && ratio.abs() <= MOST_LEVEL && *color <= 0xFFFFFF
        })
        .collect();
    normalize_levels(&usable)
}

/// Normalize a tool's levels for storage. An empty list stands for its
/// defaults, and drawings without configurable levels always keep none.
pub fn tidy_levels(kind: DrawingKind, levels: &[(f64, u32)]) -> Option<Vec<(f64, u32)>> {
    let tidy = normalize_levels(levels)?;
    let start = default_levels(kind);
    if start.is_empty() {
        return Some(Vec::new());
    }
    let as_started = tidy.len() == start.len()
        && tidy
            .iter()
            .zip(start)
            .all(|((ratio, color), first)| ratio == first && *color == level_color(*first));
    Some(if as_started { Vec::new() } else { tidy })
}

/// The color of one Fibonacci level. A ratio has the same color in every
/// Fibonacci tool, so 0.618 is found at a glance. These are the colors
/// TradingView gives its levels.
pub fn level_color(ratio: f64) -> u32 {
    match (ratio * 1000.0).round() as i64 {
        0 | 1000 => 0x787B86,
        236 | 250 | 2618 => 0xF23645,
        382 | 1382 => 0xFF9800,
        500 => 0x4CAF50,
        618 | 2000 => 0x089981,
        750 | 786 => 0x00BCD4,
        1618 => 0x2962FF,
        3618 => 0x9C27B0,
        4236 => 0xE91E63,
        _ => 0x787B86,
    }
}

impl DrawingKind {
    /// True for a tool whose lines stand for Fibonacci ratios. Each of them
    /// can have its own color. A fib time zone counts whole lengths of
    /// time, not ratios, so it has one color.
    pub fn has_level_colors(self) -> bool {
        use DrawingKind::*;
        matches!(
            self,
            Fib | FibExtension
                | FibChannel
                | FibFan
                | FibTime
                | FibCircles
                | FibArcs
                | FibWedge
                | Pitchfan
                | GannBox
                | GannFan
        ) || self.is_pitchfork()
    }

    /// True for a drawing that one click places.
    pub fn one_point(self) -> bool {
        use DrawingKind::*;
        matches!(
            self,
            Horizontal
                | Vertical
                | Alert
                | HorizontalRay
                | Cross
                | Text
                | ArrowUp
                | ArrowDown
                | Note
                | Pin
                | PriceLabel
                | FlagMark
        )
    }

    /// True for a drawing whose text is what it shows: a text, a note, a
    /// pin or a callout. Its text is typed where other drawings have a name.
    pub fn has_text(self) -> bool {
        matches!(
            self,
            DrawingKind::Text | DrawingKind::Note | DrawingKind::Pin | DrawingKind::Callout
        )
    }

    /// True for a note or a pin. Its text is only shown while the pointer
    /// is on it, and while it is selected.
    pub(crate) fn pops_text(self) -> bool {
        matches!(self, DrawingKind::Note | DrawingKind::Pin)
    }

    /// True for a tool whose levels the user can change: which ratios it
    /// has, and the color of each. See [`default_levels`].
    pub fn has_levels(self) -> bool {
        !default_levels(self).is_empty()
    }

    /// True for a drawing made with one stroke of the pointer: the brush
    /// and the highlighter. It has a point for each small step of the stroke.
    pub fn freehand(self) -> bool {
        matches!(self, DrawingKind::Brush | DrawingKind::Highlighter)
    }

    /// True for a drawing with as many points as the user likes: a stroke,
    /// a path or a polyline. It has at least two.
    pub fn any_points(self) -> bool {
        self.freehand() || matches!(self, DrawingKind::Path | DrawingKind::Polyline)
    }

    /// The most points a drawing of this kind can have.
    pub fn most_points(self) -> usize {
        match self {
            _ if self.freehand() => MOST_STROKE_POINTS,
            DrawingKind::Path | DrawingKind::Polyline => MOST_PATH_POINTS,
            _ => self.points() as usize,
        }
    }

    /// True for the four kinds of pitchfork.
    pub(crate) fn is_pitchfork(self) -> bool {
        matches!(
            self,
            DrawingKind::Pitchfork
                | DrawingKind::SchiffPitchfork
                | DrawingKind::ModifiedSchiff
                | DrawingKind::InsidePitchfork
        )
    }

    /// How many clicks place the drawing. That is one for each of its
    /// points, but for a curve and a double curve: the points that bend
    /// them are put there for the user. A drawing with any number of points
    /// has no set number.
    pub fn clicks(self) -> u8 {
        if self.is_bent() { 2 } else { self.points() }
    }

    /// True for a curve and a double curve.
    pub(crate) fn is_bent(self) -> bool {
        matches!(self, DrawingKind::Curve | DrawingKind::DoubleCurve)
    }

    /// How many points the drawing has: from one to seven. For a drawing
    /// with any number of points this is the least: two.
    pub fn points(self) -> u8 {
        use DrawingKind::*;
        match self {
            _ if self.one_point() => 1,
            FibExtension | FibChannel | FibTime | FibWedge | Pitchfan => 3,
            ParallelChannel | FlatTopBottom | DisjointChannel | Ellipse | TriangleShape
            | RotatedRectangle | Arc | Curve => 3,
            _ if self.is_pitchfork() => 3,
            Abcd | Triangle | ElliottCorrection | ElliottDouble | DoubleCurve => 4,
            Xabcd | Cypher => 5,
            ElliottImpulse | ElliottTriangle | ElliottTriple => 6,
            HeadShoulders | ThreeDrives => 7,
            _ => 2,
        }
    }

    /// True for a drawing that the newer drawing code makes: curves, Gann
    /// tools, chart patterns and waves. See `shapes.rs`.
    pub(crate) fn has_shape(self) -> bool {
        self.number() >= DrawingKind::FibCircles.number()
    }

    /// True for a pattern or a wave: a path through all of its points.
    pub(crate) fn is_path(self) -> bool {
        (DrawingKind::Xabcd.number()..=DrawingKind::ElliottTriple.number()).contains(&self.number())
    }

    /// What each point of the drawing is, for the hint line. Empty for a
    /// drawing whose hint is written out by hand.
    pub(crate) fn point_names(self) -> &'static [&'static str] {
        use DrawingKind::*;
        match self {
            FibWedge => &[
                "the tip",
                "a point on one side",
                "a point on the other side",
            ],
            Pitchfan => &[
                "the point the lines start from",
                "one end of the far line",
                "the other end of the far line",
            ],
            Xabcd | Cypher => &["point X", "point A", "point B", "point C", "point D"],
            Abcd | Triangle => &["point A", "point B", "point C", "point D"],
            HeadShoulders => &[
                "the start",
                "the left shoulder",
                "the first point of the neckline",
                "the head",
                "the second point of the neckline",
                "the right shoulder",
                "the end",
            ],
            ThreeDrives => &[
                "the start",
                "the end of drive 1",
                "the end of the first pullback",
                "the end of drive 2",
                "the end of the second pullback",
                "the end of drive 3",
                "the end",
            ],
            ElliottImpulse => &[
                "point 0", "point 1", "point 2", "point 3", "point 4", "point 5",
            ],
            ElliottCorrection => &["point 0", "point A", "point B", "point C"],
            ElliottTriangle => &[
                "point 0", "point A", "point B", "point C", "point D", "point E",
            ],
            ElliottDouble => &["point 0", "point W", "point X", "point Y"],
            ElliottTriple => &[
                "point 0",
                "point W",
                "point X",
                "point Y",
                "the second point X",
                "point Z",
            ],
            ParallelChannel => &[
                "the first point of the first line",
                "the second point of the first line",
                "a point that sets the width",
            ],
            FlatTopBottom => &[
                "the first point of the sloped line",
                "the second point of the sloped line",
                "the price of the level line",
            ],
            DisjointChannel => &[
                "the first point of the first line",
                "the second point of the first line",
                "the end of the second line",
            ],
            Pitchfork | SchiffPitchfork | ModifiedSchiff | InsidePitchfork => &[
                "the start of the move",
                "the end of the move",
                "the end of the pullback",
            ],
            Ellipse => &[
                "one end of the ellipse",
                "the other end",
                "a point that sets the width",
            ],
            TriangleShape => &["the first corner", "the second corner", "the third corner"],
            RotatedRectangle => &[
                "the middle of one side",
                "the middle of the side across from it",
                "a point that sets the width",
            ],
            Arc => &[
                "one end of the arc",
                "the other end",
                "a point that sets how far it bends",
            ],
            _ => &[],
        }
    }

    /// The short text written at each point of a pattern or a wave.
    pub(crate) fn point_marks(self) -> &'static [&'static str] {
        use DrawingKind::*;
        match self {
            Xabcd | Cypher => &["X", "A", "B", "C", "D"],
            Abcd | Triangle => &["A", "B", "C", "D"],
            HeadShoulders => &["", "Left shoulder", "", "Head", "", "Right shoulder", ""],
            ThreeDrives => &["", "Drive 1", "", "Drive 2", "", "Drive 3", ""],
            ElliottImpulse => &["(0)", "(1)", "(2)", "(3)", "(4)", "(5)"],
            ElliottCorrection => &["(0)", "(A)", "(B)", "(C)"],
            ElliottTriangle => &["(0)", "(A)", "(B)", "(C)", "(D)", "(E)"],
            ElliottDouble => &["(0)", "(W)", "(X)", "(Y)"],
            ElliottTriple => &["(0)", "(W)", "(X)", "(Y)", "(X)", "(Z)"],
            _ => &[],
        }
    }

    /// A line with two ends that can each be moved alone. Shift snaps it.
    fn line_like(self) -> bool {
        use DrawingKind::*;
        matches!(
            self,
            Trend | Ray | Extended | Arrow | InfoLine | TrendAngle | ArrowMarker
        )
    }

    /// The name the user sees.
    pub fn name(self) -> &'static str {
        match self {
            DrawingKind::Trend => "Trend line",
            DrawingKind::Horizontal => "Horizontal line",
            DrawingKind::Vertical => "Vertical line",
            DrawingKind::Ray => "Ray",
            DrawingKind::Rectangle => "Box",
            DrawingKind::Alert => "Alert",
            DrawingKind::HorizontalRay => "Horizontal ray",
            DrawingKind::Extended => "Extended line",
            DrawingKind::Cross => "Cross line",
            DrawingKind::Fib => "Fib retracement",
            DrawingKind::Position => "Long or short position",
            DrawingKind::Text => "Text",
            DrawingKind::Measure => "Measure",
            DrawingKind::FibExtension => "Trend-based fib extension",
            DrawingKind::FibChannel => "Fib channel",
            DrawingKind::FibTimeZone => "Fib time zone",
            DrawingKind::FibFan => "Fib speed resistance fan",
            DrawingKind::FibTime => "Trend-based fib time",
            DrawingKind::FibCircles => "Fib circles",
            DrawingKind::FibSpiral => "Fib spiral",
            DrawingKind::FibArcs => "Fib speed resistance arcs",
            DrawingKind::FibWedge => "Fib wedge",
            DrawingKind::Pitchfan => "Pitchfan",
            DrawingKind::GannBox => "Gann box",
            DrawingKind::GannSquareFixed => "Gann square fixed",
            DrawingKind::GannSquare => "Gann square",
            DrawingKind::GannFan => "Gann fan",
            DrawingKind::Xabcd => "XABCD pattern",
            DrawingKind::Cypher => "Cypher pattern",
            DrawingKind::HeadShoulders => "Head and shoulders",
            DrawingKind::Abcd => "ABCD pattern",
            DrawingKind::Triangle => "Triangle pattern",
            DrawingKind::ThreeDrives => "Three drives pattern",
            DrawingKind::ElliottImpulse => "Elliott impulse wave (1·2·3·4·5)",
            DrawingKind::ElliottCorrection => "Elliott correction wave (A·B·C)",
            DrawingKind::ElliottTriangle => "Elliott triangle wave (A·B·C·D·E)",
            DrawingKind::ElliottDouble => "Elliott double combo wave (W·X·Y)",
            DrawingKind::ElliottTriple => "Elliott triple combo wave (W·X·Y·X·Z)",
            DrawingKind::ParallelChannel => "Parallel channel",
            DrawingKind::RegressionTrend => "Regression trend",
            DrawingKind::FlatTopBottom => "Flat top/bottom",
            DrawingKind::DisjointChannel => "Disjoint channel",
            DrawingKind::Pitchfork => "Pitchfork",
            DrawingKind::SchiffPitchfork => "Schiff pitchfork",
            DrawingKind::ModifiedSchiff => "Modified Schiff pitchfork",
            DrawingKind::InsidePitchfork => "Inside pitchfork",
            DrawingKind::Brush => "Brush",
            DrawingKind::Highlighter => "Highlighter",
            DrawingKind::Arrow => "Arrow",
            DrawingKind::Circle => "Circle",
            DrawingKind::Ellipse => "Ellipse",
            DrawingKind::TriangleShape => "Triangle",
            DrawingKind::RotatedRectangle => "Rotated rectangle",
            DrawingKind::Path => "Path",
            DrawingKind::Polyline => "Polyline",
            DrawingKind::Arc => "Arc",
            DrawingKind::Curve => "Curve",
            DrawingKind::InfoLine => "Info line",
            DrawingKind::TrendAngle => "Trend angle",
            DrawingKind::CyclicLines => "Cyclic lines",
            DrawingKind::TimeCycles => "Time cycles",
            DrawingKind::SineLine => "Sine line",
            DrawingKind::PriceRange => "Price range",
            DrawingKind::DateRange => "Date range",
            DrawingKind::ArrowMarker => "Arrow marker",
            DrawingKind::ArrowUp => "Arrow mark up",
            DrawingKind::ArrowDown => "Arrow mark down",
            DrawingKind::Note => "Note",
            DrawingKind::Pin => "Pin",
            DrawingKind::Callout => "Callout",
            DrawingKind::PriceLabel => "Price label",
            DrawingKind::FlagMark => "Flag mark",
            DrawingKind::DoubleCurve => "Double curve",
        }
    }

    /// The number of the kind, as the page and the saved text use it.
    pub fn number(self) -> u8 {
        match self {
            DrawingKind::Trend => 1,
            DrawingKind::Horizontal => 2,
            DrawingKind::Vertical => 3,
            DrawingKind::Ray => 4,
            DrawingKind::Rectangle => 5,
            DrawingKind::Alert => 6,
            DrawingKind::HorizontalRay => 7,
            DrawingKind::Extended => 8,
            DrawingKind::Cross => 9,
            DrawingKind::Fib => 10,
            DrawingKind::Position => 11,
            DrawingKind::Text => 12,
            DrawingKind::Measure => 13,
            DrawingKind::FibExtension => 14,
            DrawingKind::FibChannel => 15,
            DrawingKind::FibTimeZone => 16,
            DrawingKind::FibFan => 17,
            DrawingKind::FibTime => 18,
            DrawingKind::FibCircles => 19,
            DrawingKind::FibSpiral => 20,
            DrawingKind::FibArcs => 21,
            DrawingKind::FibWedge => 22,
            DrawingKind::Pitchfan => 23,
            DrawingKind::GannBox => 24,
            DrawingKind::GannSquareFixed => 25,
            DrawingKind::GannSquare => 26,
            DrawingKind::GannFan => 27,
            DrawingKind::Xabcd => 28,
            DrawingKind::Cypher => 29,
            DrawingKind::HeadShoulders => 30,
            DrawingKind::Abcd => 31,
            DrawingKind::Triangle => 32,
            DrawingKind::ThreeDrives => 33,
            DrawingKind::ElliottImpulse => 34,
            DrawingKind::ElliottCorrection => 35,
            DrawingKind::ElliottTriangle => 36,
            DrawingKind::ElliottDouble => 37,
            DrawingKind::ElliottTriple => 38,
            DrawingKind::ParallelChannel => 39,
            DrawingKind::RegressionTrend => 40,
            DrawingKind::FlatTopBottom => 41,
            DrawingKind::DisjointChannel => 42,
            DrawingKind::Pitchfork => 43,
            DrawingKind::SchiffPitchfork => 44,
            DrawingKind::ModifiedSchiff => 45,
            DrawingKind::InsidePitchfork => 46,
            DrawingKind::Brush => 47,
            DrawingKind::Highlighter => 48,
            DrawingKind::Arrow => 49,
            DrawingKind::Circle => 50,
            DrawingKind::Ellipse => 51,
            DrawingKind::TriangleShape => 52,
            DrawingKind::RotatedRectangle => 53,
            DrawingKind::Path => 54,
            DrawingKind::Polyline => 55,
            DrawingKind::Arc => 56,
            DrawingKind::Curve => 57,
            DrawingKind::InfoLine => 58,
            DrawingKind::TrendAngle => 59,
            DrawingKind::CyclicLines => 60,
            DrawingKind::TimeCycles => 61,
            DrawingKind::SineLine => 62,
            DrawingKind::PriceRange => 63,
            DrawingKind::DateRange => 64,
            DrawingKind::ArrowMarker => 65,
            DrawingKind::ArrowUp => 66,
            DrawingKind::ArrowDown => 67,
            DrawingKind::Note => 68,
            DrawingKind::Pin => 69,
            DrawingKind::Callout => 70,
            DrawingKind::PriceLabel => 71,
            DrawingKind::FlagMark => 72,
            DrawingKind::DoubleCurve => 73,
        }
    }

    /// The word a new text, note, pin or callout starts with.
    pub(crate) fn first_text(self) -> &'static str {
        match self {
            DrawingKind::Pin => "Pin",
            DrawingKind::Callout => "Callout",
            _ => "Note",
        }
    }

    /// The keys that pick the tool: Alt with one more key. It gives the
    /// place of that key on the keyboard, if Shift is held too, and how the
    /// keys are written for the user. `None` for a tool with no keys.
    pub fn shortcut(self) -> Option<(&'static str, bool, &'static str)> {
        match self {
            DrawingKind::Trend => Some(("KeyT", false, "Alt+T")),
            DrawingKind::Horizontal => Some(("KeyH", false, "Alt+H")),
            DrawingKind::Vertical => Some(("KeyV", false, "Alt+V")),
            DrawingKind::Rectangle => Some(("KeyR", true, "Alt+Shift+R")),
            DrawingKind::HorizontalRay => Some(("KeyJ", false, "Alt+J")),
            DrawingKind::Cross => Some(("KeyC", false, "Alt+C")),
            DrawingKind::Fib => Some(("KeyF", false, "Alt+F")),
            _ => None,
        }
    }

    /// One more line for a tool whose name does not say it all.
    pub fn about(self) -> &'static str {
        match self {
            DrawingKind::Ray => "a line that goes on past its second point",
            DrawingKind::Extended => "a line that goes on past both of its points",
            DrawingKind::HorizontalRay => {
                "a level line that starts at one point and goes on to the right"
            }
            DrawingKind::Cross => "a level line and an upright line through one point",
            DrawingKind::Fib => "levels between the start and the end of a move",
            DrawingKind::FibExtension => {
                "three clicks: the start and the end of a move, then the end of the pullback. Levels for how far the next move can go."
            }
            DrawingKind::FibChannel => {
                "three clicks: two for a trend line, one for the width. Lines beside the trend line at the Fibonacci ratios."
            }
            DrawingKind::FibTimeZone => {
                "upright lines at 1, 2, 3, 5, 8, 13 and so on times a length of time"
            }
            DrawingKind::FibFan => "lines from one point through the Fibonacci levels of a move",
            DrawingKind::FibTime => {
                "three clicks: two for a length of time, one for where to count from. Upright lines at the Fibonacci ratios of that length."
            }
            DrawingKind::Position => "an entry, a target and a stop, with the reward for the risk.",
            DrawingKind::Measure => {
                "how far two points are apart, in price, percent, bars and time"
            }
            DrawingKind::Alert => "tells you when the price crosses it, while this page is open",
            DrawingKind::FibCircles => {
                "circles around the first point. The circle of 1 goes through the second point."
            }
            DrawingKind::FibSpiral => {
                "a spiral around the first point that goes through the second"
            }
            DrawingKind::FibArcs => {
                "half circles around the first point, on the side of the second"
            }
            DrawingKind::FibWedge => {
                "three clicks: the tip, then a point on each side. Arcs between the two sides."
            }
            DrawingKind::Pitchfan => {
                "three clicks: the start, then the two ends of the far line. Lines from the start through parts of that line."
            }
            DrawingKind::GannBox => "a box with lines at parts of its height and of its width",
            DrawingKind::GannSquareFixed => {
                "a square of 5 by 5 fields with lines and arcs from its first corner. It stays a square."
            }
            DrawingKind::GannSquare => {
                "5 by 5 fields with lines and arcs from the first corner, with any height and width"
            }
            DrawingKind::GannFan => {
                "lines from the first point at set slopes. The line of 1/1 goes through the second point."
            }
            DrawingKind::Xabcd => "five clicks: X, A, B, C, D. It shows how the moves compare.",
            DrawingKind::Cypher => {
                "five clicks: X, A, B, C, D, with the ratios of the cypher pattern"
            }
            DrawingKind::HeadShoulders => {
                "seven clicks: the start, the left shoulder, the neckline, the head, the neckline, the right shoulder, the end"
            }
            DrawingKind::Abcd => "four clicks: A, B, C, D. It shows how the moves compare.",
            DrawingKind::Triangle => "four clicks: A, B, C, D. Two lines that run together.",
            DrawingKind::ThreeDrives => {
                "seven clicks: three moves the same way, with a pullback after each"
            }
            DrawingKind::ElliottImpulse => "six clicks: 0, 1, 2, 3, 4, 5",
            DrawingKind::ElliottCorrection => "four clicks: 0, A, B, C",
            DrawingKind::ElliottTriangle => "six clicks: 0, A, B, C, D, E",
            DrawingKind::ElliottDouble => "four clicks: 0, W, X, Y",
            DrawingKind::ElliottTriple => "six clicks: 0, W, X, Y, X, Z",
            DrawingKind::ParallelChannel => {
                "three clicks: two for a line, one for the width. Two lines side by side, with a dashed line in the middle."
            }
            DrawingKind::RegressionTrend => {
                "two clicks: a first bar and a last bar. The straight line that fits their closing prices best, with a line two standard deviations over it and one under it."
            }
            DrawingKind::FlatTopBottom => {
                "three clicks: two for a sloped line, one for the price of a level line over the same bars"
            }
            DrawingKind::DisjointChannel => {
                "three clicks: two for a line, one for the end of a second line that leans the other way"
            }
            DrawingKind::Pitchfork => {
                "three clicks: the start of a move, its end, and the end of the pullback. A middle line from the start, with lines beside it."
            }
            DrawingKind::SchiffPitchfork => {
                "a pitchfork whose middle line starts at the bar of the first point, at the price halfway to the second"
            }
            DrawingKind::ModifiedSchiff => {
                "a pitchfork whose middle line starts halfway between the first two points"
            }
            DrawingKind::InsidePitchfork => {
                "a pitchfork whose lines aim from halfway between the first two points at the third"
            }
            DrawingKind::Brush => {
                "press and draw a line by hand. The brush stays on for the next line."
            }
            DrawingKind::Highlighter => "press and draw a wide see-through line by hand",
            DrawingKind::Arrow => "a line with an arrow head at its second point",
            DrawingKind::Circle => "two clicks: the middle, then a point on the circle",
            DrawingKind::Ellipse => "three clicks: the two ends, then a point for the width",
            DrawingKind::TriangleShape => "three clicks: one for each corner",
            DrawingKind::RotatedRectangle => {
                "three clicks: the middles of two sides that lie across from each other, then a point for the width. A box that can lean."
            }
            DrawingKind::Path => {
                "a line through as many points as you click, with an arrow head at its end. Click the last point again to end it."
            }
            DrawingKind::Polyline => {
                "a shape with as many corners as you click. Click the first point to close it."
            }
            DrawingKind::Arc => "three clicks: the two ends, then a point for how far it bends",
            DrawingKind::Curve => {
                "two clicks: the two ends. Then pull the point in the middle to bend it."
            }
            DrawingKind::InfoLine => {
                "a line that says how far its ends are apart: in price, percent, bars and time, and its angle"
            }
            DrawingKind::TrendAngle => "a line with the angle it has on the screen",
            DrawingKind::CyclicLines => {
                "two clicks: the first line and the second. Upright lines follow with the same gap."
            }
            DrawingKind::TimeCycles => {
                "two clicks: where the first half circle starts and where it ends. The others follow with the same width."
            }
            DrawingKind::SineLine => {
                "two clicks: a high or a low of the wave, then the next turn the other way"
            }
            DrawingKind::PriceRange => "how far two prices are apart, in price and in percent",
            DrawingKind::DateRange => "how far two times are apart, in bars and in time",
            DrawingKind::ArrowMarker => "a wide arrow from the first point to the second",
            DrawingKind::ArrowUp => "a small arrow under a point that shows up at it",
            DrawingKind::ArrowDown => "a small arrow over a point that shows down at it",
            DrawingKind::Note => {
                "a small mark with a text. The text shows while the pointer is on the mark."
            }
            DrawingKind::Pin => {
                "a pin with a text. The text shows while the pointer is on the pin."
            }
            DrawingKind::Callout => {
                "two clicks: the point it is about, then the place of the text. A text in a box with a line to that point."
            }
            DrawingKind::PriceLabel => "a box that shows the price of its point",
            DrawingKind::FlagMark => "a small flag that stands on a point",
            DrawingKind::DoubleCurve => {
                "two clicks: the two ends. Then pull the two points on the line to bend it like an S."
            }
            DrawingKind::Text => "a short text at a place on the chart",
            _ => "",
        }
    }

    pub fn from_number(number: u64) -> Option<Self> {
        Some(match number {
            1 => DrawingKind::Trend,
            2 => DrawingKind::Horizontal,
            3 => DrawingKind::Vertical,
            4 => DrawingKind::Ray,
            5 => DrawingKind::Rectangle,
            6 => DrawingKind::Alert,
            7 => DrawingKind::HorizontalRay,
            8 => DrawingKind::Extended,
            9 => DrawingKind::Cross,
            10 => DrawingKind::Fib,
            11 => DrawingKind::Position,
            12 => DrawingKind::Text,
            13 => DrawingKind::Measure,
            14 => DrawingKind::FibExtension,
            15 => DrawingKind::FibChannel,
            16 => DrawingKind::FibTimeZone,
            17 => DrawingKind::FibFan,
            18 => DrawingKind::FibTime,
            19 => DrawingKind::FibCircles,
            20 => DrawingKind::FibSpiral,
            21 => DrawingKind::FibArcs,
            22 => DrawingKind::FibWedge,
            23 => DrawingKind::Pitchfan,
            24 => DrawingKind::GannBox,
            25 => DrawingKind::GannSquareFixed,
            26 => DrawingKind::GannSquare,
            27 => DrawingKind::GannFan,
            28 => DrawingKind::Xabcd,
            29 => DrawingKind::Cypher,
            30 => DrawingKind::HeadShoulders,
            31 => DrawingKind::Abcd,
            32 => DrawingKind::Triangle,
            33 => DrawingKind::ThreeDrives,
            34 => DrawingKind::ElliottImpulse,
            35 => DrawingKind::ElliottCorrection,
            36 => DrawingKind::ElliottTriangle,
            37 => DrawingKind::ElliottDouble,
            38 => DrawingKind::ElliottTriple,
            39 => DrawingKind::ParallelChannel,
            40 => DrawingKind::RegressionTrend,
            41 => DrawingKind::FlatTopBottom,
            42 => DrawingKind::DisjointChannel,
            43 => DrawingKind::Pitchfork,
            44 => DrawingKind::SchiffPitchfork,
            45 => DrawingKind::ModifiedSchiff,
            46 => DrawingKind::InsidePitchfork,
            47 => DrawingKind::Brush,
            48 => DrawingKind::Highlighter,
            49 => DrawingKind::Arrow,
            50 => DrawingKind::Circle,
            51 => DrawingKind::Ellipse,
            52 => DrawingKind::TriangleShape,
            53 => DrawingKind::RotatedRectangle,
            54 => DrawingKind::Path,
            55 => DrawingKind::Polyline,
            56 => DrawingKind::Arc,
            57 => DrawingKind::Curve,
            58 => DrawingKind::InfoLine,
            59 => DrawingKind::TrendAngle,
            60 => DrawingKind::CyclicLines,
            61 => DrawingKind::TimeCycles,
            62 => DrawingKind::SineLine,
            63 => DrawingKind::PriceRange,
            64 => DrawingKind::DateRange,
            65 => DrawingKind::ArrowMarker,
            66 => DrawingKind::ArrowUp,
            67 => DrawingKind::ArrowDown,
            68 => DrawingKind::Note,
            69 => DrawingKind::Pin,
            70 => DrawingKind::Callout,
            71 => DrawingKind::PriceLabel,
            72 => DrawingKind::FlagMark,
            73 => DrawingKind::DoubleCurve,
            _ => return None,
        })
    }
}

/// How many drawing tools there are. Their numbers go from 1 to this.
pub const TOOL_COUNT: u64 = 73;

/// A part of a group, with a heading of its own in the list.
pub struct ToolSection {
    pub name: &'static str,
    pub tools: &'static [DrawingKind],
}

/// Tools that belong together. The toolbar shows one button for a group.
/// A group with more than one tool opens a list of its tools, so the bar
/// stays short when more tools are added. The list has one heading for
/// each section.
pub struct ToolGroup {
    pub name: &'static str,
    pub sections: &'static [ToolSection],
}

impl ToolGroup {
    /// All tools of the group, in the order of the list.
    pub fn tools(&self) -> impl Iterator<Item = DrawingKind> + '_ {
        self.sections
            .iter()
            .flat_map(|section| section.tools.iter().copied())
    }
}

/// The toolbar, from left to right. Inside a group, the first tool is the
/// one the button shows until the user picks another.
pub const TOOL_GROUPS: [ToolGroup; 6] = [
    ToolGroup {
        name: "Lines",
        sections: &[
            ToolSection {
                name: "Lines",
                tools: &[
                    DrawingKind::Trend,
                    DrawingKind::Ray,
                    DrawingKind::InfoLine,
                    DrawingKind::Extended,
                    DrawingKind::TrendAngle,
                    DrawingKind::Horizontal,
                    DrawingKind::HorizontalRay,
                    DrawingKind::Vertical,
                    DrawingKind::Cross,
                ],
            },
            ToolSection {
                name: "Channels",
                tools: &[
                    DrawingKind::ParallelChannel,
                    DrawingKind::RegressionTrend,
                    DrawingKind::FlatTopBottom,
                    DrawingKind::DisjointChannel,
                ],
            },
            ToolSection {
                name: "Pitchforks",
                tools: &[
                    DrawingKind::Pitchfork,
                    DrawingKind::SchiffPitchfork,
                    DrawingKind::ModifiedSchiff,
                    DrawingKind::InsidePitchfork,
                ],
            },
        ],
    },
    ToolGroup {
        name: "Fibonacci and Gann",
        sections: &[
            ToolSection {
                name: "Fibonacci",
                tools: &[
                    DrawingKind::Fib,
                    DrawingKind::FibExtension,
                    DrawingKind::FibChannel,
                    DrawingKind::FibTimeZone,
                    DrawingKind::FibFan,
                    DrawingKind::FibTime,
                    DrawingKind::FibCircles,
                    DrawingKind::FibSpiral,
                    DrawingKind::FibArcs,
                    DrawingKind::FibWedge,
                    DrawingKind::Pitchfan,
                ],
            },
            ToolSection {
                name: "Gann",
                tools: &[
                    DrawingKind::GannBox,
                    DrawingKind::GannSquareFixed,
                    DrawingKind::GannSquare,
                    DrawingKind::GannFan,
                ],
            },
        ],
    },
    ToolGroup {
        name: "Patterns",
        sections: &[
            ToolSection {
                name: "Chart patterns",
                tools: &[
                    DrawingKind::Xabcd,
                    DrawingKind::Cypher,
                    DrawingKind::HeadShoulders,
                    DrawingKind::Abcd,
                    DrawingKind::Triangle,
                    DrawingKind::ThreeDrives,
                ],
            },
            ToolSection {
                name: "Elliott waves",
                tools: &[
                    DrawingKind::ElliottImpulse,
                    DrawingKind::ElliottCorrection,
                    DrawingKind::ElliottTriangle,
                    DrawingKind::ElliottDouble,
                    DrawingKind::ElliottTriple,
                ],
            },
            ToolSection {
                name: "Cycles",
                tools: &[
                    DrawingKind::CyclicLines,
                    DrawingKind::TimeCycles,
                    DrawingKind::SineLine,
                ],
            },
        ],
    },
    ToolGroup {
        name: "Shapes",
        sections: &[
            ToolSection {
                name: "Shapes",
                tools: &[
                    DrawingKind::Rectangle,
                    DrawingKind::RotatedRectangle,
                    DrawingKind::Path,
                    DrawingKind::Circle,
                    DrawingKind::Ellipse,
                    DrawingKind::Polyline,
                    DrawingKind::TriangleShape,
                    DrawingKind::Arc,
                    DrawingKind::Curve,
                    DrawingKind::DoubleCurve,
                ],
            },
            ToolSection {
                name: "Brushes",
                tools: &[DrawingKind::Brush, DrawingKind::Highlighter],
            },
            ToolSection {
                name: "Arrows",
                tools: &[
                    DrawingKind::ArrowMarker,
                    DrawingKind::Arrow,
                    DrawingKind::ArrowUp,
                    DrawingKind::ArrowDown,
                ],
            },
        ],
    },
    ToolGroup {
        name: "Plan and measure",
        sections: &[
            ToolSection {
                name: "Forecasting",
                tools: &[DrawingKind::Position],
            },
            ToolSection {
                name: "Measurers",
                tools: &[
                    DrawingKind::PriceRange,
                    DrawingKind::DateRange,
                    DrawingKind::Measure,
                ],
            },
        ],
    },
    ToolGroup {
        name: "Marks",
        sections: &[
            ToolSection {
                name: "Alerts",
                tools: &[DrawingKind::Alert],
            },
            ToolSection {
                name: "Text and notes",
                tools: &[
                    DrawingKind::Text,
                    DrawingKind::Note,
                    DrawingKind::Pin,
                    DrawingKind::Callout,
                    DrawingKind::PriceLabel,
                    DrawingKind::FlagMark,
                ],
            },
        ],
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// The folder the drawing is in, from the top folder down. Empty: in
    /// no folder. See [`folders`].
    pub folder: folders::Path,
    pub kind: DrawingKind,
    pub first: Anchor,
    pub second: Anchor,
    pub color: u32,
    pub width: u8,
    pub label: String,
    /// 0 is a solid line, 1 is dashed, 2 is dotted.
    pub line_style: u8,
    pub show_labels: bool,
    /// A third point. A drawing that is placed with three clicks uses it.
    /// A position uses only its price: that is the stop loss. The entry is
    /// the price of the first end, the target that of the second. The other
    /// drawings do not look at it.
    pub third: Anchor,
    /// For a Fibonacci tool: true gives each level its own color, false
    /// draws all levels in `color`. Always false for the other drawings.
    pub level_colors: bool,
    /// The fourth and later points, for a pattern or a wave. A drawing
    /// with any number of points (a stroke, a path, a polyline) keeps all
    /// points after the second one here, and does not use `third`.
    pub more: Vec<Anchor>,
    /// For a polyline: true when its last point is joined to its first.
    pub closed: bool,
    /// A locked drawing can not be moved. It can still be selected, given
    /// another look, and deleted.
    pub locked: bool,
    /// For an alert: true once the price has crossed it and the user was
    /// told. It does not tell again until it is moved or turned on again.
    pub done: bool,
    /// A hidden drawing is kept and not shown. The list of all drawings
    /// shows it again.
    pub hidden: bool,
    /// The bar lengths the drawing is shown on, in milliseconds. Empty
    /// means all. So a line of the day chart can be kept off the minute chart.
    pub only_bars: Vec<i64>,
    /// For a Fibonacci tool: the levels the user picked, each a ratio and
    /// a color, from the lowest ratio to the highest. Empty means the
    /// levels the tool starts with. See [`tidy_levels`].
    pub levels: Vec<(f64, u32)>,
}

impl Drawing {
    pub fn checked(kind: DrawingKind, first: Anchor, second: Anchor) -> Option<Self> {
        if !first.price.is_finite() || !second.price.is_finite() {
            return None;
        }
        let alert = kind == DrawingKind::Alert;
        let label = match kind {
            DrawingKind::Alert => "Alert",
            // A text with no letters could not be seen. The user types over this.
            _ if kind.has_text() => kind.first_text(),
            _ => "",
        };
        // An arrow that shows up is green and one that shows down is red, like a rise and a fall.
        let color = match kind {
            DrawingKind::ArrowUp => ARROW_UP_COLOR,
            DrawingKind::ArrowDown => ARROW_DOWN_COLOR,
            _ => DRAWING_COLOR,
        };
        // A new position risks half of what it aims for. The user moves the stop.
        let third = if kind == DrawingKind::Position {
            Anchor {
                time: second.time,
                price: first.price - (second.price - first.price) / 2.0,
            }
        } else {
            second
        };
        // A line as thin as the others is hard to see when it is drawn by hand.
        let width = if kind == DrawingKind::Brush { 2 } else { 1 };
        Some(Self {
            folder: Vec::new(),
            kind,
            first,
            second,
            color,
            width,
            label: label.into(),
            line_style: if alert { 2 } else { 0 },
            show_labels: true,
            third,
            level_colors: kind.has_level_colors(),
            more: Vec::new(),
            closed: false,
            locked: false,
            done: false,
            hidden: false,
            only_bars: Vec::new(),
            levels: Vec::new(),
        })
    }

    /// A drawing through these points, in the order they were picked. At
    /// least two are needed. Fewer points than the kind has make a drawing
    /// that is not finished: it is only shown while the user places it.
    pub fn from_points(kind: DrawingKind, points: &[Anchor]) -> Option<Self> {
        let (first, second) = (*points.first()?, *points.get(1)?);
        if points.len() > kind.most_points() || !points.iter().all(|point| point.price.is_finite())
        {
            return None;
        }
        let mut made = Self::checked(kind, first, second)?;
        if kind.any_points() {
            made.more = points[2..].to_vec();
        } else if let Some(third) = points.get(2) {
            made.third = *third;
            made.more = points[3..].to_vec();
        }
        Some(made)
    }

    /// The points of the drawing, in order. A position has two: its stop is not one of them.
    pub fn all_points(&self) -> Vec<Anchor> {
        if self.kind.any_points() {
            return [self.first, self.second]
                .into_iter()
                .chain(self.more.iter().copied())
                .collect();
        }
        match self.kind.points() {
            1 => vec![self.first],
            2 => vec![self.first, self.second],
            _ => [self.first, self.second, self.third]
                .into_iter()
                .chain(self.more.iter().copied())
                .collect(),
        }
    }

    /// Put point number `index` somewhere else. 0 is the first point.
    fn set_point(&mut self, index: usize, to: Anchor) {
        // Where the points after the second one start in `more`.
        let in_more = if self.kind.any_points() { 2 } else { 3 };
        match index {
            0 => self.first = to,
            1 => self.second = to,
            2 if in_more == 3 => self.third = to,
            later => {
                if let Some(point) = self.more.get_mut(later - in_more) {
                    *point = to;
                }
            }
        }
    }

    /// True when the drawing has all the points of its kind.
    pub fn complete(&self) -> bool {
        self.kind.any_points()
            || self.kind.points() < 4
            || self.more.len() + 3 == self.kind.points() as usize
    }

    /// True when the drawing has a number of points that its kind can
    /// have: not too few and not too many. A saved drawing is checked with this.
    pub fn points_ok(&self) -> bool {
        if self.kind.any_points() {
            return self.more.len() + 2 <= self.kind.most_points();
        }
        self.complete() && (self.kind.points() >= 4 || self.more.is_empty())
    }

    /// The same drawing with this third point.
    pub fn with_third(mut self, third: Anchor) -> Option<Self> {
        third.price.is_finite().then(|| {
            self.third = third;
            self
        })
    }

    /// The text a note shows. A note with no text shows a word to hold its place.
    pub(crate) fn note_text(&self) -> &str {
        if self.label.trim().is_empty() {
            self.kind.first_text()
        } else {
            &self.label
        }
    }

    /// True if the drawing is shown on a chart with bars of this length, in milliseconds.
    pub fn on_bar_length(&self, ms: i64) -> bool {
        self.only_bars.is_empty() || self.only_bars.contains(&ms)
    }

    /// The ratios of the levels of a Fibonacci tool: the ones the user
    /// picked, or the ones the tool starts with.
    pub fn level_list(&self) -> Vec<f64> {
        if self.levels.is_empty() {
            default_levels(self.kind).to_vec()
        } else {
            self.levels.iter().map(|(ratio, _)| *ratio).collect()
        }
    }

    /// The levels of a Fibonacci tool as they are shown, each with its
    /// own color: the ones the user picked, or the ones the tool starts with.
    pub fn levels_shown(&self) -> Vec<(f64, u32)> {
        if self.levels.is_empty() {
            default_levels(self.kind)
                .iter()
                .map(|ratio| (*ratio, level_color(*ratio)))
                .collect()
        } else {
            self.levels.clone()
        }
    }

    /// For a position: keep the stop on the other side of the entry than
    /// the target, and never on the entry itself. `tick` is the smallest
    /// price step.
    fn with_stop_on_its_side(mut self, tick: f64) -> Self {
        if self.kind == DrawingKind::Position {
            let entry = self.first.price;
            let long = self.second.price >= entry;
            let risk = (entry - self.third.price).abs().max(tick);
            self.third = Anchor {
                time: self.second.time,
                price: if long { entry - risk } else { entry + risk },
            };
        }
        self
    }
}

/// How a drawing looks: everything its settings can change.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub color: u32,
    pub width: u8,
    pub label: String,
    /// 0 is a solid line, 1 is dashed, 2 is dotted.
    pub line_style: u8,
    pub show_labels: bool,
    /// Each level of a Fibonacci tool in its own color. See [`Drawing::level_colors`].
    pub level_colors: bool,
    /// The bar lengths the drawing is shown on. See [`Drawing::only_bars`].
    pub only_bars: Vec<i64>,
    /// The levels of a Fibonacci tool. See [`Drawing::levels`].
    pub levels: Vec<(f64, u32)>,
}

impl Look {
    /// A look with these six things. The drawing is shown on all bar
    /// lengths, and a Fibonacci tool has the levels it starts with.
    pub fn plain(
        color: u32,
        width: u8,
        label: &str,
        line_style: u8,
        show_labels: bool,
        level_colors: bool,
    ) -> Self {
        Self {
            color,
            width,
            label: label.to_string(),
            line_style,
            show_labels,
            level_colors,
            only_bars: Vec::new(),
            levels: Vec::new(),
        }
    }

    fn ok(&self) -> bool {
        self.color <= 0xFFFFFF
            && (1..=6).contains(&self.width)
            && self.label.chars().count() <= 80
            && self.line_style <= 2
            && self.only_bars.len() <= MOST_BAR_LENGTHS
            && self.only_bars.iter().all(|ms| *ms > 0)
            && tidy_levels(DrawingKind::Fib, &self.levels).is_some()
    }

    /// The drawing with this look.
    fn on(&self, drawing: &Drawing) -> Drawing {
        Drawing {
            color: self.color,
            width: self.width,
            label: self.label.clone(),
            line_style: self.line_style,
            show_labels: self.show_labels,
            level_colors: self.level_colors && drawing.kind.has_level_colors(),
            only_bars: {
                let mut bars = self.only_bars.clone();
                bars.sort_unstable();
                bars.dedup();
                bars
            },
            levels: tidy_levels(drawing.kind, &self.levels).unwrap_or_default(),
            ..drawing.clone()
        }
    }
}

/// One line of a drawing that is made of many lines, on the screen.
struct Level {
    from: (f64, f64),
    to: (f64, f64),
    /// What the line stands for, like "0.618 (1.13950)".
    text: String,
    /// Where that text goes: its left edge, and its middle in height.
    at: (f64, f64),
    /// The color of the line and of its text.
    color: Color,
}

/// A drawing that is being moved with the pointer.
pub(crate) struct DrawingDrag {
    /// The drawing that moves.
    index: usize,
    /// The drawing that was pressed. It is another one than `index` when a copy is moved.
    from: usize,
    /// True when the press made a copy, and the copy is what moves.
    copied: bool,
    part: u8,
    /// The moving drawing as it was when the press began.
    original: Drawing,
    /// Where the press went down, and where the pointer is now.
    start: (f64, f64),
    at: (f64, f64),
    /// How far the press was from the end it took hold of. The end keeps that distance.
    offset: (f64, f64),
    start_index: f64,
    start_price: f64,
}

/// The drawings as they were before a change. Undo goes back to this.
pub(crate) struct DrawingsStep {
    list: Vec<Drawing>,
    selected: Option<usize>,
}

/// The part of a drawing that is on the screen, in real pixels. It is used
/// to keep the settings off the drawing.
enum Seen {
    Line((f64, f64), (f64, f64)),
    /// A box: left, top, right, bottom.
    Area(f64, f64, f64, f64),
    /// A level line and an upright line through one point. The point, and
    /// the width and the height of the plot.
    Cross((f64, f64), f64, f64),
}

impl Seen {
    /// True if the rectangle from (left, top) to (right, bottom) touches the drawing.
    fn touches(&self, left: f64, top: f64, right: f64, bottom: f64) -> bool {
        match *self {
            Seen::Line(a, b) => {
                let inside =
                    |p: (f64, f64)| p.0 >= left && p.0 <= right && p.1 >= top && p.1 <= bottom;
                inside(a)
                    || inside(b)
                    || clip_line(
                        (a.0 - left, a.1 - top),
                        (b.0 - left, b.1 - top),
                        right - left,
                        bottom - top,
                        false,
                    )
                    .is_some()
            }
            Seen::Area(l, t, r, b) => left < r && right > l && top < b && bottom > t,
            Seen::Cross(..) => self
                .lines()
                .iter()
                .any(|line| line.touches(left, top, right, bottom)),
        }
    }

    /// The two lines of a cross.
    fn lines(&self) -> Vec<Seen> {
        match *self {
            Seen::Cross(p, w, h) => vec![
                Seen::Line((0.0, p.1), (w, p.1)),
                Seen::Line((p.0, 0.0), (p.0, h)),
            ],
            _ => Vec::new(),
        }
    }

    /// How much of the drawing lies under that rectangle: a length for a
    /// line, an area for a box. 0 when it is free.
    fn covered(&self, left: f64, top: f64, right: f64, bottom: f64) -> f64 {
        match *self {
            Seen::Line(a, b) => match clip_line(
                (a.0 - left, a.1 - top),
                (b.0 - left, b.1 - top),
                right - left,
                bottom - top,
                false,
            ) {
                Some((from, to)) => (to.0 - from.0).hypot(to.1 - from.1).max(1.0),
                None if self.touches(left, top, right, bottom) => 1.0,
                None => 0.0,
            },
            Seen::Area(l, t, r, b) => {
                if !self.touches(left, top, right, bottom) {
                    return 0.0;
                }
                ((right.min(r) - left.max(l)).max(1.0)) * ((bottom.min(b) - top.max(t)).max(1.0))
            }
            Seen::Cross(..) => self
                .lines()
                .iter()
                .map(|line| line.covered(left, top, right, bottom))
                .sum(),
        }
    }

    /// The point of the drawing next to `p`. For a box it is on the top
    /// edge, because the settings fit best over a box.
    fn nearest(&self, p: (f64, f64)) -> (f64, f64) {
        match *self {
            Seen::Line(a, b) => {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let length = dx * dx + dy * dy;
                if length == 0.0 {
                    return a;
                }
                let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0);
                (a.0 + t * dx, a.1 + t * dy)
            }
            Seen::Area(l, t, r, _) => (p.0.clamp(l, r), t),
            Seen::Cross(..) => {
                let far = |q: &(f64, f64)| (q.0 - p.0).hypot(q.1 - p.1);
                self.lines()
                    .iter()
                    .map(|line| line.nearest(p))
                    .min_by(|a, b| far(a).total_cmp(&far(b)))
                    .unwrap_or(p)
            }
        }
    }

    fn middle(&self) -> (f64, f64) {
        match *self {
            Seen::Line(a, b) => ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5),
            Seen::Area(l, t, r, b) => ((l + r) * 0.5, (t + b) * 0.5),
            Seen::Cross(p, ..) => p,
        }
    }
}

/// Where the settings of the selected drawing go. In layout pixels from the
/// top left corner of the chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelPlace {
    pub x: f64,
    pub y: f64,
    /// True when the settings sit higher than the spot they belong to. The
    /// page then lets them grow upward, away from the drawing.
    pub above: bool,
}

/// What the user can do with one drawing from its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingAction {
    Copy,
    ToFront,
    ToBack,
    Delete,
    /// Lock the drawing so it can not be moved, or unlock it.
    Lock,
    /// For an alert that has told the user: let it tell again.
    AlertOn,
    /// Hide the drawing. It is kept, and the list of all drawings shows it again.
    Hide,
}

impl DrawingAction {
    pub fn number(self) -> u8 {
        match self {
            DrawingAction::Copy => 1,
            DrawingAction::ToFront => 2,
            DrawingAction::ToBack => 3,
            DrawingAction::Delete => 4,
            DrawingAction::Lock => 5,
            DrawingAction::AlertOn => 6,
            DrawingAction::Hide => 8,
        }
    }

    pub fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            1 => DrawingAction::Copy,
            2 => DrawingAction::ToFront,
            3 => DrawingAction::ToBack,
            4 => DrawingAction::Delete,
            5 => DrawingAction::Lock,
            6 => DrawingAction::AlertOn,
            8 => DrawingAction::Hide,
            _ => return None,
        })
    }
}

/// One row of the list of all drawings.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingRow {
    pub kind: DrawingKind,
    /// The name the user gave it, or the text of a note. May be empty.
    pub label: String,
    pub hidden: bool,
    pub locked: bool,
    /// False for a drawing that is tied to other bar lengths than the one
    /// the chart shows now.
    pub on_this_bar_length: bool,
    pub selected: bool,
}

/// What the user can do with a row of the list of all drawings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListAction {
    Select,
    /// Hide the drawing, or show it again.
    Hide,
    /// Lock the drawing, or unlock it.
    Lock,
    Delete,
}

impl ListAction {
    pub fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            1 => ListAction::Select,
            2 => ListAction::Hide,
            3 => ListAction::Lock,
            4 => ListAction::Delete,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawingMenuItem {
    pub action: DrawingAction,
    pub label: &'static str,
    /// The keys that do the same. Empty on a device without a keyboard.
    pub note: &'static str,
}

/// The menu that a right-click on a drawing opens.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingMenu {
    pub title: String,
    pub items: Vec<DrawingMenuItem>,
}

impl Chart {
    pub fn drawings(&self) -> &[Drawing] {
        &self.drawings
    }

    /// Replace all drawings, for example with the saved ones of another
    pub fn set_drawings(&mut self, drawings: Vec<Drawing>) {
        self.put_drawings(drawings);
    }

    pub(crate) fn put_drawings(&mut self, drawings: Vec<Drawing>) {
        self.drawings = drawings;
        self.drawing_start = None;
        self.drawing_mid = None;
        self.drawing_more.clear();
        self.drawing_stroke = None;
        self.drawing_selected = None;
        self.drawing_hover = None;
        self.drawing_drag = None;
        self.drawing_copied = None;
        self.drawing_look_try = None;
        self.drawing_focus = None;
        self.drawing_undo.clear();
        self.drawing_redo.clear();
        // The price of another market is not a move of this one.
        self.alert_last = None;
        self.dirty = true;
    }

    /// Pick a tool, or `None` for the normal pointer.
    pub fn set_drawing_tool(&mut self, kind: Option<DrawingKind>) {
        self.drawing_end(true);
        let kind = kind.filter(|_| !self.read_only());
        self.drawing_tool = kind;
        // A new drawing could not be seen among hidden ones. So they come back.
        if kind.is_some() {
            self.drawing_hide_all = false;
        }
        self.drawing_start = None;
        self.drawing_mid = None;
        self.drawing_more.clear();
        self.drawing_stroke = None;
        self.drawing_look_try = None;
        if kind.is_some() {
            self.drawing_selected = None;
            self.drawing_hover = None;
        }
        self.dirty = true;
    }

    pub fn active_drawing_tool(&self) -> Option<DrawingKind> {
        self.drawing_tool
    }

    /// True after the first point of a line or a box, until the second one.
    pub fn drawing_waits_for_second(&self) -> bool {
        self.drawing_tool.is_some() && self.drawing_start.is_some()
    }

    /// The page reports the two keys that change where a point goes.
    /// `level` is Shift: a line snaps to level, upright or 45 degrees.
    /// `magnet_key` is Ctrl, or Cmd on a Mac: it turns the magnet around
    /// for as long as it is held.
    pub fn set_drawing_keys(&mut self, level: bool, magnet_key: bool) {
        if (self.drawing_level, self.drawing_magnet_key) == (level, magnet_key) {
            return;
        }
        self.drawing_level = level;
        self.drawing_magnet_key = magnet_key;
        // The line that is placed or moved right now may end somewhere else.
        if let Some(at) = self.drawing_drag.as_ref().map(|drag| drag.at) {
            self.drawing_drag_to(at.0, at.1);
        }
        if self.drawing_tool.is_some() {
            self.dirty = true;
        }
    }

    /// Switch the magnet on or off. With the magnet on, a point jumps to the
    /// nearest of the four prices of the candle under it.
    pub fn set_drawing_magnet(&mut self, on: bool) {
        self.drawing_magnet = on;
        self.dirty = true;
    }

    pub fn drawing_magnet(&self) -> bool {
        self.drawing_magnet
    }

    /// True when points jump to candle prices right now.
    fn magnet_now(&self) -> bool {
        self.drawing_magnet != self.drawing_magnet_key
    }

    /// A click with a tool. Returns 0 for an ignored click, 1 when a point
    /// is set and more are still to come, 2 when the drawing is made.
    pub fn drawing_click(&mut self, x: f64, y: f64) -> u8 {
        let Some(kind) = self.drawing_tool else {
            return 0;
        };
        // The brush does not work with clicks. See `drawing_stroke_begin`.
        if kind.freehand() || !self.in_plot(x, y) {
            return 0;
        }
        let Some(at) = self.anchor_at(x, y) else {
            return 0;
        };
        let drawing = if kind.one_point() {
            Drawing::checked(kind, at, at)
        } else if let Some(first) = self.drawing_start {
            let mut placed = self.drawing_placed();
            if kind.any_points() {
                // A path or a polyline goes on until the user ends it: with
                // a click on its last point, or for a polyline on its first.
                let reach = END_REACH * self.view.scale;
                let on = |anchor: Anchor| {
                    self.drawing_point(anchor)
                        .is_some_and(|point| (point.0 - x).hypot(point.1 - y) <= reach)
                };
                let closes = kind == DrawingKind::Polyline && placed.len() >= 3 && on(first);
                let ends = placed.len() >= 2 && placed.last().is_some_and(|last| on(*last));
                if !(closes || ends || placed.len() >= kind.most_points()) {
                    // One more point. Two points on one spot would make a line with no length.
                    if placed.last() == Some(&at) || (placed.len() == 1 && on(first)) {
                        return 1;
                    }
                    self.keep_placed(at);
                    return 1;
                }
                Drawing::from_points(kind, &placed).map(|made| Drawing {
                    closed: closes,
                    ..made
                })
            } else {
                // The second point of a line can snap to a direction.
                let next = if placed.len() == 1 {
                    let Some(second) = self.end_point(kind, first, x, y) else {
                        return 0;
                    };
                    second
                } else {
                    self.round_point(kind, &placed, at, x, y)
                };
                // Two clicks on the same spot would make a line with no length.
                if placed.last() == Some(&next) {
                    return 1;
                }
                placed.push(next);
                if placed.len() < kind.clicks() as usize {
                    // More points are still to come.
                    self.keep_placed(next);
                    return 1;
                }
                if kind.is_bent() {
                    self.bent(kind, placed[0], placed[1])
                } else {
                    Drawing::from_points(kind, &placed)
                        .map(|made| made.with_stop_on_its_side(self.price_tick()))
                }
            }
        } else {
            self.drawing_start = Some(at);
            self.dirty = true;
            return 1;
        };
        let Some(drawing) = drawing else { return 0 };
        self.add_made(drawing, x, y);
        2
    }

    /// Keep one more point of the drawing that is being placed.
    fn keep_placed(&mut self, point: Anchor) {
        if self.drawing_start.is_none() {
            self.drawing_start = Some(point);
        } else if self.drawing_mid.is_none() {
            self.drawing_mid = Some(point);
        } else {
            self.drawing_more.push(point);
        }
        self.dirty = true;
    }

    /// The tool has made this drawing: add it to the others. (x, y) is
    /// where the user pressed last. Its settings show up next to that spot.
    fn add_made(&mut self, drawing: Drawing, x: f64, y: f64) {
        let drawing = self.with_kept_look(drawing);
        self.remember_drawings();
        self.drawings.push(drawing);
        self.drawing_start = None;
        self.drawing_mid = None;
        self.drawing_more.clear();
        self.drawing_look_try = None;
        if self.drawing_keep_tool {
            // The tool stays on, for the next drawing of the same kind.
            self.drawing_selected = None;
        } else {
            // The new drawing stays selected, so it can be changed right away.
            self.drawing_selected = Some(self.drawings.len() - 1);
            self.set_drawing_focus(x, y);
            self.drawing_tool = None;
        }
        self.dirty = true;
    }

    /// True while a path or a polyline is being placed and has the two
    /// points it needs at least. It can be ended now.
    pub fn drawing_can_finish(&self) -> bool {
        self.drawing_tool
            .is_some_and(|kind| kind.any_points() && !kind.freehand())
            && self.drawing_mid.is_some()
    }

    /// End the path or the polyline that is being placed, with the points
    /// set so far. False if there is none, or if it has fewer than two points.
    pub fn drawing_finish(&mut self) -> bool {
        if !self.drawing_can_finish() {
            return false;
        }
        let placed = self.drawing_placed();
        let Some(made) = self
            .drawing_tool
            .and_then(|kind| Drawing::from_points(kind, &placed))
        else {
            return false;
        };
        let last = placed
            .last()
            .and_then(|point| self.drawing_point(*point))
            .unwrap_or((0.0, 0.0));
        self.add_made(made, last.0, last.1);
        true
    }

    /// The third point of an ellipse, for a pointer at (x, y). With Shift
    /// held it is put as far off the line between the two ends as half of
    /// that line is long. That makes the ellipse a circle. For any other
    /// drawing, and without Shift, it is `at`, the point under the pointer.
    fn round_point(
        &self,
        kind: DrawingKind,
        placed: &[Anchor],
        at: Anchor,
        x: f64,
        y: f64,
    ) -> Anchor {
        if !(self.drawing_level && kind == DrawingKind::Ellipse && placed.len() == 2) {
            return at;
        }
        let (Some(a), Some(b)) = (self.drawing_point(placed[0]), self.drawing_point(placed[1]))
        else {
            return at;
        };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        // The side of the line that the pointer is on.
        let side = if (y - a.1) * dx - (x - a.0) * dy < 0.0 {
            -0.5
        } else {
            0.5
        };
        let Some(beside) =
            self.anchor_plain((a.0 + b.0) * 0.5 - dy * side, (a.1 + b.1) * 0.5 + dx * side)
        else {
            return at;
        };
        // The point stands on a whole bar. Its price is set for that bar, so
        // the width comes out right. That works unless the line is upright.
        let Some(on_bar) = self.drawing_x(beside.time) else {
            return beside;
        };
        if dx.abs() < 1.0 {
            return beside;
        }
        let price = self
            .price
            .price_at(a.1 + ((dx * dx + dy * dy) * side + (on_bar - a.0) * dy) / dx);
        if price.is_finite() {
            Anchor { price, ..beside }
        } else {
            beside
        }
    }

    /// A curve between two points, with the points that bend it put for
    /// the user. A curve has one: in the middle, a little off the straight
    /// line. It is off toward the top of the screen, or to the right for a
    /// steep line. A double curve has two: a third of the way along, off to
    /// that side, and two thirds along, off to the other side. The user
    /// pulls these points to bend the line another way.
    fn bent(&self, kind: DrawingKind, first: Anchor, second: Anchor) -> Option<Drawing> {
        let (Some(a), Some(b)) = (self.drawing_point(first), self.drawing_point(second)) else {
            let fill = [first, second, second, second];
            return Drawing::from_points(kind, &fill[..kind.points() as usize]);
        };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        // Off the line at a right angle.
        let off = if dy.abs() > dx.abs() {
            (dy.abs(), -dx * dy.signum())
        } else {
            (dy * dx.signum(), -dx.abs())
        };
        // A point this part of the way along, and this far off the line.
        let beside = |part: f64, bend: f64| {
            self.anchor_plain(
                a.0 + dx * part + off.0 * bend,
                a.1 + dy * part + off.1 * bend,
            )
            .unwrap_or(second)
        };
        if kind == DrawingKind::DoubleCurve {
            return Drawing::from_points(
                kind,
                &[
                    first,
                    second,
                    beside(1.0 / 3.0, CURVE_BEND),
                    beside(2.0 / 3.0, -CURVE_BEND),
                ],
            );
        }
        Drawing::from_points(kind, &[first, second, beside(0.5, CURVE_BEND)])
    }

    // ---- A stroke of the brush or the highlighter ----

    /// A press with the brush or the highlighter: a stroke starts here.
    /// False with another tool, or outside the plot.
    pub fn drawing_stroke_begin(&mut self, x: f64, y: f64) -> bool {
        self.drawing_stroke = None;
        if !self.drawing_tool.is_some_and(DrawingKind::freehand) || !self.in_plot(x, y) {
            return false;
        }
        let Some(at) = self.free_anchor_at(x, y) else {
            return false;
        };
        self.drawing_stroke = Some(vec![at]);
        self.dirty = true;
        true
    }

    /// The pressed pointer moved: the stroke goes on to here. It stays
    /// inside the plot.
    ///
    /// The last point of the stroke follows the pointer. It is kept, and a
    /// new last point starts, each time the pointer is one small step away
    /// from the kept point before it. So the stroke has a point for every
    /// small step, not for every move of the pointer, and it always ends
    /// right where the pointer is.
    pub fn drawing_stroke_to(&mut self, x: f64, y: f64) {
        let Some(stroke) = self.drawing_stroke.as_ref() else {
            return;
        };
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        let (x, y) = (
            x.clamp(0.0, (self.view.plot_w() - 1.0).max(0.0)),
            y.clamp(0.0, (self.view.plot_h() - 1.0).max(0.0)),
        );
        // The newest point that is kept: the one before the point that follows the pointer.
        let kept = stroke[stroke.len().saturating_sub(2)];
        let close_by = self
            .free_point(kept)
            .is_some_and(|point| (point.0 - x).hypot(point.1 - y) < STROKE_STEP * self.view.scale);
        let Some(at) = self.free_anchor_at(x, y) else {
            return;
        };
        let Some(stroke) = self.drawing_stroke.as_mut() else {
            return;
        };
        if stroke.len() == 1 {
            // The pointer has not left the spot of the press yet.
            if close_by {
                return;
            }
            stroke.push(at);
        } else {
            let last = stroke.len() - 1;
            stroke[last] = at;
            if !close_by && stroke.len() < MOST_STROKE_POINTS {
                stroke.push(at);
            }
        }
        self.dirty = true;
    }

    /// The press was lifted: the stroke becomes a drawing. With `cancel` it
    /// is dropped. Returns true if a drawing was made. The tool stays on,
    /// because one stroke is seldom all the user wants to draw.
    pub fn drawing_stroke_end(&mut self, cancel: bool) -> bool {
        let Some(stroke) = self.drawing_stroke.take() else {
            return false;
        };
        self.dirty = true;
        let Some(kind) = self.drawing_tool.filter(|kind| kind.freehand()) else {
            return false;
        };
        if cancel || stroke.len() < 2 {
            return false;
        }
        let Some(drawing) = Drawing::from_points(kind, &self.thinned(stroke)) else {
            return false;
        };
        let drawing = self.with_kept_look(drawing);
        self.remember_drawings();
        self.drawings.push(drawing);
        self.drawing_selected = None;
        self.drawing_look_try = None;
        true
    }

    /// True while a stroke is being drawn.
    pub fn drawing_stroke_on(&self) -> bool {
        self.drawing_stroke.is_some()
    }

    /// The stroke with fewer points: a point that changes the line by less
    /// than a pixel is left out. The file with the drawings stays small,
    /// and the line looks the same.
    fn thinned(&self, stroke: Vec<Anchor>) -> Vec<Anchor> {
        let Some(on_screen) = stroke
            .iter()
            .map(|point| self.free_point(*point))
            .collect::<Option<Vec<(f64, f64)>>>()
        else {
            return stroke;
        };
        let last = on_screen.len() - 1;
        let mut keep = vec![false; on_screen.len()];
        keep[0] = true;
        keep[last] = true;
        // Take a stretch of the line. Find its point that is furthest from
        // the straight line between its ends. If that is far enough, the
        // point stays, and the two halves are looked at the same way.
        let mut stretches = vec![(0, last)];
        while let Some((from, to)) = stretches.pop() {
            let furthest = (from + 1..to)
                .map(|index| {
                    (
                        distance_to_segment(on_screen[index], on_screen[from], on_screen[to]),
                        index,
                    )
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, index)) =
                furthest.filter(|(far, _)| *far > STROKE_SMOOTH * self.view.scale)
            {
                keep[index] = true;
                stretches.push((from, index));
                stretches.push((index, to));
            }
        }
        stroke
            .into_iter()
            .zip(keep)
            .filter_map(|(point, kept)| kept.then_some(point))
            .collect()
    }

    // ---- The look each tool had last ----

    /// A new drawing with the look the user gave a drawing of its kind
    /// last. The name is not part of that.
    fn with_kept_look(&self, drawing: Drawing) -> Drawing {
        match self
            .drawing_looks
            .iter()
            .find(|(kind, _)| *kind == drawing.kind)
        {
            Some((_, look)) => Look {
                label: drawing.label.clone(),
                only_bars: drawing.only_bars.clone(),
                ..look.clone()
            }
            .on(&drawing),
            None => drawing,
        }
    }

    /// Keep this look for the next drawings of this kind.
    fn keep_look(&mut self, kind: DrawingKind, look: &Look) {
        // The name and the bar lengths belong to one drawing. They are not kept for the next.
        let look = Look {
            label: String::new(),
            only_bars: Vec::new(),
            levels: tidy_levels(kind, &look.levels).unwrap_or_default(),
            ..look.clone()
        };
        match self
            .drawing_looks
            .iter_mut()
            .find(|(kept, _)| *kept == kind)
        {
            Some(slot) => slot.1 = look,
            None => self.drawing_looks.push((kind, look)),
        }
    }

    /// The look each tool had last, for the page to save.
    pub fn drawing_looks(&self) -> &[(DrawingKind, Look)] {
        &self.drawing_looks
    }

    /// Bring saved looks back. A look that is not allowed is left out.
    pub fn set_drawing_looks(&mut self, looks: Vec<(DrawingKind, Look)>) {
        self.drawing_looks.clear();
        for (kind, look) in looks {
            if look.ok() {
                self.keep_look(kind, &look);
            }
        }
    }

    // ---- Lock, hide, and delete all ----

    /// True for a drawing that can not be moved right now.
    fn drawing_fixed(&self, drawing: &Drawing) -> bool {
        self.drawing_lock_all || drawing.locked || drawing.folder_locked()
    }

    /// Lock all drawings: none can be moved while this is on.
    pub fn set_drawing_lock_all(&mut self, on: bool) {
        self.drawing_end(true);
        self.drawing_lock_all = on;
        self.dirty = true;
    }

    pub fn drawing_lock_all(&self) -> bool {
        self.drawing_lock_all
    }

    /// Hide all drawings. They are kept, and come back when this is off.
    pub fn set_drawing_hide_all(&mut self, on: bool) {
        self.drawing_end(true);
        self.drawing_hide_all = on;
        if on {
            self.drawing_selected = None;
            self.drawing_hover = None;
            self.drawing_look_try = None;
        }
        self.dirty = true;
    }

    pub fn drawing_hide_all(&self) -> bool {
        self.drawing_hide_all
    }

    /// Delete all drawings. One undo brings them back. Returns how many there were.
    pub fn remove_all_drawings(&mut self) -> usize {
        if self.read_only() {
            return 0;
        }
        self.drawing_end(true);
        let count = self.drawings.len();
        if count == 0 {
            return 0;
        }
        self.remember_drawings();
        self.drawings.clear();
        self.drawing_selected = None;
        self.drawing_hover = None;
        self.drawing_look_try = None;
        self.dirty = true;
        count
    }

    /// True if a drawing is shown right now. A hidden drawing is not, and
    /// one that is tied to other bar lengths is not. The selected drawing
    /// is always shown, so the user sees what they change.
    pub(crate) fn drawing_shown(&self, index: usize) -> bool {
        let Some(drawing) = self.drawings.get(index) else {
            return false;
        };
        // A drawing in a hidden folder is not shown, not even selected.
        if drawing.folder_hidden() {
            return false;
        }
        self.drawing_selected == Some(index)
            || (!self.drawing_hide_all && !drawing.hidden && drawing.on_bar_length(self.bar_ms))
    }

    /// Hide the selected drawing. It is kept. The list of all drawings
    /// shows it again. One undo takes it back.
    fn hide_selected_drawing(&mut self) -> bool {
        let Some(index) = self.selected_drawing_index() else {
            return false;
        };
        self.drawing_end(true);
        self.remember_drawings();
        self.drawings[index].hidden = true;
        self.drawing_selected = None;
        self.drawing_hover = None;
        self.drawing_look_try = None;
        self.dirty = true;
        true
    }

    // ---- The list of all drawings ----

    /// One row for each drawing, in the order they are drawn: the first
    /// one lies under all others.
    pub fn drawing_rows(&self) -> Vec<DrawingRow> {
        self.drawings
            .iter()
            .enumerate()
            .map(|(index, d)| DrawingRow {
                kind: d.kind,
                label: d.label.clone(),
                hidden: d.hidden,
                locked: d.locked,
                on_this_bar_length: d.on_bar_length(self.bar_ms),
                selected: self.drawing_selected == Some(index),
            })
            .collect()
    }

    /// The user pressed something in a row of the list. Returns true if
    /// the drawings changed, so the page saves them. One undo takes a
    /// change back.
    pub fn pick_drawing_row(&mut self, index: usize, action: ListAction) -> bool {
        if self.read_only() {
            return false;
        }
        if index >= self.drawings.len() {
            return false;
        }
        self.drawing_end(true);
        match action {
            ListAction::Select => {
                // A drawing in a hidden folder can not be seen, so it is not selected.
                if self.drawings[index].folder_hidden() {
                    return false;
                }
                // The tool is put down. The drawing is shown while it is
                // selected, also a hidden one.
                self.set_drawing_tool(None);
                self.drawing_selected = Some(index);
                self.drawing_look_try = None;
                self.drawing_focus = None;
                self.dirty = true;
                false
            }
            ListAction::Hide => {
                self.remember_drawings();
                let hidden = !self.drawings[index].hidden;
                self.drawings[index].hidden = hidden;
                // A drawing that is hidden lets go of the selection, or it would stay on the screen.
                if hidden && self.drawing_selected == Some(index) {
                    self.drawing_selected = None;
                    self.drawing_look_try = None;
                }
                self.drawing_hover = None;
                self.dirty = true;
                true
            }
            ListAction::Lock => {
                self.remember_drawings();
                self.drawings[index].locked = !self.drawings[index].locked;
                self.dirty = true;
                true
            }
            ListAction::Delete => {
                self.remember_drawings();
                self.drawings.remove(index);
                // The selected drawing may have another place in the list now.
                self.drawing_selected = match self.drawing_selected {
                    Some(selected) if selected == index => None,
                    Some(selected) if selected > index => Some(selected - 1),
                    other => other,
                };
                self.drawing_look_try = None;
                self.drawing_hover = None;
                self.dirty = true;
                true
            }
        }
    }

    /// Lock the selected drawing, or unlock it. One undo takes it back.
    fn lock_selected_drawing(&mut self) -> bool {
        let Some(index) = self.selected_drawing_index() else {
            return false;
        };
        self.remember_drawings();
        self.drawings[index].locked = !self.drawings[index].locked;
        self.dirty = true;
        true
    }

    // ---- Alerts ----

    /// The newest price changed. An alert tells the user once, when the
    /// price goes from one side of it to the other, or onto it. A replay of
    /// old bars does not set off alerts.
    pub(crate) fn check_alerts(&mut self) {
        let Some(now) = self
            .series
            .last()
            .map(|bar| bar.close)
            .filter(|price| price.is_finite())
        else {
            return;
        };
        let Some(before) = self.alert_last.replace(now) else {
            return;
        };
        let decimals = self.decimals;
        for alert in self
            .drawings
            .iter_mut()
            .filter(|d| d.kind == DrawingKind::Alert && !d.done)
        {
            let level = alert.first.price;
            if (before < level && now >= level) || (before > level && now <= level) {
                alert.done = true;
                let price = format_price(level, decimals);
                let name = alert.label.trim();
                self.alert_notices
                    .push(if name.is_empty() || name == "Alert" {
                        format!("The price crossed {price}.")
                    } else {
                        format!("{name}: the price crossed {price}.")
                    });
                self.dirty = true;
            }
        }
    }

    /// Take the messages of the alerts that the price crossed since the
    /// last call. The page shows them, and saves the drawings.
    pub fn take_alert_notices(&mut self) -> Vec<String> {
        std::mem::take(&mut self.alert_notices)
    }

    /// Let the selected alert tell the user again.
    fn turn_selected_alert_on(&mut self) -> bool {
        let Some(index) = self.selected_drawing_index() else {
            return false;
        };
        if !(self.drawings[index].kind == DrawingKind::Alert && self.drawings[index].done) {
            return false;
        }
        self.remember_drawings();
        self.drawings[index].done = false;
        self.dirty = true;
        true
    }

    /// The points that are set so far, of the drawing that is being placed.
    fn drawing_placed(&self) -> Vec<Anchor> {
        [self.drawing_start, self.drawing_mid]
            .into_iter()
            .flatten()
            .chain(self.drawing_more.iter().copied())
            .collect()
    }

    /// The smallest price step of this market.
    fn price_tick(&self) -> f64 {
        10f64.powi(-(self.decimals as i32))
    }

    /// Keep the tool on after a drawing is made, to draw many in a row. The
    /// tool goes when the user stops it (Esc), or picks another one.
    pub fn set_drawing_keep_tool(&mut self, keep: bool) {
        self.drawing_keep_tool = keep;
    }

    pub fn drawing_keep_tool(&self) -> bool {
        self.drawing_keep_tool
    }

    // ---- Undo and redo ----

    fn remember_drawings(&mut self) {
        let before = self.drawings.clone();
        self.remember(before);
    }

    /// Keep `before`, the drawings as they were, so undo can go back to them.
    fn remember(&mut self, before: Vec<Drawing>) {
        if self.drawing_undo.len() == UNDO_STEPS {
            self.drawing_undo.remove(0);
        }
        self.drawing_undo.push(DrawingsStep {
            list: before,
            selected: self.drawing_selected,
        });
        self.drawing_redo.clear();
    }

    pub fn can_undo_drawing(&self) -> bool {
        !self.drawing_undo.is_empty() || self.drawing_waits_for_second()
    }

    pub fn can_redo_drawing(&self) -> bool {
        !self.drawing_redo.is_empty()
    }

    /// Take back the last change: a new drawing, a move, a new look or a delete.
    pub fn undo_drawing(&mut self) -> bool {
        if self.read_only() {
            return false;
        }
        if self.drawing_drag.is_some() {
            return false;
        }
        // The first point of a line that is not finished yet is the last thing done.
        if self.drawing_tool.is_some()
            && (self.drawing_more.pop().is_some()
                || self.drawing_mid.take().is_some()
                || self.drawing_start.take().is_some())
        {
            self.dirty = true;
            return true;
        }
        let Some(step) = self.drawing_undo.pop() else {
            return false;
        };
        let now = self.swap_drawings(step);
        self.drawing_redo.push(now);
        true
    }

    /// Do again what the last undo took back.
    pub fn redo_drawing(&mut self) -> bool {
        if self.read_only() {
            return false;
        }
        if self.drawing_drag.is_some() {
            return false;
        }
        let Some(step) = self.drawing_redo.pop() else {
            return false;
        };
        let now = self.swap_drawings(step);
        self.drawing_undo.push(now);
        true
    }

    /// Show the drawings of `step`. Returns the drawings that were shown until now.
    fn swap_drawings(&mut self, step: DrawingsStep) -> DrawingsStep {
        let now = DrawingsStep {
            list: std::mem::replace(&mut self.drawings, step.list),
            selected: self.drawing_selected,
        };
        self.drawing_selected = step.selected.filter(|index| *index < self.drawings.len());
        self.drawing_look_try = None;
        self.drawing_focus = None;
        self.drawing_hover = None;
        self.drawing_start = None;
        self.drawing_mid = None;
        self.drawing_more.clear();
        self.drawing_stroke = None;
        self.dirty = true;
        now
    }

    // ---- The selected drawing ----

    pub fn selected_drawing(&self) -> Option<&Drawing> {
        self.drawing_selected
            .and_then(|index| self.drawings.get(index))
    }

    /// The place of the selected drawing in the list. The page uses it to
    /// tell if another drawing was selected.
    pub fn selected_drawing_index(&self) -> Option<usize> {
        self.drawing_selected
            .filter(|index| *index < self.drawings.len())
    }

    pub fn clear_drawing_selection(&mut self) {
        self.drawing_end(true);
        self.drawing_selected = None;
        self.drawing_look_try = None;
        self.dirty = true;
    }

    /// Show the selected drawing with another look, to try it out. `None`
    /// shows its own look again. Nothing is changed or saved by this. The
    /// look is kept only when `style_selected_drawing` is called with it.
    /// So the settings can show every change at once, and still wait for
    /// the user to press "Apply".
    pub fn try_drawing_look(&mut self, look: Option<Look>) {
        self.drawing_look_try = match (look, self.drawing_selected) {
            (Some(look), Some(index)) if look.ok() => Some((index, look)),
            _ => None,
        };
        self.dirty = true;
    }

    /// Give the selected drawing this look, and keep it. One undo takes it
    /// back. False for a look that is not allowed, or with no selection.
    ///
    /// The bar lengths the drawing is shown on, and the levels of a
    /// Fibonacci tool, stay as they are. See `give_selected_drawing_look`.
    pub fn style_selected_drawing(
        &mut self,
        color: u32,
        width: u8,
        label: &str,
        line_style: u8,
        show_labels: bool,
        level_colors: bool,
    ) -> bool {
        let Some(old) = self.selected_drawing() else {
            return false;
        };
        let look = Look {
            only_bars: old.only_bars.clone(),
            levels: old.levels.clone(),
            ..Look::plain(color, width, label, line_style, show_labels, level_colors)
        };
        self.give_selected_drawing_look(look)
    }

    /// Give the selected drawing this look, and keep it. The look also
    /// says on which bar lengths the drawing is shown, and which levels a
    /// Fibonacci tool has. One undo takes it back. False for a look that
    /// is not allowed, or with no selection.
    pub fn give_selected_drawing_look(&mut self, look: Look) -> bool {
        if self.read_only() {
            return false;
        }
        let Some(index) = self.drawing_selected else {
            return false;
        };
        let Some(old) = self.drawings.get(index) else {
            return false;
        };
        if !look.ok() {
            return false;
        }
        let new = look.on(old);
        let kind = old.kind;
        // A drawing that is tied to other bar lengths now is not shown
        // here any more. It lets go of the selection.
        let stays = new.on_bar_length(self.bar_ms);
        self.drawing_look_try = None;
        self.dirty = true;
        if new != *old {
            self.remember_drawings();
            self.drawings[index] = new;
        }
        if !stays {
            self.drawing_selected = None;
            self.drawing_hover = None;
        }
        // The next drawing of this kind starts with this look.
        self.keep_look(kind, &look);
        true
    }

    pub fn remove_selected_drawing(&mut self) -> bool {
        if self.read_only() {
            return false;
        }
        self.drawing_end(true);
        let Some(index) = self.drawing_selected else {
            return false;
        };
        if index >= self.drawings.len() {
            return false;
        }
        self.remember_drawings();
        self.drawings.remove(index);
        self.drawing_selected = None;
        self.drawing_look_try = None;
        self.drawing_hover = None;
        self.dirty = true;
        true
    }

    /// Keep a copy of the selected drawing, for `paste_drawing`.
    pub fn copy_selected_drawing(&mut self) -> bool {
        match self.selected_drawing().cloned() {
            Some(drawing) => {
                self.drawing_copied = Some(drawing);
                true
            }
            None => false,
        }
    }

    /// Add the copied drawing, a little away from where it was copied.
    pub fn paste_drawing(&mut self) -> bool {
        if self.read_only() {
            return false;
        }
        let Some(copied) = self.drawing_copied.clone() else {
            return false;
        };
        // The next paste starts from this copy, so it lands further on.
        self.drawing_copied = Some(self.add_copy(&copied));
        true
    }

    /// Add a copy of `of`, a little to the right and a little lower, so both
    /// can be seen. The copy is selected.
    fn add_copy(&mut self, of: &Drawing) -> Drawing {
        let s = self.view.scale;
        let bars = (COPY_SHIFT * s / self.view.bar_width).ceil().max(1.0) as i64;
        let lower = self.price.price_at(COPY_SHIFT * s) - self.price.price_at(0.0);
        // The copy can be moved, also when the first one is locked.
        let copy = Drawing {
            locked: false,
            done: false,
            hidden: false,
            ..self.shifted(of, bars, lower)
        };
        self.remember_drawings();
        self.drawings.push(copy.clone());
        self.drawing_selected = Some(self.drawings.len() - 1);
        self.drawing_look_try = None;
        self.drawing_focus = None;
        self.dirty = true;
        copy
    }

    /// Move the selected drawing with the arrow keys: sideways by whole
    /// bars, up or down by small price steps. Returns false if nothing moved.
    pub fn nudge_selected_drawing(&mut self, bars: i64, steps: i64) -> bool {
        if self.read_only() {
            return false;
        }
        if self.drawing_drag.is_some() {
            return false;
        }
        let Some(index) = self.drawing_selected else {
            return false;
        };
        let Some(drawing) = self.drawings.get(index) else {
            return false;
        };
        if self.drawing_fixed(drawing) {
            return false;
        }
        // One step is about one pixel of the price scale, and never less than the smallest price step.
        let tick = 10f64.powi(-(self.decimals as i32));
        let pixel = (self.price.price_at(0.0) - self.price.price_at(self.view.scale)).abs();
        let step = (pixel / tick).round().max(1.0) * tick;
        let mut moved = self.shifted(drawing, bars, steps as f64 * step);
        if moved == *drawing {
            return false;
        }
        // An alert at a new price tells again.
        moved.done = false;
        self.remember_drawings();
        self.drawings[index] = moved;
        self.dirty = true;
        true
    }

    /// Draw the selected drawing over all others, or under all others.
    fn reorder_selected_drawing(&mut self, to_front: bool) -> bool {
        let Some(index) = self.drawing_selected else {
            return false;
        };
        let to = if to_front {
            self.drawings.len().saturating_sub(1)
        } else {
            0
        };
        if index >= self.drawings.len() || index == to {
            return false;
        }
        self.remember_drawings();
        let drawing = self.drawings.remove(index);
        self.drawings.insert(to, drawing);
        self.drawing_selected = Some(to);
        self.drawing_look_try = None;
        self.dirty = true;
        true
    }

    pub fn set_partial_price_line(&mut self, partial: bool) {
        self.partial_price_line = partial;
        self.dirty = true;
    }

    // ---- Times, prices and places ----

    fn in_plot(&self, x: f64, y: f64) -> bool {
        x.is_finite()
            && y.is_finite()
            && x >= 0.0
            && x < self.view.plot_w()
            && y >= 0.0
            && y < self.view.plot_h()
    }

    /// The length of one bar, read from the newest bars. The smallest gap
    /// between two neighbours counts, so a weekend between them does not.
    pub(crate) fn bar_step(&self) -> i64 {
        let n = self.series.len();
        (n.saturating_sub(16)..n)
            .skip(1)
            .map(|i| self.series.time(i) - self.series.time(i - 1))
            .filter(|gap| *gap > 0)
            .min()
            .unwrap_or(self.bar_ms.max(1))
    }

    /// The bar number of a time. A time after the newest bar gets the number
    /// it would have if bars went on at the same pace. `None` for a time
    /// before the oldest loaded bar.
    fn drawing_index(&self, time: i64) -> Option<f64> {
        let n = self.series.len();
        if n == 0 {
            return None;
        }
        let newest = self.series.time(n - 1);
        if time > newest {
            let ahead = ((time - newest) / self.bar_step()).min(MOST_BARS_AHEAD);
            return Some((n - 1 + ahead as usize) as f64);
        }
        self.series.index_at_time(time).map(|index| index as f64)
    }

    /// The start time of a bar number. It also works right of the newest
    /// bar. The chart must have bars.
    fn drawing_time(&self, index: f64) -> i64 {
        let n = self.series.len() as i64;
        let index = (index.floor() as i64).clamp(0, n - 1 + MOST_BARS_AHEAD);
        if index < n {
            return self.series.time(index as usize);
        }
        let ahead = index - (n - 1);
        self.series
            .time((n - 1) as usize)
            .saturating_add(ahead.saturating_mul(self.bar_step()))
    }

    /// The middle of the bar of a time, in pixels from the left.
    pub fn drawing_x(&self, time: i64) -> Option<f64> {
        self.drawing_index(time)
            .map(|index| self.view.x_of(index + 0.5))
    }

    pub(crate) fn drawing_point(&self, anchor: Anchor) -> Option<(f64, f64)> {
        Some((self.drawing_x(anchor.time)?, self.price.y(anchor.price)))
    }

    /// The time and price under a point, for an end of a drawing. With the
    /// magnet on, the price jumps to the candle under the point.
    fn anchor_at(&self, x: f64, y: f64) -> Option<Anchor> {
        let plain = self.anchor_plain(x, y)?;
        if !self.magnet_now() {
            return Some(plain);
        }
        let price = self
            .candle_price_near(self.view.index_at(x).floor().max(0.0), y)
            .unwrap_or(plain.price);
        price.is_finite().then_some(Anchor { price, ..plain })
    }

    /// The time and price under a point. The magnet is not asked.
    fn anchor_plain(&self, x: f64, y: f64) -> Option<Anchor> {
        if self.series.is_empty() || !x.is_finite() || !y.is_finite() {
            return None;
        }
        let index = self.view.index_at(x).floor().max(0.0);
        let price = self.price.price_at(y);
        price.is_finite().then(|| Anchor {
            time: self.drawing_time(index),
            price,
        })
    }

    /// The time and price under a point, for a stroke drawn by hand. The
    /// other drawings stand on whole bars. A stroke does not: its time can
    /// lie anywhere inside a bar, so the line stays as smooth as it was drawn.
    fn free_anchor_at(&self, x: f64, y: f64) -> Option<Anchor> {
        if self.series.is_empty() || !x.is_finite() || !y.is_finite() {
            return None;
        }
        let at = self.view.index_at(x).max(0.0);
        let step = self.bar_step();
        let inside = (((at - at.floor()) * step as f64) as i64).clamp(0, step - 1);
        // The price is kept a little finer than the smallest price step. More would only make the file longer.
        let fine = self.price_tick() / 100.0;
        let price = (self.price.price_at(y) / fine).round() * fine;
        price.is_finite().then(|| Anchor {
            time: self.drawing_time(at.floor()).saturating_add(inside),
            price,
        })
    }

    /// Where a point of a stroke is on the screen. See `free_anchor_at`.
    pub(crate) fn free_point(&self, anchor: Anchor) -> Option<(f64, f64)> {
        let index = self.drawing_index(anchor.time)?;
        let inside = ((anchor.time - self.drawing_time(index)) as f64 / self.bar_step() as f64)
            .clamp(0.0, 0.999);
        Some((self.view.x_of(index + inside), self.price.y(anchor.price)))
    }

    /// The open, high, low or close of a bar, whichever is nearest to row
    /// `y`. `None` right of the newest bar, where there is no candle.
    fn candle_price_near(&self, index: f64, y: f64) -> Option<f64> {
        if !(index >= 0.0 && index < self.series.len() as f64) {
            return None;
        }
        let bar = self.series.bar(index as usize);
        let far = |price: &f64| (self.price.y(*price) - y).abs();
        [bar.open, bar.high, bar.low, bar.close]
            .into_iter()
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Where the moving end of a line goes, for a pointer at (x, y).
    ///
    /// With Shift, the line from the other end snaps to the nearest of
    /// eight directions on the screen: level, upright, or at 45 degrees.
    /// A level line stays at one price. An upright line stays on one bar.
    /// A box does not care about Shift.
    fn end_point(&self, kind: DrawingKind, other_end: Anchor, x: f64, y: f64) -> Option<Anchor> {
        let at = self.anchor_at(x, y)?;
        if !(self.drawing_level && kind.line_like()) {
            return Some(at);
        }
        // The other end is not loaded: a level line is all that can be said.
        let Some(from) = self.drawing_point(other_end) else {
            return Some(Anchor {
                price: other_end.price,
                ..at
            });
        };
        let (dx, dy) = (x - from.0, y - from.1);
        // Count the direction in eighths of a full turn. 0 and 4 are level,
        // 2 and 6 are upright, the odd ones are the slants.
        let eighth = (dy.atan2(dx) / std::f64::consts::FRAC_PI_4).round() as i64;
        match eighth.rem_euclid(4) {
            0 => Some(Anchor {
                price: other_end.price,
                ..at
            }),
            2 => Some(Anchor {
                time: other_end.time,
                ..at
            }),
            _ => {
                // A slant goes as far up or down as it goes sideways. The
                // end stands on a whole bar, so the height is taken from
                // the place of that bar.
                let sideways = (self.drawing_x(at.time)? - from.0).abs();
                let price = self.price.price_at(from.1 + sideways * dy.signum());
                price.is_finite().then_some(Anchor {
                    time: at.time,
                    price,
                })
            }
        }
    }

    /// The drawing, moved by a number of bars and by a price amount. A line
    /// at one price does not move sideways. An upright line does not move up
    /// or down. All points always move by the same number of bars.
    fn shifted(&self, drawing: &Drawing, bars: i64, by: f64) -> Drawing {
        let mut moved = drawing.clone();
        if self.series.is_empty() {
            return moved;
        }
        let by = if drawing.kind == DrawingKind::Vertical {
            0.0
        } else {
            by
        };
        let index_of = |anchor: &Anchor| self.drawing_index(anchor.time).unwrap_or(0.0);
        // No point may leave the bars that there are, or go too far past the newest.
        let indexes: Vec<f64> = drawing.all_points().iter().map(index_of).collect();
        let lowest = indexes.iter().copied().fold(f64::INFINITY, f64::min);
        let highest = indexes.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let most = (self.series.len() as i64 - 1 + MOST_BARS_AHEAD) as f64;
        let bars = if matches!(drawing.kind, DrawingKind::Horizontal | DrawingKind::Alert)
            || !lowest.is_finite()
        {
            0.0
        } else {
            (bars as f64).clamp(-lowest, (most - highest).max(-lowest))
        };
        // A point of a stroke can lie inside a bar. It keeps that place.
        let free = drawing.kind.freehand();
        let step = self.bar_step();
        let place = |anchor: Anchor| {
            let index = index_of(&anchor);
            let time = if bars == 0.0 {
                anchor.time
            } else {
                let inside = if free {
                    (anchor.time - self.drawing_time(index)).clamp(0, step - 1)
                } else {
                    0
                };
                self.drawing_time(index + bars).saturating_add(inside)
            };
            Anchor {
                time,
                price: anchor.price + by,
            }
        };
        moved.first = place(drawing.first);
        moved.second = place(drawing.second);
        // The third point moves with the other two. For a position that is its stop.
        moved.third = place(drawing.third);
        moved.more = drawing.more.iter().map(|point| place(*point)).collect();
        moved
    }

    // ---- What is under the pointer ----

    /// The drawing at a point, and which part of it. The ends of the
    /// selected drawing come first, so they can be taken even when another
    /// drawing lies over them.
    fn drawing_hit(&self, x: f64, y: f64, touch: bool) -> Option<(usize, u8)> {
        if !self.in_plot(x, y) {
            return None;
        }
        let reach = if touch { REACH_TOUCH } else { REACH_MOUSE } * self.view.scale;
        if let Some(index) = self.drawing_selected {
            if let Some(part) = self
                .drawing_part_at(index, x, y, reach)
                .filter(|part| *part != BODY)
            {
                return Some((index, part));
            }
        }
        // A drawing that is not shown can not be taken hold of.
        (0..self.drawings.len())
            .rev()
            .filter(|index| self.drawing_shown(*index))
            .find_map(|index| {
                self.drawing_part_at(index, x, y, reach)
                    .map(|part| (index, part))
            })
    }

    fn drawing_part_at(&self, index: usize, x: f64, y: f64, reach: f64) -> Option<u8> {
        let d = self.drawings.get(index)?;
        let a = self.drawing_point(d.first);
        let b = self.drawing_point(d.second);
        let near = |point: (f64, f64)| (point.0 - x).hypot(point.1 - y) <= reach;
        let inside = |(left, top, right, bottom): (f64, f64, f64, f64)| {
            x >= left - reach && x <= right + reach && y >= top - reach && y <= bottom + reach
        };
        if d.kind.has_shape() {
            // Each of its points can be moved alone. Any of its lines, and
            // the inside of a filled part, takes hold of the whole drawing.
            if let Some(index) = self.grips(d).into_iter().position(near) {
                // A mark with one point moves as a whole.
                return Some(if d.kind.one_point() {
                    BODY
                } else {
                    part_of_point(index)
                });
            }
            return self.shape(d).touches((x, y), reach).then_some(BODY);
        }
        match d.kind {
            DrawingKind::Horizontal | DrawingKind::Alert => {
                ((self.price.y(d.first.price) - y).abs() <= reach).then_some(BODY)
            }
            DrawingKind::Vertical => a.filter(|point| (point.0 - x).abs() <= reach).map(|_| BODY),
            DrawingKind::HorizontalRay => a
                .filter(|point| (point.1 - y).abs() <= reach && x >= point.0 - reach)
                .map(|_| BODY),
            DrawingKind::Cross => a
                .filter(|point| (point.1 - y).abs() <= reach || (point.0 - x).abs() <= reach)
                .map(|_| BODY),
            DrawingKind::Text => self.note_box(d).filter(|area| inside(*area)).map(|_| BODY),
            DrawingKind::Trend | DrawingKind::Ray | DrawingKind::Extended => {
                if a.is_some_and(near) {
                    return Some(FIRST);
                }
                if b.is_some_and(near) {
                    return Some(SECOND);
                }
                self.line_on_screen(d.kind, a?, b?)
                    .filter(|(from, to)| distance_to_segment((x, y), *from, *to) <= reach)
                    .map(|_| BODY)
            }
            DrawingKind::Rectangle | DrawingKind::Measure => {
                let (a, b) = (a?, b?);
                let corners = [
                    (a, FIRST),
                    (b, SECOND),
                    ((a.0, b.1), CORNER_A),
                    ((b.0, a.1), CORNER_B),
                ];
                if let Some((_, part)) = corners.into_iter().find(|(corner, _)| near(*corner)) {
                    return Some(part);
                }
                inside((a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))).then_some(BODY)
            }
            DrawingKind::Fib => {
                let (a, b) = (a?, b?);
                if near(a) {
                    return Some(FIRST);
                }
                if near(b) {
                    return Some(SECOND);
                }
                self.wide_box(d).filter(|area| inside(*area)).map(|_| BODY)
            }
            DrawingKind::Position => {
                let (a, b) = (a?, b?);
                let ends = [
                    (a, FIRST),
                    (b, SECOND),
                    ((b.0, self.price.y(d.third.price)), STOP),
                ];
                if let Some((_, part)) = ends.into_iter().find(|(end, _)| near(*end)) {
                    return Some(part);
                }
                self.wide_box(d).filter(|area| inside(*area)).map(|_| BODY)
            }
            DrawingKind::FibExtension
            | DrawingKind::FibChannel
            | DrawingKind::FibTimeZone
            | DrawingKind::FibFan
            | DrawingKind::FibTime => {
                let third = if d.kind.points() == 3 {
                    self.drawing_point(d.third)
                } else {
                    None
                };
                let ends = [(a, FIRST), (b, SECOND), (third, THIRD)];
                if let Some((_, part)) = ends.into_iter().find(|(end, _)| end.is_some_and(near)) {
                    return Some(part);
                }
                // Any of its lines takes hold of the whole drawing.
                let on_a_line = |from: (f64, f64), to: (f64, f64)| {
                    distance_to_segment((x, y), from, to) <= reach
                };
                (self
                    .level_lines(d)
                    .iter()
                    .any(|level| on_a_line(level.from, level.to))
                    || self
                        .helper_lines(d)
                        .iter()
                        .any(|(from, to)| on_a_line(*from, *to)))
                .then_some(BODY)
            }
            // The newer kinds are answered above.
            _ => None,
        }
    }

    /// The points of a drawing on the screen: first, second, third.
    fn three_points(&self, d: &Drawing) -> Option<[(f64, f64); 3]> {
        Some([
            self.drawing_point(d.first)?,
            self.drawing_point(d.second)?,
            self.drawing_point(d.third)?,
        ])
    }

    /// The thin dotted lines that join the picked points of a drawing with
    /// three points, cut to the plot. They show how it was built.
    fn helper_lines(&self, d: &Drawing) -> Vec<((f64, f64), (f64, f64))> {
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        let Some([a, b, c]) = self.three_points(d) else {
            return Vec::new();
        };
        let legs: &[((f64, f64), (f64, f64))] = match d.kind {
            DrawingKind::FibExtension | DrawingKind::FibTime => &[(a, b), (b, c)],
            DrawingKind::FibFan | DrawingKind::FibTimeZone => &[(a, b)],
            _ => &[],
        };
        legs.iter()
            .filter_map(|(from, to)| clip_span(*from, *to, w, h, 0.0, 1.0))
            .collect()
    }

    /// The color of one level of a Fibonacci drawing: the color of its
    /// ratio, or the one color of the drawing if the user asked for that.
    pub(crate) fn level_shade(&self, d: &Drawing, ratio: f64) -> Color {
        if !d.level_colors {
            return hex(d.color);
        }
        // A level the user gave a color of its own has that color.
        let own = d
            .levels
            .iter()
            .find(|(level, _)| (level - ratio).abs() < 1e-9)
            .map(|(_, color)| *color);
        hex(own.unwrap_or(level_color(ratio)))
    }

    /// The soft fills between the level lines of a Fibonacci drawing whose
    /// levels are prices: the retracement and the extension. Each is left,
    /// top, width, height and color, cut to the plot. The fill between two
    /// lines has the color of the one further from 0.
    fn level_bands(&self, d: &Drawing) -> Vec<(f64, f64, f64, f64, Color)> {
        let s = self.view.scale;
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        // Each ratio with its price, and the left and right end of the lines.
        let (prices, left, right): (Vec<(f64, f64)>, f64, f64) = match d.kind {
            DrawingKind::Fib => {
                let Some((l, _, r, _)) = self.wide_box(d) else {
                    return Vec::new();
                };
                (
                    d.level_list()
                        .iter()
                        .map(|ratio| {
                            (
                                *ratio,
                                d.second.price + (d.first.price - d.second.price) * ratio,
                            )
                        })
                        .collect(),
                    l,
                    r,
                )
            }
            DrawingKind::FibExtension => {
                let Some([a, b, c]) = self.three_points(d) else {
                    return Vec::new();
                };
                let left = a.0.min(b.0).min(c.0);
                let moved = d.second.price - d.first.price;
                (
                    d.level_list()
                        .iter()
                        .map(|ratio| (*ratio, d.third.price + moved * ratio))
                        .collect(),
                    left,
                    a.0.max(b.0).max(c.0).max(left + LEAST_BOX_W * s),
                )
            }
            _ => return Vec::new(),
        };
        let (left, right) = (left.max(0.0), right.min(w));
        if right <= left {
            return Vec::new();
        }
        prices
            .windows(2)
            .filter_map(|pair| {
                let (near, far) = (
                    self.price.y(pair[0].1).round(),
                    self.price.y(pair[1].1).round(),
                );
                let (top, bottom) = (near.min(far).max(0.0), near.max(far).min(h));
                (bottom > top).then(|| {
                    (
                        left,
                        top,
                        right - left,
                        bottom - top,
                        with_alpha(self.level_shade(d, pair[1].0), LEVEL_FILL),
                    )
                })
            })
            .collect()
    }

    /// The lines of a drawing that is made of many lines, one for each
    /// level: the Fibonacci tools other than the retracement. Each line is
    /// cut to the plot, and comes with the text of its level and the place
    /// for that text.
    fn level_lines(&self, d: &Drawing) -> Vec<Level> {
        let s = self.view.scale;
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        let mut levels = Vec::new();
        let on_y = |y: f64| y >= 0.0 && y < h;
        let shade = |ratio: f64| self.level_shade(d, ratio);
        // An upright line at a bar number, which may have a part of a bar.
        // Its text is left out where it would run into the text of the line
        // before it.
        let mut free_from = f64::NEG_INFINITY;
        let mut upright = |levels: &mut Vec<Level>, index: f64, text: String, color: Color| {
            let x = self.view.x_of(index + 0.5).round();
            if x >= 0.0 && x < w {
                let at = (x + 5.0 * s, h - 12.0 * s);
                let fits = at.0 >= free_from;
                if fits {
                    free_from = at.0 + (text.chars().count() as f64 * LETTER_W + 8.0) * s;
                }
                levels.push(Level {
                    from: (x, 0.0),
                    to: (x, h),
                    text: if fits { text } else { String::new() },
                    at,
                    color,
                });
            }
        };
        match d.kind {
            DrawingKind::FibExtension => {
                let Some([a, b, c]) = self.three_points(d) else {
                    return levels;
                };
                let (left, right) = (a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0));
                let (left, right) = (left.max(0.0), right.max(left + LEAST_BOX_W * s).min(w));
                if right <= left {
                    return levels;
                }
                // How far the next move goes, counted from the end of the pullback.
                let moved = d.second.price - d.first.price;
                for ratio in d.level_list() {
                    let price = d.third.price + moved * ratio;
                    let y = self.price.y(price).round();
                    if on_y(y) {
                        levels.push(Level {
                            from: (left, y),
                            to: (right, y),
                            text: format!(
                                "{} ({})",
                                ratio_text(ratio),
                                format_price(price, self.decimals)
                            ),
                            at: (left + 5.0 * s, y - 8.0 * s),
                            color: shade(ratio),
                        });
                    }
                }
            }
            DrawingKind::FibChannel => {
                let Some([a, b, c]) = self.three_points(d) else {
                    return levels;
                };
                // How far the third point is over or under the trend line, at its own bar.
                let on_line = if b.0 == a.0 {
                    a.1
                } else {
                    a.1 + (b.1 - a.1) * (c.0 - a.0) / (b.0 - a.0)
                };
                let width = c.1 - on_line;
                for ratio in d.level_list() {
                    let shift = width * ratio;
                    if let Some((from, to)) =
                        clip_span((a.0, a.1 + shift), (b.0, b.1 + shift), w, h, 0.0, 1.0)
                    {
                        let at = (
                            from.0.min(to.0) + 5.0 * s,
                            if from.0 <= to.0 { from.1 } else { to.1 } - 8.0 * s,
                        );
                        levels.push(Level {
                            from,
                            to,
                            text: ratio_text(ratio),
                            at,
                            color: shade(ratio),
                        });
                    }
                }
            }
            DrawingKind::FibTimeZone => {
                let (Some(first), Some(second)) = (
                    self.drawing_index(d.first.time),
                    self.drawing_index(d.second.time),
                ) else {
                    return levels;
                };
                for step in FIB_ZONE_STEPS {
                    upright(
                        &mut levels,
                        first + (second - first) * step as f64,
                        step.to_string(),
                        hex(d.color),
                    );
                }
            }
            DrawingKind::FibTime => {
                let (Some(first), Some(second), Some(third)) = (
                    self.drawing_index(d.first.time),
                    self.drawing_index(d.second.time),
                    self.drawing_index(d.third.time),
                ) else {
                    return levels;
                };
                for ratio in d.level_list() {
                    upright(
                        &mut levels,
                        third + (second - first) * ratio,
                        ratio_text(ratio),
                        shade(ratio),
                    );
                }
            }
            DrawingKind::FibFan => {
                let (Some(a), Some(b)) =
                    (self.drawing_point(d.first), self.drawing_point(d.second))
                else {
                    return levels;
                };
                // Lines from the first point, through points on the two far
                // sides of the box that the move spans. They go on past it.
                let mut ray = |through: (f64, f64), text: String, at: (f64, f64), color: Color| {
                    if let Some((from, to)) = clip_span(a, through, w, h, 0.0, f64::INFINITY) {
                        levels.push(Level {
                            from,
                            to,
                            text,
                            at,
                            color,
                        });
                    }
                };
                ray(b, "1".to_string(), (b.0 + 5.0 * s, b.1), shade(1.0));
                for ratio in d.level_list() {
                    // One line through each level of the price, with its ratio written next to it.
                    let by_price = (b.0, a.1 + (b.1 - a.1) * ratio);
                    ray(
                        by_price,
                        ratio_text(ratio),
                        (by_price.0 + 5.0 * s, by_price.1),
                        shade(ratio),
                    );
                    // And one through the same part of the time, in the same
                    // color. The ratio is not written twice.
                    ray(
                        (a.0 + (b.0 - a.0) * ratio, b.1),
                        String::new(),
                        b,
                        shade(ratio),
                    );
                }
            }
            _ => {}
        }
        levels
    }

    /// The part of a line that is on the screen. A ray goes on past its
    /// second point, an extended line past both.
    fn line_on_screen(
        &self,
        kind: DrawingKind,
        a: (f64, f64),
        b: (f64, f64),
    ) -> Option<((f64, f64), (f64, f64))> {
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        match kind {
            DrawingKind::Extended => clip_span(a, b, w, h, f64::NEG_INFINITY, f64::INFINITY),
            DrawingKind::Ray => clip_span(a, b, w, h, 0.0, f64::INFINITY),
            _ => clip_span(a, b, w, h, 0.0, 1.0),
        }
    }

    /// The box of a drawing that spans a stretch of bars and a stretch of
    /// prices: left, top, right, bottom on the screen, not cut to the plot.
    /// Both ends on one bar would give it no width, so it always has some.
    fn wide_box(&self, d: &Drawing) -> Option<(f64, f64, f64, f64)> {
        let a = self.drawing_point(d.first)?;
        let b = self.drawing_point(d.second)?;
        let (left, right) = (
            a.0.min(b.0),
            a.0.max(b.0)
                .max(a.0.min(b.0) + LEAST_BOX_W * self.view.scale),
        );
        let mut rows = vec![a.1, b.1];
        if d.kind == DrawingKind::Position {
            rows.push(self.price.y(d.third.price));
        }
        let top = rows.iter().copied().fold(f64::INFINITY, f64::min);
        let bottom = rows.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Some((left, top, right, bottom))
    }

    /// The room a text note takes on the screen: left, top, right, bottom.
    /// The text starts a little right of its point, where the small square
    /// of a selected note sits.
    fn note_box(&self, d: &Drawing) -> Option<(f64, f64, f64, f64)> {
        let a = self.drawing_point(d.first)?;
        let s = self.view.scale;
        let letters = d.note_text().chars().count() as f64;
        Some((
            a.0 - 5.0 * s,
            a.1 - 8.0 * s,
            a.0 + (NOTE_SHIFT + letters * LETTER_W + 3.0) * s,
            a.1 + 8.0 * s,
        ))
    }

    /// The pointer moved with nothing pressed. Returns 0 over no drawing,
    /// 1 over a drawing, and 2 over an end that can be moved alone. The page
    /// picks the mouse cursor from this. The drawing under the pointer is
    /// drawn with a glow.
    pub fn drawing_hover_at(&mut self, x: f64, y: f64, touch: bool) -> u8 {
        let hit = if self.drawing_tool.is_some() || self.drawing_drag.is_some() {
            None
        } else {
            self.drawing_hit(x, y, touch)
        };
        let over = hit.map(|(index, _)| index);
        if over != self.drawing_hover {
            self.drawing_hover = over;
            self.dirty = true;
        }
        match hit {
            None => 0,
            Some((index, part)) if part == BODY || self.drawing_fixed(&self.drawings[index]) => 1,
            Some(_) => 2,
        }
    }

    // ---- Moving a drawing with the pointer ----

    /// A press. It selects the drawing under it and starts to move it, or
    /// one end of it. A press on nothing drops the selection. With `copy`,
    /// a press on the body of a drawing makes a copy and moves the copy.
    pub fn drawing_begin(&mut self, x: f64, y: f64, touch: bool, copy: bool) -> bool {
        if self.read_only() {
            return false;
        }
        if self.drawing_tool.is_some() {
            return false;
        }
        self.drawing_end(true);
        let hit = self.drawing_hit(x, y, touch);
        if hit.map(|(index, _)| index) != self.drawing_selected {
            self.drawing_look_try = None;
        }
        self.drawing_selected = hit.map(|(index, _)| index);
        self.dirty = true;
        let Some((from, part)) = hit else {
            return false;
        };
        self.set_drawing_focus(x, y);
        // A locked drawing is selected by the press, and stays where it is.
        if self.drawing_fixed(&self.drawings[from]) {
            return false;
        }
        let original = self.drawings[from].clone();
        let copied = copy && part == BODY;
        let index = if copied {
            self.drawings.push(original.clone());
            self.drawings.len() - 1
        } else {
            from
        };
        self.drawing_selected = Some(index);
        // An end stays as far from the pointer as it was when the press began.
        let offset = match self.part_point(&original, part) {
            Some(end) => (x - end.0, y - end.1),
            None => (0.0, 0.0),
        };
        self.drawing_drag = Some(DrawingDrag {
            index,
            from,
            copied,
            part,
            original,
            start: (x, y),
            at: (x, y),
            offset,
            start_index: self.view.index_at(x),
            start_price: self.price.price_at(y),
        });
        self.slide = None;
        true
    }

    /// Where an end or a corner of a drawing is on the screen.
    fn part_point(&self, d: &Drawing, part: u8) -> Option<(f64, f64)> {
        if d.kind.has_shape() {
            return self.shape_point(d, point_of_part(part)?);
        }
        let a = self.drawing_point(d.first);
        let b = self.drawing_point(d.second);
        match part {
            FIRST => a,
            SECOND => b,
            CORNER_A => Some((a?.0, b?.1)),
            CORNER_B => Some((b?.0, a?.1)),
            STOP => Some((b?.0, self.price.y(d.third.price))),
            THIRD => self.drawing_point(d.third),
            more if more >= POINT_4 => d
                .more
                .get((more - POINT_4) as usize)
                .and_then(|point| self.drawing_point(*point)),
            _ => None,
        }
    }

    pub fn drawing_drag_to(&mut self, x: f64, y: f64) {
        if self.series.is_empty() || !x.is_finite() || !y.is_finite() {
            return;
        }
        if self.drawing_drag.is_none() {
            return;
        }
        // The settings come back next to where the pointer lets go.
        self.set_drawing_focus(x, y);
        let Some(drag) = self.drawing_drag.as_mut() else {
            return;
        };
        drag.at = (x, y);
        let (index, part, start, offset) = (drag.index, drag.part, drag.start, drag.offset);
        let (start_index, start_price) = (drag.start_index, drag.start_price);
        let original = drag.original.clone();
        let kind = original.kind;
        let mut result = original.clone();
        if part == BODY {
            let mut bars = (self.view.index_at(x) - start_index).round() as i64;
            let mut by = self.price.price_at(y) - start_price;
            // With Shift the drawing only moves sideways, or only up and down.
            if self.drawing_level {
                if (x - start.0).abs() >= (y - start.1).abs() {
                    by = 0.0;
                } else {
                    bars = 0;
                }
            }
            result = self.shifted(&original, bars, by);
            // A line at one price follows the magnet like a single point does.
            if self.magnet_now() && matches!(kind, DrawingKind::Horizontal | DrawingKind::Alert) {
                if let Some(price) = self.candle_price_near(self.view.index_at(x).floor(), y) {
                    result.first.price = price;
                    result.second.price = price;
                }
            }
        } else {
            let (to_x, to_y) = (x - offset.0, y - offset.1);
            let Some(to) = self.anchor_at(to_x, to_y) else {
                return;
            };
            match (kind, part) {
                // The stop of a position only moves up and down.
                (DrawingKind::Position, STOP) => result.third.price = to.price,
                // A path or a polyline: the point that was pressed.
                (kind, part) if kind.any_points() => {
                    if let Some(index) = point_of_part(part) {
                        result.set_point(index, to);
                    }
                }
                (_, THIRD) => result.third = to,
                (_, more) if more >= POINT_4 => {
                    if let Some(point) = result.more.get_mut((more - POINT_4) as usize) {
                        *point = to;
                    }
                }
                (_, CORNER_A) => {
                    result.first.time = to.time;
                    result.second.price = to.price;
                }
                (_, CORNER_B) => {
                    result.second.time = to.time;
                    result.first.price = to.price;
                }
                (_, FIRST) if kind.line_like() => {
                    result.first = self
                        .end_point(kind, result.second, to_x, to_y)
                        .unwrap_or(to)
                }
                (_, SECOND) if kind.line_like() => {
                    result.second = self.end_point(kind, result.first, to_x, to_y).unwrap_or(to)
                }
                (_, FIRST) => result.first = to,
                (_, _) => result.second = to,
            }
            result = result.with_stop_on_its_side(self.price_tick());
            // Two ends on the same spot would leave nothing to see or to take hold of.
            if result.first == result.second {
                return;
            }
        }
        if result.first.price.is_finite()
            && result.second.price.is_finite()
            && index < self.drawings.len()
        {
            self.drawings[index] = result;
            self.dirty = true;
        }
    }

    /// The press was lifted. With `cancel` the drawing goes back to where it
    /// was. Returns true if the drawings changed.
    pub fn drawing_end(&mut self, cancel: bool) -> bool {
        let Some(drag) = self.drawing_drag.take() else {
            return false;
        };
        let changed = self
            .drawings
            .get(drag.index)
            .is_some_and(|d| *d != drag.original);
        if cancel || !changed {
            if drag.copied {
                // A copy that was not moved lies right on the first one. It is dropped.
                self.drawings.truncate(drag.index);
                self.drawing_selected = Some(drag.from);
            } else if changed {
                self.drawings[drag.index] = drag.original;
            }
            self.dirty = true;
            return false;
        }
        let mut before = self.drawings.clone();
        if drag.copied {
            before.truncate(drag.index);
        } else {
            before[drag.index] = drag.original;
        }
        self.remember(before);
        // An alert at a new price tells again.
        self.drawings[drag.index].done = false;
        true
    }

    // ---- The menu of one drawing ----

    /// A right-click. It selects the drawing under it and gives its menu.
    /// `None` when there is no drawing there. `keys` is false on a device
    /// without a keyboard, where the key names are left out.
    pub fn drawing_menu_at(
        &mut self,
        x: f64,
        y: f64,
        touch: bool,
        keys: bool,
    ) -> Option<DrawingMenu> {
        if self.drawing_tool.is_some() || self.drawing_drag.is_some() || self.read_only() {
            return None;
        }
        let (index, _) = self.drawing_hit(x, y, touch)?;
        if self.drawing_selected != Some(index) {
            self.drawing_look_try = None;
        }
        self.drawing_selected = Some(index);
        self.set_drawing_focus(x, y);
        self.dirty = true;
        let drawing = &self.drawings[index];
        let name = drawing.kind.name();
        let title = if drawing.label.is_empty() || drawing.label == name {
            name.to_string()
        } else {
            format!("{name} · {}", drawing.label)
        };
        let item = |action, label, note| DrawingMenuItem {
            action,
            label,
            note: if keys { note } else { "" },
        };
        let mut items = Vec::new();
        // What only this kind of drawing can do comes first.
        if drawing.kind == DrawingKind::Alert && drawing.done {
            items.push(item(DrawingAction::AlertOn, "Turn the alert on again", ""));
        }
        items.push(item(DrawingAction::Copy, "Make a copy", "Ctrl + drag"));
        items.push(item(
            DrawingAction::Lock,
            if drawing.locked {
                "Unlock"
            } else {
                "Lock in place"
            },
            "",
        ));
        items.push(item(DrawingAction::Hide, "Hide", ""));
        if index + 1 < self.drawings.len() {
            items.push(item(DrawingAction::ToFront, "Bring to front", ""));
        }
        if index > 0 {
            items.push(item(DrawingAction::ToBack, "Send to back", ""));
        }
        items.push(item(DrawingAction::Delete, "Delete", "Del"));
        Some(DrawingMenu { title, items })
    }

    /// The user picked a line of the menu. It acts on the selected drawing.
    pub fn pick_drawing_menu(&mut self, action: DrawingAction) -> bool {
        if self.read_only() {
            return false;
        }
        match action {
            DrawingAction::Copy => match self.selected_drawing().cloned() {
                Some(drawing) => {
                    self.add_copy(&drawing);
                    true
                }
                None => false,
            },
            DrawingAction::ToFront => self.reorder_selected_drawing(true),
            DrawingAction::ToBack => self.reorder_selected_drawing(false),
            DrawingAction::Delete => self.remove_selected_drawing(),
            DrawingAction::Lock => self.lock_selected_drawing(),
            DrawingAction::AlertOn => self.turn_selected_alert_on(),
            DrawingAction::Hide => self.hide_selected_drawing(),
        }
    }

    // ---- Where the settings of the selected drawing go ----

    /// Remember the spot the user pressed, as a bar number and a price. So
    /// it stays on the same candles when the chart moves.
    fn set_drawing_focus(&mut self, x: f64, y: f64) {
        let price = self.price.price_at(y);
        self.drawing_focus =
            (x.is_finite() && price.is_finite()).then(|| (self.view.index_at(x), price));
    }

    /// The part of a drawing that is on the screen. `None` if no part is.
    fn drawing_seen(&self, d: &Drawing) -> Option<Seen> {
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        let a = self.drawing_point(d.first);
        let b = self.drawing_point(d.second);
        let on_x = |x: f64| x >= 0.0 && x < w;
        let on_y = |y: f64| y >= 0.0 && y < h;
        // A box, cut down to the plot.
        let cut = |(left, top, right, bottom): (f64, f64, f64, f64)| {
            let (left, top, right, bottom) =
                (left.max(0.0), top.max(0.0), right.min(w), bottom.min(h));
            (right >= left && bottom >= top).then_some(Seen::Area(left, top, right, bottom))
        };
        if d.kind.has_shape() {
            // The room that all of its lines take together. The text of a
            // note or a pin counts too: the settings must not cover it.
            let room = self.shape(d).bounds()?;
            return cut(match self.note_popup(d) {
                Some(tag) => (
                    room.0.min(tag.left),
                    room.1.min(tag.top),
                    room.2.max(tag.right),
                    room.3.max(tag.bottom),
                ),
                None => room,
            });
        }
        match d.kind {
            DrawingKind::Horizontal | DrawingKind::Alert => {
                let y = self.price.y(d.first.price);
                on_y(y).then_some(Seen::Line((0.0, y), (w, y)))
            }
            DrawingKind::Vertical => a
                .filter(|p| on_x(p.0))
                .map(|p| Seen::Line((p.0, 0.0), (p.0, h))),
            DrawingKind::HorizontalRay => a
                .filter(|p| on_y(p.1) && p.0 < w)
                .map(|p| Seen::Line((p.0.max(0.0), p.1), (w, p.1))),
            DrawingKind::Cross => {
                let p = a?;
                match (on_x(p.0), on_y(p.1)) {
                    (true, true) => Some(Seen::Cross(p, w, h)),
                    (false, true) => Some(Seen::Line((0.0, p.1), (w, p.1))),
                    (true, false) => Some(Seen::Line((p.0, 0.0), (p.0, h))),
                    (false, false) => None,
                }
            }
            DrawingKind::Trend | DrawingKind::Ray | DrawingKind::Extended => self
                .line_on_screen(d.kind, a?, b?)
                .map(|(from, to)| Seen::Line(from, to)),
            DrawingKind::Rectangle | DrawingKind::Measure => {
                let (a, b) = (a?, b?);
                cut((a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)))
            }
            DrawingKind::Fib | DrawingKind::Position => cut(self.wide_box(d)?),
            DrawingKind::Text => cut(self.note_box(d)?),
            DrawingKind::FibExtension
            | DrawingKind::FibChannel
            | DrawingKind::FibTimeZone
            | DrawingKind::FibFan
            | DrawingKind::FibTime => {
                // The room that all of its lines take together.
                let lines: Vec<((f64, f64), (f64, f64))> = self
                    .level_lines(d)
                    .iter()
                    .map(|level| (level.from, level.to))
                    .chain(self.helper_lines(d))
                    .collect();
                let ends = || lines.iter().flat_map(|(from, to)| [*from, *to]);
                if lines.is_empty() {
                    return None;
                }
                let most =
                    |pick: fn(&(f64, f64)) -> f64, start: f64, better: fn(f64, f64) -> f64| {
                        ends().map(|p| pick(&p)).fold(start, better)
                    };
                cut((
                    most(|p| p.0, f64::INFINITY, f64::min),
                    most(|p| p.1, f64::INFINITY, f64::min),
                    most(|p| p.0, f64::NEG_INFINITY, f64::max),
                    most(|p| p.1, f64::NEG_INFINITY, f64::max),
                ))
            }
            // The newer kinds are answered above.
            _ => None,
        }
    }

    /// Where the settings of the selected drawing go: close to the spot the
    /// user pressed on it, and not on the drawing.
    ///
    /// `width` and `height` are the size of the settings. `area` is the
    /// part of the chart they may use: left, top, right, bottom. All in
    /// layout pixels.
    ///
    /// If the chart has no free spot at all (a big drawing on a small
    /// screen), the spot that covers the least of the drawing is taken.
    ///
    /// `None` when nothing is selected, while the drawing is being moved,
    /// when it is not on the screen, or when the settings are bigger than
    /// `area`. The page then shows the settings in their fixed place.
    pub fn drawing_panel_place(
        &self,
        width: f64,
        height: f64,
        area: [f64; 4],
    ) -> Option<PanelPlace> {
        if self.drawing_drag.is_some() {
            return None;
        }
        let seen = self.drawing_seen(self.selected_drawing()?)?;
        let s = self.view.scale;
        let (w, h) = (width * s, height * s);
        let [left, top, right, bottom] = area.map(|v| v * s);
        if !(w > 0.0 && h > 0.0 && right - left >= w && bottom - top >= h) {
            return None;
        }
        // Start from the point of the drawing next to where the user pressed.
        let pressed = self
            .drawing_focus
            .map(|(index, price)| (self.view.x_of(index), self.price.y(price)));
        let spot = seen.nearest(
            pressed
                .filter(|p| p.0.is_finite() && p.1.is_finite())
                .unwrap_or(seen.middle()),
        );
        let keep_off = PANEL_KEEP_OFF * s;
        // The spot that covers the least so far, if none is free.
        let mut least: Option<(f64, PanelPlace)> = None;
        // Try over it, under it, the four corners and the two sides. First
        // close by, then further and further away.
        for step in 0..PANEL_TRIES {
            let d = (PANEL_GAP + step as f64 * PANEL_STEP) * s;
            let tries = [
                (spot.0 - w / 2.0, spot.1 - d - h),
                (spot.0 - w / 2.0, spot.1 + d),
                (spot.0 + d, spot.1 - d - h),
                (spot.0 - d - w, spot.1 - d - h),
                (spot.0 + d, spot.1 + d),
                (spot.0 - d - w, spot.1 + d),
                (spot.0 + d, spot.1 - h / 2.0),
                (spot.0 - d - w, spot.1 - h / 2.0),
            ];
            for (x, y) in tries {
                let (x, y) = (x.clamp(left, right - w), y.clamp(top, bottom - h));
                let place = PanelPlace {
                    x: x / s,
                    y: y / s,
                    above: y + h / 2.0 < spot.1,
                };
                let covered = seen.covered(
                    x - keep_off,
                    y - keep_off,
                    x + w + keep_off,
                    y + h + keep_off,
                );
                if covered == 0.0 {
                    return Some(place);
                }
                if least.is_none_or(|(so_far, _)| covered < so_far) {
                    least = Some((covered, place));
                }
            }
        }
        least.map(|(_, place)| place)
    }

    /// One line that tells the user what the picked tool waits for. Empty
    /// with no tool. `keys` is false on a device without a keyboard.
    pub fn drawing_hint(&self, keys: bool) -> String {
        let Some(kind) = self.drawing_tool else {
            return String::new();
        };
        let name = kind.name();
        let stop = if keys { " Esc stops." } else { "" };
        let level = if keys {
            " Hold Shift for a level, upright or 45 degree line."
        } else {
            ""
        };
        let magnet = match (keys, self.drawing_magnet) {
            (false, _) => "",
            (true, false) => " Hold Ctrl or Cmd to jump to the candle prices.",
            (true, true) => " Hold Ctrl or Cmd to let go of the candle prices.",
        };
        // A drawing whose points have names: say which one is next.
        let names = kind.point_names();
        if !names.is_empty() {
            let (set, all) = (self.drawing_placed().len(), names.len());
            let what = names[set.min(all - 1)];
            // With Shift, the last point of an ellipse makes it a circle.
            let round = if keys && kind == DrawingKind::Ellipse && set == 2 {
                " Hold Shift for a circle."
            } else {
                ""
            };
            return if set == 0 {
                format!("{name}: pick {what}, or press and drag. Step 1 of {all}.{stop}")
            } else {
                format!(
                    "{name}: pick {what}. Step {} of {all}.{round}{magnet}",
                    set + 1
                )
            };
        }
        // A drawing with three points: say which one is next.
        if kind.points() == 3 {
            let (first, second, third) = match kind {
                DrawingKind::FibExtension => (
                    "the start of the move",
                    "the end of the move",
                    "the end of the pullback",
                ),
                DrawingKind::FibChannel => (
                    "the first point of the trend line",
                    "the second point of the trend line",
                    "a point that sets the width",
                ),
                _ => (
                    "the start of a length of time",
                    "the end of that length",
                    "the bar to count from",
                ),
            };
            return match (self.drawing_start.is_some(), self.drawing_mid.is_some()) {
                (false, _) => {
                    format!("{name}: pick {first}, or press and drag. Step 1 of 3.{stop}")
                }
                (true, false) => format!("{name}: pick {second}. Step 2 of 3.{magnet}"),
                (true, true) => format!("{name}: pick {third}. Step 3 of 3.{magnet}"),
            };
        }
        match (kind, self.drawing_start.is_some()) {
            (DrawingKind::Trend | DrawingKind::Ray | DrawingKind::Extended, false) => {
                format!("{name}: pick the first point, or press and drag.{stop}")
            }
            (DrawingKind::Trend | DrawingKind::Ray | DrawingKind::Extended, true) => {
                format!("{name}: pick the second point.{level}{magnet}")
            }
            (DrawingKind::Rectangle, false) => {
                format!("{name}: pick the first corner, or press and drag.{stop}")
            }
            (DrawingKind::Rectangle, true) => format!("{name}: pick the opposite corner.{magnet}"),
            (DrawingKind::Measure, false) => {
                format!("{name}: pick the first point, or press and drag.{stop}")
            }
            (DrawingKind::Measure, true) => format!("{name}: pick the second point.{magnet}"),
            (DrawingKind::Fib, false) => {
                format!("{name}: pick the start of the move, or press and drag.{stop}")
            }
            (DrawingKind::Fib, true) => format!("{name}: pick the end of the move.{magnet}"),
            (DrawingKind::Position, false) => {
                format!("{name}: pick the entry price, or press and drag.{stop}")
            }
            (DrawingKind::Position, true) => format!(
                "{name}: pick the target. Over the entry for a long position, under it for a short one."
            ),
            (DrawingKind::Horizontal, _) => format!("{name}: pick a price.{magnet}{stop}"),
            (DrawingKind::HorizontalRay, _) => {
                format!("{name}: pick the point where it starts.{magnet}{stop}")
            }
            (DrawingKind::Vertical, _) => format!("{name}: pick a bar.{stop}"),
            (DrawingKind::Cross, _) => format!("{name}: pick a point.{magnet}{stop}"),
            (DrawingKind::Text, _) => {
                format!("{name}: pick the place for the text. Then type it.{stop}")
            }
            (DrawingKind::Alert, _) => format!(
                "{name}: pick a price. You are told when the price crosses it, while this page is open.{stop}"
            ),
            (DrawingKind::FibCircles | DrawingKind::FibSpiral | DrawingKind::FibArcs, false) => {
                format!("{name}: pick the middle, or press and drag.{stop}")
            }
            (DrawingKind::FibCircles | DrawingKind::FibSpiral | DrawingKind::FibArcs, true) => {
                format!("{name}: pick a point that sets the size.{magnet}")
            }
            (
                DrawingKind::GannBox | DrawingKind::GannSquare | DrawingKind::GannSquareFixed,
                false,
            ) => format!("{name}: pick the first corner, or press and drag.{stop}"),
            (
                DrawingKind::GannBox | DrawingKind::GannSquare | DrawingKind::GannSquareFixed,
                true,
            ) => format!("{name}: pick the opposite corner.{magnet}"),
            (DrawingKind::GannFan, false) => {
                format!("{name}: pick the point the lines start from, or press and drag.{stop}")
            }
            (DrawingKind::GannFan, true) => {
                format!("{name}: pick a point on the line of 1/1.{magnet}")
            }
            (DrawingKind::FibTimeZone, false) => {
                format!("{name}: pick the bar where it starts, or press and drag.{stop}")
            }
            (DrawingKind::FibTimeZone, true) => {
                format!("{name}: pick a bar one length of time further.")
            }
            (DrawingKind::FibFan, false) => {
                format!("{name}: pick the start of the move, or press and drag.{stop}")
            }
            (DrawingKind::FibFan, true) => format!("{name}: pick the end of the move.{magnet}"),
            (DrawingKind::RegressionTrend, false) => {
                format!("{name}: pick the first bar, or press and drag.{stop}")
            }
            (DrawingKind::RegressionTrend, true) => format!("{name}: pick the last bar."),
            (DrawingKind::Arrow, false) => {
                format!("{name}: pick the point where it starts, or press and drag.{stop}")
            }
            (DrawingKind::Arrow, true) => {
                format!("{name}: pick the point it shows at.{level}{magnet}")
            }
            (DrawingKind::Circle, false) => {
                format!("{name}: pick the middle, or press and drag.{stop}")
            }
            (DrawingKind::Circle, true) => format!("{name}: pick a point on the circle.{magnet}"),
            (DrawingKind::Curve | DrawingKind::DoubleCurve, false) => {
                format!("{name}: pick the point where it starts, or press and drag.{stop}")
            }
            (DrawingKind::Curve, true) => format!(
                "{name}: pick the point where it ends. Then pull the point in the middle to bend it.{magnet}"
            ),
            (DrawingKind::DoubleCurve, true) => format!(
                "{name}: pick the point where it ends. Then pull the two points on the line to bend it.{magnet}"
            ),
            (DrawingKind::InfoLine | DrawingKind::TrendAngle, false) => {
                format!("{name}: pick the first point, or press and drag.{stop}")
            }
            (DrawingKind::InfoLine | DrawingKind::TrendAngle, true) => {
                format!("{name}: pick the second point.{level}{magnet}")
            }
            (DrawingKind::CyclicLines, false) => {
                format!("{name}: pick the bar of the first line, or press and drag.{stop}")
            }
            (DrawingKind::CyclicLines, true) => format!(
                "{name}: pick the bar of the second line. The other lines follow with the same gap."
            ),
            (DrawingKind::TimeCycles, false) => {
                format!("{name}: pick where the first half circle starts, or press and drag.{stop}")
            }
            (DrawingKind::TimeCycles, true) => {
                format!("{name}: pick where it ends. The others follow with the same width.")
            }
            (DrawingKind::SineLine, false) => {
                format!("{name}: pick a high or a low of the wave, or press and drag.{stop}")
            }
            (DrawingKind::SineLine, true) => {
                format!("{name}: pick the next turn the other way.{magnet}")
            }
            (DrawingKind::PriceRange, false) => {
                format!("{name}: pick the first price, or press and drag.{stop}")
            }
            (DrawingKind::PriceRange, true) => format!("{name}: pick the second price.{magnet}"),
            (DrawingKind::DateRange, false) => {
                format!("{name}: pick the first bar, or press and drag.{stop}")
            }
            (DrawingKind::DateRange, true) => format!("{name}: pick the last bar."),
            (DrawingKind::ArrowMarker, false) => {
                format!("{name}: pick the point where it starts, or press and drag.{stop}")
            }
            (DrawingKind::ArrowMarker, true) => {
                format!("{name}: pick the point it shows at.{level}{magnet}")
            }
            (DrawingKind::ArrowUp | DrawingKind::ArrowDown, _) => {
                format!("{name}: pick the point it shows at.{magnet}{stop}")
            }
            (DrawingKind::Note | DrawingKind::Pin, _) => {
                let when = if keys {
                    "while the pointer is on the mark"
                } else {
                    "when you tap the mark"
                };
                format!("{name}: pick the place. Then type the text. It shows {when}.{stop}")
            }
            (DrawingKind::Callout, false) => {
                format!("{name}: pick the point it is about, or press and drag.{stop}")
            }
            (DrawingKind::Callout, true) => {
                format!("{name}: pick the place for the text. Then type the text.")
            }
            (DrawingKind::PriceLabel, _) => {
                format!("{name}: pick a point. The label shows its price.{magnet}{stop}")
            }
            (DrawingKind::FlagMark, _) => {
                format!("{name}: pick the point the flag stands on.{magnet}{stop}")
            }
            (DrawingKind::Brush | DrawingKind::Highlighter, _) => format!(
                "{name}: press and draw. Lift to end the line. You can draw the next one right away.{stop}"
            ),
            (DrawingKind::Path | DrawingKind::Polyline, false) => {
                format!("{name}: pick the first point.{stop}")
            }
            (DrawingKind::Path | DrawingKind::Polyline, true) => {
                let ways = if keys {
                    "Click the last point again, or press Enter or Esc, to end it."
                } else {
                    "Tap the last point again to end it."
                };
                let close = if kind == DrawingKind::Polyline {
                    if keys {
                        " Click the first point to close the shape."
                    } else {
                        " Tap the first point to close the shape."
                    }
                } else {
                    ""
                };
                format!("{name}: pick the next point. {ways}{close}{magnet}")
            }
            _ => String::new(),
        }
    }

    // ---- Drawing them ----

    /// The line or box that follows the pointer after the first point.
    fn drawing_preview(&self) -> Option<Drawing> {
        let kind = self.drawing_tool?;
        // A stroke of the brush is shown while it is drawn.
        if let Some(stroke) = &self.drawing_stroke {
            return Drawing::from_points(kind, stroke).map(|made| self.with_kept_look(made));
        }
        let first = self.drawing_start?;
        let (x, y) = self.pointer?;
        if !self.in_plot(x, y) {
            return None;
        }
        let mut placed = self.drawing_placed();
        if placed.len() >= 2 {
            // Two or more points are set: the drawing follows the pointer with its next point.
            let next = self.round_point(kind, &placed, self.anchor_at(x, y)?, x, y);
            placed.push(next);
            return Drawing::from_points(kind, &placed);
        }
        if kind.is_bent() {
            // A curve is shown with the bend it will get.
            return self.bent(kind, first, self.anchor_at(x, y)?);
        }
        if kind.points() >= 3 {
            // The first of many points is set: a plain line follows the pointer to the second.
            return Drawing::checked(
                DrawingKind::Trend,
                first,
                self.end_point(kind, first, x, y)?,
            );
        }
        Drawing::checked(kind, first, self.end_point(kind, first, x, y)?)
            .map(|made| made.with_stop_on_its_side(self.price_tick()))
    }

    pub(crate) fn draw_user_drawings(&self, scene: &mut Scene, hairline: f64) {
        if self.series.is_empty() {
            return;
        }
        for (index, drawing) in self.drawings.iter().enumerate() {
            if self.drawing_selected != Some(index) && self.drawing_shown(index) {
                self.draw_one(
                    scene,
                    drawing,
                    hairline,
                    false,
                    self.drawing_hover == Some(index),
                );
            }
        }
        // The selected drawing goes over all others, with its small squares.
        // So its prices and times on the scales are never covered.
        if let Some(drawing) = self.selected_drawing() {
            // A look that is being tried out is shown. It is not kept yet.
            let tried = self
                .drawing_look_try
                .as_ref()
                .filter(|(index, _)| Some(*index) == self.drawing_selected)
                .map(|(_, look)| look.on(drawing));
            let drawing = tried.as_ref().unwrap_or(drawing);
            self.draw_one(scene, drawing, hairline, true, true);
            for point in self.handles(drawing) {
                self.draw_handle(scene, point, hex(drawing.color));
            }
        }
        if let Some(preview) = self.drawing_preview() {
            self.draw_one(scene, &preview, hairline, false, false);
        }
        if self.drawing_tool.is_none() {
            return;
        }
        // While a drawing is placed, a square marks each point that is set.
        for placed in self.drawing_placed() {
            if let Some(point) = self.drawing_point(placed) {
                self.draw_handle(scene, point, hex(DRAWING_COLOR));
            }
        }
        // With the magnet on, a square shows where the next point will land.
        if self.magnet_now() {
            let landing = self
                .pointer
                .filter(|(x, y)| self.in_plot(*x, *y))
                .and_then(|(x, y)| self.anchor_at(x, y))
                .and_then(|anchor| self.drawing_point(anchor));
            if let Some(point) = landing {
                self.draw_handle(scene, point, hex(DRAWING_COLOR));
            }
        }
    }

    fn draw_one(&self, scene: &mut Scene, d: &Drawing, hairline: f64, selected: bool, lit: bool) {
        let s = self.view.scale;
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        // An alert that has told the user is drawn faint. It does not tell again.
        let color = if d.done {
            with_alpha(hex(d.color), 0.4)
        } else {
            hex(d.color)
        };
        let thick = (d.width as f64 * s).round().max(hairline);
        // A drawing under the pointer, and the selected one, get a soft glow.
        let line_in = |scene: &mut Scene, a: (f64, f64), b: (f64, f64), color: Color| {
            if lit {
                let g = GLOW * s;
                styled_segment(
                    scene,
                    (a.0 - g, a.1 - g),
                    (b.0 - g, b.1 - g),
                    thick + 2.0 * g,
                    with_alpha(color, 0.3),
                    0,
                    s,
                );
            }
            styled_segment(scene, a, b, thick, color, d.line_style, s);
        };
        let line = |scene: &mut Scene, a: (f64, f64), b: (f64, f64)| line_in(scene, a, b, color);
        let seen = |x: f64, y: f64| x >= 0.0 && x < w && y >= 0.0 && y < h;
        let on_y = |y: f64| y >= 0.0 && y < h;
        let price_text = |price: f64| format_price(price, self.decimals);
        // How wide a text is on the screen. The chart text has letters of one width.
        let text_w = |text: &str| text.chars().count() as f64 * LETTER_W * s;
        let named = d.show_labels && !d.label.is_empty();
        let y0 = self.price.y(d.first.price);
        let x0 = self.drawing_x(d.first.time);
        match d.kind {
            DrawingKind::Horizontal | DrawingKind::Alert => {
                if !on_y(y0) {
                    return;
                }
                line(scene, (0.0, y0), (w, y0));
                if d.show_labels {
                    scene.label(
                        LabelKind::DrawnPrice,
                        w,
                        y0,
                        price_text(d.first.price),
                        color,
                    );
                }
                if named {
                    // The name sits over the line, or under it at the very top of the chart.
                    let y = if y0 > 20.0 * s {
                        y0 - 10.0 * s
                    } else {
                        y0 + 11.0 * s
                    };
                    scene.label(LabelKind::Mark, 10.0 * s, y, d.label.clone(), color);
                }
            }
            DrawingKind::HorizontalRay => {
                // A level line that starts at its point and goes on to the right.
                let Some(x) = x0.filter(|x| *x < w) else {
                    return;
                };
                if !on_y(y0) {
                    return;
                }
                let from = x.max(0.0);
                line(scene, (from, y0), (w, y0));
                if d.show_labels {
                    scene.label(
                        LabelKind::DrawnPrice,
                        w,
                        y0,
                        price_text(d.first.price),
                        color,
                    );
                }
                if named {
                    let y = if y0 > 20.0 * s {
                        y0 - 10.0 * s
                    } else {
                        y0 + 11.0 * s
                    };
                    scene.label(LabelKind::Mark, from + 10.0 * s, y, d.label.clone(), color);
                }
            }
            DrawingKind::Vertical => {
                let Some(x) = x0.filter(|x| *x >= 0.0 && *x < w) else {
                    return;
                };
                line(scene, (x, 0.0), (x, h));
                if d.show_labels {
                    scene.label(
                        LabelKind::DrawnTime,
                        x,
                        self.view.time_axis_mid(),
                        self.written(d.first.time).full(),
                        color,
                    );
                }
                if named {
                    // The name runs along the line, from the bottom to the top.
                    scene.label_turned(
                        LabelKind::LineName,
                        x,
                        h * 0.5,
                        text_angle((x, h), (x, 0.0)),
                        d.label.clone(),
                        color,
                    );
                }
            }
            DrawingKind::Cross => {
                // A level line and an upright line through one point.
                let Some(x) = x0 else { return };
                let on_x = x >= 0.0 && x < w;
                if on_y(y0) {
                    line(scene, (0.0, y0), (w, y0));
                    if d.show_labels {
                        scene.label(
                            LabelKind::DrawnPrice,
                            w,
                            y0,
                            price_text(d.first.price),
                            color,
                        );
                    }
                }
                if on_x {
                    line(scene, (x, 0.0), (x, h));
                    if d.show_labels {
                        scene.label(
                            LabelKind::DrawnTime,
                            x,
                            self.view.time_axis_mid(),
                            self.written(d.first.time).full(),
                            color,
                        );
                    }
                }
                if named && on_x && on_y(y0) {
                    scene.label(
                        LabelKind::Mark,
                        x + 8.0 * s,
                        y0 - 10.0 * s,
                        d.label.clone(),
                        color,
                    );
                }
            }
            DrawingKind::Text => {
                // The text itself is the drawing. It starts a little right of its point.
                let Some(x) = x0 else { return };
                if !seen(x, y0) {
                    return;
                }
                if lit {
                    if let Some((left, top, right, bottom)) = self.note_box(d) {
                        scene.rect(
                            left,
                            top,
                            right - left,
                            bottom - top,
                            with_alpha(color, 0.18),
                        );
                    }
                }
                scene.label(
                    LabelKind::Mark,
                    x + NOTE_SHIFT * s,
                    y0,
                    d.note_text().to_string(),
                    color,
                );
            }
            DrawingKind::Rectangle | DrawingKind::Measure => {
                let (Some(x0), Some(x1)) = (x0, self.drawing_x(d.second.time)) else {
                    return;
                };
                let y1 = self.price.y(d.second.price);
                let (l, r, t, b) = (x0.min(x1), x0.max(x1), y0.min(y1), y0.max(y1));
                let (left, right, top, bottom) = (l.max(0.0), r.min(w), t.max(0.0), b.min(h));
                if right < left || bottom < top {
                    return;
                }
                scene.rect(
                    left,
                    top,
                    right - left,
                    bottom - top,
                    with_alpha(color, 0.20),
                );
                // Only the sides that are on the screen are drawn.
                if t >= 0.0 && t < h {
                    line(scene, (left, t), (right, t));
                }
                if b >= 0.0 && b < h {
                    line(scene, (left, b), (right, b));
                }
                if l >= 0.0 && l < w {
                    line(scene, (l, top), (l, bottom));
                }
                if r >= 0.0 && r < w {
                    line(scene, (r, top), (r, bottom));
                }
                if named && bottom - top >= 20.0 * s {
                    scene.label(
                        LabelKind::Mark,
                        left + 7.0 * s,
                        top + 11.0 * s,
                        d.label.clone(),
                        color,
                    );
                }
                if d.kind == DrawingKind::Measure && d.show_labels {
                    // How far the second point is from the first: in price,
                    // in percent, in bars and in time. Over the box if it
                    // goes up, under it if it goes down.
                    let text = self.measure_text(d);
                    let x = ((left + right) * 0.5 - text_w(&text) * 0.5)
                        .clamp(4.0 * s, (w - text_w(&text) - 4.0 * s).max(4.0 * s));
                    let over = d.second.price >= d.first.price;
                    let y = if over && top > 18.0 * s || !over && bottom > h - 18.0 * s {
                        top - 10.0 * s
                    } else {
                        bottom + 11.0 * s
                    };
                    scene.label(LabelKind::Mark, x, y, text, color);
                }
            }
            DrawingKind::Fib => {
                let Some((l, _, r, _)) = self.wide_box(d) else {
                    return;
                };
                let (left, right) = (l.max(0.0), r.min(w));
                if right <= left {
                    return;
                }
                // A soft fill between the levels, under everything else.
                for (x, y, wide, tall, tint) in self.level_bands(d) {
                    scene.rect(x, y, wide, tall, tint);
                }
                // The move itself, as a thin dotted line from its start to its end.
                if let (Some(a), Some(b)) =
                    (self.drawing_point(d.first), self.drawing_point(d.second))
                {
                    if let Some((from, to)) = clip_span(a, b, w, h, 0.0, 1.0) {
                        styled_segment(scene, from, to, hairline, with_alpha(color, 0.55), 2, s);
                    }
                }
                // One level line at each ratio. 0 is at the end of the move, 1 at its start.
                for ratio in d.level_list() {
                    let price = d.second.price + (d.first.price - d.second.price) * ratio;
                    let y = self.price.y(price).round();
                    if !on_y(y) {
                        continue;
                    }
                    let shade = self.level_shade(d, ratio);
                    line_in(scene, (left, y), (right, y), shade);
                    if d.show_labels {
                        scene.label(
                            LabelKind::Mark,
                            left + 5.0 * s,
                            y - 8.0 * s,
                            format!("{} ({})", ratio_text(ratio), price_text(price)),
                            shade,
                        );
                    }
                }
                if named {
                    let bottom = y0.max(self.price.y(d.second.price));
                    if on_y(bottom + 11.0 * s) {
                        scene.label(
                            LabelKind::Mark,
                            left + 5.0 * s,
                            bottom + 11.0 * s,
                            d.label.clone(),
                            color,
                        );
                    }
                }
            }
            DrawingKind::Position => {
                let Some((l, _, r, _)) = self.wide_box(d) else {
                    return;
                };
                let (left, right) = (l.max(0.0), r.min(w));
                if right <= left {
                    return;
                }
                let (entry, target, stop) = (d.first.price, d.second.price, d.third.price);
                let (target_y, stop_y) = (self.price.y(target), self.price.y(stop));
                // The reward is green and the risk is red, like a win and a loss.
                let zone = |scene: &mut Scene, to_y: f64, tint: Color| {
                    let (top, bottom) = (y0.min(to_y).max(0.0), y0.max(to_y).min(h));
                    if bottom > top {
                        scene.rect(
                            left,
                            top,
                            right - left,
                            bottom - top,
                            with_alpha(tint, 0.16),
                        );
                    }
                };
                zone(scene, target_y, self.theme.up);
                zone(scene, stop_y, self.theme.down);
                if on_y(target_y) {
                    styled_segment(
                        scene,
                        (left, target_y.round()),
                        (right, target_y.round()),
                        hairline,
                        self.theme.up,
                        0,
                        s,
                    );
                }
                if on_y(stop_y) {
                    styled_segment(
                        scene,
                        (left, stop_y.round()),
                        (right, stop_y.round()),
                        hairline,
                        self.theme.down,
                        0,
                        s,
                    );
                }
                if on_y(y0) {
                    line(scene, (left, y0.round()), (right, y0.round()));
                }
                if d.show_labels {
                    // Each text sits inside its own zone, next to its line.
                    let inside = |line_y: f64| {
                        if line_y < y0 {
                            line_y + 9.0 * s
                        } else {
                            line_y - 9.0 * s
                        }
                    };
                    let percent = |price: f64| {
                        (price - entry).abs() / entry.abs().max(f64::MIN_POSITIVE) * 100.0
                    };
                    let tall = |to_y: f64| (to_y - y0).abs() >= 20.0 * s;
                    if tall(target_y) && on_y(inside(target_y)) {
                        scene.label(
                            LabelKind::Mark,
                            left + 5.0 * s,
                            inside(target_y),
                            format!("Target {} ({:.2}%)", price_text(target), percent(target)),
                            self.theme.up,
                        );
                    }
                    if tall(stop_y) && on_y(inside(stop_y)) {
                        scene.label(
                            LabelKind::Mark,
                            left + 5.0 * s,
                            inside(stop_y),
                            format!("Stop {} ({:.2}%)", price_text(stop), percent(stop)),
                            self.theme.down,
                        );
                    }
                    // On the entry line: which way it goes, and the reward for one unit of risk.
                    let risk = (entry - stop).abs();
                    if risk > 0.0 && on_y(y0) {
                        let side = if target >= entry { "Long" } else { "Short" };
                        let text = format!(
                            "{side} {} · reward {:.2} for 1 risk",
                            price_text(entry),
                            (target - entry).abs() / risk
                        );
                        let x = (right - text_w(&text) - 5.0 * s).max(left + 5.0 * s);
                        let toward_target = if target_y < y0 {
                            y0 - 9.0 * s
                        } else {
                            y0 + 9.0 * s
                        };
                        if (target_y - y0).abs() >= 40.0 * s {
                            scene.label(LabelKind::Mark, x, toward_target, text, color);
                        }
                    }
                }
                if named && on_y(y0.max(target_y).max(stop_y) + 11.0 * s) {
                    scene.label(
                        LabelKind::Mark,
                        left + 5.0 * s,
                        y0.max(target_y).max(stop_y) + 11.0 * s,
                        d.label.clone(),
                        color,
                    );
                }
            }
            DrawingKind::FibExtension
            | DrawingKind::FibChannel
            | DrawingKind::FibTimeZone
            | DrawingKind::FibFan
            | DrawingKind::FibTime => {
                // A soft fill between the levels, under everything else.
                for (x, y, wide, tall, tint) in self.level_bands(d) {
                    scene.rect(x, y, wide, tall, tint);
                }
                // Thin dotted lines join the picked points. Then one line for each level.
                for (from, to) in self.helper_lines(d) {
                    styled_segment(scene, from, to, hairline, with_alpha(color, 0.55), 2, s);
                }
                for level in self.level_lines(d) {
                    line_in(scene, level.from, level.to, level.color);
                    if d.show_labels && !level.text.is_empty() && seen(level.at.0, level.at.1) {
                        scene.label(
                            LabelKind::Mark,
                            level.at.0,
                            level.at.1,
                            level.text,
                            level.color,
                        );
                    }
                }
                if named && seen(x0.unwrap_or(-1.0) + 8.0 * s, y0 + 12.0 * s) {
                    scene.label(
                        LabelKind::Mark,
                        x0.unwrap_or(0.0) + 8.0 * s,
                        y0 + 12.0 * s,
                        d.label.clone(),
                        color,
                    );
                }
            }
            DrawingKind::Trend | DrawingKind::Ray | DrawingKind::Extended => {
                let (Some(x0), Some(x1)) = (x0, self.drawing_x(d.second.time)) else {
                    return;
                };
                let y1 = self.price.y(d.second.price);
                let on_screen = self.line_on_screen(d.kind, (x0, y0), (x1, y1));
                if let Some((a, b)) = on_screen {
                    line(scene, a, b);
                }
                // The text at an end sits on the side where the line does not go.
                let beside = |y: f64, other: f64| {
                    if other < y {
                        y + 11.0 * s
                    } else {
                        y - 10.0 * s
                    }
                };
                // The selected line shows its prices on the price scale. They are not written twice.
                if d.show_labels && !selected && d.kind == DrawingKind::Trend {
                    // A level line has one price. It is written once, at the second end.
                    let level = price_text(d.first.price) == price_text(d.second.price);
                    for (x, y, other, anchor) in [(x0, y0, y1, d.first), (x1, y1, y0, d.second)]
                        .into_iter()
                        .skip(usize::from(level))
                    {
                        if seen(x, y) {
                            scene.label(
                                LabelKind::Mark,
                                x + 5.0 * s,
                                beside(y, other),
                                price_text(anchor.price),
                                color,
                            );
                        }
                    }
                }
                // The name is written along the line, tilted like the line.
                // It sits over the middle of the line. If that is off the
                // screen, over the middle of the part that is on it.
                if named {
                    let middle = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
                    let at = if seen(middle.0, middle.1) {
                        Some(middle)
                    } else {
                        on_screen.map(|(a, b)| ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5))
                    };
                    if let Some(at) = at {
                        scene.label_turned(
                            LabelKind::LineName,
                            at.0,
                            at.1,
                            text_angle((x0, y0), (x1, y1)),
                            d.label.clone(),
                            color,
                        );
                    }
                }
            }
            // The newer kinds: curves, Gann tools, patterns and waves. Their
            // lines, fills and texts are worked out in `shapes.rs`.
            _ => {
                let shape = self.shape(d);
                for (corners, tint) in &shape.fills {
                    fill_area(scene, corners, w, h, s, *tint);
                }
                for (points, half, tint) in &shape.bands {
                    // A wide line under the pointer, and the selected one, are a little stronger.
                    let tint = if lit {
                        [tint[0], tint[1], tint[2], (tint[3] * 1.5).min(1.0)]
                    } else {
                        *tint
                    };
                    fill_band(scene, points, *half, w, h, s, tint);
                }
                let g = GLOW * s;
                for stroke in &shape.strokes {
                    if stroke.helper {
                        styled_path(
                            scene,
                            &stroke.points,
                            hairline,
                            with_alpha(stroke.color, 0.55),
                            2,
                            s,
                            w,
                            h,
                        );
                        continue;
                    }
                    if lit {
                        let glow: Vec<(f64, f64)> =
                            stroke.points.iter().map(|p| (p.0 - g, p.1 - g)).collect();
                        styled_path(
                            scene,
                            &glow,
                            thick + 2.0 * g,
                            with_alpha(stroke.color, 0.3),
                            0,
                            s,
                            w,
                            h,
                        );
                    }
                    styled_path(
                        scene,
                        &stroke.points,
                        thick,
                        stroke.color,
                        if stroke.dashed { 1 } else { d.line_style },
                        s,
                        w,
                        h,
                    );
                }
                // A box with a text on it, like the box of a callout.
                for tag in &shape.tags {
                    self.draw_tag(scene, tag);
                }
                // The text of a note or a pin, over the mark. It is shown
                // under the pointer, and while the mark is selected.
                if lit {
                    if let Some(tag) = self.note_popup(d) {
                        self.draw_tag(scene, &Tag { color, ..tag });
                    }
                }
                if d.show_labels {
                    // A text that would run into one that is already there is left out.
                    let mut taken: Vec<(f64, f64, f64, f64)> = Vec::new();
                    for (x, y, text, tint) in shape.texts {
                        let room = (
                            x - 3.0 * s,
                            y - 7.0 * s,
                            x + text_w(&text) + 3.0 * s,
                            y + 7.0 * s,
                        );
                        let free = taken.iter().all(|other| {
                            room.2 <= other.0
                                || room.0 >= other.2
                                || room.3 <= other.1
                                || room.1 >= other.3
                        });
                        if seen(x, y) && free {
                            taken.push(room);
                            scene.label(LabelKind::Mark, x, y, text, tint);
                        }
                    }
                }
                // The name stands under the first point, clear of the text of that point.
                let lower = if d.kind.is_path() { 27.0 } else { 12.0 } * s;
                let first = self.shape_point(d, 0).or(shape
                    .strokes
                    .first()
                    .and_then(|stroke| stroke.points.first().copied()));
                // A drawing whose text is what it shows has no name. Some marks put their name where it fits them.
                let named = named
                    && !d.kind.has_text()
                    && !matches!(
                        d.kind,
                        DrawingKind::ArrowUp | DrawingKind::ArrowDown | DrawingKind::FlagMark
                    );
                if let Some(first) =
                    first.filter(|first| named && seen(first.0 + 8.0 * s, first.1 + lower))
                {
                    scene.label(
                        LabelKind::Mark,
                        first.0 + 8.0 * s,
                        first.1 + lower,
                        d.label.clone(),
                        color,
                    );
                }
            }
        }
        // A stroke has too many points to show a price and a time for each.
        // The older drawings with one point show their own price or time.
        if selected && !d.kind.freehand() && (!d.kind.one_point() || d.kind.has_shape()) {
            self.scale_tags(scene, d, color);
        }
    }

    /// The box with the text of a note or a pin. It sits over the mark, or
    /// under its point at the very top of the chart. `None` for another
    /// kind of drawing, and for a mark that is not on the screen.
    fn note_popup(&self, d: &Drawing) -> Option<Tag> {
        if !d.kind.pops_text() {
            return None;
        }
        let s = self.view.scale;
        let w = self.view.plot_w();
        let point = self
            .drawing_point(d.first)
            .filter(|point| self.in_plot(point.0, point.1))?;
        let wide = (d.note_text().chars().count() as f64 * LETTER_W + 2.0 * TAG_PAD) * s;
        let left = (point.0 - wide * 0.5).clamp(2.0 * s, (w - wide - 2.0 * s).max(2.0 * s));
        let top = if point.1 - 50.0 * s >= 0.0 {
            point.1 - 50.0 * s
        } else {
            point.1 + 8.0 * s
        };
        Some(Tag {
            left,
            top,
            right: left + wide,
            bottom: top + TAG_H * s,
            text: d.note_text().to_string(),
            color: hex(d.color),
        })
    }

    /// A box with a text on it. The platform writes the text dark or
    /// light, whichever can be read on the color of the box.
    fn draw_tag(&self, scene: &mut Scene, tag: &Tag) {
        let s = self.view.scale;
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        let (left, top, right, bottom) = (
            tag.left.max(0.0),
            tag.top.max(0.0),
            tag.right.min(w),
            tag.bottom.min(h),
        );
        if right <= left || bottom <= top {
            return;
        }
        scene.rect(left, top, right - left, bottom - top, tag.color);
        // The text is left out where a part of its box is cut off.
        if tag.left >= 0.0 && tag.right <= w && tag.top >= 0.0 && tag.bottom <= h {
            scene.label(
                LabelKind::BoxText,
                tag.left + TAG_PAD * s,
                (tag.top + tag.bottom) * 0.5,
                tag.text.clone(),
                tag.color,
            );
        }
    }

    /// What a measure box says: how far its second point is from its first.
    /// For example "+0.00123 (+0.11%) · 37 bars · 37m".
    pub(crate) fn measure_text(&self, d: &Drawing) -> String {
        format!("{} · {}", self.price_change_text(d), self.time_span_text(d))
    }

    /// How far the price of the second point is from the price of the
    /// first, also in percent. For example "+0.00123 (+0.11%)".
    pub(crate) fn price_change_text(&self, d: &Drawing) -> String {
        let change = d.second.price - d.first.price;
        let percent = change / d.first.price.abs().max(f64::MIN_POSITIVE) * 100.0;
        let sign = if change < 0.0 { "-" } else { "+" };
        format!(
            "{sign}{} ({percent:+.2}%)",
            format_price(change.abs(), self.decimals)
        )
    }

    /// How far the two points are apart in bars and in time. For example "37 bars · 37m".
    pub(crate) fn time_span_text(&self, d: &Drawing) -> String {
        let bars = match (
            self.drawing_index(d.first.time),
            self.drawing_index(d.second.time),
        ) {
            (Some(a), Some(b)) => (b - a).abs() as i64,
            _ => 0,
        };
        format!(
            "{bars} {} · {}",
            if bars == 1 { "bar" } else { "bars" },
            span_text((d.second.time - d.first.time).abs())
        )
    }

    /// The prices and times of the two ends of the selected drawing, in
    /// boxes on the two scales. The box of the second end is left out where
    /// it would cover the first. A position also shows its stop.
    fn scale_tags(&self, scene: &mut Scene, d: &Drawing, color: Color) {
        let s = self.view.scale;
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        let points = [d.first, d.second].map(|anchor| self.drawing_point(anchor));
        let on_x = |x: f64| x >= 0.0 && x < w;
        let on_y = |y: f64| y >= 0.0 && y < h;
        // A mark with one point has one time and one price.
        let ends = if d.kind.one_point() { 1 } else { 2 };
        for (i, anchor) in [d.first, d.second].into_iter().enumerate().take(ends) {
            let Some((x, y)) = points[i] else { continue };
            let first = points[0].filter(|_| i == 1);
            if on_x(x) && first.is_none_or(|p| !on_x(p.0) || (p.0 - x).abs() >= 130.0 * s) {
                scene.label(
                    LabelKind::DrawnTime,
                    x,
                    self.view.time_axis_mid(),
                    self.written(anchor.time).full(),
                    color,
                );
            }
            // A regression trend is set by two bars. Their prices mean nothing.
            if d.kind != DrawingKind::RegressionTrend
                && on_y(y)
                && first.is_none_or(|p| !on_y(p.1) || (p.1 - y).abs() >= 18.0 * s)
            {
                scene.label(
                    LabelKind::DrawnPrice,
                    w,
                    y,
                    format_price(anchor.price, self.decimals),
                    color,
                );
            }
        }
        if d.kind == DrawingKind::Position || (d.kind.points() == 3 && !d.kind.any_points()) {
            let y = self.price.y(d.third.price);
            if on_y(y) && points.iter().flatten().all(|p| (p.1 - y).abs() >= 18.0 * s) {
                scene.label(
                    LabelKind::DrawnPrice,
                    w,
                    y,
                    format_price(d.third.price, self.decimals),
                    color,
                );
            }
        }
    }

    /// Where the small squares of a selected drawing go. A line across the
    /// whole chart has one square in the middle.
    fn handles(&self, d: &Drawing) -> Vec<(f64, f64)> {
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        let a = self.drawing_point(d.first);
        let b = self.drawing_point(d.second);
        match d.kind {
            DrawingKind::Horizontal | DrawingKind::Alert => {
                vec![(w * 0.5, self.price.y(d.first.price))]
            }
            DrawingKind::Vertical => a.map(|point| (point.0, h * 0.5)).into_iter().collect(),
            DrawingKind::HorizontalRay | DrawingKind::Cross | DrawingKind::Text => {
                a.into_iter().collect()
            }
            DrawingKind::Trend | DrawingKind::Ray | DrawingKind::Extended | DrawingKind::Fib => {
                [a, b].into_iter().flatten().collect()
            }
            DrawingKind::Rectangle | DrawingKind::Measure => match (a, b) {
                (Some(a), Some(b)) => vec![a, b, (a.0, b.1), (b.0, a.1)],
                _ => Vec::new(),
            },
            DrawingKind::Position => match (a, b) {
                (Some(a), Some(b)) => vec![a, b, (b.0, self.price.y(d.third.price))],
                _ => Vec::new(),
            },
            DrawingKind::FibTimeZone | DrawingKind::FibFan => {
                [a, b].into_iter().flatten().collect()
            }
            DrawingKind::FibExtension | DrawingKind::FibChannel | DrawingKind::FibTime => {
                [a, b, self.drawing_point(d.third)]
                    .into_iter()
                    .flatten()
                    .collect()
            }
            // A stroke has no points to move. Two squares show where it starts and ends.
            kind if kind.freehand() => {
                let points = d.all_points();
                [points.first(), points.last()]
                    .into_iter()
                    .flatten()
                    .filter_map(|point| self.free_point(*point))
                    .collect()
            }
            // The newer kinds have one square for each of their points.
            _ => self.grips(d),
        }
    }

    /// A small square with a dark middle. It can be seen on a line of any color.
    fn draw_handle(&self, scene: &mut Scene, point: (f64, f64), color: Color) {
        if !self.in_plot(point.0, point.1) {
            return;
        }
        let s = self.view.scale;
        let size = (HANDLE * s).round();
        let edge = (1.5 * s).round().max(1.0);
        let (left, top) = (
            (point.0 - size / 2.0).round(),
            (point.1 - size / 2.0).round(),
        );
        scene.rect(left, top, size, size, color);
        scene.rect(
            left + edge,
            top + edge,
            size - 2.0 * edge,
            size - 2.0 * edge,
            self.theme.ground,
        );
    }
}

/// A Fibonacci ratio as it is written on its level: "0", "0.618", "1".
pub(crate) fn ratio_text(ratio: f64) -> String {
    if ratio == 0.0 || ratio == 1.0 {
        format!("{ratio:.0}")
    } else {
        format!("{ratio}")
    }
}

/// A stretch of time in short words: "45m", "3h 20m", "2d 5h".
fn span_text(ms: i64) -> String {
    let minutes = ms / 60_000;
    let (days, hours, rest) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
    match (days, hours, rest) {
        (0, 0, m) => format!("{m}m"),
        (0, h, 0) => format!("{h}h"),
        (0, h, m) => format!("{h}h {m}m"),
        (d, 0, _) => format!("{d}d"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

/// The angle of a line on the screen, for a text that is written along it.
/// The text is never upside down. It reads from left to right, and on a
/// line that stands upright from the bottom to the top.
fn text_angle(a: (f64, f64), b: (f64, f64)) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    let angle = (b.1 - a.1).atan2(b.0 - a.0);
    if angle >= FRAC_PI_2 {
        angle - PI
    } else if angle < -FRAC_PI_2 {
        angle + PI
    } else {
        angle
    }
}

fn distance_to_segment(point: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    if length == 0.0 {
        return (point.0 - a.0).hypot(point.1 - a.1);
    }
    let t = (((point.0 - a.0) * dx + (point.1 - a.1) * dy) / length).clamp(0.0, 1.0);
    (point.0 - (a.0 + t * dx)).hypot(point.1 - (a.1 + t * dy))
}

/// A line from `a` to `b`, built from rectangles. `style` 1 is dashed, 2 is dotted.
///
/// A level or upright solid line is one rectangle. Any other line is cut
/// into thin strips, one layout pixel each, along its longer direction. So a
/// slanted line is smooth, also when it is thick.
fn styled_segment(
    scene: &mut Scene,
    a: (f64, f64),
    b: (f64, f64),
    thickness: f64,
    color: Color,
    style: u8,
    scale: f64,
) {
    styled_piece(scene, a, b, thickness, color, style, scale, 0.0);
}

/// A line through many points, cut to the plot. A curve is drawn with this.
/// A dashed or dotted line keeps its beat from one piece to the next.
#[allow(clippy::too_many_arguments)]
fn styled_path(
    scene: &mut Scene,
    points: &[(f64, f64)],
    thickness: f64,
    color: Color,
    style: u8,
    scale: f64,
    w: f64,
    h: f64,
) {
    let mut done = 0.0;
    for pair in points.windows(2) {
        if let Some((from, to)) = clip_span(pair[0], pair[1], w, h, 0.0, 1.0) {
            let skipped = (from.0 - pair[0].0).hypot(from.1 - pair[0].1);
            styled_piece(
                scene,
                from,
                to,
                thickness,
                color,
                style,
                scale,
                (done + skipped) / scale.max(0.01),
            );
        }
        done += (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
    }
}

/// One straight piece of a line. `start` is how far along the whole line
/// the piece begins, in layout pixels. The dashes and dots are counted from there.
#[allow(clippy::too_many_arguments)]
fn styled_piece(
    scene: &mut Scene,
    a: (f64, f64),
    b: (f64, f64),
    thickness: f64,
    color: Color,
    style: u8,
    scale: f64,
    start: f64,
) {
    if style == 0 && (a.0 - b.0).abs() < 0.001 {
        scene.rect(a.0, a.1.min(b.1), thickness, (a.1 - b.1).abs(), color);
        return;
    }
    if style == 0 && (a.1 - b.1).abs() < 0.001 {
        scene.rect(a.0.min(b.0), a.1, (a.0 - b.0).abs(), thickness, color);
        return;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx.hypot(dy);
    let sideways = dx.abs() >= dy.abs();
    let longer = if sideways { dx.abs() } else { dy.abs() };
    let steps = (longer / scale.max(1.0)).ceil().max(1.0) as usize;
    let strip = longer / steps as f64;
    for i in 0..steps {
        let from = i as f64 / steps as f64;
        let middle = (i as f64 + 0.5) / steps as f64;
        let distance = start + middle * length / scale.max(0.01);
        let visible = match style {
            1 => distance % 10.0 < 6.0,
            2 => distance % 5.0 < 2.0,
            _ => true,
        };
        if !visible {
            continue;
        }
        if sideways {
            let x = if dx >= 0.0 {
                a.0 + longer * from
            } else {
                a.0 - longer * from - strip
            };
            scene.rect(x, a.1 + dy * middle, strip, thickness, color);
        } else {
            let y = if dy >= 0.0 {
                a.1 + longer * from
            } else {
                a.1 - longer * from - strip
            };
            scene.rect(a.0 + dx * middle, y, thickness, strip, color);
        }
    }
}

/// Cut a line down to the part inside the plot. A ray goes on past `b`.
fn clip_line(
    a: (f64, f64),
    b: (f64, f64),
    w: f64,
    h: f64,
    ray: bool,
) -> Option<((f64, f64), (f64, f64))> {
    clip_span(a, b, w, h, 0.0, if ray { f64::INFINITY } else { 1.0 })
}

/// Cut the line through `a` and `b` down to the part inside the plot.
/// `from` and `to` say how much of the line there is, counted in lengths of
/// `a` to `b`: 0 is at `a` and 1 is at `b`. So 0 to 1 is the piece between
/// the two points, 0 to infinity is a ray, and all of it is a line that goes
/// on past both points.
pub(crate) fn clip_span(
    a: (f64, f64),
    b: (f64, f64),
    w: f64,
    h: f64,
    from: f64,
    to: f64,
) -> Option<((f64, f64), (f64, f64))> {
    if ![a.0, a.1, b.0, b.1, w, h].iter().all(|v| v.is_finite()) {
        return None;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    if !dx.is_finite() || !dy.is_finite() {
        return None;
    }
    if dx == 0.0 && dy == 0.0 {
        return None;
    }
    let (mut lo, mut hi) = (from, to);
    for (p, q) in [(-dx, a.0), (dx, w - a.0), (-dy, a.1), (dy, h - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            lo = lo.max(t);
        } else {
            hi = hi.min(t);
        }
        if lo > hi {
            return None;
        }
    }
    Some((
        (a.0 + lo * dx, a.1 + lo * dy),
        (a.0 + hi * dx, a.1 + hi * dy),
    ))
}
