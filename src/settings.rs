use crate::{
    api::ApiClient,
    config::{
        AlbumArt, Config, LibraryEntry, Source, Spectrum, StreamFormat, TrackAction,
        LYRICS_LEAD_MAX,
    },
    keys::{self, Key, Shortcut},
    mouse::{Mouse, Spot},
    theme::Palette,
    ui::{Action, App},
};
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};
use std::path::Path;

/// The fields, in the order the arrows visit them.
pub const SERVER: usize = 0;
pub const USERNAME: usize = 1;
pub const PASSWORD: usize = 2;
pub const TOKEN: usize = 3;
pub const NAME: usize = 4;
pub const SPEAKER: usize = 5;
pub const DEVICE: usize = 6;
pub const VOLUME: usize = 7;
pub const REMEMBER: usize = 8;
pub const FORMAT: usize = 9;
pub const TRACK: usize = 10;
pub const MPRIS: usize = 11;
pub const NOTIFICATIONS: usize = 12;
pub const ART: usize = 13;
pub const SPECTRUM: usize = 14;
pub const SOURCE: usize = 15;
pub const PANEL: usize = 16;
pub const LYRICS: usize = 17;
pub const TIMING: usize = 18;
pub const HINTS: usize = 19;
pub const MOUSE: usize = 20;
pub const CONFIRM: usize = 21;
pub const UPDATES: usize = 22;
/// The first of the library's entries, which are a field each.
pub const LIBRARY: usize = 23;
pub const SAVE: usize = LIBRARY + LibraryEntry::ALL.len();
const FIELDS: usize = SAVE + 1;

/// Each box and the fields in it.
const BOXES: [(&str, std::ops::Range<usize>); 5] = [
    ("Connection", SERVER..NAME),
    ("This computer as a speaker", NAME..TRACK),
    ("Playback", TRACK..ART),
    ("Appearance", ART..LIBRARY),
    ("Shown in the library", LIBRARY..SAVE),
];

const LABELS: [&str; SAVE] = [
    "Server URL",
    "Username",
    "Password",
    "Profile token",
    "Speaker name",
    "Use as a speaker",
    "Audio output",
    "Startup volume",
    "Remember volume",
    "Stream format",
    "Enter/double-click",
    "Media keys",
    "Notifications",
    "Album art",
    "Spectrum",
    "Music source",
    "Now playing panel",
    "Lyrics in player",
    "Lyrics timing",
    "Key hints",
    "Mouse",
    "Ask before quitting",
    "Check for updates",
    "Continue listening",
    "Unplayed podcasts",
    "Recently added",
    "Recently played",
    "Playlists",
    "Albums",
    "Artists",
    "Tracks",
    "Radio",
    "Podcasts",
    "Audiobooks",
    "Favorite tracks",
    "Favorite albums",
    "Favorite artists",
    "Favorite playlists",
    "Favorite radio",
    "Browse providers",
];
/// The column the values start in.
const LABEL: usize = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    General,
    Shortcuts,
}

const TABS: [(Tab, &str); 2] = [(Tab::General, "General"), (Tab::Shortcuts, "Shortcuts")];

/// The keys the selected shortcut is to have, some of which others have now.
struct Taking {
    keys: Vec<Key>,
    slot: usize,
    question: Vec<String>,
    /// The answer Enter gives.
    yes: bool,
}

pub struct Settings {
    pub config: Config,
    pub username: String,
    pub password: String,
    pub token: String,
    pub field: usize,
    pub busy: bool,
    pub message: String,
    /// The audio outputs by id and name, once they are listed.
    pub devices: Option<Vec<(String, String)>>,
    /// The server there is a login for, which blank credentials keep.
    pub saved: Option<String>,
    pub tab: Tab,
    /// The selected shortcut. The one after the last is the button.
    pub shortcut: usize,
    /// The selected key of that shortcut. The one after the last adds one.
    slot: usize,
    /// Whether the next key pressed is for that place.
    capture: bool,
    /// What waits for a yes, because it takes keys from other shortcuts.
    taking: Option<Taking>,
    /// The first line of the shortcuts on screen, so that a click does not
    /// move them.
    scroll: std::cell::Cell<usize>,
}

/// How many columns the library's entries take in a box this wide.
fn library_columns(width: u16) -> usize {
    if width >= 100 {
        4
    } else {
        2
    }
}

/// The value after or before `value`, going round.
fn cycle<T: Copy + PartialEq>(value: &mut T, all: &[T], forward: bool) {
    let at = all.iter().position(|one| one == value).unwrap_or(0);
    let step = if forward { 1 } else { all.len() - 1 };
    *value = all[(at + step) % all.len()];
}

/// The end of `text`, where the typing happens, in at most `width` columns.
fn tail(text: &str, width: usize) -> String {
    if crate::ui::columns(text) <= width {
        return text.to_owned();
    }
    let mut start = text.len();
    let mut used = 1; // the ellipsis
    for (at, c) in text.char_indices().rev() {
        used += crate::ui::columns(&text[at..at + c.len_utf8()]);
        if used > width {
            break;
        }
        start = at;
    }
    format!("…{}", &text[start..])
}

/// How many lines `text` takes when it is wrapped between words.
fn wrapped(text: &str, width: usize) -> usize {
    let (mut lines, mut used) = (1, 0);
    for word in text.split(' ') {
        let word = crate::ui::columns(word);
        if used > 0 && used + 1 + word > width {
            lines += 1;
            used = word;
        } else {
            used += word + usize::from(used > 0);
        }
    }
    lines
}

/// Two buttons beside each other.
fn draw_row(frame: &mut Frame, mouse: &Mouse, area: Rect, buttons: [(&str, Spot, Style); 2]) {
    let mut x = area.x + 1;
    for (label, spot, style) in buttons {
        let button = Rect {
            x,
            width: label.len() as u16,
            ..area
        };
        mouse.add(button, spot);
        frame.render_widget(Paragraph::new(label).style(style), button);
        x = button.right() + 2;
    }
}

fn on_off(value: bool) -> String {
    if value { "on" } else { "off" }.into()
}

impl Settings {
    /// The text a field edits, if it is a text field.
    fn text(&mut self) -> Option<&mut String> {
        Some(match self.field {
            SERVER => &mut self.config.server,
            USERNAME => &mut self.username,
            PASSWORD => &mut self.password,
            TOKEN => &mut self.token,
            NAME => &mut self.config.player_name,
            _ => return None,
        })
    }

    pub fn paste(&mut self, text: &str) {
        if self.busy || self.tab != Tab::General {
            return;
        }
        let Some(value) = self.text() else {
            return;
        };
        if !crate::ui::append_paste(value, text, 4096) {
            self.message = "Paste exceeds this field's 4096-byte limit; nothing inserted".into();
        }
    }

    pub fn new(config: Config) -> Self {
        Self {
            config,
            username: String::new(),
            password: String::new(),
            token: String::new(),
            field: SERVER,
            busy: false,
            message: String::new(),
            devices: None,
            saved: None,
            tab: Tab::General,
            shortcut: 0,
            slot: 0,
            capture: false,
            taking: None,
            scroll: Default::default(),
        }
    }

    /// Whether saving keeps the login there already is. Nothing about the
    /// connection changes then, so there is nothing to test either.
    pub fn keeps_login(&self) -> bool {
        self.saved.as_ref() == Some(&self.config.server)
            && self.username.is_empty()
            && self.password.is_empty()
            && self.token.is_empty()
    }

    /// Change the selected choice. False if the field is not one.
    fn step(&mut self, forward: bool) -> bool {
        let config = &mut self.config;
        match self.field {
            SPEAKER => config.local_playback = !config.local_playback,
            DEVICE => {
                // Without the list a step would only lose the saved device.
                let Some(devices) = &self.devices else {
                    return true;
                };
                let mut all = vec![None];
                all.extend(devices.iter().map(|device| Some(&device.0)));
                let mut device = config.device_id.as_ref();
                cycle(&mut device, &all, forward);
                config.device_id = device.cloned();
            }
            VOLUME => {
                config.volume = if forward {
                    config.volume.saturating_add(5).min(100)
                } else {
                    config.volume.saturating_sub(5)
                }
            }
            REMEMBER => config.remember_volume = !config.remember_volume,
            FORMAT => cycle(
                &mut config.stream_format,
                &[
                    StreamFormat::Pcm16,
                    StreamFormat::Pcm24,
                    StreamFormat::Flac,
                    StreamFormat::Opus,
                ],
                forward,
            ),
            TRACK => cycle(
                &mut config.track_action,
                &[
                    TrackAction::Menu,
                    TrackAction::Play,
                    TrackAction::PlayFromHere,
                    TrackAction::PlayNext,
                    TrackAction::AddToQueue,
                ],
                forward,
            ),
            MPRIS => config.mpris = !config.mpris,
            NOTIFICATIONS => config.notifications = !config.notifications,
            ART => cycle(
                &mut config.album_art,
                &[
                    AlbumArt::Auto,
                    AlbumArt::Kitty,
                    AlbumArt::Sixel,
                    AlbumArt::Blocks,
                    AlbumArt::Off,
                ],
                forward,
            ),
            SPECTRUM => cycle(
                &mut config.spectrum,
                &[Spectrum::Braille, Spectrum::Blocks, Spectrum::Off],
                forward,
            ),
            SOURCE => cycle(
                &mut config.source,
                &[Source::Code, Source::Column, Source::Off],
                forward,
            ),
            PANEL => config.now_playing = !config.now_playing,
            LYRICS => config.player_lyrics = !config.player_lyrics,
            TIMING => {
                let step = if forward { 100 } else { -100 };
                config.lyrics_lead_ms =
                    (config.lyrics_lead_ms + step).clamp(-LYRICS_LEAD_MAX, LYRICS_LEAD_MAX);
            }
            HINTS => config.key_hints = !config.key_hints,
            MOUSE => config.mouse = !config.mouse,
            CONFIRM => config.confirm_quit = !config.confirm_quit,
            UPDATES => config.update_check = !config.update_check,
            LIBRARY..SAVE => {
                let entry = LibraryEntry::ALL[self.field - LIBRARY];
                let hidden = &mut config.library_hidden;
                if hidden.contains(&entry) {
                    hidden.retain(|one| *one != entry);
                } else {
                    hidden.push(entry);
                }
            }
            _ => return false,
        }
        true
    }

    pub fn key(&mut self, key: KeyEvent) -> Action {
        if let Some(taking) = &mut self.taking {
            match key.code {
                KeyCode::Left => taking.yes = true,
                KeyCode::Right => taking.yes = false,
                KeyCode::Tab | KeyCode::BackTab => taking.yes = !taking.yes,
                KeyCode::Enter => {
                    let yes = taking.yes;
                    self.answer(yes);
                }
                KeyCode::Char('y' | 'Y') => self.answer(true),
                KeyCode::Char('n' | 'N') | KeyCode::Esc => self.answer(false),
                _ => {}
            }
            return Action::None;
        }
        if self.capture {
            self.take(key);
            return Action::None;
        }
        if key.code == KeyCode::Esc {
            return Action::CloseSettings;
        }
        if self.busy {
            return Action::None;
        }
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Char('s') if control => return self.save(),
            // There are two, so either way leads to the other.
            KeyCode::Left | KeyCode::Right if control => {
                self.show_tab(match self.tab {
                    Tab::General => Tab::Shortcuts,
                    Tab::Shortcuts => Tab::General,
                });
            }
            _ if self.tab == Tab::Shortcuts => return self.shortcut_key(key.code),
            KeyCode::Down => self.field = (self.field + 1) % FIELDS,
            KeyCode::Up => self.field = (self.field + FIELDS - 1) % FIELDS,
            KeyCode::Tab => self.next_box(true),
            KeyCode::BackTab => self.next_box(false),
            KeyCode::Enter if self.field == SAVE => return self.save(),
            KeyCode::Char(' ') | KeyCode::Enter | KeyCode::Right if self.step(true) => {}
            KeyCode::Left if self.step(false) => {}
            KeyCode::Enter => self.field += 1,
            _ => {
                let Some(value) = self.text() else {
                    return Action::None;
                };
                match key.code {
                    KeyCode::Backspace => {
                        value.pop();
                    }
                    KeyCode::Char('u') if control => value.clear(),
                    KeyCode::Char(c) if !control && !c.is_control() && value.len() < 4096 => {
                        value.push(c)
                    }
                    _ => {}
                }
            }
        }
        Action::None
    }

    /// Go to the first field of the next box or the one before. The button
    /// counts as the last.
    fn next_box(&mut self, forward: bool) {
        let starts = BOXES.map(|(_, fields)| fields.start);
        let at = starts.iter().rposition(|start| *start <= self.field);
        let at = if self.field == SAVE {
            starts.len()
        } else {
            at.unwrap_or(0)
        };
        let count = starts.len() + 1;
        let to = (at + if forward { 1 } else { count - 1 }) % count;
        self.field = starts.get(to).copied().unwrap_or(SAVE);
    }

    fn show_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.capture = false;
        self.message.clear();
    }

    /// The keys that do something with the list of shortcuts.
    fn shortcut_key(&mut self, code: KeyCode) -> Action {
        let selected = Shortcut::all().nth(self.shortcut);
        let last = keys::COUNT;
        let row = self.shortcut;
        match code {
            KeyCode::Down => self.shortcut = (self.shortcut + 1) % (last + 1),
            KeyCode::Up => self.shortcut = (self.shortcut + last) % (last + 1),
            KeyCode::PageDown => self.shortcut = (self.shortcut + 10).min(last),
            KeyCode::PageUp => self.shortcut = self.shortcut.saturating_sub(10),
            KeyCode::Home => self.shortcut = 0,
            KeyCode::End => self.shortcut = last,
            KeyCode::Tab => self.next_section(true),
            KeyCode::BackTab => self.next_section(false),
            KeyCode::Enter if selected.is_none() => return self.save(),
            _ => {
                let Some(shortcut) = selected else {
                    return Action::None;
                };
                let mut set = self.config.keys.keys(shortcut);
                let mut result = Ok(());
                match code {
                    KeyCode::Left => self.slot = self.slot.saturating_sub(1),
                    KeyCode::Right => self.slot = (self.slot + 1).min(set.len()),
                    KeyCode::Enter => self.capture = true,
                    KeyCode::Char('a') => {
                        self.slot = set.len();
                        self.capture = true;
                    }
                    KeyCode::Delete | KeyCode::Backspace if self.slot < set.len() => {
                        set.remove(self.slot);
                        let left = set.len();
                        result = self.config.keys.set(shortcut, set);
                        if result.is_ok() {
                            self.slot = self.slot.min(left.saturating_sub(1));
                        }
                    }
                    KeyCode::Char('r') => {
                        self.give(shortcut, shortcut.defaults().to_vec(), 0);
                        return Action::None;
                    }
                    _ => return Action::None,
                }
                self.message = result.err().unwrap_or_default().into();
                return Action::None;
            }
        }
        if self.shortcut != row {
            self.slot = 0;
        }
        self.message.clear();
        Action::None
    }

    /// Put the key that was pressed in the selected place.
    fn take(&mut self, event: KeyEvent) {
        let key = Key::of(event);
        let shortcut = Shortcut::all().nth(self.shortcut);
        let Some(shortcut) = shortcut.filter(|_| event.code != KeyCode::Esc) else {
            self.capture = false;
            self.message.clear();
            return;
        };
        if key.reserved() {
            self.message = format!("{key} always does the same. Press another key.");
            return;
        }
        self.capture = false;
        let mut keys = self.config.keys.keys(shortcut);
        match keys.iter().position(|one| *one == key) {
            // It has that one already, so there is one less to have.
            Some(at) if at != self.slot && self.slot < keys.len() => {
                keys.remove(self.slot);
            }
            Some(_) => {}
            None if self.slot < keys.len() => keys[self.slot] = key,
            None => keys.push(key),
        }
        let at = keys.iter().position(|one| *one == key).unwrap_or(0);
        self.give(shortcut, keys, at);
    }

    /// Let the shortcut have these keys and select one of them, after asking
    /// if another shortcut has any of them.
    fn give(&mut self, shortcut: Shortcut, keys: Vec<Key>, slot: usize) {
        let map = &self.config.keys;
        let mut new = map.clone();
        if let Err(error) = new.set(shortcut, keys.clone()) {
            self.message = error.into();
            return;
        }
        let mut question = Vec::new();
        for key in &keys {
            let owner = map.owner(*key).filter(|owner| *owner != shortcut);
            if let Some(owner) = owner {
                question.push(format!("{key} is used for \"{}\".", owner.label()));
                if new.name(owner).is_none() {
                    question.push("It would have no key left.".into());
                }
            }
        }
        self.message.clear();
        if question.is_empty() {
            self.config.keys = new;
            self.slot = slot;
            return;
        }
        question.push(format!("Use it for \"{}\" instead?", shortcut.label()));
        self.taking = Some(Taking {
            keys,
            slot,
            question,
            yes: true,
        });
    }

    /// Do what was asked about, or leave everything as it was.
    fn answer(&mut self, yes: bool) {
        let Some(taking) = self.taking.take().filter(|_| yes) else {
            return;
        };
        let Some(shortcut) = Shortcut::all().nth(self.shortcut) else {
            return;
        };
        match self.config.keys.set(shortcut, taking.keys) {
            Ok(()) => self.slot = taking.slot,
            Err(error) => self.message = error.into(),
        }
    }

    /// Go to the first shortcut of the next section or the one before. The
    /// button counts as the last.
    fn next_section(&mut self, forward: bool) {
        let mut starts: Vec<usize> = Vec::new();
        let mut section = "";
        for (index, shortcut) in Shortcut::all().enumerate() {
            if shortcut.section() != section {
                section = shortcut.section();
                starts.push(index);
            }
        }
        starts.push(keys::COUNT);
        let at = starts.iter().rposition(|start| *start <= self.shortcut);
        let step = if forward { 1 } else { starts.len() - 1 };
        self.shortcut = starts[(at.unwrap_or(0) + step) % starts.len()];
    }

    pub fn wheel(&mut self, up: bool) -> Option<Action> {
        if self.busy || self.capture || self.taking.is_some() {
            return None;
        }
        self.shortcut = if up {
            self.shortcut.saturating_sub(3)
        } else {
            (self.shortcut + 3).min(keys::COUNT - 1)
        };
        self.slot = 0;
        Some(Action::None)
    }

    fn save(&mut self) -> Action {
        // Where Enter tries again if this fails.
        self.shortcut = keys::COUNT;
        self.field = SAVE;
        Action::SaveSettings
    }

    /// Act on a click. The wheel changes the choice under the pointer, but
    /// only of the selected field, so passing over the form alters nothing.
    pub fn mouse(&mut self, spot: Spot, wheel: bool) -> Option<Action> {
        if self.taking.is_some() {
            if wheel {
                return None;
            }
            // Only the button says yes; a click anywhere else is a no.
            self.answer(spot == Spot::Key(KeyCode::Enter));
            return Some(Action::None);
        }
        if spot == Spot::Key(KeyCode::Esc) && !wheel {
            return Some(Action::CloseSettings);
        }
        if self.busy {
            return None;
        }
        // A click is not the key that was asked for.
        self.capture = false;
        match spot {
            Spot::Tab(tab) if !wheel => self.show_tab(tab),
            // The first click selects, the next one asks for the key.
            Spot::Shortcut(index) if !wheel => {
                if self.shortcut == index {
                    self.capture = true;
                } else {
                    self.shortcut = index;
                    self.slot = 0;
                }
                self.message.clear();
            }
            Spot::ShortcutKey(index, slot) if !wheel => {
                let last = Shortcut::all()
                    .nth(index)
                    .map_or(0, |shortcut| self.config.keys.keys(shortcut).len());
                // Adding one is all there is to do with the place after them.
                self.capture = slot == last || (self.shortcut, self.slot) == (index, slot);
                (self.shortcut, self.slot) = (index, slot);
                self.message.clear();
            }
            Spot::Setting(SAVE) if !wheel => return Some(self.save()),
            Spot::Setting(field) if !wheel => self.field = field,
            Spot::Step(field, forward) if !wheel || self.field == field => {
                self.field = field;
                self.step(forward);
            }
            _ => return None,
        }
        Some(Action::None)
    }

    fn value(&self, field: usize) -> String {
        let config = &self.config;
        let masked = |secret: &str| "•".repeat(secret.chars().count().min(40));
        match field {
            SERVER => config.server.clone(),
            USERNAME => self.username.clone(),
            PASSWORD => masked(&self.password),
            TOKEN => masked(&self.token),
            NAME => config.player_name.clone(),
            SPEAKER => on_off(config.local_playback),
            DEVICE => match &config.device_id {
                None => "System default".into(),
                Some(id) => match &self.devices {
                    None => "Looking for outputs…".into(),
                    Some(devices) => devices
                        .iter()
                        .find(|device| &device.0 == id)
                        .map_or("Saved device (unavailable)".into(), |d| d.1.clone()),
                },
            },
            VOLUME => format!("{}%", config.volume),
            REMEMBER => on_off(config.remember_volume),
            FORMAT => match config.stream_format {
                StreamFormat::Pcm16 => "PCM 16-bit",
                StreamFormat::Pcm24 => "PCM 24-bit",
                StreamFormat::Flac => "FLAC",
                StreamFormat::Opus => "Opus (lossy)",
            }
            .into(),
            TRACK => match config.track_action {
                TrackAction::Menu => "open the menu",
                TrackAction::Play => "play it",
                TrackAction::PlayFromHere => "play from here",
                TrackAction::PlayNext => "play it next",
                TrackAction::AddToQueue => "add to the queue",
            }
            .into(),
            MPRIS => on_off(config.mpris),
            NOTIFICATIONS => on_off(config.notifications),
            ART => match config.album_art {
                AlbumArt::Auto => "automatic",
                AlbumArt::Kitty => "kitty",
                AlbumArt::Sixel => "sixel",
                AlbumArt::Blocks => "blocks",
                AlbumArt::Off => "off",
            }
            .into(),
            SPECTRUM => match config.spectrum {
                Spectrum::Braille => "braille",
                Spectrum::Blocks => "blocks",
                Spectrum::Off => "off",
            }
            .into(),
            SOURCE => match config.source {
                Source::Code => "short code",
                Source::Column => "name",
                Source::Off => "off",
            }
            .into(),
            PANEL => on_off(config.now_playing),
            LYRICS => on_off(config.player_lyrics),
            TIMING => {
                let seconds = f64::from(config.lyrics_lead_ms.abs()) / 1000.0;
                match config.lyrics_lead_ms {
                    0 => "as they are".into(),
                    1.. => format!("{seconds:.1} s earlier"),
                    _ => format!("{seconds:.1} s later"),
                }
            }
            HINTS => on_off(config.key_hints),
            MOUSE => on_off(config.mouse),
            CONFIRM => on_off(config.confirm_quit),
            UPDATES => on_off(config.update_check),
            LIBRARY..SAVE => {
                let entry = &LibraryEntry::ALL[field - LIBRARY];
                on_off(!config.library_hidden.contains(entry))
            }
            _ => String::new(),
        }
    }

    /// What the selected field is for. The keys are filled in by `Keymap::prose`.
    fn help(&self) -> &'static str {
        match self.field {
            SERVER => "The direct address of Music Assistant, not a Home Assistant dashboard. HTTP sends the login without encryption; use HTTPS outside a trusted network.",
            USERNAME | PASSWORD if self.keeps_login() => "Only needed to log in again. Left empty, the current login is kept. The password is never saved.",
            USERNAME | PASSWORD => "A Music Assistant user. If you log in through Home Assistant, use a profile token instead. The password is never saved.",
            TOKEN if self.keeps_login() => "Left empty, the current token is kept. Type or paste one to replace it. Tokens are saved in the desktop keyring.",
            TOKEN => "Created in your Music Assistant profile; use it instead of a username and password. It is saved in the desktop keyring.",
            NAME => "What Music Assistant calls this computer.",
            SPEAKER => "Music Assistant can play on this computer while MA-TUI is open.",
            DEVICE => "Where this computer plays. The system default follows the desktop.",
            VOLUME if self.config.remember_volume => "Only used until there is a volume to remember. Turn that off to always start with this one.",
            VOLUME => "The volume this computer starts with. Changes made while playing are not kept.",
            REMEMBER => "Start with the volume this computer was last set to, instead of the startup volume.",
            FORMAT => "What to ask the server for first. PCM and FLAC sound the same; FLAC needs less network. 24-bit keeps all of a 24-bit track. A quality set for this player in Music Assistant comes first.",
            TRACK => "What Enter and a double-click do with a track. Playing replaces the queue; \"play from here\" also adds what follows in an album or playlist. {item_menu} and a right-click always open the menu.",
            MPRIS => "Let the media keys and desktop bars control the player.",
            NOTIFICATIONS => "Show a desktop notification when the track changes. Needs media keys on.",
            ART => "Automatic picks the best your terminal can draw. Blocks work in every terminal.",
            SPECTRUM => "The bars that move with the music. Braille is finer. Use blocks if your font has no braille characters.",
            SOURCE => "Show whether music comes from Spotify, Plex and so on: as two letters, or by name where there is room.",
            PANEL => "Start with a large cover and what comes next beside the table. {now_playing} shows or hides it.",
            LYRICS => "Show the line being sung in the player, where there is room. Looks up the lyrics of every track you play. {lyrics} shows them all.",
            TIMING => "Move the marked line if it is late or early. A little earlier seems right to most. Right makes it earlier, left later.",
            HINTS => "Name the keys at the bottom of the screen.",
            MOUSE => "Click and scroll in MA-TUI. Selecting text then needs Shift.",
            CONFIRM => "Ask when {quit} is pressed. Ctrl-C always quits at once.",
            UPDATES => "Ask GitHub once a day whether there is a newer version, and say so. Nothing is installed by itself.",
            LIBRARY..SAVE => "Whether the library lists this. Nothing is removed from Music Assistant.",
            _ => self.help_for_saving(),
        }
    }

    fn help_for_saving(&self) -> &'static str {
        if self.keeps_login() {
            "Save and return to the player."
        } else {
            "Log in to the server, then save. Nothing is saved if the login fails."
        }
    }

    fn draw_field(
        &self,
        frame: &mut Frame,
        palette: Palette,
        mouse: &Mouse,
        area: Rect,
        field: usize,
    ) {
        let selected = self.field == field;
        let dim = Style::default().fg(palette.secondary);
        let base = if selected {
            palette.selected()
        } else {
            Style::default()
        };
        let strong = if selected {
            Style::default()
                .fg(palette.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        mouse.add(area, Spot::Setting(field));
        let value = self.value(field);
        // One column on the left, then two for the arrows or the cursor.
        let width = (area.width as usize).saturating_sub(LABEL + 5);
        let mut line = vec![Span::styled(
            format!(" {:<w$}", LABELS[field], w = LABEL - 1),
            if selected { strong } else { dim },
        )];
        if field <= NAME {
            line.push(Span::raw("  "));
            let value = if selected {
                tail(&value, width)
            } else {
                crate::ui::fit_columns(&value, width)
            };
            let empty = value.is_empty();
            line.push(Span::raw(value));
            if selected {
                line.push(Span::styled("▏", strong));
            }
            if empty && (USERNAME..=TOKEN).contains(&field) && self.keeps_login() {
                let kept = if field == TOKEN {
                    "keep current token"
                } else {
                    "not needed"
                };
                line.push(Span::styled(kept, dim.add_modifier(Modifier::ITALIC)));
            }
        } else {
            let value = crate::ui::fit_columns(&value, width);
            let arrow = if selected { strong } else { dim };
            let start = area.x + LABEL as u16;
            let end = 4 + crate::ui::columns(&value) as u16;
            let spot = |x: u16, width: u16| Rect { x, width, ..area }.intersection(area);
            mouse.add(spot(start, end), Spot::Step(field, true));
            mouse.add(spot(start, 2), Spot::Step(field, false));
            line.push(Span::styled("‹ ", arrow));
            line.push(Span::styled(value, strong));
            line.push(Span::styled(" ›", arrow));
        }
        frame.render_widget(Paragraph::new(Line::from(line)).style(base), area);
    }

    /// The library's entries are many and short, so they get a mark instead of
    /// a value and more than one column.
    fn draw_entries(&self, frame: &mut Frame, palette: Palette, mouse: &Mouse, area: Rect) {
        let columns = library_columns(area.width + 2);
        let rows = LibraryEntry::ALL.len().div_ceil(columns);
        let parts = Layout::horizontal(vec![Constraint::Fill(1); columns]).split(area);
        for (index, field) in (LIBRARY..SAVE).enumerate() {
            let column = parts[index / rows];
            let cell = Rect {
                y: column.y + (index % rows) as u16,
                height: 1,
                ..column
            }
            .intersection(area);
            let shown = self.value(field) == "on";
            let style = if self.field == field {
                palette
                    .selected()
                    .fg(palette.accent)
                    .add_modifier(Modifier::BOLD)
            } else if shown {
                Style::default()
            } else {
                Style::default().fg(palette.secondary)
            };
            mouse.add(cell, Spot::Step(field, true));
            let mark = if shown { "x" } else { " " };
            frame.render_widget(
                Paragraph::new(format!(" [{mark}] {}", LABELS[field])).style(style),
                cell,
            );
        }
    }

    fn draw_box(
        &self,
        frame: &mut Frame,
        palette: Palette,
        mouse: &Mouse,
        area: Rect,
        index: usize,
    ) {
        let (title, fields) = BOXES[index].clone();
        let focused = fields.contains(&self.field);
        let inner = crate::panes::pane(frame, area, palette, title, focused);
        if fields.start == LIBRARY {
            return self.draw_entries(frame, palette, mouse, inner);
        }
        // In the smallest windows not all of them fit; the selected one does.
        let height = inner.height as usize;
        let above = if fields.contains(&self.field) {
            (self.field - fields.start + 1).saturating_sub(height)
        } else {
            0
        };
        for (row, field) in inner.rows().zip(fields.skip(above)) {
            self.draw_field(frame, palette, mouse, row, field);
        }
    }

    pub fn draw(&self, frame: &mut Frame, palette: Palette, mouse: &Mouse) {
        let area = frame.area();
        frame.render_widget(
            Block::default().style(
                Style::default()
                    .bg(palette.background)
                    .fg(palette.foreground),
            ),
            area,
        );
        if area.width < 50 || area.height < 16 {
            frame.render_widget(
                Paragraph::new("MA-TUI settings\nResize to 50 x 16\nEsc: cancel"),
                area,
            );
            return;
        }
        if self.tab == Tab::Shortcuts {
            return self.draw_shortcuts(frame, palette, mouse);
        }
        let height = |index: usize| {
            let fields = &BOXES[index].1;
            let columns = if fields.start == LIBRARY {
                library_columns(area.width)
            } else {
                1
            };
            fields.len().div_ceil(columns) as u16 + 2
        };
        let library = BOXES.len() - 1;
        let in_library = BOXES[library].1.contains(&self.field);
        // What there is to say about those is short.
        let room = area.height - if in_library { 5 } else { 6 };
        // Side by side if there is room, and otherwise as many boxes below one
        // another as fit, the selected field's among them.
        let wide = area.width >= 100;
        let pairs = (height(0) + height(1)).max(height(2) + height(3));
        // The library goes below the pairs, or takes their place when it has to.
        let both = wide && pairs + height(library) <= room;
        let paired = wide && pairs <= room && (both || !in_library);
        let total: u16 = match (both, paired) {
            (true, _) => pairs + height(library),
            (_, true) => pairs,
            _ => (0..BOXES.len()).map(height).sum(),
        };
        let [title, boxes, buttons, text, keys] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(total.min(room)),
            Constraint::Length(1),
            Constraint::Min(if in_library { 2 } else { 3 }),
            Constraint::Length(1),
        ])
        .areas(area);
        self.draw_title(frame, palette, mouse, title);

        let columns: Vec<(Rect, Vec<usize>)> = if paired {
            let below = Rect {
                y: boxes.y + pairs,
                height: boxes.height - pairs,
                ..boxes
            };
            let [left, right] =
                Layout::horizontal([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)]).areas(boxes);
            let mut columns = vec![(left, vec![0, 1]), (right, vec![2, 3])];
            if both {
                columns.push((below, vec![library]));
            }
            columns
        } else {
            let current = BOXES
                .iter()
                .position(|(_, fields)| fields.contains(&self.field))
                .unwrap_or(BOXES.len() - 1);
            let mut first = current;
            let mut used = height(current);
            while first > 0 && used + height(first - 1) <= boxes.height {
                first -= 1;
                used += height(first);
            }
            vec![(boxes, (first..BOXES.len()).collect())]
        };
        for (column, shown) in columns {
            let mut y = column.y;
            for index in shown {
                // One that is too tall by itself is cut, not left out.
                if y > column.y && y + height(index) > column.bottom() {
                    break;
                }
                let area = Rect {
                    y,
                    height: height(index).min(column.bottom() - y),
                    ..column
                };
                self.draw_box(frame, palette, mouse, area, index);
                y = area.bottom();
            }
        }

        let hint = match self.field {
            SERVER..=NAME => "↑/↓ move · Tab next panel · Ctrl-U clear · Ctrl-S save · Esc cancel",
            LIBRARY..SAVE => {
                "↑/↓ move · Space show or hide · Tab next panel · Ctrl-S save · Esc cancel"
            }
            SAVE => "Enter save · Tab next panel · Esc cancel",
            _ => "↑/↓ move · ←/→ change · Tab next panel · Ctrl-S save · Esc cancel",
        };
        let help = self.config.keys.prose(self.help());
        self.draw_buttons(frame, palette, mouse, buttons, self.field == SAVE);
        self.draw_text(frame, palette, [text, keys], &help, hint);
    }

    /// The first line: the tabs, and how to get from one to the other.
    fn draw_title(&self, frame: &mut Frame, palette: Palette, mouse: &Mouse, area: Rect) {
        let strong = Style::default()
            .fg(palette.accent)
            .add_modifier(Modifier::BOLD);
        let dim = Style::default().fg(palette.secondary);
        let mut line = Line::from(Span::styled(" SETTINGS  ", strong));
        for (tab, name) in TABS {
            let label = format!(" {name} ");
            let spot = Rect {
                x: area.x + line.width() as u16,
                width: label.len() as u16,
                ..area
            };
            mouse.add(spot.intersection(area), Spot::Tab(tab));
            let style = if tab == self.tab {
                palette.filled()
            } else {
                Style::default()
            };
            line.push_span(Span::styled(label, style));
            line.push_span(" ");
        }
        line.push_span(Span::styled(" Ctrl-←/→", dim));
        let version = concat!("MA-TUI v", env!("CARGO_PKG_VERSION"), " ");
        if line.width() + 2 + version.len() <= area.width as usize {
            let version = Line::styled(version, dim).right_aligned();
            frame.render_widget(version, area);
            let left = Rect {
                width: line.width() as u16,
                ..area
            };
            return frame.render_widget(line, left);
        }
        frame.render_widget(line, area);
    }

    fn draw_buttons(
        &self,
        frame: &mut Frame,
        palette: Palette,
        mouse: &Mouse,
        area: Rect,
        selected: bool,
    ) {
        let strong = Style::default()
            .fg(palette.accent)
            .add_modifier(Modifier::BOLD);
        let save = if self.keeps_login() {
            "[ Save ]"
        } else {
            "[ Test connection and save ]"
        };
        let style = if selected {
            strong.patch(palette.selected())
        } else {
            Style::default()
        };
        let buttons = [
            (save, Spot::Setting(SAVE), style),
            ("[ Cancel ]", Spot::Key(KeyCode::Esc), Style::default()),
        ];
        draw_row(frame, mouse, area, buttons);
    }

    /// The question, in the middle of whatever is there.
    fn draw_question(&self, frame: &mut Frame, palette: Palette, mouse: &Mouse, taking: &Taking) {
        let screen = frame.area();
        let longest = taking.question.iter().map(|line| crate::ui::columns(line));
        // The borders and a space on both sides.
        let width = (longest.max().unwrap_or(0) as u16 + 4).clamp(30, screen.width - 4);
        let lines: usize = taking
            .question
            .iter()
            .map(|line| wrapped(line, width as usize - 4))
            .sum();
        let height = (lines as u16 + 4).min(screen.height);
        let area = Rect {
            x: (screen.width - width) / 2,
            y: (screen.height - height) / 2,
            width,
            height,
        };
        frame.render_widget(Clear, area);
        frame.render_widget(
            Block::default().style(
                Style::default()
                    .bg(palette.background)
                    .fg(palette.foreground),
            ),
            area,
        );
        let inner = crate::panes::pane(frame, area, palette, "Key already in use", true);
        let [text, _, buttons] = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inner);
        let question: Vec<Line> = taking
            .question
            .iter()
            .map(|l| Line::raw(l.as_str()))
            .collect();
        frame.render_widget(
            Paragraph::new(question).wrap(Wrap { trim: false }),
            Rect {
                x: text.x + 1,
                width: text.width - 2,
                ..text
            },
        );
        let style = |selected: bool| {
            if selected {
                palette.filled()
            } else {
                Style::default()
            }
        };
        let answers = [
            ("[ Yes ]", Spot::Key(KeyCode::Enter), style(taking.yes)),
            ("[ No ]", Spot::Key(KeyCode::Esc), style(!taking.yes)),
        ];
        draw_row(frame, mouse, buttons, answers);
    }

    /// The lines below the buttons, and the keys in the last one.
    fn draw_text(
        &self,
        frame: &mut Frame,
        palette: Palette,
        [text, keys]: [Rect; 2],
        help: &str,
        hint: &str,
    ) {
        let strong = Style::default()
            .fg(palette.accent)
            .add_modifier(Modifier::BOLD);
        let dim = Style::default().fg(palette.secondary);
        // What just happened comes before what the field is for.
        let mut lines = Vec::new();
        if !self.message.is_empty() {
            lines.push(Line::styled(self.message.as_str(), strong));
        }
        lines.push(Line::styled(help, dim));
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            Rect {
                x: text.x + 1,
                width: text.width - 2,
                ..text
            },
        );
        frame.render_widget(Paragraph::new(format!(" {hint}")).style(dim), keys);
    }

    fn draw_shortcuts(&self, frame: &mut Frame, palette: Palette, mouse: &Mouse) {
        let [title, list, buttons, text, keys] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        self.draw_title(frame, palette, mouse, title);
        let on_button = self.shortcut == keys::COUNT;
        let inner = crate::panes::pane(frame, list, palette, "Shortcuts", !on_button);
        let strong = Style::default()
            .fg(palette.accent)
            .add_modifier(Modifier::BOLD);
        let dim = Style::default().fg(palette.secondary);

        // A heading, or a shortcut by its index.
        let mut lines: Vec<Result<usize, &str>> = Vec::new();
        let mut section = "";
        for (index, shortcut) in Shortcut::all().enumerate() {
            if shortcut.section() != section {
                section = shortcut.section();
                lines.push(Err(section));
            }
            lines.push(Ok(index));
        }
        let height = inner.height as usize;
        let mut first = self.scroll.get();
        if let Some(at) = lines.iter().position(|line| *line == Ok(self.shortcut)) {
            // The first of a section comes with its heading.
            let top = if at > 0 && lines[at - 1].is_err() && height > 1 {
                at - 1
            } else {
                at
            };
            first = first.min(top).max((at + 1).saturating_sub(height));
        }
        first = first.min(lines.len().saturating_sub(height));
        self.scroll.set(first);

        // The names take what the longest needs, or half of a narrow window.
        let longest = Shortcut::all().map(|shortcut| shortcut.label().len()).max();
        let names = (longest.unwrap_or(0) + 4).min(inner.width as usize * 3 / 5);
        for (row, line) in inner.rows().zip(lines.into_iter().skip(first)) {
            let index = match line {
                Ok(index) => index,
                Err(section) => {
                    frame.render_widget(Line::styled(format!(" {section}"), strong), row);
                    continue;
                }
            };
            let Some(shortcut) = Shortcut::all().nth(index) else {
                continue;
            };
            mouse.add(row, Spot::Shortcut(index));
            let selected = self.shortcut == index;
            let name = crate::ui::fit_columns(shortcut.label(), names - 4);
            // A mark for what is not as it comes, and not only a colour.
            let changed = self.config.keys.is_changed(shortcut);
            let mark = if changed { "*" } else { " " };
            // Every key has a space on both sides, which is marked with it.
            let mut line = Line::from(Span::styled(
                format!(" {mark} {name:<w$}", w = names - 4),
                if selected { strong } else { Style::default() },
            ));
            let set = self.config.keys.keys(shortcut);
            let mut shown: Vec<String> = set.iter().map(|key| format!(" {key} ")).collect();
            if selected {
                shown.push(" + ".into());
                if self.capture {
                    shown[self.slot] = " press a key… ".into();
                }
            } else if set.is_empty() {
                line.push_span(Span::styled(" — ", dim));
            }
            // The selected one is on screen however many there are.
            let room = (row.width as usize).saturating_sub(line.width());
            let wide = |keys: &[String]| {
                keys.iter()
                    .map(|key| crate::ui::columns(key))
                    .sum::<usize>()
            };
            let mut skipped = 0;
            while selected && skipped < self.slot && wide(&shown[skipped..=self.slot]) > room {
                skipped += 1;
            }
            for (slot, key) in shown.into_iter().enumerate().skip(skipped) {
                let area = Rect {
                    x: row.x + line.width() as u16,
                    width: crate::ui::columns(&key) as u16,
                    ..row
                };
                mouse.add(area.intersection(row), Spot::ShortcutKey(index, slot));
                let style = if selected && slot == self.slot {
                    palette.filled()
                } else if selected || changed {
                    strong
                } else {
                    dim
                };
                line.push_span(Span::styled(key, style));
            }
            let style = if selected {
                palette.selected()
            } else {
                Style::default()
            };
            frame.render_widget(Paragraph::new(line).style(style), row);
        }

        self.draw_buttons(frame, palette, mouse, buttons, on_button);
        let (help, hint) = if self.taking.is_some() {
            ("", "←/→ move · Enter choose · y yes · n no")
        } else if self.capture {
            (
                "Press the key, with Ctrl or Alt if you like. Your terminal or desktop may keep some keys to itself.",
                "Esc keep it as it was",
            )
        } else if on_button {
            (
                self.help_for_saving(),
                "Enter save · Tab next section · Esc cancel",
            )
        } else {
            (
                "* marks what you changed. The arrows, Enter, Esc, Tab and Ctrl-C always work as they do. A key can only be used once; you are asked before it is taken from another shortcut.",
                "←/→ pick a key · Enter change · a add · Del remove · r reset · Tab next section · Ctrl-S save",
            )
        };
        self.draw_text(frame, palette, [text, keys], help, hint);
        if let Some(taking) = &self.taking {
            self.draw_question(frame, palette, mouse, taking);
        }
    }
}

/// List the audio outputs in a process of its own. Probing them makes ALSA
/// write to the terminal, which would land in the middle of the screen.
async fn list_devices() -> Vec<(String, String)> {
    let listing = tokio::process::Command::new("/proc/self/exe")
        .arg("--list-devices")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let Ok(Ok(output)) = tokio::time::timeout(std::time::Duration::from_secs(10), listing).await
    else {
        return Vec::new();
    };
    parse_devices(&String::from_utf8_lossy(&output.stdout))
}

/// Read what `--list-devices` prints: an id, then its name indented by two.
fn parse_devices(listing: &str) -> Vec<(String, String)> {
    let mut devices = Vec::new();
    let mut id = None;
    for line in listing.lines() {
        match (line.strip_prefix("  "), id.take()) {
            (Some(name), Some(id)) => devices.push((id, name.to_owned())),
            (Some(_), None) => {}
            (None, _) => id = Some(line.to_owned()),
        }
    }
    devices
}

enum Update {
    Devices(Vec<(String, String)>),
    Saved(Result<(Config, String), String>),
}

/// Shows the settings in an `App` and saves them, without waiting in the
/// interface. Nothing about the application changes until they are saved.
pub struct Editor {
    config: Config,
    token: Option<String>,
    path: std::path::PathBuf,
    updates: std::sync::mpsc::Receiver<Update>,
    sender: std::sync::mpsc::Sender<Update>,
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Editor {
    pub fn new(config: Config, token: Option<String>, path: &Path) -> Self {
        let (sender, updates) = std::sync::mpsc::channel();
        Self {
            config,
            token,
            path: path.to_owned(),
            updates,
            sender,
            tasks: Vec::new(),
        }
    }

    /// The configuration as last saved.
    pub fn config(&self) -> &Config {
        &self.config
    }

    fn stop(&mut self) {
        for task in self.tasks.drain(..) {
            task.abort();
        }
    }

    pub fn open(&mut self, app: &mut App) {
        let mut settings = Settings::new(self.config.clone());
        settings.saved = self.token.is_some().then(|| self.config.server.clone());
        app.settings = Some(settings);
        let sender = self.sender.clone();
        self.tasks.push(tokio::spawn(async move {
            let _ = sender.send(Update::Devices(list_devices().await));
        }));
    }

    pub fn close(&mut self, app: &mut App) {
        self.stop();
        app.settings = None;
        // Something may have been on its way already.
        while self.updates.try_recv().is_ok() {}
    }

    pub fn save(&mut self, app: &mut App) {
        let Some(settings) = app.settings.as_mut().filter(|settings| !settings.busy) else {
            return;
        };
        let config = settings.config.clone();
        // Keep the form intact while testing. A failed request must remain
        // retryable without re-entering a long token; rendering stays masked.
        let username = settings.username.clone();
        let password = settings.password.clone();
        let entered = settings.token.clone();
        let saved = (config.server == self.config.server)
            .then(|| self.token.clone())
            .flatten();
        let keep = settings.keeps_login();
        let path = self.path.clone();
        let sender = self.sender.clone();
        settings.busy = true;
        settings.message = if keep {
            "Saving…"
        } else {
            "Testing login and saving to the desktop keyring…"
        }
        .into();
        self.tasks.push(tokio::spawn(async move {
            let result = async {
                let config = Config::parse(&toml::to_string(&config)?)?;
                // Not depending on the server here lets everything else be
                // changed while it is away.
                if let Some(token) = saved.clone().filter(|_| keep) {
                    config.save(&path)?;
                    return Ok((config, token));
                }
                let token = if !entered.is_empty() {
                    entered
                } else if !username.is_empty() || !password.is_empty() {
                    ApiClient::login(&config.server, &username, &password).await?
                } else if let Some(token) = saved {
                    token
                } else {
                    crate::credentials::load(&config.server, &config.player_id).await?
                };
                let api = ApiClient::new(&config.server, &token)?;
                api.verify().await?;
                crate::credentials::save(&config.server, &config.player_id, &token).await?;
                config.save(&path)?;
                Ok::<_, anyhow::Error>((config, token))
            }
            .await;
            let _ = sender.send(Update::Saved(result.map_err(|e| e.to_string())));
        }));
    }

    /// Take in what the tasks have found. The first value says whether the
    /// screen changed; the second is the new configuration once it is saved,
    /// when the settings are closed as well.
    pub fn poll(&mut self, app: &mut App) -> (bool, Option<(Config, String)>) {
        let mut changed = false;
        while let Ok(update) = self.updates.try_recv() {
            let Some(settings) = app.settings.as_mut() else {
                continue;
            };
            changed = true;
            match update {
                Update::Devices(devices) => settings.devices = Some(devices),
                Update::Saved(Err(message)) => {
                    settings.busy = false;
                    settings.message = message;
                }
                Update::Saved(Ok((config, token))) => {
                    self.close(app);
                    self.config = config.clone();
                    self.token = Some(token.clone());
                    return (true, Some((config, token)));
                }
            }
        }
        (changed, None)
    }
}

/// Whether two configurations describe the same local speaker, so that one
/// already playing can stay. The volume is only what it starts with.
pub fn same_speaker(a: &Config, b: &Config) -> bool {
    let speaker = |config: &Config| {
        (
            config.server.clone(),
            config.player_id.clone(),
            config.player_name.clone(),
            config.device_id.clone(),
            config.output_buffer_frames,
            config.local_playback,
            config.stream_format,
        )
    };
    speaker(a) == speaker(b)
}

/// Whether going from one to the other needs no new connection, only `show`.
pub fn only_display(a: &Config, b: &Config) -> bool {
    same_speaker(a, b)
        && (a.album_art, a.mpris, a.notifications) == (b.album_art, b.mpris, b.notifications)
}

/// Apply the settings that concern only the screen.
pub fn show(app: &mut App, config: &Config) {
    app.spectrum_style = config.spectrum;
    app.keys = config.keys.clone();
    app.key_hints = config.key_hints;
    // Saving something else leaves the panel as v made it.
    if app.now_playing_configured != config.now_playing {
        app.now_playing_configured = config.now_playing;
        app.now_playing = config.now_playing;
    }
    app.confirm_quit = config.confirm_quit;
    app.source = config.source;
    app.player_lyrics = config.player_lyrics;
    app.lyrics_lead = f64::from(config.lyrics_lead_ms) / 1000.0;
    app.track_action = config.track_action;
    app.music.hide(&config.library_hidden);
    app.mouse.enabled = config.mouse;
}

/// The settings on their own, for when there is nothing to connect to yet.
pub fn run(
    config: Config,
    existing: Option<String>,
    path: &Path,
) -> Result<Option<(Config, String)>> {
    let mut app = App {
        mouse: Mouse::new(config.mouse),
        ..App::default()
    };
    let mut editor = Editor::new(config, existing, path);
    editor.open(&mut app);
    let editor = std::cell::RefCell::new(editor);
    let mut completed = None;
    crate::terminal_ui::run(
        app,
        |app| {
            let (changed, saved) = editor.borrow_mut().poll(app);
            if saved.is_some() {
                completed = saved;
                app.exit = true;
            }
            changed
        },
        |app, action| match action {
            Action::SaveSettings => editor.borrow_mut().save(app),
            Action::CloseSettings => app.exit = true,
            _ => {}
        },
    )?;
    Ok(completed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_printed_devices_are_read_back() {
        let listing = "alsa:default\n  Default, Sound Server\nalsa:hw:CARD=0\n  \n";
        assert_eq!(
            parse_devices(listing),
            [
                ("alsa:default".into(), "Default, Sound Server".into()),
                ("alsa:hw:CARD=0".into(), String::new()),
            ]
        );
        assert!(parse_devices("  a name alone\n").is_empty());
    }

    #[test]
    fn only_what_the_speaker_uses_restarts_it() {
        let old = Config::default();
        let change = |edit: fn(&mut Config)| {
            let mut new = old.clone();
            edit(&mut new);
            (same_speaker(&old, &new), only_display(&old, &new))
        };
        assert_eq!(change(|c| c.key_hints = false), (true, true));
        assert_eq!(change(|c| c.volume = 100), (true, true));
        assert_eq!(change(|c| c.album_art = AlbumArt::Off), (true, false));
        assert_eq!(change(|c| c.notifications = true), (true, false));
        assert_eq!(change(|c| c.player_name = "Desk".into()), (false, false));
        assert_eq!(change(|c| c.device_id = Some("x".into())), (false, false));
        assert_eq!(
            change(|c| c.stream_format = StreamFormat::Flac),
            (false, false)
        );
        assert_eq!(change(|c| c.server.push('x')), (false, false));
    }
}
