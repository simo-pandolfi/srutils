// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Light and dark themes.
//!
//! From srsynth `gui/theme.rs`, with the same structure (03/D23-A): a [`Theme`]
//! is the source of every color and shape value; it is turned into flat,
//! copyable snapshots ([`SlotColors`](super::slot_colors::SlotColors),
//! [`SlotLayout`](super::slot_layout::SlotLayout)) when it changes, and widgets
//! read only those, through [`SlotStyle`](super::slot_style::SlotStyle).
//!
//! Slider, knob and text colors depend on the widget's [`ThemeRole`]
//! (03/D24-B): `Main` for ordinary parameters, `Modulation` for modulation
//! amounts. Each role has one Oklch hue per theme; every slider color is
//! derived from it through the theme's [`ColorRecipe`], so the two roles get
//! the same lightness and chroma.
//!
//! Present: what the widgets of this crate use, plus slot frame, sub-section
//! and header colors for the slot layout. srsynth's top bar, profiler
//! and mod matrix themes stay in srsynth.

use ::egui::{Color32, Context, CornerRadius, Margin, vec2};

use super::color::{oklch_adjust, oklch_color};
pub use crate::ui::ThemeRole;
use crate::ui::value::ValueStatus;

const WIDGET_SPACING: f32 = 5.0;
const WIDGET_GAP: f32 = 5.0;

const SLOT_BORDER_WIDTH: f32 = 1.0;
const SLOT_PADDING: Margin = Margin::symmetric(3, 3);
const SLOT_MARGIN: Margin = Margin::same(2);
const SLOT_ROUNDING: CornerRadius = CornerRadius::same(10);

const SUB_SECTION_BORDER_WIDTH: f32 = 1.0;
const SUB_SECTION_GROUP_GAP: f32 = 4.0;
const SUB_SECTION_TITLE_FONT_SIZE: f32 = 14.0;
const SUB_SECTION_ROUNDING: CornerRadius = CornerRadius::same(10);

/// Text color of the dark theme.
const DARK_TEXT_COLOR: Color32 = Color32::from_rgb(220, 225, 235);
/// Text color of the light theme.
const LIGHT_TEXT_COLOR: Color32 = Color32::from_rgb(50, 50, 70);

/// Hue (Oklch degrees) of the `Main` role, dark theme (srsynth audio modules).
pub const DARK_MAIN_HUE: f32 = 233.0;
/// Hue of the `Main` role, light theme.
pub const LIGHT_MAIN_HUE: f32 = 203.9;
/// Hue of the `Modulation` role, dark theme (srsynth mod patch).
pub const DARK_MODULATION_HUE: f32 = 46.5;
/// Hue of the `Modulation` role, light theme.
pub const LIGHT_MODULATION_HUE: f32 = 55.0;

/// Label color of the `Modulation` role in the light theme.
const LIGHT_MODULATION_TEXT_COLOR: Color32 = Color32::from_rgb(165, 75, 75);

fn dark_main_base() -> Color32 {
    DARK_RECIPE.base_color(DARK_MAIN_HUE)
}
fn light_main_base() -> Color32 {
    LIGHT_RECIPE.base_color(LIGHT_MAIN_HUE)
}
fn dark_modulation_base() -> Color32 {
    DARK_RECIPE.base_color(DARK_MODULATION_HUE)
}
fn light_modulation_base() -> Color32 {
    LIGHT_RECIPE.base_color(LIGHT_MODULATION_HUE)
}

// ============================================================================
// THEME KIND
// ============================================================================

/// The available themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeKind {
    #[default]
    Dark,
    Light,
}

impl ThemeKind {
    /// Human-readable name.
    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Dark => "Dark",
            ThemeKind::Light => "Light",
        }
    }

    /// Every theme, for a selector.
    pub fn all() -> &'static [ThemeKind] {
        &[ThemeKind::Dark, ThemeKind::Light]
    }

    /// The other theme.
    pub fn toggled(self) -> Self {
        match self {
            ThemeKind::Dark => ThemeKind::Light,
            ThemeKind::Light => ThemeKind::Dark,
        }
    }
}

// ============================================================================
// COMPONENT THEMES
// ============================================================================

/// Text colors that do not depend on the role. Label and value colors are in
/// [`CategoryTextTheme`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextTheme {
    /// Header layout item text.
    pub header_color: Color32,
    /// Text of a parameter not found (error).
    pub error_text: Color32,
}

/// A LED: body on and off, border (srsynth `LEDTheme`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LedTheme {
    pub led_on: Color32,
    pub led_off: Color32,
    pub led_border_normal: Color32,
}

impl LedTheme {
    /// Green, dark theme.
    pub fn dark_green() -> Self {
        Self {
            led_on: Color32::from_rgb(0, 255, 0),
            led_off: Color32::from_gray(60),
            led_border_normal: Color32::from_gray(120),
        }
    }

    /// Red, dark theme.
    pub fn dark_red() -> Self {
        Self {
            led_on: Color32::from_rgb(255, 30, 30),
            led_off: Color32::from_rgb(70, 25, 25),
            led_border_normal: Color32::from_gray(120),
        }
    }

    /// Red, light theme.
    pub fn light_red() -> Self {
        Self {
            led_on: Color32::from_rgb(220, 30, 30),
            led_off: Color32::from_rgb(200, 170, 170),
            led_border_normal: Color32::from_rgb(160, 165, 180),
        }
    }

    /// Green, light theme.
    pub fn light_green() -> Self {
        Self {
            led_on: Color32::from_rgb(0, 180, 60),
            led_off: Color32::from_rgb(200, 200, 210),
            led_border_normal: Color32::from_gray(120),
        }
    }
}

/// The colors of a [`ValueStatus`]: LED, meters and texts of the read-only values
/// (srsynth `ProfilerTheme`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatusTheme {
    pub normal: Color32,
    pub warning: Color32,
    pub critical: Color32,
}

impl StatusTheme {
    pub fn of(&self, status: ValueStatus) -> Color32 {
        match status {
            ValueStatus::Normal => self.normal,
            ValueStatus::Warning => self.warning,
            ValueStatus::Critical => self.critical,
        }
    }
}

/// On/off button, and the LED switch (srsynth `SingleSwitchTheme`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SingleSwitchTheme {
    pub on_fill: Color32,
    pub on_hover_fill: Color32,
    pub off_fill: Color32,
    pub off_hover_fill: Color32,
    pub border: Color32,
    pub border_hover: Color32,
    pub text_on: Color32,
    pub text_off: Color32,
    pub led: LedTheme,
}

/// Two-state pill switch (srsynth `DoubleSwitchTheme`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoubleSwitchTheme {
    pub track_hover: Color32,
    pub track_normal: Color32,
    pub track_border: Color32,
    /// Label of the selected state.
    pub label_active: Color32,
    /// Label of the other state.
    pub label_inactive: Color32,
    pub circle_fill: Color32,
    pub circle_hover: Color32,
    pub circle_inner: Color32,
    /// Glow around the circle on hover (alpha in the bytes).
    pub circle_glow: Color32,
}

/// Segmented switch (srsynth `SegmentedSwitchTheme`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentedSwitchTheme {
    pub selected_fill: Color32,
    pub selected_hover: Color32,
    pub normal_fill: Color32,
    pub normal_hover: Color32,
    pub text_selected: Color32,
    pub text_normal: Color32,
    pub border: Color32,
    /// A button that is on, but not heard.
    pub level_min: Color32,
    /// A button that is on, and the only one heard.
    pub level_max: Color32,
    /// Over a light button with a level.
    pub text_level_dark: Color32,
}

/// Horizontal and vertical slider (srsynth `SliderTheme`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderTheme {
    /// Center mark of a bipolar slider.
    pub tick: Color32,
    pub value_text: Color32,
    /// Line over a disabled slider.
    pub disabled_line: Color32,

    pub fill_normal: Color32,
    pub fill_dragged: Color32,
    pub fill_disabled: Color32,
    pub fill_disabled_dragged: Color32,

    pub track_normal: Color32,
    pub track_hover: Color32,
    pub track_disabled: Color32,
    pub track_disabled_hover: Color32,

    pub handle_normal: Color32,
    pub handle_hover: Color32,
    pub handle_dragged: Color32,
    pub handle_glow: Color32,
    /// Drop shadow beneath the handle.
    pub handle_shadow: Color32,
    /// Border around the handle.
    pub handle_border: Color32,
    pub handle_line: Color32,
    pub handle_line_dragged: Color32,
}

impl SliderTheme {
    /// The colors of `base_color` through `recipe` (srsynth `SliderTheme::new`).
    pub fn new(
        base_color: Color32,
        recipe: &ColorRecipe,
        handle_glow: Color32,
        handle_shadow: Color32,
        tick: Color32,
        value_text: Color32,
        disabled_line: Color32,
    ) -> Self {
        let (fill_normal, fill_dragged) = fill_variants(base_color, recipe);
        let (track_normal, track_hover) = track_variants(base_color, recipe);
        let (track_disabled, track_disabled_hover) = track_grey(recipe);
        let (fill_disabled, fill_disabled_dragged) = fill_grey(recipe);
        let (handle_normal, handle_hover, handle_dragged) = handle_oklch(base_color, recipe);
        let (handle_line, handle_line_dragged) = handle_line_variants(base_color, recipe);
        Self {
            tick,
            value_text,
            disabled_line,
            fill_normal,
            fill_dragged,
            fill_disabled,
            fill_disabled_dragged,
            track_normal,
            track_hover,
            track_disabled,
            track_disabled_hover,
            handle_normal,
            handle_hover,
            handle_dragged,
            handle_glow,
            handle_shadow,
            handle_border: Color32::from_gray(90),
            handle_line,
            handle_line_dragged,
        }
    }

    fn dark_main() -> Self {
        let base = dark_main_base();
        Self::new(
            base,
            &DARK_RECIPE,
            base,
            Color32::from_rgba_unmultiplied(0, 0, 0, 90),
            Color32::from_gray(100),
            DARK_TEXT_COLOR,
            Color32::from_rgb(180, 80, 80),
        )
    }

    fn dark_modulation() -> Self {
        let base = dark_modulation_base();
        Self::new(
            base,
            &DARK_RECIPE,
            base,
            Color32::from_rgba_unmultiplied(0, 0, 0, 90),
            Color32::from_rgb(160, 165, 185),
            DARK_TEXT_COLOR,
            Color32::from_rgb(180, 60, 60),
        )
    }

    fn light_main() -> Self {
        let base = light_main_base();
        Self::new(
            base,
            &LIGHT_RECIPE,
            base,
            Color32::from_rgba_unmultiplied(100, 105, 120, 70),
            Color32::from_rgb(160, 165, 185),
            LIGHT_TEXT_COLOR,
            Color32::from_rgb(180, 60, 60),
        )
    }

    fn light_modulation() -> Self {
        let base = light_modulation_base();
        Self::new(
            base,
            &LIGHT_RECIPE,
            base,
            Color32::from_rgba_unmultiplied(100, 105, 120, 70),
            Color32::from_rgb(160, 165, 185),
            LIGHT_TEXT_COLOR,
            Color32::from_rgb(180, 60, 60),
        )
    }
}

/// Selected segment, dark theme: Oklch steps from the base color of `Main`
/// (srsynth `segment_*` of `DARK_RECIPE`; its light theme has literal colors).
const SEGMENT_SELECTED_DL: f32 = -0.254;
const SEGMENT_SELECTED_CK: f32 = 0.741;
/// Button with a level, from not heard to the only one heard: darker and less
/// colored than the base, then almost the base.
const DARK_LEVEL_MIN_DL: f32 = -0.43;
const DARK_LEVEL_MIN_CK: f32 = 0.36;
const DARK_LEVEL_MAX_DL: f32 = -0.01;
const DARK_LEVEL_MAX_CK: f32 = 1.04;
/// The same in the light theme, where what stands out is darker, not lighter.
const LIGHT_LEVEL_MIN_DL: f32 = 0.18;
const LIGHT_LEVEL_MIN_CK: f32 = 0.42;
const LIGHT_LEVEL_MAX_DL: f32 = -0.12;
const LIGHT_LEVEL_MAX_CK: f32 = 1.10;
/// Dark text over a light button.
const LEVEL_TEXT_DARK: Color32 = Color32::from_rgb(16, 32, 42);
/// Selected segment under the mouse, dark theme.
const SEGMENT_HOVER_DL: f32 = -0.075;
const SEGMENT_HOVER_CK: f32 = 1.011;

/// Body of every knob, dark theme.
const DARK_KNOB_BODY: Color32 = Color32::from_rgb(40, 45, 55);
/// Body of every knob, light theme.
const LIGHT_KNOB_BODY: Color32 = Color32::from_rgb(226, 222, 210);

/// Knob (srsynth `KnobTheme`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnobTheme {
    pub indicator: Color32,
    /// Mark of the default value of a bipolar knob.
    pub tick: Color32,

    pub body_fill: Color32,
    pub body_border: Color32,

    pub fill_normal: Color32,
    pub fill_dragged: Color32,
    pub fill_disabled: Color32,
    pub fill_disabled_dragged: Color32,

    /// The track is grey, not of the role's hue.
    pub track_normal: Color32,
    pub track_hover: Color32,
    pub track_disabled: Color32,
    pub track_disabled_hover: Color32,

    /// LED of the enable parameter.
    pub led: LedTheme,
}

impl KnobTheme {
    /// The colors of `base_color` through `recipe` (srsynth `KnobTheme::new`).
    pub fn new(
        base_color: Color32,
        recipe: &ColorRecipe,
        body_fill: Color32,
        led: LedTheme,
    ) -> Self {
        let (fill_normal, fill_dragged) = fill_variants(base_color, recipe);
        let (fill_disabled, fill_disabled_dragged) = fill_grey(recipe);
        let (track_disabled, track_disabled_hover) = track_grey(recipe);
        let grey = |g: f32| Color32::from_gray((255.0 * g) as u8);
        Self {
            indicator: fill_dragged,
            tick: fill_normal,
            body_fill,
            body_border: oklch_adjust(base_color, recipe.body_border_dl, recipe.body_border_ck),
            fill_normal,
            fill_dragged,
            fill_disabled,
            fill_disabled_dragged,
            track_normal: grey(recipe.track_normal_g),
            track_hover: grey(recipe.track_hover_g),
            track_disabled,
            track_disabled_hover,
            led,
        }
    }
}

/// Text colors that depend on the role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoryTextTheme {
    /// Value text (numeric readout).
    pub value_color: Color32,
    /// Parameter label (slider and knob labels).
    pub label_color: Color32,
    /// Text of an enabled modulation readout.
    pub enabled_color: Color32,
    /// Text of a disabled modulation readout.
    pub disabled_color: Color32,
}

/// Colors of every role-dependent widget kind for one role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoryTheme {
    pub slider: SliderTheme,
    pub knob: KnobTheme,
    pub text: CategoryTextTheme,
}

/// A named sub-section frame inside a slot: thinner border, slightly
/// different background and smaller title than the slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubSectionTheme {
    pub background: Color32,
    pub border_color: Color32,
    pub border_width: f32,
    pub rounding: CornerRadius,
    /// Between the frame border and its content.
    pub inner_padding: Margin,
    /// Vertical gap between consecutive groups within a slot.
    pub group_gap: f32,
    pub title_color: Color32,
    pub title_font_size: f32,
}

/// A slot: frame, title bar, text, spacing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotTheme {
    pub background: Color32,
    pub border: Color32,
    pub border_width: f32,

    pub text_primary: Color32,
    pub text_secondary: Color32,

    pub title: Color32,
    pub title_border: Color32,
    pub title_background: Color32,

    pub slot_padding: Margin,
    pub slot_margin: Margin,
    pub slot_rounding: CornerRadius,
}

// ============================================================================
// THEME
// ============================================================================

/// A complete theme.
///
/// Difference from srsynth: `kind` instead of `is_dark` (the editor's theme
/// switch reads it); [`Theme::is_dark`] gives the boolean.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub kind: ThemeKind,

    /// Window and panel background.
    pub background: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,

    pub widget_spacing: f32,
    pub widget_gap: f32,

    pub slot: SlotTheme,
    pub subsection: SubSectionTheme,
    pub single_switch: SingleSwitchTheme,
    pub double_switch: DoubleSwitchTheme,
    pub segmented_switch: SegmentedSwitchTheme,
    /// Slider, knob and text colors, one entry per [`ThemeRole`] (see
    /// [`Theme::category`]).
    pub categories: [CategoryTheme; ThemeRole::COUNT],
    /// Role-independent text colors (header, errors).
    pub text: TextTheme,
    pub status: StatusTheme,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

impl Theme {
    /// Dark theme (analog synth inspired; srsynth `Theme::dark`).
    pub fn dark() -> Self {
        let main = CategoryTheme {
            slider: SliderTheme::dark_main(),
            knob: KnobTheme::new(
                dark_main_base(),
                &DARK_RECIPE,
                DARK_KNOB_BODY,
                LedTheme::dark_green(),
            ),
            text: CategoryTextTheme {
                value_color: DARK_TEXT_COLOR,
                label_color: Color32::LIGHT_GRAY,
                enabled_color: DARK_TEXT_COLOR,
                disabled_color: Color32::from_gray(100),
            },
        };
        let modulation = CategoryTheme {
            slider: SliderTheme::dark_modulation(),
            knob: KnobTheme::new(
                dark_modulation_base(),
                &DARK_RECIPE,
                DARK_KNOB_BODY,
                LedTheme::dark_red(),
            ),
            text: CategoryTextTheme {
                value_color: DARK_TEXT_COLOR,
                label_color: DARK_TEXT_COLOR,
                enabled_color: DARK_TEXT_COLOR,
                disabled_color: Color32::from_gray(100),
            },
        };
        let base = dark_main_base();
        Self {
            kind: ThemeKind::Dark,
            background: Color32::from_rgb(15, 20, 30),
            accent: Color32::from_rgb(70, 140, 255),
            accent_hover: Color32::from_rgb(100, 170, 255),
            widget_spacing: WIDGET_SPACING,
            widget_gap: WIDGET_GAP,
            text: TextTheme {
                header_color: Color32::from_rgb(150, 160, 180),
                error_text: Color32::from_rgb(230, 80, 80),
            },
            status: StatusTheme {
                normal: Color32::from_rgb(80, 200, 80),
                warning: Color32::from_rgb(200, 160, 60),
                critical: Color32::from_rgb(180, 60, 60),
            },
            single_switch: SingleSwitchTheme {
                on_fill: base,
                on_hover_fill: Color32::from_rgb(120, 170, 255),
                off_fill: Color32::from_gray(80),
                off_hover_fill: Color32::from_gray(100),
                border: Color32::from_gray(120),
                border_hover: Color32::WHITE,
                text_on: Color32::WHITE,
                text_off: Color32::from_gray(200),
                led: LedTheme::dark_green(),
            },
            double_switch: DoubleSwitchTheme {
                track_hover: Color32::from_gray(70),
                track_normal: Color32::from_gray(60),
                track_border: Color32::from_gray(100),
                label_active: DARK_TEXT_COLOR,
                label_inactive: Color32::from_gray(120),
                circle_fill: base,
                circle_hover: Color32::from_rgb(120, 170, 255),
                circle_inner: Color32::from_rgb(80, 130, 235),
                circle_glow: Color32::from_rgba_premultiplied(100, 150, 255, 40),
            },
            segmented_switch: SegmentedSwitchTheme {
                selected_fill: oklch_adjust(base, SEGMENT_SELECTED_DL, SEGMENT_SELECTED_CK),
                selected_hover: oklch_adjust(base, SEGMENT_HOVER_DL, SEGMENT_HOVER_CK),
                normal_fill: Color32::from_gray(50),
                normal_hover: Color32::from_gray(75),
                text_selected: Color32::WHITE,
                text_normal: Color32::from_gray(180),
                border: Color32::from_gray(100),
                level_min: oklch_adjust(base, DARK_LEVEL_MIN_DL, DARK_LEVEL_MIN_CK),
                level_max: oklch_adjust(base, DARK_LEVEL_MAX_DL, DARK_LEVEL_MAX_CK),
                text_level_dark: LEVEL_TEXT_DARK,
            },
            categories: categories_from(main, modulation),
            slot: SlotTheme {
                background: Color32::from_rgb(25, 30, 40),
                border: Color32::from_rgb(60, 70, 90),
                border_width: SLOT_BORDER_WIDTH,
                title_background: Color32::from_rgb(208, 198, 173),
                title_border: Color32::from_rgb(208, 198, 173),
                title: Color32::from_rgb(25, 30, 40),
                text_primary: DARK_TEXT_COLOR,
                text_secondary: Color32::from_rgb(150, 160, 180),
                slot_padding: SLOT_PADDING,
                slot_margin: SLOT_MARGIN,
                slot_rounding: SLOT_ROUNDING,
            },
            subsection: SubSectionTheme {
                background: Color32::from_rgb(30, 36, 48),
                border_color: Color32::from_rgb(208, 198, 173),
                border_width: SUB_SECTION_BORDER_WIDTH,
                rounding: SUB_SECTION_ROUNDING,
                inner_padding: Margin {
                    left: 4,
                    right: 4,
                    top: 8,
                    bottom: 4,
                },
                group_gap: SUB_SECTION_GROUP_GAP,
                title_color: Color32::from_rgb(130, 145, 170),
                title_font_size: SUB_SECTION_TITLE_FONT_SIZE,
            },
        }
    }

    /// Light theme (srsynth `Theme::light`).
    pub fn light() -> Self {
        let main = CategoryTheme {
            slider: SliderTheme::light_main(),
            knob: KnobTheme::new(
                light_main_base(),
                &LIGHT_RECIPE,
                LIGHT_KNOB_BODY,
                LedTheme::light_green(),
            ),
            text: CategoryTextTheme {
                value_color: LIGHT_TEXT_COLOR,
                label_color: Color32::from_rgb(31, 41, 55),
                enabled_color: LIGHT_TEXT_COLOR,
                disabled_color: Color32::from_gray(100),
            },
        };
        let modulation = CategoryTheme {
            slider: SliderTheme::light_modulation(),
            knob: KnobTheme::new(
                light_modulation_base(),
                &LIGHT_RECIPE,
                LIGHT_KNOB_BODY,
                LedTheme::light_red(),
            ),
            text: CategoryTextTheme {
                value_color: LIGHT_TEXT_COLOR,
                label_color: LIGHT_MODULATION_TEXT_COLOR,
                enabled_color: LIGHT_MODULATION_TEXT_COLOR,
                disabled_color: Color32::from_gray(100),
            },
        };
        let base = light_main_base();
        Self {
            kind: ThemeKind::Light,
            background: Color32::from_rgb(252, 245, 237),
            accent: base,
            accent_hover: Color32::from_rgb(70, 120, 220),
            widget_spacing: WIDGET_SPACING,
            widget_gap: WIDGET_GAP,
            text: TextTheme {
                header_color: Color32::from_rgb(80, 80, 90),
                error_text: Color32::from_rgb(180, 30, 30),
            },
            status: StatusTheme {
                normal: Color32::from_rgb(0, 140, 60),
                warning: Color32::from_rgb(180, 120, 0),
                critical: Color32::from_rgb(180, 40, 40),
            },
            single_switch: SingleSwitchTheme {
                on_fill: base,
                on_hover_fill: Color32::from_rgb(70, 120, 220),
                off_fill: Color32::from_rgb(200, 200, 210),
                off_hover_fill: Color32::from_rgb(180, 180, 195),
                border: Color32::from_rgb(160, 165, 180),
                border_hover: Color32::from_rgb(20, 20, 30),
                text_on: Color32::WHITE,
                text_off: Color32::from_rgb(80, 80, 100),
                led: LedTheme::light_green(),
            },
            double_switch: DoubleSwitchTheme {
                track_hover: Color32::from_rgb(185, 190, 205),
                track_normal: Color32::from_rgb(200, 200, 215),
                track_border: Color32::from_rgb(160, 165, 180),
                label_active: LIGHT_TEXT_COLOR,
                label_inactive: Color32::from_rgb(160, 165, 180),
                circle_fill: base,
                circle_hover: Color32::from_rgb(70, 120, 220),
                circle_inner: Color32::from_rgb(30, 80, 180),
                circle_glow: Color32::from_rgba_premultiplied(50, 100, 200, 40),
            },
            segmented_switch: SegmentedSwitchTheme {
                selected_fill: base,
                selected_hover: Color32::from_rgb(70, 120, 220),
                normal_fill: Color32::from_rgb(220, 220, 230),
                normal_hover: Color32::from_rgb(200, 200, 215),
                text_selected: Color32::WHITE,
                text_normal: Color32::from_rgb(80, 80, 100),
                border: Color32::from_rgb(170, 175, 190),
                level_min: oklch_adjust(base, LIGHT_LEVEL_MIN_DL, LIGHT_LEVEL_MIN_CK),
                level_max: oklch_adjust(base, LIGHT_LEVEL_MAX_DL, LIGHT_LEVEL_MAX_CK),
                text_level_dark: LEVEL_TEXT_DARK,
            },
            categories: categories_from(main, modulation),
            slot: SlotTheme {
                background: Color32::from_rgb(252, 245, 237),
                border: Color32::from_rgb(252, 245, 237),
                border_width: SLOT_BORDER_WIDTH,
                title_background: Color32::from_rgb(242, 220, 179),
                title_border: Color32::from_rgb(242, 220, 179),
                title: Color32::from_rgb(50, 50, 70),
                text_primary: LIGHT_TEXT_COLOR,
                text_secondary: Color32::from_rgb(80, 80, 90),
                slot_padding: SLOT_PADDING,
                slot_margin: SLOT_MARGIN,
                slot_rounding: SLOT_ROUNDING,
            },
            subsection: SubSectionTheme {
                background: Color32::from_rgb(200, 212, 188),
                border_color: Color32::from_rgb(205, 197, 174),
                border_width: SUB_SECTION_BORDER_WIDTH,
                rounding: SUB_SECTION_ROUNDING,
                inner_padding: Margin {
                    left: 4,
                    right: 4,
                    top: 8,
                    bottom: 4,
                },
                group_gap: SUB_SECTION_GROUP_GAP,
                title_color: Color32::from_rgb(100, 105, 120),
                title_font_size: SUB_SECTION_TITLE_FONT_SIZE,
            },
        }
    }

    /// The theme of `kind`.
    pub fn from_kind(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Dark => Self::dark(),
            ThemeKind::Light => Self::light(),
        }
    }

    /// The theme is a dark one.
    pub fn is_dark(&self) -> bool {
        self.kind == ThemeKind::Dark
    }

    /// Slider, knob and text colors of a role.
    pub fn category(&self, role: ThemeRole) -> &CategoryTheme {
        &self.categories[role.index()]
    }

    /// Applies the theme to egui's own widgets and panels (srsynth
    /// `Theme::apply`). Call it when the theme changes, not every frame.
    pub fn apply(&self, ctx: &Context) {
        let mut style = (*ctx.global_style()).clone();
        let v = &mut style.visuals;

        v.dark_mode = self.is_dark();
        v.override_text_color = Some(self.slot.text_primary);
        v.window_fill = self.background;
        v.panel_fill = self.background;
        v.extreme_bg_color = self.slot.background;

        v.widgets.noninteractive.bg_fill = self.slot.background;
        v.widgets.noninteractive.weak_bg_fill = self.slot.background;
        v.widgets.noninteractive.fg_stroke.color = self.slot.text_secondary;

        v.widgets.inactive.bg_fill = self.slot.background;
        v.widgets.inactive.weak_bg_fill = self.slot.background;
        v.widgets.inactive.fg_stroke.color = self.slot.text_primary;

        v.widgets.hovered.bg_fill = self.accent_hover;
        v.widgets.hovered.weak_bg_fill = self.accent_hover;
        v.widgets.hovered.fg_stroke.color = self.slot.text_primary;

        v.widgets.active.bg_fill = self.accent;
        v.widgets.active.weak_bg_fill = self.accent;
        v.widgets.active.fg_stroke.color = self.slot.text_primary;

        v.selection.bg_fill = self.accent;
        v.selection.stroke.color = self.accent;

        style.spacing.item_spacing = vec2(self.widget_spacing, self.widget_spacing);
        style.spacing.button_padding = vec2(8.0, 4.0);

        ctx.set_global_style(style);
    }
}

/// The per-role array of a theme. Exhaustive on purpose: a new role forces a
/// decision here.
fn categories_from(
    main: CategoryTheme,
    modulation: CategoryTheme,
) -> [CategoryTheme; ThemeRole::COUNT] {
    std::array::from_fn(|i| match ThemeRole::ALL[i] {
        ThemeRole::Main => main,
        ThemeRole::Modulation => modulation,
    })
}

// ============================================================================
// COLOR RECIPES
// ============================================================================

/// Oklch steps that derive every slider color from one role BASE color.
///
/// The BASE color is built from `base_l`, `base_c` and the role hue
/// ([`ColorRecipe::base_color`]), so every role of a theme shares lightness
/// and chroma and differs only in hue. Each variant is a step from a source
/// color through [`oklch_adjust`]: `*_dl` adds to the Oklch lightness, `*_ck`
/// multiplies the chroma; the hue never changes. Disabled variants are greys
/// (`*_g`: fraction of white). A light theme mirrors the dark one with the
/// signs of the interaction steps inverted.
#[derive(Debug, Clone, Copy)]
pub struct ColorRecipe {
    /// BASE lightness and chroma, common to every role of the theme.
    base_l: f32,
    base_c: f32,

    /// Border of the knob body: step from BASE.
    body_border_dl: f32,
    body_border_ck: f32,

    /// Fill, normal: step from BASE.
    fill_normal_dl: f32,
    fill_normal_ck: f32,
    /// Fill, dragged: step from the normal fill.
    fill_dragged_dl: f32,
    fill_dragged_ck: f32,
    /// Fill, disabled and disabled dragged: greys.
    fill_disabled_g: f32,
    fill_disabled_dragged_g: f32,

    /// Track, normal: step from BASE.
    track_dl: f32,
    track_ck: f32,
    /// Track, hover: step from the normal track.
    track_hover_dl: f32,
    track_hover_ck: f32,
    /// Track of the knob, normal and hover: greys.
    track_normal_g: f32,
    track_hover_g: f32,
    /// Track, disabled and disabled hover: greys.
    track_disabled_g: f32,
    track_disabled_hover_g: f32,

    /// Handle, hover and dragged: steps from BASE (the normal handle is BASE).
    handle_hover_dl: f32,
    handle_hover_ck: f32,
    handle_dragged_dl: f32,
    handle_dragged_ck: f32,

    /// Handle line, at rest and while dragged: steps from BASE.
    handle_line_dl: f32,
    handle_line_ck: f32,
    handle_line_dragged_dl: f32,
    handle_line_dragged_ck: f32,
}

impl ColorRecipe {
    /// The BASE color of `hue_degrees` (Oklch hue, 0.0..360.0).
    pub fn base_color(&self, hue_degrees: f32) -> Color32 {
        oklch_color(self.base_l, self.base_c, hue_degrees)
    }
}

/// Dark theme recipe (srsynth `DARK_RECIPE`).
pub const DARK_RECIPE: ColorRecipe = ColorRecipe {
    base_l: 0.79,
    base_c: 0.125,

    body_border_dl: -0.40,
    body_border_ck: 0.50,

    fill_normal_dl: -0.033,
    fill_normal_ck: 1.169,
    fill_dragged_dl: 0.076,
    fill_dragged_ck: 0.669,
    fill_disabled_g: 0.60,
    fill_disabled_dragged_g: 0.80,

    track_dl: -0.38,
    track_ck: 0.501,
    track_hover_dl: 0.07,
    track_hover_ck: 1.208,
    track_normal_g: 0.48,
    track_hover_g: 0.55,
    track_disabled_g: 0.30,
    track_disabled_hover_g: 0.38,

    // Handle: lighter with interaction.
    handle_hover_dl: 0.05,
    handle_hover_ck: 0.92,
    handle_dragged_dl: 0.10,
    handle_dragged_ck: 0.80,

    // Handle line: dark on the light handle bodies.
    handle_line_dl: -0.50,
    handle_line_ck: 0.46,
    handle_line_dragged_dl: -0.55,
    handle_line_dragged_ck: 0.38,
};

/// Light theme recipe (srsynth `LIGHT_RECIPE`).
pub const LIGHT_RECIPE: ColorRecipe = ColorRecipe {
    base_l: 0.64,
    base_c: 0.108,

    body_border_dl: 0.14,
    body_border_ck: 0.22,

    fill_normal_dl: -0.013,
    fill_normal_ck: 0.972,
    fill_dragged_dl: -0.094,
    fill_dragged_ck: 0.838,
    fill_disabled_g: 0.57,
    fill_disabled_dragged_g: 0.42,

    track_dl: 0.175,
    track_ck: 0.528,
    track_hover_dl: -0.046,
    track_hover_ck: 1.211,
    track_normal_g: 0.70,
    track_hover_g: 0.55,
    track_disabled_g: 0.85,
    track_disabled_hover_g: 0.75,

    // Handle: darker with interaction.
    handle_hover_dl: -0.05,
    handle_hover_ck: 0.92,
    handle_dragged_dl: -0.10,
    handle_dragged_ck: 0.80,

    // Handle line: dark at rest, light while dragged.
    handle_line_dl: -0.40,
    handle_line_ck: 0.37,
    handle_line_dragged_dl: 0.32,
    handle_line_dragged_ck: 0.22,
};

/// `(normal, dragged)` fill colors.
fn fill_variants(base: Color32, recipe: &ColorRecipe) -> (Color32, Color32) {
    let normal = oklch_adjust(base, recipe.fill_normal_dl, recipe.fill_normal_ck);
    let dragged = oklch_adjust(normal, recipe.fill_dragged_dl, recipe.fill_dragged_ck);
    (normal, dragged)
}

/// `(disabled, disabled_dragged)` grey fill colors.
fn fill_grey(recipe: &ColorRecipe) -> (Color32, Color32) {
    (
        Color32::from_gray((255.0 * recipe.fill_disabled_g) as u8),
        Color32::from_gray((255.0 * recipe.fill_disabled_dragged_g) as u8),
    )
}

/// `(normal, hover)` track colors.
fn track_variants(base: Color32, recipe: &ColorRecipe) -> (Color32, Color32) {
    let normal = oklch_adjust(base, recipe.track_dl, recipe.track_ck);
    let hover = oklch_adjust(normal, recipe.track_hover_dl, recipe.track_hover_ck);
    (normal, hover)
}

/// `(disabled, disabled_hover)` grey track colors.
fn track_grey(recipe: &ColorRecipe) -> (Color32, Color32) {
    (
        Color32::from_gray((255.0 * recipe.track_disabled_g) as u8),
        Color32::from_gray((255.0 * recipe.track_disabled_hover_g) as u8),
    )
}

/// `(normal, hover, dragged)` handle colors: the normal handle is BASE.
fn handle_oklch(base: Color32, recipe: &ColorRecipe) -> (Color32, Color32, Color32) {
    (
        base,
        oklch_adjust(base, recipe.handle_hover_dl, recipe.handle_hover_ck),
        oklch_adjust(base, recipe.handle_dragged_dl, recipe.handle_dragged_ck),
    )
}

/// `(line, line_dragged)` handle line colors.
fn handle_line_variants(base: Color32, recipe: &ColorRecipe) -> (Color32, Color32) {
    (
        oklch_adjust(base, recipe.handle_line_dl, recipe.handle_line_ck),
        oklch_adjust(
            base,
            recipe.handle_line_dragged_dl,
            recipe.handle_line_dragged_ck,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egui::color::oklch_components;

    /// Largest accepted difference of Oklch lightness or chroma between two
    /// roles; 8-bit rounding alone accounts for about 0.004.
    const TOLERANCE: f32 = 0.01;

    fn derived(base: Color32, recipe: &ColorRecipe) -> [(&'static str, Color32); 9] {
        let (fill_normal, fill_dragged) = fill_variants(base, recipe);
        let (track_normal, track_hover) = track_variants(base, recipe);
        let (handle_normal, handle_hover, handle_dragged) = handle_oklch(base, recipe);
        let (handle_line, handle_line_dragged) = handle_line_variants(base, recipe);
        [
            ("fill_normal", fill_normal),
            ("fill_dragged", fill_dragged),
            ("track_normal", track_normal),
            ("track_hover", track_hover),
            ("handle_normal", handle_normal),
            ("handle_hover", handle_hover),
            ("handle_dragged", handle_dragged),
            ("handle_line", handle_line),
            ("handle_line_dragged", handle_line_dragged),
        ]
    }

    fn assert_uniform(recipe: &ColorRecipe, hue_a: f32, hue_b: f32) {
        let a = derived(recipe.base_color(hue_a), recipe);
        let b = derived(recipe.base_color(hue_b), recipe);
        for ((name, ca), (_, cb)) in a.iter().zip(b.iter()) {
            let (la, cha, _) = oklch_components(*ca);
            let (lb, chb, _) = oklch_components(*cb);
            assert!(
                (la - lb).abs() < TOLERANCE,
                "{name}: lightness {la} vs {lb}"
            );
            assert!(
                (cha - chb).abs() < TOLERANCE,
                "{name}: chroma {cha} vs {chb}"
            );
        }
    }

    #[test]
    fn dark_recipe_is_uniform_across_roles() {
        assert_uniform(&DARK_RECIPE, DARK_MAIN_HUE, DARK_MODULATION_HUE);
    }

    #[test]
    fn light_recipe_is_uniform_across_roles() {
        assert_uniform(&LIGHT_RECIPE, LIGHT_MAIN_HUE, LIGHT_MODULATION_HUE);
    }

    #[test]
    fn kinds_build_their_own_theme() {
        assert_eq!(Theme::from_kind(ThemeKind::Dark).kind, ThemeKind::Dark);
        assert_eq!(Theme::from_kind(ThemeKind::Light).kind, ThemeKind::Light);
        assert!(Theme::dark().is_dark());
        assert!(!Theme::light().is_dark());
        assert_eq!(ThemeKind::Dark.toggled(), ThemeKind::Light);
    }

    #[test]
    fn roles_have_their_own_palette() {
        for theme in [Theme::dark(), Theme::light()] {
            let main = theme.category(ThemeRole::Main);
            let modulation = theme.category(ThemeRole::Modulation);
            assert_ne!(main.slider.fill_normal, modulation.slider.fill_normal);
            assert_eq!(main.slider.track_disabled, modulation.slider.track_disabled);
        }
    }
}
