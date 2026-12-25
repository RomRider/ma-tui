//! The now playing panel of the `panes` layout: a large cover, what is playing
//! and what comes next.

use crate::{
    mouse::Spot,
    music::Media,
    panes::{notice, pane},
    ui::{self, App},
};
use crossterm::event::KeyCode;
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

/// Rows of the cover below which it is not worth its room. The play bar has a
/// small one.
const COVER: u16 = 5;
/// The column the values of the facts start in.
const LABEL: usize = 8;
const NEXT: usize = 3;

/// The width of the panel in a window this wide, if there is room for it.
pub(crate) fn width(window: u16) -> Option<u16> {
    (window >= 90).then(|| (window * 3 / 10).clamp(30, 44))
}

/// Returns whether the cover is shown here.
pub(crate) fn draw(frame: &mut Frame, app: &mut App, area: Rect) -> bool {
    let palette = app.palette;
    app.mouse.add(area, Spot::Player);
    let mut inner = pane(frame, area, palette, "Now playing", false);
    // Text and cover stay off the border.
    inner.x += 1;
    inner.width = inner.width.saturating_sub(2);
    let item = &app.queue_details["current_item"];
    if !item.is_object() {
        notice(frame, inner, palette, "Nothing is playing.");
        return false;
    }
    let info = info(app, inner.width as usize);
    let next = next(app, inner.width as usize);
    app.scrolling |= info.1;
    let info = info.0;

    let mut top = 0;
    let mut covered = false;
    if let Some(art) = &app.artwork {
        let pixels = app.renderer.draws_pixels();
        let cell = app.cell.filter(|_| pixels);
        // The cover gives way to the facts, and to what comes next only while
        // it stays large.
        let room = inner.height.saturating_sub(info.len() as u16 + 1);
        let below = room.saturating_sub(next.len() as u16);
        let rows = if below >= 2 * COVER { below } else { room };
        let (columns, rows) = crate::artwork::square(inner.width, rows, cell);
        if rows >= COVER {
            let cover = Rect {
                x: inner.x + (inner.width - columns) / 2,
                y: inner.y,
                width: columns,
                height: rows,
            };
            if pixels {
                // Written after the frame; the cells are only claimed here.
                app.artwork_area = Some(cover);
            } else {
                frame.render_widget(Paragraph::new(art.half_blocks(columns, rows)), cover);
            }
            app.mouse.add(cover, Spot::Key(KeyCode::Char('v')));
            top = rows + 1;
            covered = true;
        }
    }
    let text = Rect {
        y: inner.y + top,
        height: inner.height.saturating_sub(top),
        ..inner
    };
    let mut lines = info;
    // All of it, or as many as there is room for below its heading.
    if text.height as usize >= lines.len() + 3 {
        lines.extend(next);
    }
    frame.render_widget(Paragraph::new(lines), text);
    covered
}

/// The title, the artist and the facts, and whether the title scrolls.
fn info(app: &App, width: usize) -> (Vec<Line<'static>>, bool) {
    let dim = Style::default().fg(app.palette.secondary);
    let item = &app.queue_details["current_item"]["media_item"];
    let media = Media::parse(item, "track");
    let artist = if media.artist.is_empty() {
        app.artist.clone()
    } else {
        media.artist
    };
    let (title, scrolling) = ui::marquee(&app.title, width, app.tick);
    let mut lines = vec![
        Line::styled(title, Style::default().add_modifier(Modifier::BOLD)),
        Line::styled(
            ui::fit_columns(&artist, width),
            Style::default().fg(app.palette.accent),
        ),
        Line::default(),
    ];
    let year = [&item["album"]["year"], &item["year"]]
        .into_iter()
        .find_map(|year| year.as_u64().filter(|year| *year > 0))
        .map(|year| year.to_string())
        .or_else(|| {
            let date = item["metadata"]["release_date"].as_str()?.get(..4)?;
            date.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| date.to_owned())
        });
    let track = item["track_number"].as_u64().filter(|track| *track > 0);
    let track = track.map(|track| match item["disc_number"].as_u64() {
        Some(disc @ 2..) => format!("{track} (disc {disc})"),
        _ => track.to_string(),
    });
    let device = app
        .players
        .iter()
        .find(|player| Some(&player.id) == app.selected_id.as_ref())
        .map(|player| player.name.clone());
    for (label, value) in [
        ("Album", Some(media.album)),
        ("Year", year),
        ("Track", track),
        (
            "Length",
            (app.duration > 0.0).then(|| ui::duration(app.duration)),
        ),
        ("Player", device),
    ] {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            lines.push(Line::from(vec![
                Span::styled(format!("{label:<LABEL$}"), dim),
                Span::raw(ui::fit_columns(&value, width.saturating_sub(LABEL))),
            ]));
        }
    }
    (lines, scrolling)
}

/// The queue items after the playing one, under a heading.
fn next(app: &App, width: usize) -> Vec<Line<'static>> {
    const HEADING: &str = "Up next ";
    let dim = Style::default().fg(app.palette.secondary);
    let playing = app.queue_details["current_item"]["queue_item_id"].as_str();
    let at = app
        .queue
        .iter()
        .position(|track| Some(track.id.as_str()) == playing);
    let following = at.map_or(&[][..], |at| &app.queue[at + 1..]);
    if following.is_empty() {
        return Vec::new();
    }
    let rule = "─".repeat(width.saturating_sub(HEADING.len()));
    let mut lines = vec![
        Line::default(),
        Line::styled(format!("{HEADING}{rule}"), dim),
    ];
    for (number, track) in following.iter().take(NEXT).enumerate() {
        lines.push(Line::from(vec![
            Span::styled(format!("{}. ", number + 1), dim),
            Span::raw(ui::fit_columns(&track.title, width.saturating_sub(3))),
        ]));
    }
    lines
}
