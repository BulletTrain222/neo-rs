//! The player setup (docs/RELEASE.md; this build's own feature, the user's request of
//! 2026-11-28): the game's own folder, and the Setup screen that opens when the game has no
//! usable ISO (or with `--setup`). The player chooses their ISO (the Windows file window, or a
//! file dropped on the window); it is checked at once (`Disc::verify_neopets`); Play saves its
//! place in private/iso-path.txt (as Set-ISO.cmd does), makes the chosen shortcuts and starts
//! the game again as a new process, which then opens the disc. Import PS2 saves (or a memory
//! card dropped on the window) copies the original's saves from PCSX2 into empty save slots
//! (import_save.rs; the user's request of 2026-12-06). Export to PS2 opens a panel where the
//! player puts saves of theirs in the four slots of PCSX2's card (export_save.rs; the user's
//! request of 2026-12-07).

use crate::export_save::{self, Pick};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use neopets_sim::save::Slot;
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
    /// The export panel, while it is open.
    export: Option<Export>,
}

enum Back {
    Picked(Result<Option<PathBuf>, String>),
    Checked(PathBuf, Result<String, String>),
    /// The export's card window's choice.
    Card(Result<Option<PathBuf>, String>),
}

/// The export panel's state (export_save.rs).
struct Export {
    /// The card, and where it came from ("PCSX2's slot 1", "the card you chose").
    card: Option<(PathBuf, String)>,
    view: Result<export_save::CardView, String>,
    /// The disc's world ids (each save is checked against them).
    ids: Result<Vec<u32>, String>,
    /// This build's saves in use: their slot here, the save as it goes on the card (or why it
    /// cannot), and the save as it is.
    mine: Vec<(usize, Result<Slot, &'static str>, Slot)>,
    /// The save picked to place (an index of `mine`).
    chosen: Option<usize>,
    /// What each card slot will hold: None, what it holds now; Some(k), mine[k].
    plan: [Option<usize>; export_save::CARD_SLOTS],
    report: Option<Result<Vec<String>, String>>,
    /// The card window is open.
    browsing: bool,
    /// Bumped at each change, so the lists are drawn again.
    rev: u32,
}

impl Export {
    fn new(iso: Option<PathBuf>, card: Option<(PathBuf, String)>) -> Export {
        let ids = match iso {
            Some(p) => export_save::world_ids(&p),
            None => Err("Choose your disc image first: each save is checked against the PS2 game's places on it.".into()),
        };
        let mut e = Export { card, view: Err(String::new()), ids, mine: Vec::new(), chosen: None, plan: [None; export_save::CARD_SLOTS], report: None, browsing: false, rev: 0 };
        e.reload();
        e
    }

    /// The card and this build's saves read again; nothing placed.
    fn reload(&mut self) {
        self.view = match &self.card {
            Some((p, _)) => export_save::read_card(p),
            None => Err("PCSX2's memory card folder was not found. Choose a card, or drop one (.ps2) onto this window.".into()),
        };
        let ids = self.ids.as_ref().ok();
        self.mine = crate::read_save(&crate::save_file())
            .map(|f| f.slots.into_iter().enumerate().filter(|(_, s)| !s.is_empty()).map(|(k, s)| (k, ids.map_or(Err(""), |ids| export_save::for_card(&s, ids)), s)).collect())
            .unwrap_or_default();
        self.chosen = None;
        self.plan = [None; export_save::CARD_SLOTS];
        self.rev += 1;
    }

    fn picks(&self) -> Vec<Pick> {
        self.plan.iter().enumerate().filter_map(|(c, p)| {
            let (mine, slot, _) = self.mine.get((*p)?)?;
            Some(Pick { card: c, mine: *mine, slot: slot.clone().ok()? })
        }).collect()
    }

    fn ready(&self) -> bool {
        self.view.is_ok() && !self.picks().is_empty()
    }

    /// A save of `mine` clicked: picked to place, or let go.
    fn click_mine(&mut self, k: usize) {
        if self.mine.get(k).is_some_and(|m| m.1.is_ok()) {
            self.chosen = if self.chosen == Some(k) { None } else { Some(k) };
            self.rev += 1;
        }
    }

    /// A card slot clicked: the save picked goes there (from any other slot it was put in), or
    /// with none picked the slot goes back to what it holds now.
    fn click_card(&mut self, c: usize) {
        if self.view.is_err() || c >= self.plan.len() {
            return;
        }
        match self.chosen.take() {
            Some(k) => {
                self.plan.iter_mut().filter(|p| **p == Some(k)).for_each(|p| *p = None);
                self.plan[c] = Some(k);
            }
            None => self.plan[c] = None,
        }
        self.report = None;
        self.rev += 1;
    }

    fn write(&mut self) {
        let (Some((path, _)), true) = (self.card.clone(), self.ready()) else { return };
        let report = export_save::write(&path, &self.picks(), Path::new(&crate::save_file()));
        self.reload();
        self.report = Some(report);
    }

    /// Use the card at `path` instead.
    fn use_card(&mut self, path: PathBuf) {
        self.card = Some((path, "the card you chose".into()));
        self.report = None;
        self.reload();
    }
}

impl Setup {
    /// Import the original's saves from `from` (None: every PCSX2 card) into the save file.
    fn import(&mut self, from: Option<PathBuf>) {
        self.imported = Some(crate::import_save::run(from, Path::new(&crate::save_file())));
    }

    /// Open the export panel on PCSX2's card in slot 1 (NEOPETS_SETUP_CARD, diagnostic: that card,
    /// so a test never touches the player's).
    fn open_export(&mut self) {
        let card = match crate::envs::var_os("NEOPETS_SETUP_CARD") {
            Some(p) => Some((PathBuf::from(p), "the test card".into())),
            None => export_save::pcsx2_slot1(),
        };
        self.export = Some(Export::new(self.iso.clone().filter(|_| self.ready()), card));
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
    Export,
    ExportCard,
    ExportWrite,
    ExportBack,
}

/// A row of the export panel's lists: one of the player's saves (an index of `Export::mine`), or
/// one of the card's slots.
#[derive(Component, Clone, Copy, PartialEq)]
enum ExportRow {
    Mine(usize),
    Card(usize),
}

/// A row's own colours (a hovered row that can be clicked gets the gold edge).
#[derive(Component)]
struct RowLook {
    edge: Color,
    live: bool,
}

/// The export panel's two lists (their rows are drawn again at each change).
#[derive(Component, Clone, Copy, PartialEq)]
enum ExportList {
    Mine,
    Card,
}

/// The main panel and the export panel: one shows at a time.
#[derive(Component, Clone, Copy, PartialEq)]
enum Panel {
    Main,
    Export,
}

#[derive(Component)]
enum SetupText {
    Path,
    Status,
    Desktop,
    StartMenu,
    Import,
    Message,
    ExportPath,
    ExportCardLine,
    ExportHint,
    ExportReport,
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
    let mut setup = Setup { iso: None, check: None, browsing: false, back: Arc::new(Mutex::new(Vec::new())), desktop: true, start_menu: true, message: None, imported: None, export: None };
    if let Some(p) = saved {
        setup.check(p);
    }
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window { title: "neo-rs setup".into(), name: crate::win_shell::window_name(), resolution: (760u32, 780u32).into(), visible: !crate::hidden_window(), ..default() }),
                    ..default()
                })
                .set(bevy::render::RenderPlugin { render_creation: render.into(), ..default() }),
        )
        .insert_resource(setup)
        .add_systems(Startup, spawn)
        .add_systems(Update, (crate::win_shell::window_icon, take_back, drops, buttons, rows, keys, show, export_lists, row_looks, scroll_lists, shot))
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
                Panel::Main,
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
                let menu = format!("{} shortcut", crate::win_shell::MENU_NAME);
                for (label, which, text) in [("Desktop shortcut", SetupButton::Desktop, SetupText::Desktop), (menu.as_str(), SetupButton::StartMenu, SetupText::StartMenu)] {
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
                heading(p, "PS2 SAVES");
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    button(r, "Import PS2 saves", SetupButton::Import, 200.0);
                    r.spawn((Text::new("Copies your saves from PCSX2's memory cards into empty save slots; none is written over. Or drop a card (.ps2) here."), font(13.0), TextColor(DIM), Node { flex_shrink: 1.0, ..default() }));
                });
                p.spawn((Text::default(), font(13.0), TextColor(DIM), SetupText::Import));
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    button(r, "Export to PS2", SetupButton::Export, 200.0);
                    r.spawn((Text::new("Puts saves you choose on PCSX2's memory card in slot 1, so you can go on in the PS2 game."), font(13.0), TextColor(DIM), Node { flex_shrink: 1.0, ..default() }));
                });
                p.spawn((Text::new(format!("Your saves and settings are kept in {folder}{}private.", std::path::MAIN_SEPARATOR)), font(13.0), TextColor(DIM), Node { margin: UiRect::top(px(6)), ..default() }));
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), margin: UiRect::top(px(14)), ..default() }).with_children(|r| {
                    button(r, "Play", SetupButton::Play, 160.0);
                    button(r, "Quit", SetupButton::Quit, 120.0);
                });
                p.spawn((Text::default(), font(14.0), TextColor(BAD), SetupText::Message));
            });
            root.spawn((
                Node { width: px(680), flex_direction: FlexDirection::Column, row_gap: px(8), padding: UiRect::all(px(24)), border: UiRect::all(px(1)), display: Display::None, ..default() },
                BackgroundColor(PANEL),
                BorderColor::all(EDGE),
                Panel::Export,
            ))
            .with_children(|p| {
                p.spawn((Text::new("Put your saves on a PS2 memory card"), font(24.0), TextColor(GOLD)));
                p.spawn((Text::new("The PS2 game reads the card in slot 1 and keeps four saves on it. Choose which of your saves goes in which slot: the card's other saves, and other games' saves, stay as they are, and the card as it is now is kept first."), font(13.0), TextColor(DIM)));
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(10), align_items: AlignItems::Center, margin: UiRect::top(px(6)), ..default() }).with_children(|r| {
                    r.spawn((Node { flex_grow: 1.0, flex_shrink: 1.0, min_height: px(30), padding: UiRect::axes(px(10), px(5)), border: UiRect::all(px(1)), align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() }, BackgroundColor(INPUT), BorderColor::all(EDGE)))
                        .with_children(|b| {
                            b.spawn((Text::default(), font(13.0), TextColor(TEXT), SetupText::ExportPath));
                        });
                    button(r, "Choose card...", SetupButton::ExportCard, 150.0);
                });
                p.spawn((Text::default(), font(13.0), TextColor(DIM), SetupText::ExportCardLine));
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(16), ..default() }).with_children(|r| {
                    for (title, list) in [("YOUR SAVES", ExportList::Mine), ("THE CARD'S FOUR SLOTS", ExportList::Card)] {
                        r.spawn(Node { width: px(308), flex_direction: FlexDirection::Column, row_gap: px(6), ..default() }).with_children(|c| {
                            heading(c, title);
                            c.spawn((
                                Node { flex_direction: FlexDirection::Column, row_gap: px(4), max_height: px(290), overflow: Overflow::scroll_y(), ..default() },
                                ScrollPosition::default(),
                                RelativeCursorPosition::default(),
                                list,
                            ));
                        });
                    }
                });
                p.spawn((Text::default(), font(13.0), TextColor(DIM), SetupText::ExportHint, Node { margin: UiRect::top(px(4)), ..default() }));
                p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(12), margin: UiRect::top(px(6)), ..default() }).with_children(|r| {
                    button(r, "Write to card", SetupButton::ExportWrite, 180.0);
                    button(r, "Back", SetupButton::ExportBack, 120.0);
                });
                p.spawn((Text::default(), font(13.0), TextColor(GOLD), SetupText::ExportReport));
            });
        });
}

/// The export panel's lists drawn again when it changes.
fn export_lists(mut commands: Commands, setup: Res<Setup>, lists: Query<(Entity, &ExportList)>, mut drawn: Local<Option<u32>>) {
    let Some(e) = &setup.export else {
        *drawn = None;
        return;
    };
    if *drawn == Some(e.rev) {
        return;
    }
    *drawn = Some(e.rev);
    for (list, which) in &lists {
        commands.entity(list).despawn_children();
        commands.entity(list).with_children(|l| match which {
            ExportList::Mine => {
                if e.mine.is_empty() {
                    l.spawn((Text::new("You have no saves yet."), font(13.0), TextColor(DIM)));
                }
                for (k, (slot, card, raw)) in e.mine.iter().enumerate() {
                    let placed = e.plan.iter().position(|p| *p == Some(k));
                    let note = match (card, placed) {
                        (Err(why), _) if !why.is_empty() => Some((format!("Cannot go: {why}"), BAD)),
                        (_, Some(c)) => Some((format!("Goes in card slot {}", c + 1), GOLD)),
                        _ => None,
                    };
                    let look = if e.chosen == Some(k) { BUTTON_HOT } else if card.is_ok() { BUTTON } else { BUTTON_OFF };
                    let colour = if card.is_ok() { TEXT } else { DIM };
                    row(l, ExportRow::Mine(k), look, card.is_ok(), &format!("{}   {}", slot + 1, export_save::place(raw)), colour, &export_save::date(raw), note);
                }
            }
            ExportList::Card => {
                let slots = e.view.as_ref().map(|v| v.slots.clone()).unwrap_or_default();
                for (c, own) in slots.iter().enumerate() {
                    let (text, when, colour, note) = match e.plan[c].and_then(|k| e.mine.get(k)) {
                        Some((slot, _, raw)) => {
                            let note = if own.is_empty() { format!("Your save slot {}", slot + 1) } else { format!("Your save slot {}; replaces {}", slot + 1, export_save::label(own)) };
                            (format!("{}   {}", c + 1, export_save::place(raw)), export_save::date(raw), GOLD, Some((note, GOLD)))
                        }
                        None => (format!("{}   {}", c + 1, export_save::place(own)), export_save::date(own), if own.is_empty() { DIM } else { TEXT }, None),
                    };
                    let look = if e.plan[c].is_some() { BUTTON_HOT } else { BUTTON };
                    row(l, ExportRow::Card(c), look, true, &text, colour, &when, note);
                }
            }
        });
    }
}

/// One row of the export panel's lists: its slot and place, the save's date below, then a note.
#[allow(clippy::too_many_arguments)]
fn row(l: &mut ChildSpawnerCommands, which: ExportRow, look: (Color, Color), live: bool, text: &str, colour: Color, when: &str, note: Option<(String, Color)>) {
    l.spawn((
        Button,
        Node { width: percent(100), min_height: px(30), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, padding: UiRect::axes(px(10), px(4)), border: UiRect::all(px(1)), flex_shrink: 0.0, ..default() },
        BackgroundColor(look.0),
        BorderColor::all(look.1),
        RowLook { edge: look.1, live },
        which,
    ))
    .with_children(|b| {
        b.spawn((Text::new(text), font(14.0), TextColor(colour)));
        if !when.is_empty() {
            b.spawn((Text::new(format!("    {when}")), font(12.0), TextColor(DIM)));
        }
        if let Some((n, c)) = note {
            b.spawn((Text::new(n), font(12.0), TextColor(c)));
        }
    });
}

/// A row that can be clicked gets the gold edge while the pointer is on it.
fn row_looks(mut looks: Query<(&Interaction, &RowLook, &mut BorderColor), Changed<Interaction>>) {
    for (i, look, mut edge) in &mut looks {
        let e = BorderColor::all(if look.live && *i != Interaction::None { GOLD } else { look.edge });
        if *edge != e {
            *edge = e;
        }
    }
}

/// The mouse wheel scrolls the list under the pointer.
fn scroll_lists(scroll: Res<AccumulatedMouseScroll>, mut lists: Query<(&RelativeCursorPosition, &mut ScrollPosition), With<ExportList>>) {
    if scroll.delta.y == 0.0 {
        return;
    }
    let step = if scroll.unit == MouseScrollUnit::Line { 34.0 } else { 1.0 };
    for (cursor, mut at) in &mut lists {
        if cursor.cursor_over() {
            at.y = (at.y - scroll.delta.y * step).max(0.0);
        }
    }
}

/// The export panel's rows clicked.
fn rows(presses: Query<(&Interaction, &ExportRow), Changed<Interaction>>, mut setup: ResMut<Setup>) {
    for (i, r) in &presses {
        if *i != Interaction::Pressed {
            continue;
        }
        let Some(e) = setup.export.as_mut() else { return };
        match *r {
            ExportRow::Mine(k) => e.click_mine(k),
            ExportRow::Card(c) => e.click_card(c),
        }
    }
}

/// The export's card window (on a thread of its own, as the ISO's is).
fn browse_card(setup: &mut Setup) {
    let Some(e) = setup.export.as_mut().filter(|e| !e.browsing) else { return };
    e.browsing = true;
    let start = e.card.as_ref().and_then(|(p, _)| p.parent().map(Path::to_path_buf));
    let back = setup.back.clone();
    std::thread::spawn(move || {
        let r = crate::win_shell::pick_card(start.as_deref());
        if let Ok(mut b) = back.lock() {
            b.push(Back::Card(r));
        }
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
            Back::Card(r) => {
                if let Some(e) = setup.export.as_mut() {
                    e.browsing = false;
                    match r {
                        Ok(Some(p)) => e.use_card(p),
                        Ok(None) => {}
                        Err(err) => e.report = Some(Err(format!("The file window did not open: {err}"))),
                    }
                }
            }
        }
    }
}

/// A file dropped onto the window is checked as the ISO; a memory card (a `.ps2` file or a
/// folder card) or a `savegame.01` has its saves imported instead. With the export panel open, a
/// card dropped is the card the saves go on.
fn drops(mut dropped: MessageReader<bevy::window::FileDragAndDrop>, mut setup: ResMut<Setup>) {
    for d in dropped.read() {
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = d {
            let card = path_buf.is_dir() || path_buf.extension().is_some_and(|x| x.eq_ignore_ascii_case("ps2")) || path_buf.file_name().is_some_and(|n| n.eq_ignore_ascii_case("savegame.01"));
            if let Some(e) = setup.export.as_mut() {
                if path_buf.is_dir() || path_buf.extension().is_some_and(|x| x.eq_ignore_ascii_case("ps2")) {
                    e.use_card(path_buf.clone());
                }
            } else if card {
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
            SetupButton::Export => setup.open_export(),
            SetupButton::ExportCard => browse_card(&mut setup),
            SetupButton::ExportWrite => {
                if let Some(e) = setup.export.as_mut() {
                    e.write();
                }
            }
            SetupButton::ExportBack => setup.export = None,
        }
    }
}

/// Enter plays (once the disc checks out), Esc quits. NEOPETS_SETUP_PLAY=1 (diagnostic) plays as
/// soon as the disc checks out, once.
fn keys(keys: Res<ButtonInput<KeyCode>>, mut setup: ResMut<Setup>, mut exit: MessageWriter<AppExit>, mut auto: Local<bool>) {
    let auto_play = !*auto && setup.ready() && crate::envs::var_os("NEOPETS_SETUP_PLAY").is_some();
    if auto_play {
        *auto = true;
    }
    if setup.export.is_some() {
        if keys.just_pressed(KeyCode::Escape) {
            setup.export = None;
        }
    } else if keys.just_pressed(KeyCode::Enter) || auto_play {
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
    let folders = match crate::envs::var_os("NEOPETS_SETUP_SHORTCUTS").map(PathBuf::from) {
        Some(d) => ["Desktop", "Start Menu"].map(|n| {
            let at = d.join(n);
            std::fs::create_dir_all(&at).map(|()| at).map_err(|e| e.to_string())
        }),
        None => crate::win_shell::shortcut_folders(),
    };
    for ((want, name), dir) in [(setup.desktop, "Desktop"), (setup.start_menu, crate::win_shell::MENU_NAME)].into_iter().zip(folders) {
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
/// NEOPETS_SETUP_IMPORT (a card's path, or empty for every PCSX2 card) Import runs first. With
/// NEOPETS_SETUP_EXPORT the export panel opens once the disc checks out (2.5 s at most) and its
/// `mine>card` pairs (`9>3,2>4`, 1-based) are clicked; a `!` at the end clicks Write to card.
fn shot(mut commands: Commands, time: Res<Time<Real>>, mut setup: ResMut<Setup>, mut step: Local<u8>, mut exit: MessageWriter<AppExit>) {
    use bevy::render::view::screenshot::{save_to_disk, Screenshot};
    let Some(path) = crate::envs::var_os("NEOPETS_SETUP_SHOT") else { return };
    let t = time.elapsed_secs();
    if *step == 0 {
        *step = 1;
        if let Some(from) = crate::envs::var_os("NEOPETS_SETUP_IMPORT") {
            setup.import((!from.is_empty()).then(|| PathBuf::from(from)));
        }
        if crate::envs::var_os("NEOPETS_SETUP_EXPORT").is_none() {
            *step = 10;
        }
    } else if *step == 1 && (setup.ready() || t >= 2.5) {
        *step = 10;
        setup.open_export();
        let want = crate::envs::var("NEOPETS_SETUP_EXPORT").unwrap_or_default();
        if let Some(e) = setup.export.as_mut() {
            for pair in want.trim_end_matches('!').split(',').filter_map(|p| p.split_once('>')) {
                let (Ok(mine), Ok(card)) = (pair.0.trim().parse::<usize>(), pair.1.trim().parse::<usize>()) else { continue };
                if let Some(k) = e.mine.iter().position(|m| m.0 + 1 == mine) {
                    e.click_mine(k);
                    e.click_card(card.saturating_sub(1));
                }
            }
            if want.ends_with('!') {
                e.write();
            }
        }
    } else if *step == 10 && t >= 3.5 {
        *step = 2;
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(PathBuf::from(path)));
    } else if *step == 1 && t >= 3.0 {
        *step = 2;
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(PathBuf::from(path)));
    } else if *step == 2 && t >= 5.5 {
        exit.write(AppExit::Success);
    }
}

#[allow(clippy::type_complexity)]
fn show(setup: Res<Setup>, mut texts: Query<(&SetupText, &mut Text, &mut TextColor)>, mut looks: Query<(&SetupButton, &Interaction, &mut BackgroundColor, &mut BorderColor)>, mut panels: Query<(&Panel, &mut Node)>) {
    for (p, mut node) in &mut panels {
        let want = if (*p == Panel::Export) == setup.export.is_some() { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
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
            SetupText::ExportPath => (setup.export.as_ref().and_then(|e| e.card.as_ref()).map_or("No card chosen".into(), |(p, _)| p.display().to_string()), TEXT),
            SetupText::ExportCardLine => match setup.export.as_ref().map(|e| (&e.card, &e.view)) {
                Some((Some((_, whence)), Ok(v))) => {
                    let used = v.slots.iter().filter(|s| !s.is_empty()).count();
                    let what = match v.kind {
                        export_save::Kind::New => "no card there yet (or not formatted): a new one is made".to_string(),
                        _ => format!("{used} of its four Neopets save slots in use"),
                    };
                    (format!("This is {whence}: {what}."), DIM)
                }
                Some((_, Err(e))) => (e.clone(), BAD),
                _ => (String::new(), DIM),
            },
            SetupText::ExportHint => match &setup.export {
                Some(e) if e.ids.is_err() => (e.ids.clone().err().unwrap_or_default(), BAD),
                Some(e) if e.chosen.is_some() => ("Now click the card slot it goes in.".into(), GOLD),
                Some(e) if e.picks().is_empty() => ("Click one of your saves, then the card slot it goes in.".into(), DIM),
                Some(_) => ("Click Write to card when it looks right. A card slot clicked with no save picked goes back to what it holds now.".into(), DIM),
                None => (String::new(), DIM),
            },
            SetupText::ExportReport => match setup.export.as_ref().and_then(|e| e.report.as_ref()) {
                Some(Ok(lines)) => (lines.join("\n"), GOLD),
                Some(Err(e)) => (e.clone(), BAD),
                None => (String::new(), DIM),
            },
        };
        if text.0 != want {
            text.0 = want;
        }
        if colour.0 != c {
            colour.0 = c;
        }
    }
    for (b, i, mut bg, mut edge) in &mut looks {
        let off = (*b == SetupButton::Play && !setup.ready()) || (*b == SetupButton::Browse && setup.browsing) || (*b == SetupButton::ExportWrite && !setup.export.as_ref().is_some_and(Export::ready));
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
