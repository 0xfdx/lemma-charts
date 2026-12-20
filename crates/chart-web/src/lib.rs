#![cfg(target_arch = "wasm32")]
use chart_core::{
    Bar, Chart, Color, LabelKind, Scene,
    drawings::{DrawingKind, TOOL_GROUPS},
};
use chart_render::SurfaceRenderer;
use wasm_bindgen::{JsCast, prelude::*};
mod drawings_file;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};
const TEXT_LIGHT: &str = "#F2F0FF";
const TEXT_DARK: &str = "#0B0A14";
const FONT_FAMILY: &str = "'JetBrains Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace";

/// Write a color the way the browser wants it.
fn css(color: Color) -> String {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "rgba({},{},{},{})",
        byte(color[0]),
        byte(color[1]),
        byte(color[2]),
        color[3]
    )
}

/// The text color that can be read on a box of this color: dark text on a
/// light box, light text on a dark box. The user picks the color of a
/// drawing, so it can be either.
fn text_on(color: Color) -> &'static str {
    let light = 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
    if light > 0.45 { TEXT_DARK } else { TEXT_LIGHT }
}
fn error(text: impl AsRef<str>) -> JsValue {
    JsValue::from_str(text.as_ref())
}

/// One chart on a web page.
#[wasm_bindgen]
pub struct CandleChart {
    chart: Chart,
    scene: Scene,
    renderer: SurfaceRenderer<'static>,
    text: CanvasRenderingContext2d,
    frames_drawn: u32,
}
#[wasm_bindgen]
impl CandleChart {
    /// Make a chart.
    ///
    /// `shapes_canvas` is the canvas the graphics card draws into. `text_canvas`
    /// is a second canvas that lies exactly on top of it, for the text. Both
    /// must already have their `width` and `height` set, in real pixels.
    ///
    /// With `force_webgl` the older WebGL2 path is used even if WebGPU works.
    pub async fn create(
        shapes_canvas: HtmlCanvasElement,
        text_canvas: HtmlCanvasElement,
        scale: f64,
        force_webgl: bool,
    ) -> Result<CandleChart, JsValue> {
        console_error_panic_hook::set_once();

        let (width, height) = (shapes_canvas.width().max(1), shapes_canvas.height().max(1));
        let mut options = wgpu::InstanceDescriptor::new_without_display_handle();
        if force_webgl {
            options.backends = wgpu::Backends::GL;
        }
        // This picks WebGPU when the browser has it, and WebGL2 when it does not.
        let instance = wgpu::util::new_instance_with_webgpu_detection(options).await;
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(shapes_canvas))
            .map_err(|e| error(format!("could not draw into the canvas: {e}")))?;
        let renderer = SurfaceRenderer::new(&instance, surface, width, height)
            .await
            .map_err(error)?;

        let text = text_canvas
            .get_context("2d")?
            .ok_or_else(|| error("the text canvas has no 2d drawing"))?
            .dyn_into::<CanvasRenderingContext2d>()
            .map_err(|_| error("the text canvas gave an unknown drawing type"))?;

        Ok(CandleChart {
            chart: Chart::new(width as f64, height as f64, scale.max(0.25)),
            scene: Scene::new(),
            renderer,
            text,
            frames_drawn: 0,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32, scale: f64) {
        self.renderer.resize(width, height);
        self.chart
            .resize(width.max(1) as f64, height.max(1) as f64, scale.max(0.25));
        // The canvas is cleared when its size changes, so it must be drawn again.
        self.chart.request_draw();
    }
    pub fn drawing_tools(&self) -> String {
        let groups: Vec<_> = TOOL_GROUPS
            .iter()
            .map(|group| {
                let tools: Vec<_> = group
                    .sections
                    .iter()
                    .flat_map(|section| section.tools.iter().map(move |kind| (section.name, kind)))
                    .map(|(section, kind)| {
                        let (code, shift, keys) = kind.shortcut().unwrap_or(("", false, ""));
                        serde_json::json!({"tool": kind.number(), "name": kind.name(), "about": kind.about(), "keys": keys, "code": code, "shift": shift, "section": section})
                    })
                    .collect();
                serde_json::json!({"name": group.name, "tools": tools})
            })
            .collect();
        serde_json::Value::Array(groups).to_string()
    }

    /// Pick a drawing tool. 0 is the normal pointer.
    pub fn drawing_tool(&mut self, tool: u8) {
        self.chart
            .set_drawing_tool(DrawingKind::from_number(tool as u64));
    }

    /// A click with a tool. 0: nothing happened. 1: the first point is set.
    /// 2: the drawing is made.
    pub fn drawing_click(&mut self, x: f64, y: f64) -> u8 {
        self.chart.drawing_click(x, y)
    }

    /// A press with the brush or the highlighter: a stroke starts here.
    /// False with another tool, or outside the plot.
    pub fn drawing_stroke_begin(&mut self, x: f64, y: f64) -> bool {
        self.chart.drawing_stroke_begin(x, y)
    }

    /// The pressed pointer moved: the stroke goes on to here.
    pub fn drawing_stroke_to(&mut self, x: f64, y: f64) {
        self.chart.drawing_stroke_to(x, y);
    }

    /// The press was lifted: the stroke becomes a drawing. With `cancel`
    /// it is dropped. True if a drawing was made.
    pub fn drawing_stroke_end(&mut self, cancel: bool) -> bool {
        self.chart.drawing_stroke_end(cancel)
    }

    /// End the path or the polyline that is being placed, with the points
    /// set so far. False if there is none, or if it has fewer than two points.
    pub fn drawing_finish(&mut self) -> bool {
        self.chart.drawing_finish()
    }

    /// Tell the engine which keys are held. `level` is Shift. `magnet` is
    /// Ctrl, or Cmd on a Mac.
    pub fn drawing_keys(&mut self, level: bool, magnet: bool) {
        self.chart.set_drawing_keys(level, magnet);
    }

    /// Switch the magnet on or off.
    pub fn drawing_magnet(&mut self, on: bool) {
        self.chart.set_drawing_magnet(on);
    }

    pub fn drawing_undo(&mut self) -> bool {
        self.chart.undo_drawing()
    }

    pub fn drawing_redo(&mut self) -> bool {
        self.chart.redo_drawing()
    }

    /// The pointer moved with nothing pressed. 0: no drawing there. 1: a
    /// drawing. 2: an end of a drawing. The page picks the cursor from this.
    pub fn drawing_hover(&mut self, x: f64, y: f64, touch: bool) -> u8 {
        self.chart.drawing_hover_at(x, y, touch)
    }

    /// A press. True if it took hold of a drawing. With `copy`, a copy of
    /// the drawing is moved and the first one stays.
    pub fn drawing_begin(&mut self, x: f64, y: f64, touch: bool, copy: bool) -> bool {
        self.chart.drawing_begin(x, y, touch, copy)
    }

    pub fn drawing_drag_to(&mut self, x: f64, y: f64) {
        self.chart.drawing_drag_to(x, y);
    }

    pub fn drawing_end(&mut self, cancel: bool) -> bool {
        self.chart.drawing_end(cancel)
    }

    pub fn drawing_remove_selected(&mut self) -> bool {
        self.chart.remove_selected_drawing()
    }

    pub fn drawing_deselect(&mut self) {
        self.chart.clear_drawing_selection();
    }
    pub fn frame(&mut self, time_ms: f64) -> bool {
        self.chart.tick(time_ms);
        if !self.chart.needs_draw() {
            return false;
        }
        self.chart.build(&mut self.scene);
        if !self.renderer.render(&self.scene) {
            // The card was not ready. Try again on the next screen refresh.
            self.chart.request_draw();
            return false;
        }
        self.draw_text();
        self.frames_drawn = self.frames_drawn.wrapping_add(1);
        true
    }

    /// Raw bars loaded.
    pub fn bars_total(&self) -> u32 {
        self.scene.stats.bars_total as u32
    }

    /// Bars drawn in the last frame, after joining thin bars together.
    pub fn bars_drawn(&self) -> u32 {
        self.scene.stats.bars_drawn as u32
    }

    /// Rectangles sent to the graphics card in the last frame.
    pub fn shapes(&self) -> u32 {
        self.scene.rects.len() as u32
    }

    /// How many frames were really drawn since the chart was made.
    pub fn frames_drawn(&self) -> u32 {
        self.frames_drawn
    }
    pub fn configure(
        &mut self,
        interval: f64,
        decimals: usize,
        limit: usize,
        auto: bool,
        reduced: bool,
    ) {
        self.chart.set_bar_length(interval as i64);
        self.chart.set_decimals(decimals);
        self.chart.set_most_bars(limit);
        self.chart.set_auto_scroll(auto);
        self.chart.set_less_motion(reduced);
    }
    pub fn theme(&mut self, colors: &[u32], hollow: bool) {
        if let [ground, grid, up, down, cross, plain] = colors {
            let mut t = self.chart.theme();
            [t.ground, t.grid, t.up, t.down, t.crosshair, t.plain] =
                [*ground, *grid, *up, *down, *cross, *plain].map(chart_core::scene::hex);
            t.hollow_up = hollow;
            self.chart.set_theme(t);
        }
    }
    pub fn write(&mut self, input: &[f64], mode: u8) -> Result<usize, JsValue> {
        if input.len() % 6 != 0 {
            return Err(error("Expected six values per candle"));
        }
        let mut bars = Vec::<Bar>::with_capacity(input.len() / 6);
        for v in input.chunks_exact(6) {
            let bar = Bar::checked(v[0], v[1], v[2], v[3], v[4], v[5])
                .ok_or_else(|| error("Invalid candle"))?;
            if v[0].fract() != 0.
                || v[0].abs() > 8.64e15
                || !v[5].is_finite()
                || v[5] < 0.
                || bar.high != v[2]
                || bar.low != v[3]
                || bars.last().is_some_and(|b| b.time >= bar.time)
            {
                return Err(error(
                    "Candles require increasing timestamps, consistent OHLC and nonnegative volume",
                ));
            }
            bars.push(bar);
        }
        match mode {
            0 => self.chart.set_bars(&bars),
            1 => return Ok(self.chart.prepend_bars(&bars)),
            2 if bars.len() == 1 => return Ok(self.chart.apply_bar(bars[0]) as usize),
            _ => return Err(error("Invalid operation")),
        }
        Ok(bars.len())
    }
    pub fn tick_price(&mut self, time: f64, value: f64, volume: f64) -> bool {
        self.chart.apply_tick(time as i64, value, volume)
    }
    pub fn reset(&mut self) {
        self.chart.reset_view()
    }
    pub fn pan(&mut self, dx: f64) {
        self.chart.pan(dx)
    }
    pub fn zoom(&mut self, f: f64, x: f64) {
        self.chart.zoom(f, x)
    }
    pub fn down(&mut self, x: f64, y: f64, t: f64, touch: bool) {
        self.chart.pointer_down(x, y, t, touch);
    }
    pub fn mov(&mut self, x: f64, y: f64) {
        self.chart.pointer_move(x, y)
    }
    pub fn drag(&mut self, x: f64, y: f64, t: f64) {
        self.chart.pointer_drag(x, y, t)
    }
    pub fn up(&mut self, t: f64) {
        self.chart.pointer_up(t)
    }
    pub fn leave(&mut self) {
        self.chart.pointer_leave()
    }
    pub fn cancel(&mut self) {
        self.chart.pointer_cancel()
    }
    pub fn pinch(&mut self) {
        self.chart.pinch_begin()
    }
    pub fn double_click(&mut self, x: f64, y: f64) {
        self.chart.double_click(x, y)
    }
    pub fn running(&self) -> bool {
        self.chart.needs_draw() || self.chart.is_sliding() || self.chart.mark_is_flashing()
    }
    pub fn active_tool(&self) -> u8 {
        self.chart
            .active_drawing_tool()
            .map_or(0, |k| k.number() as u8)
    }
    pub fn viewport(&self) -> Vec<f64> {
        let v = self.chart.view();
        let series = self.chart.series();
        let n = series.len();
        let at = |i: f64| {
            if n == 0 {
                f64::NAN
            } else {
                series.time((i.floor() as usize).min(n - 1)) as f64
            }
        };
        vec![
            v.plot_w(),
            v.plot_h(),
            at(v.left()),
            at(v.right.ceil() - 1.),
            n as f64,
            v.bar_width,
            v.right,
        ]
    }
    pub fn x(&self, t: f64) -> Option<f64> {
        self.chart.drawing_x(t as i64)
    }
    pub fn y(&self, p: f64) -> f64 {
        self.chart.price_scale().y(p)
    }
    pub fn price(&self, y: f64) -> f64 {
        self.chart.price_scale().price_at(y)
    }
    pub fn time(&self, x: f64) -> Option<f64> {
        let i = self.chart.view().index_at(x).floor();
        (i >= 0. && i < self.chart.series().len() as f64)
            .then(|| self.chart.series().time(i as usize) as f64)
    }
    pub fn add_indicator(&mut self, name: &str) -> Option<u32> {
        self.chart.add_indicator(name)
    }
    pub fn remove_indicator(&mut self, id: u32) -> bool {
        self.chart.remove_indicator(id)
    }
    pub fn indicators(&self) -> String {
        self.chart.indicators_json()
    }
    pub fn script(&mut self, name: &str, body: &str) -> Result<(), JsValue> {
        self.chart.set_script(name, body).map_err(error)
    }
    pub fn inputs(&mut self, id: u32, values: &[f64]) -> bool {
        self.chart.set_inputs(id, values)
    }
    pub fn drawings_json(&self) -> String {
        drawings_file::text(self.chart.drawings())
    }
    pub fn restore(&mut self, text: &str) -> bool {
        let Some(data) = drawings_file::parse(text) else {
            return false;
        };
        self.chart.set_drawings(data);
        true
    }
}
impl CandleChart {
    /// Draw the labels of the last scene with the browser's own text drawing.
    fn draw_text(&self) {
        let view = self.chart.view();
        let s = view.scale;
        let ctx = &self.text;
        ctx.clear_rect(0.0, 0.0, view.width, view.height);
        let axis_font = format!("{}px {FONT_FAMILY}", (11.0 * s).round());
        let legend_font = format!("{}px {FONT_FAMILY}", (12.0 * s).round());
        let half_box = (9.0 * s).round();
        let right_edge = view.width - 8.0 * s;

        ctx.set_text_baseline("middle");
        for label in &self.scene.labels {
            let (x, y) = (label.x as f64, label.y as f64);
            match label.kind {
                LabelKind::PriceAxis => {
                    ctx.set_font(&axis_font);
                    ctx.set_text_align("right");
                    ctx.set_fill_style_str(&css(self.chart.theme().plain));
                    let _ = ctx.fill_text(&label.text, x, y);
                }
                LabelKind::TimeAxis => {
                    ctx.set_font(&axis_font);
                    ctx.set_text_align("center");
                    ctx.set_fill_style_str(&css(self.chart.theme().plain));
                    let _ = ctx.fill_text(&label.text, x, y);
                }
                LabelKind::LastPrice | LabelKind::CrosshairPrice | LabelKind::DrawnPrice => {
                    // A filled box across the price axis, with the price inside.
                    ctx.set_fill_style_str(&css(label.color));
                    ctx.fill_rect(x, y - half_box, view.width - x, half_box * 2.0);
                    ctx.set_font(&axis_font);
                    ctx.set_text_align("right");
                    ctx.set_fill_style_str(match label.kind {
                        LabelKind::CrosshairPrice => TEXT_LIGHT,
                        LabelKind::DrawnPrice => text_on(label.color),
                        _ => TEXT_DARK,
                    });
                    let _ = ctx.fill_text(&label.text, right_edge, y);
                }
                LabelKind::CrosshairTime | LabelKind::DrawnTime => {
                    ctx.set_font(&axis_font);
                    let text_w = ctx
                        .measure_text(&label.text)
                        .map(|m| m.width())
                        .unwrap_or(0.0);
                    let box_w = text_w + 12.0 * s;
                    ctx.set_fill_style_str(&css(label.color));
                    ctx.fill_rect(
                        (x - box_w * 0.5).round(),
                        y - half_box,
                        box_w.round(),
                        half_box * 2.0,
                    );
                    ctx.set_text_align("center");
                    ctx.set_fill_style_str(if label.kind == LabelKind::DrawnTime {
                        text_on(label.color)
                    } else {
                        TEXT_LIGHT
                    });
                    let _ = ctx.fill_text(&label.text, x, y);
                }
                LabelKind::Mark => {
                    // An annotation, on a see-through
                    // box in the ground color, so it can be read over candles.
                    ctx.set_font(&axis_font);
                    ctx.set_text_align("left");
                    let text_w = ctx
                        .measure_text(&label.text)
                        .map(|m| m.width())
                        .unwrap_or(0.0);
                    let mut ground = self.chart.theme().ground;
                    ground[3] = 0.82;
                    ctx.set_fill_style_str(&css(ground));
                    ctx.fill_rect(x - 3.0 * s, y - 7.0 * s, text_w + 6.0 * s, 14.0 * s);
                    ctx.set_fill_style_str(&css(label.color));
                    let _ = ctx.fill_text(&label.text, x, y);
                }
                LabelKind::BoxText => {
                    // A text on a box that the engine drew. The text is dark
                    // on a light box and light on a dark one.
                    ctx.set_font(&axis_font);
                    ctx.set_text_align("left");
                    ctx.set_fill_style_str(text_on(label.color));
                    let _ = ctx.fill_text(&label.text, x, y);
                }
                LabelKind::LineName => {
                    // The name of a drawn line, written along the line.
                    // The page turns the paper, writes the text level, and
                    // turns it back. The text has its middle just over the
                    // point on the line, on a see-through box in the ground
                    // color, like the other small texts.
                    ctx.set_font(&axis_font);
                    ctx.set_text_align("center");
                    let text_w = ctx
                        .measure_text(&label.text)
                        .map(|m| m.width())
                        .unwrap_or(0.0);
                    let lift = 11.0 * s;
                    ctx.save();
                    // The name stays inside the plot. It never runs over the two scales.
                    ctx.begin_path();
                    ctx.rect(0.0, 0.0, view.plot_w(), view.plot_h());
                    ctx.clip();
                    let _ = ctx.translate(x, y);
                    let _ = ctx.rotate(label.angle as f64);
                    let mut ground = self.chart.theme().ground;
                    ground[3] = 0.82;
                    ctx.set_fill_style_str(&css(ground));
                    ctx.fill_rect(
                        -text_w * 0.5 - 3.0 * s,
                        -lift - 7.0 * s,
                        text_w + 6.0 * s,
                        14.0 * s,
                    );
                    ctx.set_fill_style_str(&css(label.color));
                    let _ = ctx.fill_text(&label.text, 0.0, -lift);
                    ctx.restore();
                }
                LabelKind::Legend => {
                    ctx.set_font(&legend_font);
                    ctx.set_text_align("left");
                    // A see-through box in the ground color keeps the text readable over candles.
                    let text_w = ctx
                        .measure_text(&label.text)
                        .map(|m| m.width())
                        .unwrap_or(0.0);
                    let mut ground = label.color;
                    ground[3] = 0.82;
                    ctx.set_fill_style_str(&css(ground));
                    ctx.fill_rect(x - 5.0 * s, y - 4.0 * s, text_w + 10.0 * s, 20.0 * s);
                    ctx.set_fill_style_str(&css(self.chart.theme().plain));
                    let _ = ctx.fill_text(&label.text, x, y + 6.0 * s);
                }
            }
        }
    }
}
