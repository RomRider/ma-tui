use std::collections::HashSet;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, Paragraph},
    Frame,
};

use crate::theme::Palette;

/// Shown while an answer is slow to come.
pub(crate) const PENDING: &str = "Command pending…";

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    None,
    OpenSettings,
    SaveSettings,
    CloseSettings,
    /// Show the page of a newer release in the browser.
    OpenRelease(crate::update::Version),
    Command(crate::controls::Command),
    Prompt(crate::controls::Prompt),
    Quit,
    Refresh,
    Select(String),
    Search(String),
    Browse {
        generation: u64,
        target: crate::music::Target,
    },
    /// Open something an item names, such as its album. The interface turns it
    /// into a `Browse`, so it never reaches the server as it is.
    Open(crate::music::Link),
    Toggle,
    Next,
    Previous,
    /// Absolute position in seconds, resolved by the interface.
    Seek(f64),
    Play(String),
    /// Replace the queue with these track URIs in their displayed order.
    PlayMany(Vec<String>),
    /// Read one folder and replace the queue with its immediate playable children.
    PlayFolder(crate::music::Target),
    Enqueue(String),
    /// Append these track URIs in their displayed order.
    EnqueueMany(Vec<String>),
    /// Read one folder and append its immediate playable children.
    EnqueueFolder(crate::music::Target),
    PlayNext(String),
    /// Replace the queue with an album or playlist, starting at one of its items.
    PlayFrom {
        collection: String,
        start: String,
    },
    /// Mark a library item played or unplayed. Carries the item's identity
    /// because Music Assistant names the item itself, not a URI. This is a
    /// library edit, so it needs no speaker.
    MarkPlayed {
        item: serde_json::Value,
        played: bool,
    },
    /// Favourite or unfavourite an item. Adding names the item by URI;
    /// removing needs its library id, which is known only for library rows.
    /// A library edit, so it needs no speaker.
    Favorite {
        uri: String,
        media_type: String,
        library_id: Option<String>,
        favorite: bool,
    },
    /// Save a provider item into the library. A library edit.
    AddToLibrary {
        uri: String,
    },
    /// Replace the queue with a radio station seeded from an item.
    StartRadio(String),
    /// Read the playlists this user can add to, for the playlist picker.
    LoadPlaylists {
        uri: String,
    },
    /// Append one item to an editable library playlist.
    AddToPlaylist {
        playlist_id: String,
        uri: String,
    },
    /// Create a library playlist, seeded with one item when given.
    CreatePlaylist {
        name: String,
        uri: Option<String>,
    },
    /// Read the full item behind the open details pane.
    LoadDetails {
        uri: String,
        title: String,
    },
    /// Read an episode's transcript for the open details pane.
    LoadTranscript {
        uri: String,
        item_id: String,
        provider: String,
    },
    /// Read a track's lyrics for the open details pane.
    LoadLyrics {
        uri: String,
        title: String,
    },
    /// Read the playing track's lyrics for the now playing panel.
    FollowLyrics {
        uri: String,
    },
    /// Read an audiobook's chapters, for the chapter picker.
    LoadChapters {
        uri: String,
    },
    /// Read the playing copy's bookmarks, for the bookmark list.
    LoadBookmarks {
        uri: String,
        copy: crate::bookmarks::Copy,
    },
    /// Save a bookmark in one copy of an item.
    SetBookmark {
        copy: crate::bookmarks::Copy,
        start: f64,
        name: String,
    },
    RemoveBookmark {
        copy: crate::bookmarks::Copy,
        start: f64,
    },
    /// Remove or move the track a library playlist has at `position`.
    EditPlaylist {
        playlist_id: String,
        position: u64,
        uri: String,
        change: crate::playlists::Change,
    },
    /// Ask before doing `action`.
    Confirm {
        title: String,
        action: Box<Action>,
    },
    /// Replace the queue with an audiobook, starting at the chapter the
    /// server numbers `chapter`.
    PlayChapter {
        uri: String,
        chapter: u64,
    },
}

impl Action {
    /// Whether this is aimed at a speaker. A library edit is not: it changes
    /// what the server stores, so it stands on its own.
    pub fn needs_player(&self) -> bool {
        if let Action::Confirm { action, .. } = self {
            return action.needs_player();
        }
        !matches!(
            self,
            Action::MarkPlayed { .. }
                | Action::Favorite { .. }
                | Action::AddToLibrary { .. }
                | Action::LoadPlaylists { .. }
                | Action::AddToPlaylist { .. }
                | Action::CreatePlaylist { .. }
                | Action::LoadChapters { .. }
                | Action::LoadBookmarks { .. }
                | Action::SetBookmark { .. }
                | Action::RemoveBookmark { .. }
                | Action::EditPlaylist { .. }
                | Action::LoadDetails { .. }
                | Action::LoadTranscript { .. }
                | Action::LoadLyrics { .. }
                | Action::FollowLyrics { .. }
                | Action::Open(_)
        )
    }
}

impl App {
    /// A queue mode change for the displayed queue. Dynamic queues report no
    /// shuffle or repeat state, so the key says so rather than guessing.
    fn queue_mode(&mut self, name: &'static str, args: serde_json::Value) -> Action {
        if self.queue_id.is_empty() {
            self.status = "No active queue for this player yet".into();
            return Action::None;
        }
        if self.queue_details["is_dynamic"] == true {
            self.status = "A dynamic queue has no shuffle or repeat setting".into();
            return Action::None;
        }
        Action::Command(crate::controls::Command::Queue {
            id: self.queue_id.clone(),
            name,
            args,
        })
    }

    /// Seek relative to the position already on screen, so repeated presses
    /// accumulate without a queue request each time. The next poll corrects it.
    fn seek(&mut self, delta: f64) -> Action {
        if !self.duration.is_finite() || self.duration <= 0.0 || !self.elapsed.is_finite() {
            self.status = "This item has no seekable duration".into();
            return Action::None;
        }
        self.elapsed = (self.elapsed + delta).clamp(0.0, self.duration);
        // Keep running from the new position rather than the old snapshot.
        self.elapsed_at = Some(std::time::Instant::now());
        Action::Seek(self.elapsed)
    }

    /// Move to the previous or next chapter of the playing item, from the
    /// position on screen, through the same seek as the arrow keys.
    fn chapter(&mut self, forward: bool) -> Action {
        let chapters = self.chapters.current(&self.queue_details);
        if chapters.is_empty() {
            self.status = "This item has no chapters".into();
            return Action::None;
        }
        let target = if forward {
            crate::chapters::next(chapters, self.elapsed)
        } else {
            crate::chapters::previous(chapters, self.elapsed)
        };
        match target {
            Some(position) => self.seek_to(position),
            None => {
                self.status = "Already in the last chapter".into();
                Action::None
            }
        }
    }

    /// Seek to an absolute position, shown at once and corrected by the next
    /// snapshot.
    pub fn seek_to(&mut self, position: f64) -> Action {
        if !position.is_finite() {
            return Action::None;
        }
        let position = if self.duration.is_finite() && self.duration > 0.0 {
            position.clamp(0.0, self.duration)
        } else {
            position.max(0.0)
        };
        let now = std::time::Instant::now();
        self.elapsed = position;
        self.elapsed_at = Some(now);
        self.lyrics_at = f64::NEG_INFINITY;
        self.held = None;
        self.sought = Some(Sought {
            when: now,
            refused: None,
        });
        Action::Seek(position)
    }

    /// Take the position the server gives, which was right at `at`. Just after
    /// a seek it can still be the one from before it, or that of a player that
    /// starts over; going there and back would be seen.
    pub fn take_position(&mut self, elapsed: f64, at: std::time::Instant) {
        const NEAR: f64 = 2.5;
        if let Some(sought) = &mut self.sought {
            if (elapsed + at.elapsed().as_secs_f64() - self.elapsed).abs() > NEAR {
                // From before the seek it says nothing about it.
                if at >= sought.when {
                    sought.refused = Some((elapsed, at));
                }
                return;
            }
            sought.refused = None;
        } else if self.playing_now()
            && self.queue_details["current_item"].is_object()
            && elapsed < STARTING
            && self.elapsed - elapsed - at.elapsed().as_secs_f64() > NEAR
            && self.queue_details["repeat_mode"] != "one"
        {
            // The server starts to count before it says that another track
            // plays. Until then this would show the one before from its top.
            let since = self
                .held
                .map_or_else(std::time::Instant::now, |held| held.since);
            self.held = Some(Held { since, elapsed, at });
            return;
        }
        self.held = None;
        self.elapsed = elapsed;
        self.elapsed_at = Some(at);
    }

    /// Another item plays: what was known of the position is over.
    pub fn forget_position(&mut self) {
        self.elapsed = 0.0;
        self.sought = None;
        self.held = None;
        self.skipped = None;
        self.lyrics_at = f64::NEG_INFINITY;
    }

    /// Believe that the same track started over once no other one followed.
    /// Returns whether that changed anything.
    pub fn expire_held(&mut self, now: std::time::Instant) -> bool {
        // Loading what was skipped to can take the server a while.
        let skipped = self.skipped.is_some_and(|at| {
            now.saturating_duration_since(at) < std::time::Duration::from_secs(10)
        });
        let over = |held: &mut Held| now.saturating_duration_since(held.since).as_secs() >= 3;
        if skipped {
            return false;
        }
        let Some(held) = self.held.take_if(over) else {
            return false;
        };
        self.elapsed = held.elapsed;
        self.elapsed_at = Some(held.at);
        true
    }

    /// Believe the server again some time after a seek, also if that did not
    /// lead where it should. Returns whether that changed anything.
    pub fn expire_seek(&mut self, now: std::time::Instant) -> bool {
        const SETTLED: std::time::Duration = std::time::Duration::from_secs(2);
        let settled = |sought: &mut Sought| now.saturating_duration_since(sought.when) >= SETTLED;
        let Some((elapsed, at)) = self.sought.take_if(settled).and_then(|old| old.refused) else {
            return false;
        };
        self.elapsed = elapsed;
        self.elapsed_at = Some(at);
        true
    }

    /// Where the lyrics are, which is a little ahead of the music.
    /// They do not go back for a small correction of the position, or a line
    /// would be marked, left and marked again.
    pub(crate) fn sung(&self) -> f64 {
        const SMALL: f64 = 4.0;
        let at = self.elapsed + self.lyrics_lead;
        if (0.0..SMALL).contains(&(self.lyrics_at - at)) {
            self.lyrics_at
        } else {
            at
        }
    }

    /// Whether the selected speaker reports that it is playing.
    fn playing(&self) -> bool {
        self.players.iter().any(|p| {
            Some(&p.id) == self.selected_id.as_ref() && p.available && p.state == "playing"
        })
    }

    fn playing_now(&self) -> bool {
        self.playing() || self.queue_details["state"] == "playing"
    }

    /// Carry the displayed position forward between server snapshots, which
    /// arrive far too rarely to animate a progress bar. Every snapshot replaces
    /// the value outright, so this is a display estimate and drift cannot
    /// accumulate across polls.
    pub fn advance(&mut self, now: std::time::Instant) {
        self.advance_position(now);
        self.lyrics_at = self.sung();
    }

    fn advance_position(&mut self, now: std::time::Instant) {
        let Some(anchor) = self.elapsed_at else {
            return;
        };
        self.elapsed_at = Some(now);
        if self.held.is_some() {
            return;
        }
        // The queue can be known to play a moment before its player is. That
        // moment would be missing until the queue is read again.
        if !self.playing_now() || !self.elapsed.is_finite() {
            return;
        }
        self.elapsed += now.saturating_duration_since(anchor).as_secs_f64();
        if self.duration.is_finite() && self.duration > 0.0 {
            self.elapsed = self.elapsed.min(self.duration);
        }
    }

    /// Clear a routine notice once it has been shown for a while, and say so
    /// when an answer is slow to come. Errors, a lost connection and work in
    /// progress stay until something replaces them.
    /// Returns whether what is on screen changes.
    pub fn expire_notice(&mut self, now: std::time::Instant) -> bool {
        const SHOWN: std::time::Duration = std::time::Duration::from_secs(5);
        const SLOW: std::time::Duration = std::time::Duration::from_secs(1);
        const ROUTINE: [&str; 17] = [
            TAKEN_OVER,
            "Added to ",
            "Bookmark removed",
            "Bookmark saved",
            "Marked as ",
            "Playing next",
            "Playlist created",
            "Queue saved as a playlist",
            "Radio started",
            "Removed from favourites",
            "Settings saved",
            "Connected ·",
            "Browsing music ·",
            "Search complete ·",
            "Removed from the playlist",
            "Moved in the playlist",
            crate::update::OPENED,
        ];
        if self.status.is_empty()
            && self
                .pending
                .is_some_and(|since| now.saturating_duration_since(since) >= SLOW)
        {
            self.status = PENDING.into();
            return true;
        }
        if !ROUTINE.iter().any(|start| self.status.starts_with(start)) {
            self.notice = None;
            return false;
        }
        match &self.notice {
            Some((text, since)) if *text == self.status => {
                if now.saturating_duration_since(*since) < SHOWN {
                    return false;
                }
                self.status.clear();
                self.notice = None;
                true
            }
            _ => {
                self.notice = Some((self.status.clone(), now));
                false
            }
        }
    }

    /// The search results by kind, in the order they are in.
    pub fn search_panels(&self) -> Vec<std::ops::Range<usize>> {
        let mut panels = Vec::new();
        let mut start = 0;
        for same in self.results.chunk_by(|a, b| a.kind() == b.kind()) {
            panels.push(start..start + same.len());
            start += same.len();
        }
        // A filter leaves out the kinds it leaves nothing of.
        if !self.filter(Focus::Search).is_empty() {
            let rows = self.visible(Focus::Search);
            panels.retain(|panel| rows.iter().any(|row| panel.contains(row)));
        }
        panels
    }

    /// Whether the player has a spectrum: only this computer's own audio does.
    pub fn shows_spectrum(&self) -> bool {
        self.spectrum.is_some() && self.spectrum_style != crate::config::Spectrum::Off
    }

    /// Show the page that `open` opens. Going back from it leads to the search
    /// results if those are what it covers.
    pub(crate) fn open_page(
        &mut self,
        open: impl FnOnce(&mut crate::music::Browser) -> Action,
    ) -> Action {
        let from_results = self.content == Focus::Search;
        if from_results {
            self.music.close_results();
        }
        let action = open(&mut self.music);
        self.music.page.from_results = from_results;
        self.focus = Focus::Music;
        self.content = Focus::Music;
        action
    }

    /// Go back one page.
    pub(crate) fn leave_page(&mut self) {
        let to_results = self.music.page.from_results;
        self.music.back();
        if to_results {
            self.focus = Focus::Search;
            self.content = Focus::Search;
        }
    }

    /// Whether the queue is shown for its own sake, over any page or results.
    pub fn showing_queue(&self) -> bool {
        self.focus == Focus::Queue || (self.focus == Focus::Players && self.over_queue)
    }

    /// Give the players the keys, and leave the rest of the screen as it is.
    pub(crate) fn focus_players(&mut self) {
        self.over_queue = self.showing_queue();
        self.focus = Focus::Players;
    }

    /// Give the keys back to what is beside the players.
    fn leave_players(&mut self) {
        self.focus = if self.showing_queue() {
            Focus::Queue
        } else {
            self.content
        };
    }

    /// The panes Tab goes through, in order.
    fn stops(&self) -> Vec<Focus> {
        let at_home = self.music.page.target == crate::music::Target::Home;
        let searching = self.content == Focus::Search;
        let mut stops = vec![Focus::Players, Focus::Queue];
        // With nothing open the browser is the library, which must neither be
        // there twice nor take the place of the results on the way past.
        if !(at_home && searching) {
            stops.insert(1, Focus::Music);
        }
        if !self.results.is_empty() {
            stops.push(Focus::Search);
        }
        if !at_home || searching {
            stops.push(Focus::Library);
        }
        stops
    }

    /// The panel the cursor of the search results is in.
    pub fn search_panel(&self) -> std::ops::Range<usize> {
        self.search_panels()
            .into_iter()
            .find(|panel| panel.contains(&self.search_cursor))
            .unwrap_or_default()
    }

    /// Bring the sleep timer shown up to date. `now` is Unix time in seconds.
    /// Returns whether what is on screen changes.
    pub fn count_down(&mut self, now: f64) -> bool {
        let sleep = crate::sleep::label(self, now);
        let changed = self.sleep != sleep;
        self.sleep = sleep;
        changed
    }

    /// Take back what was said about a queue, unless something else was since.
    pub(crate) fn forget_queue_error(&mut self) {
        let error = std::mem::take(&mut self.queue_error);
        if !error.is_empty() && self.status == error {
            self.status.clear();
        }
    }

    /// Keep showing the current queue until the next player's arrives, rather
    /// than an empty player for the moment that takes.
    fn leave_queue(&mut self, now: std::time::Instant) {
        // On the way through several players there is still the first to show.
        let mut leaving = self.leaving.take().unwrap_or_else(|| Leaving {
            player: self.selected_id.clone(),
            queue: self.queue.clone(),
            queue_filter: self.queue_filter.clone(),
            queue_id: self.queue_id.clone(),
            queue_details: self.queue_details.clone(),
            title: self.title.clone(),
            artist: self.artist.clone(),
            elapsed: self.elapsed,
            duration: self.duration,
            since: now,
        });
        leaving.since = now;
        self.leaving = leaving.player.is_some().then_some(leaving);
    }

    /// Stop showing the player before when the new one takes long, as it would
    /// pass for the new one. Returns whether that changed anything.
    pub fn expire_leaving(&mut self, now: std::time::Instant) -> bool {
        const BRIEF: std::time::Duration = std::time::Duration::from_secs(1);
        let expired = self
            .leaving
            .as_ref()
            .is_some_and(|old| now.saturating_duration_since(old.since) >= BRIEF);
        if expired {
            self.leaving = None;
        }
        expired
    }

    /// Exchange what is shown with what the player before showed.
    fn swap_leaving(&mut self) {
        use std::mem::swap;
        if let Some(old) = &mut self.leaving {
            swap(&mut old.queue, &mut self.queue);
            swap(&mut old.queue_filter, &mut self.queue_filter);
            swap(&mut old.queue_id, &mut self.queue_id);
            swap(&mut old.queue_details, &mut self.queue_details);
            swap(&mut old.title, &mut self.title);
            swap(&mut old.artist, &mut self.artist);
            swap(&mut old.elapsed, &mut self.elapsed);
            swap(&mut old.duration, &mut self.duration);
        }
    }

    /// The player that what is drawn belongs to.
    pub(crate) fn shown_player(&self) -> Option<&PlayerView> {
        let id = match &self.leaving {
            Some(old) => old.player.as_ref(),
            None => self.selected_id.as_ref(),
        };
        self.players.iter().find(|p| Some(&p.id) == id)
    }

    /// Take the state of the local speaker. A connection that is back at once is
    /// not worth a message nobody can read. Reports whether anything changed.
    pub fn local_audio(&mut self, line: String, now: std::time::Instant) -> bool {
        const BRIEF: std::time::Duration = std::time::Duration::from_secs(2);
        let state = line.split(" · ").nth(1).unwrap_or_default();
        match state {
            "reconnecting" | "recovering" => {
                let since = *self.audio_lost.get_or_insert(now);
                if now.saturating_duration_since(since) < BRIEF {
                    return false;
                }
            }
            // On the way back, but not there yet.
            "connecting" => {}
            _ => self.audio_lost = None,
        }
        let changed = line != self.audio_status;
        self.audio_status = line;
        changed
    }

    /// Pasted text never becomes shortcuts, field navigation or submission.
    pub fn paste(&mut self, text: &str) {
        if self.asking.is_some() {
            return;
        }
        if let Some(settings) = &mut self.settings {
            settings.paste(text);
        } else if let Some(menu) = &mut self.menu {
            if let Some(prompt) = &mut menu.prompt {
                if !append_paste(&mut prompt.value, text, 2048) {
                    menu.error = "Paste exceeds this field's 2048-byte limit".into();
                }
            }
        } else if self.music.filtering {
            if !append_paste(&mut self.music.filter_input, text, 128) {
                self.status = "Paste exceeds the filter's 128-byte limit".into();
            }
        } else if self.narrowing {
            self.paste_filter(text);
        } else if self.editing && !append_paste(&mut self.query, text, 256) {
            self.status = "Paste exceeds the search field's 256-byte limit".into();
        }
    }

    pub fn key(&mut self, key: crossterm::event::KeyEvent) -> Action {
        use crate::keys::Place;
        use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers};
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Action::Quit;
        }
        if let Some(asking) = &mut self.asking {
            let answer = asking.popup.key(key).or_else(|| {
                // Asking to quit again is changing one's mind.
                let key = crate::keys::Key::of(key);
                (asking.action == Action::Quit
                    && self.keys.owner(key) == Some(crate::keys::Shortcut::Quit))
                .then_some(false)
            });
            return answer.map_or(Action::None, |yes| self.answer(yes));
        }
        let place = if let Some(menu) = &self.menu {
            (menu.prompt.is_none() && !menu.filtering).then_some(Place::Menu)
        } else if self.details.is_some() {
            Some(Place::Details)
        } else {
            let typing = self.editing || self.narrowing || self.music.filtering;
            (!typing).then_some(Place::Panes)
        };
        let key = match place.filter(|_| self.settings.is_none()) {
            Some(place) => match self.keys.translate(key, place) {
                Some(key) => key,
                None => return Action::None,
            },
            // What is typed stays what it is.
            None => key,
        };
        self.act(key)
    }

    /// Ask whether to quit, and say so if music ends with it. Leaving needs
    /// neither the server nor a speaker.
    fn ask_to_quit(&mut self) {
        let own = self.local_endpoint.as_deref();
        let playing = own
            .filter(|_| !self.speaker_elsewhere)
            .is_some_and(|endpoint| {
                self.players.iter().any(|player| {
                    player.state == "playing"
                        && crate::presentation::matches_endpoint(player, endpoint)
                })
            });
        let mut lines = vec!["Do you want to quit MA-TUI?".into()];
        if playing {
            lines.push("This stops the music on this computer.".into());
        }
        self.asking = Some(Asking {
            popup: crate::popup::Popup::new("Quit", lines),
            action: Action::Quit,
            player: None,
        });
    }

    /// Ask before something that cannot be undone.
    pub(crate) fn ask(&mut self, question: String, action: Action) {
        self.asking = Some(Asking {
            popup: crate::popup::Popup::careful("Are you sure?", vec![question]),
            action,
            player: self.selected_id.clone(),
        });
    }

    /// Do what was asked about, unless it is a no or no longer possible.
    pub(crate) fn answer(&mut self, yes: bool) -> Action {
        let Some(asking) = self.asking.take().filter(|_| yes) else {
            return Action::None;
        };
        if asking.action == Action::Quit {
            return Action::Quit;
        }
        let same_player = !asking.action.needs_player()
            || (asking.player == self.selected_id
                && self
                    .players
                    .iter()
                    .any(|p| Some(&p.id) == asking.player.as_ref() && p.available));
        if !self.connected || !same_player {
            self.status = "Not done: what it was about has changed".into();
            return Action::None;
        }
        self.music.edit_sent(&asking.action);
        asking.action
    }

    /// Act on one of the keys the shortcuts have by default.
    pub(crate) fn act(&mut self, key: crossterm::event::KeyEvent) -> Action {
        use crossterm::event::{KeyCode, KeyModifiers};
        if let Some(settings) = &mut self.settings {
            return settings.key(key);
        }
        if self.menu.is_some() {
            return crate::controls::key(self, key);
        }
        if self.details.is_some() {
            return crate::details::key(self, key);
        }
        if self.editing {
            match key.code {
                KeyCode::Esc => self.editing = false,
                KeyCode::Enter => {
                    self.editing = false;
                    self.search_cursor = 0;
                    if !self.query.trim().is_empty() {
                        self.search_selection.clear();
                        return Action::Search(self.query.trim().into());
                    }
                }
                KeyCode::Backspace => {
                    self.query.pop();
                }
                // The last search is still there, to be changed or cleared.
                KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.query.clear();
                }
                KeyCode::Char(c)
                    if !c.is_control()
                        && !key.modifiers.contains(KeyModifiers::CONTROL)
                        && self.query.len() < 256 =>
                {
                    self.query.push(c);
                }
                _ => {}
            }
            return Action::None;
        }
        if !self.music.filtering {
            if let Some(action) = self.filter_key(key) {
                return action;
            }
        }
        if self.focus == Focus::Music {
            if let Some(action) = crate::music::key(self, key) {
                return action;
            }
        }
        if self.focus == Focus::Search {
            if key.code == KeyCode::Char('i') && key.modifiers.is_empty() {
                let Some(media) = self
                    .results
                    .get(self.search_cursor)
                    .and_then(|track| track.media.clone())
                else {
                    return Action::None;
                };
                return crate::details::open(self, &media.uri, &media.title, &media.kind);
            }
            if key.code == KeyCode::Char('x') && key.modifiers.is_empty() {
                if let Some(uri) = self
                    .results
                    .get(self.search_cursor)
                    .and_then(TrackView::playable_track_uri)
                {
                    if !self.search_selection.remove(uri) {
                        self.search_selection.insert(uri.to_owned());
                    }
                }
                return Action::None;
            }
            if key.code == KeyCode::Char('A') && !key.modifiers.contains(KeyModifiers::CONTROL) {
                let mut uris: Vec<String> = Vec::with_capacity(self.search_selection.len());
                for uri in self
                    .results
                    .iter()
                    .filter_map(TrackView::playable_track_uri)
                {
                    if self.search_selection.contains(uri)
                        && !uris.iter().any(|selected| selected.as_str() == uri)
                    {
                        uris.push(uri.to_owned());
                    }
                }
                if uris.is_empty() {
                    self.status = self.keys.prose("Select tracks with {select} first");
                    return Action::None;
                }
                let title = format!("{} selected tracks", uris.len());
                return crate::music::queue_choices(
                    self,
                    &title,
                    Action::PlayMany(uris.clone()),
                    Action::EnqueueMany(uris),
                );
            }
        }
        if self.focus == Focus::Search
            && (matches!(
                key.code,
                KeyCode::Enter | KeyCode::Char('P') | KeyCode::Char('a') | KeyCode::Char('N')
            ) || (key.code == KeyCode::Char('f') && key.modifiers.is_empty()))
        {
            let media = self
                .results
                .get(self.search_cursor)
                .and_then(|track| track.media.clone());
            if key.code == KeyCode::Char('f') {
                return media
                    .as_ref()
                    .and_then(|media| media.favorite_action())
                    .unwrap_or_else(|| {
                        self.status = "This item cannot be a favourite".into();
                        Action::None
                    });
            }
            if let Some(media) = media {
                if key.code == KeyCode::Enter {
                    if let Some(target) = media.open.clone() {
                        return self.open_page(|music| music.open(target, &media));
                    }
                    return crate::music::activate(self, &media);
                }
                if key.code == KeyCode::Char('P') {
                    return crate::music::choose(self, &media);
                }
                // Queue shortcuts require a speaker; the full playback menu
                // above may also contain library edits without one.
                if !self.connected
                    || !self
                        .players
                        .iter()
                        .any(|p| Some(&p.id) == self.selected_id.as_ref() && p.available)
                {
                    self.status = "Select an available speaker first".into();
                    return Action::None;
                }
                if key.code == KeyCode::Char('a') {
                    if media.kind == "folder" {
                        if let Some(target) = media.open {
                            return crate::music::queue_choices(
                                self,
                                &media.title,
                                Action::PlayFolder(target.clone()),
                                Action::EnqueueFolder(target),
                            );
                        }
                    } else if matches!(media.kind.as_str(), "album" | "playlist")
                        && media.available
                        && media.playable
                    {
                        return crate::music::queue_choices(
                            self,
                            &media.title,
                            Action::Play(media.uri.clone()),
                            Action::Enqueue(media.uri),
                        );
                    }
                }
                if media.playable && media.available {
                    return if key.code == KeyCode::Char('a') {
                        Action::Enqueue(media.uri)
                    } else {
                        Action::PlayNext(media.uri)
                    };
                }
                self.status = "This item is not available for playback".into();
                return Action::None;
            }
        }
        match key.code {
            KeyCode::Char('q') if self.confirm_quit => {
                self.ask_to_quit();
                Action::None
            }
            KeyCode::Char('q') => Action::Quit,
            KeyCode::Char('b') => {
                // The library has its own pane there, so asking again from the
                // table leads to it however deep the page is.
                if self.focus == Focus::Music && self.content == Focus::Music {
                    self.music.home();
                }
                self.focus = Focus::Music;
                self.content = Focus::Music;
                Action::None
            }
            KeyCode::F(4) => {
                self.focus = Focus::Queue;
                Action::None
            }
            KeyCode::Char('v') if key.modifiers.is_empty() => {
                self.now_playing = !self.now_playing;
                self.panel_for_lyrics = false;
                if self.now_playing && !self.panel_fits {
                    self.status = "Widen the window to see the now playing panel".into();
                }
                Action::None
            }
            KeyCode::Char('d') if key.modifiers.is_empty() => {
                self.focus_players();
                Action::None
            }
            KeyCode::F(2) => Action::OpenSettings,
            KeyCode::Char('?') => {
                crate::help::open(self);
                Action::None
            }
            KeyCode::Char('M') => {
                self.menu = Some(crate::controls::Menu::new(self));
                Action::None
            }
            KeyCode::Char('/') => {
                self.editing = true;
                self.focus = Focus::Search;
                self.content = Focus::Search;
                Action::None
            }
            KeyCode::Tab | KeyCode::BackTab => {
                // The panels of the results come before the next pane.
                if self.focus == Focus::Search {
                    let panels = self.search_panels();
                    let at = panels.iter().position(|p| p.contains(&self.search_cursor));
                    let to = at.and_then(|at| {
                        if key.code == KeyCode::BackTab {
                            at.checked_sub(1)
                        } else {
                            Some(at + 1)
                        }
                    });
                    if let Some(panel) = to.and_then(|to| panels.get(to)) {
                        self.search_cursor = panel.start;
                        self.settle();
                        return Action::None;
                    }
                }
                let stops = self.stops();
                let at = stops.iter().position(|stop| *stop == self.focus);
                let step = if key.code == KeyCode::BackTab {
                    stops.len() - 1
                } else {
                    1
                };
                match stops[(at.unwrap_or(0) + step) % stops.len()] {
                    Focus::Players => self.focus_players(),
                    focus => self.focus = focus,
                }
                // Music and search share the right pane; the queue has its own.
                if matches!(self.focus, Focus::Music | Focus::Search) {
                    self.content = self.focus;
                }
                Action::None
            }
            KeyCode::Esc => {
                match self.focus {
                    // Leave search results for the browser they came from.
                    Focus::Search => {
                        self.focus = Focus::Music;
                        self.content = Focus::Music;
                    }
                    Focus::Music if !self.music.history.is_empty() => self.leave_page(),
                    Focus::Library => self.focus = self.content,
                    Focus::Players => self.leave_players(),
                    _ => {}
                }
                Action::None
            }
            KeyCode::Down
            | KeyCode::Char('j')
            | KeyCode::Up
            | KeyCode::Char('k')
            | KeyCode::PageDown
            | KeyCode::PageUp
            | KeyCode::Home
            | KeyCode::End => {
                self.step(
                    self.focus,
                    match key.code {
                        KeyCode::Home => isize::MIN,
                        KeyCode::End => isize::MAX,
                        KeyCode::PageDown => 10,
                        KeyCode::PageUp => -10,
                        KeyCode::Down | KeyCode::Char('j') => 1,
                        _ => -1,
                    },
                );
                Action::None
            }
            KeyCode::Enter if self.focus == Focus::Library => {
                // Opening something else is what closes the page that was open.
                self.music.home();
                self.focus = Focus::Music;
                self.content = Focus::Music;
                self.act(key)
            }
            KeyCode::Enter if self.focus == Focus::Players && self.connected => {
                if let Some(p) = self.players.get(self.player_cursor).filter(|p| p.available) {
                    let id = p.id.clone();
                    self.leave_queue(std::time::Instant::now());
                    self.selected_id = Some(id.clone());
                    self.queue.clear();
                    self.queue_filter.clear();
                    self.queue_id.clear();
                    self.queue_details = serde_json::Value::Null;
                    self.title = "Loading queue…".into();
                    self.artist.clear();
                    self.elapsed = 0.0;
                    self.elapsed_at = None;
                    self.duration = 0.0;
                    self.forget_queue_error();
                    // Another speaker is no reason to show anything else.
                    self.leave_players();
                    Action::Select(id)
                } else {
                    Action::None
                }
            }
            KeyCode::Char('r') => Action::Refresh,
            KeyCode::Char('P') if self.focus == Focus::Queue => crate::music::choose_queued(self),
            KeyCode::Char('F') if self.connected => {
                let media = crate::music::Media::parse(
                    &self.queue_details["current_item"]["media_item"],
                    "track",
                );
                media.favorite_action().unwrap_or_else(|| {
                    self.status = "Nothing playing to favourite".into();
                    Action::None
                })
            }
            _ if !self.connected
                || !self
                    .players
                    .iter()
                    .any(|p| Some(&p.id) == self.selected_id.as_ref() && p.available) =>
            {
                Action::None
            }
            KeyCode::Char('c') if self.focus == Focus::Queue && key.modifiers.is_empty() => {
                if self.queue_id.trim().is_empty() {
                    self.status = "No active queue for this player yet".into();
                    Action::None
                } else {
                    let clear = crate::controls::clear(&self.queue_id);
                    self.ask(crate::controls::CLEAR.into(), clear);
                    Action::None
                }
            }
            KeyCode::Char(' ') => Action::Toggle,
            KeyCode::Char('>') => Action::Next,
            KeyCode::Char('<') => Action::Previous,
            KeyCode::Char('(') => self.chapter(false),
            KeyCode::Char(')') => self.chapter(true),
            KeyCode::Char('s') => Action::Command(crate::controls::Command::Player {
                name: "stop",
                args: serde_json::json!({}),
            }),
            // z and l keep shuffle and repeat off any shifted pair.
            KeyCode::Char('z') => self.queue_mode(
                "shuffle",
                serde_json::json!({
                    "shuffle_enabled": self.queue_details["shuffle_enabled"] != true
                }),
            ),
            KeyCode::Char('l') => {
                // off → all → one → off, matching the controls menu's modes.
                let next = match self.queue_details["repeat_mode"].as_str() {
                    Some("all") => "one",
                    Some("one") => "off",
                    _ => "all",
                };
                self.queue_mode("repeat", serde_json::json!({ "repeat_mode": next }))
            }
            KeyCode::Char('L') => crate::lyrics::toggle(self),
            KeyCode::Char('m') => {
                let muted = self
                    .players
                    .iter()
                    .find(|p| Some(&p.id) == self.selected_id.as_ref())
                    .and_then(|p| p.details["volume_muted"].as_bool());
                muted
                    .map(|v| {
                        Action::Command(crate::controls::Command::Player {
                            name: "volume_mute",
                            args: serde_json::json!({"muted":!v}),
                        })
                    })
                    .unwrap_or(Action::None)
            }
            KeyCode::Char('+') | KeyCode::Char('-') => {
                Action::Command(crate::controls::Command::Player {
                    name: if key.code == KeyCode::Char('-') {
                        "volume_down"
                    } else {
                        "volume_up"
                    },
                    args: serde_json::json!({}),
                })
            }
            KeyCode::Left | KeyCode::Right => self.seek(if key.code == KeyCode::Left {
                -10.0
            } else {
                10.0
            }),
            KeyCode::Enter | KeyCode::Delete | KeyCode::Char('J') | KeyCode::Char('K')
                if self.focus == Focus::Queue =>
            {
                let Some(item) = self
                    .queue
                    .get(self.queue_cursor)
                    .filter(|t| !t.id.is_empty())
                else {
                    return Action::None;
                };
                let (name, args) = match key.code {
                    KeyCode::Enter => ("play_index", serde_json::json!({"index":item.id})),
                    KeyCode::Delete => (
                        "delete_item",
                        serde_json::json!({"item_id_or_index":item.id}),
                    ),
                    KeyCode::Char('J') => (
                        "move_item",
                        serde_json::json!({"queue_item_id":item.id,"pos_shift":1}),
                    ),
                    _ => (
                        "move_item",
                        serde_json::json!({"queue_item_id":item.id,"pos_shift":-1}),
                    ),
                };
                Action::Command(crate::controls::Command::Queue {
                    id: self.queue_id.clone(),
                    name,
                    args,
                })
            }
            KeyCode::Enter | KeyCode::Char('a') if self.focus == Focus::Search => {
                if let Some(t) = self.results.get(self.search_cursor) {
                    if key.code == KeyCode::Enter {
                        Action::Play(t.uri.clone())
                    } else {
                        Action::Enqueue(t.uri.clone())
                    }
                } else {
                    Action::None
                }
            }
            _ => Action::None,
        }
    }
}

/// Single-line inputs exclude terminal control characters. Reject oversized
/// pastes atomically rather than silently truncating a URL or credential.
pub(crate) fn append_paste(value: &mut String, text: &str, limit: usize) -> bool {
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    if text.len() > limit.saturating_sub(value.len()) {
        return false;
    }
    value.push_str(&text);
    true
}

/// A question, and what a yes to it does.
pub struct Asking {
    pub popup: crate::popup::Popup,
    action: Action,
    /// The player it was about.
    player: Option<String>,
}

#[derive(Clone, Default)]
pub struct PlayerView {
    pub details: serde_json::Value,
    pub id: String,
    pub name: String,
    pub state: String,
    pub available: bool,
    pub volume: Option<u8>,
}

#[derive(Clone, Default)]
pub struct TrackView {
    pub media: Option<crate::music::Media>,
    pub id: String,
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub duration: f64,
}

impl TrackView {
    /// What it is; a row without details is a track.
    pub fn kind(&self) -> &str {
        self.media.as_ref().map_or("track", |media| &media.kind)
    }

    /// Selection is only for playable tracks, and uses the media URI rather
    /// than a search row's display/fallback URI.
    fn playable_track_uri(&self) -> Option<&str> {
        self.media
            .as_ref()
            .filter(|media| media.kind == "track" && media.available && media.playable)
            .map(|media| media.uri.as_str())
            .filter(|uri| !uri.is_empty())
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    Players,
    Music,
    Queue,
    Search,
    /// The library beside an open page or the search results. While neither
    /// covers it, it is the page `Music` stands for.
    Library,
}

/// Seconds within which a position can be that of a track that just started.
/// A crossfade does not begin at its very start.
pub const STARTING: f64 = 20.0;

/// See `App::take_position`.
#[derive(Clone, Copy)]
pub struct Held {
    since: std::time::Instant,
    elapsed: f64,
    at: std::time::Instant,
}

/// A seek that was just made.
pub struct Sought {
    when: std::time::Instant,
    /// The last position that did not fit it, and when that was right.
    refused: Option<(f64, std::time::Instant)>,
}

pub struct App {
    pub music: crate::music::Browser,
    /// Decoded local samples, when MA-TUI itself is a speaker this run.
    pub spectrum: Option<crate::visualizer::Analyzer>,
    pub visualizer: crate::visualizer::Meter,
    /// Persistent identity of MA-TUI's own endpoint, for explaining an empty
    /// visualizer when a different speaker is selected.
    pub local_endpoint: Option<String>,
    /// Whether that endpoint is another running copy of MA-TUI, not this one.
    pub speaker_elsewhere: bool,
    /// A newer version than this one, if there is one.
    pub update: Option<crate::update::Version>,
    /// Since when local audio has been without its connection.
    pub audio_lost: Option<std::time::Instant>,
    pub content: Focus,
    pub menu: Option<crate::controls::Menu>,
    pub queue_id: String,
    pub queue_details: serde_json::Value,
    pub palette: Palette,
    pub settings: Option<crate::settings::Settings>,
    pub exit: bool,
    pub players: Vec<PlayerView>,
    pub queue: Vec<TrackView>,
    pub results: Vec<TrackView>,
    /// What to say where the results would be, while there are none.
    pub search: Search,
    /// Search marks use media URIs, separate from the Music browser's page marks.
    pub search_selection: HashSet<String>,
    pub selected_id: Option<String>,
    /// What the player before showed, until the new one's queue is there.
    pub leaving: Option<Leaving>,
    pub title: String,
    pub artist: String,
    pub elapsed: f64,
    /// When `elapsed` was last set, so the position can be carried forward
    /// between snapshots. `None` means there is nothing to carry.
    pub elapsed_at: Option<std::time::Instant>,
    /// The seek made last, for as long as positions may not know of it.
    pub sought: Option<Sought>,
    /// A position near the start that waits for the track it belongs to.
    pub held: Option<Held>,
    /// When the next track was asked for.
    pub skipped: Option<std::time::Instant>,
    pub duration: f64,
    /// The running sleep timer as shown, kept up to date by `count_down`.
    pub sleep: Option<String>,
    pub status: String,
    /// Why the queue could not be read, until it can or another is chosen.
    pub queue_error: String,
    /// The routine notice on screen, and since when.
    pub notice: Option<(String, std::time::Instant)>,
    /// Since when a request has been waiting for its answer.
    pub pending: Option<std::time::Instant>,
    pub audio_status: String,
    pub focus: Focus,
    /// Whether the players took the keys from the queue, which stays on screen.
    pub over_queue: bool,
    pub player_cursor: usize,
    pub queue_cursor: usize,
    pub search_cursor: usize,
    /// What the queue and the search results are narrowed to. That of an open
    /// page is the page's.
    pub queue_filter: String,
    pub result_filter: String,
    /// Whether keys go to the filter of the focused pane.
    pub narrowing: bool,
    pub editing: bool,
    pub query: String,
    pub demo: bool,
    pub connected: bool,
    /// Whether reaching the server failed, rather than not having been tried.
    pub unreachable: bool,
    /// Whether the server is pushing changes rather than being asked for them.
    pub live: bool,
    /// Steps of marquee motion, advanced by the render loop rather than read
    /// from the clock here, so drawing stays a function of state.
    pub tick: u64,
    /// Set while drawing when something on screen is mid-scroll, so the loop
    /// knows this frame is not the final one.
    pub scrolling: bool,
    /// The cover for what is playing, when there is one and it is wanted.
    pub artwork: Option<crate::artwork::Art>,
    /// Bumped whenever the cover changes, so a renderer that writes outside the
    /// cell grid knows when what it drew is stale.
    pub artwork_generation: u64,
    /// The details pane, when open. It takes the browser column and the keys.
    pub details: Option<crate::details::Details>,
    /// Chapters of the playing item, named by its URI. Read them through
    /// `Chapters::current`, which hides a list loaded for another item.
    pub chapters: crate::chapters::Chapters,
    /// The audiobook whose chapter picker was asked for and has not arrived,
    /// so a slow answer opens only for that request.
    pub chapter_picker: Option<String>,
    /// The item whose bookmarks were asked for and have not arrived.
    pub bookmark_picker: Option<String>,
    /// The API schema the server reports, once known.
    pub schema: Option<u32>,
    /// How covers are drawn.
    pub renderer: crate::artwork::Renderer,
    /// The size of a cell in pixels, where the terminal reports it.
    pub cell: Option<(u16, u16)>,
    /// Where the cover was laid out this frame, for a renderer that has to
    /// write into it after the cells have been flushed.
    pub artwork_area: Option<Rect>,
    /// How the spectrum is drawn, from configuration.
    pub spectrum_style: crate::config::Spectrum,
    pub source: crate::config::Source,
    pub track_action: crate::config::TrackAction,
    /// Where the last frame put things, for the mouse.
    pub mouse: crate::mouse::Mouse,
    /// The keys of the shortcuts, from configuration.
    pub keys: crate::keys::Keymap,
    /// Name the keys at the bottom; off leaves one status line.
    pub key_hints: bool,
    /// Whether the now playing panel is wanted, and what the configuration
    /// last said about it.
    pub now_playing: bool,
    pub now_playing_configured: bool,
    /// Whether that panel has the lyrics in place of what comes next, and
    /// whether it was only opened for them.
    pub side_lyrics: bool,
    /// Whether the player shows the line being sung, from configuration.
    pub player_lyrics: bool,
    pub player_size: crate::config::PlayerSize,
    /// Seconds a line of lyrics is marked before its time.
    pub lyrics_lead: f64,
    /// How far the lyrics have come.
    pub lyrics_at: f64,
    pub panel_for_lyrics: bool,
    pub lyrics: Option<crate::lyrics::Side>,
    /// Whether the last window drawn had room for that panel.
    pub panel_fits: bool,
    /// Ask before `q` quits, from configuration.
    pub confirm_quit: bool,
    /// The question on screen, which has the keys.
    pub asking: Option<Asking>,
    /// Set while drawing when the spectrum is on screen. It is driven by the
    /// audio rather than by state changes, so it needs frames of its own; the
    /// rest of the interface still costs nothing when nothing has changed.
    pub animating: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            music: crate::music::Browser::default(),
            spectrum: None,
            visualizer: crate::visualizer::Meter::default(),
            local_endpoint: None,
            speaker_elsewhere: false,
            update: None,
            queue_error: String::new(),
            audio_lost: None,
            content: Focus::Music,
            menu: None,
            queue_id: String::new(),
            queue_details: serde_json::Value::Null,
            palette: Palette::default(),
            settings: None,
            exit: false,
            players: vec![],
            queue: vec![],
            results: vec![],
            search: Search::Idle,
            search_selection: HashSet::new(),
            selected_id: None,
            leaving: None,
            title: "No player selected".into(),
            artist: "Select a player and press Enter".into(),
            elapsed: 0.0,
            elapsed_at: None,
            sought: None,
            held: None,
            skipped: None,
            duration: 0.0,
            sleep: None,
            status: "Disconnected".into(),
            unreachable: false,
            notice: None,
            pending: None,
            audio_status: "Local audio · disabled".into(),
            focus: Focus::Players,
            over_queue: false,
            player_cursor: 0,
            queue_cursor: 0,
            search_cursor: 0,
            queue_filter: String::new(),
            result_filter: String::new(),
            narrowing: false,
            editing: false,
            query: String::new(),
            demo: false,
            connected: false,
            live: false,
            tick: 0,
            artwork: None,
            artwork_generation: 0,
            chapters: crate::chapters::Chapters::default(),
            details: None,
            chapter_picker: None,
            bookmark_picker: None,
            schema: None,
            renderer: Default::default(),
            cell: None,
            artwork_area: None,
            spectrum_style: crate::config::Spectrum::default(),
            source: crate::config::Source::default(),
            track_action: crate::config::TrackAction::default(),
            mouse: crate::mouse::Mouse::default(),
            keys: Default::default(),
            key_hints: true,
            now_playing: false,
            now_playing_configured: false,
            side_lyrics: false,
            player_lyrics: false,
            player_size: crate::config::PlayerSize::default(),
            lyrics_lead: 0.0,
            lyrics_at: f64::NEG_INFINITY,
            panel_for_lyrics: false,
            lyrics: None,
            panel_fits: true,
            confirm_quit: false,
            asking: None,
            scrolling: false,
            animating: false,
        }
    }
}

/// What the player before showed.
pub struct Leaving {
    player: Option<String>,
    queue: Vec<TrackView>,
    queue_filter: String,
    queue_id: String,
    queue_details: serde_json::Value,
    title: String,
    artist: String,
    elapsed: f64,
    duration: f64,
    since: std::time::Instant,
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    // Only the drawing sees it. Keys and clicks work on the new player's queue,
    // so none of them can reach the one before.
    app.swap_leaving();
    draw_screen(frame, app);
    app.swap_leaving();
}

fn draw_screen(frame: &mut Frame, app: &mut App) {
    let palette = app.palette;
    app.mouse.clear();
    app.scrolling = false;
    app.artwork_area = None;
    if let Some(settings) = &app.settings {
        settings.draw(frame, palette, &app.mouse);
        return;
    }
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
            Paragraph::new("MA-TUI\nResize to 50 x 16\nq: quit")
                .style(Style::default().fg(palette.accent)),
            area,
        );
        if let Some(Asking { popup, .. }) = &app.asking {
            popup.draw(frame, palette, &app.mouse);
        }
        return;
    }
    app.settle();
    crate::panes::draw(frame, app, area);
    if let Some(Asking { popup, .. }) = &app.asking {
        let covered = popup.draw(frame, palette, &app.mouse);
        // The pixels of a cover would lie on top of it.
        app.artwork_area = app.artwork_area.filter(|art| !art.intersects(covered));
    }
}

/// Said when that one has gone.
pub const TAKEN_OVER: &str = "This MA-TUI now plays the music on this computer";

/// Said once by a copy that leaves the speaker to one already running.
pub const ELSEWHERE: &str =
    "Another MA-TUI is running and plays the music; this one is a remote control";

/// The status stands out while the server is out of reach.
pub(crate) fn status_style(app: &App) -> Style {
    if app.unreachable {
        Style::default()
            .fg(app.palette.accent)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(app.palette.secondary)
    }
}

/// The most rows that takes from the players.
pub(crate) fn connection_rows(app: &App) -> u16 {
    if app.connected {
        0
    } else {
        2
    }
}

/// Say above the players that there is no connection, as they are then the last
/// known ones or none at all. Returns what is left of the area.
pub(crate) fn draw_connection(frame: &mut Frame, app: &App, area: Rect) -> Rect {
    if app.connected || area.height == 0 {
        return area;
    }
    let (text, style) = if app.unreachable {
        ("Not connected, retrying…", status_style(app))
    } else {
        ("Connecting…", Style::default().fg(app.palette.secondary))
    };
    let lines = (columns(text) as u16)
        .div_ceil(area.width.max(1))
        .min(area.height);
    frame.render_widget(
        Paragraph::new(text)
            .style(style)
            .wrap(ratatui::widgets::Wrap { trim: true }),
        Rect {
            height: lines,
            ..area
        },
    );
    Rect {
        y: area.y + lines,
        height: area.height - lines,
        ..area
    }
}

/// The status, with local audio before it only when that is in trouble.
pub(crate) fn status_line(app: &App) -> String {
    let state = app.audio_status.split(" · ").nth(1).unwrap_or_default();
    let trouble = ["reconnecting", "recovering", "failed", "unknown"]
        .iter()
        .any(|word| state.starts_with(word));
    let line = app.status.lines().next().unwrap_or_default().to_owned();
    if trouble {
        // What it is and why, without the format of the file, which begins with
        // the name of a codec in capitals.
        let mut parts: Vec<_> = app.audio_status.split(" · ").collect();
        parts.truncate(3);
        if parts.len() > 2 && !parts[2].starts_with(|c: char| c.is_ascii_lowercase()) {
            parts.pop();
        }
        if !line.is_empty() {
            parts.push(&line);
        }
        return parts.join(" · ");
    }
    line
}

/// Whether a menu, the details view or a text field has the keys, which work
/// differently there.
fn takes_input(app: &App) -> bool {
    app.asking.is_some()
        || app.menu.is_some()
        || app.details.is_some()
        || app.music.filtering
        || app.narrowing
        || app.editing
}

/// Keys for the focused pane, with transport controls when they are active.
/// Shortcuts are written as `Keymap::hints` reads them.
fn hints(app: &App) -> &'static str {
    if app.asking.is_some() {
        return crate::popup::HINT;
    }
    if let Some(menu) = &app.menu {
        return if menu.prompt.is_some() {
            "Enter submit input · Esc cancel input"
        } else if menu.filtering {
            "Enter choose option · Esc clear filter · Up/Down move"
        } else {
            "Enter choose option · / filter menu · Esc close menu · Up/Down move"
        };
    }
    if app.details.is_some() {
        return "Up/Down scroll · PgUp/PgDn page · Esc close details";
    }
    if app.music.filtering {
        return "Enter apply filter · Esc cancel filter";
    }
    if app.narrowing {
        return "Enter keep filter · Esc clear filter · Up/Down move";
    }
    if app.editing {
        return "Enter submit search · Ctrl-U clear · Esc cancel search";
    }
    match app.focus {
        Focus::Players => {
            "Enter select speaker · Up/Down move · Tab change pane · {library} music · {search} search · {settings} settings"
        }
        Focus::Queue => {
            "Enter play item · {item_menu} item menu · {remove} remove item · {move_down}/{move_up} move item · {clear_queue} clear queue · {reload} reload · Tab change pane · {library} music"
        }
        Focus::Music if matches!(&app.music.page.target, crate::music::Target::Library { .. }) => {
            "Enter open/play menu · {item_menu} playback menu · {select} select track · {selected} selected replace/add menu · {add} add item or choose queue · {play_next} play next · {favourite} favourite · {details} details · Esc back · {reload} reload · {previous_page}/{next_page} previous/next page · {sort} sort · {filter} filter · {search} search · Tab change pane"
        }
        Focus::Music if matches!(&app.music.page.target, crate::music::Target::Podcast { .. }) => {
            "Enter open/play menu · {item_menu} playback menu · {select} select track · {selected} selected replace/add menu · {add} add item or choose queue · {play_next} play next · {favourite} favourite · Esc back · {reload} reload · {previous_page}/{next_page} previous/next page · {search} search · Tab change pane"
        }
        Focus::Music if app.music.page.editable_playlist().is_some() => {
            "Enter open/play menu · {item_menu} playback menu · {play_from_here} play from here · {remove} remove track · {move_down}/{move_up} move track · {select} select track · {selected} selected replace/add menu · {add} add item or choose queue · {play_next} play next · {favourite} favourite · {details} details · Esc back · {reload} reload · {search} search · Tab change pane"
        }
        Focus::Music if app.music.page.is_ordered_collection() => {
            "Enter open/play menu · {item_menu} playback menu · {play_from_here} play from here · {select} select track · {selected} selected replace/add menu · {add} add item or choose queue · {play_next} play next · {favourite} favourite · {details} details · Esc back · {reload} reload · {search} search · Tab change pane"
        }
        Focus::Library => "Enter open · Up/Down move · Esc back to the page · Tab change pane",
        Focus::Music => {
            "Enter open/play menu · {item_menu} playback menu · {select} select track · {selected} selected replace/add menu · {add} add item or choose queue · {play_next} play next · {favourite} favourite · {details} details · Esc back · {reload} reload · {search} search · Tab change pane"
        }
        Focus::Search => {
            "Enter open/play menu · {item_menu} playback menu · {select} select track · {selected} selected replace/add menu · {add} add item or choose queue · {play_next} play next · {favourite} favourite · {details} details · {search} search · Esc back · Tab change pane"
        }
    }
}

const TRANSPORT_HINTS: &str = "{play_pause*} pause/resume · {previous}/{next} previous/next · {stop} stop · {volume_up}/{volume_down} volume · {mute} mute · {shuffle} shuffle · {repeat} repeat · {lyrics} lyrics · {controls} controls · {help} help";
/// The same keys while the playing item has chapters to move between.
const CHAPTER_HINTS: &str = "{play_pause*} pause/resume · {previous}/{next} previous/next · {previous_chapter}/{next_chapter} chapter · {stop} stop · {volume_up}/{volume_down} volume · {mute} mute · {shuffle} shuffle · {repeat} repeat · {lyrics} lyrics · {controls} controls · {help} help";

/// Wrap only between labels: splitting a shortcut from its operation leaves
/// the exact orphan abbreviations these hints are meant to replace.
pub(crate) fn hint_rows(app: &App, width: usize, max_rows: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let transport = if !takes_input(app) {
        if app.chapters.current(&app.queue_details).is_empty() {
            TRANSPORT_HINTS
        } else {
            CHAPTER_HINTS
        }
    } else {
        ""
    };
    for group in [hints(app), transport]
        .into_iter()
        .filter(|group| !group.is_empty())
    {
        let group = app.keys.hints(group);
        let mut row = String::new();
        for label in group.split(" · ") {
            if !row.is_empty() && row.chars().count() + 3 + label.chars().count() > width {
                rows.push(std::mem::take(&mut row));
            }
            if !row.is_empty() {
                row.push_str(" · ");
            }
            row.push_str(label);
        }
        rows.push(row);
    }
    if rows.len() <= max_rows {
        return rows;
    }

    // At the 50x16 minimum there are only three rows left for hints. Keep the
    // important pane actions and the route to the full controls menu readable.
    let compact = if let Some(menu) = &app.menu {
        if menu.prompt.is_some() {
            [
                "Enter submit input · Esc cancel input",
                "Type to edit input",
            ]
        } else if menu.filtering {
            [
                "Enter choose option · Esc clear filter",
                "Type to filter options",
            ]
        } else {
            ["Enter choose option · Esc close menu", "/ filter menu"]
        }
    } else if app.details.is_some() {
        ["Up/Down scroll · Esc close details", "PgUp/PgDn page"]
    } else if app.music.filtering {
        [
            "Enter apply filter · Esc cancel filter",
            "Type to edit filter",
        ]
    } else if app.narrowing {
        [
            "Enter keep filter · Esc clear filter",
            "Type to edit filter",
        ]
    } else if app.editing {
        ["Enter submit search · Esc cancel search", "Type a query"]
    } else {
        match app.focus {
            Focus::Players => [
                "Enter select speaker · Tab change pane",
                "{library} music · {search} search · {settings} settings",
            ],
            Focus::Queue => [
                "Enter play item · {clear_queue} clear queue",
                "{remove} remove item · {move_down}/{move_up} move item",
            ],
            Focus::Music | Focus::Search | Focus::Library => [
                "Enter open/play menu · {item_menu} playback menu",
                "{selected} replace/add selected · {add} add item / choose queue",
            ],
        }
    };
    let compact_transport =
        (!transport.is_empty()).then_some("{play_pause*} pause/resume · {help} help");
    compact
        .into_iter()
        .chain(compact_transport)
        .map(|row| app.keys.hints(row))
        .filter(|row| !row.is_empty())
        .take(max_rows)
        .collect()
}

/// How many terminal columns `text` takes.
pub(crate) fn columns(text: &str) -> usize {
    ratatui::text::Span::raw(text).width()
}

/// `text` cut to at most `width` columns, ending in `…` when cut.
pub(crate) fn fit_columns(text: &str, width: usize) -> String {
    if columns(text) <= width {
        return text.to_owned();
    }
    let mut cut = String::new();
    let mut used = 1; // the ellipsis
    for c in text.chars() {
        let mut buffer = [0; 4];
        let wide = columns(c.encode_utf8(&mut buffer));
        if used + wide > width {
            break;
        }
        used += wide;
        cut.push(c);
    }
    if width > 0 {
        cut.push('…');
    }
    cut
}

/// Why there are no search results to show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Search {
    /// Nothing was searched for, or the results speak for themselves.
    #[default]
    Idle,
    /// The server has not answered this query yet.
    Waiting(String),
    /// It found nothing for this one.
    Nothing(String),
    Failed(String),
}

impl Search {
    pub fn note(&self, keys: &crate::keys::Keymap) -> Option<String> {
        match self {
            Self::Idle => None,
            Self::Waiting(query) => Some(format!("Searching for “{query}”…")),
            Self::Nothing(query) => Some(format!(
                "Nothing found for “{query}”. {}",
                keys.prose("Press {search} to change the search.")
            )),
            Self::Failed(error) => Some(format!(
                "Search failed: {error}. {}",
                keys.prose("Press {search} and Enter to try again.")
            )),
        }
    }
}

pub(crate) fn progress(app: &App) -> f64 {
    if app.duration > 0.0 && app.elapsed.is_finite() && app.duration.is_finite() {
        (app.elapsed / app.duration).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(crate) fn transport(state: &str) -> &'static str {
    match state {
        "playing" => "▶",
        "paused" => "⏸",
        _ => "■",
    }
}

/// Advance the visualizer for this frame and say whether there is anything to
/// draw. Bars are only ever drawn from decoded samples this process is playing.
pub(crate) fn spectrum(app: &mut App, width: u16) -> bool {
    let (bars, _, _) = crate::visualizer::columns(width, app.spectrum_style);
    let now = std::time::Instant::now();
    let bands = app.spectrum.as_ref().and_then(|a| a.capture(now).ok());
    let heard = bands.is_some();
    app.visualizer.update(bands, bars, now);
    heard
}

/// Draw the heading of what covers a pane and return the area left below it.
pub(crate) fn heading(
    frame: &mut Frame,
    area: Rect,
    palette: Palette,
    label: &str,
    active: bool,
) -> Rect {
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(area);
    // A cell grid has one type size, so the focused pane is marked by filling
    // its heading rather than enlarging it: a bar of colour is findable at a
    // glance in a way a colour change alone is not.
    let style = if active {
        palette.filled()
    } else {
        Style::default()
            .fg(palette.secondary)
            .add_modifier(Modifier::BOLD)
    };
    frame.render_widget(
        Paragraph::new(Line::styled(format!(" {label} "), style)),
        rows[0],
    );
    rows[1]
}

/// Scroll text too wide for its column, holding at each end long enough to read
/// it. Returns whether it is mid-scroll so the loop keeps drawing.
pub fn marquee(text: &str, width: usize, step: u64) -> (String, bool) {
    let characters: Vec<char> = text.chars().collect();
    if width == 0 || characters.len() <= width {
        return (text.to_owned(), false);
    }
    const HOLD: u64 = 10;
    let travel = (characters.len() - width) as u64;
    let phase = step % (travel + HOLD * 2);
    let offset = phase.saturating_sub(HOLD).min(travel) as usize;
    (
        characters[offset..offset + width].iter().collect(),
        phase < travel + HOLD * 2,
    )
}

pub fn duration(seconds: f64) -> String {
    let seconds = if seconds.is_finite() {
        seconds.max(0.0) as u64
    } else {
        0
    };
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
