//! Templates (docs/EDITOR-ROADMAP.md part 80; this build's own, for AIs and scripts, not the game's): a prefab (part
//! 33) with blanks. A template file holds pieces' lines as a prefab's do, about 0 0 0, with named blanks in them
//! (`{giver}`, `{item}`, `{count}`), each declared with its type, a default and a line about it. Filling one in gives
//! each blank its value, works out the sums and the repeated lines, and puts the pieces into a world about a point
//! (turned), their ids changed to the world's next free ones as a prefab's are (part 33), as one batch of part 67's
//! operations: all or none, then checked as `--level-check` checks.
//!
//! The file, `neo-rs template 1` first, then:
//! - `about "WORDS"`: what it makes, in a line.
//! - `blank NAME TYPE [default WORDS] [min N] [max N] [piece ID] "WORDS"`: a blank. TYPE is `whole`, `number`,
//!   `text`, `piece` (a piece already in the world, by its id or name), or a kind of the disc's things the catalogue
//!   lists (`character`, `item`, `model`, ...: their numbers, or a name the catalogue or the user's names give them).
//!   `piece ID`: the template's own piece ID is what the blank fills, and a piece already in the world (its id or its
//!   name) may be given instead: then that piece is used and piece ID isn't made. The last words say what it is for.
//! - Every other line is a piece's line (or its `name`, `node`, `step` or `animname` line) with `{SUM}` in it: a
//!   blank's value, a number worked out (`{count * 2}`, `{8 * sin(n * 360 / count)}`), `{NAME.name}` a thing's or a
//!   piece's name. Inside a quoted text the value goes in as words; elsewhere as the file writes it (a text quoted).
//!   `{{` and `}}` are a `{` and a `}` (a value shown in a text: `"Found {{found}}"`).
//! - `let NAME = SUM`; `repeat SUM [as NAME]` ... `end` (the lines between written SUM times, NAME, `n` when left
//!   out, counting from 1); `if SUM` ... [`else` ...] `end` (a sum other than 0 holds; `=`, `!=`, `<`, `<=`, `>`, `>=`
//!   compare).
//! - Built in: `world` (the world's number) and `uid` (the first new piece's id: a number of this make's own, to keep
//!   values' names apart, `fetch{uid}`).
//! - `outline` (part 125): the lines after it are a quest outline across worlds (part 124's JSON, docs/LEVEL-AI.md
//!   "Quests across worlds") with the blanks in it, instead of pieces' lines: an outline template. `fill_outline` fills
//!   it in as JSON text (a value in a JSON string goes in as its words, elsewhere as JSON: a number, a thing's numbers
//!   as a number or a list, words as a string; a JSON object's own braces stay as they are, and a comma left before a
//!   `]` or a `}` by a `repeat` is taken away); the app writes it over the worlds as part 124's outlines are written.

use crate::level_edit::{self as le, Edits, Piece, Problem, Thing, Word};
use crate::level_ops as ops;
use crate::prefab::{refs, Ref};
use std::collections::{BTreeMap, BTreeSet};

/// The first line of a template file.
pub const HEADER: &str = "neo-rs template 1";

/// The kinds of the disc's things a blank can be: the catalogue's word, how many numbers say which, and what they are.
pub const THINGS: &[(&str, usize, &str)] = &[
    ("character", 2, "REGION RECORD"),
    ("item", 1, "ITEM"),
    ("model", 2, "WORLD OBJECT"),
    ("effect", 1, "EFFECT"),
    ("chest", 2, "WORLD GROUP"),
    ("breakable", 2, "WORLD INDEX"),
    ("dig", 2, "WORLD GROUP"),
    ("foliage", 2, "WORLD KEY"),
    ("texture", 2, "WORLD GROUP"),
    ("music", 1, "KEY"),
    ("world", 1, "WORLD"),
    ("book", 1, "BOOK"),
    ("movie", 1, "N"),
];

/// The most a `repeat` writes its lines, and the most lines a template fills to.
pub const REPEAT_MOST: usize = 100;
pub const LINES_MOST: usize = 4000;

/// The ids a `piece` blank with no piece of the template's own stands in for while it is filled in (above any id a
/// template gives its pieces).
const STAND_IN_IDS: u32 = 1_000_000;

/// What a blank takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Whole,
    Number,
    Text,
    /// One word, written as it is (a keyword of a line: `stone`, `grass`).
    Word,
    Piece,
    /// One of the disc's things: its kind's word and how many numbers say which.
    Thing(&'static str, usize),
}

impl Kind {
    pub fn word(&self) -> &'static str {
        match self {
            Kind::Whole => "whole",
            Kind::Number => "number",
            Kind::Text => "text",
            Kind::Word => "word",
            Kind::Piece => "piece",
            Kind::Thing(w, _) => w,
        }
    }

    pub fn of(word: &str) -> Option<Kind> {
        Some(match word {
            "whole" => Kind::Whole,
            "number" => Kind::Number,
            "text" => Kind::Text,
            "word" => Kind::Word,
            "piece" => Kind::Piece,
            w => THINGS.iter().find(|t| t.0 == w).map(|t| Kind::Thing(t.0, t.1))?,
        })
    }

    /// The types' words, as a message lists them.
    pub fn words() -> String {
        let mut w = vec!["whole", "number", "text", "word", "piece"];
        w.extend(THINGS.iter().map(|t| t.0));
        w.join(", ")
    }

    /// What a value of it is written as, for a message.
    pub fn form(&self) -> String {
        match self {
            Kind::Whole => "a whole number".into(),
            Kind::Number => "a number".into(),
            Kind::Text => "words".into(),
            Kind::Word => "one word (letters, digits and _)".into(),
            Kind::Piece => "a piece of the world: its id or its name".into(),
            Kind::Thing(w, _) => format!("{}: its numbers ({}) or its name", an(w), THINGS.iter().find(|t| t.0 == *w).map_or("", |t| t.2)),
        }
    }
}

/// A blank of a template.
#[derive(Clone, Debug, PartialEq)]
pub struct Blank {
    pub name: String,
    pub kind: Kind,
    /// Its value when none is given (the file's words); None: it must be given (a `piece` blank with `piece ID`
    /// is the template's own piece when none is given).
    pub default: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// The template's own piece it fills, which a piece already in the world may stand in for.
    pub piece: Option<u32>,
    pub about: String,
    /// Its line in the file (from 1).
    pub line: usize,
}

impl Blank {
    /// Whether it must be given.
    pub fn needed(&self) -> bool {
        self.default.is_none() && !(self.kind == Kind::Piece && self.piece.is_some())
    }
}

/// A template: its name (its file's), what it makes, its blanks, and its other lines with their numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub name: String,
    pub about: String,
    pub blanks: Vec<Blank>,
    pub body: Vec<(usize, String)>,
    /// Part 125: its body is a quest outline across worlds (after a line `outline`), not pieces' lines.
    pub outline: bool,
}

/// Why a template can't be read or filled in, and how to put it right: the blank it is about and the template's
/// line, where there is one.
#[derive(Clone, Debug, PartialEq)]
pub struct Mistake {
    pub error: String,
    pub fix: String,
    pub blank: Option<String>,
    pub line: Option<usize>,
}

fn mistake(error: impl Into<String>, fix: impl Into<String>) -> Mistake {
    Mistake { error: error.into(), fix: fix.into(), blank: None, line: None }
}

impl Mistake {
    fn on(mut self, line: usize) -> Mistake {
        self.line = Some(line);
        self
    }

    fn of(mut self, blank: &str) -> Mistake {
        self.blank = Some(blank.to_string());
        self
    }
}

fn is_name(w: &str) -> bool {
    let mut c = w.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// Names a blank can't have: the built-in values and the loop's.
const BUILT_IN: [&str; 3] = ["world", "uid", "n"];

const DIRECTIVES: [&str; 5] = ["let", "repeat", "if", "else", "end"];

impl Template {
    /// A template's text read (`name`: its file's name, without `.txt`). The first mistake comes back, with its line.
    pub fn read(name: &str, text: &str) -> Result<Template, Mistake> {
        let mut t = Template { name: name.to_string(), about: String::new(), blanks: Vec::new(), body: Vec::new(), outline: false };
        let mut header = false;
        for (i, raw) in text.lines().enumerate() {
            let n = i + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if !header {
                if line != HEADER {
                    return Err(mistake(format!("expected \"{HEADER}\" first"), format!("start the file with the line {HEADER}")).on(n));
                }
                header = true;
                continue;
            }
            let first = line.split_whitespace().next().unwrap_or("");
            match first {
                "about" => {
                    let w = le::words(line).map_err(|e| mistake(e, "close the quote").on(n))?;
                    match w.as_slice() {
                        [_, Word::Quoted(a)] => t.about = a.clone(),
                        _ => return Err(mistake("about takes one quoted line", "about \"What it makes\"").on(n)),
                    }
                }
                "blank" => {
                    let b = read_blank(line, n)?;
                    if t.blanks.iter().any(|x| x.name == b.name) {
                        return Err(mistake(format!("blank {} is declared twice", b.name), "give each blank a name of its own").on(n).of(&b.name));
                    }
                    t.blanks.push(b);
                }
                "outline" if line == "outline" => {
                    if t.outline {
                        return Err(mistake("outline is given twice", "give the line outline once, before the outline's JSON").on(n));
                    }
                    if t.body.iter().any(|(_, l)| !DIRECTIVES.contains(&l.split_whitespace().next().unwrap_or(""))) {
                        return Err(mistake("an outline template has pieces' lines before its outline", "put the pieces in the outline's make (each with its world), and only let lines before the line outline").on(n));
                    }
                    t.outline = true;
                }
                _ => t.body.push((n, line.to_string())),
            }
        }
        if !header {
            return Err(mistake(format!("expected \"{HEADER}\" first"), format!("start the file with the line {HEADER}")));
        }
        // The blocks are whole (each `repeat` and `if` with its `end`).
        tree(&t.body)?;
        if t.outline && t.body.iter().all(|(_, l)| DIRECTIVES.contains(&l.split_whitespace().next().unwrap_or(""))) {
            return Err(mistake("the outline template has no outline after its line outline", "write the quest's outline (part 124's JSON, docs/LEVEL-AI.md Quests across worlds) after the line outline"));
        }
        Ok(t)
    }

    pub fn blank(&self, name: &str) -> Option<&Blank> {
        self.blanks.iter().find(|b| b.name == name)
    }
}

fn read_blank(line: &str, n: usize) -> Result<Blank, Mistake> {
    let form = "blank NAME TYPE [default WORDS] [min N] [max N] [piece ID] \"what it is for\"";
    let w = le::words(line).map_err(|e| mistake(e, "close the quote").on(n))?;
    let bare = |k: usize| match w.get(k) {
        Some(Word::Bare(s)) => Some(s.as_str()),
        _ => None,
    };
    let name = bare(1).filter(|s| is_name(s)).ok_or_else(|| mistake("a blank needs a name: letters, digits and _, not first a digit", form).on(n))?.to_string();
    if BUILT_IN.contains(&name.as_str()) {
        return Err(mistake(format!("{name} is a value of its own in a template (world, uid and n)"), "give the blank another name").on(n).of(&name));
    }
    let kind_word = bare(2).ok_or_else(|| mistake(format!("blank {name} needs a type ({})", Kind::words()), form).on(n).of(&name))?;
    let kind = Kind::of(kind_word).ok_or_else(|| mistake(format!("\"{kind_word}\" isn't a type of blank"), format!("the types are {}", Kind::words())).on(n).of(&name))?;
    let Some(Word::Quoted(about)) = w.last().filter(|_| w.len() > 3) else {
        return Err(mistake(format!("blank {name} needs a line about it, quoted, last"), form).on(n).of(&name));
    };
    let mut b = Blank { name: name.clone(), kind, default: None, min: None, max: None, piece: None, about: about.clone(), line: n };
    let rest = &w[3..w.len() - 1];
    let keyword = |x: &Word| matches!(x, Word::Bare(s) if matches!(s.as_str(), "default" | "min" | "max" | "piece"));
    let mut k = 0;
    let bad = |what: &str| mistake(format!("blank {name}: {what}"), form).on(n).of(&name);
    while k < rest.len() {
        let Word::Bare(key) = &rest[k] else { return Err(bad("words out of place (the line about it goes last)")) };
        k += 1;
        let start = k;
        while k < rest.len() && !keyword(&rest[k]) {
            k += 1;
        }
        let vals = &rest[start..k];
        let num = || -> Result<f64, Mistake> {
            match vals {
                [Word::Bare(v)] => v.parse::<f64>().map_err(|_| bad(&format!("{key} takes a number, not {v}"))),
                _ => Err(bad(&format!("{key} takes one number"))),
            }
        };
        match key.as_str() {
            "default" => {
                let words: Vec<String> = vals
                    .iter()
                    .map(|v| match v {
                        Word::Bare(s) => s.clone(),
                        Word::Quoted(s) => le::quote(s),
                        Word::Semi => ";".into(),
                    })
                    .collect();
                if words.is_empty() {
                    return Err(bad("default takes its value"));
                }
                // A text's default is its words (quoted or not); the rest are the words as given.
                b.default = Some(match (kind, vals) {
                    (Kind::Text, [Word::Quoted(s)]) => s.clone(),
                    _ => words.join(" "),
                });
            }
            "min" => b.min = Some(num()?),
            "max" => b.max = Some(num()?),
            "piece" => match vals {
                [Word::Bare(v)] if v.parse::<u32>().is_ok_and(|id| id > 0 && id < STAND_IN_IDS) => b.piece = v.parse().ok(),
                _ => return Err(bad("piece takes the id of the template's own piece the blank fills")),
            },
            other => return Err(bad(&format!("\"{other}\" isn't one of a blank's words (default, min, max, piece)"))),
        }
    }
    if b.piece.is_some() && !matches!(kind, Kind::Piece | Kind::Thing("character" | "model" | "item", _)) {
        return Err(bad("only a piece, character, model or item blank fills a piece of the template's own"));
    }
    if b.default.is_some() && kind == Kind::Piece {
        return Err(bad("a piece blank has no default (give it piece ID: the template's own piece when none is given)"));
    }
    // A default must read as the type does (a thing's numbers, or a name looked up when it is filled in).
    if let Some(d) = &b.default {
        match kind {
            Kind::Whole | Kind::Number => {
                number(&b, d).map_err(|(e, f)| mistake(format!("blank {name}'s default: {e}"), f).on(n).of(&name))?;
            }
            Kind::Thing(_, count) => {
                let nums: Vec<&str> = d.split_whitespace().collect();
                if nums.iter().all(|x| x.parse::<u32>().is_ok()) && nums.len() != count {
                    return Err(bad(&format!("its default is {} numbers; a {} takes {count}", nums.len(), kind.word())));
                }
            }
            _ => {}
        }
    }
    Ok(b)
}

/// A number blank's value, within its range.
fn number(b: &Blank, given: &str) -> Result<f64, (String, String)> {
    let v: f64 = given.trim().parse().ok().filter(|v: &f64| v.is_finite()).ok_or_else(|| (format!("{} takes {}, not \"{given}\"", b.name, b.kind.form()), range_fix(b)))?;
    if b.kind == Kind::Whole && v.fract() != 0.0 {
        return Err((format!("{} takes a whole number, not {given}", b.name), range_fix(b)));
    }
    if b.min.is_some_and(|m| v < m) || b.max.is_some_and(|m| v > m) {
        return Err((format!("{} is {given}, out of its range", b.name), range_fix(b)));
    }
    Ok(v)
}

fn range_fix(b: &Blank) -> String {
    let whole = if b.kind == Kind::Whole { "a whole number" } else { "a number" };
    match (b.min, b.max) {
        (Some(lo), Some(hi)) => format!("give {}={} ({whole} from {} to {})", b.name, num_text(lo), num_text(lo), num_text(hi)),
        (Some(lo), None) => format!("give {}={} ({whole}, at least {})", b.name, num_text(lo), num_text(lo)),
        (None, Some(hi)) => format!("give {}={} ({whole}, at most {})", b.name, num_text(hi), num_text(hi)),
        (None, None) => format!("give {}=1 ({whole})", b.name),
    }
}

/// A word with its article: "an item", "a character".
fn an(word: &str) -> String {
    if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
        format!("an {word}")
    } else {
        format!("a {word}")
    }
}

/// A number as the file writes it: a whole one without a point, the rest to four places.
pub fn num_text(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 && v.abs() < 1e12 {
        let r = v.round() as i64;
        return r.to_string();
    }
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

// ---------------------------------------------------------------------------------------------------------------
// The catalogue and the world: what a blank's value names.

/// What the disc's catalogue says of its things (the app's, from the disc and the user's names, part 71).
pub trait Lookup {
    /// Thing `kind NUMBERS`'s name (the user's name for it, else the catalogue's own; empty when it has none), or why
    /// it can't be used (the catalogue doesn't list it).
    fn thing(&self, kind: &str, numbers: &[u32]) -> Result<String, String>;
    /// The things of `kind` with this name (in any case; the user's names and the catalogue's own): their numbers and
    /// names.
    fn named(&self, kind: &str, name: &str) -> Vec<(Vec<u32>, String)>;
}

/// A blank's value as it was filled in.
#[derive(Clone, Debug, PartialEq)]
pub enum Filled {
    Number(f64),
    Text(String),
    Word(String),
    /// A thing of the disc: its numbers and its name (empty for none).
    Thing { numbers: Vec<u32>, name: String },
    /// A piece of the world, by its id, with its name; it stands in for the template's piece `own` (or the blank's
    /// own id while filling, for a `piece` blank with no piece of the template's).
    Piece { id: u32, name: String, own: u32 },
    /// A `piece` blank left to the template's own piece.
    Own(u32),
}

impl Filled {
    /// What it was filled with, as said in an answer.
    pub fn said(&self) -> String {
        match self {
            Filled::Number(v) => num_text(*v),
            Filled::Text(t) | Filled::Word(t) => t.clone(),
            Filled::Thing { numbers, name } => {
                let n = numbers.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
                if name.is_empty() { n } else { format!("{n} ({name})") }
            }
            Filled::Piece { id, name, .. } => {
                if name.is_empty() { format!("piece {id}") } else { format!("piece {id} ({name})") }
            }
            Filled::Own(id) => format!("the template's own piece {id}"),
        }
    }
}

/// A piece's name: its name in the Hierarchy, else an added character's or thing's name in the catalogue.
fn piece_name(world: &Edits, id: u32, lookup: &dyn Lookup) -> String {
    if let Some(n) = world.names.get(&id) {
        return n.clone();
    }
    match world.pieces.get(&id) {
        Some(Piece::Added(a)) => match a.thing {
            Thing::Character { region, ordinal } => lookup.thing("character", &[region, ordinal]).unwrap_or_default(),
            Thing::Item { id } => lookup.thing("item", &[id]).unwrap_or_default(),
            Thing::Model { pack, object } => lookup.thing("model", &[pack, object]).unwrap_or_default(),
            _ => String::new(),
        },
        Some(Piece::Quest(q)) => q.name.clone(),
        _ => String::new(),
    }
}

/// A piece of the world named by `given`: its id (`12`, `piece 12`) or its name in the Hierarchy. None when it names
/// none (a name no piece has); an error when it can't be the one (an id the world hasn't, a name two pieces have).
fn world_piece(world: &Edits, given: &str, b: &Blank) -> Result<Option<u32>, (String, String)> {
    let g = given.trim();
    let g = g.strip_prefix("piece ").map_or(g, str::trim);
    if let Ok(id) = g.parse::<u32>() {
        return if world.pieces.contains_key(&id) {
            Ok(Some(id))
        } else {
            Err((format!("{}: the world has no piece {id}", b.name), format!("give {}= the id or the name of a piece the world has", b.name)))
        };
    }
    let hits: Vec<u32> = world.names.iter().filter(|(id, n)| n.eq_ignore_ascii_case(g) && world.pieces.contains_key(id)).map(|(id, _)| *id).collect();
    match hits.as_slice() {
        [] => Ok(None),
        [id] => Ok(Some(*id)),
        _ => Err((format!("{}: {} pieces are named \"{g}\" ({})", b.name, hits.len(), hits.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), format!("give {}= one of their ids", b.name))),
    }
}

/// Blank `b`'s value from the words given (or its default).
pub fn resolve(b: &Blank, given: &str, world: &Edits, lookup: &dyn Lookup) -> Result<Filled, (String, String)> {
    let g = given.trim();
    match b.kind {
        Kind::Whole | Kind::Number => number(b, g).map(Filled::Number),
        Kind::Text => Ok(Filled::Text(given.to_string())),
        Kind::Word if !g.is_empty() && g.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.') => Ok(Filled::Word(g.to_string())),
        Kind::Word => Err((format!("{} takes one word (letters, digits and _), not \"{g}\"", b.name), format!("give {}= one word", b.name))),
        Kind::Piece => match world_piece(world, g, b)? {
            Some(id) => Ok(Filled::Piece { id, name: String::new(), own: b.piece.unwrap_or(0) }),
            None => Err((format!("{}: no piece of the world is named \"{g}\"", b.name), format!("give {}= the id of a piece the world has, or its name in the Hierarchy", b.name))),
        },
        Kind::Thing(kind, count) => {
            let ak = an(kind);
            let words: Vec<&str> = g.split([' ', ',']).filter(|w| !w.is_empty()).collect();
            let nums: Option<Vec<u32>> = words.iter().map(|w| w.parse::<u32>().ok()).collect();
            let piece_named = g.starts_with("piece ");
            if b.piece.is_some() && (piece_named || nums.as_ref().is_some_and(|v| v.len() == 1 && count > 1)) {
                return match world_piece(world, g, b)? {
                    Some(id) => Ok(Filled::Piece { id, name: String::new(), own: b.piece.unwrap_or(0) }),
                    None => Err((format!("{}: no piece of the world is named \"{}\"", b.name, g.trim_start_matches("piece ").trim()), format!("give {}= a piece's id or name, or {ak}'s numbers", b.name))),
                };
            }
            if piece_named {
                return Err((format!("{} takes {}, not a piece of the world", b.name, b.kind.form()), format!("give {}= {ak}'s numbers or name", b.name)));
            }
            if let Some(nums) = nums.filter(|v| !v.is_empty()) {
                if nums.len() != count {
                    return Err((format!("{} takes {}, not \"{g}\"", b.name, b.kind.form()), format!("give {} number{} (--level-catalog {kind} lists them)", count, if count == 1 { "" } else { "s" })));
                }
                return match lookup.thing(kind, &nums) {
                    Ok(name) => Ok(Filled::Thing { numbers: nums, name }),
                    Err(e) => Err((format!("{}: {e}", b.name), format!("give {}= {ak} the catalogue lists (--level-catalog {kind})", b.name))),
                };
            }
            // A name: a piece of the world first (where the blank may name one), then the catalogue's.
            if b.piece.is_some() {
                if let Some(id) = world_piece(world, g, b)? {
                    return Ok(Filled::Piece { id, name: String::new(), own: b.piece.unwrap_or(0) });
                }
            }
            let hits = lookup.named(kind, g);
            match hits.as_slice() {
                [(numbers, name)] => Ok(Filled::Thing { numbers: numbers.clone(), name: name.clone() }),
                [] => Err((format!("{}: no {kind} is named \"{g}\"", b.name), format!("give {}= {ak}'s numbers, or a name --level-catalog {kind} --find shows{}", b.name, if b.piece.is_some() { ", or a piece of the world" } else { "" }))),
                _ => {
                    let list: Vec<String> = hits.iter().take(6).map(|(n, name)| format!("{} ({name})", n.iter().map(u32::to_string).collect::<Vec<_>>().join(" "))).collect();
                    Err((format!("{}: {} {kind}s are named \"{g}\": {}", b.name, hits.len(), list.join(", ")), format!("give {}= the numbers of the one you mean", b.name)))
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Sums.

/// A value in a sum: a number, or words (a text, a thing's numbers, a name) with what they are inside a quoted text.
#[derive(Clone, Debug, PartialEq)]
enum Val {
    Num(f64),
    Words { words: String, text: String },
}

type Env = BTreeMap<String, Val>;

struct Sum<'a> {
    c: Vec<char>,
    k: usize,
    env: &'a Env,
}

impl Sum<'_> {
    fn space(&mut self) {
        while self.c.get(self.k).is_some_and(|c| c.is_whitespace()) {
            self.k += 1;
        }
    }

    fn eat(&mut self, s: &str) -> bool {
        self.space();
        let w: Vec<char> = s.chars().collect();
        if self.c.get(self.k..self.k + w.len()) == Some(&w[..]) {
            self.k += w.len();
            true
        } else {
            false
        }
    }

    fn num(v: Val, what: &str) -> Result<f64, String> {
        match v {
            Val::Num(n) => Ok(n),
            Val::Words { words, .. } => Err(format!("{what} is {words}, not a number")),
        }
    }

    fn compare(&mut self) -> Result<Val, String> {
        let a = self.add()?;
        for (op, f) in [("<=", 0), (">=", 1), ("!=", 2), ("==", 3), ("<", 4), (">", 5), ("=", 3)] {
            if self.eat(op) {
                let x = Self::num(a, "the left of a comparison")?;
                let y = Self::num(self.add()?, "the right of a comparison")?;
                let holds = match f {
                    0 => x <= y,
                    1 => x >= y,
                    2 => (x - y).abs() > 1e-9,
                    3 => (x - y).abs() <= 1e-9,
                    4 => x < y,
                    _ => x > y,
                };
                return Ok(Val::Num(f64::from(u8::from(holds))));
            }
        }
        Ok(a)
    }

    fn add(&mut self) -> Result<Val, String> {
        let mut a = self.mul()?;
        loop {
            if self.eat("+") {
                a = Val::Num(Self::num(a, "what is added to")? + Self::num(self.mul()?, "what is added")?);
            } else if self.peek_minus() {
                self.k += 1;
                a = Val::Num(Self::num(a, "what is taken from")? - Self::num(self.mul()?, "what is taken")?);
            } else {
                return Ok(a);
            }
        }
    }

    fn peek_minus(&mut self) -> bool {
        self.space();
        self.c.get(self.k) == Some(&'-')
    }

    fn mul(&mut self) -> Result<Val, String> {
        let mut a = self.unary()?;
        loop {
            if self.eat("*") {
                a = Val::Num(Self::num(a, "what is multiplied")? * Self::num(self.unary()?, "what it is multiplied by")?);
            } else if self.eat("/") {
                let d = Self::num(self.unary()?, "what it is divided by")?;
                if d == 0.0 {
                    return Err("a division by 0".into());
                }
                a = Val::Num(Self::num(a, "what is divided")? / d);
            } else if self.eat("%") {
                let d = Self::num(self.unary()?, "what it is divided by")?;
                if d == 0.0 {
                    return Err("a remainder of a division by 0".into());
                }
                a = Val::Num(Self::num(a, "what is divided")?.rem_euclid(d));
            } else {
                return Ok(a);
            }
        }
    }

    fn unary(&mut self) -> Result<Val, String> {
        if self.peek_minus() {
            self.k += 1;
            return Ok(Val::Num(-Self::num(self.unary()?, "what is made negative")?));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Val, String> {
        self.space();
        let Some(&c) = self.c.get(self.k) else { return Err("the sum ends too soon".into()) };
        if c == '(' {
            self.k += 1;
            let v = self.compare()?;
            if !self.eat(")") {
                return Err("a ( isn't closed".into());
            }
            return Ok(v);
        }
        if c.is_ascii_digit() || c == '.' {
            let start = self.k;
            while self.c.get(self.k).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                self.k += 1;
            }
            let s: String = self.c[start..self.k].iter().collect();
            return s.parse::<f64>().map(Val::Num).map_err(|_| format!("{s} isn't a number"));
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = self.k;
            while self.c.get(self.k).is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.') {
                self.k += 1;
            }
            let name: String = self.c[start..self.k].iter().collect();
            if self.eat("(") {
                let mut args = Vec::new();
                if !self.eat(")") {
                    loop {
                        args.push(Self::num(self.compare()?, &format!("{name}'s value"))?);
                        if self.eat(")") {
                            break;
                        }
                        if !self.eat(",") {
                            return Err(format!("{name}( ... ) isn't closed"));
                        }
                    }
                }
                let one = |f: fn(f64) -> f64| -> Result<Val, String> {
                    match args.as_slice() {
                        [x] => Ok(Val::Num(f(*x))),
                        _ => Err(format!("{name} takes one number")),
                    }
                };
                return match name.as_str() {
                    "sin" => one(|d| d.to_radians().sin()),
                    "cos" => one(|d| d.to_radians().cos()),
                    "round" => one(f64::round),
                    "floor" => one(f64::floor),
                    "ceil" => one(f64::ceil),
                    "abs" => one(f64::abs),
                    "sqrt" => one(|x| x.max(0.0).sqrt()),
                    "min" | "max" if !args.is_empty() => {
                        let f = if name == "min" { f64::min } else { f64::max };
                        Ok(Val::Num(args.iter().copied().fold(args[0], f)))
                    }
                    _ => Err(format!("{name}( ) isn't one of the sums' words (sin, cos, min, max, round, floor, ceil, abs, sqrt)")),
                };
            }
            return self.env.get(&name).cloned().ok_or_else(|| format!("no blank or value is named {name}"));
        }
        Err(format!("\"{c}\" can't start a sum"))
    }
}

/// A sum worked out (`{...}`'s inside).
fn eval(text: &str, env: &Env) -> Result<Val, String> {
    let mut s = Sum { c: text.chars().collect(), k: 0, env };
    let v = s.compare()?;
    s.space();
    if s.k < s.c.len() {
        let rest: String = s.c[s.k..].iter().collect();
        return Err(format!("\"{rest}\" left over in the sum"));
    }
    Ok(v)
}

/// Text as it goes inside a quoted text of a line (a quote, a backslash and a line break escaped).
fn escaped(t: &str) -> String {
    let q = le::quote(t);
    q[1..q.len() - 1].to_string()
}

/// A line with its `{...}` filled in: inside a quoted text a value's words, elsewhere as the file writes it.
fn substitute(line: &str, env: &Env) -> Result<String, String> {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut quoted = false;
    let mut k = 0;
    while k < c.len() {
        let ch = c[k];
        if quoted && ch == '\\' {
            out.push(ch);
            if let Some(&n) = c.get(k + 1) {
                out.push(n);
            }
            k += 2;
            continue;
        }
        match ch {
            '"' => {
                quoted = !quoted;
                out.push(ch);
                k += 1;
            }
            '{' if c.get(k + 1) == Some(&'{') => {
                out.push('{');
                k += 2;
            }
            '}' if c.get(k + 1) == Some(&'}') => {
                out.push('}');
                k += 2;
            }
            '}' => return Err("a } with no { before it (write }} for a } of the line's own)".into()),
            '{' => {
                let Some(end) = c[k + 1..].iter().position(|x| *x == '}') else { return Err("a { isn't closed (write {{ for a { of the line's own)".into()) };
                let inside: String = c[k + 1..k + 1 + end].iter().collect();
                let v = eval(&inside, env).map_err(|e| {
                    let lone = is_name(inside.trim()) && !env.contains_key(inside.trim());
                    if lone && quoted {
                        format!("{{{inside}}}: {e} (a value shown in a text is written {{{{{}}}}})", inside.trim())
                    } else {
                        format!("{{{inside}}}: {e}")
                    }
                })?;
                match (v, quoted) {
                    (Val::Num(n), _) => out.push_str(&num_text(n)),
                    (Val::Words { text, .. }, true) => out.push_str(&escaped(&text)),
                    (Val::Words { words, .. }, false) => out.push_str(&words),
                }
                k += end + 2;
            }
            _ => {
                out.push(ch);
                k += 1;
            }
        }
    }
    if quoted {
        return Err("a quote isn't closed".into());
    }
    Ok(out)
}

/// Text as it goes inside a JSON string (a quote, a backslash and the control characters escaped).
fn json_escaped(t: &str) -> String {
    let mut out = String::new();
    for ch in t.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// A value as JSON, outside a JSON string: a number as a number, a thing's numbers as a number (one) or a list, and
/// other words as a string.
fn json_value(v: &Val) -> String {
    match v {
        Val::Num(n) => num_text(*n),
        Val::Words { words, text } => {
            let nums: Vec<&str> = words.split_whitespace().collect();
            if !nums.is_empty() && nums.iter().all(|w| w.parse::<f64>().is_ok_and(f64::is_finite)) {
                if nums.len() == 1 { nums[0].to_string() } else { format!("[{}]", nums.join(", ")) }
            } else {
                format!("\"{}\"", json_escaped(text))
            }
        }
    }
}

/// A line of an outline template with its `{...}` filled in (part 125). In a JSON string: `{SUM}` a value's words,
/// `{{` and `}}` a brace of the text's own (a value the journal shows, `"{{found}} of 3"`). Elsewhere: a `{` with a
/// quote, a colon or another `{` before its `}` (or nothing in it) is the JSON's own object, and any other `{SUM}`
/// is a value as JSON (`json_value`).
fn substitute_json(line: &str, env: &Env) -> Result<String, String> {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut quoted = false;
    let mut k = 0;
    let value = |inside: &str, quoted: bool| -> Result<Val, String> {
        eval(inside, env).map_err(|e| {
            let lone = is_name(inside.trim()) && !env.contains_key(inside.trim());
            if lone && quoted {
                format!("{{{inside}}}: {e} (a value shown in a text is written {{{{{}}}}})", inside.trim())
            } else {
                format!("{{{inside}}}: {e}")
            }
        })
    };
    while k < c.len() {
        let ch = c[k];
        if quoted {
            match ch {
                '\\' => {
                    out.push(ch);
                    if let Some(&n) = c.get(k + 1) {
                        out.push(n);
                    }
                    k += 2;
                }
                '"' => {
                    quoted = false;
                    out.push(ch);
                    k += 1;
                }
                '{' if c.get(k + 1) == Some(&'{') => {
                    out.push('{');
                    k += 2;
                }
                '}' if c.get(k + 1) == Some(&'}') => {
                    out.push('}');
                    k += 2;
                }
                '}' => return Err("a } with no { before it in a text (write }} for a } of the text's own)".into()),
                '{' => {
                    let Some(end) = c[k + 1..].iter().position(|x| *x == '}') else { return Err("a { isn't closed in a text (write {{ for a { of the text's own)".into()) };
                    let inside: String = c[k + 1..k + 1 + end].iter().collect();
                    match value(&inside, true)? {
                        Val::Num(n) => out.push_str(&num_text(n)),
                        Val::Words { text, .. } => out.push_str(&json_escaped(&text)),
                    }
                    k += end + 2;
                }
                _ => {
                    out.push(ch);
                    k += 1;
                }
            }
            continue;
        }
        match ch {
            '"' => {
                quoted = true;
                out.push(ch);
                k += 1;
            }
            '{' => {
                let close = c[k + 1..].iter().position(|x| *x == '}');
                let inside: Option<String> = close.map(|end| c[k + 1..k + 1 + end].iter().collect());
                match inside {
                    Some(i) if !i.trim().is_empty() && !i.contains(['"', ':', '{']) => {
                        out.push_str(&json_value(&value(&i, false)?));
                        k += i.chars().count() + 2;
                    }
                    _ => {
                        out.push('{');
                        k += 1;
                    }
                }
            }
            _ => {
                out.push(ch);
                k += 1;
            }
        }
    }
    if quoted {
        return Err("a quote isn't closed (a JSON string is on one line)".into());
    }
    Ok(out)
}

/// JSON text with each comma before a `]` or a `}` taken away (outside its strings): what a `repeat` of a list's
/// items leaves after its last one.
fn without_last_commas(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut quoted = false;
    let mut k = 0;
    while k < c.len() {
        let ch = c[k];
        if quoted {
            out.push(ch);
            if ch == '\\' {
                if let Some(&n) = c.get(k + 1) {
                    out.push(n);
                }
                k += 2;
                continue;
            }
            if ch == '"' {
                quoted = false;
            }
            k += 1;
            continue;
        }
        if ch == ',' {
            let next = c[k + 1..].iter().find(|x| !x.is_whitespace());
            if matches!(next, Some(']') | Some('}')) {
                k += 1;
                continue;
            }
        }
        if ch == '"' {
            quoted = true;
        }
        out.push(ch);
        k += 1;
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The lines' blocks.

#[derive(Clone, Debug)]
enum Node {
    Line(usize, String),
    Let(usize, String, String),
    Repeat(usize, String, String, Vec<Node>),
    If(usize, String, Vec<Node>, Vec<Node>),
}

/// The body's lines as blocks.
fn tree(body: &[(usize, String)]) -> Result<Vec<Node>, Mistake> {
    // Each open block: its line, its kind's word, its sum, the name it counts by, its lines, and (an if's) the lines
    // before its else.
    struct Open {
        line: usize,
        word: &'static str,
        sum: String,
        var: String,
        nodes: Vec<Node>,
        then: Option<Vec<Node>>,
    }
    let mut stack: Vec<Open> = Vec::new();
    let mut top: Vec<Node> = Vec::new();
    for (n, line) in body {
        let first = line.split_whitespace().next().unwrap_or("");
        let rest = line[first.len()..].trim();
        let push = |stack: &mut Vec<Open>, top: &mut Vec<Node>, node: Node| match stack.last_mut() {
            Some(o) => o.nodes.push(node),
            None => top.push(node),
        };
        if !DIRECTIVES.contains(&first) {
            push(&mut stack, &mut top, Node::Line(*n, line.clone()));
            continue;
        }
        match first {
            "let" => {
                let (name, sum) = rest.split_once('=').map_or_else(|| rest.split_once(' ').unwrap_or((rest, "")), |(a, b)| (a, b));
                let (name, sum) = (name.trim(), sum.trim());
                if !is_name(name) || sum.is_empty() {
                    return Err(mistake("let takes a name and a sum", "let radius = 6 + count").on(*n));
                }
                push(&mut stack, &mut top, Node::Let(*n, name.to_string(), sum.to_string()));
            }
            "repeat" => {
                let (sum, var) = match rest.rsplit_once(" as ") {
                    Some((s, v)) if is_name(v.trim()) => (s.trim(), v.trim()),
                    _ => (rest, "n"),
                };
                if sum.is_empty() {
                    return Err(mistake("repeat takes how many times (a sum)", "repeat {count} (or repeat count as k), the lines, then end").on(*n));
                }
                stack.push(Open { line: *n, word: "repeat", sum: unbrace(sum), var: var.to_string(), nodes: Vec::new(), then: None });
            }
            "if" => {
                if rest.is_empty() {
                    return Err(mistake("if takes a sum", "if count > 2, the lines, then end").on(*n));
                }
                stack.push(Open { line: *n, word: "if", sum: unbrace(rest), var: String::new(), nodes: Vec::new(), then: None });
            }
            "else" => match stack.last_mut() {
                Some(o) if o.word == "if" && o.then.is_none() => o.then = Some(std::mem::take(&mut o.nodes)),
                _ => return Err(mistake("an else with no if before it", "write else between an if and its end").on(*n)),
            },
            _ => {
                let Some(o) = stack.pop() else { return Err(mistake("an end with no repeat or if before it", "take the end away, or start its block").on(*n)) };
                let node = if o.word == "repeat" {
                    Node::Repeat(o.line, o.sum, o.var, o.nodes)
                } else {
                    match o.then {
                        Some(then) => Node::If(o.line, o.sum, then, o.nodes),
                        None => Node::If(o.line, o.sum, o.nodes, Vec::new()),
                    }
                };
                push(&mut stack, &mut top, node);
            }
        }
    }
    if let Some(o) = stack.last() {
        return Err(mistake(format!("the {} has no end", o.word), "end each repeat and if with a line end").on(o.line));
    }
    Ok(top)
}

/// A directive's sum, its braces taken off (`repeat {count}` and `repeat count` are the same).
fn unbrace(s: &str) -> String {
    let t = s.trim();
    if t.starts_with('{') && t.ends_with('}') && !t.starts_with("{{") && t[1..t.len() - 1].find(['{', '}']).is_none() {
        t[1..t.len() - 1].trim().to_string()
    } else {
        t.to_string()
    }
}

/// The blocks written out: each line with its template line (`json`: an outline template's, `substitute_json`).
fn expand(nodes: &[Node], env: &mut Env, out: &mut Vec<(usize, String)>, json: bool) -> Result<(), Mistake> {
    for node in nodes {
        if out.len() > LINES_MOST {
            return Err(mistake(format!("the template fills to more than {LINES_MOST} lines"), "repeat fewer times"));
        }
        match node {
            Node::Line(n, line) => {
                let l = if json { substitute_json(line, env) } else { substitute(line, env) }.map_err(|e| mistake(e, "write the sum with the blanks' names, numbers, + - * / %, ( ), sin, cos, min, max, round").on(*n))?;
                out.push((*n, l));
            }
            Node::Let(n, name, sum) => {
                let v = eval(&unbrace(sum), env).map_err(|e| mistake(format!("let {name}: {e}"), "let NAME = a sum of numbers and the blanks").on(*n))?;
                env.insert(name.clone(), v);
            }
            Node::Repeat(n, sum, var, body) => {
                let times = match eval(sum, env) {
                    Ok(Val::Num(v)) if v >= 0.0 && v.fract() == 0.0 && v <= REPEAT_MOST as f64 => v as usize,
                    Ok(Val::Num(v)) => return Err(mistake(format!("repeat {}: {} times", sum, num_text(v)), format!("repeat a whole number of times from 0 to {REPEAT_MOST}")).on(*n)),
                    Ok(Val::Words { words, .. }) => return Err(mistake(format!("repeat {sum}: {words} isn't a number"), "repeat a number of times").on(*n)),
                    Err(e) => return Err(mistake(format!("repeat {sum}: {e}"), "repeat a sum of numbers and the blanks").on(*n)),
                };
                for k in 1..=times {
                    let mut inner = env.clone();
                    inner.insert(var.clone(), Val::Num(k as f64));
                    expand(body, &mut inner, out, json)?;
                }
            }
            Node::If(n, sum, then, other) => {
                let holds = match eval(sum, env) {
                    Ok(Val::Num(v)) => v != 0.0,
                    Ok(Val::Words { text, .. }) => !text.is_empty(),
                    Err(e) => return Err(mistake(format!("if {sum}: {e}"), "if a sum of numbers and the blanks (count > 2)").on(*n)),
                };
                let mut inner = env.clone();
                expand(if holds { then } else { other }, &mut inner, out, json)?;
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Filling in and putting in.

/// A template filled in: its pieces about 0 0 0 by the template's own ids, what each blank was filled with, the
/// pieces of the world standing in for the template's (its id: the world's), and the template's line of each piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Fill {
    pub pieces: Edits,
    pub values: Vec<(String, Filled)>,
    pub stand_ins: BTreeMap<u32, u32>,
    pub lines: BTreeMap<u32, usize>,
}

/// Template `t` filled in with the values `given` (blank name, words) for world `pack` (`world` as it is; `uid` the
/// first id its pieces will take). Every mistake comes back, not only the first.
pub fn fill(t: &Template, given: &[(String, String)], world: &Edits, pack: u32, uid: u32, lookup: &dyn Lookup) -> Result<Fill, Vec<Mistake>> {
    if t.outline {
        return Err(vec![mistake(
            format!("template {} is a quest across worlds (an outline template), not pieces for one world", t.name),
            format!("make it over the worlds: --level-make {} campaign [with] NAME=VALUE ... (or the worlds' numbers with commas instead of campaign)", t.name),
        )]);
    }
    let (mut env, values, stand_ins) = values_of(t, given, world, pack, uid, lookup)?;
    let nodes = tree(&t.body).map_err(|m| vec![m])?;
    let mut out = Vec::new();
    expand(&nodes, &mut env, &mut out, false).map_err(|m| vec![m])?;
    fill_pieces(world, &out, values, stand_ins)
}

/// The blanks' values (each given, or its default), as the sums see them: the values, what each blank was filled with,
/// and the world's pieces standing in for the template's. Every mistake comes back.
type Values = (Env, Vec<(String, Filled)>, BTreeMap<u32, u32>);

fn values_of(t: &Template, given: &[(String, String)], world: &Edits, pack: u32, uid: u32, lookup: &dyn Lookup) -> Result<Values, Vec<Mistake>> {
    let mut mistakes = Vec::new();
    let names = || t.blanks.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(", ");
    let mut seen = BTreeSet::new();
    for (name, _) in given {
        if t.blank(name).is_none() {
            mistakes.push(mistake(format!("template {} has no blank named {name}", t.name), format!("its blanks are {} (--level-templates lists them)", names())).of(name));
        } else if !seen.insert(name.as_str()) {
            mistakes.push(mistake(format!("{name} is given twice"), format!("give {name} once")).of(name));
        }
    }
    let mut env = Env::new();
    env.insert("world".into(), Val::Num(f64::from(pack)));
    env.insert("uid".into(), Val::Num(f64::from(uid)));
    let mut values = Vec::new();
    let mut stand_ins = BTreeMap::new();
    let mut spare = STAND_IN_IDS;
    for b in &t.blanks {
        let raw = given.iter().find(|(n, _)| *n == b.name).map(|(_, v)| v.as_str());
        let filled = match (raw, &b.default) {
            (Some(v), _) => resolve(b, v, world, lookup),
            (None, Some(d)) => resolve(b, d, world, lookup).map_err(|(e, f)| (format!("{e} (its default)"), f)),
            (None, None) => match (b.kind, b.piece) {
                (Kind::Piece, Some(own)) => Ok(Filled::Own(own)),
                _ => Err((format!("blank {} is missing: {}", b.name, b.about), format!("give {}= {}", b.name, b.kind.form()))),
            },
        };
        let mut filled = match filled {
            Ok(f) => f,
            Err((e, f)) => {
                mistakes.push(mistake(e, f).of(&b.name));
                continue;
            }
        };
        let (words, text, name) = match &mut filled {
            Filled::Number(v) => {
                env.insert(b.name.clone(), Val::Num(*v));
                values.push((b.name.clone(), filled));
                continue;
            }
            Filled::Text(s) => (le::quote(s), s.clone(), s.clone()),
            Filled::Word(s) => (s.clone(), s.clone(), s.clone()),
            Filled::Thing { numbers, name } => {
                let n = numbers.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
                let shown = if name.is_empty() { format!("{} {n}", b.kind.word()) } else { name.clone() };
                (n.clone(), n, shown)
            }
            Filled::Own(own) => (own.to_string(), own.to_string(), String::new()),
            Filled::Piece { id, name, own } => {
                *name = piece_name(world, *id, lookup);
                if name.is_empty() {
                    *name = format!("piece {id}");
                }
                if *own == 0 {
                    *own = spare;
                    spare += 1;
                }
                stand_ins.insert(*own, *id);
                // A thing blank standing for the template's added thing: that thing's own numbers (its line isn't
                // written, but it is still filled in).
                let words = match (b.kind, world.pieces.get(id)) {
                    (Kind::Thing(kind, _), Some(Piece::Added(a))) => match (kind, &a.thing) {
                        ("character", Thing::Character { region, ordinal }) => format!("{region} {ordinal}"),
                        ("item", Thing::Item { id }) => id.to_string(),
                        ("model", Thing::Model { pack, object }) => format!("{pack} {object}"),
                        _ => {
                            mistakes.push(mistake(format!("{}: piece {id} isn't an added {kind}", b.name), format!("give {}= {} of the world (an `add ... {kind}` piece), or {}'s numbers", b.name, an(kind), an(kind))).of(&b.name));
                            continue;
                        }
                    },
                    (Kind::Thing(kind, _), _) => {
                        mistakes.push(mistake(format!("{}: piece {id} isn't an added {kind}", b.name), format!("give {}= {} of the world (an `add ... {kind}` piece), or {}'s numbers", b.name, an(kind), an(kind))).of(&b.name));
                        continue;
                    }
                    _ => own.to_string(),
                };
                (words.clone(), words, name.clone())
            }
        };
        env.insert(b.name.clone(), Val::Words { words, text });
        env.insert(format!("{}.name", b.name), Val::Words { words: le::quote(&name), text: name });
        values.push((b.name.clone(), filled));
    }
    if !mistakes.is_empty() {
        return Err(mistakes);
    }
    Ok((env, values, stand_ins))
}

/// Outline template `t` (part 125) filled in with the values `given` (as `fill` fills a template; `world` the home
/// world's level, `pack` its number, `uid` a number of this make's own): the quest outline as JSON text, and what each
/// blank was filled with. The text is the outline's lines with their values in, the commas a `repeat` left before a
/// `]` or a `}` taken away; the caller reads it as JSON.
pub fn fill_outline(t: &Template, given: &[(String, String)], world: &Edits, pack: u32, uid: u32, lookup: &dyn Lookup) -> Result<(String, Vec<(String, Filled)>), Vec<Mistake>> {
    if !t.outline {
        return Err(vec![mistake(format!("template {} puts pieces into one world, not a quest across worlds", t.name), format!("make it in a world: --level-make {} WORLD at X Y Z [with] NAME=VALUE ...", t.name))]);
    }
    let (mut env, values, _) = values_of(t, given, world, pack, uid, lookup)?;
    let nodes = tree(&t.body).map_err(|m| vec![m])?;
    let mut out = Vec::new();
    expand(&nodes, &mut env, &mut out, true).map_err(|m| vec![m])?;
    let text = out.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>().join("\n");
    Ok((without_last_commas(&text), values))
}

/// A template's filled lines read as a level's pieces (`fill`'s end).
fn fill_pieces(world: &Edits, out: &[(usize, String)], values: Vec<(String, Filled)>, stand_ins: BTreeMap<u32, u32>) -> Result<Fill, Vec<Mistake>> {
    let mut mistakes = Vec::new();
    // The lines read as a level's: pieces only, each id once.
    let mut pieces = Edits::default();
    let mut lines = BTreeMap::new();
    for (n, l) in out {
        let mut w = l.split_whitespace();
        if let (Some(kind), Some(Ok(id))) = (w.next(), w.next().map(str::parse::<u32>)) {
            if le::PIECE_WORDS.contains(&kind) {
                if lines.insert(id, *n).is_some() {
                    mistakes.push(mistake(format!("piece {id} is made twice ({l})"), "give each piece its own id; in a repeat, as a sum of its count ({10 + n})").on(*n));
                    continue;
                }
                if id >= STAND_IN_IDS {
                    mistakes.push(mistake(format!("piece id {id} is too big for a template"), format!("give the template's pieces ids under {STAND_IN_IDS}")).on(*n));
                    continue;
                }
            }
        }
        if let Err(e) = le::read_line(&mut pieces, l) {
            mistakes.push(mistake(format!("{l}: {e}"), "write the line as the guide's lines are written (--level-help), the blanks' values in it").on(*n));
        }
    }
    if pieces.level.is_some() || pieces.start.is_some() || pieces.terrain.is_some() || !pieces.objects.is_empty() || !pieces.scenery.is_empty() || !pieces.groups.is_empty() || !pieces.marks.is_empty() {
        mistakes.push(mistake("a template holds pieces only (no world lines: name, ground, sky, start, terrain, the disc's objects, groups)", "take the world's lines out of the template"));
    }
    if !mistakes.is_empty() {
        return Err(mistakes);
    }
    // Each id a piece names is one of the template's, or a piece of the world standing in.
    for (id, p) in &pieces.pieces {
        let mut p = p.clone();
        let mut stray = Vec::new();
        refs(&mut p, &mut |r| {
            if let Ref::Id(x) = r {
                if !pieces.pieces.contains_key(x) && !stand_ins.contains_key(x) {
                    stray.push(*x);
                }
            }
        });
        for x in stray {
            mistakes.push(mistake(format!("piece {id} names piece {x}, which the template doesn't make"), "name only the template's own pieces (and its piece blanks)").on(lines.get(id).copied().unwrap_or(0)));
        }
    }
    for (own, id) in &stand_ins {
        if *own >= STAND_IN_IDS {
            continue;
        }
        let blank = values.iter().find(|(_, f)| matches!(f, Filled::Piece { own: o, .. } if o == own)).map(|(n, _)| n.clone()).unwrap_or_default();
        match (pieces.pieces.get(own), world.pieces.get(id)) {
            (None, _) => mistakes.push(mistake(format!("blank {blank} fills piece {own}, which the template doesn't make"), format!("give the blank piece ID of one of the template's pieces")).of(&blank)),
            (Some(a), Some(b)) if le::piece_word(a) != le::piece_word(b) => mistakes.push(
                mistake(format!("{blank}: piece {id} is {}, and the template's piece {own} it would stand for is {}", an(le::piece_word(b)), an(le::piece_word(a))), format!("give {blank}= {} of the world", an(le::piece_word(a)))).of(&blank),
            ),
            _ => {}
        }
    }
    if !mistakes.is_empty() {
        return Err(mistakes);
    }
    Ok(Fill { pieces, values, stand_ins, lines })
}

/// An angle in degrees put between -180 and 180.
fn wrapped(a: f32) -> f32 {
    let w = (a + 180.0).rem_euclid(360.0) - 180.0;
    if w == -180.0 { 180.0 } else { w }
}

fn rounded(v: f32) -> f32 {
    let r = (v * 1000.0).round() / 1000.0;
    if r == 0.0 { 0.0 } else { r }
}

/// The filled template's pieces put into world `world` (number `pack`) about `at`, turned `turn` degrees about the
/// up axis: each piece the template makes gets the next free id (in the template's ids' order), what they name among
/// themselves changed to match, and the pieces standing in for the template's named instead. Returns the pieces made
/// (by their new ids, with their names) and each new id's template id.
pub fn place(f: &Fill, world: &Edits, pack: u32, at: [f32; 3], turn: f32) -> Result<(Edits, BTreeMap<u32, u32>), Vec<Mistake>> {
    let first = world.next_id();
    let own: Vec<u32> = f.pieces.pieces.keys().copied().filter(|id| !f.stand_ins.contains_key(id)).collect();
    let mut map: BTreeMap<u32, u32> = own.iter().enumerate().map(|(k, &id)| (id, first + k as u32)).collect();
    let made: BTreeMap<u32, u32> = map.iter().map(|(old, new)| (*new, *old)).collect();
    map.extend(f.stand_ins.iter().map(|(a, b)| (*a, *b)));
    let (s, c) = turn.to_radians().sin_cos();
    let mut out = Edits::default();
    let mut mistakes = Vec::new();
    for old in &own {
        let mut p = f.pieces.pieces[old].clone();
        {
            let pl = p.place_mut();
            let [x, y, z] = pl.at;
            pl.at = [rounded(at[0] + x * c + z * s), rounded(at[1] + y), rounded(at[2] - x * s + z * c)];
            if turn != 0.0 {
                pl.turn[0] = rounded(wrapped(pl.turn[0] + turn));
            }
        }
        refs(&mut p, &mut |r| match r {
            Ref::Id(id) => {
                if let Some(&n) = map.get(id) {
                    *id = n;
                }
            }
            Ref::Go(w, point) => {
                if *w == pack {
                    if let Some(&n) = map.get(point) {
                        *point = n;
                    }
                }
            }
            Ref::Warp(_) => {}
        });
        if let Piece::Quest(q) = &p {
            if let Some((id, _)) = world.pieces.iter().find(|(_, x)| matches!(x, Piece::Quest(o) if o.name == q.name)) {
                mistakes.push(mistake(format!("the world has a quest named \"{}\" already (piece {id})", q.name), "give the template's quest another name (its text blank)").on(f.lines.get(old).copied().unwrap_or(0)));
            }
        }
        out.pieces.insert(map[old], p);
    }
    for (id, n) in &f.pieces.names {
        if let Some(&new) = map.get(id).filter(|_| !f.stand_ins.contains_key(id)) {
            out.names.insert(new, n.clone());
        }
    }
    for ((who, n), &v) in &f.pieces.anim_names {
        match who {
            Some(id) if !f.stand_ins.contains_key(id) => {
                if let Some(&new) = map.get(id) {
                    out.anim_names.insert((Some(new), n.clone()), v);
                }
            }
            Some(_) => {}
            None => {
                if !world.anim_names.contains_key(&(None, n.clone())) {
                    out.anim_names.insert((None, n.clone()), v);
                }
            }
        }
    }
    if !mistakes.is_empty() {
        return Err(mistakes);
    }
    Ok((out, made))
}

/// What a template made in a world.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    /// The level's text after it (as given, when nothing changed).
    pub text: String,
    /// The pieces made, by their new ids, each with its template id.
    pub made: BTreeMap<u32, u32>,
    /// What each blank was filled with.
    pub values: Vec<(String, Filled)>,
    /// The world's pieces used for the template's: the template's id, the world's.
    pub stand_ins: BTreeMap<u32, u32>,
    /// The warnings it brings, and the level's problems after it.
    pub warnings: Vec<String>,
    pub problems: Vec<Problem>,
}

/// Template `t` made in level `text` (world `pack`, one of the user's when `user_world`) about `at`, turned `turn`:
/// filled in with `given`, its pieces added by part 67's operations (each read back from its lines), then the level
/// checked as `--level-check` checks it (`more`: the caller's checks of the disc's things). All or none: an error the
/// level didn't have before refuses it, with the template's line and the piece's lines.
#[allow(clippy::too_many_arguments)]
pub fn make(text: &str, pack: u32, user_world: bool, t: &Template, given: &[(String, String)], at: [f32; 3], turn: f32, lookup: &dyn Lookup, more: &dyn Fn(&str, &Edits) -> Vec<Problem>) -> Result<Made, Vec<Mistake>> {
    let checked = |t: &str| {
        let (e, mut p) = le::check(t, pack, user_world);
        p.extend(more(t, &e));
        (e, p)
    };
    let text = if text.trim().is_empty() { format!("{}\n", le::HEADER) } else { text.to_string() };
    let (old, before) = checked(&text);
    let f = fill(t, given, &old, pack, old.next_id(), lookup)?;
    let (placed, made) = place(&f, &old, pack, at, turn)?;
    let line_of = |new: u32| made.get(&new).and_then(|o| f.lines.get(o)).copied();
    let mut cur = old.clone();
    for &id in made.keys() {
        let block = ops::piece_block(&placed, id);
        if let Err(e) = ops::apply(&mut cur, &ops::Op::AddLine { text: block.clone(), id: None }, pack) {
            let m = mistake(format!("{}: {}", block.lines().next().unwrap_or(""), e.error), e.fix);
            return Err(vec![match line_of(id) {
                Some(l) => m.on(l),
                None => m,
            }]);
        }
    }
    let new_text = ops::patch(&text, &old, &cur);
    let (_, now) = checked(&new_text);
    let fresh = ops::fresh(&before, &now);
    let at_line: BTreeMap<usize, u32> = le::piece_lines(&new_text).iter().map(|(id, l)| (*l, *id)).collect();
    let errors: Vec<Mistake> = fresh
        .iter()
        .filter(|p| p.error)
        .map(|p| {
            let id = at_line.range(..=p.line).next_back().map(|(_, id)| *id).filter(|id| made.contains_key(id));
            let m = match id {
                Some(id) => mistake(p.message.clone(), format!("change the template's line or the blanks' values as the message says (the piece's lines would be: {})", ops::piece_block(&cur, id))),
                None => mistake(p.message.clone(), "change the blanks' values (or the template) as the message says"),
            };
            match id.and_then(line_of) {
                Some(l) => m.on(l),
                None => m,
            }
        })
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(Made { text: new_text, made, values: f.values, stand_ins: f.stand_ins.into_iter().filter(|(own, _)| *own < STAND_IN_IDS).collect(), warnings: fresh.iter().filter(|p| !p.error).map(|p| p.message.clone()).collect(), problems: now })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A catalogue of a few made-up things.
    struct Fake;

    impl Lookup for Fake {
        fn thing(&self, kind: &str, numbers: &[u32]) -> Result<String, String> {
            match (kind, numbers) {
                ("character", [910, 3]) => Ok("Lucy".into()),
                ("character", [910, 4]) => Ok("Tom".into()),
                ("character", [754, 0]) => Ok("Skeleton".into()),
                ("item", [153]) => Ok("Speckled Negg".into()),
                ("item", [50]) => Ok(String::new()),
                ("item", [7]) => Ok("Blue Negg".into()),
                ("item", [8]) => Ok("Blue Negg".into()),
                _ => Err(format!("the catalogue has no {kind} {}", numbers.iter().map(u32::to_string).collect::<Vec<_>>().join(" "))),
            }
        }
        fn named(&self, kind: &str, name: &str) -> Vec<(Vec<u32>, String)> {
            let all: &[(&str, &[u32], &str)] = &[("character", &[910, 3], "Lucy"), ("character", &[910, 4], "Tom"), ("item", &[153], "Speckled Negg"), ("item", &[7], "Blue Negg"), ("item", &[8], "Blue Negg")];
            all.iter().filter(|(k, _, n)| *k == kind && n.eq_ignore_ascii_case(name)).map(|(_, v, n)| (v.to_vec(), n.to_string())).collect()
        }
    }

    fn none(_: &str, _: &Edits) -> Vec<Problem> {
        Vec::new()
    }

    const FETCH: &str = "neo-rs template 1
# A made-up fetch quest for the tests.
about \"Someone asks for a few things lying about.\"
blank giver character default 910 3 piece 1 \"who asks\"
blank item item default 153 \"what to find\"
blank count whole default 3 min 1 max 8 \"how many\"
blank quest text default \"Fetch\" \"the quest's name\"
add 1 character {giver} at 0 0 4 turn 180 0 0
name 1 \"{giver.name}\"
let r = 6 + count
repeat {count}
add {10 + n} item {item} at {r * sin(n * 360 / count)} 0 {r * cos(n * 360 / count)}
event {20 + n} pickup {10 + n} do add fetch{uid} 1
end
quest 2 {quest} side reward money {count * 10}
step 2 1 \"Find {count} {item.name} ({{fetch{uid}}}/{count})\" marker 11
step 2 2 \"Bring them to {giver.name}\" marker 1
talk 3 1 at 0 2 4 if quest \"{quest}\" new
node 3 1 \"{giver.name}\" \"Find my {count} {item.name}?\" do step \"{quest}\" 1
event 4 when if value fetch{uid} >= {count} and step \"{quest}\" = 1 do step \"{quest}\" next
talk 5 1 at 0 2 4 if step \"{quest}\" = 2
node 5 1 \"{giver.name}\" \"Thank you!\" do take {item} {count}; step \"{quest}\" next
if count > 5
point 6 at 0 0 -10
end
";

    fn fetch() -> Template {
        Template::read("fetch", FETCH).unwrap()
    }

    fn given(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn a_template_reads_its_blanks() {
        let t = fetch();
        assert_eq!(t.about, "Someone asks for a few things lying about.");
        assert_eq!(t.blanks.len(), 4);
        let g = &t.blanks[0];
        assert_eq!((g.name.as_str(), g.kind, g.default.as_deref(), g.piece, g.about.as_str(), g.line), ("giver", Kind::Thing("character", 2), Some("910 3"), Some(1), "who asks", 4));
        let c = &t.blanks[2];
        assert_eq!((c.kind, c.min, c.max, c.default.as_deref()), (Kind::Whole, Some(1.0), Some(8.0), Some("3")));
        assert_eq!(t.blanks[3].default.as_deref(), Some("Fetch"));
        assert!(!t.blanks.iter().any(Blank::needed));
        // Mistakes in the file, each with its line.
        let bad = |body: &str| Template::read("x", &format!("{HEADER}\n{body}\n")).unwrap_err();
        assert_eq!(Template::read("x", "neo-rs level 1\n").unwrap_err().line, Some(1));
        assert!(bad("blank count whole").error.contains("needs a line about it"));
        assert!(bad("blank count wobble \"x\"").error.contains("isn't a type"));
        assert!(bad("blank count whole default 2.5 \"x\"").error.contains("whole number"));
        assert!(bad("blank count whole default 9 max 8 \"x\"").error.contains("out of its range"));
        assert!(bad("blank giver character default 910 \"x\"").error.contains("a character takes 2"));
        assert!(bad("blank uid whole \"x\"").error.contains("value of its own"));
        assert!(bad("blank a whole \"x\"\nblank a text \"y\"").error.contains("declared twice"));
        assert!(bad("blank a text piece 3 \"x\"").error.contains("fills a piece"));
        let m = bad("repeat 3\npoint {n} at 0 0 0");
        assert_eq!((m.line, m.error.as_str()), (Some(2), "the repeat has no end"));
        assert_eq!(bad("end").line, Some(2));
        assert!(bad("else").error.contains("no if"));
    }

    #[test]
    fn filling_in_works_out_the_sums_the_repeats_and_the_names() {
        let t = fetch();
        let world = Edits::default();
        let f = fill(&t, &given(&[("count", "4"), ("quest", "Lucy's \"neggs\"")]), &world, 91000, 1, &Fake).unwrap();
        // The giver, four items and their pickups, the quest, two talks and the when event; no point (count isn't > 5).
        assert_eq!(f.pieces.pieces.keys().copied().collect::<Vec<_>>(), vec![1, 2, 3, 4, 5, 11, 12, 13, 14, 21, 22, 23, 24]);
        assert_eq!(f.pieces.names.get(&1).map(String::as_str), Some("Lucy"));
        // The items round a ring of 10: the first a quarter turn round (10 along x), the second half, the last whole.
        assert_eq!(f.pieces.pieces[&11].place().at, [10.0, 0.0, 0.0]);
        assert_eq!(f.pieces.pieces[&12].place().at, [0.0, 0.0, -10.0]);
        assert_eq!(f.pieces.pieces[&14].place().at, [0.0, 0.0, 10.0]);
        let back = f.pieces.write();
        assert!(back.contains("event 21 pickup 11 do add fetch1 1\n"), "{back}");
        assert!(back.contains("quest 2 \"Lucy's \\\"neggs\\\"\" side reward money 40"), "{back}");
        assert!(back.contains("step 2 1 \"Find 4 Speckled Negg ({fetch1}/4)\" marker 11"), "{back}");
        assert!(back.contains("node 5 1 \"Lucy\" \"Thank you!\" do take 153 4; step \"Lucy's \\\"neggs\\\"\" next"), "{back}");
        assert_eq!(f.values.iter().map(|(n, v)| format!("{n}={}", v.said())).collect::<Vec<_>>(), vec!["giver=910 3 (Lucy)", "item=153 (Speckled Negg)", "count=4", "quest=Lucy's \"neggs\""]);
        // A name from the catalogue, and the if's lines.
        let f = fill(&t, &given(&[("giver", "tom"), ("count", "6"), ("item", "speckled negg")]), &world, 91000, 40, &Fake).unwrap();
        assert!(f.pieces.pieces.contains_key(&6));
        assert_eq!(f.pieces.names.get(&1).map(String::as_str), Some("Tom"));
        assert!(f.pieces.write().contains("add fetch40 1"));
    }

    #[test]
    fn mistakes_in_the_values_are_each_said_with_their_blank() {
        let t = fetch();
        let world = Edits::default();
        let all = fill(&t, &given(&[("count", "three"), ("item", "Blue Negg"), ("giver", "910 9"), ("colour", "red")]), &world, 91000, 1, &Fake).unwrap_err();
        let by = |b: &str| all.iter().find(|m| m.blank.as_deref() == Some(b)).unwrap_or_else(|| panic!("{b}: {all:?}"));
        assert!(by("colour").error.contains("no blank named colour") && by("colour").fix.contains("giver, item, count, quest"));
        assert!(by("count").error.contains("takes a whole number") && by("count").fix.contains("from 1 to 8"), "{:?}", by("count"));
        assert!(by("item").error.contains("2 items are named \"Blue Negg\": 7 (Blue Negg), 8 (Blue Negg)"), "{:?}", by("item"));
        assert!(by("giver").error.contains("the catalogue has no character 910 9"));
        assert_eq!(all.len(), 4);
        // Out of its range, the wrong count of numbers, a name nothing has.
        let m = fill(&t, &given(&[("count", "9")]), &world, 91000, 1, &Fake).unwrap_err();
        assert!(m[0].error.contains("out of its range"));
        let m = fill(&t, &given(&[("item", "153 2")]), &world, 91000, 1, &Fake).unwrap_err();
        assert!(m[0].error.contains("takes an item:"), "{m:?}");
        let m = fill(&t, &given(&[("giver", "Nobody")]), &world, 91000, 1, &Fake).unwrap_err();
        assert!(m[0].error.contains("no character is named \"Nobody\"") && m[0].fix.contains("or a piece of the world"), "{m:?}");
        // A word: written bare; more than one is refused.
        let w = Template::read("t", &format!("{HEADER}\nblank g word default stone \"the paving\"\npaint 1 {{g}} at 0 0 0 size 4 1 4\n")).unwrap();
        assert!(fill(&w, &[], &world, 91000, 1, &Fake).unwrap().pieces.write().contains("paint 1 stone "));
        let m = fill(&w, &given(&[("g", "red brick")]), &world, 91000, 1, &Fake).unwrap_err();
        assert!(m[0].error.contains("takes one word"), "{m:?}");
        // A blank with no default, missing.
        let needs =Template::read("t", &format!("{HEADER}\nblank who character \"who\"\nadd 1 character {{who}} at 0 0 0\n")).unwrap();
        let m = fill(&needs, &[], &world, 91000, 1, &Fake).unwrap_err();
        assert_eq!((m[0].blank.as_deref(), m[0].error.as_str()), (Some("who"), "blank who is missing: who"));
        assert!(m[0].fix.contains("REGION RECORD"));
    }

    #[test]
    fn mistakes_in_the_lines_say_their_template_line() {
        let world = Edits::default();
        let one = |body: &str| {
            let t = Template::read("t", &format!("{HEADER}\nblank count whole default 2 \"how many\"\n{body}\n")).unwrap();
            fill(&t, &[], &world, 91000, 1, &Fake).unwrap_err().remove(0)
        };
        let m = one("point 1 at {colour} 0 0");
        assert_eq!(m.line, Some(3));
        assert!(m.error.contains("no blank or value is named colour"), "{m:?}");
        let m = one("sign 1 \"{found} of {count}\" at 0 0 0");
        assert!(m.error.contains("written {{found}}"), "{m:?}");
        assert!(one("point 1 at {count +} 0 0").error.contains("ends too soon"));
        assert!(one("repeat count * 100\npoint {n} at 0 0 0\nend").error.contains("200 times"));
        assert!(one("repeat count\npoint 1 at 0 0 0\nend").error.contains("piece 1 is made twice"));
        assert!(one("event 1 talk 9 do heal").error.contains("names piece 9, which the template doesn't make"));
        assert!(one("name \"World\"").error.contains("pieces only"));
        assert!(one("point 1 at nowhere").error.starts_with("point 1 at nowhere:"));
        assert_eq!(one("point 1 at {count / 0} 0 0").error, "{count / 0}: a division by 0");
    }

    #[test]
    fn a_made_template_has_new_ids_turned_about_its_point_and_a_piece_of_the_world_may_stand_in() {
        let t = fetch();
        let level = "neo-rs level 1\nname \"Meadow\"\nstart at 0 0 0\nadd 1 character 910 4 at 30 0 30\nname 1 \"Tom\"\npoint 2 at 5 0 5\n";
        let made = make(level, 91000, true, &t, &given(&[("count", "2")]), [100.0, 0.0, 50.0], 90.0, &Fake, &none).unwrap();
        // Ids from 3 on, in the template's order: the giver (1), the quest (2), ... the items (11, 12).
        assert_eq!(made.made.iter().map(|(n, o)| (*n, *o)).collect::<Vec<_>>(), vec![(3, 1), (4, 2), (5, 3), (6, 4), (7, 5), (8, 11), (9, 12), (10, 21), (11, 22)]);
        let (e, errors) = Edits::parse(&made.text);
        assert!(errors.is_empty(), "{errors:?}");
        // Turned 90: the giver's 0 0 4 goes to 4 0 0 from the point, facing 180 + 90.
        let g = e.pieces[&3].place();
        assert_eq!((g.at, g.turn[0]), ([104.0, 0.0, 50.0], -90.0));
        // Every piece moved and turned with the point (an event's place too: where the editor shows it).
        assert!(made.text.contains("talk 5 3 at 104 2 50 turn 90 0 0 if quest \"Fetch\" new"), "{}", made.text);
        assert!(made.text.contains("event 10 pickup 8 at 100 0 50 turn 90 0 0 do add fetch3 1"), "{}", made.text);
        assert!(made.text.contains("step 4 1 \"Find 2 Speckled Negg ({fetch3}/2)\" marker 8"), "{}", made.text);
        // The world's lines are kept as they were, the new ones after them.
        assert!(made.text.starts_with(level), "{}", made.text);
        assert!(made.stand_ins.is_empty());
        // Tom (piece 1 of the world) given as the giver, by his name: no character made, the talks his.
        let made = make(level, 91000, true, &t, &given(&[("giver", "Tom"), ("count", "1"), ("quest", "Tom's")]), [0.0; 3], 0.0, &Fake, &none).unwrap();
        assert_eq!(made.stand_ins, BTreeMap::from([(1, 1)]));
        assert!(!made.made.values().any(|o| *o == 1));
        assert!(made.text.contains("node 4 1 \"Tom\" \"Find my 1 Speckled Negg?\""), "{}", made.text);
        assert!(made.text.contains("talk 4 1 at 0 2 4 if quest \"Tom's\" new"), "{}", made.text);
        assert_eq!(made.values[0].1, Filled::Piece { id: 1, name: "Tom".into(), own: 1 });
        // By its id too (one number for a character is a piece); a point can't stand in for a character.
        assert!(make(level, 91000, true, &t, &given(&[("giver", "1"), ("quest", "Q")]), [0.0; 3], 0.0, &Fake, &none).is_ok());
        let m = make(level, 91000, true, &t, &given(&[("giver", "piece 2")]), [0.0; 3], 0.0, &Fake, &none).unwrap_err();
        assert!(m[0].error.contains("piece 2 isn't an added character"), "{m:?}");
        let m = make(level, 91000, true, &t, &given(&[("giver", "7")]), [0.0; 3], 0.0, &Fake, &none).unwrap_err();
        assert!(m[0].error.contains("the world has no piece 7"), "{m:?}");
    }

    #[test]
    fn a_make_is_all_or_none() {
        let t = fetch();
        let level = "neo-rs level 1\nstart at 0 0 0\nquest 1 \"Fetch\" side at 0 0 0\nstep 1 1 \"Go\"\n";
        // The quest's name taken: refused, with the template's line.
        let m = make(level, 91000, true, &t, &[], [0.0; 3], 0.0, &Fake, &none).unwrap_err();
        assert!(m[0].error.contains("a quest named \"Fetch\" already (piece 1)") && m[0].line == Some(15), "{m:?}");
        // An error the level checker finds (an item the caller's check says isn't on the disc): refused, with the
        // piece's line in the fix and the template's line.
        let item = Template::read("t", &format!("{HEADER}\nblank what item default 50 \"x\"\npoint 1 at 0 0 0\nadd 2 item {{what}} at 1 0 1\n")).unwrap();
        let no_items = |_: &str, e: &Edits| -> Vec<Problem> {
            e.pieces.iter().filter(|(_, p)| matches!(p, Piece::Added(a) if matches!(a.thing, Thing::Item { id: 50 }))).map(|(id, _)| Problem { line: le::piece_lines(&e.write()).get(id).copied().unwrap_or(0), error: true, message: "item 50 isn't on the disc".into() }).collect()
        };
        let m = make("neo-rs level 1\n", 91000, true, &item, &[], [0.0; 3], 0.0, &Fake, &no_items).unwrap_err();
        assert_eq!(m.len(), 1);
        assert!(m[0].error.contains("item 50 isn't on the disc") && m[0].fix.contains("add 2 item 50 at 1 0 1"), "{m:?}");
        assert_eq!(m[0].line, Some(4));
        // A make into an empty file writes the header first.
        let made = make("", 91003, true, &item, &[], [0.0, 1.0, 0.0], 0.0, &Fake, &none).unwrap();
        assert!(made.text.starts_with("neo-rs level 1\n") && made.text.contains("add 2 item 50 at 1 1 1"), "{}", made.text);
    }

    #[test]
    fn a_piece_blank_names_a_piece_of_the_world_or_the_templates_own() {
        let t = Template::read(
            "walk",
            &format!(
                "{HEADER}\nblank goal piece piece 2 \"where to walk\"\nblank start piece \"where from\"\nadd 1 character 910 3 at 0 0 0\npoint 2 at 0 0 20\nevent 3 enter do walk 1 {{goal}}; place 1 {{start}}; text \"To {{goal.name}}\"\n"
            ),
        )
        .unwrap();
        let level = "neo-rs level 1\npoint 1 at 50 0 50\nname 1 \"Well\"\npoint 2 at -50 0 0\n";
        let m = make(level, 91000, true, &t, &[], [0.0; 3], 0.0, &Fake, &none).unwrap_err();
        assert!(m[0].error.contains("blank start is missing"), "{m:?}");
        // The template's own point 2 for the goal, the world's point 2 for the start (its id isn't changed).
        let made = make(level, 91000, true, &t, &given(&[("start", "2")]), [0.0; 3], 0.0, &Fake, &none).unwrap();
        assert!(made.text.contains("event 5 enter do walk 3 4; place 3 2; text \"To \""), "{}", made.text);
        // The world's Well for the goal: its point 2 isn't made.
        let made = make(level, 91000, true, &t, &given(&[("start", "piece 2"), ("goal", "well")]), [0.0; 3], 0.0, &Fake, &none).unwrap();
        assert!(made.text.contains("event 4 enter do walk 3 1; place 3 2; text \"To Well\""), "{}", made.text);
        assert_eq!(made.made.len(), 2);
    }

    /// A catalogue that has everything, with no names.
    struct Any;

    impl Lookup for Any {
        fn thing(&self, _: &str, _: &[u32]) -> Result<String, String> {
            Ok(String::new())
        }
        fn named(&self, _: &str, _: &str) -> Vec<(Vec<u32>, String)> {
            Vec::new()
        }
    }

    /// The guide's Templates section: its commands, tools and types, and its example, which reads and is made.
    #[test]
    fn the_ai_guide_has_templates() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        let at = guide.find("### Templates").expect("the section");
        let end = guide.find("\n## The world").expect("the world's section");
        assert!(at < end);
        let section = &guide[at..end];
        for w in ["--level-templates", "--level-make", "`template list`", "`template make", "`template_list`", "`template_make`", "`about \"WORDS\"`", "`blank NAME TYPE", "`let NAME", "`repeat SUM", "`if SUM", "`world`", "`uid`", "`{{`"] {
            assert!(section.contains(w), "the section has no {w}");
        }
        for k in ["whole", "number", "text", "word", "piece"].into_iter().chain(THINGS.iter().map(|t| t.0)) {
            assert!(section.contains(&format!("`{k}`")), "the section has no `{k}`");
        }
        let example = section.split("```").nth(1).expect("its example").trim_start_matches("text").trim();
        let t = Template::read("ring", example).unwrap();
        let made = make("neo-rs level 1\nstart at 0 0 0\n", 91000, true, &t, &[], [0.0; 3], 0.0, &Any, &none).unwrap();
        assert_eq!(made.made.len(), 14);
        assert!(made.problems.is_empty(), "{:?}", made.problems);
        assert!(made.text.contains("event 2 when if value ring1 >= 6 do text \"All 6 of them! You have {money} NP.\""), "{}", made.text);
    }

    /// Part 125: an outline template (a quest across worlds) read and filled in as JSON text: values in its strings as
    /// words, elsewhere as JSON (a number, a thing's numbers as a list, words as a string), the JSON's own braces kept,
    /// `{{...}}` a value the journal shows, and the comma a repeat leaves before a `]` taken away.
    #[test]
    fn an_outline_template_fills_in_as_json() {
        let text = "neo-rs template 1
about \"An errand between two places.\"
blank home whole default 91000 min 91000 max 91999 \"where it is given\"
blank away whole default 91001 min 91000 max 91999 \"where it goes\"
blank giver character default 910 3 \"who asks\"
blank thing item default 153 \"what is taken\"
blank count whole default 2 min 1 max 4 \"how many\"
blank quest text default \"The \\\"long\\\" way\" \"the quest's name\"
let far = count * 10
outline
{\"quest\": \"{quest}\", \"reward\": [\"money {far}\"],
 \"make\": [
   {\"world\": {home}, \"line\": \"add _ character {giver} at 0 0 {far}\", \"name\": \"{giver.name}\"},
repeat count
   {\"world\": {away}, \"line\": \"add _ item {thing} at {n * 3} 0 0\", \"name\": \"{thing.name} {n}\"},
end
 ],
 \"giver\": {\"world\": {home}, \"who\": \"{giver.name}\", \"say\": [\"Take {count} of them to {away}?\"], \"do\": [\"give {thing} 1\"]},
 \"steps\": [{\"world\": {away}, \"text\": \"Found {{got}} of {count}\", \"needs\": {\"pickup\": \"{thing.name} 1\"}, \"look\": {giver}, \"n\": {count}}]}
";
        let t = Template::read("errand", text).unwrap();
        assert!(t.outline);
        let (json, values) = fill_outline(&t, &[("count".into(), "3".into())], &Edits::default(), 91000, 7, &Fake).unwrap();
        assert_eq!(values.len(), 6);
        let want = "{\"quest\": \"The \\\"long\\\" way\", \"reward\": [\"money 30\"],
\"make\": [
{\"world\": 91000, \"line\": \"add _ character 910 3 at 0 0 30\", \"name\": \"Lucy\"},
{\"world\": 91001, \"line\": \"add _ item 153 at 3 0 0\", \"name\": \"Speckled Negg 1\"},
{\"world\": 91001, \"line\": \"add _ item 153 at 6 0 0\", \"name\": \"Speckled Negg 2\"},
{\"world\": 91001, \"line\": \"add _ item 153 at 9 0 0\", \"name\": \"Speckled Negg 3\"}
],
\"giver\": {\"world\": 91000, \"who\": \"Lucy\", \"say\": [\"Take 3 of them to 91001?\"], \"do\": [\"give 153 1\"]},
\"steps\": [{\"world\": 91001, \"text\": \"Found {got} of 3\", \"needs\": {\"pickup\": \"Speckled Negg 1\"}, \"look\": [910, 3], \"n\": 3}]}";
        assert_eq!(json, want);
        // A piece template isn't made as an outline, nor an outline template as pieces.
        assert!(fill(&t, &[], &Edits::default(), 91000, 7, &Fake).unwrap_err()[0].fix.contains("--level-make errand campaign"));
        assert!(fill_outline(&fetch(), &[], &Edits::default(), 91000, 7, &Fake).unwrap_err()[0].error.contains("puts pieces into one world"));
        // A blank's mistake comes back as a piece template's do; a sum's, with its line.
        let e = fill_outline(&t, &[("home".into(), "5".into())], &Edits::default(), 91000, 7, &Fake).unwrap_err();
        assert_eq!(e[0].blank.as_deref(), Some("home"));
        let bad = Template::read("bad", "neo-rs template 1\noutline\n{\"quest\": \"{nobody}\"}\n").unwrap();
        let e = fill_outline(&bad, &[], &Edits::default(), 91000, 7, &Fake).unwrap_err();
        assert!(e[0].error.contains("no blank or value is named nobody") && e[0].line == Some(3), "{e:?}");
        // Read: pieces before the outline, the line twice, and no outline after it are refused.
        assert!(Template::read("x", "neo-rs template 1\nadd 1 item 153 at 0 0 0\noutline\n{}\n").unwrap_err().error.contains("pieces' lines before its outline"));
        assert!(Template::read("x", "neo-rs template 1\noutline\n{}\noutline\n").unwrap_err().error.contains("twice"));
        assert!(Template::read("x", "neo-rs template 1\nlet a = 1\noutline\n").unwrap_err().error.contains("no outline after"));
        // Commas before a ] or a } go, and none inside a string.
        assert_eq!(without_last_commas("{\"a\": [1, 2, ], \"b\": \"x, ]\",\n}"), "{\"a\": [1, 2 ], \"b\": \"x, ]\"\n}");
    }

    #[test]
    fn numbers_are_written_as_the_file_writes_them() {
        assert_eq!(num_text(3.0), "3");
        assert_eq!(num_text(-0.0), "0");
        assert_eq!(num_text(2.5), "2.5");
        assert_eq!(num_text(1.0 / 3.0), "0.3333");
        assert_eq!(num_text(-0.00001), "0");
        let env = Env::from([("count".to_string(), Val::Num(4.0))]);
        let v = |s: &str| match eval(s, &env).unwrap() {
            Val::Num(n) => n,
            w => panic!("{w:?}"),
        };
        assert_eq!(v("1 + 2 * 3"), 7.0);
        assert_eq!(v("(1 + 2) * -3"), -9.0);
        assert_eq!(v("count % 3 + max(1, count, 2) - min(5)"), 0.0);
        assert_eq!(v("count >= 4"), 1.0);
        assert_eq!(v("count = 3"), 0.0);
        assert!((v("sin(30)") - 0.5).abs() < 1e-9);
        assert_eq!(v("round(2.6) + floor(2.6) + ceil(2.1) + abs(-1)"), 9.0);
        assert!(eval("count count", &env).unwrap_err().contains("left over"));
        assert!(eval("nope(1)", &env).unwrap_err().contains("isn't one of the sums' words"));
    }
}
