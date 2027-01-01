// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A view of the [`Layout`] tied to the parameters of a plugin, ready to be
//! drawn (srsynth `ui_layout_adapter.rs` and `ViewManager`).
//!
//! [`Layout::resolve`] finds the parameters once, when the view opens; the
//! renderers then follow the [`View`] at every frame. A view holds handles, not
//! values: the parameter is the only place where its value is (srsynth copies
//! the values and refreshes them).
//!
//! What a layout asks for and the plugin does not have is left out, never a
//! panic, and is returned as a [`LayoutIssue`] to log. [`Layout::check`] gives
//! those of the whole layout: a test of the project asserts that its own
//! layout has none.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use srparams::{ParamKey, ParamKind, ParamReader, ParamRef};

use super::layout::{
    ItemDef, Layout, MultiSelectDef, OrderedSelectDef, ParamDef, PitchDef, SlotDef, ViewDef,
};
use super::pitch::{NOTE_NAMES, PitchScale};
use super::value::{Reading, ValueRenderType};
use super::{ParamRenderType, RenderableLabelMode, ThemeRole};

/// A view ready to be drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    pub name: String,
    /// Top row first; no row is empty.
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// Height relative to the other rows, positive.
    pub weight: f32,
    /// Left to right.
    pub slots: Vec<Slot>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    pub name: String,
    pub title: String,
    pub width_units: f32,
    pub enable_wrap: bool,
    pub content: SlotContent,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SlotContent {
    Items(Vec<Item>),
    /// Drawn by the project, which knows it by this name.
    Custom(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Param(ParamView),
    Value(ValueView),
    MultiSelect(MultiSelectView),
    OrderedSelect(OrderedSelectView),
    Pitch(PitchView),
    SubSection(SubSection),
    Header(String),
    Separator,
    EmptyLine,
    BreakFlow,
    /// Drawn by the project, which knows it by this name.
    Custom(String),
}

/// Where a section of a slot starts.
#[derive(Debug, Clone, PartialEq)]
pub struct SubSection {
    pub title: String,
    /// At the right of the section before it, not below.
    pub beside: bool,
    /// Width relative to the sections beside it.
    pub width_units: f32,
    /// Shown as a light at the right of the title.
    pub value: Option<NamedValue>,
}

/// A value shown by something else: the title of a section, the buttons of a
/// [`MultiSelectView`], of an [`OrderedSelectView`].
#[derive(Debug, Clone, PartialEq)]
pub struct NamedValue {
    /// The program knows it by this name.
    pub name: String,
    /// See [`View::read`].
    pub reading: Option<Reading>,
}

/// Bools as adjacent buttons.
#[derive(Debug, Clone, PartialEq)]
pub struct MultiSelectView {
    /// Each with the text of its button; not empty.
    pub buttons: Vec<(ParamRef, String)>,
    pub label: String,
    pub label_mode: RenderableLabelMode,
    /// How much each one is heard: [`Reading::levels`], as many as the buttons.
    pub value: Option<NamedValue>,
}

/// Choices in order as adjacent buttons: see [`Order`](super::order::Order).
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedSelectView {
    /// One for each place, all with the same choices; not empty.
    pub params: Vec<ParamRef>,
    /// Those of the first parameter, by index. The first means an empty place and
    /// is not shown.
    pub choices: Vec<ChoiceView>,
    pub label: String,
    pub label_mode: RenderableLabelMode,
    /// How much each choice is heard: [`Reading::levels`], from the one after the
    /// empty place, wherever it is in the order.
    pub value: Option<NamedValue>,
}

/// A frequency as note, octave and cents: see [`pitch`](super::pitch).
#[derive(Debug, Clone, PartialEq)]
pub struct PitchView {
    pub note: Option<PitchPart>,
    pub octave: Option<PitchPart>,
    pub cents: Option<PitchPart>,
    /// How note and octave are drawn: `Text`, menus, or `Segmented`.
    pub render: ParamRenderType,
    pub label: String,
    pub label_mode: RenderableLabelMode,
    /// The 12 notes from C, for those that are in a continuous parameter: a
    /// parameter with choices has its own texts. Never from the layout: a project
    /// that wants others writes them before drawing.
    pub names: Arc<[String; 12]>,
    /// Grey: the parameters are not those of this place. Written by the project.
    pub dimmed: bool,
}

/// Where a part of a [`PitchView`] is.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchPart {
    /// An enum with a choice for each note or octave; a float that holds the whole
    /// pitch; for the cents, also a float in cents.
    pub param: ParamRef,
    /// The pitches of a float that holds the whole of it. Only the project knows
    /// it, and writes it before drawing ([`View::pitches_mut`]): without it a note
    /// or an octave in a float is empty.
    pub scale: Option<PitchScale>,
    /// Of an enum, by index.
    pub choices: Vec<ChoiceView>,
}

impl OrderedSelectView {
    /// The choice of each parameter.
    pub fn places(&self, params: &impl ParamReader) -> Vec<usize> {
        let steps = self.choices.len().saturating_sub(1) as f32;
        let place = |p: &ParamRef| (params.normalized(*p) * steps).round() as usize;
        self.params.iter().map(place).collect()
    }
}

/// Which part of a [`PitchView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitchPartKind {
    Note,
    Octave,
    Cents,
}

impl PitchView {
    /// The parts that there are, in the order they are drawn.
    pub fn parts(&self) -> impl Iterator<Item = (PitchPartKind, &PitchPart)> {
        let parts = [
            (PitchPartKind::Note, &self.note),
            (PitchPartKind::Octave, &self.octave),
            (PitchPartKind::Cents, &self.cents),
        ];
        parts
            .into_iter()
            .filter_map(|(kind, part)| Some((kind, part.as_ref()?)))
    }

    pub fn parts_mut(&mut self) -> impl Iterator<Item = &mut PitchPart> {
        [&mut self.note, &mut self.octave, &mut self.cents]
            .into_iter()
            .flatten()
    }
}

/// A read-only value of a view.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueView {
    /// The program knows it by this name.
    pub name: String,
    pub render: ValueRenderType,
    /// The text to show: that of the layout, or the name.
    pub label: String,
    pub label_mode: RenderableLabelMode,
    pub role: ThemeRole,
    /// See [`View::read`].
    pub reading: Option<Reading>,
}

/// A parameter of a view.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamView {
    pub param: ParamRef,
    /// The bool that switches it on and off.
    pub enable: Option<ParamRef>,
    /// Suits the parameter: a switch has two values, segments a few.
    pub render: ParamRenderType,
    /// The text to show: that of the layout, or the parameter's name.
    pub label: String,
    pub label_mode: RenderableLabelMode,
    pub role: ThemeRole,
    /// The choices by index, if the layout has texts for some of them; empty
    /// for those of the parameter itself.
    pub choices: Vec<ChoiceView>,
    /// Indices of the choices that segments and lists do not show, for those that
    /// mean nothing now. The host still has them all; the current value may be
    /// one of them, then no segment is lit. Never from the layout, as
    /// `value_text`.
    pub hidden_choices: Vec<usize>,
    /// Shown as the value of a knob, of a slider or of a number, instead of the
    /// text of the parameter, that stays the one of the host. Never from the
    /// layout: a project that wants it writes it before drawing, at every frame.
    pub value_text: Option<String>,
}

/// A choice of a parameter whose texts are in the layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceView {
    /// The text to show: that of the layout, or the parameter's own.
    pub text: String,
    /// What the pointer says of it.
    pub hint: Option<String>,
}

impl View {
    /// Every slot in reading order: row by row, left to right.
    pub fn slots(&self) -> impl Iterator<Item = &Slot> {
        self.rows.iter().flat_map(|r| &r.slots)
    }

    /// Gives each read-only value what it shows now: `reading` receives its name.
    /// To be called before drawing, at every frame; without it, or with `None`,
    /// the value is empty.
    pub fn read(&mut self, mut reading: impl FnMut(&str) -> Option<Reading>) {
        for slot in self.rows.iter_mut().flat_map(|r| &mut r.slots) {
            let SlotContent::Items(items) = &mut slot.content else {
                continue;
            };
            for item in items {
                match item {
                    Item::Value(v) => v.reading = reading(&v.name),
                    Item::SubSection(SubSection { value: Some(v), .. })
                    | Item::MultiSelect(MultiSelectView { value: Some(v), .. })
                    | Item::OrderedSelect(OrderedSelectView { value: Some(v), .. }) => {
                        v.reading = reading(&v.name);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Every parameter in reading order, for what a project writes before drawing.
    pub fn params_mut(&mut self) -> impl Iterator<Item = &mut ParamView> {
        self.items_mut().filter_map(|item| match item {
            Item::Param(p) => Some(p),
            _ => None,
        })
    }

    /// As [`params_mut`](Self::params_mut), the frequencies.
    pub fn pitches_mut(&mut self) -> impl Iterator<Item = &mut PitchView> {
        self.items_mut().filter_map(|item| match item {
            Item::Pitch(p) => Some(p),
            _ => None,
        })
    }

    fn items_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        let slots = self.rows.iter_mut().flat_map(|r| &mut r.slots);
        slots.flat_map(|slot| match &mut slot.content {
            SlotContent::Items(items) => items.as_mut_slice(),
            SlotContent::Custom(_) => &mut [],
        })
    }
}

impl Slot {
    /// The items; none for a custom slot.
    pub fn items(&self) -> &[Item] {
        match &self.content {
            SlotContent::Items(items) => items,
            SlotContent::Custom(_) => &[],
        }
    }
}

/// Something a layout asks for that the plugin does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutIssue {
    /// `default_view`, or the view asked for, is not in the layout.
    UnknownView(String),
    UnknownSlot {
        view: String,
        slot: String,
    },
    /// `row_weights` are not as many as the rows: those without one get 1.
    RowWeights {
        view: String,
        weights: usize,
        rows: usize,
    },
    UnknownParam {
        slot: String,
        param: ParamKey,
    },
    /// `enable` is not a bool.
    EnableNotBool {
        slot: String,
        enable: ParamKey,
    },
    /// A parameter of a `MultiSelect` is not a bool.
    SelectNotBool {
        slot: String,
        param: ParamKey,
    },
    /// A parameter of an `OrderedSelect` has no choices, or not those of the
    /// first one.
    OrderNotChoices {
        slot: String,
        param: ParamKey,
    },
    /// A part of a `Pitch` is not a parameter with choices or a continuous one;
    /// for the cents, not a continuous one.
    UnfitPitch {
        slot: String,
        param: ParamKey,
    },
    /// A way to draw that does not suit the parameter, drawn as text.
    UnfitRender {
        slot: String,
        param: ParamKey,
        render: ParamRenderType,
    },
    /// `choice_labels` or `choice_hints` of a parameter that does not exist or
    /// has no choices.
    NoChoices {
        param: ParamKey,
    },
    /// A text for a choice that the parameter does not have.
    UnknownChoice {
        param: ParamKey,
        choice: String,
    },
    /// `choice_labels` or `choice_hints` of a parameter ask for a table that is
    /// not in `choice_tables`.
    UnknownTable {
        param: ParamKey,
        table: String,
    },
    /// A text of a shared table for a choice that none of the parameters with
    /// that table has.
    UnknownTableChoice {
        table: String,
        choice: String,
    },
    /// A custom slot or item, or a value, that the project does not know
    /// ([`Layout::check`] only).
    UnknownCustom {
        slot: String,
        name: String,
    },
}

impl fmt::Display for LayoutIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownView(view) => write!(f, "view \"{view}\" does not exist"),
            Self::UnknownSlot { view, slot } => {
                write!(f, "view \"{view}\": slot \"{slot}\" does not exist")
            }
            Self::RowWeights {
                view,
                weights,
                rows,
            } => write!(f, "view \"{view}\": {weights} row_weights for {rows} rows"),
            Self::UnknownParam { slot, param } => {
                write!(f, "slot \"{slot}\": parameter \"{param}\" does not exist")
            }
            Self::EnableNotBool { slot, enable } => {
                write!(f, "slot \"{slot}\": enable \"{enable}\" is not a bool")
            }
            Self::SelectNotBool { slot, param } => {
                write!(f, "slot \"{slot}\": \"{param}\" is not a bool")
            }
            Self::OrderNotChoices { slot, param } => {
                write!(
                    f,
                    "slot \"{slot}\": \"{param}\" has not the choices of an ordered list"
                )
            }
            Self::UnfitPitch { slot, param } => {
                write!(f, "slot \"{slot}\": \"{param}\" is not a part of a pitch")
            }
            Self::UnfitRender {
                slot,
                param,
                render,
            } => write!(
                f,
                "slot \"{slot}\": \"{param}\" cannot be drawn as {render:?}"
            ),
            Self::NoChoices { param } => {
                write!(
                    f,
                    "choice texts: \"{param}\" is not a parameter with choices"
                )
            }
            Self::UnknownChoice { param, choice } => {
                write!(f, "choice texts: \"{param}\" has no choice \"{choice}\"")
            }
            Self::UnknownTable { param, table } => {
                write!(
                    f,
                    "choice texts: \"{param}\": there is no table \"{table}\""
                )
            }
            Self::UnknownTableChoice { table, choice } => {
                write!(
                    f,
                    "choice texts: no parameter with the table \"{table}\" has the choice \"{choice}\""
                )
            }
            Self::UnknownCustom { slot, name } => {
                write!(f, "slot \"{slot}\": the program does not know \"{name}\"")
            }
        }
    }
}

/// `render` can draw a parameter with this `step_count`.
fn suits(render: ParamRenderType, step_count: Option<usize>) -> bool {
    match render {
        ParamRenderType::DoubleSwitch | ParamRenderType::SingleSwitch => step_count == Some(1),
        ParamRenderType::Segmented => step_count.is_some(),
        ParamRenderType::Text
        | ParamRenderType::SliderHorizontal
        | ParamRenderType::SliderVertical
        | ParamRenderType::KnobSmall
        | ParamRenderType::KnobMedium
        | ParamRenderType::KnobLarge => true,
    }
}

impl Layout {
    /// The view `name` with the parameters of `params`.
    ///
    /// `show_hidden`: also the parameters hidden from the host
    /// ([`ParamReader::is_hidden`]), as a standalone wants (02/D20-A).
    ///
    /// Always gives a view, empty if `name` does not exist; a slot or a
    /// parameter not found is left out. The issues are to be logged.
    pub fn resolve(
        &self,
        name: &str,
        params: &impl ParamReader,
        show_hidden: bool,
    ) -> (View, Vec<LayoutIssue>) {
        let mut issues = Vec::new();
        self.check_choices(params, &mut issues);
        let Some(def) = self.view(name) else {
            issues.push(LayoutIssue::UnknownView(name.to_string()));
            return (View::default(), issues);
        };
        check_weights(def, &mut issues);
        let mut rows = Vec::new();
        for (i, names) in def.slots.iter().enumerate() {
            let slots: Vec<Slot> = self
                .slots_of(def, names, &mut issues)
                .into_iter()
                .map(|slot| resolve_slot(self, slot, params, show_hidden, &mut issues))
                .collect();
            if !slots.is_empty() {
                let weight = def.row_weights.get(i).copied().unwrap_or(1.0);
                rows.push(Row { weight, slots });
            }
        }
        let name = name.to_string();
        (View { name, rows }, issues)
    }

    /// Every issue of the layout, including slots that no view shows, for a
    /// test of the project. `custom`: the custom slots and items it draws, and
    /// the values it gives.
    pub fn check(&self, params: &impl ParamReader, custom: &[&str]) -> Vec<LayoutIssue> {
        let mut issues = Vec::new();
        self.check_choices(params, &mut issues);
        if let Some(name) = &self.default_view
            && self.view(name).is_none()
        {
            issues.push(LayoutIssue::UnknownView(name.clone()));
        }
        for view in &self.views {
            check_weights(view, &mut issues);
            for names in &view.slots {
                self.slots_of(view, names, &mut issues);
            }
        }
        for slot in &self.slots {
            resolve_slot(self, slot, params, true, &mut issues);
            let items = slot.items.iter().filter_map(|i| match i {
                ItemDef::Custom { name } => Some(name),
                ItemDef::Value(v) => Some(&v.name),
                ItemDef::SubSection { value, .. } => value.as_ref(),
                ItemDef::MultiSelect(m) => m.value.as_ref(),
                ItemDef::OrderedSelect(o) => o.value.as_ref(),
                _ => None,
            });
            for name in slot.custom.iter().chain(items) {
                if !custom.contains(&name.as_str()) {
                    issues.push(LayoutIssue::UnknownCustom {
                        slot: slot.name.clone(),
                        name: name.clone(),
                    });
                }
            }
        }
        issues
    }

    fn slots_of(
        &self,
        view: &ViewDef,
        names: &[String],
        issues: &mut Vec<LayoutIssue>,
    ) -> Vec<&SlotDef> {
        let mut found = Vec::new();
        for name in names {
            match self.slot(name) {
                Some(slot) => found.push(slot),
                None => issues.push(LayoutIssue::UnknownSlot {
                    view: view.name.clone(),
                    slot: name.clone(),
                }),
            }
        }
        found
    }

    /// Reports the texts of choices that do not exist.
    fn check_choices(&self, params: &impl ParamReader, issues: &mut Vec<LayoutIssue>) {
        // The choices of the parameters of each shared table in use.
        let mut shared: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        for (key, source) in self.choice_labels.iter().chain(&self.choice_hints) {
            // A key for every instance: the first one speaks for all.
            let first = || params.find(&ParamKey::new(key.module(), 1, key.name()).ok()?);
            let found = params
                .find(key)
                .or_else(|| (key.index() == 0).then(first).flatten());
            let choices = found.map(|p| own_choices(params, p)).unwrap_or_default();
            if choices.is_empty() {
                let param = key.clone();
                issues.push(LayoutIssue::NoChoices { param });
                continue;
            }
            for choice in source.texts.keys().filter(|c| !choices.contains(c)) {
                issues.push(LayoutIssue::UnknownChoice {
                    param: key.clone(),
                    choice: choice.clone(),
                });
            }
            match &source.table {
                Some(table) if self.choice_tables.contains_key(table) => {
                    shared.entry(table).or_default().extend(choices);
                }
                Some(table) => issues.push(LayoutIssue::UnknownTable {
                    param: key.clone(),
                    table: table.clone(),
                }),
                None => {}
            }
        }
        for (table, choices) in shared {
            let texts = self.choice_tables[table].keys();
            for choice in texts.filter(|c| !choices.contains(*c)) {
                issues.push(LayoutIssue::UnknownTableChoice {
                    table: table.to_string(),
                    choice: choice.clone(),
                });
            }
        }
    }

    /// The choices of `param` with the texts of the layout; empty without any.
    fn choices(
        &self,
        key: &ParamKey,
        param: ParamRef,
        params: &impl ParamReader,
    ) -> Vec<ChoiceView> {
        let mut any = false;
        let choices = own_choices(params, param)
            .into_iter()
            .map(|own| {
                let label = self.choice_label(key, &own).map(str::to_string);
                let hint = self.choice_hint(key, &own).map(str::to_string);
                any |= label.is_some() || hint.is_some();
                let text = label.unwrap_or(own);
                ChoiceView { text, hint }
            })
            .collect();
        if any { choices } else { Vec::new() }
    }
}

/// The parameter's own texts of its choices; empty for a continuous one.
fn own_choices(params: &impl ParamReader, p: ParamRef) -> Vec<String> {
    let Some(steps) = params.step_count(p) else {
        return Vec::new();
    };
    (0..=steps)
        .map(|i| params.text_of(p, i as f32 / steps.max(1) as f32))
        .collect()
}

fn check_weights(view: &ViewDef, issues: &mut Vec<LayoutIssue>) {
    let (weights, rows) = (view.row_weights.len(), view.slots.len());
    if weights != 0 && weights != rows {
        issues.push(LayoutIssue::RowWeights {
            view: view.name.clone(),
            weights,
            rows,
        });
    }
}

fn resolve_slot(
    layout: &Layout,
    def: &SlotDef,
    params: &impl ParamReader,
    show_hidden: bool,
    issues: &mut Vec<LayoutIssue>,
) -> Slot {
    let content = match &def.custom {
        Some(name) => SlotContent::Custom(name.clone()),
        None => {
            let items = def.items.iter().filter_map(|item| match item {
                ItemDef::Param(p) => {
                    resolve_param(layout, &def.name, p, params, show_hidden, issues)
                        .map(Item::Param)
                }
                ItemDef::SubSection {
                    text,
                    beside,
                    width_units,
                    value,
                } => Some(Item::SubSection(SubSection {
                    title: text.clone(),
                    beside: *beside,
                    width_units: *width_units,
                    value: value.clone().map(|name| NamedValue {
                        name,
                        reading: None,
                    }),
                })),
                ItemDef::MultiSelect(m) => {
                    resolve_multi_select(&def.name, m, params, show_hidden, issues)
                        .map(Item::MultiSelect)
                }
                ItemDef::OrderedSelect(o) => {
                    resolve_ordered_select(layout, &def.name, o, params, show_hidden, issues)
                        .map(Item::OrderedSelect)
                }
                ItemDef::Pitch(p) => {
                    resolve_pitch(layout, &def.name, p, params, show_hidden, issues)
                        .map(Item::Pitch)
                }
                ItemDef::Value(v) => Some(Item::Value(ValueView {
                    name: v.name.clone(),
                    render: v.render,
                    label: v.label.clone().unwrap_or_else(|| v.name.clone()),
                    label_mode: v.label_mode,
                    role: v.role,
                    reading: None,
                })),
                ItemDef::Header { text } => Some(Item::Header(text.clone())),
                ItemDef::Separator => Some(Item::Separator),
                ItemDef::EmptyLine => Some(Item::EmptyLine),
                ItemDef::BreakFlow => Some(Item::BreakFlow),
                ItemDef::Custom { name } => Some(Item::Custom(name.clone())),
            });
            SlotContent::Items(items.collect())
        }
    };
    Slot {
        name: def.name.clone(),
        title: def.title.clone(),
        width_units: def.width_units,
        enable_wrap: def.enable_wrap,
        content,
    }
}

/// `None` if no parameter is left.
fn resolve_multi_select(
    slot: &str,
    def: &MultiSelectDef,
    params: &impl ParamReader,
    show_hidden: bool,
    issues: &mut Vec<LayoutIssue>,
) -> Option<MultiSelectView> {
    // The levels of the program are one for each parameter of the layout: with
    // one left out they would go to the wrong buttons.
    let mut complete = true;
    let mut buttons = Vec::new();
    for (i, key) in def.params.iter().enumerate() {
        let (slot, param) = (slot.to_string(), key.clone());
        match params.find(key) {
            None => issues.push(LayoutIssue::UnknownParam { slot, param }),
            Some(p) if params.kind(p) != ParamKind::Bool => {
                issues.push(LayoutIssue::SelectNotBool { slot, param });
            }
            Some(p) if params.is_hidden(p) && !show_hidden => {}
            Some(p) => {
                let own = || params.name(p).to_string();
                buttons.push((p, def.labels.get(i).cloned().unwrap_or_else(own)));
                continue;
            }
        }
        complete = false;
    }
    let value = def.value.clone().filter(|_| complete);
    (!buttons.is_empty()).then(|| MultiSelectView {
        buttons,
        label: def.label.clone(),
        label_mode: def.label_mode,
        value: value.map(|name| NamedValue {
            name,
            reading: None,
        }),
    })
}

/// `None` if a parameter is missing: the order would have a hole that nobody can
/// fill.
fn resolve_ordered_select(
    layout: &Layout,
    slot: &str,
    def: &OrderedSelectDef,
    params: &impl ParamReader,
    show_hidden: bool,
    issues: &mut Vec<LayoutIssue>,
) -> Option<OrderedSelectView> {
    let mut found = Vec::new();
    let mut choices = Vec::new();
    for key in &def.params {
        let (slot, param) = (slot.to_string(), key.clone());
        let Some(p) = params.find(key) else {
            issues.push(LayoutIssue::UnknownParam { slot, param });
            continue;
        };
        let own = own_choices(params, p);
        if found.is_empty() {
            choices.clone_from(&own);
        }
        if params.kind(p) != ParamKind::Enum || own != choices {
            issues.push(LayoutIssue::OrderNotChoices { slot, param });
        } else if show_hidden || !params.is_hidden(p) {
            found.push(p);
        }
    }
    if found.len() != def.params.len() {
        return None;
    }
    let (first, key) = (*found.first()?, def.params.first()?);
    Some(OrderedSelectView {
        params: found,
        choices: choices_of(layout, key, first, params),
        label: def.label.clone(),
        label_mode: def.label_mode,
        value: def.value.clone().map(|name| NamedValue {
            name,
            reading: None,
        }),
    })
}

/// `None` if no part is left.
fn resolve_pitch(
    layout: &Layout,
    slot: &str,
    def: &PitchDef,
    params: &impl ParamReader,
    show_hidden: bool,
    issues: &mut Vec<LayoutIssue>,
) -> Option<PitchView> {
    let mut part = |key: &Option<ParamKey>, with_choices: bool| {
        let key = key.as_ref()?;
        let (slot, param) = (slot.to_string(), key.clone());
        let Some(p) = params.find(key) else {
            issues.push(LayoutIssue::UnknownParam { slot, param });
            return None;
        };
        let choices = match params.kind(p) {
            ParamKind::Float => Vec::new(),
            ParamKind::Enum if with_choices => choices_of(layout, key, p, params),
            _ => {
                issues.push(LayoutIssue::UnfitPitch { slot, param });
                return None;
            }
        };
        (show_hidden || !params.is_hidden(p)).then_some(PitchPart {
            param: p,
            scale: None,
            choices,
        })
    };
    let (note, octave) = (part(&def.note, true), part(&def.octave, true));
    let cents = part(&def.cents, false);
    (note.is_some() || octave.is_some() || cents.is_some()).then(|| PitchView {
        note,
        octave,
        cents,
        render: def.render,
        label: def.label.clone(),
        label_mode: def.label_mode,
        names: Arc::new(NOTE_NAMES.map(str::to_string)),
        dimmed: false,
    })
}

/// Every choice of `p`, with the texts of the layout for those that have one.
fn choices_of(
    layout: &Layout,
    key: &ParamKey,
    p: ParamRef,
    params: &impl ParamReader,
) -> Vec<ChoiceView> {
    let texts = layout.choices(key, p, params);
    if !texts.is_empty() {
        return texts;
    }
    let plain = |text| ChoiceView { text, hint: None };
    own_choices(params, p).into_iter().map(plain).collect()
}

fn resolve_param(
    layout: &Layout,
    slot: &str,
    def: &ParamDef,
    params: &impl ParamReader,
    show_hidden: bool,
    issues: &mut Vec<LayoutIssue>,
) -> Option<ParamView> {
    let slot = || slot.to_string();
    let mut find = |key: &ParamKey| {
        let found = params.find(key);
        if found.is_none() {
            issues.push(LayoutIssue::UnknownParam {
                slot: slot(),
                param: key.clone(),
            });
        }
        found
    };
    let param = find(&def.param)?;
    let enable = def.enable.as_ref().and_then(|key| Some((key, find(key)?)));
    let enable = match enable {
        Some((key, p)) if params.kind(p) != ParamKind::Bool => {
            issues.push(LayoutIssue::EnableNotBool {
                slot: slot(),
                enable: key.clone(),
            });
            None
        }
        other => other.map(|(_, p)| p),
    };
    let render = if suits(def.render, params.step_count(param)) {
        def.render
    } else {
        issues.push(LayoutIssue::UnfitRender {
            slot: slot(),
            param: def.param.clone(),
            render: def.render,
        });
        ParamRenderType::Text
    };
    if params.is_hidden(param) && !show_hidden {
        return None;
    }
    Some(ParamView {
        param,
        enable,
        render,
        label: def
            .label
            .clone()
            .unwrap_or_else(|| params.name(param).to_string()),
        label_mode: def.label_mode,
        role: def.role,
        choices: layout.choices(&def.param, param, params),
        hidden_choices: Vec::new(),
        value_text: None,
    })
}
