//! Looking for a newer release, and installing it.
//!
//! The check only informs. It asks GitHub which release is the latest, at most
//! once a day, and sends nothing about the user or the server. Installing is
//! `install.sh`, which is built in, so there is one way to do it.
use anyhow::{bail, Context, Result};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const LATEST: &str = "https://github.com/RomRider/ma-tui/releases/latest";
const INSTALLER: &str = include_str!("../install.sh");
const DAY: u64 = 24 * 60 * 60;
/// How long to wait after a check that failed, such as without a network.
const RETRY: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    /// `2.1.0` or `v2.1.0`. Anything else, such as a prerelease, is none.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut number = || {
            let part = parts.next()?;
            let digits = part.bytes().all(|b| b.is_ascii_digit());
            digits.then(|| part.parse().ok())?
        };
        let version = Self(number()?, number()?, number()?);
        parts.next().is_none().then_some(version)
    }

    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("the package has a release version")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// How this copy got here, which decides how it is updated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A file of the user's own, in this directory.
    Own(PathBuf),
    Homebrew,
    /// A package manager looks after it.
    Packaged,
    /// Run from where Cargo built it.
    Built,
}

impl Origin {
    pub fn of(program: &Path) -> Self {
        let has = |name: &str| program.components().any(|part| part.as_os_str() == name);
        let packaged = ["/usr", "/bin", "/app", "/nix", "/gnu", "/snap", "/opt"]
            .iter()
            .any(|root| program.starts_with(root));
        if has("Cellar") {
            Self::Homebrew
        } else if has("target") && (has("debug") || has("release")) {
            Self::Built
        } else if packaged && !program.starts_with("/usr/local") {
            Self::Packaged
        } else {
            match program.parent() {
                Some(directory) if program.ends_with("ma-tui") => Self::Own(directory.into()),
                // Under another name the installer would leave it as it is.
                _ => Self::Packaged,
            }
        }
    }

    pub fn current() -> Self {
        // This follows links, so it is the place in Homebrew's own directory.
        std::env::current_exe().map_or(Self::Packaged, |program| Self::of(&program))
    }

    /// What to do about a newer version.
    fn advice(&self) -> &'static str {
        match self {
            Self::Own(_) => "Update with: ma-tui update",
            Self::Homebrew => "Update with: brew upgrade ma-tui",
            Self::Packaged => "Update it the way you installed it",
            Self::Built => "Update with: git pull, and build it again",
        }
    }
}

pub fn notice(version: Version, origin: &Origin) -> String {
    format!("MA-TUI {version} is available · {}", origin.advice())
}

fn page(version: Version) -> String {
    format!("https://github.com/RomRider/ma-tui/releases/tag/v{version}")
}

/// How the status begins once the page is on its way to the screen.
pub(crate) const OPENED: &str = "Opening the release page";

/// Show the page of a release in the browser, and return what to say. Must run
/// inside the async runtime.
pub fn open(version: Version) -> String {
    let set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    // Over SSH the browser would open on the other computer, if at all.
    let here = (set("WAYLAND_DISPLAY") || set("DISPLAY")) && !set("SSH_CONNECTION");
    let null = std::process::Stdio::null;
    let opened = here
        .then(|| {
            tokio::process::Command::new("xdg-open")
                .arg(page(version))
                .stdin(null())
                .stdout(null())
                .stderr(null())
                // A browser that this starts stays when the terminal closes.
                .process_group(0)
                .spawn()
        })
        .is_some_and(|child| child.is_ok());
    if opened {
        format!("{OPENED} · {}", Origin::current().advice())
    } else {
        format!("See {}", page(version))
    }
}

/// The version in the address that the latest release redirects to. That needs
/// no API, which allows only few requests from one address.
fn version_of(location: &str) -> Option<Version> {
    Version::parse(location.rsplit_once("/releases/tag/")?.1)
}

pub async fn latest() -> Result<Version> {
    let response = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .user_agent("ma-tui")
        .build()?
        .head(LATEST)
        .send()
        .await
        .map_err(|_| anyhow::anyhow!("Cannot reach GitHub to look for a new version"))?;
    response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|location| version_of(location.to_str().ok()?))
        .context("GitHub did not say which version is the latest")
}

/// When the last check was, in Unix seconds, and what it found.
fn load(file: &Path) -> Option<(u64, Version)> {
    let text = std::fs::read_to_string(file).ok()?;
    let (at, version) = text.trim().split_once(' ')?;
    Some((at.parse().ok()?, Version::parse(version)?))
}

fn save(file: &Path, at: u64, version: Version) -> std::io::Result<()> {
    std::fs::create_dir_all(file.parent().unwrap_or(Path::new(".")))?;
    let new = file.with_extension(format!("new-{}", std::process::id()));
    std::fs::write(&new, format!("{at} {version}\n"))?;
    std::fs::rename(new, file)
}

/// How long until the next check is due. One from the future is of a clock
/// that was wrong.
fn due(last: Option<u64>, now: u64) -> Duration {
    let age = last.and_then(|last| now.checked_sub(last)).unwrap_or(DAY);
    Duration::from_secs(DAY.saturating_sub(age))
}

/// Looks for a newer version once a day for as long as it exists.
pub struct Checker {
    found: tokio::sync::watch::Receiver<Option<Version>>,
    origin: Origin,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Checker {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Checker {
    /// None for a copy that Cargo just built, which is somebody working on it.
    pub fn start() -> Option<Self> {
        let origin = Origin::current();
        if origin == Origin::Built {
            return None;
        }
        let file = crate::volume::directory().map(|state| state.join("update-check"));
        let last = file.as_deref().and_then(load);
        let (found, receiver) = tokio::sync::watch::channel(last.map(|(_, version)| version));
        let mut wait = due(last.map(|(at, _)| at), crate::clock::unix_now() as u64);
        let task = tokio::spawn(async move {
            loop {
                tokio::time::sleep(wait).await;
                // Not being able to look is no reason to bother anyone.
                wait = match latest().await {
                    Ok(version) => {
                        if let Some(file) = &file {
                            let _ = save(file, crate::clock::unix_now() as u64, version);
                        }
                        let _ = found.send(Some(version));
                        Duration::from_secs(DAY)
                    }
                    Err(_) => RETRY,
                };
            }
        });
        Some(Self {
            found: receiver,
            origin,
            task,
        })
    }

    /// The latest version, if it is newer than this one.
    pub fn newer(&self) -> Option<Version> {
        (*self.found.borrow()).filter(|found| *found > Version::current())
    }

    /// What to say about it.
    pub fn notice(&self) -> Option<String> {
        self.newer().map(|version| notice(version, &self.origin))
    }
}

/// `ma-tui update`.
pub async fn run(only_check: bool) -> Result<()> {
    let current = Version::current();
    let latest = latest().await?;
    if latest <= current {
        println!("MA-TUI {current} is the latest version.");
        return Ok(());
    }
    let origin = Origin::current();
    if only_check {
        println!("{}", notice(latest, &origin));
        return Ok(());
    }
    let Origin::Own(directory) = &origin else {
        bail!("{}", notice(latest, &origin));
    };
    println!("Updating MA-TUI {current} to {latest}");
    let status = tokio::process::Command::new("sh")
        .args(["-c", INSTALLER])
        .env("MA_TUI_VERSION", latest.to_string())
        .env("MA_TUI_BIN_DIR", directory)
        .status()
        .await
        .context("Cannot run the installer")?;
    if !status.success() {
        bail!("MA-TUI was not updated");
    }
    println!("What is new: {}", page(latest));
    println!("A copy that is still running changes when you start it again.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        let version = |text| Version::parse(text).unwrap();
        assert!(version("2.10.0") > version("v2.9.9"));
        assert_eq!(version("v2.1.0").to_string(), "2.1.0");
        for bad in [
            "",
            "2.1",
            "2.1.0.1",
            "2.1.0-rc1",
            "2..1",
            "+2.1.0",
            "latest",
        ] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
        Version::current();
    }

    #[test]
    fn the_latest_version_is_read_from_the_redirect() {
        let at = |path| version_of(&format!("https://github.com/RomRider/ma-tui/{path}"));
        assert_eq!(at("releases/tag/v2.1.0"), Some(Version(2, 1, 0)));
        // Where it leads while there is no release.
        assert_eq!(at("releases"), None);
    }

    #[test]
    fn only_a_file_of_the_users_own_is_replaced() {
        let of = |path: &str| Origin::of(Path::new(path));
        for own in ["/home/me/.local/bin", "/usr/local/bin", "/home/target/bin"] {
            assert_eq!(of(&format!("{own}/ma-tui")), Origin::Own(own.into()));
        }
        let cellar = "/home/linuxbrew/.linuxbrew/Cellar/ma-tui/2.0.0/bin/ma-tui";
        assert_eq!(of(cellar), Origin::Homebrew);
        for packaged in ["/usr/bin/ma-tui", "/app/bin/ma-tui", "/home/me/bin/other"] {
            assert_eq!(of(packaged), Origin::Packaged, "{packaged}");
        }
        assert_eq!(of("/src/ma-tui/target/release/ma-tui"), Origin::Built);
    }

    #[test]
    fn a_check_is_remembered_and_due_a_day_later() {
        assert_eq!(due(None, 1_000_000), Duration::ZERO);
        assert_eq!(due(Some(1_000_000), 1_000_060).as_secs(), DAY - 60);
        assert_eq!(due(Some(1_000_000), 1_000_000 + DAY + 1), Duration::ZERO);
        assert_eq!(due(Some(2_000_000), 1_000_000), Duration::ZERO);

        let dir = std::env::temp_dir().join(format!("ma-tui-update-{}", uuid::Uuid::new_v4()));
        let file = dir.join("update-check");
        assert_eq!(load(&file), None);
        save(&file, 42, Version(2, 1, 0)).unwrap();
        assert_eq!(load(&file), Some((42, Version(2, 1, 0))));
        std::fs::write(&file, "nonsense").unwrap();
        assert_eq!(load(&file), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
