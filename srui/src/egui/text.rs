// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Text widgets, the default way to draw a parameter
//! ([`ParamRenderType::Text`](crate::ui::ParamRenderType::Text)):
//!
//! - [`render_text_number`]: `[label] [−] value [+]`, for a float or an
//!   integer;
//! - [`render_choice_list`]: `[label] [combo box]`, for an enum or a bool.
//!
//! Adapted from srsynth `gui/widgets.rs` (`render_text_param_impl`,
//! `render_choice_list`). Differences:
//! - a bool is a combo box of its two texts and an integer has the `−` and `+`
//!   buttons, one step per click (srsynth: single switch and combo box);
//! - the wheel writes inside gestures, accumulates what is below one step of a
//!   stepped parameter, works with Shift (which egui turns into a horizontal
//!   scroll) and does not scroll the area around the widget;
//! - double-click on the value works (srsynth looked for it on a rect that
//!   senses only hovering);
//! - a float whose step is larger than the 1 % of a click moves by its step.

use ::egui::{
    Align, Button, Color32, ComboBox, Direction, Label, Layout, Response, RichText, Sense,
    TextStyle, Ui, UiBuilder, vec2,
};
use nice_plug::params::{BoolParam, Param};
use nice_plug::prelude::ParamSetter;

use super::gesture::{reset, set_once, snapped};
use super::label::{render_label_with_margin, shown_value};
use super::slot_style::{SwitchStyle, TextParamStyle};
use super::switch::render_switch_single;
use crate::ui::{RenderableLabelMode, WidgetDimension};

/// Normalized change of a continuous parameter per click on `−` or `+`.
const STEP: f32 = 0.01;
/// The same with Shift held.
const STEP_FINE: f32 = 0.001;
/// Wheel travel (points) that gives a continuous parameter one [`STEP`].
const WHEEL_POINTS_PER_STEP: f32 = 100.0;
/// Wheel travel (points) that moves a stepped parameter by one step: one notch
/// of a common mouse.
const WHEEL_POINTS_PER_VALUE: f32 = 40.0;
/// Narrowest value field.
const VALUE_MIN_WIDTH: f32 = 24.0;
/// Around the value text, when the text decides the width of the field.
const VALUE_PADDING: f32 = 8.0;

fn render_row_label(
    ui: &mut Ui,
    label: &str,
    label_mode: RenderableLabelMode,
    style: &TextParamStyle,
    dimension: WidgetDimension,
) {
    if label_mode == RenderableLabelMode::Left {
        render_label_with_margin(
            ui,
            label,
            Align::LEFT,
            style.left_margin,
            style.text_metrics.label_width,
            &style.text_metrics,
            dimension,
            style.label_color,
        );
    }
}

/// Pads the number of `s` to at least `min` decimals ("0.5" → "0.50"), keeping
/// a one-word unit. A text that is not a number with at most one word after it
/// (such as "523 Hz · C5 +0 c") is returned as it is.
pub fn pad_decimals(s: String, min: usize) -> String {
    let (num, unit) = match s.split_once(' ') {
        Some((n, u)) => (n, Some(u)),
        None => (s.as_str(), None),
    };
    if num.parse::<f64>().is_err() || unit.is_some_and(|u| u.contains(char::is_whitespace)) {
        return s;
    }
    let decimals = num.split_once('.').map_or(0, |(_, d)| d.len());
    if decimals >= min {
        return s;
    }
    let point = if num.contains('.') { "" } else { "." };
    let zeros = "0".repeat(min - decimals);
    match unit {
        Some(u) => format!("{num}{point}{zeros} {u}"),
        None => format!("{num}{point}{zeros}"),
    }
}

/// Normalized value after one click on `+` (`up`) or `−`.
fn stepped<P: Param>(param: &P, up: bool, fine: bool) -> f32 {
    let current = param.unmodulated_normalized_value();
    let own_step = || {
        if up {
            param.next_normalized_step(current, fine)
        } else {
            param.previous_normalized_step(current, fine)
        }
    };
    if param.step_count().is_some() {
        return own_step();
    }
    let step = if fine { STEP_FINE } else { STEP };
    let target = snapped(param, if up { current + step } else { current - step });
    // A step size larger than the click: one step of the parameter.
    if target == current {
        own_step()
    } else {
        target
    }
}

/// `[label] [ON / OFF] [−] value [+]`: as [`render_text_number`], with the
/// button of an enable parameter before the number (srsynth
/// `render_text_param_impl` with `bool_param`).
///
/// The button is there only with the label ([`RenderableLabelMode::Left`]), as
/// in srsynth: without it the row is for a cell too small for a button. `width`
/// includes the button.
#[allow(clippy::too_many_arguments)]
pub fn render_text_number_with_bool<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    enable: &BoolParam,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &TextParamStyle,
    switch_style: &SwitchStyle,
) -> Response {
    text_number_with_bool(
        ui,
        label,
        param,
        enable,
        setter,
        dimension,
        label_mode,
        width,
        None,
        style,
        switch_style,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn text_number_with_bool<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    enable: &BoolParam,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    width: f32,
    value_text: Option<&str>,
    style: &TextParamStyle,
    switch_style: &SwitchStyle,
) -> Response {
    if label_mode != RenderableLabelMode::Left {
        return text_number(
            ui, label, param, setter, dimension, label_mode, width, value_text, style,
        );
    }
    ui.horizontal(|ui| {
        render_switch_single(
            ui,
            label,
            enable,
            setter,
            switch_style,
            dimension,
            label_mode,
        );
        let m = &switch_style.single_metrics;
        ui.add_space(m.param_gap);
        // The button, its gap and the space egui puts after it.
        let used = m.button_min_width + m.param_gap + ui.spacing().item_spacing.x;
        text_number(
            ui,
            label,
            param,
            setter,
            dimension,
            RenderableLabelMode::Hidden,
            width - used,
            value_text,
            style,
        )
    })
    .inner
}

/// `[label] [−] value [+]` (srsynth `render_text_param_impl`, continuous
/// parameters).
///
/// - `−`, `+`: 1 % of the travel, 0.1 % with Shift; one step for a stepped
///   parameter.
/// - Wheel on the value: as above, in smaller amounts for a continuous
///   parameter.
/// - Double-click on the value: default value.
///
/// `width`: room for the buttons and the value, without the label. The value
/// field is as wide as `style.value_width`, or more for a longer text, if
/// there is room. `label_mode`: [`RenderableLabelMode::Left`] draws `label`;
/// any other mode draws none.
///
/// Returns the response of the row, marked changed when a value was written.
#[allow(clippy::too_many_arguments)]
pub fn render_text_number<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &TextParamStyle,
) -> Response {
    text_number(
        ui, label, param, setter, dimension, label_mode, width, None, style,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn text_number<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    width: f32,
    value_text: Option<&str>,
    style: &TextParamStyle,
) -> Response {
    let before = param.unmodulated_normalized_value();
    let mut row = ui
        .horizontal(|ui| {
            let compact = dimension == WidgetDimension::Compact;
            let button = if compact {
                style.button_metrics.button_size_compact
            } else {
                ui.spacing().interact_size.y
            };
            // Every widget of the row is centered on the same axis.
            ui.set_height(button.max(style.text_metrics.label_height));
            render_row_label(ui, label, label_mode, style, dimension);

            let fine = ui.input(|i| i.modifiers.shift);
            if step_button(ui, "−", button, compact, style).clicked() {
                set_once(param, setter, stepped(param, false, fine));
            }
            value_field(ui, param, setter, width, button, value_text, style);
            if step_button(ui, "+", button, compact, style).clicked() {
                set_once(param, setter, stepped(param, true, fine));
            }
        })
        .response;
    if param.unmodulated_normalized_value() != before {
        row.mark_changed();
    }
    row
}

fn step_button(
    ui: &mut Ui,
    label: &str,
    size: f32,
    compact: bool,
    style: &TextParamStyle,
) -> Response {
    let m = &style.button_metrics;
    let mut text = RichText::new(label);
    let (padding, height) = if compact {
        text = text.size(m.button_font_size_compact).strong();
        let padding = m.button_padding_compact;
        (padding, m.button_font_size_compact + 2.0 * padding)
    } else {
        (m.button_padding, size)
    };
    // In a child of a fixed size: a button taller than its place would push
    // down the rest of the row.
    let (rect, _) = ui.allocate_exact_size(vec2(size, height), Sense::hover());
    let mut ui = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .id_salt(label)
            .layout(Layout::centered_and_justified(Direction::LeftToRight)),
    );
    ui.spacing_mut().button_padding = vec2(padding, 0.0);
    ui.spacing_mut().interact_size = rect.size();
    ui.add(Button::new(text))
}

fn number_text<P: Param>(param: &P, value_text: Option<&str>) -> String {
    let text = shown_value(param, value_text);
    if value_text.is_none() && param.step_count().is_none() {
        pad_decimals(text, 2)
    } else {
        text
    }
}

#[allow(clippy::too_many_arguments)]
fn value_field<P: Param>(
    ui: &mut Ui,
    param: &P,
    setter: &ParamSetter,
    width: f32,
    button: f32,
    value_text: Option<&str>,
    style: &TextParamStyle,
) {
    let font_size = style.text_metrics.label_font_size;
    let font = ::egui::FontId {
        size: font_size,
        ..TextStyle::Body.resolve(ui.style())
    };
    let text_width = ui
        .painter()
        .layout_no_wrap(number_text(param, value_text), font, Color32::WHITE)
        .size()
        .x;
    let room = width - 2.0 * (button + ui.spacing().item_spacing.x);
    let field_width = room
        .min(style.value_width.max(text_width + VALUE_PADDING))
        .max(VALUE_MIN_WIDTH);
    let (rect, response) = ui.allocate_exact_size(
        vec2(field_width, style.text_metrics.label_height),
        Sense::click(),
    );

    if response.hovered() {
        wheel(ui, &response, param, setter);
    }
    if response.double_clicked() {
        reset(param, setter);
    }

    // After the interaction: the new value in the same frame.
    ui.put(
        rect,
        Label::new(
            RichText::new(number_text(param, value_text))
                .size(font_size)
                .color(style.value_color),
        )
        .halign(Align::Center)
        .truncate()
        .selectable(false),
    );
    response.on_hover_text_at_pointer(format!(
        "{}\n\nMouse wheel: adjust\nShift: fine\nDouble-click: default",
        param.name()
    ));
}

/// Wheel on the value. What has not yet moved a stepped parameter stays in
/// egui's memory, under the id of the field.
fn wheel<P: Param>(ui: &Ui, response: &Response, param: &P, setter: &ParamSetter) {
    let (points, fine) = ui.input_mut(|i| {
        // With Shift egui turns a vertical scroll into a horizontal one.
        let axis = usize::from(!i.modifiers.shift);
        let points = i.smooth_scroll_delta[axis];
        // Consumed: a scroll area around the widget stays where it is.
        i.smooth_scroll_delta[axis] = 0.0;
        (points, i.modifiers.shift)
    });
    if points == 0.0 {
        return;
    }
    let delta = match param.step_count() {
        Some(steps) => points / WHEEL_POINTS_PER_VALUE / steps.max(1) as f32,
        None => points / WHEEL_POINTS_PER_STEP * if fine { STEP_FINE } else { STEP },
    };
    let rest_id = response.id.with("wheel_rest");
    let current = param.unmodulated_normalized_value();
    let rest = ui.data(|d| d.get_temp::<f32>(rest_id)).unwrap_or(0.0);
    let target = (current + rest + delta).clamp(0.0, 1.0);
    let reached = snapped(param, target);
    set_once(param, setter, reached);
    ui.data_mut(|d| d.insert_temp(rest_id, target - reached));
}

/// Index and text of every value of a stepped parameter, from the parameter
/// itself; empty for a continuous one. The caller may drop or rename entries
/// before giving them to [`render_choice_list`].
pub fn param_choices<P: Param>(param: &P) -> Vec<(usize, String)> {
    let Some(steps) = param.step_count() else {
        return Vec::new();
    };
    (0..=steps)
        .map(|i| {
            let text = param.normalized_value_to_string(choice_normalized(i, steps), true);
            (i, text)
        })
        .collect()
}

/// Normalized value of choice `index` of a parameter with `steps` steps.
pub(crate) fn choice_normalized(index: usize, steps: usize) -> f32 {
    index as f32 / steps.max(1) as f32
}

/// Index of the current value of a stepped parameter.
pub(crate) fn current_choice<P: Param>(param: &P) -> usize {
    let steps = param.step_count().unwrap_or(0);
    (param.unmodulated_normalized_value() * steps as f32).round() as usize
}

/// `[label] [combo box]` for a stepped parameter (srsynth
/// `render_choice_list`).
///
/// - `choices`: index of the value and its text, in the order shown
///   ([`param_choices`], or a part of it).
/// - `width`: width of the combo box, without the label.
/// - `label_mode`: [`RenderableLabelMode::Left`] draws `label`; any other mode
///   draws none.
///
/// Returns the response of the closed combo box, marked changed when a value
/// was written.
#[allow(clippy::too_many_arguments)]
pub fn render_choice_list<P: Param>(
    ui: &mut Ui,
    label: &str,
    choices: &[(usize, String)],
    param: &P,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &TextParamStyle,
) -> Response {
    choice_list(
        ui,
        label,
        choices,
        &[],
        |_| None,
        param,
        setter,
        dimension,
        label_mode,
        width,
        style,
    )
}

/// [`render_choice_list`] with what the pointer says of a choice, by its index,
/// and the indices of the `hidden` ones: not in the list, but the closed combo
/// box has the text of the current one.
#[allow(clippy::too_many_arguments)]
pub(super) fn choice_list<'a, P: Param>(
    ui: &mut Ui,
    label: &str,
    choices: &[(usize, String)],
    hidden: &[usize],
    hint: impl Fn(usize) -> Option<&'a str>,
    param: &P,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &TextParamStyle,
) -> Response {
    let font_size = style.combo_font_size;
    let before = param.unmodulated_normalized_value();
    let mut response = ui
        .horizontal(|ui| {
            render_row_label(ui, label, label_mode, style, dimension);

            let steps = param.step_count().unwrap_or(0);
            let current = current_choice(param);
            let current_text = choices
                .iter()
                .find(|(i, _)| *i == current)
                .map_or_else(|| param.to_string(), |(_, t)| t.clone());

            let shown = || choices.iter().filter(|(i, _)| !hidden.contains(i));
            // The number of choices is part of the id: egui keeps the height of
            // the popup per id, and a list that grows would stay cut.
            let id = (param.name(), shown().count());
            ui.scope(|ui| {
                if dimension == WidgetDimension::Compact {
                    let p = style.button_metrics.button_padding_compact;
                    ui.spacing_mut().button_padding = vec2(p, p);
                }
                ComboBox::from_id_salt(id)
                    .selected_text(RichText::new(current_text).size(font_size))
                    .width(width)
                    .truncate()
                    .show_ui(ui, |ui| {
                        for (i, text) in shown() {
                            let text = RichText::new(text).size(font_size);
                            let mut row = ui.selectable_label(*i == current, text);
                            if let Some(hint) = hint(*i) {
                                row = row.on_hover_text_at_pointer(hint);
                            }
                            if row.clicked() {
                                set_once(param, setter, choice_normalized(*i, steps));
                            }
                        }
                    })
                    .response
            })
            .inner
        })
        .inner;
    if param.unmodulated_normalized_value() != before {
        response.mark_changed();
    }
    response.on_hover_text_at_pointer(param.name())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nice_plug::prelude::*;

    #[test]
    fn decimals_are_padded_only_on_a_number() {
        for (s, expected) in [
            ("0.5", "0.50"),
            ("5", "5.00"),
            ("-3.25 dB", "-3.25 dB"),
            ("7 Hz", "7.00 Hz"),
            ("0.125", "0.125"),
            ("Saw", "Saw"),
            ("523 Hz · C5 +0 c", "523 Hz · C5 +0 c"),
        ] {
            assert_eq!(pad_decimals(s.to_string(), 2), expected);
        }
    }

    #[test]
    fn a_click_moves_one_percent_or_one_step() {
        let unit = FloatRange::Linear { min: 0.0, max: 1.0 };
        let free = FloatParam::new("Free", 0.5, unit);
        assert!((stepped(&free, true, false) - 0.51).abs() < 1e-6);
        assert!((stepped(&free, false, true) - 0.499).abs() < 1e-6);

        // A step of 0.1 swallows 1 %: the parameter moves by its own step.
        let coarse = FloatParam::new("Coarse", 0.5, unit).with_step_size(0.1);
        assert!((stepped(&coarse, true, false) - 0.6).abs() < 1e-6);
        assert!((stepped(&coarse, false, false) - 0.4).abs() < 1e-6);

        let int = IntParam::new("Int", 3, IntRange::Linear { min: 0, max: 10 });
        assert!((stepped(&int, true, false) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn choices_are_the_texts_of_the_parameter() {
        let on = BoolParam::new("On", false);
        let choices = param_choices(&on);
        assert_eq!(choices, [(0, "Off".to_string()), (1, "On".to_string())]);
        let unit = FloatRange::Linear { min: 0.0, max: 1.0 };
        assert!(param_choices(&FloatParam::new("Free", 0.5, unit)).is_empty());
    }
}
