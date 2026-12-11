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
use neopets_sim::level_layout::{self as ll, Area, Rect};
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
const STYLE_HEADER: &str = "neo-rs style 1";
/// The open ground's cells when a world is measured, dressed or looked at.
const CELL: f32 = 2.0;
/// A box measured or looked at is cut to this many cells a side at most (the cells grow).
const CELLS_MOST: f32 = 240.0;
/// How far round the level's pieces a dressing or a looks check reaches when no area is given.
const MARGIN: f32 = 8.0;
/// The biggest footprint of a thing that dresses a world (bigger is a building or the ground).
const THING_MOST: f32 = 12.0;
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
        let k = f.kind(Key::Plants(key), || ls::Kind { class, what: What::Plants { pack, key }, name: format!("{} (foliage {pack} key {key})", neopets_sim::foliage::key_name(key)), size: plant_size(key) });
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
        let Some((_, b)) = o.mesh_box else { continue };
        let size = [(b[0] * pl.size[0]).abs(), (b[1] * pl.size[1]).abs(), (b[2] * pl.size[2]).abs()];
        let foot = size[0].max(size[2]);
        if foot > THING_MOST || foot < 0.2 {
            big += 1;
            continue;
        }
        let kit = *kit_of.entry(tree.start).or_insert_with(|| neopets_data::model::build_tree(&bytes, &chain.chunks, tree.clone(), 0).ok().and_then(|m| crate::level_add::model_kit(&m, pl.size)));
        use neopets_sim::kit::KitKind;
        let class = match kit {
            Some(KitKind::Wall | KitKind::Floor | KitKind::Roof | KitKind::Stairs) => {
                big += 1;
                continue;
            }
            Some(KitKind::Fence) => Class::Fence,
            Some(KitKind::Rock) => Class::Rock,
            None => Class::Prop,
        };
        let k = f.kind(Key::Model(tree.start), || ls::Kind { class, what: What::Model { pack, object: i as u32 }, name: format!("model {pack} {i}"), size: foot });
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
            if !(0.3..=THING_MOST).contains(&foot) || !(0.3..=15.0).contains(&size.y) {
                continue;
            }
            let pivot = q.pivot();
            let Some(g) = query::floor_under(w, [pivot.x, pivot.y + 1.0, pivot.z]) else { continue };
            if (g.y - pivot.y).abs() > 1.0 {
                continue;
            }
            let tris = q.tris.iter().filter_map(|&t| part.indices.get(t as usize * 3..t as usize * 3 + 3)).map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]);
            let class = match classify_look(&surface(&part.positions, tris), &crate::level_add::picture_look(m, part)) {
                Some(KitKind::Wall | KitKind::Floor | KitKind::Roof | KitKind::Stairs) => continue,
                Some(KitKind::Fence) => Class::Fence,
                Some(KitKind::Rock) => Class::Rock,
                None => Class::Prop,
            };
            if class == Class::Prop && (foot > PROP_MOST || (g.y - pivot.y).abs() > PROP_LIFT) {
                bits += 1;
                continue;
            }
            let look = [3u64, part.texture.map_or(u64::MAX, |t| t as u64), part.group.map_or(u64::MAX, |g| g as u64), q.tris.len() as u64].iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x).wrapping_mul(0x100_0000_01b3));
            let key = q.key;
            let solid = matches!(class, Class::Fence | Class::Rock) || size.y >= 1.0;
            let k = f.kind(Key::Look(look), || ls::Kind { class, what: What::Scenery { pack, tree: key.tree, leaf: key.leaf, piece: key.piece, solid }, name: format!("scenery {pack} {} {} {}", key.tree, key.leaf, key.piece), size: foot });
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
        let k = f.kind(Key::Lights, || ls::Kind { class: Class::Light, what: What::Lamp { colour, strength, radius }, name: format!("lamp like its {} point lights (light {pack})", lights.len()), size: 1.0 });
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
    let style = ls::measure(&f.kinds, &f.samples, area, bounds, (paths.len(), length), &mut around);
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
    Ok(Measured { style, name, hash, notes, thickest })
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
            "turned": k.turn.map(|t| t.word()), "lift": r2(k.lift),
        }));
    }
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
    };
    for l in lines {
        if let Some(c) = l.get("class").and_then(J::as_str).and_then(Class::from_word) {
            if let Some(t) = l.get("thing") {
                let turn = l.get("turn").filter(|t| t.is_object()).map(|t| ls::Turning { along: f32_of(t, "along"), wall: f32_of(t, "wall"), square: f32_of(t, "square"), random: f32_of(t, "random") });
                let slope: Vec<f32> = l["slope"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64().map(|f| f as f32)).collect()).unwrap_or_default();
                s.kinds.push(ls::KindStyle {
                    kind: ls::Kind { class: c, what: what_of(t)?, name: l["name"].as_str().unwrap_or("").to_string(), size: f32_of(l, "size") },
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
    let lines = style_lines(pack, &m);
    let mut text = format!("{STYLE_HEADER} {pack} {:016x}\n", m.hash);
    for l in &lines {
        text.push_str(&l.to_string());
        text.push('\n');
    }
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&file, text);
    Ok((lines, false, file))
}

/// `--level-style PACK [again]` (`world_style`): the style's lines, then `{"summary": true, "ok", "style", "classes",
/// "kinds", "kept", "file"}`; or `{"error", "fix"}` and the summary.
pub(crate) fn style(pack: u32, again: bool) -> Vec<J> {
    match style_of(pack, again) {
        Ok((mut lines, kept, file)) => {
            let classes = lines.iter().filter(|l| l.get("class").is_some() && l.get("thing").is_none()).count();
            let kinds = lines.iter().filter(|l| l.get("thing").is_some()).count();
            lines.push(json!({"summary": true, "ok": true, "style": pack, "classes": classes, "kinds": kinds, "kept": kept, "file": shown(&file)}));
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
                out.push(ls::House { id: *id, name: n.trim_end_matches(" ground").to_string(), at: [x.place.at[0], x.place.at[2]], half: [0.5 * x.place.size[0].abs(), 0.5 * x.place.size[2].abs()] });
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
        out.push(ls::House { id, name, at: [0.5 * (b[0] + b[2]), 0.5 * (b[1] + b[3])], half: [0.5 * (b[2] - b[0]), 0.5 * (b[3] - b[1])] });
    }
    out
}

fn house_rect(h: &ls::House) -> Rect {
    Rect { at: h.at, half: h.half, yaw: 0.0 }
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
const DRESS_KEYS: [&str; 10] = ["world", "like", "area", "seed", "dry", "propose", "about", "density", "most", "again"];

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

/// `--level-dress` and `world_dress`: one of the user's worlds dressed like disc world `like`. Its answers: one for
/// each order (`{"order": K, "thing", "name", "where", "asked", "placed", "turned", "ids"}`), what the batch said when
/// it failed, then the batch's summary with "like", "dressed" (how many things), "orders", "area" and "open" (square
/// units of open ground dressed).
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
    let density = input.get("density").and_then(J::as_f64).map_or(1.0, |d| d as f32).clamp(0.05, 4.0);
    let most = input.get("most").and_then(J::as_u64).map_or(ls::DRESS_MOST, |n| (n as usize).clamp(1, ls::DRESS_MOST));
    let style = match style_of(like, input.get("again").and_then(J::as_bool).unwrap_or(false)) {
        Ok((lines, _, _)) => match style_from(&lines) {
            Some(s) => s,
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
    let homes = houses(e);
    let paths = level_paths(e);
    let keep_out: Vec<Rect> = homes.iter().map(house_rect).collect();
    let w = &scene.play.world;
    let off = |x: f32, z: f32| !keep_out.iter().any(|r| r.distance(x, z) <= 0.0) && !paths.iter().any(|(_, c, half)| polyline_near(c, x, z).is_some_and(|(d, _)| d <= half + 0.5));
    let grid = open_grid(w, bounds, &off);
    let water = e.pieces.values().any(|p| matches!(p, Piece::Water(_))) || {
        let step = (grid.w / 12).max(1);
        (0..grid.h).step_by(step).any(|j| (0..grid.w).step_by(step).any(|i| {
            let m = grid.middle(i, j);
            query::floor_under(w, [m[0], query::TOP, m[1]]).is_some_and(|f| f.water.is_some())
        }))
    };
    let target = ls::Target { area: grid.area(), paths: paths.iter().map(|(id, c, _)| (*id, polyline_length(c))).collect(), houses: homes.clone(), water };
    let orders = ls::orders(&style, &target, density, most);
    if orders.is_empty() {
        return fail(why(format!("world {like}'s style puts nothing on {:.0} square units of open ground", target.area), "give a bigger \"area\", a bigger \"density\", or a world with more dressing"), Some(world));
    }
    let view = View::of(&scene.play);
    let mut lay = WorldLay::new(&view, e);
    // Each order scattered by part 83's rules, kept apart from what the orders before put down.
    let mut placed: Vec<([f32; 2], f32)> = Vec::new();
    let mut ops: Vec<J> = Vec::new();
    let mut order_of_op: Vec<usize> = Vec::new();
    let mut answers: Vec<J> = Vec::new();
    for (k, o) in orders.iter().enumerate() {
        let ks = &style.kinds[o.kind];
        let plants = matches!(ks.kind.what, What::Plants { .. });
        let mine = body(ks);
        let base = |count: usize, area: Area| {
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
                let mut s = base(o.count, grown(pb, half + ls::NEAR_PATH + o.size));
                s.near = vec![(ll::From::Piece(*id), ls::NEAR_PATH)];
                runs.push(s);
            }
            ls::Rule::House(h) => {
                let Some(hs) = homes.get(*h) else { continue };
                let hb = [hs.at[0] - hs.half[0], hs.at[1] - hs.half[1], hs.at[0] + hs.half[0], hs.at[1] + hs.half[1]];
                let reach = ls::NEAR_WALL + 0.5 * o.size + 1.0;
                let mut s = base(o.count, grown(hb, reach));
                s.near = vec![(ll::From::Point(hs.at), hs.half[0].hypot(hs.half[1]) + reach)];
                runs.push(s);
            }
            ls::Rule::Water => {
                let mut s = base(o.count, Area::Box(bounds));
                s.water = Some(ll::WaterRule::Near(ls::NEAR_WATER));
                runs.push(s);
            }
            ls::Rule::Open => {
                // Scattered over the whole of the open ground: kept as far apart as a share of it each (half the side
                // of the square each would have), not only as the style's nearest.
                let mut s = base(o.count, Area::Box(bounds));
                s.apart = s.apart.max(0.5 * (target.area / o.count.max(1) as f32).sqrt());
                runs.push(s);
            }
            ls::Rule::Clumps { groups, radius } => {
                // The clumps' middles first (kept apart by their size), then each clump round its middle.
                let mut c = base(*groups, Area::Box(bounds));
                c.apart = 2.5 * radius;
                c.size = (*radius).max(c.size);
                c.stand = false;
                c.away = Vec::new();
                let mids = ll::scatter(&c, e, &mut lay).map(|g| g.spots).unwrap_or_default();
                let n = mids.len().max(1);
                for (g, m) in mids.iter().enumerate() {
                    let count = o.count / n + usize::from(g < o.count % n);
                    if count > 0 {
                        let mut s = base(count, Area::Round { x: m.at[0], z: m.at[2], r: *radius });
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
                    answers.push(json!({"order": k, "error": f.error, "fix": f.fix}));
                }
            }
        }
        // Turned as the style's are.
        for p in &mut got {
            p.yaw = match (o.facing, &o.rule) {
                (ls::Facing::Along, ls::Rule::Path(id)) => paths.iter().find(|q| q.0 == *id).and_then(|(_, c, _)| polyline_near(c, p.at[0], p.at[2])).map_or(p.yaw, |(_, d)| {
                    let y = ls::yaw_toward(d);
                    if p.yaw.rem_euclid(360.0) < 180.0 { y } else { ls::yaw_toward([-d[0], -d[1]]) }
                }),
                (ls::Facing::Out, ls::Rule::House(h)) => homes.get(*h).map_or(p.yaw, |hs| ls::yaw_toward([p.at[0] - hs.at[0], p.at[2] - hs.at[1]])),
                (ls::Facing::Square, _) => ((p.yaw / 90.0).round() * 90.0 + 180.0).rem_euclid(360.0) - 180.0,
                _ => p.yaw,
            };
        }
        placed.extend(got.iter().map(|p| ([p.at[0], p.at[2]], mine)));
        let first_op = ops.len();
        if plants && !got.is_empty() {
            let What::Plants { pack, key } = ks.kind.what else { continue };
            ops.push(plants_op(pack, key, &got));
            order_of_op.push(k);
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
                let mut op = thing_json(&ks.kind.what);
                op["op"] = json!("add");
                op["at"] = json!([r2(p.at[0]), r2(p.at[1] + lift), r2(p.at[2])]);
                if !matches!(ks.kind.what, What::Lamp { .. }) {
                    op["turn"] = json!([r2(p.yaw), 0, 0]);
                }
                ops.push(op);
                order_of_op.push(k);
            }
        }
        let mut a = json!({
            "order": k, "thing": thing_json(&ks.kind.what), "name": ks.kind.name, "class": ks.kind.class.word(), "where": o.rule.words(&target),
            "asked": o.count, "placed": got.len(), "apart": r2(o.apart), "turned": o.facing.word(), "ops": (first_op..ops.len()).collect::<Vec<_>>(),
        });
        if got.len() < o.count {
            a["short"] = json!(format!("only {} of {} found room by the rules (turned away: {})", got.len(), o.count, if refused.is_empty() { "none".to_string() } else { refused.iter().map(|(r, n)| format!("{n} by {r}")).collect::<Vec<_>>().join(", ") }));
        }
        answers.push(a);
    }
    // Then the bare patches left, in the style's terms (farther than its densities were measured within from
    // everything, as the looks check finds them): its commonest plant at the middle of each, until none is left.
    let fill = style.kinds.iter().enumerate().filter(|(_, k)| k.kind.class == Class::Plant && matches!(k.kind.what, What::Plants { .. })).max_by_key(|(_, k)| k.count);
    if let Some((_, fk)) = fill {
        let What::Plants { pack, key } = fk.kind.what else { unreachable!() };
        let mut pts = dressing_points(e, &homes);
        pts.extend(placed.iter().map(|(p, _)| *p));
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
            let k = orders.len();
            answers.push(json!({
                "order": k, "thing": thing_json(&fk.kind.what), "name": fk.kind.name, "class": fk.kind.class.word(), "where": "in the bare patches left",
                "asked": got.len(), "placed": got.len(), "apart": DRESSED_NEAR, "turned": "random", "ops": [ops.len()],
            }));
            ops.push(plants_op(pack, key, &got));
            order_of_op.push(k);
        }
    }
    let dressed: usize = answers.iter().filter_map(|a| a.get("placed").and_then(J::as_u64)).sum::<u64>() as usize;
    if ops.is_empty() {
        let mut out = answers;
        out.extend(fail(why("nothing found room by the style's rules", "give a bigger \"area\", or clear some of it"), Some(world)));
        return out;
    }
    // All of it through part 67's operations (all or none), or kept as a proposal, or tried without writing.
    // (No operation is placed by relation: each has its place from the scatter, so the batch needs no ground.)
    let batch = json!({"ops": ops});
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
            ids.entry(order_of_op.get(i).copied().unwrap_or(0)).or_default().push(id.clone());
        }
        if a.get("error").is_some() {
            answers.push(a);
        }
    }
    for a in &mut answers {
        if let Some(k) = a.get("order").and_then(J::as_u64).filter(|_| a.get("placed").is_some()) {
            a["ids"] = json!(ids.remove(&(k as usize)).unwrap_or_default());
        }
    }
    summary["like"] = json!(like);
    summary["dressed"] = json!(dressed);
    summary["orders"] = json!(orders.len());
    summary["area"] = json!([r2(bounds[0]), r2(bounds[1]), r2(bounds[2]), r2(bounds[3])]);
    summary["open"] = r2(target.area);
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
    // Solids inside each other.
    for (a, b, depth) in ls::overlaps(&solids) {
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
        if e.names.get(id).is_some_and(|n| n.starts_with("Room ") || n.starts_with("Plot ")) {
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
            eprintln!("{}", said(a));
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
        say_all(&[json!({"error": "--level-style needs a disc world's pack", "fix": "--level-style PACK [again] [--json] (docs/LEVEL-AI.md, Dressed like the game)"})], json_only);
        return 2;
    };
    let answers = style(pack, again);
    say_all(&answers, json_only);
    exit(&answers)
}

/// The words of `--level-dress` and a script's `dress`: `WORLD like PACK [area X0 Z0 X1 Z1] [seed N] [density D] [most
/// N] [dry] [propose] [again]` as a dressing's JSON (flags may have their dashes).
fn dress_words(words: &[&str], editing: Option<u32>) -> Result<J, Why> {
    let usage = "WORLD like PACK [area X0 Z0 X1 Z1] [seed N] [density D] [most N] [dry] [propose] [again] (docs/LEVEL-AI.md, Dressed like the game)";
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

/// `--level-dress WORLD like PACK [area X0 Z0 X1 Z1] [--seed N] [--density D] [--most N] [--dry] [--propose]
/// [--again] [--json]`, or `--level-dress FILE.json|-` (a dressing's JSON).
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
            ls::Kind { class: Class::Tree, what: What::Plants { pack: 900, key: 4 }, name: "trees".into(), size: 4.0 },
            ls::Kind { class: Class::Light, what: What::Lamp { colour: [255, 200, 100], strength: 1.0, radius: 15.0 }, name: "lamp".into(), size: 1.0 },
            ls::Kind { class: Class::Prop, what: What::Scenery { pack: 900, tree: 1, leaf: 2, piece: 3, solid: true }, name: "crate".into(), size: 1.5 },
            ls::Kind { class: Class::Prop, what: What::Model { pack: 900, object: 7 }, name: "barrel".into(), size: 1.0 },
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
        let m = Measured { style: ls::measure(&kinds, &samples, 5000.0, [0.0, 0.0, 80.0, 10.0], (1, 80.0), &mut Flat), name: Some("Test".into()), hash: 7, notes: Vec::new(), thickest: Some([4.0, 0.0, 5.0]) };
        let lines = style_lines(900, &m);
        let back = style_from(&lines).unwrap();
        assert_eq!(back.kinds.len(), m.style.kinds.len());
        for (a, b) in back.kinds.iter().zip(&m.style.kinds) {
            assert_eq!(a.kind.what, b.kind.what);
            assert_eq!(a.kind.class, b.kind.class);
            assert_eq!(a.count, b.count);
            assert!((a.per_1000 - b.per_1000).abs() < 1e-3);
            assert_eq!(a.turn.map(|t| t.word()), b.turn.map(|t| t.word()));
        }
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
}
