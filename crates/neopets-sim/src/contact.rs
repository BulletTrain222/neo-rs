//! Box push-out of a point (SPEC-0018, Box convention and Point versus box with radius r): a box
//! is a low corner o, a vertical axis V and two horizontal axes A and B with signed full extents.
//! A point inside the box grown by r is pushed out through the nearest face. The corner rule and
//! the preferred-face rule (Medium-Low in the spec) are not implemented.

use crate::hero::Vec3;

/// SPEC-0040 Layout, body size: both heroes have radius 1.175 and height 3.5.
pub const HERO_RADIUS: f32 = 1.175;
const TOP_MARGIN: f32 = 0.1;
const BOTTOM_BIAS: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxShape {
    pub origin: Vec3,
    /// Vertical, A and B axes (unit, perpendicular).
    pub axes: [Vec3; 3],
    /// Extents along V, A and B (signed; used as stored).
    pub extents: [f32; 3],
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The push out of a point: the face (1 top, 2 bottom, 3 low B, 4 high B, 5 high A, 6 low A),
/// its outward normal and the push distance. None when the point is outside the grown box.
pub fn push(p: Vec3, b: &BoxShape, r: f32) -> Option<(u8, Vec3, f32)> {
    push_grown(p, b, r, false)
}

/// `push` with the top-growth flag the follow camera passes (SPEC-0027 Eye pass per-primitive
/// routines, Box push): the inside test reaches r above the top less 0.1, and a top push moves
/// by its depth plus r.
pub fn push_grown(p: Vec3, b: &BoxShape, r: f32, grow: bool) -> Option<(u8, Vec3, f32)> {
    let g = if grow { r } else { 0.0 };
    let d = [p[0] - b.origin[0], p[1] - b.origin[1], p[2] - b.origin[2]];
    let [vax, aax, bax] = b.axes;
    let (v, a, bb) = (dot(d, vax), dot(d, aax), dot(d, bax));
    let [ev, ea, eb] = b.extents;
    let inside = -r < a && a < ea + r && -r < bb && bb < eb + r && -r < v && v < ev - TOP_MARGIN + g;
    if !inside {
        return None;
    }
    let neg = |x: Vec3| x.map(|c| -c);
    let faces = [
        (1u8, vax, ev - TOP_MARGIN - v),
        (2, neg(vax), v + BOTTOM_BIAS),
        (3, neg(bax), bb),
        (4, bax, eb - bb),
        (5, aax, ea - a),
        (6, neg(aax), a),
    ];
    // Smallest depth wins; ties go to the lower face number.
    let mut best = faces[0];
    for f in &faces[1..] {
        if f.2 < best.2 {
            best = *f;
        }
    }
    // Top gate: a shallow top with all side depths above -0.5 r takes the top face.
    if faces[0].2 < 0.25 && faces[2..].iter().all(|f| f.2 > -0.5 * r) {
        best = faces[0];
    }
    let dist = match best.0 {
        1 => best.2 + g,
        2 => (v + BOTTOM_BIAS + 0.5 * r).abs(),
        _ => best.2 + r,
    };
    Some((best.0, best.1, dist))
}

/// A collision sphere pushes (slides) a character when its flag word has bit 0 (SPEC-0018
/// Kind-1 sphere, character side, code pass 2026-11-09: bit 0 slides; bits 3, 4 and 9 do other
/// things and never push).
pub fn sphere_pushes(id: u16) -> bool {
    id & 1 != 0
}

/// The body cylinder a sphere is tested against: the hero's radius and height from the feet.
pub const BODY_HEIGHT: f32 = 3.5;

/// Sphere contact (SPEC-0018 Kind-1 sphere, character side): each sphere (centre, radius)
/// against the body's upright flat-ended cylinder standing on `p` (radius 1.175, height 3.5);
/// an overlap moves the body out along the line from the sphere's centre to the cylinder's
/// nearest point by the overlap. Returns whether any pushed.
pub fn resolve_spheres(p: &mut Vec3, spheres: &[(Vec3, f32)]) -> bool {
    let mut any = false;
    for &(c, r) in spheres {
        let (dx, dz) = (c[0] - p[0], c[2] - p[2]);
        let dh = dx.hypot(dz);
        let y = c[1].clamp(p[1], p[1] + BODY_HEIGHT);
        let (ux, uz) = if dh > 1e-6 { (dx / dh, dz / dh) } else { (1.0, 0.0) };
        let reach = dh.min(HERO_RADIUS);
        // The cylinder's nearest point to the centre.
        let q = [p[0] + ux * reach, y, p[2] + uz * reach];
        let d = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
        let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let inside = dh < HERO_RADIUS && c[1] > p[1] && c[1] < p[1] + BODY_HEIGHT;
        if inside {
            // The centre inside the body: out horizontally to the touching distance.
            let m = HERO_RADIUS + r - dh;
            p[0] -= ux * m;
            p[2] -= uz * m;
            any = true;
        } else if dist < r && dist > 1e-6 {
            let m = r - dist;
            for k in 0..3 {
                p[k] += d[k] / dist * m;
            }
            any = true;
        }
    }
    any
}

/// SPEC-0040 Behavior 14A, pending contact tag 1 (R-0272), for a sphere centre between the
/// mover's feet and the top of its body cylinder (`feet.y <= centre.y <= feet.y + height`): the
/// hit is a horizontal distance L from the centre to the mover's axis strictly below
/// `body_r + sphere_r`; the push is horizontal, out to exactly that distance, and the velocity's
/// component into the normal is removed when the velocity moves into it. Returns whether it hit.
/// Not built: a centre above the head or below the feet (SPEC-0018's oblique cases), and the
/// mover exactly on the axis (no defined direction).
pub fn sphere_push(feet: &mut Vec3, velocity: &mut Vec3, centre: Vec3, sphere_r: f32, body_r: f32, height: f32) -> bool {
    if !(feet[1] <= centre[1] && centre[1] <= feet[1] + height) {
        return false;
    }
    let (dx, dz) = (feet[0] - centre[0], feet[2] - centre[2]);
    let l = (dx * dx + dz * dz).sqrt();
    let reach = body_r + sphere_r;
    if !(l < reach) || l <= 0.0 {
        return false;
    }
    let n = [dx / l, 0.0, dz / l];
    let depth = reach - l;
    feet[0] += n[0] * depth;
    feet[2] += n[2] * depth;
    let vn = velocity[0] * n[0] + velocity[2] * n[2];
    if vn < 0.0 {
        velocity[0] -= vn * n[0];
        velocity[2] -= vn * n[2];
    }
    true
}

/// `resolve_floor` with the predicted-point retry (SPEC-0018 the box push; G-214): a box the
/// first test misses is tried again at p + `lead` (`Body::lead`); a hit there pushes nothing
/// (push 0) and a top face sets the floor flag (floor 1). A hero pushed up to the strict bound,
/// 0.1 under a box top, misses the first test on the next tick and is held there by the retry.
/// The retry's clip of the velocity into a side face is not built.
pub fn resolve_floor_retry(p: &mut Vec3, boxes: &[BoxShape], r: f32, lead: Vec3) -> (bool, bool) {
    let (mut hit, mut floor) = (false, false);
    for b in boxes {
        if let Some((face, n, dist)) = push(*p, b, r) {
            for k in 0..3 {
                p[k] += n[k] * dist;
            }
            hit = true;
            floor |= face == 1 && n[1].abs() > 0.9;
        } else if let Some((face, n, _)) = push([p[0] + lead[0], p[1] + lead[1], p[2] + lead[2]], b, r) {
            hit = true;
            floor |= face == 1 && n[1].abs() > 0.9;
        }
    }
    (hit, floor)
}

/// Push a point out of every box it is inside, in order, and report whether any pushed.
pub fn resolve(p: &mut Vec3, boxes: &[BoxShape], r: f32) -> bool {
    resolve_floor(p, boxes, r).0
}

/// `resolve`, also reporting whether a push was out of a top face whose normal (the box's V
/// axis) has a vertical part above 0.9: the character's floor flag, so a hero stands on a box top
/// (SPEC-0018 Zero-radius contact of a character, boxes of positive thickness).
pub fn resolve_floor(p: &mut Vec3, boxes: &[BoxShape], r: f32) -> (bool, bool) {
    let (mut hit, mut floor) = (false, false);
    for b in boxes {
        if let Some((face, n, dist)) = push(*p, b, r) {
            for k in 0..3 {
                p[k] += n[k] * dist;
            }
            hit = true;
            floor |= face == 1 && n[1].abs() > 0.9;
        }
    }
    (hit, floor)
}

/// The slide response for a cylinder contact (SPEC-0018 Cylinders (kind 3) against the hero,
/// Response direction; Breakable cylinders; Tree trunks): `d` is the move and `n` the unit normal
/// toward the axis that `upright_cylinder_push` gives. With motion into the pole (or none) and a
/// depth of 0.05 or less nothing changes, so the hero may rest that far inside; otherwise the
/// position moves by `d`, and only motion away from the pole (n . v below 0) is clipped.
pub fn cylinder_slide(p: &mut Vec3, vel: &mut Vec3, (d, n): (Vec3, Vec3)) {
    let into = dot(*vel, n);
    if into >= 0.0 && dot(d, d).sqrt() <= 0.05 {
        return;
    }
    for k in 0..3 {
        p[k] += d[k];
    }
    if into < 0.0 {
        for k in 0..3 {
            vel[k] -= into * n[k];
        }
    }
}

/// The finite cylinder test's parallel branch and the slide response's move for an upright owner
/// body (feet `p`, radius `owner_r`, height `owner_h`) against an upright cylinder (base centre,
/// length, radius), SPEC-0018 Breakable cylinders against characters and Tree trunks against the
/// hero: contact when the horizontal distance L is at most r + owner_r and the two centres are
/// within half the summed heights. The move puts the owner on the circle of r + owner_r. When L
/// is below owner_r and the axial overlap is at most 0.4 the end-cap rule uses the vertical
/// axis instead, moving the owner toward the volume by the overlap. Returns the move and the
/// unit normal from the owner toward the volume.
pub fn upright_cylinder_push(p: Vec3, owner_r: f32, owner_h: f32, base: Vec3, length: f32, radius: f32) -> Option<(Vec3, Vec3)> {
    let (dx, dz) = (base[0] - p[0], base[2] - p[2]);
    let l = dx.hypot(dz);
    let reach = radius + owner_r;
    let offset = (p[1] + 0.5 * owner_h) - (base[1] + 0.5 * length);
    let overlap = 0.5 * (length + owner_h) - offset.abs();
    if l > reach || overlap < 0.0 {
        return None;
    }
    if l < owner_r && overlap <= 0.4 {
        let down = if offset > 0.0 { -1.0 } else { 1.0 };
        return Some(([0.0, down * overlap, 0.0], [0.0, down, 0.0]));
    }
    let n = if l > 1e-4 { [dx / l, 0.0, dz / l] } else { [1.0, 0.0, 0.0] };
    let depth = l - reach;
    Some(([n[0] * depth, 0.0, n[2] * depth], n))
}

/// A region character's body in the push between characters: its feet, radius and height, and whether the push moves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub at: Vec3,
    pub radius: f32,
    pub height: f32,
    pub moves: bool,
}

/// SPEC-0040 Behavior 11, the region characters' branch: each body that moves, in list order, is pushed level out of every
/// other body whose centre is under 20 units away, by the whole overlap of the two upright cylinders; two that stand on
/// one axis stay. The flags say which bodies were touched. Heroes are not in the list: they never push a character here.
pub fn push_apart(bodies: &mut [Body]) -> Vec<bool> {
    let mut touched = vec![false; bodies.len()];
    for i in (0..bodies.len()).filter(|&i| bodies[i].moves).collect::<Vec<_>>() {
        for j in 0..bodies.len() {
            let (a, b) = (bodies[i], bodies[j]);
            if i == j || (0..3).map(|k| (a.at[k] - b.at[k]).powi(2)).sum::<f32>() >= 400.0 {
                continue;
            }
            let (dx, dz) = (a.at[0] - b.at[0], a.at[2] - b.at[2]);
            let l = dx.hypot(dz);
            let up = (a.at[1] + 0.5 * a.height - b.at[1] - 0.5 * b.height).abs();
            let depth = a.radius + b.radius - l;
            if depth <= 0.0 || up > 0.5 * (a.height + b.height) || l < 1e-4 {
                continue;
            }
            bodies[i].at[0] += dx / l * depth;
            bodies[i].at[2] += dz / l * depth;
            (touched[i], touched[j]) = (true, true);
        }
    }
    touched
}

/// SPEC-0018 Cylinders (kind 3) against the hero for a record whose axis is not upright: contact
/// is the general branch of the finite cylinder test (`combat::finite_overlap`, the record as
/// shape A, the owner's upright body, feet `p`, radius `owner_r`, height `owner_h`, as shape B).
/// The general branch's depth and normal outputs are not built (this build's push, user report
/// 203: the zipline post's leaning legs let the hero through): the owner moves horizontally
/// straight away from the record's axis point at its body's middle height, by the least distance
/// (to about 0.001) that ends the overlap, and the normal points toward the axis as for an
/// upright pole, so `cylinder_slide` keeps motion into it and the push holds the owner outside.
pub fn tilted_cylinder_push(p: Vec3, owner_r: f32, owner_h: f32, base: Vec3, axis: Vec3, length: f32, radius: f32) -> Option<(Vec3, Vec3)> {
    use crate::combat::{Cylinder, finite_overlap};
    let record = Cylinder { center: std::array::from_fn(|k| base[k] + 0.5 * length * axis[k]), axis, radius, length: length.abs() };
    let body = |q: Vec3| Cylinder { center: [q[0], q[1] + 0.5 * owner_h, q[2]], axis: [0.0, 1.0, 0.0], radius: owner_r, length: owner_h };
    if !finite_overlap(&record, &body(p)) {
        return None;
    }
    let mid = p[1] + 0.5 * owner_h;
    let q = if axis[1].abs() > 1e-4 {
        let t = ((mid - base[1]) / axis[1]).clamp(length.min(0.0), length.max(0.0));
        std::array::from_fn(|k| base[k] + t * axis[k])
    } else {
        record.center
    };
    let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
    let l = dx.hypot(dz);
    let n = if l > 1e-4 { [dx / l, 0.0, dz / l] } else { [1.0, 0.0, 0.0] };
    let clear = |s: f32| !finite_overlap(&record, &body([p[0] - n[0] * s, p[1], p[2] - n[2] * s]));
    let mut hi = radius + owner_r + 0.5;
    for _ in 0..4 {
        if clear(hi) {
            break;
        }
        hi *= 2.0;
    }
    if !clear(hi) {
        return None;
    }
    let mut lo = 0.0;
    for _ in 0..14 {
        let m = 0.5 * (lo + hi);
        if clear(m) {
            hi = m;
        } else {
            lo = m;
        }
    }
    Some(([-n[0] * hi, 0.0, -n[2] * hi], n))
}

/// A wall edge (a frame record, SPEC-0018 and SPEC-0033 Behavior 37): the face plane (unit
/// normal, offset), the run plane, the top plane, the length L and the height value H.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallEdge {
    pub face: [f32; 4],
    pub run: [f32; 4],
    pub top: [f32; 4],
    pub length: f32,
    pub height: f32,
    /// The record's type byte (+0x4C): type 6 touches from both sides (SPEC-0033 Behavior 51A).
    pub kind: i8,
}

fn plane(q: [f32; 4], p: Vec3) -> f32 {
    q[0] * p[0] + q[1] * p[1] + q[2] * p[2] + q[3]
}

impl WallEdge {
    /// SPEC-0033 Behavior 37: the height where the top plane reaches H, lowered by 0.25.
    pub fn edge_height(&self, p: Vec3) -> f32 {
        let m = self.top;
        (self.height - m[0] * p[0] - m[2] * p[2] - m[3]) / m[1] - 0.25
    }

    /// Two-sided wall correction of a body of radius r at p. The ordinary-wall rule of SPEC-0018
    /// (Petpet frame-record wall pass): the correction is r − |a| along the face normal, toward
    /// the side the point is on, where a is the face-plane value. Gates taken from the edge
    /// tests of SPEC-0033 Behavior 37: a near-vertical face (|n_y| ≤ 0.2) and a run-plane value
    /// inside (0, L). The height gate (the top more than 0.25 above the feet, so a low step is not
    /// a wall) is this implementation's choice: the hero's own wall routine is not specified in
    /// that detail (Medium-Low; R-0011).
    pub fn push(&self, p: Vec3, r: f32) -> Option<Vec3> {
        let n = [self.face[0], self.face[1], self.face[2]];
        if n[1].abs() > 0.2 || self.length <= 0.0 {
            return None;
        }
        let a = plane(self.face, p);
        let s = plane(self.run, p);
        if a.abs() >= r || s <= 0.0 || s >= self.length || self.top[1] == 0.0 {
            return None;
        }
        // The wall hangs H below its top edge: the top-plane value is 0 at its bottom. A body
        // whose feet are 3.5 (the hero height) or more below the bottom is not touched.
        if self.edge_height(p) <= p[1] + 0.25 || plane(self.top, p) <= -3.5 {
            return None;
        }
        let side = if a < 0.0 { -1.0 } else { 1.0 };
        let d = (r - a.abs()) * side;
        Some([n[0] * d, 0.0, n[2] * d])
    }
}

impl WallEdge {
    /// The hero's per-record wall contact (SPEC-0033 Behavior 51A item 2; SPEC-0018; G-001 and
    /// G-002, answered 2026-11-28): a record touches when the body is within r in front of its
    /// face (the back side is ignored, except that a type-6 record is two-sided: with the body
    /// behind it at the position and the previous position, its normal and both distances are
    /// mirrored and the test goes on as if in front; SPEC-0018 Character frame test, the
    /// two-sided mode; G-001's "type 6 flips it" is that mirror; user report 207: read as a
    /// reversed one-sided face, it let the hero walk through the tavern's bar counter from the
    /// room), the position or the
    /// previous position (`from`) lies within -r <= s <= L + r along it, and the feet lie
    /// strictly between (top - depth - 3.5) and (top - 0.3), top being the edge height at the
    /// tested point less 0.25, tried at the position, then at the previous position: so a record
    /// whose top is less than 0.55 above the feet at both is walked over, and the wall test never
    /// raises the hero. No near-vertical gate. The push puts the body r in front of the face. A
    /// body that crossed the face from the front during this step (`from` in front, `p` less
    /// than r behind) is put back in front (this build's guard against stepping through a wall
    /// in one tick).
    pub fn hero_push(&self, p: Vec3, r: f32, from: Vec3) -> Option<Vec3> {
        self.hero_touch(p, r, from, self.kind == 6, 0.0)
    }

    /// `hero_push` with the record's depth grown by `deep`, from both sides when `two_sided` (the ledge guard's copy:
    /// 10.0 deeper and two-sided).
    fn hero_touch(&self, p: Vec3, r: f32, from: Vec3, two_sided: bool, deep: f32) -> Option<Vec3> {
        let n = [self.face[0], self.face[1], self.face[2]];
        if self.length <= 0.0 || self.top[1] == 0.0 {
            return None;
        }
        let (mut a, b) = (plane(self.face, p), plane(self.face, from));
        let mut flip = 1.0;
        if a < 0.0 && b < 0.0 {
            if !two_sided {
                return None;
            }
            flip = -1.0;
            a = -a;
        }
        let along = |q: Vec3| (-r..=self.length + r).contains(&plane(self.run, q));
        if !(along(p) || along(from)) || a >= r || a <= -r {
            return None;
        }
        let band = |q: Vec3| {
            let t = self.edge_height(q);
            q[1] < t - 0.3 && q[1] > t - self.height - deep - crate::climb::HEIGHT
        };
        if !(band(p) || band(from)) {
            return None;
        }
        let d = flip * (r - a);
        Some([n[0] * d, 0.0, n[2] * d])
    }
}

impl WallEdge {
    /// SPEC-0018 Character frame test for a wall record (|n.y| at most 0.9): radius r, height
    /// band h, position P and previous position B. With both behind the face a one-sided call
    /// misses and a two-sided one mirrors the normal and both distances. A plane hit needs dP at
    /// most r with dB above r, dP at least r with dB below r, or |dP| at most r; the run position
    /// of P or of B within [-r, L + r]; and the feet strictly between top - depth - h and
    /// top - 0.3 (top: the edge height less 0.25) at P, else at B. Returns the (possibly
    /// mirrored) normal and the distance r - dP. Near-horizontal records are not taken (none
    /// on the disc takes that branch, SPEC-0040).
    pub fn character_test(&self, p: Vec3, b: Vec3, r: f32, h: f32, two_sided: bool) -> Option<(Vec3, f32)> {
        let mut n = [self.face[0], self.face[1], self.face[2]];
        if n[1].abs() > 0.9 || self.length <= 0.0 || self.top[1] == 0.0 {
            return None;
        }
        let (mut dp, mut db) = (plane(self.face, p), plane(self.face, b));
        if dp < 0.0 && db < 0.0 {
            if !two_sided {
                return None;
            }
            n = n.map(|c| -c);
            (dp, db) = (-dp, -db);
        }
        if !((dp <= r && db > r) || (dp >= r && db < r) || dp.abs() <= r) {
            return None;
        }
        let along = |q: Vec3| (-r..=self.length + r).contains(&plane(self.run, q));
        if !(along(p) || along(b)) {
            return None;
        }
        let window = |q: Vec3| {
            let t = self.edge_height(q);
            q[1] < t - 0.3 && q[1] > t - self.height - h
        };
        if !(window(p) || window(b)) {
            return None;
        }
        Some((n, r - dp))
    }

    /// The working copy of the petpet wall pass (SPEC-0018 Petpet frame-record wall pass): the
    /// top edge 10 units higher. This build keeps the bottom where it was (the depth grows by
    /// the same 10), so a wall's foot still meets the petpet and the pass's ground rules decide.
    pub fn raised(&self, by: f32) -> Self {
        Self { height: self.height + by * self.top[1], ..*self }
    }
}

/// SPEC-0018 Petpet frame-record wall pass, for one body of radius r and height h that moved from
/// `from` to `p` this tick with velocity `v`, facing `facing`: each record's raised copy (top +10)
/// is tested two-sided; a hit is pushed (the slide response, push 1, floor 1) when the ground
/// 2 units ahead is missing (`ground` gives None), differs from the ground at P by more than 0.5,
/// or, on near-level ground, when P.y + 0.25 is strictly below the unraised record's edge height
/// at P (its top: the edge height plus the 0.25 that `edge_height` takes off; this build's
/// reading). `ground(x, z, ceiling)` probes with an 8-unit ceiling above P. Reports whether a
/// response was applied (the touched flag).
pub fn pet_walls(p: &mut Vec3, v: &mut Vec3, from: Vec3, facing: Vec3, walls: &[WallEdge], r: f32, h: f32, ground: &dyn Fn(f32, f32, f32) -> Option<f32>) -> bool {
    let mut touched = false;
    for w in walls {
        let Some((n, depth)) = w.raised(10.0).character_test(*p, from, r, h, true) else { continue };
        let ceiling = p[1] + 8.0;
        let g0 = ground(p[0], p[2], ceiling);
        let g1 = ground(p[0] + 2.0 * facing[0], p[2] + 2.0 * facing[2], ceiling);
        let push = match (g0, g1) {
            (_, None) => true,
            (Some(a), Some(b)) if (a - b).abs() > 0.5 => true,
            (None, Some(_)) => true,
            _ => p[1] + 0.25 < w.edge_height(*p) + 0.25,
        };
        if !push {
            continue;
        }
        // The slide response: no change when neither the velocity plus the step nor the force
        // moves into the face and the depth is at most 0.05; else the position moves out by the
        // depth and the velocity loses its part into the face.
        let step = [p[0] - from[0], p[1] - from[1], p[2] - from[2]];
        let into = (0..3).map(|k| (v[k] + step[k]) * n[k]).sum::<f32>();
        if into >= 0.0 && depth <= 0.05 {
            continue;
        }
        for k in 0..3 {
            p[k] += n[k] * depth;
        }
        let vn = (0..3).map(|k| v[k] * n[k]).sum::<f32>();
        if vn < 0.0 {
            for k in 0..3 {
                v[k] -= vn * n[k];
            }
        }
        touched = true;
    }
    touched
}

/// This build's wall pass for a flying enemy with no navigation mesh (user report 445; not the original's: region
/// characters test no frame records there, and a flyer is held only by its flying mesh, SPEC-0056 Wall confinement of
/// region characters; a world with no flying mesh, such as the Arena District, holds its flyers nowhere, and a Minion
/// Magician that woke facing the town wall flew through it on its decloak clip and fought from the far side). Each
/// record is tested two-sided (SPEC-0018 Character frame test, `character_test`) for a body of radius r and height h
/// that moved from `from` to `p` with velocity `v`; a hit takes the slide response of `pet_walls` (out by the depth,
/// the velocity losing its part into the face) with no ground rules, as a flyer has no ground ahead to judge.
/// Reports whether any record pushed.
pub fn flyer_walls(p: &mut Vec3, v: &mut Vec3, from: Vec3, walls: &[WallEdge], r: f32, h: f32) -> bool {
    let mut touched = false;
    for w in walls {
        let Some((n, depth)) = w.character_test(*p, from, r, h, true) else { continue };
        let step = [p[0] - from[0], p[1] - from[1], p[2] - from[2]];
        let into = (0..3).map(|k| (v[k] + step[k]) * n[k]).sum::<f32>();
        if into >= 0.0 && depth <= 0.05 {
            continue;
        }
        for k in 0..3 {
            p[k] += n[k] * depth;
        }
        let vn = (0..3).map(|k| v[k] * n[k]).sum::<f32>();
        if vn < 0.0 {
            for k in 0..3 {
                v[k] -= vn * n[k];
            }
        }
        touched = true;
    }
    touched
}

/// The hero's wall contact over a list of records (`WallEdge::hero_push`), in order, with the
/// slide response's velocity clip (SPEC-0018 Slide response step 3): a velocity `v` into a
/// pushing face loses its component along the face normal. Reports whether any record pushed.
pub fn resolve_hero_walls(p: &mut Vec3, v: &mut Vec3, walls: &[WallEdge], r: f32, from: Vec3) -> bool {
    resolve_hero_walls_guarded(p, v, walls, r, from, None)
}

/// How much deeper the ledge guard's copy of a wall record is.
pub const GUARD_DEPTH: f32 = 10.0;

/// The drop the ledge guard holds a hero back from.
pub const GUARD_DROP: f32 = 2.0;

/// `resolve_hero_walls` with the hero ledge guard (SPEC-0018 Hero frame-record contact and ledge guard; SPEC-0040
/// Behavior 19): while it is on (`drop`, telling whether the ground before the hero at a place is more than 2.0 lower),
/// a record he does not touch is tested again 10.0 deeper and from both sides, and holds him where the ground drops.
pub fn resolve_hero_walls_guarded(p: &mut Vec3, v: &mut Vec3, walls: &[WallEdge], r: f32, from: Vec3, drop: Option<&dyn Fn(Vec3) -> bool>) -> bool {
    let mut hit = false;
    for w in walls {
        let touch = w.hero_push(*p, r, from).or_else(|| drop.and_then(|d| w.hero_touch(*p, r, from, true, GUARD_DEPTH).filter(|_| d(*p))));
        if let Some(d) = touch {
            p[0] += d[0];
            p[2] += d[2];
            let len = d[0].hypot(d[2]);
            if len > 1e-6 {
                let n = [d[0] / len, 0.0, d[2] / len];
                let vn = n[0] * v[0] + n[2] * v[2];
                if vn < 0.0 {
                    v[0] -= vn * n[0];
                    v[2] -= vn * n[2];
                }
            }
            hit = true;
        }
    }
    hit
}

/// Push a point out of each wall it touches, in order. Reports whether any wall pushed.
pub fn resolve_walls(p: &mut Vec3, walls: &[WallEdge], r: f32) -> bool {
    let mut hit = false;
    for w in walls {
        if let Some(d) = w.push(*p, r) {
            p[0] += d[0];
            p[2] += d[2];
            hit = true;
        }
    }
    hit
}

/// SPEC-0036 Hero collision-kind contact tests, the landing break's gate and its cylinder test: a
/// falling hero in a jump state (7 to 11, 43 to 46) whose box (radius r, height h, standing on p)
/// overlaps the cylinder, with the top less than 1.5 above his position. Rectangles use the same
/// gate through `landing_gate` with their own shape test.
pub fn landing_gate(state: u8, vy: f32, top: f32, y: f32) -> bool {
    matches!(state, 7..=11 | 43..=46) && vy < 0.0 && top - 1.5 < y
}

/// The cylinder's overlap for `landing_gate` (base, unit axis, radius, length).
pub fn landing_cylinder(p: [f32; 3], r: f32, h: f32, base: [f32; 3], axis: [f32; 3], radius: f32, length: f32) -> bool {
    let top = base[1] + axis[1] * length;
    let (low, high) = (base[1].min(top), base[1].max(top));
    (p[0] - base[0]).hypot(p[2] - base[2]) <= r + radius && p[1] <= high && p[1] + h >= low
}

/// The hero's object-panel wall test of a type-10 record (SPEC-0018 Hero object walls and the
/// Hero object-panel test, wall branch): the face plane `normal`, the run plane `u` with extent
/// `lu`, the top plane `v` with extent D' (`lv`, less 1.1 for a type of 0 or more). S is the
/// signed distance of the position `p` and t that of the earlier point `b`; with both behind the
/// face the test refuses (one-sided). It touches when the crossing gate holds ((S <= r and r < t),
/// (r <= S and t < r) or |S| <= r), p or b lies in [-r, L + r] along u and p or b in
/// [-r, D' - 0.01] along v. Returns the depth r - S. A record with |n.y| above 0.9 (a top face or
/// a ceiling) gives None: the floor branch is not built.
pub fn panel_wall_depth(normal: [f32; 4], u: [f32; 4], v: [f32; 4], lu: f32, lv: f32, kind: i8, p: Vec3, b: Vec3, r: f32) -> Option<f32> {
    if normal[1].abs() > 0.9 {
        return None;
    }
    let (s, t) = (plane(normal, p), plane(normal, b));
    if s < 0.0 && t < 0.0 {
        return None;
    }
    if !((s <= r && r < t) || (r <= s && t < r) || s.abs() <= r) {
        return None;
    }
    let d = if kind >= 0 { lv - 1.1 } else { lv };
    let run = |q: Vec3| (-r..=lu + r).contains(&plane(u, q));
    let up = |q: Vec3| (-r..=d - 0.01).contains(&plane(v, q));
    ((run(p) || run(b)) && (up(p) || up(b))).then_some(r - s)
}

/// The panel test's deeper copy, for a hero attacking or guarding (SPEC-0018 Hero object walls): the record 10.0 deeper
/// and from both sides, with no look for a drop. Returns the push along the normal (negative from behind).
pub fn panel_guard_depth(normal: [f32; 4], u: [f32; 4], v: [f32; 4], lu: f32, lv: f32, kind: i8, p: Vec3, b: Vec3, r: f32) -> Option<f32> {
    let behind = plane(normal, p) < 0.0 && plane(normal, b) < 0.0;
    let n = if behind { normal.map(|c| -c) } else { normal };
    panel_wall_depth(n, u, v, lu, lv + GUARD_DEPTH, kind, p, b, r).map(|d| if behind { -d } else { d })
}

/// A flat rectangle (kinds 4 and 7 with a third extent of zero or less) as a ceiling over a character of height `h`
/// (SPEC-0018 Zero-radius contact of a character, "A ceiling"): a down-facing plane less than `h` above the feet, with the
/// position `p` or the tick's start `q` inside the outline grown by `r`.
pub fn flat_ceiling(origin: Vec3, axes: [Vec3; 3], extents: [f32; 3], p: Vec3, q: Vec3, r: f32, h: f32) -> bool {
    let n = axes[2];
    if n[1] >= -0.9 {
        return false;
    }
    let rel = |x: Vec3| [x[0] - origin[0], x[1] - origin[1], x[2] - origin[2]];
    let s = dot(rel(p), n);
    let inside = |axis: Vec3, e: f32| [p, q].iter().any(|&x| (-r..=e + r).contains(&dot(rel(x), axis)));
    (0.0..h).contains(&s) && inside(axes[1], extents[1]) && inside(axes[0], extents[0])
}

/// A flat rectangle (kinds 4 and 7 with a third extent of zero or less) as a wall for a moving
/// character (SPEC-0018 Zero-radius contact of a character; One-face test of a moving body, wall
/// branch, with the refuse flag set): the face plane runs through `origin` with normal `axes[2]`;
/// the first in-plane axis is `axes[1]` with extent `extents[1]`, the second `axes[0]` with
/// `extents[0]`. S is the signed distance of the position `p` from the face and t that of the
/// earlier point `q`. With both behind the face and n.y below 0.9 the test refuses (the wall is
/// one-sided); otherwise it touches when the crossing gate holds ((S <= r and r < t), (r <= S and
/// t < r) or |S| <= r), p or q lies in [-r, E1 + r] on the first axis and p or q in
/// [-r, E2 - 0.01] on the second. Returns the depth r - S. A face with |n.y| above 0.9 (a floor or
/// a ceiling) gives None here: those branches are not built.
pub fn flat_wall_depth(origin: Vec3, axes: [Vec3; 3], extents: [f32; 3], p: Vec3, q: Vec3, r: f32) -> Option<f32> {
    let n = axes[2];
    if n[1].abs() > 0.9 {
        return None;
    }
    let rel = |x: Vec3| [x[0] - origin[0], x[1] - origin[1], x[2] - origin[2]];
    let (s, t) = (dot(rel(p), n), dot(rel(q), n));
    if s < 0.0 && t < 0.0 && n[1] < 0.9 {
        return None;
    }
    if !((s <= r && r < t) || (r <= s && t < r) || s.abs() <= r) {
        return None;
    }
    let within = |axis: Vec3, hi: f32| [p, q].iter().any(|&x| (-r..=hi).contains(&dot(rel(x), axis)));
    (within(axes[1], extents[1] + r) && within(axes[0], extents[0] - 0.01)).then_some(r - s)
}

#[cfg(test)]
mod landing_tests {
    use super::*;

    /// SPEC-0048 Standing on a block, the same rule for the box push (SPEC-0018): the 1056 cube
    /// (extent 5.452, strict top bound 5.352). Feet at 5.30 are pushed to 5.352 with the floor
    /// flag; at 5.352 the first test misses and the retry at 5.352 - 176 / 5.5 / 900 = 5.3164 hits
    /// the top with no push.
    #[test]
    fn the_box_retry_holds_a_hero_on_the_bound() {
        let cube = BoxShape { origin: [0.0; 3], axes: [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], extents: [5.452; 3] };
        let lead = [0.0, -176.0 / 5.5 / 900.0, 0.0];
        let mut p = [2.7, 5.30, 2.7];
        assert_eq!(resolve_floor_retry(&mut p, &[cube], HERO_RADIUS, lead), (true, true));
        assert!((p[1] - 5.352).abs() < 1e-4, "{p:?}");
        assert_eq!(resolve_floor(&mut p.clone(), &[cube], HERO_RADIUS), (false, false));
        assert_eq!(resolve_floor_retry(&mut p, &[cube], HERO_RADIUS, lead), (true, true));
        assert!((p[1] - 5.352).abs() < 1e-4, "no push by the retry: {p:?}");
    }

    #[test]
    fn tilted_pole_pushes_the_hero_out() {
        // A leg leaning 33 degrees (report 203's zipline post): base at the origin, axis
        // (0.549, 0.836, 0), length 5, radius 1. A hero whose body meets it is moved away along
        // -x until clear and the normal points toward the leg.
        let axis = [0.548_757, 0.835_652, 0.0];
        let p = [0.3, 1.0, 0.0];
        let (d, n) = tilted_cylinder_push(p, 1.175, 3.5, [0.0; 3], axis, 5.0, 1.0).expect("contact");
        assert!(d[0] < -0.5 && d[1] == 0.0 && n[0] > 0.99);
        let q = [p[0] + d[0], p[1], p[2]];
        assert!(tilted_cylinder_push(q, 1.175, 3.5, [0.0; 3], axis, 5.0, 1.0).is_none());
        // Far from it: nothing.
        assert!(tilted_cylinder_push([-6.0, 1.0, 0.0], 1.175, 3.5, [0.0; 3], axis, 5.0, 1.0).is_none());
        // Above its top end (top at y 4.18): nothing.
        assert!(tilted_cylinder_push([2.7, 4.5, 0.0], 1.175, 3.5, [0.0; 3], axis, 5.0, 1.0).is_none());
    }

    #[test]
    fn landing_break_vectors() {
        // SPEC-0036's vectors: R 1, H 3, cylinder base at the origin, up, radius 1.2, length 2.4.
        let shape = |y: f32| landing_cylinder([0.0, y, 0.0], 1.0, 3.0, [0.0; 3], [0.0, 1.0, 0.0], 1.2, 2.4);
        assert!(shape(2.0) && landing_gate(8, -2.0, 2.4, 2.0));
        // Position y 0.9: the boxes overlap but 0.9 is not below 0.9.
        assert!(shape(0.9) && !landing_gate(8, -2.0, 2.4, 0.9));
        // Velocity 0 or above, or state 13 or 2: no hit.
        assert!(!landing_gate(8, 0.0, 2.4, 2.0) && !landing_gate(13, -2.0, 2.4, 2.0) && !landing_gate(2, -2.0, 2.4, 2.0));
        // Beside it: no overlap.
        assert!(!landing_cylinder([3.0, 2.0, 0.0], 1.0, 3.0, [0.0; 3], [0.0, 1.0, 0.0], 1.2, 2.4));
        // SPEC-0033's top gate: top 12, y 10.6 passes and y 10.5 does not.
        assert!(landing_gate(9, -1.0, 12.0, 10.6) && !landing_gate(9, -1.0, 12.0, 10.5));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn characters_push_apart() {
        use super::{Body, push_apart};
        // Two Bandits (radius 2.0) set 3.0 apart are 4.0 apart after the first one's turn, and the second stays.
        let body = |x: f32, y: f32, moves: bool| Body { at: [x, y, 0.0], radius: 2.0, height: 5.0, moves };
        let mut two = [body(0.0, 0.0, true), body(3.0, 0.0, true)];
        assert_eq!(push_apart(&mut two), [true, true]);
        assert_eq!((two[0].at, two[1].at), ([-1.0, 0.0, 0.0], [3.0, 0.0, 0.0]));
        // One that is not moved still pushes and is touched.
        let mut stands = [body(0.0, 0.0, false), body(3.0, 0.0, true), body(60.0, 0.0, true)];
        assert_eq!(push_apart(&mut stands), [true, true, false]);
        assert_eq!((stands[0].at[0], stands[1].at[0]), (0.0, 4.0));
        // On one axis, or one above the other: no push.
        let mut same = [body(1.0, 0.0, true), body(1.0, 0.0, true), body(2.0, 9.0, true)];
        assert_eq!(push_apart(&mut same), [false; 3]);
    }

    #[test]
    fn flat_wall_vectors() {
        // SPEC-0018 wall test vector: N = (0, 0, 1), the plane at z = 10, A extent 20 from x = 0,
        // V extent 5 from y = 0, r = 1.175; P = (5, 0.5, 10.9), Q = (5, 0.5, 11.2): S = 0.9,
        // t = 1.2, a hit with depth 0.275. From behind (P z 9.5, Q z 9.2): no hit.
        let wall = |p: [f32; 3], q: [f32; 3]| super::flat_wall_depth([0.0, 0.0, 10.0], [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [5.0, 20.0, 0.0], p, q, 1.175);
        let d = wall([5.0, 0.5, 10.9], [5.0, 0.5, 11.2]).expect("hit");
        assert!((d - 0.275).abs() < 1e-5);
        assert_eq!(wall([5.0, 0.5, 9.5], [5.0, 0.5, 9.2]), None);
        // A step through the face from in front (t 1.5, S -0.5): a hit that puts the body r in front.
        assert!((wall([5.0, 0.5, 9.5], [5.0, 0.5, 11.5]).expect("crossing") - 1.675).abs() < 1e-5);
        // Beyond the end (x 22) or above the top (y 5.0, past E2 - 0.01): no hit.
        assert_eq!(wall([22.0, 0.5, 10.9], [22.0, 0.5, 11.2]), None);
        assert_eq!(wall([5.0, 5.0, 10.9], [5.0, 5.0, 11.2]), None);
    }

    #[test]
    fn mouth_sphere_push() {
        // R-0272: a 4.0 sphere at (0, 2, 0); hero feet at (3, 0, 0) moving toward it: pushed
        // out to 5.175 along +x, the inward velocity removed.
        let (mut p, mut v) = ([3.0, 0.0, 0.0], [-1.0, 0.0, 0.5]);
        assert!(super::sphere_push(&mut p, &mut v, [0.0, 2.0, 0.0], 4.0, 1.175, 3.5));
        assert!((p[0] - 5.175).abs() < 1e-5 && p[2] == 0.0);
        assert_eq!(v, [0.0, 0.0, 0.5]);
        // Above the head: no hit here.
        let mut q = [3.0, -4.0, 0.0];
        assert!(!super::sphere_push(&mut q, &mut v, [0.0, 2.0, 0.0], 4.0, 1.175, 3.5));
        // At 5.175 exactly: no hit (strict).
        let mut r = [5.175, 0.0, 0.0];
        assert!(!super::sphere_push(&mut r, &mut v, [0.0, 2.0, 0.0], 4.0, 1.175, 3.5));
    }


    #[test]
    fn sphere_contact() {
        // Bit 0 alone pushes.
        assert!(sphere_pushes(1) && sphere_pushes(3) && sphere_pushes(5));
        assert!(!sphere_pushes(2) && !sphere_pushes(8) && !sphere_pushes(16) && !sphere_pushes(0));
        // A sphere of radius 2 at (0, 2, 0): a body standing at x 1.0 is pushed out to
        // 2 + 1.175 horizontally; one at x 4.0 stays.
        let mut p = [1.0, 0.0, 0.0];
        assert!(resolve_spheres(&mut p, &[([0.0, 2.0, 0.0], 2.0)]));
        assert!((p[0] - 3.175).abs() < 1e-5 && p[1] == 0.0, "{p:?}");
        let mut q = [4.0, 0.0, 0.0];
        assert!(!resolve_spheres(&mut q, &[([0.0, 2.0, 0.0], 2.0)]));
        // A sphere above the head (centre 3.5 + 1.5 up, radius 2): the body is pushed down.
        let mut h = [0.0, 0.0, 0.0];
        assert!(resolve_spheres(&mut h, &[([0.0, 5.0, 0.0], 2.0)]));
        assert!((h[1] + 0.5).abs() < 1e-5, "{h:?}");
    }

    use super::*;

    /// SPEC-0028's synthetic box: reference (10, 0, -5), extents V 6, A 4, B 2, axes Y, X, Z.
    fn sample() -> BoxShape {
        BoxShape {
            origin: [10.0, 0.0, -5.0],
            axes: [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            extents: [6.0, 4.0, 2.0],
        }
    }

    #[test]
    fn outside_the_grown_box_is_no_hit() {
        let b = sample();
        assert_eq!(push([5.0, 1.0, -4.0], &b, 1.25), None);
        // At v = eV - 0.1 or above there is no hit (strict upper bound, no growth).
        assert_eq!(push([12.0, 5.9, -4.0], &b, 1.25), None);
    }

    #[test]
    fn chest_cylinder_vectors() {
        // SPEC-0018 Breakable cylinders against characters, pack 951's breakable 28 as numbers.
        let (base, len, r) = ([-14.9674, 11.9709, -24.7527], 2.0594, 2.5929);
        let push = |x, y, z| upright_cylinder_push([x, y, z], 1.0, 3.5, base, len, r);
        let (d, n) = push(-14.967, 11.971, -21.5).unwrap();
        assert!((-21.5 + d[2] - -21.1598).abs() < 1e-3 && (n[2] - -1.0).abs() < 1e-3, "{d:?} {n:?}");
        let (d, _) = push(-13.0, 11.971, -22.5).unwrap();
        assert!((-13.0 + d[0] - -12.604).abs() < 1e-3 && (-22.5 + d[2] - -22.0465).abs() < 1e-3, "{d:?}");
        assert!(push(-14.967, 11.971, -20.7).is_none(), "L = 4.0527");
        let (d, _) = push(-12.967, 14.0, -24.753).unwrap();
        assert!((-12.967 + d[0] - -11.3744).abs() < 1e-3, "{d:?}");
        let (d, n) = push(-14.4674, 13.9, -24.7527).unwrap();
        assert!((d[1] - -0.1303).abs() < 1e-3 && n[1] == -1.0, "the end cap: {d:?}");
        // The feet range ends at b - 3.5 and b + H.
        assert!(push(-13.0, 8.46, -24.7).is_none() && push(-13.0, 14.04, -24.7).is_none());
        assert!(push(-13.0, 8.48, -24.7).is_some() && push(-13.0, 14.02, -24.7).is_some());
    }

    #[test]
    fn low_a_side_pushes_to_minus_r() {
        let b = sample();
        // a = -0.5, b = 1, v = 1: nearest is the low A side (depth -0.5); push = depth + r.
        let (face, n, dist) = push([9.5, 1.0, -4.0], &b, 1.25).unwrap();
        assert_eq!((face, n), (6, [-1.0, 0.0, 0.0]));
        let mut p = [9.5, 1.0, -4.0];
        resolve(&mut p, &[b], 1.25);
        assert!((p[0] - (10.0 - 1.25)).abs() < 1e-6, "a becomes -r: {p:?} {dist}");
    }

    #[test]
    fn a_step_just_under_the_top_is_pushed_out_sideways() {
        // SPEC-0018 top gate (R-0242): outside the low-B side by 0.9 r, 0.12 under the top, the
        // side face wins and the hero is never lifted.
        let b = sample();
        let r = 1.0;
        let d = b.extents[0] - TOP_MARGIN - 0.12;
        let p: Vec3 = std::array::from_fn(|k| b.origin[k] + d * b.axes[0][k] + 1.0 * b.axes[1][k] - 0.9 * r * b.axes[2][k]);
        let mut q = p;
        resolve(&mut q, &[b], r);
        assert!(dot([q[0] - p[0], q[1] - p[1], q[2] - p[2]], b.axes[0]).abs() < 1e-4, "the push is sideways");
    }

    #[test]
    fn pack_1056_stairs_box() {
        // SPEC-0018 Pack 1056 stairs: the ramp at the grown box's high-B edge is 0.002 above the
        // gate top, so feet on it are outside; a hero on the floor under it goes out along +z.
        let b = BoxShape { origin: [-8.3258, 22.0595, 363.2634], axes: [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], extents: [5.3261, 10.8802, 3.9309] };
        assert_eq!(push([0.0, 27.2877, 368.36], &b, HERO_RADIUS), None);
        let mut p = [-4.0, 22.82, 368.0];
        resolve(&mut p, &[b], HERO_RADIUS);
        assert!((p[2] - 368.3693).abs() < 1e-3 && p[0] == -4.0 && p[1] == 22.82, "{p:?}");
    }

    #[test]
    fn pole_slide_rests_and_clips_away_motion() {
        // SPEC-0018 test vector, pack 696 record 25: R 2.028501, contact 3.203501.
        let (base, h, r) = ([-526.6364, 42.1532, 623.0201], 25.166477, 2.028501);
        let hit = |p: Vec3| upright_cylinder_push(p, HERO_RADIUS, 3.5, base, h, r);
        let mut p = [-529.0, 42.6, 623.0201];
        let mut v = [0.0; 3];
        let h = hit(p).unwrap();
        cylinder_slide(&mut p, &mut v, h);
        assert!((p[0] + 529.8399).abs() < 1e-3, "{p:?}");
        let mut p = [-529.0, 42.6, 621.0];
        let h = hit(p).unwrap();
        cylinder_slide(&mut p, &mut v, h);
        assert!((p[0] + 529.0717).abs() < 1e-3 && (p[2] - 620.9387).abs() < 1e-3, "{p:?}");
        // 0.0399 inside at rest: no change.
        let mut p = [-529.8, 42.6, 623.0201];
        let h = hit(p).unwrap();
        cylinder_slide(&mut p, &mut v, h);
        assert_eq!(p, [-529.8, 42.6, 623.0201]);
        assert!(hit([-529.9, 42.6, 623.0201]).is_none() && hit([-529.0, 67.5, 623.0201]).is_none() && hit([-529.0, 38.6, 623.0201]).is_none());
        // Moving away from the pole while inside: pushed and the away motion clipped.
        let mut p = [-529.0, 42.6, 623.0201];
        let mut v = [-1.0, 0.0, 0.5];
        let h = hit(p).unwrap();
        cylinder_slide(&mut p, &mut v, h);
        assert!(v[0].abs() < 1e-6 && v[2] == 0.5, "{v:?}");
    }

    #[test]
    fn shallow_top_lifts_onto_the_box() {
        let b = sample();
        // v = 5.8: top depth 0.1 < 0.25 and sides deep inside: top face, push 0.1 up.
        let (face, n, dist) = push([12.0, 5.8, -4.0], &b, 1.25).unwrap();
        assert_eq!((face, n), (1, [0.0, 1.0, 0.0]));
        assert!((dist - 0.1).abs() < 1e-5);
    }

    #[test]
    fn negative_extent_narrows_the_interval() {
        // SPEC-0028: extent -2 with radius 1.25 admits coordinate -1; with radius 1.0, none.
        let mut b = sample();
        b.extents = [6.0, -2.0, 2.0];
        assert!(push([9.0, 1.0, -4.0], &b, 1.25).is_some());
        assert!(push([9.0, 1.0, -4.0], &b, 1.0).is_none());
    }

    /// A wall at x = 0 facing +x, running along z from z = 0 for 10, top plane y with H = 5.
    fn wall() -> WallEdge {
        WallEdge { face: [1.0, 0.0, 0.0, 0.0], run: [0.0, 0.0, 1.0, 0.0], top: [0.0, 1.0, 0.0, 0.0], length: 10.0, height: 5.0, kind: 0 }
    }

    #[test]
    fn hero_wall_contact_is_one_sided() {
        // In front within r: out to r. Behind the face (a parallel record the hero stands
        // behind): no push, unless the step crossed the face from the front. Type 6 both sides.
        let w = wall();
        let r = 1.175;
        let p = w.hero_push([0.5, 0.0, 5.0], r, [0.5, 0.0, 5.0]).unwrap();
        assert!((p[0] - 0.675).abs() < 1e-6);
        assert_eq!(w.hero_push([-0.5, 0.0, 5.0], r, [-0.5, 0.0, 5.0]), None);
        let back = w.hero_push([-0.5, 0.0, 5.0], r, [0.3, 0.0, 5.0]).unwrap();
        assert!((back[0] - 1.675).abs() < 1e-6, "crossed this step: back in front");
        let six = WallEdge { kind: 6, ..w }.hero_push([-0.5, 0.0, 5.0], r, [-0.5, 0.0, 5.0]).unwrap();
        assert!((six[0] + 0.675).abs() < 1e-6);
        // Type 6 blocks from its stored front side too (report 207, the bar counter).
        let front = WallEdge { kind: 6, ..w }.hero_push([0.5, 0.0, 5.0], r, [0.5, 0.0, 5.0]).unwrap();
        assert!((front[0] - 0.675).abs() < 1e-6);
        // Lateral reach −r to L + r; the top must be 0.55 above the feet; the feet less than H
        // below the bottom.
        assert!(w.hero_push([0.5, 0.0, 11.0], r, [0.5, 0.0, 11.0]).is_some());
        assert!(w.hero_push([0.5, 0.0, 11.2], r, [0.5, 0.0, 11.2]).is_none());
        assert!(w.hero_push([0.5, 4.2, 5.0], r, [0.5, 4.2, 5.0]).is_some());
        assert!(w.hero_push([0.5, 4.5, 5.0], r, [0.5, 4.5, 5.0]).is_none());
        assert!(w.hero_push([0.5, -3.0, 5.0], r, [0.5, -3.0, 5.0]).is_some());
        assert!(w.hero_push([0.5, -9.0, 5.0], r, [0.5, -9.0, 5.0]).is_none());
        // The velocity into the face is clipped; along it is kept.
        let (mut p, mut v) = ([0.5, 0.0, 5.0], [-3.0, 1.0, 2.0]);
        let from = p;
        assert!(resolve_hero_walls(&mut p, &mut v, &[w], r, from));
        assert_eq!(v, [0.0, 1.0, 2.0]);
    }

    #[test]
    fn wall_push_is_two_sided_to_the_radius() {
        // SPEC-0018 Petpet vector: radius 1.0, x = 0.6 moves to 1.0; x = -0.6 moves to -1.0.
        let mut p = [0.6, 0.0, 5.0];
        assert!(resolve_walls(&mut p, &[wall()], 1.0));
        assert!((p[0] - 1.0).abs() < 1e-6);
        let mut p = [-0.6, 0.0, 5.0];
        resolve_walls(&mut p, &[wall()], 1.0);
        assert!((p[0] + 1.0).abs() < 1e-6);
    }

    #[test]
    fn wall_gates() {
        let w = wall();
        assert_eq!(w.push([1.2, 0.0, 5.0], 1.175), None, "beyond the radius");
        assert_eq!(w.push([0.5, 0.0, 10.5], 1.175), None, "past the run end");
        assert_eq!(w.push([0.5, 4.6, 5.0], 1.175), None, "top 4.75 is within 0.25 of the feet");
        assert_eq!(w.push([0.5, -3.6, 5.0], 1.175), None, "feet 3.5 or more below the bottom");
        assert!(w.push([0.5, -3.4, 5.0], 1.175).is_some());
        let mut flat = w;
        flat.face = [0.0, 1.0, 0.0, 0.0];
        assert_eq!(flat.push([0.0, 0.5, 5.0], 1.175), None, "near-horizontal face");
        assert!((w.edge_height([0.0, 0.0, 0.0]) - 4.75).abs() < 1e-6);
    }

    #[test]
    fn box_top_sets_floor() {
        let b = BoxShape { origin: [0.0, 0.0, 0.0], axes: [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], extents: [2.0, 4.0, 4.0] };
        // Feet 0.05 under the top bound (2.0 - 0.1): the top gate pushes up, floor flag set.
        let mut p = [2.0, 1.85, 2.0];
        assert_eq!(resolve_floor(&mut p, &[b], HERO_RADIUS), (true, true));
        assert!((p[1] - 1.9).abs() < 1e-5);
        // A side push sets no floor flag.
        let mut q = [-0.5, 1.0, 2.0];
        assert_eq!(resolve_floor(&mut q, &[b], HERO_RADIUS), (true, false));
    }

    #[test]
    fn panel_walls_hold_from_the_front_only() {
        // A climb panel facing -x at x = 10, 7.2 wide along z from 0, 22.5 tall from y = 0
        // (SPEC-0018 Hero object walls): a hero 0.5 in front is pushed to r; one beside its run
        // (z 9) or 2 under its bottom is not; from behind it refuses.
        let (n, u, v) = ([-1.0, 0.0, 0.0, 10.0], [0.0, 0.0, 1.0, 0.0], [0.0, 1.0, 0.0, 0.0]);
        let r = HERO_RADIUS;
        let at = |p: Vec3, b: Vec3| panel_wall_depth(n, u, v, 7.2, 22.5, -2, p, b, r);
        let d = at([9.5, 0.0, 6.35], [9.4, 0.0, 6.35]).unwrap();
        assert!((d - (r - 0.5)).abs() < 1e-5);
        assert_eq!(at([9.5, 0.0, 9.0], [9.4, 0.0, 9.0]), None);
        assert_eq!(at([9.5, -2.0, 3.0], [9.4, -2.0, 3.0]), None);
        assert_eq!(at([10.5, 0.0, 3.0], [10.4, 0.0, 3.0]), None);
        // Stepped through in one tick (S -0.3 behind, t 0.2 in front): touched, put back in front.
        assert!((at([10.3, 0.0, 3.0], [9.8, 0.0, 3.0]).unwrap() - (r + 0.3)).abs() < 1e-5);
        // A top face (normal up) is not a wall here.
        assert_eq!(panel_wall_depth([0.0, 1.0, 0.0, 0.0], u, [1.0, 0.0, 0.0, 0.0], 7.2, 3.0, -2, [1.0, 0.5, 1.0], [1.0, 0.5, 1.0], r), None);
    }

    #[test]
    fn character_frame_test_vector() {
        // SPEC-0018 Character frame test vector (pack 1353): two-sided hit at distance 0.021,
        // one-sided miss; out of reach; feet at -0.54 above the window.
        let w = WallEdge { face: [-0.70412, 0.0, -0.71008, 98.26883], run: [-0.71008, 0.0, 0.70412, 325.16263], top: [0.0, 1.0, 0.0, 120.0], length: 16.138, height: 120.0, kind: 3 };
        let p = [294.038, -0.690, -151.554];
        let (n, d) = w.character_test(p, p, 1.175, 7.0, true).unwrap();
        assert!((d - 0.021).abs() < 0.002 && (n[0] - 0.70412).abs() < 1e-5, "{d} {n:?}");
        assert_eq!(w.character_test(p, p, 1.175, 7.0, false), None);
        let q = [295.050, -0.690, -152.050];
        assert_eq!(w.character_test(q, q, 1.175, 7.0, true), None);
        let high = [294.038, -0.54, -151.554];
        assert_eq!(w.character_test(high, high, 1.175, 7.0, true), None);
    }

    #[test]
    fn petpet_walls_stop_at_walls_and_drops_but_not_at_curbs() {
        // A wall 5 high at x = 0 (bottom y 0) on level ground: the petpet walking into it
        // from +x is pushed back out to r and touched.
        let flat = |_x: f32, _z: f32, _c: f32| Some(0.0f32);
        let (r, h) = (1.175, 3.5);
        let mut p = [1.0, 0.0, 5.0];
        let mut v = [-3.0, 0.0, 0.0];
        assert!(pet_walls(&mut p, &mut v, [1.3, 0.0, 5.0], [-1.0, 0.0, 0.0], &[wall()], r, h, &flat));
        assert!((p[0] - r).abs() < 1e-5 && v[0] == 0.0, "{p:?} {v:?}");
        // From behind too (two-sided).
        let mut p = [-1.0, 0.0, 5.0];
        let mut v = [3.0, 0.0, 0.0];
        assert!(pet_walls(&mut p, &mut v, [-1.3, 0.0, 5.0], [1.0, 0.0, 0.0], &[wall()], r, h, &flat));
        assert!((p[0] + r).abs() < 1e-5);
        // A curb 0.2 high on level ground: the raised copy meets it, but the feet are not
        // 0.25 below its top, so no push and no touch.
        let curb = WallEdge { height: 0.2, ..wall() };
        let mut p = [1.0, 0.0, 5.0];
        let mut v = [-3.0, 0.0, 0.0];
        assert!(!pet_walls(&mut p, &mut v, [1.3, 0.0, 5.0], [-1.0, 0.0, 0.0], &[curb], r, h, &flat));
        assert_eq!(p, [1.0, 0.0, 5.0]);
        // The same curb at a drop (no ground 2 ahead): pushed.
        let drop = |x: f32, _z: f32, _c: f32| (x > 0.0).then_some(0.0f32);
        assert!(pet_walls(&mut p, &mut v, [1.3, 0.0, 5.0], [-1.0, 0.0, 0.0], &[curb], r, h, &drop));
    }

    #[test]
    fn a_flyer_with_no_mesh_stops_at_a_wall() {
        // User report 445: the wall 5 high at x = 0 (feet at 1, inside its band). A flyer of radius 1.2 gliding at it
        // from +x stops 1.2 in front of the face, its velocity into the face gone.
        let w = wall();
        let (r, h) = (1.2, 3.0);
        let mut p = [0.9, 1.0, 5.0];
        let mut v = [-2.0, 0.0, 1.0];
        assert!(flyer_walls(&mut p, &mut v, [1.25, 1.0, 5.0], &[w], r, h));
        assert!((p[0] - r).abs() < 1e-5 && v == [0.0, 0.0, 1.0], "{p:?} {v:?}");
        // A step of 3 that would carry it through the face in one tick: back in front.
        let mut p = [-1.5, 1.0, 5.0];
        let mut v = [0.0; 3];
        assert!(flyer_walls(&mut p, &mut v, [1.5, 1.0, 5.0], &[w], r, h));
        assert!(p[0] > 0.0, "{p:?}");
        // Far from the face, or past its end: untouched.
        let mut p = [3.0, 1.0, 5.0];
        assert!(!flyer_walls(&mut p, &mut v, [3.2, 1.0, 5.0], &[w], r, h));
        let mut p = [0.5, 1.0, 12.0];
        assert!(!flyer_walls(&mut p, &mut v, [0.6, 1.0, 12.0], &[w], r, h));
        assert_eq!(p, [0.5, 1.0, 12.0]);
    }
}
