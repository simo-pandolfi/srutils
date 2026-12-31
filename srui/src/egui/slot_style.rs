// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Styles of the widgets of a slot (srsynth `gui/slot_style.rs`).
//!
//! A [`SlotStyle`] joins the fixed sizes ([`SlotMetrics`]), the color snapshot
//! ([`SlotColors`]) and the shape values ([`SlotLayout`]), and pre-assembles
//! one style per widget kind and per [`ThemeRole`]. A widget takes only its
//! own style ([`SliderStyle`], [`KnobStyle`], [`SwitchStyle`],
//! [`TextParamStyle`]), never the theme.

use ::egui::Color32;

use super::glow_coeff::N_GLOW_ALPHA_WEIGHTS;
use super::slot_colors::{
    DoubleSwitchColors, KnobColors, SegmentColors, SingleSwitchColors, SliderColors, SlotColors,
};
use super::slot_layout::SlotLayout;
use super::slot_metrics::{
    ButtonMetrics, DoubleSwitchMetrics, HSliderMetrics, KnobMetrics, SingleSwitchMetrics,
    SliderMetrics, SlotMetrics, TextMetrics, VSliderMetrics, ValueMetrics,
};
use super::theme::{StatusTheme, Theme, ThemeRole};

/// Style of the sliders, horizontal and vertical.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderStyle {
    pub colors: SliderColors,
    pub slider_metrics: SliderMetrics,
    pub hslider_metrics: HSliderMetrics,
    pub vslider_metrics: VSliderMetrics,
    pub text_metrics: TextMetrics,
    pub label_color: Color32,
    pub left_margin: f32,
    pub right_margin: f32,
}

/// Knob style.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnobStyle {
    pub colors: KnobColors,
    pub metrics: KnobMetrics<N_GLOW_ALPHA_WEIGHTS>,
    pub label_color: Color32,
    /// Value text.
    pub text_color: Color32,
    /// Label and value.
    pub label_font_size: f32,
}

/// Switch style: on/off button, LED, two-state pill, segments.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwitchStyle {
    pub single_colors: SingleSwitchColors,
    /// Button and LED; row heights and compact label size of every switch.
    pub single_metrics: SingleSwitchMetrics,
    pub double_colors: DoubleSwitchColors,
    pub double_metrics: DoubleSwitchMetrics,
    pub segment_colors: SegmentColors,
    pub text_metrics: TextMetrics,
    pub label_color: Color32,
    pub left_margin: f32,
    pub widget_width: f32,
}

impl SwitchStyle {
    /// Width of each value label of a two-state switch, standard or compact,
    /// so that the pill is centered in `widget_width`.
    ///
    /// `item_spacing_x` is the gap egui inserts after every widget of a
    /// `ui.horizontal` row (`ui.spacing().item_spacing.x`). The row is then
    /// `2 * value_w + track + 2 * (track_padding + item_spacing_x)`, which
    /// equals `widget_width` by construction. When the column is too narrow
    /// the labels collapse to zero and the track stays centered.
    pub fn toggle_value_label_width(
        &self,
        compact: bool,
        widget_width: f32,
        item_spacing_x: f32,
    ) -> f32 {
        let track_w = if compact {
            self.double_metrics.track_width_compact
        } else {
            self.double_metrics.track_width
        };
        let gap = self.double_metrics.track_padding + item_spacing_x;
        ((widget_width - track_w - gap * 2.0) / 2.0).max(0.0)
    }
}

/// Style of the text widgets: value with `−` and `+`, combo box (srsynth's
/// take the whole `SlotStyle`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextParamStyle {
    pub text_metrics: TextMetrics,
    pub button_metrics: ButtonMetrics,
    pub combo_font_size: f32,
    pub label_color: Color32,
    pub value_color: Color32,
    pub left_margin: f32,
    /// Width of the value field, unless its text is longer.
    pub value_width: f32,
}

/// Style of the read-only values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValueStyle {
    pub metrics: ValueMetrics,
    pub text_metrics: TextMetrics,
    pub led_glow_alpha_weights: [f32; N_GLOW_ALPHA_WEIGHTS],
    pub led_glow_radius_step: f32,
    pub status: StatusTheme,
    /// A light without a status.
    pub led_off: Color32,
    /// Empty part of a meter.
    pub track_color: Color32,
    pub label_color: Color32,
    /// Text without a status, and mark of a peak.
    pub value_color: Color32,
    pub left_margin: f32,
}

/// The widget styles of one role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoryWidgetStyles {
    pub slider: SliderStyle,
    pub knob: KnobStyle,
    pub switch: SwitchStyle,
    pub text: TextParamStyle,
    pub value: ValueStyle,
}

/// Everything a slot's widgets need to draw themselves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotStyle {
    /// Fixed sizes.
    pub metrics: SlotMetrics,
    /// Theme colors at construction time.
    pub colors: SlotColors,
    /// Theme shape values at construction time.
    pub layout: SlotLayout,
    /// One entry per [`ThemeRole`] (see [`SlotStyle::widgets`]).
    pub widget_styles: [CategoryWidgetStyles; ThemeRole::COUNT],
}

impl SlotStyle {
    /// The style of `metrics`, `colors` and `layout`.
    pub fn new(metrics: SlotMetrics, colors: SlotColors, layout: SlotLayout) -> Self {
        Self {
            metrics,
            colors,
            layout,
            widget_styles: Self::build_widget_styles(&colors, &metrics),
        }
    }

    /// The style of a slot `slot_width` points wide, in `theme`.
    pub fn from_theme(theme: &Theme, slot_width: f32) -> Self {
        Self::new(
            SlotMetrics::from_slot_width(slot_width),
            SlotColors::from_theme(theme),
            SlotLayout::from_theme(theme),
        )
    }

    /// New colors and shapes, after a theme change.
    pub fn update(&mut self, colors: SlotColors, layout: SlotLayout) {
        self.colors = colors;
        self.layout = layout;
        self.widget_styles = Self::build_widget_styles(&colors, &self.metrics);
    }

    /// The widget styles of a role.
    pub fn widgets(&self, role: ThemeRole) -> &CategoryWidgetStyles {
        &self.widget_styles[role.index()]
    }

    fn build_widget_styles(
        colors: &SlotColors,
        metrics: &SlotMetrics,
    ) -> [CategoryWidgetStyles; ThemeRole::COUNT] {
        std::array::from_fn(|i| {
            let c = colors.category(ThemeRole::ALL[i]);
            CategoryWidgetStyles {
                slider: SliderStyle {
                    colors: c.slider,
                    slider_metrics: metrics.slider,
                    hslider_metrics: metrics.hslider,
                    vslider_metrics: metrics.vslider,
                    text_metrics: metrics.text,
                    label_color: c.label,
                    left_margin: metrics.left_margin,
                    right_margin: metrics.right_margin,
                },
                knob: KnobStyle {
                    colors: c.knob,
                    metrics: metrics.knob,
                    label_color: c.label,
                    text_color: c.value,
                    label_font_size: metrics.text.label_font_size,
                },
                switch: SwitchStyle {
                    single_colors: colors.single_switch,
                    single_metrics: metrics.switch,
                    double_colors: colors.double_switch,
                    double_metrics: metrics.toggle,
                    segment_colors: colors.segment,
                    text_metrics: metrics.text,
                    label_color: c.label,
                    left_margin: metrics.left_margin,
                    widget_width: metrics.widget_width,
                },
                text: TextParamStyle {
                    text_metrics: metrics.text,
                    button_metrics: metrics.button,
                    combo_font_size: metrics.combo_font_size,
                    label_color: c.label,
                    value_color: c.value,
                    left_margin: metrics.left_margin,
                    value_width: metrics.value_width,
                },
                value: ValueStyle {
                    metrics: metrics.value,
                    text_metrics: metrics.text,
                    led_glow_alpha_weights: metrics.switch.led_glow_alpha_weights,
                    led_glow_radius_step: metrics.switch.led_glow_radius_step,
                    status: colors.status,
                    led_off: colors.single_switch.led.led_off,
                    track_color: c.slider.track_normal,
                    label_color: c.label,
                    value_color: c.value,
                    left_margin: metrics.left_margin,
                },
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_get_their_own_slider_colors() {
        let s = SlotStyle::from_theme(&Theme::dark(), 300.0);
        let main = s.widgets(ThemeRole::Main);
        let modulation = s.widgets(ThemeRole::Modulation);
        assert_ne!(
            main.slider.colors.fill_normal,
            modulation.slider.colors.fill_normal
        );
        assert_eq!(main.switch.double_colors, modulation.switch.double_colors);
        assert_eq!(main.slider.text_metrics, s.metrics.text);
    }

    #[test]
    fn update_follows_the_theme() {
        let mut s = SlotStyle::from_theme(&Theme::dark(), 300.0);
        let light = Theme::light();
        s.update(
            SlotColors::from_theme(&light),
            SlotLayout::from_theme(&light),
        );
        assert_eq!(s, SlotStyle::from_theme(&light, 300.0));
        assert!(!s.widgets(ThemeRole::Main).slider.colors.is_dark);
    }

    #[test]
    fn pill_is_centered_in_the_widget_column() {
        let s = SlotStyle::from_theme(&Theme::dark(), 300.0);
        let sw = &s.widgets(ThemeRole::Main).switch;
        let w = sw.toggle_value_label_width(false, 120.0, 5.0);
        let row =
            2.0 * w + sw.double_metrics.track_width + 2.0 * (sw.double_metrics.track_padding + 5.0);
        assert!((row - 120.0).abs() < 1e-4, "{row}");
    }
}
