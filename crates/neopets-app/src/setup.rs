//! The player setup (docs/RELEASE.md; this build's own feature, the user's request of
//! 2026-11-28): the game's own folder, and the Setup screen that opens when the game has no
//! usable ISO (or with `--setup`). The player chooses their ISO (the Windows file window, or a
//! file dropped on the window); it is checked at once (`Disc::verify_neopets`); Play saves its
//! place in private/iso-path.txt (as Set-ISO.cmd does), makes the chosen shortcuts and starts
//! the game again as a new process, which then opens the disc. Import PS2 saves (or a memory
//! card dropped on the window) copies the original's saves from PCSX2 into empty save slots
//! (import_save.rs; the user's request of 2026-12-06).

use bevy::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The ISO's place (neopets_data::iso_path reads it).
const ISO_FILE: &str = "private/iso-path.txt";

/// The folder the game should work in, given the folder it was started in and the exe's folder
/// (`marked`: a folder that holds `private` or `Cargo.toml`): the start folder when marked,
/// else the first marked folder at or up to three above the exe's (the project folder, for the
/// build in target\release), else the exe's own folder. None: stay where it is.
pub fn game_folder(start: &Path, exe_dir: &Path, marked: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    if marked(start) {
        return None;
    }
    Some(exe_dir.ancestors().take(4).find(|d| marked(d)).unwrap_or(exe_dir).to_path_buf()).filter(|d| d != start)
}

/// A game started from another folder (a terminal elsewhere, a shortcut without its start
/// folder) moves to its own, so it finds its saves, settings and ISO setting (`game_folder`).
pub fn find_game_folder() {
    let marked = |d: &Path| d.join("private").is_dir() || d.join("Cargo.toml").is_file();
    let (Ok(start), Some(exe_dir)) = (std::env::current_dir(), std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf))) else { return };
    if let Some(d) = game_folder(&start, &exe_dir, marked) {
        let _ = std::env::set_current_dir(d);
    }
}

/// The Setup screen's state.
#[derive(Resource)]
struct Setup {
    /// The ISO chosen, and its check (None while it runs).
    iso: Option<PathBuf>,
    check: Option<Result<String, String>>,
    /// The file window is open.
    browsing: bool,
    /// What the threads hand back (the file window's choice, a check's result).
    back: Arc<Mutex<Vec<Back>>>,
    desktop: bool,
    start_menu: bool,
    /// Play's failure, if any.
    message: Option<String>,
    /// The last PS2 save import's report (Err: nothing could be read).
    imported: Option<Result<Vec<String>, String>>,
}

enum Back {
    Picked(Result<Option<PathBuf>, String>),
    Checked(PathBuf, Result<String, String>),
}

impl Setup {
    /// Import the original's saves from `from` (None: every PCSX2 card) into the save file.
    fn import(&mut self, from: Option<PathBuf>) {
        self.imported = Some(crate::import_save::run(from, Path::new(&crate::save_file())));
    }

    /// Check `path` on a thread of its own (the disc's SYSTEM.CNF and boot file).
    fn check(&mut self, path: PathBuf) {
        self.iso = Some(path.clone());
        self.check = None;
        self.message = None;
        let back = self.back.clone();
        std::thread::spawn(move || {
            let result = neopets_data::Disc::open(&path).and_then(|mut d| d.verify_neopets());
            if let Ok(mut b) = back.lock() {
                b.push(Back::Checked(path, result));
            }
        });
    }

    fn ready(&self) -> bool {
        matches!(self.check, Some(Ok(_)))
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
enum SetupButton {
    Browse,
    Desktop,
    StartMenu,
    Import,
    Play,
    Quit,
}

#[derive(Component)]
enum SetupText {
    Path,
    Status,
    Desktop,
    StartMenu,
    Import,
    Message,
}

const BG: Color = Color::srgb(0.02, 0.02, 0.04);
const PANEL: Color = Color::srgb(0.05, 0.06, 0.10);
const EDGE: Color = Color::srgba(1.0, 1.0, 1.0, 0.14);
const GOLD: Color = Color::srgb(0.98, 0.80, 0.35);
const TEXT: Color = Color::srgb(0.92, 0.93, 0.96);
const DIM: Color = Color::srgb(0.60, 0.63, 0.70);
const ACCENT: Color = Color::srgb(0.80, 0.66, 0.40);
const BAD: Color = Color::srgb(0.95, 0.55, 0.48);
const INPUT: Color = Color::srgb(0.03, 0.03, 0.04);
const BUTTON: (Color, Color) = (Color::srgba(0.95, 0.75, 0.25, 0.12), Color::srgba(0.98, 0.80, 0.35, 0.55));
const BUTTON_HOT: (Color, Color) = (Color::srgba(0.95, 0.75, 0.25, 0.38), GOLD);
const BUTTON_OFF: (Color, Color) = (Color::srgba(1.0, 1.0, 1.0, 0.03), Color::srgba(1.0, 1.0, 1.0, 0.14));

fn font(size: f32) -> TextFont {
    TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }
}

/// Run the Setup screen in a window of its own (the game's start-up when it has no usable ISO,
/// or `--setup`); it ends the process, starting the game first when Play is chosen.
pub fn run(render: bevy::render::settings::WgpuSettings) {
    let saved = std::fs::read_to_string(ISO_FILE).ok().map(|t| t.trim().trim_start_matches('\u{feff}').to_string()).filter(|t| !t.is_empty()).map(PathBuf::from);
    let mut setup = Setup { iso: None, check: None, browsing: false, back: Arc::new(Mutex::new(Vec::new())), desktop: true, start_menu: true, message: None, imported: None };
    if let Some(p) = saved {
        setup.check(p);
    }
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window { title: "neo-rs setup".into(), resolution: (760u32, 720u32).into(), visible: !crate::hidden_window(), ..default() }),
                    ..default()
                })
                .set(bevy::render::RenderPlugin { render_creation: render.into(), ..default() }),
        )
        .insert_resource(setup)
        .add_systems(Startup, spawn)
        .add_systems(Update, (crate::win_shell::window_icon, take_back, drops, buttons, keys, show, shot))
        .run();
}

fn spawn(mut commands: Commands) {
    commands.spawn((Camera2d, Camera { clear_color: ClearColorConfig::Custom(BG), ..default() }));
    let folder = std::env::current_dir().map(|d| d.display().to_string()).unwrap_or_default();
    commands
        .spawn(Node { width: percent(100), height: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
        .with_children(|root| {
            root.spawn((
                Node { width: px(680), flex_direction: FlexDirection::Column, row_gap: px(8), padding: UiRect::all(px(24)), border: UiRect::all(px(1)), ..default() },
                BackgroundColor(PANEL),
                BorderColor::all(EDGE),
            ))
            .with_children(|p| {
                p.spawn((Text::new("neo-rs setup"), font(26.0), TextColor(GOLD)));
                p.spawn((Text::new("Neopets: The Darkest Faerie, played from an ISO image of your own game disc."), font(14.0), TextColor(DIM)));
                heading(p, "YOUR DISC IMAGE");
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn((Node { flex_grow: 1.0, min_height: px(30), padding: UiRect::axes(px(10), px(5)), border: UiRect::all(px(1)), align_items: AlignItems::Center, ..default() }, BackgroundColor(INPUT), BorderColor::all(EDGE)))
                        .with_children(|b| {
                            b.spawn((Text::default(), font(14.0), TextColor(TEXT), SetupText::Path));
                        });
                    button(r, "Browse...", SetupButton::Browse, 130.0);
                });
                p.spawn((Text::default(), font(14.0), TextColor(DIM), SetupText::Status));
                p.spawn((Text::new("Choose the .iso image of your own USA disc (version 1.00), or drop it onto this window. It is read where it is: nothing is copied or changed."), font(13.0), TextColor(DIM)));
                heading(p, "SHORTCUTS");
                for (label, which, text) in [("Desktop shortcut", SetupButton::Desktop, SetupText::Desktop), ("Start Menu shortcut", SetupButton::StartMenu, SetupText::StartMenu)] {
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn(Node { width: px(220), height: px(28), align_items: AlignItems::Center, ..default() }).with_children(|l| {
                            l.spawn((Text::new(label), font(15.0), TextColor(TEXT)));
                        });
                        r.spawn((
                            Button,
                            Node { width: px(90), height: px(28), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(1)), ..default() },
                            BackgroundColor(BUTTON.0),
                            BorderColor::all(BUTTON.1),
                            which,
                        ))
                        .with_children(|b| {
                            b.spawn((Text::default(), font(15.0), TextColor(GOLD), text));
                        });
                    });
                }
                heading(p, "SAVES FROM YOUR PS2 EMULATOR");
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    button(r, "Import PS2 saves", SetupButton::Import, 200.0);
                    r.spawn((Text::new("Copies your saves from PCSX2's memory cards into empty save slots; none is written over. Or drop a card (.ps2) here."), font(13.0), TextColor(DIM), Node { flex_shrink: 1.0, ..default() }));
                });
                p.spawn((Text::default(), font(13.0), TextColor(DIM), SetupText::Import));
                p.spawn((Text::new(format!("Your saves and settings are kept in {folder}{}private.", std::path::MAIN_SEPARATOR)), font(13.0), TextColor(DIM), Node { margin: UiRect::top(px(6)), ..default() }));
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), margin: UiRect::top(px(14)), ..default() }).with_children(|r| {
                    button(r, "Play", SetupButton::Play, 160.0);
                    button(r, "Quit", SetupButton::Quit, 120.0);
                });
                p.spawn((Text::default(), font(14.0), TextColor(BAD), SetupText::Message));
            });
        });
}

fn heading(p: &mut ChildSpawnerCommands, text: &str) {
    p.spawn((Text::new(text), font(12.0), TextColor(ACCENT), Node { margin: UiRect::top(px(12)), ..default() }));
}

fn button(p: &mut ChildSpawnerCommands, text: &str, which: SetupButton, width: f32) {
    p.spawn((
        Button,
        Node { width: px(width), height: px(32), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(px(1)), ..default() },
        BackgroundColor(BUTTON.0),
        BorderColor::all(BUTTON.1),
        which,
    ))
    .with_children(|b| {
        b.spawn((Text::new(text), font(16.0), TextColor(GOLD)));
    });
}

/// What the threads handed back: a file chosen is checked; a check's result is shown (when it is
/// still the ISO chosen).
fn take_back(mut setup: ResMut<Setup>) {
    let back: Vec<Back> = setup.back.lock().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default();
    for b in back {
        match b {
            Back::Picked(r) => {
                setup.browsing = false;
                match r {
                    Ok(Some(p)) => setup.check(p),
                    Ok(None) => {}
                    Err(e) => setup.message = Some(format!("The file window did not open: {e}")),
                }
            }
            Back::Checked(p, r) => {
                if setup.iso.as_ref() == Some(&p) {
                    setup.check = Some(r);
                }
            }
        }
    }
}

/// A file dropped onto the window is checked as the ISO; a memory card (a `.ps2` file or a
/// folder card) or a `savegame.01` has its saves imported instead.
fn drops(mut dropped: MessageReader<bevy::window::FileDragAndDrop>, mut setup: ResMut<Setup>) {
    for d in dropped.read() {
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = d {
            let card = path_buf.is_dir() || path_buf.extension().is_some_and(|x| x.eq_ignore_ascii_case("ps2")) || path_buf.file_name().is_some_and(|n| n.eq_ignore_ascii_case("savegame.01"));
            if card {
                setup.import(Some(path_buf.clone()));
            } else {
                setup.check(path_buf.clone());
            }
        }
    }
}

fn buttons(mut presses: Query<(&Interaction, &SetupButton), Changed<Interaction>>, mut setup: ResMut<Setup>, mut exit: MessageWriter<AppExit>) {
    for (i, b) in &mut presses {
        if *i != Interaction::Pressed {
            continue;
        }
        match b {
            SetupButton::Browse => browse(&mut setup),
            SetupButton::Desktop => setup.desktop = !setup.desktop,
            SetupButton::StartMenu => setup.start_menu = !setup.start_menu,
            SetupButton::Import => setup.import(None),
            SetupButton::Play => play(&mut setup, &mut exit),
            SetupButton::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}

/// Enter plays (once the disc checks out), Esc quits. NEOPETS_SETUP_PLAY=1 (diagnostic) plays as
/// soon as the disc checks out, once.
fn keys(keys: Res<ButtonInput<KeyCode>>, mut setup: ResMut<Setup>, mut exit: MessageWriter<AppExit>, mut auto: Local<bool>) {
    let auto_play = !*auto && setup.ready() && std::env::var_os("NEOPETS_SETUP_PLAY").is_some();
    if auto_play {
        *auto = true;
    }
    if keys.just_pressed(KeyCode::Enter) || auto_play {
        play(&mut setup, &mut exit);
    } else if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn browse(setup: &mut Setup) {
    if setup.browsing {
        return;
    }
    setup.browsing = true;
    let start = setup.iso.as_ref().and_then(|p| p.parent().map(Path::to_path_buf));
    let back = setup.back.clone();
    std::thread::spawn(move || {
        let r = crate::win_shell::pick_iso(start.as_deref());
        if let Ok(mut b) = back.lock() {
            b.push(Back::Picked(r));
        }
    });
}

/// Save the ISO's place, make the shortcuts chosen, and start the game at its title screen.
fn play(setup: &mut Setup, exit: &mut MessageWriter<AppExit>) {
    let Some(iso) = setup.iso.clone().filter(|_| setup.ready()) else { return };
    let iso = std::path::absolute(&iso).unwrap_or(iso);
    let saved = std::fs::create_dir_all("private").and_then(|()| std::fs::write(ISO_FILE, iso.display().to_string()));
    if let Err(e) = saved {
        setup.message = Some(format!("Could not save the ISO's place in {ISO_FILE}: {e}"));
        return;
    }
    let (Ok(exe), Ok(folder)) = (std::env::current_exe(), std::env::current_dir()) else {
        setup.message = Some("Could not find the game's own program.".into());
        return;
    };
    let mut problems = Vec::new();
    // NEOPETS_SETUP_SHORTCUTS=folder (diagnostic): the shortcuts go in its Desktop and Start Menu
    // folders instead of the real ones (for tests that must not touch the player's desktop).
    let folders = match std::env::var_os("NEOPETS_SETUP_SHORTCUTS").map(PathBuf::from) {
        Some(d) => ["Desktop", "Start Menu"].map(|n| {
            let at = d.join(n);
            std::fs::create_dir_all(&at).map(|()| at).map_err(|e| e.to_string())
        }),
        None => crate::win_shell::shortcut_folders(),
    };
    for ((want, name), dir) in [(setup.desktop, "Desktop"), (setup.start_menu, "Start Menu")].into_iter().zip(folders) {
        if !want {
            continue;
        }
        match dir.and_then(|d| crate::win_shell::make_shortcut(&d, &exe, &folder)) {
            Ok(at) => info!("setup: shortcut {}", at.display()),
            Err(e) => problems.push(format!("{name} shortcut: {e}")),
        }
    }
    match std::process::Command::new(&exe).args(["--play", "--title"]).current_dir(&folder).spawn() {
        Ok(_) => {
            if !problems.is_empty() {
                warn!("setup: {}", problems.join("; "));
            }
            exit.write(AppExit::Success);
        }
        Err(e) => setup.message = Some(format!("The ISO is saved, but the game did not start: {e}")),
    }
}

/// NEOPETS_SETUP_SHOT=png (diagnostic): the Setup screen captured after 3 s, then closed; with
/// NEOPETS_SETUP_IMPORT (a card's path, or empty for every PCSX2 card) Import runs first.
fn shot(mut commands: Commands, time: Res<Time<Real>>, mut setup: ResMut<Setup>, mut step: Local<u8>, mut exit: MessageWriter<AppExit>) {
    use bevy::render::view::screenshot::{save_to_disk, Screenshot};
    let Some(path) = std::env::var_os("NEOPETS_SETUP_SHOT") else { return };
    let t = time.elapsed_secs();
    if *step == 0 {
        *step = 1;
        if let Some(from) = std::env::var_os("NEOPETS_SETUP_IMPORT") {
            setup.import((!from.is_empty()).then(|| PathBuf::from(from)));
        }
    } else if *step == 1 && t >= 3.0 {
        *step = 2;
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(PathBuf::from(path)));
    } else if *step == 2 && t >= 5.0 {
        exit.write(AppExit::Success);
    }
}

#[allow(clippy::type_complexity)]
fn show(setup: Res<Setup>, mut texts: Query<(&SetupText, &mut Text, &mut TextColor)>, mut looks: Query<(&SetupButton, &Interaction, &mut BackgroundColor, &mut BorderColor)>) {
    for (t, mut text, mut colour) in &mut texts {
        let (want, c) = match t {
            SetupText::Path => (setup.iso.as_ref().map_or("No disc image chosen yet".into(), |p| p.display().to_string()), if setup.iso.is_some() { TEXT } else { DIM }),
            SetupText::Status => match (&setup.iso, &setup.check) {
                (None, _) if setup.browsing => ("Choose the file in the window that opened.".into(), DIM),
                (None, _) => ("Choose your ISO to start.".into(), DIM),
                (Some(_), None) => ("Checking the disc image...".into(), DIM),
                (Some(_), Some(Ok(_))) => ("Disc found: Neopets: The Darkest Faerie, USA, version 1.00 (SCUS-97367). Ready to play.".into(), GOLD),
                (Some(_), Some(Err(e))) => (format!("This file cannot be used: {e}"), BAD),
            },
            SetupText::Desktop => ((if setup.desktop { "On" } else { "Off" }).into(), GOLD),
            SetupText::StartMenu => ((if setup.start_menu { "On" } else { "Off" }).into(), GOLD),
            SetupText::Import => match &setup.imported {
                None => (String::new(), DIM),
                Some(Ok(lines)) => (lines.join("
"), GOLD),
                Some(Err(e)) => (e.clone(), BAD),
            },
            SetupText::Message => (setup.message.clone().unwrap_or_default(), BAD),
        };
        if text.0 != want {
            text.0 = want;
        }
        if colour.0 != c {
            colour.0 = c;
        }
    }
    for (b, i, mut bg, mut edge) in &mut looks {
        let off = (*b == SetupButton::Play && !setup.ready()) || (*b == SetupButton::Browse && setup.browsing);
        let (f, e) = if off {
            BUTTON_OFF
        } else if *i != Interaction::None {
            BUTTON_HOT
        } else {
            BUTTON
        };
        if bg.0 != f {
            bg.0 = f;
        }
        let e = BorderColor::all(e);
        if *edge != e {
            *edge = e;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_works_in_its_own_folder() {
        let p = |s: &str| PathBuf::from(s);
        let marked = |want: &'static [&'static str]| move |d: &Path| want.iter().any(|w| d == Path::new(w));
        // Started in a marked folder (the project, a release folder): it stays.
        assert_eq!(game_folder(&p("/proj"), &p("/proj/target/release"), marked(&["/proj"])), None);
        // The project's build started from elsewhere: the project folder above the exe.
        assert_eq!(game_folder(&p("/home"), &p("/proj/target/release"), marked(&["/proj"])), Some(p("/proj")));
        // A release folder started from elsewhere: the exe's own folder, marked or not yet.
        assert_eq!(game_folder(&p("/home"), &p("/games/neo-rs"), marked(&["/games/neo-rs"])), Some(p("/games/neo-rs")));
        assert_eq!(game_folder(&p("/home"), &p("/games/neo-rs"), marked(&[])), Some(p("/games/neo-rs")));
        // Already in the exe's folder (a first double-click): nothing to do.
        assert_eq!(game_folder(&p("/games/neo-rs"), &p("/games/neo-rs"), marked(&[])), None);
    }
}
