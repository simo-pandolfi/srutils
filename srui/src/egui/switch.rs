// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Switches for a parameter with two states.
//!
//! - [`render_switch_single`]: `[label] [ON / OFF button]`;
//! - [`render_switch_led`]: `[label] [LED]`;
//! - the two-state pill: `[label] [left value] [pill] [right value]`.
//!
//! Adapted from srsynth `gui/switch_widget.rs` (`render_switch_single`,
//! `render_switch_led`, `render_switch_double`, `render_toggle_switch`,
//! `handle_switch_interaction`). The pill is shared by two widgets:
//! - [`render_switch_double`]: a parameter with two states (bool, or a
//!   two-value enum or integer), written through the host;
//! - [`render_bool_switch`]: a plain `bool` of the editor (not a parameter),
//!   without label.
//!
//! Differences from srsynth: every switch takes a [`RenderableLabelMode`], so
//! the caller can draw the label elsewhere (srsynth always draws it on the
//! left); a double-click only resets (there it also toggles).
//!
//! The value labels must be short (about three characters at the compact
//! size, such as "Off"/"On"), otherwise they overflow outwards.

use ::egui::{
    Align, Align2, FontId, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use nice_plug::params::Param;
use nice_plug::prelude::ParamSetter;

use super::label::{render_label, render_label_with_margin};
use super::led::draw_led;
use super::slot_style::SwitchStyle;
use crate::ui::{RenderableLabelMode, WidgetDimension};

/// Click: the other state. Double-click: default value. Each write is a
/// complete gesture.
pub(super) fn toggle_on_click<P: Param>(response: &Response, param: &P, setter: &ParamSetter) {
    let target = if response.double_clicked() {
        // Before clicked(): egui reports both on the second click.
        param.default_normalized_value()
    } else if response.clicked() {
        if is_on(param) { 0.0 } else { 1.0 }
    } else {
        return;
    };
    setter.begin_set_parameter(param);
    setter.set_parameter_normalized(param, target);
    setter.end_set_parameter(param);
}

fn is_on<P: Param>(param: &P) -> bool {
    param.unmodulated_normalized_value() > 0.5
}

/// On/off button (srsynth `render_switch_single`): `ON` or `OFF` on it.
///
/// - `label_mode`: [`RenderableLabelMode::Left`] draws `label` in the label
///   column; any other mode draws none.
/// - Click: the other state. Double-click: default value.
///
/// Returns the button's response.
pub fn render_switch_single<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    setter: &ParamSetter,
    style: &SwitchStyle,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
) -> Response {
    let c = &style.single_colors;
    let m = &style.single_metrics;
    let response = ui
        .horizontal(|ui| {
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
            let (response, painter) =
                ui.allocate_painter(Vec2::new(m.button_min_width, m.height), Sense::click());
            toggle_on_click(&response, param, setter);

            let (on, hovered) = (is_on(param), response.hovered());
            let fill = match (on, hovered) {
                (true, false) => c.on_fill,
                (true, true) => c.on_hover_fill,
                (false, false) => c.off_fill,
                (false, true) => c.off_hover_fill,
            };
            let border = if hovered {
                c.border_hover
            } else {
                c.border_normal
            };
            painter.rect_filled(response.rect, m.corner_radius, fill);
            painter.rect_stroke(
                response.rect,
                m.corner_radius,
                Stroke::new(m.border_width, border),
                StrokeKind::Inside,
            );
            painter.text(
                response.rect.center(),
                Align2::CENTER_CENTER,
                if on { "ON" } else { "OFF" },
                FontId::proportional(m.button_font_size),
                if on { c.text_on } else { c.text_off },
            );
            response
        })
        .inner;
    response.on_hover_text_at_pointer(tooltip(param))
}

/// LED with click to toggle (srsynth `render_switch_led`), for enable and
/// bypass flags.
///
/// `label_mode`: [`RenderableLabelMode::Left`] draws `label`, in the label
/// column or, in compact rows, in a column of its own (srsynth's
/// `label_width_led_switch`); any other mode draws none. Click and
/// double-click as [`render_switch_single`]. Returns the LED's response.
pub fn render_switch_led<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    setter: &ParamSetter,
    style: &SwitchStyle,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
) -> Response {
    /// Centers the dot on the text of the label, not on its box.
    const NUDGE_Y: f32 = 1.0;

    let m = &style.single_metrics;
    let response = ui
        .horizontal(|ui| {
            if label_mode == RenderableLabelMode::Left {
                let t = &style.text_metrics;
                if dimension == WidgetDimension::Compact {
                    render_label(
                        ui,
                        label,
                        t.label_width_led_switch,
                        t.label_height,
                        t.label_font_size,
                        Align::LEFT,
                        style.label_color,
                    );
                    ui.add_space(t.label_padding);
                } else {
                    render_label_with_margin(
                        ui,
                        label,
                        Align::LEFT,
                        style.left_margin,
                        t.label_width,
                        t,
                        dimension,
                        style.label_color,
                    );
                }
            }
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(m.led_size), Sense::click());
            toggle_on_click(&response, param, setter);

            let on = is_on(param);
            let led = &style.single_colors.led;
            draw_led(
                ui.painter(),
                rect.center() + Vec2::new(0.0, NUDGE_Y),
                m.led_radius,
                m.led_glow_alpha_weights,
                m.led_glow_radius_step,
                if on { led.led_on } else { led.led_off },
                on,
            );
            response
        })
        .inner;
    response.on_hover_text_at_pointer(tooltip(param))
}

fn tooltip<P: Param>(param: &P) -> String {
    format!("{}\n\nClick: toggle\nDouble-click: default", param.name())
}

/// The pill and its circle (srsynth `render_toggle_switch`).
fn render_toggle_switch(
    painter: &Painter,
    response: &Response,
    is_right: bool,
    dimension: WidgetDimension,
    style: &SwitchStyle,
) {
    let c = &style.double_colors;
    let m = &style.double_metrics;
    let rect = response.rect;
    let hovered = response.hovered();

    let (track_w, track_h) = if dimension == WidgetDimension::Compact {
        (m.track_width_compact, m.track_height_compact)
    } else {
        (m.track_width, m.track_height)
    };
    let track = Rect::from_center_size(rect.center(), Vec2::new(track_w, track_h));
    let bg = if hovered {
        c.track_hover
    } else {
        c.track_normal
    };
    painter.rect_filled(track, track_h / 2.0, bg);
    painter.rect_stroke(
        track,
        track_h / 2.0,
        Stroke::new(m.track_border_width, c.track_border),
        StrokeKind::Inside,
    );

    let radius = (track_h / 2.0 - 2.0).max(m.circle_radius_min);
    let x = if is_right {
        track.max.x - radius - m.circle_margin
    } else {
        track.min.x + radius + m.circle_margin
    };
    let center = Pos2::new(x, rect.center().y);

    if hovered {
        painter.circle_filled(center, radius + m.glow_radius_offset, c.circle_glow);
    }
    painter.circle_filled(
        center,
        radius,
        if hovered {
            c.circle_hover
        } else {
            c.circle_fill
        },
    );
    if radius > m.circle_highlight_threshold {
        painter.circle_filled(center, radius - m.highlight_radius_offset, c.circle_inner);
    }
}

/// `[left value] [pill] [right value]` in `widget_width` points; returns the
/// pill's response (click sense). Call it inside a horizontal row.
fn values_and_pill(
    ui: &mut Ui,
    left: &str,
    right: &str,
    is_right: bool,
    widget_width: f32,
    style: &SwitchStyle,
    dimension: WidgetDimension,
) -> Response {
    let compact = dimension == WidgetDimension::Compact;
    let (track_w, height, font_size) = if compact {
        (
            style.double_metrics.track_width_compact,
            style.single_metrics.height_compact,
            style.single_metrics.label_font_size_compact,
        )
    } else {
        (
            style.double_metrics.track_width,
            style.single_metrics.height,
            style.text_metrics.label_font_size,
        )
    };
    let active = style.double_colors.label_active;
    let inactive = style.double_colors.label_inactive;
    let (left_color, right_color) = if is_right {
        (inactive, active)
    } else {
        (active, inactive)
    };

    let value_w =
        style.toggle_value_label_width(compact, widget_width, ui.spacing().item_spacing.x);
    render_label(
        ui,
        left,
        value_w,
        height,
        font_size,
        Align::RIGHT,
        left_color,
    );
    ui.add_space(style.double_metrics.track_padding);
    let (response, painter) = ui.allocate_painter(Vec2::new(track_w, height), Sense::click());
    render_toggle_switch(&painter, &response, is_right, dimension, style);
    ui.add_space(style.double_metrics.track_padding);
    render_label(
        ui,
        right,
        value_w,
        height,
        font_size,
        Align::LEFT,
        right_color,
    );
    response
}

/// Two-state switch for a parameter (srsynth `render_switch_double`):
/// normalized value above 0.5 is the right state.
///
/// - `label_mode`: [`RenderableLabelMode::Left`] draws `label` in the label
///   column; any other mode draws none.
/// - `widget_width`: width of the values and pill, without the label.
/// - Click: the other state. Double-click: default value.
///
/// Each write is a complete gesture. Returns the pill's response.
#[allow(clippy::too_many_arguments)]
pub fn render_switch_double<P: Param>(
    ui: &mut Ui,
    label: &str,
    left_label: &str,
    right_label: &str,
    widget_width: f32,
    param: &P,
    setter: &ParamSetter,
    style: &SwitchStyle,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
) -> Response {
    let is_right = is_on(param);
    let response = ui
        .horizontal(|ui| {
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
            values_and_pill(
                ui,
                left_label,
                right_label,
                is_right,
                widget_width,
                style,
                dimension,
            )
        })
        .inner;

    toggle_on_click(&response, param, setter);
    response.on_hover_text_at_pointer(format!(
        "{}\n\nClick: {left_label} / {right_label}\nDouble-click: default",
        param.name()
    ))
}

/// Two-state switch for a plain `bool` (`true` is the right state), without
/// label. Click toggles it; the response is marked changed.
pub fn render_bool_switch(
    ui: &mut Ui,
    value: &mut bool,
    left_label: &str,
    right_label: &str,
    widget_width: f32,
    style: &SwitchStyle,
    dimension: WidgetDimension,
) -> Response {
    let mut response = ui
        .horizontal(|ui| {
            values_and_pill(
                ui,
                left_label,
                right_label,
                *value,
                widget_width,
                style,
                dimension,
            )
        })
        .inner;
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response
}
