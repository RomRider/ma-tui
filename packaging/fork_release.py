#!/usr/bin/env python3
"""Pack target/release/ma-tui for a release of this fork.

Collects the license notices with the Arch staging script and writes a .tar.gz
and its SHA256SUMS to dist/release. The packages of the original project carry
its names and ids, so none of them is built here.
"""
import hashlib
import platform
import sys
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'packaging/arch'))
import stage
from build_input import MACHINES

INSTALL = """MA-TUI {version} for Linux on {machine}, https://github.com/RomRider/ma-tui

Needs glibc {glibc} or later, ALSA (libasound.so.2) and, to keep the login, secret-tool
from libsecret. For sound through PipeWire: pipewire-alsa.

    install -Dm755 ma-tui ~/.local/bin/ma-tui
    install -Dm644 ma-tui.desktop ~/.local/share/applications/ma-tui.desktop
    install -Dm644 ma-tui.svg ~/.local/share/icons/hicolor/scalable/apps/ma-tui.svg
    ma-tui --demo
"""


def main():
    machine = platform.machine()
    stage.stage(machine)
    version = tomllib.loads((ROOT / 'Cargo.toml').read_text())['package']['version']
    glibc = next(line for line in (stage.STAGE / 'INSTALL.txt').read_text().splitlines()
                 if 'glibc >=' in line).split('>=')[1].split(',')[0].strip()
    install = stage.STAGE / 'INSTALL-fork.txt'
    install.write_text(INSTALL.format(version=version, glibc=glibc, machine=MACHINES[machine][1]))
    out = ROOT / 'dist/release'
    out.mkdir(parents=True, exist_ok=True)
    name = f'ma-tui-v{version}-linux-{machine}'
    archive = out / f'{name}.tar.gz'

    def owned_by_root(info):
        info.uid = info.gid = 0
        info.uname = info.gname = ''
        return info

    with tarfile.open(archive, 'w:gz') as tar:
        for path, inside in [(stage.STAGE / 'ma-tui', 'ma-tui'),
                             (stage.STAGE / 'ma-tui.desktop', 'ma-tui.desktop'),
                             (stage.STAGE / 'ma-tui.svg', 'ma-tui.svg'),
                             (install, 'INSTALL.txt'),
                             (ROOT / 'LICENSE', 'LICENSE'),
                             (ROOT / 'README.md', 'README.md'),
                             (ROOT / 'CHANGELOG.md', 'CHANGELOG.md'),
                             (ROOT / 'docs/audio-troubleshooting.md', 'docs/audio-troubleshooting.md'),
                             (stage.STAGE / 'third-party', 'third-party')]:
            tar.add(path, arcname=f'{name}/{inside}', filter=owned_by_root)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    (out / 'SHA256SUMS').write_text(f'{digest}  {archive.name}\n')
    print(f'{archive} needs glibc {glibc}')


if __name__ == '__main__':
    main()
