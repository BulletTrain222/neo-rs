//! A user's world's sculpted ground (docs/EDITOR-ROADMAP.md part 32; this build's own editor tool, not the game's):
//! heights on a square grid over the flat world's floor, raised, lowered, smoothed, flattened and roughened with
//! brushes in the level editor, and walked by the hero as the hills are.
//!
//! The heights are kept in blocks of `BLOCK` units each way (in the land file to a hundredth of a unit). A block with no height other
//! than 0 isn't kept, so untouched ground costs nothing; a block is shared between copies until one of them changes
//! it, so the editor's undo steps cost only the blocks a stroke changed. Between the grid's points the ground is the
//! two triangles of each square (split from its low corner to its high one), as the ground's mesh draws it.
//!
//! The level file says the world has terrain and its spacing (`terrain CELL`); the heights are in a file beside it
//! (`PACK.land`, `Terrain::to_bytes`).

use std::collections::BTreeMap;
use std::sync::Arc;

/// How many units a block of heights covers each way.
pub const BLOCK: f32 = 40.0;
/// The spacings a terrain's points may have.
pub const CELLS: [f32; 4] = [1.0, 2.0, 4.0, 8.0];
/// The floor's half width: a user's world's floor reaches this far each way from the middle, and so does its terrain.
pub const HALF: f32 = 600.0;
/// How high or low the terrain may go.
pub const HIGHEST: f32 = 200.0;
/// The brushes, as the editor and the level scripts name them.
pub const BRUSHES: [&str; 5] = ["raise", "lower", "smooth", "flatten", "noise"];
/// The first line of a land file.
pub const LAND_HEADER: &[u8] = b"neo-rs land 1\n";

/// What a brush does to the ground under it (more at its middle, falling off smoothly to nothing at its edge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brush {
    /// Up, by the strength (units a second at the middle).
    Raise,
    /// Down, the same way.
    Lower,
    /// Each point toward the mean of its four neighbours.
    Smooth,
    /// Toward a height (the ground's where the stroke began).
    Flatten,
    /// Up and down by a rolling noise (bumps about 6 units apart).
    Noise,
}

impl Brush {
    pub const ALL: [Brush; 5] = [Brush::Raise, Brush::Lower, Brush::Smooth, Brush::Flatten, Brush::Noise];

    pub fn name(self) -> &'static str {
        BRUSHES[self as usize]
    }

    pub fn from_name(w: &str) -> Option<Brush> {
        BRUSHES.iter().position(|b| *b == w).map(|i| Brush::ALL[i])
    }
}

/// A user's world's sculpted ground: its points' spacing and its blocks of heights (only those with a height other
/// than 0), each `per()` by `per()` points, row by row along x.
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    pub cell: f32,
    blocks: BTreeMap<(i32, i32), Arc<Vec<f32>>>,
}

impl Terrain {
    /// Flat ground with points `cell` apart (one of `CELLS`; another is taken as the nearest).
    pub fn new(cell: f32) -> Terrain {
        let cell = CELLS.iter().copied().min_by(|a, b| (a - cell).abs().total_cmp(&(b - cell).abs())).unwrap_or(2.0);
        Terrain { cell, blocks: BTreeMap::new() }
    }

    /// How many points a block has each way.
    pub fn per(&self) -> i32 {
        (BLOCK / self.cell).round() as i32
    }

    /// The highest point number each way (points run from minus this to this, over the floor).
    pub fn last(&self) -> i32 {
        (HALF / self.cell).round() as i32
    }

    /// Whether the ground is flat (no height anywhere).
    pub fn is_flat(&self) -> bool {
        self.blocks.is_empty()
    }

    /// The block of heights at block number (bx, bz), if it has any.
    pub fn block(&self, bx: i32, bz: i32) -> Option<&Arc<Vec<f32>>> {
        self.blocks.get(&(bx, bz))
    }

    /// The numbers of the blocks that have heights.
    pub fn block_keys(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.blocks.keys().copied()
    }

    /// The height of point (i, j), at (i * cell, j * cell).
    pub fn point(&self, i: i32, j: i32) -> f32 {
        let n = self.per();
        self.blocks.get(&(i.div_euclid(n), j.div_euclid(n))).map_or(0.0, |b| b[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize])
    }

    /// Point (i, j) set to height `h` (within `HIGHEST`; under a thousandth is 0); points off the floor are left alone.
    pub fn set_point(&mut self, i: i32, j: i32, h: f32) {
        let last = self.last();
        if i.abs() > last || j.abs() > last {
            return;
        }
        let n = self.per();
        let v = if h.abs() < 0.001 { 0.0 } else { h.clamp(-HIGHEST, HIGHEST) };
        let key = (i.div_euclid(n), j.div_euclid(n));
        if v == 0.0 && !self.blocks.contains_key(&key) {
            return;
        }
        let b = Arc::make_mut(self.blocks.entry(key).or_insert_with(|| Arc::new(vec![0.0; (n * n) as usize])));
        b[(j.rem_euclid(n) * n + i.rem_euclid(n)) as usize] = v;
    }

    /// The blocks with no height left taken away.
    fn prune(&mut self) {
        self.blocks.retain(|_, b| b.iter().any(|&v| v != 0.0));
    }

    /// The ground's height at (x, z): on the triangle of its square under it (0 off the floor's points).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if self.blocks.is_empty() {
            return 0.0;
        }
        let (fx, fz) = (x / self.cell, z / self.cell);
        let (i, j) = (fx.floor(), fz.floor());
        let (u, v) = (fx - i, fz - j);
        let (i, j) = (i as i32, j as i32);
        let a = self.point(i, j);
        let d = self.point(i + 1, j + 1);
        if v > u {
            let c = self.point(i, j + 1);
            a + (d - c) * u + (c - a) * v
        } else {
            let b = self.point(i + 1, j);
            a + (b - a) * u + (d - b) * v
        }
    }

    /// One touch of `brush`, `r` units across from its middle at (x, z): `amount` is its strength times the seconds
    /// it was held (for Raise, Lower and Noise the units the middle moves; for Smooth and Flatten the share of the way
    /// it goes, at most all of it); `level` is the height Flatten draws toward. Returns whether any height changed.
    #[allow(clippy::too_many_arguments)]
    pub fn sculpt(&mut self, brush: Brush, x: f32, z: f32, r: f32, amount: f32, level: f32) -> bool {
        let r = r.max(self.cell);
        let last = self.last();
        let lo = |v: f32| (((v - r) / self.cell).floor() as i32).clamp(-last, last);
        let hi = |v: f32| (((v + r) / self.cell).ceil() as i32).clamp(-last, last);
        let (i0, i1, j0, j1) = (lo(x), hi(x), lo(z), hi(z));
        let mut changes = Vec::new();
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (px, pz) = (i as f32 * self.cell, j as f32 * self.cell);
                let d = (px - x).hypot(pz - z) / r;
                if d >= 1.0 {
                    continue;
                }
                let fall = 0.5 * (1.0 + (std::f32::consts::PI * d).cos());
                let h = self.point(i, j);
                let share = (amount * fall).clamp(0.0, 1.0);
                let new = match brush {
                    Brush::Raise => h + amount * fall,
                    Brush::Lower => h - amount * fall,
                    Brush::Smooth => {
                        let mean = (self.point(i - 1, j) + self.point(i + 1, j) + self.point(i, j - 1) + self.point(i, j + 1)) / 4.0;
                        h + (mean - h) * share
                    }
                    Brush::Flatten => h + (level - h) * share,
                    Brush::Noise => h + amount * fall * noise(px, pz),
                };
                changes.push((i, j, new));
            }
        }
        let mut changed = false;
        for (i, j, h) in changes {
            let before = self.point(i, j);
            self.set_point(i, j, h);
            changed |= self.point(i, j) != before;
        }
        if changed {
            self.prune();
        }
        changed
    }

    /// The same ground with points `cell` apart (each new point at the old ground's height there).
    pub fn respaced(&self, cell: f32) -> Terrain {
        let mut t = Terrain::new(cell);
        if self.blocks.is_empty() {
            return t;
        }
        let (last, step) = (t.last(), t.cell);
        // Only the new points over the old blocks (and a cell round them) can be other than 0.
        let n = self.per();
        for &(bx, bz) in self.blocks.keys() {
            let lo = |b: i32| (((b * n - 1) as f32 * self.cell / step).floor() as i32).max(-last);
            let hi = |b: i32| ((((b + 1) * n) as f32 * self.cell / step).ceil() as i32).min(last);
            for j in lo(bz)..=hi(bz) {
                for i in lo(bx)..=hi(bx) {
                    let h = self.height(i as f32 * step, j as f32 * step);
                    if h != 0.0 {
                        t.set_point(i, j, h);
                    }
                }
            }
        }
        t.prune();
        t
    }

    /// The square the heights lie in, a cell beyond (lowest x, lowest z, highest x, highest z); None when flat.
    pub fn bounds(&self) -> Option<[f32; 4]> {
        let n = self.per() as f32 * self.cell;
        let (mut lo_x, mut lo_z, mut hi_x, mut hi_z) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(bx, bz) in self.blocks.keys() {
            lo_x = lo_x.min(bx as f32 * n - self.cell);
            lo_z = lo_z.min(bz as f32 * n - self.cell);
            hi_x = hi_x.max((bx + 1) as f32 * n);
            hi_z = hi_z.max((bz + 1) as f32 * n);
        }
        (!self.blocks.is_empty()).then_some([lo_x.max(-HALF), lo_z.max(-HALF), hi_x.min(HALF), hi_z.min(HALF)])
    }

    /// The land file's bytes: `LAND_HEADER`, the spacing (f32), how many blocks (u32), and each block's numbers (two
    /// i32) and heights (`per()` squared i16 in hundredths of a unit, row by row along x), all little-endian.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = LAND_HEADER.to_vec();
        out.extend(self.cell.to_le_bytes());
        out.extend((self.blocks.len() as u32).to_le_bytes());
        for (&(bx, bz), b) in &self.blocks {
            out.extend(bx.to_le_bytes());
            out.extend(bz.to_le_bytes());
            for v in b.iter() {
                out.extend(((v * 100.0).round() as i16).to_le_bytes());
            }
        }
        out
    }

    /// The heights of a land file (`to_bytes`) read into this terrain, whose spacing the file must have.
    pub fn read_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let rest = bytes.strip_prefix(LAND_HEADER).ok_or("it isn't a land file (no \"neo-rs land 1\" line)")?;
        let mut at = 0usize;
        let mut take = |k: usize| -> Result<&[u8], String> {
            let s = rest.get(at..at + k).ok_or("it ends too soon")?;
            at += k;
            Ok(s)
        };
        let cell = f32::from_le_bytes(take(4)?.try_into().unwrap_or_default());
        if cell != self.cell {
            return Err(format!("its points are {cell} apart, but the level file's terrain line says {}", self.cell));
        }
        let count = u32::from_le_bytes(take(4)?.try_into().unwrap_or_default());
        let n = self.per();
        let reach = self.last().div_euclid(n) + 1;
        let mut blocks = BTreeMap::new();
        for _ in 0..count {
            let bx = i32::from_le_bytes(take(4)?.try_into().unwrap_or_default());
            let bz = i32::from_le_bytes(take(4)?.try_into().unwrap_or_default());
            if bx.abs() > reach || bz.abs() > reach {
                return Err(format!("block {bx} {bz} is off the floor"));
            }
            let b: Vec<f32> = take((n * n) as usize * 2)?.chunks_exact(2).map(|c| (i16::from_le_bytes([c[0], c[1]]) as f32 / 100.0).clamp(-HIGHEST, HIGHEST)).collect();
            if blocks.insert((bx, bz), Arc::new(b)).is_some() {
                return Err(format!("block {bx} {bz} is in it twice"));
            }
        }
        if take(1).is_ok() {
            return Err("there is more after its last block".into());
        }
        self.blocks = blocks;
        self.prune();
        Ok(())
    }
}

/// A rolling noise from -1 to 1, bumps about 6 units apart (value noise on a 6-unit lattice, eased between).
pub fn noise(x: f32, z: f32) -> f32 {
    const L: f32 = 6.0;
    let (fx, fz) = (x / L, z / L);
    let (i, j) = (fx.floor(), fz.floor());
    let (u, v) = (fx - i, fz - j);
    let (i, j) = (i as i32, j as i32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let hash = |i: i32, j: i32| {
        let mut h = (i as u32).wrapping_mul(0x8da6_b343) ^ (j as u32).wrapping_mul(0xd816_3841) ^ 0x2545_f491;
        h ^= h >> 13;
        h = h.wrapping_mul(0x5bd1_e995);
        h ^= h >> 15;
        (h & 0xffff) as f32 / 32767.5 - 1.0
    };
    let (su, sv) = (ease(u), ease(v));
    let low = hash(i, j) + (hash(i + 1, j) - hash(i, j)) * su;
    let high = hash(i, j + 1) + (hash(i + 1, j + 1) - hash(i, j + 1)) * su;
    low + (high - low) * sv
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.011
    }

    #[test]
    fn brushes_raise_lower_smooth_flatten_and_roughen_the_ground() {
        let mut t = Terrain::new(2.0);
        assert!(t.is_flat() && t.height(3.0, 4.0) == 0.0);
        // A second of Raise at strength 4 lifts the middle 4 and nothing past the brush's edge.
        for _ in 0..60 {
            t.sculpt(Brush::Raise, 10.0, 10.0, 8.0, 4.0 / 60.0, 0.0);
        }
        assert!(near(t.height(10.0, 10.0), 4.0), "{}", t.height(10.0, 10.0));
        assert!(t.height(14.0, 10.0) > 1.0 && t.height(14.0, 10.0) < 3.0);
        assert_eq!(t.height(19.0, 10.0), 0.0);
        // Points in the next block (x 40 on) are kept there; the ground between points is on the squares' triangles.
        t.set_point(20, 0, 2.0);
        assert!(t.block(1, 0).is_some() && near(t.height(40.0, 0.0), 2.0) && near(t.height(41.0, 0.0), 1.0));
        t.set_point(20, 0, 0.0);
        let peak = t.height(10.0, 10.0);
        // Smooth brings the peak down toward its neighbours; Lower takes it back down.
        for _ in 0..30 {
            t.sculpt(Brush::Smooth, 10.0, 10.0, 8.0, 4.0 / 60.0, 0.0);
        }
        assert!(t.height(10.0, 10.0) < peak - 0.1);
        // Flatten draws all of it to a height.
        for _ in 0..200 {
            t.sculpt(Brush::Flatten, 10.0, 10.0, 12.0, 8.0 / 60.0, 1.5);
        }
        assert!(near(t.height(10.0, 10.0), 1.5) && near(t.height(12.0, 8.0), 1.5));
        // Noise goes both ways.
        let mut n = Terrain::new(1.0);
        for _ in 0..30 {
            n.sculpt(Brush::Noise, 0.0, 0.0, 20.0, 4.0 / 60.0, 0.0);
        }
        let hs: Vec<f32> = (-12..=12).flat_map(|j| (-12..=12).map(move |i| (i, j))).map(|(i, j)| n.point(i, j)).collect();
        let (top, low) = (hs.iter().copied().fold(f32::MIN, f32::max), hs.iter().copied().fold(f32::MAX, f32::min));
        assert!(top > 0.2 && low < -0.2, "{top} {low}");
        // Lowered back to 0 everywhere, no block is kept.
        let mut f = Terrain::new(4.0);
        f.sculpt(Brush::Raise, 0.0, 0.0, 10.0, 2.0, 0.0);
        f.sculpt(Brush::Lower, 0.0, 0.0, 10.0, 2.0, 0.0);
        assert!(f.is_flat());
        // The floor's edge stops it.
        f.sculpt(Brush::Raise, 600.0, 600.0, 10.0, 2.0, 0.0);
        assert!(near(f.point(150, 150), 2.0) && f.point(151, 150) == 0.0);
        assert!(Brush::from_name("flatten") == Some(Brush::Flatten) && Brush::Noise.name() == "noise");
    }

    #[test]
    fn copies_share_blocks_until_changed_and_land_files_read_back() {
        let mut t = Terrain::new(2.0);
        t.sculpt(Brush::Raise, -50.0, 30.0, 10.0, 3.0, 0.0);
        t.sculpt(Brush::Raise, 100.0, 100.0, 6.0, 1.25, 0.0);
        let copy = t.clone();
        t.sculpt(Brush::Raise, 100.0, 100.0, 6.0, 1.0, 0.0);
        // The block the second touch changed is the copy's no longer; the other is still shared.
        assert!(!Arc::ptr_eq(t.block(2, 2).unwrap(), copy.block(2, 2).unwrap()));
        assert!(Arc::ptr_eq(t.block(-2, 0).unwrap(), copy.block(-2, 0).unwrap()));
        assert!(near(copy.height(100.0, 100.0), 1.25) && near(t.height(100.0, 100.0), 2.25));
        let bytes = t.to_bytes();
        let mut back = Terrain::new(2.0);
        back.read_bytes(&bytes).unwrap();
        assert_eq!(back.to_bytes(), bytes);
        assert!(back.block_keys().eq(t.block_keys()) && (back.height(-49.0, 31.0) - t.height(-49.0, 31.0)).abs() < 0.006);
        assert!(Terrain::new(4.0).read_bytes(&bytes).unwrap_err().contains("apart"));
        assert!(back.read_bytes(&bytes[..bytes.len() - 1]).is_err());
        assert!(back.read_bytes(b"neo-rs level 1\n").is_err());
        // Respaced, the ground keeps its shape at the new points.
        let wide = t.respaced(4.0);
        assert_eq!(wide.cell, 4.0);
        assert!(near(wide.height(100.0, 100.0), t.height(100.0, 100.0)));
        let b = t.bounds().unwrap();
        assert!(b[0] <= -60.0 && b[2] >= 106.0 && b[1] <= 20.0 && b[3] >= 106.0);
        assert_eq!(Terrain::new(3.1).cell, 4.0);
    }
}
