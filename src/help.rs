//! The keys and what they do, as a menu that can be filtered and scrolled.

use crate::controls::{Entry, Menu};
use crate::keys::Shortcut;
use crate::ui::{Action, App};
use crossterm::event::{KeyCode, KeyEvent};

const TITLE: &str = "Keys";

/// Shortcuts that share a line with the next one, and what both do.
const PAIRS: [(Shortcut, &str); 7] = [
    (Shortcut::Down, "Move in the list"),
    (Shortcut::Previous, "Previous or next track"),
    (Shortcut::SeekBack, "Seek 10 seconds"),
    (Shortcut::VolumeUp, "Volume"),
    (Shortcut::PreviousChapter, "Previous or next chapter"),
    (Shortcut::PreviousPage, "Previous or next 100 items"),
    (Shortcut::MoveDown, "Move the item down or up"),
];

/// The keys that are always the same, below the shortcuts of their section.
const FIXED: [(&str, &str, &str); 5] = [
    ("Everywhere", "Home  End", "First or last row"),
    ("Everywhere", "Tab  Shift-Tab", "Next or previous pane"),
    ("Everywhere", "Esc", "Back, or close"),
    (
        "Music and search",
        "Enter",
        "Open, or play as set in the settings",
    ),
    ("Queue and your own playlists", "Enter", "Play the item"),
];

pub(crate) fn open(app: &mut App) {
    let entry = |section, keys: &str, does: &str| Entry {
        section,
        label: format!("{keys:<15} {does}"),
        action: Action::None,
    };
    let mut entries = Vec::new();
    let mut shortcuts = Shortcut::all().peekable();
    while let Some(shortcut) = shortcuts.next() {
        let section = shortcut.section();
        let mut keys = app.keys.names(shortcut);
        let mut does = shortcut.label();
        if let Some((_, both)) = PAIRS.iter().find(|(first, _)| *first == shortcut) {
            if let Some(second) = shortcuts.next() {
                keys = format!("{keys}  {}", app.keys.names(second));
            }
            does = both;
        }
        // These work beside the ones that can be changed.
        match shortcut {
            Shortcut::Down => keys.insert_str(0, "Up  Down  "),
            Shortcut::Quit => keys.push_str("  Ctrl-C"),
            _ => {}
        }
        entries.push(entry(section, &keys, does));
        if shortcuts
            .peek()
            .is_none_or(|next| next.section() != section)
        {
            let fixed = FIXED.iter().filter(|(of, ..)| *of == section);
            entries.extend(fixed.map(|(_, keys, does)| entry(section, keys, does)));
        }
    }
    app.menu = Some(Menu {
        prompt: None,
        error: String::new(),
        player: None,
        title: TITLE.into(),
        entries,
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
            let controls = menu.selected()?.label.ends_with(Shortcut::Controls.label());
            app.menu = controls.then(|| Menu::new(app));
        }
        KeyCode::Char('M') if !menu.filtering => app.menu = Some(Menu::new(app)),
        KeyCode::Char('?') if !menu.filtering => app.menu = None,
        _ => return None,
    }
    Some(Action::None)
}
