//! The now playing panel: a large cover, what is playing
//! and what comes next.

use crate::{
    mouse::Spot,
    music::Media,
    panes::{notice, pane},
    transcript::{self, Transcript},
    ui::{self, App},
};
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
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
    app.scrolling |= info.1;
    let mut info = info.0;
    let mut most = inner.height;
    let mut next = Vec::new();
    let lyrics = app.side_lyrics.then(|| lyrics_state(app));
    if let Some(Lyrics::Shown) = lyrics {
        // The words need the room more than the rest does.
        info.truncate(2);
        most = inner.height / 3;
    } else {
        if let Some(Lyrics::Note(note)) = lyrics {
            info.push(Line::default());
            info.push(Line::styled(
                ui::fit_columns(note, inner.width as usize),
                Style::default().fg(palette.secondary),
            ));
        }
        next = self::next(app, inner.width as usize);
    }

    let mut top = 0;
    let mut covered = false;
    if let Some(art) = &app.artwork {
        let pixels = app.renderer.draws_pixels();
        let cell = app.cell.filter(|_| pixels);
        // The cover gives way to the facts, and to what comes next only while
        // it stays large.
        let room = inner.height.saturating_sub(info.len() as u16 + 1);
        let below = room.saturating_sub(next.len() as u16);
        let rows = if below >= 2 * COVER { below } else { room }.min(most);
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
    if let Some(Lyrics::Shown) = lyrics {
        let used = (info.len() as u16 + 1).min(text.height);
        frame.render_widget(Paragraph::new(info), text);
        let rest = Rect {
            y: text.y + used,
            height: text.height - used,
            ..text
        };
        draw_lyrics(frame, app, rest, None);
        return covered;
    }
    let mut lines = info;
    // All of it, or as many as there is room for below its heading.
    if text.height as usize >= lines.len() + 3 {
        lines.extend(next);
    }
    frame.render_widget(Paragraph::new(lines), text);
    covered
}

pub(crate) enum Lyrics {
    /// The words, or that they are on their way. That takes the same room, or
    /// the cover would change its size with every track.
    Shown,
    /// Why there are none.
    Note(&'static str),
}

pub(crate) fn lyrics_state(app: &App) -> Lyrics {
    let playing = crate::chapters::playing_uri(&app.queue_details);
    match app.lyrics.as_ref().filter(|side| side.uri == playing) {
        Some(side) => match side.transcript {
            Transcript::Missing => Lyrics::Note("No lyrics found."),
            Transcript::Failed(_) => Lyrics::Note("Lyrics failed. L twice tries again."),
            _ => Lyrics::Shown,
        },
        None => Lyrics::Shown,
    }
}

/// The words under a heading, the line being sung marked and in the middle. The
/// heading goes in `border` instead, as far as it fits there, if there is one.
pub(crate) fn draw_lyrics(frame: &mut Frame, app: &mut App, area: Rect, border: Option<Rect>) {
    if area.height < 2 {
        return;
    }
    let palette = app.palette;
    let dim = Style::default().fg(palette.secondary);
    let above = u16::from(border.is_none());
    let parts = Layout::vertical([Constraint::Length(above), Constraint::Min(1)]).split(area);
    let playing = crate::chapters::playing_uri(&app.queue_details).to_owned();
    let elapsed = app.sung();
    let side = app.lyrics.as_mut().filter(|side| side.uri == playing);
    let timed = side.as_ref().is_some_and(|side| !side.cues.is_empty());
    let heading = match &side {
        Some(side) if timed && !side.following => "Lyrics · click to follow ",
        _ => "Lyrics ",
    };
    let width = area.width as usize;
    if let Some(border) = border {
        let label = [heading, "Lyrics "]
            .into_iter()
            .map(|heading| format!(" {heading}"))
            .find(|label| ui::columns(label) <= border.width as usize);
        if let Some(label) = label {
            let place = Rect {
                width: ui::columns(&label) as u16,
                ..border
            };
            frame.render_widget(Paragraph::new(label).style(dim), place);
            app.mouse.add(place, Spot::Lyrics);
        }
    } else {
        let rule = "─".repeat(width.saturating_sub(ui::columns(heading)));
        frame.render_widget(
            Paragraph::new(format!("{heading}{rule}")).style(dim),
            parts[0],
        );
    }
    let body = parts[1];
    let Some((side, text)) = side.and_then(|side| match &side.transcript {
        Transcript::Text { body, .. } => {
            let text = body.clone();
            Some((side, text))
        }
        _ => None,
    }) else {
        return notice(frame, body, palette, "Looking for lyrics…");
    };

    let now = transcript::current(&side.cues, elapsed);
    // In a break the last line stays where it was, without the mark.
    let started = side.cues.partition_point(|cue| cue.start <= elapsed);
    let lines: Vec<Line> = if timed {
        side.cues
            .iter()
            .enumerate()
            .map(|(index, cue)| {
                let style = if now == Some(index) {
                    Style::default()
                        .fg(palette.accent)
                        .add_modifier(Modifier::BOLD)
                } else if index < started {
                    dim
                } else {
                    Style::default()
                };
                Line::styled(cue.text.clone(), style)
            })
            .collect()
    } else {
        text.lines()
            .map(|line| Line::raw(line.to_owned()))
            .collect()
    };
    let rows: Vec<usize> = lines
        .iter()
        .map(|line| crate::details::wrapped(&line.to_string(), width))
        .collect();
    let height = body.height as usize;
    let last = rows.iter().sum::<usize>().saturating_sub(height);
    if timed && side.following {
        let index = started.saturating_sub(1);
        let middle = rows[..index].iter().sum::<usize>() + rows[index] / 2;
        side.scroll = middle.saturating_sub(height / 2);
    }
    side.scroll = side.scroll.min(last);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .scroll((side.scroll.min(u16::MAX as usize) as u16, 0)),
        body,
    );
    let scroll = side.scroll;
    app.mouse.add(area, Spot::Lyrics);
    if timed {
        let mut top = 0;
        for (index, height) in rows.into_iter().enumerate() {
            let shown = top.max(scroll)..(top + height).min(scroll + body.height as usize);
            top += height;
            if !shown.is_empty() {
                let line = Rect {
                    y: body.y + (shown.start - scroll) as u16,
                    height: shown.len() as u16,
                    ..body
                };
                app.mouse.add(line, Spot::Line(index));
            }
        }
    }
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
    let device = app.shown_player().map(|player| player.name.clone());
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
