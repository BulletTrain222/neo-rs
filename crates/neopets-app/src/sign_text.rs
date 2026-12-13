//! Readable signs, a built-in mod (Options, Mods, Built-in; this build's own feature, the user's
//! idea of 2026-12-03, built 2026-12-07; not in the original game). On the disc a signpost's
//! board carries a strip of made-up script; with this on, the board shows the words its Examine
//! prompt gives instead, in the game's dialogue font. Everything is read from the disc at run
//! time: each world's Examine triggers and the line each one shows (its level script and line
//! table), the boards' triangles and the font. Off (the default) leaves the disc's art.
//!
//! A board is found by how it looks, not from a list: near an Examine trigger, the triangles
//! whose texture area is a decal of pale, colourless marks on a clear background (the made-up
//! script), at least a quarter of a unit each way. Triangles that read the same way and lie close
//! together make one board. A board's faces (decals at clearly different depths) each get one
//! quad of text, readable from that face's outer side. Each trigger takes the nearest board still
//! free, so a post with several arms gives each arm its own line. Picture signs (the shops'), the
//! gravestones' carving and signs drawn any other way keep their disc art.

use std::collections::HashMap;

use bevy::math::Vec3;
use neopets_data::frontend::Frontend;
use neopets_data::gsmem::GsMemory;
use neopets_data::model::{ModelData, ModelTexture};
use neopets_data::texture::Image;
use neopets_sim::level::{self, Action, GameState};

/// The Examine prompt's label: what a trigger's call answers while the hero stands in it.
const EXAMINE: u16 = 3;
/// How far a board may be from its trigger's middle (`apart`).
const REACH: f32 = 3.0;
/// The smallest board each way (the posts' nail heads and the like are smaller).
const MIN_SIZE: f32 = 0.25;
/// How far in front of the old decal the text sits.
const LIFT: f32 = 0.003;
/// Decals further apart than this in depth are different faces of a board.
const FACE_GAP: f32 = 0.06;
/// How far behind or in front of a decal the board's own wood is looked for.
const WOOD: f32 = 0.3;
/// The font: the dialogue font (font 0, the one the message box uses).
const FONT: usize = 0;
/// The share of a board's width and height the text may fill.
const FILL: [f32; 2] = [0.88, 0.78];
/// Extra pixels between lines of text.
const LEADING: i32 = 2;

/// A sign: its world and Examine trigger, the trigger's middle and the words it shows (the line's
/// pages as lines of text).
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub pack: u32,
    pub trigger: u16,
    pub middle: [f32; 3],
    pub text: Vec<u8>,
}

/// The font and its texture memory (hud_view.rs `HudArt::parts`).
pub struct Font<'a> {
    pub f: &'a Frontend,
    pub mem: &'a GsMemory,
}

/// The Examine signs of world `pack`: its triggers bound by its Init (as the level script binds
/// them at load), each one whose call offers Examine and whose Examine shows a line. `state` is
/// the game's state, cloned (nothing is changed).
pub fn signs_of(pack: u32, bytes: &[u8], chunks: &[neopets_data::resource::Chunk], state: &GameState) -> Vec<Sign> {
    use neopets_data::trigger::{self, Shape};
    let lines = neopets_data::dialogue::LineTable::of(bytes, chunks);
    let (capacity, volumes) = trigger::volumes(bytes, chunks);
    if lines.is_empty() || volumes.is_empty() {
        return Vec::new();
    }
    let groups = trigger::script_groups(bytes, chunks);
    let mut s = state.clone();
    s.switch_levels(pack);
    s.talking = false;
    let mut routines = HashMap::new();
    let init = level::on_init(pack, &mut s);
    bind(pack, &init, &groups, capacity, &mut routines, 0);
    let mut out = Vec::new();
    // The volumes that fire a trigger, on contact or when shot (play.rs keeps the same ones).
    let fires = |v: &trigger::Volume| {
        let shape = match v.shape {
            Shape::Sphere { centre, radius } => neopets_sim::trigger::Shape::Sphere { centre, radius },
            Shape::Cylinder { base, axis, length, radius } => neopets_sim::trigger::Shape::Cylinder { base, axis, length, radius },
            Shape::Rectangle { origin, axes, extents } => neopets_sim::trigger::Shape::Rectangle { origin, axes, extents },
        };
        let s = neopets_sim::trigger::Volume { kind: v.kind, flags: v.flags, mask: v.mask, index: v.index, surface: v.surface, shape };
        s.fires_on_contact(0xFFFF) || s.fires_on_shot(0xFFFF)
    };
    for v in volumes.iter().filter(|v| fires(v)) {
        let Some(&routine) = routines.get(&v.index) else { continue };
        let call = |square| level::TriggerCall { index: v.index, state: 2, object: true, square, block: -1 };
        if level::on_trigger(pack, routine, call(false), &mut s.clone()).prompt != Some(EXAMINE) {
            continue;
        }
        let said = level::on_trigger(pack, routine, call(true), &mut s.clone());
        let Some(line) = said.actions.iter().find_map(|a| if let Action::Message { line } = a { Some(*line as usize) } else { None }) else { continue };
        let Some(text) = lines.line(line).map(|l| named_place(board_text(&l.raw))).filter(|t| !t.is_empty()) else { continue };
        let middle = match v.shape {
            Shape::Sphere { centre, .. } => centre,
            Shape::Cylinder { base, axis, length, .. } => std::array::from_fn(|k| base[k] + 0.5 * length * axis[k]),
            Shape::Rectangle { origin, axes, extents } => std::array::from_fn(|k| origin[k] + 0.5 * (extents[0] * axes[0][k] + extents[1] * axes[1][k])),
        };
        out.push(Sign { pack, trigger: v.index, middle, text });
    }
    out
}

/// The routines an Init's actions bind to triggers (play.rs `apply`: RegisterTrigger,
/// RegisterGroupTriggers, RegisterInstance; a RegisterGroupType's groups run their own init).
fn bind(pack: u32, actions: &[Action], groups: &[neopets_data::trigger::ScriptGroup], capacity: usize, routines: &mut HashMap<u16, u8>, depth: u8) {
    let ok = |t: i32| u16::try_from(t).ok().filter(|&t| (t as usize) < capacity);
    for a in actions {
        match a {
            Action::RegisterTrigger { index, routine } if (*index as usize) < capacity => {
                routines.insert(*index, *routine);
            }
            Action::RegisterGroupTriggers { group, routine } => {
                for t in groups.get(*group).into_iter().flat_map(|g| g.triggers.iter().copied()).filter_map(ok) {
                    routines.insert(t, *routine);
                }
            }
            Action::RegisterInstance { routine, trigger, group } => match groups.get(*group) {
                Some(g) if g.kind == 7 => {
                    for t in g.triggers.iter().copied().filter_map(ok) {
                        routines.insert(t, *routine);
                    }
                }
                Some(_) if (*trigger as usize) < capacity => {
                    routines.insert(*trigger, *routine);
                }
                _ => {}
            },
            Action::RegisterGroupType { kind } if depth < 2 => {
                for g in groups.iter().filter(|g| g.kind == *kind) {
                    // The group's first trigger goes to the group's own run routine.
                    if let Some(t) = g.triggers.first().copied().and_then(ok) {
                        routines.remove(&t);
                    }
                    let objects: Vec<usize> = g.objects.iter().filter_map(|&o| usize::try_from(o).ok()).collect();
                    bind(pack, &level::group_init(pack, *kind, &objects), groups, capacity, routines, depth + 1);
                }
            }
            _ => {}
        }
    }
}

/// A line's text for a board: its control codes left out, each page a line of text (a page stop
/// is a line break), each line trimmed, empty lines dropped.
pub fn board_text(raw: &[u8]) -> Vec<u8> {
    let mut flat = Vec::new();
    let mut i = 0;
    while i < raw.len() && raw[i] != 0 {
        if raw[i] == 0x01 {
            let (Some(&len), Some(&kind)) = (raw.get(i + 2), raw.get(i + 3)) else { break };
            if len == 0 || i + len as usize > raw.len() {
                break;
            }
            if kind == 4 {
                flat.push(b'\n');
            }
            i += len as usize;
        } else {
            flat.push(raw[i]);
            i += 1;
        }
    }
    let lines: Vec<&[u8]> = flat.split(|&c| c == b'\n').map(|l| l.trim_ascii()).filter(|l| !l.is_empty()).collect();
    lines.join(&b'\n')
}

/// A line that says where the sign points shows the place alone (the user's reports 350 and 351:
/// 772's two arms, whose lines are the hero's thoughts about where they point): the words after
/// the last "points to " or "point to ", without a leading "the " or the closing stop. Other lines
/// are kept whole.
pub fn named_place(text: Vec<u8>) -> Vec<u8> {
    let lower = text.to_ascii_lowercase();
    let after = |pat: &[u8]| lower.windows(pat.len()).rposition(|w| w == pat).map(|i| i + pat.len());
    let Some(at) = after(b"points to ").or_else(|| after(b"point to ")) else { return text };
    let mut place = text[at..].trim_ascii();
    if place.len() > 4 && place[..4].eq_ignore_ascii_case(b"the ") {
        place = &place[4..];
    }
    while let [rest @ .., b'.' | b'!' | b'?'] = place {
        place = rest;
    }
    let place = place.trim_ascii();
    if place.is_empty() || place.eq_ignore_ascii_case(b"the") || place.contains(&b'\n') {
        return text;
    }
    place.to_vec()
}

/// The colour of the marks when the texture's area `lo` to `hi` (UVs) is a decal of made-up
/// script: between 2 and 60 per cent of its texels opaque, and those pale (at least 160 of 255
/// on average; the signposts' script is about 195) and colourless (at most one in fifty
/// coloured). A shop's picture sign is not: 1023's and 722's sword is mid-grey (about 123) with
/// a red grip.
/// The colour of the marks when the texture's area `lo` to `hi` (UVs) is a decal of made-up
/// script: between 2 and 60 per cent of its texels opaque, and those pale (at least 160 of 255
/// on average; the signposts' script is about 195) and colourless (at most one in fifty
/// coloured). A shop's picture sign is not: 1023's and 722's sword is mid-grey (about 123) with
/// a red grip.
pub fn script_colour(image: &Image, lo: [f32; 2], hi: [f32; 2]) -> Option<[u8; 3]> {
    // UVs a little past the edge still count (772's arms run from -0.037 to 1.009); the area is
    // clamped to the texture.
    if lo[0] < -0.05 || lo[1] < -0.05 || hi[0] > 1.05 || hi[1] > 1.05 || image.width == 0 || image.height == 0 {
        return None;
    }
    let span = |a: f32, b: f32, n: u32| (((a.max(0.0) * n as f32).floor() as u32).min(n), ((b.min(1.0) * n as f32).ceil() as u32).min(n));
    let ((x0, x1), (y0, y1)) = (span(lo[0], hi[0], image.width), span(lo[1], hi[1], image.height));
    if x1 < x0 + 4 || y1 < y0 + 4 {
        return None;
    }
    let (mut all, mut solid, mut colourful, mut sum) = (0u32, 0u32, 0u32, [0u64; 3]);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * image.width + x) * 4) as usize;
            let Some(p) = image.rgba.get(i..i + 4) else { continue };
            all += 1;
            if p[3] < 128 {
                continue;
            }
            solid += 1;
            if p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]) > 48 {
                colourful += 1;
            }
            for k in 0..3 {
                sum[k] += p[k] as u64;
            }
        }
    }
    let share = solid as f32 / all.max(1) as f32;
    if !(0.02..=0.6).contains(&share) || colourful * 50 > solid {
        return None;
    }
    let c = sum.map(|s| (s / solid as u64) as u8);
    (c.iter().map(|&v| v as u32).sum::<u32>() >= 3 * 160).then_some(c)
}

/// The counts `script_colour` decides by, as text (diagnostic): the texture's size, the area's
/// solid share, its colourful pixels and its mean colour.
fn script_stats(image: &Image, lo: [f32; 2], hi: [f32; 2]) -> String {
    if image.width == 0 || image.height == 0 {
        return "empty texture".into();
    }
    let span = |a: f32, b: f32, n: u32| (((a.max(0.0) * n as f32).floor() as u32).min(n), ((b.min(1.0) * n as f32).ceil() as u32).min(n));
    let ((x0, x1), (y0, y1)) = (span(lo[0], hi[0], image.width), span(lo[1], hi[1], image.height));
    let (mut all, mut solid, mut colourful, mut sum) = (0u32, 0u32, 0u32, [0u64; 3]);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * image.width + x) * 4) as usize;
            let Some(p) = image.rgba.get(i..i + 4) else { continue };
            all += 1;
            if p[3] < 128 {
                continue;
            }
            solid += 1;
            if p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]) > 48 {
                colourful += 1;
            }
            for k in 0..3 {
                sum[k] += p[k] as u64;
            }
        }
    }
    let c = sum.map(|s| s / u64::from(solid.max(1)));
    format!("{}x{} pixels {x0}..{x1} {y0}..{y1}: share {:.3}, colourful {colourful} of {solid}, mean {c:?}", image.width, image.height, solid as f32 / all.max(1) as f32)
}

/// One triangle of a board's decal: its part, its first index, its corners, and its reading
/// directions (across the text, down it, and out of the side it reads from).
#[derive(Clone, Debug)]
struct Piece {
    part: usize,
    first: usize,
    corners: [Vec3; 3],
    across: Vec3,
    down: Vec3,
    out: Vec3,
    middle: Vec3,
    colour: [u8; 3],
}

/// A triangle's reading directions from its UVs: across (u growing), down (v growing, square to
/// across) and out of the side from which the texture reads the right way round.
fn reading(p: [Vec3; 3], uv: [[f32; 2]; 3]) -> Option<(Vec3, Vec3, Vec3)> {
    let (e1, e2) = (p[1] - p[0], p[2] - p[0]);
    let (du1, dv1, du2, dv2) = (uv[1][0] - uv[0][0], uv[1][1] - uv[0][1], uv[2][0] - uv[0][0], uv[2][1] - uv[0][1]);
    let det = du1 * dv2 - du2 * dv1;
    if det.abs() < 1e-9 {
        return None;
    }
    let dpdu = (e1 * dv2 - e2 * dv1) / det;
    let dpdv = (e2 * du1 - e1 * du2) / det;
    let across = dpdu.try_normalize()?;
    let down = (dpdv - across * dpdv.dot(across)).try_normalize()?;
    Some((across, down, down.cross(across)))
}

/// How far point `p` is from a trigger's middle for finding and pairing its board: height counts
/// half, as a post's arms stand well above the trigger, which lies on the ground (the user's report
/// 351: 772's upper arm, 4.3 units from its trigger, was not found).
fn apart(middle: Vec3, p: Vec3) -> f32 {
    let d = p - middle;
    Vec3::new(d.x, 0.5 * d.y, d.z).length()
}

/// The decal triangles near the signs.
fn pieces(m: &ModelData, signs: &[Sign]) -> Vec<Piece> {
    let mids: Vec<Vec3> = signs.iter().map(|s| Vec3::from(s.middle)).collect();
    let mut looks: HashMap<(usize, [i32; 4]), Option<[u8; 3]>> = HashMap::new();
    let mut out = Vec::new();
    for (i, q) in m.parts.iter().enumerate() {
        let Some(t) = q.texture.filter(|_| !q.env_map && q.flipbook.is_none() && q.scroll.is_none() && q.pass1.is_none() && q.weights.is_empty()) else { continue };
        // The part's box first: most parts are nowhere near a sign.
        if q.positions.is_empty() {
            continue;
        }
        let (lo, hi) = q.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| (lo.min(Vec3::from(p)), hi.max(Vec3::from(p))));
        if !mids.iter().any(|&m| apart(m, m.clamp(lo, hi)) < REACH + 1.0) {
            continue;
        }
        for (k, tri) in q.indices.chunks_exact(3).enumerate() {
            let v = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let (Some(_), Some(_)) = (q.positions.get(v[0].max(v[1]).max(v[2])), q.uvs.get(v[0].max(v[1]).max(v[2]))) else { continue };
            let corners = v.map(|j| Vec3::from(q.positions[j]));
            let middle = (corners[0] + corners[1] + corners[2]) / 3.0;
            if !mids.iter().any(|&m| apart(m, middle) < REACH + 1.0) {
                continue;
            }
            let uv = v.map(|j| q.uvs[j]);
            let lo = [uv[0][0].min(uv[1][0]).min(uv[2][0]), uv[0][1].min(uv[1][1]).min(uv[2][1])];
            let hi = [uv[0][0].max(uv[1][0]).max(uv[2][0]), uv[0][1].max(uv[1][1]).max(uv[2][1])];
            let key = (t, [lo[0], lo[1], hi[0], hi[1]].map(|x| (x * 512.0).round() as i32));
            // NEOPETS_TRACE_SIGN_TRIS (diagnostic): every textured triangle near a sign, with its UV
            // area and the decal test's counts.
            if crate::envs::var_os("NEOPETS_TRACE_SIGN_TRIS").is_some() {
                let near = mids.iter().map(|&m| apart(m, middle)).fold(f32::MAX, f32::min);
                let stats = m.textures.get(t).map(|x| script_stats(&x.image, lo, hi)).unwrap_or_default();
                eprintln!("SIGN TRI part {i} tri {k} texture {t} {near:.2} from a sign at {middle:.2}: uv {lo:.3?} to {hi:.3?}, {stats}");
            }
            let Some(colour) = *looks.entry(key).or_insert_with(|| m.textures.get(t).and_then(|x| script_colour(&x.image, lo, hi))) else { continue };
            let Some((across, down, out_dir)) = reading(corners, uv) else { continue };
            let extent = |d: Vec3| {
                let s = corners.map(|c| c.dot(d));
                s[0].max(s[1]).max(s[2]) - s[0].min(s[1]).min(s[2])
            };
            if extent(across) < MIN_SIZE || extent(down) < MIN_SIZE {
                continue;
            }
            out.push(Piece { part: i, first: 3 * k, corners, across, down, out: out_dir, middle, colour });
        }
    }
    out
}

/// Pieces of one board: reading along the same line (either way out), at about the same depth,
/// the same height on the board and close across it; or the two halves of one quad, sharing an
/// edge in one plane (772's arms are tall enough that their halves' middles are too far apart down
/// them, so each arm's text covered only half of its old decal: the user's reports 350 and 351).
fn same_board(a: &Piece, b: &Piece) -> bool {
    let d = b.middle - a.middle;
    if a.out.dot(b.out).abs() <= 0.95 {
        return false;
    }
    let near = d.dot(a.out).abs() < 0.5 && d.dot(a.down).abs() < 0.35 && d.dot(a.across).abs() < 1.2;
    let shared = a.corners.iter().filter(|&&p| b.corners.iter().any(|&q| p.distance(q) < 1e-3)).count();
    near || (shared >= 2 && d.dot(a.out).abs() < 0.02)
}

/// One face of a board: its pieces, and the quad of text that replaces them (corners in order
/// top-left, top-right, bottom-right, bottom-left as read, and their UVs).
struct Face {
    pieces: Vec<usize>,
    corners: [Vec3; 4],
    size: [f32; 2],
}

/// A board: its faces and its middle.
struct Board {
    faces: Vec<Face>,
    middle: Vec3,
    colour: [u8; 3],
}

/// Whether a ray from `p` along `d` meets triangle `t` within `reach`.
fn meets(p: Vec3, d: Vec3, t: &[Vec3; 3], reach: f32) -> bool {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let h = d.cross(e2);
    let a = e1.dot(h);
    if a.abs() < 1e-9 {
        return false;
    }
    let f = 1.0 / a;
    let s = p - t[0];
    let u = f * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = s.cross(e1);
    let v = f * d.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let dist = f * e2.dot(q);
    dist > 1e-4 && dist <= reach
}

/// The boards the pieces make. `wood(p, d)` says whether other scene geometry lies just along
/// `d` from `p` (the board a decal sits on).
fn boards(pieces: &[Piece], wood: &dyn Fn(Vec3, Vec3) -> bool) -> Vec<Board> {
    // Join the pieces of a board (union-find).
    let mut root: Vec<usize> = (0..pieces.len()).collect();
    fn find(root: &mut [usize], i: usize) -> usize {
        let mut i = i;
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for a in 0..pieces.len() {
        for b in a + 1..pieces.len() {
            if same_board(&pieces[a], &pieces[b]) {
                let (ra, rb) = (find(&mut root, a), find(&mut root, b));
                root[ra.max(rb)] = ra.min(rb);
            }
        }
    }
    let mut sets: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..pieces.len() {
        let r = find(&mut root, i);
        sets.entry(r).or_default().push(i);
    }
    let mut keys: Vec<usize> = sets.keys().copied().collect();
    keys.sort_unstable();
    let mut out = Vec::new();
    for key in keys {
        let set = &sets[&key];
        let first = &pieces[set[0]];
        let (origin, across, down, out_dir) = (first.corners[0], first.across, first.down, first.out);
        // The faces: the pieces sorted by depth, split where the depth jumps.
        let mut by_depth: Vec<(f32, usize)> = set.iter().map(|&i| ((pieces[i].middle - origin).dot(out_dir), i)).collect();
        by_depth.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut layers: Vec<Vec<usize>> = Vec::new();
        let mut last = f32::MIN;
        for (d, i) in by_depth {
            if layers.is_empty() || d - last > FACE_GAP {
                layers.push(Vec::new());
            }
            layers.last_mut().expect("a layer").push(i);
            last = d;
        }
        // One face: it reads from the side away from the board's wood (some boards' script is
        // mapped mirrored, so its UVs point into the board: 822's and 893's mine signs), or, with
        // no wood found, from the side its decal reads from. Two or more: the front one reads from
        // the front and the back one from the back; any between are only removed.
        let count = layers.len();
        let mut faces = Vec::new();
        for (k, layer) in layers.into_iter().enumerate() {
            let outer = count == 1 || k == 0 || k + 1 == count;
            let points: Vec<Vec3> = layer.iter().flat_map(|&i| pieces[i].corners).map(|c| c - origin).collect();
            let range = |d: Vec3| points.iter().map(|p| p.dot(d)).fold([f32::MAX, f32::MIN], |r, x| [r[0].min(x), r[1].max(x)]);
            let ([a0, a1], [b0, b1], [d0, d1]) = (range(across), range(down), range(out_dir));
            let front = if count == 1 {
                let at = [(0.5, 0.5), (0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)].map(|(x, y)| origin + across * (a0 + (a1 - a0) * x) + down * (b0 + (b1 - b0) * y) + out_dir * ((d0 + d1) / 2.0));
                let ahead = at.iter().filter(|&&p| wood(p, out_dir)).count();
                let behind = at.iter().filter(|&&p| wood(p, -out_dir)).count();
                match ahead.cmp(&behind) {
                    std::cmp::Ordering::Greater => false,
                    std::cmp::Ordering::Less => true,
                    std::cmp::Ordering::Equal => layer.iter().map(|&i| pieces[i].out.dot(out_dir)).sum::<f32>() >= 0.0,
                }
            } else {
                k + 1 == count
            };
            if !outer {
                faces.push(Face { pieces: layer, corners: [Vec3::ZERO; 4], size: [0.0; 2] });
                continue;
            }
            let depth = if front { d1 + LIFT } else { d0 - LIFT };
            let at = |x: f32, y: f32| origin + across * x + down * y + out_dir * depth;
            // As read from its side: left to right along `across` on the front, the other way on
            // the back; top to bottom along `down`.
            let (left_x, right_x) = if front { (a0, a1) } else { (a1, a0) };
            let corners = [at(left_x, b0), at(right_x, b0), at(right_x, b1), at(left_x, b1)];
            faces.push(Face { pieces: layer, corners, size: [a1 - a0, b1 - b0] });
        }
        let middle = set.iter().map(|&i| pieces[i].middle).sum::<Vec3>() / set.len() as f32;
        out.push(Board { faces, middle, colour: first.colour });
    }
    out
}

/// Each sign's board: the nearest pairs first, each sign and board used once, none further than
/// REACH. Returns (sign, board) pairs.
fn pair(signs: &[Sign], boards: &[Board]) -> Vec<(usize, usize)> {
    let mut all: Vec<(f32, usize, usize)> = Vec::new();
    for (s, sign) in signs.iter().enumerate() {
        for (b, board) in boards.iter().enumerate() {
            let d = apart(Vec3::from(sign.middle), board.middle);
            if d <= REACH {
                all.push((d, s, b));
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut used_s, mut used_b) = (vec![false; signs.len()], vec![false; boards.len()]);
    let mut out = Vec::new();
    for (_, s, b) in all {
        if !used_s[s] && !used_b[b] {
            used_s[s] = true;
            used_b[b] = true;
            out.push((s, b));
        }
    }
    out
}

/// Lay `text` out for a board of `size` (world units): the font's own line breaks at the wrap
/// width that draws the text largest, as line ranges (trailing breaks trimmed), with the
/// block's size in pixels. `measure` is a line's width, `wrap` the font's breaks at a width,
/// `height` a block's height for a number of lines.
pub fn fit(text: &[u8], size: [f32; 2], measure: &dyn Fn(&[u8]) -> i32, wrap: &dyn Fn(i32) -> Vec<(usize, usize)>, height: &dyn Fn(usize) -> i32) -> Option<(Vec<(usize, usize)>, [i32; 2])> {
    let trim = |(a, b): (usize, usize)| {
        let mut b = b.min(text.len());
        while b > a && matches!(text[b - 1], b' ' | b'\n') {
            b -= 1;
        }
        (a, b)
    };
    let widest_word = text.split(|&c| c == b' ' || c == b'\n').map(measure).max().unwrap_or(0).max(1);
    let full = text.split(|&c| c == b'\n').map(measure).max().unwrap_or(0).max(widest_word);
    let step = ((full - widest_word) / 32).max(2);
    let mut best: Option<(f32, Vec<(usize, usize)>, [i32; 2])> = None;
    let mut w = widest_word;
    loop {
        let lines: Vec<(usize, usize)> = wrap(w).into_iter().map(trim).filter(|&(a, b)| b > a).collect();
        if !lines.is_empty() {
            let bw = lines.iter().map(|&(a, b)| measure(&text[a..b])).max().unwrap_or(1).max(1);
            let bh = height(lines.len()).max(1);
            let scale = (size[0] * FILL[0] / bw as f32).min(size[1] * FILL[1] / bh as f32);
            if best.as_ref().is_none_or(|b| scale > b.0 * 1.001) {
                best = Some((scale, lines, [bw, bh]));
            }
        }
        if w >= full {
            break;
        }
        w = (w + step).min(full);
    }
    best.map(|(_, l, b)| (l, b))
}

/// A board's words laid out as `draw` draws them (`fit` with the font's measures): the lines, the block's size in
/// pixels, the step from one line to the next and the size of one of the font's pixels on the board (world units).
pub(crate) fn board_layout(f: &Frontend, text: &[u8], size: [f32; 2]) -> Option<(Vec<(usize, usize)>, [i32; 2], i32, f32)> {
    let fnt = f.fonts.get(FONT)?;
    let up = fnt.glyphs.iter().map(|g| g.height as i32 - g.descent as i32).max().unwrap_or(0).max(fnt.line_height());
    let down = fnt.glyphs.iter().map(|g| g.descent as i32).max().unwrap_or(0).max(0);
    let step = fnt.line_height() + LEADING;
    let measure = |t: &[u8]| fnt.measure(t, 0);
    let wrap = |w: i32| f.wrap(FONT, text, w, 0);
    let height = |n: usize| up + down + step * (n as i32 - 1);
    let (lines, [bw, bh]) = fit(text, size, &measure, &wrap, &height)?;
    let px = (size[0] * FILL[0] / bw as f32).min(size[1] * FILL[1] / bh as f32);
    Some((lines, [bw, bh], step, px))
}

/// The text drawn for a board of `size` (world units): the lines centred on a clear canvas of
/// the board's shape in the marks' colour, at twice the font's pixels.
pub(crate) fn draw(font: &Font, text: &[u8], size: [f32; 2], colour: [u8; 3]) -> Option<Image> {
    let fnt = font.f.fonts.get(FONT)?;
    let measure = |t: &[u8]| fnt.measure(t, 0);
    let (lines, [bw, bh], step, px) = board_layout(font.f, text, size)?;
    let (cw, ch) = (((size[0] / px).round() as i32).max(bw), ((size[1] / px).round() as i32).max(bh));
    let mut rgba: Vec<u8> = std::iter::repeat_n([colour[0], colour[1], colour[2], 0], (cw * ch) as usize).flatten().collect();
    let top = (ch - bh) / 2;
    for (k, &(a, b)) in lines.iter().enumerate() {
        let Some((img, _)) = font.f.draw_lines(font.mem, FONT, text, &[(a, b)], 0, usize::MAX, 0, [128, 128, 128, 128]) else { continue };
        let left = (cw - measure(&text[a..b])) / 2;
        let y0 = top + step * k as i32;
        for y in 0..img.height as i32 {
            for x in 0..img.width as i32 {
                let (dx, dy) = (left + x, y0 + y);
                if dx < 0 || dy < 0 || dx >= cw || dy >= ch {
                    continue;
                }
                let s = ((y * img.width as i32 + x) * 4) as usize;
                let p = &img.rgba[s..s + 4];
                if p[3] == 0 {
                    continue;
                }
                let d = ((dy * cw + dx) * 4) as usize;
                let tint = |v: u8, c: u8| ((v as u32 * c as u32) / 255) as u8;
                rgba[d..d + 4].copy_from_slice(&[tint(p[0], colour[0]), tint(p[1], colour[1]), tint(p[2], colour[2]), p[3]]);
            }
        }
    }
    Some(double(&Image { width: cw as u32, height: ch as u32, rgba }))
}

/// An image at twice its size, each texel four (so the font's pixels stay sharp up close).
fn double(img: &Image) -> Image {
    let (w, h) = (img.width * 2, img.height * 2);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let s = (((y / 2) * img.width + x / 2) * 4) as usize;
            rgba.extend_from_slice(&img.rgba[s..s + 4]);
        }
    }
    Image { width: w, height: h, rgba }
}

/// Put each sign's words on its board in a world's scene model: the board's decal triangles go,
/// and each face gets a quad of text. Returns a line for each board changed (for
/// NEOPETS_TRACE_SIGNS).
pub fn apply(m: &mut ModelData, signs: &[Sign], font: &Font) -> Vec<String> {
    if signs.is_empty() {
        return Vec::new();
    }
    let pieces = pieces(m, signs);
    if pieces.is_empty() {
        return Vec::new();
    }
    // The scene's other triangles near the decals (the boards' wood), for which side each reads from.
    let decals: std::collections::HashSet<usize> = pieces.iter().map(|p| p.part).collect();
    let mids: Vec<Vec3> = pieces.iter().map(|p| p.middle).collect();
    let mut walls: Vec<[Vec3; 3]> = Vec::new();
    for (i, q) in m.parts.iter().enumerate() {
        if decals.contains(&i) || q.positions.is_empty() {
            continue;
        }
        let (lo, hi) = q.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| (lo.min(Vec3::from(p)), hi.max(Vec3::from(p))));
        if !mids.iter().any(|m| m.clamp(lo, hi).distance(*m) < 1.0) {
            continue;
        }
        for tri in q.indices.chunks_exact(3) {
            let Some(t) = tri.iter().map(|&j| q.positions.get(j as usize).map(|&p| Vec3::from(p))).collect::<Option<Vec<Vec3>>>() else { continue };
            let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            if mids.iter().any(|m| m.clamp(lo, hi).distance(*m) < 1.0) {
                walls.push([t[0], t[1], t[2]]);
            }
        }
    }
    let boards = boards(&pieces, &|p, d| walls.iter().any(|t| meets(p, d, t, WOOD)));
    let mut gone: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut added = Vec::new();
    let mut report = Vec::new();
    for (s, b) in pair(signs, &boards) {
        let (sign, board) = (&signs[s], &boards[b]);
        let mut drawn = Vec::new();
        for face in &board.faces {
            for &i in &face.pieces {
                gone.entry(pieces[i].part).or_default().push(pieces[i].first);
            }
            if face.size[0] <= 0.0 {
                continue;
            }
            let Some(image) = draw(font, &sign.text, face.size, board.colour) else { continue };
            let source = &m.parts[pieces[face.pieces[0]].part];
            // The face's look: its vertex colours and normals, averaged.
            let verts: Vec<usize> = face.pieces.iter().flat_map(|&i| source.indices[pieces[i].first..pieces[i].first + 3].iter().map(|&j| j as usize)).collect();
            let n = verts.len().max(1) as f32;
            let colour: [f32; 4] = std::array::from_fn(|k| verts.iter().map(|&j| source.colors.get(j).map_or(1.0, |c| c[k])).sum::<f32>() / n);
            let raw: Option<[u8; 4]> = (!source.raw_colors.is_empty()).then(|| std::array::from_fn(|k| (verts.iter().map(|&j| source.raw_colors.get(j).map_or(128, |c| c[k]) as u32).sum::<u32>() / verts.len().max(1) as u32) as u8));
            let normal = Vec3::from(verts.iter().map(|&j| Vec3::from(source.normals.get(j).copied().unwrap_or([0.0, 1.0, 0.0]))).sum::<Vec3>()).normalize_or(Vec3::Y);
            let mut q = source.clone();
            q.positions = face.corners.iter().map(|c| c.to_array()).collect();
            q.normals = vec![normal.to_array(); 4];
            q.uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            q.colors = vec![colour; 4];
            q.raw_colors = raw.map_or_else(Vec::new, |r| vec![r; 4]);
            q.indices = vec![0, 1, 2, 0, 2, 3];
            q.weights.clear();
            q.bones.clear();
            q.pass1 = None;
            q.scroll = None;
            q.flipbook = None;
            q.env_map = false;
            q.texture = Some(m.textures.len() + added.len());
            added.push((q, ModelTexture { image, repeat_u: false, repeat_v: false }));
            // Where the face is and the way it faces (its readable side), for the trace.
            let (c, out) = ((face.corners[0] + face.corners[2]) / 2.0, (face.corners[3] - face.corners[0]).cross(face.corners[1] - face.corners[0]).normalize_or_zero());
            drawn.push(format!("{:.2},{:.2},{:.2} facing {:.2},{:.2},{:.2}", c.x, c.y, c.z, out.x, out.y, out.z));
        }
        report.push(format!(
            "trigger {}:{} at {:.1},{:.1},{:.1}: board at {:.1},{:.1},{:.1}, {} faces, drawn {drawn:?}, colour {:?}: {:?}",
            sign.pack,
            sign.trigger,
            sign.middle[0],
            sign.middle[1],
            sign.middle[2],
            board.middle.x,
            board.middle.y,
            board.middle.z,
            board.faces.len(),
            board.colour,
            String::from_utf8_lossy(&sign.text)
        ));
    }
    // The old decals go: their triangles leave their parts, and a part left empty goes.
    for (part, firsts) in gone {
        let q = &mut m.parts[part];
        let drop: std::collections::HashSet<usize> = firsts.into_iter().collect();
        let before = q.indices.len() / 3;
        q.indices = q.indices.chunks_exact(3).enumerate().filter(|(k, _)| !drop.contains(&(3 * k))).flat_map(|(_, t)| t.iter().copied()).collect();
        if crate::envs::var_os("NEOPETS_TRACE_SIGNS").is_some() {
            println!("SIGNS decal part {part}: {before} triangles, {} left", q.indices.len() / 3);
        }
    }
    m.parts.retain(|q| !q.indices.is_empty());
    for (q, t) in added {
        m.textures.push(t);
        m.parts.push(q);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_text_turns_page_stops_into_lines() {
        // "Go / " a page stop code (marker, a byte, length 5, kind 4, a byte) then " Away ".
        let raw = [b' ', b'G', b'o', b' ', 1, 0, 5, 4, 0, b' ', b'A', b'w', b'a', b'y', b' ', 0, b'x'];
        assert_eq!(board_text(&raw), b"Go\nAway");
        // Another code is left out; an empty page goes.
        let raw = [b'H', b'i', 1, 0, 5, 2, 0, b'!', 1, 0, 5, 4, 0, 1, 0, 5, 4, 0];
        assert_eq!(board_text(&raw), b"Hi!");
    }

    /// A 16 x 16 texture: clear, with pale grey marks over a quarter of its right half, and a
    /// coloured picture on its left half.
    fn atlas() -> Image {
        let mut rgba = vec![0u8; 16 * 16 * 4];
        for y in 0..16 {
            for x in 0..16 {
                let i = (y * 16 + x) * 4;
                if x < 8 {
                    rgba[i..i + 4].copy_from_slice(&[40, 200, 40, 255]);
                } else if y % 2 == 0 && x % 2 == 0 {
                    rgba[i..i + 4].copy_from_slice(&[210, 212, 208, 255]);
                }
            }
        }
        Image { width: 16, height: 16, rgba }
    }

    #[test]
    fn script_colour_finds_pale_marks_only() {
        let a = atlas();
        assert_eq!(script_colour(&a, [0.5, 0.0], [1.0, 1.0]), Some([210, 212, 208]));
        // The picture is solid and green; outside the texture is not looked at.
        assert_eq!(script_colour(&a, [0.0, 0.0], [0.5, 1.0]), None);
        assert_eq!(script_colour(&a, [0.5, 0.0], [1.5, 1.0]), None);
        // Mid-grey marks (a picture of a sword, say) are not script either.
        let mut dim = atlas();
        for p in dim.rgba.chunks_exact_mut(4).filter(|p| p[0] > 200) {
            p.copy_from_slice(&[123, 125, 124, 255]);
        }
        assert_eq!(script_colour(&dim, [0.5, 0.0], [1.0, 1.0]), None);
    }

    #[test]
    fn reading_directions_follow_the_uvs() {
        // A quad in the plane z = 0, u along +x and v down (-y): it reads from +z.
        let p = [Vec3::new(0.0, 1.0, 0.0), Vec3::new(2.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 0.0)];
        let (across, down, out) = reading(p, [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]).expect("a basis");
        assert!(across.distance(Vec3::X) < 1e-5 && down.distance(-Vec3::Y) < 1e-5 && out.distance(Vec3::Z) < 1e-5);
        // Mirrored u: it reads from -z.
        let (_, _, out) = reading(p, [[1.0, 0.0], [0.0, 0.0], [1.0, 1.0]]).expect("a basis");
        assert!(out.distance(-Vec3::Z) < 1e-5);
    }

    /// A model with one decal part: a board of two faces (the front at z = 0.1, the back at
    /// z = -0.1, both reading from +z, as on disc), and a second board higher up.
    fn model() -> ModelData {
        let mut q = crate::placeholder::part();
        let quad = |z: f32, y: f32| [[0.0, y + 0.6, z], [1.0, y + 0.6, z], [1.0, y, z], [0.0, y, z]];
        let mut positions = Vec::new();
        for (z, y) in [(0.1, 0.0), (-0.1, 0.0), (0.0, 1.5)] {
            positions.extend(quad(z, y));
        }
        q.positions = positions;
        q.uvs = (0..3).flat_map(|_| [[0.5, 0.0], [1.0, 0.0], [1.0, 1.0], [0.5, 1.0]]).collect();
        q.normals = vec![[0.0, 0.0, 1.0]; 12];
        q.colors = vec![[0.5, 0.5, 0.5, 1.0]; 12];
        q.indices = (0..3u32).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| 4 * k + i)).collect();
        q.texture = Some(0);
        ModelData { parts: vec![q], textures: vec![ModelTexture { image: atlas(), repeat_u: false, repeat_v: false }], ..Default::default() }
    }

    #[test]
    fn boards_split_into_faces_and_pair_with_the_nearest_sign() {
        let m = model();
        let sign = |y: f32| Sign { pack: 0, trigger: 0, middle: [0.5, y, 0.8], text: b"Go".to_vec() };
        let signs = [sign(0.3), sign(1.8)];
        let pieces = pieces(&m, &signs);
        assert_eq!(pieces.len(), 6);
        let boards = boards(&pieces, &|_, _| false);
        assert_eq!(boards.len(), 2);
        let low = boards.iter().find(|b| b.middle.y < 1.0).expect("the low board");
        assert_eq!(low.faces.len(), 2);
        // The front face reads from +z, left to right along +x; the back from -z, along -x.
        let front = low.faces.iter().find(|f| f.corners[0].z > 0.0).expect("the front");
        assert!(front.corners[0].distance(Vec3::new(0.0, 0.6, 0.1 + LIFT)) < 1e-4 && front.corners[1].x > front.corners[0].x);
        let back = low.faces.iter().find(|f| f.corners[0].z < 0.0).expect("the back");
        assert!(back.corners[0].distance(Vec3::new(1.0, 0.6, -0.1 - LIFT)) < 1e-4 && back.corners[1].x < back.corners[0].x);
        assert!((front.size[0] - 1.0).abs() < 1e-4 && (front.size[1] - 0.6).abs() < 1e-4);
        // Each sign takes the board beside it.
        let pairs = pair(&signs, &boards);
        assert_eq!(pairs.len(), 2);
        for (s, b) in pairs {
            assert!((boards[b].middle.y - signs[s].middle[1]).abs() < 0.5);
        }
    }

    #[test]
    fn a_line_naming_where_it_points_shows_the_place() {
        assert_eq!(named_place(b"I think it points to the Old Mill.".to_vec()), b"Old Mill");
        assert_eq!(named_place(b"It must point to Foo Bar!".to_vec()), b"Foo Bar");
        assert_eq!(named_place(b"Go up the long road".to_vec()), b"Go up the long road");
        assert_eq!(named_place(b"It points to the".to_vec()), b"It points to the");
    }

    #[test]
    fn the_halves_of_a_tall_board_make_one_board() {
        // 772's arms: a quad 2.7 wide and 1.2 tall, its halves' middles 0.4 apart down it.
        let mut m = model();
        let q = &mut m.parts[0];
        q.positions = vec![[0.0, 1.2, 0.0], [2.7, 1.2, 0.0], [2.7, 0.0, 0.0], [0.0, 0.0, 0.0]];
        q.uvs = vec![[0.5, 0.0], [1.0, 0.0], [1.0, 1.0], [0.5, 1.0]];
        q.normals = vec![[0.0, 0.0, 1.0]; 4];
        q.colors = vec![[0.5, 0.5, 0.5, 1.0]; 4];
        q.indices = vec![0, 1, 2, 0, 2, 3];
        let signs = [Sign { pack: 0, trigger: 0, middle: [1.35, 0.0, 1.0], text: b"Go".to_vec() }];
        let pieces = pieces(&m, &signs);
        assert_eq!(pieces.len(), 2);
        let d = pieces[1].middle - pieces[0].middle;
        assert!(d.dot(pieces[0].down).abs() > 0.35);
        let boards = boards(&pieces, &|_, _| false);
        assert_eq!(boards.len(), 1);
        assert_eq!(boards[0].faces[0].pieces.len(), 2);
    }

    #[test]
    fn a_high_arm_is_in_reach_of_its_trigger() {
        // 772's upper arm: 4.3 units from its trigger's middle, most of it height.
        let (trigger, arm) = (Vec3::new(2603.4, 81.0, 116.5), Vec3::new(2604.4, 84.9, 114.7));
        assert!(trigger.distance(arm) > REACH + 1.0);
        assert!(apart(trigger, arm) <= REACH);
        // As far across the ground still counts in full.
        assert!(apart(trigger, trigger + Vec3::new(3.9, 0.0, 0.0)) > REACH);
    }

    #[test]
    fn a_face_reads_from_the_side_away_from_its_wood() {
        // The high board alone (one face at z = 0, its UVs reading from +z).
        let m = model();
        let signs = [Sign { pack: 0, trigger: 0, middle: [0.5, 1.8, 0.8], text: b"Go".to_vec() }];
        let pieces: Vec<Piece> = pieces(&m, &signs).into_iter().filter(|p| p.middle.y > 1.0).collect();
        assert_eq!(pieces.len(), 2);
        // No wood found: the UVs decide.
        let face = &boards(&pieces, &|_, _| false)[0].faces[0];
        assert!(face.corners[0].distance(Vec3::new(0.0, 2.1, LIFT)) < 1e-4 && face.corners[1].x > face.corners[0].x);
        // Wood behind (-z): the same.
        let face = &boards(&pieces, &|_, d| d.z < 0.0)[0].faces[0];
        assert!(face.corners[0].z > 0.0 && face.corners[1].x > face.corners[0].x);
        // Wood in front (+z): the script is mirrored on disc, so it reads from -z, along -x.
        let face = &boards(&pieces, &|_, d| d.z > 0.0)[0].faces[0];
        assert!(face.corners[0].distance(Vec3::new(1.0, 2.1, -LIFT)) < 1e-4 && face.corners[1].x < face.corners[0].x);
        // The ray test: a triangle 0.1 along +z meets, one beyond the reach does not.
        let t = [Vec3::new(-1.0, -1.0, 0.1), Vec3::new(1.0, -1.0, 0.1), Vec3::new(0.0, 1.0, 0.1)];
        assert!(meets(Vec3::ZERO, Vec3::Z, &t, WOOD) && !meets(Vec3::ZERO, -Vec3::Z, &t, WOOD));
        assert!(!meets(Vec3::new(0.0, 0.0, -0.5), Vec3::Z, &t, WOOD));
    }

    #[test]
    fn fit_picks_the_wrap_that_draws_largest() {
        // Each byte is 10 wide; a line is 20 high; breaks at spaces within the width.
        let text = b"Go up the long road to Bel";
        let measure = |t: &[u8]| 10 * t.len() as i32;
        let wrap = |w: i32| {
            let mut out = Vec::new();
            let (mut start, mut last_space) = (0, None);
            for i in 0..text.len() {
                if text[i] == b' ' {
                    last_space = Some(i);
                }
                if 10 * (i + 1 - start) as i32 > w {
                    if let Some(s) = last_space.filter(|&s| s > start) {
                        out.push((start, s + 1));
                        start = s + 1;
                        last_space = None;
                    }
                }
            }
            out.push((start, text.len()));
            out
        };
        let height = |n: usize| 20 * n as i32;
        // A wide board keeps one line; a square one wraps.
        let (lines, block) = fit(text, [10.0, 1.0], &measure, &wrap, &height).expect("a layout");
        assert_eq!((lines.len(), block), (1, [260, 20]));
        let (lines, _) = fit(text, [1.0, 1.0], &measure, &wrap, &height).expect("a layout");
        assert!(lines.len() >= 3);
        assert!(lines.iter().all(|&(a, b)| text[b - 1] != b' ' && b > a));
    }
}
