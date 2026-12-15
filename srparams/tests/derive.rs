// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `#[derive(SrParams)]` against nice-plug: ids, groups, order, pointers,
//! generated keys, and the table built on them.

use std::sync::Arc;

use nice_plug::prelude::*;
use srparams::convention::check_ids;
use srparams::nice::NiceParamTable;
use srparams::{ModuleParams, ParamReader, SrParams, StaticKey};

#[derive(SrParams)]
pub struct Seq {
    pub on: BoolParam,
    pub tempo: FloatParam,
}

#[derive(SrParams)]
pub struct Tonal {
    pub level: FloatParam,
    // An id part different from the field.
    #[srparams(name = "vr4")]
    pub decay: FloatParam,
}

#[derive(SrParams)]
pub struct Noise {
    pub r#type: IntParam,
    #[srparams(skip)]
    pub unused: u32,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    #[srparams(group = "Sequencer")]
    pub seq: Seq,
    #[srparams(groups = ["BD", "CL", "LB"])]
    pub pe78tonal: [Tonal; 3],
    pub pe78noise: Noise,
    #[srparams(skip)]
    pub extra: String,
}

fn float(name: &str) -> FloatParam {
    FloatParam::new(name, 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
}

fn root() -> Root {
    Root {
        seq: Seq {
            on: BoolParam::new("On", false),
            tempo: float("Tempo").hide(),
        },
        pe78tonal: std::array::from_fn(|i| Tonal {
            level: float(&format!("Level {i}")),
            decay: float(&format!("Decay {i}")),
        }),
        pe78noise: Noise {
            r#type: IntParam::new("Type", 0, IntRange::Linear { min: 0, max: 3 }),
            unused: 0,
        },
        extra: String::new(),
    }
}

#[test]
fn param_map_lists_modules_and_parameters_in_field_order() {
    let root = root();
    let map: Vec<(String, String)> = root
        .param_map()
        .into_iter()
        .map(|(id, _, group)| (id, group))
        .collect();
    let expected = [
        ("seq.on", "Sequencer"),
        ("seq.tempo", "Sequencer"),
        ("pe78tonal[1].level", "BD"),
        ("pe78tonal[1].vr4", "BD"),
        ("pe78tonal[2].level", "CL"),
        ("pe78tonal[2].vr4", "CL"),
        ("pe78tonal[3].level", "LB"),
        ("pe78tonal[3].vr4", "LB"),
        ("pe78noise.type", ""),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(id, g)| (id.to_string(), g.to_string()))
        .collect();
    assert_eq!(map, expected);
    let ids: Vec<String> = map.into_iter().map(|(id, _)| id).collect();
    assert!(check_ids(ids.iter().map(String::as_str)).is_empty());
}

#[test]
fn pointers_are_the_fields() {
    let root = root();
    let map = root.param_map();
    let ptr = |id: &str| map.iter().find(|(i, _, _)| i == id).unwrap().1;
    assert_eq!(ptr("seq.on"), root.seq.on.as_ptr());
    assert_eq!(ptr("pe78tonal[2].vr4"), root.pe78tonal[1].decay.as_ptr());
    assert_eq!(ptr("pe78noise.type"), root.pe78noise.r#type.as_ptr());
}

#[test]
fn generated_keys_match_the_ids() {
    const CL_VR4: StaticKey = Root::PE78TONAL.at(2).param(Tonal::DECAY);
    assert_eq!(CL_VR4.to_id(), "pe78tonal[2].vr4");
    assert_eq!(Root::SEQ.param(Seq::ON).to_id(), "seq.on");
    assert_eq!(Root::PE78NOISE.param(Noise::TYPE).to_id(), "pe78noise.type");
    assert_eq!(Root::PE78TONAL.count(), 3);
    assert_eq!(Tonal::NAMES, ["level", "vr4"]);
    assert_eq!(Noise::NAMES, ["type"]);

    // Every generated key is in the table, at the field it names.
    let params = Arc::new(root());
    let table = NiceParamTable::new(params.clone()).unwrap();
    assert_eq!(table.table().len(), 9);
    let p = table.get(&CL_VR4.to_key()).unwrap();
    assert_eq!(table.ptr(p), params.pe78tonal[1].decay.as_ptr());
    assert_eq!(table.name(p), "Decay 1");
    assert!(
        matches!(table.param(p), srparams::nice::NiceParam::Float(f) if std::ptr::eq(f, &params.pe78tonal[1].decay))
    );
    let on = table.get(&Root::SEQ.param(Seq::ON).to_key()).unwrap();
    let tempo = table.get(&Root::SEQ.param(Seq::TEMPO).to_key()).unwrap();
    assert!(matches!(
        table.param(on),
        srparams::nice::NiceParam::Bool(_)
    ));
    assert!(!table.is_hidden(on));
    assert!(table.is_hidden(tempo));
    for m in Root::PE78TONAL.iter() {
        for name in [Tonal::LEVEL, Tonal::DECAY] {
            assert!(table.get(&m.param(name).to_key()).is_some(), "{m:?}");
        }
    }
}
