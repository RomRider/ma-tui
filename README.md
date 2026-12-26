# MA-TUI

**[Music Assistant](https://www.music-assistant.io/) in your terminal.** Browse your
music, run every speaker in the house, or play on the computer you are sitting at.

![The library, a list of tracks, lyrics that follow the song, and the player](docs/images/overview.png)

*This is a fork of [brdweb/ma-tui](https://github.com/brdweb/ma-tui).*

- **All your music in one place:** library, streaming providers, radio, podcasts and audiobooks
- **Every speaker:** volume, groups, sleep timers, and moving the music from one room to another
- **Plays here too:** your computer becomes a Music Assistant speaker, with nothing else to install
- **Lyrics, album art and a spectrum**, right in the terminal
- **Keyboard or mouse**, plus the media keys of your desktop
- **Your colors**, transparent background included

## Install

You need Linux and a [Music Assistant](https://www.music-assistant.io/) server,
2.11 or 2.10.

```sh
curl -fsSL https://raw.githubusercontent.com/RomRider/ma-tui/personal/install.sh | sh
```

This downloads the latest release, checks it and puts it in `~/.local/bin`, with an entry in
the menu of your desktop. It is for x86-64 and ARM64, such as a Raspberry Pi with a
64-bit system, with glibc 2.34 or later: Debian 12, Ubuntu 22.04, Fedora 35 or newer. You can [read the script](install.sh) first.

Or with [Homebrew](https://brew.sh), also on Linux:

```sh
brew install romrider/tap/ma-tui
```

Also install `secret-tool`, which keeps your login in the desktop keyring. It is in
`libsecret-tools` on Debian and Ubuntu, and in `libsecret` on Arch and Fedora.

<details>
<summary>Install it by hand</summary>

Download the `.tar.gz` archive for your machine (`x86_64`, or `aarch64` for ARM64) and `SHA256SUMS` from the
[latest release](https://github.com/RomRider/ma-tui/releases/latest). Then, in the
download folder:

```sh
sha256sum --ignore-missing -c SHA256SUMS
tar xf ma-tui-*-linux-*.tar.gz
cd ma-tui-*-linux-*/
install -Dm755 ma-tui ~/.local/bin/ma-tui
install -Dm644 ma-tui.desktop ~/.local/share/applications/ma-tui.desktop
install -Dm644 ma-tui.svg ~/.local/share/icons/hicolor/scalable/apps/ma-tui.svg
```

</details>

If `ma-tui` is not found afterwards, add `~/.local/bin` to your `PATH`. On another
system, [build it from source](#build-from-source).

### Updates

MA-TUI names a new version at the top right of the search box. Click it to read what has
changed. To install it:

```sh
ma-tui update         # with Homebrew: brew upgrade ma-tui
```

If your version does not know that command yet, run the install command above again. To find
out about new versions, MA-TUI asks GitHub once a day; it sends nothing about you or your
music. Turn that off with **Check for updates** in the settings.

## Get started

```sh
ma-tui          # the first start asks for your server and login
ma-tui --demo   # look around first, without a server
```

1. Enter the address of your Music Assistant server, such as
   `http://192.168.1.10:8095`. Use its own address, not that of a Home Assistant dashboard.
2. Log in with your Music Assistant username and password. If you log in through Home
   Assistant, create a token in your Music Assistant profile and paste that instead.
3. Choose whether this computer is a speaker. It is by default.
4. Select **Test connection and save**.

Then press **d**, choose a speaker with **Enter**, and press **b** for the library or
**/** to search. **?** lists every key at any time. You can change the keys in
the settings.

## What it does

### Find something to play

Press **/** to search everything at once. The results come sorted into tracks, albums,
artists, playlists, radio, audiobooks and podcasts. In any list, **t** filters and
**o** changes the order of a library list.

![Search results in panels for tracks, artists, albums, playlists, radio, audiobooks and podcasts](docs/images/search.png)

The colored letters say where the music comes from, such as `SP` for Spotify or `QO`
for Qobuz. A `+` means that you have it from more than one source.

### Play it your way

**Enter** on a track asks what to do with it: play it now or next, add it to the queue,
start a radio from it, or put it in a playlist. If you would rather have **Enter** just
play, change that in the settings.

![The menu of a track, next to the now playing panel](docs/images/item-menu.png)

### Keep an eye on the queue

**F4** opens the queue, where you can jump to a track, move it or remove it. **v** shows
the now playing panel with a large cover and what comes next, and **L** puts the lyrics
there.

![The queue, with the cover and the next tracks beside it](docs/images/queue.png)

The player also tells you the quality of the file, and whether it reaches the speaker
untouched.

### Run the whole house

Select a speaker and press **M** for everything it can do: volume, grouping, moving the
music to another room, sleep timers, sound modes, chapters, saving the queue as a
playlist and more.

![The menu of controls, with entries to move the music and to group speakers](docs/images/controls.png)

### Listen on this computer

Your computer shows up as a speaker in Music Assistant, so other apps can play to it as
well. While it plays, the player shows a live spectrum.

![Music playing on the laptop, with the spectrum in the player](docs/images/spectrum.png)

### Follow podcasts and audiobooks

Pick up where you stopped under **Continue listening**, or see what is new under
**Unplayed podcasts**. Press **i** for the show notes, **(** and **)** to move between
chapters and, where there is one, **t** in the show notes for the transcript.

![The show notes of a podcast episode, with the current chapter in the player](docs/images/podcast.png)

### Make it yours

**F2** opens the settings while the music plays on.

![The settings](docs/images/settings.png)

For your own colors, create `~/.config/ma-tui/colors.toml`. Changes show at once:

```toml
background = "#eff1f5"        # or "default" for the terminal's own, transparency and all
foreground = "#4c4f69"
accent = "#8839ef"
light_foreground = "#8c8fa1"  # dim text and borders
selection = "#ccd0da"         # selected row
```

![The same screen in a light theme](docs/images/light-theme.png)

On Omarchy, MA-TUI follows the theme of your desktop when there is no such file.

## The keys to know

| Key | What it does |
| --- | --- |
| **Space** | Play or pause |
| **<** **>** | Previous or next track |
| **Left** **Right** | Back or forward 10 seconds |
| **+** **-** **m** | Volume and mute |
| **/** | Search |
| **b** **F4** **d** | Library, queue, speakers |
| **Enter** **P** | Open or play, menu of the item |
| **f** **F** | Favorite the selected item, or what is playing |
| **v** **L** | Now playing panel, lyrics |
| **M** | All controls of the speaker |
| **Esc** | Back |
| **F2** **?** **q** | Settings, all keys, quit |

With the mouse, click to select and double-click to play. Right-click for a menu, use the
wheel to scroll, click the progress bar to seek, or turn the wheel over the player for the
volume. Hold **Shift** to select text.

The [user guide](docs/guide.md) has every key and setting.

## If something is wrong

- **The cover looks blocky.** Sharp covers need a terminal with kitty graphics, such as
  kitty or Ghostty, or with sixel, such as foot, and usually do not work inside tmux or
  Zellij. `ma-tui --check-art` says what yours can do.
- **No sound on this computer.** Look at **Audio output** in the settings, then at
  [local audio troubleshooting](docs/audio-troubleshooting.md). With PipeWire, you may
  need the `pipewire-alsa` package. Over SSH, the sound stays on the remote computer.
- **There is no spectrum.** It only shows for music that plays on this computer.
- **The login is not saved.** Install `secret-tool` and unlock your keyring.
- **The now playing panel does not open.** It needs a window at least 90 columns wide.
  MA-TUI itself needs 50×16, and 110×30 or more is comfortable.

Still stuck? [Open an issue](https://github.com/RomRider/ma-tui/issues) with your versions
of MA-TUI and Music Assistant, your distribution and the steps that lead to the problem.
Leave out passwords, tokens and private addresses.

## Build from source

You need stable Rust, a C compiler, pkg-config and the ALSA headers:

```sh
sudo apt install build-essential pkg-config libasound2-dev   # Debian, Ubuntu
sudo pacman -S base-devel pkgconf alsa-lib                   # Arch
```

```sh
git clone https://github.com/RomRider/ma-tui.git
cd ma-tui
cargo build --release --locked
install -Dm755 target/release/ma-tui ~/.local/bin/ma-tui
install -Dm644 packaging/ma-tui.desktop ~/.local/share/applications/ma-tui.desktop
install -Dm644 packaging/ma-tui.svg ~/.local/share/icons/hicolor/scalable/apps/ma-tui.svg
```

Pull requests are welcome. The checks to run first are in [AGENTS.md](AGENTS.md), and
[CHANGELOG.md](CHANGELOG.md) says what is new.

## License

[MIT](LICENSE). The libraries it uses keep their own licenses, and each release includes them.

<sub>The music in the screenshots is made up.</sub>
