// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Read-only values: what the program computes and a UI only shows, such as a
//! ratio, the level of an output, a gain reduction.
//!
//! The program gives a [`Reading`], ready to be shown: units, scales and
//! thresholds are its own. How it is drawn, [`ValueRenderType`], is in the
//! layout, or chosen by who draws it.

use serde::Deserialize;

/// How a value is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum ValueRenderType {
    /// [`Reading::text`].
    #[default]
    Text,
    /// A light with the color of [`Reading::status`], off without one.
    Led,
    /// One bar for each of [`Reading::levels`].
    Meter,
}

/// What a value means for the user: a color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum ValueStatus {
    #[default]
    Normal,
    Warning,
    Critical,
}

/// A bar of a meter.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Level {
    /// Filled part, 0 to 1.
    pub level: f32,
    /// Position of the mark of the peak, 0 to 1.
    pub peak: Option<f32>,
    pub status: ValueStatus,
}

/// A value at this moment. Only what its way to draw shows is needed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Reading {
    /// With its unit.
    pub text: String,
    pub levels: Vec<Level>,
    /// `None`: no judgement, the text has its ordinary color.
    pub status: Option<ValueStatus>,
}

impl Reading {
    /// A text without a status.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }
}
