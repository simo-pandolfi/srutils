// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The layout file: slots and views, written in TOML (plan 03, D4-B, D5-A;
//! srsynth `ui_layout_config.rs`).
//!
//! ```toml
//! default_view = "Main"
//!
//! [[slots]]
//! name = "bass_drum"
//! title = "Bass drum"
//! items = [
//!     { type = "SubSection", text = "Output" },
//!     { type = "Param", param = "pe78tonal[1].level", render = "SliderHorizontal" },
//!     { type = "Param", param = "pe78tonal[1].vr4", render = "KnobMedium", label = "Decay" },
//! ]
//!
//! [[slots]]
//! name = "matrix"
//! title = "Modulation matrix"
//! custom = "mod_matrix"       # drawn by the project
//!
//! [[views]]
//! name = "Main"
//! slots = [["bass_drum"], ["matrix"]]   # rows; ["a", "b"] is a single row
//! row_weights = [3, 2]                  # optional, 1 by default
//! ```
//!
//! A sub-section is under the one before it, or at its right with
//! `beside = true`; `width_units` gives its share of the row, 1 by default.
//!
//! A parameter is written with its id (D38-A), the one the host sees.
//!
//! What the program computes and nobody can change is a `Value`, known to the
//! program by its name. It is drawn as a `Text`, the default, as a `Led` or as a
//! `Meter`; `value` in a sub-section puts a light at the right of the title:
//!
//! ```toml
//! { type = "Value", name = "vco[1].ratio", label = "Ratio" }
//! { type = "Value", name = "master.level", label = "Out", render = "Meter" }
//! { type = "SubSection", text = "Mixer", value = "mixer.gain_reduction" }
//! ```
//!
//! Several on/off parameters side by side, each turned on and off by itself.
//! `labels` are the texts of the buttons, the names of the parameters if absent;
//! with `value` the program says how much each one is heard, one level for each:
//!
//! ```toml
//! { type = "MultiSelect", label = "Sources", params = ["mixer.osc_on", "mixer.noise_on"],
//!   labels = ["Osc", "Noise"], value = "mixer.levels" }
//! ```
//!
//! Choices in an order that the user changes by dragging them. There is a parameter
//! for each place, all with the same choices, the first of which means an empty
//! place; `value` gives one level for each of the other choices:
//!
//! ```toml
//! { type = "OrderedSelect", label = "Order", value = "morph.levels",
//!   params = ["morph.slot_1", "morph.slot_2", "morph.slot_3"] }
//! ```
//!
//! A frequency as note, octave and cents. Each part says which parameter has it:
//! one of its own, or the same for all, a continuous one that the program knows to
//! be a pitch. A part that is not written is not drawn. `render` is for note and
//! octave, `Text` (a menu, the default) or `Segmented`:
//!
//! ```toml
//! { type = "Pitch", label = "Note", note = "vcf.cutoff", octave = "vcf.cutoff", cents = "vcf.cutoff" }
//! { type = "Pitch", label = "Pitch", note = "vco[1].note", octave = "vco[1].octave", cents = "vco[1].detune" }
//! { type = "Pitch", label = "Range", octave = "vco[1].octave", render = "Segmented" }
//! ```
//!
//! The texts of the choices of a parameter, shorter than its own, and what the
//! pointer says of each:
//!
//! ```toml
//! [choice_labels."vco.waveform"]    # every vco; "vco[2].waveform" for one
//! Sine = "~"                        # the text of the parameter = the one shown
//!
//! [choice_hints."global.velocity_curve"]
//! Soft = "Louder at low velocities"
//! ```
//!
//! Texts that several parameters share are in a table with a name of its own:
//!
//! ```toml
//! [choice_tables.notes]
//! C = "Do"
//! Cs = "Do #"
//!
//! [choice_labels]
//! "vco.note" = "notes"
//! "drone.note" = "notes"
//! ```
//!
//! A choice that is not there keeps the text of the parameter. The quotes
//! around the id are needed.
//!
//! There is no global and no search for files (D13-A): the project includes its
//! default layout in the program and gives [`Layout::load`] the path of an
//! optional file of the user. A wrong file is never a panic: the default stays,
//! and the project logs the error.
//!
//! What is written here is not yet tied to the plugin:
//! [`view`](super::view) finds the parameters.
//!
//! Differences from srsynth:
//! - one `param` string instead of module, index and name;
//! - `enable` on a `Param` instead of a `ParamWithBool` item;
//! - `custom = "name"` instead of a fixed list of slot types, and `Custom` items
//!   for what is not a parameter;
//! - an unknown field is an error, not ignored.
//!
//! - the texts of the choices belong to a parameter, not to the type of its
//!   values, which this crate does not know;
//! - a modulation patch is a `Param` with `enable` and `role = "Modulation"`.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::de::IntoDeserializer;
use serde::de::value::StrDeserializer;
use serde::{Deserialize, Deserializer};
use srparams::ParamKey;

use super::value::ValueRenderType;
use super::{ParamRenderType, RenderableLabelMode, ThemeRole};

/// Texts by choice: the key is the text the parameter itself gives to it.
pub type ChoiceTable = BTreeMap<String, String>;

/// Texts for the choices of some parameters. A key without an instance number is
/// for every instance of its module.
pub type ChoiceTexts = BTreeMap<ParamKey, ChoiceSource>;

/// Where the texts of the choices of a parameter are: in the file a table, or
/// the name of one of [`Layout::choice_tables`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChoiceSource {
    /// Name of a shared table.
    pub table: Option<String>,
    /// Texts of this parameter only: they win over those of `table`. Both are
    /// there when the user's file changes some texts of a shared table for one
    /// parameter.
    pub texts: ChoiceTable,
}

/// Slots and views, as written in the file.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// View shown at start; the first one if absent.
    pub default_view: Option<String>,
    #[serde(default)]
    pub slots: Vec<SlotDef>,
    #[serde(default)]
    pub views: Vec<ViewDef>,
    /// Texts shared by several parameters, by name.
    #[serde(default)]
    pub choice_tables: BTreeMap<String, ChoiceTable>,
    /// Shown instead of the parameter's own texts.
    #[serde(default, deserialize_with = "choice_texts")]
    pub choice_labels: ChoiceTexts,
    /// Shown by the pointer on a choice.
    #[serde(default, deserialize_with = "choice_texts")]
    pub choice_hints: ChoiceTexts,
}

/// A panel of the UI.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotDef {
    /// Used by the views.
    pub name: String,
    /// Shown in the title bar.
    pub title: String,
    /// Width relative to the other slots.
    #[serde(default = "one")]
    pub width_units: f32,
    /// The items may go on in a second column (terminal).
    #[serde(default)]
    pub enable_wrap: bool,
    /// The slot is drawn by the project, which knows it by this name; it has no
    /// items.
    pub custom: Option<String>,
    #[serde(default, deserialize_with = "items")]
    pub items: Vec<ItemDef>,
}

/// An element of a slot.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemDef {
    Param(ParamDef),
    /// Computed by the program, only shown.
    Value(ValueDef),
    /// Bools as adjacent buttons.
    MultiSelect(MultiSelectDef),
    /// Choices in order, as adjacent buttons.
    OrderedSelect(OrderedSelectDef),
    /// A frequency as note, octave and cents.
    Pitch(PitchDef),
    /// Title of the items that follow, until the next one.
    SubSection {
        text: String,
        /// At the right of the sub-section before it, not below. A terminal may
        /// put it below all the same.
        beside: bool,
        /// Width relative to the sub-sections beside it.
        width_units: f32,
        /// Name of a value: a light at the right of the title.
        value: Option<String>,
    },
    /// Text on a line of its own.
    Header {
        text: String,
    },
    /// Horizontal line.
    Separator,
    /// Vertical space.
    EmptyLine,
    /// What follows starts on a new row, without space.
    BreakFlow,
    /// Drawn by the project, which knows it by `name`: for what is not a
    /// parameter or a pair of them.
    Custom {
        name: String,
    },
}

/// A parameter and how to draw it.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamDef {
    /// Its id: `module.name` or `module[i].name`.
    pub param: ParamKey,
    /// Id of the bool that switches it on and off.
    pub enable: Option<ParamKey>,
    pub render: ParamRenderType,
    /// Text instead of the parameter's name.
    pub label: Option<String>,
    pub label_mode: RenderableLabelMode,
    /// Its colors.
    pub role: ThemeRole,
}

/// A read-only value and how to draw it.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueDef {
    /// The program knows it by this name.
    pub name: String,
    pub render: ValueRenderType,
    /// The name if absent.
    pub label: Option<String>,
    pub label_mode: RenderableLabelMode,
    /// Its colors.
    pub role: ThemeRole,
}

/// Several bools and how to draw them.
#[derive(Debug, Clone, PartialEq)]
pub struct MultiSelectDef {
    /// Their ids, one for each button; not empty.
    pub params: Vec<ParamKey>,
    /// The texts of the buttons, as many; empty for the names of the parameters.
    pub labels: Vec<String>,
    /// Of the row.
    pub label: String,
    pub label_mode: RenderableLabelMode,
    /// Name of a value: how much each one is heard.
    pub value: Option<String>,
}

/// Choices in order and how to draw them.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedSelectDef {
    /// The id of the parameter of each place; not empty.
    pub params: Vec<ParamKey>,
    /// Of the row.
    pub label: String,
    pub label_mode: RenderableLabelMode,
    /// Name of a value: how much each choice is heard.
    pub value: Option<String>,
}

/// A frequency and how to draw it: at least one part.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchDef {
    /// The parameter that has the note.
    pub note: Option<ParamKey>,
    pub octave: Option<ParamKey>,
    pub cents: Option<ParamKey>,
    /// Of note and octave: `Text` or `Segmented`.
    pub render: ParamRenderType,
    /// Of the row.
    pub label: String,
    pub label_mode: RenderableLabelMode,
}

/// An item with the fields of every type. serde's own enums with a `type` field
/// lose the position of an error: the message would point to the whole list
/// instead of the item.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawItem {
    #[serde(rename = "type")]
    kind: ItemKind,
    #[serde(default, deserialize_with = "key")]
    param: Option<ParamKey>,
    #[serde(default, deserialize_with = "key")]
    enable: Option<ParamKey>,
    #[serde(default, deserialize_with = "render")]
    render: Option<RawRender>,
    #[serde(default, deserialize_with = "key")]
    note: Option<ParamKey>,
    #[serde(default, deserialize_with = "key")]
    octave: Option<ParamKey>,
    #[serde(default, deserialize_with = "key")]
    cents: Option<ParamKey>,
    label: Option<String>,
    label_mode: Option<RenderableLabelMode>,
    role: Option<ThemeRole>,
    text: Option<String>,
    beside: Option<bool>,
    width_units: Option<f32>,
    name: Option<String>,
    value: Option<String>,
    #[serde(default, deserialize_with = "keys")]
    params: Vec<ParamKey>,
    #[serde(default)]
    labels: Vec<String>,
}

/// A `render` as a parameter and as a value have it: at least one.
#[derive(Clone, Copy)]
struct RawRender {
    param: Option<ParamRenderType>,
    value: Option<ValueRenderType>,
}

fn render<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RawRender>, D::Error> {
    let name = String::deserialize(d)?;
    let name = || -> StrDeserializer<D::Error> { name.as_str().into_deserializer() };
    let value = ValueRenderType::deserialize(name()).ok();
    let param = match ParamRenderType::deserialize(name()) {
        Err(e) if value.is_none() => return Err(e),
        param => param.ok(),
    };
    Ok(Some(RawRender { param, value }))
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
enum ItemKind {
    Param,
    Value,
    MultiSelect,
    OrderedSelect,
    Pitch,
    SubSection,
    Header,
    Separator,
    EmptyLine,
    BreakFlow,
    Custom,
}

impl TryFrom<RawItem> for ItemDef {
    type Error = String;

    fn try_from(raw: RawItem) -> Result<Self, String> {
        use ItemKind::*;
        let kind = raw.kind;
        let of_param = kind == Param;
        let drawn = matches!(kind, Param | Value);
        let list = matches!(kind, MultiSelect | OrderedSelect);
        let labelled = drawn || list || kind == Pitch;
        for (field, present, fits) in [
            ("param", raw.param.is_some(), of_param),
            ("enable", raw.enable.is_some(), of_param),
            ("render", raw.render.is_some(), drawn || kind == Pitch),
            ("note", raw.note.is_some(), kind == Pitch),
            ("octave", raw.octave.is_some(), kind == Pitch),
            ("cents", raw.cents.is_some(), kind == Pitch),
            ("label", raw.label.is_some(), labelled),
            ("label_mode", raw.label_mode.is_some(), labelled),
            ("role", raw.role.is_some(), drawn),
            (
                "text",
                raw.text.is_some(),
                matches!(kind, SubSection | Header),
            ),
            ("beside", raw.beside.is_some(), kind == SubSection),
            ("width_units", raw.width_units.is_some(), kind == SubSection),
            ("name", raw.name.is_some(), matches!(kind, Custom | Value)),
            ("value", raw.value.is_some(), list || kind == SubSection),
            ("params", !raw.params.is_empty(), list),
            ("labels", !raw.labels.is_empty(), kind == MultiSelect),
        ] {
            if present && !fits {
                return Err(format!("{kind:?} has no field `{field}`"));
            }
        }
        let missing = |field: &str| format!("{kind:?} needs the field `{field}`");
        let unfit = || format!("a {kind:?} cannot be drawn in this way: wrong `render`");
        if list && raw.params.is_empty() {
            return Err(missing("params"));
        }
        Ok(match kind {
            Param => Self::Param(ParamDef {
                param: raw.param.ok_or_else(|| missing("param"))?,
                enable: raw.enable,
                render: match raw.render {
                    Some(render) => render.param.ok_or_else(unfit)?,
                    None => ParamRenderType::default(),
                },
                label: raw.label,
                label_mode: raw.label_mode.unwrap_or_default(),
                role: raw.role.unwrap_or_default(),
            }),
            Value => Self::Value(ValueDef {
                name: raw.name.ok_or_else(|| missing("name"))?,
                render: match raw.render {
                    Some(render) => render.value.ok_or_else(unfit)?,
                    None => ValueRenderType::default(),
                },
                label: raw.label,
                label_mode: raw.label_mode.unwrap_or_default(),
                role: raw.role.unwrap_or_default(),
            }),
            MultiSelect => {
                if !raw.labels.is_empty() && raw.labels.len() != raw.params.len() {
                    let (labels, params) = (raw.labels.len(), raw.params.len());
                    return Err(format!("{labels} `labels` for {params} `params`"));
                }
                Self::MultiSelect(MultiSelectDef {
                    params: raw.params,
                    labels: raw.labels,
                    label: raw.label.unwrap_or_default(),
                    label_mode: raw.label_mode.unwrap_or_default(),
                    value: raw.value,
                })
            }
            OrderedSelect => Self::OrderedSelect(OrderedSelectDef {
                params: raw.params,
                label: raw.label.unwrap_or_default(),
                label_mode: raw.label_mode.unwrap_or_default(),
                value: raw.value,
            }),
            Pitch => {
                let render = match raw.render {
                    Some(render) => render.param.ok_or_else(unfit)?,
                    None => ParamRenderType::Text,
                };
                if !matches!(render, ParamRenderType::Text | ParamRenderType::Segmented) {
                    return Err(unfit());
                }
                if raw.note.is_none() && raw.octave.is_none() && raw.cents.is_none() {
                    return Err("Pitch needs one of `note`, `octave` and `cents`".to_string());
                }
                Self::Pitch(PitchDef {
                    note: raw.note,
                    octave: raw.octave,
                    cents: raw.cents,
                    render,
                    label: raw.label.unwrap_or_default(),
                    label_mode: raw.label_mode.unwrap_or_default(),
                })
            }
            SubSection => Self::SubSection {
                text: raw.text.ok_or_else(|| missing("text"))?,
                beside: raw.beside.unwrap_or(false),
                width_units: raw.width_units.unwrap_or_else(one),
                value: raw.value,
            },
            Header => Self::Header {
                text: raw.text.ok_or_else(|| missing("text"))?,
            },
            Separator => Self::Separator,
            EmptyLine => Self::EmptyLine,
            BreakFlow => Self::BreakFlow,
            Custom => Self::Custom {
                name: raw.name.ok_or_else(|| missing("name"))?,
            },
        })
    }
}

/// Slots shown together, by rows.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewDef {
    pub name: String,
    /// Names of the slots, one list per row, top row first.
    #[serde(deserialize_with = "rows")]
    pub slots: Vec<Vec<String>>,
    /// Relative height of each row; 1 for the rows without one.
    #[serde(default)]
    pub row_weights: Vec<f32>,
}

fn one() -> f32 {
    1.0
}

fn key<'de, D: Deserializer<'de>>(d: D) -> Result<Option<ParamKey>, D::Error> {
    let id = String::deserialize(d)?;
    ParamKey::parse(&id)
        .map(Some)
        .map_err(|e| serde::de::Error::custom(format!("parameter \"{id}\": {e}")))
}

fn keys<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<ParamKey>, D::Error> {
    Vec::<String>::deserialize(d)?
        .into_iter()
        .map(|id| {
            ParamKey::parse(&id)
                .map_err(|e| serde::de::Error::custom(format!("parameter \"{id}\": {e}")))
        })
        .collect()
}

/// A [`ChoiceSource`] as it is written.
#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "expected a table of texts or the name of one of `choice_tables`"
)]
enum RawChoiceSource {
    Table(String),
    Texts(ChoiceTable),
}

impl From<RawChoiceSource> for ChoiceSource {
    fn from(raw: RawChoiceSource) -> Self {
        match raw {
            RawChoiceSource::Table(name) => Self {
                table: Some(name),
                texts: ChoiceTable::new(),
            },
            RawChoiceSource::Texts(texts) => Self { table: None, texts },
        }
    }
}

fn choice_texts<'de, D: Deserializer<'de>>(d: D) -> Result<ChoiceTexts, D::Error> {
    BTreeMap::<String, RawChoiceSource>::deserialize(d)?
        .into_iter()
        .map(|(id, source)| match ParamKey::parse(&id) {
            Ok(key) => Ok((key, source.into())),
            Err(e) => Err(serde::de::Error::custom(format!("parameter \"{id}\": {e}"))),
        })
        .collect()
}

fn items<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<ItemDef>, D::Error> {
    Vec::<RawItem>::deserialize(d)?
        .into_iter()
        .enumerate()
        .map(|(i, raw)| {
            // Here the line of the item is no longer known: its number, from 1.
            ItemDef::try_from(raw)
                .map_err(|e| serde::de::Error::custom(format!("item {}: {e}", i + 1)))
        })
        .collect()
}

fn rows<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<String>>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Rows {
        Many(Vec<Vec<String>>),
        One(Vec<String>),
    }
    match Rows::deserialize(d) {
        Ok(Rows::Many(rows)) => Ok(rows),
        Ok(Rows::One(row)) => Ok(vec![row]),
        // serde's own message names the enum, useless to who writes the file.
        Err(_) => Err(serde::de::Error::custom(
            "`slots` of a view is a list of slot names, or a list of rows of them",
        )),
    }
}

/// Why a layout was not read.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutError {
    /// The file exists but cannot be read.
    Io { path: PathBuf, message: String },
    /// Not TOML, or not a layout: the message has the line.
    Toml(String),
    /// Two slots or two views with the same name.
    Duplicate { what: &'static str, name: String },
    /// A width or a row height that is not a positive number.
    BadSize { name: String, value: f32 },
    /// A custom slot with items, which nobody would draw.
    CustomWithItems(String),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, message } => write!(f, "{}: {message}", path.display()),
            Self::Toml(message) => write!(f, "{message}"),
            Self::Duplicate { what, name } => write!(f, "two {what} named \"{name}\""),
            Self::BadSize { name, value } => {
                write!(f, "\"{name}\": size {value} is not a positive number")
            }
            Self::CustomWithItems(slot) => {
                write!(f, "slot \"{slot}\" is custom and cannot have items")
            }
        }
    }
}

impl std::error::Error for LayoutError {}

impl Layout {
    /// Reads a layout and checks what does not depend on the plugin.
    pub fn from_toml(text: &str) -> Result<Self, LayoutError> {
        let layout: Layout = toml::from_str(text).map_err(|e| LayoutError::Toml(e.to_string()))?;
        layout.validate()?;
        Ok(layout)
    }

    /// The layout of a project: `default`, included in the program, with the
    /// changes of the user's `file`, if there is one ([`Layout::merge`]).
    ///
    /// - `Err`: `default` itself is wrong, an error of the program that a test
    ///   of the project finds.
    /// - `Ok((layout, Some(error)))`: the user's file is wrong and is ignored;
    ///   the project logs `error`.
    /// - A file that does not exist is not an error.
    pub fn load(
        default: &str,
        file: Option<&Path>,
    ) -> Result<(Self, Option<LayoutError>), LayoutError> {
        let mut layout = Self::from_toml(default)?;
        let Some(path) = file else {
            return Ok((layout, None));
        };
        let user = match std::fs::read_to_string(path) {
            Ok(text) => Self::from_toml(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((layout, None)),
            Err(e) => Err(LayoutError::Io {
                path: path.to_path_buf(),
                message: e.to_string(),
            }),
        };
        match user {
            Ok(user) => {
                layout.merge(user);
                Ok((layout, None))
            }
            Err(e) => Ok((layout, Some(e))),
        }
    }

    /// Changes of `user` over this layout (srsynth's rules): a slot replaces
    /// the one with its name, or is added; the views, if it has any, replace
    /// all of them; the default view, if given, replaces this one; the text of
    /// a choice replaces the one of the same choice and key, or of the same choice
    /// and shared table; the name of a table replaces all the texts of its key.
    pub fn merge(&mut self, user: Layout) {
        for slot in user.slots {
            match self.slots.iter_mut().find(|s| s.name == slot.name) {
                Some(mine) => *mine = slot,
                None => self.slots.push(slot),
            }
        }
        if !user.views.is_empty() {
            self.views = user.views;
        }
        if user.default_view.is_some() {
            self.default_view = user.default_view;
        }
        for (mine, user) in [
            (&mut self.choice_labels, user.choice_labels),
            (&mut self.choice_hints, user.choice_hints),
        ] {
            for (key, source) in user {
                let mine = mine.entry(key).or_default();
                if source.table.is_some() {
                    *mine = source;
                } else {
                    mine.texts.extend(source.texts);
                }
            }
        }
        for (name, texts) in user.choice_tables {
            self.choice_tables.entry(name).or_default().extend(texts);
        }
    }

    /// The text of [`choice_labels`](Self::choice_labels) for `choice` of
    /// `param`, if the layout has one: that of its instance, or the one for every
    /// instance. For what a project draws by itself.
    pub fn choice_label(&self, param: &ParamKey, choice: &str) -> Option<&str> {
        self.choice_text(&self.choice_labels, param, choice)
    }

    /// As [`choice_label`](Self::choice_label), for
    /// [`choice_hints`](Self::choice_hints).
    pub fn choice_hint(&self, param: &ParamKey, choice: &str) -> Option<&str> {
        self.choice_text(&self.choice_hints, param, choice)
    }

    fn choice_text<'a>(
        &'a self,
        texts: &'a ChoiceTexts,
        param: &ParamKey,
        choice: &str,
    ) -> Option<&'a str> {
        let of = |key: &ParamKey| {
            let source = texts.get(key)?;
            let shared = || self.choice_tables.get(source.table.as_ref()?)?.get(choice);
            source.texts.get(choice).or_else(shared)
        };
        let every = || of(&ParamKey::new(param.module(), 0, param.name()).ok()?);
        of(param).or_else(every).map(String::as_str)
    }

    pub fn slot(&self, name: &str) -> Option<&SlotDef> {
        self.slots.iter().find(|s| s.name == name)
    }

    pub fn view(&self, name: &str) -> Option<&ViewDef> {
        self.views.iter().find(|v| v.name == name)
    }

    /// The view to show at start: `default_view`, or the first one if it is
    /// absent or does not exist. `None` without views.
    pub fn start_view(&self) -> Option<&ViewDef> {
        self.default_view
            .as_deref()
            .and_then(|name| self.view(name))
            .or(self.views.first())
    }

    fn validate(&self) -> Result<(), LayoutError> {
        unique("slots", self.slots.iter().map(|s| &s.name))?;
        unique("views", self.views.iter().map(|v| &v.name))?;
        for slot in &self.slots {
            positive(&slot.name, slot.width_units)?;
            for item in &slot.items {
                if let ItemDef::SubSection { width_units, .. } = item {
                    positive(&slot.name, *width_units)?;
                }
            }
            if slot.custom.is_some() && !slot.items.is_empty() {
                return Err(LayoutError::CustomWithItems(slot.name.clone()));
            }
        }
        for view in &self.views {
            for &w in &view.row_weights {
                positive(&view.name, w)?;
            }
        }
        Ok(())
    }
}

fn unique<'a>(
    what: &'static str,
    names: impl Iterator<Item = &'a String>,
) -> Result<(), LayoutError> {
    let mut seen = std::collections::HashSet::new();
    for name in names {
        if !seen.insert(name) {
            let name = name.clone();
            return Err(LayoutError::Duplicate { what, name });
        }
    }
    Ok(())
}

fn positive(name: &str, value: f32) -> Result<(), LayoutError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        let name = name.to_string();
        Err(LayoutError::BadSize { name, value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: &str = r#"
        default_view = "Main"
        [[slots]]
        name = "a"
        title = "A"
        items = [
            { type = "Param", param = "vco[1].freq" },
            { type = "Param", param = "patch[2].amount", enable = "patch[2].on", render = "KnobSmall", label = "Mod", label_mode = "Below" },
            { type = "EmptyLine" },
            { type = "Custom", name = "order" },
        ]
        [[slots]]
        name = "m"
        title = "Matrix"
        custom = "mod_matrix"
        width_units = 2
        [[views]]
        name = "Main"
        slots = ["a", "m"]
        [[views]]
        name = "Rows"
        slots = [["a"], ["m", "a"]]
        row_weights = [3, 1.5]
    "#;

    #[test]
    fn a_file_is_read() {
        let l = Layout::from_toml(DEFAULT).unwrap();
        let ItemDef::Param(first) = &l.slots[0].items[0] else {
            panic!("{:?}", l.slots[0].items[0]);
        };
        assert_eq!(first.param.to_id(), "vco[1].freq");
        assert_eq!(first.render, ParamRenderType::Text);
        assert_eq!((&first.enable, &first.label), (&None, &None));
        let ItemDef::Param(second) = &l.slots[0].items[1] else {
            panic!("{:?}", l.slots[0].items[1]);
        };
        assert_eq!(second.enable.as_ref().unwrap().to_id(), "patch[2].on");
        assert_eq!(second.label_mode, RenderableLabelMode::Below);
        assert_eq!(l.slots[1].width_units, 2.0);
        // Both ways to write the slots of a view.
        assert_eq!(l.views[0].slots, [["a", "m"]]);
        assert_eq!(l.views[1].slots, [vec!["a"], vec!["m", "a"]]);
        assert_eq!(l.start_view().unwrap().name, "Main");
    }

    #[test]
    fn wrong_files_are_rejected_with_a_useful_message() {
        let slot = |items: &str| format!("[[slots]]\nname=\"a\"\ntitle=\"A\"\nitems=[{items}]");
        for (text, message) in [
            (
                slot("{type=\"Param\",param=\"vco.0.freq\"}"),
                "parameter \"vco.0.freq\": '0.freq' is not snake_case",
            ),
            (slot("{type=\"Param\"}"), "Param needs the field `param`"),
            (
                slot("{type=\"Header\",text=\"a\",render=\"Text\"}"),
                "Header has no field `render`",
            ),
            (
                slot("{type=\"Param\",param=\"a.b\",rendr=\"Text\"}"),
                "unknown field `rendr`",
            ),
            (
                slot("{type=\"Param\",param=\"a.b\",render=\"Knob\"}"),
                "unknown variant `Knob`",
            ),
            (
                slot("") + "\n[[slots]]\nname=\"a\"\ntitle=\"B\"",
                "two slots named \"a\"",
            ),
            (
                slot("") + "\nwidth_units=0",
                "\"a\": size 0 is not a positive number",
            ),
            (
                slot("{type=\"Separator\"}") + "\ncustom=\"x\"",
                "slot \"a\" is custom and cannot have items",
            ),
            (
                "[[views]]\nname=\"v\"\nslots=\"a\"".to_string(),
                "list of slot names",
            ),
        ] {
            let error = Layout::from_toml(&text).unwrap_err().to_string();
            assert!(error.contains(message), "{error}\nexpected: {message}");
        }
    }

    #[test]
    fn an_error_points_to_the_item() {
        for (wrong, place) in [
            ("{ type = \"Param\", param = \"A.b\" }", "line 6"),
            (
                "{ type = \"Param\", param = \"a.b\", render = \"Knob\" }",
                "line 6",
            ),
            (
                "{ type = \"Param\", param = \"a.b\", lable = \"x\" }",
                "line 6",
            ),
            ("{ type = \"Param\" }", "item 2:"),
            ("{ type = \"Line\" }", "line 6"),
        ] {
            let text = format!(
                "[[slots]]\nname = \"a\"\ntitle = \"A\"\nitems = [\n  {{ type = \"EmptyLine\" }},\n  {wrong},\n]"
            );
            let error = Layout::from_toml(&text).unwrap_err().to_string();
            assert!(error.contains(place), "{error}");
        }
    }

    #[test]
    fn the_user_file_changes_the_default() {
        let dir = std::env::temp_dir().join(format!("srui_layout_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("layout.toml");

        // No file: the default, without errors.
        let (l, error) = Layout::load(DEFAULT, Some(&path)).unwrap();
        assert_eq!((&l, error), (&Layout::from_toml(DEFAULT).unwrap(), None));

        // A slot replaced, one added; views and default view stay.
        std::fs::write(
            &path,
            "[[slots]]\nname=\"a\"\ntitle=\"New\"\n[[slots]]\nname=\"b\"\ntitle=\"B\"",
        )
        .unwrap();
        let (l, error) = Layout::load(DEFAULT, Some(&path)).unwrap();
        assert_eq!(error, None);
        let titles: Vec<&str> = l.slots.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["New", "Matrix", "B"]);
        assert_eq!(l.views.len(), 2);

        // Views replaced all together.
        std::fs::write(&path, "[[views]]\nname=\"v\"\nslots=[\"a\"]").unwrap();
        let (l, _) = Layout::load(DEFAULT, Some(&path)).unwrap();
        assert_eq!(l.views.len(), 1);
        // "Main" is gone: the first view is shown.
        assert_eq!(l.start_view().unwrap().name, "v");

        // A wrong file: the default, and the error to log.
        std::fs::write(&path, "[[slots]]\nname=").unwrap();
        let (l, error) = Layout::load(DEFAULT, Some(&path)).unwrap();
        assert_eq!(l, Layout::from_toml(DEFAULT).unwrap());
        assert!(matches!(error, Some(LayoutError::Toml(_))), "{error:?}");
        std::fs::remove_dir_all(&dir).unwrap();

        // A wrong default is an error of the program.
        assert!(Layout::load("[[slots]]\nname=", None).is_err());
    }
}
