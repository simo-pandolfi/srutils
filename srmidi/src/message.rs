// srmidi - MIDI controllers for the parameters of a plugin
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The messages of a MIDI port that a program uses.

/// A note or a control change; channels from 1 to 16.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    NoteOn {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    /// Also a note-on with velocity 0, as many keyboards send it.
    NoteOff {
        channel: u8,
        note: u8,
    },
    Cc {
        channel: u8,
        cc: u8,
        value: u8,
    },
}

impl Message {
    /// Reads the bytes of one message; `None` for the other ones and for
    /// incomplete ones.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let &[status, first, second, ..] = bytes else {
            return None;
        };
        if first > 127 || second > 127 {
            return None;
        }
        let channel = (status & 0x0F) + 1;
        match (status & 0xF0, second) {
            (0x80, _) | (0x90, 0) => Some(Self::NoteOff {
                channel,
                note: first,
            }),
            (0x90, velocity) => Some(Self::NoteOn {
                channel,
                note: first,
                velocity,
            }),
            (0xB0, value) => Some(Self::Cc {
                channel,
                cc: first,
                value,
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_and_control_changes_are_read() {
        let on = Message::NoteOn {
            channel: 10,
            note: 36,
            velocity: 100,
        };
        let off = Message::NoteOff {
            channel: 1,
            note: 60,
        };
        let cc = Message::Cc {
            channel: 1,
            cc: 70,
            value: 127,
        };
        assert_eq!(Message::parse(&[0x99, 36, 100]), Some(on));
        assert_eq!(Message::parse(&[0x80, 60, 64]), Some(off));
        assert_eq!(Message::parse(&[0x90, 60, 0]), Some(off));
        assert_eq!(Message::parse(&[0xB0, 70, 127]), Some(cc));
    }

    #[test]
    fn the_rest_is_left_out() {
        // Program change, pitch bend, clock, active sensing, system exclusive,
        // nothing, cut short, not data.
        let others: [&[u8]; 8] = [
            &[0xC0, 1],
            &[0xE0, 0, 64],
            &[0xF8],
            &[0xFE],
            &[0xF0, 1, 2, 0xF7],
            &[],
            &[0x90, 60],
            &[0x90, 60, 200],
        ];
        for bytes in others {
            assert_eq!(Message::parse(bytes), None, "{bytes:?}");
        }
    }
}
