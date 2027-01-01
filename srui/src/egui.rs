// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! egui widgets and theme, with the structure of srsynth's GUI (03/D23-A):
//!
//! ```text
//! Theme ──► SlotColors ─┐
//!       ──► SlotLayout ─┼─► SlotStyle ──► one style per widget kind and ThemeRole ──► widgets
//! SlotMetrics ──────────┘
//! ```
//!
//! - [`color`]: Oklch helpers (`palette`).
//! - [`theme`]: light and dark themes, colors derived from one hue per role.
//! - [`slot_colors`], [`slot_layout`], [`slot_metrics`]: flat snapshots of
//!   the theme and fixed sizes.
//! - [`grid`]: where the slots of a view go.
//! - [`slot_style`]: the style of each widget kind and role.
//! - [`label`]: labels and value text.
//! - [`slider`], [`slider_vertical`]: sliders for any parameter, with or without
//!   an enable parameter.
//! - [`switch`]: on/off button, LED, two-state pill switch (also for a plain
//!   `bool`).
//! - [`segmented`]: the values of a parameter as adjacent buttons.
//! - [`led`]: a LED.
//! - [`knob`]: knob for any parameter, with or without an enable parameter.
//! - [`text`]: value with `−` and `+` buttons, combo box of the values.
//! - [`param`]: a parameter drawn by key, with the widget of its
//!   [`ParamRenderType`](crate::ui::ParamRenderType) (03/D32-A).
//! - [`view`]: a whole view, slots and rows of widgets (03/D4-B).
//!
//! Adapted from srsynth (`gui/`), with the host gestures fixed (02/D24-A):
//! every value a widget writes is inside a `begin_set_parameter` /
//! `end_set_parameter` pair.

pub mod color;
pub(crate) mod gesture;
pub mod glow_coeff;
pub mod grid;
pub mod knob;
pub mod label;
pub mod led;
pub mod multi_select;
pub mod ordered_select;
pub mod param;
pub mod pitch;
pub mod segmented;
pub mod slider;
pub mod slider_vertical;
pub mod slot_colors;
pub mod slot_layout;
pub mod slot_metrics;
pub mod slot_style;
pub mod switch;
pub mod text;
pub mod theme;
pub mod value;
pub mod view;
