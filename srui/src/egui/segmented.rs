// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Segmented switch: the values of a stepped parameter as adjacent buttons,
//! `[label] [a][b][c]`, for two to six values; [`render_segment_grid`] puts
//! them on several rows, for more values or longer texts.
//!
//! Adapted from srsynth `gui/switch_widget.rs`
//! (`render_switch_segmented_filtered`, `draw_segment_button`). Differences:
//! - the buttons fill `widget_width` exactly;
//! - [`RenderableLabelMode::Hidden`] reserves no space for the label, as in the
//!   other widgets of srui (srsynth leaves the column empty);
//! - the corners show what is behind the switch (srsynth fills them with the
//!   color of the window, which differs from that of a sub-section).

use std::sync::Arc;

use ::egui::text::{LayoutJob, TextWrapping};
use ::egui::{
    Align, Align2, Color32, CornerRadius, FontId, Galley, Painter, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};
use nice_plug::params::Param;
use nice_plug::prelude::ParamSetter;

use super::color::oklch_adjust;
use super::gesture;
use super::label::{render_label_margin, render_label_with_margin};
use super::slot_metrics::SingleSwitchMetrics;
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
    switch_segmented(
        ui,
        label,
        choices,
        |_| None,
        param,
        setter,
        label_mode,
        widget_width,
        style,
        dimension,
    )
}

/// [`render_switch_segmented`] with what the pointer says of a choice, by its index.
#[allow(clippy::too_many_arguments)]
pub(super) fn switch_segmented<'a, P: Param>(
    ui: &mut Ui,
    label: &str,
    choices: &[(usize, String)],
    hint: impl Fn(usize) -> Option<&'a str>,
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
                    SegmentState::selected(*index == current),
                    response.hovered(),
                    style,
                );
                let hint = hint(*index).map(|h| format!("\n{h}")).unwrap_or_default();
                response.on_hover_text_at_pointer(format!(
                    "{}: {text}{hint}\n\nClick: select\nDouble-click: default",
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

/// Around the text of a button of [`render_segment_grid`], left and right.
const GRID_TEXT_PADDING: f32 = 4.0;

/// The values of a stepped parameter as buttons on as many rows as they need
/// (not in srsynth).
///
/// - `choices`: as in [`render_switch_segmented`]; a project leaves out the
///   values that mean nothing.
/// - `width`: width of a full row. Every button has the same width, and a row
///   has as many as the widest text allows. A text wider than `width` is cut
///   and ends with "…"; the pointer shows it whole.
/// - Click: that value. No double-click: on a list of many values two quick
///   clicks would jump to the default.
///
/// A value that is not in `choices` leaves every button off.
///
/// Returns the response of the grid, marked changed when a value was written.
pub fn render_segment_grid<P: Param>(
    ui: &mut Ui,
    choices: &[(usize, String)],
    param: &P,
    setter: &ParamSetter,
    width: f32,
    style: &SwitchStyle,
) -> Response {
    let steps = param.step_count().unwrap_or(0);
    let current = current_choice(param);
    let current = choices.iter().position(|(index, _)| *index == current);
    let texts: Vec<&str> = choices.iter().map(|(_, text)| text.as_str()).collect();
    let hint = |i: usize| format!("{}: {}", param.name(), texts[i]);
    let (mut grid, clicked) = segment_grid(ui, &texts, hint, current, false, width, style);
    if let Some(i) = clicked {
        let before = param.unmodulated_normalized_value();
        gesture::set_once(param, setter, choice_normalized(choices[i].0, steps));
        if param.unmodulated_normalized_value() != before {
            grid.mark_changed();
            ui.ctx().request_repaint();
        }
    }
    grid
}

/// The buttons of [`render_segment_grid`], `current` lit; the one clicked in this
/// frame.
///
/// - `hint`: what the pointer says of each.
/// - `even`: more rows than one are about as long, instead of full but the last.
pub(super) fn segment_grid(
    ui: &mut Ui,
    texts: &[&str],
    hint: impl Fn(usize) -> String,
    current: Option<usize>,
    even: bool,
    width: f32,
    style: &SwitchStyle,
) -> (Response, Option<usize>) {
    let m = &style.single_metrics;
    let gap = m.item_spacing;
    let texts: Vec<_> = texts
        .iter()
        .map(|text| segment_text(ui, text, width - 2.0 * GRID_TEXT_PADDING, m))
        .collect();
    let widest = texts.iter().map(|t| t.size().x).fold(0.0, f32::max);
    let columns = ((width + gap) / (widest + 2.0 * GRID_TEXT_PADDING + gap)).floor();
    let mut columns = (columns as usize).clamp(1, texts.len().max(1));
    let rows = texts.len().div_ceil(columns);
    if even {
        columns = texts.len().div_ceil(rows.max(1)).max(1);
    }
    let button = Vec2::new(
        (width - gap * (columns - 1) as f32) / columns as f32,
        m.height,
    );
    let height = rows as f32 * (button.y + gap) - if rows > 0 { gap } else { 0.0 };
    let (area, grid) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    let mut clicked = None;
    for (i, text) in texts.into_iter().enumerate() {
        let cell = Vec2::new((i % columns) as f32, (i / columns) as f32);
        let rect = Rect::from_min_size(area.min + cell * (button + Vec2::splat(gap)), button);
        let response = ui.interact(rect, grid.id.with(i), Sense::click());
        if response.clicked() {
            clicked = Some(i);
        }
        let state = SegmentState::selected(current == Some(i));
        let painter = ui.painter_at(rect);
        let color = draw_button(&painter, rect, state, response.hovered(), style);
        painter.galley(rect.center() - text.size() / 2.0, text, color);
        response.on_hover_text_at_pointer(hint(i));
    }
    (grid, clicked)
}

/// Around the text of [`render_segment_button`], left and right.
const BUTTON_TEXT_PADDING: f32 = 8.0;

/// A button that looks like a segment, for what is not a parameter: a view, a
/// window to open. `selected`: lit. What a click does belongs to the caller.
///
/// As wide as its text, at least `min_size.x`, at most the room left in `ui`: a
/// longer text is cut and ends with "…".
pub fn render_segment_button(
    ui: &mut Ui,
    text: &str,
    selected: bool,
    min_size: Vec2,
    font_size: f32,
    style: &SwitchStyle,
) -> Response {
    let padding = 2.0 * BUTTON_TEXT_PADDING;
    let text = one_line(ui, text, ui.available_width() - padding, font_size);
    let size = Vec2::new((text.size().x + padding).max(min_size.x), min_size.y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let state = SegmentState::selected(selected);
    let color = draw_button(ui.painter(), rect, state, response.hovered(), style);
    let place = rect.center() - text.size() / 2.0;
    ui.painter().galley(place, text, color);
    response
}

/// `text` on one line of at most `width` points, its color still to be given.
fn segment_text(ui: &Ui, text: &str, width: f32, m: &SingleSwitchMetrics) -> Arc<Galley> {
    one_line(ui, text, width, m.segment_font_size)
}

fn one_line(ui: &Ui, text: &str, width: f32, font_size: f32) -> Arc<Galley> {
    let font = FontId::proportional(font_size);
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, Color32::PLACEHOLDER);
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// How a button is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum SegmentState {
    Off,
    On,
    /// On, and heard this much: 0 to 1.
    Level(f32),
}

impl SegmentState {
    fn selected(selected: bool) -> Self {
        if selected { Self::On } else { Self::Off }
    }
}

pub(super) fn draw_segment(
    painter: &Painter,
    rect: Rect,
    text: &str,
    state: SegmentState,
    hovered: bool,
    style: &SwitchStyle,
) {
    let color = draw_button(painter, rect, state, hovered, style);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(style.single_metrics.segment_font_size),
        color,
    );
}

/// Lightness (Oklch) that the pointer adds to a button with a level.
const LEVEL_HOVER_DL: f32 = 0.05;

/// A button without its text; returns the color of the text.
pub(super) fn draw_button(
    painter: &Painter,
    rect: Rect,
    state: SegmentState,
    hovered: bool,
    style: &SwitchStyle,
) -> Color32 {
    let c = &style.segment_colors;
    let m = &style.single_metrics;
    let rounding = CornerRadius::same(m.corner_radius as u8);
    let (fill, text) = match (state, hovered) {
        (SegmentState::On, false) => (c.selected_fill, c.text_selected),
        (SegmentState::On, true) => (c.selected_hover, c.text_selected),
        (SegmentState::Off, false) => (c.normal_fill, c.text_normal),
        (SegmentState::Off, true) => (c.normal_hover, c.text_normal),
        (SegmentState::Level(level), _) => {
            let fill = c.level_fill(level);
            let fill = if hovered {
                oklch_adjust(fill, LEVEL_HOVER_DL, 1.0)
            } else {
                fill
            };
            (fill, c.level_text(fill))
        }
    };
    painter.rect_filled(rect, rounding, fill);
    painter.rect_stroke(
        rect,
        rounding,
        Stroke::new(m.border_width, c.border),
        StrokeKind::Inside,
    );
    text
}
