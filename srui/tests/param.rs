// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `render_param`: parameters found by key and drawn with the widget of their
//! `ParamRenderType`, on egui without a window and a `GuiContext` of our own.

use std::sync::{Arc, Mutex};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui, vec2};
use nice_plug::context::gui::{GuiContext, GuiContextInner};
use nice_plug::prelude::*;
use srparams::nice::NiceParamTable;
use srparams::{ParamReader, ParamRef, SrParams, StaticKey};
use srui::egui::param::render_param;
use srui::egui::slot_style::SlotStyle;
use srui::egui::theme::{Theme, ThemeRole};
use srui::ui::{ParamItem, ParamRenderType, RenderableLabelMode, WidgetDimension};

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

/// A `GuiContext` that applies the values and counts the gestures.
#[derive(Default)]
struct Recorder {
    gestures: Mutex<(u32, u32)>,
}

impl GuiContextInner for Recorder {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Standalone
    }
    unsafe fn raw_begin_set_parameter(&self, _p: ParamPtr) {
        self.gestures.lock().unwrap().0 += 1;
    }
    unsafe fn raw_set_parameter_normalized(&self, p: ParamPtr, v: f32) {
        unsafe { p._internal_set_normalized_value(v) };
    }
    unsafe fn raw_end_set_parameter(&self, _p: ParamPtr) {
        self.gestures.lock().unwrap().1 += 1;
    }
    fn get_state(&self) -> PluginState {
        unimplemented!()
    }
    fn set_state(&self, _s: PluginState) {}
    fn request_restart(&self) {}
}

fn frame(ctx: &egui::Context, time: f64, events: Vec<Event>, ui_fn: impl FnMut(&mut Ui)) {
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0))),
        time: Some(time),
        events,
        ..Default::default()
    };
    ctx.run_ui(raw, ui_fn).drop_without_applying_deltas();
}

fn click(p: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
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

    let ctx = egui::Context::default();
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

    frame(&ctx, 0.0, Vec::new(), &mut ui_fn);
    let r = rects.lock().unwrap().clone();
    // The sliders without label are exactly as wide as asked.
    assert_eq!(r[1].width(), WIDTH);
    assert_eq!(r[2].width(), WIDTH);
    assert!(r[0].width() <= WIDTH + 0.5, "{:?}", r[0]);

    // A click on the right half of the switch turns the sequencer on, in one
    // gesture.
    assert!(!params.seq.on.value());
    let p = Pos2::new(r[0].min.x + 0.85 * r[0].width(), r[0].center().y);
    frame(
        &ctx,
        0.1,
        vec![Event::PointerMoved(p), click(p, true)],
        &mut ui_fn,
    );
    frame(&ctx, 0.2, vec![click(p, false)], &mut ui_fn);
    frame(&ctx, 1.2, Vec::new(), &mut ui_fn);
    assert!(params.seq.on.value());
    assert_eq!(*recorder.gestures.lock().unwrap(), (1, 1));

    // The table reports the hidden parameter.
    let hidden: Vec<bool> = refs.iter().map(|&(p, _)| table.is_hidden(p)).collect();
    assert_eq!(hidden, [false, true, false]);
}

#[test]
fn item_keys_are_constants() {
    const KEY: StaticKey = Root::SEQ.param(Seq::RHYTHM);
    assert_eq!(ITEMS[2].key, KEY);
    assert_eq!(KEY.to_id(), "seq.rhythm");
}
