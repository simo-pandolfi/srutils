// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The part of the UI that does not depend on a toolkit (02/D27-A): shared by
//! the egui rendering ([`crate::egui`]) and, later, by the terminal one.
//!
//! Today: how a widget shows its label and how large it is. The model of views
//! and slots of srsynth (`srui::ui` there) joins this module later.

/// Where a widget's label goes (srsynth `RenderableLabelMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderableLabelMode {
    /// In a label column to the left of the widget.
    #[default]
    Left,
    /// Above the widget (knobs).
    Above,
    /// Below the widget (knobs).
    Below,
    /// No label and no space for it.
    Nospace,
    /// No label; the caller draws it, or none is wanted.
    Hidden,
}

/// Size of a widget in its row (srsynth `WidgetDimension`, without its
/// `ModPatch` variant: the palette is the widget's
/// [`ThemeRole`](crate::egui::theme::ThemeRole), 03/D24-B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WidgetDimension {
    #[default]
    Regular,
    /// Fits a compact row next to a knob.
    Compact,
}
