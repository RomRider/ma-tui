use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ma_tui::{
    config::Config,
    keys::{Key, Shortcut, COUNT},
    settings::{only_display, show, Settings, Tab},
    ui::{Action, App, Focus},
};

fn key(name: &str) -> Key {
    Key::try_from(name.to_owned()).unwrap()
}

fn press(app: &mut App, code: KeyCode) -> Action {
    app.key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn ctrl(app: &mut App, code: KeyCode) -> Action {
    app.key(KeyEvent::new(code, KeyModifiers::CONTROL))
}

fn screen(app: &mut App, width: u16, height: u16) -> Vec<String> {
    let backend = ratatui::backend::TestBackend::new(width, height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|f| ma_tui::ui::draw(f, app)).unwrap();
    let cells = &terminal.backend().buffer().content;
    cells
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}

fn with(changes: &[(Shortcut, &[&str])]) -> App {
    let mut app = App::default();
    for (shortcut, keys) in changes {
        let keys = keys.iter().map(|name| key(name)).collect();
        app.keys.set(*shortcut, keys).unwrap();
    }
    app
}

/// The settings, open at a shortcut.
fn editing(shortcut: Shortcut) -> App {
    let config = Config::default();
    let mut settings = Settings::new(config.clone());
    settings.saved = Some(config.server);
    settings.tab = Tab::Shortcuts;
    settings.shortcut = shortcut as usize;
    App {
        settings: Some(settings),
        ..Default::default()
    }
}

fn settings(app: &App) -> &Settings {
    app.settings.as_ref().unwrap()
}

#[test]
fn a_shortcut_answers_to_its_new_key_and_no_longer_to_the_old_one() {
    let mut app = with(&[(Shortcut::Quit, &["Ctrl-Q", "x"])]);
    assert_eq!(press(&mut app, KeyCode::Char('q')), Action::None);
    assert_eq!(press(&mut app, KeyCode::Char('x')), Action::Quit);
    assert_eq!(ctrl(&mut app, KeyCode::Char('q')), Action::Quit);
    // These cannot be lost.
    assert_eq!(ctrl(&mut app, KeyCode::Char('c')), Action::Quit);
    // Typing is not affected.
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Char('x'));
    press(&mut app, KeyCode::Char('q'));
    assert_eq!(app.query, "xq");
}

#[test]
fn menus_and_details_follow_the_keys_for_moving_and_keep_their_own() {
    let mut app = with(&[
        (Shortcut::Down, &["e"]),
        (Shortcut::Help, &["g"]),
        (Shortcut::Players, &["t"]),
    ]);
    press(&mut app, KeyCode::Char('g'));
    let cursor = |app: &App| app.menu.as_ref().unwrap().cursor;
    press(&mut app, KeyCode::Char('j'));
    assert_eq!(cursor(&app), 0);
    press(&mut app, KeyCode::Char('e'));
    press(&mut app, KeyCode::Down);
    assert_eq!(cursor(&app), 2);
    press(&mut app, KeyCode::Char('g'));
    assert!(app.menu.is_none());

    app.details = Some(ma_tui::details::Details::loading("uri", "title"));
    press(&mut app, KeyCode::Char('t'));
    assert_eq!(app.status, "No transcript for this item");
    press(&mut app, KeyCode::Char('q'));
    assert!(app.details.is_none());
}

#[test]
fn the_mouse_does_what_it_says_whatever_the_keys_are() {
    let mut app = with(&[(Shortcut::Help, &["g"]), (Shortcut::Quit, &["?"])]);
    let rows = screen(&mut app, 120, 34);
    let column = rows[0]
        .find("Help")
        .map(|byte| rows[0][..byte].chars().count());
    let event = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: column.unwrap() as u16,
        row: 1,
        modifiers: KeyModifiers::NONE,
    };
    assert_eq!(ma_tui::mouse::event(&mut app, event), Some(Action::None));
    assert_eq!(app.menu.unwrap().title, "Keys");
}

#[test]
fn the_screen_names_the_keys_there_are() {
    let mut app = with(&[
        (Shortcut::Search, &["Ctrl-S"]),
        (Shortcut::Help, &["g"]),
        (Shortcut::ClearQueue, &[]),
        (Shortcut::PlayPause, &["w"]),
    ]);
    app.focus = Focus::Queue;
    let shown = screen(&mut app, 200, 50).join("\n");
    for text in [
        "Type g",
        "press Ctrl-S to search",
        "w pause/resume",
        "g help",
    ] {
        assert!(shown.contains(text), "{text}\n{shown}");
    }
    assert!(!shown.contains("clear queue"));
    assert!(!shown.contains('{') && !shown.contains('}'));
    press(&mut app, KeyCode::Char('g'));
    let menu = app.menu.as_ref().unwrap();
    let line = |does: &str| {
        let mut labels = menu.entries.iter().map(|entry| &entry.label);
        labels.find(|label| label.ends_with(does)).unwrap().clone()
    };
    assert!(line("Play or pause").starts_with("w "));
    assert!(line("Clear the queue and stop").starts_with("— "));
}

#[test]
fn only_changes_are_saved_and_they_are_read_back() {
    let mut config = Config::default();
    assert!(!toml::to_string(&config).unwrap().contains("keys"));
    let set = |config: &mut Config, shortcut, name: &str| {
        config.keys.set(shortcut, vec![key(name)]).unwrap()
    };
    set(&mut config, Shortcut::Next, "Ctrl-Right");
    // Taken from the library, which gets it back as soon as it is free.
    set(&mut config, Shortcut::Quit, "b");
    let text = toml::to_string_pretty(&config).unwrap();
    assert!(!text.contains("library ="), "{text}");
    let read = Config::parse(&text).unwrap();
    assert!(read.keys == config.keys);
    assert_eq!(read.keys.names(Shortcut::Library), "F3");
    config.keys.reset(Shortcut::Quit).unwrap();
    assert_eq!(config.keys.names(Shortcut::Library), "b  F3");
    config.keys.reset(Shortcut::Next).unwrap();
    assert!(config.keys.is_default());

    // Nothing but the screen changes, and it does at once.
    assert!(only_display(&config, &read));
    let mut app = App::default();
    show(&mut app, &read);
    assert_eq!(press(&mut app, KeyCode::Char('b')), Action::Quit);

    for wrong in [
        "nonsense = [\"x\"]",
        "quit = [\"Nonsense\"]",
        "quit = [\"Enter\"]",
        "quit = [\"y\"]\nstop = [\"y\"]",
        "settings = []",
        "quit = [\"F2\"]",
    ] {
        let text = format!("player_id = \"one\"\n[keys]\n{wrong}");
        assert!(Config::parse(&text).is_err(), "{wrong}");
    }
}

#[test]
fn a_key_is_set_added_removed_and_reset_in_the_settings() {
    let mut app = editing(Shortcut::Quit);
    let names = |app: &App, shortcut| settings(app).config.keys.names(shortcut);
    press(&mut app, KeyCode::Enter);
    assert!(screen(&mut app, 110, 30).concat().contains("press a key…"));
    // Not one that always does the same; the next one is taken.
    press(&mut app, KeyCode::Tab);
    assert!(settings(&app).message.contains("Tab always"));
    press(&mut app, KeyCode::Char('x'));
    // Another shortcut has it, so nothing happens without a yes.
    for (width, height) in [(110, 30), (50, 16)] {
        let shown = screen(&mut app, width, height).join("\n");
        for text in [
            "╭ Key already in use ",
            "x is used for \"Select a track\".",
            "no key left",
            "Use it for \"Quit\" instead?",
            "[ Yes ]  [ No ]",
        ] {
            assert!(shown.contains(text), "{text}\n{shown}");
        }
    }
    assert_eq!(ctrl(&mut app, KeyCode::Char('s')), Action::None);
    assert_eq!(press(&mut app, KeyCode::Esc), Action::None);
    assert!(settings(&app).config.keys.is_default());
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('x'));
    press(&mut app, KeyCode::Char('y'));
    assert_eq!(names(&app, Shortcut::Quit), "x");
    assert_eq!(names(&app, Shortcut::Select), "—");
    press(&mut app, KeyCode::Char('a'));
    ctrl(&mut app, KeyCode::Char('s'));
    assert_eq!(names(&app, Shortcut::Quit), "x  Ctrl-S");
    // Esc only ends the asking, and nothing is lost by it.
    press(&mut app, KeyCode::Enter);
    assert_eq!(press(&mut app, KeyCode::Esc), Action::None);
    assert_eq!(names(&app, Shortcut::Quit), "x  Ctrl-S");
    press(&mut app, KeyCode::Delete);
    assert_eq!(names(&app, Shortcut::Quit), "x");
    press(&mut app, KeyCode::Delete);
    assert_eq!(names(&app, Shortcut::Quit), "—");
    press(&mut app, KeyCode::Delete);
    press(&mut app, KeyCode::Char('r'));
    assert_eq!(names(&app, Shortcut::Quit), "q");
    assert!(settings(&app).config.keys.is_default());

    // There is always a way back.
    let mut app = editing(Shortcut::Settings);
    press(&mut app, KeyCode::Delete);
    assert_eq!(names(&app, Shortcut::Settings), "F2");
    assert!(settings(&app).message.contains("need a key"));
    let mut app = editing(Shortcut::Quit);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::F(2));
    assert_eq!(names(&app, Shortcut::Settings), "F2");
    assert_eq!(names(&app, Shortcut::Quit), "q");

    assert_eq!(ctrl(&mut app, KeyCode::Char('s')), Action::SaveSettings);
    assert_eq!(press(&mut app, KeyCode::Enter), Action::SaveSettings);
    assert_eq!(press(&mut app, KeyCode::Esc), Action::CloseSettings);
}

#[test]
fn the_tab_is_reached_and_every_shortcut_in_it_is_seen_at_any_size() {
    for (width, height) in [(110, 30), (60, 20), (50, 16)] {
        let mut app = editing(Shortcut::Controls);
        ctrl(&mut app, KeyCode::Left);
        assert!(screen(&mut app, width, height)
            .concat()
            .contains("Server URL"));
        ctrl(&mut app, KeyCode::Right);
        app.paste("not text");
        for shortcut in Shortcut::all() {
            let shown = screen(&mut app, width, height);
            let label: String = shortcut.label().chars().take(20).collect();
            assert!(
                shown.iter().any(|row| row.contains(&label)),
                "{label} {width}x{height}\n{}",
                shown.join("\n")
            );
            press(&mut app, KeyCode::Down);
        }
        assert_eq!(settings(&app).shortcut, COUNT);
        assert!(screen(&mut app, width, height)
            .concat()
            .contains("[ Save ]"));
        press(&mut app, KeyCode::Down);
        assert_eq!(settings(&app).shortcut, 0);
    }
}

#[test]
fn the_tabs_and_shortcuts_take_clicks() {
    let mut app = editing(Shortcut::Controls);
    let click = |app: &mut App, text: &str| {
        let rows = screen(app, 110, 30);
        let found = rows.iter().enumerate().find_map(|(y, row)| {
            let byte = row.find(text)?;
            Some((row[..byte].chars().count() as u16, y as u16))
        });
        let (column, row) = found.unwrap();
        let kind = MouseEventKind::Down(MouseButton::Left);
        let modifiers = KeyModifiers::NONE;
        ma_tui::mouse::event(
            app,
            MouseEvent {
                kind,
                column,
                row,
                modifiers,
            },
        )
    };
    click(&mut app, "General");
    assert!(settings(&app).tab == Tab::General);
    click(&mut app, "Shortcuts");
    assert!(settings(&app).tab == Tab::Shortcuts);
    click(&mut app, "Players");
    assert_eq!(settings(&app).shortcut, Shortcut::Players as usize);
    click(&mut app, "Players");
    press(&mut app, KeyCode::Char('D'));
    assert_eq!(settings(&app).config.keys.names(Shortcut::Players), "D");
    assert_eq!(click(&mut app, "Cancel"), Some(Action::None));
    assert_eq!(click(&mut app, "[ Yes ]"), Some(Action::CloseSettings));
}

#[test]
fn each_key_of_a_shortcut_is_changed_and_removed_by_itself() {
    let names = |app: &App| settings(app).config.keys.names(Shortcut::Next);
    let mut app = editing(Shortcut::Next);
    let set = |app: &mut App, char| {
        press(app, KeyCode::Enter);
        press(app, KeyCode::Char(char));
    };
    press(&mut app, KeyCode::Right);
    set(&mut app, 'w');
    assert_eq!(names(&app), ">  w  n");
    // The place after the last adds one, and there is nothing beyond it.
    for _ in 0..5 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Delete);
    assert_eq!(names(&app), ">  w  n");
    set(&mut app, 'e');
    assert_eq!(names(&app), ">  w  n  e");
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Delete);
    assert_eq!(names(&app), ">  w  e");
    // One it already has is not there twice.
    set(&mut app, '>');
    assert_eq!(names(&app), ">  w");
    // Another row starts from its first key.
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Up);
    set(&mut app, 'g');
    assert_eq!(names(&app), "g  w");

    // The same with the mouse: select, then change; + adds at once.
    let click = |app: &mut App, text: &str| {
        let rows = screen(app, 110, 30);
        let mut rows = rows.iter().enumerate();
        let (y, row) = rows.find(|(_, row)| row.contains("Next track")).unwrap();
        let column = row[..row.find(text).unwrap()].chars().count() as u16 + 1;
        let event = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        };
        ma_tui::mouse::event(app, event);
    };
    click(&mut app, " w ");
    click(&mut app, " w ");
    press(&mut app, KeyCode::Char('W'));
    assert_eq!(names(&app), "g  W");
    click(&mut app, " + ");
    press(&mut app, KeyCode::Char('E'));
    assert_eq!(names(&app), "g  W  E");

    // The selected one is seen where there is no room for all.
    for name in ["Ctrl-Alt-X", "Ctrl-Alt-Y", "Ctrl-Alt-Z"] {
        press(&mut app, KeyCode::Char('a'));
        app.key(key_event(name));
    }
    assert!(screen(&mut app, 50, 16).concat().contains("Ctrl-Alt-Z"));
}

fn key_event(name: &str) -> KeyEvent {
    let char = name.chars().last().unwrap().to_ascii_lowercase();
    KeyEvent::new(
        KeyCode::Char(char),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    )
}

#[test]
fn a_reset_asks_too_and_the_buttons_answer() {
    let mut app = editing(Shortcut::Library);
    let keys = &mut app.settings.as_mut().unwrap().config.keys;
    keys.set(Shortcut::Quit, vec![key("b")]).unwrap();
    let click = |app: &mut App, text: &str| {
        let rows = screen(app, 110, 30);
        let mut rows = rows.iter().enumerate();
        let (y, column) = rows
            .find_map(|(y, row)| Some((y, row[..row.find(text)?].chars().count())))
            .unwrap();
        let event = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: column as u16,
            row: y as u16,
            modifiers: KeyModifiers::NONE,
        };
        ma_tui::mouse::event(app, event)
    };
    let names = |app: &App, shortcut| settings(app).config.keys.names(shortcut);
    // All of it fits the smallest window, wrapped or not.
    press(&mut app, KeyCode::Char('r'));
    let shown = screen(&mut app, 50, 16).join("\n");
    assert!(shown.contains("Use it for \"Library\" instead?"), "{shown}");
    press(&mut app, KeyCode::Char('n'));
    // Anything but the button is a no, and does nothing else.
    for no in ["[ No ]", "General"] {
        press(&mut app, KeyCode::Char('r'));
        assert_eq!(click(&mut app, no), Some(Action::None));
        assert_eq!(names(&app, Shortcut::Library), "F3");
        assert!(settings(&app).tab == Tab::Shortcuts);
    }
    press(&mut app, KeyCode::Char('r'));
    click(&mut app, "[ Yes ]");
    assert_eq!(names(&app, Shortcut::Library), "b  F3");
    assert_eq!(names(&app, Shortcut::Quit), "—");
    // Its own keys are no reason to ask.
    press(&mut app, KeyCode::Char('r'));
    assert!(!screen(&mut app, 110, 30).concat().contains("[ Yes ]"));
}

#[test]
fn the_arrows_choose_the_answer_and_enter_gives_it() {
    let names = |app: &App| settings(app).config.keys.names(Shortcut::Quit);
    for (moves, expected) in [
        (&[][..], "x"),
        (&[KeyCode::Right][..], "q"),
        (&[KeyCode::Right, KeyCode::Right], "q"),
        (&[KeyCode::Right, KeyCode::Left], "x"),
        (&[KeyCode::Tab], "q"),
    ] {
        let mut app = editing(Shortcut::Quit);
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('x'));
        for code in moves {
            press(&mut app, *code);
            assert_eq!(names(&app), "q", "only Enter answers");
        }
        press(&mut app, KeyCode::Enter);
        assert_eq!(names(&app), expected, "{moves:?}");
        assert!(!screen(&mut app, 110, 30).concat().contains("[ Yes ]"));
    }
}

#[test]
fn leaving_the_settings_asks_only_when_something_would_be_lost() {
    let mut app = editing(Shortcut::Quit);
    assert_eq!(press(&mut app, KeyCode::Esc), Action::CloseSettings);
    // Changed and changed back is not changed.
    press(&mut app, KeyCode::Delete);
    press(&mut app, KeyCode::Char('r'));
    assert_eq!(press(&mut app, KeyCode::Esc), Action::CloseSettings);

    press(&mut app, KeyCode::Delete);
    for no in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('n')] {
        assert_eq!(press(&mut app, KeyCode::Esc), Action::None);
        assert!(screen(&mut app, 50, 16)
            .concat()
            .contains("Unsaved changes"));
        assert_eq!(press(&mut app, no), Action::None);
        assert!(!screen(&mut app, 50, 16)
            .concat()
            .contains("Unsaved changes"));
    }
    assert_eq!(settings(&app).config.keys.names(Shortcut::Quit), "—");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Left);
    assert_eq!(press(&mut app, KeyCode::Enter), Action::CloseSettings);

    // On the other tab, a password that was typed counts as well.
    let mut app = editing(Shortcut::Quit);
    ctrl(&mut app, KeyCode::Left);
    app.settings.as_mut().unwrap().password = "secret".into();
    assert_eq!(press(&mut app, KeyCode::Esc), Action::None);
    app.paste("not text");
    assert!(screen(&mut app, 110, 30)
        .concat()
        .contains("Unsaved changes"));
    assert_eq!(press(&mut app, KeyCode::Char('y')), Action::CloseSettings);
}
