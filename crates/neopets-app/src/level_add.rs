//! The level editor's Project panel (docs/LEVEL-EDITOR.md, part 3, laid out as Unity's Project window), a tool of
//! this build and not part of the game: folders of what can be put in a level from the disc (the characters the
//! developer menu's spawner lists, the placed objects of every world as models, and the item pickups), read from the
//! disc when the editor first opens (nothing is stored), shown as tiles with a picture of each (`asset_pics`); a tile
//! double-clicked is added ahead of the camera, and one dragged into the scene where it is let go
//! (`level_editor::add_thing`). A tile's star (or a right click) puts it in the Favourites folder, kept in the
//! editor's own settings file (`SETTINGS_FILE`) for the next run (user's report 372). The Sounds folder (part 41)
//! lists every sound of the game's sound banks: a double-click plays one, a right click names it (the user's own names,
//! kept beside the levels: `level_editor::sound_names_path`), and one dragged into the scene is a point's looping sound.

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
const FOLDERS: [(&str, usize); 16] = [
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
    ("Prefabs", 1),
    ("World files", 1),
];
const FAVOURITES: usize = 0;
const ASSETS: usize = 1;
/// The user's own files (part 33): the prefabs saved, and the world files exported or to bring in.
const PREFABS: usize = 14;
const WORLD_FILES: usize = 15;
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
const TILE_H: f32 = 94.0;
/// A tile's picture box.
const ICON: f32 = crate::asset_pics::PIC as f32;
/// The tiles made (more than a wide window shows).
const TILES: usize = 48;
/// The level editor's own settings (its favourites), kept between runs; this build's own file.
pub(crate) const SETTINGS_FILE: &str = "private/level-editor.txt";

/// The list a folder shows: the characters, the models, the items or the favourites.
fn folder_list(f: usize) -> usize {
    match f {
        FAVOURITES => 3,
        1..=5 => 0,
        6..=8 => 1,
        PREFABS => 4,
        WORLD_FILES => 5,
        PLANTS => 6,
        EFFECTS => 7,
        GROUND_TEXTURES => 8,
        SOUNDS => 9,
        _ => 2,
    }
}

/// A prefab or world file listed (part 33): its name, what it holds, and the picture its first added thing gives
/// (a prefab's; else a letter's).
fn file_entry(file: &std::path::Path) -> Option<Entry> {
    let name = file.file_stem()?.to_string_lossy().into_owned();
    let text = std::fs::read_to_string(file).ok()?;
    let none = Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0 };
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
    Some(Entry { name, detail, thing, group: None, file: Some(file.to_path_buf()), plant: None, effect: None, ground: None, sound: None })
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

/// A favourite as its settings line (`favourite model P O`, `favourite character R O`, `favourite item I`).
fn favourite_line(t: &Thing) -> Option<String> {
    match *t {
        Thing::Model { pack, object } => Some(format!("favourite model {pack} {object}")),
        Thing::Character { region, ordinal } => Some(format!("favourite character {region} {ordinal}")),
        Thing::Item { id } => Some(format!("favourite item {id}")),
        Thing::Scenery { .. } | Thing::SceneryNear { .. } => None,
    }
}

/// The favourites a settings file names, in its order, each once; other lines are not theirs.
pub(crate) fn parse_favourites(text: &str) -> Vec<Thing> {
    let mut out: Vec<Thing> = Vec::new();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let num = |k: usize| w.get(k).and_then(|x| x.parse::<u32>().ok());
        let thing = match (w.first().copied(), w.get(1).copied(), num(2), num(3), w.len()) {
            (Some("favourite"), Some("model"), Some(pack), Some(object), 4) => Thing::Model { pack, object },
            (Some("favourite"), Some("character"), Some(region), Some(ordinal), 4) => Thing::Character { region, ordinal },
            (Some("favourite"), Some("item"), Some(id), None, 3) => Thing::Item { id },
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
}

/// A tile's picture: its thing's, or a plant's model in its world.
fn pic_of(e: &Entry, here: u32) -> Option<crate::asset_pics::PicKey> {
    if e.sound.is_some() {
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
    pub(crate) objects: Vec<(u32, Option<[f32; 3]>)>,
    /// Its music record's key (the user's worlds can take a world's music).
    pub(crate) music: Option<i32>,
    /// Its chests: the script groups of kind 1 (SPEC-0048 Lock chests) whose first object has a model.
    pub(crate) chests: Vec<u32>,
    /// Its element-sealed chests: the script groups of kind 2 (SPEC-0048 Element gate) whose first object has a model,
    /// each with its seal's element class (the Mote kind that opens it; 0 for any).
    pub(crate) sealed: Vec<(u32, u8)>,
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
    Some(WorldObjects { pack, area, objects, music, chests, sealed, folk, breakables, lines, solid, haze, lights, ambience, water, plants, effects, grounds, clips })
}

#[derive(Resource)]
pub struct AddWindow {
    folder: usize,
    filter: String,
    /// Each list (characters, models, items, favourites), and whether it is still being read from the disc.
    lists: [Vec<Entry>; 10],
    reading: [bool; 10],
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
}

impl Default for AddWindow {
    fn default() -> Self {
        Self {
            folder: FIRST,
            filter: String::new(),
            lists: Default::default(),
            reading: [false; 10],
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
            breakables: Vec::new(),
            break_looks: Default::default(),
            lines: Default::default(),
            movies: Vec::new(),
            movie_names: None,
            files_read: false,
            sound_banks: None,
            naming: None,
        }
    }
}

impl AddWindow {
    fn list(&self) -> &[Entry] {
        &self.lists[folder_list(self.folder)]
    }

    fn refilter(&mut self) {
        let word = self.filter.trim().to_lowercase();
        let (f, here) = (self.folder, self.here);
        let list = &self.lists[folder_list(f)];
        self.view = (0..list.len()).filter(|&i| in_folder(f, &list[i], here) && (list[i].name.to_lowercase().contains(&word) || list[i].detail.to_lowercase().contains(&word))).collect();
        // Models by world (this one first) and number; the rest by name.
        // The effects: those the disc's worlds place first, then by id.
        // The sounds: the user's named ones first, then by bank and cue.
        self.view.sort_by_cached_key(|&i| match (&list[i].file, &list[i].thing, list[i].effect) {
            _ if list[i].sound.is_some() => list[i].sound.map_or((false, 0, 0, String::new()), |(b, c)| (list[i].name == format!("Sound {c}"), b, c, String::new())),
            (_, _, Some((id, n))) => (n == 0, 0, id as u32, String::new()),
            (None, &Thing::Model { pack, object }, _) => (pack != here, pack, object, String::new()),
            _ => (false, 0, 0, list[i].name.to_lowercase()),
        });
        self.at = self.at.filter(|&a| a < self.view.len());
        self.top = self.top.min(self.max_top());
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

    /// The prefabs and world files listed again from their folders.
    fn read_files(&mut self) {
        self.lists[4] = files_in(&crate::level_editor::prefab_folder(), "txt").iter().filter_map(|f| file_entry(f)).collect();
        self.lists[5] = files_in(&crate::level_editor::world_folder(), "world").iter().filter_map(|f| file_entry(f)).collect();
    }

    /// The Project panel's folder named `name` (any case) shown, as a click on it (the level scripts' `project NAME`).
    /// Returns whether there is one.
    pub(crate) fn open_folder(&mut self, name: &str) -> bool {
        let Some(f) = FOLDERS.iter().position(|(n, _)| n.eq_ignore_ascii_case(name)) else { return false };
        self.set_folder(f);
        true
    }

    fn set_folder(&mut self, f: usize) {
        if matches!(f, PREFABS | WORLD_FILES) {
            self.read_files();
        }
        self.folder = f.min(FOLDERS.len() - 1);
        self.at = None;
        self.top = 0;
        self.refilter();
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
        self.favourites
            .iter()
            .map(|t| {
                let list = match t {
                    Thing::Character { .. } => &self.lists[0],
                    Thing::Item { .. } => &self.lists[2],
                    _ => &self.lists[1],
                };
                list.iter().find(|e| e.thing == *t).cloned().unwrap_or_else(|| {
                    let (name, detail) = match *t {
                        Thing::Model { pack, object } => (format!("World {pack}, object {object}"), format!("world {pack}")),
                        Thing::Character { region, ordinal } => (format!("A character of region {region}"), format!("record {ordinal}")),
                        Thing::Item { id } => (format!("Item {id}"), format!("item {id}")),
                        Thing::Scenery { pack, .. } | Thing::SceneryNear { pack, .. } => (format!("Scenery of world {pack}"), String::new()),
                    };
                    Entry { name, detail, thing: t.clone(), group: None, file: None, plant: None, effect: None, ground: None, sound: None }
                })
            })
            .collect()
    }

    /// A thing put in the Favourites folder, or taken out of it, and the settings file written.
    fn toggle_favourite(&mut self, t: &Thing) {
        let name = self.name_of(t).map_or_else(|| "It".to_string(), str::to_string);
        if let Some(k) = self.favourites.iter().position(|f| f == t) {
            self.favourites.remove(k);
            self.note = format!("{name} taken out of Favourites");
        } else if favourite_line(t).is_some() {
            self.favourites.push(t.clone());
            self.note = format!("{name} put in Favourites (the star on its tile, or a right click, takes it out)");
        }
        self.lists[3] = self.favourite_entries();
        if self.folder == FAVOURITES {
            self.refilter();
        }
        let old = std::fs::read_to_string(SETTINGS_FILE).unwrap_or_default();
        let text = favourites_text(&old, &self.favourites);
        if let Err(e) = std::fs::create_dir_all("private").and_then(|_| std::fs::write(SETTINGS_FILE, text)) {
            self.note = format!("Couldn't save the favourites to {SETTINGS_FILE}: {e}");
        }
    }

    /// The first enemy the characters list has (what a new enemy spawner brings), as (region, record).
    pub(crate) fn first_enemy(&self) -> Option<(u32, u32)> {
        self.lists[0].iter().find(|e| e.group == Some(Group::Enemy)).and_then(|e| match e.thing {
            Thing::Character { region, ordinal } => Some((region, ordinal)),
            _ => None,
        })
    }

    /// The name the Project gives a thing (the Hierarchy's names for the things added).
    pub(crate) fn name_of(&self, t: &Thing) -> Option<&str> {
        let list = match t {
            Thing::Character { .. } => &self.lists[0],
            Thing::Model { .. } => &self.lists[1],
            Thing::Item { .. } => &self.lists[2],
            Thing::Scenery { .. } | Thing::SceneryNear { .. } => return None,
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
        self.favourites = parse_favourites(&std::fs::read_to_string(SETTINGS_FILE).unwrap_or_default());
        self.lists[2] = (0..1024u16)
            .filter_map(|id| {
                let name = play.debug_item_name(id)?;
                let name = name.trim();
                (!name.is_empty()).then(|| Entry { name: name.to_string(), detail: format!("item {id}"), thing: Thing::Item { id: id as u32 }, group: None, file: None, plant: None, effect: None, ground: None, sound: None })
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
                    thing: Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0 },
                    group: None,
                    file: None,
                    plant: None,
                    effect: Some((d.id, 0)),
                    ground: None,
                    sound: None,
                }
            })
            .collect();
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
                self.reading = [true, true, false, false, false, false, true, false, true, true];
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
        let mut grew = [false; 10];
        // The sound banks (part 41): a tile for each sound, named for now by its cue (`name_sounds` gives the user's).
        if let Some(found) = self.sound_banks.as_ref().and_then(|f| f.lock().ok()) {
            loop {
                match found.try_recv() {
                    Ok((b, n)) => {
                        let family = neopets_sim::level_edit::bank_family(b);
                        self.lists[9].extend((0..n as u32).map(|c| Entry {
                            name: format!("Sound {c}"),
                            detail: format!("bank {b} sound {c}, {family}"),
                            thing: Thing::SceneryNear { pack: 0, at: [0.0; 2], radius: 0.0 },
                            group: None,
                            file: None,
                            plant: None,
                            effect: None,
                            ground: None,
                            sound: Some((b, c)),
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
                        }));
                        grew[1] = true;
                        self.lists[6].extend(w.plants.iter().map(|&(key, n)| Entry {
                            name: format!("{area}: {}", neopets_sim::foliage::key_name(key)),
                            detail: format!("world {}, key {key}, {n} plants there", w.pack),
                            thing: Thing::SceneryNear { pack: w.pack, at: [0.0; 2], radius: 0.0 },
                            group: None,
                            file: None,
                            plant: Some((w.pack, key)),
                            effect: None,
                            ground: None,
                            sound: None,
                        }));
                        grew[6] |= !w.plants.is_empty();
                        // Its ground's textures (part 40).
                        self.lists[8].extend(w.grounds.iter().map(|g| Entry {
                            name: format!("{area}: texture {}", g.group),
                            detail: format!("world {}, {}x{}, about {:.0} square units of ground, one copy every {:.1} units", w.pack, g.width, g.height, g.area, g.repeat),
                            thing: Thing::SceneryNear { pack: w.pack, at: [0.0; 2], radius: 0.0 },
                            group: None,
                            file: None,
                            plant: None,
                            effect: None,
                            ground: Some((w.pack, g.group, g.repeat)),
                            sound: None,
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
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.reading[1] = false;
                        self.reading[6] = false;
                        self.reading[8] = false;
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
        if grew[folder_list(self.folder)] {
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
#[derive(Component)]
pub struct AddDrag;
#[derive(Component)]
pub struct AddDragText;

/// A tile's words: a model's number first (its world's name after it), so the end that tells them apart isn't cut.
fn tile_text(e: &Entry) -> String {
    // A sound (part 41): its name (the user's, or its cue) and its bank.
    if let Some((b, c)) = e.sound {
        return if e.name == format!("Sound {c}") { format!("Sound {c}\nbank {b}") } else { format!("{}\n{b}: {c}", e.name) };
    }
    match (&e.thing, e.name.rsplit_once(", object ")) {
        (Thing::Model { object, .. }, Some((area, _))) => format!("Object {object}\n{area}"),
        _ => e.name.clone(),
    }
}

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

/// An entry's icon colour and letter: a prefab green "P", a world file purple "W", the rest as `look`.
fn entry_look(e: &Entry) -> (Color, &'static str) {
    if e.sound.is_some() {
        return (Color::srgb(0.30, 0.72, 0.72), "S");
    }
    match &e.file {
        Some(f) if is_world_file(f) => (Color::srgb(0.62, 0.45, 0.85), "W"),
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
                right: px(ui::INSP_W),
                bottom: px(ui::STATUS_H),
                height: px(ui::PROJ_H),
                flex_direction: FlexDirection::Column,
                border: UiRect::top(px(1)),
                ..default()
            },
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
                r.spawn((Text::default(), font(12.0), TextColor(ui::TEXT), TextLayout::no_wrap(), AddPath));
                r.spawn((
                    Node { width: px(240), height: px(18), padding: UiRect::horizontal(px(4)), align_items: AlignItems::Center, overflow: Overflow::clip(), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(2)), ..default() },
                    BackgroundColor(ui::FIELD),
                    BorderColor::all(ui::EDGE),
                    Hit::ProjSearch,
                ))
                .with_children(|f| {
                    f.spawn((Text::default(), font(12.0), TextColor(ui::DIM), TextLayout::no_wrap(), AddSearch));
                });
            });
            p.spawn(Node { flex_grow: 1.0, min_height: px(0), flex_direction: FlexDirection::Row, ..default() }).with_children(|body| {
                // The folders' tree.
                body.spawn((
                    Node { width: px(170), flex_shrink: 0.0, flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(2)), border: UiRect::right(px(1)), overflow: Overflow::clip(), ..default() },
                    BackgroundColor(Color::srgb(0.20, 0.20, 0.20)),
                    BorderColor::all(ui::EDGE),
                ))
                .with_children(|col| {
                    for (k, (name, depth)) in FOLDERS.iter().enumerate() {
                        let mut row = col.spawn((
                            Node { height: px(16), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, padding: UiRect::left(px(4.0 + 12.0 * *depth as f32)), ..default() },
                            BackgroundColor(Color::NONE),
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
                    Node { flex_grow: 1.0, flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, align_content: AlignContent::FlexStart, padding: UiRect::all(px(4)), overflow: Overflow::clip(), ..default() },
                    AddGrid,
                ))
                .with_children(|grid| {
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
        return;
    }
    // A sound (part 41) plays; dropped in the scene, it is a new point's looping sound.
    if let Some((bank, cue)) = e.sound {
        win.note.clear();
        match toward {
            Some(_) => crate::level_editor::new_sound_point(ed, play, camera, toward, bank, cue),
            None => play.preview_sound(bank, cue),
        }
        return;
    }
    // A ground texture (part 40) becomes the picked paint's, or the texture brush's (and the brush goes on).
    if let Some((world, group, repeat)) = e.ground {
        win.note.clear();
        crate::level_editor::texture_pick(ed, play, world, group, repeat, &e.name);
        return;
    }
    // A plant (part 36) becomes the plant brush's, and the brush goes on.
    if let Some((world, key)) = e.plant {
        win.note.clear();
        crate::level_editor::plant_pick(ed, world, key, &e.name);
        return;
    }
    // A prefab is put in where it is dropped (or ahead of the camera); a world file, double-clicked, becomes a world.
    if let Some(f) = &e.file {
        win.note.clear();
        if !is_world_file(f) {
            crate::level_editor::prefab_drop(ed, play, camera, toward, f);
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
    crate::level_editor::add_thing(ed, play, camera, toward, e.thing, size, bounds, &e.name);
    win.note.clear();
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
    if (renamed || win.lists[9].len() != sounds) && win.name_sounds(&ed.sound_names) && win.folder == SOUNDS {
        win.refilter();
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
                    info!("add window: {} | {}", e.name, e.detail);
                }
            }
            Some("choose") => {
                if let Some(e) = win.picked() {
                    choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, None, e);
                }
            }
            // Part 41: `add name WORDS` starts naming the picked sound with WORDS typed (as a right click and typing
            // do), `add enter` keeps the name (as Enter does).
            Some("name") => {
                if let Some((b, c)) = win.picked().and_then(|e| e.sound) {
                    win.naming = Some((b, c, words[2..].join(" ")));
                    ed.search = Some(Search::Project);
                }
            }
            Some("enter") => {
                if let Some((b, c, name)) = win.naming.take() {
                    win.note = crate::level_editor::name_sound(&mut ed, b, c, &name);
                    ed.search = None;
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
                choose(win, &mut ed, play, archive.as_deref_mut(), &mut models, &cam_t, None, Entry { name, detail: String::new(), thing, group: None, file: None, plant: None, effect: None, ground: None, sound: None });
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
    }
    // A sound's name being typed (part 41): letters, digits and spaces (Shift for capitals), Enter keeps it (an
    // empty one takes its name away), Esc leaves it as it was.
    if focused && win.typing && win.naming.is_some() {
        let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        if let Some((_, _, name)) = &mut win.naming {
            for key in keys.get_just_pressed() {
                if let Some(ch) = crate::dev_spawn::typed(*key).filter(|_| name.len() < 60) {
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
            }
        }
        if keys.just_pressed(KeyCode::Escape) {
            win.naming = None;
            ed.search = None;
        }
    } else if focused && win.typing {
        let mut changed = false;
        for key in keys.get_just_pressed() {
            if let Some(c) = crate::dev_spawn::typed(*key) {
                win.filter.push(c);
                changed = true;
            }
        }
        if keys.just_pressed(KeyCode::Backspace) && win.filter.pop().is_some() {
            changed = true;
        }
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
    if lines != 0.0 && eui.over == Some(Pane::Project) {
        win.top = (win.top as i64 - lines.round() as i64).clamp(0, win.max_top() as i64) as usize;
    }
    // A tile's star, or a right click on it, puts it in Favourites or takes it out.
    let starred = match eui.under {
        Some(Hit::Star(k)) if mouse.just_pressed(MouseButton::Left) => Some(k),
        Some(Hit::Tile(k) | Hit::Star(k)) if mouse.just_pressed(MouseButton::Right) => Some(k),
        _ => None,
    };
    // A sound's (part 41) starts naming it instead: the search box takes the name.
    match starred.and_then(|k| win.tile_entry(k).cloned().map(|e| (k, e))) {
        Some((k, Entry { sound: Some((b, c)), .. })) => {
            win.at = Some(win.top * win.cols.max(1) + k);
            win.naming = Some((b, c, ed.sound_names.get(&(b, c)).cloned().unwrap_or_default()));
            ed.search = Some(Search::Project);
        }
        Some((_, e)) if e.file.is_none() && e.ground.is_none() => win.toggle_favourite(&e.thing),
        _ => {}
    }
    if mouse.just_pressed(MouseButton::Left) {
        match eui.under {
            Some(Hit::Folder(k)) => win.set_folder(k),
            Some(Hit::Tile(k)) => {
                let i = win.top * win.cols.max(1) + k;
                if i < win.view.len() {
                    let now = time.elapsed_secs();
                    let double = win.last_click.is_some_and(|(t, j)| j == i && now - t < 0.4);
                    win.at = Some(i);
                    win.note.clear();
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
        if mouse.pressed(MouseButton::Left) {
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
}

/// The Project's words, tiles and colours.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn add_show(
    mut win: ResMut<AddWindow>,
    ed: Res<Editor>,
    eui: Res<ui::EditorUi>,
    grid: Query<&ComputedNode, With<AddGrid>>,
    mut texts: ParamSet<(Query<(&mut Text, &mut TextColor), With<AddSearch>>, Query<&mut Text, With<AddCount>>, Query<&mut Text, With<AddPath>>, Query<(&mut Text, &AddName)>, Query<&mut Text, With<AddDragText>>)>,
    mut hits: Query<(&Hit, &mut BackgroundColor, &mut Node, &mut Visibility), Without<AddIcon>>,
    mut drag: Query<(&mut Node, &mut Visibility), (With<AddDrag>, Without<Hit>)>,
) {
    if !ed.open {
        return;
    }
    if let Ok(n) = grid.single() {
        let s = n.size() * n.inverse_scale_factor();
        win.cols = (((s.x - 8.0) / TILE_W).floor() as usize).max(1);
        win.rows = (((s.y - 8.0) / TILE_H).floor() as usize).max(1);
        win.top = win.top.min(win.max_top());
    }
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
        } else if !win.note.is_empty() {
            win.note.clone()
        } else if let Some(e) = win.at.and_then(|a| win.view.get(a)).map(|&i| &list[i]) {
            match &e.file {
                _ if e.sound.is_some() => format!("{}  ({})  double-click it to hear it; a right click names it; drag it into the scene for a point with it looping", e.name, e.detail),
                Some(f) if is_world_file(f) => format!("{}  ({})  double-click it to bring it in as a new world of yours", e.name, e.detail),
                Some(_) => format!("{}  ({})  double-click or drag it into the scene to put it in", e.name, e.detail),
                None if e.ground.is_some() => format!("{}  ({})  double-click it or drag it into the scene to paint it on your ground with the texture brush (L), or to give it to the picked paint", e.name, e.detail),
                None => format!("{}  ({})  double-click or drag it into the scene to add it; its star or a right click makes it a favourite", e.name, e.detail),
            }
        } else if win.view.is_empty() && win.filter.is_empty() && win.folder == PREFABS {
            "No prefabs yet: pick some of your pieces and press Save as prefab in the Inspector".to_string()
        } else if win.view.is_empty() && win.filter.is_empty() && win.folder == WORLD_FILES {
            format!("No world files yet: Export world in the Inspector's World section writes one ({})", crate::level_editor::world_folder().display())
        } else {
            let reading = if win.reading[folder_list(win.folder)] { "; reading the disc" } else { "" };
            if win.folder == FAVOURITES && win.view.is_empty() && win.filter.is_empty() {
                "No favourites yet: click the star on a tile (or right-click the tile) to keep it here".to_string()
            } else {
                format!("{} here{reading}; click a tile, then double-click it or drag it into the scene", win.view.len())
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
        set(&mut t, path.join(" > "));
    }
    let entry = |k: usize| win.tile_entry(k);
    for (mut t, n) in &mut texts.p3() {
        set(&mut t, entry(n.0).map_or(String::new(), tile_text));
    }
    let dragged = win.press.and_then(|(i, _)| win.view.get(i)).map(|&i| &list[i]);
    for mut t in &mut texts.p4() {
        set(&mut t, dragged.map_or(String::new(), |e| format!("+ {}", e.name)));
    }
    for (h, mut bg, mut node, mut vis) in &mut hits {
        let hover = eui.under == Some(*h);
        let (c, shown) = match *h {
            Hit::Folder(k) => (
                if k == win.folder {
                    ui::SELECTED
                } else if hover {
                    ui::ROW_HOVER
                } else {
                    Color::NONE
                },
                true,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, thing: Thing) -> Entry {
        Entry { name: name.to_string(), detail: String::new(), thing, group: None, file: None, plant: None, effect: None, ground: None, sound: None }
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
            Entry { name: "Whinny".into(), detail: "Enemy, region 910".into(), thing: Thing::Character { region: 910, ordinal: 0 }, group: Some(Group::Enemy), file: None, plant: None, effect: None, ground: None, sound: None },
            Entry { name: "Lucy".into(), detail: "NPC, region 914".into(), thing: Thing::Character { region: 914, ordinal: 3 }, group: Some(Group::Npc), file: None, plant: None, effect: None, ground: None, sound: None },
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
        w.lists[0] = vec![Entry { name: "Lucy".into(), detail: "NPC, region 910".into(), thing: favs[1].clone(), group: Some(Group::Npc), file: None, plant: None, effect: None, ground: None, sound: None }];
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
}
