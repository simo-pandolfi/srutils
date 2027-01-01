// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Colors of the terminal (srsynth `tui_style.rs`).

use ratatui::style::{Color, Modifier, Style};

/// The colors of a view; [`TuiStyle::default`] has those of srsynth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuiStyle {
    pub border: Style,
    /// Border and title of the slot in focus.
    pub border_focus: Style,
    pub header: Style,
    pub subsection: Style,
    pub label: Style,
    /// Label of the parameter in focus.
    pub label_focus: Style,
    pub value: Style,
    /// What is off: the other text of a switch, the empty part of a slider.
    pub inactive: Style,
    /// Pointer of a knob.
    pub indicator: Style,
    pub separator: Style,
    /// A modulation patch that is on: label, value and pointer.
    pub modulation: Style,
    /// Label of a modulation patch that is off; the rest is `inactive`.
    pub modulation_off: Style,
    /// The read-only values, by [`ValueStatus`](crate::ui::value::ValueStatus).
    pub normal: Style,
    pub warning: Style,
    pub critical: Style,
}

impl Default for TuiStyle {
    fn default() -> Self {
        let fg = |color| Style::new().fg(color);
        Self {
            border: fg(Color::White),
            border_focus: fg(Color::Yellow).add_modifier(Modifier::BOLD),
            header: fg(Color::Rgb(148, 152, 209)).add_modifier(Modifier::BOLD),
            subsection: fg(Color::Rgb(180, 185, 100)).add_modifier(Modifier::BOLD),
            label: Style::new(),
            label_focus: fg(Color::White).bg(Color::Blue),
            value: fg(Color::White).add_modifier(Modifier::BOLD),
            inactive: fg(Color::DarkGray),
            indicator: fg(Color::LightGreen),
            separator: fg(Color::DarkGray),
            modulation: fg(Color::Rgb(200, 90, 90)),
            modulation_off: fg(Color::Rgb(106, 42, 42)),
            normal: fg(Color::LightGreen),
            warning: fg(Color::Yellow),
            critical: fg(Color::LightRed),
        }
    }
}
