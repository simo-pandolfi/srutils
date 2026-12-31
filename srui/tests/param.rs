// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `render_param`: parameters found by key and drawn with the widget of their
//! `ParamRenderType`, on the bench of `srui-testkit`.

use std::sync::{Arc, Mutex};

use egui::{Pos2, Ui};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use srparams::nice::NiceParamTable;
use srparams::{ParamReader, ParamRef, SrParams, StaticKey};
use srui::egui::param::{render_param, render_param_view};
use srui::egui::segmented::render_segment_button;
use srui::egui::slot_style::SlotStyle;
use srui::egui::theme::{Theme, ThemeRole};
use srui::ui::view::{ChoiceView, ParamView};
use srui::ui::{ParamItem, ParamRenderType, RenderableLabelMode, WidgetDimension};
use srui_testkit::{Call, Driver, Recorder};

const WIDTH: f32 = 180.0;

#[derive(SrParams)]
pub struct Seq {
    pub on: BoolParam,
    pub tempo: FloatParam,
    pub rhythm: IntParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    pub seq: Seq,
}

const ITEMS: [ParamItem; 3] = [
    ParamItem::new(Root::SEQ.param(Seq::ON), ParamRenderType::DoubleSwitch),
    ParamItem::new(
        Root::SEQ.param(Seq::TEMPO),
        ParamRenderType::SliderHorizontal,
    ),
    ParamItem::new(
        Root::SEQ.param(Seq::RHYTHM),
        ParamRenderType::SliderHorizontal,
    ),
];

fn root() -> Root {
    Root {
        seq: Seq {
            on: BoolParam::new("Sequencer", false),
            tempo: FloatParam::new(
                "Tempo",
                120.0,
                FloatRange::Linear {
                    min: 40.0,
                    max: 240.0,
                },
            )
            .hide(),
            rhythm: IntParam::new("Rhythm", 0, IntRange::Linear { min: 0, max: 7 }),
        },
    }
}

#[test]
fn items_are_drawn_and_written_by_key() {
    let params = Arc::new(root());
    let table = NiceParamTable::new(params.clone()).unwrap();
    let refs: Vec<(ParamRef, ParamRenderType)> = ITEMS
        .iter()
        .map(|item| (table.get(&item.key.to_key()).unwrap(), item.render))
        .collect();
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let style = SlotStyle::from_theme(&Theme::dark(), 300.0);
    let widgets = style.widgets(ThemeRole::Main);

    let mut d = Driver::new();
    let rects = Mutex::new(Vec::new());
    let mut ui_fn = |ui: &mut Ui| {
        let mut out = Vec::new();
        for &(p, render) in &refs {
            let r = render_param(
                ui,
                &table,
                p,
                render,
                &setter,
                widgets,
                WIDTH,
                WidgetDimension::Regular,
                RenderableLabelMode::Hidden,
            );
            out.push(r.rect);
        }
        *rects.lock().unwrap() = out;
    };

    d.frame(Vec::new(), &mut ui_fn);
    let r = rects.lock().unwrap().clone();
    // The sliders without label are exactly as wide as asked.
    assert_eq!(r[1].width(), WIDTH);
    assert_eq!(r[2].width(), WIDTH);
    assert!(r[0].width() <= WIDTH + 0.5, "{:?}", r[0]);

    // A click on the right half of the switch turns the sequencer on, in one
    // gesture.
    assert!(!params.seq.on.value());
    let p = Pos2::new(r[0].min.x + 0.85 * r[0].width(), r[0].center().y);
    d.click(p, &mut ui_fn);
    d.wait(1.0, &mut ui_fn);
    assert!(params.seq.on.value());
    let name = || "Sequencer".to_string();
    assert_eq!(
        recorder.calls(),
        [Call::Begin(name()), Call::Set(name()), Call::End(name())]
    );

    // The table reports the hidden parameter.
    let hidden: Vec<bool> = refs.iter().map(|&(p, _)| table.is_hidden(p)).collect();
    assert_eq!(hidden, [false, true, false]);
}

#[test]
fn text_is_the_default_and_fits_every_type() {
    let params = Arc::new(root());
    let table = NiceParamTable::new(params).unwrap();
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let style = SlotStyle::from_theme(&Theme::dark(), 300.0);

    let mut widths = Vec::new();
    Driver::new().frame(Vec::new(), |ui| {
        widths = ITEMS
            .iter()
            .map(|item| {
                render_param(
                    ui,
                    &table,
                    table.get(&item.key.to_key()).unwrap(),
                    ParamRenderType::default(),
                    &setter,
                    style.widgets(ThemeRole::Main),
                    WIDTH,
                    WidgetDimension::Regular,
                    RenderableLabelMode::Hidden,
                )
                .rect
                .width()
            })
            .collect();
    });
    // The bool is a combo box as wide as the column; the numbers fit in it.
    assert!((widths[0] - WIDTH).abs() < 0.5, "{widths:?}");
    assert!(widths[1] <= WIDTH && widths[2] <= WIDTH, "{widths:?}");
    assert!(recorder.calls().is_empty());
}

#[test]
fn item_keys_are_constants() {
    const KEY: StaticKey = Root::SEQ.param(Seq::RHYTHM);
    assert_eq!(ITEMS[2].key, KEY);
    assert_eq!(KEY.to_id(), "seq.rhythm");
}

/// The text that the project writes for a value, with every way to draw a
/// number; without it, the parameter's own.
#[test]
fn a_value_has_the_text_of_the_project() {
    let table = NiceParamTable::new(Arc::new(root())).unwrap();
    let param = table.get(&Root::SEQ.param(Seq::TEMPO).to_key()).unwrap();
    let on = table.get(&Root::SEQ.param(Seq::ON).to_key()).unwrap();
    let gui = GuiContext::new(Arc::new(Recorder::default()));
    let setter = gui.param_setter();
    let style = SlotStyle::from_theme(&Theme::dark(), 300.0);
    let texts = |p: &ParamView| {
        let raw = egui::RawInput::default();
        let out = egui::Context::default().run_ui(raw, |ui| {
            let widgets = style.widgets(ThemeRole::Main);
            render_param_view(
                ui,
                &table,
                p,
                &setter,
                widgets,
                WIDTH,
                WidgetDimension::Regular,
            );
        });
        let mut texts = Vec::new();
        for shape in &out.shapes {
            if let egui::Shape::Text(t) = &shape.shape {
                texts.push(t.galley.text().to_string());
            }
        }
        out.drop_without_applying_deltas();
        texts
    };
    for render in [
        ParamRenderType::Text,
        ParamRenderType::SliderHorizontal,
        ParamRenderType::SliderVertical,
        ParamRenderType::KnobMedium,
    ] {
        for enable in [None, Some(on)] {
            for label_mode in [RenderableLabelMode::Left, RenderableLabelMode::Hidden] {
                let mut p = ParamView {
                    param,
                    enable,
                    render,
                    label: "Tempo".to_string(),
                    label_mode,
                    role: ThemeRole::Main,
                    choices: Vec::new(),
                    hidden_choices: Vec::new(),
                    value_text: None,
                };
                let own = texts(&p);
                assert!(own.iter().any(|t| t.starts_with("120")), "{p:?}: {own:?}");
                p.value_text = Some("Allegro".to_string());
                let mine = texts(&p);
                assert!(mine.iter().any(|t| t == "Allegro"), "{p:?}: {mine:?}");
                assert!(!mine.iter().any(|t| t.starts_with("120")), "{p:?}");
            }
        }
    }
}

/// A value wider than the cell of its knob is not cut by the edge.
#[test]
fn a_long_value_stays_in_the_slot() {
    let table = NiceParamTable::new(Arc::new(root())).unwrap();
    let gui = GuiContext::new(Arc::new(Recorder::default()));
    let setter = gui.param_setter();
    let style = SlotStyle::from_theme(&Theme::dark(), 300.0);
    let mut p = ParamView {
        param: table.get(&Root::SEQ.param(Seq::TEMPO).to_key()).unwrap(),
        enable: None,
        render: ParamRenderType::KnobMedium,
        label: String::new(),
        label_mode: RenderableLabelMode::Hidden,
        role: ThemeRole::Main,
        choices: Vec::new(),
        hidden_choices: Vec::new(),
        value_text: None,
    };
    // The cell is 80 wide, at an edge of the slot or at the other.
    let mut value = |text: &str, x: f32| {
        p.value_text = Some(text.to_string());
        let mut slot = egui::Rect::NOTHING;
        let out = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
            slot = egui::Rect::from_min_size(Pos2::new(50.0, 50.0), egui::vec2(300.0, 200.0));
            let cell = egui::Rect::from_min_size(Pos2::new(x, 50.0), egui::vec2(80.0, 200.0));
            let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(cell));
            ui.set_clip_rect(slot);
            render_param_view(
                &mut ui,
                &table,
                &p,
                &setter,
                style.widgets(ThemeRole::Main),
                80.0,
                WidgetDimension::Regular,
            );
        });
        let found = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == text => {
                Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
            }
            _ => None,
        });
        out.drop_without_applying_deltas();
        (slot, found.unwrap())
    };
    for x in [50.0, 270.0] {
        let (slot, r) = value("1697 Hz · Sol #6 +37 c", x);
        assert!(r.width() > 80.0, "{r:?}");
        assert!(slot.x_range().contains(r.left()) && slot.x_range().contains(r.right()));
        // A short one is in the middle of the cell.
        let (_, r) = value("120", x);
        assert!((r.center().x - (x + 40.0)).abs() < 1.0, "{r:?}");
    }
}

/// Hidden choices are not in the segments nor in the list; those left keep their
/// value, and the closed list shows the current one even if hidden.
#[test]
fn hidden_choices_are_not_shown() {
    let params = Arc::new(root());
    let table = NiceParamTable::new(params.clone()).unwrap();
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let style = SlotStyle::from_theme(&Theme::dark(), 300.0);
    let choice = |i| ChoiceView {
        text: format!("R{i}"),
        hint: None,
    };
    let mut p = ParamView {
        param: table.get(&Root::SEQ.param(Seq::RHYTHM).to_key()).unwrap(),
        enable: None,
        render: ParamRenderType::Segmented,
        label: String::new(),
        label_mode: RenderableLabelMode::Hidden,
        role: ThemeRole::Main,
        choices: (0..=7).map(choice).collect(),
        hidden_choices: vec![0, 1, 2, 3, 5, 6],
        value_text: None,
    };
    // One frame with these events: the texts, and where the widget is.
    let frame = |ctx: &egui::Context, p: &ParamView, events: Vec<egui::Event>| {
        let raw = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut rect = egui::Rect::NOTHING;
        let out = ctx.run_ui(raw, |ui| {
            let widgets = style.widgets(ThemeRole::Main);
            let dimension = WidgetDimension::Regular;
            rect = render_param_view(ui, &table, p, &setter, widgets, WIDTH, dimension).rect;
        });
        let mut texts = Vec::new();
        for shape in &out.shapes {
            if let egui::Shape::Text(t) = &shape.shape {
                texts.push(t.galley.text().to_string());
            }
        }
        out.drop_without_applying_deltas();
        (texts, rect)
    };
    let click = |ctx: &egui::Context, p: &ParamView, at: Pos2| {
        frame(ctx, p, vec![srui_testkit::moved(at)]);
        frame(ctx, p, vec![srui_testkit::button(at, true)]);
        frame(ctx, p, vec![srui_testkit::button(at, false)]);
    };

    let ctx = egui::Context::default();
    let (texts, rect) = frame(&ctx, &p, Vec::new());
    assert_eq!(texts, ["R4", "R7"]);
    // The last segment is choice 7, the end of the range.
    click(&ctx, &p, rect.right_center() - egui::vec2(5.0, 0.0));
    assert_eq!(params.seq.rhythm.value(), 7);
    assert_eq!(recorder.violations(), Vec::<String>::new());

    // A list whose current value is hidden, as after an automation.
    p.param = table.get(&Root::SEQ.param(Seq::ON).to_key()).unwrap();
    p.choices.truncate(2);
    p.hidden_choices = vec![0];
    p.render = ParamRenderType::Text;
    let ctx = egui::Context::default();
    let (texts, rect) = frame(&ctx, &p, Vec::new());
    assert_eq!(texts, ["R0"]);
    click(&ctx, &p, rect.center());
    frame(&ctx, &p, Vec::new());
    let (texts, _) = frame(&ctx, &p, Vec::new());
    assert_eq!(texts, ["R0", "R1"]);
}

/// As wide as its text, not less than asked nor more than the room.
#[test]
fn a_segment_button_has_the_room_of_its_text() {
    let style = SlotStyle::from_theme(&Theme::dark(), 300.0);
    let style = &style.widgets(ThemeRole::Main).switch;
    let button = |text: &str, room: f32| {
        let mut size = egui::Vec2::ZERO;
        let mut shown = String::new();
        let out = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
            ui.set_max_width(room);
            let min = egui::vec2(60.0, 22.0);
            size = render_segment_button(ui, text, false, min, 12.0, style)
                .rect
                .size();
        });
        for shape in &out.shapes {
            if let egui::Shape::Text(t) = &shape.shape {
                shown = t.galley.rows.iter().map(|r| r.text()).collect();
            }
        }
        out.drop_without_applying_deltas();
        (size, shown)
    };
    assert_eq!(
        button("A", 300.0),
        (egui::vec2(60.0, 22.0), "A".to_string())
    );
    let long = "The name of a preset";
    let (size, shown) = button(long, 300.0);
    assert!(size.x > 60.0 && size.x < 200.0 && size.y == 22.0, "{size}");
    assert_eq!(shown, long);
    let (size, shown) = button(long, 80.0);
    assert!(size.x <= 80.0 && shown.ends_with('…'), "{size} {shown}");
}
