// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Prints the color snapshots of the dark and light themes, to compare them
//! between versions or with srsynth:
//!
//! ```text
//! cargo run -p srui --example dump_colors
//! ```

use srui::egui::slot_colors::SlotColors;
use srui::egui::theme::Theme;

fn main() {
    println!(
        "{:#?}\n{:#?}",
        SlotColors::from_theme(&Theme::dark()),
        SlotColors::from_theme(&Theme::light())
    );
}
