// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Writes of the widgets, as complete host gestures (02/D24-A).

use nice_plug::params::Param;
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
        setter.begin_set_parameter(param);
        setter.set_parameter_normalized(param, target);
        setter.end_set_parameter(param);
    }
}
