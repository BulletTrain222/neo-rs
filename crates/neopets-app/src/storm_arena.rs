//! The Cloud Beast's storm arena (this build's own art, not from any disc: SPEC-0010 says the cut
//! boss has no arena of its own; user request of 2026-11-20 for a really cool arena). While the
//! Cloud Beast is fought on the developer test stage (`Play::storm_arena`), the stage is drawn as
//! a floating island in a thunderstorm instead of the plain tiled floor under the blue sky:
//!
//! - the island: a wet flagstone top, a craggy underside hanging down into the clouds with
//!   glowing crystal veins and stalactites, rubble along the rim;
//! - the rim: a crenellated parapet on the stage's wall ring and eight rune towers in it, each
//!   with glowing bands and a spinning storm crystal above it; arcs jump between the crystals;
//! - the floor: a rune ring and slab on each of the boss's six points, a glowing sigil at the
//!   centre and faint lines from it to the points, so the boss's places read at a glance;
//! - the sky: a dark storm dome, a slowly turning cloud vortex overhead with a glowing eye, low
//!   clouds racing past, walls of storm cloud on the horizon and a sea of clouds far below;
//! - floating rocks circling the island, mist drifting over the floor, rain with splashes;
//! - lightning: strikes in the distance and on the towers that light up the whole island, a
//!   flicker while the boss's bolt fires and a bright flash when its own lightning is turned back
//!   on it. The rain, the wind, the strikes and the rune colour grow with the fight's stage.
//!
//! Only the look changes: the ground rules are the test stage's own (`World::test_stage`: the
//! flat floor at height 0, the solid ring of `stage_view::wall_boxes` at radius 50 and the four
//! pillars of `stage_view::ROCKS`), and everything here is built round them.

use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::cloud_fx::{bolt_points, jitter};
use neopets_sim::contact::{BoxShape, HERO_RADIUS};
use crate::stage_view::{arena_points, rock_mesh, Wisp, ROCKS, WALL};
use crate::PlayState;

/// The island's floor ends past the wall ring (radius 50 to 52) at this radius on average.
const EDGE: f32 = 59.0;
/// The island's underside reaches down to this height.
const TIP: f32 = -56.0;
/// The cloud sea's height and the sky dome's radius.
const SEA: f32 = -95.0;
const SKY: f32 = 5000.0;
/// The rim's middle radius (on the wall's push boxes, 50 to 52) and the rune towers in it.
const RIM: f32 = WALL + 1.0;
const TOWERS: u32 = 8;
/// Pools: rain streaks, splashes and lightning lines (core and glow each).
const DROPS: u32 = 360;
const SPLASHES: u32 = 40;
const BOLT_LINES: u32 = 64;
/// The fake light the unlit facets are shaded by (from the upper left, toward the camera's side).
const LIGHT: Vec3 = Vec3::new(-0.42, 0.78, 0.46);
/// World units one repeat of the stone textures covers.
const UV: f32 = 4.0;

/// The island's edge radius by direction: 59 on average and never under 54, so the wall ring and
/// the towers in it stay on the island.
pub fn edge(a: f32) -> f32 {
    EDGE + 2.5 * (3.0 * a + 1.0).sin() + 1.5 * (7.0 * a + 2.0).sin() + 0.8 * (13.0 * a + 0.5).sin()
}

/// The arena's two breaks (this build's own, the user's choice of 2026-11-20): at the fight's
/// second stage and again at its third, the rim round one tower (the first number) cracks off and
/// falls into the clouds with it, and another tower (the second) topples inward across the floor,
/// where it lies solid. The toppling towers fall where no boss point or pillar is. The first
/// lands with its spire on the centre; the second's top snaps off as it lands just short of the
/// centre and shatters, leaving a way round the first's spire (the user's choices of 2026-11-20:
/// towers that reach the very middle, without walling the arena in two).
pub const BREAKS: [(u32, u32); 2] = [(1, 3), (5, 6)];
const SNAPS: [bool; 2] = [false, true];
/// How much of a snapping tower breaks off (spire included), and the shards it breaks into.
const SNAP: f32 = 6.0;
const SHARDS: u32 = 14;
/// A breaking sector's half width (9 of the floor's 128 segments either side of its tower).
const SECTOR_HALF: f32 = 9.0 * TAU / 128.0;
/// Ticks from a break: the sector cracks and shakes for CRACK, then falls; the toppling tower
/// shakes for TELL, falls for TOPPLE, and lies solid from LANDED on.
const CRACK: f32 = 36.0;
const TELL: f32 = 50.0;
const TOPPLE: f32 = 70.0;
pub const LANDED: u64 = (TELL + TOPPLE) as u64 + 2;
/// A fallen tower's half thickness: its push spheres and bolt cylinders.
const LYING: f32 = 2.0;
/// A tower's square body: its half diagonal at the foot and under the spire, the spire's
/// height, and its lean outward (per unit up). Each tower's inner face looks at the centre.
const FOOT: f32 = 3.0;
const NECK: f32 = 1.8;
const SPIRE: f32 = 2.4;
const LEAN: f32 = 0.03;
/// A toppling tower's body height: from its foot to its spire's point it reaches the centre.
const TALL: f32 = RIM - FOOT * FRAC_1_SQRT_2 - SPIRE;
/// Rune bands up a tower.
const BANDS: u32 = 8;

pub fn tower_angle(k: u32) -> f32 {
    (k as f32 + 0.5) * TAU / TOWERS as f32 + 0.2
}

/// A tower's body height (the user asked for taller towers, 2026-11-20, so a fallen one covers
/// more of the floor, then for one that reaches the very middle): a toppling tower is TALL (46.5,
/// was 11 to 15), the others up to 4 less.
fn tower_height(k: u32) -> f32 {
    if BREAKS.iter().any(|b| b.1 == k) { TALL } else { TALL - 4.0 * hash(k, 31) }
}

/// How far fallen tower i reaches in from its pivot (its top lost if it snaps).
fn fallen_length(i: usize) -> f32 {
    tower_height(BREAKS[i].1) + SPIRE - if SNAPS[i] { SNAP } else { 0.0 }
}

/// The turn that puts a corner of tower `a`'s square at 45 degrees from its direction, so a
/// face looks straight at the centre (the prism's corners run clockwise seen from above).
fn tower_turn(a: f32) -> f32 {
    PI / 4.0 - a
}

/// The angle a toppling tower lies at: its inner face (slanted by the taper and the lean) flat
/// on the floor, less a hair so it does not sink in.
fn lying_angle(k: u32) -> f32 {
    let h = tower_height(k);
    PI / 2.0 + (LEAN + (FOOT - NECK) * FRAC_1_SQRT_2 / h).atan() - 0.004
}

fn out_of(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

fn along_of(a: f32) -> Vec3 {
    Vec3::new(-a.sin(), 0.0, a.cos())
}

/// The break whose sector the direction `a` lies in.
fn sector_of(a: f32) -> Option<usize> {
    BREAKS.iter().position(|&(k, _)| ((a - tower_angle(k) + PI).rem_euclid(TAU) - PI).abs() <= SECTOR_HALF)
}

/// Where a breaking sector cracks off: a jagged line just outside the wall's inner face.
fn r_break(a: f32) -> f32 {
    WALL + 0.6 + 0.35 * (a * 37.0).sin() + 0.25 * (a * 91.0).sin()
}

/// The floor's outer radius by direction: the island's edge, or the crack in a breaking sector.
fn r_main(a: f32) -> f32 {
    if sector_of(a).is_some() { r_break(a) } else { edge(a) }
}

/// The point a breaking sector turns about as it falls.
fn chunk_pivot(i: usize) -> Vec3 {
    out_of(tower_angle(BREAKS[i].0)) * 55.0 - Vec3::Y * 2.0
}

/// The toppling tower's pivot (the bottom edge of its inner face) and the axis it falls about.
fn topple_pivot(i: usize) -> (Vec3, Vec3) {
    let a = tower_angle(BREAKS[i].1);
    (out_of(a) * (RIM - FOOT * FRAC_1_SQRT_2), along_of(a))
}

/// Fallen tower i's middle line on the floor: a point every 2 units from its foot inward, the
/// last at least a unit short of its end.
fn fallen_line(i: usize) -> Vec<Vec3> {
    let a = tower_angle(BREAKS[i].1);
    let n = (fallen_length(i) / 2.0) as usize;
    let foot = RIM - FOOT * FRAC_1_SQRT_2 - 1.0;
    (0..n).map(|j| out_of(a) * (foot - 2.0 * j as f32) + Vec3::Y).collect()
}

/// Toppling tower i's place `age` ticks after its break (None before): it rocks on its foot for
/// TELL, falls quickening for TOPPLE, then lies with a little bounce.
fn toppled(i: usize, age: Option<f32>) -> Transform {
    let (p, axis) = topple_pivot(i);
    let lie = lying_angle(BREAKS[i].1);
    let phi = match age {
        None => 0.0,
        Some(g) if g < TELL => 0.03 * (g * 1.7).sin() * (g / TELL),
        Some(g) if g < TELL + TOPPLE => lie * ((g - TELL) / TOPPLE).powi(2),
        Some(g) => {
            let b = g - TELL - TOPPLE;
            lie - 0.05 * (-b / 8.0).exp() * (b * 0.45).sin().abs()
        }
    };
    Transform::from_translation(p).with_rotation(Quat::from_axis_angle(axis, phi))
}

/// Shard k of snapping tower i's top `age` ticks after its break: from where the top lands it
/// flies up and out, mostly sideways and on toward the centre, and stays where it comes down
/// (only stone to look at: nothing pushes against it).
fn shard_at(i: usize, k: u32, age: f32) -> Option<Transform> {
    let t = (age - TELL - TOPPLE) / 60.0;
    if !SNAPS[i] || t < 0.0 {
        return None;
    }
    let a = tower_angle(BREAKS[i].1);
    let (out, along) = (out_of(a), along_of(a));
    let (pivot, _) = topple_pivot(i);
    let h = |n: u32| hash(k * 13 + i as u32, 400 + n);
    let start = pivot - out * (fallen_length(i) + SNAP * h(1)) + Vec3::Y * (0.5 + 1.2 * h(2));
    let side = if k % 2 == 0 { 1.0 } else { -1.0 };
    let v = along * side * (3.0 + 7.0 * h(3)) - out * (1.0 + 5.0 * h(4)) + Vec3::Y * (3.0 + 5.0 * h(5));
    const G: f32 = 30.0;
    let size = 0.3 + 0.45 * h(6);
    // Down on the floor (resting at its own size) once y0 + vy t - G t^2 / 2 reaches it.
    let (y0, rest) = (start.y, 0.35 * size);
    let land = (v.y + (v.y * v.y + 2.0 * G * (y0 - rest)).sqrt()) / G;
    let t = t.min(land);
    let at = start + Vec3::new(v.x, 0.0, v.z) * t + Vec3::Y * (v.y * t - 0.5 * G * t * t);
    let spin = Quat::from_scaled_axis(Vec3::new(h(7) - 0.5, h(8) - 0.5, h(9) - 0.5).normalize_or(Vec3::Y) * 9.0 * t);
    Some(Transform::from_translation(at).with_rotation(spin).with_scale(Vec3::splat(size)))
}

/// A fallen tower's half width (and half its height) `x` in from its pivot, under the spire.
fn lying_half(k: u32, x: f32) -> f32 {
    let h = tower_height(k);
    (FOOT + (NECK - FOOT) * x.clamp(0.0, h) / h) * FRAC_1_SQRT_2
}

/// The half width of a fallen tower's standing box: the tower's own at its middle, so the box's
/// sides are within 0.43 of the tapering tower's all along.
fn box_half(k: u32) -> f32 {
    lying_half(k, 0.5 * tower_height(k))
}

/// Fallen tower i as boxes to stand on and walk along (the user's request of 2026-11-20; the
/// stage's box push holds a hero on a box top). The body is one box tilted to the tower's top,
/// which falls in a straight line from 4.2 high at the wall to 2.5 under the spire: a row of level
/// boxes would step, and the box push makes a wall of any step up, however small. Its sides push
/// and its top carries the hero (the top's tilt, 2 degrees, is well inside the floor rule). A tower
/// that lands whole adds a low narrow box under the spire. The hero's jump reaches about 3.6, so
/// the tower is climbed from its inner half.
pub fn fallen_boxes(i: usize) -> Vec<BoxShape> {
    let k = BREAKS[i].1;
    let a = tower_angle(k);
    let (inward, along) = (-out_of(a), along_of(a));
    let (pivot, _) = topple_pivot(i);
    let h = tower_height(k);
    let body = fallen_length(i).min(h);
    // The top line: 2 lying_half(x) at x in from the pivot, falling by `m` a unit.
    let m = 2.0 * (lying_half(k, h) - lying_half(k, 0.0)) / h;
    let run = (inward + Vec3::Y * m).normalize();
    let up = (Vec3::Y - inward * m).normalize();
    let (w, deep) = (box_half(k), 2.0 * lying_half(k, 0.0) + 0.3);
    let top = pivot + Vec3::Y * 2.0 * lying_half(k, 0.0);
    let mut boxes = vec![BoxShape { origin: (top - up * deep - along * w).to_array(), axes: [up.to_array(), run.to_array(), along.to_array()], extents: [deep, body * (1.0 + m * m).sqrt(), 2.0 * w] }];
    if !SNAPS[i] {
        let w = lying_half(k, h);
        boxes.push(BoxShape { origin: (pivot + inward * h - along * 0.7 * w).to_array(), axes: [[0.0, 1.0, 0.0], inward.to_array(), along.to_array()], extents: [1.65 * w, 0.6 * SPIRE, 1.4 * w] });
    }
    boxes
}

/// A hero at `p` (his feet) over box `b`'s top, within 0.9 of his radius of its edges, with his
/// feet up to 1.0 under the height the box push holds him at (0.1 under its top), is put there:
/// true when moved. The play loop applies it to the fallen towers while the hero is not rising,
/// as the shell petpet's top is stood on (report 164), so a jump onto the narrow tower holds and a
/// jump that reaches within 1.0 of its top climbs onto it; the plain box push takes a top only
/// over its middle (within half his radius of its edges).
pub fn onto_top(p: &mut [f32; 3], b: &BoxShape) -> bool {
    let [v, a, s] = b.axes.map(Vec3::from);
    let d = Vec3::from(*p) - Vec3::from(b.origin);
    let [ev, ea, eb] = b.extents;
    let r = 0.9 * HERO_RADIUS;
    let over = (-r..ea + r).contains(&d.dot(a)) && (-r..eb + r).contains(&d.dot(s));
    let under = ev - 0.1 - d.dot(v);
    if over && under > 0.0 && under <= 1.0 {
        // A hair over that height, so the box push (strictly under it) leaves him be.
        *p = (Vec3::from(*p) + v * (under + 0.002)).to_array();
        return true;
    }
    false
}

/// Where a hero standing at `p` when fallen tower i lands is moved to: out from under it to its
/// nearer side (None when not under it). A hero on or over its top stays.
pub fn out_from_under(i: usize, p: [f32; 3]) -> Option<[f32; 3]> {
    let k = BREAKS[i].1;
    let a = tower_angle(k);
    let (out, along) = (out_of(a), along_of(a));
    let (pivot, _) = topple_pivot(i);
    let q = Vec3::from(p);
    let (x, s) = ((pivot - q).dot(out), (q - pivot).dot(along));
    let r = HERO_RADIUS;
    // Out past the tower's side or its box's, whichever is wider there.
    let w = lying_half(k, x).max(box_half(k));
    let under = (-r..fallen_length(i) + r).contains(&x) && s.abs() < w + r && q.y < 2.0 * lying_half(k, x) - 0.3;
    let side = if s < 0.0 { -1.0 } else { 1.0 };
    under.then(|| (q + along * (side * (w + r + 0.3) - s)).to_array())
}

/// The first hit of the segment a to b on the first `landed` fallen towers (the Cloud Beast's
/// bolts turn off them as off the pillars), as `stage_view::rock_hit` gives it.
pub fn fallen_hit(a: [f32; 3], b: [f32; 3], landed: usize) -> Option<(f32, [f32; 3])> {
    let cyls: Vec<([f32; 2], f32, f32)> = (0..landed.min(BREAKS.len())).flat_map(fallen_line).map(|p| ([p.x, p.z], LYING, 2.0 * LYING)).collect();
    crate::stage_view::cylinder_hit(a, b, &cyls)
}

fn hash(a: u32, b: u32) -> f32 {
    jitter(a, b, 0x51)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

fn mul(a: [f32; 3], k: f32) -> [f32; 3] {
    a.map(|x| x * k)
}

/// A display (sRGB) colour as the linear one vertex colours are given in.
fn lin(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| x.max(0.0).powf(2.2))
}

/// A line from a to b of radius r (the unit cylinder is along +Y, centred).
fn line_tf(a: Vec3, b: Vec3, r: f32) -> Option<Transform> {
    let d = b - a;
    let l = d.length();
    (l > 1e-3 && a.is_finite() && b.is_finite()).then(|| Transform { translation: (a + b) * 0.5, rotation: Quat::from_rotation_arc(Vec3::Y, d / l), scale: Vec3::new(r, l, r) })
}

/// Flat-shaded triangles with a colour each (the PS2 manner of the disc's own rocks), for the
/// unlit parts: each facet is shaded by how it faces `LIGHT` unless it glows.
#[derive(Default)]
struct Facets {
    p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    uv: Vec<[f32; 2]>,
}

impl Facets {
    /// A triangle turned to face away from `inside`.
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, inside: Vec3, col: [f32; 3], shade: bool) {
        let n = (b - a).cross(c - a);
        if n.length_squared() < 1e-12 || !(a.is_finite() && b.is_finite() && c.is_finite()) {
            return;
        }
        let mut n = n.normalize();
        let (b, c) = if n.dot((a + b + c) / 3.0 - inside) < 0.0 {
            n = -n;
            (c, b)
        } else {
            (b, c)
        };
        // Lit from above by LIGHT and a little from below by the cloud sea's glow.
        let k = if shade { (0.42 + 0.58 * n.dot(LIGHT.normalize()).max(0.0) + 0.3 * (-n.y).max(0.0)).min(1.0) } else { 1.0 };
        let col = lin(mul(col, k));
        // The texture lies flat on a facet: tops are mapped by x and z, the rest along the facet
        // and up, so courses of stone stay level on every wall whichever way it faces.
        let along = Vec3::Y.cross(n).normalize_or(Vec3::X);
        for v in [a, b, c] {
            self.p.push(v.to_array());
            self.n.push(n.to_array());
            self.c.push([col[0], col[1], col[2], 1.0]);
            self.uv.push(if n.y.abs() > 0.7 { [v.x / UV, v.z / UV] } else { [v.dot(along) / UV, -v.y / UV] });
        }
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, inside: Vec3, col: [f32; 3], shade: bool) {
        self.tri(a, b, c, inside, col, shade);
        self.tri(a, c, d, inside, col, shade);
    }

    /// A box on axes (along, up, out) round `centre`, without its bottom: sides in `side`, the
    /// top in `top`.
    fn block(&mut self, centre: Vec3, axes: [Vec3; 3], half: Vec3, side: [f32; 3], top: [f32; 3]) {
        let corner = |x: f32, y: f32, z: f32| centre + axes[0] * half.x * x + axes[1] * half.y * y + axes[2] * half.z * z;
        let [a, b, c, d] = [corner(-1.0, 1.0, -1.0), corner(1.0, 1.0, -1.0), corner(1.0, 1.0, 1.0), corner(-1.0, 1.0, 1.0)];
        let [e, f, g, h] = [corner(-1.0, -1.0, -1.0), corner(1.0, -1.0, -1.0), corner(1.0, -1.0, 1.0), corner(-1.0, -1.0, 1.0)];
        self.quad(a, b, c, d, centre, top, true);
        self.quad(e, f, b, a, centre, side, true);
        self.quad(f, g, c, b, centre, side, true);
        self.quad(g, h, d, c, centre, side, true);
        self.quad(h, e, a, d, centre, side, true);
    }

    /// An n-sided frustum from `base` up `up`: corner radius r0 at the foot and r1 at the top,
    /// height h, then a pyramid cap of height `cap` (none at 0). `turn` turns its corners.
    #[allow(clippy::too_many_arguments)]
    fn prism(&mut self, base: Vec3, up: Vec3, sides: u32, r0: f32, r1: f32, h: f32, cap: f32, turn: f32, side: [f32; 3], top: [f32; 3]) {
        let (u, v) = {
            let u = up.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
            (u, up.cross(u).normalize())
        };
        let ring = |r: f32, y: f32| -> Vec<Vec3> { (0..sides).map(|k| base + up * y + (u * (turn + k as f32 * TAU / sides as f32).cos() + v * (turn + k as f32 * TAU / sides as f32).sin()) * r).collect() };
        let (lo, hi) = (ring(r0, 0.0), ring(r1, h));
        let axis = base + up * (0.5 * h);
        for k in 0..sides as usize {
            let j = (k + 1) % sides as usize;
            self.quad(lo[k], lo[j], hi[j], hi[k], axis, side, true);
        }
        let apex = base + up * (h + cap);
        for k in 0..sides as usize {
            let j = (k + 1) % sides as usize;
            if cap > 0.0 {
                self.tri(hi[k], hi[j], apex, base + up * (h - 1.0), top, true);
            } else {
                self.tri(hi[k], hi[j], base + up * h, base + up * (h - 1.0), top, true);
            }
        }
    }

    /// A rock: an icosahedron split `split` times, pushed in and out by the seed, flattened on
    /// top and drawn out underneath (a broken-off piece of island), at `centre` sized `size`.
    fn rock(&mut self, centre: Vec3, size: Vec3, seed: u32, split: u32, side: [f32; 3], top: [f32; 3]) {
        let (verts, faces) = ico(split);
        let pts: Vec<Vec3> = verts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let k = 0.78 + 0.4 * hash(seed, i as u32);
                let mut q = *p * k;
                if q.y > 0.35 {
                    q.y = 0.35 + (q.y - 0.35) * 0.25;
                }
                if q.y < 0.0 {
                    q.y *= 1.6;
                }
                centre + q * size
            })
            .collect();
        for f in faces {
            let (a, b, c) = (pts[f[0]], pts[f[1]], pts[f[2]]);
            let up = (b - a).cross(c - a).normalize_or_zero();
            let up = if up.dot((a + b + c) / 3.0 - centre) < 0.0 { -up } else { up };
            let col = if up.y > 0.6 { top } else { side };
            self.tri(a, b, c, centre, col, true);
        }
    }

    /// The mesh with its positions taken from `origin` (for a piece that moves about it).
    fn mesh_from(mut self, origin: Vec3) -> Mesh {
        for p in &mut self.p {
            *p = (Vec3::from_array(*p) - origin).to_array();
        }
        self.mesh()
    }

    fn mesh(self) -> Mesh {
        let n = self.p.len() as u32;
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.p);
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.n);
        m.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.c);
        m.insert_indices(Indices::U32((0..n).collect()));
        m
    }
}

/// The pieces that break, built apart so they can move: per break, the sector's rock, cut stone
/// and runes, and the toppling tower's stone and runes.
#[derive(Default)]
struct Breakable {
    rock: [Facets; 2],
    walls: [Facets; 2],
    runes: [Facets; 2],
    tower_walls: [Facets; 2],
    tower_runes: [Facets; 2],
    /// The top of a tower that snaps off as it lands (empty for one that lands whole).
    tower_tip: [Facets; 2],
}

/// A unit icosphere: the icosahedron's 12 corners and 20 faces, each split into four `split`
/// times (the new corners pushed out to the sphere).
fn ico(split: u32) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let t = (1.0 + 5f32.sqrt()) / 2.0;
    let mut v: Vec<Vec3> = [[-1.0, t, 0.0], [1.0, t, 0.0], [-1.0, -t, 0.0], [1.0, -t, 0.0], [0.0, -1.0, t], [0.0, 1.0, t], [0.0, -1.0, -t], [0.0, 1.0, -t], [t, 0.0, -1.0], [t, 0.0, 1.0], [-t, 0.0, -1.0], [-t, 0.0, 1.0]]
        .iter()
        .map(|p| Vec3::from_array(*p).normalize())
        .collect();
    let mut f: Vec<[usize; 3]> = vec![
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    for _ in 0..split {
        let mut mid = std::collections::HashMap::new();
        let mut half = |a: usize, b: usize, v: &mut Vec<Vec3>| -> usize {
            *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                v.push(((v[a] + v[b]) * 0.5).normalize());
                v.len() - 1
            })
        };
        let mut next = Vec::with_capacity(f.len() * 4);
        for [a, b, c] in f {
            let (ab, bc, ca) = (half(a, b, &mut v), half(b, c, &mut v), half(c, a, &mut v));
            next.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        }
        f = next;
    }
    (v, f)
}

/// The island's top: a disc out to its edge, the floor everyone stands on (lit, so the sun's
/// shadows fall on it), darker toward the edge and patchy where the rain pools.
fn top_mesh() -> Mesh {
    const RINGS: usize = 30;
    const SEGS: usize = 128;
    let mut p = vec![[0.0, 0.0, 0.0]];
    let mut c = vec![[1.0, 1.0, 1.0, 1.0]];
    for k in 1..=RINGS {
        for s in 0..SEGS {
            let a = s as f32 * TAU / SEGS as f32;
            let f = k as f32 / RINGS as f32;
            let r = r_main(a) * f;
            let (x, z) = (r * a.cos(), r * a.sin());
            let dark = 1.0 - 0.4 * ((r / edge(a) - 0.8) / 0.2).clamp(0.0, 1.0).powi(2);
            let wet = 0.5 + 0.5 * ((x * 0.13 + (z * 0.07).sin() * 2.0).sin() * (z * 0.11 + 1.3).sin());
            let k = lin([dark * (0.9 + 0.1 * wet), dark * (0.92 + 0.08 * wet), dark]);
            c.push([k[0], k[1], k[2], 1.0]);
            p.push([x, 0.0, z]);
        }
    }
    let mut idx = Vec::new();
    for s in 0..SEGS as u32 {
        idx.extend([0, 1 + (s + 1) % SEGS as u32, 1 + s]);
    }
    for k in 0..RINGS as u32 - 1 {
        let (a0, b0) = (1 + k * SEGS as u32, 1 + (k + 1) * SEGS as u32);
        for s in 0..SEGS as u32 {
            let t = (s + 1) % SEGS as u32;
            idx.extend([a0 + s, a0 + t, b0 + t, a0 + s, b0 + t, b0 + s]);
        }
    }
    let uv: Vec<[f32; 2]> = p.iter().map(|q| [q[0] / 14.0, q[2] / 14.0]).collect();
    let n = p.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
    m.insert_indices(Indices::U32(idx));
    m
}

/// A breaking sector's own floor, from the crack out to the island's edge, about its pivot; it
/// runs a few segments past the sector, where it narrows to nothing, so it meets the main floor.
fn chunk_top(i: usize) -> Mesh {
    const SEGS: i32 = 128;
    const RINGS: usize = 4;
    let pivot = chunk_pivot(i);
    let mid = (tower_angle(BREAKS[i].0) / TAU * SEGS as f32).round() as i32;
    let mut p = Vec::new();
    let mut c = Vec::new();
    let cols = 25;
    for s in (mid - 12)..=(mid + 12) {
        let a = s as f32 * TAU / SEGS as f32;
        let (inner, outer) = (r_main(a), edge(a));
        for k in 0..=RINGS {
            let r = inner + (outer - inner) * k as f32 / RINGS as f32;
            let q = out_of(a) * r;
            let dark = 1.0 - 0.4 * ((r / edge(a) - 0.8) / 0.2).clamp(0.0, 1.0).powi(2);
            let col = lin([dark * 0.95, dark * 0.96, dark]);
            p.push((q - pivot).to_array());
            c.push([col[0], col[1], col[2], 1.0]);
        }
    }
    let mut idx = Vec::new();
    let w = (RINGS + 1) as u32;
    for s in 0..cols - 1 {
        for k in 0..RINGS as u32 {
            let (a, b) = (s * w + k, (s + 1) * w + k);
            idx.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    let uv: Vec<[f32; 2]> = p.iter().map(|q| [(q[0] + pivot.x) / 14.0, (q[2] + pivot.z) / 14.0]).collect();
    let n = p.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
    m.insert_indices(Indices::U32(idx));
    m
}

/// A breaking sector's crack glowing on the floor before it falls: a jagged line along the crack
/// with short branches inward.
fn crack_mesh(i: usize) -> Mesh {
    let mut f = Facets::default();
    let centre = tower_angle(BREAKS[i].0);
    let n = 40;
    for s in 0..n {
        let (a0, a1) = (centre - SECTOR_HALF + 2.0 * SECTOR_HALF * s as f32 / n as f32, centre - SECTOR_HALF + 2.0 * SECTOR_HALF * (s + 1) as f32 / n as f32);
        let (p0, p1) = (out_of(a0) * r_break(a0) + Vec3::Y * 0.07, out_of(a1) * r_break(a1) + Vec3::Y * 0.07);
        let w = 0.14;
        f.quad(p0 - out_of(a0) * w, p1 - out_of(a1) * w, p1 + out_of(a1) * w, p0 + out_of(a0) * w, Vec3::NEG_Y * 10.0, [1.0; 3], false);
    }
    for b in 0..5u32 {
        let a = centre + (hash(b, 400 + i as u32) - 0.5) * 1.8 * SECTOR_HALF;
        let from = out_of(a) * r_break(a) + Vec3::Y * 0.07;
        let to = from - out_of(a) * (2.0 + 2.5 * hash(b, 410 + i as u32)) + along_of(a) * (hash(b, 420 + i as u32) - 0.5) * 2.0;
        let pts = bolt_points(from, to, b * 31 + i as u32, 2, 0.3, 0.6);
        for w in pts.windows(2) {
            let side = (w[1] - w[0]).cross(Vec3::Y).normalize_or_zero() * 0.07;
            f.quad(w[0] - side, w[0] + side, w[1] + side, w[1] - side, Vec3::NEG_Y * 10.0, [1.0; 3], false);
        }
    }
    f.mesh()
}

/// The storm barrier that seals the gap a fallen sector leaves: a curtain along the wall's inner
/// face, fading upward (by vertex alpha; its bands scroll in the texture).
fn barrier_mesh(i: usize) -> Mesh {
    const N: usize = 32;
    const H: f32 = 9.0;
    let centre = tower_angle(BREAKS[i].0);
    let (mut p, mut n, mut uv, mut c) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for s in 0..=N {
        let a = centre - SECTOR_HALF - 0.03 + (2.0 * SECTOR_HALF + 0.06) * s as f32 / N as f32;
        for (y, alpha) in [(0.0, 1.0), (H, 0.0)] {
            p.push((out_of(a) * (WALL + 0.05) + Vec3::Y * y).to_array());
            n.push((-out_of(a)).to_array());
            uv.push([a * WALL / 6.0, -y / 4.5]);
            c.push([1.0, 1.0, 1.0, alpha]);
        }
    }
    let mut idx = Vec::new();
    for s in 0..N as u32 {
        let (a, b) = (2 * s, 2 * s + 2);
        idx.extend([a, b, b + 1, a, b + 1, a + 1]);
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, n);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
    m.insert_indices(Indices::U32(idx));
    m
}

/// The barrier's texture: bright bands with streaks, tiling (the bands scroll up it).
fn barrier_texture() -> Image {
    const N: usize = 64;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let v = y as f32 / N as f32;
            let streak = 0.6 + 0.4 * tile_noise(x as f32 / 4.0, 0.5, 16, 51);
            let band = (0.5 + 0.5 * (v * TAU * 3.0 + 2.0 * tile_noise(x as f32 / 8.0, v * 4.0, 8, 52)).sin()).powi(3);
            let a = ((0.25 + 0.75 * band) * streak).clamp(0.0, 1.0);
            rgba.extend([255, 255, 255, (a * 255.0) as u8]);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N as u32, N as u32, rgba));
    repeat_sampler(&mut image);
    image
}

/// The third stage's fissures: five glowing cracks out from the centre sigil, each with a branch,
/// built round the centre so scaling them up spreads them outward.
fn fissure_mesh(k: u32) -> Mesh {
    let mut f = Facets::default();
    let mut a = k as f32 * TAU / 5.0 + 0.3 + 0.4 * hash(k, 501);
    let reach = 24.0 + 8.0 * hash(k, 502);
    let steps = 12;
    let mut pts = Vec::new();
    for s in 0..=steps {
        let r = 4.6 + (reach - 4.6) * s as f32 / steps as f32;
        a += (hash(k * 17 + s, 503) - 0.5) * 0.16;
        pts.push(out_of(a) * r + Vec3::Y * 0.05);
    }
    let strip = |f: &mut Facets, pts: &[Vec3], w0: f32, w1: f32| {
        for (j, w) in pts.windows(2).enumerate() {
            let t = j as f32 / (pts.len() - 1).max(1) as f32;
            let side = (w[1] - w[0]).cross(Vec3::Y).normalize_or_zero() * (w0 + (w1 - w0) * t);
            f.quad(w[0] - side, w[0] + side, w[1] + side, w[1] - side, Vec3::NEG_Y * 10.0, [1.0; 3], false);
        }
    };
    strip(&mut f, &pts, 0.22, 0.05);
    let j = 4 + (hash(k, 504) * 3.0) as usize;
    let turn = if hash(k, 505) < 0.5 { -0.5 } else { 0.5 };
    let from = pts[j];
    let dir = (out_of(from.z.atan2(from.x) + turn) * 7.0).normalize_or_zero();
    let branch = bolt_points(from, from + dir * 7.0, k * 7 + 3, 2, 0.25, 0.8);
    strip(&mut f, &branch, 0.12, 0.04);
    f.mesh()
}

/// The island's underside: a lip under the floor's edge, then rock narrowing down to a point far
/// below, banded by its strata, with crystal veins glowing in it here and there; plus rocks
/// hanging from it. Returns the stone and the glowing veins (as one crystal mesh).
fn underside(stone: &mut Facets, glow: &mut Facets, br: &mut Breakable) {
    const SEGS: u32 = 64;
    const PROFILE: [(f32, f32); 12] = [(0.0, 1.0), (-1.0, 1.015), (-2.6, 0.985), (-4.5, 0.9), (-8.0, 0.8), (-13.0, 0.68), (-19.0, 0.55), (-26.0, 0.42), (-33.0, 0.3), (-40.0, 0.19), (-47.0, 0.1), (-53.0, 0.035)];
    const LIP: [f32; 3] = [0.5, 0.45, 0.42];
    const DEEP: [f32; 3] = [0.3, 0.27, 0.38];
    let vertex = |j: usize, s: u32| -> Vec3 {
        let s = s % SEGS;
        let a = s as f32 * TAU / SEGS as f32 + if j >= 2 { (hash(j as u32, s) - 0.5) * 0.06 } else { 0.0 };
        let (y, f) = PROFILE[j];
        let wobble = if j >= 2 { 1.0 + 0.14 * (hash(s, j as u32 + 40) - 0.5) } else { 1.0 };
        let dy = if j >= 2 { (hash(s, j as u32 + 80) - 0.5) * 1.6 } else { 0.0 };
        let r = edge(a) * f * wobble;
        Vec3::new(r * a.cos(), y + dy, r * a.sin())
    };
    for j in 0..PROFILE.len() - 1 {
        for s in 0..SEGS {
            let (a, b, c, d) = (vertex(j, s), vertex(j, s + 1), vertex(j + 1, s + 1), vertex(j + 1, s));
            let mid = (a + b + c + d) * 0.25;
            let inside = Vec3::new(0.0, mid.y, 0.0);
            let t = (j as f32 / (PROFILE.len() - 1) as f32).powf(0.7);
            let col = mul(mix(LIP, DEEP, t), 0.86 + 0.14 * (mid.y * 1.7).sin());
            // The top rings of a breaking sector fall with it.
            if let (true, Some(i)) = (j < 4, sector_of((s as f32 + 0.5) * TAU / SEGS as f32)) {
                br.rock[i].quad(a, b, c, d, inside, col, true);
                continue;
            }
            let vein = j >= 3 && hash(s, j as u32 + 120) < 0.05;
            if vein {
                glow.quad(a, b, c, d, inside, [1.0, 1.0, 1.0], false);
            } else {
                stone.quad(a, b, c, d, inside, col, true);
            }
        }
    }
    // Each breaking sector's crack face, from the crack down to the fourth ring: on the island
    // (facing out, seen once the sector has fallen) and on the sector (facing in); and the cut
    // sides at the sector's two ends.
    for i in 0..BREAKS.len() {
        let inside: Vec<u32> = (0..SEGS).filter(|&s| sector_of((s as f32 + 0.5) * TAU / SEGS as f32) == Some(i)).collect();
        let (Some(&first), Some(&last)) = (inside.first(), inside.last()) else { continue };
        let crack = |s: u32| {
            let a = (s % SEGS) as f32 * TAU / SEGS as f32;
            out_of(a) * r_break(a)
        };
        for &s in &inside {
            let (t0, t1, l0, l1) = (crack(s), crack(s + 1), vertex(4, s), vertex(4, s + 1));
            let a = (s as f32 + 0.5) * TAU / SEGS as f32;
            stone.quad(t0, t1, l1, l0, Vec3::new(0.0, -4.0, 0.0), mul(LIP, 0.8), true);
            br.rock[i].quad(t0, t1, l1, l0, out_of(a) * 80.0, mul(LIP, 0.8), true);
        }
        for (s, toward) in [(first, -1.0f32), (last + 1, 1.0)] {
            let a = (s % SEGS) as f32 * TAU / SEGS as f32;
            let island = out_of(a + toward * -0.1) * 53.0 - Vec3::Y * 3.0;
            let piece = out_of(a + toward * 0.1) * 55.0 - Vec3::Y * 3.0;
            let top = crack(s);
            for j in 0..4 {
                let (p, q) = (vertex(j, s), vertex(j + 1, s));
                stone.tri(top, p, q, island, mul(LIP, 0.8), true);
                br.rock[i].tri(top, p, q, piece, mul(LIP, 0.8), true);
            }
        }
    }
    // The point.
    let tip = Vec3::new(0.0, TIP, 0.0);
    let last = PROFILE.len() - 1;
    for s in 0..SEGS {
        stone.tri(vertex(last, s), vertex(last, s + 1), tip, Vec3::new(0.0, TIP + 4.0, 0.0), DEEP, true);
    }
    // Rocks hanging under it, their tops hidden inside it.
    for k in 0..10u32 {
        let a = hash(k, 1) * TAU;
        let r = 6.0 + 18.0 * hash(k, 2);
        let base = Vec3::new(r * a.cos(), -20.0 - 6.0 * hash(k, 3), r * a.sin());
        let len = 12.0 + 14.0 * hash(k, 4);
        stone.prism(base, Vec3::NEG_Y, 6, 2.5 + 2.5 * hash(k, 5), 1.2 + hash(k, 6), len, 4.0 + 3.0 * hash(k, 7), hash(k, 8) * TAU, DEEP, mul(DEEP, 0.8));
    }
    // Big crystals jutting out of the underside, pointing out and down.
    for k in 0..9u32 {
        let a = hash(k, 21) * TAU;
        if sector_of(a).is_some() {
            continue;
        }
        let j = 3 + (hash(k, 22) * 5.0) as usize;
        let (y, f) = PROFILE[j];
        let r = edge(a) * f * 0.97;
        let base = Vec3::new(r * a.cos(), y, r * a.sin());
        let out = Vec3::new(a.cos(), -0.7 - 0.5 * hash(k, 23), a.sin()).normalize();
        let size = 1.0 + 1.4 * hash(k, 24);
        glow.prism(base, out, 5, 0.7 * size, 0.45 * size, 3.5 * size, 1.6 * size, hash(k, 25) * TAU, [1.0; 3], [1.0; 3]);
    }
}

/// The rim (a crenellated parapet on the wall ring, with a few broken blocks and rubble at its
/// foot), the eight towers in it with their rune bands, the slabs and rune rings on the boss's
/// points, the central sigil and the lines out to the points.
fn rim_and_floor(stone: &mut Facets, rubble: &mut Facets, runes: &mut Facets, dim: &mut Facets, crystals: &mut Facets, br: &mut Breakable) -> Vec<Vec3> {
    const SIDE: [f32; 3] = [0.40, 0.40, 0.47];
    const TOP: [f32; 3] = [0.55, 0.57, 0.66];
    const TOWER: [f32; 3] = [0.27, 0.26, 0.36];
    const CAP: [f32; 3] = [0.34, 0.33, 0.46];
    const SLAB: [f32; 3] = [0.34, 0.34, 0.41];
    let near_tower = |a: f32| (0..TOWERS).any(|k| ((a - tower_angle(k) + PI).rem_euclid(TAU) - PI).abs() < 0.045);
    // The parapet: 64 blocks round the ring, every other one taller.
    for k in 0..64u32 {
        let a = (k as f32 + 0.5) * TAU / 64.0 + (hash(k, 1) - 0.5) * 0.02;
        if near_tower(a) {
            continue;
        }
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let along = Vec3::new(-a.sin(), 0.0, a.cos());
        let tilt = Quat::from_axis_angle(along, (hash(k, 2) - 0.5) * 0.09);
        let width = TAU * RIM / 64.0 * (0.86 + 0.1 * hash(k, 3));
        let broken = hash(k, 4) < 0.1;
        let h = if broken { 1.1 + 0.3 * hash(k, 5) } else if k % 2 == 0 { 2.7 + 0.7 * hash(k, 5) } else { 1.9 + 0.5 * hash(k, 5) };
        let up = tilt * Vec3::Y;
        let blocks: &mut Facets = match sector_of(a) {
            Some(i) => &mut br.walls[i],
            None => &mut *stone,
        };
        blocks.block(out * RIM + up * (0.5 * h), [along, up, tilt * out], Vec3::new(0.5 * width, 0.5 * h, 1.1 + 0.15 * hash(k, 6)), mul(SIDE, 0.9 + 0.2 * hash(k, 7)), TOP);
        if broken {
            let bits: &mut Facets = match sector_of(a) {
                Some(i) => &mut br.rock[i],
                None => &mut *rubble,
            };
            for r in 0..3u32 {
                let at = out * (RIM - 2.2 - 1.5 * hash(k * 7 + r, 8)) + along * (hash(k * 7 + r, 9) - 0.5) * 3.0;
                let s = 0.35 + 0.35 * hash(k * 7 + r, 10);
                bits.rock(at + Vec3::Y * 0.25 * s, Vec3::splat(s), k * 31 + r, 0, SIDE, TOP);
            }
        }
    }
    // The towers: tapered four-sided, a cap, three rune bands; the crystal tops are returned.
    let mut tops = Vec::new();
    for k in 0..TOWERS {
        let a = tower_angle(k);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let h = tower_height(k);
        let up = (Vec3::Y + out * LEAN).normalize();
        let base = out * RIM;
        let (r0, r1, turn) = (FOOT, NECK, tower_turn(a));
        let sector = BREAKS.iter().position(|b| b.0 == k);
        let topple = BREAKS.iter().position(|b| b.1 == k);
        // A plinth round its foot (a toppling tower's stays as a stump).
        let plinth: &mut Facets = match sector {
            Some(i) => &mut br.walls[i],
            None => &mut *stone,
        };
        plinth.prism(base, Vec3::Y, 4, r0 + 0.5, r0 + 0.35, 1.2, 0.0, turn, SIDE, TOP);
        // The tower whose top snaps off as it lands: its body cut in two, the top piece apart
        // (the cut end a blunt point, hidden inside the top until it snaps).
        let cut = topple.filter(|&i| SNAPS[i]).map(|_| h + SPIRE - SNAP);
        let mut tip = Facets::default();
        let (body, runes): (&mut Facets, &mut Facets) = match (sector, topple) {
            (Some(i), _) => (&mut br.walls[i], &mut br.runes[i]),
            (_, Some(i)) => (&mut br.tower_walls[i], &mut br.tower_runes[i]),
            _ => (&mut *stone, &mut *runes),
        };
        let r_at = |y: f32| r0 + (r1 - r0) * (y / h);
        match cut {
            Some(c) => {
                body.prism(base, up, 4, r0, r_at(c), c, 0.9, turn, TOWER, TOWER);
                tip.prism(base + up * c, up, 4, r_at(c), r1, h - c, SPIRE, turn, TOWER, CAP);
            }
            None => body.prism(base, up, 4, r0, r1, h, SPIRE, turn, TOWER, CAP),
        }
        for band in (1..=BANDS).map(|j| j as f32 / (BANDS + 1) as f32) {
            let y = band * h;
            if cut.is_some_and(|c| y > c - 0.5) {
                continue;
            }
            let r = r_at(y) + 0.05;
            let corner = |c: u32, dy: f32| base + up * (y + dy) + Quat::from_axis_angle(up, turn + c as f32 * TAU / 4.0) * (Vec3::new(1.0, 0.0, 0.0).reject_from(up).normalize() * r);
            for c in 0..4u32 {
                let d = (c + 1) % 4;
                runes.quad(corner(c, -0.14), corner(d, -0.14), corner(d, 0.14), corner(c, 0.14), base + up * y, [1.0; 3], false);
            }
        }
        if let Some(i) = topple.filter(|_| cut.is_some()) {
            br.tower_tip[i] = tip;
        }
        tops.push(base + up * (h + SPIRE + 2.6));
    }
    // The boss's six points: a slab, a rune ring and six ticks round it.
    for (i, (p, _)) in arena_points().iter().enumerate() {
        let c = Vec3::new(p[0], 0.0, p[2]);
        stone.prism(c, Vec3::Y, 12, 2.6, 2.45, 0.14, 0.0, i as f32, SLAB, mul(TOP, 0.85));
        ring_strip(runes, c + Vec3::Y * 0.16, 1.72, 1.98, 32);
        for t in 0..6 {
            let a = t as f32 * TAU / 6.0 + i as f32 * 0.3;
            let (d, s) = (Vec3::new(a.cos(), 0.0, a.sin()), Vec3::new(-a.sin(), 0.0, a.cos()));
            let (q0, q1) = (c + Vec3::Y * 0.165 + d * 2.05, c + Vec3::Y * 0.165 + d * 2.38);
            runes.quad(q0 - s * 0.07, q0 + s * 0.07, q1 + s * 0.07, q1 - s * 0.07, c - Vec3::Y, [1.0; 3], false);
        }
        // A faint line from the centre sigil out to the point.
        let dir = c.normalize_or_zero();
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        let (from, to) = (dir * 5.0 + Vec3::Y * 0.04, dir * (c.length() - 2.7) + Vec3::Y * 0.04);
        dim.quad(from - side * 0.06, from + side * 0.06, to + side * 0.06, to - side * 0.06, Vec3::NEG_Y * 10.0, [1.0; 3], false);
    }
    // The centre sigil: two rings and a six-armed spiral.
    let y = Vec3::Y * 0.04;
    ring_strip(runes, y, 2.2, 2.42, 40);
    ring_strip(runes, y, 4.0, 4.16, 48);
    for arm in 0..6 {
        let pts: Vec<Vec3> = (0..=12)
            .map(|s| {
                let f = s as f32 / 12.0;
                let a = arm as f32 * TAU / 6.0 + f * 2.1;
                let r = 0.55 + 3.45 * f;
                y + Vec3::new(r * a.cos(), 0.0, r * a.sin())
            })
            .collect();
        for w in pts.windows(2) {
            let d = (w[1] - w[0]).normalize_or_zero();
            let s = Vec3::new(-d.z, 0.0, d.x) * 0.06;
            runes.quad(w[0] - s, w[0] + s, w[1] + s, w[1] - s, Vec3::NEG_Y * 10.0, [1.0; 3], false);
        }
    }
    // A faint ring just inside the boss's points.
    ring_strip(dim, y, 37.5, 37.65, 128);
    ring_strip(dim, y, 20.0, 20.12, 96);
    // Crystal clusters at the pillars' feet.
    for (i, &([x, z], r, _)) in ROCKS.iter().enumerate() {
        for k in 0..4u32 {
            let a = hash(i as u32, 60 + k) * TAU;
            let at = Vec3::new(x + (r + 0.2) * a.cos(), 0.0, z + (r + 0.2) * a.sin());
            let lean = (Vec3::Y * 2.0 + Vec3::new(a.cos(), 0.0, a.sin())).normalize();
            let s = 0.4 + 0.5 * hash(i as u32, 70 + k);
            crystals.prism(at - Vec3::Y * 0.3, lean, 5, 0.3 * s, 0.22 * s, 1.6 * s, 0.7 * s, a, [1.0; 3], [1.0; 3]);
        }
    }
    tops
}

/// A flat ring strip lying on the floor round `c` (inner r0, outer r1, n pieces).
fn ring_strip(f: &mut Facets, c: Vec3, r0: f32, r1: f32, n: u32) {
    for s in 0..n {
        let (a, b) = (s as f32 * TAU / n as f32, (s + 1) as f32 * TAU / n as f32);
        let at = |r: f32, t: f32| c + Vec3::new(r * t.cos(), 0.0, r * t.sin());
        f.quad(at(r0, a), at(r0, b), at(r1, b), at(r1, a), c - Vec3::Y, [1.0; 3], false);
    }
}

/// The sky dome's colours: near black at the top, a stormy violet grey at the horizon (a little
/// lighter where the hidden sun is), darker again below.
fn sky_mesh() -> Mesh {
    const ZENITH: [f32; 3] = [0.06, 0.06, 0.11];
    const HORIZON: [f32; 3] = [0.33, 0.30, 0.42];
    const BELOW: [f32; 3] = [0.12, 0.12, 0.18];
    let mut m = Sphere::new(1.0).mesh().uv(48, 32);
    let colours: Vec<[f32; 4]> = match m.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(ps)) => ps
            .iter()
            .map(|p| {
                let y = p[1];
                let mut c = if y >= 0.0 { mix(HORIZON, ZENITH, y.powf(0.55)) } else { mix(HORIZON, BELOW, (-y).powf(0.5)) };
                let toward = Vec2::new(p[0], p[2]).normalize_or_zero().dot(Vec2::new(0.6, 0.8)).max(0.0).powi(4);
                let near = (1.0 - y.abs()).powi(3);
                c = lin(mix(c, [0.55, 0.48, 0.58], 0.35 * toward * near));
                [c[0], c[1], c[2], 1.0]
            })
            .collect(),
        _ => Vec::new(),
    };
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    m
}

/// Linear filtering, clamped at the edges, for the soft sprites.
fn soft_sampler(image: &mut Image) {
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    image.sampler = crate::graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
}

/// A soft cloud puff sprite: a lumpy round blob fading out at its edge, light on top and darker
/// underneath (the cloud's own colour is its material's).
fn soft_puff() -> Image {
    const N: usize = 64;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = ((x as f32 + 0.5) / N as f32 * 2.0 - 1.0, (y as f32 + 0.5) / N as f32 * 2.0 - 1.0);
            let r = (u * u + v * v).sqrt();
            let around = (v.atan2(u) / TAU + 0.5) * 8.0;
            let lump = 0.8 + 0.2 * tile_noise(around, 0.5, 8, 21);
            let a = ((lump - r) / (lump * 0.6)).clamp(0.0, 1.0);
            let a = a * a * (3.0 - 2.0 * a) * (0.82 + 0.18 * tile_noise(u * 3.0 + 4.0, v * 3.0 + 4.0, 64, 22));
            let k = (0.6 + 0.4 * (1.0 - (v + 1.0) * 0.5)) * (0.92 + 0.08 * tile_noise(u * 5.0 + 9.0, v * 5.0 + 9.0, 64, 23));
            rgba.extend([(k * 255.0) as u8, (k * 255.0) as u8, (k * 255.0) as u8, (a * 255.0) as u8]);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N as u32, N as u32, rgba));
    soft_sampler(&mut image);
    image
}

/// A soft round glow sprite: white, bright in the middle and fading to nothing at its edge.
fn glow_dot() -> Image {
    const N: usize = 64;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = ((x as f32 + 0.5) / N as f32 * 2.0 - 1.0, (y as f32 + 0.5) / N as f32 * 2.0 - 1.0);
            let a = (1.0 - (u * u + v * v).sqrt()).clamp(0.0, 1.0).powf(2.2);
            rgba.extend([255, 255, 255, (a * 255.0) as u8]);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N as u32, N as u32, rgba));
    soft_sampler(&mut image);
    image
}

/// The turn that makes a sprite (a quad facing +Z) face the camera, kept upright.
fn facing(at: Vec3, cam: Vec3) -> Quat {
    let d = (cam - at).normalize_or(Vec3::Z);
    let up = if d.y.abs() > 0.98 { Vec3::Z } else { Vec3::Y };
    Transform::IDENTITY.looking_to(-d, up).rotation
}

/// The cloud sea: a wide disc far below, lighter under the island, fading into the horizon's
/// colour at its rim.
fn sea_mesh() -> Mesh {
    const RINGS: usize = 24;
    const SEGS: usize = 64;
    let mut p = vec![[0.0, SEA, 0.0]];
    let first = lin([0.38, 0.35, 0.47]);
    let mut c = vec![[first[0], first[1], first[2], 1.0]];
    for k in 1..=RINGS {
        let r = 4500.0 * (k as f32 / RINGS as f32).powi(2);
        let t = (r / 2500.0).min(1.0);
        let col = lin(mix([0.38, 0.35, 0.47], [0.33, 0.30, 0.42], t));
        for s in 0..SEGS {
            let a = s as f32 * TAU / SEGS as f32;
            p.push([r * a.cos(), SEA, r * a.sin()]);
            c.push([col[0], col[1], col[2], 1.0]);
        }
    }
    let mut idx = Vec::new();
    for s in 0..SEGS as u32 {
        idx.extend([0, 1 + s, 1 + (s + 1) % SEGS as u32]);
    }
    for k in 0..RINGS as u32 - 1 {
        let (a0, b0) = (1 + k * SEGS as u32, 1 + (k + 1) * SEGS as u32);
        for s in 0..SEGS as u32 {
            let t = (s + 1) % SEGS as u32;
            idx.extend([a0 + s, b0 + t, a0 + t, a0 + s, b0 + s, b0 + t]);
        }
    }
    let uv: Vec<[f32; 2]> = p.iter().map(|q| [q[0] / 160.0, q[2] / 160.0]).collect();
    let n = p.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
    m.insert_indices(Indices::U32(idx));
    m
}

/// Tiling value noise at (x, y) on a lattice of `period` cells.
fn tile_noise(x: f32, y: f32, period: u32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let p = period as i32;
    let g = |i: i32, j: i32| jitter(i.rem_euclid(p) as u32, j.rem_euclid(p) as u32, seed);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(fx), s(fy));
    let a = g(xi, yi) + (g(xi + 1, yi) - g(xi, yi)) * u;
    let b = g(xi, yi + 1) + (g(xi + 1, yi + 1) - g(xi, yi + 1)) * u;
    a + (b - a) * v
}

fn repeat_sampler(image: &mut Image) {
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor};
    image.sampler = crate::graphics::world_sampler(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
}

/// The flagstone texture: irregular slate stones (a tiling cell pattern, 6 by 6 stones) with dark
/// joints between them.
fn flagstones() -> Image {
    const N: usize = 128;
    const CELLS: usize = 6;
    let cell = N as f32 / CELLS as f32;
    let centre = |cx: i32, cy: i32| -> Vec2 {
        let (wx, wy) = (cx.rem_euclid(CELLS as i32) as u32, cy.rem_euclid(CELLS as i32) as u32);
        Vec2::new((cx as f32 + 0.2 + 0.6 * jitter(wx, wy, 1)) * cell, (cy as f32 + 0.2 + 0.6 * jitter(wx, wy, 2)) * cell)
    };
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let (gx, gy) = ((q.x / cell) as i32, (q.y / cell) as i32);
            let (mut d1, mut d2, mut id) = (f32::MAX, f32::MAX, (0u32, 0u32));
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (cx, cy) = (gx + dx, gy + dy);
                    let d = q.distance(centre(cx, cy));
                    if d < d1 {
                        d2 = d1;
                        d1 = d;
                        id = (cx.rem_euclid(CELLS as i32) as u32, cy.rem_euclid(CELLS as i32) as u32);
                    } else if d < d2 {
                        d2 = d;
                    }
                }
            }
            let tone = 0.82 + 0.3 * jitter(id.0, id.1, 3);
            let warm = jitter(id.0, id.1, 4) - 0.5;
            let grain = 0.94 + 0.08 * jitter(x as u32, y as u32, 5);
            let joint = ((d2 - d1) / 2.4).clamp(0.0, 1.0);
            let k = tone * grain * (0.45 + 0.55 * joint);
            let base = [0.38 + 0.04 * warm, 0.39, 0.45 - 0.03 * warm];
            rgba.extend(base.iter().map(|c| ((c * k).min(1.0) * 255.0) as u8));
            rgba.push(255);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N as u32, N as u32, rgba));
    repeat_sampler(&mut image);
    image
}

/// Cut stone (the rim's blocks, the towers, the slabs): courses of rough-dressed blocks, two
/// then three to a course, with dark mortar joints, a lighter top edge and a shadowed foot on each
/// block, chisel grain, chipped spots and moss in the lower joints. A grey the facets tint.
fn masonry_texture() -> Image {
    const N: usize = 128;
    const COURSES: usize = 4;
    let course = N / COURSES;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let row = y / course;
            let in_row = y % course;
            let blocks = if row % 2 == 0 { 2 } else { 3 };
            let xs = (x + row * 37) % N;
            let width = N / blocks;
            let col = (xs / width).min(blocks - 1);
            let in_col = xs - col * width;
            let id = (row * 7 + col) as u32;
            let mortar = in_row < 2 || in_col < 2;
            let grain = 0.88 + 0.12 * tile_noise(x as f32 / 8.0, y as f32 / 8.0, 16, 31);
            let chip = tile_noise(x as f32 / 4.0, y as f32 / 4.0, 32, 32) > 0.8;
            let mut k = if mortar {
                0.32
            } else {
                let edge = if in_row < 5 { 1.14 } else if in_row + 4 > course { 0.8 } else { 1.0 };
                let side = if in_col < 4 { 1.06 } else if in_col + 3 > width { 0.88 } else { 1.0 };
                (0.74 + 0.22 * jitter(id, 1, 77)) * grain * edge * side * if chip { 0.78 } else { 1.0 }
            };
            k = k.min(1.0);
            let moss = (mortar || in_row + 6 > course) && tile_noise(x as f32 / 6.0, y as f32 / 6.0, 21, 33) > 0.62;
            let c = if moss { [k * 0.8, k * 0.95, k * 0.78] } else { [k, k, k * 1.02] };
            rgba.extend(c.map(|v| (v.min(1.0) * 255.0) as u8));
            rgba.push(255);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N as u32, N as u32, rgba));
    repeat_sampler(&mut image);
    image
}

/// Rough rock (the island's underside, the floating rocks, the rubble): mottled noise with faint
/// strata. A grey the facets tint.
fn rock_texture() -> Image {
    const N: usize = 128;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
            let n = 0.5 * tile_noise(u * 4.0, v * 4.0, 4, 41) + 0.3 * tile_noise(u * 12.0, v * 12.0, 12, 42) + 0.2 * tile_noise(u * 32.0, v * 32.0, 32, 43);
            let strata = 0.06 * (v * TAU * 6.0 + n * 4.0).sin();
            let pit = if tile_noise(u * 24.0, v * 24.0, 24, 44) > 0.82 { 0.8 } else { 1.0 };
            let k = ((0.62 + 0.42 * n + strata) * pit).clamp(0.0, 1.0);
            rgba.extend([(k * 255.0) as u8, (k * 252.0) as u8, (k * 248.0) as u8, 255]);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N as u32, N as u32, rgba));
    repeat_sampler(&mut image);
    image
}

/// The cloud sea's texture: soft tiling noise in three octaves.
fn cloud_noise() -> Image {
    const N: usize = 128;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
            let n = 0.55 * tile_noise(u * 4.0, v * 4.0, 4, 11) + 0.3 * tile_noise(u * 8.0, v * 8.0, 8, 12) + 0.15 * tile_noise(u * 16.0, v * 16.0, 16, 13);
            let k = (0.62 + 0.5 * n).min(1.0);
            rgba.extend([(k * 255.0) as u8, (k * 255.0) as u8, (k * 255.0) as u8, 255]);
        }
    }
    let mut image = crate::graphics::with_mipmaps(crate::rgba_image(N as u32, N as u32, rgba));
    repeat_sampler(&mut image);
    image
}

/// What moves in the arena, placed each frame by `animate`.
#[derive(Component, Clone, Copy, Debug)]
pub enum Mover {
    /// Cloud far off (the sea's mounds and the storm walls): circles the island slowly.
    Drift { r: f32, a: f32, w: f32, y: f32, scale: Vec3 },
    /// A puff of the vortex overhead: turns faster near the eye.
    Vortex { r: f32, a: f32, y: f32, scale: Vec3 },
    /// A low cloud racing past with the wind (wrapping round a square 700 wide).
    Scud { x: f32, z: f32, y: f32, scale: Vec3 },
    /// A floating rock circling the island, bobbing and tumbling.
    Debris { r: f32, a: f32, w: f32, y: f32, spin: Vec3 },
    /// Mist drifting over the floor with the wind.
    Mist { x: f32, z: f32, s: f32 },
    /// A tower's storm crystal and its halo (tower k).
    Crystal(u32),
    Halo(u32),
    Drop(u32),
    Splash(u32),
    /// Lightning lines from the pool: the bright core and the glow.
    Core(u32),
    Glow(u32),
    /// A breaking sector (break i), a toppling tower, the crack's glow, the barrier, a bit of
    /// rubble falling with the sector, a third-stage fissure.
    Chunk(u32),
    Topple(u32),
    /// A snapping tower's top (falls with it, gone as it lands) and the shards it breaks into.
    Tip(u32),
    Shard(u32, u32),
    Crack(u32),
    Barrier(u32),
    Bit(u32, u32),
    Fissure(u32),
}

/// The arena's materials the animation changes, with their resting colours.
#[derive(Resource)]
pub struct StormLook {
    sky: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    walls: Handle<StandardMaterial>,
    barrier: Handle<StandardMaterial>,
    floor: Handle<StandardMaterial>,
    pillar: Handle<StandardMaterial>,
    runes: Handle<StandardMaterial>,
    dim: Handle<StandardMaterial>,
    crystal: Handle<StandardMaterial>,
    halo: Handle<StandardMaterial>,
    eye: Handle<StandardMaterial>,
    sea: Handle<StandardMaterial>,
    clouds: [(Handle<StandardMaterial>, [f32; 3], f32); 4],
    towers: Vec<Vec3>,
}

fn unlit(materials: &mut Assets<StandardMaterial>, c: [f32; 3], alpha: f32, add: bool) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgba(c[0], c[1], c[2], alpha),
        unlit: true,
        alpha_mode: if add { AlphaMode::Add } else if alpha < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque },
        cull_mode: None,
        ..default()
    })
}

/// Spawn the storm arena, each piece tagged with `part` (the world part that owns it).
pub fn spawn(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, part: impl Component + Copy) {
    use bevy::light::{NotShadowCaster, NotShadowReceiver};
    // The floor: lit, so the sun's shadows fall on it, a little glossy with the rain.
    let floor = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(flagstones())),
        perceptual_roughness: 0.62,
        reflectance: 0.25,
        cull_mode: None,
        ..default()
    });
    commands.spawn((Mesh3d(meshes.add(top_mesh())), MeshMaterial3d(floor.clone()), Transform::IDENTITY, NotShadowCaster, part));
    // The island's rock and the cut stone of the rim, towers and slabs, each with its texture
    // (shaded by the facets' colours).
    let mut textured = |tex: Image| materials.add(StandardMaterial { base_color: Color::WHITE, base_color_texture: Some(images.add(tex)), unlit: true, cull_mode: None, ..default() });
    let stone = textured(rock_texture());
    let walls = textured(masonry_texture());
    let runes = unlit(materials, [0.35, 0.85, 1.0], 0.95, true);
    let dim = unlit(materials, [0.35, 0.85, 1.0], 0.3, true);
    let crystal = unlit(materials, [0.55, 0.75, 1.0], 0.9, true);
    let halo = materials.add(StandardMaterial {
        base_color: Color::srgba(0.45, 0.6, 1.0, 0.5),
        base_color_texture: Some(images.add(glow_dot())),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    let (mut rock, mut masonry, mut rune, mut faint, mut glow) = (Facets::default(), Facets::default(), Facets::default(), Facets::default(), Facets::default());
    let mut br = Breakable::default();
    underside(&mut rock, &mut glow, &mut br);
    let towers = rim_and_floor(&mut masonry, &mut rock, &mut rune, &mut faint, &mut glow, &mut br);
    commands.spawn((Mesh3d(meshes.add(rock.mesh())), MeshMaterial3d(stone.clone()), Transform::IDENTITY, NotShadowReceiver, part));
    commands.spawn((Mesh3d(meshes.add(masonry.mesh())), MeshMaterial3d(walls.clone()), Transform::IDENTITY, NotShadowReceiver, part));
    for (f, m) in [(rune, &runes), (faint, &dim), (glow, &crystal)] {
        commands.spawn((Mesh3d(meshes.add(f.mesh())), MeshMaterial3d(m.clone()), Transform::IDENTITY, NotShadowCaster, NotShadowReceiver, part));
    }
    // The pieces that break: each sector with its floor, rock, stone and runes about its pivot;
    // each toppling tower about its foot; the crack's glow, the barrier and the falling bits.
    let barrier = materials.add(StandardMaterial {
        base_color: Color::srgba(0.35, 0.85, 1.0, 0.6),
        base_color_texture: Some(images.add(barrier_texture())),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    for i in 0..BREAKS.len() {
        let pivot = chunk_pivot(i);
        let top = meshes.add(chunk_top(i));
        let piece_rock = meshes.add(std::mem::take(&mut br.rock[i]).mesh_from(pivot));
        let piece_walls = meshes.add(std::mem::take(&mut br.walls[i]).mesh_from(pivot));
        let piece_runes = meshes.add(std::mem::take(&mut br.runes[i]).mesh_from(pivot));
        commands.spawn((Transform::from_translation(pivot), Visibility::Visible, Mover::Chunk(i as u32), part)).with_children(|c| {
            c.spawn((Mesh3d(top), MeshMaterial3d(floor.clone()), NotShadowCaster));
            c.spawn((Mesh3d(piece_rock), MeshMaterial3d(stone.clone()), NotShadowReceiver));
            c.spawn((Mesh3d(piece_walls), MeshMaterial3d(walls.clone()), NotShadowReceiver));
            c.spawn((Mesh3d(piece_runes), MeshMaterial3d(runes.clone()), NotShadowCaster, NotShadowReceiver));
        });
        let (foot, _) = topple_pivot(i);
        let tower_walls = meshes.add(std::mem::take(&mut br.tower_walls[i]).mesh_from(foot));
        let tower_runes = meshes.add(std::mem::take(&mut br.tower_runes[i]).mesh_from(foot));
        commands.spawn((Transform::from_translation(foot), Visibility::Visible, Mover::Topple(i as u32), part)).with_children(|c| {
            c.spawn((Mesh3d(tower_walls), MeshMaterial3d(walls.clone()), NotShadowReceiver));
            c.spawn((Mesh3d(tower_runes), MeshMaterial3d(runes.clone()), NotShadowCaster, NotShadowReceiver));
        });
        if SNAPS[i] {
            let tip = meshes.add(std::mem::take(&mut br.tower_tip[i]).mesh_from(foot));
            commands.spawn((Transform::from_translation(foot), Visibility::Visible, Mover::Tip(i as u32), part)).with_children(|c| {
                c.spawn((Mesh3d(tip), MeshMaterial3d(walls.clone()), NotShadowReceiver));
            });
            for k in 0..SHARDS {
                let mut f = Facets::default();
                // The towers' own stone (rim_and_floor's TOWER and CAP).
                f.rock(Vec3::ZERO, Vec3::new(1.0, 0.7, 1.2), 700 + k * 5 + i as u32, 0, [0.27, 0.26, 0.36], [0.34, 0.33, 0.46]);
                commands.spawn((Mesh3d(meshes.add(f.mesh())), MeshMaterial3d(walls.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowReceiver, Mover::Shard(i as u32, k), part));
            }
        }
        commands.spawn((Mesh3d(meshes.add(crack_mesh(i))), MeshMaterial3d(runes.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NotShadowReceiver, Mover::Crack(i as u32), part));
        commands.spawn((Mesh3d(meshes.add(barrier_mesh(i))), MeshMaterial3d(barrier.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NotShadowReceiver, Mover::Barrier(i as u32), part));
        for k in 0..10u32 {
            let mut f = Facets::default();
            let s = 0.6 + 1.0 * hash(k, i as u32 + 310);
            f.rock(Vec3::ZERO, Vec3::splat(s), 600 + k * 3 + i as u32, 0, [0.42, 0.39, 0.38], [0.5, 0.5, 0.56]);
            commands.spawn((Mesh3d(meshes.add(f.mesh())), MeshMaterial3d(stone.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowReceiver, Mover::Bit(i as u32, k), part));
        }
    }
    for k in 0..5u32 {
        commands.spawn((Mesh3d(meshes.add(fissure_mesh(k))), MeshMaterial3d(runes.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NotShadowReceiver, Mover::Fissure(k), part));
    }
    // The stage's pillars, in a darker storm stone, with the cloud wisps at their feet.
    let pillar = materials.add(StandardMaterial { base_color: Color::srgb(0.34, 0.34, 0.45), perceptual_roughness: 0.8, reflectance: 0.12, ..default() });
    let puff_tex = images.add(soft_puff());
    let glow_tex = images.add(glow_dot());
    let soft = |materials: &mut Assets<StandardMaterial>, tex: &Handle<Image>, c: [f32; 3], alpha: f32, add: bool| {
        materials.add(StandardMaterial {
            base_color: Color::srgba(c[0], c[1], c[2], alpha),
            base_color_texture: Some(tex.clone()),
            unlit: true,
            alpha_mode: if add { AlphaMode::Add } else { AlphaMode::Blend },
            cull_mode: None,
            ..default()
        })
    };
    let mist = soft(materials, &puff_tex, [0.8, 0.82, 0.94], 0.55, false);
    // A flat soft patch lying on the floor (the wisps and the drifting mist).
    let patch = meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(1.5)).mesh());
    // A sprite turned to the camera each frame (clouds and halos).
    let sprite = meshes.add(Rectangle::new(1.0, 1.0));
    for (i, &([x, z], r, h)) in ROCKS.iter().enumerate() {
        commands.spawn((Mesh3d(meshes.add(rock_mesh(i as u32 + 1, r, h))), MeshMaterial3d(pillar.clone()), Transform::from_xyz(x, 0.0, z), part));
        for k in 0..5 {
            let phase = k as f32 * 1.2566 + i as f32;
            commands.spawn((Mesh3d(patch.clone()), MeshMaterial3d(mist.clone()), Transform::from_xyz(x, 0.5, z), NotShadowCaster, NotShadowReceiver, Wisp(i, phase, 0.9 + 0.25 * (k % 3) as f32), part));
        }
    }
    // The tower crystals and their halos.
    let gem = {
        let mut f = Facets::default();
        let (top, bot) = (Vec3::Y * 1.6, Vec3::NEG_Y * 1.2);
        let ring: Vec<Vec3> = (0..4).map(|k| Vec3::new((k as f32 * TAU / 4.0).cos() * 0.7, 0.0, (k as f32 * TAU / 4.0).sin() * 0.7)).collect();
        for k in 0..4 {
            let j = (k + 1) % 4;
            f.tri(ring[k], ring[j], top, Vec3::ZERO, [1.0; 3], false);
            f.tri(ring[k], ring[j], bot, Vec3::ZERO, [1.0; 3], false);
        }
        meshes.add(f.mesh())
    };
    for k in 0..TOWERS {
        let at = towers[k as usize];
        commands.spawn((Mesh3d(gem.clone()), MeshMaterial3d(crystal.clone()), Transform::from_translation(at), NotShadowCaster, Mover::Crystal(k), part));
        commands.spawn((Mesh3d(sprite.clone()), MeshMaterial3d(halo.clone()), Transform::from_translation(at), NotShadowCaster, NotShadowReceiver, Mover::Halo(k), part));
    }
    // The sky and the sea of clouds below.
    let sky = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, fog_enabled: false, ..default() });
    commands.spawn((Mesh3d(meshes.add(sky_mesh())), MeshMaterial3d(sky.clone()), Transform::from_scale(Vec3::splat(SKY)), NotShadowCaster, NotShadowReceiver, part));
    let sea = materials.add(StandardMaterial { base_color_texture: Some(images.add(cloud_noise())), unlit: true, cull_mode: None, ..default() });
    commands.spawn((Mesh3d(meshes.add(sea_mesh())), MeshMaterial3d(sea.clone()), Transform::IDENTITY, NotShadowCaster, NotShadowReceiver, part));
    // Clouds: the sea's mounds, the storm walls on the horizon, the vortex and the low scud.
    let clouds = [
        ([0.42, 0.39, 0.52], 0.95),
        ([0.24, 0.22, 0.33], 1.0),
        ([0.2, 0.19, 0.27], 0.75),
        ([0.38, 0.28, 0.52], 0.95),
    ]
    .map(|(c, a)| (soft(materials, &puff_tex, c, a, false), c, a));
    let mut puffs: Vec<(usize, Mover)> = Vec::new();
    for k in 0..60u32 {
        let s = 40.0 + 100.0 * hash(k, 101);
        puffs.push((0, Mover::Drift { r: 90.0 + 1400.0 * hash(k, 102).powi(2), a: hash(k, 103) * TAU, w: 0.004 + 0.004 * hash(k, 104), y: SEA + 0.12 * s, scale: Vec3::new(2.4 * s, 0.9 * s, 1.0) }));
    }
    for k in 0..40u32 {
        let s = 150.0 + 150.0 * hash(k, 111);
        // The storm walls stay low on the horizon, leaving a band of lighter sky above them.
        puffs.push((1, Mover::Drift { r: 700.0 + 400.0 * hash(k, 112), a: k as f32 * TAU / 40.0 + hash(k, 113) * 0.2, w: 0.003, y: -60.0 + 90.0 * hash(k, 114), scale: Vec3::new(2.4 * s, 0.9 * s, 1.0) }));
    }
    for arm in 0..3u32 {
        for j in 0..16u32 {
            let r = 18.0 + j as f32 * 13.0 + 4.0 * hash(arm * 16 + j, 121);
            let s = 7.0 + r * 0.22;
            let m = if r < 60.0 { 3 } else if r < 130.0 { 1 } else { 2 };
            puffs.push((m, Mover::Vortex { r, a: arm as f32 * TAU / 3.0 + j as f32 * 0.42, y: 92.0 + 0.08 * r + 6.0 * hash(arm * 16 + j, 122), scale: Vec3::new(2.8 * s, 2.0 * s, 1.0) }));
        }
    }
    for k in 0..22u32 {
        let s = 18.0 + 22.0 * hash(k, 131);
        puffs.push((2, Mover::Scud { x: hash(k, 132) * 700.0, z: hash(k, 133) * 700.0, y: 42.0 + 14.0 * hash(k, 134), scale: Vec3::new(2.6 * s, 0.9 * s, 1.0) }));
    }
    for (m, mover) in puffs {
        commands.spawn((Mesh3d(sprite.clone()), MeshMaterial3d(clouds[m].0.clone()), Transform::IDENTITY, NotShadowCaster, NotShadowReceiver, mover, part));
    }
    // The vortex's eye.
    let eye = soft(materials, &glow_tex, [0.55, 0.35, 0.9], 0.5, true);
    commands.spawn((Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(45.0)).mesh())), MeshMaterial3d(eye.clone()), Transform::from_xyz(0.0, 112.0, 0.0), NotShadowCaster, NotShadowReceiver, part));
    // The floating rocks.
    for k in 0..16u32 {
        let mut f = Facets::default();
        let size = 2.0 + 6.0 * hash(k, 141).powi(2);
        f.rock(Vec3::ZERO, Vec3::new(size, size * 0.8, size), 200 + k, 1, [0.36, 0.33, 0.33], [0.26, 0.33, 0.28]);
        let spin = Vec3::new(hash(k, 142) - 0.5, hash(k, 143) - 0.5, hash(k, 144) - 0.5) * 0.3;
        commands.spawn((
            Mesh3d(meshes.add(f.mesh())),
            MeshMaterial3d(stone.clone()),
            Transform::IDENTITY,
            NotShadowReceiver,
            Mover::Debris { r: 72.0 + 100.0 * hash(k, 145), a: hash(k, 146) * TAU, w: (0.02 + 0.03 * hash(k, 147)) * if hash(k, 148) < 0.3 { -1.0 } else { 1.0 }, y: -25.0 + 60.0 * hash(k, 149), spin },
            part,
        ));
    }
    // Mist over the floor.
    let low = soft(materials, &puff_tex, [0.8, 0.82, 0.94], 0.3, false);
    for k in 0..24u32 {
        commands.spawn((Mesh3d(patch.clone()), MeshMaterial3d(low.clone()), Transform::IDENTITY, NotShadowCaster, NotShadowReceiver, Mover::Mist { x: hash(k, 151) * 96.0, z: hash(k, 152) * 96.0, s: 3.0 + 3.5 * hash(k, 153) }, part));
    }
    // Rain, splashes and the lightning lines.
    let streak = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(4));
    let rain = unlit(materials, [0.7, 0.78, 0.95], 0.4, true);
    for k in 0..DROPS {
        commands.spawn((Mesh3d(streak.clone()), MeshMaterial3d(rain.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NotShadowReceiver, Mover::Drop(k), part));
    }
    let splash_mesh = meshes.add(Torus::new(0.85, 1.0).mesh().minor_resolution(4).major_resolution(16));
    let splash = unlit(materials, [0.7, 0.8, 1.0], 0.35, true);
    for k in 0..SPLASHES {
        commands.spawn((Mesh3d(splash_mesh.clone()), MeshMaterial3d(splash.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NotShadowReceiver, Mover::Splash(k), part));
    }
    let core = unlit(materials, [0.95, 0.95, 1.0], 1.0, true);
    let bolt_glow = unlit(materials, [0.55, 0.6, 1.0], 0.35, true);
    for k in 0..BOLT_LINES {
        commands.spawn((Mesh3d(streak.clone()), MeshMaterial3d(core.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NotShadowReceiver, Mover::Core(k), part));
        commands.spawn((Mesh3d(streak.clone()), MeshMaterial3d(bolt_glow.clone()), Transform::IDENTITY, Visibility::Hidden, NotShadowCaster, NotShadowReceiver, Mover::Glow(k), part));
    }
    commands.insert_resource(StormLook { sky, stone, walls, barrier, floor, pillar, runes, dim, crystal, halo, eye, sea, clouds, towers });
}

/// A lightning strike in the sky: when it started, from where to where, and how bright.
#[derive(Default)]
pub struct Strike {
    next: f32,
    start: f32,
    from: Vec3,
    to: Vec3,
    power: f32,
    n: u32,
    /// The arc between two towers' crystals: when it started and the first tower.
    arc_next: f32,
    arc_start: f32,
    arc_tower: u32,
}

/// How long a strike lasts, and its flicker: (seen, brightness 0 to 1) at `age` seconds.
fn flicker(age: f32) -> (bool, f32) {
    const LIFE: f32 = 0.55;
    if !(0.0..LIFE).contains(&age) {
        return (false, 0.0);
    }
    let on = age < 0.07 || (0.13..0.2).contains(&age) || (0.28..0.44).contains(&age);
    let fade = 1.0 - age / LIFE;
    (on, if on { fade } else { 0.15 * fade })
}

/// The rain streak's place for drop k at time t around the camera at c, with the wind: world
/// fixed across (wrapping round a 64-unit box round the camera) and falling 42 units a second.
/// None once it has fallen below the island's floor (inside its edge) or the sea.
pub fn drop_at(k: u32, t: f32, c: Vec3, wind: Vec2) -> Option<(Vec3, Vec3)> {
    const BOX: f32 = 64.0;
    const H: f32 = 36.0;
    const SPEED: f32 = 42.0;
    let fall = ((t * SPEED + hash(k, 3) * H) / H).fract() * H;
    let y = c.y + 18.0 - fall;
    let wrap = |v: f32, centre: f32| centre + (v - centre + 0.5 * BOX).rem_euclid(BOX) - 0.5 * BOX;
    let slant = wind * 0.03 * fall;
    let x = wrap(hash(k, 1) * BOX + slant.x, c.x);
    let z = wrap(hash(k, 2) * BOX + slant.y, c.z);
    let floor = if Vec2::new(x, z).length() < edge(z.atan2(x)) { 0.0 } else { SEA };
    if y < floor {
        return None;
    }
    // A streak right at the lens would fill the screen.
    if Vec3::new(x, y, z).distance(c) < 3.0 {
        return None;
    }
    let dir = Vec3::new(wind.x * 0.03, -1.0, wind.y * 0.03).normalize();
    let p = Vec3::new(x, y, z);
    Some((p, p + dir * 1.3))
}

/// Place everything that moves in the arena, run the lightning and light the island by it, and
/// dim the sun under the storm (restored once the arena is gone).
#[allow(clippy::too_many_arguments)]
pub fn animate(
    time: Res<Time>,
    state: Option<Res<PlayState>>,
    look: Option<Res<StormLook>>,
    mut movers: Query<(&Mover, &mut Transform, &mut Visibility)>,
    cams: Query<&GlobalTransform, With<crate::orbit::Orbit>>,
    mut suns: Query<&mut DirectionalLight, With<crate::shadow_view::Sun>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut strike: Local<Strike>,
    mut was_on: Local<bool>,
) {
    let _span = crate::perf::span("storm_arena");
    let (Some(look), false) = (look, movers.is_empty()) else {
        if std::mem::replace(&mut *was_on, false) {
            for mut sun in &mut suns {
                sun.illuminance = crate::graphics::sun_illuminance();
                sun.color = Color::WHITE;
            }
        }
        return;
    };
    *was_on = true;
    let t = time.elapsed_secs();
    let play = state.as_ref().map(|s| &s.play);
    let fx = play.and_then(|p| p.cloud_fx());
    let stage = fx.as_ref().map_or(1, |d| d.stage.clamp(1, 3));
    let s = (stage - 1) as f32;
    let cam = cams.iter().next().map_or(Vec3::new(0.0, 5.0, -10.0), |g| g.translation());
    let wind_a = 0.6 + 0.4 * (t * 0.05).sin();
    let wind = Vec2::new(wind_a.cos(), wind_a.sin()) * (6.0 + 5.0 * s);
    // The breaks: each one's age in ticks once it has come (the game's ticks, so a paused game
    // holds them).
    let ticks = play.map_or(0, |p| p.ticks);
    let ages: Vec<f32> = play.map_or(Vec::new(), |p| p.storm_breaks.iter().map(|&b| ticks.saturating_sub(b) as f32).collect());
    let age = |i: usize| ages.get(i).copied();
    // A tower is gone once its break has come (fallen with its sector or toppled).
    let gone = |k: u32| BREAKS.iter().enumerate().any(|(i, &(a, b))| (a == k || b == k) && age(i).is_some());

    // The strikes: every 2 to 7 seconds (sooner by stage), three in ten on a tower's crystal.
    let st = &mut *strike;
    if st.next == 0.0 {
        st.next = t + 1.5;
        st.arc_next = t + 2.0;
    }
    if t >= st.next {
        st.n += 1;
        let n = st.n;
        st.start = t;
        let k = (hash(n, 2) * TOWERS as f32) as usize % TOWERS as usize;
        if hash(n, 1) < 0.3 && !gone(k as u32) {
            st.to = look.towers[k];
            st.from = Vec3::new((hash(n, 3) - 0.5) * 40.0, 112.0, (hash(n, 4) - 0.5) * 40.0);
            st.power = 1.0;
        } else {
            let a = hash(n, 5) * TAU;
            let r = 220.0 + 450.0 * hash(n, 6);
            st.from = Vec3::new(r * a.cos(), 115.0 + 30.0 * hash(n, 7), r * a.sin());
            st.to = st.from + Vec3::new((hash(n, 8) - 0.5) * 90.0, SEA - st.from.y, (hash(n, 9) - 0.5) * 90.0);
            st.power = 0.55;
        }
        st.next = t + (2.0 + 5.0 * hash(n, 10)) / (1.0 + 0.35 * s);
        // NEOPETS_STORM_STRIKES=seconds: a strike that often instead (diagnostic, for screenshots).
        if let Some(every) = crate::envs::var("NEOPETS_STORM_STRIKES").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|e| *e > 0.05) {
            st.next = t + every;
        }
    }
    if t >= st.arc_next {
        st.arc_start = t;
        st.arc_tower = (hash(st.n + 77, (t * 10.0) as u32) * TOWERS as f32) as u32 % TOWERS;
        st.arc_next = t + (1.2 + 2.0 * hash(st.n + 99, (t * 10.0) as u32)) / (1.0 + 0.5 * s);
    }
    let (seen, mut flash) = flicker(t - st.start);
    flash *= st.power;
    // The fight's own light: the boss's bolt flickers the island, the reply and stage changes
    // flash it.
    if let Some(d) = &fx {
        if d.charge == Some(1) && !d.beams.is_empty() {
            flash = flash.max(0.18 + 0.12 * jitter((t * 30.0) as u32, 5, 5));
        }
    }
    if let Some(p) = play {
        for b in &p.cloud_bursts {
            let age = (b.total - b.left) as f32 / 60.0;
            let k = match b.kind {
                crate::play::BurstKind::Reflect => 1.0,
                crate::play::BurstKind::Stage => 0.7,
                _ => 0.0,
            };
            if k > 0.0 && age < 0.3 {
                flash = flash.max(k * (1.0 - age / 0.3));
            }
        }
    }
    // A break's own strike, from the vortex's eye down onto the sector's tower, outshines the
    // others; a crystal reaching the boss flashes too.
    let breaking = (0..BREAKS.len()).find_map(|i| age(i).filter(|a| *a < 33.0).map(|a| (i, a)));
    let (seen, from, to, strike_age, strike_n) = match breaking {
        Some((i, a)) => {
            let (on, light) = flicker(a / 60.0);
            flash = flash.max(light);
            (on, Vec3::new(0.0, 112.0, 0.0), look.towers[BREAKS[i].0 as usize], a / 60.0, 1000 + i as u32)
        }
        None => (seen, st.from, st.to, t - st.start, st.n),
    };
    for a in &ages {
        if (108.0..124.0).contains(a) {
            flash = flash.max(0.55 * (1.0 - (a - 108.0) / 16.0));
        }
    }
    // The bolts' lines.
    let mut cores: Vec<Transform> = Vec::new();
    let mut glows: Vec<Transform> = Vec::new();
    if seen {
        let jag = strike_n.wrapping_mul(131) ^ (strike_age * 20.0) as u32;
        let pts = bolt_points(from, to, jag, 5, 0.22, 26.0);
        // A far strike is drawn thicker so it still reads at its distance.
        let wide = ((to - cam).length() / 110.0).max(1.0);
        for w in pts.windows(2) {
            cores.extend(line_tf(w[0], w[1], 0.18 * wide));
            glows.extend(line_tf(w[0], w[1], 0.9 * wide));
        }
        for b in 0..2u32 {
            let j = 6 + (hash(jag, 30 + b) * 20.0) as usize;
            let along = (pts[j + 1] - pts[j]).normalize_or(Vec3::NEG_Y);
            let dir = (along + Vec3::new(hash(jag, 40 + b) - 0.5, 0.0, hash(jag, 50 + b) - 0.5) * 1.6).normalize_or(along);
            let len = (to - from).length() * (0.12 + 0.12 * hash(jag, 60 + b));
            let fork = bolt_points(pts[j], pts[j] + dir * len, jag ^ (b + 1) * 7919, 3, 0.3, 8.0);
            for w in fork.windows(2) {
                cores.extend(line_tf(w[0], w[1], 0.1 * wide));
                glows.extend(line_tf(w[0], w[1], 0.5 * wide));
            }
        }
    }
    let arc_age = t - st.arc_start;
    if arc_age < 0.28 && (arc_age < 0.1 || arc_age > 0.16) && !gone(st.arc_tower) && !gone((st.arc_tower + 1) % TOWERS) {
        let k = st.arc_tower as usize;
        let (a, b) = (look.towers[k], look.towers[(k + 1) % TOWERS as usize]);
        let sag = (a + b) * 0.5 - Vec3::Y * 4.0;
        let jag = (t * 25.0) as u32 ^ st.arc_tower;
        for (p, q, seed) in [(a, sag, jag), (sag, b, jag ^ 0x55)] {
            for w in bolt_points(p, q, seed, 3, 0.3, 2.5).windows(2) {
                cores.extend(line_tf(w[0], w[1], 0.07));
                glows.extend(line_tf(w[0], w[1], 0.35));
            }
        }
    }

    // Light the island by the flash; the runes pulse in the stage's colour.
    let materials: &mut Assets<StandardMaterial> = &mut materials;
    let set = |materials: &mut Assets<StandardMaterial>, h: &Handle<StandardMaterial>, c: Color| {
        if materials.get(h).is_some_and(|m| m.base_color != c) {
            if let Some(mut m) = materials.get_mut(h) {
                m.base_color = c;
            }
        }
    };
    let lift = 1.0 + 1.5 * flash;
    let rune = match stage {
        1 => [0.35, 0.85, 1.0],
        2 => [0.62, 0.5, 1.0],
        _ => [1.0, 0.36, 0.72],
    };
    let charging = fx.as_ref().is_some_and(|d| d.charge == Some(0));
    let pulse = 0.75 + 0.25 * (t * 2.2).sin() + if charging { 0.3 * jitter((t * 20.0) as u32, 1, 1) } else { 0.0 };
    let glow = (pulse + 1.5 * flash).min(2.5);
    set(materials, &look.sky, Color::linear_rgb(lift * 0.95, lift * 0.97, lift * 1.08));
    set(materials, &look.stone, Color::linear_rgb(lift, lift, lift * 1.06));
    set(materials, &look.walls, Color::linear_rgb(lift, lift, lift * 1.06));
    set(materials, &look.sea, Color::linear_rgb(lift, lift, lift * 1.05));
    set(materials, &look.runes, Color::srgba(rune[0], rune[1], rune[2], (0.8 * glow).min(1.0)));
    set(materials, &look.dim, Color::srgba(rune[0], rune[1], rune[2], 0.25 * glow));
    set(materials, &look.crystal, Color::srgba(mix(rune, [0.8, 0.85, 1.0], 0.4)[0], mix(rune, [0.8, 0.85, 1.0], 0.4)[1], mix(rune, [0.8, 0.85, 1.0], 0.4)[2], (0.7 * glow).min(1.0)));
    set(materials, &look.halo, Color::srgba(rune[0], rune[1], rune[2], (0.14 * glow).min(0.5)));
    set(materials, &look.eye, Color::srgba(0.55 + 0.1 * s, 0.35, 0.9 - 0.15 * s, (0.35 + 0.15 * (t * 0.9).sin() + 0.6 * flash).min(1.0)));
    for (h, c, a) in &look.clouds {
        set(materials, h, Color::srgba((c[0] * lift).min(1.0), (c[1] * lift).min(1.0), (c[2] * lift * 1.05).min(1.0), *a));
    }
    if let Some(mut m) = materials.get_mut(&look.barrier) {
        m.base_color = Color::srgba(rune[0], rune[1], rune[2], 0.5 + 0.2 * (t * 6.0).sin() + 0.3 * flash);
        m.uv_transform.translation = Vec2::new(0.0, t * 0.35);
    }
    if let Some(mut m) = materials.get_mut(&look.floor) {
        let e = LinearRgba::rgb(0.22 * flash, 0.24 * flash, 0.32 * flash);
        if m.emissive != e {
            m.emissive = e;
        }
    }
    if let Some(mut m) = materials.get_mut(&look.pillar) {
        let e = LinearRgba::rgb(0.2 * flash, 0.22 * flash, 0.3 * flash);
        if m.emissive != e {
            m.emissive = e;
        }
    }
    if let Some(mut m) = materials.get_mut(&look.sea) {
        let scroll = Vec2::new(t * 0.004, t * 0.0025);
        if m.uv_transform.translation != scroll {
            m.uv_transform.translation = scroll;
        }
    }
    for mut sun in &mut suns {
        let want = crate::graphics::sun_illuminance() * (0.5 + 1.6 * flash);
        if (sun.illuminance - want).abs() > want * 0.01 {
            sun.illuminance = want;
        }
        let colour = Color::srgb(0.78, 0.84, 1.0);
        if sun.color != colour {
            sun.color = colour;
        }
    }

    // A tower's crystal: at home; shaking once its break comes; then flying into the boss.
    let crystal_at = |k: u32| -> Option<Vec3> {
        let home = look.towers[k as usize] + Vec3::Y * 0.3 * (t * 1.3 + k as f32).sin();
        let Some(i) = BREAKS.iter().position(|&(a, b)| a == k || b == k) else { return Some(home) };
        match age(i) {
            None => Some(home),
            Some(g) if g < 40.0 => Some(home + Vec3::new(jitter(g as u32, k, 7) - 0.5, jitter(g as u32, k, 8) - 0.5, jitter(g as u32, k, 9) - 0.5) * 0.6),
            Some(g) if g < 110.0 => {
                let target = fx.as_ref().map_or(home, |d| Vec3::from(d.body));
                let f = (g - 40.0) / 70.0;
                let e = f * f * (3.0 - 2.0 * f);
                Some(home.lerp(target, e) + Vec3::Y * 10.0 * (f * PI).sin())
            }
            _ => None,
        }
    };
    // Everything that moves.
    let rain_count = (DROPS as f32 * [0.45, 0.75, 1.0][stage as usize - 1]) as u32;
    for (mover, mut tr, mut vis) in &mut movers {
        let placed: Option<Transform> = match *mover {
            Mover::Drift { r, a, w, y, scale } => {
                let a = a + t * w;
                let at = Vec3::new(r * a.cos(), y, r * a.sin());
                Some(Transform::from_translation(at).with_scale(scale).with_rotation(facing(at, cam)))
            }
            Mover::Vortex { r, a, y, scale } => {
                let a = a + t * 1.4 / r.sqrt() * (1.0 + 0.3 * s);
                let at = Vec3::new(r * a.cos(), y, r * a.sin());
                Some(Transform::from_translation(at).with_scale(scale).with_rotation(facing(at, cam)))
            }
            Mover::Scud { x, z, y, scale } => {
                let wrap = |v: f32| (v + 350.0).rem_euclid(700.0) - 350.0;
                let d = wind * 4.0 * t;
                let at = Vec3::new(wrap(x + d.x), y, wrap(z + d.y));
                Some(Transform::from_translation(at).with_scale(scale).with_rotation(facing(at, cam)))
            }
            Mover::Debris { r, a, w, y, spin } => {
                let a = a + t * w;
                let bob = 1.5 * (t * 0.4 + a * 3.0).sin();
                Some(Transform::from_xyz(r * a.cos(), y + bob, r * a.sin()).with_rotation(Quat::from_scaled_axis(spin * t)))
            }
            Mover::Mist { x, z, s: size } => {
                let wrap = |v: f32| (v + 48.0).rem_euclid(96.0) - 48.0;
                let d = wind * 0.25 * t;
                let (px, pz) = (wrap(x + d.x), wrap(z + d.y));
                // Thinner toward the island's edge and close to the camera (a puff at the lens
                // reads as a pane, not as mist).
                let near = ((Vec2::new(px - cam.x, pz - cam.z).length() - 4.0) / 10.0).clamp(0.0, 1.0);
                let fade = ((46.0 - Vec2::new(px, pz).length()) / 8.0).clamp(0.0, 1.0) * near;
                (fade > 0.02).then(|| Transform::from_xyz(px, 0.3 + 0.15 * (t * 0.7 + x).sin(), pz).with_scale(Vec3::new(size, 1.0, size * 1.4) * fade).with_rotation(Quat::from_rotation_y(-wind.y.atan2(wind.x))))
            }
            Mover::Crystal(k) => crystal_at(k).map(|at| Transform::from_translation(at).with_rotation(Quat::from_rotation_y(t * 0.9 + k as f32))),
            Mover::Halo(k) => crystal_at(k).map(|at| {
                let size = 5.0 + 0.8 * (t * 3.0 + k as f32).sin() + 4.0 * flash;
                Transform::from_translation(at).with_scale(Vec3::new(size, size, 1.0)).with_rotation(facing(at, cam))
            }),
            Mover::Chunk(i) => {
                let p = chunk_pivot(i as usize);
                let a = tower_angle(BREAKS[i as usize].0);
                match age(i as usize) {
                    None => Some(Transform::from_translation(p)),
                    // Cracking: it shakes and sags.
                    Some(g) if g < CRACK => {
                        let k = g / CRACK;
                        let shake = Vec3::new(jitter(g as u32, i, 1) - 0.5, (jitter(g as u32, i, 2) - 0.5) * 0.5, jitter(g as u32, i, 3) - 0.5) * 0.25 * k;
                        Some(Transform::from_translation(p + shake - Vec3::Y * 0.3 * k))
                    }
                    // Falling: away from the island, tipping outward, gone into the clouds.
                    Some(g) => {
                        let dt = (g - CRACK) / 60.0;
                        (dt < 5.0).then(|| Transform::from_translation(p + out_of(a) * (4.0 * dt) - Vec3::Y * (0.3 + 14.0 * dt * dt)).with_rotation(Quat::from_axis_angle(along_of(a), -(0.2 * dt + 0.3 * dt * dt))))
                    }
                }
            }
            Mover::Topple(i) => Some(toppled(i as usize, age(i as usize))),
            Mover::Tip(i) => match age(i as usize) {
                Some(g) if g >= TELL + TOPPLE => None,
                g => Some(toppled(i as usize, g)),
            },
            Mover::Shard(i, k) => age(i as usize).and_then(|g| shard_at(i as usize, k, g)),
            Mover::Crack(i) => age(i as usize).filter(|g| *g < CRACK + 24.0).map(|_| Transform::IDENTITY),
            Mover::Barrier(i) => age(i as usize).filter(|g| *g > CRACK - 8.0).map(|g| Transform::from_scale(Vec3::new(1.0, ((g - CRACK + 8.0) / 24.0).clamp(0.02, 1.0), 1.0))),
            Mover::Bit(i, k) => age(i as usize).and_then(|g| {
                let dt = (g - CRACK - 6.0 * hash(k, i + 300)) / 60.0;
                (0.0..5.0).contains(&dt).then(|| {
                    let a0 = tower_angle(BREAKS[i as usize].0) + (hash(k, i + 301) - 0.5) * 1.6 * SECTOR_HALF;
                    let start = out_of(a0) * (51.0 + 7.0 * hash(k, i + 302)) - Vec3::Y * (1.0 + 3.0 * hash(k, i + 303));
                    let at = start + out_of(a0) * ((2.0 + 4.0 * hash(k, i + 304)) * dt) - Vec3::Y * (0.5 * (22.0 + 12.0 * hash(k, i + 305)) * dt * dt);
                    Transform::from_translation(at).with_rotation(Quat::from_scaled_axis(Vec3::new(hash(k, 1), hash(k, 2), hash(k, 3)) * 4.0 * dt))
                })
            }),
            Mover::Fissure(k) => age(1).and_then(|g| {
                let f = ((g - 30.0 - 10.0 * k as f32) / 80.0).clamp(0.0, 1.0);
                (f > 0.0).then(|| Transform::from_scale(Vec3::new(f, 1.0, f)))
            }),
            Mover::Drop(k) if k < rain_count => drop_at(k, t, cam, wind).and_then(|(a, b)| line_tf(a, b, 0.018)),
            Mover::Drop(_) => None,
            Mover::Splash(k) if k < SPLASHES * (stage as u32 + 1) / 4 => {
                let period = 0.35 + 0.4 * hash(k, 1);
                let phase = t / period + hash(k, 2);
                let (n, f) = (phase.floor() as u32, phase.fract());
                let at = Vec3::new(cam.x + (hash(k ^ n.wrapping_mul(97), 3) - 0.5) * 44.0, 0.03, cam.z + (hash(k ^ n.wrapping_mul(97), 4) - 0.5) * 44.0);
                (f < 0.5 && Vec2::new(at.x, at.z).length() < WALL - 1.0).then(|| Transform::from_translation(at).with_scale(Vec3::new(0.1 + 0.5 * f, 0.02, 0.1 + 0.5 * f)))
            }
            Mover::Splash(_) => None,
            Mover::Core(k) => cores.get(k as usize).copied(),
            Mover::Glow(k) => glows.get(k as usize).copied(),
        };
        match placed {
            Some(x) => {
                crate::set_if(&mut tr, x);
                crate::set_if(&mut vis, Visibility::Visible);
            }
            None => crate::set_if(&mut vis, Visibility::Hidden),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_island_holds_the_wall_and_the_towers() {
        for k in 0..3600 {
            let a = k as f32 * TAU / 3600.0;
            assert!(edge(a) > RIM + 3.0, "edge {} at {a}", edge(a));
        }
    }

    #[test]
    fn every_mesh_is_finite_and_whole() {
        let (mut stone, mut walls, mut rune, mut dim, mut glow) = (Facets::default(), Facets::default(), Facets::default(), Facets::default(), Facets::default());
        let mut br = Breakable::default();
        underside(&mut stone, &mut glow, &mut br);
        let towers = rim_and_floor(&mut walls, &mut stone, &mut rune, &mut dim, &mut glow, &mut br);
        for i in 0..BREAKS.len() {
            for piece in [&br.rock[i], &br.walls[i], &br.runes[i], &br.tower_walls[i], &br.tower_runes[i]] {
                assert!(!piece.p.is_empty() && piece.p.iter().flatten().all(|v| v.is_finite()), "break {i}");
            }
            for m in [chunk_top(i), crack_mesh(i), barrier_mesh(i)] {
                assert!(m.count_vertices() > 10);
            }
        }
        for k in 0..5 {
            assert!(fissure_mesh(k).count_vertices() > 10);
        }
        assert_eq!(towers.len(), TOWERS as usize);
        for f in [&stone, &walls, &rune, &dim, &glow] {
            assert!(!f.p.is_empty() && f.p.len() % 3 == 0);
            assert!(f.p.iter().chain(&f.n).flatten().all(|v| v.is_finite()));
            assert!(f.c.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        }
        // The island hangs below the floor and nothing of the rock rises above the towers.
        assert!(stone.p.iter().chain(&walls.p).all(|p| p[1] >= TIP - 1.0 && p[1] < TALL + SPIRE + 1.0));
        for i in 0..BREAKS.len() {
            assert_eq!(br.tower_tip[i].p.is_empty(), !SNAPS[i]);
            assert!(br.tower_tip[i].p.iter().flatten().all(|v| v.is_finite()));
        }
        assert!(stone.uv.iter().chain(&walls.uv).flatten().all(|v| v.is_finite()));
        for m in [top_mesh(), sea_mesh(), sky_mesh()] {
            assert!(m.count_vertices() > 100);
        }
    }

    #[test]
    fn rain_stays_round_the_camera_and_lands_on_the_floor() {
        let cam = Vec3::new(10.0, 6.0, -5.0);
        for k in 0..DROPS {
            for t in [0.0f32, 0.37, 5.0, 123.4] {
                if let Some((a, b)) = drop_at(k, t, cam, Vec2::new(8.0, 3.0)) {
                    assert!((a.x - cam.x).abs() <= 32.01 && (a.z - cam.z).abs() <= 32.01, "drop {k} at {a:?}");
                    assert!(a.y >= 0.0 && a.y <= cam.y + 18.0);
                    assert!(b.y < a.y);
                }
            }
        }
    }

    #[test]
    fn the_breaks_fall_clear_of_the_fight() {
        for (i, &(sector, topple)) in BREAKS.iter().enumerate() {
            assert_eq!(sector_of(tower_angle(sector)), Some(i));
            assert_eq!(sector_of(tower_angle(topple)), None);
            for p in fallen_line(i) {
                for (q, _) in arena_points() {
                    assert!(Vec2::new(p.x - q[0], p.z - q[2]).length() > LYING + 5.0, "break {i}: the fallen tower at {p:?} lies on the point {q:?}");
                }
                for ([x, z], r, _) in ROCKS {
                    assert!(Vec2::new(p.x - x, p.z - z).length() > LYING + r);
                }
            }
        }
        for k in 0..3600 {
            let r = r_break(k as f32 * TAU / 3600.0);
            assert!(r > WALL && r < RIM + 1.5);
        }
    }

    #[test]
    fn a_bolt_meets_a_fallen_tower_once_it_lies() {
        let line = fallen_line(0);
        let mid = line[line.len() / 2];
        let side = along_of(tower_angle(BREAKS[0].1));
        let (a, b) = ((mid + side * 6.0).to_array(), (mid - side * 6.0).to_array());
        assert!(fallen_hit(a, b, 1).is_some());
        assert!(fallen_hit(a, b, 0).is_none());
    }

    #[test]
    fn a_fallen_tower_lies_flat_from_the_wall_to_the_middle() {
        for (i, &(_, k)) in BREAKS.iter().enumerate() {
            let a = tower_angle(k);
            let (pivot, axis) = topple_pivot(i);
            let lying = Quat::from_axis_angle(axis, lying_angle(k));
            let up = (Vec3::Y + out_of(a) * LEAN).normalize();
            let h = tower_height(k);
            // The middle of the inner face at the foot and under the spire, once the tower lies.
            for (y, r) in [(0.0, FOOT), (h, NECK)] {
                let p = lying * (out_of(a) * (RIM - r * FRAC_1_SQRT_2) + up * y - pivot);
                assert!(p.y > -0.05 && p.y < 0.2, "tower {k} lies at {p:?} at height {y}");
            }
            // The spire's point comes down on the centre.
            let point = pivot + lying * (out_of(a) * RIM + up * (h + SPIRE) - pivot);
            assert!(Vec2::new(point.x, point.z).length() < 0.6 && point.y > 0.0 && point.y < 2.0, "tower {k}'s point lands at {point:?}");
            assert!(fallen_line(i).iter().all(|p| p.length() < WALL));
        }
        // The first lies right to the centre; the second, its top snapped off, leaves room for
        // the hero (radius 1.175) to pass between them there.
        assert!(fallen_line(0).last().unwrap().length() < 2.5);
        let gap = fallen_line(0).iter().flat_map(|p| fallen_line(1).into_iter().map(move |q| Vec2::new(p.x - q.x, p.z - q.z).length())).fold(f32::MAX, f32::min) - 2.0 * LYING;
        assert!(gap > 2.0 * 1.175 + 1.0, "the gap at the centre is {gap}");
    }

    #[test]
    fn a_fallen_tower_is_stood_on_and_walked_up() {
        use neopets_sim::contact::{push, resolve_floor};
        for i in 0..BREAKS.len() {
            let k = BREAKS[i].1;
            let (out, along) = (out_of(tower_angle(k)), along_of(tower_angle(k)));
            let (pivot, _) = topple_pivot(i);
            let boxes = fallen_boxes(i);
            assert_eq!(boxes.len(), if SNAPS[i] { 1 } else { 2 });
            for b in &boxes {
                assert!(b.origin.iter().chain(b.extents.iter()).all(|v| v.is_finite()) && b.extents.iter().all(|&e| e > 0.0));
                // Within the wall's inner face.
                assert!(Vec3::from(b.origin).length() < WALL + 0.5);
            }
            // Dropped onto a box's top anywhere along it, the hero stands on it, on the tower's top.
            for b in &boxes {
                let [ev, ea, eb] = b.extents;
                let [v, a, s] = b.axes.map(Vec3::from);
                for f in [0.1f32, 0.5, 0.9] {
                    let mut p = (Vec3::from(b.origin) + a * f * ea + s * 0.5 * eb + v * (ev - 0.2)).to_array();
                    let (hit, floor) = resolve_floor(&mut p, &boxes, HERO_RADIUS);
                    assert!(hit && floor && ((Vec3::from(p) - Vec3::from(b.origin)).dot(v) - (ev - 0.1)).abs() < 1e-3, "break {i}: not held on the top: {p:?}");
                }
            }
            let x = 0.5 * fallen_length(i);
            let mut p = (pivot - out * x + Vec3::Y * (2.0 * lying_half(k, x) - 0.15)).to_array();
            let _ = resolve_floor(&mut p, &boxes, HERO_RADIUS);
            assert!((p[1] - (2.0 * lying_half(k, x) - 0.1)).abs() < 0.02, "break {i}: stands at {p:?} on a top {}", 2.0 * lying_half(k, x));
            // Walking up the top from its inner end to the wall, nothing stops him.
            let body = fallen_length(i).min(tower_height(k));
            let mut p = (pivot - out * (body - 1.0) + Vec3::Y * 3.0).to_array();
            for _ in 0..((body - 2.0) / 0.25) as usize {
                p[1] -= 0.05;
                let _ = resolve_floor(&mut p, &boxes, HERO_RADIUS);
                p = (Vec3::from(p) + out * 0.25).to_array();
            }
            let _ = resolve_floor(&mut p, &boxes, HERO_RADIUS);
            assert!(p[1] > 3.9 && (pivot - Vec3::from(p)).dot(out) < 2.0, "break {i}: walked up to {p:?}");
            // Beside a tower on the floor, the hero is pushed sideways, not up.
            let mut p = (pivot - out * 20.0 + along * (lying_half(k, 20.0) + 0.6)).to_array();
            let (hit, floor) = resolve_floor(&mut p, &boxes, HERO_RADIUS);
            assert!(hit && !floor && p[1] == 0.0 && (Vec3::from(p) - pivot).dot(along) > box_half(k) + HERO_RADIUS - 0.01, "break {i}: beside it at {p:?}");
            // The inner end of its top is in reach of the hero's jump (about 3.6).
            assert!(2.0 * lying_half(k, body) < 3.0);
            // A hero under it as it lands ends beside it, clear of every box; on it, he stays.
            for x in [0.5f32, 10.0, 30.0, fallen_length(i) - 0.5] {
                for s in [-0.4f32, 0.0, 0.7] {
                    let under = pivot - out * x + along * s;
                    let to = out_from_under(i, under.to_array()).expect("under the tower");
                    assert!(boxes.iter().all(|b| push(to, b, HERO_RADIUS).is_none()), "break {i}: moved to {to:?}, still in it");
                }
                let on = pivot - out * x + Vec3::Y * 2.0 * lying_half(k, x);
                assert!(out_from_under(i, on.to_array()).is_none());
            }
        }
    }

    #[test]
    fn a_jump_near_the_edge_or_short_of_the_top_lands_on_it() {
        use neopets_sim::contact::resolve_floor;
        let k = BREAKS[0].1;
        let (out, along) = (out_of(tower_angle(k)), along_of(tower_angle(k)));
        let (pivot, _) = topple_pivot(0);
        let boxes = fallen_boxes(0);
        let (x, top) = (30.0, 2.0 * lying_half(k, 30.0));
        let at = |s: f32, y: f32| (pivot - out * x + along * s + Vec3::Y * y).to_array();
        // Near the edge (where the box push alone shoves him off) and up to 1.0 short: on top.
        for (s, y) in [(box_half(k) + 0.8 * HERO_RADIUS, top - 0.3), (-box_half(k), top - 1.05), (0.0, top - 0.15)] {
            let mut p = at(s, y);
            assert!(boxes.iter().any(|b| onto_top(&mut p, b)), "not put on top from {s}, {y}");
            assert!((p[1] - (top - 0.1)).abs() < 0.03, "put at {p:?}");
            let (hit, _) = resolve_floor(&mut p, &boxes, HERO_RADIUS);
            assert!(!hit, "then pushed off");
        }
        // Past the edge, too far under, or on the floor beside it: left alone.
        for (s, y) in [(box_half(k) + HERO_RADIUS, top - 0.3), (0.0, top - 1.3), (box_half(k) + 0.5, 0.0)] {
            let mut p = at(s, y);
            assert!(!boxes.iter().any(|b| onto_top(&mut p, b)), "put on top from {s}, {y}");
        }
    }

    #[test]
    fn the_snapped_top_shatters_onto_the_floor() {
        assert!(shard_at(0, 3, TELL + TOPPLE + 30.0).is_none());
        assert!(shard_at(1, 3, TELL + TOPPLE - 1.0).is_none());
        for k in 0..SHARDS {
            let first = shard_at(1, k, TELL + TOPPLE).unwrap();
            let rest = shard_at(1, k, TELL + TOPPLE + 600.0).unwrap();
            assert!(first.translation.is_finite() && rest.translation.is_finite());
            assert!(first.translation.y > 0.3, "shard {k} starts at {:?}", first.translation);
            assert!((rest.translation.y - 0.35 * rest.scale.x).abs() < 0.01, "shard {k} rests at {:?}", rest.translation);
            assert!(Vec2::new(rest.translation.x, rest.translation.z).length() < 16.0);
            assert_eq!(rest, shard_at(1, k, TELL + TOPPLE + 900.0).unwrap());
        }
    }

    #[test]
    fn strikes_flicker_then_end() {
        assert!(flicker(0.01).0 && !flicker(0.1).0 && flicker(0.3).0);
        assert_eq!(flicker(0.6), (false, 0.0));
        assert_eq!(flicker(-0.1), (false, 0.0));
    }

    #[test]
    fn the_icosphere_splits_cleanly() {
        let (v, f) = ico(1);
        assert_eq!((v.len(), f.len()), (42, 80));
        assert!(v.iter().all(|p| (p.length() - 1.0).abs() < 1e-5));
    }
}
