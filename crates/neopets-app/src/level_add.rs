//! The level editor's Project panel (docs/LEVEL-EDITOR.md, part 3, laid out as Unity's Project window), a tool of
//! this build and not part of the game: folders of what can be put in a level from the disc (the characters the
//! developer menu's spawner lists, the placed objects of every world as models, and the item pickups), read from the
//! disc when the editor first opens (nothing is stored), shown as tiles with a picture of each (`asset_pics`); a tile
//! double-clicked is added ahead of the camera, and one dragged into the scene where it is let go
//! (`level_editor::add_thing`). A tile's star (or a right click) puts it in the Favourites folder, kept in the
//! editor's own settings file (`SETTINGS_FILE`) for the next run (user's report 372). The Sounds folder (part 41)
//! lists every sound of the game's sound banks: a double-click plays one, a right click names it (the user's own names,
//! kept beside the levels: `level_editor::sound_names_path`), and one dragged into the scene is a point's looping sound.
//! Part 44 (docs/EDITOR-ROADMAP.md, as Unity's Project search): All folders searches every folder at once, Solid and
//! World filter the tiles, the Recent folder lists what was placed last (kept in the settings file), a tile the
//! pointer rests on shows a bigger turning picture of its thing, a tile dragged into the scene shows a see-through
//! ghost where it will go, and Stamp places the picked tile's thing at each click in the view.
//! Part 56 (docs/EDITOR-ROADMAP.md, building kits): the Kits folder lists each disc world's walls, floors, roofs,
//! fences, stairs and rocks (`world_kit`, found by their shapes: this build's own grouping; rocks since report 395), by
//! kind in its own folders; a kit piece placed is solid by its box and snaps to the kit pieces near it
//! (`level_editor::kit_snap`; not a rock).

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use neopets_data::archive::ArchiveIndex;
use neopets_data::Disc;
use neopets_sim::level_edit::Thing;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError};

use crate::dev_spawn::{Group, SpawnEntry};
use crate::level_editor::ui::{self, font, Hit, Pane, Search};
use crate::level_editor::{Editor, EditorPanel};
use crate::orbit::Orbit;
use crate::PlayState;

/// The folders, as the tree shows them (name and depth): Favourites over the rest, as in Unity; "Assets" only heads
/// them.
const FOLDERS: [(&str, usize); 29] = [
    ("Favourites", 0),
    ("Assets", 0),
    ("Characters", 1),
    ("Enemies", 2),
    ("NPCs", 2),
    ("Bosses and others", 2),
    ("Models", 1),
    ("This world", 2),
    ("All worlds", 2),
    ("Items", 1),
    ("Plants", 1),
    ("Effects", 1),
    ("Ground textures", 1),
    ("Sounds", 1),
    ("Recent", 1),
    ("Prefabs", 1),
    ("World files", 1),
    ("Kits", 1),
    ("Walls", 2),
    ("Floors", 2),
    ("Roofs", 2),
    ("Fences", 2),
    ("Stairs", 2),
    ("Rocks", 2),
    ("Worlds", 1),
    ("Your worlds", 2),
    ("Game worlds", 2),
    ("Saved versions", 2),
    ("Templates", 1),
];
const FAVOURITES: usize = 0;
const ASSETS: usize = 1;
/// The user's own files (part 33): the prefabs saved, and the world files exported or to bring in.
const PREFABS: usize = 15;
const WORLD_FILES: usize = 16;
/// The things placed or picked last (part 44), the latest first.
const RECENT: usize = 14;
/// The building kits (part 56): every kit's pieces, then a folder for each kind (`neopets_sim::kit::KitKind::ALL`'s
/// order); their list.
const KITS: usize = 17;
const KIT_LIST: usize = 11;
/// The last kit kind's folder (Rocks).
const KITS_END: usize = 23;
/// Part 64: the worlds (File > Open): the user's own (also the Worlds folder's), the game's, and the open world's saved
/// versions; their lists.
const WORLDS: usize = 24;
const YOUR_WORLDS: usize = 25;
const GAME_WORLDS: usize = 26;
const VERSIONS: usize = 27;
/// Part 80: the templates (prefabs with blanks, templates.rs), put in with their blanks' defaults; their list.
const TEMPLATES: usize = 28;
const TEMPLATE_LIST: usize = 15;
const LISTS: usize = 16;
/// The folders a search across every folder looks in (part 44), in the tree's order: each thing once (not the
/// Favourites, Recent or This world, whose things are in the others too).
const SEARCHED: [usize; 11] = [2, 8, 9, PLANTS, EFFECTS, GROUND_TEXTURES, SOUNDS, PREFABS, WORLD_FILES, KITS, TEMPLATES];
/// The game's effects (part 38): a tile places one.
const EFFECTS: usize = 11;
/// The disc worlds' ground textures (part 40): a tile picks the texture brush's look (or the picked paint's).
const GROUND_TEXTURES: usize = 12;
/// The game's sounds (part 41): a tile plays one.
const SOUNDS: usize = 13;
/// The disc worlds' foliage (part 36): a tile picks the plant brush's plant.
const PLANTS: usize = 10;
/// The folder shown first: this world's models.
const FIRST: usize = 7;
const TILE_W: f32 = 88.0;
/// The folders' tree's width.
const TREE_W: f32 = 170.0;
const TILE_H: f32 = 94.0;
/// A tile's picture box.
const ICON: f32 = crate::asset_pics::PIC as f32;
/// The tiles made (more than a wide window shows).
const TILES: usize = 48;
/// The level editor's own settings (its favourites), kept between runs; this build's own file.
pub(crate) const SETTINGS_FILE: &str = "private/level-editor.txt";
/// The Recent folder's most (part 44).
const RECENT_MAX: usize = 24;
/// The seconds the pointer rests on a tile before its preview shows, and the hover preview's frames a second (its
/// turn takes `TURN_FRAMES` of them).
const HOVER_DELAY: f32 = 0.4;
const TURN_FPS: f32 = 8.0;
/// The World list's rows shown at once (the wheel moves them), and the bar's buttons: what each is, its words and its
/// width.
const WORLD_ROWS: usize = 18;
const BAR: [(ProjHit, &str, f32); 4] = [(ProjHit::Everywhere, "All folders", 78.0), (ProjHit::Solid, "Solid", 50.0), (ProjHit::World, "World: any", 170.0), (ProjHit::Stamp, "Stamp", 56.0)];

/// A Project bar button or a World list row (part 44; `Hit::Proj`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ProjHit {
    /// The search looks in every folder at once (Unity's search "In Assets"), not just the one open.
    Everywhere,
    /// Only models with solid parts of their own (what stops the hero when placed).
    Solid,
    /// The World filter's list opened, and its row k (counted from the first shown).
    World,
    WorldRow(usize),
    /// Stamp: each click in the view places the picked tile's thing.
    Stamp,
}

/// A thing in the Recent folder (part 44): what was placed or picked from the Project, as its settings line says it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Used {
    Thing(Thing),
    Effect(i32),
    Sound(u32, u32),
    Plant(u32, u32),
    /// A ground texture: its world, material group and the units one copy covers.
    Texture(u32, u32, f32),
    /// A prefab, by its name (its file's, without `.txt`).
    Prefab(String),
}

impl Used {
    /// What an entry of the Project is, to keep: a world file isn't kept (it becomes a world, not placed).
    fn of(e: &Entry) -> Option<Used> {
        if let Some(f) = &e.file {
            return (!is_world_file(f)).then(|| Used::Prefab(e.name.clone()));
        }
        if let Some((b, c)) = e.sound {
            return Some(Used::Sound(b, c));
        }
        if let Some((id, _)) = e.effect {
            return Some(Used::Effect(id));
        }
        if let Some((w, g, r)) = e.ground {
            return Some(Used::Texture(w, g, r));
        }
        if let Some((w, k)) = e.plant {
            return Some(Used::Plant(w, k));
        }
        matches!(e.thing, Thing::Model { .. } | Thing::Character { .. } | Thing::Item { .. }).then(|| Used::Thing(e.thing.clone()))
    }

    /// The same thing (a ground texture by its world and group).
    fn same(&self, o: &Used) -> bool {
        match (self, o) {
            (Used::Texture(a, b, _), Used::Texture(c, d, _)) => a == c && b == d,
            _ => self == o,
        }
    }

    /// Its settings line: `recent model P O`, `recent character R O`, `recent item I`, `recent effect ID`, `recent
    /// sound BANK CUE`, `recent plant WORLD KEY`, `recent texture WORLD GROUP REPEAT`, `recent prefab NAME`.
    fn line(&self) -> Option<String> {
        Some(match self {
            Used::Thing(Thing::Model { pack, object }) => format!("recent model {pack} {object}"),
            Used::Thing(Thing::Character { region, ordinal }) => format!("recent character {region} {ordinal}"),
            Used::Thing(Thing::Item { id }) => format!("recent item {id}"),
            Used::Thing(Thing::Scenery { .. } | Thing::SceneryNear { .. }) => return None,
            Used::Effect(id) => format!("recent effect {id}"),
            Used::Sound(b, c) => format!("recent sound {b} {c}"),
            Used::Plant(w, k) => format!("recent plant {w} {k}"),
            Used::Texture(w, g, r) => format!("recent texture {w} {g} {r}"),
            Used::Prefab(name) => format!("recent prefab {name}"),
        })
    }
}

/// The recent list a settings file names (part 44), in its order, each once, at most `RECENT_MAX`; other lines are
/// not its own.
pub(crate) fn parse_recent(text: &str) -> Vec<Used> {
    let mut out: Vec<Used> = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("recent ").map(str::trim_start) else { continue };
        let w: Vec<&str> = rest.split_whitespace().collect();
        let n = |k: usize| w.get(k).and_then(|x| x.parse::<u32>().ok());
        let used = match (w.first().copied(), w.len()) {
            (Some("model"), 3) => n(1).zip(n(2)).map(|(pack, object)| Used::Thing(Thing::Model { pack, object })),
            (Some("character"), 3) => n(1).zip(n(2)).map(|(region, ordinal)| Used::Thing(Thing::Character { region, ordinal })),
            (Some("item"), 2) => n(1).map(|id| Used::Thing(Thing::Item { id })),
            (Some("effect"), 2) => w[1].parse::<i32>().ok().map(Used::Effect),
            (Some("sound"), 3) => n(1).zip(n(2)).map(|(b, c)| Used::Sound(b, c)),
            (Some("plant"), 3) => n(1).zip(n(2)).map(|(world, key)| Used::Plant(world, key)),
            (Some("texture"), 4) => n(1).zip(n(2)).zip(w[3].parse::<f32>().ok().filter(|r| r.is_finite() && *r > 0.0)).map(|((world, group), r)| Used::Texture(world, group, r)),
            (Some("prefab"), k) if k >= 2 => Some(Used::Prefab(rest["prefab".len()..].trim().to_string())),
            _ => None,
        };
        if let Some(u) = used.filter(|u| !out.iter().any(|o| o.same(u))) {
            if out.len() < RECENT_MAX {
                out.push(u);
            }
        }
    }
    out
}

/// A settings file with this recent list: its other lines kept as they were, the list after them.
pub(crate) fn recent_text(old: &str, recent: &[Used]) -> String {
    let mut s = String::new();
    for line in old.lines().filter(|l| !l.trim_start().starts_with("recent ")) {
        s.push_str(line);
        s.push('\n');
    }
    if s.is_empty() {
        s.push_str("# The level editor's own settings (this build's, not the game's).\n");
    }
    for line in recent.iter().filter_map(Used::line) {
        s.push_str(&line);
        s.push('\n');
    }
    s
}

/// Where the recent list (and since report 405 the favourites) is kept: the editor's settings file; in a test's run
/// (a level script) a file beside the test's own levels (NEOPETS_LEVELS_DIR, a scenario's folder), or nowhere without
/// one (the user's settings are left alone, as the grid's are).
fn recent_path() -> Option<std::path::PathBuf> {
    match (crate::level_editor::scripted(), crate::envs::var_os("NEOPETS_LEVELS_DIR")) {
        (false, _) => Some(std::path::PathBuf::from(SETTINGS_FILE)),
        (true, Some(d)) => Some(std::path::PathBuf::from(d).join("level-editor.txt")),
        (true, None) => None,
    }
}

/// Whether Stamp can place a tile's thing (part 44): a model, character, item, effect, sound or prefab (a plant and a
/// ground texture are brushes', and a world file becomes a world).
fn stampable(e: &Entry) -> bool {
    match &e.file {
        Some(f) => !is_world_file(f),
        None => e.plant.is_none() && e.ground.is_none() && (e.effect.is_some() || e.sound.is_some() || matches!(e.thing, Thing::Model { .. } | Thing::Character { .. } | Thing::Item { .. } | Thing::Scenery { .. })),
    }
}

/// What the ghost of a thing dragged or stamped into the scene shows (part 44): the thing's model, see-through, or a
/// ring where it goes (an effect, a sound, a prefab; a model while it is read). A plant and a ground texture aren't
/// put anywhere (they go to their brushes), nor a world file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GhostLook {
    Model(crate::asset_pics::PicKey),
    Ring,
}

fn ghost_look(e: &Entry, here: u32) -> Option<GhostLook> {
    if !stampable(e) {
        return None;
    }
    if e.file.is_some() || e.effect.is_some() || e.sound.is_some() {
        return Some(GhostLook::Ring);
    }
    Some(crate::asset_pics::PicKey::of(&e.thing, here).map_or(GhostLook::Ring, GhostLook::Model))
}

/// The list a folder shows: the characters, the models, the items or the favourites.
fn folder_list(f: usize) -> usize {
    match f {
        FAVOURITES => 3,
        RECENT => 10,
        1..=5 => 0,
        6..=8 => 1,
        PREFABS => 4,
        WORLD_FILES => 5,
        PLANTS => 6,
        EFFECTS => 7,
        GROUND_TEXTURES => 8,
        SOUNDS => 9,
        KITS..=KITS_END => KIT_LIST,
        WORLDS | YOUR_WORLDS => 12,
        GAME_WORLDS => 13,
        VERSIONS => 14,
        TEMPLATES => TEMPLATE_LIST,
        _ => 2,
    }
}

/// A prefab or world file listed (part 33): its name, what it holds, and the picture its first added thing gives
/// (a prefab's; else a letter's).
fn file_entry(file: &std::path::Path) -> Option<Entry> {
    let name = file.file_stem()?.to_string_lossy().into_owned();
    let text = std::fs::read_to_string(file).ok()?;
    let none = Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None };
    let (detail, thing) = if is_world_file(file) {
        match neopets_sim::prefab::WorldFile::read(&text) {
            Ok(w) => {
                let e = neopets_sim::level_edit::Edits::parse(&w.level).0;
                let title = e.level.as_ref().map_or_else(|| "a world".to_string(), |l| format!("\"{}\"", l.name));
                (format!("{title}, {} pieces{}", e.pieces.len(), if w.land.is_some() { ", sculpted ground" } else { "" }), none)
            }
            Err(e) => (format!("can't be read: {e}"), none),
        }
    } else {
        match neopets_sim::prefab::Copied::read(&text) {
            Ok(c) => {
                let first = c.pieces.values().find_map(|p| if let neopets_sim::level_edit::Piece::Added(a) = p { Some(a.thing.clone()) } else { None });
                (format!("prefab, {} pieces", c.pieces.len()), first.unwrap_or(none))
            }
            Err(e) => (format!("can't be read: {e}"), none),
        }
    };
    Some(Entry { name, detail, thing, group: None, file: Some(file.to_path_buf()), plant: None, effect: None, ground: None, sound: None, world: None })
}

/// A template listed (part 80): its name, what it makes and its blanks (their defaults are what the Templates folder
/// puts in), and a letter's picture.
fn template_entry(name: &str, file: &std::path::Path) -> Entry {
    let none = Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None };
    let detail = match std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|t| neopets_sim::template::Template::read(name, &t).map_err(|m| m.error)) {
        Ok(t) => {
            let needed: Vec<&str> = t.blanks.iter().filter(|b| b.needed()).map(|b| b.name.as_str()).collect();
            let blanks = if needed.is_empty() { format!("{} blanks, their defaults", t.blanks.len()) } else { format!("needs {} (--level-make)", needed.join(", ")) };
            format!("template: {}; {blanks}", t.about)
        }
        Err(e) => format!("template, can't be read: {e}"),
    };
    Entry { name: name.to_string(), detail, thing: none, group: None, file: Some(file.to_path_buf()), plant: None, effect: None, ground: None, sound: None, world: None }
}

fn is_template_entry(e: &Entry) -> bool {
    e.file.is_some() && e.detail.starts_with("template")
}

fn is_world_file(f: &std::path::Path) -> bool {
    f.extension().is_some_and(|x| x == "world")
}

/// The files of a folder with that extension, by name.
fn files_in(dir: &std::path::Path, ext: &str) -> Vec<std::path::PathBuf> {
    let mut v: Vec<std::path::PathBuf> = std::fs::read_dir(dir).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == ext)).collect()).unwrap_or_default();
    v.sort();
    v
}

/// Whether a folder shows an entry of its list.
fn in_folder(f: usize, e: &Entry, here: u32) -> bool {
    match f {
        3 => e.group == Some(Group::Enemy),
        4 => e.group == Some(Group::Npc),
        5 => e.group == Some(Group::Other),
        7 => matches!(e.thing, Thing::Model { pack, .. } if pack == here),
        _ => true,
    }
}

/// A favourite as its settings line (`favourite model P O`, `favourite character R O`, `favourite item I`, and since
/// report 405 `favourite scenery P T L N` and `favourite near P X Z R`).
fn favourite_line(t: &Thing) -> Option<String> {
    match *t {
        Thing::Model { pack, object } => Some(format!("favourite model {pack} {object}")),
        Thing::Character { region, ordinal } => Some(format!("favourite character {region} {ordinal}")),
        Thing::Item { id } => Some(format!("favourite item {id}")),
        Thing::Scenery { pack, tree, leaf, piece } => Some(format!("favourite scenery {pack} {tree} {leaf} {piece}")),
        Thing::SceneryNear { pack, at, radius, .. } => Some(format!("favourite near {pack} {} {} {radius}", at[0], at[1])),
    }
}

/// The favourites a settings file names, in its order, each once; other lines are not theirs.
pub(crate) fn parse_favourites(text: &str) -> Vec<Thing> {
    let mut out: Vec<Thing> = Vec::new();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let num = |k: usize| w.get(k).and_then(|x| x.parse::<u32>().ok());
        let real = |k: usize| w.get(k).and_then(|x| x.parse::<f32>().ok()).filter(|v| v.is_finite());
        let thing = match (w.first().copied(), w.get(1).copied(), num(2), num(3), w.len()) {
            (Some("favourite"), Some("model"), Some(pack), Some(object), 4) => Thing::Model { pack, object },
            (Some("favourite"), Some("character"), Some(region), Some(ordinal), 4) => Thing::Character { region, ordinal },
            (Some("favourite"), Some("item"), Some(id), None, 3) => Thing::Item { id },
            (Some("favourite"), Some("scenery"), Some(pack), Some(tree), 6) => match (num(4), num(5)) {
                (Some(leaf), Some(piece)) => Thing::Scenery { pack, tree, leaf, piece },
                _ => continue,
            },
            (Some("favourite"), Some("near"), Some(pack), _, 6) => match (real(3), real(4), real(5)) {
                (Some(x), Some(z), Some(radius)) => Thing::SceneryNear { pack, at: [x, z], radius, walls: None },
                _ => continue,
            },
            _ => continue,
        };
        if !out.contains(&thing) {
            out.push(thing);
        }
    }
    out
}

/// A settings file with these favourites: its other lines kept as they were, the favourites after them.
pub(crate) fn favourites_text(old: &str, favourites: &[Thing]) -> String {
    let mut s = String::new();
    let mut kept = false;
    for line in old.lines().filter(|l| !l.trim_start().starts_with("favourite ")) {
        s.push_str(line);
        s.push('\n');
        kept = true;
    }
    if !kept {
        s.push_str("# The level editor's own settings (this build's, not the game's): its Project panel's favourites.\n");
    }
    for line in favourites.iter().filter_map(favourite_line) {
        s.push_str(&line);
        s.push('\n');
    }
    s
}

/// One thing the Project offers.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub detail: String,
    pub thing: Thing,
    /// A character's group (the spawner's).
    pub group: Option<Group>,
    /// A prefab's or world file's file (part 33; its `thing` only gives its picture).
    pub file: Option<std::path::PathBuf>,
    /// A plant (part 36): the disc world and its foliage key; picked, it is the plant brush's.
    pub plant: Option<(u32, u32)>,
    /// An effect (part 38): its definition id and how many of the disc's worlds place it; picked, it is placed.
    pub effect: Option<(i32, u16)>,
    /// A sound (part 41): its sound bank and cue; picked, it plays.
    pub sound: Option<(u32, u32)>,
    /// A ground texture (part 40): the disc world, its material group and the units one copy covers there; picked,
    /// the texture brush paints it (or the picked paint takes it).
    pub ground: Option<(u32, u32, f32)>,
    /// Part 64: a world to open, or a saved version of the open world to go back to (the Worlds folders).
    pub world: Option<WorldTile>,
}

/// Part 64: what a tile of the Worlds folders does, double-clicked.
#[derive(Clone, Debug, PartialEq)]
pub enum WorldTile {
    /// Goes to the world, with the editor open there.
    Open(u32),
    /// Puts the version back as the world (one undo step).
    Version(std::path::PathBuf),
}

/// Part 64: a tile of the Worlds folders (a letter's picture).
fn world_entry(name: String, detail: String, world: WorldTile) -> Entry {
    Entry { name, detail, thing: Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None }, group: None, file: None, plant: None, effect: None, ground: None, sound: None, world: Some(world) }
}

/// A tile's picture: its thing's, or a plant's model in its world.
fn pic_of(e: &Entry, here: u32) -> Option<crate::asset_pics::PicKey> {
    if e.sound.is_some() || e.world.is_some() {
        return None;
    }
    if let Some((id, _)) = e.effect {
        return Some(crate::asset_pics::PicKey::Effect(id));
    }
    if let Some((world, group, _)) = e.ground {
        return Some(crate::asset_pics::PicKey::Ground(world, group));
    }
    match e.plant {
        Some((world, key)) => neopets_sim::foliage::kind(key).and_then(|k| k.near.or(k.far)).map(|m| crate::asset_pics::PicKey::Plant(world, m)),
        None => crate::asset_pics::PicKey::of(&e.thing, here),
    }
}

/// One world's placed objects that have a model: the world's pack, its map area, and each object's number and
/// rough size (its mesh box times its size in the level).
pub(crate) struct WorldObjects {
    pub(crate) pack: u32,
    pub(crate) area: Option<i32>,
    /// Its doors (part 59): its teleport planes in disc order (SPEC-0006), and whether its own script decides where
    /// they go (it registers a teleport callback).
    pub(crate) doors: Vec<neopets_data::ground::TeleportPlane>,
    pub(crate) scripted_doors: bool,
    /// Its entry records (SPEC-0006): where the game puts the hero arriving at each, and his facing.
    pub(crate) entries: Vec<([f32; 3], [f32; 3])>,
    pub(crate) objects: Vec<(u32, Option<[f32; 3]>)>,
    /// Its music record's key (the user's worlds can take a world's music).
    pub(crate) music: Option<i32>,
    /// Its chests: the script groups of kind 1 (SPEC-0048 Lock chests) whose first object has a model.
    pub(crate) chests: Vec<u32>,
    /// Its element-sealed chests: the script groups of kind 2 (SPEC-0048 Element gate) whose first object has a model,
    /// each with its seal's element class (the Mote kind that opens it; 0 for any).
    pub(crate) sealed: Vec<(u32, u8)>,
    /// Its dig sites (part 48): the script groups of kind 6 (SPEC-0051 section 10) whose first object has a model.
    pub(crate) digs: Vec<u32>,
    /// The names of the characters its own region places (its townsfolk and enemies; characters streamed in from
    /// other regions aren't here), each once.
    pub(crate) folk: Vec<String>,
    /// Its breakables with a mesh and pieces, not a chest's body or seal, each with the hash of its mesh's bytes (its
    /// look: the window lists each look once).
    pub(crate) breakables: Vec<(u32, u64)>,
    /// Its own text (its dialogue line table, SPEC-0022), each line as "Speaker: words".
    pub(crate) lines: Vec<String>,
    /// Its objects with solid parts of their own (pushing boxes, spheres or cylinders in their header, or floors in
    /// their model set): an added copy stops the hero and holds him up.
    pub(crate) solid: std::collections::HashSet<u32>,
    /// Its whole-world haze (its first zone with no outline and no gate), as a file writes one.
    pub(crate) haze: Option<neopets_sim::level_edit::Haze>,
    /// Whether it has character light sets.
    pub(crate) lights: bool,
    /// Its placed looping sounds (sound emitters of subkind 0), each cue once: cue, radius and volume factor.
    pub(crate) ambience: Vec<(i32, f32, f32)>,
    /// Whether it has a water surface to take a look from (`water_part`).
    pub(crate) water: bool,
    /// Its foliage (SPEC-0060), each key whose model it registers once, with how many plants its records have.
    pub(crate) plants: Vec<(u32, usize)>,
    /// The effects its placed records play (SPEC-0028 section 9, type 39), each once.
    pub(crate) effects: Vec<i32>,
    /// Its ground's textures (`ground_textures`), the most ground first.
    pub(crate) grounds: Vec<GroundTex>,
    /// Its objects with a model that have a clip of their own (a motion stream of two keys or more whose pose changes,
    /// SPEC-0028 section 7.1), each with the clip's seconds: an added copy's `animate` plays it (part 45).
    pub(crate) clips: std::collections::HashMap<u32, f32>,
    /// Its building kit (part 56): its walls, floors, roofs, fences and stairs (`world_kit`).
    pub(crate) kit: Vec<neopets_sim::kit::KitPiece<Thing>>,
}

/// What kind of kit piece a model is, at size `scale` (part 56; `neopets_sim::kit::classify` of all its parts'
/// triangles), if any.
pub(crate) fn model_kit(m: &neopets_data::model::ModelData, scale: [f32; 3]) -> Option<neopets_sim::kit::KitKind> {
    let mut positions = Vec::new();
    let mut tris = Vec::new();
    for p in &m.parts {
        let base = positions.len();
        positions.extend(p.positions.iter().map(|q| [q[0] * scale[0], q[1] * scale[1], q[2] * scale[2]]));
        tris.extend(p.indices.chunks_exact(3).map(|t| [base + t[0] as usize, base + t[1] as usize, base + t[2] as usize]));
    }
    // A rock is kept only when its biggest part's picture looks like stone (report 395).
    let biggest = m.parts.iter().max_by_key(|p| p.indices.len());
    neopets_sim::kit::classify_look(&neopets_sim::kit::surface(&positions, tris), &biggest.map_or(neopets_sim::kit::Look::default(), |p| picture_look(m, p)))
}

/// What a part's picture looks like (`neopets_sim::kit::look`; report 395), its texture's texels; a part with no
/// texture looks see-through.
pub(crate) fn picture_look(m: &neopets_data::model::ModelData, p: &neopets_data::model::MeshPart) -> neopets_sim::kit::Look {
    match p.texture.and_then(|t| m.textures.get(t)) {
        Some(t) => neopets_sim::kit::look(t.image.width as usize, &t.image.rgba),
        None => neopets_sim::kit::Look { clear: 1.0, ..Default::default() },
    }
}

/// A world's building kit (docs/EDITOR-ROADMAP.md part 56; this build's own grouping, `neopets_sim::kit`): the pieces
/// of its scene as the editor cuts them (`SceneModel::pieces`, from the scene an added scenery copy is cut from:
/// `added_view::read_scene`) and its placed objects' models at their size in the level, each read by its shape; copies
/// of one look counted (an instanced mesh's copies too), the most used of each kind kept.
pub(crate) fn world_kit(bytes: &[u8], chunks: &[neopets_data::resource::Chunk], pack: u32) -> Vec<neopets_sim::kit::KitPiece<Thing>> {
    use neopets_sim::kit::{classify_look, surface, Found};
    let mut found = Vec::new();
    // A look's number: FNV-1a over its words.
    let look = |words: &[u64]| words.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x).wrapping_mul(0x100_0000_01b3));
    if let Ok(m) = neopets_data::model::build_world_parts(bytes, chunks, 0, false) {
        let scene = crate::level_editor::SceneModel::new(m);
        // How many times the scene draws each tree and leaf in each texture (an instanced mesh's copies have no pieces
        // of their own: only the first copy's are cut).
        let mut drawn: std::collections::HashMap<(u32, u32, Option<usize>), usize> = std::collections::HashMap::new();
        for p in &scene.model.parts {
            *drawn.entry((p.tree as u32, p.leaf_offset as u32, p.texture)).or_default() += 1;
        }
        let (pieces, _) = scene.pieces();
        for q in pieces {
            let part = &scene.model.parts[q.part];
            // A piece drawn with no texture (a shadow, or a sheet the game keeps unseen) is not one to build with.
            if part.texture.is_none() {
                continue;
            }
            let tris = q.tris.iter().filter_map(|&t| part.indices.get(t as usize * 3..t as usize * 3 + 3)).map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]);
            let s = surface(&part.positions, tris);
            // A rock is kept only when its picture looks like stone (report 395: leaves, a white post).
            let Some(kind) = classify_look(&s, &picture_look(&scene.model, part)) else { continue };
            let copies = drawn.get(&(q.key.tree, q.key.leaf, part.texture)).copied().unwrap_or(1);
            let thing = Thing::Scenery { pack, tree: q.key.tree, leaf: q.key.leaf, piece: q.key.piece };
            found.push(Found { kind, size: s.size, look: look(&[1, part.texture.map_or(u64::MAX, |t| t as u64), part.group.map_or(u64::MAX, |g| g as u64), q.tris.len() as u64]), thing, copies });
        }
    }
    for (i, o) in neopets_data::world::objects(bytes, chunks).iter().enumerate() {
        let Some(o) = o else { continue };
        let Some(tree) = o.tree.clone() else { continue };
        let Ok(m) = neopets_data::model::build_tree(bytes, chunks, tree.clone(), 0) else { continue };
        let size = neopets_sim::level_edit::Place::from_matrix(&o.rest).size;
        let Some(kind) = model_kit(&m, size) else { continue };
        let (lo, hi) = m.parts.iter().flat_map(|p| p.positions.iter()).fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
        let box_size = std::array::from_fn(|k| ((hi[k] - lo[k]) * size[k]).abs());
        found.push(Found { kind, size: box_size, look: look(&[2, tree.start as u64]), thing: Thing::Model { pack, object: i as u32 }, copies: 1 });
    }
    neopets_sim::kit::gather(found)
}

/// Whether a placed object has solid parts of its own (`WorldObjects::solid`), by the play's rules for them.
pub(crate) fn object_solid(bytes: &[u8], o: &neopets_data::world::Object) -> bool {
    let header = o.header.clone().and_then(|r| bytes.get(r)).map(neopets_data::trigger::object_header);
    let pushes = header.is_some_and(|h| {
        h.volumes.iter().any(|v| match v.shape {
            neopets_data::trigger::Shape::Rectangle { extents, .. } => matches!(v.kind, 4 | 7) && neopets_data::ground::moving_rect_pushes(v.flags) && extents[2] > 0.0,
            neopets_data::trigger::Shape::Sphere { .. } => v.kind == 1 && neopets_sim::contact::sphere_pushes(v.flags),
            neopets_data::trigger::Shape::Cylinder { .. } => v.kind == 3 && v.flags & 1 != 0 && v.flags & 2 == 0,
        })
    });
    pushes || o.model_set.clone().and_then(|r| bytes.get(r)).and_then(neopets_data::ground::ObjectFloor::new).is_some()
}

/// A world's water surface (SPEC-0046 level water): its biggest scrolling, textured part that lies flat with its
/// normals up (the sky's scrolling cloud layers are curved and high: not water).
pub(crate) fn water_part(m: &neopets_data::model::ModelData) -> Option<usize> {
    let flat = |p: &neopets_data::model::MeshPart| {
        let (lo, hi) = p.positions.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
        let across = (hi[0] - lo[0]).max(hi[2] - lo[2]);
        across > 0.0 && hi[1] - lo[1] <= 1.5_f32.max(0.02 * across)
    };
    m.parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.scroll.is_some() && p.texture.is_some_and(|t| t < m.textures.len()) && !p.env_map && !p.normals.is_empty() && p.normals.iter().map(|n| n[1]).sum::<f32>() / p.normals.len() as f32 > 0.8 && flat(p))
        .max_by_key(|(_, p)| p.indices.len())
        .map(|(i, _)| i)
}

/// A disc world's ground texture (part 40): a material group of its scene that lies on its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GroundTex {
    pub(crate) group: u32,
    /// Square units of the world's ground it covers.
    pub(crate) area: f32,
    /// Units one copy of its picture covers across, as the world lays it (its texels square).
    pub(crate) repeat: f32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

/// The most ground textures listed for one world, and the least ground one covers to be listed (square units).
const GROUNDS_EACH: usize = 24;
const GROUND_LEAST: f32 = 50.0;

/// A world's ground textures (this build's own rule, no spec; its numbers are the material groups SPEC-0004's scene
/// leaves name): the textured parts of its scene (not its placed objects) that are laid on triangles facing up (within
/// about 37 degrees, their stored normals up too), leaving out what isn't ground: instances (SPEC-0046 Instanced
/// meshes: plants and props), scrolling, environment-mapped and flipbook parts (water, sky, shine, animation) and
/// additive ones (glows). For each group: the area of those triangles, and how many units one copy of its picture
/// covers across there (the square root of the world area over the picture area each triangle maps, times width over
/// height; the middle value by area). A texture drawn by more than one group is listed once, by the group that covers
/// the most. The groups covering at least `GROUND_LEAST` square units, at most `GROUNDS_EACH` of them, the most first.
pub(crate) fn ground_textures(m: &neopets_data::model::ModelData) -> Vec<GroundTex> {
    // By texture: its group (the one covering the most), the area by group, and (repeat, area) of each triangle.
    let mut by: std::collections::HashMap<usize, (std::collections::HashMap<u16, f32>, Vec<(f32, f32)>)> = std::collections::HashMap::new();
    for p in &m.parts {
        let (Some(g), Some(t)) = (p.group, p.texture) else { continue };
        let additive = p.alpha.is_some_and(|a| matches!(a & 0xff, 0x48 | 0x58 | 0x68));
        if p.cull.is_some() || p.scroll.is_some() || p.env_map || p.flipbook.is_some() || additive || p.uvs.len() != p.positions.len() {
            continue;
        }
        let Some(tex) = m.textures.get(t) else { continue };
        let (w, h) = (tex.image.width, tex.image.height);
        if w < 8 || h < 8 {
            continue;
        }
        let normals = p.normals.len() == p.positions.len();
        for tri in p.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| i as usize);
            if a.max(b).max(c) >= p.positions.len() {
                continue;
            }
            let (pa, pb, pc) = (Vec3::from(p.positions[a]), Vec3::from(p.positions[b]), Vec3::from(p.positions[c]));
            let n = (pb - pa).cross(pc - pa);
            let twice = n.length();
            if twice < 1e-6 || (n.y / twice).abs() < 0.8 {
                continue;
            }
            if normals && (p.normals[a][1] + p.normals[b][1] + p.normals[c][1]) / 3.0 < 0.5 {
                continue;
            }
            let (ua, ub, uc) = (Vec2::from(p.uvs[a]), Vec2::from(p.uvs[b]), Vec2::from(p.uvs[c]));
            let uv_twice = (ub - ua).perp_dot(uc - ua).abs();
            if uv_twice < 1e-9 {
                continue;
            }
            let area = twice * 0.5;
            let e = by.entry(t).or_default();
            *e.0.entry(g).or_default() += area;
            e.1.push(((twice / uv_twice * w as f32 / h as f32).sqrt(), area));
        }
    }
    let mut out: Vec<GroundTex> = by
        .into_iter()
        .filter_map(|(t, (groups, mut tris))| {
            let (&group, _) = groups.iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0)))?;
            let area: f32 = groups.values().sum();
            tris.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut left = area * 0.5;
            let repeat = tris.iter().find(|(_, a)| {
                left -= a;
                left <= 0.0
            })?;
            let tex = &m.textures[t].image;
            Some(GroundTex { group: group as u32, area, repeat: repeat.0, width: tex.width, height: tex.height })
        })
        .filter(|g| g.area >= GROUND_LEAST && g.repeat.is_finite())
        .collect();
    out.sort_by(|a, b| b.area.total_cmp(&a.area).then(a.group.cmp(&b.group)));
    out.truncate(GROUNDS_EACH);
    out
}

pub(crate) fn world_objects(disc: &mut Disc, index: &ArchiveIndex, pack: u32) -> Option<WorldObjects> {
    let bytes = index.read(disc, pack).ok()?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).ok()?;
    let area = neopets_data::travel::map_area(&bytes, &chain.chunks);
    let objects: Vec<(u32, Option<[f32; 3]>)> = neopets_data::world::objects(&bytes, &chain.chunks)
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            let o = o.as_ref()?;
            o.tree.as_ref()?;
            let size = neopets_sim::level_edit::Place::from_matrix(&o.rest).size;
            Some((i as u32, o.mesh_box.map(|(_, b)| [b[0] * size[0], b[1] * size[1], b[2] * size[2]])))
        })
        .collect();
    let music = neopets_data::audio::pack_record(&bytes, &chain.chunks).map(|(key, _)| key);
    let haze = neopets_data::atmosphere::zones(&bytes, &chain.chunks).into_iter().find(|z| z.points.is_empty() && z.key == 0).map(|z| crate::play::quests::zone_haze(z.a, z.b, z.depth));
    let lights = !neopets_data::light::light_sets(&bytes, &chain.chunks).is_empty();
    let scene = neopets_data::model::build_world_parts(&bytes, &chain.chunks, u32::MAX, false).ok();
    let water = scene.as_ref().is_some_and(|m| water_part(m).is_some());
    let grounds = scene.as_ref().map(ground_textures).unwrap_or_default();
    drop(scene);
    let mut ambience: Vec<(i32, f32, f32)> = Vec::new();
    for e in neopets_data::ground::sound_emitters(&bytes, &chain.chunks).0.iter().filter(|e| e.subkind == 0 && e.cue >= 0) {
        if !ambience.iter().any(|a| a.0 == e.cue) {
            ambience.push((e.cue, e.radius, e.factor));
        }
    }
    let all = neopets_data::world::objects(&bytes, &chain.chunks);
    let solid = objects.iter().filter(|(i, _)| all.get(*i as usize).and_then(|o| o.as_ref()).is_some_and(|o| object_solid(&bytes, o))).map(|(i, _)| *i).collect();
    let clips = objects
        .iter()
        .filter_map(|(i, _)| {
            let o = all.get(*i as usize)?.as_ref()?;
            let m = neopets_sim::object::Motion::parse(bytes.get(o.stream.clone()?)?, o.keys as usize).filter(|m| m.moves())?;
            Some((*i, m.duration()))
        })
        .collect();
    let chests = neopets_data::trigger::script_groups(&bytes, &chain.chunks)
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kind == 1 && g.objects.first().and_then(|&o| all.get(usize::try_from(o).ok()?)?.as_ref()?.tree.as_ref()).is_some())
        .map(|(k, _)| k as u32)
        .collect();
    let groups = neopets_data::trigger::script_groups(&bytes, &chain.chunks);
    let all_breaks = neopets_data::world::breakables(&bytes, &chain.chunks);
    let sealed = groups
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kind == 2 && g.objects.first().and_then(|&o| all.get(usize::try_from(o).ok()?)?.as_ref()?.tree.as_ref()).is_some())
        .map(|(k, g)| (k as u32, g.breakables.get(1).and_then(|&b| all_breaks.get(usize::try_from(b).ok()?)).map_or(0, |b| b.element)))
        .collect();
    let digs = groups
        .iter()
        .enumerate()
        .filter(|(_, g)| g.kind == 6 && g.objects.first().and_then(|&o| all.get(usize::try_from(o).ok()?)?.as_ref()?.tree.as_ref()).is_some())
        .map(|(k, _)| k as u32)
        .collect();
    let mut folk: Vec<String> = Vec::new();
    for p in neopets_data::region::embedded_records(&bytes, &chain.chunks).map(|r| r.placements).unwrap_or_default() {
        let name = p.name.trim().to_string();
        if !name.is_empty() && !folk.contains(&name) {
            folk.push(name);
        }
    }
    let in_chests: std::collections::HashSet<i32> = groups.iter().filter(|g| matches!(g.kind, 1 | 2)).flat_map(|g| g.breakables.iter().copied()).collect();
    let breakables = neopets_data::world::breakables(&bytes, &chain.chunks)
        .iter()
        .enumerate()
        .filter(|(i, b)| b.volume.is_some() && !b.debris.is_empty() && !in_chests.contains(&(*i as i32)))
        .filter_map(|(i, b)| {
            let mesh = bytes.get(b.mesh.clone()?)?;
            // FNV-1a over the mesh's bytes: the same look in two places (or two worlds) is listed once.
            let h = mesh.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100_0000_01b3));
            Some((i as u32, h))
        })
        .collect();
    let table = neopets_data::dialogue::LineTable::of(&bytes, &chain.chunks);
    let lines = (0..table.len())
        .map(|i| table.line(i).map_or(String::new(), |l| if l.speaker.trim().is_empty() { l.text } else { format!("{}: {}", l.speaker.trim(), l.text) }))
        .collect();
    // Its foliage (SPEC-0060 Behavior 1): every key whose model it registers, with how many plants its records have
    // (grass's models are resource 9's, there everywhere: grass only where its records have some). Keys sharing a
    // model are listed apart: they act apart (key 4's trees have solid trunks, key 25's the same pines don't).
    let children: Vec<u16> = neopets_data::model::find_trees(&bytes, &chain.chunks).0.iter().filter(|t| t.depth > 0).map(|t| t.role_id).collect();
    let patches = neopets_data::foliage::patches(&bytes, &chain.chunks);
    let model_of = |key: u32| neopets_sim::foliage::kind(key).and_then(|k| k.near.or(k.far));
    let registered = |m: u16| (283..=320).contains(&m) || children.contains(&m);
    let plants: Vec<(u32, usize)> = (0..40u32)
        .filter_map(|k| model_of(k).filter(|&m| registered(m)).map(|m| (k, m)))
        .map(|(k, m)| (k, m, patches.iter().filter(|p| p.key == k).map(|p| p.rows.iter().map(|r| r.plants.len()).sum::<usize>()).sum::<usize>()))
        .filter(|&(_, m, n)| n > 0 || !(283..=320).contains(&m))
        .map(|(k, _, n)| (k, n))
        .collect();
    let mut effects: Vec<i32> = neopets_data::effect::placed(&bytes, &chain.chunks).iter().map(|p| p.id).collect();
    effects.sort_unstable();
    effects.dedup();
    let kit = world_kit(&bytes, &chain.chunks, pack);
    let doors = neopets_data::ground::teleport_planes(&bytes, &chain.chunks);
    let scripted_doors = neopets_data::travel::module_imports(&bytes, &chain.chunks, "RegisterTeleportCallback");
    let entries = (0..4096).map_while(|i| neopets_data::ground::entry_record(&bytes, &chain.chunks, i)).collect();
    Some(WorldObjects { pack, area, doors, scripted_doors, entries, objects, music, chests, sealed, digs, folk, breakables, lines, solid, haze, lights, ambience, water, plants, effects, grounds, clips, kit })
}

#[derive(Resource)]
pub struct AddWindow {
    folder: usize,
    pub(crate) filter: String,
    /// Each list (characters, models, items, favourites), and whether it is still being read from the disc.
    lists: [Vec<Entry>; LISTS],
    reading: [bool; LISTS],
    /// Part 64: the world the editor has open (for its Saved versions folder).
    pub(crate) open_pack: u32,
    /// The things marked as favourites, in the order they were marked (the settings file's).
    favourites: Vec<Thing>,
    characters: Option<Mutex<Receiver<Vec<SpawnEntry>>>>,
    worlds: Option<Mutex<Receiver<WorldObjects>>>,
    started: bool,
    /// The folder's entries that hold the search's words (indices into its list), the tile picked among them, the
    /// first row of tiles shown, and how many columns and rows of tiles fit.
    view: Vec<usize>,
    at: Option<usize>,
    top: usize,
    cols: usize,
    rows: usize,
    note: String,
    /// The world being edited, whose models are listed first.
    here: u32,
    /// The search had the keys last frame (the key that gave them to it isn't typed into it).
    typing: bool,
    /// A tile pressed (its place in the view, and where), whether it is being dragged into the scene, and the last
    /// click (for a double one).
    press: Option<(usize, Vec2)>,
    dragging: bool,
    last_click: Option<(f32, usize)>,
    /// The worlds' music, each key once, named by the first world found playing it.
    pub(crate) musics: Vec<(i32, String)>,
    /// The worlds with character lights, and those with a whole-world haze, each named.
    pub(crate) lights: Vec<(u32, String)>,
    pub(crate) hazes: Vec<(u32, String)>,
    /// The disc worlds with water to look like.
    pub(crate) waters: Vec<(u32, String)>,
    /// The disc's chests (world, group), in the order the worlds are read, each with its world's name.
    pub(crate) chests: Vec<(u32, u32, String)>,
    /// The disc's dig sites (world, group), as the chests (part 48).
    pub(crate) digs: Vec<(u32, u32, String)>,
    /// The disc's breakables (world, number), one per look, in the order the worlds are read, each with its world's
    /// name; and the looks listed.
    pub(crate) breakables: Vec<(u32, u32, String)>,
    break_looks: std::collections::HashSet<u64>,
    /// Each world's own text (its name and its lines), and the names of the disc's movies (read from the boot
    /// program, SPEC-0026 Movie name table), for the events' Line and Movie actions.
    pub(crate) lines: std::collections::BTreeMap<u32, (String, Vec<String>)>,
    pub(crate) movies: Vec<String>,
    movie_names: Option<Mutex<Receiver<Vec<String>>>>,
    /// The prefabs and world files have been read once.
    files_read: bool,
    /// The sound banks read from the disc (part 41): each bank and how many sounds it has.
    sound_banks: Option<Mutex<Receiver<(u32, usize)>>>,
    /// A sound being named (its bank, cue and the name so far; the search box takes the keys).
    naming: Option<(u32, u32, String)>,
    /// The search's scope and filters (part 44): every folder at once (All folders), only models with solid parts of
    /// their own, and one world's things; the World list open, and its first row shown.
    everywhere: bool,
    solid: bool,
    world: Option<u32>,
    world_open: bool,
    world_top: usize,
    /// The view is a search across every folder (`list` gives `found`), with each found tile's folder.
    searching: bool,
    found: Vec<Entry>,
    found_in: Vec<usize>,
    /// What the filters know of the disc's worlds (part 44): the placed objects with solid parts, each world's name
    /// (its area's), its own characters' names and the effects it places.
    solid_models: std::collections::HashSet<(u32, u32)>,
    world_names: Vec<(u32, String)>,
    world_folk: std::collections::HashMap<u32, Vec<String>>,
    world_effects: std::collections::HashMap<u32, Vec<i32>>,
    /// The things placed or picked last (part 44), the latest first, kept in the settings (`recent_path`).
    recent: Vec<Used>,
    /// Stamp (part 44): what each click in the view places while it is on.
    stamp: Option<Entry>,
    /// The tile the pointer is on (its place in the view) and since when, and the one a script shows (`add hover`):
    /// the hover preview's (part 44).
    hover_at: Option<(usize, f32)>,
    hover_force: Option<usize>,
    /// A script's drag (`add drag K`), held until `add drop`.
    script_drag: bool,
    /// The ghost (part 44): what the thing dragged or stamped shows, and the line from the camera through the pointer
    /// over the scene (`add_ghost` stands it where that meets the floor).
    ghost: Option<(GhostLook, Vec3)>,
    /// The folders' tree's first row shown and how many fit (the wheel over it scrolls it; part 44's Recent made the
    /// folders more than the panel's height shows).
    tree_top: usize,
    tree_rows: usize,
    /// The kit pieces read (part 56), by what they show: each one's kind and its world.
    pub(crate) kit_kinds: std::collections::HashMap<crate::added_view::Look, (neopets_sim::kit::KitKind, u32)>,
    /// Part 71: the user's names and tags for the disc's things (names.txt beside the levels, `thing_names`), read
    /// again when the file changes (an AI naming things while the editor is open), with when it was last changed and
    /// when it is looked at next; and a thing being named (its key and the words so far; the search box takes the
    /// keys).
    names: neopets_sim::names::Names,
    names_stamp: Option<std::time::SystemTime>,
    names_check: f32,
    naming_thing: Option<(neopets_sim::names::Key, String)>,
}

/// Part 71: the thing a tile is, as the names file says it (a model, a scenery piece, a character, an effect, a plant
/// or a ground texture); None for what has its own name (items, sounds) or isn't the disc's (prefabs, worlds).
pub(crate) fn entry_key(e: &Entry) -> Option<neopets_sim::names::Key> {
    use neopets_sim::names::Key;
    if e.file.is_some() || e.world.is_some() || e.sound.is_some() {
        return None;
    }
    if let Some((id, _)) = e.effect {
        return u32::try_from(id).ok().map(|id| Key { kind: "effect", numbers: vec![id] });
    }
    if let Some((w, k)) = e.plant {
        return Some(Key { kind: "foliage", numbers: vec![w, k] });
    }
    if let Some((w, g, _)) = e.ground {
        return Some(Key { kind: "texture", numbers: vec![w, g] });
    }
    thing_key(&e.thing)
}

/// Part 71: a model, scenery piece or character as the names file says it.
pub(crate) fn thing_key(t: &Thing) -> Option<neopets_sim::names::Key> {
    use neopets_sim::names::Key;
    match *t {
        Thing::Model { pack, object } => Some(Key { kind: "model", numbers: vec![pack, object] }),
        Thing::Scenery { pack, tree, leaf, piece } => Some(Key { kind: "scenery", numbers: vec![pack, tree, leaf, piece] }),
        Thing::Character { region, ordinal } => Some(Key { kind: "character", numbers: vec![region, ordinal] }),
        Thing::Item { .. } | Thing::SceneryNear { .. } => None,
    }
}

impl Default for AddWindow {
    fn default() -> Self {
        Self {
            folder: FIRST,
            filter: String::new(),
            lists: Default::default(),
            reading: [false; LISTS],
            open_pack: 0,
            favourites: Vec::new(),
            characters: None,
            worlds: None,
            started: false,
            view: Vec::new(),
            at: None,
            top: 0,
            cols: 1,
            rows: 1,
            note: String::new(),
            here: 0,
            typing: false,
            press: None,
            dragging: false,
            last_click: None,
            musics: Vec::new(),
            lights: Vec::new(),
            hazes: Vec::new(),
            waters: Vec::new(),
            chests: Vec::new(),
            digs: Vec::new(),
            breakables: Vec::new(),
            break_looks: Default::default(),
            lines: Default::default(),
            movies: Vec::new(),
            movie_names: None,
            files_read: false,
            sound_banks: None,
            naming: None,
            everywhere: false,
            solid: false,
            world: None,
            world_open: false,
            world_top: 0,
            searching: false,
            found: Vec::new(),
            found_in: Vec::new(),
            solid_models: Default::default(),
            world_names: Vec::new(),
            world_folk: Default::default(),
            world_effects: Default::default(),
            recent: Vec::new(),
            stamp: None,
            hover_at: None,
            hover_force: None,
            script_drag: false,
            ghost: None,
            tree_top: 0,
            tree_rows: 0,
            kit_kinds: Default::default(),
            names: Default::default(),
            names_stamp: None,
            names_check: 0.0,
            naming_thing: None,
        }
    }
}

impl AddWindow {
    /// The entries the view's numbers are of: the open folder's, or a search's across every folder (part 44).
    fn list(&self) -> &[Entry] {
        if self.searching { &self.found } else { &self.lists[folder_list(self.folder)] }
    }

    fn refilter(&mut self) {
        let word = self.filter.trim().to_lowercase();
        // A search across every folder (part 44: All folders on, with words or a filter): each folder's own in its
        // order, the folders in the tree's.
        self.searching = self.everywhere && (!word.is_empty() || self.solid || self.world.is_some());
        if self.searching {
            let (mut found, mut found_in) = (Vec::new(), Vec::new());
            for f in SEARCHED {
                for i in self.matches(f, &word) {
                    found.push(self.lists[folder_list(f)][i].clone());
                    found_in.push(f);
                }
            }
            self.view = (0..found.len()).collect();
            (self.found, self.found_in) = (found, found_in);
        } else {
            self.found.clear();
            self.found_in.clear();
            self.view = self.matches(self.folder, &word);
        }
        self.at = self.at.filter(|&a| a < self.view.len());
        self.top = self.top.min(self.max_top());
    }

    /// The entries of folder `f` that hold the search's words and pass the filters (part 44), in the folder's order
    /// (indices into its list).
    fn matches(&self, f: usize, word: &str) -> Vec<usize> {
        let here = self.here;
        let list = &self.lists[folder_list(f)];
        // Part 71: the user's names and tags for the things find them too (every word in the name or a tag).
        let by = neopets_sim::names::search_words(&[word]);
        let named = |e: &Entry| !self.names.things.is_empty() && entry_key(e).and_then(|k| self.names.get(&k)).is_some_and(|n| neopets_sim::names::matches(n, &by));
        let mut view: Vec<usize> = (0..list.len()).filter(|&i| in_folder(f, &list[i], here) && self.in_kit_folder(f, &list[i]) && (list[i].name.to_lowercase().contains(word) || list[i].detail.to_lowercase().contains(word) || named(&list[i])) && self.passes(&list[i])).collect();
        // The recent ones as they came, the latest first; so are the saved versions (part 64).
        if f == RECENT || f == VERSIONS {
            return view;
        }
        // The kits (part 56): this world's first, then as the worlds came, each kit's pieces by kind, the most used first.
        if folder_list(f) == KIT_LIST {
            view.sort_by_key(|&i| (self.kit_of(&list[i]).is_none_or(|(_, w)| w != here), i));
            return view;
        }
        // Models by world (this one first) and number; the rest by name.
        // The effects: those the disc's worlds place first, then by id.
        // The sounds: the user's named ones first, then by bank and cue.
        view.sort_by_cached_key(|&i| match (&list[i].file, &list[i].thing, list[i].effect) {
            _ if list[i].sound.is_some() => list[i].sound.map_or((false, 0, 0, String::new()), |(b, c)| (list[i].name == format!("Sound {c}"), b, c, String::new())),
            (_, _, Some((id, n))) => (n == 0, 0, id as u32, String::new()),
            (None, &Thing::Model { pack, object }, _) => (pack != here, pack, object, String::new()),
            _ => (false, 0, 0, list[i].name.to_lowercase()),
        });
        view
    }

    /// Whether an entry passes the filters (part 44): Solid keeps the models with solid parts of their own (as
    /// `WorldObjects::solid` finds them); World keeps that world's models, plants, ground textures, own characters (its
    /// region's, or those its region places) and the effects it places.
    fn passes(&self, e: &Entry) -> bool {
        let solid = || e.file.is_none() && matches!(e.thing, Thing::Model { pack, object } if self.solid_models.contains(&(pack, object)));
        (!self.solid || solid()) && self.world.is_none_or(|w| self.in_world(e, w))
    }

    /// A kit piece's kind and world (part 56).
    fn kit_of(&self, e: &Entry) -> Option<(neopets_sim::kit::KitKind, u32)> {
        crate::added_view::Look::of(&e.thing).and_then(|l| self.kit_kinds.get(&l).copied())
    }

    /// Whether a kind's kit folder (part 56: Walls, Floors, Roofs, Fences, Stairs; Rocks, report 395) shows an entry: one of its kind (the
    /// other folders show every entry of their lists).
    fn in_kit_folder(&self, f: usize, e: &Entry) -> bool {
        match f.checked_sub(KITS + 1).and_then(|k| neopets_sim::kit::KitKind::ALL.get(k)) {
            Some(&kind) => self.kit_of(e).is_some_and(|(k, _)| k == kind),
            None => true,
        }
    }

    fn in_world(&self, e: &Entry, w: u32) -> bool {
        if e.file.is_some() || e.sound.is_some() {
            return false;
        }
        if let Some((p, _)) = e.plant {
            return p == w;
        }
        if let Some((p, _, _)) = e.ground {
            return p == w;
        }
        if let Some((id, _)) = e.effect {
            return self.world_effects.get(&w).is_some_and(|f| f.contains(&id));
        }
        match e.thing {
            Thing::Model { pack, .. } => pack == w,
            Thing::Character { region, .. } => region == w || self.world_folk.get(&w).is_some_and(|f| f.iter().any(|n| n == e.name.trim())),
            // A kit piece of that world's scenery (part 56).
            Thing::Scenery { pack, .. } => pack == w,
            _ => false,
        }
    }

    /// The World filter's list (part 44): any world, then the disc's worlds read so far, by name.
    fn world_choices(&self) -> Vec<(Option<u32>, String)> {
        let mut v: Vec<(Option<u32>, String)> = self.world_names.iter().map(|(p, n)| (Some(*p), format!("{n} ({p})"))).collect();
        v.sort_by_cached_key(|c| c.1.to_lowercase());
        v.insert(0, (None, "Any world".to_string()));
        v
    }

    fn world_name(&self, w: u32) -> String {
        self.world_names.iter().find(|x| x.0 == w).map_or_else(|| format!("world {w}"), |x| x.1.clone())
    }

    /// A world's name as the folders begin their names with it ("Meridell Village"), or "World N".
    fn area_of(&self, w: u32) -> String {
        self.world_names.iter().find(|x| x.0 == w).map_or_else(|| format!("World {w}"), |x| x.1.clone())
    }

    /// Report 405: a world's name and number as the Inspector's Model section says where a thing is from.
    pub(crate) fn world_said(&self, w: u32) -> String {
        match self.world_names.iter().find(|x| x.0 == w) {
            Some(x) => format!("{} (world {w})", x.1),
            None => format!("World {w}"),
        }
    }

    /// Report 405: a thing's name as the Project panel's folders list it (by its numbers while they are still read);
    /// part 71: the user's name for it first.
    pub(crate) fn thing_name(&self, t: &Thing) -> String {
        let listed = self.thing_entry(t).name;
        match self.user_name(t) {
            Some(n) => format!("{n} ({listed})"),
            None => listed,
        }
    }

    /// Part 71: the user's name for a model, scenery piece or character (names.txt).
    pub(crate) fn user_name(&self, t: &Thing) -> Option<&str> {
        thing_key(t).and_then(|k| self.names.get(&k)).map(|n| n.name.as_str())
    }

    /// Part 71: the user's name and tags for a tile's thing.
    fn named(&self, e: &Entry) -> Option<&neopets_sim::names::Named> {
        entry_key(e).and_then(|k| self.names.get(&k))
    }

    /// Part 71: the names file read again when it has changed since it was last read (looked at once a second), the
    /// tiles found again with the new names. Its first line that can't be read is said.
    fn reread_names(&mut self, now: f32) {
        if now < self.names_check {
            return;
        }
        self.names_check = now + 1.0;
        let stamp = std::fs::metadata(crate::thing_names::path()).and_then(|m| m.modified()).ok();
        if stamp == self.names_stamp {
            return;
        }
        self.names_stamp = stamp;
        let (names, problems) = crate::thing_names::load();
        if let Some(p) = problems.first() {
            self.note = format!("{} line {}: {} ({} line{} of it can't be read: --level-name check lists them)", crate::thing_names::shown_path(), p.line, p.message, problems.len(), if problems.len() == 1 { "" } else { "s" });
        }
        if names != self.names {
            self.names = names;
            self.refilter();
        }
    }

    /// Part 71: a thing named from what was typed (`stone well tags well, stone`; empty: its name taken away), the
    /// names file read first and written again (an AI's names made meanwhile are kept); what was done.
    fn name_thing(&mut self, key: neopets_sim::names::Key, typed: &str) -> String {
        let (mut names, _) = crate::thing_names::load();
        let (name, tags) = neopets_sim::names::name_and_tags(typed);
        let said = if name.is_empty() && tags.is_none() {
            names.clear(&key);
            format!("{key} has no name now")
        } else {
            match names.set(key.clone(), Some(name.as_str()).filter(|n| !n.is_empty()), tags) {
                Ok(n) => format!("{key} is \"{}\" now{} (kept in {})", n.name, if n.tags.is_empty() { String::new() } else { format!(", tags {}", n.tags.join(", ")) }, crate::thing_names::shown_path()),
                Err(e) => return e,
            }
        };
        if let Err(e) = crate::thing_names::save(&names) {
            return e;
        }
        self.names_stamp = std::fs::metadata(crate::thing_names::path()).and_then(|m| m.modified()).ok();
        self.names = names;
        self.refilter();
        said
    }

    /// Part 71: what the naming box starts with for a thing: its name and tags as they are.
    fn naming_text(&self, key: &neopets_sim::names::Key) -> String {
        match self.names.get(key) {
            Some(n) if n.tags.is_empty() => n.name.clone(),
            Some(n) => format!("{} tags {}", n.name, n.tags.join(", ")),
            None => String::new(),
        }
    }

    /// The World filter set (None: any world), the tiles found again.
    fn set_world(&mut self, w: Option<u32>) {
        self.world = w;
        self.at = None;
        self.top = 0;
        self.refilter();
    }

    /// The search's scope and filters as the count under the tiles says them.
    fn filters_said(&self) -> String {
        let mut v = Vec::new();
        if self.searching {
            v.push("in every folder".to_string());
        }
        if self.solid {
            v.push("solid only".to_string());
        }
        if let Some(w) = self.world {
            v.push(format!("from {}", self.world_name(w)));
        }
        if v.is_empty() { String::new() } else { format!(" ({})", v.join(", ")) }
    }

    fn max_top(&self) -> usize {
        self.view.len().div_ceil(self.cols.max(1)).saturating_sub(self.rows.max(1))
    }

    fn keep_in_view(&mut self) {
        if let Some(a) = self.at {
            let row = a / self.cols.max(1);
            if row < self.top {
                self.top = row;
            } else if row >= self.top + self.rows.max(1) {
                self.top = row + 1 - self.rows.max(1);
            }
        }
    }

    fn step(&mut self, by: i64) {
        if self.view.is_empty() {
            return;
        }
        let a = self.at.map_or(0, |a| (a as i64 + by).clamp(0, self.view.len() as i64 - 1) as usize);
        self.at = Some(a);
        self.keep_in_view();
    }

    /// Part 64: the Worlds folders listed again: the user's worlds (their files, when each was last changed), the
    /// game's worlds (as the World list names them, the user's left out) and the open world's saved versions.
    pub(crate) fn read_worlds(&mut self) {
        let now = crate::level_editor::now_secs();
        let changed = |p: u32| {
            std::fs::metadata(crate::level_editor::path(p)).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(String::new(), |d| format!(", changed {}", crate::level_editor::ago(d.as_secs(), now)))
        };
        self.lists[12] = crate::level_editor::user_worlds().into_iter().map(|(p, name)| world_entry(name, format!("your world {p}{}", changed(p)), WorldTile::Open(p))).collect();
        let mut game: Vec<(u32, String)> = self.world_names.iter().filter(|(p, _)| !crate::play::quests::is_user_world(*p)).cloned().collect();
        game.sort_by_cached_key(|(p, n)| (n.to_lowercase(), *p));
        game.dedup_by_key(|(p, _)| *p);
        self.lists[13] = game.into_iter().map(|(p, name)| world_entry(format!("{name} {p}"), format!("the game's world {p}"), WorldTile::Open(p))).collect();
        let open = self.open_pack;
        self.lists[14] = crate::level_editor::versions(open)
            .into_iter()
            .map(|v| {
                let what = if v.saved { "Saved" } else { "As found" };
                let file = v.file.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned());
                world_entry(format!("{what} {}", crate::level_editor::ago(v.time, now)), format!("a version of world {open}, {file}"), WorldTile::Version(v.file))
            })
            .collect();
        if (WORLDS..=VERSIONS).contains(&self.folder) {
            self.refilter();
        }
    }

    /// The prefabs and world files listed again from their folders.
    fn read_files(&mut self) {
        self.lists[4] = files_in(&crate::level_editor::prefab_folder(), "txt").iter().filter_map(|f| file_entry(f)).collect();
        self.lists[5] = files_in(&crate::level_editor::world_folder(), "world").iter().filter_map(|f| file_entry(f)).collect();
        self.lists[TEMPLATE_LIST] = crate::templates::files().iter().map(|(n, f)| template_entry(n, f)).collect();
    }

    /// The Project panel's folder named `name` (any case) shown, as a click on it (the level scripts' `project NAME`).
    /// Returns whether there is one.
    pub(crate) fn open_folder(&mut self, name: &str) -> bool {
        let Some(f) = FOLDERS.iter().position(|(n, _)| n.eq_ignore_ascii_case(name)) else { return false };
        self.set_folder(f);
        true
    }

    fn set_folder(&mut self, f: usize) {
        if matches!(f, PREFABS | WORLD_FILES | TEMPLATES) {
            self.read_files();
        }
        if (WORLDS..=VERSIONS).contains(&f) {
            self.read_worlds();
        }
        self.folder = f.min(FOLDERS.len() - 1);
        self.at = None;
        self.top = 0;
        self.refilter();
        // The folder's row scrolled into the tree's view.
        if self.folder < self.tree_top {
            self.tree_top = self.folder;
        } else if self.tree_rows > 0 && self.folder >= self.tree_top + self.tree_rows {
            self.tree_top = self.folder + 1 - self.tree_rows;
        }
    }

    /// The World list opened, its rows scrolled to show the world picked.
    fn open_worlds(&mut self) {
        self.world_open = true;
        let at = self.world_choices().iter().position(|c| c.0 == self.world).unwrap_or(0);
        self.world_top = at.saturating_sub(WORLD_ROWS / 2).min(self.world_choices().len().saturating_sub(WORLD_ROWS));
    }

    /// The tile picked, or the first.
    fn picked(&self) -> Option<Entry> {
        self.view.get(self.at.unwrap_or(0)).map(|&i| self.list()[i].clone())
    }

    /// The entry tile `k` shows.
    fn tile_entry(&self, k: usize) -> Option<&Entry> {
        if k >= self.cols * self.rows {
            return None;
        }
        self.view.get(self.top * self.cols + k).map(|&i| &self.list()[i])
    }

    /// The sound tiles named as the user named them (part 41), else by their cue. Whether any changed.
    fn name_sounds(&mut self, names: &std::collections::BTreeMap<(u32, u32), String>) -> bool {
        let mut changed = false;
        for e in &mut self.lists[9] {
            let Some((b, c)) = e.sound else { continue };
            let name = names.get(&(b, c)).cloned().unwrap_or_else(|| format!("Sound {c}"));
            if e.name != name {
                e.name = name;
                changed = true;
            }
        }
        changed
    }

    /// Whether a thing is among the favourites.
    pub(crate) fn is_favourite(&self, t: &Thing) -> bool {
        self.favourites.contains(t)
    }

    /// The Favourites folder's entries: each favourite as the other folders list it (or by its numbers while they are
    /// still being read).
    fn favourite_entries(&self) -> Vec<Entry> {
        self.favourites.iter().map(|t| self.thing_entry(t)).collect()
    }

    /// A thing as its folder lists it, or by its numbers while that is still being read.
    fn thing_entry(&self, t: &Thing) -> Entry {
        let list = match t {
            Thing::Character { .. } => &self.lists[0],
            Thing::Item { .. } => &self.lists[2],
            // A kit piece of a world's scenery (part 56) is named in the Kits folder.
            Thing::Scenery { .. } | Thing::SceneryNear { .. } => &self.lists[KIT_LIST],
            _ => &self.lists[1],
        };
        let plain = |e: &&Entry| e.file.is_none() && e.plant.is_none() && e.effect.is_none() && e.ground.is_none() && e.sound.is_none();
        list.iter().filter(plain).find(|e| e.thing == *t).cloned().unwrap_or_else(|| {
            // Report 405: a piece of a world's scenery is named by its world, as the Models folder names a world's models.
            let (name, detail) = match *t {
                Thing::Model { pack, object } => (format!("World {pack}, object {object}"), format!("world {pack}")),
                Thing::Character { region, ordinal } => (format!("A character of region {region}"), format!("record {ordinal}")),
                Thing::Item { id } => (format!("Item {id}"), format!("item {id}")),
                Thing::Scenery { pack, tree, leaf, piece } => (format!("{}, scenery {tree}.{leaf}.{piece}", self.area_of(pack)), format!("world {pack}")),
                Thing::SceneryNear { pack, at, .. } => (format!("{}, scenery near {:.0} {:.0}", self.area_of(pack), at[0], at[1]), format!("world {pack}")),
            };
            Entry { name, detail, thing: t.clone(), group: None, file: None, plant: None, effect: None, ground: None, sound: None, world: None }
        })
    }

    /// The Recent folder's entries (part 44): each thing as its folder lists it (by its numbers while that is still
    /// being read); a prefab whose file has gone is left out.
    fn recent_entries(&self) -> Vec<Entry> {
        let blank = |name: String, detail: String| Entry { name, detail, thing: Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None }, group: None, file: None, plant: None, effect: None, ground: None, sound: None, world: None };
        self.recent
            .iter()
            .filter_map(|u| match u {
                Used::Thing(t) => Some(self.thing_entry(t)),
                &Used::Effect(id) => Some(self.lists[7].iter().find(|e| e.effect.is_some_and(|(i, _)| i == id)).cloned().unwrap_or_else(|| Entry { effect: Some((id, 0)), ..blank(format!("Effect {id}"), String::new()) })),
                &Used::Sound(b, c) => Some(self.lists[9].iter().find(|e| e.sound == Some((b, c))).cloned().unwrap_or_else(|| Entry { sound: Some((b, c)), ..blank(format!("Sound {c}"), format!("bank {b} sound {c}")) })),
                &Used::Plant(w, k) => Some(self.lists[6].iter().find(|e| e.plant == Some((w, k))).cloned().unwrap_or_else(|| Entry { plant: Some((w, k)), ..blank(format!("World {w}: {}", neopets_sim::foliage::key_name(k)), format!("world {w}, key {k}")) })),
                &Used::Texture(w, g, r) => Some(self.lists[8].iter().find(|e| e.ground.is_some_and(|(a, b, _)| (a, b) == (w, g))).cloned().unwrap_or_else(|| Entry { ground: Some((w, g, r)), ..blank(format!("World {w}: texture {g}"), format!("world {w}")) })),
                Used::Prefab(name) => self.lists[4]
                    .iter()
                    .chain(&self.lists[TEMPLATE_LIST])
                    .find(|e| e.file.is_some() && e.name == *name)
                    .cloned()
                    .or_else(|| file_entry(&crate::level_editor::prefab_folder().join(format!("{name}.txt")))),
            })
            .collect()
    }

    /// A thing placed or picked put first in the Recent folder (part 44), each thing once, at most `RECENT_MAX`.
    /// Returns whether it is one the folder keeps.
    fn push_recent(&mut self, e: &Entry) -> bool {
        let Some(u) = Used::of(e) else { return false };
        self.recent.retain(|r| !r.same(&u));
        self.recent.insert(0, u);
        self.recent.truncate(RECENT_MAX);
        self.lists[10] = self.recent_entries();
        if self.folder == RECENT && !self.searching {
            self.refilter();
        }
        true
    }

    /// A thing placed or picked: first in the Recent folder, and the list kept (`recent_path`).
    fn remember(&mut self, e: &Entry) {
        if !self.push_recent(e) {
            return;
        }
        let Some(path) = recent_path() else { return };
        let old = std::fs::read_to_string(&path).unwrap_or_default();
        let made = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&path, recent_text(&old, &self.recent)));
        if let Err(err) = made {
            self.note = format!("Couldn't keep the recent list in {}: {err}", path.display());
        }
    }

    /// A thing put in the Favourites folder, or taken out of it, and the settings file written.
    fn toggle_favourite(&mut self, t: &Thing) {
        let name = self.thing_name(t);
        if let Some(k) = self.favourites.iter().position(|f| f == t) {
            self.favourites.remove(k);
            self.note = format!("{name} taken out of Favourites");
        } else if favourite_line(t).is_some() {
            self.favourites.push(t.clone());
            self.note = format!("{name} put in Favourites (the star on its tile, a right click on it, or the Inspector's Favourite takes it out)");
        }
        self.lists[3] = self.favourite_entries();
        if self.folder == FAVOURITES {
            self.refilter();
        }
        // A test's run keeps its own (report 405: a script's `favourite` leaves the user's alone).
        let Some(path) = recent_path() else { return };
        let old = std::fs::read_to_string(&path).unwrap_or_default();
        let text = favourites_text(&old, &self.favourites);
        if let Err(e) = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&path, text)) {
            self.note = format!("Couldn't save the favourites to {}: {e}", path.display());
        }
    }

    /// Part 56: each world's kit read so far, as `kit WORLD AREA: N walls, N floors, ...` (a script's `kits`), and
    /// whether the disc is still being read.
    pub(crate) fn kit_report(&self) -> (Vec<String>, bool) {
        let mut worlds: Vec<(u32, String, [usize; neopets_sim::kit::KitKind::ALL.len()])> = Vec::new();
        for e in &self.lists[KIT_LIST] {
            let Some((kind, w)) = self.kit_of(e) else { continue };
            let k = neopets_sim::kit::KitKind::ALL.iter().position(|x| *x == kind).unwrap_or(0);
            let area = e.name.rsplit_once(": ").map_or(String::new(), |(a, _)| a.to_string());
            match worlds.iter_mut().find(|x| x.0 == w) {
                Some(x) => x.2[k] += 1,
                None => {
                    let mut n = [0; neopets_sim::kit::KitKind::ALL.len()];
                    n[k] = 1;
                    worlds.push((w, area, n));
                }
            }
        }
        let lines = worlds
            .iter()
            .map(|(w, area, n)| {
                let kinds: Vec<String> = neopets_sim::kit::KitKind::ALL.iter().zip(n).filter(|(_, c)| **c > 0).map(|(k, c)| format!("{c} {}", if *c == 1 { k.word().to_string() } else { k.folder().to_lowercase() })).collect();
                format!("kit {w} {area}: {}", kinds.join(", "))
            })
            .collect();
        (lines, self.reading[KIT_LIST])
    }

    /// The first enemy the characters list has (what a new enemy spawner brings), as (region, record).
    pub(crate) fn first_enemy(&self) -> Option<(u32, u32)> {
        self.lists[0].iter().find(|e| e.group == Some(Group::Enemy)).and_then(|e| match e.thing {
            Thing::Character { region, ordinal } => Some((region, ordinal)),
            _ => None,
        })
    }

    /// The name the Project gives a thing (the Hierarchy's names for the things added): part 71, the user's own first.
    pub(crate) fn name_of(&self, t: &Thing) -> Option<&str> {
        if let Some(n) = self.user_name(t) {
            return Some(n);
        }
        let list = match t {
            Thing::Character { .. } => &self.lists[0],
            Thing::Model { .. } => &self.lists[1],
            Thing::Item { .. } => &self.lists[2],
            // A kit piece of a world's scenery (part 56).
            Thing::Scenery { .. } => &self.lists[KIT_LIST],
            Thing::SceneryNear { .. } => return None,
        };
        list.iter().find(|e| e.thing == *t).map(|e| e.name.as_str())
    }

    /// The lists are read once, each on its own disc handle, the first time the editor opens; the item names come from
    /// the design tables the game already has.
    fn start(&mut self, archive: &crate::Archive, play: &crate::play::Play) {
        if self.started {
            return;
        }
        self.started = true;
        self.favourites = parse_favourites(&recent_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default());
        self.lists[2] = (0..1024u16)
            .filter_map(|id| {
                let name = play.debug_item_name(id)?;
                let name = name.trim();
                (!name.is_empty()).then(|| Entry { name: name.to_string(), detail: format!("item {id}"), thing: Thing::Item { id: id as u32 }, group: None, file: None, plant: None, effect: None, ground: None, sound: None, world: None })
            })
            .collect();
        self.lists[3] = self.favourite_entries();
        // The game's effects (part 38): every definition of its table, what its emitters draw; the worlds that place
        // each are added as the worlds are read.
        let t = &play.effect_table;
        self.lists[7] = t
            .definitions
            .iter()
            .map(|d| {
                let nodes: Vec<&neopets_sim::effect::Node> = d.nodes.iter().filter_map(|&k| t.nodes.get(k)).collect();
                let light = |n: &&neopets_sim::effect::Node| t.a.get(n.a).is_some_and(|a| a.light);
                let sprites = nodes.iter().any(|n| n.material.is_some() && !light(n));
                let models = nodes.iter().any(|n| n.material.is_none() && !light(n));
                let what = match (sprites, models, nodes.iter().any(light)) {
                    (true, true, _) => "sprites and models",
                    (true, false, _) => "sprites",
                    (false, true, _) => "models",
                    (false, false, true) => "a light",
                    _ => "nothing drawn",
                };
                Entry {
                    name: format!("Effect {}", d.id),
                    detail: format!("{} emitter{}, {what}", nodes.len(), if nodes.len() == 1 { "" } else { "s" }),
                    thing: Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None },
                    group: None,
                    file: None,
                    plant: None,
                    effect: Some((d.id, 0)),
                    ground: None,
                    sound: None,
                    world: None,
                }
            })
            .collect();
        // The recent list (part 44), named as the folders fill.
        self.recent = recent_path().map(|p| parse_recent(&std::fs::read_to_string(p).unwrap_or_default())).unwrap_or_default();
        self.lists[10] = self.recent_entries();
        match (archive.disc.reopen(), archive.disc.reopen()) {
            (Ok(mut a), Ok(mut b)) => {
                let index = archive.index.clone();
                let (send, found) = std::sync::mpsc::channel();
                std::thread::spawn(move || crate::dev_spawn::scan(&mut a, &index, |list| drop(send.send(list))));
                self.characters = Some(Mutex::new(found));
                let index = archive.index.clone();
                let packs = crate::dev_menu::worlds(play);
                let (send, found) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    for pack in packs {
                        if let Some(w) = world_objects(&mut b, &index, pack) {
                            if send.send(w).is_err() {
                                return;
                            }
                        }
                    }
                });
                self.worlds = Some(Mutex::new(found));
                self.reading = [true, true, false, false, false, false, true, false, true, true, false, true, false, false, false, false];
                if let Ok(mut c) = archive.disc.reopen() {
                    let (send, found) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let names = neopets_data::archive::verified_boot_program(&mut c).and_then(|boot| neopets_data::movie::names(&boot));
                        let _ = send.send(names.map(|n| n.iter().map(|m| m.trim_end_matches(".BIK").replace('\\', "/")).collect()).unwrap_or_default());
                    });
                    self.movie_names = Some(Mutex::new(found));
                }
                // The sound banks (part 41): each read for how many sounds it has.
                if let Ok(mut d) = archive.disc.reopen() {
                    let index = archive.index.clone();
                    let (send, found) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        for b in neopets_sim::level_edit::SOUND_BANKS.0..=neopets_sim::level_edit::SOUND_BANKS.1 {
                            let n = index.read(&mut d, b).ok().and_then(|x| neopets_data::block::Block::parse(&x).ok()).map_or(0, |x| x.cues.len());
                            if send.send((b, n)).is_err() {
                                return;
                            }
                        }
                    });
                    self.sound_banks = Some(Mutex::new(found));
                }
            }
            (Err(e), _) | (_, Err(e)) => self.note = format!("The disc could not be read: {e}"),
        }
    }

    /// What has arrived from the disc since the last frame.
    fn receive(&mut self, play: &crate::play::Play) {
        let mut grew = [false; LISTS];
        // The sound banks (part 41): a tile for each sound, named for now by its cue (`name_sounds` gives the user's).
        if let Some(found) = self.sound_banks.as_ref().and_then(|f| f.lock().ok()) {
            loop {
                match found.try_recv() {
                    Ok((b, n)) => {
                        let family = neopets_sim::level_edit::bank_family(b);
                        self.lists[9].extend((0..n as u32).map(|c| Entry {
                            name: format!("Sound {c}"),
                            detail: format!("bank {b} sound {c}, {family}"),
                            thing: Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None },
                            group: None,
                            file: None,
                            plant: None,
                            effect: None,
                            ground: None,
                            sound: Some((b, c)),
                            world: None,
                        }));
                        grew[9] |= n > 0;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.reading[9] = false;
                        break;
                    }
                }
            }
        }
        if let Some(names) = self.movie_names.as_ref().and_then(|f| f.lock().ok()).and_then(|f| f.try_recv().ok()) {
            self.movies = names;
        }
        if let Some(found) = self.characters.as_ref().and_then(|f| f.lock().ok()) {
            loop {
                match found.try_recv() {
                    Ok(list) => {
                        self.lists[0].extend(list.into_iter().map(|e| Entry {
                            detail: format!("{}, region {}", e.group.word(), e.region),
                            thing: Thing::Character { region: e.region, ordinal: e.ordinal as u32 },
                            group: Some(e.group),
                            name: e.name,
                            file: None,
                            plant: None,
                            effect: None,
                            ground: None,
                            sound: None,
                            world: None,
                        }));
                        grew[0] = true;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.reading[0] = false;
                        break;
                    }
                }
            }
        }
        if let Some(found) = self.worlds.as_ref().and_then(|f| f.lock().ok()) {
            loop {
                match found.try_recv() {
                    Ok(w) => {
                        let area = w.area.and_then(|m| play.area_name(m)).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("World {}", w.pack));
                        if let Some(k) = w.music.filter(|k| !self.musics.iter().any(|(m, _)| m == k)) {
                            self.musics.push((k, area.clone()));
                        }
                        if w.lights {
                            self.lights.push((w.pack, area.clone()));
                        }
                        if w.haze.is_some() {
                            self.hazes.push((w.pack, area.clone()));
                        }
                        if w.water {
                            self.waters.push((w.pack, area.clone()));
                        }
                        self.chests.extend(w.chests.iter().map(|&g| (w.pack, g, area.clone())));
                        self.digs.extend(w.digs.iter().map(|&g| (w.pack, g, area.clone())));
                        if !w.lines.is_empty() {
                            self.lines.insert(w.pack, (area.clone(), w.lines));
                        }
                        for &(i, h) in &w.breakables {
                            if self.break_looks.insert(h) {
                                self.breakables.push((w.pack, i, area.clone()));
                            }
                        }
                        self.lists[1].extend(w.objects.into_iter().map(|(object, size)| Entry {
                            name: format!("{area}, object {object}"),
                            detail: match size {
                                Some([x, y, z]) => format!("world {}, about {x:.1} x {y:.1} x {z:.1}", w.pack),
                                None => format!("world {}", w.pack),
                            },
                            thing: Thing::Model { pack: w.pack, object },
                            group: None,
                            file: None,
                            plant: None,
                            effect: None,
                            ground: None,
                            sound: None,
                            world: None,
                        }));
                        grew[1] = true;
                        self.lists[6].extend(w.plants.iter().map(|&(key, n)| Entry {
                            name: format!("{area}: {}", neopets_sim::foliage::key_name(key)),
                            detail: format!("world {}, key {key}, {n} plants there", w.pack),
                            thing: Thing::SceneryNear { pack: w.pack, at: [0.0; 2], radius: 0.0, walls: None },
                            group: None,
                            file: None,
                            plant: Some((w.pack, key)),
                            effect: None,
                            ground: None,
                            sound: None,
                            world: None,
                        }));
                        grew[6] |= !w.plants.is_empty();
                        // Its ground's textures (part 40).
                        self.lists[8].extend(w.grounds.iter().map(|g| Entry {
                            name: format!("{area}: texture {}", g.group),
                            detail: format!("world {}, {}x{}, about {:.0} square units of ground, one copy every {:.1} units", w.pack, g.width, g.height, g.area, g.repeat),
                            thing: Thing::SceneryNear { pack: w.pack, at: [0.0; 2], radius: 0.0, walls: None },
                            group: None,
                            file: None,
                            plant: None,
                            effect: None,
                            ground: Some((w.pack, g.group, g.repeat)),
                            sound: None,
                            world: None,
                        }));
                        grew[8] |= !w.grounds.is_empty();
                        // The effects it places (part 38): their tiles say where (the first three worlds).
                        for &id in &w.effects {
                            let Some(e) = self.lists[7].iter_mut().find(|e| e.effect.is_some_and(|(i, _)| i == id)) else { continue };
                            let n = e.effect.map_or(0, |(_, n)| n).saturating_add(1);
                            e.effect = Some((id, n));
                            match n {
                                1 => e.detail.push_str(&format!("; placed in {area}")),
                                2 | 3 => e.detail.push_str(&format!(", {area}")),
                                4 => e.detail.push_str(" and more"),
                                _ => {}
                            }
                            grew[7] = true;
                        }
                        // Its building kit (part 56): each piece named by its kind and its place among them.
                        let mut nth = std::collections::HashMap::new();
                        for p in &w.kit {
                            let n = nth.entry(p.kind).or_insert(0usize);
                            *n += 1;
                            let [x, y, z] = p.size;
                            let what = match p.thing {
                                Thing::Scenery { tree, leaf, piece, .. } => format!("scenery {tree} {leaf} {piece}"),
                                Thing::Model { object, .. } => format!("object {object}"),
                                _ => String::new(),
                            };
                            if let Some(l) = crate::added_view::Look::of(&p.thing) {
                                self.kit_kinds.insert(l, (p.kind, w.pack));
                            }
                            self.lists[KIT_LIST].push(Entry {
                                name: format!("{area}: {} {n}", p.kind.word()),
                                detail: format!("{} of {area}'s kit (world {}), about {x:.1} x {y:.1} x {z:.1}, {} there; {what}", p.kind.word(), w.pack, p.copies),
                                thing: p.thing.clone(),
                                group: None,
                                file: None,
                                plant: None,
                                effect: None,
                                ground: None,
                                sound: None,
                                world: None,
                            });
                        }
                        grew[KIT_LIST] |= !w.kit.is_empty();
                        // What the filters know of it (part 44).
                        self.solid_models.extend(w.solid.iter().map(|&i| (w.pack, i)));
                        self.world_names.push((w.pack, area.clone()));
                        self.world_folk.insert(w.pack, w.folk.clone());
                        self.world_effects.insert(w.pack, w.effects.clone());
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.reading[1] = false;
                        self.reading[6] = false;
                        self.reading[8] = false;
                        self.reading[KIT_LIST] = false;
                        break;
                    }
                }
            }
        }
        // The favourites' names, as their folders fill.
        if (grew[0] || grew[1]) && !self.favourites.is_empty() {
            self.lists[3] = self.favourite_entries();
            grew[3] = true;
        }
        // The recent ones' too (part 44).
        if [0, 1, 6, 7, 8, 9].iter().any(|&k| grew[k]) && !self.recent.is_empty() {
            self.lists[10] = self.recent_entries();
            grew[10] = true;
        }
        if grew[folder_list(self.folder)] || (self.searching && grew.iter().any(|&g| g)) {
            self.refilter();
        }
    }
}

#[derive(Component)]
pub struct AddNode;
#[derive(Component)]
pub struct AddSearch;
#[derive(Component)]
pub struct AddCount;
#[derive(Component)]
pub struct AddPath;
#[derive(Component)]
pub struct AddGrid;
#[derive(Component)]
pub struct AddIcon(usize);
#[derive(Component)]
pub struct AddLetter(usize);
#[derive(Component)]
pub struct AddName(usize);
/// A tile's picture, its star, and the Favourites folder's star.
#[derive(Component)]
pub struct AddPic(usize);
#[derive(Component)]
pub struct AddStar(usize);
#[derive(Component)]
pub struct AddTreeStar;
/// A row of the folders' tree (its folder), hidden above the tree's scroll (part 44).
#[derive(Component)]
pub struct AddTreeRow(usize);
#[derive(Component)]
pub struct AddDrag;
#[derive(Component)]
pub struct AddDragText;
/// Part 44: a bar button's words, the World list and its rows' words, the hover preview (its box, picture and two
/// lines of words), and the ghost in the scene (what it shows: a model, or None for the ring).
#[derive(Component)]
pub struct AddBarText(ProjHit);
#[derive(Component)]
pub struct AddWorldList;
#[derive(Component)]
pub struct AddWorldRow(usize);
#[derive(Component)]
pub struct AddPreview;
#[derive(Component)]
pub struct AddPreviewPic;
#[derive(Component)]
pub struct AddPreviewText(usize);
#[derive(Component)]
pub struct AddGhost(Option<crate::asset_pics::PicKey>);

/// A tile's words: a model's number first (its world's name after it), so the end that tells them apart isn't cut.
/// Part 71: a thing the user has named shows its name first, the first of its own words under it when the name fits on
/// one line (`TILE_CHARS`); a longer name takes both lines.
fn tile_text(e: &Entry, user: Option<&neopets_sim::names::Named>) -> String {
    // A sound (part 41): its name (the user's, or its cue) and its bank.
    if let Some((b, c)) = e.sound {
        return if e.name == format!("Sound {c}") { format!("Sound {c}\nbank {b}") } else { format!("{}\n{b}: {c}", e.name) };
    }
    let own = match (&e.thing, e.name.rsplit_once(", object ")) {
        (Thing::Model { object, .. }, Some((area, _))) => format!("Object {object}\n{area}"),
        _ => e.name.clone(),
    };
    match user {
        Some(n) if n.name.chars().count() <= TILE_CHARS => format!("{}\n{}", n.name, own.lines().next().unwrap_or("")),
        Some(n) => n.name.clone(),
        None => own,
    }
}

/// Part 71: the letters a tile's line holds (its 10-point words in its width).
const TILE_CHARS: usize = 13;
/// Part 71: a named tile's words, set apart from the disc's own.
const NAMED_TEXT: Color = Color::srgb(0.96, 0.84, 0.52);

/// A favourite's star, and another's under the mouse (and with the mouse on the star itself).
const STAR_ON: Color = Color::srgb(1.0, 0.80, 0.22);
const STAR_OFF: Color = Color::srgba(0.75, 0.75, 0.75, 0.55);
const STAR_HOVER: Color = Color::srgba(1.0, 0.88, 0.45, 0.9);

/// A tile's icon colour and letter: characters orange, models blue (Unity's prefabs), items gold.
fn look(t: &Thing) -> (Color, &'static str) {
    match t {
        Thing::Character { .. } => (Color::srgb(0.90, 0.58, 0.25), "C"),
        Thing::Model { .. } | Thing::Scenery { .. } | Thing::SceneryNear { .. } => (Color::srgb(0.35, 0.60, 0.90), "M"),
        Thing::Item { .. } => (Color::srgb(0.90, 0.80, 0.30), "I"),
    }
}

/// An entry's icon colour and letter: a prefab green "P", a world file purple "W", the rest as `look`; a world to
/// open a teal "W", a saved version grey "V" (part 64); a template orange "T" (part 80).
fn entry_look(e: &Entry) -> (Color, &'static str) {
    if e.sound.is_some() {
        return (Color::srgb(0.30, 0.72, 0.72), "S");
    }
    match &e.world {
        Some(WorldTile::Open(_)) => return (Color::srgb(0.28, 0.66, 0.58), "W"),
        Some(WorldTile::Version(_)) => return (Color::srgb(0.55, 0.57, 0.62), "V"),
        None => {}
    }
    match &e.file {
        Some(f) if is_world_file(f) => (Color::srgb(0.62, 0.45, 0.85), "W"),
        Some(_) if is_template_entry(e) => (Color::srgb(0.85, 0.62, 0.30), "T"),
        Some(_) => (Color::srgb(0.40, 0.75, 0.45), "P"),
        None => look(&e.thing),
    }
}

/// The Project panel along the bottom, made with the editor's other panels and taken away with them.
pub(crate) fn spawn_window(commands: &mut Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(ui::insp_w()),
                bottom: px(ui::STATUS_H),
                height: px(ui::proj_h()),
                flex_direction: FlexDirection::Column,
                border: UiRect::top(px(1)),
                ..default()
            },
            ui::Docked { right: Some(ui::by_insp(0.0)), height: Some(ui::by_proj(0.0)), ..default() },
            BackgroundColor(ui::BG),
            BorderColor::all(ui::EDGE),
            GlobalZIndex(5005),
            Hit::Pane(Pane::Project),
            EditorPanel,
            AddNode,
        ))
        .with_children(|p| {
            ui::timeline::project_tabs(p);
            // Where the folder is, and the search.
            p.spawn(Node { height: px(24), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect::horizontal(px(6)), ..default() }).with_children(|r| {
                r.spawn((Node { flex_grow: 1.0, ..default() }, Text::default(), font(12.0), TextColor(ui::TEXT), TextLayout::no_wrap(), AddPath));
                r.spawn((
                    Node { width: px(240), height: px(18), padding: UiRect::horizontal(px(4)), align_items: AlignItems::Center, overflow: Overflow::clip(), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(2)), ..default() },
                    BackgroundColor(ui::FIELD),
                    BorderColor::all(ui::EDGE),
                    Hit::ProjSearch,
                ))
                .with_children(|f| {
                    f.spawn((Text::default(), font(12.0), TextColor(ui::DIM), TextLayout::no_wrap(), AddSearch));
                });
                // Part 44's All folders, Solid, World and Stamp after the search, as Unity's search by type and label.
                for (hit, label, w) in BAR {
                    r.spawn((
                        Node { width: px(w), height: px(18), margin: UiRect::left(px(4)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, overflow: Overflow::clip(), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(2)), ..default() },
                        BackgroundColor(ui::BUTTON),
                        BorderColor::all(ui::EDGE),
                        Hit::Proj(hit),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new(label), font(11.0), TextColor(ui::TEXT), TextLayout::no_wrap(), AddBarText(hit)));
                    });
                }
            });
            p.spawn(Node { flex_grow: 1.0, min_height: px(0), flex_direction: FlexDirection::Row, ..default() }).with_children(|body| {
                // The folders' tree.
                body.spawn((
                    Node { width: px(TREE_W), flex_shrink: 0.0, flex_direction: FlexDirection::Column, padding: UiRect { top: px(2), bottom: px(2), right: px(ui::scroll_bar::WIDTH), ..default() }, border: UiRect::right(px(1)), overflow: Overflow::clip(), ..default() },
                    BackgroundColor(Color::srgb(0.20, 0.20, 0.20)),
                    BorderColor::all(ui::EDGE),
                ))
                .with_children(|col| {
                    // Report 407: its scroll bar.
                    ui::scroll_bar::spawn(col, ui::scroll_bar::Bar::Folders, 0.0);
                    for (k, (name, depth)) in FOLDERS.iter().enumerate() {
                        let mut row = col.spawn((
                            Node { height: px(16), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(4.0 + 12.0 * *depth as f32)), ..default() },
                            BackgroundColor(Color::NONE),
                            AddTreeRow(k),
                        ));
                        if k != ASSETS {
                            row.insert(Hit::Folder(k));
                        }
                        row.with_children(|r| {
                            if k == FAVOURITES {
                                r.spawn((Node { width: px(12), height: px(12), margin: UiRect::right(px(5)), ..default() }, ImageNode { color: STAR_ON, ..default() }, AddTreeStar));
                            } else {
                                r.spawn((Node { width: px(12), height: px(9), margin: UiRect::right(px(5)), border_radius: BorderRadius::all(px(1)), ..default() }, BackgroundColor(Color::srgb(0.76, 0.66, 0.42))));
                            }
                            r.spawn((Text::new(*name), font(12.0), TextColor(ui::TEXT), TextLayout::no_wrap()));
                        });
                    }
                });
                // The tiles.
                body.spawn((
                    Node { flex_grow: 1.0, flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, align_content: AlignContent::FlexStart, padding: UiRect { right: px(4.0 + ui::scroll_bar::WIDTH), ..UiRect::all(px(4)) }, overflow: Overflow::clip(), ..default() },
                    AddGrid,
                ))
                .with_children(|grid| {
                    // Report 407: the tiles' scroll bar (by rows).
                    ui::scroll_bar::spawn(grid, ui::scroll_bar::Bar::Tiles, 0.0);
                    for k in 0..TILES {
                        grid.spawn((
                            Node { width: px(TILE_W), height: px(TILE_H), flex_shrink: 0.0, flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::top(px(5)), border_radius: BorderRadius::all(px(3)), ..default() },
                            BackgroundColor(Color::NONE),
                            Hit::Tile(k),
                        ))
                        .with_children(|t| {
                            t.spawn((Node { width: px(ICON), height: px(ICON), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(ui::DIM), AddIcon(k)))
                                .with_children(|i| {
                                    i.spawn((Text::default(), font(18.0), TextColor(Color::srgb(0.12, 0.12, 0.12)), AddLetter(k)));
                                    i.spawn((Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: px(ICON), height: px(ICON), ..default() }, ImageNode::default(), Visibility::Hidden, AddPic(k)));
                                });
                            t.spawn(Node { width: px(TILE_W - 6.0), height: px(26), margin: UiRect::top(px(3)), justify_content: JustifyContent::Center, overflow: Overflow::clip(), ..default() }).with_children(|n| {
                                n.spawn((Text::default(), font(10.0), TextColor(ui::TEXT), TextLayout::justify(bevy::text::Justify::Center), AddName(k)));
                            });
                            // Its star (Unity's favourite): gold on a favourite, faint on the tile under the mouse.
                            t.spawn((Node { position_type: PositionType::Absolute, right: px(3), top: px(3), width: px(16), height: px(16), ..default() }, ImageNode { color: Color::NONE, ..default() }, Hit::Star(k), AddStar(k)));
                        });
                    }
                });
            });
            // Under them: the tile picked, or how many there are.
            p.spawn((
                Node { height: px(20), flex_shrink: 0.0, padding: UiRect::horizontal(px(6)), align_items: AlignItems::Center, border: UiRect::top(px(1)), overflow: Overflow::clip(), ..default() },
                BackgroundColor(ui::STRIP),
                BorderColor::all(ui::EDGE),
            ))
            .with_children(|f| {
                f.spawn((Text::default(), font(11.0), TextColor(ui::DIM), TextLayout::no_wrap(), AddCount));
            });
        });
    // The tile being dragged into the scene.
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, padding: UiRect::axes(px(6), px(2)), border_radius: BorderRadius::all(px(3)), ..default() },
            BackgroundColor(ui::SELECTED),
            Visibility::Hidden,
            GlobalZIndex(5040),
            EditorPanel,
            AddDrag,
        ))
        .with_children(|d| {
            d.spawn((Text::default(), font(12.0), TextColor(Color::WHITE), TextLayout::no_wrap(), AddDragText));
        });
    // The World filter's list (part 44), over the scene above the bar's World button (its right edge on the button's;
    // the Stamp button and the panel's padding are to the right of it). Its body is part of the Project's panel, so a
    // click on it isn't the scene's.
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, right: px(ui::insp_w() + 6.0 + BAR[3].2 + 4.0), bottom: px(ui::STATUS_H + ui::proj_h() - ui::TAB_H), width: px(280), ..default() },
            ui::Docked { right: Some(ui::by_insp(6.0 + BAR[3].2 + 4.0)), bottom: Some(ui::by_proj(ui::STATUS_H - ui::TAB_H)), ..default() },
            Visibility::Hidden,
            GlobalZIndex(5041),
            EditorPanel,
            AddWorldList,
        ))
        .with_children(|l| {
            l.spawn((
                Node { width: percent(100), flex_direction: FlexDirection::Column, padding: UiRect::all(px(2)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(3)), ..default() },
                BackgroundColor(ui::FIELD),
                BorderColor::all(ui::EDGE),
                Hit::Pane(Pane::Project),
            ))
            .with_children(|b| {
                for k in 0..WORLD_ROWS {
                    b.spawn((
                        Node { height: px(17), flex_shrink: 0.0, padding: UiRect::horizontal(px(6)), align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() },
                        BackgroundColor(Color::NONE),
                        Hit::Proj(ProjHit::WorldRow(k)),
                    ))
                    .with_children(|r| {
                        r.spawn((Text::default(), font(12.0), TextColor(ui::TEXT), TextLayout::no_wrap(), AddWorldRow(k)));
                    });
                }
            });
        });
    // The hover preview (part 44): a tile's thing bigger and turning, its name and what it is, over the scene above the
    // tile (`add_preview` places it).
    let side = crate::asset_pics::BIG as f32;
    commands
        .spawn((
            ui::Docked { bottom: Some(ui::by_proj(ui::STATUS_H + 4.0)), ..default() },
            Node { position_type: PositionType::Absolute, left: px(0), bottom: px(ui::STATUS_H + ui::proj_h() + 4.0), width: px(side + 14.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::all(px(6)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(4)), ..default() },
            BackgroundColor(Color::srgba(0.16, 0.16, 0.16, 0.96)),
            BorderColor::all(ui::EDGE),
            Visibility::Hidden,
            GlobalZIndex(5042),
            EditorPanel,
            AddPreview,
        ))
        .with_children(|v| {
            v.spawn((Node { width: px(side), height: px(side), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.22)), ImageNode::default(), AddPreviewPic));
            v.spawn((Node { margin: UiRect::top(px(4)), max_width: px(side), ..default() }, Text::default(), font(12.0), TextColor(ui::TEXT), TextLayout::justify(bevy::text::Justify::Center), AddPreviewText(0)));
            v.spawn((Node { max_width: px(side), ..default() }, Text::default(), font(10.0), TextColor(ui::DIM), TextLayout::justify(bevy::text::Justify::Center), AddPreviewText(1)));
        });
}

/// The chosen thing added (a model at its size in its own level), ahead of the camera or where the line `toward`
/// meets the floor. A model that can't be drawn, or an item with no model in this world (most items' models come with
/// the levels that use them; the coins, potions and a few others are everywhere), is not added.
#[allow(clippy::too_many_arguments)]
fn choose(win: &mut AddWindow, ed: &mut Editor, play: &mut crate::play::Play, archive: Option<&mut crate::Archive>, models: &mut crate::added_view::AddedModels, camera: &Transform, toward: Option<Vec3>, e: Entry) {
    // An effect (part 38) is placed where it is dropped, or ahead of the camera.
    if let Some((fx, _)) = e.effect {
        win.note.clear();
        crate::level_editor::new_effect(ed, play, camera, toward, Some(fx));
        win.remember(&e);
        return;
    }
    // A sound (part 41) plays; dropped in the scene, it is a new point's looping sound.
    if let Some((bank, cue)) = e.sound {
        win.note.clear();
        match toward {
            Some(_) => {
                crate::level_editor::new_sound_point(ed, play, camera, toward, bank, cue);
                win.remember(&e);
            }
            None => play.preview_sound(bank, cue),
        }
        return;
    }
    // A ground texture (part 40) becomes the picked paint's, or the texture brush's (and the brush goes on).
    if let Some((world, group, repeat)) = e.ground {
        win.note.clear();
        crate::level_editor::texture_pick(ed, play, world, group, repeat, &e.name);
        win.remember(&e);
        return;
    }
    // A plant (part 36) becomes the plant brush's, and the brush goes on.
    if let Some((world, key)) = e.plant {
        win.note.clear();
        crate::level_editor::plant_pick(ed, world, key, &e.name);
        win.remember(&e);
        return;
    }
    // Part 64: a world tile, double-clicked, goes to the world; a version's puts it back.
    if let Some(w) = &e.world {
        win.note.clear();
        match (w, toward) {
            (WorldTile::Open(pack), None) => crate::level_editor::open_world(ed, play, *pack),
            (WorldTile::Version(f), None) => {
                crate::level_editor::version_load(ed, play, f);
                win.read_worlds();
            }
            (WorldTile::Open(_), Some(_)) => win.note = format!("{}: double-click a world to go there with the editor open", e.name),
            (WorldTile::Version(_), Some(_)) => win.note = format!("{}: double-click a version to put it back as this world (Ctrl+Z undoes it)", e.name),
        }
        return;
    }
    // A prefab is put in where it is dropped (or ahead of the camera); a world file, double-clicked, becomes a world.
    if let Some(f) = &e.file {
        win.note.clear();
        if !is_world_file(f) {
            crate::level_editor::prefab_drop(ed, play, camera, toward, f);
            win.remember(&e);
        } else if toward.is_none() {
            crate::level_editor::world_import(ed, play, f);
        } else {
            win.note = format!("{}: double-click a world file to bring it in as a new world of yours", e.name);
        }
        return;
    }
    let (size, bounds) = match e.thing {
        Thing::Model { pack, object } => match archive.and_then(|a| models.load(a, pack, object)) {
            Some(s) => (s.size, Some((s.lo, s.hi))),
            None => {
                win.note = format!("{} has no model that can be drawn", e.name);
                return;
            }
        },
        Thing::Item { id } => {
            let pack = play.world.pack;
            if !archive.is_some_and(|a| matches!(crate::item_model(&mut a.disc, &a.index, &mut None, id, pack), Ok(Some(_)))) {
                win.note = format!("{} has no model in this world, so it couldn't be seen", e.name);
                return;
            }
            ([1.0; 3], None)
        }
        Thing::Character { .. } => ([1.0; 3], None),
        Thing::Scenery { .. } | Thing::SceneryNear { .. } => match archive.zip(crate::added_view::Look::of(&e.thing)).and_then(|(a, l)| models.load_scenery(a, l)) {
            Some(s) => (s.size, Some((s.lo, s.hi))),
            None => {
                win.note = format!("{} has no piece that can be drawn", e.name);
                return;
            }
        },
    };
    // A kit piece (part 56) is solid by its box (a model with walls and floors of its own keeps them) and snaps.
    let kit = win.kit_of(&e).map(|(kind, _)| {
        let own = matches!(e.thing, Thing::Model { pack, object } if win.solid_models.contains(&(pack, object)));
        (kind, if own { neopets_sim::level_edit::Collide::Own } else { neopets_sim::level_edit::Collide::Box })
    });
    crate::level_editor::add_thing(ed, play, camera, toward, e.thing.clone(), size, bounds, &e.name, kit);
    win.note.clear();
    win.remember(&e);
}

/// The Project's clicks, drags, wheel and search, and the lists arriving from the disc. Runs after the panels' own
/// input (`ui::ui_input`, which gives its search the keys) and before the view's mouse.
#[allow(clippy::too_many_arguments)]
pub fn add_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time<bevy::time::Real>>,
    eui: Res<ui::EditorUi>,
    mut archive: Option<ResMut<crate::Archive>>,
    play: Option<ResMut<PlayState>>,
    cameras: Query<(&Camera, &GlobalTransform, &Transform), With<Orbit>>,
    mut models: ResMut<crate::added_view::AddedModels>,
    mut ed: ResMut<Editor>,
    mut win: ResMut<AddWindow>,
) {
    let win = &mut *win;
    if !ed.open {
        win.press = None;
        win.dragging = false;
        win.typing = false;
        // Part 44's Stamp, ghost and a script's drag end with the editor.
        win.stamp = None;
        win.ghost = None;
        win.script_drag = false;
        if ed.stamping {
            ed.stamping = false;
        }
        return;
    }
    let Some(mut play) = play else { return };
    let play = &mut play.play;
    let Some((camera, cam, cam_t)) = cameras.iter().next() else { return };
    let cam_t = *cam_t;
    if !win.started {
        if let Some(a) = archive.as_deref() {
            win.start(a, play);
        }
    }
    if win.here != play.world.pack {
        win.here = play.world.pack;
        win.refilter();
    }
    let sounds = win.lists[9].len();
    win.receive(play);
    // The sound tiles take the user's names as they come, and when they change (part 41).
    let renamed = std::mem::take(&mut ed.sound_names_changed);
    if (renamed || win.lists[9].len() != sounds) && win.name_sounds(&ed.sound_names) && (win.folder == SOUNDS || win.searching) {
        win.refilter();
    }
    // Part 71: the names file read again when it changes (the tiles show the names as an AI gives them).
    win.reread_names(time.elapsed_secs());
    // Report 405: the kit pieces found so far, for the editor (the level's own pieces are kit pieces too).
    if win.kit_kinds.len() != ed.panel_kits.len() {
        ed.panel_kits = win.kit_kinds.iter().map(|(l, (k, _))| (*l, *k)).collect();
    }
    // Part 64: the File menu's folders shown (Open, Saved versions, Import), and the Worlds folders read again once a
    // world is made or saved.
    if win.open_pack != ed.pack {
        win.open_pack = ed.pack;
        win.read_worlds();
    }
    if std::mem::take(&mut ed.worlds_changed) {
        win.read_worlds();
    }
    if let Some(name) = ed.folder_ask.take() {
        ed.tl.shown = false;
        ed.fl.shown = false;
        win.everywhere = false;
        win.open_folder(name);
    }
    // Report 405: the Inspector's Favourite button, once the favourites have been read (they are written back whole).
    if win.started {
        if let Some(t) = ed.favourite_ask.take() {
            win.toggle_favourite(&t);
            let note = win.note.clone();
            ed.say(note);
        }
    }
    if std::mem::take(&mut ed.prefabs_changed) || (win.started && win.lists[4].is_empty() && win.lists[5].is_empty() && !win.files_read) {
        win.files_read = true;
        win.read_files();
        win.refilter();
    }
    // NEOPETS_EDITOR_TEST's "add ..." actions (diagnostic): `add window` (the search gets the keys), `add folder k`
    // (0 Favourites), `add tab k` (0 the characters, 1 all the models, 2 the items), `add search word`, `add print`
    // (the folder's tiles so far, to the log), `add choose` (the tile picked, or the first), `add pick k` (the k-th tile
    // shown), `add fav` (the tile picked, or the first, in or out of Favourites), and `add model P O`, `add character
    // R O`, `add item I` straight in.
    let acts: Vec<String> = ed.test_do.iter().filter(|a| a.starts_with("add ")).cloned().collect();
    ed.test_do.retain(|a| !a.starts_with("add "));
    for act in acts {
        let words: Vec<&str> = act.split_whitespace().collect();
        let num = |k: usize| words.get(k).and_then(|w| w.parse::<u32>().ok());
        match words.get(1).copied() {
            Some("window") => ed.search = Some(Search::Project),
            Some("folder") => win.set_folder(num(2).unwrap_or(FIRST as u32) as usize),
            Some("tab") => win.set_folder([2, 8, 9][(num(2).unwrap_or(0) as usize).min(2)]),
            Some("pick") => {
                let k = win.top * win.cols.max(1) + num(2).unwrap_or(0) as usize;
                win.at = (k < win.view.len()).then_some(k);
            }
            Some("fav") => {
                if let Some(e) = win.picked() {
                    win.toggle_favourite(&e.thing);
                }
            }
            Some("search") => {
                win.filter = words[2..].join(" ");
                win.at = None;
                win.top = 0;
                win.refilter();
            }
            Some("print") => {
                for &i in win.view.iter().take(40) {
                    let e = &win.list()[i];
                    // Part 71: a thing the user has named says its name and tags (and its key) last.
                    let named = match (entry_key(e), win.named(e)) {
                        (Some(k), Some(n)) => format!(" | named \"{}\"{} ({k}) | tile {:?}", n.name, if n.tags.is_empty() { String::new() } else { format!(" tags {}", n.tags.join(", ")) }, tile_text(e, Some(n))),
                        _ => String::new(),
                    };
                    // A search across every folder (part 44) says each one's folder too.
                    match win.found_in.get(i).filter(|_| win.searching) {
                        Some(&f) => info!("add window: {} | {} | in {}{named}", e.name, e.detail, FOLDERS[f].0),
                        None => info!("add window: {} | {}{named}", e.name, e.detail),
                    }
                }
            }
            // Part 44: `add everywhere on|off` (All folders), `add solid on|off`, `add world PACK|any|list` (the World
            // filter, or its list shown), `add recent` (the Recent folder's things, with their settings lines, to the
            // log), `add hover K|off` (tile K's preview shown, as when the pointer rests on it), `add drag K` (tile K
            // dragged, held until `add drop` lets it go where the cursor is: `at U V`), `add stamp on|off` (Stamp, with
            // the tile picked; `at U V`, `down` and `up` click in the view).
            Some("everywhere") => {
                win.everywhere = words.get(2) != Some(&"off");
                win.at = None;
                win.top = 0;
                win.refilter();
            }
            Some("solid") => {
                win.solid = words.get(2) != Some(&"off");
                win.at = None;
                win.top = 0;
                win.refilter();
            }
            Some("world") => match words.get(2).copied() {
                Some("list") => win.open_worlds(),
                Some(w) if w.parse::<u32>().is_ok() => {
                    win.set_world(w.parse().ok());
                    win.world_open = false;
                }
                _ => {
                    win.set_world(None);
                    win.world_open = false;
                }
            },
            Some("recent") => {
                for e in &win.lists[10] {
                    info!("add window: recent {} | {} | {}", e.name, e.detail, Used::of(e).and_then(|u| u.line()).unwrap_or_default());
                }
            }
            Some("hover") => win.hover_force = num(2).map(|k| win.top * win.cols.max(1) + k as usize),
            Some("drag") => {
                let i = win.top * win.cols.max(1) + num(2).unwrap_or(0) as usize;
                if i < win.view.len() {
                    win.at = Some(i);
                    win.press = Some((i, eui.cursor.unwrap_or_default()));
                    win.dragging = true;
                    win.script_drag = true;
                }
            }
            Some("drop") => win.script_drag = false,
            Some("stamp") => stamp_set(win, &mut ed, words.get(2) != Some(&"off")),
            Some("choose") => {
                if let Some(e) = win.picked() {
                    choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, None, e);
                }
            }
            // Part 41: `add name WORDS` starts naming the picked sound with WORDS typed (as a right click and typing
            // do), `add enter` keeps the name (as Enter does).
            // Part 71: the same for the picked thing of the disc (a model, a scenery piece, a character, an effect, a
            // plant or a ground texture): `add name stone well tags well, stone`.
            Some("name") => {
                let picked = win.picked();
                if let Some((b, c)) = picked.as_ref().and_then(|e| e.sound) {
                    win.naming = Some((b, c, words[2..].join(" ")));
                    ed.search = Some(Search::Project);
                } else if let Some(k) = picked.as_ref().and_then(entry_key) {
                    win.naming_thing = Some((k, words[2..].join(" ")));
                    ed.search = Some(Search::Project);
                }
            }
            Some("enter") => {
                if let Some((b, c, name)) = win.naming.take() {
                    win.note = crate::level_editor::name_sound(&mut ed, b, c, &name);
                    ed.search = None;
                } else if let Some((k, typed)) = win.naming_thing.take() {
                    win.note = win.name_thing(k, &typed);
                    ed.search = None;
                    info!("add window: {}", win.note);
                }
            }
            Some(kind) => {
                let thing = match (kind, num(2), num(3)) {
                    ("model", Some(pack), Some(object)) => Thing::Model { pack, object },
                    ("character", Some(region), Some(ordinal)) => Thing::Character { region, ordinal },
                    ("item", Some(id), _) => Thing::Item { id },
                    _ => continue,
                };
                let name = match &thing {
                    Thing::Item { id } => play.debug_item_name(*id as u16).unwrap_or_else(|| format!("Item {id}")),
                    Thing::Model { pack, object } => format!("Object {object} of world {pack}"),
                    Thing::Character { .. } => win.name_of(&thing).map_or("A character".to_string(), str::to_string),
                    Thing::Scenery { pack, .. } | Thing::SceneryNear { pack, .. } => format!("Scenery of world {pack}"),
                };
                choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, None, Entry { name, detail: String::new(), thing, group: None, file: None, plant: None, effect: None, ground: None, sound: None, world: None });
            }
            None => {}
        }
        ed.test_log(play, &act);
    }
    // The search's keys (from the frame after it got them): typed words, Backspace, the arrows to move among the
    // tiles, Enter to add the one picked (or the first), Esc to let the keys go.
    let focused = ed.search == Some(Search::Project);
    if !focused {
        win.naming = None;
        win.naming_thing = None;
    }
    // A sound's name being typed (part 41): letters, digits and spaces (Shift for capitals), Enter keeps it (an
    // empty one takes its name away), Esc leaves it as it was. Part 71: a thing's the same, with commas between its
    // tags (`stone well tags well, stone`).
    if focused && win.typing && (win.naming.is_some() || win.naming_thing.is_some()) {
        let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let thing = win.naming_thing.is_some();
        let most = if thing { neopets_sim::names::NAME_MOST + 200 } else { 60 };
        if let Some(name) = win.naming.as_mut().map(|n| &mut n.2).or(win.naming_thing.as_mut().map(|n| &mut n.1)) {
            for key in keys.get_just_pressed() {
                let ch = crate::dev_spawn::typed(*key).or_else(|| (thing && *key == KeyCode::Comma).then_some(','));
                if let Some(ch) = ch.filter(|_| name.len() < most) {
                    name.push(if shift { ch.to_ascii_uppercase() } else { ch });
                }
            }
            if keys.just_pressed(KeyCode::Backspace) {
                name.pop();
            }
        }
        if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
            if let Some((b, c, name)) = win.naming.take() {
                win.note = crate::level_editor::name_sound(&mut ed, b, c, &name);
                ed.search = None;
            } else if let Some((k, typed)) = win.naming_thing.take() {
                win.note = win.name_thing(k, &typed);
                ed.search = None;
            }
        }
        if keys.just_pressed(KeyCode::Escape) {
            win.naming = None;
            win.naming_thing = None;
            ed.search = None;
        }
    } else if focused && win.typing {
        // Report 380: a double click or Ctrl+A picks the whole text; a held Backspace goes on deleting.
        let (mut all, mut back) = (ed.search_all, ed.search_back);
        let changed = ui::search_keys(&keys, time.elapsed_secs(), &mut win.filter, &mut all, &mut back);
        (ed.search_all, ed.search_back) = (all, back);
        if changed {
            win.at = None;
            win.top = 0;
            win.refilter();
        }
        let cols = win.cols.max(1) as i64;
        for (k, by) in [(KeyCode::ArrowLeft, -1), (KeyCode::ArrowRight, 1), (KeyCode::ArrowUp, -cols), (KeyCode::ArrowDown, cols)] {
            if keys.just_pressed(k) {
                win.step(by);
            }
        }
        if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
            if let Some(e) = win.picked() {
                choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, None, e);
            }
        }
        if keys.just_pressed(KeyCode::Escape) {
            ed.search = None;
        }
    }
    win.typing = ed.search == Some(Search::Project);
    // The wheel over the Project moves its tiles a row a notch.
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / crate::PIXELS_PER_LINE,
    };
    if lines != 0.0 && win.world_open && matches!(eui.under, Some(Hit::Proj(ProjHit::WorldRow(_)))) {
        // The World list's rows (part 44).
        let last = win.world_choices().len().saturating_sub(WORLD_ROWS);
        win.world_top = (win.world_top as i64 - lines.round() as i64).clamp(0, last as i64) as usize;
    } else if lines != 0.0 && matches!(eui.under, Some(Hit::Folder(_) | Hit::Bar(ui::scroll_bar::Bar::Folders))) {
        // The folders' tree (part 44).
        let last = FOLDERS.len().saturating_sub(win.tree_rows.max(1));
        win.tree_top = (win.tree_top as i64 - lines.round() as i64).clamp(0, last as i64) as usize;
    } else if lines != 0.0 && eui.over == Some(Pane::Project) {
        win.top = (win.top as i64 - lines.round() as i64).clamp(0, win.max_top() as i64) as usize;
    }
    // A tile's star, or a right click on it, puts it in Favourites or takes it out.
    let starred = match eui.under {
        Some(Hit::Star(k)) if mouse.just_pressed(MouseButton::Left) => Some(k),
        Some(Hit::Tile(k) | Hit::Star(k)) if mouse.just_pressed(MouseButton::Right) => Some(k),
        _ => None,
    };
    // A sound's (part 41) starts naming it instead: the search box takes the name. Part 71: so does a right click on
    // the tile of a thing of the disc names are kept for (its star still makes it a favourite; an item's right click
    // too).
    let right_on_tile = matches!(eui.under, Some(Hit::Tile(_))) && mouse.just_pressed(MouseButton::Right);
    match starred.and_then(|k| win.tile_entry(k).cloned().map(|e| (k, e))) {
        Some((k, Entry { sound: Some((b, c)), .. })) => {
            win.at = Some(win.top * win.cols.max(1) + k);
            win.naming = Some((b, c, ed.sound_names.get(&(b, c)).cloned().unwrap_or_default()));
            ed.search = Some(Search::Project);
        }
        Some((k, e)) if right_on_tile && entry_key(&e).is_some() => {
            if let Some(key) = entry_key(&e) {
                win.at = Some(win.top * win.cols.max(1) + k);
                let text = win.naming_text(&key);
                win.naming_thing = Some((key, text));
                win.naming = None;
                ed.search = Some(Search::Project);
            }
        }
        Some((_, e)) if e.file.is_none() && e.ground.is_none() => win.toggle_favourite(&e.thing),
        _ => {}
    }
    if mouse.just_pressed(MouseButton::Left) {
        // A click anywhere else closes the World list (part 44).
        if !matches!(eui.under, Some(Hit::Proj(ProjHit::World | ProjHit::WorldRow(_)))) {
            win.world_open = false;
        }
        match eui.under {
            // A folder clicked shows its own (a search across every folder ends, as Unity's does).
            Some(Hit::Folder(k)) => {
                win.everywhere = false;
                win.set_folder(k);
            }
            Some(Hit::Proj(p)) => proj_click(win, &mut ed, p),
            Some(Hit::Tile(k)) => {
                let i = win.top * win.cols.max(1) + k;
                if i < win.view.len() {
                    let now = time.elapsed_secs();
                    let double = win.last_click.is_some_and(|(t, j)| j == i && now - t < 0.4);
                    win.at = Some(i);
                    win.note.clear();
                    // While stamping, the tile clicked is what is stamped (part 44).
                    if let Some(e) = win.picked().filter(|e| win.stamp.is_some() && stampable(e)) {
                        win.stamp = Some(e);
                    }
                    if double {
                        win.last_click = None;
                        if let Some(e) = win.picked() {
                            choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, None, e);
                        }
                    } else {
                        win.last_click = Some((now, i));
                        win.press = eui.cursor.map(|c| (i, c));
                    }
                }
            }
            _ => {}
        }
    }
    // A tile dragged out of the Project and let go over the scene is added where the mouse points at the floor.
    if let Some((i, from)) = win.press {
        if mouse.pressed(MouseButton::Left) || win.script_drag {
            if !win.dragging && eui.cursor.is_some_and(|c| c.distance(from) > 6.0) {
                win.dragging = true;
            }
        } else {
            win.press = None;
            if std::mem::take(&mut win.dragging) && eui.over.is_none() {
                let entry = win.view.get(i).map(|&j| win.list()[j].clone());
                if let (Some(c), Some(e)) = (eui.cursor, entry) {
                    if let Ok(ray) = camera.viewport_to_world(cam, c) {
                        choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, Some(*ray.direction), e);
                    }
                }
            }
        }
    }
    // Stamp (part 44): each click in the view places the thing where the pointer meets the floor (Alt and the button
    // turn the view instead). Esc stops it, and so does another tool taking the view's clicks.
    if win.stamp.is_some() && (ed.sculpt.on || ed.planting.on || ed.texturing.on || ed.measuring) {
        win.stamp = None;
    }
    if win.stamp.is_some() && ed.search.is_none() && keys.just_pressed(KeyCode::Escape) {
        win.stamp = None;
        win.note = "Stamp off".to_string();
    }
    if let (Some(e), Some(c)) = (win.stamp.clone(), eui.cursor) {
        if mouse.just_pressed(MouseButton::Left) && eui.over.is_none() && !keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
            if let Ok(ray) = camera.viewport_to_world(cam, c) {
                choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, Some(*ray.direction), e.clone());
                info!("add window: stamped {}", e.name);
                if crate::level_editor::scripted() {
                    ed.test_log(play, &format!("stamped {}", e.name));
                }
            }
        }
    }
    if ed.stamping != win.stamp.is_some() {
        ed.stamping = win.stamp.is_some();
    }
    // The ghost (part 44): the thing dragged, or stamped, under the pointer over the scene (`add_ghost` draws it).
    let ghosted = if win.dragging { win.press.and_then(|(i, _)| win.view.get(i)).map(|&j| win.list()[j].clone()) } else { win.stamp.clone() };
    win.ghost = match (ghosted.and_then(|e| ghost_look(&e, win.here)), eui.cursor) {
        (Some(look), Some(c)) if eui.over.is_none() => camera.viewport_to_world(cam, c).ok().map(|r| (look, *r.direction)),
        _ => None,
    };
}

/// A Project bar button or World list row clicked (part 44).
fn proj_click(win: &mut AddWindow, ed: &mut Editor, p: ProjHit) {
    match p {
        ProjHit::Everywhere => {
            win.everywhere = !win.everywhere;
            win.at = None;
            win.top = 0;
            win.refilter();
            win.note = if win.everywhere { "Searching every folder: type in the search, or pick Solid or a World".to_string() } else { "Searching the folder open".to_string() };
        }
        ProjHit::Solid => {
            win.solid = !win.solid;
            win.at = None;
            win.top = 0;
            win.refilter();
            win.note.clear();
        }
        ProjHit::World => {
            if win.world_open {
                win.world_open = false;
            } else {
                win.open_worlds();
            }
        }
        ProjHit::WorldRow(k) => {
            if let Some(&(w, _)) = win.world_choices().get(win.world_top + k) {
                win.set_world(w);
                win.note.clear();
            }
            win.world_open = false;
        }
        ProjHit::Stamp => stamp_set(win, ed, win.stamp.is_none()),
    }
}

/// Stamp on with the tile picked, or off (part 44). Sculpting, painting and measuring stop (they take the view's
/// clicks too).
fn stamp_set(win: &mut AddWindow, ed: &mut Editor, on: bool) {
    if !on {
        if win.stamp.take().is_some() {
            win.note = "Stamp off".to_string();
        }
        return;
    }
    match win.at.and_then(|_| win.picked()) {
        Some(e) if stampable(&e) => {
            win.note = format!("Stamping {}: each click in the view places one (Stamp or Esc stops)", e.name);
            win.stamp = Some(e);
            ed.sculpt.on = false;
            ed.planting.on = false;
            ed.texturing.on = false;
            ed.measuring = false;
        }
        Some(_) => win.note = "Stamp places models, characters, items, effects, sounds and prefabs: pick one of those".to_string(),
        None => win.note = "Pick a tile first: Stamp places it at each click in the view".to_string(),
    }
}

/// The Project's words, tiles and colours.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn add_show(
    mut win: ResMut<AddWindow>,
    ed: Res<Editor>,
    mut eui: ResMut<ui::EditorUi>,
    grid: Query<&ComputedNode, With<AddGrid>>,
    mut texts: ParamSet<(Query<(&mut Text, &mut TextColor), With<AddSearch>>, Query<&mut Text, With<AddCount>>, Query<&mut Text, With<AddPath>>, Query<(&mut Text, &mut TextColor, &AddName)>, Query<&mut Text, With<AddDragText>>, Query<(&mut Text, &AddBarText)>, Query<(&mut Text, &AddWorldRow)>)>,
    mut hits: Query<(&Hit, &mut BackgroundColor, &mut Node, &mut Visibility), Without<AddIcon>>,
    mut drag: Query<(&mut Node, &mut Visibility), (With<AddDrag>, Without<Hit>)>,
    mut world_list: Query<&mut Visibility, (With<AddWorldList>, Without<Hit>, Without<AddDrag>)>,
    mut tree_rows: Query<(&AddTreeRow, &mut Node), (Without<Hit>, Without<AddDrag>)>,
) {
    if !ed.open {
        return;
    }
    if let Ok(n) = grid.single() {
        let s = n.size() * n.inverse_scale_factor();
        // Report 407: the scroll bar's width is the grid's own, beside the tiles.
        win.cols = (((s.x - 8.0 - ui::scroll_bar::WIDTH) / TILE_W).floor() as usize).max(1);
        win.rows = (((s.y - 8.0) / TILE_H).floor() as usize).max(1);
        win.top = win.top.min(win.max_top());
        // The tree's rows (16 high, 2 of padding above and below) in the same height.
        win.tree_rows = (((s.y - 4.0) / 16.0).floor() as usize).max(1);
        win.tree_top = win.tree_top.min(FOLDERS.len().saturating_sub(win.tree_rows));
    }
    // Report 407: the tiles' and the folders' scroll bars, dragged or clicked, and where each list is now.
    {
        use ui::scroll_bar::{Bar, Span};
        if let Some(first) = eui.bars.take(Bar::Tiles) {
            win.top = (first.round().max(0.0) as usize).min(win.max_top());
        }
        if let Some(first) = eui.bars.take(Bar::Folders) {
            win.tree_top = (first.round().max(0.0) as usize).min(FOLDERS.len().saturating_sub(win.tree_rows));
        }
        let rows = win.view.len().div_ceil(win.cols.max(1));
        eui.bars.set(Bar::Tiles, Span { first: win.top as f32, shown: win.rows.max(1) as f32, total: rows as f32 });
        eui.bars.set(Bar::Folders, Span { first: win.tree_top as f32, shown: win.tree_rows.max(1) as f32, total: FOLDERS.len() as f32 });
    }
    let eui = &*eui;
    let win = &*win;
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    let focused = ed.search == Some(Search::Project);
    for (mut t, mut c) in &mut texts.p0() {
        let (s, color) = match (focused, win.filter.is_empty()) {
            (true, _) if win.naming.is_some() => (format!("{}_", win.naming.as_ref().map_or("", |n| n.2.as_str())), ui::TEXT),
            (true, _) if win.naming_thing.is_some() => (format!("{}_", win.naming_thing.as_ref().map_or("", |n| n.1.as_str())), ui::TEXT),
            (true, _) if ed.search_all => (win.filter.clone(), Color::WHITE),
            (true, _) => (format!("{}_", win.filter), ui::TEXT),
            (false, true) => ("Search (A)".to_string(), ui::DIM),
            (false, false) => (win.filter.clone(), ui::TEXT),
        };
        set(&mut t, s);
        if c.0 != color {
            c.0 = color;
        }
    }
    let list = win.list();
    for mut t in &mut texts.p1() {
        let s = if let Some((b, c, _)) = win.naming.as_ref().filter(|_| focused) {
            format!("Naming sound {c} of bank {b}: type its name in the search box; Enter keeps it (empty: no name), Esc leaves it")
        } else if let Some((key, _)) = win.naming_thing.as_ref().filter(|_| focused) {
            format!("Naming {key}: type its name in the search box, then tags and its tags (stone well tags well, stone); Enter keeps it (empty: no name), Esc leaves it")
        } else if !win.note.is_empty() {
            win.note.clone()
        } else if let Some(s) = &win.stamp {
            format!("Stamping {}: each click in the view places one; Stamp or Esc stops", s.name)
        } else if let Some((i, e)) = win.at.and_then(|a| win.view.get(a)).map(|&i| (i, &list[i])) {
            // A search across every folder (part 44) says the tile's folder.
            let e = &match win.found_in.get(i).filter(|_| win.searching) {
                Some(&f) => Entry { detail: format!("{}, in {}", e.detail, FOLDERS[f].0), ..e.clone() },
                None => e.clone(),
            };
            // Part 71: the user's name and tags first.
            let nameable = entry_key(e).is_some();
            let e = &match win.named(e) {
                Some(n) => Entry { name: format!("\"{}\"{} {}", n.name, if n.tags.is_empty() { String::new() } else { format!(" (tags {})", n.tags.join(", ")) }, e.name), ..e.clone() },
                None => e.clone(),
            };
            match &e.file {
                None if nameable && e.ground.is_none() => format!("{}  ({})  double-click or drag it into the scene to add it; a right click names it, its star makes it a favourite", e.name, e.detail),
                None if nameable => format!("{}  ({})  double-click it or drag it into the scene to paint it on your ground with the texture brush (L), or to give it to the picked paint; a right click names it", e.name, e.detail),
                _ if e.sound.is_some() => format!("{}  ({})  double-click it to hear it; a right click names it; drag it into the scene for a point with it looping", e.name, e.detail),
                _ if matches!(e.world, Some(WorldTile::Open(_))) => format!("{}  ({})  double-click it to go there with the editor open", e.name, e.detail),
                _ if e.world.is_some() => format!("{}  ({})  double-click it to put it back as this world (Ctrl+Z undoes it)", e.name, e.detail),
                Some(f) if is_world_file(f) => format!("{}  ({})  double-click it to bring it in as a new world of yours", e.name, e.detail),
                Some(_) => format!("{}  ({})  double-click or drag it into the scene to put it in", e.name, e.detail),
                None if e.ground.is_some() => format!("{}  ({})  double-click it or drag it into the scene to paint it on your ground with the texture brush (L), or to give it to the picked paint", e.name, e.detail),
                None => format!("{}  ({})  double-click or drag it into the scene to add it; its star or a right click makes it a favourite", e.name, e.detail),
            }
        } else if win.view.is_empty() && win.filter.is_empty() && win.folder == PREFABS {
            "No prefabs yet: pick some things (your pieces, or the level's own models and scenery) and press Save as prefab in the Inspector".to_string()
        } else if win.view.is_empty() && win.filter.is_empty() && win.folder == TEMPLATES {
            format!("No templates: they come in the game folder's templates folder; your own go in {}", crate::templates::user_folder().display())
        } else if win.view.is_empty() && win.filter.is_empty() && win.folder == WORLD_FILES {
            format!("No world files yet: Export world in the Inspector's World section writes one ({})", crate::level_editor::world_folder().display())
        } else {
            let reading = if win.reading[folder_list(win.folder)] { "; reading the disc" } else { "" };
            if win.folder == FAVOURITES && win.view.is_empty() && win.filter.is_empty() {
                "No favourites yet: click the star on a tile (or right-click the tile) to keep it here".to_string()
            } else if win.folder == RECENT && win.view.is_empty() && win.filter.is_empty() && !win.searching {
                "Nothing placed yet: what you place or pick from the Project comes here, the latest first".to_string()
            } else {
                format!("{} here{}{reading}; click a tile, then double-click it or drag it into the scene", win.view.len(), win.filters_said())
            }
        };
        set(&mut t, s);
    }
    for mut t in &mut texts.p2() {
        // The folder's path: its parents up the tree.
        let mut path = vec![FOLDERS[win.folder].0];
        let mut depth = FOLDERS[win.folder].1;
        for (name, d) in FOLDERS[..win.folder].iter().rev() {
            if *d < depth {
                path.push(name);
                depth = *d;
            }
        }
        path.reverse();
        // A search across every folder (part 44) is in none of them.
        set(&mut t, if win.searching { "Search: all folders".to_string() } else { path.join(" > ") });
    }
    // The World button says the world (part 44), and the World list its rows.
    for (mut t, b) in &mut texts.p5() {
        if b.0 == ProjHit::World {
            set(&mut t, win.world.map_or_else(|| "World: any".to_string(), |w| format!("World: {}", win.world_name(w))));
        }
    }
    let choices = if win.world_open { win.world_choices() } else { Vec::new() };
    for (mut t, r) in &mut texts.p6() {
        set(&mut t, choices.get(win.world_top + r.0).map_or(String::new(), |c| c.1.clone()));
    }
    for mut v in &mut world_list {
        let want = if win.world_open && !ed.tl.shown && !ed.fl.shown { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    let entry = |k: usize| win.tile_entry(k);
    for (mut t, mut c, n) in &mut texts.p3() {
        let named = entry(n.0).and_then(|e| win.named(e));
        set(&mut t, entry(n.0).map_or(String::new(), |e| tile_text(e, named)));
        // Part 71: the user's names in their own colour.
        let color = if named.is_some() { NAMED_TEXT } else { ui::TEXT };
        if c.0 != color {
            c.0 = color;
        }
    }
    let dragged = win.press.and_then(|(i, _)| win.view.get(i)).map(|&i| &list[i]);
    for mut t in &mut texts.p4() {
        set(&mut t, dragged.map_or(String::new(), |e| format!("+ {}", e.name)));
    }
    for (h, mut bg, mut node, mut vis) in &mut hits {
        let hover = eui.under == Some(*h);
        let (c, shown) = match *h {
            Hit::Folder(k) => (
                if k == win.folder && !win.searching {
                    ui::SELECTED
                } else if hover {
                    ui::ROW_HOVER
                } else {
                    Color::NONE
                },
                k >= win.tree_top,
            ),
            Hit::Tile(k) => {
                let at = win.top * win.cols + k;
                (
                    if win.at == Some(at) {
                        ui::SELECTED
                    } else if hover {
                        ui::ROW_HOVER
                    } else {
                        Color::NONE
                    },
                    entry(k).is_some(),
                )
            }
            // Part 44's World list rows, and the bar's buttons (on when their scope or filter is).
            Hit::Proj(ProjHit::WorldRow(k)) => {
                let w = choices.get(win.world_top + k).map(|c| c.0);
                (
                    if w.is_some_and(|w| w == win.world) {
                        ui::SELECTED
                    } else if hover {
                        ui::ROW_HOVER
                    } else {
                        Color::NONE
                    },
                    w.is_some(),
                )
            }
            Hit::Proj(b) => {
                let on = match b {
                    ProjHit::Everywhere => win.everywhere,
                    ProjHit::Solid => win.solid,
                    ProjHit::World => win.world.is_some() || win.world_open,
                    ProjHit::Stamp => win.stamp.is_some(),
                    ProjHit::WorldRow(_) => false,
                };
                (
                    if on {
                        ui::BUTTON_ON
                    } else if hover {
                        ui::BUTTON_HOVER
                    } else {
                        ui::BUTTON
                    },
                    true,
                )
            }
            _ => continue,
        };
        if bg.0 != c {
            bg.0 = c;
        }
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let v = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
    // The Assets row (no folder of its own to click) scrolls with the rest.
    for (r, mut node) in &mut tree_rows {
        let display = if r.0 >= win.tree_top { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    for (mut node, mut vis) in &mut drag {
        let v = match (win.dragging, eui.cursor) {
            (true, Some(c)) => {
                node.left = px(c.x + 14.0);
                node.top = px(c.y + 10.0);
                Visibility::Inherited
            }
            _ => Visibility::Hidden,
        };
        if *vis != v {
            *vis = v;
        }
    }
}

/// The tiles' pictures (asked for as they come into view, `asset_pics`), their letters and colours until a picture
/// comes (or where none can be drawn), and the stars.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn add_pictures(
    win: Res<AddWindow>,
    ed: Res<Editor>,
    eui: Res<ui::EditorUi>,
    archive: Option<Res<crate::Archive>>,
    mut pics: ResMut<crate::asset_pics::Pics>,
    mut images: ResMut<Assets<Image>>,
    mut icons: Query<(&AddIcon, &mut BackgroundColor)>,
    mut letters: Query<(&AddLetter, &mut Text)>,
    mut pictures: Query<(&AddPic, &mut ImageNode, &mut Visibility), (Without<AddStar>, Without<AddTreeStar>)>,
    mut stars: Query<(&AddStar, &mut ImageNode), (Without<AddPic>, Without<AddTreeStar>)>,
    mut tree_star: Query<&mut ImageNode, (With<AddTreeStar>, Without<AddPic>, Without<AddStar>)>,
    state: Option<Res<PlayState>>,
) {
    if !ed.open {
        return;
    }
    if let Some(s) = state.as_deref() {
        pics.effects_from(&s.play);
        // The items' homes (part 48), for the pictures of items this world has no model of.
        if let Some(a) = archive.as_deref() {
            crate::item_homes(a, || crate::dev_menu::worlds(&s.play));
        }
    }
    let star = pics.star(&mut images);
    for mut i in &mut tree_star {
        if i.image != star {
            i.image = star.clone();
        }
    }
    let shown: Vec<(usize, &Entry, Option<crate::asset_pics::PicKey>)> = (0..TILES).filter_map(|k| win.tile_entry(k).map(|e| (k, e, pic_of(e, win.here)))).collect();
    // The tiles shown first, then the next rows (ready when scrolled to).
    let mut wanted: Vec<crate::asset_pics::PicKey> = shown.iter().filter_map(|s| s.2).collect();
    let first = (win.top + win.rows.max(1)) * win.cols.max(1);
    wanted.extend((first..first + 2 * win.cols.max(1)).filter_map(|i| win.view.get(i)).filter_map(|&i| pic_of(&win.list()[i], win.here)));
    pics.step(archive.as_deref(), &mut images, &wanted);
    let picture = |k: usize| shown.iter().find(|s| s.0 == k).and_then(|s| s.2).and_then(|key| pics.get(&key)).flatten();
    for (i, mut bg) in &mut icons {
        let Some((_, e, _)) = shown.iter().find(|s| s.0 == i.0) else { continue };
        let c = if picture(i.0).is_some() { Color::srgba(0.0, 0.0, 0.0, 0.18) } else { entry_look(e).0 };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (l, mut t) in &mut letters {
        let s = match shown.iter().find(|s| s.0 == l.0) {
            Some((k, e, _)) if picture(*k).is_none() => entry_look(e).1,
            _ => "",
        };
        if t.0 != s {
            t.0 = s.to_string();
        }
    }
    for (p, mut image, mut vis) in &mut pictures {
        let v = match picture(p.0) {
            Some(h) => {
                if image.image != *h {
                    image.image = h.clone();
                }
                Visibility::Inherited
            }
            None => Visibility::Hidden,
        };
        if *vis != v {
            *vis = v;
        }
    }
    for (s, mut image) in &mut stars {
        if image.image != star {
            image.image = star.clone();
        }
        let fav = shown.iter().find(|x| x.0 == s.0).is_some_and(|x| win.is_favourite(&x.1.thing));
        let file = shown.iter().find(|x| x.0 == s.0).is_some_and(|x| x.1.file.is_some() || x.1.sound.is_some());
        let c = match eui.under {
            _ if file => Color::NONE,
            Some(Hit::Star(k)) if k == s.0 => STAR_HOVER,
            _ if fav => STAR_ON,
            Some(Hit::Tile(k)) if k == s.0 => STAR_OFF,
            _ => Color::NONE,
        };
        if image.color != c {
            image.color = c;
        }
    }
}

/// The hover preview (part 44): once the pointer has rested on a tile a moment (or a script's `add hover K`), its
/// thing bigger and turning once round every few seconds (`asset_pics::turn`; a ground texture or an effect bigger and
/// still), with its name and what it is, over the scene above the tile; the tile's own picture until the turn is made.
/// Nothing for a tile with no picture (a sound), while a tile is dragged, or with the Timeline up.
#[allow(clippy::type_complexity)]
pub fn add_preview(
    time: Res<Time<bevy::time::Real>>,
    mut win: ResMut<AddWindow>,
    ed: Res<Editor>,
    eui: Res<ui::EditorUi>,
    mut pics: ResMut<crate::asset_pics::Pics>,
    mut boxes: Query<(&mut Node, &mut Visibility), (With<AddPreview>, Without<AddPreviewPic>)>,
    mut pictures: Query<&mut ImageNode, With<AddPreviewPic>>,
    mut texts: Query<(&mut Text, &AddPreviewText)>,
) {
    if !ed.open {
        return;
    }
    let now = time.elapsed_secs();
    let cols = win.cols.max(1);
    let over = match eui.under {
        Some(Hit::Tile(k) | Hit::Star(k)) => Some(win.top * cols + k),
        _ => None,
    }
    .filter(|&i| i < win.view.len() && !win.dragging);
    win.hover_at = match (over, win.hover_at) {
        (Some(i), Some((j, since))) if i == j => Some((j, since)),
        (Some(i), _) => Some((i, now)),
        (None, _) => None,
    };
    let shown = win.hover_force.or(win.hover_at.filter(|&(_, since)| now - since >= HOVER_DELAY).map(|(i, _)| i)).filter(|&i| i < win.view.len() && !win.dragging && !ed.tl.shown && !ed.fl.shown);
    let entry = shown.map(|i| win.list()[win.view[i]].clone());
    let key = entry.as_ref().and_then(|e| pic_of(e, win.here));
    // A frame of the turn, or the tile's own picture while it is made.
    let image = key.and_then(|k| {
        let frame = pics.turn(k).filter(|f| !f.is_empty()).map(|f| f[(now * TURN_FPS) as usize % f.len()].clone());
        frame.or_else(|| pics.get(&k).flatten().cloned())
    });
    let side = crate::asset_pics::BIG as f32 + 14.0;
    for (mut node, mut vis) in &mut boxes {
        let v = match (shown, &image) {
            (Some(i), Some(_)) => {
                // Over the tile's column, kept on the window between the Hierarchy's edge and the Inspector's.
                let x = TREE_W + 4.0 + ((i % cols) as f32 + 0.5) * TILE_W - side / 2.0;
                let left = px(x.clamp(4.0, (eui.size.x - ui::insp_w() - side - 4.0).max(4.0)));
                if node.left != left {
                    node.left = left;
                }
                Visibility::Inherited
            }
            _ => Visibility::Hidden,
        };
        if *vis != v {
            *vis = v;
        }
    }
    for mut p in &mut pictures {
        if let Some(h) = image.as_ref().filter(|h| p.image != **h) {
            p.image = h.clone();
        }
    }
    for (mut t, which) in &mut texts {
        let s = match (&entry, which.0) {
            // Part 71: the user's name first.
            (Some(e), 0) => win.named(e).map_or_else(|| e.name.clone(), |n| format!("{} ({})", n.name, e.name)),
            (Some(e), _) => e.detail.clone(),
            (None, _) => String::new(),
        };
        if t.0 != s {
            t.0 = s;
        }
    }
}

/// The ghost's tint and see-through-ness (part 44), and its ring's.
const GHOST: Color = Color::srgba(0.72, 0.88, 1.0, 0.5);
const GHOST_RING: Color = Color::srgba(0.45, 0.80, 1.0, 0.55);

/// The ghost (part 44): a see-through copy of the thing dragged out of the Project, or stamped, standing where a drop or
/// a click would put it (`level_editor::drop_place`) while the pointer is over the scene; a flat ring there for what
/// has no model (an effect, a sound, a prefab), or while the model's drawing is made (`asset_pics`, on its workers).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn add_ghost(
    mut commands: Commands,
    win: Res<AddWindow>,
    ed: Res<Editor>,
    play: Option<Res<PlayState>>,
    cameras: Query<&Transform, With<Orbit>>,
    mut pics: ResMut<crate::asset_pics::Pics>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut ghosts: Query<(Entity, &AddGhost, &mut Transform), Without<Orbit>>,
    mut made: Local<Vec<(Option<crate::asset_pics::PicKey>, Vec<(Handle<Mesh>, Handle<StandardMaterial>)>)>>,
) {
    let want = win.ghost.filter(|_| ed.open);
    let (Some((look, toward)), Some(play), Some(cam)) = (want, play.as_deref(), cameras.iter().next()) else {
        for (e, ..) in &ghosts {
            commands.entity(e).despawn();
        }
        return;
    };
    let drawing = match look {
        GhostLook::Model(k) => pics.ghost(k).flatten().map(|d| (k, d)),
        GhostLook::Ring => None,
    };
    let key = drawing.as_ref().map(|(k, _)| *k);
    // A placed object stands on its box's bottom middle at its size in its own level, as `add_thing` puts it; a
    // character or an item on its own point.
    let t = match &drawing {
        Some((k, d)) => {
            let model = matches!(k, crate::asset_pics::PicKey::Model(..) | crate::asset_pics::PicKey::Scenery(..));
            let place = crate::level_editor::drop_place(&ed, &play.play, cam, Some(toward), if model { d.size } else { [1.0; 3] }, model.then(|| d.bounds()));
            Transform::from_matrix(Mat4::from_cols_array(&place.matrix()))
        }
        None => Transform::from_translation(Vec3::from(crate::level_editor::drop_place(&ed, &play.play, cam, Some(toward), [1.0; 3], None).at) + Vec3::Y * 0.03),
    };
    let mut have = false;
    for (e, g, mut gt) in &mut ghosts {
        if g.0 == key && !have {
            if *gt != t {
                *gt = t;
            }
            have = true;
        } else {
            commands.entity(e).despawn();
        }
    }
    if have {
        return;
    }
    let parts = match made.iter().position(|(k, _)| *k == key) {
        Some(i) => made[i].1.clone(),
        None => {
            let parts = match &drawing {
                Some((_, d)) => ghost_parts(d, &mut meshes, &mut materials, &mut images),
                None => vec![(meshes.add(Torus::new(0.55, 0.8).mesh().minor_resolution(8).major_resolution(40)), materials.add(StandardMaterial { base_color: GHOST_RING, alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, ..default() }))],
            };
            made.push((key, parts.clone()));
            if made.len() > 6 {
                made.remove(0);
            }
            parts
        }
    };
    commands.spawn((t, Visibility::Visible, AddGhost(key))).with_children(|c| {
        // A ghost casts no shadow and takes none.
        for (mesh, material) in parts {
            c.spawn((Mesh3d(mesh), MeshMaterial3d(material), bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver));
        }
    });
}

/// A drawing's parts as the ghost's meshes: each in its texture and colours (the GS's gamma made linear), tinted and
/// half see-through, both sides drawn, not lit.
fn ghost_parts(d: &crate::asset_pics::Drawing, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Vec<(Handle<Mesh>, Handle<StandardMaterial>)> {
    tinted_parts(d, GHOST, meshes, materials, images)
}

/// `ghost_parts` in another tint (part 85: a proposal's new pieces in green, its moved ones in orange).
pub(crate) fn tinted_parts(d: &crate::asset_pics::Drawing, tint: Color, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Vec<(Handle<Mesh>, Handle<StandardMaterial>)> {
    use bevy::mesh::{Indices, PrimitiveTopology};
    let mut look = |texture: Option<Handle<Image>>| materials.add(StandardMaterial { base_color: tint, base_color_texture: texture, alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, ..default() });
    let textured: Vec<Handle<StandardMaterial>> = d.model.textures.iter().map(|t| look(Some(images.add(crate::model_texture(t))))).collect();
    let plain = look(None);
    let mut out = Vec::new();
    for (k, p) in d.model.parts.iter().enumerate() {
        let (Some(pos), Some(col)) = (d.positions.get(k), d.colours.get(k)) else { continue };
        let n = pos.len();
        let indices: Vec<u32> = p.indices.chunks_exact(3).filter(|t| t.iter().all(|&i| (i as usize) < n)).flatten().copied().collect();
        if indices.is_empty() {
            continue;
        }
        let colours: Vec<[f32; 4]> = (0..n).map(|i| col.get(i).map_or([1.0; 4], |c| [c[0].clamp(0.0, 1.0).powf(2.2), c[1].clamp(0.0, 1.0).powf(2.2), c[2].clamp(0.0, 1.0).powf(2.2), c[3].clamp(0.0, 1.0)])).collect();
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, if p.uvs.len() == n { p.uvs.clone() } else { vec![[0.0; 2]; n] });
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        mesh.insert_indices(Indices::U32(indices));
        let material = p.texture.and_then(|t| textured.get(t)).unwrap_or(&plain).clone();
        out.push((meshes.add(mesh), material));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, thing: Thing) -> Entry {
        Entry { name: name.to_string(), detail: String::new(), thing, group: None, file: None, plant: None, effect: None, ground: None, sound: None, world: None }
    }

    #[test]
    fn models_list_this_world_first_and_the_rest_by_name() {
        let mut w = AddWindow { here: 909, folder: 8, ..Default::default() };
        w.lists[1] = vec![
            entry("b", Thing::Model { pack: 12, object: 3 }),
            entry("a", Thing::Model { pack: 909, object: 7 }),
            entry("c", Thing::Model { pack: 12, object: 1 }),
            entry("d", Thing::Model { pack: 909, object: 2 }),
        ];
        w.refilter();
        assert_eq!(w.view, [3, 1, 2, 0]);
        // This world's folder has only its own.
        w.set_folder(7);
        assert_eq!(w.view, [3, 1]);
        w.lists[2] = vec![entry("Zeta", Thing::Item { id: 1 }), entry("alpha", Thing::Item { id: 2 })];
        w.set_folder(9);
        assert_eq!(w.view, [1, 0]);
        w.filter = "zet".into();
        w.refilter();
        assert_eq!(w.view, [0]);
        assert_eq!(w.picked().map(|e| e.thing), Some(Thing::Item { id: 1 }));
    }

    #[test]
    fn the_search_also_matches_the_detail_and_the_groups_have_folders() {
        let mut w = AddWindow { folder: 2, ..Default::default() };
        w.lists[0] = vec![
            Entry { name: "Whinny".into(), detail: "Enemy, region 910".into(), thing: Thing::Character { region: 910, ordinal: 0 }, group: Some(Group::Enemy), file: None, plant: None, effect: None, ground: None, sound: None, world: None },
            Entry { name: "Lucy".into(), detail: "NPC, region 914".into(), thing: Thing::Character { region: 914, ordinal: 3 }, group: Some(Group::Npc), file: None, plant: None, effect: None, ground: None, sound: None, world: None },
        ];
        w.filter = "910".into();
        w.refilter();
        assert_eq!(w.view, [0]);
        w.filter.clear();
        w.set_folder(4);
        assert_eq!(w.view, [1]);
        assert_eq!(w.name_of(&Thing::Character { region: 914, ordinal: 3 }), Some("Lucy"));
    }

    #[test]
    fn named_things_show_their_names_and_the_search_finds_them() {
        // Part 71: made-up names for a model, a scenery kit piece, a character and an effect.
        let mut w = AddWindow { here: 909, folder: 8, ..Default::default() };
        w.names = neopets_sim::names::read("neo-rs names 1\nmodel 909 3 \"stone well\" tags well, village\nscenery 909 0 77 2 \"farm fence\" tags wood\ncharacter 910 0 \"Whinny the bold\"\neffect 12 \"camp fire\" tags smoke\n").0;
        w.lists[1] = vec![entry("Farm, object 3", Thing::Model { pack: 909, object: 3 }), entry("Farm, object 4", Thing::Model { pack: 909, object: 4 })];
        w.refilter();
        assert_eq!(w.view, [0, 1]);
        // By the name's words, by a tag; not by words no name or tile has.
        for (word, view) in [("stone well", vec![0]), ("village", vec![0]), ("WELLS", vec![0]), ("object 4", vec![1]), ("dragon", vec![])] {
            w.filter = word.into();
            w.refilter();
            assert_eq!(w.view, view, "{word}");
        }
        // A tile shows the name over its own first words; one with no name as before.
        let (well, other) = (w.lists[1][0].clone(), w.lists[1][1].clone());
        assert_eq!(tile_text(&well, w.named(&well)), "stone well\nObject 3");
        assert_eq!(tile_text(&other, w.named(&other)), "Object 4\nFarm");
        // A name longer than a tile's line takes both of its lines.
        let long = neopets_sim::names::Named { name: "the old stone well".into(), tags: vec![] };
        assert_eq!(tile_text(&other, Some(&long)), "the old stone well");
        // The keys of the tiles: a kit piece's scenery, an effect's, a plant's, a ground texture's; none for an item,
        // a sound or a prefab.
        let fx = Entry { effect: Some((12, 1)), ..entry("Effect 12", Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None }) };
        assert_eq!(entry_key(&fx).map(|k| k.to_string()).as_deref(), Some("effect 12"));
        assert_eq!(tile_text(&fx, w.named(&fx)), "camp fire\nEffect 12");
        let plant = Entry { plant: Some((909, 4)), ..entry("Farm: bushes", Thing::SceneryNear { pack: 909, at: [0.0; 2], radius: 0.0, walls: None }) };
        assert_eq!(entry_key(&plant).map(|k| k.to_string()).as_deref(), Some("foliage 909 4"));
        let ground = Entry { ground: Some((909, 5, 8.0)), ..entry("Farm: texture 5", Thing::SceneryNear { pack: 909, at: [0.0; 2], radius: 0.0, walls: None }) };
        assert_eq!(entry_key(&ground).map(|k| k.to_string()).as_deref(), Some("texture 909 5"));
        let kit = entry("Farm: wall 1", Thing::Scenery { pack: 909, tree: 0, leaf: 77, piece: 2 });
        assert_eq!(w.named(&kit).map(|n| n.name.as_str()), Some("farm fence"));
        assert_eq!(entry_key(&entry("Apple", Thing::Item { id: 3 })), None);
        assert_eq!(entry_key(&Entry { sound: Some((347, 1)), ..entry("Sound 1", Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None }) }), None);
        // The Hierarchy and the Inspector take the user's names.
        w.lists[0] = vec![entry("Whinny", Thing::Character { region: 910, ordinal: 0 })];
        assert_eq!(w.name_of(&Thing::Character { region: 910, ordinal: 0 }), Some("Whinny the bold"));
        assert_eq!(w.thing_name(&Thing::Model { pack: 909, object: 3 }), "stone well (Farm, object 3)");
        assert_eq!(w.thing_name(&Thing::Model { pack: 909, object: 4 }), "Farm, object 4");
        // What the naming box starts with.
        assert_eq!(w.naming_text(&neopets_sim::names::Key::new("model", &[909, 3]).unwrap()), "stone well tags well, village");
        assert_eq!(w.naming_text(&neopets_sim::names::Key::new("character", &[910, 0]).unwrap()), "Whinny the bold");
    }

    #[test]
    fn favourites_are_kept_in_the_settings_file_and_listed_in_their_folder() {
        let favs = vec![Thing::Model { pack: 909, object: 4 }, Thing::Character { region: 910, ordinal: 3 }, Thing::Item { id: 98 }];
        // A new file has a heading; another setting's line is kept, and the old favourites replaced.
        let text = favourites_text("", &favs);
        assert!(text.starts_with('#'));
        assert!(text.contains("favourite model 909 4\nfavourite character 910 3\nfavourite item 98\n"), "{text}");
        assert_eq!(parse_favourites(&text), favs);
        let again = favourites_text("other 1\nfavourite item 5\n", &favs[..1]);
        assert_eq!(again, "other 1\nfavourite model 909 4\n");
        // Unknown or broken lines are left out, and each favourite is kept once.
        assert_eq!(parse_favourites("favourite model 1\nfavourite boat 2 3\nfavourite item 7\nfavourite item 7\nfavourite item 7 8\n"), vec![Thing::Item { id: 7 }]);
        // The Favourites folder lists them by the names the other folders give them, by their numbers until then.
        let mut w = AddWindow { favourites: favs.clone(), ..Default::default() };
        w.lists[0] = vec![Entry { name: "Lucy".into(), detail: "NPC, region 910".into(), thing: favs[1].clone(), group: Some(Group::Npc), file: None, plant: None, effect: None, ground: None, sound: None, world: None }];
        w.lists[3] = w.favourite_entries();
        w.set_folder(FAVOURITES);
        let names: Vec<&str> = w.view.iter().map(|&i| w.lists[3][i].name.as_str()).collect();
        assert_eq!(names.len(), 3);
        assert!(names.contains(&"Lucy") && names.contains(&"World 909, object 4") && names.contains(&"Item 98"), "{names:?}");
        assert!(w.is_favourite(&favs[2]) && !w.is_favourite(&Thing::Item { id: 99 }));
        assert_eq!(folder_list(FAVOURITES), 3);
        assert_eq!(FOLDERS[FIRST].0, "This world");
    }

    #[test]
    fn a_scenery_piece_can_be_a_favourite() {
        // Report 405: a piece of a world's scenery and a copy of what stands round a point are kept as favourites too,
        // with the others, each once; a broken line is left out.
        let favs = vec![Thing::Scenery { pack: 1023, tree: 0, leaf: 3274560, piece: 2 }, Thing::SceneryNear { pack: 909, at: [12.5, -3.0], radius: 4.0, walls: None }, Thing::Item { id: 7 }];
        let text = favourites_text("", &favs);
        assert!(text.contains("favourite scenery 1023 0 3274560 2\nfavourite near 909 12.5 -3 4\nfavourite item 7\n"), "{text}");
        assert_eq!(parse_favourites(&text), favs);
        assert_eq!(parse_favourites("favourite scenery 1023 0 3274560\nfavourite near 909 x 1 2\nfavourite near 909 NaN 1 2\n"), Vec::<Thing>::new());
        // Named by the Kits folder's entry when it is a kit piece, else by its world.
        let mut w = AddWindow { favourites: favs.clone(), ..Default::default() };
        w.world_names = vec![(1023, "Meridell Village".into())];
        assert_eq!(w.thing_name(&favs[0]), "Meridell Village, scenery 0.3274560.2");
        assert_eq!(w.thing_name(&favs[1]), "World 909, scenery near 12 -3");
        w.lists[KIT_LIST] = vec![Entry { name: "Meridell Village: rock 1".into(), detail: String::new(), thing: favs[0].clone(), group: None, file: None, plant: None, effect: None, ground: None, sound: None, world: None }];
        assert_eq!(w.thing_name(&favs[0]), "Meridell Village: rock 1");
        assert_eq!(w.world_said(1023), "Meridell Village (world 1023)");
        assert_eq!(w.world_said(909), "World 909");
    }

    #[test]
    fn the_tiles_scroll_by_rows() {
        let mut w = AddWindow { cols: 4, rows: 2, ..Default::default() };
        w.view = (0..10).collect();
        // 10 tiles in rows of 4 make 3 rows; 2 fit.
        assert_eq!(w.max_top(), 1);
        w.at = Some(9);
        w.keep_in_view();
        assert_eq!(w.top, 1);
        w.step(-8);
        assert_eq!((w.at, w.top), (Some(1), 0));
    }

    const NONE: Thing = Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0, walls: None };

    #[test]
    fn a_search_looks_in_every_folder_and_the_filters_keep_solid_things_and_a_world() {
        let mut w = AddWindow { here: 909, folder: FIRST, ..Default::default() };
        w.lists[0] = vec![
            Entry { group: Some(Group::Npc), ..entry("Lucy", Thing::Character { region: 914, ordinal: 3 }) },
            Entry { group: Some(Group::Enemy), ..entry("Whinny", Thing::Character { region: 910, ordinal: 0 }) },
        ];
        w.lists[1] = vec![entry("Meridell, object 3", Thing::Model { pack: 909, object: 3 }), entry("Meridell, object 4", Thing::Model { pack: 909, object: 4 }), entry("Brightvale, object 1", Thing::Model { pack: 934, object: 1 })];
        w.lists[2] = vec![entry("Lucky coin", Thing::Item { id: 135 })];
        w.lists[6] = vec![Entry { plant: Some((934, 4)), ..entry("Brightvale: pine", NONE) }];
        w.lists[9] = vec![Entry { sound: Some((405, 0)), ..entry("Lullaby", NONE) }];
        w.solid_models.insert((909, 4));
        w.world_names = vec![(909, "Meridell".into()), (934, "Brightvale".into())];
        w.world_folk.insert(934, vec!["Lucy".into()]);
        let names = |w: &AddWindow| w.view.iter().map(|&i| w.list()[i].name.clone()).collect::<Vec<_>>();
        // The folder open (this world's models) holds no "lu".
        w.filter = "lu".into();
        w.refilter();
        assert!(w.view.is_empty());
        // Every folder: the characters', the items' and the sounds' (the tree's order), each knowing its folder.
        w.everywhere = true;
        w.refilter();
        assert_eq!(names(&w), ["Lucy", "Lucky coin", "Lullaby"]);
        assert_eq!(w.found_in, [2, 9, SOUNDS]);
        assert_eq!(w.filters_said(), " (in every folder)");
        // Solid: only the model with solid parts, wherever it is.
        w.filter.clear();
        w.solid = true;
        w.refilter();
        assert_eq!(names(&w), ["Meridell, object 4"]);
        // A world: its models, its plants and its own characters (Lucy is one its region places).
        w.solid = false;
        w.set_world(Some(934));
        assert_eq!(names(&w), ["Lucy", "Brightvale, object 1", "Brightvale: pine"]);
        // With All folders off the filters keep to the folder open; no words and no filter is the folder itself.
        w.everywhere = false;
        w.set_folder(8);
        assert_eq!(names(&w), ["Brightvale, object 1"]);
        assert_eq!(w.filters_said(), " (from Brightvale)");
        w.everywhere = true;
        w.set_world(None);
        assert!(!w.searching && w.view.len() == 3);
        // The World list: any world, then the worlds by name.
        assert_eq!(w.world_choices(), [(None, "Any world".to_string()), (Some(934), "Brightvale (934)".to_string()), (Some(909), "Meridell (909)".to_string())]);
    }

    #[test]
    fn the_kits_folders_show_each_kind_and_a_world_keeps_its_kit() {
        use neopets_sim::kit::KitKind;
        let mut w = AddWindow { here: 934, folder: FIRST, ..Default::default() };
        let piece = |pack, leaf| Thing::Scenery { pack, tree: 0, leaf, piece: 0 };
        w.lists[KIT_LIST] = vec![entry("Meridell: wall 1", piece(909, 1)), entry("Meridell: floor 1", piece(909, 2)), entry("Brightvale: wall 1", piece(934, 3)), entry("Brightvale: roof 1", Thing::Model { pack: 934, object: 7 })];
        for (e, kind) in w.lists[KIT_LIST].clone().iter().zip([KitKind::Wall, KitKind::Floor, KitKind::Wall, KitKind::Roof]) {
            let pack = match e.thing {
                Thing::Scenery { pack, .. } | Thing::Model { pack, .. } => pack,
                _ => 0,
            };
            w.kit_kinds.insert(crate::added_view::Look::of(&e.thing).unwrap(), (kind, pack));
        }
        let names = |w: &AddWindow| w.view.iter().map(|&i| w.list()[i].name.clone()).collect::<Vec<_>>();
        // Every kit, this world's first.
        assert!(w.open_folder("Kits"));
        assert_eq!(names(&w), ["Brightvale: wall 1", "Brightvale: roof 1", "Meridell: wall 1", "Meridell: floor 1"]);
        // A kind's folder.
        assert!(w.open_folder("walls"));
        assert_eq!(names(&w), ["Brightvale: wall 1", "Meridell: wall 1"]);
        // The World filter keeps one world's kit.
        w.set_world(Some(909));
        assert_eq!(names(&w), ["Meridell: wall 1"]);
        w.set_world(None);
        assert!(w.open_folder("Stairs"));
        assert!(w.view.is_empty());
        // The scripts' report, by world.
        assert_eq!(w.kit_report().0, ["kit 909 Meridell: 1 wall, 1 floor", "kit 934 Brightvale: 1 wall, 1 roof"]);
        // A kit piece of scenery is stamped, has a picture, and the Hierarchy names it as the folder does.
        assert!(stampable(&w.lists[KIT_LIST][0]));
        assert_eq!(pic_of(&w.lists[KIT_LIST][0], 1), Some(crate::asset_pics::PicKey::Scenery(909, 0, 1, 0)));
        assert_eq!(w.name_of(&piece(909, 2)), Some("Meridell: floor 1"));
    }

    #[test]
    fn the_recent_list_is_kept_and_read_back() {
        let recent = vec![
            Used::Thing(Thing::Model { pack: 909, object: 4 }),
            Used::Thing(Thing::Character { region: 910, ordinal: 3 }),
            Used::Thing(Thing::Item { id: 98 }),
            Used::Effect(113),
            Used::Sound(405, 0),
            Used::Plant(934, 4),
            Used::Texture(909, 4, 2.5),
            Used::Prefab("Camp fire".into()),
        ];
        // Another setting's lines are kept (the favourites', the grid's), the old recent ones replaced.
        let text = recent_text("favourite item 5\ngrid_step 1\nrecent item 7\n", &recent);
        assert!(text.starts_with("favourite item 5\ngrid_step 1\nrecent model 909 4\nrecent character 910 3\n"), "{text}");
        assert!(text.ends_with("recent texture 909 4 2.5\nrecent prefab Camp fire\n"), "{text}");
        assert_eq!(parse_recent(&text), recent);
        assert_eq!(parse_favourites(&text), vec![Thing::Item { id: 5 }]);
        assert_eq!(favourites_text(&text, &[]).lines().filter(|l| l.starts_with("recent ")).count(), recent.len());
        // A new file has a heading; broken lines are left out; each is kept once (a texture by its world and group).
        assert!(recent_text("", &recent[..1]).starts_with('#'));
        let odd = "recent model 1\nrecent boat 2\nrecent texture 909 4 0\nrecent item 7\nrecent item 7\nrecent texture 1 2 3\nrecent texture 1 2 4\n";
        assert_eq!(parse_recent(odd), vec![Used::Thing(Thing::Item { id: 7 }), Used::Texture(1, 2, 3.0)]);
        // Placing puts a thing first, once; at most RECENT_MAX are kept; a world file isn't kept.
        let mut w = AddWindow::default();
        w.lists[2] = vec![entry("Coin", Thing::Item { id: 135 })];
        for id in 0..30 {
            assert!(w.push_recent(&entry("x", Thing::Item { id })));
        }
        assert_eq!((w.recent.len(), &w.recent[0]), (RECENT_MAX, &Used::Thing(Thing::Item { id: 29 })));
        w.push_recent(&entry("Coin", Thing::Item { id: 135 }));
        w.push_recent(&entry("x", Thing::Item { id: 20 }));
        assert_eq!(w.recent[..2], [Used::Thing(Thing::Item { id: 20 }), Used::Thing(Thing::Item { id: 135 })]);
        assert_eq!(w.recent.len(), RECENT_MAX);
        assert!(!w.push_recent(&Entry { file: Some("a.world".into()), ..entry("a", Thing::Item { id: 1 }) }));
        // The Recent folder lists them as their folders name them (by their numbers until then), the latest first.
        w.set_folder(RECENT);
        assert_eq!((w.list()[w.view[0]].name.as_str(), w.list()[w.view[1]].name.as_str()), ("Item 20", "Coin"));
        assert_eq!((FOLDERS[RECENT].0, folder_list(RECENT), FOLDERS[PREFABS].0, FOLDERS[WORLD_FILES].0), ("Recent", 10, "Prefabs", "World files"));
    }

    #[test]
    fn the_worlds_folders_follow_the_kits() {
        // Part 64: the kits end at Rocks; the Worlds folders after them have lists of their own, the saved versions as
        // they were kept (the newest first), and a world tile has a letter's picture.
        assert_eq!((FOLDERS[KITS].0, FOLDERS[KITS_END].0), ("Kits", "Rocks"));
        assert_eq!(folder_list(KITS_END), KIT_LIST);
        assert_eq!(
            [WORLDS, YOUR_WORLDS, GAME_WORLDS, VERSIONS].map(|f| (FOLDERS[f].0, folder_list(f))),
            [("Worlds", 12), ("Your worlds", 12), ("Game worlds", 13), ("Saved versions", 14)]
        );
        let mut w = AddWindow::default();
        w.lists[14] = ["Saved just now", "As found 2 days ago", "Saved 3 hours ago"].map(|n| world_entry(n.into(), String::new(), WorldTile::Version(format!("{n}.txt").into()))).to_vec();
        w.folder = VERSIONS;
        w.refilter();
        assert_eq!(w.view, vec![0, 1, 2]);
        assert!(pic_of(&w.lists[14][0], 909).is_none());
        assert!(!stampable(&w.lists[14][0]));
    }

    #[test]
    fn stamp_and_the_ghost_take_what_is_put_at_a_spot() {
        use crate::asset_pics::PicKey;
        let model = entry("m", Thing::Model { pack: 909, object: 4 });
        assert!(stampable(&model));
        assert_eq!(ghost_look(&model, 1), Some(GhostLook::Model(PicKey::Model(909, 4))));
        assert_eq!(ghost_look(&entry("i", Thing::Item { id: 98 }), 934), Some(GhostLook::Model(PicKey::Item(98, 934))));
        // An effect, a sound and a prefab are put at a spot: a ring shows it.
        for e in [Entry { effect: Some((113, 2)), ..entry("e", NONE) }, Entry { sound: Some((405, 0)), ..entry("s", NONE) }, Entry { file: Some("p.txt".into()), ..model.clone() }] {
            assert!(stampable(&e));
            assert_eq!(ghost_look(&e, 1), Some(GhostLook::Ring));
        }
        // A plant and a ground texture go to their brushes, a world file becomes a world: none is stamped.
        for e in [Entry { plant: Some((934, 4)), ..entry("p", NONE) }, Entry { ground: Some((909, 4, 2.0)), ..entry("g", NONE) }, Entry { file: Some("w.world".into()), ..model.clone() }] {
            assert!(!stampable(&e));
            assert_eq!(ghost_look(&e, 1), None);
        }
    }
}
