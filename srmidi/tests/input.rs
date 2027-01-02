// srmidi - MIDI controllers for the parameters of a plugin
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The controllers against parameters that, as in a real program, get a value
//! some frames after it is written.

use std::cell::RefCell;

use srmidi::{CcInput, CcMap, CcMapError, CcMessage};
use srparams::{ParamKey, ParamKind, ParamReader, ParamRef, ParamTable, ParamWriter};

/// `a.level` and `a.other` are continuous, `a.list` has 5 values, `a.on` is a
/// bool.
const IDS: [(&str, ParamKind, Option<usize>); 4] = [
    ("a.level", ParamKind::Float, None),
    ("a.other", ParamKind::Float, None),
    ("a.list", ParamKind::Enum, Some(4)),
    ("a.on", ParamKind::Bool, Some(1)),
];

struct Params {
    table: ParamTable<usize>,
    values: RefCell<[f32; 4]>,
    /// Written, not applied yet.
    queue: RefCell<Vec<(usize, f32)>>,
    written: RefCell<Vec<f32>>,
    open: RefCell<Option<ParamRef>>,
}

impl Params {
    fn new() -> Self {
        let ids = IDS
            .iter()
            .enumerate()
            .map(|(i, (id, ..))| (id.to_string(), i));
        Self {
            table: ParamTable::from_entries(ids).unwrap(),
            values: RefCell::new([0.5, 0.5, 0.5, 0.0]),
            queue: RefCell::default(),
            written: RefCell::default(),
            open: RefCell::default(),
        }
    }

    /// The audio thread runs.
    fn apply(&self) {
        for (i, value) in self.queue.borrow_mut().drain(..) {
            self.values.borrow_mut()[i] = value;
        }
    }

    fn index(&self, p: ParamRef) -> usize {
        *self.table.handle(p)
    }
}

impl ParamReader for Params {
    fn find(&self, key: &ParamKey) -> Option<ParamRef> {
        self.table.get(key)
    }
    fn kind(&self, p: ParamRef) -> ParamKind {
        IDS[self.index(p)].1
    }
    fn normalized(&self, p: ParamRef) -> f32 {
        self.values.borrow()[self.index(p)]
    }
    fn default_normalized(&self, _: ParamRef) -> f32 {
        0.5
    }
    fn step_count(&self, p: ParamRef) -> Option<usize> {
        IDS[self.index(p)].2
    }
    fn step_from(&self, _: ParamRef, from: f32, _: bool, _: bool) -> f32 {
        from
    }
    fn text(&self, p: ParamRef) -> String {
        self.normalized(p).to_string()
    }
    fn text_of(&self, _: ParamRef, value: f32) -> String {
        value.to_string()
    }
    fn name(&self, p: ParamRef) -> &str {
        IDS[self.index(p)].0
    }
    fn is_hidden(&self, _: ParamRef) -> bool {
        false
    }
}

impl ParamWriter for Params {
    fn begin(&self, p: ParamRef) {
        assert!(self.open.replace(Some(p)).is_none());
    }
    fn set_normalized(&self, p: ParamRef, value: f32) {
        assert_eq!(*self.open.borrow(), Some(p));
        self.queue.borrow_mut().push((self.index(p), value));
        self.written.borrow_mut().push(value);
    }
    fn end(&self, p: ParamRef) {
        assert_eq!(self.open.replace(None), Some(p));
    }
}

fn bind(params: &Params, toml: &str) -> CcInput {
    let (input, unknown) = CcMap::from_toml(toml).unwrap().bind(params);
    assert_eq!(unknown, Vec::<String>::new());
    input
}

fn message(cc: u8, value: u8) -> CcMessage<'static> {
    CcMessage {
        device: None,
        channel: 1,
        cc,
        value,
    }
}

const FOUR: &str = r#"
    [[cc]]
    cc = 70
    param = "a.level"
    [[cc]]
    cc = 71
    param = "a.other"
    [[cc]]
    cc = 72
    param = "a.list"
    [[cc]]
    cc = 73
    param = "a.on"
"#;

#[test]
fn a_knob_takes_over_where_the_value_is() {
    let params = Params::new();
    let mut input = bind(&params, FOUR);
    let mut turn = |value: u8| {
        let written = input.frame(&params, [message(70, value)]);
        params.apply();
        written
    };
    // From the bottom: nothing until the value, 0.5, is near.
    for value in [0, 20, 40, 58] {
        assert!(!turn(value), "{value}");
    }
    assert!(turn(61));
    assert!(turn(100));
    assert!(turn(0));
    assert_eq!(params.values.borrow()[0], 0.0);

    // The mouse moves it: the knob has to find it again.
    params.values.borrow_mut()[0] = 0.8;
    assert!(!turn(10));
    assert!(!turn(60));
    // A fast turn passes over the value without being near it.
    assert!(turn(127));
    assert_eq!(params.values.borrow()[0], 1.0);
}

/// The value read is late by some frames: the knob must not lose its hold, and
/// the mouse must still take it away afterwards.
#[test]
fn a_fast_turn_is_not_lost_while_the_values_are_on_their_way() {
    let params = Params::new();
    let mut input = bind(&params, FOUR);
    for value in (64..=127).step_by(7).chain((0..=120).rev().step_by(9)) {
        assert!(input.frame(&params, [message(70, value)]), "{value}");
    }
    let last = *params.written.borrow().last().unwrap();
    params.apply();
    assert_eq!(params.values.borrow()[0], last);

    // A frame without messages sees that it arrived.
    assert!(!input.frame(&params, []));
    params.values.borrow_mut()[0] = 0.5;
    assert!(!input.frame(&params, [message(70, 0)]));
}

#[test]
fn a_frame_writes_the_last_value_only() {
    let params = Params::new();
    let mut input = bind(&params, FOUR);
    let many = (60..=90).map(|v| message(70, v));
    assert!(input.frame(&params, many.chain([message(71, 64), message(71, 0)])));
    assert_eq!(*params.written.borrow(), [90.0 / 127.0, 0.0]);
    // The same position again: nothing to write.
    params.apply();
    assert!(!input.frame(&params, [message(70, 90)]));
}

#[test]
fn lists_and_buttons() {
    let params = Params::new();
    let mut input = bind(&params, FOUR);
    // A button is followed at once, wherever the value is.
    for (value, on) in [(127, 1.0), (0, 0.0), (127, 1.0)] {
        assert!(input.frame(&params, [message(73, value)]));
        params.apply();
        assert_eq!(params.values.borrow()[3], on);
    }
    // A list of 5 gets its exact values, once each.
    params.written.borrow_mut().clear();
    for value in 64..=127 {
        input.frame(&params, [message(72, value)]);
        params.apply();
    }
    assert_eq!(*params.written.borrow(), [0.75, 1.0]);
}

/// With the Shift a knob moves by a tenth, wherever the value is; without it
/// again, it has to reach the value.
#[test]
fn the_shift_is_for_fine_changes() {
    let params = Params::new();
    let shift = "[shift]\nchannel = 10\ncc = 19\n";
    let mut input = bind(&params, &format!("{shift}{FOUR}"));
    let pad = |value| CcMessage {
        channel: 10,
        ..message(19, value)
    };
    let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-5, "{a} {b}");
    let value = || params.values.borrow()[0];

    // The first position only tells where the knob is.
    assert!(!input.frame(&params, [pad(127), message(70, 10)]));
    assert!(input.frame(&params, [message(70, 11)]));
    params.apply();
    near(value(), 0.5 + 0.1 / 127.0);
    // Several turns, before the values arrive: none is lost.
    for position in 12..=31 {
        assert!(input.frame(&params, [message(70, position)]));
    }
    params.apply();
    near(value(), 0.5 + 2.1 / 127.0);

    // Released: the knob is far from the value.
    assert!(!input.frame(&params, [pad(0), message(70, 32)]));
    assert!(!input.frame(&params, [message(70, 50)]));
    assert!(input.frame(&params, [message(70, 66)]));
    params.apply();
    near(value(), 66.0 / 127.0);

    // The same number on another channel is not the Shift; a list goes on as
    // without it.
    assert!(!input.frame(&params, [message(19, 127)]));
    assert!(input.frame(&params, [message(70, 70)]));
    params.apply();
    near(value(), 70.0 / 127.0);
    assert!(!input.frame(&params, [pad(127), message(72, 64)]));
    assert!(input.frame(&params, [message(72, 127)]));
    params.apply();
    assert_eq!(params.values.borrow()[2], 1.0);
}

#[test]
fn the_most_precise_binding_wins() {
    let params = Params::new();
    let toml = r#"
        [[cc]]
        cc = 73
        param = "a.level"
        [[cc]]
        device = "LPD8 mk2"
        cc = 73
        param = "a.on"
    "#;
    let on = |device: Option<&str>| {
        params.values.borrow_mut()[3] = 0.0;
        let mut input = bind(&params, toml);
        let message = CcMessage {
            device,
            ..message(73, 127)
        };
        input.frame(&params, [message]);
        params.apply();
        params.values.borrow()[3] == 1.0
    };
    assert!(on(Some("LPD8 mk2")));
    assert!(!on(Some("P-115")));
    // The source does not know the device: it does not count.
    assert!(on(None));

    let one = "[[cc]]\nchannel = 10\ncc = 73\nparam = \"a.on\"";
    let mut input = bind(&params, one);
    params.values.borrow_mut()[3] = 0.0;
    assert!(!input.frame(&params, [message(73, 127)]));
    let tenth = CcMessage {
        channel: 10,
        ..message(73, 127)
    };
    assert!(input.frame(&params, [tenth]));
}

#[test]
fn wrong_files_are_refused() {
    let error = |toml: &str| CcMap::from_toml(toml).unwrap_err();
    let cc = |rest: &str| format!("[[cc]]\nparam = \"a.on\"\n{rest}\n");
    assert!(matches!(error("[[cc"), CcMapError::Toml(_)));
    assert!(matches!(
        error(&cc("cc = 1\nchanel = 1")),
        CcMapError::Toml(_)
    ));
    assert!(matches!(error(&cc("")), CcMapError::Toml(_)));
    for channel in [0, 17] {
        let e = error(&cc(&format!("cc = 1\nchannel = {channel}")));
        assert!(matches!(e, CcMapError::Channel { .. }), "{e}");
    }
    assert!(matches!(error(&cc("cc = 128")), CcMapError::Cc { .. }));
    let twice = cc("cc = 1").repeat(2);
    assert!(matches!(error(&twice), CcMapError::Twice { .. }));

    let same = error(&format!("[shift]\ncc = 1\n{}", cc("cc = 1")));
    assert!(matches!(same, CcMapError::Twice { .. }));
    let channel = error("[shift]\ncc = 1\nchannel = 0");
    assert!(matches!(channel, CcMapError::Channel { .. }));
    assert!(matches!(error("[shift]\ncc = 128"), CcMapError::Cc { .. }));

    assert_eq!(CcMap::from_toml("").unwrap(), CcMap::default());
    let map = CcMap::from_toml("[[cc]]\ncc = 1\nparam = \"a.none\"").unwrap();
    let (input, unknown) = map.bind(&Params::new());
    assert!(input.is_empty());
    assert_eq!(unknown, ["a.none"]);
}
