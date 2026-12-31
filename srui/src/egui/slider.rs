// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Horizontal slider for any nice-plug parameter; the vertical one is in
//! [`slider_vertical`](super::slider_vertical).
//!
//! Adapted from srsynth `gui/slider_widget.rs` (`render_slider_horizontal`,
//! `render_slider_horizontal_with_bool`, `render_slider_horizontal_core`).
//!
//! Interaction:
//! - drag: relative change, Shift fine, Ctrl coarse;
//! - click: jump to the position;
//! - double-click: default value;
//! - right click, with an enable parameter: on or off.
//!
//! Two fixes over srsynth (02/D24-A):
//! 1. the gesture opens before the first value of a drag (`drag_started()` and
//!    `dragged()` are both true in the first frame of a drag in egui 0.37);
//! 2. a drag accumulates from the value it started at, instead of adding each
//!    frame's delta to the current value: a stepped parameter (integer, bool,
//!    enum) is rounded to its step at every write, so small deltas were lost and
//!    a slow drag never moved it.
//!
//! Every write is inside a `begin_set_parameter` / `end_set_parameter` pair.

use ::egui::{
    Align, Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};
use nice_plug::params::{BoolParam, Param};
use nice_plug::prelude::ParamSetter;

use super::gesture;
use super::label::{render_label_with_margin, shown_value};
use super::slot_colors::SliderColors;
use super::slot_metrics::SliderMetrics;
use super::slot_style::SliderStyle;
use crate::ui::{RenderableLabelMode, WidgetDimension};

// ---- value text placement (srsynth) -----------------------------------------

/// Margin between the value text and the ends of the travel.
const VALUE_TEXT_MARGIN_SIDE: f32 = 4.0;
/// Margin between the value text and the bottom of the widget.
const VALUE_TEXT_MARGIN_BOTTOM: f32 = 5.0;
/// Assumed worst-case length (characters) of a value text, for the overlap
/// estimate only.
const VALUE_TEXT_EST_CHARS: f32 = 10.0;
/// Average glyph width as a fraction of the font size, for the estimate.
const VALUE_TEXT_AVG_CHAR_WIDTH_FACTOR: f32 = 0.58;
/// Extra margin before the text goes back to the right side (no flicker).
const VALUE_TEXT_HYSTERESIS_MARGIN: f32 = 6.0;
/// Opacity of the value text of a disabled slider.
const VALUE_TEXT_ALPHA_DISABLED: u8 = 140;
/// Width of the border drawn around the track, in the fill color.
pub(super) const TRACK_BORDER_WIDTH: f32 = 0.75;

// ---- drawing (srsynth) --------------------------------------------------------

/// Which side of the fill rect stays square (faces the handle).
#[derive(Debug, Clone, Copy)]
pub(super) enum FlatSide {
    Top,
    Right,
    All,
}

pub(super) fn fill_rounding(radius: u8, flat_side: FlatSide) -> CornerRadius {
    match flat_side {
        FlatSide::Top => CornerRadius {
            nw: 0,
            ne: 0,
            sw: radius,
            se: radius,
        },
        FlatSide::Right => CornerRadius {
            nw: radius,
            sw: radius,
            ne: 0,
            se: 0,
        },
        FlatSide::All => CornerRadius::ZERO,
    }
}

/// X of the handle center: the handle stays within the track.
fn handle_center_x(style: &SliderStyle, rect_min_x: f32, width: f32, normalized: f32) -> f32 {
    let half = style.hslider_metrics.handle_w / 2.0;
    rect_min_x + half + (width - style.hslider_metrics.handle_w) * normalized
}

/// Shrinks `rect` vertically by `inset` per side, never to a degenerate rect.
fn inset_y(rect: Rect, inset: f32) -> Rect {
    let max_inset = (rect.height() * 0.5 - 0.1).max(0.0);
    let clamped = inset.max(0.0).clamp(0.0, max_inset);
    Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + clamped),
        Pos2::new(rect.max.x, rect.max.y - clamped),
    )
}

/// Sizes of a handle, from the metrics of its slider.
pub(super) struct HandleShape {
    pub size: Vec2,
    pub rounding: f32,
    pub glow_radius_step: f32,
    pub shadow_offset_y: f32,
    pub shadow_expand: f32,
}

/// The handle; its line runs across the short side.
pub(super) fn draw_handle(
    style: &SliderStyle,
    shape: &HandleShape,
    painter: &Painter,
    center: Pos2,
    hovered: bool,
    dragged: bool,
) {
    let c = &style.colors;
    let handle = Rect::from_center_size(center, shape.size);

    // Drop shadow.
    let shadow = handle
        .translate(Vec2::new(0.0, shape.shadow_offset_y))
        .expand(shape.shadow_expand);
    painter.rect_filled(shadow, shape.rounding, c.handle_shadow);

    // Glow, outermost first.
    if hovered || dragged {
        let g = c.handle_glow;
        for (i, &w) in style
            .slider_metrics
            .glow_alpha_weights
            .iter()
            .enumerate()
            .rev()
        {
            let expand = shape.glow_radius_step * (i + 1) as f32;
            painter.rect_filled(
                handle.expand(expand),
                shape.rounding + expand,
                Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), w as u8),
            );
        }
    }

    let fill = if dragged {
        c.handle_dragged
    } else if hovered {
        c.handle_hover
    } else {
        c.handle_normal
    };
    painter.rect_filled(handle, shape.rounding, fill);
    painter.rect_stroke(
        handle,
        shape.rounding,
        Stroke::new(1.0, c.handle_border),
        StrokeKind::Outside,
    );

    let line = if dragged {
        c.handle_line_dragged
    } else {
        c.handle_line
    };
    let half = if shape.size.x < shape.size.y {
        Vec2::new(shape.size.x / 2.0 - 1.0, 0.0)
    } else {
        Vec2::new(0.0, shape.size.y / 2.0 - 1.0)
    };
    painter.line_segment([center - half, center + half], Stroke::new(1.0, line));
}

fn draw_fill_glow(
    style: &SliderStyle,
    painter: &Painter,
    fill: Rect,
    color: Color32,
    flat_side: FlatSide,
) {
    if fill.width() <= 0.5 {
        return;
    }
    let m = &style.hslider_metrics;
    let rounding = m.travel_rounding as f32;
    for (i, &w) in style.slider_metrics.glow_alpha_weights.iter().enumerate() {
        let expand = m.glow_radius_step * (i + 1) as f32;
        painter.rect_filled(
            fill.expand2(Vec2::new(0.0, expand)),
            fill_rounding((rounding + expand) as u8, flat_side),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), w as u8),
        );
    }
}

// ---- widget -----------------------------------------------------------------

/// Horizontal slider of `param` with its label (srsynth
/// `render_slider_horizontal`): `[margin][label][slider][margin]`.
///
/// - `label_mode`: [`RenderableLabelMode::Left`] draws `label` in the label
///   column of `style.text_metrics`; any other mode draws no label (the
///   caller's, as for a knob above or below).
/// - `is_bipolar`: the fill starts at the default value instead of the left
///   end.
/// - `slider_width`: width of the slider alone, without label and margins.
///
/// Returns the slider's interaction response.
#[allow(clippy::too_many_arguments)]
pub fn render_slider_horizontal<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    is_bipolar: bool,
    label_mode: RenderableLabelMode,
    slider_width: f32,
    style: &SliderStyle,
) -> Response {
    labelled(ui, label, label_mode, dimension, style, |ui| {
        slider_core(
            ui,
            param,
            None,
            setter,
            style,
            slider_width,
            is_bipolar,
            None,
        )
    })
}

/// `[margin][label]`, the slider, `[margin]`.
pub(super) fn labelled(
    ui: &mut Ui,
    label: &str,
    label_mode: RenderableLabelMode,
    dimension: WidgetDimension,
    style: &SliderStyle,
    slider: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    ui.horizontal(|ui| {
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
        let response = slider(ui);
        ui.add_space(style.right_margin);
        response
    })
    .inner
}

/// Horizontal slider with an enable parameter (srsynth
/// `render_slider_horizontal_with_bool`), such as an amount of modulation that
/// can be switched off.
///
/// As [`render_slider_horizontal`], and:
/// - right click on the slider: `enable` on or off;
/// - while `enable` is off the slider is grey, without glow, and its value
///   struck through. It can still be moved.
#[allow(clippy::too_many_arguments)]
pub fn render_slider_horizontal_with_bool<P: Param>(
    ui: &mut Ui,
    label: &str,
    param: &P,
    enable: &BoolParam,
    setter: &ParamSetter,
    dimension: WidgetDimension,
    is_bipolar: bool,
    label_mode: RenderableLabelMode,
    slider_width: f32,
    style: &SliderStyle,
) -> Response {
    let enable = Some(enable);
    labelled(ui, label, label_mode, dimension, style, |ui| {
        slider_core(
            ui,
            param,
            enable,
            setter,
            style,
            slider_width,
            is_bipolar,
            None,
        )
    })
}

/// The slider alone, `width` points wide (srsynth
/// `render_slider_horizontal_core`).
pub fn render_slider_horizontal_core<P: Param>(
    ui: &mut Ui,
    param: &P,
    setter: &ParamSetter,
    style: &SliderStyle,
    width: f32,
    bipolar: bool,
) -> Response {
    slider_core(ui, param, None, setter, style, width, bipolar, None)
}

/// Colors of the track and of the fill.
pub(super) fn track_and_fill(
    c: &SliderColors,
    enabled: bool,
    hovered: bool,
    dragged: bool,
) -> (Color32, Color32) {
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
    (track, fill)
}

/// Sensitivity of the drag for the keys held: Shift fine, Ctrl coarse.
pub(super) fn drag_multiplier(ui: &Ui, m: &SliderMetrics) -> f32 {
    ui.input(|i| {
        if i.modifiers.shift {
            m.drag_multiplier_fine
        } else if i.modifiers.command || i.modifiers.ctrl {
            m.drag_multiplier_coarse
        } else {
            m.drag_multiplier_normal
        }
    })
}

/// The slider alone, with or without its enable parameter.
#[allow(clippy::too_many_arguments)]
pub(crate) fn slider_core<P: Param>(
    ui: &mut Ui,
    param: &P,
    enable: Option<&BoolParam>,
    setter: &ParamSetter,
    style: &SliderStyle,
    width: f32,
    bipolar: bool,
    value_text: Option<&str>,
) -> Response {
    let c = &style.colors;
    let m = &style.hslider_metrics;

    let center_normalized = if bipolar {
        param.default_normalized_value()
    } else {
        0.0
    };

    // Painting area with Sense::hover; the interaction has its own stable id,
    // derived from the parameter name, so egui tracks clicks and drags across
    // frames.
    let (paint_resp, painter) = ui.allocate_painter(Vec2::new(width, m.height), Sense::hover());
    let rect = paint_resp.rect;
    let slider_id = ui.scope_id().with(("srui_hslider", param.name()));
    let response = ui.interact(rect, slider_id, Sense::click_and_drag());

    // ── Interaction ──────────────────────────────────────────────────────
    let delta = response.drag_delta().x / width * drag_multiplier(ui, &style.slider_metrics);
    let dragged = gesture::drag(ui, &response, param, setter, delta);
    // double_clicked() before clicked(): egui reports both on the second click.
    if response.double_clicked() {
        gesture::reset(param, setter);
    } else if response.clicked()
        && let Some(p) = response.interact_pointer_pos()
    {
        gesture::set_once(param, setter, (p.x - rect.min.x) / width);
    }
    let enabled = gesture::enable_on_right_click(&response, enable, setter);

    // ── Drawing (with the value after the interaction) ──────────────────
    let normalized = param.unmodulated_normalized_value();
    let hovered = response.hovered();
    let glow = c.is_dark && enabled;

    let track = Rect::from_min_size(
        Pos2::new(rect.min.x, rect.center().y - m.track_height / 2.0),
        Vec2::new(width, m.track_height),
    );
    let (track_color, fill_color) = track_and_fill(c, enabled, hovered, dragged);
    painter.rect_filled(track, m.travel_rounding, track_color);
    painter.rect_stroke(
        track,
        m.travel_rounding,
        Stroke::new(TRACK_BORDER_WIDTH, fill_color),
        StrokeKind::Inside,
    );

    let hx = handle_center_x(style, rect.min.x, width, normalized);
    if bipolar {
        let cx = rect.min.x + width * center_normalized;
        painter.line_segment(
            [
                Pos2::new(cx, track.min.y - 2.0),
                Pos2::new(cx, track.max.y + 2.0),
            ],
            Stroke::new(1.0, c.tick),
        );
        if (cx - hx).abs() > 0.5 {
            let r = if glow { inset_y(track, 1.0) } else { track };
            let fill = Rect::from_min_max(
                Pos2::new(cx.min(hx), r.min.y),
                Pos2::new(cx.max(hx), r.max.y),
            );
            if glow {
                draw_fill_glow(style, &painter, fill, fill_color, FlatSide::All);
            } else {
                painter.rect_filled(fill, CornerRadius::ZERO, fill_color);
            }
        }
    } else {
        let fw = hx - rect.min.x;
        if glow {
            let r = inset_y(track, 1.0);
            let fill = Rect::from_min_size(r.min, Vec2::new(fw, r.height()));
            draw_fill_glow(style, &painter, fill, fill_color, FlatSide::Right);
        } else {
            let fill = Rect::from_min_size(track.min, Vec2::new(fw, track.height()));
            painter.rect_filled(
                fill,
                fill_rounding(m.travel_rounding, FlatSide::Right),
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
    let center = Pos2::new(hx, rect.center().y);
    draw_handle(style, &handle, &painter, center, hovered, dragged);

    // ── Value text: right end, or left end when the handle covers it ─────
    let half_handle = m.handle_w / 2.0;
    let right_x = rect.max.x - half_handle - VALUE_TEXT_MARGIN_SIDE;
    let left_x = rect.min.x + half_handle + VALUE_TEXT_MARGIN_SIDE;
    let usable = (right_x - left_x).max(0.0);
    let est_width = (VALUE_TEXT_EST_CHARS * VALUE_TEXT_AVG_CHAR_WIDTH_FACTOR * m.value_font_size)
        .min(usable / 2.0);
    let handle_min_x = hx - half_handle;
    let handle_max_x = hx + half_handle;

    let side_id: Id = slider_id.with("value_text_side");
    let mut is_right = ui.data(|d| d.get_temp::<bool>(side_id)).unwrap_or(true);
    let right_min_x = right_x - est_width;
    if is_right {
        if handle_max_x > right_min_x && handle_min_x < right_x {
            is_right = false;
        }
    } else if handle_max_x <= right_min_x - VALUE_TEXT_HYSTERESIS_MARGIN {
        is_right = true;
    }
    ui.data_mut(|d| d.insert_temp(side_id, is_right));

    let y = rect.max.y - VALUE_TEXT_MARGIN_BOTTOM;
    let (anchor, align) = if is_right {
        (Pos2::new(right_x, y), Align2::RIGHT_BOTTOM)
    } else {
        (Pos2::new(left_x, y), Align2::LEFT_BOTTOM)
    };
    let color = value_color(c, enabled);
    let text_rect = painter.text(
        anchor,
        align,
        shown_value(param, value_text),
        FontId::proportional(m.value_font_size),
        color,
    );
    if !enabled {
        let l = c.disabled_line;
        painter.line_segment(
            [text_rect.left_center(), text_rect.right_center()],
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(l.r(), l.g(), l.b(), color.a()),
            ),
        );
    }

    match enable {
        Some(enable) => response.on_hover_text_at_pointer(gesture::enable_tooltip(param, enable)),
        None => response,
    }
}

/// Value text, dimmed while the parameter is disabled.
pub(super) fn value_color(c: &SliderColors, enabled: bool) -> Color32 {
    let t = c.value_text;
    let alpha = if enabled {
        255
    } else {
        VALUE_TEXT_ALPHA_DISABLED
    };
    Color32::from_rgba_unmultiplied(t.r(), t.g(), t.b(), alpha)
}
