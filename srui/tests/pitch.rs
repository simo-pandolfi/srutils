// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The row of a frequency on the bench of `srui-testkit`: what the menus, the
//! segments and the cents write.

use std::cell::Cell;
use std::sync::Arc;

use egui::{Pos2, Rect, Ui, vec2};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use srparams::SrParams;
use srparams::nice::NiceParamTable;
use srui::egui::pitch::render_pitch_view;
use srui::egui::slot_style::SlotStyle;
use srui::egui::theme::{Theme, ThemeRole};
use srui::ui::layout::Layout;
use srui::ui::pitch::{Pitch, PitchScale};
use srui::ui::view::PitchView;
use srui_testkit::{Call, Driver, Recorder};

#[derive(Enum, Debug, PartialEq, Clone, Copy)]
pub enum Feet {
    F16,
    F8,
    F4,
}

#[derive(SrParams)]
pub struct Voice {
    pub cutoff: FloatParam,
    pub octave: EnumParam<Feet>,
    pub tune: FloatParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    pub voice: Voice,
}

/// C3 to C7.
const SCALE: PitchScale = PitchScale {
    first: 48.0,
    span: 48.0,
};
const WIDTH: f32 = 300.0;

struct Bench {
    params: Arc<Root>,
    table: NiceParamTable,
    view: PitchView,
    style: SlotStyle,
    rect: Cell<Rect>,
}

impl Bench {
    fn new(fields: &str) -> Self {
        let cents = FloatRange::Linear {
            min: -100.0,
            max: 100.0,
        };
        let params = Arc::new(Root {
            voice: Voice {
                // 20 cents above D5.
                cutoff: FloatParam::new(
                    "Cutoff",
                    26.2 / 48.0,
                    FloatRange::Linear { min: 0.0, max: 1.0 },
                ),
                octave: EnumParam::new("Octave", Feet::F8),
                tune: FloatParam::new("Tune", 5.0, cents),
            },
        });
        let table = NiceParamTable::new(params.clone()).unwrap();
        let layout = Layout::from_toml(&format!(
            "[[slots]]\nname = \"s\"\ntitle = \"S\"\n\
             items = [{{ type = \"Pitch\", label_mode = \"Hidden\", {fields} }}]\n\
             [[views]]\nname = \"Main\"\nslots = [\"s\"]"
        ));
        let (mut view, issues) = layout.unwrap().resolve("Main", &table, false);
        assert_eq!(issues, []);
        let mut view = view.pitches_mut().next().unwrap().clone();
        let cutoff = table.get_id("voice.cutoff");
        for part in view.parts_mut() {
            part.scale = (Some(part.param) == cutoff).then_some(SCALE);
        }
        Self {
            params,
            table,
            view,
            style: SlotStyle::from_theme(&Theme::dark(), 400.0),
            rect: Cell::new(Rect::NOTHING),
        }
    }

    fn draw(&self, ui: &mut Ui, setter: &ParamSetter) {
        let style = self.style.widgets(ThemeRole::Main);
        let response = ui.scope(|ui| {
            render_pitch_view(ui, &self.table, &self.view, setter, WIDTH, style);
        });
        self.rect.set(response.response.rect);
    }

    /// Of the width, in the first row of buttons.
    fn at(&self, x: f32) -> Pos2 {
        let rect = self.rect.get();
        Pos2::new(rect.left() + x * WIDTH, rect.top() + 8.0)
    }

    fn pitch(&self) -> Pitch {
        SCALE.pitch(self.params.voice.cutoff.value())
    }
}

#[test]
fn a_segment_changes_the_octave_and_nothing_else() {
    let b = Bench::new(r#"octave = "voice.cutoff", render = "Segmented""#);
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let mut draw = |ui: &mut Ui| b.draw(ui, &setter);
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut draw);
    let before = b.pitch();
    assert_eq!((before.octave(), before.step()), (5, 2));

    // Octaves 3 to 6: the last one.
    d.click(b.at(0.9), &mut draw);
    let after = b.pitch();
    assert_eq!((after.octave(), after.step()), (6, 2));
    assert!((after.cents - before.cents).abs() < 0.01, "{after:?}");

    let b = Bench::new(r#"octave = "voice.octave", render = "Segmented""#);
    let mut draw = |ui: &mut Ui| b.draw(ui, &setter);
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut draw);
    d.click(b.at(0.9), &mut draw);
    assert_eq!(b.params.voice.octave.value(), Feet::F4);
    assert_eq!(recorder.violations(), Vec::<String>::new());
}

#[test]
fn a_menu_gives_the_exact_note() {
    let b = Bench::new(r#"note = "voice.cutoff", octave = "voice.cutoff""#);
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let mut draw = |ui: &mut Ui| b.draw(ui, &setter);
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut draw);
    d.click(b.at(0.2), &mut draw);
    d.wait(0.5, &mut draw);
    // C, the first of the list, below the menu.
    let first = b.at(0.05) + vec2(0.0, 26.0);
    d.click(first, &mut draw);
    let after = b.pitch();
    assert_eq!((after.octave(), after.step()), (5, 0), "{after:?}");
    assert!(after.is_exact());
    assert_eq!(recorder.violations(), Vec::<String>::new());
}

#[test]
fn the_cents_are_one_gesture() {
    for (fields, whole) in [
        (r#"cents = "voice.cutoff""#, true),
        (r#"cents = "voice.tune""#, false),
    ] {
        let b = Bench::new(fields);
        let cents = || match whole {
            true => b.pitch().cents,
            false => b.params.voice.tune.value(),
        };
        let recorder = Arc::new(Recorder::default());
        let gui = GuiContext::new(recorder.clone());
        let setter = gui.param_setter();
        let mut draw = |ui: &mut Ui| b.draw(ui, &setter);
        let mut d = Driver::new();
        d.frame(Vec::new(), &mut draw);
        let (note, before) = (b.pitch().note, cents());

        d.drag(b.at(0.3), vec2(4.0, 0.0), 10, &mut draw);
        // 40 points, but for the first ones, that could have been a click.
        let moved = cents() - before;
        assert!((16.0..=20.01).contains(&moved), "{moved}");
        let begins = |c: &&Call| matches!(c, Call::Begin(_));
        assert_eq!(recorder.calls().iter().filter(begins).count(), 1);
        d.wait(1.0, &mut draw);

        // Far: the note stays, or the parameter stops at its end.
        d.drag(b.at(0.3), vec2(40.0, 0.0), 10, &mut draw);
        let end = if whole { 49.9 } else { 100.0 };
        assert!((cents() - end).abs() < 0.05, "{}", cents());
        assert_eq!(b.pitch().note, note);
        d.wait(1.0, &mut draw);

        // The button at the right.
        d.click(b.at(0.98), &mut draw);
        let rest = if whole { 0.0 } else { 5.0 };
        assert!((cents() - rest).abs() < 0.01, "{}", cents());
        assert_eq!(recorder.violations(), Vec::<String>::new());
    }
}
