//! Pieces copied out of a world and put into another (docs/EDITOR-ROADMAP.md part 33; this build's own editor
//! feature, as Unity's copy and paste, its prefabs and its exported packages, not the game's): the pieces as level
//! text, the ids they name among themselves changed to match where they are put, and a whole world of the user's in
//! one file.

use crate::level_edit::{Action, BlockDo, ChestShot, Clip, Edits, GameKind, HazardEnd, MoveRule, Moves, Piece, PuzzleKind, SpawnAt, TalkWho, Test, Trigger, HEADER};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// The first line of copied pieces' text (the editor's clipboard and a prefab file).
pub const PIECES_HEADER: &str = "neo-rs pieces 1";
/// The first line of a world file.
pub const WORLD_HEADER: &str = "neo-rs world 1";

/// Pieces copied out of a world: the world they came from, their middle when copied (across, the middle of their
/// places; up, the lowest of them; a prefab's is 0 0 0), the pieces by their ids there, the names the user gave them,
/// and the animation names they use (their characters' own, and the hero's that their actions play).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Copied {
    pub from: u32,
    pub middle: [f32; 3],
    pub pieces: BTreeMap<u32, Piece>,
    pub names: BTreeMap<u32, String>,
    pub anim_names: BTreeMap<(Option<u32>, String), u32>,
}

/// A place in a piece that names something: another piece by its id, a point of a world (a `go`: the world and the
/// point), or a world a `warp` goes to.
pub enum Ref<'a> {
    Id(&'a mut u32),
    Go(&'a mut u32, &'a mut u32),
    Warp(&'a mut u32),
}

/// The actions a piece holds: an event's, a talk's nodes', a door's.
pub fn actions_mut(p: &mut Piece) -> Vec<&mut Action> {
    match p {
        Piece::Event(e) => e.actions.iter_mut().collect(),
        Piece::Talk(t) => t.nodes.values_mut().flat_map(|n| n.actions.iter_mut()).collect(),
        Piece::Door(d) => vec![&mut d.to],
        _ => Vec::new(),
    }
}

/// Each place in action `a` (and its `if` tests) that names a piece by its id (part 88: the ids a list's pick stands
/// in for).
pub fn action_ids(a: &mut Action, f: &mut dyn FnMut(&mut u32)) {
    action_refs(a, &mut |r| {
        if let Ref::Id(x) = r {
            f(x);
        }
    });
}

/// Each place in test `t` that names a piece by its id (part 88).
pub fn test_ids(t: &mut Test, f: &mut dyn FnMut(&mut u32)) {
    test_refs(t, &mut |r| {
        if let Ref::Id(x) = r {
            f(x);
        }
    });
}

fn action_refs(a: &mut Action, f: &mut dyn FnMut(Ref)) {
    let opt = |o: &mut Option<u32>, f: &mut dyn FnMut(Ref)| {
        if let Some(v) = o {
            f(Ref::Id(v));
        }
    };
    match a {
        Action::Go { pack, point } | Action::Exit { pack, point } => f(Ref::Go(pack, point)),
        Action::Warp { pack, .. } => f(Ref::Warp(pack)),
        Action::Show(t) | Action::Hide(t) | Action::Fight(t) | Action::Break(t) | Action::Home { who: t, .. } => f(Ref::Id(t)),
        Action::Spawn { id, .. } | Action::Shop { id, .. } | Action::Glide { id, .. } | Action::Hazard { id, .. } | Action::Effect { id, .. } | Action::Game { id, .. } | Action::Mode { id, .. } | Action::Finish { id, .. } => f(Ref::Id(id)),
        // Part 45: a mover; an added model's clip (a disc world's placed object is its own number).
        Action::Mover { id, .. } | Action::Animate { id, object: false, .. } => f(Ref::Id(id)),
        // Part 53: the puzzle pieces, and a point a block is put on.
        Action::Gate { id, .. } | Action::Flip { id, .. } | Action::Turn { id, .. } | Action::React { id, .. } => f(Ref::Id(id)),
        Action::Block { id, go } => {
            f(Ref::Id(id));
            if let BlockDo::To(p) = go {
                f(Ref::Id(p));
            }
        }
        Action::Checkpoint(p) | Action::Drop(p) => f(Ref::Id(p)),
        // Part 88: the list a pick picks from.
        Action::Pick(t) => f(Ref::Id(t)),
        // Part 89: the piece a spawn copies, where it comes, the list it joins and the way it follows; a despawn's.
        Action::SpawnCopy(x) => {
            f(Ref::Id(&mut x.id));
            if let Some(SpawnAt::Piece(p)) = &mut x.at {
                f(Ref::Id(p));
            }
            opt(&mut x.list, f);
            if let Some(Moves { rule: MoveRule::Follow(way), .. }) = &mut x.moves {
                way.iter_mut().for_each(|p| f(Ref::Id(p)));
            }
        }
        Action::Despawn(t) => opt(t, f),
        // A dig site's map (part 48): this world's dig, or another world's (as a go names its point).
        Action::Map { world: None, dig } => f(Ref::Id(dig)),
        Action::Map { world: Some(w), dig } => f(Ref::Go(w, dig)),
        Action::Hurt { from, .. } => opt(from, f),
        // Part 50: the character the monster bar is on.
        Action::Bar { id, .. } => opt(id, f),
        Action::If(tests) => {
            for t in tests {
                test_refs(t, f);
            }
        }
        Action::Camera { id, at, .. } => {
            f(Ref::Id(id));
            opt(at, f);
        }
        Action::Walk { who, point, .. } => {
            opt(who, f);
            f(Ref::Id(point));
        }
        Action::Place { id, point } | Action::Move { id, point, .. } => {
            f(Ref::Id(id));
            f(Ref::Id(point));
        }
        Action::Face { who, at } => {
            opt(who, f);
            opt(at, f);
        }
        Action::Sound { at, .. } | Action::Loop { at, .. } => opt(at, f),
        Action::Anim { who, .. } => opt(who, f),
        Action::Ride { path, at, .. } => {
            f(Ref::Id(path));
            opt(at, f);
        }
        Action::Track { keys, at, .. } => {
            for (_, c) in keys.iter_mut() {
                f(Ref::Id(c));
            }
            opt(at, f);
        }
        _ => {}
    }
}

fn test_refs(t: &mut Test, f: &mut dyn FnMut(Ref)) {
    if let Test::Alive { id, .. } | Test::Hp { id, .. } | Test::Near { id, .. } | Test::Score { id, .. } | Test::Switch { id, .. } | Test::Gate { id, .. } | Test::Facing { id, .. } | Test::Dig { id, .. } | Test::Spawned { id: Some(id), .. } | Test::Hits { id, .. } = t {
        f(Ref::Id(id));
    }
}

/// Each place in piece `p` that names another piece, a world's point or a world.
pub fn refs(p: &mut Piece, f: &mut dyn FnMut(Ref)) {
    match p {
        Piece::Added(a) => {
            if let Some(w) = &mut a.walks {
                f(Ref::Id(w));
            }
        }
        Piece::Event(e) => {
            match &mut e.trigger {
                Trigger::Talk(t) | Trigger::Locked(t) | Trigger::Pickup(t) | Trigger::Defeat(t) | Trigger::Broken(t) | Trigger::Cleared { id: t, .. } | Trigger::Bought(Some(t)) | Trigger::Enters(t) | Trigger::Won(t) | Trigger::Lost(t) | Trigger::Switched { id: t, .. } | Trigger::Dug(t) | Trigger::Button { mode: Some(t), .. } | Trigger::Gone(t) | Trigger::HitPiece { id: t, .. } => f(Ref::Id(t)),
                // Part 90: a touch's pieces.
                Trigger::Touch { a, b, .. } => {
                    for s in [a, b] {
                        if let crate::level_edit::Toucher::Piece(t) = s {
                            f(Ref::Id(t));
                        }
                    }
                }
                _ => {}
            }
            for t in &mut e.tests {
                test_refs(t, f);
            }
        }
        // A user's quest's steps' markers (part 49).
        Piece::Quest(q) => {
            for m in q.steps.values_mut().filter_map(|s| s.marker.as_mut()) {
                f(Ref::Id(m));
            }
        }
        Piece::Talk(t) => {
            if let TalkWho::Added(c) = &mut t.who {
                f(Ref::Id(c));
            }
            for x in &mut t.tests {
                test_refs(x, f);
            }
        }
        Piece::Dig(d) => {
            if let Some(m) = &mut d.map {
                f(Ref::Id(m));
            }
        }
        Piece::Chest(c) => {
            if let ChestShot::Cameras(a, b) = &mut c.shot {
                f(Ref::Id(a));
                if let Some(b) = b {
                    f(Ref::Id(b));
                }
            }
        }
        Piece::Breakable(b) => {
            if let Some(a) = &mut b.after {
                f(Ref::Id(a));
            }
        }
        Piece::Water(w) => {
            if let Some(b) = &mut w.back {
                f(Ref::Id(b));
            }
        }
        Piece::Cut(k) => {
            if let Some(b) = &mut k.back {
                f(Ref::Id(b));
            }
        }
        Piece::Boss(b) => {
            if let Some(n) = &mut b.back {
                f(Ref::Id(n));
            }
        }
        Piece::Shop(s) => {
            if let Some(k) = &mut s.keeper {
                f(Ref::Id(k));
            }
        }
        Piece::Game(g) => match &mut g.kind {
            GameKind::Wheel { model: Some(m), .. } => f(Ref::Id(m)),
            GameKind::Trial { finish: Some(p), .. } => f(Ref::Id(p)),
            GameKind::Find { things, spots, .. } => {
                for t in things.iter_mut().chain(spots.iter_mut()) {
                    f(Ref::Id(t));
                }
            }
            GameKind::Targets { things, .. } => {
                for t in things {
                    f(Ref::Id(t));
                }
            }
            GameKind::Delivery { from, to, .. } => {
                if let Some(c) = from {
                    f(Ref::Id(c));
                }
                f(Ref::Id(to));
            }
            _ => {}
        },
        Piece::Climb(x) => {
            if let Some(m) = &mut x.model {
                f(Ref::Id(m));
            }
        }
        Piece::Mover(m) => {
            for t in &mut m.things {
                f(Ref::Id(t));
            }
        }
        // Part 88: a list's pieces.
        Piece::List(l) => {
            for m in &mut l.members {
                f(Ref::Id(m));
            }
        }
        // Part 50: the disc sign a sign's words go on.
        Piece::Sign(s) => {
            if let Some(m) = &mut s.on {
                f(Ref::Id(m));
            }
        }
        // Part 53: a puzzle piece's looks, and the switches a gate's `by` names.
        Piece::Puzzle(x) => {
            for m in [&mut x.model, &mut x.other].into_iter().flatten() {
                f(Ref::Id(m));
            }
            if let PuzzleKind::Gate { by, .. } = &mut x.kind {
                for b in by {
                    f(Ref::Id(b));
                }
            }
        }
        Piece::Hazard(h) => {
            if let Some(m) = &mut h.model {
                f(Ref::Id(m));
            }
            match &mut h.end {
                Some(HazardEnd::Kill(Some(p)) | HazardEnd::Deadly { to: Some(p), .. } | HazardEnd::Drop(p)) => f(Ref::Id(p)),
                _ => {}
            }
        }
        _ => {}
    }
    for a in actions_mut(p) {
        action_refs(a, f);
    }
}

fn moved(p: &mut Piece, by: [f32; 3]) {
    let place = p.place_mut();
    for k in 0..3 {
        place.at[k] += by[k];
    }
}

impl Copied {
    /// Pieces `ids` of `edits` (world `pack`; ids it doesn't have are left out), with their names and the animation
    /// names they use.
    pub fn of(edits: &Edits, pack: u32, ids: &[u32]) -> Copied {
        let pieces: BTreeMap<u32, Piece> = ids.iter().filter_map(|id| edits.pieces.get(id).map(|p| (*id, p.clone()))).collect();
        let names = edits.names.iter().filter(|(id, _)| pieces.contains_key(id)).map(|(id, n)| (*id, n.clone())).collect();
        let mut hero: BTreeSet<String> = BTreeSet::new();
        for p in pieces.values() {
            let mut p = p.clone();
            for a in actions_mut(&mut p) {
                if let Action::Anim { who: None, anim: Clip::Named(n), .. } = a {
                    hero.insert(n.clone());
                }
            }
        }
        let anim_names = edits
            .anim_names
            .iter()
            .filter(|((who, n), _)| match who {
                Some(id) => pieces.contains_key(id),
                None => hero.contains(n),
            })
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        let mut middle = [0.0; 3];
        if !pieces.is_empty() {
            let ats: Vec<[f32; 3]> = pieces.values().map(|p| p.place().at).collect();
            let span = |k: usize| {
                let (lo, hi) = ats.iter().fold((f32::MAX, f32::MIN), |(lo, hi), a| (lo.min(a[k]), hi.max(a[k])));
                (lo, hi)
            };
            let ((x0, x1), (y0, _), (z0, z1)) = (span(0), span(1), span(2));
            middle = [(x0 + x1) / 2.0, y0, (z0 + z1) / 2.0];
        }
        Copied { from: pack, middle, pieces, names, anim_names }
    }

    /// Moved so that their middle is 0 0 0 (a prefab's pieces are about its middle).
    pub fn centred(mut self) -> Copied {
        let by = self.middle.map(|v| -v);
        for p in self.pieces.values_mut() {
            moved(p, by);
        }
        self.middle = [0.0; 3];
        self
    }

    /// Their text: `neo-rs pieces 1`, `from PACK`, `middle X Y Z`, then the pieces' lines as a level file has them.
    pub fn to_text(&self) -> String {
        let e = Edits { pieces: self.pieces.clone(), names: self.names.clone(), anim_names: self.anim_names.clone(), ..Edits::default() };
        let body = e.write();
        let body = body.strip_prefix(HEADER).unwrap_or(&body).trim_start_matches(['\r', '\n']);
        let m = self.middle;
        let mut s = String::new();
        let _ = writeln!(s, "{PIECES_HEADER}");
        let _ = writeln!(s, "from {}", self.from);
        let _ = writeln!(s, "middle {} {} {}", m[0], m[1], m[2]);
        s.push_str(body);
        s
    }

    /// Reads their text (`to_text`'s form). A line that can't be read, or one that isn't a piece's (a world's name,
    /// its start), is an error, with its line number.
    pub fn read(text: &str) -> Result<Copied, String> {
        let mut out = Copied::default();
        let mut body = String::new();
        let mut header = false;
        for (i, raw) in text.lines().enumerate() {
            let t = raw.trim();
            let w: Vec<&str> = t.split_whitespace().collect();
            let line = if t.is_empty() || t.starts_with('#') {
                String::new()
            } else if !header {
                header = true;
                if t != PIECES_HEADER {
                    return Err(format!("line {}: expected \"{PIECES_HEADER}\" first", i + 1));
                }
                HEADER.to_string()
            } else if w.first() == Some(&"from") {
                out.from = w.get(1).and_then(|v| v.parse().ok()).ok_or_else(|| format!("line {}: from takes a world's number", i + 1))?;
                String::new()
            } else if w.first() == Some(&"middle") {
                let v: Vec<f32> = w[1..].iter().filter_map(|v| v.parse().ok()).collect();
                if v.len() != 3 || w.len() != 4 {
                    return Err(format!("line {}: middle takes X Y Z", i + 1));
                }
                out.middle = [v[0], v[1], v[2]];
                String::new()
            } else {
                t.to_string()
            };
            body.push_str(&line);
            body.push('\n');
        }
        if !header {
            return Err(format!("expected \"{PIECES_HEADER}\" first"));
        }
        let (edits, errors) = Edits::parse(&body);
        if let Some(e) = errors.first() {
            return Err(format!("line {}: {}", e.line, e.message));
        }
        if edits.level.is_some() || edits.start.is_some() || edits.terrain.is_some() || !edits.objects.is_empty() || !edits.scenery.is_empty() {
            return Err("copied pieces hold pieces only (no world lines: name, ground, sky, start, terrain, the disc's objects)".into());
        }
        out.pieces = edits.pieces;
        out.names = edits.names;
        out.anim_names = edits.anim_names;
        Ok(out)
    }

    /// Put into `edits` (world `pack`), moved by `by`. Each piece gets the next free id (in the order of their old
    /// ids), and the ids they name among themselves are changed to match; a `go` to a point among them goes to the
    /// new point in this world. Ids of pieces that weren't copied are kept (in the world they came from they are the
    /// same pieces). Their names and animation names come with them; the hero's only where this world hasn't given
    /// that name yet. Returns the new ids, in the old ids' order.
    pub fn paste(&self, edits: &mut Edits, pack: u32, by: [f32; 3]) -> Vec<u32> {
        let first = edits.next_id();
        let map: BTreeMap<u32, u32> = self.pieces.keys().enumerate().map(|(k, &id)| (id, first + k as u32)).collect();
        for (old, p) in &self.pieces {
            let mut p = p.clone();
            moved(&mut p, by);
            refs(&mut p, &mut |r| match r {
                Ref::Id(id) => {
                    if let Some(&n) = map.get(id) {
                        *id = n;
                    }
                }
                Ref::Go(world, point) => {
                    if *world == self.from {
                        if let Some(&n) = map.get(point) {
                            *world = pack;
                            *point = n;
                        }
                    }
                }
                Ref::Warp(_) => {}
            });
            // A quest's name is its own in a world (part 49): one put where its name is taken gets a number after it.
            if let Piece::Quest(q) = &mut p {
                let taken = |n: &str| edits.pieces.values().any(|x| matches!(x, Piece::Quest(o) if o.name == n));
                if taken(&q.name) {
                    let base = q.name.clone();
                    q.name = (2..1000).map(|k| format!("{base} {k}")).find(|n| !taken(n)).unwrap_or(base);
                }
            }
            edits.pieces.insert(map[old], p);
        }
        for (id, n) in &self.names {
            if let Some(&new) = map.get(id) {
                edits.names.insert(new, n.clone());
            }
        }
        for ((who, n), &v) in &self.anim_names {
            match who {
                Some(id) => {
                    if let Some(&new) = map.get(id) {
                        edits.anim_names.insert((Some(new), n.clone()), v);
                    }
                }
                None => {
                    edits.anim_names.entry((None, n.clone())).or_insert(v);
                }
            }
        }
        map.values().copied().collect()
    }
}

/// A world's pieces given another number (a world file brought in as a new world): its `go`s and `warp`s to itself go
/// to the new number.
pub fn rehome(edits: &mut Edits, from: u32, to: u32) {
    for p in edits.pieces.values_mut() {
        refs(p, &mut |r| match r {
            Ref::Go(world, _) | Ref::Warp(world) if *world == from => *world = to,
            _ => {}
        });
    }
}

/// A world file: the world it was made from, its level file's text, and its land file's bytes (sculpted ground).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldFile {
    pub from: u32,
    pub level: String,
    pub land: Option<Vec<u8>>,
}

/// Lines of base64 in a world file.
const LAND_LINE: usize = 76;

impl WorldFile {
    /// Its text: `neo-rs world 1`, `from PACK`, `level N` and the level file's N lines as they are, then (with sculpted
    /// ground) `land N` and N lines of the land file in base64.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "{WORLD_HEADER}");
        let _ = writeln!(s, "from {}", self.from);
        let lines: Vec<&str> = self.level.lines().collect();
        let _ = writeln!(s, "level {}", lines.len());
        for l in &lines {
            s.push_str(l);
            s.push('\n');
        }
        if let Some(land) = &self.land {
            let b = base64(land);
            let rows: Vec<&str> = b.as_bytes().chunks(LAND_LINE).map(|c| std::str::from_utf8(c).unwrap_or("")).collect();
            let _ = writeln!(s, "land {}", rows.len());
            for r in rows {
                s.push_str(r);
                s.push('\n');
            }
        }
        s
    }

    /// Reads a world file (`to_text`'s form).
    pub fn read(text: &str) -> Result<WorldFile, String> {
        let lines: Vec<&str> = text.lines().collect();
        let mut out = WorldFile::default();
        let mut k = 0;
        let word = |k: usize| lines.get(k).map(|l| l.trim().split_whitespace().collect::<Vec<_>>()).unwrap_or_default();
        if lines.first().map(|l| l.trim()) != Some(WORLD_HEADER) {
            return Err(format!("line 1: expected \"{WORLD_HEADER}\" first"));
        }
        k += 1;
        if let ["from", n] = word(k)[..] {
            out.from = n.parse().map_err(|_| format!("line {}: from takes a world's number", k + 1))?;
            k += 1;
        }
        let count = |k: usize, what: &str| -> Result<usize, String> {
            match word(k)[..] {
                [w, n] if w == what => n.parse().map_err(|_| format!("line {}: {what} takes how many lines follow", k + 1)),
                _ => Err(format!("line {}: expected \"{what} N\"", k + 1)),
            }
        };
        let n = count(k, "level")?;
        k += 1;
        if k + n > lines.len() {
            return Err(format!("line {}: the level's {n} lines aren't all there", k));
        }
        out.level = lines[k..k + n].iter().map(|l| format!("{l}\n")).collect();
        k += n;
        while lines.get(k).is_some_and(|l| l.trim().is_empty()) {
            k += 1;
        }
        if k < lines.len() {
            let n = count(k, "land")?;
            k += 1;
            if k + n > lines.len() {
                return Err(format!("line {}: the land's {n} lines aren't all there", k));
            }
            let b: String = lines[k..k + n].iter().map(|l| l.trim()).collect();
            out.land = Some(unbase64(&b).ok_or_else(|| format!("line {}: the land's lines aren't base64", k + 1))?);
        }
        Ok(out)
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Bytes as base64 (the standard alphabet, padded).
pub fn base64(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= c.len() {
                s.push(B64[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// Base64 back to bytes; None if it isn't base64.
pub fn unbase64(s: &str) -> Option<Vec<u8>> {
    let s = s.trim_end_matches('=');
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for ch in s.bytes() {
        let v = B64.iter().position(|&b| b == ch)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    (bits < 6).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORLD: &str = "neo-rs level 1
start at 0 0 0 turn 0 0 0
add 3 character 910 3 at 5 0 5 turn 0 0 0
point 4 at 8 0 2 turn 90 0 0
talk 5 3 at 5 0 5
node 5 1 \"Lucy\" \"Hello!\" do show 3; walk 3 4
event 7 talk 3 at 5 0 5 turn 0 0 0 size 1 1 1 do show 3; walk 3 4; go 91000 4; go 91000 9; anim 3 wave; anim hero bow; warp 91000 0
point 9 at -20 0 -20 turn 0 0 0
hill 10 round at 30 0 30 turn 0 0 0 size 10 2 10
name 3 \"Lucy\"
animname 3 wave 12
animname hero bow 7
animname hero jig 9
";

    fn world() -> Edits {
        let (e, errors) = Edits::parse(WORLD);
        assert!(errors.is_empty(), "{errors:?}");
        e
    }

    #[test]
    fn copied_pieces_go_through_their_text_and_paste_with_the_ids_they_name_among_themselves() {
        let e = world();
        let c = Copied::of(&e, 91000, &[3, 4, 5, 7, 99]);
        assert_eq!(c.pieces.keys().copied().collect::<Vec<_>>(), vec![3, 4, 5, 7]);
        assert_eq!(c.middle, [6.5, 0.0, 3.5]);
        assert_eq!(c.names.get(&3).map(String::as_str), Some("Lucy"));
        // The character's own animation names, and the hero's that an action plays (not jig).
        assert_eq!(c.anim_names.keys().cloned().collect::<Vec<_>>(), vec![(None, "bow".to_string()), (Some(3), "wave".to_string())]);
        let text = c.to_text();
        assert!(text.starts_with("neo-rs pieces 1\nfrom 91000\nmiddle 6.5 0 3.5\n"), "{text}");
        assert_eq!(Copied::read(&text).as_ref(), Ok(&c));

        // Into another world, which has pieces up to 2 and its own hero bow.
        let (mut other, _) = Edits::parse("neo-rs level 1\npoint 2 at 0 0 0 turn 0 0 0\nanimname hero bow 3\n");
        let new = c.paste(&mut other, 91001, [10.0, 0.0, 0.0]);
        assert_eq!(new, vec![3, 4, 5, 6]);
        let Some(Piece::Talk(t)) = other.pieces.get(&5) else { panic!("{other:?}") };
        assert_eq!(t.who, TalkWho::Added(3));
        let Some(Piece::Event(ev)) = other.pieces.get(&6) else { panic!() };
        assert_eq!(ev.trigger, Trigger::Talk(3));
        assert_eq!(ev.place.at, [15.0, 0.0, 5.0]);
        assert_eq!(ev.actions[1], Action::Walk { who: Some(3), point: 4, wait: false });
        // A go to a point copied goes to the new one here; to one that wasn't, still to the old world's.
        assert_eq!(ev.actions[2], Action::Go { pack: 91001, point: 4 });
        assert_eq!(ev.actions[3], Action::Go { pack: 91000, point: 9 });
        assert_eq!(ev.actions[6], Action::Warp { pack: 91000, entry: 0 });
        assert_eq!(other.names.get(&3).map(String::as_str), Some("Lucy"));
        assert_eq!(other.anim_names.get(&(Some(3), "wave".to_string())), Some(&12));
        assert_eq!(other.anim_names.get(&(None, "bow".to_string())), Some(&3), "the world's own hero bow is kept");
        // What was pasted reads back from the level file.
        let (back, errors) = Edits::parse(&other.write());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(back.pieces, other.pieces);

        // Pasted into its own world again: new ids after the last, the go to the copied point to its copy.
        let mut same = world();
        let new = c.paste(&mut same, 91000, [0.0; 3]);
        assert_eq!(new, vec![11, 12, 13, 14]);
        let Some(Piece::Event(ev)) = same.pieces.get(&14) else { panic!() };
        assert_eq!(ev.actions[2], Action::Go { pack: 91000, point: 12 });
        assert_eq!(ev.actions[3], Action::Go { pack: 91000, point: 9 });
    }

    #[test]
    fn a_pasted_quest_points_to_the_copied_markers_and_keeps_a_name_of_its_own() {
        let (e, errors) = Edits::parse("neo-rs level 1\npoint 4 at 8 0 2 turn 0 0 0\npoint 9 at 1 0 1 turn 0 0 0\nquest 5 \"Errand\" at 0 0 0\nstep 5 1 \"Go\" marker 4\nstep 5 2 \"Back\" marker 9\n");
        assert!(errors.is_empty(), "{errors:?}");
        let c = Copied::of(&e, 91000, &[4, 5]);
        assert_eq!(Copied::read(&c.to_text()).as_ref(), Ok(&c));
        // Into its own world: the copy's first step points to the copied point, its second to the one left behind,
        // and its name is taken, so it gets a number after it.
        let mut same = e.clone();
        let new = c.paste(&mut same, 91000, [0.0; 3]);
        assert_eq!(new, vec![10, 11]);
        let Some(Piece::Quest(q)) = same.pieces.get(&11) else { panic!("{same:?}") };
        assert_eq!(q.name, "Errand 2");
        assert_eq!(q.steps.values().map(|s| s.marker).collect::<Vec<_>>(), vec![Some(10), Some(9)]);
        // Into a world without it: the name stays.
        let (mut other, _) = Edits::parse("neo-rs level 1\n");
        c.paste(&mut other, 91001, [0.0; 3]);
        assert!(other.pieces.values().any(|p| matches!(p, Piece::Quest(q) if q.name == "Errand")));
    }

    #[test]
    fn a_prefab_is_about_its_middle_and_bad_text_is_refused() {
        let c = Copied::of(&world(), 91000, &[3, 10]).centred();
        assert_eq!(c.middle, [0.0; 3]);
        assert_eq!(c.pieces[&3].place().at, [-12.5, 0.0, -12.5]);
        assert_eq!(c.pieces[&10].place().at, [12.5, 0.0, 12.5]);
        let mut e = Edits::default();
        c.paste(&mut e, 91002, [100.0, 2.0, 0.0]);
        assert_eq!(e.pieces[&1].place().at, [87.5, 2.0, -12.5]);
        assert!(Copied::read("neo-rs level 1\n").unwrap_err().contains("expected \"neo-rs pieces 1\" first"));
        assert!(Copied::read("neo-rs pieces 1\nname \"A world\"\n").unwrap_err().contains("pieces only"));
        assert!(Copied::read("neo-rs pieces 1\nmiddle 1 2\n").unwrap_err().starts_with("line 2:"));
        assert!(Copied::read("neo-rs pieces 1\nhill 1 nonsense\n").unwrap_err().starts_with("line 2:"));
    }

    #[test]
    fn a_world_file_holds_the_level_and_its_land_and_comes_home_to_a_new_number() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foob"), "Zm9vYg==");
        let all: Vec<u8> = (0..=255u8).chain(0..=200u8).collect();
        for n in 0..all.len() {
            assert_eq!(unbase64(&base64(&all[..n])).as_deref(), Some(&all[..n]));
        }
        assert_eq!(unbase64("Zm9v!"), None);
        let w = WorldFile { from: 91000, level: WORLD.to_string(), land: Some(all.clone()) };
        let text = w.to_text();
        assert!(text.starts_with("neo-rs world 1\nfrom 91000\nlevel 13\nneo-rs level 1\n"), "{text}");
        assert_eq!(WorldFile::read(&text), Ok(w));
        let flat = WorldFile { from: 91003, level: "neo-rs level 1\nname \"Flat\"\n".into(), land: None };
        assert_eq!(WorldFile::read(&flat.to_text()), Ok(flat));
        assert!(WorldFile::read("neo-rs world 1\nfrom 1\nlevel 5\nneo-rs level 1\n").unwrap_err().contains("aren't all there"));
        assert!(WorldFile::read("neo-rs level 1\n").is_err());

        let mut e = world();
        rehome(&mut e, 91000, 91004);
        let Some(Piece::Event(ev)) = e.pieces.get(&7) else { panic!() };
        assert_eq!(ev.actions[2], Action::Go { pack: 91004, point: 4 });
        assert_eq!(ev.actions[6], Action::Warp { pack: 91004, entry: 0 });
    }
}
