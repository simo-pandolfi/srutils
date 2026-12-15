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
use srui::egui::param::render_param;
use srui::egui::slot_style::SlotStyle;
use srui::egui::theme::{Theme, ThemeRole};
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
