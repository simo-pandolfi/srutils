// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A parameter drawn by key (03/D32-A, D33-A): the widget of its
//! [`ParamRenderType`], for whatever nice-plug type the parameter has, with no
//! `unsafe` for the caller (srsynth: `render_param_widget`).

use egui::{Response, Ui};
use nice_plug::prelude::{BoolParam, Param, ParamSetter};
use srparams::nice::{NiceParam, NiceParamTable};
use srparams::{ParamReader, ParamRef};

use crate::egui::gesture::is_bipolar;
use crate::egui::knob::{KnobSize, knob};
use crate::egui::segmented::switch_segmented;
use crate::egui::slider::{labelled, slider_core};
use crate::egui::slider_vertical::slider_vertical;
use crate::egui::slot_style::CategoryWidgetStyles;
use crate::egui::switch::{render_switch_double, render_switch_led};
use crate::egui::text::{choice_list, param_choices, text_number, text_number_with_bool};
use crate::ui::view::{ChoiceView, ParamView};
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
/// - [`ParamRenderType::SliderVertical`]: the slider, its value and, with
///   `label_mode` `Left` or `Below`, its label; `width` is the width of the cell.
/// - [`ParamRenderType::KnobSmall`], [`ParamRenderType::KnobMedium`],
///   [`ParamRenderType::KnobLarge`]: the knob, its value and, with `label_mode`
///   `Above`, `Left` (both above) or `Below`, its label; `width` is the width of
///   the cell.
/// - [`ParamRenderType::DoubleSwitch`]: the switch, with the parameter's own
///   texts of its two values on the sides (`Off` / `On` for a `BoolParam`).
/// - [`ParamRenderType::SingleSwitch`]: the LED; `width` is not used.
/// - [`ParamRenderType::Segmented`]: a button for each of the parameter's own
///   texts; with `label_mode` `Nospace` they take the label's column too.
///
/// A switch on a parameter that has not two values, or segments on a continuous
/// one, are programming errors: debug builds panic, release builds draw the
/// slider.
///
/// The fill of a slider or knob starts at the default value when the range of a float or
/// integer goes from negative to positive values, otherwise at the left end (as
/// in srsynth).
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
    let args = Args {
        name: table.name(p),
        enable: None,
        render,
        setter,
        widgets,
        width,
        dimension,
        label_mode,
        choices: &[],
        hidden: &[],
        value_text: None,
    };
    draw(ui, table.param(p), &args)
}

/// [`render_param`] with an enable parameter (srsynth
/// `render_param_widget_with_bool`), such as an amount of modulation and its
/// switch.
///
/// - Slider: right click switches `enable`; grey while it is off.
/// - Knob: LED at its center, a click switches `enable`; grey while it is off.
/// - `Text` of a float or an integer: the on/off button of `enable` between
///   the label and the number, if there is a label.
/// - Other ways to draw: `enable` is not shown, as in srsynth.
///
/// `enable` must be a `BoolParam`: otherwise debug builds panic and release
/// builds draw the parameter without it.
#[allow(clippy::too_many_arguments)]
pub fn render_param_with_bool(
    ui: &mut Ui,
    table: &NiceParamTable,
    p: ParamRef,
    enable: ParamRef,
    render: ParamRenderType,
    setter: &ParamSetter,
    widgets: &CategoryWidgetStyles,
    width: f32,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
) -> Response {
    let enable = match table.param(enable) {
        NiceParam::Bool(b) => Some(b),
        _ => {
            debug_assert!(false, "`{}` is not a bool", table.name(enable));
            None
        }
    };
    let args = Args {
        name: table.name(p),
        enable,
        render,
        setter,
        widgets,
        width,
        dimension,
        label_mode,
        choices: &[],
        hidden: &[],
        value_text: None,
    };
    draw(ui, table.param(p), &args)
}

/// Draws a parameter of a [`View`](crate::ui::view::View), with the label, the
/// enable parameter, the texts of the choices and the way to draw of the
/// layout: [`render_param`], or [`render_param_with_bool`] if it has an enable
/// parameter. `widgets` are those of its role.
pub fn render_param_view(
    ui: &mut Ui,
    table: &NiceParamTable,
    p: &ParamView,
    setter: &ParamSetter,
    widgets: &CategoryWidgetStyles,
    width: f32,
    dimension: WidgetDimension,
) -> Response {
    // `Layout::resolve` gives only bools.
    let enable = p.enable.and_then(|e| match table.param(e) {
        NiceParam::Bool(b) => Some(b),
        _ => None,
    });
    let args = Args {
        name: &p.label,
        enable,
        render: p.render,
        setter,
        widgets,
        width,
        dimension,
        label_mode: p.label_mode,
        choices: &p.choices,
        hidden: &p.hidden_choices,
        value_text: p.value_text.as_deref(),
    };
    draw(ui, table.param(p.param), &args)
}

/// The parameter with its type: what the type alone decides is settled here.
fn draw(ui: &mut Ui, param: NiceParam, args: &Args) -> Response {
    match param {
        NiceParam::Float(p) => {
            let bipolar = is_bipolar(p.preview_plain(0.0), p.preview_plain(1.0));
            draw_as(ui, p, Kind::Number { bipolar }, args)
        }
        NiceParam::Int(p) => {
            let bipolar = is_bipolar(p.preview_plain(0.0) as f32, p.preview_plain(1.0) as f32);
            draw_as(ui, p, Kind::Number { bipolar }, args)
        }
        NiceParam::Bool(p) => draw_as(ui, p, Kind::Choice, args),
        NiceParam::Enum(p) => draw_as(ui, p, Kind::Choice, args),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Float or integer.
    Number {
        /// Negative and positive values.
        bipolar: bool,
    },
    /// Enum or bool.
    Choice,
}

/// What the widget needs besides the parameter.
struct Args<'a> {
    name: &'a str,
    enable: Option<&'a BoolParam>,
    render: ParamRenderType,
    setter: &'a ParamSetter<'a>,
    widgets: &'a CategoryWidgetStyles,
    width: f32,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    /// Those of the layout; empty for the parameter's own.
    choices: &'a [ChoiceView],
    /// Indices of those not shown.
    hidden: &'a [usize],
    /// Instead of the parameter's own text.
    value_text: Option<&'a str>,
}

impl Args<'_> {
    /// Index and text of the choices of `param`.
    fn choices<P: Param>(&self, param: &P) -> Vec<(usize, String)> {
        if self.choices.is_empty() {
            return param_choices(param);
        }
        let texts = self.choices.iter().map(|c| c.text.clone());
        texts.enumerate().collect()
    }

    fn hint(&self, index: usize) -> Option<&str> {
        self.choices.get(index)?.hint.as_deref()
    }
}

fn draw_as<P: Param>(ui: &mut Ui, param: &P, kind: Kind, a: &Args) -> Response {
    match a.render {
        ParamRenderType::Text if kind == Kind::Choice => choice_list(
            ui,
            a.name,
            &a.choices(param),
            a.hidden,
            |i| a.hint(i),
            param,
            a.setter,
            a.dimension,
            a.label_mode,
            a.width,
            &a.widgets.text,
        ),
        ParamRenderType::Text => match a.enable {
            Some(enable) => text_number_with_bool(
                ui,
                a.name,
                param,
                enable,
                a.setter,
                a.dimension,
                a.label_mode,
                a.width,
                a.value_text,
                &a.widgets.text,
                &a.widgets.switch,
            ),
            None => text_number(
                ui,
                a.name,
                param,
                a.setter,
                a.dimension,
                a.label_mode,
                a.width,
                a.value_text,
                &a.widgets.text,
            ),
        },
        ParamRenderType::DoubleSwitch => {
            if has_two_values(param, a) {
                let text = |i: usize| match a.choices.get(i) {
                    Some(choice) => choice.text.clone(),
                    None => param.normalized_value_to_string(i as f32, false),
                };
                let (left, right) = (text(0), text(1));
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
            slider(ui, param, kind, a)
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
            slider(ui, param, kind, a)
        }
        ParamRenderType::SliderHorizontal => slider(ui, param, kind, a),
        ParamRenderType::Segmented => {
            if param.step_count().is_some() {
                let mut choices = a.choices(param);
                choices.retain(|(i, _)| !a.hidden.contains(i));
                return switch_segmented(
                    ui,
                    a.name,
                    &choices,
                    |i| a.hint(i),
                    param,
                    a.setter,
                    a.label_mode,
                    a.width,
                    &a.widgets.switch,
                    a.dimension,
                );
            }
            debug_assert!(false, "Segmented on `{}`, which is continuous", a.name);
            slider(ui, param, kind, a)
        }
        ParamRenderType::KnobSmall => draw_knob(ui, param, KnobSize::Small, kind, a),
        ParamRenderType::KnobMedium => draw_knob(ui, param, KnobSize::Medium, kind, a),
        ParamRenderType::KnobLarge => draw_knob(ui, param, KnobSize::Large, kind, a),
        ParamRenderType::SliderVertical => slider_vertical(
            ui,
            a.name,
            param,
            a.enable,
            a.setter,
            kind == Kind::Number { bipolar: true },
            a.label_mode,
            a.width,
            a.value_text,
            &a.widgets.slider,
        ),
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

fn slider<P: Param>(ui: &mut Ui, param: &P, kind: Kind, a: &Args) -> Response {
    let bipolar = kind == Kind::Number { bipolar: true };
    let style = &a.widgets.slider;
    let core = |ui: &mut Ui| {
        slider_core(
            ui,
            param,
            a.enable,
            a.setter,
            style,
            a.width,
            bipolar,
            a.value_text,
        )
    };
    if a.label_mode == RenderableLabelMode::Hidden {
        return core(ui);
    }
    labelled(ui, a.name, a.label_mode, a.dimension, style, core)
}

fn draw_knob<P: Param>(ui: &mut Ui, param: &P, size: KnobSize, kind: Kind, a: &Args) -> Response {
    knob(
        ui,
        a.name,
        param,
        a.enable,
        a.setter,
        size,
        kind == Kind::Number { bipolar: true },
        a.label_mode,
        a.width,
        a.value_text,
        &a.widgets.knob,
    )
}
