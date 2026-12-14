// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The parameters of a plugin, by key.
//!
//! A [`ParamTable`] is built once, when the editor opens or the terminal UI
//! starts, from the plugin library's list of (id, handle). Lookups by key
//! happen when a view is laid out; drawing and writing use the dense
//! [`ParamRef`], with no search.

use std::collections::HashMap;
use std::fmt;

use crate::key::{KeyError, ParamKey};

/// A parameter of a [`ParamTable`]: its position in the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParamRef(u16);

impl ParamRef {
    /// Position in the table, `0..len()`.
    pub fn position(self) -> usize {
        usize::from(self.0)
    }
}

/// Why a table cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableError {
    /// An id outside the convention.
    BadId(String, KeyError),
    /// The same id twice.
    Duplicate(String),
    /// More parameters than a [`ParamRef`] can address.
    TooMany(usize),
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::BadId(id, e) => write!(f, "parameter id '{id}': {e}"),
            TableError::Duplicate(id) => write!(f, "parameter id '{id}' appears twice"),
            TableError::TooMany(n) => write!(f, "{n} parameters, at most {}", u16::MAX),
        }
    }
}

impl std::error::Error for TableError {}

/// Keys and handles of a plugin's parameters, in the library's order.
#[derive(Debug, Clone)]
pub struct ParamTable<H> {
    keys: Vec<ParamKey>,
    handles: Vec<H>,
    by_key: HashMap<ParamKey, ParamRef>,
}

impl<H> ParamTable<H> {
    /// The table of `entries` (id, handle). Every id must follow the
    /// convention and appear once.
    pub fn from_entries<S: AsRef<str>>(
        entries: impl IntoIterator<Item = (S, H)>,
    ) -> Result<Self, TableError> {
        let mut keys = Vec::new();
        let mut handles = Vec::new();
        let mut by_key = HashMap::new();
        for (id, handle) in entries {
            let id = id.as_ref();
            let key = ParamKey::parse(id).map_err(|e| TableError::BadId(id.to_string(), e))?;
            let position =
                u16::try_from(keys.len()).map_err(|_| TableError::TooMany(keys.len() + 1))?;
            if by_key.insert(key.clone(), ParamRef(position)).is_some() {
                return Err(TableError::Duplicate(id.to_string()));
            }
            keys.push(key);
            handles.push(handle);
        }
        Ok(Self {
            keys,
            handles,
            by_key,
        })
    }

    /// The parameter of `key`, if the plugin has it.
    pub fn get(&self, key: &ParamKey) -> Option<ParamRef> {
        self.by_key.get(key).copied()
    }

    /// The parameter of `id`, if valid and present.
    pub fn get_id(&self, id: &str) -> Option<ParamRef> {
        ParamKey::parse(id).ok().and_then(|k| self.get(&k))
    }

    pub fn key(&self, p: ParamRef) -> &ParamKey {
        &self.keys[p.position()]
    }

    pub fn handle(&self, p: ParamRef) -> &H {
        &self.handles[p.position()]
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Every parameter, in the library's order.
    pub fn refs(&self) -> impl Iterator<Item = ParamRef> + '_ {
        (0..self.keys.len()).map(|i| ParamRef(i as u16))
    }

    /// The parameters of one module instance, in the library's order.
    pub fn module<'a>(&'a self, module: &'a str, index: u8) -> impl Iterator<Item = ParamRef> + 'a {
        self.refs().filter(move |p| {
            let k = self.key(*p);
            k.module() == module && k.index() == index
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookups_by_key_and_by_module() {
        let t = ParamTable::from_entries([
            ("seq.on", 'a'),
            ("pe78tonal[1].vr4", 'b'),
            ("pe78tonal[2].vr4", 'c'),
            ("pe78tonal[1].level", 'd'),
        ])
        .unwrap();
        let p = t.get_id("pe78tonal[2].vr4").unwrap();
        assert_eq!(*t.handle(p), 'c');
        assert_eq!(t.key(p).to_id(), "pe78tonal[2].vr4");
        let tonal1: Vec<char> = t.module("pe78tonal", 1).map(|p| *t.handle(p)).collect();
        assert_eq!(tonal1, ['b', 'd']);
        assert!(t.get_id("seq.off").is_none());
        assert!(t.get_id("not an id").is_none());
    }

    #[test]
    fn bad_tables_are_rejected() {
        assert!(matches!(
            ParamTable::from_entries([("seq_on", ())]),
            Err(TableError::BadId(..))
        ));
        assert_eq!(
            ParamTable::from_entries([("seq.on", ()), ("seq.on", ())]).unwrap_err(),
            TableError::Duplicate("seq.on".into())
        );
    }
}
