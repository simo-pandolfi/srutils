// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The ordered list on the bench of `srui-testkit`: clicks and drags, and a host
//! that gives the values back late.

use std::cell::Cell;
use std::sync::{Arc, Mutex};

use egui::{Pos2, Rect, Ui, vec2};
use nice_plug::context::gui::{GuiContext, GuiContextInner};
use nice_plug::prelude::*;
use srui::egui::ordered_select::render_ordered_select;
use srui::egui::slot_style::SlotStyle;
use srui::egui::theme::{Theme, ThemeRole};
use srui::ui::view::ChoiceView;
use srui::ui::{RenderableLabelMode, WidgetDimension};
use srui_testkit::{Call, Driver, Recorder, button, moved};

#[derive(Enum, Debug, PartialEq, Clone, Copy)]
enum Input {
    Off,
    Dry,
    Lp,
    Bp,
    Hp,
    Notch,
}
use Input::*;

const WIDTH: f32 = 300.0;

struct Bench {
    places: Vec<EnumParam<Input>>,
    choices: Vec<ChoiceView>,
    style: SlotStyle,
    rect: Cell<Rect>,
}

impl Bench {
    fn new(defaults: &[Input]) -> Self {
        let place = |(i, d): (usize, &Input)| EnumParam::new(format!("{}", i + 1), *d);
        let choice = |text: &&str| ChoiceView {
            text: text.to_string(),
            hint: None,
        };
        Self {
            places: defaults.iter().enumerate().map(place).collect(),
            choices: Input::variants().iter().map(choice).collect(),
            style: SlotStyle::from_theme(&Theme::dark(), 400.0),
            rect: Cell::new(Rect::NOTHING),
        }
    }

    fn draw(&self, ui: &mut Ui, setter: &ParamSetter) {
        let places: Vec<_> = self.places.iter().collect();
        let response = render_ordered_select(
            ui,
            "",
            &places,
            &self.choices,
            None,
            setter,
            RenderableLabelMode::Hidden,
            WIDTH,
            &self.style.widgets(ThemeRole::Main).switch,
            WidgetDimension::Regular,
        );
        self.rect.set(response.rect);
    }

    fn values(&self) -> Vec<Input> {
        self.places.iter().map(|p| p.value()).collect()
    }

    /// The distance between two buttons: what the reset button leaves.
    fn pitch(&self) -> f32 {
        (WIDTH - self.rect.get().height()) / 5.0
    }

    /// The middle of the button in this position.
    fn at(&self, position: usize) -> Pos2 {
        let rect = self.rect.get();
        let x = (position as f32 + 0.45) * self.pitch();
        Pos2::new(rect.left() + x, rect.center().y)
    }

    fn reset(&self) -> Pos2 {
        let rect = self.rect.get();
        Pos2::new(rect.left() + WIDTH - 5.0, rect.center().y)
    }
}

/// The parameters written since `from`, each in a gesture of its own.
fn written(recorder: &Recorder, from: usize) -> Vec<String> {
    let calls = recorder.calls();
    let sets = calls[from..].iter().filter_map(|c| match c {
        Call::Set(name) => Some(name.clone()),
        _ => None,
    });
    assert_eq!(recorder.violations(), Vec::<String>::new());
    sets.collect()
}

#[test]
fn a_click_turns_off_and_on_at_the_end() {
    let b = Bench::new(&[Lp, Hp, Dry, Off, Off]);
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let mut draw = |ui: &mut Ui| b.draw(ui, &setter);
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut draw);

    d.click(b.at(0), &mut draw);
    assert_eq!(b.values(), [Hp, Dry, Off, Off, Off]);
    assert_eq!(written(&recorder, 0), ["1", "2", "3"]);
    d.wait(1.0, &mut draw);

    // Hp, Dry, then the others in the order of the parameter: Lp, Bp, Notch.
    let from = recorder.calls().len();
    d.click(b.at(4), &mut draw);
    assert_eq!(b.values(), [Hp, Dry, Notch, Off, Off]);
    assert_eq!(written(&recorder, from), ["3"]);
    d.wait(1.0, &mut draw);

    let from = recorder.calls().len();
    d.click(b.reset(), &mut draw);
    assert_eq!(b.values(), [Lp, Hp, Dry, Off, Off]);
    assert_eq!(written(&recorder, from), ["1", "2", "3"]);
}

#[test]
fn a_drag_writes_on_release() {
    let b = Bench::new(&[Lp, Hp, Dry, Off, Off]);
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let mut draw = |ui: &mut Ui| b.draw(ui, &setter);
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut draw);
    let step = b.pitch() / 10.0;

    // The first one to the second place.
    let mut p = b.at(0);
    d.frame(vec![moved(p), button(p, true)], &mut draw);
    for _ in 0..10 {
        p.x += step;
        d.frame(vec![moved(p)], &mut draw);
    }
    assert_eq!(recorder.calls(), []);
    d.frame(vec![button(p, false)], &mut draw);
    assert_eq!(b.values(), [Hp, Lp, Dry, Off, Off]);
    assert_eq!(written(&recorder, 0), ["1", "2"]);
    d.wait(1.0, &mut draw);

    // Away and back: nothing to write.
    let from = recorder.calls().len();
    let p = b.at(0);
    d.frame(vec![moved(p), button(p, true)], &mut draw);
    d.frame(vec![moved(p + vec2(100.0, 0.0))], &mut draw);
    d.frame(vec![moved(p)], &mut draw);
    d.frame(vec![button(p, false)], &mut draw);
    assert_eq!(recorder.calls().len(), from);
    d.wait(1.0, &mut draw);

    // Notch is off, the last one: before Lp it turns on.
    d.drag(b.at(4), vec2(-step, 0.0), 30, &mut draw);
    assert_eq!(b.values(), [Hp, Notch, Lp, Dry, Off]);
    d.wait(1.0, &mut draw);

    // Beyond the edge it stays the last of those that are on.
    d.drag(b.at(0), vec2(100.0, 0.0), 10, &mut draw);
    assert_eq!(b.values(), [Notch, Lp, Dry, Hp, Off]);
}

/// A host that gives the values back when it wants, as one that is playing.
#[derive(Default)]
struct Late {
    queue: Mutex<Vec<(ParamPtr, f32)>>,
}

impl Late {
    /// The first `n` values waiting reach the parameters.
    fn deliver(&self, n: usize) {
        for (p, v) in self.queue.lock().unwrap().drain(..n) {
            // SAFETY: the parameters live as long as the test.
            unsafe { p._internal_set_normalized_value(v) };
        }
    }
}

impl GuiContextInner for Late {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Vst3
    }
    unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {}
    unsafe fn raw_set_parameter_normalized(&self, p: ParamPtr, v: f32) {
        self.queue.lock().unwrap().push((p, v));
    }
    unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {}
    fn get_state(&self) -> PluginState {
        unimplemented!()
    }
    fn set_state(&self, _: PluginState) {}
    fn request_restart(&self) {}
}

/// A second click while the values of the first are on their way starts from
/// what is shown.
#[test]
fn clicks_do_not_wait_for_the_host() {
    let b = Bench::new(&[Lp, Hp, Dry, Off, Off]);
    let host = Arc::new(Late::default());
    let gui = GuiContext::new(host.clone());
    let setter = gui.param_setter();
    let mut draw = |ui: &mut Ui| b.draw(ui, &setter);
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut draw);

    d.click(b.at(0), &mut draw); // Hp, Dry
    host.deliver(1);
    assert_eq!(b.values(), [Hp, Hp, Dry, Off, Off]);
    d.frame(Vec::new(), &mut draw);
    d.click(b.at(2), &mut draw); // Lp on again, after them
    host.deliver(3);
    d.frame(Vec::new(), &mut draw);
    assert_eq!(b.values(), [Hp, Dry, Lp, Off, Off]);

    // A host that refuses a value: after a while the parameters win.
    d.wait(1.0, &mut draw);
    d.click(b.at(0), &mut draw);
    host.queue.lock().unwrap().clear();
    d.wait(1.0, &mut draw);
    d.click(b.at(0), &mut draw); // Hp again, still there
    host.deliver(3);
    assert_eq!(b.values(), [Dry, Lp, Off, Off, Off]);
}
