// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A LED (srsynth `gui/led_widget.rs`): used by the LED switch and, later, by
//! the knob with an enable parameter.

use ::egui::{Color32, Painter, Pos2};

/// A dot of `color` at `center`; with `is_on`, a glow of the same color around
/// it, one layer per weight of `glow_alpha_weights`, each `glow_radius_step`
/// wider. The caller chooses the color (on, off, or a level).
pub fn draw_led<const N: usize>(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    glow_alpha_weights: [f32; N],
    glow_radius_step: f32,
    color: Color32,
    is_on: bool,
) {
    if is_on {
        // Outermost first.
        for (i, &weight) in glow_alpha_weights.iter().enumerate().rev() {
            let alpha = ((color.a() as u32 * weight as u32) / 255) as u8;
            if alpha > 0 {
                painter.circle_filled(
                    center,
                    radius + glow_radius_step * (i + 1) as f32,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
                );
            }
        }
    }
    painter.circle_filled(center, radius, color);
}
