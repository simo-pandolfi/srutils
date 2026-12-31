// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Fixed sizes of the widgets and of a slot, in logical points (srsynth
//! `gui/slot_metrics.rs`).
//!
//! Most values are constants; the label, value and widget columns are
//! proportional to the slot width ([`SlotMetrics::from_slot_width`]).
//! `SlotMetrics` holds only `f32` and is `Copy`: building it every frame costs
//! nothing.
//!
//! srsynth's mod patch and mod matrix metrics stay in srsynth.

use egui::Vec2;

use super::glow_coeff::{GLOW_ALPHA_WEIGHTS_6, N_GLOW_ALPHA_WEIGHTS};
use super::knob::KnobSize;
use crate::ui::ParamRenderType;
use crate::ui::flow::FlowMetrics;

// ── Layout: margins and label ────────────────────────────────────────────────
const LEFT_MARGIN: f32 = 1.0; // before the label
const RIGHT_MARGIN: f32 = 1.0; // after the value
const LABEL_HEIGHT: f32 = 18.0;
const LABEL_PADDING: f32 = 2.0; // between the label and the widget
const LABEL_FONT_SIZE: f32 = 12.0;
const LABEL_FONT_SIZE_COMPACT: f32 = 10.0;

// ── Single switch (button) ───────────────────────────────────────────────────
const SWITCH_HEIGHT: f32 = 18.0;
const SWITCH_HEIGHT_COMPACT: f32 = 14.0;
const SWITCH_ITEM_SPACING: f32 = 1.0;
const SWITCH_PARAM_GAP: f32 = 6.0;
const SWITCH_BUTTON_MIN_W: f32 = 30.0;
const SWITCH_CORNER_RADIUS: f32 = 4.0;
const SWITCH_BORDER_WIDTH: f32 = 1.0;
const SWITCH_BUTTON_FONT_SIZE: f32 = 14.0;
const SWITCH_SEGMENT_FONT_SIZE: f32 = 10.0;
const SWITCH_LABEL_FONT_SIZE_COMPACT: f32 = 10.0;
const SWITCH_LED_SIZE: f32 = 12.0;
const SWITCH_LED_RADIUS: f32 = 5.0;
/// Extra radius of the LED glow per layer.
const LED_GLOW_RADIUS_STEP: f32 = 0.8;

// ── Double switch (pill) ─────────────────────────────────────────────────────
const TOGGLE_TRACK_PADDING: f32 = 3.0;
const TOGGLE_TRACK_WIDTH: f32 = 30.0;
const TOGGLE_TRACK_HEIGHT: f32 = 16.0;
const TOGGLE_TRACK_WIDTH_COMPACT: f32 = 22.0;
const TOGGLE_TRACK_HEIGHT_COMPACT: f32 = 12.0;
const TOGGLE_TRACK_BORDER_WIDTH: f32 = 1.0;
const TOGGLE_CIRCLE_MARGIN: f32 = 2.0;
const TOGGLE_CIRCLE_RADIUS_MIN: f32 = 3.0;
const TOGGLE_GLOW_RADIUS_OFFSET: f32 = 2.0;
const TOGGLE_HIGHLIGHT_RADIUS_OFFSET: f32 = 2.0;
const TOGGLE_CIRCLE_HIGHLIGHT_THRESHOLD: f32 = 4.0;

// ── Horizontal slider ────────────────────────────────────────────────────────
const HSLIDER_HEIGHT: f32 = 20.0;
const HSLIDER_TRACK_HEIGHT: f32 = 9.0;
const HSLIDER_TRACK_ROUNDING: u8 = 5;
const HSLIDER_VALUE_FONT_SIZE: f32 = 8.0;
const HSLIDER_GLOW_RADIUS_STEP: f32 = 0.8;
const HSLIDER_HANDLE_W: f32 = 6.0;
const HSLIDER_HANDLE_H: f32 = 17.0;
const HSLIDER_HANDLE_ROUNDING: f32 = 2.0;
const HSLIDER_HANDLE_GLOW_RADIUS_STEP: f32 = 0.7;
const HSLIDER_HANDLE_SHADOW_OFFSET_Y: f32 = 2.0;
const HSLIDER_HANDLE_SHADOW_EXPAND: f32 = 1.0;

// ── Vertical slider ──────────────────────────────────────────────────────────
const VSLIDER_SLOT_W: f32 = 40.0;
const VSLIDER_SLOT_H: f32 = 130.0; // travel, value and label
const VSLIDER_MIN_W: f32 = 30.0;
const VSLIDER_MAX_W: f32 = 55.0;
const VSLIDER_TRACK_WIDTH: f32 = 7.0;
const VSLIDER_TRAVEL_HEIGHT: f32 = 100.0;
const VSLIDER_TRACK_ROUNDING: u8 = 4;
const VSLIDER_VALUE_FONT_SIZE: f32 = 10.0;
const VSLIDER_TEXT_GAP: f32 = 4.0;
const VSLIDER_GLOW_RADIUS_STEP: f32 = 1.0;
const VSLIDER_HANDLE_W: f32 = 15.0;
const VSLIDER_HANDLE_H: f32 = 6.0;
const VSLIDER_HANDLE_ROUNDING: f32 = 2.0;
const VSLIDER_HANDLE_GLOW_RADIUS_STEP: f32 = 0.8;
const VSLIDER_HANDLE_SHADOW_OFFSET_Y: f32 = 2.0;
const VSLIDER_HANDLE_SHADOW_EXPAND: f32 = 1.0;

// ── Knob: slot (bounding box with the label) and paint area ──────────────────
const KNOB_SLOT_SMALL_W: f32 = 55.0;
const KNOB_SLOT_SMALL_H: f32 = 75.0;
const KNOB_SLOT_MEDIUM_W: f32 = 90.0;
const KNOB_SLOT_MEDIUM_H: f32 = 90.0;
const KNOB_SLOT_LARGE_W: f32 = 135.0;
const KNOB_SLOT_LARGE_H: f32 = 135.0;
const KNOB_SLOT_H_SPACING: f32 = 4.0;
const KNOB_SMALL_SIZE: f32 = 50.0;
const KNOB_MEDIUM_SIZE: f32 = 80.0;
const KNOB_LARGE_SIZE: f32 = 120.0;
const KNOB_LABEL_HEIGHT: f32 = 14.0;
const KNOB_LABEL_SPACING: f32 = 2.0;
const KNOB_VALUE_AREA_HEIGHT: f32 = 8.0;
const KNOB_ITEM_SPACING: f32 = 2.0;

// ── Knob: geometry, as fractions of the paint area ───────────────────────────
const KNOB_RADIUS_FACTOR: f32 = 0.39;
const KNOB_HEIGHT_FACTOR: f32 = 0.8;
const KNOB_CENTER_Y_OFFSET: f32 = 0.1; // of the height
const KNOB_BODY_RADIUS_FACTOR: f32 = 0.27;
const KNOB_BODY_BORDER_WIDTH: f32 = 1.3; // ×2, ×3, ×4 for the three sizes
const KNOB_TRACK_THICKNESS: f32 = 2.0;
const KNOB_VALUE_THICKNESS: f32 = 2.0;
const KNOB_INDICATOR_THICKNESS: f32 = 2.0;
const KNOB_INDICATOR_LENGTH_FACTOR: f32 = 0.95; // of the body radius
const KNOB_INDICATOR_START_FACTOR: f32 = 0.333; // of the body radius
const KNOB_BIPOLAR_TICK_INNER_FACTOR: f32 = 0.9; // of the radius
const KNOB_BIPOLAR_TICK_OUTER_FACTOR: f32 = 1.1; // of the radius
const KNOB_GLOW_RADIUS_STEP: f32 = 0.6;
const KNOB_GLOW_INNER_LAYERS: usize = 3;
const KNOB_GLOW_INNER_RADIUS_STEP: f32 = 0.6;

// ── Knob: LED of the enable parameter ────────────────────────────────────────
const KNOB_LED_SIZE_FACTOR: f32 = 0.09;
const KNOB_LED_SIZE_MIN: f32 = 3.5;
const KNOB_LED_GLOW_OFFSET: f32 = 2.0;
const KNOB_LED_BORDER_WIDTH: f32 = 0.5;

// ── Knob: drag ───────────────────────────────────────────────────────────────
const KNOB_DRAG_SENSITIVITY: f32 = 0.005; // normalized change per point
const KNOB_DRAG_SENSITIVITY_FINE: f32 = 0.002; // Shift held
const KNOB_DRAG_SENSITIVITY_COARSE: f32 = 0.010; // Ctrl held
const KNOB_DRAG_PX_PER_STEP: f32 = 20.0; // stepped parameters
const KNOB_DRAG_PX_PER_STEP_FINE: f32 = 40.0; // stepped parameters, Shift held

// ── Sliders ──────────────────────────────────────────────────────────────────
const SLIDER_DRAG_MULTIPLIER_NORMAL: f32 = 1.0;
const SLIDER_DRAG_MULTIPLIER_FINE: f32 = 0.25; // Shift held
const SLIDER_DRAG_MULTIPLIER_COARSE: f32 = 2.0; // Ctrl held

// ── Combo ────────────────────────────────────────────────────────────────────
const COMBO_FONT_SIZE: f32 = 12.0;

// ── Buttons "−" and "+" of a numeric value ───────────────────────────────────
const BUTTON_PADDING: f32 = 2.0;
const BUTTON_SIZE_COMPACT: f32 = 10.0;
const BUTTON_PADDING_COMPACT: f32 = 2.0;
const BUTTON_FONT_SIZE_COMPACT: f32 = 10.0;

// ── Compact layout ───────────────────────────────────────────────────────────
/// Horizontal spacing between compact columns.
pub const COMPACT_WIDGET_SPACING: f32 = 4.0;
/// Width of the widest knob slot that can pair with compact widgets
/// (the medium one).
const COMPACT_REFERENCE_KNOB: f32 = KNOB_SLOT_MEDIUM_W;

// ── Semantic spacing of a slot ───────────────────────────────────────────────
const GRID_ROW_SPACING: f32 = 6.0;
const GRID_SAFETY_MARGIN: f32 = 10.0;
const SLOT_TITLE_GAP: f32 = 4.0;
const SLOT_TITLE_BAR_HEIGHT: f32 = 25.0;
const SLOT_TITLE_FONT_SIZE: f32 = 12.0;
const SUBSECTION_TITLE_GAP: f32 = 8.0;
const SUBSECTION_TAIL_GAP: f32 = 4.0;
const COMPACT_SIDE_WIDGET_GAP: f32 = 2.0;
const EMPTY_LINE_HEIGHT: f32 = 8.0;
const HEADER_POST_GAP: f32 = 4.0;
const HEADER_FONT_SIZE: f32 = 14.0;
const MISSING_PARAM_ROW_HEIGHT: f32 = 18.0;

const VALUE_LED_RADIUS: f32 = 5.0;
const VALUE_METER_H: f32 = 12.0;
const VALUE_METER_COMPACT_H: f32 = 10.0;
const VALUE_METER_GAP: f32 = 2.0;
const VALUE_METER_ROUNDING: f32 = 2.0;
const VALUE_METER_PEAK_W: f32 = 1.5;

/// Label sizes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextMetrics {
    /// Label column width (proportional to the slot width).
    pub label_width: f32,
    /// Label column width in compact mode.
    pub label_width_compact: f32,
    /// Label width of self-labelling widgets (LED switch).
    pub label_width_led_switch: f32,
    pub label_height: f32,
    /// Between the label and the widget.
    pub label_padding: f32,
    pub label_font_size: f32,
    pub label_font_size_compact: f32,
}

/// Single switch (button), and the row height of every switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SingleSwitchMetrics {
    pub height: f32,
    pub height_compact: f32,
    pub item_spacing: f32,
    /// Between a switch and the "−" button of a parameter-with-switch row.
    pub param_gap: f32,
    pub button_min_width: f32,
    pub corner_radius: f32,
    pub border_width: f32,
    pub button_font_size: f32,
    pub segment_font_size: f32,
    pub label_font_size_compact: f32,
    pub led_size: f32,
    pub led_radius: f32,
    pub led_glow_radius_step: f32,
    pub led_glow_alpha_weights: [f32; N_GLOW_ALPHA_WEIGHTS],
}

/// Two-state pill switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoubleSwitchMetrics {
    pub track_width: f32,
    pub track_width_compact: f32,
    /// Between the track and each value label.
    pub track_padding: f32,
    pub track_height: f32,
    pub track_height_compact: f32,
    pub track_border_width: f32,
    pub circle_margin: f32,
    pub circle_radius_min: f32,
    pub glow_radius_offset: f32,
    pub highlight_radius_offset: f32,
    pub circle_highlight_threshold: f32,
}

/// Drag sensitivity and glow, common to the sliders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderMetrics {
    /// Normalized change per slider width of drag.
    pub drag_multiplier_normal: f32,
    /// With Shift held.
    pub drag_multiplier_fine: f32,
    /// With Ctrl (Command) held.
    pub drag_multiplier_coarse: f32,
    pub glow_alpha_weights: [f32; N_GLOW_ALPHA_WEIGHTS],
}

/// Horizontal slider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HSliderMetrics {
    /// Total widget height.
    pub height: f32,
    pub track_height: f32,
    pub travel_rounding: u8,
    pub handle_w: f32,
    pub handle_h: f32,
    /// Value text font size (drawn on the track).
    pub value_font_size: f32,
    pub glow_radius_step: f32,
    pub handle_rounding: f32,
    pub handle_glow_radius_step: f32,
    pub handle_shadow_offset_y: f32,
    pub handle_shadow_expand: f32,
}

/// Vertical slider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VSliderMetrics {
    /// Cell beside a stack of smaller widgets; its height is that of every
    /// cell.
    pub slot_width: f32,
    pub slot_height: f32,
    /// Limits of the cell in a row of its own, which shares the width.
    pub min_width: f32,
    pub max_width: f32,
    pub track_width: f32,
    /// Height of the track: the travel of the handle, handle included.
    pub travel_height: f32,
    pub travel_rounding: u8,
    pub handle_w: f32,
    pub handle_h: f32,
    /// Value text font size (in a row of its own below the track).
    pub value_font_size: f32,
    /// Between the track and the value, and between the value and the label.
    pub text_gap: f32,
    pub glow_radius_step: f32,
    pub handle_rounding: f32,
    pub handle_glow_radius_step: f32,
    pub handle_shadow_offset_y: f32,
    pub handle_shadow_expand: f32,
}

/// Knob.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnobMetrics<const N: usize> {
    /// Slot of each size: the knob with its value and its label.
    pub small_width: f32,
    pub small_height: f32,
    pub medium_width: f32,
    pub medium_height: f32,
    pub large_width: f32,
    pub large_height: f32,
    /// Between adjacent knobs.
    pub h_spacing: f32,

    /// Paint area of each size.
    pub small_size: f32,
    pub medium_size: f32,
    pub large_size: f32,

    pub label_height: f32,
    pub label_spacing: f32,
    pub value_area_height: f32,
    /// Vertical space between the parts.
    pub item_spacing: f32,

    /// Radius of the arcs = size × factor.
    pub radius_factor: f32,
    /// Height of the paint area = size × factor.
    pub height_factor: f32,
    /// Center below the middle of the paint area = height × factor.
    pub center_y_offset: f32,
    pub body_radius_factor: f32,
    pub body_border_width: f32,
    pub track_thickness: f32,
    pub value_thickness: f32,
    pub indicator_thickness: f32,
    pub indicator_length_factor: f32,
    pub indicator_start_factor: f32,
    pub bipolar_tick_inner_factor: f32,
    pub bipolar_tick_outer_factor: f32,

    pub glow_alpha_weights: [f32; N],
    pub glow_radius_step: f32,
    /// How many weights, the strongest, also glow inward.
    pub glow_inner_layers: usize,
    pub glow_inner_radius_step: f32,

    /// LED radius = size × factor, at least `led_size_min`.
    pub led_size_factor: f32,
    pub led_size_min: f32,
    /// Around the LED, also taking its clicks.
    pub led_glow_offset: f32,
    pub led_border_width: f32,

    /// Normalized change per point of drag.
    pub drag_sensitivity: f32,
    /// With Shift held.
    pub drag_sensitivity_fine: f32,
    /// With Ctrl (Command) held.
    pub drag_sensitivity_coarse: f32,
    /// Points of drag per step of a stepped parameter.
    pub drag_px_per_step: f32,
    /// With Shift held.
    pub drag_px_per_step_fine: f32,
}

impl<const N: usize> KnobMetrics<N> {
    /// Side of the paint area.
    pub fn size(&self, size: KnobSize) -> f32 {
        match size {
            KnobSize::Small => self.small_size,
            KnobSize::Medium => self.medium_size,
            KnobSize::Large => self.large_size,
        }
    }

    /// Width of the slot: the cell for a knob of this size.
    pub fn slot_width(&self, size: KnobSize) -> f32 {
        match size {
            KnobSize::Small => self.small_width,
            KnobSize::Medium => self.medium_width,
            KnobSize::Large => self.large_width,
        }
    }

    /// Height of the slot.
    pub fn slot_height(&self, size: KnobSize) -> f32 {
        match size {
            KnobSize::Small => self.small_height,
            KnobSize::Medium => self.medium_height,
            KnobSize::Large => self.large_height,
        }
    }

    /// Width of the border around the body.
    pub fn body_border(&self, size: KnobSize) -> f32 {
        self.body_border_width
            * match size {
                KnobSize::Small => 2.0,
                KnobSize::Medium => 3.0,
                KnobSize::Large => 4.0,
            }
    }

    /// How far the glow goes beyond the arc: the painter must be allowed to
    /// draw that much outside the paint area.
    pub fn glow_bleed_margin(&self) -> f32 {
        self.track_thickness.max(self.value_thickness) / 2.0 + self.glow_radius_step * N as f32
    }
}

/// Read-only values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValueMetrics {
    pub led_radius: f32,
    /// All the bars of a meter in a row of a slot.
    pub meter_height: f32,
    pub meter_height_compact: f32,
    /// Between two bars.
    pub meter_gap: f32,
    pub meter_rounding: f32,
    /// Mark of the peak.
    pub meter_peak_width: f32,
}

/// Buttons `−` and `+` of a numeric value. The standard ones are as high as
/// egui's own widgets (`interact_size.y`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonMetrics {
    pub button_padding: f32,
    pub button_size_compact: f32,
    pub button_padding_compact: f32,
    pub button_font_size_compact: f32,
}

/// The slots of a view in the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridMetrics {
    /// Between two rows.
    pub row_spacing: f32,
    /// Left free on the right of the fullest row.
    pub safety_margin: f32,
}

/// Sizes of a slot and of its widgets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotMetrics {
    pub slot_width: f32,
    /// Before the label, aligning labels across widget kinds.
    pub left_margin: f32,
    pub right_margin: f32,
    /// Sliders, combos, switches.
    pub widget_width: f32,
    pub widget_width_compact: f32,
    /// Numeric value field.
    pub value_width: f32,
    pub compact_widget_spacing: f32,

    pub text: TextMetrics,
    pub switch: SingleSwitchMetrics,
    pub toggle: DoubleSwitchMetrics,
    pub slider: SliderMetrics,
    pub hslider: HSliderMetrics,
    pub vslider: VSliderMetrics,
    pub knob: KnobMetrics<N_GLOW_ALPHA_WEIGHTS>,
    pub button: ButtonMetrics,
    pub value: ValueMetrics,
    pub grid: GridMetrics,

    pub combo_font_size: f32,

    pub slot_title_gap: f32,
    pub slot_title_bar_height: f32,
    pub slot_title_font_size: f32,
    pub subsection_title_gap: f32,
    pub subsection_tail_gap: f32,
    pub compact_side_widget_gap: f32,
    pub empty_line_height: f32,
    pub header_post_gap: f32,
    pub header_font_size: f32,
    pub missing_param_row_height: f32,
}

impl SlotMetrics {
    const LABEL_WIDTH_FACTOR: f32 = 0.28;
    const VALUE_WIDTH_FACTOR: f32 = 0.18;
    const LABEL_COMPACT_FACTOR: f32 = 0.35;
    /// Fraction of the compact label width for self-labelling widgets.
    const LABEL_LED_SWITCH_FACTOR: f32 = 1.5;
    const MIN_LABEL_WIDTH: f32 = 30.0;
    const MAX_LABEL_WIDTH: f32 = 70.0;
    const MIN_VALUE_WIDTH: f32 = 28.0;
    const MAX_VALUE_WIDTH: f32 = 55.0;
    const MIN_COMPACT_SLOT: f32 = 70.0;
    const MAX_COMPACT_SLOT: f32 = 120.0;
    /// Subtracted from the egui width of a slot: frame inner margin, scroll
    /// gutters and other chrome that `available_width()` does not report.
    pub const SLOT_FRAME_HORIZONTAL_INSET: f32 = 28.0;

    /// The metrics of a slot `slot_width` points wide (its
    /// `ui.available_width()` before the slot frame opens).
    pub fn from_slot_width(slot_width: f32) -> Self {
        let margins = LEFT_MARGIN + RIGHT_MARGIN + LABEL_PADDING;
        let slot_w = slot_width - Self::SLOT_FRAME_HORIZONTAL_INSET;

        let label_w =
            (slot_w * Self::LABEL_WIDTH_FACTOR).clamp(Self::MIN_LABEL_WIDTH, Self::MAX_LABEL_WIDTH);
        let value_w =
            (slot_w * Self::VALUE_WIDTH_FACTOR).clamp(Self::MIN_VALUE_WIDTH, Self::MAX_VALUE_WIDTH);
        let widget_w = (slot_w - label_w - margins).max(50.0);

        let compact_slot_w = (slot_w - COMPACT_REFERENCE_KNOB - COMPACT_WIDGET_SPACING)
            .clamp(Self::MIN_COMPACT_SLOT, Self::MAX_COMPACT_SLOT);
        let label_compact_w = (compact_slot_w * Self::LABEL_COMPACT_FACTOR).clamp(20.0, 50.0);
        let label_compact_w_inline = label_compact_w * Self::LABEL_LED_SWITCH_FACTOR;
        let widget_compact_w = (compact_slot_w - label_compact_w - margins).clamp(35.0, 90.0);

        Self {
            slot_width: slot_w,
            left_margin: LEFT_MARGIN,
            right_margin: RIGHT_MARGIN,
            widget_width: widget_w,
            widget_width_compact: widget_compact_w,
            value_width: value_w,
            compact_widget_spacing: COMPACT_WIDGET_SPACING,
            text: TextMetrics {
                label_width: label_w,
                label_width_compact: label_compact_w,
                label_width_led_switch: label_compact_w_inline,
                label_height: LABEL_HEIGHT,
                label_padding: LABEL_PADDING,
                label_font_size: LABEL_FONT_SIZE,
                label_font_size_compact: LABEL_FONT_SIZE_COMPACT,
            },
            switch: SingleSwitchMetrics {
                height: SWITCH_HEIGHT,
                height_compact: SWITCH_HEIGHT_COMPACT,
                item_spacing: SWITCH_ITEM_SPACING,
                param_gap: SWITCH_PARAM_GAP,
                button_min_width: SWITCH_BUTTON_MIN_W,
                corner_radius: SWITCH_CORNER_RADIUS,
                border_width: SWITCH_BORDER_WIDTH,
                button_font_size: SWITCH_BUTTON_FONT_SIZE,
                segment_font_size: SWITCH_SEGMENT_FONT_SIZE,
                label_font_size_compact: SWITCH_LABEL_FONT_SIZE_COMPACT,
                led_size: SWITCH_LED_SIZE,
                led_radius: SWITCH_LED_RADIUS,
                led_glow_radius_step: LED_GLOW_RADIUS_STEP,
                led_glow_alpha_weights: GLOW_ALPHA_WEIGHTS_6,
            },
            toggle: DoubleSwitchMetrics {
                track_width: TOGGLE_TRACK_WIDTH,
                track_width_compact: TOGGLE_TRACK_WIDTH_COMPACT,
                track_padding: TOGGLE_TRACK_PADDING,
                track_height: TOGGLE_TRACK_HEIGHT,
                track_height_compact: TOGGLE_TRACK_HEIGHT_COMPACT,
                track_border_width: TOGGLE_TRACK_BORDER_WIDTH,
                circle_margin: TOGGLE_CIRCLE_MARGIN,
                circle_radius_min: TOGGLE_CIRCLE_RADIUS_MIN,
                glow_radius_offset: TOGGLE_GLOW_RADIUS_OFFSET,
                highlight_radius_offset: TOGGLE_HIGHLIGHT_RADIUS_OFFSET,
                circle_highlight_threshold: TOGGLE_CIRCLE_HIGHLIGHT_THRESHOLD,
            },
            slider: SliderMetrics {
                drag_multiplier_normal: SLIDER_DRAG_MULTIPLIER_NORMAL,
                drag_multiplier_fine: SLIDER_DRAG_MULTIPLIER_FINE,
                drag_multiplier_coarse: SLIDER_DRAG_MULTIPLIER_COARSE,
                glow_alpha_weights: GLOW_ALPHA_WEIGHTS_6,
            },
            hslider: HSliderMetrics {
                height: HSLIDER_HEIGHT,
                track_height: HSLIDER_TRACK_HEIGHT,
                travel_rounding: HSLIDER_TRACK_ROUNDING,
                handle_w: HSLIDER_HANDLE_W,
                handle_h: HSLIDER_HANDLE_H,
                handle_rounding: HSLIDER_HANDLE_ROUNDING,
                value_font_size: HSLIDER_VALUE_FONT_SIZE,
                glow_radius_step: HSLIDER_GLOW_RADIUS_STEP,
                handle_glow_radius_step: HSLIDER_HANDLE_GLOW_RADIUS_STEP,
                handle_shadow_offset_y: HSLIDER_HANDLE_SHADOW_OFFSET_Y,
                handle_shadow_expand: HSLIDER_HANDLE_SHADOW_EXPAND,
            },
            vslider: VSliderMetrics {
                slot_width: VSLIDER_SLOT_W,
                slot_height: VSLIDER_SLOT_H,
                min_width: VSLIDER_MIN_W,
                max_width: VSLIDER_MAX_W,
                track_width: VSLIDER_TRACK_WIDTH,
                travel_height: VSLIDER_TRAVEL_HEIGHT,
                travel_rounding: VSLIDER_TRACK_ROUNDING,
                handle_w: VSLIDER_HANDLE_W,
                handle_h: VSLIDER_HANDLE_H,
                value_font_size: VSLIDER_VALUE_FONT_SIZE,
                text_gap: VSLIDER_TEXT_GAP,
                glow_radius_step: VSLIDER_GLOW_RADIUS_STEP,
                handle_rounding: VSLIDER_HANDLE_ROUNDING,
                handle_glow_radius_step: VSLIDER_HANDLE_GLOW_RADIUS_STEP,
                handle_shadow_offset_y: VSLIDER_HANDLE_SHADOW_OFFSET_Y,
                handle_shadow_expand: VSLIDER_HANDLE_SHADOW_EXPAND,
            },
            knob: KnobMetrics {
                small_width: KNOB_SLOT_SMALL_W,
                small_height: KNOB_SLOT_SMALL_H,
                medium_width: KNOB_SLOT_MEDIUM_W,
                medium_height: KNOB_SLOT_MEDIUM_H,
                large_width: KNOB_SLOT_LARGE_W,
                large_height: KNOB_SLOT_LARGE_H,
                h_spacing: KNOB_SLOT_H_SPACING,
                small_size: KNOB_SMALL_SIZE,
                medium_size: KNOB_MEDIUM_SIZE,
                large_size: KNOB_LARGE_SIZE,
                label_height: KNOB_LABEL_HEIGHT,
                label_spacing: KNOB_LABEL_SPACING,
                value_area_height: KNOB_VALUE_AREA_HEIGHT,
                item_spacing: KNOB_ITEM_SPACING,
                radius_factor: KNOB_RADIUS_FACTOR,
                height_factor: KNOB_HEIGHT_FACTOR,
                center_y_offset: KNOB_CENTER_Y_OFFSET,
                body_radius_factor: KNOB_BODY_RADIUS_FACTOR,
                body_border_width: KNOB_BODY_BORDER_WIDTH,
                track_thickness: KNOB_TRACK_THICKNESS,
                value_thickness: KNOB_VALUE_THICKNESS,
                indicator_thickness: KNOB_INDICATOR_THICKNESS,
                indicator_length_factor: KNOB_INDICATOR_LENGTH_FACTOR,
                indicator_start_factor: KNOB_INDICATOR_START_FACTOR,
                bipolar_tick_inner_factor: KNOB_BIPOLAR_TICK_INNER_FACTOR,
                bipolar_tick_outer_factor: KNOB_BIPOLAR_TICK_OUTER_FACTOR,
                glow_alpha_weights: GLOW_ALPHA_WEIGHTS_6,
                glow_radius_step: KNOB_GLOW_RADIUS_STEP,
                glow_inner_layers: KNOB_GLOW_INNER_LAYERS,
                glow_inner_radius_step: KNOB_GLOW_INNER_RADIUS_STEP,
                led_size_factor: KNOB_LED_SIZE_FACTOR,
                led_size_min: KNOB_LED_SIZE_MIN,
                led_glow_offset: KNOB_LED_GLOW_OFFSET,
                led_border_width: KNOB_LED_BORDER_WIDTH,
                drag_sensitivity: KNOB_DRAG_SENSITIVITY,
                drag_sensitivity_fine: KNOB_DRAG_SENSITIVITY_FINE,
                drag_sensitivity_coarse: KNOB_DRAG_SENSITIVITY_COARSE,
                drag_px_per_step: KNOB_DRAG_PX_PER_STEP,
                drag_px_per_step_fine: KNOB_DRAG_PX_PER_STEP_FINE,
            },
            button: ButtonMetrics {
                button_padding: BUTTON_PADDING,
                button_size_compact: BUTTON_SIZE_COMPACT,
                button_padding_compact: BUTTON_PADDING_COMPACT,
                button_font_size_compact: BUTTON_FONT_SIZE_COMPACT,
            },
            value: ValueMetrics {
                led_radius: VALUE_LED_RADIUS,
                meter_height: VALUE_METER_H,
                meter_height_compact: VALUE_METER_COMPACT_H,
                meter_gap: VALUE_METER_GAP,
                meter_rounding: VALUE_METER_ROUNDING,
                meter_peak_width: VALUE_METER_PEAK_W,
            },
            grid: GridMetrics {
                row_spacing: GRID_ROW_SPACING,
                safety_margin: GRID_SAFETY_MARGIN,
            },
            combo_font_size: COMBO_FONT_SIZE,
            slot_title_gap: SLOT_TITLE_GAP,
            slot_title_bar_height: SLOT_TITLE_BAR_HEIGHT,
            slot_title_font_size: SLOT_TITLE_FONT_SIZE,
            subsection_title_gap: SUBSECTION_TITLE_GAP,
            subsection_tail_gap: SUBSECTION_TAIL_GAP,
            compact_side_widget_gap: COMPACT_SIDE_WIDGET_GAP,
            empty_line_height: EMPTY_LINE_HEIGHT,
            header_post_gap: HEADER_POST_GAP,
            header_font_size: HEADER_FONT_SIZE,
            missing_param_row_height: MISSING_PARAM_ROW_HEIGHT,
        }
    }

    /// Narrowest and widest cell of a primary widget (a knob or a vertical
    /// slider) in a row of its own. Knobs have one width.
    pub fn primary_width_range(&self, render: ParamRenderType) -> (f32, f32) {
        match knob_size(render) {
            Some(size) => (self.knob.slot_width(size), self.knob.slot_width(size)),
            None => (self.vslider.min_width, self.vslider.max_width),
        }
    }

    /// Width of each of `n` primary widgets with a stack beside them: its
    /// usual cell, or less to leave the stack the width that
    /// [`pack`](crate::ui::flow::pack) has counted on.
    pub fn width_beside_stack(&self, render: ParamRenderType, n: usize) -> f32 {
        let (min, _) = self.primary_width_range(render);
        let n = n.max(1) as f32;
        let stack = Self::MIN_COMPACT_SLOT + self.compact_widget_spacing;
        let run = self.slot_width - stack - self.knob.h_spacing * (n - 1.0);
        self.primary_slot_size(render).x.min((run / n).max(min))
    }

    /// Usual cell of a primary widget.
    pub fn primary_slot_size(&self, render: ParamRenderType) -> Vec2 {
        match knob_size(render) {
            Some(size) => Vec2::new(self.knob.slot_width(size), self.knob.slot_height(size)),
            None => Vec2::new(self.vslider.slot_width, self.vslider.slot_height),
        }
    }

    /// Width of each of `n` primary widgets alone on a row `width` wide: they
    /// share it, within their limits.
    pub fn shared_width(&self, render: ParamRenderType, n: usize, width: f32) -> f32 {
        let (min, max) = self.primary_width_range(render);
        let n = n.max(1) as f32;
        ((width - self.knob.h_spacing * (n - 1.0)) / n).clamp(min, max)
    }

    /// Narrowest room for primary widgets with a stack beside them: the stacks
    /// of a slot start on the same column. Less in a narrow slot, where the
    /// stack would have no room.
    pub fn stack_start(&self) -> f32 {
        let stack = Self::MIN_COMPACT_SLOT + self.compact_widget_spacing;
        self.knob.medium_width.min(self.slot_width - stack)
    }

    /// Widget width, standard or compact.
    #[inline]
    pub fn widget_w(&self, compact: bool) -> f32 {
        if compact {
            self.widget_width_compact
        } else {
            self.widget_width
        }
    }

    /// Label width, standard or compact.
    #[inline]
    pub fn label_w(&self, compact: bool) -> f32 {
        if compact {
            self.text.label_width_compact
        } else {
            self.text.label_width
        }
    }
}

/// Size of the knob, if `render` is one.
fn knob_size(render: ParamRenderType) -> Option<KnobSize> {
    match render {
        ParamRenderType::KnobSmall => Some(KnobSize::Small),
        ParamRenderType::KnobMedium => Some(KnobSize::Medium),
        ParamRenderType::KnobLarge => Some(KnobSize::Large),
        _ => None,
    }
}

/// In points, with the width [`SlotMetrics::slot_width`].
impl FlowMetrics for SlotMetrics {
    fn primary_width(&self, render: ParamRenderType) -> f32 {
        self.primary_width_range(render).0
    }

    fn side_min_width(&self, render: ParamRenderType) -> Option<f32> {
        (render != ParamRenderType::KnobLarge).then_some(Self::MIN_COMPACT_SLOT)
    }

    fn spacing(&self) -> f32 {
        self.knob.h_spacing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_are_proportional_and_clamped() {
        // 200 points: 172 after the frame inset; label 28 % = 48.16.
        let m = SlotMetrics::from_slot_width(200.0);
        assert!(
            (m.text.label_width - 48.16).abs() < 1e-3,
            "{}",
            m.text.label_width
        );
        assert!(
            (m.widget_width - (172.0 - 48.16 - 4.0)).abs() < 1e-3,
            "{}",
            m.widget_width
        );
        // Very wide and very narrow slots hit the limits.
        assert_eq!(SlotMetrics::from_slot_width(2000.0).text.label_width, 70.0);
        assert_eq!(SlotMetrics::from_slot_width(60.0).text.label_width, 30.0);
        assert_eq!(SlotMetrics::from_slot_width(60.0).widget_width, 50.0);
    }
}
