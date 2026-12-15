// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Widgets with an enable parameter on the bench of `srui-testkit`: the right
//! button switches it and touches nothing else.

use std::cell::Cell;
use std::sync::Arc;

use egui::{PointerButton, Pos2, Rect, Ui, vec2};
use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use srparams::SrParams;
use srparams::nice::NiceParamTable;
use srui::egui::param::render_param_with_bool;
use srui::egui::slot_style::SlotStyle;
use srui::egui::theme::{Theme, ThemeRole};
use srui::ui::{ParamRenderType, RenderableLabelMode, WidgetDimension};
use srui_testkit::{Call, Driver, Recorder};

const WIDTH: f32 = 160.0;

#[derive(SrParams)]
pub struct Patch {
    pub amount: FloatParam,
    pub on: BoolParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    pub patch: Patch,
}

/// Draws `patch.amount` with `patch.on` as `render`, on both themes, and runs
/// `steps` with the rect of the widget.
fn bench(
    render: ParamRenderType,
    label_mode: RenderableLabelMode,
    steps: impl Fn(&mut Driver, Rect, &mut dyn FnMut(&mut Ui), &Patch, &Recorder),
) {
    for theme in [Theme::dark(), Theme::light()] {
        let params = Arc::new(Root {
            patch: Patch {
                amount: FloatParam::new(
                    "Amount",
                    0.0,
                    FloatRange::Linear {
                        min: -1.0,
                        max: 1.0,
                    },
                ),
                on: BoolParam::new("Enabled", true),
            },
        });
        let table = NiceParamTable::new(params.clone()).unwrap();
        let find = |key: srparams::StaticKey| table.get(&key.to_key()).unwrap();
        let amount = find(Root::PATCH.param(Patch::AMOUNT));
        let on = find(Root::PATCH.param(Patch::ON));
        let recorder = Arc::new(Recorder::default());
        let gui = GuiContext::new(recorder.clone());
        let setter = gui.param_setter();
        let style = SlotStyle::from_theme(&theme, 300.0);

        let rect = Cell::new(Rect::NOTHING);
        let mut ui_fn = |ui: &mut Ui| {
            let response = render_param_with_bool(
                ui,
                &table,
                amount,
                on,
                render,
                &setter,
                style.widgets(ThemeRole::Modulation),
                WIDTH,
                WidgetDimension::Regular,
                label_mode,
            );
            rect.set(response.rect);
        };
        let mut d = Driver::new();
        d.frame(Vec::new(), &mut ui_fn);
        steps(&mut d, rect.get(), &mut ui_fn, &params.patch, &recorder);
        assert!(recorder.violations().is_empty(), "{:?}", recorder.calls());
    }
}

fn gesture(name: &str) -> [Call; 3] {
    [
        Call::Begin(name.into()),
        Call::Set(name.into()),
        Call::End(name.into()),
    ]
}

/// What the right and the left button do on a slider, whatever its direction:
/// `step` moves the value up.
fn slider_steps(render: ParamRenderType, step: egui::Vec2) {
    bench(
        render,
        RenderableLabelMode::Hidden,
        |d, r, ui_fn, p, rec| {
            d.right_click(r.center() + vec2(3.0, 3.0), &mut *ui_fn);
            assert!(!p.on.value());
            assert_eq!(p.amount.value(), 0.0);
            assert_eq!(rec.calls(), gesture("Enabled"));

            // A drag with the right button is not a click and does not move it.
            d.wait(1.0, &mut *ui_fn);
            d.drag_with(PointerButton::Secondary, r.center(), step, 8, &mut *ui_fn);
            assert_eq!(p.amount.value(), 0.0);
            assert_eq!(rec.calls().len(), 3);

            // Disabled, it still moves.
            d.wait(1.0, &mut *ui_fn);
            d.drag(r.center(), step, 8, &mut *ui_fn);
            assert!(p.amount.value() > 0.1, "{}", p.amount.value());
            assert!(!p.on.value());
        },
    );
}

#[test]
fn the_horizontal_slider_is_switched_by_the_right_button_only() {
    slider_steps(ParamRenderType::SliderHorizontal, vec2(4.0, 0.0));
}

#[test]
fn the_vertical_slider_is_switched_by_the_right_button_only() {
    slider_steps(ParamRenderType::SliderVertical, vec2(0.0, -4.0));
}

#[test]
fn the_led_of_a_knob_takes_the_clicks_and_not_the_drags() {
    let knob = ParamRenderType::KnobMedium;
    bench(knob, RenderableLabelMode::Hidden, |d, r, ui_fn, p, rec| {
        // The center of the circles is a little below that of the paint area.
        let led = r.center() + vec2(0.0, r.height() * 0.1);
        d.click(led, &mut *ui_fn);
        assert!(!p.on.value());
        assert_eq!(rec.calls(), gesture("Enabled"));
        d.wait(1.0, &mut *ui_fn);

        // A click on the body writes nothing.
        d.click(led + vec2(15.0, 0.0), &mut *ui_fn);
        assert_eq!(rec.calls().len(), 3);
        d.wait(1.0, &mut *ui_fn);

        // A drag that starts on the LED turns the knob: 40 points up at 0.005
        // each are 0.2 of a travel of 2, less the points egui waits.
        d.drag(led, vec2(0.0, -2.0), 20, &mut *ui_fn);
        let v = p.amount.value();
        assert!((0.3..=0.4).contains(&v), "{v}");
        assert!(!p.on.value());

        // From off, the first click turns it on (the default), the second
        // leaves it there.
        d.wait(1.0, &mut *ui_fn);
        d.double_click(led, &mut *ui_fn);
        assert!(p.on.value());
    });
}

#[test]
fn the_text_row_has_the_button_of_the_enable_parameter() {
    bench(
        ParamRenderType::Text,
        RenderableLabelMode::Left,
        |d, number, ui_fn, p, rec| {
            // The button is just before the number.
            let at = Pos2::new(number.min.x - 25.0, number.center().y);
            d.click(at, &mut *ui_fn);
            assert!(!p.on.value());
            assert_eq!(rec.calls(), gesture("Enabled"));
            assert_eq!(p.amount.value(), 0.0);

            // `+` still moves the amount: 1 % of -1..1.
            d.wait(1.0, &mut *ui_fn);
            let plus = Pos2::new(number.max.x - 8.0, number.center().y);
            d.click(plus, &mut *ui_fn);
            assert!((p.amount.value() - 0.02).abs() < 1e-5);
        },
    );
}
