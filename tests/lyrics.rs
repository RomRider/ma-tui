//! Reading a track's lyrics and following the timed ones.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ma_tui::{
    controller::{Request, Update},
    lyrics::as_transcript,
    music::Media,
    presentation::{apply, not_sent},
    transcript::{current, timed_cues, Transcript, LIMIT, MAX_CUES},
    ui::{Action, App, Focus, PlayerView},
};
use serde_json::{json, Value};

const URI: &str = "library://track/7";

fn key(app: &mut App, code: KeyCode) -> Action {
    app.key(KeyEvent::new(code, KeyModifiers::NONE))
}

/// `(start, text)` of each timed line.
fn lines(answer: Value) -> Vec<(f64, String)> {
    timed_cues(&as_transcript(&answer))
        .0
        .into_iter()
        .map(|cue| (cue.start, cue.text))
        .collect()
}

fn line(start: f64, text: &str) -> (f64, String) {
    (start, text.into())
}

#[test]
fn lrc_is_read_in_time_order_without_its_tags_and_word_marks() {
    let lrc = "\u{feff}[ar:Someone]\r\n[length: 03:10]\r\n\
               [00:20.5]<00:20.50>Second <00:21.00>line\r\n\
               [00:10.25] First line\r\n\
               [00:30:75][01:05]Chorus\r\n\
               [100:00.123]Late\r\n";
    assert_eq!(
        lines(json!([null, lrc])),
        [
            line(10.25, "First line"),
            line(20.5, "Second line"),
            line(30.75, "Chorus"),
            line(65.0, "Chorus"),
            line(6000.123, "Late"),
        ]
    );
}

#[test]
fn malformed_timestamps_never_break_the_view() {
    let lrc = "[00:05.00]One\n[00:99.00]two\n[xx:10]three\n[:]\n[\n]\n[1:2:3:4]four\n\
               [-1:00]five\n[00:10.00]<b>Six</b> <3 \u{1b}[2J\n[4294967296:00]\n[00:5é]seven";
    let read = lines(json!([null, lrc]));
    assert_eq!(read.len(), 2, "{read:?}");
    assert_eq!(read[0].0, 5.0);
    assert!(
        read[0].1.starts_with("One [00:99.00]two [xx:10]three"),
        "a line without a usable time continues the one before it: {read:?}"
    );
    assert!(read[1].1.starts_with("Six"), "{read:?}");
    assert!(!read[1].1.contains('\u{1b}'));
}

#[test]
fn a_timestamp_without_words_ends_the_line_before_it() {
    let answer = as_transcript(&json!([
        null,
        "[00:10.00]Verse\n[00:20.00]\n[00:40.00]After the break\n[00:50.00]Last"
    ]));
    let (cues, cut) = timed_cues(&answer);
    assert!(!cut);
    assert_eq!(cues.len(), 3);
    assert_eq!(current(&cues, 5.0), None);
    assert_eq!(current(&cues, 19.9), Some(0));
    assert_eq!(current(&cues, 20.0), None, "nothing is sung in the break");
    assert_eq!(current(&cues, 41.0), Some(1));
    assert_eq!(current(&cues, 500.0), Some(2));
}

#[test]
fn plain_timed_both_and_none_are_told_apart() {
    let body = |answer: Value| match Transcript::parse(&as_transcript(&answer)) {
        Transcript::Text { body, .. } => Some(body),
        Transcript::Missing => None,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        body(json!(["Plain\nwords", null])).as_deref(),
        Some("Plain\nwords")
    );
    assert_eq!(
        body(json!([null, "[00:01.00]A\n[00:02.00]B"])).as_deref(),
        Some("A\nB")
    );
    assert_eq!(
        body(json!(["Plain", "[00:01.00]Timed"])).as_deref(),
        Some("Plain")
    );
    for none in [
        json!([null, null]),
        json!(["", ""]),
        json!(null),
        json!({"a":1}),
    ] {
        assert_eq!(body(none), None);
    }
    // LRC in the tag for plain lyrics, as 2.10 passes it on.
    let misplaced = json!(["[ti:Song]\n[00:01.00]A\n[00:02.00]B", null]);
    assert_eq!(body(misplaced.clone()).as_deref(), Some("A\nB"));
    assert_eq!(lines(misplaced), [line(1.0, "A"), line(2.0, "B")]);
    // Plain lyrics that only mention a time stay whole.
    let mention = "One\nTwo\n[02:30] guitar solo\nThree";
    assert_eq!(body(json!([mention, null])).as_deref(), Some(mention));
    assert_eq!(lines(json!([mention, null])), []);
}

#[test]
fn hostile_lyrics_stay_within_the_transcript_limits() {
    // One long line repeated at many times would otherwise multiply.
    let stamps: String = (0..60)
        .map(|n| format!("[{n:02}:00]"))
        .collect::<String>()
        .repeat(50);
    let answer = as_transcript(&json!([null, format!("{stamps}{}", "x".repeat(LIMIT))]));
    assert!(answer[1].as_array().unwrap().len() <= 2);
    let (cues, cut) = timed_cues(&answer);
    assert!(cut);
    assert!(cues.iter().map(|cue| cue.text.len()).sum::<usize>() <= LIMIT);

    let many = "[00:01.00]a\n".repeat(MAX_CUES + 5000);
    let (cues, cut) = timed_cues(&as_transcript(&json!([null, many])));
    assert!(cut);
    assert_eq!(cues.len(), MAX_CUES);
    // Unclosed marks must not make the reader search the rest every time.
    let started = std::time::Instant::now();
    as_transcript(&json!([null, format!("[00:01.00]{}", "<".repeat(400_000))]));
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

fn playing(uri: &str, kind: &str, elapsed: f64) -> App {
    App {
        connected: true,
        selected_id: Some("p".into()),
        players: vec![PlayerView {
            id: "p".into(),
            name: "Speaker".into(),
            available: true,
            ..Default::default()
        }],
        queue_details: json!({"current_item":{"media_item":{
            "uri":uri,"media_type":kind,"name":"Fixture\u{1b}[2J song"}}}),
        elapsed,
        ..Default::default()
    }
}

fn answer(app: &mut App, uri: &str, result: Result<Value, String>) {
    let uri = uri.into();
    apply(app, Update::Transcript { uri, result });
}

fn song() -> Value {
    as_transcript(&json!([
        null,
        (0..100)
            .map(|n| format!("[{:02}:{:02}.00]Line {n}.\n", n / 12, n % 12 * 5))
            .collect::<String>()
    ]))
}

fn screen(app: &mut App) -> String {
    drawn(app, 110)
}

/// Without room for the panel.
fn narrow(app: &mut App) -> String {
    drawn(app, 85)
}

fn drawn(app: &mut App, width: u16) -> String {
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, 30)).unwrap();
    terminal.draw(|frame| ma_tui::ui::draw(frame, app)).unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(width as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_playing_tracks_lyrics_follow_it_until_read_by_hand() {
    let mut app = playing(URI, "track", 250.0);
    app.panel_fits = false;
    let Action::LoadLyrics { uri, title } = key(&mut app, KeyCode::Char('L')) else {
        panic!("a request");
    };
    assert_eq!(uri, URI);
    assert!(!title.contains('\u{1b}'));
    assert!(narrow(&mut app).contains("Loading lyrics…"));
    answer(&mut app, URI, Ok(song()));
    let shown = narrow(&mut app);
    assert!(shown.contains("LYRICS · LIVE"), "{shown}");
    assert!(shown.contains("▶ Line 50."), "{shown}");
    assert!(!shown.contains("DETAILS"), "{shown}");
    assert!(!shown.contains("Now speaking"), "{shown}");
    app.elapsed = 300.0;
    assert!(narrow(&mut app).contains("▶ Line 60."));

    key(&mut app, KeyCode::Home);
    let shown = narrow(&mut app);
    assert!(shown.contains("Line 0.") && !shown.contains("▶ Line 60."));
    key(&mut app, KeyCode::End);
    assert!(narrow(&mut app).contains("▶ Line 60."));
    // There are no details behind the lyrics to switch to.
    assert_eq!(key(&mut app, KeyCode::Char('t')), Action::None);
    assert!(narrow(&mut app).contains("LYRICS · LIVE"));

    // Another track starts: this one's lyrics stay, no longer followed, and
    // the same key moves on.
    app.queue_details["current_item"]["media_item"]["uri"] = json!("library://track/8");
    let shown = narrow(&mut app);
    assert!(
        shown.contains("LYRICS") && !shown.contains("LIVE"),
        "{shown}"
    );
    assert!(shown.contains("L lyrics of the playing track"), "{shown}");
    assert!(matches!(
        key(&mut app, KeyCode::Char('L')),
        Action::LoadLyrics { uri, .. } if uri == "library://track/8"
    ));
    // A late answer for the earlier track is not shown for this one.
    answer(&mut app, URI, Ok(song()));
    assert!(narrow(&mut app).contains("Loading lyrics…"));
    key(&mut app, KeyCode::Esc);
    assert!(app.details.is_none());
}

#[test]
fn no_lyrics_a_failure_and_a_full_queue_of_commands_each_say_so() {
    let mut app = playing(URI, "track", 0.0);
    app.panel_fits = false;
    let action = key(&mut app, KeyCode::Char('L'));
    answer(&mut app, URI, Ok(as_transcript(&json!([null, null]))));
    assert!(narrow(&mut app).contains("No lyrics were found for this track"));
    answer(&mut app, URI, Err("Music Assistant HTTP 500".into()));
    assert!(narrow(&mut app).contains("Could not load the lyrics: Music Assistant HTTP 500"));
    not_sent(&mut app, &action);
    assert!(narrow(&mut app).contains("Busy: close and try again"));
}

#[test]
fn only_a_track_has_lyrics() {
    for (uri, kind) in [
        ("", ""),
        ("library://radio/1", "radio"),
        ("a://podcast_episode/1", "podcast_episode"),
    ] {
        let mut app = playing(uri, kind, 0.0);
        app.panel_fits = false;
        assert_eq!(key(&mut app, KeyCode::Char('L')), Action::None, "{kind}");
        assert!(app.details.is_none());
        assert!(app.status.to_lowercase().contains("track"));
    }
}

#[test]
fn a_tracks_menu_opens_its_lyrics_without_a_speaker() {
    let mut app = App {
        connected: true,
        focus: Focus::Music,
        ..Default::default()
    };
    let media = |kind: &str| {
        Media::parse(
            &json!({"name":"Song","uri":format!("library://{kind}/7"),"media_type":kind}),
            "",
        )
    };
    ma_tui::music::choose(&mut app, &media("album"));
    let labels = |app: &App| -> Vec<String> {
        let menu = app.menu.as_ref().unwrap();
        menu.entries.iter().map(|e| e.label.clone()).collect()
    };
    assert!(!labels(&app).contains(&"Lyrics".to_owned()));
    ma_tui::music::choose(&mut app, &media("track"));
    let index = labels(&app).iter().position(|l| l == "Lyrics").unwrap();
    app.menu.as_mut().unwrap().cursor = index;
    let action = key(&mut app, KeyCode::Enter);
    assert!(!action.needs_player());
    assert_eq!(
        action,
        Action::LoadLyrics {
            uri: URI.into(),
            title: "Song".into()
        }
    );
    assert!(app.details.as_ref().is_some_and(|d| d.lyrics));
}

#[tokio::test]
async fn the_whole_track_is_sent_and_only_when_asked() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let track = json!({"uri":URI,"item_id":"7","provider":"library","name":"Song",
                       "media_type":"track","metadata":{"description":null},
                       "provider_mappings":[
                           {"item_id":"gone","provider_instance":"plex--a","available":false},
                           {"item_id":"abc","provider_instance":"spotify--b","available":true}]});
    let (asked, mut commands) = tokio::sync::mpsc::unbounded_channel();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let full = track.clone();
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            let request: Value = loop {
                let mut chunk = [0; 4096];
                let read = socket.read(&mut chunk).await.unwrap_or(0);
                assert!(read > 0);
                bytes.extend_from_slice(&chunk[..read]);
                let text = String::from_utf8_lossy(&bytes).into_owned();
                if let Some(request) = text
                    .split_once("\r\n\r\n")
                    .and_then(|(_, body)| serde_json::from_str(body).ok())
                {
                    break request;
                }
            };
            let command = request["command"].as_str().unwrap().to_owned();
            let body = match command.as_str() {
                "music/item_by_uri" => full.clone(),
                // What it stored for the library track, and then finds online.
                "metadata/get_track_lyrics"
                    if request["args"]["track"]["provider"] == "library" =>
                {
                    json!([null, null])
                }
                "metadata/get_track_lyrics" => json!([null, "[00:01.00]Sung"]),
                "players/all" => json!([]),
                other => panic!("unexpected command: {other}"),
            }
            .to_string();
            if command != "players/all" {
                asked.send((command, request["args"].clone())).unwrap();
            }
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = socket.write_all((head + &body).as_bytes()).await;
        }
    });
    let api = ma_tui::api::ApiClient::new(&format!("http://{address}"), "fixture-token").unwrap();
    let mut controller = ma_tui::controller::Controller::start(api, None, None);
    controller
        .requests
        .send(Request::new(
            None,
            Action::LoadLyrics {
                uri: URI.into(),
                title: "Song".into(),
            },
        ))
        .await
        .unwrap();
    let (uri, result) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            if let Some(Update::Transcript { uri, result }) = controller.updates.recv().await {
                return (uri, result);
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(uri, URI);
    assert_eq!(result.unwrap()[1][0]["text"], "Sung");
    assert_eq!(
        commands.recv().await.unwrap(),
        ("music/item_by_uri".into(), json!({"uri": URI}))
    );
    assert_eq!(
        commands.recv().await.unwrap(),
        ("metadata/get_track_lyrics".into(), json!({"track": track}))
    );
    let mut copy = track.clone();
    copy["item_id"] = json!("abc");
    copy["provider"] = json!("spotify--b");
    copy.as_object_mut().unwrap().remove("uri");
    assert_eq!(
        commands.recv().await.unwrap(),
        ("metadata/get_track_lyrics".into(), json!({"track": copy}))
    );
    assert!(commands.try_recv().is_err());
    controller.shutdown().await;
}

#[test]
fn beside_the_table_they_follow_every_track_by_themselves() {
    use ma_tui::{lyrics, mouse};
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let mut app = playing(URI, "track", 250.0);
    app.key_hints = false;
    app.focus = Focus::Music;
    let shown = screen(&mut app);
    assert!(!shown.contains("Now playing"), "{shown}");
    // Nothing is read before anyone wants it.
    assert_eq!(lyrics::next(&mut app, now), None);

    // The panel comes with the lyrics, and nothing covers the browser.
    assert_eq!(key(&mut app, KeyCode::Char('L')), Action::None);
    let read = lyrics::next(&mut app, now).expect("a request");
    assert_eq!(read, Action::FollowLyrics { uri: URI.into() });
    assert_eq!(lyrics::next(&mut app, now), None);
    assert!(app.details.is_none() && app.now_playing);
    assert!(screen(&mut app).contains("Looking for lyrics…"));
    answer(&mut app, URI, Ok(song()));
    assert!(screen(&mut app).contains("Line 50."));
    assert_eq!(lyrics::line(&app), Some(50));
    app.elapsed = 300.0;
    let shown = screen(&mut app);
    assert!(
        shown.contains("Line 60.") && !shown.contains("Line 50."),
        "{shown}"
    );

    // The wheel reads on by hand, and a click goes back to the music.
    let at = |app: &mut App, text: &str, kind| {
        let shown = screen(app);
        let (row, line) = shown
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains(text))
            .unwrap_or_else(|| panic!("{text}\n{shown}"));
        let column = line[..line.find(text).unwrap()].chars().count() as u16;
        let event = crossterm::event::MouseEvent {
            kind,
            column,
            row: row as u16,
            modifiers: KeyModifiers::NONE,
        };
        assert_eq!(mouse::event(app, event), Some(Action::None));
    };
    use crossterm::event::{MouseButton, MouseEventKind};
    for _ in 0..100 {
        at(&mut app, "Lyrics ", MouseEventKind::ScrollUp);
    }
    let shown = screen(&mut app);
    assert!(
        shown.contains("Line 0.") && !shown.contains("Line 60."),
        "{shown}"
    );
    at(
        &mut app,
        "click to follow",
        MouseEventKind::Down(MouseButton::Left),
    );
    assert!(screen(&mut app).contains("Line 60."));

    // A double-click plays from the line. The first click moves nothing yet.
    let twice = |app: &mut App, text: &str| {
        let shown = screen(app);
        let mut lines = shown.lines().enumerate();
        let (row, line) = lines.find(|(_, line)| line.contains(text)).unwrap();
        let column = line[..line.find(text).unwrap()].chars().count() as u16;
        let event = crossterm::event::MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row: row as u16,
            modifiers: KeyModifiers::NONE,
        };
        assert_eq!(mouse::event(app, event), None);
        assert!(!mouse::expire_click(app, Instant::now()));
        assert_eq!(screen(app), shown);
        mouse::event(app, event).unwrap()
    };
    app.duration = 600.0;
    app.lyrics_lead = 0.3;
    assert_eq!(twice(&mut app, "Line 61."), Action::Seek(304.0));
    assert_eq!(app.elapsed, 304.0);
    // It is marked at once and stays so while the position settles.
    app.queue_id = "q".into();
    for (told, line) in [
        (304.0, 61),
        (305.2, 61),
        (303.6, 61),
        (304.9, 61),
        (309.8, 62),
    ] {
        apply(&mut app, Update::Elapsed("q".into(), told));
        app.advance(Instant::now());
        assert_eq!(lyrics::line(&app), Some(line), "{told}");
        app.sought = None;
    }
    // Going back is still possible, by a little as well.
    app.seek_to(307.0);
    app.advance(Instant::now());
    assert_eq!(lyrics::line(&app), Some(61));
    app.sought = None;
    apply(&mut app, Update::Elapsed("q".into(), 250.0));
    app.advance(Instant::now());
    assert_eq!(lyrics::line(&app), Some(50));
    for _ in 0..100 {
        at(&mut app, "Lyrics ", MouseEventKind::ScrollUp);
    }
    assert_eq!(twice(&mut app, "Line 2."), Action::Seek(9.0));
    assert_eq!(twice(&mut app, "Line 0."), Action::Seek(0.0));
    // One alone follows the music again, a moment later.
    app.lyrics.as_mut().unwrap().following = false;
    let event = |row| crossterm::event::MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 80,
        row,
        modifiers: KeyModifiers::NONE,
    };
    let shown = screen(&mut app);
    let row = shown
        .lines()
        .position(|line| line.contains("Line 1."))
        .unwrap() as u16;
    let column = shown.lines().nth(row as usize).unwrap();
    let column = column[..column.find("Line 1.").unwrap()].chars().count() as u16;
    let event = crossterm::event::MouseEvent {
        column,
        ..event(row)
    };
    assert_eq!(mouse::event(&mut app, event), None);
    let later = Instant::now() + Duration::from_millis(500);
    assert!(mouse::expire_click(&mut app, later));
    assert!(app.lyrics.as_ref().unwrap().following);
    app.connected = false;
    assert_eq!(twice(&mut app, "Line 1."), Action::None);
    app.connected = true;
    app.lyrics_lead = 0.0;
    app.elapsed = 300.0;

    // The next track is asked for by itself. A late answer is not its own.
    let next = "library://track/8";
    app.queue_details["current_item"]["media_item"]["uri"] = json!(next);
    assert!(!screen(&mut app).contains("Line 60."));
    // Though only once it stays, or skipping would ask for each on the way.
    assert_eq!(lyrics::next(&mut app, now), None);
    assert_eq!(lyrics::next(&mut app, now + Duration::from_secs(1)), None);
    let now = now + Duration::from_secs(2);
    let read = lyrics::next(&mut app, now).expect("a request");
    assert_eq!(read, Action::FollowLyrics { uri: next.into() });
    answer(&mut app, URI, Ok(song()));
    assert!(screen(&mut app).contains("Looking for lyrics…"));
    answer(&mut app, next, Ok(as_transcript(&json!([null, null]))));
    assert!(screen(&mut app).contains("No lyrics found."));
    // One that did not get through is sent again, quietly.
    app.lyrics = None;
    app.status.clear();
    let read = lyrics::next(&mut app, now).unwrap();
    not_sent(&mut app, &read);
    assert!(app.status.is_empty() && lyrics::next(&mut app, now).is_some());
    // A failure waits until it is asked for again.
    answer(&mut app, next, Err("HTTP 500".into()));
    assert!(screen(&mut app).contains("Lyrics failed."));
    assert_eq!(lyrics::next(&mut app, now), None);
    key(&mut app, KeyCode::Char('L'));
    assert!(!app.now_playing, "the panel only came for the lyrics");
    key(&mut app, KeyCode::Char('L'));
    assert!(lyrics::next(&mut app, now).is_some());

    // Radio has none to ask for, and a panel that was open stays open.
    key(&mut app, KeyCode::Char('L'));
    key(&mut app, KeyCode::Char('v'));
    key(&mut app, KeyCode::Char('L'));
    app.queue_details["current_item"]["media_item"] =
        json!({"uri": "library://radio/1", "media_type": "radio", "name": "Station"});
    assert_eq!(lyrics::next(&mut app, now), None);
    assert!(screen(&mut app).contains("No lyrics found."));
    key(&mut app, KeyCode::Char('L'));
    assert!(app.now_playing && !screen(&mut app).contains("lyrics"));
}

#[test]
fn the_player_shows_the_line_being_sung_and_the_next() {
    use ma_tui::lyrics;
    let now = std::time::Instant::now();
    let mut app = playing(URI, "track", 1.0);
    app.focus = Focus::Music;
    app.title = "Short title".into();
    app.artist = "Someone".into();
    let words = "[00:05.00]Sung first\n[00:10.00]Sung second\n[00:15.00]\n[00:30.00]Sung last";
    let row = |app: &mut App, text: &str| {
        let shown = screen(app);
        let line = shown.lines().find(|line| line.contains(text));
        line.map(|line| line.to_owned())
    };

    // Off, nothing is looked up.
    assert_eq!(lyrics::next(&mut app, now), None);
    app.player_lyrics = true;
    assert!(lyrics::next(&mut app, now).is_some());
    answer(&mut app, URI, Ok(as_transcript(&json!([null, words]))));

    // Before the first line and in a break there is only the next one.
    let artist = row(&mut app, "Someone").unwrap();
    assert!(artist.contains("Sung first"), "{artist}");
    app.elapsed = 6.0;
    assert_eq!(lyrics::line(&app), Some(0));
    let title = row(&mut app, "Short title").unwrap();
    assert!(title.contains("Sung first"), "{title}");
    assert!(row(&mut app, "Someone").unwrap().contains("Sung second"));
    // A line can come before its time, or after it.
    app.elapsed = 9.8;
    app.lyrics_lead = 0.3;
    assert_eq!(lyrics::line(&app), Some(1));
    assert!(row(&mut app, "Short title")
        .unwrap()
        .contains("Sung second"));
    app.elapsed = 10.1;
    app.lyrics_lead = -0.3;
    assert_eq!(lyrics::line(&app), Some(0));
    app.lyrics_lead = 0.0;
    app.elapsed = 20.0;
    assert!(!row(&mut app, "Short title").unwrap().contains("Sung"));
    assert!(row(&mut app, "Someone").unwrap().contains("Sung last"));
    app.elapsed = 40.0;
    assert!(row(&mut app, "Short title").unwrap().contains("Sung last"));

    // The title needs its room first.
    app.title = "A title that goes on and on ".repeat(4);
    assert!(row(&mut app, "Sung").is_none());
    app.title = "Short title".into();
    // Another track does not get these, nor are they said twice.
    let media = app.queue_details["current_item"]["media_item"].take();
    assert!(row(&mut app, "Sung").is_none());
    app.queue_details["current_item"]["media_item"] = media;
    key(&mut app, KeyCode::Char('L'));
    let shown = screen(&mut app);
    assert_eq!(shown.matches("Sung last").count(), 1, "{shown}");
}

#[test]
fn a_big_player_is_at_the_top_with_several_lines_of_lyrics() {
    use ma_tui::{config::PlayerSize, lyrics};
    let drawn = |app: &mut App, width: u16, height: u16| -> Vec<String> {
        let backend = ratatui::backend::TestBackend::new(width, height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal.draw(|frame| ma_tui::ui::draw(frame, app)).unwrap();
        let cells = &terminal.backend().buffer().content;
        cells
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect())
            .collect()
    };
    let at = |rows: &[String], text: &str| rows.iter().position(|row| row.contains(text));
    let mut app = playing(URI, "track", 6.0);
    app.focus = Focus::Music;
    app.title = "Short title".into();
    app.artist = "Someone".into();
    app.player_lyrics = true;
    assert!(lyrics::next(&mut app, std::time::Instant::now()).is_some());
    let words: String = (1..=30)
        .map(|n| format!("[00:{n:02}.00]Sung {n:02}\n"))
        .collect();
    answer(&mut app, URI, Ok(as_transcript(&json!([null, words]))));
    let rows = drawn(&mut app, 120, 40);
    assert!(at(&rows, "Short title") > at(&rows, "Library"));

    app.player_size = PlayerSize::Big;
    let rows = drawn(&mut app, 120, 40);
    let shown = rows.join("\n");
    assert!(at(&rows, "Short title") > at(&rows, "Search"), "{shown}");
    assert!(at(&rows, "Short title") < at(&rows, "Library"), "{shown}");
    // The title and the lyrics are beside each other, the buttons below both.
    for n in 3..=9 {
        assert!(shown.contains(&format!("Sung {n:02}")), "{n}\n{shown}");
    }
    assert!(at(&rows, "[Prev]") > at(&rows, "Sung 09"), "{shown}");
    assert!(at(&rows, "[Prev]") < at(&rows, "0:06/"), "{shown}");
    // The heading is in the border, and not at the cost of a line.
    let border = at(&rows, "Short title").unwrap() - 1;
    assert!(rows[border].starts_with('╭') && rows[border].contains(" Lyrics ─"));
    assert!(rows[border + 1].contains("Sung"), "{shown}");
    app.lyrics.as_mut().unwrap().following = false;
    let rows = drawn(&mut app, 120, 40);
    let label = " Lyrics · click to follow ─";
    let byte = rows[border].find(label).expect("the way back");
    let event = crossterm::event::MouseEvent {
        kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
        column: rows[border][..byte].chars().count() as u16 + 2,
        row: border as u16,
        modifiers: KeyModifiers::NONE,
    };
    ma_tui::mouse::event(&mut app, event);
    assert!(app.lyrics.as_ref().unwrap().following);
    // A long title keeps its place.
    let name = std::mem::replace(&mut app.players[0].name, "A long name ".repeat(9));
    let long = drawn(&mut app, 120, 40);
    assert!(long[border].contains(&"A long name ".repeat(9)) && !long[border].contains("Lyrics"));
    app.players[0].name = name;
    // They follow the music.
    app.elapsed = 25.0;
    let shown = drawn(&mut app, 120, 40).join("\n");
    assert!(shown.contains("Sung 25") && !shown.contains("Sung 09"));

    // No size breaks it, and without the room it is the small one.
    for (width, height) in [(50, 16), (60, 24), (90, 23), (100, 24), (200, 60)] {
        let rows = drawn(&mut app, width, height);
        let shown = rows.join("\n");
        // A low window has no search row above it.
        let first = if height >= 20 { 4 } else { 1 };
        assert_eq!(at(&rows, "Short title"), Some(first), "{shown}");
        assert!(shown.contains("0:25/"), "{shown}");
    }
    // The panel has the lyrics instead of the player, not as well.
    key(&mut app, KeyCode::Char('L'));
    let shown = drawn(&mut app, 200, 60).join("\n");
    assert_eq!(shown.matches("Sung 25").count(), 1, "{shown}");
    key(&mut app, KeyCode::Char('L'));
    app.player_lyrics = false;
    assert!(!drawn(&mut app, 200, 60).join("\n").contains("Sung"));
}
