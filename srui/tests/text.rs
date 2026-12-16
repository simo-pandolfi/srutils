// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The text widgets and the segmented switch on the bench of `srui-testkit`: values written, gestures,
//! sizes.

use std::cell::Cell;
use std::sync::Arc;

use egui::{Modifiers, Pos2, Rect, Ui, vec2};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use srui::egui::segmented::{render_segment_grid, render_switch_segmented};
use srui::egui::slot_style::{SlotStyle, TextParamStyle};
use srui::egui::text::{param_choices, render_choice_list, render_text_number};
use srui::egui::theme::{Theme, ThemeRole};
use srui::ui::{RenderableLabelMode, WidgetDimension};
use srui_testkit::{Call, Driver, Recorder};

const WIDTH: f32 = 160.0;

#[derive(Enum, Debug, PartialEq, Clone, Copy)]
enum Shape {
    Sine,
    Saw,
    Square,
}

fn style() -> TextParamStyle {
    SlotStyle::from_theme(&Theme::dark(), 300.0)
        .widgets(ThemeRole::Main)
        .text
}

fn number<P: Param>(ui: &mut Ui, param: &P, setter: &ParamSetter) -> Rect {
    render_text_number(
        ui,
        "",
        param,
        setter,
        WidgetDimension::Regular,
        RenderableLabelMode::Hidden,
        WIDTH,
        &style(),
    )
    .rect
}

/// `[−] value [+]` drawn once; where to click.
struct Spots {
    minus: Pos2,
    value: Pos2,
    plus: Pos2,
}

fn spots(r: Rect) -> Spots {
    let (dx, y) = (8.0, r.center().y);
    Spots {
        minus: Pos2::new(r.min.x + dx, y),
        value: r.center(),
        plus: Pos2::new(r.max.x - dx, y),
    }
}

fn unit() -> FloatRange {
    FloatRange::Linear { min: 0.0, max: 1.0 }
}

#[test]
fn buttons_move_a_float_by_one_percent_or_less_with_shift() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let a = FloatParam::new("A", 0.5, unit());

    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| rect.set(number(ui, &a, &setter));
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    assert!(rect.get().width() <= WIDTH, "{:?}", rect.get());
    let at = spots(rect.get());

    d.click(at.plus, &mut ui_fn);
    d.wait(1.0, &mut ui_fn);
    assert!((a.value() - 0.51).abs() < 1e-6, "{}", a.value());
    d.click(at.minus, &mut ui_fn);
    d.wait(1.0, &mut ui_fn);
    assert!((a.value() - 0.50).abs() < 1e-6, "{}", a.value());
    d.modifiers = Modifiers::SHIFT;
    d.click(at.plus, &mut ui_fn);
    assert!((a.value() - 0.501).abs() < 1e-6, "{}", a.value());

    let one = [
        Call::Begin("A".into()),
        Call::Set("A".into()),
        Call::End("A".into()),
    ];
    assert_eq!(recorder.calls(), [one.clone(), one.clone(), one].concat());
}

#[test]
fn buttons_move_an_integer_by_one_and_stop_at_the_end() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let group = IntParam::new("Group", 2, IntRange::Linear { min: 0, max: 3 });

    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| rect.set(number(ui, &group, &setter));
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    let at = spots(rect.get());

    for expected in [3, 3] {
        d.click(at.plus, &mut ui_fn);
        d.wait(1.0, &mut ui_fn);
        assert_eq!(group.value(), expected);
    }
    // The second click had nothing to write: no empty gesture.
    assert_eq!(recorder.calls().len(), 3);
}

#[test]
fn double_click_on_the_value_gives_the_default() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let a = FloatParam::new("A", 0.25, unit());
    setter.begin_set_parameter(&a);
    setter.set_parameter(&a, 0.75);
    setter.end_set_parameter(&a);

    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| rect.set(number(ui, &a, &setter));
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    d.double_click(spots(rect.get()).value, &mut ui_fn);

    assert_eq!(a.value(), 0.25);
    assert!(recorder.violations().is_empty());
}

#[test]
fn the_wheel_moves_the_value_inside_gestures_and_not_the_scroll_area() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let a = FloatParam::new("A", 0.5, unit());
    let group = IntParam::new("Group", 0, IntRange::Linear { min: 0, max: 31 });

    let rects = Cell::new((Rect::NOTHING, Rect::NOTHING));
    let mut ui_fn = |ui: &mut Ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // Room above and below, so that the area could scroll both ways.
            rects.set((number(ui, &a, &setter), number(ui, &group, &setter)));
            ui.allocate_space(vec2(10.0, 2000.0));
        });
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    let before = rects.get();

    d.scroll(spots(before.0).value, 100.0, &mut ui_fn);
    assert!((a.value() - 0.51).abs() < 1e-4, "{}", a.value());
    d.scroll(spots(before.0).value, -200.0, &mut ui_fn);
    assert!((a.value() - 0.49).abs() < 1e-4, "{}", a.value());
    d.modifiers = Modifiers::SHIFT;
    d.scroll(spots(before.0).value, 1000.0, &mut ui_fn);
    assert!((a.value() - 0.50).abs() < 1e-4, "{}", a.value());
    d.modifiers = Modifiers::NONE;

    // Three notches are three steps, though egui spreads them over frames
    // whose share is less than a step.
    d.scroll(spots(before.1).value, 120.0, &mut ui_fn);
    assert_eq!(group.value(), 3);

    assert_eq!(rects.get(), before, "the scroll area moved");
    assert!(recorder.violations().is_empty());
}

#[test]
fn a_choice_is_written_in_one_gesture() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let shape = EnumParam::new("Shape", Shape::Sine);
    let choices = param_choices(&shape);
    assert_eq!(choices[2], (2, "Square".to_string()));

    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| {
        rect.set(
            render_choice_list(
                ui,
                "",
                &choices,
                &shape,
                &setter,
                WidgetDimension::Regular,
                RenderableLabelMode::Hidden,
                WIDTH,
                &style(),
            )
            .rect,
        )
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    let r = rect.get();
    assert!((r.width() - WIDTH).abs() < 0.5, "{r:?}");

    // Opening the list writes nothing; each try opens it and clicks lower, until
    // an entry that is not the current one is taken.
    let mut y = r.max.y + 4.0;
    while shape.value() == Shape::Sine && y < 390.0 {
        let mut d = Driver::new();
        d.frame(Vec::new(), &mut ui_fn);
        d.click(r.center(), &mut ui_fn);
        d.wait(0.5, &mut ui_fn);
        assert!(recorder.calls().is_empty());
        d.click(Pos2::new(r.min.x + 20.0, y), &mut ui_fn);
        y += 4.0;
    }
    assert_ne!(shape.value(), Shape::Sine);
    assert_eq!(recorder.calls().len(), 3);
    assert!(recorder.violations().is_empty());
}

#[test]
fn segments_fill_the_width_and_write_the_index_of_their_choice() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let shape = EnumParam::new("Shape", Shape::Saw);
    let slot = SlotStyle::from_theme(&Theme::dark(), 300.0);
    let style = slot.widgets(ThemeRole::Main).switch;
    // Without the second value: the buttons keep the index of their value.
    let mut choices = param_choices(&shape);
    choices.remove(1);

    let rects = Cell::new([Rect::NOTHING; 3]);
    let mut ui_fn = |ui: &mut Ui| {
        let mut draw = |mode| {
            let dimension = WidgetDimension::Regular;
            render_switch_segmented(
                ui, "Shape", &choices, &shape, &setter, mode, WIDTH, &style, dimension,
            )
            .rect
        };
        rects.set([
            draw(RenderableLabelMode::Hidden),
            draw(RenderableLabelMode::Left),
            draw(RenderableLabelMode::Nospace),
        ]);
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    let [hidden, left, nospace] = rects.get();
    assert!((hidden.width() - WIDTH).abs() < 0.01, "{hidden:?}");
    // With the label or with its room, the row ends at the same point.
    assert!(
        (left.max.x - nospace.max.x).abs() < 0.01,
        "{left:?} {nospace:?}"
    );

    let (first, last) = (
        Pos2::new(hidden.min.x + 5.0, hidden.center().y),
        Pos2::new(hidden.max.x - 5.0, hidden.center().y),
    );
    d.click(last, &mut ui_fn);
    assert_eq!(shape.value(), Shape::Square);
    assert_eq!(recorder.calls().len(), 3);
    d.wait(1.0, &mut ui_fn);
    // Again on the selected one: nothing to write.
    d.click(last, &mut ui_fn);
    assert_eq!(recorder.calls().len(), 3);
    d.wait(1.0, &mut ui_fn);
    d.double_click(first, &mut ui_fn);
    assert_eq!(shape.value(), Shape::Saw);
    assert!(recorder.violations().is_empty());
}

/// 64 positions, of which a project shows only those with a name.
#[test]
fn a_segment_grid_shows_the_choices_given_on_rows() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let param = IntParam::new("Rhythm", 40, IntRange::Linear { min: 0, max: 63 });
    let slot = SlotStyle::from_theme(&Theme::dark(), 300.0);
    let style = slot.widgets(ThemeRole::Main).switch;
    let grid = |names: &[&str]| {
        let choices: Vec<(usize, String)> = names
            .iter()
            .enumerate()
            .map(|(i, name)| (i, name.to_string()))
            .collect();
        let rect = Cell::new(Rect::NOTHING);
        let mut ui_fn = |ui: &mut Ui| {
            rect.set(render_segment_grid(ui, &choices, &param, &setter, WIDTH, &style).rect);
        };
        let mut d = Driver::new();
        d.frame(Vec::new(), &mut ui_fn);
        let last = rect.get().max - vec2(5.0, 5.0);
        d.click(last, &mut ui_fn);
        rect.get()
    };
    let (button, gap) = (
        style.single_metrics.height,
        style.single_metrics.item_spacing,
    );
    let height = |rows: f32| rows * (button + gap) - gap;

    // One row: the last button ends where the row ends.
    let row = grid(&["A", "B", "C", "D"]);
    assert_eq!(row.size(), vec2(WIDTH, height(1.0)));
    assert_eq!(param.value(), 3);
    assert_eq!(recorder.calls().len(), 3);

    // A text wider than the row is cut, not drawn outside: a button a row.
    let long = "A name far too long for a button of this width, whatever the font";
    let column = grid(&[long, "B", "C"]);
    assert_eq!(column.size(), vec2(WIDTH, height(3.0)));
    assert_eq!(param.value(), 2);

    // Five buttons on two or more rows: no button under the last corner.
    let words = [
        "Waltz one",
        "Waltz two",
        "Waltz six",
        "Waltz ten",
        "Waltz 12",
    ];
    let rows = grid(&words);
    assert!(rows.height() > height(1.0) && rows.height() < height(5.0));

    // Nothing to choose: no room taken, nothing written.
    let calls = recorder.calls().len();
    assert_eq!(grid(&[]).height(), 0.0);
    assert_eq!(recorder.calls().len(), calls);
    assert!(recorder.violations().is_empty());
}
