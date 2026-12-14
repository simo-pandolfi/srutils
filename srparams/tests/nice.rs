// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The nice-plug adapter against a recording host context: lookups by key,
//! reading, and writing inside gestures.

use std::sync::{Arc, Mutex};

use nice_plug::context::PluginApi;
use nice_plug::context::gui::GuiContextInner;
use nice_plug::params::internals::ParamPtr;
use nice_plug::prelude::*;
use srparams::convention::check_ids;
use srparams::nice::NiceParamTable;
use srparams::{ParamKey, ParamReader, ParamWriter, TableError};

#[derive(Params)]
struct TestParams {
    #[id = "seq.on"]
    on: BoolParam,
    #[id = "seq.group"]
    group: IntParam,
    #[id = "pe78tonal[1].level"]
    level: FloatParam,
    #[id = "pe78tonal[2].vr4"]
    vr4: FloatParam,
}

impl Default for TestParams {
    fn default() -> Self {
        Self {
            on: BoolParam::new("Sequencer", false),
            group: IntParam::new("Group", 2, IntRange::Linear { min: 0, max: 4 }),
            level: FloatParam::new(
                "BD level",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 6.0,
                },
            )
            .with_unit(" dB"),
            vr4: FloatParam::new(
                "CL decay (VR4)",
                0.5,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
        }
    }
}

#[derive(Params)]
struct BadParams {
    #[id = "seq_on"]
    on: BoolParam,
}

/// A host context that applies and records every call.
#[derive(Default)]
struct Recorder {
    calls: Mutex<Vec<String>>,
}

impl GuiContextInner for Recorder {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Standalone
    }
    unsafe fn raw_begin_set_parameter(&self, p: ParamPtr) {
        let name = unsafe { p.name() }.to_string();
        self.calls.lock().unwrap().push(format!("begin {name}"));
    }
    unsafe fn raw_set_parameter_normalized(&self, p: ParamPtr, v: f32) {
        unsafe { p._internal_set_normalized_value(v) };
        let name = unsafe { p.name() }.to_string();
        self.calls.lock().unwrap().push(format!("set {name} {v}"));
    }
    unsafe fn raw_end_set_parameter(&self, p: ParamPtr) {
        let name = unsafe { p.name() }.to_string();
        self.calls.lock().unwrap().push(format!("end {name}"));
    }
    fn get_state(&self) -> PluginState {
        unimplemented!()
    }
    fn set_state(&self, _s: PluginState) {}
    fn request_restart(&self) {}
}

fn table() -> NiceParamTable {
    NiceParamTable::new(Arc::new(TestParams::default())).unwrap()
}

#[test]
fn ids_of_the_test_params_follow_the_convention() {
    let ids: Vec<String> = TestParams::default()
        .param_map()
        .into_iter()
        .map(|(id, ..)| id)
        .collect();
    assert!(check_ids(ids.iter().map(String::as_str)).is_empty());
}

#[test]
fn lookups_and_reading() {
    let t = table();
    assert_eq!(t.table().len(), 4);
    let group = t.get(&ParamKey::new("seq", 0, "group").unwrap()).unwrap();
    assert_eq!(t.name(group), "Group");
    assert_eq!(t.step_count(group), Some(4));
    assert_eq!(t.normalized(group), 0.5);
    assert_eq!(t.text(group), "2");
    assert_eq!(t.step_from(group, 0.5, true, false), 0.75);

    let level = t.get_id("pe78tonal[1].level").unwrap();
    assert_eq!(t.step_count(level), None);
    assert_eq!(t.text_of(level, 1.0), "6 dB");
    assert_eq!(t.table().module("pe78tonal", 2).count(), 1);
    assert!(t.get_id("pe78tonal[3].vr4").is_none());
}

#[test]
fn writes_are_gestures() {
    let t = table();
    let recorder = Recorder::default();
    let setter = ParamSetter::new(&recorder);
    let access = t.access(&setter);
    let on = t.get_id("seq.on").unwrap();
    let vr4 = t.get_id("pe78tonal[2].vr4").unwrap();

    access.set_once(on, 1.0);
    access.begin(vr4);
    access.set_normalized(vr4, 0.25);
    access.set_normalized(vr4, 0.75);
    access.end(vr4);

    assert_eq!(
        *recorder.calls.lock().unwrap(),
        [
            "begin Sequencer",
            "set Sequencer 1",
            "end Sequencer",
            "begin CL decay (VR4)",
            "set CL decay (VR4) 0.25",
            "set CL decay (VR4) 0.75",
            "end CL decay (VR4)",
        ]
    );
    assert_eq!(access.normalized(on), 1.0);
    assert_eq!(access.normalized(vr4), 0.75);
}

#[test]
fn ids_outside_the_convention_are_rejected() {
    assert!(matches!(
        NiceParamTable::new(Arc::new(BadParams { on: BoolParam::new("On", false) })),
        Err(TableError::BadId(id, _)) if id == "seq_on"
    ));
}
