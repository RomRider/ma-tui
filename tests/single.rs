//! One copy at a time is the speaker.
use ma_tui::single::claim_in;

#[test]
fn a_speaker_is_claimed_once_until_it_is_given_up() {
    let dir = std::env::temp_dir().join(format!("ma-tui-single-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let first = claim_in(&dir, "one").unwrap();
    assert!(claim_in(&dir, "one").is_none());
    // Another identity is another speaker, whatever its name looks like.
    assert!(claim_in(&dir, "../two/").is_some());
    assert!(std::fs::read_dir(&dir).unwrap().count() == 2);
    drop(first);
    assert!(claim_in(&dir, "one").is_some());
    std::fs::remove_dir_all(&dir).unwrap();
    // Without a place for the lock nothing is held back.
    assert!(claim_in(&dir, "one").is_some());
}
