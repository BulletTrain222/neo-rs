"""Make a release zip for players (docs/RELEASE.md).

    python scripts/package.py [--no-build] [--out DIR] [--linux]

Builds the game (release, --locked), then writes
private/release/neo-rs-<version>-windows-x64.zip holding:
  neopets-app.exe, Setup.cmd, README.txt, LICENSE, THIRD-PARTY-LICENSES.txt,
  assets/ (this build's own models), templates/ (the level editor's templates), private/README.txt,
  mods/README.txt (how to add mods).
With --linux, the Linux build (scripts/build_linux.py; docs/LINUX.md) as
neo-rs-<version>-linux-x64.tar.gz instead: neopets-app and setup.sh in place of the exe and
Setup.cmd, the licences of the libraries in the Linux build, Linux text in README.txt.
No game data goes in: the game reads everything from the player's own ISO.
"""
import hashlib
import io
import json
import os
import subprocess
import sys
import tarfile
import time
import zipfile
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = 'x86_64-pc-windows-msvc'


def run(cmd, **kw):
    return subprocess.run(cmd, cwd=ROOT, check=True, capture_output=True, text=True, **kw).stdout


def version():
    for line in (ROOT / 'Cargo.toml').read_text(encoding='utf-8').splitlines():
        if line.strip().startswith('version') and '"' in line:
            return line.split('"')[1]
    return '0.0.0'


def cargo(*args):
    """scripts/cargo.cmd (the Visual Studio tools on the PATH) with these arguments."""
    return run(['cmd', '/c', str(ROOT / 'scripts' / 'cargo.cmd'), *args])


def licences(target=TARGET):
    """Every library built into the game (normal dependencies on `target`, Windows unless
    given) with its licence expression and licence texts; identical texts are written once,
    with the libraries under it."""
    meta = json.loads(cargo('metadata', '--format-version', '1', '--locked', '--filter-platform', target))
    by_id = {p['id']: p for p in meta['packages']}
    nodes = {n['id']: n for n in meta['resolve']['nodes']}
    app = next(p['id'] for p in meta['packages'] if p['name'] == 'neopets-app')
    seen, todo = set(), [app]
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        for d in nodes[i]['deps']:
            if any(k['kind'] is None for k in d['dep_kinds']):
                todo.append(d['pkg'])
    texts = {}
    plain = []
    for i in sorted(seen, key=lambda i: (by_id[i]['name'], by_id[i]['version'])):
        p = by_id[i]
        if p['name'] in ('neopets-app', 'neopets-data', 'neopets-sim'):
            continue
        name = f"{p['name']} {p['version']} ({p.get('license') or 'see its source'})"
        folder = Path(p['manifest_path']).parent
        files = sorted(f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE')))
        if not files:
            # Its authors as its copyright holders; the standard texts of its licences appear
            # below under other libraries.
            authors = ', '.join(a.split('<')[0].strip() for a in p.get('authors') or []) or 'its authors'
            plain.append(f'{name}, copyright {authors}')
        for f in files:
            t = f.read_text(encoding='utf-8', errors='replace').strip()
            texts.setdefault(hashlib.sha256(t.encode()).hexdigest(), (t, []))[1].append(name)
    out = ['Libraries built into neo-rs and their licences.', '']
    out.append('Libraries whose licence text is not in their published source (their licence expression is given):')
    out += ['  ' + n for n in plain] or ['  (none)']
    for t, names in sorted(texts.values(), key=lambda v: v[1][0]):
        out += ['', '=' * 78, 'Used by:'] + ['  ' + n for n in sorted(set(names))] + ['-' * 78, t]
    return '\n'.join(out) + '\n', len(seen) - 3


def readme(ver, commit):
    return f"""neo-rs {ver} (build {commit}, {date.today().isoformat()})
Neopets: The Darkest Faerie, played from an ISO image of your own game disc.

You need
- Windows 10 or 11, 64-bit, and a graphics card with Vulkan or DirectX 12.
- An ISO image of your own Neopets: The Darkest Faerie disc: USA, version 1.00 (SCUS-97367).
  No game files come with neo-rs, and no PS2 BIOS or emulator is needed.

First start
1. Unzip this folder somewhere you can write to (for example Documents\\neo-rs).
2. Double-click neopets-app.exe. If Windows says "Windows protected your PC", choose
   More info, then Run anyway (neo-rs is not signed with a paid certificate).
3. The Setup window opens: choose your ISO with Browse... (or drop it onto the window). It is
   checked at once. Leave the shortcuts on if you want a Desktop and a Start Menu shortcut,
   then choose Play.

After that, start the game from a shortcut or neopets-app.exe. To choose another ISO or make
the shortcuts again, double-click Setup.cmd.

Saves from PCSX2: in the Setup window choose Import PS2 saves (or drop a .ps2 memory card onto
it). Your PS2 saves go into empty save slots; none of your saves is written over. Slots past 4
show on the load screen with Extra save slots on (Options, Mods).

Your saves, settings and the ISO's place are kept in the private folder here: copy it to keep
them when you move to a newer version.

Playing
- Keyboard and mouse: move with W A S D, the camera with the mouse, jump with Space, attack
  with F or a left click, use and talk with E or a right click. Tab opens the item screen,
  Esc pauses. Every input can be changed under Options, Keyboard & Gamepad; Xbox and
  PlayStation controllers work.
- Options also has Display, Gameplay, Sound and Multiplayer pages (split screen for 2 to 4
  players on one computer, online play, and an Easy difficulty), and a Mods page: the input
  display, a speedrun timer, extra save slots, readable signs, Whinny riding and races, stacked
  health bars, playing as other characters, strafe lock-on, and the mods you put in the mods
  folder (mods\\README.txt says how).
- Found a bug? Press End right when it happens, type what went wrong and press Enter, then
  Enter again: the game packs a report (private\\reports\\NNN.zip), shows it in File Explorer
  and opens the bug report page on GitHub (a free account is needed). Drag the zip into the
  page and press Create.
- If the game closes by itself, private\\crash.log says why.

WORK IN PROGRESS: this is not a finished game. You cannot play the whole game from start to
finish yet: much of the story plays, but some areas, scenes and fights are missing, unfinished
or broken, and you will run into bugs.
More, and the source: https://github.com/BulletTrain222/neo-rs

neo-rs is an independent project, released under the 0BSD licence (LICENSE). Neopets is a
trademark of Neopets, Inc. Neopets: The Darkest Faerie was developed by Idol Minds and
published by Sony Computer Entertainment America. neo-rs is not affiliated with or endorsed by
any of them.
"""


LINUX_TARGET = 'x86_64-unknown-linux-gnu'


def readme_linux(ver, commit):
    return f"""neo-rs {ver} for Linux (build {commit}, {date.today().isoformat()})
Neopets: The Darkest Faerie, played from an ISO image of your own game disc.

NOT TESTED YET: this Linux version is built on Windows and has not been run on Linux. It may
not start, or parts may not work. If so, please say what happened on the GitHub page below
(and which Linux you use).

You need
- 64-bit Linux on an x86-64 PC with glibc 2.31 or newer: Ubuntu 20.04 or newer, Debian 11 or
  newer, Fedora 32 or newer, SteamOS 3 (Steam Deck), Arch and others.
- A graphics driver with Vulkan (Mesa's RADV or ANV, or NVIDIA's own driver).
- An ISO image of your own Neopets: The Darkest Faerie disc: USA, version 1.00 (SCUS-97367).
  No game files come with neo-rs, and no PS2 BIOS or emulator is needed.

First start
1. Unpack this folder somewhere you can write to (for example ~/Games/neo-rs).
2. Run setup.sh in it (in a terminal: ./setup.sh). The Setup window opens: choose your ISO
   with Browse... (it uses zenity or kdialog, which most desktops have) or drop it onto the
   window. It is checked at once. Leave the shortcuts on if you want a Desktop and an app
   menu shortcut, then choose Play.

After that, start the game from a shortcut or with ./neopets-app. To choose another ISO or
make the shortcuts again, run setup.sh.

Steam Deck: do the first start in Desktop Mode. Then, to play in Game Mode, add neopets-app
to Steam (Steam, Games, Add a Non-Steam Game to My Library, Browse..., choose neopets-app in
this folder).

Saves from PCSX2: in the Setup window choose Import PS2 saves (or drop a .ps2 memory card onto
it). PCSX2's cards are looked for in ~/.config/PCSX2 and in the Flatpak's
~/.var/app/net.pcsx2.PCSX2/config/PCSX2. Your PS2 saves go into empty save slots; none of
your saves is written over. Slots past 4 show on the load screen with Extra save slots on
(Options, Mods).

Your saves, settings and the ISO's place are kept in the private folder here: copy it to keep
them when you move to a newer version.

Playing
- Keyboard and mouse: move with W A S D, the camera with the mouse, jump with Space, attack
  with F or a left click, use and talk with E or a right click. Tab opens the item screen,
  Esc pauses. Every input can be changed under Options, Keyboard & Gamepad; Xbox and
  PlayStation controllers work.
- Options also has Display, Gameplay, Sound and Multiplayer pages (split screen for 2 to 4
  players on one computer, online play, and an Easy difficulty), and a Mods page: the input
  display, a speedrun timer, extra save slots, readable signs, Whinny riding and races, stacked
  health bars, playing as other characters, strafe lock-on, and the mods you put in the mods
  folder (mods/README.txt says how).
- Found a bug? Press End right when it happens, type what went wrong and press Enter, then
  Enter again: the game packs a report (private/reports/NNN.zip), shows it in the file manager
  and opens the bug report page on GitHub (a free account is needed). Drag the zip into the
  page and press Create.
- If the game closes by itself, private/crash.log says why.

WORK IN PROGRESS: this is not a finished game. You cannot play the whole game from start to
finish yet: much of the story plays, but some areas, scenes and fights are missing, unfinished
or broken, and you will run into bugs.
More, and the source: https://github.com/BulletTrain222/neo-rs

neo-rs is an independent project, released under the 0BSD licence (LICENSE). Neopets is a
trademark of Neopets, Inc. Neopets: The Darkest Faerie was developed by Idol Minds and
published by Sony Computer Entertainment America. neo-rs is not affiliated with or endorsed by
any of them.
"""


def tar_gz(path, top, files, programs):
    """A .tar.gz of `files` (path: bytes) under the folder `top`; `programs` are made
    executable. Written whole, with the files' times set to now."""
    now = int(time.time())
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode='w:gz', compresslevel=9) as t:
        dirs = sorted({'/'.join(rel.split('/')[:k]) for rel in files for k in range(1, rel.count('/') + 1)})
        for d in [''] + dirs:
            info = tarfile.TarInfo(f'{top}/{d}'.rstrip('/'))
            info.type, info.mode, info.mtime = tarfile.DIRTYPE, 0o755, now
            t.addfile(info)
        for rel, data in files.items():
            info = tarfile.TarInfo(f'{top}/{rel}')
            info.size, info.mode, info.mtime = len(data), 0o755 if rel in programs else 0o644, now
            t.addfile(info, io.BytesIO(data))
    path.write_bytes(buf.getvalue())


def main_linux():
    if '--no-build' not in sys.argv:
        print('building (release, Linux)...')
        subprocess.run([sys.executable, str(ROOT / 'scripts' / 'build_linux.py')], cwd=ROOT, check=True)
    exe = ROOT / 'target' / 'linux' / LINUX_TARGET / 'release' / 'neopets-app'
    ver = version()
    commit = run(['git', 'rev-parse', '--short', 'HEAD']).strip()
    dirty = run(['git', 'status', '--porcelain', '--untracked-files=no', '--', 'crates', 'Cargo.toml', 'Cargo.lock']).strip()
    if dirty:
        commit += '+changes'
    name = f'neo-rs-{ver}-linux-x64'
    out = ROOT / (sys.argv[sys.argv.index('--out') + 1] if '--out' in sys.argv[:-1] else 'private/release')
    out.mkdir(parents=True, exist_ok=True)
    tar_path = out / f'{name}.tar.gz'
    text, count = licences(LINUX_TARGET)
    files = {
        'neopets-app': exe.read_bytes(),
        'setup.sh': b'#!/bin/sh\n# The Setup window: choose the ISO and make the shortcuts again.\ncd "$(dirname "$0")" && exec ./neopets-app --setup\n',
        'README.txt': readme_linux(ver, commit).encode('utf-8'),
        'LICENSE': (ROOT / 'LICENSE').read_bytes().replace(b'\r\n', b'\n'),
        'THIRD-PARTY-LICENSES.txt': text.encode('utf-8'),
        'private/README.txt': b'Your saves, settings, the ISO\'s place, bug reports and crash logs are kept here.\n',
        'mods/README.txt': (ROOT / 'mods' / 'README.md').read_text(encoding='utf-8').replace('\r\n', '\n').encode('utf-8'),
    }
    for f in sorted((ROOT / 'assets').rglob('*')):
        if f.is_file():
            files['assets/' + f.relative_to(ROOT / 'assets').as_posix()] = f.read_bytes()
    # The level editor's templates (docs/LEVEL-AI.md, Templates: --level-make and the Project panel's Templates).
    for f in sorted((ROOT / 'templates').glob('*.txt')):
        files['templates/' + f.name] = f.read_bytes()
    tar_gz(tar_path, name, files, {'neopets-app', 'setup.sh'})
    size = tar_path.stat().st_size / 1e6
    print(f'{tar_path} ({size:.1f} MB): {len(files)} files, build {commit}, {count} libraries in the licence list')


def main():
    if '--linux' in sys.argv:
        return main_linux()
    if '--no-build' not in sys.argv:
        print('building (release)...')
        # The windowed build (no console beside the game; main.rs), in a folder of its own so the
        # everyday build with its console is kept.
        # Rust writes the libraries' source paths into the exe, and those are in the builder's own user
        # folder: a neutral folder stands for it, so a release doesn't carry the user's name.
        home = Path(os.environ.get('CARGO_HOME') or Path.home() / '.cargo')
        flags = [f'--remap-path-prefix={Path.home()}=C:\\build', f'--remap-path-prefix={home}=C:\\cargo', f'--remap-path-prefix={ROOT}=C:\\neo-rs']
        os.environ['CARGO_ENCODED_RUSTFLAGS'] = '\x1f'.join(flags)
        cargo('build', '--release', '--locked', '-p', 'neopets-app', '--features', 'gui', '--target-dir', 'target/gui')
    exe = ROOT / 'target' / 'gui' / 'release' / 'neopets-app.exe'
    data = exe.read_bytes().lower()
    for at in {str(Path.home()), Path.home().as_posix()}:
        if at.lower().encode() in data:
            sys.exit(f'{exe} holds the path of a user folder ({at}): build it with this script, not --no-build')
    ver = version()
    commit = run(['git', 'rev-parse', '--short', 'HEAD']).strip()
    dirty = run(['git', 'status', '--porcelain', '--untracked-files=no', '--', 'crates', 'Cargo.toml', 'Cargo.lock']).strip()
    if dirty:
        commit += '+changes'
    name = f'neo-rs-{ver}-windows-x64'
    # --out DIR: write the zip there instead of private/release (relative to the project).
    out = ROOT / (sys.argv[sys.argv.index('--out') + 1] if '--out' in sys.argv[:-1] else 'private/release')
    out.mkdir(parents=True, exist_ok=True)
    zip_path = out / f'{name}.zip'
    text, count = licences()
    files = {
        'neopets-app.exe': exe.read_bytes(),
        'Setup.cmd': b'@start "" "%~dp0neopets-app.exe" --setup\r\n',
        'README.txt': readme(ver, commit).replace('\n', '\r\n').encode('utf-8'),
        'LICENSE': (ROOT / 'LICENSE').read_bytes(),
        'THIRD-PARTY-LICENSES.txt': text.replace('\n', '\r\n').encode('utf-8'),
        'private/README.txt': b'Your saves, settings, the ISO\'s place, bug reports and crash logs are kept here.\r\n',
        'mods/README.txt': (ROOT / 'mods' / 'README.md').read_text(encoding='utf-8').replace('\r\n', '\n').replace('\n', '\r\n').encode('utf-8'),
    }
    for f in sorted((ROOT / 'assets').rglob('*')):
        if f.is_file():
            files['assets/' + f.relative_to(ROOT / 'assets').as_posix()] = f.read_bytes()
    # The level editor's templates (docs/LEVEL-AI.md, Templates: --level-make and the Project panel's Templates).
    for f in sorted((ROOT / 'templates').glob('*.txt')):
        files['templates/' + f.name] = f.read_bytes()
    with zipfile.ZipFile(zip_path, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for rel, data in files.items():
            z.writestr(f'{name}/{rel}', data)
    size = zip_path.stat().st_size / 1e6
    print(f'{zip_path} ({size:.1f} MB): {len(files)} files, build {commit}, {count} libraries in the licence list')


if __name__ == '__main__':
    main()
