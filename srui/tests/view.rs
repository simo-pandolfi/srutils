// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A whole view on the bench of `srui-testkit`: the widgets are where the layout
//! says and work from there.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

use egui::{Pos2, Ui};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use srparams::SrParams;
use srparams::nice::NiceParamTable;
use srui::egui::theme::Theme;
use srui::egui::view::render_view;
use srui::ui::layout::Layout;
use srui::ui::view::View;
use srui_testkit::{Call, Driver, Recorder};

#[derive(SrParams)]
pub struct Voice {
    pub level: FloatParam,
    pub on: BoolParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    pub voice: [Voice; 2],
}

/// The custom items mark the position of the parameters between them.
const LAYOUT: &str = r#"
    [[slots]]
    name = "one"
    title = "One"
    items = [
        { type = "SubSection", text = "Level" },
        { type = "Custom", name = "before" },
        { type = "Param", param = "voice[1].level", render = "SliderHorizontal", label = "BD" },
        { type = "Custom", name = "after" },
    ]
    [[slots]]
    name = "knob"
    title = "Knob"
    items = [
        { type = "Custom", name = "knob" },
        { type = "Param", param = "voice[2].level", render = "KnobMedium", enable = "voice[2].on" },
        { type = "Param", param = "voice[1].on", render = "SingleSwitch", label_mode = "Hidden" },
    ]
    [[slots]]
    name = "pins"
    title = "Pins"
    custom = "pins"
    [[views]]
    name = "Main"
    slots = [["one", "knob"], ["pins"]]
"#;

#[test]
fn a_view_works_from_its_layout() {
    let params = Arc::new(Root {
        voice: ["BD", "CL"].map(|v| Voice {
            level: FloatParam::new(
                format!("{v} level"),
                0.25,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            on: BoolParam::new(format!("{v} on"), false),
        }),
    });
    let table = NiceParamTable::new(params.clone()).unwrap();
    let layout = Layout::from_toml(LAYOUT).unwrap();
    assert_eq!(
        layout.check(&table, &["before", "after", "knob", "pins"]),
        []
    );
    let (view, _) = layout.resolve("Main", &table, false);
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let theme = Theme::light();

    let marks: RefCell<HashMap<String, Pos2>> = RefCell::default();
    let at = |name: &str| marks.borrow()[name];
    let mut ui_fn = |ui: &mut Ui| {
        render_view(ui, &view, &table, &setter, &theme, |ui, name, _| {
            let place = ui.cursor().min;
            marks.borrow_mut().insert(name.to_string(), place);
        });
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);

    // Two columns of 295 points, rows of 197: the custom slot is below.
    assert!(at("knob").x > 295.0 && at("knob").x < 310.0, "{marks:?}");
    assert!(at("pins").x < 10.0 && at("pins").y > 203.0, "{marks:?}");

    // The slider is between its marks, after the label.
    let (before, after) = (at("before"), at("after"));
    assert!(after.y > before.y + 18.0);
    let slider = Pos2::new(before.x + 200.0, (before.y + after.y) / 2.0);
    d.click(slider, &mut ui_fn);
    assert!(params.voice[0].level.value() > 0.5);
    assert_eq!(recorder.calls().len(), 3);
    d.wait(1.0, &mut ui_fn);

    // The last section fills the slot, and no more: there is nothing to scroll.
    d.scroll(Pos2::new(before.x + 50.0, 190.0), -200.0, &mut ui_fn);
    assert_eq!((at("before"), at("after")), (before, after));

    // The knob is on the left, centered in 90 points, with its LED; the switch
    // in the stack beside it, on the first row.
    let knob = at("knob");
    let mut hits = Vec::new();
    for y in 0..100 {
        let before = recorder.calls().len();
        d.click(Pos2::new(knob.x + 45.0, knob.y + y as f32), &mut ui_fn);
        d.wait(1.0, &mut ui_fn);
        if recorder.calls().len() > before {
            hits.push(y);
        }
    }
    let enable = Call::Set("CL on".into());
    assert!(recorder.calls().contains(&enable));
    assert!((40..70).contains(&hits[0]) && hits.len() < 20, "{hits:?}");

    let toggles = recorder.calls().len();
    d.click(Pos2::new(knob.x + 100.0, knob.y + 5.0 + 9.0), &mut ui_fn);
    assert_eq!(recorder.calls()[toggles..].len(), 3, "{hits:?}");
    assert!(params.voice[0].on.value());
    assert!(recorder.violations().is_empty());
}

#[test]
fn an_empty_view_is_drawn() {
    let params = Arc::new(Root {
        voice: [0, 1].map(|i| Voice {
            level: FloatParam::new(
                format!("{i}"),
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            on: BoolParam::new(format!("{i} on"), false),
        }),
    });
    let table = NiceParamTable::new(params).unwrap();
    let gui = GuiContext::new(Arc::new(Recorder::default()));
    let setter = gui.param_setter();
    Driver::new().frame(Vec::new(), |ui| {
        let (view, theme) = (View::default(), Theme::dark());
        render_view(ui, &view, &table, &setter, &theme, |_, _, _| {});
    });
}

/// Two rows of two sections: the columns are in line, the widgets in their
/// section, the last row ends with the slot.
#[test]
fn sections_stand_side_by_side() {
    let params = Arc::new(Root {
        voice: ["BD", "CL"].map(|v| Voice {
            level: FloatParam::new(
                format!("{v} level"),
                0.25,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            on: BoolParam::new(format!("{v} on"), false),
        }),
    });
    let table = NiceParamTable::new(params.clone()).unwrap();
    let layout = Layout::from_toml(
        r#"
        [[slots]]
        name = "s"
        title = "S"
        items = [
            { type = "SubSection", text = "A", width_units = 2 },
            { type = "Custom", name = "a" },
            { type = "Param", param = "voice[1].level", render = "SliderVertical" },
            { type = "SubSection", text = "B", beside = true },
            { type = "Custom", name = "b" },
            { type = "SubSection", text = "C", width_units = 2 },
            { type = "Custom", name = "c" },
            { type = "SubSection", text = "D", beside = true },
            { type = "Custom", name = "d" },
            { type = "Param", param = "voice[2].on", render = "DoubleSwitch", label_mode = "Hidden" },
        ]
        [[views]]
        name = "Main"
        slots = ["s"]
        "#,
    )
    .unwrap();
    let (view, issues) = layout.resolve("Main", &table, false);
    assert_eq!(issues, []);
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let theme = Theme::dark();

    let marks: RefCell<HashMap<String, (Pos2, f32)>> = RefCell::default();
    let at = |name: &str| marks.borrow()[name];
    let mut ui_fn = |ui: &mut Ui| {
        render_view(ui, &view, &table, &setter, &theme, |ui, name, _| {
            let place = (ui.cursor().min, ui.available_width());
            marks.borrow_mut().insert(name.to_string(), place);
        });
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);

    let [a, b, c, e] = ["a", "b", "c", "d"].map(at);
    assert_eq!((a.0.y, c.0.y), (b.0.y, e.0.y));
    assert_eq!((a.0.x, b.0.x), (c.0.x, e.0.x));
    assert_eq!((a.1, b.1), (c.1, e.1));
    assert!(b.0.x > a.0.x + a.1 && a.1 > 1.9 * b.1, "{marks:?}");
    // The second row is below the slider, the tallest of the first one.
    assert!(c.0.y > a.0.y + 100.0, "{marks:?}");

    // The switch of the section on the right works, and nothing scrolls.
    let mut x = 0.0;
    while !params.voice[1].on.value() && x < e.1 {
        d.click(e.0 + egui::vec2(x, 14.0), &mut ui_fn);
        x += 8.0;
    }
    assert!(params.voice[1].on.value(), "{marks:?}");
    assert!(recorder.violations().is_empty());
    d.scroll(c.0, -200.0, &mut ui_fn);
    assert_eq!(at("c"), c);
}

/// Each button of a list turns its own parameter on and off.
#[test]
fn a_click_turns_only_its_button() {
    let voice = |v| Voice {
        level: FloatParam::new(
            format!("{v} level"),
            0.25,
            FloatRange::Linear { min: 0.0, max: 1.0 },
        ),
        on: BoolParam::new(format!("{v} on"), false),
    };
    let params = Arc::new(Root {
        voice: ["BD", "CL"].map(voice),
    });
    let table = NiceParamTable::new(params.clone()).unwrap();
    let layout = Layout::from_toml(
        r#"
        [[slots]]
        name = "a"
        title = "A"
        items = [
            { type = "Custom", name = "top" },
            { type = "MultiSelect", label_mode = "Hidden", params = ["voice[1].on", "voice[2].on"] },
        ]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    )
    .unwrap();
    let (view, issues) = layout.resolve("Main", &table, false);
    assert_eq!(issues, []);
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let theme = Theme::dark();
    let top = RefCell::new(egui::Rect::NOTHING);
    let mut draw = |ui: &mut Ui| {
        render_view(ui, &view, &table, &setter, &theme, |ui, _, _| {
            *top.borrow_mut() = ui.max_rect();
        });
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut draw);
    let row = *top.borrow();
    let y = row.top() + 14.0;
    let on = || [0, 1].map(|i| params.voice[i].on.value());
    d.click(Pos2::new(row.left() + 20.0, y), &mut draw);
    assert_eq!(on(), [true, false]);
    d.wait(1.0, &mut draw);
    let second = row.left() + 0.5 * row.width() + 10.0;
    d.click(Pos2::new(second, y), &mut draw);
    assert_eq!(on(), [true, true]);
    d.wait(1.0, &mut draw);
    // Two quick clicks: on and off again, never the default.
    d.double_click(Pos2::new(row.left() + 20.0, y), &mut draw);
    assert_eq!(on(), [true, true]);
    assert_eq!(recorder.violations(), Vec::<String>::new());
}

/// A custom slot that takes all its room leaves the margin below, and there is
/// nothing to scroll.
#[test]
fn a_custom_slot_can_fill_its_room() {
    let params = Arc::new(Root {
        voice: ["BD", "CL"].map(|v| Voice {
            level: FloatParam::new(
                format!("{v} level"),
                0.25,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            on: BoolParam::new(format!("{v} on"), false),
        }),
    });
    let table = NiceParamTable::new(params).unwrap();
    let layout = Layout::from_toml(LAYOUT).unwrap();
    let (view, _) = layout.resolve("Main", &table, false);
    let gui = GuiContext::new(Arc::new(Recorder::default()));
    let setter = gui.param_setter();
    let theme = Theme::light();
    let top = Cell::new(0.0);
    let mut ui_fn = |ui: &mut Ui| {
        render_view(ui, &view, &table, &setter, &theme, |ui, name, _| {
            if name == "pins" {
                top.set(ui.cursor().min.y);
                ui.allocate_space(ui.available_size());
            }
        });
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    let before = top.get();
    d.scroll(Pos2::new(50.0, before + 20.0), -200.0, &mut ui_fn);
    assert_eq!(top.get(), before);
}
