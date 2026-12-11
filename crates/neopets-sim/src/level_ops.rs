//! Changes as operations (docs/EDITOR-ROADMAP.md part 67; this build's own, for AIs and scripts, not the game's): a
//! level changed by typed operations (a piece added, one of its fields set, moved, turned or deleted, an event or an
//! action added, a quest's step, a talk's node, a name) instead of its file being written whole.
//!
//! Each operation works on the parsed level (`Edits`). Its field names are the level format's own keywords and its
//! values the file's own words, and the parser itself says what a field takes and where it goes in its line: nothing
//! here lists a kind of line's fields, so a field the format gains works here at once. Where a field's words end is
//! found by reading the line again without them, and where a new field goes by reading it again with the field in
//! each place: the reading whose piece changes least is taken (a list of ids beside it doesn't swallow its numbers).
//!
//! A batch (`run`) is checked one operation at a time, by reading the text back and by the level checker
//! (`level_edit::check`, and what the caller adds), and is all or nothing. The text it ends with keeps the file's other
//! lines as they were (their order, comments and spacing): only the lines of what changed are written again (`patch`).
//!
//! An `add`, a `move` or a `turn` may be placed by relation instead of by coordinates (`Op::Place`, part 79's
//! `level_place`): in front of a piece, against a wall, in a ring, along a path, facing something. The placement is
//! worked out against the world's ground (the caller's `Ground`) and the level as the batch has made it so far, and
//! goes in as an ordinary operation.

use std::collections::{BTreeMap, BTreeSet};

use crate::level_edit::{self as le, Action, Edits, Node, Once, Piece, Place, Problem, QuestStep, Talk, TalkWho, UserQuest, Word, HEADER};
use crate::level_place::{self as lp, Ground, Placed, Relation};
use crate::prefab::{refs, Ref};

/// What a `set` changes: a piece's own line, a step of a quest, a node of a talk, or the world's settings.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    World,
    Piece(u32),
    /// Quest id, step number.
    Step(u32, u32),
    /// Talk id, node number.
    Node(u32, u32),
}

/// A field's new value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// The file's own words (numbers, words, quoted text), as they are.
    Words(String),
    /// Words given as text: read as the file's words, or (when the line won't read that way) as one quoted string.
    Text(String),
    /// A word that stands alone (`hide`, `once`, `own`, `invisible`): there or not.
    Flag(bool),
    /// The field written once for each (a repeated keyword, as a quest's `reward`s).
    Each(Vec<Value>),
    /// The field taken away.
    Remove,
}

/// An operation on a level.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// A piece from its line, as the file writes it, and the lines that go with it (a talk's `node`s, a quest's
    /// `step`s, its `name`). The id may be left out of them or written `_`: then it is `id`, or the next free one.
    AddLine { text: String, id: Option<u32> },
    /// A piece of kind `kind` (its line's first word, or what `add` adds: model, character, item, scenery; more words
    /// after it are the kind's own words, as `what`), the words that follow its id (`what`), and its fields by their
    /// keywords (`at`, `turn` and `size` as three numbers each). `name` names it.
    Add { kind: String, id: Option<u32>, what: Option<Value>, fields: Vec<(String, Value)>, name: Option<String> },
    /// One field of a piece's line (or of a step's, a node's, or the world's settings) set, written again or taken away.
    Set { target: Target, field: String, value: Value },
    /// A piece moved to a place or by an offset.
    Move { id: u32, to: Option<[f32; 3]>, by: Option<[f32; 3]> },
    /// A piece turned: each of yaw, pitch and roll given set, then `by` added.
    Turn { id: u32, to: [Option<f32>; 3], by: [f32; 3] },
    /// A piece taken away (a group: taken away, what is in it kept). With `strict`, refused while anything names it.
    Delete { id: u32, strict: bool },
    /// An event: the words after its id (`talk 3 once if ... do ...`).
    AddEvent { id: Option<u32>, text: String },
    /// Actions (one, or several with `;` between them) put in an event's actions, or a talk's node's, before action
    /// `at` (counted from 0; the end when None).
    AddAction { id: u32, node: Option<u32>, text: String, at: Option<usize> },
    /// A quest's step: the words after `step QUEST N` (`"TEXT" [marker ID] [reward ...]`); the next number when None.
    AddStep { id: u32, n: Option<u32>, text: String },
    /// A talk's node: the words after `node TALK N`; the next number when None.
    AddNode { id: u32, n: Option<u32>, text: String },
    /// A piece's (or a group's) name in the editor's Hierarchy; None takes a piece's away.
    Rename { id: u32, name: Option<String> },
    /// An `Add` or `AddLine` (its `at` only where it starts looking from), a `Move` (with no `to` or `by`) or a `Turn`
    /// placed by relation (docs/EDITOR-ROADMAP.md part 79): put by a piece, against a wall, in a ring, along a path,
    /// facing something. An add put in a ring or along a path is copied to each of its spots; a turn changes only the
    /// turn, by `how`'s facing. It needs the world's ground (`run_with`).
    Place { op: Box<Op>, how: Relation },
}

/// What an operation did: the piece it made or changed (and its step or node), where an action went, what to look at
/// (warnings), the piece's lines as the file now has them (filled in by `run`; a placement's every piece's), and
/// where a placement put each piece.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Done {
    pub id: Option<u32>,
    pub sub: Option<u32>,
    pub index: Option<usize>,
    pub warnings: Vec<String>,
    pub line: String,
    pub placed: Vec<Placed>,
}

/// Why an operation was refused, and how to put it right.
#[derive(Clone, Debug, PartialEq)]
pub struct Failed {
    pub error: String,
    pub fix: String,
}

fn fail(error: impl Into<String>, fix: impl Into<String>) -> Failed {
    Failed { error: error.into(), fix: fix.into() }
}

/// The world's settings a `set` with no id changes.
pub const WORLD_FIELDS: [&str; 13] = ["name", "ground", "sky", "sun", "ambient", "music", "light", "haze", "base", "start", "terrain", "interior", "join"];

/// What `add` adds (the words after `add ID`); every other kind of piece is its line's first word.
const THINGS: [&str; 4] = ["model", "character", "item", "scenery"];

/// Text quoted as the file writes it (`"`, `\` and new lines escaped).
pub fn quote(t: &str) -> String {
    le::quote(t)
}

/// The words of a line written back (quoted words quoted again).
fn join(toks: &[Word]) -> String {
    let mut s = String::new();
    for t in toks {
        if !s.is_empty() && !matches!(t, Word::Semi) {
            s.push(' ');
        }
        match t {
            Word::Bare(w) => s.push_str(w),
            Word::Quoted(q) => s.push_str(&le::quote(q)),
            Word::Semi => s.push(';'),
        }
    }
    s
}

fn bare(toks: &[Word], k: usize) -> &str {
    match toks.get(k) {
        Some(Word::Bare(w)) => w,
        _ => "",
    }
}

fn is_number(w: &Word) -> bool {
    matches!(w, Word::Bare(x) if x.parse::<f64>().is_ok())
}

/// A piece's lines as the file writes them: its line, its talk's nodes or quest's steps, its name, its editor line and
/// its animation names.
pub fn piece_block(e: &Edits, id: u32) -> String {
    let mut mini = Edits::default();
    let Some(p) = e.pieces.get(&id) else { return String::new() };
    mini.pieces.insert(id, p.clone());
    if let Some(n) = e.names.get(&id) {
        mini.names.insert(id, n.clone());
    }
    if let Some(m) = e.marks.get(&id) {
        mini.marks.insert(id, *m);
    }
    for (k, v) in e.anim_names.iter().filter(|((w, _), _)| *w == Some(id)) {
        mini.anim_names.insert(k.clone(), *v);
    }
    let s = mini.write();
    s.strip_prefix(HEADER).unwrap_or(&s).trim().to_string()
}

/// The world's settings' lines as the file writes them.
pub fn world_block(e: &Edits) -> String {
    let s = Edits { level: e.level.clone(), start: e.start, terrain: e.terrain.clone(), ..Edits::default() }.write();
    s.strip_prefix(HEADER).unwrap_or(&s).trim().to_string()
}

fn groups_block(e: &Edits) -> String {
    let s = Edits { groups: e.groups.clone(), ..Edits::default() }.write();
    s.strip_prefix(HEADER).unwrap_or(&s).trim().to_string()
}

/// The one line a target is written on (a piece's own line, without its nodes, steps or name).
fn own_line(e: &Edits, t: &Target) -> Option<String> {
    match *t {
        Target::World => None,
        Target::Piece(id) => {
            let p = e.pieces.get(&id)?;
            let s = Edits { pieces: [(id, p.clone())].into(), ..Edits::default() }.write();
            s.lines().nth(1).map(str::to_string)
        }
        Target::Step(q, n) => match e.pieces.get(&q) {
            Some(Piece::Quest(x)) => x.steps.get(&n).map(|s| format!("step {q} {n} {}", le::step_text(s))),
            _ => None,
        },
        Target::Node(k, n) => match e.pieces.get(&k) {
            Some(Piece::Talk(x)) => x.nodes.get(&n).map(|s| format!("node {k} {n} {}", le::node_text(s))),
            _ => None,
        },
    }
}

/// What a target's line reads as.
#[derive(Debug)]
enum Got {
    Piece(Piece),
    Step(QuestStep),
    Node(Node),
}

fn empty_quest() -> Piece {
    Piece::Quest(UserQuest { name: "q".into(), side: false, about: String::new(), rewards: Vec::new(), place: Place::default(), steps: BTreeMap::new() })
}

fn empty_talk() -> Piece {
    Piece::Talk(Talk { who: TalkWho::Added(0), place: Place::default(), once: Once::Always, tests: Vec::new(), nodes: BTreeMap::new() })
}

/// A target's line read on its own (a step's or a node's with an empty quest or talk to go in).
fn parse_target(t: &Target, line: &str) -> Result<Got, String> {
    let mut e = Edits::default();
    match *t {
        Target::World => Err("the world's settings aren't one line".into()),
        Target::Piece(id) => {
            le::read_line(&mut e, line)?;
            let p = e.pieces.remove(&id).ok_or_else(|| format!("the line doesn't make piece {id}"))?;
            Ok(Got::Piece(p))
        }
        Target::Step(q, n) => {
            e.pieces.insert(q, empty_quest());
            le::read_line(&mut e, line)?;
            match e.pieces.remove(&q) {
                Some(Piece::Quest(mut x)) => x.steps.remove(&n).map(Got::Step).ok_or_else(|| format!("the line doesn't make step {n}")),
                _ => Err(format!("there is no quest {q}")),
            }
        }
        Target::Node(k, n) => {
            e.pieces.insert(k, empty_talk());
            le::read_line(&mut e, line)?;
            match e.pieces.remove(&k) {
                Some(Piece::Talk(mut x)) => x.nodes.remove(&n).map(Got::Node).ok_or_else(|| format!("the line doesn't make node {n}")),
                _ => Err(format!("there is no talk {k}")),
            }
        }
    }
}

/// What a reading holds, to compare with another: each innermost field of its debug form by its path (`kind.things`)
/// with its value's words, in order, and the form's words.
#[derive(Default)]
struct Reading {
    leaves: Vec<(String, String)>,
    words: Vec<String>,
}

fn tokens_of(g: &Got) -> Reading {
    let d = format!("{g:?}");
    let words = d.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))).filter(|s| !s.is_empty()).map(str::to_string).collect();
    Reading { leaves: leaves(&d), words }
}

/// The innermost fields of a debug form (`name: value`), each with its path and its value's text.
fn leaves(d: &str) -> Vec<(String, String)> {
    let b = d.as_bytes();
    let mut out = Vec::new();
    // The fields open: path, where its value starts, the depth it is at, whether a field is inside it.
    let mut open: Vec<(String, usize, i32, bool)> = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if in_str {
            if c == b'\\' {
                i += 2;
                continue;
            }
            in_str = c != b'"';
            i += 1;
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'{' | b'[' | b'(' => depth += 1,
            b'}' | b']' | b')' | b',' => {
                if c != b',' {
                    depth -= 1;
                }
                while let Some(top) = open.last() {
                    if !((c == b',' && top.2 == depth) || top.2 > depth) {
                        break;
                    }
                    if let Some((path, start, _, inner)) = open.pop() {
                        if !inner {
                            out.push((path, d[start..i].trim().to_string()));
                        }
                    }
                }
            }
            _ if c.is_ascii_alphabetic() || c == b'_' => {
                let s = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                if d[i..].starts_with(": ") {
                    let path = match open.last_mut() {
                        Some(p) => {
                            p.3 = true;
                            format!("{}.{}", p.0, &d[s..i])
                        }
                        None => d[s..i].to_string(),
                    };
                    open.push((path, i + 2, depth, false));
                    i += 2;
                }
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    while let Some((path, start, _, inner)) = open.pop() {
        if !inner {
            out.push((path, d[start..].trim().to_string()));
        }
    }
    out
}

/// How far apart two readings are: first how many of their fields differ, then how many of their words.
fn distance(a: &Reading, b: &Reading) -> (usize, usize) {
    let mut by: BTreeMap<&str, (Vec<&str>, Vec<&str>)> = BTreeMap::new();
    for (p, v) in &a.leaves {
        by.entry(p).or_default().0.push(v);
    }
    for (p, v) in &b.leaves {
        by.entry(p).or_default().1.push(v);
    }
    let fields = by.values().map(|(x, y)| x.iter().zip(y).filter(|(p, q)| p != q).count() + x.len().abs_diff(y.len())).sum();
    (fields, word_distance(&a.words, &b.words))
}

/// The words in one list and not the other (from their longest common run).
fn word_distance(a: &[String], b: &[String]) -> usize {
    let p = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[p..], &b[p..]);
    let s = a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[..a.len() - s], &b[..b.len() - s]);
    if a.len().saturating_mul(b.len()) > 4_000_000 {
        return a.len() + b.len();
    }
    let mut prev = vec![0usize; b.len() + 1];
    for x in a {
        let mut cur = vec![0usize; b.len() + 1];
        for (j, y) in b.iter().enumerate() {
            cur[j + 1] = if x == y { prev[j] + 1 } else { cur[j].max(prev[j + 1]) };
        }
        prev = cur;
    }
    a.len() + b.len() - 2 * prev[b.len()]
}

/// Where a target's fields start in its line (after the kind and id; a quest's name, a step's or a node's own words).
fn keyword_start(t: &Target, toks: &[Word]) -> usize {
    match t {
        Target::Step(..) => 4,
        Target::Node(..) => 5,
        _ if bare(toks, 0) == "quest" => 3,
        _ => 2,
    }
}

/// Where a field is looked for in a line: an event's or a talk's own words come before its tests and actions (`if`,
/// `do`), a node's before its actions; `if` and `do` themselves are looked for up to the actions and to the end.
fn region(t: &Target, toks: &[Word], field: &str, start: usize) -> (usize, usize) {
    let kind = bare(toks, 0);
    let find = |words: &[&str]| (start..toks.len()).find(|&i| words.contains(&bare(toks, i))).unwrap_or(toks.len());
    let headed = matches!(t, Target::Piece(_)) && matches!(kind, "event" | "talk") || matches!(t, Target::Node(..));
    if !headed {
        return (start, toks.len());
    }
    match field {
        "do" => (start, toks.len()),
        "if" => (start, find(&["do"])),
        _ => (start, find(&["if", "do"])),
    }
}

/// Whether a field's words run to the end of its line (a path's points, plants' spots, the actions).
fn to_end(field: &str, kind: &str) -> bool {
    field == "points" || field == "do" || (field == "spots" && kind == "plants")
}

/// The words a field at `i` has after its keyword: found by reading the line without them, the reading that
/// changes the piece least; for a field the line can't be without, its numbers. None when neither says.
fn run_len(t: &Target, toks: &[Word], i: usize, field: &str) -> Option<usize> {
    if to_end(field, bare(toks, 0)) {
        return Some(toks.len() - i - 1);
    }
    let base = parse_target(t, &join(toks)).ok().map(|g| tokens_of(&g)).unwrap_or_default();
    let mut best: Option<((usize, usize), usize)> = None;
    for k in 0..toks.len() - i {
        let cand: Vec<Word> = toks[..i].iter().chain(&toks[i + 1 + k..]).cloned().collect();
        if let Ok(g) = parse_target(t, &join(&cand)) {
            let d = distance(&tokens_of(&g), &base);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, k));
            }
        }
    }
    if let Some((_, k)) = best {
        return Some(k);
    }
    let n = toks[i + 1..].iter().take_while(|w| is_number(w)).count();
    (n > 0).then_some(n)
}

/// The words a value is written with (after its keyword), in the order to try them: text as the file's words, then
/// quoted; a field written once for each value with its keyword before each.
fn runs(field: Option<&str>, v: &Value) -> Vec<Vec<Word>> {
    let kw = |r: Vec<Word>| field.map(|f| Word::Bare(f.to_string())).into_iter().chain(r).collect::<Vec<_>>();
    let as_words = |s: &str| le::words(s).unwrap_or_else(|_| vec![Word::Quoted(s.to_string())]);
    match v {
        Value::Words(s) => vec![kw(as_words(s))],
        Value::Text(s) => {
            let mut out = vec![kw(as_words(s))];
            let q = kw(vec![Word::Quoted(s.clone())]);
            if !out.contains(&q) {
                out.push(q);
            }
            out
        }
        Value::Flag(true) => vec![kw(Vec::new())],
        Value::Flag(false) | Value::Remove => Vec::new(),
        Value::Each(vs) => {
            let mut plain = Vec::new();
            let mut quoted = Vec::new();
            for x in vs {
                let r = runs(field, x);
                plain.extend(r.first().cloned().unwrap_or_default());
                quoted.extend(r.last().cloned().unwrap_or_default());
            }
            if plain == quoted { vec![plain] } else { vec![plain, quoted] }
        }
    }
}

/// The value's words for a message.
fn value_text(v: &Value) -> String {
    match v {
        Value::Words(s) | Value::Text(s) => s.clone(),
        Value::Flag(b) => b.to_string(),
        Value::Each(vs) => vs.iter().map(value_text).collect::<Vec<_>>().join(", "),
        Value::Remove => "nothing".into(),
    }
}

/// What a reading changes put in the level: a piece (keeping a talk's nodes and a quest's steps), a step or a node.
fn put(e: &mut Edits, t: &Target, g: Got) {
    match (t, g) {
        (Target::Piece(id), Got::Piece(mut p)) => {
            match (e.pieces.get(id), &mut p) {
                (Some(Piece::Talk(old)), Piece::Talk(new)) => new.nodes = old.nodes.clone(),
                (Some(Piece::Quest(old)), Piece::Quest(new)) => new.steps = old.steps.clone(),
                _ => {}
            }
            e.pieces.insert(*id, p);
        }
        (Target::Step(q, n), Got::Step(s)) => {
            if let Some(Piece::Quest(x)) = e.pieces.get_mut(q) {
                x.steps.insert(*n, s);
            }
        }
        (Target::Node(k, n), Got::Node(s)) => {
            if let Some(Piece::Talk(x)) = e.pieces.get_mut(k) {
                x.nodes.insert(*n, s);
            }
        }
        _ => {}
    }
}

/// What a target is, for a message.
fn what(t: &Target) -> String {
    match t {
        Target::World => "the world".into(),
        Target::Piece(id) => format!("piece {id}"),
        Target::Step(q, n) => format!("step {n} of quest {q}"),
        Target::Node(k, n) => format!("node {n} of talk {k}"),
    }
}

/// A target that isn't there, said with what to use instead.
fn missing(e: &Edits, t: &Target) -> Failed {
    let ids = |want: fn(&Piece) -> bool| e.pieces.iter().filter(|(_, p)| want(p)).map(|(id, _)| id.to_string()).collect::<Vec<_>>().join(", ");
    match *t {
        Target::Piece(id) => fail(format!("there is no piece {id}"), format!("use an id the world has (the next free id is {})", e.next_id())),
        Target::Step(q, n) => match e.pieces.get(&q) {
            Some(Piece::Quest(x)) => fail(format!("quest {q} has no step {n}"), format!("its steps are {:?} (add_step adds one)", x.steps.keys().collect::<Vec<_>>())),
            _ => fail(format!("there is no quest {q}"), format!("the world's quests are: {}", ids(|p| matches!(p, Piece::Quest(_))))),
        },
        Target::Node(k, n) => match e.pieces.get(&k) {
            Some(Piece::Talk(x)) => fail(format!("talk {k} has no node {n}"), format!("its nodes are {:?} (add_node adds one)", x.nodes.keys().collect::<Vec<_>>())),
            _ => fail(format!("there is no talk {k}"), format!("the world's talks are: {}", ids(|p| matches!(p, Piece::Talk(_))))),
        },
        Target::World => fail("there is no such setting", format!("the world's settings are {}", WORLD_FIELDS.join(", "))),
    }
}

/// The errors an operation's tries met, to say the most telling of them.
#[derive(Default)]
struct Errs(Vec<(String, String)>);

impl Errs {
    fn add(&mut self, m: impl Into<String>) {
        self.0.push((String::new(), m.into()));
    }

    /// An error of the line tried.
    fn add_at(&mut self, line: String, m: String) {
        self.0.push((line, m));
    }

    /// One of the parser's own rules (it names no word of the line, and isn't "expected ...") before a word out of
    /// place: the place the words would go said why they can't; else the first.
    fn best(&self) -> String {
        let telling = |m: &str| !m.contains('"') && !m.starts_with("expected");
        self.0.iter().find(|(_, m)| telling(m)).or(self.0.first()).map(|(l, m)| if l.is_empty() { m.clone() } else { format!("{l}: {m}") }).unwrap_or_default()
    }
}

/// The best place in `[from, to]` for a field's words: the reading that changes the piece least.
fn insert_best(t: &Target, toks: &[Word], run: &[Word], from: usize, to: usize) -> Result<(Vec<Word>, Got), String> {
    let base = parse_target(t, &join(toks)).ok().map(|g| tokens_of(&g)).unwrap_or_default();
    let mut best: Option<((usize, usize), Vec<Word>, Got)> = None;
    let mut first_err = Errs::default();
    for p in from..=to.min(toks.len()) {
        let cand: Vec<Word> = toks[..p].iter().chain(run).chain(&toks[p..]).cloned().collect();
        match parse_target(t, &join(&cand)) {
            Ok(g) => {
                let d = distance(&tokens_of(&g), &base);
                if best.as_ref().is_none_or(|(bd, _, _)| d < *bd) {
                    best = Some((d, cand, g));
                }
            }
            Err(e) => {
                first_err.add(e);
            }
        }
    }
    best.map(|(_, c, g)| (c, g)).ok_or_else(|| first_err.best())
}

/// The fix for a field that won't go in.
fn field_fix(t: &Target, field: &str, line: &str) -> String {
    let kind = line.split_whitespace().next().unwrap_or("");
    format!(
        "the line is now: {line}. Check the keyword {field} and its words against the guide's `{kind}` line (--level-help); a field the line has no place for isn't one of its kind's{}",
        if matches!(t, Target::Piece(_)) { " (or delete the piece and add it again with its whole line)" } else { "" }
    )
}

/// `Op::Set` on a piece's, a step's or a node's line.
fn set_field(e: &mut Edits, t: &Target, field: &str, value: &Value) -> Result<Done, Failed> {
    let line = own_line(e, t).ok_or_else(|| missing(e, t))?;
    let toks = le::words(&line).map_err(|m| fail(m, "the line as written can't be split into words"))?;
    let kind = bare(&toks, 0).to_string();
    let done = |warnings: Vec<String>| {
        let (id, sub) = match *t {
            Target::Piece(id) => (Some(id), None),
            Target::Step(q, n) | Target::Node(q, n) => (Some(q), Some(n)),
            Target::World => (None, None),
        };
        Done { id, sub, warnings, ..Done::default() }
    };
    // The line's own words (a solid's shape, a chest's world and group, an event's trigger, a quest's name, a step's or
    // a node's words): changed in place, never taken away.
    let positional = match (t, field) {
        (Target::Step(..), "text") => Some(3),
        (Target::Node(..), "speaker") => Some(3),
        (Target::Node(..), "text") => Some(4),
        (Target::Piece(_), "trigger") if kind == "event" => Some(2),
        (Target::Piece(_), f) if f == kind && kind != "add" => Some(2),
        _ => None,
    };
    if let Some(pos) = positional {
        if matches!(value, Value::Remove | Value::Flag(_) | Value::Each(_)) {
            return Err(fail(format!("{field} is the {} line's own words: it can't be taken away or turned on and off", kind), format!("give its new words as the value (the line is: {line})")));
        }
        let mut first_err = Errs::default();
        for run in runs(None, value) {
            for k in 1..=toks.len().saturating_sub(pos) {
                let cand: Vec<Word> = toks[..pos].iter().chain(&run).chain(&toks[pos + k..]).cloned().collect();
                match parse_target(t, &join(&cand)) {
                    Ok(g) => {
                        put(e, t, g);
                        return Ok(done(Vec::new()));
                    }
                    Err(m) => {
                        first_err.add(m);
                    }
                }
            }
        }
        return Err(fail(format!("{field} {} doesn't read: {}", value_text(value), first_err.best()), field_fix(t, field, &line)));
    }
    let start = keyword_start(t, &toks);
    let (from, to) = region(t, &toks, field, start);
    let mut occ: Vec<usize> = (from..to).filter(|&i| bare(&toks, i) == field).collect();
    if field == "if" {
        occ.truncate(1);
    }
    match value {
        Value::Remove | Value::Flag(false) => {
            if occ.is_empty() {
                return Ok(done(vec![format!("{} has no {field}; nothing changed", what(t))]));
            }
            let mut tk = toks.clone();
            for &i in occ.iter().rev() {
                let k = run_len(t, &tk, i, field).ok_or_else(|| fail(format!("{field} can't be taken away from this line: it needs it"), format!("set {field} to another value instead (the line is: {line})")))?;
                tk.drain(i..=i + k);
            }
            let g = parse_target(t, &join(&tk)).map_err(|m| fail(format!("without {field} the line doesn't read: {m}"), format!("set {field} to another value instead (the line is: {line})")))?;
            put(e, t, g);
            Ok(done(Vec::new()))
        }
        Value::Flag(true) if !occ.is_empty() => Ok(done(vec![format!("{} has {field} already; nothing changed", what(t))])),
        _ => {
            let mut first_err = Errs::default();
            for run in runs(Some(field), value) {
                let mut tk = toks.clone();
                // The other times the keyword is written go (a repeated keyword is written again whole).
                let mut gone = true;
                for &i in occ.iter().skip(1).rev() {
                    match run_len(t, &tk, i, field) {
                        Some(k) => {
                            tk.drain(i..=i + k);
                        }
                        None => gone = false,
                    }
                }
                if !gone {
                    first_err.add(format!("{field} is written more than once and can't be taken apart"));
                    continue;
                }
                let got = match occ.first() {
                    Some(&i) => {
                        let mut found = None;
                        if let Some(k) = run_len(t, &tk, i, field) {
                            let cand: Vec<Word> = tk[..i].iter().chain(&run).chain(&tk[i + 1 + k..]).cloned().collect();
                            match parse_target(t, &join(&cand)) {
                                Ok(g) => found = Some(g),
                                Err(m) => {
                                    first_err.add(m);
                                }
                            }
                        } else {
                            // A field the line can't be without, of words: the fewest of the old words replaced.
                            for k in 0..tk.len() - i {
                                let cand: Vec<Word> = tk[..i].iter().chain(&run).chain(&tk[i + 1 + k..]).cloned().collect();
                                match parse_target(t, &join(&cand)) {
                                    Ok(g) => {
                                        found = Some(g);
                                        break;
                                    }
                                    Err(m) => {
                                        first_err.add(m);
                                    }
                                }
                            }
                        }
                        found
                    }
                    None => match insert_best(t, &tk, &run, from, to) {
                        Ok((_, g)) => Some(g),
                        Err(m) => {
                            first_err.add(m);
                            None
                        }
                    },
                };
                if let Some(g) = got {
                    put(e, t, g);
                    return Ok(done(Vec::new()));
                }
            }
            Err(fail(
                format!("{} {} has no place in {}'s line, or its words don't read ({})", field, value_text(value), what(t), first_err.best()),
                field_fix(t, field, &line),
            ))
        }
    }
}

/// `Op::Set` on the world's settings.
fn set_world(e: &mut Edits, field: &str, value: &Value) -> Result<Done, Failed> {
    if !WORLD_FIELDS.contains(&field) {
        return Err(fail(format!("\"{field}\" isn't one of the world's settings"), format!("the world's settings are {}; a piece's field needs the piece's id", WORLD_FIELDS.join(", "))));
    }
    let done = Done::default();
    match value {
        Value::Remove | Value::Flag(false) => {
            let level = e.level.get_or_insert_with(Default::default);
            match field {
                "sun" => level.sun = None,
                "ambient" => level.ambient = None,
                "music" => level.music = None,
                "light" => level.light = None,
                "haze" => level.haze = None,
                "base" => {
                    // Part 102: with the land go its script and what of it was switched off.
                    level.base = None;
                    level.keep_script = false;
                    level.script_off = Default::default();
                }
                // Part 104: not an interior; no world joined at any edge.
                "interior" => level.interior = false,
                "join" => level.joins.clear(),
                "start" => e.start = None,
                "terrain" => e.terrain = None,
                _ => return Err(fail(format!("a world always has a {field}"), format!("set {field} to another value instead"))),
            }
            Ok(done)
        }
        // Part 104: `interior` stands alone.
        Value::Flag(true) if field == "interior" => {
            e.level.get_or_insert_with(Default::default).interior = true;
            Ok(done)
        }
        Value::Flag(true) | Value::Each(_) => Err(fail(format!("{field} takes words, not {}", value_text(value)), "give its words as the value, as the file writes them after the keyword")),
        // The sculpted ground's spacing (part 32), kept with its heights and layers when it has one already (part 83).
        _ if field == "terrain" && e.terrain.is_some() => {
            let cell = value_text(value).trim().parse::<f32>().ok().filter(|c| crate::terrain::CELLS.contains(c)).ok_or_else(|| fail(format!("terrain {}: a terrain's points are 1, 2, 4 or 8 units apart", value_text(value)), "give the spacing of its points: 1, 2, 4 or 8"))?;
            if let Some(t) = e.terrain.as_mut().filter(|t| t.cell != cell) {
                *t = t.respaced(cell);
            }
            Ok(done)
        }
        _ => {
            let mut first_err = Errs::default();
            for run in runs(Some(field), value) {
                // `start X Y Z`: a place, so `at` before three numbers.
                let run = if field == "start" && run.len() == 4 && run[1..].iter().all(is_number) { [&run[..1], &[Word::Bare("at".into())], &run[1..]].concat() } else { run };
                let mut x = e.clone();
                match le::read_line(&mut x, &join(&run)) {
                    Ok(()) => {
                        *e = x;
                        return Ok(done);
                    }
                    Err(m) => {
                        first_err.add(m);
                    }
                }
            }
            Err(fail(format!("{field} {}: {}", value_text(value), first_err.best()), format!("write the value as the file's `{field}` line has it after the keyword (--level-help)")))
        }
    }
}

/// Three numbers of a place's field.
fn three(field: &str, v: &Value) -> Result<[f32; 3], Failed> {
    let s = match v {
        Value::Words(s) | Value::Text(s) => s.clone(),
        _ => String::new(),
    };
    let n: Vec<f32> = s.split_whitespace().filter_map(|w| w.parse().ok()).collect();
    if n.len() != 3 || s.split_whitespace().count() != 3 || n.iter().any(|v| !v.is_finite()) {
        return Err(fail(format!("{field} takes three numbers, not {}", value_text(v)), format!("give {field} as [x, y, z]")));
    }
    if field == "size" && n.iter().any(|v| *v <= 0.0) {
        return Err(fail("a size must be above 0", "give each of the three sizes more than 0"));
    }
    Ok([n[0], n[1], n[2]])
}

/// A piece read back from the line it writes (so that what a place or a field can't hold is as the file will have it).
fn settle(e: &mut Edits, id: u32) {
    let t = Target::Piece(id);
    if let Some(g) = own_line(e, &t).and_then(|l| parse_target(&t, &l).ok()) {
        put(e, &t, g);
    }
}

/// The next free id, or `id` when it is free.
fn free_id(e: &Edits, id: Option<u32>) -> Result<u32, Failed> {
    match id {
        Some(0) => Err(fail("ids start at 1", format!("leave the id out for the next free one ({})", e.next_id()))),
        Some(id) if e.pieces.contains_key(&id) || e.groups.contains_key(&id) => {
            Err(fail(format!("id {id} is taken (by {})", e.pieces.get(&id).map_or("a group", le::piece_word)), format!("leave the id out for the next free one ({})", e.next_id())))
        }
        Some(id) => Ok(id),
        None => Ok(e.next_id()),
    }
}

/// `Op::AddLine`.
fn add_lines(e: &mut Edits, text: &str, want: Option<u32>) -> Result<Done, Failed> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let Some(first) = lines.first() else { return Err(fail("there is no line to add", "give the piece's line as the file writes it")) };
    let mut toks = le::words(first).map_err(|m| fail(m, "write the line as the file does (quotes closed)"))?;
    let kind = bare(&toks, 0).to_string();
    if !le::PIECE_WORDS.contains(&kind.as_str()) {
        return Err(fail(format!("\"{kind}\" doesn't start a piece's line"), format!("a piece's line starts with one of: {}", le::PIECE_WORDS.join(", "))));
    }
    // Its id: the line's, or the one asked for (or the next free one) where the line leaves it out or writes `_`.
    let given = bare(&toks, 1).parse::<u32>().ok();
    let id = match (given, want) {
        (Some(a), Some(b)) if a != b => return Err(fail(format!("the line gives id {a} and the operation id {b}"), "give the id once")),
        (Some(a), _) => free_id(e, Some(a))?,
        (None, w) => {
            let id = free_id(e, w)?;
            if bare(&toks, 1) == "_" {
                toks[1] = Word::Bare(id.to_string());
            } else {
                toks.insert(1, Word::Bare(id.to_string()));
            }
            id
        }
    };
    let mut x = e.clone();
    let line = join(&toks);
    le::read_line(&mut x, &line).map_err(|m| fail(format!("{line}: {m}"), format!("write the line as the guide's `{kind}` line (--level-help)")))?;
    for l in &lines[1..] {
        let mut w = le::words(l).map_err(|m| fail(m, "write the line as the file does (quotes closed)"))?;
        if bare(&w, 1) == "_" {
            w[1] = Word::Bare(id.to_string());
        }
        let k = bare(&w, 0).to_string();
        if !matches!(k.as_str(), "node" | "step" | "name" | "editor" | "animname") || bare(&w, 1).parse::<u32>().ok() != Some(id) {
            return Err(fail(format!("\"{l}\" isn't one of piece {id}'s lines"), format!("the lines after a piece's are its node, step, name, editor and animname lines, each with its id ({id}, or _)")));
        }
        let l = join(&w);
        le::read_line(&mut x, &l).map_err(|m| fail(format!("{l}: {m}"), format!("write the line as the guide's `{k}` line (--level-help)")))?;
    }
    *e = x;
    Ok(Done { id: Some(id), ..Done::default() })
}

/// `Op::Add`: the line put together from the kind's words and the fields, each where the parser takes it.
fn add_fields(e: &mut Edits, kind: &str, want: Option<u32>, what: Option<&Value>, fields: &[(String, Value)], name: Option<&str>) -> Result<Done, Failed> {
    let id = free_id(e, want)?;
    let mut kw = kind.split_whitespace();
    let k0 = kw.next().unwrap_or("").to_string();
    let rest = kw.collect::<Vec<_>>().join(" ");
    if k0 == "add" {
        return Err(fail("the kind of an added thing is model, character, item or scenery", "give \"kind\": \"character\" (and its numbers in \"character\" or \"what\")"));
    }
    if !THINGS.contains(&k0.as_str()) && !le::PIECE_WORDS.contains(&k0.as_str()) {
        return Err(fail(format!("\"{k0}\" isn't a kind of piece"), format!("the kinds are {} and {}", THINGS.join(", "), le::PIECE_WORDS.iter().filter(|w| **w != "add").copied().collect::<Vec<_>>().join(", "))));
    }
    let head: Vec<Word> = if THINGS.contains(&k0.as_str()) {
        vec![Word::Bare("add".into()), Word::Bare(id.to_string()), Word::Bare(k0.clone())]
    } else {
        vec![Word::Bare(k0.clone()), Word::Bare(id.to_string())]
    };
    let leads: Vec<Vec<Word>> = {
        let r: Vec<Word> = if rest.is_empty() { Vec::new() } else { le::words(&rest).map_err(|m| fail(m, "write the kind's words as the file does"))? };
        match what {
            Some(v) => runs(None, v).into_iter().map(|w| r.iter().cloned().chain(w).collect()).collect(),
            None => vec![r],
        }
    };
    let mut place: [Option<[f32; 3]>; 3] = [None; 3];
    let mut others: Vec<(&str, &Value)> = Vec::new();
    for (f, v) in fields {
        match f.as_str() {
            "at" => place[0] = Some(three(f, v)?),
            "turn" => place[1] = Some(three(f, v)?),
            "size" => place[2] = Some(three(f, v)?),
            _ if matches!(v, Value::Flag(false) | Value::Remove) => {}
            _ => others.push((f.as_str(), v)),
        }
    }
    let t = Target::Piece(id);
    let mut first_err = Errs::default();
    // Each field's words: as written, then (where that won't read) quoted.
    for quoted in [false, true] {
        let pick = |f: &str, v: &Value| -> Vec<Word> {
            let r = runs(Some(f), v);
            if quoted { r.last().cloned().unwrap_or_default() } else { r.first().cloned().unwrap_or_default() }
        };
        let field_runs: Vec<Vec<Word>> = others.iter().map(|(f, v)| pick(f, v)).collect();
        for lead in &leads {
            let base: Vec<Word> = head.iter().chain(lead).cloned().collect();
            // As given, then one field at a time where it reads best, then (a few fields) each order.
            let mut tries: Vec<Vec<Word>> = vec![base.iter().cloned().chain(field_runs.iter().flatten().cloned()).collect()];
            if parse_target(&t, &join(&base)).is_ok() {
                let mut line = base.clone();
                let mut left: Vec<&Vec<Word>> = field_runs.iter().collect();
                while !left.is_empty() {
                    let before = left.len();
                    left.retain(|run| match insert_best(&t, &line, run, base.len(), line.len()) {
                        Ok((l, _)) => {
                            line = l;
                            false
                        }
                        Err(_) => true,
                    });
                    if left.len() == before {
                        break;
                    }
                }
                if left.is_empty() {
                    tries.push(line);
                }
            }
            if field_runs.len() <= 6 {
                let mut order: Vec<usize> = (0..field_runs.len()).collect();
                while next_order(&mut order) {
                    tries.push(base.iter().cloned().chain(order.iter().flat_map(|&k| field_runs[k].clone())).collect());
                }
            }
            for line in tries {
                match parse_target(&t, &join(&line)) {
                    Ok(Got::Piece(mut p)) => {
                        let pl = p.place_mut();
                        for (k, v) in place.iter().enumerate() {
                            if let Some(v) = v {
                                match k {
                                    0 => pl.at = *v,
                                    1 => pl.turn = *v,
                                    _ => pl.size = *v,
                                }
                            }
                        }
                        e.pieces.insert(id, p);
                        settle(e, id);
                        if let Some(n) = name.filter(|n| !n.trim().is_empty()) {
                            e.names.insert(id, n.to_string());
                        }
                        return Ok(Done { id: Some(id), ..Done::default() });
                    }
                    Ok(_) => {}
                    Err(m) => {
                        first_err.add_at(join(&line), m);
                    }
                }
            }
        }
    }
    Err(fail(
        format!("the {k0} with these fields doesn't read: {}", first_err.best()),
        format!("check the kind's words and each field against the guide's `{}` line (--level-help), or give the whole line (\"line\")", if THINGS.contains(&k0.as_str()) { "add ID ".to_string() + &k0 } else { k0.clone() }),
    ))
}

/// The next order of a list of indices (lexicographic); false after the last.
fn next_order(v: &mut [usize]) -> bool {
    let Some(i) = (1..v.len()).rev().find(|&i| v[i - 1] < v[i]) else { return false };
    let j = (i..v.len()).rev().find(|&j| v[j] > v[i - 1]).unwrap_or(i);
    v.swap(i - 1, j);
    v[i..].reverse();
    true
}

/// The pieces that name piece `id` (its id in their fields, tests or actions, or a `go` to it as this world's point).
pub fn named_by(e: &Edits, id: u32, pack: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for (&other, p) in &e.pieces {
        if other == id {
            continue;
        }
        let mut q = p.clone();
        let mut hit = false;
        refs(&mut q, &mut |r| match r {
            Ref::Id(x) => hit |= *x == id,
            Ref::Go(w, x) => hit |= *w == pack && *x == id,
            Ref::Warp(_) => {}
        });
        if hit {
            out.push(other);
        }
    }
    out
}

/// Actions read from their words (`;` between them).
fn read_actions(text: &str) -> Result<Vec<Action>, String> {
    let mut e = Edits::default();
    le::read_line(&mut e, &format!("event 1 enter do {text}"))?;
    match e.pieces.remove(&1) {
        Some(Piece::Event(x)) if !x.actions.is_empty() => Ok(x.actions),
        _ => Err("there are no actions".into()),
    }
}

/// One operation applied to `e` (world `pack`). Nothing is checked here beyond reading: `run` checks the level after it.
/// A placement (`Op::Place`) is refused here: it needs the world's ground (`apply_with`).
pub fn apply(e: &mut Edits, op: &Op, pack: u32) -> Result<Done, Failed> {
    apply_with(e, op, pack, None)
}

/// `apply`, with the world's ground for a placement.
pub fn apply_with(e: &mut Edits, op: &Op, pack: u32, ground: Option<&mut dyn Ground>) -> Result<Done, Failed> {
    let Op::Place { op: inner, how } = op else { return apply_plain(e, op, pack) };
    let Some(g) = ground else {
        return Err(fail(
            "placing by relation needs the world's ground (its floors, walls and solids), and none is loaded here",
            "use world_change, world_place, --level-op, --level-place or a script's op (they load the world); or give coordinates (\"to\" / \"at\") instead of \"place\"",
        ));
    };
    let mut done = match &**inner {
        Op::Add { .. } | Op::AddLine { .. } => {
            let mut done = apply_plain(e, inner, pack)?;
            let id = done.id.ok_or_else(|| fail("the add made no piece to place", "add one piece with each placed add"))?;
            done.placed = lp::place(e, id, how, true, g)?;
            done
        }
        Op::Move { id, to, by } => {
            if to.is_some() || by.is_some() {
                return Err(fail("a move is placed by \"place\" or by \"to\" / \"by\", not both", "leave out \"to\" and \"by\" (or \"place\")"));
            }
            if !e.pieces.contains_key(id) {
                return Err(missing_piece(*id, "move"));
            }
            Done { id: Some(*id), placed: lp::place(e, *id, how, false, g)?, ..Done::default() }
        }
        Op::Turn { id, to, by } => {
            if to.iter().any(Option::is_some) || by.iter().any(|v| *v != 0.0) {
                return Err(fail("a turn is placed by \"place\" (its facing) or by numbers, not both", "leave out the turn's numbers (or \"place\")"));
            }
            if !e.pieces.contains_key(id) {
                return Err(missing_piece(*id, "turn"));
            }
            Done { id: Some(*id), placed: vec![lp::face(e, *id, how, g)?], ..Done::default() }
        }
        Op::Place { .. } => return Err(fail("a placement can't hold another placement", "give \"place\" once, on the add, move or turn")),
        _ => return Err(fail("only an add, a move or a turn is placed by relation", "give \"place\" on an add, a move or a turn; set the other fields with set")),
    };
    // Each piece read back from its line (a place rounded as the file writes it), and its answer as the file has it.
    for p in &mut done.placed {
        settle(e, p.id);
        if let Some(x) = e.pieces.get(&p.id) {
            p.at = x.place().at;
            p.turn = x.place().turn;
        }
    }
    let said: Vec<String> = done.placed.iter().filter(|p| p.moved.is_some()).map(lp::said).collect();
    done.warnings.extend(said.into_iter().map(|s| format!("moved: {s}")));
    // Part 74's map (the caller's ground has one): a piece the hero can't get to is said.
    done.warnings.extend(done.placed.iter().filter(|p| p.reaches == Some(false)).map(lp::out_of_reach).collect::<Vec<_>>());
    for p in &done.placed {
        done.warnings.extend(p.notes.iter().cloned());
    }
    Ok(done)
}

fn apply_plain(e: &mut Edits, op: &Op, pack: u32) -> Result<Done, Failed> {
    match op {
        Op::AddLine { text, id } => add_lines(e, text, *id),
        Op::Add { kind, id, what, fields, name } => add_fields(e, kind, *id, what.as_ref(), fields, name.as_deref()),
        Op::Set { target: Target::World, field, value } => set_world(e, field, value),
        Op::Set { target: Target::Piece(id), field, value } if field == "name" => apply(
            e,
            &Op::Rename {
                id: *id,
                name: match value {
                    Value::Words(s) | Value::Text(s) => Some(s.clone()),
                    _ => None,
                },
            },
            pack,
        ),
        Op::Set { target: Target::Piece(id), field, value } if matches!(field.as_str(), "at" | "turn" | "size") => {
            let v = match value {
                Value::Remove | Value::Flag(false) => Place::default(),
                _ => {
                    let n = three(field, value)?;
                    Place { at: n, turn: n, size: n }
                }
            };
            let p = e.pieces.get_mut(id).ok_or_else(|| fail(format!("there is no piece {id}"), "use an id the world has"))?;
            let pl = p.place_mut();
            match field.as_str() {
                "at" => pl.at = v.at,
                "turn" => pl.turn = v.turn,
                _ => pl.size = v.size,
            }
            settle(e, *id);
            Ok(Done { id: Some(*id), ..Done::default() })
        }
        Op::Set { target, field, value } => set_field(e, target, field, value),
        Op::Move { id, to, by } => {
            let p = e.pieces.get_mut(id).ok_or_else(|| missing_piece(*id, "move"))?;
            if to.is_none() && by.is_none() {
                return Err(fail("a move needs to or by", "give \"to\": [x, y, z] or \"by\": [dx, dy, dz]"));
            }
            if to.iter().chain(by).flatten().any(|v| !v.is_finite()) {
                return Err(fail("a move's numbers must be numbers", "give finite numbers"));
            }
            let pl = p.place_mut();
            if let Some(to) = to {
                pl.at = *to;
            }
            if let Some(by) = by {
                for k in 0..3 {
                    pl.at[k] += by[k];
                }
            }
            settle(e, *id);
            Ok(Done { id: Some(*id), ..Done::default() })
        }
        Op::Turn { id, to, by } => {
            let p = e.pieces.get_mut(id).ok_or_else(|| missing_piece(*id, "turn"))?;
            if to.iter().flatten().chain(by).any(|v| !v.is_finite()) {
                return Err(fail("a turn's numbers must be numbers", "give finite numbers of degrees"));
            }
            let pl = p.place_mut();
            for k in 0..3 {
                if let Some(v) = to[k] {
                    pl.turn[k] = v;
                }
                pl.turn[k] += by[k];
                // Kept in -180 to 180, as the editor writes them.
                if pl.turn[k].abs() > 180.0 {
                    pl.turn[k] = (pl.turn[k] + 180.0).rem_euclid(360.0) - 180.0;
                }
            }
            settle(e, *id);
            Ok(Done { id: Some(*id), ..Done::default() })
        }
        Op::Delete { id, strict } => {
            if e.groups.contains_key(id) && !e.pieces.contains_key(id) {
                e.ungroup(*id);
                return Ok(Done { id: Some(*id), warnings: vec![format!("group {id} is gone; what was in it is in the group it was in")], ..Done::default() });
            }
            if !e.pieces.contains_key(id) {
                return Err(missing_piece(*id, "delete"));
            }
            let by = named_by(e, *id, pack);
            let said: Vec<String> = by.iter().map(|o| format!("{} {o}", e.pieces.get(o).map_or("piece", le::piece_word))).collect();
            if *strict && !by.is_empty() {
                return Err(fail(format!("piece {id} is named by {}", said.join(", ")), "change or delete those first (in an earlier operation), or leave out strict to delete it anyway"));
            }
            e.pieces.remove(id);
            e.names.remove(id);
            e.marks.remove(id);
            e.anim_names.retain(|(w, _), _| *w != Some(*id));
            let warnings = said.iter().map(|w| format!("{w} names piece {id}, which is gone: change it or delete it too")).collect();
            Ok(Done { id: Some(*id), warnings, ..Done::default() })
        }
        Op::AddEvent { id, text } => {
            let id = free_id(e, *id)?;
            add_lines(e, &format!("event {id} {text}"), Some(id)).map_err(|f| Failed { fix: format!("{} (an event is: TRIGGER [at ...] [once [ever]] [if TEST and TEST] [do ACTION; ACTION])", f.fix), ..f })
        }
        Op::AddAction { id, node, text, at } => {
            let actions = read_actions(text).map_err(|m| fail(format!("{text}: {m}"), "write the action as the guide's actions are written (--level-help, Events), several with ; between them"))?;
            let list = match (e.pieces.get_mut(id), node) {
                (Some(Piece::Event(x)), None) => &mut x.actions,
                (Some(Piece::Talk(x)), Some(n)) => match x.nodes.get_mut(n) {
                    Some(nd) => &mut nd.actions,
                    None => return Err(missing(e, &Target::Node(*id, *n))),
                },
                (Some(Piece::Talk(_)), None) => return Err(fail(format!("piece {id} is a talk: its actions are its nodes'"), "give the node (\"node\": N)")),
                (Some(p), _) => return Err(fail(format!("piece {id} is {} {}: actions go in an event (or a talk's node)", if le::piece_word(p).starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }, le::piece_word(p)), "give an event's id")),
                (None, _) => return Err(missing_piece(*id, "add an action to")),
            };
            let at = at.unwrap_or(list.len());
            if at > list.len() {
                return Err(fail(format!("there are {} actions; {at} is past their end", list.len()), "leave \"at\" out for the end, or give 0 to put it first"));
            }
            list.splice(at..at, actions);
            Ok(Done { id: Some(*id), sub: *node, index: Some(at), ..Done::default() })
        }
        Op::AddStep { id, n, text } => {
            let Some(Piece::Quest(q)) = e.pieces.get(id) else { return Err(missing(e, &Target::Step(*id, 0))) };
            let n = n.unwrap_or_else(|| q.steps.keys().next_back().map_or(1, |k| k + 1));
            if q.steps.contains_key(&n) {
                return Err(fail(format!("quest {id} has a step {n} already"), format!("set its fields with set (\"step\": {n}), or give another number")));
            }
            let t = Target::Step(*id, n);
            let g = parse_target(&t, &format!("step {id} {n} {text}")).map_err(|m| fail(format!("step {id} {n} {text}: {m}"), "a step is: \"TEXT\" [marker ID] [reward money N | reward item ID N | reward flag N]..."))?;
            put(e, &t, g);
            Ok(Done { id: Some(*id), sub: Some(n), ..Done::default() })
        }
        Op::AddNode { id, n, text } => {
            let Some(Piece::Talk(k)) = e.pieces.get(id) else { return Err(missing(e, &Target::Node(*id, 0))) };
            let n = n.unwrap_or_else(|| k.nodes.keys().next_back().map_or(1, |k| k + 1));
            if k.nodes.contains_key(&n) {
                return Err(fail(format!("talk {id} has a node {n} already"), format!("set its fields with set (\"node\": {n}), or give another number")));
            }
            let t = Target::Node(*id, n);
            let g = parse_target(&t, &format!("node {id} {n} {text}")).map_err(|m| fail(format!("node {id} {n} {text}: {m}"), "a node is: hero|none|\"NAME\" \"TEXT\" [emote E] [hero E] [then N | ask \"A\" N \"B\" N ...] [do ACTIONS]"))?;
            put(e, &t, g);
            Ok(Done { id: Some(*id), sub: Some(n), ..Done::default() })
        }
        Op::Rename { id, name } => {
            let name = name.as_deref().filter(|n| !n.trim().is_empty());
            if let Some(g) = e.groups.get_mut(id) {
                match name {
                    Some(n) => g.name = n.to_string(),
                    None => return Err(fail(format!("group {id} keeps a name"), "give it a new name")),
                }
            } else if e.pieces.contains_key(id) {
                match name {
                    Some(n) => {
                        e.names.insert(*id, n.to_string());
                    }
                    None => {
                        e.names.remove(id);
                    }
                }
            } else {
                return Err(missing_piece(*id, "rename"));
            }
            Ok(Done { id: Some(*id), ..Done::default() })
        }
        Op::Place { .. } => apply_with(e, op, pack, None),
    }
}

fn missing_piece(id: u32, doing: &str) -> Failed {
    fail(format!("there is no piece {id} to {doing}"), "use an id the world has (its file's lines start with their kind and id)")
}

/// Whose a line of a level file is: a piece's (its own line, its nodes and steps, its name, editor and animname
/// lines), the world's settings, the editor's groups, or something else (the header, comments, the disc's objects).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owner {
    Piece(u32),
    World,
    Group,
    Other,
}

fn owner(line: &str) -> Owner {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') || t == HEADER {
        return Owner::Other;
    }
    let mut w = t.split_whitespace();
    let k = w.next().unwrap_or("");
    let id = w.next().and_then(|s| s.parse::<u32>().ok());
    match (k, id) {
        (k, Some(id)) if le::PIECE_WORDS.contains(&k) => Owner::Piece(id),
        ("name" | "editor" | "node" | "step" | "animname", Some(id)) => Owner::Piece(id),
        ("name" | "ground" | "sky" | "sun" | "ambient" | "music" | "light" | "haze" | "base" | "terrain" | "layer" | "start" | "interior" | "join", _) => Owner::World,
        ("group", _) => Owner::Group,
        _ => Owner::Other,
    }
}

/// The text of a level changed from `old` (what `text` reads as) to `new`: the lines of the pieces, settings and groups
/// that changed written again where they were (a new piece's at the end), every other line kept as it is. When the
/// result wouldn't read back as `new` (or the disc's objects changed), the whole file written again.
pub fn patch(text: &str, old: &Edits, new: &Edits) -> String {
    let hero_anims = |e: &Edits| e.anim_names.iter().filter(|((w, _), _)| w.is_none()).map(|(k, v)| (k.clone(), *v)).collect::<Vec<_>>();
    if old.objects != new.objects || old.scenery != new.scenery || hero_anims(old) != hero_anims(new) {
        return new.write();
    }
    let anims = |e: &Edits, id: u32| e.anim_names.iter().filter(|((w, _), _)| *w == Some(id)).map(|(k, v)| (k.clone(), *v)).collect::<Vec<_>>();
    let changed = |id: u32| old.pieces.get(&id) != new.pieces.get(&id) || old.names.get(&id) != new.names.get(&id) || old.marks.get(&id) != new.marks.get(&id) || anims(old, id) != anims(new, id);
    let world = old.level != new.level || old.start != new.start || old.terrain != new.terrain;
    let groups = old.groups != new.groups;
    let push = |out: &mut Vec<String>, b: String| {
        if !b.is_empty() {
            out.push(b);
        }
    };
    let mut out: Vec<String> = Vec::new();
    let mut seen: BTreeSet<u32> = BTreeSet::new();
    let (mut world_done, mut groups_done) = (!world, !groups);
    let mut header_at = None;
    for line in text.lines() {
        match owner(line) {
            Owner::Piece(id) if changed(id) => {
                if seen.insert(id) && new.pieces.contains_key(&id) {
                    push(&mut out, piece_block(new, id));
                }
            }
            Owner::World if world => {
                if !world_done {
                    world_done = true;
                    push(&mut out, world_block(new));
                }
            }
            Owner::Group if groups => {
                if !groups_done {
                    groups_done = true;
                    push(&mut out, groups_block(new));
                }
            }
            _ => {
                if header_at.is_none() && line.trim() == HEADER {
                    header_at = Some(out.len());
                }
                out.push(line.to_string());
            }
        }
    }
    let at = header_at.map_or(0, |h| h + 1);
    if !groups_done {
        let b = groups_block(new);
        if !b.is_empty() {
            out.insert(at, b);
        }
    }
    if !world_done {
        let b = world_block(new);
        if !b.is_empty() {
            out.insert(at, b);
        }
    }
    for id in new.pieces.keys().copied().filter(|id| changed(*id) && !seen.contains(id)) {
        push(&mut out, piece_block(new, id));
    }
    let mut s = out.join("\n");
    s.push('\n');
    if Edits::parse(&s).0 == *new { s } else { new.write() }
}

/// A problem's words to compare before and after (the line numbers it gives left out).
fn problem_key(p: &Problem) -> (bool, String) {
    let mut out = String::new();
    let mut rest = p.message.as_str();
    while let Some(i) = rest.find("line ") {
        out.push_str(&rest[..i + 5]);
        rest = &rest[i + 5..];
        let d = rest.chars().take_while(char::is_ascii_digit).count();
        if d > 0 {
            out.push('#');
            rest = &rest[d..];
        }
    }
    out.push_str(rest);
    (p.error, out)
}

/// The problems of `after` that `before` didn't have.
pub fn fresh(before: &[Problem], after: &[Problem]) -> Vec<Problem> {
    let mut count: BTreeMap<(bool, String), usize> = BTreeMap::new();
    for p in before {
        *count.entry(problem_key(p)).or_default() += 1;
    }
    after
        .iter()
        .filter(|p| {
            let c = count.entry(problem_key(p)).or_default();
            if *c > 0 {
                *c -= 1;
                false
            } else {
                true
            }
        })
        .cloned()
        .collect()
}

/// What a batch came to.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// One for each operation tried, in order (they stop at the first that fails).
    pub answers: Vec<Result<Done, Failed>>,
    /// Whether every operation went in.
    pub ok: bool,
    /// The level's text after the batch (the text given, byte for byte, when an operation failed).
    pub text: String,
    /// The checker's problems in `text`.
    pub problems: Vec<Problem>,
}

/// A batch of operations on a level's text (world `pack`, one of the user's when `user_world`), all or none. After
/// each, its text is read back and checked (`level_edit::check` and `more`, the caller's checks of the disc's things):
/// an error the level didn't have before refuses it (a deletion's only warns, naming what pointed at it), and the
/// warnings it didn't have come with its answer.
pub fn run(text: &str, pack: u32, user_world: bool, ops: &[Op], more: &dyn Fn(&str, &Edits) -> Vec<Problem>) -> Outcome {
    run_with(text, pack, user_world, ops, more, None)
}

/// `run`, with the world's ground for the operations placed by relation (`Op::Place`): the ground, walls and solids are
/// the world's as the file was when the batch began; the pieces the batch adds or moves before a placement are kept
/// clear of by their sizes.
pub fn run_with(text: &str, pack: u32, user_world: bool, ops: &[Op], more: &dyn Fn(&str, &Edits) -> Vec<Problem>, mut ground: Option<&mut dyn Ground>) -> Outcome {
    let checked = |t: &str| {
        let (e, mut p) = le::check(t, pack, user_world);
        p.extend(more(t, &e));
        (e, p)
    };
    let mut cur = if text.trim().is_empty() { format!("{HEADER}\n") } else { text.to_string() };
    let (mut edits, mut problems) = checked(&cur);
    let first_problems = problems.clone();
    let mut answers = Vec::new();
    let refuse = |answers: Vec<Result<Done, Failed>>| Outcome { answers, ok: false, text: text.to_string(), problems: first_problems.clone() };
    for op in ops {
        let before = edits.clone();
        let mut done = match apply_with(&mut edits, op, pack, ground.as_mut().map(|g| &mut **g as &mut dyn Ground)) {
            Ok(d) => d,
            Err(f) => {
                answers.push(Err(f));
                return refuse(answers);
            }
        };
        let next = patch(&cur, &before, &edits);
        let (parsed, now) = checked(&next);
        let new = fresh(&problems, &now);
        let lines = match (&done.id, op) {
            (_, Op::Set { target: Target::World, .. }) => world_block(&parsed),
            (Some(id), Op::Delete { .. }) if !parsed.pieces.contains_key(id) => String::new(),
            (Some(_), Op::Place { .. }) if done.placed.len() > 1 => done.placed.iter().map(|p| piece_block(&parsed, p.id)).collect::<Vec<_>>().join("\n"),
            (Some(id), _) => piece_block(&parsed, *id),
            _ => String::new(),
        };
        let errors: Vec<&Problem> = new.iter().filter(|p| p.error).collect();
        if !errors.is_empty() && !matches!(op, Op::Delete { .. }) {
            let said: Vec<&str> = errors.iter().map(|p| p.message.as_str()).collect();
            let fix = if lines.is_empty() {
                "change the operation as the message says, or do what it names first in an earlier operation of the batch".to_string()
            } else {
                format!("change the operation as the message says, or do what it names first in an earlier operation of the batch (its lines would be: {lines})")
            };
            answers.push(Err(fail(said.join("; "), fix)));
            return refuse(answers);
        }
        done.warnings.extend(new.iter().map(|p| if p.error { format!("error: {}", p.message) } else { p.message.clone() }));
        done.line = lines;
        answers.push(Ok(done));
        edits = parsed;
        cur = next;
        problems = now;
    }
    Outcome { answers, ok: true, text: if ops.is_empty() { text.to_string() } else { cur }, problems }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_edit::{Collide, Thing};

    const LEVEL: &str = "neo-rs level 1
# The meadow (a comment the operations keep).
name \"Meadow\"
start at 0 0 0
add 1 character 910 3 at 4 0 4
name 1 \"Lucy\"
add 2 item 50 at 2 0 0
path 3 dirt width 3 at 0 0 12 points 0 0 0 6 0 2 12 0 0
event 4 talk 1 once do say \"Lucy\" \"Hello.\"
point 5 at 0 0 -20 turn 180 0 0
quest 6 \"Apples\" side at 1 0 1
step 6 1 \"Find 3 apples\"
";

    fn none(_: &str, _: &Edits) -> Vec<Problem> {
        Vec::new()
    }

    fn one(text: &str, op: Op) -> Outcome {
        run(text, 91000, true, &[op], &none)
    }

    fn words(s: &str) -> Value {
        Value::Words(s.into())
    }

    fn set(id: u32, field: &str, value: Value) -> Op {
        Op::Set { target: Target::Piece(id), field: field.into(), value }
    }

    fn edits(text: &str) -> Edits {
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}\n{text}");
        e
    }

    #[test]
    fn the_level_reads_and_checks_clean() {
        let (_, problems) = le::check(LEVEL, 91000, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
    }

    #[test]
    fn add_by_line_with_and_without_an_id() {
        let o = run(LEVEL, 91000, true, &[Op::AddLine { text: "add 9 character 910 4 at 1 0 2 own".into(), id: None }, Op::AddLine { text: "solid box at 0 0 8 size 4 2 6".into(), id: None }, Op::AddLine { text: "point _ at 3 0 3".into(), id: Some(20) }], &none);
        assert!(o.ok, "{:?}", o.answers);
        let ids: Vec<Option<u32>> = o.answers.iter().map(|a| a.as_ref().unwrap().id).collect();
        assert_eq!(ids, [Some(9), Some(10), Some(20)]);
        assert!(o.text.contains("\nadd 9 character 910 4 at 1 0 2 own\nsolid 10 box at 0 0 8 size 4 2 6\npoint 20 at 3 0 3\n"), "{}", o.text);
        // The rest of the file as it was, its comment too.
        assert!(o.text.starts_with(LEVEL), "{}", o.text);
        assert_eq!(o.answers[0].as_ref().unwrap().line, "add 9 character 910 4 at 1 0 2 own");
        // A taken id is refused, with the next free one.
        let o = one(LEVEL, Op::AddLine { text: "point 5 at 1 0 1".into(), id: None });
        let f = o.answers[0].clone().unwrap_err();
        assert!(f.error.contains("id 5 is taken") && f.fix.contains("(7)"), "{f:?}");
        // A talk with its nodes, its id given once.
        let o = one(LEVEL, Op::AddLine { text: "talk _ 1 at 4 0 4\nnode _ 1 \"Lucy\" \"Hi!\" then 2\nnode _ 2 hero \"Hello.\"\nname _ \"Lucy's talk\"".into(), id: None });
        assert!(o.ok, "{:?}", o.answers);
        let e = edits(&o.text);
        assert!(matches!(&e.pieces[&7], Piece::Talk(t) if t.nodes.len() == 2) && e.names[&7] == "Lucy's talk");
    }

    #[test]
    fn add_by_kind_and_fields() {
        let fields = vec![("at".to_string(), words("1 0 2")), ("own".to_string(), Value::Flag(true)), ("stay".to_string(), words("5")), ("hide".to_string(), Value::Flag(true))];
        let o = one(LEVEL, Op::Add { kind: "character".into(), id: None, what: Some(words("910 3")), fields, name: Some("Tom".into()) });
        assert!(o.ok, "{:?}", o.answers);
        assert_eq!(o.answers[0].as_ref().unwrap().line, "add 7 character 910 3 at 1 0 2 own stay 5 hide\nname 7 \"Tom\"");
        // An item for sale: its fields in any order (stock needs its price before it).
        let fields = vec![("stock".to_string(), words("5")), ("price".to_string(), words("30")), ("at".to_string(), words("2 0 0"))];
        let o = one(LEVEL, Op::Add { kind: "item".into(), id: Some(12), what: Some(words("50")), fields, name: None });
        assert_eq!(o.answers[0].as_ref().unwrap().line, "add 12 item 50 at 2 0 0 price 30 stock 5");
        // A path, its kind's words in the kind; a door's in `what`.
        let o = one(LEVEL, Op::Add { kind: "path gravel".into(), id: None, what: None, fields: vec![("width".into(), words("2")), ("points".into(), words("0 0 0 4 0 0")), ("loop".into(), Value::Flag(true))], name: None });
        assert_eq!(o.answers[0].as_ref().unwrap().line, "path 7 gravel width 2 loop points 0 0 0 4 0 0", "{:?}", o.answers);
        let o = one(LEVEL, Op::Add { kind: "door".into(), id: None, what: Some(Value::Text("go 91001 0".into())), fields: vec![("touch".into(), Value::Flag(true)), ("size".into(), words("3 4 1"))], name: None });
        assert_eq!(o.answers[0].as_ref().unwrap().line, "door 7 go 91001 0 touch size 3 4 1", "{:?}", o.answers);
        // A mapicon's label is text: quoted when it won't read as words.
        let o = one(LEVEL, Op::Add { kind: "mapicon".into(), id: None, what: Some(Value::Each(vec![words("main"), Value::Text("The well".into())])), fields: vec![], name: None });
        assert!(o.ok, "{:?}", o.answers);
        assert_eq!(o.answers[0].as_ref().unwrap().line, "mapicon 7 main \"The well\"");
        let o = one(LEVEL, Op::Add { kind: "mapicon main".into(), id: None, what: Some(Value::Text("The well".into())), fields: vec![], name: None });
        assert_eq!(o.answers[0].as_ref().unwrap().line, "mapicon 7 main \"The well\"", "{:?}", o.answers);
        // A field the kind hasn't.
        let o = one(LEVEL, Op::Add { kind: "point".into(), id: None, what: None, fields: vec![("walks".into(), words("3"))], name: None });
        assert!(!o.ok && o.text == LEVEL, "{:?}", o.answers);
    }

    #[test]
    fn set_a_field_puts_it_where_the_line_takes_it() {
        // walks: put in after the place, before own.
        let text = LEVEL.replace("add 1 character 910 3 at 4 0 4", "add 1 character 910 3 at 4 0 4 own");
        let o = one(&text, set(1, "walks", words("3")));
        assert_eq!(o.answers[0].as_ref().unwrap().line, "add 1 character 910 3 at 4 0 4 walks 3 own\nname 1 \"Lucy\"");
        // A flag on; then taken away and off; a value changed.
        let o = run(&text, 91000, true, &[set(1, "walks", words("3")), set(1, "hide", Value::Flag(true))], &none);
        assert!(o.answers[1].as_ref().unwrap().line.starts_with("add 1 character 910 3 at 4 0 4 walks 3 own hide"), "{:?}", o.answers);
        let o = run(&o.text, 91000, true, &[set(1, "walks", Value::Remove), set(1, "hide", Value::Flag(false)), set(1, "own", Value::Flag(false))], &none);
        assert!(o.answers[2].as_ref().unwrap().line.starts_with("add 1 character 910 3 at 4 0 4\n"), "{:?}", o.answers);
        let o = run(&text, 91000, true, &[set(1, "stay", words("5")), set(1, "stay", words("8"))], &none);
        assert!(o.answers[1].as_ref().unwrap().line.starts_with("add 1 character 910 3 at 4 0 4 own stay 8\n"), "{:?}", o.answers);
        // The kind's own words: the character's record.
        let o = one(LEVEL, set(1, "character", words("910 5")));
        assert!(o.answers[0].as_ref().unwrap().line.starts_with("add 1 character 910 5 at 4 0 4"), "{:?}", o.answers);
        // An event's once, its tests and its actions.
        let o = run(LEVEL, 91000, true, &[set(4, "once", Value::Remove), set(4, "if", Value::Text("flag 300 off".into())), set(4, "do", Value::Text("text \"Hi\"; flag 300 on".into()))], &none);
        assert_eq!(o.answers[2].as_ref().unwrap().line, "event 4 talk 1 if flag 300 off do text \"Hi\"; flag 300 on", "{:?}", o.answers);
        // The trigger.
        let o = one(LEVEL, set(4, "trigger", Value::Text("enter".into())));
        assert_eq!(o.answers[0].as_ref().unwrap().line, "event 4 enter once do say \"Lucy\" \"Hello.\"", "{:?}", o.answers);
        // A word the line can't take: refused, the file untouched.
        let o = one(LEVEL, set(5, "walks", words("3")));
        assert!(!o.ok && o.text == LEVEL);
        let f = o.answers[0].clone().unwrap_err();
        assert!(f.error.contains("walks 3") && f.fix.contains("point 5"), "{f:?}");
        // A field the line's own rule refuses says that rule, not a word out of place.
        let o = run(&text, 91000, true, &[set(1, "stay", words("4")), set(1, "walks", words("3"))], &none);
        let f = o.answers[1].clone().unwrap_err();
        assert!(f.error.contains("walks or own stay"), "{f:?}");
    }

    #[test]
    fn set_a_list_beside_another_list() {
        // A find game's spots after its things: the spots' numbers aren't taken as more things.
        let text = "neo-rs level 1\nadd 1 item 50 at 1 0 1\nadd 2 item 50 at 2 0 2\npoint 3 at 0 0 0\npoint 4 at 4 0 4\nfind 5 things 1 2 spots 3 4 at 0 0 0 size 10 4 10\n";
        let e0 = edits(text);
        let mut e = e0.clone();
        let line = |e: &Edits| own_line(e, &Target::Piece(5)).unwrap();
        apply(&mut e, &set(5, "spots", words("4")), 91000).unwrap();
        assert!(line(&e).contains("things 1 2 spots 4 "), "{}", line(&e));
        let mut e = e0.clone();
        apply(&mut e, &set(5, "spots", Value::Remove), 91000).unwrap();
        assert!(line(&e).ends_with("things 1 2 size 10 4 10"), "{}", line(&e));
        let mut e = e0;
        apply(&mut e, &set(5, "things", words("2")), 91000).unwrap();
        assert!(line(&e).contains("things 2 spots 3 4 "), "{}", line(&e));
    }

    #[test]
    fn set_a_step_a_node_and_the_world() {
        let o = run(LEVEL, 91000, true, &[Op::Set { target: Target::Step(6, 1), field: "text".into(), value: Value::Text("Find 4 apples".into()) }, Op::Set { target: Target::Step(6, 1), field: "reward".into(), value: Value::Each(vec![words("money 50"), words("item 12 2")]) }], &none);
        assert!(o.ok, "{:?}", o.answers);
        assert!(o.text.contains("\nstep 6 1 \"Find 4 apples\" reward money 50 reward item 12 2\n"), "{}", o.text);
        let o = run(&o.text, 91000, true, &[Op::Set { target: Target::Step(6, 1), field: "reward".into(), value: words("flag 400") }], &none);
        assert!(o.text.contains("\nstep 6 1 \"Find 4 apples\" reward flag 400\n"), "{}", o.text);
        let o = run(LEVEL, 91000, true, &[Op::Set { target: Target::World, field: "music".into(), value: words("12") }, Op::Set { target: Target::World, field: "name".into(), value: Value::Text("Windy Meadow".into()) }, Op::Set { target: Target::World, field: "start".into(), value: words("1 0 2") }], &none);
        assert!(o.ok, "{:?}", o.answers);
        let e = edits(&o.text);
        let level = e.level.clone().unwrap();
        assert_eq!((level.music, level.name.as_str(), e.start.unwrap().at), (Some(12), "Windy Meadow", [1.0, 0.0, 2.0]));
        // The world's lines where they were: after the comment.
        assert!(o.text.starts_with("neo-rs level 1\n# The meadow (a comment the operations keep).\nname \"Windy Meadow\"\n"), "{}", o.text);
        let o = one(&o.text, Op::Set { target: Target::World, field: "music".into(), value: Value::Remove });
        assert_eq!(edits(&o.text).level.unwrap().music, None);
        // The sculpted ground's spacing (part 83's layouts set it): added, kept when the same, respaced, taken away.
        let o = one(&o.text, Op::Set { target: Target::World, field: "terrain".into(), value: words("4") });
        assert!(o.ok && o.text.contains("\nterrain 4\n"), "{:?} {}", o.answers, o.text);
        let again = one(&o.text, Op::Set { target: Target::World, field: "terrain".into(), value: words("4") });
        assert!(again.ok && again.text == o.text, "{:?}", again.answers);
        let o = one(&o.text, Op::Set { target: Target::World, field: "terrain".into(), value: words("2") });
        assert!(o.ok && o.text.contains("\nterrain 2\n") && !o.text.contains("terrain 4"), "{}", o.text);
        assert!(!one(&o.text, Op::Set { target: Target::World, field: "terrain".into(), value: words("3") }).ok);
        let o = one(&o.text, Op::Set { target: Target::World, field: "terrain".into(), value: Value::Remove });
        assert!(o.ok && !o.text.contains("terrain"), "{}", o.text);
        // A talk's node.
        let text = "neo-rs level 1\nadd 1 character 910 3\ntalk 2 1\nnode 2 1 \"Lucy\" \"Hi\" then 2\nnode 2 2 hero \"Hello\"\n";
        let o = one(text, Op::Set { target: Target::Node(2, 2), field: "text".into(), value: Value::Text("Good day".into()) });
        assert!(o.text.contains("node 2 2 hero \"Good day\"\n"), "{} {:?}", o.text, o.answers);
        let o = one(text, Op::Set { target: Target::Node(2, 1), field: "then".into(), value: Value::Remove });
        assert!(o.text.contains("node 2 1 \"Lucy\" \"Hi\"\n"), "{} {:?}", o.text, o.answers);
    }

    #[test]
    fn move_and_turn() {
        let o = run(LEVEL, 91000, true, &[Op::Move { id: 1, to: Some([1.0, 0.0, 2.0]), by: None }, Op::Move { id: 1, to: None, by: Some([0.5, 0.0, -1.0]) }, Op::Turn { id: 1, to: [Some(90.0), None, None], by: [0.0; 3] }, Op::Turn { id: 1, to: [None; 3], by: [100.0, 0.0, 0.0] }], &none);
        assert!(o.ok, "{:?}", o.answers);
        let e = edits(&o.text);
        let p = e.pieces[&1].place();
        assert_eq!((p.at, p.turn), ([1.5, 0.0, 1.0], [-170.0, 0.0, 0.0]));
        // A path's points go with it (they are in its frame).
        let o = one(LEVEL, Op::Move { id: 3, to: None, by: Some([10.0, 0.0, 0.0]) });
        assert!(o.text.contains("path 3 dirt width 3 at 10 0 12 points 0 0 0 6 0 2 12 0 0"), "{}", o.text);
        assert!(!one(LEVEL, Op::Move { id: 99, to: Some([0.0; 3]), by: None }).ok);
    }

    #[test]
    fn delete_names_what_pointed_at_it() {
        // Lucy (1) is the event's and walks nobody; the path (3) is walked by a character.
        let text = LEVEL.replace("add 2 item 50 at 2 0 0", "add 2 character 910 4 walks 3");
        let o = one(&text, Op::Delete { id: 1, strict: false });
        assert!(o.ok, "{:?}", o.answers);
        let d = o.answers[0].as_ref().unwrap();
        assert!(d.warnings.iter().any(|w| w.starts_with("event 4 names piece 1")), "{:?}", d.warnings);
        assert!(!o.text.contains("add 1 ") && !o.text.contains("name 1 "), "{}", o.text);
        let o = one(&text, Op::Delete { id: 3, strict: true });
        let f = o.answers[0].clone().unwrap_err();
        assert!(!o.ok && o.text == text && f.error.contains("character 2"), "{f:?}");
        // Nothing names the point: strict is no matter.
        let o = one(&text, Op::Delete { id: 5, strict: true });
        assert!(o.ok && !o.text.contains("point 5"), "{:?}", o.answers);
    }

    #[test]
    fn add_events_actions_steps_and_nodes() {
        let o = run(
            LEVEL,
            91000,
            true,
            &[
                Op::AddEvent { id: None, text: "box at 0 0 5 size 2 2 2 once do text \"A\"".into() },
                Op::AddAction { id: 7, node: None, text: "give 12 1".into(), at: None },
                Op::AddAction { id: 7, node: None, text: "flag 300 on; money 5".into(), at: Some(0) },
                Op::AddStep { id: 6, n: None, text: "\"Bring them to Lucy\" marker 1".into() },
                Op::AddLine { text: "talk 8 1".into(), id: None },
                Op::AddNode { id: 8, n: None, text: "\"Lucy\" \"Hi\"".into() },
                Op::AddAction { id: 8, node: Some(1), text: "quest \"Apples\" \"Find 3 apples\"".into(), at: None },
            ],
            &none,
        );
        assert!(o.ok, "{:?}", o.answers);
        assert_eq!(o.answers[2].as_ref().unwrap().index, Some(0));
        assert_eq!(o.answers[3].as_ref().unwrap().sub, Some(2));
        assert!(o.text.contains("\nevent 7 box at 0 0 5 size 2 2 2 once do flag 300 on; money 5; text \"A\"; give 12 1\n"), "{}", o.text);
        assert!(o.text.contains("\nstep 6 1 \"Find 3 apples\"\nstep 6 2 \"Bring them to Lucy\" marker 1\n"), "{}", o.text);
        assert!(o.text.contains("\ntalk 8 1\nnode 8 1 \"Lucy\" \"Hi\" do quest \"Apples\" \"Find 3 apples\"\n"), "{}", o.text);
        // An action that doesn't read, past the end, in a piece that has none.
        for op in [Op::AddAction { id: 4, node: None, text: "fly away".into(), at: None }, Op::AddAction { id: 4, node: None, text: "heal".into(), at: Some(5) }, Op::AddAction { id: 5, node: None, text: "heal".into(), at: None }] {
            let o = one(LEVEL, op);
            assert!(!o.ok && o.text == LEVEL, "{:?}", o.answers);
        }
    }

    #[test]
    fn rename() {
        let o = run(LEVEL, 91000, true, &[Op::Rename { id: 2, name: Some("Apple".into()) }, Op::Rename { id: 1, name: None }], &none);
        assert!(o.ok);
        let e = edits(&o.text);
        assert_eq!((e.names.get(&2).map(String::as_str), e.names.get(&1)), (Some("Apple"), None));
        assert!(o.text.contains("add 2 item 50 at 2 0 0\nname 2 \"Apple\"\n"), "{}", o.text);
    }

    #[test]
    fn a_failing_batch_leaves_the_text_as_it_was() {
        // Three good operations, then one the checker refuses (an event naming a character that isn't there): none of
        // them is kept, and the text comes back byte for byte.
        let text = format!("{LEVEL}\n\n# trailing words  \n");
        let ops = [
            Op::AddLine { text: "add 9 character 910 4 at 1 0 2".into(), id: None },
            set(1, "hide", Value::Flag(true)),
            Op::Move { id: 2, to: Some([9.0, 0.0, 9.0]), by: None },
            Op::AddEvent { id: None, text: "talk 77 do heal".into() },
            Op::Delete { id: 9, strict: false },
        ];
        let o = run(&text, 91000, true, &ops, &none);
        assert!(!o.ok);
        assert_eq!(o.text, text);
        assert_eq!(o.answers.len(), 4);
        assert!(o.answers[..3].iter().all(Result::is_ok));
        let f = o.answers[3].clone().unwrap_err();
        assert!(f.error.contains("77"), "{f:?}");
        // Refused by the caller's own check too (as the app's of the disc's things).
        let no_910 = |t: &str, e: &Edits| -> Vec<Problem> {
            e.pieces.iter().filter(|(_, p)| matches!(p, Piece::Added(a) if a.thing == Thing::Character { region: 910, ordinal: 4 })).map(|(id, _)| Problem { line: le::piece_lines(t)[id], error: true, message: format!("there is no character 910 4 ({id})") }).collect()
        };
        let o = run(&text, 91000, true, &ops[..1], &no_910);
        assert!(!o.ok && o.text == text);
        // A batch that passes changes only what it says.
        let o = run(&text, 91000, true, &ops[..3], &none);
        assert!(o.ok);
        assert!(o.text.ends_with("\n\n# trailing words  \nadd 9 character 910 4 at 1 0 2\n"), "{}", o.text);
        let e = edits(&o.text);
        assert!(matches!(&e.pieces[&1], Piece::Added(a) if a.hidden && a.solid == Collide::Own));
    }

    #[test]
    fn patch_writes_only_what_changed() {
        let old = edits(LEVEL);
        let mut new = old.clone();
        if let Some(Piece::Point(p)) = new.pieces.get_mut(&5) {
            p.place.at = [1.0, 2.0, 3.0];
        }
        let text = patch(LEVEL, &old, &new);
        assert_eq!(text, LEVEL.replace("point 5 at 0 0 -20", "point 5 at 1 2 3"));
        // A line it can't keep (a duplicate id) goes with its piece's change; a bad line of another stays.
        let messy = format!("{LEVEL}point 5 at 9 9 9\nsolid 30 wobble\n");
        let (old, _) = Edits::parse(&messy);
        let mut new = old.clone();
        new.pieces.remove(&5);
        let text = patch(&messy, &old, &new);
        assert!(!text.contains("point 5") && text.contains("solid 30 wobble"), "{text}");
    }

    #[test]
    fn problems_compare_without_their_line_numbers() {
        let a = Problem { line: 3, error: true, message: "id 4 is already used on line 2; each piece needs its own id".into() };
        let b = Problem { line: 9, error: true, message: "id 4 is already used on line 8; each piece needs its own id".into() };
        assert!(fresh(&[a], std::slice::from_ref(&b)).is_empty());
        assert_eq!(fresh(&[], std::slice::from_ref(&b)), vec![b]);
    }
}
