// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Neutral reading and writing of parameters (plan 03, D15-A, D29-A).
//!
//! Widgets, layout, terminal UI and MIDI use only these traits; an adapter
//! implements them over a plugin library (`nice` for nice-plug). Values are
//! normalized, `0.0..=1.0`.
//!
//! Writing follows the host's gestures: every value is inside a
//! [`begin`](ParamWriter::begin) / [`end`](ParamWriter::end) pair, so that the
//! host records one undo step and one automation edit per gesture. A drag
//! spans many UI frames: `begin` when it starts, `set_normalized` while it
//! moves, `end` when it stops. A value written at once (a click, a reset, a
//! key of the terminal UI) uses [`set_once`](ParamWriter::set_once).
//!
//! Smoothing is not here: a written value becomes the target of the
//! parameter's smoother on the audio thread, as before.

use crate::key::ParamKey;
use crate::table::ParamRef;

/// Type of a parameter, as far as a UI needs it: a float or an integer moves up
/// and down, a bool or an enum is chosen from a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    Float,
    Int,
    Bool,
    Enum,
}

/// Reading a parameter's value and description.
pub trait ParamReader {
    /// The parameter of `key`, if there is one.
    fn find(&self, key: &ParamKey) -> Option<ParamRef>;
    fn kind(&self, p: ParamRef) -> ParamKind;
    /// Current value, without modulation.
    fn normalized(&self, p: ParamRef) -> f32;
    fn default_normalized(&self, p: ParamRef) -> f32;
    /// Number of steps minus one for a stepped parameter (integer, bool,
    /// enum); `None` for a continuous one.
    fn step_count(&self, p: ParamRef) -> Option<usize>;
    /// The next stepped value from `from`, up (`next`) or down; `finer` for a
    /// smaller step of a continuous parameter.
    fn step_from(&self, p: ParamRef, from: f32, next: bool, finer: bool) -> f32;
    /// Text of the current value, with unit.
    fn text(&self, p: ParamRef) -> String;
    /// Text of `normalized`, with unit.
    fn text_of(&self, p: ParamRef, normalized: f32) -> String;
    /// Name shown to the user.
    fn name(&self, p: ParamRef) -> &str;
    /// Not shown to the host (nice-plug: `ParamFlags::HIDDEN`); a UI shows it
    /// only where the host is absent, e.g. in a standalone (02/D20-A).
    fn is_hidden(&self, p: ParamRef) -> bool;
}

/// Writing parameters inside host gestures.
pub trait ParamWriter {
    /// Opens a gesture on `p`.
    fn begin(&self, p: ParamRef);
    /// Writes a value; only between [`begin`](Self::begin) and
    /// [`end`](Self::end).
    fn set_normalized(&self, p: ParamRef, normalized: f32);
    /// Closes the gesture on `p`.
    fn end(&self, p: ParamRef);

    /// One value as a complete gesture: `begin`, `set_normalized`, `end`.
    fn set_once(&self, p: ParamRef, normalized: f32) {
        self.begin(p);
        self.set_normalized(p, normalized);
        self.end(p);
    }
}
