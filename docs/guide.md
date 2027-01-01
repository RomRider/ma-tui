# User guide

Every key, setting and detail. For a first look, start with the [README](../README.md).

- [Command line](#command-line)
- [Keys](#keys)
- [Mouse](#mouse)
- [Playing and queueing](#playing-and-queueing)
- [Searching and browsing](#searching-and-browsing)
- [Speaker controls](#speaker-controls)
- [What the player shows](#what-the-player-shows)
- [This computer as a speaker](#this-computer-as-a-speaker)
- [Desktop integration](#desktop-integration)
- [Settings file](#settings-file)
- [Colors](#colors)
- [Limitations](#limitations)

## Command line

| Option | What it does |
| --- | --- |
| `--setup` | Open the connection and speaker settings |
| `--demo` | Offline preview; never connects or opens audio |
| `--local` / `--remote-only` | Be a speaker, or not, whatever the settings say |
| `--list-devices` | List the audio outputs |
| `--check-art` | Show what the terminal can do with album art |
| `--config PATH` | Use another settings file |
| `--init` | Create a settings file; never overwrites one |

Run MA-TUI as your normal desktop user, not with `sudo`.

`ma-tui update` installs the latest release in place of the copy it is run from, and
`ma-tui update --check` only says whether there is one. The download is checked, and the
old program stays if the new one does not start on your system. A copy from a package
manager is updated with that.

The install script takes two settings: `MA_TUI_BIN_DIR` for another folder than
`~/.local/bin`, and `MA_TUI_VERSION` for a certain version, such as `2.0.0`:

```sh
curl -fsSL https://raw.githubusercontent.com/RomRider/ma-tui/personal/install.sh | MA_TUI_VERSION=2.0.0 sh
```

## Keys

**?** lists the keys in the app, and **/** filters that list.

To change the keys, open the settings (**F2**) and go to the **Shortcuts** tab with
Ctrl-Left/Right or a click. Left and Right pick one of a shortcut's keys: **Enter**
changes that key, or adds one on the **+** after the last, and **Delete** removes it.
**a** adds a key from anywhere in the row and **r** resets the shortcut. A key that
another shortcut has is only taken from it after asking. The arrows, Enter, Esc, Tab, Page Up/Down, Home,
End and Ctrl-C always do the same, and so do the keys that only exist in a menu or the
details. The list under **?** and the hints name the keys you chose. The config file
holds only what you changed:

```toml
[keys]
quit = ["Q", "Ctrl-Q"]
next = ["Ctrl-Right"]
stop = []
```

These are the keys MA-TUI comes with:

| Key | Action |
| --- | --- |
| Tab / Shift-Tab | Cycle players, queue, music and search panes, the library and the panels of the search results |
| Up/Down or j/k | Move highlighted row |
| Enter in players | Select a player without starting playback |
| Space or p | Play/pause selected player's MA queue |
| < / > | Previous / next queue item (n also moves to the next) |
| s / m | Stop / mute selected player |
| z / l | Toggle shuffle / cycle repeat off→all→one |
| + / - | Volume up/down (the server chooses the step) |
| Left / Right | Seek backward/forward 10 seconds |
| ( / ) | Previous / next chapter of the playing audiobook or episode; ( restarts the current chapter after its first few seconds |
| / | Search, starting from the last one; Enter submits, Ctrl-U clears the text, Esc cancels |
| b / F3 | Open music browser |
| Enter in music/search | Open a collection/folder, or open a playable item's menu (see `track_action`) |
| P in music/search | Open the full playback menu for the highlighted item |
| H in an album or playlist | Replace the queue with it, starting at the highlighted track |
| Delete in an editable playlist | Remove the highlighted track from the playlist, after asking |
| J / K in an editable playlist | Move the highlighted track down / up (Music Assistant 2.11) |
| f in music/search | Toggle favourite on the highlighted item |
| i in music/search | Details of a podcast, episode or audiobook: show notes, date, people, links; Esc closes |
| t in details | Read the episode's transcript, when the server has one (Music Assistant 2.11); t again returns to the details |
| End in a transcript | While that episode plays, follow playback again after scrolling by hand |
| L | Lyrics of the playing track. They take the place of what comes next in the now playing panel, follow the music and change with the track; the wheel scrolls them, a click follows again and a double-click on a timed line plays from there. In a window too narrow for the panel and from the item menu they open over the browser, where End follows again. With `player_lyrics = true` (**Lyrics in player** in the settings) the player shows the line being sung and the next one while the panel does not; that looks up the lyrics of every track that plays. Lines are marked 0.3 seconds before their time, or as `lyrics_lead_ms` (**Lyrics timing**) says |
| F | Toggle favourite on the now-playing item |
| x in music/search | Select or deselect an available, playable track |
| A in music/search | Choose Replace queue or Add to queue for selected tracks in displayed order |
| a in music/search | Add a playable single item immediately; choose replace/add for an album, playlist or folder |
| N in music/search | Play the highlighted item next |
| Backspace in music | Go back, restoring the previous selection |
| [ / ] in music | Previous / next page of a library list or a podcast (100 items per page) |
| o in music | Cycle the library sort |
| t / Ctrl-F | Filter a library listing on the server; Enter applies, Esc cancels. Also narrow an open page, the queue or the search results as you type; Enter keeps the filter, Esc clears it. Some terminals keep Ctrl-F to themselves |
| F4 | Focus the queue pane |
| d | Focus the players pane, which lists this computer first, then the others by name, unavailable ones last; Esc returns |
| v | Show or hide the now playing panel: a large cover, the track and what comes next. It needs 90 columns; a click on the cover does the same, and `now_playing = true` starts with it |
| Esc | Leave search, go back in the browser, or close a menu |
| Enter in queue | Play highlighted existing queue item |
| P in queue | Open the item's menu: play, move, remove, radio, library and lyrics |
| Delete in queue | Remove highlighted item |
| c in queue | Clear the active queue and stop playback, after asking |
| Shift-J / Shift-K in queue | Move item down/up |
| ? / F1 | List the keys; **/** filters them |
| M | Open the menu of playback/player controls |
| F2 | Settings; playback goes on |
| r | Reload the music listing, or refresh player/queue state |
| q / Ctrl-C | Quit and restore terminal; with `confirm_quit = true`, **q** asks first: Left and Right choose the answer and Enter gives it, or **y** quits and **n** or Esc stays |

## Mouse

A click selects a row, and a click on the selected row does what **Enter** does. Tracks
and anything else that plays need a double-click; in the sidebar one click is enough. A
right-click opens the menu of an item, in the queue too.

The wheel moves through the list under the pointer, and changes the volume over the
player. Click the progress bar to seek, the title to pause or resume, and the cover to
show or hide the now playing panel. When there is a newer version, the search box names it;
click that to open its release page, or to see the address when you are connected over SSH. **‹ Back** in a title goes back, and the **Queue**
box shows or hides the queue. A list with more than one page has **‹** and **›**
beside its number at the bottom right; without the mouse their keys are there instead.

Hold **Shift** to select text, or set `mouse = false`.

## Playing and queueing

**Enter** on a track opens its menu, which names the speaker it will play on. **Play from
here** in an album or playlist plays the rest of it too. **Start radio** replaces the
queue with similar music. The playing item has the same entries under **M**, or with a
right-click on the player. Browsing never starts playback.

`track_action` changes what **Enter** and a double-click do; **P** and a right-click
always open the menu.

**Several tracks:** press **x** on each track in a list or in the search results, then
**A** to replace the queue with them or add them, in the order shown. Albums, playlists
and folders cannot be selected.

**Straight to the queue:** **a** adds a single item at once. On an album, playlist or
provider folder it asks whether to replace the queue or add to it. A folder adds the
items directly in it, not those in its subfolders.

If adding several items fails halfway, those already added stay in the queue.
Additions to a playlist finish in the background on the server.

## Searching and browsing

The library starts with **Continue listening**, **Unplayed podcasts**, **Recently added**
and **Recently played**, followed by your library, your favorites and the music
providers, where you can browse beyond your own library.

A search finds up to 50 results of each kind. Where the panels do not all fit, one is
shown at a time and **Tab** leads to the next. An artist opens their albums and top
tracks. With Music Assistant 2.11, an artist of your library also has **Appears on**, the
albums of others that a track of theirs in your library is on.

## Speaker controls

**M** opens all controls of the selected speaker, under headings; **/** filters them.
What is there depends on the speaker: transport, sources, mute, power, volume of the
speaker or its group, grouping, sound modes, shuffle, repeat, autoplay, crossfade,
moving the music to another speaker, playback speed, **Save queue as playlist…** and more.

**Sleep timers** run for a number of minutes. With Music Assistant 2.11 they can also stop
at the end of the track, episode, book or chapter. The player shows the time left.

**Bookmarks** are there with Music Assistant 2.11 while an audiobook or podcast episode
plays: add one at the current position, go to one or remove one. The book or podcast has
to be in your library, unless its provider keeps bookmarks itself.

## What the player shows

**Source and quality.** The border names where the music comes from and the quality of the
file. If the speaker is sent another format, that follows, then **bit-perfect** or what
was done to the sound: **levelled** (volume normalization), **DSP**, **crossfade** or the
playback speed. The speaker itself may still convert it.

**Album art.** `auto` asks the terminal whether it draws kitty graphics or sixel, and
otherwise uses colored blocks. Set `album_art` if it gets that wrong.

**Spectrum.** It shows the sound that MA-TUI itself plays, so there is none for other
speakers, and it needs a wide window. If your font has no braille characters, set
`spectrum = "blocks"`.

## This computer as a speaker

With **Use as a speaker** on, this computer appears in Music Assistant under its **Speaker
name**. That starts no music by itself, but Music Assistant and other apps can play to it.
Quitting MA-TUI stops the sound. If you start MA-TUI twice, the second one is a remote
control, and becomes the speaker when the first one quits.

An audio output that you chose and that is missing is an error; MA-TUI does not switch to
another one. When the sound fails, it tries to recover up to three times. If that does not
help, press **F2**, then **Esc**, to restart the speaker.

The player says so when something is wrong, with the reason if it is known:

| State | Meaning |
| --- | --- |
| `recovering` | The audio output had a problem and is being restored |
| `reconnecting` | The connection to Music Assistant was lost and is being tried again |
| `failed` | It gave up; restart the speaker as above |

More help is in [local audio troubleshooting](audio-troubleshooting.md).

## Desktop integration

Media keys, `playerctl` and bars such as Waybar can show and control what plays on the
selected speaker, through MPRIS (`org.mpris.MediaPlayer2.ma_tui`). With several copies of
MA-TUI running, the one that is this computer's speaker has these controls, or else the
one started first. Set `mpris = false` to turn this off, and `notifications = true` for a
notification with each new track, which needs `mpris` on.

## Settings file

**F2** changes nearly everything. The settings are kept in `~/.config/ma-tui/config.toml`,
or below `$XDG_CONFIG_HOME` if that is set.

| Setting | Default | Meaning |
| --- | --- | --- |
| `server` | `"http://localhost:8095"` | Address of Music Assistant; prefer HTTPS outside a network you trust |
| `player_name` | `"MA-TUI"` | Name of this computer as a speaker |
| `player_id` | made for you | Identity of this speaker; keep it, or Music Assistant sees a new one |
| `local_playback` | `false`, on in a new setup | Use this computer as a speaker |
| `device_id` | system default | Audio output, from `--list-devices` |
| `volume` | `50` | Volume at the start |
| `remember_volume` | `false` | Start with the last volume instead |
| `stream_format` | `"pcm16"` | What to ask the server for: `pcm16`, `pcm24`, `flac` or the lossy `opus`; a quality set in Music Assistant wins |
| `output_buffer_frames` | from the system | 256 to 8192; larger can help against dropouts and adds delay |
| `track_action` | `"menu"` | What **Enter** does with a track: `menu`, `play`, `play_from_here`, `play_next` or `add_to_queue` |
| `album_art` | `"auto"` | `auto`, `kitty`, `sixel`, `blocks` or `off` |
| `spectrum` | `"braille"` | `braille`, `blocks` or `off` |
| `source` | `"code"` | Where music comes from: two letters (`code`), the name (`column`) or `off` |
| `now_playing` | `false` | Start with the now playing panel open |
| `player` | `"small"` | `small`: a few lines at the bottom. `big`: up to a third of the screen at the top, below the search, with a larger cover, the spectrum below the title and several lines of lyrics; from 24 lines |
| `player_lyrics` | `false` | Show the line being sung in the player, or several in a big one |
| `lyrics_lead_ms` | `300` | How much before its time a line is marked, in milliseconds |
| `key_hints` | `true` | Name the keys at the bottom |
| `library_hidden` | `[]` | Entries to leave out of the library, such as `["audiobooks", "favorite_radio"]` |
| `mouse` | `true` | Use the mouse |
| `confirm_quit` | `false` | Ask before **q** quits |
| `update_check` | `true` | Ask GitHub once a day whether there is a newer version |
| `mpris` | `true` | Media keys and desktop bars |
| `notifications` | `false` | A notification for each new track; needs `mpris` |

**Your login** is not in this file. Your password is never saved; the token that Music
Assistant gives in return is kept in the desktop keyring. To use another token for one
run, set `MA_TUI_TOKEN`.

## Colors

`~/.config/ma-tui/colors.toml` sets the colors:

```toml
background = "#1a1b26"
foreground = "#c0caf5"
accent = "#7aa2f7"
light_foreground = "#565f89" # dim text and borders
selection = "#292e42"        # selected row
```

Any of them can be `"default"`, `"transparent"`, `"none"` or `""` for the terminal's own
color, so `background = "default"` lets a transparent terminal show through. Tools such as
matugen can write the file, and changes show at once.

Without this file, MA-TUI follows the theme of Omarchy, if you use that. `NO_COLOR` turns
colors off.

## Limitations

- MA-TUI does not manage users, providers, DSP or the server itself.
- Only an audiobook can be started at a chapter, with **Chapters…** in its menu. In a
  podcast episode, use **(** and **)** once it plays.
- Muting and delay changes are forgotten when MA-TUI quits, and so is the volume unless
  `remember_volume` is on.
- Very large queues and many podcast subscriptions take longer to load.
- Not every audio device, provider and multi-room setup has been tested.
