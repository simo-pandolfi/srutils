// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A layout tied to the parameters of a plugin: what is found, what is left out
//! and what is reported.

use std::sync::Arc;

use nice_plug::prelude::*;
use srparams::nice::NiceParamTable;
use srparams::{ParamKey, ParamReader, SrParams};
use srui::ui::ParamRenderType;
use srui::ui::layout::Layout;
use srui::ui::view::{Item, LayoutIssue, SlotContent};

#[derive(SrParams)]
pub struct Seq {
    pub on: BoolParam,
    pub tempo: FloatParam,
}

#[derive(SrParams)]
pub struct Voice {
    pub level: FloatParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    pub seq: Seq,
    pub voice: [Voice; 2],
}

fn table() -> NiceParamTable {
    let unit = |name: &str| FloatParam::new(name, 0.5, FloatRange::Linear { min: 0.0, max: 1.0 });
    NiceParamTable::new(Arc::new(Root {
        seq: Seq {
            on: BoolParam::new("Sequencer", false),
            tempo: unit("Tempo").hide(),
        },
        voice: ["BD", "CL"].map(|v| Voice {
            level: unit(&format!("{v} level")),
        }),
    }))
    .unwrap()
}

const GOOD: &str = r#"
    [[slots]]
    name = "seq"
    title = "Sequencer"
    items = [
        { type = "Param", param = "seq.on", render = "DoubleSwitch" },
        { type = "Param", param = "seq.tempo" },
        { type = "Separator" },
        { type = "Param", param = "voice[2].level", enable = "seq.on", label = "Clave" },
    ]
    [[slots]]
    name = "pins"
    title = "Pattern"
    custom = "pins"
    [[views]]
    name = "Main"
    slots = [["seq"], ["pins", "seq"]]
    row_weights = [1, 2]
"#;

#[test]
fn a_view_has_the_parameters_of_the_plugin() {
    let t = table();
    let layout = Layout::from_toml(GOOD).unwrap();
    assert_eq!(layout.check(&t, &["pins"]), []);

    let (view, issues) = layout.resolve("Main", &t, false);
    assert_eq!(issues, []);
    let names: Vec<&str> = view.slots().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["seq", "pins", "seq"]);
    assert_eq!(view.rows[1].weight, 2.0);
    assert_eq!(
        view.rows[1].slots[0].content,
        SlotContent::Custom("pins".to_string())
    );

    // The tempo is hidden from the host: only a standalone shows it.
    let items = view.rows[0].slots[0].items();
    assert_eq!(items.len(), 3);
    let (all, _) = layout.resolve("Main", &t, true);
    assert_eq!(all.rows[0].slots[0].items().len(), 4);

    let Item::Param(on) = &items[0] else {
        panic!("{items:?}");
    };
    assert_eq!(on.label, "Sequencer");
    let Item::Param(level) = &items[2] else {
        panic!("{items:?}");
    };
    let key = ParamKey::parse("voice[2].level").unwrap();
    assert_eq!(Some(level.param), t.find(&key));
    assert_eq!(level.enable, Some(on.param));
    assert_eq!(level.label, "Clave");
}

#[test]
fn what_the_plugin_does_not_have_is_left_out_and_reported() {
    let t = table();
    let layout = Layout::from_toml(
        r#"
        default_view = "Gone"
        [[slots]]
        name = "s"
        title = "S"
        items = [
            { type = "Param", param = "voice[3].level" },
            { type = "Param", param = "voice[1].level", render = "DoubleSwitch", enable = "voice[2].level" },
            { type = "Custom", name = "order" },
        ]
        [[views]]
        name = "Main"
        slots = [["aux_full"], ["s", "aux_full"]]
        row_weights = [5, 2, 3]
        "#,
    )
    .unwrap();

    let (view, issues) = layout.resolve("Main", &t, false);
    // The first row is empty and goes, with its weight.
    assert_eq!(view.rows.len(), 1);
    assert_eq!(view.rows[0].weight, 2.0);
    let items = view.rows[0].slots[0].items();
    let Item::Param(level) = &items[0] else {
        panic!("{items:?}");
    };
    assert_eq!((level.render, level.enable), (ParamRenderType::Text, None));

    let text: Vec<String> = issues.iter().map(ToString::to_string).collect();
    assert_eq!(
        text,
        [
            "view \"Main\": 3 row_weights for 2 rows",
            "view \"Main\": slot \"aux_full\" does not exist",
            "view \"Main\": slot \"aux_full\" does not exist",
            "slot \"s\": parameter \"voice[3].level\" does not exist",
            "slot \"s\": enable \"voice[2].level\" is not a bool",
            "slot \"s\": \"voice[1].level\" cannot be drawn as DoubleSwitch",
        ]
    );

    let all = layout.check(&t, &[]);
    assert!(all.contains(&LayoutIssue::UnknownView("Gone".into())));
    assert!(all.contains(&LayoutIssue::UnknownCustom {
        slot: "s".into(),
        name: "order".into()
    }));
    assert_eq!(all.len(), issues.len() + 2);

    let (empty, issues) = layout.resolve("Other", &t, false);
    assert!(empty.rows.is_empty());
    assert_eq!(issues, [LayoutIssue::UnknownView("Other".into())]);
}
