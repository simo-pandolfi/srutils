// srui-testkit - test bench for egui widgets of nice-plug parameters
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Test bench for the widgets that write nice-plug parameters (plan 03,
//! D36-B): egui without a window, driven by simulated mouse input
//! ([`Driver`]), and a `GuiContext` that applies the values and records every
//! call ([`Recorder`]).
//!
//! Each parameter value written must be inside a `begin_set_parameter` /
//! `end_set_parameter` pair, and no gesture may stay open: [`violations`]
//! lists where this does not hold.
//!
//! For `[dev-dependencies]` only. It does not depend on srui, so it works with
//! any egui widget.
//!
//! ```
//! use std::cell::Cell;
//! use std::sync::Arc;
//!
//! use egui::{Rect, Ui};
//! use nice_plug::context::gui::GuiContext;
//! use nice_plug::prelude::*;
//! use srui_testkit::{Call, Driver, Recorder};
//!
//! let recorder = Arc::new(Recorder::default());
//! let gui = GuiContext::new(recorder.clone());
//! let setter = gui.param_setter();
//! let on = BoolParam::new("On", false);
//!
//! // The widget under test; its rect tells where to click.
//! let rect = Cell::new(Rect::NOTHING);
//! let mut ui_fn = |ui: &mut Ui| {
//!     let response = ui.button("On");
//!     if response.clicked() {
//!         setter.begin_set_parameter(&on);
//!         setter.set_parameter(&on, true);
//!         setter.end_set_parameter(&on);
//!     }
//!     rect.set(response.rect);
//! };
//!
//! let mut driver = Driver::new();
//! driver.frame(Vec::new(), &mut ui_fn);
//! driver.click(rect.get().center(), &mut ui_fn);
//!
//! assert!(on.value());
//! assert!(recorder.calls().contains(&Call::Set("On".into())));
//! assert!(recorder.violations().is_empty());
//! ```

use std::cell::Cell;
use std::sync::Mutex;

use egui::{
    Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect,
    TouchPhase, Ui, Vec2, vec2,
};
use nice_plug::context::gui::GuiContextInner;
use nice_plug::prelude::*;

/// A call received from a `ParamSetter`, with the name of the parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    Begin(String),
    Set(String),
    End(String),
}

/// A `GuiContext` that applies the values and records the calls.
///
/// Parameters are told apart by name: give different names to the parameters
/// of a test. `get_state` is not implemented and panics.
#[derive(Default)]
pub struct Recorder {
    calls: Mutex<Vec<Call>>,
}

impl Recorder {
    /// The calls received so far, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    /// The gesture [`violations`] of the calls received so far.
    pub fn violations(&self) -> Vec<String> {
        violations(&self.calls())
    }

    fn push(&self, call: Call) {
        self.calls.lock().unwrap().push(call);
    }
}

impl GuiContextInner for Recorder {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Standalone
    }
    unsafe fn raw_begin_set_parameter(&self, p: ParamPtr) {
        let name = unsafe { p.name() }.to_string();
        self.push(Call::Begin(name));
    }
    unsafe fn raw_set_parameter_normalized(&self, p: ParamPtr, v: f32) {
        unsafe { p._internal_set_normalized_value(v) };
        let name = unsafe { p.name() }.to_string();
        self.push(Call::Set(name));
    }
    unsafe fn raw_end_set_parameter(&self, p: ParamPtr) {
        let name = unsafe { p.name() }.to_string();
        self.push(Call::End(name));
    }
    fn get_state(&self) -> PluginState {
        unimplemented!()
    }
    fn set_state(&self, _s: PluginState) {}
    fn request_restart(&self) {}
}

/// Gesture violations in `calls`: values outside a gesture, gestures ended
/// without a beginning, begun twice, or left open.
pub fn violations(calls: &[Call]) -> Vec<String> {
    let mut open: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for c in calls {
        match c {
            Call::Begin(n) => {
                if open.contains(n) {
                    out.push(format!("begin twice: {n}"));
                }
                open.push(n.clone());
            }
            Call::Set(n) => {
                if !open.contains(n) {
                    out.push(format!("set outside a gesture: {n}"));
                }
            }
            Call::End(n) => match open.iter().position(|o| o == n) {
                Some(i) => {
                    open.remove(i);
                }
                None => out.push(format!("end without begin: {n}")),
            },
        }
    }
    out.extend(open.into_iter().map(|n| format!("left open: {n}")));
    out
}

/// egui with simulated time and mouse, on a screen of 600 x 400 points.
///
/// A frame lasts 1/60 s. The functions take the UI to draw at each frame; the
/// first frame, without events, gives the widgets their rects.
pub struct Driver {
    ctx: egui::Context,
    time: f64,
    /// Keys held during the next frames (Shift, Ctrl).
    pub modifiers: Modifiers,
}

impl Default for Driver {
    fn default() -> Self {
        Self::new()
    }
}

impl Driver {
    pub fn new() -> Self {
        Self {
            ctx: egui::Context::default(),
            time: 0.0,
            modifiers: Modifiers::NONE,
        }
    }

    /// One frame with these events.
    pub fn frame(&mut self, mut events: Vec<Event>, ui_fn: impl FnMut(&mut Ui)) {
        events.insert(0, Event::ModifiersChanged(self.modifiers));
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        self.time += 1.0 / 60.0;
        self.ctx.run_ui(raw, ui_fn).drop_without_applying_deltas();
    }

    /// One frame without events, `seconds` later.
    pub fn wait(&mut self, seconds: f64, ui_fn: impl FnMut(&mut Ui)) {
        self.time += seconds;
        self.frame(Vec::new(), ui_fn);
    }

    /// Moves to `p`, presses and releases the primary button there: two
    /// frames.
    pub fn click(&mut self, p: Pos2, mut ui_fn: impl FnMut(&mut Ui)) {
        self.frame(vec![moved(p), button(p, true)], &mut ui_fn);
        self.frame(vec![button(p, false)], &mut ui_fn);
    }

    /// [`Driver::click`] with the secondary (right) button.
    pub fn right_click(&mut self, p: Pos2, mut ui_fn: impl FnMut(&mut Ui)) {
        let right = PointerButton::Secondary;
        self.frame(vec![moved(p), button_of(right, p, true)], &mut ui_fn);
        self.frame(vec![button_of(right, p, false)], &mut ui_fn);
    }

    /// Two clicks at `p` close in time: four frames.
    pub fn double_click(&mut self, p: Pos2, mut ui_fn: impl FnMut(&mut Ui)) {
        self.click(p, &mut ui_fn);
        self.click(p, &mut ui_fn);
    }

    /// Moves to `p` and turns the wheel by `points` (positive: away from the
    /// user), then waits until egui has spread it over its frames.
    pub fn scroll(&mut self, p: Pos2, points: f32, mut ui_fn: impl FnMut(&mut Ui)) {
        self.frame(vec![moved(p)], &mut ui_fn);
        let wheel = Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, points),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: self.modifiers,
        };
        self.frame(vec![wheel], &mut ui_fn);
        for _ in 0..60 {
            self.frame(Vec::new(), &mut ui_fn);
        }
    }

    /// Presses the primary button in `from`, moves by `step` at each of
    /// `frames` frames, then releases it.
    pub fn drag(&mut self, from: Pos2, step: Vec2, frames: usize, ui_fn: impl FnMut(&mut Ui)) {
        self.drag_with(PointerButton::Primary, from, step, frames, ui_fn);
    }

    /// [`Driver::drag`] with another button.
    pub fn drag_with(
        &mut self,
        which: PointerButton,
        from: Pos2,
        step: Vec2,
        frames: usize,
        mut ui_fn: impl FnMut(&mut Ui),
    ) {
        let mut p = from;
        self.frame(vec![moved(p), button_of(which, p, true)], &mut ui_fn);
        for _ in 0..frames {
            p += step;
            self.frame(vec![moved(p)], &mut ui_fn);
        }
        self.frame(vec![button_of(which, p, false)], &mut ui_fn);
    }
}

/// The pointer moved to `p`.
pub fn moved(p: Pos2) -> Event {
    Event::PointerMoved(p)
}

/// The primary button pressed or released in `p`.
pub fn button(p: Pos2, pressed: bool) -> Event {
    button_of(PointerButton::Primary, p, pressed)
}

/// Button `which` pressed or released in `p`.
pub fn button_of(which: PointerButton, p: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: p,
        button: which,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Clicks the first widget without moving, then drags the second one to the
/// right. `draw` lays out both and returns their rects.
///
/// It is the scenario in which nice-plug-egui's `ParamSlider` leaves a gesture
/// open (02/D24-A).
pub fn click_then_drag(mut draw: impl FnMut(&mut Ui) -> (Rect, Rect)) {
    let mut d = Driver::new();
    let rects = Cell::new((Rect::NOTHING, Rect::NOTHING));
    let mut ui_fn = |ui: &mut Ui| rects.set(draw(ui));

    d.frame(Vec::new(), &mut ui_fn);
    let (a, b) = rects.get();

    // Click on the first one at 3/4 of its width, away from a value of 0.5.
    let p = Pos2::new(a.min.x + 0.75 * a.width(), a.center().y);
    d.click(p, &mut ui_fn);
    d.wait(1.0, &mut ui_fn);

    let p = Pos2::new(b.min.x + 20.0, b.center().y);
    d.drag(p, vec2(5.0, 0.0), 10, &mut ui_fn);
    d.wait(1.0, &mut ui_fn);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begin(n: &str) -> Call {
        Call::Begin(n.into())
    }
    fn set(n: &str) -> Call {
        Call::Set(n.into())
    }
    fn end(n: &str) -> Call {
        Call::End(n.into())
    }

    #[test]
    fn complete_gestures_have_no_violations() {
        let calls = [
            begin("A"),
            set("A"),
            begin("B"),
            set("B"),
            end("A"),
            end("B"),
        ];
        assert!(violations(&calls).is_empty());
    }

    #[test]
    fn every_violation_is_reported() {
        let cases: [(&[Call], &str); 4] = [
            (&[set("A")], "set outside a gesture: A"),
            (&[end("A")], "end without begin: A"),
            (&[begin("A")], "left open: A"),
            (
                &[begin("A"), begin("A"), end("A"), end("A")],
                "begin twice: A",
            ),
        ];
        for (calls, expected) in cases {
            assert_eq!(violations(calls), [expected], "{calls:?}");
        }
        // The gesture of another parameter does not count.
        assert_eq!(
            violations(&[begin("B"), set("A"), end("B")]),
            ["set outside a gesture: A"]
        );
    }
}
