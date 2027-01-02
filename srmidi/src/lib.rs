// srmidi - MIDI controllers for the parameters of a plugin
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! MIDI controllers that move parameters, outside a DAW (plan 03, D44-C; from
//! srsynth's `srmidi`, without its parameters).
//!
//! - [`map`]: the file that says which control change (CC) moves which
//!   parameter, with the ids of [`srparams`].
//! - [`input`]: the messages received, turned into values of the parameters.
//! - [`message`]: the bytes of a port read as notes and control changes.
//! - `ports`, with the feature of the same name: all the MIDI inputs of the
//!   computer at once, each with its name.
//!
//! The map does not ask where the messages come from: `ports`, or a plugin
//! library that gives one port. The values go through
//! [`ParamWriter`](srparams::ParamWriter), as those of the mouse do, not on the
//! audio thread. In a DAW the controllers belong to the DAW.

pub mod input;
pub mod map;
pub mod message;
#[cfg(feature = "ports")]
pub mod ports;

pub use input::{CcInput, CcMessage};
pub use map::{CcBinding, CcMap, CcMapError, CcShift};
pub use message::Message;
