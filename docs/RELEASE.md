# Releases and the player setup (this build's own feature)

The user's request of 2026-11-28: "something that sets it up for people where you can point where
the iso is located and it'll setup the game for them, I also want it to make like a shortcut or
exe", given out as a release (a ready-made download, no Rust or build tools needed).

Nothing here comes from the original game or the specs: it is how this build is handed to
players. A release holds this build's own program and files only, never game data: the game
still reads everything from the player's own ISO at run time.

## What a player does

1. Download `neo-rs-<version>-windows-x64.zip` from the GitHub release page and unzip it
   anywhere (a folder they can write to: their saves and settings go in its `private` folder).
2. Double-click `neopets-app.exe`. The first time (or whenever the ISO is missing or wrong) the
   **Setup** screen opens:
   - **Browse...** opens the Windows file window to choose the ISO; dropping the ISO onto the
     window works too.
   - The ISO is checked at once (the USA 1.00 disc, SCUS-97367); a wrong or broken file says
     why.
   - **Desktop shortcut** and **Start Menu shortcut**, both on by default.
   - **Play** saves the ISO's place (`private/iso-path.txt`, as Set-ISO.cmd does), makes the
     shortcuts and starts the game at the title screen.
3. After that the shortcut (or the exe) goes straight to the title screen. `Setup.cmd` in the
   folder (the exe with `--setup`) opens the Setup screen again, to choose another ISO or make
   the shortcuts again.

Windows shows "Windows protected your PC" the first time a downloaded program without a paid
signing certificate runs; **More info** then **Run anyway** starts it.

## Plan

| Step | What | State |
|---|---|---|
| 1 | This file. | Done |
| 2 | The game finds its own folder: started from elsewhere (a terminal in another folder), it moves to the folder that holds `private` or `Cargo.toml` at or above the exe, else the exe's own folder. Started with no arguments it opens the game at the title screen (the resource viewer needs `--viewer`; every script passes its own flags). | Done |
| 3 | The Setup screen (`setup.rs`): ISO choice, check, shortcuts, Play (the game starts again as a new process with the disc). | Done |
| 4 | Shortcuts and the icon (`win_shell.rs`, `build.rs`): `.lnk` files on the Desktop and in the Start Menu's Programs folder, made with Windows' own shell objects (the `windows` crate, already in Cargo.lock through wgpu); the icon is this build's own art, drawn by `build.rs` from code (the source audit allows no binary files) and put into the exe with the Windows SDK's `rc.exe` (no icon, with a build warning, when `rc.exe` is missing), with the exe's version details; the window takes it at start. | Done |
| 5 | `scripts/package.py`: a windowed release build (the `gui` feature: no console window beside the game, built in `target/gui`), then `private/release/neo-rs-<version>-windows-x64.zip` with the exe, `Setup.cmd`, `assets/`, a player README, LICENSE, the licences of the libraries built in, and an empty `private` folder. Tried by unzipping into an empty folder and going through Setup. | Done |
| 6 | Publishing: a GitHub release with the zip, made only when the user asks. | Done: v0.1.0, 2026-11-28, a pre-release at tag v0.1.0 (commit 2414b3f), the zip built by `package.py --out private/release/v0.1.0` (its SHA-256 matched GitHub's). The gh tool is not installed here, so the user published it on github.com's new-release page, opened with the tag, title, notes (private/release/v0.1.0/notes.md) and pre-release box filled in through the page's query parameters, and attached the zip. |
| Later | A GitHub Actions build that makes the zip for a version tag; an installer (Setup.exe with an uninstaller) if the user wants one. | Not started |

## Making a release

```powershell
python scripts\package.py
```

The first run builds the windowed exe from scratch in `target/gui` (about 15 minutes); later
runs only rebuild what changed. Then unzip the zip into a new empty folder, run the exe, go through Setup and play a little.
Publishing it is the user's call: a GitHub release on BulletTrain222/neo-rs with the zip
attached, its notes saying what changed and that players need their own USA 1.00 ISO.

## Testing switches

- `NEOPETS_SETUP_SHORTCUTS=folder`: Setup's shortcuts go in that folder's `Desktop` and
  `Start Menu` folders instead of the real ones (tests must not touch the player's desktop).
- `NEOPETS_SETUP_PLAY=1`: Setup chooses Play by itself as soon as the ISO checks out.
