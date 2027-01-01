// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A view in a terminal: what is on the screen, character by character, and what
//! the keys do. Needs the feature `tui`.

use std::sync::Arc;

use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use srparams::SrParams;
use srparams::nice::{NiceParam, NiceParamTable};
use srui::tui::style::TuiStyle;
use srui::tui::view::{CustomItems, render_view, slot_rects};
use srui::ui::edit::{Edit, edit};
use srui::ui::focus::Focus;
use srui::ui::layout::Layout;
use srui::ui::pitch::PitchScale;
use srui::ui::value::{Level, Reading, ValueStatus};
use srui::ui::view::View;
use srui_testkit::Recorder;

#[derive(Enum, Debug, PartialEq, Clone, Copy)]
pub enum Shape {
    Sine,
    Saw,
    Square,
}

#[derive(SrParams)]
pub struct Voice {
    pub level: FloatParam,
    pub on: BoolParam,
    pub shape: EnumParam<Shape>,
    pub steps: IntParam,
}

#[derive(SrParams)]
#[srparams(root)]
pub struct Root {
    pub voice: Voice,
}

fn root() -> Arc<Root> {
    let unit = FloatRange::Linear { min: 0.0, max: 1.0 };
    Arc::new(Root {
        voice: Voice {
            level: FloatParam::new("Level", 0.314_893_6, unit),
            on: BoolParam::new("On", false),
            shape: EnumParam::new("Shape", Shape::Saw),
            steps: IntParam::new("Steps", 3, IntRange::Linear { min: 0, max: 9 }),
        },
    })
}

/// Writes the name and the width it was given.
struct Named;

impl CustomItems for Named {
    fn height(&self, _name: &str, _width: u16) -> u16 {
        2
    }

    fn draw(&mut self, name: &str, area: Rect, buf: &mut Buffer) {
        let text = format!("<{name} {}x{}>", area.width, area.height);
        buf.set_stringn(area.x, area.y, text, area.width as usize, Color::Red);
    }
}

fn draw(table: &NiceParamTable, view: &View, focus: &Focus, width: u16, height: u16) -> Buffer {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    let style = TuiStyle::default();
    render_view(&mut buf, area, view, table, focus, &style, &mut Named);
    buf
}

fn lines(buf: &Buffer) -> Vec<String> {
    let line = |y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
    (0..buf.area.height).map(line).collect()
}

fn view_of(table: &NiceParamTable, toml: &str) -> View {
    let layout = Layout::from_toml(toml).unwrap();
    let (view, issues) = layout.resolve("Main", table, false);
    assert_eq!(issues, []);
    view
}

#[test]
fn every_widget_is_drawn() {
    let table = NiceParamTable::new(root()).unwrap();
    let view = view_of(
        &table,
        r#"
        [[slots]]
        name = "rows"
        title = "Rows"
        items = [
            { type = "Param", param = "voice.level", label = "A long label" },
            { type = "Param", param = "voice.level", render = "SliderHorizontal", enable = "voice.on" },
            { type = "Param", param = "voice.on", render = "DoubleSwitch" },
            { type = "Param", param = "voice.on", render = "SingleSwitch" },
            { type = "Param", param = "voice.shape", render = "Segmented" },
            { type = "Separator" },
            { type = "Header", text = "More" },
            { type = "Custom", name = "mine" },
        ]
        [[slots]]
        name = "cells"
        title = "Cells"
        items = [
            { type = "SubSection", text = "Knobs", width_units = 2 },
            { type = "Param", param = "voice.level", render = "KnobSmall", enable = "voice.on" },
            { type = "Param", param = "voice.level", render = "KnobSmall" },
            { type = "SubSection", text = "Bar", beside = true },
            { type = "Param", param = "voice.level", render = "SliderVertical" },
        ]
        [[views]]
        name = "Main"
        slots = ["rows", "cells"]
        "#,
    );
    let buf = draw(&table, &view, &Focus::new(&view), 73, 11);
    let expected = [
        r"┌Rows [ A long label: 0.315 ]───────┬Cells──────────────────────────────┐",
        r"│ A long …: 0.315                   │── Knobs ────────────── ── Bar ────│",
        r"│ □ Level : [━━━┃────────] 0.315    │   Level      Level        Level   │",
        r"│ On      : Off [■  ] On            │   \────╮     \────╮         ░░    │",
        r"│ On      : [□]                     │   │  □ │     │  · │         ░░    │",
        r"│ Shape   : Sine Saw Square         │   ╰────╯     ╰────╯         ▄▄    │",
        r"│───────────────────────────────────│   0.315      0.315          ██    │",
        r"│────────────── More ───────────────│                           0.315   │",
        r"│ <mine 34x2>                       │                                   │",
        r"│                                   │                                   │",
        r"└───────────────────────────────────┴───────────────────────────────────┘",
    ];
    let got = lines(&buf);
    assert_eq!(got, expected, "\n{}\n", got.join("\n"));

    // The focus: yellow border, label on blue, the others as they are.
    assert_eq!(buf[(0, 5)].fg, Color::Yellow);
    assert_eq!(buf[(72, 5)].fg, Color::White);
    assert_eq!(buf[(2, 1)].bg, Color::Blue);
    assert_eq!(buf[(2, 2)].bg, Color::Reset);
}

#[test]
fn a_slot_too_short_follows_the_focus() {
    let table = NiceParamTable::new(root()).unwrap();
    let params: String = (0..20)
        .map(|i| format!(r#"{{ type = "Param", param = "voice.level", label = "P{i}" }},"#))
        .collect();
    let toml = |wrap: bool| {
        format!(
            "[[slots]]\nname = \"s\"\ntitle = \"S\"\nenable_wrap = {wrap}\nitems = [{params}]\n\
             [[views]]\nname = \"Main\"\nslots = [\"s\"]"
        )
    };
    let shown = |view: &View, width: u16| -> Vec<Vec<usize>> {
        let mut focus = Focus::new(view);
        let mut all = Vec::new();
        for _ in 0..20 {
            let screen = lines(&draw(&table, view, &focus, width, 7)).join("\n");
            let is_shown = |i: &usize| screen.contains(&format!(" P{i} "));
            all.push((0..20).filter(is_shown).collect());
            focus.next_item();
        }
        all
    };
    for (view, rows) in [
        (view_of(&table, &toml(false)), 5),
        (view_of(&table, &toml(true)), 10),
    ] {
        for (i, shown) in shown(&view, 40).iter().enumerate() {
            assert!(shown.contains(&i), "{i}: {shown:?}");
            assert_eq!(shown.len(), rows, "{i}: {shown:?}");
        }
    }
    // Too narrow for two columns.
    assert_eq!(shown(&view_of(&table, &toml(true)), 30)[0].len(), 5);
}

#[test]
fn slots_share_their_borders_in_any_size() {
    let table = NiceParamTable::new(root()).unwrap();
    let slots: String = ["a", "b", "c", "d"]
        .iter()
        .map(|n| format!("[[slots]]\nname = \"{n}\"\ntitle = \"{n}\"\nitems = []\n"))
        .collect();
    let views = "[[views]]\nname = \"Main\"\nslots = [[\"a\", \"b\", \"c\"], [\"d\"]]";
    let view = view_of(&table, &format!("{slots}{views}"));
    let focus = Focus::new(&view);
    for width in 0..90 {
        for height in 0..30 {
            // Never outside the screen, never a panic.
            draw(&table, &view, &focus, width, height);
            let area = Rect::new(3, 2, width, height);
            let rects = slot_rects(&view, area);
            assert_eq!(rects.len(), 4);
            if area.is_empty() {
                continue;
            }
            assert!(rects.iter().all(|r| area.union(*r) == area), "{rects:?}");
            assert_eq!(rects[0].right() - 1, rects[1].x);
            assert_eq!(rects[1].right() - 1, rects[2].x);
            assert_eq!(rects[2].right(), area.right());
            assert_eq!(rects[0].bottom() - 1, rects[3].y);
            assert_eq!(rects[3].bottom(), area.bottom());
        }
    }
}

#[test]
fn keys_write_inside_a_gesture() {
    let params = root();
    let table = NiceParamTable::new(params.clone()).unwrap();
    let view = view_of(
        &table,
        r#"
        [[slots]]
        name = "s"
        title = "S"
        items = [
            { type = "Param", param = "voice.level", enable = "voice.on" },
            { type = "Param", param = "voice.shape" },
            { type = "Param", param = "voice.steps" },
        ]
        [[views]]
        name = "Main"
        slots = ["s"]
        "#,
    );
    let recorder = Arc::new(Recorder::default());
    let gui = GuiContext::new(recorder.clone());
    let setter = gui.param_setter();
    let access = table.access(&setter);
    let mut focus = Focus::new(&view);
    let press = |focus: &Focus, e| edit(&access, focus.current().unwrap(), e);
    let voice = &params.voice;

    let start = voice.level.value();
    press(&focus, Edit::Up { fine: true });
    let fine = voice.level.value() - start;
    press(&focus, Edit::Up { fine: false });
    assert!(fine > 0.0 && voice.level.value() - start > 3.0 * fine);
    press(&focus, Edit::Reset);
    assert_eq!(voice.level.value(), start);
    // Already there: nothing to write.
    let calls = recorder.calls().len();
    press(&focus, Edit::Reset);
    assert_eq!(recorder.calls().len(), calls);
    // A number has no choices: its enable parameter has.
    press(&focus, Edit::Toggle);
    assert!(voice.on.value());

    focus.next_item();
    press(&focus, Edit::Toggle);
    assert_eq!(voice.shape.value(), Shape::Square);
    press(&focus, Edit::Toggle);
    assert_eq!(voice.shape.value(), Shape::Sine);

    focus.next_item();
    press(&focus, Edit::Down { fine: false });
    assert_eq!(voice.steps.value(), 2);
    let calls = recorder.calls().len();
    press(&focus, Edit::Toggle);
    assert_eq!(recorder.calls().len(), calls);
    assert!(recorder.violations().is_empty());
}

#[test]
fn the_choices_have_the_texts_of_the_layout() {
    let table = NiceParamTable::new(root()).unwrap();
    let view = view_of(
        &table,
        r#"
        [choice_labels."voice.shape"]
        Saw = "/|"
        [choice_labels."voice.on"]
        On = "Go"
        [[slots]]
        name = "a"
        title = "A"
        items = [
            { type = "Param", param = "voice.shape", render = "Segmented" },
            { type = "Param", param = "voice.shape", label = "Text" },
            { type = "Param", param = "voice.on", render = "DoubleSwitch" },
        ]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    );
    let screen = lines(&draw(&table, &view, &Focus::new(&view), 50, 8)).join("\n");
    assert!(screen.contains("Sine /| Square"), "{screen}");
    // Also in the title, for the parameter in focus.
    assert_eq!(screen.matches("/|").count(), 3, "{screen}");
    assert!(screen.contains("Off [■  ] Go"), "{screen}");
}

/// The text that the project writes for a value, in the row and in the title.
#[test]
fn a_value_has_the_text_of_the_project() {
    let table = NiceParamTable::new(root()).unwrap();
    let mut view = view_of(
        &table,
        r#"
        [[slots]]
        name = "a"
        title = "A"
        items = [{ type = "Param", param = "voice.level", render = "SliderHorizontal" }]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    );
    for p in view.params_mut() {
        p.value_text = Some("La4".to_string());
    }
    let screen = lines(&draw(&table, &view, &Focus::new(&view), 50, 8)).join("\n");
    assert_eq!(screen.matches("La4").count(), 2, "{screen}");
}

#[test]
fn hidden_choices_are_not_among_the_segments() {
    let table = NiceParamTable::new(root()).unwrap();
    let mut view = view_of(
        &table,
        r#"
        [[slots]]
        name = "a"
        title = "A"
        items = [{ type = "Param", param = "voice.shape", render = "Segmented" }]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    );
    let screen = |view: &View| lines(&draw(&table, view, &Focus::new(view), 50, 8)).join("\n");
    assert!(screen(&view).contains("Sine Saw Square"));
    for p in view.params_mut() {
        p.hidden_choices = vec![0];
    }
    let screen = screen(&view);
    assert!(
        screen.contains("Saw Square") && !screen.contains("Sine"),
        "{screen}"
    );
}

/// Text, light and bars with their colors; the keys do not stop on them.
#[test]
fn the_values_of_the_program_are_drawn() {
    let table = NiceParamTable::new(root()).unwrap();
    let mut view = view_of(
        &table,
        r#"
        [[slots]]
        name = "a"
        title = "A"
        items = [
            { type = "SubSection", text = "Mixer", value = "led" },
            { type = "Param", param = "voice.level", render = "KnobMedium" },
            { type = "Value", name = "ratio", label = "Ratio" },
            { type = "Value", name = "led", label = "Led", render = "Led" },
            { type = "BreakFlow" },
            { type = "Value", name = "out", label = "Out", render = "Meter" },
            { type = "Value", name = "none", label = "None" },
        ]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    );
    view.read(|name| {
        let level = |level, status| Level {
            level,
            peak: Some(1.0),
            status,
        };
        match name {
            "ratio" => Some(Reading::text("1.5")),
            "led" => Some(Reading {
                status: Some(ValueStatus::Warning),
                ..Reading::default()
            }),
            "out" => Some(Reading {
                levels: vec![
                    level(0.5, ValueStatus::Normal),
                    level(0.0, ValueStatus::Critical),
                ],
                ..Reading::default()
            }),
            _ => None,
        }
    });
    let focus = Focus::new(&view);
    let mut next = focus.clone();
    next.next_item();
    assert_eq!(next, focus);

    let buf = draw(&table, &view, &focus, 32, 14);
    let screen = lines(&buf);
    let all = screen.join("\n");
    assert!(all.contains("Ratio: 1.5"), "{all}");
    assert!(all.contains("Led  : ●"), "{all}");
    assert!(all.contains("Out     : ━━━━━───┃ ────────┃│"), "{all}");
    assert!(all.contains("None    : "), "{all}");
    let title = screen.iter().position(|l| l.contains("Mixer")).unwrap() as u16;
    let led = screen[title as usize]
        .chars()
        .position(|c| c == '●')
        .unwrap() as u16;
    assert_eq!(led, 29, "{all}");
    assert_eq!(buf[(led, title)].fg, Color::Yellow);
}

/// On is highlighted, and what is heard for a half or more has its color.
#[test]
fn a_list_of_switches_shows_what_is_on() {
    let table = NiceParamTable::new(root()).unwrap();
    let on = &table.param(table.get_id("voice.on").unwrap());
    let gui = GuiContext::new(Arc::new(Recorder::default()));
    let mut view = view_of(
        &table,
        r#"
        [[slots]]
        name = "a"
        title = "A"
        items = [{ type = "MultiSelect", label = "Mix", value = "mix", params = ["voice.on", "voice.on"], labels = ["LP", "HP"] }]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    );
    view.read(|_| {
        let level = |level| Level {
            level,
            ..Level::default()
        };
        Some(Reading {
            levels: vec![level(0.9), level(0.1)],
            ..Reading::default()
        })
    });
    let style = TuiStyle::default();
    let colors = || {
        let buf = draw(&table, &view, &Focus::new(&view), 40, 4);
        let line = lines(&buf)[1].clone();
        let at = |s: &str| line[..line.find(s).unwrap()].chars().count() as u16;
        assert!(line.contains("Mix     : LP HP"), "{line}");
        [at("LP"), at("HP")].map(|x| buf[(x, 1)].fg)
    };
    let fg = |s: ratatui::style::Style| s.fg.unwrap();
    assert_eq!(colors(), [fg(style.inactive); 2]);
    if let NiceParam::Bool(on) = on {
        let setter = gui.param_setter();
        setter.begin_set_parameter(*on);
        setter.set_parameter(*on, true);
        setter.end_set_parameter(*on);
    }
    assert_eq!(colors(), [fg(style.indicator), fg(style.value)]);
}

/// Those that are on in their order, then the others: here the first choice,
/// Sine, stands for an empty place.
#[test]
fn an_ordered_list_shows_its_order() {
    let table = NiceParamTable::new(root()).unwrap();
    let view = view_of(
        &table,
        r#"
        [[slots]]
        name = "a"
        title = "A"
        items = [{ type = "OrderedSelect", label = "Mix", params = ["voice.shape", "voice.shape"] }]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    );
    let style = TuiStyle::default();
    let buf = draw(&table, &view, &Focus::new(&view), 40, 4);
    let line = lines(&buf)[1].clone();
    assert!(line.contains("Mix     : Saw Square"), "{line}");
    let at = |s: &str| line[..line.find(s).unwrap()].chars().count() as u16;
    assert_eq!(Some(buf[(at("Saw"), 1)].fg), style.value.fg);
    assert_eq!(Some(buf[(at("Square"), 1)].fg), style.inactive.fg);
}

#[test]
fn a_pitch_is_written_on_a_row() {
    let table = NiceParamTable::new(root()).unwrap();
    let mut view = view_of(
        &table,
        r#"
        [[slots]]
        name = "a"
        title = "A"
        items = [{ type = "Pitch", label = "Note", note = "voice.level", octave = "voice.level", cents = "voice.level" }]
        [[views]]
        name = "Main"
        slots = ["a"]
        "#,
    );
    let row = |view: &View| lines(&draw(&table, view, &Focus::new(view), 40, 4))[1].clone();
    // The program has not said that the parameter is a pitch.
    assert!(!row(&view).contains('#'), "{}", row(&view));
    let scale = PitchScale {
        first: 0.0,
        span: 127.0,
    };
    for part in view.pitches_mut().flat_map(|p| p.parts_mut()) {
        part.scale = Some(scale);
    }
    // 0.3148936 * 127 = 39.99.
    assert!(row(&view).contains("Note    : E 2 -1 c"), "{}", row(&view));
}
