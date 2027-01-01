# Changelog

## [2.3.0](https://github.com/RomRider/ma-tui/compare/v2.2.0...v2.3.0) (2027-01-01)


### Features

* give a roomy queue a column of albums ([#10](https://github.com/RomRider/ma-tui/issues/10)) ([b8e95ac](https://github.com/RomRider/ma-tui/commit/b8e95ac10c5f15ab0724d90f807c0f5fd421b53c))
* page through a list with the mouse ([#15](https://github.com/RomRider/ma-tui/issues/15)) ([364bdeb](https://github.com/RomRider/ma-tui/commit/364bdeb6a49401692d9bd54b6e14cd53f4d5760c))


### Bug Fixes

* update zbus and audit dependencies only when they change ([#16](https://github.com/RomRider/ma-tui/issues/16)) ([f8b4017](https://github.com/RomRider/ma-tui/commit/f8b40171f1a5de860bc2c81a551c698bf83abe53))

## [2.2.0](https://github.com/RomRider/ma-tui/compare/v2.1.0...v2.2.0) (2026-12-26)


### Features

* a big player at the top, as a setting ([#9](https://github.com/RomRider/ma-tui/issues/9)) ([29dff66](https://github.com/RomRider/ma-tui/commit/29dff6680b36f184a36846414313e50adcad8164))
* choose the keys of the shortcuts, and ask in popups ([#7](https://github.com/RomRider/ma-tui/issues/7)) ([d73014b](https://github.com/RomRider/ma-tui/commit/d73014b89b2b7e15dde16a753f709b4471eca396))

## [2.1.0](https://github.com/RomRider/ma-tui/compare/v2.0.0...v2.1.0) (2026-12-26)


### Features

* install script, update check and ma-tui update ([#3](https://github.com/RomRider/ma-tui/issues/3)) ([02a442a](https://github.com/RomRider/ma-tui/commit/02a442a114ceb1d7830952042655ae0631a6f210))
* releases for ARM64 ([#4](https://github.com/RomRider/ma-tui/issues/4)) ([0948498](https://github.com/RomRider/ma-tui/commit/09484985fdd6567ff56025bf1d7aee7e03fbb430))

## [2.0.0](https://github.com/RomRider/ma-tui/compare/v1.3.0...v2.0.0) (2026-12-25)


### ⚠ BREAKING CHANGES

* `layout` in the config file is ignored.

### Features

* add a key_hints setting for a one-line status bar ([4e6e08f](https://github.com/RomRider/ma-tui/commit/4e6e08f547daf76194746a50360d8df4be714977))
* add a now playing panel to the panes layout ([f902bdb](https://github.com/RomRider/ma-tui/commit/f902bdb172209a7c7460d28aa85736dc56fb5f5d))
* add a panes layout with one line per item ([b085cbf](https://github.com/RomRider/ma-tui/commit/b085cbfdc629c853c2ef6af1d4e2825d10b050bb))
* add a queue box to the panes layout ([0bfec09](https://github.com/RomRider/ma-tui/commit/0bfec09b27b56f3b4d81a5cdd5bccfc63d122308))
* add buttons to the player of the panes layout ([0d1d13d](https://github.com/RomRider/ma-tui/commit/0d1d13d8b346638baaffa18eaf7bf3e2970e3e69))
* add mouse support ([43078bf](https://github.com/RomRider/ma-tui/commit/43078bf5793b2f45379435480cd58c2495af48b3))
* allow turning the spectrum off ([18cc1b4](https://github.com/RomRider/ma-tui/commit/18cc1b48687b52a3f3af955b1bc5aae2e96e87b1))
* ask before quitting ([241d352](https://github.com/RomRider/ma-tui/commit/241d35291c52371d734b76065e251e6eb4c060a9))
* choose the format streamed to this computer ([74db724](https://github.com/RomRider/ma-tui/commit/74db72414b4e028f1a6e8ede7d0cc9f4ccc55e0c))
* choose what Enter and a double-click do with a track ([4dc62e9](https://github.com/RomRider/ma-tui/commit/4dc62e93a7a35df4bdd859c1aedefd36c2857275))
* clear routine notices after a few seconds ([9f3e5c8](https://github.com/RomRider/ma-tui/commit/9f3e5c89a6a7bfd50422ea93d2496bb7945d25c8))
* draw album art with the kitty graphics protocol ([51de7ea](https://github.com/RomRider/ma-tui/commit/51de7ea784695d03460af2f42fc900223675e705))
* draw the seek bar in braille ([73c1467](https://github.com/RomRider/ma-tui/commit/73c1467618981c7e458121180a617ffa4e699cdd))
* filter open pages, the queue and search results ([7cc460c](https://github.com/RomRider/ma-tui/commit/7cc460cbe06003a5a3fe9def19619f3fac14e96f))
* filter with t instead of F5 ([35c3017](https://github.com/RomRider/ma-tui/commit/35c301777c0094823a3f54631256de0add4a599e))
* follow the lyrics in the now playing panel ([5448216](https://github.com/RomRider/ma-tui/commit/5448216ce572de82dc7315ca0af3fbbdaf88983e))
* go back with the mouse in the panes layout ([60743a2](https://github.com/RomRider/ma-tui/commit/60743a29d0aa767f3837099a33c9538e7451f4a0))
* go to an item's album and artists ([67d9995](https://github.com/RomRider/ma-tui/commit/67d999519a4e7294ed377d55b47d74914fb97a57))
* go to the players with d ([5cc34c5](https://github.com/RomRider/ma-tui/commit/5cc34c57c1c558dcd2e081a4498a0546d599c129))
* keep playing while the settings are open ([71e777c](https://github.com/RomRider/ma-tui/commit/71e777c3d1e444377fd9b39ef9cb73a75e3ddb5e))
* keep the text of the last search ([a6c5669](https://github.com/RomRider/ma-tui/commit/a6c5669ba70052980ebe1827c14ebc2c5e2208f6))
* let library entries be hidden ([7628306](https://github.com/RomRider/ma-tui/commit/762830681ed315a6822464e839b3fcf684e04a09))
* let theme colors be transparent ([feb2329](https://github.com/RomRider/ma-tui/commit/feb232909e150463baf59b688d12075f5a966c25))
* list the albums an artist appears on ([8daae46](https://github.com/RomRider/ma-tui/commit/8daae469304d5695195f368c2c483e27d2b20098))
* list the keys under ? and move the controls to F6 ([1fe2b0a](https://github.com/RomRider/ma-tui/commit/1fe2b0a8721946f63d564cb9a3fa9274c1f250a7))
* mark lyrics a little early, by an adjustable time ([158bc1e](https://github.com/RomRider/ma-tui/commit/158bc1ea3d7be43a477f355971d874aa66e57dc0))
* name every music provider ([b51c39a](https://github.com/RomRider/ma-tui/commit/b51c39aad50200a07c67cf7c47828bd422bc7cf4))
* name the source in the border of the player ([3b97823](https://github.com/RomRider/ma-tui/commit/3b9782354633dd286efff32857b098333f4129c5))
* only report commands whose result is not in view ([17ef7c7](https://github.com/RomRider/ma-tui/commit/17ef7c714b267b7267b329a50b75b684d1046712))
* open a menu for a queue item with P or a right-click ([a60c76a](https://github.com/RomRider/ma-tui/commit/a60c76a99e964da106b5971b4b464c8da1e9187c))
* open the playback controls with M instead of F6 ([2f34fe0](https://github.com/RomRider/ma-tui/commit/2f34fe0868fd9e7fe11d9147d3f2287406d40f11))
* play from a double-clicked line of the lyrics ([e864853](https://github.com/RomRider/ma-tui/commit/e8648539506af3530341c99dd28513e792e78082))
* read a theme file of MA-TUI's own ([5da319a](https://github.com/RomRider/ma-tui/commit/5da319a308901f71ad32f402e902577aecf46865))
* rebuild the settings screen with every setting and mouse support ([4beca78](https://github.com/RomRider/ma-tui/commit/4beca78dda8aefb5fe0acc2eb61eabf9ff37cfb1))
* remove the classic layout ([d9adcf9](https://github.com/RomRider/ma-tui/commit/d9adcf98e65bcac343d4b30c2669ba9a6f1b6b3a))
* say that a search runs, found nothing or failed ([50149c6](https://github.com/RomRider/ma-tui/commit/50149c669493dcde491e0559f731bc47b8220416))
* show artists in the queue beside the table ([6e2c577](https://github.com/RomRider/ma-tui/commit/6e2c577200afcac7ff52d5b156ca7e17b0efcd21))
* show how the server converts the playing file ([6dc35d3](https://github.com/RomRider/ma-tui/commit/6dc35d3c31d614186504929a1ff21074cc6a5128))
* show lost connections and remember the volume ([387d46a](https://github.com/RomRider/ma-tui/commit/387d46a8773129d2dc29937fb04b95474957dd53))
* show search results in a panel for each kind ([33db170](https://github.com/RomRider/ma-tui/commit/33db1704610e7a314cccf1f3c4b6ee696b5f1e39))
* show the line being sung in the player ([37d69ac](https://github.com/RomRider/ma-tui/commit/37d69acf48d6453777abac5d56e2ab901a97622a))
* show the quality of the playing file in the panes layout ([97800a2](https://github.com/RomRider/ma-tui/commit/97800a2ea9c5b15d7cde886cdd6bf58485950df0))
* show which provider music comes from ([735487d](https://github.com/RomRider/ma-tui/commit/735487dad038f281d7467cbb4d37a7742ab576c5))
* sort the players ([eeddb04](https://github.com/RomRider/ma-tui/commit/eeddb041a57cff041d9d1422603fe6b7f7bd69aa))
* switch settings panels with Tab ([1e56bfe](https://github.com/RomRider/ma-tui/commit/1e56bfe40eca7b0e4d37f6c4bd5b110a58a3c018))
* take over as the speaker when the other copy quits ([4475346](https://github.com/RomRider/ma-tui/commit/447534678b57455e7beaffd2bbcf9b863ca5eaa5))


### Bug Fixes

* count the position from when the server measured it ([5309066](https://github.com/RomRider/ma-tui/commit/530906632346b3ba84c807c84fde37609cd3e329))
* drop a queue error once the queue is there ([6fd0491](https://github.com/RomRider/ma-tui/commit/6fd049166773989207f474ebaccbca6724bfec9c))
* go back to the search results from what they opened ([42ca123](https://github.com/RomRider/ma-tui/commit/42ca123c05aa0eef812b8a8de9b4a8e401462473))
* keep the lyrics in place until the next track is known ([f386e0f](https://github.com/RomRider/ma-tui/commit/f386e0f2990d96ce044b6e4cf141ec89110df4e9))
* keep the marked line of the lyrics steady ([0c74099](https://github.com/RomRider/ma-tui/commit/0c7409993c51f52b2475ffd2ff003a662b4f28a0))
* keep the media controls with the speaker ([098a14a](https://github.com/RomRider/ma-tui/commit/098a14ab5782f245c3d720b06fd5928d4e716d1b))
* keep the player steady while another one loads ([499a54b](https://github.com/RomRider/ma-tui/commit/499a54b6da689ab6ac5b1c22c23aea3c7da783b4))
* keep the screen in place when a player is chosen ([1add2bd](https://github.com/RomRider/ma-tui/commit/1add2bd58cd0ad8fb523c8ceaa5e44ec45e40e59))
* let only one running copy be the speaker ([1462d74](https://github.com/RomRider/ma-tui/commit/1462d742403c5ffc9d8e0ec86567c4fb3e6fbf8d))
* let Tab reach the library beside an open page ([e450928](https://github.com/RomRider/ma-tui/commit/e4509286aedadf7835e070ca00eeea7ce20ce901))
* look for the lyrics of library tracks online ([6349c3c](https://github.com/RomRider/ma-tui/commit/6349c3c84e1db03c7d7698abef9b25c5d8ece7d4))
* quit when the terminal closes instead of spinning ([80cb29a](https://github.com/RomRider/ma-tui/commit/80cb29a99306e81d23cf28c94d3284357c57aff8))
* say goodbye to the server when quitting ([9655b95](https://github.com/RomRider/ma-tui/commit/9655b95bf28c7cb2bdf54cccc690f52291d81eed))
* seek from the lyrics without jumping about ([ed95cd8](https://github.com/RomRider/ma-tui/commit/ed95cd8e1e4a7059a826f0a5782c37668bca1539))
* send the current Sendspin message names to Music Assistant 2.11 ([aaeb469](https://github.com/RomRider/ma-tui/commit/aaeb469f73192b58e0bc59dbde477b3c17e37f7d))


### Continuous Integration

* build and publish releases of the fork ([6804230](https://github.com/RomRider/ma-tui/commit/6804230b4f037d8b5d8efc0596088761c00acf64))

## 1.3.0 — 2026-12-22

### Music

- Play an album or playlist from any of its tracks: **H** on the highlighted
  track, or **Play from here** in its menu, replaces the queue with that track
  and everything after it.
- **L** shows the playing track's lyrics, and **Lyrics** in a track's menu shows
  that track's. Timed lyrics follow playback line by line. MA-TUI asks Music
  Assistant for them only when you open them.
- Edit a playlist from its page, where Music Assistant lets you: **Delete**
  removes the highlighted track after asking, and on Music Assistant 2.11
  **J** and **K** move it down and up. The same entries are in the track's menu.
- Albums, playlists and artists with more than 500 items are listed whole on
  Music Assistant 2.11.

### Bookmarks

- On Music Assistant 2.11, mark a place in the playing audiobook or podcast
  episode, go back to it, or remove it, from **Bookmarks** in the playback
  controls. Removing asks first.

### Sleep timer

- Now Playing shows a running sleep timer and the time left.
- On Music Assistant 2.11 the timer can also stop at the end of the current
  track, episode, audiobook or chapter, from **Sleep timer** in the playback
  controls.

### Local audio

- Recognise MA-TUI's own speaker on Music Assistant 2.11. Stable 2.11 gives
  every player an id of its own and names the Sendspin client separately, so
  the speaker was neither selected at startup nor treated as local.
- Move the embedded Sendspin client from 0.3.8 to 0.4.0, which corrects drift
  more gently and follows the current clock filter. Stream events now arrive in
  one order. Volume, mute and delay are still confirmed to the server only once
  the local output has applied them.
- Buffer underruns no longer appear in the local audio diagnostics or rebuild
  the output after three in ten seconds. The audio backend recovers from them
  itself, and 0.4.0 does not report them. An output that stops asking for audio is still rebuilt.

### Music Assistant compatibility

- Target stable Music Assistant 2.11.1. 2.10.x keeps working as before. Local
  playback was checked against disposable 2.11.1 and 2.10.16 servers with
  silent output, and by ear on a PipeWire laptop. 2.11 accepts this client through its
  **Allow older Sendspin devices and apps** setting, which is on by default.

### Dependencies

- Update `zbus` to 6.6.0.

## 1.2.1 — 2026-12-09

### Podcasts and event stream

- Ignore mid-playback `media_item_played` progress heartbeats (`is_playing: true`,
  `fully_played: false`) emitted every ~30 seconds for scrobblers without a
  playlog update, stopping progress-tracking views such as **Unplayed
  podcasts** from reloading twice a minute during active playback. Settled
  (`is_playing: false`), finished (`fully_played: true`), and `playlog_updated`
  events still trigger refreshes immediately.

### Dependencies

- Security updates for `url` (RUSTSEC-2026-0592) and `serde_json` 1.0.157
  (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659), and updates to
  `zbus` 6.5.0, `clap` 4.6.10, `anyhow` 1.0.105, `uuid` 1.29.3, `serde` 1.0.230
  and `pin-project-lite` 0.2.19.

## 1.2.0 — 2026-11-13

### Podcasts and audiobooks

- Chapters of the playing audiobook or episode are loaded and shown in the
  playback controls. ( and ) step to the previous or next chapter, and ( restarts
  the current one after its first few seconds. An audiobook can also be started
  at a chosen chapter from **Chapters…** in its item menu. Music Assistant 2.10.9
  ignores a chapter start for a podcast episode, so an episode's chapters are
  reached once it is playing.
- **i** in Music or Search opens a details pane for a podcast, episode or
  audiobook: show notes, date, people, season and episode numbers, and links.
  Remote descriptions are reduced to plain text: markup is dropped, entities
  are decoded, and control and invisible formatting characters are removed.
- Episode rows show their publish date and, where the feed gives them, season
  and episode numbers.
- Episode listings are paged and ordered by the episode's position, newest
  first, so a show longer than one server page can be read in full.
- **Unplayed podcasts** asks Music Assistant 2.11 to filter finished episodes
  itself, and follows each show's pages past a run of finished ones. On 2.10.x
  each show's episodes are read and filtered here, as before.
- Transcripts (Music Assistant 2.11): **t** in an episode's details reads its
  transcript when the server has one. While that episode plays, the pane follows
  the line being spoken and names the speaker. Scrolling by hand stops
  following, and **End** resumes it. Very long transcripts are shortened, and
  the pane says so.

### Music Assistant compatibility

- Target stable Music Assistant 2.10.9. MA-TUI reads the server's API schema
  version and uses the 2.11 forms where they differ: the new library sort
  arguments, and the per-user favourites event, including for rows shown under
  a provider's URI. Year sort is not offered for tracks.
- Features that need 2.11 stay hidden on 2.10.x, where behaviour is unchanged.

### Local playback

- Move the embedded Sendspin client from 0.3.7 to 0.3.8. It holds back sync
  corrections while a freshly opened output stream's reported delay settles,
  which stops several seconds of up-to-4% speed correction after playback
  starts on some ALSA-over-PulseAudio/PipeWire setups, and it adds unsigned
  24-bit output. The protocol and MA-TUI's use of the API are unchanged.
- Live checks with 0.3.8 passed registration, stream start, monitored
  non-silent output, seek, pause and resume, volume and mute events, a track
  change and reconnect against disposable 2.10.9 and 2.11.0b8 servers and a
  2.10.4 server. Output went to ALSA's null sink, so audible playback was not
  checked.

### Dependencies

- MPRIS moves to zbus 6. Tokio, rustls-webpki/webpki-roots, quinn-proto and
  quinn-udp are updated for RustSec advisories.

### Not yet validated

- The 2.11 features were tested against recorded fixtures and a disposable
  2.11.0b8 server, not a real 2.11 library.

## 1.1.1 — 2026-10-09

### Music Assistant compatibility

- Target stable Music Assistant 2.10.5, retaining the Sendspin 0.3.7 client and
  existing HTTP, event and local-audio integration. No 2.11-only features are
  included.
- Align offline connection fixtures with server version 2.10.5 and API schema
  65. A disposable real 2.10.5 server also passed authentication, local-speaker
  registration, synthetic audio into ALSA null, progress, live volume updates,
  and queue clearing from the terminal.
- Update compatibility and package guidance without relabeling historical
  2.10.2 physical-playback results as 2.10.5 validation.
- Add disposable-container Flatpak build/verification with private keyring and
  null audio output. Sandbox, terminal/controller and silent audio checks pass;
  physical desktop playback and media-key qualification remain unperformed.
- Keep bounded audio-byte reservations compatible with Rust 1.99's atomic API
  deprecation without raising the compiler requirement or changing queue limits.

Music Assistant 2.10.3 changed the server's autoplay default to off. Queues
following that default may stop at the end; MA-TUI's autoplay control remains
available. The server's resume, grouping and reconnect fixes require no new
MA-TUI command format.

## 1.1.0 — 2026-09-25

### Queue and playback

- Clear the active queue directly from Queue with `c`, stopping playback.
- Select individual playable tracks with `x` in Music or Search, then use `A`
  to choose **Replace queue** or **Add to queue** in displayed order. `a` still
  immediately adds a highlighted track; for an album, playlist or provider
  folder it now offers those same two choices. Albums and playlists go to Music
  Assistant by their own URI; folders use only their immediately listed
  available, playable children. Multi-track operations stop on the first
  failure without rolling back earlier changes.

### Local audio and desktop packaging

- Fix false `Local audio · ready` status: a connection or stream announcement
  alone is not ready; ready requires decoded audio accepted by the local output
  path. Connected/buffering can still await audio, while recovering reports
  transient output recovery.
- Accept Music Assistant's cached post-`stream/start` audio burst while local
  output opens. The worker handoff is bounded by 1024 items and 2 MiB encoded
  audio; a real bound violation now fails visibly instead of reconnecting
  indefinitely.
- Show concise `Local audio · <state>` and short safe connection/output reasons,
  optionally followed by the current queue item's file codec, bitrate or compact
  resolution. Raw server, device and timing diagnostics remain hidden.
- Add an MA-TUI application icon to native, Arch and Flatpak packages. The
  Flatpak clears inherited `NO_COLOR` so the Omarchy palette remains visible.

### Interface

- Spell out bottom key hints for playback menus, queue edits, paging, sort,
  filter, transport and controls instead of ambiguous abbreviations.

## 1.0.0 — 2026-09-23

First 1.0 release. The stated scope is complete and stable; the README's Known
limitations still apply.

### Desktop integration

- Register `org.mpris.MediaPlayer2.ma_tui` on the session bus while connected,
  so media keys, `playerctl` and compatible desktop bars can show and control
  the selected player. `mpris = true` is the default; a second instance keeps
  running without MPRIS if the name is already owned.
- Add optional desktop track notifications. `notifications = false` remains the
  default; when enabled, each new playing track replaces the prior notification.
- Add Flatpak permissions to own the MPRIS name and talk to
  `org.freedesktop.Notifications`, without granting full session-bus access.

- Show the version in the interface header and settings title.

### Favourites and library

- Add `f` for the highlighted Music/Search item and `F` for the playing item to
  toggle favourites, with a heart marker in listings. The item menu can also add
  provider items to the library; Music Assistant makes favouriting a library add.
- Add Favorite albums, artists, playlists and radio shelves after Favorite
  tracks. Library and favourite listings update when the server reports media
  item additions, changes or deletions.

### Browsing

- Add Recently played to Home, using up to 50 fully played items from Music
  Assistant's play log.
- Add previous-page `[` alongside `]`, sort cycling with `o`, and server-side
  filtering of the current library listing with Ctrl-F.

### Radio and playlists

- Add **Start radio** to the item menu, replacing the selected queue with a
  dynamic radio playlist seeded from a track, album, artist or playlist.
- Add **Add to playlist…** with editable playlist selection or creation, and
  **Save queue as playlist…** in the controls menu. Playlist additions run in
  the background on Music Assistant.

## 0.9.3 — 2026-09-17

- Recover from local audio output stream failures automatically, with up to
  three delayed retries. Each attempt reopens the configured output and
  reconnects the local speaker, discards stale audio, and preserves the current
  volume, mute and delay. Persistent failures remain visible.
- Keep the stream connected after isolated recovered output underruns, and
  monitor callback progress so a stalled output enters bounded recovery.
- Allow the exact transient ALSA `snd_pcm_avail_delay` I/O error a bounded
  recovery period, requiring fresh callbacks before treating it as recovered.
  Repeated errors cannot extend the deadline; unknown I/O errors remain fatal
  to the current stream.
- Show local output format, callback frames and gaps, underrun counts and
  timing-error recovery counts, backend and pending recovery in diagnostics.
- Add optional `output_buffer_frames` configuration (256–8192 frames per
  channel), retaining the audio backend's default when omitted.
- Keep polling player and queue state every two seconds until the event stream
  connects and authenticates. A socket that never opens no longer leaves the
  interface waiting thirty seconds between updates.
- Report an incomplete **Unplayed podcasts** list when any show's episodes
  cannot be loaded, instead of silently displaying an empty or partial result.
- Refresh **Unplayed podcasts** when listening progress changes, including
  episodes marked played or unplayed in another client.
- Default local startup volume to 50 percent. Explicitly saved volume settings
  are preserved.
- Declare RTKit as an optional Arch dependency and document host audio
  scheduling support for native and Flatpak installations.
- Build the optimized release executable on GitHub Actions and verify its
  source, lockfile and binary identity before packaging. Release build metadata
  records the actual compiler and GitHub run.

## 0.9.2 — 2026-09-17

- Add a screenshot to the README.
- Trim the README's install steps to read the same across releases instead of
  hardcoding a version.
- Drop the stale "(Flatpak Beta)" label from the Flatpak desktop entry's name;
  0.9.1 was already the first release that was not a beta.
- Draw a rule between the player list and the queue instead of leaving blank
  space, matching every other section boundary in the layout.
- Show the actual reason a local audio stream failed instead of always the
  same generic message. `sendspin`'s stream-error text is now read and
  displayed (control-character-stripped, capped at 512 characters); previously
  it was captured but never read, so a real failure and an unknown one looked
  identical. No logger was added: `sendspin`'s own protocol logging can embed
  raw server payload text as low as debug/trace (and in one case even at
  error level), which this module's existing sanitize-only policy exists to
  avoid.

## 0.9.1 — 2026-09-16

- Update rustls to 0.23.45 for RUSTSEC-2026-0285, which 0.9.0 shipped. Rustls
  accepted TLS 1.3 handshake messages sent at the wrong encryption level. The
  handshake transcript stays authenticated, so this could not be used to alter
  or complete a handshake; the effect is that a peer could send messages in
  plaintext that should have been encrypted without the connection being
  refused. Update if you connect to Music Assistant over HTTPS.
- Update uuid to 1.26.1.
- The advisory audit now runs on main, on demand and weekly rather than on every
  pull request, where an advisory published after a branch was opened failed it
  for reasons unrelated to its contents.
- Correct the README, which still described a visualizer with a `v` key, a
  spectrum panel and a full-screen view. None of those exist: the spectrum is
  part of the player. Album art was undocumented.

## 0.9.0 — 2026-09-16

First release under the name **ma-tui**, and the first that is not a beta. It is
pre-1.0: the scope below is complete and exercised, but the limitations at the
end of the README are real and unchanged.

### The interface learns about changes instead of asking

- Music Assistant's `/ws` event stream replaces polling. State changes arrive
  when they happen rather than up to two seconds later, and the playback
  position comes straight from the server's own clock, costing no request at
  all. Polling is kept as a fallback — two seconds with no stream, thirty with
  one — so a socket that dies quietly cannot leave the interface stale. The
  header says which of the two is in use.
- The position on screen runs between updates instead of freezing and jumping.
- The interface redraws only when something changed, rather than twenty times a
  second regardless, and reading the library no longer delays a transport key.

### Podcasts and audiobooks

- Podcast and audiobook libraries, a podcast's episodes, and the shelves the
  server maintains: **Continue listening** and **Recently added**.
- **Unplayed podcasts**, assembled here because the server has no filter for it.
- Episodes and audiobooks show their resume point or that they are finished, and
  can be marked played or unplayed. Marking needs no speaker: it is a library
  edit. Progress set elsewhere — in Audiobookshelf or the web interface —
  appears without a refresh.
- A row says what its item belongs to: the show for an episode, the artists and
  album for a track, the authors for an audiobook.

### The player leads

- The layout is built around the player: what is playing, where, how far in, and
  what it sounds like. Panes are separated by rules rather than boxes, the queue
  is a table with a state column, and the focused pane's heading is filled so it
  is findable at a glance.
- The spectrum is part of the player rather than a mode, drawn in braille for
  four times the vertical resolution of block characters. `spectrum = "blocks"`
  restores the block ramp for a font without braille coverage.
- Album art, drawn as sixel where the terminal draws it and as colour half
  blocks everywhere else. `album_art` selects between them, or turns it off.

### Renamed

- The project is **ma-tui**, displayed as **MA-TUI**. The former name shared a
  binary with an existing Matrix TUI also called `matui`. Every earlier name is
  still read where one exists — the `local-matui` and `matui` configuration
  directories and keyring entries, and the `LOCAL_MATUI_TOKEN` and `MATUI_TOKEN`
  overrides — so an existing installation keeps working without re-entering
  credentials. Nothing is copied, moved or deleted, and a saved `player_id` and
  `player_name` are untouched, so Music Assistant sees the same speaker.

## 0.1.0-beta.2 — 2026-09-08

- Rename the project to **local-matui** to avoid clashing with other projects:
  the command, crate, Arch package, desktop entry and repository are now
  `local-matui`, the Flatpak application ID is `io.github.brdweb.LocalMatui`,
  settings live in `local-matui/config.toml` and the token override is
  `LOCAL_MATUI_TOKEN`. Existing installations keep working without re-entering
  credentials: a pre-rename `matui/config.toml`, keyring entry and `MATUI_TOKEN`
  are still read while no current equivalent exists. Nothing is copied, moved or
  deleted, and Music Assistant sees a new speaker identity only if you create
  one. This release replaces v0.1.0-beta.1, which was withdrawn: it was
  published under the former name only hours earlier and is superseded here.

- Rework the controls and layout: the queue stays beside the music browser, the
  header carries transport state, volume, mute and shuffle/repeat, and the hint
  lines follow the focused pane. **p** is now play/pause with tracks on
  **<**/**>**, **z**/**l** toggle shuffle and cycle repeat, **s** stops, and Esc
  cancels or steps back instead of switching panes.
- Volume keys use the server's `volume_up`/`volume_down` commands instead of
  reading the level first, and seeking resolves the target from the displayed
  position, so neither issues a request per keystroke.
- Group the controls menu under headings and add **/** to filter it.

- Add a spectrum visualizer over Local Matui's own local playback, as a panel or a
  full-screen view, cycled with **v**. Analysis uses only decoded samples this
  process is scheduled to emit; a remote speaker, disabled local audio or muted
  output shows the reason rather than invented motion.

## 0.1.0-beta.1 — 2026-09-08

First private beta for Omarchy/Arch Linux x86-64, targeting Music Assistant 2.10.2.

- Browse library and provider music, open collections, search, and choose play-now,
  play-next or add-to-queue actions for individual items or whole collections.
- Control remote speakers and expose this computer through embedded Sendspin 0.3.7.
- Configure Music Assistant using a password or profile token, with masked input,
  terminal paste support and desktop keyring persistence.
- Follow live Omarchy theme changes and expose playback, volume, grouping, source,
  sleep-timer and queue controls.
- Correct local prebuffer limits and automatically select universal-player wrappers.
- Ship a native Linux archive, Arch package, Flatpak bundle, source archive, build information,
  checksums and bundled third-party notices.

Local and remote playback are confirmed on the development laptop. Prolonged
playback, other hardware/server versions, live codec changes, server restart
during streaming, acoustic latency and multi-room synchronization need further
testing. This beta does not administer Music Assistant users, providers or DSP.
