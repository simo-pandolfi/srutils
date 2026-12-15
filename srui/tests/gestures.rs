// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Host gestures of the widgets on the bench of `srui-testkit`: egui driven by
//! simulated mouse input and a `GuiContext` that records every call (02/D24-A).
//!
//! Each parameter value written must be inside a `begin_set_parameter` /
//! `end_set_parameter` pair, and no gesture may stay open. The same scenario
//! is run on nice-plug-egui's `ParamSlider`, which fails it: a click without
//! movement leaves its gesture open, and the next slider writes outside any
//! gesture (the warnings of nice-plug's debug build, 2026-12-05).

use std::cell::Cell;
use std::sync::Arc;

use egui::{Pos2, Rect, Ui, vec2};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use nice_plug_egui::widgets::ParamSlider;
use srui::egui::knob::{KnobSize, render_knob};
use srui::egui::slider::render_slider_horizontal;
use srui::egui::slider_vertical::render_slider_vertical;
use srui::egui::slot_style::{SliderStyle, SlotStyle, SwitchStyle};
use srui::egui::switch::{render_switch_double, render_switch_led, render_switch_single};
use srui::egui::theme::{Theme, ThemeRole};
use srui::ui::{RenderableLabelMode, WidgetDimension};
use srui_testkit::{Call, Driver, Recorder, click_then_drag, violations};

/// Slider width in the tests.
const WIDTH: f32 = 200.0;

/// Slider style of the `Main` role.
fn slider_style(theme: &Theme) -> SliderStyle {
    SlotStyle::from_theme(theme, 300.0)
        .widgets(ThemeRole::Main)
        .slider
}

/// Switch style of the `Main` role.
fn switch_style(theme: &Theme) -> SwitchStyle {
    SlotStyle::from_theme(theme, 300.0)
        .widgets(ThemeRole::Main)
        .switch
}

/// A slider with its label on the left, as in srsynth.
fn slider<P: Param>(ui: &mut Ui, param: &P, setter: &ParamSetter, style: &SliderStyle) -> Rect {
    render_slider_horizontal(
        ui,
        param.name(),
        param,
        setter,
        WidgetDimension::Regular,
        false,
        RenderableLabelMode::Left,
        WIDTH,
        style,
    )
    .rect
}

fn float_param(name: &str) -> FloatParam {
    FloatParam::new(name, 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
}

#[test]
fn srui_slider_keeps_every_value_inside_a_gesture() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let (a, b) = (float_param("A"), float_param("B"));
    let style = slider_style(&Theme::dark());

    click_then_drag(|ui| {
        let ra = slider(ui, &a, &setter, &style);
        let rb = slider(ui, &b, &setter, &style);
        (ra, rb)
    });

    let calls = recorder.calls();
    assert!(calls.contains(&Call::Set("A".into())), "{calls:?}");
    assert!(calls.contains(&Call::Set("B".into())), "{calls:?}");
    assert_eq!(violations(&calls), Vec::<String>::new(), "{calls:?}");
}

#[test]
fn nice_plug_egui_slider_leaves_a_gesture_open_after_a_click() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let (a, b) = (float_param("A"), float_param("B"));

    click_then_drag(|ui| {
        let ra = ui
            .add(ParamSlider::for_param(&a, &setter).with_width(WIDTH))
            .rect;
        let rb = ui
            .add(ParamSlider::for_param(&b, &setter).with_width(WIDTH))
            .rect;
        (ra, rb)
    });

    let calls = recorder.calls();
    let v = violations(&calls);
    assert!(v.contains(&"left open: A".to_string()), "{v:?} {calls:?}");
    assert!(
        v.contains(&"set outside a gesture: B".to_string()),
        "{v:?} {calls:?}"
    );
}

#[test]
fn srui_slider_moves_a_stepped_parameter_with_a_slow_drag() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    // 32 positions, as the rhythm group: a step is 1/31 of the travel, about
    // 6.5 points on 200; the drag moves 1 point per frame.
    let group = IntParam::new("Group", 0, IntRange::Linear { min: 0, max: 31 });
    let style = slider_style(&Theme::dark());

    let mut d = Driver::new();
    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| {
        rect.set(slider(ui, &group, &setter, &style));
    };
    d.frame(Vec::new(), &mut ui_fn);
    let r = rect.get();

    let p = Pos2::new(r.min.x + 3.0, r.center().y);
    d.drag(p, vec2(1.0, 0.0), 60, &mut ui_fn);

    // 60 points of 200 at sensitivity 1 is 0.3 of the travel, about 9 steps;
    // egui starts the drag after a few points, so at least 7.
    let v = group.value();
    assert!((7..=10).contains(&v), "group = {v}");
    let calls = recorder.calls();
    assert_eq!(violations(&calls), Vec::<String>::new(), "{calls:?}");
}

#[test]
fn srui_switch_toggles_inside_a_gesture() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let on = BoolParam::new("Sequencer", false);
    let style = switch_style(&Theme::light());

    let mut d = Driver::new();
    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| {
        rect.set(
            render_switch_double(
                ui,
                "Sequencer",
                "Off",
                "On",
                WIDTH,
                &on,
                &setter,
                &style,
                WidgetDimension::Regular,
                RenderableLabelMode::Left,
            )
            .rect,
        );
    };
    d.frame(Vec::new(), &mut ui_fn);
    d.click(rect.get().center(), &mut ui_fn);

    assert!(on.value());
    let calls = recorder.calls();
    assert_eq!(
        calls,
        vec![
            Call::Begin("Sequencer".into()),
            Call::Set("Sequencer".into()),
            Call::End("Sequencer".into())
        ]
    );
}

#[test]
fn button_and_led_toggle_and_a_double_click_resets() {
    for led in [false, true] {
        let recorder = Arc::new(Recorder::default());
        let gui = GuiContext::new(recorder.clone());
        let setter = gui.param_setter();
        let on = BoolParam::new("On", true);
        let style = switch_style(&Theme::dark());

        let rect = Cell::new(Rect::NOTHING);
        let mut ui_fn = |ui: &mut Ui| {
            let draw = if led {
                render_switch_led
            } else {
                render_switch_single
            };
            let dimension = WidgetDimension::Regular;
            let mode = RenderableLabelMode::Left;
            rect.set(draw(ui, "On", &on, &setter, &style, dimension, mode).rect);
        };
        let mut d = Driver::new();
        d.frame(Vec::new(), &mut ui_fn);
        let p = rect.get().center();

        d.click(p, &mut ui_fn);
        assert!(!on.value(), "led: {led}");
        assert_eq!(recorder.calls().len(), 3, "led: {led}");
        d.wait(1.0, &mut ui_fn);

        // From the other state: the first click toggles to the default, the
        // second must leave it there.
        d.double_click(p, &mut ui_fn);
        assert!(on.value(), "led: {led}");
        assert!(recorder.violations().is_empty());
    }
}

#[test]
fn vertical_slider_goes_up_jumps_and_resets_inside_gestures() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let group = IntParam::new("Group", 4, IntRange::Linear { min: 0, max: 31 });
    let style = slider_style(&Theme::dark());

    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| {
        let mode = RenderableLabelMode::Left;
        rect.set(
            render_slider_vertical(ui, "Group", &group, &setter, false, mode, 40.0, &style).rect,
        );
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    let r = rect.get();
    assert_eq!(r.size(), vec2(40.0, style.vslider_metrics.travel_height));

    // A slow drag up, 1 point per frame: 40 % of the travel, about 12 steps,
    // less the few points egui waits before a drag.
    d.drag(r.center(), vec2(0.0, -1.0), 40, &mut ui_fn);
    let v = group.value();
    assert!((14..=17).contains(&v), "group = {v}");
    d.wait(1.0, &mut ui_fn);

    d.click(Pos2::new(r.center().x, r.min.y + 1.0), &mut ui_fn);
    assert_eq!(group.value(), 31);
    d.wait(1.0, &mut ui_fn);
    d.double_click(Pos2::new(r.center().x, r.max.y - 1.0), &mut ui_fn);
    assert_eq!(group.value(), 4);
    assert!(recorder.violations().is_empty(), "{:?}", recorder.calls());
}

#[test]
fn knob_turns_a_stepped_parameter_every_20_points_and_resets() {
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let group = IntParam::new("Group", 4, IntRange::Linear { min: 0, max: 31 });
    let slot = SlotStyle::from_theme(&Theme::light(), 300.0);
    let style = slot.widgets(ThemeRole::Main).knob;
    let width = style.metrics.slot_width(KnobSize::Large);

    let rect = Cell::new(Rect::NOTHING);
    let mut ui_fn = |ui: &mut Ui| {
        let (size, mode) = (KnobSize::Large, RenderableLabelMode::Above);
        rect.set(
            render_knob(
                ui, "Group", &group, &setter, size, false, mode, width, &style,
            )
            .rect,
        );
    };
    let mut d = Driver::new();
    d.frame(Vec::new(), &mut ui_fn);
    let r = rect.get();

    // 70 points up, a point per frame: 3 steps and a half, less the few points
    // egui waits before a drag.
    d.drag(r.center(), vec2(0.0, -1.0), 70, &mut ui_fn);
    assert_eq!(group.value(), 7);
    d.wait(1.0, &mut ui_fn);
    d.double_click(r.center(), &mut ui_fn);
    assert_eq!(group.value(), 4);
    assert!(recorder.violations().is_empty(), "{:?}", recorder.calls());
}
