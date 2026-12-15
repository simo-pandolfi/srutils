// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Adapter over nice-plug (feature `nice-plug`).
//!
//! [`NiceParamTable`] keeps the plugin's parameters alive (`Arc<dyn Params>`)
//! together with the table of their keys, so the `ParamPtr`s in the table
//! stay valid as long as the table does. It reads parameters by itself;
//! [`NiceParamTable::access`] adds a `ParamSetter` and gives an object that
//! also writes them, through the host's gestures.
//!
//! This is the only module of the crate that names nice-plug: changing plugin
//! library means writing another adapter.

use std::sync::Arc;

use nice_plug::context::gui::ParamSetter;
use nice_plug::params::enums::EnumParamInner;
use nice_plug::params::internals::ParamPtr;
use nice_plug::params::{BoolParam, FloatParam, IntParam, ParamFlags, Params};

use crate::access::{ParamKind, ParamReader, ParamWriter};
use crate::key::ParamKey;
use crate::table::{ParamRef, ParamTable, TableError};

/// A parameter of the table with its nice-plug type, borrowed from the table:
/// the widgets that take `P: Param` use it without `unsafe`. An `EnumParam<T>`
/// arrives without its `T`, as nice-plug keeps it behind `ParamPtr`.
#[derive(Clone, Copy)]
pub enum NiceParam<'a> {
    Float(&'a FloatParam),
    Int(&'a IntParam),
    Bool(&'a BoolParam),
    Enum(&'a EnumParamInner),
}

/// A plugin's parameters by key.
pub struct NiceParamTable {
    // Owns the parameters the pointers of `table` point to.
    _params: Arc<dyn Params>,
    table: ParamTable<ParamPtr>,
}

impl NiceParamTable {
    /// The table of `params`, from its `param_map()`. Fails if an id is
    /// outside the convention or repeated.
    pub fn new(params: Arc<dyn Params>) -> Result<Self, TableError> {
        let table = ParamTable::from_entries(
            params
                .param_map()
                .into_iter()
                .map(|(id, ptr, _group)| (id, ptr)),
        )?;
        Ok(Self {
            _params: params,
            table,
        })
    }

    /// Keys and handles.
    pub fn table(&self) -> &ParamTable<ParamPtr> {
        &self.table
    }

    /// The parameter of `key`, if the plugin has it.
    pub fn get(&self, key: &ParamKey) -> Option<ParamRef> {
        self.table.get(key)
    }

    /// The parameter of `id`, if valid and present.
    pub fn get_id(&self, id: &str) -> Option<ParamRef> {
        self.table.get_id(id)
    }

    /// The nice-plug pointer of `p`, for widgets not yet on the neutral
    /// interfaces.
    pub fn ptr(&self, p: ParamRef) -> ParamPtr {
        *self.table.handle(p)
    }

    /// The parameter `p` with its type, valid as long as the table.
    pub fn param(&self, p: ParamRef) -> NiceParam<'_> {
        // SAFETY: the pointers come from `param_map()` of `_params`, which the
        // table owns; the references borrow the table, so they cannot outlive
        // the parameters.
        unsafe {
            match self.ptr(p) {
                ParamPtr::FloatParam(f) => NiceParam::Float(&*f),
                ParamPtr::IntParam(i) => NiceParam::Int(&*i),
                ParamPtr::BoolParam(b) => NiceParam::Bool(&*b),
                ParamPtr::EnumParam(e) => NiceParam::Enum(&*e),
            }
        }
    }

    /// Reading and writing through `setter` (the editor's, for this frame).
    pub fn access<'a>(&'a self, setter: &'a ParamSetter<'a>) -> NiceParams<'a> {
        NiceParams {
            table: self,
            setter,
        }
    }
}

// SAFETY, for every `unsafe` block below: the pointers come from the
// `param_map()` of `_params`, which this table keeps alive.
impl ParamReader for NiceParamTable {
    fn find(&self, key: &ParamKey) -> Option<ParamRef> {
        self.get(key)
    }

    fn kind(&self, p: ParamRef) -> ParamKind {
        match self.param(p) {
            NiceParam::Float(_) => ParamKind::Float,
            NiceParam::Int(_) => ParamKind::Int,
            NiceParam::Bool(_) => ParamKind::Bool,
            NiceParam::Enum(_) => ParamKind::Enum,
        }
    }

    fn normalized(&self, p: ParamRef) -> f32 {
        unsafe { self.ptr(p).unmodulated_normalized_value() }
    }

    fn default_normalized(&self, p: ParamRef) -> f32 {
        unsafe { self.ptr(p).default_normalized_value() }
    }

    fn step_count(&self, p: ParamRef) -> Option<usize> {
        unsafe { self.ptr(p).step_count() }
    }

    fn step_from(&self, p: ParamRef, from: f32, next: bool, finer: bool) -> f32 {
        let ptr = self.ptr(p);
        unsafe {
            if next {
                ptr.next_normalized_step(from, finer)
            } else {
                ptr.previous_normalized_step(from, finer)
            }
        }
    }

    fn text(&self, p: ParamRef) -> String {
        self.text_of(p, self.normalized(p))
    }

    fn text_of(&self, p: ParamRef, normalized: f32) -> String {
        unsafe { self.ptr(p).normalized_value_to_string(normalized, true) }
    }

    fn name(&self, p: ParamRef) -> &str {
        unsafe { self.table.handle(p).name() }
    }

    fn is_hidden(&self, p: ParamRef) -> bool {
        unsafe { self.ptr(p).flags() }.contains(ParamFlags::HIDDEN)
    }
}

/// Reading and writing a plugin's parameters for one frame.
pub struct NiceParams<'a> {
    table: &'a NiceParamTable,
    setter: &'a ParamSetter<'a>,
}

impl ParamReader for NiceParams<'_> {
    fn find(&self, key: &ParamKey) -> Option<ParamRef> {
        self.table.find(key)
    }

    fn kind(&self, p: ParamRef) -> ParamKind {
        self.table.kind(p)
    }

    fn normalized(&self, p: ParamRef) -> f32 {
        self.table.normalized(p)
    }

    fn default_normalized(&self, p: ParamRef) -> f32 {
        self.table.default_normalized(p)
    }

    fn step_count(&self, p: ParamRef) -> Option<usize> {
        self.table.step_count(p)
    }

    fn step_from(&self, p: ParamRef, from: f32, next: bool, finer: bool) -> f32 {
        self.table.step_from(p, from, next, finer)
    }

    fn text(&self, p: ParamRef) -> String {
        self.table.text(p)
    }

    fn text_of(&self, p: ParamRef, normalized: f32) -> String {
        self.table.text_of(p, normalized)
    }

    fn name(&self, p: ParamRef) -> &str {
        self.table.name(p)
    }

    fn is_hidden(&self, p: ParamRef) -> bool {
        self.table.is_hidden(p)
    }
}

// SAFETY: as above; the host's context expects these calls on the GUI
// thread, where the editor uses this object.
impl ParamWriter for NiceParams<'_> {
    fn begin(&self, p: ParamRef) {
        unsafe {
            self.setter
                .raw_context
                .raw_begin_set_parameter(self.table.ptr(p))
        }
    }

    fn set_normalized(&self, p: ParamRef, normalized: f32) {
        unsafe {
            self.setter
                .raw_context
                .raw_set_parameter_normalized(self.table.ptr(p), normalized)
        }
    }

    fn end(&self, p: ParamRef) {
        unsafe {
            self.setter
                .raw_context
                .raw_end_set_parameter(self.table.ptr(p))
        }
    }
}
