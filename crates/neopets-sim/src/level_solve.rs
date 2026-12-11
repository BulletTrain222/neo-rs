//! Can it be finished? (docs/EDITOR-ROADMAP.md part 73; this build's own): a search over what a world's quests,
//! events, conversations and pieces can do, from the start, that says whether every quest can be finished and how, or
//! the first step that can't be reached and why, and what would put it right.
//!
//! The search keeps an abstract state: the story flags and the values the levels test, the items they ask for, the
//! hero's NeoPoints (when something is priced or tested), each quest's step, and what each piece that matters has done
//! (shown or hidden, picked up, opened, broken, dug, defeated, bought, a spawner's waves, an event or conversation had).
//! Its moves are what the hero can set off: talking to a character (each way through its conversation's choices),
//! walking into an event's area, picking up, buying, opening, breaking, digging, defeating, clearing a wave, a boss
//! fight or a minigame won or lost, a timer running out, a door, and saving and loading the game (a new visit). A move
//! runs the events it sets off as the game runs them (play/quests.rs): chosen against the state before them, run in id
//! order, then the `when` events whose tests have come true, until nothing more runs. Tests the search can't follow
//! (chance, health, nearness, time, ...) are taken as able to come true, and an `if` on one is tried both ways. Values,
//! item counts and NeoPoints are counted within bounds worked out from the numbers the levels use.
//!
//! Where the hero can go is the atlas's to say (`Atlas::unreached`, from part 74's map in the app): a piece he can't
//! get to sets nothing off, and a step that waits on one says which and how to put it right. With no map every place
//! is taken as reached. The search stops at a bound of states looked at and says so.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use crate::campaign::{Campaign, USER_WORLDS};
use crate::level_edit::{self as le, Action, Edits, Event, GameKind, NodeNext, Once, Piece, Prize, QuestIs, Reward, Speaker, Talk, TalkWho, Test, Thing, Trigger, UserQuest};

/// The most states `--level-solve` looks at, and `--level-check`.
pub const MOST: usize = 100_000;
pub const MOST_CHECK: usize = 20_000;
/// The most extra ways an `if` the search can't decide may split one move.
const SPLITS: usize = 16;
/// The most rounds of events one move may set off (each round the events the last one's actions set off).
const ROUNDS: usize = 32;
/// The most ways through one conversation.
const PATHS: usize = 32;
/// The most times a `repeat` block is run over.
const REPEATS: u32 = 16;
/// How far past the numbers a level uses a value or a count is still told apart.
const SPAN: i64 = 256;
const MONEY_MOST: i64 = 100_000;
/// A trip to a world the search doesn't know (a land's own door).
const OUTSIDE: u32 = u32::MAX;
const NONE: u32 = u32::MAX;

/// What the search may ask about the game and the other worlds (the app answers from the disc's catalogue and the
/// level files; `NoAtlas` knows nothing).
pub trait Atlas {
    /// A world's level file (a user's world, or an edited disc world), by its pack.
    fn level(&self, _pack: u32) -> Option<String> {
        None
    }
    /// Whether a world of the disc is there (None: not known).
    fn world(&self, _pack: u32) -> Option<bool> {
        None
    }
    /// A disc world's entry records (None: not known).
    fn entries(&self, _pack: u32) -> Option<BTreeSet<u32>> {
        None
    }
    /// Whether a disc world's land has door `door` (None: not known).
    fn land_door(&self, _pack: u32, _door: u32) -> Option<bool> {
        None
    }
    /// Whether a disc character record is an enemy (None: not known; the piece's own words then tell).
    fn enemy(&self, _region: u32, _record: u32) -> Option<bool> {
        None
    }
    /// What a story flag means in the game's own story, if it is one of the game's.
    fn story_flag(&self, _flag: u32) -> Option<String> {
        None
    }
    /// A disc character record's name, to call an added character that has no name of its own by.
    fn character(&self, _region: u32, _record: u32) -> Option<String> {
        None
    }
    /// Why the hero can't get to piece `id` of world `pack`, and what would put it right (None: he can, or nobody has
    /// worked it out). The app answers it from part 74's map of where the hero can go (`--level-reach`): the reason
    /// reads on its own ("piece 10 (an item to pick up) is 9.1 above the ground under it, ..."), the fix too.
    fn unreached(&self, _pack: u32, _id: u32) -> Option<(String, String)> {
        None
    }
    /// Whether the hero can get to piece `id` of world `pack`: unless `unreached` says why not, he can.
    fn reaches(&self, pack: u32, id: u32) -> bool {
        self.unreached(pack, id).is_none()
    }
}

/// An atlas that knows nothing: every world beyond the ones given is missing, every place reached.
pub struct NoAtlas;

impl Atlas for NoAtlas {}

/// Where and how the game begins: the world, its point, and what the hero has (a campaign's `start`, `flag`, `value`,
/// `item` and `money` lines).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Start {
    pub world: u32,
    pub point: Option<u32>,
    pub flags: Vec<(u32, bool)>,
    pub values: Vec<(String, i32)>,
    pub items: Vec<(u32, u32)>,
    pub money: i32,
    /// The game's own story stands behind it (a campaign started at a point of the story): flags no level sets are the
    /// game's.
    pub story: bool,
}

impl Start {
    pub fn world(pack: u32) -> Start {
        Start { world: pack, ..Start::default() }
    }
}

/// One step of a way through, as the hero would follow it: what he does (the piece it is at, if any) and what comes of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WayStep {
    pub world: u32,
    pub id: Option<u32>,
    pub text: String,
}

/// How far a quest can get.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestAnswer {
    pub name: String,
    /// The world and piece of its `quest` line (None: a quest only actions name).
    pub world: u32,
    pub id: Option<u32>,
    pub steps: Vec<u32>,
    /// The steps it can be on, and whether it can start and be finished.
    pub reached: Vec<u32>,
    pub started: bool,
    pub done: bool,
    /// The shortest way to finish it, when it can be.
    pub way: Vec<WayStep>,
}

/// Something that keeps a world from being finished, or will likely trip the player: `kind` is "step" (a quest's step
/// can't be reached), "start" (nothing starts a quest), "lock" (an order of doing things locks a quest for good),
/// "flag", "item", "shop", "way" (a door, `go` or `warp` to nowhere) or "bound" (not reached within the search's
/// bound). `id` is the piece whose line it is about.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finding {
    pub kind: &'static str,
    pub world: u32,
    pub id: Option<u32>,
    pub message: String,
    pub fix: String,
}

/// What the search took for granted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub world: Option<u32>,
    pub id: Option<u32>,
    pub message: String,
}

/// The search's answers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answers {
    pub worlds: Vec<u32>,
    pub start: u32,
    /// What finishing means: each quest done, and the credits rolled when a level rolls them.
    pub goals: Vec<String>,
    /// Whether one way does all of it.
    pub finished: bool,
    /// The shortest such way.
    pub way: Vec<WayStep>,
    pub quests: Vec<QuestAnswer>,
    pub findings: Vec<Finding>,
    pub notes: Vec<Note>,
    /// How many states were looked at, the bound, and whether the search stopped at it.
    pub states: usize,
    pub most: usize,
    pub bounded: bool,
}

impl Answers {
    /// The answers as lines of text.
    pub fn lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        let worlds = self.worlds.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
        let verdict = if self.goals.is_empty() {
            "has no quests to finish"
        } else if self.finished {
            "can be finished"
        } else if self.bounded {
            "wasn't finished within the search's bound"
        } else {
            "can't be finished"
        };
        let bound = if self.bounded { format!(", stopped at the bound of {}", self.most) } else { String::new() };
        out.push(format!("world{} {worlds}: {verdict} ({} states looked at{bound})", if self.worlds.len() > 1 { "s" } else { "" }, self.states));
        if !self.way.is_empty() {
            out.push("the way through:".into());
            for (i, s) in self.way.iter().enumerate() {
                out.push(format!("  {}. {}", i + 1, s.text));
            }
        }
        for q in &self.quests {
            let at = q.id.map_or(String::new(), |id| format!(" (quest {id} in world {})", q.world));
            let state = if q.done {
                "can be finished".to_string()
            } else if q.started {
                format!("starts, gets to step {}, isn't finished", q.reached.iter().max().copied().unwrap_or(0))
            } else {
                "never starts".to_string()
            };
            out.push(format!("quest {}{at}: {state}", quoted(&q.name)));
            if !self.finished && q.done {
                for (i, s) in q.way.iter().enumerate() {
                    out.push(format!("  {}. {}", i + 1, s.text));
                }
            }
        }
        for f in &self.findings {
            out.push(format!("{}: {}", f.kind, f.message));
            out.push(format!("    fix: {}", f.fix));
        }
        for n in &self.notes {
            out.push(format!("note: {}", n.message));
        }
        out
    }
}

/// Can world `pack` (its level as `edits`) be finished, on its own: the hero starting there with nothing.
pub fn solve_world(pack: u32, edits: &Edits, atlas: &dyn Atlas, most: usize) -> Answers {
    let mut worlds = BTreeMap::new();
    worlds.insert(pack, edits.clone());
    solve(&worlds, &Start::world(pack), atlas, most)
}

/// The same from a level file's text.
pub fn solve_text(pack: u32, text: &str, atlas: &dyn Atlas, most: usize) -> Answers {
    solve_world(pack, &Edits::parse(text).0, atlas, most)
}

/// Can a campaign be finished: its worlds together (their files through the atlas), from its start.
pub fn solve_campaign(c: &Campaign, atlas: &dyn Atlas, most: usize) -> Result<Answers, String> {
    let mut worlds = BTreeMap::new();
    for &w in &c.worlds {
        if let Some(text) = atlas.level(w) {
            worlds.insert(w, Edits::parse(&text).0);
        }
    }
    let Some(&first) = c.worlds.first() else { return Err("the campaign names no worlds".into()) };
    let (world, point) = c.start.unwrap_or((first, None));
    if !worlds.contains_key(&world) {
        return Err(format!("the campaign starts in world {world}, which has no level file"));
    }
    let start = Start {
        world,
        point,
        flags: c.flags.clone(),
        values: c.values.clone(),
        items: c.items.clone(),
        money: c.money,
        story: c.start_point.is_some() || c.act.is_some(),
    };
    let mut a = solve(&worlds, &start, atlas, most);
    for &w in &c.worlds {
        if !worlds.contains_key(&w) {
            a.notes.push(Note { world: Some(w), id: None, message: format!("world {w} has no level file, so the search leaves it out") });
        }
    }
    Ok(a)
}

/// Can these worlds be finished together, from `start`.
pub fn solve(worlds: &BTreeMap<u32, Edits>, start: &Start, atlas: &dyn Atlas, most: usize) -> Answers {
    let model = Model::new(worlds, start, atlas);
    let se = model.search(most.max(1));
    model.answers(&se, most.max(1))
}

/// The things for sale in these worlds that cost more than all the NeoPoints there are to find (with the start's): the
/// search's `shop` findings (and, on a disc world's land, its notes), without the search. Part 77's money check
/// (`level_balance`) builds on them.
pub fn dear(worlds: &BTreeMap<u32, Edits>, start: &Start, atlas: &dyn Atlas) -> (Vec<Finding>, Vec<Note>) {
    let model = Model::new(worlds, start, atlas);
    let (mut findings, mut notes) = (Vec::new(), Vec::new());
    model.dear(&mut findings, &mut notes);
    (findings, notes)
}

fn quoted(t: &str) -> String {
    format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Where an action or a test is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Src {
    Event(u32),
    Talk(u32),
    Node(u32, u32),
    Door(u32),
}

impl Src {
    fn id(self) -> u32 {
        match self {
            Src::Event(i) | Src::Talk(i) | Src::Node(i, _) | Src::Door(i) => i,
        }
    }
}

/// An action of a world's events, conversations or doors, with the `if` tests round it (each with whether it is on the
/// `else` side).
struct Act<'a> {
    w: u32,
    src: Src,
    a: &'a Action,
    ifs: Vec<(&'a [Test], bool)>,
}

fn walk<'a>(w: u32, src: Src, actions: &'a [Action], out: &mut Vec<Act<'a>>) {
    let mut open: Vec<(&'a [Test], bool)> = Vec::new();
    for a in actions {
        let ifs = open.iter().filter(|(t, _)| !t.is_empty()).copied().collect();
        match a {
            Action::If(t) => {
                out.push(Act { w, src, a, ifs });
                open.push((t.as_slice(), false));
            }
            Action::Repeat(_) | Action::Meanwhile | Action::Choose => open.push((&[], false)),
            Action::Or => {}
            Action::Else => {
                if let Some(top) = open.last_mut() {
                    top.1 = true;
                }
            }
            Action::End => {
                open.pop();
            }
            _ => out.push(Act { w, src, a, ifs }),
        }
    }
}

/// One slot of the state.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Key {
    World,
    Credits,
    Fighting,
    Flag(u32),
    Value(String),
    Item(u32),
    Money,
    Quest(String),
    Step(String),
    Shown(u32, u32),
    Taken(u32, u32),
    Down(u32, u32),
    Sold(u32, u32),
    Opened(u32, u32),
    Broken(u32, u32),
    Dug(u32, u32),
    Map(u32, u32),
    Spawn(u32, u32),
    Waves(u32, u32),
    Spent(u32, u32),
    Shut(u32, u32),
    Game(u32, u32),
    Delivery(u32, u32),
    Beaten(u32, u32),
    Ran(u32, u32),
    Had(u32, u32),
    Holding(u32, u32),
    Timer(u32, String),
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    init: i32,
    lo: i32,
    hi: i32,
    /// The world whose visit it belongs to (put back as it was when the hero comes or goes); None: kept in the saved game.
    visit: Option<u32>,
}

#[derive(Default)]
struct Slots {
    keys: Vec<Key>,
    slots: Vec<Slot>,
    ix: HashMap<Key, usize>,
}

impl Slots {
    fn add(&mut self, k: Key, init: i32, lo: i32, hi: i32, visit: Option<u32>) -> usize {
        if let Some(&i) = self.ix.get(&k) {
            return i;
        }
        let i = self.keys.len();
        self.ix.insert(k.clone(), i);
        self.keys.push(k);
        self.slots.push(Slot { init: init.clamp(lo, hi), lo, hi, visit });
        i
    }
}

/// What the levels test and ask for: an action that changes none of it (nor a quest, a piece or the hero's place)
/// does nothing the search needs to follow.
struct Tracked {
    flags: BTreeSet<u32>,
    values: BTreeSet<String>,
    items: BTreeSet<u32>,
    money: bool,
}

impl Tracked {
    fn acts(&self, a: &Action) -> bool {
        match a {
            Action::Warp { .. } | Action::Go { .. } | Action::Exit { .. } | Action::LandDoor { .. } | Action::Quest { .. } | Action::Done(_) | Action::Step { .. } => true,
            Action::Fight(_) | Action::Credits | Action::Show(_) | Action::Hide(_) | Action::Spawn { .. } | Action::Shop { .. } | Action::Game { .. } | Action::Map { .. } | Action::Break(_) | Action::Timer { .. } => true,
            Action::Flag { flag, .. } => self.flags.contains(flag),
            Action::Set { name, .. } | Action::Add { name, .. } | Action::Random { name, .. } => self.values.contains(name),
            Action::Give { item, .. } | Action::Take { item, .. } => self.items.contains(item),
            Action::Money(_) => self.money,
            _ => false,
        }
    }

    fn live(&self, actions: &[Action]) -> bool {
        actions.iter().any(|a| self.acts(a))
    }
}

/// An event the search follows, with its actions as they are queued.
struct Ev<'a> {
    id: u32,
    e: &'a Event,
    queue: Vec<Action>,
}

/// A conversation, with its ways through.
struct Tree<'a> {
    id: u32,
    t: &'a Talk,
    paths: Vec<TalkPath>,
}

#[derive(Clone, Debug, Default)]
struct TalkPath {
    choices: Vec<String>,
    nodes: Vec<(u32, Vec<Action>)>,
}

fn paths(t: &Talk) -> Vec<TalkPath> {
    let Some(&first) = t.nodes.keys().next() else { return Vec::new() };
    let mut out = Vec::new();
    let mut stack = vec![(first, TalkPath::default(), BTreeSet::new())];
    while let Some((n, mut p, mut seen)) = stack.pop() {
        if out.len() >= PATHS {
            break;
        }
        let Some(node) = t.nodes.get(&n) else {
            out.push(p);
            continue;
        };
        if !seen.insert(n) {
            out.push(p);
            continue;
        }
        p.nodes.push((n, le::closed(&node.actions)));
        match &node.next {
            NodeNext::End => out.push(p),
            NodeNext::Then(m) => stack.push((*m, p, seen)),
            NodeNext::Ask(choices) => {
                for (label, m) in choices.iter().rev() {
                    let mut q = p.clone();
                    q.choices.push(label.clone());
                    stack.push((*m, q, seen.clone()));
                }
            }
        }
    }
    out
}

struct World<'a> {
    e: &'a Edits,
    events: Vec<Ev<'a>>,
    trees: Vec<Tree<'a>>,
    /// A world of the disc, or one built on a disc world's land: the game's own story flags stand behind it.
    story: Option<String>,
    /// How the hero can come back for a new visit (saving and loading the game).
    again: Option<String>,
    /// Whether he can come back at all (that, or a way out).
    revisit: bool,
}

/// Something that happened, that sets events off.
#[derive(Clone, Debug, PartialEq)]
enum Hap {
    Enter,
    /// That event's own: its area walked into or out of, hit or pressed in, a character walking in, ...
    Event(u32),
    Talk(u32),
    Town(String),
    Locked(u32),
    Pickup(u32),
    Defeat(u32),
    Timer(String),
    Broken(u32),
    Cleared(u32, u32),
    Bought(u32, Option<u32>),
    Won(u32),
    Lost(u32),
    Dug(u32),
}

fn sets_off(t: &Trigger, id: u32, h: &Hap) -> bool {
    match (t, h) {
        (Trigger::Enter, Hap::Enter) => true,
        (_, Hap::Event(e)) => *e == id,
        (Trigger::Talk(c), Hap::Talk(x)) | (Trigger::Locked(c), Hap::Locked(x)) | (Trigger::Pickup(c), Hap::Pickup(x)) | (Trigger::Defeat(c), Hap::Defeat(x)) => c == x,
        (Trigger::Broken(c), Hap::Broken(x)) | (Trigger::Won(c), Hap::Won(x)) | (Trigger::Lost(c), Hap::Lost(x)) | (Trigger::Dug(c), Hap::Dug(x)) => c == x,
        (Trigger::Town(n), Hap::Town(x)) => n.trim().eq_ignore_ascii_case(x.trim()),
        (Trigger::Timer(n), Hap::Timer(x)) => n == x,
        (Trigger::Cleared { id: s, wave }, Hap::Cleared(x, k)) => s == x && wave.is_none_or(|w| w == *k),
        (Trigger::Bought(None), Hap::Bought(..)) => true,
        (Trigger::Bought(Some(b)), Hap::Bought(item, shop)) => b == item || Some(*b) == *shop,
        _ => false,
    }
}

/// What the hero can do.
#[derive(Clone, Debug)]
enum Move {
    Fire { world: u32, id: u32 },
    Talk { world: u32, who: u32 },
    Town { world: u32, name: String },
    Pickup { world: u32, id: u32, item: u32, maps: Vec<u32> },
    Buy { world: u32, id: u32, item: u32, price: i32, shop: Option<u32> },
    Open { world: u32, id: u32 },
    Locked { world: u32, id: u32 },
    Break { world: u32, id: u32 },
    Dig { world: u32, id: u32 },
    Defeat { world: u32, id: u32 },
    Wave { world: u32, id: u32 },
    Boss { world: u32, id: u32, lose: bool },
    Game { world: u32, id: u32, won: bool, lost: bool },
    Timer { world: u32, name: String },
    Door { world: u32, id: u32 },
    Again { world: u32, how: String },
}

impl Move {
    fn world(&self) -> u32 {
        match self {
            Move::Fire { world, .. }
            | Move::Talk { world, .. }
            | Move::Town { world, .. }
            | Move::Pickup { world, .. }
            | Move::Buy { world, .. }
            | Move::Open { world, .. }
            | Move::Locked { world, .. }
            | Move::Break { world, .. }
            | Move::Dig { world, .. }
            | Move::Defeat { world, .. }
            | Move::Wave { world, .. }
            | Move::Boss { world, .. }
            | Move::Game { world, .. }
            | Move::Timer { world, .. }
            | Move::Door { world, .. }
            | Move::Again { world, .. } => *world,
        }
    }
}

/// One way a move went, as it is being worked out.
#[derive(Clone)]
struct Run {
    s: Vec<i32>,
    haps: Vec<Hap>,
    trip: Option<u32>,
    /// The hero went to another world (or came back) on the way.
    moved: bool,
}

impl Run {
    fn new(s: &[i32]) -> Run {
        Run { s: s.to_vec(), haps: Vec::new(), trip: None, moved: false }
    }
}

type Outcome = (String, Option<u32>, Vec<i32>);

/// The states looked at: each with the one it was first reached from and the move's words.
#[derive(Default)]
struct Search {
    states: Vec<Rc<[i32]>>,
    parent: Vec<(u32, u32)>,
    labels: Vec<(String, u32, Option<u32>)>,
    edges: Vec<(u32, u32)>,
    bounded: bool,
}

/// What a quest is to get to next.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Start,
    Step(u32),
    Done,
}

/// Why a quest gets no further.
struct Stuck {
    what: String,
    why: String,
    fix: String,
    world: u32,
    id: Option<u32>,
    /// Nothing starts it at all (`--level-check` says so already).
    unstarted: bool,
}

struct Model<'a> {
    worlds: BTreeMap<u32, World<'a>>,
    start: u32,
    start_money: i32,
    start_items: Vec<(u32, u32)>,
    start_flags: Vec<(u32, bool)>,
    story: bool,
    atlas: &'a dyn Atlas,
    acts: Vec<Act<'a>>,
    tests: Vec<(u32, Src, &'a Test)>,
    tr: Tracked,
    defs: BTreeMap<String, (u32, u32, &'a UserQuest)>,
    quests: Vec<String>,
    credits: bool,
    keys: Vec<Key>,
    slots: Vec<Slot>,
    ix: HashMap<Key, usize>,
    visits: BTreeMap<u32, Vec<usize>>,
    world: usize,
    money: Option<usize>,
    fighting: Option<usize>,
    moves: BTreeMap<u32, Vec<Move>>,
    notes: Vec<Note>,
    findings: Vec<Finding>,
    assumed: RefCell<(HashSet<usize>, Vec<Note>)>,
}

/// A shop whose area holds a point.
fn shop_of(e: &Edits, at: [f32; 3]) -> Option<(u32, &le::Shop)> {
    e.pieces.iter().find_map(|(&id, p)| match p {
        Piece::Shop(s) if s.contains(at) => Some((id, s)),
        _ => None,
    })
}

impl<'a> Model<'a> {
    fn new(map: &'a BTreeMap<u32, Edits>, start: &Start, atlas: &'a dyn Atlas) -> Model<'a> {
        // Every action and test.
        let mut acts = Vec::new();
        let mut tests: Vec<(u32, Src, &'a Test)> = Vec::new();
        for (&w, e) in map {
            for (&id, p) in &e.pieces {
                match p {
                    Piece::Event(ev) => {
                        walk(w, Src::Event(id), &ev.actions, &mut acts);
                        tests.extend(ev.tests.iter().map(|t| (w, Src::Event(id), t)));
                    }
                    Piece::Talk(t) => {
                        tests.extend(t.tests.iter().map(|x| (w, Src::Talk(id), x)));
                        for (&n, node) in &t.nodes {
                            walk(w, Src::Node(id, n), &node.actions, &mut acts);
                        }
                    }
                    Piece::Door(d) => acts.push(Act { w, src: Src::Door(id), a: &d.to, ifs: Vec::new() }),
                    _ => {}
                }
            }
        }
        for x in &acts {
            if let Action::If(ts) = x.a {
                tests.extend(ts.iter().map(|t| (x.w, x.src, t)));
            }
        }
        // What the levels test and ask for, and the numbers they use.
        let mut flags = BTreeSet::new();
        let mut vnums: BTreeMap<String, Vec<i64>> = BTreeMap::new();
        let mut inums: BTreeMap<u32, i64> = BTreeMap::new();
        let mut mnums: Vec<i64> = Vec::new();
        let mut snums: BTreeMap<String, i64> = BTreeMap::new();
        for &(_, _, t) in &tests {
            match t {
                Test::Flag { flag, .. } => {
                    flags.insert(*flag);
                }
                Test::Value { name, n, .. } => vnums.entry(name.clone()).or_default().push(*n as i64),
                Test::Item { id, n, .. } => {
                    let m = inums.entry(*id).or_insert(0);
                    *m = (*m).max(*n as i64);
                }
                Test::Money { n, .. } => mnums.push(*n as i64),
                Test::Step { name, n, .. } => {
                    let m = snums.entry(name.clone()).or_insert(0);
                    *m = (*m).max(*n as i64);
                }
                _ => {}
            }
        }
        let mut takes: BTreeMap<u32, i64> = BTreeMap::new();
        let mut ups: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for x in &acts {
            match x.a {
                Action::Take { item, n } => {
                    inums.entry(*item).or_insert(0);
                    *takes.entry(*item).or_default() += *n as i64;
                }
                Action::Set { name, n } => {
                    if let Some(v) = vnums.get_mut(name) {
                        v.push(*n as i64);
                    }
                }
                // Part 88: a random value, by its least and most.
                Action::Random { name, lo, hi } => {
                    if let Some(v) = vnums.get_mut(name) {
                        v.extend([*lo as i64, *hi as i64]);
                    }
                }
                Action::Add { name, n } => {
                    let u = ups.entry(name.clone()).or_default();
                    if *n > 0 {
                        u.0 += *n as i64;
                    } else {
                        u.1 -= *n as i64;
                    }
                }
                _ => {}
            }
        }
        for e in map.values() {
            for p in e.pieces.values() {
                match p {
                    Piece::Chest(c) if c.key > 0 => {
                        inums.entry(c.key).or_insert(0);
                    }
                    Piece::Game(g) => {
                        if let GameKind::Delivery { item, .. } = g.kind {
                            inums.entry(item).or_insert(0);
                        }
                    }
                    Piece::Event(ev) => {
                        if let Trigger::Used { item: Some(i), .. } = ev.trigger {
                            inums.entry(i).or_insert(0);
                        }
                    }
                    _ => {}
                }
            }
        }
        let credits = acts.iter().any(|x| matches!(x.a, Action::Credits));
        let mut tr = Tracked { flags, values: vnums.keys().cloned().collect(), items: inums.keys().copied().collect(), money: !mnums.is_empty() };
        // NeoPoints matter when something that matters is for sale.
        let bought_live = |tr: &Tracked, e: &Edits, id: u32, shop: Option<u32>| {
            e.pieces.values().any(|p| matches!(p, Piece::Event(ev) if matches!(ev.trigger, Trigger::Bought(b) if b.is_none() || b == Some(id) || (shop.is_some() && b == shop)) && tr.live(&ev.actions)))
        };
        for _ in 0..2 {
            let mut m = !mnums.is_empty();
            for e in map.values() {
                for (&id, p) in &e.pieces {
                    if let Piece::Added(a) = p {
                        if let (Thing::Item { id: item }, Some(sale)) = (&a.thing, a.sale) {
                            if sale.price != le::SALE_NEVER && (tr.items.contains(item) || bought_live(&tr, e, id, shop_of(e, a.place.at).map(|s| s.0))) {
                                m = true;
                            }
                        }
                    }
                }
            }
            tr.money = m;
        }
        // The quests: each with a `quest` line, and each an action starts, moves or finishes.
        let mut defs = BTreeMap::new();
        let mut quests: Vec<String> = Vec::new();
        for (&w, e) in map {
            for (&id, p) in &e.pieces {
                if let Piece::Quest(q) = p {
                    defs.entry(q.name.clone()).or_insert((w, id, q));
                    if !quests.contains(&q.name) {
                        quests.push(q.name.clone());
                    }
                }
            }
        }
        for x in &acts {
            if let Action::Quest { name, .. } | Action::Done(name) | Action::Step { name, .. } = x.a {
                if !quests.contains(name) {
                    quests.push(name.clone());
                }
            }
        }
        // The worlds, their events and conversations.
        let mut worlds = BTreeMap::new();
        for (&w, e) in map {
            let mut events: Vec<Ev<'a>> = Vec::new();
            for (&id, p) in &e.pieces {
                if let Piece::Event(ev) = p {
                    if tr.live(&ev.actions) {
                        events.push(Ev { id, e: ev, queue: le::closed(&ev.actions) });
                    }
                }
            }
            let story = match &e.level {
                None => (!USER_WORLDS.contains(&w)).then(|| format!("world {w} is a world of the disc")),
                Some(l) => l.base.map(|b| format!("world {w} is built on world {b}'s land")),
            };
            let save = e.pieces.iter().find_map(|(&id, p)| matches!(p, Piece::Save(_)).then_some(id));
            let saves = acts.iter().find(|x| x.w == w && matches!(x.a, Action::Save));
            let again = match (save, saves) {
                (Some(id), _) => Some(format!("save at save point {id} and load the game again (a new visit)")),
                (None, Some(x)) => Some(format!("save the game ({}'s `save`) and load it again (a new visit)", match x.src {
                    Src::Event(id) => format!("event {id}"),
                    Src::Node(t, n) => format!("talk {t}'s node {n}"),
                    Src::Talk(t) => format!("talk {t}"),
                    Src::Door(d) => format!("door {d}"),
                })),
                _ => None,
            };
            let out = acts.iter().any(|x| {
                x.w == w
                    && match x.a {
                        Action::Warp { pack, .. } | Action::Go { pack, .. } | Action::Exit { pack, .. } => *pack != w,
                        Action::LandDoor { .. } => true,
                        _ => false,
                    }
            });
            worlds.insert(w, World { e, events, trees: Vec::new(), story, revisit: again.is_some() || out, again });
        }
        let mut model = Model {
            worlds,
            start: start.world,
            start_money: start.money,
            start_items: start.items.clone(),
            start_flags: start.flags.clone(),
            story: start.story,
            atlas,
            acts,
            tests,
            tr,
            defs,
            quests,
            credits,
            keys: Vec::new(),
            slots: Vec::new(),
            ix: HashMap::new(),
            visits: BTreeMap::new(),
            world: 0,
            money: None,
            fighting: None,
            moves: BTreeMap::new(),
            notes: Vec::new(),
            findings: Vec::new(),
            assumed: RefCell::new((HashSet::new(), Vec::new())),
        };
        let mut b = Slots::default();
        model.world = b.add(Key::World, start.world as i32, i32::MIN, i32::MAX, None);
        if model.credits {
            b.add(Key::Credits, 0, 0, 1, None);
        }
        model.pieces(&mut b);
        // The story flags, values, items, NeoPoints and quests.
        let flag_list: Vec<u32> = model.tr.flags.iter().copied().collect();
        for f in flag_list {
            let set = model.flag_set(f, true);
            let given = model.start_flags.iter().rev().find(|x| x.0 == f).map(|x| x.1);
            let init = match given {
                Some(on) => on as i32,
                None if model.atlas.story_flag(f).is_some() || (!set && model.game_flag(f).is_some()) => 2,
                None => 0,
            };
            b.add(Key::Flag(f), init, 0, 2, None);
        }
        for (name, nums) in &vnums {
            let given = start.values.iter().rev().find(|x| &x.0 == name).map(|x| x.1 as i64);
            let mut all = nums.clone();
            all.push(0);
            all.extend(given);
            let (up, down) = ups.get(name).copied().unwrap_or((0, 0));
            let lo = all.iter().min().copied().unwrap_or(0) - 1 - up.min(SPAN);
            let hi = all.iter().max().copied().unwrap_or(0) + 1 + down.min(SPAN);
            b.add(Key::Value(name.clone()), given.unwrap_or(0) as i32, clamp32(lo), clamp32(hi), None);
        }
        for (&id, &n) in &inums {
            let hi = n.max(1) + 1 + takes.get(&id).copied().unwrap_or(0).min(SPAN);
            let given: i64 = start.items.iter().filter(|x| x.0 == id).map(|x| x.1 as i64).sum();
            b.add(Key::Item(id), clamp32(given), 0, clamp32(hi), None);
        }
        if model.tr.money {
            let (total, again) = model.money_found();
            let need = model.prices().into_iter().chain(mnums.iter().copied()).max().unwrap_or(1).max(1);
            let hi = if again { (2 * need + 1).min(MONEY_MOST) } else { (total + start.money.max(0) as i64).clamp(0, MONEY_MOST) };
            model.money = Some(b.add(Key::Money, start.money.max(0), 0, clamp32(hi), None));
        }
        for name in model.quests.clone() {
            b.add(Key::Quest(name.clone()), 0, 0, 2, None);
            let hi = match model.defs.get(&name) {
                Some(d) => d.2.done_step() as i64,
                None => snums.get(&name).copied().unwrap_or(0) + 1,
            };
            b.add(Key::Step(name), 0, 0, clamp32(hi.max(1)), None);
        }
        for (i, s) in b.slots.iter().enumerate() {
            if let Some(w) = s.visit {
                model.visits.entry(w).or_default().push(i);
            }
        }
        model.fighting = b.ix.get(&Key::Fighting).copied();
        model.keys = b.keys;
        model.slots = b.slots;
        model.ix = b.ix;
        model.statics();
        model
    }

    /// The pieces that matter in each world: their slots, and the moves the hero can make at them.
    fn pieces(&mut self, b: &mut Slots) {
        let packs: Vec<u32> = self.worlds.keys().copied().collect();
        for w in packs {
            let e = self.worlds[&w].e;
            let has = |pred: &dyn Fn(&Trigger) -> bool| self.worlds[&w].events.iter().any(|ev| pred(&ev.e.trigger));
            let mut moves = Vec::new();
            let mut matters: BTreeSet<u32> = BTreeSet::new();
            // Whom the hero talks to: characters with a conversation that does something, or talk events, or a
            // delivery.
            let mut talkers: BTreeSet<u32> = BTreeSet::new();
            let mut towns: BTreeMap<String, String> = BTreeMap::new();
            for ev in &self.worlds[&w].events {
                match &ev.e.trigger {
                    Trigger::Talk(c) => {
                        talkers.insert(*c);
                    }
                    Trigger::Town(n) if !n.trim().is_empty() => {
                        towns.insert(n.trim().to_lowercase(), n.trim().to_string());
                    }
                    _ => {}
                }
            }
            for p in e.pieces.values() {
                match p {
                    Piece::Talk(t) if t.nodes.values().any(|n| self.tr.live(&n.actions)) => match &t.who {
                        TalkWho::Added(c) => {
                            talkers.insert(*c);
                        }
                        TalkWho::Town(n) if !n.trim().is_empty() => {
                            towns.insert(n.trim().to_lowercase(), n.trim().to_string());
                        }
                        TalkWho::Town(_) => {}
                    },
                    Piece::Game(g) => {
                        if let GameKind::Delivery { from, to, .. } = g.kind {
                            talkers.extend(from);
                            talkers.insert(to);
                        }
                    }
                    _ => {}
                }
            }
            let mut trees = Vec::new();
            for (&id, p) in &e.pieces {
                if let Piece::Talk(t) = p {
                    let ours = match &t.who {
                        TalkWho::Added(c) => talkers.contains(c),
                        TalkWho::Town(n) => towns.contains_key(&n.trim().to_lowercase()),
                    };
                    if ours {
                        match t.once {
                            Once::Always => {}
                            Once::Visit => {
                                b.add(Key::Had(w, id), 0, 0, 1, Some(w));
                            }
                            Once::Ever => {
                                b.add(Key::Ran(w, id), 0, 0, 1, None);
                            }
                        }
                        trees.push(Tree { id, t, paths: paths(t) });
                    }
                }
            }
            for &c in &talkers {
                if matches!(e.pieces.get(&c), Some(Piece::Added(a)) if matches!(a.thing, Thing::Character { .. })) && self.atlas.reaches(w, c) {
                    matters.insert(c);
                    moves.push(Move::Talk { world: w, who: c });
                }
            }
            for name in towns.into_values() {
                moves.push(Move::Town { world: w, name });
            }
            // The events the hero sets off himself.
            for ev in &self.worlds[&w].events {
                match ev.e.once {
                    Once::Always => {}
                    Once::Visit => {
                        b.add(Key::Had(w, ev.id), 0, 0, 1, Some(w));
                    }
                    Once::Ever => {
                        b.add(Key::Ran(w, ev.id), 0, 0, 1, None);
                    }
                }
                match &ev.e.trigger {
                    Trigger::When => {
                        b.add(Key::Holding(w, ev.id), 0, 0, 1, Some(w));
                    }
                    Trigger::Area | Trigger::Leave | Trigger::Hit | Trigger::Press(_) | Trigger::Enters(_) | Trigger::Died { .. } | Trigger::Used { .. } | Trigger::Switched { .. } | Trigger::Petpet(_) | Trigger::Button { .. } => {
                        if self.atlas.reaches(w, ev.id) {
                            moves.push(Move::Fire { world: w, id: ev.id });
                        }
                    }
                    _ => {}
                }
            }
            let alive: BTreeSet<u32> = self
                .tests
                .iter()
                .filter(|t| t.0 == w)
                .filter_map(|t| match t.2 {
                    Test::Alive { id, .. } | Test::Hp { id, .. } => Some(*id),
                    _ => None,
                })
                .collect();
            let digs: Vec<(u32, &le::Dig)> = e.pieces.iter().filter_map(|(&id, p)| if let Piece::Dig(d) = p { Some((id, d)) } else { None }).collect();
            let reward = |tr: &Tracked, r: &Reward| match r {
                Reward::Item { id, .. } => tr.items.contains(id),
                Reward::Money(n) => tr.money && *n > 0,
                Reward::Nothing => false,
            };
            let drops = |tr: &Tracked, f: &le::Fight| (tr.money && f.money > 0) || f.drops.iter().any(|d| d.1 > 0 && tr.items.contains(&d.0));
            let mut breakables: BTreeSet<u32> = BTreeSet::new();
            for (&id, p) in &e.pieces {
                let reach = self.atlas.reaches(w, id);
                match p {
                    Piece::Added(a) => match (&a.thing, a.sale) {
                        (Thing::Item { id: item }, None) => {
                            let maps: Vec<u32> = digs.iter().filter(|d| d.1.map == Some(id)).map(|d| d.0).collect();
                            if reach && (self.tr.items.contains(item) || !maps.is_empty() || has(&|t| *t == Trigger::Pickup(id))) {
                                b.add(Key::Taken(w, id), 0, 0, 1, None);
                                for &d in &maps {
                                    b.add(Key::Map(w, d), 0, 0, 1, None);
                                }
                                matters.insert(id);
                                moves.push(Move::Pickup { world: w, id, item: *item, maps });
                            }
                        }
                        (Thing::Item { id: item }, Some(sale)) if sale.price != le::SALE_NEVER => {
                            let shop = shop_of(e, a.place.at);
                            let live = self.tr.items.contains(item)
                                || has(&|t| matches!(t, Trigger::Bought(b) if b.is_none() || *b == Some(id) || (shop.is_some() && *b == shop.map(|s| s.0))));
                            if reach && self.tr.money && live {
                                let price = shop.map_or(sale.price, |s| s.1.price(sale.price)) as i32;
                                if let Some((sid, s)) = shop {
                                    b.add(Key::Shut(w, sid), s.off as i32, 0, 1, Some(w));
                                    matters.extend(s.keeper);
                                }
                                if let Some(n) = sale.stock {
                                    b.add(Key::Sold(w, id), 0, 0, n as i32, None);
                                }
                                matters.insert(id);
                                moves.push(Move::Buy { world: w, id, item: *item, price, shop: shop.map(|s| s.0) });
                            }
                        }
                        (Thing::Character { .. }, _) => {
                            if reach && self.defeatable(w, id) && (has(&|t| *t == Trigger::Defeat(id)) || drops(&self.tr, &a.fight) || alive.contains(&id)) {
                                b.add(Key::Down(w, id), 0, 0, 1, if a.fight.stays { None } else { Some(w) });
                                matters.insert(id);
                                moves.push(Move::Defeat { world: w, id });
                            }
                        }
                        _ => {}
                    },
                    Piece::Chest(c) => {
                        let locked = c.key > 0 && has(&|t| *t == Trigger::Locked(id));
                        if reach && (reward(&self.tr, &c.reward) || c.key > 0 || locked) {
                            b.add(Key::Opened(w, id), 0, 0, 1, None);
                            moves.push(Move::Open { world: w, id });
                            if locked {
                                moves.push(Move::Locked { world: w, id });
                            }
                        }
                    }
                    Piece::Breakable(x) => {
                        if reward(&self.tr, &x.reward) || has(&|t| *t == Trigger::Broken(id)) {
                            breakables.insert(id);
                        }
                    }
                    Piece::Dig(d) => {
                        let tested = self.tests.iter().any(|t| t.0 == w && matches!(t.2, Test::Dig { id: x, .. } if *x == id));
                        if reach && (reward(&self.tr, &d.reward) || has(&|t| *t == Trigger::Dug(id)) || tested) {
                            b.add(Key::Dug(w, id), 0, 0, 1, None);
                            b.add(Key::Map(w, id), 0, 0, 1, None);
                            moves.push(Move::Dig { world: w, id });
                        }
                    }
                    Piece::Spawner(s) => {
                        if reach && (has(&|t| matches!(t, Trigger::Cleared { id: x, .. } if *x == id)) || drops(&self.tr, &s.fight)) {
                            b.add(Key::Spawn(w, id), 0, 0, 2, Some(w));
                            b.add(Key::Waves(w, id), 0, 0, s.waves as i32, Some(w));
                            if s.fight.stays {
                                b.add(Key::Spent(w, id), 0, 0, 1, None);
                            }
                            moves.push(Move::Wave { world: w, id });
                        }
                    }
                    Piece::Boss(_) => {
                        let lose = has(&|t| *t == Trigger::Lost(id));
                        if reach && (has(&|t| *t == Trigger::Defeat(id)) || lose) {
                            b.add(Key::Beaten(w, id), 0, 0, 1, None);
                            b.add(Key::Fighting, 0, i32::MIN, i32::MAX, None);
                            matters.insert(id);
                            moves.push(Move::Boss { world: w, id, lose });
                        }
                    }
                    Piece::Game(g) => match g.kind {
                        GameKind::Delivery { .. } => {
                            b.add(Key::Delivery(w, id), 0, 0, 2, None);
                            b.add(Key::Game(w, id), (!g.off) as i32, 0, 1, Some(w));
                        }
                        _ => {
                            let (won, lost) = (has(&|t| *t == Trigger::Won(id)), has(&|t| *t == Trigger::Lost(id)));
                            if reach && (won || lost) {
                                b.add(Key::Game(w, id), (!g.off) as i32, 0, 1, Some(w));
                                moves.push(Move::Game { world: w, id, won, lost });
                            }
                        }
                    },
                    Piece::Door(d) => {
                        let away = match &d.to {
                            Action::Go { pack, .. } | Action::Warp { pack, .. } | Action::Exit { pack, .. } => *pack != w,
                            Action::LandDoor { .. } => true,
                            _ => false,
                        };
                        if reach && away {
                            moves.push(Move::Door { world: w, id });
                        }
                    }
                    _ => {}
                }
            }
            // A breakable that matters, and the ones before it in its chain.
            let mut more: Vec<u32> = breakables.iter().copied().collect();
            while let Some(id) = more.pop() {
                if let Some(Piece::Breakable(x)) = e.pieces.get(&id) {
                    if let Some(a) = x.after {
                        if breakables.insert(a) {
                            more.push(a);
                        }
                    }
                }
            }
            for &id in &breakables {
                if let Some(Piece::Breakable(x)) = e.pieces.get(&id) {
                    b.add(Key::Broken(w, id), 0, 0, 1, if x.once { None } else { Some(w) });
                    if self.atlas.reaches(w, id) {
                        moves.push(Move::Break { world: w, id });
                    }
                }
            }
            // The timers an event waits for and an action starts.
            let mut timers = BTreeSet::new();
            for ev in &self.worlds[&w].events {
                if let Trigger::Timer(n) = &ev.e.trigger {
                    if self.acts.iter().any(|x| x.w == w && matches!(x.a, Action::Timer { name, seconds: Some(_), .. } if name == n)) {
                        timers.insert(n.clone());
                    }
                }
            }
            for name in timers {
                b.add(Key::Timer(w, name.clone()), 0, 0, 2, Some(w));
                moves.push(Move::Timer { world: w, name });
            }
            // What is hidden, or shown and hidden by the events.
            let shows: BTreeSet<u32> = self
                .acts
                .iter()
                .filter(|x| x.w == w)
                .filter_map(|x| match x.a {
                    Action::Show(id) | Action::Hide(id) => Some(*id),
                    _ => None,
                })
                .collect();
            for &id in &matters {
                let hidden = match e.pieces.get(&id) {
                    Some(Piece::Added(a)) => a.hidden,
                    Some(Piece::Boss(x)) => x.hidden,
                    _ => continue,
                };
                if hidden || shows.contains(&id) {
                    b.add(Key::Shown(w, id), (!hidden) as i32, 0, 1, Some(w));
                }
            }
            if let Some(how) = self.worlds[&w].again.clone() {
                moves.push(Move::Again { world: w, how });
            }
            self.worlds.get_mut(&w).expect("world").trees = trees;
            self.moves.insert(w, moves);
        }
    }

    /// Whether added character `id` is an enemy the hero can defeat: the catalogue's word, or else its own (a drop,
    /// NeoPoints, `stays`, `emerge`, or a `defeat` event naming it).
    fn defeatable(&self, w: u32, id: u32) -> bool {
        let Some(Piece::Added(a)) = self.piece(w, id) else { return false };
        let Thing::Character { region, ordinal } = a.thing else { return false };
        self.atlas.enemy(region, ordinal).unwrap_or_else(|| {
            a.fight != le::Fight::default()
                || a.emerge.is_some()
                || self.worlds[&w].e.pieces.values().any(|p| matches!(p, Piece::Event(ev) if ev.trigger == Trigger::Defeat(id)))
        })
    }

    /// Whether a level sets flag `f` on (or off): an action, a quest's prize.
    fn flag_set(&self, f: u32, on: bool) -> bool {
        self.acts.iter().any(|x| matches!(x.a, Action::Flag { flag, on: o } if *flag == f && *o == on))
            || (on && self.defs.values().any(|d| d.2.rewards.contains(&Prize::Flag(f)) || d.2.steps.values().any(|s| s.rewards.contains(&Prize::Flag(f)))))
    }

    /// Why flag `f` counts as the game's own, if it does.
    fn game_flag(&self, f: u32) -> Option<String> {
        if let Some(g) = self.atlas.story_flag(f) {
            return Some(format!("in the game's story: {g}"));
        }
        if self.story {
            return Some("the campaign starts at a point of the game's story".into());
        }
        let testers: BTreeSet<u32> = self.tests.iter().filter(|t| matches!(t.2, Test::Flag { flag, .. } if *flag == f)).map(|t| t.0).collect();
        testers.iter().find_map(|w| self.worlds.get(w).and_then(|x| x.story.clone()))
    }

    /// The NeoPoints there are to find once, and whether some can be had again and again.
    fn money_found(&self) -> (i64, bool) {
        let mut total = 0i64;
        let mut again = false;
        for x in &self.acts {
            if let Action::Money(n) = x.a {
                if *n > 0 {
                    total += *n as i64;
                    again |= self.repeats(x.w, x.src);
                }
            }
        }
        for d in self.defs.values() {
            for p in d.2.rewards.iter().chain(d.2.steps.values().flat_map(|s| s.rewards.iter())) {
                if let Prize::Money(n) = p {
                    total += *n as i64;
                }
            }
        }
        for world in self.worlds.values() {
            for p in world.e.pieces.values() {
                let (reward, fight, times) = match p {
                    Piece::Chest(c) => (c.reward, None, 1),
                    Piece::Dig(d) => (d.reward, None, 1),
                    Piece::Breakable(b) => {
                        again |= !b.once && world.revisit && matches!(b.reward, Reward::Money(n) if n > 0);
                        (b.reward, None, 1)
                    }
                    Piece::Added(a) if matches!(a.thing, Thing::Character { .. }) => (Reward::Nothing, Some(&a.fight), 1),
                    Piece::Spawner(s) => (Reward::Nothing, Some(&s.fight), (s.count * s.waves) as i64),
                    _ => continue,
                };
                if let Reward::Money(n) = reward {
                    total += n as i64;
                }
                if let Some(f) = fight {
                    if f.money > 0 {
                        total += f.money as i64 * times;
                        again |= !f.stays && world.revisit;
                    }
                }
            }
        }
        (total, again)
    }

    /// Whether the actions at `src` can run again and again.
    fn repeats(&self, w: u32, src: Src) -> bool {
        let revisit = self.worlds.get(&w).is_some_and(|x| x.revisit);
        let once = |o: Once| match o {
            Once::Always => true,
            Once::Visit => revisit,
            Once::Ever => false,
        };
        match (src, self.piece(w, src.id())) {
            (Src::Event(_), Some(Piece::Event(e))) => match e.trigger {
                Trigger::Pickup(_) | Trigger::Dug(_) | Trigger::Broken(_) | Trigger::Cleared { .. } | Trigger::Defeat(_) | Trigger::Locked(_) => false,
                Trigger::Enter => revisit && e.once != Once::Ever,
                _ => once(e.once),
            },
            (Src::Node(..), Some(Piece::Talk(t))) => once(t.once),
            _ => false,
        }
    }

    /// The prices of what is for sale.
    fn prices(&self) -> Vec<i64> {
        let mut out = Vec::new();
        for world in self.worlds.values() {
            for p in world.e.pieces.values() {
                if let Piece::Added(a) = p {
                    if let Some(sale) = a.sale.filter(|s| s.price != le::SALE_NEVER) {
                        out.push(shop_of(world.e, a.place.at).map_or(sale.price, |s| s.1.price(sale.price)) as i64);
                    }
                }
            }
        }
        out
    }

    fn piece(&self, w: u32, id: u32) -> Option<&'a Piece> {
        self.worlds.get(&w).and_then(|x| x.e.pieces.get(&id))
    }

    fn name(&self, w: u32, id: u32) -> Option<&'a str> {
        self.worlds.get(&w).and_then(|x| x.e.name(id))
    }

    /// An added character as the answers call it: its own name, else the name it speaks by in a conversation of its
    /// own, else the disc record's.
    fn who(&self, w: u32, c: u32) -> String {
        if let Some(n) = self.name(w, c) {
            return format!("{n} (id {c})");
        }
        let spoken = self.worlds.get(&w).and_then(|x| {
            x.e.pieces.values().find_map(|p| match p {
                Piece::Talk(t) if t.who == TalkWho::Added(c) => t.nodes.values().find_map(|n| match &n.speaker {
                    Speaker::Named(s) if !s.trim().is_empty() => Some(s.trim()),
                    _ => None,
                }),
                _ => None,
            })
        });
        if let Some(n) = spoken {
            return format!("{n} (id {c})");
        }
        if let Some(Piece::Added(le::Added { thing: Thing::Character { region, ordinal }, .. })) = self.piece(w, c) {
            if let Some(n) = self.atlas.character(*region, *ordinal).filter(|n| !n.trim().is_empty()) {
                return format!("{} (id {c})", n.trim());
            }
        }
        format!("character {c}")
    }

    fn event(&self, w: u32, id: u32) -> Option<&Ev<'a>> {
        let evs = &self.worlds.get(&w)?.events;
        evs.binary_search_by_key(&id, |e| e.id).ok().map(|i| &evs[i])
    }

    fn tree(&self, w: u32, id: u32) -> Option<&Tree<'a>> {
        self.worlds.get(&w)?.trees.iter().find(|t| t.id == id)
    }

    fn slot(&self, k: &Key) -> Option<usize> {
        self.ix.get(k).copied()
    }

    fn get(&self, s: &[i32], k: &Key) -> Option<i32> {
        self.ix.get(k).map(|&i| s[i])
    }

    fn put(&self, s: &mut [i32], k: &Key, v: i32) {
        if let Some(&i) = self.ix.get(k) {
            s[i] = v.clamp(self.slots[i].lo, self.slots[i].hi);
        }
    }

    fn add_at(&self, s: &mut [i32], i: usize, d: i64) {
        s[i] = (s[i] as i64 + d).clamp(self.slots[i].lo as i64, self.slots[i].hi as i64) as i32;
    }

    fn add(&self, s: &mut [i32], k: &Key, d: i64) {
        if let Some(&i) = self.ix.get(k) {
            self.add_at(s, i, d);
        }
    }

    fn init(&self) -> Vec<i32> {
        self.slots.iter().map(|s| s.init).collect()
    }

    fn shown(&self, s: &[i32], w: u32, id: u32) -> bool {
        match self.ix.get(&Key::Shown(w, id)) {
            Some(&i) => s[i] == 1,
            None => match self.piece(w, id) {
                Some(Piece::Added(a)) => !a.hidden,
                Some(Piece::Boss(b)) => !b.hidden,
                Some(_) => true,
                None => false,
            },
        }
    }

    fn present(&self, s: &[i32], w: u32, id: u32) -> bool {
        self.shown(s, w, id) && self.get(s, &Key::Down(w, id)) != Some(1)
    }

    fn quest_is(&self, s: &[i32], name: &str) -> QuestIs {
        match self.get(s, &Key::Quest(name.to_string())) {
            Some(2) => QuestIs::Done,
            Some(1) => QuestIs::Active,
            _ => QuestIs::New,
        }
    }

    /// A test, as far as the search can tell (None: it can't).
    fn test(&self, s: &[i32], w: u32, t: &Test) -> Option<bool> {
        match t {
            Test::Flag { flag, on } => match self.get(s, &Key::Flag(*flag)) {
                Some(2) => None,
                Some(v) => Some((v == 1) == *on),
                None => Some(!*on),
            },
            Test::Value { name, op, n } => Some(op.holds(self.get(s, &Key::Value(name.clone())).unwrap_or(0), *n)),
            Test::Item { id, op, n } => Some(op.holds(self.get(s, &Key::Item(*id)).unwrap_or(0), *n)),
            Test::Money { op, n } => self.money.map(|i| op.holds(s[i], *n)),
            Test::Quest { name, is } => Some(self.quest_is(s, name) == *is),
            Test::Step { name, op, n } => Some(op.holds(self.get(s, &Key::Step(name.clone())).unwrap_or(0), *n)),
            Test::Dig { id, is } => {
                let (map, dug) = (self.get(s, &Key::Map(w, *id))?, self.get(s, &Key::Dug(w, *id))?);
                Some(match is {
                    le::DigIs::New => map == 0 && dug == 0,
                    le::DigIs::Held => map == 1 && dug == 0,
                    le::DigIs::Dug => dug == 1,
                })
            }
            Test::Alive { id, op, n } => match self.piece(w, *id) {
                Some(Piece::Added(_)) => Some(op.holds(self.present(s, w, *id) as i32, *n)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether all of these tests can hold (one the search can't follow is taken as holding, and noted).
    fn holds(&self, s: &[i32], w: u32, tests: &[Test], src: Src) -> bool {
        for t in tests {
            match self.test(s, w, t) {
                Some(false) => return false,
                None => self.assume(w, src, t, false),
                Some(true) => {}
            }
        }
        true
    }

    fn assume(&self, w: u32, src: Src, t: &Test, both: bool) {
        if matches!(t, Test::Flag { .. }) {
            return;
        }
        let mut a = self.assumed.borrow_mut();
        if a.0.insert(t as *const Test as usize) {
            let how = if both { "both ways are tried" } else { "it is taken as able to come true" };
            let message = format!("{}'s test `{}` is one the search can't follow: {how}", self.src_text(w, src), le::test_text(t));
            a.1.push(Note { world: Some(w), id: Some(src.id()), message });
        }
    }

    fn spent(&self, s: &[i32], w: u32, id: u32, once: Once) -> bool {
        match once {
            Once::Always => false,
            Once::Visit => self.get(s, &Key::Had(w, id)) == Some(1),
            Once::Ever => self.get(s, &Key::Ran(w, id)) == Some(1),
        }
    }

    fn mark(&self, s: &mut [i32], w: u32, id: u32, once: Once) {
        match once {
            Once::Always => {}
            Once::Visit => self.put(s, &Key::Had(w, id), 1),
            Once::Ever => self.put(s, &Key::Ran(w, id), 1),
        }
    }

    fn tree_ok(&self, s: &[i32], w: u32, t: &Tree) -> bool {
        !self.spent(s, w, t.id, t.t.once) && !t.t.nodes.is_empty() && self.holds(s, w, &t.t.tests, Src::Talk(t.id))
    }

    fn prize(&self, s: &mut [i32], p: &Prize) {
        match *p {
            Prize::Money(n) => {
                if let Some(m) = self.money {
                    self.add_at(s, m, n as i64);
                }
            }
            Prize::Item { id, n } => self.add(s, &Key::Item(id), n as i64),
            Prize::Flag(f) => self.put(s, &Key::Flag(f), 1),
        }
    }

    fn reward(&self, s: &mut [i32], r: &Reward) {
        match *r {
            Reward::Item { id, count } => self.add(s, &Key::Item(id), count as i64),
            Reward::Money(n) => {
                if let Some(m) = self.money {
                    self.add_at(s, m, n as i64);
                }
            }
            Reward::Nothing => {}
        }
    }

    /// What `n` defeated enemies leave: their NeoPoints and drops (a drop with a chance taken as dropped).
    fn spoils(&self, s: &mut [i32], f: &le::Fight, n: u32) {
        if let Some(m) = self.money {
            self.add_at(s, m, f.money as i64 * n as i64);
        }
        for &(item, chance) in &f.drops {
            if chance > 0 {
                self.add(s, &Key::Item(item), n as i64);
            }
        }
    }

    /// A quest moved to step `to`, or on to its next (as play/quests.rs's quest_step).
    fn quest_step(&self, s: &mut [i32], name: &str, to: Option<u32>) {
        let (qk, sk) = (Key::Quest(name.to_string()), Key::Step(name.to_string()));
        let now = self.get(s, &sk).unwrap_or(0).max(0) as u32;
        let was = self.quest_is(s, name);
        if was == QuestIs::Done && to.is_none() {
            return;
        }
        let def = self.defs.get(name).map(|d| d.2);
        let target = match (to, def) {
            (Some(n), _) => n,
            (None, Some(q)) => q.step_after(now).unwrap_or_else(|| q.done_step()),
            (None, None) => now + 1,
        };
        let end = def.map(|q| q.done_step());
        let finish = end.is_some_and(|e| target >= e);
        let step = if finish { end.unwrap_or(target) } else { target };
        let from = if was == QuestIs::Done { step } else { now };
        let mut prizes = def.map_or_else(Vec::new, |q| q.passed(from, step));
        if finish && was != QuestIs::Done {
            prizes.extend(def.map_or(&[][..], |q| &q.rewards[..]).iter().copied());
        }
        self.put(s, &sk, step.min(i32::MAX as u32) as i32);
        self.put(s, &qk, if finish { 2 } else { 1 });
        for p in &prizes {
            self.prize(s, p);
        }
    }

    /// `quest NAME "TEXT"`: started (or started again), a quest of steps on its first.
    fn quest_start(&self, s: &mut [i32], name: &str) {
        let sk = Key::Step(name.to_string());
        self.put(s, &Key::Quest(name.to_string()), 1);
        if let Some(q) = self.defs.get(name).map(|d| d.2) {
            let (first, end) = (q.step_after(0).unwrap_or(1), q.done_step());
            let at = self.get(s, &sk).unwrap_or(0).max(0) as u32;
            if at == 0 || at >= end {
                self.put(s, &sk, first as i32);
            }
        }
    }

    /// `done NAME`.
    fn quest_done(&self, s: &mut [i32], name: &str) {
        let sk = Key::Step(name.to_string());
        let (from, was) = (self.get(s, &sk).unwrap_or(0).max(0) as u32, self.quest_is(s, name));
        self.put(s, &Key::Quest(name.to_string()), 2);
        if let Some(q) = self.defs.get(name).map(|d| d.2) {
            self.put(s, &sk, q.done_step() as i32);
            if was != QuestIs::Done {
                let mut prizes = q.passed(from, q.done_step());
                prizes.extend(q.rewards.iter().copied());
                for p in &prizes {
                    self.prize(s, p);
                }
            }
        }
    }

    /// One action. Returns whether the actions end there (a trip, a fight, the credits, the hero's death).
    fn act(&self, r: &mut Run, w: u32, a: &Action) -> bool {
        match a {
            Action::Warp { pack, .. } => {
                r.trip = Some(*pack);
                return true;
            }
            Action::Go { pack, .. } | Action::Exit { pack, .. } => {
                if *pack != w {
                    r.trip = Some(*pack);
                    return true;
                }
            }
            Action::LandDoor { .. } => {
                r.trip = Some(OUTSIDE);
                return true;
            }
            Action::Fight(id) => {
                if let Some(f) = self.fighting {
                    r.s[f] = *id as i32 + 1;
                }
                return true;
            }
            Action::Credits => {
                self.put(&mut r.s, &Key::Credits, 1);
                return true;
            }
            Action::Kill => return true,
            Action::Show(id) => self.put(&mut r.s, &Key::Shown(w, *id), 1),
            Action::Hide(id) => self.put(&mut r.s, &Key::Shown(w, *id), 0),
            Action::Flag { flag, on } => self.put(&mut r.s, &Key::Flag(*flag), *on as i32),
            Action::Set { name, n } => self.put(&mut r.s, &Key::Value(name.clone()), *n),
            // Part 88: the search takes a random value as its least.
            Action::Random { name, lo, .. } => self.put(&mut r.s, &Key::Value(name.clone()), *lo),
            Action::Add { name, n } => self.add(&mut r.s, &Key::Value(name.clone()), *n as i64),
            Action::Give { item, n } => self.add(&mut r.s, &Key::Item(*item), *n as i64),
            Action::Take { item, n } => self.add(&mut r.s, &Key::Item(*item), -(*n as i64)),
            Action::Money(n) => {
                if let Some(m) = self.money {
                    self.add_at(&mut r.s, m, *n as i64);
                }
            }
            Action::Quest { name, .. } => self.quest_start(&mut r.s, name),
            Action::Done(name) => self.quest_done(&mut r.s, name),
            Action::Step { name, to } => self.quest_step(&mut r.s, name, *to),
            Action::Spawn { id, on } => {
                if let Some(st) = self.slot(&Key::Spawn(w, *id)) {
                    let spent = self.get(&r.s, &Key::Spent(w, *id)) == Some(1);
                    if *on {
                        if r.s[st] == 0 && !spent {
                            r.s[st] = 1;
                        }
                    } else if r.s[st] == 1 {
                        r.s[st] = 0;
                    }
                }
            }
            Action::Shop { id, on } => self.put(&mut r.s, &Key::Shut(w, *id), (!*on) as i32),
            Action::Game { id, on } => {
                if let Some(Piece::Game(g)) = self.piece(w, *id) {
                    match g.kind {
                        GameKind::Delivery { item, count, .. } => {
                            self.put(&mut r.s, &Key::Game(w, *id), *on as i32);
                            self.put(&mut r.s, &Key::Delivery(w, *id), *on as i32);
                            if *on {
                                self.add(&mut r.s, &Key::Item(item), count as i64);
                            }
                        }
                        _ => self.put(&mut r.s, &Key::Game(w, *id), *on as i32),
                    }
                }
            }
            Action::Map { world, dig } => self.put(&mut r.s, &Key::Map(world.unwrap_or(w), *dig), 1),
            Action::Break(id) => self.breaks(r, w, *id),
            Action::Timer { name, seconds, repeat } => {
                let v = match seconds {
                    None => 0,
                    Some(_) if *repeat => 2,
                    Some(_) => 1,
                };
                self.put(&mut r.s, &Key::Timer(w, name.clone()), v);
            }
            _ => {}
        }
        false
    }

    /// A breakable broken, if it stands whole and its chain lets it.
    fn breaks(&self, r: &mut Run, w: u32, id: u32) {
        let Some(Piece::Breakable(b)) = self.piece(w, id) else { return };
        let Some(k) = self.slot(&Key::Broken(w, id)) else { return };
        if r.s[k] != 0 || b.after.is_some_and(|a| self.get(&r.s, &Key::Broken(w, a)) != Some(1)) {
            return;
        }
        r.s[k] = 1;
        self.reward(&mut r.s, &b.reward);
        r.haps.push(Hap::Broken(id));
    }

    /// A queue of actions run, each `if` the search can't decide tried both ways.
    fn exec(&self, r: Run, queue: &[Action], w: u32, src: Src, out: &mut Vec<Run>, budget: &mut usize) {
        let mut stack = vec![(r, queue.iter().cloned().collect::<std::collections::VecDeque<Action>>())];
        while let Some((mut r, mut q)) = stack.pop() {
            loop {
                let Some(a) = q.pop_front() else {
                    out.push(r);
                    break;
                };
                match a {
                    Action::If(tests) => {
                        let mut known = Some(true);
                        for t in &tests {
                            match self.test(&r.s, w, t) {
                                Some(false) => {
                                    known = Some(false);
                                    break;
                                }
                                None => {
                                    self.assume(w, src, t, true);
                                    known = None;
                                }
                                Some(true) => {}
                            }
                        }
                        match known {
                            Some(h) => le::branch(&mut q, h),
                            None => {
                                if *budget > 0 {
                                    *budget -= 1;
                                    let mut other = q.clone();
                                    le::branch(&mut other, false);
                                    stack.push((r.clone(), other));
                                }
                                le::branch(&mut q, true);
                            }
                        }
                    }
                    Action::Else | Action::End | Action::Or => {}
                    // Part 88: each part of a choose tried, as an if the search can't decide.
                    Action::Choose => {
                        let before = q.clone();
                        let parts = le::choose(&mut q, |_| 0);
                        for k in 1..parts {
                            if *budget == 0 {
                                break;
                            }
                            *budget -= 1;
                            let mut other = before.clone();
                            le::choose(&mut other, |_| k);
                            stack.push((r.clone(), other));
                        }
                    }
                    Action::Repeat(n) => le::repeat(&mut q, n.min(REPEATS)),
                    Action::Meanwhile => {
                        let body = le::take_block(&mut q);
                        for a in body.into_iter().rev() {
                            q.push_front(a);
                        }
                    }
                    a => {
                        if self.act(&mut r, w, &a) {
                            out.push(r);
                            break;
                        }
                    }
                }
            }
        }
    }

    /// The hero comes into world `to` (a world the search doesn't know: he is taken as coming back where he was).
    fn arrive(&self, s: &mut [i32], to: u32) {
        let from = s[self.world] as u32;
        let to = if self.worlds.contains_key(&to) { to } else { from };
        for w in [from, to] {
            if let Some(v) = self.visits.get(&w) {
                for &i in v {
                    s[i] = self.slots[i].init;
                }
            }
        }
        s[self.world] = to as i32;
        if let Some(f) = self.fighting {
            s[f] = 0;
        }
    }

    /// The events a run's happenings set off, and the `when` events that come true, run until nothing more runs.
    fn settle(&self, first: Run) -> Vec<Run> {
        let mut done = Vec::new();
        let mut work = vec![(first, 0usize)];
        let mut budget = SPLITS;
        while let Some((mut r, round)) = work.pop() {
            if let Some(to) = r.trip.take() {
                self.arrive(&mut r.s, to);
                r.haps = vec![Hap::Enter];
                r.moved = true;
            }
            let w = r.s[self.world] as u32;
            let Some(world) = self.worlds.get(&w) else {
                done.push(r);
                continue;
            };
            if round >= ROUNDS {
                let mut a = self.assumed.borrow_mut();
                if a.0.insert(usize::MAX) {
                    a.1.push(Note { world: Some(w), id: None, message: format!("events in world {w} set each other off more than {ROUNDS} times over; the search stopped following them there") });
                }
                done.push(r);
                continue;
            }
            let haps = std::mem::take(&mut r.haps);
            let mut picked = Vec::new();
            for (k, ev) in world.events.iter().enumerate() {
                if ev.e.trigger == Trigger::When {
                    let hold = self.holds(&r.s, w, &ev.e.tests, Src::Event(ev.id));
                    if let Some(h) = self.slot(&Key::Holding(w, ev.id)) {
                        if hold && r.s[h] == 0 && !self.spent(&r.s, w, ev.id, ev.e.once) {
                            picked.push(k);
                        }
                        r.s[h] = hold as i32;
                    }
                } else if haps.iter().any(|h| sets_off(&ev.e.trigger, ev.id, h)) && !self.spent(&r.s, w, ev.id, ev.e.once) && self.holds(&r.s, w, &ev.e.tests, Src::Event(ev.id)) {
                    picked.push(k);
                }
            }
            if picked.is_empty() {
                done.push(r);
                continue;
            }
            for &k in &picked {
                let ev = &world.events[k];
                self.mark(&mut r.s, w, ev.id, ev.e.once);
            }
            let mut runs = vec![r];
            for &k in &picked {
                let ev = &world.events[k];
                let mut next = Vec::new();
                for r in runs {
                    if r.trip.is_some() {
                        next.push(r);
                    } else {
                        self.exec(r, &ev.queue, w, Src::Event(ev.id), &mut next, &mut budget);
                    }
                }
                runs = next;
            }
            work.extend(runs.into_iter().map(|r| (r, round + 1)));
        }
        done
    }

    fn fire_label(&self, w: u32, id: u32, t: &Trigger) -> String {
        match t {
            Trigger::Area => format!("walk into event {id}'s area"),
            Trigger::Leave => format!("walk out of event {id}'s area"),
            Trigger::Hit => format!("hit event {id}'s area"),
            Trigger::Press(words) => format!("press Square for {} (event {id})", quoted(words)),
            Trigger::Enters(c) => format!("{} walks into event {id}'s area", self.who(w, *c)),
            Trigger::Died { .. } => format!("the hero dies (event {id})"),
            Trigger::Used { item: Some(i), .. } => format!("use item {i} (event {id})"),
            Trigger::Used { item: None, .. } => format!("use an item (event {id})"),
            Trigger::Switched { id: p, on } => format!("switch puzzle piece {p}{} (event {id})", match on {
                Some(true) => " on",
                Some(false) => " off",
                None => "",
            }),
            Trigger::Petpet(_) => format!("a petpet joins the hero (event {id})"),
            // Part 87: a button (a mode's taken as on: the solver doesn't follow modes).
            Trigger::Button { button, hold_ms, .. } => format!("{} {} (event {id})", if hold_ms.is_some() { "hold" } else { "press" }, le::button_word(*button)),
            t => format!("set off event {id} ({})", le::trigger_text(t)),
        }
    }

    /// Each way a move can go: its words, the piece it is at, and the state after it.
    fn apply(&self, s: &[i32], m: &Move) -> Vec<Outcome> {
        let w = m.world();
        let mut out = Vec::new();
        let mut r = Run::new(s);
        let (label, id): (String, Option<u32>) = match m {
            Move::Fire { id, .. } => {
                let Some(ev) = self.event(w, *id) else { return out };
                if self.spent(s, w, *id, ev.e.once) {
                    return out;
                }
                if let Trigger::Used { item: Some(i), instead } = ev.e.trigger {
                    if let Some(k) = self.slot(&Key::Item(i)) {
                        if r.s[k] < 1 {
                            return out;
                        }
                        if !instead {
                            r.s[k] -= 1;
                        }
                    }
                }
                r.haps.push(Hap::Event(*id));
                (self.fire_label(w, *id, &ev.e.trigger), Some(*id))
            }
            Move::Talk { who, .. } => return self.talk(s, w, Some(*who), None),
            Move::Town { name, .. } => return self.talk(s, w, None, Some(name)),
            Move::Pickup { id, item, maps, .. } => {
                let Some(k) = self.slot(&Key::Taken(w, *id)) else { return out };
                if r.s[k] != 0 || !self.shown(s, w, *id) {
                    return out;
                }
                r.s[k] = 1;
                for &d in maps {
                    self.put(&mut r.s, &Key::Map(w, d), 1);
                }
                if maps.is_empty() || *item != le::TREASURE_MAP {
                    self.add(&mut r.s, &Key::Item(*item), 1);
                }
                r.haps.push(Hap::Pickup(*id));
                let label = match self.name(w, *id) {
                    Some(n) => format!("pick up {n} (id {id})"),
                    None => format!("pick up item {item} (id {id})"),
                };
                (label, Some(*id))
            }
            Move::Buy { id, item, price, shop, .. } => {
                let Some(mk) = self.money else { return out };
                if !self.shown(s, w, *id) || r.s[mk] < *price {
                    return out;
                }
                if let Some(sh) = shop {
                    if self.get(s, &Key::Shut(w, *sh)) == Some(1) {
                        return out;
                    }
                    if let Some(Piece::Shop(p)) = self.piece(w, *sh) {
                        if p.keeper.is_some_and(|k| !self.present(s, w, k)) {
                            return out;
                        }
                    }
                }
                if let Some(k) = self.slot(&Key::Sold(w, *id)) {
                    if r.s[k] >= self.slots[k].hi {
                        return out;
                    }
                    r.s[k] += 1;
                }
                r.s[mk] -= *price;
                self.add(&mut r.s, &Key::Item(*item), 1);
                r.haps.push(Hap::Bought(*id, *shop));
                (format!("buy item {item} (id {id}) for {price} NP"), Some(*id))
            }
            Move::Open { id, .. } => {
                let (Some(Piece::Chest(c)), Some(k)) = (self.piece(w, *id), self.slot(&Key::Opened(w, *id))) else { return out };
                if r.s[k] != 0 {
                    return out;
                }
                if c.key > 0 {
                    match self.slot(&Key::Item(c.key)) {
                        Some(i) if r.s[i] >= 1 => r.s[i] = 0,
                        _ => return out,
                    }
                }
                r.s[k] = 1;
                self.reward(&mut r.s, &c.reward);
                let label = if c.key > 0 { format!("open chest {id} with its key (item {})", c.key) } else { format!("open chest {id}") };
                (label, Some(*id))
            }
            Move::Locked { id, .. } => {
                let Some(Piece::Chest(c)) = self.piece(w, *id) else { return out };
                if self.get(s, &Key::Opened(w, *id)) == Some(1) || self.get(s, &Key::Item(c.key)).unwrap_or(0) > 0 {
                    return out;
                }
                r.haps.push(Hap::Locked(*id));
                (format!("try to open chest {id} without its key (item {})", c.key), Some(*id))
            }
            Move::Break { id, .. } => {
                self.breaks(&mut r, w, *id);
                if r.haps.is_empty() {
                    return out;
                }
                (format!("break breakable {id}"), Some(*id))
            }
            Move::Dig { id, .. } => {
                let (Some(Piece::Dig(d)), Some(map), Some(dug)) = (self.piece(w, *id), self.slot(&Key::Map(w, *id)), self.slot(&Key::Dug(w, *id))) else { return out };
                if r.s[map] != 1 || r.s[dug] != 0 {
                    return out;
                }
                r.s[dug] = 1;
                self.reward(&mut r.s, &d.reward);
                r.haps.push(Hap::Dug(*id));
                (format!("dig up dig site {id}"), Some(*id))
            }
            Move::Defeat { id, .. } => {
                let (Some(Piece::Added(a)), Some(k)) = (self.piece(w, *id), self.slot(&Key::Down(w, *id))) else { return out };
                if r.s[k] != 0 || !self.shown(s, w, *id) {
                    return out;
                }
                r.s[k] = 1;
                self.spoils(&mut r.s, &a.fight, 1);
                r.haps.push(Hap::Defeat(*id));
                (format!("defeat {}", self.who(w, *id)), Some(*id))
            }
            Move::Wave { id, .. } => {
                let (Some(Piece::Spawner(sp)), Some(st), Some(wv)) = (self.piece(w, *id), self.slot(&Key::Spawn(w, *id)), self.slot(&Key::Waves(w, *id))) else { return out };
                let spent = self.get(s, &Key::Spent(w, *id)) == Some(1);
                if spent || r.s[st] == 2 || (r.s[st] == 0 && sp.off) || sp.waves == 0 {
                    return out;
                }
                let k = r.s[wv] + 1;
                r.s[wv] = k;
                r.s[st] = if k as u32 >= sp.waves { 2 } else { 1 };
                if k as u32 >= sp.waves && sp.fight.stays {
                    self.put(&mut r.s, &Key::Spent(w, *id), 1);
                }
                self.spoils(&mut r.s, &sp.fight, sp.count);
                r.haps.push(Hap::Cleared(*id, k as u32));
                let label = if sp.waves > 1 { format!("defeat wave {k} of {} at spawner {id}", sp.waves) } else { format!("defeat the wave at spawner {id}") };
                (label, Some(*id))
            }
            Move::Boss { id, lose, .. } => {
                let (Some(Piece::Boss(b)), Some(k)) = (self.piece(w, *id), self.slot(&Key::Beaten(w, *id))) else { return out };
                let fighting = self.fighting.map_or(0, |f| s[f]);
                if s[k] != 0 || !self.shown(s, w, *id) || (b.near <= 0.0 && fighting != *id as i32 + 1) {
                    return out;
                }
                let name = le::BOSS_FIGHTS.get(b.fight as usize).copied().unwrap_or("?");
                let mut won = r.clone();
                won.s[k] = 1;
                if let Some(f) = self.fighting {
                    won.s[f] = 0;
                }
                won.haps.push(Hap::Defeat(*id));
                for x in self.settle(won) {
                    out.push((format!("beat boss {id} ({name})"), Some(*id), x.s));
                }
                if *lose {
                    if let Some(f) = self.fighting {
                        r.s[f] = 0;
                    }
                    r.haps.push(Hap::Lost(*id));
                    for x in self.settle(r) {
                        out.push((format!("lose to boss {id} ({name})"), Some(*id), x.s));
                    }
                }
                return out;
            }
            Move::Game { id, won, lost, .. } => {
                let (Some(Piece::Game(g)), Some(k)) = (self.piece(w, *id), self.slot(&Key::Game(w, *id))) else { return out };
                if s[k] != 1 {
                    return out;
                }
                if g.off {
                    r.s[k] = 0;
                }
                for (yes, hap, word) in [(*won, Hap::Won(*id), "win"), (*lost, Hap::Lost(*id), "lose")] {
                    if yes {
                        let mut x = r.clone();
                        x.haps.push(hap);
                        for y in self.settle(x) {
                            out.push((format!("{word} game {id} ({})", g.kind.word()), Some(*id), y.s));
                        }
                    }
                }
                return out;
            }
            Move::Timer { name, .. } => {
                let Some(k) = self.slot(&Key::Timer(w, name.clone())) else { return out };
                if r.s[k] == 0 {
                    return out;
                }
                if r.s[k] == 1 {
                    r.s[k] = 0;
                }
                r.haps.push(Hap::Timer(name.clone()));
                (format!("wait for timer {name} to run out"), None)
            }
            Move::Door { id, .. } => {
                let Some(Piece::Door(d)) = self.piece(w, *id) else { return out };
                let to = match &d.to {
                    Action::Go { pack, point } | Action::Exit { pack, point } => format!(" to point {point} of world {pack}"),
                    Action::Warp { pack, entry } => format!(" to world {pack} (entry {entry})"),
                    Action::LandDoor { door } => format!(" (the land's door {door})"),
                    _ => String::new(),
                };
                let target = match &d.to {
                    Action::Go { pack, .. } | Action::Exit { pack, .. } | Action::Warp { pack, .. } => Some(*pack),
                    _ => None,
                };
                let back = if target.is_none_or(|p| !self.worlds.contains_key(&p)) { " and come back (a new visit)" } else { "" };
                let mut runs = Vec::new();
                let mut budget = SPLITS;
                self.exec(r, std::slice::from_ref(&d.to), w, Src::Door(*id), &mut runs, &mut budget);
                for r in runs {
                    for x in self.settle(r) {
                        out.push((format!("go through door {id}{to}{back}"), Some(*id), x.s));
                    }
                }
                return out;
            }
            Move::Again { how, .. } => {
                r.trip = Some(w);
                (how.clone(), None)
            }
        };
        for x in self.settle(r) {
            out.push((label.clone(), id, x.s));
        }
        out
    }

    /// Talking to a character (or one of the world's own townsfolk): its conversation that can be had (the lowest id),
    /// its talk events, a delivery; then each way through the conversation's choices.
    fn talk(&self, s: &[i32], w: u32, who: Option<u32>, town: Option<&str>) -> Vec<Outcome> {
        let world = &self.worlds[&w];
        if who.is_some_and(|c| !self.present(s, w, c)) {
            return Vec::new();
        }
        let is_who = |t: &Tree| match (&t.t.who, who, town) {
            (TalkWho::Added(x), Some(c), _) => *x == c,
            (TalkWho::Town(n), _, Some(m)) => n.trim().eq_ignore_ascii_case(m.trim()),
            _ => false,
        };
        let tree = world.trees.iter().find(|t| is_who(t) && self.tree_ok(s, w, t));
        let mut r = Run::new(s);
        if let Some(t) = tree {
            self.mark(&mut r.s, w, t.id, t.t.once);
        }
        let label = match (who, town) {
            (Some(c), _) => {
                r.haps.push(Hap::Talk(c));
                self.deliver(&mut r, w, c);
                format!("talk to {}", self.who(w, c))
            }
            (_, Some(n)) => {
                r.haps.push(Hap::Town(n.to_string()));
                format!("talk to {n}")
            }
            _ => return Vec::new(),
        };
        let id = who.or(tree.map(|t| t.id));
        let first = self.settle(r);
        let mut out = Vec::new();
        let Some(t) = tree else {
            for x in first {
                out.push((label.clone(), id, x.s));
            }
            return out;
        };
        for p in &t.paths {
            let mut runs = first.clone();
            for (n, q) in &p.nodes {
                let mut next = Vec::new();
                for r in runs {
                    if r.moved {
                        next.push(r);
                        continue;
                    }
                    let mut ran = Vec::new();
                    let mut budget = SPLITS;
                    self.exec(r, q, w, Src::Node(t.id, *n), &mut ran, &mut budget);
                    for x in ran {
                        next.extend(self.settle(x));
                    }
                }
                runs = next;
            }
            let l = if p.choices.is_empty() { label.clone() } else { format!("{label}, choose {}", p.choices.iter().map(|c| quoted(c)).collect::<Vec<_>>().join(" then ")) };
            for x in runs {
                out.push((l.clone(), id, x.s));
            }
        }
        out
    }

    /// A delivery's giver or receiver talked to.
    fn deliver(&self, r: &mut Run, w: u32, c: u32) {
        for (&gid, p) in &self.worlds[&w].e.pieces {
            let Piece::Game(g) = p else { continue };
            let GameKind::Delivery { item, count, from, to } = g.kind else { continue };
            let st = self.get(&r.s, &Key::Delivery(w, gid)).unwrap_or(0);
            let on = self.get(&r.s, &Key::Game(w, gid)).unwrap_or(1) == 1;
            if st == 0 && on && from == Some(c) {
                self.put(&mut r.s, &Key::Delivery(w, gid), 1);
                self.add(&mut r.s, &Key::Item(item), count as i64);
            } else if st == 1 && to == c && self.get(&r.s, &Key::Item(item)).unwrap_or(0) > 0 {
                self.put(&mut r.s, &Key::Item(item), 0);
                self.put(&mut r.s, &Key::Delivery(w, gid), 2);
                r.haps.push(Hap::Won(gid));
            }
        }
    }

    /// The search, breadth first, to the bound.
    fn search(&self, most: usize) -> Search {
        let mut se = Search::default();
        let mut seen: HashMap<Rc<[i32]>, u32> = HashMap::new();
        let mut label_ix: HashMap<(String, u32, Option<u32>), u32> = HashMap::new();
        let mut insert = |se: &mut Search, t: Vec<i32>, from: u32, label: (String, u32, Option<u32>)| -> u32 {
            if let Some(&i) = seen.get(&t[..]) {
                return i;
            }
            let l = *label_ix.entry(label.clone()).or_insert_with(|| {
                se.labels.push(label);
                (se.labels.len() - 1) as u32
            });
            let i = se.states.len() as u32;
            let rc: Rc<[i32]> = t.into();
            seen.insert(rc.clone(), i);
            se.states.push(rc);
            se.parent.push((from, l));
            i
        };
        let first = Run { s: self.init(), haps: vec![Hap::Enter], trip: None, moved: false };
        for r in self.settle(first) {
            insert(&mut se, r.s, NONE, (format!("come into world {}", self.start), self.start, None));
        }
        let mut head = 0;
        while head < se.states.len() && se.states.len() < most {
            let s = se.states[head].clone();
            let w = s[self.world] as u32;
            let over = self.get(&s, &Key::Credits) == Some(1);
            if let (Some(moves), false) = (self.moves.get(&w), over) {
                for m in moves {
                    for (label, id, t) in self.apply(&s, m) {
                        if t[..] == s[..] {
                            continue;
                        }
                        let to = insert(&mut se, t, head as u32, (label, w, id));
                        se.edges.push((head as u32, to));
                    }
                }
            }
            head += 1;
        }
        se.bounded = head < se.states.len();
        se
    }

    /// What changed from one state to the next, in words.
    fn effects(&self, a: &[i32], b: &[i32]) -> Vec<String> {
        let mut out = Vec::new();
        if a[self.world] != b[self.world] {
            out.push(format!("now in world {}", b[self.world]));
        }
        for name in &self.quests {
            let (Some(qi), Some(si)) = (self.slot(&Key::Quest(name.clone())), self.slot(&Key::Step(name.clone()))) else { continue };
            if a[qi] == b[qi] && a[si] == b[si] {
                continue;
            }
            out.push(if b[qi] == 2 && a[qi] != 2 {
                format!("quest {} done", quoted(name))
            } else if b[si] != a[si] && b[qi] == 1 {
                format!("quest {} step {}", quoted(name), b[si])
            } else if b[qi] == 1 && a[qi] != 1 {
                format!("quest {} starts", quoted(name))
            } else {
                format!("quest {} {}", quoted(name), ["new", "under way", "done"][b[qi].clamp(0, 2) as usize])
            });
        }
        for (i, k) in self.keys.iter().enumerate() {
            if a[i] == b[i] {
                continue;
            }
            match k {
                Key::Flag(f) => out.push(format!("flag {f} {}", if b[i] == 1 { "on" } else { "off" })),
                Key::Value(n) => out.push(format!("value {n} {}", b[i])),
                Key::Item(id) => out.push(format!("item {id} held {}", b[i])),
                Key::Money => out.push(format!("{} NP", b[i])),
                Key::Credits => out.push("the credits roll".into()),
                _ => {}
            }
        }
        out
    }

    /// The moves from the start to state `i`, in words.
    fn moves_to(&self, se: &Search, i: u32) -> Vec<String> {
        let mut out = Vec::new();
        let mut at = i;
        loop {
            let (p, l) = se.parent[at as usize];
            out.push(se.labels[l as usize].0.clone());
            if p == NONE {
                break;
            }
            at = p;
        }
        out.reverse();
        out
    }

    /// The way from the start to state `i`.
    fn way(&self, se: &Search, i: u32) -> Vec<WayStep> {
        let mut chain = Vec::new();
        let mut at = i;
        loop {
            let (p, l) = se.parent[at as usize];
            chain.push((at, l));
            if p == NONE {
                break;
            }
            at = p;
        }
        chain.reverse();
        let init = self.init();
        let mut prev: &[i32] = &init;
        let mut out = Vec::new();
        for (st, l) in chain {
            let (label, w, id) = &se.labels[l as usize];
            let now = &se.states[st as usize][..];
            let eff = self.effects(prev, now);
            let text = if eff.is_empty() { label.clone() } else { format!("{label}: {}", eff.join(", ")) };
            out.push(WayStep { world: *w, id: *id, text });
            prev = now;
        }
        out
    }

    fn answers(&self, se: &Search, most: usize) -> Answers {
        let mut a = Answers { worlds: self.worlds.keys().copied().collect(), start: self.start, states: se.states.len(), most, bounded: se.bounded, ..Answers::default() };
        a.goals = self.quests.iter().map(|q| format!("quest {} done", quoted(q))).collect();
        if self.credits {
            a.goals.push("the credits roll".into());
        }
        let all: Vec<&[i32]> = se.states.iter().map(|s| &s[..]).collect();
        let n = se.states.len();
        let (mut fwd, mut back): (Vec<Vec<u32>>, Vec<Vec<u32>>) = (vec![Vec::new(); n], vec![Vec::new(); n]);
        if !se.bounded {
            for &(x, y) in &se.edges {
                fwd[x as usize].push(y);
                back[y as usize].push(x);
            }
        }
        let over = |s: &[i32]| self.get(s, &Key::Credits) == Some(1);
        let mut dynamic = Vec::new();
        for name in &self.quests {
            let (qi, si) = (self.ix[&Key::Quest(name.clone())], self.ix[&Key::Step(name.clone())]);
            let def = self.defs.get(name);
            let mut qa = QuestAnswer { name: name.clone(), world: def.map_or(self.start, |d| d.0), id: def.map(|d| d.1), steps: def.map_or_else(Vec::new, |d| d.2.steps.keys().copied().collect()), ..QuestAnswer::default() };
            let mut reached = BTreeSet::new();
            let mut first_done = None;
            for (i, s) in all.iter().enumerate() {
                if s[qi] > 0 {
                    qa.started = true;
                }
                if s[qi] == 1 {
                    reached.insert(s[si].max(0) as u32);
                }
                if s[qi] == 2 && first_done.is_none() {
                    first_done = Some(i as u32);
                }
            }
            qa.reached = reached.into_iter().collect();
            qa.done = first_done.is_some();
            if let Some(i) = first_done {
                qa.way = self.way(se, i);
            }
            if !qa.done {
                let st = self.stuck(name, &all);
                let message = format!("quest {} {}: {}", quoted(name), st.what, st.why);
                if se.bounded {
                    dynamic.push(Finding { kind: "bound", world: st.world, id: st.id, message: format!("{message} (within the {n} states looked at)"), fix: format!("{}; or look further (--most)", st.fix) });
                } else {
                    dynamic.push(Finding { kind: if st.unstarted { "start" } else { "step" }, world: st.world, id: st.id, message, fix: st.fix });
                }
            } else if !se.bounded {
                // An order of doing things after which it can't be finished any more.
                let mut good = vec![false; n];
                let mut stack: Vec<u32> = (0..n as u32).filter(|&i| all[i as usize][qi] == 2).collect();
                for &i in &stack {
                    good[i as usize] = true;
                }
                while let Some(x) = stack.pop() {
                    for &p in &back[x as usize] {
                        if !good[p as usize] {
                            good[p as usize] = true;
                            stack.push(p);
                        }
                    }
                }
                if let Some(lock) = (0..n).find(|&i| !good[i] && all[i][qi] != 2 && !over(all[i])) {
                    let mut seen = vec![false; n];
                    let mut stack = vec![lock as u32];
                    seen[lock] = true;
                    let mut closure = Vec::new();
                    while let Some(x) = stack.pop() {
                        closure.push(all[x as usize]);
                        for &y in &fwd[x as usize] {
                            if !seen[y as usize] {
                                seen[y as usize] = true;
                                stack.push(y);
                            }
                        }
                    }
                    let words = self.moves_to(se, lock as u32);
                    let tail = if words.len() > 6 { format!("... → {}", words[words.len() - 6..].join(" → ")) } else { words.join(" → ") };
                    let st = self.stuck(name, &closure);
                    let l = se.parent[lock].1 as usize;
                    let last = (se.labels[l].1, se.labels[l].2);
                    dynamic.push(Finding {
                        kind: "lock",
                        world: last.0,
                        id: last.1.or(st.id),
                        message: format!("quest {} can be locked for good: after {tail}, it {}: {}", quoted(name), st.what, st.why),
                        fix: st.fix,
                    });
                }
            }
            a.quests.push(qa);
        }
        let goal = |s: &[i32]| self.quests.iter().all(|q| s[self.ix[&Key::Quest(q.clone())]] == 2) && (!self.credits || over(s));
        if a.goals.is_empty() {
            a.finished = true;
        } else if let Some(i) = all.iter().position(|s| goal(s)) {
            a.finished = true;
            a.way = self.way(se, i as u32);
        }
        a.findings = dynamic;
        a.findings.extend(self.findings.iter().cloned());
        a.notes = self.notes.clone();
        a.notes.extend(self.assumed.borrow().1.iter().cloned());
        if se.bounded {
            a.notes.push(Note { world: None, id: None, message: format!("the search stopped at its bound of {most} states: what it didn't reach may still be reachable") });
        }
        a
    }

    /// The things that would move quest `name` to `target`.
    fn providers(&self, name: &str, target: Target) -> Vec<&Act<'a>> {
        let def = self.defs.get(name).map(|d| d.2);
        self.acts
            .iter()
            .filter(|x| !matches!(x.src, Src::Door(_)))
            .filter(|x| match (x.a, target) {
                (Action::Step { name: n, .. } | Action::Quest { name: n, .. } | Action::Done(n), Target::Start) => n == name,
                (Action::Step { name: n, to: Some(t) }, Target::Step(k)) => n == name && *t >= k,
                (Action::Step { name: n, to: Some(t) }, Target::Done) => n == name && def.is_some_and(|d| *t >= d.done_step()),
                (Action::Step { name: n, to: None } | Action::Done(n), Target::Step(_) | Target::Done) => n == name,
                (Action::Quest { name: n, .. }, Target::Step(k)) => n == name && def.is_some_and(|d| d.step_after(0).unwrap_or(1) == k),
                _ => false,
            })
            .collect()
    }

    /// Why quest `name` gets no further in these states (the ones a lock leaves, or all of them).
    fn stuck(&self, name: &str, ctx: &[&[i32]]) -> Stuck {
        let (qi, si) = (self.ix[&Key::Quest(name.to_string())], self.ix[&Key::Step(name.to_string())]);
        let def = self.defs.get(name);
        let active: Vec<&[i32]> = ctx.iter().copied().filter(|s| s[qi] == 1).collect();
        let (target, m) = if active.is_empty() {
            (Target::Start, 0)
        } else {
            let m = active.iter().map(|s| s[si]).max().unwrap_or(0).max(0) as u32;
            match def.and_then(|d| d.2.step_after(m)) {
                Some(k) => (Target::Step(k), m),
                None => (Target::Done, m),
            }
        };
        let mut here: Vec<&[i32]> = match target {
            Target::Start => ctx.iter().copied().filter(|s| s[qi] == 0).collect(),
            _ => active.iter().copied().filter(|s| s[si] == m as i32).collect(),
        };
        if here.is_empty() {
            here = ctx.to_vec();
        }
        let what = match target {
            Target::Start => "never starts".to_string(),
            Target::Step(k) => {
                let text = def.and_then(|d| d.2.steps.get(&k)).map(|s| s.text.trim()).filter(|t| !t.is_empty());
                // Part 124: a step done in another world than its quest line's says which.
                let far = def.and_then(|d| d.2.steps.get(&k)?.world.filter(|w| *w != d.0));
                format!("can't reach step {k}{}{}", text.map_or(String::new(), |t| format!(" ({})", quoted(t))), far.map_or(String::new(), |w| format!(" in world {w}")))
            }
            Target::Done => "can't be finished".to_string(),
        };
        let verb = match target {
            Target::Start => "would start it",
            Target::Step(_) => "would move it on",
            Target::Done => "would finish it",
        };
        let (w0, id0) = def.map_or((self.start, None), |d| (d.0, Some(d.1)));
        let mut provs = self.providers(name, target);
        // One that runs only once the quest is there already can't be what gets it there: the others first.
        provs.sort_by_key(|p| self.circular(p, name, target));
        // What moved it to where it is: the place to put what is missing.
        let prev = if m > 0 {
            let before = self.providers(name, Target::Step(m));
            let exact = before.iter().find(|x| matches!(x.a, Action::Step { to: Some(t), .. } if *t == m)).copied();
            exact.or_else(|| before.iter().find(|x| !provs.iter().any(|p| std::ptr::eq(*p, **x))).copied())
        } else {
            None
        };
        let qn = quoted(name);
        if provs.is_empty() {
            let (why, fix) = match target {
                Target::Start => ("nothing starts it".to_string(), format!("start it with `step {qn} 1` in an event's or a conversation's actions")),
                Target::Step(k) => (format!("nothing moves it to step {k}"), format!("move it on with `step {qn} next` in the actions of whatever ends step {m}")),
                Target::Done => ("nothing finishes it".to_string(), format!("finish it with `step {qn} next` (or `done {qn}`) in the actions of whatever ends its last step")),
            };
            // Part 124: the step it is stuck on done in another world than its quest line's: what ends it is there.
            let far = match target {
                Target::Step(_) | Target::Done if m > 0 => def.and_then(|d| d.2.steps.get(&m)?.world).filter(|w| *w != w0),
                _ => None,
            };
            let (world, id, fix) = match far {
                Some(w) => (w, None, format!("{fix} (step {m} is done in world {w})")),
                None => (w0, id0, fix),
            };
            return Stuck { what, why, fix, world, id, unstarted: target == Target::Start };
        }
        for p in &provs {
            if let Some((why, fix)) = self.why_src(p, &here, prev) {
                return Stuck { what, why: format!("{} {verb}, but {why}", self.src_text(p.w, p.src)), fix, world: p.w, id: Some(p.src.id()), unstarted: false };
            }
        }
        let p = provs[0];
        Stuck {
            what,
            why: format!("{} {verb}, but the search found no order of doing things that sets it off then", self.src_text(p.w, p.src)),
            fix: format!("check what sets off {} and its tests", self.src_short(p.w, p.src)),
            world: p.w,
            id: Some(p.src.id()),
            unstarted: false,
        }
    }

    /// Whether the actions at `p` run only once quest `name` is at `target` or past it (a test of its own step or state
    /// that no earlier step passes).
    fn circular(&self, p: &Act, name: &str, target: Target) -> bool {
        let own: &[Test] = match p.src {
            Src::Event(id) => self.event(p.w, id).map_or(&[], |e| &e.e.tests[..]),
            Src::Talk(id) | Src::Node(id, _) => self.tree(p.w, id).map_or(&[], |t| &t.t.tests[..]),
            Src::Door(_) => &[],
        };
        let before = match target {
            Target::Start => None,
            Target::Step(k) => Some(k as i32),
            Target::Done => self.defs.get(name).map(|d| d.2.done_step() as i32),
        };
        let tests = own.iter().chain(p.ifs.iter().filter(|(_, then)| *then).flat_map(|(t, _)| t.iter()));
        tests.into_iter().any(|t| match (t, before) {
            (Test::Quest { name: n, is }, _) if n == name => match target {
                Target::Start => *is != QuestIs::New,
                _ => *is == QuestIs::Done,
            },
            (Test::Step { name: n, op, n: v }, Some(k)) if n == name => !(0..k).any(|s| op.holds(s, *v)),
            _ => false,
        })
    }

    /// Why the actions at `p` never run in these states, if the search can tell.
    fn why_src(&self, p: &Act, here: &[&[i32]], prev: Option<&Act>) -> Option<(String, String)> {
        let w = p.w;
        let at: Vec<&[i32]> = here.iter().copied().filter(|s| s[self.world] as u32 == w).collect();
        if at.is_empty() {
            return Some((format!("the hero is never in world {w} then"), format!("give the hero a way to world {w} (a door, `go` or `warp`)")));
        }
        // Part 74: the piece that sets it off is where the hero can't get to.
        if let Some((_, why, fix)) = self.src_unreached(w, p.src) {
            return Some((format!("the hero can't get there: {why}"), fix));
        }
        match p.src {
            Src::Event(id) => {
                let ev = self.event(w, id)?;
                if let Some(r) = self.spent_why(&at, w, id, ev.e.once, &format!("event {id}")) {
                    return Some(r);
                }
                if let Some(r) = self.trigger_why(&at, w, &ev.e.trigger) {
                    return Some(r);
                }
                if let Some(r) = self.tests_why(&at, w, &ev.e.tests, "its test", prev) {
                    return Some(r);
                }
            }
            Src::Node(t, n) => {
                let tree = self.tree(w, t)?;
                if let TalkWho::Added(c) = tree.t.who {
                    if let Some(r) = self.who_why(&at, w, c) {
                        return Some(r);
                    }
                }
                if let Some(r) = self.spent_why(&at, w, t, tree.t.once, &format!("talk {t}")) {
                    return Some(r);
                }
                if let Some(r) = self.tests_why(&at, w, &tree.t.tests, &format!("talk {t}'s test"), prev) {
                    return Some(r);
                }
                let ok: Vec<&[i32]> = at.iter().copied().filter(|s| self.tree_ok(s, w, tree)).collect();
                if !ok.is_empty() {
                    if let Some(lower) = self.worlds[&w].trees.iter().filter(|x| x.id < t && x.t.who == tree.t.who).find(|x| ok.iter().all(|s| self.tree_ok(s, w, x))) {
                        let l = lower.id;
                        return Some((
                            format!("talk {l} comes first: it is with the same one, has the lower id and can be had then too, so talk {t} never starts"),
                            format!("give talk {l} a test that keeps it from being had then, or give talk {t} the lower id"),
                        ));
                    }
                }
                if !tree.paths.iter().any(|path| path.nodes.iter().any(|(m, _)| *m == n)) {
                    return Some((format!("node {n} can't be reached in talk {t}"), format!("lead to it from another node of talk {t} (`then {n}` or a choice)")));
                }
            }
            _ => {}
        }
        for (tests, other) in &p.ifs {
            if !other {
                if let Some(r) = self.tests_why(&at, w, tests, "the `if` round it tests", prev) {
                    return Some(r);
                }
            } else if at.iter().all(|s| tests.iter().all(|t| self.test(s, w, t) == Some(true))) {
                let text = tests.iter().map(le::test_text).collect::<Vec<_>>().join(" and ");
                return Some((format!("it is on the `else` side of `if {text}`, which always holds then"), "move it out of the `else`, or change the `if`'s tests".into()));
            }
        }
        None
    }

    /// The piece the hero must get to for the actions at `src` to run (an event's area or the piece its trigger
    /// names, a conversation's character, a door), when the atlas says he can't (part 74): its id, why and the fix.
    fn src_unreached(&self, w: u32, src: Src) -> Option<(u32, String, String)> {
        let id = match src {
            Src::Event(id) => match self.piece(w, id) {
                Some(Piece::Event(e)) => match &e.trigger {
                    Trigger::Pickup(p) | Trigger::Talk(p) | Trigger::Defeat(p) | Trigger::Broken(p) | Trigger::Dug(p) | Trigger::Locked(p) | Trigger::Won(p) | Trigger::Lost(p) => *p,
                    Trigger::Cleared { id: s, .. } => *s,
                    Trigger::Bought(Some(b)) => *b,
                    t if t.has_area() => id,
                    _ => return None,
                },
                _ => return None,
            },
            Src::Talk(t) | Src::Node(t, _) => match self.piece(w, t) {
                Some(Piece::Talk(x)) => match x.who {
                    TalkWho::Added(c) => c,
                    TalkWho::Town(_) => return None,
                },
                _ => return None,
            },
            Src::Door(d) => d,
        };
        self.atlas.unreached(w, id).map(|(why, fix)| (id, why, fix))
    }

    /// What the hero can't get to among the places that would set off these actions (part 74), as a clause to add to
    /// a reason ("but the hero can't get to what sets them off: ...") and the fix; None when he gets to them all.
    fn unreached_of(&self, srcs: &[&Act]) -> Option<(String, String)> {
        let each: Vec<Option<(u32, String, String)>> = srcs.iter().map(|x| self.src_unreached(x.w, x.src)).collect();
        let all = each.iter().all(Option::is_some);
        let mut seen = BTreeSet::new();
        let lost: Vec<(u32, String, String)> = each.into_iter().flatten().filter(|(id, ..)| seen.insert(*id)).collect();
        if lost.is_empty() {
            return None;
        }
        let whys = lost.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join("; ");
        let fixes = lost.iter().map(|x| x.2.clone()).collect::<Vec<_>>().join("; ");
        Some((format!("{} the hero can't get to {}: {whys}", if all { "but" } else { "and" }, if all { "what sets them off" } else { "some of what sets them off" }), fixes))
    }

    fn spent_why(&self, at: &[&[i32]], w: u32, id: u32, once: Once, what: &str) -> Option<(String, String)> {
        match once {
            Once::Ever if at.iter().all(|s| self.get(s, &Key::Ran(w, id)) == Some(1)) => {
                Some((format!("{what} runs only once (`once ever`) and has run before then"), format!("drop the `once ever` from {what}, or give the hero another way to do this")))
            }
            Once::Visit if at.iter().all(|s| self.get(s, &Key::Had(w, id)) == Some(1)) => {
                Some((format!("{what} runs once a visit (`once`) and has run before then"), format!("drop the `once` from {what}")))
            }
            _ => None,
        }
    }

    fn who_why(&self, at: &[&[i32]], w: u32, c: u32) -> Option<(String, String)> {
        match self.piece(w, c) {
            Some(Piece::Added(a)) if matches!(a.thing, Thing::Character { .. }) => {
                if at.iter().all(|s| !self.shown(s, w, c)) {
                    Some((format!("{} is hidden then, and nothing shows it", self.who(w, c)), format!("show it (`show {c}`) in an event that runs before this, or drop its `hidden`")))
                } else if at.iter().all(|s| self.get(s, &Key::Down(w, c)) == Some(1)) {
                    Some((format!("{} has been defeated before then", self.who(w, c)), "keep it from being defeated first, or move this to another character".into()))
                } else {
                    None
                }
            }
            _ => Some((format!("piece {c} isn't a character the hero can talk to"), "name an added character (`add ID character REGION RECORD at ...`)".into())),
        }
    }

    fn trigger_why(&self, at: &[&[i32]], w: u32, t: &Trigger) -> Option<(String, String)> {
        let started = |f: &dyn Fn(&Action) -> bool| self.acts.iter().any(|x| x.w == w && f(x.a));
        match t {
            Trigger::Pickup(p) => match self.piece(w, *p) {
                Some(Piece::Added(a)) if matches!(a.thing, Thing::Item { .. }) && a.sale.is_none() => {
                    if at.iter().all(|s| self.get(s, &Key::Taken(w, *p)) == Some(1)) {
                        Some((format!("item piece {p} has been picked up before then (a pickup happens once)"), "let it move the quest on whenever it is picked up (drop the test), or add another item".into()))
                    } else if at.iter().all(|s| !self.shown(s, w, *p)) {
                        Some((format!("item piece {p} is hidden then, and nothing shows it"), format!("show it (`show {p}`) in an event that runs before this, or drop its `hidden`")))
                    } else {
                        None
                    }
                }
                _ => Some((format!("piece {p} isn't an item lying in the world to pick up"), "name an added item (`add ID item N at ...`) after `pickup`".into())),
            },
            Trigger::Talk(c) => self.who_why(at, w, *c),
            Trigger::Defeat(c) => match self.piece(w, *c) {
                Some(Piece::Added(_)) => {
                    if !self.defeatable(w, *c) {
                        Some((format!("{} isn't an enemy, so it can't be defeated", self.who(w, *c)), "use an enemy's character record (--level-catalog character), or another trigger".into()))
                    } else {
                        self.who_why(at, w, *c)
                    }
                }
                Some(Piece::Boss(b)) => {
                    if b.near <= 0.0 && !started(&|a| matches!(a, Action::Fight(f) if f == c)) {
                        Some((format!("boss {c}'s fight never starts: its `near` is 0 and no `fight {c}` action starts it"), format!("give it a `near` distance, or start it with `fight {c}` in an event")))
                    } else if at.iter().all(|s| !self.shown(s, w, *c)) {
                        Some((format!("boss {c} is hidden then, and nothing shows it"), format!("show it (`show {c}`) in an event that runs before this")))
                    } else {
                        None
                    }
                }
                _ => Some((format!("piece {c} isn't a character or a boss to defeat"), "name an added enemy or a boss after `defeat`".into())),
            },
            Trigger::Cleared { id: sp, wave } => match self.piece(w, *sp) {
                Some(Piece::Spawner(x)) => {
                    if let Some(k) = wave.filter(|k| *k == 0 || *k > x.waves) {
                        Some((format!("spawner {sp} has {} wave(s), so no wave {k}", x.waves), format!("give it more `waves`, or wait for wave {}", x.waves)))
                    } else if x.off && !started(&|a| matches!(a, Action::Spawn { id, on: true } if id == sp)) {
                        Some((format!("spawner {sp} is `off` and no `spawn {sp}` action starts it"), format!("start it with `spawn {sp}` in an event that runs before this, or drop its `off`")))
                    } else if at.iter().all(|s| self.get(s, &Key::Spent(w, *sp)) == Some(1)) {
                        Some((format!("spawner {sp}'s waves were cleared before then, and it `stays` cleared"), format!("drop the `stays` from spawner {sp}, or let its first clearing move the quest on")))
                    } else if x.off && at.iter().all(|s| self.get(s, &Key::Spawn(w, *sp)) == Some(0)) {
                        Some((format!("spawner {sp} is `off` and isn't started then"), format!("start it with `spawn {sp}` in an event that runs before this")))
                    } else {
                        None
                    }
                }
                _ => Some((format!("piece {sp} isn't a spawner"), "name a spawner after `cleared`".into())),
            },
            Trigger::Timer(name) => (!started(&|a| matches!(a, Action::Timer { name: n, seconds: Some(_), .. } if n == name)))
                .then(|| (format!("no `timer {name} SECONDS` action starts timer {name}"), format!("start it with `timer {name} 10` in an event"))),
            Trigger::Won(g) | Trigger::Lost(g) => match self.piece(w, *g) {
                Some(Piece::Game(x)) if x.off && !started(&|a| matches!(a, Action::Game { id, on: true } if id == g)) => {
                    Some((format!("game {g} is `off` and no `game {g} start` action starts it"), format!("start it with `game {g} start` in an event, or drop its `off`")))
                }
                Some(Piece::Game(_)) | Some(Piece::Boss(_)) => None,
                _ => Some((format!("piece {g} isn't a minigame or a boss"), "name a `game` or a `boss` piece".into())),
            },
            Trigger::Dug(d) => {
                let given = started(&|a| matches!(a, Action::Map { world, dig } if dig == d && world.is_none_or(|x| x == w)))
                    || self.acts.iter().any(|x| matches!(x.a, Action::Map { world: Some(x2), dig } if *x2 == w && dig == d))
                    || matches!(self.piece(w, *d), Some(Piece::Dig(x)) if x.map.is_some());
                (!given).then(|| (format!("nothing gives dig site {d}'s map"), format!("give it with `map {d}` in an event, or name a map item on its line (`map ID`)")))
            }
            Trigger::Bought(Some(b)) => match self.piece(w, *b) {
                Some(Piece::Added(a)) => {
                    let sale = a.sale?;
                    if sale.price == le::SALE_NEVER {
                        return Some((format!("item piece {b}'s price is `never`"), format!("give item piece {b} a price")));
                    }
                    let price = shop_of(self.worlds[&w].e, a.place.at).map_or(sale.price, |s| s.1.price(sale.price)) as i32;
                    let m = self.money?;
                    let most = at.iter().map(|s| s[m]).max().unwrap_or(0);
                    (most < price).then(|| (format!("the hero never has the {price} NP item piece {b} costs (at most {most} NP then)"), format!("lower its price (`price {most}`), or give more NeoPoints")))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn tests_why(&self, at: &[&[i32]], w: u32, tests: &[Test], what: &str, prev: Option<&Act>) -> Option<(String, String)> {
        for t in tests {
            if at.iter().all(|s| self.test(s, w, t) == Some(false)) {
                let (why, fix) = self.test_why(at, w, t, prev);
                return Some((format!("{what} `{}` never holds then: {why}", le::test_text(t)), fix));
            }
        }
        if tests.len() > 1 && at.iter().all(|s| tests.iter().any(|t| self.test(s, w, t) == Some(false))) {
            let text = tests.iter().map(le::test_text).collect::<Vec<_>>().join(" and ");
            return Some((format!("{what}s `{text}` never hold all at once then"), "check that what they test can come true together".into()));
        }
        None
    }

    fn range(&self, at: &[&[i32]], k: &Key) -> (i32, i32) {
        let v: Vec<i32> = at.iter().filter_map(|s| self.get(s, k)).collect();
        (v.iter().min().copied().unwrap_or(0), v.iter().max().copied().unwrap_or(0))
    }

    fn test_why(&self, at: &[&[i32]], _w: u32, t: &Test, prev: Option<&Act>) -> (String, String) {
        let span = |lo: i32, hi: i32| if lo == hi { format!("{lo}") } else { format!("{lo} to {hi}") };
        match t {
            Test::Flag { flag, on } => {
                let word = if *on { "on" } else { "off" };
                let setters: Vec<&Act> = self.acts.iter().filter(|x| matches!(x.a, Action::Flag { flag: f, on: o } if f == flag && o == on)).collect();
                if setters.is_empty() && !self.flag_set(*flag, *on) {
                    let into = prev.map_or("the actions of an event that runs before this".to_string(), |p| format!("{}'s actions", self.src_short(p.w, p.src)));
                    (format!("nothing sets flag {flag} {word}"), format!("set it in {into} (`flag {flag} {word}`)"))
                } else if let Some(first) = setters.first() {
                    let list = setters.iter().take(3).map(|x| self.src_text(x.w, x.src)).collect::<Vec<_>>().join(", ");
                    if let Some((lost, fix)) = self.unreached_of(&setters) {
                        return (format!("flag {flag} is set {word} only by {list}, {lost}"), fix);
                    }
                    (format!("flag {flag} is set {word} only by {list}, which never does it before then"), format!("make {} run before this, or set flag {flag} {word} somewhere that does", self.src_short(first.w, first.src)))
                } else {
                    (format!("flag {flag} is set {word} only as a quest's prize, which isn't given before then"), format!("set it (`flag {flag} {word}`) in an event that runs before this"))
                }
            }
            Test::Value { name, op, .. } => {
                let (lo, hi) = self.range(at, &Key::Value(name.clone()));
                let changers: Vec<&Act> = self.acts.iter().filter(|x| matches!(x.a, Action::Set { name: v, .. } | Action::Add { name: v, .. } if v == name)).collect();
                let have = format!("value {name} is {} then", span(lo, hi));
                let reach = match op {
                    le::Op::Le | le::Op::Lt => lo,
                    _ => hi,
                };
                let instead = format!("`value {name} {} {reach}`", op.word());
                if changers.is_empty() {
                    return (format!("{have}, and nothing changes it"), format!("change it with `add {name} 1` (or `set {name} N`) in an event that runs before this, or test for {instead}"));
                }
                let list = changers.iter().take(4).map(|x| self.src_text(x.w, x.src)).collect::<Vec<_>>().join(", ");
                // Part 74: what changes it is where the hero can't get to.
                if let Some((lost, fix)) = self.unreached_of(&changers) {
                    return (format!("{have} ({list} change it), {lost}"), fix);
                }
                // An event like the ones that change it, that doesn't.
                let step = changers.iter().find_map(|x| if let Action::Add { n, .. } = x.a { Some(*n) } else { None }).unwrap_or(1);
                let kinds: Vec<(u32, std::mem::Discriminant<Trigger>)> = changers
                    .iter()
                    .filter_map(|x| match (x.src, self.piece(x.w, x.src.id())) {
                        (Src::Event(_), Some(Piece::Event(e))) => Some((x.w, std::mem::discriminant(&e.trigger))),
                        _ => None,
                    })
                    .collect();
                let sibling = kinds.iter().find_map(|&(cw, kind)| {
                    self.worlds[&cw].e.pieces.iter().find_map(|(&id, p)| match p {
                        Piece::Event(e) if std::mem::discriminant(&e.trigger) == kind && !changers.iter().any(|x| x.w == cw && x.src == Src::Event(id)) => Some((cw, id)),
                        _ => None,
                    })
                });
                let fix = match sibling {
                    Some((sw, sid)) => format!("change it in {} too (`add {name} {step}`), or test for {instead}", self.src_text(sw, Src::Event(sid))),
                    None => format!("change it in another event that runs before this (`add {name} {step}`), or test for {instead}"),
                };
                (format!("{have} ({list} change it)"), fix)
            }
            Test::Item { id, .. } => {
                let (lo, hi) = self.range(at, &Key::Item(*id));
                let sources = self.item_sources(*id);
                if sources.is_empty() {
                    return (format!("nothing gives item {id}"), format!("give it with `give {id} 1` in an event, or put one in the world (`add ID item {id} at ...`) or in a chest"));
                }
                let takers: Vec<String> = self.acts.iter().filter(|x| matches!(x.a, Action::Take { item, .. } if item == id)).take(3).map(|x| self.src_text(x.w, x.src)).collect();
                let taken = if takers.is_empty() { String::new() } else { format!("; {} take it", takers.join(", ")) };
                // Part 74: the pieces it comes from that the hero can't get to.
                let lost = self.item_unreached(*id);
                if !lost.is_empty() {
                    let whys = lost.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join("; ");
                    let fixes = lost.iter().map(|x| x.2.clone()).collect::<Vec<_>>().join("; ");
                    let them = if lost.len() > 1 { "them" } else { "it" };
                    return (format!("item {id} is held {} then (it comes from {}{taken}), and the hero can't get to {them}: {whys}", span(lo, hi), sources.iter().take(3).cloned().collect::<Vec<_>>().join(", ")), fixes);
                }
                (format!("item {id} is held {} then (it comes from {}{taken})", span(lo, hi), sources.iter().take(3).cloned().collect::<Vec<_>>().join(", ")), format!("give more of item {id} before this, or take fewer"))
            }
            Test::Money { .. } => {
                let (lo, hi) = self.money.map_or((0, 0), |m| {
                    let v: Vec<i32> = at.iter().map(|s| s[m]).collect();
                    (v.iter().min().copied().unwrap_or(0), v.iter().max().copied().unwrap_or(0))
                });
                (format!("the hero has {} NP then", span(lo, hi)), "give more NeoPoints (a chest's `money N`, an enemy's `money N`, a quest's `reward money N`) or lower the test".into())
            }
            Test::Quest { name, is } => (format!("quest {} is never {} then", quoted(name), is.word()), format!("see what moves quest {}", quoted(name))),
            Test::Step { name, .. } => {
                let (lo, hi) = self.range(at, &Key::Step(name.clone()));
                (format!("quest {}'s step is {} then", quoted(name), span(lo, hi)), format!("see what moves quest {}", quoted(name)))
            }
            Test::Dig { id, is } => (format!("dig site {id} is never {} then", is.word()), format!("give its map (`map {id}`) in an event that runs before this")),
            _ => ("it never holds then".into(), "check the test".into()),
        }
    }

    /// Where item `id` can come from.
    fn item_sources(&self, id: u32) -> Vec<String> {
        let mut out = Vec::new();
        if self.start_items.iter().any(|x| x.0 == id && x.1 > 0) {
            out.push("the campaign's start".to_string());
        }
        for x in &self.acts {
            if matches!(x.a, Action::Give { item, n } if *item == id && *n > 0) {
                out.push(self.src_text(x.w, x.src));
            }
        }
        for (name, d) in &self.defs {
            if d.2.rewards.iter().chain(d.2.steps.values().flat_map(|s| s.rewards.iter())).any(|p| matches!(p, Prize::Item { id: i, n } if *i == id && *n > 0)) {
                out.push(format!("quest {}'s prizes", quoted(name)));
            }
        }
        for (&w, world) in &self.worlds {
            for (&pid, p) in &world.e.pieces {
                let what = match p {
                    Piece::Added(a) => match (&a.thing, a.sale) {
                        (Thing::Item { id: i }, None) if *i == id => Some(format!("item piece {pid}")),
                        (Thing::Item { id: i }, Some(s)) if *i == id && s.price != le::SALE_NEVER => Some(format!("item piece {pid} for sale")),
                        (Thing::Character { .. }, _) if a.fight.drops.iter().any(|d| d.0 == id && d.1 > 0) => Some(format!("{}'s drop", self.who(w, pid))),
                        _ => None,
                    },
                    Piece::Chest(c) if matches!(c.reward, Reward::Item { id: i, count } if i == id && count > 0) => Some(format!("chest {pid}")),
                    Piece::Dig(d) if matches!(d.reward, Reward::Item { id: i, count } if i == id && count > 0) => Some(format!("dig site {pid}")),
                    Piece::Breakable(b) if matches!(b.reward, Reward::Item { id: i, count } if i == id && count > 0) => Some(format!("breakable {pid}")),
                    Piece::Spawner(s) if s.fight.drops.iter().any(|d| d.0 == id && d.1 > 0) => Some(format!("spawner {pid}'s drop")),
                    Piece::Game(g) if matches!(g.kind, GameKind::Delivery { item, count, .. } if item == id && count > 0) => Some(format!("delivery {pid}")),
                    _ => None,
                };
                if let Some(t) = what {
                    out.push(if self.worlds.len() > 1 { format!("{t} in world {w}") } else { t });
                }
            }
        }
        out
    }

    /// The pieces item `id` comes from (lying in the world, for sale, in a chest, a dig site or a breakable, an enemy's
    /// drop) that the atlas says the hero can't get to (part 74): each id, why and the fix.
    fn item_unreached(&self, id: u32) -> Vec<(u32, String, String)> {
        let mut out = Vec::new();
        for (&w, world) in &self.worlds {
            for (&pid, p) in &world.e.pieces {
                let gives = match p {
                    Piece::Added(a) => match (&a.thing, a.sale) {
                        (Thing::Item { id: i }, s) => *i == id && s.is_none_or(|s| s.price != le::SALE_NEVER),
                        (Thing::Character { .. }, _) => a.fight.drops.iter().any(|d| d.0 == id && d.1 > 0),
                        _ => false,
                    },
                    Piece::Chest(c) => matches!(c.reward, Reward::Item { id: i, count } if i == id && count > 0),
                    Piece::Dig(d) => matches!(d.reward, Reward::Item { id: i, count } if i == id && count > 0),
                    Piece::Breakable(b) => matches!(b.reward, Reward::Item { id: i, count } if i == id && count > 0),
                    _ => false,
                };
                if gives {
                    if let Some((why, fix)) = self.atlas.unreached(w, pid) {
                        out.push((pid, why, fix));
                    }
                }
            }
        }
        out
    }

    fn src_text(&self, w: u32, src: Src) -> String {
        let t = match src {
            Src::Event(id) => match self.piece(w, id) {
                Some(Piece::Event(e)) => format!("event {id} ({})", le::trigger_text(&e.trigger)),
                _ => format!("event {id}"),
            },
            Src::Talk(id) => format!("talk {id}"),
            Src::Node(t, n) => format!("node {n} of talk {t}"),
            Src::Door(id) => format!("door {id}"),
        };
        if self.worlds.len() > 1 { format!("{t} in world {w}") } else { t }
    }

    fn src_short(&self, w: u32, src: Src) -> String {
        let t = match src {
            Src::Event(id) => format!("event {id}"),
            Src::Talk(id) => format!("talk {id}"),
            Src::Node(t, n) => format!("talk {t}'s node {n}"),
            Src::Door(id) => format!("door {id}"),
        };
        if self.worlds.len() > 1 { format!("{t} in world {w}") } else { t }
    }

    /// The findings that need no search: flags tested and never set, items asked for and never given, things for sale
    /// the hero can't pay for, ways to nowhere.
    fn statics(&mut self) {
        let mut findings = Vec::new();
        let mut notes = Vec::new();
        // Flags.
        for &f in &self.tr.flags {
            let testers: Vec<&(u32, Src, &Test)> = self.tests.iter().filter(|t| matches!(t.2, Test::Flag { flag, on: true } if *flag == f)).collect();
            let start_on = self.start_flags.iter().rev().find(|x| x.0 == f).map(|x| x.1);
            if let Some(&&(w, src, _)) = testers.first() {
                if !self.flag_set(f, true) && start_on != Some(true) {
                    let at = self.src_text(w, src);
                    match self.game_flag(f) {
                        Some(why) => notes.push(Note { world: Some(w), id: Some(src.id()), message: format!("flag {f} is tested ({at}) and no level sets it: it is taken as the game's own ({why}), on or off") }),
                        None => findings.push(Finding {
                            kind: "flag",
                            world: w,
                            id: Some(src.id()),
                            message: format!("flag {f} is tested ({at}) but nothing sets it"),
                            fix: format!("set it with `flag {f} on` in an event's actions, or give it as a quest's prize (`reward flag {f}`)"),
                        }),
                    }
                }
            }
            if start_on == Some(true) && !self.flag_set(f, false) {
                if let Some(&(w, src, _)) = self.tests.iter().find(|t| matches!(t.2, Test::Flag { flag, on: false } if *flag == f)) {
                    findings.push(Finding {
                        kind: "flag",
                        world: w,
                        id: Some(src.id()),
                        message: format!("flag {f} is tested off ({}) but the campaign starts it on and nothing clears it", self.src_text(w, src)),
                        fix: format!("clear it with `flag {f} off` in an event's actions"),
                    });
                }
            }
        }
        // Items asked for.
        for &i in &self.tr.items {
            let mut askers: Vec<(u32, Option<u32>, String)> = Vec::new();
            for &(w, src, t) in &self.tests {
                if let Test::Item { id, op, n } = t {
                    if *id == i && !op.holds(0, *n) {
                        askers.push((w, Some(src.id()), format!("{} tests it", self.src_text(w, src))));
                    }
                }
            }
            for x in &self.acts {
                if matches!(x.a, Action::Take { item, .. } if *item == i) {
                    askers.push((x.w, Some(x.src.id()), format!("{} takes it", self.src_text(x.w, x.src))));
                }
            }
            for (&w, world) in &self.worlds {
                for (&id, p) in &world.e.pieces {
                    match p {
                        Piece::Chest(c) if c.key == i => askers.push((w, Some(id), format!("chest {id} needs it as its key"))),
                        Piece::Event(e) if matches!(e.trigger, Trigger::Used { item: Some(x), .. } if x == i) => askers.push((w, Some(id), format!("event {id} waits for its use"))),
                        _ => {}
                    }
                }
            }
            if let Some((w, id, at)) = askers.first() {
                if self.item_sources(i).is_empty() {
                    findings.push(Finding {
                        kind: "item",
                        world: *w,
                        id: *id,
                        message: format!("item {i} is asked for ({at}) but nothing gives it"),
                        fix: format!("put one in the world (`add ID item {i} at ...`), give it in an event (`give {i} 1`) or put it in a chest (`... item {i} 1`)"),
                    });
                }
            }
        }
        // Things for sale the hero can't pay for with the NeoPoints there are.
        self.dear(&mut findings, &mut notes);
        // Ways to worlds, points and entries that aren't there.
        let mut parsed: BTreeMap<u32, Option<Edits>> = BTreeMap::new();
        for x in &self.acts {
            let (pack, point, entry) = match x.a {
                Action::Go { pack, point } => (*pack, (*point != 0).then_some(*point), None),
                Action::Exit { pack, point } => (*pack, (*point != 0).then_some(*point), None),
                Action::Warp { pack, entry } => (*pack, None, Some(*entry)),
                Action::LandDoor { door } => {
                    let base = self.worlds[&x.w].e.level.as_ref().and_then(|l| l.base);
                    let at = self.src_text(x.w, x.src);
                    match base {
                        None => findings.push(Finding {
                            kind: "way",
                            world: x.w,
                            id: Some(x.src.id()),
                            message: format!("{at} takes the land's door {door}, but world {} isn't built on a disc world's land", x.w),
                            fix: "give the world a land (`base PACK`), or use `go` or `warp`".into(),
                        }),
                        Some(b) if self.atlas.land_door(b, *door) == Some(false) => findings.push(Finding {
                            kind: "way",
                            world: x.w,
                            id: Some(x.src.id()),
                            message: format!("{at} takes the land's door {door}, but world {b}'s land has no door {door}"),
                            fix: format!("pick one of world {b}'s doors (--level-catalog door {b})"),
                        }),
                        Some(_) => notes.push(Note { world: Some(x.w), id: Some(x.src.id()), message: format!("{at} takes the land's door {door}, which leads out of the worlds checked: the search takes the hero as coming back (a new visit)") }),
                    }
                    continue;
                }
                _ => continue,
            };
            let at = self.src_text(x.w, x.src);
            let word = match x.a {
                Action::Go { .. } => "go",
                Action::Exit { .. } => "exit",
                _ => "warp",
            };
            if !self.worlds.contains_key(&pack) && !parsed.contains_key(&pack) {
                parsed.insert(pack, self.atlas.level(pack).map(|t| Edits::parse(&t).0));
            }
            let level: Option<&Edits> = match self.worlds.get(&pack) {
                Some(w) => Some(w.e),
                None => parsed.get(&pack).and_then(|e| e.as_ref()),
            };
            let user = USER_WORLDS.contains(&pack);
            if level.is_none() && (user || self.atlas.world(pack) == Some(false)) {
                findings.push(Finding {
                    kind: "way",
                    world: x.w,
                    id: Some(x.src.id()),
                    message: format!("{at} leads to world {pack} (`{word} {pack} ...`), which isn't there{}", if user { " (no level file)" } else { "" }),
                    fix: if user { format!("make world {pack} (--level-new {pack}), or lead to a world that is there") } else { "lead to a world of the disc (--level-catalog world)".into() },
                });
                continue;
            }
            if let (Some(p), Some(e)) = (point, &level) {
                if !matches!(e.pieces.get(&p), Some(Piece::Point(_))) {
                    findings.push(Finding {
                        kind: "way",
                        world: x.w,
                        id: Some(x.src.id()),
                        message: format!("{at} leads to point {p} of world {pack}, which has no point {p}"),
                        fix: format!("add `point {p} at ...` to world {pack}, or lead to one of its points"),
                    });
                    continue;
                }
            }
            if let (Some(p), None, false) = (point, &level, user) {
                if self.atlas.world(pack) == Some(true) {
                    findings.push(Finding {
                        kind: "way",
                        world: x.w,
                        id: Some(x.src.id()),
                        message: format!("{at} leads to point {p} of world {pack}, a world of the disc with no level file to hold points"),
                        fix: format!("use `warp {pack} ENTRY` with one of its entries (--level-catalog entry {pack}), or add the point to its level"),
                    });
                    continue;
                }
            }
            if let (Some(en), false) = (entry, user) {
                if en != 0 && self.atlas.entries(pack).is_some_and(|set| !set.contains(&en)) {
                    findings.push(Finding {
                        kind: "way",
                        world: x.w,
                        id: Some(x.src.id()),
                        message: format!("{at} warps to entry {en} of world {pack}, which has no entry {en}"),
                        fix: format!("pick one of its entries (--level-catalog entry {pack})"),
                    });
                    continue;
                }
            }
            if !self.worlds.contains_key(&pack) {
                notes.push(Note { world: Some(x.w), id: Some(x.src.id()), message: format!("{at} leads out to world {pack}, which isn't one of the worlds checked: the search takes the hero as coming back (a new visit)") });
            }
        }
        self.findings = findings;
        self.notes = notes;
    }

    /// Things for sale the hero can't pay for with all the NeoPoints there are to find (with the start's): `shop`
    /// findings, or notes on a world built on a disc world's land (part 77's money check builds on them, `dear`).
    fn dear(&self, findings: &mut Vec<Finding>, notes: &mut Vec<Note>) {
        let (total, again) = self.money_found();
        let have = total + self.start_money.max(0) as i64;
        let lands: Vec<u32> = self.worlds.values().filter_map(|x| x.e.level.as_ref().and_then(|l| l.base)).collect();
        if !again {
            for (&w, world) in &self.worlds {
                for (&id, p) in &world.e.pieces {
                    let Piece::Added(a) = p else { continue };
                    let (Thing::Item { id: item }, Some(sale)) = (&a.thing, a.sale) else { continue };
                    if sale.price == le::SALE_NEVER {
                        continue;
                    }
                    let shop = shop_of(world.e, a.place.at);
                    let price = shop.map_or(sale.price, |s| s.1.price(sale.price)) as i64;
                    if price > have {
                        let place = if self.worlds.len() > 1 { "in the campaign's worlds" } else { "in the world" };
                        let start = if self.start_money > 0 { format!(", with the {} NP the hero starts with", self.start_money) } else { String::new() };
                        let shop_words = shop.map_or(String::new(), |s| format!(" in shop {}", s.0));
                        let message = format!("item piece {id} (item {item}) costs {price} NP{shop_words}, but there are only {have} NP to find {place}{start}");
                        // A disc world's land brings its own chests and breakables, whose NeoPoints aren't known here.
                        match lands.first() {
                            Some(b) => notes.push(Note { world: Some(w), id: Some(id), message: format!("{message} from the level's pieces (world {b}'s land's own chests and breakables may give more)") }),
                            None => findings.push(Finding {
                                kind: "shop",
                                world: w,
                                id: Some(id),
                                message,
                                fix: format!("lower its price (`price {have}` or less), or give more NeoPoints (a chest's `money N`, an enemy's `money N`, a quest's `reward money N`)"),
                            }),
                        }
                    }
                }
            }
        }
    }
}

fn clamp32(v: i64) -> i32 {
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(body: &str) -> Edits {
        let (e, errors) = Edits::parse(&format!("{}\n{body}", le::HEADER));
        assert!(errors.is_empty(), "{errors:?}");
        e
    }

    fn solve1(body: &str) -> Answers {
        solve_world(91_000, &level(body), &NoAtlas, MOST)
    }

    const FETCH: &str = r#"name "Farm"
add 1 character 1031 0 at 0 0 0
name 1 "Farmer"
add 2 item 40 at 5 0 0
quest 3 "Fetch" reward money 10 at 0 0 0
step 3 1 "Find the cup"
step 3 2 "Bring it back"
talk 4 1 if quest "Fetch" new
node 4 1 "Farmer" "Will you find my cup?" ask "Yes" 2 "No" 0
node 4 2 "Farmer" "Thank you!" do step "Fetch" 1
event 5 when if item 40 >= 1 and step "Fetch" = 1 do step "Fetch" next
talk 6 1 if step "Fetch" = 2 and item 40 >= 1
node 6 1 "Farmer" "My cup!" do take 40 1; step "Fetch" next"#;

    /// The same with the pickup moving the quest on only while it is at step 1.
    fn fetch_by_pickup() -> String {
        FETCH.replace("event 5 when if item 40 >= 1 and step \"Fetch\" = 1", "event 5 pickup 2 if step \"Fetch\" = 1")
    }

    #[test]
    fn a_fetch_quest_can_be_finished() {
        let a = solve1(FETCH);
        assert!(a.finished, "{:#?}", a.lines());
        assert!(!a.bounded);
        let way: Vec<&str> = a.way.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(way.first().copied(), Some("come into world 91000"), "{way:?}");
        assert!(way.iter().any(|t| t.starts_with("talk to Farmer (id 1), choose \"Yes\": quest \"Fetch\" step 1")), "{way:?}");
        assert!(way.iter().any(|t| t.starts_with("pick up item 40 (id 2)") && t.contains("quest \"Fetch\" step 2")), "{way:?}");
        assert!(way.last().is_some_and(|t| t.contains("quest \"Fetch\" done")), "{way:?}");
        assert!(a.findings.is_empty(), "{:#?}", a.findings);
        assert_eq!(a.quests[0].reached, vec![1, 2]);
    }

    /// Part 74's hook: an atlas whose map of where the hero can go leaves these pieces out of his reach.
    struct Out(Vec<u32>);

    impl Atlas for Out {
        fn unreached(&self, _pack: u32, id: u32) -> Option<(String, String)> {
            self.0.contains(&id).then(|| (format!("piece {id} (an item to pick up) is 9.1 above the ground under it"), format!("lower piece {id} to the ground at 5 0 0")))
        }
    }

    #[test]
    fn a_step_waiting_on_a_piece_the_hero_cant_get_to_names_it_and_its_fix() {
        // The cup lies out of the hero's reach: the quest stops at step 1, and the finding says the cup is why, with
        // the map's fix; the way through doesn't pick it up.
        let a = solve_world(91_000, &level(FETCH), &Out(vec![2]), MOST);
        assert!(!a.finished, "{:#?}", a.lines());
        let step = a.findings.iter().find(|f| f.kind == "step").expect("a step finding");
        assert!(step.message.contains("can't reach step 2") && step.message.contains("the hero can't get to it: piece 2 (an item to pick up) is 9.1 above"), "{}", step.message);
        assert_eq!(step.fix, "lower piece 2 to the ground at 5 0 0");
        // By its pickup: the event's own piece.
        let a = solve_world(91_000, &level(&fetch_by_pickup()), &Out(vec![2]), MOST);
        let step = a.findings.iter().find(|f| f.kind == "step").expect("a step finding");
        assert!(step.message.contains("event 5 (pickup 2) would move it on, but the hero can't get there: piece 2 (an item to pick up)"), "{}", step.message);
        assert_eq!((step.id, step.fix.as_str()), (Some(5), "lower piece 2 to the ground at 5 0 0"));
        // A value three pickups count, one of them out of reach: that one is named, the others not.
        let text = format!(
            "{FETCH}\nadd 7 item 41 at 9 0 0\nadd 8 item 43 at 12 0 0\nevent 9 pickup 2 do add bits 1\nevent 10 pickup 7 do add bits 1\nevent 11 pickup 8 do add bits 1"
        )
        .replace("event 5 when if item 40 >= 1 and", "event 5 when if value bits >= 3 and");
        let a = solve_world(91_000, &level(&text), &Out(vec![8]), MOST);
        let step = a.findings.iter().find(|f| f.kind == "step").expect("a step finding");
        assert!(step.message.contains("and the hero can't get to some of what sets them off: piece 8") && !step.message.contains("piece 7 ("), "{}", step.message);
        assert_eq!(step.fix, "lower piece 8 to the ground at 5 0 0");
        // With no map, every piece is reached.
        assert!(solve1(FETCH).finished);
    }

    #[test]
    fn picking_up_the_cup_too_soon_locks_the_quest() {
        // The pickup moves the quest on only at step 1: picking the cup up before talking leaves step 1 with nothing
        // to move it (a pickup happens once), so the quest is locked for good.
        let a = solve1(&fetch_by_pickup());
        assert!(a.finished, "{:#?}", a.lines());
        let lock = a.findings.iter().find(|f| f.kind == "lock").map(|f| f.message.clone()).expect("a lock");
        assert!(lock.contains("can be locked for good"), "{lock}");
        assert!(lock.contains("pick up item 40 (id 2)"), "{lock}");
        assert!(lock.contains("item piece 2 has been picked up before then"), "{lock}");
    }

    #[test]
    fn a_flag_tested_and_never_set_is_reported_with_where_to_set_it() {
        let a = solve1(
            r#"name "Test"
add 1 character 1031 0 at 0 0 0
name 1 "Knight"
quest 2 "Bandits" at 0 0 0
step 2 1 "Talk to the knight"
step 2 2 "Drive off the bandits"
event 3 enter once ever do step "Bandits" 1
event 4 when if flag 7 on and step "Bandits" = 1 do step "Bandits" next
talk 5 1 if step "Bandits" = 2
node 5 1 "Knight" "Well done." do step "Bandits" next"#,
        );
        assert!(!a.finished, "{:#?}", a.lines());
        let step = a.findings.iter().find(|f| f.kind == "step").expect("a step finding");
        assert!(step.message.contains("quest \"Bandits\" can't reach step 2"), "{}", step.message);
        assert!(step.message.contains("event 4 (when) would move it on"), "{}", step.message);
        assert!(step.message.contains("`flag 7 on` never holds then: nothing sets flag 7 on"), "{}", step.message);
        assert_eq!(step.fix, "set it in event 3's actions (`flag 7 on`)");
        assert_eq!(step.id, Some(4));
        assert!(a.findings.iter().any(|f| f.kind == "flag" && f.message.contains("flag 7 is tested")), "{:#?}", a.findings);
    }

    #[test]
    fn a_flag_of_a_world_on_a_disc_land_counts_as_the_games() {
        let a = solve1(
            r#"name "On the land"
ground grass
sky 1
base 1023
quest 2 "Bandits" at 0 0 0
step 2 1 "Wait"
event 3 enter once ever do step "Bandits" 1
event 4 when if flag 7 on do step "Bandits" next"#,
        );
        assert!(a.finished, "{:#?}", a.lines());
        assert!(a.findings.iter().all(|f| f.kind != "flag"), "{:#?}", a.findings);
        assert!(a.notes.iter().any(|n| n.message.contains("flag 7") && n.message.contains("built on world 1023's land")), "{:#?}", a.notes);
    }

    #[test]
    fn an_item_that_cant_be_got_is_reported() {
        let a = solve1(
            r#"name "Test"
add 1 character 1031 0 at 0 0 0
quest 2 "Key" at 0 0 0
step 2 1 "Bring the key"
event 3 enter once ever do step "Key" 1
talk 4 1 if item 77 >= 1
node 4 1 none "The key!" do take 77 1; step "Key" next"#,
        );
        assert!(!a.finished);
        assert!(a.findings.iter().any(|f| f.kind == "item" && f.message.contains("item 77 is asked for") && f.message.contains("nothing gives it")), "{:#?}", a.findings);
        let step = a.findings.iter().find(|f| f.kind == "step").expect("a step finding");
        assert!(step.message.contains("can't be finished"), "{}", step.message);
        assert!(step.message.contains("nothing gives item 77"), "{}", step.message);
    }

    #[test]
    fn a_choice_that_locks_a_quest_is_found() {
        let a = solve1(
            r#"name "Test"
add 1 character 1031 0 at 0 0 0
name 1 "Hermit"
quest 2 "Herbs" at 0 0 0
step 2 1 "Gather herbs"
talk 3 1 once ever
node 3 1 "Hermit" "Will you help me?" ask "Yes" 2 "No" 0
node 3 2 "Hermit" "Bless you." do done "Herbs""#,
        );
        // Saying yes finishes it, so it can be finished; saying no locks it.
        assert!(a.finished, "{:#?}", a.lines());
        let lock = a.findings.iter().find(|f| f.kind == "lock").expect("a lock");
        assert!(lock.message.contains("talk to Hermit (id 1), choose \"No\""), "{}", lock.message);
        assert!(lock.message.contains("talk 3 runs only once (`once ever`)"), "{}", lock.message);
        assert!(lock.fix.contains("drop the `once ever` from talk 3"), "{}", lock.fix);
    }

    #[test]
    fn a_door_to_a_missing_world_is_reported() {
        let a = solve1(
            r#"name "Test"
point 1 at 0 0 0
door 2 go 91005 1 at 0 0 0
door 3 go 91000 9 at 0 0 0
event 4 enter do warp 91006 0"#,
        );
        let ways: Vec<&str> = a.findings.iter().filter(|f| f.kind == "way").map(|f| f.message.as_str()).collect();
        assert!(ways.iter().any(|m| m.contains("door 2 leads to world 91005") && m.contains("isn't there")), "{ways:?}");
        assert!(ways.iter().any(|m| m.contains("door 3 leads to point 9 of world 91000, which has no point 9")), "{ways:?}");
        assert!(ways.iter().any(|m| m.contains("event 4 (enter) leads to world 91006")), "{ways:?}");
    }

    #[test]
    fn a_shop_item_the_hero_cant_afford_is_reported() {
        let a = solve1(
            r#"name "Test"
shop 1 at 0 0 0 size 10 4 10
add 2 item 50 at 0 1 0 price 300
add 3 item 51 at 2 1 0 price 20
chest 4 1023 0 money 120 at 5 0 5"#,
        );
        let shops: Vec<&Finding> = a.findings.iter().filter(|f| f.kind == "shop").collect();
        assert_eq!(shops.len(), 1, "{shops:#?}");
        assert!(shops[0].message.contains("item piece 2 (item 50) costs 300 NP in shop 1, but there are only 120 NP to find"), "{}", shops[0].message);
        assert_eq!(shops[0].id, Some(2));
    }

    #[test]
    fn a_shop_item_a_quest_needs_is_bought_with_the_money_found() {
        let a = solve1(
            r#"name "Test"
add 1 character 1031 0 at 0 0 0
shop 2 at 20 0 0 size 10 4 10
add 3 item 50 at 20 1 0 price 100
chest 4 1023 0 money 60 at 5 0 5
chest 5 1023 0 money 60 at 6 0 5
quest 6 "Buy" at 0 0 0
step 6 1 "Buy a sword"
event 7 enter once ever do step "Buy" 1
talk 8 1 if item 50 >= 1
node 8 1 none "A fine sword." do step "Buy" next"#,
        );
        assert!(a.finished, "{:#?}", a.lines());
        let way: Vec<&str> = a.way.iter().map(|s| s.text.as_str()).collect();
        assert!(way.iter().any(|t| t.starts_with("buy item 50 (id 3) for 100 NP")), "{way:?}");
        assert!(a.findings.iter().all(|f| f.kind != "shop"), "{:#?}", a.findings);
    }

    #[test]
    fn a_value_short_of_its_test_names_the_event_that_should_add_to_it() {
        let a = solve1(
            r#"name "Test"
add 1 item 40 at 0 0 0
add 2 item 41 at 1 0 0
add 3 item 43 at 2 0 0
quest 4 "Pieces" at 0 0 0
step 4 1 "Find the pieces"
step 4 2 "Bring them"
step 4 3 "Done"
add 5 character 1031 0 at 5 0 0
talk 6 5 if step "Pieces" = 2
node 6 1 none "All three!" do step "Pieces" next
event 7 enter once ever do step "Pieces" 1
event 8 pickup 1 do text "A piece."
event 9 pickup 2 do add pieces 1
event 10 pickup 3 do add pieces 1
event 11 when if value pieces >= 3 and step "Pieces" = 1 do step "Pieces" next"#,
        );
        assert!(!a.finished);
        let step = a.findings.iter().find(|f| f.kind == "step").expect("a step finding");
        assert!(step.message.contains("can't reach step 2"), "{}", step.message);
        // Not the talk, which only moves it on from step 2 itself.
        assert!(step.message.contains("event 11 (when) would move it on"), "{}", step.message);
        assert_eq!(step.id, Some(11));
        assert!(step.message.contains("value pieces is 0 to 2 then"), "{}", step.message);
        assert!(step.fix.starts_with("change it in event 8 (pickup 1) too (`add pieces 1`)"), "{}", step.fix);
    }

    #[test]
    fn a_spawner_wave_and_a_delivery_move_quests_on() {
        let a = solve1(
            r#"name "Test"
add 1 character 1031 0 at 0 0 0
add 2 character 1031 1 at 9 0 0
spawner 3 character 772 3 count 2 waves 2 off at 40 0 40
delivery 4 90 count 1 from 1 to 2
quest 5 "Road" at 0 0 0
step 5 1 "Clear the road"
step 5 2 "Deliver the letter"
talk 6 1 if quest "Road" new
node 6 1 none "Bandits!" do step "Road" 1; spawn 3
event 7 cleared 3 2 do step "Road" next
event 8 won 4 do step "Road" next"#,
        );
        assert!(a.finished, "{:#?}", a.lines());
        let way: Vec<&str> = a.way.iter().map(|s| s.text.as_str()).collect();
        assert!(way.iter().any(|t| t.starts_with("defeat wave 2 of 2 at spawner 3")), "{way:?}");
    }

    #[test]
    fn a_bound_is_said_plainly() {
        let a = solve_world(91_000, &level(FETCH), &NoAtlas, 2);
        assert!(a.bounded);
        assert!(a.notes.iter().any(|n| n.message.contains("stopped at its bound of 2 states")), "{:#?}", a.notes);
        assert!(a.lines()[0].contains("stopped at the bound of 2"), "{:?}", a.lines());
    }
}
