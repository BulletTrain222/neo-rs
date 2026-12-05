//! The lit draw (SPEC-0046, Light slots and the lit draw; Scene default lights): an ambient
//! colour plus three directional lights, applied per vertex by the lit programs 1, 2 and 6.
//! The default rig is a set of code constants of the original (SPEC-0046 says they are not
//! disc data). The area's character light sets (type 30, SPEC-0028 section 2) are read here;
//! the slot walk that applies them is `neopets_sim::charlight`.

/// A light context after its slots are filled: ambient A and, per directional slot, the unit
/// direction toward the light (the negated travel direction) and its weighted colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lights {
    pub ambient: [f32; 3],
    pub directional: [([f32; 3], [f32; 3]); 3],
}

fn normalise(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 0.0 { v.map(|c| c / l) } else { v }
}

impl Lights {
    /// SPEC-0046 Scene default lights: ambient (50, 50, 50) and three type-2 lights of strength
    /// 0.25 with the travel directions and colours of its table.
    pub fn scene_default() -> Self {
        let slot = |travel: [f32; 3], colour: [f32; 3]| {
            (normalise(travel.map(|c| -c)), colour.map(|c| c * 0.25))
        };
        Self {
            ambient: [50.0; 3],
            directional: [
                slot([0.666, -0.524, 0.531], [255.0, 255.0, 195.0]),
                slot([0.193, -0.598, -0.778], [205.0, 205.0, 255.0]),
                slot([-0.649, -0.665, 0.368], [205.0, 205.0, 255.0]),
            ],
        }
    }

    /// The lit colour L for a normal, per RGB channel in 0–255 units.
    pub fn lit(&self, n: [f32; 3]) -> [f32; 3] {
        let mut l = self.ambient;
        for (t, c) in &self.directional {
            let d = (n[0] * t[0] + n[1] * t[1] + n[2] * t[2]).clamp(0.0, 1.0);
            for k in 0..3 {
                l[k] += d * c[k];
            }
        }
        l
    }

    /// SPEC-0046 Brightness factor: for the ambient and the three slot colours m = max(red,
    /// blue) (green is ignored, an original quirk); with K the number of nonzero m and S their
    /// sum, f = 0.3 when K = 0, else b = S / (128 K) and f = 0.3 below 0.2, 1.0 above 0.6 and
    /// 0.3 + 1.75 (b - 0.2) between. Only program 6 reads it.
    pub fn brightness(&self) -> f32 {
        let m = [self.ambient, self.directional[0].1, self.directional[1].1, self.directional[2].1].map(|c| c[0].max(c[2]));
        let k = m.iter().filter(|&&v| v != 0.0).count();
        if k == 0 {
            return 0.3;
        }
        let b = m.iter().sum::<f32>() / (128.0 * k as f32);
        if b < 0.2 {
            0.3
        } else if b > 0.6 {
            1.0
        } else {
            0.3 + 1.75 * (b - 0.2)
        }
    }

    /// L' of program 6's specular term (SPEC-0046 step 2): the negated first vector of the
    /// transposed light block, -(T1.x, T2.x, T3.x), the x components of the three light
    /// directions and not a light direction (an original quirk).
    pub fn specular_axis(&self) -> [f32; 3] {
        [-self.directional[0].0[0], -self.directional[1].0[0], -self.directional[2].0[0]]
    }

    /// Lit vertex output (programs 1, 2 and 6, draw colour scale 1): RGB = min(255, L × byte
    /// / 16) and alpha = min(255, 128 × alpha byte / 16), truncated.
    pub fn vertex(&self, n: [f32; 3], colour: [u8; 4]) -> [u8; 4] {
        let l = self.lit(n);
        let ch = |k: usize| (l[k] * colour[k] as f32 / 16.0).min(255.0) as u8;
        [ch(0), ch(1), ch(2), (128.0 * colour[3] as f32 / 16.0).min(255.0) as u8]
    }
}

/// The view vector of program 6's specular term (SPEC-0046 step 1 and Open question 92): the
/// reference point is the camera C minus the character's position Q, and the skinned position
/// P is in world space, so V = normalize(C - Q - P), not the vector toward the camera (the
/// original's frames; the shine depends on where the character stands).
pub fn specular_view(camera: [f32; 3], at: [f32; 3], p: [f32; 3]) -> [f32; 3] {
    normalise([camera[0] - at[0] - p[0], camera[1] - at[1] - p[1], camera[2] - at[2] - p[2]])
}

/// SPEC-0046 Specular alpha term of program 6, steps 3 to 5: with the normal n, the view vector
/// v, the axis l (`Lights::specular_axis`), power p, offset z and brightness f: c = 2 (n.v)(n.l)
/// - v.l and X = F(trunc(p I(c) + z)) (I the float's bits as a signed integer, F the reverse,
/// single-precision arithmetic, the truncation saturating). When X > 0 (the integer's sign and
/// zero bits) the alpha is A = trunc(255 f min(1, X)); otherwise None (the lit alpha is kept).
pub fn specular_alpha(n: [f32; 3], v: [f32; 3], l: [f32; 3], p: f32, z: f32, f: f32) -> Option<u8> {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let c = 2.0 * dot(n, v) * dot(n, l) - dot(v, l);
    let x = p * (c.to_bits() as i32) as f32 + z;
    // Rust's float-to-integer cast truncates toward zero and saturates (NaN gives 0).
    let bits = x as i32;
    (bits > 0).then(|| (255.0 * f * f32::from_bits(bits as u32).min(1.0)).max(0.0) as u8)
}

/// The light-set chunk of a world pack (SPEC-0028 section 2).
pub const LIGHT_CHUNK: u16 = 30;

/// A light-set entry (0x50 bytes): position (+0x00), unit travel direction (+0x10), colour
/// R, G, B, alpha (+0x20), type (+0x30; the array decides it), strength (+0x34), flag (+0x38),
/// radius (+0x3C), radius squared (+0x40) and the zone key's low byte (+0x44).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightEntry {
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub colour: [f32; 4],
    pub kind: i32,
    pub strength: f32,
    pub flag: i32,
    pub radius: f32,
    pub radius_sq: f32,
    pub zone: u8,
}

/// A light-set record: its gate word (+0x02; nonzero means character lighting skips it) and
/// arrays A (type 2), B (type 3) and C (type 1) in that order after the 0x20-byte header.
#[derive(Clone, Debug, PartialEq)]
pub struct LightRecord {
    pub gate: i16,
    pub a: Vec<LightEntry>,
    pub b: Vec<LightEntry>,
    pub c: Vec<LightEntry>,
}

fn entry(p: &[u8], at: usize, kind: i32) -> Option<LightEntry> {
    let f = |o: usize| p.get(at + o..at + o + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()));
    let i = |o: usize| p.get(at + o..at + o + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()));
    Some(LightEntry {
        position: [f(0)?, f(4)?, f(8)?],
        direction: [f(0x10)?, f(0x14)?, f(0x18)?],
        colour: [f(0x20)?, f(0x24)?, f(0x28)?, f(0x2C)?],
        kind,
        strength: f(0x34)?,
        flag: i(0x38)?,
        radius: f(0x3C)?,
        radius_sq: f(0x40)?,
        zone: *p.get(at + 0x44)?,
    })
}

/// The light-set records of a walked world pack chain, in table order. Records follow the u32
/// table (at the payload's +0x04 offset, N words) in sequence from the table end rounded up to
/// 16, each 0x20 + 0x50 × (A + B + C) bytes rounded up to 16; the table values are not used.
/// The type of each entry is taken from its array.
pub fn light_sets(bytes: &[u8], chain: &[crate::resource::Chunk]) -> Vec<LightRecord> {
    let Some(c) = chain.iter().find(|c| c.kind == LIGHT_CHUNK) else { return Vec::new() };
    let Some(p) = bytes.get(c.payload.clone()) else { return Vec::new() };
    light_sets_of(p)
}

/// [`light_sets`] on a type-30 payload.
pub fn light_sets_of(p: &[u8]) -> Vec<LightRecord> {
    let word = |at: usize| p.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let half = |at: usize| p.get(at..at + 2).map(|b| i16::from_le_bytes(b.try_into().unwrap()));
    let (Some(n), Some(table)) = (word(0), word(4)) else { return Vec::new() };
    let n = (n as i32).clamp(0, 4096) as usize;
    let mut at = (table as usize + 4 * n).next_multiple_of(16);
    let mut out = Vec::new();
    for _ in 0..n {
        let (Some(gate), Some(na), Some(nb), Some(nc)) = (half(at + 2), half(at + 4), half(at + 6), half(at + 8)) else { break };
        let counts = [na, nb, nc].map(|k| k.max(0) as usize);
        let mut e = at + 0x20;
        let mut arrays: [Vec<LightEntry>; 3] = Default::default();
        for (k, kind) in [2, 3, 1].into_iter().enumerate() {
            for _ in 0..counts[k] {
                let Some(x) = entry(p, e, kind) else { return out };
                arrays[k].push(x);
                e += 0x50;
            }
        }
        let [a, b, c] = arrays;
        out.push(LightRecord { gate, a, b, c });
        at = e.next_multiple_of(16);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_sets_walk_records_in_sequence() {
        // Two records: N = 2, table at 0x10 (two unused words), first record at 0x20.
        let mut p = vec![0u8; 0x20];
        p[0..4].copy_from_slice(&2u32.to_le_bytes());
        p[4..8].copy_from_slice(&0x10u32.to_le_bytes());
        p[0x10..0x18].copy_from_slice(&[0xEE; 8]);
        let record = |gate: i16, a: i16, b: i16, c: i16| {
            let mut r = vec![0xCDu8; 0x20];
            r[0..2].copy_from_slice(&1i16.to_le_bytes());
            r[2..4].copy_from_slice(&gate.to_le_bytes());
            r[4..6].copy_from_slice(&a.to_le_bytes());
            r[6..8].copy_from_slice(&b.to_le_bytes());
            r[8..10].copy_from_slice(&c.to_le_bytes());
            for k in 0..(a + b + c) {
                let mut e = vec![0xCDu8; 0x50];
                let fl = |e: &mut Vec<u8>, at: usize, v: f32| e[at..at + 4].copy_from_slice(&v.to_le_bytes());
                fl(&mut e, 0, k as f32);
                fl(&mut e, 0x10, 0.0);
                fl(&mut e, 0x14, -1.0);
                fl(&mut e, 0x18, 0.0);
                fl(&mut e, 0x20, 255.0);
                e[0x30..0x34].copy_from_slice(&9i32.to_le_bytes());
                fl(&mut e, 0x34, 0.5);
                e[0x38..0x3C].copy_from_slice(&0i32.to_le_bytes());
                fl(&mut e, 0x3C, 10.0);
                fl(&mut e, 0x40, 100.0);
                e[0x44..0x48].copy_from_slice(&3u32.to_le_bytes());
                r.extend(e);
            }
            r
        };
        p.extend(record(1, 1, 0, 1));
        p.extend(record(0, 0, 2, 0));
        let sets = light_sets_of(&p);
        assert_eq!(sets.len(), 2);
        assert_eq!((sets[0].gate, sets[0].a.len(), sets[0].b.len(), sets[0].c.len()), (1, 1, 0, 1));
        // The array decides the type, not the stored word.
        assert_eq!((sets[0].a[0].kind, sets[0].c[0].kind, sets[1].b[1].kind), (2, 1, 3));
        assert_eq!(sets[0].c[0].position[0], 1.0);
        assert_eq!(sets[1].b[1].position[0], 1.0);
        assert_eq!((sets[1].b[0].zone, sets[1].b[0].radius_sq, sets[1].b[0].direction), (3, 100.0, [0.0, -1.0, 0.0]));
    }

    #[test]
    fn default_lights_match_spec_vectors() {
        let lights = Lights::scene_default();
        // SPEC-0004: normal up with bytes 16 gives (148, 148, 156, 128); normal down gives the
        // ambient alone.
        assert_eq!(lights.vertex([0.0, 1.0, 0.0], [16; 4]), [148, 148, 156, 128]);
        assert_eq!(lights.vertex([0.0, -1.0, 0.0], [16; 4])[..3], [50, 50, 50]);
        // SPEC-0046: the slot colours are strength × colour.
        assert_eq!(lights.directional[0].1, [63.75, 63.75, 48.75]);
    }

    #[test]
    fn brightness_factor_matches_the_spec_table() {
        let all = |c: [f32; 3]| Lights { ambient: c, directional: [([0.0; 3], c); 3] };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        assert!(near(all([128.0; 3]).brightness(), 1.0));
        assert!(near(all([32.0, 200.0, 32.0]).brightness(), 0.3875));
        assert!(near(all([51.2, 0.0, 0.0]).brightness(), 0.65));
        assert!(near(all([0.0, 255.0, 0.0]).brightness(), 0.3));
        let mixed = Lights { ambient: [64.0, 0.0, 0.0], directional: [([0.0; 3], [0.0; 3]), ([0.0; 3], [0.0; 3]), ([0.0; 3], [64.0; 3])] };
        assert!(near(mixed.brightness(), 0.825));
    }

    #[test]
    fn specular_alpha_matches_the_spec_vectors() {
        // SPEC-0046 test vectors, p = 3 and z = -2134851328: c is set by n = v = l = up scaled.
        let (p, z) = (3.0, -2134851328.0);
        let up = [0.0, 1.0, 0.0];
        // With n = v = up and l = (0, c, 0): c = 2 c - c = c.
        let a = |c: f32, f: f32| specular_alpha(up, up, [0.0, c, 0.0], p, z, f);
        assert_eq!((a(1.0, 1.0), a(1.0, 0.3875)), (Some(192), Some(74)));
        assert_eq!((a(0.9, 1.0), a(0.9, 0.3875)), (Some(121), Some(47)));
        assert_eq!((a(0.5, 1.0), a(0.5, 0.3875)), (Some(24), Some(9)));
        assert_eq!(a(0.1, 1.0), Some(0));
        assert_eq!((a(0.0, 1.0), a(-0.5, 1.0)), (None, None));
        // p = z = 0 is inert.
        assert_eq!(specular_alpha(up, up, up, 0.0, 0.0, 1.0), None);
    }

    #[test]
    fn specular_alpha_follows_where_the_hero_stands() {
        // SPEC-0046 position test vector (pack 1098 entry 0): camera offset C - Q, a vertex
        // 3 up and 0.3 along z from the hero's origin, L' = (1, 0, 0), f = 1.
        let n = [0.29994, 0.79984, 0.51990];
        let at = |q: [f32; 3]| {
            let c = [q[0], q[1] + 5.44, q[2] - 9.55];
            let p = [q[0], q[1] + 3.0, q[2] + 0.3];
            specular_alpha(n, specular_view(c, q, p), [1.0, 0.0, 0.0], 3.0, -2134851328.0, 1.0)
        };
        let q1 = [0.0, -127.348, -98.918];
        assert_eq!(at(q1), Some(30));
        assert_eq!(at([100.0, q1[1], q1[2]]), Some(132));
        assert_eq!(at([0.0, q1[1], q1[2] + 100.0]), Some(15));
        assert_eq!(at([0.0; 3]), None);
        // Open question 92's vector: C (10, 5, 0), Q (4, 0, 0), P (4, 1, 0.5).
        let v = specular_view([10.0, 5.0, 0.0], [4.0, 0.0, 0.0], [4.0, 1.0, 0.5]);
        assert!((v[0] - 0.444).abs() < 1e-3 && (v[1] - 0.889).abs() < 1e-3 && (v[2] + 0.111).abs() < 1e-3);
    }

    #[test]
    fn output_saturates_at_255() {
        let lights = Lights::scene_default();
        assert_eq!(lights.vertex([0.0, 1.0, 0.0], [128, 128, 128, 128]), [255; 4]);
    }
}
