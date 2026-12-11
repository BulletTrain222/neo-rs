//! Put it by something (docs/EDITOR-ROADMAP.md part 79; this build's own tool for AIs, not the game's): the world's
//! side of `neopets_sim::level_place`. `WorldGround` is its `Ground` from a loaded game (part 68's `query::View`): the
//! floor the game's own ground probe finds, whether a thing stands somewhere (`query::stands`, the test `free` makes:
//! dry, level-enough ground all round, clear of walls, solids, placed objects and the level's pieces), the nearest wall
//! (lines cast round the point as `query::line` casts them), the catalogue's sizes of models and kit scenery, and
//! whether the hero gets to where a piece goes (part 74's map, `reach::Map`).
//!
//! Also here: a placement read from its JSON (an operation's `"place"`, docs/LEVEL-AI.md "Put it by something"), a
//! placed piece as JSON, and a placement in words (`--level-place WORLD WORDS...`, a script's `place WORDS`) read as an
//! operation.

use super::query::{self, View};
use super::reach;
use neopets_sim::level_edit::{Edits, Thing};
use neopets_sim::level_place::{self as lp, Along, Facing, Ground, How, Placed, Relation, Side, Target, Wall, V3};
use serde_json::{Map, Value as J, json};

/// Why a placement can't be read, and how to put it right.
pub type Why = (String, String);

fn why(error: impl Into<String>, fix: impl Into<String>) -> Why {
    (error.into(), fix.into())
}

/// How many directions a wall is looked for in.
const RAYS: usize = 72;
/// The heights over the ground the lines looking for a wall are cast at: a wall meets the low one; ground the low one
/// meets is a wall only where it rises steeply (the high one meets it within `STEEP_RUN` further).
const LOW: f32 = 0.5;
const HIGH: f32 = 1.5;
const STEEP_RUN: f32 = 2.0;
/// How near across (and how near in height) a place on part 74's map must be to a piece for the hero to get to it: the
/// map's places are `reach::STEP` apart (this build's own, as part 74's are).
const REACH_ACROSS: f32 = reach::STEP * 1.25;
const REACH_UP: f32 = 2.0;

/// The world a placement reads: a loaded game's ground, walls and solids, the catalogue (read when a size is first
/// asked for, unless given), and part 74's map of where the hero can go (given, or made at the first piece placed).
pub struct WorldGround<'a> {
    view: &'a View<'a>,
    catalog: Option<Vec<String>>,
    /// The sizes found so far (each piece's is asked for again at every placement).
    sizes: std::collections::HashMap<Vec<u32>, Option<V3>>,
    /// The world's number and where the hero is put as it loads: the map is made from them (`reach::entries`) when
    /// the first piece is placed, and kept for the rest of the batch.
    reach_from: Option<(u32, V3)>,
    made: Option<reach::Map>,
    kept: Option<&'a reach::Map>,
}

impl<'a> WorldGround<'a> {
    pub fn new(view: &'a View<'a>) -> Self {
        WorldGround { view, catalog: None, sizes: Default::default(), reach_from: None, made: None, kept: None }
    }

    /// With the catalogue's lines given (the MCP server's, or none in a test).
    pub fn with_catalog(view: &'a View<'a>, lines: Vec<String>) -> Self {
        WorldGround { catalog: Some(lines), ..WorldGround::new(view) }
    }

    /// Whether the hero gets to each piece placed is asked of part 74's map of world `pack`, made (when the first piece
    /// is placed) from the hero's place `hero` as the world loads and the level as the batch has it then.
    pub fn reach_from(mut self, pack: u32, hero: V3) -> Self {
        self.reach_from = Some((pack, hero));
        self
    }

    /// Whether the hero gets to each piece placed is asked of `map` (the MCP server's, kept between calls).
    pub fn with_map(mut self, map: &'a reach::Map) -> Self {
        self.kept = Some(map);
        self
    }

    fn lines(&mut self) -> &[String] {
        if self.catalog.is_none() {
            self.catalog = Some(crate::level_tools::Catalog::get(false).map(|c| c.lines).unwrap_or_default());
        }
        self.catalog.as_deref().unwrap_or(&[])
    }

    /// The first thing a level line from `from` going `dir` meets within `reach`: how far, where, and what (`query::line`'s
    /// hit).
    fn ray(&self, edits: &Edits, from: V3, dir: [f32; 2], reach: f32) -> Option<(f32, V3, J)> {
        let to = [from[0] + dir[0] * reach, from[1], from[2] + dir[1] * reach];
        let v = query::line(self.view, edits, from, to);
        if v["clear"] != json!(false) {
            return None;
        }
        let hit = v["hit"].clone();
        let d = hit["distance"].as_f64()? as f32;
        let a = hit["at"].as_array()?;
        let at = [a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32, a.get(2)?.as_f64()? as f32];
        Some((d, at, hit))
    }
}

/// What a line met, as a wall said in words; None for what isn't a wall (a character, a chest, a tree, an item).
fn wall_word(hit: &J) -> Option<String> {
    Some(match hit["what"].as_str()? {
        "wall" => "a wall of the world".into(),
        "box" => "a solid of the world".into(),
        "object" => hit["id"].as_u64().map_or_else(|| "a placed object".to_string(), |i| format!("placed object {i}")),
        "rock" => "a rock or a cliff".into(),
        "ground" => "steep ground".into(),
        "piece" => {
            let kind = hit["kind"].as_str()?;
            if !matches!(kind, "box" | "wall" | "cylinder" | "steps" | "ramp" | "door" | "model" | "scenery") {
                return None;
            }
            format!("piece {} ({kind})", hit["id"])
        }
        _ => return None,
    })
}

fn unit(d: [f32; 2]) -> Option<[f32; 2]> {
    let l = d[0].hypot(d[1]);
    (l > 1e-6).then(|| [d[0] / l, d[1] / l])
}

impl Ground for WorldGround<'_> {
    /// Part 74: whether a place on the map of where the hero can go is by `p` (`REACH_ACROSS` across, `REACH_UP` up or
    /// down); not said when the map stopped at its most places short of it, or there is no map.
    fn reaches(&mut self, edits: &Edits, p: V3) -> Option<bool> {
        if self.kept.is_none() && self.made.is_none() {
            let (pack, hero) = self.reach_from?;
            let seeds = reach::entries(pack, edits, hero);
            self.made = Some(reach::Map::build(self.view, edits, pack, &seeds));
        }
        let map = self.kept.or(self.made.as_ref())?;
        let near = map.nodes.iter().any(|n| (n.at[0] - p[0]).hypot(n.at[2] - p[2]) <= REACH_ACROSS && (n.at[1] - p[1]).abs() <= REACH_UP);
        if near {
            Some(true)
        } else if map.bounded {
            None
        } else {
            Some(false)
        }
    }

    fn floor(&mut self, x: f32, z: f32, near_y: f32) -> Option<f32> {
        query::floor_under(self.view.world, [x, near_y, z]).map(|f| f.y)
    }

    fn stand(&mut self, edits: &Edits, x: f32, z: f32, near_y: f32, size: f32) -> Result<V3, String> {
        let others = query::occupants(edits);
        query::stands(self.view, &others, x, z, near_y + 2.5f32.max(size), size)
    }

    /// Lines cast level all round the point (`RAYS` of them) a little over the ground there; the nearest wall they meet,
    /// its face from the hits on either side of the nearest (a flat face: the foot of the point on it), else the line's
    /// own way back.
    fn wall(&mut self, edits: &Edits, p: V3, reach: f32) -> Option<Wall> {
        let y0 = query::floor_under(self.view.world, p).map_or(p[1], |f| f.y);
        let dir = |k: usize| {
            let a = (k as f32 * 360.0 / RAYS as f32).to_radians();
            [a.sin(), a.cos()]
        };
        let found: Vec<Option<(f32, V3, String)>> = (0..RAYS)
            .map(|k| {
                let low = self.ray(edits, [p[0], y0 + LOW, p[2]], dir(k), reach)?;
                let word = wall_word(&low.2)?;
                if low.2["what"] == json!("ground") {
                    let high = self.ray(edits, [p[0], y0 + HIGH, p[2]], dir(k), reach + STEEP_RUN)?;
                    if high.0 > low.0 + STEEP_RUN {
                        return None;
                    }
                }
                Some((low.0, low.1, word))
            })
            .collect();
        let (k, best) = found.iter().enumerate().filter_map(|(k, f)| f.as_ref().map(|f| (k, f))).min_by(|a, b| a.1 .0.total_cmp(&b.1 .0))?;
        let d = dir(k);
        let (mut out, mut at) = ([-d[0], -d[1]], [best.1[0], best.1[2]]);
        if let (Some(a), Some(b)) = (&found[(k + RAYS - 1) % RAYS], &found[(k + 1) % RAYS]) {
            if a.2 == best.2 && b.2 == best.2 {
                if let Some(t) = unit([b.1[0] - a.1[0], b.1[2] - a.1[2]]) {
                    let mut n = [t[1], -t[0]];
                    if n[0] * (p[0] - best.1[0]) + n[1] * (p[2] - best.1[2]) < 0.0 {
                        n = [-n[0], -n[1]];
                    }
                    let s = (p[0] - a.1[0]) * t[0] + (p[2] - a.1[2]) * t[1];
                    let foot = [a.1[0] + t[0] * s, a.1[2] + t[1] * s];
                    if (foot[0] - best.1[0]).hypot(foot[1] - best.1[2]) < 1.0 {
                        out = n;
                        at = foot;
                    }
                }
            }
        }
        Some(Wall { at: [at[0], p[1], at[1]], out, what: best.2.clone() })
    }

    /// The catalogue's `model PACK OBJECT about X x Y x Z` line (or a kit piece's, `kit PACK KIND model OBJECT about ...`
    /// or `kit PACK KIND scenery TREE LEAF PIECE about ...`).
    fn catalog_size(&mut self, thing: &Thing) -> Option<V3> {
        let numbers = match *thing {
            Thing::Model { pack, object } => vec![pack, object],
            Thing::Scenery { pack, tree, leaf, piece } => vec![pack, tree, leaf, piece],
            _ => return None,
        };
        if let Some(s) = self.sizes.get(&numbers) {
            return *s;
        }
        let key: Vec<String> = match *thing {
            Thing::Model { pack, object } => vec![pack.to_string(), "model".into(), object.to_string()],
            Thing::Scenery { pack, tree, leaf, piece } => vec![pack.to_string(), "scenery".into(), tree.to_string(), leaf.to_string(), piece.to_string()],
            _ => return None,
        };
        let found = self.lines().iter().find_map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            let ours = match w.first() {
                Some(&"model") => key[1] == "model" && w.get(1) == Some(&key[0].as_str()) && w.get(2) == Some(&key[2].as_str()),
                Some(&"kit") => w.get(1) == Some(&key[0].as_str()) && w.len() > key.len() + 1 && w[3..2 + key.len()].iter().zip(&key[1..]).all(|(a, b)| a == b),
                _ => false,
            };
            if !ours {
                return None;
            }
            let i = w.iter().position(|x| *x == "about")?;
            let n = |k: usize| w.get(i + k)?.trim_end_matches(',').parse::<f32>().ok();
            Some([n(1)?, n(3)?, n(5)?])
        });
        self.sizes.insert(numbers, found);
        found
    }
}

// --- A placement's JSON -----------------------------------------------------------------------------------------------

/// The keys a `"place"` object has.
pub const KEYS: [&str; 18] = ["near", "side", "gap", "wall", "reach", "ring", "round", "radius", "angle", "along", "every", "from", "count", "at", "facing", "within", "strict", "index"];

const FIX: &str = "give \"place\": {\"near\": ID, \"side\": \"front\"}, {\"wall\": true}, {\"ring\": 8, \"round\": ID, \"radius\": 6}, {\"along\": PATH, \"every\": 5} or {\"at\": [x, y, z]}, with \"facing\" (docs/LEVEL-AI.md, Put it by something)";

fn number(m: &Map<String, J>, k: &str) -> Result<Option<f32>, Why> {
    match m.get(k) {
        None | Some(J::Null) => Ok(None),
        Some(v) => v.as_f64().map(|f| f as f32).filter(|f| f.is_finite()).map(Some).ok_or_else(|| why(format!("\"{k}\": {v} isn't a number"), format!("give \"{k}\" as a number"))),
    }
}

fn three(v: &J) -> Option<V3> {
    let a = v.as_array()?;
    (a.len() == 3).then_some(())?;
    let n: Vec<f32> = a.iter().map(|x| x.as_f64().map(|f| f as f32)).collect::<Option<_>>()?;
    Some([n[0], n[1], n[2]])
}

/// A piece (its id), a point ([x, y, z]) or the hero's start ("start").
fn target(k: &str, v: &J) -> Result<Target, Why> {
    if let Some(id) = v.as_u64() {
        return u32::try_from(id).map(Target::Piece).map_err(|_| why(format!("\"{k}\": {v} isn't an id"), "give a piece's id"));
    }
    if v.as_str() == Some("start") {
        return Ok(Target::Start);
    }
    three(v).map(Target::Point).ok_or_else(|| why(format!("\"{k}\": {v} isn't a piece, a point or the start"), format!("give \"{k}\": a piece's id, [x, y, z], or \"start\" (the hero's start)")))
}

fn side(v: Option<&J>) -> Result<Option<Side>, Why> {
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(None) };
    Ok(Some(match v.as_str() {
        Some("front") => Side::Front,
        Some("behind" | "back") => Side::Behind,
        Some("left") => Side::Left,
        Some("right") => Side::Right,
        Some("top" | "on") => Side::Top,
        _ => return Err(why(format!("\"side\": {v} isn't a side"), "give \"side\": \"front\", \"behind\", \"left\", \"right\" or \"top\" (of a path: \"left\" or \"right\")")),
    }))
}

fn facing(v: &J) -> Result<Facing, Why> {
    Ok(match v.as_str() {
        Some("out") => Facing::Out,
        Some("in") => Facing::In,
        Some("along") => Facing::Along,
        Some("back") => Facing::Back,
        Some("same") => Facing::Same,
        _ => Facing::Toward(target("facing", v).map_err(|(e, _)| why(e, "give \"facing\": a piece's id, [x, y, z], \"start\", or \"out\", \"in\", \"along\", \"back\" or \"same\""))?),
    })
}

/// A placement from its JSON object (an operation's `"place"`).
pub fn relation(v: &J) -> Result<Relation, Why> {
    let J::Object(m) = v else { return Err(why(format!("\"place\": {v} isn't an object"), FIX)) };
    if let Some(k) = m.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(why(format!("\"place\" has \"{k}\", which isn't one of its keys"), format!("its keys are {}", KEYS.join(", "))));
    }
    let given = |k: &str| m.get(k).is_some_and(|v| !v.is_null());
    let ways: Vec<&str> = ["near", "wall", "ring", "along", "at"].into_iter().filter(|k| given(k)).collect();
    if ways.len() > 1 {
        return Err(why(format!("\"place\" says where in more than one way ({})", ways.join(", ")), "give one of near, wall, ring, along or at (facing goes with any)"));
    }
    let positive = |k: &str, what: &str| -> Result<f32, Why> {
        match number(m, k)? {
            Some(n) if n > 0.0 => Ok(n),
            Some(n) => Err(why(format!("\"{k}\": {n} isn't above 0"), format!("give \"{k}\": {what}"))),
            None => Err(why(format!("\"place\" with \"{}\" needs \"{k}\"", ways[0]), format!("give \"{k}\": {what}"))),
        }
    };
    let how = match ways.first().copied() {
        None => How::Here,
        Some("near") => How::By { target: target("near", &m["near"])?, side: side(m.get("side"))?.unwrap_or(Side::Front) },
        Some("wall") => How::Wall {
            from: match &m["wall"] {
                J::Bool(true) => None,
                v => Some(three(v).ok_or_else(|| why(format!("\"wall\": {v} isn't true or a point"), "give \"wall\": true (the nearest wall to where it is) or [x, y, z] (to that point)"))?),
            },
            reach: number(m, "reach")?.unwrap_or(lp::REACH).max(0.5),
        },
        Some("ring") => {
            let count = m["ring"].as_u64().filter(|n| (1..=lp::MOST as u64).contains(n)).ok_or_else(|| why(format!("\"ring\": {} isn't how many (1 to {})", m["ring"], lp::MOST), "give \"ring\": 8 (how many go round)"))?;
            let round = m.get("round").filter(|v| !v.is_null()).ok_or_else(|| why("a ring needs \"round\": what it goes round", "give \"round\": a piece's id, [x, y, z] or \"start\""))?;
            How::Ring { round: target("round", round)?, count: count as usize, radius: positive("radius", "how far from the middle")?, start: number(m, "angle")?.unwrap_or(0.0) }
        }
        Some("along") => {
            let path = match &m["along"] {
                v if v.as_u64().is_some() => Along::Piece(u32::try_from(v.as_u64().unwrap_or(0)).unwrap_or(u32::MAX)),
                J::Array(a) if a.iter().all(|p| three(p).is_some()) => Along::Points(a.iter().filter_map(three).collect()),
                v => return Err(why(format!("\"along\": {v} isn't a path's id or a list of points"), "give \"along\": a path piece's id, or [[x, y, z], [x, y, z], ...]")),
            };
            let count = match m.get("count") {
                None | Some(J::Null) => None,
                Some(v) => Some(v.as_u64().filter(|n| *n >= 1).ok_or_else(|| why(format!("\"count\": {v} isn't how many"), "give \"count\": 1 or more, or leave it out for the whole path"))? as usize),
            };
            let from = number(m, "from")?.unwrap_or(0.0);
            if from < 0.0 {
                return Err(why(format!("\"from\": {from} is before the path's start"), "give \"from\": 0 or more (how far along the first goes)"));
            }
            How::Along { path, every: positive("every", "how far apart along the path")?, from, count, side: side(m.get("side"))? }
        }
        Some(_) => How::At(three(&m["at"]).ok_or_else(|| why(format!("\"at\": {} isn't a point", m["at"]), "give \"at\": [x, y, z]"))?),
    };
    if given("side") && !matches!(how, How::By { .. } | How::Along { .. }) {
        return Err(why("\"side\" goes with near or along", "leave out \"side\", or put it by something (\"near\": ID)"));
    }
    let index = match m.get("index") {
        None | Some(J::Null) => None,
        Some(v) => Some(v.as_u64().ok_or_else(|| why(format!("\"index\": {v} isn't a whole number"), "give \"index\": 0 for the first spot"))? as usize),
    };
    let strict = match m.get("strict") {
        None | Some(J::Null) => false,
        Some(J::Bool(b)) => *b,
        Some(v) => return Err(why(format!("\"strict\": {v} isn't true or false"), "give \"strict\": true to refuse a spot that isn't free instead of moving it")),
    };
    let gap = number(m, "gap")?;
    if gap.is_some_and(|g| g < 0.0) {
        return Err(why("\"gap\" is below 0", "give \"gap\": 0 or more (between their sides)"));
    }
    Ok(Relation {
        how,
        facing: m.get("facing").filter(|v| !v.is_null()).map(facing).transpose()?,
        gap,
        within: number(m, "within")?,
        strict,
        index,
    })
}

fn r2(v: f32) -> J {
    let x = (f64::from(v) * 100.0).round() / 100.0;
    json!(if x == 0.0 { 0.0 } else { x })
}

fn at(p: V3) -> J {
    J::Array(p.iter().map(|&v| r2(v)).collect())
}

/// Where a placement put a piece, as its answer has it.
pub fn placed_json(p: &Placed) -> J {
    let mut v = json!({"id": p.id, "at": at(p.at), "turn": at(p.turn)});
    if let Some(f) = &p.faces {
        v["facing"] = json!(f);
    }
    if let Some(on) = p.on {
        v["on"] = json!(on);
    }
    if let Some(w) = &p.against {
        v["against"] = json!(w);
    }
    if let Some(m) = &p.moved {
        v["moved"] = json!({"asked": at(m.wanted), "distance": r2(m.distance), "why": m.why});
    }
    if let Some(r) = p.reaches {
        v["reaches"] = json!(r);
    }
    if !p.notes.is_empty() {
        v["notes"] = json!(p.notes);
    }
    v
}

// --- A placement in words ---------------------------------------------------------------------------------------------

/// How a placement is written in words (`--level-place WORLD WORDS...`, a script's `place WORDS`).
pub const WORDS: &str = "THING WHERE [facing ID|X Y Z|start|out|in|along|back|same] [gap G] [within R] [strict] [index K], THING a kind with its words (lamp, character 910 3, chest 909 1, model 909 4) or piece ID (moved) or turn ID (turned only); WHERE near ID|X Y Z|start [front|behind|left|right|top], front|behind|left|right|top of ID|X Y Z|start, wall [X Y Z] [reach R], ring N round ID|X Y Z|start radius R [angle A], along ID|X Y Z X Y Z ... every N [from D] [count N] [left|right], at X Y Z, or here";

/// Words split at spaces, a quoted part kept whole (its quotes kept).
pub fn split_words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for c in s.chars() {
        match c {
            _ if escaped => {
                cur.push(c);
                escaped = false;
            }
            '\\' if quoted => {
                cur.push(c);
                escaped = true;
            }
            '"' => {
                cur.push(c);
                quoted = !quoted;
            }
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

const WHERE: [&str; 12] = ["near", "wall", "ring", "along", "at", "here", "front", "behind", "left", "right", "top", "facing"];

/// A placement in words read as an operation's JSON: `{"op": "add", "kind": ..., "place": {...}}`, a move's or a turn's.
pub fn words_op(words: &[String]) -> Result<J, Why> {
    let bad = |e: String| why(e, format!("write it as {WORDS}"));
    let num = |w: Option<&String>| w.and_then(|x| x.parse::<f32>().ok());
    let mut place = Map::new();
    let mut op = Map::new();
    let mut i;
    match words.first().map(String::as_str) {
        Some(k @ ("piece" | "move" | "turn")) => {
            let id = words.get(1).and_then(|w| w.parse::<u32>().ok()).ok_or_else(|| bad(format!("{k} needs the piece's id")))?;
            op.insert("op".into(), json!(if k == "turn" { "turn" } else { "move" }));
            op.insert("id".into(), json!(id));
            i = 2;
            if words.len() <= i {
                return Err(bad(format!("{k} {id} doesn't say where (near, front of, wall, ring, along, at or here) or facing what")));
            }
        }
        Some(_) => {
            let Some(end) = words.iter().position(|w| WHERE.contains(&w.as_str())) else {
                return Err(bad("the words don't say where (near, front of, wall, ring, along, at or here) or facing what".into()));
            };
            if end == 0 {
                return Err(bad("the words start with where, not with what is placed".into()));
            }
            op.insert("op".into(), json!("add"));
            op.insert("kind".into(), json!(words[..end].join(" ")));
            i = end;
        }
        None => return Err(bad("there is nothing to place".into())),
    }
    // A target: a piece's id, three numbers (a point) or start; how many words it took.
    let target = |k: usize| -> Option<(J, usize)> {
        let w = words.get(k)?;
        if w == "start" {
            return Some((json!("start"), 1));
        }
        if let (Some(x), Some(y), Some(z)) = (num(words.get(k)), num(words.get(k + 1)), num(words.get(k + 2))) {
            return Some((json!([x, y, z]), 3));
        }
        w.parse::<u32>().ok().map(|id| (json!(id), 1))
    };
    let put = |place: &mut Map<String, J>, k: &str, v: J| -> Result<(), Why> {
        if place.insert(k.to_string(), v).is_some() {
            return Err(bad(format!("{k} is given twice")));
        }
        Ok(())
    };
    while i < words.len() {
        let w = words[i].as_str();
        i += 1;
        match w {
            "near" => {
                let (t, n) = target(i).ok_or_else(|| bad("near needs a piece's id, X Y Z or start".into()))?;
                put(&mut place, "near", t)?;
                i += n;
                if let Some(s) = words.get(i).filter(|s| matches!(s.as_str(), "front" | "behind" | "left" | "right" | "top")) {
                    put(&mut place, "side", json!(s))?;
                    i += 1;
                }
            }
            "front" | "behind" | "left" | "right" | "top" if words.get(i).is_some_and(|x| x == "of") => {
                let (t, n) = target(i + 1).ok_or_else(|| bad(format!("{w} of needs a piece's id, X Y Z or start")))?;
                put(&mut place, "near", t)?;
                put(&mut place, "side", json!(w))?;
                i += 1 + n;
            }
            "left" | "right" if place.contains_key("along") => put(&mut place, "side", json!(w))?,
            "wall" => {
                match target(i) {
                    Some((t, 3)) => {
                        put(&mut place, "wall", t)?;
                        i += 3;
                    }
                    _ => put(&mut place, "wall", json!(true))?,
                }
            }
            "reach" | "radius" | "angle" | "every" | "from" | "gap" | "within" => {
                let n = num(words.get(i)).ok_or_else(|| bad(format!("{w} needs a number")))?;
                put(&mut place, w, json!(n))?;
                i += 1;
            }
            "count" | "index" | "ring" => {
                let n = words.get(i).and_then(|x| x.parse::<u64>().ok()).ok_or_else(|| bad(format!("{w} needs a whole number")))?;
                put(&mut place, w, json!(n))?;
                i += 1;
            }
            "round" => {
                let (t, n) = target(i).ok_or_else(|| bad("round needs a piece's id, X Y Z or start".into()))?;
                put(&mut place, "round", t)?;
                i += n;
            }
            "along" => {
                let mut pts = Vec::new();
                while let (Some(x), Some(y), Some(z)) = (num(words.get(i)), num(words.get(i + 1)), num(words.get(i + 2))) {
                    pts.push(json!([x, y, z]));
                    i += 3;
                }
                if pts.is_empty() {
                    let id = words.get(i).and_then(|x| x.parse::<u32>().ok()).ok_or_else(|| bad("along needs a path's id or points X Y Z X Y Z ...".into()))?;
                    put(&mut place, "along", json!(id))?;
                    i += 1;
                } else {
                    put(&mut place, "along", J::Array(pts))?;
                }
            }
            "at" => {
                let (t, n) = target(i).filter(|(_, n)| *n == 3).ok_or_else(|| bad("at needs X Y Z".into()))?;
                put(&mut place, "at", t)?;
                i += n;
            }
            "here" => {}
            "facing" => {
                let f = match words.get(i).map(String::as_str) {
                    Some(f @ ("out" | "in" | "along" | "back" | "same")) => (json!(f), 1),
                    _ => target(i).ok_or_else(|| bad("facing needs a piece's id, X Y Z, start, out, in, along, back or same".into()))?,
                };
                put(&mut place, "facing", f.0)?;
                i += f.1;
            }
            "strict" => put(&mut place, "strict", json!(true))?,
            "name" if op["op"] == json!("add") => {
                let n = words.get(i).ok_or_else(|| bad("name needs the name".into()))?;
                op.insert("name".into(), json!(n.trim_matches('"')));
                i += 1;
            }
            other => return Err(bad(format!("\"{other}\" isn't a word a placement takes"))),
        }
    }
    op.insert("place".into(), J::Object(place));
    Ok(J::Object(op))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::World;
    use neopets_sim::level_ops::{self as ops, Op};

    /// The flat test stage (its round wall at 50 from the middle, its rocks), a well (a solid cylinder at 30 0 0), a
    /// box, a path, a character and a sheet of deep water.
    const LEVEL: &str = "neo-rs level 1
start at 0 0 -30 turn 0 0 0
solid 1 cylinder at 30 0 0 size 3 1.2 3
name 1 \"Well\"
solid 2 box at -30 0 30 size 6 3 6
path 3 dirt width 2 at -20 0 -20 points 0 0 0 20 0 0
add 4 character 1026 3 at 30 0 20 turn 90 0 0
water 5 deep at 30 1 -30 size 10 2 10
lamp 6 at 0 0 0
chest 7 909 1 at 0 0 40
";

    fn world() -> (World, Edits) {
        let (edits, errors) = Edits::parse(LEVEL);
        assert!(errors.is_empty(), "{errors:?}");
        let mut w = World::test_stage(91000);
        w.apply_edits(&edits);
        (w, edits)
    }

    fn close(a: f32, b: f32, by: f32) -> bool {
        (a - b).abs() <= by
    }

    fn angle_close(a: f32, b: f32) -> bool {
        let d = (a - b).rem_euclid(360.0);
        d < 0.1 || d > 359.9
    }

    #[test]
    fn a_ring_round_the_well_stands_on_the_ground_facing_out_or_in() {
        let (w, _) = world();
        let v = View::bare(&w);
        let mut g = WorldGround::with_catalog(&v, Vec::new());
        for (face, flip) in [("out", 0.0), ("in", 180.0)] {
            let rel = relation(&json!({"ring": 8, "round": 1, "radius": 6, "facing": face})).unwrap();
            let o = ops::run_with(LEVEL, 91000, true, &[Op::Place { op: Box::new(Op::AddLine { text: "lamp _".into(), id: None }), how: rel }], &|_: &str, _: &Edits| Vec::new(), Some(&mut g));
            assert!(o.ok, "{:?}", o.answers);
            let placed = &o.answers[0].as_ref().unwrap().placed;
            assert_eq!(placed.len(), 8);
            for p in placed {
                assert!(close((p.at[0] - 30.0).hypot(p.at[2]), 6.0, 0.02) && p.at[1] == 0.0 && p.moved.is_none(), "{p:?}");
                let out = (p.at[0] - 30.0).atan2(p.at[2]).to_degrees();
                assert!(angle_close(p.turn[0], out + flip), "{face}: {p:?}");
            }
        }
    }

    #[test]
    fn against_the_stage_wall_or_a_box_its_back_to_it() {
        let (w, e) = world();
        let v = View::bare(&w);
        let mut g = WorldGround::with_catalog(&v, Vec::new());
        // The chest at 0 0 40: the stage's round wall is 10 north (+z); its back 0.1 off it, facing the middle.
        let mut e1 = e.clone();
        let p = lp::place(&mut e1, 7, &relation(&json!({"wall": true})).unwrap(), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], 0.0, 0.1) && close(p.at[2], 50.0 - 1.5 - 0.1, 0.1), "{p:?}");
        assert!(angle_close(p.turn[0], 180.0) || (p.turn[0].abs() - 180.0).abs() < 2.0, "{p:?}");
        assert_eq!(p.against.as_deref(), Some("a solid of the world"));
        // From a point east of the box (its east side at x -27): its own side, exactly.
        let mut e2 = e.clone();
        let p = lp::place(&mut e2, 7, &relation(&json!({"wall": [-22, 0, 30]})).unwrap(), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], -27.0 + 1.6, 0.01) && close(p.at[2], 30.0, 0.01), "{p:?}");
        assert!(angle_close(p.turn[0], 90.0), "{p:?}");
        assert_eq!(p.against.as_deref(), Some("piece 2 (box)"));
        // The world's lines find the box too (its id and kind), within the rays' reach.
        let wall = g.wall(&e, [-22.0, 0.0, 30.0], 20.0).unwrap();
        assert!(close(wall.at[0], -27.0, 0.05) && close(wall.at[2], 30.0, 0.3) && wall.out[0] > 0.99, "{wall:?}");
        assert_eq!(wall.what, "piece 2 (box)");
        assert!(g.wall(&e, [0.0, 0.0, 0.0], 5.0).is_none());
    }

    #[test]
    fn in_front_along_a_path_and_out_of_the_water() {
        let (w, e) = world();
        let v = View::bare(&w);
        let mut g = WorldGround::with_catalog(&v, vec!["model 909 4 about 2.0 x 3.0 x 4.0 solid (Test)".into(), "kit 909 wall scenery 1 2 3 about 6.0 x 4.0 x 1.0, 2 there (Test)".into()]);
        // Another character in front of piece 4 (it faces +x) facing it.
        let mut e1 = e.clone();
        e1.pieces.insert(8, e1.pieces[&4].clone());
        let p = lp::place(&mut e1, 8, &relation(&json!({"near": 4, "side": "front", "gap": 2, "facing": 4})).unwrap(), false, &mut g).unwrap().remove(0);
        assert!(close(p.at[0], 30.0 + 1.2 + 2.0 + 1.2, 0.01) && close(p.at[2], 20.0, 0.01), "{p:?}");
        assert!(angle_close(p.turn[0], -90.0), "{p:?}");
        // Lamps along the path every 5: on its line.
        let mut e2 = e.clone();
        let placed = lp::place(&mut e2, 6, &relation(&json!({"along": 3, "every": 5, "facing": "along"})).unwrap(), true, &mut g).unwrap();
        let xs: Vec<f32> = placed.iter().map(|p| p.at[0]).collect();
        assert_eq!(xs.len(), 5, "{placed:?}");
        for (k, p) in placed.iter().enumerate() {
            assert!(close(p.at[0], -20.0 + 5.0 * k as f32, 0.02) && close(p.at[2], -20.0, 0.02) && angle_close(p.turn[0], 90.0), "{p:?}");
        }
        // Asked for in the deep water: moved out of it, and said why.
        let mut e3 = e.clone();
        let p = lp::place(&mut e3, 6, &relation(&json!({"at": [30, 0, -30]})).unwrap(), false, &mut g).unwrap().remove(0);
        let m = p.moved.as_ref().expect("moved");
        assert!(m.why.contains("water"), "{p:?}");
        assert!((p.at[0] - 30.0).abs() >= 5.0 || (p.at[2] + 30.0).abs() >= 5.0, "{p:?}");
        assert!(placed_json(&p)["moved"]["why"].as_str().is_some_and(|w| w.contains("water")));
        // Strict: refused.
        assert!(lp::place(&mut e.clone(), 6, &relation(&json!({"at": [30, 0, -30], "strict": true})).unwrap(), false, &mut g).is_err());
        // The catalogue's sizes: model 909 4 (2 x 3 x 4); kit scenery 909 1 2 3 (6 x 4 x 1).
        assert_eq!(g.catalog_size(&Thing::Model { pack: 909, object: 4 }), Some([2.0, 3.0, 4.0]));
        assert_eq!(g.catalog_size(&Thing::Scenery { pack: 909, tree: 1, leaf: 2, piece: 3 }), Some([6.0, 4.0, 1.0]));
        assert_eq!(g.catalog_size(&Thing::Model { pack: 909, object: 5 }), None);
    }

    #[test]
    fn placements_read_from_json_and_words() {
        assert_eq!(relation(&json!({"near": 4, "side": "left", "gap": 2})).unwrap(), Relation { gap: Some(2.0), ..Relation::new(How::By { target: Target::Piece(4), side: Side::Left }) });
        assert_eq!(relation(&json!({"near": [1, 2, 3]})).unwrap().how, How::By { target: Target::Point([1.0, 2.0, 3.0]), side: Side::Front });
        assert_eq!(relation(&json!({"wall": true, "facing": "in"})).unwrap(), Relation { facing: Some(Facing::In), ..Relation::new(How::Wall { from: None, reach: lp::REACH }) });
        assert_eq!(relation(&json!({"ring": 8, "round": "start", "radius": 6, "angle": 45})).unwrap().how, How::Ring { round: Target::Start, count: 8, radius: 6.0, start: 45.0 });
        assert_eq!(
            relation(&json!({"along": [[0, 0, 0], [5, 0, 0]], "every": 2, "side": "right", "count": 3})).unwrap().how,
            How::Along { path: Along::Points(vec![[0.0; 3], [5.0, 0.0, 0.0]]), every: 2.0, from: 0.0, count: Some(3), side: Some(Side::Right) }
        );
        assert_eq!(relation(&json!({"facing": "start"})).unwrap(), Relation { facing: Some(Facing::Toward(Target::Start)), ..Relation::new(How::Here) });
        for bad in [json!({"near": 1, "wall": true}), json!({"ring": 8, "round": 1}), json!({"radious": 6}), json!({"near": "x"}), json!({"at": [1, 2]}), json!({"along": 3}), json!({"wall": true, "side": "left"}), json!(3)] {
            let (e, f) = relation(&bad).unwrap_err();
            assert!(!e.is_empty() && !f.is_empty(), "{bad}");
        }
        let w = |s: &str| words_op(&split_words(s)).unwrap();
        assert_eq!(w("lamp ring 8 round 1 radius 6 facing out"), json!({"op": "add", "kind": "lamp", "place": {"ring": 8, "round": 1, "radius": 6.0, "facing": "out"}}));
        assert_eq!(w("character 910 3 front of 4 gap 2 facing 4"), json!({"op": "add", "kind": "character 910 3", "place": {"near": 4, "side": "front", "gap": 2.0, "facing": 4}}));
        assert_eq!(w("piece 7 wall"), json!({"op": "move", "id": 7, "place": {"wall": true}}));
        assert_eq!(w("turn 7 facing start"), json!({"op": "turn", "id": 7, "place": {"facing": "start"}}));
        assert_eq!(w("lamp along 3 every 5 left"), json!({"op": "add", "kind": "lamp", "place": {"along": 3, "every": 5.0, "side": "left"}}));
        assert_eq!(w("lamp along 0 0 0 10 0 0 every 5"), json!({"op": "add", "kind": "lamp", "place": {"along": [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], "every": 5.0}}));
        assert_eq!(w("lamp near 1 2 3 top"), json!({"op": "add", "kind": "lamp", "place": {"near": [1.0, 2.0, 3.0], "side": "top"}}));
        assert_eq!(w("sign \"Go left\" near 2 name \"Post\""), json!({"op": "add", "kind": "sign \"Go left\"", "name": "Post", "place": {"near": 2}}));
        for bad in ["", "near 2", "lamp near", "lamp ring x", "lamp fly 3", "piece x wall"] {
            assert!(words_op(&split_words(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn whether_the_hero_gets_there_is_part_74s_map() {
        // A pen of four boxes 6 high (his jump is 3.2) round -32 0 0, shut on every side.
        let text = format!("{LEVEL}solid 20 box at -32 0 -5.5 size 12 6 1\nsolid 21 box at -32 0 5.5 size 12 6 1\nsolid 22 box at -37.5 0 0 size 1 6 10\nsolid 23 box at -26.5 0 0 size 1 6 10\n");
        let (e, errors) = Edits::parse(&text);
        assert!(errors.is_empty(), "{errors:?}");
        let mut w = World::test_stage(91000);
        w.apply_edits(&e);
        let v = View::bare(&w);
        let map = reach::Map::build(&v, &e, 91000, &[("start".to_string(), [0.0, 0.0, -30.0])]);
        let mut g = WorldGround::with_catalog(&v, Vec::new()).with_map(&map);
        let lamp = |at: [f32; 3]| Op::Place { op: Box::new(Op::AddLine { text: "lamp _".into(), id: None }), how: relation(&json!({"at": at})).unwrap() };
        let o = ops::run_with(&text, 91000, true, &[lamp([-20.0, 0.0, 0.0]), lamp([-32.0, 0.0, 0.0])], &|_: &str, _: &Edits| Vec::new(), Some(&mut g));
        assert!(o.ok, "{:?}", o.answers);
        let outside = o.answers[0].as_ref().unwrap();
        let inside = o.answers[1].as_ref().unwrap();
        assert_eq!(outside.placed[0].reaches, Some(true), "{outside:?}");
        assert!(outside.warnings.is_empty(), "{outside:?}");
        assert_eq!((inside.placed[0].at, inside.placed[0].reaches), ([-32.0, 0.0, 0.0], Some(false)), "{inside:?}");
        assert!(inside.warnings.iter().any(|w| w.contains("where the hero can't get to")), "{inside:?}");
        assert_eq!(placed_json(&inside.placed[0])["reaches"], json!(false));
        assert!(lp::said(&inside.placed[0]).ends_with("where the hero can't get to"));
        // On top of a piece, or with no map, it isn't said.
        let mut e1 = e.clone();
        let top = lp::place(&mut e1, 6, &relation(&json!({"near": 2, "side": "top"})).unwrap(), false, &mut g).unwrap().remove(0);
        assert_eq!(top.reaches, None, "{top:?}");
        let mut bare = WorldGround::with_catalog(&v, Vec::new());
        let p = lp::place(&mut e1, 6, &relation(&json!({"at": [-20, 0, 0]})).unwrap(), false, &mut bare).unwrap().remove(0);
        assert_eq!(p.reaches, None, "{p:?}");
    }
}
