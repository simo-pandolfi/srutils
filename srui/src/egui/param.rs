// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A parameter drawn by key (03/D32-A, D33-A): the widget of its
//! [`ParamRenderType`], for whatever nice-plug type the parameter has, with no
//! `unsafe` for the caller (srsynth: `render_param_widget`).

use egui::{Response, Ui};
use nice_plug::prelude::{Param, ParamSetter};
use srparams::nice::{NiceParam, NiceParamTable};
use srparams::{ParamReader, ParamRef};

use crate::egui::slider::{render_slider_horizontal, render_slider_horizontal_core};
use crate::egui::slot_style::CategoryWidgetStyles;
use crate::egui::switch::{render_switch_double, render_switch_led};
use crate::egui::text::{param_choices, render_choice_list, render_text_number};
use crate::ui::{ParamRenderType, RenderableLabelMode, WidgetDimension};

/// Draws parameter `p` of `table` as `render` says, `width` wide, with the
/// styles of one role (`SlotStyle::widgets`).
///
/// - [`ParamRenderType::Text`]: a combo box of the parameter's own texts for an
///   enum or a bool, the number with `−` and `+` for a float or an integer.
/// - [`ParamRenderType::SliderHorizontal`]: with `label_mode`
///   [`Hidden`](RenderableLabelMode::Hidden) the slider alone,
///   exactly `width` wide; otherwise the slider with its label on the left
///   (`render_slider_horizontal`, whose `Left` is the only label mode it
///   draws).
/// - [`ParamRenderType::DoubleSwitch`]: the switch, with the parameter's own
///   texts of its two values on the sides (`Off` / `On` for a `BoolParam`).
/// - [`ParamRenderType::SingleSwitch`]: the LED; `width` is not used.
///
/// A switch on a parameter that has not two values is a programming error:
/// debug builds panic, release builds draw the slider.
#[allow(clippy::too_many_arguments)]
pub fn render_param(
    ui: &mut Ui,
    table: &NiceParamTable,
    p: ParamRef,
    render: ParamRenderType,
    setter: &ParamSetter,
    widgets: &CategoryWidgetStyles,
    width: f32,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
) -> Response {
    let param = table.param(p);
    let args = Args {
        name: table.name(p),
        as_list: matches!(param, NiceParam::Bool(_) | NiceParam::Enum(_)),
        render,
        setter,
        widgets,
        width,
        dimension,
        label_mode,
    };
    match param {
        NiceParam::Float(param) => draw(ui, param, &args),
        NiceParam::Int(param) => draw(ui, param, &args),
        NiceParam::Bool(param) => draw(ui, param, &args),
        NiceParam::Enum(param) => draw(ui, param, &args),
    }
}

/// What the widget needs besides the parameter.
struct Args<'a> {
    name: &'a str,
    /// `Text` is a combo box.
    as_list: bool,
    render: ParamRenderType,
    setter: &'a ParamSetter<'a>,
    widgets: &'a CategoryWidgetStyles,
    width: f32,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
}

fn draw<P: Param>(ui: &mut Ui, param: &P, a: &Args) -> Response {
    match a.render {
        ParamRenderType::Text if a.as_list => render_choice_list(
            ui,
            a.name,
            &param_choices(param),
            param,
            a.setter,
            a.dimension,
            a.label_mode,
            a.width,
            &a.widgets.text,
        ),
        ParamRenderType::Text => render_text_number(
            ui,
            a.name,
            param,
            a.setter,
            a.dimension,
            a.label_mode,
            a.width,
            &a.widgets.text,
        ),
        ParamRenderType::DoubleSwitch => {
            if has_two_values(param, a) {
                let left = param.normalized_value_to_string(0.0, false);
                let right = param.normalized_value_to_string(1.0, false);
                return render_switch_double(
                    ui,
                    a.name,
                    &left,
                    &right,
                    a.width,
                    param,
                    a.setter,
                    &a.widgets.switch,
                    a.dimension,
                    a.label_mode,
                );
            }
            slider(ui, param, a)
        }
        ParamRenderType::SingleSwitch => {
            if has_two_values(param, a) {
                return render_switch_led(
                    ui,
                    a.name,
                    param,
                    a.setter,
                    &a.widgets.switch,
                    a.dimension,
                    a.label_mode,
                );
            }
            slider(ui, param, a)
        }
        ParamRenderType::SliderHorizontal => slider(ui, param, a),
    }
}

/// The parameter suits a switch; panics in debug builds if not.
fn has_two_values<P: Param>(param: &P, a: &Args) -> bool {
    let two = param.step_count() == Some(1);
    debug_assert!(
        two,
        "{:?} on `{}`, which has not two values",
        a.render, a.name
    );
    two
}

fn slider<P: Param>(ui: &mut Ui, param: &P, a: &Args) -> Response {
    if a.label_mode == RenderableLabelMode::Hidden {
        render_slider_horizontal_core(ui, param, a.setter, &a.widgets.slider, a.width, false)
    } else {
        render_slider_horizontal(
            ui,
            a.name,
            param,
            a.setter,
            a.dimension,
            false,
            a.label_mode,
            a.width,
            &a.widgets.slider,
        )
    }
}
