// srmidi - MIDI controllers for the parameters of a plugin
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! All the MIDI inputs of the computer at once (srsynth's `MidiManager`), for
//! the programs without a DAW: a keyboard for the notes and a controller for the
//! knobs, each known by its name.
//!
//! On Windows a port is usually opened by one program at a time: one that is
//! taken is left out, the others work. The inputs are those connected when the
//! program opens them; one connected later needs the program to start again.

use std::fmt;
use std::sync::Arc;

use midir::{Ignore, MidiInput, MidiInputConnection};

use crate::message::Message;

/// The open inputs; they close when it is dropped.
pub struct MidiPorts {
    names: Vec<String>,
    _connections: Vec<MidiInputConnection<()>>,
}

/// An input that could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortError {
    /// Its name, or `None` if the MIDI system of the computer does not answer.
    pub port: Option<String>,
    pub reason: String,
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.port {
            Some(port) => write!(f, "{port}: {}", self.reason),
            None => write!(f, "MIDI not available: {}", self.reason),
        }
    }
}

impl MidiPorts {
    /// Opens every input. `client` is the name of the program, shown by some
    /// systems.
    ///
    /// `receive` gets the index of the input in [`names`](Self::names) and the
    /// message. It is called on the threads of the MIDI system, also before this
    /// function returns: it should only hand the message over, with a queue
    /// without locks.
    pub fn open_all(
        client: &str,
        receive: impl Fn(usize, Message) + Send + Sync + 'static,
    ) -> (Self, Vec<PortError>) {
        let mut ports = Self {
            names: Vec::new(),
            _connections: Vec::new(),
        };
        let mut errors = Vec::new();
        let receive = Arc::new(receive);
        let list = match MidiInput::new(client) {
            Ok(input) => input,
            Err(e) => {
                let reason = e.to_string();
                return (ports, vec![PortError { port: None, reason }]);
            }
        };
        for (i, port) in list.ports().iter().enumerate() {
            let name = list
                .port_name(port)
                .unwrap_or_else(|_| format!("input {}", i + 1));
            let index = ports.names.len();
            let receive = receive.clone();
            // A connection takes its `MidiInput`.
            let opened = MidiInput::new(client)
                .map_err(|e| e.to_string())
                .and_then(|mut input| {
                    input.ignore(Ignore::All);
                    let callback = move |_: u64, bytes: &[u8], _: &mut ()| {
                        if let Some(message) = Message::parse(bytes) {
                            receive(index, message);
                        }
                    };
                    input
                        .connect(port, client, callback, ())
                        .map_err(|e| e.to_string())
                });
            match opened {
                Ok(connection) => {
                    ports.names.push(name);
                    ports._connections.push(connection);
                }
                Err(reason) => errors.push(PortError {
                    port: Some(name),
                    reason,
                }),
            }
        }
        (ports, errors)
    }

    /// The names of the open inputs, those to write as `device` in the map.
    pub fn names(&self) -> &[String] {
        &self.names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Also where there is no MIDI at all, such as a server: no panic.
    #[test]
    fn opening_never_panics() {
        let (ports, errors) = MidiPorts::open_all("srmidi test", |_, _| {});
        println!("open: {:?}", ports.names());
        for e in errors {
            println!("not open: {e}");
        }
    }
}
