// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The parameter of a view that the keyboard acts on (srsynth
//! `LayoutNavigator`).

use srparams::ParamRef;

use super::view::{Item, View};

/// Where a parameter is in a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FocusItem {
    /// Position of its slot, in reading order ([`View::slots`]).
    pub slot: usize,
    /// Position among the items of the slot ([`Slot::items`](super::view::Slot::items)).
    pub item: usize,
    pub param: ParamRef,
    /// The bool that switches it on and off: it has no place of its own.
    pub enable: Option<ParamRef>,
}

/// A cursor over the parameters of a view, in reading order and cyclic. Custom
/// slots and items have their own keys in the project.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Focus {
    items: Vec<FocusItem>,
    current: usize,
}

impl Focus {
    /// On the first parameter of `view`.
    pub fn new(view: &View) -> Self {
        let mut items = Vec::new();
        for (slot, s) in view.slots().enumerate() {
            for (item, i) in s.items().iter().enumerate() {
                if let Item::Param(p) = i {
                    items.push(FocusItem {
                        slot,
                        item,
                        param: p.param,
                        enable: p.enable,
                    });
                }
            }
        }
        Self { items, current: 0 }
    }

    /// `None` if the view has no parameters.
    pub fn current(&self) -> Option<FocusItem> {
        self.items.get(self.current).copied()
    }

    /// To the next parameter; after the last one, the first.
    pub fn next_item(&mut self) {
        if !self.items.is_empty() {
            self.current = (self.current + 1) % self.items.len();
        }
    }

    /// To the previous parameter; before the first one, the last.
    pub fn prev_item(&mut self) {
        let n = self.items.len();
        if n > 0 {
            self.current = (self.current + n - 1) % n;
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
        match self.items.iter().position(|i| i.param == param) {
            Some(i) => {
                self.current = i;
                true
            }
            None => false,
        }
    }
}
