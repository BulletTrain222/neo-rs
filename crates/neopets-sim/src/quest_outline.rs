//! Quests as outlines (docs/EDITOR-ROADMAP.md part 81; this build's own, for AIs and people, not the game's): a quest
//! written as a short outline (its name, who gives it, its steps with what each needs and gives, and what is said) is
//! compiled into the level's own lines (a `quest` line and its `step`s, `talk`s and their `node`s, `event`s), and a
//! quest of a level is read back into an outline as far as its lines allow.
//!
//! The lines it makes are the ones a person writes by hand (docs/LEVEL-AI.md's recipes), so nothing new runs them. A
//! quest's own lines are its `quest` line, the talks and events that test it or move it on (`quest "NAME" ...` and
//! `step "NAME" ...` tests; `step`, `done` and `quest` actions naming it), and the events that only count a value one
//! of those tests and nothing else uses (`event 28 pickup 10 do add pieces 1`). Reading back turns each of them into its
//! part of the outline when compiling that part makes the same piece again (the same trigger, tests in any order,
//! actions, lines and choices; where the editor shows a talk, or an event with no area, doesn't count); the others are
//! kept as they are, so a round trip loses nothing.
//!
//! Compiling over a quest of the same name replaces its own lines: each part takes the id its piece had (so a part
//! that didn't change leaves its lines as they were), and the rest of the level is left alone. The level is then
//! checked as part 67's operations check it (`level_edit::check`, and the caller's checks of the disc's things): an
//! error it didn't have before refuses the outline, with the part to change, and nothing is written.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::level_edit::{self as le, Action, Edits, Node, NodeNext, Once, Op as Cmp, Piece, Place, Problem, Prize, QuestIs, Shape, Speaker, Talk, TalkWho, Test, Trigger, UserQuest};
use crate::level_ops as ops;

/// A piece an outline names: by its id, or by its name in the editor's Hierarchy (a `name ID "..."` line).
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Id(u32),
    Name(String),
}

/// Whom a conversation is with: an added character, or one of a disc world's own townsfolk by name.
#[derive(Clone, Debug, PartialEq)]
pub enum Who {
    Piece(Pick),
    Town(String),
}

/// A place to reach: a piece's place, or a point given.
#[derive(Clone, Debug, PartialEq)]
pub enum Spot {
    Piece(Pick),
    At([f32; 3]),
}

/// What sets off the piece that gives the quest or moves a step on.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Way {
    /// No piece (the quest is started, or the step moved on, by a line kept as it is, or by nothing yet).
    #[default]
    Nothing,
    /// Talking to a character: a `talk` piece, its nodes the lines said.
    Talk(Who),
    /// Picking up added items (with `count`, each one counted in a value).
    Pickup(Vec<Pick>),
    /// Defeating added characters or boss fights (with `count`, each counted).
    Defeat(Vec<Pick>),
    /// A spawner's waves cleared (that wave, or any).
    Cleared(Pick, Option<u32>),
    /// Walking into an area round a place.
    Reach(Spot),
    /// Any other trigger: the event's words after its id (its trigger, and its area for one that has one).
    On(String),
    /// Its tests alone (`if`): as soon as they hold.
    When,
}

/// What a step needs (or what starts the quest): the way, the tests that must hold too, the items it asks for (tested,
/// and taken), how pickups or defeats are counted, how often it runs, and an area's size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Needs {
    pub way: Way,
    /// Tests as the file writes them (`flag 300 on`, `value gongs >= 3`).
    pub tests: Vec<String>,
    /// Items and how many: each tested (`item X >= N`) and taken (`take X N`).
    pub bring: Vec<(u32, u32)>,
    /// The value pickups or defeats are counted in, and how many it takes (None: all of them).
    pub count: Option<String>,
    pub need: Option<u32>,
    pub once: Once,
    /// No test of the quest's step (as hand-written lines sometimes have): the piece runs whatever step it is on.
    pub anytime: bool,
    /// A `reach` area's size (6 4 6 when None), turn and shape.
    pub size: Option<[f32; 3]>,
    pub turn: Option<[f32; 3]>,
    pub cylinder: bool,
}

/// Who says a line: the conversation's speaker, the hero, no one (no name over the box), or a name.
#[derive(Clone, Debug, PartialEq)]
pub enum Voice {
    Default,
    Hero,
    Nobody,
    Named(String),
}

/// One line said: its words, the gestures played with it (talks only) and actions run once it is read (talks only).
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub voice: Voice,
    pub text: String,
    pub emote: Option<u32>,
    pub hero: Option<u32>,
    pub actions: Vec<String>,
}

impl Line {
    pub fn new(voice: Voice, text: &str) -> Line {
        Line { voice, text: text.to_string(), emote: None, hero: None, actions: Vec::new() }
    }
}

/// A choice the player can make: its words, the lines said after it, more choices, whether it accepts (the quest
/// starts, or the step is done, at its end), and the actions picking it runs (`do`; the user's report, 2026-12-12: a
/// choice couldn't run any, so a healer's "Yes" had to put its heal on a line).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub label: String,
    pub say: Vec<Line>,
    pub ask: Vec<Choice>,
    pub accept: bool,
    pub actions: Vec<String>,
}

/// What is said and done: the lines, the choices after them, and the actions run as the quest starts or the step is
/// done (`actions` before it moves on, `after` after).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub speaker: Option<String>,
    pub say: Vec<Line>,
    pub ask: Vec<Choice>,
    pub actions: Vec<String>,
    pub after: Vec<String>,
}

/// Who gives the quest, and what is said. `world` (part 124, a quest across worlds): the world it is in (None: the
/// outline's own).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Giver {
    pub world: Option<u32>,
    pub needs: Needs,
    pub said: Said,
}

/// A step: its number (None: the one after the last), its words in the journal, the piece its marker points to, what
/// passing it gives (`money 20`, `item 12 2`, `flag 600`), what it needs and what is said when it is done. `world`
/// (part 124): the world it is done in, its pieces and its marker there (None: the outline's own world; its step line
/// then says `in WORLD` when that isn't the quest line's world).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub world: Option<u32>,
    pub n: Option<u32>,
    pub text: String,
    pub marker: Option<Pick>,
    pub reward: Vec<String>,
    pub needs: Needs,
    pub said: Said,
}

/// A piece made when the outline asks for it (part 67's add operation), named so the outline can name it; `world`
/// (part 124): the world it is made in (None: the outline's own).
#[derive(Clone, Debug, PartialEq)]
pub struct Make {
    pub name: String,
    pub op: ops::Op,
    pub world: Option<u32>,
}

/// A quest as an outline.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub name: String,
    pub side: bool,
    pub about: String,
    pub reward: Vec<String>,
    /// Where the editor shows the quest.
    pub at: Option<[f32; 3]>,
    pub make: Vec<Make>,
    pub giver: Option<Giver>,
    pub steps: Vec<Step>,
    /// The quest's own lines the outline can't say, each piece's lines as the file writes them: written back as they
    /// are.
    pub kept: Vec<String>,
    /// Part 124, a quest across worlds: the world whose level holds the quest's line and its steps (None: the outline is
    /// one world's), and the lines kept in each world, by world.
    pub home: Option<u32>,
    pub kept_in: Vec<(u32, String)>,
}

/// What each piece of a quest is to its outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Quest,
    Giver,
    /// The piece that moves step N on.
    Main(u32),
    /// The K-th counting event of step N (0: of the giver).
    Feed(u32, usize),
}

/// Why an outline was refused: the part of it, what is wrong, and how to put it right.
#[derive(Clone, Debug, PartialEq)]
pub struct Refusal {
    pub part: String,
    pub error: String,
    pub fix: String,
}

pub fn refuse(part: &str, error: impl Into<String>, fix: impl Into<String>) -> Refusal {
    Refusal { part: part.to_string(), error: error.into(), fix: fix.into() }
}

/// The area a `reach` makes when no size is given.
pub const REACH_SIZE: [f32; 3] = [6.0, 4.0, 6.0];

fn xyz(v: [f32; 3]) -> String {
    format!("{} {} {}", v[0], v[1], v[2])
}

fn q(t: &str) -> String {
    le::quote(t)
}

fn ids_text(ids: &[u32]) -> String {
    ids.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
}

/// A prize as an outline writes it (after `reward`).
pub fn prize_words(p: &Prize) -> String {
    match p {
        Prize::Money(n) => format!("money {n}"),
        Prize::Item { id, n: 1 } => format!("item {id}"),
        Prize::Item { id, n } => format!("item {id} {n}"),
        Prize::Flag(f) => format!("flag {f}"),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Building: an outline's parts made into pieces.

/// How a part is tied to the quest: the giver tests that it is new and starts it on its first step; a step's piece
/// tests that it is on that step and moves it on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Gate {
    Start,
    Step(u32),
}

/// The ids a build gives its pieces: a role's own id when it has one (its piece's, when an old quest is replaced),
/// else the next free one.
struct Ids {
    roles: BTreeMap<Role, u32>,
    taken: BTreeSet<u32>,
    next: u32,
}

impl Ids {
    fn exact(roles: BTreeMap<Role, u32>) -> Ids {
        Ids { roles, taken: BTreeSet::new(), next: u32::MAX / 2 }
    }

    fn give(&mut self, role: Role) -> u32 {
        if let Some(&id) = self.roles.get(&role) {
            if self.taken.insert(id) {
                return id;
            }
        }
        while self.taken.contains(&self.next) {
            self.next += 1;
        }
        let id = self.next;
        self.taken.insert(id);
        self.next += 1;
        id
    }
}

/// A piece a part makes: its role and id, the piece, and a place near what it is about (for the
/// editor to show it at, when it is new).
struct Built {
    role: Role,
    id: u32,
    piece: Piece,
    near: Option<[f32; 3]>,
}

/// What building knows: the quest's name, its first step, and the world (its pieces' names and places).
struct Ctx<'a> {
    name: &'a str,
    first: u32,
    world: &'a Edits,
}

impl Ctx<'_> {
    fn id_of(&self, p: &Pick, part: &str, what: &str) -> Result<u32, Refusal> {
        match p {
            Pick::Id(id) if self.world.pieces.contains_key(id) => Ok(*id),
            Pick::Id(id) => Err(refuse(part, format!("there is no piece {id} ({what})"), "give the id of a piece the world has (world_read or picture_grid lists them), its name in the Hierarchy, or make it in \"make\"")),
            Pick::Name(n) => {
                let hits: Vec<u32> = self.world.names.iter().filter(|(id, m)| m.as_str() == n && self.world.pieces.contains_key(id)).map(|(id, _)| *id).collect();
                match hits.as_slice() {
                    [id] => Ok(*id),
                    [] => Err(refuse(part, format!("no piece is named \"{n}\" ({what})"), "give the piece's id, the name it has in the Hierarchy (its name line), or make it in \"make\" with that name")),
                    _ => Err(refuse(part, format!("{} pieces are named \"{n}\" ({}) ({what})", hits.len(), ids_text(&hits)), "give the id of the one you mean")),
                }
            }
        }
    }

    fn at_of(&self, id: u32) -> [f32; 3] {
        self.world.pieces.get(&id).map_or([0.0; 3], |p| p.place().at)
    }
}

/// A piece read from its lines as built: what the parser makes of them is the piece.
fn read_piece(lines: &str, part: &str, fix: &str) -> Result<Piece, Refusal> {
    let mut e = Edits::default();
    for l in lines.lines() {
        le::read_line(&mut e, l).map_err(|m| refuse(part, format!("{l}: {m}"), fix))?;
    }
    e.pieces.into_values().next().ok_or_else(|| refuse(part, "nothing was made", fix))
}

/// Actions given as the file writes them: each checked on its own, so the one that is wrong is named.
fn check_actions(list: &[String], part: &str, field: &str) -> Result<(), Refusal> {
    for a in list {
        let mut e = Edits::default();
        le::read_line(&mut e, &format!("event 1 enter do {a}")).map_err(|m| refuse(part, format!("{field} \"{a}\": {m}"), "write each action as the guide's actions are written (--level-help, Events; several in one string with ; between them)"))?;
    }
    Ok(())
}

fn check_tests(list: &[String], part: &str) -> Result<(), Refusal> {
    for t in list {
        let mut e = Edits::default();
        le::read_line(&mut e, &format!("event 1 when if {t} do heal")).map_err(|m| refuse(part, format!("if \"{t}\": {m}"), "write each test as the guide's tests are written (flag N on, value NAME >= N, item ITEM >= N, ...)"))?;
    }
    Ok(())
}

fn once_words(o: Once) -> &'static str {
    match o {
        Once::Always => "",
        Once::Visit => " once",
        Once::Ever => " once ever",
    }
}

/// A node as built: who says it (the file's word), its text, gestures, where it goes, its actions.
struct NodeOut {
    voice: String,
    text: String,
    emote: Option<u32>,
    hero: Option<u32>,
    next: NodeNext,
    actions: Vec<String>,
}

/// The nodes of one branch of a conversation (its lines, then each choice's branch), numbered on from those built;
/// the branch's first node (0: it has none). `accept`: the branch ends with `finish`.
fn branch(lines: &[Line], ask: &[Choice], accept: bool, finish: &[String], speak: &dyn Fn(&Voice) -> String, nodes: &mut Vec<NodeOut>, part: &str) -> Result<u32, Refusal> {
    if lines.is_empty() {
        if !ask.is_empty() {
            return Err(refuse(part, "choices with no line before them", "give the line that asks (say) before the choices"));
        }
        if !accept {
            return Ok(0);
        }
        // Nothing said: a node with no box carries what is done.
        nodes.push(NodeOut { voice: "none".into(), text: String::new(), emote: None, hero: None, next: NodeNext::End, actions: finish.to_vec() });
        return Ok(nodes.len() as u32);
    }
    let first = nodes.len() as u32 + 1;
    for (i, l) in lines.iter().enumerate() {
        let last = i + 1 == lines.len();
        let mut actions = l.actions.clone();
        if last && ask.is_empty() && accept {
            actions.extend(finish.iter().cloned());
        }
        let next = if last { NodeNext::End } else { NodeNext::Then(first + i as u32 + 1) };
        nodes.push(NodeOut { voice: speak(&l.voice), text: l.text.clone(), emote: l.emote, hero: l.hero, next, actions });
    }
    if !ask.is_empty() {
        if !(2..=le::MOST_CHOICES).contains(&ask.len()) {
            return Err(refuse(part, format!("{} choices", ask.len()), format!("give 2 to {} choices", le::MOST_CHOICES)));
        }
        let at = nodes.len() - 1;
        let mut to = Vec::new();
        for c in ask {
            if c.accept && !c.ask.is_empty() {
                return Err(refuse(part, format!("the choice \"{}\" accepts and has choices of its own", c.label), "put accept on a choice at the end (one with no ask)"));
            }
            if c.label.trim().is_empty() {
                return Err(refuse(part, "a choice with no words", "give each choice its words (\"choice\": \"Yes\")"));
            }
            let t = if c.actions.is_empty() {
                branch(&c.say, &c.ask, c.accept, finish, speak, nodes, part)?
            } else if c.say.is_empty() {
                if !c.ask.is_empty() {
                    return Err(refuse(part, "choices with no line before them", "give the line that asks (say) before the choices"));
                }
                // Nothing said after it: a node with no box carries what picking it does.
                let mut actions = c.actions.clone();
                if c.accept {
                    actions.extend(finish.iter().cloned());
                }
                nodes.push(NodeOut { voice: "none".into(), text: String::new(), emote: None, hero: None, next: NodeNext::End, actions });
                nodes.len() as u32
            } else {
                // What picking it does runs with the first line said after it.
                let mut say = c.say.clone();
                let mut first = c.actions.clone();
                first.append(&mut say[0].actions);
                say[0].actions = first;
                branch(&say, &c.ask, c.accept, finish, speak, nodes, part)?
            };
            to.push((c.label.clone(), t));
        }
        nodes[at].next = NodeNext::Ask(to);
    }
    Ok(first)
}

fn accepts(ask: &[Choice]) -> bool {
    ask.iter().any(|c| c.accept || accepts(&c.ask))
}

fn node_line(id: u32, k: u32, n: &NodeOut) -> String {
    let mut s = format!("node {id} {k} {} {}", n.voice, q(&n.text));
    if let Some(e) = n.emote {
        let _ = write!(s, " emote {e}");
    }
    if let Some(e) = n.hero {
        let _ = write!(s, " hero {e}");
    }
    match &n.next {
        NodeNext::End => {}
        NodeNext::Then(m) => {
            let _ = write!(s, " then {m}");
        }
        NodeNext::Ask(c) => {
            s.push_str(" ask");
            for (label, to) in c {
                let _ = write!(s, " {} {to}", q(label));
            }
        }
    }
    if !n.actions.is_empty() {
        let _ = write!(s, " do {}", n.actions.join("; "));
    }
    s
}

/// The pieces a giver or a step makes (none for `Way::Nothing`): its counting events, then its own piece.
fn build_part(ctx: &Ctx, gate: Gate, needs: &Needs, said: &Said, part: &str, ids: &mut Ids) -> Result<Vec<Built>, Refusal> {
    let name = q(ctx.name);
    let (gate_test, finish_word, main_role, feed_key) = match gate {
        Gate::Start => (format!("quest {name} new"), format!("step {name} {}", ctx.first), Role::Giver, 0),
        Gate::Step(n) => (format!("step {name} = {n}"), format!("step {name} next"), Role::Main(n), n),
    };
    let talking = matches!(needs.way, Way::Talk(_));
    let fix_line = "change the outline's part as the message says (docs/LEVEL-AI.md, Quests as outlines)";
    check_tests(&needs.tests, part)?;
    check_actions(&said.actions, part, "do")?;
    check_actions(&said.after, part, "after")?;
    if matches!(needs.way, Way::Nothing) {
        if !said.say.is_empty() || !said.ask.is_empty() || !said.actions.is_empty() || !said.after.is_empty() || !needs.tests.is_empty() || !needs.bring.is_empty() {
            return Err(refuse(part, "it has lines or actions but no needs (nothing to set them off)", "give needs: talk, pickup, defeat, cleared, reach, on or if"));
        }
        return Ok(Vec::new());
    }
    if needs.anytime && gate == Gate::Start {
        return Err(refuse(part, "a giver always tests that the quest hasn't started", "leave anytime out of the giver"));
    }
    if (needs.size.is_some() || needs.turn.is_some() || needs.cylinder) && !matches!(needs.way, Way::Reach(_)) {
        return Err(refuse(part, "size, turn and shape go with reach", "give them with reach, or leave them out (an on area gives its own: \"on\": \"leave box at 0 0 5 size 4 4 4\")"));
    }
    if (needs.count.is_some() || needs.need.is_some()) && !matches!(needs.way, Way::Pickup(_) | Way::Defeat(_)) {
        return Err(refuse(part, "count goes with pickup or defeat", "leave count out, or test a value with if (\"if\": [\"value gongs >= 3\"])"));
    }
    if needs.need.is_some() && needs.count.is_none() {
        return Err(refuse(part, "need goes with count", "give count, the value they are counted in (\"count\": \"pieces\")"));
    }
    for (item, n) in &needs.bring {
        if *n == 0 {
            return Err(refuse(part, format!("bring {item} 0"), "bring 1 or more of an item"));
        }
    }
    if !talking {
        if !said.ask.is_empty() {
            return Err(refuse(part, "choices need a talk", "give needs.talk (or the giver's who): a character to talk to"));
        }
        for l in &said.say {
            if l.voice == Voice::Hero || l.emote.is_some() || l.hero.is_some() || !l.actions.is_empty() {
                return Err(refuse(part, format!("the line \"{}\" has the hero speaking, a gesture or actions, which need a talk", l.text), "give needs.talk (a character to talk to), or put the actions in do"));
            }
        }
    }
    let mut out = Vec::new();
    let mut tests = Vec::new();
    let mut near = None;
    let trigger = match &needs.way {
        Way::Nothing | Way::Talk(_) => String::new(),
        Way::Pickup(list) | Way::Defeat(list) => {
            let word = if matches!(needs.way, Way::Pickup(_)) { "pickup" } else { "defeat" };
            if list.is_empty() {
                return Err(refuse(part, format!("{word} names nothing"), format!("give the ids (or names) of the pieces: \"{word}\": [10, 11]")));
            }
            let things = list.iter().map(|p| ctx.id_of(p, part, word)).collect::<Result<Vec<u32>, _>>()?;
            near = Some(ctx.at_of(things[0]));
            match &needs.count {
                Some(v) => {
                    if !le::value_name_ok(v) || le::TEXT_NAMES.contains(&v.as_str()) {
                        return Err(refuse(part, format!("\"{v}\" can't name a value"), "give a value's name: letters, digits and _, not first a digit (and not money, hp, maxhp, time, clock or players)"));
                    }
                    let need = needs.need.unwrap_or(things.len() as u32);
                    if need == 0 || need as usize > things.len() {
                        return Err(refuse(part, format!("need {need} of {} {word}s", things.len()), format!("give need from 1 to {}", things.len())));
                    }
                    for (k, x) in things.iter().enumerate() {
                        let id = ids.give(Role::Feed(feed_key, k));
                        let lines = format!("event {id} {word} {x} do add {v} 1");
                        let piece = read_piece(&lines, part, fix_line)?;
                        out.push(Built { role: Role::Feed(feed_key, k), id, piece, near: Some(ctx.at_of(*x)) });
                    }
                    tests.push(format!("value {v} >= {need}"));
                    "when".to_string()
                }
                None if things.len() == 1 => format!("{word} {}", things[0]),
                None => return Err(refuse(part, format!("{} {word}s and no count", things.len()), "give count, a value to count them in (\"count\": \"pieces\"), so the ones done before the step count too")),
            }
        }
        Way::Cleared(s, wave) => {
            let id = ctx.id_of(s, part, "cleared")?;
            near = Some(ctx.at_of(id));
            match wave {
                Some(w) => format!("cleared {id} {w}"),
                None => format!("cleared {id}"),
            }
        }
        Way::Reach(spot) => {
            let at = match spot {
                Spot::At(a) => *a,
                Spot::Piece(p) => ctx.at_of(ctx.id_of(p, part, "reach")?),
            };
            let mut t = format!("{} at {}", if needs.cylinder { "cylinder" } else { "box" }, xyz(at));
            if let Some(turn) = needs.turn {
                let _ = write!(t, " turn {}", xyz(turn));
            }
            let _ = write!(t, " size {}", xyz(needs.size.unwrap_or(REACH_SIZE)));
            t
        }
        Way::On(words) => {
            let mut e = Edits::default();
            le::read_line(&mut e, &format!("event 1 {words} do heal")).map_err(|m| refuse(part, format!("on \"{words}\": {m}"), "give a trigger as the guide's events have them (--level-help, Events): enter, bought 14, won 5, leave box at 0 0 5 size 4 4 4, ..."))?;
            words.trim().to_string()
        }
        Way::When => "when".to_string(),
    };
    for (item, n) in &needs.bring {
        tests.push(format!("item {item} >= {n}"));
    }
    tests.extend(needs.tests.iter().cloned());
    if !needs.anytime {
        tests.push(gate_test);
    }
    if trigger == "when" && tests.is_empty() {
        return Err(refuse(part, "nothing to wait for", "give if: the tests that must hold (or another of needs' ways)"));
    }
    let mut finish: Vec<String> = needs.bring.iter().map(|(item, n)| format!("take {item} {n}")).collect();
    finish.extend(said.actions.iter().cloned());
    finish.push(finish_word);
    finish.extend(said.after.iter().cloned());
    let if_words = if tests.is_empty() { String::new() } else { format!(" if {}", tests.join(" and ")) };
    let id = ids.give(main_role);
    let lines = match &needs.way {
        Way::Talk(who) => {
            let (who_words, default) = match who {
                Who::Piece(p) => {
                    let c = ctx.id_of(p, part, "talk")?;
                    near = Some({
                        let a = ctx.at_of(c);
                        [a[0], a[1] + 2.5, a[2]]
                    });
                    (c.to_string(), ctx.world.names.get(&c).cloned())
                }
                Who::Town(n) => (format!("town {}", q(n)), Some(n.clone())),
            };
            let default = said.speaker.clone().or(default).map_or("none".to_string(), |n| q(&n));
            let speak = |v: &Voice| match v {
                Voice::Default => default.clone(),
                Voice::Hero => "hero".to_string(),
                Voice::Nobody => "none".to_string(),
                Voice::Named(n) => q(n),
            };
            for l in &said.say {
                check_actions(&l.actions, part, "a line's do")?;
            }
            if !said.ask.is_empty() && !accepts(&said.ask) {
                return Err(refuse(part, "none of the choices accepts", "give \"accept\": true to the choice that starts the quest (or does the step)"));
            }
            let mut nodes = Vec::new();
            branch(&said.say, &said.ask, said.ask.is_empty(), &finish, &speak, &mut nodes, part)?;
            let mut s = format!("talk {id} {who_words}{}{if_words}", once_words(needs.once));
            for (k, n) in nodes.iter().enumerate() {
                s.push('\n');
                s.push_str(&node_line(id, k as u32 + 1, n));
            }
            s
        }
        _ => {
            let mut actions = Vec::new();
            for l in &said.say {
                let v = match &l.voice {
                    Voice::Default => said.speaker.clone(),
                    Voice::Named(n) => Some(n.clone()),
                    _ => None,
                };
                actions.push(match v {
                    Some(n) => format!("say {} {}", q(&n), q(&l.text)),
                    None => format!("text {}", q(&l.text)),
                });
            }
            actions.extend(finish);
            format!("event {id} {trigger}{}{if_words} do {}", once_words(needs.once), actions.join("; "))
        }
    };
    let piece = read_piece(&lines, part, fix_line)?;
    out.push(Built { role: main_role, id, piece, near });
    Ok(out)
}

/// The quest's own line and its steps.
fn build_quest(o: &Outline, numbers: &[u32], id: u32, place: Place, ctx: &Ctx) -> Result<Built, Refusal> {
    let mut s = format!("quest {id} {}", q(&o.name));
    if o.side {
        s.push_str(" side");
    }
    if !o.about.is_empty() {
        let _ = write!(s, " about {}", q(&o.about));
    }
    for r in &o.reward {
        let _ = write!(s, " reward {r}");
    }
    let mut quest = read_piece(&s, "the quest", "give each reward as money N, item ITEM [N] or flag N")?;
    for (step, n) in o.steps.iter().zip(numbers) {
        let part = format!("step {n}");
        let mut t = format!("step {id} {n} {}", q(&step.text));
        // Part 124: a step done in another world, its marker a piece of that world (looked for there).
        if let Some(w) = step.world {
            let _ = write!(t, " in {w}");
        }
        match (&step.marker, step.world) {
            (Some(Pick::Id(m)), Some(_)) => {
                let _ = write!(t, " marker {m}");
            }
            (Some(Pick::Name(m)), Some(w)) => {
                return Err(refuse(&part, format!("step {n} is done in world {w}, and its marker \"{m}\" is named, not given by id"), "give the marker's id in that world, or write the quest across worlds (campaign or worlds), where names are looked for in each step's world"));
            }
            (Some(m), None) => {
                let _ = write!(t, " marker {}", ctx.id_of(m, &part, "marker")?);
            }
            (None, _) => {}
        }
        for r in &step.reward {
            let _ = write!(t, " reward {r}");
        }
        let mut e = Edits::default();
        e.pieces.insert(id, quest.clone());
        le::read_line(&mut e, &t).map_err(|m| refuse(&part, format!("{t}: {m}"), "give the step its words, a marker (a piece's id or name) and rewards as money N, item ITEM [N] or flag N"))?;
        quest = e.pieces.remove(&id).unwrap_or(quest);
    }
    *quest.place_mut() = place;
    Ok(Built { role: Role::Quest, id, piece: quest, near: None })
}

/// The steps' numbers: each its own, or the one after the last (from 1).
pub fn numbers(o: &Outline) -> Result<Vec<u32>, Refusal> {
    let mut out: Vec<u32> = Vec::new();
    for (i, s) in o.steps.iter().enumerate() {
        let n = s.n.unwrap_or_else(|| out.last().map_or(1, |l| l + 1));
        let part = format!("steps[{i}]");
        if n == 0 || n > le::QUEST_STEPS {
            return Err(refuse(&part, format!("step number {n}"), format!("number steps 1 to {}", le::QUEST_STEPS)));
        }
        if out.last().is_some_and(|l| *l >= n) {
            return Err(refuse(&part, format!("step {n} comes after step {}", out.last().copied().unwrap_or(0)), "give the steps in their numbers' order, each a higher number (or leave n out)"));
        }
        if s.text.trim().is_empty() {
            return Err(refuse(&part, "a step with no words", "give text: what the hero is to do, as the journal shows it"));
        }
        out.push(n);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------
// Compiling.

/// The ids of a step's pieces.
#[derive(Clone, Debug, PartialEq)]
pub struct StepIds {
    pub n: u32,
    pub main: Option<u32>,
    pub feeders: Vec<u32>,
}

/// What compiling an outline made.
#[derive(Clone, Debug, PartialEq)]
pub struct Compiled {
    /// The level's text after it (the text given, when nothing changed).
    pub text: String,
    pub changed: bool,
    /// Whether a quest of the name was there and was replaced.
    pub replaced: bool,
    pub quest: u32,
    pub giver: Option<u32>,
    pub giver_feeders: Vec<u32>,
    pub steps: Vec<StepIds>,
    /// The pieces made (`make`), and those its names found already there.
    pub made: Vec<(String, u32)>,
    pub reused: Vec<(String, u32)>,
    /// The kept lines' pieces, and the old quest's pieces that are gone.
    pub kept: Vec<u32>,
    pub removed: Vec<u32>,
    /// What to look at: the outline's warnings, and the checker's warnings it brought.
    pub warnings: Vec<String>,
    /// The checker's problems in `text`.
    pub problems: Vec<Problem>,
}

/// The second word of a piece's line (and of its node, step, name, editor and animname lines) given anew.
fn with_id(lines: &str, id: &str) -> String {
    lines
        .lines()
        .map(|l| {
            let t = l.trim_start();
            let Some(a) = t.find(char::is_whitespace) else { return t.to_string() };
            let rest = t[a..].trim_start();
            let b = rest.find(char::is_whitespace).unwrap_or(rest.len());
            format!("{} {id}{}", &t[..a], &rest[b..])
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a piece's place is only where the editor shows it (a talk, an event with no area): such a place stays as it
/// was when a part keeps its piece's id.
fn shown_only(p: &Piece) -> bool {
    match p {
        Piece::Talk(_) => true,
        Piece::Event(e) => !e.trigger.has_area(),
        _ => false,
    }
}

/// What of a quest one world's level holds (part 124, a quest across worlds; `Share::one()` for a quest of one world):
/// whether it holds the quest's line and steps (`home`), the quest's line as it stands, when it is another world's
/// (`old`: that world, and the line; None: this level's own, if it has one), and whether the quest spans worlds
/// (`span`: the warnings about the whole quest are then the caller's).
#[derive(Clone, Copy, Debug)]
pub struct Share<'a> {
    pub home: bool,
    pub old: Option<(u32, &'a UserQuest)>,
    pub span: bool,
}

impl Share<'_> {
    pub fn one() -> Share<'static> {
        Share { home: true, old: None, span: false }
    }
}

/// Outline `o` compiled into level `text` (world `pack`, one of the user's when `user_world`): a quest of its name
/// there replaced, all or nothing. `more` adds the caller's checks (the disc's things).
pub fn compile(text: &str, pack: u32, user_world: bool, o: &Outline, more: &dyn Fn(&str, &Edits) -> Vec<Problem>) -> Result<Compiled, Vec<Refusal>> {
    compile_in(text, pack, user_world, o, Share::one(), more)
}

/// A quest's line in a level by its name: its id and the line.
pub fn quest_line<'a>(e: &'a Edits, name: &str) -> Option<(u32, &'a UserQuest)> {
    e.pieces.iter().find_map(|(id, p)| match p {
        Piece::Quest(x) if x.name == name => Some((*id, x)),
        _ => None,
    })
}

/// Outline `o` compiled into level `text` as `compile` does, the level holding what `share` says of the quest (part
/// 124): its line only when it is the quest's home, its giver when `o` has one, and the parts of the steps done here
/// (those whose `world` is None; the others' steps are only lines of the quest's, `in` their worlds).
pub fn compile_in(text: &str, pack: u32, user_world: bool, o: &Outline, share: Share, more: &dyn Fn(&str, &Edits) -> Vec<Problem>) -> Result<Compiled, Vec<Refusal>> {
    let one = |r: Refusal| vec![r];
    // A world that is this one's is no other's.
    let mut o = o.clone();
    for s in &mut o.steps {
        if s.world == Some(pack) {
            s.world = None;
        }
    }
    if let Some((w, _)) = o.kept_in.iter().find(|(w, _)| *w != pack) {
        return Err(one(refuse("kept", format!("lines are kept in world {w}, not world {pack}"), "write the quest across worlds (campaign or worlds), or keep them in this world")));
    }
    let more_kept: Vec<String> = o.kept_in.drain(..).map(|(_, k)| k).collect();
    o.kept.extend(more_kept);
    let o = &o;
    if let Some(w) = o.giver.as_ref().and_then(|g| g.world).filter(|w| *w != pack) {
        return Err(one(refuse("giver", format!("the giver is in world {w}, not world {pack}"), "write the quest across worlds (--level-quest campaign, or quest_write with campaign or worlds), or give the giver in this world")));
    }
    if let Some((i, m)) = o.make.iter().enumerate().find(|(_, m)| m.world.is_some_and(|w| w != pack)) {
        return Err(one(refuse(&format!("make[{i}]"), format!("\"{}\" is made in world {}, not world {pack}", m.name, m.world.unwrap_or(pack)), "write the quest across worlds (campaign or worlds), or make it in this world")));
    }
    if o.home.is_some_and(|h| h != pack) && share.home && !share.span {
        return Err(one(refuse("home", format!("the quest's line is in world {}, not world {pack}", o.home.unwrap_or(pack)), "write the quest across worlds (campaign or worlds)")));
    }
    for (i, s) in o.steps.iter().enumerate() {
        if let (Some(w), true) = (s.world, s.needs.way != Way::Nothing || s.said != Said::default()) {
            return Err(one(refuse(&format!("steps[{i}]"), format!("the step is done in world {w}, but what it needs and says is written for world {pack}"), "write the quest across worlds (campaign or worlds) to give a step in another world its needs, or leave its needs out here")));
        }
    }
    if o.name.trim().is_empty() {
        return Err(one(refuse("quest", "the quest has no name", "give \"quest\": its name, as the journal shows it")));
    }
    if o.steps.is_empty() {
        return Err(one(refuse("steps", "the quest has no steps", "give steps: a list of {\"text\": ..., \"needs\": ...}")));
    }
    let numbers = numbers(o).map_err(one)?;
    let checked = |t: &str| {
        let (e, mut p) = le::check(t, pack, user_world);
        p.extend(more(t, &e));
        (e, p)
    };
    let text = if text.trim().is_empty() { format!("{}\n", le::HEADER) } else { text.to_string() };
    let (old, before) = checked(&text);
    // The quest as it stands: its own pieces and what each is (part 124: its line may be another world's, and only
    // the steps done here are this level's to have).
    let here_line = quest_line(&old, &o.name);
    let (roles, owned, old_quest) = match (share.old, here_line) {
        (Some((home, def)), line) => {
            let f = find(&old, &o.name, line.map(|l| l.0), def, &|n| def.steps.get(&n).is_some_and(|s| s.world.unwrap_or(home) == pack), true);
            (f.roles, f.owned, line.map(|l| l.0))
        }
        (None, Some((qid, def))) => {
            let f = find(&old, &o.name, Some(qid), def, &|n| def.steps.get(&n).is_some_and(|s| s.world.is_none()), true);
            (f.roles, f.owned, Some(qid))
        }
        (None, None) => (BTreeMap::new(), BTreeSet::new(), None),
    };
    let mut cur = old.clone();
    for id in &owned {
        cur.pieces.remove(id);
        cur.names.remove(id);
        cur.marks.remove(id);
        cur.anim_names.retain(|(w, _), _| *w != Some(*id));
    }
    // Pieces made, or found by their names.
    let mut made = Vec::new();
    let mut reused = Vec::new();
    for (i, m) in o.make.iter().enumerate() {
        let part = format!("make[{i}]");
        if m.name.trim().is_empty() {
            return Err(one(refuse(&part, "a piece made with no name", "give each piece made a name, for the steps to name it by")));
        }
        let hits: Vec<u32> = cur.names.iter().filter(|(id, n)| **n == m.name && cur.pieces.contains_key(id)).map(|(id, _)| *id).collect();
        match hits.as_slice() {
            [id] => reused.push((m.name.clone(), *id)),
            [] => {
                let done = ops::apply(&mut cur, &m.op, pack).map_err(|f| one(refuse(&part, f.error, f.fix)))?;
                let Some(id) = done.id else { return Err(one(refuse(&part, "it made no piece", "make a piece with part 67's add operation ({\"kind\": ..., ...} or {\"line\": ...})"))) };
                cur.names.insert(id, m.name.clone());
                made.push((m.name.clone(), id));
            }
            _ => return Err(one(refuse(&part, format!("{} pieces are named \"{}\" ({})", hits.len(), m.name, ids_text(&hits)), "give the piece made a name of its own"))),
        }
    }
    // The lines kept as they are, with their own ids where those are free.
    let mut kept = Vec::new();
    for (i, k) in o.kept.iter().enumerate() {
        let part = format!("kept[{i}]");
        let first = k.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')).unwrap_or("");
        let given = first.split_whitespace().nth(1).and_then(|w| w.parse::<u32>().ok());
        let lines = match given {
            Some(id) if cur.pieces.contains_key(&id) || cur.groups.contains_key(&id) => with_id(k, "_"),
            _ => k.clone(),
        };
        let done = ops::apply(&mut cur, &ops::Op::AddLine { text: lines, id: None }, pack).map_err(|f| one(refuse(&part, f.error, f.fix)))?;
        kept.extend(done.id);
    }
    // The quest and its parts, each with its old piece's id when it had one.
    let ctx = Ctx { name: &o.name, first: numbers[0], world: &cur.clone() };
    let mut ids = Ids { roles: roles.clone(), taken: cur.pieces.keys().chain(cur.groups.keys()).copied().collect(), next: old.next_id().max(cur.next_id()) };
    let quest_id = if share.home { ids.give(Role::Quest) } else { 0 };
    let old_place = old_quest.and_then(|id| old.pieces.get(&id)).map(Piece::place);
    let mut quest_place = old_place.unwrap_or_default();
    if let Some(at) = o.at {
        quest_place.at = at;
    } else if old_place.is_none() {
        // A new quest is shown above its giver.
        if let Some(Giver { needs: Needs { way: Way::Talk(Who::Piece(p)), .. }, .. }) = &o.giver {
            if let Ok(c) = ctx.id_of(p, "giver", "who") {
                let a = ctx.at_of(c);
                quest_place.at = [a[0], a[1] + 2.0, a[2]];
            }
        }
    }
    let mut built = Vec::new();
    let mut parts: BTreeMap<u32, String> = BTreeMap::new();
    if share.home {
        built.push(build_quest(o, &numbers, quest_id, quest_place, &ctx).map_err(one)?);
        parts.insert(quest_id, "the quest".into());
    }
    if let Some(g) = &o.giver {
        for b in build_part(&ctx, Gate::Start, &g.needs, &g.said, "giver", &mut ids).map_err(one)? {
            parts.insert(b.id, "giver".into());
            built.push(b);
        }
    }
    let mut warnings = Vec::new();
    if !share.span && o.giver.as_ref().is_none_or(|g| g.needs.way == Way::Nothing) && o.kept.is_empty() {
        warnings.push(format!("nothing in the outline starts quest \"{}\" (give a giver)", o.name));
    }
    for (s, &n) in o.steps.iter().zip(&numbers) {
        let part = format!("step {n}");
        // A step done in another world has its parts there (part 124).
        if s.world.is_some() {
            continue;
        }
        if s.needs.way == Way::Nothing {
            warnings.push(format!("step {n} has no needs: nothing in the outline moves the quest past it"));
        }
        for b in build_part(&ctx, Gate::Step(n), &s.needs, &s.said, &part, &mut ids).map_err(one)? {
            parts.insert(b.id, part.clone());
            built.push(b);
        }
    }
    for (i, &id) in kept.iter().enumerate() {
        parts.insert(id, format!("kept[{i}]"));
    }
    for (i, (_, id)) in made.iter().enumerate() {
        parts.insert(*id, format!("make[{i}]"));
    }
    // Into the level: an old piece's place where the editor shows it, its name and its editor line kept.
    let mut answer = Compiled {
        text: String::new(),
        changed: false,
        replaced: old_quest.is_some(),
        quest: quest_id,
        giver: None,
        giver_feeders: Vec::new(),
        steps: numbers.iter().map(|&n| StepIds { n, main: None, feeders: Vec::new() }).collect(),
        made,
        reused,
        kept,
        removed: Vec::new(),
        warnings,
        problems: Vec::new(),
    };
    for mut b in built {
        let was = old.pieces.get(&b.id).filter(|_| owned.contains(&b.id));
        match was {
            // A part that plays as its piece did keeps its piece's lines as they were.
            Some(w) if as_played(w) == as_played(&b.piece) => b.piece = w.clone(),
            Some(w) if shown_only(w) && shown_only(&b.piece) && std::mem::discriminant(w) == std::mem::discriminant(&b.piece) => *b.piece.place_mut() = w.place(),
            _ if shown_only(&b.piece) => {
                let at = b.near.or_else(|| match b.role {
                    Role::Main(n) => o.steps.iter().zip(&numbers).find(|(_, m)| **m == n).and_then(|(s, _)| s.marker.as_ref()).and_then(|m| ctx.id_of(m, "", "").ok()).map(|m| {
                        let a = ctx.at_of(m);
                        [a[0], a[1] + 2.5, a[2]]
                    }),
                    _ => None,
                });
                b.piece.place_mut().at = at.unwrap_or(quest_place.at);
            }
            _ => {}
        }
        if owned.contains(&b.id) {
            if let Some(n) = old.names.get(&b.id) {
                cur.names.insert(b.id, n.clone());
            }
            if let Some(m) = old.marks.get(&b.id) {
                cur.marks.insert(b.id, *m);
            }
            for (k, v) in old.anim_names.iter().filter(|((w, _), _)| *w == Some(b.id)) {
                cur.anim_names.insert(k.clone(), *v);
            }
        }
        match b.role {
            Role::Quest => {}
            Role::Giver => answer.giver = Some(b.id),
            Role::Feed(0, _) => answer.giver_feeders.push(b.id),
            Role::Main(n) => {
                if let Some(s) = answer.steps.iter_mut().find(|s| s.n == n) {
                    s.main = Some(b.id);
                }
            }
            Role::Feed(n, _) => {
                if let Some(s) = answer.steps.iter_mut().find(|s| s.n == n) {
                    s.feeders.push(b.id);
                }
            }
        }
        cur.pieces.insert(b.id, b.piece);
    }
    answer.removed = owned.iter().copied().filter(|id| !cur.pieces.contains_key(id)).collect();
    let new_text = ops::patch(&text, &old, &cur);
    let (_, now) = checked(&new_text);
    let fresh = ops::fresh(&before, &now);
    let at_line: BTreeMap<usize, u32> = le::piece_lines(&new_text).iter().map(|(id, l)| (*l, *id)).collect();
    let errors: Vec<Refusal> = fresh
        .iter()
        .filter(|p| p.error)
        .map(|p| {
            // The piece whose lines it is in: the last one to start at or before it.
            let id = at_line.range(..=p.line).next_back().map(|(_, id)| *id);
            let part = id.and_then(|id| parts.get(&id).cloned()).unwrap_or_else(|| "the world".into());
            let fix = match id {
                Some(id) if parts.contains_key(&id) => format!("change {part} of the outline as the message says (its lines would be: {})", ops::piece_block(&cur, id)),
                _ => "change the outline as the message says".into(),
            };
            refuse(&part, p.message.clone(), fix)
        })
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    answer.warnings.extend(fresh.iter().filter(|p| !p.error).map(|p| p.message.clone()));
    answer.changed = new_text != text;
    answer.text = if answer.changed { new_text } else { text };
    answer.problems = now;
    Ok(answer)
}

// ---------------------------------------------------------------------------------------------------------------
// Reading back.

/// A quest read back: its outline, the piece of each part, every piece that is the quest's own, those kept as they
/// are, and the pieces the outline names by id.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub outline: Outline,
    pub quest: u32,
    pub roles: BTreeMap<Role, u32>,
    pub owned: BTreeSet<u32>,
    pub kept: Vec<u32>,
    pub refs: BTreeSet<u32>,
}

fn tests_name(tests: &[Test], name: &str) -> bool {
    tests.iter().any(|t| matches!(t, Test::Quest { name: n, .. } | Test::Step { name: n, .. } if n == name))
}

fn actions_name(actions: &[Action], name: &str) -> bool {
    actions.iter().any(|a| match a {
        Action::Step { name: n, .. } | Action::Done(n) | Action::Quest { name: n, .. } => n == name,
        Action::If(t) => tests_name(t, name),
        _ => false,
    })
}

/// Whether a piece tests or moves quest `name`.
fn mentions(p: &Piece, name: &str) -> bool {
    match p {
        Piece::Event(e) => tests_name(&e.tests, name) || actions_name(&e.actions, name),
        Piece::Talk(t) => tests_name(&t.tests, name) || t.nodes.values().any(|n| actions_name(&n.actions, name)),
        _ => false,
    }
}

/// The values a piece tests (its tests and its `if` actions').
fn tested_values(p: &Piece) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut look = |tests: &[Test]| {
        for t in tests {
            if let Test::Value { name, .. } = t {
                out.insert(name.clone());
            }
        }
    };
    match p {
        Piece::Event(e) => {
            look(&e.tests);
            for a in &e.actions {
                if let Action::If(t) = a {
                    look(t);
                }
            }
        }
        Piece::Talk(t) => {
            look(&t.tests);
            for a in t.nodes.values().flat_map(|n| &n.actions) {
                if let Action::If(t) = a {
                    look(t);
                }
            }
        }
        _ => {}
    }
    out
}

/// The values a piece uses in any way (`Edits::uses`: tested, set, added, shown).
fn used_values(id: u32, p: &Piece) -> BTreeSet<String> {
    Edits { pieces: [(id, p.clone())].into(), ..Edits::default() }.uses().values.into_keys().collect()
}

/// An event that does nothing but count value `v`.
fn only_counts(p: &Piece, v: &str) -> bool {
    matches!(p, Piece::Event(e) if !e.actions.is_empty() && e.actions.iter().all(|a| matches!(a, Action::Add { name, .. } | Action::Set { name, .. } if name == v)))
}

fn gate_test(gate: Gate, name: &str, t: &Test) -> bool {
    match (gate, t) {
        (Gate::Start, Test::Quest { name: n, is: QuestIs::New }) => n == name,
        (Gate::Step(k), Test::Step { name: n, op: Cmp::Eq, n: m }) => n == name && *m == k as i32,
        _ => false,
    }
}

fn piece_tests(p: &Piece) -> &[Test] {
    match p {
        Piece::Event(e) => &e.tests,
        Piece::Talk(t) => &t.tests,
        _ => &[],
    }
}

fn finishes(gate: Gate, name: &str, first: u32, a: &Action) -> bool {
    match (gate, a) {
        (Gate::Start, Action::Step { name: n, to: Some(k) }) => n == name && *k == first,
        (Gate::Step(_), Action::Step { name: n, to: None }) => n == name,
        _ => false,
    }
}

fn voice_of(s: &Speaker) -> Voice {
    match s {
        Speaker::None => Voice::Nobody,
        Speaker::Hero => Voice::Hero,
        Speaker::Named(n) => Voice::Named(n.clone()),
    }
}

fn texts(actions: &[Action]) -> Vec<String> {
    actions.iter().map(le::action_text).collect()
}

/// One branch of a talk read back: its lines, its choices, and where it ends with the quest started or the step done
/// (the actions before that, and after).
struct Branch {
    lines: Vec<Line>,
    ask: Vec<(String, Branch)>,
    finish: Option<(Vec<Action>, Vec<Action>)>,
}

fn read_branch(t: &Talk, start: u32, seen: &mut BTreeSet<u32>, done: &dyn Fn(&Action) -> bool) -> Option<Branch> {
    let mut b = Branch { lines: Vec::new(), ask: Vec::new(), finish: None };
    if start == 0 {
        return Some(b);
    }
    let mut at = start;
    loop {
        if !seen.insert(at) {
            return None;
        }
        let node = t.nodes.get(&at)?;
        let line = |actions: Vec<String>| Line { voice: voice_of(&node.speaker), text: node.text.clone(), emote: node.emote, hero: node.hero_emote, actions };
        let ends: Vec<usize> = node.actions.iter().enumerate().filter(|(_, a)| done(a)).map(|(i, _)| i).collect();
        match ends.as_slice() {
            [i] => {
                if node.next != NodeNext::End {
                    return None;
                }
                let l = line(Vec::new());
                // A lone node with no box only carries what is done.
                if !(b.lines.is_empty() && l.voice == Voice::Nobody && l.text.is_empty() && l.emote.is_none() && l.hero.is_none()) {
                    b.lines.push(l);
                }
                b.finish = Some((node.actions[..*i].to_vec(), node.actions[i + 1..].to_vec()));
                return Some(b);
            }
            [] => {
                b.lines.push(line(texts(&node.actions)));
                match &node.next {
                    NodeNext::End => return Some(b),
                    NodeNext::Then(m) => at = *m,
                    NodeNext::Ask(c) => {
                        for (label, to) in c {
                            b.ask.push((label.clone(), read_branch(t, *to, seen, done)?));
                        }
                        return Some(b);
                    }
                }
            }
            _ => return None,
        }
    }
}

/// The choices of a branch, and each finish found in it.
fn choices(b: Vec<(String, Branch)>, finishes: &mut Vec<(Vec<Action>, Vec<Action>)>) -> Vec<Choice> {
    b.into_iter()
        .map(|(label, br)| {
            let accept = br.finish.is_some();
            finishes.extend(br.finish);
            Choice { label, say: br.lines, ask: choices(br.ask, finishes), accept, actions: Vec::new() }
        })
        .collect()
}

/// The speaker most lines have is the conversation's (its first named one): their lines say no name of their own.
fn set_speaker(said: &mut Said) {
    fn first(lines: &[Line], ask: &[Choice]) -> Option<String> {
        lines.iter().find_map(|l| if let Voice::Named(n) = &l.voice { Some(n.clone()) } else { None }).or_else(|| ask.iter().find_map(|c| first(&c.say, &c.ask)))
    }
    fn plain(lines: &mut [Line], ask: &mut [Choice], who: &str) {
        for l in lines.iter_mut() {
            if l.voice == Voice::Named(who.to_string()) {
                l.voice = Voice::Default;
            }
        }
        for c in ask {
            plain(&mut c.say, &mut c.ask, who);
        }
    }
    if let Some(who) = first(&said.say, &said.ask) {
        plain(&mut said.say, &mut said.ask, &who);
        said.speaker = Some(who);
    }
}

/// The `bring` of a part: the takes it starts with that its tests ask for (`item X >= N` then `take X N`).
fn bring_of(tests: &mut Vec<Test>, before: &mut Vec<Action>) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    while let Some(Action::Take { item, n }) = before.first() {
        let Some(k) = tests.iter().position(|t| matches!(t, Test::Item { id, op: Cmp::Ge, n: m } if id == item && *m == *n as i32)) else { break };
        out.push((*item, *n));
        tests.remove(k);
        before.remove(0);
    }
    out
}

/// A piece of the quest's read as the giver's (or a step's) part, in the forms compiling makes; None when it isn't one.
/// With `count`, a `when` event whose first test is a value counted by its feeders `feeds` (the ids that count it).
fn express(e: &Edits, id: u32, gate: Gate, name: &str, first: u32, count: Option<(&str, &[u32])>) -> Option<(Needs, Said)> {
    let p = e.pieces.get(&id)?;
    let done = |a: &Action| finishes(gate, name, first, a);
    let mut tests: Vec<Test> = piece_tests(p).to_vec();
    let gates: Vec<usize> = tests.iter().enumerate().filter(|(_, t)| gate_test(gate, name, t)).map(|(i, _)| i).collect();
    let mut needs = Needs::default();
    match gates.as_slice() {
        [i] => {
            tests.remove(*i);
        }
        [] if gate != Gate::Start => needs.anytime = true,
        _ => return None,
    }
    // No other test of the quest: those are the step test's alone.
    if tests_name(&tests, name) {
        return None;
    }
    let mut said = Said::default();
    let (before, after) = match p {
        Piece::Talk(t) => {
            needs.way = Way::Talk(match &t.who {
                TalkWho::Added(c) => Who::Piece(Pick::Id(*c)),
                TalkWho::Town(n) => Who::Town(n.clone()),
            });
            needs.once = t.once;
            let start = *t.nodes.keys().next()?;
            let mut seen = BTreeSet::new();
            let top = read_branch(t, start, &mut seen, &done)?;
            if seen.len() != t.nodes.len() {
                return None;
            }
            let mut ends = Vec::new();
            ends.extend(top.finish);
            said.say = top.lines;
            said.ask = choices(top.ask, &mut ends);
            let (b, a) = ends.first()?.clone();
            if ends.iter().any(|x| *x != (b.clone(), a.clone())) {
                return None;
            }
            (b, a)
        }
        Piece::Event(ev) => {
            needs.once = ev.once;
            let ends: Vec<usize> = ev.actions.iter().enumerate().filter(|(_, a)| done(a)).map(|(i, _)| i).collect();
            let [i] = ends.as_slice() else { return None };
            let mut before = ev.actions[..*i].to_vec();
            let after = ev.actions[i + 1..].to_vec();
            // The lines said first.
            while let Some(a) = before.first() {
                let l = match a {
                    Action::Say { who, text } => Line::new(Voice::Named(who.clone()), text),
                    Action::Text(text) => Line::new(Voice::Nobody, text),
                    _ => break,
                };
                said.say.push(l);
                before.remove(0);
            }
            needs.way = match &ev.trigger {
                Trigger::Pickup(x) => Way::Pickup(vec![Pick::Id(*x)]),
                Trigger::Defeat(x) => Way::Defeat(vec![Pick::Id(*x)]),
                Trigger::Cleared { id, wave } => Way::Cleared(Pick::Id(*id), *wave),
                Trigger::Area => {
                    needs.cylinder = ev.shape == Shape::Cylinder;
                    if ev.place.size != REACH_SIZE {
                        needs.size = Some(ev.place.size);
                    }
                    if ev.place.turn != [0.0; 3] {
                        needs.turn = Some(ev.place.turn);
                    }
                    Way::Reach(Spot::At(ev.place.at))
                }
                Trigger::When => match count {
                    Some((v, feeds)) => {
                        let k = tests.iter().position(|t| matches!(t, Test::Value { name: n, op: Cmp::Ge, .. } if n == v))?;
                        let Test::Value { n: need, .. } = tests.remove(k) else { return None };
                        let mut list = Vec::new();
                        let mut word = None;
                        for f in feeds {
                            let Some(Piece::Event(fe)) = e.pieces.get(f) else { return None };
                            let w = match fe.trigger {
                                Trigger::Pickup(x) => ("pickup", x),
                                Trigger::Defeat(x) => ("defeat", x),
                                _ => return None,
                            };
                            if word.is_some_and(|k| k != w.0) {
                                return None;
                            }
                            word = Some(w.0);
                            list.push(Pick::Id(w.1));
                        }
                        needs.count = Some(v.to_string());
                        if need != feeds.len() as i32 {
                            needs.need = Some(u32::try_from(need).ok()?);
                        }
                        if word == Some("pickup") { Way::Pickup(list) } else { Way::Defeat(list) }
                    }
                    None => Way::When,
                },
                t if t.has_area() => {
                    let mut w = le::trigger_text(t);
                    let _ = write!(w, " {}", if ev.shape == Shape::Cylinder { "cylinder" } else { "box" });
                    let pl = ev.place;
                    if pl.at != [0.0; 3] {
                        let _ = write!(w, " at {}", xyz(pl.at));
                    }
                    if pl.turn != [0.0; 3] {
                        let _ = write!(w, " turn {}", xyz(pl.turn));
                    }
                    let _ = write!(w, " size {}", xyz(pl.size));
                    Way::On(w)
                }
                t => Way::On(le::trigger_text(t)),
            };
            (before, after)
        }
        _ => return None,
    };
    let mut before = before;
    needs.bring = bring_of(&mut tests, &mut before);
    needs.tests = tests.iter().map(le::test_text).collect();
    said.actions = texts(&before);
    said.after = texts(&after);
    set_speaker(&mut said);
    Some((needs, said))
}

/// A talk's nodes numbered as compiling numbers them: from its first, each branch's lines in a row, then each choice's
/// branch in turn (left as they are when they don't make a tree).
fn renumbered(t: &Talk) -> Talk {
    fn walk(t: &Talk, n: u32, order: &mut Vec<u32>) -> bool {
        if n == 0 {
            return true;
        }
        if order.contains(&n) {
            return false;
        }
        let Some(node) = t.nodes.get(&n) else { return false };
        order.push(n);
        match &node.next {
            NodeNext::End => true,
            NodeNext::Then(m) => walk(t, *m, order),
            NodeNext::Ask(c) => c.iter().all(|(_, m)| walk(t, *m, order)),
        }
    }
    let Some(&start) = t.nodes.keys().next() else { return t.clone() };
    let mut order = Vec::new();
    if !walk(t, start, &mut order) || order.len() != t.nodes.len() {
        return t.clone();
    }
    let new = |old: u32| if old == 0 { 0 } else { order.iter().position(|o| *o == old).map_or(old, |i| i as u32 + 1) };
    let mut out = t.clone();
    out.nodes = order
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let mut node: Node = t.nodes[o].clone();
            node.next = match node.next {
                NodeNext::End => NodeNext::End,
                NodeNext::Then(m) => NodeNext::Then(new(m)),
                NodeNext::Ask(c) => NodeNext::Ask(c.into_iter().map(|(l, m)| (l, new(m))).collect()),
            };
            (i as u32 + 1, node)
        })
        .collect();
    out
}

/// A piece as it plays: where the editor shows it left out, its tests in one order, a talk's nodes numbered as compiling
/// numbers them.
fn as_played(p: &Piece) -> Piece {
    let mut p = p.clone();
    let order = |t: &mut Vec<Test>| t.sort_by_key(le::test_text);
    match &mut p {
        Piece::Talk(t) => {
            t.place = Place::default();
            order(&mut t.tests);
            *t = renumbered(t);
        }
        Piece::Event(e) => {
            if !e.trigger.has_area() {
                e.place = Place::default();
            }
            order(&mut e.tests);
        }
        _ => {}
    }
    p
}

/// Whether a part, compiled with its pieces' ids, makes those pieces again.
fn makes_again(ctx: &Ctx, gate: Gate, needs: &Needs, said: &Said, roles: BTreeMap<Role, u32>) -> bool {
    let want = roles.clone();
    let mut ids = Ids::exact(roles);
    match build_part(ctx, gate, needs, said, "", &mut ids) {
        Ok(built) => built.len() == want.len() && built.iter().all(|b| want.get(&b.role) == Some(&b.id) && ctx.world.pieces.get(&b.id).is_some_and(|p| as_played(p) == as_played(&b.piece))),
        Err(_) => false,
    }
}

/// What of a quest one level holds, read back (`find`): the giver, the parts of its steps (by number) as an outline
/// says them, each piece's role, the pieces that are the quest's own, and those of them no part says (kept as they
/// are).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub giver: Option<Giver>,
    pub parts: BTreeMap<u32, (Needs, Said)>,
    pub roles: BTreeMap<Role, u32>,
    pub owned: BTreeSet<u32>,
    pub kept: Vec<u32>,
}

/// Whether a level has anything of quest `name`'s: its line, or a piece that tests it or moves it on (part 124: the
/// worlds a quest across worlds touches).
pub fn touches(e: &Edits, name: &str) -> bool {
    quest_line(e, name).is_some() || e.pieces.values().any(|p| mentions(p, name))
}

/// The pieces of quest `name` in level `e` and what each is to an outline: `qid` its quest line's piece when this level
/// holds it, `def` the quest's line (this level's, or another world's for a quest across worlds, part 124), `mine` the
/// steps done in this world (the only ones whose pieces are looked for here), `giver_here` whether the giver is looked
/// for here (a quest across worlds has one; a second is kept as it is).
pub fn find(e: &Edits, name: &str, qid: Option<u32>, def: &UserQuest, mine: &dyn Fn(u32) -> bool, giver_here: bool) -> Found {
    let first = def.steps.keys().next().copied().unwrap_or(1);
    // Its own pieces: the quest, what tests or moves it, and what only counts a value they test.
    let mut owned: BTreeSet<u32> = qid.into_iter().collect();
    owned.extend(e.pieces.iter().filter(|(_, p)| mentions(p, name)).map(|(id, _)| *id));
    let mut feeders: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let tested: BTreeSet<String> = owned.iter().flat_map(|id| tested_values(&e.pieces[id])).collect();
    for v in tested {
        let cands: Vec<u32> = e.pieces.iter().filter(|(id, p)| !owned.contains(id) && only_counts(p, &v)).map(|(id, _)| *id).collect();
        if cands.is_empty() {
            continue;
        }
        let shared = e.pieces.iter().any(|(id, p)| !owned.contains(id) && !cands.contains(id) && used_values(*id, p).contains(&v));
        if !shared {
            owned.extend(cands.iter().copied());
            feeders.insert(v, cands);
        }
    }
    let ctx = Ctx { name, first, world: e };
    let mut roles: BTreeMap<Role, u32> = qid.map(|id| (Role::Quest, id)).into_iter().collect();
    let candidates: Vec<u32> = owned.iter().copied().filter(|id| Some(*id) != qid && !feeders.values().any(|f| f.contains(id))).collect();
    // A part read, tried with its value counted by its feeders first, then without.
    let try_part = |id: u32, gate: Gate, roles: &mut BTreeMap<Role, u32>| -> Option<(Needs, Said)> {
        let key = match gate {
            Gate::Start => 0,
            Gate::Step(n) => n,
        };
        let main = if gate == Gate::Start { Role::Giver } else { Role::Main(key) };
        let first_value = piece_tests(&e.pieces[&id]).iter().find_map(|t| match t {
            Test::Value { name: v, op: Cmp::Ge, .. } => feeders.get_key_value(v),
            _ => None,
        });
        if let (Some((v, feeds)), Some(Piece::Event(ev))) = (first_value, e.pieces.get(&id)) {
            if ev.trigger == Trigger::When {
                if let Some((needs, said)) = express(e, id, gate, name, first, Some((v.as_str(), feeds.as_slice()))) {
                    let mut r: BTreeMap<Role, u32> = feeds.iter().enumerate().map(|(k, f)| (Role::Feed(key, k), *f)).collect();
                    r.insert(main, id);
                    if makes_again(&ctx, gate, &needs, &said, r.clone()) {
                        roles.extend(r);
                        return Some((needs, said));
                    }
                }
            }
        }
        let (needs, said) = express(e, id, gate, name, first, None)?;
        makes_again(&ctx, gate, &needs, &said, [(main, id)].into()).then(|| {
            roles.insert(main, id);
            (needs, said)
        })
    };
    let mut giver = None;
    if giver_here {
        if let Some(&id) = candidates.iter().find(|id| piece_tests(&e.pieces[id]).iter().any(|t| gate_test(Gate::Start, name, t))) {
            giver = try_part(id, Gate::Start, &mut roles).map(|(needs, said)| Giver { world: None, needs, said });
        }
    }
    let steps: Vec<u32> = def.steps.keys().copied().filter(|n| mine(*n)).collect();
    let mut parts: BTreeMap<u32, (Needs, Said)> = BTreeMap::new();
    let mut claimed: BTreeSet<u32> = BTreeSet::new();
    for &n in &steps {
        let Some(&id) = candidates.iter().find(|id| Some(**id) != roles.get(&Role::Giver).copied() && piece_tests(&e.pieces[id]).iter().any(|t| gate_test(Gate::Step(n), name, t))) else { continue };
        claimed.insert(n);
        if let Some(x) = try_part(id, Gate::Step(n), &mut roles) {
            parts.insert(n, x);
        }
    }
    // Pieces that move the quest on with no test of its step: each to the next step (done here) nothing moves on.
    let done: BTreeSet<u32> = roles.values().copied().collect();
    for &id in &candidates {
        let p = &e.pieces[&id];
        if done.contains(&id) || tests_name(piece_tests(p), name) {
            continue;
        }
        let next_step = |a: &Action| matches!(a, Action::Step { name: n, to: None } if n == name);
        let moves = match p {
            Piece::Event(ev) => ev.actions.iter().any(next_step),
            Piece::Talk(t) => t.nodes.values().any(|n| n.actions.iter().any(next_step)),
            _ => false,
        };
        let Some(&n) = steps.iter().find(|n| !claimed.contains(n)) else { break };
        if !moves {
            continue;
        }
        if let Some(x) = try_part(id, Gate::Step(n), &mut roles) {
            claimed.insert(n);
            parts.insert(n, x);
        }
    }
    let expressed: BTreeSet<u32> = roles.values().copied().collect();
    let kept: Vec<u32> = owned.iter().copied().filter(|id| !expressed.contains(id)).collect();
    Found { giver, parts, roles, owned, kept }
}

/// The steps of a quest's line as an outline gives them, each with its part (`parts`, by number; taken from it).
pub fn steps_of(quest: &UserQuest, parts: &mut BTreeMap<u32, (Needs, Said)>) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut last = 0;
    for (&n, s) in &quest.steps {
        let (needs, said) = parts.remove(&n).unwrap_or_default();
        steps.push(Step { world: s.world, n: (n != last + 1).then_some(n), text: s.text.clone(), marker: s.marker.map(Pick::Id), reward: s.rewards.iter().map(prize_words).collect(), needs, said });
        last = n;
    }
    steps
}

/// An outline's head (its name, side, about, rewards and where the editor shows it) from a quest's line, with no
/// giver, steps or lines kept yet.
pub fn head_of(name: &str, quest: &UserQuest) -> Outline {
    Outline {
        name: name.to_string(),
        side: quest.side,
        about: quest.about.clone(),
        reward: quest.rewards.iter().map(prize_words).collect(),
        at: (quest.place.at != [0.0; 3]).then_some(quest.place.at),
        ..Outline::default()
    }
}

/// Quest `name` of a level read back as an outline. Fails (with how to put it right) when the level has no quest line
/// of that name. A step done in another world (part 124: `in WORLD` on its line) is read as its line alone, with its
/// world; its pieces are that world's.
pub fn read(e: &Edits, name: &str) -> Result<Reading, (String, String)> {
    let Some((qid, quest)) = quest_line(e, name) else {
        let names: Vec<String> = e.pieces.values().filter_map(|p| if let Piece::Quest(x) = p { Some(q(&x.name)) } else { None }).collect();
        return Err(if names.is_empty() {
            (format!("the world has no quest line named \"{name}\" (it has no quest lines)"), "write the quest as an outline (quest_write) to make it".into())
        } else {
            (format!("the world has no quest line named \"{name}\""), format!("give one of its quests' names exactly: {}", names.join(", ")))
        });
    };
    let Found { giver, mut parts, roles, owned, kept } = find(e, name, Some(qid), quest, &|n| quest.steps.get(&n).is_some_and(|s| s.world.is_none()), true);
    let outline = Outline { giver, steps: steps_of(quest, &mut parts), kept: kept.iter().map(|id| ops::piece_block(e, *id)).collect(), ..head_of(name, quest) };
    let refs = outline.picks_of(&|w| w.is_none()).into_iter().filter_map(|p| if let Pick::Id(id) = p { Some(id) } else { None }).collect();
    Ok(Reading { outline, quest: qid, roles, owned, kept, refs })
}

impl Outline {
    /// The pieces the outline names (who it is given by, markers, what is picked up, defeated, cleared or reached).
    pub fn picks(&self) -> Vec<Pick> {
        self.picks_of(&|_| true)
    }

    /// The pieces the outline's parts in some worlds name (part 124): those whose world (the giver's or a step's, None
    /// for the outline's own) `here` takes.
    pub fn picks_of(&self, here: &dyn Fn(Option<u32>) -> bool) -> Vec<Pick> {
        let mut out = Vec::new();
        let mut needs = |n: &Needs| match &n.way {
            Way::Talk(Who::Piece(p)) | Way::Cleared(p, _) | Way::Reach(Spot::Piece(p)) => out.push(p.clone()),
            Way::Pickup(l) | Way::Defeat(l) => out.extend(l.iter().cloned()),
            _ => {}
        };
        if let Some(g) = self.giver.as_ref().filter(|g| here(g.world)) {
            needs(&g.needs);
        }
        for s in self.steps.iter().filter(|s| here(s.world)) {
            needs(&s.needs);
        }
        for s in self.steps.iter().filter(|s| here(s.world)) {
            out.extend(s.marker.clone());
        }
        let mut seen = Vec::new();
        out.retain(|p| {
            let new = !seen.contains(p);
            seen.push(p.clone());
            new
        });
        out
    }

    /// The outline as text for people to read (the JSON form is the one written back), each piece given by id with
    /// its name in the Hierarchy when `names` has one.
    pub fn text(&self, names: &BTreeMap<u32, String>) -> String {
        self.text_across(&|_| names)
    }

    /// The outline as text, as `text` gives it, each part's pieces named by the names of its world (part 124, a quest
    /// across worlds: `names` takes the giver's or a step's world, None for the outline's own).
    pub fn text_across<'n>(&self, names: &dyn Fn(Option<u32>) -> &'n BTreeMap<u32, String>) -> String {
        let mut s = format!("quest {}", q(&self.name));
        if self.side {
            s.push_str(" side");
        }
        if !self.about.is_empty() {
            let _ = write!(s, " about {}", q(&self.about));
        }
        for r in &self.reward {
            let _ = write!(s, " reward {r}");
        }
        s.push('\n');
        if let Some(h) = self.home {
            let _ = writeln!(s, "  its line in world {h}");
        }
        let in_world = |w: Option<u32>| w.map_or(String::new(), |w| format!(" (in world {w})"));
        match &self.giver {
            Some(g) if g.needs.way != Way::Nothing => {
                let pick_text = |p: &Pick| pick_named(p, names(g.world));
                let _ = writeln!(s, "  given by{}: {}", in_world(g.world), needs_text(&g.needs, &pick_text));
                said_text(&mut s, &g.said, "    ", "starts it");
            }
            _ => s.push_str("  given by: nothing in the outline\n"),
        }
        let mut last = 0;
        for st in &self.steps {
            let n = st.n.unwrap_or(last + 1);
            last = n;
            let pick_text = |p: &Pick| pick_named(p, names(st.world));
            let _ = write!(s, "  step {n}{}: {}", in_world(st.world), q(&st.text));
            if let Some(m) = &st.marker {
                let _ = write!(s, " (marker {})", pick_text(m));
            }
            for r in &st.reward {
                let _ = write!(s, " reward {r}");
            }
            s.push('\n');
            if st.needs.way == Way::Nothing {
                s.push_str("    needs: nothing in the outline\n");
            } else {
                let _ = writeln!(s, "    needs: {}", needs_text(&st.needs, &pick_text));
            }
            said_text(&mut s, &st.said, "    ", "does the step");
        }
        if !self.kept.is_empty() || !self.kept_in.is_empty() {
            s.push_str("  kept as they are:\n");
            for (w, k) in self.kept.iter().map(|k| (None, k)).chain(self.kept_in.iter().map(|(w, k)| (Some(*w), k))) {
                if let Some(w) = w {
                    let _ = writeln!(s, "    (in world {w})");
                }
                for l in k.lines() {
                    let _ = writeln!(s, "    {l}");
                }
            }
        }
        s
    }
}

fn pick_named(p: &Pick, names: &BTreeMap<u32, String>) -> String {
    match p {
        Pick::Id(id) => match names.get(id) {
            Some(n) => format!("{id} ({n})"),
            None => id.to_string(),
        },
        Pick::Name(n) => q(n),
    }
}

fn needs_text(n: &Needs, pick_text: &dyn Fn(&Pick) -> String) -> String {
    let list = |l: &[Pick]| l.iter().map(pick_text).collect::<Vec<_>>().join(", ");
    let mut s = match &n.way {
        Way::Nothing => "nothing".to_string(),
        Way::Talk(Who::Piece(p)) => format!("talk to {}", pick_text(p)),
        Way::Talk(Who::Town(t)) => format!("talk to {} (of the town)", q(t)),
        Way::Pickup(l) => format!("pick up {}", list(l)),
        Way::Defeat(l) => format!("defeat {}", list(l)),
        Way::Cleared(p, Some(w)) => format!("clear wave {w} of spawner {}", pick_text(p)),
        Way::Cleared(p, None) => format!("clear a wave of spawner {}", pick_text(p)),
        Way::Reach(Spot::At(a)) => format!("reach {}", xyz(*a)),
        Way::Reach(Spot::Piece(p)) => format!("reach {}", pick_text(p)),
        Way::On(w) => format!("on {w}"),
        Way::When => "as soon as its tests hold".to_string(),
    };
    if let Some(v) = &n.count {
        let _ = write!(s, ", counted in value {v}");
        if let Some(k) = n.need {
            let _ = write!(s, " ({k} of them)");
        }
    }
    if !n.bring.is_empty() {
        let items: Vec<String> = n.bring.iter().map(|(i, k)| format!("{k} of item {i}")).collect();
        let _ = write!(s, ", bringing {}", items.join(", "));
    }
    if !n.tests.is_empty() {
        let _ = write!(s, ", if {}", n.tests.join(" and "));
    }
    match n.once {
        Once::Always => {}
        Once::Visit => s.push_str(", once a visit"),
        Once::Ever => s.push_str(", once ever"),
    }
    if n.anytime {
        s.push_str(", whatever step the quest is on");
    }
    s
}

fn said_text(s: &mut String, said: &Said, pad: &str, what: &str) {
    fn line_text(l: &Line, speaker: &Option<String>) -> String {
        let who = match &l.voice {
            Voice::Default => speaker.clone().unwrap_or_default(),
            Voice::Hero => "the hero".to_string(),
            Voice::Nobody => String::new(),
            Voice::Named(n) => n.clone(),
        };
        let mut t = if who.is_empty() { q(&l.text) } else { format!("{who}: {}", q(&l.text)) };
        if !l.actions.is_empty() {
            let _ = write!(t, " (then {})", l.actions.join("; "));
        }
        t
    }
    fn choices(s: &mut String, ask: &[Choice], speaker: &Option<String>, pad: &str, what: &str) {
        for c in ask {
            let _ = writeln!(s, "{pad}choice {}{}", q(&c.label), if c.accept { format!(" ({what})") } else { String::new() });
            for l in &c.say {
                let _ = writeln!(s, "{pad}  {}", line_text(l, speaker));
            }
            choices(s, &c.ask, speaker, &format!("{pad}  "), what);
        }
    }
    for l in &said.say {
        let _ = writeln!(s, "{pad}{}", line_text(l, &said.speaker));
    }
    choices(s, &said.ask, &said.speaker, pad, what);
    if !said.actions.is_empty() {
        let _ = writeln!(s, "{pad}do: {}", said.actions.join("; "));
    }
    if !said.after.is_empty() {
        let _ = writeln!(s, "{pad}after: {}", said.after.join("; "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A quest written by hand as the guide's recipes write them (synthetic numbers): a giver with a choice, three
    /// pickups counted, a talk that takes them and starts a fight, the fight's last wave, and a cutscene that tests the
    /// quest (kept as it is).
    const LEVEL: &str = "neo-rs level 1
name \"Village\"
start at 0 0 0
add 1 character 910 3 at 4 0 4
add 2 item 40 at 10 0 0
add 3 item 41 at 12 0 0
add 4 item 42 at 14 0 0
spawner 5 character 700 1 count 2 waves 2 off at 0 0 40 size 10 4 10
point 6 at 0 0 40
quest 7 \"Lost tools\" about \"Bob lost his tools.\" reward money 100 at 4 2 4
step 7 1 \"Find the tools ({tools}/3)\" marker 2
step 7 2 \"Take them to Bob\" marker 1
step 7 3 \"Clear the road\" marker 6 reward item 50
talk 8 1 if quest \"Lost tools\" new
node 8 1 \"Bob\" \"I lost my tools.\" then 2
node 8 2 \"Bob\" \"Will you find them?\" ask \"Yes\" 3 \"No\" 4
node 8 3 \"Bob\" \"Thanks!\" do step \"Lost tools\" 1
node 8 4 hero \"Not now.\"
talk 9 1 if step \"Lost tools\" = 2
node 9 1 \"Bob\" \"My tools!\" do take 40 1; take 41 1; step \"Lost tools\" next; spawn 5
event 10 pickup 2 do add tools 1
event 11 pickup 3 do add tools 1
event 12 pickup 4 do add tools 1
event 13 when if value tools >= 3 and step \"Lost tools\" = 1 do step \"Lost tools\" next
event 14 cleared 5 2 do step \"Lost tools\" next; text \"The road is clear.\"
event 15 enter once if quest \"Lost tools\" done do camera 16; wait 2; camera off
camera 16 at 0 10 -10
event 17 bought do say \"Bob\" \"Thanks!\"
";

    fn none(_: &str, _: &Edits) -> Vec<Problem> {
        Vec::new()
    }

    fn edits(text: &str) -> Edits {
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}\n{text}");
        e
    }

    #[test]
    fn the_level_checks_clean() {
        let (_, problems) = le::check(LEVEL, 91000, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
    }

    #[test]
    fn a_hand_written_quest_reads_back_and_writes_back_the_same() {
        let e = edits(LEVEL);
        let r = read(&e, "Lost tools").unwrap();
        let o = &r.outline;
        assert_eq!((o.about.as_str(), o.reward.clone(), o.at), ("Bob lost his tools.", vec!["money 100".to_string()], Some([4.0, 2.0, 4.0])));
        // The giver: Bob's talk, its two lines, a choice that starts it and one that doesn't.
        let g = o.giver.as_ref().unwrap();
        assert_eq!(g.needs.way, Way::Talk(Who::Piece(Pick::Id(1))));
        assert_eq!(g.said.speaker.as_deref(), Some("Bob"));
        assert_eq!(g.said.say, vec![Line::new(Voice::Default, "I lost my tools."), Line::new(Voice::Default, "Will you find them?")]);
        assert_eq!(g.said.ask.len(), 2);
        assert!(g.said.ask[0].accept && g.said.ask[0].say == vec![Line::new(Voice::Default, "Thanks!")]);
        assert!(!g.said.ask[1].accept && g.said.ask[1].say == vec![Line::new(Voice::Hero, "Not now.")]);
        // Step 1: three pickups counted; step 2: a talk whose takes aren't tested (so they are its do), its fight after;
        // step 3: the last wave, with no test of the step.
        let s = &o.steps;
        assert_eq!(s.len(), 3);
        assert_eq!((s[0].needs.way.clone(), s[0].needs.count.as_deref(), s[0].needs.need), (Way::Pickup(vec![Pick::Id(2), Pick::Id(3), Pick::Id(4)]), Some("tools"), None));
        assert_eq!(s[0].marker, Some(Pick::Id(2)));
        assert_eq!(s[1].needs.way, Way::Talk(Who::Piece(Pick::Id(1))));
        assert_eq!((s[1].said.actions.clone(), s[1].said.after.clone()), (vec!["take 40 1".to_string(), "take 41 1".to_string()], vec!["spawn 5".to_string()]));
        assert!(s[1].needs.bring.is_empty());
        assert_eq!((s[2].needs.way.clone(), s[2].needs.anytime), (Way::Cleared(Pick::Id(5), Some(2)), true));
        assert_eq!((s[2].said.after.clone(), s[2].reward.clone()), (vec!["text \"The road is clear.\"".to_string()], vec!["item 50".to_string()]));
        // The cutscene tests the quest but isn't a part of it: kept as it is. The shop's thanks isn't the quest's.
        assert_eq!(r.kept, vec![15]);
        assert_eq!(o.kept, vec!["event 15 enter once if quest \"Lost tools\" done do camera 16; wait 2; camera off".to_string()]);
        assert_eq!(r.owned, [7, 8, 9, 10, 11, 12, 13, 14, 15].into());
        assert_eq!(r.roles[&Role::Main(1)], 13);
        assert_eq!(r.roles[&Role::Feed(1, 2)], 12);
        assert_eq!(r.refs, [1, 2, 3, 4, 5, 6].into());
        // Written back over itself, the file doesn't change.
        let c = compile(LEVEL, 91000, true, o, &none).unwrap();
        assert!(!c.changed && c.text == LEVEL && c.replaced, "{}", c.text);
        assert_eq!((c.quest, c.giver, c.kept.clone(), c.removed.clone()), (7, Some(8), vec![15], Vec::<u32>::new()));
        assert_eq!(c.steps[0], StepIds { n: 1, main: Some(13), feeders: vec![10, 11, 12] });
    }

    fn sample() -> Outline {
        // Lucy's lost negg: a made point to reach, Lucy by her name, a step that brings, one with a count.
        Outline {
            name: "Lucy's neggs".into(),
            side: true,
            about: "Lucy needs neggs.".into(),
            reward: vec!["money 50".into()],
            at: None,
            make: vec![Make { name: "The well".into(), op: ops::Op::AddLine { text: "point _ at 20 0 20".into(), id: None }, world: None }],
            giver: Some(Giver {
                world: None,
                needs: Needs { way: Way::Talk(Who::Piece(Pick::Name("Lucy".into()))), ..Needs::default() },
                said: Said {
                    say: vec![Line::new(Voice::Default, "Will you help?")],
                    ask: vec![Choice { label: "Yes".into(), say: vec![Line::new(Voice::Default, "Thank you!")], accept: true, ..Choice::default() }, Choice { label: "No".into(), ..Choice::default() }],
                    ..Said::default()
                },
            }),
            steps: vec![
                Step { text: "Go to the well".into(), marker: Some(Pick::Name("The well".into())), needs: Needs { way: Way::Reach(Spot::Piece(Pick::Name("The well".into()))), ..Needs::default() }, said: Said { say: vec![Line::new(Voice::Nobody, "The well is dry.")], ..Said::default() }, ..Step::default() },
                Step { text: "Find 2 neggs ({neggs}/2)".into(), needs: Needs { way: Way::Pickup(vec![Pick::Id(2), Pick::Id(3)]), count: Some("neggs".into()), ..Needs::default() }, ..Step::default() },
                Step {
                    text: "Bring them to Lucy".into(),
                    marker: Some(Pick::Id(1)),
                    reward: vec!["item 60 2".into()],
                    needs: Needs { way: Way::Talk(Who::Piece(Pick::Id(1))), bring: vec![(153, 2)], ..Needs::default() },
                    said: Said { say: vec![Line::new(Voice::Default, "My neggs!"), Line::new(Voice::Hero, "Here you are.")], after: vec!["heal".into()], ..Said::default() },
                    ..Step::default()
                },
            ],
            kept: Vec::new(),
            home: None,
            kept_in: Vec::new(),
        }
    }

    const EMPTY: &str = "neo-rs level 1
name \"Field\"
start at 0 0 0
add 1 character 914 0 at 4 0 8
name 1 \"Lucy\"
add 2 item 153 at -10 0 20
add 3 item 153 at 0 0 35
";

    #[test]
    fn a_choice_runs_what_it_does() {
        // The user's report, 2026-12-12: a choice couldn't run actions. With lines after it, they run with the first;
        // with none, a node with no box carries them.
        let mut o = sample();
        o.giver.as_mut().unwrap().said.ask = vec![
            Choice { label: "Yes".into(), say: vec![Line::new(Voice::Default, "Thank you!")], accept: true, actions: vec!["heal".into()], ..Choice::default() },
            Choice { label: "No".into(), actions: vec!["flag 300 on".into()], ..Choice::default() },
        ];
        let c = compile(EMPTY, 91000, true, &o, &none).unwrap();
        let t = &c.text;
        assert!(t.contains("node 6 2 \"Lucy\" \"Thank you!\" do heal; step \"Lucy's neggs\" 1"), "{t}");
        assert!(t.contains("ask \"Yes\" 2 \"No\" 3") && t.contains("node 6 3 none \"\" do flag 300 on"), "{t}");
    }

    #[test]
    fn an_outline_compiles_into_the_lines_a_person_writes() {
        let c = compile(EMPTY, 91000, true, &sample(), &none).unwrap();
        assert!(c.changed && !c.replaced);
        // The point made and named, then the quest, the giver, the steps, each with the next free id.
        assert_eq!(c.made, vec![("The well".to_string(), 4)]);
        assert_eq!((c.quest, c.giver), (5, Some(6)));
        assert_eq!(c.steps.iter().map(|s| (s.n, s.main, s.feeders.clone())).collect::<Vec<_>>(), vec![(1, Some(7), vec![]), (2, Some(10), vec![8, 9]), (3, Some(11), vec![])]);
        let t = &c.text;
        assert!(t.starts_with(EMPTY), "{t}");
        for want in [
            "point 4 at 20 0 20\nname 4 \"The well\"",
            "quest 5 \"Lucy's neggs\" side about \"Lucy needs neggs.\" reward money 50 at 4 2 8\nstep 5 1 \"Go to the well\" marker 4\nstep 5 2 \"Find 2 neggs ({neggs}/2)\"\nstep 5 3 \"Bring them to Lucy\" marker 1 reward item 60 2",
            "talk 6 1 at 4 2.5 8 if quest \"Lucy's neggs\" new\nnode 6 1 \"Lucy\" \"Will you help?\" ask \"Yes\" 2 \"No\" 0\nnode 6 2 \"Lucy\" \"Thank you!\" do step \"Lucy's neggs\" 1",
            "event 7 box at 20 0 20 size 6 4 6 if step \"Lucy's neggs\" = 1 do text \"The well is dry.\"; step \"Lucy's neggs\" next",
            "event 8 pickup 2 at -10 0 20 do add neggs 1\nevent 9 pickup 3 at 0 0 35 do add neggs 1",
            "event 10 when at -10 0 20 if value neggs >= 2 and step \"Lucy's neggs\" = 2 do step \"Lucy's neggs\" next",
            "talk 11 1 at 4 2.5 8 if item 153 >= 2 and step \"Lucy's neggs\" = 3\nnode 11 1 \"Lucy\" \"My neggs!\" then 2\nnode 11 2 hero \"Here you are.\" do take 153 2; step \"Lucy's neggs\" next; heal",
        ] {
            assert!(t.contains(want), "no\n{want}\nin\n{t}");
        }
        assert!(c.problems.iter().all(|p| !p.error), "{:?}", c.problems);
        // Read back, it is the outline again (by ids now), and written again over itself nothing changes.
        let r = read(&edits(t), "Lucy's neggs").unwrap();
        assert!(r.kept.is_empty(), "{:?}", r.outline.kept);
        let o = &r.outline;
        assert_eq!(o.giver.as_ref().unwrap().said.speaker.as_deref(), Some("Lucy"));
        assert_eq!(o.steps[0].needs.way, Way::Reach(Spot::At([20.0, 0.0, 20.0])));
        assert_eq!(o.steps[2].needs.bring, vec![(153, 2)]);
        assert_eq!(o.steps[2].said.say[1], Line::new(Voice::Hero, "Here you are."));
        let again = compile(t, 91000, true, o, &none).unwrap();
        assert!(!again.changed, "{}", again.text);
        // The outline with its make again: the well is found by its name, not made twice.
        let again = compile(t, 91000, true, &sample(), &none).unwrap();
        assert_eq!(again.reused, vec![("The well".to_string(), 4)]);
        assert!(!again.changed, "{}", again.text);
    }

    #[test]
    fn writing_over_a_quest_changes_its_own_lines_alone() {
        let e = edits(LEVEL);
        let mut o = read(&e, "Lost tools").unwrap().outline;
        // Step 2 now asks for the tools (tested and taken) and says more; the cutscene's kept line is dropped.
        o.steps[1].needs.bring = vec![(40, 1), (41, 1)];
        o.steps[1].said.actions.clear();
        o.steps[1].said.say.push(Line::new(Voice::Hero, "Here."));
        o.kept.clear();
        let c = compile(LEVEL, 91000, true, &o, &none).unwrap();
        assert_eq!(c.removed, vec![15]);
        let want = LEVEL
            .replace("talk 9 1 if step \"Lost tools\" = 2\nnode 9 1 \"Bob\" \"My tools!\" do take 40 1; take 41 1; step \"Lost tools\" next; spawn 5\n", "talk 9 1 if item 40 >= 1 and item 41 >= 1 and step \"Lost tools\" = 2\nnode 9 1 \"Bob\" \"My tools!\" then 2\nnode 9 2 hero \"Here.\" do take 40 1; take 41 1; step \"Lost tools\" next; spawn 5\n")
            .replace("event 15 enter once if quest \"Lost tools\" done do camera 16; wait 2; camera off\n", "");
        assert_eq!(c.text, want);
        // A step taken out goes with its pieces; the others keep theirs.
        let mut o2 = read(&e, "Lost tools").unwrap().outline;
        o2.steps.remove(0);
        o2.steps[0].n = Some(2);
        let c = compile(LEVEL, 91000, true, &o2, &none).unwrap();
        assert_eq!(c.removed, vec![10, 11, 12, 13]);
        assert!(c.text.contains("talk 8 1 if quest \"Lost tools\" new") && c.text.contains("node 8 3 \"Bob\" \"Thanks!\" do step \"Lost tools\" 2"), "{}", c.text);
    }

    #[test]
    fn mistakes_are_refused_with_a_fix() {
        let refused = |o: &Outline| compile(EMPTY, 91000, true, o, &none).unwrap_err();
        let mut o = sample();
        o.steps[1].needs.way = Way::Pickup(vec![Pick::Name("Negg".into())]);
        let r = refused(&o);
        assert!(r[0].part == "step 2" && r[0].error.contains("no piece is named \"Negg\"") && !r[0].fix.is_empty(), "{r:?}");
        let mut o = sample();
        o.steps[1].needs.count = None;
        let r = refused(&o);
        assert!(r[0].error.contains("no count") && r[0].fix.contains("count"), "{r:?}");
        let mut o = sample();
        o.steps[2].said.after = vec!["fly away".into()];
        let r = refused(&o);
        assert!(r[0].part == "step 3" && r[0].error.contains("after \"fly away\""), "{r:?}");
        let mut o = sample();
        o.giver.as_mut().unwrap().said.ask[0].accept = false;
        assert!(refused(&o)[0].error.contains("none of the choices accepts"));
        let mut o = sample();
        o.steps[0].marker = Some(Pick::Id(99));
        assert!(refused(&o)[0].error.contains("no piece 99"));
        let mut o = sample();
        o.steps.clear();
        assert!(refused(&o)[0].error.contains("no steps"));
        // The checker's errors too: a talk with a point, mapped to its part.
        let mut o = sample();
        o.steps[2].needs.way = Way::Talk(Who::Piece(Pick::Name("The well".into())));
        let r = refused(&o);
        assert!(r.iter().any(|x| x.part == "step 3" && x.fix.contains("talk 11")), "{r:?}");
        // A kept line that doesn't read.
        let mut o = sample();
        o.kept = vec!["event 40 frob".into()];
        assert_eq!(refused(&o)[0].part, "kept[0]");
    }

    #[test]
    fn text_for_people() {
        let r = read(&edits(LEVEL), "Lost tools").unwrap();
        let t = r.outline.text(&[(1, "Bob".to_string())].into());
        assert!(t.contains("given by: talk to 1 (Bob)"), "{t}");
        assert!(t.contains("choice \"Yes\" (starts it)") && t.contains("pick up 2, 3, 4, counted in value tools") && t.contains("kept as they are:\n    event 15"), "{t}");
        let missing = read(&edits(LEVEL), "Nope").unwrap_err();
        assert!(missing.1.contains("\"Lost tools\""), "{missing:?}");
    }
}
