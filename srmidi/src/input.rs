// srmidi - MIDI controllers for the parameters of a plugin
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The messages of the controllers, turned into values.
//!
//! A knob has a position of its own: after the mouse, a preset or the start of
//! the program it is not where the parameter is. With the soft takeover it moves
//! nothing until it reaches the value or passes over it; from then on the
//! parameter follows it, until something else moves the parameter. A bool needs
//! none: it follows the button at once.

use srparams::{ParamKind, ParamReader, ParamRef, ParamWriter};

use crate::map::CcBinding;

/// How close to the value a knob takes it over, as a part of its travel
/// (srsynth's `takeover_threshold`).
const TAKEOVER: f32 = 0.03;

/// How far a parameter may be from the value written and still be there: a
/// float with a step rounds it.
const SAME: f32 = 0.002;

/// A control change received.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CcMessage<'a> {
    /// Name of the port, `None` if the source does not tell it: then the
    /// device of the bindings does not count.
    pub device: Option<&'a str>,
    /// 1 to 16.
    pub channel: u8,
    pub cc: u8,
    /// 0 to 127.
    pub value: u8,
}

/// The bindings and the state of their knobs.
#[derive(Debug, Default)]
pub struct CcInput {
    knobs: Vec<Knob>,
}

#[derive(Debug)]
struct Knob {
    device: Option<String>,
    channel: Option<u8>,
    cc: u8,
    param: ParamRef,
    /// Where the knob was, `None` before its first message.
    position: Option<f32>,
    /// The parameter follows the knob.
    follows: Option<Follows>,
    /// To be written at the end of the frame.
    pending: Option<f32>,
}

/// The audio thread applies a value some time after it is written: until then
/// the parameter may have any of the values from `low` to `high`.
#[derive(Debug, Clone, Copy)]
struct Follows {
    written: f32,
    low: f32,
    high: f32,
}

impl CcInput {
    pub(crate) fn push(&mut self, binding: &CcBinding, param: ParamRef) {
        self.knobs.push(Knob {
            device: binding.device.clone(),
            channel: binding.channel,
            cc: binding.cc,
            param,
            position: None,
            follows: None,
            pending: None,
        });
    }

    /// No controller moves anything.
    pub fn is_empty(&self) -> bool {
        self.knobs.is_empty()
    }

    /// To be called on every frame of the UI, with the messages arrived since
    /// the last one, also when there are none. Each parameter is written once
    /// at most, with the last value, inside a gesture. Returns whether something
    /// was written.
    pub fn frame<'a, P: ParamReader + ParamWriter>(
        &mut self,
        params: &P,
        messages: impl IntoIterator<Item = CcMessage<'a>>,
    ) -> bool {
        for knob in &mut self.knobs {
            knob.settle(params.normalized(knob.param));
        }
        for message in messages {
            if let Some(knob) = self.find(&message) {
                knob.turn(params, f32::from(message.value.min(127)) / 127.0);
            }
        }
        let mut written = false;
        for knob in &mut self.knobs {
            written |= knob.write(params);
        }
        written
    }

    /// The binding of a message: one that names the device comes before one for
    /// any device, then one that names the channel.
    fn find(&mut self, message: &CcMessage) -> Option<&mut Knob> {
        let matches = |knob: &&mut Knob| {
            knob.cc == message.cc
                && knob.channel.is_none_or(|c| c == message.channel)
                && match (&knob.device, message.device) {
                    (Some(wanted), Some(device)) => wanted == device,
                    _ => true,
                }
        };
        // The first of the equal ones, in the order of the file.
        self.knobs
            .iter_mut()
            .filter(matches)
            .min_by_key(|knob| (knob.device.is_none(), knob.channel.is_none()))
    }
}

impl Knob {
    /// The value at the start of a frame: the written one has arrived, is still
    /// on its way, or something else moved the parameter.
    fn settle(&mut self, value: f32) {
        self.follows = self.follows.and_then(|f| {
            if (value - f.written).abs() <= SAME {
                Some(Follows {
                    written: f.written,
                    low: f.written,
                    high: f.written,
                })
            } else {
                (f.low - SAME..=f.high + SAME).contains(&value).then_some(f)
            }
        });
    }

    fn turn(&mut self, params: &impl ParamReader, position: f32) {
        let before = self.position.replace(position);
        if params.kind(self.param) == ParamKind::Bool {
            self.pending = Some(position.round());
            return;
        }
        if self.follows.is_none() && self.pending.is_none() {
            let value = params.normalized(self.param);
            // Half a step: a value of a list is as wide as that.
            let steps = params.step_count(self.param);
            let near = steps.map_or(TAKEOVER, |n| TAKEOVER.max(0.5 / n.max(1) as f32));
            let passed = before.is_some_and(|b| (b - value) * (position - value) <= 0.0);
            if (position - value).abs() > near && !passed {
                return;
            }
        }
        self.pending = Some(position);
    }

    fn write<P: ParamReader + ParamWriter>(&mut self, params: &P) -> bool {
        let Some(position) = self.pending.take() else {
            return false;
        };
        // The value of the list nearest to the position.
        let target = match params.step_count(self.param) {
            Some(n) if n > 0 => (position * n as f32).round() / n as f32,
            _ => position,
        };
        let now = params.normalized(self.param);
        let (last, low, high) = match self.follows {
            Some(f) => (f.written, f.low, f.high),
            None => (now, now, now),
        };
        self.follows = Some(Follows {
            written: target,
            low: low.min(target),
            high: high.max(target),
        });
        if target == last {
            return false;
        }
        params.set_once(self.param, target);
        true
    }
}
