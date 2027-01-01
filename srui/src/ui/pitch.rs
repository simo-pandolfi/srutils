// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A frequency as a note, an octave and cents: what a toolkit shows of a
//! [`PitchView`] and what it writes.
//!
//! The parts are read from the parameters at every frame, so they also follow an
//! automation. Each one is in a parameter of its own, or is worked out from a
//! continuous parameter that holds the whole pitch on a [`PitchScale`]: then to
//! change a part is to write that parameter again.

use srparams::{ParamKind, ParamReader, ParamRef};

use super::view::{PitchPart, PitchPartKind, PitchView};

/// From C, as a host writes them.
pub const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Farthest from the note: at 50 the nearest note is another one.
const MAX_CENTS: f32 = 49.9;
/// Below this a pitch is its note: the rounding of a parameter is smaller.
const EXACT_CENTS: f32 = 0.01;

/// The nearest MIDI note (60 = C4) and what is left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pitch {
    pub note: i32,
    pub cents: f32,
}

impl Pitch {
    /// As in the names of the notes: 4 for the MIDI note 60.
    pub fn octave(self) -> i32 {
        self.note.div_euclid(12) - 1
    }

    /// From 0, C.
    pub fn step(self) -> usize {
        self.note.rem_euclid(12) as usize
    }

    pub fn is_exact(self) -> bool {
        self.cents.abs() < EXACT_CENTS
    }

    pub fn exact(self) -> Self {
        Self { cents: 0.0, ..self }
    }

    /// The same note, `delta` cents away from here.
    pub fn moved(self, delta: f32) -> Self {
        let cents = (self.cents + delta).clamp(-MAX_CENTS, MAX_CENTS);
        Self { cents, ..self }
    }
}

/// The pitches of a continuous parameter: a line from a MIDI note at 0, with
/// its fraction, over `span` semitones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchScale {
    pub first: f32,
    pub span: f32,
}

impl PitchScale {
    /// Of a normalized value.
    pub fn pitch(self, normalized: f32) -> Pitch {
        let pitch = self.first + self.span * normalized;
        let note = pitch.round();
        Pitch {
            note: note as i32,
            cents: (pitch - note) * 100.0,
        }
    }

    /// The normalized value; out of 0..=1 for a pitch beyond the ends.
    pub fn normalized(self, p: Pitch) -> f32 {
        (p.note as f32 + p.cents / 100.0 - self.first) / self.span
    }

    fn holds(self, p: &Pitch) -> bool {
        (0.0..=1.0).contains(&self.normalized(*p))
    }

    /// The exact notes in the octave of `p`.
    fn notes(self, p: Pitch) -> impl Iterator<Item = Pitch> {
        let first = p.note - p.step() as i32;
        let note = move |i| Pitch {
            note: first + i,
            cents: 0.0,
        };
        (0..12).map(note).filter(move |p| self.holds(p))
    }

    /// The same note and cents in every octave.
    fn octaves(self, p: Pitch) -> impl Iterator<Item = Pitch> {
        let step = p.step() as i32;
        let first = (self.first / 12.0).floor() as i32;
        let last = ((self.first + self.span) / 12.0).ceil() as i32;
        let in_octave = move |i| Pitch {
            note: i * 12 + step,
            ..p
        };
        (first..=last).map(in_octave).filter(move |p| self.holds(p))
    }
}

/// The note or the octave, as a list of choices.
#[derive(Debug, Clone, PartialEq)]
pub struct PitchField {
    /// The one to write.
    pub param: ParamRef,
    pub choices: Vec<PitchChoice>,
    /// Index in `choices`.
    pub current: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PitchChoice {
    pub text: String,
    /// For a narrow place.
    pub short: String,
    /// What to write in the parameter for it.
    pub normalized: f32,
}

impl PitchField {
    /// The choice in use; `None` for a value that is not in the list.
    pub fn shown(&self) -> Option<&PitchChoice> {
        self.choices.get(self.current?)
    }
}

impl PitchView {
    /// The notes of the octave; for a parameter of its own, a transposition of
    /// what is played, each with its interval in semitones: "G +7".
    pub fn note_field(&self, params: &impl ParamReader) -> Option<PitchField> {
        let part = self.note.as_ref()?;
        let interval = |i: usize, text: &str| (format!("{text} +{i}"), format!("+{i}"));
        own_choices(part, params, interval).or_else(|| {
            let (scale, pitch) = scaled(part, params)?;
            let name = |p: Pitch| self.names[p.step()].clone();
            Some(on_scale(part, scale, pitch, scale.notes(pitch), name))
        })
    }

    pub fn octave_field(&self, params: &impl ParamReader) -> Option<PitchField> {
        let part = self.octave.as_ref()?;
        let plain = |_, text: &str| (text.to_string(), text.to_string());
        own_choices(part, params, plain).or_else(|| {
            let (scale, pitch) = scaled(part, params)?;
            let name = |p: Pitch| p.octave().to_string();
            Some(on_scale(part, scale, pitch, scale.octaves(pitch), name))
        })
    }

    /// "+12 c"; the text of the parameter if it holds nothing but cents.
    pub fn cents_text(&self, params: &impl ParamReader) -> Option<String> {
        let part = self.cents.as_ref()?;
        Some(match scaled(part, params) {
            Some((_, pitch)) => cents_text(pitch.cents),
            None => params.text(part.param),
        })
    }
}

/// Cents for a key, and with the fine one.
const KEY_CENTS: f32 = 5.0;
const KEY_CENTS_FINE: f32 = 1.0;

impl PitchScale {
    /// The value of a continuous parameter after a key on one of its parts: the
    /// next exact note, in the next octave too; the next octave with the same
    /// note and cents; the next multiple of 5 cents, or of 1 if `fine`. `None`
    /// beyond the ends.
    pub(super) fn stepped(
        self,
        kind: PitchPartKind,
        normalized: f32,
        up: bool,
        fine: bool,
    ) -> Option<f32> {
        let now = self.pitch(normalized);
        let sign = if up { 1 } else { -1 };
        let next = match kind {
            PitchPartKind::Note => Pitch {
                note: now.note + sign,
                cents: 0.0,
            },
            PitchPartKind::Octave => Pitch {
                note: now.note + 12 * sign,
                ..now
            },
            PitchPartKind::Cents => {
                let step = if fine { KEY_CENTS_FINE } else { KEY_CENTS };
                let cents = ((now.cents / step).round() + sign as f32) * step;
                now.exact().moved(cents)
            }
        };
        self.holds(&next).then(|| self.normalized(next))
    }
}

/// With the sign, rounded.
pub fn cents_text(cents: f32) -> String {
    format!("{:+} c", cents.round() as i32)
}

/// The choices of a part that is a parameter of its own.
fn own_choices(
    part: &PitchPart,
    params: &impl ParamReader,
    texts: impl Fn(usize, &str) -> (String, String),
) -> Option<PitchField> {
    if params.kind(part.param) != ParamKind::Enum {
        return None;
    }
    let steps = part.choices.len().saturating_sub(1).max(1) as f32;
    let choices = part.choices.iter().enumerate().map(|(i, choice)| {
        let (text, short) = texts(i, &choice.text);
        PitchChoice {
            text,
            short,
            normalized: i as f32 / steps,
        }
    });
    Some(PitchField {
        param: part.param,
        choices: choices.collect(),
        current: Some((params.normalized(part.param) * steps).round() as usize),
    })
}

/// The pitch of a part that is in a continuous parameter.
fn scaled(part: &PitchPart, params: &impl ParamReader) -> Option<(PitchScale, Pitch)> {
    let scale = part.scale?;
    Some((scale, scale.pitch(params.normalized(part.param))))
}

fn on_scale(
    part: &PitchPart,
    scale: PitchScale,
    now: Pitch,
    pitches: impl Iterator<Item = Pitch>,
    name: impl Fn(Pitch) -> String,
) -> PitchField {
    let mut current = None;
    let choices = pitches.enumerate().map(|(i, p)| {
        if p.note == now.note {
            current = Some(i);
        }
        let text = name(p);
        PitchChoice {
            short: text.clone(),
            text,
            normalized: scale.normalized(p).clamp(0.0, 1.0),
        }
    });
    let choices = choices.collect();
    PitchField {
        param: part.param,
        choices,
        current,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 12.98 Hz to 19.91 kHz, G#-1 to D#10.
    const GRID: PitchScale = PitchScale {
        first: 8.0,
        span: 127.0,
    };

    fn at(hz: f32) -> Pitch {
        let note = 69.0 + 12.0 * (hz / 440.0).log2();
        GRID.pitch((note - GRID.first) / GRID.span)
    }

    #[test]
    fn a_value_is_a_note_and_back() {
        for (hz, octave, step, cents) in [
            (523.251, 5, 0, 0.0),
            (600.0, 5, 2, 36.9),
            (783.991, 5, 7, 0.0),
            (261.626, 4, 0, 0.0),
        ] {
            let p = at(hz);
            assert_eq!((p.octave(), p.step()), (octave, step), "{hz}");
            assert!((p.cents - cents).abs() < 0.1, "{hz}: {p:?}");
            assert_eq!(GRID.pitch(GRID.normalized(p)).note, p.note);
        }
    }

    #[test]
    fn an_octave_keeps_the_rest_and_a_note_is_exact() {
        let p = at(600.0);
        let up = GRID.octaves(p).find(|o| o.octave() == 6).unwrap();
        assert_eq!((up.step(), up.cents), (p.step(), p.cents));
        let sol = GRID.notes(p).find(|n| n.step() == 7).unwrap();
        // Also after the rounding of the parameter.
        assert!(GRID.pitch(GRID.normalized(sol)).is_exact() && !p.is_exact());
    }

    /// The lists stop at the ends of the scale.
    #[test]
    fn the_choices_stay_on_the_scale() {
        for end in [0.0, 1.0] {
            let p = GRID.pitch(end);
            let notes: Vec<Pitch> = GRID.notes(p).collect();
            let octaves: Vec<Pitch> = GRID.octaves(p).collect();
            assert!(notes.contains(&p) && octaves.contains(&p), "{p:?}");
            assert!(notes.iter().chain(&octaves).all(|p| GRID.holds(p)));
            assert_eq!(notes.len(), 4);
        }
        assert_eq!(GRID.octaves(at(523.251)).count(), 11);
    }

    #[test]
    fn the_cents_stay_on_their_note() {
        let p = at(523.251);
        for delta in [80.0, -80.0] {
            let moved = GRID.pitch(GRID.normalized(p.moved(delta)));
            assert_eq!(moved.note, p.note, "{moved:?}");
        }
    }
}
