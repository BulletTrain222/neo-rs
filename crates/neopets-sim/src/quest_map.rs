//! A quest map across a campaign (docs/EDITOR-ROADMAP.md part 86; this build's own, for AIs and people, not the
//! game's): one graph of a campaign's worlds, or of the worlds given, that shows how its story hangs together. Its
//! nodes are the worlds (an interior with the world whose door leads into it), each quest and its steps (each step in
//! the world it is done in, part 124), the events and talks that touch the story (a quest, a step, a story flag or a
//! value), the flags and values with what the story notes (part 84) say they mean, and, in a world of the disc or a
//! copy that keeps the game's script (part 102), the game's own hooks that set or read a flag the user's pieces use.
//! Its edges are the doors, trips and joins between worlds, each step to the next, what sets and reads each flag and
//! value, and what starts each quest and moves each step on.
//!
//! It also lists what looks wrong, each with a fix in words and, where one is plain, the operations (part 67) that
//! make it: a flag tested on that nothing sets, or one set that nothing reads; a step whose world can't be reached
//! from the world of the step before (through the levels' doors, trips and joins, as part 124's `way_toward` goes);
//! a step that nothing moves on; a quest that nothing starts; and a step the solver (part 73) finds no way to.
//!
//! Nothing here runs anything: it reads the levels as they are written.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::level_edit::{Action, Edits, Op as TestOp, Piece, Prize, QuestIs, Shape, TalkWho, Test, Trigger, TEXT_NAMES, action_text, quote, test_text, trigger_text, value_name_ok};
use crate::level_solve::Answers;
use crate::story_notes::Notes;

/// What the game's own script does in a hook of a world (part 102's probe, as `--level-script-info` lists it): its
/// name (`trigger 17`, `talk 3`, `door 2`), a few words on what it does, the story flags it reads, sets and clears,
/// and whether the copy switched it off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameHook {
    pub name: String,
    pub does: String,
    pub reads: Vec<u32>,
    pub sets: Vec<u32>,
    pub clears: Vec<u32>,
    pub off: bool,
}

/// One world of the map: its pack, its name, its level (None: a world of the disc the user has no level of), and what
/// the game's script does in it (a disc world's, or a copy's that keeps it).
#[derive(Clone, Debug)]
pub struct World<'a> {
    pub pack: u32,
    pub name: String,
    pub edits: Option<&'a Edits>,
    pub game: Vec<GameHook>,
}

/// What the map is drawn from: the worlds, the world the hero starts in (a campaign's start; else the first world),
/// the flags and values a campaign starts with set, and the story notes.
#[derive(Clone, Debug, Default)]
pub struct Scope<'a> {
    pub worlds: Vec<World<'a>>,
    pub start: Option<u32>,
    pub flags: Vec<u32>,
    pub values: Vec<String>,
    pub notes: Option<&'a Notes>,
}

/// What a node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    World,
    Quest,
    Step,
    Event,
    Talk,
    Mode,
    Flag,
    Value,
    /// A hook of the game's own script.
    Game,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::World => "world",
            Kind::Quest => "quest",
            Kind::Step => "step",
            Kind::Event => "event",
            Kind::Talk => "talk",
            Kind::Mode => "mode",
            Kind::Flag => "flag",
            Kind::Value => "value",
            Kind::Game => "game",
        }
    }
}

/// A node: its id (`world:91000`, `quest:NAME`, `step:NAME:2`, `event:91001:4`, `talk:91000:6`, `mode:91000:9`,
/// `flag:300`, `value:NAME`, `game:30000:trigger 17`), what it is, its world, its piece there, its step's number, a
/// short label, its lines in short (an event's trigger, tests and actions), what the notes say it means, whether it is
/// the game's, the world an interior belongs to (a world's), and whether the solver reaches a step.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    pub kind: Kind,
    pub world: Option<u32>,
    pub piece: Option<u32>,
    pub step: Option<u32>,
    pub label: String,
    pub detail: Vec<String>,
    pub meaning: Option<String>,
    pub game: bool,
    pub outside: Option<u32>,
    pub reached: Option<bool>,
}

/// What an edge is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Link {
    /// A door from one world to another.
    Door,
    /// An event's or a talk's `go`, `exit` or `warp`.
    Trip,
    /// A `join` (part 104): walking off one edge of a world into the next.
    Join,
    /// A quest to its first step, a step to the next.
    Next,
    /// A piece (or a reward, or the game's hook) setting a flag on, or a value.
    Sets,
    /// A flag cleared.
    Clears,
    /// A flag or value (or a quest or its step) to what tests or shows it.
    Reads,
    /// A piece that starts a quest, to its first step (or the quest).
    Starts,
    /// A piece that moves a step on (or finishes the quest), to the step.
    Moves,
}

impl Link {
    pub fn word(self) -> &'static str {
        match self {
            Link::Door => "door",
            Link::Trip => "trip",
            Link::Join => "join",
            Link::Next => "next",
            Link::Sets => "sets",
            Link::Clears => "clears",
            Link::Reads => "reads",
            Link::Starts => "starts",
            Link::Moves => "moves",
        }
    }
}

/// An edge from one node to another, the way the story goes (a setter to its flag, the flag to what reads it).
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: Link,
    pub label: String,
}

/// An operation (part 67) that makes a fix, in world `world`.
#[derive(Clone, Debug, PartialEq)]
pub enum FixOp {
    /// `{"op": "add_action", "id": ID, "node": N, "action": "..."}`.
    AddAction { world: u32, id: u32, node: Option<u32>, action: String },
    /// `{"op": "add", "line": "..."}`.
    AddLine { world: u32, line: String },
}

impl FixOp {
    pub fn world(&self) -> u32 {
        match self {
            FixOp::AddAction { world, .. } | FixOp::AddLine { world, .. } => *world,
        }
    }
}

/// Something that looks wrong: what (`unset`, `unread`, `unreachable`, `unmoved`, `unstarted`, `unreached`), the node it
/// is about, its world and piece, whether it stops the story (an error) or only looks odd, the words, the fix, and the
/// operations that make the fix (none when it needs the author's choice).
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub kind: &'static str,
    pub node: String,
    pub world: Option<u32>,
    pub piece: Option<u32>,
    pub error: bool,
    pub message: String,
    pub fix: String,
    pub ops: Vec<FixOp>,
}

/// The map: its worlds in order (the start first, then as the doors lead), its nodes, edges and problems.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    pub worlds: Vec<u32>,
    pub start: Option<u32>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub problems: Vec<Problem>,
}

/// The most worlds a way between two worlds is looked for through.
pub const MOST_WORLDS: usize = 200;

pub fn world_id(w: u32) -> String {
    format!("world:{w}")
}
pub fn quest_id(name: &str) -> String {
    format!("quest:{name}")
}
pub fn step_id(name: &str, n: u32) -> String {
    format!("step:{name}:{n}")
}
pub fn flag_id(f: u32) -> String {
    format!("flag:{f}")
}
pub fn value_id(name: &str) -> String {
    format!("value:{name}")
}

/// What a piece does to the story: the flags it tests (with on or off) and sets, the values it tests (or shows) and
/// sets, the quests' steps and states it tests, what it does to quests, and the worlds its actions go to.
#[derive(Default)]
struct Touch {
    flag_tests: Vec<(u32, bool)>,
    flag_sets: Vec<(u32, bool, Option<u32>)>,
    value_reads: Vec<String>,
    value_sets: Vec<(String, String, Option<u32>)>,
    step_tests: Vec<(String, TestOp, i32)>,
    quest_tests: Vec<(String, QuestIs)>,
    /// `step Q N` (Some(N)) or `step Q next` (None), with the talk's node it is in.
    steps: Vec<(String, Option<u32>, Option<u32>)>,
    /// `quest Q "..."` (starts it), `done Q`.
    quests: Vec<(String, Option<u32>)>,
    done: Vec<(String, Option<u32>)>,
    trips: Vec<u32>,
}

impl Touch {
    fn test(&mut self, t: &Test) {
        match t {
            Test::Flag { flag, on } => self.flag_tests.push((*flag, *on)),
            Test::Value { name, .. } | Test::Best { name, .. } => self.value_reads.push(name.clone()),
            Test::Step { name, op, n } => self.step_tests.push((name.clone(), *op, *n)),
            Test::Quest { name, is } => self.quest_tests.push((name.clone(), *is)),
            _ => {}
        }
    }

    fn shown(&mut self, text: &str) {
        for name in text.split('{').skip(1).filter_map(|r| r.split_once('}')).map(|(n, _)| n) {
            if value_name_ok(name) && !TEXT_NAMES.contains(&name) {
                self.value_reads.push(name.to_string());
            }
        }
    }

    fn action(&mut self, a: &Action, node: Option<u32>) {
        match a {
            Action::Flag { flag, on } => self.flag_sets.push((*flag, *on, node)),
            Action::Set { name, n } => self.value_sets.push((name.clone(), format!("= {n}"), node)),
            Action::Add { name, n } => self.value_sets.push((name.clone(), if *n < 0 { format!("- {}", -n) } else { format!("+ {n}") }, node)),
            Action::Random { name, lo, hi } => self.value_sets.push((name.clone(), format!("{lo} to {hi}"), node)),
            Action::Best(name) => self.value_reads.push(name.clone()),
            Action::Counter { name, .. } => self.value_reads.push(name.clone()),
            Action::If(tests) => tests.iter().for_each(|t| self.test(t)),
            Action::Text(t) | Action::Say { text: t, .. } => self.shown(t),
            Action::Quest { name, text } => {
                self.shown(text);
                self.quests.push((name.clone(), node));
            }
            Action::Done(name) => self.done.push((name.clone(), node)),
            Action::Step { name, to } => self.steps.push((name.clone(), *to, node)),
            Action::Go { pack, .. } | Action::Exit { pack, .. } | Action::Warp { pack, .. } => self.trips.push(*pack),
            _ => {}
        }
    }

    fn any(&self) -> bool {
        !(self.flag_tests.is_empty() && self.flag_sets.is_empty() && self.value_reads.is_empty() && self.value_sets.is_empty() && self.step_tests.is_empty() && self.quest_tests.is_empty() && self.steps.is_empty() && self.quests.is_empty() && self.done.is_empty())
    }

    /// Whether the piece's quest tests on `name` can hold with the quest at step `at` (0: not started); true when it
    /// tests nothing of it.
    fn holds_at(&self, name: &str, at: u32, done_step: u32) -> bool {
        let at_i = at as i32;
        self.step_tests.iter().filter(|(q, ..)| q == name).all(|(_, op, n)| holds(*op, at_i, *n))
            && self.quest_tests.iter().filter(|(q, _)| q == name).all(|(_, is)| match is {
                QuestIs::New => at == 0,
                QuestIs::Active => at > 0 && at < done_step,
                QuestIs::Done => at >= done_step,
            })
    }

    fn tests_quest(&self, name: &str) -> bool {
        self.step_tests.iter().any(|(q, ..)| q == name) || self.quest_tests.iter().any(|(q, _)| q == name)
    }
}

fn holds(op: TestOp, a: i32, b: i32) -> bool {
    match op {
        TestOp::Eq => a == b,
        TestOp::Ne => a != b,
        TestOp::Lt => a < b,
        TestOp::Le => a <= b,
        TestOp::Gt => a > b,
        TestOp::Ge => a >= b,
    }
}

/// A piece that touches the story, read.
struct Toucher {
    node: String,
    world: u32,
    id: u32,
    touch: Touch,
}

/// A quest of the scope: its name, home world and quest line's id (None: one only actions name), its steps (number,
/// world, text) and what its last step's test reads once it is done.
struct QuestOf {
    name: String,
    home: u32,
    id: Option<u32>,
    steps: Vec<(u32, u32, String)>,
    done_step: u32,
}

/// The map of `scope`. `story` gives what a flag of the game's own story means, if it is one (the game's quest table:
/// such a flag is read and set by the game's own story, so it is neither unset nor unread). `solved`: the solver's
/// answers on the same worlds, if it was run (each step marked reached or not, and a step it finds no way to is a
/// problem when nothing else here explains it).
pub fn build(scope: &Scope, story: &dyn Fn(u32) -> Option<String>, solved: Option<&Answers>) -> Map {
    let mut map = Map::default();
    let have: BTreeMap<u32, &World> = scope.worlds.iter().map(|w| (w.pack, w)).collect();
    // The ways out of each world with a level: the worlds its doors, trips and joins go to; and whether it has a way
    // whose end isn't known here (a land door).
    let mut ways: BTreeMap<u32, Vec<(u32, Link, String)>> = BTreeMap::new();
    let mut unknown_way: BTreeSet<u32> = BTreeSet::new();
    for w in &scope.worlds {
        let Some(e) = w.edits else { continue };
        let list = ways.entry(w.pack).or_default();
        for (&id, p) in &e.pieces {
            match p {
                Piece::Door(d) => match &d.to {
                    Action::Go { pack, .. } | Action::Exit { pack, .. } | Action::Warp { pack, .. } => list.push((*pack, Link::Door, format!("door {id}"))),
                    _ => {
                        unknown_way.insert(w.pack);
                    }
                },
                Piece::Event(ev) => {
                    for a in &ev.actions {
                        match a {
                            Action::Go { pack, .. } | Action::Exit { pack, .. } | Action::Warp { pack, .. } => list.push((*pack, Link::Trip, format!("event {id}"))),
                            Action::LandDoor { .. } => {
                                unknown_way.insert(w.pack);
                            }
                            _ => {}
                        }
                    }
                }
                Piece::Talk(t) => {
                    for a in t.nodes.values().flat_map(|n| &n.actions) {
                        match a {
                            Action::Go { pack, .. } | Action::Exit { pack, .. } | Action::Warp { pack, .. } => list.push((*pack, Link::Trip, format!("talk {id}"))),
                            Action::LandDoor { .. } => {
                                unknown_way.insert(w.pack);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(l) = &e.level {
            for (edge, to) in &l.joins {
                list.push((*to, Link::Join, format!("join {}", edge.word())));
            }
            // A copy that keeps the game's script: the land's own doors may lead anywhere.
            if l.base.is_some() && l.keep_script {
                unknown_way.insert(w.pack);
            }
        }
    }
    // The worlds in order: the start, then as the ways lead, then the rest as given.
    let start = scope.start.or_else(|| scope.worlds.first().map(|w| w.pack));
    map.start = start;
    let mut order: Vec<u32> = Vec::new();
    let mut queue: VecDeque<u32> = start.into_iter().collect();
    while let Some(w) = queue.pop_front() {
        if !have.contains_key(&w) || order.contains(&w) {
            continue;
        }
        order.push(w);
        for (to, ..) in ways.get(&w).map(Vec::as_slice).unwrap_or(&[]) {
            queue.push_back(*to);
        }
    }
    for w in &scope.worlds {
        if !order.contains(&w.pack) {
            order.push(w.pack);
        }
    }
    // An interior goes with the first outdoor world whose way leads into it.
    let interior = |w: u32| have.get(&w).and_then(|x| x.edits).and_then(|e| e.level.as_ref()).is_some_and(|l| l.interior);
    let outside_of = |w: u32| -> Option<u32> {
        if !interior(w) {
            return None;
        }
        order.iter().copied().find(|&o| o != w && !interior(o) && ways.get(&o).is_some_and(|l| l.iter().any(|(to, ..)| *to == w)))
    };
    // Interiors right after their outside world.
    let mut placed: Vec<u32> = Vec::new();
    for &w in &order {
        if outside_of(w).is_some() {
            continue;
        }
        placed.push(w);
        placed.extend(order.iter().copied().filter(|&i| outside_of(i) == Some(w)));
    }
    map.worlds = placed;
    let notes = scope.notes;
    for &w in &map.worlds {
        let world = have[&w];
        let mut detail = vec![format!("world {w}")];
        match world.edits.and_then(|e| e.level.as_ref()) {
            None if world.edits.is_none() => detail.push("a world of the game's".into()),
            Some(l) if l.base.is_some() => detail.push(format!("a copy of world {}{}", l.base.unwrap_or(0), if l.keep_script { ", the game's script kept" } else { "" })),
            _ => {}
        }
        if let Some(o) = outside_of(w) {
            detail.push(format!("an interior of world {o}"));
        }
        if let Some(n) = notes.and_then(|n| n.places.get(&w)) {
            detail.push(n.clone());
        }
        if !world.game.is_empty() {
            let reads: BTreeSet<u32> = world.game.iter().flat_map(|h| h.reads.iter().copied()).collect();
            let sets: BTreeSet<u32> = world.game.iter().flat_map(|h| h.sets.iter().copied()).collect();
            detail.push(format!("the game's script: {} hooks, reads {} flags, sets {}", world.game.len(), reads.len(), sets.len()));
        }
        map.nodes.push(Node {
            id: world_id(w),
            kind: Kind::World,
            world: Some(w),
            piece: None,
            step: None,
            label: if world.name.is_empty() { format!("World {w}") } else { world.name.clone() },
            detail,
            meaning: None,
            game: world.edits.is_none(),
            outside: outside_of(w),
            reached: None,
        });
    }
    // The ways between worlds.
    for &w in &map.worlds {
        for (to, kind, label) in ways.get(&w).map(Vec::as_slice).unwrap_or(&[]) {
            if have.contains_key(to) && *to != w {
                map.edges.push(Edge { from: world_id(w), to: world_id(*to), kind: *kind, label: label.clone() });
            }
        }
    }
    // The quests: their lines, and those only actions name.
    let mut quests: Vec<QuestOf> = Vec::new();
    for &w in &map.worlds {
        let Some(e) = have[&w].edits else { continue };
        for (&id, p) in &e.pieces {
            if let Piece::Quest(q) = p {
                if quests.iter().any(|x| x.name == q.name) {
                    continue;
                }
                quests.push(QuestOf { name: q.name.clone(), home: w, id: Some(id), steps: q.steps.iter().map(|(n, s)| (*n, s.world.unwrap_or(w), s.text.clone())).collect(), done_step: q.done_step() });
            }
        }
    }
    // The pieces that touch the story.
    let mut touchers: Vec<Toucher> = Vec::new();
    for &w in &map.worlds {
        let Some(e) = have[&w].edits else { continue };
        for (&id, p) in &e.pieces {
            let mut t = Touch::default();
            let (kind, label, detail) = match p {
                Piece::Event(ev) => {
                    ev.tests.iter().for_each(|x| t.test(x));
                    ev.actions.iter().for_each(|a| t.action(a, None));
                    let how = match ev.trigger {
                        Trigger::Area => match ev.shape {
                            Shape::Cylinder => "cylinder".to_string(),
                            _ => "box".to_string(),
                        },
                        _ => trigger_text(&ev.trigger),
                    };
                    // The piece a trigger names by its name too ("pickup 2" of the piece named Hay: "pickup Hay").
                    let piece = how.rsplit_once(' ').and_then(|(_, n)| n.parse::<u32>().ok()).and_then(|n| e.name(n)).map(str::to_string);
                    let named = piece.as_ref().map(|name| format!("{} {name}", how.rsplit_once(' ').map_or(how.as_str(), |x| x.0)));
                    let mut d = vec![piece.as_ref().map_or_else(|| how.clone(), |name| format!("{how} ({name})"))];
                    if !ev.tests.is_empty() {
                        d.push(format!("if {}", ev.tests.iter().map(test_text).collect::<Vec<_>>().join(" and ")));
                    }
                    if !ev.actions.is_empty() {
                        d.push(format!("do {}", ev.actions.iter().map(action_text).collect::<Vec<_>>().join("; ")));
                    }
                    (Kind::Event, e.name(id).map_or_else(|| format!("event {id}: {}", named.unwrap_or(how)), |n| format!("event {id} {n}")), d)
                }
                Piece::Talk(tk) => {
                    tk.tests.iter().for_each(|x| t.test(x));
                    for (n, node) in &tk.nodes {
                        t.shown(&node.text);
                        node.actions.iter().for_each(|a| t.action(a, Some(*n)));
                    }
                    let who = match &tk.who {
                        TalkWho::Added(c) => e.name(*c).map_or(format!("{c}"), str::to_string),
                        TalkWho::Town(name) => format!("{name} (the game's)"),
                    };
                    let mut d = vec![format!("talk to {who}")];
                    if !tk.tests.is_empty() {
                        d.push(format!("if {}", tk.tests.iter().map(test_text).collect::<Vec<_>>().join(" and ")));
                    }
                    for (n, node) in &tk.nodes {
                        let story: Vec<String> = node.actions.iter().filter(|a| matches!(a, Action::Flag { .. } | Action::Set { .. } | Action::Add { .. } | Action::Random { .. } | Action::Step { .. } | Action::Quest { .. } | Action::Done(_) | Action::Give { .. } | Action::Take { .. } | Action::Go { .. } | Action::Exit { .. } | Action::Warp { .. })).map(action_text).collect();
                        if !story.is_empty() {
                            d.push(format!("node {n} do {}", story.join("; ")));
                        }
                    }
                    (Kind::Talk, e.name(id).map_or(format!("talk {id} ({who})"), |n| format!("talk {id} {n}")), d)
                }
                Piece::Mode(m) => {
                    for (_, prize) in &m.prizes {
                        if let Prize::Flag(f) = prize {
                            t.flag_sets.push((*f, true, None));
                        }
                    }
                    (Kind::Mode, format!("mode {id}"), vec!["its prizes".to_string()])
                }
                _ => continue,
            };
            // Quests only these name (no quest line in the scope).
            for (name, ..) in t.quests.iter().chain(&t.done) {
                if !quests.iter().any(|q| &q.name == name) {
                    quests.push(QuestOf { name: name.clone(), home: w, id: None, steps: Vec::new(), done_step: 1 });
                }
            }
            for (name, ..) in &t.steps {
                if !quests.iter().any(|q| &q.name == name) {
                    quests.push(QuestOf { name: name.clone(), home: w, id: None, steps: Vec::new(), done_step: 1 });
                }
            }
            if !t.any() {
                continue;
            }
            let node = format!("{}:{w}:{id}", kind.word());
            map.nodes.push(Node { id: node.clone(), kind, world: Some(w), piece: Some(id), step: None, label, detail, meaning: None, game: false, outside: None, reached: None });
            touchers.push(Toucher { node, world: w, id, touch: t });
        }
    }
    // The quests' nodes and their steps.
    for q in &quests {
        let mut detail = vec![format!("in world {}", q.home)];
        if q.id.is_none() {
            detail.push("no quest line: only actions name it".into());
        }
        let reached = solved.and_then(|a| a.quests.iter().find(|x| x.name == q.name));
        map.nodes.push(Node {
            id: quest_id(&q.name),
            kind: Kind::Quest,
            world: Some(q.home),
            piece: q.id,
            step: None,
            label: q.name.clone(),
            detail,
            meaning: None,
            game: false,
            outside: None,
            reached: reached.map(|r| r.done),
        });
        let mut before = quest_id(&q.name);
        for (n, w, text) in &q.steps {
            map.nodes.push(Node {
                id: step_id(&q.name, *n),
                kind: Kind::Step,
                world: Some(*w),
                piece: q.id,
                step: Some(*n),
                label: format!("{n}. {text}"),
                detail: vec![format!("step {n} of {}", quote(&q.name))],
                meaning: None,
                game: false,
                outside: None,
                reached: reached.map(|r| r.reached.contains(n)),
            });
            map.edges.push(Edge { from: before.clone(), to: step_id(&q.name, *n), kind: Link::Next, label: String::new() });
            before = step_id(&q.name, *n);
        }
    }
    // Flags and values: who sets, clears and reads each.
    let mut flag_setters: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let mut flag_readers: BTreeMap<u32, Vec<(String, bool)>> = BTreeMap::new();
    let mut value_setters: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut value_readers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut flag_clearers: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for t in &touchers {
        for (f, on, _) in &t.touch.flag_sets {
            if *on {
                flag_setters.entry(*f).or_default().push(t.node.clone());
            } else {
                flag_clearers.entry(*f).or_default().push(t.node.clone());
            }
        }
        for (f, on) in &t.touch.flag_tests {
            flag_readers.entry(*f).or_default().push((t.node.clone(), *on));
        }
        for (v, ..) in &t.touch.value_sets {
            value_setters.entry(v.clone()).or_default().push(t.node.clone());
        }
        for v in &t.touch.value_reads {
            value_readers.entry(v.clone()).or_default().push(t.node.clone());
        }
    }
    // The quests' and steps' rewards that set flags.
    let mut reward_sets: Vec<(String, u32)> = Vec::new();
    for &w in &map.worlds {
        let Some(e) = have[&w].edits else { continue };
        for p in e.pieces.values() {
            if let Piece::Quest(q) = p {
                for prize in &q.rewards {
                    if let Prize::Flag(f) = prize {
                        reward_sets.push((quest_id(&q.name), *f));
                    }
                }
                for (n, s) in &q.steps {
                    for prize in &s.rewards {
                        if let Prize::Flag(f) = prize {
                            reward_sets.push((step_id(&q.name, *n), *f));
                        }
                    }
                }
            }
        }
    }
    for (node, f) in &reward_sets {
        flag_setters.entry(*f).or_default().push(node.clone());
    }
    // The flags the user's pieces use; the game's hooks that set or read them.
    let used: BTreeSet<u32> = flag_setters.keys().chain(flag_readers.keys()).chain(flag_clearers.keys()).copied().collect();
    let mut game_sets: BTreeSet<u32> = BTreeSet::new();
    let mut game_reads: BTreeSet<u32> = BTreeSet::new();
    for &w in &map.worlds {
        for h in &have[&w].game {
            if h.off {
                continue;
            }
            let touches: Vec<u32> = h.reads.iter().chain(&h.sets).chain(&h.clears).copied().filter(|f| used.contains(f)).collect();
            game_sets.extend(h.sets.iter().copied());
            game_reads.extend(h.reads.iter().copied());
            if touches.is_empty() {
                continue;
            }
            let node = format!("game:{w}:{}", h.name);
            map.nodes.push(Node { id: node.clone(), kind: Kind::Game, world: Some(w), piece: None, step: None, label: format!("{} (the game's)", h.name), detail: vec![h.does.clone()], meaning: None, game: true, outside: None, reached: None });
            for f in h.sets.iter().filter(|f| used.contains(f)) {
                map.edges.push(Edge { from: node.clone(), to: flag_id(*f), kind: Link::Sets, label: "on".into() });
            }
            for f in h.clears.iter().filter(|f| used.contains(f)) {
                map.edges.push(Edge { from: node.clone(), to: flag_id(*f), kind: Link::Clears, label: "off".into() });
            }
            for f in h.reads.iter().filter(|f| used.contains(f)) {
                map.edges.push(Edge { from: flag_id(*f), to: node.clone(), kind: Link::Reads, label: String::new() });
            }
        }
    }
    for &f in &used {
        let meaning = notes.and_then(|n| n.flag(f)).map(str::to_string).or_else(|| story(f).map(|s| format!("{s} (the game's story)")));
        let start = scope.flags.contains(&f);
        map.nodes.push(Node {
            id: flag_id(f),
            kind: Kind::Flag,
            world: None,
            piece: None,
            step: None,
            label: format!("flag {f}"),
            detail: if start { vec!["set at the campaign's start".into()] } else { Vec::new() },
            meaning,
            game: false,
            outside: None,
            reached: None,
        });
    }
    let values: BTreeSet<String> = value_setters.keys().chain(value_readers.keys()).cloned().collect();
    for v in &values {
        map.nodes.push(Node {
            id: value_id(v),
            kind: Kind::Value,
            world: None,
            piece: None,
            step: None,
            label: v.clone(),
            detail: if scope.values.contains(v) { vec!["set at the campaign's start".into()] } else { Vec::new() },
            meaning: notes.and_then(|n| n.value(v)).map(str::to_string),
            game: false,
            outside: None,
            reached: None,
        });
    }
    for (node, f) in &reward_sets {
        map.edges.push(Edge { from: node.clone(), to: flag_id(*f), kind: Link::Sets, label: "reward".into() });
    }
    for t in &touchers {
        let mut seen: BTreeSet<(String, Link)> = BTreeSet::new();
        for (f, on, _) in &t.touch.flag_sets {
            if seen.insert((flag_id(*f), if *on { Link::Sets } else { Link::Clears })) {
                map.edges.push(Edge { from: t.node.clone(), to: flag_id(*f), kind: if *on { Link::Sets } else { Link::Clears }, label: if *on { "on" } else { "off" }.into() });
            }
        }
        for (f, on) in &t.touch.flag_tests {
            if seen.insert((format!("{}<", flag_id(*f)), Link::Reads)) {
                map.edges.push(Edge { from: flag_id(*f), to: t.node.clone(), kind: Link::Reads, label: if *on { "on?" } else { "off?" }.into() });
            }
        }
        for (v, how, _) in &t.touch.value_sets {
            if seen.insert((value_id(v), Link::Sets)) {
                map.edges.push(Edge { from: t.node.clone(), to: value_id(v), kind: Link::Sets, label: how.clone() });
            }
        }
        for v in &t.touch.value_reads {
            if seen.insert((format!("{}<", value_id(v)), Link::Reads)) {
                map.edges.push(Edge { from: value_id(v), to: t.node.clone(), kind: Link::Reads, label: String::new() });
            }
        }
        // Trips from events and talks are the world's edges already.
        let _ = &t.touch.trips;
    }
    // What starts and moves each quest.
    let mut movers: BTreeMap<(String, u32), Vec<usize>> = BTreeMap::new();
    let mut starters: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for q in &quests {
        let numbers: Vec<u32> = q.steps.iter().map(|(n, ..)| *n).collect();
        let first = numbers.first().copied();
        for (k, t) in touchers.iter().enumerate() {
            let tc = &t.touch;
            let mut starts = false;
            let mut moved: Vec<u32> = Vec::new();
            for (_, to, _) in tc.steps.iter().filter(|(name, ..)| *name == q.name) {
                // From not started, `step Q next` starts it on its first step and `step Q N` on step N.
                if tc.holds_at(&q.name, 0, q.done_step) {
                    starts = true;
                }
                // Step n is moved on by `next` at it, or passed by `step Q M` (M past it) from it or a step before.
                for &n in &numbers {
                    let moves = match to {
                        None => tc.holds_at(&q.name, n, q.done_step),
                        Some(m) => *m > n && (0..=n).any(|at| tc.holds_at(&q.name, at, q.done_step)),
                    };
                    if moves && !moved.contains(&n) {
                        moved.push(n);
                    }
                }
            }
            if tc.quests.iter().any(|(name, _)| *name == q.name) && tc.holds_at(&q.name, 0, q.done_step) {
                starts = true;
            }
            if tc.done.iter().any(|(name, _)| *name == q.name) {
                for &n in &numbers {
                    if tc.holds_at(&q.name, n, q.done_step) && !moved.contains(&n) {
                        moved.push(n);
                    }
                }
            }
            if starts {
                starters.entry(q.name.clone()).or_default().push(k);
                map.edges.push(Edge { from: t.node.clone(), to: first.map_or(quest_id(&q.name), |n| step_id(&q.name, n)), kind: Link::Starts, label: String::new() });
            }
            moved.sort_unstable();
            if moved.len() > 1 && moved.len() == numbers.len() {
                map.edges.push(Edge { from: t.node.clone(), to: quest_id(&q.name), kind: Link::Moves, label: "at any step".into() });
            } else {
                for &n in &moved {
                    let label = match q.steps.iter().position(|(x, ..)| *x == n).and_then(|i| q.steps.get(i + 1)) {
                        Some((next, ..)) => format!("{n} to {next}"),
                        None => format!("{n} to done"),
                    };
                    map.edges.push(Edge { from: t.node.clone(), to: step_id(&q.name, n), kind: Link::Moves, label });
                }
            }
            for &n in &moved {
                movers.entry((q.name.clone(), n)).or_default().push(k);
            }
            // A piece that only tests the quest reads it: its step (`= N`), else the quest.
            if !starts && moved.is_empty() && tc.tests_quest(&q.name) {
                let at = numbers.iter().copied().find(|&n| tc.holds_at(&q.name, n, q.done_step));
                let only = numbers.iter().filter(|&&n| tc.holds_at(&q.name, n, q.done_step)).count() == 1;
                let from = match at {
                    Some(n) if only => step_id(&q.name, n),
                    _ => quest_id(&q.name),
                };
                map.edges.push(Edge { from, to: t.node.clone(), kind: Link::Reads, label: String::new() });
            }
        }
    }
    // --- The problems ---------------------------------------------------------------------------------------------------
    let toucher = |node: &str| touchers.iter().find(|t| t.node == node);
    // A flag tested on that nothing sets.
    for (&f, readers) in &flag_readers {
        let on_readers: Vec<&String> = readers.iter().filter(|(_, on)| *on).map(|(n, _)| n).collect();
        if on_readers.is_empty() || flag_setters.contains_key(&f) || scope.flags.contains(&f) || game_sets.contains(&f) {
            continue;
        }
        let ours = story(f);
        let reader = on_readers[0];
        let r = toucher(reader);
        let (ops, which) = match r.and_then(|r| before_piece(r, &quests, &touchers, &movers, &starters)) {
            Some((k, node)) => {
                let t = &touchers[k];
                (vec![FixOp::AddAction { world: t.world, id: t.id, node, action: format!("flag {f} on") }], format!(" (the operation adds it to {} in world {}, which comes just before)", piece_words(&t.node, t.id, node), t.world))
            }
            None => (Vec::new(), String::new()),
        };
        let mut message = format!("flag {f} is tested on by {} but nothing in these worlds sets it, so {} never happens", and_list(on_readers.iter().map(|n| piece_name(n))), if on_readers.len() == 1 { "it" } else { "they" });
        if let Some(s) = ours {
            message.push_str(&format!(" (it is the game's own story flag \"{s}\": a campaign of your worlds starts with it clear)"));
        }
        map.problems.push(Problem {
            kind: "unset",
            node: flag_id(f),
            world: r.map(|r| r.world),
            piece: r.map(|r| r.id),
            error: true,
            message,
            fix: format!("set it where it should happen first: the action `flag {f} on` in the event or talk that comes before{which}; or a `flag {f} on` line in the campaign to start with it set; or take the test away"),
            ops,
        });
    }
    for (v, readers) in &value_readers {
        if value_setters.contains_key(v) || scope.values.contains(v) {
            continue;
        }
        let r = toucher(&readers[0]);
        map.problems.push(Problem {
            kind: "unset",
            node: value_id(v),
            world: r.map(|r| r.world),
            piece: r.map(|r| r.id),
            error: false,
            message: format!("value {v} is read by {} but nothing in these worlds sets it: it stays 0", and_list(readers.iter().map(|n| piece_name(n)))),
            fix: format!("set it (`set {v} N`, `add {v} N`) in the event or talk where it should change, or a `value {v} N` line in the campaign"),
            ops: Vec::new(),
        });
    }
    // A flag set that nothing reads.
    for (&f, setters) in &flag_setters {
        if flag_readers.contains_key(&f) || game_reads.contains(&f) || story(f).is_some() {
            continue;
        }
        let first = toucher(&setters[0]);
        map.problems.push(Problem {
            kind: "unread",
            node: flag_id(f),
            world: first.map(|t| t.world),
            piece: first.map(|t| t.id),
            error: false,
            message: format!("flag {f} is set by {} but nothing in these worlds tests it", and_list(setters.iter().map(|n| piece_name(n)))),
            fix: format!("test it where it should matter (`if flag {f} on` on the event or talk it opens), or take the action away if nothing needs it"),
            ops: Vec::new(),
        });
    }
    for (v, setters) in &value_setters {
        if value_readers.contains_key(v) {
            continue;
        }
        let first = toucher(&setters[0]);
        map.problems.push(Problem {
            kind: "unread",
            node: value_id(v),
            world: first.map(|t| t.world),
            piece: first.map(|t| t.id),
            error: false,
            message: format!("value {v} is set by {} but nothing in these worlds tests or shows it", and_list(setters.iter().map(|n| piece_name(n)))),
            fix: format!("test it (`if value {v} >= N`) or show it (`{{{v}}}` in a text, a `counter {v}`), or take the action away"),
            ops: Vec::new(),
        });
    }
    // The quests' starts, steps that nothing moves, and steps whose world can't be reached from the step before.
    let reach = |from: u32, to: u32| -> Option<bool> {
        if from == to {
            return Some(true);
        }
        let mut seen: BTreeSet<u32> = [from].into();
        let mut queue: VecDeque<u32> = [from].into();
        let mut unsure = false;
        while let Some(w) = queue.pop_front() {
            if seen.len() > MOST_WORLDS {
                return None;
            }
            match ways.get(&w) {
                None => {
                    unsure = true;
                    continue;
                }
                Some(list) => {
                    if unknown_way.contains(&w) {
                        unsure = true;
                    }
                    for (x, ..) in list {
                        if *x == to {
                            return Some(true);
                        }
                        if seen.insert(*x) {
                            queue.push_back(*x);
                        }
                    }
                }
            }
        }
        if unsure { None } else { Some(false) }
    };
    for q in &quests {
        let starts = starters.get(&q.name).cloned().unwrap_or_default();
        if starts.is_empty() && q.id.is_some() {
            map.problems.push(Problem {
                kind: "unstarted",
                node: quest_id(&q.name),
                world: Some(q.home),
                piece: q.id,
                error: true,
                message: format!("nothing starts quest {}: no talk or event does `step {} {}` (or `step ... next`) while it hasn't started", quote(&q.name), quote(&q.name), q.steps.first().map_or(1, |s| s.0)),
                fix: format!("give it a giver: a talk whose node does `step {} {}` with the test `quest {} new` (`--level-quest` writes one)", quote(&q.name), q.steps.first().map_or(1, |s| s.0), quote(&q.name)),
                ops: Vec::new(),
            });
        }
        let mut from: Vec<u32> = starts.iter().map(|&k| touchers[k].world).collect();
        if from.is_empty() {
            from.push(q.home);
        }
        from.sort_unstable();
        from.dedup();
        let mut flagged_before = false;
        for (i, (n, w, _)) in q.steps.iter().enumerate() {
            let node = step_id(&q.name, *n);
            let mut flagged = false;
            // Its world from the world (or any of the worlds) the hero is in when it begins.
            let ways_to: Vec<Option<bool>> = from.iter().map(|&f| reach(f, *w)).collect();
            if !ways_to.is_empty() && ways_to.iter().all(|r| *r == Some(false)) {
                let f = from[0];
                let at = have.get(&f).and_then(|x| x.edits).and_then(|e| e.start).map_or([0.0; 3], |s| s.at);
                let spot = [at[0], at[1], at[2] + 6.0];
                let line = format!("door _ go {w} 0 at {} {} {} size 3 4 1", num(spot[0]), num(spot[1]), num(spot[2]));
                map.problems.push(Problem {
                    kind: "unreachable",
                    node: node.clone(),
                    world: Some(*w),
                    piece: q.id,
                    error: true,
                    message: format!(
                        "step {n} of {} is done in world {w}, but no door, trip or join leads there from world {}{}",
                        quote(&q.name),
                        and_list(from.iter().map(|x| x.to_string())),
                        if i == 0 { " where the quest starts".to_string() } else { format!(" where step {} is done", q.steps[i - 1].0) }
                    ),
                    fix: format!("put a way from world {f} toward world {w}: a door (the operation adds `{line}`: a door by world {f}'s start that goes to world {w}'s start; move it where it belongs), a trip in an event, or a join; or move the step into a world that is reached"),
                    ops: vec![FixOp::AddLine { world: f, line }],
                });
                flagged = true;
            }
            if !movers.contains_key(&(q.name.clone(), *n)) {
                map.problems.push(Problem {
                    kind: "unmoved",
                    node: node.clone(),
                    world: Some(*w),
                    piece: q.id,
                    error: true,
                    message: format!("nothing moves step {n} of {} on: no event or talk in these worlds does `step {} next` while it is at step {n}, so the quest stops there", quote(&q.name), quote(&q.name)),
                    fix: format!("give the step its doing in world {w}: an event (a pickup, a defeat, an area) or a talk with the test `step {} = {n}` and the action `step {} next`", quote(&q.name), quote(&q.name)),
                    ops: Vec::new(),
                });
                flagged = true;
            }
            // The solver found no way to the step, and nothing above says why.
            if let Some(false) = map.nodes.iter().find(|x| x.id == node).and_then(|x| x.reached) {
                if !flagged && !flagged_before {
                    let finding = solved.and_then(|a| a.findings.iter().find(|x| x.kind == "step" && x.message.contains(&q.name)));
                    map.problems.push(Problem {
                        kind: "unreached",
                        node: node.clone(),
                        world: Some(*w),
                        piece: q.id,
                        error: true,
                        message: finding.map_or(format!("the solver finds no way to step {n} of {} from the start", quote(&q.name)), |x| x.message.clone()),
                        fix: finding.map_or("see `--level-solve` on these worlds for the way it takes and where it stops".to_string(), |x| x.fix.clone()),
                        ops: Vec::new(),
                    });
                    flagged = true;
                }
            }
            flagged_before |= flagged;
            from = vec![*w];
        }
    }
    map
}

/// A number as a level line writes it.
fn num(x: f32) -> String {
    let r = (x * 100.0).round() / 100.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{r}") }
}

/// "A, B and C".
fn and_list(items: impl IntoIterator<Item = String>) -> String {
    let v: Vec<String> = items.into_iter().collect();
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

/// A piece's node as words: "event 4 in world 91001".
fn piece_name(node: &str) -> String {
    let mut it = node.splitn(3, ':');
    match (it.next(), it.next(), it.next()) {
        (Some(kind), Some(w), Some(id)) => format!("{kind} {id} in world {w}"),
        _ => node.to_string(),
    }
}

fn piece_words(node: &str, id: u32, talk_node: Option<u32>) -> String {
    let kind = node.split(':').next().unwrap_or("piece");
    match talk_node {
        Some(n) => format!("{kind} {id}'s node {n}"),
        None => format!("{kind} {id}"),
    }
}

/// The piece that comes just before `r` in the story, to set a flag it tests: for a piece testing a quest's step N
/// (N past the first), what moves the step before on; for one testing its first step (or that it is under way), what
/// starts it. The toucher and, for a talk, its node that does it.
fn before_piece(r: &Toucher, quests: &[QuestOf], touchers: &[Toucher], movers: &BTreeMap<(String, u32), Vec<usize>>, starters: &BTreeMap<String, Vec<usize>>) -> Option<(usize, Option<u32>)> {
    for q in quests {
        if !r.touch.tests_quest(&q.name) {
            continue;
        }
        let numbers: Vec<u32> = q.steps.iter().map(|(n, ..)| *n).collect();
        let Some(i) = numbers.iter().position(|&n| r.touch.holds_at(&q.name, n, q.done_step)) else { continue };
        let pick = if i == 0 { starters.get(&q.name).and_then(|v| v.first()) } else { movers.get(&(q.name.clone(), numbers[i - 1])).and_then(|v| v.first()) };
        if let Some(&k) = pick {
            if touchers[k].node == r.node {
                continue;
            }
            // A talk's: the node that does the quest's action.
            let t = &touchers[k].touch;
            let node = t.steps.iter().filter(|(name, ..)| *name == q.name).map(|(_, _, at)| *at)
                .chain(t.quests.iter().filter(|(name, _)| *name == q.name).map(|(_, at)| *at))
                .chain(t.done.iter().filter(|(name, _)| *name == q.name).map(|(_, at)| *at))
                .next()
                .flatten();
            return Some((k, node));
        }
    }
    None
}

impl Map {
    /// The map narrowed to one quest (`quest`: its name) or one flag or value (`flag`: its number, or the value's
    /// name): that node and its steps, what starts, moves, sets or reads them, the flags and values those use and what
    /// sets and reads those, and the worlds they are in. Its problems are those of what is kept.
    pub fn narrow(&self, quest: Option<&str>, flag: Option<&str>) -> Map {
        if quest.is_none() && flag.is_none() {
            return self.clone();
        }
        let mut keep: BTreeSet<String> = BTreeSet::new();
        let touching = |set: &BTreeSet<String>| -> BTreeSet<String> {
            self.edges.iter().filter(|e| !matches!(e.kind, Link::Door | Link::Trip | Link::Join)).flat_map(|e| {
                if set.contains(&e.from) {
                    Some(e.to.clone())
                } else if set.contains(&e.to) {
                    Some(e.from.clone())
                } else {
                    None
                }
            }).collect()
        };
        let is_story = |id: &str| id.starts_with("flag:") || id.starts_with("value:");
        if let Some(q) = quest {
            let core: BTreeSet<String> = self.nodes.iter().filter(|n| n.id == quest_id(q) || (n.kind == Kind::Step && n.id.starts_with(&format!("step:{q}:")))).map(|n| n.id.clone()).collect();
            keep.extend(core.iter().cloned());
            let pieces: BTreeSet<String> = touching(&core).into_iter().filter(|id| !is_story(id) && !id.starts_with("quest:") && !id.starts_with("step:")).collect();
            keep.extend(pieces.iter().cloned());
            let story: BTreeSet<String> = touching(&pieces).into_iter().filter(|id| is_story(id)).collect();
            keep.extend(story.iter().cloned());
            keep.extend(touching(&story).into_iter().filter(|id| !is_story(id) && !id.starts_with("quest:") && !id.starts_with("step:")));
        }
        if let Some(f) = flag {
            let id = if f.chars().all(|c| c.is_ascii_digit()) { format!("flag:{f}") } else { value_id(f) };
            let core: BTreeSet<String> = [id].into();
            keep.extend(core.iter().cloned());
            let pieces: BTreeSet<String> = touching(&core).into_iter().filter(|id| !is_story(id)).collect();
            keep.extend(pieces.iter().cloned());
            // The steps (and quests) those pieces start, move or read.
            keep.extend(touching(&pieces).into_iter().filter(|id| id.starts_with("step:") || id.starts_with("quest:")));
        }
        let worlds: BTreeSet<u32> = self.nodes.iter().filter(|n| keep.contains(&n.id)).filter_map(|n| n.world).collect();
        let mut out = Map { worlds: self.worlds.iter().copied().filter(|w| worlds.contains(w)).collect(), start: self.start, ..Map::default() };
        for w in &out.worlds {
            keep.insert(world_id(*w));
        }
        out.nodes = self.nodes.iter().filter(|n| keep.contains(&n.id)).cloned().collect();
        out.edges = self.edges.iter().filter(|e| keep.contains(&e.from) && keep.contains(&e.to)).cloned().collect();
        out.problems = self.problems.iter().filter(|p| keep.contains(&p.node)).cloned().collect();
        out
    }

    /// The node with this id.
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// The map in words, a line each: the worlds and their ways, each quest's steps, the flags and values with their
    /// setters and readers, then the problems.
    pub fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        let name = |id: &str| self.node(id).map_or(id.to_string(), |n| n.label.clone());
        for w in &self.worlds {
            let Some(n) = self.node(&world_id(*w)) else { continue };
            let ways: Vec<String> = self.edges.iter().filter(|e| e.from == n.id && matches!(e.kind, Link::Door | Link::Trip | Link::Join)).map(|e| format!("{} to {}", e.label, name(&e.to))).collect();
            out.push(format!("World {w} {}{}: {}", n.label, n.outside.map_or(String::new(), |o| format!(" (inside {o})")), if ways.is_empty() { "no ways out".to_string() } else { ways.join(", ") }));
        }
        for n in self.nodes.iter().filter(|n| n.kind == Kind::Quest) {
            let steps: Vec<String> = self.nodes.iter().filter(|s| s.kind == Kind::Step && s.id.starts_with(&format!("step:{}:", n.label))).map(|s| format!("{} (world {})", s.label, s.world.unwrap_or(0))).collect();
            let starts: Vec<String> = self.edges.iter().filter(|e| e.kind == Link::Starts && (e.to == n.id || e.to.starts_with(&format!("step:{}:", n.label)))).map(|e| piece_name(&e.from)).collect();
            out.push(format!("Quest {} started by {}: {}", quote(&n.label), if starts.is_empty() { "nothing".to_string() } else { and_list(starts) }, steps.join("; ")));
        }
        for n in self.nodes.iter().filter(|n| matches!(n.kind, Kind::Flag | Kind::Value)) {
            let set: Vec<String> = self.edges.iter().filter(|e| e.to == n.id && matches!(e.kind, Link::Sets | Link::Clears)).map(|e| format!("{} ({})", piece_name(&e.from), e.label)).collect();
            let read: Vec<String> = self.edges.iter().filter(|e| e.from == n.id && e.kind == Link::Reads).map(|e| piece_name(&e.to)).collect();
            out.push(format!(
                "{}{}: set by {}; read by {}",
                n.label.clone() + if n.kind == Kind::Value { " (value)" } else { "" },
                n.meaning.as_ref().map_or(String::new(), |m| format!(" ({m})")),
                if set.is_empty() { "nothing".to_string() } else { set.join(", ") },
                if read.is_empty() { "nothing".to_string() } else { and_list(read) }
            ));
        }
        for p in &self.problems {
            out.push(format!("{}: {} Fix: {}", if p.error { "Error" } else { "Warning" }, p.message, p.fix));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A village, a farm and a wood (synthetic numbers, as quest_span's tests have them) with a quest across them: the
    // mayor gives it, the hay is picked up on the farm, the wolf defeated in the wood, the hay brought back.
    const VILLAGE: &str = "neo-rs level 1\nname \"Village\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 character 914 0 at 4 0 8\nname 2 \"Mayor\"\ndoor 3 go 91001 1 touch at 20 0 0 size 2 4 6\ndoor 4 go 91002 1 touch at -20 0 0 size 2 4 6\nquest 5 \"The mayor's hay\" about \"Hay\" at 4 2 8\nstep 5 1 \"Fetch the hay\" in 91001 marker 2\nstep 5 2 \"Chase the wolf\" in 91002 marker 2\nstep 5 3 \"Bring the hay\" marker 2\ntalk 6 2 at 4 2.5 8 if quest \"The mayor's hay\" new\nnode 6 1 \"Mayor\" \"Fetch me hay?\" do step \"The mayor's hay\" 1\ntalk 7 2 at 4 2.5 8 if item 153 >= 1 and step \"The mayor's hay\" = 3\nnode 7 1 \"Mayor\" \"Thank you!\" do take 153 1; step \"The mayor's hay\" next\n";
    const FARM: &str = "neo-rs level 1\nname \"Farm\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 item 153 at 6 0 6\nname 2 \"Hay\"\ndoor 3 go 91000 1 touch at -20 0 0 size 2 4 6\nevent 4 pickup 2 at 6 0 6 if step \"The mayor's hay\" = 1 do step \"The mayor's hay\" next\n";
    const WOOD: &str = "neo-rs level 1\nname \"Wood\"\nstart at 0 0 0\npoint 1 at 0 0 4\nadd 2 character 700 1 at 0 0 20\nname 2 \"Wolf\"\ndoor 3 go 91000 1 touch at 20 0 0 size 2 4 6\nevent 4 defeat 2 at 0 0 20 if step \"The mayor's hay\" = 2 do step \"The mayor's hay\" next\n";

    fn parse(texts: &[(u32, &str)]) -> Vec<(u32, Edits)> {
        texts
            .iter()
            .map(|(w, t)| {
                let (e, bad) = Edits::parse(t);
                assert!(bad.is_empty(), "{w}: {bad:?}");
                (*w, e)
            })
            .collect()
    }

    fn scope<'a>(levels: &'a [(u32, Edits)], start: Option<u32>) -> Scope<'a> {
        Scope {
            worlds: levels.iter().map(|(w, e)| World { pack: *w, name: e.level.as_ref().map(|l| l.name.clone()).unwrap_or_default(), edits: Some(e), game: Vec::new() }).collect(),
            start,
            ..Scope::default()
        }
    }

    fn no_story(_: u32) -> Option<String> {
        None
    }

    fn kinds(m: &Map, kind: Link) -> Vec<(String, String)> {
        m.edges.iter().filter(|e| e.kind == kind).map(|e| (e.from.clone(), e.to.clone())).collect()
    }

    #[test]
    fn a_quest_across_three_worlds_has_its_nodes_and_edges() {
        let levels = parse(&[(91000, VILLAGE), (91001, FARM), (91002, WOOD)]);
        let m = build(&scope(&levels, Some(91000)), &no_story, None);
        assert_eq!(m.worlds, vec![91000, 91001, 91002]);
        let ids: Vec<&str> = m.nodes.iter().map(|n| n.id.as_str()).collect();
        for want in ["world:91000", "world:91001", "world:91002", "quest:The mayor's hay", "step:The mayor's hay:1", "step:The mayor's hay:2", "step:The mayor's hay:3", "talk:91000:6", "talk:91000:7", "event:91001:4", "event:91002:4"] {
            assert!(ids.contains(&want), "no {want} in {ids:?}");
        }
        // Each step in the world it is done in.
        assert_eq!(m.node("step:The mayor's hay:2").and_then(|n| n.world), Some(91002));
        assert_eq!(m.node("step:The mayor's hay:3").and_then(|n| n.world), Some(91000));
        // The event's lines in short.
        // The event's lines in short, the piece its trigger names by its name too.
        assert_eq!(m.node("event:91001:4").unwrap().detail, vec!["pickup 2 (Hay)".to_string(), "if step \"The mayor's hay\" = 1".into(), "do step \"The mayor's hay\" next".into()]);
        assert_eq!(m.node("event:91001:4").unwrap().label, "event 4: pickup Hay");
        // The doors between the worlds.
        assert_eq!(kinds(&m, Link::Door), vec![("world:91000".into(), "world:91001".into()), ("world:91000".into(), "world:91002".into()), ("world:91001".into(), "world:91000".into()), ("world:91002".into(), "world:91000".into())]);
        // The quest to its first step, each step to the next.
        assert_eq!(kinds(&m, Link::Next).len(), 3);
        // The mayor's first talk starts it; each piece moves its step.
        assert_eq!(kinds(&m, Link::Starts), vec![("talk:91000:6".into(), "step:The mayor's hay:1".into())]);
        assert_eq!(kinds(&m, Link::Moves), vec![("talk:91000:7".into(), "step:The mayor's hay:3".into()), ("event:91001:4".into(), "step:The mayor's hay:1".into()), ("event:91002:4".into(), "step:The mayor's hay:2".into())]);
        assert!(m.problems.is_empty(), "{:?}", m.problems);
    }

    #[test]
    fn a_flag_read_and_never_set_and_one_set_and_never_read_are_problems_with_fixes() {
        // The wood's event tests flag 300, which nothing sets; the farm's sets flag 301, which nothing reads.
        let wood = format!("{WOOD}event 5 box at 0 0 10 size 4 4 4 if step \"The mayor's hay\" = 2 and flag 300 on do text \"The wolf is gone\"\n");
        let farm = format!("{FARM}event 5 enter do flag 301 on\n");
        let levels = parse(&[(91000, VILLAGE), (91001, &farm), (91002, &wood)]);
        let notes = Notes::read("# Notes\n\n## Flags and values\n\n- flag 300 \"the wolf ran off\"\n");
        let mut s = scope(&levels, Some(91000));
        s.notes = Some(&notes);
        let m = build(&s, &no_story, None);
        assert_eq!(m.node("flag:300").and_then(|n| n.meaning.clone()), Some("the wolf ran off".into()));
        assert!(kinds(&m, Link::Reads).contains(&("flag:300".into(), "event:91002:5".into())));
        assert!(kinds(&m, Link::Sets).contains(&("event:91001:5".into(), "flag:301".into())));
        let unset = m.problems.iter().find(|p| p.kind == "unset").expect("unset");
        assert_eq!((unset.node.as_str(), unset.world, unset.piece, unset.error), ("flag:300", Some(91002), Some(5), true));
        // The fix: set it on in what moves step 1 on (the farm's pickup), which comes just before step 2.
        assert_eq!(unset.ops, vec![FixOp::AddAction { world: 91001, id: 4, node: None, action: "flag 300 on".into() }]);
        let unread = m.problems.iter().find(|p| p.kind == "unread").expect("unread");
        assert_eq!((unread.node.as_str(), unread.error), ("flag:301", false));
        assert_eq!(m.problems.len(), 2, "{:?}", m.problems);
        // The fix made: no unset flag.
        let farm2 = farm.replace("do step \"The mayor's hay\" next", "do step \"The mayor's hay\" next; flag 300 on");
        let levels = parse(&[(91000, VILLAGE), (91001, &farm2), (91002, &wood)]);
        let m = build(&scope(&levels, Some(91000)), &no_story, None);
        assert!(m.problems.iter().all(|p| p.kind != "unset"), "{:?}", m.problems);
        // A flag of the game's own story that is set is read by the game's story: not unread. One a campaign starts
        // with set is not unset.
        let mut s = scope(&levels, Some(91000));
        s.flags = vec![300];
        let story = |f: u32| (f == 301).then(|| "Met the mayor".to_string());
        let m = build(&s, &story, None);
        assert!(m.problems.is_empty(), "{:?}", m.problems);
        assert_eq!(m.node("flag:301").and_then(|n| n.meaning.clone()), Some("Met the mayor (the game's story)".into()));
    }

    #[test]
    fn a_step_in_a_world_no_way_leads_to_is_unreachable_and_the_door_fixes_it() {
        // A fourth step in a mill no door leads to (the mill's own door goes back to the village).
        let village = VILLAGE.replace("step 5 3 \"Bring the hay\" marker 2\n", "step 5 3 \"Bring the hay\" marker 2\nstep 5 4 \"Visit the mill\" in 91003\n");
        let mill = "neo-rs level 1\nname \"Mill\"\nstart at 0 0 0\ndoor 3 go 91000 1 touch at 20 0 0 size 2 4 6\nevent 4 box at 0 0 0 size 4 4 4 if step \"The mayor's hay\" = 4 do step \"The mayor's hay\" next\n";
        let levels = parse(&[(91000, &village), (91001, FARM), (91002, WOOD), (91003, mill)]);
        let m = build(&scope(&levels, Some(91000)), &no_story, None);
        assert_eq!(m.problems.len(), 1, "{:?}", m.problems);
        let p = &m.problems[0];
        assert_eq!((p.kind, p.node.as_str(), p.world), ("unreachable", "step:The mayor's hay:4", Some(91003)));
        assert_eq!(p.ops, vec![FixOp::AddLine { world: 91000, line: "door _ go 91003 0 at 0 0 6 size 3 4 1".into() }]);
        // The door put in: reached.
        let village2 = format!("{village}door 8 go 91003 0 at 0 0 6 size 3 4 1\n");
        let levels = parse(&[(91000, &village2), (91001, FARM), (91002, WOOD), (91003, mill)]);
        let m = build(&scope(&levels, Some(91000)), &no_story, None);
        assert!(m.problems.is_empty(), "{:?}", m.problems);
        assert_eq!(m.worlds, vec![91000, 91001, 91002, 91003]);
        // A world with no level (one of the game's) on the way: it can't be told, so no problem.
        let farm_out = FARM.replace("go 91000 1", "go 30000 1");
        let levels = parse(&[(91000, VILLAGE), (91001, &farm_out), (91002, WOOD)]);
        let mut s = scope(&levels, Some(91000));
        s.worlds.push(World { pack: 30000, name: "Somewhere".into(), edits: None, game: Vec::new() });
        let m = build(&s, &no_story, None);
        assert!(m.problems.iter().all(|p| p.kind != "unreachable"), "{:?}", m.problems);
    }

    #[test]
    fn a_step_nothing_moves_and_a_quest_nothing_starts_are_problems() {
        // The wood's event gone: nothing moves step 2. The giver's talk gone too: nothing starts it.
        let wood = WOOD.replace("event 4 defeat 2 at 0 0 20 if step \"The mayor's hay\" = 2 do step \"The mayor's hay\" next\n", "");
        let village = VILLAGE.replace("talk 6 2 at 4 2.5 8 if quest \"The mayor's hay\" new\nnode 6 1 \"Mayor\" \"Fetch me hay?\" do step \"The mayor's hay\" 1\n", "");
        let levels = parse(&[(91000, &village), (91001, FARM), (91002, &wood)]);
        let m = build(&scope(&levels, Some(91000)), &no_story, None);
        let kinds: Vec<(&str, &str)> = m.problems.iter().map(|p| (p.kind, p.node.as_str())).collect();
        assert_eq!(kinds, vec![("unstarted", "quest:The mayor's hay"), ("unmoved", "step:The mayor's hay:2")]);
    }

    #[test]
    fn the_game_s_hooks_set_flags_and_interiors_go_with_their_outside() {
        // The village tests flag 136, which the game's own script of a disc world in the campaign sets.
        let village = format!("{VILLAGE}event 9 box at 0 0 0 size 2 2 2 if flag 136 on do text \"The gate is open\"\ndoor 10 go 91004 0 at 5 0 5 size 3 4 1\n");
        let house = "neo-rs level 1\nname \"House\"\ninterior\nstart at 0 0 0\ndoor 3 go 91000 0 at 0 0 -3 size 3 4 1\n";
        let levels = parse(&[(91000, &village), (91001, FARM), (91002, WOOD), (91004, house)]);
        let mut s = scope(&levels, Some(91000));
        s.worlds.push(World { pack: 30000, name: "Disc world".into(), edits: None, game: vec![GameHook { name: "trigger 2".into(), does: "opens the gate".into(), reads: vec![], sets: vec![136, 140], clears: vec![], off: false }] });
        let m = build(&s, &no_story, None);
        assert!(m.problems.is_empty(), "{:?}", m.problems);
        assert!(m.node("game:30000:trigger 2").is_some_and(|n| n.game));
        assert!(kinds(&m, Link::Sets).contains(&("game:30000:trigger 2".into(), "flag:136".into())));
        // Flag 140 isn't the user's: not on the map.
        assert!(m.node("flag:140").is_none());
        // The house right after the village, inside it.
        assert_eq!(m.worlds[..2], [91000, 91004]);
        assert_eq!(m.node("world:91004").and_then(|n| n.outside), Some(91000));
    }

    #[test]
    fn narrowed_to_a_quest_or_a_flag() {
        let wood = format!("{WOOD}event 5 box at 0 0 10 size 4 4 4 if step \"The mayor's hay\" = 2 and flag 300 on do text \"The wolf is gone\"\n");
        let farm = format!("{FARM}event 5 enter do flag 301 on\n");
        let levels = parse(&[(91000, VILLAGE), (91001, &farm), (91002, &wood)]);
        let m = build(&scope(&levels, Some(91000)), &no_story, None);
        let q = m.narrow(Some("The mayor's hay"), None);
        assert!(q.node("flag:300").is_some() && q.node("event:91002:5").is_some());
        // Flag 301 is set by a piece that has nothing to do with the quest.
        assert!(q.node("flag:301").is_none() && q.node("event:91001:5").is_none());
        let f = m.narrow(None, Some("301"));
        assert_eq!(f.nodes.iter().filter(|n| n.kind != Kind::World).map(|n| n.id.as_str()).collect::<Vec<_>>(), vec!["event:91001:5", "flag:301"]);
        assert_eq!(f.worlds, vec![91001]);
        assert_eq!(f.problems.iter().map(|p| p.kind).collect::<Vec<_>>(), vec!["unread"]);
    }
}
