//! The keyboard shortcuts and the keys they have been given.
//!
//! Every pane matches on the keys a shortcut has by default. [`Keymap`] stands
//! in front of them: it turns the key that was pressed into the default one of
//! the shortcut it belongs to. What the mouse stands for does not pass it.

use anyhow::{bail, Result};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shortcut {
    Controls,
    Help,
    Settings,
    Library,
    Queue,
    Filter,
    Players,
    NowPlaying,
    Search,
    Down,
    Up,
    Reload,
    Quit,
    PlayPause,
    Previous,
    Next,
    SeekBack,
    SeekForward,
    VolumeUp,
    VolumeDown,
    Mute,
    Stop,
    Shuffle,
    Repeat,
    Lyrics,
    FavouritePlaying,
    PreviousChapter,
    NextChapter,
    ItemMenu,
    Add,
    PlayNext,
    PlayFromHere,
    Favourite,
    Select,
    Selected,
    Details,
    Back,
    PreviousPage,
    NextPage,
    Sort,
    Remove,
    MoveDown,
    MoveUp,
    ClearQueue,
}

/// A key with the modifiers held. Shift is part of a character, not beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Key {
    code: KeyCode,
    modifiers: KeyModifiers,
}

const fn key(code: KeyCode) -> Key {
    Key {
        code,
        modifiers: KeyModifiers::NONE,
    }
}

const fn c(char: char) -> Key {
    key(KeyCode::Char(char))
}

const fn ctrl(char: char) -> Key {
    Key {
        code: KeyCode::Char(char),
        modifiers: KeyModifiers::CONTROL,
    }
}

const GENERAL: &str = "Everywhere";
const PLAYING: &str = "Playing";
const ITEMS: &str = "Music and search";
const LISTS: &str = "Queue and your own playlists";

/// The shortcuts in the order of the enum: the name in the configuration, what
/// it does, where it belongs, and its keys unless others are chosen. The panes
/// know a shortcut by the first of them.
type Row = (
    Shortcut,
    &'static str,
    &'static str,
    &'static str,
    &'static [Key],
);
#[rustfmt::skip]
const TABLE: [Row; 44] = {
    use KeyCode::*;
    use Shortcut as S;
    [
        (S::Controls, "controls", "All playback and speaker controls", GENERAL, &[c('M')]),
        (S::Help, "help", "List of the keys", GENERAL, &[c('?'), key(F(1))]),
        (S::Settings, "settings", "Settings", GENERAL, &[key(F(2))]),
        (S::Library, "library", "Library", GENERAL, &[c('b'), key(F(3))]),
        (S::Queue, "queue", "Queue", GENERAL, &[key(F(4))]),
        (S::Filter, "filter", "Filter the list", GENERAL, &[c('t'), ctrl('f')]),
        (S::Players, "players", "Players", GENERAL, &[c('d')]),
        (S::NowPlaying, "now_playing", "Show or hide the now playing panel", GENERAL, &[c('v')]),
        (S::Search, "search", "Search", GENERAL, &[c('/')]),
        (S::Down, "down", "Move down, besides the arrow", GENERAL, &[c('j')]),
        (S::Up, "up", "Move up, besides the arrow", GENERAL, &[c('k')]),
        (S::Reload, "reload", "Reload", GENERAL, &[c('r')]),
        (S::Quit, "quit", "Quit", GENERAL, &[c('q')]),
        (S::PlayPause, "play_pause", "Play or pause", PLAYING, &[c(' '), c('p')]),
        (S::Previous, "previous", "Previous track", PLAYING, &[c('<'), c(',')]),
        (S::Next, "next", "Next track", PLAYING, &[c('>'), c('.'), c('n')]),
        (S::SeekBack, "seek_back", "Back 10 seconds", PLAYING, &[key(Left)]),
        (S::SeekForward, "seek_forward", "Forward 10 seconds", PLAYING, &[key(Right)]),
        (S::VolumeUp, "volume_up", "Volume up", PLAYING, &[c('+'), c('=')]),
        (S::VolumeDown, "volume_down", "Volume down", PLAYING, &[c('-')]),
        (S::Mute, "mute", "Mute", PLAYING, &[c('m')]),
        (S::Stop, "stop", "Stop", PLAYING, &[c('s')]),
        (S::Shuffle, "shuffle", "Shuffle", PLAYING, &[c('z')]),
        (S::Repeat, "repeat", "Repeat: off, all, one", PLAYING, &[c('l')]),
        (S::Lyrics, "lyrics", "Lyrics", PLAYING, &[c('L')]),
        (S::FavouritePlaying, "favourite_playing", "Favourite the playing track", PLAYING, &[c('F')]),
        (S::PreviousChapter, "previous_chapter", "Previous chapter", PLAYING, &[c('(')]),
        (S::NextChapter, "next_chapter", "Next chapter", PLAYING, &[c(')')]),
        (S::ItemMenu, "item_menu", "Menu of the item", ITEMS, &[c('P')]),
        (S::Add, "add", "Add to the queue", ITEMS, &[c('a')]),
        (S::PlayNext, "play_next", "Play next", ITEMS, &[c('N')]),
        (S::PlayFromHere, "play_from_here", "Play an album or playlist from here", ITEMS, &[c('H')]),
        (S::Favourite, "favourite", "Favourite", ITEMS, &[c('f')]),
        (S::Select, "select", "Select a track", ITEMS, &[c('x')]),
        (S::Selected, "selected", "Play or add the selected tracks", ITEMS, &[c('A')]),
        (S::Details, "details", "Details of a podcast or audiobook", ITEMS, &[c('i')]),
        (S::Back, "back", "Back", ITEMS, &[key(Backspace)]),
        (S::PreviousPage, "previous_page", "Previous 100 items", ITEMS, &[c('[')]),
        (S::NextPage, "next_page", "Next 100 items", ITEMS, &[c(']')]),
        (S::Sort, "sort", "Sort", ITEMS, &[c('o')]),
        (S::Remove, "remove", "Remove the item", LISTS, &[key(Delete)]),
        (S::MoveDown, "move_down", "Move the item down", LISTS, &[c('J')]),
        (S::MoveUp, "move_up", "Move the item up", LISTS, &[c('K')]),
        (S::ClearQueue, "clear_queue", "Clear the queue and stop", LISTS, &[c('c')]),
    ]
};

/// How many shortcuts there are.
pub const COUNT: usize = TABLE.len();

impl Shortcut {
    pub fn all() -> impl Iterator<Item = Self> {
        TABLE.iter().map(|row| row.0)
    }

    pub fn label(self) -> &'static str {
        TABLE[self as usize].2
    }

    pub fn section(self) -> &'static str {
        TABLE[self as usize].3
    }

    pub fn defaults(self) -> &'static [Key] {
        TABLE[self as usize].4
    }

    fn named(name: &str) -> Option<Self> {
        TABLE.iter().find(|row| row.1 == name).map(|row| row.0)
    }
}

const NAMED: [(&str, KeyCode); 14] = [
    ("Space", KeyCode::Char(' ')),
    ("Left", KeyCode::Left),
    ("Right", KeyCode::Right),
    ("Up", KeyCode::Up),
    ("Down", KeyCode::Down),
    ("Home", KeyCode::Home),
    ("End", KeyCode::End),
    ("PageUp", KeyCode::PageUp),
    ("PageDown", KeyCode::PageDown),
    ("Insert", KeyCode::Insert),
    ("Delete", KeyCode::Delete),
    ("Backspace", KeyCode::Backspace),
    ("Enter", KeyCode::Enter),
    ("Tab", KeyCode::Tab),
];
const MODIFIERS: [(&str, KeyModifiers); 3] = [
    ("Ctrl-", KeyModifiers::CONTROL),
    ("Alt-", KeyModifiers::ALT),
    ("Shift-", KeyModifiers::SHIFT),
];

impl Key {
    /// The same key however the terminal reports it.
    pub fn of(event: KeyEvent) -> Self {
        let known = KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT;
        let mut modifiers = event.modifiers & known;
        let code = match event.code {
            KeyCode::Char(char) => {
                modifiers -= KeyModifiers::SHIFT;
                // Not every terminal tells Ctrl-F from Ctrl-Shift-F.
                KeyCode::Char(if modifiers.contains(KeyModifiers::CONTROL) {
                    char.to_ascii_lowercase()
                } else {
                    char
                })
            }
            code => code,
        };
        Self { code, modifiers }
    }

    fn event(self) -> KeyEvent {
        KeyEvent::new(self.code, self.modifiers)
    }

    /// Whether a shortcut cannot have it, because it always does the same or
    /// is no key of its own.
    pub fn reserved(self) -> bool {
        if self == ctrl('c') {
            return true;
        }
        match self.code {
            KeyCode::Esc | KeyCode::Enter | KeyCode::Tab | KeyCode::BackTab => true,
            KeyCode::Up
            | KeyCode::Down
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown => self.modifiers.is_empty(),
            KeyCode::Char(char) => char.is_control(),
            KeyCode::F(_)
            | KeyCode::Left
            | KeyCode::Right
            | KeyCode::Insert
            | KeyCode::Delete
            | KeyCode::Backspace => false,
            _ => true,
        }
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for (name, modifier) in MODIFIERS {
            if self.modifiers.contains(modifier) {
                f.write_str(name)?;
            }
        }
        if let Some((name, _)) = NAMED.iter().find(|(_, code)| *code == self.code) {
            return f.write_str(name);
        }
        match self.code {
            KeyCode::Char(char) if self.modifiers.contains(KeyModifiers::CONTROL) => {
                write!(f, "{}", char.to_ascii_uppercase())
            }
            code => write!(f, "{code}"),
        }
    }
}

impl From<Key> for String {
    fn from(key: Key) -> Self {
        key.to_string()
    }
}

impl TryFrom<String> for Key {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let mut rest = text.as_str();
        let mut modifiers = KeyModifiers::NONE;
        while let Some((name, modifier)) = MODIFIERS
            .iter()
            .find(|(name, _)| rest.len() > name.len() && rest.starts_with(name))
        {
            modifiers |= *modifier;
            rest = &rest[name.len()..];
        }
        let mut chars = rest.chars();
        let code = match (chars.next(), chars.next()) {
            (Some(char), None) => {
                let shift = modifiers.contains(KeyModifiers::SHIFT);
                if shift && !char.is_ascii_alphabetic() {
                    return Err("Write the character that Shift makes");
                }
                KeyCode::Char(if shift {
                    char.to_ascii_uppercase()
                } else {
                    char
                })
            }
            _ => match NAMED.iter().find(|(name, _)| *name == rest) {
                Some((_, code)) => *code,
                None => rest
                    .strip_prefix('F')
                    .and_then(|number| number.parse().ok())
                    .map(KeyCode::F)
                    .ok_or("Unknown key")?,
            },
        };
        Ok(Self::of(KeyEvent::new(code, modifiers)))
    }
}

/// Where a key is pressed, other than in a text field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Panes,
    Menu,
    Details,
}

impl Place {
    /// The shortcuts there are. Every other key there is what it is.
    fn has(self, shortcut: Shortcut) -> bool {
        use Shortcut::*;
        match self {
            Self::Panes => true,
            Self::Menu => matches!(shortcut, Up | Down | Help | Controls),
            Self::Details => matches!(shortcut, Up | Down | Lyrics | Details),
        }
    }

    /// The keys with a meaning of their own there, which comes first.
    fn keeps(self, key: Key) -> bool {
        match self {
            Self::Panes => false,
            Self::Menu => [c('/'), c('q'), c('y'), c('Y'), c('n'), c('N')].contains(&key),
            Self::Details => [c('q'), c('t'), c(' '), self::key(KeyCode::Backspace)].contains(&key),
        }
    }
}

/// The keys of the shortcuts that do not have their default ones. A key chosen
/// for one shortcut is taken from the defaults of any other.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Keymap(BTreeMap<Shortcut, Vec<Key>>);

impl Keymap {
    pub fn is_default(&self) -> bool {
        self.0.is_empty()
    }

    pub fn is_changed(&self, shortcut: Shortcut) -> bool {
        self.keys(shortcut) != shortcut.defaults()
    }

    pub fn keys(&self, shortcut: Shortcut) -> Vec<Key> {
        if let Some(keys) = self.0.get(&shortcut) {
            return keys.clone();
        }
        let free = |key: &&Key| !self.0.values().any(|keys| keys.contains(key));
        shortcut.defaults().iter().filter(free).copied().collect()
    }

    pub fn owner(&self, key: Key) -> Option<Shortcut> {
        Shortcut::all().find(|shortcut| self.keys(*shortcut).contains(&key))
    }

    /// Give a shortcut these keys, taking them from any other. Nothing changes
    /// if that would leave no way back to the settings.
    pub fn set(&mut self, shortcut: Shortcut, keys: Vec<Key>) -> Result<(), &'static str> {
        let mut new = self.clone();
        for others in new.0.values_mut() {
            others.retain(|key| !keys.contains(key));
        }
        new.0.insert(shortcut, keys);
        // One that has its default keys again need not be remembered.
        let changed: Vec<Shortcut> = new.0.keys().copied().collect();
        for shortcut in changed {
            let mut without = new.clone();
            without.0.remove(&shortcut);
            if without.keys(shortcut) == new.keys(shortcut) {
                new = without;
            }
        }
        if new.keys(Shortcut::Settings).is_empty() {
            return Err("The settings need a key, or there would be no way back here");
        }
        *self = new;
        Ok(())
    }

    pub fn reset(&mut self, shortcut: Shortcut) -> Result<(), &'static str> {
        self.set(shortcut, shortcut.defaults().to_vec())
    }

    /// Refuse what the settings would not have written.
    pub fn check(&self) -> Result<()> {
        let mut seen: Vec<Key> = Vec::new();
        for (shortcut, keys) in &self.0 {
            let name = TABLE[*shortcut as usize].1;
            for key in keys {
                if key.reserved() {
                    bail!("A key of the shortcut \"{name}\" cannot be changed");
                }
                if seen.contains(key) {
                    bail!("A key of the shortcut \"{name}\" is there twice");
                }
                seen.push(*key);
            }
        }
        if self.keys(Shortcut::Settings).is_empty() {
            bail!("The shortcut \"settings\" needs a key");
        }
        Ok(())
    }

    /// The key the panes know what was pressed by. `None` if it does nothing.
    pub fn translate(&self, event: KeyEvent, place: Place) -> Option<KeyEvent> {
        let key = Key::of(event);
        if key.reserved() || place.keeps(key) {
            return Some(event);
        }
        if let Some(shortcut) = self.owner(key).filter(|shortcut| place.has(*shortcut)) {
            return Some(shortcut.defaults()[0].event());
        }
        // What has been taken from a shortcut must not reach it all the same.
        let known = Shortcut::all()
            .filter(|shortcut| place.has(*shortcut))
            .any(|shortcut| shortcut.defaults().contains(&key));
        (place != Place::Panes && !known).then_some(event)
    }

    /// The first key of a shortcut, if it has any.
    pub fn name(&self, shortcut: Shortcut) -> Option<String> {
        self.keys(shortcut).first().map(Key::to_string)
    }

    /// All keys of a shortcut, or a dash.
    pub fn names(&self, shortcut: Shortcut) -> String {
        let keys: Vec<String> = self.keys(shortcut).iter().map(Key::to_string).collect();
        if keys.is_empty() {
            return "—".into();
        }
        keys.join("  ")
    }

    /// Put keys in the place of the `{name}` of their shortcuts, and all of
    /// them for `{name*}`. `None` stands for a shortcut without one.
    fn fill(&self, text: &str, missing: Option<&str>) -> Option<String> {
        let mut filled = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            let (name, after) = after.split_once('}')?;
            filled.push_str(before);
            let shortcut = Shortcut::named(name.trim_end_matches('*'))?;
            let keys: Vec<String> = self.keys(shortcut).iter().map(Key::to_string).collect();
            match (keys.first(), missing) {
                (Some(_), _) if name.ends_with('*') => filled.push_str(&keys.join("/")),
                (Some(key), _) => filled.push_str(key),
                (None, Some(missing)) => filled.push_str(missing),
                (None, None) => return None,
            }
            rest = after;
        }
        filled.push_str(rest);
        Some(filled)
    }

    /// A sentence that names keys as `{shortcut}`.
    pub fn prose(&self, text: &str) -> String {
        self.fill(text, Some("(no key)"))
            .unwrap_or_else(|| text.to_owned())
    }

    /// Hints separated by ` · `, without those whose shortcut has no key.
    pub fn hints(&self, text: &str) -> String {
        // The capitals are easy to miss there.
        let shifted =
            self.keys(Shortcut::MoveDown) == [c('J')] && self.keys(Shortcut::MoveUp) == [c('K')];
        let hints: Vec<String> = text
            .split(" · ")
            .filter_map(|hint| self.fill(hint, None))
            .map(|hint| match hint.strip_prefix("J/K ") {
                Some(does) if shifted => format!("Shift-J/K {does}"),
                _ => hint,
            })
            .collect();
        hints.join(" · ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_in_order_and_no_key_is_there_twice() {
        let mut seen = Vec::new();
        for (index, row) in TABLE.iter().enumerate() {
            assert_eq!(row.0 as usize, index, "{}", row.1);
            let name = toml::Value::try_from(row.0).unwrap();
            assert_eq!(name.as_str(), Some(row.1));
            for key in row.4 {
                assert!(!key.reserved() && !seen.contains(key), "{key}");
                seen.push(*key);
            }
        }
    }

    #[test]
    fn keys_are_read_back_as_they_are_written() {
        for text in [
            "q",
            "Q",
            "-",
            "+",
            "é",
            "Space",
            "F12",
            "Ctrl-F",
            "Ctrl--",
            "Alt-x",
            "Ctrl-Alt-X",
            "Shift-Left",
            "Ctrl-Space",
            "Delete",
        ] {
            let key = Key::try_from(text.to_owned()).unwrap();
            assert_eq!(key.to_string(), text);
        }
        let read = |text: &str| Key::try_from(text.to_owned());
        assert_eq!(read("Shift-j"), read("J"));
        for text in ["", "Ctrl-", "Nonsense", "Fx", "Shift-1"] {
            assert!(read(text).is_err(), "{text}");
        }
    }
}
