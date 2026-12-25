//! Read MA-TUI's own palette file or Omarchy's, without changing desktop settings or installing hooks.
use ratatui::style::{Color, Modifier, Style};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub background: Color,
    pub foreground: Color,
    pub accent: Color,
    pub secondary: Color,
    pub selection: Color,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            background: Color::Reset,
            foreground: Color::Reset,
            accent: Color::Cyan,
            secondary: Color::Gray,
            selection: Color::DarkGray,
        }
    }
}

impl Palette {
    pub fn parse(text: &str) -> Option<Self> {
        let values: toml::Value = toml::from_str(text).ok()?;
        let color = |keys: &[&str]| {
            keys.iter().find_map(|key| {
                let value = values.get(key)?.as_str()?.trim();
                // The terminal's own: see-through as a background, and its
                // normal text colour as a foreground.
                if ["", "default", "none", "transparent"]
                    .iter()
                    .any(|word| value.eq_ignore_ascii_case(word))
                {
                    return Some(Color::Reset);
                }
                let hex = value.trim_start_matches('#');
                if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return None;
                }
                let n = u32::from_str_radix(hex, 16).ok()?;
                Some(Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
            })
        };
        let foreground = color(&["foreground", "fg"])?;
        Some(Self {
            background: color(&["background", "bg"])?,
            foreground,
            accent: color(&["accent", "blue", "color4"]).unwrap_or(foreground),
            secondary: color(&["light_foreground", "bright_foreground", "foreground", "fg"])
                .unwrap_or(foreground),
            selection: color(&[
                "selection",
                "selection_background",
                "lighter_background",
                "color8",
            ])
            .unwrap_or(Color::DarkGray),
        })
    }

    /// Text on a bar of the accent colour. It is normally written in the
    /// background colour, which cannot be done with a transparent one.
    pub fn filled(&self) -> Style {
        let style = Style::default().add_modifier(Modifier::BOLD);
        let text = match (self.background, self.accent) {
            (_, Color::Reset) => return style.add_modifier(Modifier::REVERSED),
            (Color::Reset, Color::Rgb(r, g, b)) => {
                let light = 299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b);
                if light >= 128_000 {
                    Color::Black
                } else {
                    Color::White
                }
            }
            (background, _) => background,
        };
        style.fg(text).bg(self.accent)
    }

    /// The row of the cursor, where the accent does not mark it.
    pub fn selected(&self) -> Style {
        match self.selection {
            Color::Reset => Style::default().add_modifier(Modifier::BOLD),
            selection => Style::default().bg(selection),
        }
    }
}

/// Where a palette may be, first match first.
pub fn paths() -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return vec![];
    };
    let state = std::env::var_os("XDG_STATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/state"));
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    paths_in(&home, &state, &config)
}

/// A file of MA-TUI's own wins: whoever writes one wants it used.
pub fn paths_in(home: &Path, state: &Path, config: &Path) -> Vec<PathBuf> {
    vec![
        config.join("ma-tui/colors.toml"),
        state.join("omarchy/current/theme/colors.toml"),
        home.join(".local/state/omarchy/current/theme/colors.toml"),
        config.join("omarchy/current/theme/colors.toml"),
    ]
}

/// Reopen the path each time: theme changes replace directories/symlinks.
/// Keep the last valid palette while the next theme is being written.
pub fn reload(palette: &mut Palette, paths: &[PathBuf]) {
    for path in paths {
        if let Some(next) = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| Palette::parse(&s))
        {
            *palette = next;
            break;
        }
    }
}
