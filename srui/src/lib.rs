// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Common UI of DIY 1978 Drums and srsynth.
//!
//! - [`ui`]: the part that does not depend on a toolkit (02/D27-A), shared by
//!   the egui rendering and by the terminal one.
//! - [`egui`]: theme, styles and widgets for egui.
//! - `tui`, with the feature of the same name: views in a terminal, with ratatui.
//!
//! The crate knows nothing of a particular plugin: widgets are written against
//! nice-plug's [`Param`](nice_plug::params::Param) and
//! [`ParamSetter`](nice_plug::prelude::ParamSetter) only (02/D3bis-A).

pub mod egui;
#[cfg(feature = "tui")]
pub mod tui;
pub mod ui;
