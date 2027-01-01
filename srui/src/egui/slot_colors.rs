// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Flat snapshot of the theme colors read by the widgets (srsynth
//! `gui/slot_colors.rs`).
//!
//! [`SlotColors`] is built from the active [`Theme`] when the theme changes and
//! stored inside [`SlotStyle`](super::slot_style::SlotStyle). A flat, `Copy`
//! struct instead of references into the theme keeps the borrow checker
//! quiet inside egui closures that also capture the editor.
//!
//! srsynth's profiler and mod matrix colors stay in srsynth.

use ::egui::Color32;

use super::color::{oklch_components, oklch_mix};
use super::theme::{CategoryTheme, LedTheme, StatusTheme, Theme, ThemeRole};

/// Role-independent text colors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextColors {
    /// Header text.
    pub header: Color32,
    /// Missing parameters or lookup errors.
    pub error_text: Color32,
}

/// A LED.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LedColors {
    pub led_on: Color32,
    pub led_off: Color32,
    pub led_border_normal: Color32,
}

impl LedColors {
    fn from_theme(led: &LedTheme) -> Self {
        Self {
            led_on: led.led_on,
            led_off: led.led_off,
            led_border_normal: led.led_border_normal,
        }
    }
}

/// On/off button and LED switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SingleSwitchColors {
    pub on_fill: Color32,
    pub on_hover_fill: Color32,
    pub off_fill: Color32,
    pub off_hover_fill: Color32,
    pub border_normal: Color32,
    pub border_hover: Color32,
    pub text_on: Color32,
    pub text_off: Color32,
    pub led: LedColors,
}

/// Two-state pill switch (track and circle).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoubleSwitchColors {
    pub track_hover: Color32,
    pub track_normal: Color32,
    pub track_border: Color32,
    pub label_active: Color32,
    pub label_inactive: Color32,

    pub circle_fill: Color32,
    pub circle_hover: Color32,
    pub circle_inner: Color32,
    pub circle_glow: Color32,
}

/// Horizontal and vertical slider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderColors {
    /// Dark theme: the fill is drawn as a glow.
    pub is_dark: bool,
    pub track_normal: Color32,
    pub track_hover: Color32,
    pub track_disabled: Color32,
    pub track_disabled_hover: Color32,
    pub fill_normal: Color32,
    pub fill_dragged: Color32,
    pub fill_disabled: Color32,
    pub fill_disabled_dragged: Color32,
    pub tick: Color32,
    pub handle_normal: Color32,
    pub handle_hover: Color32,
    pub handle_dragged: Color32,
    pub handle_glow: Color32,
    pub handle_line: Color32,
    pub handle_line_dragged: Color32,
    pub handle_shadow: Color32,
    pub handle_border: Color32,
    pub value_text: Color32,
    pub disabled_line: Color32,
}

/// Segmented switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentColors {
    pub selected_fill: Color32,
    pub selected_hover: Color32,
    pub normal_fill: Color32,
    pub normal_hover: Color32,
    pub text_selected: Color32,
    pub text_normal: Color32,
    pub border: Color32,
    /// On, but not heard.
    pub level_min: Color32,
    /// On, and the only one heard.
    pub level_max: Color32,
    /// Over a light button with a level.
    pub text_level_dark: Color32,
}

/// Lightness (Oklch) of a button with a level from which its text is dark.
const LEVEL_DARK_TEXT_L: f32 = 0.66;

impl SegmentColors {
    /// A button that is on and heard as much as `level`, 0 to 1.
    pub fn level_fill(&self, level: f32) -> Color32 {
        oklch_mix(self.level_min, self.level_max, level)
    }

    /// The text over `fill`, a color of [`level_fill`](Self::level_fill).
    pub fn level_text(&self, fill: Color32) -> Color32 {
        if oklch_components(fill).0 >= LEVEL_DARK_TEXT_L {
            self.text_level_dark
        } else {
            self.text_selected
        }
    }
}

/// Knob, and the LED of its enable parameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnobColors {
    pub indicator: Color32,
    pub tick: Color32,
    pub body_fill: Color32,
    pub body_border: Color32,
    pub track_normal: Color32,
    pub track_hover: Color32,
    pub track_disabled: Color32,
    pub track_disabled_hover: Color32,
    pub fill_normal: Color32,
    pub fill_dragged: Color32,
    pub fill_disabled: Color32,
    pub fill_disabled_dragged: Color32,
    pub led: LedColors,
}

/// A titled sub-section block inside a slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubsectionColors {
    pub background: Color32,
    pub border_color: Color32,
    pub title_color: Color32,
}

/// A slot's own frame: body, border, title bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotFrameColors {
    pub bg: Color32,
    pub border: Color32,
    pub title_bg: Color32,
    pub title_bd: Color32,
    pub title: Color32,
}

/// Slider, knob and text colors of one [`ThemeRole`]. A widget reads the entry of
/// its own role through [`SlotColors::category`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoryColors {
    pub slider: SliderColors,
    pub knob: KnobColors,
    /// Parameter label (slider and knob labels).
    pub label: Color32,
    /// Value text.
    pub value: Color32,
    /// Enabled modulation readout.
    pub enabled: Color32,
    /// Disabled modulation readout.
    pub disabled: Color32,
}

impl CategoryColors {
    /// Flattens one role of the theme. `is_dark` comes from the theme: the
    /// slider needs it to pick its glow style.
    fn from_category_theme(c: &CategoryTheme, is_dark: bool) -> Self {
        let s = &c.slider;
        let k = &c.knob;
        Self {
            slider: SliderColors {
                is_dark,
                track_normal: s.track_normal,
                track_hover: s.track_hover,
                track_disabled: s.track_disabled,
                track_disabled_hover: s.track_disabled_hover,
                fill_normal: s.fill_normal,
                fill_dragged: s.fill_dragged,
                fill_disabled: s.fill_disabled,
                fill_disabled_dragged: s.fill_disabled_dragged,
                handle_normal: s.handle_normal,
                handle_hover: s.handle_hover,
                handle_dragged: s.handle_dragged,
                handle_glow: s.handle_glow,
                handle_line: s.handle_line,
                handle_line_dragged: s.handle_line_dragged,
                handle_shadow: s.handle_shadow,
                handle_border: s.handle_border,
                tick: s.tick,
                value_text: s.value_text,
                disabled_line: s.disabled_line,
            },
            knob: KnobColors {
                indicator: k.indicator,
                tick: k.tick,
                body_fill: k.body_fill,
                body_border: k.body_border,
                track_normal: k.track_normal,
                track_hover: k.track_hover,
                track_disabled: k.track_disabled,
                track_disabled_hover: k.track_disabled_hover,
                fill_normal: k.fill_normal,
                fill_dragged: k.fill_dragged,
                fill_disabled: k.fill_disabled,
                fill_disabled_dragged: k.fill_disabled_dragged,
                led: LedColors::from_theme(&k.led),
            },
            label: c.text.label_color,
            value: c.text.value_color,
            enabled: c.text.enabled_color,
            disabled: c.text.disabled_color,
        }
    }
}

/// Snapshot of the theme colors read by the widgets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotColors {
    /// Header and diagnostic text.
    pub text: TextColors,
    /// Slider, knob and text colors, one entry per role (see [`SlotColors::category`]).
    pub categories: [CategoryColors; ThemeRole::COUNT],
    pub subsection: SubsectionColors,
    pub frame: SlotFrameColors,
    pub single_switch: SingleSwitchColors,
    pub double_switch: DoubleSwitchColors,
    pub segment: SegmentColors,
    pub status: StatusTheme,
}

impl Default for SlotColors {
    fn default() -> Self {
        Self::from_theme(&Theme::dark())
    }
}

impl SlotColors {
    /// Slider, knob and text colors of a role.
    pub fn category(&self, role: ThemeRole) -> &CategoryColors {
        &self.categories[role.index()]
    }

    /// The snapshot of `t`.
    pub fn from_theme(t: &Theme) -> Self {
        let s = &t.single_switch;
        let d = &t.double_switch;
        let g = &t.segmented_switch;
        Self {
            status: t.status,
            text: TextColors {
                header: t.text.header_color,
                error_text: t.text.error_text,
            },
            single_switch: SingleSwitchColors {
                on_fill: s.on_fill,
                on_hover_fill: s.on_hover_fill,
                off_fill: s.off_fill,
                off_hover_fill: s.off_hover_fill,
                border_normal: s.border,
                border_hover: s.border_hover,
                text_on: s.text_on,
                text_off: s.text_off,
                led: LedColors::from_theme(&s.led),
            },
            double_switch: DoubleSwitchColors {
                track_hover: d.track_hover,
                track_normal: d.track_normal,
                track_border: d.track_border,
                label_active: d.label_active,
                label_inactive: d.label_inactive,
                circle_fill: d.circle_fill,
                circle_hover: d.circle_hover,
                circle_inner: d.circle_inner,
                circle_glow: d.circle_glow,
            },
            segment: SegmentColors {
                selected_fill: g.selected_fill,
                selected_hover: g.selected_hover,
                normal_fill: g.normal_fill,
                normal_hover: g.normal_hover,
                text_selected: g.text_selected,
                text_normal: g.text_normal,
                border: g.border,
                level_min: g.level_min,
                level_max: g.level_max,
                text_level_dark: g.text_level_dark,
            },
            categories: std::array::from_fn(|i| {
                CategoryColors::from_category_theme(t.category(ThemeRole::ALL[i]), t.is_dark())
            }),
            subsection: SubsectionColors {
                background: t.subsection.background,
                border_color: t.subsection.border_color,
                title_color: t.subsection.title_color,
            },
            frame: SlotFrameColors {
                bg: t.slot.background,
                border: t.slot.border,
                title_bg: t.slot.title_background,
                title_bd: t.slot.title_border,
                title: t.slot.title,
            },
        }
    }
}
