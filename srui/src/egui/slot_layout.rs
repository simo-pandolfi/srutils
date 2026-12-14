// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Shape values of a slot taken from the theme (srsynth `gui/slot_layout.rs`):
//! border width, rounding, padding. Unlike [`SlotMetrics`](super::slot_metrics::SlotMetrics),
//! which are fixed sizes, these belong to the theme and will be tunable from
//! a theme file.

use ::egui::{CornerRadius, Margin};

use super::theme::Theme;

/// Shape values of a slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotLayout {
    pub slot_padding: Margin,
    pub slot_border_width: f32,
    pub slot_margin: Margin,
    pub slot_rounding: CornerRadius,
    pub subsection: SubsectionLayout,
    pub widget_gap: f32,
}

/// Shape values of a sub-section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubsectionLayout {
    pub border_width: f32,
    pub rounding: CornerRadius,
    pub inner_padding: Margin,
    pub group_gap: f32,
    pub title_font_size: f32,
}

impl SlotLayout {
    /// The shape values of `theme`.
    pub fn from_theme(theme: &Theme) -> Self {
        Self {
            slot_padding: theme.slot.slot_padding,
            slot_border_width: theme.slot.border_width,
            slot_margin: theme.slot.slot_margin,
            slot_rounding: theme.slot.slot_rounding,
            subsection: SubsectionLayout {
                border_width: theme.subsection.border_width,
                rounding: theme.subsection.rounding,
                inner_padding: theme.subsection.inner_padding,
                group_gap: theme.subsection.group_gap,
                title_font_size: theme.subsection.title_font_size,
            },
            widget_gap: theme.widget_gap,
        }
    }
}

impl Default for SlotLayout {
    fn default() -> Self {
        Self::from_theme(&Theme::dark())
    }
}
