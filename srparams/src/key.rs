// srparams - parameter keys and neutral parameter interfaces
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The key of a parameter and its id convention (plan 03, D27-C).
//!
//! A key is (module, index, name):
//! - `module` and `name`: snake_case, `[a-z][a-z0-9_]*`;
//! - `index`: the instance number, from 1, for a module with several
//!   instances; 0 for a module with one instance.
//!
//! Its id, the string the plugin library and the host's saved projects use:
//!
//! | key                     | id                   |
//! |-------------------------|----------------------|
//! | (`vco`, 1, `waveform`)  | `vco[1].waveform`    |
//! | (`vcf_ladder`, 0, `cutoff`) | `vcf_ladder.cutoff` |
//!
//! The index is the instance number, as in names and layouts; code that keeps
//! the instances in an array converts it once with
//! [`ParamKey::array_position`] (`index - 1`).

use std::fmt;

/// The key of a parameter: module, instance index (0: single instance), name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParamKey {
    module: String,
    index: u8,
    name: String,
}

/// Why an id or a key is not valid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// No `.` between module and name.
    MissingDot,
    /// Module or name empty, or with characters outside `[a-z0-9_]`, or not
    /// starting with a letter.
    BadPart(String),
    /// Index not a number from 1 to 255 without leading zeros (`[0]` is not
    /// written: a single-instance module has no brackets).
    BadIndex(String),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::MissingDot => write!(f, "no '.' between module and name"),
            KeyError::BadPart(p) => write!(f, "'{p}' is not snake_case ([a-z][a-z0-9_]*)"),
            KeyError::BadIndex(i) => write!(f, "index '{i}' is not a number from 1 to 255"),
        }
    }
}

impl std::error::Error for KeyError {}

/// `s` is a valid module or name: `[a-z][a-z0-9_]*`. `const`, for the keys
/// written in the code ([`StaticKey`](crate::StaticKey)).
pub(crate) const fn valid_part(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !b[0].is_ascii_lowercase() {
        return false;
    }
    let mut i = 1;
    while i < b.len() {
        let c = b[i];
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
            return false;
        }
        i += 1;
    }
    true
}

/// The id of (module, index, name), without checks: `module.name`, or
/// `module[index].name` for `index > 0`. The one place where the convention
/// becomes a string; generated code uses it too.
pub fn param_id(module: &str, index: u8, name: &str) -> String {
    if index == 0 {
        format!("{module}.{name}")
    } else {
        format!("{module}[{index}].{name}")
    }
}

fn check_part(s: &str) -> Result<(), KeyError> {
    if valid_part(s) {
        Ok(())
    } else {
        Err(KeyError::BadPart(s.to_string()))
    }
}

impl ParamKey {
    /// A key from its parts, checked.
    pub fn new(module: &str, index: u8, name: &str) -> Result<Self, KeyError> {
        check_part(module)?;
        check_part(name)?;
        Ok(Self {
            module: module.to_string(),
            index,
            name: name.to_string(),
        })
    }

    /// The key of `id`: `module.name` or `module[index].name`.
    pub fn parse(id: &str) -> Result<Self, KeyError> {
        let (head, name) = id.split_once('.').ok_or(KeyError::MissingDot)?;
        let (module, index) = match head.split_once('[') {
            None => (head, 0),
            Some((module, rest)) => {
                let digits = rest
                    .strip_suffix(']')
                    .ok_or_else(|| KeyError::BadIndex(rest.to_string()))?;
                let ok = !digits.is_empty()
                    && !digits.starts_with('0')
                    && digits.chars().all(|c| c.is_ascii_digit());
                let index = ok
                    .then(|| digits.parse::<u8>().ok())
                    .flatten()
                    .ok_or_else(|| KeyError::BadIndex(digits.to_string()))?;
                (module, index)
            }
        };
        Self::new(module, index, name)
    }

    /// The id of the key (the inverse of [`ParamKey::parse`]).
    pub fn to_id(&self) -> String {
        param_id(&self.module, self.index, &self.name)
    }

    /// A key from parts already checked (a [`StaticKey`](crate::StaticKey)).
    pub(crate) fn from_checked(module: &str, index: u8, name: &str) -> Self {
        Self {
            module: module.to_string(),
            index,
            name: name.to_string(),
        }
    }

    pub fn module(&self) -> &str {
        &self.module
    }

    /// Instance number, from 1; 0 for a single-instance module.
    pub fn index(&self) -> u8 {
        self.index
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Position of the instance in an array of instances (`index - 1`);
    /// `None` for a single-instance module. The one place where the instance
    /// number becomes an array position.
    pub fn array_position(&self) -> Option<usize> {
        (self.index > 0).then(|| usize::from(self.index) - 1)
    }
}

impl fmt::Display for ParamKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_id())
    }
}

impl std::str::FromStr for ParamKey {
    type Err = KeyError;

    fn from_str(s: &str) -> Result<Self, KeyError> {
        Self::parse(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for (id, module, index, name) in [
            ("vco[1].waveform", "vco", 1, "waveform"),
            ("lfo[2].base_pw", "lfo", 2, "base_pw"),
            ("vcf_ladder.cutoff", "vcf_ladder", 0, "cutoff"),
            ("pe78tonal[5].vr4", "pe78tonal", 5, "vr4"),
            ("pe78noise.vr9", "pe78noise", 0, "vr9"),
            ("seq.on", "seq", 0, "on"),
            ("m[255].x", "m", 255, "x"),
        ] {
            let key = ParamKey::parse(id).unwrap();
            assert_eq!(
                (key.module(), key.index(), key.name()),
                (module, index, name)
            );
            assert_eq!(key.to_id(), id);
            assert_eq!(ParamKey::new(module, index, name).unwrap(), key);
        }
    }

    #[test]
    fn array_position_is_index_minus_one() {
        assert_eq!(
            ParamKey::parse("pe78tonal[1].vr4")
                .unwrap()
                .array_position(),
            Some(0)
        );
        assert_eq!(
            ParamKey::parse("pe78tonal[5].vr4")
                .unwrap()
                .array_position(),
            Some(4)
        );
        assert_eq!(ParamKey::parse("seq.on").unwrap().array_position(), None);
    }

    #[test]
    fn bad_ids_are_rejected() {
        use KeyError::*;
        for (id, err) in [
            ("seq_on", MissingDot),
            ("vco[0].waveform", BadIndex("0".into())),
            ("vco[01].waveform", BadIndex("01".into())),
            ("vco[256].waveform", BadIndex("256".into())),
            ("vco[].waveform", BadIndex("".into())),
            ("vco[1.waveform", BadIndex("1".into())),
            ("vco[x].waveform", BadIndex("x".into())),
            ("Vco[1].waveform", BadPart("Vco".into())),
            ("vco[1].BasePw", BadPart("BasePw".into())),
            ("1vco.x", BadPart("1vco".into())),
            (".x", BadPart("".into())),
            ("vco.", BadPart("".into())),
            ("vco.a.b", BadPart("a.b".into())),
            ("vco[1]x.y", BadIndex("1]x".into())),
        ] {
            assert_eq!(ParamKey::parse(id), Err(err), "{id}");
        }
    }
}
