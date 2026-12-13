//! Dressed like the game (docs/EDITOR-ROADMAP.md part 126; this build's own tool for AIs, not something of the original
//! game): the world's side of `neopets_sim::level_style`.
//!
//! - `--level-style PACK` (the MCP's `world_style`): how a disc world is dressed, measured at run time from the user's
//!   disc: its foliage records (SPEC-0060), its placed objects (type 29), the pieces of its scene that stand about its
//!   ground (as the editor cuts them, `SceneModel::pieces`, with their instanced copies), and its character lights'
//!   point lights (SPEC-0028 section 2), each read where it stands against the world as part 68's queries load it (its
//!   ground, walls and water) and the area's path list (SPEC-0006 tag 0x0A) as its paths. Nothing measured is kept in
//!   the source: the measurement is kept beside the levels (styles/PACK.txt), with the pack's hash, and measured again
//!   when the disc's pack is not the one it was measured from, or when asked (`again`).
//! - `--level-dress WORLD like PACK` (`world_dress`, a script's `dress`): one of the user's worlds dressed in that style:
//!   `level_style::orders` says what goes where, part 83's scatter (`level_layout::scatter`, with part 79's test of
//!   where a thing stands) puts each down, and part 67's operations write them all or none (or part 85 keeps them as a
//!   proposal).
//! - `--level-looks WORLD` (`world_looks`, a script's `looks`, a section of part 78's report): how a world looks: bare
//!   patches, pieces floating over or sunk into the ground, solids inside each other, things in grid rows, and dark
//!   patches where the hero walks; each where it is and with a fix, and marked on part 69's grid picture.

use super::layout::{WorldLay, LAMP_LIFT, TRUNK};
use super::query::{self, Scene, View};
use super::World;
use crate::level_editor::{folder, path, received};
use neopets_sim::level_edit::{self as le, Edits, Piece, Thing};
use neopets_sim::level_layout::{self as ll, Area, Lay, Rect};
use neopets_sim::level_place::V3;
use neopets_sim::level_style::{self as ls, Class, What};
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, HashMap};

type Why = (String, String);

fn why(error: impl Into<String>, fix: impl Into<String>) -> Why {
    (error.into(), fix.into())
}

fn r2(v: f32) -> J {
    let x = ((v as f64) * 100.0).round() / 100.0;
    json!(if x == 0.0 { 0.0 } else { x })
}

fn r3(v: f32) -> J {
    let x = ((v as f64) * 1000.0).round() / 1000.0;
    json!(if x == 0.0 { 0.0 } else { x })
}

fn at(p: V3) -> J {
    json!([r2(p[0]), r2(p[1]), r2(p[2])])
}

fn shown(f: &std::path::Path) -> String {
    f.display().to_string().replace('\\', "/")
}

fn failure((error, fix): Why) -> J {
    json!({"error": error, "fix": fix})
}

/// The first line of a kept style, then the pack and the hash of its bytes.
const STYLE_HEADER: &str = "neo-rs style 5";
/// The open ground's cells when a world is measured, dressed or looked at.
const CELL: f32 = 2.0;
/// A box measured or looked at is cut to this many cells a side at most (the cells grow).
const CELLS_MOST: f32 = 240.0;
/// How far round the level's pieces a dressing or a looks check reaches when no area is given.
const MARGIN: f32 = 8.0;
/// The biggest footprint of a thing that dresses a world (bigger is a building or the ground).
const THING_MOST: f32 = 12.0;
/// A placed model wider than `THING_MOST` and at least this high is a building.
const HOUSE_HIGH: f32 = 2.5;
/// A scene piece is taken as a prop standing about when it is no wider than this and stands on the ground (its bottom
/// within `PROP_LIFT` of it); bigger ones, and ones off the ground, are most likely bits of its buildings (frames,
/// beams, window boxes).
const PROP_MOST: f32 = 3.0;
const PROP_LIFT: f32 = 0.4;
/// A disc world's densities are of its open ground within this of its dressing things (its dressed part, not the
/// empty fields round it).
const DRESSED_NEAR: f32 = 10.0;
/// The most plants a dressing puts in the bare patches it leaves.
const FILL_MOST: usize = 40;
/// Bare: open ground farther than this from every thing (with no style), and at least `BARE_LEAST` of it together.
const BARE_GAP: f32 = 12.0;
const BARE_LEAST: f32 = 200.0;
/// Dark: where the hero walks (within this of a path, a house or a plot), farther than 0.9 of every light's radius.
const WALKED: f32 = 10.0;
const DARK_LEAST: f32 = 150.0;

fn disc() -> Result<(neopets_data::Disc, neopets_data::archive::ArchiveIndex), String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let iso = neopets_data::iso_path(&root, None)?;
    let mut disc = neopets_data::Disc::open(&iso)?;
    disc.verify_neopets()?;
    let index = neopets_data::archive::ArchiveIndex::from_disc(&mut disc)?;
    Ok((disc, index))
}

/// A world's name as the catalogue beside the levels has it (`world PACK NAME`).
fn world_name(pack: u32) -> Option<String> {
    let text = std::fs::read_to_string(folder().join("catalog.txt")).ok()?;
    let prefix = format!("world {pack} ");
    text.lines().find_map(|l| l.strip_prefix(&prefix)).map(|n| n.trim().to_string())
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100_0000_01b3))
}

// --- What a thing stands by, in a loaded world ------------------------------------------------------------------------

/// How far (x, z) is from a polyline, and the way it runs at its nearest point.
fn polyline_near(pts: &[[f32; 2]], x: f32, z: f32) -> Option<(f32, [f32; 2])> {
    let mut best: Option<(f32, [f32; 2])> = None;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dz * dz;
        if l2 < 1e-9 {
            continue;
        }
        let t = (((x - a[0]) * dx + (z - a[1]) * dz) / l2).clamp(0.0, 1.0);
        let d = (a[0] + t * dx - x).hypot(a[1] + t * dz - z);
        if best.is_none_or(|b| d < b.0) {
            let l = l2.sqrt();
            best = Some((d, [dx / l, dz / l]));
        }
    }
    best
}

fn polyline_length(pts: &[[f32; 2]]) -> f32 {
    pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
}

/// Water within `within` of (x, z): the floors round it looked at, nearest ring first.
fn water_near(w: &World, x: f32, z: f32, within: f32) -> Option<f32> {
    let rings = (within / 2.0).ceil().clamp(1.0, 6.0) as usize;
    for k in 0..=rings {
        let r = within * k as f32 / rings as f32;
        for a in 0..if k == 0 { 1 } else { 8 } {
            let t = a as f32 * std::f32::consts::TAU / 8.0;
            if query::floor_under(w, [x + r * t.sin(), query::TOP, z + r * t.cos()]).is_some_and(|f| f.water.is_some() || f.is == "water") {
                return Some(r);
            }
        }
    }
    None
}

/// What a thing stands by in a loaded world: the paths given (polylines), the walls and solids the hero meets (part 68's
/// line, eight ways round at a unit over its foot; not a placed object the thing is), the water round it, the floor under
/// it.
struct WorldAround<'a> {
    view: &'a View<'a>,
    edits: &'a Edits,
    paths: Vec<Vec<[f32; 2]>>,
    /// Placed objects by where they stand (to a hundredth): a line from one doesn't meet it.
    own: HashMap<(i64, i64), usize>,
}

impl ls::Around for WorldAround<'_> {
    fn path(&mut self, x: f32, z: f32, within: f32) -> Option<(f32, [f32; 2])> {
        self.paths.iter().filter_map(|p| polyline_near(p, x, z)).filter(|(d, _)| *d <= within).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    fn wall(&mut self, x: f32, y: f32, z: f32, within: f32) -> Option<(f32, [f32; 2])> {
        let own = self.own.get(&((x * 100.0).round() as i64, (z * 100.0).round() as i64)).copied();
        let mut best: Option<(f32, [f32; 2])> = None;
        for k in 0..8 {
            let t = k as f32 * std::f32::consts::TAU / 8.0;
            let d = [t.sin(), t.cos()];
            let a = [x, y + 1.0, z];
            let b = [x + d[0] * within, y + 1.0, z + d[1] * within];
            let v = query::line(self.view, self.edits, a, b);
            let hit = &v["hit"];
            let what = hit["what"].as_str().unwrap_or("");
            if !matches!(what, "wall" | "object" | "box" | "piece" | "rock" | "solid") {
                continue;
            }
            if what == "object" && hit["id"].as_u64().map(|i| i as usize) == own {
                continue;
            }
            let dist = hit["distance"].as_f64().unwrap_or(f64::MAX) as f32;
            if best.is_none_or(|b| dist < b.0) {
                best = Some((dist, [-d[0], -d[1]]));
            }
        }
        best
    }

    fn water(&mut self, x: f32, z: f32, within: f32) -> Option<f32> {
        water_near(self.view.world, x, z, within)
    }

    fn ground(&mut self, x: f32, y: f32, z: f32) -> Option<(f32, f32)> {
        query::floor_under(self.view.world, [x, y, z]).map(|f| (f.y, f.slope))
    }
}

// --- Measuring a disc world -------------------------------------------------------------------------------------------

/// A kind found as a world is measured: by its foliage key, its model (the tree it is drawn from), its scenery's look,
/// or the lights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    Plants(u32),
    Model(usize),
    Look(u64),
    Lights,
}

struct Found {
    kinds: Vec<ls::Kind>,
    by: HashMap<Key, usize>,
    samples: Vec<ls::Sample>,
}

impl Found {
    fn kind(&mut self, key: Key, make: impl FnOnce() -> ls::Kind) -> usize {
        if let Some(&k) = self.by.get(&key) {
            return k;
        }
        self.kinds.push(make());
        self.by.insert(key, self.kinds.len() - 1);
        self.kinds.len() - 1
    }
}

/// A foliage key's class (grass, the far trees and keys that build nothing: None).
fn plant_class(key: u32) -> Option<Class> {
    use neopets_sim::foliage::Family;
    let k = neopets_sim::foliage::kind(key)?;
    k.near.or(k.far)?;
    if key == 13 {
        return None;
    }
    Some(match k.family {
        Family::Grass => Class::Grass,
        Family::Tree => Class::Tree,
        _ => Class::Plant,
    })
}

/// A solid-trunked tree's footprint (foliage key 4's kind; SPEC-0018 Tree trunks), as part 83's scatter keeps it.
fn solid_trunk(key: u32) -> bool {
    neopets_sim::foliage::kind(key).is_some_and(|k| k.family == neopets_sim::foliage::Family::Tree && k.near == Some(200) && k.far.is_none())
}

fn plant_size(key: u32) -> f32 {
    use neopets_sim::foliage::Family;
    match neopets_sim::foliage::kind(key).map(|k| k.family) {
        Some(Family::Tree) => 4.0,
        Some(Family::Bush) => 1.5,
        Some(Family::Bed) => 2.0,
        Some(Family::Reed) => 0.8,
        _ => 0.5,
    }
}

/// A measured world: its style, name and the hash of its pack's bytes, and what was left out.
struct Measured {
    style: ls::Style,
    name: Option<String>,
    hash: u64,
    notes: Vec<String>,
    /// The middle of the square `THICKEST` across with the most dressing things, on the ground: where to look to see
    /// the style.
    thickest: Option<[f32; 3]>,
    /// Its buildings (their footprints and doors), and where its dressing things and fence pieces stand (with the fence
    /// runs), for the picture.
    buildings: Vec<ls::Building>,
    spots: Vec<([f32; 2], Class)>,
    runs: Vec<Vec<[f32; 2]>>,
}

/// The square a style's thickest dressing is found in: the one with the most kinds of things, then the most things.
const THICKEST: f32 = 40.0;

fn measure(pack: u32) -> Result<Measured, Why> {
    if super::quests::is_user_world(pack) {
        return Err(why(format!("world {pack} is one of the user's; a style is measured from a world of the disc"), "give a disc world's pack (--level-catalog world lists them; Meridell Village is 1023)"));
    }
    let (mut disc, index) = disc().map_err(|e| why(format!("the disc couldn't be read: {e}"), "check the ISO's path in private/iso-path.txt"))?;
    let bytes = index.read(&mut disc, pack).map_err(|e| why(format!("world {pack} couldn't be read: {e}"), "give a disc world's pack (--level-catalog world)"))?;
    let chain = neopets_data::resource::walk_chunks(&bytes, None).map_err(|e| why(format!("world {pack} couldn't be read: {e}"), "give a disc world's pack (--level-catalog world)"))?;
    let hash = fnv(&bytes);
    let scene_model = crate::archive_view::world_scene(&mut disc, &index, pack, &bytes, &chain.chunks, false, 0).ok().flatten().map(crate::level_editor::SceneModel::new);
    drop(disc);
    let scene = query::load(pack).map_err(|e| why(e["error"].as_str().unwrap_or("the world couldn't be loaded").to_string(), e["fix"].as_str().unwrap_or("").to_string()))?;
    let w = &scene.play.world;
    let mut f = Found { kinds: Vec::new(), by: HashMap::new(), samples: Vec::new() };
    let mut notes = Vec::new();
    // Foliage: each plant where its record puts it (before the game's jitter), on the floor there.
    let mut far = 0;
    for p in &w.patches {
        let Some(class) = plant_class(p.key) else {
            far += p.rows.iter().map(|r| r.plants.len()).sum::<usize>();
            continue;
        };
        let key = p.key;
        let k = f.kind(Key::Plants(key), || ls::Kind { class, what: What::Plants { pack, key }, name: format!("{} (foliage {pack} key {key})", neopets_sim::foliage::key_name(key)), size: plant_size(key), long_x: true });
        for row in &p.rows {
            for plant in &row.plants {
                let (x, z) = (p.area[0] + plant.offset, p.area[2] + row.offset);
                let y = if class == Class::Grass { p.height } else { query::floor_under(w, [x, p.height + 6.0, z]).map_or(p.height, |g| g.y) };
                f.samples.push(ls::Sample { kind: k, at: [x, y, z], yaw: None });
            }
        }
    }
    if far > 0 {
        notes.push(format!("{far} far trees and plants that build nothing left out"));
    }
    // Placed objects with a model that stand still: by their model, their place their rest matrix's.
    let mut own = HashMap::new();
    // The boxes on the ground of what its buildings are made of: their roofs, and models as big as a house; and of the
    // trees' leaves over the ground.
    let mut roofs: Vec<[f32; 4]> = Vec::new();
    let mut canopies: Vec<[f32; 4]> = Vec::new();
    // Round 3: which roofs are placed objects' (a building with one isn't copied as scenery), and the boxes of every
    // leafy piece on or over the ground (a hedge's ground isn't a building).
    let mut object_roofs: Vec<[f32; 4]> = Vec::new();
    let mut leaves: Vec<[f32; 4]> = Vec::new();
    // Round 3: every drawn piece of its scene: where it stands (its pivot), its top and bottom, and how wide it is (a
    // building is copied only when its own pieces stand as high as a house).
    let mut standing: Vec<([f32; 2], f32, f32, f32)> = Vec::new();
    // And where its pieces that look like rock or are grey stand (a pile of them isn't a building to copy).
    let mut stony: Vec<[f32; 2]> = Vec::new();
    let mut kit_of: HashMap<usize, Option<neopets_sim::kit::KitKind>> = HashMap::new();
    let (mut moving, mut big) = (0, 0);
    for (i, o) in w.objects.iter().enumerate() {
        let Some(o) = o else { continue };
        let Some(tree) = o.tree.clone() else { continue };
        if neopets_sim::object::Motion::parse(bytes.get(o.stream.clone().unwrap_or(0..0)).unwrap_or(&[]), o.keys as usize).is_some_and(|m| m.moves()) {
            moving += 1;
            continue;
        }
        let pl = le::Place::from_matrix(&o.rest);
        let Some((lo, b)) = o.mesh_box else { continue };
        let size = [(b[0] * pl.size[0]).abs(), (b[1] * pl.size[1]).abs(), (b[2] * pl.size[2]).abs()];
        let foot = size[0].max(size[2]);
        if foot < 0.2 {
            big += 1;
            continue;
        }
        let kit = *kit_of.entry(tree.start).or_insert_with(|| neopets_data::model::build_tree(&bytes, &chain.chunks, tree.clone(), 0).ok().and_then(|m| crate::level_add::model_kit(&m, pl.size)));
        use neopets_sim::kit::KitKind;
        // A roof, or a model as big as a house standing on the ground, is (part of) a building: its box on the ground.
        let ground_box = || {
            let (sn, cs) = pl.turn[0].to_radians().sin_cos();
            let corner = |x: f32, z: f32| [pl.at[0] + x * cs + z * sn, pl.at[2] - x * sn + z * cs];
            let (x0, x1) = (lo[0] * pl.size[0], (lo[0] + b[0]) * pl.size[0]);
            let (z0, z1) = (lo[2] * pl.size[2], (lo[2] + b[2]) * pl.size[2]);
            [corner(x0, z0), corner(x1, z0), corner(x1, z1), corner(x0, z1)].iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, c| [a[0].min(c[0]), a[1].min(c[1]), a[2].max(c[0]), a[3].max(c[1])])
        };
        if kit == Some(KitKind::Roof) || (foot > THING_MOST && foot <= ls::BUILDING_SIDE.1 && size[1] >= HOUSE_HIGH) {
            roofs.push(ground_box());
            object_roofs.push(ground_box());
            big += 1;
            continue;
        }
        if foot > THING_MOST {
            big += 1;
            continue;
        }
        let class = match kit {
            Some(KitKind::Wall | KitKind::Floor | KitKind::Roof | KitKind::Stairs) => {
                big += 1;
                continue;
            }
            Some(KitKind::Fence) => Class::Fence,
            Some(KitKind::Rock) => Class::Rock,
            None => Class::Prop,
        };
        let k = f.kind(Key::Model(tree.start), || ls::Kind { class, what: What::Model { pack, object: i as u32 }, name: format!("model {pack} {i}"), size: foot, long_x: size[0] >= size[2] });
        own.insert(((pl.at[0] * 100.0).round() as i64, (pl.at[2] * 100.0).round() as i64), i);
        f.samples.push(ls::Sample { kind: k, at: pl.at, yaw: Some(pl.turn[0]) });
    }
    if moving + big > 0 {
        notes.push(format!("{moving} placed objects that move and {big} that are buildings or bigger than {THING_MOST} across left out"));
    }
    // The scene's pieces that stand on the ground: by their look (picture, group and triangles), each copy of an
    // instanced one where its copy is.
    let (mut scenery, mut bits) = (0, 0);
    if let Some(sm) = &scene_model {
        use neopets_sim::kit::{classify_look, surface, KitKind};
        let m = &sm.model;
        let mut copies: HashMap<(usize, usize), Vec<[f32; 3]>> = HashMap::new();
        for p in &m.parts {
            if let Some((c, _, _)) = p.cull {
                copies.entry((p.tree, p.leaf_offset)).or_default().push(c);
            }
        }
        let (pieces, _) = sm.pieces();
        for q in pieces {
            let part = &m.parts[q.part];
            let additive = part.alpha.is_some_and(|a| matches!(a & 0xff, 0x48 | 0x58 | 0x68));
            if part.texture.is_none() || part.scroll.is_some() || part.env_map || additive {
                continue;
            }
            let size = q.hi - q.lo;
            let foot = size.x.max(size.z);
            let pv = q.pivot();
            standing.push(([pv.x, pv.z], q.hi.y, q.lo.y, foot));
            // A leafy piece as wide as a house standing clear of the ground is a tree's leaves: what its trunk's walls
            // close in isn't a building.
            let picture = crate::level_add::picture_look(m, part);
            let leafy = picture.colour[1] > LEAFY * picture.colour[0] && picture.colour[1] > LEAFY * picture.colour[2];
            let (most, least) = (picture.colour.iter().copied().fold(0.0f32, f32::max), picture.colour.iter().copied().fold(f32::MAX, f32::min));
            if most > 0.0 && most - least <= GREY * most {
                stony.push([pv.x, pv.z]);
            }
            // A hedge: leafy, standing up from the ground (as tall as a fifth of its width, a hero's knee at least),
            // not as wide as a house's plot (the leafy ground itself is flat and wide).
            if leafy && (1.0..=HEDGE_MOST).contains(&foot) && size.y >= 1.0 && size.y >= 0.2 * foot {
                leaves.push([q.lo.x, q.lo.z, q.hi.x, q.hi.z]);
            }
            if leafy && foot >= ls::BUILDING_SIDE.0 {
                let mid = [0.5 * (q.lo.x + q.hi.x), 0.5 * (q.lo.z + q.hi.z)];
                if query::floor_under(w, [mid[0], q.lo.y + 0.5, mid[1]]).is_some_and(|g| q.lo.y > g.y + CANOPY_CLEAR) {
                    canopies.push([q.lo.x, q.lo.z, q.hi.x, q.hi.z]);
                }
            }
            if !(0.3..=ls::BUILDING_SIDE.1).contains(&foot) || !(0.3..=15.0).contains(&size.y) {
                continue;
            }
            let pivot = q.pivot();
            let tris = q.tris.iter().filter_map(|&t| part.indices.get(t as usize * 3..t as usize * 3 + 3)).map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]);
            let look = classify_look(&surface(&part.positions, tris), &picture);
            if look == Some(KitKind::Rock) && !stony.last().is_some_and(|l| *l == [pivot.x, pivot.z]) {
                stony.push([pivot.x, pivot.z]);
            }
            if look == Some(KitKind::Roof) && foot >= 1.0 && !leafy {
                let b = [q.lo.x, q.lo.z, q.hi.x, q.hi.z];
                match (part.cull, copies.get(&(part.tree, part.leaf_offset))) {
                    (Some((c0, _, _)), Some(list)) => roofs.extend(list.iter().map(|c| [b[0] + c[0] - c0[0], b[1] + c[2] - c0[2], b[2] + c[0] - c0[0], b[3] + c[2] - c0[2]])),
                    _ => roofs.push(b),
                }
                continue;
            }
            if foot > THING_MOST {
                continue;
            }
            let Some(g) = query::floor_under(w, [pivot.x, pivot.y + 1.0, pivot.z]) else { continue };
            if (g.y - pivot.y).abs() > 1.0 {
                continue;
            }
            let class = match look {
                Some(KitKind::Wall | KitKind::Floor | KitKind::Roof | KitKind::Stairs) => continue,
                Some(KitKind::Fence) => Class::Fence,
                Some(KitKind::Rock) => Class::Rock,
                None => Class::Prop,
            };
            if class == Class::Prop && (foot > PROP_MOST || (g.y - pivot.y).abs() > PROP_LIFT) {
                bits += 1;
                continue;
            }
            let seen_look = [3u64, part.texture.map_or(u64::MAX, |t| t as u64), part.group.map_or(u64::MAX, |g| g as u64), q.tris.len() as u64].iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x).wrapping_mul(0x100_0000_01b3));
            let key = q.key;
            let solid = matches!(class, Class::Fence | Class::Rock) || size.y >= 1.0;
            let k = f.kind(Key::Look(seen_look), || ls::Kind { class, what: What::Scenery { pack, tree: key.tree, leaf: key.leaf, piece: key.piece, solid }, name: format!("scenery {pack} {} {} {}", key.tree, key.leaf, key.piece), size: foot, long_x: size.x >= size.z });
            let base = [pivot.x, pivot.y, pivot.z];
            match (part.cull, copies.get(&(part.tree, part.leaf_offset))) {
                (Some((c0, _, _)), Some(list)) => {
                    for c in list {
                        f.samples.push(ls::Sample { kind: k, at: [base[0] + c[0] - c0[0], base[1] + c[1] - c0[1], base[2] + c[2] - c0[2]], yaw: None });
                        scenery += 1;
                    }
                }
                _ => {
                    f.samples.push(ls::Sample { kind: k, at: base, yaw: None });
                    scenery += 1;
                }
            }
        }
    } else {
        notes.push("its scene couldn't be read: no scenery measured".into());
    }
    let _ = scenery;
    if bits > 0 {
        notes.push(format!("{bits} pieces of its scene wider than {PROP_MOST} or standing off the ground (most likely bits of its buildings) left out"));
    }
    // Each thing once: an instanced piece's copies are found from each copy.
    let mut seen = std::collections::HashSet::new();
    f.samples.retain(|q| seen.insert((q.kind, (q.at[0] * 10.0).round() as i64, (q.at[1] * 10.0).round() as i64, (q.at[2] * 10.0).round() as i64)));
    // The point lights of its character light sets, each place once: one kind, a lamp of their middle colour, strength
    // and radius.
    let mut lights: Vec<neopets_sim::charlight::Entry> = Vec::new();
    for e in w.lights.iter().flat_map(|r| r.b.iter()) {
        if e.kind == 3 && e.radius > 0.0 && !lights.iter().any(|l| (l.position[0] - e.position[0]).hypot(l.position[2] - e.position[2]) < 1.0 && (l.position[1] - e.position[1]).abs() < 1.0) {
            lights.push(*e);
        }
    }
    if !lights.is_empty() {
        let mid = |mut v: Vec<f32>| {
            v.sort_by(f32::total_cmp);
            v[v.len() / 2]
        };
        let colour = [0, 1, 2].map(|c| mid(lights.iter().map(|l| l.colour[c]).collect()).clamp(0.0, 255.0).round() as u8);
        let strength = mid(lights.iter().map(|l| l.strength).collect()).clamp(le::LAMP_STRENGTHS.0, le::LAMP_STRENGTHS.1);
        let radius = mid(lights.iter().map(|l| l.radius).collect()).clamp(le::LAMP_RADII.0, le::LAMP_RADII.1);
        let k = f.kind(Key::Lights, || ls::Kind { class: Class::Light, what: What::Lamp { colour, strength, radius }, name: format!("lamp like its {} point lights (light {pack})", lights.len()), size: 1.0, long_x: true });
        for l in &lights {
            f.samples.push(ls::Sample { kind: k, at: l.position, yaw: None });
        }
    }
    // The box round its dressing things, its open ground counted in cells.
    let dressing: Vec<&ls::Sample> = f.samples.iter().filter(|s| f.kinds[s.kind].class.dresses()).collect();
    if dressing.is_empty() {
        return Err(why(format!("world {pack} has nothing standing about its ground to measure"), "measure a world with plants, trees, lights or props (Meridell Village is 1023)"));
    }
    let b = dressing.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, s| [b[0].min(s.at[0]), b[1].min(s.at[2]), b[2].max(s.at[0]), b[3].max(s.at[2])]);
    let bounds = [b[0] - 5.0, b[1] - 5.0, b[2] + 5.0, b[3] + 5.0];
    let mut grid = open_grid(w, bounds, &|_, _| true);
    let mut near = vec![false; grid.open.len()];
    let reach = (DRESSED_NEAR / grid.cell).ceil() as i64;
    for q in &dressing {
        let (ci, cj) = (((q.at[0] - grid.origin[0]) / grid.cell).floor() as i64, ((q.at[2] - grid.origin[1]) / grid.cell).floor() as i64);
        for j in (cj - reach).max(0)..=(cj + reach).min(grid.h as i64 - 1) {
            for i in (ci - reach).max(0)..=(ci + reach).min(grid.w as i64 - 1) {
                let m = grid.middle(i as usize, j as usize);
                if (m[0] - q.at[0]).hypot(m[1] - q.at[2]) <= DRESSED_NEAR {
                    near[j as usize * grid.w + i as usize] = true;
                }
            }
        }
    }
    for (o, n) in grid.open.iter_mut().zip(&near) {
        *o &= *n;
    }
    let area = grid.area();
    // Its paths: the area's path list.
    let mut paths = Vec::new();
    for k in 0..256 {
        let Some(r) = w.route(k) else { break };
        let p: Vec<[f32; 2]> = r.iter().map(|q| [q[0], q[2]]).collect();
        if p.len() >= 2 && polyline_length(&p) > 2.0 {
            paths.push(p);
        }
    }
    let length: f32 = paths.iter().map(|p| polyline_length(p)).sum();
    let view = View::of(&scene.play);
    let mut around = WorldAround { view: &view, edits: &scene.edits, paths: paths.clone(), own };
    let mut style = ls::measure(&f.kinds, &f.samples, area, bounds, (paths.len(), length), &mut around);
    // Its buildings (its roofs' boxes and its models as big as a house, and the ground its walls close in that isn't
    // under a tree's leaves) with their doors (its teleport planes, SPEC-0006), what stands round them in groups, and its
    // fences in runs.
    let mut buildings = ls::buildings(&roofs, 0.5);
    // Round 3: ground its walls close in isn't a building under a hedge's leaves, nor where rocks stand round it (a
    // rock pile), as well as under a tree's.
    let rocks: Vec<[f32; 2]> = f.samples.iter().filter(|q| f.kinds[q.kind].class == Class::Rock).map(|q| [q.at[0], q.at[2]]).collect();
    for b in walled(w, bounds) {
        let under = |c: &[f32; 4]| (c[0]..=c[2]).contains(&b.rect.at[0]) && (c[1]..=c[3]).contains(&b.rect.at[1]);
        let rocky = rocks.iter().filter(|r| ls::signed_distance(&b.rect, **r) <= 0.5).count() >= 2;
        if !canopies.iter().any(under) && !leaves.iter().any(under) && !rocky && !buildings.iter().any(|r| r.rect.overlaps(&b.rect, -0.5)) {
            buildings.push(b);
        }
    }
    buildings.sort_by(|a, b| a.rect.at[0].total_cmp(&b.rect.at[0]).then(a.rect.at[1].total_cmp(&b.rect.at[1])));
    // Round 3: the buildings of its scene's own pieces (under its roofs, or the ground its walls close in; none with a
    // placed object's roof) are the ones a dressing copies whole, biggest first.
    let in_rect = |b: &ls::Building, c: &[f32; 4]| ls::signed_distance(&b.rect, [0.5 * (c[0] + c[2]), 0.5 * (c[1] + c[3])]) <= 0.5;
    // A copy is of pieces no wider than its reach's circle: those standing in the building must be at least
    // `COPY_PIECES` and reach `COPY_HIGH` above the lowest of them (not a beam, a post, or nothing); fewer than half of
    // them look like rock, and it isn't among the rocks of its foliage.
    // It stands on the ground: the floor at its middle or just outside a side meets its lowest piece (not the windows
    // and balconies high on a bigger building's walls, which Meridell Village's big houses have; the user's report,
    // 2026-12-12: copied, they stood on the street as a few windows under a roof in the air).
    let grounded = |r: &neopets_sim::level_layout::Rect, low: f32| {
        let (s, c) = r.yaw.to_radians().sin_cos();
        let (ax, az) = ([c, -s], [s, c]);
        let out = |u: f32, v: f32| [r.at[0] + u * ax[0] + v * az[0], r.at[1] + u * ax[1] + v * az[1]];
        let (hx, hz) = (r.half[0] + 1.0, r.half[1] + 1.0);
        [out(0.0, 0.0), out(hx, 0.0), out(-hx, 0.0), out(0.0, hz), out(0.0, -hz)]
            .iter()
            .any(|p| query::floor_under(w, [p[0], low - 1.0, p[1]]).is_some_and(|f| (f.y - low).abs() <= COPY_GROUND))
    };
    let tall = |c: &ls::HouseCopy| {
        let mine: Vec<&([f32; 2], f32, f32, f32)> = standing.iter().filter(|(p, _, _, foot)| *foot <= 2.0 * c.reach && ls::signed_distance(&c.rect, *p) <= 0.0).collect();
        let low = mine.iter().map(|m| m.2).fold(f32::MAX, f32::min);
        let high = mine.iter().map(|m| m.1).fold(f32::MIN, f32::max);
        let stones = stony.iter().filter(|p| ls::signed_distance(&c.rect, **p) <= 0.0).count();
        (mine.len() >= COPY_PIECES && high - low >= COPY_HIGH && 2 * stones < mine.len() && grounded(&c.rect, low)).then_some(high - low)
    };
    // Its own pieces make its walls, by area `COPY_OWN_SHARE` times what it takes of bigger pieces (cut to its box) and
    // at least `COPY_OWN_WALLS`: not a bay window or a porch against a bigger building's wall, a stair or a post (the
    // user's report, 2026-12-12).
    let own_walls = |c: &ls::HouseCopy| {
        scene_model.as_ref().map_or(true, |sm| {
            let walls = Some([2.0 * c.rect.half[0], 2.0 * c.rect.half[1], c.rect.yaw]);
            let chosen = crate::added_view::near_cut(sm, c.rect.at[0], c.rect.at[1], c.reach, walls);
            let clip = crate::added_view::near_clip(sm, &chosen, c.rect.at[0], c.rect.at[1], walls);
            let w = crate::added_view::wall_areas(sm, &chosen, clip.as_ref());
            w.own >= COPY_OWN_WALLS && w.own >= COPY_OWN_SHARE * w.cut
        })
    };
    let mut copies: Vec<ls::HouseCopy> = buildings
        .iter()
        .filter(|b| !object_roofs.iter().any(|c| in_rect(b, c)) && rocks.iter().filter(|r| ls::signed_distance(&b.rect, **r) <= 0.5).count() < 2)
        .filter_map(|b| ls::HouseCopy::of(b.rect))
        .filter_map(|c| tall(&c).map(|high| ls::HouseCopy { high, ..c }))
        .filter(|c| own_walls(c))
        .collect();
    copies.sort_by(|a, b| (b.rect.half[0] * b.rect.half[1]).total_cmp(&(a.rect.half[0] * a.rect.half[1])));
    let doors: Vec<[f32; 2]> = w.planes.iter().map(|t| [t.p[0], t.p[2]]).collect();
    ls::give_doors(&mut buildings, &doors, 3.0);
    let kept: Vec<Option<usize>> = f.kinds.iter().map(|k| style.kinds.iter().position(|s| s.kind == *k)).collect();
    let round: Vec<([f32; 2], Option<usize>)> = f.samples.iter().filter(|q| matches!(f.kinds[q.kind].class, Class::Plant | Class::Prop | Class::Rock)).map(|q| ([q.at[0], q.at[2]], kept[q.kind])).collect();
    style.groups = ls::groups_round(&buildings, &round);
    style.houses = ls::houses_of(&buildings);
    style.copies = copies;
    let fence: Vec<(&ls::Sample, f32)> = f.samples.iter().filter(|q| f.kinds[q.kind].class == Class::Fence).map(|q| (q, f.kinds[q.kind].size)).collect();
    let pieces: Vec<([f32; 2], f32)> = fence.iter().map(|(q, l)| ([q.at[0], q.at[2]], *l)).collect();
    let runs = ls::fence_runs(&pieces);
    let by: Vec<(bool, bool)> = runs
        .iter()
        .map(|r| {
            let house = r.iter().any(|&i| buildings.iter().any(|b| ls::signed_distance(&b.rect, pieces[i].0) <= ls::GROUP_REACH + 2.0));
            let path = r.iter().any(|&i| paths.iter().any(|p| polyline_near(p, pieces[i].0[0], pieces[i].0[1]).is_some_and(|(d, _)| d <= ls::NEAR_PATH + 2.0)));
            (house, path)
        })
        .collect();
    style.fences = ls::fences_of(&pieces, &runs, &by);
    let spots: Vec<([f32; 2], Class)> = f.samples.iter().filter(|q| f.kinds[q.kind].class.dresses()).map(|q| ([q.at[0], q.at[2]], f.kinds[q.kind].class)).collect();
    let runs: Vec<Vec<[f32; 2]>> = runs.iter().map(|r| r.iter().map(|&i| pieces[i].0).collect()).collect();
    // Where its dressing is thickest.
    let mut counted: HashMap<(i64, i64), (std::collections::BTreeSet<usize>, usize, [f32; 2])> = HashMap::new();
    for q in &dressing {
        let c = counted.entry(((q.at[0] / THICKEST).floor() as i64, (q.at[2] / THICKEST).floor() as i64)).or_default();
        c.0.insert(q.kind);
        c.1 += 1;
        c.2 = [c.2[0] + q.at[0], c.2[1] + q.at[2]];
    }
    let thickest = counted.values().max_by_key(|c| (c.0.len(), c.1)).map(|(_, n, sum)| {
        let (n, sum) = (*n, *sum);
        let (x, z) = (sum[0] / n as f32, sum[1] / n as f32);
        [x, query::floor_under(w, [x, query::TOP, z]).map_or(0.0, |g| g.y), z]
    });
    let name = world_name(pack).or_else(|| w.map_area.and_then(|m| scene.play.area_name(m)).map(|n| n.trim().to_string()).filter(|n| !n.is_empty()));
    Ok(Measured { style, name, hash, notes, thickest, buildings, spots, runs })
}

/// The open ground of a box: cells of dry ground a thing could stand on (not water, not deadly, not too steep) that
/// `keep` keeps; the cells grow so that the box has at most `CELLS_MOST` a side.
fn open_grid(w: &World, b: [f32; 4], keep: &dyn Fn(f32, f32) -> bool) -> ls::OpenGrid {
    let span = (b[2] - b[0]).max(b[3] - b[1]).max(1.0);
    let cell = CELL.max(span / CELLS_MOST);
    let (gw, gh) = (((b[2] - b[0]) / cell).ceil().max(1.0) as usize, ((b[3] - b[1]) / cell).ceil().max(1.0) as usize);
    let mut g = ls::OpenGrid { origin: [b[0], b[1]], cell, w: gw, h: gh, open: vec![false; gw * gh] };
    for j in 0..gh {
        for i in 0..gw {
            let m = g.middle(i, j);
            g.open[j * gw + i] = keep(m[0], m[1]) && query::floor_under(w, [m[0], query::TOP, m[1]]).is_some_and(|f| f.dry());
        }
    }
    g
}

// --- A style as JSON, and kept ----------------------------------------------------------------------------------------

fn spacing_json(s: &Option<ls::Spacing>) -> J {
    match s {
        None => J::Null,
        Some(s) => json!({"least": r2(s.least), "quarter": r2(s.quarter), "middle": r2(s.middle), "three_quarters": r2(s.three_quarters), "most": r2(s.most), "mean": r2(s.mean), "even": r2(s.even)}),
    }
}

fn spacing_of(v: &J) -> Option<ls::Spacing> {
    let n = |k: &str| v.get(k).and_then(J::as_f64).map(|f| f as f32);
    Some(ls::Spacing { least: n("least")?, quarter: n("quarter")?, middle: n("middle")?, three_quarters: n("three_quarters")?, most: n("most")?, mean: n("mean")?, even: n("even")? })
}

/// A kind's thing as an add operation's keys (the level format's words).
fn thing_json(w: &What) -> J {
    match w {
        What::Plants { pack, key } => json!({"kind": "plants", "world": pack, "key": key}),
        What::Model { pack, object } => json!({"kind": "model", "model": [pack, object]}),
        What::Scenery { pack, tree, leaf, piece, solid } => {
            let mut t = json!({"kind": "scenery", "scenery": [pack, tree, leaf, piece]});
            if *solid {
                t["solid"] = json!("box");
            }
            t
        }
        What::Lamp { colour, strength, radius } => json!({"kind": "lamp", "colour": colour, "strength": r2(*strength), "radius": r2(*radius)}),
    }
}

fn what_of(t: &J) -> Option<What> {
    let u = |v: &J| v.as_u64().and_then(|n| u32::try_from(n).ok());
    let list = |k: &str| t.get(k).and_then(J::as_array).map(|a| a.iter().filter_map(u).collect::<Vec<u32>>());
    match t.get("kind")?.as_str()? {
        "plants" => Some(What::Plants { pack: u(t.get("world")?)?, key: u(t.get("key")?)? }),
        "model" => match list("model")?.as_slice() {
            [p, o] => Some(What::Model { pack: *p, object: *o }),
            _ => None,
        },
        "scenery" => match list("scenery")?.as_slice() {
            [p, tr, l, pc] => Some(What::Scenery { pack: *p, tree: *tr, leaf: *l, piece: *pc, solid: t.get("solid").and_then(J::as_str) == Some("box") }),
            _ => None,
        },
        "lamp" => {
            let c = list("colour")?;
            let n = |k: &str| t.get(k).and_then(J::as_f64).map(|f| f as f32);
            Some(What::Lamp { colour: [*c.first()? as u8, *c.get(1)? as u8, *c.get(2)? as u8], strength: n("strength")?, radius: n("radius")? })
        }
        _ => None,
    }
}

fn clumps_json(c: &ls::Clumps) -> J {
    json!({"count": c.count, "mean": r2(c.mean), "radius": r2(c.radius), "alone": r2(c.alone)})
}

fn stands_json(s: &ls::Where) -> J {
    json!({"path": r2(s.path), "wall": r2(s.wall), "water": r2(s.water), "open": r2(s.open)})
}

/// A style's answers: its head (`{"style": PACK, "world", "area", "box", "paths", "path_length", "dressing_apart"}`),
/// a line for each class and each kind kept. The kept file is these lines after its header.
fn style_lines(pack: u32, m: &Measured) -> Vec<J> {
    let s = &m.style;
    let mut out = vec![json!({
        "style": pack, "world": m.name, "area": r2(s.area), "box": [r2(s.bounds[0]), r2(s.bounds[1]), r2(s.bounds[2]), r2(s.bounds[3])],
        "paths": s.paths.0, "path_length": r2(s.paths.1), "dressing_apart": spacing_json(&s.dressing), "left_out": m.notes,
        "thickest": m.thickest.map(|t| at(t)),
    })];
    for c in &s.classes {
        out.push(json!({
            "class": c.class.word(), "count": c.count, "kinds": c.kinds, "per_1000": r3(c.per_1000), "apart": spacing_json(&c.apart),
            "spread": c.spread.map(r2), "spread_words": ls::spread_words(c.spread), "clumps": clumps_json(&c.clumps), "stands": stands_json(&c.stands),
        }));
    }
    for k in &s.kinds {
        let turn = k.turn.map(|t| json!({"along": r2(t.along), "wall": r2(t.wall), "square": r2(t.square), "random": r2(t.random)}));
        out.push(json!({
            "thing": thing_json(&k.kind.what), "name": k.kind.name, "class": k.kind.class.word(), "count": k.count, "per_1000": r3(k.per_1000),
            "size": r2(k.kind.size), "apart": spacing_json(&k.apart), "spread": k.spread.map(r2), "spread_words": ls::spread_words(k.spread),
            "clumps": clumps_json(&k.clumps), "stands": stands_json(&k.stands), "slope": [r2(k.slope[0]), r2(k.slope[1])], "turn": turn,
            "turned": k.turn.map(|t| t.word()), "lift": r2(k.lift), "long": if k.kind.long_x { "x" } else { "z" },
        }));
    }
    let h = &s.houses;
    out.push(json!({"buildings": {"count": h.count, "size": [r2(h.size[0]), r2(h.size[1])], "apart": r2(h.apart), "doors": m.buildings.iter().map(|b| b.doors.len()).sum::<usize>(), "copies": s.copies.len()}}));
    // Round 3: the buildings a dressing copies whole (their roofs' footprints and how far round them a copy reaches).
    for c in &s.copies {
        out.push(json!({"copy": {"at": [r2(c.rect.at[0]), r2(c.rect.at[1])], "half": [r2(c.rect.half[0]), r2(c.rect.half[1])], "yaw": r2(c.rect.yaw), "reach": r2(c.reach), "high": r2(c.high)}}));
    }
    let g = &s.groups;
    out.push(json!({"groups": {
        "buildings": g.buildings, "outline": r2(g.outline), "door": r2(g.door), "corner": r2(g.corner), "wall": r2(g.wall), "size": r2(g.size),
        "single": r2(g.single), "same": r2(g.same), "gap": r2(g.gap), "kinds": g.kinds.iter().map(|(k, n)| json!([k, n])).collect::<Vec<_>>(),
    }}));
    let fc = &s.fences;
    out.push(json!({"fences": {"runs": fc.runs, "pieces": r2(fc.pieces), "step": r2(fc.step), "alone": r2(fc.alone), "house": r2(fc.house), "path": r2(fc.path)}}));
    out
}

fn f32_of(v: &J, k: &str) -> f32 {
    v.get(k).and_then(J::as_f64).unwrap_or(0.0) as f32
}

fn where_of(v: &J) -> ls::Where {
    ls::Where { path: f32_of(v, "path"), wall: f32_of(v, "wall"), water: f32_of(v, "water"), open: f32_of(v, "open") }
}

fn clumps_of(v: &J) -> ls::Clumps {
    ls::Clumps { count: v.get("count").and_then(J::as_u64).unwrap_or(0) as usize, mean: f32_of(v, "mean"), radius: f32_of(v, "radius"), alone: f32_of(v, "alone") }
}

/// A style read back from its lines.
fn style_from(lines: &[J]) -> Option<ls::Style> {
    let head = lines.iter().find(|l| l.get("style").is_some())?;
    let b: Vec<f32> = head["box"].as_array()?.iter().filter_map(|v| v.as_f64().map(|f| f as f32)).collect();
    let mut s = ls::Style {
        area: f32_of(head, "area"),
        bounds: [*b.first()?, *b.get(1)?, *b.get(2)?, *b.get(3)?],
        paths: (head["paths"].as_u64().unwrap_or(0) as usize, f32_of(head, "path_length")),
        classes: Vec::new(),
        kinds: Vec::new(),
        dressing: spacing_of(&head["dressing_apart"]),
        houses: ls::Houses::default(),
        groups: ls::Groups::default(),
        fences: ls::Fences::default(),
        copies: Vec::new(),
    };
    for l in lines {
        if let Some(c) = l.get("class").and_then(J::as_str).and_then(Class::from_word) {
            if let Some(t) = l.get("thing") {
                let turn = l.get("turn").filter(|t| t.is_object()).map(|t| ls::Turning { along: f32_of(t, "along"), wall: f32_of(t, "wall"), square: f32_of(t, "square"), random: f32_of(t, "random") });
                let slope: Vec<f32> = l["slope"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64().map(|f| f as f32)).collect()).unwrap_or_default();
                s.kinds.push(ls::KindStyle {
                    kind: ls::Kind { class: c, what: what_of(t)?, name: l["name"].as_str().unwrap_or("").to_string(), size: f32_of(l, "size"), long_x: l["long"].as_str() != Some("z") },
                    count: l["count"].as_u64().unwrap_or(0) as usize,
                    per_1000: f32_of(l, "per_1000"),
                    apart: spacing_of(&l["apart"]),
                    spread: l["spread"].as_f64().map(|f| f as f32),
                    clumps: clumps_of(&l["clumps"]),
                    stands: where_of(&l["stands"]),
                    slope: [slope.first().copied().unwrap_or(0.0), slope.get(1).copied().unwrap_or(0.0)],
                    turn,
                    lift: f32_of(l, "lift"),
                });
            } else {
                s.classes.push(ls::ClassStyle {
                    class: c,
                    count: l["count"].as_u64().unwrap_or(0) as usize,
                    kinds: l["kinds"].as_u64().unwrap_or(0) as usize,
                    per_1000: f32_of(l, "per_1000"),
                    apart: spacing_of(&l["apart"]),
                    spread: l["spread"].as_f64().map(|f| f as f32),
                    clumps: clumps_of(&l["clumps"]),
                    stands: where_of(&l["stands"]),
                });
            }
        }
    }
    for l in lines {
        if let Some(h) = l.get("buildings") {
            let size: Vec<f32> = h["size"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64().map(|f| f as f32)).collect()).unwrap_or_default();
            s.houses = ls::Houses { count: h["count"].as_u64().unwrap_or(0) as usize, size: [size.first().copied().unwrap_or(0.0), size.get(1).copied().unwrap_or(0.0)], apart: f32_of(h, "apart") };
        }
        if let Some(g) = l.get("groups") {
            let kinds = g["kinds"].as_array().map(|a| a.iter().filter_map(|p| Some((p.get(0)?.as_u64()? as usize, p.get(1)?.as_u64()? as usize))).filter(|(k, _)| *k < s.kinds.len()).collect()).unwrap_or_default();
            s.groups = ls::Groups {
                buildings: g["buildings"].as_u64().unwrap_or(0) as usize,
                outline: f32_of(g, "outline"),
                door: f32_of(g, "door"),
                corner: f32_of(g, "corner"),
                wall: f32_of(g, "wall"),
                size: f32_of(g, "size"),
                single: f32_of(g, "single"),
                same: f32_of(g, "same"),
                gap: f32_of(g, "gap"),
                kinds,
            };
        }
        if let Some(c) = l.get("copy") {
            let two = |k: &str| -> Option<[f32; 2]> {
                let a = c.get(k)?.as_array()?;
                Some([a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32])
            };
            if let (Some(at), Some(half)) = (two("at"), two("half")) {
                s.copies.push(ls::HouseCopy { rect: Rect { at, half, yaw: f32_of(c, "yaw") }, reach: f32_of(c, "reach"), high: f32_of(c, "high") });
            }
        }
        if let Some(fc) = l.get("fences") {
            s.fences = ls::Fences { runs: fc["runs"].as_u64().unwrap_or(0) as usize, pieces: f32_of(fc, "pieces"), step: f32_of(fc, "step"), alone: f32_of(fc, "alone"), house: f32_of(fc, "house"), path: f32_of(fc, "path") };
        }
    }
    Some(s)
}

fn style_file(pack: u32) -> std::path::PathBuf {
    folder().join("styles").join(format!("{pack}.txt"))
}

/// The pack's hash on the disc now (None when it can't be read).
fn pack_hash(pack: u32) -> Option<u64> {
    let (mut disc, index) = disc().ok()?;
    index.read(&mut disc, pack).ok().map(|b| fnv(&b))
}

/// A disc world's style: kept beside the levels when it was measured from the pack on the disc now (unless `again`),
/// else measured and kept. Its lines, whether they were kept already, and the kept file.
fn style_of(pack: u32, again: bool) -> Result<(Vec<J>, bool, std::path::PathBuf), Why> {
    let file = style_file(pack);
    if !again {
        if let Ok(text) = std::fs::read_to_string(&file) {
            let mut lines = text.lines();
            let head: Vec<&str> = lines.next().unwrap_or("").split_whitespace().collect();
            let ok = head.len() == 5 && head[..3].join(" ") == STYLE_HEADER && head[3] == pack.to_string() && pack_hash(pack).is_some_and(|h| format!("{h:016x}") == head[4]);
            if ok {
                let kept: Vec<J> = lines.filter_map(|l| serde_json::from_str(l).ok()).collect();
                if style_from(&kept).is_some() {
                    return Ok((kept, true, file));
                }
            }
        }
    }
    let m = measure(pack)?;
    let (lines, file) = keep_style(pack, &m);
    Ok((lines, false, file))
}

/// A measured style's lines, kept beside the levels (styles/PACK.txt, after its header with the pack's hash).
fn keep_style(pack: u32, m: &Measured) -> (Vec<J>, std::path::PathBuf) {
    let file = style_file(pack);
    let lines = style_lines(pack, m);
    let mut text = format!("{STYLE_HEADER} {pack} {:016x}\n", m.hash);
    for l in &lines {
        text.push_str(&l.to_string());
        text.push('\n');
    }
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&file, text);
    (lines, file)
}

/// The cells a disc world's ground is cut into to find the buildings its walls close in, the highest step from one cell
/// to the next that isn't a cliff, and how high over the ground a wall is looked for (over a fence: a fenced garden
/// isn't a building).
const WALL_CELL: f32 = 2.0;
const WALL_STEP: f32 = 1.5;
const WALL_HIGH: f32 = 2.2;
/// A picture is leafy when its green is this much more than its red and its blue; leaves stand at least this clear of
/// the ground under them.
const LEAFY: f32 = 1.1;
/// A leafy piece wider than this isn't a hedge (round 3).
const HEDGE_MOST: f32 = 30.0;
/// How high a copied building's solid box is when its style file doesn't say (round 3).
const COPY_SOLID_HIGH: f32 = 6.0;
/// And at the most (what stands up from a building's middle, a chimney or a pole, doesn't make its walls taller).
const COPY_SOLID_MOST: f32 = 12.0;
/// A piece is grey (stone, a rock) when its colours differ by no more than this share of its brightest (round 3).
const GREY: f32 = 0.12;
/// A building copied whole has at least this many pieces of its own, reaching this high (round 3).
const COPY_PIECES: usize = 3;
const COPY_HIGH: f32 = 4.5;
/// And its lowest piece stands no more than this from the ground at its middle or beside it (round 3).
const COPY_GROUND: f32 = 1.5;
/// And its own walls (its upright triangles) cover at least this many square units (round 3).
const COPY_OWN_WALLS: f32 = 400.0;
/// And at least this many times what it takes of bigger pieces: Meridell Village's porches had 1.25 to 1.75 and a
/// house against a taller neighbour's wall 1.78, its whole houses 2.28 and more (Ellis Farm's barn, 1.64, goes too).
const COPY_OWN_SHARE: f32 = 2.0;
const CANOPY_CLEAR: f32 = 2.0;

/// A disc world's buildings by their walls: the ground its walls close in (`level_style::walled_in` on a grid of
/// `WALL_CELL` over the box `b`: a wall between two cells' middles `WALL_HIGH` over the higher of them, its land's or a
/// placed object's).
fn walled(w: &World, b: [f32; 4]) -> Vec<ls::Building> {
    let (gw, gh) = (((b[2] - b[0]) / WALL_CELL).ceil().max(1.0) as usize, ((b[3] - b[1]) / WALL_CELL).ceil().max(1.0) as usize);
    let mid = |k: usize| [b[0] + ((k % gw) as f32 + 0.5) * WALL_CELL, b[1] + ((k / gw) as f32 + 0.5) * WALL_CELL];
    let ys: Vec<Option<f32>> = (0..gw * gh)
        .map(|k| {
            let m = mid(k);
            query::floor_under(w, [m[0], query::TOP, m[1]]).filter(|f| f.dry()).map(|f| f.y)
        })
        .collect();
    let edge = |k: usize, m: usize| match (ys[k], ys[m]) {
        (Some(a), Some(c)) if (a - c).abs() <= WALL_STEP => {
            let (p, q, y) = (mid(k), mid(m), a.max(c) + WALL_HIGH);
            if query::crosses_wall(w, [p[0], y, p[1]], [q[0], y, q[1]]) { ls::Edge::Wall } else { ls::Edge::Open }
        }
        _ => ls::Edge::Step,
    };
    let right: Vec<ls::Edge> = (0..gw * gh).map(|k| if k % gw + 1 < gw { edge(k, k + 1) } else { ls::Edge::Step }).collect();
    let down: Vec<ls::Edge> = (0..gw * gh).map(|k| if k / gw + 1 < gh { edge(k, k + gw) } else { ls::Edge::Step }).collect();
    let ground: Vec<bool> = ys.iter().map(Option::is_some).collect();
    ls::walled_in(gw, gh, WALL_CELL, mid(0), &ground, &right, &down)
}

/// How far round the thickest dressing a style's picture reaches (each way).
const STYLE_SHOT: f32 = 60.0;

const MARK_HOUSE: [u8; 3] = [255, 70, 50];
const MARK_DOOR: [u8; 3] = [60, 140, 255];
const MARK_RUN: [u8; 3] = [255, 220, 60];

/// The colour a class's things are marked in on a style's picture.
fn class_mark(c: Class) -> [u8; 3] {
    match c {
        Class::Tree => [30, 150, 60],
        Class::Plant => [150, 255, 120],
        Class::Light => [255, 255, 200],
        Class::Fence => MARK_RUN,
        Class::Rock => [170, 170, 170],
        _ => [255, 150, 230],
    }
}

/// A style's picture: part 69's grid picture of the disc world round its thickest dressing (`STYLE_SHOT` each way), or
/// of the `area` given, with its buildings framed in red (their doors blue), its fence runs drawn in yellow, and each
/// dressing thing a dot in its class's colour (only inside the picture's scene).
fn style_picture(pack: u32, m: &Measured, out: &str, area: Option<[f32; 4]>) -> Result<J, J> {
    let t = m.thickest.unwrap_or([0.5 * (m.style.bounds[0] + m.style.bounds[2]), 0.0, 0.5 * (m.style.bounds[1] + m.style.bounds[3])]);
    let b = area.unwrap_or([t[0] - STYLE_SHOT, t[2] - STYLE_SHOT, t[0] + STYLE_SHOT, t[2] + STYLE_SHOT]);
    let shot = crate::level_tools::take_shot(pack, &format!("grid {} {} {} {}", b[0], b[1], b[2], b[3]), out, None, false, None)?;
    let g = &shot["grid"];
    let n = |v: &J| v.as_f64().unwrap_or(0.0) as f32;
    let origin = [n(&g["origin_px"][0]), n(&g["origin_px"][1])];
    let upp = g["units_per_pixel"].as_f64().unwrap_or(1.0) as f32;
    let scene = [n(&g["scene_box"][0]), n(&g["scene_box"][1]), n(&g["scene_box"][2]), n(&g["scene_box"][3])];
    let px = |p: [f32; 2]| [origin[0] + p[0] / upp, origin[1] + p[1] / upp];
    let inside = |q: [f32; 2]| scene[2] <= 0.0 || (q[0] >= scene[0] && q[1] >= scene[1] && q[0] <= scene[0] + scene[2] && q[1] <= scene[1] + scene[3]);
    let file = std::path::Path::new(out);
    let mut c = crate::ai_pics::Canvas::load(file).map_err(|e| json!({"error": e, "fix": "take the picture again"}))?;
    let dot = |c: &mut crate::ai_pics::Canvas, p: [f32; 2], r: f32, colour: [u8; 3]| {
        if inside(px(p)) {
            c.disc(px(p), r, colour, 0.95);
        }
    };
    for (at, class) in &m.spots {
        dot(&mut c, *at, 2.5, class_mark(*class));
    }
    let line = |c: &mut crate::ai_pics::Canvas, a: [f32; 2], b: [f32; 2], w: f32, colour: [u8; 3]| {
        if inside(px(a)) && inside(px(b)) {
            c.line(px(a), px(b), w, colour, 0.95);
        }
    };
    for run in &m.runs {
        for (i, p) in run.iter().enumerate() {
            let next = run.iter().enumerate().filter(|(j, _)| *j != i).min_by(|a, b| (a.1[0] - p[0]).hypot(a.1[1] - p[1]).total_cmp(&(b.1[0] - p[0]).hypot(b.1[1] - p[1])));
            if let Some((_, q)) = next {
                line(&mut c, *p, *q, 2.0, MARK_RUN);
            }
        }
    }
    for h in &m.buildings {
        let k = ls::corners_of(&h.rect);
        for i in 0..4 {
            line(&mut c, k[i], k[(i + 1) % 4], 2.5, MARK_HOUSE);
        }
        for (d, _) in &h.doors {
            dot(&mut c, *d, 5.0, MARK_DOOR);
        }
    }
    c.save(file).map_err(|e| json!({"error": e, "fix": "check the folder the picture goes in"}))?;
    Ok(shot)
}

/// `--level-style PACK [again] [--picture OUT.png [area X0 Z0 X1 Z1]]` (`world_style`): the style's lines, then
/// `{"summary": true, "ok", "style", "classes", "kinds", "kept", "file"}` (with a picture "picture", "picture_file" and
/// "grid"); or `{"error", "fix"}` and the summary.
pub(crate) fn style(pack: u32, again: bool, pic: Option<&str>, area: Option<[f32; 4]>) -> Vec<J> {
    // With a picture it is measured again: the buildings and runs it draws aren't kept.
    let got = match pic {
        None => style_of(pack, again).map(|x| (x, None)),
        Some(_) => measure(pack).map(|m| {
            let (lines, file) = keep_style(pack, &m);
            ((lines, false, file), Some(m))
        }),
    };
    match got {
        Ok(((mut lines, kept, file), m)) => {
            let classes = lines.iter().filter(|l| l.get("class").is_some() && l.get("thing").is_none()).count();
            let kinds = lines.iter().filter(|l| l.get("thing").is_some()).count();
            let mut s = json!({"summary": true, "ok": true, "style": pack, "classes": classes, "kinds": kinds, "kept": kept, "file": shown(&file)});
            if let (Some(m), Some(out)) = (m, pic) {
                match style_picture(pack, &m, out, area) {
                    Ok(shot) => {
                        s["picture"] = shot["picture"].clone();
                        s["picture_file"] = shot["file"].clone();
                        s["grid"] = shot["grid"].clone();
                    }
                    Err(e) => s["picture_error"] = e,
                }
            }
            lines.push(s);
            lines
        }
        Err(w) => vec![failure(w), json!({"summary": true, "ok": false, "style": pack})],
    }
}

// --- The world being dressed or looked at -----------------------------------------------------------------------------

/// The level's houses and plots as a layout's sketch makes them: a plot's painted ground (named "Plot N ground"), a
/// room's box round its walls' middles (its pieces named "Room N wall").
fn houses(e: &Edits) -> Vec<ls::House> {
    let mut out = Vec::new();
    let mut rooms: BTreeMap<String, (u32, [f32; 4])> = BTreeMap::new();
    for (id, p) in &e.pieces {
        let Some(n) = e.names.get(id) else { continue };
        match p {
            Piece::Paint(x) if n.starts_with("Plot ") => {
                out.push(ls::House { id: *id, name: n.trim_end_matches(" ground").to_string(), at: [x.place.at[0], x.place.at[2]], half: [0.5 * x.place.size[0].abs(), 0.5 * x.place.size[2].abs()], yaw: x.place.turn[0] });
            }
            _ if n.starts_with("Room ") && n.ends_with(" wall") => {
                let a = p.place().at;
                let room = n.trim_end_matches(" wall").to_string();
                let b = rooms.entry(room).or_insert((*id, [a[0], a[2], a[0], a[2]]));
                b.1 = [b.1[0].min(a[0]), b.1[1].min(a[2]), b.1[2].max(a[0]), b.1[3].max(a[2])];
            }
            _ => {}
        }
    }
    for (name, (id, b)) in rooms {
        out.push(ls::House { id, name, at: [0.5 * (b[0] + b[2]), 0.5 * (b[1] + b[3])], half: [0.5 * (b[2] - b[0]), 0.5 * (b[3] - b[1])], yaw: 0.0 });
    }
    out
}

fn house_rect(h: &ls::House) -> Rect {
    Rect { at: h.at, half: h.half, yaw: h.yaw }
}

/// The level's paths: id, curve on the ground and half width.
fn level_paths(e: &Edits) -> Vec<(u32, Vec<[f32; 2]>, f32)> {
    e.pieces.iter().filter_map(|(id, p)| if let Piece::Path(x) = p { Some((*id, x.curve(1.0).iter().map(|q| [q[0], q[2]]).collect::<Vec<_>>(), 0.5 * x.width)) } else { None }).collect()
}

/// The box round the level's pieces (paths by their curves), grown by `MARGIN`; None for a level with none.
fn pieces_box(e: &Edits) -> Option<[f32; 4]> {
    let mut b: Option<[f32; 4]> = None;
    let mut add = |x: f32, z: f32| {
        let v = b.get_or_insert([x, z, x, z]);
        *v = [v[0].min(x), v[1].min(z), v[2].max(x), v[3].max(z)];
    };
    for (id, p) in &e.pieces {
        match p {
            Piece::Path(x) => x.curve(2.0).iter().for_each(|q| add(q[0], q[2])),
            Piece::Plants(x) => x.plants(*id).iter().for_each(|(q, _, _)| add(q[0], q[2])),
            Piece::Paint(x) => {
                let pl = &x.place;
                add(pl.at[0] - 0.5 * pl.size[0].abs(), pl.at[2] - 0.5 * pl.size[2].abs());
                add(pl.at[0] + 0.5 * pl.size[0].abs(), pl.at[2] + 0.5 * pl.size[2].abs());
            }
            p if neopets_sim::level_place::stands(p) => {
                let a = p.place().at;
                add(a[0], a[2]);
            }
            _ => {}
        }
    }
    b.map(|v| [v[0] - MARGIN, v[1] - MARGIN, v[2] + MARGIN, v[3] + MARGIN])
}

fn area_of(v: &J) -> Result<Option<[f32; 4]>, Why> {
    match v {
        J::Null => Ok(None),
        _ => match v.as_array().map(|a| a.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect::<Vec<f32>>()).as_deref() {
            Some([a, b, c, d]) if a != c && b != d => Ok(Some([a.min(*c), b.min(*d), a.max(*c), b.max(*d)])),
            _ => Err(why(format!("\"area\": {v} isn't a box"), "give \"area\": [x0, z0, x1, z1]")),
        },
    }
}

// --- Dressing ---------------------------------------------------------------------------------------------------------

/// The keys `world_dress` and `--level-dress` take.
const DRESS_KEYS: [&str; 13] = ["world", "like", "area", "seed", "dry", "propose", "about", "density", "most", "again", "houses", "belt", "settings"];

/// A house put on an empty plot keeps this far in from the plot's edges at least (room for the things round it).
const HOUSE_MARGIN: f32 = 1.5;
/// A plot's fence stands this far in from its edge, with a gate this wide each side of its middle.
const FENCE_INSET: f32 = 0.4;
const GATE: f32 = 1.5;
/// A fence beside a path stands this far out from its edge.
const FENCE_OUT: f32 = 1.0;

/// A thing put down: its kind (into the style's kinds), place, yaw and scale.
struct Put {
    at: V3,
    yaw: f32,
    scale: f32,
}

/// How wide a kind's body is to other things (a solid-trunked tree's trunk, as the hero meets it).
fn body(k: &ls::KindStyle) -> f32 {
    match k.kind.what {
        What::Plants { key, .. } if solid_trunk(key) => 2.0 * TRUNK * neopets_sim::foliage::kind(key).map_or(1.0, |k| neopets_sim::foliage::scale_max(&k)),
        _ => k.kind.size.max(0.5),
    }
}

/// A thing's add operation at a place, turned by a yaw (a lamp isn't turned).
fn thing_op(what: &What, at: V3, yaw: f32) -> J {
    let mut op = thing_json(what);
    op["op"] = json!("add");
    op["at"] = json!([r2(at[0]), r2(at[1]), r2(at[2])]);
    if !matches!(what, What::Lamp { .. }) {
        op["turn"] = json!([r2(yaw), 0, 0]);
    }
    op
}

/// A building of the world being dressed, with its name (or what it is) and the piece it was found by.
struct Home {
    b: ls::Building,
    name: String,
    id: u32,
}

/// The buildings of the world being dressed: its rooms (a layout's, by their walls' names, their doors the points named
/// for them), and any piece the size of a house (a solid, a disc model or scenery, by the catalogue's sizes: at least
/// `BUILDING_SIDE.0` across each way and `HOUSE_HIGH` high) not inside one already; its door pieces given to the
/// nearest.
fn homes_of(e: &Edits, cat: &[String]) -> Vec<Home> {
    let mut out: Vec<Home> = Vec::new();
    let mut doors: Vec<[f32; 2]> = Vec::new();
    for h in houses(e).into_iter().filter(|h| h.name.starts_with("Room ")) {
        if let Some(p) = e.names.iter().find(|(_, n)| **n == h.name).and_then(|(id, _)| e.pieces.get(id)) {
            let a = p.place().at;
            doors.push([a[0], a[2]]);
        }
        out.push(Home { b: ls::Building { rect: house_rect(&h), doors: Vec::new() }, name: h.name, id: h.id });
    }
    let prints = neopets_sim::level_house::footprints(e, &mut |t| crate::level_interior::catalog_size(cat, t));
    for f in prints {
        if e.names.get(&f.id).is_some_and(|n| n.starts_with("Room ")) || f.size[0] < ls::BUILDING_SIDE.0 || f.size[2] < ls::BUILDING_SIDE.0 || f.size[1] < HOUSE_HIGH {
            continue;
        }
        let rect = Rect { at: [f.at[0], f.at[2]], half: [0.5 * f.size[0], 0.5 * f.size[2]], yaw: f.yaw };
        if out.iter().any(|h| h.b.rect.overlaps(&rect, -0.5)) {
            continue;
        }
        let name = e.names.get(&f.id).cloned().unwrap_or_else(|| format!("piece {}", f.id));
        out.push(Home { b: ls::Building { rect, doors: Vec::new() }, name, id: f.id });
    }
    for p in e.pieces.values() {
        if let Piece::Door(d) = p {
            doors.push([d.place.at[0], d.place.at[2]]);
        }
    }
    let mut bs: Vec<ls::Building> = out.iter().map(|h| h.b.clone()).collect();
    ls::give_doors(&mut bs, &doors, 3.5);
    for (h, b) in out.iter_mut().zip(bs) {
        h.b = b;
    }
    out
}

/// The dressing as it goes: its operations (and the answer each is of), its answers, what it has put down (where, and
/// how wide its body is), the rectangles it keeps clear and the buildings it dresses round.
struct Dressing {
    ops: Vec<J>,
    order_of_op: Vec<usize>,
    answers: Vec<J>,
    placed: Vec<([f32; 2], f32)>,
    keep_out: Vec<Rect>,
    homes: Vec<Home>,
    seed: u64,
}

impl Dressing {
    fn op(&mut self, k: usize, op: J) -> usize {
        self.ops.push(op);
        self.order_of_op.push(k);
        self.ops.len() - 1
    }

    /// Where a thing `size` across stands at about (x, z), within `jitter`: part 83's scatter of one, by its rules (kept
    /// out of the houses and plots, off the paths, away from what is down, on dry ground not too steep; a piece also by
    /// part 79's test of where a thing stands).
    fn try_at(&self, e: &Edits, lay: &mut WorldLay<'_>, x: f32, z: f32, size: f32, plants: bool, salt: u64) -> Option<V3> {
        let mut s = ll::Scatter::new(1, Area::Round { x, z, r: 0.3 });
        s.seed = self.seed.wrapping_mul(7_919).wrapping_add(salt);
        s.size = size;
        s.path_gap = 0.5;
        s.slope = Some(le::RAMP_LIMIT_DEGREES);
        s.keep_out = self.keep_out.clone();
        s.away = self.placed.iter().map(|(p, b)| (ll::From::Point(*p), 0.5 * (b + size))).collect();
        s.tries = Some(8);
        s.stand = !plants;
        ll::scatter(&s, e, lay).ok()?.spots.first().map(|p| p.at)
    }
}

/// A line's points every `step` along it (its first, then each `step` on, then its last).
fn resample(line: &[[f32; 2]], step: f32) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = line.first().copied().into_iter().collect();
    let mut left = step;
    for w in line.windows(2) {
        let (mut a, b) = (w[0], w[1]);
        let mut d = (b[0] - a[0]).hypot(b[1] - a[1]);
        while d >= left {
            let t = left / d;
            a = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            out.push(a);
            d -= left;
            left = step;
        }
        left -= d;
    }
    if let (Some(l), Some(o)) = (line.last(), out.last()) {
        if (l[0] - o[0]).hypot(l[1] - o[1]) > 0.5 * step {
            out.push(*l);
        }
    }
    out
}

/// A line moved sideways by `by` (to one side as it runs; to the other when below 0).
fn offset(line: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    (0..line.len())
        .map(|i| {
            let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
            let n = [(b[1] - a[1]) / l, -(b[0] - a[0]) / l];
            [line[i][0] + n[0] * by, line[i][1] + n[1] * by]
        })
        .collect()
}

/// Houses on the empty plots (no building on them), each a room of a building kit (part 56; the wall, floor and roof of
/// the world's own rooms when it has some, else the style's world's own kit when the catalogue has one, else the first
/// it has) the size of the style's buildings held inside its plot, its
/// door to the plot's front, named "Room N" as a layout names its rooms.
#[allow(clippy::too_many_arguments)]
fn dress_houses(d: &mut Dressing, e: &Edits, w: &World, style: &ls::Style, like: u32, world: u32, plots: &[ls::House], cat: &[String]) {
    let empty: Vec<&ls::House> = plots.iter().filter(|p| !d.homes.iter().any(|h| h.b.rect.overlaps(&house_rect(p), -0.5))).collect();
    if empty.is_empty() || style.houses.count == 0 {
        return;
    }
    // Round 3: the style world's own buildings copied whole onto the plots (its tents and cottages as they stand
    // there); a kit house only where it has none to copy.
    if !style.copies.is_empty() {
        copy_houses(d, e, w, style, like, &empty);
        return;
    }
    // The kit of the world's own rooms (their wall, floor and roof pieces), else the style's world's, else the first.
    let part_of = |role: &str| {
        e.names.iter().filter(|(_, n)| n.starts_with("Room ") && n.ends_with(role)).find_map(|(id, _)| match e.pieces.get(id) {
            Some(Piece::Added(a)) if matches!(a.thing, Thing::Scenery { .. } | Thing::Model { .. }) => Some(ll::KitPart { thing: a.thing.clone(), size: crate::level_interior::catalog_size(cat, &a.thing)? }),
            _ => None,
        })
    };
    let own = part_of(" wall").map(|wall| ll::Kit { wall, floor: part_of(" floor"), roof: part_of(" roof") });
    let Some(kit) = own.or_else(|| super::layout::kit_of(cat, Some(&json!(like))).ok()).or_else(|| super::layout::kit_of(cat, None).ok()) else {
        let k = d.answers.len();
        d.answers.push(json!({"order": k, "houses": 0, "note": "the catalogue has no building kit for the houses (--level-catalog makes it)"}));
        return;
    };
    let mut room = e.names.values().filter_map(|n| n.strip_prefix("Room ")?.split_whitespace().next()?.parse::<usize>().ok()).max().unwrap_or(0) + 1;
    let margin = HOUSE_MARGIN;
    for p in empty {
        let Some((rect, side)) = ls::plot_house(p, style.houses.size, margin) else { continue };
        let r = ll::Room { rect, door: Some((side, None)) };
        let door = ll::door_side(&r, &[]);
        let mid = [0.5 * (rect[0] + rect[2]), 0.5 * (rect[1] + rect[3])];
        let y = query::floor_under(w, [mid[0], query::TOP, mid[1]]).map_or(0.0, |f| f.y);
        let name = format!("Room {room}");
        room += 1;
        let k = d.answers.len();
        let mut ids = Vec::new();
        let mut door_at = None;
        for (role, l) in ll::room_lines(&r, door, &kit, y, kit.roof.is_some()) {
            let n = if role == ll::Role::Door {
                door_at = l.split_whitespace().skip(3).take(3).map(|x| x.parse::<f32>().ok()).collect::<Option<Vec<f32>>>();
                name.clone()
            } else {
                format!("{name} {}", role.word())
            };
            ids.push(d.op(k, json!({"op": "add", "line": format!("{l}\nname _ {}", neopets_sim::level_ops::quote(&n))})));
        }
        let house = Rect::corners(rect[0], rect[1], rect[2], rect[3]);
        let mut b = ls::Building { rect: house, doors: Vec::new() };
        if let Some(at) = &door_at {
            ls::give_doors(std::slice::from_mut(&mut b), &[[at[0], at[2]]], 3.5);
        }
        d.keep_out.push(Rect { half: [house.half[0] + 0.3, house.half[1] + 0.3], ..house });
        let door_said = door_at.as_ref().map_or(String::new(), |a| format!("{} {} {}", ll::num(a[0]), ll::num(a[1]), ll::num(a[2])));
        d.answers.push(json!({
            "order": k, "house": name, "on": format!("{} (piece {})", p.name, p.id), "box": rect.map(r2), "size": [r2(rect[2] - rect[0]), r2(rect[3] - rect[1])],
            "door": side.word(), "door_at": door_at.map(|a| at([a[0], a[1], a[2]])), "kit": kit.wall.words(), "ops": ids,
            "interior": format!("to go in: a door piece in its doorway (door _ go {world} 0 at {door_said} size 3 4 1, turned to face out), then --level-interior {world} DOOR (part 104)"),
        }));
        d.homes.push(Home { b, name, id: 0 });
    }
}

/// Round 3: the style world's buildings copied whole onto the empty plots: on each, the copy that fits it used least so
/// far, turned square with it and shrunk no more than it must (`ls::copy_for`, `HOUSE_MARGIN` in from its edges), as a
/// copy of the style world's scene round the building's middle (`scenery PACK near X Z R`: its walls, roof, the ground
/// it stands on, its ropes and pegs), solid by its box. Its footprint is kept clear and dressed round as a house. A plot
/// none fits stays empty (said in its answer).
fn copy_houses(d: &mut Dressing, e: &Edits, w: &World, style: &ls::Style, like: u32, empty: &[&ls::House]) {
    let mut used = vec![0usize; style.copies.len()];
    let mut n = e.names.values().filter_map(|n| n.strip_prefix("House ")?.parse::<usize>().ok()).max().unwrap_or(0) + 1;
    for p in empty {
        let k = d.answers.len();
        let Some((i, turn, size)) = ls::copy_for(&style.copies, p, HOUSE_MARGIN, &used) else {
            d.answers.push(json!({"order": k, "houses": 0, "on": format!("{} (piece {})", p.name, p.id), "note": format!("none of world {like}'s {} buildings fits this plot even at {}% of its size: make the plot bigger", style.copies.len(), (ls::COPY_LEAST * 100.0).round())}));
            continue;
        };
        used[i] += 1;
        let c = style.copies[i];
        let y = query::floor_under(w, [p.at[0], query::TOP, p.at[1]]).map_or(0.0, |f| f.y);
        let name = format!("House {n}");
        n += 1;
        let line = format!(
            "add _ scenery {like} near {} {} {} walls {} {} {} at {} {} {} turn {} 0 0 size {s} {s} {s}\nname _ {}",
            ll::num(c.rect.at[0]),
            ll::num(c.rect.at[1]),
            ll::num(c.reach),
            ll::num(2.0 * c.rect.half[0]),
            ll::num(2.0 * c.rect.half[1]),
            ll::num(c.rect.yaw),
            ll::num(p.at[0]),
            ll::num(y),
            ll::num(p.at[1]),
            ll::num(turn),
            neopets_sim::level_ops::quote(&name),
            s = ll::num(size)
        );
        let id = d.op(k, json!({"op": "add", "line": line}));
        let house = Rect { at: p.at, half: [c.rect.half[0] * size, c.rect.half[1] * size], yaw: c.rect.yaw + turn };
        // Solid by the building's own box (its footprint, as high as its pieces reach), not by its ropes and ground.
        let high = (if c.high > 0.0 { c.high } else { COPY_SOLID_HIGH }).min(COPY_SOLID_MOST) * size;
        let solid = format!(
            "solid _ box at {} {} {} turn {} 0 0 size {} {} {} invisible\nname _ {}",
            ll::num(house.at[0]),
            ll::num(y),
            ll::num(house.at[1]),
            ll::num(house.yaw),
            ll::num(2.0 * house.half[0]),
            ll::num(high),
            ll::num(2.0 * house.half[1]),
            neopets_sim::level_ops::quote(&format!("{name} walls"))
        );
        let walls = d.op(k, json!({"op": "add", "line": solid}));
        d.keep_out.push(Rect { half: [house.half[0] + 0.3, house.half[1] + 0.3], ..house });
        d.answers.push(json!({
            "order": k, "house": name, "on": format!("{} (piece {})", p.name, p.id), "copy": format!("world {like}'s building at {} {}", ll::num(c.rect.at[0]), ll::num(c.rect.at[1])),
            "reach": r2(c.reach), "size": r2(size), "turn": r2(turn), "footprint": [r2(2.0 * house.half[0]), r2(2.0 * house.half[1])], "high": r2(high), "ops": [id, walls],
        }));
        d.homes.push(Home { b: ls::Building { rect: house, doors: Vec::new() }, name, id: 0 });
    }
}

/// A belt of trees starts this far past the place's box, in this many rows, its trees this far apart at the least and
/// the most (the style's own trees' middle spacing, kept to these), each moved by up to this share of it.
const BELT_OUT: f32 = 6.0;
const BELT_ROWS: usize = 3;
const BELT_APART: (f32, f32) = (4.0, 9.0);
const BELT_JITTER: f32 = 0.35;

/// Round 3: a belt of the style world's commonest tree (foliage) round the place, as the game's villages stand in a
/// wood (this build's own rule): `BELT_ROWS` rows from `BELT_OUT` past the box `bounds`, the trees as far apart as the
/// style's own; off the paths (a gap where each one leaves), clear of the doors, the hero's start, the houses and plots,
/// what is down already and water, on ground not too steep. Whether any were planted.
fn dress_belt(d: &mut Dressing, e: &Edits, w: &World, style: &ls::Style, bounds: [f32; 4], paths: &[(u32, Vec<[f32; 2]>, f32)]) -> bool {
    let Some(tree) = style.kinds.iter().filter(|k| k.kind.class == Class::Tree && matches!(k.kind.what, What::Plants { .. })).max_by_key(|k| k.count) else {
        return false;
    };
    let What::Plants { pack, key } = tree.kind.what else { return false };
    let apart = tree.apart.map_or(BELT_APART.1, |a| a.middle).clamp(BELT_APART.0, BELT_APART.1);
    let doors: Vec<[f32; 2]> = e.pieces.values().filter_map(|p| if let Piece::Door(dr) = p { Some([dr.place.at[0], dr.place.at[2]]) } else { None }).collect();
    let start = e.start.map(|s| [s.at[0], s.at[2]]);
    let keep_out = d.keep_out.clone();
    let placed = d.placed.clone();
    let mut keep = |x: f32, z: f32| {
        if paths.iter().any(|(_, c, half)| polyline_near(c, x, z).is_some_and(|(far, _)| far <= half + 2.5)) {
            return false;
        }
        if doors.iter().any(|q| (q[0] - x).hypot(q[1] - z) < 6.0) || start.is_some_and(|q| (q[0] - x).hypot(q[1] - z) < 8.0) {
            return false;
        }
        if keep_out.iter().any(|r| r.distance(x, z) <= 1.0) || placed.iter().any(|(q, b)| (q[0] - x).hypot(q[1] - z) < 0.5 * b + 1.5) {
            return false;
        }
        query::floor_under(w, [x, query::TOP, z]).is_some_and(|f| f.water.is_none() && f.slope <= 30.0)
    };
    let spots = ls::belt(bounds, BELT_OUT, apart, BELT_ROWS, BELT_JITTER, d.seed, &mut keep);
    if spots.is_empty() {
        return false;
    }
    let (s0, top) = neopets_sim::foliage::kind(key).map_or((1.0, 1.0), |f| (f.s0.min(neopets_sim::foliage::scale_max(&f)), neopets_sim::foliage::scale_max(&f)));
    let got: Vec<Put> = spots
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let h = fnv(&(d.seed ^ (i as u64).wrapping_mul(0x51_7cc1_b727_220a)).to_le_bytes());
            let y = query::floor_under(w, [p[0], query::TOP, p[1]]).map_or(0.0, |f| f.y);
            Put { at: [p[0], y, p[1]], yaw: (h % 360) as f32 - 180.0, scale: s0 + (top - s0) * ((h >> 16) % 1000) as f32 / 1000.0 }
        })
        .collect();
    let k = d.answers.len();
    let op = d.op(k, plants_op(pack, key, &got));
    d.answers.push(json!({
        "order": k, "thing": thing_json(&tree.kind.what), "name": tree.kind.name, "class": tree.kind.class.word(), "where": format!("a belt of {BELT_ROWS} rows round the place, from {BELT_OUT} past it"),
        "asked": got.len(), "placed": got.len(), "apart": r2(apart), "turned": "random", "ops": [op],
    }));
    d.placed.extend(got.iter().map(|p| ([p.at[0], p.at[2]], body(tree))));
    true
}

/// Round 3: the style world's sky, haze, character lights and music for the world being dressed, each where the world
/// still has the default (sky dome 1, no haze, no character lights, the game's music) and the catalogue has it for the
/// style world (its music: the first of the catalogue's music lines named for the style world). What was set.
fn dress_settings(d: &mut Dressing, e: &Edits, cat: &[String], like: u32, name: Option<&str>) -> Vec<String> {
    let level = e.level.clone().unwrap_or_default();
    let has = |kind: &str| cat.iter().any(|l| l.strip_prefix(kind).and_then(|r| r.strip_prefix(' ')).and_then(|r| r.split_whitespace().next()) == Some(like.to_string().as_str()));
    let mut set = Vec::new();
    if level.sky <= 1 && has("sky") {
        set.push(("sky", like.to_string()));
    }
    if level.haze.is_none() && has("haze") {
        set.push(("haze", like.to_string()));
    }
    if level.light.is_none() && has("light") {
        set.push(("light", like.to_string()));
    }
    if level.music.is_none() {
        let named = name.map(|n| format!("({n})"));
        if let Some(key) = named.and_then(|n| cat.iter().find_map(|l| l.strip_prefix("music ").filter(|r| r.ends_with(&n)).and_then(|r| r.split_whitespace().next()?.parse::<i32>().ok()))) {
            set.push(("music", key.to_string()));
        }
    }
    if set.is_empty() {
        return Vec::new();
    }
    let k = d.answers.len();
    let ops: Vec<usize> = set.iter().map(|(f, v)| d.op(k, json!({"op": "set", "field": f, "value": v}))).collect();
    let said: Vec<String> = set.iter().map(|(f, v)| format!("{f} {v}")).collect();
    d.answers.push(json!({"order": k, "settings": said, "from": like, "ops": ops}));
    said
}

/// The style's fences laid in runs, end to end and turned along them: round the plots' edges (a gate at each one's
/// front, or before its house's door; gaps where a path crosses) as many as the style's runs by its buildings have, and
/// beside the paths as many as its runs by its paths have; all of them as many as its fences' density gives. Whether any
/// were laid.
#[allow(clippy::too_many_arguments)]
fn dress_fences(d: &mut Dressing, e: &Edits, lay: &mut WorldLay<'_>, style: &ls::Style, plots: &[ls::House], paths: &[(u32, Vec<[f32; 2]>, f32)], basis: f32, density: f32) -> bool {
    let f = style.fences;
    let Some((fi, fk)) = style.kinds.iter().enumerate().filter(|(_, k)| k.kind.class == Class::Fence).max_by_key(|(_, k)| k.count) else { return false };
    let Some(class) = style.class(Class::Fence) else { return false };
    if f.runs == 0 || f.house + f.path <= 0.0 {
        return false;
    }
    let budget = (class.per_1000 * basis / 1000.0 * density.max(0.0)).round() as usize;
    if budget < 4 {
        return false;
    }
    let length = fk.kind.size.max(0.5);
    let step = length * if f.step > 0.0 { f.step.clamp(0.7, 1.5) } else { 1.0 };
    let by_plots = (budget as f32 * f.house / (f.house + f.path)).round() as usize;
    let by_paths = budget - by_plots.min(budget);
    let clear = |d: &Dressing, p: [f32; 2], skip_plots: bool| {
        !paths.iter().any(|(_, c, half)| polyline_near(c, p[0], p[1]).is_some_and(|(x, _)| x < half + 0.6 + 0.5 * step))
            && !d.homes.iter().any(|h| ls::signed_distance(&h.b.rect, p) < 0.5 || h.b.doors.iter().any(|(q, _)| (q[0] - p[0]).hypot(q[1] - p[1]) < ls::DOOR_NEAR))
            && (!skip_plots || !plots.iter().any(|pl| house_rect(pl).distance(p[0], p[1]) <= 0.5))
    };
    // Each piece named for what it fences ("Plot N fence"), as a layout names its rooms' walls: the looks check leaves
    // its runs out of the grid rows it finds.
    let put = |d: &mut Dressing, lay: &mut WorldLay<'_>, k: usize, pieces: Vec<([f32; 2], f32)>, name: &str| -> usize {
        let mut n = 0;
        for (p, yaw) in pieces {
            let Some(c) = lay.cell(p[0], p[1], 1.0e4) else { continue };
            if !c.walk || c.wading || c.slope > le::RAMP_LIMIT_DEGREES || lay.placing().stand(e, p[0], p[1], c.y, 0.5).is_err() {
                continue;
            }
            if d.placed.iter().any(|(q, b)| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.5 * (b + 0.5)) {
                continue;
            }
            let mut op = thing_op(&fk.kind.what, [p[0], c.y, p[1]], yaw);
            op["name"] = json!(name);
            d.op(k, op);
            d.placed.push((p, 0.5));
            n += 1;
        }
        n
    };
    let mut laid = false;
    // Round the plots.
    if by_plots > 0 {
        let k = d.answers.len();
        let (first, mut n, mut fenced, mut asked) = (d.ops.len(), 0, 0, 0);
        for pl in plots {
            if asked >= by_plots {
                break;
            }
            let r = house_rect(pl);
            let front = ls::facing(pl.yaw);
            let mid = [pl.at[0] + front[0] * (pl.half[1] - FENCE_INSET), pl.at[1] + front[1] * (pl.half[1] - FENCE_INSET)];
            // The gate before the door of a house on the plot, else in the middle of its front.
            let gate = d.homes.iter().filter(|h| h.b.rect.overlaps(&r, -0.5)).flat_map(|h| h.b.doors.iter()).map(|(q, _)| *q).min_by(|a, b| (a[0] - mid[0]).hypot(a[1] - mid[1]).total_cmp(&(b[0] - mid[0]).hypot(b[1] - mid[1])));
            let gate = gate.map_or(mid, |q| {
                let (s, _, _, _) = ls::on_outline(&Rect { half: [pl.half[0] - FENCE_INSET, pl.half[1] - FENCE_INSET], ..r }, q);
                s
            });
            let pieces: Vec<([f32; 2], f32)> = ls::lay_run(&ls::outline(&r, FENCE_INSET), step, fk.kind.long_x, &[(gate, GATE)]).into_iter().filter(|(p, _)| clear(d, *p, false)).collect();
            if pieces.is_empty() {
                continue;
            }
            asked += pieces.len();
            n += put(d, lay, k, pieces, &format!("{} fence", pl.name));
            fenced += 1;
        }
        if n > 0 {
            laid = true;
            d.answers.push(json!({
                "order": k, "thing": thing_json(&fk.kind.what), "name": fk.kind.name, "class": "fence", "where": format!("round the edges of {fenced} plots (a gate at each one's front, gaps where paths cross)"),
                "asked": asked, "placed": n, "apart": r2(step), "turned": "along", "kind": fi, "ops": (first..d.ops.len()).collect::<Vec<_>>(),
            }));
        }
    }
    // Beside the paths, longest first, one side each in turn.
    if by_paths > 0 && !paths.is_empty() {
        let k = d.answers.len();
        let (first, mut n, mut sides, mut asked) = (d.ops.len(), 0, 0, 0);
        let mut order: Vec<&(u32, Vec<[f32; 2]>, f32)> = paths.iter().collect();
        order.sort_by(|a, b| polyline_length(&b.1).total_cmp(&polyline_length(&a.1)));
        for (i, (id, c, half)) in order.iter().enumerate() {
            if asked >= by_paths {
                break;
            }
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let line = resample(&offset(c, side * (half + FENCE_OUT + 0.25)), step);
            let mut pieces: Vec<([f32; 2], f32)> = ls::lay_run(&line, step, fk.kind.long_x, &[]).into_iter().filter(|(p, _)| clear(d, *p, true)).collect();
            pieces.truncate(by_paths - asked);
            if pieces.is_empty() {
                continue;
            }
            asked += pieces.len();
            n += put(d, lay, k, pieces, &format!("{} fence", e.names.get(id).cloned().unwrap_or_else(|| format!("Path {id}"))));
            sides += 1;
        }
        if n > 0 {
            laid = true;
            d.answers.push(json!({
                "order": k, "thing": thing_json(&fk.kind.what), "name": fk.kind.name, "class": "fence", "where": format!("beside {sides} paths (one side each, gaps at doors, plots and crossing paths)"),
                "asked": asked, "placed": n, "apart": r2(step), "turned": "along", "kind": fi, "ops": (first..d.ops.len()).collect::<Vec<_>>(),
            }));
        }
    }
    laid
}

/// The style's groups round each building: by its doors, at its corners and along its walls as the style's buildings
/// have them (`level_style::group_spots`), each group of the style's kinds round buildings (as many of the group's
/// first kind as the style's groups have of theirs), side by side against the wall. Whether any went down.
fn dress_groups(d: &mut Dressing, e: &Edits, lay: &mut WorldLay<'_>, style: &ls::Style, density: f32, inside: &dyn Fn(f32, f32) -> bool) -> bool {
    let g = &style.groups;
    if g.buildings == 0 || g.kinds.is_empty() || d.homes.is_empty() {
        return false;
    }
    let total: f32 = g.kinds.iter().map(|(_, n)| *n as f32).sum();
    let mut rng = ll::Stream::new(d.seed ^ 0x6b75_6d70);
    let pick = |rng: &mut ll::Stream| {
        let mut t = rng.unit() * total;
        for (k, n) in &g.kinds {
            t -= *n as f32;
            if t <= 0.0 {
                return *k;
            }
        }
        g.kinds[0].0
    };
    let homes: Vec<(ls::Building, String, u32)> = d.homes.iter().filter(|h| inside(h.b.rect.at[0], h.b.rect.at[1])).map(|h| (h.b.clone(), h.name.clone(), h.id)).collect();
    let mut any = false;
    for (hi, (b, name, id)) in homes.iter().enumerate() {
        let spots = ls::group_spots(b, g, density, &mut rng);
        if spots.is_empty() {
            continue;
        }
        let k = d.answers.len();
        let first = d.ops.len();
        let (mut asked, mut got) = (0, 0);
        let mut plants: BTreeMap<usize, Vec<Put>> = BTreeMap::new();
        let mut names: std::collections::BTreeSet<String> = Default::default();
        let mut at: BTreeMap<&'static str, usize> = BTreeMap::new();
        for (si, s) in spots.iter().enumerate() {
            let n = if rng.unit() < g.single { 1 } else { ((g.size.max(2.0) + rng.unit() * 2.0 - 1.0).round() as usize).clamp(2, 6) };
            let lead = pick(&mut rng);
            let kinds: Vec<usize> = (0..n).map(|j| if j == 0 || rng.unit() < g.same { lead } else { pick(&mut rng) }).collect();
            let sizes: Vec<f32> = kinds.iter().map(|&q| style.kinds[q].kind.size.clamp(0.4, 3.0)).collect();
            let mut down = 0;
            for (j, ((p, yaw), q)) in ls::members(s, &sizes, g.gap).into_iter().zip(&kinds).enumerate() {
                asked += 1;
                let ks = &style.kinds[*q];
                let is_plant = matches!(ks.kind.what, What::Plants { .. });
                let salt = ((hi as u64) << 20) | ((si as u64) << 8) | j as u64;
                let Some(spot) = d.try_at(e, lay, p[0], p[1], sizes[j], is_plant, salt) else { continue };
                let yaw = if ks.turn.is_some_and(|t| t.word() == "random") { (rng.unit() * 360.0 - 180.0).round() } else { yaw };
                d.placed.push(([spot[0], spot[2]], sizes[j]));
                names.insert(ks.kind.name.clone());
                if is_plant {
                    let scale = match ks.kind.what {
                        What::Plants { key, .. } => neopets_sim::foliage::kind(key).map_or(1.0, |f| 0.5 * (f.s0 + neopets_sim::foliage::scale_max(&f))),
                        _ => 1.0,
                    };
                    plants.entry(*q).or_default().push(Put { at: spot, yaw, scale });
                } else {
                    d.op(k, thing_op(&ks.kind.what, spot, yaw));
                }
                got += 1;
                down += 1;
            }
            if down > 0 {
                *at.entry(s.place).or_default() += 1;
            }
        }
        for (q, list) in plants {
            if let What::Plants { pack, key } = style.kinds[q].kind.what {
                d.op(k, plants_op(pack, key, &list));
            }
        }
        if got == 0 {
            continue;
        }
        any = true;
        let said: Vec<String> = [("door", "by its doors"), ("corner", "at its corners"), ("wall", "along its walls")].iter().filter_map(|(p, w)| at.get(p).map(|n| format!("{n} {w}"))).collect();
        let what = if *id == 0 { name.clone() } else { format!("{name} (piece {id})") };
        d.answers.push(json!({
            "order": k, "where": format!("round {what}: {}", said.join(", ")), "groups": at.values().sum::<usize>(), "asked": asked, "placed": got,
            "things": names.into_iter().collect::<Vec<_>>(), "ops": (first..d.ops.len()).collect::<Vec<_>>(),
        }));
    }
    any
}

/// `--level-dress` and `world_dress`: one of the user's worlds dressed like disc world `like`. First a house on each of
/// its empty plots (unless `"houses": false`), then the style's fences in runs round the plots and beside the paths,
/// then groups of things round each building (by its doors, at its corners, along its walls), then the rest of the
/// style's kinds by `level_style::orders` (scattered by part 83's rules), then a plant in each bare patch left. Its
/// answers: one for each house (`{"order", "house", "on", "box", "size", "door", "door_at", "kit", "interior", "ops",
/// "ids"}`), each run of fences and each order (`{"order", "thing", "name", "class", "where", "asked", "placed",
/// "turned", "ops", "ids"}`), each building's groups (`{"order", "where", "groups", "asked", "placed", "things", "ops",
/// "ids"}`), what the batch said when it failed, then the batch's summary with "like", "dressed" (how many things),
/// "houses", "orders", "area", "open" (square units of open ground dressed) and "basis" (what the densities are of).
pub(crate) fn dress(input: &J) -> Vec<J> {
    let fail = |w: Why, world: Option<u32>| vec![failure(w), json!({"summary": true, "ok": false, "world": world, "written": false})];
    let J::Object(m) = input else { return fail(why("the dressing isn't an object", "give {\"world\": W, \"like\": PACK}"), None) };
    if let Some(k) = m.keys().find(|k| !DRESS_KEYS.contains(&k.as_str())) {
        return fail(why(format!("a dressing has no \"{k}\""), format!("a dressing takes {}", DRESS_KEYS.join(", "))), None);
    }
    let u = |k: &str| input.get(k).and_then(J::as_u64).and_then(|v| u32::try_from(v).ok());
    let Some(world) = u("world") else { return fail(why("a dressing needs \"world\"", "give \"world\": one of the user's worlds (91000 to 91999)"), None) };
    let Some(like) = u("like") else { return fail(why("a dressing needs \"like\"", "give \"like\": a disc world's pack whose style it takes (Meridell Village is 1023)"), Some(world)) };
    if !super::quests::is_user_world(world) {
        return fail(why(format!("world {world} isn't one of the user's (91000 to 91999)"), "dress one of the user's worlds (--level-new \"NAME\" makes one)"), Some(world));
    }
    if world == super::race::RACE_WORLD {
        return fail(why("the Whinny races' racetrack is built in code", "change it in the editor"), Some(world));
    }
    if received().is_some() {
        return fail(why("this computer is in the host's game, whose levels are the host's", "dress the world on the host's computer"), Some(world));
    }
    if !path(world).exists() {
        return fail(why(format!("world {world} has no level file ({})", shown(&path(world))), "--level-new \"NAME\" makes one"), Some(world));
    }
    let area = match area_of(input.get("area").unwrap_or(&J::Null)) {
        Ok(a) => a,
        Err(w) => return fail(w, Some(world)),
    };
    let seed = input.get("seed").and_then(J::as_u64).unwrap_or(1);
    let dry = input.get("dry").and_then(J::as_bool).unwrap_or(false);
    let propose = input.get("propose").and_then(J::as_bool).unwrap_or(false);
    let put_houses = input.get("houses").and_then(J::as_bool).unwrap_or(true);
    let put_belt = input.get("belt").and_then(J::as_bool).unwrap_or(true);
    let put_settings = input.get("settings").and_then(J::as_bool).unwrap_or(true);
    let density = input.get("density").and_then(J::as_f64).map_or(1.0, |d| d as f32).clamp(0.05, 4.0);
    let most = input.get("most").and_then(J::as_u64).map_or(ls::DRESS_MOST, |n| (n as usize).clamp(1, ls::DRESS_MOST));
    let (style, like_name) = match style_of(like, input.get("again").and_then(J::as_bool).unwrap_or(false)) {
        Ok((lines, _, _)) => match style_from(&lines) {
            Some(s) => (s, lines.iter().find_map(|l| l.get("style").and(l.get("world")).and_then(J::as_str).map(str::to_string))),
            None => return fail(why(format!("world {like}'s style couldn't be read back"), "measure it again: --level-style PACK again"), Some(world)),
        },
        Err(w) => return fail(w, Some(world)),
    };
    let scene = match query::load(world) {
        Ok(s) => s,
        Err(e) => return fail(why(e["error"].as_str().unwrap_or("").to_string(), e["fix"].as_str().unwrap_or("").to_string()), Some(world)),
    };
    let e = &scene.edits;
    let Some(bounds) = area.or_else(|| pieces_box(e)) else {
        return fail(why(format!("world {world} has nothing in it to dress round"), "give \"area\": [x0, z0, x1, z1] (or lay the place out first: --level-layout)"), Some(world));
    };
    let cat = crate::level_tools::catalog_lines().unwrap_or_default();
    let homes = houses(e);
    // With an "area", only the plots and buildings standing in it are dressed (the town's plots aren't a farm's; the
    // user's report, 2026-12-12: a dressing of a town's area put houses on the farm plots past it too).
    let inside = |x: f32, z: f32| area.map_or(true, |a| x >= a[0] && x <= a[2] && z >= a[1] && z <= a[3]);
    let plots: Vec<ls::House> = homes.iter().filter(|h| h.name.starts_with("Plot ") && inside(h.at[0], h.at[1])).cloned().collect();
    let paths = level_paths(e);
    let w = &scene.play.world;
    let mut d = Dressing { ops: Vec::new(), order_of_op: Vec::new(), answers: Vec::new(), placed: Vec::new(), keep_out: homes.iter().map(house_rect).collect(), homes: homes_of(e, &cat), seed };
    for h in &d.homes {
        if !d.keep_out.iter().any(|r| r.at == h.b.rect.at && r.half == h.b.rect.half) {
            let r = h.b.rect;
            d.keep_out.push(r);
        }
    }
    let keep_out = d.keep_out.clone();
    let off = |x: f32, z: f32| !keep_out.iter().any(|r| r.distance(x, z) <= 0.0) && !paths.iter().any(|(_, c, half)| polyline_near(c, x, z).is_some_and(|(far, _)| far <= half + 0.5));
    let grid = open_grid(w, bounds, &off);
    // What the densities are of: as the style's are, the ground within its reach of the place (its paths, houses, plots
    // and the things standing in it), paths, plots and houses too.
    let mut marks = dressing_points(e, &homes);
    for (_, c, _) in &paths {
        marks.extend(resample(c, 2.0));
    }
    let near = open_grid(w, bounds, &|x, z| marks.iter().any(|p| (p[0] - x).hypot(p[1] - z) <= DRESSED_NEAR));
    let basis = near.area().max(grid.area());
    let water = e.pieces.values().any(|p| matches!(p, Piece::Water(_))) || {
        let step = (grid.w / 12).max(1);
        (0..grid.h).step_by(step).any(|j| (0..grid.w).step_by(step).any(|i| {
            let m = grid.middle(i, j);
            query::floor_under(w, [m[0], query::TOP, m[1]]).is_some_and(|f| f.water.is_some())
        }))
    };
    let view = View::of(&scene.play);
    let mut lay = WorldLay::new(&view, e);
    // Round 3: the style world's sky, haze, lights and music where the world has the defaults.
    if put_settings {
        dress_settings(&mut d, e, &cat, like, like_name.as_deref());
    }
    // Houses on the empty plots, fences in runs, groups round the buildings, and (round 3) a belt of trees round it all.
    if put_houses {
        dress_houses(&mut d, e, w, &style, like, world, &plots, &cat);
    }
    let fenced = dress_fences(&mut d, e, &mut lay, &style, &plots, &paths, basis, density);
    let grouped = dress_groups(&mut d, e, &mut lay, &style, density, &inside);
    if put_belt && area.is_none() {
        dress_belt(&mut d, e, w, &style, bounds, &paths);
    }
    let target = ls::Target { area: basis, paths: paths.iter().map(|(id, c, _)| (*id, polyline_length(c))).collect(), houses: homes.clone(), water, grouped, fenced };
    let orders = ls::orders(&style, &target, density, most);
    if orders.is_empty() && d.ops.is_empty() {
        return fail(why(format!("world {like}'s style puts nothing on {:.0} square units of open ground", grid.area()), "give a bigger \"area\", a bigger \"density\", or a world with more dressing"), Some(world));
    }
    let keep_out = d.keep_out.clone();
    // Each order scattered by part 83's rules, kept apart from what was put down before.
    for o in orders.iter() {
        let k = d.answers.len();
        let ks = &style.kinds[o.kind];
        let plants = matches!(ks.kind.what, What::Plants { .. });
        let mine = body(ks);
        let base = |count: usize, area: Area, placed: &[([f32; 2], f32)]| {
            let mut s = ll::Scatter::new(count, area);
            s.seed = seed.wrapping_mul(1000).wrapping_add(k as u64);
            s.size = if plants && matches!(ks.kind.what, What::Plants { key, .. } if solid_trunk(key)) { mine.max(2.0 * (TRUNK + neopets_sim::contact::HERO_RADIUS)) } else { o.size };
            s.apart = o.apart;
            s.path_gap = 1.0;
            s.slope = Some((ks.slope[1] + 5.0).clamp(10.0, le::RAMP_LIMIT_DEGREES));
            s.keep_out = keep_out.clone();
            s.away = placed.iter().map(|(p, b)| (ll::From::Point(*p), 0.5 * (b + mine))).collect();
            s.turn = ll::Turn::Random;
            s.stand = !plants;
            if let What::Plants { key, .. } = ks.kind.what {
                if let Some(fk) = neopets_sim::foliage::kind(key) {
                    let top = neopets_sim::foliage::scale_max(&fk);
                    s.scale = Some((fk.s0.min(top), top));
                }
            }
            s
        };
        let grown = |b: [f32; 4], by: f32| Area::Box([(b[0] - by).max(bounds[0]), (b[1] - by).max(bounds[1]), (b[2] + by).min(bounds[2]), (b[3] + by).min(bounds[3])]);
        let mut runs: Vec<ll::Scatter> = Vec::new();
        match &o.rule {
            ls::Rule::Path(id) => {
                let Some((_, c, half)) = paths.iter().find(|p| p.0 == *id) else { continue };
                let pb = c.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
                let mut s = base(o.count, grown(pb, half + ls::NEAR_PATH + o.size), &d.placed);
                s.near = vec![(ll::From::Piece(*id), ls::NEAR_PATH)];
                runs.push(s);
            }
            ls::Rule::House(h) => {
                let Some(hs) = homes.get(*h) else { continue };
                let hb = [hs.at[0] - hs.half[0], hs.at[1] - hs.half[1], hs.at[0] + hs.half[0], hs.at[1] + hs.half[1]];
                let reach = ls::NEAR_WALL + 0.5 * o.size + 1.0;
                let mut s = base(o.count, grown(hb, reach), &d.placed);
                s.near = vec![(ll::From::Point(hs.at), hs.half[0].hypot(hs.half[1]) + reach)];
                runs.push(s);
            }
            ls::Rule::Water => {
                let mut s = base(o.count, Area::Box(bounds), &d.placed);
                s.water = Some(ll::WaterRule::Near(ls::NEAR_WATER));
                runs.push(s);
            }
            ls::Rule::Open => {
                // Scattered over the whole of the open ground: kept as far apart as a share of it each (half the side
                // of the square each would have), not only as the style's nearest.
                let mut s = base(o.count, Area::Box(bounds), &d.placed);
                s.apart = s.apart.max(0.5 * (grid.area() / o.count.max(1) as f32).sqrt());
                runs.push(s);
            }
            ls::Rule::Clumps { groups, radius } => {
                // The clumps' middles first (kept apart by their size), then each clump round its middle.
                let mut c = base(*groups, Area::Box(bounds), &d.placed);
                c.apart = 2.5 * radius;
                c.size = (*radius).max(c.size);
                c.stand = false;
                c.away = Vec::new();
                let mids = ll::scatter(&c, e, &mut lay).map(|g| g.spots).unwrap_or_default();
                let n = mids.len().max(1);
                for (g, m) in mids.iter().enumerate() {
                    let count = o.count / n + usize::from(g < o.count % n);
                    if count > 0 {
                        let mut s = base(count, Area::Round { x: m.at[0], z: m.at[2], r: *radius }, &d.placed);
                        s.seed = s.seed.wrapping_add(7919 * (g as u64 + 1));
                        runs.push(s);
                    }
                }
            }
        }
        let mut got: Vec<Put> = Vec::new();
        let mut refused: BTreeMap<&'static str, usize> = BTreeMap::new();
        for mut s in runs {
            s.away.extend(got.iter().map(|p| (ll::From::Point([p.at[0], p.at[2]]), mine)));
            match ll::scatter(&s, e, &mut lay) {
                Ok(out) => {
                    for (r, n) in out.refused {
                        *refused.entry(r).or_default() += n;
                    }
                    got.extend(out.spots.iter().map(|p| Put { at: p.at, yaw: p.yaw, scale: p.scale }));
                }
                Err(f) => {
                    d.answers.push(json!({"order": k, "error": f.error, "fix": f.fix}));
                }
            }
        }
        // Turned as the style's are.
        for p in &mut got {
            p.yaw = match (o.facing, &o.rule) {
                (ls::Facing::Along, ls::Rule::Path(id)) => paths.iter().find(|q| q.0 == *id).and_then(|(_, c, _)| polyline_near(c, p.at[0], p.at[2])).map_or(p.yaw, |(_, way)| {
                    let y = ls::yaw_toward(way);
                    if p.yaw.rem_euclid(360.0) < 180.0 { y } else { ls::yaw_toward([-way[0], -way[1]]) }
                }),
                (ls::Facing::Out, ls::Rule::House(h)) => homes.get(*h).map_or(p.yaw, |hs| ls::yaw_toward([p.at[0] - hs.at[0], p.at[2] - hs.at[1]])),
                (ls::Facing::Square, _) => ((p.yaw / 90.0).round() * 90.0 + 180.0).rem_euclid(360.0) - 180.0,
                _ => p.yaw,
            };
        }
        d.placed.extend(got.iter().map(|p| ([p.at[0], p.at[2]], mine)));
        let first_op = d.ops.len();
        if plants && !got.is_empty() {
            let What::Plants { pack, key } = ks.kind.what else { continue };
            d.op(k, plants_op(pack, key, &got));
        } else {
            let lift = match ks.kind.what {
                What::Lamp { .. } => {
                    if ks.lift > 0.5 {
                        ks.lift.min(8.0)
                    } else {
                        LAMP_LIFT
                    }
                }
                What::Model { .. } => ks.lift.clamp(-2.0, 4.0),
                _ => 0.0,
            };
            for p in &got {
                d.op(k, thing_op(&ks.kind.what, [p.at[0], p.at[1] + lift, p.at[2]], p.yaw));
            }
        }
        let mut a = json!({
            "order": k, "thing": thing_json(&ks.kind.what), "name": ks.kind.name, "class": ks.kind.class.word(), "where": o.rule.words(&target),
            "asked": o.count, "placed": got.len(), "apart": r2(o.apart), "turned": o.facing.word(), "ops": (first_op..d.ops.len()).collect::<Vec<_>>(),
        });
        if got.len() < o.count {
            a["short"] = json!(format!("only {} of {} found room by the rules (turned away: {})", got.len(), o.count, if refused.is_empty() { "none".to_string() } else { refused.iter().map(|(r, n)| format!("{n} by {r}")).collect::<Vec<_>>().join(", ") }));
        }
        d.answers.push(a);
    }
    // Then the bare patches left, in the style's terms (farther than its densities were measured within from
    // everything, as the looks check finds them): its commonest plant at the middle of each, until none is left.
    let fill = style.kinds.iter().filter(|k| k.kind.class == Class::Plant && matches!(k.kind.what, What::Plants { .. })).max_by_key(|k| k.count);
    if let Some(fk) = fill {
        let What::Plants { pack, key } = fk.kind.what else { unreachable!() };
        let mut pts = dressing_points(e, &homes);
        pts.extend(d.placed.iter().map(|(p, _)| *p));
        let scale = neopets_sim::foliage::kind(key).map_or(1.0, |f| 0.5 * (f.s0 + neopets_sim::foliage::scale_max(&f)));
        let mut got: Vec<Put> = Vec::new();
        for n in 0..FILL_MOST {
            let Some(p) = ls::bare(&grid, &pts, DRESSED_NEAR, BARE_LEAST.max(1.5 * DRESSED_NEAR * DRESSED_NEAR)).into_iter().next() else { break };
            if got.iter().any(|g| (g.at[0] - p.at[0]).hypot(g.at[2] - p.at[1]) < 0.5) {
                break;
            }
            let y = query::floor_under(w, [p.at[0], query::TOP, p.at[1]]).map_or(0.0, |f| f.y);
            let yaw = (fnv(&(seed ^ (n as u64 * 0x9e37_79b9)).to_le_bytes()) % 360) as f32 - 180.0;
            got.push(Put { at: [p.at[0], y, p.at[1]], yaw, scale });
            pts.push(p.at);
        }
        if !got.is_empty() {
            let k = d.answers.len();
            let op = d.ops.len();
            d.answers.push(json!({
                "order": k, "thing": thing_json(&fk.kind.what), "name": fk.kind.name, "class": fk.kind.class.word(), "where": "in the bare patches left",
                "asked": got.len(), "placed": got.len(), "apart": DRESSED_NEAR, "turned": "random", "ops": [op],
            }));
            d.op(k, plants_op(pack, key, &got));
        }
    }
    let dressed: u64 = d.answers.iter().filter(|a| a.get("house").is_none()).filter_map(|a| a.get("placed").and_then(J::as_u64)).sum();
    let houses_put = d.answers.iter().filter(|a| a.get("house").is_some()).count();
    let mut answers = std::mem::take(&mut d.answers);
    if d.ops.is_empty() {
        answers.extend(fail(why("nothing found room by the style's rules", "give a bigger \"area\", or clear some of it"), Some(world)));
        return answers;
    }
    // All of it through part 67's operations (all or none), or kept as a proposal, or tried without writing.
    // (No operation is placed by relation: each has its place from the scatter, so the batch needs no ground.)
    let batch = json!({"ops": d.ops});
    let about = input.get("about").and_then(J::as_str).map_or_else(|| format!("dressed like world {like}"), str::to_string);
    drop(lay);
    drop(view);
    let said = if propose {
        crate::proposal::propose(world, &batch, None, "dress", Some(&about), true)
    } else if dry {
        crate::level_op::place_ops(world, &batch, None)
    } else {
        crate::level_op::apply_ops_on(world, &batch, None)
    };
    let mut ids: BTreeMap<usize, Vec<J>> = BTreeMap::new();
    let mut summary = json!({"summary": true, "ok": false, "world": world});
    for (i, a) in said.into_iter().enumerate() {
        if a.get("summary").is_some() {
            summary = a;
            continue;
        }
        if let Some(id) = a.get("id") {
            ids.entry(d.order_of_op.get(i).copied().unwrap_or(0)).or_default().push(id.clone());
        }
        if a.get("error").is_some() {
            answers.push(a);
        }
    }
    for a in &mut answers {
        if let Some(k) = a.get("order").and_then(J::as_u64).filter(|_| a.get("ops").is_some()) {
            a["ids"] = json!(ids.remove(&(k as usize)).unwrap_or_default());
        }
    }
    summary["like"] = json!(like);
    summary["dressed"] = json!(dressed);
    summary["houses"] = json!(houses_put);
    summary["orders"] = json!(orders.len());
    summary["area"] = json!([r2(bounds[0]), r2(bounds[1]), r2(bounds[2]), r2(bounds[3])]);
    summary["open"] = r2(grid.area());
    summary["basis"] = r2(basis);
    if dry {
        summary["dry"] = json!(true);
    }
    answers.push(summary);
    answers
}

// --- How a world looks ------------------------------------------------------------------------------------------------

/// The ground at (x, z) at or under `c`, as the hero finds it, leaving out piece `skip`'s own top.
fn ground_without(w: &World, x: f32, z: f32, c: f32, skip: u32) -> Option<f32> {
    let land = w.probe_land(x, z, c);
    let mut best = land.found.then_some(land.height);
    let mut take = |h: f32| {
        if best.is_none_or(|b| h > b) {
            best = Some(h);
        }
    };
    for (k, s) in w.user_solids.iter().enumerate() {
        if w.user_solid_ids.get(k) == Some(&skip) {
            continue;
        }
        if let Some((h, _)) = s.top(x, z, c) {
            take(h);
        }
    }
    for (k, (pose, s)) in w.user_models.iter().enumerate() {
        if w.user_model_ids.get(k).map(|m| m.0) == Some(skip) {
            continue;
        }
        if let Some(h) = s.floor.as_ref().and_then(|f| f.probe(x, z, c, pose)) {
            take(h.height);
        }
    }
    best
}

/// The feet of the models a level adds: how far under its place its mesh's box goes at size 1 (its rest frame), by
/// world and object, read from the disc.
fn model_feet(e: &Edits) -> HashMap<(u32, u32), f32> {
    let mut want: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for p in e.pieces.values() {
        if let Piece::Added(le::Added { thing: Thing::Model { pack, object }, .. }) = p {
            want.entry(*pack).or_default().push(*object);
        }
    }
    let mut out = HashMap::new();
    if want.is_empty() {
        return out;
    }
    let Ok((mut disc, index)) = disc() else { return out };
    for (pack, list) in want {
        let Ok(bytes) = index.read(&mut disc, pack) else { continue };
        let Ok(chain) = neopets_data::resource::walk_chunks(&bytes, None) else { continue };
        let objects = neopets_data::world::objects(&bytes, &chain.chunks);
        for o in list {
            if let Some(Some(ob)) = objects.get(o as usize) {
                if let Some((lo, _)) = ob.mesh_box {
                    out.insert((pack, o), lo[1]);
                }
            }
        }
    }
    out
}

/// One finding: what, where, which pieces, words, how to put it right, and the box it covers.
fn finding(kind: &str, at: V3, ids: &[u32], about: String, fix: String, bx: Option<[f32; 4]>) -> J {
    let mut f = json!({"finding": kind, "at": self::at(at), "ids": ids, "about": about, "fix": fix});
    if let Some(b) = bx {
        f["box"] = json!([r2(b[0]), r2(b[1]), r2(b[2]), r2(b[3])]);
    }
    f
}

fn said_box(b: [f32; 4]) -> String {
    format!("{:.0} {:.0} {:.0} {:.0}", b[0], b[1], b[2], b[3])
}

/// The looks of a loaded world (one of the user's): its findings (`{"finding": "bare" | "floating" | "sunken" | "inside"
/// | "too_even" | "dark", "at", "ids", "about", "fix", "box"?, "op"?}`), in the box given or round its pieces; `style`
/// (and its pack) to judge bare patches by.
pub(crate) fn looks_of(scene: &Scene, area: Option<[f32; 4]>, style: Option<(u32, &ls::Style)>) -> (Vec<J>, Option<[f32; 4]>) {
    let e = &scene.edits;
    let w = &scene.play.world;
    let world = scene.play.edit_pack();
    let Some(bounds) = area.or_else(|| pieces_box(e)) else { return (Vec::new(), None) };
    let mut out = Vec::new();
    let homes = houses(e);
    let paths = level_paths(e);
    let keep_out: Vec<Rect> = homes.iter().map(house_rect).collect();
    let solids: Vec<ls::Solid> = w
        .user_solids
        .iter()
        .enumerate()
        .filter(|(_, s)| s.place.turn[1].abs() < 1.0 && s.place.turn[2].abs() < 1.0 && s.place.size[1].abs() >= 0.6 && !matches!(s.shape, le::Shape::Ramp | le::Shape::Steps))
        .filter_map(|(k, s)| Some(ls::Solid { id: *w.user_solid_ids.get(k)?, at: s.place.at, size: s.place.size.map(f32::abs), yaw: s.place.turn[0] }))
        .collect();
    let in_solid = |x: f32, z: f32| solids.iter().any(|s| s.size[0] * s.size[2] > 0.0 && Rect { at: [s.at[0], s.at[2]], half: [0.5 * s.size[0], 0.5 * s.size[2]], yaw: s.yaw }.distance(x, z) <= 0.0);
    let off = |x: f32, z: f32| !keep_out.iter().any(|r| r.distance(x, z) <= 0.0) && !paths.iter().any(|(_, c, half)| polyline_near(c, x, z).is_some_and(|(d, _)| d <= half + 0.5)) && !in_solid(x, z);
    let grid = open_grid(w, bounds, &off);
    let things = dressing_points(e, &homes);
    // With a style: farther than its densities were measured within (`DRESSED_NEAR`) is bare in its terms.
    let gap = if style.is_some() { DRESSED_NEAR } else { BARE_GAP };
    let least = BARE_LEAST.max(1.5 * gap * gap);
    let floor_y = |x: f32, z: f32| query::floor_under(w, [x, query::TOP, z]).map_or(0.0, |f| f.y);
    for p in ls::bare(&grid, &things, gap, least) {
        let fix = match style {
            Some((pack, _)) => format!("dress it: --level-dress {world} like {pack} area {} (or the MCP's world_dress with \"area\")", said_box(p.bounds)),
            None => format!("dress it like a world of the game: --level-dress {world} like 1023 area {}; or scatter plants, trees or props there (a layout's scatter step)", said_box(p.bounds)),
        };
        let mut f = finding("bare", [p.at[0], floor_y(p.at[0], p.at[1]), p.at[1]], &[], format!("{:.0} square units with nothing on them farther than {gap:.0} from anything", p.area), fix, Some(p.bounds));
        f["square_units"] = json!(p.area.round());
        out.push(f);
    }
    // Floating and sunken pieces: those that stand on the ground (not lamps: they hang; not points or solids: they are
    // markers and platforms; not a layout's rooms: a roof stands on its walls).
    let feet = model_feet(e);
    for (id, p) in &e.pieces {
        if e.names.get(id).is_some_and(|n| n.starts_with("Room ")) {
            continue;
        }
        let stands = match p {
            Piece::Added(a) => !matches!(a.thing, Thing::SceneryNear { .. }),
            _ => matches!(p, Piece::Chest(_) | Piece::Save(_) | Piece::Breakable(_) | Piece::Book(_) | Piece::Dig(_) | Piece::Sign(_) | Piece::Boss(_) | Piece::Door(_)),
        };
        if !stands {
            continue;
        }
        let pl = p.place();
        let mut foot = pl.at[1];
        if let Piece::Added(le::Added { thing: Thing::Model { pack, object }, .. }) = p {
            if let Some(lo) = feet.get(&(*pack, *object)) {
                foot += lo * pl.size[1];
            }
        }
        let Some(g) = ground_without(w, pl.at[0], pl.at[2], foot + 3.0, *id) else { continue };
        if let Some((how, by)) = ls::off_ground(foot, g) {
            let to = [pl.at[0], pl.at[1] + (g - foot), pl.at[2]];
            let op = json!({"op": "move", "id": id, "at": at(to)});
            let mut f = finding(how, pl.at, &[*id], format!("{} is {by:.2} {} the ground", piece_said(e, *id, p), if how == "floating" { "over" } else { "into" }), format!("set it on the ground: {op}"), None);
            f["op"] = op;
            out.push(f);
        }
    }
    // Solids inside each other (not the pieces of one room, or of one run of fences: they are built to meet).
    let built = |id: u32| {
        let n = e.names.get(&id)?;
        if n.ends_with(" fence") {
            return Some(n.clone());
        }
        n.starts_with("Room ").then(|| n.split_whitespace().take(2).collect::<Vec<_>>().join(" "))
    };
    for (a, b, depth) in ls::overlaps(&solids) {
        if built(a).is_some() && built(a) == built(b) {
            continue;
        }
        let (Some(pa), Some(pb)) = (e.pieces.get(&a), e.pieces.get(&b)) else { continue };
        let (qa, qb) = (pa.place().at, pb.place().at);
        let op = json!({"op": "move", "id": b, "place": {"near": a, "side": "right", "gap": 0.5}});
        let mut f = finding("inside", [0.5 * (qa[0] + qb[0]), qa[1].min(qb[1]), 0.5 * (qa[2] + qb[2])], &[a, b], format!("{} and {} go {depth:.2} into each other", piece_said(e, a, pa), piece_said(e, b, pb)), format!("move one of them out: {op}"), None);
        f["op"] = op;
        out.push(f);
    }
    // Things of one kind in grid rows.
    let mut groups: BTreeMap<String, (Vec<u32>, Vec<[f32; 2]>)> = BTreeMap::new();
    for (id, p) in &e.pieces {
        if e.names.get(id).is_some_and(|n| n.starts_with("Room ") || n.starts_with("Plot ") || n.ends_with(" fence")) {
            continue;
        }
        let key = match p {
            Piece::Added(a) => match &a.thing {
                Thing::Model { pack, object } => format!("model {pack} {object}"),
                Thing::Scenery { pack, tree, leaf, piece } => format!("scenery {pack} {tree} {leaf} {piece}"),
                Thing::Character { region, ordinal } => format!("character {region} {ordinal}"),
                Thing::Item { id } => format!("item {id}"),
                Thing::SceneryNear { .. } => continue,
            },
            Piece::Lamp(_) => "lamps".to_string(),
            Piece::Plants(x) => {
                let g = groups.entry(format!("plants piece {id}")).or_default();
                g.0.push(*id);
                g.1.extend(x.plants(*id).iter().map(|(q, _, _)| [q[0], q[2]]));
                continue;
            }
            _ => continue,
        };
        let a = p.place().at;
        let g = groups.entry(key).or_default();
        g.0.push(*id);
        g.1.push([a[0], a[2]]);
    }
    for (what, (ids, pts)) in groups {
        if let Some(ev) = ls::even(&pts) {
            let b = pts.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
            let mid = [0.5 * (b[0] + b[2]), 0.5 * (b[1] + b[3])];
            out.push(finding(
                "too_even",
                [mid[0], floor_y(mid[0], mid[1]), mid[1]],
                &ids,
                format!("{} {what} stand in {} rows {:.1} apart (each as far from the next within {:.0}%): placed by a program", pts.len(), ev.rows, ev.gap, 100.0 * ev.spread),
                "break the grid: scatter them again (--level-dress, or a layout's scatter step: seeded places kept apart by rules), or move a few".into(),
                Some([b[0] - 1.0, b[1] - 1.0, b[2] + 1.0, b[3] + 1.0]),
            ));
        }
    }
    // Dark patches where the hero walks, when the world has lights.
    let mut lights: Vec<([f32; 2], f32)> = e.pieces.values().filter_map(|p| if let Piece::Lamp(l) = p { (!l.off).then_some(([l.place.at[0], l.place.at[2]], 0.9 * l.radius)) } else { None }).collect();
    if e.level.as_ref().and_then(|l| l.base).is_some() {
        lights.extend(w.lights.iter().flat_map(|r| r.b.iter()).filter(|l| l.kind == 3 && l.radius > 0.0).map(|l| ([l.position[0], l.position[2]], 0.9 * l.radius)));
    }
    if !lights.is_empty() {
        let mut walked = grid.clone();
        if !paths.is_empty() || !homes.is_empty() {
            for j in 0..walked.h {
                for i in 0..walked.w {
                    let m = walked.middle(i, j);
                    let near = paths.iter().any(|(_, c, half)| polyline_near(c, m[0], m[1]).is_some_and(|(d, _)| d <= half + WALKED)) || keep_out.iter().any(|r| r.distance(m[0], m[1]) <= WALKED);
                    walked.open[j * walked.w + i] &= near;
                }
            }
        }
        for p in ls::dark(&walked, &lights, DARK_LEAST) {
            let y = floor_y(p.at[0], p.at[1]);
            let op = json!({"op": "add", "kind": "lamp", "at": [r2(p.at[0]), r2(y + LAMP_LIFT), r2(p.at[1])]});
            let mut f = finding("dark", [p.at[0], y, p.at[1]], &[], format!("{:.0} square units where the hero walks that no light reaches", p.area), format!("light it: {op}"), Some(p.bounds));
            f["op"] = op;
            out.push(f);
        }
    }
    (out, Some(bounds))
}

/// What dresses the ground, as the looks check counts it: the pieces that stand, each plant, and points along the
/// edges of the rooms and plots.
fn dressing_points(e: &Edits, homes: &[ls::House]) -> Vec<[f32; 2]> {
    let mut things: Vec<[f32; 2]> = Vec::new();
    for (id, p) in &e.pieces {
        match p {
            Piece::Plants(x) => things.extend(x.plants(*id).iter().map(|(q, _, _)| [q[0], q[2]])),
            p if neopets_sim::level_place::stands(p) => {
                let a = p.place().at;
                things.push([a[0], a[2]]);
            }
            _ => {}
        }
    }
    for h in homes {
        let n = 4;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            for (x, z) in [(h.at[0] - h.half[0] + 2.0 * h.half[0] * t, h.at[1] - h.half[1]), (h.at[0] - h.half[0] + 2.0 * h.half[0] * t, h.at[1] + h.half[1]), (h.at[0] - h.half[0], h.at[1] - h.half[1] + 2.0 * h.half[1] * t), (h.at[0] + h.half[0], h.at[1] - h.half[1] + 2.0 * h.half[1] * t)] {
                things.push([x, z]);
            }
        }
    }
    things
}

/// A plants piece's add operation: the plants of foliage `key` of world `pack` at `got`, from their middle.
fn plants_op(pack: u32, key: u32, got: &[Put]) -> J {
    let lo = got.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p.at[0]), b[1].min(p.at[2]), b[2].max(p.at[0]), b[3].max(p.at[2])]);
    let origin = [0.5 * (lo[0] + lo[2]), got.iter().map(|p| p.at[1]).fold(f32::INFINITY, f32::min), 0.5 * (lo[1] + lo[3])];
    let spots: Vec<String> = got.iter().map(|p| format!("{} {} {} {} {}", ll::num(p.at[0] - origin[0]), ll::num(p.at[1] - origin[1]), ll::num(p.at[2] - origin[2]), ll::num(p.yaw), ll::num(p.scale))).collect();
    json!({"op": "add", "line": format!("plants _ world {pack} key {key} at {} {} {} spots {}", ll::num(origin[0]), ll::num(origin[1]), ll::num(origin[2]), spots.join(" "))})
}

fn piece_said(e: &Edits, id: u32, p: &Piece) -> String {
    match e.names.get(&id) {
        Some(n) => format!("piece {id} ({} \"{n}\")", le::piece_word(p)),
        None => format!("piece {id} ({})", le::piece_word(p)),
    }
}

/// The findings' counts by kind.
pub(crate) fn counts(found: &[J]) -> J {
    let mut c = json!({"bare": 0, "floating": 0, "sunken": 0, "inside": 0, "too_even": 0, "dark": 0});
    for f in found {
        if let Some(k) = f["finding"].as_str() {
            c[k] = json!(c[k].as_u64().unwrap_or(0) + 1);
        }
    }
    c
}

const MARK_BARE: [u8; 3] = [255, 170, 40];
const MARK_DARK: [u8; 3] = [90, 140, 255];
const MARK_BAD: [u8; 3] = [255, 60, 60];
const MARK_EVEN: [u8; 3] = [220, 110, 255];

/// The findings marked on part 69's grid picture of the box (taken by the game run hidden): bare patches framed in
/// orange, dark ones in blue, grid rows in violet, floating, sunken and overlapping pieces ringed in red. The picture's
/// answer (with its grid), or why there is none.
fn picture(world: u32, bounds: [f32; 4], found: &[J], out: &str) -> Result<J, J> {
    let shot = crate::level_tools::take_shot(world, &format!("grid {} {} {} {}", bounds[0], bounds[1], bounds[2], bounds[3]), out, None, false, None)?;
    let g = &shot["grid"];
    let origin = [g["origin_px"][0].as_f64().unwrap_or(0.0) as f32, g["origin_px"][1].as_f64().unwrap_or(0.0) as f32];
    let upp = g["units_per_pixel"].as_f64().unwrap_or(1.0) as f32;
    let px = |x: f32, z: f32| [origin[0] + x / upp, origin[1] + z / upp];
    let file = std::path::Path::new(out);
    let mut c = crate::ai_pics::Canvas::load(file).map_err(|e| json!({"error": e, "fix": "take the picture again"}))?;
    for f in found {
        let kind = f["finding"].as_str().unwrap_or("");
        let colour = match kind {
            "bare" => MARK_BARE,
            "dark" => MARK_DARK,
            "too_even" => MARK_EVEN,
            _ => MARK_BAD,
        };
        let p: Vec<f32> = f["at"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64().map(|x| x as f32)).collect()).unwrap_or_default();
        let (x, z) = (p.first().copied().unwrap_or(0.0), p.get(2).copied().unwrap_or(0.0));
        if let Some(b) = f["box"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64().map(|x| x as f32)).collect::<Vec<f32>>()).filter(|b| b.len() == 4) {
            let (a, d) = (px(b[0], b[1]), px(b[2], b[3]));
            c.rect(a[0], a[1], d[0], d[1], colour, 0.18);
            c.frame(a[0], a[1], d[0], d[1], colour, 0.95);
            c.frame(a[0] + 1.0, a[1] + 1.0, d[0] - 1.0, d[1] - 1.0, colour, 0.95);
            c.bold(a[0] + 4.0, a[1] + 4.0, &kind.replace('_', " "), crate::ai_pics::LABEL, colour);
        } else {
            let q = px(x, z);
            for r in [9.0f32, 10.0, 11.0] {
                let n = 28;
                for i in 0..n {
                    let (t0, t1) = (i as f32 * std::f32::consts::TAU / n as f32, (i + 1) as f32 * std::f32::consts::TAU / n as f32);
                    c.line([q[0] + r * t0.cos(), q[1] + r * t0.sin()], [q[0] + r * t1.cos(), q[1] + r * t1.sin()], 1.5, colour, 0.95);
                }
            }
            c.bold(q[0] + 13.0, q[1] - 8.0, kind, crate::ai_pics::LABEL, colour);
        }
    }
    c.save(file).map_err(|e| json!({"error": e, "fix": "check the folder the picture goes in"}))?;
    Ok(shot)
}

/// `--level-looks` and `world_looks`: the findings of world `world` (one of the user's), then `{"summary": true, "ok",
/// "world", "findings", "counts", "box", "like"?, "picture"?, "grid"?}`.
pub(crate) fn looks(world: u32, like: Option<u32>, area: Option<[f32; 4]>, pic: Option<&str>) -> Vec<J> {
    let fail = |w: Why| vec![failure(w), json!({"summary": true, "ok": false, "world": world})];
    if !super::quests::is_user_world(world) {
        return fail(why(format!("world {world} isn't one of the user's (91000 to 91999)"), "look at one of the user's worlds; a disc world's dressing is measured with --level-style"));
    }
    let style = match like.map(|p| style_of(p, false)) {
        None => None,
        Some(Ok((lines, _, _))) => style_from(&lines),
        Some(Err(w)) => return fail(w),
    };
    let scene = match query::load(world) {
        Ok(s) => s,
        Err(e) => return fail(why(e["error"].as_str().unwrap_or("").to_string(), e["fix"].as_str().unwrap_or("").to_string())),
    };
    let (mut found, bounds) = looks_of(&scene, area, like.zip(style.as_ref()));
    drop(scene);
    let Some(bounds) = bounds else {
        return fail(why(format!("world {world} has nothing in it to look at"), "give \"area\": [x0, z0, x1, z1], or put something in it first"));
    };
    let bare: f64 = found.iter().filter(|f| f["finding"] == "bare").filter_map(|f| f["square_units"].as_f64()).fold(0.0, |a, b| a + b);
    let mut s = json!({"summary": true, "ok": true, "world": world, "findings": found.len(), "counts": counts(&found), "bare_area": bare.round(), "box": [r2(bounds[0]), r2(bounds[1]), r2(bounds[2]), r2(bounds[3])]});
    if let Some(p) = like {
        s["like"] = json!(p);
    }
    if let Some(out) = pic {
        match picture(world, bounds, &found, out) {
            Ok(shot) => {
                s["picture"] = shot["picture"].clone();
                s["file"] = shot["file"].clone();
                s["grid"] = shot["grid"].clone();
            }
            Err(e) => s["picture_error"] = e,
        }
    }
    found.push(s);
    found
}

// --- Where it shows ---------------------------------------------------------------------------------------------------

fn say_all(answers: &[J], json_only: bool) {
    use std::io::Write as _;
    for a in answers {
        if json_only {
            let _ = writeln!(std::io::stdout(), "{a}");
        } else {
            // The words for a person on standard error; an answer with no words of its own isn't said twice (part
            // 110: a terminal showed each such JSON line once from each stream).
            let words = said(a);
            if words != a.to_string() {
                eprintln!("{words}");
            }
            let _ = writeln!(std::io::stdout(), "{a}");
        }
    }
}

/// An answer in a line of words (for a person reading the terminal).
fn said(a: &J) -> String {
    if let Some(e) = a.get("error") {
        return format!("error: {} (fix: {})", e.as_str().unwrap_or(""), a["fix"].as_str().unwrap_or(""));
    }
    if let Some(f) = a.get("finding") {
        return format!("{}: {} at {} -- {}", f.as_str().unwrap_or(""), a["about"].as_str().unwrap_or(""), a["at"], a["fix"].as_str().unwrap_or(""));
    }
    if a.get("thing").is_some() && a.get("order").is_none() {
        return format!("{} ({}): {} ({} per 1000), {} apart (middle), {}, by a path {}, a wall {}, water {}, open {}", a["name"].as_str().unwrap_or(""), a["class"].as_str().unwrap_or(""), a["count"], a["per_1000"], a["apart"]["middle"], a["spread_words"].as_str().unwrap_or(""), a["stands"]["path"], a["stands"]["wall"], a["stands"]["water"], a["stands"]["open"]);
    }
    a.to_string()
}

fn exit(answers: &[J]) -> i32 {
    i32::from(answers.last().and_then(|s| s.get("ok")).and_then(J::as_bool) != Some(true))
}

/// `--level-style PACK [again] [--json]`.
pub(crate) fn style_cli(rest: &[String]) -> i32 {
    let json_only = rest.iter().any(|a| a == "--json");
    let again = rest.iter().any(|a| a == "again" || a == "--again");
    let Some(pack) = rest.iter().find_map(|w| w.parse::<u32>().ok()) else {
        say_all(&[json!({"error": "--level-style needs a disc world's pack", "fix": "--level-style PACK [again] [--picture OUT.png [area X0 Z0 X1 Z1]] [--json] (docs/LEVEL-AI.md, Dressed like the game)"})], json_only);
        return 2;
    };
    let pic = rest.iter().position(|a| a == "--picture" || a == "picture").and_then(|i| rest.get(i + 1)).map(String::as_str);
    let area = match rest.iter().position(|a| a == "area" || a == "--area") {
        None => None,
        Some(i) => match rest.get(i + 1..i + 5).map(|w| w.iter().map(|x| x.parse::<f32>().ok()).collect::<Option<Vec<f32>>>()) {
            Some(Some(v)) if v[0] < v[2] && v[1] < v[3] => Some([v[0], v[1], v[2], v[3]]),
            _ => {
                say_all(&[json!({"error": "\"area\" needs four numbers, X0 Z0 X1 Z1, the first two the smaller", "fix": "--level-style PACK --picture OUT.png area X0 Z0 X1 Z1"})], json_only);
                return 2;
            }
        },
    };
    let answers = style(pack, again, pic, area);
    say_all(&answers, json_only);
    exit(&answers)
}

/// The words of `--level-dress` and a script's `dress`: `WORLD like PACK [area X0 Z0 X1 Z1] [seed N] [density D] [most
/// N] [dry] [propose] [again]` as a dressing's JSON (flags may have their dashes).
fn dress_words(words: &[&str], editing: Option<u32>) -> Result<J, Why> {
    let usage = "WORLD like PACK [area X0 Z0 X1 Z1] [seed N] [density D] [most N] [no-houses] [no-belt] [no-settings] [dry] [propose] [again] (docs/LEVEL-AI.md, Dressed like the game)";
    let mut o = json!({});
    let mut i = 0;
    let num = |i: usize| words.get(i).and_then(|w| w.parse::<f64>().ok()).ok_or_else(|| why(format!("\"{}\" needs a number after it", words[i - 1]), usage));
    while i < words.len() {
        let w = words[i].trim_start_matches('-');
        match w {
            "like" => {
                o["like"] = json!(num(i + 1)? as u64);
                i += 2;
            }
            "area" => {
                o["area"] = json!([num(i + 1)?, num(i + 2)?, num(i + 3)?, num(i + 4)?]);
                i += 5;
            }
            "seed" | "most" => {
                o[w] = json!(num(i + 1)? as u64);
                i += 2;
            }
            "density" => {
                o["density"] = json!(num(i + 1)?);
                i += 2;
            }
            "dry" | "propose" | "again" => {
                o[w] = json!(true);
                i += 1;
            }
            "no-houses" => {
                o["houses"] = json!(false);
                i += 1;
            }
            "no" if words.get(i + 1) == Some(&"houses") => {
                o["houses"] = json!(false);
                i += 2;
            }
            "no-belt" | "no-settings" => {
                o[&w[3..]] = json!(false);
                i += 1;
            }
            "no" if matches!(words.get(i + 1), Some(&"belt") | Some(&"settings")) => {
                o[words[i + 1]] = json!(false);
                i += 2;
            }
            "json" => i += 1,
            _ if o.get("world").is_none() && w.parse::<u32>().is_ok() => {
                o["world"] = json!(w.parse::<u32>().unwrap_or(0));
                i += 1;
            }
            _ => return Err(why(format!("\"{}\" isn't a word a dressing takes", words[i]), usage)),
        }
    }
    if o.get("world").is_none() {
        if let Some(e) = editing {
            o["world"] = json!(e);
        }
    }
    Ok(o)
}

/// `--level-dress WORLD like PACK [area X0 Z0 X1 Z1] [--seed N] [--density D] [--most N] [--no-houses] [--dry]
/// [--propose] [--again] [--json]`, or `--level-dress FILE.json|-` (a dressing's JSON).
pub(crate) fn dress_cli(rest: &[String]) -> i32 {
    use std::io::Read as _;
    let json_only = rest.iter().any(|a| a == "--json");
    let words: Vec<&str> = rest.iter().map(String::as_str).filter(|a| *a != "--json").collect();
    let input = if words.len() == 1 && (words[0] == "-" || words[0].ends_with(".json")) {
        let text = if words[0] == "-" {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).map(|_| s).map_err(|e| e.to_string())
        } else {
            std::fs::read_to_string(words[0]).map_err(|e| format!("{}: {e}", words[0]))
        };
        text.and_then(|t| serde_json::from_str::<J>(&t).map_err(|e| format!("the dressing isn't JSON: {e}"))).map_err(|e| why(e, "give {\"world\": W, \"like\": PACK, ...}"))
    } else {
        dress_words(&words, None)
    };
    let answers = match input {
        Ok(i) => dress(&i),
        Err(w) => {
            say_all(&[failure(w)], json_only);
            return 2;
        }
    };
    say_all(&answers, json_only);
    exit(&answers)
}

/// The words of `--level-looks` and a script's `looks`: `WORLD [like PACK] [area X0 Z0 X1 Z1] [picture OUT.png]`.
fn looks_words(words: &[&str], editing: Option<u32>) -> Result<(u32, Option<u32>, Option<[f32; 4]>, Option<String>), Why> {
    let usage = "WORLD [like PACK] [area X0 Z0 X1 Z1] [--picture OUT.png] (docs/LEVEL-AI.md, Dressed like the game)";
    let (mut world, mut like, mut area, mut pic) = (None, None, None, None);
    let mut i = 0;
    let num = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).ok_or_else(|| why(format!("\"{}\" needs a number after it", words[i - 1]), usage));
    while i < words.len() {
        match words[i].trim_start_matches('-') {
            "like" => {
                like = Some(num(i + 1)? as u32);
                i += 2;
            }
            "area" => {
                area = area_of(&json!([num(i + 1)?, num(i + 2)?, num(i + 3)?, num(i + 4)?]))?;
                i += 5;
            }
            "picture" => {
                pic = Some(words.get(i + 1).ok_or_else(|| why("\"picture\" needs a file after it", usage))?.to_string());
                i += 2;
            }
            "json" => i += 1,
            w if world.is_none() && w.parse::<u32>().is_ok() => {
                world = w.parse::<u32>().ok();
                i += 1;
            }
            _ => return Err(why(format!("\"{}\" isn't a word the looks check takes", words[i]), usage)),
        }
    }
    let world = world.or(editing).ok_or_else(|| why("the looks check needs a world's number", usage))?;
    Ok((world, like, area, pic))
}

/// `--level-looks WORLD [like PACK] [area X0 Z0 X1 Z1] [--picture OUT.png] [--json]`.
pub(crate) fn looks_cli(rest: &[String]) -> i32 {
    let json_only = rest.iter().any(|a| a == "--json");
    let words: Vec<&str> = rest.iter().map(String::as_str).collect();
    match looks_words(&words, None) {
        Ok((world, like, area, pic)) => {
            let answers = looks(world, like, area, pic.as_deref());
            say_all(&answers, json_only);
            exit(&answers)
        }
        Err(w) => {
            say_all(&[failure(w)], json_only);
            2
        }
    }
}

/// A level script's `dress WORDS` (as `--level-dress`'s, the world the one being edited when left out): its answers,
/// each a line of JSON. The world is loaded headless; an open editor reads the file again.
pub(crate) fn dress_script(text: &str, editing: u32) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let answers = match dress_words(&words, Some(editing)) {
        Ok(i) => dress(&i),
        Err(w) => vec![failure(w)],
    };
    answers.iter().map(J::to_string).collect()
}

/// A level script's `looks [WORLD] [like PACK] [area ...] [picture OUT.png]`: its answers, each a line of JSON.
pub(crate) fn looks_script(text: &str, editing: u32) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let answers = match looks_words(&words, Some(editing)) {
        Ok((world, like, area, pic)) => looks(world, like, area, pic.as_deref()),
        Err(w) => vec![failure(w)],
    };
    answers.iter().map(J::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_goes_to_its_lines_and_back() {
        let kinds = vec![
            ls::Kind { class: Class::Tree, what: What::Plants { pack: 900, key: 4 }, name: "trees".into(), size: 4.0, long_x: true },
            ls::Kind { class: Class::Light, what: What::Lamp { colour: [255, 200, 100], strength: 1.0, radius: 15.0 }, name: "lamp".into(), size: 1.0, long_x: true },
            ls::Kind { class: Class::Prop, what: What::Scenery { pack: 900, tree: 1, leaf: 2, piece: 3, solid: true }, name: "crate".into(), size: 1.5, long_x: true },
            ls::Kind { class: Class::Prop, what: What::Model { pack: 900, object: 7 }, name: "barrel".into(), size: 1.0, long_x: false },
        ];
        struct Flat;
        impl ls::Around for Flat {
            fn path(&mut self, _: f32, z: f32, within: f32) -> Option<(f32, [f32; 2])> {
                (z.abs() <= within).then_some((z.abs(), [1.0, 0.0]))
            }
            fn wall(&mut self, _: f32, _: f32, _: f32, _: f32) -> Option<(f32, [f32; 2])> {
                None
            }
            fn water(&mut self, _: f32, _: f32, _: f32) -> Option<f32> {
                None
            }
            fn ground(&mut self, _: f32, _: f32, _: f32) -> Option<(f32, f32)> {
                Some((0.0, 1.0))
            }
        }
        let mut samples = Vec::new();
        for k in 0..12 {
            samples.push(ls::Sample { kind: k % 4, at: [7.0 * k as f32, if k % 4 == 1 { 3.0 } else { 0.0 }, 3.0 * (k % 3) as f32], yaw: (k % 4 == 3).then_some(90.0) });
        }
        let mut m = Measured { style: ls::measure(&kinds, &samples, 5000.0, [0.0, 0.0, 80.0, 10.0], (1, 80.0), &mut Flat), name: Some("Test".into()), hash: 7, notes: Vec::new(), thickest: Some([4.0, 0.0, 5.0]), buildings: Vec::new(), spots: Vec::new(), runs: Vec::new() };
        m.style.houses = ls::Houses { count: 3, size: [10.0, 6.0], apart: 20.0 };
        m.style.groups = ls::Groups { buildings: 3, outline: 32.0, door: 1.0, corner: 0.5, wall: 2.0, size: 3.0, single: 0.25, same: 0.5, gap: 0.4, kinds: vec![(0, 4)] };
        m.style.fences = ls::Fences { runs: 2, pieces: 5.0, step: 1.0, alone: 0.1, house: 0.5, path: 0.5 };
        m.style.copies = vec![ls::HouseCopy { rect: Rect { at: [100.5, 348.25], half: [8.0, 6.5], yaw: 30.0 }, reach: 10.0, high: 7.5 }];
        let lines = style_lines(900, &m);
        let back = style_from(&lines).unwrap();
        assert_eq!(back.kinds.len(), m.style.kinds.len());
        for (a, b) in back.kinds.iter().zip(&m.style.kinds) {
            assert_eq!(a.kind.what, b.kind.what);
            assert_eq!(a.kind.class, b.kind.class);
            assert_eq!(a.count, b.count);
            assert!((a.per_1000 - b.per_1000).abs() < 1e-3);
            assert_eq!(a.turn.map(|t| t.word()), b.turn.map(|t| t.word()));
            assert_eq!(a.kind.long_x, b.kind.long_x);
        }
        // Its buildings, the groups round them and its fences come back.
        assert_eq!((back.houses, &back.groups, back.fences), (m.style.houses, &m.style.groups, m.style.fences));
        // Round 3: the buildings to copy come back.
        assert_eq!(back.copies, m.style.copies);
        assert_eq!(back.classes.len(), m.style.classes.len());
        assert_eq!(back.paths, (1, 80.0));
    }

    #[test]
    fn dressing_and_looks_words_are_read() {
        let d = dress_words(&["91000", "like", "1023", "area", "-10", "-10", "10", "10", "--seed", "4", "--dry"], None).unwrap();
        assert_eq!(d, json!({"world": 91000, "like": 1023, "area": [-10.0, -10.0, 10.0, 10.0], "seed": 4, "dry": true}));
        assert_eq!(dress_words(&["like", "1023"], Some(91002)).unwrap()["world"], json!(91002));
        assert!(dress_words(&["91000", "like"], None).is_err());
        assert!(dress_words(&["91000", "colour"], None).is_err());
        assert_eq!(dress_words(&["91000", "like", "1023", "--no-houses"], None).unwrap()["houses"], json!(false));
        assert_eq!(dress_words(&["like", "1023", "no", "houses"], Some(91003)).unwrap(), json!({"world": 91003, "like": 1023, "houses": false}));
        assert_eq!(dress_words(&["91000", "like", "1023", "--no-belt", "no", "settings"], None).unwrap(), json!({"world": 91000, "like": 1023, "belt": false, "settings": false}));
        let (w, l, a, p) = looks_words(&["91001", "like", "1023", "--picture", "x.png"], None).unwrap();
        assert_eq!((w, l, a, p.as_deref()), (91001, Some(1023), None, Some("x.png")));
        assert!(looks_words(&[], None).is_err());
        // A dressing with a key it doesn't take, or no world, is refused before anything is loaded.
        assert!(dress(&json!({"world": 91000, "like": 1023, "colour": 3}))[0]["error"].as_str().unwrap().contains("colour"));
        assert!(dress(&json!({"like": 1023}))[0]["error"].as_str().unwrap().contains("world"));
        assert!(dress(&json!({"world": 1023, "like": 1023}))[0]["error"].as_str().unwrap().contains("isn't one of the user's"));
    }

    #[test]
    fn things_and_ways_are_read() {
        for w in [What::Plants { pack: 1, key: 4 }, What::Model { pack: 2, object: 3 }, What::Scenery { pack: 1, tree: 2, leaf: 3, piece: 4, solid: false }, What::Lamp { colour: [1, 2, 3], strength: 1.5, radius: 12.0 }] {
            assert_eq!(what_of(&thing_json(&w)), Some(w));
        }
        let line = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let (d, way) = polyline_near(&line, 5.0, 2.0).unwrap();
        assert!((d - 2.0).abs() < 1e-5 && way == [1.0, 0.0]);
        assert_eq!(polyline_length(&line), 20.0);
    }

    #[test]
    fn a_line_is_stepped_along_and_moved_aside() {
        // Every 4 along a bent line of 20: its first point, each 4 on (round the bend), and its last.
        let line = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let close = |a: &[[f32; 2]], b: &[[f32; 2]]| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-4);
        assert!(close(&resample(&line, 4.0), &[[0.0, 0.0], [4.0, 0.0], [8.0, 0.0], [10.0, 2.0], [10.0, 6.0], [10.0, 10.0]]));
        // A last bit shorter than half a step isn't a point of its own.
        assert!(close(&resample(&[[0.0, 0.0], [9.0, 0.0]], 4.0), &[[0.0, 0.0], [4.0, 0.0], [8.0, 0.0]]));
        // Moved to one side as it runs, and to the other below 0.
        let right = offset(&line[..2], 2.0);
        assert!(right.iter().all(|p| (p[1] + 2.0).abs() < 1e-5) || right.iter().all(|p| (p[1] - 2.0).abs() < 1e-5));
        let left = offset(&line[..2], -2.0);
        assert!((right[0][1] + left[0][1]).abs() < 1e-5 && (right[0][1] - left[0][1]).abs() > 3.9);
    }
}
