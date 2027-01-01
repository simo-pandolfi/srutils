// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Several bools as adjacent buttons, each on or off by itself (the idea of
//! srsynth's `render_switch_multi_select`, with a parameter for each button and
//! not a bit of a number: the host shows and automates one at a time).

use ::egui::{Align, Response, Sense, Ui, Vec2};
use nice_plug::prelude::{BoolParam, Param, ParamSetter};

use super::gesture;
use super::label::{render_label_margin, render_label_with_margin};
use super::segmented::{SegmentState, draw_segment};
use super::slot_style::SwitchStyle;
use crate::ui::value::Level;
use crate::ui::{RenderableLabelMode, WidgetDimension};

/// `[label] [a][b][c]`, as a segmented switch, but a click turns its own button
/// on and off and leaves the others.
///
/// - `buttons`: a parameter and its text, which is not shortened: it must fit.
/// - `levels`: how much each button that is on is heard, a color between silent
///   and full; without one, or with fewer, the color of an ordinary selection.
/// - `widget_width`, `label_mode`: as in
///   [`render_switch_segmented`](super::segmented::render_switch_segmented).
/// - No double-click: two quick clicks turn a button on and off again.
///
/// Returns the response of the row, marked changed when a value was written.
#[allow(clippy::too_many_arguments)]
pub fn render_multi_select(
    ui: &mut Ui,
    label: &str,
    buttons: &[(&BoolParam, &str)],
    levels: Option<&[Level]>,
    setter: &ParamSetter,
    label_mode: RenderableLabelMode,
    widget_width: f32,
    style: &SwitchStyle,
    dimension: WidgetDimension,
) -> Response {
    let text = &style.text_metrics;
    let m = &style.single_metrics;
    let mut changed = false;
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
            ui.spacing_mut().item_spacing.x = m.item_spacing;
            let n = buttons.len().max(1) as f32;
            let size = Vec2::new((width - m.item_spacing * (n - 1.0)) / n, m.height);
            for (i, (param, text)) in buttons.iter().enumerate() {
                let (response, painter) = ui.allocate_painter(size, Sense::click());
                let on = param.value();
                if response.clicked() {
                    gesture::set_once(*param, setter, f32::from(!on));
                    changed = true;
                }
                let level = levels.and_then(|l| l.get(i)).map(|l| l.level);
                let state = match level {
                    _ if !on => SegmentState::Off,
                    None => SegmentState::On,
                    Some(level) => SegmentState::Level(level),
                };
                let hovered = response.hovered();
                draw_segment(&painter, response.rect, text, state, hovered, style);
                response.on_hover_text_at_pointer(format!(
                    "{}: {}\n\nClick: on / off",
                    param.name(),
                    if on { "on" } else { "off" },
                ));
            }
        })
        .response;
    if changed {
        row.mark_changed();
        // Where egui repaints only on demand, the new value is drawn at once.
        ui.ctx().request_repaint();
    }
    row
}
