// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Segmented switch: the values of a stepped parameter as adjacent buttons,
//! `[label] [a][b][c]`, for two to six values.
//!
//! Adapted from srsynth `gui/switch_widget.rs`
//! (`render_switch_segmented_filtered`, `draw_segment_button`). Differences:
//! - the buttons fill `widget_width` exactly;
//! - [`RenderableLabelMode::Hidden`] reserves no space for the label, as in the
//!   other widgets of srui (srsynth leaves the column empty);
//! - the corners show what is behind the switch (srsynth fills them with the
//!   color of the window, which differs from that of a sub-section).

use ::egui::{
    Align, Align2, CornerRadius, FontId, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};
use nice_plug::params::Param;
use nice_plug::prelude::ParamSetter;

use super::gesture;
use super::label::{render_label_margin, render_label_with_margin};
use super::slot_style::SwitchStyle;
use super::text::{choice_normalized, current_choice};
use crate::ui::{RenderableLabelMode, WidgetDimension};

/// Segmented switch of a stepped parameter (srsynth
/// `render_switch_segmented_filtered`).
///
/// - `choices`: index of the value and its text, in the order shown
///   ([`param_choices`](super::text::param_choices), or a part of it). The
///   texts are not shortened: they must fit.
/// - `widget_width`: width of the buttons, without the label.
/// - `label_mode`: [`RenderableLabelMode::Left`] draws `label` in its column;
///   [`RenderableLabelMode::Nospace`] draws none and gives its column to the
///   buttons; any other mode draws none and adds no space.
/// - Click: that value. Double-click: default value.
///
/// Returns the response of the row, marked changed when a value was written.
#[allow(clippy::too_many_arguments)]
pub fn render_switch_segmented<P: Param>(
    ui: &mut Ui,
    label: &str,
    choices: &[(usize, String)],
    param: &P,
    setter: &ParamSetter,
    label_mode: RenderableLabelMode,
    widget_width: f32,
    style: &SwitchStyle,
    dimension: WidgetDimension,
) -> Response {
    let before = param.unmodulated_normalized_value();
    let text = &style.text_metrics;
    let m = &style.single_metrics;
    let mut row = ui
        .horizontal(|ui| {
            let mut width = widget_width;
            match label_mode {
                RenderableLabelMode::Left => render_label_with_margin(
                    ui,
                    label,
                    Align::LEFT,
                    style.left_margin,
                    text.label_width,
                    text,
                    dimension,
                    style.label_color,
                ),
                RenderableLabelMode::Nospace => {
                    render_label_margin(ui, style.left_margin, dimension);
                    // The label, its padding and the space egui puts after it.
                    width += text.label_width + text.label_padding + ui.spacing().item_spacing.x;
                }
                _ => {}
            }
            if choices.is_empty() {
                return;
            }

            ui.spacing_mut().item_spacing.x = m.item_spacing;
            let n = choices.len() as f32;
            let button = Vec2::new((width - m.item_spacing * (n - 1.0)) / n, m.height);
            let steps = param.step_count().unwrap_or(0);
            // The value of this frame, for every button alike; a click shows
            // on the next one.
            let current = current_choice(param);
            for (index, text) in choices {
                let (response, painter) = ui.allocate_painter(button, Sense::click());
                // double_clicked() before clicked(): egui reports both on the
                // second click.
                if response.double_clicked() {
                    gesture::reset(param, setter);
                } else if response.clicked() {
                    gesture::set_once(param, setter, choice_normalized(*index, steps));
                }
                draw_segment(
                    &painter,
                    response.rect,
                    text,
                    *index == current,
                    response.hovered(),
                    style,
                );
                response.on_hover_text_at_pointer(format!(
                    "{}: {text}\n\nClick: select\nDouble-click: default",
                    param.name()
                ));
            }
        })
        .response;
    if param.unmodulated_normalized_value() != before {
        row.mark_changed();
        // Where egui repaints only on demand, the new value is drawn at once.
        ui.ctx().request_repaint();
    }
    row
}

fn draw_segment(
    painter: &Painter,
    rect: Rect,
    text: &str,
    selected: bool,
    hovered: bool,
    style: &SwitchStyle,
) {
    let c = &style.segment_colors;
    let m = &style.single_metrics;
    let rounding = CornerRadius::same(m.corner_radius as u8);
    let fill = match (selected, hovered) {
        (true, false) => c.selected_fill,
        (true, true) => c.selected_hover,
        (false, false) => c.normal_fill,
        (false, true) => c.normal_hover,
    };
    painter.rect_filled(rect, rounding, fill);
    painter.rect_stroke(
        rect,
        rounding,
        Stroke::new(m.border_width, c.border),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(m.segment_font_size),
        if selected {
            c.text_selected
        } else {
            c.text_normal
        },
    );
}
