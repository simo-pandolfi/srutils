// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Parameters seen through a key instead of a plugin library (plan 03,
//! D12-B, D15-A, D16).
//!
//! - [`key`]: the key (module, index, name) and its id convention (D27-C):
//!   `vco[1].waveform` for a module with several instances, `vcf.cutoff` for a
//!   module with one (index 0).
//! - [`convention`]: checks a project's ids (convention, duplicates, 31-bit
//!   hash collisions), for its tests.
//! - [`table`]: the parameters of a plugin, looked up once by key; a
//!   [`ParamRef`] is a dense, copyable handle.
//! - [`access`]: the neutral interfaces [`ParamReader`] and [`ParamWriter`]
//!   that widgets, layout, terminal UI and MIDI use (D29-A: explicit gestures
//!   plus `set_once`).
//! - `nice` (feature `nice-plug`, on by default): the adapter over
//!   nice-plug's parameters and `ParamSetter`.
//!
//! The DSP does not use this crate: it reads plain structures filled by the
//! project's own boundary functions (D15-A).

pub mod access;
pub mod convention;
pub mod key;
#[cfg(feature = "nice-plug")]
pub mod nice;
pub mod table;

pub use access::{ParamReader, ParamWriter};
pub use key::{KeyError, ParamKey};
pub use table::{ParamRef, ParamTable, TableError};
