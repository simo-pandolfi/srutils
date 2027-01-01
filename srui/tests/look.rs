// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! How a drawn view looks, with the screenshots of `egui_kittest` (plan 03,
//! D43-B).
//!
//! - The colors are those of the theme, where they should be: the defects seen
//!   in DIY 1978 Drums (a black window, no margins) would not pass.
//! - Every widget is as in the reference pictures, `tests/snapshots`. After a
//!   change made on purpose look at the `.new.png` beside them, then write them
//!   again: variable `UPDATE_SNAPSHOTS` set to `true`, and this test.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use egui::{Color32, Pos2, Ui, UiBuilder, Vec2, pos2, vec2};
use egui_kittest::{Harness, OsThreshold, SnapshotOptions, SnapshotResults};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use srparams::SrParams;
use srparams::nice::NiceParamTable;
use srui::egui::theme::{Theme, ThemeKind, ThemeRole};
use srui::egui::view::render_view;
use srui::ui::layout::Layout;
use srui::ui::pitch::PitchScale;
use srui::ui::value::{Level, Reading, ValueStatus};
use srui_testkit::Recorder;

#[derive(Enum, Debug, PartialEq, Clone, Copy)]
pub enum Shape {
    Sine,
    Saw,
    Square,
}

/// The choices of an ordered list.
#[derive(Enum, Debug, PartialEq, Clone, Copy)]
pub enum Input {
    Off,
    Dry,
    LP,
    BP,
    HP,
}

#[derive(SrParams)]
pub struct Voice {
    pub level: FloatParam,
    pub on: BoolParam,
    pub lit: BoolParam,
    pub shape: EnumParam<Shape>,
    pub input: EnumParam<Input>,
    pub tune: FloatParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    pub voice: Voice,
}

/// A slot without sections and one with a section, almost empty.
const PLAIN: &str = r#"
    [[slots]]
    name = "plain"
    title = "Plain"
    items = [{ type = "Param", param = "voice.level", render = "SliderVertical" }]
    [[slots]]
    name = "framed"
    title = "Framed"
    items = [{ type = "SubSection", text = "Section" }, { type = "EmptyLine" }]
    [[views]]
    name = "Main"
    slots = ["plain", "framed"]
"#;

/// Every way to draw a parameter.
const WIDGETS: &str = r#"
    [[slots]]
    name = "rows"
    title = "Rows"
    items = [
        { type = "Param", param = "voice.level", label = "Text" },
        { type = "Param", param = "voice.shape", label = "List" },
        { type = "Param", param = "voice.level", render = "SliderHorizontal", label = "Slider" },
        { type = "Param", param = "voice.level", render = "SliderHorizontal", enable = "voice.on", label = "Off" },
        { type = "Param", param = "voice.on", render = "DoubleSwitch", label = "Double" },
        { type = "Param", param = "voice.on", render = "SingleSwitch", label = "Single" },
        { type = "Param", param = "voice.shape", render = "Segmented", label = "Shape" },
        { type = "Separator" },
        { type = "Header", text = "Header" },
    ]
    [[slots]]
    name = "cells"
    title = "Cells"
    items = [
        { type = "SubSection", text = "Knobs", width_units = 2 },
        { type = "Param", param = "voice.level", render = "KnobSmall", label = "Small" },
        { type = "Param", param = "voice.level", render = "KnobSmall", enable = "voice.on", label = "Off" },
        { type = "BreakFlow" },
        { type = "Param", param = "voice.level", render = "KnobMedium", label = "Medium" },
        { type = "Param", param = "voice.level", render = "KnobLarge", label = "Large" },
        { type = "SubSection", text = "Slider", beside = true },
        { type = "Param", param = "voice.level", render = "SliderVertical", label = "Level" },
    ]
    [[views]]
    name = "Main"
    slots = ["rows", "cells"]
"#;

/// Every way to draw a read-only value, on a row and beside a knob; the names
/// are those of [`reading`].
const VALUES: &str = r#"
    [[slots]]
    name = "rows"
    title = "Rows"
    items = [
        { type = "SubSection", text = "Normal", value = "normal" },
        { type = "Value", name = "plain", label = "Plain" },
        { type = "Value", name = "normal", label = "Text" },
        { type = "Value", name = "warning", label = "Warning" },
        { type = "Value", name = "critical", label = "Critical" },
        { type = "Value", name = "warning", label = "Led", render = "Led" },
        { type = "Value", name = "plain", label = "Off", render = "Led" },
        { type = "Value", name = "normal", label = "Meter", render = "Meter" },
        { type = "Value", name = "none", label = "None", render = "Meter" },
        { type = "MultiSelect", label = "Select", params = ["voice.lit", "voice.on", "voice.lit"], labels = ["A", "Off", "B"] },
        { type = "MultiSelect", label_mode = "Nospace", value = "mix", params = ["voice.lit", "voice.lit", "voice.lit", "voice.lit", "voice.lit", "voice.lit", "voice.on"], labels = ["0", "20", "40", "60", "80", "100", "Off"] },
        { type = "OrderedSelect", label = "Order", params = ["voice.input", "voice.input"] },
    ]
    [[slots]]
    name = "beside"
    title = "Beside"
    items = [
        { type = "SubSection", text = "Critical", value = "critical" },
        { type = "Param", param = "voice.level", render = "KnobMedium" },
        { type = "Param", param = "voice.shape", label = "List" },
        { type = "Value", name = "plain", label = "Plain" },
        { type = "Value", name = "critical", label = "Led", render = "Led" },
        { type = "Value", name = "warning", label = "Meter", render = "Meter" },
        { type = "SubSection", text = "No value", value = "none" },
        { type = "EmptyLine" },
    ]
    [[views]]
    name = "Main"
    slots = ["rows", "beside"]
"#;

/// A frequency in one parameter, in parameters of its own, and as segments.
const PITCHES: &str = r#"
    [[slots]]
    name = "rows"
    title = "Pitch"
    items = [
        { type = "Pitch", label = "Whole", note = "voice.level", octave = "voice.level", cents = "voice.level" },
        { type = "Pitch", label = "Own", note = "voice.input", octave = "voice.shape", cents = "voice.tune" },
        { type = "Pitch", label_mode = "Nospace", note = "voice.input", octave = "voice.shape", cents = "voice.tune" },
        { type = "Pitch", label = "Octave", octave = "voice.level", render = "Segmented" },
        { type = "Pitch", label = "Note", note = "voice.level", render = "Segmented" },
        { type = "Pitch", label = "Own", octave = "voice.shape", render = "Segmented" },
        { type = "Pitch", label = "Cents", cents = "voice.tune" },
    ]
    [[slots]]
    name = "plain"
    title = "Plain"
    items = [{ type = "Param", param = "voice.shape", render = "Segmented", label = "Shape" }]
    [[views]]
    name = "Main"
    slots = ["rows", "plain"]
"#;

fn reading(name: &str) -> Option<Reading> {
    if name == "mix" {
        let level = |i| Level {
            level: i as f32 / 5.0,
            ..Level::default()
        };
        return Some(Reading {
            levels: (0..=5).map(level).collect(),
            ..Reading::default()
        });
    }
    let status = match name {
        "plain" => None,
        "normal" => Some(ValueStatus::Normal),
        "warning" => Some(ValueStatus::Warning),
        "critical" => Some(ValueStatus::Critical),
        _ => return None,
    };
    let level = |level, peak| Level {
        level,
        peak: Some(peak),
        status: status.unwrap_or_default(),
    };
    Some(Reading {
        text: "1.5 dB".to_string(),
        levels: vec![level(0.6, 0.8), level(0.4, 1.0)],
        status,
    })
}

/// One test at a time draws: keep the guard for the whole test. On Windows
/// `egui_kittest` draws with WARP, which can crash the process (0xc0000005)
/// when two windows are drawn together (emilk/egui#8772).
fn take_turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    // A failed test must not make the other one fail too.
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A window of `size` points that draws the view of `toml`.
fn window(toml: &str, kind: ThemeKind, size: Vec2, scale: f32) -> Harness<'static> {
    let range = FloatRange::Linear { min: 0.0, max: 1.0 };
    let voice = Voice {
        level: FloatParam::new("Level", 0.5, range),
        on: BoolParam::new("On", false),
        lit: BoolParam::new("Lit", true),
        shape: EnumParam::new("Shape", Shape::Saw),
        input: EnumParam::new("Input", Input::BP),
        tune: FloatParam::new(
            "Tune",
            12.0,
            FloatRange::Linear {
                min: -100.0,
                max: 100.0,
            },
        ),
    };
    let table = NiceParamTable::new(Arc::new(Root { voice })).unwrap();
    let layout = Layout::from_toml(toml).unwrap();
    let (mut view, issues) = layout.resolve("Main", &table, false);
    assert_eq!(issues, []);
    view.read(reading);
    let pitches = PitchScale {
        first: 8.0,
        span: 127.25,
    };
    let level = table.get_id("voice.level");
    for part in view.pitches_mut().flat_map(|p| p.parts_mut()) {
        part.scale = (Some(part.param) == level).then_some(pitches);
    }
    let gui = GuiContext::new(Arc::new(Recorder::default()));
    let theme = Theme::from_kind(kind);
    let draw = move |ui: &mut Ui| {
        theme.apply(ui.ctx());
        // The whole window, as in a plugin: the bench gives a panel with a margin.
        let whole = egui::Rect::from_min_size(Pos2::ZERO, size);
        ui.scope_builder(UiBuilder::new().max_rect(whole), |ui| {
            ui.set_clip_rect(whole);
            render_view(ui, &view, &table, &gui.param_setter(), &theme, |_, _, _| {});
        });
    };
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .build_ui(draw);
    // Some widgets find their place on the second frame.
    harness.run_steps(3);
    harness
}

/// Less than 40 levels apart in every channel.
fn near(a: Color32, b: Color32) -> bool {
    let channels = a.to_array().into_iter().zip(b.to_array());
    channels.into_iter().all(|(a, b)| a.abs_diff(b) < 40)
}

#[test]
fn every_widget_is_as_in_the_pictures() {
    let _turn = take_turn();
    // The pictures come from Linux. WARP, on Windows, rounds some edges otherwise:
    // 5 lets through about 3 levels of gray in 255, and no pixel beyond that.
    let options = SnapshotOptions::new().threshold(OsThreshold::default().windows(5.0));
    let mut results = SnapshotResults::new();
    for (toml, kind, name) in [
        (WIDGETS, ThemeKind::Dark, "widgets_dark"),
        (WIDGETS, ThemeKind::Light, "widgets_light"),
        (VALUES, ThemeKind::Dark, "values_dark"),
        (VALUES, ThemeKind::Light, "values_light"),
        (PITCHES, ThemeKind::Dark, "pitches_dark"),
        (PITCHES, ThemeKind::Light, "pitches_light"),
    ] {
        let mut harness = window(toml, kind, vec2(640.0, 450.0), 1.0);
        results.add(harness.try_snapshot_options(name, &options));
    }
    results.unwrap();
}

#[test]
fn a_view_has_the_colors_of_its_theme() {
    let _turn = take_turn();
    for kind in [ThemeKind::Dark, ThemeKind::Light] {
        let theme = Theme::from_kind(kind);
        for scale in [1.0, 1.5] {
            let image = window(PLAIN, kind, vec2(600.0, 300.0), scale)
                .render()
                .unwrap();
            let at = |p: Pos2| {
                let [r, g, b, _] = image
                    .get_pixel((p.x * scale) as u32, (p.y * scale) as u32)
                    .0;
                Color32::from_rgb(r, g, b)
            };

            // The margins at the sides and between the slots.
            for x in [1.0, 598.0] {
                assert_eq!(at(pos2(x, 150.0)), theme.background, "{kind:?} {scale} {x}");
            }
            let gap = (285..315).filter(|&x| at(pos2(x as f32, 150.0)) == theme.background);
            // In the light theme a slot has the color of the window.
            let most = if theme.slot.background == theme.background {
                30
            } else {
                8
            };
            assert!((1..=most).contains(&gap.count()), "{kind:?} {scale}");

            // The empty parts of the slots, the second one with a section.
            assert_eq!(at(pos2(20.0, 250.0)), theme.slot.background);
            assert_eq!(at(pos2(400.0, 250.0)), theme.subsection.background);

            // The slider, full below the middle and empty above. Its fill lets a
            // little of the track through.
            let colors = &theme.category(ThemeRole::Main).slider;
            for (rows, color) in [(40..70, colors.track_normal), (95..125, colors.fill_normal)] {
                for y in rows {
                    let drawn = at(pos2(149.0, y as f32));
                    assert!(near(drawn, color), "{kind:?} {scale} {y}: {drawn:?}");
                }
            }
        }
    }
}

#[test]
fn a_parameter_has_the_colors_of_its_role() {
    let _turn = take_turn();
    let slider = r#"render = "SliderVertical""#;
    let modulation = PLAIN.replace(slider, &format!(r#"{slider}, role = "Modulation""#));
    for kind in [ThemeKind::Dark, ThemeKind::Light] {
        let theme = Theme::from_kind(kind);
        for (toml, role) in [
            (PLAIN, ThemeRole::Main),
            (modulation.as_str(), ThemeRole::Modulation),
        ] {
            let image = window(toml, kind, vec2(600.0, 300.0), 1.0)
                .render()
                .unwrap();
            let [r, g, b, _] = image.get_pixel(149, 110).0;
            let (drawn, fill) = (
                Color32::from_rgb(r, g, b),
                theme.category(role).slider.fill_normal,
            );
            assert!(near(drawn, fill), "{kind:?} {role:?}: {drawn:?} {fill:?}");
        }
    }
}
