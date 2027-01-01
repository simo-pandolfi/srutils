// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The part of the UI that does not depend on a toolkit (02/D27-A): shared by
//! the egui rendering ([`crate::egui`]) and by the terminal one (`crate::tui`,
//! feature `tui`).
//!
//! - How a parameter is drawn: [`ParamRenderType`], [`RenderableLabelMode`],
//!   [`WidgetDimension`].
//! - [`layout`]: slots and views, read from a TOML file (03/D4-B, D5-A).
//! - [`view`]: a view of the layout tied to the parameters, ready to be drawn.
//! - [`flow`]: how the items of a slot go into sections and rows.
//! - [`focus`]: the parameter the keyboard acts on; [`edit`]: what it does.
//! - [`order`]: some choices in an order of their own.
//! - [`pitch`]: a frequency as a note, an octave and cents.
//! - [`ParamItem`]: an item written in the code instead of a file.
//!
//! Each toolkit gives its own measures, places the slots and draws; what is not
//! a list of parameters (srsynth's modulation matrix) is a custom slot of the
//! project.

pub mod edit;
pub mod flow;
pub mod focus;
pub mod layout;
pub mod order;
pub mod pitch;
pub mod value;
pub mod view;

use serde::Deserialize;
use srparams::StaticKey;

/// Where a widget's label goes (srsynth `RenderableLabelMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum RenderableLabelMode {
    /// In a label column to the left of the widget.
    #[default]
    Left,
    /// Above the widget (knobs).
    Above,
    /// Below the widget (knobs).
    Below,
    /// No label and no space for it.
    Nospace,
    /// No label; the caller draws it, or none is wanted.
    Hidden,
}

/// Size of a widget in its row (srsynth `WidgetDimension`, without its
/// `ModPatch` variant: the palette is the widget's
/// [`ThemeRole`], 03/D24-B).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WidgetDimension {
    #[default]
    Regular,
    /// Fits a compact row next to a knob.
    Compact,
}

/// Color role of a widget (03/D24-B; srsynth `ThemeModuleCategory`).
///
/// In a layout file: `role = "Modulation"`. The terminal does not use it.
///
/// Also the index of the per-role arrays (`Theme::categories`,
/// `SlotColors::categories`, `SlotStyle::widget_styles`): the discriminants
/// are `0..COUNT` in declaration order, checked at compile time below. Not
/// exhaustive: a role can be added without breaking the users of the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[non_exhaustive]
pub enum ThemeRole {
    /// Ordinary parameters (srsynth audio, control and effect modules).
    #[default]
    Main,
    /// Modulation amounts (srsynth mod patch).
    Modulation,
}

impl ThemeRole {
    /// Number of roles: the length of every per-role array.
    pub const COUNT: usize = 2;

    /// Every role, in index order.
    pub const ALL: [ThemeRole; Self::COUNT] = [ThemeRole::Main, ThemeRole::Modulation];

    /// Index of the role in the per-role arrays.
    pub const fn index(self) -> usize {
        self as usize
    }
}

// `ALL` lists the roles in discriminant order: `ALL[i].index() == i`.
const _: () = {
    let mut i = 0;
    while i < ThemeRole::COUNT {
        assert!(ThemeRole::ALL[i].index() == i);
        i += 1;
    }
};

/// How a parameter is drawn. The names of srsynth's `ParamRenderType`; only
/// the kinds srui draws today (03/D33-A).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum ParamRenderType {
    /// The value as text, for any parameter: a combo box for an enum or a
    /// bool, the number with `−` and `+` for a float or an integer.
    #[default]
    Text,
    /// LED with click to toggle: a parameter with two values (`step_count() ==
    /// Some(1)`).
    SingleSwitch,
    /// Two-state pill switch: a parameter with two values (`step_count() ==
    /// Some(1)`), its texts on the two sides.
    DoubleSwitch,
    /// The values as adjacent buttons: a stepped parameter with a few of them
    /// (two to six).
    Segmented,
    /// Horizontal slider, any parameter.
    SliderHorizontal,
    /// Vertical slider, any parameter, with value and label below it.
    SliderVertical,
    /// Small knob, any parameter, with its value and its label.
    KnobSmall,
    /// Medium knob.
    KnobMedium,
    /// Large knob.
    KnobLarge,
}

/// A parameter of a layout written in the code: its key and how to draw it
/// (in srsynth, `ConfigParamItem` read from TOML; 03/D32-A).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamItem {
    pub key: StaticKey,
    pub render: ParamRenderType,
}

impl ParamItem {
    pub const fn new(key: StaticKey, render: ParamRenderType) -> Self {
        Self { key, render }
    }
}

/// The text of a value, with a leading number of more than 3 decimals rounded
/// to 3 and its trailing zeros removed (a plain `FloatParam` of nice-plug prints
/// a raw `f32` such as `0.38000003`).
pub fn short_value(text: String) -> String {
    let (number, unit) = match text.split_once(' ') {
        Some((number, unit)) => (number, Some(unit)),
        None => (text.as_str(), None),
    };
    let decimals = number.split_once('.').map_or(0, |(_, d)| d.len());
    let Some(value) = number.parse::<f32>().ok().filter(|_| decimals > 3) else {
        return text;
    };
    let rounded = format!("{value:.3}");
    let short = rounded.trim_end_matches('0').trim_end_matches('.');
    match unit {
        Some(unit) => format!("{short} {unit}"),
        None => short.to_string(),
    }
}
