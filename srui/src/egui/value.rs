// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Read-only values (srsynth: the LED of the gain reduction and the VU meter of
//! its top bar): a row of a slot, [`render_value`], or the parts alone for what
//! is not in a slot.

use ::egui::{Align, Color32, Painter, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2};

use super::label::{render_label, render_label_margin, render_label_with_margin};
use super::led::draw_led;
use super::slot_style::ValueStyle;
use crate::ui::value::{Level, Reading, ValueRenderType, ValueStatus};
use crate::ui::{RenderableLabelMode, WidgetDimension};

/// `[label] [value]`: a text, a light or a meter `width` wide. Without a
/// `reading` the value is empty: no light, the bars of no meter.
#[allow(clippy::too_many_arguments)]
pub fn render_value(
    ui: &mut Ui,
    label: &str,
    reading: Option<&Reading>,
    render: ValueRenderType,
    dimension: WidgetDimension,
    label_mode: RenderableLabelMode,
    width: f32,
    style: &ValueStyle,
) {
    let text = &style.text_metrics;
    let compact = dimension == WidgetDimension::Compact;
    ui.horizontal(|ui| {
        let mut width = width;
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
        let size = Vec2::new(width, text.label_height);
        match render {
            ValueRenderType::Text => {
                let color = reading.and_then(|r| r.status).map(|s| style.status.of(s));
                render_label(
                    ui,
                    reading.map_or("", |r| &r.text),
                    size.x,
                    size.y,
                    if compact {
                        text.label_font_size_compact
                    } else {
                        text.label_font_size
                    },
                    Align::LEFT,
                    color.unwrap_or(style.value_color),
                );
            }
            ValueRenderType::Led => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                if let Some(reading) = reading {
                    let center = rect.left_center() + Vec2::new(style.metrics.led_radius, 0.0);
                    draw_status_led(ui.painter(), center, reading.status, style);
                }
            }
            ValueRenderType::Meter => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let height = if compact {
                    style.metrics.meter_height_compact
                } else {
                    style.metrics.meter_height
                };
                let rect = Rect::from_center_size(rect.center(), Vec2::new(width, height));
                draw_meter(
                    ui.painter(),
                    rect,
                    reading.map_or(&[], |r| &r.levels),
                    style,
                );
            }
        }
    });
}

/// A light at `center`, with the color of `status` and a glow; off without one.
pub fn draw_status_led(
    painter: &Painter,
    center: Pos2,
    status: Option<ValueStatus>,
    style: &ValueStyle,
) {
    draw_led(
        painter,
        center,
        style.metrics.led_radius,
        style.led_glow_alpha_weights,
        style.led_glow_radius_step,
        status.map_or(style.led_off, |s| style.status.of(s)),
        status.is_some(),
    );
}

/// The bars of a meter, one above the other in `rect`, with the marks of the
/// peaks.
pub fn draw_meter(painter: &Painter, rect: Rect, levels: &[Level], style: &ValueStyle) {
    let m = &style.metrics;
    let n = levels.len().max(1) as f32;
    let height = (rect.height() - m.meter_gap * (n - 1.0)) / n;
    let fill = |bar: Rect, color: Color32| painter.rect_filled(bar, m.meter_rounding, color);
    for (i, level) in levels.iter().enumerate() {
        let top = rect.top() + i as f32 * (height + m.meter_gap);
        let bar = Rect::from_min_size(pos2(rect.left(), top), Vec2::new(rect.width(), height));
        fill(bar, style.track_color);
        let filled = Vec2::new(bar.width() * level.level.clamp(0.0, 1.0), height);
        fill(
            Rect::from_min_size(bar.min, filled),
            style.status.of(level.status),
        );
        if let Some(peak) = level.peak {
            let x = bar.left() + bar.width() * peak.clamp(0.0, 1.0);
            let stroke = Stroke::new(m.meter_peak_width, style.value_color);
            painter.line_segment([pos2(x, bar.top()), pos2(x, bar.bottom())], stroke);
        }
    }
}
