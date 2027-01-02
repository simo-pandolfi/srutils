// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The parameter of a view that the keyboard acts on (srsynth
//! `LayoutNavigator`).
//!
//! A list ([`Item::MultiSelect`], [`Item::OrderedSelect`]) and a frequency
//! ([`Item::Pitch`]) are one stop: the cursor goes inside
//! ([`enter`](Focus::enter)) to move among their parts, until it leaves.

use std::time::{Duration, Instant};

use srparams::{ParamReader, ParamRef};

use super::order::Order;
use super::view::{Item, OrderedSelectView, View};

/// How long what was written is waited for.
const WRITE_TIMEOUT: Duration = Duration::from_millis(500);

/// Where a parameter, a list or a frequency is in a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FocusItem {
    /// Position of its slot, in reading order ([`View::slots`]).
    pub slot: usize,
    /// Position among the items of the slot ([`Slot::items`](super::view::Slot::items)).
    pub item: usize,
    /// The first one, of a list or of a frequency.
    pub param: ParamRef,
    /// The bool that switches it on and off: it has no place of its own.
    pub enable: Option<ParamRef>,
    /// Buttons of a list, or fields of a frequency; 0 for a parameter.
    pub parts: usize,
}

/// What was written to an ordered list and the parameters may not have yet: a
/// host gives the values back with its next block of audio. Without it, a second
/// key pressed at once would start from the order before the first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Written {
    slot: usize,
    item: usize,
    places: Vec<usize>,
    at: Instant,
}

/// A cursor over the parameters of a view, in reading order and cyclic. Custom
/// slots and items have their own keys in the project.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Focus {
    items: Vec<FocusItem>,
    current: usize,
    /// Inside a list or a frequency: on this part.
    part: Option<usize>,
    /// The other parameters of the lists and of the frequencies, with their
    /// place in `items`.
    others: Vec<(ParamRef, usize)>,
    written: Option<Written>,
}

impl Focus {
    /// On the first parameter of `view`.
    pub fn new(view: &View) -> Self {
        let mut focus = Self::default();
        for (slot, s) in view.slots().enumerate() {
            for (item, i) in s.items().iter().enumerate() {
                let (params, parts) = match i {
                    Item::Param(p) => (vec![p.param], 0),
                    Item::MultiSelect(m) => {
                        let params: Vec<_> = m.buttons.iter().map(|(p, _)| *p).collect();
                        (params, m.buttons.len())
                    }
                    Item::OrderedSelect(o) => (o.params.clone(), o.choices.len().max(1) - 1),
                    Item::Pitch(p) => {
                        let params: Vec<_> = p.parts().map(|(_, part)| part.param).collect();
                        let parts = params.len();
                        (params, parts)
                    }
                    _ => continue,
                };
                let Some((&param, others)) = params.split_first() else {
                    continue;
                };
                let enable = match i {
                    Item::Param(p) => p.enable,
                    _ => None,
                };
                let place = focus.items.len();
                focus.others.extend(others.iter().map(|p| (*p, place)));
                focus.items.push(FocusItem {
                    slot,
                    item,
                    param,
                    enable,
                    parts,
                });
            }
        }
        focus
    }

    /// `None` if the view has no parameters.
    pub fn current(&self) -> Option<FocusItem> {
        self.items.get(self.current).copied()
    }

    /// Inside a list or a frequency, the part: of an ordered list, the position
    /// in its [`Order`].
    pub fn part(&self) -> Option<usize> {
        self.part
    }

    /// Goes inside the list or the frequency in focus, on its first part;
    /// `false` if there is nothing to enter.
    pub fn enter(&mut self) -> bool {
        let can = self.part.is_none() && self.current().is_some_and(|i| i.parts > 0);
        if can {
            self.part = Some(0);
        }
        can
    }

    /// Back to the whole list or frequency; `false` if the cursor was not
    /// inside, and then the key is free for something else.
    pub fn leave(&mut self) -> bool {
        self.part.take().is_some()
    }

    /// To the next parameter; after the last one, the first. Inside a list or a
    /// frequency, to its next part in the same way.
    pub fn next_item(&mut self) {
        self.step(|i, n| (i + 1) % n);
    }

    /// To the previous parameter, or part; before the first one, the last.
    pub fn prev_item(&mut self) {
        self.step(|i, n| (i + n - 1) % n);
    }

    /// Inside a list or a frequency, to its next part, as
    /// [`next_item`](Self::next_item); elsewhere stays. For the horizontal arrows:
    /// the parts are side by side.
    pub fn next_part(&mut self) {
        if self.part.is_some() {
            self.next_item();
        }
    }

    /// To the previous part.
    pub fn prev_part(&mut self) {
        if self.part.is_some() {
            self.prev_item();
        }
    }

    fn step(&mut self, to: impl Fn(usize, usize) -> usize) {
        let Some(item) = self.current() else {
            return;
        };
        match self.part {
            Some(part) if item.parts > 0 => self.part = Some(to(part, item.parts)),
            _ => self.current = to(self.current, self.items.len()),
        }
    }

    /// To the first parameter of the next slot that has any.
    pub fn next_slot(&mut self) {
        self.leave_slot(Self::next_item);
    }

    /// To the last parameter of the previous slot that has any.
    pub fn prev_slot(&mut self) {
        self.leave_slot(Self::prev_item);
    }

    /// Moves by `step` up to another slot; stays if there is only one.
    fn leave_slot(&mut self, step: fn(&mut Self)) {
        self.leave();
        let start = self.current;
        let Some(from) = self.current().map(|i| i.slot) else {
            return;
        };
        loop {
            step(self);
            if self.current == start || self.items[self.current].slot != from {
                return;
            }
        }
    }

    /// To the first place of `param` (a click, a MIDI controller); `false` if
    /// the view does not show it.
    pub fn go_to(&mut self, param: ParamRef) -> bool {
        let first = self.items.iter().position(|i| i.param == param);
        let other = || self.others.iter().find(|(p, _)| *p == param);
        match first.or_else(|| other().map(|(_, place)| *place)) {
            Some(i) => {
                if i != self.current {
                    self.leave();
                }
                self.current = i;
                true
            }
            None => false,
        }
    }

    /// The choice in each place of `o`, the list in focus: what was just written,
    /// until the parameters have it.
    pub(crate) fn places(&self, o: &OrderedSelectView, params: &impl ParamReader) -> Vec<usize> {
        let here = |w: &&Written| {
            let current = self.current().map(|i| (i.slot, i.item));
            current == Some((w.slot, w.item)) && w.at.elapsed() < WRITE_TIMEOUT
        };
        match self.written.as_ref().filter(here) {
            Some(w) => w.places.clone(),
            None => o.places(params),
        }
    }

    /// The order of `o`, the list in focus, with what was just written to it.
    pub fn order(&self, o: &OrderedSelectView, params: &impl ParamReader) -> Order {
        Order::new(&self.places(o, params), o.choices.len())
    }

    /// After writing `places` to the ordered list in focus: the cursor, if it is
    /// inside, goes to `part`.
    pub(crate) fn wrote(&mut self, places: Vec<usize>, part: Option<usize>) {
        if let Some(FocusItem { slot, item, .. }) = self.current() {
            let at = Instant::now();
            self.written = Some(Written {
                slot,
                item,
                places,
                at,
            });
        }
        if self.part.is_some() {
            self.part = part.or(self.part);
        }
    }
}
