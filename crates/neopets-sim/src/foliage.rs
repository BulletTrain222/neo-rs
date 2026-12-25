//! Foliage patches (SPEC-0060 Behavior 1 to 3): the family and models a key selects, and the
//! placement of each plant (jitter, ground snap, yaw, scale) with the patch distances.
//!
//! The bush state machine (Behavior 6: cut, shrink, regrow, sparkle wait, the up axis's
//! spring-back and hero bend) and the drop rules (Behavior 7).
//!
//! The near/far distances and weights of section 3 (`Distances`). Not covered: the zone gate,
//! grass sway and fade, the debris pieces, tree trunks and the
//! once-per-area build gates.
//!
//! Reeds (Behavior 9): the bend away from the hero within 5 units, the cut, the three-state
//! fall of the cut piece and the drop roll.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Grass,
    Flowers,
    Bush,
    Tree,
    Reed,
    Bed,
}

/// What a key builds: the family, its near (main) model and far model registry ids, whether
/// the plants snap to the ground, and the lower bound of the random scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub family: Family,
    pub near: Option<u16>,
    pub far: Option<u16>,
    pub snap: bool,
    pub s0: f32,
}

/// A key's plants in words (the editor's Plants folder and the catalogue): the family, or the bush or bed by its item.
pub fn key_name(key: u32) -> &'static str {
    match key {
        0 => "grass",
        12 => "grass (not on the ground)",
        1 | 6 | 7 => "flowers",
        33 => "coin bush",
        36 => "Red Negg bush",
        38 => "Golden Negg bush",
        39 => "Starry Negg bush",
        4 => "trees (solid trunks)",
        25 => "trees",
        13 => "far trees",
        8 => "reeds",
        10 => "rustling bed",
        27 => "Four-Leaf Clover bed",
        35 => "Twelve-Leaf Clover bed",
        k => match kind(k).map(|x| x.family) {
            Some(Family::Bush) => "bushes",
            Some(Family::Bed) => "bed",
            _ => "nothing",
        },
    }
}

/// The family table of Behavior 1 (keys 15 and 40 and up build nothing).
pub fn kind(key: u32) -> Option<Kind> {
    use Family::*;
    let k = |family, near, far, s0| Some(Kind { family, near, far, snap: true, s0 });
    match key {
        0 => k(Grass, None, Some(283), 1.0),
        12 => Some(Kind { snap: false, ..kind(0)? }),
        1 | 7 => k(Flowers, Some(194), None, 0.6),
        6 => k(Flowers, Some(193), None, 0.6),
        3 | 9 => k(Bush, Some(196), None, 0.6),
        2 | 29 => k(Bush, Some(195), None, 0.6),
        5 => k(Bush, Some(198), None, 0.6),
        16 => k(Bush, Some(222), None, 0.6),
        17 => k(Bush, Some(223), None, 0.6),
        18 => k(Bush, Some(224), None, 0.6),
        19 => k(Bush, Some(226), None, 0.6),
        20 => k(Bush, Some(227), None, 0.6),
        21 => k(Bush, Some(229), None, 0.6),
        22 => k(Bush, Some(231), None, 0.6),
        28 => k(Bush, Some(248), None, 0.6),
        30 => k(Bush, Some(253), None, 0.6),
        31 => k(Bush, Some(256), None, 0.6),
        32 => k(Bush, Some(259), None, 0.6),
        33 => k(Bush, Some(262), None, 0.6),
        34 => k(Bush, Some(265), None, 1.0),
        36 => k(Bush, Some(271), None, 0.6),
        37 => k(Bush, Some(274), None, 0.6),
        38 => k(Bush, Some(277), None, 0.6),
        39 => k(Bush, Some(280), None, 0.6),
        4 => k(Tree, Some(200), None, 0.85),
        25 => k(Tree, Some(200), Some(199), 0.85),
        13 => k(Tree, None, Some(220), 0.85),
        8 => k(Reed, Some(202), Some(203), 0.73),
        10 => k(Bed, Some(197), None, 0.85),
        11 => k(Bed, Some(204), None, 0.85),
        14 => k(Bed, Some(221), None, 0.85),
        23 => k(Bed, Some(233), None, 0.85),
        24 => k(Bed, Some(234), None, 0.85),
        26 => k(Bed, Some(235), None, 0.85),
        27 => k(Bed, Some(239), None, 0.85),
        35 => k(Bed, Some(268), None, 0.85),
        _ => None,
    }
}

/// A patch's draw distances (SPEC-0060 section 3): far F, switch S, out band O, fade band W.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Distances {
    pub far: f32,
    pub switch: f32,
    pub out: f32,
    pub fade: f32,
}

impl Distances {
    /// With the overrides (A or D nonzero): F = D, S = B + A, O = B, W = C. Else from the near
    /// model's distance-cull node (`lod` = +0x50, +0x54, +0x58, +0x64): F the fade end, S the
    /// +0x54 float, W the fade length, O = S - the +0x50 float; without a far object O and W
    /// are both raised to max(O, W) and S lowered to F - O when larger. With no model F = 4000.
    pub fn of(overrides: [f32; 4], lod: Option<[f32; 4]>, has_far: bool) -> Self {
        let [a, b, c, d] = overrides;
        if a != 0.0 || d != 0.0 {
            return Self { far: d, switch: b + a, out: b, fade: c };
        }
        let Some([p50, p54, fade, end]) = lod else { return Self { far: 4000.0, switch: 4000.0, out: 0.0, fade: 0.0 } };
        let mut x = Self { far: end, switch: p54, out: p54 - p50, fade };
        if !has_far {
            let m = x.out.max(x.fade);
            x.out = m;
            x.fade = m;
            if x.far - m < x.switch {
                x.switch = x.far - m;
            }
        }
        x
    }

    /// The near and far weights (a, b) of a plant at distance d (SPEC-0060 section 3).
    pub fn weights(&self, d: f32, near: bool, far: bool) -> (f32, f32) {
        match (near, far) {
            (true, false) => {
                let start = self.far - self.fade;
                let a = if d <= start { 1.0 } else if self.fade > 0.0 { (1.0 - (d - start) / self.fade).max(0.0) } else { 0.0 };
                (a, 0.0)
            }
            (false, true) => (0.0, 1.0),
            (true, true) => {
                let (s, o, w) = (self.switch, self.out, self.fade);
                if d < s - o {
                    (1.0, 0.0)
                } else if d < s {
                    (1.0, if o > 0.0 { (d - (s - o)) / o } else { 1.0 })
                } else if d <= s + w {
                    (if w > 0.0 { (s + w - d) / w } else { 0.0 }, 1.0)
                } else {
                    (0.0, 1.0)
                }
            }
            (false, false) => (1.0, 1.0),
        }
    }
}

/// A bush's cut (second) model by main model (Behavior 1 bush table).
pub fn cut_model(main: u16) -> Option<u16> {
    Some(match main {
        196 => 192,
        195 => 244,
        198 => 201,
        222 => 251,
        223 => 246,
        226 => 242,
        227 => 228,
        229 => 230,
        231 => 232,
        248 => 249,
        253 => 254,
        256 => 257,
        259 => 260,
        262 => 263,
        265 => 266,
        271 => 272,
        274 => 275,
        277 => 278,
        280 => 281,
        _ => return None,
    })
}

/// A bush's flying piece (third) model by main model (SPEC-0060 section 1, Bush models).
pub fn piece_model(main: u16) -> Option<u16> {
    Some(match main {
        196 => 191,
        195 => 245,
        198 => 225,
        222 => 252,
        223 => 247,
        226 => 243,
        227 => 236,
        229 => 237,
        231 => 238,
        248 => 250,
        253 => 255,
        256 => 258,
        259 => 261,
        262 => 264,
        265 => 267,
        271 => 273,
        274 => 276,
        277 => 279,
        280 => 282,
        _ => return None,
    })
}

/// A piece a cut throws (SPEC-0060 section 6, Debris pieces).
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The world and patch of its bush, whose third model it is drawn with.
    pub pack: u32,
    pub patch: usize,
    pub at: [f32; 3],
    /// Its right, up and forward rows.
    pub rows: [[f32; 3]; 3],
    velocity: [f32; 3],
    /// Turned a step: up toward right, and right toward forward.
    turn: [f32; 2],
    pub life: u32,
}

/// How many pieces a patch keeps in the air: a ninth takes the oldest one's place.
pub const PIECES: usize = 8;

impl Piece {
    pub fn new(pack: u32, patch: usize, base: [f32; 3], rows: [[f32; 3]; 3], r: &mut crate::rng::Rng) -> Self {
        let i = r.range(-2, 2) as f32;
        let j = r.range(5, 10) as f32;
        let k = r.range(-2, 2) as f32;
        let m = r.range(1, 10) as f32;
        let n = r.range(1, 10) as f32;
        Self { pack, patch, at: [base[0], base[1] + 1.0, base[2]], rows, velocity: [0.01 * i, 0.8 / j, 0.01 * k], turn: [0.15 / n, 0.25 / m], life: 120 }
    }

    /// One step; false once its life is over.
    pub fn step(&mut self) -> bool {
        self.life = self.life.saturating_sub(1);
        let [r, u, f] = self.rows;
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| normalize(std::array::from_fn(|i| t * a[i] + (1.0 - t) * b[i]));
        let up = mix(r, u, self.turn[0]);
        let q = mix(f, r, self.turn[1]);
        let across = cross(q, up);
        self.rows = [cross(up, across), up, normalize(across)];
        self.at = std::array::from_fn(|i| self.at[i] + self.velocity[i]);
        self.velocity[1] -= 0.005;
        self.life > 0
    }
}

/// A flower plant is eight copies of its model (SPEC-0060 section 10, S flowers): copy n's yaw about the plant's up, in
/// radians, and its height above the plant along the world's up.
pub fn flower_copy(n: usize) -> (f32, f32) {
    let (ring, place) = (n / 4, n % 4);
    ((90.0 * place as f32 + 45.0 * ring as f32).to_radians(), 0.5 * ring as f32)
}

/// A bush (Behavior 6): state 2 grown, 0 cut, 1 regrowing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bush {
    pub state: u8,
    pub counter: u32,
    pub countdown: u32,
    pub cut: bool,
    pub wait: u32,
    /// The base scale K.
    pub k: f32,
    /// The up axis the bush is drawn along (tilted by the hero bend, Behavior 6).
    pub up: [f32; 3],
    /// The hero holds it down (the reeds' bend latch).
    pub latch: bool,
}

/// The hero as a bush bend sees it: horizontal distance to the bush, whether the body test
/// hits, the hero's speed (units per second) and facing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BendHero {
    pub distance: f32,
    pub contact: bool,
    pub speed: f32,
    pub facing: [f32; 3],
    /// The bush's base and the hero's feet.
    pub base: [f32; 3],
    pub feet: [f32; 3],
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n > 0.0 { [v[0] / n, v[1] / n, v[2] / n] } else { [0.0, 1.0, 0.0] }
}

const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// The sparkle wait trunc((u + 0.5) x 60) with u in [-0.2, 0.2]: 18 to 42 ticks.
pub fn sparkle_wait(r: &mut crate::rng::Rng) -> u32 {
    ps2_float::fpu::mul(r.frange(-0.2, 0.2) + 0.5, 60.0) as u32
}

/// A reed's or bush's new up axis under the hero's body (SPEC-0060 Reed angles): a sphere of radius 0.75, `k` above the
/// base, against his upright body. The latch holds while he stands within 0.25 of the base's side; no contact clears it.
fn pressed(up: [f32; 3], latch: &mut bool, base: [f32; 3], hero: [f32; 3], k: f32) -> Option<[f32; 3]> {
    let (dx, dz) = (base[0] - hero[0], base[2] - hero[2]);
    let d = dx.hypot(dz);
    // The contact sphere's distance to the hero's vertical segment.
    let y = base[1] + k;
    let gap = d.hypot(y - y.clamp(hero[1], hero[1] + BODY_HEIGHT));
    if d >= 5.0 || gap >= BODY_RADIUS + 0.75 {
        *latch = false;
        return None;
    }
    if *latch || d < 1e-6 {
        // Latched (or the hero right over the base: the frame is kept, a rewrite choice).
        return None;
    }
    let a = [dx / d, 0.0, dz / d];
    let s = d - BODY_RADIUS;
    let w = if s <= 0.25 { 1.0 } else { (1.0 - 2.0 * (s - 0.25)).clamp(0.0, 1.0) };
    let t = normalize(std::array::from_fn(|i| w * a[i] + (1.0 - w) * UP[i]));
    if s <= 0.25 {
        *latch = true;
    }
    Some(if up[1] < t[1] { normalize(std::array::from_fn(|i| 0.075 * t[i] + 0.925 * up[i])) } else { t })
}

/// What one bush step did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BushStep {
    /// Cuts made this step (each rolls a drop).
    pub cuts: u32,
    /// Effect 139 starts at the bush.
    pub sparkle: bool,
}

impl Bush {
    pub fn new(k: f32, r: &mut crate::rng::Rng) -> Self {
        Self { state: 2, counter: 0, countdown: 0, cut: false, wait: sparkle_wait(r), k, up: UP, latch: false }
    }

    /// Whether the helpers (and so the hit tests) run this step: not while regrowing with the
    /// counter at most 450, and not while cut.
    pub fn hittable(&self) -> bool {
        !self.cut && !(self.state == 1 && self.counter <= 450)
    }

    /// Spring-back: up = normalize(0.925 up + 0.075 (0, 1, 0)).
    fn spring_back(&mut self) {
        let u = self.up;
        self.up = normalize(std::array::from_fn(|i| 0.925 * u[i] + 0.075 * UP[i]));
    }

    /// The hero bend within 5 units: with body contact and speed above 0.1 the target axis is
    /// 0.76 U + 0.24 facing, else the current up; when its y is below 0.994 the up axis becomes
    /// normalize(0.02 U + 0.98 T).
    fn bend(&mut self, h: &BendHero) {
        let t = if h.contact && h.speed > 0.1 { std::array::from_fn(|i| 0.76 * UP[i] + 0.24 * h.facing[i]) } else { self.up };
        if t[1] < 0.994 {
            self.up = normalize(std::array::from_fn(|i| 0.02 * UP[i] + 0.98 * t[i]));
        }
    }

    /// The up axis step of the helpers (Behavior 6 step 1). Key 5 (`contact_only`): nothing
    /// beyond 5 units (the tilt is kept), the bend within. Other keys: the reeds' rule, with the
    /// body sphere the bush's scale above its base and the spring-back below 0.99: a hero standing
    /// there holds the bush down. A cut bush only springs back.
    pub fn bend_step(&mut self, contact_only: bool, hero: &BendHero) {
        if self.state == 1 && self.counter <= 450 {
            return;
        }
        if self.cut {
            self.spring_back();
            return;
        }
        let near = hero.distance < 5.0;
        if contact_only {
            if near {
                self.bend(hero);
            }
            return;
        }
        if !self.latch && self.up[1] < 0.99 {
            self.spring_back();
        }
        if let Some(up) = pressed(self.up, &mut self.latch, hero.base, hero.feet, self.k) {
            self.up = up;
        }
    }

    /// One logic step: `hits` triggers fired this step (weapon first, then each shot in range;
    /// each cuts again), and whether the bush may sparkle. Returns the cuts and the sparkle.
    pub fn step(&mut self, hits: u32, may_sparkle: bool, r: &mut crate::rng::Rng) -> BushStep {
        let mut out = BushStep::default();
        let helpers = !(self.state == 1 && self.counter <= 450);
        if helpers {
            if self.cut {
                self.countdown = self.countdown.saturating_sub(1);
                if self.countdown == 0 {
                    self.cut = false;
                    self.state = 1;
                    self.counter = 0;
                }
            } else {
                for _ in 0..hits {
                    self.counter = 0;
                    self.countdown = 3800;
                    self.cut = true;
                    self.state = 0;
                    out.cuts += 1;
                }
            }
        }
        if !self.cut && self.state == 1 {
            if self.counter < 600 {
                self.counter += 1;
            }
            if self.counter >= 600 {
                self.state = 2;
            }
        }
        if self.wait > 0 {
            self.wait -= 1;
        } else if self.state == 2 && may_sparkle {
            out.sparkle = true;
            self.wait = sparkle_wait(r);
        }
        out
    }

    /// The draw scale v (Behavior 6 step 2), in single precision.
    pub fn scale(&self) -> f32 {
        use ps2_float::fpu::mul;
        if self.cut {
            mul(mul(self.k, self.countdown as f32), 1.0 / 3800.0)
        } else if self.state == 1 {
            mul(mul(self.k, self.counter as f32), 1.0 / 600.0)
        } else {
            self.k
        }
    }
}

/// A bush drop (Behavior 7) for main model `main` and roll r in [0, 100]: the items to spawn
/// (the coin bush's four coins with `luck`), or none. `negg_open` is whether the Negg's
/// once-per-area bit is clear.
pub fn bush_drop(main: u16, r: i32, luck: i32, negg_open: bool) -> Vec<u16> {
    let pick = |rules: &[(i32, u16)]| rules.iter().find(|&&(top, _)| r <= top).map(|&(_, id)| vec![id]).unwrap_or_default();
    match main {
        223 | 227 | 265 => pick(&[(9, 149), (24, 150)]),
        229 => pick(&[(19, 146)]),
        231 => pick(&[(14, 156)]),
        248 => pick(&[(19, 157)]),
        253 => pick(&[(49, 147)]),
        256 | 274 => pick(&[(0, 152), (6, 155), (24, 153)]),
        259 => pick(&[(1, 138), (11, 136), (39, 135)]),
        262 => {
            let v = r / 2 + 3 * luck;
            let id = if v <= 30 {
                135
            } else if v <= 60 {
                136
            } else {
                138
            };
            vec![id; 4]
        }
        271 if negg_open => vec![174],
        277 if negg_open => vec![151],
        280 if negg_open => vec![154],
        271 | 277 | 280 => Vec::new(),
        _ => pick(&[(0, 138), (5, 136), (19, 135)]),
    }
}

/// The Negg item of a Negg bush model (174 Red, 151 Golden, 154 Starry).
pub fn negg_of(main: u16) -> Option<u16> {
    match main {
        271 => Some(174),
        277 => Some(151),
        280 => Some(154),
        _ => None,
    }
}

/// The once-per-area item that stops a patch of this key being built in an area where it was gained (SPEC-0060
/// section 1, Once-per-area gates): the clover beds (27 and 35) and the Negg bushes (36, 38 and 39).
pub fn once_item(key: u32) -> Option<u16> {
    match key {
        27 => Some(19),
        35 => Some(20),
        36 => Some(174),
        38 => Some(151),
        39 => Some(154),
        _ => None,
    }
}

/// The upper bound of the random scale: 3.5 for the bushes of model 265, else 1.0.
pub fn scale_max(kind: &Kind) -> f32 {
    if kind.near == Some(265) { 3.5 } else { 1.0 }
}

/// The jitter half-range J (Behavior 2 step 4): 0.9 for grass, 0 for reeds; with the jitter flag
/// 0.4 x depth / rows for bushes, beds and trees and 0.27 x depth / rows for flowers.
pub fn jitter(family: Family, flag: bool, depth: f32, rows: usize) -> f32 {
    let per_row = if rows == 0 { 0.0 } else { depth / rows as f32 };
    match family {
        Family::Grass => 0.9,
        Family::Reed => 0.0,
        _ if !flag => 0.0,
        Family::Flowers => 0.27 * per_row,
        _ => 0.4 * per_row,
    }
}

/// The ceiling the ground probe starts above the patch height (SPEC-0060 Placement step 5,
/// corrected 2026-11-11): the bushes of models 198 (key 5) and 223 (key 17) use the plain column
/// probe with no start height (a ceiling of 1.0e8: the top-level set); the other bushes, the beds
/// and the flowers start at y + 8; None for the default probe of the other families.
pub fn probe_ceiling(kind: &Kind) -> Option<f32> {
    match (kind.near, kind.family) {
        (Some(198 | 223), _) => Some(1.0e8),
        (_, Family::Bush | Family::Bed | Family::Flowers) => Some(8.0),
        _ => None,
    }
}

/// The far distance F of a patch (Behavior 3): the override D when A or D is nonzero, else
/// 4000 (the LOD node's value when the model has one is not read).
pub fn far_distance(overrides: [f32; 4]) -> f32 {
    if overrides[0] != 0.0 || overrides[3] != 0.0 { overrides[3] } else { 4000.0 }
}

/// A placed plant: position, yaw (radians), scale K, colour bytes and up axis (the ground's
/// surface normal for the families that take it, else world up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub position: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
    pub colour: [u8; 4],
    pub up: [f32; 3],
}

/// SPEC-0060 Placement step 5: the bushes other than models 198 and 223, the clover and rustle
/// beds and the flowers let the ground probe write the surface normal into the plant's up axis;
/// the others (models 198 and 223, trees, reeds, grass) keep world up.
pub fn takes_normal(kind: &Kind) -> bool {
    match kind.family {
        Family::Bush => !matches!(kind.near, Some(198 | 223)),
        Family::Bed | Family::Flowers => true,
        _ => false,
    }
}

/// Place plant `offset` of a row at `row` (Behavior 2 steps 3 to 8): jitter x and z in [-J, J],
/// snap to the ground (`ground` returns the height and surface normal, None when there is no
/// ground: the plant is not placed), a random yaw and a scale in [s0, max]; the up axis is the
/// surface normal for the families of `takes_normal` (user reports 205 and 206: beds stood upright
/// on 696's slopes, their downhill side above the grass).
#[allow(clippy::too_many_arguments)]
pub fn place(kind: &Kind, area: [f32; 4], height: f32, row: f32, offset: f32, j: f32, colour: [u8; 4], ground: &dyn Fn(f32, f32) -> Option<(f32, [f32; 3])>, r: &mut crate::rng::Rng) -> Option<Placed> {
    let mut x = area[0] + offset;
    let mut z = area[2] + row;
    if j > 0.0 {
        x += r.frange(-j, j);
        z += r.frange(-j, j);
    }
    let (y, normal) = if kind.snap { ground(x, z).filter(|h| h.0 > -1.0e8)? } else { (height, UP) };
    let up = if kind.snap && takes_normal(kind) { normalize(normal) } else { UP };
    // Step 6: the facing is the unnormalised horizontal vector of two uniform [-1, 1] draws
    // (x, then z), so its angle atan2(x, z) favours the diagonals.
    let (fx, fz) = (r.frange(-1.0, 1.0), r.frange(-1.0, 1.0));
    let yaw = fx.atan2(fz);
    let scale = r.frange(kind.s0, scale_max(kind));
    Some(Placed { position: [x, y, z], yaw, scale, colour, up })
}

/// A reed (Behavior 9; SPEC-0060 Reed angles, build guide): state 0 standing, 1 cut and
/// falling, 2 gone (not drawn, never regrown until the patch is built again). Its frame is the
/// right, up and forward rows (model x, y, z), up starting at world up and right from the yaw;
/// after a change of up the frame is rebuilt by projecting the stored right row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reed {
    pub state: u8,
    pub up: [f32; 3],
    pub right: [f32; 3],
    /// The cut piece's displacement from its anchor (the reed's base).
    pub offset: [f32; 3],
    /// The cut piece's stored world position in the first fall state (single precision).
    position: Option<[f32; 3]>,
    velocity: [f32; 3],
    fall: u8,
    /// The bend latch: set by a flat lean (s at most 0.25), cleared on a step without contact.
    pub latch: bool,
}

impl Default for Reed {
    fn default() -> Self {
        Self::new(0.0)
    }
}

/// The hero body for the reed contact: a vertical segment of this height from the hero's
/// position, radius R (SPEC-0040 Layout body size).
const BODY_HEIGHT: f32 = 3.5;
const BODY_RADIUS: f32 = 1.175;

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl Reed {
    /// A standing reed of yaw phi (forward (sin phi, 0, cos phi), right (cos phi, 0, -sin phi)).
    pub fn new(yaw: f32) -> Self {
        let (s, c) = yaw.sin_cos();
        Self { state: 0, up: UP, right: [c, 0.0, -s], offset: [0.0; 3], position: None, velocity: [0.0; 3], fall: 0, latch: false }
    }

    /// The forward row (right x up).
    pub fn forward(&self) -> [f32; 3] {
        cross(self.right, self.up)
    }

    /// The frame rebuild for a new up axis U: forward = normalise(right x U), right = U x
    /// forward. With right parallel to U the previous frame is kept (rewrite choice).
    fn rebuild(&mut self, u: [f32; 3]) {
        let f = cross(self.right, u);
        if f.iter().map(|c| c * c).sum::<f32>().sqrt() < 1e-6 {
            return;
        }
        let f = normalize(f);
        self.right = cross(u, f);
        self.up = u;
    }

    /// One step of a standing reed at `base` with the hero at `hero` (state 0): the spring-back
    /// (latch clear and up.y below 0.999: up = normalise(0.925 up + 0.075 world up)), then, when
    /// the hero is within 5 units horizontally, the body contact (a sphere of radius 0.75 1.4
    /// above the base against the hero's vertical segment of radius R) and the bend: with
    /// contact and the latch clear, a = the horizontal unit vector from the hero to the base, s
    /// = d - R, w = 1 for s at most 0.25 (which sets the latch) else 1 - 2 (s - 0.25), T =
    /// normalise(w a + (1 - w) world up); up eases 7.5 percent toward T when it already leans
    /// further, else becomes T at once. No contact clears the latch. Returns whether the weapon
    /// may cut it this step (within the 5-unit gate with the latch clear).
    pub fn standing_step(&mut self, base: [f32; 3], hero: [f32; 3]) -> bool {
        if self.state != 0 {
            return false;
        }
        if !self.latch && self.up[1] < 0.999 {
            let u = self.up;
            self.rebuild(normalize(std::array::from_fn(|i| 0.925 * u[i] + 0.075 * UP[i])));
        }
        if let Some(up) = pressed(self.up, &mut self.latch, base, hero, 1.4) {
            self.rebuild(up);
        }
        !self.latch && (base[0] - hero[0]).hypot(base[2] - hero[2]) < 5.0
    }

    /// The cut (Cut set-up): state 1 and the fall's sub-state 0, the launch velocity the
    /// horizontal part of `motion` (the weapon tip's change between the last two poses)
    /// normalised, or zero when it has none. False when the reed is not standing.
    pub fn cut(&mut self, motion: [f32; 3]) -> bool {
        if self.state != 0 {
            return false;
        }
        self.state = 1;
        self.fall = 0;
        let l = motion[0].hypot(motion[2]);
        self.velocity = if l > 1e-6 { [motion[0] / l, 0.0, motion[2] / l] } else { [0.0; 3] };
        true
    }

    /// One fall tick (state 1). `ground` is the ground probe result under the piece with ceiling
    /// y + 8.0 and `base` the anchor (the reed's base point). Sub-state 0: the stored world
    /// position += 0.05 v until it is strictly more than 0.5 from its anchor, the sum and the
    /// distance in single precision from the stored base, so near large coordinates the 10th
    /// tick can already pass (SPEC-0060 Reed fall, correction pass); 1: y -= 0.07 until strictly
    /// below the ground less 1.25; 2: while |up.y| is above 0.001, up = normalise(0.965 up +
    /// 0.035 v) and the frame rebuild (the stalk topples toward v), else state 2 (gone).
    pub fn fall_step(&mut self, base: [f32; 3], ground: Option<f32>) {
        if self.state != 1 {
            return;
        }
        match self.fall {
            0 => {
                let start: [f32; 3] = std::array::from_fn(|k| base[k] + self.offset[k]);
                let p = self.position.get_or_insert(start);
                for k in 0..3 {
                    p[k] += 0.05 * self.velocity[k];
                }
                let p = *p;
                self.offset = std::array::from_fn(|k| p[k] - base[k]);
                if self.offset.iter().map(|c| c * c).sum::<f32>().sqrt() > 0.5 {
                    self.fall = 1;
                }
            }
            1 => {
                self.offset[1] -= 0.07;
                if ground.is_none_or(|g| base[1] + self.offset[1] < g - 1.25) {
                    self.fall = 2;
                }
            }
            _ => {
                let (u, v) = (self.up, self.velocity);
                if u[1].abs() > 0.001 {
                    self.rebuild(normalize(std::array::from_fn(|i| 0.965 * u[i] + 0.035 * v[i])));
                } else {
                    self.state = 2;
                }
            }
        }
    }
}

/// The reed drop (Behavior 9): r uniform in 0 to 100; 0 gives item 138 (25 NP), 1 to 5 item 136
/// (5 NP), 6 to 19 item 135 (1 NP), else nothing. Luck plays no part.
pub fn reed_drop(r: i32) -> Option<u16> {
    match r {
        0 => Some(138),
        1..=5 => Some(136),
        6..=19 => Some(135),
        _ => None,
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn foliage_distances_and_weights() {
        use super::Distances;
        // SPEC-0060 section 3 vector: S 80, +0x50 30, fade length 12, fade end 150, no far
        // object: O 50, W 50, F 150, S 80.
        let x = Distances::of([0.0; 4], Some([30.0, 80.0, 12.0, 150.0]), false);
        assert_eq!((x.out, x.fade, x.far, x.switch), (50.0, 50.0, 150.0, 80.0));
        // Overrides (200, 32, 50, 150): F 150, S 232, O 32, W 50.
        let o = Distances::of([200.0, 32.0, 50.0, 150.0], None, true);
        assert_eq!((o.far, o.switch, o.out, o.fade), (150.0, 232.0, 32.0, 50.0));
        // Near only: full to F - W = 100, half at 125, none at 150.
        assert_eq!(x.weights(90.0, true, false), (1.0, 0.0));
        assert_eq!(x.weights(125.0, true, false), (0.5, 0.0));
        assert_eq!(x.weights(160.0, true, false), (0.0, 0.0));
        // Both models with S 80, O 50, W 50: near only below 30, the far fading in to 80, the
        // near fading out to 130.
        let both = Distances { far: 150.0, switch: 80.0, out: 50.0, fade: 50.0 };
        assert_eq!(both.weights(20.0, true, true), (1.0, 0.0));
        assert_eq!(both.weights(55.0, true, true), (1.0, 0.5));
        assert_eq!(both.weights(105.0, true, true), (0.5, 1.0));
        assert_eq!(both.weights(140.0, true, true), (0.0, 1.0));
        assert_eq!(both.weights(10.0, false, true), (0.0, 1.0));
    }
    #[test]
    fn reed_walk_past_vectors() {
        use super::*;
        // SPEC-0060 Reed walk-past: the hero walks along +x at 0.1 a step on z = -D; step 0 is
        // the closest approach. Tilt from vertical in degrees after each step.
        let walk = |depth: f32, from: i32, to: i32| {
            let mut r = Reed::new(0.0);
            (-40..=to)
                .map(|k| {
                    r.standing_step([0.0; 3], [k as f32 * 0.1, 0.0, -depth]);
                    (k, r.up[1].clamp(-1.0, 1.0).acos().to_degrees(), r.latch)
                })
                .filter(|&(k, ..)| k >= from)
                .collect::<Vec<_>>()
        };
        let fringe = walk(1.8, -6, 10);
        let want = [3.35, 7.31, 10.96, 14.07, 16.44, 17.93, 18.43, 17.93, 16.59, 15.25, 13.88, 12.42, 10.88, 10.06, 9.31, 8.62, 7.97];
        for (&(k, t, latch), w) in fringe.iter().zip(want) {
            assert!((t - w).abs() < 0.02 && !latch, "D 1.8 step {k}: {t} (want {w})");
        }
        let deep = walk(1.6, 0, 11);
        let want = [61.70, 61.04, 59.05, 55.67, 51.92, 48.15, 44.28, 40.28, 36.16, 31.99, 27.85, 25.83];
        for (&(k, t, _), w) in deep.iter().zip(want) {
            assert!((t - w).abs() < 0.02, "D 1.6 step {k}: {t} (want {w})");
        }
        let flat = walk(1.3, -6, 16);
        assert!((flat[0].1 - 89.21).abs() < 0.02, "{:?}", flat[0]);
        assert!(flat[1..=20].iter().all(|&(_, t, latch)| (t - 90.0).abs() < 0.01 && latch), "flat and latched from step -5 to 14");
        assert!(!flat[21].2 && (flat[22].1 - 85.36).abs() < 0.02, "{:?}", &flat[21..]);
    }

    #[test]
    fn reed_bend_cut_fall_drop() {
        use super::*;
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 2e-3);
        // SPEC-0060 Reed angles vectors: draws 0.5 and -0.5 give phi = 135 degrees.
        let phi = 0.5f32.atan2(-0.5);
        let mut r = Reed::new(phi);
        assert!(near(r.forward(), [0.7071, 0.0, -0.7071]) && near(r.right, [-0.7071, 0.0, -0.7071]));
        // The hero due west at d (a = +x): 1.9 tilts 3 degrees, 1.675 gives 45 at once with the
        // rebuilt frame, 1.4 lies flat and latches (no cut while latched).
        let base = [0.0, 0.0, 0.0];
        assert!(r.standing_step(base, [-1.9, 0.0, 0.0]));
        assert!(near(r.up, [0.0526, 0.9986, 0.0]) && !r.latch);
        let mut r = Reed::new(phi);
        r.standing_step(base, [-1.675, 0.0, 0.0]);
        assert!(near(r.up, [0.7071, 0.7071, 0.0]));
        assert!(near(r.right, [-0.4082, 0.4082, -0.8165]) && near(r.forward(), [0.5774, -0.5774, -0.5774]));
        assert!(!r.standing_step(base, [-1.4, 0.0, 0.0]));
        assert!(near(r.up, [1.0, 0.0, 0.0]) && r.latch);
        // Stepping back out of contact clears the latch (that step does not spring back: it starts
        // latched); the spring-back from flat then first gives
        // up.y >= 0.999 on step 49.
        r.standing_step(base, [-2.0, 0.0, 0.0]);
        assert!(!r.latch);
        let mut n = 0;
        while r.up[1] < 0.999 {
            r.standing_step(base, [-20.0, 0.0, 0.0]);
            n += 1;
        }
        assert_eq!(n, 49);
        // The cut fall with v = +z: 11 ticks out, 18 down, 213 turning, gone about 243 after.
        let mut r = Reed::new(phi);
        assert!(r.cut([0.0, 0.3, 2.0]));
        assert!(!r.cut([1.0, 0.0, 0.0]));
        // (The spec's 11 ticks out come from the console's rounding near coordinate 1000; the
        // plain f32 sum at the origin passes 0.5 on tick 10.)
        let (mut t, mut turned) = (0, 0);
        while r.state == 1 {
            let turning = r.fall == 2;
            r.fall_step([0.0; 3], Some(0.0));
            t += 1;
            if turning && r.state == 1 {
                turned += 1;
                if turned == 1 {
                    assert!(near(r.up, [0.0, 0.9993, 0.0362]), "{:?}", r.up);
                }
            }
        }
        assert_eq!(turned, 213);
        assert!((240..=245).contains(&t), "{t}");
        // A zero launch never leaves sub-state 0.
        let mut r = Reed::new(0.0);
        r.cut([0.0, 1.0, 0.0]);
        for _ in 0..50 {
            r.fall_step([0.0; 3], Some(0.0));
        }
        assert_eq!((r.state, r.fall), (1, 0));
        // The drop roll.
        assert_eq!((reed_drop(0), reed_drop(5), reed_drop(19), reed_drop(20), reed_drop(100)), (Some(138), Some(136), Some(135), None, None));
        // SPEC-0060 Reed fall vectors: a base at x -1829.36 moving along x, or at z 100 moving
        // along z, leaves state 0 on tick 10; the example reed at z 964.97 on tick 11.
        for (base, v, ticks) in [([-1829.36, 0.0, 0.0], [1.0, 0.0, 0.0], 10), ([0.0, 0.0, 100.0], [0.0, 0.0, 1.0], 10), ([0.0, 0.0, 964.97], [0.0, 0.0, 1.0], 11)] {
            let mut r = Reed::new(0.0);
            r.cut([v[0], 0.0, v[2]]);
            let mut t = 0;
            while r.fall == 0 {
                r.fall_step(base, Some(-100.0));
                t += 1;
            }
            assert_eq!(t, ticks, "{base:?}");
        }
    }

    use super::*;

    #[test]
    fn a_hero_standing_in_a_bush_holds_it_down() {
        let mut r = crate::rng::Rng::seeded(1);
        let mut b = Bush::new(1.0, &mut r);
        let stand = |d: f32| BendHero { distance: d, contact: d < 1.925, speed: 0.0, facing: [1.0, 0.0, 0.0], base: [d, 0.0, 0.0], feet: [0.0; 3] };
        b.bend_step(false, &stand(2.0));
        assert!(b.up == UP && !b.latch, "out of reach");
        // 1.8 away: s 0.625, w 0.25, so it leans away from him by about 18 degrees.
        b.bend_step(false, &stand(1.8));
        assert!((b.up[0] - 0.3162).abs() < 1e-3 && !b.latch, "{:?}", b.up);
        // Close by it lies flat, and stays so while he stands.
        for _ in 0..50 {
            b.bend_step(false, &stand(1.2));
        }
        assert!(b.up[1].abs() < 1e-3 && b.latch, "{:?}", b.up);
        for _ in 0..200 {
            b.bend_step(false, &stand(6.0));
        }
        assert!(b.up[1] >= 0.99 && !b.latch);
    }

    /// SPEC-0060 Debris pieces, quick check: with vy 0.1 a piece is 2.05 up after 20 steps, 1.0 after 41 and 22.7 below its
    /// base after 120.
    #[test]
    fn a_cut_bushs_piece_flies_and_falls() {
        let mut r = crate::rng::Rng::seeded(3);
        let mut p = Piece { velocity: [0.0, 0.1, 0.0], ..Piece::new(1, 0, [0.0; 3], [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], &mut r) };
        let mut y = Vec::new();
        while p.step() {
            y.push(p.at[1]);
        }
        assert_eq!(y.len(), 119);
        assert!((y[19] - 2.05).abs() < 1e-3 && (y[40] - 1.0).abs() < 1e-3 && (p.at[1] + 22.7).abs() < 1e-2, "{} {} {}", y[19], y[40], p.at[1]);
        // (The right row isn't made a unit again, so it may come out a little short.)
        assert!(p.rows.iter().all(|v| (v.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 0.05), "{:?}", p.rows);
    }

    #[test]
    fn hero_bend_and_spring_back() {
        let mut r = crate::rng::Rng::seeded(1);
        let mut b = Bush::new(1.0, &mut r);
        // SPEC-0060 vector: speed 0.05 does not lean; speed 2.0 facing +X gives about
        // (0.2940, 0.9558, 0) from upright.
        let slow = BendHero { distance: 3.0, contact: true, speed: 0.05, facing: [1.0, 0.0, 0.0], base: [3.0, 0.0, 0.0], feet: [0.0; 3] };
        b.bend_step(true, &slow);
        assert_eq!(b.up, [0.0, 1.0, 0.0]);
        let walk = BendHero { speed: 2.0, ..slow };
        b.bend_step(true, &walk);
        assert!((b.up[0] - 0.2940).abs() < 1e-3 && (b.up[1] - 0.9558).abs() < 1e-3, "{:?}", b.up);
        // Key 5 beyond 5 units keeps its tilt.
        let far = BendHero { distance: 6.0, base: [6.0, 0.0, 0.0], ..walk };
        let tilted = b.up;
        b.bend_step(true, &far);
        assert_eq!(b.up, tilted);
        // Other keys spring back once the hero has gone.
        for _ in 0..200 {
            b.bend_step(false, &far);
        }
        assert!(b.up[1] >= 0.99, "{:?}", b.up);
    }

    #[test]
    fn families_and_rules() {
        assert_eq!(kind(0).unwrap().far, Some(283));
        assert!(!kind(12).unwrap().snap);
        assert_eq!(kind(33).unwrap().near, Some(262));
        assert_eq!((kind(15), kind(40)), (None, None));
        assert_eq!(probe_ceiling(&kind(5).unwrap()), Some(1.0e8));
        assert_eq!(probe_ceiling(&kind(3).unwrap()), Some(8.0));
        assert_eq!(probe_ceiling(&kind(0).unwrap()), None);
        assert_eq!(jitter(Family::Grass, false, 10.0, 2), 0.9);
        assert_eq!(jitter(Family::Bush, false, 10.0, 2), 0.0);
        assert!((jitter(Family::Bush, true, 10.0, 2) - 2.0).abs() < 1e-6);
        assert!((jitter(Family::Flowers, true, 10.0, 2) - 1.35).abs() < 1e-6);
        assert_eq!((far_distance([0.0; 4]), far_distance([200.0, 32.0, 50.0, 150.0])), (4000.0, 150.0));
        // SPEC-0006 check: pack 678 record 0's plant 1 of row 0 lies at x = -1015.50 + 1.2959.
        let k = kind(9).unwrap();
        let mut r = crate::rng::Rng::seeded(1);
        let p = place(&k, [-1015.5, -1012.81, 1320.54, 1325.01], 74.1661, 2.073, 1.2959, 0.0, [64, 64, 64, 128], &|_, _| Some((74.0, [0.0, 2.0, 0.0])), &mut r).unwrap();
        assert!((p.position[0] + 1014.2041).abs() < 1e-3 && (p.position[2] - 1322.613).abs() < 1e-3);
        assert!((0.6..=1.0).contains(&p.scale));
        assert_eq!(p.up, [0.0, 1.0, 0.0], "the normal is made unit");
        assert!(place(&k, [0.0; 4], 0.0, 0.0, 0.0, 0.0, [0; 4], &|_, _| None, &mut r).is_none());
        // Step 5 (user reports 205 and 206): a bed or a flower takes the slope's normal as its up
        // axis; a tree and a model-198 bush keep world up.
        let slope = |_: f32, _: f32| Some((10.0, [0.0, 0.8, 0.6]));
        let bed = place(&kind(14).unwrap(), [0.0, 1.0, 0.0, 1.0], 10.0, 0.0, 0.0, 0.0, [0; 4], &slope, &mut r).unwrap();
        assert!((bed.up[1] - 0.8).abs() < 1e-6 && (bed.up[2] - 0.6).abs() < 1e-6);
        let flower = place(&kind(1).unwrap(), [0.0, 1.0, 0.0, 1.0], 10.0, 0.0, 0.0, 0.0, [0; 4], &slope, &mut r).unwrap();
        assert!((flower.up[2] - 0.6).abs() < 1e-6);
        for key in [4, 5] {
            assert_eq!(place(&kind(key).unwrap(), [0.0, 1.0, 0.0, 1.0], 10.0, 0.0, 0.0, 0.0, [0; 4], &slope, &mut r).unwrap().up, [0.0, 1.0, 0.0]);
        }
    }

    /// Behavior 6: a cut shrinks the bush over 3,800 ticks, then it regrows over 600 and is
    /// grown 4,400 ticks after the cut; while regrowing with counter 450 it cannot be cut, with
    /// 451 it can; two triggers in one step cut twice.
    #[test]
    fn bush_cut_and_regrow() {
        let mut r = crate::rng::Rng::seeded(3);
        let mut b = Bush::new(0.8, &mut r);
        assert!((18..=42).contains(&b.wait));
        assert_eq!(b.step(2, false, &mut r).cuts, 2);
        assert_eq!((b.state, b.countdown, b.cut), (0, 3800, true));
        let mut ticks = 1;
        while b.state != 2 {
            b.step(0, false, &mut r);
            ticks += 1;
            if b.state == 1 && b.counter == 450 {
                assert!(!b.hittable());
                assert_eq!(b.step(1, false, &mut r).cuts, 0);
                ticks += 1;
                assert!(b.hittable());
            }
        }
        assert_eq!(ticks, 4400);
        assert_eq!(b.scale(), 0.8);
        // The sparkle on the first grown tick when the wait is 0.
        b.wait = 0;
        assert!(b.step(0, true, &mut r).sparkle);
    }

    #[test]
    fn bush_drops() {
        assert_eq!(bush_drop(196, 0, 0, true), vec![138]);
        assert_eq!(bush_drop(196, 5, 0, true), vec![136]);
        assert_eq!(bush_drop(196, 19, 0, true), vec![135]);
        assert!(bush_drop(196, 20, 0, true).is_empty());
        assert_eq!(bush_drop(262, 100, 0, true), vec![136; 4]);
        assert_eq!(bush_drop(262, 60, 24, true), vec![138; 4]);
        assert_eq!(bush_drop(277, 50, 0, true), vec![151]);
        assert!(bush_drop(277, 50, 0, false).is_empty());
        assert_eq!(bush_drop(256, 0, 0, true), vec![152]);
        assert_eq!(cut_model(262), Some(263));
    }
}
