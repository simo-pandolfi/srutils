// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Changing a parameter from the keyboard, the same for every toolkit (srsynth
//! `input/slot_input.rs`).
//!
//! The keys belong to the project: it turns them into an [`Edit`], and [`edit`]
//! writes the value inside a host gesture.

use srparams::{ParamKind, ParamReader, ParamRef, ParamWriter};

use super::focus::FocusItem;

/// What a key does to the parameter in focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// One step up, or the next choice; `fine` for a smaller step.
    Up { fine: bool },
    /// One step down, or the choice before.
    Down { fine: bool },
    /// The next choice of a bool or of an enum, the first after the last; for a
    /// number, on and off if it has an enable parameter.
    Toggle,
    /// The default value.
    Reset,
}

/// Applies `edit` to the parameter in focus. Nothing is written if the value
/// would not change.
pub fn edit<P: ParamReader + ParamWriter>(params: &P, focus: FocusItem, edit: Edit) {
    let p = focus.param;
    let value = params.normalized(p);
    match edit {
        Edit::Up { fine } => write(params, p, params.step_from(p, value, true, fine)),
        Edit::Down { fine } => write(params, p, params.step_from(p, value, false, fine)),
        Edit::Toggle => match params.kind(p) {
            ParamKind::Bool | ParamKind::Enum => next_choice(params, p),
            ParamKind::Float | ParamKind::Int => {
                if let Some(enable) = focus.enable {
                    next_choice(params, enable);
                }
            }
        },
        Edit::Reset => write(params, p, params.default_normalized(p)),
    }
}

fn next_choice<P: ParamReader + ParamWriter>(params: &P, p: ParamRef) {
    let value = params.normalized(p);
    let next = params.step_from(p, value, true, false);
    write(params, p, if next == value { 0.0 } else { next });
}

fn write<P: ParamReader + ParamWriter>(params: &P, p: ParamRef, value: f32) {
    if value != params.normalized(p) {
        params.set_once(p, value);
    }
}
