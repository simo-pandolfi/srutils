// srmidi - MIDI controllers for the parameters of a plugin
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The map from control changes to parameters, read from TOML:
//!
//! ```
//! let map = srmidi::CcMap::from_toml(
//!     r#"
//!     [[cc]]
//!     device = "LPD8 mk2"     # optional: without it, any device
//!     channel = 1             # 1 to 16, optional: without it, any channel
//!     cc = 70                 # 0 to 127
//!     param = "master.level"
//!     "#,
//! )
//! .unwrap();
//! assert_eq!(map.bindings().len(), 1);
//! ```
//!
//! A pad or a pedal can be the Shift of the controllers: while it is held, a knob
//! moves its parameter by a tenth of its turn, without a jump.
//!
//! ```toml
//! [shift]
//! device = "LPD8 mk2"         # optional, as the channel
//! channel = 10
//! cc = 19
//! ```
//!
//! Channels are counted from 1, as controllers and DAWs show them (srsynth's
//! file counts from 0).

use std::fmt;

use serde::Deserialize;
use srparams::{ParamKey, ParamReader};

use crate::input::CcInput;

/// A control change and its parameter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcBinding {
    /// Name of the MIDI port, `None` for any. It counts only where the source
    /// of the messages knows it.
    pub device: Option<String>,
    /// 1 to 16, `None` for any.
    pub channel: Option<u8>,
    pub cc: u8,
    /// Id of the parameter, such as `pe78tonal[1].level`.
    pub param: String,
}

/// The control change that is the Shift of the controllers: held over 0.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CcShift {
    /// As in [`CcBinding`].
    pub device: Option<String>,
    pub channel: Option<u8>,
    pub cc: u8,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    shift: Option<CcShift>,
    #[serde(default)]
    cc: Vec<CcBinding>,
}

/// The controller map; [`CcMap::default`] has no bindings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CcMap {
    shift: Option<CcShift>,
    bindings: Vec<CcBinding>,
}

/// What is wrong in a map file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CcMapError {
    /// Not TOML, an unknown field, a missing one or one of another type.
    Toml(String),
    /// The channel is not from 1 to 16.
    Channel { param: String, channel: u8 },
    /// The controller number is over 127.
    Cc { param: String, cc: u8 },
    /// The same device, channel and controller for two parameters.
    Twice { first: String, second: String },
}

impl fmt::Display for CcMapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(e) => write!(f, "{e}"),
            Self::Channel { param, channel } => {
                write!(f, "{param}: channel {channel} is not from 1 to 16")
            }
            Self::Cc { param, cc } => write!(f, "{param}: cc {cc} is over 127"),
            Self::Twice { first, second } => {
                write!(
                    f,
                    "{first} and {second} have the same device, channel and cc"
                )
            }
        }
    }
}

impl std::error::Error for CcMapError {}

impl CcMap {
    pub fn from_toml(text: &str) -> Result<Self, CcMapError> {
        let file: File = toml::from_str(text).map_err(|e| CcMapError::Toml(e.to_string()))?;
        let bindings = file.cc;
        if let Some(shift) = &file.shift {
            let param = "shift".to_string();
            if let Some(channel) = shift.channel.filter(|c| !(1..=16).contains(c)) {
                return Err(CcMapError::Channel { param, channel });
            }
            if shift.cc > 127 {
                return Err(CcMapError::Cc {
                    param,
                    cc: shift.cc,
                });
            }
            let same = |b: &&CcBinding| {
                (&b.device, b.channel, b.cc) == (&shift.device, shift.channel, shift.cc)
            };
            if let Some(b) = bindings.iter().find(same) {
                return Err(CcMapError::Twice {
                    first: param,
                    second: b.param.clone(),
                });
            }
        }
        for (i, b) in bindings.iter().enumerate() {
            let param = b.param.clone();
            if let Some(channel) = b.channel.filter(|c| !(1..=16).contains(c)) {
                return Err(CcMapError::Channel { param, channel });
            }
            if b.cc > 127 {
                return Err(CcMapError::Cc { param, cc: b.cc });
            }
            let source = |b: &CcBinding| (b.device.clone(), b.channel, b.cc);
            if let Some(first) = bindings[..i].iter().find(|o| source(o) == source(b)) {
                return Err(CcMapError::Twice {
                    first: first.param.clone(),
                    second: param,
                });
            }
        }
        Ok(Self {
            shift: file.shift,
            bindings,
        })
    }

    pub fn bindings(&self) -> &[CcBinding] {
        &self.bindings
    }

    pub fn shift(&self) -> Option<&CcShift> {
        self.shift.as_ref()
    }

    /// Binds the map to the parameters. A binding whose parameter does not
    /// exist is left out: its id is in the second value.
    pub fn bind(&self, params: &impl ParamReader) -> (CcInput, Vec<String>) {
        let mut input = CcInput::new(self.shift.clone());
        let mut unknown = Vec::new();
        for binding in &self.bindings {
            let key = binding.param.parse::<ParamKey>().ok();
            match key.and_then(|key| params.find(&key)) {
                Some(p) => input.push(binding, p),
                None => unknown.push(binding.param.clone()),
            }
        }
        (input, unknown)
    }
}
