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

use super::focus::Focus;
use super::order::Order;
use super::view::{Item, OrderedSelectView, PitchPart, PitchPartKind, View};

/// What a key does to the parameter in focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// One step up, or the next choice among those shown; `fine` for a smaller
    /// step.
    Up { fine: bool },
    /// One step down, or the choice before.
    Down { fine: bool },
    /// The next choice of a bool or of an enum, the first after the last; for a
    /// number, on and off if it has an enable parameter.
    /// On a list or a frequency, goes inside; there, a button on and off.
    Toggle,
    /// The default value.
    Reset,
    /// Inside an ordered list: the choice one place before.
    Earlier,
    /// One place after.
    Later,
}

/// Applies `edit` to what is in focus in `view`. Nothing is written if the value
/// would not change.
///
/// A list and a frequency are first entered, with [`Edit::Toggle`]
/// ([`Focus::leave`] goes back); before that only [`Edit::Reset`] acts, on the
/// whole of them.
pub fn edit<P: ParamReader + ParamWriter>(params: &P, view: &View, focus: &mut Focus, edit: Edit) {
    let Some(place) = focus.current() else {
        return;
    };
    let slot = view.slots().nth(place.slot);
    let Some(item) = slot.and_then(|s| s.items().get(place.item)) else {
        return;
    };
    if let Item::Param(p) = item {
        return edit_param(params, p.param, p.enable, &p.hidden_choices, edit);
    }
    if focus.part().is_none() && edit == Edit::Toggle {
        focus.enter();
        return;
    }
    let part = focus.part();
    match item {
        Item::MultiSelect(m) => match part.map(|i| m.buttons.get(i)) {
            Some(Some((p, _))) => edit_param(params, *p, None, &[], edit),
            None if edit == Edit::Reset => {
                for (p, _) in &m.buttons {
                    reset(params, *p);
                }
            }
            _ => {}
        },
        Item::OrderedSelect(o) => edit_order(params, o, focus, edit),
        Item::Pitch(p) => match part.map(|i| p.parts().nth(i)) {
            Some(Some((kind, part))) => edit_pitch(params, kind, part, edit),
            None if edit == Edit::Reset => {
                for (_, part) in p.parts() {
                    reset(params, part.param);
                }
            }
            _ => {}
        },
        _ => {}
    }
}

fn edit_param<P: ParamReader + ParamWriter>(
    params: &P,
    p: ParamRef,
    enable: Option<ParamRef>,
    hidden: &[usize],
    edit: Edit,
) {
    let value = params.normalized(p);
    match edit {
        Edit::Up { fine } => write(params, p, step(params, p, hidden, value, true, fine)),
        Edit::Down { fine } => write(params, p, step(params, p, hidden, value, false, fine)),
        Edit::Toggle => match params.kind(p) {
            ParamKind::Bool | ParamKind::Enum => next_choice(params, p, hidden),
            ParamKind::Float | ParamKind::Int => {
                if let Some(enable) = enable {
                    next_choice(params, enable, &[]);
                }
            }
        },
        Edit::Reset => reset(params, p),
        Edit::Earlier | Edit::Later => {}
    }
}

/// The choice under the cursor; the cursor goes with it.
fn edit_order<P: ParamReader + ParamWriter>(
    params: &P,
    o: &OrderedSelectView,
    focus: &mut Focus,
    edit: Edit,
) {
    let steps = o.choices.len().saturating_sub(1).max(1) as f32;
    let shown = focus.places(o, params);
    let order = Order::new(&shown, o.choices.len());
    let position = focus.part();
    let choice = position.and_then(|i| order.items().get(i).copied());
    let target = match (edit, position, choice) {
        (Edit::Reset, ..) => {
            let default = |p: &ParamRef| (params.default_normalized(*p) * steps).round() as usize;
            o.params.iter().map(default).collect()
        }
        (Edit::Toggle, _, Some(c)) => order.toggled(c).places(),
        // One that is off has no place among the others.
        (Edit::Earlier, Some(i), Some(c)) if i > 0 && order.is_on(c) => {
            order.moved(c, i - 1).places()
        }
        (Edit::Later, Some(i), Some(c)) if order.is_on(c) => order.moved(c, i + 1).places(),
        _ => return,
    };
    if target == shown {
        return;
    }
    for ((p, old), new) in o.params.iter().zip(&shown).zip(&target) {
        if old != new {
            params.set_once(*p, *new as f32 / steps);
        }
    }
    let after = Order::new(&target, o.choices.len());
    let part = after.items().iter().position(|c| Some(*c) == choice);
    focus.wrote(target, part);
}

fn edit_pitch<P: ParamReader + ParamWriter>(
    params: &P,
    kind: PitchPartKind,
    part: &PitchPart,
    edit: Edit,
) {
    let p = part.param;
    let Some(scale) = part.scale else {
        // A parameter of its own; nothing to choose inside a note.
        if edit != Edit::Toggle && is_own(params, kind, p) {
            edit_param(params, p, None, &[], edit);
        }
        return;
    };
    let value = params.normalized(p);
    let next = match edit {
        Edit::Up { fine } => scale.stepped(kind, value, true, fine),
        Edit::Down { fine } => scale.stepped(kind, value, false, fine),
        Edit::Reset if kind == PitchPartKind::Cents => {
            Some(scale.normalized(scale.pitch(value).exact()))
        }
        Edit::Reset => Some(params.default_normalized(p)),
        _ => None,
    };
    if let Some(next) = next {
        write(params, p, next);
    }
}

/// Without a scale a note or an octave must be an enum: see [`PitchPart`].
fn is_own(params: &impl ParamReader, kind: PitchPartKind, p: ParamRef) -> bool {
    kind == PitchPartKind::Cents || params.kind(p) == ParamKind::Enum
}

fn reset<P: ParamReader + ParamWriter>(params: &P, p: ParamRef) {
    write(params, p, params.default_normalized(p));
}

/// One step from `value`, over the choices that are not shown; `value` itself if
/// there is none that way.
fn step(
    params: &impl ParamReader,
    p: ParamRef,
    hidden: &[usize],
    value: f32,
    up: bool,
    fine: bool,
) -> f32 {
    let mut from = value;
    loop {
        let next = params.step_from(p, from, up, fine);
        if next == from {
            return value;
        }
        if !is_hidden(params, p, hidden, next) {
            return next;
        }
        from = next;
    }
}

/// Whether `value` is one of the choices `hidden`.
fn is_hidden(params: &impl ParamReader, p: ParamRef, hidden: &[usize], value: f32) -> bool {
    let index = |steps| (value * steps as f32).round() as usize;
    params
        .step_count(p)
        .is_some_and(|steps| hidden.contains(&index(steps)))
}

fn next_choice<P: ParamReader + ParamWriter>(params: &P, p: ParamRef, hidden: &[usize]) {
    let value = params.normalized(p);
    let mut next = step(params, p, hidden, value, true, false);
    if next == value {
        // The first one that is shown.
        next = 0.0;
        if is_hidden(params, p, hidden, next) {
            next = step(params, p, hidden, next, true, false);
        }
    }
    write(params, p, next);
}

fn write<P: ParamReader + ParamWriter>(params: &P, p: ParamRef, value: f32) {
    if value != params.normalized(p) {
        params.set_once(p, value);
    }
}
