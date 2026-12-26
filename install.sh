#!/bin/sh
# Install MA-TUI, or update it:
#
#     curl -fsSL https://raw.githubusercontent.com/RomRider/ma-tui/personal/install.sh | sh
#
# MA_TUI_BIN_DIR  where the program goes, ~/.local/bin if unset
# MA_TUI_VERSION  the version to install, such as 2.0.0; the latest if unset
#
# `ma-tui update` runs this same script, which is built into the program.
set -eu

releases=https://github.com/RomRider/ma-tui/releases

fail() {
    echo "ma-tui: $*" >&2
    exit 1
}

get() {
    curl --proto '=https' --tlsv1.2 -fsSL "$@"
}

# All of it is in a function, so that half a download does nothing.
main() {
    case "$(uname -s) $(uname -m)" in
    "Linux x86_64") machine=x86_64 ;;
    "Linux aarch64") machine=aarch64 ;;
    *) fail "there are only builds for Linux on x86-64 and ARM64; see the README to build it yourself" ;;
    esac
    for tool in curl tar gzip sha256sum install; do
        command -v "$tool" >/dev/null || fail "$tool is needed"
    done

    bin=${MA_TUI_BIN_DIR:-$HOME/.local/bin}
    version=${MA_TUI_VERSION:-}
    if [ -z "$version" ]; then
        latest=$(get -I -o /dev/null -w '%{url_effective}' "$releases/latest") ||
            fail "cannot reach GitHub"
        version=${latest##*/tag/}
    fi
    version=${version#v}
    case $version in
    '' | *[!0-9.]*) fail "no such version: $version" ;;
    esac

    name=ma-tui-v$version-linux-$machine
    work=$(mktemp -d)
    new=
    trap 'rm -rf "$work"; [ -z "$new" ] || rm -f "$new"' EXIT
    trap 'exit 1' HUP INT TERM

    echo "Downloading MA-TUI $version"
    get -o "$work/$name.tar.gz" "$releases/download/v$version/$name.tar.gz" ||
        fail "the download failed; version $version may have no build for $machine"
    get -o "$work/SHA256SUMS" "$releases/download/v$version/SHA256SUMS" ||
        fail "the download failed"
    # Only the line of this file, and there has to be one.
    grep -F "  $name.tar.gz" "$work/SHA256SUMS" >"$work/sum" ||
        fail "there is no checksum for the download"
    (cd "$work" && sha256sum -c sum >/dev/null 2>&1) ||
        fail "the download is damaged; nothing was changed"
    tar -xzf "$work/$name.tar.gz" -C "$work"

    mkdir -p "$bin" && [ -w "$bin" ] || fail "cannot write to $bin"
    # Beside the old one, to take its place in one step, also while that runs.
    new=$bin/.ma-tui.new.$$
    install -m755 "$work/$name/ma-tui" "$new"
    started=$("$new" --version 2>&1) || {
        echo "$started" >&2
        fail "version $version does not start on this system; nothing was changed. It needs glibc 2.34 or later and ALSA (libasound.so.2)"
    }
    mv -f "$new" "$bin/ma-tui"
    new=

    # The entry in the menu of the desktop, where there is a place for it.
    case $bin in
    */bin)
        share=${bin%/bin}/share
        install -Dm644 "$work/$name/ma-tui.desktop" "$share/applications/ma-tui.desktop" &&
            install -Dm644 "$work/$name/ma-tui.svg" \
                "$share/icons/hicolor/scalable/apps/ma-tui.svg" ||
            echo "The menu entry could not be installed."
        ;;
    esac

    echo "Installed MA-TUI $version in $bin"
    case :$PATH: in
    *:"$bin":*) ;;
    *) echo "Add $bin to your PATH to start it with: ma-tui" ;;
    esac
    command -v secret-tool >/dev/null ||
        echo "To keep your login, install secret-tool: libsecret-tools on Debian and Ubuntu, libsecret elsewhere."
}

main
