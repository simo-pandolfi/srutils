// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Vertical slider for any nice-plug parameter: from top to bottom, track,
//! value, label.
//!
//! Adapted from srsynth `gui/slider_widget.rs` (`render_slider_vertical`,
//! `render_slider_vertical_with_bool`, `render_slider_vertical_core`). Same
//! interaction, colors and gestures as the horizontal one
//! ([`slider`](super::slider)): dragging up raises the value.

use ::egui::{
    Align, Color32, FontId, Layout, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};
use nice_plug::params::{BoolParam, Param};
use nice_plug::prelude::ParamSetter;

use super::gesture;
use super::label::shown_value;
use super::slider::{
    FlatSide, HandleShape, TRACK_BORDER_WIDTH, drag_multiplier, draw_handle, fill_rounding,
    track_and_fill, value_color,
};
use super::slot_style::SliderStyle;
use crate::ui::RenderableLabelMode;

/// Vertical slider of `param` with its value and its label (srsynth
/// `render_slider_vertical`).
///
/// - `is_bipolar`: the fill starts at the default value instead of the bottom.
/// - `label_mode`: [`RenderableLabelMode::Left`] (the default of a layout) and
///   [`RenderableLabelMode::Below`] draw `label` below the value; any other
///   mode draws none.
/// - `width`: width of the cell, track centered in it; also the width that
///   takes clicks and drags.
///
/// Returns the slider's interaction response.
#[allow(clippy::too_many_arguments)]
pub fn render_slider_vertical<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    setter: &ParamSetter,
    is_bipolar: bool,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &SliderStyle,
) -> Response {
    slider_vertical(
        ui, label, param, None, setter, is_bipolar, label_mode, width, None, style,
    )
}

/// Vertical slider with an enable parameter (srsynth
/// `render_slider_vertical_with_bool`): as [`render_slider_vertical`], with the
/// right click and the look of
/// [`render_slider_horizontal_with_bool`](super::slider::render_slider_horizontal_with_bool).
#[allow(clippy::too_many_arguments)]
pub fn render_slider_vertical_with_bool<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    enable: &BoolParam,
    setter: &ParamSetter,
    is_bipolar: bool,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &SliderStyle,
) -> Response {
    let enable = Some(enable);
    slider_vertical(
        ui, label, param, enable, setter, is_bipolar, label_mode, width, None, style,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn slider_vertical<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    enable: Option<&BoolParam>,
    setter: &ParamSetter,
    is_bipolar: bool,
    label_mode: RenderableLabelMode,
    width: f32,
    value_text: Option<&str>,
    style: &SliderStyle,
) -> Response {
    let m = &style.vslider_metrics;
    let cell = Vec2::new(width, m.travel_height);
    ui.allocate_ui_with_layout(cell, Layout::top_down(Align::Center), |ui| {
        ui.set_width(width);
        let (response, enabled) = core(ui, param, enable, setter, is_bipolar, width, style);

        ui.add_space(m.text_gap);
        let value = RichText::new(shown_value(param, value_text))
            .font(FontId::proportional(m.value_font_size))
            .color(value_color(&style.colors, enabled));
        ui.label(if enabled {
            value
        } else {
            value.strikethrough()
        });

        if matches!(
            label_mode,
            RenderableLabelMode::Left | RenderableLabelMode::Below
        ) {
            ui.add_space(m.text_gap);
            ui.label(RichText::new(label).small().color(style.label_color));
        }
        response
    })
    .inner
}

/// Y of the handle center: the bottom is 0, the handle stays within the track.
fn handle_center_y(style: &SliderStyle, rect_min_y: f32, normalized: f32) -> f32 {
    let m = &style.vslider_metrics;
    rect_min_y + m.handle_h / 2.0 + (m.travel_height - m.handle_h) * (1.0 - normalized)
}

/// Track, fill and handle; the response and whether the slider is enabled.
fn core<P: Param>(
    ui: &mut Ui,
    param: &P,
    enable: Option<&BoolParam>,
    setter: &ParamSetter,
    bipolar: bool,
    width: f32,
    style: &SliderStyle,
) -> (Response, bool) {
    let c = &style.colors;
    let m = &style.vslider_metrics;

    let (paint_resp, painter) =
        ui.allocate_painter(Vec2::new(width, m.travel_height), Sense::hover());
    let rect = paint_resp.rect;
    let slider_id = ui.scope_id().with(("srui_vslider", param.name()));
    let response = ui.interact(rect, slider_id, Sense::click_and_drag());

    // ── Interaction ──────────────────────────────────────────────────────
    let sensitivity = drag_multiplier(ui, &style.slider_metrics);
    let delta = -response.drag_delta().y / m.travel_height * sensitivity;
    let dragged = gesture::drag(ui, &response, param, setter, delta);
    // double_clicked() before clicked(): egui reports both on the second click.
    if response.double_clicked() {
        gesture::reset(param, setter);
    } else if response.clicked()
        && let Some(p) = response.interact_pointer_pos()
    {
        gesture::set_once(param, setter, (rect.max.y - p.y) / m.travel_height);
    }
    let enabled = gesture::enable_on_right_click(&response, enable, setter);

    // ── Drawing (with the value after the interaction) ──────────────────
    let hovered = response.hovered();
    let track = Rect::from_center_size(rect.center(), Vec2::new(m.track_width, m.travel_height));
    let (track_color, fill_color) = track_and_fill(c, enabled, hovered, dragged);
    painter.rect_filled(track, m.travel_rounding, track_color);
    painter.rect_stroke(
        track,
        m.travel_rounding,
        Stroke::new(TRACK_BORDER_WIDTH, fill_color),
        StrokeKind::Inside,
    );

    let hy = handle_center_y(style, rect.min.y, param.unmodulated_normalized_value());
    let (from, flat_side) = if bipolar {
        let cy = handle_center_y(style, rect.min.y, param.default_normalized_value());
        painter.line_segment(
            [
                Pos2::new(track.min.x - 2.0, cy),
                Pos2::new(track.max.x + 2.0, cy),
            ],
            Stroke::new(1.0, c.tick),
        );
        (cy, FlatSide::All)
    } else {
        (rect.max.y, FlatSide::Top)
    };
    if (from - hy).abs() > 0.5 {
        let glow = c.is_dark && enabled;
        // Narrower under the glow, which widens it again.
        let inset = if glow { 1.0 } else { 0.0 };
        let fill = Rect::from_min_max(
            Pos2::new(track.min.x + inset, hy.min(from)),
            Pos2::new(track.max.x - inset, hy.max(from)),
        );
        if glow {
            for (i, &w) in style.slider_metrics.glow_alpha_weights.iter().enumerate() {
                let expand = m.glow_radius_step * (i + 1) as f32;
                let f = fill_color;
                painter.rect_filled(
                    fill.expand2(Vec2::new(expand, 0.0)),
                    fill_rounding((m.travel_rounding as f32 + expand) as u8, flat_side),
                    Color32::from_rgba_unmultiplied(f.r(), f.g(), f.b(), w as u8),
                );
            }
        } else {
            painter.rect_filled(
                fill,
                fill_rounding(m.travel_rounding, flat_side),
                fill_color,
            );
        }
    }

    let handle = HandleShape {
        size: Vec2::new(m.handle_w, m.handle_h),
        rounding: m.handle_rounding,
        glow_radius_step: m.handle_glow_radius_step,
        shadow_offset_y: m.handle_shadow_offset_y,
        shadow_expand: m.handle_shadow_expand,
    };
    let center = Pos2::new(rect.center().x, hy);
    draw_handle(style, &handle, &painter, center, hovered, dragged);

    let response = match enable {
        Some(enable) => response.on_hover_text_at_pointer(gesture::enable_tooltip(param, enable)),
        None => response,
    };
    (response, enabled)
}
