//! The keys and what they do, as a menu that can be filtered and scrolled.

use crate::controls::{Entry, Menu};
use crate::ui::{Action, App};
use crossterm::event::{KeyCode, KeyEvent};

const TITLE: &str = "Keys";
/// The key of the line that leads to the playback controls.
const CONTROLS: &str = "M";

type Keys = &'static [(&'static str, &'static str)];

const KEYS: [(&str, Keys); 5] = [
    (
        "Everywhere",
        &[
            (CONTROLS, "All playback and speaker controls"),
            ("?  F1", "These keys"),
            ("F2", "Settings"),
            ("F3  b", "Library"),
            ("F4", "Queue"),
            ("t  Ctrl-F", "Filter the list"),
            ("d", "Players"),
            ("v", "Show or hide the now playing panel"),
            ("/", "Search"),
            ("Tab  Shift-Tab", "Next or previous pane"),
            ("Up  Down  j  k", "Move in the list"),
            ("Home  End", "First or last row"),
            ("Esc", "Back, or close"),
            ("r", "Reload"),
            ("q  Ctrl-C", "Quit"),
        ],
    ),
    (
        "Playing",
        &[
            ("Space  p", "Play or pause"),
            ("<  >", "Previous or next track"),
            ("Left  Right", "Seek 10 seconds"),
            ("+  -", "Volume"),
            ("m", "Mute"),
            ("s", "Stop"),
            ("z", "Shuffle"),
            ("l", "Repeat: off, all, one"),
            ("L", "Lyrics"),
            ("F", "Favourite the playing track"),
            ("(  )", "Previous or next chapter"),
        ],
    ),
    (
        "Music and search",
        &[
            ("Enter", "Open, or play as set in the settings"),
            ("P", "Menu of the item"),
            ("a", "Add to the queue"),
            ("N", "Play next"),
            ("H", "Play an album or playlist from here"),
            ("f", "Favourite"),
            ("x", "Select a track"),
            ("A", "Play or add the selected tracks"),
            ("i", "Details of a podcast or audiobook"),
            ("Backspace", "Back"),
            ("[  ]", "Previous or next 100 items"),
            ("o", "Sort"),
        ],
    ),
    (
        "Your own playlist",
        &[
            ("Delete", "Remove the track"),
            ("J  K", "Move the track down or up"),
        ],
    ),
    (
        "In the queue",
        &[
            ("Enter", "Play the item"),
            ("P", "Menu of the item"),
            ("Delete", "Remove the item"),
            ("J  K", "Move the item down or up"),
            ("c", "Clear the queue and stop"),
        ],
    ),
];

pub(crate) fn open(app: &mut App) {
    let entries = KEYS.iter().flat_map(|(section, keys)| {
        keys.iter().map(|(key, does)| Entry {
            section,
            label: format!("{key:<16}{does}"),
            action: Action::None,
        })
    });
    app.menu = Some(Menu {
        prompt: None,
        error: String::new(),
        player: None,
        title: TITLE.into(),
        entries: entries.collect(),
        cursor: 0,
        filter: String::new(),
        filtering: false,
        item: String::new(),
    });
}

pub(crate) fn is_open(menu: &Menu) -> bool {
    menu.title == TITLE
}

/// The keys that do something else here than in other menus. Nothing here needs
/// the server.
pub(crate) fn key(app: &mut App, key: KeyEvent) -> Option<Action> {
    let menu = app.menu.as_ref().filter(|menu| is_open(menu))?;
    match key.code {
        KeyCode::Enter => {
            let controls = menu.selected()?.label.starts_with(CONTROLS);
            app.menu = controls.then(|| Menu::new(app));
        }
        KeyCode::Char('M') if !menu.filtering => app.menu = Some(Menu::new(app)),
        KeyCode::Char('?') if !menu.filtering => app.menu = None,
        _ => return None,
    }
    Some(Action::None)
}
