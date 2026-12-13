//! Navigation meshes for the user's own flat worlds (docs/EDITOR-ROADMAP.md part 42). The mesh is this build's own:
//! it is made from the user's pieces (the floor with its hills and sculpted terrain, the rocks, the solids and steps,
//! the deep water), not read from the disc, and how it is made is not the game's. What walks on it is the game's: the
//! meshes have the disc's form (SPEC-0018 Navigation meshes: triangles wound so that (x1 - x0)(z2 - z0) - (z1 - z0)(x2
//! - x0) > 0, the triangle across each edge or -1, and a route table giving the edge to leave by toward each other
//! triangle, SPEC-0056 Route table), so the townsfolk's and enemies' own walking (nav.rs, walker.rs) runs on them as
//! on a disc world's.
//!
//! How it is made:
//! 1. The floor (600 each way) is a grid of cells (1 unit by default), in blocks of 25 by 25. A block that no piece
//!    reaches (with a margin) is plain floor: one surface at height 0.
//! 2. In the other blocks each cell's column is sampled at its middle: the ground (`Land`), and each push box of the
//!    solids and rocks the vertical line passes through. The tops of what is solid are the surfaces; one is walkable
//!    when it looks up enough (`Settings::steep`, about 30 degrees), has the hero's height free over it, no deep
//!    water over it, and nothing solid reaching into that height at the cell's corners either (so a thin wall between
//!    two cells' middles still counts).
//! 3. Each surface is joined to the one in each side cell within a step (`Settings::climb`), when they are each
//!    other's nearest.
//! 4. Surfaces near a wall (a solid in the way) within `Settings::wall`, or near a drop, a steep slope or deep water
//!    within `Settings::edge`, are left out, so that walkers keep off the solids (the push that keeps characters out
//!    of them reaches 1 unit) and off the edges.
//! 5. The surfaces are gathered into rectangles of joined cells (one per plain block group, greedily in each other
//!    block; a plain block beside a sampled one on its own), each one cut into triangles that meet their neighbours'
//!    edge to edge: a rectangle's sides are split wherever the rectangle across them changes, so each piece of side
//!    is one triangle's edge on both sides, and the ring is cut by ears, the shortest cut first.
//! 6. Each set of triangles joined to each other is one mesh (the largest first), with its route table: the first
//!    step of the shortest way (from a triangle's middle through the middle of the edge it leaves by) from each
//!    triangle to each other.
//!
//! Not made: the added disc models' own walls and floors and the `solid box` round added models (they can move), a
//! cut's hole (a user's flat floor isn't cut), a moving or swinging hazard. A world built on a disc world's land
//! keeps that land's own meshes.

use crate::contact::BoxShape;
use crate::hero::Vec3;
use crate::level_edit::{Action, Edits, Hill, Land, Piece, Solid, Thing, Water, rock_boxes};
use crate::nav::NavMesh;
use crate::terrain::Terrain;
use std::collections::{BinaryHeap, HashMap};

/// What a user's world's mesh is made from: its solids, its hills (rocks among them), its sculpted ground and its
/// deep water.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub solids: Vec<Solid>,
    pub hills: Vec<Hill>,
    pub terrain: Option<Terrain>,
    pub waters: Vec<Water>,
}

/// How a mesh is made (this build's own numbers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// The cells' size.
    pub cell: f32,
    /// How far the mesh keeps from a solid's side: the reach of the push that keeps characters out of the solids
    /// (`level_edit::push_out_sideways`, radius 1).
    pub wall: f32,
    /// How far it keeps from a drop, a steep slope or deep water.
    pub edge: f32,
    /// The most a surface may rise or fall to the next cell's and still be walked onto (the hero's step onto a solid,
    /// `level_edit::STEP_OVER`, or a slope's rise over a cell where that is more).
    pub climb: f32,
    /// The free height a walkable surface needs over it (the hero's height, SPEC-0040).
    pub clearance: f32,
    /// The least upward part of a walkable surface's normal (`WALKER_STEEP`).
    pub steep: f32,
    /// The floor's half width.
    pub half: f32,
    /// How far the ground in one rectangle may rise or fall from its first cell's (the mesh's corners are at the
    /// ground's height, so a rectangle over a slope is drawn near it; walkers stand on the ground itself).
    pub land_level: f32,
    /// The most triangles a mesh may have: with `None` the whole world is made again with the next of `TRIES`, else
    /// such a mesh is left out.
    pub most: Option<usize>,
}

impl Settings {
    /// The usual settings with cells `cell` across.
    pub fn with_cell(cell: f32) -> Settings {
        Settings {
            cell,
            wall: 1.0,
            edge: 0.5,
            climb: crate::level_edit::STEP_OVER.max(0.75 * cell),
            clearance: crate::motion::HERO_HEIGHT,
            steep: WALKER_STEEP,
            half: crate::terrain::HALF,
            land_level: 0.3,
            most: None,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings::with_cell(1.0)
    }
}

/// The least upward part of a walker's ground's normal (about 29.5 degrees): a character's body slides back down
/// ground steeper than its friction holds (mu 0.6 of SPEC-0040's character records, motion.rs: about 31 degrees), so
/// the mesh keeps off it, though the hero walks up to `level_edit::LAND_STEEP` (35 degrees).
pub const WALKER_STEEP: f32 = 0.87;

/// Cells a block has each way.
pub const BLOCK_CELLS: i32 = 25;
/// Plain blocks a plain rectangle has at most each way.
pub const PLAIN_BLOCKS: i32 = 4;
/// The most triangles a mesh may have, so that its route table (a quarter of a byte for each pair of triangles) is
/// small and quick to make: past it the world is made again with the next of `TRIES`, and on the last a mesh still
/// bigger is left out. 12000 (it was 4000): a town of 59 houses (the user's Castle Town, 2026-12-12) has 7352 at
/// 2-unit cells, made in about 4 s on the mesh's own thread (a table of 13.5 MB); at 4000 it fell to 4-unit cells,
/// which a 4-wide street between houses doesn't hold, so six of its walkers stood off the mesh.
pub const MOST_TRIANGLES: usize = 12000;
/// The cells' size and the ground's `Settings::land_level` tried in turn.
pub const TRIES: [(f32, f32); 4] = [(1.0, 0.3), (2.0, 1.0), (4.0, 3.0), (4.0, f32::INFINITY)];
/// A mesh with less area than this (square units) is left out: a scrap a walker couldn't use.
pub const LEAST_AREA: f32 = 4.0;

/// A made world: its meshes (the largest first) and what went into them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built {
    pub meshes: Vec<NavMesh>,
    pub cell: f32,
    /// Cells sampled (those in the blocks pieces reach), walkable surfaces kept, rectangles, the scraps left out, and
    /// the meshes left out as too big (`MOST_TRIANGLES`).
    pub cells: usize,
    pub surfaces: usize,
    pub rects: usize,
    pub scraps: usize,
    pub too_big: usize,
}

impl Built {
    /// How many triangles in all.
    pub fn triangles(&self) -> usize {
        self.meshes.iter().map(NavMesh::len).sum()
    }

    /// A line about it.
    pub fn summary(&self) -> String {
        let sizes: Vec<String> = self.meshes.iter().map(|m| m.len().to_string()).collect();
        let big = if self.too_big > 0 { format!(", {} left out as too big", self.too_big) } else { String::new() };
        format!("{} meshes ({} triangles: {}), cells {} across, {} cells sampled, {} surfaces kept, {} rectangles{big}", self.meshes.len(), self.triangles(), if sizes.is_empty() { "none".into() } else { sizes.join(" ") }, self.cell, self.cells, self.surfaces, self.rects)
    }
}

impl Source {
    /// A user's world's: its solids, hills, sculpted ground and deep water.
    pub fn of(edits: &Edits) -> Source {
        let mut s = Source { terrain: edits.terrain.clone(), ..Default::default() };
        for p in edits.pieces.values() {
            match p {
                Piece::Solid(x) => s.solids.push(*x),
                Piece::Hill(x) => s.hills.push(*x),
                Piece::Water(w) if w.deep => s.waters.push(*w),
                _ => {}
            }
        }
        s
    }

    pub fn land(&self) -> Land<'_> {
        Land { hills: &self.hills, terrain: self.terrain.as_ref() }
    }

    /// The push boxes walkers meet: the solids' and the rocks'.
    pub fn boxes(&self) -> Vec<BoxShape> {
        let mut out: Vec<BoxShape> = self.solids.iter().flat_map(Solid::boxes).collect();
        out.extend(rock_boxes(self.land()));
        out
    }

    /// The meshes, with cells of 1 unit, or with the next of `TRIES` when a mesh would have more than
    /// `MOST_TRIANGLES`.
    pub fn build(&self) -> Built {
        for (k, &(cell, land_level)) in TRIES.iter().enumerate() {
            let last = k + 1 == TRIES.len();
            let s = Settings { land_level, most: last.then_some(MOST_TRIANGLES), ..Settings::with_cell(cell) };
            if let Some(b) = build_within(self, &s, !last) {
                return b;
            }
        }
        Built::default()
    }
}

const NONE: u32 = u32::MAX;
const PLAIN: u32 = u32::MAX - 1;
const LAND: u32 = u32::MAX;
/// +x, -x, +z, -z; the opposite of `d` is `d ^ 1`.
const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// A walkable surface of a cell: its height, what it is the top of (`LAND` or a box), the surface it is joined to in
/// each side cell (`NONE`, `PLAIN` or an item), its rectangle, and whether it is kept.
#[derive(Clone, Copy, Debug)]
struct Item {
    y: f32,
    src: u32,
    link: [u32; 4],
    rect: u32,
    alive: bool,
}

/// A block whose cells were sampled: where each cell's items and its solid spans start.
struct Work {
    first: Vec<u32>,
    solid_first: Vec<u32>,
    solid: Vec<(f32, f32)>,
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    i0: i32,
    k0: i32,
    i1: i32,
    k1: i32,
    plain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag {
    Inner,
    Out(Option<u32>),
}

struct Grid<'a> {
    s: Settings,
    n: i32,
    nb: i32,
    /// Per block: its `works` index, or None for plain floor.
    block: Vec<Option<u32>>,
    works: Vec<Work>,
    items: Vec<Item>,
    boxes: Vec<BoxShape>,
    land: Land<'a>,
    /// Per block: its plain rectangle.
    plain_rect: Vec<u32>,
}

/// Where the vertical line through (x, z) is inside a push box: its lowest and highest y, and the upward part of the
/// normal of the face it leaves the box by at the top.
fn column(b: &BoxShape, x: f32, z: f32) -> Option<(f32, f32, f32)> {
    let (mut lo, mut hi, mut up) = (f32::NEG_INFINITY, f32::INFINITY, 1.0);
    for j in 0..3 {
        let a = b.axes[j];
        let e = b.extents[j];
        let (emin, emax) = if e >= 0.0 { (0.0, e) } else { (e, 0.0) };
        let base = (x - b.origin[0]) * a[0] - b.origin[1] * a[1] + (z - b.origin[2]) * a[2];
        if a[1].abs() < 1e-6 {
            if base < emin - 1e-4 || base > emax + 1e-4 {
                return None;
            }
            continue;
        }
        let (y1, y2) = ((emin - base) / a[1], (emax - base) / a[1]);
        let (l, h, face) = if a[1] > 0.0 { (y1, y2, a[1]) } else { (y2, y1, -a[1]) };
        lo = lo.max(l);
        if h < hi {
            hi = h;
            up = face;
        }
    }
    (lo < hi).then_some((lo, hi, up))
}

/// The square on the floor a push box stands over: (lowest x, lowest z, highest x, highest z).
fn box_bounds(b: &BoxShape) -> [f32; 4] {
    let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for c in 0..8 {
        let mut p = b.origin;
        for (j, bit) in [1, 2, 4].into_iter().enumerate() {
            if c & bit != 0 {
                for (k, v) in p.iter_mut().enumerate() {
                    *v += b.axes[j][k] * b.extents[j];
                }
            }
        }
        r = [r[0].min(p[0]), r[1].min(p[2]), r[2].max(p[0]), r[3].max(p[2])];
    }
    r
}

/// The outline on the floor of a push box: the hull of its corners, anticlockwise.
fn footprint(b: &BoxShape) -> Vec<[f32; 2]> {
    let mut pts: Vec<[f32; 2]> = (0..8)
        .map(|c| {
            let mut p = b.origin;
            for (j, bit) in [1, 2, 4].into_iter().enumerate() {
                if c & bit != 0 {
                    for (k, v) in p.iter_mut().enumerate() {
                        *v += b.axes[j][k] * b.extents[j];
                    }
                }
            }
            [p[0], p[2]]
        })
        .collect();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5);
    if pts.len() < 3 {
        return pts;
    }
    let turn = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let mut hull: Vec<[f32; 2]> = Vec::with_capacity(pts.len() * 2);
    for pass in 0..2 {
        let start = hull.len();
        let order: Vec<[f32; 2]> = if pass == 0 { pts.clone() } else { pts.iter().rev().copied().collect() };
        for p in order {
            while hull.len() >= start + 2 && turn(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

/// The part of the outline `poly` inside the square (lowest x, lowest z, highest x, highest z).
fn clip(poly: &[[f32; 2]], r: [f32; 4]) -> Vec<[f32; 2]> {
    let mut out = poly.to_vec();
    for (axis, bound, keep_below) in [(0, r[0], false), (0, r[2], true), (1, r[1], false), (1, r[3], true)] {
        let inside = |p: [f32; 2]| if keep_below { p[axis] <= bound } else { p[axis] >= bound };
        let input = std::mem::take(&mut out);
        for (j, &p) in input.iter().enumerate() {
            let q = input[(j + 1) % input.len()];
            if inside(p) {
                out.push(p);
            }
            if inside(p) != inside(q) {
                let t = (bound - p[axis]) / (q[axis] - p[axis]);
                out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

/// Where a push box is over a cell's square (half `q` across, round (x, z)): its lowest and highest y over the part
/// of the square it stands over, or None when it stands over none of it.
fn over_square(b: &BoxShape, print: &[[f32; 2]], x: f32, z: f32, q: f32) -> Option<(f32, f32)> {
    let o = clip(print, [x - q, z - q, x + q, z + q]);
    if o.is_empty() {
        return None;
    }
    let n = o.len() as f32;
    let c = [o.iter().map(|p| p[0]).sum::<f32>() / n, o.iter().map(|p| p[1]).sum::<f32>() / n];
    let mut span: Option<(f32, f32)> = None;
    for p in o.iter().copied().chain(std::iter::once(c)) {
        let p = [p[0] + (c[0] - p[0]) * 0.02, p[1] + (c[1] - p[1]) * 0.02];
        if let Some((lo, hi, _)) = column(b, p[0], p[1]) {
            span = Some(span.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
        }
    }
    span
}

/// The square a (turned) water covers.
fn water_bounds(w: &Water) -> [f32; 4] {
    let (s, c) = w.place.turn[0].to_radians().sin_cos();
    let (a, b) = (w.place.size[0] * 0.5, w.place.size[2] * 0.5);
    let (ex, ez) = ((a * c).abs() + (b * s).abs(), (a * s).abs() + (b * c).abs());
    let [x, _, z] = w.place.at;
    [x - ex, z - ez, x + ex, z + ez]
}

fn grow(r: [f32; 4], d: f32) -> [f32; 4] {
    [r[0] - d, r[1] - d, r[2] + d, r[3] + d]
}

fn meets(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

/// Spans sorted and joined where they touch.
fn merged(mut v: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f32, f32)> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

/// The item of `items` nearest height `y` within `climb`.
fn nearest_item(items: &[Item], first: u32, y: f32, climb: f32) -> Option<u32> {
    items.iter().enumerate().filter(|(_, it)| (it.y - y).abs() <= climb).min_by(|a, b| (a.1.y - y).abs().total_cmp(&(b.1.y - y).abs())).map(|(k, _)| first + k as u32)
}

impl Grid<'_> {
    fn bc(&self) -> i32 {
        BLOCK_CELLS
    }

    fn block_of(&self, i: i32, k: i32) -> usize {
        ((k / self.bc()) * self.nb + i / self.bc()) as usize
    }

    fn inside(&self, i: i32, k: i32) -> bool {
        (0..self.n).contains(&i) && (0..self.n).contains(&k)
    }

    /// The items of cell (i, k): None for a plain cell.
    fn items_at(&self, i: i32, k: i32) -> Option<std::ops::Range<u32>> {
        let w = &self.works[self.block[self.block_of(i, k)]? as usize];
        let bc = self.bc();
        let c = ((k % bc) * bc + i % bc) as usize;
        Some(w.first[c]..w.first[c + 1])
    }

    fn solid_at(&self, i: i32, k: i32) -> &[(f32, f32)] {
        let Some(b) = self.block[self.block_of(i, k)] else { return &[] };
        let w = &self.works[b as usize];
        let bc = self.bc();
        let c = ((k % bc) * bc + i % bc) as usize;
        &w.solid[w.solid_first[c] as usize..w.solid_first[c + 1] as usize]
    }

    /// The surface joined to `r` (at cell (i, k)) across side `d`, kept ones only: `NONE`, `PLAIN` or an item.
    fn link_of(&self, i: i32, k: i32, r: u32, d: usize) -> u32 {
        if r != PLAIN {
            let q = self.items[r as usize].link[d];
            return if q == NONE || q == PLAIN || self.items[q as usize].alive { q } else { NONE };
        }
        let (ni, nk) = (i + DIRS[d].0, k + DIRS[d].1);
        if !self.inside(ni, nk) {
            return NONE;
        }
        match self.items_at(ni, nk) {
            None => PLAIN,
            Some(range) => range.into_iter().find(|&q| self.items[q as usize].alive && self.items[q as usize].link[d ^ 1] == PLAIN).unwrap_or(NONE),
        }
    }

    /// What `r` reaches one cell away by (dx, dz) (a corner through either side cell): the surface there or `NONE`,
    /// and whether that cell is on the floor.
    fn reach(&self, i: i32, k: i32, r: u32, dx: i32, dz: i32) -> (u32, bool) {
        let on = self.inside(i + dx, k + dz);
        let side = |dx: i32, dz: i32| DIRS.iter().position(|&d| d == (dx, dz)).unwrap_or(0);
        if dx == 0 || dz == 0 {
            return (self.link_of(i, k, r, side(dx, dz)), on);
        }
        for (a, b) in [((dx, 0), (0, dz)), ((0, dz), (dx, 0))] {
            let m = self.link_of(i, k, r, side(a.0, a.1));
            if m != NONE {
                let q = self.link_of(i + a.0, k + a.1, m, side(b.0, b.1));
                if q != NONE {
                    return (q, on);
                }
            }
        }
        (NONE, on)
    }

    fn x_of(&self, ci: i32) -> f32 {
        -self.s.half + ci as f32 * self.s.cell * 0.5
    }

    /// The item of rectangle `id` in cell (i, k).
    fn item_in(&self, i: i32, k: i32, id: u32) -> Option<u32> {
        self.items_at(i, k)?.into_iter().find(|&q| self.items[q as usize].rect == id)
    }

    /// The rectangle across side `d` of rectangle `id`'s cell (i, k), if its surface is joined there.
    fn across(&self, i: i32, k: i32, rect: &Rect, id: u32, d: usize) -> Option<u32> {
        let r = if rect.plain { PLAIN } else { self.item_in(i, k, id)? };
        let q = self.link_of(i, k, r, d);
        let (ni, nk) = (i + DIRS[d].0, k + DIRS[d].1);
        match q {
            NONE => None,
            PLAIN => Some(self.plain_rect[self.block_of(ni, nk)]),
            q => Some(self.items[q as usize].rect),
        }
    }

    /// The height of rectangle `id`'s surface at the doubled grid point (ci, ck).
    fn height(&self, rect: &Rect, id: u32, ci: i32, ck: i32) -> f32 {
        if rect.plain {
            return 0.0;
        }
        let (i, k) = ((ci / 2).clamp(rect.i0, rect.i1 - 1), (ck / 2).clamp(rect.k0, rect.k1 - 1));
        let Some(q) = self.item_in(i, k, id) else { return 0.0 };
        let it = self.items[q as usize];
        let (x, z) = (self.x_of(ci), self.x_of(ck));
        if it.src == LAND {
            return self.land.height(x, z);
        }
        match column(&self.boxes[it.src as usize], x, z) {
            Some((_, hi, _)) if (hi - it.y).abs() < 2.0 => hi,
            _ => it.y,
        }
    }
}

/// The meshes of a world made from `src` with settings `s`.
pub fn build(src: &Source, s: &Settings) -> Built {
    build_within(src, s, false).unwrap_or_default()
}

/// `build`, or None (with `give_up`) as soon as a mesh has more than `MOST_TRIANGLES`, before its route table.
fn build_within(src: &Source, s: &Settings, give_up: bool) -> Option<Built> {
    let land = src.land();
    let boxes = src.boxes();
    let n = ((2.0 * s.half / s.cell).round() as i32).max(1);
    let bc = BLOCK_CELLS;
    let nb = (n + bc - 1) / bc;
    // 1. The blocks the pieces reach.
    let pad = s.wall.max(s.edge) + 3.0 * s.cell;
    let mut reach: Vec<[f32; 4]> = boxes.iter().map(box_bounds).collect();
    reach.extend(src.hills.iter().filter(|h| !h.is_rock()).map(Hill::bounds));
    if let Some(t) = &src.terrain {
        let size = crate::terrain::BLOCK;
        reach.extend(t.block_keys().map(|(bx, bz)| [bx as f32 * size - t.cell, bz as f32 * size - t.cell, (bx + 1) as f32 * size + t.cell, (bz + 1) as f32 * size + t.cell]));
    }
    reach.extend(src.waters.iter().map(water_bounds));
    let reach: Vec<[f32; 4]> = reach.into_iter().map(|r| grow(r, pad)).collect();
    let block_rect = |bx: i32, bz: i32| {
        let lo = |b: i32| -s.half + (b * bc) as f32 * s.cell;
        let hi = |b: i32| -s.half + ((b + 1) * bc).min(n) as f32 * s.cell;
        [lo(bx), lo(bz), hi(bx), hi(bz)]
    };
    let bounds: Vec<[f32; 4]> = boxes.iter().map(box_bounds).collect();
    let prints: Vec<Vec<[f32; 2]>> = boxes.iter().map(footprint).collect();
    let mut g = Grid { s: *s, n, nb, block: vec![None; (nb * nb) as usize], works: Vec::new(), items: Vec::new(), boxes, land, plain_rect: vec![NONE; (nb * nb) as usize] };
    let mut built = Built { cell: s.cell, ..Default::default() };
    // 2. Each cell's surfaces in those blocks.
    for bz in 0..nb {
        for bx in 0..nb {
            let br = block_rect(bx, bz);
            if !reach.iter().any(|r| meets(*r, br)) {
                continue;
            }
            let near = grow(br, s.cell);
            let hills: Vec<Hill> = src.hills.iter().filter(|h| !h.is_rock() && meets(h.bounds(), near)).copied().collect();
            let local = Land { hills: &hills, terrain: src.terrain.as_ref() };
            let near_boxes: Vec<usize> = (0..g.boxes.len()).filter(|&b| meets(bounds[b], near)).collect();
            let waters: Vec<&Water> = src.waters.iter().filter(|w| meets(water_bounds(w), near)).collect();
            let mut work = Work { first: Vec::with_capacity((bc * bc + 1) as usize), solid_first: Vec::with_capacity((bc * bc + 1) as usize), solid: Vec::new() };
            // The land's heights at the cells' corners (for the slope).
            let corner = |i: i32, k: i32| local.height(-s.half + i as f32 * s.cell, -s.half + k as f32 * s.cell);
            let (i0, k0) = (bx * bc, bz * bc);
            let corners: Vec<f32> = (0..=bc).flat_map(|dk| (0..=bc).map(move |di| (di, dk))).map(|(di, dk)| corner(i0 + di, k0 + dk)).collect();
            let q = 0.49 * s.cell;
            for dk in 0..bc {
                for di in 0..bc {
                    work.first.push(g.items.len() as u32);
                    work.solid_first.push(work.solid.len() as u32);
                    let (i, k) = (i0 + di, k0 + dk);
                    if !g.inside(i, k) {
                        continue;
                    }
                    built.cells += 1;
                    let (x, z) = (-s.half + (i as f32 + 0.5) * s.cell, -s.half + (k as f32 + 0.5) * s.cell);
                    let h = local.height(x, z);
                    let c = |a: i32, b: i32| corners[((dk + b) * (bc + 1) + di + a) as usize];
                    let gx = (c(1, 0) + c(1, 1) - c(0, 0) - c(0, 1)) / (2.0 * s.cell);
                    let gz = (c(0, 1) + c(1, 1) - c(0, 0) - c(1, 0)) / (2.0 * s.cell);
                    let land_up = 1.0 / (1.0 + gx * gx + gz * gz).sqrt();
                    // What is solid in the column at the middle: the ground, then the boxes.
                    let mut cols: Vec<(f32, f32, f32, u32)> = vec![(f32::NEG_INFINITY, h, land_up, LAND)];
                    let mut spans = Vec::new();
                    for &b in &near_boxes {
                        if let Some((lo, hi, up)) = column(&g.boxes[b], x, z) {
                            cols.push((lo, hi, up, b as u32));
                            spans.push((lo, hi));
                        }
                        if meets(bounds[b], [x - q, z - q, x + q, z + q]) {
                            spans.extend(over_square(&g.boxes[b], &prints[b], x, z, q));
                        }
                    }
                    let spans = merged(spans);
                    cols.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut groups: Vec<(f32, f32, f32, u32)> = Vec::new();
                    for (lo, hi, up, src) in cols {
                        match groups.last_mut() {
                            Some(gr) if lo <= gr.1 + 0.05 => {
                                if hi > gr.1 {
                                    (gr.1, gr.2, gr.3) = (hi, up, src);
                                }
                            }
                            _ => groups.push((lo, hi, up, src)),
                        }
                    }
                    for (n_, gr) in groups.iter().enumerate() {
                        let t = gr.1;
                        let free = groups.get(n_ + 1).map_or(f32::INFINITY, |next| next.0) - t;
                        let blocked = spans.iter().any(|&(lo, hi)| lo < t + s.clearance && hi > t + s.climb);
                        let wet = waters.iter().any(|w| w.covers(x, z) && w.place.at[1] >= t - 0.01);
                        if gr.2 >= s.steep && free >= s.clearance && !blocked && !wet && t.is_finite() {
                            g.items.push(Item { y: t, src: gr.3, link: [NONE; 4], rect: NONE, alive: true });
                        }
                    }
                    work.solid.extend(spans);
                }
            }
            work.first.push(g.items.len() as u32);
            work.solid_first.push(work.solid.len() as u32);
            g.block[(bz * nb + bx) as usize] = Some(g.works.len() as u32);
            g.works.push(work);
        }
    }
    // 3. Each surface joined to its nearest in each side cell, where each is the other's nearest.
    for k in 0..n {
        for i in 0..n {
            let Some(range) = g.items_at(i, k) else { continue };
            for p in range.clone() {
                let y = g.items[p as usize].y;
                for (d, &(dx, dz)) in DIRS.iter().enumerate() {
                    let (ni, nk) = (i + dx, k + dz);
                    if !g.inside(ni, nk) {
                        continue;
                    }
                    let mine = &g.items[range.start as usize..range.end as usize];
                    let link = match g.items_at(ni, nk) {
                        None => {
                            if nearest_item(mine, range.start, 0.0, s.climb) == Some(p) {
                                PLAIN
                            } else {
                                NONE
                            }
                        }
                        Some(other) => {
                            let theirs = &g.items[other.start as usize..other.end as usize];
                            match nearest_item(theirs, other.start, y, s.climb) {
                                Some(q) if nearest_item(mine, range.start, g.items[q as usize].y, s.climb) == Some(p) => q,
                                _ => NONE,
                            }
                        }
                    };
                    g.items[p as usize].link[d] = link;
                }
            }
        }
    }
    // 4. The surfaces near a wall or an edge left out.
    let mut wall = vec![f32::INFINITY; g.items.len()];
    let mut edge = vec![f32::INFINITY; g.items.len()];
    let eight: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
    let mut at = vec![(0i32, 0i32); g.items.len()];
    for k in 0..n {
        for i in 0..n {
            let Some(range) = g.items_at(i, k) else { continue };
            for p in range {
                at[p as usize] = (i, k);
                let y = g.items[p as usize].y;
                for &(dx, dz) in &eight {
                    let (q, on) = g.reach(i, k, p, dx, dz);
                    if q != NONE || !on {
                        continue;
                    }
                    let d = if dx != 0 && dz != 0 { s.cell * std::f32::consts::FRAC_1_SQRT_2 } else { s.cell * 0.5 };
                    let walled = g.solid_at(i + dx, k + dz).iter().any(|&(lo, hi)| lo < y + s.clearance && hi > y + s.climb);
                    let v = if walled { &mut wall } else { &mut edge };
                    v[p as usize] = v[p as usize].min(d);
                }
            }
        }
    }
    // A cell is left out when its middle is nearer than the margin and half a cell, so that what is kept ends the
    // margin away at least.
    for (dist, margin) in [(&mut wall, s.wall + 0.5 * s.cell - 1e-4), (&mut edge, s.edge + 0.5 * s.cell - 1e-4)] {
        let mut heap: BinaryHeap<(std::cmp::Reverse<u32>, u32)> = dist.iter().enumerate().filter(|(_, d)| d.is_finite()).map(|(p, d)| (std::cmp::Reverse(d.to_bits()), p as u32)).collect();
        while let Some((std::cmp::Reverse(bits), p)) = heap.pop() {
            let d = f32::from_bits(bits);
            if d > dist[p as usize] || d >= margin {
                continue;
            }
            let (i, k) = at[p as usize];
            for &(dx, dz) in &eight {
                let (q, _) = g.reach(i, k, p, dx, dz);
                if q == NONE || q == PLAIN {
                    continue;
                }
                let nd = d + if dx != 0 && dz != 0 { s.cell * std::f32::consts::SQRT_2 } else { s.cell };
                if nd < dist[q as usize] {
                    dist[q as usize] = nd;
                    heap.push((std::cmp::Reverse(nd.to_bits()), q));
                }
            }
        }
        for (p, d) in dist.iter().enumerate() {
            if *d < margin {
                g.items[p].alive = false;
            }
        }
    }
    built.surfaces = g.items.iter().filter(|it| it.alive).count();
    // 5. The rectangles: the plain blocks in groups, then greedily in each sampled block.
    let mut rects: Vec<Rect> = Vec::new();
    for bz in 0..nb {
        for bx in 0..nb {
            let free = |g: &Grid, x: i32, z: i32| x < nb && z < nb && g.block[(z * nb + x) as usize].is_none() && g.plain_rect[(z * nb + x) as usize] == NONE;
            if !free(&g, bx, bz) {
                continue;
            }
            // A plain block beside a sampled one is a rectangle of its own, so that no big triangle meets the small
            // ones there (the route table measures between the triangles).
            let near = |g: &Grid, x: i32, z: i32| (-1..=1).any(|dz| (-1..=1).any(|dx| (0..nb).contains(&(x + dx)) && (0..nb).contains(&(z + dz)) && g.block[((z + dz) * nb + x + dx) as usize].is_some()));
            let wide = |g: &Grid, x: i32, z: i32| free(g, x, z) && !near(g, x, z);
            let most = if near(&g, bx, bz) { 1 } else { PLAIN_BLOCKS };
            let mut w = 1;
            while w < most && wide(&g, bx + w, bz) {
                w += 1;
            }
            let mut h = 1;
            while h < most && (bx..bx + w).all(|x| wide(&g, x, bz + h)) {
                h += 1;
            }
            let id = rects.len() as u32;
            for z in bz..bz + h {
                for x in bx..bx + w {
                    g.plain_rect[(z * nb + x) as usize] = id;
                }
            }
            rects.push(Rect { i0: bx * bc, k0: bz * bc, i1: ((bx + w) * bc).min(n), k1: ((bz + h) * bc).min(n), plain: true });
        }
    }
    for bz in 0..nb {
        for bx in 0..nb {
            if g.block[(bz * nb + bx) as usize].is_none() {
                continue;
            }
            let (bi1, bk1) = (((bx + 1) * bc).min(n), ((bz + 1) * bc).min(n));
            for k in bz * bc..bk1 {
                for i in bx * bc..bi1 {
                    let Some(range) = g.items_at(i, k) else { continue };
                    for p in range {
                        let it = g.items[p as usize];
                        if !it.alive || it.rect != NONE {
                            continue;
                        }
                        // A rectangle holds the top of one thing, and of the ground only where it is nearly level
                        // (so that its corners' heights draw it).
                        let free = |g: &Grid, q: u32| {
                            q != NONE && q != PLAIN && {
                                let o = g.items[q as usize];
                                o.alive && o.rect == NONE && o.src == it.src && (o.src != LAND || (o.y - it.y).abs() <= s.land_level)
                            }
                        };
                        let mut row = vec![p];
                        while i + (row.len() as i32) < bi1 {
                            let last = *row.last().unwrap_or(&p);
                            let q = g.link_of(i + row.len() as i32 - 1, k, last, 0);
                            if !free(&g, q) {
                                break;
                            }
                            row.push(q);
                        }
                        let mut rows = vec![row];
                        while k + (rows.len() as i32) < bk1 {
                            let kk = k + rows.len() as i32 - 1;
                            let last = &rows[rows.len() - 1];
                            let next: Vec<u32> = last.iter().enumerate().map(|(j, &r)| g.link_of(i + j as i32, kk, r, 2)).collect();
                            let ok = next.iter().all(|&q| free(&g, q)) && next.windows(2).enumerate().all(|(j, w)| g.link_of(i + j as i32, kk + 1, w[0], 0) == w[1]);
                            if !ok {
                                break;
                            }
                            rows.push(next);
                        }
                        let id = rects.len() as u32;
                        for q in rows.iter().flatten() {
                            g.items[*q as usize].rect = id;
                        }
                        rects.push(Rect { i0: i, k0: k, i1: i + rows[0].len() as i32, k1: k + rows.len() as i32, plain: false });
                    }
                }
            }
        }
    }
    built.rects = rects.len();
    // 6. Each rectangle cut into triangles that meet their neighbours edge to edge.
    let mut tris: Vec<[Vec3; 3]> = Vec::new();
    let mut nbrs: Vec<[i32; 3]> = Vec::new();
    let mut open: HashMap<(u32, u32, (i32, i32), (i32, i32)), (usize, usize)> = HashMap::new();
    for (id, r) in rects.iter().enumerate() {
        let id = id as u32;
        // The sides, anticlockwise from the low corner: each side's cells with the side they look out of.
        let mut ring: Vec<((i32, i32), Tag)> = Vec::new();
        let sides: [(Vec<(i32, i32)>, usize, (i32, i32)); 4] = [
            ((r.i0..r.i1).map(|i| (i, r.k0)).collect(), 3, (1, 0)),
            ((r.k0..r.k1).map(|k| (r.i1 - 1, k)).collect(), 0, (0, 1)),
            ((r.i0..r.i1).rev().map(|i| (i, r.k1 - 1)).collect(), 2, (-1, 0)),
            ((r.k0..r.k1).rev().map(|k| (r.i0, k)).collect(), 1, (0, -1)),
        ];
        let start = [(r.i0, r.k0), (r.i1, r.k0), (r.i1, r.k1), (r.i0, r.k1)];
        for (e, (cells, d, step)) in sides.iter().enumerate() {
            let mut v = start[e];
            let mut last: Option<Option<u32>> = None;
            for &(i, k) in cells {
                let o = g.across(i, k, r, id, *d);
                if last != Some(o) {
                    ring.push(((2 * v.0, 2 * v.1), Tag::Out(o)));
                    last = Some(o);
                }
                v = (v.0 + step.0, v.1 + step.1);
            }
        }
        // Ears cut off the ring, the shortest cut first, so that no triangle runs long and thin across the rectangle
        // (the route table measures between the triangles); a cut never runs through another corner of the ring.
        let mut out: Vec<([(i32, i32); 3], [Tag; 3])> = Vec::new();
        let cross = |a: (i32, i32), b: (i32, i32), c: (i32, i32)| (b.0 - a.0) as i64 * (c.1 - a.1) as i64 - (b.1 - a.1) as i64 * (c.0 - a.0) as i64;
        let mut poly = ring;
        while poly.len() >= 3 {
            let n = poly.len();
            let mut best: Option<(i64, usize)> = None;
            for j in 0..n {
                let (jp, jn) = ((j + n - 1) % n, (j + 1) % n);
                let (p, v, q) = (poly[jp].0, poly[j].0, poly[jn].0);
                if cross(p, v, q) <= 0 {
                    continue;
                }
                let inside = |x: (i32, i32)| cross(p, v, x) >= 0 && cross(v, q, x) >= 0 && cross(q, p, x) >= 0;
                if (0..n).any(|w| w != j && w != jp && w != jn && inside(poly[w].0)) {
                    continue;
                }
                let cut = ((q.0 - p.0) as i64).pow(2) + ((q.1 - p.1) as i64).pow(2);
                if best.is_none_or(|(b, _)| cut < b) {
                    best = Some((cut, j));
                }
            }
            let Some((_, j)) = best else {
                // Not met in a rectangle's ring (some corner always makes an ear); what is left is not walked.
                break;
            };
            let (jp, jn) = ((j + n - 1) % n, (j + 1) % n);
            let back = if n == 3 { poly[jn].1 } else { Tag::Inner };
            out.push(([poly[jp].0, poly[j].0, poly[jn].0], [poly[jp].1, poly[j].1, back]));
            poly[jp].1 = Tag::Inner;
            poly.remove(j);
            if n == 3 {
                break;
            }
        }
        for (v, tags) in out {
            let t = tris.len();
            tris.push(v.map(|(ci, ck)| [g.x_of(ci), g.height(r, id, ci, ck), g.x_of(ck)]));
            nbrs.push([-1; 3]);
            for e in 0..3 {
                let (a, b) = (v[e], v[(e + 1) % 3]);
                let (a, b) = if a <= b { (a, b) } else { (b, a) };
                let key = match tags[e] {
                    Tag::Inner => (id, id, a, b),
                    Tag::Out(Some(o)) => (id.min(o), id.max(o), a, b),
                    Tag::Out(None) => continue,
                };
                match open.remove(&key) {
                    Some((u, f)) => {
                        nbrs[t][e] = u as i32;
                        nbrs[u][f] = t as i32;
                    }
                    None => {
                        open.insert(key, (t, e));
                    }
                }
            }
        }
    }
    // 7. The meshes: each set of joined triangles, with its route table.
    let mut comp = vec![usize::MAX; tris.len()];
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for t0 in 0..tris.len() {
        if comp[t0] != usize::MAX {
            continue;
        }
        let c = groups.len();
        let mut list = vec![t0];
        comp[t0] = c;
        let mut j = 0;
        while j < list.len() {
            for &nb_ in &nbrs[list[j]] {
                if nb_ >= 0 && comp[nb_ as usize] == usize::MAX {
                    comp[nb_ as usize] = c;
                    list.push(nb_ as usize);
                }
            }
            j += 1;
        }
        groups.push(list);
    }
    let area = |t: &[Vec3; 3]| 0.5 * ((t[1][0] - t[0][0]) * (t[2][2] - t[0][2]) - (t[1][2] - t[0][2]) * (t[2][0] - t[0][0]));
    if give_up && groups.iter().any(|g| g.len() > MOST_TRIANGLES) {
        return None;
    }
    for list in groups {
        if list.iter().map(|&t| area(&tris[t])).sum::<f32>() < LEAST_AREA {
            built.scraps += 1;
            continue;
        }
        if s.most.is_some_and(|most| list.len() > most) {
            built.too_big += 1;
            continue;
        }
        let mut index = HashMap::new();
        for (new, &old) in list.iter().enumerate() {
            index.insert(old, new as i32);
        }
        let triangles: Vec<[Vec3; 3]> = list.iter().map(|&t| tris[t]).collect();
        let neighbours: Vec<[i32; 3]> = list.iter().map(|&t| nbrs[t].map(|o| if o < 0 { -1 } else { index[&(o as usize)] })).collect();
        let mut m = NavMesh { kind: 1, triangles, neighbours, table: Vec::new() };
        m.table = route_table(&m);
        built.meshes.push(m);
    }
    built.meshes.sort_by_key(|m| std::cmp::Reverse(m.len()));
    Some(built)
}

/// SPEC-0056 Route table for a mesh of this build's: for each ordered pair (a, b) the edge of a to leave by on the
/// shortest way to b, each step measured from a triangle's middle to the middle of the edge it leaves by and on to the
/// next triangle's middle; two bits each, pair (a, b) at bit 2(aT + b), the low bit first.
pub fn route_table(m: &NavMesh) -> Vec<u8> {
    let t = m.len();
    let mut table = vec![0u8; (2 * t * t).div_ceil(8)];
    let mid: Vec<Vec3> = (0..t).map(|k| m.centroid(k)).collect();
    let flat = |p: Vec3, q: Vec3| (p[0] - q[0]).hypot(p[2] - q[2]);
    let w = |a: usize, b: usize| match m.neighbours[a].iter().position(|&n| n == b as i32) {
        Some(e) => {
            let (p, q) = (m.triangles[a][e], m.triangles[a][(e + 1) % 3]);
            let half = [(p[0] + q[0]) * 0.5, 0.0, (p[2] + q[2]) * 0.5];
            flat(mid[a], half) + flat(half, mid[b])
        }
        None => flat(mid[a], mid[b]),
    };
    let mut dist = vec![f32::INFINITY; t];
    let mut toward = vec![usize::MAX; t];
    let mut heap: BinaryHeap<(std::cmp::Reverse<u32>, std::cmp::Reverse<usize>)> = BinaryHeap::new();
    for b in 0..t {
        dist.iter_mut().for_each(|d| *d = f32::INFINITY);
        toward.iter_mut().for_each(|d| *d = usize::MAX);
        dist[b] = 0.0;
        heap.push((std::cmp::Reverse(0), std::cmp::Reverse(b)));
        while let Some((std::cmp::Reverse(bits), std::cmp::Reverse(u))) = heap.pop() {
            if f32::from_bits(bits) > dist[u] {
                continue;
            }
            for &v in &m.neighbours[u] {
                if v < 0 {
                    continue;
                }
                let v = v as usize;
                let nd = dist[u] + w(u, v);
                if nd < dist[v] {
                    dist[v] = nd;
                    toward[v] = u;
                    heap.push((std::cmp::Reverse(nd.to_bits()), std::cmp::Reverse(v)));
                }
            }
        }
        for a in 0..t {
            if a == b || toward[a] == usize::MAX {
                continue;
            }
            let e = m.neighbours[a].iter().position(|&n| n == toward[a] as i32).unwrap_or(0);
            let k = 2 * (a * t + b);
            table[k / 8] |= (e as u8) << (k % 8);
        }
    }
    table
}

/// The mesh a walker standing at `p` takes, and its triangle there: the first ground mesh holding it (the townsfolk's
/// pick, SPEC-0056; an enemy's that doesn't fly, SPEC-0038 Navmesh pick).
pub fn pick(meshes: &[NavMesh], p: Vec3) -> Option<(usize, usize)> {
    meshes.iter().enumerate().filter(|(_, m)| m.kind == 1).find_map(|(i, m)| m.first_holding(p).map(|t| (i, t)))
}

/// The triangles a walker passes from triangle `a` to `b` by the mesh's route table (SPEC-0056 Route table), both
/// ends in; None when the table has no way.
pub fn route_path(m: &NavMesh, a: usize, b: usize) -> Option<Vec<usize>> {
    let mut path = vec![a];
    while *path.last()? != b {
        let at = *path.last()?;
        let n = *m.neighbours.get(at)?.get(m.route(at, b)?)?;
        if n < 0 || path.len() > m.len() {
            return None;
        }
        path.push(n as usize);
    }
    Some(path)
}

/// The height of triangle `t`'s plane at (x, z).
pub fn height_at(m: &NavMesh, t: usize, x: f32, z: f32) -> f32 {
    let [a, b, c] = m.triangles[t];
    let d = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]);
    if d.abs() < 1e-9 {
        return a[1];
    }
    let u = ((x - a[0]) * (c[2] - a[2]) - (z - a[2]) * (c[0] - a[0])) / d;
    let v = ((b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0])) / d;
    a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1])
}

/// Where a level's characters would walk with no way there on its meshes: for each a piece's id (the event with the
/// walk, or the walking path) and what is wrong. A character's walks start where it is added, or where an event puts
/// or moves it; a walk goes wrong when no mesh holds its point, or when none of those starts is on the mesh that does.
/// A spawner goes wrong when no mesh holds any of its area.
pub fn walk_problems(edits: &Edits, meshes: &[NavMesh]) -> Vec<(u32, String)> {
    let point = |id: u32| match edits.pieces.get(&id) {
        Some(Piece::Point(p)) => Some(p.place.at),
        _ => None,
    };
    let mut starts: std::collections::BTreeMap<u32, Vec<Vec3>> = Default::default();
    for (&id, p) in &edits.pieces {
        match p {
            Piece::Added(a) if matches!(a.thing, Thing::Character { .. }) => starts.entry(id).or_default().push(a.place.at),
            Piece::Event(e) => {
                for a in &e.actions {
                    if let Action::Place { id, point: k } | Action::Move { id, point: k, .. } = a {
                        starts.entry(*id).or_default().extend(point(*k));
                    }
                }
            }
            _ => {}
        }
    }
    let mesh_of = |who: u32| -> Vec<usize> { starts.get(&who).into_iter().flatten().filter_map(|&s| pick(meshes, s)).map(|(m, _)| m).collect() };
    let reaches = |who: u32, p: Vec3| mesh_of(who).iter().any(|&m| meshes[m].first_holding(p).is_some());
    let on_any = |p: Vec3| meshes.iter().any(|m| m.kind == 1 && m.first_holding(p).is_some());
    let mut out = Vec::new();
    for (&id, p) in &edits.pieces {
        match p {
            Piece::Event(e) => {
                for a in &e.actions {
                    let Action::Walk { who: Some(who), point: k, .. } = a else { continue };
                    let (Some(at), true) = (point(*k), starts.contains_key(who)) else { continue };
                    if !on_any(at) {
                        out.push((id, format!("walk {who} {k}: point {k} is off the walking mesh (in or by a solid, on a slope too steep, by a drop or in deep water), so the walk can't end there")));
                    } else if mesh_of(*who).is_empty() {
                        out.push((id, format!("walk {who} {k}: character {who} stands off the walking mesh, so it can't find its way")));
                    } else if !reaches(*who, at) {
                        out.push((id, format!("walk {who} {k}: there is no way on the walking mesh from where character {who} is to point {k}")));
                    }
                }
            }
            Piece::Added(a) => {
                let Some(Piece::Path(path)) = a.walks.and_then(|w| edits.pieces.get(&w)) else { continue };
                let w = a.walks.unwrap_or(0);
                if let Some(k) = path.world_points().iter().position(|&q| !reaches(id, q)) {
                    out.push((w, format!("character {id} walks path {w}, whose point {} is off its walking mesh or has no way to it", k + 1)));
                }
            }
            // Part 58: a spawner's enemies come on the walking mesh where its area has some (play/encounter.rs), so an
            // area none of it reaches brings enemies that stand where they come, as the bandits put in Meridell
            // Village's river did.
            Piece::Spawner(x) => {
                let [w, _, d] = x.place.size;
                let [ax, _, az] = x.place.axes();
                let at = x.place.at;
                let grid = (0..5).flat_map(|i| (0..5).map(move |j| ((i as f32 / 4.0 - 0.5) * w, (j as f32 / 4.0 - 0.5) * d)));
                if !grid.map(|(u, v)| [at[0] + ax[0] * u + az[0] * v, at[1], at[2] + ax[2] * u + az[2] * v]).any(on_any) {
                    out.push((id, format!("spawner {id}'s area is off the walking mesh (in or by a solid, in deep water, off the land or where its walkers don't go), so its enemies can't walk from where they come")));
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_edit::{Place, Shape};

    fn small() -> Settings {
        Settings { half: 40.0, ..Settings::default() }
    }

    fn solid(shape: Shape, at: Vec3, yaw: f32, size: Vec3) -> Solid {
        Solid { shape, place: Place { at, turn: [yaw, 0.0, 0.0], size }, invisible: false }
    }

    fn on(b: &Built, p: Vec3) -> Option<(usize, usize)> {
        b.meshes.iter().enumerate().find_map(|(i, m)| m.locate_full(p).map(|t| (i, t)))
    }

    /// Every mesh in the disc's form: wound as SPEC-0018 says, each link answered, each route edge leading to a
    /// neighbour, and the route from every triangle reaching every other.
    fn sound(b: &Built) {
        for m in &b.meshes {
            for (t, [a, bb, c]) in m.triangles.iter().enumerate() {
                assert!((bb[0] - a[0]) * (c[2] - a[2]) - (bb[2] - a[2]) * (c[0] - a[0]) > 0.0, "triangle {t} wound the wrong way");
                for e in 0..3 {
                    let n = m.neighbours[t][e];
                    if n >= 0 {
                        assert!(m.neighbours[n as usize].contains(&(t as i32)), "link {t} -> {n} not answered");
                        // The shared edge has the same ends.
                        let (p, q) = (m.triangles[t][e], m.triangles[t][(e + 1) % 3]);
                        let f = m.neighbours[n as usize].iter().position(|&x| x == t as i32).unwrap();
                        let (r, s) = (m.triangles[n as usize][f], m.triangles[n as usize][(f + 1) % 3]);
                        assert!((p[0] - s[0]).abs() < 1e-4 && (p[2] - s[2]).abs() < 1e-4 && (q[0] - r[0]).abs() < 1e-4 && (q[2] - r[2]).abs() < 1e-4, "edge {t}:{e} and {n}:{f} differ");
                    }
                }
            }
            let t = m.len();
            for a in 0..t {
                for bb in 0..t {
                    let mut at = a;
                    let mut steps = 0;
                    while at != bb {
                        let e = m.route(at, bb).unwrap();
                        let n = m.neighbours[at][e];
                        assert!(n >= 0, "route {a} -> {bb} leaves {at} by a border");
                        at = n as usize;
                        steps += 1;
                        assert!(steps <= t, "route {a} -> {bb} goes round");
                    }
                }
            }
        }
    }

    #[test]
    fn an_empty_world_is_one_mesh_over_the_floor() {
        let b = build(&Source::default(), &small());
        assert_eq!(b.meshes.len(), 1);
        sound(&b);
        let area: f32 = b.meshes[0].triangles.iter().map(|t| 0.5 * ((t[1][0] - t[0][0]) * (t[2][2] - t[0][2]) - (t[1][2] - t[0][2]) * (t[2][0] - t[0][0]))).sum();
        assert!((area - 80.0 * 80.0).abs() < 1.0, "{area}");
        assert!(on(&b, [39.9, 0.0, -39.9]).is_some() && on(&b, [0.0, 0.0, 0.0]).is_some());
    }

    #[test]
    fn a_box_is_kept_off_and_its_top_is_a_mesh_of_its_own() {
        // A box 8 by 8, 2 high: its sides a unit off the mesh, its top (4 units in from the edge drop, 0.5 kept off)
        // its own mesh, as no step leads up.
        let src = Source { solids: vec![solid(Shape::Box, [0.0, 0.0, 0.0], 0.0, [8.0, 2.0, 8.0])], ..Default::default() };
        let b = build(&src, &small());
        sound(&b);
        assert_eq!(b.meshes.len(), 2, "{}", b.summary());
        assert_eq!(on(&b, [-6.0, 0.0, 0.0]).map(|x| x.0), Some(0), "the floor beside it");
        let floor = &b.meshes[0];
        assert!(floor.locate_full([-4.5, 0.0, 0.0]).is_none(), "half a unit from its side");
        let top = &b.meshes[1];
        let t = top.locate_full([0.0, 2.0, 0.0]).expect("its top");
        assert!((top.triangles[t][0][1] - 2.0).abs() < 1e-3);
        assert!(top.locate_full([3.8, 2.0, 0.0]).is_none(), "the top's edge");
    }

    #[test]
    fn a_ramp_joins_a_box_top_to_the_floor() {
        // The box 8 by 8, 2 high, and a ramp 4 wide up to it from the south.
        let src = Source { solids: vec![solid(Shape::Box, [0.0, 0.0, 0.0], 0.0, [8.0, 2.0, 8.0]), solid(Shape::Ramp, [0.0, 0.0, -9.0], 0.0, [4.0, 2.0, 10.0])], ..Default::default() };
        let b = build(&src, &small());
        sound(&b);
        assert_eq!(b.meshes.len(), 1, "{}", b.summary());
        let m = &b.meshes[0];
        let (a, top) = (m.locate_full([-10.0, 0.0, -20.0]).unwrap(), m.locate_full([0.0, 2.0, 2.0]).unwrap());
        assert!(m.locate_full([0.0, 1.0, -9.0]).is_some(), "the ramp's middle");
        // The way up passes over the ramp.
        let mut at = a;
        let mut over_ramp = false;
        while at != top {
            at = m.neighbours[at][m.route(at, top).unwrap()] as usize;
            let c = m.centroid(at);
            over_ramp |= c[0].abs() < 2.0 && (-14.0..-4.0).contains(&c[2]) && c[1] > 0.2;
        }
        assert!(over_ramp);
    }

    #[test]
    fn a_wall_with_a_gap_is_routed_through_the_gap() {
        // A wall along x at z 0, with a gap 6 wide from x 10 to 16.
        let src = Source {
            solids: vec![solid(Shape::Box, [-15.0, 0.0, 0.0], 0.0, [50.0, 3.0, 1.0]), solid(Shape::Box, [28.0, 0.0, 0.0], 0.0, [24.0, 3.0, 1.0])],
            ..Default::default()
        };
        let b = build(&src, &small());
        sound(&b);
        let m = &b.meshes[0];
        assert!(m.locate_full([0.0, 0.0, 0.0]).is_none() && m.locate_full([13.0, 0.0, 0.0]).is_some());
        let (a, z) = (m.locate_full([0.0, 0.0, -10.0]).unwrap(), m.locate_full([0.0, 0.0, 10.0]).unwrap());
        let mut at = a;
        let mut crossed = None;
        while at != z {
            let next = m.neighbours[at][m.route(at, z).unwrap()] as usize;
            let (p, q) = (m.centroid(at), m.centroid(next));
            if p[2] < 0.0 && q[2] >= 0.0 || p[2] >= 0.0 && q[2] < 0.0 {
                crossed = Some((p[0] + q[0]) * 0.5);
            }
            at = next;
        }
        assert!(crossed.is_some_and(|x| (9.0..17.0).contains(&x)), "{crossed:?}");
    }

    #[test]
    fn a_walker_routes_through_a_maze() {
        // Three walls with their gaps at alternate ends: a walker sent from the south to the north goes round each.
        let walls = vec![
            solid(Shape::Box, [-4.0, 0.0, -10.0], 0.0, [40.0, 3.0, 1.0]),
            solid(Shape::Box, [4.0, 0.0, 0.0], 0.0, [40.0, 3.0, 1.0]),
            solid(Shape::Box, [-4.0, 0.0, 10.0], 0.0, [40.0, 3.0, 1.0]),
            solid(Shape::Box, [-24.5, 0.0, 0.0], 0.0, [1.0, 3.0, 40.0]),
            solid(Shape::Box, [24.5, 0.0, 0.0], 0.0, [1.0, 3.0, 40.0]),
        ];
        let boxes: Vec<BoxShape> = walls.iter().flat_map(Solid::boxes).collect();
        let b = build(&Source { solids: walls, ..Default::default() }, &small());
        sound(&b);
        let start = [0.0, 0.0, -16.0];
        let goal = [0.0, 0.0, 16.0];
        let mesh = b.meshes.iter().position(|m| m.locate_full(start).is_some());
        assert!(mesh.is_some() && b.meshes[mesh.unwrap()].locate_full(goal).is_some(), "{}", b.summary());
        let mut w = crate::walker::Walker::new(start, [0.0, 0.0, 1.0], 0.5, 1.0, 7);
        w.assign_mesh(mesh, &b.meshes);
        let mut ticks = 0;
        while (w.position()[0] - goal[0]).hypot(w.position()[2] - goal[2]) > 1.0 {
            w.set_target();
            let gait = w.nav_step(&b.meshes, goal, goal);
            let step = if gait == crate::walker::Gait::Idle { [0.0; 3] } else { [0.0, 0.0, 0.0834] };
            w.motion_tick(step, &b.meshes, |_, _, _| (0.0, [0.0, 1.0, 0.0]));
            let p = w.position();
            for bx in &boxes {
                assert!(column(bx, p[0], p[2]).is_none(), "tick {ticks}: the walker at {p:?} is in a wall");
            }
            ticks += 1;
            assert!(ticks < 60 * 60, "the walker didn't get there: at {:?}", w.position());
        }
    }

    #[test]
    fn hills_slopes_and_deep_water() {
        // A gentle round hill is walked over (the mesh's heights follow it); a steep pit's sides and a pond of deep
        // water are not.
        let hill = |at: Vec3, shape: u32, size: Vec3| Hill { place: Place { at, turn: [0.0; 3], size }, shape };
        let src = Source {
            hills: vec![hill([-15.0, 0.0, 0.0], 0, [24.0, 3.0, 24.0]), hill([15.0, 0.0, 0.0], 3, [10.0, 6.0, 10.0])],
            waters: vec![Water { place: Place { at: [0.0, 0.5, 20.0], turn: [0.0; 3], size: [8.0, 1.0, 8.0] }, deep: true, back: None, look: None, flow: None }],
            ..Default::default()
        };
        let b = build(&src, &small());
        sound(&b);
        let m = &b.meshes[0];
        let t = m.locate_full([-15.0, 0.0, 0.0]).expect("the hill's top");
        assert!(m.triangles[t].iter().any(|v| v[1] > 2.0), "{:?}", m.triangles[t]);
        // The pit's side (its fall is from r 0.5 to 1 of its 5-unit reach).
        assert!(b.meshes.iter().all(|m| m.locate_full([15.0 + 3.75, 0.0, 0.0]).is_none()), "the pit's side");
        assert!(b.meshes.iter().all(|m| m.locate_full([0.0, 0.0, 20.0]).is_none()), "the pond");
        assert!(m.locate_full([0.0, 0.0, 26.0]).is_some(), "beside the pond");
    }

    #[test]
    fn sculpted_ground_with_a_cliff() {
        // A gentle mound 2 high and 20 across, walked over; a plateau 4 high with sides rising 4 over 2 units, an island
        // of its own.
        let mut t = Terrain::new(2.0);
        for i in -10..=10 {
            for j in -10..=10 {
                let r = ((i * i + j * j) as f32).sqrt() * 2.0;
                t.set_point(i, j, 2.0 * (1.0 - r / 20.0).max(0.0));
            }
        }
        for i in 12..=18 {
            for j in -10..=10 {
                t.set_point(i, j, 4.0);
            }
        }
        let b = build(&Source { terrain: Some(t.clone()), ..Default::default() }, &small());
        sound(&b);
        let (m, tri) = pick(&b.meshes, [0.0, 0.0, 0.0]).expect("the mound's top");
        assert!((height_at(&b.meshes[m], tri, 0.0, 0.0) - t.height(0.0, 0.0)).abs() < 0.35, "{}", height_at(&b.meshes[m], tri, 0.0, 0.0));
        let (top, _) = pick(&b.meshes, [30.0, 0.0, 0.0]).expect("the plateau's top");
        assert_ne!(m, top);
        assert!(b.meshes.iter().all(|m| m.first_holding([23.0, 0.0, 0.0]).is_none()), "the cliff's face");
        assert_eq!(pick(&b.meshes, [-30.0, 0.0, 0.0]).map(|x| x.0), Some(m), "the floor round the mound");
    }

    #[test]
    fn a_rock_tunnel_is_walked_through() {
        // A tunnel through rock 12 wide, 8 high and 10 deep (its opening about 4.8 wide and 6 high): the way from one
        // end to the other goes through it, under the rock, whose top is a mesh of its own.
        let tunnel = Hill { place: Place { at: [0.0, 0.0, 0.0], turn: [0.0; 3], size: [12.0, 8.0, 10.0] }, shape: crate::level_edit::ROCK_SHAPES + 2 };
        let b = build(&Source { hills: vec![tunnel], ..Default::default() }, &small());
        sound(&b);
        let (m, a) = pick(&b.meshes, [0.0, 0.0, -12.0]).unwrap();
        let mesh = &b.meshes[m];
        let z = mesh.first_holding([0.0, 0.0, 12.0]).unwrap();
        let path = route_path(mesh, a, z).unwrap();
        // A triangle of the way lies across the tunnel's middle, between its walls, on the floor.
        assert!(
            path.iter().any(|&t| {
                let v = mesh.triangles[t];
                v.iter().all(|p| p[0].abs() < 2.4 && p[1] < 0.5) && v.iter().any(|p| p[2] <= 0.0) && v.iter().any(|p| p[2] >= 0.0)
            }),
            "the way doesn't go through the tunnel"
        );
        assert!(b.meshes.iter().any(|o| o.first_holding([5.0, 0.0, 0.0]).is_some_and(|t| height_at(o, t, 5.0, 0.0) > 7.0)), "the rock's top");
    }

    #[test]
    fn a_slope_a_walker_would_slide_on_is_left_out() {
        // A flat-topped hill 9.4 across and 1 high, its side up to 34 degrees steep (under the hero's 35 but past a
        // walker's footing), has a ring left out; one 12 across (up to 28 degrees) none.
        let hill = |at: Vec3, size: Vec3| Hill { place: Place { at, turn: [0.0; 3], size }, shape: 1 };
        let b = build(&Source { hills: vec![hill([-15.0, 0.0, 0.0], [9.4, 1.0, 9.4]), hill([15.0, 0.0, 0.0], [12.0, 1.0, 12.0])], ..Default::default() }, &small());
        sound(&b);
        let held = |x: f32| b.meshes.iter().any(|m| m.first_holding([x, 0.0, 0.0]).is_some());
        assert!(!held(-15.0 + 3.5), "the steep hill's side");
        assert!((0..13).all(|k| held(15.0 + k as f32 * 0.5)), "the gentle hill's side");
    }

    #[test]
    fn under_and_over_a_raised_floor() {
        // A slab 10 by 10 held 5 over the floor: the floor under it and its top are both walkable (two meshes over
        // the same ground).
        let src = Source { solids: vec![solid(Shape::Box, [0.0, 5.0, 0.0], 0.0, [10.0, 0.5, 10.0])], ..Default::default() };
        let b = build(&src, &small());
        sound(&b);
        let holding: Vec<f32> = b.meshes.iter().filter_map(|m| m.locate_full([0.0, 0.0, 0.0]).map(|t| m.triangles[t][0][1])).collect();
        assert_eq!(holding.len(), 2, "{holding:?}");
        assert!(holding.iter().any(|y| y.abs() < 1e-3) && holding.iter().any(|y| (y - 5.5).abs() < 1e-3), "{holding:?}");
    }

    #[test]
    fn a_thin_turned_wall_between_cells_still_parts_the_floor() {
        // An invisible wall half a unit thick, turned 45 degrees, 30 long: nothing crosses it.
        let src = Source { solids: vec![solid(Shape::Box, [0.3, 0.0, 0.2], 45.0, [30.0, 4.0, 0.5])], ..Default::default() };
        let b = build(&src, &small());
        sound(&b);
        let m = &b.meshes[0];
        // Either side of the wall's middle, 3 units off it.
        let (s, c) = 45f32.to_radians().sin_cos();
        let n = [s, 0.0, c];
        let p = [0.3 + 3.0 * n[0], 0.0, 0.2 + 3.0 * n[2]];
        let q = [0.3 - 3.0 * n[0], 0.0, 0.2 - 3.0 * n[2]];
        let (a, z) = (m.locate_full(p).unwrap(), m.locate_full(q).unwrap());
        // The way round goes past the wall's end (15 from its middle).
        let mut at = a;
        let mut far = 0.0f32;
        while at != z {
            at = m.neighbours[at][m.route(at, z).unwrap()] as usize;
            let cc = m.centroid(at);
            far = far.max((cc[0] - 0.3).hypot(cc[2] - 0.2));
        }
        assert!(far > 14.0, "{far}");
    }

    #[test]
    fn a_big_world_stays_within_the_triangle_budget() {
        // Forty boxes turned every which way over the whole floor.
        let solids = (0..40).map(|k| solid(Shape::Box, [((k * 97) % 1100) as f32 - 550.0, 0.0, ((k * 61) % 1100) as f32 - 550.0], (k * 37 % 90) as f32, [12.0, 3.0, 4.0])).collect();
        let b = Source { solids, ..Default::default() }.build();
        sound_links(&b);
        assert!(b.meshes.iter().all(|m| m.len() <= MOST_TRIANGLES), "{}", b.summary());
        assert!(b.meshes[0].locate_full([0.0, 0.0, 0.0]).is_some() || b.meshes[0].locate_full([1.0, 0.0, 1.0]).is_some());
    }

    /// `sound` without walking every route (for a big mesh).
    fn sound_links(b: &Built) {
        for m in &b.meshes {
            for (t, n) in m.neighbours.iter().enumerate() {
                for &x in n {
                    assert!(x < 0 || m.neighbours[x as usize].contains(&(t as i32)));
                }
            }
            assert_eq!(m.table.len(), (2 * m.len() * m.len()).div_ceil(8));
        }
    }

    #[test]
    fn the_route_path_and_heights() {
        let src = Source { solids: vec![solid(Shape::Box, [0.0, 0.0, 0.0], 0.0, [8.0, 2.0, 8.0]), solid(Shape::Ramp, [0.0, 0.0, -9.0], 0.0, [4.0, 2.0, 10.0])], ..Default::default() };
        let b = build(&src, &small());
        let (m, a) = pick(&b.meshes, [-20.0, 0.0, -20.0]).unwrap();
        let mesh = &b.meshes[m];
        let top = mesh.locate_full([0.0, 0.0, 1.0]).unwrap();
        let path = route_path(mesh, a, top).unwrap();
        assert_eq!((path[0], *path.last().unwrap()), (a, top));
        assert!(path.windows(2).all(|w| mesh.neighbours[w[0]].contains(&(w[1] as i32))));
        assert!((height_at(mesh, top, 0.0, 1.0) - 2.0).abs() < 1e-3);
        // Halfway up the ramp, half its height.
        let t = mesh.locate_full([0.0, 0.0, -9.0]).unwrap();
        assert!((height_at(mesh, t, 0.0, -9.0) - 1.0).abs() < 0.15, "{}", height_at(mesh, t, 0.0, -9.0));
    }

    #[test]
    fn walks_with_no_way_are_found() {
        // A walled pen (no gap) with point 3 inside, point 4 outside, point 5 in a wall; character 1 stands outside.
        let text = "neo-rs level 1\nadd 1 character 914 0 at -20 0 -20\nsolid 2 box at 0 0 -6 size 13 3 1\nsolid 6 box at 0 0 6 size 13 3 1\nsolid 7 box at -6 0 0 size 1 3 13\nsolid 8 box at 6 0 0 size 1 3 13\npoint 3 at 0 0 0\npoint 4 at 20 0 20\npoint 5 at 6 0 0\nevent 9 enter do walk 1 3; walk 1 4; walk 1 5\n";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let b = build(&Source::of(&edits), &small());
        let found = walk_problems(&edits, &b.meshes);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found.iter().any(|(id, m)| *id == 9 && m.starts_with("walk 1 3: there is no way")), "{found:?}");
        assert!(found.iter().any(|(id, m)| *id == 9 && m.starts_with("walk 1 5: point 5 is off")), "{found:?}");
    }

    #[test]
    fn a_spawner_off_the_walking_mesh_is_found() {
        // Spawner 1 on open ground, spawner 2 off the land (it ends 40 from the middle), spawner 3 half on it.
        let text = "neo-rs level 1\nspawner 1 character 772 3 at -20 0 20 size 6 4 6\nspawner 2 character 772 3 at 70 0 70 size 6 4 6\nspawner 3 character 772 3 at 40 0 0 size 20 4 6\n";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let b = build(&Source::of(&edits), &small());
        let found = walk_problems(&edits, &b.meshes);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].0 == 2 && found[0].1.starts_with("spawner 2's area is off the walking mesh"), "{found:?}");
    }

    #[test]
    fn the_ai_guide_has_the_navigation_mesh() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["navigation mesh", "`nav`", "`nav on|off`", "`nav at X Z`", "`nav route X Z X Z`", "`nav walkers`"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }
}
