// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A layout tied to the parameters of a plugin: what is found, what is left out
//! and what is reported; its sections, rows and keyboard focus.

use std::sync::Arc;

use nice_plug::prelude::*;
use srparams::nice::NiceParamTable;
use srparams::{ParamKey, ParamReader, SrParams};
use srui::ui::ParamRenderType;
use srui::ui::flow::{Cluster, FlowMetrics, pack, sections};
use srui::ui::focus::Focus;
use srui::ui::layout::Layout;
use srui::ui::view::{Item, LayoutIssue, SlotContent, SubSection};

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

/// Knobs 60 wide, sliders 40, spacing 4; 100 for a stack beside them.
struct Points;

impl FlowMetrics for Points {
    fn primary_width(&self, render: ParamRenderType) -> f32 {
        match render {
            ParamRenderType::SliderVertical => 40.0,
            ParamRenderType::KnobLarge => 120.0,
            _ => 60.0,
        }
    }
    fn side_min_width(&self, render: ParamRenderType) -> Option<f32> {
        (render != ParamRenderType::KnobLarge).then_some(100.0)
    }
    fn spacing(&self) -> f32 {
        4.0
    }
}

/// The items of a slot drawn as `renders`; an empty string is an `EmptyLine`.
fn items(renders: &[&str]) -> Vec<Item> {
    let items: Vec<String> = renders
        .iter()
        .map(|r| match *r {
            "" => "{ type = \"EmptyLine\" }".to_string(),
            r => format!("{{ type = \"Param\", param = \"seq.on\", render = \"{r}\" }}"),
        })
        .collect();
    let text = format!(
        "[[slots]]\nname=\"s\"\ntitle=\"S\"\nitems=[{}]\n[[views]]\nname=\"v\"\nslots=[\"s\"]",
        items.join(",")
    );
    let (view, issues) = Layout::from_toml(&text)
        .unwrap()
        .resolve("v", &table(), true);
    assert_eq!(issues, []);
    view.slots().next().unwrap().items().to_vec()
}

#[test]
fn items_flow_into_rows() {
    let row = |primaries, side| Cluster::Row { primaries, side };
    let (small, switch) = ("KnobSmall", "SingleSwitch");

    // Three knobs fit in 188 (3 x 60 + 2 x 4), and not in 187.
    let knobs = items(&[small; 4]);
    assert_eq!(
        pack(&knobs, 188.0, &Points),
        [row(0..3, 3..3), row(3..4, 4..4)]
    );
    assert_eq!(
        pack(&knobs, 187.0, &Points),
        [row(0..2, 2..2), row(2..4, 4..4)]
    );
    // One at least, however narrow the slot.
    assert_eq!(pack(&knobs, 10.0, &Points).len(), 4);

    // 100 are left after one knob and the spacing: the switches go beside it,
    // up to what is not a parameter.
    let mixed = items(&[small, switch, "Text", "", switch]);
    let beside = [row(0..1, 1..3), Cluster::Single(3), Cluster::Single(4)];
    assert_eq!(pack(&mixed, 164.0, &Points), beside);
    assert_eq!(pack(&mixed, 163.0, &Points).len(), 5);

    // A large knob is alone, and different kinds do not share a row.
    let large = items(&["KnobLarge", "KnobLarge", switch, "SliderVertical", small]);
    let alone = [
        row(0..1, 1..1),
        row(1..2, 2..2),
        Cluster::Single(2),
        row(3..4, 4..4),
        row(4..5, 5..5),
    ];
    assert_eq!(pack(&large, 1000.0, &Points), alone);
}

#[test]
fn sections_start_at_their_title() {
    let sub = |t: &str| section(t, false);
    let (line, empty) = (Item::Separator, Item::EmptyLine);
    let list = [
        line.clone(),
        sub("Unused"),
        sub("Pitch"),
        empty.clone(),
        line.clone(),
        sub("Last"),
    ];
    let got: Vec<_> = sections(&list).iter().map(|s| (s.title, s.items)).collect();
    assert_eq!(
        got,
        [
            (None, &[line.clone()][..]),
            (Some("Pitch"), &[empty, line][..]),
        ]
    );
    assert!(sections(&[]).is_empty());
}

#[test]
fn the_focus_goes_round_the_parameters() {
    let t = table();
    let (view, _) = Layout::from_toml(GOOD).unwrap().resolve("Main", &t, true);
    let mut f = Focus::new(&view);
    let at = |f: &Focus| f.current().map(|i| (i.slot, i.item)).unwrap();

    // Slot 1 is custom, and item 2 of the others a separator.
    let mut seen = vec![at(&f)];
    for _ in 0..6 {
        f.next_item();
        seen.push(at(&f));
    }
    assert_eq!(
        seen,
        [(0, 0), (0, 1), (0, 3), (2, 0), (2, 1), (2, 3), (0, 0)]
    );
    f.prev_item();
    assert_eq!(at(&f), (2, 3));

    f.next_slot();
    assert_eq!(at(&f), (0, 0));
    f.prev_slot();
    assert_eq!(at(&f), (2, 3));
    assert!(f.current().unwrap().enable.is_some());

    let tempo = t.get_id("seq.tempo").unwrap();
    assert!(f.go_to(tempo));
    assert_eq!(at(&f), (0, 1));
    assert!(!f.go_to(t.get_id("voice[1].level").unwrap()));
    assert_eq!(at(&f), (0, 1));

    // Nothing to go round: no parameters, or a single slot.
    let mut none = Focus::default();
    none.next_item();
    none.prev_slot();
    assert_eq!(none.current(), None);
    let single = r#"
        [[slots]]
        name = "s"
        title = "S"
        items = [{ type = "Param", param = "seq.on" }, { type = "Param", param = "seq.tempo" }]
        [[views]]
        name = "v"
        slots = ["s"]
    "#;
    let (view, _) = Layout::from_toml(single).unwrap().resolve("v", &t, true);
    let mut one = Focus::new(&view);
    one.next_item();
    one.next_slot();
    assert_eq!(at(&one), (0, 1));
}

fn section(title: &str, beside: bool) -> Item {
    Item::SubSection(SubSection {
        title: title.to_string(),
        beside,
        width_units: 2.0,
    })
}

/// A section stands beside another only if that one is there, with its frame.
#[test]
fn sections_side_by_side() {
    let line = || Item::Separator;
    let list = [
        line(),
        section("After no title", true),
        line(),
        section("Beside", true),
        line(),
        section("Below", false),
        line(),
        section("Empty", false),
        section("After an empty one", true),
        line(),
    ];
    let got: Vec<_> = sections(&list).iter().map(|s| s.beside).collect();
    assert_eq!(got, [false, false, true, false, false]);
    assert_eq!(sections(&list)[2].width_units, 2.0);

    let toml = |fields: &str| {
        let item = format!(r#"items = [{{ type = "SubSection", text = "A", {fields} }}]"#);
        Layout::from_toml(&format!("[[slots]]\nname = \"s\"\ntitle = \"S\"\n{item}"))
    };
    assert!(toml("beside = true, width_units = 2.5").is_ok());
    assert!(toml("width_units = 0").is_err());
    assert!(toml("label = \"B\"").is_err());
}
