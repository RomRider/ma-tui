use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

/// How the spectrum is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Spectrum {
    /// Braille cells carry 2x4 dots each, so the bars resolve four times finer
    /// than the character grid allows. Needs a font covering U+2800-28FF, which
    /// every Nerd Font and most monospace fonts do.
    #[default]
    Braille,
    /// Eighth-height blocks: coarser, but drawn with characters every font has.
    Blocks,
    /// Not at all, which leaves its room to the player and redraws less.
    Off,
}

/// What Enter and a double-click do with something that plays rather than opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackAction {
    /// Ask, with everything that can be done with it.
    #[default]
    Menu,
    /// Replace the queue with it.
    Play,
    /// In an album or playlist, replace the queue with it and all that follows.
    /// Anywhere else, `Play`.
    PlayFromHere,
    PlayNext,
    AddToQueue,
}

/// How the tables and the player say which provider an item comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Two coloured letters in front of the title.
    #[default]
    Code,
    /// Its name in a column, or the code where there is no room for one.
    Column,
    Off,
}

/// How much room the player takes, and where.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayerSize {
    /// A few lines at the bottom.
    #[default]
    Small,
    /// Up to a third of the screen at the top, with several lines of lyrics.
    Big,
}

/// What this computer asks the server to send it, where it has the choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StreamFormat {
    /// Uncompressed, 16-bit first.
    #[default]
    Pcm16,
    /// Uncompressed, 24-bit first.
    Pcm24,
    /// Losslessly compressed, 24-bit first.
    Flac,
    /// Lossy, for a slow network.
    Opus,
}

/// How album art is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AlbumArt {
    /// Whichever of kitty graphics and sixel the terminal says it draws, and
    /// half blocks otherwise. The settings below override its answer.
    #[default]
    Auto,
    /// Real pixels in full colour, for a terminal with kitty's protocol.
    Kitty,
    /// Real pixels, for a terminal that speaks sixel.
    Sixel,
    /// Two pixels per cell, drawn as ordinary styled cells. Works anywhere.
    Blocks,
    Off,
}

impl AlbumArt {
    /// Whether any cover is wanted at all.
    pub fn enabled(self) -> bool {
        self != Self::Off
    }
}

/// What the library starts with, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LibraryEntry {
    ContinueListening,
    UnplayedPodcasts,
    RecentlyAdded,
    RecentlyPlayed,
    Playlists,
    Albums,
    Artists,
    Tracks,
    Radio,
    Podcasts,
    Audiobooks,
    FavoriteTracks,
    FavoriteAlbums,
    FavoriteArtists,
    FavoritePlaylists,
    FavoriteRadio,
    MusicProviders,
}

impl LibraryEntry {
    pub const ALL: [Self; 17] = [
        Self::ContinueListening,
        Self::UnplayedPodcasts,
        Self::RecentlyAdded,
        Self::RecentlyPlayed,
        Self::Playlists,
        Self::Albums,
        Self::Artists,
        Self::Tracks,
        Self::Radio,
        Self::Podcasts,
        Self::Audiobooks,
        Self::FavoriteTracks,
        Self::FavoriteAlbums,
        Self::FavoriteArtists,
        Self::FavoritePlaylists,
        Self::FavoriteRadio,
        Self::MusicProviders,
    ];
}

/// The most lyrics can be moved, either way.
pub const LYRICS_LEAD_MAX: i32 = 5000;

/// Non-secret settings. Access tokens are read separately from MA_TUI_TOKEN.
#[derive(Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub server: String,
    #[serde(default)]
    pub player_id: String,
    pub player_name: String,
    pub device_id: Option<String>,
    /// Requested output frames per channel; omitted to use the backend default.
    pub output_buffer_frames: Option<u32>,
    pub local_playback: bool,
    pub stream_format: StreamFormat,
    pub volume: u8,
    /// Start with the last volume instead, once there is one.
    pub remember_volume: bool,
    /// Switch to `blocks` if the terminal font has no braille glyphs.
    pub spectrum: Spectrum,
    /// Show album art, where the terminal and the server can both supply it.
    pub album_art: AlbumArt,
    /// There was a choice of layouts once. A file that still has it is read.
    #[serde(skip_serializing)]
    pub layout: serde::de::IgnoredAny,
    pub source: Source,
    /// Name the keys at the bottom of the screen. Off leaves one status line.
    pub key_hints: bool,
    /// Start with the now playing panel open.
    pub now_playing: bool,
    pub player: PlayerSize,
    /// Show the lyrics in the player: the line being sung, or more of them in a
    /// big one.
    pub player_lyrics: bool,
    /// How much before its time a line of lyrics is marked. One that changes
    /// just as it is sung seems late.
    pub lyrics_lead_ms: i32,
    /// Ask before `q` quits.
    pub confirm_quit: bool,
    /// Ask GitHub once a day whether there is a newer version. Nothing is
    /// installed by that.
    pub update_check: bool,
    /// Take clicks and the wheel. Selecting text then needs Shift held.
    pub mouse: bool,
    pub track_action: TrackAction,
    /// Entries the library leaves out.
    pub library_hidden: Vec<LibraryEntry>,
    /// Expose playback to desktop media keys and bars over D-Bus.
    pub mpris: bool,
    /// Show a desktop notification when the playing track changes.
    pub notifications: bool,
    /// The shortcuts that have other keys than the usual ones. A table, so it
    /// has to be the last.
    #[serde(skip_serializing_if = "crate::keys::Keymap::is_default")]
    pub keys: crate::keys::Keymap,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: "http://localhost:8095".into(),
            player_id: format!("ma-tui-{}", uuid::Uuid::new_v4()),
            player_name: "MA-TUI".into(),
            device_id: None,
            output_buffer_frames: None,
            local_playback: false,
            stream_format: StreamFormat::default(),
            volume: 50,
            remember_volume: false,
            spectrum: Spectrum::default(),
            album_art: AlbumArt::default(),
            layout: serde::de::IgnoredAny,
            source: Source::default(),
            key_hints: true,
            now_playing: false,
            player: PlayerSize::default(),
            player_lyrics: false,
            lyrics_lead_ms: 300,
            confirm_quit: false,
            update_check: true,
            mouse: true,
            track_action: TrackAction::default(),
            library_hidden: Vec::new(),
            mpris: true,
            notifications: false,
            keys: Default::default(),
        }
    }
}

impl Config {
    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        use std::{io::Write, os::unix::fs::OpenOptionsExt};
        let text = toml::to_string_pretty(self)?;
        Self::parse(&text)?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."));
        std::fs::create_dir_all(parent)?;
        let temp = parent.join(format!(".ma-tui-{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| -> Result<()> {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temp)?;
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
            std::fs::rename(&temp, path)?;
            std::fs::File::open(parent)?.sync_all()?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temp);
        }
        result.map_err(|_| anyhow::anyhow!("Could not save connection settings"))
    }

    pub fn parse(text: &str) -> Result<Self> {
        // Do not echo TOML input: users may accidentally paste a credential.
        let value: Self = toml::from_str(text)
            .map_err(|_| anyhow::anyhow!("Invalid configuration TOML or unknown setting"))?;
        if value.volume > 100 {
            bail!("Volume must be between 0 and 100");
        }
        if !(-LYRICS_LEAD_MAX..=LYRICS_LEAD_MAX).contains(&value.lyrics_lead_ms) {
            bail!("Lyrics lead must be between -5000 and 5000 milliseconds");
        }
        if value
            .output_buffer_frames
            .is_some_and(|frames| !(256..=8192).contains(&frames))
        {
            bail!("Output buffer frames must be between 256 and 8192");
        }
        value.keys.check()?;
        let url =
            url::Url::parse(&value.server).map_err(|_| anyhow::anyhow!("Invalid server URL"))?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            bail!("Server must be an HTTP(S) base URL without credentials, query, or fragment");
        }
        if value.player_id.trim().is_empty() || value.player_name.trim().is_empty() {
            bail!("Player identity and name cannot be empty");
        }
        Ok(value)
    }
}
