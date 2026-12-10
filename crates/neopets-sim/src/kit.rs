//! Building kits (docs/EDITOR-ROADMAP.md part 56; this build's own, no spec covers it): the disc worlds' walls,
//! floors, roofs, fences and stairs, and their rocks and boulders (the user's report 395, "I want a rock/bounder tab"),
//! found by their shapes and gathered into a kit for each world, and the snapping that clicks kit pieces together in
//! the level editor (rocks don't snap).
//!
//! The disc names none of its scenery or placed objects by what they are (a placed object is a world's object by
//! number, a piece of scenery a connected run of one material's triangles), so a piece's kind is read from its
//! triangles: how big its box is each way, how much of its surface faces up or down, sideways or slopes, how much of
//! its box it fills seen from above and from the front, and how its flat parts stand one over another (`surface`,
//! `classify`). The rules and their numbers are this build's own
//! grouping, not the game's: a piece can be called a wall that the game's artists didn't think of as one.
//!
//! A kit piece's snap points are its box's corners, the middles of its bottom's and top's edges and the middles of its
//! bottom and top (`snap_points`); one moved near another kit piece is moved on so that its nearest point meets the
//! other's (`snap_offset`).

/// A point or a size (x, y, z), y up.
pub type Vec3 = [f32; 3];

/// What a kit piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KitKind {
    Wall,
    Floor,
    Roof,
    Fence,
    Stairs,
    /// A rock or a boulder (report 395).
    Rock,
}

impl KitKind {
    pub const ALL: [KitKind; 6] = [KitKind::Wall, KitKind::Floor, KitKind::Roof, KitKind::Fence, KitKind::Stairs, KitKind::Rock];

    /// Its word in the catalogue and the scripts.
    pub fn word(self) -> &'static str {
        match self {
            KitKind::Wall => "wall",
            KitKind::Floor => "floor",
            KitKind::Roof => "roof",
            KitKind::Fence => "fence",
            KitKind::Stairs => "stairs",
            KitKind::Rock => "rock",
        }
    }

    pub fn from_word(w: &str) -> Option<KitKind> {
        let w = w.to_lowercase();
        let w = w.trim_end_matches('s');
        KitKind::ALL.into_iter().find(|k| k.word().trim_end_matches('s') == w)
    }

    /// Its folder's name in the editor's Project panel.
    pub fn folder(self) -> &'static str {
        match self {
            KitKind::Wall => "Walls",
            KitKind::Floor => "Floors",
            KitKind::Roof => "Roofs",
            KitKind::Fence => "Fences",
            KitKind::Stairs => "Stairs",
            KitKind::Rock => "Rocks",
        }
    }

    /// Whether a piece of this kind snaps to the kit pieces near it (rocks lie where they are put).
    pub fn snaps(self) -> bool {
        self != KitKind::Rock
    }

    /// Its name on a tile ("Wall").
    pub fn name(self) -> &'static str {
        match self {
            KitKind::Wall => "Wall",
            KitKind::Floor => "Floor",
            KitKind::Roof => "Roof",
            KitKind::Fence => "Fence",
            KitKind::Stairs => "Stairs",
            KitKind::Rock => "Rock",
        }
    }
}

/// The sizes a kit piece may have: its longest way across at least `LEAST_ACROSS` and at most `MOST_ACROSS`, at most
/// `MOST_HIGH` high (bigger is the land, a cliff or a whole building, not a piece to build with).
pub const LEAST_ACROSS: f32 = 1.5;
pub const MOST_ACROSS: f32 = 80.0;
pub const MOST_HIGH: f32 = 30.0;
/// A wall is at least this high (the hero is 3.5 tall: lower, it is a fence or a low wall he can't walk through), at
/// least this thick (a flat sheet with no back is a picture on a wall, not one to build with), at least this share of
/// its height long (narrower, it is a post or a pillar), and its faces fill at least `FILLED` of its box's side (a
/// beam set across a box, a frame, an arch fill less); floors and roofs cover as much of their box seen from above.
/// `COVER_GRID` points each way measure it.
pub const WALL_LOW: f32 = 2.5;
pub const WALL_THICK: f32 = 0.15;
pub const WALL_LONG: f32 = 0.4;
pub const FILLED: f32 = 0.75;
pub const COVER_GRID: usize = 16;
/// A fence is at least this high.
pub const FENCE_LOW: f32 = 0.6;
/// A floor is at most this thick, or this share of its narrower way across, and at least `FLOOR_LEAST` (a sheet with
/// no thickness is a rug or a shadow drawn on the ground).
pub const FLOOR_THICK: (f32, f32) = (0.6, 0.06);
pub const FLOOR_LEAST: f32 = 0.1;
/// The rise of one step of stairs, the least number of steps, and the longest way across a flight (wider, terraced
/// land).
pub const STEP_RISE: (f32, f32) = (0.1, 1.2);
pub const LEAST_STEPS: usize = 3;
pub const STAIRS_LONG: f32 = 24.0;
/// A rock (report 395) is at least `ROCK_LOW` high and at most `ROCK_ACROSS` across, at least `ROCK_TALL` of its width
/// high (lower and wider, it is a mound or a hill) and at most `ROCK_TALL.1` of it (taller, a pillar, a spire, a
/// crystal or a stump),
/// about as deep as it is wide (`ROCK_ROUND`: a long ridge is a wall of rock or a cliff's edge), and at least
/// `ROCK_FOOT` as wide at its foot (`Surface::foot`: an upturned cone, a bowl or a tree's crown is narrow there).
pub const ROCK_LOW: f32 = 0.6;
pub const ROCK_ACROSS: f32 = 30.0;
pub const ROCK_TALL: (f32, f32) = (0.4, 1.25);
pub const ROCK_ROUND: f32 = 0.4;
pub const ROCK_FOOT: f32 = 0.5;
/// The share of a rock's surface that stands upright: at least `ROCK_SIDE.0` (a smooth mound, a bush's skirt or a
/// tree's tier slopes all round with nothing steep), at most `ROCK_SIDE.1` (a block's or a barrel's sides).
pub const ROCK_SIDE: (f32, f32) = (0.08, 0.45);
/// A rock's picture (`Look`, `rock_look`): at most `ROCK_CLEAR` of it see-through (leaves are cut out), its colour at
/// most `ROCK_BRIGHT` bright (a white painted post) and at most `ROCK_GREY` coloured (the share its strongest colour
/// has over its weakest: a straw stack's yellow, a bush's green), and not green over both other colours.
pub const ROCK_CLEAR: f32 = 0.02;
pub const ROCK_BRIGHT: f32 = 0.75;
pub const ROCK_GREY: f32 = 0.55;
/// How near (in units) a kit piece's snap point must come to another's for it to snap.
pub const SNAP_REACH: f32 = 1.25;
/// The most pieces of one kind a kit keeps (the most copied in its world first).
pub const KIT_EACH: usize = 12;

/// A mesh's surface, as `classify` reads it: its box's size; its area, and how much of it lies flat (facing up or down
/// within about 25 degrees), stands upright (within about 17 degrees) or slopes between; how much of the upright area
/// faces along the box's thinner way across (a wall's two faces); the share of the sloping area that lies in its four
/// main directions (a roof's planes; a hill's or a rock's slopes face every way); the share of its box it covers seen
/// from above (`cover`: a floor's or a roof's whole box, a frame's little of it) and seen from the front, across its
/// longer way (`fills`: a wall's whole face, an arch's, a beam's or a frame's little of it); and the flat area's
/// levels, each with its height over the box's bottom, its area and its middle (x, z).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Surface {
    pub size: Vec3,
    pub area: f32,
    pub flat: f32,
    pub side: f32,
    pub slope: f32,
    pub facing: f32,
    pub planes: f32,
    pub cover: f32,
    pub fills: f32,
    pub levels: Vec<(f32, f32, [f32; 2])>,
    /// How wide it is at its foot (report 395): the share of its box's width and of its depth (the less of the two)
    /// that its corners in the lowest quarter of its height span (a rock or a mound sits on a wide foot; a cone on
    /// its point, a bowl or a tree's crown on a narrow one).
    pub foot: f32,
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: Vec3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// The surface of the triangles `tris` (corners by number in `positions`; a corner out of range leaves its triangle
/// out). Which way a triangle faces is taken without its sign (the disc's strips turn both ways).
pub fn surface(positions: &[Vec3], tris: impl IntoIterator<Item = [usize; 3]>) -> Surface {
    let tris: Vec<[Vec3; 3]> = tris.into_iter().filter_map(|t| Some([*positions.get(t[0])?, *positions.get(t[1])?, *positions.get(t[2])?])).collect();
    let mut s = Surface::default();
    if tris.is_empty() {
        return s;
    }
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in tris.iter().flatten() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    s.size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    // The thinner way across (x or z).
    let thin = if s.size[0] <= s.size[2] { 0 } else { 2 };
    // Flat triangles by height (to 0.06), the sloping area by direction round (10-degree steps).
    let mut flats: Vec<(f32, f32, [f32; 2])> = Vec::new();
    let mut ways = [0.0f32; 36];
    for [a, b, c] in &tris {
        let n = cross(sub(*b, *a), sub(*c, *a));
        let twice = length(n);
        if twice < 1e-9 {
            continue;
        }
        let area = twice / 2.0;
        let ny = (n[1] / twice).abs();
        s.area += area;
        if ny >= 0.9 {
            s.flat += area;
            let y = (a[1] + b[1] + c[1]) / 3.0 - lo[1];
            flats.push((y, area, [(a[0] + b[0] + c[0]) / 3.0, (a[2] + b[2] + c[2]) / 3.0]));
        } else if ny <= 0.3 {
            s.side += area;
            if (n[thin] / twice).abs() >= 0.8 {
                s.facing += area;
            }
        } else {
            s.slope += area;
            // Its way round, its sign taken so that it faces up.
            let (x, z) = if n[1] < 0.0 { (-n[0], -n[2]) } else { (n[0], n[2]) };
            let k = ((z.atan2(x).to_degrees() + 360.0) % 360.0 / 10.0) as usize;
            ways[k.min(35)] += area;
        }
    }
    if s.slope > 0.0 {
        // The four biggest directions, each with its neighbours either side (a plane's normals spread a little).
        let mut taken = [false; 36];
        let mut held = 0.0;
        for _ in 0..4 {
            let Some(k) = (0..36).filter(|&k| !taken[k]).max_by(|&a, &b| ways[a].total_cmp(&ways[b])) else { break };
            for d in [35, 0, 1] {
                let j = (k + d) % 36;
                if !taken[j] {
                    taken[j] = true;
                    held += ways[j];
                }
            }
        }
        s.planes = held / s.slope;
    }
    s.cover = covered(&tris, [0, 2], lo, s.size);
    let (mut flo, mut fhi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in tris.iter().flatten().filter(|p| p[1] <= lo[1] + 0.25 * s.size[1]) {
        for (k, a) in [0, 2].into_iter().enumerate() {
            flo[k] = flo[k].min(p[a]);
            fhi[k] = fhi[k].max(p[a]);
        }
    }
    s.foot = [0, 1].map(|k| if s.size[2 * k] > 1e-6 { (fhi[k] - flo[k]).max(0.0) / s.size[2 * k] } else { 1.0 }).into_iter().fold(1.0, f32::min);
    s.fills = covered(&tris, [2 - thin, 1], lo, s.size);
    flats.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (y, area, m) in flats {
        match s.levels.last_mut() {
            Some(l) if y - l.0 < 0.06 => {
                let w = l.1 + area;
                l.2 = [(l.2[0] * l.1 + m[0] * area) / w, (l.2[1] * l.1 + m[1] * area) / w];
                l.0 = (l.0 * l.1 + y * area) / w;
                l.1 = w;
            }
            _ => s.levels.push((y, area, m)),
        }
    }
    s
}

/// The share of a box's side (its axes `ax`, the box from `lo`, `size` across) the triangles cover, seen straight on:
/// of a grid of `COVER_GRID` by `COVER_GRID` points over it, those under a triangle.
fn covered(tris: &[[Vec3; 3]], ax: [usize; 2], lo: Vec3, size: Vec3) -> f32 {
    const N: usize = COVER_GRID;
    let scale = [0, 1].map(|k| N as f32 / size[ax[k]].max(1e-6));
    let mut hit = vec![false; N * N];
    for t in tris {
        let p = t.map(|q| [(q[ax[0]] - lo[ax[0]]) * scale[0], (q[ax[1]] - lo[ax[1]]) * scale[1]]);
        let d = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
        if d.abs() < 1e-6 {
            continue;
        }
        let span = |k: usize| {
            let (a, b) = (p[0][k].min(p[1][k]).min(p[2][k]), p[0][k].max(p[1][k]).max(p[2][k]));
            ((a - 0.5).ceil().max(0.0) as usize, ((b - 0.5).floor() + 1.0).clamp(0.0, N as f32) as usize)
        };
        let ((u0, u1), (v0, v1)) = (span(0), span(1));
        for i in u0..u1 {
            for j in v0..v1 {
                let c = [i as f32 + 0.5, j as f32 + 0.5];
                let w = |a: [f32; 2], b: [f32; 2]| ((a[0] - c[0]) * (b[1] - c[1]) - (a[1] - c[1]) * (b[0] - c[0])) / d;
                if w(p[1], p[2]) >= -1e-4 && w(p[2], p[0]) >= -1e-4 && w(p[0], p[1]) >= -1e-4 {
                    hit[i * N + j] = true;
                }
            }
        }
    }
    hit.iter().filter(|h| **h).count() as f32 / (N * N) as f32
}

/// Whether the flat levels climb as a flight of stairs: at least `LEAST_STEPS` treads over the bottom, each rising
/// `STEP_RISE` over the one below (the biggest rise at most twice and a bit the smallest), the biggest at most four
/// times the smallest, their middles going on one way (each further along it than the one below) across at least
/// half the piece that way.
fn stairs(s: &Surface) -> bool {
    let least = s.flat * 0.03;
    let treads: Vec<&(f32, f32, [f32; 2])> = s.levels.iter().filter(|l| l.0 > 0.05 && l.1 >= least).collect();
    if treads.len() < LEAST_STEPS {
        return false;
    }
    let (small_tread, big_tread) = treads.iter().fold((f32::MAX, 0.0f32), |(a, b), t| (a.min(t.1), b.max(t.1)));
    if big_tread > 4.0 * small_tread {
        return false;
    }
    let rises: Vec<f32> = treads.windows(2).map(|w| w[1].0 - w[0].0).collect();
    let (small, big) = rises.iter().fold((f32::MAX, 0.0f32), |(a, b), &r| (a.min(r), b.max(r)));
    if small < STEP_RISE.0 || big > STEP_RISE.1 || big > small * 2.2 {
        return false;
    }
    let (first, last) = (treads[0].2, treads[treads.len() - 1].2);
    let way = [last[0] - first[0], last[1] - first[1]];
    let run = (way[0] * way[0] + way[1] * way[1]).sqrt();
    // The piece's extent along the way the treads go.
    let extent = (way[0] / run.max(1e-6)).abs() * s.size[0] + (way[1] / run.max(1e-6)).abs() * s.size[2];
    if run < 0.15 * (treads.len() - 1) as f32 || run < 0.5 * extent {
        return false;
    }
    let along = |m: [f32; 2]| ((m[0] - first[0]) * way[0] + (m[1] - first[1]) * way[1]) / run;
    treads.windows(2).all(|w| along(w[1].2) > along(w[0].2) + 0.05)
}

/// What a piece's picture looks like (report 395; this build's own measure, for telling a rock's stone from a bush's
/// leaves or a painted post): the share of its texels that are see-through (`clear`: a leaf's cut-outs), its other
/// texels' mean colour (0 to 1 each), and how much their brightness changes from one texel to the next (`grain`: a
/// rock's grain is rough; a plain painted colour changes little).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub clear: f32,
    pub colour: [f32; 3],
    pub grain: f32,
}

/// The look of a picture `width` texels wide, its texels as red, green, blue and alpha bytes (alpha below 128 is
/// see-through).
pub fn look(width: usize, rgba: &[u8]) -> Look {
    let n = rgba.len() / 4;
    if width == 0 || n == 0 {
        return Look::default();
    }
    let solid = |i: usize| rgba[4 * i + 3] >= 128;
    let bright = |i: usize| (0.299 * rgba[4 * i] as f32 + 0.587 * rgba[4 * i + 1] as f32 + 0.114 * rgba[4 * i + 2] as f32) / 255.0;
    let (mut clear, mut sum, mut grain, mut pairs) = (0usize, [0.0f32; 3], 0.0f32, 0usize);
    for i in 0..n {
        if !solid(i) {
            clear += 1;
            continue;
        }
        for k in 0..3 {
            sum[k] += rgba[4 * i + k] as f32 / 255.0;
        }
        if (i + 1) % width != 0 && i + 1 < n && solid(i + 1) {
            grain += (bright(i + 1) - bright(i)).abs();
            pairs += 1;
        }
    }
    let solid_n = (n - clear).max(1) as f32;
    Look { clear: clear as f32 / n as f32, colour: sum.map(|c| c / solid_n), grain: grain / pairs.max(1) as f32 }
}

/// Whether a picture can be a rock's (report 395): stone-like, opaque and greyish (see `ROCK_CLEAR`).
pub fn rock_look(l: &Look) -> bool {
    let [r, g, b] = l.colour;
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let bright = 0.299 * r + 0.587 * g + 0.114 * b;
    l.clear <= ROCK_CLEAR && bright <= ROCK_BRIGHT && (hi - lo) <= ROCK_GREY * hi.max(1e-6) && !(g > 1.1 * r && g > 1.1 * b)
}

/// `classify`, with a rock kept only when its picture looks like one (`rock_look`).
pub fn classify_look(s: &Surface, l: &Look) -> Option<KitKind> {
    classify(s).filter(|&k| k != KitKind::Rock || rock_look(l))
}

/// What kind of kit piece a surface is, if any (this build's own rules: see the module's words).
pub fn classify(s: &Surface) -> Option<KitKind> {
    let [x, h, z] = s.size;
    let (thin, long) = (x.min(z), x.max(z));
    if s.area < 1.0 || !(LEAST_ACROSS..=MOST_ACROSS).contains(&long) || h > MOST_HIGH {
        return None;
    }
    if h >= 0.3 && long <= STAIRS_LONG && s.flat >= 0.25 * s.area && stairs(s) {
        return Some(KitKind::Stairs);
    }
    // Floors and roofs cover their box seen from above (a frame doesn't); a roof stands on little upright (its gable
    // ends at most: a pillar's capital or a chimney's cap has sides all round).
    if thin >= 2.0 && (FLOOR_LEAST..=FLOOR_THICK.0.max(FLOOR_THICK.1 * thin)).contains(&h) && s.flat >= 0.6 * s.area && s.cover >= FILLED {
        return Some(KitKind::Floor);
    }
    if thin >= 2.0 && h >= 0.75 && h <= long && s.slope >= 0.45 * s.area && s.planes >= 0.7 && s.side <= 0.3 * s.area && s.cover >= FILLED {
        return Some(KitKind::Roof);
    }
    if h >= WALL_LOW && long >= 2.0f32.max(WALL_LONG * h) && (WALL_THICK..=1.2f32.max(0.25 * long)).contains(&thin) && s.side >= 0.6 * s.area && s.facing >= 0.6 * s.side && s.fills >= FILLED {
        return Some(KitKind::Wall);
    }
    if (FENCE_LOW..WALL_LOW).contains(&h) && long >= 2.5 && thin <= 1.0f32.max(0.3 * long) && s.side >= 0.4 * s.area {
        return Some(KitKind::Fence);
    }
    // A rock or a boulder (report 395): a lump, mostly sloping, its slopes facing every way (a roof's lie in a few
    // planes), little of it flat or upright (a block's or a barrel's sides), and solid-looking seen from above.
    if h >= ROCK_LOW
        && long <= ROCK_ACROSS
        && (ROCK_TALL.0 * long..=ROCK_TALL.1 * long).contains(&h)
        && thin >= ROCK_ROUND * long
        && s.slope >= 0.45 * s.area
        && s.flat <= 0.3 * s.area
        && (ROCK_SIDE.0 * s.area..=ROCK_SIDE.1 * s.area).contains(&s.side)
        && s.planes < 0.7
        && s.cover >= 0.5
        && s.foot >= ROCK_FOOT
    {
        return Some(KitKind::Rock);
    }
    None
}

/// A world point under a column-major 4x4 matrix (a place's, `level_edit::Place::matrix`).
fn transform(m: &[f32; 16], p: Vec3) -> Vec3 {
    [0, 1, 2].map(|k| m[k] * p[0] + m[4 + k] * p[1] + m[8 + k] * p[2] + m[12 + k])
}

/// A kit piece's snap points: the corners of its box (`lo` to `hi` in its own frame), the middles of its bottom's and
/// top's edges, and the middles of its bottom and top, where its place's matrix `m` puts them.
pub fn snap_points(m: &[f32; 16], lo: Vec3, hi: Vec3) -> Vec<Vec3> {
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[2] + hi[2]) / 2.0];
    let mut v = Vec::with_capacity(18);
    for y in [lo[1], hi[1]] {
        for (x, z) in [(lo[0], lo[2]), (hi[0], lo[2]), (lo[0], hi[2]), (hi[0], hi[2])] {
            v.push([x, y, z]);
        }
        for (x, z) in [(mid[0], lo[2]), (mid[0], hi[2]), (lo[0], mid[1]), (hi[0], mid[1])] {
            v.push([x, y, z]);
        }
        v.push([mid[0], y, mid[1]]);
    }
    v.into_iter().map(|p| transform(m, p)).collect()
}

/// The move that makes the nearest of `moving`'s points meet one of `others` (the closest pair), when they are within
/// `reach` of each other; None when none is.
pub fn snap_offset(moving: &[Vec3], others: &[Vec3], reach: f32) -> Option<Vec3> {
    let mut best: Option<(f32, Vec3)> = None;
    for p in moving {
        for q in others {
            let d = sub(*q, *p);
            let l = length(d);
            if l <= reach && best.is_none_or(|(b, _)| l < b) {
                best = Some((l, d));
            }
        }
    }
    best.map(|(_, d)| d)
}

/// One piece found in a world (`gather`'s input): its kind, its size, what it looks like (a number the same for
/// copies of one piece: its texture and triangle count, say), the thing to place and how many times the world draws it
/// there (an instanced mesh's copies).
#[derive(Clone, Debug, PartialEq)]
pub struct Found<T> {
    pub kind: KitKind,
    pub size: Vec3,
    pub look: u64,
    pub thing: T,
    pub copies: usize,
}

/// A kit's piece: its kind, size, the thing to place (the first copy found) and how many copies of it the world has.
#[derive(Clone, Debug, PartialEq)]
pub struct KitPiece<T> {
    pub kind: KitKind,
    pub size: Vec3,
    pub thing: T,
    pub copies: usize,
}

/// A world's kit from the pieces found in it: copies of one piece (the same kind and look, and the same size to a
/// tenth) taken once and counted; of each kind the most copied first (then the biggest), at most `KIT_EACH`.
pub fn gather<T>(found: Vec<Found<T>>) -> Vec<KitPiece<T>> {
    let key = |f: &Found<T>| (f.kind, f.look, f.size.map(|v| (v * 10.0).round() as i64));
    let mut out: Vec<(KitPiece<T>, (KitKind, u64, [i64; 3]))> = Vec::new();
    for f in found {
        let k = key(&f);
        match out.iter_mut().find(|(_, x)| *x == k) {
            Some((p, _)) => p.copies += f.copies.max(1),
            None => out.push((KitPiece { kind: f.kind, size: f.size, thing: f.thing, copies: f.copies.max(1) }, k)),
        }
    }
    let mut out: Vec<KitPiece<T>> = out.into_iter().map(|(p, _)| p).collect();
    let volume = |p: &KitPiece<T>| p.size[0] * p.size[1].max(0.1) * p.size[2];
    out.sort_by(|a, b| a.kind.cmp(&b.kind).then(b.copies.cmp(&a.copies)).then(volume(b).total_cmp(&volume(a))));
    let mut each = std::collections::HashMap::new();
    out.retain(|p| {
        let n = each.entry(p.kind).or_insert(0usize);
        *n += 1;
        *n <= KIT_EACH
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box's 12 triangles (both ways round on alternate faces, as strips give them).
    fn cube(lo: Vec3, hi: Vec3, out: &mut Vec<Vec3>, tris: &mut Vec<[usize; 3]>) {
        let c = |i: usize| [if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }];
        let base = out.len();
        out.extend((0..8).map(c));
        for f in [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]] {
            tris.push([base + f[0], base + f[1], base + f[2]]);
            tris.push([base + f[0], base + f[2], base + f[3]]);
        }
    }

    fn kind_of(boxes: &[(Vec3, Vec3)]) -> Option<KitKind> {
        let (mut p, mut t) = (Vec::new(), Vec::new());
        for (lo, hi) in boxes {
            cube(*lo, *hi, &mut p, &mut t);
        }
        classify(&surface(&p, t))
    }

    #[test]
    fn walls_floors_and_fences_by_their_boxes() {
        assert_eq!(kind_of(&[([0.0; 3], [8.0, 5.0, 0.5])]), Some(KitKind::Wall));
        assert_eq!(kind_of(&[([0.0; 3], [0.4, 6.0, 10.0])]), Some(KitKind::Wall));
        assert_eq!(kind_of(&[([0.0; 3], [8.0, 0.3, 8.0])]), Some(KitKind::Floor));
        // A fence: two posts and two rails.
        let fence = [([0.0, 0.0, 0.0], [0.3, 1.5, 0.3]), ([5.7, 0.0, 0.0], [6.0, 1.5, 0.3]), ([0.0, 0.5, 0.1], [6.0, 0.6, 0.2]), ([0.0, 1.2, 0.1], [6.0, 1.3, 0.2])];
        assert_eq!(kind_of(&fence), Some(KitKind::Fence));
        // A block, a tower, a sliver and a sheet with no back (a picture on a wall) are none.
        assert_eq!(kind_of(&[([0.0; 3], [4.0, 4.0, 4.0])]), None);
        let sheet = vec![[0.0, 0.0, 0.0], [8.0, 0.0, 0.0], [8.0, 5.0, 0.0], [0.0, 5.0, 0.0]];
        assert_eq!(classify(&surface(&sheet, [[0, 1, 2], [0, 2, 3]])), None);
        // A beam across a wall's box: a wall's thickness, but its faces fill little of the box.
        let beam = [([0.0, 0.0, 0.0], [1.0, 1.0, 0.3]), ([1.0, 1.0, 0.0], [2.0, 2.0, 0.3]), ([2.0, 2.0, 0.0], [3.0, 3.0, 0.3]), ([3.0, 3.0, 0.0], [4.0, 4.0, 0.3])];
        assert_eq!(kind_of(&beam), None);
        // An arch: two piers and a lintel, the opening under it most of the box's face.
        let arch = [([0.0; 3], [1.5, 5.0, 0.5]), ([6.5, 0.0, 0.0], [8.0, 5.0, 0.5]), ([1.5, 4.0, 0.0], [6.5, 5.0, 0.5])];
        assert_eq!(kind_of(&arch), None);
        // A square frame lying flat covers little of its box: not a floor.
        let frame = [([0.0; 3], [6.0, 0.3, 0.5]), ([0.0, 0.0, 5.5], [6.0, 0.3, 6.0]), ([0.0; 3], [0.5, 0.3, 6.0]), ([5.5, 0.0, 0.0], [6.0, 0.3, 6.0])];
        assert_eq!(kind_of(&frame), None);
        // A post (as thin as a wall, but narrow for its height) and a rug (a floor with no thickness) are none.
        assert_eq!(kind_of(&[([0.0; 3], [2.0, 7.0, 0.7])]), None);
        let rug = vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 0.0, 3.0], [0.0, 0.0, 3.0]];
        assert_eq!(classify(&surface(&rug, [[0, 1, 2], [0, 2, 3]])), None);
        assert_eq!(kind_of(&[([0.0; 3], [1.0, 12.0, 1.0])]), None);
        assert_eq!(kind_of(&[([0.0; 3], [0.5, 0.5, 0.5])]), None);
        // The land: too wide.
        assert_eq!(kind_of(&[([0.0; 3], [200.0, 0.3, 200.0])]), None);
    }

    #[test]
    fn stairs_climb_and_a_flat_stack_does_not() {
        // Five steps 0.4 high and 1 deep, each a block from the ground up.
        let steps: Vec<(Vec3, Vec3)> = (0..5).map(|k| ([0.0, 0.0, k as f32], [4.0, 0.4 * (k + 1) as f32, k as f32 + 1.0])).collect();
        assert_eq!(kind_of(&steps), Some(KitKind::Stairs));
        // Slabs stacked straight up (a shelf): their middles don't go on, so not stairs.
        let shelf: Vec<(Vec3, Vec3)> = (0..4).map(|k| ([0.0, k as f32 * 0.8, 0.0], [4.0, k as f32 * 0.8 + 0.1, 3.0])).collect();
        assert_ne!(kind_of(&shelf), Some(KitKind::Stairs));
        // Terraced land, its levels going one way but wide and of every size: not stairs.
        let land = [([0.0, 0.0, 0.0], [60.0, 0.5, 20.0]), ([0.0, 0.0, 20.0], [60.0, 1.0, 22.0]), ([0.0, 0.0, 22.0], [60.0, 1.5, 50.0])];
        assert_ne!(kind_of(&land), Some(KitKind::Stairs));
        // A wide, shallow flight (three steps 10 wide and 1 deep) is stairs; its run is across its depth.
        let wide: Vec<(Vec3, Vec3)> = (0..3).map(|k| ([0.0, 0.0, k as f32], [10.0, 0.3 * (k + 1) as f32, k as f32 + 1.0])).collect();
        assert_eq!(kind_of(&wide), Some(KitKind::Stairs));
    }

    #[test]
    fn a_pitched_roof_is_a_roof_and_a_bumpy_hill_is_not() {
        // Two planes meeting at a ridge along x, 10 long and 8 across, 3 high.
        let p = vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 3.0, 4.0], [0.0, 3.0, 4.0], [10.0, 0.0, 8.0], [0.0, 0.0, 8.0]];
        let t = vec![[0, 1, 2], [0, 2, 3], [3, 2, 4], [3, 4, 5]];
        assert_eq!(classify(&surface(&p, t)), Some(KitKind::Roof));
        // The same with gable ends (upright triangles at either end of the ridge) is still a roof.
        let t = vec![[0, 1, 2], [0, 2, 3], [3, 2, 4], [3, 4, 5], [0, 3, 5], [1, 2, 4]];
        assert_eq!(classify(&surface(&p, t)), Some(KitKind::Roof));
        // A pillar's capital: sloping sides over an upright band all round, and a flat top.
        let mut p = vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 0.0, 3.0], [0.0, 0.0, 3.0], [0.0, 0.8, 0.0], [3.0, 0.8, 0.0], [3.0, 0.8, 3.0], [0.0, 0.8, 3.0]];
        p.extend([[0.6, 1.8, 0.6], [2.4, 1.8, 0.6], [2.4, 1.8, 2.4], [0.6, 1.8, 2.4]]);
        let mut t = vec![[8, 9, 10], [8, 10, 11]];
        for k in 0..4 {
            let (a, b) = (k, (k + 1) % 4);
            t.extend([[a, b, b + 4], [a, b + 4, a + 4], [a + 4, b + 4, b + 8], [a + 4, b + 8, a + 8]]);
        }
        assert_eq!(classify(&surface(&p, t)), None);
        // A cone of 24 faces: its slopes face every way.
        let mut p = vec![[0.0, 4.0, 0.0]];
        let mut t = Vec::new();
        for k in 0..24 {
            let a = k as f32 / 24.0 * std::f32::consts::TAU;
            p.push([6.0 * a.cos(), 0.0, 6.0 * a.sin()]);
            t.push([0, 1 + k, 1 + (k + 1) % 24]);
        }
        assert_eq!(classify(&surface(&p, t)), None);
    }

    /// A lump: a sphere of `rings` x `round` faces, `w` wide, `h` high and `d` deep, its points pushed in and out a
    /// little (a rock's knobbly sides).
    fn lump(w: f32, h: f32, d: f32, rings: usize, round: usize) -> Option<KitKind> {
        let mut p = Vec::new();
        for i in 0..=rings {
            let lat = std::f32::consts::PI * (i as f32 / rings as f32 - 0.5);
            for j in 0..round {
                let lon = std::f32::consts::TAU * j as f32 / round as f32;
                let bump = 1.0 + 0.08 * ((i * 7 + j * 3) % 5) as f32 / 4.0;
                p.push([0.5 * w * bump * lat.cos() * lon.cos(), 0.5 * h * (1.0 + lat.sin()), 0.5 * d * bump * lat.cos() * lon.sin()]);
            }
        }
        let mut t = Vec::new();
        for i in 0..rings {
            for j in 0..round {
                let (a, b) = (i * round + j, i * round + (j + 1) % round);
                t.extend([[a, b, b + round], [a, b + round, a + round]]);
            }
        }
        classify(&surface(&p, t))
    }

    /// Report 395: rocks and boulders, by their lumpy shapes.
    #[test]
    fn rocks_are_lumps_and_hills_blocks_and_barrels_are_not() {
        // A boulder 4 wide, 3 high and 3.5 deep, and a big rock 12 by 6 by 9.
        assert_eq!(lump(4.0, 3.0, 3.5, 8, 12), Some(KitKind::Rock));
        assert_eq!(lump(12.0, 6.0, 9.0, 10, 16), Some(KitKind::Rock));
        // A pebble too small to build with, a low mound (a hill), a long ridge (the roof rule may take it), a spire and
        // a crystal half as tall again as it is wide are not rocks.
        for (w, h, d) in [(1.0, 0.5, 1.0), (12.0, 2.0, 12.0), (20.0, 4.0, 3.0), (3.0, 9.0, 3.0), (2.6, 4.0, 2.6)] {
            assert_ne!(lump(w, h, d, 8, 12), Some(KitKind::Rock), "{w} x {h} x {d}");
        }
        // A block (its sides upright, its top flat) and a barrel (a cylinder) are not.
        assert_eq!(kind_of(&[([0.0; 3], [4.0, 4.0, 4.0])]), None);
        let mut p = Vec::new();
        let mut t = Vec::new();
        for k in 0..16 {
            let a = k as f32 / 16.0 * std::f32::consts::TAU;
            p.push([1.5 * a.cos(), 0.0, 1.5 * a.sin()]);
            p.push([1.5 * a.cos(), 3.0, 1.5 * a.sin()]);
        }
        for k in 0..16 {
            let (a, b) = (2 * k, 2 * ((k + 1) % 16));
            t.extend([[a, b, b + 1], [a, b + 1, a + 1]]);
        }
        assert_eq!(classify(&surface(&p, t)), None);
        // An upturned cone (a bowl, a tree's crown on its trunk) stands on its point: not a rock.
        let mut p = vec![[0.0, 0.0, 0.0]];
        let mut t = Vec::new();
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            p.push([2.0 * a.cos(), 3.0, 2.0 * a.sin()]);
            t.push([0, 1 + k, 1 + (k + 1) % 12]);
        }
        let s = surface(&p, t);
        assert!(s.foot < 0.1, "{}", s.foot);
        assert_ne!(classify(&s), Some(KitKind::Rock));
        // The same cone standing on its foot (a bush's skirt, a tree's tier) slopes all round with nothing upright.
        let mut p = vec![[0.0, 3.0, 0.0]];
        let mut t = Vec::new();
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            p.push([2.0 * a.cos(), 0.0, 2.0 * a.sin()]);
            t.push([0, 1 + k, 1 + (k + 1) % 12]);
        }
        let s = surface(&p, t);
        assert!(s.foot > 0.9 && s.side == 0.0, "{s:?}");
        assert_ne!(classify(&s), Some(KitKind::Rock));
        // Rocks lie where they are put; the rest snap.
        assert!(!KitKind::Rock.snaps() && KitKind::Wall.snaps());
        assert_eq!(KitKind::from_word("rocks"), Some(KitKind::Rock));
    }

    #[test]
    fn a_rock_looks_like_stone() {
        // A grey-brown stone picture with some grain, opaque.
        let stone: Vec<u8> = (0..64).flat_map(|i| {
            let v = 110 + (i * 37 % 23) as u8;
            [v, v - 8, v - 20, 255]
        }).collect();
        let l = look(8, &stone);
        assert_eq!(l.clear, 0.0);
        assert!(l.grain > 0.0 && rock_look(&l), "{l:?}");
        // Leaves (cut out), a bush's green, a straw stack's yellow and a white post are not stone.
        let leaves: Vec<u8> = (0..64).flat_map(|i| [90, 100, 80, if i % 3 == 0 { 0 } else { 255 }]).collect();
        assert!(!rock_look(&look(8, &leaves)));
        assert!(!rock_look(&look(1, &[60, 110, 50, 255])));
        assert!(!rock_look(&look(1, &[160, 150, 60, 255])));
        assert!(!rock_look(&look(1, &[215, 215, 210, 255])));
        // The lump is kept as a rock only with a stone picture.
        let mut p = Vec::new();
        for i in 0..=8 {
            let lat = std::f32::consts::PI * (i as f32 / 8.0 - 0.5);
            for j in 0..12 {
                let lon = std::f32::consts::TAU * j as f32 / 12.0;
                p.push([2.0 * lat.cos() * lon.cos(), 1.5 * (1.0 + lat.sin()), 1.75 * lat.cos() * lon.sin()]);
            }
        }
        let mut t = Vec::new();
        for i in 0..8 {
            for j in 0..12 {
                let (a, b) = (i * 12 + j, i * 12 + (j + 1) % 12);
                t.extend([[a, b, b + 12], [a, b + 12, a + 12]]);
            }
        }
        let s = surface(&p, t);
        assert_eq!(classify_look(&s, &l), Some(KitKind::Rock));
        assert_eq!(classify_look(&s, &look(8, &leaves)), None);
    }

    #[test]
    fn snap_points_follow_the_place_and_the_nearest_pair_snaps() {
        // A unit matrix moved to (10, 0, 0) and turned a quarter round y (x to -z).
        let m = [0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 1.0];
        let pts = snap_points(&m, [-2.0, 0.0, -0.25], [2.0, 4.0, 0.25]);
        assert_eq!(pts.len(), 18);
        // Its low corner (-2, 0, -0.25) is at (10 - 0.25, 0, 2).
        assert!(pts.iter().any(|p| (p[0] - 9.75).abs() < 1e-5 && p[1].abs() < 1e-5 && (p[2] - 2.0).abs() < 1e-5), "{pts:?}");
        // The top middle.
        assert!(pts.iter().any(|p| (p[0] - 10.0).abs() < 1e-5 && (p[1] - 4.0).abs() < 1e-5 && p[2].abs() < 1e-5));
        let a = [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]];
        let b = [[5.6, 0.0, 0.3], [20.0, 0.0, 0.0]];
        let d = snap_offset(&a, &b, SNAP_REACH).unwrap();
        assert!((d[0] - 0.6).abs() < 1e-5 && (d[2] - 0.3).abs() < 1e-5);
        assert_eq!(snap_offset(&a, &[[9.0, 0.0, 0.0]], SNAP_REACH), None);
    }

    #[test]
    fn a_kit_counts_copies_and_keeps_the_most_used() {
        let f = |kind, x: f32, look, thing| Found { kind, size: [x, 5.0, 0.5], look, thing, copies: 1 };
        let mut found = vec![f(KitKind::Wall, 8.0, 1, 1), f(KitKind::Wall, 8.02, 1, 2), f(KitKind::Wall, 8.0, 2, 3), f(KitKind::Floor, 6.0, 1, 4), f(KitKind::Wall, 8.0, 2, 5), f(KitKind::Wall, 8.0, 2, 6)];
        // An instanced floor drawn five times.
        found.push(Found { copies: 5, ..f(KitKind::Floor, 4.0, 3, 7) });
        found.extend((0..20).map(|k| f(KitKind::Fence, 3.0 + k as f32, 9, 100 + k)));
        let kit = gather(found);
        let walls: Vec<(u32, usize)> = kit.iter().filter(|p| p.kind == KitKind::Wall).map(|p| (p.thing, p.copies)).collect();
        assert_eq!(walls, vec![(3, 3), (1, 2)]);
        let floors: Vec<(u32, usize)> = kit.iter().filter(|p| p.kind == KitKind::Floor).map(|p| (p.thing, p.copies)).collect();
        assert_eq!(floors, vec![(7, 5), (4, 1)]);
        assert_eq!(kit.iter().filter(|p| p.kind == KitKind::Fence).count(), KIT_EACH);
        assert_eq!(kit.iter().find(|p| p.kind == KitKind::Fence).map(|p| p.thing), Some(119));
        assert_eq!(KitKind::from_word("Walls"), Some(KitKind::Wall));
        assert_eq!(KitKind::from_word("stairs"), Some(KitKind::Stairs));
    }
}
