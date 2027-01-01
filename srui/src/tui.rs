// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Views drawn in a terminal with ratatui (plan 03, step 8a; srsynth
//! `srsyntui/src/tui`). Feature `tui`.
//!
//! - [`view`]: a whole view, slots and rows of widgets.
//! - [`widget`]: a parameter, with the widget of its
//!   [`ParamRenderType`](crate::ui::ParamRenderType).
//! - [`style`]: the colors.
//! - [`keys`]: the keys of the commands, from a TOML file.
//!
//! It only draws: the loop of the program and the parameters belong to the
//! project. [`ui::focus`](crate::ui::focus) and
//! [`ui::edit`](crate::ui::edit) turn keys into moves and values.
//!
//! Differences from srsynth:
//! - values are read through [`ParamReader`](srparams::ParamReader), not from a
//!   copy of the parameters;
//! - rows of slots, vertical sliders and sections side by side, as in the GUI;
//! - what does not fit in a slot follows the focus (srsynth cuts it and writes
//!   "+++" in the title);
//! - the color of a value does not depend on the value.

pub mod keys;
pub mod style;
pub mod view;
pub mod widget;
