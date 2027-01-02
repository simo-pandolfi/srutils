// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The keys of the commands, from a TOML file (srsynth `ui_key_config.rs`):
//!
//! ```toml
//! [keys]
//! quit = "Esc"
//! next_param = "ArrowDown"
//! param_increment = ["+", "ArrowRight"]
//! ```
//!
//! [`KeyMap::default`] has the names of the commands that every project has
//! ([`Command`]); a project adds its own. Other tables of the file are for the
//! project.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::Deserialize;

use crate::ui::edit::Edit;

/// Names and keys of the common commands: those of srsynth, for an Italian
/// keyboard.
const COMMANDS: [(&str, Command, &str); 17] = [
    ("quit", Command::Quit, "Esc"),
    ("next_view", Command::NextView, "<"),
    ("prev_view", Command::PrevView, ">"),
    ("next_module", Command::NextSlot, "Tab"),
    ("prev_module", Command::PrevSlot, "Shift+Tab"),
    ("next_param", Command::NextItem, "ArrowDown"),
    ("prev_param", Command::PrevItem, "ArrowUp"),
    (
        "param_increment",
        Command::Edit(Edit::Up { fine: false }),
        "+",
    ),
    (
        "param_decrement",
        Command::Edit(Edit::Down { fine: false }),
        "ù",
    ),
    (
        "param_increment_fine",
        Command::Edit(Edit::Up { fine: true }),
        "*",
    ),
    (
        "param_decrement_fine",
        Command::Edit(Edit::Down { fine: true }),
        "§",
    ),
    ("param_enter", Command::Edit(Edit::Toggle), "Enter"),
    ("param_reset", Command::Edit(Edit::Reset), "0"),
    ("list_prev", Command::PrevPart, "ArrowLeft"),
    ("list_next", Command::NextPart, "ArrowRight"),
    (
        "list_earlier",
        Command::Edit(Edit::Earlier),
        "Alt+ArrowLeft",
    ),
    ("list_later", Command::Edit(Edit::Later), "Alt+ArrowRight"),
];

/// Names of the keys in a file, and how a help line shows them. The first one
/// of a code is the one shown.
const NAMES: [(&str, KeyCode, &str); 22] = [
    ("Enter", KeyCode::Enter, "Enter"),
    ("Esc", KeyCode::Esc, "Esc"),
    ("Tab", KeyCode::Tab, "Tab"),
    ("BackTab", KeyCode::BackTab, "Shift+Tab"),
    ("ArrowLeft", KeyCode::Left, "←"),
    ("ArrowRight", KeyCode::Right, "→"),
    ("ArrowUp", KeyCode::Up, "↑"),
    ("ArrowDown", KeyCode::Down, "↓"),
    ("Left", KeyCode::Left, "←"),
    ("Right", KeyCode::Right, "→"),
    ("Up", KeyCode::Up, "↑"),
    ("Down", KeyCode::Down, "↓"),
    ("Home", KeyCode::Home, "Home"),
    ("End", KeyCode::End, "End"),
    ("PageUp", KeyCode::PageUp, "PgUp"),
    ("PageDown", KeyCode::PageDown, "PgDn"),
    ("Delete", KeyCode::Delete, "Del"),
    ("Insert", KeyCode::Insert, "Ins"),
    ("Backspace", KeyCode::Backspace, "Backspace"),
    ("Space", KeyCode::Char(' '), "Space"),
    ("Plus", KeyCode::Char('+'), "+"),
    ("Minus", KeyCode::Char('-'), "-"),
];

const MODIFIERS: [(&str, KeyModifiers); 3] = [
    ("Ctrl+", KeyModifiers::CONTROL),
    ("Alt+", KeyModifiers::ALT),
    ("Shift+", KeyModifiers::SHIFT),
];

/// Commands that every project has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// The key is often the one that leaves a list: try
    /// [`Focus::leave`](crate::ui::focus::Focus::leave) first.
    Quit,
    NextView,
    PrevView,
    NextSlot,
    PrevSlot,
    NextItem,
    PrevItem,
    /// [`Focus::next_part`](crate::ui::focus::Focus::next_part).
    NextPart,
    PrevPart,
    Edit(Edit),
}

/// A key with its modifiers: `"a"`, `"F1"`, `"Shift+ArrowUp"`, `"Ctrl+s"`.
///
/// A character is the one that is typed, whatever keys it takes: Shift, or
/// Ctrl and Alt together (AltGr on Windows), are already in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    code: KeyCode,
    modifiers: KeyModifiers,
}

impl Key {
    fn new(code: KeyCode, modifiers: KeyModifiers) -> Self {
        const ALT_GR: KeyModifiers = KeyModifiers::CONTROL.union(KeyModifiers::ALT);
        let mut modifiers = modifiers & (ALT_GR | KeyModifiers::SHIFT);
        if matches!(code, KeyCode::Char(_)) {
            modifiers -= KeyModifiers::SHIFT;
            if modifiers.contains(ALT_GR) {
                modifiers -= ALT_GR;
            }
        }
        if code == KeyCode::BackTab {
            modifiers -= KeyModifiers::SHIFT;
        }
        Self { code, modifiers }
    }

    /// Whether `event` is this key. The release of a key, which Windows also
    /// tells, is for the project to leave out.
    pub fn is(&self, event: &KeyEvent) -> bool {
        *self == Self::from(*event)
    }
}

impl From<KeyEvent> for Key {
    fn from(event: KeyEvent) -> Self {
        Self::new(event.code, event.modifiers)
    }
}

impl FromStr for Key {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let (mut rest, mut modifiers) = (text, KeyModifiers::NONE);
        while let Some((name, m)) = MODIFIERS.iter().find(|(name, _)| rest.starts_with(name)) {
            rest = &rest[name.len()..];
            modifiers |= *m;
        }
        let mut chars = rest.chars();
        let named = || NAMES.iter().find(|(name, ..)| *name == rest);
        let number = || rest.strip_prefix('F')?.parse().ok();
        let code = match (chars.next(), chars.next()) {
            (Some(c), None) => KeyCode::Char(c),
            _ => match (named(), number()) {
                (Some((_, code, _)), _) => *code,
                (_, Some(n @ 1..=12)) => KeyCode::F(n),
                _ => return Err(()),
            },
        };
        let shift = modifiers.contains(KeyModifiers::SHIFT);
        let code = match code {
            KeyCode::Tab if shift => KeyCode::BackTab,
            KeyCode::Char(c) if shift => KeyCode::Char(c.to_uppercase().next().unwrap_or(c)),
            code => code,
        };
        Ok(Self::new(code, modifiers))
    }
}

/// Short, for a line of help: `↑`, `Shift+Tab`.
impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (name, m) in MODIFIERS {
            if self.modifiers.contains(m) {
                f.write_str(name)?;
            }
        }
        match (
            self.code,
            NAMES.iter().find(|(_, code, _)| *code == self.code),
        ) {
            (_, Some((.., shown))) => f.write_str(shown),
            (KeyCode::Char(c), _) => write!(f, "{c}"),
            (KeyCode::F(n), _) => write!(f, "F{n}"),
            (code, _) => write!(f, "{code:?}"),
        }
    }
}

/// What is wrong in a file of keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeysError {
    /// The file exists but cannot be read.
    Io { path: PathBuf, message: String },
    /// Not TOML, or `[keys]` is not made of texts: the message has the line.
    Toml(String),
    /// Not the name of a key.
    BadKey { name: String, key: String },
    /// No command has this name.
    Unknown(String),
}

impl fmt::Display for KeysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, message } => write!(f, "{}: {message}", path.display()),
            Self::Toml(message) => f.write_str(message),
            Self::BadKey { name, key } => write!(f, "{name}: no key \"{key}\""),
            Self::Unknown(name) => write!(f, "no command \"{name}\""),
        }
    }
}

impl std::error::Error for KeysError {}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    keys: BTreeMap<String, OneOrMore>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMore {
    One(String),
    More(Vec<String>),
}

/// The keys of each command, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyMap(BTreeMap<String, Vec<Key>>);

impl Default for KeyMap {
    fn default() -> Self {
        let keys = |text: &str| text.parse().into_iter().collect();
        let map = COMMANDS
            .iter()
            .map(|(name, _, key)| (name.to_string(), keys(key)));
        Self(map.collect())
    }
}

impl KeyMap {
    /// The keys of a project: the common ones, with the changes and the
    /// additions of `default`, a file included in the program, and the changes
    /// of the user's `file`, if there is one.
    ///
    /// - `Err`: `default` itself is wrong, an error of the program that a test
    ///   of the project finds.
    /// - What is wrong in the user's file is in the list, for the project to
    ///   log; the rest of the file is used.
    /// - A file that does not exist is not an error.
    pub fn load(default: &str, file: Option<&Path>) -> Result<(Self, Vec<KeysError>), KeysError> {
        let mut map = Self::default();
        if let Some(error) = map.change(default, true).into_iter().next() {
            return Err(error);
        }
        let errors = match file.map(|path| (path, std::fs::read_to_string(path))) {
            None => Vec::new(),
            Some((_, Ok(text))) => map.change(&text, false),
            Some((_, Err(e))) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Some((path, Err(e))) => vec![KeysError::Io {
                path: path.to_path_buf(),
                message: e.to_string(),
            }],
        };
        Ok((map, errors))
    }

    /// The `[keys]` of `text` in place of those with the same name; the names
    /// that are not there are added only if `add`. A command with a wrong key
    /// stays as it is.
    fn change(&mut self, text: &str, add: bool) -> Vec<KeysError> {
        let file: File = match toml::from_str(text) {
            Ok(file) => file,
            Err(e) => return vec![KeysError::Toml(e.to_string())],
        };
        let mut errors = Vec::new();
        for (name, keys) in file.keys {
            if !add && !self.0.contains_key(&name) {
                errors.push(KeysError::Unknown(name));
                continue;
            }
            let texts = match keys {
                OneOrMore::One(key) => vec![key],
                OneOrMore::More(keys) => keys,
            };
            let keys: Result<Vec<Key>, String> = texts
                .into_iter()
                .map(|key| key.parse().map_err(|()| key))
                .collect();
            match keys {
                Ok(keys) => {
                    self.0.insert(name, keys);
                }
                Err(key) => errors.push(KeysError::BadKey { name, key }),
            }
        }
        errors
    }

    /// Whether `event` is a key of the command `name`; no for an unknown one.
    pub fn is(&self, name: &str, event: &KeyEvent) -> bool {
        self.0
            .get(name)
            .is_some_and(|keys| keys.iter().any(|k| k.is(event)))
    }

    /// The common command of `event`.
    pub fn command(&self, event: &KeyEvent) -> Option<Command> {
        let found = COMMANDS.iter().find(|(name, ..)| self.is(name, event));
        found.map(|(_, command, _)| *command)
    }

    /// The keys of `name`, for a line of help: "+/→". Empty without any.
    pub fn text(&self, name: &str) -> String {
        let keys = self.0.get(name).into_iter().flatten();
        keys.map(Key::to_string).collect::<Vec<_>>().join("/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
    const CTRL: KeyModifiers = KeyModifiers::CONTROL;

    fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    fn key(text: &str) -> Key {
        text.parse().unwrap_or_else(|()| panic!("{text}"))
    }

    #[test]
    fn the_keys_are_those_typed() {
        let none = KeyModifiers::NONE;
        for (text, code, modifiers) in [
            ("ù", KeyCode::Char('ù'), none),
            // The terminal tells Shift or AltGr, or not.
            ("*", KeyCode::Char('*'), SHIFT),
            ("Q", KeyCode::Char('Q'), SHIFT),
            ("Shift+q", KeyCode::Char('Q'), none),
            ("[", KeyCode::Char('['), CTRL | KeyModifiers::ALT),
            ("+", KeyCode::Char('+'), none),
            ("Ctrl++", KeyCode::Char('+'), CTRL),
            ("Shift+Tab", KeyCode::BackTab, SHIFT),
            ("Shift+ArrowUp", KeyCode::Up, SHIFT),
            ("Left", KeyCode::Left, none),
            ("F12", KeyCode::F(12), none),
            ("F", KeyCode::Char('F'), SHIFT),
        ] {
            assert!(key(text).is(&press(code, modifiers)), "{text}");
        }
        assert!(!key("c").is(&press(KeyCode::Char('c'), CTRL)));
        assert!(!key("ArrowUp").is(&press(KeyCode::Up, SHIFT)));
        for text in ["", "Arrow", "F13", "F0", "Shift+", "ab"] {
            assert_eq!(text.parse::<Key>(), Err(()), "{text}");
        }
        // Alt moves what the arrow alone goes through.
        let (alone, alt) = (key("ArrowLeft"), key("Alt+ArrowLeft"));
        assert!(
            alt.is(&press(KeyCode::Left, KeyModifiers::ALT))
                && !alt.is(&press(KeyCode::Left, none))
        );
        assert!(!alone.is(&press(KeyCode::Left, KeyModifiers::ALT)));
        let shown = ["ArrowUp", "Shift+Tab", "Ctrl+s", "Shift+Left", "F5", "ù"];
        let shown = shown.map(|text| key(text).to_string());
        assert_eq!(shown, ["↑", "Shift+Tab", "Ctrl+s", "Shift+←", "F5", "ù"]);
    }

    /// Every common command has a key and no two share one.
    #[test]
    fn the_default_keys_give_their_commands() {
        let map = KeyMap::default();
        for (name, command, text) in COMMANDS {
            let Key { code, modifiers } = key(text);
            assert_eq!(
                map.command(&press(code, modifiers)),
                Some(command),
                "{name}"
            );
        }
        assert_eq!(
            map.command(&press(KeyCode::Char('x'), KeyModifiers::NONE)),
            None
        );
    }

    #[test]
    fn a_project_adds_and_the_user_changes() {
        let default = r#"
            [keys]
            toggle_log = "k"
            param_increment = ["+", "ArrowRight"]
            [shortcuts]
            "1" = "for the project"
        "#;
        let path = std::env::temp_dir().join(format!("srui-keys-{}.toml", std::process::id()));
        let load = |text: &str| {
            std::fs::write(&path, text).unwrap();
            KeyMap::load(default, Some(&path)).unwrap()
        };
        let typed = |c| press(KeyCode::Char(c), KeyModifiers::NONE);

        let (map, errors) = load(
            r#"
            [keys]
            toggle_log = "K"
            quit = ["q", "Esc"]
            param_reset = "Zero"
            list_up = "ArrowUp"
        "#,
        );
        let bad = KeysError::BadKey {
            name: "param_reset".into(),
            key: "Zero".into(),
        };
        assert_eq!(errors, [KeysError::Unknown("list_up".into()), bad]);
        assert!(map.is("toggle_log", &typed('K')) && !map.is("toggle_log", &typed('k')));
        assert_eq!(map.command(&typed('q')), Some(Command::Quit));
        assert_eq!(map.command(&typed('0')), Some(Command::Edit(Edit::Reset)));
        assert_eq!(map.text("param_increment"), "+/→");
        assert!(!map.is("nothing", &typed('k')) && map.text("nothing").is_empty());

        // Not TOML: the keys of the program.
        let (map, errors) = load("[keys");
        assert!(matches!(errors[..], [KeysError::Toml(_)]));
        assert!(map.is("toggle_log", &typed('k')));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            KeyMap::load(default, Some(&path)).unwrap(),
            (map, Vec::new())
        );
        assert!(KeyMap::load("[keys]\nquit = \"Exit\"", None).is_err());
    }
}
