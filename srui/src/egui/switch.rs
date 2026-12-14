// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Two-state pill switch: `[label] [left value] [pill] [right value]`.
//!
//! Adapted from srsynth `gui/switch_widget.rs` (`render_switch_double`,
//! `render_toggle_switch`, `handle_switch_interaction`). The drawing is shared
//! by two widgets:
//! - [`render_switch_double`]: a parameter with two states (bool, or a
//!   two-value enum or integer), written through the host;
//! - [`render_bool_switch`]: a plain `bool` of the editor (not a parameter),
//!   without label.
//!
//! Difference from srsynth: `render_switch_double` takes a
//! [`RenderableLabelMode`], so the caller can draw the label elsewhere
//! (srsynth always draws it on the left).
//!
//! The value labels must be short (about three characters at the compact
//! size, such as "Off"/"On"), otherwise they overflow outwards.

use ::egui::{Align, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};
use nice_plug::params::Param;
use nice_plug::prelude::ParamSetter;

use super::label::{render_label, render_label_with_margin};
use super::slot_style::SwitchStyle;
use crate::ui::{RenderableLabelMode, WidgetDimension};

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
    let is_right = param.unmodulated_normalized_value() > 0.5;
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

    // double_clicked() before clicked(): egui reports both on the second click.
    if response.double_clicked() {
        setter.begin_set_parameter(param);
        setter.set_parameter_normalized(param, param.default_normalized_value());
        setter.end_set_parameter(param);
    } else if response.clicked() {
        setter.begin_set_parameter(param);
        setter.set_parameter_normalized(param, if is_right { 0.0 } else { 1.0 });
        setter.end_set_parameter(param);
    }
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
