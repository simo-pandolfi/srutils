// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Glow alpha weights shared by the widgets (srsynth `gui/glow_coeff.rs`).

/// Number of glow layers.
pub const N_GLOW_ALPHA_WEIGHTS: usize = 6;

/// Glow alpha per layer, innermost first (falloff ratio about 0.55 per layer).
pub const GLOW_ALPHA_WEIGHTS_6: [f32; N_GLOW_ALPHA_WEIGHTS] = [140.0, 77.0, 42.0, 23.0, 13.0, 7.0];
