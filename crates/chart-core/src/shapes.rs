//! The newer drawings: curves, Gann tools, chart patterns, waves, channels,
//! pitchforks, shapes, lines drawn by hand, cycles, ranges, notes and marks.
//!
//! Each of them is worked out here as a "shape": lines, soft fills and
//! short texts, all in pixels of the screen. `drawings.rs` draws a shape and
//! tells if the pointer is on it. So a new tool of this kind needs one piece
//! of code here, and no more.
//!
//! The engine can only draw rectangles. A curve is made of many short
//! straight lines, short enough that the eye sees a curve.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::drawings::Anchor;
use crate::drawings::{
    Drawing, DrawingKind, GANN_FAN_LINES, GANN_SQUARE_FIELDS, LEAST_BOX_W, LETTER_W, clip_span,
    ratio_text,
};
use crate::scene::{Color, hex, with_alpha};
use crate::ticks::format_price;
use crate::{Chart, Scene};

/// The golden ratio. A fib spiral grows by this with each quarter turn.
const GOLDEN: f64 = 1.618_033_988_749_895;
/// How strong the soft fill of a pattern is. See `LEVEL_FILL` in `drawings.rs`.
const PATTERN_FILL: f32 = 0.05;
/// A curve bigger than this many pixels is not drawn. Numbers that big
/// stop being exact, and such a curve looks like a straight line anyway.
const BIGGEST: f64 = 1.0e6;
/// How strong the soft fill of a channel or a pitchfork is. See `LEVEL_FILL` in `drawings.rs`.
const CHANNEL_FILL: f32 = 0.04;
/// How strong the fill of a closed shape is, like a circle. The same as a box.
const SHAPE_FILL: f32 = 0.20;
/// How strong the color of the highlighter is.
const HIGHLIGHT: f32 = 0.3;
/// The colors of a pitchfork: its middle line, the lines halfway out, and the outer lines.
const PITCHFORK_COLORS: [u32; 3] = [0xF23645, 0x4CAF50, 0x2962FF];
/// The lines of a pitchfork beside its middle line, as parts of the way to
/// the outer points. Each comes with its place in `PITCHFORK_COLORS`.
pub const PITCHFORK_LEVELS: [(f64, usize); 2] = [(0.5, 1), (1.0, 2)];
/// The lines over and under a regression trend are this many standard
/// deviations away from it.
pub const REGRESSION_SPREADS: f64 = 2.0;
/// How strong the soft fill of a price range or a date range is.
const RANGE_FILL: f32 = 0.05;
/// The height of a box with a text on it, and the room left and right of
/// the text. In layout pixels.
pub(crate) const TAG_H: f64 = 20.0;
pub(crate) const TAG_PAD: f64 = 7.0;
/// The most lines of a cyclic lines drawing, and the most half circles of
/// a time cycles drawing, that are worked out for one picture.
const MOST_CYCLES: usize = 400;
/// The colors of the lines of a Gann fan, from the flattest to the steepest.
const GANN_FAN_COLORS: [u32; 9] = [
    0xFF9800, 0x089981, 0x4CAF50, 0x00BCD4, 0x2962FF, 0x9C27B0, 0xE91E63, 0xF23645, 0x787B86,
];

/// One line of a shape. It goes through all of its points, in order.
pub(crate) struct Stroke {
    pub points: Vec<(f64, f64)>,
    pub color: Color,
    /// True for a thin dotted line that only shows how the drawing was built.
    pub helper: bool,
    /// True for a line that is always dashed, like the middle line of a channel.
    pub dashed: bool,
}

/// A box with a text on it: the box of a callout or of a price label.
#[derive(Clone, Debug)]
pub(crate) struct Tag {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub text: String,
    /// The color of the box. The text is written dark or light on it.
    pub color: Color,
}

/// What a drawing looks like on the screen.
#[derive(Default)]
pub(crate) struct Shape {
    pub strokes: Vec<Stroke>,
    /// Areas with a soft fill: the corners of each, and its color.
    pub fills: Vec<(Vec<(f64, f64)>, Color)>,
    /// Short texts: the left edge, the middle in height, the text, the color.
    pub texts: Vec<(f64, f64, String, Color)>,
    /// Wide see-through lines: the points, half of the width, and the color.
    pub bands: Vec<(Vec<(f64, f64)>, f64, Color)>,
    /// Boxes with a text on them.
    pub tags: Vec<Tag>,
}

impl Shape {
    fn line(&mut self, a: (f64, f64), b: (f64, f64), color: Color) {
        self.strokes.push(Stroke {
            points: vec![a, b],
            color,
            helper: false,
            dashed: false,
        });
    }

    fn helper(&mut self, a: (f64, f64), b: (f64, f64), color: Color) {
        self.strokes.push(Stroke {
            points: vec![a, b],
            color,
            helper: true,
            dashed: false,
        });
    }

    fn dashed(&mut self, a: (f64, f64), b: (f64, f64), color: Color) {
        self.strokes.push(Stroke {
            points: vec![a, b],
            color,
            helper: false,
            dashed: true,
        });
    }

    fn path(&mut self, points: Vec<(f64, f64)>, color: Color) {
        if points.len() >= 2 {
            self.strokes.push(Stroke {
                points,
                color,
                helper: false,
                dashed: false,
            });
        }
    }

    /// A line around an area, with a soft fill inside.
    fn filled(&mut self, mut corners: Vec<(f64, f64)>, color: Color, strength: f32) {
        if corners.len() < 3 {
            return;
        }
        self.fills
            .push((corners.clone(), with_alpha(color, strength)));
        corners.push(corners[0]);
        self.path(corners, color);
    }

    /// The head of an arrow at `tip`, for a line that comes from `from`.
    /// `size` is its length.
    fn arrow_head(&mut self, from: (f64, f64), tip: (f64, f64), size: f64, color: Color) {
        let length = far(from, tip);
        if !(length > 0.0 && length.is_finite()) {
            return;
        }
        let size = size.min(length);
        let along = ((tip.0 - from.0) / length, (tip.1 - from.1) / length);
        let base = (tip.0 - along.0 * size, tip.1 - along.1 * size);
        let side = (-along.1 * size * 0.42, along.0 * size * 0.42);
        self.fills.push((
            vec![
                tip,
                (base.0 + side.0, base.1 + side.1),
                (base.0 - side.0, base.1 - side.1),
            ],
            color,
        ));
    }

    /// A text that starts at `x`.
    fn text(&mut self, x: f64, y: f64, text: impl Into<String>, color: Color) {
        self.texts.push((x, y, text.into(), color));
    }

    /// A text with its middle at `x`. `scale` is how many real pixels one layout pixel has.
    fn text_mid(&mut self, x: f64, y: f64, text: impl Into<String>, color: Color, scale: f64) {
        let text = text.into();
        let wide = text.chars().count() as f64 * LETTER_W * scale;
        self.texts.push((x - wide * 0.5, y, text, color));
    }

    /// True if the point is on a line of the shape, or inside one of its fills.
    pub(crate) fn touches(&self, point: (f64, f64), reach: f64) -> bool {
        let on_a_line = self.strokes.iter().any(|stroke| {
            stroke
                .points
                .windows(2)
                .any(|pair| distance_to(point, pair[0], pair[1]) <= reach)
        });
        let on_a_band = || {
            self.bands.iter().any(|(points, half, _)| {
                points
                    .windows(2)
                    .any(|pair| distance_to(point, pair[0], pair[1]) <= half + reach)
            })
        };
        let on_a_tag = || {
            self.tags.iter().any(|tag| {
                point.0 >= tag.left - reach
                    && point.0 <= tag.right + reach
                    && point.1 >= tag.top - reach
                    && point.1 <= tag.bottom + reach
            })
        };
        on_a_line
            || on_a_band()
            || on_a_tag()
            || self.fills.iter().any(|(corners, _)| inside(corners, point))
    }

    /// The room all lines of the shape take together: left, top, right, bottom.
    pub(crate) fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let lines = self
            .strokes
            .iter()
            .flat_map(|stroke| stroke.points.iter().copied());
        let filled = self
            .fills
            .iter()
            .flat_map(|(corners, _)| corners.iter().copied());
        let boxes = self
            .tags
            .iter()
            .flat_map(|tag| [(tag.left, tag.top), (tag.right, tag.bottom)]);
        let mut points = lines
            .chain(
                self.bands
                    .iter()
                    .flat_map(|(points, _, _)| points.iter().copied()),
            )
            .chain(filled)
            .chain(boxes);
        let first = points.next()?;
        Some(
            points.fold((first.0, first.1, first.0, first.1), |room, p| {
                (
                    room.0.min(p.0),
                    room.1.min(p.1),
                    room.2.max(p.0),
                    room.3.max(p.1),
                )
            }),
        )
    }
}

fn distance_to(point: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    if length == 0.0 {
        return (point.0 - a.0).hypot(point.1 - a.1);
    }
    let t = (((point.0 - a.0) * dx + (point.1 - a.1) * dy) / length).clamp(0.0, 1.0);
    (point.0 - (a.0 + t * dx)).hypot(point.1 - (a.1 + t * dy))
}

/// True if the point is inside the area with these corners.
fn inside(corners: &[(f64, f64)], point: (f64, f64)) -> bool {
    let mut is_inside = false;
    for i in 0..corners.len() {
        let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
        if (a.1 > point.1) != (b.1 > point.1)
            && point.0 < a.0 + (point.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
        {
            is_inside = !is_inside;
        }
    }
    is_inside
}

/// Fill an area with these corners, cut to the plot. It is built from one
/// thin rectangle for each row of layout pixels. `row` is the height of
/// such a row in real pixels.
pub(crate) fn fill_area(
    scene: &mut Scene,
    corners: &[(f64, f64)],
    w: f64,
    h: f64,
    row: f64,
    color: Color,
) {
    if corners.len() < 3 || !corners.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
        return;
    }
    let row = row.max(1.0);
    let top = corners
        .iter()
        .map(|p| p.1)
        .fold(f64::INFINITY, f64::min)
        .max(0.0);
    let bottom = corners
        .iter()
        .map(|p| p.1)
        .fold(f64::NEG_INFINITY, f64::max)
        .min(h);
    let mut y = (top / row).floor() * row;
    let mut crossings: Vec<f64> = Vec::new();
    while y < bottom {
        let middle = y + row * 0.5;
        crossings.clear();
        for i in 0..corners.len() {
            let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
            if (a.1 > middle) != (b.1 > middle) {
                crossings.push(a.0 + (middle - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        crossings.sort_by(f64::total_cmp);
        for pair in crossings.chunks_exact(2) {
            let (left, right) = (pair[0].max(0.0), pair[1].min(w));
            if right > left {
                scene.rect(left, y, right - left, row, color);
            }
        }
        y += row;
    }
}

/// Fill the room within `half` of a line through these points, cut to the
/// plot. This is how a wide line is drawn, like the one of the highlighter.
/// Each spot is filled once. So a see-through color has the same strength
/// all along the line, also where two pieces of the line meet.
///
/// Like `fill_area`, it is built from thin rectangles, one for each row of
/// layout pixels. `row` is the height of such a row in real pixels.
pub(crate) fn fill_band(
    scene: &mut Scene,
    points: &[(f64, f64)],
    half: f64,
    w: f64,
    h: f64,
    row: f64,
    color: Color,
) {
    if points.len() < 2
        || !(half > 0.0)
        || !points.iter().all(|p| p.0.is_finite() && p.1.is_finite())
    {
        return;
    }
    let row = row.max(1.0);
    let top = (points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) - half).max(0.0);
    let bottom = (points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max) + half).min(h);
    let mut y = (top / row).floor() * row;
    // The stretches of one row that the line covers: from, to.
    let mut covered: Vec<(f64, f64)> = Vec::new();
    while y < bottom {
        let middle = y + row * 0.5;
        covered.clear();
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if middle < a.1.min(b.1) - half || middle > a.1.max(b.1) + half {
                continue;
            }
            // Each piece has a round end at both of its points.
            for end in [a, b] {
                let off = middle - end.1;
                if off.abs() <= half {
                    let reach = (half * half - off * off).sqrt();
                    covered.push((end.0 - reach, end.0 + reach));
                }
            }
            // Between them it is a box that leans like the piece.
            let length = far(a, b);
            if length > 0.0 {
                let side = (-(b.1 - a.1) / length * half, (b.0 - a.0) / length * half);
                let corners = [
                    (a.0 + side.0, a.1 + side.1),
                    (b.0 + side.0, b.1 + side.1),
                    (b.0 - side.0, b.1 - side.1),
                    (a.0 - side.0, a.1 - side.1),
                ];
                let (mut from, mut to) = (f64::INFINITY, f64::NEG_INFINITY);
                for i in 0..4 {
                    let (p, q) = (corners[i], corners[(i + 1) % 4]);
                    if (p.1 > middle) != (q.1 > middle) {
                        let x = p.0 + (middle - p.1) / (q.1 - p.1) * (q.0 - p.0);
                        from = from.min(x);
                        to = to.max(x);
                    }
                }
                if to > from {
                    covered.push((from, to));
                }
            }
        }
        covered.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Stretches that touch become one, so no spot is filled twice.
        let mut open: Option<(f64, f64)> = None;
        for stretch in covered
            .iter()
            .copied()
            .chain([(f64::INFINITY, f64::INFINITY)])
        {
            match open {
                Some((from, to)) if stretch.0 <= to => open = Some((from, to.max(stretch.1))),
                Some((from, to)) => {
                    let (left, right) = (from.max(0.0), to.min(w));
                    if right > left {
                        scene.rect(left, y, right - left, row, color);
                    }
                    open = Some(stretch);
                }
                None => open = Some(stretch),
            }
        }
        y += row;
    }
}

/// The points of an ellipse that may lean, or of a part of it. `along`
/// goes from the middle to one end. `across` goes from the middle to the
/// side. Angle 0 is at the end of `along`, a quarter turn is at the end of `across`.
fn leaning_arc(
    center: (f64, f64),
    along: (f64, f64),
    across: (f64, f64),
    from: f64,
    to: f64,
) -> Vec<(f64, f64)> {
    let biggest = along.0.hypot(along.1).max(across.0.hypot(across.1));
    if !(biggest.is_finite() && biggest > 0.0 && biggest < BIGGEST) {
        return Vec::new();
    }
    // A number of steps that four goes into. So the ends of the ellipse
    // and its widest spots are points of the line.
    let steps = (((to - from).abs() * biggest.sqrt()).ceil() as usize)
        .clamp(8, 720)
        .div_ceil(4)
        * 4;
    (0..=steps)
        .map(|i| {
            let angle = from + (to - from) * i as f64 / steps as f64;
            (
                center.0 + along.0 * angle.cos() + across.0 * angle.sin(),
                center.1 + along.1 * angle.cos() + across.1 * angle.sin(),
            )
        })
        .collect()
}

/// A step of length 1 at a right angle to the line from `a` to `b`. `None`
/// if the two are on the same spot.
fn across(a: (f64, f64), b: (f64, f64)) -> Option<(f64, f64)> {
    let length = far(a, b);
    (length > 0.0 && length.is_finite()).then(|| (-(b.1 - a.1) / length, (b.0 - a.0) / length))
}

/// How far a point is off the line through `a` and `b`, counted along
/// `across(a, b)`. It is below zero on the other side of the line.
fn off_line(point: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    across(a, b).map_or(0.0, |side| {
        (point.0 - a.0) * side.0 + (point.1 - a.1) * side.1
    })
}

/// The point that sets the width of an ellipse, a leaning box or an arc,
/// as the user sees it: beside the middle of the line from `a` to `b`, as
/// far off that line as `point` is.
fn beside_middle(point: (f64, f64), a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let (middle, side, off) = (
        between(a, b, 0.5),
        across(a, b).unwrap_or((0.0, 0.0)),
        off_line(point, a, b),
    );
    (middle.0 + side.0 * off, middle.1 + side.1 * off)
}

/// How much higher or lower the second line of a channel is than its
/// first. The first line goes through `p[0]` and `p[1]`. The second goes
/// through `p[2]`.
fn channel_lift(p: &[(f64, f64)]) -> f64 {
    let on_line = if p[1].0 == p[0].0 {
        p[0].1
    } else {
        p[0].1 + (p[1].1 - p[0].1) * (p[2].0 - p[0].0) / (p[1].0 - p[0].0)
    };
    p[2].1 - on_line
}

/// The straight line that fits the closing prices of some bars best.
pub(crate) struct Fit {
    /// The number of the first bar, and the price of the line at that bar.
    pub from: f64,
    pub start: f64,
    /// How much the line rises from one bar to the next.
    pub slope: f64,
    /// How far the closing prices are from the line, as a standard deviation.
    pub spread: f64,
    /// How well the prices follow a straight line: Pearson's R. 1 is a
    /// perfect rise, -1 a perfect fall, 0 no direction at all.
    pub r: f64,
}

impl Fit {
    /// The price of the line at a bar number.
    pub fn at(&self, index: f64) -> f64 {
        self.start + self.slope * (index - self.from)
    }
}

/// The points of a part of a circle, or of a circle that is wider than it
/// is tall. Angles are counted from the right, and grow toward the bottom
/// of the screen. There are enough points for a smooth curve.
fn arc(center: (f64, f64), wide: f64, tall: f64, from: f64, to: f64) -> Vec<(f64, f64)> {
    let biggest = wide.abs().max(tall.abs());
    if !(biggest.is_finite() && biggest > 0.0 && biggest < BIGGEST) {
        return Vec::new();
    }
    let steps = (((to - from).abs() * biggest.sqrt()).ceil() as usize).clamp(8, 720);
    (0..=steps)
        .map(|i| {
            let angle = from + (to - from) * i as f64 / steps as f64;
            (center.0 + wide * angle.cos(), center.1 + tall * angle.sin())
        })
        .collect()
}

/// Places with the same gap between them: `start`, `start + step`,
/// `start + 2 * step` and so on. Only the ones from `low` to `high` are
/// given, and never more than `MOST_CYCLES`. They go on in the direction
/// of `step`. A step of less than one pixel gives only `start`.
fn repeats(start: f64, step: f64, low: f64, high: f64) -> Vec<f64> {
    if !(start.is_finite() && step.is_finite() && step.abs() >= 1.0) {
        return if start >= low && start <= high {
            vec![start]
        } else {
            Vec::new()
        };
    }
    // The first one that is not before `low` (or not after `high`, when they go to the left).
    let first = if step > 0.0 {
        ((low - start) / step).ceil().max(0.0)
    } else {
        ((high - start) / step).ceil().max(0.0)
    };
    (0..MOST_CYCLES)
        .map(|k| start + (first + k as f64) * step)
        .take_while(|x| *x >= low && *x <= high)
        .collect()
}

fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

fn between(a: (f64, f64), b: (f64, f64), part: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * part, a.1 + (b.1 - a.1) * part)
}

/// Where the line through `a` and `b` meets the line through `c` and `d`.
/// It is given as a part of the way from `a` to `b`: 0 is at `a`, 1 at `b`.
/// `None` for two lines that never meet.
fn meeting(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> Option<f64> {
    let (r, q) = ((b.0 - a.0, b.1 - a.1), (d.0 - c.0, d.1 - c.1));
    let cross = r.0 * q.1 - r.1 * q.0;
    (cross.abs() > 1e-9).then(|| ((c.0 - a.0) * q.1 - (c.1 - a.1) * q.0) / cross)
}

/// How big one move is next to another, like "0.618". Empty if the other move has no size.
fn compare(size: f64, of: f64) -> String {
    if of.abs() > 0.0 && size.is_finite() {
        format!("{:.3}", (size / of).abs())
    } else {
        String::new()
    }
}

/// The corner of a Gann square that stays a square on the screen. `a` is
/// its first corner. `b` is the point the user picked: it sets the width,
/// and if the square goes up or down.
pub(crate) fn square_corner(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let wide = (b.0 - a.0).abs();
    (b.0, if b.1 > a.1 { a.1 + wide } else { a.1 - wide })
}

impl Chart {
    /// Where point number `index` of a drawing is on the screen. This is
    /// where its small square sits, and where a press takes hold of it.
    pub(crate) fn shape_point(&self, d: &Drawing, index: usize) -> Option<(f64, f64)> {
        self.grips(d).get(index).copied()
    }

    /// All points of a drawing on the screen, in order. `None` if one of
    /// them is not loaded.
    pub(crate) fn screen_points(&self, d: &Drawing) -> Option<Vec<(f64, f64)>> {
        let free = d.kind.freehand();
        d.all_points()
            .iter()
            .map(|anchor| {
                if free {
                    self.free_point(*anchor)
                } else {
                    self.drawing_point(*anchor)
                }
            })
            .collect()
    }

    /// Where the small squares of a drawing sit, one for each point that
    /// can be moved alone. For most points that is the point itself. Some
    /// points only set a width or a price: their square sits where the
    /// user sees what it changes. A stroke drawn by hand has none.
    pub(crate) fn grips(&self, d: &Drawing) -> Vec<(f64, f64)> {
        if d.kind.freehand() {
            return Vec::new();
        }
        let Some(mut p) = self.screen_points(d) else {
            return Vec::new();
        };
        if p.len() < 2 {
            return p;
        }
        match d.kind {
            DrawingKind::GannSquareFixed => p[1] = square_corner(p[0], p[1]),
            // In the middle of the second line of the channel.
            DrawingKind::ParallelChannel if p.len() >= 3 => {
                let middle = between(p[0], p[1], 0.5);
                p[2] = (middle.0, middle.1 + channel_lift(&p));
            }
            // At the end of the second line.
            DrawingKind::FlatTopBottom | DrawingKind::DisjointChannel if p.len() >= 3 => {
                p[2] = (p[1].0, p[2].1)
            }
            DrawingKind::Ellipse | DrawingKind::RotatedRectangle | DrawingKind::Arc
                if p.len() >= 3 =>
            {
                p[2] = beside_middle(p[2], p[0], p[1])
            }
            // The half circles stand on one level line. The second point only sets their width.
            DrawingKind::TimeCycles => p[1].1 = p[0].1,
            // On the line, at the two bars that set it.
            DrawingKind::RegressionTrend => {
                if let (Some(fit), Some(first), Some(second)) = (
                    self.regression(d),
                    self.drawing_bar(d.first),
                    self.drawing_bar(d.second),
                ) {
                    p[0].1 = self.price.y(fit.at(first));
                    p[1].1 = self.price.y(fit.at(second));
                }
            }
            _ => {}
        }
        p
    }

    /// The number of the bar that a point of a drawing stands on.
    fn drawing_bar(&self, anchor: Anchor) -> Option<f64> {
        let x = self.drawing_point(anchor)?.0;
        Some(self.view.index_at(x).floor())
    }

    /// The straight line that fits the closing prices best, from the bar
    /// of the first point of a regression trend to the bar of its second.
    /// Bars that are not there yet do not count. `None` with fewer than
    /// two bars.
    pub(crate) fn regression(&self, d: &Drawing) -> Option<Fit> {
        let (a, b) = (self.drawing_bar(d.first)?, self.drawing_bar(d.second)?);
        let from = a.min(b).max(0.0) as usize;
        let to = (a.max(b) as usize).min(self.series.len().checked_sub(1)?);
        if to <= from {
            return None;
        }
        let count = (to - from + 1) as f64;
        let closes: Vec<f64> = (from..=to)
            .map(|index| self.series.bar(index).close)
            .collect();
        let (mid_bar, mid_price) = ((count - 1.0) * 0.5, closes.iter().sum::<f64>() / count);
        let (mut bars, mut prices, mut both) = (0.0, 0.0, 0.0);
        for (bar, close) in closes.iter().enumerate() {
            let (x, y) = (bar as f64 - mid_bar, close - mid_price);
            bars += x * x;
            prices += y * y;
            both += x * y;
        }
        let slope = both / bars;
        let start = mid_price - slope * mid_bar;
        let off: f64 = closes
            .iter()
            .enumerate()
            .map(|(bar, close)| (close - (start + slope * bar as f64)).powi(2))
            .sum();
        let fit = Fit {
            from: from as f64,
            start,
            slope,
            spread: (off / (count - 1.0)).sqrt(),
            r: if prices > 0.0 {
                both / (bars * prices).sqrt()
            } else {
                0.0
            },
        };
        (fit.start.is_finite() && fit.slope.is_finite() && fit.spread.is_finite()).then_some(fit)
    }

    /// The shape of a drawing of one of the newer kinds. It is empty if a
    /// point of the drawing is not loaded.
    pub(crate) fn shape(&self, d: &Drawing) -> Shape {
        let mut shape = Shape::default();
        let Some(p) = self.screen_points(d) else {
            return shape;
        };
        // A mark has one point. Every other drawing needs two at least.
        if p.is_empty() || (p.len() < 2 && !d.kind.one_point()) {
            return shape;
        }
        let s = self.view.scale;
        let (w, h) = (self.view.plot_w(), self.view.plot_h());
        let own = hex(d.color);
        let shade = |ratio: f64| self.level_shade(d, ratio);
        // A line from `from` through `through` that goes on to the edge of the plot.
        let ray = |from: (f64, f64), through: (f64, f64)| {
            clip_span(from, through, w, h, 0.0, f64::INFINITY)
        };
        match d.kind {
            DrawingKind::FibCircles => {
                let (middle, size) = (p[0], far(p[0], p[1]));
                shape.helper(p[0], p[1], own);
                for ratio in d.level_list() {
                    let color = shade(ratio);
                    shape.path(
                        arc(middle, size * ratio.abs(), size * ratio.abs(), 0.0, TAU),
                        color,
                    );
                    // The ratio is written over the circle, or under it where the top is off the screen.
                    let top = middle.1 - size * ratio - 9.0 * s;
                    let y = if top >= 0.0 {
                        top
                    } else {
                        middle.1 + size * ratio + 10.0 * s
                    };
                    shape.text_mid(middle.0, y, ratio_text(ratio), color, s);
                }
            }
            DrawingKind::FibArcs => {
                let (middle, size) = (p[0], far(p[0], p[1]));
                shape.helper(p[0], p[1], own);
                // The half on the side of the second point.
                let up = p[1].1 < p[0].1;
                let (from, to) = if up { (PI, TAU) } else { (0.0, PI) };
                let mut free_from = f64::NEG_INFINITY;
                for ratio in d.level_list() {
                    let color = shade(ratio);
                    shape.path(
                        arc(middle, size * ratio.abs(), size * ratio.abs(), from, to),
                        color,
                    );
                    // The ratio stands at the right end of its half circle.
                    // It is left out where it would run into the one before.
                    let text = ratio_text(ratio);
                    let x = middle.0 + size * ratio + 4.0 * s;
                    if x >= free_from {
                        free_from = x + (text.chars().count() as f64 * LETTER_W + 6.0) * s;
                        shape.text(x, middle.1 + if up { -9.0 } else { 9.0 } * s, text, color);
                    }
                }
            }
            DrawingKind::FibSpiral => {
                let (middle, size) = (p[0], far(p[0], p[1]));
                shape.helper(p[0], p[1], own);
                if size > 0.0 && size < BIGGEST {
                    let start = (p[1].1 - p[0].1).atan2(p[1].0 - p[0].0);
                    let most = 2.0 * w.hypot(h);
                    // It starts two turns before the second point, close to
                    // the middle, and goes on until it is far off the screen.
                    let mut turn = -2.0 * TAU;
                    let mut points = Vec::new();
                    while points.len() < 4000 {
                        let reach = size * GOLDEN.powf(turn / FRAC_PI_2);
                        points.push((
                            middle.0 + reach * (start + turn).cos(),
                            middle.1 + reach * (start + turn).sin(),
                        ));
                        if reach > most || turn > 4.0 * TAU {
                            break;
                        }
                        // Steps of about six pixels along the curve.
                        turn += (6.0 * s / reach.max(1.0)).clamp(0.01, 0.2);
                    }
                    shape.path(points, own);
                }
            }
            DrawingKind::FibWedge if p.len() >= 3 => {
                let (tip, size) = (p[0], far(p[0], p[1]));
                let first = (p[1].1 - tip.1).atan2(p[1].0 - tip.0);
                let second = (p[2].1 - tip.1).atan2(p[2].0 - tip.0);
                // The short way round from the first side to the second.
                let sweep = (second - first + PI).rem_euclid(TAU) - PI;
                let on_side = |angle: f64, reach: f64| {
                    (tip.0 + reach * angle.cos(), tip.1 + reach * angle.sin())
                };
                shape.line(tip, on_side(first, size), own);
                shape.line(tip, on_side(first + sweep, size), own);
                for ratio in d.level_list() {
                    let color = shade(ratio);
                    shape.path(
                        arc(
                            tip,
                            size * ratio.abs(),
                            size * ratio.abs(),
                            first,
                            first + sweep,
                        ),
                        color,
                    );
                    let at = on_side(first, size * ratio);
                    shape.text(at.0 + 5.0 * s, at.1 - 8.0 * s, ratio_text(ratio), color);
                }
            }
            DrawingKind::Pitchfan if p.len() >= 3 => {
                let (start, middle) = (p[0], between(p[1], p[2], 0.5));
                shape.helper(p[1], p[2], own);
                if let Some((from, to)) = ray(start, middle) {
                    shape.line(from, to, shade(0.0));
                }
                for ratio in d.level_list() {
                    let color = shade(ratio);
                    for end in [p[1], p[2]] {
                        let through = between(middle, end, ratio);
                        if let Some((from, to)) = ray(start, through) {
                            shape.line(from, to, color);
                        }
                        shape.text(
                            through.0 + 5.0 * s,
                            through.1 - 8.0 * s,
                            ratio_text(ratio),
                            color,
                        );
                    }
                }
            }
            DrawingKind::GannBox => {
                let (a, b) = (p[0], p[1]);
                let (left, top, bottom) = (a.0.min(b.0), a.1.min(b.1), a.1.max(b.1));
                for ratio in d.level_list() {
                    let color = shade(ratio);
                    let text = ratio_text(ratio);
                    let wide = text.chars().count() as f64 * LETTER_W * s;
                    // A level line at this part of the height. Its ratio
                    // stands left of the box, or inside where there is no room.
                    let y = a.1 + (b.1 - a.1) * ratio;
                    shape.line((a.0, y), (b.0, y), color);
                    let outside = left - wide - 5.0 * s;
                    shape.text(
                        if outside >= 0.0 {
                            outside
                        } else {
                            left + 5.0 * s
                        },
                        y,
                        text.clone(),
                        color,
                    );
                    // An upright line at this part of the width. Its ratio
                    // stands over the box, or under it at the top of the chart.
                    let x = a.0 + (b.0 - a.0) * ratio;
                    shape.line((x, a.1), (x, b.1), color);
                    shape.text_mid(
                        x,
                        if top - 9.0 * s >= 0.0 {
                            top - 9.0 * s
                        } else {
                            bottom + 10.0 * s
                        },
                        text,
                        color,
                        s,
                    );
                }
            }
            DrawingKind::GannSquare | DrawingKind::GannSquareFixed => {
                let a = p[0];
                let b = if d.kind == DrawingKind::GannSquareFixed {
                    square_corner(a, p[1])
                } else {
                    p[1]
                };
                let (wide, tall) = (b.0 - a.0, b.1 - a.1);
                let fields = GANN_SQUARE_FIELDS;
                let part = |k: usize| k as f64 / fields as f64;
                let grid = with_alpha(own, 0.5);
                for k in 0..=fields {
                    shape.line(
                        (a.0, a.1 + tall * part(k)),
                        (b.0, a.1 + tall * part(k)),
                        grid,
                    );
                    shape.line(
                        (a.0 + wide * part(k), a.1),
                        (a.0 + wide * part(k), b.1),
                        grid,
                    );
                }
                // Lines from the first corner to each mark on the two far
                // sides, and arcs around it through each mark of the near sides.
                for k in 1..fields {
                    shape.line(a, (b.0, a.1 + tall * part(k)), own);
                    shape.line(a, (a.0 + wide * part(k), b.1), own);
                }
                shape.line(a, b, own);
                for k in 1..=fields {
                    shape.path(arc(a, wide * part(k), tall * part(k), 0.0, FRAC_PI_2), own);
                }
            }
            DrawingKind::GannFan => {
                let (a, b) = (p[0], p[1]);
                let (wide, tall) = (b.0 - a.0, b.1 - a.1);
                for (index, (price, time, name)) in GANN_FAN_LINES.into_iter().enumerate() {
                    let color = if d.level_colors {
                        hex(GANN_FAN_COLORS[index])
                    } else {
                        own
                    };
                    if let Some((from, to)) = ray(a, (a.0 + wide * time, a.1 + tall * price)) {
                        shape.line(from, to, color);
                    }
                    // The name stands where the line leaves the box between
                    // the two points. The steep lines leave it close to each
                    // other, so each of their names stands a little further
                    // along its line than the one before.
                    let at = if time >= price {
                        (b.0, a.1 + tall * price / time)
                    } else {
                        let further = (price - 1.0).min(4.0) * 15.0 * s * tall.signum();
                        let part = (tall + further) / (tall * price);
                        (a.0 + wide * time * part, b.1 + further)
                    };
                    if at.0.is_finite() && at.1.is_finite() {
                        shape.text(at.0 + 5.0 * s, at.1, name, color);
                    }
                }
            }
            kind if kind.is_path() => self.path_shape(d, &p, &mut shape),
            DrawingKind::ParallelChannel if p.len() >= 3 => {
                let lift = channel_lift(&p);
                let lifted = |point: (f64, f64), part: f64| (point.0, point.1 + lift * part);
                shape.fills.push((
                    vec![p[0], p[1], lifted(p[1], 1.0), lifted(p[0], 1.0)],
                    with_alpha(own, CHANNEL_FILL),
                ));
                shape.line(p[0], p[1], own);
                shape.line(lifted(p[0], 1.0), lifted(p[1], 1.0), own);
                shape.dashed(lifted(p[0], 0.5), lifted(p[1], 0.5), own);
            }
            DrawingKind::FlatTopBottom if p.len() >= 3 => {
                // The level line is over the same bars as the sloped one.
                let (from, to) = ((p[0].0, p[2].1), (p[1].0, p[2].1));
                shape
                    .fills
                    .push((vec![p[0], p[1], to, from], with_alpha(own, CHANNEL_FILL)));
                shape.line(p[0], p[1], own);
                shape.line(from, to, own);
            }
            DrawingKind::DisjointChannel if p.len() >= 3 => {
                // The second line ends at the third point. It falls as much
                // as the first one rises, like the first one in a mirror.
                let (from, to) = ((p[0].0, p[2].1 + (p[1].1 - p[0].1)), (p[1].0, p[2].1));
                shape
                    .fills
                    .push((vec![p[0], p[1], to, from], with_alpha(own, CHANNEL_FILL)));
                shape.line(p[0], p[1], own);
                shape.line(from, to, own);
            }
            DrawingKind::RegressionTrend => {
                let (Some(fit), Some(first), Some(second)) = (
                    self.regression(d),
                    self.drawing_bar(d.first),
                    self.drawing_bar(d.second),
                ) else {
                    return shape;
                };
                let (from, to) = (first.min(second), first.max(second));
                let wide = fit.spread * REGRESSION_SPREADS;
                // A point of a line that is `lift` higher than the line of best fit.
                let on = |index: f64, lift: f64| {
                    (
                        self.view.x_of(index + 0.5),
                        self.price.y(fit.at(index) + lift),
                    )
                };
                shape.fills.push((
                    vec![on(from, wide), on(to, wide), on(to, -wide), on(from, -wide)],
                    with_alpha(own, CHANNEL_FILL),
                ));
                shape.dashed(on(from, 0.0), on(to, 0.0), own);
                shape.line(on(from, wide), on(to, wide), own);
                shape.line(on(from, -wide), on(to, -wide), own);
                // How well the prices follow the line, under its left end.
                let low = on(from, wide).1.max(on(from, -wide).1);
                shape.text(
                    on(from, 0.0).0 + 5.0 * s,
                    low + 10.0 * s,
                    format!("R {:.2}", fit.r),
                    own,
                );
            }
            kind if kind.is_pitchfork() && p.len() >= 3 => {
                let middle = between(p[1], p[2], 0.5);
                // Where the lines come from, and the point they aim at.
                let start = match kind {
                    DrawingKind::Pitchfork => p[0],
                    DrawingKind::SchiffPitchfork => (p[0].0, (p[0].1 + p[1].1) * 0.5),
                    _ => between(p[0], p[1], 0.5),
                };
                let inside = kind == DrawingKind::InsidePitchfork;
                let aim = if inside { p[2] } else { middle };
                let way = (aim.0 - start.0, aim.1 - start.1);
                let tint = |index: usize| {
                    if d.level_colors {
                        hex(PITCHFORK_COLORS[index])
                    } else {
                        own
                    }
                };
                shape.helper(p[0], p[1], own);
                shape.helper(p[1], p[2], own);
                if !(way.0.hypot(way.1) > 0.0 && way.0.is_finite() && way.1.is_finite()) {
                    return shape;
                }
                // Each line beside the middle one is as long as the way
                // from the start to the point the lines aim at.
                let end_of = |from: (f64, f64)| (from.0 + way.0, from.1 + way.1);
                // A soft fill between each line and the one before it, under the lines.
                for (part, index) in PITCHFORK_LEVELS {
                    for end in [p[1], p[2]] {
                        let (from, before) =
                            (between(middle, end, part), between(middle, end, part - 0.5));
                        shape.fills.push((
                            vec![before, from, end_of(from), end_of(before)],
                            with_alpha(tint(index), CHANNEL_FILL),
                        ));
                    }
                }
                if inside {
                    // The line from the start ends at the third point. An
                    // outer line goes on from there. The middle line starts
                    // in the middle of the far line, like the others.
                    shape.line(start, p[2], tint(0));
                    shape.line(middle, end_of(middle), tint(0));
                } else {
                    // The middle line goes on past the far line, as far as the others.
                    shape.line(start, end_of(middle), tint(0));
                }
                for (part, index) in PITCHFORK_LEVELS {
                    for end in [p[1], p[2]] {
                        let from = between(middle, end, part);
                        shape.line(from, end_of(from), tint(index));
                    }
                }
            }
            DrawingKind::Brush => shape.path(p, own),
            DrawingKind::Highlighter => shape.bands.push((
                p,
                (7.0 + 3.0 * d.width as f64) * s,
                with_alpha(own, HIGHLIGHT),
            )),
            DrawingKind::Arrow => {
                shape.line(p[0], p[1], own);
                shape.arrow_head(p[0], p[1], (9.0 + 2.0 * d.width as f64) * s, own);
            }
            DrawingKind::Path => {
                let last = p.len() - 1;
                shape.arrow_head(p[last - 1], p[last], (9.0 + 2.0 * d.width as f64) * s, own);
                shape.path(p, own);
            }
            DrawingKind::Polyline => {
                if d.closed {
                    shape.filled(p, own, SHAPE_FILL);
                } else {
                    // A shape that was left open is filled too, as far as it goes.
                    if p.len() >= 3 {
                        shape.fills.push((p.clone(), with_alpha(own, SHAPE_FILL)));
                    }
                    shape.path(p, own);
                }
            }
            DrawingKind::Circle => {
                let size = far(p[0], p[1]);
                shape.filled(arc(p[0], size, size, 0.0, TAU), own, SHAPE_FILL);
            }
            DrawingKind::TriangleShape if p.len() >= 3 => {
                shape.filled(vec![p[0], p[1], p[2]], own, SHAPE_FILL)
            }
            DrawingKind::Ellipse | DrawingKind::RotatedRectangle | DrawingKind::Arc
                if p.len() >= 3 =>
            {
                let Some(side) = across(p[0], p[1]) else {
                    return shape;
                };
                let middle = between(p[0], p[1], 0.5);
                let off = off_line(p[2], p[0], p[1]);
                let (along, wide) = (
                    (p[1].0 - middle.0, p[1].1 - middle.1),
                    (side.0 * off, side.1 * off),
                );
                match d.kind {
                    DrawingKind::Ellipse => {
                        shape.filled(leaning_arc(middle, along, wide, 0.0, TAU), own, SHAPE_FILL)
                    }
                    DrawingKind::RotatedRectangle => {
                        let corner = |end: (f64, f64), sign: f64| {
                            (end.0 + wide.0 * sign, end.1 + wide.1 * sign)
                        };
                        shape.filled(
                            vec![
                                corner(p[0], 1.0),
                                corner(p[1], 1.0),
                                corner(p[1], -1.0),
                                corner(p[0], -1.0),
                            ],
                            own,
                            SHAPE_FILL,
                        );
                    }
                    _ => {
                        // Half of an ellipse, on the side of the third point.
                        // The straight line between its ends is not drawn.
                        let curve = leaning_arc(middle, along, wide, 0.0, PI);
                        if curve.len() >= 3 {
                            shape
                                .fills
                                .push((curve.clone(), with_alpha(own, SHAPE_FILL)));
                        }
                        shape.path(curve, own);
                    }
                }
            }
            DrawingKind::Curve if p.len() >= 3 => {
                // The curve goes through the third point, halfway along.
                // It bends toward a point twice as far off the straight line.
                let pull = (
                    2.0 * p[2].0 - (p[0].0 + p[1].0) * 0.5,
                    2.0 * p[2].1 - (p[0].1 + p[1].1) * 0.5,
                );
                let size = far(p[0], pull) + far(pull, p[1]);
                if size.is_finite() && size < BIGGEST {
                    // An even number of steps, so the third point is a point of the line.
                    let steps = ((size / (4.0 * s)).ceil() as usize)
                        .clamp(8, 400)
                        .div_ceil(2)
                        * 2;
                    let curve = (0..=steps)
                        .map(|i| {
                            let t = i as f64 / steps as f64;
                            let (a, b, c) = ((1.0 - t) * (1.0 - t), 2.0 * (1.0 - t) * t, t * t);
                            (
                                a * p[0].0 + b * pull.0 + c * p[1].0,
                                a * p[0].1 + b * pull.1 + c * p[1].1,
                            )
                        })
                        .collect();
                    shape.path(curve, own);
                }
            }
            DrawingKind::DoubleCurve if p.len() >= 4 => {
                // One smooth line from the first end to the second. It goes
                // through the third point a third of the way along, and
                // through the fourth at two thirds. The two points it bends
                // toward are worked out from that.
                let mix = |k: f64, a: (f64, f64), l: f64, b: (f64, f64), m: f64, c: (f64, f64)| {
                    (k * a.0 + l * b.0 + m * c.0, k * a.1 + l * b.1 + m * c.1)
                };
                let one = mix(27.0, p[2], -8.0, p[0], -1.0, p[1]);
                let two = mix(27.0, p[3], -1.0, p[0], -8.0, p[1]);
                let pull_a = ((2.0 * one.0 - two.0) / 18.0, (2.0 * one.1 - two.1) / 18.0);
                let pull_b = ((2.0 * two.0 - one.0) / 18.0, (2.0 * two.1 - one.1) / 18.0);
                let size = far(p[0], pull_a) + far(pull_a, pull_b) + far(pull_b, p[1]);
                if size.is_finite() && size < BIGGEST {
                    // A number of steps that three goes into, so both points are points of the line.
                    let steps = ((size / (4.0 * s)).ceil() as usize)
                        .clamp(12, 600)
                        .div_ceil(3)
                        * 3;
                    let curve = (0..=steps)
                        .map(|i| {
                            let t = i as f64 / steps as f64;
                            let u = 1.0 - t;
                            let (a, b, c, e) =
                                (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                            (
                                a * p[0].0 + b * pull_a.0 + c * pull_b.0 + e * p[1].0,
                                a * p[0].1 + b * pull_a.1 + c * pull_b.1 + e * p[1].1,
                            )
                        })
                        .collect();
                    shape.path(curve, own);
                }
            }
            DrawingKind::InfoLine => {
                shape.line(p[0], p[1], own);
                // How far the ends are apart, and the angle of the line on
                // the screen. A line that rises to the right has an angle over 0.
                let angle = (p[0].1 - p[1].1).atan2(p[1].0 - p[0].0).to_degrees();
                let middle = between(p[0], p[1], 0.5);
                shape.text(
                    middle.0 + 8.0 * s,
                    middle.1 - 12.0 * s,
                    format!("{} · {angle:.1}°", self.measure_text(d)),
                    own,
                );
            }
            DrawingKind::TrendAngle => {
                shape.line(p[0], p[1], own);
                // A short level line from the first point, and an arc from
                // it to the line. The angle grows toward the bottom of the
                // screen here, so a line that rises has one under 0.
                let turn = (p[1].1 - p[0].1).atan2(p[1].0 - p[0].0);
                let reach = far(p[0], p[1]).min(46.0 * s);
                shape.helper(p[0], (p[0].0 + reach, p[0].1), own);
                shape.path(arc(p[0], reach * 0.6, reach * 0.6, 0.0, turn), own);
                shape.text(
                    p[0].0 + reach + 5.0 * s,
                    p[0].1 + if turn < 0.0 { -9.0 } else { 9.0 } * s,
                    format!("{:.1}°", -turn.to_degrees()),
                    own,
                );
            }
            DrawingKind::CyclicLines => {
                shape.helper(p[0], p[1], own);
                for x in repeats(p[0].0, p[1].0 - p[0].0, 0.0, w) {
                    shape.line((x, 0.0), (x, h), own);
                }
            }
            DrawingKind::TimeCycles => {
                // Half circles side by side over one level line. Each is as
                // wide as the gap between the two points.
                let (base, wide) = (p[0].1, p[1].0 - p[0].0);
                let half = wide.abs() * 0.5;
                if half >= 2.0 * s {
                    for start in repeats(p[0].0, wide, -wide.abs(), w + wide.abs()) {
                        let curve = arc((start + wide * 0.5, base), half, half, PI, TAU);
                        if curve.len() >= 3 {
                            shape
                                .fills
                                .push((curve.clone(), with_alpha(own, CHANNEL_FILL * 0.5)));
                        }
                        shape.path(curve, own);
                    }
                } else {
                    shape.line(p[0], (p[1].0, base), own);
                }
            }
            DrawingKind::SineLine => {
                // The wave turns at the first point and turns back at the
                // second. So the two are half a wave apart. It goes on from
                // the first point, in the direction of the second.
                let wide = p[1].0 - p[0].0;
                if wide.abs() >= 2.0 * s {
                    let (middle, high) = ((p[0].1 + p[1].1) * 0.5, (p[0].1 - p[1].1) * 0.5);
                    let step = 3.0 * s * wide.signum();
                    let mut x = if wide > 0.0 {
                        p[0].0.max(0.0)
                    } else {
                        p[0].0.min(w)
                    };
                    let mut wave = Vec::new();
                    while x >= -step.abs() && x <= w + step.abs() && wave.len() < 4000 {
                        wave.push((x, middle + high * (PI * (x - p[0].0) / wide).cos()));
                        x += step;
                    }
                    shape.path(wave, own);
                } else {
                    shape.line(p[0], p[1], own);
                }
            }
            DrawingKind::PriceRange => {
                // A level line at each of the two prices, an arrow from the
                // first to the second, and how far they are apart.
                let left = p[0].0.min(p[1].0);
                let right = if (p[0].0 - p[1].0).abs() < 1.0 {
                    left + LEAST_BOX_W * s
                } else {
                    p[0].0.max(p[1].0)
                };
                let middle = (left + right) * 0.5;
                shape.fills.push((
                    vec![
                        (left, p[0].1),
                        (right, p[0].1),
                        (right, p[1].1),
                        (left, p[1].1),
                    ],
                    with_alpha(own, RANGE_FILL),
                ));
                shape.line((left, p[0].1), (right, p[0].1), own);
                shape.line((left, p[1].1), (right, p[1].1), own);
                if (p[0].1 - p[1].1).abs() >= 1.0 {
                    shape.line((middle, p[0].1), (middle, p[1].1), own);
                    shape.arrow_head((middle, p[0].1), (middle, p[1].1), 9.0 * s, own);
                }
                // Over the box if the price goes up, under it if it goes down.
                let (top, bottom) = (p[0].1.min(p[1].1), p[0].1.max(p[1].1));
                let up = p[1].1 <= p[0].1;
                let y = if up && top > 18.0 * s || !up && bottom > h - 18.0 * s {
                    top - 10.0 * s
                } else {
                    bottom + 11.0 * s
                };
                shape.text_mid(middle, y, self.price_change_text(d), own, s);
            }
            DrawingKind::DateRange => {
                // An upright line at each of the two times, an arrow from
                // the first to the second, and how far they are apart.
                let (mut top, mut bottom) = (p[0].1.min(p[1].1), p[0].1.max(p[1].1));
                if bottom - top < 1.0 {
                    (top, bottom) = (top - 30.0 * s, bottom + 30.0 * s);
                }
                let middle = (top + bottom) * 0.5;
                shape.fills.push((
                    vec![
                        (p[0].0, top),
                        (p[1].0, top),
                        (p[1].0, bottom),
                        (p[0].0, bottom),
                    ],
                    with_alpha(own, RANGE_FILL),
                ));
                shape.line((p[0].0, top), (p[0].0, bottom), own);
                shape.line((p[1].0, top), (p[1].0, bottom), own);
                if (p[0].0 - p[1].0).abs() >= 1.0 {
                    shape.line((p[0].0, middle), (p[1].0, middle), own);
                    shape.arrow_head((p[0].0, middle), (p[1].0, middle), 9.0 * s, own);
                }
                let y = if top > 18.0 * s {
                    top - 10.0 * s
                } else {
                    bottom + 11.0 * s
                };
                shape.text_mid((p[0].0 + p[1].0) * 0.5, y, self.time_span_text(d), own, s);
            }
            DrawingKind::ArrowMarker => {
                // A wide arrow: thin at its start, with a head at its end.
                let length = far(p[0], p[1]);
                let Some(side) = across(p[0], p[1]) else {
                    return shape;
                };
                let thick = (2.5 + 1.5 * d.width as f64) * s;
                let head = (length * 0.5).min((14.0 + 4.0 * d.width as f64) * s);
                let neck = between(p[1], p[0], head / length);
                let at =
                    |from: (f64, f64), off: f64| (from.0 + side.0 * off, from.1 + side.1 * off);
                shape.fills.push((
                    vec![
                        at(p[0], -thick * 0.3),
                        at(neck, -thick),
                        at(neck, -thick * 2.4),
                        p[1],
                        at(neck, thick * 2.4),
                        at(neck, thick),
                        at(p[0], thick * 0.3),
                    ],
                    own,
                ));
            }
            DrawingKind::ArrowUp | DrawingKind::ArrowDown => {
                // The tip is on the point. An arrow that shows up stands
                // under its point, one that shows down stands over it.
                let (x, y) = p[0];
                let k = if d.kind == DrawingKind::ArrowUp {
                    s
                } else {
                    -s
                };
                shape.fills.push((
                    vec![
                        (x, y),
                        (x + 7.0 * s, y + 9.0 * k),
                        (x + 3.0 * s, y + 9.0 * k),
                        (x + 3.0 * s, y + 20.0 * k),
                        (x - 3.0 * s, y + 20.0 * k),
                        (x - 3.0 * s, y + 9.0 * k),
                        (x - 7.0 * s, y + 9.0 * k),
                    ],
                    own,
                ));
                if !d.label.is_empty() {
                    shape.text_mid(x, y + 30.0 * k, d.label.clone(), own, s);
                }
            }
            DrawingKind::FlagMark => {
                // A pole that stands on the point, with a small flag at its top.
                let (x, y) = p[0];
                shape.line((x, y), (x, y - 22.0 * s), own);
                shape.fills.push((
                    vec![
                        (x, y - 22.0 * s),
                        (x + 13.0 * s, y - 17.5 * s),
                        (x, y - 13.0 * s),
                    ],
                    own,
                ));
                if !d.label.is_empty() {
                    shape.text(x + 17.0 * s, y - 17.5 * s, d.label.clone(), own);
                }
            }
            DrawingKind::Note => {
                // A small sheet with two lines of writing. Its tip is on the point.
                let (x, y) = p[0];
                let ground = self.theme.ground;
                let sheet = |left: f64, top: f64, right: f64, bottom: f64| {
                    vec![
                        (x + left * s, y + top * s),
                        (x + right * s, y + top * s),
                        (x + right * s, y + bottom * s),
                        (x + left * s, y + bottom * s),
                    ]
                };
                shape.fills.push((sheet(-7.5, -22.0, 7.5, -7.0), own));
                shape.fills.push((
                    vec![
                        (x - 4.0 * s, y - 7.0 * s),
                        (x + 4.0 * s, y - 7.0 * s),
                        (x, y),
                    ],
                    own,
                ));
                shape.fills.push((sheet(-4.5, -18.5, 4.5, -16.5), ground));
                shape.fills.push((sheet(-4.5, -13.5, 2.0, -11.5), ground));
            }
            DrawingKind::Pin => {
                // A round head with a hole, and a tip that is on the point.
                let (x, y) = p[0];
                let head = (x, y - 15.0 * s);
                shape
                    .fills
                    .push((arc(head, 7.0 * s, 7.0 * s, 0.0, TAU), own));
                shape.fills.push((
                    vec![
                        (x - 5.6 * s, y - 10.8 * s),
                        (x + 5.6 * s, y - 10.8 * s),
                        (x, y),
                    ],
                    own,
                ));
                shape
                    .fills
                    .push((arc(head, 2.6 * s, 2.6 * s, 0.0, TAU), self.theme.ground));
            }
            DrawingKind::PriceLabel => {
                // A box with the price of the point, up and to the right of
                // it, and a small tip that reaches down to the point. At
                // the very top of the chart the box is under the point.
                let (x, y) = p[0];
                let text = format_price(d.first.price, self.decimals);
                let wide = (text.chars().count() as f64 * LETTER_W + 2.0 * TAG_PAD) * s;
                let k = if y - (9.0 + TAG_H) * s >= 0.0 { -s } else { s };
                let (near, far_side) = (y + 9.0 * k, y + (9.0 + TAG_H) * k);
                let left = x + 9.0 * s;
                shape.fills.push((
                    vec![(x, y), (left, near + 9.0 * k), (left + 9.0 * s, near)],
                    own,
                ));
                shape.tags.push(Tag {
                    left,
                    top: near.min(far_side),
                    right: left + wide,
                    bottom: near.max(far_side),
                    text,
                    color: own,
                });
            }
            DrawingKind::Callout => {
                // The text is in a box that starts at the second point. A
                // line goes from the first point to the box.
                let text = d.note_text().to_string();
                let wide = (text.chars().count() as f64 * LETTER_W + 2.0 * TAG_PAD) * s;
                let tag = Tag {
                    left: p[1].0,
                    top: p[1].1 - TAG_H * 0.5 * s,
                    right: p[1].0 + wide,
                    bottom: p[1].1 + TAG_H * 0.5 * s,
                    text,
                    color: own,
                };
                let end = (
                    p[0].0.clamp(tag.left, tag.right),
                    p[0].1.clamp(tag.top, tag.bottom),
                );
                if far(p[0], end) > 0.0 {
                    shape.line(p[0], end, own);
                }
                shape.tags.push(tag);
            }
            _ => {}
        }
        shape
    }

    /// The shape of a pattern or a wave: a path through its points, with a
    /// short text at each point. `p` holds the points on the screen. While
    /// the user still places the drawing, these are fewer than the kind has.
    fn path_shape(&self, d: &Drawing, p: &[(f64, f64)], shape: &mut Shape) {
        let s = self.view.scale;
        let own = hex(d.color);
        let fill = with_alpha(own, PATTERN_FILL);
        let anchors = d.all_points();
        let n = p.len();
        // How far two points are apart in price.
        let moved = |from: usize, to: usize| anchors[to].price - anchors[from].price;
        // A thin dotted line between two points, with a number in its middle.
        let compared = |shape: &mut Shape, from: usize, to: usize, text: String| {
            shape.helper(p[from], p[to], own);
            if !text.is_empty() {
                let middle = between(p[from], p[to], 0.5);
                shape.text_mid(middle.0, middle.1, text, own, s);
            }
        };
        match d.kind {
            DrawingKind::Xabcd | DrawingKind::Cypher => {
                let cypher = d.kind == DrawingKind::Cypher;
                if n >= 3 {
                    shape.fills.push((vec![p[0], p[1], p[2]], fill));
                    compared(shape, 0, 2, compare(moved(1, 2), moved(0, 1)));
                }
                if n >= 4 {
                    // A cypher counts point C from X. The other pattern counts it from B.
                    compared(
                        shape,
                        1,
                        3,
                        if cypher {
                            compare(moved(0, 3), moved(0, 1))
                        } else {
                            compare(moved(2, 3), moved(1, 2))
                        },
                    );
                }
                if n >= 5 {
                    shape.fills.push((vec![p[2], p[3], p[4]], fill));
                    compared(shape, 2, 4, compare(moved(3, 4), moved(2, 3)));
                    compared(
                        shape,
                        0,
                        4,
                        if cypher {
                            compare(moved(3, 4), moved(0, 3))
                        } else {
                            compare(moved(1, 4), moved(0, 1))
                        },
                    );
                }
            }
            DrawingKind::Abcd => {
                if n >= 3 {
                    compared(shape, 0, 2, compare(moved(1, 2), moved(0, 1)));
                }
                if n >= 4 {
                    compared(shape, 1, 3, compare(moved(2, 3), moved(1, 2)));
                }
            }
            DrawingKind::ThreeDrives => {
                // How far each drive goes, in lengths of the pullback before it.
                if n >= 4 {
                    compared(shape, 1, 3, compare(moved(2, 3), moved(1, 2)));
                }
                if n >= 6 {
                    compared(shape, 3, 5, compare(moved(4, 5), moved(3, 4)));
                }
            }
            DrawingKind::HeadShoulders if n >= 5 => {
                // The neckline goes through the two points between the
                // shoulders and the head. It ends where the first and the
                // last line of the pattern cross it.
                let (neck_a, neck_b) = (p[2], p[4]);
                let crossing = |from: (f64, f64), to: (f64, f64)| {
                    meeting(from, to, neck_a, neck_b)
                        .filter(|part| (0.0..=1.0).contains(part))
                        .map(|part| between(from, to, part))
                };
                let left = crossing(p[0], p[1]).unwrap_or(neck_a);
                shape.fills.push((vec![neck_a, p[3], neck_b], fill));
                shape.fills.push((vec![left, p[1], neck_a], fill));
                let mut right = neck_b;
                if n >= 7 {
                    right = crossing(p[5], p[6]).unwrap_or(neck_b);
                    shape.fills.push((vec![neck_b, p[5], right], fill));
                }
                shape.line(left, right, own);
            }
            DrawingKind::Triangle => {
                if n == 3 {
                    shape.line(p[0], p[2], own);
                }
                if n >= 4 {
                    // The two sides go through A and C, and through B and D.
                    // Where they run together, they are drawn up to the
                    // point where they meet.
                    let tip = meeting(p[0], p[2], p[1], p[3])
                        .filter(|part| *part > 1.0 && *part < 20.0)
                        .map(|part| between(p[0], p[2], part));
                    match tip {
                        Some(tip) => {
                            shape.fills.push((vec![p[0], p[1], tip], fill));
                            shape.line(p[0], tip, own);
                            shape.line(p[1], tip, own);
                        }
                        None => {
                            shape.fills.push((vec![p[0], p[1], p[3], p[2]], fill));
                            shape.line(p[0], p[2], own);
                            shape.line(p[1], p[3], own);
                        }
                    }
                }
            }
            _ => {}
        }
        shape.path(p.to_vec(), own);
        // The text of a point stands over a high point and under a low one.
        // These texts come first in the list: where two texts would run
        // into each other, the one of the point is the one that stays.
        let numbers = std::mem::take(&mut shape.texts);
        let marks = d.kind.point_marks();
        for (index, at) in p.iter().enumerate() {
            let Some(mark) = marks.get(index).filter(|mark| !mark.is_empty()) else {
                continue;
            };
            let next_to = if index > 0 { p[index - 1] } else { p[1] };
            let high = at.1 < next_to.1;
            shape.text_mid(
                at.0,
                at.1 + if high { -11.0 } else { 12.0 } * s,
                *mark,
                own,
                s,
            );
        }
        shape.texts.extend(numbers);
    }
}
