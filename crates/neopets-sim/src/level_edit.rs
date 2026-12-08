//! Level edits: what the in-game level editor saves (this build's own feature, the user's request
//! of 2026-12-08; not in the original game and from no spec). One file per level in
//! `private/levels/<pack>.txt`, always on (the user chose one private copy over mods). A file holds
//! only the user's own choices and numbers that name things on the player's disc (a pack, a placed
//! object's index, a character); nothing read from the disc is ever written into it.
//!
//! The level's own story scripts keep working because nothing of the disc is renumbered: an edit
//! names a placed object by its index, a hidden object keeps its slot, and the things the user
//! adds have ids of their own.
//!
//! Plain text, one thing per line, `#` starts a comment line:
//!
//! ```text
//! neo-rs level 1
//! name "Reed field west"
//! start at 0 0 0 turn 180 0 0
//! object 12 at 10.5 0 -3.25 turn 90 0 0
//! object 13 hide
//! scenery 0 6320 3 at -1850 41 1120 turn 45 0 0
//! scenery 0 7168 0 hide
//! add 1 model 909 4 at 1 2 3 size 2 2 2
//! add 2 character 910 3 at 4 0 4 hide
//! solid 3 ramp at 0 0 8 turn 90 0 0 size 4 2 6
//! event 4 box at 5 1 5 size 2 2 2 once if flag 300 off do show 2; flag 300 on; text "Look out!"
//! ```
//!
//! A `scenery` line names a piece of the level's own scenery mesh: the tree it is drawn from (0 for
//! the level tree, then the instances), the leaf's byte offset in that tree, and the piece's number
//! among the leaf's connected pieces (`pieces`). A moved piece's `at` is where the middle of its
//! bottom now stands; turn and size are about that point.
//!
//! A place is `at x y z` (world units), `turn yaw pitch roll` (degrees) and `size x y z` (scale for
//! things, the extent for solids and event areas); each part may be left out (0, 0 and 1). Lines
//! that can't be read are kept as errors with their line numbers and skipped, so one bad line
//! doesn't lose the rest of the level.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The first line of every file; the number is the format's version.
pub const HEADER: &str = "neo-rs level 1";

/// Where and how a thing stands: position, turn in degrees (yaw about the up axis, then pitch,
/// then roll) and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: [f32; 3],
    pub turn: [f32; 3],
    pub size: [f32; 3],
}

impl Default for Place {
    fn default() -> Self {
        Place { at: [0.0; 3], turn: [0.0; 3], size: [1.0; 3] }
    }
}

/// A change to one of the level's own placed objects (type 29), by its index.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ObjectEdit {
    /// The new place, or `None` to keep the disc's.
    pub place: Option<Place>,
    pub hidden: bool,
}

/// What an added thing is. Each names something on the player's disc by number.
#[derive(Clone, Debug, PartialEq)]
pub enum Thing {
    /// Placed object `object` of world pack `pack`, drawn here (its look only).
    Model { pack: u32, object: u32 },
    /// A character (townsfolk, critter or enemy): placement record `ordinal` of character region
    /// `region` (the developer menu's spawner names them the same way).
    Character { region: u32, ordinal: u32 },
    /// A pickup of item `id`.
    Item { id: u32 },
}

/// A thing the user put in the level.
#[derive(Clone, Debug, PartialEq)]
pub struct Added {
    pub thing: Thing,
    pub place: Place,
    /// Hidden until an event shows it.
    pub hidden: bool,
}

/// The shape of a solid or an event area. Each stands on its place's point (`at` is the middle
/// of the bottom face) and is sized by `size` (width, height, depth; a cylinder's width and depth
/// are its oval's). A ramp rises from its front edge (the place's turned −Z side) to its full
/// height at the back. Solids are boxes and ramps; event areas are boxes and cylinders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Box,
    Ramp,
    Cylinder,
}

/// A solid the user built: the hero stands on it and is stopped by it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub shape: Shape,
    pub place: Place,
}

/// What an event does, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Go to world `pack`, arriving at its entry record `entry`.
    Warp { pack: u32, entry: u32 },
    /// Show a text box with this line.
    Text(String),
    /// Show (or hide) an added thing by id.
    Show(u32),
    Hide(u32),
    /// Set or clear a story flag.
    Flag { flag: u32, on: bool },
}

/// An event area: when the hero walks in, its actions run.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub shape: Shape,
    pub place: Place,
    /// Runs only the first time.
    pub once: bool,
    /// Runs only while this story flag is set (`true`) or clear (`false`).
    pub needs: Option<(u32, bool)>,
    pub actions: Vec<Action>,
}

/// One user-made piece of a level, by id.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Added(Added),
    Solid(Solid),
    Event(Event),
}

/// A brand-new level's own settings (absent for an edited disc level).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct NewLevel {
    pub name: String,
}

/// Everything the editor saved for one level.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Edits {
    pub level: Option<NewLevel>,
    /// Where the hero arrives when the level starts from the editor or a warp with no entry.
    pub start: Option<Place>,
    /// Changes to the disc's placed objects, by object index.
    pub objects: BTreeMap<u32, ObjectEdit>,
    /// Changes to pieces of the level's own scenery mesh.
    pub scenery: BTreeMap<SceneryKey, ObjectEdit>,
    /// The user's pieces, by id (ids are never reused within a file).
    pub pieces: BTreeMap<u32, Piece>,
}

/// A piece of the level's scenery mesh: its tree (0 the level tree, then the instances, in the
/// order the pack lists them), its leaf's byte offset in that tree, and its number among the
/// leaf's connected pieces (`pieces`). None of these move when the story shows or hides other
/// leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SceneryKey {
    pub tree: u32,
    pub leaf: u32,
    pub piece: u32,
}

/// The connected pieces of a mesh: for each triangle, its piece's number. Triangles are joined
/// when they share a corner position (to 1/1000 of a unit, as a mesh repeats a corner for each of
/// its texture seams). Pieces are numbered by their first triangle, so the numbers depend only on
/// the mesh. Also returns how many pieces there are.
pub fn pieces(positions: &[[f32; 3]], indices: &[u32]) -> (Vec<u32>, u32) {
    let key = |p: [f32; 3]| p.map(|v| (v * 1000.0).round() as i64);
    // Each corner position's first vertex.
    let mut first: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    let root_of: Vec<usize> = positions.iter().enumerate().map(|(i, &p)| *first.entry(key(p)).or_insert(i)).collect();
    let mut parent: Vec<usize> = (0..positions.len()).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let tris: Vec<[usize; 3]> = indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]].map(|v| root_of.get(v as usize).copied().unwrap_or(0)))
        .collect();
    if positions.is_empty() {
        return (vec![0; tris.len()], u32::from(!tris.is_empty()));
    }
    for t in &tris {
        let a = find(&mut parent, t[0]);
        for &v in &t[1..] {
            let b = find(&mut parent, v);
            if a != b {
                parent[b] = a;
            }
        }
    }
    let mut number: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
    let mut out = Vec::with_capacity(tris.len());
    for t in &tris {
        let r = find(&mut parent, t[0]);
        let next = number.len() as u32;
        out.push(*number.entry(r).or_insert(next));
    }
    let count = number.len() as u32;
    (out, count)
}

/// A line that couldn't be read.
#[derive(Clone, Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub message: String,
}

impl Edits {
    /// Nothing changed and nothing added.
    pub fn is_empty(&self) -> bool {
        self.level.is_none() && self.start.is_none() && self.objects.is_empty() && self.scenery.is_empty() && self.pieces.is_empty()
    }

    /// The next free id for a new piece.
    pub fn next_id(&self) -> u32 {
        self.pieces.keys().next_back().map_or(1, |k| k + 1)
    }

    /// Reads a file's text. The lines that can't be read come back as errors; the rest are kept.
    pub fn parse(text: &str) -> (Edits, Vec<LineError>) {
        let mut edits = Edits::default();
        let mut errors = Vec::new();
        let mut header = false;
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if !header {
                header = true;
                if trimmed == HEADER {
                    continue;
                }
                errors.push(LineError { line, message: format!("expected \"{HEADER}\" first") });
                if trimmed.starts_with("neo-rs level") {
                    continue;
                }
                // Not a header at all: read it as a normal line.
            }
            if let Err(message) = read_line(&mut edits, trimmed) {
                errors.push(LineError { line, message });
            }
        }
        (edits, errors)
    }

    /// Writes the file's text (the form `parse` reads).
    pub fn write(&self) -> String {
        let mut s = String::new();
        s.push_str(HEADER);
        s.push('\n');
        if let Some(level) = &self.level {
            let _ = writeln!(s, "name {}", quote(&level.name));
        }
        if let Some(start) = &self.start {
            let _ = writeln!(s, "start{}", place_text(start, false));
        }
        for (index, edit) in &self.objects {
            let _ = write!(s, "object {index}");
            if let Some(place) = &edit.place {
                s.push_str(&place_text(place, false));
            }
            if edit.hidden {
                s.push_str(" hide");
            }
            s.push('\n');
        }
        for (k, edit) in &self.scenery {
            let _ = write!(s, "scenery {} {} {}", k.tree, k.leaf, k.piece);
            if let Some(place) = &edit.place {
                s.push_str(&place_text(place, false));
            }
            if edit.hidden {
                s.push_str(" hide");
            }
            s.push('\n');
        }
        for (id, piece) in &self.pieces {
            match piece {
                Piece::Added(a) => {
                    let _ = write!(s, "add {id} ");
                    match &a.thing {
                        Thing::Model { pack, object } => {
                            let _ = write!(s, "model {pack} {object}");
                        }
                        Thing::Character { region, ordinal } => {
                            let _ = write!(s, "character {region} {ordinal}");
                        }
                        Thing::Item { id } => {
                            let _ = write!(s, "item {id}");
                        }
                    }
                    s.push_str(&place_text(&a.place, false));
                    if a.hidden {
                        s.push_str(" hide");
                    }
                }
                Piece::Solid(solid) => {
                    let _ = write!(s, "solid {id} {}{}", shape_word(solid.shape), place_text(&solid.place, true));
                }
                Piece::Event(e) => {
                    let _ = write!(s, "event {id} {}{}", shape_word(e.shape), place_text(&e.place, true));
                    if e.once {
                        s.push_str(" once");
                    }
                    if let Some((flag, on)) = e.needs {
                        let _ = write!(s, " if flag {flag} {}", if on { "on" } else { "off" });
                    }
                    if !e.actions.is_empty() {
                        s.push_str(" do ");
                        let words: Vec<String> = e.actions.iter().map(action_text).collect();
                        s.push_str(&words.join("; "));
                    }
                }
            }
            s.push('\n');
        }
        s
    }
}

fn shape_word(shape: Shape) -> &'static str {
    match shape {
        Shape::Box => "box",
        Shape::Ramp => "ramp",
        Shape::Cylinder => "cylinder",
    }
}

fn action_text(a: &Action) -> String {
    match a {
        Action::Warp { pack, entry } => format!("warp {pack} {entry}"),
        Action::Text(t) => format!("text {}", quote(t)),
        Action::Show(id) => format!("show {id}"),
        Action::Hide(id) => format!("hide {id}"),
        Action::Flag { flag, on } => format!("flag {flag} {}", if *on { "on" } else { "off" }),
    }
}

/// ` at x y z turn a b c size x y z`, leaving out the parts at their defaults (`size` is always
/// written for solids and areas, whose size is their extent).
fn place_text(p: &Place, always_size: bool) -> String {
    let mut s = String::new();
    if p.at != [0.0; 3] {
        let _ = write!(s, " at {} {} {}", p.at[0], p.at[1], p.at[2]);
    }
    if p.turn != [0.0; 3] {
        let _ = write!(s, " turn {} {} {}", p.turn[0], p.turn[1], p.turn[2]);
    }
    if always_size || p.size != [1.0; 3] {
        let _ = write!(s, " size {} {} {}", p.size[0], p.size[1], p.size[2]);
    }
    s
}

/// A string in double quotes, with `\` and `"` escaped and line breaks as `\n`.
fn quote(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => {}
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// A word of a line: a bare word, a quoted string, or the `;` between actions.
#[derive(Clone, Debug, PartialEq)]
enum Word {
    Bare(String),
    Quoted(String),
    Semi,
}

fn words(line: &str) -> Result<Vec<Word>, String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == ';' {
            chars.next();
            out.push(Word::Semi);
        } else if c == '"' {
            chars.next();
            let mut s = String::new();
            let mut closed = false;
            while let Some(c) = chars.next() {
                match c {
                    '"' => {
                        closed = true;
                        break;
                    }
                    '\\' => match chars.next() {
                        Some('n') => s.push('\n'),
                        Some(c) => s.push(c),
                        None => return Err("a quote ends with \\".into()),
                    },
                    c => s.push(c),
                }
            }
            if !closed {
                return Err("a quote isn't closed".into());
            }
            out.push(Word::Quoted(s));
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() || c == ';' || c == '"' {
                    break;
                }
                s.push(c);
                chars.next();
            }
            out.push(Word::Bare(s));
        }
    }
    Ok(out)
}

/// Reads words one at a time.
struct Cursor {
    words: Vec<Word>,
    at: usize,
}

impl Cursor {
    fn peek(&self) -> Option<&Word> {
        self.words.get(self.at)
    }
    fn peek_bare(&self) -> Option<&str> {
        match self.peek() {
            Some(Word::Bare(s)) => Some(s),
            _ => None,
        }
    }
    fn bare(&mut self, what: &str) -> Result<String, String> {
        match self.words.get(self.at) {
            Some(Word::Bare(s)) => {
                self.at += 1;
                Ok(s.clone())
            }
            _ => Err(format!("expected {what}")),
        }
    }
    fn number<T: std::str::FromStr>(&mut self, what: &str) -> Result<T, String> {
        let w = self.bare(what)?;
        w.parse().map_err(|_| format!("{what} should be a number, not \"{w}\""))
    }
    fn float(&mut self, what: &str) -> Result<f32, String> {
        let v: f32 = self.number(what)?;
        if v.is_finite() { Ok(v) } else { Err(format!("{what} isn't a usable number")) }
    }
    fn three(&mut self, what: &str) -> Result<[f32; 3], String> {
        Ok([self.float(what)?, self.float(what)?, self.float(what)?])
    }
    fn quoted(&mut self, what: &str) -> Result<String, String> {
        match self.words.get(self.at) {
            Some(Word::Quoted(s)) => {
                self.at += 1;
                Ok(s.clone())
            }
            _ => Err(format!("expected {what} in double quotes")),
        }
    }
    fn on_off(&mut self) -> Result<bool, String> {
        match self.bare("on or off")?.as_str() {
            "on" => Ok(true),
            "off" => Ok(false),
            w => Err(format!("expected on or off, not \"{w}\"")),
        }
    }
    fn done(&self) -> bool {
        self.at >= self.words.len()
    }
    /// Reads the `at`, `turn` and `size` parts that follow, if any.
    fn place(&mut self) -> Result<Place, String> {
        let mut p = Place::default();
        loop {
            match self.peek_bare() {
                Some("at") => {
                    self.at += 1;
                    p.at = self.three("a position")?;
                }
                Some("turn") => {
                    self.at += 1;
                    p.turn = self.three("a turn")?;
                }
                Some("size") => {
                    self.at += 1;
                    p.size = self.three("a size")?;
                    if p.size.iter().any(|v| *v <= 0.0) {
                        return Err("a size must be above 0".into());
                    }
                }
                _ => return Ok(p),
            }
        }
    }
    fn shape(&mut self) -> Result<Shape, String> {
        match self.bare("a shape")?.as_str() {
            "box" => Ok(Shape::Box),
            "ramp" => Ok(Shape::Ramp),
            "cylinder" => Ok(Shape::Cylinder),
            w => Err(format!("\"{w}\" isn't a shape (box, ramp or cylinder)")),
        }
    }
    fn end(&self) -> Result<(), String> {
        match self.peek() {
            None => Ok(()),
            Some(Word::Bare(s)) | Some(Word::Quoted(s)) => Err(format!("didn't expect \"{s}\"")),
            Some(Word::Semi) => Err("didn't expect \";\"".into()),
        }
    }
}

fn read_line(edits: &mut Edits, line: &str) -> Result<(), String> {
    let mut c = Cursor { words: words(line)?, at: 0 };
    let keyword = c.bare("a keyword")?;
    match keyword.as_str() {
        "name" => {
            let name = c.quoted("the name")?;
            c.end()?;
            edits.level = Some(NewLevel { name });
        }
        "start" => {
            let place = c.place()?;
            c.end()?;
            edits.start = Some(place);
        }
        "object" => {
            let index: u32 = c.number("the object number")?;
            let mut edit = ObjectEdit::default();
            if matches!(c.peek_bare(), Some("at" | "turn" | "size")) {
                edit.place = Some(c.place()?);
            }
            if c.peek_bare() == Some("hide") {
                c.at += 1;
                edit.hidden = true;
            }
            c.end()?;
            if edits.objects.insert(index, edit).is_some() {
                return Err(format!("object {index} is listed twice"));
            }
        }
        "scenery" => {
            let key = SceneryKey { tree: c.number("the tree")?, leaf: c.number("the leaf")?, piece: c.number("the piece")? };
            let mut edit = ObjectEdit::default();
            if matches!(c.peek_bare(), Some("at" | "turn" | "size")) {
                edit.place = Some(c.place()?);
            }
            if c.peek_bare() == Some("hide") {
                c.at += 1;
                edit.hidden = true;
            }
            c.end()?;
            if edits.scenery.insert(key, edit).is_some() {
                return Err(format!("scenery {} {} {} is listed twice", key.tree, key.leaf, key.piece));
            }
        }
        "add" | "solid" | "event" => {
            let id: u32 = c.number("the id")?;
            if id == 0 {
                return Err("ids start at 1".into());
            }
            if edits.pieces.contains_key(&id) {
                return Err(format!("id {id} is used twice"));
            }
            let piece = match keyword.as_str() {
                "add" => {
                    let thing = match c.bare("what to add")?.as_str() {
                        "model" => Thing::Model { pack: c.number("the pack")?, object: c.number("the object")? },
                        "character" => Thing::Character { region: c.number("the region")?, ordinal: c.number("the record")? },
                        "item" => Thing::Item { id: c.number("the item")? },
                        w => return Err(format!("can't add \"{w}\"")),
                    };
                    let place = c.place()?;
                    let hidden = c.peek_bare() == Some("hide");
                    if hidden {
                        c.at += 1;
                    }
                    c.end()?;
                    Piece::Added(Added { thing, place, hidden })
                }
                "solid" => {
                    let shape = c.shape()?;
                    if shape == Shape::Cylinder {
                        return Err("a solid is a box or a ramp".into());
                    }
                    let place = c.place()?;
                    c.end()?;
                    Piece::Solid(Solid { shape, place })
                }
                _ => {
                    let shape = c.shape()?;
                    if shape == Shape::Ramp {
                        return Err("an event area is a box or a cylinder".into());
                    }
                    let place = c.place()?;
                    let mut event = Event { shape, place, once: false, needs: None, actions: Vec::new() };
                    loop {
                        match c.peek_bare() {
                            Some("once") => {
                                c.at += 1;
                                event.once = true;
                            }
                            Some("if") => {
                                c.at += 1;
                                if c.bare("flag")? != "flag" {
                                    return Err("expected \"if flag N on\" or \"if flag N off\"".into());
                                }
                                event.needs = Some((c.number("the flag number")?, c.on_off()?));
                            }
                            _ => break,
                        }
                    }
                    if !c.done() {
                        if c.bare("do")? != "do" {
                            return Err("expected \"do\" before the actions".into());
                        }
                        loop {
                            event.actions.push(read_action(&mut c)?);
                            match c.peek() {
                                Some(Word::Semi) => c.at += 1,
                                None => break,
                                _ => return Err("put \";\" between actions".into()),
                            }
                        }
                    }
                    Piece::Event(event)
                }
            };
            edits.pieces.insert(id, piece);
        }
        w => return Err(format!("unknown line \"{w}\"")),
    }
    Ok(())
}

fn read_action(c: &mut Cursor) -> Result<Action, String> {
    match c.bare("an action")?.as_str() {
        "warp" => Ok(Action::Warp { pack: c.number("the pack")?, entry: c.number("the entry")? }),
        "text" => Ok(Action::Text(c.quoted("the text")?)),
        "show" => Ok(Action::Show(c.number("the id")?)),
        "hide" => Ok(Action::Hide(c.number("the id")?)),
        "flag" => Ok(Action::Flag { flag: c.number("the flag number")?, on: c.on_off()? }),
        w => Err(format!("\"{w}\" isn't an action (warp, text, show, hide or flag)")),
    }
}

// ---- Shapes in the world (the sim's frame: +Y up, the hero's entry faces +Z) ----

use crate::contact::BoxShape;
use crate::hero::Vec3;

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: Vec3, k: f32) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

impl Place {
    /// The turned unit axes (x, y, z): yaw about +Y, then pitch about +X, then roll about +Z,
    /// applied roll first.
    pub fn axes(&self) -> [Vec3; 3] {
        let [y, p, r] = self.turn.map(f32::to_radians);
        let turn = |v: Vec3| -> Vec3 {
            // Roll about Z.
            let v = [v[0] * r.cos() - v[1] * r.sin(), v[0] * r.sin() + v[1] * r.cos(), v[2]];
            // Pitch about X.
            let v = [v[0], v[1] * p.cos() - v[2] * p.sin(), v[1] * p.sin() + v[2] * p.cos()];
            // Yaw about Y.
            [v[0] * y.cos() + v[2] * y.sin(), v[1], -v[0] * y.sin() + v[2] * y.cos()]
        };
        [turn([1.0, 0.0, 0.0]), turn([0.0, 1.0, 0.0]), turn([0.0, 0.0, 1.0])]
    }

    /// A point of the place's own frame (unscaled) in the world.
    pub fn point(&self, local: Vec3) -> Vec3 {
        let [x, y, z] = self.axes();
        add(self.at, add(mul(x, local[0]), add(mul(y, local[1]), mul(z, local[2]))))
    }

    /// A world point in the place's own frame (unscaled).
    pub fn local(&self, world: Vec3) -> Vec3 {
        let [x, y, z] = self.axes();
        let d = sub(world, self.at);
        [dot(d, x), dot(d, y), dot(d, z)]
    }

    /// The column-major 4x4 matrix (position, turn, then size), the layout of the world's
    /// placement matrices.
    pub fn matrix(&self) -> [f32; 16] {
        let [x, y, z] = self.axes();
        let [sx, sy, sz] = self.size;
        [
            x[0] * sx, x[1] * sx, x[2] * sx, 0.0,
            y[0] * sy, y[1] * sy, y[2] * sy, 0.0,
            z[0] * sz, z[1] * sz, z[2] * sz, 0.0,
            self.at[0], self.at[1], self.at[2], 1.0,
        ]
    }

    /// The place of a column-major matrix with no shear (a mirrored one keeps its mirror in a
    /// negative width).
    pub fn from_matrix(m: &[f32; 16]) -> Place {
        let col = |k: usize| -> Vec3 { [m[4 * k], m[4 * k + 1], m[4 * k + 2]] };
        let (mut cx, cy, cz) = (col(0), col(1), col(2));
        let (mut sx, sy, sz) = (length(cx), length(cy), length(cz));
        let det = cx[0] * (cy[1] * cz[2] - cy[2] * cz[1]) - cx[1] * (cy[0] * cz[2] - cy[2] * cz[0]) + cx[2] * (cy[0] * cz[1] - cy[1] * cz[0]);
        if det < 0.0 {
            sx = -sx;
            cx = mul(cx, -1.0);
        }
        let unit = |v: Vec3, s: f32| if s.abs() > 1e-12 { mul(v, 1.0 / s.abs()) } else { v };
        let (ex, ey, ez) = (unit(cx, sx), unit(cy, sy), unit(cz, sz));
        let pitch = (-ez[1]).clamp(-1.0, 1.0).asin();
        let (yaw, roll) = if pitch.cos().abs() > 1e-4 {
            (ez[0].atan2(ez[2]), ex[1].atan2(ey[1]))
        } else {
            // Looking straight up or down: put the turn in the yaw.
            ((-ex[2]).atan2(ex[0]), 0.0)
        };
        let deg = |v: f32| {
            let d = v.to_degrees();
            if d.abs() < 1e-4 { 0.0 } else { d }
        };
        Place { at: [m[12], m[13], m[14]], turn: [deg(yaw), deg(pitch), deg(roll)], size: [sx, sy, sz] }
    }
}

/// A ramp is walkable up to this slope (a box top counts as floor while its up axis is above
/// 0.9 upright: about 25.8 degrees).
pub const RAMP_LIMIT_DEGREES: f32 = 25.8;

impl Solid {
    /// The push boxes the hero meets (each a low corner, up axis V, side axes A and B and full
    /// extents along V, A and B). A box is one; a ramp is a slab whose top is the slope, as thick
    /// as the ramp is high so nothing is hollow, and a low block at the back under the slope's
    /// top end so the slab's leaning back face can't be walked under.
    pub fn boxes(&self) -> Vec<BoxShape> {
        let p = &self.place;
        let [x, y, z] = p.axes();
        let [w, h, d] = p.size;
        match self.shape {
            Shape::Ramp => {
                let l = h.hypot(d);
                // Up the slope and its upper normal, in the place's frame.
                let (u_l, n_l) = ([0.0, h / l, d / l], [0.0, d / l, -h / l]);
                let world = |v: Vec3| add(mul(x, v[0]), add(mul(y, v[1]), mul(z, v[2])));
                let (u, n) = (world(u_l), world(n_l));
                let front = p.point([0.0, 0.0, -d / 2.0]);
                let slab = BoxShape { origin: sub(sub(front, mul(n, h)), mul(x, w / 2.0)), axes: [n, x, u], extents: [h, w, l] };
                let back = (0.5f32).min(d * 0.25);
                let block = BoxShape {
                    origin: p.point([-w / 2.0, 0.0, d / 2.0 - back]),
                    axes: [y, x, z],
                    extents: [h * (1.0 - back / d), w, back],
                };
                vec![slab, block]
            }
            _ => vec![BoxShape { origin: p.point([-w / 2.0, 0.0, -d / 2.0]), axes: [y, x, z], extents: [h, w, d] }],
        }
    }

    /// The highest walkable top of this solid straight above or below (x, z) at or under
    /// `ceiling`: its height and upward normal.
    pub fn top(&self, x: f32, z: f32, ceiling: f32) -> Option<(f32, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for b in self.boxes() {
            let Some(hit) = box_top(&b, x, z) else { continue };
            if hit.0 <= ceiling + 1e-3 && best.is_none_or(|(h, _)| hit.0 > h) {
                best = Some(hit);
            }
        }
        best
    }
}

/// Where the vertical line through (x, z) meets a push box's top face, if it does and the face
/// looks up: (height, the face's normal).
pub fn box_top(b: &BoxShape, x: f32, z: f32) -> Option<(f32, Vec3)> {
    let [v, a, bb] = b.axes;
    if v[1] < 0.1 {
        return None;
    }
    let q = add(b.origin, mul(v, b.extents[0]));
    let y = q[1] - (v[0] * (x - q[0]) + v[2] * (z - q[2])) / v[1];
    let d = sub([x, y, z], b.origin);
    let (ea, eb) = (b.extents[1], b.extents[2]);
    let within = |t: f32, e: f32| if e >= 0.0 { (-1e-4..=e + 1e-4).contains(&t) } else { (e - 1e-4..=1e-4).contains(&t) };
    (within(dot(d, a), ea) && within(dot(d, bb), eb)).then_some((y, v))
}

/// How far under an event area's bottom a point still counts as in it: the area stands on the floor, and feet on
/// that floor are in it.
pub const EVENT_FLOOR_SLACK: f32 = 0.25;

impl Event {
    /// Whether a point is inside the event's area (feet up to `EVENT_FLOOR_SLACK` under its bottom count).
    pub fn contains(&self, point: Vec3) -> bool {
        let [x, y, z] = self.place.local(point);
        let [w, h, d] = self.place.size;
        if !(-EVENT_FLOOR_SLACK..=h).contains(&y) {
            return false;
        }
        match self.shape {
            Shape::Cylinder => (x / (w / 2.0)).powi(2) + (z / (d / 2.0)).powi(2) <= 1.0,
            _ => x.abs() <= w / 2.0 && z.abs() <= d / 2.0,
        }
    }
}

/// The events of one world in play: which areas the hero is in, and which have run since the world was entered.
/// An event runs when the hero walks in (it is not run again until he has left and comes back), only while its
/// flag test holds (in the area with the test failing, it runs as soon as the flag changes), and a `once` event
/// only the first time each visit. Areas the hero stands in when the world starts don't run: he arrived there,
/// he didn't walk in (so a warp onto another event doesn't send him straight on).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EventRun {
    inside: std::collections::BTreeSet<u32>,
    ran: std::collections::BTreeSet<u32>,
    started: bool,
}

impl EventRun {
    /// One tick, for the hero's feet at `feet` and the story flags (`flag`): the ids of the events to run now, in
    /// id order.
    pub fn step<'a>(&mut self, events: impl IntoIterator<Item = (u32, &'a Event)>, feet: Vec3, flag: impl Fn(u32) -> bool) -> Vec<u32> {
        let mut out = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (id, e) in events {
            seen.insert(id);
            if !e.contains(feet) {
                self.inside.remove(&id);
                continue;
            }
            if !self.started {
                self.inside.insert(id);
                continue;
            }
            if self.inside.contains(&id) || (e.once && self.ran.contains(&id)) {
                continue;
            }
            if let Some((f, on)) = e.needs {
                if flag(f) != on {
                    continue;
                }
            }
            self.inside.insert(id);
            self.ran.insert(id);
            out.push(id);
        }
        self.inside.retain(|id| seen.contains(id));
        self.started = true;
        out
    }

    /// The hero put somewhere (a warp's arrival): the areas he stands in count as entered, so they don't run.
    pub fn arrived<'a>(&mut self, events: impl IntoIterator<Item = (u32, &'a Event)>, feet: Vec3) {
        for (id, e) in events {
            if e.contains(feet) {
                self.inside.insert(id);
            }
        }
    }

    /// Whether the event has run this visit.
    pub fn has_run(&self, id: u32) -> bool {
        self.ran.contains(&id)
    }
}

/// A character's feet pushed out sideways from the user's solids it stands in (the boxes of `Solid::boxes`, a body
/// of radius `r`): enemies and townsfolk walk on the level's own paths, so the solids are walls to them, never
/// floors (one whose top is under the feet, or whose bottom is over the head, is left alone). Returns whether it
/// moved.
pub fn push_out_sideways(p: &mut Vec3, boxes: &[BoxShape], r: f32, height: f32) -> bool {
    let mut moved = false;
    for b in boxes {
        // The box's height range at this point (its up axis is near the world's for a box; a ramp's slab leans).
        let (top, bottom) = (0..8)
            .map(|k| {
                let c = add(
                    b.origin,
                    add(mul(b.axes[0], if k & 1 != 0 { b.extents[0] } else { 0.0 }), add(mul(b.axes[1], if k & 2 != 0 { b.extents[1] } else { 0.0 }), mul(b.axes[2], if k & 4 != 0 { b.extents[2] } else { 0.0 }))),
                );
                c[1]
            })
            .fold((f32::MIN, f32::MAX), |(t, bt), y| (t.max(y), bt.min(y)));
        if top <= p[1] + 0.3 || bottom >= p[1] + height {
            continue;
        }
        // The side faces of the box seen from above: the A and B axes flattened.
        let flat = |v: Vec3| {
            let l = v[0].hypot(v[2]);
            (l > 1e-4).then(|| [v[0] / l, 0.0, v[2] / l])
        };
        let (Some(a), Some(bb)) = (flat(b.axes[1]), flat(b.axes[2])) else { continue };
        // The box's footprint: its low corner's x and z and the two flattened extents.
        let ea = b.extents[1] * b.axes[1][0].hypot(b.axes[1][2]);
        let eb = b.extents[2] * b.axes[2][0].hypot(b.axes[2][2]);
        let d = sub(*p, b.origin);
        let (u, v) = (d[0] * a[0] + d[2] * a[2], d[0] * bb[0] + d[2] * bb[2]);
        let (u0, u1) = if ea >= 0.0 { (0.0, ea) } else { (ea, 0.0) };
        let (v0, v1) = if eb >= 0.0 { (0.0, eb) } else { (eb, 0.0) };
        if u <= u0 - r || u >= u1 + r || v <= v0 - r || v >= v1 + r {
            continue;
        }
        // Out through the nearest side.
        let sides = [(u - (u0 - r), mul(a, -1.0)), ((u1 + r) - u, a), (v - (v0 - r), mul(bb, -1.0)), ((v1 + r) - v, bb)];
        let (depth, n) = sides.into_iter().fold((f32::MAX, [0.0; 3]), |best, s| if s.0 < best.0 { s } else { best });
        *p = add(*p, mul(n, depth));
        moved = true;
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "neo-rs level 1
# a comment
name \"Reed \\\"field\\\" west\"
start at 0 0 0 turn 180 0 0
object 12 at 10.5 0 -3.25 turn 90 0 0
object 13 hide
scenery 0 6320 3 at -1850 41 1120 turn 45 0 0
scenery 1 0 0 hide
add 1 model 909 4 at 1 2 3 size 2 2 2
add 2 character 910 3 at 4 0 4 hide
add 5 item 98 at 1 0 1
solid 3 ramp at 0 0 8 turn 90 0 0 size 4 2 6
event 4 box at 5 1 5 size 2 2 2 once if flag 300 off do show 2; flag 300 on; text \"Look out!\\nRun.\"
";

    #[test]
    fn reads_every_kind_of_line() {
        let (e, errors) = Edits::parse(SAMPLE);
        assert_eq!(errors, vec![]);
        assert_eq!(e.level, Some(NewLevel { name: "Reed \"field\" west".into() }));
        assert_eq!(e.start.unwrap().turn, [180.0, 0.0, 0.0]);
        assert_eq!(e.objects[&12].place.unwrap().at, [10.5, 0.0, -3.25]);
        assert!(!e.objects[&12].hidden);
        assert_eq!(e.objects[&13], ObjectEdit { place: None, hidden: true });
        let k = SceneryKey { tree: 0, leaf: 6320, piece: 3 };
        assert_eq!(e.scenery[&k].place.unwrap().at, [-1850.0, 41.0, 1120.0]);
        assert_eq!(e.scenery[&SceneryKey { tree: 1, leaf: 0, piece: 0 }], ObjectEdit { place: None, hidden: true });
        assert_eq!(
            e.pieces[&1],
            Piece::Added(Added {
                thing: Thing::Model { pack: 909, object: 4 },
                place: Place { at: [1.0, 2.0, 3.0], turn: [0.0; 3], size: [2.0; 3] },
                hidden: false
            })
        );
        assert!(matches!(&e.pieces[&2], Piece::Added(a) if a.hidden && a.thing == Thing::Character { region: 910, ordinal: 3 }));
        assert!(matches!(&e.pieces[&3], Piece::Solid(s) if s.shape == Shape::Ramp && s.place.size == [4.0, 2.0, 6.0]));
        let Piece::Event(ev) = &e.pieces[&4] else { panic!() };
        assert!(ev.once);
        assert_eq!(ev.needs, Some((300, false)));
        assert_eq!(
            ev.actions,
            vec![Action::Show(2), Action::Flag { flag: 300, on: true }, Action::Text("Look out!\nRun.".into())]
        );
        assert_eq!(e.pieces[&5], Piece::Added(Added { thing: Thing::Item { id: 98 }, place: Place { at: [1.0, 0.0, 1.0], ..Place::default() }, hidden: false }));
        assert_eq!(e.next_id(), 6);
    }

    #[test]
    fn writes_what_it_reads() {
        let (e, _) = Edits::parse(SAMPLE);
        let text = e.write();
        let (again, errors) = Edits::parse(&text);
        assert_eq!(errors, vec![]);
        assert_eq!(again, e);
        assert_eq!(again.write(), text);
        assert!(text.starts_with("neo-rs level 1\n"));
        assert!(text.contains("object 13 hide\n"));
        assert!(text.contains("solid 3 ramp at 0 0 8 turn 90 0 0 size 4 2 6\n"));
    }

    #[test]
    fn a_mesh_splits_into_its_connected_pieces() {
        // Two quads that share no corner, the second drawn with its own copy of a corner (a
        // texture seam), and a triangle touching the first quad's corner.
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [5.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [6.0, 0.0, 1.0],
            [5.0, 0.0, 1.0],
            [6.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [2.0, 1.0, 2.0],
            [2.0, 0.0, 2.0],
        ];
        let indices = [4, 5, 6, 0, 1, 2, 0, 2, 3, 8, 7, 4, 9, 10, 11];
        let (each, count) = pieces(&positions, &indices);
        assert_eq!(count, 2);
        assert_eq!(each, vec![0, 1, 1, 0, 1]);
        assert_eq!(pieces(&[], &[]), (vec![], 0));
    }

    #[test]
    fn bad_lines_are_skipped_with_their_numbers() {
        let text = "neo-rs level 1\nobject x hide\nadd 1 model 909 4\nsolid 1 box\nevent 2 ramp\nwobble\nadd 3 item 5 size 0 1 1\nevent 4 box do warp 1\n";
        let (e, errors) = Edits::parse(text);
        let lines: Vec<usize> = errors.iter().map(|e| e.line).collect();
        assert_eq!(lines, vec![2, 4, 5, 6, 7, 8]);
        assert_eq!(e.pieces.len(), 1);
        assert!(errors[1].message.contains("twice"));
    }

    #[test]
    fn a_missing_header_is_reported_but_the_lines_kept() {
        let (e, errors) = Edits::parse("object 3 hide\n");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].line, 1);
        assert!(e.objects[&3].hidden);
        let (_, errors) = Edits::parse("neo-rs level 9\nobject 3 hide\n");
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn empty_edits_write_just_the_header() {
        let e = Edits::default();
        assert!(e.is_empty());
        assert_eq!(e.write(), "neo-rs level 1\n");
        assert_eq!(e.next_id(), 1);
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn a_place_goes_to_a_matrix_and_back() {
        for p in [
            Place::default(),
            Place { at: [1.0, 2.0, 3.0], turn: [90.0, 0.0, 0.0], size: [2.0, 2.0, 2.0] },
            Place { at: [-4.0, 0.5, 9.0], turn: [-135.0, 20.0, 10.0], size: [1.0, 3.0, 0.5] },
        ] {
            let back = Place::from_matrix(&p.matrix());
            for k in 0..3 {
                assert!(near(back.at[k], p.at[k]) && near(back.turn[k], p.turn[k]) && near(back.size[k], p.size[k]), "{p:?} came back as {back:?}");
            }
        }
        // Yaw 90 turns the front (+Z) to +X.
        let p = Place { turn: [90.0, 0.0, 0.0], ..Place::default() };
        let f = p.point([0.0, 0.0, 1.0]);
        assert!(near(f[0], 1.0) && near(f[2], 0.0));
        let l = p.local(f);
        assert!(near(l[2], 1.0));
    }

    #[test]
    fn a_box_is_one_push_box_with_its_top_as_floor() {
        let s = Solid { shape: Shape::Box, place: Place { at: [10.0, 1.0, 0.0], turn: [0.0; 3], size: [4.0, 2.0, 6.0] } };
        let b = s.boxes();
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].origin, [8.0, 1.0, -3.0]);
        assert_eq!(b[0].extents, [2.0, 4.0, 6.0]);
        assert_eq!(s.top(10.0, 2.9, 100.0).map(|t| t.0), Some(3.0));
        assert_eq!(s.top(12.5, 0.0, 100.0), None);
        // Under the top: not found from below it.
        assert_eq!(s.top(10.0, 0.0, 2.0), None);
        // The hero is pushed out of its side.
        assert!(crate::contact::push([7.5, 1.5, 0.0], &b[0], 1.0).is_some());
    }

    #[test]
    fn a_ramp_climbs_from_front_to_back() {
        let s = Solid { shape: Shape::Ramp, place: Place { at: [0.0; 3], turn: [0.0; 3], size: [4.0, 2.0, 8.0] } };
        let h = |z: f32| s.top(0.0, z, 100.0).unwrap().0;
        assert!(near(h(-4.0), 0.0));
        assert!(near(h(0.0), 1.0));
        assert!(near(h(3.9), 1.975));
        let (_, n) = s.top(0.0, 0.0, 100.0).unwrap();
        assert!(n[1] > 0.9, "a 14 degree ramp is walkable");
        // Turned to face +X, it climbs along X.
        let t = Solid { shape: Shape::Ramp, place: Place { turn: [90.0, 0.0, 0.0], ..s.place } };
        assert!(near(t.top(2.0, 0.0, 100.0).unwrap().0, 1.5));
        // Nothing beside it.
        assert_eq!(s.top(3.0, 0.0, 100.0), None);
    }

    #[test]
    fn event_areas_hold_points() {
        let e = Event { shape: Shape::Box, place: Place { at: [5.0, 0.0, 5.0], turn: [45.0, 0.0, 0.0], size: [2.0, 3.0, 2.0] }, once: false, needs: None, actions: vec![] };
        assert!(e.contains([5.0, 1.0, 5.0]));
        assert!(e.contains([5.0, 1.0, 6.3]), "the turned square reaches its corner");
        assert!(!e.contains([5.0, 3.5, 5.0]));
        let c = Event { shape: Shape::Cylinder, ..e.clone() };
        assert!(!c.contains([5.0, 1.0, 6.3]));
        assert!(c.contains([5.0, 1.0, 5.9]));
    }

    fn walk_in(id_once: bool, needs: Option<(u32, bool)>) -> Event {
        Event { shape: Shape::Box, place: Place { at: [0.0, 0.0, 0.0], turn: [0.0; 3], size: [4.0, 3.0, 4.0] }, once: id_once, needs, actions: vec![Action::Text("hi".into())] }
    }

    #[test]
    fn an_event_runs_when_the_hero_walks_in_and_again_after_he_leaves() {
        let e = walk_in(false, None);
        let mut run = EventRun::default();
        let flags = |_: u32| false;
        assert_eq!(run.step([(7, &e)], [10.0, 0.0, 0.0], flags), Vec::<u32>::new());
        assert_eq!(run.step([(7, &e)], [0.0, -0.1, 0.0], flags), vec![7], "feet a little under the floor count");
        assert_eq!(run.step([(7, &e)], [0.5, 0.0, 0.0], flags), Vec::<u32>::new(), "not again while he stays");
        run.step([(7, &e)], [10.0, 0.0, 0.0], flags);
        assert_eq!(run.step([(7, &e)], [0.0, 0.0, 0.0], flags), vec![7], "again after leaving");
        assert!(run.has_run(7));
        // Once a visit: not after leaving and coming back.
        let once = walk_in(true, None);
        let mut run = EventRun::default();
        run.step([(1, &once)], [10.0, 0.0, 0.0], flags);
        assert_eq!(run.step([(1, &once)], [0.0, 0.0, 0.0], flags), vec![1]);
        run.step([(1, &once)], [10.0, 0.0, 0.0], flags);
        assert_eq!(run.step([(1, &once)], [0.0, 0.0, 0.0], flags), Vec::<u32>::new());
    }

    #[test]
    fn an_event_waits_for_its_flag_and_not_on_arrival() {
        let e = walk_in(false, Some((300, true)));
        let mut run = EventRun::default();
        run.step([(2, &e)], [10.0, 0.0, 0.0], |_| false);
        assert_eq!(run.step([(2, &e)], [0.0, 0.0, 0.0], |_| false), Vec::<u32>::new(), "flag 300 is off");
        assert_eq!(run.step([(2, &e)], [0.0, 0.0, 0.0], |f| f == 300), vec![2], "runs once it is set, still inside");
        // Standing in an area as the world starts is an arrival, not a walk in.
        let plain = walk_in(false, None);
        let mut run = EventRun::default();
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], |_| false), Vec::<u32>::new());
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], |_| false), Vec::<u32>::new());
        run.step([(3, &plain)], [10.0, 0.0, 0.0], |_| false);
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], |_| false), vec![3]);
        // Put into it by a warp in the same world: an arrival too.
        run.step([(3, &plain)], [10.0, 0.0, 0.0], |_| false);
        run.arrived([(3, &plain)], [0.0, 0.0, 0.0]);
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], |_| false), Vec::<u32>::new());
    }

    #[test]
    fn characters_are_pushed_out_of_solids_sideways_only() {
        let wall = Solid { shape: Shape::Box, place: Place { at: [0.0, 0.0, 0.0], turn: [0.0; 3], size: [4.0, 2.0, 1.0] } };
        let boxes = wall.boxes();
        // Feet just inside its front face, near the middle: out through the front (-z), r beyond it.
        let mut p = [0.3, 0.0, -0.3];
        assert!(push_out_sideways(&mut p, &boxes, 1.0, 3.5));
        assert!((p[2] - -1.5).abs() < 1e-4 && (p[0] - 0.3).abs() < 1e-4 && p[1] == 0.0, "{p:?}");
        // Standing on its top, or walking under a raised one: left alone.
        let mut on_top = [0.0, 2.0, 0.0];
        assert!(!push_out_sideways(&mut on_top, &boxes, 1.0, 3.5));
        let raised = Solid { place: Place { at: [0.0, 5.0, 0.0], ..wall.place }, ..wall };
        let mut under = [0.0, 0.0, 0.0];
        assert!(!push_out_sideways(&mut under, &raised.boxes(), 1.0, 3.5));
        // Turned 90 degrees, its long side faces x: pushed out along x.
        let turned = Solid { place: Place { turn: [90.0, 0.0, 0.0], ..wall.place }, ..wall };
        let mut q = [0.2, 0.0, 0.5];
        assert!(push_out_sideways(&mut q, &turned.boxes(), 1.0, 3.5));
        assert!((q[0].abs() - 1.5).abs() < 1e-3 && (q[2] - 0.5).abs() < 1e-3, "{q:?}");
    }

    #[test]
    fn quotes_keep_semicolons_and_backslashes() {
        let (e, errors) = Edits::parse("neo-rs level 1\nevent 1 cylinder size 3 2 3 do text \"a; b \\\\ c\"\n");
        assert_eq!(errors, vec![]);
        let Piece::Event(ev) = &e.pieces[&1] else { panic!() };
        assert_eq!(ev.actions, vec![Action::Text("a; b \\ c".into())]);
        assert!(e.write().contains("text \"a; b \\\\ c\""));
    }
}
