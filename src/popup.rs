//! A question in the middle of the screen, answered with yes or no.
use crate::{
    mouse::{Mouse, Spot},
    theme::Palette,
};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::Line,
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

/// The keys, for the line at the bottom.
pub(crate) const HINT: &str = "←/→ move · Enter choose · y yes · n no";
const YES: Spot = Spot::Key(KeyCode::Enter);
const NO: Spot = Spot::Key(KeyCode::Esc);

pub struct Popup {
    title: &'static str,
    pub lines: Vec<String>,
    /// The answer Enter gives.
    yes: bool,
}

impl Popup {
    pub(crate) fn new(title: &'static str, lines: Vec<String>) -> Self {
        Self {
            title,
            lines,
            yes: true,
        }
    }

    /// One about something that would be lost: Enter alone changes nothing.
    pub(crate) fn careful(title: &'static str, lines: Vec<String>) -> Self {
        Self {
            yes: false,
            ..Self::new(title, lines)
        }
    }

    /// The answer, once a key gives one.
    pub(crate) fn key(&mut self, key: KeyEvent) -> Option<bool> {
        match key.code {
            KeyCode::Left => self.yes = true,
            KeyCode::Right => self.yes = false,
            KeyCode::Tab | KeyCode::BackTab => self.yes = !self.yes,
            KeyCode::Enter => return Some(self.yes),
            KeyCode::Char('y' | 'Y') => return Some(true),
            KeyCode::Char('n' | 'N') | KeyCode::Esc => return Some(false),
            _ => {}
        }
        None
    }

    /// Only the button says yes; a click anywhere else is a no.
    pub(crate) fn click(spot: Option<Spot>) -> bool {
        spot == Some(YES)
    }

    /// Draw it over whatever is there. Returns the area it covers.
    pub(crate) fn draw(&self, frame: &mut Frame, palette: Palette, mouse: &Mouse) -> Rect {
        let screen = frame.area();
        let longest = self.lines.iter().map(|line| crate::ui::columns(line)).max();
        // The borders and a space on both sides.
        let width = (longest.unwrap_or(0) as u16 + 4)
            .max(30)
            .min(screen.width.saturating_sub(4));
        let room = usize::from(width.saturating_sub(4));
        let lines: usize = self.lines.iter().map(|line| wrapped(line, room)).sum();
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
        let inner = crate::panes::pane(frame, area, palette, self.title, true);
        let [text, _, buttons] = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(inner);
        let lines: Vec<Line> = self.lines.iter().map(|l| Line::raw(l.as_str())).collect();
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            Rect {
                x: text.x + 1,
                width: text.width.saturating_sub(2),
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
            ("[ Yes ]", YES, style(self.yes)),
            ("[ No ]", NO, style(!self.yes)),
        ];
        draw_buttons(frame, mouse, buttons, answers);
        area
    }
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
pub(crate) fn draw_buttons(
    frame: &mut Frame,
    mouse: &Mouse,
    area: Rect,
    buttons: [(&str, Spot, Style); 2],
) {
    let mut x = area.x + 1;
    for (label, spot, style) in buttons {
        let button = Rect {
            x,
            width: label.len() as u16,
            ..area
        };
        x = button.right() + 2;
        let button = button.intersection(area);
        mouse.add(button, spot);
        frame.render_widget(Paragraph::new(label).style(style), button);
    }
}
