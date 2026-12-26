//! `install.sh` with a double for curl, so nothing is downloaded.
use std::{
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

#[cfg(target_arch = "aarch64")]
const NAME: &str = "ma-tui-v9.8.7-linux-aarch64";
#[cfg(not(target_arch = "aarch64"))]
const NAME: &str = "ma-tui-v9.8.7-linux-x86_64";
/// Serves the files beside it, and says where the latest release leads.
const CURL: &str = r#"#!/bin/sh
here=${0%/*}/..
out= url=
while [ $# -gt 0 ]; do
    case $1 in
    -o) out=$2; shift ;;
    -w | --proto) shift ;;
    https://*) url=$1 ;;
    esac
    shift
done
case $url in
*/releases/latest) printf %s "${url%latest}tag/v9.8.7" ;;
*/releases/download/v9.8.7/*) cp "$here/${url##*/}" "$out" ;;
*) exit 22 ;;
esac
"#;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn program(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

impl Fixture {
    /// A release whose program is `new`, over an installation of an old one.
    fn new(new: &str) -> Self {
        let root = std::env::temp_dir().join(format!("ma-tui-install-{}", uuid::Uuid::new_v4()));
        program(&root.join("tools/curl"), CURL);
        program(&root.join("home/.local/bin/ma-tui"), "old");
        program(&root.join(NAME).join("ma-tui"), new);
        std::fs::write(root.join(NAME).join("ma-tui.desktop"), "entry").unwrap();
        std::fs::write(root.join(NAME).join("ma-tui.svg"), "icon").unwrap();
        let packed = Command::new("sh")
            .arg("-c")
            .arg(format!(
                "tar czf {NAME}.tar.gz {NAME} && sha256sum {NAME}.tar.gz > SHA256SUMS"
            ))
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(packed.success());
        Self(root)
    }

    fn install(&self) -> Output {
        let path = std::env::var("PATH").unwrap();
        Command::new("sh")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/install.sh"))
            .env("PATH", format!("{}/tools:{path}", self.0.display()))
            .env("HOME", self.0.join("home"))
            .env_remove("MA_TUI_BIN_DIR")
            .env_remove("MA_TUI_VERSION")
            .output()
            .unwrap()
    }

    fn installed(&self) -> String {
        std::fs::read_to_string(self.0.join("home/.local/bin/ma-tui")).unwrap()
    }

    /// Failed, saying so, with the old program there and nothing beside it.
    fn assert_untouched(&self, output: &Output, reason: &str) {
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success() && said.contains(reason), "{said}");
        assert_eq!(self.installed(), "old");
        let files = std::fs::read_dir(self.0.join("home/.local/bin")).unwrap();
        assert_eq!(files.count(), 1);
    }
}

const WORKS: &str = "#!/bin/sh\necho ma-tui 9.8.7\n";

#[test]
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn the_latest_release_takes_the_place_of_the_old_one() {
    let fixture = Fixture::new(WORKS);
    let output = fixture.install();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(fixture.installed(), WORKS);
    let share = fixture.0.join("home/.local/share");
    assert!(share.join("applications/ma-tui.desktop").exists());
    assert!(share
        .join("icons/hicolor/scalable/apps/ma-tui.svg")
        .exists());
}

#[test]
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn a_damaged_download_changes_nothing() {
    let fixture = Fixture::new(WORKS);
    let archive = fixture.0.join(format!("{NAME}.tar.gz"));
    let mut bytes = std::fs::read(&archive).unwrap();
    bytes.push(0);
    std::fs::write(&archive, bytes).unwrap();
    fixture.assert_untouched(&fixture.install(), "damaged");

    // Nor does one that the list of checksums does not have.
    std::fs::write(fixture.0.join("SHA256SUMS"), "").unwrap();
    fixture.assert_untouched(&fixture.install(), "no checksum");
}

#[test]
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn a_program_that_does_not_start_here_changes_nothing() {
    let fixture = Fixture::new("#!/bin/sh\necho GLIBC_9.9 not found >&2\nexit 1\n");
    fixture.assert_untouched(&fixture.install(), "does not start");
}
