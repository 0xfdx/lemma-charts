//! Presses and drags: moving the chart, sliding on after a flick, stretching
//! the price scale.
//!
//! The platform only reports where the pointer is and what time it is. All
//! the decisions are made here, so they can be tested without a screen.
//!
//! Times are in milliseconds. They only need to count up; where they start
//! does not matter.

use crate::chart::Chart;
use crate::scroll::Mark;

/// What a press at some point on the chart takes hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grab {
    /// Nothing. The point is outside the chart.
    Nothing,
    /// The chart itself. Dragging moves it sideways.
    Chart,
    /// The price scale on the right. Dragging up or down stretches it.
    PriceScale,
    /// A marker of chart shift or of auto scroll. Dragging moves it sideways.
    Mark(Mark),
}

/// A flick slower than this does not make the chart slide. In layout pixels per millisecond.
const SLIDE_START_SPEED: f64 = 0.15;
/// A slide slower than this stops.
const SLIDE_STOP_SPEED: f64 = 0.02;
const SLIDE_TOP_SPEED: f64 = 8.0;
/// The slide loses about two thirds of its speed in this many milliseconds.
const SLIDE_FADE_MS: f64 = 325.0;
/// Only pointer positions this fresh count toward the flick speed.
const SPEED_WINDOW_MS: f64 = 100.0;
/// If the pointer rested this long before it was lifted, the chart does not slide.
const REST_MS: f64 = 60.0;
/// The longest step of time one `tick` moves the slide by. A page that was
/// in the background for a while must not make the chart jump.
const LONGEST_STEP_MS: f64 = 64.0;
/// Dragging this many layout pixels on the price scale stretches it about 2.7 times.
const STRETCH_DRAG_PX: f64 = 220.0;
/// The least and the most the price scale can be stretched.
pub const STRETCH_MIN: f64 = 0.05;
pub const STRETCH_MAX: f64 = 40.0;

/// The last few places the pointer was during a drag, to work out the flick speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Trail {
    /// Pairs of time and x position. The newest is last.
    points: [(f64, f64); 8],
    count: usize,
}

impl Trail {
    fn new(time: f64, x: f64) -> Self {
        let mut trail = Trail {
            points: [(0.0, 0.0); 8],
            count: 0,
        };
        trail.add(time, x);
        trail
    }

    fn add(&mut self, time: f64, x: f64) {
        if self.count == self.points.len() {
            self.points.copy_within(1.., 0);
            self.count -= 1;
        }
        self.points[self.count] = (time, x);
        self.count += 1;
    }

    /// Speed of the pointer when it is lifted at time `now`, in pixels per
    /// millisecond. 0 when the pointer rested before it was lifted.
    fn speed(&self, now: f64) -> f64 {
        let (latest_time, latest_x) = self.points[self.count - 1];
        if !(now - latest_time <= REST_MS) {
            return 0.0;
        }
        // The oldest point that is still fresh.
        let Some(&(time, x)) = self.points[..self.count]
            .iter()
            .find(|(t, _)| latest_time - t <= SPEED_WINDOW_MS)
        else {
            return 0.0;
        };
        let passed = latest_time - time;
        if passed >= 1.0 {
            (latest_x - x) / passed
        } else {
            0.0
        }
    }
}

/// What the pressed pointer is dragging.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Drag {
    /// The chart. `x` is where the pointer was last.
    Pan { x: f64, trail: Trail },
    /// The price scale. `y` is where the pointer was last.
    PriceScale { y: f64 },
    /// A marker of chart shift or of auto scroll. `offset` is how far the
    /// marker was from the pointer when it was pressed, so it does not jump.
    Mark { mark: Mark, offset: f64 },
    /// Two fingers hold the chart. The page moves and zooms it with `pan`
    /// and `zoom`. Auto scroll does not pull the chart away meanwhile.
    Pinch,
}

/// The chart sliding on after a flick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slide {
    /// Real pixels per millisecond. A positive speed moves the bars to the right.
    speed: f64,
    /// The time of the last step.
    time: f64,
}

impl Chart {
    /// What a press at this point would take hold of. `touch` is true for a
    /// finger, which needs a bigger target than a mouse.
    pub fn grab_at(&self, x: f64, y: f64, touch: bool) -> Grab {
        let view = self.view;
        if !(x >= 0.0 && x < view.width && y >= 0.0 && y < view.height) {
            return Grab::Nothing;
        }
        // The two small markers on the upper and the lower edge come first.
        if let Some(mark) = self.mark_at(x, y, touch) {
            return Grab::Mark(mark);
        }
        if y >= view.plot_h() {
            return Grab::Chart;
        }
        if x >= view.plot_w() {
            return Grab::PriceScale;
        }
        Grab::Chart
    }

    /// A second finger came down: the two fingers hold the chart now, and
    /// the page moves and zooms it. A drag that was going on ends. Nothing
    /// slides.
    pub fn pinch_begin(&mut self) {
        self.resume_older_loading();
        self.pointer_cancel();
        self.drag = Some(Drag::Pinch);
    }

    /// The pointer was pressed at this point. Returns what it took hold of.
    pub fn pointer_down(&mut self, x: f64, y: f64, time_ms: f64, touch: bool) -> Grab {
        self.slide = None;
        let grab = self.grab_at(x, y, touch);
        self.drag = match grab {
            Grab::Nothing => None,
            Grab::Chart => Some(Drag::Pan {
                x,
                trail: Trail::new(time_ms, x),
            }),
            Grab::PriceScale => Some(Drag::PriceScale { y }),
            Grab::Mark(mark) => Some(self.mark_drag(mark, x)),
        };
        // A press on the chart itself ends its way back to a time.
        if grab == Grab::Chart {
            self.resume_older_loading();
            self.stop_seeking();
        }
        if self.dragging_mark() {
            // The crosshair would only get in the way of the line or the marker.
            self.pointer = None;
            self.dirty = true;
        }
        if grab == Grab::Mark(Mark::Fixed) {
            // The user has found the lower marker. It stops showing itself.
            self.mark_flash = None;
        }
        grab
    }

    /// The pressed pointer moved to this point.
    pub fn pointer_drag(&mut self, x: f64, y: f64, time_ms: f64) {
        match self.drag {
            Some(Drag::Pan { x: last, mut trail }) => {
                self.pan_view(x - last);
                trail.add(time_ms, x);
                self.drag = Some(Drag::Pan { x, trail });
                self.pointer = Some((x, y));
                self.dirty = true;
            }
            Some(Drag::PriceScale { y: last }) => {
                // Dragging up makes price moves look taller. Dragging down squeezes them.
                self.stretch_price(((last - y) / (STRETCH_DRAG_PX * self.view.scale)).exp());
                self.drag = Some(Drag::PriceScale { y });
            }
            Some(Drag::Mark { mark, offset }) => self.mark_move(mark, x + offset),
            // The page moves the chart itself while two fingers hold it.
            Some(Drag::Pinch) => {}
            None => self.pointer_move(x, y),
        }
    }

    /// The pointer was lifted. A quick flick makes the chart slide on.
    pub fn pointer_up(&mut self, time_ms: f64) {
        match self.drag.take() {
            Some(Drag::Pan { trail, .. }) => {
                let scale = self.view.scale;
                let speed = trail.speed(time_ms);
                if speed.abs() >= SLIDE_START_SPEED * scale {
                    let top = SLIDE_TOP_SPEED * scale;
                    self.slide = Some(Slide {
                        speed: speed.clamp(-top, top),
                        time: time_ms,
                    });
                }
            }
            // The price scale fits the bars and the lines again. A marker
            // loses the dashed line it had while it was dragged.
            Some(Drag::Mark { .. }) => self.dirty = true,
            _ => {}
        }
    }

    /// The press ended without being lifted normally, for example because a
    /// second finger came down. Nothing slides.
    pub fn pointer_cancel(&mut self) {
        if matches!(self.drag.take(), Some(Drag::Mark { .. })) {
            self.dirty = true;
        }
        self.slide = None;
    }

    /// True while the chart is sliding on after a flick.
    pub fn is_sliding(&self) -> bool {
        self.slide.is_some()
    }

    /// Move things that change with time. Call this once for every screen
    /// refresh, before asking `needs_draw`.
    pub fn tick(&mut self, time_ms: f64) {
        // Old bars that the user left far behind are let go here.
        self.drop_far_old_bars();
        // The lower marker beats for a moment after auto scroll was switched off.
        self.step_flash(time_ms);
        let Some(slide) = self.slide else { return };
        let step = (time_ms - slide.time).clamp(0.0, LONGEST_STEP_MS);
        if !(step > 0.0) {
            return;
        }
        // The speed fades smoothly. This is the exact distance covered while
        // it fades over this step, so the result does not depend on how often
        // the screen refreshes.
        let fade = (-step / SLIDE_FADE_MS).exp();
        let distance = slide.speed * SLIDE_FADE_MS * (1.0 - fade);
        let before = self.view;
        self.pan_view(distance);
        let speed = slide.speed * fade;
        let stopped = self.view == before || speed.abs() < SLIDE_STOP_SPEED * self.view.scale;
        self.slide = if stopped {
            None
        } else {
            Some(Slide {
                speed,
                time: time_ms,
            })
        };
        self.dirty |= self.view != before;
    }

    /// Stretch or squeeze the price scale. A factor above 1 makes price moves look taller.
    pub fn stretch_price(&mut self, factor: f64) {
        if !(factor.is_finite() && factor > 0.0) {
            return;
        }
        let next = (self.price_stretch * factor).clamp(STRETCH_MIN, STRETCH_MAX);
        if next != self.price_stretch {
            self.price_stretch = next;
            self.dirty = true;
        }
    }

    /// How much the price scale is stretched. 1 means it just fits the bars on screen.
    pub fn price_stretch(&self) -> f64 {
        self.price_stretch
    }

    /// A double click or double tap. On the price scale it fits the prices
    /// again. On the chart it goes back to the newest bars.
    pub fn double_click(&mut self, x: f64, y: f64) {
        match self.grab_at(x, y, false) {
            Grab::Nothing | Grab::Mark(_) => {}
            Grab::PriceScale => {
                if self.price_stretch != 1.0 {
                    self.price_stretch = 1.0;
                    self.dirty = true;
                }
            }
            Grab::Chart => self.reset_view(),
        }
    }
}
