// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Writes of the widgets, as complete host gestures (02/D24-A).

use ::egui::{PointerButton, Response, Ui};
use nice_plug::params::{BoolParam, Param};
use nice_plug::prelude::ParamSetter;

/// `target` (normalized) rounded to the steps of the parameter.
pub(crate) fn snapped<P: Param>(param: &P, target: f32) -> f32 {
    param.preview_normalized(param.preview_plain(target.clamp(0.0, 1.0)))
}

/// Writes `target` (normalized) in a gesture of its own; no gesture if the
/// parameter already has that value.
pub(crate) fn set_once<P: Param>(param: &P, setter: &ParamSetter, target: f32) {
    let target = snapped(param, target);
    if target != param.unmodulated_normalized_value() {
        write(param, setter, target);
    }
}

/// Writes `value` (normalized) in a gesture of its own.
pub(crate) fn write<P: Param>(param: &P, setter: &ParamSetter, value: f32) {
    setter.begin_set_parameter(param);
    setter.set_parameter_normalized(param, value);
    setter.end_set_parameter(param);
}

/// Default value, in a gesture of its own. Always written, even when the value
/// is already there: a host recording automation gets the reset.
pub(crate) fn reset<P: Param>(param: &P, setter: &ParamSetter) {
    write(param, setter, param.default_normalized_value());
}

/// State of a drag, kept in egui's memory under the widget's id. As long as it
/// is there, the gesture is open.
#[derive(Debug, Clone, Copy, PartialEq)]
struct DragState {
    /// Normalized value when the drag started.
    start: f32,
    /// Normalized travel since then (start + travel stays in 0..=1).
    travel: f32,
}

/// New travel after a drag step of `delta` (normalized, already scaled by
/// the sensitivity), kept so that `start + travel` stays in 0..=1: dragging
/// back from beyond an end moves the value at once.
fn drag_travel(start: f32, travel: f32, delta: f32) -> f32 {
    (start + travel + delta).clamp(0.0, 1.0) - start
}

/// Drag with the primary button: one gesture from the first value to the
/// release. `delta`: change asked by this frame, normalized.
///
/// Returns whether a drag is in progress. Other buttons do not drag: the right
/// one switches the enable parameter.
pub(crate) fn drag<P: Param>(
    ui: &Ui,
    response: &Response,
    param: &P,
    setter: &ParamSetter,
    delta: f32,
) -> bool {
    let id = response.id.with("drag");
    let current = param.unmodulated_normalized_value();
    if response.drag_started_by(PointerButton::Primary) {
        // Before the first value: `drag_started()` and `dragged()` are both
        // true in the first frame of a drag.
        setter.begin_set_parameter(param);
        let state = DragState {
            start: current,
            travel: 0.0,
        };
        ui.data_mut(|d| d.insert_temp(id, state));
    }
    let Some(mut state) = ui.data(|d| d.get_temp::<DragState>(id)) else {
        return false;
    };
    if response.dragged() {
        // From the start value, not from the current one, which is rounded to
        // the steps of the parameter: small changes would be lost.
        state.travel = drag_travel(state.start, state.travel, delta);
        ui.data_mut(|d| d.insert_temp(id, state));
        let target = snapped(param, state.start + state.travel);
        if target != current {
            setter.set_parameter_normalized(param, target);
        }
    }
    if response.drag_stopped() {
        setter.end_set_parameter(param);
        ui.data_mut(|d| d.remove::<DragState>(id));
        return false;
    }
    true
}

/// The enable parameter of a widget (srsynth `bool_param`), if it has one: a
/// right click on the widget switches it.
///
/// Returns whether the widget is enabled.
pub(crate) fn enable_on_right_click(
    response: &Response,
    enable: Option<&BoolParam>,
    setter: &ParamSetter,
) -> bool {
    let Some(enable) = enable else {
        return true;
    };
    if response.secondary_clicked() {
        set_once(enable, setter, if enable.value() { 0.0 } else { 1.0 });
    }
    enable.value()
}

/// Tooltip of a widget with an enable parameter.
pub(crate) fn enable_tooltip<P: Param>(param: &P, enable: &BoolParam) -> String {
    format!(
        "{}\n{}: {}\n\nRight-click: on / off\nDouble-click: default",
        param.name(),
        enable.name(),
        if enable.value() { "ON" } else { "OFF" },
    )
}

/// The fill starts at the default value: the range goes from negative to
/// positive values (srsynth `is_bipolar`). `min` and `max` are the plain values
/// of the two ends.
pub(crate) fn is_bipolar(min: f32, max: f32) -> bool {
    min < 0.0 && max > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travel_accumulates_small_steps() {
        // 100 frames of 0.001: a stepped parameter with 1/31 per step moves
        // three steps, which per-frame rounding would have lost.
        let start = 0.0;
        let mut travel = 0.0;
        for _ in 0..100 {
            travel = drag_travel(start, travel, 0.001);
        }
        assert!((travel - 0.1).abs() < 1e-5, "{travel}");
    }

    #[test]
    fn travel_stops_at_the_ends_and_comes_back_at_once() {
        let start = 0.9;
        let travel = drag_travel(start, 0.0, 0.5);
        assert!((start + travel - 1.0).abs() < 1e-6);
        let back = drag_travel(start, travel, -0.05);
        assert!((start + back - 0.95).abs() < 1e-6);
    }
}
