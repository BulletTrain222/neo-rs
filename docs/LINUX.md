# The Linux build

A 64-bit Linux (x86-64) version of the game, made on Windows (the user's request of 2026-12-07:
"Can we make a build to try later? ... try to make a complete version with everything
working"). **It builds and links, but it has not been run on Linux**: no Linux computer, WSL or
virtual machine was available when it was made. Everything below marked *not run* is written
to the Linux desktop's own standards and checked only as far as Windows can check it.

## Making it

Once, on the Windows build computer:

```powershell
rustup target add x86_64-unknown-linux-gnu
python scripts/linux_sysroot.py
```

The first adds Rust's standard library for Linux (from rust-lang.org, into the rustup folder).
The second downloads Ubuntu 20.04's C library, GCC's start files, ALSA, libudev and the Wayland
client library from an Ubuntu mirror (about 8 MB of `.deb` packages), checks each against the
archive's SHA-256 list and unpacks them into `private/linux-sysroot/root` (never committed).

Then, each time:

```powershell
python scripts/build_linux.py
python scripts/package.py --linux
```

`build_linux.py` runs Cargo for `x86_64-unknown-linux-gnu` with the `gui` feature into
`target/linux`, giving `target/linux/x86_64-unknown-linux-gnu/release/neopets-app`.
`build_linux.py check` is `cargo check` of the workspace for Linux (its tests included), and any
other arguments are passed to Cargo for the Linux target. `package.py --linux` builds it (unless
`--no-build`) and writes `private/release/neo-rs-<version>-linux-x64.tar.gz`.

How it is built without Linux: the Rust code is compiled for Linux as usual, and the program is
linked by Rust's own copy of LLD (`rust-lld`, which comes with the Windows toolchain) against
the libraries in the sysroot, with the C start files a Linux compiler would add (`Scrt1.o`,
`crti.o`, `crtbeginS.o`, `crtendS.o`, `crtn.o`). No C code is compiled for Linux. The sound and
controller crates ask `pkg-config` where ALSA, libudev and Wayland are; `scripts/linux-pkg-config.cmd`
(`build_linux.py --pkg-config`) answers from the sysroot's `.pc` files. The flags reach only the
Linux program (`CARGO_ENCODED_RUSTFLAGS` with `--target`), not the build scripts, which run on
Windows.

Ubuntu 20.04's glibc (2.31) is used on purpose: the program then runs on any Linux with glibc
2.31 or newer (Ubuntu 20.04+, Debian 11+, Fedora 32+, SteamOS 3, current Arch), and on none
older. `package.py --linux` does not check this; the checks at the end of this page do.

## What the player's computer needs

Linked (the program does not start without them; every desktop Linux has them): `libc.so.6`,
`libm.so.6`, `libpthread.so.0`, `libdl.so.2`, `librt.so.1`, `libgcc_s.so.1`, `libasound.so.2`
(ALSA, sound; PulseAudio and PipeWire systems provide it too), `libudev.so.1` (controllers) and
`libwayland-client.so.0`.

Loaded when the window opens (wgpu and winit look for them, so they are not in the list above):
`libvulkan.so.1` and a Vulkan driver (Mesa's RADV or ANV, or NVIDIA's own), and the X11 or
Wayland client libraries with `libxkbcommon` (on X11 also Xlib, XCB and their extensions).
These are on every desktop with a graphical session.

The program keeps its symbol names (about 80 MB of its 200 MB; no debugging information), so
a crash's backtrace in private/crash.log names the functions it went through. Windows' exe has
none in it (they are in a .pdb that is not shipped).

For the Setup screen's file window: `zenity` (GNOME, SteamOS) or `kdialog` (KDE). Without
either, the ISO or card is dropped onto the window instead.

## The Linux parts of the game

All of these are in the game's code beside the Windows ones (`cfg!(windows)` or `#[cfg]`), and
the Windows build is unchanged by them.

| Part | Windows | Linux | Where |
| --- | --- | --- | --- |
| File window for the ISO and the export's card | Windows' own file window | `zenity --file-selection`, else `kdialog --getopenfilename`; `*.iso` and `*.ISO` | win_shell.rs `pick_file` |
| Shortcuts | `.lnk` on the Desktop and in the Start Menu | `neo-rs.desktop` on the Desktop (the folder `user-dirs.dirs` names) and in `~/.local/share/applications` (the app menu); made executable, and marked trusted with `gio` where it is there | win_shell.rs `make_shortcut`, `desktop_entry` |
| The window's icon | Put into the exe by build.rs | build.rs draws the same icon's pixels; the game writes it as `~/.local/share/icons/hicolor/256x256/apps/neo-rs.png` when it makes a shortcut, which names it. The window is named `neo-rs` (X11 WM_CLASS, Wayland app id), which the shortcut's `StartupWMClass` matches | build.rs, win_shell.rs `icon_file`, `window_name` |
| Show a file (bug report zip, the PCSX2 card) | File Explorer with the file chosen | The freedesktop `FileManager1.ShowItems` call (`dbus-send`; Nautilus, Dolphin, Nemo and others answer it), else the folder opened with `xdg-open` | win_shell.rs `reveal` |
| Open the bug report page, the mods folder | `explorer` | `xdg-open` | win_shell.rs `open` |
| PCSX2's folders (Import and Export PS2 saves) | `Documents\PCSX2` (or OneDrive's) | `~/.config/PCSX2` (or `$XDG_CONFIG_HOME`'s), then the Flatpak's `~/.var/app/net.pcsx2.PCSX2/config/PCSX2`. As on Windows, Export takes slot 1's card from its `inis/PCSX2.ini` (EmuDeck sets its own card folder there) and Import reads its `memcards` folder (a card kept elsewhere can be dropped on the Setup window) | export_save.rs `pcsx2_data_folders` |
| Card in use by PCSX2 | Opened with no sharing: refused while PCSX2 has it open | No sharing modes on Linux: the player's programs' open files (`/proc/*/fd`) are looked through for the card first | export_save.rs `held_elsewhere` |
| Bug report about.txt | `Windows` and the `ver` command's words | `Linux`, the distribution (`/etc/os-release`) and the kernel's version | debug_tools.rs `system_version` |
| Graphics API row (Display) | Vulkan or DX12 | Hidden: Linux uses Vulkan | display.rs `visible_rows` |
| Fullscreen (Display, Window) | The monitor's own mode at the size chosen | On X11 the same; on Wayland (where winit ignores that kind) the borderless kind, and Resolution shows Desktop | display.rs `wayland` |
| A mod's mod.txt | Any case (Windows ignores case) | `mod.txt` first, else any case of it | mod_manager.rs `read_manifest` |
| The game's words | File Explorer, Start Menu, `private\reports` | the file manager, App menu, `private/reports` | win_shell.rs `FILE_MANAGER`, `MENU_NAME` |

The rest of the game has nothing Windows-only: the ISO is read with the game's own reader, saves
and settings live in `private/` beside the program (the game moves to its own folder when started
from elsewhere, setup.rs `find_game_folder`), and sound (cpal on ALSA), controllers (gilrs on
udev and evdev), online play (UDP sockets) and the window (winit, X11 or Wayland) are the
libraries' own Linux code.

## The release

`neo-rs-<version>-linux-x64.tar.gz` holds `neopets-app` and `setup.sh` (both executable),
README.txt (Linux text, saying it is not tested yet), LICENSE, THIRD-PARTY-LICENSES.txt (the
libraries in the Linux build), `assets/`, `private/README.txt` and `mods/README.txt`. `setup.sh`
opens the Setup screen (`neopets-app --setup`), as Setup.cmd does on Windows. No release of it
is published until it has been tried on Linux.

## Not run yet: a checklist for the first try on Linux

1. Unpack, run `./setup.sh` from a terminal (its messages show there). Does the Setup window
   open? Does Browse... open a file window? Does dropping the ISO work?
2. Play: do the shortcuts appear (Desktop, app menu) with the icon, and does the game start from
   them? Does the window show the icon in the dock or task bar?
3. Picture: Vulkan driver found (the log names the adapter)? Display settings, fullscreen,
   borderless, other monitors.
4. Sound: music and effects (ALSA through PulseAudio or PipeWire).
5. Controllers: an Xbox or PlayStation pad, and the Steam Deck's own controls (in Game Mode
   through Steam Input).
6. Saves: save, quit, load. Import PS2 saves from PCSX2 (native and Flatpak); Export to PS2,
   also with PCSX2 running a game (it should refuse).
7. A bug report (End): about.txt says Linux and the distribution; the zip is shown in the file
   manager and the page opens in the browser.
8. Mods page: Open the folder opens it.
9. Online co-op between a Linux and a Windows computer.
10. Steam Deck Game Mode: added as a non-Steam game, does it start, is the window full screen,
    do the controls work?

## Checks made on Windows

- The program is a 64-bit Linux ELF whose needed libraries are the ones listed above, and no
  symbol needs a glibc newer than 2.31.
- `build_linux.py check` and the Windows Check (tests, the Bevy compile check, both audits) pass.
- The Linux-only text helpers (the `.desktop` file, `user-dirs.dirs`, `file://` addresses, the
  icon's PNG) have unit tests that run on Windows too.
