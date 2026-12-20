//! The scene: the list of things to draw for one frame.
//!
//! The chart engine fills a scene. The renderer draws the rectangles on the
//! graphics card. The text labels are drawn by the platform (in the browser,
//! the browser draws them), so text stays sharp.

use bytemuck::{Pod, Zeroable};

/// A color as red, green, blue and opacity, each from 0 to 1.
/// The values are the same as in a normal web color like `#7CC4FF`.
pub type Color = [f32; 4];

/// Make a color from a web color number, for example `hex(0x7CC4FF)`.
pub const fn hex(rgb: u32) -> Color {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        1.0,
    ]
}

/// The same color, with a new opacity.
pub const fn with_alpha(color: Color, alpha: f32) -> Color {
    [color[0], color[1], color[2], alpha]
}

/// Mix two colors. `amount` 0 gives `base`, 1 gives `over`. The result is solid.
///
/// The chart uses this instead of see-through colors, because graphics systems
/// do not all blend see-through colors the same way.
pub fn mix(base: Color, over: Color, amount: f32) -> Color {
    let t = amount.clamp(0.0, 1.0);
    [
        base[0] + (over[0] - base[0]) * t,
        base[1] + (over[1] - base[1]) * t,
        base[2] + (over[2] - base[2]) * t,
        1.0,
    ]
}

/// One filled rectangle, in real pixels. The point (0, 0) is the top left corner.
///
/// This struct is copied to the graphics card as it is, so its layout must not change
/// without changing the renderer too.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: Color,
}

/// What a text label is for. The platform picks the font, color and alignment from this.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LabelKind {
    /// A price next to a grid line. `x` is the right edge of the text, `y` is its middle.
    PriceAxis,
    /// A time under a grid line. `x` is the middle of the text, `y` is its middle.
    TimeAxis,
    /// The price at the crosshair, in a box on the price axis.
    CrosshairPrice,
    /// The time at the crosshair, in a box on the time axis.
    CrosshairTime,
    /// The newest price, in a colored box on the price axis.
    LastPrice,
    /// The price of something the user drew, in a box on the price axis.
    /// The box has the color the user picked for the drawing. The platform
    /// writes the text dark or light, whichever can be read on that color.
    DrawnPrice,
    /// The time of something the user drew, in a box on the time axis. The
    /// same rule for the text color.
    DrawnTime,
    /// The open, high, low and close of one bar. `x` and `y` are the top left corner.
    Legend,
    /// A short annotation. `x` is the
    /// left edge of the text, `y` is its middle. `color` is the text color.
    Mark,
    /// A text on a box that the engine drew, like the text of a callout.
    /// `x` is the left edge of the text, `y` is its middle. `color` is the
    /// color of the box under it. The platform writes the text dark or
    /// light, whichever can be read on that color.
    BoxText,
    /// The name of a line the user drew. It is written along the line, at
    /// the `angle` of the label. `x` and `y` are a point on the line. The
    /// middle of the text sits just over that point. `color` is the text color.
    LineName,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub kind: LabelKind,
    pub x: f32,
    pub y: f32,
    pub text: String,
    /// Box color for the kinds that have a box.
    pub color: Color,
    /// How far the text is turned, in radians. 0 is level. A positive
    /// number turns it the way the hands of a clock go. Only `LineName`
    /// uses it.
    pub angle: f32,
}

/// Numbers about the last frame, for the on-screen timer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    /// Raw bars loaded.
    pub bars_total: usize,
    /// Bars drawn in this frame, after joining.
    pub bars_drawn: usize,
    /// The level the bars were drawn from. 0 is raw data.
    pub level: usize,
}

/// Everything to draw for one frame.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub background: Color,
    pub rects: Vec<Rect>,
    pub labels: Vec<Label>,
    pub stats: Stats,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    /// Empty the scene but keep its memory, so the next frame does not need new memory.
    pub fn clear(&mut self) {
        self.rects.clear();
        self.labels.clear();
        self.stats = Stats::default();
    }

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Color) {
        if w > 0.0 && h > 0.0 {
            self.rects.push(Rect {
                x: x as f32,
                y: y as f32,
                w: w as f32,
                h: h as f32,
                color,
            });
        }
    }

    pub fn label(&mut self, kind: LabelKind, x: f64, y: f64, text: String, color: Color) {
        self.labels.push(Label {
            kind,
            x: x as f32,
            y: y as f32,
            text,
            color,
            angle: 0.0,
        });
    }

    /// A text that is turned by `angle` (see [`Label::angle`]).
    pub fn label_turned(
        &mut self,
        kind: LabelKind,
        x: f64,
        y: f64,
        angle: f64,
        text: String,
        color: Color,
    ) {
        self.labels.push(Label {
            kind,
            x: x as f32,
            y: y as f32,
            text,
            color,
            angle: angle as f32,
        });
    }

    /// A flat dashed line from `x0` to `x1`. Each dash is `dash` wide with `gap` between dashes.
    pub fn dashes(
        &mut self,
        x0: f64,
        x1: f64,
        y: f64,
        thickness: f64,
        dash: f64,
        gap: f64,
        color: Color,
    ) {
        if !(dash >= 1.0 && gap >= 0.0) {
            return;
        }
        let mut x = x0;
        while x < x1 {
            self.rect(x, y, dash.min(x1 - x), thickness, color);
            x += dash + gap;
        }
    }

    /// An upright dashed line from `y0` down to `y1`. Each dash is `dash`
    /// tall with `gap` between dashes. A short dash with a long gap gives a
    /// dotted line.
    pub fn dashes_down(
        &mut self,
        x: f64,
        y0: f64,
        y1: f64,
        thickness: f64,
        dash: f64,
        gap: f64,
        color: Color,
    ) {
        if !(dash >= 1.0 && gap >= 0.0) {
            return;
        }
        let mut y = y0;
        while y < y1 {
            self.rect(x, y, thickness, dash.min(y1 - y), color);
            y += dash + gap;
        }
    }
}

/// The colors of the chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub ground: Color,
    /// The dots of the grid lines. A dotted line has little ink, so this is
    /// brighter than a solid grid line would be.
    pub grid: Color,
    pub edge: Color,
    /// A rising candle.
    pub up: Color,
    /// A falling candle.
    pub down: Color,
    pub crosshair: Color,
    pub last_line: Color,
    pub accent: Color,
    pub plain: Color,
    /// A small mark that shows itself for a moment, so the user sees where
    /// it is. It is the amber of the notes on the page.
    pub notice: Color,
    /// Draw rising candles as an outline. Falling candles are always filled.
    /// This way the two can be told apart without relying on color.
    pub hollow_up: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            ground: hex(0x0B0A14),
            grid: hex(0x403B6E),
            edge: hex(0x272446),
            up: hex(0x32D28D),
            down: hex(0xF0485F),
            crosshair: hex(0x544D84),
            last_line: hex(0x443E70),
            accent: hex(0x7B6CF6),
            plain: hex(0xA9A5C8),
            notice: hex(0xE6A34A),
            hollow_up: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colors_are_read_correctly() {
        assert_eq!(hex(0xFF0000), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(hex(0x000000), [0.0, 0.0, 0.0, 1.0]);
        let c = hex(0x7CC4FF);
        assert!((c[0] - 124.0 / 255.0).abs() < 1e-6);
        assert!((c[1] - 196.0 / 255.0).abs() < 1e-6);
        assert_eq!(with_alpha(c, 0.3)[3], 0.3);
    }

    #[test]
    fn mixing_gives_a_solid_color_between_the_two() {
        let black = hex(0x000000);
        let white = hex(0xFFFFFF);
        assert_eq!(mix(black, white, 0.0), black);
        assert_eq!(mix(black, white, 1.0), white);
        assert_eq!(mix(black, white, 0.5), [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(mix(black, with_alpha(white, 0.1), 0.5)[3], 1.0);
    }

    #[test]
    fn a_rect_is_32_bytes() {
        // The renderer relies on this size.
        assert_eq!(core::mem::size_of::<Rect>(), 32);
    }

    #[test]
    fn a_dashed_line_stays_inside_its_ends() {
        let mut s = Scene::new();
        s.dashes(10.0, 100.0, 5.0, 1.0, 6.0, 4.0, hex(0xFFFFFF));
        assert_eq!(s.rects.len(), 9);
        assert_eq!(s.rects[0].x, 10.0);
        for r in &s.rects {
            assert!(r.x >= 10.0 && r.x + r.w <= 100.0, "{r:?}");
        }
        // A dash size that makes no sense draws nothing, and does not loop forever.
        s.dashes(0.0, 100.0, 5.0, 1.0, 0.0, 0.0, hex(0xFFFFFF));
        assert_eq!(s.rects.len(), 9);
    }

    #[test]
    fn empty_rects_are_skipped() {
        let mut s = Scene::new();
        s.rect(0.0, 0.0, 0.0, 5.0, hex(0xFFFFFF));
        s.rect(0.0, 0.0, 5.0, -1.0, hex(0xFFFFFF));
        s.rect(1.0, 2.0, 3.0, 4.0, hex(0xFFFFFF));
        assert_eq!(s.rects.len(), 1);
    }
}
