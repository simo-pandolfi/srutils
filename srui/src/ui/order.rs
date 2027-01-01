// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The order of some choices, kept in as many parameters as the places.
//!
//! Each parameter says which choice is in its place, and its first choice, 0,
//! means that the place is empty. A choice appears once: if the host puts it in
//! two places, the first one counts.

/// Choices in order: those that are on, then the others as the parameter has
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    items: Vec<usize>,
    on: usize,
    places: usize,
}

impl Order {
    /// `places`: the choice of each parameter; `choices`: how many the parameter
    /// has, with the empty one.
    pub fn new(places: &[usize], choices: usize) -> Self {
        let mut items: Vec<usize> = Vec::with_capacity(choices);
        for &choice in places {
            if (1..choices).contains(&choice) && !items.contains(&choice) {
                items.push(choice);
            }
        }
        let on = items.len();
        for choice in 1..choices {
            if !items[..on].contains(&choice) {
                items.push(choice);
            }
        }
        let places = places.len();
        Self { items, on, places }
    }

    /// Every choice but the empty one, those that are on first.
    pub fn items(&self) -> &[usize] {
        &self.items
    }

    pub fn is_on(&self, choice: usize) -> bool {
        self.items[..self.on].contains(&choice)
    }

    /// The choice for each parameter, without empty places between them.
    pub fn places(&self) -> Vec<usize> {
        let mut places = self.items[..self.on].to_vec();
        places.resize(self.places, 0);
        places
    }

    /// Turns `choice` off, or on after the last one. Nothing changes if every
    /// place is taken.
    pub fn toggled(&self, choice: usize) -> Self {
        let mut places = self.items[..self.on].to_vec();
        if self.is_on(choice) {
            places.retain(|c| *c != choice);
        } else if self.on < self.places {
            places.push(choice);
        }
        self.with(places)
    }

    /// Moves `choice` to the position `to` of [`items`](Self::items). One that is
    /// on stays on, at most the last of them; one that is off turns on if it goes
    /// before another that is on, as long as there is a place.
    pub fn moved(&self, choice: usize, to: usize) -> Self {
        let mut places = self.items[..self.on].to_vec();
        if self.is_on(choice) {
            places.retain(|c| *c != choice);
            places.insert(to.min(places.len()), choice);
        } else if to < self.on && self.on < self.places {
            places.insert(to, choice);
        }
        self.with(places)
    }

    fn with(&self, mut on: Vec<usize>) -> Self {
        on.resize(self.places, 0);
        Self::new(&on, self.items.len() + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_appears_once() {
        // Twice the same, a hole, and one that does not exist.
        let order = Order::new(&[3, 0, 1, 3, 9], 6);
        assert_eq!(order.items(), [3, 1, 2, 4, 5]);
        assert_eq!(order.places(), [3, 1, 0, 0, 0]);
        assert!(order.is_on(1) && !order.is_on(2));
    }

    #[test]
    fn a_click_turns_off_or_adds_at_the_end() {
        let order = Order::new(&[3, 1, 4, 0, 0], 6);
        assert_eq!(order.toggled(1).places(), [3, 4, 0, 0, 0]);
        assert_eq!(order.toggled(5).places(), [3, 1, 4, 5, 0]);
        assert_eq!(order.toggled(1).toggled(1).places(), [3, 4, 1, 0, 0]);
    }

    #[test]
    fn a_move_makes_room() {
        let order = Order::new(&[3, 1, 4, 0, 0], 6);
        assert_eq!(order.moved(3, 1).places(), [1, 3, 4, 0, 0]);
        assert_eq!(order.moved(4, 0).places(), [4, 3, 1, 0, 0]);
        // It never goes among those that are off.
        assert_eq!(order.moved(3, 4).places(), [1, 4, 3, 0, 0]);
        // One that is off turns on only before another that is on.
        assert_eq!(order.moved(5, 1).places(), [3, 5, 1, 4, 0]);
        assert_eq!(order.moved(5, 3), order);
    }

    #[test]
    fn without_a_place_nothing_changes() {
        let order = Order::new(&[3, 1], 6);
        assert_eq!(order.toggled(2), order);
        assert_eq!(order.moved(2, 0), order);
        assert_eq!(order.moved(1, 0).places(), [1, 3]);
    }
}
