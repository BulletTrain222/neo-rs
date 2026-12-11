//! The player bot's goals and its plan for a quest's step (docs/EDITOR-ROADMAP.md part 75; this build's own test
//! tool for the user's worlds, not the game's). The autopilot (neopets-app play/autopilot.rs) is given goals: finish
//! a quest, reach a place, win a fight, open every chest, pick up every item, talk to everyone. For a quest it works
//! toward the quest's step: it reads the level's events and conversations for the ones that move the quest on from
//! that step (a `step` action, a `done`, a `quest` that starts it), and what each needs first (a value's adders, an
//! item's givers, a flag's setters, another quest's steps), and goes for the nearest of them. Reading the events is
//! the bot's planning, not something a player sees. Here are the engine-independent parts: the goals' words, and
//! the plan for a quest's step against a view of the game (`View`), so it can be tested with synthetic levels.
//!
//! A quest solver (part 73) may hand the bot its way through instead: `given` needs, in order, which the bot then
//! works through one by one (`Plan::given`).

use crate::level_edit::{Action, Edits, Event, NodeNext, Once, Piece, QuestIs, Reward, Talk, TalkWho, Test, Thing, Trigger, UserQuest};

/// A place to reach: a piece of the level (its place, or where an added character stands now), or a point.
#[derive(Clone, Debug, PartialEq)]
pub enum Spot {
    Piece(u32),
    At([f32; 3]),
}

/// A quest, by its name or its `quest` piece's id.
#[derive(Clone, Debug, PartialEq)]
pub enum QuestRef {
    Name(String),
    Id(u32),
}

/// One of the bot's goals.
#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    /// The quest done.
    Quest(QuestRef),
    /// The hero within `REACHED` of the place.
    Reach(Spot),
    /// Spawner ID's waves all cleared, or added character ID defeated (which of them the world's file says).
    Fight(u32),
    /// Every chest of the level opened.
    Chests,
    /// Every added item that isn't for sale picked up.
    Items,
    /// Every added character that isn't an enemy talked to (or found to have nothing to say).
    Talks,
}

/// How near the hero must come to a place for a `reach` goal: across, and up or down.
pub const REACHED: (f32, f32) = (2.5, 4.0);

/// The words a goal is written with on the command line and in a script.
pub const GOAL_WORDS: &str = "quest NAME|ID, reach ID|X Y Z, fight ID, chests, items, talks";

/// A line's words, a quoted one (`"The broken sword"`) as one word without its quotes.
pub fn split_words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let (mut quoted, mut any) = (false, false);
    for ch in line.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut word));
                }
                any = false;
            }
            c => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(word);
    }
    out
}

/// The goals in a list of words (`GOAL_WORDS`), or what is wrong with them.
pub fn parse_goals(words: &[String]) -> Result<Vec<Goal>, String> {
    let mut goals = Vec::new();
    let mut k = 0;
    let num = |w: Option<&String>| w.and_then(|w| w.parse::<f32>().ok().filter(|v| v.is_finite()));
    while k < words.len() {
        let w = words[k].to_ascii_lowercase();
        k += 1;
        match w.as_str() {
            "quest" => {
                let Some(q) = words.get(k) else { return Err("`quest` wants the quest's name (in quotes when it has spaces) or its piece's id".into()) };
                k += 1;
                goals.push(Goal::Quest(match q.parse::<u32>() {
                    Ok(id) => QuestRef::Id(id),
                    Err(_) => QuestRef::Name(q.clone()),
                }));
            }
            "reach" => {
                if let (Some(x), Some(y), Some(z)) = (num(words.get(k)), num(words.get(k + 1)), num(words.get(k + 2))) {
                    goals.push(Goal::Reach(Spot::At([x, y, z])));
                    k += 3;
                } else if let Some(id) = words.get(k).and_then(|w| w.parse::<u32>().ok()) {
                    goals.push(Goal::Reach(Spot::Piece(id)));
                    k += 1;
                } else {
                    return Err("`reach` wants a piece's id (a point, a character...) or X Y Z".into());
                }
            }
            "fight" | "defeat" | "win" => match words.get(k).and_then(|w| w.parse::<u32>().ok()) {
                Some(id) => {
                    goals.push(Goal::Fight(id));
                    k += 1;
                }
                None => return Err(format!("`{w}` wants a spawner's or an added character's id")),
            },
            "chests" | "chest" => goals.push(Goal::Chests),
            "items" | "item" | "pickups" => goals.push(Goal::Items),
            "talks" | "talk" | "everyone" => goals.push(Goal::Talks),
            _ => return Err(format!("`{}` isn't a goal: the goals are {GOAL_WORDS}", words[k - 1])),
        }
    }
    if goals.is_empty() {
        return Err(format!("no goal given: the goals are {GOAL_WORDS}"));
    }
    Ok(goals)
}

/// A goal as its words.
pub fn goal_words(g: &Goal) -> String {
    let n = |v: f32| format!("{}", (v * 100.0).round() / 100.0);
    match g {
        Goal::Quest(QuestRef::Name(s)) => format!("quest \"{s}\""),
        Goal::Quest(QuestRef::Id(id)) => format!("quest {id}"),
        Goal::Reach(Spot::Piece(id)) => format!("reach {id}"),
        Goal::Reach(Spot::At(p)) => format!("reach {} {} {}", n(p[0]), n(p[1]), n(p[2])),
        Goal::Fight(id) => format!("fight {id}"),
        Goal::Chests => "chests".into(),
        Goal::Items => "items".into(),
        Goal::Talks => "talks".into(),
    }
}

/// The quest a goal names in a level: its piece's id and quest, by id or by name (any case); None when the level has
/// no `quest` piece for it (a quest of the `quest` action alone is still known by its name).
pub fn find_quest<'a>(edits: &'a Edits, q: &QuestRef) -> Option<(u32, &'a UserQuest)> {
    let quests = || edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Quest(u) = p { Some((id, u)) } else { None });
    match q {
        QuestRef::Id(id) => quests().find(|(k, _)| k == id),
        QuestRef::Name(n) => quests().find(|(_, u)| u.name == *n).or_else(|| quests().find(|(_, u)| u.name.eq_ignore_ascii_case(n))),
    }
}

/// What is wrong with goals for a level: a quest, a piece or a fight it doesn't have.
pub fn goal_problems(edits: &Edits, goals: &[Goal]) -> Vec<String> {
    let named = |n: &str| {
        edits.pieces.values().any(|p| match p {
            Piece::Event(e) => e.actions.iter().any(|a| matches!(a, Action::Quest { name, .. } | Action::Step { name, .. } | Action::Done(name) if name == n)),
            Piece::Talk(t) => t.nodes.values().any(|node| node.actions.iter().any(|a| matches!(a, Action::Quest { name, .. } | Action::Step { name, .. } | Action::Done(name) if name == n))),
            _ => false,
        })
    };
    let mut out = Vec::new();
    for g in goals {
        match g {
            Goal::Quest(q @ QuestRef::Id(id)) if find_quest(edits, q).is_none() => out.push(format!("the world has no quest piece {id}")),
            Goal::Quest(q @ QuestRef::Name(n)) if find_quest(edits, q).is_none() && !named(n) => out.push(format!("nothing in the world is quest \"{n}\"")),
            Goal::Reach(Spot::Piece(id)) if !edits.pieces.contains_key(id) => out.push(format!("the world has no piece {id} to reach")),
            Goal::Fight(id) => match edits.pieces.get(id) {
                Some(Piece::Spawner(_)) | Some(Piece::Added(crate::level_edit::Added { thing: Thing::Character { .. }, .. })) => {}
                Some(_) => out.push(format!("piece {id} isn't a spawner or an added character to fight")),
                None => out.push(format!("the world has no piece {id} to fight")),
            },
            _ => {}
        }
    }
    out
}

/// The name a quest goal goes by in the game (its piece's name, or the words given).
pub fn quest_name(edits: &Edits, q: &QuestRef) -> Option<String> {
    match (find_quest(edits, q), q) {
        (Some((_, u)), _) => Some(u.name.clone()),
        (None, QuestRef::Name(n)) => Some(n.clone()),
        (None, QuestRef::Id(_)) => None,
    }
}

/// Something the bot can do in the level: the level's own things, by id.
#[derive(Clone, Debug, PartialEq)]
pub enum Need {
    /// Talk to an added character, or to one of the land's own townsfolk by name.
    Talk(u32),
    TalkTown(String),
    /// Pick up an added item.
    Pickup(u32),
    /// Walk into event ID's area.
    Area(u32),
    /// Press Square in event ID's area.
    Press(u32),
    /// Swing at event ID's area.
    Hit(u32),
    /// Defeat an added character.
    Defeat(u32),
    /// Clear a spawner's waves (going into its area, which starts one that isn't `off`).
    Clear(u32),
    /// Open a chest (with its key, or without it for a `locked` event).
    Chest(u32),
    /// Break a breakable.
    Break(u32),
    /// Go to a piece's place (a step's marker, a `near` test's piece).
    Reach(u32),
}

impl Need {
    /// A few words for the report.
    pub fn words(&self, edits: &Edits) -> String {
        let named = |id: u32| edits.names.get(&id).map_or(String::new(), |n| format!(" \"{n}\""));
        match self {
            Need::Talk(id) => format!("talk to character {id}{}", named(*id)),
            Need::TalkTown(n) => format!("talk to \"{n}\""),
            Need::Pickup(id) => format!("pick up item {id}{}", named(*id)),
            Need::Area(id) => format!("walk into event {id}'s area"),
            Need::Press(id) => format!("press Square in event {id}'s area"),
            Need::Hit(id) => format!("hit event {id}'s area"),
            Need::Defeat(id) => format!("defeat character {id}{}", named(*id)),
            Need::Clear(id) => format!("clear spawner {id}'s waves"),
            Need::Chest(id) => format!("open chest {id}"),
            Need::Break(id) => format!("break breakable {id}"),
            Need::Reach(id) => format!("go to piece {id}{}", named(*id)),
        }
    }

    /// Its key, as a playtest's run is handed a way through (`way talk 6`, `way town NAME`, `way pickup 10`, ...).
    pub fn key(&self) -> String {
        match self {
            Need::Talk(id) => format!("talk {id}"),
            Need::TalkTown(n) => format!("town {n}"),
            Need::Pickup(id) => format!("pickup {id}"),
            Need::Area(id) => format!("area {id}"),
            Need::Press(id) => format!("press {id}"),
            Need::Hit(id) => format!("hit {id}"),
            Need::Defeat(id) => format!("defeat {id}"),
            Need::Clear(id) => format!("clear {id}"),
            Need::Chest(id) => format!("chest {id}"),
            Need::Break(id) => format!("break {id}"),
            Need::Reach(id) => format!("reach {id}"),
        }
    }

    /// A need from its key (`key`).
    pub fn from_key(key: &str) -> Option<Need> {
        let (word, rest) = key.trim().split_once(' ')?;
        if word == "town" {
            return Some(Need::TalkTown(rest.trim().to_string())).filter(|n| !matches!(n, Need::TalkTown(t) if t.is_empty()));
        }
        let id = rest.trim().parse::<u32>().ok()?;
        Some(match word {
            "talk" => Need::Talk(id),
            "pickup" => Need::Pickup(id),
            "area" => Need::Area(id),
            "press" => Need::Press(id),
            "hit" => Need::Hit(id),
            "defeat" => Need::Defeat(id),
            "clear" => Need::Clear(id),
            "chest" => Need::Chest(id),
            "break" => Need::Break(id),
            "reach" => Need::Reach(id),
            _ => return None,
        })
    }
}

/// Part 73's way through (`level_solve`'s steps) as the needs `Plan::given` follows, for the steps in world `world`
/// the bot can do: talk to a character or the townsfolk a conversation names, pick up, defeat, clear a spawner's
/// waves (its waves' steps one need), open a chest, break a breakable, walk into, press in or hit an event's area. The
/// steps it can't do itself (buy, dig, a door, a game, use an item, what happens by itself) are the second list, in
/// words.
pub fn way_needs(edits: &Edits, world: u32, way: &[crate::level_solve::WayStep]) -> (Vec<Need>, Vec<String>) {
    let (mut needs, mut left): (Vec<Need>, Vec<String>) = (Vec::new(), Vec::new());
    for s in way {
        match s.id.filter(|_| s.world == world).and_then(|id| way_need(edits, id, &s.text)) {
            Some(n) if needs.last() == Some(&n) => {}
            Some(n) => needs.push(n),
            None => left.push(s.text.clone()),
        }
    }
    (needs, left)
}

/// One of the solver's steps (its piece and its words, as `level_solve` writes them) as a need, if the bot can do it.
fn way_need(edits: &Edits, id: u32, text: &str) -> Option<Need> {
    let t = text.trim_start();
    match edits.pieces.get(&id)? {
        Piece::Added(x) => match x.thing {
            Thing::Character { .. } if t.starts_with("talk to ") => Some(Need::Talk(id)),
            Thing::Character { .. } if t.starts_with("defeat ") => Some(Need::Defeat(id)),
            Thing::Item { .. } if t.starts_with("pick up ") => Some(Need::Pickup(id)),
            _ => None,
        },
        Piece::Talk(talk) if t.starts_with("talk to ") => match &talk.who {
            TalkWho::Added(c) => Some(Need::Talk(*c)),
            TalkWho::Town(n) => Some(Need::TalkTown(n.clone())),
        },
        Piece::Chest(_) if t.starts_with("open chest ") => Some(Need::Chest(id)),
        Piece::Breakable(_) if t.starts_with("break ") => Some(Need::Break(id)),
        Piece::Spawner(_) if t.starts_with("defeat ") => Some(Need::Clear(id)),
        Piece::Event(e) => match &e.trigger {
            Trigger::Area if t.starts_with("walk into ") => Some(Need::Area(id)),
            Trigger::Press(_) if t.starts_with("press ") => Some(Need::Press(id)),
            Trigger::Hit if t.starts_with("hit ") => Some(Need::Hit(id)),
            _ => None,
        },
        _ => None,
    }
}

/// What the plan sees of the game: the play's own tests and state (neopets-app), or a test's.
pub trait View {
    /// Whether one of an event's tests holds now.
    fn holds(&self, t: &Test) -> bool;
    /// Whether event `id` can still run, its tests aside: not spent this visit (`once`), a `once ever` one not run in
    /// this game.
    fn fresh(&self, id: u32, e: &Event) -> bool;
    /// Whether conversation `id` can still start, its tests aside.
    fn talk_fresh(&self, id: u32, t: &Talk) -> bool;
    /// Whether added thing `id` is in the world now: an item not picked up, a character standing.
    fn present(&self, id: u32) -> bool;
    fn chest_open(&self, id: u32) -> bool;
    /// Spawner `id`: whether it has started, and whether its waves are all cleared.
    fn started(&self, id: u32) -> bool;
    fn cleared(&self, id: u32) -> bool;
    /// Whether breakable `id` is broken.
    fn broken(&self, id: u32) -> bool;
    /// The step quest `name` is on as a `step` test reads it (0 not started; past its last once done), and where it
    /// stands.
    fn step(&self, name: &str) -> u32;
    fn quest_is(&self, name: &str) -> QuestIs;
}

/// A need with the reason it is there.
#[derive(Clone, Debug, PartialEq)]
pub struct Wanted {
    pub need: Need,
    pub why: String,
}

/// The plan for a quest at its step: what to go for (the bot takes the nearest it can reach), and a note (why there
/// is nothing, or what it waits for).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub step: u32,
    pub wants: Vec<Wanted>,
    pub note: String,
}

/// How deep the plan looks for what a test needs (a value's adders' own tests, and so on).
const DEPTH: u32 = 3;

/// Where an action that moves quests on stands: an event's or a conversation's node, with the tests that gate it
/// (the event's or the conversation's own, and the `if` blocks round it).
struct Source<'a> {
    trigger: Option<&'a Trigger>,
    talk: Option<&'a TalkWho>,
    id: u32,
    tests: Vec<&'a Test>,
}

impl Plan {
    /// A solver's way through (part 73): the needs in order, the first one not done yet the one to do (`done` says
    /// which are done).
    pub fn given(steps: &[Need], done: impl Fn(&Need) -> bool) -> Plan {
        match steps.iter().find(|n| !done(n)) {
            Some(n) => Plan { step: 0, wants: vec![Wanted { need: n.clone(), why: "the next step of the way through given".into() }], note: String::new() },
            None => Plan { note: "every step of the way through given is done".into(), ..Default::default() },
        }
    }
}

/// Every place an action stands in the level (events and conversation nodes), with what gates it.
fn sources(edits: &Edits) -> Vec<(Source<'_>, &Action)> {
    let mut out = Vec::new();
    for (&id, p) in &edits.pieces {
        match p {
            Piece::Event(e) => scan(Some(&e.trigger), None, id, &e.tests, &e.actions, &mut out),
            Piece::Talk(t) => {
                for node in t.nodes.values() {
                    scan(None, Some(&t.who), id, &t.tests, &node.actions, &mut out);
                }
            }
            _ => {}
        }
    }
    out
}

/// The actions of one event or node, each with the tests that gate it: the source's own and those of the `if` blocks
/// open round it (an `else` branch's aren't known, so none).
fn scan<'a>(trigger: Option<&'a Trigger>, talk: Option<&'a TalkWho>, id: u32, base: &'a [Test], actions: &'a [Action], out: &mut Vec<(Source<'a>, &'a Action)>) {
    let mut open: Vec<Option<&'a Vec<Test>>> = Vec::new();
    for a in actions {
        match a {
            Action::If(t) => open.push(Some(t)),
            Action::Else => {
                if let Some(top) = open.last_mut() {
                    *top = None;
                }
            }
            Action::Repeat(_) | Action::Meanwhile | Action::Choose => open.push(None),
            // Part 88: a choose's parts are each taken as gated by nothing more.
            Action::Or => {}
            Action::End => {
                open.pop();
            }
            _ => {
                let tests: Vec<&Test> = base.iter().chain(open.iter().flatten().flat_map(|t| t.iter())).collect();
                out.push((Source { trigger, talk, id, tests }, a));
            }
        }
    }
}

/// Whether an action moves quest `name` on from step `step` (where it stands `is`): a `step` to a later step or on
/// to the next, a `done`, or a `quest` action starting it.
fn moves_on(a: &Action, name: &str, step: u32, is: QuestIs) -> bool {
    match a {
        Action::Step { name: n, to } => n == name && to.is_none_or(|t| t > step),
        Action::Done(n) => n == name && is == QuestIs::Active,
        Action::Quest { name: n, .. } => n == name && is == QuestIs::New,
        _ => false,
    }
}

/// The plan for quest `name` (as the game knows it) at the step it is on now: the needs fewest steps away (what sets
/// off an event or conversation that moves the quest on now, before what its tests need first, and so on).
pub fn quest_plan(edits: &Edits, name: &str, view: &dyn View) -> Plan {
    let step = view.step(name);
    let is = view.quest_is(name);
    if is == QuestIs::Done {
        return Plan { step, note: format!("quest \"{name}\" is done"), ..Default::default() };
    }
    let mut plan = Plan { step, ..Default::default() };
    let mut notes = Vec::new();
    let all = sources(edits);
    let movers: Vec<&(Source, &Action)> = all.iter().filter(|(_, a)| moves_on(a, name, step, is)).collect();
    let mut found = Vec::new();
    for (src, _) in &movers {
        let why = format!("{} moves quest \"{name}\" on from step {step}", source_words(src));
        wants_of(edits, &all, src, &why, view, 0, &mut found, &mut notes);
    }
    plan.wants = nearest(found);
    let quest = edits.pieces.values().find_map(|p| if let Piece::Quest(u) = p { (u.name == name).then_some(u) } else { None });
    let step_words = quest.and_then(|q| q.steps.get(&step)).map_or(String::new(), |s| format!(" ({})", s.text));
    if plan.wants.is_empty() {
        // Nothing to do from the events: the step's marker, if there is one standing.
        let marker = quest.and_then(|q| q.steps.get(&step)).and_then(|s| s.marker).filter(|&m| match edits.pieces.get(&m) {
            Some(Piece::Added(_)) => view.present(m),
            Some(Piece::Chest(_)) => !view.chest_open(m),
            Some(_) => true,
            None => false,
        });
        if movers.is_empty() {
            notes.insert(0, format!("nothing in the world moves quest \"{name}\" on from step {step}{step_words}"));
        } else {
            // What the ones that could are waiting for.
            let waits: Vec<String> = movers
                .iter()
                .take(4)
                .map(|(src, _)| {
                    let failing: Vec<String> = src.tests.iter().filter(|t| !view.holds(t)).map(|t| test_words(t)).collect();
                    if failing.is_empty() { format!("{} can't be set off now", source_words(src)) } else { format!("{} waits for {}", source_words(src), failing.join(" and ")) }
                })
                .collect();
            notes.insert(0, format!("nothing the bot can do moves quest \"{name}\" on from step {step}{step_words}: {}", waits.join("; ")));
        }
        if let Some(m) = marker {
            plan.wants.push(Wanted { need: Need::Reach(m), why: format!("step {step}'s marker{step_words}") });
        }
    }
    notes.dedup();
    plan.note = notes.join("; ");
    plan
}

/// The needs found fewest steps away, each once (the first reason kept).
fn nearest(found: Vec<(u32, Wanted)>) -> Vec<Wanted> {
    let Some(least) = found.iter().map(|f| f.0).min() else { return Vec::new() };
    let mut out: Vec<Wanted> = Vec::new();
    for (d, w) in found {
        if d == least && !out.iter().any(|o| o.need == w.need) {
            out.push(w);
        }
    }
    out
}

/// Words for where an action stands.
fn source_words(s: &Source) -> String {
    match (s.trigger, s.talk) {
        (_, Some(TalkWho::Added(c))) => format!("conversation {} (with character {c})", s.id),
        (_, Some(TalkWho::Town(n))) => format!("conversation {} (with \"{n}\")", s.id),
        (Some(t), _) => format!("event {} ({})", s.id, trigger_words(t)),
        _ => format!("piece {}", s.id),
    }
}

fn trigger_words(t: &Trigger) -> String {
    match t {
        Trigger::Area => "an area".into(),
        Trigger::Talk(id) => format!("talk {id}"),
        Trigger::Town(n) => format!("talk town \"{n}\""),
        Trigger::Locked(id) => format!("locked {id}"),
        Trigger::Pickup(id) => format!("pickup {id}"),
        Trigger::Defeat(id) => format!("defeat {id}"),
        Trigger::Enter => "enter".into(),
        Trigger::When => "when".into(),
        Trigger::Timer(n) => format!("timer {n}"),
        Trigger::Broken(id) => format!("broken {id}"),
        Trigger::Cleared { id, wave } => format!("cleared {id}{}", wave.map_or(String::new(), |w| format!(" {w}"))),
        Trigger::Bought(_) => "bought".into(),
        Trigger::Died { .. } => "died".into(),
        Trigger::Leave => "leave".into(),
        Trigger::Enters(id) => format!("enters {id}"),
        Trigger::Hit => "hit".into(),
        Trigger::Won(id) => format!("won {id}"),
        Trigger::Lost(id) => format!("lost {id}"),
        Trigger::Used { .. } => "used".into(),
        Trigger::Dug(id) => format!("dug {id}"),
        Trigger::Press(_) => "press".into(),
        Trigger::Switched { id, .. } => format!("switched {id}"),
        Trigger::Petpet(_) => "petpet".into(),
        // Part 87's button events (the bot doesn't press buttons for them).
        Trigger::Button { button, .. } => format!("button {}", crate::level_edit::button_word(*button)),
        // Part 88: a value run out.
        Trigger::Out(n) => format!("out {n}"),
        // Part 89: a copy's time run out (the bot doesn't wait for spawned things).
        Trigger::Gone(id) => format!("gone {id}"),
        // Part 90: touches and hits on pieces (the bot doesn't seek them).
        Trigger::Touch { a, b, .. } => format!("touch {} {}", a.word(), b.word()),
        Trigger::HitPiece { id, .. } => format!("hit {id}"),
    }
}

/// What a source of actions needs to run, `depth` steps away: what sets it off when its tests hold, else what its
/// failing tests need (one step further, `DEPTH` at most). A spawner that is `off` and not started needs its `spawn`
/// action's source first.
#[allow(clippy::too_many_arguments)]
fn wants_of(edits: &Edits, all: &[(Source, &Action)], src: &Source, why: &str, view: &dyn View, depth: u32, out: &mut Vec<(u32, Wanted)>, notes: &mut Vec<String>) {
    // Spent: it can't run again.
    match (src.trigger, src.talk) {
        (Some(_), None) => {
            if let Some(Piece::Event(e)) = edits.pieces.get(&src.id) {
                if !view.fresh(src.id, e) {
                    return;
                }
            }
        }
        (_, Some(_)) => {
            if let Some(Piece::Talk(t)) = edits.pieces.get(&src.id) {
                if !view.talk_fresh(src.id, t) {
                    return;
                }
            }
        }
        _ => {}
    }
    let failing: Vec<&Test> = src.tests.iter().copied().filter(|t| !view.holds(t)).collect();
    if failing.is_empty() {
        if let Some(Trigger::Cleared { id, .. }) = src.trigger {
            if matches!(edits.pieces.get(id), Some(Piece::Spawner(s)) if s.off) && !view.started(*id) && !view.cleared(*id) {
                if depth < DEPTH {
                    let why = format!("{why}, once spawner {id} has started");
                    for (s, _) in all.iter().filter(|(_, a)| matches!(a, Action::Spawn { id: k, on: true } if k == id)) {
                        wants_of(edits, all, s, &why, view, depth + 1, out, notes);
                    }
                }
                return;
            }
        }
        match trigger_need(edits, src, view) {
            Ok(Some(need)) => out.push((depth, Wanted { need, why: why.to_string() })),
            Ok(None) => {}
            Err(note) => notes.push(format!("{}: {note}", source_words(src))),
        }
        return;
    }
    if depth >= DEPTH {
        return;
    }
    for t in failing {
        test_wants(edits, all, t, &format!("{why}, once {}", test_words(t)), view, depth + 1, out, notes);
    }
}

/// What sets a source off, as a need (None: it runs by itself, as `when` and `enter` do, or what sets it off is
/// gone; Err: the bot can't set it off, with why).
fn trigger_need(edits: &Edits, src: &Source, view: &dyn View) -> Result<Option<Need>, String> {
    if let Some(who) = src.talk {
        return Ok(Some(match who {
            TalkWho::Added(c) => Need::Talk(*c),
            TalkWho::Town(n) => Need::TalkTown(n.clone()),
        }));
    }
    let Some(t) = src.trigger else { return Ok(None) };
    Ok(match t {
        Trigger::Area | Trigger::Leave => Some(Need::Area(src.id)),
        Trigger::Press(_) => Some(Need::Press(src.id)),
        Trigger::Hit => Some(Need::Hit(src.id)),
        Trigger::Talk(c) => Some(Need::Talk(*c)),
        Trigger::Town(n) => Some(Need::TalkTown(n.clone())),
        Trigger::Pickup(i) => view.present(*i).then_some(Need::Pickup(*i)),
        Trigger::Defeat(c) => match edits.pieces.get(c) {
            Some(Piece::Boss(_)) => return Err(format!("boss fight {c} isn't one the bot fights")),
            _ => view.present(*c).then_some(Need::Defeat(*c)),
        },
        Trigger::Cleared { id, .. } => (!view.cleared(*id)).then_some(Need::Clear(*id)),
        Trigger::Locked(c) => (!view.chest_open(*c)).then_some(Need::Chest(*c)),
        Trigger::Broken(b) => (!view.broken(*b)).then_some(Need::Break(*b)),
        Trigger::Enter | Trigger::When => None,
        Trigger::Timer(n) => return Err(format!("it waits for timer {n}")),
        other => return Err(format!("the bot can't set off a `{}` event", trigger_words(other))),
    })
}

/// A test in a few words.
fn test_words(t: &Test) -> String {
    match t {
        Test::Value { name, op, n } => format!("value {name} {} {n}", op.word()),
        Test::Item { id, op, n } => format!("item {id} {} {n}", op.word()),
        Test::Flag { flag, on } => format!("flag {flag} {}", if *on { "on" } else { "off" }),
        Test::Step { name, op, n } => format!("step \"{name}\" {} {n}", op.word()),
        Test::Quest { name, is } => format!("quest \"{name}\" {}", is.word()),
        Test::Near { id, r } => format!("near {id} {r}"),
        Test::Alive { id, op, n } => format!("alive {id} {} {n}", op.word()),
        Test::Hp { id, op, n } => format!("hp {id} {} {n}", op.word()),
        Test::Money { op, n } => format!("money {} {n}", op.word()),
        other => format!("{other:?}"),
    }
}

/// What makes a failing test hold, `depth` steps away: the sources whose actions change what it tests (their own
/// needs in turn).
#[allow(clippy::too_many_arguments)]
fn test_wants(edits: &Edits, all: &[(Source, &Action)], t: &Test, why: &str, view: &dyn View, depth: u32, out: &mut Vec<(u32, Wanted)>, notes: &mut Vec<String>) {
    let from = |pick: &dyn Fn(&Action) -> bool, out: &mut Vec<(u32, Wanted)>, notes: &mut Vec<String>| {
        for (src, _) in all.iter().filter(|(_, a)| pick(a)) {
            wants_of(edits, all, src, why, view, depth, out, notes);
        }
    };
    let want = |need: Need| (depth, Wanted { need, why: why.to_string() });
    match t {
        Test::Value { name, op, n } => {
            // (Up to a number: what adds to it; this tool's levels count up.)
            let up = !matches!(op, crate::level_edit::Op::Lt | crate::level_edit::Op::Le);
            from(&|a| matches!(a, Action::Add { name: m, n: k } if m == name && (*k > 0) == up) || matches!(a, Action::Set { name: m, n: v } if m == name && op.holds(*v, *n)), out, notes);
        }
        Test::Item { id, op, n } => {
            if matches!(op, crate::level_edit::Op::Gt | crate::level_edit::Op::Ge | crate::level_edit::Op::Eq) {
                from(&|a| matches!(a, Action::Give { item, .. } if item == id), out, notes);
                // The level's own pickups of it, and its chests that give it.
                for (&k, p) in &edits.pieces {
                    match p {
                        Piece::Added(a) if a.thing == (Thing::Item { id: *id }) && a.sale.is_none() && view.present(k) => out.push(want(Need::Pickup(k))),
                        Piece::Chest(c) if matches!(c.reward, Reward::Item { id: i, .. } if i == *id) && !view.chest_open(k) => out.push(want(Need::Chest(k))),
                        _ => {}
                    }
                }
            } else {
                notes.push(format!("it wants item {id} {} {n}", op.word()));
            }
        }
        Test::Flag { flag, on } => from(&|a| matches!(a, Action::Flag { flag: f, on: o } if f == flag && o == on), out, notes),
        Test::Step { name, .. } | Test::Quest { name, .. } => {
            // A quest moved on (another's, or this one's from where it is).
            let step = view.step(name);
            let is = view.quest_is(name);
            if is != QuestIs::Done {
                from(&|a| moves_on(a, name, step, is), out, notes);
            }
        }
        Test::Near { id, .. } => out.push(want(Need::Reach(*id))),
        Test::Alive { id, .. } | Test::Hp { id, .. } => match edits.pieces.get(id) {
            Some(Piece::Spawner(_)) if !view.cleared(*id) => out.push(want(Need::Clear(*id))),
            Some(Piece::Added(_)) if view.present(*id) => out.push(want(Need::Defeat(*id))),
            _ => {}
        },
        other => notes.push(format!("the bot can't make `{}` hold", test_words(other))),
    }
}

/// Whether a conversation's tests and once rule let it start (`View::talk_fresh` and its tests), for the `talks` goal.
pub fn talk_ok(id: u32, t: &Talk, view: &dyn View) -> bool {
    view.talk_fresh(id, t) && t.tests.iter().all(|x| view.holds(x))
}

/// The node a conversation's choices lead to `target` by, from its first node: the choice to take at each question
/// on the way (0 the first), or None when `target` can't be reached. The bot answers questions with these.
pub fn choices_to(t: &Talk, target: u32) -> Option<Vec<usize>> {
    let first = *t.nodes.keys().next()?;
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec![(first, Vec::new())];
    while let Some((n, path)) = stack.pop() {
        if n == target {
            return Some(path);
        }
        if !seen.insert(n) {
            continue;
        }
        match t.nodes.get(&n).map(|x| &x.next) {
            Some(NodeNext::Then(m)) => stack.push((*m, path)),
            Some(NodeNext::Ask(choices)) => {
                for (k, (_, m)) in choices.iter().enumerate().rev() {
                    let mut p = path.clone();
                    p.push(k);
                    stack.push((*m, p));
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether an event runs once (a visit or ever).
pub fn is_once(e: &Event) -> bool {
    e.once != Once::Always
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level_edit::{Edits, Event, QuestIs, Talk, Test};
    use std::collections::{BTreeMap, BTreeSet};

    /// A game as a test has it.
    #[derive(Default)]
    struct Game {
        values: BTreeMap<String, i32>,
        steps: BTreeMap<String, u32>,
        done: BTreeSet<String>,
        gone: BTreeSet<u32>,
        ran: BTreeSet<u32>,
        started: BTreeSet<u32>,
        cleared: BTreeSet<u32>,
    }

    impl View for Game {
        fn holds(&self, t: &Test) -> bool {
            match t {
                Test::Value { name, op, n } => op.holds(self.values.get(name).copied().unwrap_or(0), *n),
                Test::Step { name, op, n } => op.holds(self.step(name) as i32, *n),
                Test::Quest { name, is } => self.quest_is(name) == *is,
                _ => false,
            }
        }
        fn fresh(&self, id: u32, e: &Event) -> bool {
            !(is_once(e) && self.ran.contains(&id))
        }
        fn talk_fresh(&self, _: u32, _: &Talk) -> bool {
            true
        }
        fn present(&self, id: u32) -> bool {
            !self.gone.contains(&id)
        }
        fn chest_open(&self, _: u32) -> bool {
            false
        }
        fn started(&self, id: u32) -> bool {
            self.started.contains(&id)
        }
        fn cleared(&self, id: u32) -> bool {
            self.cleared.contains(&id)
        }
        fn broken(&self, _: u32) -> bool {
            false
        }
        fn step(&self, name: &str) -> u32 {
            self.steps.get(name).copied().unwrap_or(0)
        }
        fn quest_is(&self, name: &str) -> QuestIs {
            if self.done.contains(name) {
                QuestIs::Done
            } else if self.steps.contains_key(name) {
                QuestIs::Active
            } else {
                QuestIs::New
            }
        }
    }

    /// A quest of three steps as part 58's rebuild has it: a talk starts it, three pickups add to a value that a
    /// `when` event watches, a second talk moves it on and a spawner's last wave ends it.
    const LEVEL: &str = r#"neo-rs level 1
start at 0 0 0
add 6 character 1031 0 at 10 0 0
add 10 item 40 at 20 0 0
add 11 item 41 at 30 0 0
add 12 item 43 at 40 0 0
spawner 20 character 772 3 count 3 waves 2 off at 50 0 50 size 24 6 24
quest 21 "The sword" reward money 100
step 21 1 "Find the pieces" marker 11
step 21 2 "Take them back" marker 6
step 21 3 "Drive the bandits off" marker 22
point 22 at 50 0 50
talk 23 6 if quest "The sword" new
node 23 1 "Aldwin" "Will you?" ask "Yes" 2 "No" 3
node 23 2 "Aldwin" "Thanks!" do step "The sword" 1
node 23 3 "Aldwin" "Pity."
talk 24 6 if step "The sword" = 2
node 24 1 "Aldwin" "Now the bandits." do step "The sword" next; spawn 20
event 28 pickup 10 do add pieces 1
event 29 pickup 11 do add pieces 1
event 30 pickup 12 do add pieces 1
event 31 when if value pieces >= 3 and step "The sword" = 1 do step "The sword" next
event 33 cleared 20 2 do step "The sword" next
"#;

    fn level(text: &str) -> Edits {
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        e
    }

    fn needs(p: &Plan) -> Vec<Need> {
        p.wants.iter().map(|w| w.need.clone()).collect()
    }

    #[test]
    fn goals_are_read_from_their_words() {
        let w = |s: &str| split_words(s);
        assert_eq!(w(r#"quest "The broken sword" reach 22"#), ["quest", "The broken sword", "reach", "22"]);
        let goals = parse_goals(&w(r#"quest "The broken sword" quest 21 reach 22 reach 40 27.5 -410 fight 20 defeat 6 chests items talks"#)).unwrap();
        assert_eq!(
            goals,
            [
                Goal::Quest(QuestRef::Name("The broken sword".into())),
                Goal::Quest(QuestRef::Id(21)),
                Goal::Reach(Spot::Piece(22)),
                Goal::Reach(Spot::At([40.0, 27.5, -410.0])),
                Goal::Fight(20),
                Goal::Fight(6),
                Goal::Chests,
                Goal::Items,
                Goal::Talks,
            ]
        );
        assert_eq!(goals.iter().map(goal_words).collect::<Vec<_>>().join(" "), r#"quest "The broken sword" quest 21 reach 22 reach 40 27.5 -410 fight 20 fight 6 chests items talks"#);
        assert!(parse_goals(&w("reach")).unwrap_err().contains("X Y Z"));
        assert!(parse_goals(&w("quest")).unwrap_err().contains("name"));
        assert!(parse_goals(&w("fight here")).unwrap_err().contains("id"));
        assert!(parse_goals(&w("dance")).unwrap_err().contains("isn't a goal"));
        assert!(parse_goals(&[]).unwrap_err().contains("no goal"));
        // Two numbers then a word: a piece, and the next goal.
        assert_eq!(parse_goals(&w("reach 5 fight 3")).unwrap(), [Goal::Reach(Spot::Piece(5)), Goal::Fight(3)]);
    }

    #[test]
    fn a_quest_is_found_by_name_or_id() {
        let e = level(LEVEL);
        assert_eq!(find_quest(&e, &QuestRef::Id(21)).map(|q| q.0), Some(21));
        assert_eq!(find_quest(&e, &QuestRef::Name("the sword".into())).map(|q| q.0), Some(21));
        assert_eq!(quest_name(&e, &QuestRef::Id(21)).as_deref(), Some("The sword"));
        assert!(find_quest(&e, &QuestRef::Id(22)).is_none());
        assert_eq!(quest_name(&e, &QuestRef::Name("Elsewhere".into())).as_deref(), Some("Elsewhere"));
        // The goals a level can't have.
        let goals = parse_goals(&split_words(r#"quest 21 quest "The sword" quest 22 quest "Elsewhere" reach 99 fight 20 fight 6 fight 10 fight 98"#)).unwrap();
        let problems = goal_problems(&e, &goals);
        assert_eq!(problems.len(), 5, "{problems:?}");
        assert!(problems[0].contains("no quest piece 22") && problems[1].contains("\"Elsewhere\"") && problems[2].contains("piece 99"), "{problems:?}");
        assert!(problems[3].contains("piece 10 isn't a spawner") && problems[4].contains("no piece 98"), "{problems:?}");
    }

    #[test]
    fn each_step_of_a_quest_is_planned_from_the_events() {
        let e = level(LEVEL);
        let mut g = Game::default();
        // Not started: the conversation that starts it.
        let p = quest_plan(&e, "The sword", &g);
        assert_eq!(needs(&p), [Need::Talk(6)], "{p:?}");
        assert!(p.wants[0].why.contains("conversation 23"), "{p:?}");
        // Step 1: the `when` event waits for the value; its adders are the three pickups.
        g.steps.insert("The sword".into(), 1);
        let p = quest_plan(&e, "The sword", &g);
        assert_eq!(needs(&p), [Need::Pickup(10), Need::Pickup(11), Need::Pickup(12)], "{p:?}");
        assert!(p.wants[0].why.contains("value pieces >= 3"), "{p:?}");
        // Two picked up: the one left.
        g.gone.extend([10, 12]);
        g.values.insert("pieces".into(), 2);
        assert_eq!(needs(&quest_plan(&e, "The sword", &g)), [Need::Pickup(11)]);
        // All three: the `when` event runs by itself, nothing to go for.
        g.gone.insert(11);
        g.values.insert("pieces".into(), 3);
        assert!(quest_plan(&e, "The sword", &g).wants.is_empty());
        // Step 2: the second conversation (the spawner is `off` until it starts it); step 3: the spawner's waves.
        g.steps.insert("The sword".into(), 2);
        assert_eq!(needs(&quest_plan(&e, "The sword", &g)), [Need::Talk(6)]);
        g.steps.insert("The sword".into(), 3);
        g.started.insert(20);
        assert_eq!(needs(&quest_plan(&e, "The sword", &g)), [Need::Clear(20)]);
        g.cleared.insert(20);
        // Cleared and still at step 3 (its event not run): nothing moves it on but the marker is there.
        let p = quest_plan(&e, "The sword", &g);
        assert_eq!(needs(&p), [Need::Reach(22)], "{p:?}");
        g.done.insert("The sword".into());
        assert!(quest_plan(&e, "The sword", &g).wants.is_empty());
    }

    #[test]
    fn a_step_nothing_moves_on_says_so() {
        // The `when` event that moves step 1 on is gone: the pickups don't help, and the step's marker is picked up.
        let e = level(&LEVEL.replace("event 31 when if value pieces >= 3 and step \"The sword\" = 1 do step \"The sword\" next\n", ""));
        let mut g = Game::default();
        g.steps.insert("The sword".into(), 1);
        g.gone.insert(11);
        let p = quest_plan(&e, "The sword", &g);
        assert!(p.wants.is_empty(), "{p:?}");
        // (The conversation and the spawner's event that move it on later steps wait for theirs.)
        assert!(p.note.contains("nothing the bot can do moves quest \"The sword\" on from step 1 (Find the pieces): conversation 24 (with character 6) waits for step \"The sword\" = 2"), "{p:?}");
        // With no step moved on by anything at all, it says so.
        let lone = level("neo-rs level 1\nstart at 0 0 0\nquest 1 \"Alone\"\nstep 1 1 \"Wait\"\n");
        let p = quest_plan(&lone, "Alone", &g);
        assert!(p.wants.is_empty() && p.note.contains("nothing in the world moves quest \"Alone\" on from step 0"), "{p:?}");
        // With its marker still there, the bot goes to it.
        g.gone.clear();
        assert_eq!(needs(&quest_plan(&e, "The sword", &g)), [Need::Reach(11)]);
    }

    #[test]
    fn areas_flags_and_once_events_are_planned() {
        let e = level(
            r#"neo-rs level 1
start at 0 0 0
event 1 box at 5 0 5 size 4 4 4 if flag 300 on do step "Gate" next
event 2 press "Pull" box at 9 0 9 size 2 3 2 once do flag 300 on
event 3 enter do quest "Other" "Go"
event 4 box at 1 0 1 size 2 2 2 once do done "Other"
"#,
        );
        let mut g = Game::default();
        // The area's flag test is set by the press area.
        assert_eq!(needs(&quest_plan(&e, "Gate", &g)), [Need::Press(2)]);
        // Once it has run it can't run again: nothing left (the flag test is the play's).
        g.ran.insert(2);
        let p = quest_plan(&e, "Gate", &g);
        assert!(p.wants.is_empty() && !p.note.contains("nothing in the world"), "{p:?}");
        // A quest of the `quest` action alone: started by the enter event (it runs by itself), ended by the area.
        assert!(quest_plan(&e, "Other", &g).wants.is_empty());
        let mut g2 = Game::default();
        g2.steps.insert("Other".into(), 0);
        assert_eq!(needs(&quest_plan(&e, "Other", &g2)), [Need::Area(4)]);
    }

    #[test]
    fn a_way_through_given_is_followed_in_order() {
        let steps = [Need::Talk(6), Need::Pickup(10), Need::Clear(20)];
        let p = Plan::given(&steps, |n| *n == Need::Talk(6));
        assert_eq!(needs(&p), [Need::Pickup(10)]);
        assert!(Plan::given(&steps, |_| true).wants.is_empty());
    }

    #[test]
    fn the_solvers_way_is_handed_on_as_needs() {
        // Part 73's solver on the rebuild's quest: its way through, as the needs the bot follows, in order.
        let e = level(LEVEL);
        let a = crate::level_solve::solve_text(91000, LEVEL, &crate::level_solve::NoAtlas, crate::level_solve::MOST);
        assert!(a.finished, "{:?}", a.findings);
        let (needs, left) = way_needs(&e, 91000, &a.way);
        assert_eq!(needs.first(), Some(&Need::Talk(6)), "{needs:?}");
        assert_eq!(needs.last(), Some(&Need::Clear(20)), "{needs:?}");
        let mut found: Vec<u32> = needs.iter().filter_map(|n| if let Need::Pickup(id) = n { Some(*id) } else { None }).collect();
        found.sort_unstable();
        assert_eq!(found, [10, 11, 12], "{needs:?}");
        assert_eq!(needs.iter().filter(|n| **n == Need::Talk(6)).count(), 2, "{needs:?}");
        // (Coming into the world is the solver's first step, and the game's to do.)
        assert_eq!(left, ["come into world 91000"]);
        // Each need's key reads back as the need.
        for n in needs.iter().cloned().chain([Need::TalkTown("Old Man Joe".into()), Need::Reach(22), Need::Press(5)]) {
            assert_eq!(Need::from_key(&n.key()), Some(n.clone()), "{}", n.key());
        }
        assert_eq!(Need::from_key("talk six"), None);
        assert_eq!(Need::from_key("fly 3"), None);
    }

    #[test]
    fn a_choice_leading_to_a_node_is_found() {
        let e = level(LEVEL);
        let Some(Piece::Talk(t)) = e.pieces.get(&23) else { panic!() };
        assert_eq!(choices_to(t, 2), Some(vec![0]));
        assert_eq!(choices_to(t, 3), Some(vec![1]));
        assert_eq!(choices_to(t, 9), None);
    }
}
