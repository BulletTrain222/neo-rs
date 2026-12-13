//! The developer menu: cheats and a free camera for testing. It is a tool of this build, not
//! part of the original game, and follows no spec.
//!
//! F1 (or the controller chord set on the Gamepad bindings tab, LB + L3 + A by default) opens
//! and closes the menu; F4 pauses or resumes
//! the game and F5 steps one tick while it is paused. In the menu: Up and Down (the D-pad) pick an
//! entry, Left and Right change its value (Shift, or LB / RB, for steps of 10), Enter, Space or
//! the south button (Cross / A) applies it, and Escape or the east button (Circle / B) closes the
//! menu. On a controller the D-pad's Left and Right move between the columns, and a row with a
//! value is picked with A first: then Left and Right change it, A applies it and B goes back
//! (`DevMenu::editing`, the user's request of 2026-12-07). The mouse works too: hovering picks a row, clicking applies it, and the < and > buttons
//! change its value. F2 toggles the free camera: WASD or the arrows
//! move, E and Q rise and sink, J/L and I/K or a right-button drag look around, Shift is fast.
//! On a controller the menu's Free camera row turns it on (and closes the menu) and the east
//! button (Circle / B) ends it; the left stick moves, the right stick looks, the right and left
//! triggers (R2, L2) rise and sink, and holding the south button (Cross / A) is fast.
//! While the menu is open or the free camera is on, the hero and the game menus get no input.
//! Warp rebuilds the game in another world pack (the save's world-key list), keeping the
//! session (flags, items, Neopoints, maps, the heroes' pools and equipment, cheats, options).

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use crate::orbit::Orbit;
use crate::PlayState;

#[derive(Resource)]
pub struct DevMenu {
    pub open: bool,
    /// The save-state list (F9, `states_menu`) is up and has the keys.
    pub states_open: bool,
    /// The row the keys are on. It stays where it was when the menu is closed and opened again, and
    /// `CURSOR_FILE` keeps it for the next start of the game (the user's report 219).
    cursor: usize,
    saved_cursor: usize,
    amount: usize,
    item: u16,
    flag: u16,
    /// The warp list's cursor, and a warp the host runs after this frame's ticks.
    warp_at: usize,
    pub warp: Option<u32>,
    /// The boss list's cursor, and a boss fight the host builds after this frame's ticks.
    boss_at: usize,
    pub boss: Option<usize>,
    /// The boss attack row's cursor (an index into the attack list of the boss here).
    attack_at: usize,
    /// The game speed (an index into SPEEDS; 0 is paused) and a one-tick step asked for.
    speed: usize,
    pub step: bool,
    start: usize,
    pub free: Option<FreeCam>,
    note: String,
    /// A short message shown at the top of the screen for its frame count (F8 view saves).
    pub toast: Option<(String, u32)>,
    /// The debug tools' switches.
    pub debug: crate::debug_tools::Switches,
    /// The weapon list's cursor.
    weapon_at: usize,
    /// The armour list's cursor.
    armour_at: usize,
    /// The Shield row's choice (`shields`).
    shield_at: usize,
    /// The cut and developer teleport's cursor, and where a teleport to a world with no entry puts the hero.
    extra_at: usize,
    pub warp_point: Option<[f32; 3]>,
    /// The cut group row's cursor, and the region to load after its warp.
    group_at: usize,
    pub group: Option<u32>,
    /// The Spawn row asks for the character list, and the list has the keys while it is up (`dev_spawn`).
    pub want_picker: bool,
    pub picking: bool,
    /// The Hero Haste slider under the mouse button: its position, 0 at the left to 1.
    haste_drag: Option<f32>,
    /// A mouse click this frame: apply the cursor's entry, or step its value.
    clicked: bool,
    click_step: i32,
    /// The input that closed the menu is kept from the game for this frame.
    pub swallow: bool,
    /// The row with a value picked with the controller's A, whose value the D-pad's Left and Right
    /// now change (the user's request of 2026-12-07: "Only for gamepad I want it to make it so you
    /// have to first select it to move change the item"). Until then they move between the columns.
    editing: Option<usize>,
    /// The warp list's area names by world pack (the pack's map area named by design table 5,
    /// "" when the pack has none), read from the disc by the host as the cursor reaches them.
    pub warp_names: std::collections::HashMap<u32, String>,
    /// The quest rows (design table 1: title, start flag, done flag), read once when the menu
    /// first opens, to name the story flags.
    quests: Option<Vec<neopets_sim::mappage::Quest>>,
    /// The level editor is up and has the keys and mouse (level_editor.rs), and the menu's row
    /// asks it to open.
    pub editor_open: bool,
    /// The level editor takes the keyboard (a number typed, or the Add window's search): the
    /// free camera's keys wait.
    pub editor_typing: bool,
    pub want_editor: bool,
    /// The level editor: the right button went down over one of its panels, so it doesn't look or fly.
    pub editor_no_look: bool,
    /// The play-test panel has the mouse (level_editor's `test_panel`): the cursor is free and the hero waits.
    pub test_mouse: bool,
}

/// The game speeds: paused, a quarter, a half, normal, double, four times.
pub const SPEEDS: [f64; 6] = [0.0, 0.25, 0.5, 1.0, 2.0, 4.0];
const NORMAL: usize = 3;

/// Where the menu's row is kept between starts of the game.
const CURSOR_FILE: &str = "private/dev-menu.txt";

/// The kept row (the first row when there is none, or when this build's list is shorter).
fn read_cursor(text: &str) -> usize {
    text.trim().parse::<usize>().ok().filter(|&k| k < ENTRIES.len()).unwrap_or(0)
}

impl Default for DevMenu {
    fn default() -> Self {
        // NEOPETS_DEBUG holding "menu": the menu open from the start, for a picture of it.
        let open = crate::envs::var("NEOPETS_DEBUG").is_ok_and(|v| v.contains("menu"));
        let cursor = read_cursor(&std::fs::read_to_string(CURSOR_FILE).unwrap_or_default());
        Self { debug: crate::debug_tools::Switches::from_env(), want_picker: false, picking: false, group_at: 0, group: None, extra_at: 0, warp_point: None, haste_drag: None, open, cursor, saved_cursor: cursor, amount: 0, item: 0, flag: 0, warp_at: 0, warp: None, boss_at: 0, boss: None, attack_at: 0, speed: NORMAL, step: false, start: 0, free: None, note: String::new(), toast: None, weapon_at: 0, armour_at: 0, shield_at: 0, states_open: false, clicked: false, click_step: 0, swallow: false, editing: None, warp_names: Default::default(), quests: None, editor_open: false, editor_typing: false, want_editor: false, editor_no_look: false, test_mouse: false }
    }
}

impl DevMenu {
    /// The factor applied to the frame's elapsed time (0 while paused).
    pub fn speed(&self) -> f64 {
        SPEEDS[self.speed]
    }

    /// The item gallery opens: the game paused and the free camera at `pos`, looking along +Z. Returns the speed it found.
    pub fn gallery_begin(&mut self, pos: Vec3) -> usize {
        let was = self.speed;
        self.speed = 0;
        self.open = false;
        self.free = Some(FreeCam { pos, yaw: 0.0, pitch: 0.0 });
        was
    }

    /// A bug report's note opens: the game paused. Returns the speed it found.
    pub fn note_begin(&mut self) -> usize {
        let was = self.speed;
        self.speed = 0;
        self.open = false;
        was
    }

    /// The note closes: the game speed back.
    pub fn note_end(&mut self, speed: usize) {
        self.speed = speed;
    }

    /// The item gallery closes: the game speed back and the normal camera.
    pub fn gallery_end(&mut self, speed: usize) {
        self.speed = speed;
        self.free = None;
    }

    /// The hero and the game menus get no input this frame.
    pub fn blocks_input(&self) -> bool {
        self.open || self.free.is_some() || self.swallow || self.debug.note_open || self.states_open || self.editor_open || self.test_mouse
    }
}

/// The free camera's place and look angles (radians; yaw about +Y from +Z, pitch up).
#[derive(Clone, Copy, Debug)]
pub struct FreeCam {
    pos: Vec3,
    yaw: f32,
    pitch: f32,
}

impl FreeCam {
    pub(crate) fn from_transform(t: &Transform) -> Self {
        let f = t.forward().as_vec3();
        Self { pos: t.translation, yaw: f.x.atan2(f.z), pitch: f.y.clamp(-1.0, 1.0).asin() }
    }

    pub(crate) fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos())
    }

    /// Where it is (the live link's view, part 70).
    pub(crate) fn eye(&self) -> Vec3 {
        self.pos
    }

    /// Moved along its view (the level editor's wheel).
    pub(crate) fn dolly(&mut self, by: f32) {
        self.pos += self.forward() * by;
    }

    /// Looking at a point from `dist` away along its present view (the level editor's F).
    pub(crate) fn focus(&mut self, at: Vec3, dist: f32) {
        self.pos = at - self.forward() * dist;
    }

    /// Moved by a world offset (the level editor's pan, as Unity's middle button drags it).
    pub(crate) fn shift(&mut self, by: Vec3) {
        self.pos += by;
    }

    /// Turned about the point `dist` ahead, which it keeps looking at (the level editor's orbit, Alt and the left
    /// button in Unity).
    pub(crate) fn orbit(&mut self, dist: f32, yaw: f32, pitch: f32) {
        let pivot = self.pos + self.forward() * dist;
        self.yaw += yaw;
        self.pitch = (self.pitch + pitch).clamp(-1.5, 1.5);
        self.pos = pivot - self.forward() * dist;
    }

    /// Looking along `dir` at the point `dist` ahead (the scene gizmo's views); straight up or down keeps its
    /// heading.
    pub(crate) fn look_along(&mut self, dist: f32, dir: Vec3) {
        let pivot = self.pos + self.forward() * dist;
        if dir.x.hypot(dir.z) > 1e-3 {
            self.yaw = dir.x.atan2(dir.z);
        }
        self.pitch = dir.y.clamp(-1.0, 1.0).asin().clamp(-1.5, 1.5);
        self.pos = pivot - self.forward() * dist;
    }

    /// A free camera at pos looking at the point at (diagnostic shots).
    pub fn looking(pos: Vec3, at: Vec3) -> Self {
        let d = at - pos;
        Self { pos, yaw: d.x.atan2(d.z), pitch: d.y.atan2(d.x.hypot(d.z)) }
    }
}

#[derive(Component)]
pub struct DevPanel;

#[derive(Component)]
pub struct DevText;

const AMOUNTS: [i32; 4] = [100, 1_000, 10_000, 100_000];

/// The developer and cut worlds a new game never enters (SPEC-0066, leaving out its duplicates and 683, which has
/// no ground): pack, name, and the hero's point in the two with no entry record (x, y, z).
const EXTRAS: [(u32, &str, Option<[f32; 3]>); 12] = [
    (1259, "Dev showroom", None),
    (1298, "Dev climbing course", None),
    (1323, "Tower stairwell, 2nd build", None),
    (742, "Cut Missing Kid scene", None),
    (1170, "Cut castle room", None),
    (879, "Cut Cogham Steppes area", None),
    (1003, "Cut Market Town scenery", None),
    (684, "Cut scenery, 2nd build", None),
    (1055, "Cut gate crossing", None),
    (720, "Unused empty room", Some([312.0, 55.0, 871.0])),
    (1004, "Unused pad", None),
    (1082, "Unused ramp and ladder", Some([80.0, 8.0, -211.0])),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    God,
    OneHit,
    Magic,
    Charge,
    FreeCam,
    Neopoints,
    Heal,
    Motes,
    Item,
    Hero,
    Flag,
    Warp,
    Speed,
    Kill,
    Drop,
    Start,
    ToCamera,
    LevelEditor,
    Maps,
    Weapon,
    Shield,
    Armour,
    Noclip,
    Swarm,
    Haste,
    Extra,
    Group,
    Spawn,
    Whinny,
    CloudBeast,
    BossFight,
    BossAttack,
    Report,
    Inspector,
    Gallery,
    Collision,
    CollisionLayer,
    Wireframe,
    EventLog,
    HideHud,
    AimMarker,
    ReedField,
    Spin,
    Restoratives,
}

/// The menu's sections and their entries, in display order.
const SECTIONS: [(&str, &[Entry]); 8] = [
    ("CHEATS", &[Entry::God, Entry::OneHit, Entry::Noclip, Entry::Swarm, Entry::Spin, Entry::Haste, Entry::Magic, Entry::Charge]),
    ("TIME AND CAMERA", &[Entry::Speed, Entry::FreeCam, Entry::ToCamera, Entry::LevelEditor]),
    ("TRAVEL", &[Entry::Warp, Entry::Start, Entry::Extra, Entry::Group, Entry::ReedField]),
    ("DEBUG TOOLS", &[Entry::Report, Entry::Inspector, Entry::Wireframe, Entry::EventLog, Entry::HideHud, Entry::AimMarker]),
    ("HERO", &[Entry::Heal, Entry::Restoratives, Entry::Hero, Entry::Kill, Entry::Spawn, Entry::Whinny, Entry::BossFight, Entry::BossAttack, Entry::CloudBeast]),
    ("ITEMS AND MONEY", &[Entry::Weapon, Entry::Shield, Entry::Armour, Entry::Item, Entry::Drop, Entry::Motes, Entry::Maps, Entry::Neopoints, Entry::Gallery]),
    ("STORY", &[Entry::Flag]),
    ("COLLISION VIEW", &[Entry::Collision, Entry::CollisionLayer]),
];

const ENTRIES: [Entry; 44] = [
    Entry::God,
    Entry::OneHit,
    Entry::Noclip,
    Entry::Swarm,
    Entry::Spin,
    Entry::Haste,
    Entry::Magic,
    Entry::Charge,
    Entry::Speed,
    Entry::FreeCam,
    Entry::ToCamera,
    Entry::LevelEditor,
    Entry::Warp,
    Entry::Start,
    Entry::Extra,
    Entry::Group,
    Entry::ReedField,
    Entry::Report,
    Entry::Inspector,
    Entry::Wireframe,
    Entry::EventLog,
    Entry::HideHud,
    Entry::AimMarker,
    Entry::Heal,
    Entry::Restoratives,
    Entry::Hero,
    Entry::Kill,
    Entry::Spawn,
    Entry::Whinny,
    Entry::BossFight,
    Entry::BossAttack,
    Entry::CloudBeast,
    Entry::Weapon,
    Entry::Shield,
    Entry::Armour,
    Entry::Item,
    Entry::Drop,
    Entry::Motes,
    Entry::Maps,
    Entry::Neopoints,
    Entry::Gallery,
    Entry::Flag,
    Entry::Collision,
    Entry::CollisionLayer,
];

/// How a row behaves: an on/off switch, a value changed with < and >, or a one-shot action.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Toggle,
    Choice,
    Action,
}

/// The number of rows in the left column (the first four sections).
const LEFT: usize = {
    let mut n = 0;
    let mut k = 0;
    while k < 4 {
        n += SECTIONS[k].1.len();
        k += 1;
    }
    n
};

/// The rows of the column holding row `i`, as (first, count).
fn column_of(i: usize) -> (usize, usize) {
    if i < LEFT { (0, LEFT) } else { (LEFT, ENTRIES.len() - LEFT) }
}

/// Row `i` moved `d` rows within its column, wrapping.
fn column_step(i: usize, d: i32) -> usize {
    let (first, n) = column_of(i);
    first + (i as i32 - first as i32 + d).rem_euclid(n as i32) as usize
}

/// The row at the same height in the other column (its last row when that column is shorter).
fn other_column(i: usize) -> usize {
    let (first, _) = column_of(i);
    let (to, n) = column_of(if first == 0 { LEFT } else { 0 });
    to + (i - first).min(n - 1)
}

fn kind(e: Entry) -> Kind {
    match e {
        Entry::God | Entry::OneHit | Entry::Noclip | Entry::Swarm | Entry::Spin | Entry::Magic | Entry::Charge | Entry::FreeCam | Entry::Inspector | Entry::Collision | Entry::Wireframe | Entry::EventLog | Entry::HideHud | Entry::AimMarker => Kind::Toggle,
        Entry::Haste | Entry::Extra | Entry::Group | Entry::Speed | Entry::Warp | Entry::Start | Entry::Weapon | Entry::Shield | Entry::Armour | Entry::Item | Entry::Neopoints | Entry::Flag | Entry::BossFight | Entry::BossAttack | Entry::CollisionLayer => Kind::Choice,
        _ => Kind::Action,
    }
}

/// A row whose value acts as it changes (the game speed, Hero Haste, the collision layer): on a
/// controller, A after picking it only ends the pick, since applying them resets or steps them.
fn live(e: Entry) -> bool {
    matches!(e, Entry::Speed | Entry::Haste | Entry::CollisionLayer)
}

/// What the controller's D-pad Left or Right and A do on row `row` (`editing` is the picked row):
/// Left and Right move between the columns unless the row is picked, and A on an unpicked row
/// with a value picks it instead of applying it.
fn pad_sideways_moves(row: usize, editing: Option<usize>) -> bool {
    editing != Some(row)
}
fn pad_a_picks(row: usize, editing: Option<usize>) -> bool {
    kind(ENTRIES[row]) == Kind::Choice && editing != Some(row)
}

/// The body items of the item table (types 4, Tor's, and 1, Roberta's: armour and outfits), by id.
fn armours(p: &crate::play::Play) -> Vec<u16> {
    p.items.items.iter().filter(|i| matches!(i.kind, 4 | 1)).map(|i| i.id).collect()
}

/// The shields of the item table (types 5, Tor's, and 2, Roberta's; inventory.rs `family` 1), by id.
fn shields(p: &crate::play::Play) -> Vec<u16> {
    p.items.items.iter().filter(|i| matches!(i.kind, 5 | 2)).map(|i| i.id).collect()
}

/// The weapons of the item table (types 3, Tor's, and 6, Roberta's), by id.
fn weapons(p: &crate::play::Play) -> Vec<u16> {
    p.items.items.iter().filter(|i| i.is_weapon()).map(|i| i.id).collect()
}

/// The warp list: the save's world keys (nonzero, sorted, each once).
/// The world packs whose area names the open menu shows (the warp cursor's and the current
/// world's) and that the host has not read yet.
pub fn warp_names_wanted(dev: &DevMenu, p: &crate::play::Play) -> Vec<u32> {
    if !dev.open {
        return Vec::new();
    }
    [worlds(p).get(dev.warp_at).copied(), Some(p.world.pack)].into_iter().flatten().filter(|k| !dev.warp_names.contains_key(k)).collect()
}

/// The quest steps whose start flag (true) or done flag (false) is n: (start, title, objective).
fn flag_quests(dev: &DevMenu, n: u16) -> Vec<(bool, String, String)> {
    let text = |b: &[u8]| String::from_utf8_lossy(b).split_whitespace().collect::<Vec<_>>().join(" ");
    let mut v = Vec::new();
    for q in dev.quests.iter().flatten() {
        if q.start == n as i32 {
            v.push((true, text(&q.title), text(&q.objective)));
        }
        if q.done == n as i32 {
            v.push((false, text(&q.title), text(&q.objective)));
        }
    }
    v
}

/// The story flag row's detail: the flag's state and its quest steps.
fn detail(dev: &DevMenu, p: &crate::play::Play) -> String {
    {
        {
            let n = dev.flag;
            let state = if p.state.flag(n) { "set" } else { "clear" };
            let q = flag_quests(dev, n);
            let starts: Vec<&(bool, String, String)> = q.iter().filter(|e| e.0).collect();
            // A step that ends here without a following step of the same quest ends that quest.
            let ends: Vec<&(bool, String, String)> = q.iter().filter(|e| !e.0 && !starts.iter().any(|s| s.1 == e.1)).collect();
            let mut parts: Vec<String> = starts.iter().map(|(_, t, o)| if o.is_empty() { format!("{t} begins") } else { format!("{t}: {o}") }).collect();
            parts.extend(ends.iter().map(|(_, t, _)| format!("{t} is finished")));
            let s = if parts.is_empty() { format!("Flag {n} is {state}; no quest step uses it") } else { format!("Flag {n} is {state}. {}", parts.join(" | ")) };
            if s.chars().count() > 190 { format!("{}...", s.chars().take(187).collect::<String>()) } else { s }
        }
    }
}

fn area(dev: &DevMenu, pack: u32) -> Option<&str> {
    dev.warp_names.get(&pack).map(String::as_str).filter(|n| !n.is_empty())
}

pub(crate) fn worlds(p: &crate::play::Play) -> Vec<u32> {
    let mut v: Vec<u32> = p.world_keys.0.iter().copied().filter(|&k| k > 0).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The menu window (its rows are buttons) and the small status box shown while the menu is
/// closed (the game speed and the free camera).
#[derive(Component)]
pub struct DevWindow;

/// A row of the menu by its entry index; its label, value and < > buttons.
#[derive(Component)]
pub struct DevRow(usize);
/// The Hero Haste slider's track and the fill inside it.
#[derive(Component)]
pub struct DevSlider(usize);
#[derive(Component)]
pub struct DevSliderFill;
#[derive(Component)]
pub struct DevLabel(usize);
#[derive(Component)]
pub struct DevValue(usize);
#[derive(Component)]
pub struct DevStep(usize, i32);
#[derive(Component)]
pub struct DevNote;
/// The story flag's detail under its row (its state and quest steps).
#[derive(Component)]
pub struct DevDetail;
/// A section title; the travel title also says where the hero is.
#[derive(Component)]
pub struct DevHeader(usize);

const PANEL: Color = Color::srgba(0.05, 0.06, 0.10, 0.96);
const ROW: Color = Color::srgba(1.0, 1.0, 1.0, 0.04);
const ROW_HOVER: Color = Color::srgba(1.0, 1.0, 1.0, 0.10);
const ROW_CURSOR: Color = Color::srgba(0.95, 0.75, 0.25, 0.28);
/// The row picked with the controller's A, whose value Left and Right change.
const ROW_PICKED: Color = Color::srgba(0.95, 0.75, 0.25, 0.50);
const ARROW: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const ARROW_HOVER: Color = Color::srgba(0.95, 0.75, 0.25, 0.55);
const GOLD: Color = Color::srgb(0.98, 0.80, 0.35);
const TEXT: Color = Color::srgb(0.92, 0.93, 0.96);
const DIM: Color = Color::srgb(0.60, 0.63, 0.70);
const ON: Color = Color::srgb(0.45, 0.90, 0.50);
const OFF: Color = Color::srgb(0.85, 0.45, 0.45);

fn font(size: f32) -> TextFont {
    TextFont { font_size: bevy::text::FontSize::Px(size), ..default() }
}

pub fn spawn_panel(mut commands: Commands) {
    // The status box (menu closed).
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: px(12), top: px(12), max_width: percent(60), padding: UiRect::all(px(10)), display: Display::None, ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
            GlobalZIndex(5000),
            DevPanel,
        ))
        .with_children(|ui| {
            ui.spawn((Text::default(), font(15.0), TextColor(Color::srgb(0.9, 0.95, 0.75)), DevText));
        });
}

/// The menu window (ui_lazy.rs: made when the menu opens, removed a while after it closes).
pub fn spawn_window(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(16),
                top: px(16),
                width: px(860),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(14)),
                row_gap: px(3),
                display: Display::None,
                ..default()
            },
            crate::ui_fit::FitToWindow::Left,
            BackgroundColor(PANEL),
            GlobalZIndex(5002),
            DevWindow,
        ))
        .with_children(|ui| {
            ui.spawn((Text::new("Developer menu"), font(22.0), TextColor(GOLD)));
            ui.spawn((Text::new("A test tool of this build, not part of the game"), font(13.0), TextColor(DIM)));
            ui.spawn((
                Text::new("Keys: arrows pick and change (Shift x10), Tab other column, Enter apply, Esc/F1 close; F2 free camera, F4 pause, F5 step, F9 save states
Pad: LB+L3+A (rebindable) open/close, D-pad up/down pick, left/right or LT/RT other column, A apply, B close
Pad on a row with a value: A picks it, then left/right change it (LB/RB x10), A applies, B goes back | Mouse: click rows and < >, drag the slider"),
                font(12.0),
                TextColor(DIM),
                Node { margin: UiRect { top: px(4), bottom: px(4), ..default() }, ..default() },
            ));
            // Two columns: the first four sections on the left, the rest on the right.
            let mut k = 0;
            ui.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(16), ..default() }).with_children(|cols| {
              for half in [&SECTIONS[..4], &SECTIONS[4..]] {
               cols.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(3), width: px(408), ..default() }).with_children(|ui| {
                for (title, entries) in half {
                let entries: &[Entry] = entries;
                let section = SECTIONS.iter().position(|s| s.0 == *title).unwrap_or(0);
                ui.spawn((Text::new(*title), font(12.0), TextColor(GOLD), Node { margin: UiRect { top: px(4), bottom: px(1), ..default() }, ..default() }, DevHeader(section)));
                for &e in entries {
                    debug_assert!(ENTRIES[k] == e);
                    let choice = kind(e) == Kind::Choice;
                    ui.spawn((
                        Button,
                        Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::axes(px(10), px(4)), min_height: px(24), ..default() },
                        BackgroundColor(ROW),
                        DevRow(k),
                    ))
                    .with_children(|row| {
                        row.spawn((Text::default(), font(14.0), TextColor(TEXT), Node { max_width: px(270), ..default() }, TextLayout::no_wrap(), DevLabel(k)));
                        row.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|right| {
                            let arrow = |right: &mut ChildSpawnerCommands, d: i32| {
                                right
                                    .spawn((Button, Node { width: px(22), height: px(20), justify_content: JustifyContent::Center, align_items: AlignItems::Center, display: if choice { Display::Flex } else { Display::None }, ..default() }, BackgroundColor(ARROW), DevStep(k, d)))
                                    .with_children(|b| {
                                        b.spawn((Text::new(if d < 0 { "<" } else { ">" }), font(14.0), TextColor(TEXT)));
                                    });
                            };
                            if e == Entry::Haste {
                                right
                                    .spawn((Button, Node { width: px(150), height: px(14), ..default() }, BackgroundColor(ARROW), bevy::ui::RelativeCursorPosition::default(), DevSlider(k)))
                                    .with_children(|t| {
                                        t.spawn((Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(GOLD), DevSliderFill));
                                    });
                            }
                            arrow(right, -1);
                            right.spawn((Text::default(), font(14.0), TextColor(GOLD), Node { min_width: px(44), justify_content: JustifyContent::Center, ..default() }, TextLayout::justify(Justify::Center).with_no_wrap(), DevValue(k)));
                            arrow(right, 1);
                        });
                    });
                    k += 1;
                }
                // Under the story flag row: the flag's quest steps (design table 1).
                if entries.contains(&Entry::Flag) {
                    ui.spawn((Text::default(), font(13.0), TextColor(TEXT), Node { max_width: px(400), margin: UiRect::left(px(4)), ..default() }, DevDetail));
                }
                }
               });
              }
            });
            ui.spawn((Text::default(), font(14.0), TextColor(ON), Node { margin: UiRect::top(px(8)), ..default() }, DevNote));
        });
}

/// The mouse on the menu: moving it over a row moves the cursor to it (a pointer lying still where
/// the menu opens does not: it took the row the menu was left on, the user's report 219); a click
/// applies it, and a click on < or > steps its value. Runs before `dev_input`, which acts on the click.
pub fn dev_mouse(moved: Res<AccumulatedMouseMotion>, sliders: Query<(&Interaction, &bevy::ui::RelativeCursorPosition, &DevSlider)>, mut dev: ResMut<DevMenu>, rows: Query<(Ref<Interaction>, &DevRow)>, steps: Query<(&Interaction, &DevStep), Changed<Interaction>>) {
    let _span = crate::perf::span("dev_mouse");
    if !dev.open || dev.picking {
        return;
    }
    for (i, r) in &rows {
        match *i {
            Interaction::Hovered if moved.delta != Vec2::ZERO => dev.cursor = r.0,
            Interaction::Pressed if i.is_changed() => {
                dev.cursor = r.0;
                dev.clicked = true;
            }
            _ => {}
        }
    }
    for (i, s) in &steps {
        if *i == Interaction::Pressed {
            dev.cursor = s.0;
            dev.click_step = s.1;
        }
    }
    // A slider follows the mouse while its button is held, past its ends too.
    dev.haste_drag = None;
    for (i, at, s) in &sliders {
        if *i == Interaction::Pressed {
            dev.cursor = s.0;
            dev.haste_drag = at.normalized.map(|n| (n.x + 0.5).clamp(0.0, 1.0));
        }
    }
}

/// The menu's keys and actions, before the game reads its input.
pub fn dev_input(keys: Res<ButtonInput<KeyCode>>, gamepads: Query<&Gamepad>, bindings: Res<crate::bindings::Bindings>, page: Res<crate::controls_page::ControlsPage>, mut dev: ResMut<DevMenu>, play: Option<ResMut<PlayState>>, cameras: Query<&Transform, With<Orbit>>, mut perf: ResMut<crate::perf::PerfOverlay>, (mut frames, mut warped): (Local<u32>, Local<bool>), (settings, mut was_on): (Res<crate::display::DisplaySettings>, Local<bool>)) {
    let _span = crate::perf::span("dev_input");
    let Some(mut play) = play else { return };
    if dev.picking || dev.debug.note_open || dev.editor_open {
        return;
    }
    // Closed on another row than the kept one (a diagnostic run keeps nothing).
    if !dev.open && dev.saved_cursor != dev.cursor {
        dev.saved_cursor = dev.cursor;
        if crate::envs::var_os("NEOPETS_DEV").is_none() {
            let _ = std::fs::write(CURSOR_FILE, format!("{}\n", dev.cursor));
        }
    }
    if dev.open && dev.quests.is_none() {
        dev.quests = Some(play.play.map_tables().0);
        // NEOPETS_DEV containing "quests": list each quest's start and done flags (diagnostic).
        if crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("quests")) {
            for q in dev.quests.iter().flatten() {
                println!("quest start {} done {} {}", q.start, q.done, String::from_utf8_lossy(&q.title));
            }
        }
    }
    let toggle_free = |dev: &mut DevMenu| {
        dev.free = match dev.free {
            Some(_) => None,
            None => cameras.iter().next().map(FreeCam::from_transform),
        };
    };
    // NEOPETS_DEV="menu,free,perf,god,warp=N,speed=K,drop,view=NAME": open the menu, start the free camera, show
    // the performance overlay, warp to world pack N and/or set speed step K (0 paused, 3 normal) once play has run a few frames
    // (diagnostic, for screenshots); with "free" the camera also backs up and rises.
    *frames += 1;
    // "warpat=T": the warp once play has reached tick T instead (for example after an online join).
    if *frames > 30 && !*warped {
        let v = crate::envs::var("NEOPETS_DEV").unwrap_or_default();
        if v.split(',').find_map(|t| t.trim().strip_prefix("warpat=")?.parse::<u64>().ok()).is_some_and(|t| play.play.ticks >= t) {
            dev.warp = v.split(',').find_map(|t| t.trim().strip_prefix("warp=")?.parse().ok());
            *warped = true;
        }
    }
    if *frames == 30 {
        let v = crate::envs::var("NEOPETS_DEV").unwrap_or_default();
        dev.open |= v.contains("menu");
        perf.on |= v.contains("perf");
        // "god": god mode on (diagnostic, for long fights in a window).
        if v.split(',').any(|t| t.trim() == "god") {
            play.play.cheats.god = true;
        }
        if !v.contains("warpat=") {
            dev.warp = v.split(',').find_map(|t| t.trim().strip_prefix("warp=")?.parse().ok());
        }
        // "roberta": select Roberta (the developer menu's hero switch).
        if v.split(',').any(|t| t.trim() == "roberta") && play.play.hero_index == 0 {
            play.play.trace_select_hero(1);
        }
        // "row=K" and "flag=N": the menu cursor on row K and the story flag row at N (screenshots).
        if let Some(k) = v.split(',').find_map(|t| t.trim().strip_prefix("row=")?.parse::<usize>().ok()) {
            dev.cursor = k.min(ENTRIES.len() - 1);
        }
        // "kill=e:e:...": those entities of the current world defeated (diagnostic, for a fight's end in a window).
        if let Some(list) = v.split(',').find_map(|t| t.trim().strip_prefix("kill=")) {
            let n = play.play.dev_kill_entities(&list.split(':').filter_map(|e| e.parse().ok()).collect::<Vec<_>>());
            info!("defeated {n} entities");
        }
        // "shield=k" (diagnostic): the Shield row's k-th shield put on (the list is logged).
        if let Some(k) = v.split(',').find_map(|t| t.trim().strip_prefix("shield=")?.parse::<usize>().ok()) {
            let list = shields(&play.play);
            info!("shields: {:?}", list.iter().map(|&id| (id, play.play.item_label(id))).collect::<Vec<_>>());
            if let Some(&id) = list.get(k) {
                dev.shield_at = k;
                play.play.dev_wear(id);
                info!("holding shield {id}");
            }
        }
        if let Some(n) = v.split(',').find_map(|t| t.trim().strip_prefix("flag=")?.parse::<u16>().ok()) {
            dev.flag = n;
        }
        // "group=K": the cut group row's entry K.
        if let Some(&(_, pack, region)) = v.split(',').find_map(|t| t.trim().strip_prefix("group=")?.parse::<usize>().ok()).and_then(|k| crate::play::DEV_GROUPS.get(k)) {
            dev.warp = Some(pack);
            dev.group = Some(region);
        }
        // "extra=K": the cut and developer teleport to its entry K.
        if let Some(&(pack, _, point)) = v.split(',').find_map(|t| t.trim().strip_prefix("extra=")?.parse::<usize>().ok()).and_then(|k| EXTRAS.get(k)) {
            dev.warp = Some(pack);
            dev.warp_point = point;
        }
        if let Some(k) = v.split(',').find_map(|t| t.trim().strip_prefix("speed=")?.parse::<usize>().ok()) {
            dev.speed = k.min(SPEEDS.len() - 1);
        }
    }
    // "view=NAME" (or "view=NAME:D"): the free camera D units (default 4) in front of the named
    // character, looking at its chest; tried at frame 30 and again at frame 400 (after a
    // developer boss fight has loaded its world).
    if *frames == 30 || (*frames == 400 && dev.free.is_none()) {
        let v = crate::envs::var("NEOPETS_DEV").unwrap_or_default();
        // "fx=k[:d[:yaw]]": the free camera d units (default 8) out from placed effect record
        // k along its direction (or the given yaw), 1.5 up, looking at it.
        if let Some(arg) = v.split(',').find_map(|t| t.trim().strip_prefix("fx=")) {
            let mut it = arg.split(':');
            let k = it.next().unwrap_or("0");
            let d: f32 = it.next().and_then(|d| d.parse().ok()).unwrap_or(8.0);
            // An optional third field: the view direction's yaw in degrees (default: the
            // record's third frame row).
            let yaw: Option<f32> = it.next().and_then(|a| a.parse::<f32>().ok()).map(f32::to_radians);
            if let Some(r) = k.parse::<usize>().ok().and_then(|k| play.play.world.placed_effects.get(k)) {
                let p = Vec3::from(r.position);
                let dir = yaw.map_or_else(|| Vec3::new(r.frame[2][0], 0.0, r.frame[2][2]).normalize_or(Vec3::Z), |a| Vec3::new(a.sin(), 0.0, a.cos()));
                let pos = p + dir * d + Vec3::Y * 1.5;
                let to = p - pos;
                dev.free = Some(FreeCam { pos, yaw: to.x.atan2(to.z), pitch: (to.y / to.length()).asin() });
            }
        }
        // "hero=d" (diagnostic): the free camera d in front of player 1, looking at its face.
        if let Some(d) = v.split(',').find_map(|t| t.trim().strip_prefix("hero=")).and_then(|d| d.parse::<f32>().ok()) {
            let p = Vec3::from(play.play.player.loco.position());
            let f = Vec3::from(play.play.player.loco.facing);
            let f = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::Z);
            let pos = p + f * d + Vec3::Y * 2.4;
            let to = p + Vec3::Y * 2.0 - pos;
            dev.free = Some(FreeCam { pos, yaw: to.x.atan2(to.z), pitch: (to.y / to.length()).asin() });
        }
        if let Some(arg) = v.split(',').find_map(|t| t.trim().strip_prefix("view=")) {
            let (name, d) = arg.split_once(':').map_or((arg, 4.0), |(n, d)| (n, d.parse().unwrap_or(4.0)));
            if let Some(c) = play.play.characters.iter().find(|c| c.name == name) {
                let p = Vec3::from(c.position);
                let f = Vec3::new(c.facing[0], 0.0, c.facing[2]).normalize_or(Vec3::Z);
                let pos = p + f * d + Vec3::Y * 2.2;
                let to = p + Vec3::Y * 1.8 - pos;
                dev.free = Some(FreeCam { pos, yaw: to.x.atan2(to.z), pitch: (to.y / to.length()).asin() });
            }
        }
    }
    if *frames == 30 {
        let v = crate::envs::var("NEOPETS_DEV").unwrap_or_default();
        if v.contains("free") && dev.free.is_none() {
            toggle_free(&mut dev);
            if let Some(fc) = dev.free.as_mut() {
                let f = fc.forward();
                // "freehigh" backs much further away and looks down more, for overviews;
                // "freeturn" stays at the camera and looks the other way (for rooms).
                if v.contains("freeturn") {
                    fc.yaw += std::f32::consts::PI;
                } else {
                    let (back, up, tilt) = if v.contains("freehigh") { (90.0, 70.0, 0.6) } else { (25.0, 15.0, 0.35) };
                    fc.pos += -f * back + Vec3::Y * up;
                    fc.pitch -= tilt;
                }
            }
        }
    }
    // NEOPETS_DEV_WARPLOOP="T:a,b,...": once play reaches tick T in each world, a developer warp
    // to the next pack of the list in turn, 30 times (diagnostic, for leaks across loads; the
    // memory comes from the ASSETS trace and the test's sampling).
    if let Some((t, packs)) = crate::envs::var("NEOPETS_DEV_WARPLOOP").ok().as_deref().and_then(|v| v.split_once(':')).map(|(a, b)| (a.trim().parse::<u64>().unwrap_or(600), b.split(',').filter_map(|p| p.trim().parse::<u32>().ok()).collect::<Vec<_>>())) {
        static DONE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        static LAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
        let n = DONE.load(std::sync::atomic::Ordering::Relaxed);
        if !packs.is_empty() && n < 30 && play.play.ticks >= t && dev.warp.is_none() && LAST.swap(play.play.generation, std::sync::atomic::Ordering::Relaxed) != play.play.generation {
            DONE.store(n + 1, std::sync::atomic::Ordering::Relaxed);
            dev.warp = Some(packs[n % packs.len()]);
            info!("warp loop {}: to {}", n + 1, packs[n % packs.len()]);
        }
    }
    // NEOPETS_DEV_REEDAT=T: the developer menu's Reed field once play reaches tick T
    // (diagnostic, for the reed field online).
    if let Some(t) = crate::envs::var("NEOPETS_DEV_REEDAT").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
        static REED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if play.play.ticks >= t && !REED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            info!("{}", play.play.enter_reed_field());
        }
    }
    // NEOPETS_DEV_KILLAT=T: the developer menu's enemy defeat once play reaches tick T (diagnostic, for the level
    // editor's defeat events).
    if let Some(t) = crate::envs::var("NEOPETS_DEV_KILLAT").ok().and_then(|v| v.trim().parse::<u64>().ok()) {
        static KILL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if play.play.ticks >= t && !KILL.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let (tick, n) = (play.play.ticks, play.play.dev_kill_enemies());
            info!("developer kill on tick {tick}: {n} enemies hit");
        }
    }
    // NEOPETS_DEV_BOSS=n: the boss fight request for boss n, once, a second in (diagnostic).
    if *frames == 60 {
        if let Some(n) = crate::envs::var("NEOPETS_DEV_BOSS").ok().and_then(|v| v.parse::<usize>().ok()).filter(|&n| n < crate::play::BOSSES.len()) {
            dev.boss = Some(n);
        }
    }
    // NEOPETS_DEV_QUEST: every quest item (category 7) given, two seconds in (diagnostic, for
    // the item screen's Quest-items tab).
    if *frames == 120 && crate::envs::var_os("NEOPETS_DEV_QUEST").is_some() {
        let ids = play.play.items_of_category(7);
        for &id in &ids {
            play.play.give(id);
        }
        info!("Developer quest items: {ids:?}");
    }
    // NEOPETS_DEV_NP=n: the wallet set to n Neopoints ten seconds in, after a boss fight's setup
    // (diagnostic, for the item screens' balance).
    if *frames == 600 {
        if let Some(n) = crate::envs::var("NEOPETS_DEV_NP").ok().and_then(|v| v.trim().parse::<i32>().ok()) {
            play.play.state.neopoints = n;
        }
    }
    // NEOPETS_DEV="drop": the coin drop (with item 160) a second after the options apply.
    if *frames == 90 && crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("drop") && !v.contains("drophere")) {
        info!("Developer drop: {} world items", play.play.dev_drop(160, 6.0));
    }
    // NEOPETS_DEV="drophere": the drop's coins alone at the hero's feet fifteen seconds in, after
    // a boss fight's setup (diagnostic, for the coin pickup showcase and caption).
    if *frames == 900 && crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("drophere")) {
        info!("Developer drop: {} world items", play.play.dev_drop(0, 0.0));
    }
    // NEOPETS_DEV="p2coins" (co-op): the same coins at player 2's feet fifteen seconds in
    // (diagnostic, for its pickup showing on its own view alone).
    if *frames == 900 && crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("p2coins")) && !play.play.others.is_empty() {
        play.play.swap_player(0);
        let n = play.play.dev_drop(0, 0.0);
        play.play.swap_player(0);
        info!("Developer drop at player 2: {n} world items");
    }
    // With "chars": the world and its characters (name, pack, active) logged ten seconds in.
    if *frames == 600 && crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("chars")) {
        let p = &play.play;
        let list: Vec<String> = p.characters.iter().map(|c| format!("{} {}{}", c.name, c.pack, if c.inactive || c.deactivated { " (off)" } else { "" })).collect();
        let flags: Vec<String> = [2, 3, 4, 5, 6, 124, 126, 143, 145, 146, 148, 149].iter().map(|&f| format!("{f}:{}", u8::from(p.state.flag(f)))).collect();
        info!("Developer ticks: {} after {} frames", p.ticks, *frames);
        info!("Developer chars: world {} other {:?} hero {:?} flags [{}]: {}", p.world.pack, p.other.as_ref().map(|w| w.pack), p.player.loco.position(), flags.join(" "), list.join(", "));
    }
    // With "objnear": the drawn objects near the hero logged ten seconds in (diagnostic).
    if *frames == 600 && crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("objnear")) {
        info!("Developer objects: {}", play.play.objects_near());
    }
    // With "placed": the active placed records logged ten seconds in (diagnostic).
    if *frames == 600 && crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("placed")) {
        info!("Developer placed: {}", play.play.placed_summary());
        info!("Developer placed gates: {}", play.play.placed_gates());
    }
    // With "drophere" or "log": each new pickup and boss state change logged (diagnostic).
    if crate::envs::var("NEOPETS_DEV").is_ok_and(|v| v.contains("drophere") || v.contains("log")) {
        static LAST: std::sync::Mutex<(String, String)> = std::sync::Mutex::new((String::new(), String::new()));
        if let Ok(mut last) = LAST.lock() {
            if last.0 != play.play.last_pickup {
                last.0.clone_from(&play.play.last_pickup);
                info!("Developer log: {}", last.0);
            }
            if last.1 != play.play.last_boss {
                last.1.clone_from(&play.play.last_boss);
                info!("Developer log: {}", last.1);
            }
        }
    }
    dev.swallow = false;
    let pad = |b: GamepadButton| gamepads.iter().any(|g| g.just_pressed(b));
    let pad_held = |b: GamepadButton| gamepads.iter().any(|g| g.pressed(b));
    // The chord: every one of its buttons held, the last pressed this frame (not while the
    // bindings page is up, where the chord is being set).
    let chord_fired = !page.open && gamepads.iter().any(|g| crate::bindings::chord_fired(&bindings.dev_chord, |b| g.pressed(b), |b| g.just_pressed(b)));
    // Dev mode (the Gameplay page; this build's option): the developer tools' keys work only
    // while it is on. Turning it off closes the menu, ends the free camera, the pause, the
    // performance overlay and the cheats (diagnostic switches such as NEOPETS_FREECAM still
    // work with it off: they are set at the start, not by a key).
    let on = settings.dev_mode;
    if std::mem::replace(&mut *was_on, on) && !on {
        dev.open = false;
        dev.free = None;
        dev.speed = NORMAL;
        dev.step = false;
        perf.on = false;
        play.play.cheats = Default::default();
        info!("Dev mode off: the developer tools are closed and the cheats are off");
    }
    let keys_on = |k: KeyCode| on && keys.just_pressed(k);
    let chord_fired = on && chord_fired;
    // F8: the view to private/views.txt (the world, the hero's position and the drawn camera),
    // one numbered line per press, for reproducing what the player sees (a test tool of this
    // build). NEOPETS_VIEW=n (or "last") starts there again.
    if keys_on(KeyCode::F8) {
        if let Some(t) = cameras.iter().next() {
            let fc = dev.free.unwrap_or_else(|| FreeCam::from_transform(t));
            let h = play.play.player.loco.position();
            let path = "private/views.txt";
            let n = std::fs::read_to_string(path).map_or(0, |s| s.lines().filter(|l| l.starts_with("view ")).count()) + 1;
            let line = format!(
                "view {n}: pack {} hero {:.2},{:.2},{:.2} cam {:.3},{:.3},{:.3},{:.5},{:.5} tick {}
",
                play.play.world.pack, h[0], h[2], h[1], fc.pos.x, fc.pos.y, fc.pos.z, fc.yaw, fc.pitch, play.play.ticks
            );
            let _ = std::fs::create_dir_all("private");
            match std::fs::OpenOptions::new().create(true).append(true).open(path).and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes())) {
                Ok(()) => {
                    info!("Saved {}", line.trim());
                    dev.toast = Some((format!("View {n} saved (F8)"), 150));
                }
                Err(e) => error!("F8: could not write {path}: {e}"),
            }
        }
    }
    // The Cloud Beast fight's one-time hint (this build's addition), on the same toast.
    if let Some(h) = play.play.cloud_hint.take() {
        dev.toast = Some((h, 480));
    }
    if let Some((_, f)) = dev.toast.as_mut() {
        *f = f.saturating_sub(1);
        if *f == 0 {
            dev.toast = None;
        }
    }
    // NEOPETS_VIEW=n or "last": the camera of saved view n, as the free camera, once play has
    // run a second (the world and the hero position come from the launch: --pack and --start).
    if *frames == 60 {
        if let Some(v) = crate::envs::var("NEOPETS_VIEW").ok() {
            let text = std::fs::read_to_string("private/views.txt").unwrap_or_default();
            let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("view ")).collect();
            let line = if v == "last" { lines.last().copied() } else { lines.iter().copied().find(|l| l.starts_with(&format!("view {v}:"))) };
            if let Some(cam) = line.and_then(|l| l.split(" cam ").nth(1)).and_then(|r| r.split_whitespace().next()) {
                let n: Vec<f32> = cam.split(',').filter_map(|x| x.parse().ok()).collect();
                if n.len() == 5 {
                    dev.free = Some(FreeCam { pos: Vec3::new(n[0], n[1], n[2]), yaw: n[3], pitch: n[4] });
                }
            }
        }
    }
    // NEOPETS_FREECAM="x,y,z,yaw,pitch[,frame]": the free camera there (diagnostic, for screenshots
    // of a place without a saved view), from frame 60 or the frame given. A later frame lets a
    // scene's dialog close first, since the free camera holds back the hero's input.
    if *frames >= 60 {
        if let Some(n) = crate::envs::var("NEOPETS_FREECAM").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<f32>>()) {
            if matches!(n.len(), 5 | 6) && *frames == n.get(5).map_or(60, |&f| f as u32) {
                dev.free = Some(FreeCam { pos: Vec3::new(n[0], n[1], n[2]), yaw: n[3], pitch: n[4] });
            }
        }
    }
    if keys_on(KeyCode::F1) || chord_fired {
        dev.open = !dev.open;
        dev.swallow = true;
        if chord_fired {
            return;
        }
    }
    // B on a picked row goes back to moving between the rows; the menu stays open.
    if dev.open && dev.editing.is_some() && pad(GamepadButton::East) {
        dev.editing = None;
        dev.note.clear();
        return;
    }
    if dev.open && (keys.just_pressed(KeyCode::Escape) || pad(GamepadButton::East)) {
        dev.open = false;
        dev.swallow = true;
        return;
    }
    if keys_on(KeyCode::F2) {
        toggle_free(&mut dev);
    }
    // B ends the free camera while the menu is closed.
    if !dev.open && dev.free.is_some() && pad(GamepadButton::East) {
        dev.free = None;
        dev.swallow = true;
        return;
    }
    // T or the gamepad's Y while the free camera is on: the hero to the ground under the camera,
    // facing the way it looks, and the free camera ends (a test tool of this build).
    if !dev.open && (keys.just_pressed(KeyCode::KeyT) || pad(GamepadButton::North)) {
        if let Some(fc) = dev.free {
            let f = fc.forward();
            if play.play.dev_place([fc.pos.x, fc.pos.y, fc.pos.z], [f.x, 0.0, f.z]) {
                dev.free = None;
                dev.swallow = true;
                dev.toast = Some(("Tor moved here".into(), 90));
                return;
            }
            dev.toast = Some(("No ground under the camera".into(), 90));
        }
    }
    if keys_on(KeyCode::F4) {
        dev.speed = if dev.speed == 0 { NORMAL } else { 0 };
    }
    if keys_on(KeyCode::F5) && dev.speed == 0 {
        dev.step = true;
    }
    if !dev.open {
        dev.editing = None;
        return;
    }
    // Up and down move within the cursor's column (wrapping); LT or RT (Tab) jump to the other
    // column at the same height, and so do Left and Right on a row with no value to change. On a
    // controller Left and Right jump on every row until the row is picked with A (`editing`).
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) || pad(GamepadButton::DPadDown) {
        dev.cursor = column_step(dev.cursor, 1);
    }
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) || pad(GamepadButton::DPadUp) {
        dev.cursor = column_step(dev.cursor, -1);
    }
    // A pick ends when the cursor leaves its row (Up, Down, or the mouse).
    if dev.editing.is_some_and(|r| r != dev.cursor) {
        dev.editing = None;
        dev.note.clear();
    }
    let sideways = keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA);
    let pad_sideways = pad(GamepadButton::DPadRight) || pad(GamepadButton::DPadLeft);
    if keys.just_pressed(KeyCode::Tab) || pad(GamepadButton::LeftTrigger2) || pad(GamepadButton::RightTrigger2) || (sideways && kind(ENTRIES[dev.cursor]) != Kind::Choice) || (pad_sideways && pad_sideways_moves(dev.cursor, dev.editing)) {
        dev.cursor = other_column(dev.cursor);
        if dev.editing.take().is_some() {
            dev.note.clear();
        }
        return;
    }
    // A on a row with a value picks it; A on the picked row applies it (a live row's just ends the pick).
    if pad(GamepadButton::South) {
        if pad_a_picks(dev.cursor, dev.editing) {
            dev.editing = Some(dev.cursor);
            dev.note = if live(ENTRIES[dev.cursor]) { "Left and Right change it; A or B when done" } else { "Left and Right change it, A applies, B goes back" }.into();
            return;
        }
        if dev.editing.take().is_some() && live(ENTRIES[dev.cursor]) {
            dev.note.clear();
            return;
        }
    }
    let tens = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) || pad_held(GamepadButton::LeftTrigger) || pad_held(GamepadButton::RightTrigger);
    let step: i32 = if tens { 10 } else { 1 };
    let delta = if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) || pad(GamepadButton::DPadRight) {
        step
    } else if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) || pad(GamepadButton::DPadLeft) {
        -step
    } else {
        std::mem::take(&mut dev.click_step) * step
    };
    let entry = ENTRIES[dev.cursor];
    if let Some(x) = dev.haste_drag.take() {
        play.play.cheats.haste = (x * crate::play::Cheats::HASTE_TOP as f32).round() as u8;
    }
    if delta != 0 {
        match entry {
            Entry::Group => dev.group_at = (dev.group_at as i32 + delta.signum()).rem_euclid(crate::play::DEV_GROUPS.len() as i32) as usize,
            Entry::Extra => dev.extra_at = (dev.extra_at as i32 + delta.signum()).rem_euclid(EXTRAS.len() as i32) as usize,
            Entry::Haste => {
                play.play.cheats.haste = (play.play.cheats.haste as i32 + delta).clamp(0, crate::play::Cheats::HASTE_TOP as i32) as u8;
            }
            Entry::Neopoints => dev.amount = (dev.amount as i32 + delta.signum()).clamp(0, AMOUNTS.len() as i32 - 1) as usize,
            Entry::Item => dev.item = (dev.item as i32 + delta).clamp(0, play.play.items.items.len().saturating_sub(1) as i32) as u16,
            Entry::Weapon => {
                let n = weapons(&play.play).len().max(1) as i32;
                dev.weapon_at = (dev.weapon_at as i32 + delta).rem_euclid(n) as usize;
            }
            Entry::Armour => {
                let n = armours(&play.play).len().max(1) as i32;
                dev.armour_at = (dev.armour_at as i32 + delta).rem_euclid(n) as usize;
            }
            Entry::Shield => {
                let n = shields(&play.play).len().max(1) as i32;
                dev.shield_at = (dev.shield_at as i32 + delta).rem_euclid(n) as usize;
            }
            Entry::Flag => dev.flag = (dev.flag as i32 + delta).clamp(0, u16::MAX as i32) as u16,
            Entry::CollisionLayer => dev.debug.collision_layer = (dev.debug.collision_layer as i32 + delta.signum()).rem_euclid(crate::debug_tools::LAYERS.len() as i32) as usize,
            Entry::Warp => {
                let n = worlds(&play.play).len().max(1) as i32;
                dev.warp_at = (dev.warp_at as i32 + delta).rem_euclid(n) as usize;
            }
            Entry::BossFight => dev.boss_at = (dev.boss_at as i32 + delta.signum()).rem_euclid(crate::play::BOSSES.len() as i32) as usize,
            Entry::BossAttack => {
                let n = play.play.dev_boss_attacks().map_or(1, |(_, list)| list.len().max(1)) as i32;
                dev.attack_at = ((dev.attack_at as i32).rem_euclid(n) + delta.signum()).rem_euclid(n) as usize;
            }
            Entry::Speed => dev.speed = (dev.speed as i32 + delta.signum()).clamp(0, SPEEDS.len() as i32 - 1) as usize,
            Entry::Start => {
                let n = play.play.dev_start_points().max(1) as i32;
                dev.start = (dev.start as i32 + delta).rem_euclid(n) as usize;
            }
            _ => {}
        }
    }
    let clicked = std::mem::take(&mut dev.clicked);
    if !(keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) || keys.just_pressed(KeyCode::Space) || pad(GamepadButton::South) || clicked) {
        return;
    }
    let p = &mut play.play;
    let on = |b: bool| if b { "on" } else { "off" };
    dev.note = match entry {
        Entry::God => {
            p.cheats.god = !p.cheats.god;
            format!("God mode {}", on(p.cheats.god))
        }
        Entry::OneHit => {
            p.cheats.one_hit = !p.cheats.one_hit;
            format!("One-hit kill {}", on(p.cheats.one_hit))
        }
        Entry::Magic => {
            p.cheats.magic = !p.cheats.magic;
            format!("Infinite magic {}", on(p.cheats.magic))
        }
        Entry::Spin => {
            p.cheats.spin = !p.cheats.spin;
            format!("Endless spin {}", on(p.cheats.spin))
        }
        Entry::Swarm => {
            p.cheats.swarm = !p.cheats.swarm;
            format!("Every enemy attacks {}", on(p.cheats.swarm))
        }
        Entry::Charge => {
            p.cheats.charge = !p.cheats.charge;
            format!("Infinite Mote charge {}", on(p.cheats.charge))
        }
        Entry::FreeCam => {
            toggle_free(&mut dev);
            // Turned on from the menu: the menu closes so the camera can move at once (it is
            // held still while the menu is open).
            if dev.free.is_some() {
                dev.open = false;
                dev.swallow = true;
            }
            format!("Free camera {}", on(dev.free.is_some()))
        }
        Entry::Neopoints => {
            let a = AMOUNTS[dev.amount];
            p.state.neopoints = p.state.neopoints.saturating_add(a);
            format!("+{a} NP (now {})", p.state.neopoints)
        }
        Entry::Heal => {
            p.dev_heal();
            "Both heroes healed and their magic refilled".into()
        }
        Entry::Restoratives => match p.dev_give_restoratives() {
            (0, _) => "No healing or magic items in the item table".into(),
            (kinds, 0) => format!("Already holding a full stack of all {kinds} healing and magic items"),
            (kinds, n) => format!("Gave {n} healing and magic items ({kinds} kinds, up to {} of each)", crate::play::RESTORATIVE_STACK),
        },
        Entry::Motes => {
            for id in 160..=173 {
                p.give(id);
            }
            "Gave every Mote (charge 100 each)".into()
        }
        Entry::Noclip => {
            p.cheats.noclip = !p.cheats.noclip;
            format!("No clip {}", on(p.cheats.noclip))
        }
        Entry::Weapon => match weapons(p).get(dev.weapon_at).copied() {
            Some(id) => {
                p.give(id);
                format!("Gave weapon {id} ({}); a higher id already held stays equipped", p.item_label(id))
            }
            None => "No weapons in the item table".into(),
        },
        Entry::Armour => match armours(p).get(dev.armour_at).copied() {
            Some(id) => {
                p.dev_wear(id);
                format!("Wearing {id} ({})", p.item_label(id))
            }
            None => "No armour in the item table".into(),
        },
        // The shield given and put on (the hero's other shields of its kind go, as for armour).
        Entry::Shield => match shields(p).get(dev.shield_at).copied() {
            Some(id) => {
                p.dev_wear(id);
                format!("Holding shield {id} ({})", p.item_label(id))
            }
            None => "No shields in the item table".into(),
        },
        Entry::Item => {
            p.give(dev.item);
            format!("Gave item {} ({})", dev.item, p.item_label(dev.item))
        }
        Entry::Hero => {
            let before = p.hero_index;
            p.trace_select_hero(1 - before);
            if p.hero_index == before { "No other hero to switch to here".into() } else { format!("Now playing hero {}", p.hero_index) }
        }
        Entry::Flag => {
            let f = dev.flag;
            let v = !p.state.flag(f);
            p.state.set(f, v);
            format!("Story flag {f} {}", if v { "set" } else { "cleared" })
        }
        Entry::Speed => {
            dev.speed = NORMAL;
            "Normal speed".into()
        }
        Entry::Group => {
            let (name, pack, region) = crate::play::DEV_GROUPS[dev.group_at];
            dev.warp = Some(pack);
            dev.group = Some(region);
            format!("Going to the cut group {name} (world pack {pack}, region {region})")
        }
        Entry::Extra => {
            let (pack, name, point) = EXTRAS[dev.extra_at];
            dev.warp = Some(pack);
            dev.warp_point = point;
            format!("Teleporting to {name} (world pack {pack}); the Warp row brings you back")
        }
        Entry::Haste => {
            p.cheats.haste = 0;
            "Hero Haste off".into()
        }
        Entry::Kill => format!("Defeated {} enemies here", p.dev_kill_enemies()),
        Entry::Spawn => {
            dev.want_picker = true;
            String::new()
        }
        Entry::Whinny => p.dev_spawn_whinny(),
        Entry::CloudBeast => p.dev_cloud_beast(),
        Entry::ReedField => p.enter_reed_field(),
        Entry::BossFight => {
            let b = crate::play::BOSSES[dev.boss_at % crate::play::BOSSES.len()];
            dev.boss = Some(dev.boss_at % crate::play::BOSSES.len());
            // The menu closes so the fight starts in view (the press is not passed to play).
            dev.open = false;
            dev.swallow = true;
            format!("Starting the {} fight (world pack {})", b.name, b.pack)
        }
        // Once a boss takes it the menu closes, so the attack is seen (the press is not passed to
        // play); a refusal stays open with its note.
        Entry::BossAttack => {
            let n = p.dev_boss_attacks().map_or(1, |(_, list)| list.len().max(1));
            let (taken, note) = p.dev_boss_attack(dev.attack_at % n);
            if taken {
                dev.open = false;
                dev.swallow = true;
            }
            note
        }
        Entry::Drop => format!("Dropped {} world items", p.dev_drop(dev.item, 6.0)),
        Entry::Start => {
            if p.dev_go_start(dev.start) { format!("To start point {}", dev.start) } else { "No start points here".into() }
        }
        Entry::LevelEditor => {
            dev.want_editor = true;
            dev.open = false;
            dev.swallow = true;
            String::new()
        }
        Entry::ToCamera => match dev.free {
            Some(fc) => {
                p.place_at(fc.pos.x, fc.pos.z, fc.pos.y);
                "Hero moved under the free camera".into()
            }
            None => "Turn the free camera on first".into(),
        },
        Entry::Report => {
            dev.debug.report = true;
            dev.open = false;
            "Saving a bug report".into()
        }
        Entry::Inspector => {
            dev.debug.inspector = !dev.debug.inspector;
            format!("Inspector {}", if dev.debug.inspector { "on" } else { "off" })
        }
        Entry::Collision => {
            // Off, on, then lines alone on black.
            (dev.debug.collision, dev.debug.lines_only) = match (dev.debug.collision, dev.debug.lines_only) {
                (false, _) => (true, false),
                (true, false) => (true, true),
                (true, true) => (false, false),
            };
            format!("Collision view: {}", if dev.debug.lines_only { "lines only" } else if dev.debug.collision { "on" } else { "off" })
        }
        Entry::Gallery => {
            dev.debug.gallery = true;
            dev.open = false;
            dev.swallow = true;
            "Item gallery: PageUp and PageDown change page, Home closes".into()
        }
        Entry::CollisionLayer => {
            dev.debug.collision_layer = (dev.debug.collision_layer + 1) % crate::debug_tools::LAYERS.len();
            format!("Collision shows: {}", crate::debug_tools::LAYERS[dev.debug.collision_layer].0)
        }
        Entry::Wireframe => {
            dev.debug.wireframe = (dev.debug.wireframe + 1) % 3;
            format!("Wireframe: {}", crate::debug_tools::wireframe_name(dev.debug.wireframe))
        }
        Entry::EventLog => {
            dev.debug.log = !dev.debug.log;
            format!("Event log {}", if dev.debug.log { "on" } else { "off" })
        }
        Entry::AimMarker => {
            dev.debug.no_aim_marker = !dev.debug.no_aim_marker;
            format!("Aim marker {}", if dev.debug.no_aim_marker { "off" } else { "on" })
        }
        Entry::HideHud => {
            dev.debug.hide_hud = !dev.debug.hide_hud;
            format!("HUD {}", if dev.debug.hide_hud { "hidden" } else { "shown" })
        }
        Entry::Maps => {
            for n in 1..=46 {
                p.map_held(n);
            }
            "Every treasure map held".into()
        }
        Entry::Warp => match worlds(p).get(dev.warp_at).copied() {
            Some(pack) => {
                dev.warp = Some(pack);
                match area(&dev, pack) {
                    Some(n) => format!("Warping to {n} (world pack {pack})"),
                    None => format!("Warping to world pack {pack}"),
                }
            }
            None => "No world list".into(),
        },
    };
}

/// The free camera: moves and looks, then replaces the play camera's pose (after the play's
/// frame has set it).
pub fn free_camera(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, motion: Res<AccumulatedMouseMotion>, gamepads: Query<&Gamepad>, mut dev: ResMut<DevMenu>, mut cameras: Query<&mut Transform, With<Orbit>>) {
    let _span = crate::perf::span("free_camera");
    let open = dev.open;
    // In the level editor, as in Unity, the letter keys fly only while the right mouse button is held (W, E and
    // R pick its tools otherwise); the arrow keys always move.
    let held = mouse.pressed(MouseButton::Right) && !(dev.editor_open && dev.editor_no_look);
    let letters = !dev.editor_open || held;
    let typing = dev.editor_open && dev.editor_typing;
    // Alt and the right button zoom in the level editor (as in Unity), so they don't look.
    let alt_zoom = dev.editor_open && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let Some(fc) = dev.free.as_mut() else { return };
    let dt = time.delta_secs().min(0.1);
    if !open {
        let key = |k: &[KeyCode]| if !typing && k.iter().any(|&c| keys.pressed(c) && (letters || !matches!(c, KeyCode::KeyW | KeyCode::KeyA | KeyCode::KeyS | KeyCode::KeyD | KeyCode::KeyE | KeyCode::KeyQ))) { 1.0 } else { 0.0 };
        let turn = 1.6 * dt;
        fc.yaw += (key(&[KeyCode::KeyJ]) - key(&[KeyCode::KeyL])) * turn;
        fc.pitch += (key(&[KeyCode::KeyI]) - key(&[KeyCode::KeyK])) * turn;
        if held && !alt_zoom {
            fc.yaw -= motion.delta.x * 0.004;
            fc.pitch -= motion.delta.y * 0.004;
        }
        // The controller: sticks past a small dead zone, triggers as rise and sink.
        let dead = |v: Vec2| if v.length() > 0.15 { v } else { Vec2::ZERO };
        let (mut stick, mut look, mut lift, mut fast) = (Vec2::ZERO, Vec2::ZERO, 0.0, false);
        for g in &gamepads {
            stick += dead(g.left_stick());
            look += dead(g.right_stick());
            lift += g.get(GamepadButton::RightTrigger2).unwrap_or(0.0) - g.get(GamepadButton::LeftTrigger2).unwrap_or(0.0);
            fast |= g.pressed(GamepadButton::South);
        }
        fc.yaw -= look.x * turn;
        fc.pitch += look.y * turn;
        fc.pitch = fc.pitch.clamp(-1.5, 1.5);
        let fast = fast || keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let speed = if fast { 120.0 } else { 30.0 } * dt;
        let f = fc.forward();
        let right = Vec3::new(-fc.yaw.cos(), 0.0, fc.yaw.sin());
        let ahead = (key(&[KeyCode::KeyW, KeyCode::ArrowUp]) - key(&[KeyCode::KeyS, KeyCode::ArrowDown]) + stick.y).clamp(-1.0, 1.0);
        let side = (key(&[KeyCode::KeyD, KeyCode::ArrowRight]) - key(&[KeyCode::KeyA, KeyCode::ArrowLeft]) + stick.x).clamp(-1.0, 1.0);
        let up = (key(&[KeyCode::KeyE]) - key(&[KeyCode::KeyQ]) + lift).clamp(-1.0, 1.0);
        fc.pos += (f * ahead + right * side + Vec3::Y * up) * speed;
    }
    let pose = Transform::from_translation(fc.pos).looking_to(fc.forward(), Vec3::Y);
    for mut t in &mut cameras {
        *t = pose;
    }
}

/// The label and value of a row.
fn row_text(e: Entry, dev: &DevMenu, p: &crate::play::Play) -> (String, String) {
    let on = |b: bool| if b { "ON".to_string() } else { "OFF".to_string() };
    match e {
        Entry::God => ("God mode".into(), on(p.cheats.god)),
        Entry::OneHit => ("One-hit kill (any hit kills)".into(), on(p.cheats.one_hit)),
        Entry::Noclip => ("No clip (walk through walls)".into(), on(p.cheats.noclip)),
        Entry::Haste => ("Hero Haste".into(), if p.cheats.haste == 0 { "OFF".to_string() } else { format!("{}x", p.cheats.haste_factor()) }),
        Entry::Magic => ("Infinite magic".into(), on(p.cheats.magic)),
        Entry::Swarm => ("Every enemy attacks (no waiting in line)".into(), on(p.cheats.swarm)),
        Entry::Spin => ("Endless spin (hold attack)".into(), on(p.cheats.spin)),
        Entry::Charge => ("Infinite Mote charge".into(), on(p.cheats.charge)),
        Entry::FreeCam => ("Free camera (F2)".into(), on(dev.free.is_some())),
        Entry::Speed => ("Game speed (apply: 1x)".into(), speed_label(dev.speed)),
        Entry::ToCamera => ("Hero to the free camera".into(), String::new()),
        Entry::LevelEditor => ("Level editor (Insert)".into(), String::new()),
        Entry::Spawn => ("Spawn a character".into(), "List".to_string()),
        Entry::Group => (format!("Cut group: {}", crate::play::DEV_GROUPS[dev.group_at].0), format!("{} of {}", dev.group_at + 1, crate::play::DEV_GROUPS.len())),
        Entry::Extra => (format!("Teleport: {}", EXTRAS[dev.extra_at].1), format!("{} of {}", dev.extra_at + 1, EXTRAS.len())),
        Entry::Warp => {
            let w = worlds(p);
            let target = w.get(dev.warp_at).copied();
            let label = match target.and_then(|k| area(dev, k)) {
                Some(n) => format!("Warp to {n}"),
                None => "Warp".to_string(),
            };
            (label, target.map_or("-".to_string(), |k| k.to_string()))
        }
        Entry::Start => (format!("Start point ({} here)", p.dev_start_points()), dev.start.to_string()),
        Entry::Heal => ("Full heal and magic".into(), format!("{}/{} HP {}/{} MP", p.player.hero_hp, p.player.hero_max, p.player.hero_mp, p.player.hero_mp_max)),
        Entry::Restoratives => ("Give healing and magic items".into(), String::new()),
        Entry::Hero => (format!("Switch hero  (now {})", if p.hero_index == 0 { "Tor" } else { "Roberta" }), String::new()),
        Entry::Kill => ("Defeat every enemy here".into(), String::new()),
        Entry::Whinny => ("Spawn a Whinny here".into(), String::new()),
        Entry::CloudBeast => ("Spawn the Cloud Beast here (cut boss)".into(), String::new()),
        Entry::ReedField => ("Reed field (flat test world)".into(), String::new()),
        Entry::BossFight => {
            let n = crate::play::BOSSES.len();
            (format!("Boss fight: {}", crate::play::BOSSES[dev.boss_at % n].name), format!("{} of {n}", dev.boss_at % n + 1))
        }
        Entry::BossAttack => match p.dev_boss_attacks() {
            Some((_, list)) if !list.is_empty() => {
                let n = list.len();
                (format!("Boss attack: {}", list[dev.attack_at % n]), format!("{} of {n}", dev.attack_at % n + 1))
            }
            _ => ("Boss attack (no boss here)".into(), "-".into()),
        },
        Entry::Weapon => {
            let w = weapons(p);
            match w.get(dev.weapon_at) {
                Some(&id) => (format!("Weapon: {}", p.item_label(id)), format!("{} {}", if p.items.get(id).is_some_and(|i| i.kind == 3) { "Tor" } else { "Rob" }, dev.weapon_at + 1)),
                None => ("Give weapon".into(), "-".into()),
            }
        }
        Entry::Armour => match armours(p).get(dev.armour_at) {
            Some(&id) => (format!("Armour: {}", p.item_label(id)), format!("{} {}", if p.items.get(id).is_some_and(|i| i.kind == 4) { "Tor" } else { "Rob" }, dev.armour_at + 1)),
            None => ("Wear armour".into(), "-".into()),
        },
        Entry::Shield => match shields(p).get(dev.shield_at) {
            Some(&id) => (format!("Shield: {}", p.item_label(id)), format!("{} {}", if p.items.get(id).is_some_and(|i| i.kind == 5) { "Tor" } else { "Rob" }, dev.shield_at + 1)),
            None => ("Hold shield".into(), "-".into()),
        },
        Entry::Item => (format!("Item: {}", p.item_label(dev.item)), dev.item.to_string()),
        Entry::Drop => ("Drop coins + that item here".into(), String::new()),
        Entry::Motes => ("Give every Mote".into(), String::new()),
        Entry::Maps => ("Give every treasure map".into(), String::new()),
        Entry::Report => ("Save a bug report (End)".into(), String::new()),
        Entry::Inspector => ("Inspector".into(), on(dev.debug.inspector)),
        Entry::Collision => ("View (Enter to change)".into(), if dev.debug.lines_only { "Lines only".into() } else { on(dev.debug.collision) }),
        Entry::Gallery => ("Item gallery (every item)".into(), String::new()),
        Entry::CollisionLayer => ("Shows".into(), crate::debug_tools::LAYERS[dev.debug.collision_layer].0.to_string()),
        Entry::Wireframe => ("Wireframe (Enter to change)".into(), crate::debug_tools::wireframe_name(dev.debug.wireframe).into()),
        Entry::EventLog => ("Event log".into(), on(dev.debug.log)),
        Entry::HideHud => ("Hide HUD".into(), on(dev.debug.hide_hud)),
        Entry::AimMarker => ("Aim marker".into(), on(!dev.debug.no_aim_marker)),
        Entry::Neopoints => (format!("Add Neopoints ({} now)", p.state.neopoints), format!("+{}", AMOUNTS[dev.amount])),
        Entry::Flag => {
            let q = flag_quests(dev, dev.flag);
            let label = match q.iter().find(|e| e.0).or(q.first()) {
                Some((_, t, _)) => format!("Flag: {t}"),
                None => "Story flag".to_string(),
            };
            (label, format!("{} {}", dev.flag, if p.state.flag(dev.flag) { "set" } else { "clear" }))
        }
    }
}

/// A label's visible width in characters.
const FIT: usize = 28;

/// A label that fits one row (28 characters) as it is; a longer one keeps its kind ("Item: ",
/// "Boss fight: " and the like, up to the first ": ") in place and runs the rest as a marquee
/// at `t` seconds in the width left: its start held for 2 s, then scrolling left at 3
/// characters a second and wrapping round after a gap.
fn fit(s: String, t: f64) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= FIT {
        return s;
    }
    let kind = s.find(": ").map(|b| s[..b + 2].chars().count()).filter(|&k| k + 8 <= FIT).unwrap_or(0);
    let (head, rest) = chars.split_at(kind);
    let width = FIT - kind;
    const GAP: usize = 5;
    const RATE: f64 = 3.0;
    const HOLD: f64 = 2.0;
    let n = rest.len() + GAP;
    let phase = t.rem_euclid(HOLD + n as f64 / RATE);
    let start = (((phase - HOLD).max(0.0) * RATE) as usize).min(n - 1);
    head.iter().copied().chain((0..width).map(|k| rest.get((start + k) % n).copied().unwrap_or(' '))).collect()
}

/// The menu window's rows (labels, values, cursor and hover colours), the last result, and the
/// status box while the menu is closed.
#[allow(clippy::type_complexity)]
/// The F8 toast: one text node at the top middle while `DevMenu::toast` is set.
#[derive(Component)]
pub struct ViewToast;

/// The row the toast sits in, across the window's top (the toast centred in it).
#[derive(Component)]
pub struct ViewToastRow;

pub fn show_toast(mut commands: Commands, dev: Res<DevMenu>, mut toasts: Query<&mut Text, With<ViewToast>>, rows: Query<Entity, With<ViewToastRow>>) {
    match (&dev.toast, toasts.iter_mut().next()) {
        (Some((msg, _)), Some(mut t)) => {
            if t.0 != *msg {
                t.0 = msg.clone();
            }
        }
        (Some((msg, _)), None) => {
            // Centred at the top, a long line wrapping within 80% of the window (before, it began
            // at 42% across and a long line ran off the right edge).
            commands
                .spawn((
                    Node { position_type: PositionType::Absolute, top: px(16), left: px(0), width: percent(100), justify_content: JustifyContent::Center, ..default() },
                    GlobalZIndex(1000),
                    ViewToastRow,
                ))
                .with_children(|row| {
                    row.spawn((
                        Text::new(msg.clone()),
                        TextFont { font_size: bevy::text::FontSize::Px(26.0), ..default() },
                        TextColor(Color::srgb(1.0, 0.9, 0.4)),
                        TextLayout::justify(bevy::text::Justify::Center),
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                        Node { padding: UiRect::all(px(8)), max_width: Val::Vw(80.0), ..default() },
                        ViewToast,
                    ));
                });
        }
        (None, Some(_)) => {
            for e in &rows {
                commands.entity(e).despawn();
            }
        }
        (None, None) => {}
    }
}

pub fn show_panel(
    time: Res<Time<Real>>,
    dev: Res<DevMenu>,
    play: Option<Res<PlayState>>,
    mut boxes: Query<&mut Node, (With<DevPanel>, Without<DevWindow>)>,
    mut windows: Query<&mut Node, (With<DevWindow>, Without<DevPanel>)>,
    mut texts: Query<&mut Text, (With<DevText>, Without<DevLabel>, Without<DevValue>, Without<DevNote>)>,
    mut labels: Query<(&mut Text, &DevLabel), (Without<DevValue>, Without<DevNote>)>,
    mut values: Query<(&mut Text, &mut TextColor, &DevValue), (Without<DevLabel>, Without<DevNote>)>,
    mut notes: Query<&mut Text, (With<DevNote>, Without<DevLabel>, Without<DevValue>)>,
    mut details: Query<&mut Text, (With<DevDetail>, Without<DevNote>, Without<DevLabel>, Without<DevValue>, Without<DevText>)>,
    mut headers: Query<(&mut Text, &DevHeader), (Without<DevDetail>, Without<DevNote>, Without<DevLabel>, Without<DevValue>, Without<DevText>)>,
    mut fills: Query<&mut Node, (With<DevSliderFill>, Without<DevPanel>, Without<DevWindow>)>,
    mut rows: Query<(&Interaction, &DevRow, &mut BackgroundColor), Without<DevStep>>,
    mut arrows: Query<(&Interaction, &DevStep, &mut BackgroundColor), Without<DevRow>>,
    // Each row's label and when it was first shown: a changed label scrolls from its start.
    mut shown: Local<std::collections::HashMap<usize, (String, f64)>>,
) {
    let _span = crate::perf::span("show_panel");
    for mut n in &mut windows {
        let d = if dev.open && !dev.picking { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    // The level editor has its own panel and says what its camera does.
    let status = !dev.open && !dev.editor_open && (dev.free.is_some() || dev.speed != NORMAL);
    for mut n in &mut boxes {
        let d = if status { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    let Some(play) = play else { return };
    let p = &play.play;
    if dev.open {
        for (mut t, l) in &mut labels {
            let label = row_text(ENTRIES[l.0], &dev, p).0;
            let now = time.elapsed_secs_f64();
            let since = shown.entry(l.0).or_insert_with(|| (label.clone(), now));
            if since.0 != label {
                *since = (label.clone(), now);
            }
            let s = fit(label, now - since.1);
            if t.0 != s {
                t.0 = s;
            }
        }
        for (mut t, mut c, v) in &mut values {
            let s = row_text(ENTRIES[v.0], &dev, p).1;
            c.0 = match s.as_str() {
                "ON" => ON,
                "OFF" => OFF,
                // White on the picked row, whose gold would hide gold numbers.
                _ if dev.editing == Some(v.0) => TEXT,
                _ => GOLD,
            };
            if t.0 != s {
                t.0 = s;
            }
        }
        let filled = percent(p.cheats.haste as f32 / crate::play::Cheats::HASTE_TOP as f32 * 100.0);
        for mut n in &mut fills {
            if n.width != filled {
                n.width = filled;
            }
        }
        for (i, r, mut bg) in &mut rows {
            bg.0 = if dev.editing == Some(r.0) {
                ROW_PICKED
            } else if r.0 == dev.cursor {
                ROW_CURSOR
            } else if *i == Interaction::Hovered {
                ROW_HOVER
            } else {
                ROW
            };
        }
        for (i, step, mut bg) in &mut arrows {
            bg.0 = if *i == Interaction::None && dev.editing != Some(step.0) { ARROW } else { ARROW_HOVER };
        }
        for mut t in &mut notes {
            if t.0 != dev.note {
                t.0 = dev.note.clone();
            }
        }
        let d = detail(&dev, p);
        for mut t in &mut details {
            if t.0 != d {
                t.0 = d.clone();
            }
        }
        for (mut t, h) in &mut headers {
            let title = SECTIONS[h.0].0;
            let s = if title == "TRAVEL" {
                match area(&dev, p.world.pack) {
                    Some(n) => format!("TRAVEL  (now in {n}, {})", p.world.pack),
                    None => format!("TRAVEL  (now in world pack {})", p.world.pack),
                }
            } else {
                title.to_string()
            };
            if t.0 != s {
                t.0 = s;
            }
        }
    }
    if status {
        let mut s = String::new();
        if dev.speed != NORMAL && !dev.debug.gallery {
            s.push_str(&format!("GAME SPEED {} (F4 pause/resume, F5 step)\n", speed_label(dev.speed)));
        }
        if let Some(fc) = dev.free.filter(|_| !dev.debug.gallery) {
            s.push_str(&format!(
                "FREE CAMERA (F2 or B ends; T or Y moves Tor here) at ({:.1}, {:.1}, {:.1}): WASD or left stick move, E/Q or RT/LT up/down, J/L I/K, right stick or right-drag look, Shift or A fast; F12 names what the screen centre is on",
                fc.pos.x, fc.pos.y, fc.pos.z
            ));
        }
        for mut t in &mut texts {
            if t.0 != s {
                t.0 = s.clone();
            }
        }
    }
}

fn speed_label(k: usize) -> String {
    if k == 0 { "paused".into() } else { format!("{}x", SPEEDS[k]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_picks_a_row_with_a_value_first() {
        // The user's request of 2026-12-07: on a controller, Left and Right move between the columns
        // on the Warp row until A picks it; then they change it and A applies it.
        let warp = ENTRIES.iter().position(|&e| e == Entry::Warp).unwrap();
        let god = ENTRIES.iter().position(|&e| e == Entry::God).unwrap();
        assert!(pad_sideways_moves(warp, None) && pad_a_picks(warp, None));
        assert!(!pad_sideways_moves(warp, Some(warp)) && !pad_a_picks(warp, Some(warp)));
        // A on a switch applies it at once; a pick of another row does not hold this one.
        assert!(!pad_a_picks(god, None) && pad_sideways_moves(god, Some(warp)));
        assert!(live(Entry::Speed) && live(Entry::Haste) && !live(Entry::Warp) && !live(Entry::Weapon));
    }

    #[test]
    fn columns() {
        // Down wraps within the left column; the other column keeps the height.
        assert_eq!(column_step(LEFT - 1, 1), 0);
        assert_eq!(column_step(LEFT, -1), ENTRIES.len() - 1);
        assert_eq!(other_column(2), LEFT + 2);
        assert_eq!(other_column(ENTRIES.len() - 1), (ENTRIES.len() - 1 - LEFT).min(LEFT - 1));
        assert_eq!(other_column(other_column(3)), 3);
    }

    #[test]
    fn rows_follow_the_sections() {
        // The rows are the sections' entries in order; the one-hit kill sits under God mode, a switch.
        let flat: Vec<Entry> = SECTIONS.iter().flat_map(|s| s.1.iter().copied()).collect();
        assert!(flat == ENTRIES);
        assert_eq!(ENTRIES[1] as u8, Entry::OneHit as u8);
        assert!(kind(Entry::OneHit) == Kind::Toggle);
    }

    #[test]
    fn the_kept_row_is_read_back() {
        assert_eq!(read_cursor("7\n"), 7);
        assert_eq!(read_cursor(""), 0);
        assert_eq!(read_cursor("9999"), 0);
    }

    #[test]
    fn long_labels_scroll() {
        // A short label is kept; a long one holds its start, then scrolls and wraps.
        assert_eq!(super::fit("Full heal".into(), 9.0), "Full heal");
        let long = "Boss fight: The Darkest Faerie (final form)".to_string();
        let a = super::fit(long.clone(), 0.5);
        assert_eq!(a.chars().count(), super::FIT);
        assert!(long.starts_with(&a));
        // After the hold, 1 s scrolls the name 3 characters; "Boss fight: " stays put.
        let b = super::fit(long.clone(), 2.0 + 1.0);
        assert_eq!(b, format!("Boss fight: {}", long.chars().skip(12 + 3).take(super::FIT - 12).collect::<String>()));
    }
}

