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
| 5 | `scripts/package.py`: a windowed release build (the `gui` feature: no console window beside the game, built in `target/gui`), then `private/release/neo-rs-<version>-windows-x64.zip` with the exe, `Setup.cmd`, `assets/`, `templates/` (the level editor's templates, part 80), a player README, LICENSE, the licences of the libraries built in, and an empty `private` folder. Tried by unzipping into an empty folder and going through Setup. | Done |
| 6 | Publishing: a GitHub release with the zip, made only when the user asks. | Done: v0.1.0, 2026-11-28, a pre-release at tag v0.1.0 (commit 2414b3f), the zip built by `package.py --out private/release/v0.1.0` (its SHA-256 matched GitHub's). The gh tool is not installed here, so the user published it on github.com's new-release page, opened with the tag, title, notes (private/release/v0.1.0/notes.md) and pre-release box filled in through the page's query parameters, and attached the zip. |
| 7 | The second release. | v0.2.0, 2026-12-01, a pre-release at tag v0.2.0: the research updates of 2026-11-28, the mod manager with the input display, the speedrun timer and Extra save slots, bug reports 177 to 216 and online co-op talks; the zip built by `package.py --out private/release/v0.2.0`, published by the user. |
| 8 | The third release. | v0.3.0, 2026-12-03, a pre-release at tag v0.3.0: user reports 217 to 277, every scripted scene compared with its spec, what changes on the spot in every level, Cogham's raid, enemies sliding along walls, LT facing, F9's emulator memory card; the zip built by `package.py --out private/release/v0.3.0`. |
| 9 | A Linux build (docs/LINUX.md; the user's request of 2026-12-07): made on Windows with `scripts/build_linux.py`, packed by `package.py --linux` as `neo-rs-<version>-linux-x64.tar.gz` (the program, `setup.sh`, a Linux README saying it is not tested yet, the Linux build's licences). | Built and packed; not run on Linux, so not published |
| 10 | The fourth release. | v0.4.0, 2026-12-11, a pre-release at tag v0.4.0: user reports 278 to 415, the spec catch-up passes, the depth haze, Dev mode, co-op difficulty, Whinny riding and races, readable signs, saves from and to PCSX2, and the level editor with its AI tools; the zip built by `package.py --out private/release/v0.4.0`, notes in private/release/v0.4.0/notes.md; published by the user the same day (the download's SHA-256 matched the local zip's). | Done |
| 11 | The fifth release. | v0.5.0, 2026-12-21, a pre-release at tag v0.5.0: user reports 416 to 466, an Easy difficulty, the strafe lock-on and Play as mods, the Crokabek Shoot, online text chat and a long round of online co-op fixes, split screen sound, less input lag, the enemy audit, and editor parts 72, 86, 110 and 126; the zip built by `package.py --out private/release/v0.5.0`, notes in private/release/v0.5.0/notes.md. | Done: published 2026-12-21, the public download matches the zip |
| Later | A GitHub Actions build that makes the zip for a version tag; an installer (Setup.exe with an uninstaller) if the user wants one. | Not started |

## Making a release

Releases will be made again (the user's word, 2026-11-28). The steps, as v0.1.0 was made:

1. **Version.** Raise `version` in the workspace `Cargo.toml` (`[workspace.package]`): it names
   the zip (`neo-rs-<version>-windows-x64.zip`) and goes into the exe's version details
   (build.rs). Use the next number: 0.1.1 for fixes, 0.2.0 for new features.
2. **Check and commit.** Check.cmd passes; record the release in docs/STATUS.md; commit, so the
   zip's README names a clean build (`build <hash>`, not `<hash>+changes`).
3. **Build the zip** into a folder of its own:
   ```powershell
   python scripts\package.py --out private/release/vX.Y.Z
   ```
   (A zip open in File Explorer is locked, which is why each version gets its own folder.) The
   first run on a computer builds the windowed exe from scratch in `target/gui` (about 15
   minutes); later runs only rebuild what changed.
   The script puts a neutral folder in place of the builder's own user folder in the exe (Rust
   writes the libraries' source paths into it), and stops if the exe still names it.
4. **Try it as a player** (the user may want to try it first; ask): unzip into a new empty
   folder under `private/release/`, start the exe from another folder (Setup must open with no
   ISO, its saves line naming the release folder), then Play with the switches below so no
   shortcut lands on the real Desktop, then start the game from the test shortcut. The exe's
   header must say windowed (PE subsystem 2). Delete the test folders afterwards.
5. **Push and tag** from the clone `..\neopets-rust-github`:
   ```bash
   git -C neopets-rust-github pull --ff-only ../neopets-rust master
   git -C neopets-rust-github -c user.name=BulletTrain222 -c user.email=241137747+BulletTrain222@users.noreply.github.com tag -a vX.Y.Z -m "neo-rs X.Y.Z"
   git -C neopets-rust-github push origin master
   git -C neopets-rust-github push origin vX.Y.Z
   ```
6. **Notes.** Write `private/release/vX.Y.Z/notes.md`: what changed since the last release
   first (from docs/STATUS.md), then the v0.1.0 notes' sections (what you need, how to play,
   what is in the build, known gaps, the trademark notice). v0.1.0's are on its release page (the API's `body`) and in
   `private/release/v0.1.0/notes.md` on the computer that made it.
7. **Publish** (the user does this; it needs their GitHub sign-in, and the gh tool is not
   installed here). Give them github.com's new-release page with everything filled in through
   its query parameters, built like this:
   ```python
   import urllib.parse
   body = open('private/release/vX.Y.Z/notes.md', encoding='utf-8').read()
   q = urllib.parse.urlencode({'tag': 'vX.Y.Z', 'title': 'neo-rs X.Y.Z', 'body': body, 'prerelease': '1'})
   print('https://github.com/BulletTrain222/neo-rs/releases/new?' + q)
   ```
   They open it in their own browser (where they are signed in), drag the zip onto "Attach
   binaries by dropping them here", wait for the upload, and press Publish release. Show them
   the zip in File Explorer first. Leave `prerelease` at 1 while the project is experimental.
8. **Check it** without signing in: the public API lists it
   (`https://api.github.com/repos/BulletTrain222/neo-rs/releases`), the download link
   (`.../releases/download/vX.Y.Z/neo-rs-X.Y.Z-windows-x64.zip`) answers 200 with the zip's
   size (it took about 40 seconds after publishing), and the SHA-256 shown under the release's
   Assets matches the local zip's. Then mark the release in the Plan table above.

## Testing switches

- `NEOPETS_SETUP_SHORTCUTS=folder`: Setup's shortcuts go in that folder's `Desktop` and
  `Start Menu` folders instead of the real ones (tests must not touch the player's desktop).
- `NEOPETS_SETUP_PLAY=1`: Setup chooses Play by itself as soon as the ISO checks out.
