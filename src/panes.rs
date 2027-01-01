//! The screen: a library sidebar, one table, and the player at the bottom or,
//! when it is a big one, below the search.
//!
//! The library is the browser's home page, so it stays in the sidebar while what
//! was opened from it fills the table, and going back leads to it.
use crate::{
    config::PlayerSize,
    keys::Shortcut,
    mouse::{Pane, Spot},
    music::{Media, Target, PAGE_SIZE},
    now_playing, source,
    theme::Palette,
    ui::{self, App, Focus, Search, TrackView},
};
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Cell, Paragraph, Row, Table, TableState, Wrap},
    Frame,
};
use std::ops::Range;

/// From this width the queue has a column of its own beside the table.
const WIDE: u16 = 150;
/// Below this height the search row gives its lines to the table.
const TALL: u16 = 20;
const PLAYER: u16 = 6;
/// The most lines of a big player, and the fewest that make it one. With less
/// it is drawn as the small one.
const BIG: u16 = 14;
const LEAST_BIG: u16 = 8;

pub fn draw(frame: &mut Frame, app: &mut App, area: Rect) {
    let top = if area.height >= TALL || app.editing {
        3
    } else {
        0
    };
    let on_top = app.player_size == PlayerSize::Big;
    let player = if on_top {
        (area.height / 3).clamp(PLAYER, BIG)
    } else {
        PLAYER
    };
    let hints = if app.key_hints {
        // All of them where the library and players keep enough rows.
        let spare = area.height.saturating_sub(top + player + 24);
        ui::hint_rows(app, area.width as usize, spare.max(3) as usize)
    } else {
        Vec::new()
    };
    let [top_row, above, middle, below, hint_rows] = Layout::vertical([
        Constraint::Length(top),
        Constraint::Length(if on_top { player } else { 0 }),
        Constraint::Min(3),
        Constraint::Length(if on_top { 0 } else { player }),
        Constraint::Length(hints.len() as u16),
    ])
    .areas(area);
    let at_home = app.music.page.target == Target::Home;
    let searching = app.content == Focus::Search || app.focus == Focus::Search || app.editing;
    let covered = app.menu.is_some() || app.details.is_some();
    // The queue fills the table until something else does, and only then needs
    // a column beside it.
    let panel = now_playing::width(area.width);
    app.panel_fits = panel.is_some();
    let panel = panel.filter(|_| app.now_playing).unwrap_or(0);
    let wide = area.width - panel >= WIDE;
    let side = wide && (!at_home || searching || covered);
    if top > 0 {
        let queue = !covered && (app.showing_queue() || (at_home && !searching));
        draw_top(frame, app, top_row, queue, wide);
    }
    let columns = Layout::horizontal([
        Constraint::Length((area.width / 5).clamp(18, 28)),
        Constraint::Min(20),
        Constraint::Length(if side {
            ((area.width - panel) * 3 / 10).clamp(44, 70)
        } else {
            0
        }),
        Constraint::Length(panel),
    ])
    .split(middle);
    draw_sidebar(frame, app, columns[0]);

    if covered {
        let inner = pane(frame, columns[1], app.palette, BACK, true);
        if app.menu.is_some() {
            crate::controls::draw(frame, app, inner);
        } else {
            crate::details::draw(frame, app, inner);
        }
        back(app, columns[1], Spot::Back);
    } else if app.showing_queue() && !side {
        draw_queue(frame, app, columns[1], !at_home);
    } else if searching {
        draw_search(frame, app, columns[1]);
    } else if at_home {
        draw_queue(frame, app, columns[1], false);
    } else {
        draw_music(frame, app, columns[1]);
    }
    if side {
        draw_queue(frame, app, columns[2], false);
    }
    let covered = panel > 0 && now_playing::draw(frame, app, columns[3]);
    draw_playbar(frame, app, if on_top { above } else { below }, !covered);
    frame.render_widget(
        Paragraph::new(hints.join("\n")).style(Style::default().fg(app.palette.secondary)),
        hint_rows,
    );
}

/// A bordered pane, returning the area inside it. The focused one has the
/// accent colour on its border and title.
pub(crate) fn pane(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    title: &str,
    focused: bool,
) -> Rect {
    let colour = if focused {
        palette.accent
    } else {
        palette.secondary
    };
    let mut block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colour));
    if !title.is_empty() {
        let title = ui::fit_columns(title, area.width.saturating_sub(4) as usize);
        block = block.title(Span::styled(
            format!(" {title} "),
            Style::default().fg(colour).add_modifier(Modifier::BOLD),
        ));
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

/// Starts the title of a pane that there is a way back from.
const BACK: &str = "‹ Back";

/// Make that part of the title clickable, with the spaces around it.
fn back(app: &App, area: Rect, spot: Spot) {
    let label = Rect {
        x: area.x + 1,
        width: ui::columns(BACK) as u16 + 2,
        height: 1,
        ..area
    };
    app.mouse.add(label.intersection(area), spot);
}

/// Name a newer version at the right end of the search's border, as far as
/// there is room beside the title.
fn draw_update(frame: &mut Frame, app: &App, area: Rect) {
    let Some(version) = app.update else {
        return;
    };
    let room = (area.width as usize).saturating_sub(ui::columns("╭ Search ─╮"));
    let label = [
        format!(" MA-TUI {version} is available "),
        format!(" {version} available "),
        format!(" {version} "),
    ]
    .into_iter()
    .find(|label| ui::columns(label) < room);
    let Some(label) = label else {
        return;
    };
    let width = ui::columns(&label) as u16;
    let place = Rect {
        x: area.right() - 2 - width,
        width,
        height: 1,
        ..area
    };
    let style = Style::default()
        .fg(app.palette.accent)
        .add_modifier(Modifier::BOLD);
    frame.render_widget(Paragraph::new(label).style(style), place);
    app.mouse.add(place, Spot::Update);
}

/// How a box at the top says which key leads to it. A character by itself
/// would pass for something in the box.
fn typed(app: &App, shortcut: Shortcut) -> String {
    match app.keys.name(shortcut) {
        Some(key) if key.chars().count() == 1 => format!("Type {key}"),
        key => key.unwrap_or_default(),
    }
}

fn draw_top(frame: &mut Frame, app: &App, area: Rect, queue: bool, wide: bool) {
    let palette = app.palette;
    // A wide window has the queue on screen anyway, and a very narrow one needs
    // the room for the search.
    let button = area.width >= 60 && !wide;
    let parts = Layout::horizontal([
        Constraint::Min(20),
        Constraint::Length(if button { 9 } else { 0 }),
        Constraint::Length(10),
        Constraint::Length(12),
    ])
    .split(area);
    for (area, code) in [
        (parts[0], KeyCode::Char('/')),
        (parts[2], KeyCode::Char('?')),
        (parts[3], KeyCode::F(2)),
    ] {
        app.mouse.add(area, Spot::Key(code));
    }
    if button {
        app.mouse.add(parts[1], Spot::Queue);
    }
    let search = pane(frame, parts[0], palette, "Search", app.editing);
    draw_update(frame, app, parts[0]);
    let dim = Style::default().fg(palette.secondary);
    let line = if app.editing {
        Line::raw(format!("{}▏", app.query))
    } else if app.query.is_empty() {
        Line::styled(typed(app, Shortcut::Search), dim)
    } else {
        Line::styled(app.query.as_str(), dim)
    };
    frame.render_widget(Paragraph::new(line), search);
    let boxes = [
        (parts[1], "Queue", Shortcut::Queue, queue),
        (parts[2], "Help", Shortcut::Help, false),
        (parts[3], "Settings", Shortcut::Settings, false),
    ];
    for (area, title, shortcut, on) in boxes.into_iter().skip(usize::from(!button)) {
        let inner = pane(frame, area, palette, title, on);
        frame.render_widget(Paragraph::new(typed(app, shortcut)).style(dim), inner);
    }
}

/// How the cursor row looks: filled in the focused pane, quiet elsewhere.
fn cursor_style(palette: Palette, focused: bool) -> Style {
    if focused {
        palette.filled()
    } else {
        palette.selected()
    }
}

/// Rows of a table with an optional header, keeping the cursor in view.
struct Rows<'a> {
    pane: Pane,
    header: Vec<&'static str>,
    widths: Vec<Constraint>,
    rows: Vec<Row<'a>>,
    /// The index of each row in the whole list, which is what `cursor` is.
    among: Vec<usize>,
    cursor: usize,
    focused: bool,
}

impl Rows<'_> {
    fn draw(self, frame: &mut Frame, app: &App, area: Rect) {
        let palette = app.palette;
        let len = self.rows.len();
        let head = u16::from(!self.header.is_empty()).min(area.height);
        let body = Rect {
            y: area.y + head,
            height: area.height - head,
            ..area
        };
        let mut state = TableState::default()
            .with_offset(app.mouse.offset(self.pane, len, body.height as usize))
            .with_selected((len > 0).then(|| {
                let at = self.among.partition_point(|index| *index < self.cursor);
                at.min(len - 1)
            }));
        let mut table = Table::new(self.rows, self.widths)
            .column_spacing(2)
            .row_highlight_style(cursor_style(palette, self.focused));
        if !self.header.is_empty() {
            table = table.header(
                Row::new(self.header).style(
                    Style::default()
                        .fg(palette.accent)
                        .add_modifier(Modifier::BOLD),
                ),
            );
        }
        frame.render_stateful_widget(table, area, &mut state);
        app.mouse.scrolled(self.pane, state.offset());
        app.mouse.some(self.pane, body, state.offset(), &self.among);
    }
}

fn draw_sidebar(frame: &mut Frame, app: &App, area: Rect) {
    let palette = app.palette;
    let wanted = (app.players.len() as u16).max(1) + 2 + ui::connection_rows(app);
    let parts = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(wanted.min(area.height / 2).max(3)),
    ])
    .split(area);

    let at_home = app.music.page.target == Target::Home;
    let focused = app.focus == Focus::Library || (app.focus == Focus::Music && at_home);
    app.mouse.add(parts[0], Spot::Pane(Pane::Library));
    app.mouse.add(parts[1], Spot::Pane(Pane::Players));
    let library = pane(frame, parts[0], palette, "Library", focused);
    // The home page holds the cursor while it is current, and is first in the
    // history once something was opened from it.
    let home = if at_home {
        &app.music.page
    } else {
        app.music.history.first().unwrap_or(&app.music.page)
    };
    if home.target == Target::Home {
        Rows {
            pane: Pane::Library,
            header: vec![],
            widths: vec![Constraint::Min(1)],
            rows: home
                .items
                .iter()
                .map(|item| Row::new([item.title.as_str()]))
                .collect(),
            among: (0..home.items.len()).collect(),
            cursor: home.cursor,
            focused,
        }
        .draw(frame, app, library);
    }

    let focused = app.focus == Focus::Players;
    let area = pane(frame, parts[1], palette, "Players", focused);
    let rows = app.players.iter().enumerate().map(|(index, player)| {
        let state = if player.available {
            ui::transport(&player.state)
        } else {
            "✕"
        };
        let volume = player.volume.map_or(String::new(), |v| format!("{v}%"));
        let row = Row::new([
            Cell::new(state),
            Cell::new(player.name.as_str()),
            Cell::new(Line::raw(volume).alignment(Alignment::Right)),
        ]);
        // The speaker in use stands out, except under a filled cursor.
        if focused && index == app.player_cursor {
            row
        } else if app.selected_id.as_deref() == Some(player.id.as_str()) {
            row.style(
                Style::default()
                    .fg(palette.accent)
                    .add_modifier(Modifier::BOLD),
            )
        } else if !player.available {
            row.style(Style::default().fg(palette.secondary))
        } else {
            row
        }
    });
    let players = Rows {
        pane: Pane::Players,
        header: vec![],
        widths: vec![
            Constraint::Length(1),
            Constraint::Min(4),
            Constraint::Length(4),
        ],
        rows: rows.collect(),
        among: (0..app.players.len()).collect(),
        cursor: app.player_cursor,
        focused,
    };
    let area = ui::draw_connection(frame, app, area);
    if players.rows.is_empty() {
        if app.connected {
            notice(frame, area, palette, "No players");
        }
    } else {
        players.draw(frame, app, area);
    }
}

fn length(seconds: f64) -> String {
    if seconds > 0.0 {
        ui::duration(seconds)
    } else {
        String::new()
    }
}

/// How a list says where its items come from.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Code,
    Name,
    Nothing,
}

/// How to show the sources in a list, given whether names have room there.
/// Nothing is shown, and no room taken, where no item says where it is from.
fn shown<'a>(app: &App, roomy: bool, mut items: impl Iterator<Item = &'a Media>) -> Shown {
    use crate::config::Source;
    if app.source == Source::Off || items.all(|item| item.sources.is_empty()) {
        Shown::Nothing
    } else if app.source == Source::Column && roomy {
        Shown::Name
    } else {
        Shown::Code
    }
}

/// The columns a code takes, and those a name does.
const CODE: u16 = 3;
const NAME: u16 = 13;

fn code(sources: &[String], palette: Palette) -> Span<'static> {
    let colour = source::colour(sources).unwrap_or(palette.secondary);
    Span::styled(source::code(sources), Style::default().fg(colour))
}

fn source_name(sources: &[String], palette: Palette) -> Span<'static> {
    let name = ui::fit_columns(&source::label(sources), NAME as usize);
    Span::styled(name, Style::default().fg(palette.secondary))
}

/// Spell out the sources of the selected item in the bottom border of `area`.
fn spell_out(frame: &mut Frame, app: &App, area: Rect, item: Option<&Media>) {
    let Some(item) = item.filter(|item| !item.sources.is_empty()) else {
        return;
    };
    if app.source == crate::config::Source::Off || area.height < 3 {
        return;
    }
    let names = source::names(&item.sources);
    let names = ui::fit_columns(&names, area.width.saturating_sub(6) as usize);
    let text = format!(" {names} ");
    let place = Rect {
        x: area.x + 2,
        y: area.bottom() - 1,
        width: ui::columns(&text) as u16,
        height: 1,
    };
    frame.render_widget(
        Paragraph::new(text).style(Style::default().fg(app.palette.accent)),
        place.intersection(area),
    );
}

/// Text in place of rows, for a pane that has none.
pub(crate) fn notice(frame: &mut Frame, area: Rect, palette: Palette, text: &str) {
    frame.render_widget(
        Paragraph::new(text)
            .style(Style::default().fg(palette.secondary))
            .wrap(Wrap { trim: false }),
        area,
    );
}

const NO_MATCH: &str = "Nothing matches the filter. Esc clears it.";

/// How many rows a pane has, and how many of them its filter leaves.
fn count(app: &App, focus: Focus, shown: usize, all: usize) -> String {
    if app.filter(focus).is_empty() {
        all.to_string()
    } else {
        format!("{shown} of {all}")
    }
}

/// The filter of a pane at the right of its top border: what it is, or how to
/// start one where the title leaves room to say so.
fn filter_label(frame: &mut Frame, app: &App, area: Rect, pane: Pane, focused: bool) {
    let focus = match pane {
        Pane::Queue => Focus::Queue,
        Pane::Search => Focus::Search,
        _ => Focus::Music,
    };
    if area.width < 12 || area.height == 0 {
        return;
    }
    let row = area.y;
    let right = area.right() - 1;
    let free = (area.x + 1..right)
        .rev()
        .take_while(|x| frame.buffer_mut()[(*x, row)].symbol() == "─")
        .count();
    let typing = app.narrowing && focused;
    let filter = app.filter(focus);
    let searched = pane == Pane::Music
        && matches!(
            app.music.page.target,
            Target::Library {
                search: Some(_),
                ..
            }
        );
    let label = if typing || !filter.is_empty() {
        // The filter matters more than the end of a long title.
        let room = free.max(24).min(area.width as usize - 2);
        let cursor = if typing { "▏" } else { "" };
        let around = ui::columns("  Filter:  ✕ ") + cursor.len().min(1);
        // What was typed last is what one wants to see.
        let mut text = filter;
        while ui::columns(text) > room.saturating_sub(around) {
            let mut rest = text.chars();
            rest.next();
            text = rest.as_str();
        }
        format!(" Filter: {text}{cursor} ✕ ")
    } else if searched {
        " Filter ✕ ".into()
    } else {
        " t Filter ".into()
    };
    let width = ui::columns(&label);
    if !typing && filter.is_empty() && free < width + 1 {
        return;
    }
    let palette = app.palette;
    let colour = if focused || !filter.is_empty() || searched {
        palette.accent
    } else {
        palette.secondary
    };
    let place = Rect {
        x: right - (width as u16).min(area.width - 2),
        y: row,
        width: (width as u16).min(area.width - 2),
        height: 1,
    };
    frame.render_widget(
        Paragraph::new(label).style(Style::default().fg(colour)),
        place,
    );
    app.mouse.add(place, Spot::Filter(pane));
}

/// The album of a queued track, or nothing for what has none, like an episode.
fn queue_album(item: &TrackView) -> &str {
    match &item.media {
        Some(media) if media.kind == "track" => &media.album,
        _ => "",
    }
}

fn draw_queue(frame: &mut Frame, app: &App, area: Rect, covers: bool) {
    let palette = app.palette;
    let focused = app.focus == Focus::Queue;
    app.mouse.add(area, Spot::Pane(Pane::Queue));
    let among = app.visible(Focus::Queue);
    let mut title = format!(
        "Queue · {}",
        count(app, Focus::Queue, among.len(), app.queue.len())
    );
    if covers {
        title = format!("{BACK} · {title}");
        back(app, area, Spot::Browser);
    }
    let outer = area;
    let area = pane(frame, area, palette, &title, focused);
    if app.queue.is_empty() {
        let text = "Nothing queued. Open something from the library, or press {search} to search.";
        return notice(frame, area, palette, &app.keys.prose(text));
    }
    filter_label(frame, app, outer, Pane::Queue, focused);
    if among.is_empty() {
        return notice(frame, area, palette, NO_MATCH);
    }
    let playing = app.queue_details["current_item"]["queue_item_id"]
        .as_str()
        .unwrap_or_default();
    // Beside the table there is no room for a column of artists, so they follow
    // the titles there.
    let roomy = area.width >= 60;
    let media = app.queue.iter().filter_map(|track| track.media.as_ref());
    let shown = shown(app, area.width >= 80, media);
    // As in a listing of tracks. Until there is room, albums follow the artists.
    let albums = area.width >= if shown == Shown::Name { 100 } else { 90 }
        && app.queue.iter().any(|track| !queue_album(track).is_empty());
    // What the number, the length and the space around them leave.
    let mut room = area.width.saturating_sub(3 + 7 + 2 * 2) as usize;
    if shown == Shown::Code {
        room = room.saturating_sub(CODE as usize + 2);
    }
    let rows = among.iter().map(|&index| {
        let track = &app.queue[index];
        let current = !playing.is_empty() && track.id == playing;
        let number = if current {
            "▶".into()
        } else {
            (index + 1).to_string()
        };
        let sources = track.media.as_ref().map_or(&[][..], |m| &m.sources);
        let mut cells = vec![Cell::new(Line::raw(number).alignment(Alignment::Right))];
        if shown == Shown::Code {
            cells.push(Cell::new(code(sources, palette)));
        }
        cells.push(if roomy {
            Cell::new(track.title.as_str())
        } else {
            Cell::new(credited(&track.title, &track.artist, room, palette))
        });
        if roomy {
            let album = queue_album(track);
            // Without an album there is nothing to take out of the byline.
            cells.push(Cell::new(match &track.media {
                Some(media) if albums && !album.is_empty() => media.artist.as_str(),
                _ => track.artist.as_str(),
            }));
            if albums {
                cells.push(Cell::new(album));
            }
        }
        if shown == Shown::Name {
            cells.push(Cell::new(source_name(sources, palette)));
        }
        cells.push(Cell::new(length(track.duration)));
        let row = Row::new(cells);
        if current && !(focused && index == app.queue_cursor) {
            row.style(Style::default().fg(palette.accent))
        } else {
            row
        }
    });
    let mut header = vec!["  #", "Title"];
    let mut widths = vec![Constraint::Length(3), Constraint::Fill(3)];
    if shown == Shown::Code {
        header.insert(1, "");
        widths.insert(1, Constraint::Length(CODE));
    }
    if roomy {
        header.push("Artist");
        widths.push(Constraint::Fill(2));
    }
    if albums {
        header.push("Album");
        widths.push(Constraint::Fill(2));
    }
    if shown == Shown::Name {
        header.push("Source");
        widths.push(Constraint::Length(NAME));
    }
    header.push("Length");
    widths.push(Constraint::Length(7));
    Rows {
        header,
        widths,
        rows: rows.collect(),
        among: among.clone(),
        pane: Pane::Queue,
        cursor: app.queue_cursor,
        focused,
    }
    .draw(frame, app, area);
    if focused {
        let item = app.queue.get(app.queue_cursor);
        spell_out(frame, app, outer, item.and_then(|item| item.media.as_ref()));
    }
}

/// A title with its artist after it, in `width` columns. When both do not fit,
/// a long title still leaves the artist two fifths of them.
fn credited(title: &str, artist: &str, width: usize, palette: Palette) -> Line<'static> {
    const BETWEEN: &str = " · ";
    if artist.is_empty() {
        return Line::raw(ui::fit_columns(title, width));
    }
    let width = width.saturating_sub(ui::columns(BETWEEN));
    let kept = ui::columns(artist).min(width * 2 / 5);
    let title = ui::fit_columns(title, width - kept);
    let artist = ui::fit_columns(artist, width - ui::columns(&title));
    Line::from(vec![
        Span::raw(title),
        Span::styled(
            format!("{BETWEEN}{artist}"),
            Style::default().fg(palette.secondary),
        ),
    ])
}

fn mark(selected: bool, favorite: bool) -> &'static str {
    match (selected, favorite) {
        (true, true) => "✓♥",
        (true, false) => "✓",
        (false, true) => " ♥",
        _ => "",
    }
}

/// The kinds a search returns, by the row of panels they go in, and what their
/// panel is called.
const KINDS: [(&str, &str, usize); 7] = [
    ("track", "Tracks", 0),
    ("artist", "Artists", 0),
    ("album", "Albums", 1),
    ("playlist", "Playlists", 1),
    ("radio", "Radio", 2),
    ("audiobook", "Audiobooks", 2),
    ("podcast", "Podcasts", 2),
];

/// One panel for each kind of result. Where they do not all fit there is only
/// the current one, and Tab leads to the others.
fn draw_search(frame: &mut Frame, app: &App, area: Rect) {
    app.mouse.add(area, Spot::Pane(Pane::Search));
    let focused = app.focus == Focus::Search && !app.editing;
    if app.results.is_empty() {
        back(app, area, Spot::Browser);
        let title = match app.search {
            // How many there are is not known yet.
            Search::Waiting(_) | Search::Failed(_) => format!("{BACK} · Results"),
            _ => format!("{BACK} · Results · 0"),
        };
        let area = pane(frame, area, app.palette, &title, focused);
        return notice(
            frame,
            area,
            app.palette,
            app.search
                .note(&app.keys)
                .unwrap_or_else(|| app.keys.prose("Press {search} to search every provider."))
                .as_str(),
        );
    }
    let panels = app.search_panels();
    if panels.is_empty() {
        back(app, area, Spot::Browser);
        let title = format!("{BACK} · Results · 0 of {}", app.results.len());
        let inner = pane(frame, area, app.palette, &title, focused);
        filter_label(frame, app, area, Pane::Search, focused);
        return notice(frame, inner, app.palette, NO_MATCH);
    }
    let mut rows: [Vec<(usize, Range<usize>)>; 3] = Default::default();
    for (kind, (name, _, row)) in KINDS.iter().enumerate() {
        let found = panels
            .iter()
            .find(|panel| app.results[panel.start].kind() == *name);
        if let Some(panel) = found {
            rows[*row].push((kind, panel.clone()));
        }
    }
    let known: usize = rows.iter().map(Vec::len).sum();
    let rows: Vec<_> = rows.into_iter().filter(|row| !row.is_empty()).collect();
    let across = rows.iter().map(Vec::len).max().unwrap_or(1) as u16;
    if known < panels.len()
        || area.height < 4 * rows.len() as u16
        || area.width < 24 * across.max(1)
    {
        let at = panels.iter().position(|p| p.contains(&app.search_cursor));
        let at = at.unwrap_or(0);
        let kind = app.results[panels[at].start].kind();
        let kind = KINDS.iter().position(|(name, ..)| *name == kind);
        let more = (panels.len() > 1).then(|| format!(" · {} of {}", at + 1, panels.len()));
        let more = more.unwrap_or_default();
        draw_results(frame, app, area, kind, panels[at].clone(), &more, true);
        return filter_label(frame, app, area, Pane::Search, focused);
    }
    let heights = Layout::vertical(rows.iter().map(|_| Constraint::Fill(1))).split(area);
    let mut first = true;
    for (row, area) in rows.into_iter().zip(heights.iter()) {
        let widths = Layout::horizontal(row.iter().map(|_| Constraint::Fill(1))).split(*area);
        for ((kind, panel), area) in row.into_iter().zip(widths.iter()) {
            draw_results(frame, app, *area, Some(kind), panel, "", first);
            first = false;
        }
    }
    // It is for all of them, and goes in the corner of the top right one.
    filter_label(frame, app, area, Pane::Search, focused);
}

/// The results in `panel`. `first` is the panel that leads back.
fn draw_results(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    kind: Option<usize>,
    panel: Range<usize>,
    more: &str,
    first: bool,
) {
    let palette = app.palette;
    let current = panel.contains(&app.search_cursor);
    let focused = current && app.focus == Focus::Search && !app.editing;
    let name = kind.map_or("Results", |kind| KINDS[kind].1);
    let mut among = app.visible(Focus::Search);
    among.retain(|index| panel.contains(index));
    let found = || among.iter().map(|index| &app.results[*index]);
    let count = count(app, Focus::Search, among.len(), panel.len());
    let mut title = format!("{name} · {count}{more}");
    if first {
        back(app, area, Spot::Browser);
        title = format!("{BACK} · {title}");
    }
    let marks: Vec<_> = found()
        .map(|track| {
            let media = track.media.as_ref();
            let selected = media.is_some_and(|media| app.search_selection.contains(&media.uri));
            mark(selected, media.is_some_and(|media| media.favorite))
        })
        .collect();
    let selected = marks.iter().filter(|mark| mark.contains('✓')).count();
    if selected > 0 {
        title.push_str(&format!(" · {selected} selected"));
    }
    let inner = pane(frame, area, palette, &title, focused);
    // The marks take their room only where there are any.
    let lead = if marks.iter().all(|mark| mark.is_empty()) {
        0
    } else {
        3
    };
    let media = found().filter_map(|track| track.media.as_ref());
    let shown = shown(app, inner.width >= 50, media);
    let taken = match shown {
        Shown::Code => CODE + 1,
        Shown::Name => NAME + 1,
        Shown::Nothing => 0,
    };
    let room = inner.width.saturating_sub(lead + taken) as usize;
    let rows = found().zip(marks).map(|(track, mark)| {
        // The panel says what `title` has in front.
        let title = track.media.as_ref().map_or(&track.title, |m| &m.title);
        let mut line = credited(title, &track.artist, room, palette);
        if lead > 0 {
            let mark = format!("{mark:<0$}", lead as usize);
            line.spans.insert(0, Span::raw(mark));
        }
        let sources = track.media.as_ref().map_or(&[][..], |m| &m.sources);
        match shown {
            Shown::Code => {
                let code = code(sources, palette);
                let gap = (CODE as usize + 1).saturating_sub(code.width());
                line.spans.insert(0, Span::raw(" ".repeat(gap)));
                line.spans.insert(0, code);
            }
            Shown::Name => {
                let name = source_name(sources, palette);
                let used = line.width() + name.width();
                let gap = (inner.width as usize).saturating_sub(used);
                line.push_span(" ".repeat(gap));
                line.push_span(name);
            }
            Shown::Nothing => {}
        }
        Row::new([line])
    });
    let table =
        Table::new(rows, [Constraint::Fill(1)]).row_highlight_style(cursor_style(palette, focused));
    let visible = inner.height as usize;
    let place = &app.mouse.panels[kind.unwrap_or(0)];
    let offset = place.get().min(among.len().saturating_sub(visible));
    let mut state = TableState::default()
        .with_offset(offset)
        .with_selected(current.then(|| among.partition_point(|index| *index < app.search_cursor)));
    frame.render_stateful_widget(table, inner, &mut state);
    place.set(state.offset());
    app.mouse.some(Pane::Search, inner, state.offset(), &among);
    if focused {
        let item = app.results.get(app.search_cursor);
        spell_out(frame, app, area, item.and_then(|item| item.media.as_ref()));
    }
}

/// What the browser's title says about the page beside its name.
fn listing(app: &App) -> String {
    let page = &app.music.page;
    let mut title = page.title.clone();
    if !page.selected.is_empty() {
        title.push_str(&format!(" · {} selected", page.selected.len()));
    }
    if let Target::Library { search, order, .. } = &page.target {
        if let Some(search) = search {
            title.push_str(&format!(" · filter \"{search}\""));
        }
        title.push_str(&format!(" · {}", order.label()));
    }
    title
}

/// Number the page of a list that has more than one in the bottom border of
/// `area`, between what leads to the others. Without the mouse that is their
/// keys. Returns the columns this takes.
fn page_label(frame: &mut Frame, app: &App, area: Rect, focused: bool) -> u16 {
    let page = &app.music.page;
    let Some(offset) = page.offset() else {
        return 0;
    };
    if (offset < PAGE_SIZE && page.next.is_none()) || area.height < 3 {
        return 0;
    }
    let number = (offset / PAGE_SIZE + 1).to_string();
    let label = |full: bool| {
        let end = |next: bool| {
            let there = if next {
                page.next.is_some()
            } else {
                offset >= PAGE_SIZE
            };
            // Neither does anything until the page is there.
            if !there || app.music.loading {
                return None;
            }
            if !app.mouse.enabled {
                let shortcut = if next {
                    Shortcut::NextPage
                } else {
                    Shortcut::PreviousPage
                };
                return app.keys.name(shortcut);
            }
            let text = match (next, full) {
                (false, true) => "‹ Prev",
                (false, false) => "‹",
                (true, true) => "Next ›",
                (true, false) => "›",
            };
            Some(text.to_owned())
        };
        let (gap, middle) = if full {
            (" · ", format!("page {number}"))
        } else {
            (" ", number.clone())
        };
        let before = end(false).map_or(" ".into(), |text| format!(" {text}{gap}"));
        let after = end(true).map_or(" ".into(), |text| format!("{gap}{text} "));
        [before, middle, after]
    };
    let wide = |label: &[String; 3]| ui::columns(&label.concat()) as u16;
    let mut parts = label(true);
    // The other half is for the source of the selected item.
    if wide(&parts) > area.width / 2 {
        parts = label(false);
    }
    let width = wide(&parts);
    if width + 2 > area.width {
        return 0;
    }
    let place = Rect {
        x: area.right() - 1 - width,
        y: area.bottom() - 1,
        width,
        height: 1,
    };
    let colour = if focused {
        app.palette.accent
    } else {
        app.palette.secondary
    };
    frame.render_widget(
        Paragraph::new(parts.concat()).style(Style::default().fg(colour)),
        place,
    );
    if app.mouse.enabled {
        let [before, _, after] = parts.map(|part| ui::columns(&part) as u16);
        let end = |x, width| Rect { x, width, ..place };
        if before > 1 {
            app.mouse.add(end(place.x, before), Spot::Page(false));
        }
        if after > 1 {
            let x = place.right() - after;
            app.mouse.add(end(x, after), Spot::Page(true));
        }
    }
    width
}

fn draw_music(frame: &mut Frame, app: &App, area: Rect) {
    let palette = app.palette;
    let browser = &app.music;
    let focused = app.focus == Focus::Music;
    app.mouse.add(area, Spot::Pane(Pane::Music));
    back(app, area, Spot::Back);
    let mut title = format!("{BACK} · {}", listing(app));
    let among = app.visible(Focus::Music);
    if !app.filter(Focus::Music).is_empty() {
        let all = browser.page.items.len();
        title.push_str(&format!(" · {} of {all}", among.len()));
    }
    let outer = area;
    let mut area = pane(frame, area, palette, &title, focused);
    let taken = page_label(frame, app, outer, focused);
    if !browser.filtering && !browser.loading && browser.error.is_empty() {
        let searched = matches!(
            &browser.page.target,
            Target::Library {
                search: Some(_),
                ..
            }
        );
        if searched || !browser.page.items.is_empty() {
            filter_label(frame, app, outer, Pane::Music, focused);
        }
    }
    if browser.filtering {
        let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(area);
        frame.render_widget(
            Paragraph::new(format!(
                "Filter: {}▏  [Enter apply · Esc cancel]",
                browser.filter_input
            )),
            rows[0],
        );
        area = rows[1];
    }
    if browser.loading {
        return notice(frame, area, palette, "Loading…");
    } else if !browser.error.is_empty() {
        let text = format!("{}\n\nr retries · Backspace goes back", browser.error);
        return notice(frame, area, palette, &text);
    } else if browser.page.items.is_empty() {
        return notice(frame, area, palette, "Nothing here. Backspace goes back.");
    } else if among.is_empty() {
        return notice(frame, area, palette, NO_MATCH);
    }

    let items = &browser.page.items;
    let tracks = items.iter().all(|item| item.kind == "track");
    let timed = items.iter().any(|item| item.duration > 0.0);
    let shown = shown(app, area.width >= 80, items.iter());
    // Every track of an album page names the same album.
    let albums = tracks
        && area.width >= if shown == Shown::Name { 100 } else { 90 }
        && !matches!(browser.page.target, Target::Album { .. })
        && items.iter().any(|item| !item.album.is_empty());
    let first = match &browser.page.target {
        Target::Library { offset, .. } => *offset,
        _ => 0,
    };
    let rows = among.iter().map(|&index| {
        let item: &Media = &items[index];
        let number = (first + index + 1).to_string();
        let selected = browser.page.selected.contains(&item.uri);
        let mut cells = vec![
            Cell::new(Line::raw(number).alignment(Alignment::Right)),
            Cell::new(mark(selected, item.favorite)),
            Cell::new(item.title.as_str()),
            Cell::new(if tracks && !item.artist.is_empty() {
                item.artist.as_str()
            } else if item.kind == "folder" {
                ""
            } else {
                item.detail.as_str()
            }),
        ];
        if shown == Shown::Code {
            cells.insert(1, Cell::new(code(&item.sources, palette)));
        }
        if albums {
            cells.push(Cell::new(item.album.as_str()));
        }
        if shown == Shown::Name {
            cells.push(Cell::new(source_name(&item.sources, palette)));
        }
        if timed {
            cells.push(Cell::new(length(item.duration)));
        }
        let row = Row::new(cells);
        if item.available {
            row
        } else {
            row.style(
                Style::default()
                    .fg(palette.secondary)
                    .add_modifier(Modifier::CROSSED_OUT),
            )
        }
    });
    let mut header = vec![
        "   #",
        "",
        "Title",
        if tracks { "Artist" } else { "Details" },
    ];
    let mut widths = vec![
        Constraint::Length(4),
        Constraint::Length(2),
        Constraint::Fill(3),
        // Details end in how far an episode was played.
        Constraint::Fill(if tracks { 2 } else { 3 }),
    ];
    if shown == Shown::Code {
        header.insert(1, "");
        widths.insert(1, Constraint::Length(CODE));
    }
    if albums {
        header.push("Album");
        widths.push(Constraint::Fill(2));
    }
    if shown == Shown::Name {
        header.push("Source");
        widths.push(Constraint::Length(NAME));
    }
    if timed {
        header.push("Length");
        widths.push(Constraint::Length(7));
    }
    Rows {
        header,
        widths,
        rows: rows.collect(),
        among: among.clone(),
        pane: Pane::Music,
        cursor: browser.page.cursor,
        focused,
    }
    .draw(frame, app, area);
    if focused {
        let room = Rect {
            width: outer.width - taken,
            ..outer
        };
        spell_out(frame, app, room, items.get(browser.page.cursor));
    }
}

/// The buttons of the player that fit in `width`: what each says, the key it
/// stands for and whether what it switches is on. Without the mouse they would
/// do nothing, so there are none.
fn buttons(app: &App, width: u16) -> Vec<(&'static str, KeyCode, bool)> {
    if !app.mouse.enabled {
        return Vec::new();
    }
    let queue = &app.queue_details;
    let repeats = matches!(queue["repeat_mode"].as_str(), Some("all" | "one"));
    let liked = queue["current_item"]["media_item"]["favorite"] == true;
    let mut buttons = vec![
        ("[Prev]", KeyCode::Char('<'), false),
        ("[Play/Pause]", KeyCode::Char(' '), false),
        ("[Next]", KeyCode::Char('>'), false),
        (
            "[Shuffle]",
            KeyCode::Char('z'),
            queue["shuffle_enabled"] == true,
        ),
        ("[Repeat]", KeyCode::Char('l'), repeats),
        ("[Like]", KeyCode::Char('F'), liked),
        ("[Vol-]", KeyCode::Char('-'), false),
        ("[Vol+]", KeyCode::Char('+'), false),
    ];
    let fits = |buttons: &[(&str, KeyCode, bool)]| {
        let wide: usize = buttons.iter().map(|(label, ..)| label.len() + 1).sum();
        wide <= width as usize + 1
    };
    if !fits(&buttons) {
        // The title of the player has these two, and the menu the third.
        buttons.drain(3..6);
    }
    if !fits(&buttons) {
        buttons.clear();
    }
    buttons
}

/// The least columns a line of lyrics is worth showing in.
const SUNG: usize = 20;

/// The lyrics at the right of the title and the artist, as far as these leave
/// room.
fn draw_sung(frame: &mut Frame, app: &App, text: Rect, taken: [usize; 2]) {
    // A gap before them, and a column off the border.
    let room = taken.map(|taken| (text.width as usize).saturating_sub(taken + 4));
    // The next line alone would pass for the one being sung.
    if room[0] < SUNG {
        return;
    }
    let styles = [app.palette.accent, app.palette.secondary];
    for (row, line) in crate::lyrics::in_brief(app).into_iter().enumerate() {
        let Some(line) = line.filter(|_| room[row] >= SUNG) else {
            continue;
        };
        let line = ui::fit_columns(line, room[row]);
        let width = ui::columns(&line) as u16;
        frame.render_widget(
            Paragraph::new(line).style(Style::default().fg(styles[row])),
            Rect {
                x: text.right() - width - 1,
                y: text.y + row as u16,
                width,
                height: 1,
            },
        );
    }
}

fn draw_playbar(frame: &mut Frame, app: &mut App, area: Rect, cover: bool) {
    app.mouse.add(area, Spot::Player);
    let palette = app.palette;
    let dim = Style::default().fg(palette.secondary);
    let player = app.shown_player();
    let state = player.map_or("", |p| p.state.as_str()).to_owned();
    let mut title = match player {
        Some(p) if !p.available => format!("{} (unavailable)", p.name),
        Some(p) => p.name.clone(),
        None => "No player selected".into(),
    };
    if app.demo {
        title.insert_str(0, "OFFLINE DEMO | ");
    }
    // Before the rest, which a narrow window cuts off.
    if let Some(sleep) = &app.sleep {
        title.push_str(&format!(" | {sleep}"));
    }
    if !app.queue_id.is_empty() && app.queue_details["is_dynamic"] != true {
        let shuffle = app.queue_details["shuffle_enabled"] == true;
        let repeat = match app.queue_details["repeat_mode"].as_str() {
            Some("all") => "All",
            Some("one") => "One",
            _ => "Off",
        };
        let shuffle = if shuffle { "On" } else { "Off" };
        for (label, key) in [
            (format!("Shuffle: {shuffle}"), 'z'),
            (format!("Repeat: {repeat}"), 'l'),
        ] {
            title.push_str(" | ");
            // The title starts after the corner and a space.
            let label_area = Rect {
                x: area.x + 2 + ui::columns(&title) as u16,
                y: area.y,
                width: label.len() as u16,
                height: 1,
            };
            app.mouse
                .add(label_area.intersection(area), Spot::Key(KeyCode::Char(key)));
            title.push_str(&label);
        }
    }
    match player {
        Some(p) if p.details["volume_muted"] == true => title.push_str(" | Muted"),
        Some(p) => {
            if let Some(volume) = p.volume {
                title.push_str(&format!(" | Volume: {volume}%"));
            }
        }
        None => {}
    }
    let title_width = ui::columns(&title) as u16;
    let mut inner = pane(frame, area, palette, &title, false);
    let mut quality =
        crate::presentation::quality(&app.queue_details, player.map(|p| p.id.as_str()));
    // Where it comes from goes before what it is.
    if app.source != crate::config::Source::Off {
        if let Some(playing) = source::playing(&app.queue_details) {
            if let Some(first) = quality.first_mut() {
                first.insert_str(0, " · ");
            }
            quality.insert(0, source::name(&playing).to_string());
        }
    }
    // In the border, where no long title or message takes its place. As much of
    // it as fits there.
    let quality = (1..=quality.len())
        .rev()
        .map(|parts| quality[..parts].concat())
        .find(|text| ui::columns(text) + 6 <= area.width as usize);
    if let Some(quality) = quality {
        let width = ui::columns(&quality) as u16 + 2;
        if area.height > 1 {
            let label = Rect {
                x: area.right() - width - 2,
                y: area.bottom() - 1,
                width,
                height: 1,
            };
            frame.render_widget(Paragraph::new(format!(" {quality} ")).style(dim), label);
        }
    }

    if let Some(art) = app.artwork.as_ref().filter(|_| cover) {
        let pixels = app.renderer.draws_pixels();
        let cell = app.cell.filter(|_| pixels);
        let (width, height) = crate::artwork::square(inner.width / 4, inner.height, cell);
        let parts = Layout::horizontal([Constraint::Length(width), Constraint::Min(10)])
            .spacing(1)
            .split(inner);
        if pixels {
            // Written after the frame; the cells are only claimed here.
            app.artwork_area = Some(Rect { height, ..parts[0] });
        } else {
            frame.render_widget(Paragraph::new(art.half_blocks(width, height)), parts[0]);
        }
        app.mouse
            .add(Rect { height, ..parts[0] }, Spot::Key(KeyCode::Char('v')));
        inner = parts[1];
    }
    let big = app.player_size == PlayerSize::Big && area.height >= LEAST_BIG;
    let rows = Layout::vertical([
        Constraint::Length(if big { inner.height - 1 } else { 3 }),
        Constraint::Length(1),
    ])
    .split(inner);

    // The spectrum shares the rows of the text, and only when there is
    // something to hear on this computer.
    let mut text = rows[0];
    // The buttons and messages have the last line, across all of it.
    let last = Rect {
        y: text.bottom() - 1,
        height: 1,
        ..text
    };
    if big {
        text.height -= 1;
        let width = text.width * 9 / 20;
        let shown = crate::lyrics::in_player(app)
            && app.queue_details["current_item"].is_object()
            && matches!(now_playing::lyrics_state(app), now_playing::Lyrics::Shown);
        if shown && width as usize >= SUNG {
            let parts = Layout::horizontal([Constraint::Min(1), Constraint::Length(width)])
                .spacing(2)
                .split(text);
            // Over the words, or after the title where that is longer.
            let x = (parts[1].x - 1).max(area.x + 4 + title_width);
            let border = Rect {
                x,
                y: area.y,
                width: (area.right() - 1).saturating_sub(x),
                height: 1,
            };
            now_playing::draw_lyrics(frame, app, parts[1], Some(border));
            text = parts[0];
        }
        // Below the title, the artist and the album.
        let bars = Rect {
            y: text.y + 3,
            height: text.height.saturating_sub(3),
            ..text
        };
        if app.shows_spectrum() && bars.height >= 2 && ui::spectrum(app, bars.width) {
            app.animating = true;
            let (meter, style) = (&app.visualizer, app.spectrum_style);
            crate::visualizer::render(frame, bars, palette, meter, style);
        }
    } else if app.shows_spectrum() && text.width >= 80 {
        let parts = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
            .spacing(2)
            .split(text);
        if ui::spectrum(app, parts[1].width) {
            app.animating = true;
            crate::visualizer::render(
                frame,
                parts[1],
                palette,
                &app.visualizer,
                app.spectrum_style,
            );
            text = parts[0];
        }
    }
    let (track, scrolling) =
        ui::marquee(&app.title, text.width.saturating_sub(2) as usize, app.tick);
    app.scrolling |= scrolling;
    let mut byline = vec![Span::raw(app.artist.as_str())];
    if let Some(chapter) =
        crate::chapters::label(app.chapters.current(&app.queue_details), app.elapsed)
    {
        let room = (text.width as usize).saturating_sub(ui::columns(&app.artist));
        let chapter = ui::fit_columns(&format!(" · {chapter}"), room);
        byline.push(Span::styled(chapter, dim));
    }
    let status = ui::status_line(app);
    let said = ui::status_style(app);
    let mut below = Line::styled(status.clone(), said);
    // A small player has them below the text, beside the spectrum.
    let last = if big {
        last
    } else {
        Rect {
            width: text.width,
            ..last
        }
    };
    let buttons = buttons(app, last.width);
    let wide: usize = buttons.iter().map(|(label, ..)| label.len() + 1).sum();
    if wide > 0 {
        let start = (last.width as usize - (wide - 1)) / 2;
        let mut x = last.x + start as u16;
        let mut row = vec![Span::raw(" ".repeat(start))];
        if ui::columns(&status) + 2 <= start {
            let gap = start - ui::columns(&status);
            row = vec![Span::styled(status, said), Span::raw(" ".repeat(gap))];
        } else {
            // A long message, such as an error, is shown whole above them.
            byline = vec![Span::styled(status, said)];
        }
        for (label, code, on) in buttons {
            let button = Rect {
                x,
                y: last.y,
                width: label.len() as u16,
                height: 1,
            };
            app.mouse.add(button.intersection(area), Spot::Key(code));
            x += button.width + 1;
            let colour = if on {
                palette.accent
            } else {
                palette.foreground
            };
            row.push(Span::styled(label, Style::default().fg(colour)));
            row.push(Span::raw(" "));
        }
        below = Line::from(row);
    }
    let track = Line::styled(
        format!("{} {track}", ui::transport(&state)),
        Style::default()
            .fg(palette.accent)
            .add_modifier(Modifier::BOLD),
    );
    let byline = Line::from(byline);
    let taken = [track.width(), byline.width()];
    let mut lines = vec![track, byline];
    if big {
        let item = &app.queue_details["current_item"]["media_item"];
        let album = Media::parse(item, "track").album;
        let album = ui::fit_columns(&album, text.width as usize);
        lines.push(Line::styled(album, dim));
    }
    frame.render_widget(Paragraph::new(lines), text);
    frame.render_widget(below, last);
    if !big {
        draw_sung(frame, app, text, taken);
    }

    app.mouse
        .add(Rect { height: 1, ..text }, Spot::Key(KeyCode::Char(' ')));
    let left = (app.duration - app.elapsed).max(0.0);
    let time = format!(
        "{}/{} (-{}) ",
        ui::duration(app.elapsed),
        ui::duration(app.duration),
        ui::duration(left)
    );
    let bar = (rows[1].width as usize).saturating_sub(ui::columns(&time));
    app.mouse.add(
        Rect {
            x: rows[1].right() - bar as u16,
            width: bar as u16,
            ..rows[1]
        },
        Spot::Progress,
    );
    let filled = (ui::progress(app) * bar as f64).round() as usize;
    // Blocks are what one asks for with a font that has no braille.
    let (played, rest) = if app.spectrum_style == crate::config::Spectrum::Blocks {
        ("━", "─")
    } else {
        ("⣿", "⣉")
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(time),
            Span::styled(played.repeat(filled), Style::default().fg(palette.accent)),
            Span::styled(rest.repeat(bar - filled), dim),
        ])),
        rows[1],
    );
}
