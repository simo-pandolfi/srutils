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
use srui::ui::flow::{Cluster, FlowMetrics, pack, sections};
use srui::ui::focus::Focus;
use srui::ui::layout::Layout;
use srui::ui::pitch::PitchScale;
use srui::ui::value::{Reading, ValueRenderType};
use srui::ui::view::{Item, LayoutIssue, MultiSelectView, SlotContent, SubSection};
use srui::ui::{ParamRenderType, ThemeRole};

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
        value: None,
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

#[derive(Enum, Debug, PartialEq, Clone, Copy)]
pub enum Shape {
    Sine,
    #[name = "Saw up"]
    SawUp,
}

#[derive(SrParams)]
pub struct Osc {
    pub shape: EnumParam<Shape>,
    pub level: FloatParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Synth {
    pub osc: [Osc; 2],
}

fn synth() -> NiceParamTable {
    let unit = FloatRange::Linear { min: 0.0, max: 1.0 };
    NiceParamTable::new(Arc::new(Synth {
        osc: ["A", "B"].map(|o| Osc {
            shape: EnumParam::new(format!("{o} shape"), Shape::Sine),
            level: FloatParam::new(format!("{o} level"), 0.5, unit),
        }),
    }))
    .unwrap()
}

const CHOICES: &str = r#"
    [choice_labels."osc.shape"]
    Sine = "~"
    "Saw up" = "/|"
    [choice_labels."osc[2].shape"]
    Sine = "S"
    [choice_hints."osc[2].shape"]
    "Saw up" = "Bright"
    [[slots]]
    name = "osc"
    title = "Osc"
    items = [
        { type = "Param", param = "osc[1].shape", render = "Segmented" },
        { type = "Param", param = "osc[2].shape", role = "Modulation" },
        { type = "Param", param = "osc[1].level" },
    ]
    [[views]]
    name = "Main"
    slots = ["osc"]
"#;

fn params_of(layout: &Layout) -> Vec<srui::ui::view::ParamView> {
    let (view, issues) = layout.resolve("Main", &synth(), false);
    assert_eq!(issues, []);
    let slot = view.slots().next().unwrap();
    let params = slot.items().iter().filter_map(|i| match i {
        Item::Param(p) => Some(p.clone()),
        _ => None,
    });
    params.collect()
}

#[test]
fn the_choices_have_the_texts_of_the_layout() {
    let mut layout = Layout::from_toml(CHOICES).unwrap();
    assert_eq!(layout.check(&synth(), &[]), []);
    let texts = |i: usize, layout: &Layout| -> Vec<(String, Option<String>)> {
        let choices = params_of(layout)[i].choices.clone();
        choices.into_iter().map(|c| (c.text, c.hint)).collect()
    };
    let own = |s: &str| (s.to_string(), None);
    assert_eq!(texts(0, &layout), [own("~"), own("/|")]);
    // The text of the instance, or the one for all of them.
    let bright = ("/|".to_string(), Some("Bright".to_string()));
    assert_eq!(texts(1, &layout), [own("S"), bright]);
    assert_eq!(texts(2, &layout), []);

    let roles: Vec<_> = params_of(&layout).iter().map(|p| p.role).collect();
    assert_eq!(
        roles,
        [ThemeRole::Main, ThemeRole::Modulation, ThemeRole::Main]
    );

    // The user's file changes a text and leaves the others.
    let user = "[choice_labels.\"osc.shape\"]\nSine = \"sin\"";
    layout.merge(Layout::from_toml(user).unwrap());
    assert_eq!(texts(0, &layout), [own("sin"), own("/|")]);

    // Without texts, or with some of them only.
    layout.choice_labels.clear();
    assert_eq!(texts(0, &layout), []);
    assert_eq!(texts(1, &layout)[0], own("Sine"));
}

#[test]
fn texts_of_choices_that_do_not_exist_are_reported() {
    let layout = Layout::from_toml(
        r#"
        [choice_labels."osc.shape"]
        Square = "[]"
        [choice_labels."osc.level"]
        Low = "L"
        [choice_hints."lfo.shape"]
        Sine = "Round"
        "#,
    )
    .unwrap();
    let key = |id: &str| ParamKey::parse(id).unwrap();
    assert_eq!(
        layout.check(&synth(), &[]),
        [
            LayoutIssue::NoChoices {
                param: key("osc.level")
            },
            LayoutIssue::UnknownChoice {
                param: key("osc.shape"),
                choice: "Square".into()
            },
            LayoutIssue::NoChoices {
                param: key("lfo.shape")
            },
        ]
    );

    let error = Layout::from_toml("[choice_labels.\"Osc.shape\"]\nSine = \"~\"").unwrap_err();
    assert!(error.to_string().contains("Osc.shape"), "{error}");
    let error = Layout::from_toml(
        "[[slots]]\nname = \"a\"\ntitle = \"A\"\nitems = [{ type = \"Separator\", role = \"Main\" }]",
    )
    .unwrap_err();
    assert!(error.to_string().contains("role"), "{error}");
}

/// One table for two parameters; the user's file changes a text for both, or
/// for one of them only.
#[test]
fn parameters_share_a_table_of_texts() {
    let base = r#"
        [choice_tables.shapes]
        Sine = "~"
        "Saw up" = "/|"
        [choice_labels]
        "osc[1].shape" = "shapes"
        "osc[2].shape" = "shapes"
    "#;
    let texts = |layout: &Layout| {
        [1, 2].map(|i| {
            let key = ParamKey::new("osc", i, "shape").unwrap();
            ["Sine", "Saw up"].map(|c| layout.choice_label(&key, c).unwrap_or("-").to_string())
        })
    };
    let merged = |user: &str| {
        let mut layout = Layout::from_toml(base).unwrap();
        layout.merge(Layout::from_toml(user).unwrap());
        assert_eq!(layout.check(&synth(), &[]), []);
        texts(&layout)
    };
    assert_eq!(merged(""), [["~", "/|"], ["~", "/|"]]);
    let user = "[choice_tables.shapes]\nSine = \"sin\"";
    assert_eq!(merged(user), [["sin", "/|"], ["sin", "/|"]]);
    let user = "[choice_labels.\"osc[2].shape\"]\nSine = \"sin\"";
    assert_eq!(merged(user), [["~", "/|"], ["sin", "/|"]]);
    let user = "[choice_tables.mine]\nSine = \"S\"\n[choice_labels]\n\"osc[2].shape\" = \"mine\"";
    assert_eq!(merged(user), [["~", "/|"], ["S", "-"]]);

    // Also in the view, for every instance and for the hints.
    let every = CHOICES.replacen("[choice_labels.\"osc.shape\"]", "[choice_tables.shapes]", 1)
        + "[choice_tables.hints]\nSine = \"Round\"\n";
    let mut layout = Layout::from_toml(&every).unwrap();
    layout.merge(
        Layout::from_toml(
            "[choice_labels]\n\"osc.shape\" = \"shapes\"\n[choice_hints]\n\"osc.shape\" = \"hints\"",
        )
        .unwrap(),
    );
    let params = params_of(&layout);
    let choice = |i: usize, c: usize| {
        let choice = &params[i].choices[c];
        (choice.text.as_str(), choice.hint.as_deref())
    };
    assert_eq!(
        [choice(0, 0), choice(0, 1)],
        [("~", Some("Round")), ("/|", None)]
    );
    assert_eq!(
        [choice(1, 0), choice(1, 1)],
        [("S", Some("Round")), ("/|", Some("Bright"))]
    );
}

#[test]
fn wrong_tables_of_texts_are_reported() {
    let layout = Layout::from_toml(
        r#"
        [choice_tables.shapes]
        Sine = "~"
        Square = "[]"
        [choice_tables.unused]
        Anything = "?"
        [choice_labels]
        "osc.shape" = "shapes"
        [choice_hints]
        "osc.shape" = "shape"
        "#,
    )
    .unwrap();
    assert_eq!(
        layout.check(&synth(), &[]),
        [
            LayoutIssue::UnknownTable {
                param: ParamKey::parse("osc.shape").unwrap(),
                table: "shape".into()
            },
            LayoutIssue::UnknownTableChoice {
                table: "shapes".into(),
                choice: "Square".into()
            },
        ]
    );
    let error = Layout::from_toml("[choice_labels]\n\"osc.shape\" = 3").unwrap_err();
    assert!(error.to_string().contains("choice_tables"), "{error}");
}

/// Values are found by name, those of the titles too, and stand beside a knob.
#[test]
fn a_view_shows_the_values_of_the_program() {
    let slot = |items: &str| {
        let views = "[[views]]\nname = \"Main\"\nslots = [\"s\"]";
        Layout::from_toml(&format!(
            "[[slots]]\nname = \"s\"\ntitle = \"S\"\nitems = [{items}]\n{views}"
        ))
    };
    let layout = slot(
        r#"
        { type = "SubSection", text = "A", value = "reduction" },
        { type = "Param", param = "osc[1].level", render = "KnobMedium" },
        { type = "Param", param = "osc[1].shape" },
        { type = "Value", name = "osc[1].ratio", label = "Ratio" },
        { type = "Value", name = "output", render = "Meter" },
        { type = "Separator" },
        "#,
    )
    .unwrap();
    assert_eq!(
        layout.check(&synth(), &["reduction", "osc[1].ratio", "output"]),
        []
    );
    let unknown = |name: &str| LayoutIssue::UnknownCustom {
        slot: "s".into(),
        name: name.into(),
    };
    let issues = layout.check(&synth(), &["osc[1].ratio"]);
    assert_eq!(issues, [unknown("reduction"), unknown("output")]);

    let (mut view, _) = layout.resolve("Main", &synth(), false);
    view.read(|name| (name != "output").then(|| Reading::text(name)));
    let items = view.slots().next().unwrap().items();
    let section = sections(items)[0];
    assert_eq!(section.reading, Some(&Reading::text("reduction")));
    let values: Vec<_> = items
        .iter()
        .filter_map(|i| match i {
            Item::Value(v) => Some((v.label.as_str(), v.render, v.reading.clone())),
            _ => None,
        })
        .collect();
    let ratio = Some(Reading::text("osc[1].ratio"));
    assert_eq!(
        values,
        [
            ("Ratio", ValueRenderType::Text, ratio),
            ("output", ValueRenderType::Meter, None)
        ]
    );
    let row = Cluster::Row {
        primaries: 0..1,
        side: 1..4,
    };
    let clusters = pack(section.items, 300.0, &Points);
    assert_eq!(clusters, [row, Cluster::Single(4)]);

    for (item, expected) in [
        (r#"{ type = "Value" }"#, "needs the field `name`"),
        (
            r#"{ type = "Value", name = "a", render = "KnobSmall" }"#,
            "wrong `render`",
        ),
        (
            r#"{ type = "Param", param = "osc[1].level", render = "Led" }"#,
            "wrong `render`",
        ),
        (r#"{ type = "Value", name = "a", render = "Lamp" }"#, "Lamp"),
        (
            r#"{ type = "Value", name = "a", enable = "osc[1].level" }"#,
            "has no field `enable`",
        ),
        (
            r#"{ type = "Header", text = "a", value = "b" }"#,
            "has no field `value`",
        ),
    ] {
        let error = slot(item).unwrap_err().to_string();
        assert!(error.contains(expected), "{item}: {error}");
    }
}

/// Bools with the texts of the layout or their names; levels only if every button
/// is there.
#[test]
fn a_list_of_switches_has_its_buttons() {
    let list = |fields: &str| {
        let item = format!("{{ type = \"MultiSelect\", {fields} }}");
        Layout::from_toml(&format!(
            "[[slots]]\nname = \"s\"\ntitle = \"S\"\nitems = [{item}]\n\
             [[views]]\nname = \"Main\"\nslots = [\"s\"]"
        ))
    };
    let table = table();
    let resolved = |fields: &str| {
        let (view, issues) = list(fields).unwrap().resolve("Main", &table, false);
        let item = view.slots().next().unwrap().items().first().cloned();
        let list = match item {
            Some(Item::MultiSelect(m)) => Some(m),
            None => None,
            item => panic!("{item:?}"),
        };
        (list, issues)
    };
    let texts = |m: &MultiSelectView| m.buttons.iter().map(|b| b.1.clone()).collect::<Vec<_>>();
    let on = table.name(table.find(&ParamKey::parse("seq.on").unwrap()).unwrap());

    let (m, issues) = resolved(r#"params = ["seq.on", "seq.on"], value = "mix""#);
    let m = m.unwrap();
    assert_eq!((texts(&m), issues), (vec![on.to_string(); 2], vec![]));
    assert_eq!(m.value.unwrap().name, "mix");

    let fields = r#"params = ["seq.none", "seq.on"], labels = ["A", "B"], value = "mix""#;
    let (m, issues) = resolved(fields);
    let m = m.unwrap();
    assert_eq!((texts(&m), m.value), (vec!["B".to_string()], None));
    assert!(matches!(issues[..], [LayoutIssue::UnknownParam { .. }]));

    let (m, issues) = resolved(r#"params = ["seq.tempo"]"#);
    assert_eq!(m, None);
    assert!(matches!(issues[..], [LayoutIssue::SelectNotBool { .. }]));

    let unknown = list(r#"params = ["seq.on"], value = "mix""#).unwrap();
    assert_eq!(unknown.check(&table, &["mix"]), []);
    assert_eq!(unknown.check(&table, &[]).len(), 1);
    for (fields, expected) in [
        (r#"label = "A""#, "needs the field `params`"),
        (
            r#"params = ["seq.on"], labels = ["A", "B"]"#,
            "2 `labels` for 1 `params`",
        ),
        (
            r#"params = ["seq.on"], render = "Text""#,
            "has no field `render`",
        ),
        (r#"params = ["seq on"]"#, "seq on"),
    ] {
        let error = list(fields).unwrap_err().to_string();
        assert!(error.contains(expected), "{fields}: {error}");
    }
}

/// Every place has the same choices, with the texts of the layout; without one of
/// them there is no list.
#[test]
fn an_ordered_list_has_all_its_places() {
    let list = |fields: &str| {
        let item = format!("{{ type = \"OrderedSelect\", {fields} }}");
        Layout::from_toml(&format!(
            "[[slots]]\nname = \"s\"\ntitle = \"S\"\nitems = [{item}]\n\
             [[views]]\nname = \"Main\"\nslots = [\"s\"]\n\
             [choice_labels.\"osc.shape\"]\n\"Saw up\" = \"/|\""
        ))
    };
    let table = synth();
    let resolved = |fields: &str| {
        let (view, issues) = list(fields).unwrap().resolve("Main", &table, false);
        let item = view.slots().next().unwrap().items().first().cloned();
        (item, issues)
    };
    let fields = r#"params = ["osc[1].shape", "osc[2].shape"], value = "mix""#;
    let (item, issues) = resolved(fields);
    assert_eq!(issues, []);
    let Some(Item::OrderedSelect(o)) = item else {
        panic!("{item:?}");
    };
    assert_eq!((o.params.len(), o.value.unwrap().name), (2, "mix".into()));
    assert!(o.choices.iter().map(|c| c.text.as_str()).eq(["Sine", "/|"]));
    assert_eq!(list(fields).unwrap().check(&table, &["mix"]), []);
    assert_eq!(list(fields).unwrap().check(&table, &[]).len(), 1);

    let (item, issues) = resolved(r#"params = ["osc[1].shape", "osc[9].shape"]"#);
    assert_eq!(item, None);
    assert!(matches!(issues[..], [LayoutIssue::UnknownParam { .. }]));
    for (fields, expected) in [
        (r#"label = "A""#, "needs the field `params`"),
        (
            r#"params = ["osc[1].shape"], labels = ["A"]"#,
            "has no field `labels`",
        ),
    ] {
        let error = list(fields).unwrap_err().to_string();
        assert!(error.contains(expected), "{fields}: {error}");
    }
}

/// Every part where the layout says; one that does not suit is left out.
#[test]
fn a_pitch_has_its_parts() {
    let pitch = |fields: &str| {
        let item = format!("{{ type = \"Pitch\", {fields} }}");
        Layout::from_toml(&format!(
            "[[slots]]\nname = \"s\"\ntitle = \"S\"\nitems = [{item}]\n\
             [[views]]\nname = \"Main\"\nslots = [\"s\"]"
        ))
    };
    let table = synth();
    let resolved = |fields: &str| {
        let (mut view, issues) = pitch(fields).unwrap().resolve("Main", &table, false);
        (view.pitches_mut().next().cloned(), issues)
    };
    let (p, issues) = resolved(
        r#"label = "P", note = "osc[1].shape", octave = "osc[2].level", cents = "osc[2].level""#,
    );
    let mut p = p.unwrap();
    assert_eq!(issues, []);
    assert_eq!((p.parts_mut().count(), p.label.as_str()), (3, "P"));
    assert_eq!(p.note.as_ref().unwrap().choices.len(), 2);

    // A parameter of its own: the interval beside the name.
    let field = p.note_field(&table).unwrap();
    let texts: Vec<_> = field.choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        (texts, field.current),
        (vec!["Sine +0", "Saw up +1"], Some(0))
    );
    assert_eq!(field.choices[1].normalized, 1.0);
    // A float says nothing without its scale: 48 to 72, in the middle 60.
    assert_eq!(p.octave_field(&table), None);
    for part in p.parts_mut() {
        part.scale = Some(PitchScale {
            first: 48.0,
            span: 24.0,
        });
    }
    let field = p.octave_field(&table).unwrap();
    let texts: Vec<_> = field.choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!((texts, field.current), (vec!["3", "4", "5"], Some(1)));
    assert_eq!(p.cents_text(&table).as_deref(), Some("+0 c"));

    let (p, issues) = resolved(r#"note = "osc[9].shape", cents = "osc[1].shape""#);
    assert_eq!(p, None);
    assert!(matches!(
        issues[..],
        [
            LayoutIssue::UnknownParam { .. },
            LayoutIssue::UnfitPitch { .. }
        ]
    ));
    for (fields, expected) in [
        (
            r#"label = "A""#,
            "needs one of `note`, `octave` and `cents`",
        ),
        (
            r#"note = "osc[1].shape", render = "KnobSmall""#,
            "wrong `render`",
        ),
        (
            r#"note = "osc[1].shape", param = "osc[1].shape""#,
            "has no field `param`",
        ),
    ] {
        let error = pitch(fields).unwrap_err().to_string();
        assert!(error.contains(expected), "{fields}: {error}");
    }
}
