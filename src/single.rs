//! One copy of MA-TUI at a time is this computer's speaker.
//!
//! Music Assistant keeps one connection per speaker, so two copies with the
//! same identity throw each other out for as long as both run. The lock is the
//! kernel's: it goes with the process, however that ends.
use std::{
    fs::{File, OpenOptions, TryLockError},
    path::{Path, PathBuf},
    time::Duration,
};

/// Being the speaker, until dropped.
pub struct Claim {
    _lock: Option<File>,
}

/// A speaker's id as part of a file name, whatever is in it.
pub(crate) fn file_name(player_id: &str) -> String {
    player_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(100)
        .collect()
}

fn path(dir: &Path, player_id: &str) -> PathBuf {
    dir.join(format!("ma-tui-{}.lock", file_name(player_id)))
}

/// `None` when another copy is that speaker. Where there is no telling, because
/// the file cannot be made, this one is.
pub fn claim_in(dir: &Path, player_id: &str) -> Option<Claim> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path(dir, player_id));
    let Ok(file) = file else {
        return Some(Claim { _lock: None });
    };
    match file.try_lock() {
        Err(TryLockError::WouldBlock) => None,
        _ => Some(Claim { _lock: Some(file) }),
    }
}

/// `claim_in` where the locks of this user are.
pub fn try_claim(player_id: &str) -> Option<Claim> {
    // Private to the user. Anywhere shared, others could take the lock.
    match std::env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty()) {
        Some(dir) => claim_in(Path::new(&dir), player_id),
        None => Some(Claim { _lock: None }),
    }
}

/// Like `try_claim`, but gives a copy that is just quitting time to finish.
pub async fn claim(player_id: &str) -> Option<Claim> {
    for _ in 0..10 {
        if let Some(claim) = try_claim(player_id) {
            return Some(claim);
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    None
}
