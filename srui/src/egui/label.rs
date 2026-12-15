// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Labels and value text shared by the widgets (from srsynth `gui/widgets.rs`:
//! `render_label`, `render_label_margin`, `render_label_with_margin`,
//! `format_param_value`).

use ::egui::{Align, Align2, Color32, FontId, Pos2, Sense, Ui, vec2};
use nice_plug::params::Param;

use super::slot_metrics::TextMetrics;
use crate::ui::WidgetDimension;

/// A text of `font_size` in a rect of its own, `width` × `height`, aligned
/// left, center or right and vertically centered.
pub fn render_label(
    ui: &mut Ui,
    label: &str,
    width: f32,
    height: f32,
    font_size: f32,
    halign: Align,
    color: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let (x, align2) = match halign {
        Align::LEFT => (rect.min.x, Align2::LEFT_CENTER),
        Align::Center => (rect.center().x, Align2::CENTER_CENTER),
        Align::RIGHT => (rect.max.x, Align2::RIGHT_CENTER),
    };
    ui.painter().text(
        Pos2::new(x, rect.center().y),
        align2,
        label,
        FontId::proportional(font_size),
        color,
    );
}

/// The left margin before a label (none in compact rows), so that labels of
/// different widget kinds line up.
pub fn render_label_margin(ui: &mut Ui, left_margin: f32, dimension: WidgetDimension) {
    if dimension != WidgetDimension::Compact {
        ui.allocate_exact_size(vec2(left_margin, 0.0), Sense::hover());
    }
}

/// A parameter label in its column: left margin, label `label_width` wide,
/// padding.
#[allow(clippy::too_many_arguments)]
pub fn render_label_with_margin(
    ui: &mut Ui,
    label: &str,
    halign: Align,
    left_margin: f32,
    label_width: f32,
    text_metrics: &TextMetrics,
    dimension: WidgetDimension,
    label_color: Color32,
) {
    render_label_margin(ui, left_margin, dimension);
    let font_size = if dimension == WidgetDimension::Compact {
        text_metrics.label_font_size_compact
    } else {
        text_metrics.label_font_size
    };
    render_label(
        ui,
        label,
        label_width,
        text_metrics.label_height,
        font_size,
        halign,
        label_color,
    );
    ui.add_space(text_metrics.label_padding);
}

/// Text of the parameter's value: `to_string()` of the [`Param`], with a leading number
/// of more than 3 decimals rounded to 3 and its trailing zeros removed (a
/// plain `FloatParam` prints a raw `f32` such as `0.38000003`).
pub fn format_param_value<P: Param>(param: &P) -> String {
    let value_str = param.to_string();
    let parts: Vec<&str> = value_str.splitn(2, ' ').collect();
    if let Some(number_str) = parts.first() {
        let decimals = number_str.split_once('.').map_or(0, |(_, d)| d.len());
        if decimals <= 3 {
            return value_str;
        }
        if let Ok(value) = number_str.parse::<f32>() {
            let formatted = format!("{value:.3}");
            let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
            return if parts.len() > 1 {
                format!("{trimmed} {}", parts[1])
            } else {
                trimmed.to_string()
            };
        }
    }
    value_str
}
