// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Knob for any nice-plug parameter: from top to bottom, label (if above),
//! knob, value, label (if below).
//!
//! Adapted from srsynth `gui/knob_widget.rs` (`render_knob`). With an enable
//! parameter the knob has a LED at its center and is grey while it is off.
//!
//! Interaction:
//! - drag up or down: Shift fine, Ctrl coarse; a stepped parameter moves one
//!   step every `drag_px_per_step` points;
//! - double-click: default value;
//! - click on the LED: enable on or off; double-click: its default.
//!
//! Differences from srsynth: the gesture opens before the first value of a
//! drag, and a double-click on the LED only resets it (there it also toggles).

use std::f32::consts::PI;

use ::egui::{
    Align, Color32, FontId, Layout, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2,
};
use nice_plug::params::{BoolParam, Param};
use nice_plug::prelude::ParamSetter;

use super::gesture;
use super::label::{render_label, shown_value};
use super::led::draw_led;
use super::slot_metrics::KnobMetrics;
use super::slot_style::KnobStyle;
use super::switch::toggle_on_click;
use crate::ui::RenderableLabelMode;

/// Angle of the value 0, from the X axis, clockwise (egui's Y grows downward).
const START_ANGLE: f32 = PI * 0.75;
/// Angle of the value 1.
const END_ANGLE: f32 = PI * 2.25;
/// Segments of an arc.
const ARC_SEGMENTS: usize = 32;

/// Between a value wider than the cell and the edge of the slot.
const VALUE_MARGIN: f32 = 2.0;

/// Size of a knob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobSize {
    Small,
    Medium,
    Large,
}

/// Knob of `param` with its value and its label (srsynth `render_knob`).
///
/// - `is_bipolar`: the arc starts at the default value, marked by a tick,
///   instead of the left end.
/// - `label_mode`: [`RenderableLabelMode::Below`] draws `label` below the
///   value, [`RenderableLabelMode::Above`] and [`RenderableLabelMode::Left`]
///   (the default of a layout) above the knob; any other mode draws none.
/// - `width`: width of the cell, knob centered in it
///   (`KnobMetrics::slot_width` gives srsynth's).
///
/// Returns the knob's interaction response.
#[allow(clippy::too_many_arguments)]
pub fn render_knob<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    setter: &ParamSetter,
    size: KnobSize,
    is_bipolar: bool,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &KnobStyle,
) -> Response {
    knob(
        ui, label, param, None, setter, size, is_bipolar, label_mode, width, None, style,
    )
}

/// Knob with an enable parameter, the LED at its center (srsynth `render_knob`
/// with `bool_param`).
#[allow(clippy::too_many_arguments)]
pub fn render_knob_with_bool<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    enable: &BoolParam,
    setter: &ParamSetter,
    size: KnobSize,
    is_bipolar: bool,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &KnobStyle,
) -> Response {
    let enable = Some(enable);
    knob(
        ui, label, param, enable, setter, size, is_bipolar, label_mode, width, None, style,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn knob<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    enable: Option<&BoolParam>,
    setter: &ParamSetter,
    size: KnobSize,
    bipolar: bool,
    label_mode: RenderableLabelMode,
    width: f32,
    value_text: Option<&str>,
    style: &KnobStyle,
) -> Response {
    let m = &style.metrics;
    let draw_label = |ui: &mut Ui| {
        render_label(
            ui,
            label,
            width,
            m.label_height,
            style.label_font_size,
            Align::Center,
            style.label_color,
        );
    };
    let cell = Vec2::new(width, m.size(size) * m.height_factor);
    ui.allocate_ui_with_layout(cell, Layout::top_down(Align::Center), |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = m.item_spacing;

        if matches!(
            label_mode,
            RenderableLabelMode::Above | RenderableLabelMode::Left
        ) {
            draw_label(ui);
            ui.add_space(m.label_spacing);
        }

        let response = core(ui, param, enable, setter, size, bipolar, style);

        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(width, m.value_area_height), Sense::hover());
        let galley = ui.painter().layout_no_wrap(
            shown_value(param, value_text),
            FontId::proportional(style.label_font_size),
            style.text_color,
        );
        // A text wider than the cell stays in the slot: cut at its left, "1697"
        // would be read "697".
        let room = ui.clip_rect().shrink(VALUE_MARGIN);
        let x = (rect.center().x - galley.size().x / 2.0)
            .min(room.right() - galley.size().x)
            .max(room.left());
        let y = rect.center().y - galley.size().y / 2.0;
        ui.painter()
            .galley(Pos2::new(x, y), galley, style.text_color);

        if label_mode == RenderableLabelMode::Below {
            draw_label(ui);
        }
        response
    })
    .inner
}

/// Change asked by the drag of this frame, normalized.
fn drag_delta<P: Param, const N: usize>(
    ui: &Ui,
    response: &Response,
    param: &P,
    m: &KnobMetrics<N>,
) -> f32 {
    let (fine, coarse) = ui.input(|i| {
        let coarse = i.modifiers.command || i.modifiers.ctrl;
        (i.modifiers.shift, coarse)
    });
    let per_point = match param.step_count() {
        Some(steps) => {
            let points = if fine {
                m.drag_px_per_step_fine
            } else {
                m.drag_px_per_step
            };
            1.0 / (points * steps.max(1) as f32)
        }
        None if fine => m.drag_sensitivity_fine,
        None if coarse => m.drag_sensitivity_coarse,
        None => m.drag_sensitivity,
    };
    -response.drag_delta().y * per_point
}

/// Body, arcs, indicator and LED.
fn core<P: Param>(
    ui: &mut Ui,
    param: &P,
    enable: Option<&BoolParam>,
    setter: &ParamSetter,
    knob_size: KnobSize,
    bipolar: bool,
    style: &KnobStyle,
) -> Response {
    let c = &style.colors;
    let m = &style.metrics;
    let size = m.size(knob_size);
    let height = size * m.height_factor;
    let radius = size * m.radius_factor;
    let body_radius = size * m.body_radius_factor;

    let (paint_resp, painter) = ui.allocate_painter(Vec2::new(size, height), Sense::hover());
    let rect = paint_resp.rect;
    let knob_id = ui.scope_id().with(("srui_knob", param.name()));
    let response = ui.interact(rect, knob_id, Sense::click_and_drag());
    // The glow goes beyond the allocated area.
    let painter =
        painter.with_clip_rect(rect.expand(m.glow_bleed_margin()).intersect(ui.clip_rect()));
    let center = rect.center() + Vec2::new(0.0, height * m.center_y_offset);

    // ── Interaction ──────────────────────────────────────────────────────
    // The LED is laid over the knob, so it takes the clicks at the center; it
    // does not sense drags, which go to the knob.
    let led_radius = (size * m.led_size_factor).max(m.led_size_min);
    let led = enable.map(|enable| {
        let side = (led_radius + m.led_glow_offset) * 2.0;
        let led_rect = Rect::from_center_size(center, Vec2::splat(side));
        let led = ui.interact(led_rect, knob_id.with("led"), Sense::click());
        toggle_on_click(&led, enable, setter);
        led
    });
    let delta = drag_delta(ui, &response, param, m);
    let dragged = gesture::drag(ui, &response, param, setter, delta);
    if response.double_clicked() {
        gesture::reset(param, setter);
    }
    let enabled = enable.is_none_or(|e| e.value());

    // ── Drawing (with the value after the interaction) ──────────────────
    let hovered = response.hovered();
    painter.circle_filled(center, body_radius, c.body_fill);
    painter.circle_stroke(
        center,
        body_radius,
        Stroke::new(m.body_border(knob_size), c.body_border),
    );

    let track = match (enabled, hovered) {
        (true, false) => c.track_normal,
        (true, true) => c.track_hover,
        (false, false) => c.track_disabled,
        (false, true) => c.track_disabled_hover,
    };
    let fill = match (enabled, dragged) {
        (true, false) => c.fill_normal,
        (true, true) => c.fill_dragged,
        (false, false) => c.fill_disabled,
        (false, true) => c.fill_disabled_dragged,
    };
    draw_arc(
        &painter,
        center,
        radius,
        (START_ANGLE, END_ANGLE),
        Stroke::new(m.track_thickness, track),
    );

    let angle_of = |normalized: f32| START_ANGLE + (END_ANGLE - START_ANGLE) * normalized;
    let angle = angle_of(param.unmodulated_normalized_value());
    let from = if bipolar {
        let from = angle_of(param.default_normalized_value());
        let direction = Vec2::angled(from);
        painter.line_segment(
            [
                center + direction * radius * m.bipolar_tick_inner_factor,
                center + direction * radius * m.bipolar_tick_outer_factor,
            ],
            Stroke::new(m.indicator_thickness, c.tick),
        );
        from
    } else {
        START_ANGLE
    };
    draw_arc_with_glow(
        &painter,
        center,
        radius,
        (from.min(angle), from.max(angle)),
        fill,
        m,
    );

    // The indicator stays within the body.
    let direction = Vec2::angled(angle) * body_radius;
    painter.line_segment(
        [
            center + direction * m.indicator_start_factor,
            center + direction * m.indicator_length_factor,
        ],
        Stroke::new(m.indicator_thickness, c.indicator),
    );

    if let (Some(enable), Some(led)) = (enable, led) {
        draw_led(
            &painter,
            center,
            led_radius,
            m.glow_alpha_weights,
            m.glow_radius_step,
            if enabled { c.led.led_on } else { c.led.led_off },
            enabled,
        );
        painter.circle_stroke(
            center,
            led_radius,
            Stroke::new(m.led_border_width, c.led.led_border_normal),
        );
        led.on_hover_text_at_pointer(format!(
            "{}: {}\n\nClick: on / off\nDouble-click: default",
            enable.name(),
            if enabled { "ON" } else { "OFF" },
        ));
    }

    response.on_hover_text_at_pointer(format!(
        "{}\n\nDrag: adjust\nShift: fine\nCtrl: coarse\nDouble-click: default",
        param.name()
    ))
}

/// An arc between two angles; nothing if it is empty.
///
/// One connected line, not separate segments: the caps of separate segments
/// overlap, and on a transparent color (the glow) every joint would show.
fn draw_arc(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    (start, end): (f32, f32),
    stroke: Stroke,
) {
    let range = end - start;
    if range <= 0.0 || !range.is_finite() {
        return;
    }
    let points = (0..=ARC_SEGMENTS)
        .map(|i| start + range * i as f32 / ARC_SEGMENTS as f32)
        .map(|a| center + Vec2::angled(a) * radius)
        .collect();
    painter.add(Shape::line(points, stroke));
}

/// The value arc with its glow: one fainter arc per weight outward, and a few
/// inward to soften the inner edge.
fn draw_arc_with_glow<const N: usize>(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    angles: (f32, f32),
    color: Color32,
    m: &KnobMetrics<N>,
) {
    let layer = |radius: f32, weight: f32| {
        let alpha = ((color.a() as u32 * weight as u32) / 255) as u8;
        let glow = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        draw_arc(
            painter,
            center,
            radius,
            angles,
            Stroke::new(m.value_thickness, glow),
        );
    };
    // Outermost first.
    for (i, &weight) in m.glow_alpha_weights.iter().enumerate().rev() {
        layer(radius + m.glow_radius_step * (i + 1) as f32, weight);
    }
    let inner = m.glow_alpha_weights.iter().take(m.glow_inner_layers);
    for (i, &weight) in inner.enumerate().rev() {
        layer(radius - m.glow_inner_radius_step * (i + 1) as f32, weight);
    }
    draw_arc(
        painter,
        center,
        radius,
        angles,
        Stroke::new(m.value_thickness, color),
    );
}
