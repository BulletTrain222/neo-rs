//! Characters with a voice: conversations as outlines (docs/EDITOR-ROADMAP.md part 82; this build's own, for AIs and
//! people writing the user's worlds, not the game's). An outline is a character's conversation as a tree of parts: what
//! is said at the start, the choices the player makes, the lines each choice brings, what each does (actions: a flag
//! or a value set, an item or money given, a quest started or moved on), and where each goes next (another part, or
//! the end). It compiles into part 27's talk piece and its nodes, all or none, and a talk piece reads back as one.
//!
//! The JSON form and the tools are the app's (talk_outline.rs there); this is the outline, its compiling and its
//! reading back. A part is named; a choice or a part `go`es to a part by its name (`start` is the beginning again, `end`
//! the end). Compiling numbers the nodes from the start's first line; reading back makes a part of each node more than
//! one way leads to, the rest written in place under its choice.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::level_edit::{self as le, Edits, Node, NodeNext, Once, Piece, Place, Problem, Speaker, Talk, TalkWho, Thing};
use crate::level_ops as ops;
pub use crate::quest_outline::{Line, Pick, Refusal, Voice, Who};

/// What a branch of a conversation says and does: its lines, then the choices after them, or where it goes on to; its
/// actions run once its last line is read (or as it is reached, when it has no lines).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Branch {
    pub say: Vec<Line>,
    pub ask: Vec<Choice>,
    /// The part it goes on to (`start`, a part's name; None or `end`: the conversation ends).
    pub go: Option<String>,
    /// Actions as the file writes them (`flag 300 on`, `give 153 1`, `step "Lucy's neggs" 1`).
    pub actions: Vec<String>,
}

/// A choice the player can make: its words, and what follows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub label: String,
    pub then: Branch,
}

/// A named part of a conversation, that choices and parts go to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub name: String,
    pub then: Branch,
}

/// A conversation: whom it is with, which talk piece it is (None: the character's talk with the same tests, or a new
/// one), when it can start (its tests, once), where the editor shows it, who says its lines unless they say, its start
/// and its parts.
#[derive(Clone, Debug, PartialEq)]
pub struct Conversation {
    pub who: Who,
    pub id: Option<u32>,
    pub tests: Vec<String>,
    pub once: Once,
    pub at: Option<[f32; 3]>,
    pub speaker: Option<String>,
    pub start: Branch,
    pub parts: Vec<Part>,
}

impl Default for Conversation {
    fn default() -> Self {
        Conversation { who: Who::Piece(Pick::Id(0)), id: None, tests: Vec::new(), once: Once::Always, at: None, speaker: None, start: Branch::default(), parts: Vec::new() }
    }
}

/// The part names that aren't a part's: the beginning, and the end.
pub const START: &str = "start";
pub const END: &str = "end";

fn refuse(part: &str, error: impl Into<String>, fix: impl Into<String>) -> Refusal {
    Refusal { part: part.to_string(), error: error.into(), fix: fix.into() }
}

fn q(t: &str) -> String {
    le::quote(t)
}

/// Actions given as the file writes them, each checked on its own so that the wrong one is named.
fn check_actions(list: &[String], part: &str) -> Result<(), Refusal> {
    for a in list {
        let mut e = Edits::default();
        le::read_line(&mut e, &format!("event 1 enter do {a}")).map_err(|m| refuse(part, format!("do \"{a}\": {m}"), "write each action as the guide's actions are written (flag N on, set NAME N, give ITEM N, money N, step \"QUEST\" N, ...), or as one of the outline's own ({\"flag\": N}, {\"give\": ITEM}, {\"quest\": NAME}, ...)"))?;
    }
    Ok(())
}

fn check_tests(list: &[String]) -> Result<(), Refusal> {
    for t in list {
        let mut e = Edits::default();
        le::read_line(&mut e, &format!("event 1 when if {t} do heal")).map_err(|m| refuse("if", format!("if \"{t}\": {m}"), "write each test as the guide's tests are written (flag N on, value NAME >= N, item ITEM >= N, quest \"NAME\" new, ...)"))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Compiling.

/// Where a node goes: a node built, a part (by its place in the list; `usize::MAX` the start), or the end.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    End,
    Node(u32),
    Part(usize),
}

/// Where a built node goes next (an end is `Then(Target::End)`).
enum Next {
    Then(Target),
    Ask(Vec<(String, Target)>),
}

/// A node as built: who says it (the file's word), its text, gestures, where it goes, its actions.
struct Out {
    voice: String,
    text: String,
    emote: Option<u32>,
    hero: Option<u32>,
    next: Next,
    actions: Vec<String>,
}

struct Build<'a> {
    names: &'a BTreeMap<String, usize>,
    speak: &'a dyn Fn(&Voice) -> String,
    nodes: Vec<Out>,
}

impl Build<'_> {
    /// Where `go` sends the conversation.
    fn target(&self, go: &Option<String>, part: &str) -> Result<Target, Refusal> {
        match go.as_deref().map(str::trim) {
            None | Some("") | Some(END) => Ok(Target::End),
            Some(START) => Ok(Target::Part(usize::MAX)),
            Some(n) => self.names.get(n).map(|k| Target::Part(*k)).ok_or_else(|| {
                let list: Vec<String> = self.names.keys().map(|k| format!("\"{k}\"")).collect();
                refuse(part, format!("go \"{n}\": there is no part of that name"), if list.is_empty() { "give \"start\" (the beginning again), \"end\", or add the part to parts".to_string() } else { format!("give one of the parts: {} (or \"start\", or \"end\")", list.join(", ")) })
            }),
        }
    }

    /// A branch's nodes, numbered on from those built; where the branch starts.
    fn branch(&mut self, b: &Branch, part: &str) -> Result<Target, Refusal> {
        check_actions(&b.actions, part)?;
        if !b.ask.is_empty() && b.go.as_deref().is_some_and(|g| !g.trim().is_empty()) {
            return Err(refuse(part, "it has choices and a go", "a part ends with its choices (each choice has its own go), or goes on: give one of them"));
        }
        let go = self.target(&b.go, part)?;
        if b.say.is_empty() {
            if !b.ask.is_empty() {
                return Err(refuse(part, "choices with no line before them", "give the line that asks (say) before the choices"));
            }
            if b.actions.is_empty() {
                return Ok(go);
            }
            // Nothing said: a node with no box carries what is done.
            self.nodes.push(Out { voice: "none".into(), text: String::new(), emote: None, hero: None, next: Next::Then(go), actions: b.actions.clone() });
            return Ok(Target::Node(self.nodes.len() as u32));
        }
        let first = self.nodes.len() as u32 + 1;
        for (i, l) in b.say.iter().enumerate() {
            let line_part = format!("{part}.say[{i}]");
            check_actions(&l.actions, &line_part)?;
            let last = i + 1 == b.say.len();
            let mut actions = l.actions.clone();
            if last {
                actions.extend(b.actions.iter().cloned());
            }
            let next = if last { Next::Then(go.clone()) } else { Next::Then(Target::Node(first + i as u32 + 1)) };
            self.nodes.push(Out { voice: (self.speak)(&l.voice), text: l.text.clone(), emote: l.emote, hero: l.hero, next, actions });
        }
        if !b.ask.is_empty() {
            if !(2..=le::MOST_CHOICES).contains(&b.ask.len()) {
                return Err(refuse(part, format!("{} choices", b.ask.len()), format!("give 2 to {} choices (two are the game's own question, Circle and Triangle; three or four a list the stick picks from)", le::MOST_CHOICES)));
            }
            let at = self.nodes.len() - 1;
            let mut to = Vec::new();
            for (k, c) in b.ask.iter().enumerate() {
                let cp = format!("{part}.ask[{k}]");
                if c.label.trim().is_empty() {
                    return Err(refuse(&cp, "a choice with no words", "give each choice its words (\"choice\": \"Yes\")"));
                }
                let t = self.branch(&c.then, &cp)?;
                to.push((c.label.clone(), t));
            }
            self.nodes[at].next = Next::Ask(to);
        }
        Ok(Target::Node(first))
    }
}

/// What compiling a conversation made.
#[derive(Clone, Debug, PartialEq)]
pub struct Compiled {
    /// The level's text after it (the text given, when nothing changed).
    pub text: String,
    pub changed: bool,
    /// Whether a talk was there and was replaced.
    pub replaced: bool,
    pub id: u32,
    pub nodes: usize,
    /// Each part's first node (0: it ends at once), the start's first.
    pub heads: Vec<(String, u32)>,
    pub warnings: Vec<String>,
    /// The checker's problems in `text`.
    pub problems: Vec<Problem>,
}

/// A talk's nodes numbered as a reader meets them: from its first, each line's next, each choice in order, a node once;
/// those never met after, in their order. Its place and the order of its tests left out: two talks that play the same
/// are the same.
pub fn canonical(t: &Talk) -> Talk {
    fn walk(t: &Talk, n: u32, order: &mut Vec<u32>) {
        let mut stack = vec![n];
        while let Some(n) = stack.pop() {
            if n == 0 || order.contains(&n) {
                continue;
            }
            let Some(node) = t.nodes.get(&n) else { continue };
            order.push(n);
            match &node.next {
                NodeNext::End => {}
                NodeNext::Then(m) => stack.push(*m),
                NodeNext::Ask(c) => stack.extend(c.iter().rev().map(|(_, m)| *m)),
            }
        }
    }
    let mut order = Vec::new();
    if let Some(&first) = t.nodes.keys().next() {
        walk(t, first, &mut order);
    }
    order.extend(t.nodes.keys().copied().filter(|k| !order.contains(k)).collect::<Vec<_>>());
    let new = |old: u32| if old == 0 { 0 } else { order.iter().position(|o| *o == old).map_or(old + 10_000, |i| i as u32 + 1) };
    let mut out = t.clone();
    out.place = Place::default();
    out.tests.sort_by_key(le::test_text);
    out.nodes = order
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let mut node: Node = t.nodes[o].clone();
            node.next = match node.next {
                NodeNext::End | NodeNext::Then(0) => NodeNext::End,
                NodeNext::Then(m) => NodeNext::Then(new(m)),
                NodeNext::Ask(c) => NodeNext::Ask(c.into_iter().map(|(l, m)| (l, new(m))).collect()),
            };
            (i as u32 + 1, node)
        })
        .collect();
    out
}

/// The piece a pick names, refused when there is none or it isn't an added character.
fn character_of(e: &Edits, p: &Pick) -> Result<u32, Refusal> {
    let id = match p {
        Pick::Id(id) if e.pieces.contains_key(id) => *id,
        Pick::Id(id) => return Err(refuse("talk", format!("there is no piece {id}"), "give the id of a character the world has (world_read lists them), or its name in the Hierarchy")),
        Pick::Name(n) => {
            let hits: Vec<u32> = e.names.iter().filter(|(id, m)| m.eq_ignore_ascii_case(n.trim()) && e.pieces.contains_key(id)).map(|(id, _)| *id).collect();
            match hits.as_slice() {
                [id] => *id,
                [] => return Err(refuse("talk", format!("no piece is named \"{n}\""), "give the character's id, or the name it has in the Hierarchy (its name line); a disc world's own townsfolk is {\"town\": \"NAME\"}")),
                _ => return Err(refuse("talk", format!("{} pieces are named \"{n}\" ({})", hits.len(), hits.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), "give the id of the one you mean")),
            }
        }
    };
    match e.pieces.get(&id) {
        Some(Piece::Added(a)) if matches!(a.thing, Thing::Character { .. }) => Ok(id),
        Some(p) => Err(refuse("talk", format!("piece {id} is a {}, not a character", le::piece_word(p)), "give an added character's id or name (a conversation is with a character)")),
        None => Err(refuse("talk", format!("there is no piece {id}"), "give a character's id")),
    }
}

/// The conversation `c` compiled into level `text` (world `pack`, one of the user's when `user_world`), all or none:
/// the talk it names, or the character's talk with the same tests, replaced; else a new talk above the character.
/// `more` adds the caller's checks (the disc's things).
pub fn compile(text: &str, pack: u32, user_world: bool, c: &Conversation, more: &dyn Fn(&str, &Edits) -> Vec<Problem>) -> Result<Compiled, Vec<Refusal>> {
    let one = |r: Refusal| vec![r];
    let checked = |t: &str| {
        let (e, mut p) = le::check(t, pack, user_world);
        p.extend(more(t, &e));
        (e, p)
    };
    let text = if text.trim().is_empty() { format!("{}\n", le::HEADER) } else { text.to_string() };
    let (old, before) = checked(&text);
    check_tests(&c.tests).map_err(one)?;
    // Whom it is with.
    let (who, who_words, default, near) = match &c.who {
        Who::Piece(p) => {
            let id = character_of(&old, p).map_err(one)?;
            let a = old.pieces.get(&id).map_or([0.0; 3], |p| p.place().at);
            (TalkWho::Added(id), id.to_string(), old.names.get(&id).cloned(), Some([a[0], a[1] + 2.5, a[2]]))
        }
        Who::Town(n) if n.trim().is_empty() => return Err(one(refuse("talk", "a townsfolk with no name", "give {\"town\": \"NAME\"}, the name the game gives one of the world's own townsfolk"))),
        Who::Town(n) => (TalkWho::Town(n.clone()), format!("town {}", q(n)), Some(n.clone()), None),
    };
    // The parts, by name.
    let mut names = BTreeMap::new();
    for (k, p) in c.parts.iter().enumerate() {
        let n = p.name.trim();
        if n.is_empty() {
            return Err(one(refuse(&format!("parts[{k}]"), "a part with no name", "give each part a name (\"part\": \"the forge\")")));
        }
        if n == START || n == END {
            return Err(one(refuse(&format!("parts[{k}]"), format!("\"{n}\" is the outline's own"), "give the part another name (go \"start\" goes to the beginning, \"end\" ends)")));
        }
        if names.insert(n.to_string(), k).is_some() {
            return Err(one(refuse(&format!("parts[{k}]"), format!("two parts are named \"{n}\""), "give each part a name of its own")));
        }
    }
    if c.start.say.is_empty() && c.start.actions.is_empty() {
        return Err(one(refuse(START, "the conversation starts with nothing said or done", "give the start its first lines (say)")));
    }
    let default = c.speaker.clone().filter(|s| !s.trim().is_empty()).or(default).map_or("none".to_string(), |n| q(&n));
    let speak = |v: &Voice| match v {
        Voice::Default => default.clone(),
        Voice::Hero => "hero".to_string(),
        Voice::Nobody => "none".to_string(),
        Voice::Named(n) => q(n),
    };
    let mut b = Build { names: &names, speak: &speak, nodes: Vec::new() };
    let start = b.branch(&c.start, START).map_err(one)?;
    let mut heads = vec![start];
    for (k, p) in c.parts.iter().enumerate() {
        heads.push(b.branch(&p.then, &format!("parts[{k}] \"{}\"", p.name)).map_err(one)?);
    }
    // Each target made a node's number (0 the end), a part that only goes on followed to where it goes.
    let resolve = |t: &Target| -> Result<u32, Refusal> {
        let mut t = t.clone();
        let mut seen = BTreeSet::new();
        loop {
            match t {
                Target::End => return Ok(0),
                Target::Node(n) => return Ok(n),
                Target::Part(k) => {
                    if !seen.insert(k) {
                        let list: Vec<String> = seen.iter().map(|k| c.parts.get(*k).map_or(START.to_string(), |p| format!("\"{}\"", p.name))).collect();
                        return Err(refuse("parts", format!("the parts {} only go to each other: nothing is said", list.join(", ")), "give one of them lines, or send one to \"end\""));
                    }
                    t = if k == usize::MAX { heads[0].clone() } else { heads[k + 1].clone() };
                }
            }
        }
    };
    let mut nodes: BTreeMap<u32, Node> = BTreeMap::new();
    for (i, o) in b.nodes.iter().enumerate() {
        let next = match &o.next {
            Next::Then(t) => match resolve(t).map_err(one)? {
                0 => NodeNext::End,
                n => NodeNext::Then(n),
            },
            Next::Ask(cs) => NodeNext::Ask(cs.iter().map(|(l, t)| resolve(t).map(|n| (l.clone(), n))).collect::<Result<_, _>>().map_err(one)?),
        };
        let mut s = format!("node 1 1 {} {}", o.voice, q(&o.text));
        if !o.actions.is_empty() {
            let _ = write!(s, " do {}", o.actions.join("; "));
        }
        let mut scratch = Edits::default();
        le::read_line(&mut scratch, "talk 1 town \"x\"").map_err(|m| one(refuse("talk", m, "")))?;
        le::read_line(&mut scratch, &s).map_err(|m| one(refuse("talk", format!("{s}: {m}"), "change the line as the message says")))?;
        let Some(Piece::Talk(t)) = scratch.pieces.remove(&1) else { return Err(one(refuse("talk", "a node couldn't be made", ""))) };
        let mut node = t.nodes.into_values().next().ok_or_else(|| one(refuse("talk", "a node couldn't be made", "")))?;
        node.emote = o.emote;
        node.hero_emote = o.hero;
        node.next = next;
        nodes.insert(i as u32 + 1, node);
    }
    let heads_out: Vec<(String, u32)> = std::iter::once(START.to_string()).chain(c.parts.iter().map(|p| p.name.clone())).zip(heads.iter().map(|t| resolve(t).unwrap_or(0))).collect();
    // The parts never reached.
    let mut warnings = Vec::new();
    let probe = Talk { who: who.clone(), place: Place::default(), once: c.once, tests: Vec::new(), nodes: nodes.clone() };
    let reached: BTreeSet<u32> = {
        let mut order = BTreeSet::new();
        let mut stack = vec![1u32];
        while let Some(n) = stack.pop() {
            if n == 0 || !order.insert(n) {
                continue;
            }
            match probe.nodes.get(&n).map(|x| &x.next) {
                Some(NodeNext::Then(m)) => stack.push(*m),
                Some(NodeNext::Ask(cs)) => stack.extend(cs.iter().map(|(_, m)| *m)),
                _ => {}
            }
        }
        order
    };
    for (name, n) in heads_out.iter().skip(1) {
        if *n != 0 && !reached.contains(n) {
            warnings.push(format!("part \"{name}\" is never reached: no choice or part goes to it"));
        }
    }
    // The talk: the piece named, else the character's with the same tests, else a new one.
    let mut tests_words = String::new();
    if !c.tests.is_empty() {
        tests_words = format!(" if {}", c.tests.join(" and "));
    }
    let once = match c.once {
        Once::Always => "",
        Once::Visit => " once",
        Once::Ever => " once ever",
    };
    let mut scratch = Edits::default();
    le::read_line(&mut scratch, &format!("talk 1 {who_words}{once}{tests_words}")).map_err(|m| one(refuse("talk", m, "change the talk's tests or once as the message says")))?;
    let Some(Piece::Talk(mut talk)) = scratch.pieces.remove(&1) else { return Err(one(refuse("talk", "the talk couldn't be made", ""))) };
    talk.nodes = nodes;
    let sorted = |t: &Talk| {
        let mut v: Vec<String> = t.tests.iter().map(le::test_text).collect();
        v.sort();
        v
    };
    let id = match c.id {
        Some(id) => match old.pieces.get(&id) {
            Some(Piece::Talk(_)) | None => id,
            Some(p) => return Err(one(refuse("id", format!("piece {id} is a {}, not a talk", le::piece_word(p)), "give a talk's id, or leave id out (the character's talk with the same tests is replaced, or a new one made)"))),
        },
        None => {
            let same: Vec<u32> = old.pieces.iter().filter(|(_, p)| matches!(p, Piece::Talk(t) if t.who == who && sorted(t) == sorted(&talk))).map(|(id, _)| *id).collect();
            match same.as_slice() {
                [id] => *id,
                [] => old.next_id(),
                _ => return Err(one(refuse("id", format!("{} talks are with {} on the same tests ({})", same.len(), who_words, same.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")), "give the id of the one to replace"))),
            }
        }
    };
    let was = old.pieces.get(&id).and_then(|p| if let Piece::Talk(t) = p { Some(t.clone()) } else { None });
    talk.place.at = c.at.or_else(|| was.as_ref().map(|w| w.place.at)).or(near).unwrap_or_default();
    if let Some(w) = &was {
        if c.at.is_none() {
            talk.place = w.place;
        }
    }
    let n_nodes = talk.nodes.len();
    let replaced = was.is_some();
    if let Some(w) = &was {
        if canonical(w) == canonical(&talk) && c.at.is_none_or(|a| a == w.place.at) {
            return Ok(Compiled { text: text.clone(), changed: false, replaced, id, nodes: n_nodes, heads: heads_out, warnings, problems: before });
        }
    }
    let mut cur = old.clone();
    cur.pieces.insert(id, Piece::Talk(talk));
    let new_text = ops::patch(&text, &old, &cur);
    let (_, now) = checked(&new_text);
    let fresh = ops::fresh(&before, &now);
    let errors: Vec<Refusal> = fresh.iter().filter(|p| p.error).map(|p| refuse("talk", p.message.clone(), format!("change the outline as the message says (its lines would be: {})", ops::piece_block(&cur, id)))).collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    warnings.extend(fresh.iter().filter(|p| !p.error).map(|p| p.message.clone()));
    let changed = new_text != text;
    Ok(Compiled { text: if changed { new_text } else { text }, changed, replaced, id, nodes: n_nodes, heads: heads_out, warnings, problems: now })
}

// ---------------------------------------------------------------------------------------------------------------
// Reading back.

fn voice_of(s: &Speaker) -> Voice {
    match s {
        Speaker::None => Voice::Nobody,
        Speaker::Hero => Voice::Hero,
        Speaker::Named(n) => Voice::Named(n.clone()),
    }
}

/// Words in double quotes as a level line writes them (a quest's name in an action the outline makes).
pub fn quote(t: &str) -> String {
    le::quote(t)
}

/// The name a node that heads a part is read back with.
pub fn part_name(n: u32) -> String {
    format!("node {n}")
}

struct Reader<'a> {
    t: &'a Talk,
    first: u32,
    heads: BTreeSet<u32>,
}

impl Reader<'_> {
    fn name(&self, n: u32) -> String {
        if n == self.first { START.to_string() } else { part_name(n) }
    }

    /// The branch that starts at node `n`: its lines, as far as a node a part heads or its choices.
    fn branch(&self, n: u32, seen: &mut BTreeSet<u32>) -> Branch {
        let mut b = Branch::default();
        let mut at = n;
        loop {
            let Some(node) = self.t.nodes.get(&at) else {
                b.go = Some(part_name(at));
                break;
            };
            if !seen.insert(at) {
                b.go = Some(self.name(at));
                break;
            }
            b.say.push(Line { voice: voice_of(&node.speaker), text: node.text.clone(), emote: node.emote, hero: node.hero_emote, actions: node.actions.iter().map(le::action_text).collect() });
            match &node.next {
                NodeNext::End | NodeNext::Then(0) => break,
                NodeNext::Then(m) if self.heads.contains(m) || !self.t.nodes.contains_key(m) => {
                    b.go = Some(self.name(*m));
                    break;
                }
                NodeNext::Then(m) => at = *m,
                NodeNext::Ask(c) => {
                    for (label, to) in c {
                        let then = match *to {
                            0 => Branch::default(),
                            m if self.heads.contains(&m) || !self.t.nodes.contains_key(&m) => Branch { go: Some(self.name(m)), ..Branch::default() },
                            m => self.branch(m, seen),
                        };
                        b.ask.push(Choice { label: label.clone(), then });
                    }
                    break;
                }
            }
        }
        // The last line's actions are the branch's; a lone line with no box that only does is the branch's doing.
        if let Some(last) = b.say.last_mut() {
            b.actions = std::mem::take(&mut last.actions);
        }
        if b.say.len() == 1 && b.ask.is_empty() && !b.actions.is_empty() {
            let l = &b.say[0];
            if l.voice == Voice::Nobody && l.text.is_empty() && l.emote.is_none() && l.hero.is_none() {
                b.say.clear();
            }
        }
        b
    }
}

/// The speaker most lines have is the conversation's (its first named one): their lines say no name of their own.
fn set_speaker(c: &mut Conversation) {
    fn first(b: &Branch) -> Option<String> {
        b.say.iter().find_map(|l| if let Voice::Named(n) = &l.voice { Some(n.clone()) } else { None }).or_else(|| b.ask.iter().find_map(|c| first(&c.then)))
    }
    fn plain(b: &mut Branch, who: &str) {
        for l in &mut b.say {
            if l.voice == Voice::Named(who.to_string()) {
                l.voice = Voice::Default;
            }
        }
        for c in &mut b.ask {
            plain(&mut c.then, who);
        }
    }
    let Some(who) = first(&c.start).or_else(|| c.parts.iter().find_map(|p| first(&p.then))) else { return };
    plain(&mut c.start, &who);
    for p in &mut c.parts {
        plain(&mut p.then, &who);
    }
    c.speaker = Some(who);
}

/// Talk piece `id` read back as an outline: its start, and a part for each node more than one way leads to (or none,
/// when no line leads to it), named `node N`.
pub fn read(e: &Edits, id: u32) -> Result<Conversation, (String, String)> {
    let Some(Piece::Talk(t)) = e.pieces.get(&id) else {
        let talks: Vec<String> = e.pieces.iter().filter(|(_, p)| matches!(p, Piece::Talk(_))).map(|(id, _)| id.to_string()).collect();
        return Err((format!("there is no talk {id}"), if talks.is_empty() { "the world has no talks yet: write one (talk_write)".to_string() } else { format!("give one of its talks: {}", talks.join(", ")) }));
    };
    let who = match &t.who {
        TalkWho::Added(c) => Who::Piece(Pick::Id(*c)),
        TalkWho::Town(n) => Who::Town(n.clone()),
    };
    let mut c = Conversation { who, id: Some(id), tests: t.tests.iter().map(le::test_text).collect(), once: t.once, at: Some(t.place.at), ..Conversation::default() };
    let Some(&first) = t.nodes.keys().next() else { return Ok(c) };
    // How many ways lead to each node.
    let mut into: BTreeMap<u32, usize> = BTreeMap::new();
    for node in t.nodes.values() {
        match &node.next {
            NodeNext::Then(m) => *into.entry(*m).or_default() += 1,
            NodeNext::Ask(cs) => cs.iter().for_each(|(_, m)| *into.entry(*m).or_default() += 1),
            NodeNext::End => {}
        }
    }
    let mut heads: BTreeSet<u32> = t.nodes.keys().copied().filter(|n| *n == first || into.get(n).copied().unwrap_or(0) != 1).collect();
    // A node met only inside a ring of nodes each led to once (no way in from outside it) heads a part too.
    loop {
        let r = Reader { t, first, heads: heads.clone() };
        let mut seen = BTreeSet::new();
        for h in &heads {
            r.branch(*h, &mut seen);
        }
        match t.nodes.keys().find(|n| !seen.contains(n)) {
            Some(n) => {
                heads.insert(*n);
            }
            None => break,
        }
    }
    let r = Reader { t, first, heads: heads.clone() };
    let mut seen = BTreeSet::new();
    c.start = r.branch(first, &mut seen);
    for h in heads.iter().filter(|h| **h != first) {
        c.parts.push(Part { name: part_name(*h), then: r.branch(*h, &mut seen) });
    }
    set_speaker(&mut c);
    Ok(c)
}

/// The talks with a character (or a townsfolk), by id.
pub fn talks_with(e: &Edits, who: &TalkWho) -> Vec<u32> {
    e.pieces.iter().filter(|(_, p)| matches!(p, Piece::Talk(t) if t.who == *who)).map(|(id, _)| *id).collect()
}

// ---------------------------------------------------------------------------------------------------------------
// As text, for people.

impl Conversation {
    /// The outline in words: whom it is with, then the start and each part, a line each, the choices under them.
    pub fn text(&self, names: &BTreeMap<u32, String>) -> String {
        let mut s = String::new();
        let who = match &self.who {
            Who::Piece(Pick::Id(id)) => names.get(id).map_or(format!("character {id}"), |n| format!("{n} (character {id})")),
            Who::Piece(Pick::Name(n)) => n.clone(),
            Who::Town(n) => format!("{n} (the world's own)"),
        };
        let _ = writeln!(s, "Talk{} with {who}", self.id.map_or(String::new(), |i| format!(" {i}")));
        if !self.tests.is_empty() {
            let _ = writeln!(s, "  when: {}", self.tests.join(" and "));
        }
        match self.once {
            Once::Always => {}
            Once::Visit => s.push_str("  once a visit\n"),
            Once::Ever => s.push_str("  once ever\n"),
        }
        let speaker = self.speaker.clone();
        fn branch(s: &mut String, b: &Branch, pad: &str, speaker: &Option<String>) {
            for l in &b.say {
                let who = match &l.voice {
                    Voice::Default => speaker.clone().unwrap_or_else(|| "(no name)".into()),
                    Voice::Hero => "the hero".into(),
                    Voice::Nobody => "(no name)".into(),
                    Voice::Named(n) => n.clone(),
                };
                let _ = writeln!(s, "{pad}{who}: \"{}\"{}", l.text, if l.actions.is_empty() { String::new() } else { format!(" (then {})", l.actions.join("; ")) });
            }
            if !b.actions.is_empty() {
                let _ = writeln!(s, "{pad}does: {}", b.actions.join("; "));
            }
            for c in &b.ask {
                let _ = writeln!(s, "{pad}choice \"{}\":", c.label);
                branch(s, &c.then, &format!("{pad}    "), speaker);
            }
            if let Some(g) = &b.go {
                let _ = writeln!(s, "{pad}goes to {g}");
            }
        }
        s.push_str("start:\n");
        branch(&mut s, &self.start, "    ", &speaker);
        for p in &self.parts {
            let _ = writeln!(s, "{}:", p.name);
            branch(&mut s, &p.then, "    ", &speaker);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &str, _: &Edits) -> Vec<Problem> {
        Vec::new()
    }

    const WORLD: &str = "neo-rs level 1\nname \"Talk test\"\nstart at 0 0 0\nadd 1 character 1026 3 at 0 0 4\nname 1 \"Lucy\"\nquest 2 \"Lucy's neggs\" side reward money 10\nstep 2 1 \"Find the neggs\"\n";

    fn line(t: &str) -> Line {
        Line::new(Voice::Default, t)
    }

    /// Three branches: one sets a flag and goes on to a part, one gives an item and goes there too, one starts a quest.
    fn sample() -> Conversation {
        Conversation {
            who: Who::Piece(Pick::Name("Lucy".into())),
            start: Branch {
                say: vec![line("Hello, love."), line("What will it be?")],
                ask: vec![
                    Choice { label: "The bell".into(), then: Branch { say: vec![line("I'll ring it.")], actions: vec!["flag 300 on".into()], go: Some("thanks".into()), ..Branch::default() } },
                    Choice { label: "A negg".into(), then: Branch { actions: vec!["give 153 1".into()], go: Some("thanks".into()), ..Branch::default() } },
                    Choice { label: "Work".into(), then: Branch { say: vec![Line::new(Voice::Hero, "Any work?"), line("Find my neggs!")], actions: vec!["step \"Lucy's neggs\" 1".into()], ..Branch::default() } },
                ],
                ..Branch::default()
            },
            parts: vec![Part { name: "thanks".into(), then: Branch { say: vec![line("There you are.")], actions: vec!["set neggs 1".into()], ..Branch::default() } }],
            ..Conversation::default()
        }
    }

    #[test]
    fn compiles_into_the_talks_lines() {
        let c = compile(WORLD, 91000, true, &sample(), &none).unwrap();
        assert!(c.changed && !c.replaced && c.id == 3, "{c:?}");
        assert_eq!(c.heads, vec![("start".to_string(), 1), ("thanks".to_string(), 7)]);
        for want in [
            "talk 3 1 at 0 2.5 4",
            "node 3 1 \"Lucy\" \"Hello, love.\" then 2",
            "node 3 2 \"Lucy\" \"What will it be?\" ask \"The bell\" 3 \"A negg\" 4 \"Work\" 5",
            "node 3 3 \"Lucy\" \"I'll ring it.\" then 7 do flag 300 on",
            "node 3 4 none \"\" then 7 do give 153 1",
            "node 3 5 hero \"Any work?\" then 6",
            "node 3 6 \"Lucy\" \"Find my neggs!\" do step \"Lucy's neggs\" 1",
            "node 3 7 \"Lucy\" \"There you are.\" do set neggs 1",
        ] {
            assert!(c.text.contains(want), "no {want:?} in:\n{}", c.text);
        }
        assert!(!c.problems.iter().any(|p| p.error), "{:?}", c.problems);
        // Read back, it is the same conversation; written again, nothing changes.
        let e = Edits::parse(&c.text).0;
        let back = read(&e, 3).unwrap();
        assert_eq!(back.speaker.as_deref(), Some("Lucy"));
        assert_eq!(back.start.ask[1].then.go.as_deref(), Some("node 7"));
        assert_eq!(back.parts.len(), 1);
        assert_eq!(back.parts[0].then.actions, vec!["set neggs 1".to_string()]);
        assert_eq!(back.start.ask[0].then.actions, vec!["flag 300 on".to_string()]);
        assert_eq!(back.start.ask[1].then.say, Vec::<Line>::new());
        let again = compile(&c.text, 91000, true, &back, &none).unwrap();
        assert!(!again.changed && again.replaced && again.id == 3, "{again:?}");
        // The same tests again with no id: the character's talk is replaced, not added to.
        let mut more = sample();
        more.start.say[0] = line("Good day.");
        let third = compile(&c.text, 91000, true, &more, &none).unwrap();
        assert!(third.changed && third.replaced && third.id == 3 && third.text.contains("\"Good day.\""), "{third:?}");
        assert!(!third.text.contains("Hello, love."));
    }

    #[test]
    fn a_hand_written_talk_reads_back_and_writes_back_the_same() {
        let text = "neo-rs level 1\nadd 1 character 1026 3 at 0 0 3 turn 180 0 0\ntalk 2 1 once\nnode 2 1 \"Guard\" \"Pick one.\" ask \"Red\" 2 \"Green\" 3 \"Blue\" 4\nnode 2 2 \"Guard\" \"Red.\" do set colour 1\nnode 2 3 \"Guard\" \"Green.\" then 4 do set colour 2\nnode 2 4 \"Guard\" \"Pass?\" ask \"Yes\" 5 \"No\" 0\nnode 2 5 none \"\" do give 149 1; set passed 1\n";
        let e = Edits::parse(text).0;
        let c = read(&e, 2).unwrap();
        assert_eq!((c.once, c.speaker.as_deref()), (Once::Visit, Some("Guard")));
        assert_eq!(c.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["node 4"]);
        assert_eq!(c.start.ask[2].then.go.as_deref(), Some("node 4"));
        assert_eq!(c.parts[0].then.ask[0].then.actions, vec!["give 149 1".to_string(), "set passed 1".to_string()]);
        assert_eq!(c.parts[0].then.ask[1].then, Branch::default());
        let again = compile(text, 90001, false, &c, &none).unwrap();
        assert!(!again.changed && again.replaced, "{again:?}");
        let words = c.text(&e.names);
        assert!(words.contains("choice \"Blue\":\n        goes to node 4") && words.contains("node 4:\n    Guard: \"Pass?\""), "{words}");
    }

    #[test]
    fn mistakes_are_refused_with_a_fix() {
        let mut c = sample();
        c.start.ask[1].then.go = Some("thank".into());
        let r = compile(WORLD, 91000, true, &c, &none).unwrap_err();
        assert!(r[0].error.contains("no part of that name") && r[0].fix.contains("\"thanks\""), "{r:?}");
        let mut c = sample();
        c.start.ask.truncate(1);
        let r = compile(WORLD, 91000, true, &c, &none).unwrap_err();
        assert!(r[0].error.contains("1 choices"), "{r:?}");
        let mut c = sample();
        c.who = Who::Piece(Pick::Id(2));
        let r = compile(WORLD, 91000, true, &c, &none).unwrap_err();
        assert!(r[0].error.contains("a quest, not a character"), "{r:?}");
        let mut c = sample();
        c.start.ask[0].then.actions = vec!["fly away".into()];
        let r = compile(WORLD, 91000, true, &c, &none).unwrap_err();
        assert_eq!(r[0].part, "start.ask[0]");
        let mut c = sample();
        c.parts.push(Part { name: "loop".into(), then: Branch { go: Some("loop".into()), ..Branch::default() } });
        c.start.ask[0].then.go = Some("loop".into());
        c.start.ask[0].then.say.clear();
        c.start.ask[0].then.actions.clear();
        let r = compile(WORLD, 91000, true, &c, &none).unwrap_err();
        assert!(r[0].error.contains("only go to each other"), "{r:?}");
        // A part no one goes to is said, not refused.
        let mut c = sample();
        c.parts.push(Part { name: "aside".into(), then: Branch { say: vec![line("Psst.")], ..Branch::default() } });
        let done = compile(WORLD, 91000, true, &c, &none).unwrap();
        assert!(done.warnings.iter().any(|w| w.contains("\"aside\" is never reached")), "{:?}", done.warnings);
    }

    #[test]
    fn canonical_numbering_ignores_the_files_numbers() {
        let a = Edits::parse("neo-rs level 1\ntalk 1 town \"Bob\"\nnode 1 1 none \"A\" then 5\nnode 1 5 none \"B\"\n").0;
        let b = Edits::parse("neo-rs level 1\ntalk 1 town \"Bob\" at 3 3 3\nnode 1 2 none \"A\" then 3\nnode 1 3 none \"B\"\n").0;
        let t = |e: &Edits| if let Some(Piece::Talk(t)) = e.pieces.get(&1) { canonical(t) } else { panic!() };
        assert_eq!(t(&a), t(&b));
    }
}
