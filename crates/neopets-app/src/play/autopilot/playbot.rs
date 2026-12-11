//! The player bot (docs/EDITOR-ROADMAP.md part 75; this build's own test tool, not the game's): the autopilot given
//! goals in one of the user's worlds (`--level-playtest`, the script's `playtest`). It goes for what its goals want
//! (`neopets_sim::playbot`: a quest's step from the level's events and conversations, a place, a fight, every chest,
//! item or talk) by the autopilot's own walking, fighting, talking and pressing, fights off enemies that come close
//! when armed, and keeps a log of what it did, the goals it reached and when, and where it got stuck and why: no
//! route, the same spot for too long, dead, nothing to do, or out of time. Reading the level's events is the bot's
//! planning; it plays with the buttons a player has.

use super::*;
use neopets_sim::level_edit::{Edits, Once, Piece, QuestIs, TalkWho, Test, Thing};
use neopets_sim::playbot::{self as pb, Goal, Need, Spot};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Something of the level the bot goes for (`Target::Want`), by the level's piece ids (a land townsperson by its
/// character's handle, a point by tenths of a unit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Aim {
    Talk(u32),
    Town(u64),
    Pickup(u32),
    Area(u32),
    Press(u32),
    Hit(u32),
    Defeat(u32),
    Clear(u32),
    Chest(u32),
    Break(u32),
    Reach(u32),
    At([i32; 3]),
}

/// Ticks with nothing to go for before the run ends; at the same spot (within 3) before it counts as stuck there; with
/// no progress at all before the run ends.
const IDLE: u64 = 600;
const SAME_SPOT: u64 = 1800;
const NO_PROGRESS: u64 = 3 * 3600;
/// Deaths that end the run; "same spot" stops in a row that end it.
const MOST_DEATHS: u32 = 3;
const MOST_SAME: u32 = 3;
/// The most lines of what it did kept (the rest counted).
const MOST_LINES: usize = 400;

/// The bot's memory: its world and goals, its plan now, and its log.
#[derive(Clone, Debug)]
pub struct Bot {
    world: u32,
    edits: Edits,
    goals: Vec<(Goal, Option<u64>)>,
    /// Part 73's hook: a quest solver's way through (`--level-solve`), the needs in order; the bot then works through
    /// them one by one for its quest goals instead of planning from the events itself.
    pub given: Option<Vec<Need>>,
    /// The step of the way given it is on, and for a talk step how many talks with that one there had been when the
    /// step came up (the same one is often talked to again further on).
    given_at: usize,
    given_base: u32,
    /// Talks had with each added character, and with each of the townsfolk by name.
    talk_counts: BTreeMap<u32, u32>,
    town_counts: BTreeMap<String, u32>,
    started: Option<u64>,
    /// What it may go for now (the first goal with anything to go for), with why; and why there is nothing.
    wants: Vec<(Target, String)>,
    note: String,
    planned_at: u64,
    did: Vec<Value>,
    dropped: usize,
    stuck: Vec<Value>,
    stuck_seen: BTreeSet<String>,
    /// The enemy fought and its health last tick (a blow landed is progress in the fight).
    foe_hp: Option<(u64, i32)>,
    logged: Target,
    held: BTreeMap<u16, u32>,
    steps: BTreeMap<String, (u32, bool)>,
    opened: BTreeSet<u32>,
    talk_was: Option<u32>,
    partner_was: Option<String>,
    /// Added characters talked to (or found to have nothing to say), land townsfolk by handle, and the areas and
    /// places it has been in.
    talked: BTreeSet<u32>,
    town_talked: BTreeSet<u64>,
    visited: BTreeSet<u32>,
    pack_was: u32,
    anchor: Option<([f32; 3], u64)>,
    mark: u64,
    last_progress: u64,
    idle_since: Option<u64>,
    same_spots: u32,
    deaths: u32,
    was_down: bool,
    acting: Option<(Aim, u64)>,
    over: Option<String>,
    ended_at: u64,
    fights: u32,
    talks: u32,
    pickups: u32,
}

impl Bot {
    fn new(world: u32, edits: Edits, goals: Vec<Goal>) -> Bot {
        Bot {
            world,
            edits,
            goals: goals.into_iter().map(|g| (g, None)).collect(),
            given: None,
            given_at: 0,
            given_base: 0,
            talk_counts: BTreeMap::new(),
            town_counts: BTreeMap::new(),
            started: None,
            wants: Vec::new(),
            note: String::new(),
            planned_at: 0,
            did: Vec::new(),
            dropped: 0,
            stuck: Vec::new(),
            stuck_seen: BTreeSet::new(),
            foe_hp: None,
            logged: Target::None,
            held: BTreeMap::new(),
            steps: BTreeMap::new(),
            opened: BTreeSet::new(),
            talk_was: None,
            partner_was: None,
            talked: BTreeSet::new(),
            town_talked: BTreeSet::new(),
            visited: BTreeSet::new(),
            pack_was: 0,
            anchor: None,
            mark: 0,
            last_progress: 0,
            idle_since: None,
            same_spots: 0,
            deaths: 0,
            was_down: false,
            acting: None,
            over: None,
            ended_at: 0,
            fights: 0,
            talks: 0,
            pickups: 0,
        }
    }

    /// Whether its run is over.
    pub(super) fn over(&self) -> bool {
        self.over.is_some()
    }

    fn seconds(&self, t: u64) -> f64 {
        (t.saturating_sub(self.started.unwrap_or(t)) as f64 / 6.0).round() / 10.0
    }

    /// A line of what it did, with when and where.
    fn log(&mut self, t: u64, at: [f32; 3], mut v: Value) {
        if self.did.len() >= MOST_LINES {
            self.dropped += 1;
            return;
        }
        if let Some(o) = v.as_object_mut() {
            o.insert("tick".into(), json!(t));
            o.insert("seconds".into(), json!(self.seconds(t)));
            o.insert("at".into(), place(at));
        }
        self.did.push(v);
    }

    /// The first goal not reached yet, as its words.
    fn goal_now(&self) -> Option<String> {
        self.goals.iter().find(|g| g.1.is_none()).map(|g| pb::goal_words(&g.0))
    }
}

/// A point as the answers write one: `[x, y, z]` to a tenth.
fn place(p: [f32; 3]) -> Value {
    let r = |v: f32| (f64::from(v) * 10.0).round() / 10.0;
    json!([r(p[0]), r(p[1]), r(p[2])])
}

/// What the plan sees of the game (`neopets_sim::playbot::View`).
struct Seen<'a> {
    play: &'a Play,
}

impl pb::View for Seen<'_> {
    fn holds(&self, t: &Test) -> bool {
        self.play.test_holds(t)
    }
    fn fresh(&self, id: u32, e: &neopets_sim::level_edit::Event) -> bool {
        !self.play.world.event_run.spent(id, e) && !(e.once == Once::Ever && self.play.progress.ran.contains(&(self.play.edit_pack(), id)))
    }
    fn talk_fresh(&self, id: u32, t: &neopets_sim::level_edit::Talk) -> bool {
        !t.nodes.is_empty()
            && match t.once {
                Once::Always => true,
                Once::Visit => !self.play.world.talks_had.contains(&id),
                Once::Ever => !self.play.progress.ran.contains(&(self.play.edit_pack(), id)),
            }
    }
    fn present(&self, id: u32) -> bool {
        self.play.bot_present(id)
    }
    fn chest_open(&self, id: u32) -> bool {
        self.play.chest_opened(self.play.world.pack, id)
    }
    fn started(&self, id: u32) -> bool {
        self.play.world.spawn_runs.get(&id).is_some_and(|r| r.on || r.wave > 0 || r.done)
    }
    fn cleared(&self, id: u32) -> bool {
        self.play.bot_cleared(id)
    }
    fn broken(&self, id: u32) -> bool {
        self.play.bot_broken(id)
    }
    fn step(&self, name: &str) -> u32 {
        self.play.progress.step(name)
    }
    fn quest_is(&self, name: &str) -> QuestIs {
        self.play.progress.quest(name)
    }
}

/// A playtest's settings as the child run is given them (NEOPETS_PLAYTEST): `world N`, `give ID` lines, a `goals
/// WORDS` line, and with `--solve` a `way KEY` line for each step of the solver's way through (`Need::key`; `way` alone:
/// a way of no steps).
pub fn read_spec(spec: &str) -> Result<(u32, Vec<u16>, Vec<Goal>, Option<Vec<Need>>), String> {
    let (mut world, mut give, mut goals, mut way) = (None, Vec::new(), None, None::<Vec<Need>>);
    for line in spec.lines() {
        let (key, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        match key {
            "world" => world = rest.trim().parse::<u32>().ok(),
            "give" => give.extend(rest.split_whitespace().filter_map(|w| w.parse::<u16>().ok())),
            "goals" => goals = Some(pb::parse_goals(&pb::split_words(rest))?),
            "way" => {
                let steps = way.get_or_insert_with(Vec::new);
                if !rest.trim().is_empty() {
                    steps.push(Need::from_key(rest).ok_or_else(|| format!("`{rest}` isn't a step of a way through"))?);
                }
            }
            _ => {}
        }
    }
    match (world, goals) {
        (Some(w), Some(g)) => Ok((w, give, g, way)),
        _ => Err("the playtest wants a world and its goals".into()),
    }
}

impl Play {
    /// The bot on in the current game, for world `world` (one of the user's) and its goals: the level's file read for
    /// its plan; Err with what is wrong with the goals.
    pub fn playbot_on(&mut self, world: u32, goals: Vec<Goal>) -> Result<(), String> {
        if !quests::is_user_world(world) {
            return Err(format!("world {world} isn't one of the user's worlds"));
        }
        let edits = crate::level_editor::stored(world);
        let problems = pb::goal_problems(&edits, &goals);
        if !problems.is_empty() {
            return Err(problems.join("; "));
        }
        self.autopilot = Some(Autopilot { doing: "playtest: starting".into(), bot: Some(Box::new(Bot::new(world, edits, goals))), ..Default::default() });
        Ok(())
    }

    /// `--level-playtest`'s child run (NEOPETS_PLAYTEST, `read_spec`): a new game's kit and the items given, then the
    /// bot on. Returns the world to enter.
    pub fn playtest_start(&mut self, spec: &str) -> Result<u32, String> {
        let (world, give, goals, way) = read_spec(spec)?;
        self.new_game_kit();
        for id in give {
            self.give(id);
        }
        self.playbot_on(world, goals)?;
        if let Some(bot) = self.autopilot.as_mut().and_then(|a| a.bot.as_mut()) {
            bot.given = way;
        }
        Ok(world)
    }

    /// Whether the bot's run is over (its goals reached, or stuck for good, or dead).
    pub fn playbot_over(&self) -> bool {
        self.autopilot.as_ref().and_then(|a| a.bot.as_ref()).is_some_and(|b| b.over.is_some())
    }

    /// The run ended from outside (its ticks ran out): out of time, where the hero stands.
    pub fn playbot_finish(&mut self) {
        let t = self.ticks;
        let hero = self.player.loco.position();
        let Some(a) = self.autopilot.as_mut() else { return };
        let doing = a.doing.clone();
        let Some(bot) = a.bot.as_mut() else { return };
        if bot.over.is_none() {
            let v = json!({"stuck": "out of time", "why": format!("the run's time ran out while it was {doing}"), "at": place(hero), "tick": t, "seconds": bot.seconds(t), "goal": bot.goal_now()});
            bot.stuck.push(v);
            bot.over = Some("out of time".into());
            bot.ended_at = t;
        }
    }

    /// The bot's answer: what it did, where it got stuck, each goal and when it was reached, and a summary last.
    pub fn playbot_lines(&self) -> Vec<Value> {
        let Some(bot) = self.autopilot.as_ref().and_then(|a| a.bot.as_ref()) else { return vec![json!({"error": "the player bot isn't on", "fix": "start it with `playtest GOAL...`"})] };
        let mut out = bot.did.clone();
        if bot.dropped > 0 {
            out.push(json!({"did": "more", "count": bot.dropped}));
        }
        out.extend(bot.stuck.iter().cloned());
        for (g, at) in &bot.goals {
            out.push(json!({"goal": pb::goal_words(g), "reached": at.is_some(), "tick": at, "seconds": at.map(|t| bot.seconds(t))}));
        }
        let end = if bot.over.is_some() { bot.ended_at } else { self.ticks };
        let reached = bot.goals.iter().filter(|g| g.1.is_some()).count();
        out.push(json!({
            "world": bot.world,
            "goals": bot.goals.len(),
            "reached": reached,
            "ended": bot.over.clone().unwrap_or_else(|| "running".into()),
            "ticks": end.saturating_sub(bot.started.unwrap_or(end)),
            "seconds": bot.seconds(end),
            "deaths": bot.deaths,
            "fights": bot.fights,
            "talks": bot.talks,
            "pickups": bot.pickups,
        }));
        out
    }

    /// Whether added piece `id` of the current world is here now (an item not picked up, a character standing). (An
    /// item's token and a character's id are numbered apart, so only a character's is looked for among them.)
    fn bot_present(&self, id: u32) -> bool {
        match self.added_here.get(&(self.world.pack, id)) {
            Some(AddedState::Here(Thing::Character { .. }, h, _)) => match self.characters.iter().find(|c| c.id == *h) {
                Some(c) => !Self::has_fallen(c),
                None => true,
            },
            Some(AddedState::Here(..)) => true,
            _ => false,
        }
    }

    fn bot_cleared(&self, id: u32) -> bool {
        self.world.spawn_runs.get(&id).is_some_and(|r| r.done) || self.progress.dead.contains(&(self.memory_pack(self.world.pack), id))
    }

    fn bot_broken(&self, id: u32) -> bool {
        let own = self.world.breakables.len().saturating_sub(self.world.user_break_built.len());
        self.progress.ran.contains(&(self.edit_pack(), id)) || self.world.user_break_built.iter().position(|(b, _)| *b == id).and_then(|k| self.world.breakables.get(own + k)).is_some_and(|b| b.state == 2)
    }

    /// Where something the bot goes for is now.
    pub(super) fn bot_point(&self, aim: Aim) -> Option<[f32; 3]> {
        let w = &self.world;
        match aim {
            Aim::Talk(id) | Aim::Defeat(id) => self.added_position(id).map(|p| p.0),
            Aim::Town(h) => self.characters.iter().find(|c| c.id == h).map(|c| c.position),
            Aim::Pickup(id) => {
                let h = self.added_handle(id)?;
                self.pools.get(&w.pack)?.slots.iter().flatten().find(|s| u64::from(s.token) == h).map(|s| s.position)
            }
            Aim::Area(id) | Aim::Press(id) | Aim::Hit(id) => w.user_events.get(&id).map(|e| e.place.at),
            Aim::Chest(id) => w.user_chests.get(&id).map(|c| c.place.at),
            Aim::Break(id) => w.user_breaks.get(&id).map(|b| b.place.at),
            Aim::Clear(id) => w.user_spawners.get(&id).map(|s| s.place.at),
            Aim::Reach(id) => self
                .user_place(id)
                .or_else(|| w.user_chests.get(&id).map(|c| c.place.at))
                .or_else(|| w.user_events.get(&id).map(|e| e.place.at))
                .or_else(|| w.user_spawners.get(&id).map(|s| s.place.at))
                .or_else(|| w.user_breaks.get(&id).map(|b| b.place.at)),
            Aim::At(p) => Some(p.map(|v| v as f32 / 10.0)),
        }
    }

    /// A few words for the screen and the log.
    pub(super) fn bot_describe(&self, aim: Aim, d: f32) -> String {
        let who = |id: u32| self.added_handle(id).and_then(|h| self.characters.iter().find(|c| c.id == h)).map_or(format!("character {id}"), |c| c.name.clone());
        match aim {
            Aim::Talk(id) => format!("playtest: going to talk to {} ({d:.0} away)", who(id)),
            Aim::Town(h) => format!("playtest: going to talk to {} ({d:.0} away)", self.characters.iter().find(|c| c.id == h).map_or("someone", |c| c.name.as_str())),
            Aim::Pickup(id) => format!("playtest: picking up item {id} ({d:.0} away)"),
            Aim::Area(id) => format!("playtest: walking into event {id}'s area ({d:.0} away)"),
            Aim::Press(id) => format!("playtest: going to press event {id} ({d:.0} away)"),
            Aim::Hit(id) => format!("playtest: going to hit event {id}'s area ({d:.0} away)"),
            Aim::Defeat(id) => format!("playtest: going after {} ({d:.0} away)", who(id)),
            Aim::Clear(id) => format!("playtest: going to spawner {id} ({d:.0} away)"),
            Aim::Chest(id) => format!("playtest: going to open chest {id} ({d:.0} away)"),
            Aim::Break(id) => format!("playtest: going to break breakable {id} ({d:.0} away)"),
            Aim::Reach(id) => format!("playtest: going to piece {id} ({d:.0} away)"),
            Aim::At(p) => format!("playtest: going to {:.1} {:.1} {:.1} ({d:.0} away)", p[0] as f32 / 10.0, p[1] as f32 / 10.0, p[2] as f32 / 10.0),
        }
    }

    /// What the autopilot goes for while the bot plays: an enemy close by when armed (or one its goals want fought),
    /// else the nearest of what its goals want now that it hasn't given up on; nothing when the run is over.
    pub(super) fn bot_choose(&self, a: &mut Autopilot) -> Target {
        let pack = self.world.pack;
        let hero = self.player.loco.position();
        let d3 = |p: [f32; 3]| (p[0] - hero[0]).hypot(p[2] - hero[2]) + 2.0 * (p[1] - hero[1]).abs();
        let Some(bot) = a.bot.as_ref() else { return Target::None };
        if bot.over.is_some() {
            return Target::None;
        }
        let armed = self.weapon.is_some() || self.hero_index == 1;
        if armed {
            let near = self.characters.iter().filter(|c| c.pack == pack && Self::autopilot_foe(c) && d3(c.position) < 12.0).min_by(|x, y| d3(x.position).total_cmp(&d3(y.position)));
            if let Some(c) = near {
                if self.autopilot_valid(a, Target::Enemy(c.id)) {
                    return Target::Enemy(c.id);
                }
            }
        }
        bot.wants
            .iter()
            .filter(|(t, _)| self.autopilot_valid(a, *t))
            .filter_map(|(t, _)| {
                let p = match t {
                    Target::Want(aim) => self.bot_point(*aim)?,
                    Target::Enemy(h) => self.characters.iter().find(|c| c.id == *h)?.position,
                    _ => return None,
                };
                Some((*t, d3(p)))
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map_or(Target::None, |x| x.0)
    }

    /// Whether a target the bot chose is still wanted.
    pub(super) fn bot_valid(&self, a: &Autopilot, aim: Aim) -> bool {
        a.bot.as_ref().is_some_and(|b| b.over.is_none() && b.wants.iter().any(|(t, _)| *t == Target::Want(aim))) && self.bot_point(aim).is_some()
    }

    /// Once there: talk, press, hit, open, wait for the spawner's wave, or stand. Whether it set the input this tick.
    pub(super) fn bot_act(&mut self, a: &mut Autopilot, aim: Aim, goal: [f32; 3], input: &mut HeroInput) -> bool {
        let t = self.ticks;
        let hero = self.player.loco.position();
        let d = (goal[0] - hero[0]).hypot(goal[2] - hero[2]);
        let dy = (goal[1] - hero[1]).abs();
        let feet_in_event = |id: u32| self.world.user_events.get(&id).is_some_and(|e| e.contains(hero));
        let there = match aim {
            Aim::Talk(_) | Aim::Town(_) => self.talk_prompt && d < 4.5,
            Aim::Press(id) | Aim::Area(id) => feet_in_event(id),
            Aim::Hit(id) => feet_in_event(id) || (d < 3.0 && dy < 4.0),
            Aim::Defeat(_) | Aim::Break(_) => d < 3.0 && dy < 4.0,
            Aim::Chest(_) => d < 3.5 && dy < 4.0,
            Aim::Clear(id) => self.world.user_spawners.get(&id).is_some_and(|s| s.contains(hero)) || d < 2.0,
            Aim::Reach(_) | Aim::At(_) => d < pb::REACHED.0 && dy < pb::REACHED.1,
            Aim::Pickup(_) => d < 1.0 && dy < 4.0,
        };
        let Some(bot) = a.bot.as_mut() else { return false };
        if !there {
            if bot.acting.is_some_and(|x| x.0 == aim) {
                bot.acting = None;
            }
            return false;
        }
        let since = match bot.acting {
            Some((x, s)) if x == aim => s,
            _ => {
                bot.acting = Some((aim, t));
                t
            }
        };
        let long = t - since;
        a.progress_at = t;
        let creep = |play: &Self, input: &mut HeroInput| {
            let (f, s) = play.stick_toward(goal[0], goal[2]);
            (input.forward, input.side) = (0.15 * f, 0.15 * s);
        };
        let give_up = |a: &mut Autopilot, why: &'static str| {
            a.gave_up = Some((a.target, why));
            a.skip.insert((self.world.pack, a.target), t + 3600);
            a.target = Target::None;
            if let Some(b) = a.bot.as_mut() {
                b.acting = None;
            }
        };
        match aim {
            Aim::Talk(_) | Aim::Town(_) => {
                if long > 240 {
                    give_up(a, "nothing to say");
                    return true;
                }
                a.doing = "playtest: talking".into();
                input.square = t % 15 == 0;
                if t % 15 != 0 {
                    creep(self, input);
                }
            }
            Aim::Press(_) => {
                if long > 300 {
                    give_up(a, "pressed with nothing happening");
                    return true;
                }
                a.doing = "playtest: pressing".into();
                input.square = self.story.caption.is_some() && t % 15 == 0;
            }
            Aim::Area(id) => {
                bot.visited.insert(id);
                a.doing = format!("playtest: in event {id}'s area");
                // Still wanted after 3 s inside (an area event runs as the hero walks in): out and in again.
                if long > 180 {
                    let (ax, az) = (2.0 * hero[0] - goal[0], 2.0 * hero[2] - goal[2]);
                    let stick = if d > 0.5 { self.stick_toward(ax, az) } else { (-1.0, 0.0) };
                    a.backoff = Some((t + 90, stick));
                    bot.acting = None;
                }
            }
            Aim::Hit(_) | Aim::Defeat(_) | Aim::Break(_) => {
                if long > 900 {
                    give_up(a, "hit with nothing happening");
                    return true;
                }
                a.doing = "playtest: hitting".into();
                creep(self, input);
                input.attack = t % 12 == 0;
                input.attack_held = t % 12 < 3;
            }
            Aim::Chest(_) => {
                if long > 300 {
                    give_up(a, "it didn't open");
                    return true;
                }
                a.doing = "playtest: opening a chest".into();
                input.square = t % 15 == 0;
                if t % 15 != 0 {
                    creep(self, input);
                }
            }
            Aim::Clear(id) => a.doing = format!("playtest: waiting for spawner {id}'s enemies"),
            Aim::Reach(id) => {
                bot.visited.insert(id);
                a.doing = "playtest: there".into();
            }
            Aim::At(_) => a.doing = "playtest: there".into(),
            Aim::Pickup(_) => {
                // Touching takes an item; one a little above, a jump.
                a.doing = "playtest: at the item".into();
                input.jump = long % 60 == 30;
            }
        }
        true
    }

    /// The targets a need of the plan stands for here (several enemies for a spawner's wave; none when it isn't here).
    fn bot_targets(&self, n: &Need) -> Vec<Target> {
        let foe = |h: u64| self.characters.iter().any(|c| c.id == h && Self::autopilot_foe(c));
        match n {
            Need::Talk(id) => self.added_handle(*id).map(|_| Target::Want(Aim::Talk(*id))).into_iter().collect(),
            Need::TalkTown(name) => self.characters.iter().filter(|c| c.pack == self.world.pack && !c.inactive && c.name == *name).take(1).map(|c| Target::Want(Aim::Town(c.id))).collect(),
            Need::Pickup(id) => vec![Target::Want(Aim::Pickup(*id))],
            Need::Area(id) => vec![Target::Want(Aim::Area(*id))],
            Need::Press(id) => vec![Target::Want(Aim::Press(*id))],
            Need::Hit(id) => vec![Target::Want(Aim::Hit(*id))],
            Need::Defeat(id) => match self.added_handle(*id) {
                Some(h) if foe(h) => vec![Target::Enemy(h)],
                Some(_) => vec![Target::Want(Aim::Defeat(*id))],
                None => Vec::new(),
            },
            Need::Clear(id) => {
                let live: Vec<Target> = self.world.spawn_runs.get(id).map(|r| r.live.iter().copied().filter(|&h| foe(h)).map(Target::Enemy).collect()).unwrap_or_default();
                if live.is_empty() { vec![Target::Want(Aim::Clear(*id))] } else { live }
            }
            Need::Chest(id) => vec![Target::Want(Aim::Chest(*id))],
            Need::Break(id) => vec![Target::Want(Aim::Break(*id))],
            // (An item is reached by picking it up.)
            Need::Reach(id) if self.world.added.get(id).is_some_and(|x| matches!(x.thing, Thing::Item { .. })) => vec![Target::Want(Aim::Pickup(*id))],
            Need::Reach(id) => vec![Target::Want(Aim::Reach(*id))],
        }
    }

    /// Whether the step of the way given it is on is done: a talk once there has been another talk with that one since
    /// the step came up; the rest as `bot_need_done`.
    fn bot_given_done(&self, bot: &Bot, n: &Need) -> bool {
        match n {
            Need::Talk(id) => bot.talk_counts.get(id).copied().unwrap_or(0) > bot.given_base,
            Need::TalkTown(name) => bot.town_counts.get(name).copied().unwrap_or(0) > bot.given_base,
            _ => self.bot_need_done(bot, n),
        }
    }

    /// The way given it (part 73's solver, `--level-playtest --solve`): on past each step done, a line for each.
    fn bot_given_on(&self, bot: &mut Bot, t: u64, hero: [f32; 3]) {
        let Some(steps) = bot.given.clone() else { return };
        while let Some(n) = steps.get(bot.given_at) {
            if !self.bot_given_done(bot, n) {
                break;
            }
            bot.log(t, hero, json!({"did": "way", "step": bot.given_at + 1, "need": n.key()}));
            bot.given_at += 1;
            bot.given_base = match steps.get(bot.given_at) {
                Some(Need::Talk(id)) => bot.talk_counts.get(id).copied().unwrap_or(0),
                Some(Need::TalkTown(name)) => bot.town_counts.get(name).copied().unwrap_or(0),
                _ => 0,
            };
            bot.planned_at = 0;
        }
    }

    /// Whether a need is done as the game stands (a way's steps and the bot's own wants).
    fn bot_need_done(&self, bot: &Bot, n: &Need) -> bool {
        let seen = Seen { play: self };
        use pb::View;
        match n {
            Need::Talk(id) => bot.talked.contains(id),
            Need::TalkTown(name) => self.characters.iter().any(|c| c.name == *name && bot.town_talked.contains(&c.id)),
            Need::Pickup(id) | Need::Defeat(id) => !seen.present(*id),
            Need::Area(id) | Need::Press(id) | Need::Hit(id) | Need::Reach(id) => bot.visited.contains(id),
            Need::Clear(id) => seen.cleared(*id),
            Need::Chest(id) => seen.chest_open(*id),
            Need::Break(id) => seen.broken(*id),
        }
    }

    /// The added characters the `talks` goal still wants talked to (not enemies), and the townsfolk its conversations
    /// name.
    fn bot_talks_left(&self, bot: &Bot) -> Vec<Target> {
        let mut out = Vec::new();
        for (&id, p) in &bot.edits.pieces {
            match p {
                Piece::Added(x) if matches!(x.thing, Thing::Character { .. }) && !bot.talked.contains(&id) => {
                    if let Some(h) = self.added_handle(id) {
                        if self.characters.iter().any(|c| c.id == h && !c.inactive && !Self::has_fallen(c) && !Self::autopilot_foe(c)) {
                            out.push(Target::Want(Aim::Talk(id)));
                        }
                    }
                }
                Piece::Talk(t) => {
                    if let TalkWho::Town(name) = &t.who {
                        if let Some(c) = self.characters.iter().find(|c| c.pack == self.world.pack && !c.inactive && c.name == *name) {
                            if !bot.town_talked.contains(&c.id) && !out.contains(&Target::Want(Aim::Town(c.id))) {
                                out.push(Target::Want(Aim::Town(c.id)));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Whether a goal is met now.
    fn bot_goal_met(&self, bot: &Bot, g: &Goal) -> bool {
        let seen = Seen { play: self };
        use pb::View;
        let hero = self.player.loco.position();
        let near = |p: [f32; 3]| (p[0] - hero[0]).hypot(p[2] - hero[2]) < pb::REACHED.0 && (p[1] - hero[1]).abs() < pb::REACHED.1;
        match g {
            Goal::Quest(q) => pb::quest_name(&bot.edits, q).is_some_and(|n| self.progress.quest(&n) == QuestIs::Done),
            Goal::Reach(Spot::Piece(id)) => self.bot_point(Aim::Reach(*id)).is_some_and(near),
            Goal::Reach(Spot::At(p)) => near(*p),
            Goal::Fight(id) => match bot.edits.pieces.get(id) {
                Some(Piece::Spawner(_)) => seen.cleared(*id),
                _ => matches!(self.added_here.get(&(self.world.pack, *id)), Some(AddedState::Gone(..))) || self.progress.dead.contains(&(self.memory_pack(self.world.pack), *id)) || (self.added_handle(*id).is_some() && !seen.present(*id)),
            },
            Goal::Chests => bot.edits.pieces.iter().all(|(&id, p)| !matches!(p, Piece::Chest(_)) || seen.chest_open(id)),
            Goal::Items => bot.edits.pieces.iter().all(|(&id, p)| match p {
                Piece::Added(x) if matches!(x.thing, Thing::Item { .. }) && x.sale.is_none() => !matches!(self.added_here.get(&(self.world.pack, id)), Some(AddedState::Here(..) | AddedState::Waiting(..))),
                _ => true,
            }),
            Goal::Talks => self.bot_talks_left(bot).is_empty(),
        }
    }

    /// What the bot may go for now: the first goal not reached that has anything to go for.
    fn bot_plan(&self, a: &Autopilot, bot: &mut Bot) {
        let seen = Seen { play: self };
        use pb::View;
        let mut notes = Vec::new();
        // Given up on for now (no route, blocked, nothing happening).
        let skipped = |t: &Target| a.skip.get(&(self.world.pack, *t)).is_some_and(|&until| self.ticks < until);
        let (mut chosen, mut first) = (None, None);
        for (g, reached) in &bot.goals {
            if reached.is_some() {
                continue;
            }
            let mut wants: Vec<(Target, String)> = Vec::new();
            let goal = pb::goal_words(g);
            let mut add = |need: &Need, why: String| {
                for t in self.bot_targets(need) {
                    if !wants.iter().any(|w| w.0 == t) {
                        wants.push((t, format!("{} ({why})", need.words(&bot.edits))));
                    }
                }
            };
            match g {
                Goal::Quest(q) => {
                    let name = pb::quest_name(&bot.edits, q).unwrap_or_default();
                    let plan = match &bot.given {
                        Some(steps) => pb::Plan::given(&steps[bot.given_at.min(steps.len())..], |n| self.bot_given_done(bot, n)),
                        None => pb::quest_plan(&bot.edits, &name, &seen),
                    };
                    // (A place it has stood at, a step's marker, isn't gone to again: standing there didn't move it on.)
                    for w in plan.wants.iter().filter(|w| !matches!(w.need, Need::Reach(id) if bot.visited.contains(&id))) {
                        add(&w.need, w.why.clone());
                    }
                    if !plan.note.is_empty() {
                        notes.push(plan.note.clone());
                    }
                }
                Goal::Reach(Spot::Piece(id)) => add(&Need::Reach(*id), format!("the goal `{goal}`")),
                Goal::Reach(Spot::At(p)) => {
                    let t = Target::Want(Aim::At(p.map(|v| (v * 10.0).round() as i32)));
                    wants.push((t, format!("go to {} {} {} (the goal `{goal}`)", p[0], p[1], p[2])));
                }
                Goal::Fight(id) => {
                    let need = if matches!(bot.edits.pieces.get(id), Some(Piece::Spawner(_))) { Need::Clear(*id) } else { Need::Defeat(*id) };
                    add(&need, format!("the goal `{goal}`"));
                }
                Goal::Chests => {
                    for (&id, p) in &bot.edits.pieces {
                        if matches!(p, Piece::Chest(_)) && !seen.chest_open(id) {
                            add(&Need::Chest(id), format!("the goal `{goal}`"));
                        }
                    }
                }
                Goal::Items => {
                    for (&id, p) in &bot.edits.pieces {
                        if matches!(p, Piece::Added(x) if matches!(x.thing, Thing::Item { .. }) && x.sale.is_none()) && seen.present(id) {
                            add(&Need::Pickup(id), format!("the goal `{goal}`"));
                        }
                    }
                }
                Goal::Talks => {
                    for t in self.bot_talks_left(bot) {
                        let words = match t {
                            Target::Want(Aim::Talk(id)) => Need::Talk(id).words(&bot.edits),
                            Target::Want(Aim::Town(h)) => format!("talk to {}", self.characters.iter().find(|c| c.id == h).map_or("someone", |c| c.name.as_str())),
                            _ => String::new(),
                        };
                        wants.push((t, format!("{words} (the goal `{goal}`)")));
                    }
                }
            }
            // The first goal with something to go for that it hasn't given up on; while one has nothing (a quest
            // waiting, all of it given up on for now), the next.
            if wants.iter().any(|w| !skipped(&w.0)) {
                chosen = Some(wants);
                break;
            }
            if first.is_none() && !wants.is_empty() {
                first = Some(wants);
            }
        }
        bot.wants = chosen.or(first).unwrap_or_default();
        bot.note = notes.join("; ");
    }

    /// How far the run has come (a goal, a quest's step, an item, a chest, an event run, an enemy down, a value).
    fn bot_mark(&self, bot: &Bot) -> u64 {
        let p = &self.progress;
        let items: u64 = self.state.items.values().map(|&n| n as u64).sum();
        let steps: u64 = p.quests.iter().map(|q| q.step as u64 * 3 + u64::from(q.done) * 7).sum();
        let values: u64 = p.values.values().map(|v| v.unsigned_abs() as u64).sum();
        let spawns: u64 = self.world.spawn_runs.values().map(|r| r.wave as u64 * 50 + r.made as u64 * 5 + u64::from(r.done) * 11).sum();
        let goals = bot.goals.iter().filter(|g| g.1.is_some()).count() as u64;
        goals * 100_000 + steps * 1000 + items * 13 + values * 17 + (p.ran.len() + p.dead.len() + p.taken.len()) as u64 * 19 + spawns + self.chest_open.len() as u64 * 23 + bot.talked.len() as u64 * 29 + self.state.neopoints.unsigned_abs() as u64
    }

    /// Each tick after the autopilot's: what it did, the goals met, the plan again, and whether it is stuck.
    pub(super) fn bot_watch(&mut self, a: &mut Autopilot) {
        let Some(mut bot) = a.bot.take() else { return };
        if bot.over.is_none() {
            self.bot_watch_on(a, &mut bot);
        }
        a.bot = Some(bot);
    }

    fn bot_watch_on(&mut self, a: &mut Autopilot, bot: &mut Bot) {
        let t = self.ticks;
        let hero = self.player.loco.position();
        let here = self.edit_pack();
        if bot.started.is_none() {
            bot.started = Some(t);
            bot.held = self.state.items.iter().map(|(&k, &v)| (k, v)).collect();
            bot.steps = self.progress.quests.iter().map(|q| (q.name.clone(), (q.step, q.done))).collect();
            bot.opened = self.world.user_chests.keys().copied().filter(|&id| self.chest_opened(self.world.pack, id)).collect();
            bot.pack_was = here;
            bot.last_progress = t;
            bot.mark = self.bot_mark(bot);
            self.bot_plan(a, bot);
            bot.planned_at = t;
        }
        self.bot_given_on(bot, t, hero);
        // Through a door to another world.
        if here != bot.pack_was {
            let from = bot.pack_was;
            bot.log(t, hero, json!({"did": "door", "from": from, "to": here}));
            bot.pack_was = here;
        }
        // A blow landed on the enemy it fights: the fight is getting somewhere (the autopilot gives up on a fight that
        // gets no nearer).
        if let Target::Enemy(h) = a.target {
            let hp = self.characters.iter().find(|c| c.id == h).map_or(0, |c| c.hp);
            if bot.foe_hp.is_some_and(|(k, was)| k == h && hp < was) {
                a.progress_at = t;
                a.jumps = 0;
            }
            bot.foe_hp = Some((h, hp));
        }
        // A new target (an enemy, or something its goals want).
        if a.target != bot.logged && a.target != Target::None {
            match a.target {
                Target::Want(aim) => {
                    let why = bot.wants.iter().find(|w| w.0 == a.target).map_or(String::new(), |w| w.1.clone());
                    let at = self.bot_point(aim).unwrap_or(hero);
                    bot.log(t, hero, json!({"did": "target", "want": why, "to": place(at)}));
                    bot.logged = a.target;
                }
                Target::Enemy(h) => {
                    let name = self.characters.iter().find(|c| c.id == h).map_or("an enemy".to_string(), |c| c.name.clone());
                    bot.fights += 1;
                    bot.log(t, hero, json!({"did": "fight", "enemy": name}));
                    bot.logged = a.target;
                }
                _ => {}
            }
        }
        // A conversation of the level's, or the game's own lines. (Its partner is a character's id: an added item's
        // token, numbered apart, can be the same number, so only added characters are looked at.)
        let talk = self.talk_run.as_ref().map(|r| (r.talk, r.partner));
        if talk.map(|x| x.0) != bot.talk_was {
            if let Some((id, partner)) = talk {
                let added = partner.and_then(|h| self.added_here.iter().find(|(k, s)| k.0 == self.world.pack && matches!(s, AddedState::Here(Thing::Character { .. }, x, _) if *x == h)).map(|(k, _)| k.1));
                let name = partner.and_then(|h| self.characters.iter().find(|c| c.id == h)).map(|c| c.name.clone());
                if let Some(c) = added {
                    bot.talked.insert(c);
                    *bot.talk_counts.entry(c).or_default() += 1;
                }
                if let Some(h) = partner {
                    bot.town_talked.insert(h);
                }
                if let Some(n) = name.as_ref().filter(|_| added.is_none()) {
                    *bot.town_counts.entry(n.clone()).or_default() += 1;
                }
                bot.talks += 1;
                bot.log(t, hero, json!({"did": "talk", "talk": id, "with": name, "character": added}));
            }
            bot.talk_was = talk.map(|x| x.0);
        }
        let partner = if self.textbox.open { self.talk_partner.clone() } else { None };
        if partner != bot.partner_was {
            if let (Some(name), None) = (&partner, talk) {
                *bot.town_counts.entry(name.clone()).or_default() += 1;
                bot.talks += 1;
                bot.log(t, hero, json!({"did": "talk", "with": name}));
            }
            bot.partner_was = partner;
        }
        // A box open while talking to what it went for counts as that talk.
        if self.textbox.open {
            match a.target {
                Target::Want(Aim::Talk(id)) => {
                    bot.talked.insert(id);
                }
                Target::Want(Aim::Town(h)) => {
                    bot.town_talked.insert(h);
                }
                _ => {}
            }
        }
        // Items picked up (or given).
        let held: BTreeMap<u16, u32> = self.state.items.iter().map(|(&k, &v)| (k, v)).collect();
        if held != bot.held {
            for (&id, &n) in &held {
                let was = bot.held.get(&id).copied().unwrap_or(0);
                if n > was {
                    bot.pickups += 1;
                    let label = self.item_label(id);
                    bot.log(t, hero, json!({"did": "pickup", "item": id, "name": label, "count": n - was}));
                }
            }
            bot.held = held;
        }
        // Quests' steps.
        let quests: Vec<(String, u32, bool)> = self.progress.quests.iter().map(|q| (q.name.clone(), q.step, q.done)).collect();
        for (name, step, done) in quests {
            if bot.steps.get(&name) != Some(&(step, done)) {
                bot.log(t, hero, json!({"did": "quest", "quest": name, "step": step, "done": done}));
                bot.steps.insert(name, (step, done));
            }
        }
        // Chests opened.
        let opened: Vec<u32> = self.world.user_chests.keys().copied().filter(|&id| self.chest_opened(self.world.pack, id) && !bot.opened.contains(&id)).collect();
        for id in opened {
            bot.log(t, hero, json!({"did": "chest", "chest": id}));
            bot.opened.insert(id);
        }
        // Down.
        let down = self.death.page.is_some() || self.player.hero_hp <= 0;
        if down && !bot.was_down {
            bot.deaths += 1;
            bot.log(t, hero, json!({"did": "died"}));
            let v = json!({"stuck": "dead", "why": format!("the hero fell (fall {} of at most {MOST_DEATHS}; a game over ends the run) while it was {}", bot.deaths, a.doing), "at": place(hero), "tick": t, "seconds": bot.seconds(t), "goal": bot.goal_now()});
            bot.stuck.push(v);
            if bot.deaths >= MOST_DEATHS {
                return self.bot_end(a, bot, "dead");
            }
        }
        bot.was_down = down;
        // The game-over page: Continue tears the world down (or goes back to a save), so the run ends here.
        if self.death.page.is_some() {
            return self.bot_end(a, bot, "dead");
        }
        // Given up: no route, blocked on the way, or nothing to say.
        if let Some((target, why)) = a.gave_up.take() {
            let what = match target {
                Target::Want(aim) => bot.wants.iter().find(|w| w.0 == target).map_or_else(|| self.bot_describe(aim, 0.0), |w| w.1.clone()),
                Target::Enemy(_) => "an enemy".to_string(),
                _ => String::new(),
            };
            match (target, why) {
                (Target::Want(Aim::Talk(id)), "nothing to say") => {
                    bot.talked.insert(id);
                    bot.log(t, hero, json!({"did": "talk", "character": id, "with": null, "note": "nothing to say"}));
                }
                (Target::Want(Aim::Town(h)), "nothing to say") => {
                    bot.town_talked.insert(h);
                }
                // An enemy that got away is gone after again soon (the fight goes on); not a place it is stuck.
                (Target::Enemy(_), _) => {
                    a.skip.insert((self.world.pack, target), t + 300);
                }
                (Target::Want(_), _) => {
                    // Once for each thing and reason (it tries again later, and may give up again).
                    let reason = if why == "no route" { "no route" } else { "blocked" };
                    if bot.stuck_seen.insert(format!("{reason} {what}")) {
                        let to = match target {
                            Target::Want(aim) => self.bot_point(aim),
                            Target::Enemy(h) => self.characters.iter().find(|c| c.id == h).map(|c| c.position),
                            _ => None,
                        };
                        let v = json!({"stuck": reason, "why": format!("{why}: {what}"), "at": place(hero), "to": to.map(place), "tick": t, "seconds": bot.seconds(t), "goal": bot.goal_now()});
                        bot.stuck.push(v);
                    }
                }
                _ => {}
            }
        }
        // Goals met.
        let mut met = Vec::new();
        for k in 0..bot.goals.len() {
            if bot.goals[k].1.is_none() && self.bot_goal_met(bot, &bot.goals[k].0) {
                met.push(k);
            }
        }
        for k in met {
            bot.goals[k].1 = Some(t);
            let words = pb::goal_words(&bot.goals[k].0);
            bot.log(t, hero, json!({"did": "goal", "goal": words}));
        }
        if bot.goals.iter().all(|g| g.1.is_some()) {
            return self.bot_end(a, bot, "all goals reached");
        }
        // Progress, and the plan again (every half second, and at once after progress).
        let mark = self.bot_mark(bot);
        if mark != bot.mark {
            bot.mark = mark;
            bot.last_progress = t;
            bot.same_spots = 0;
        }
        if bot.last_progress == t || t >= bot.planned_at + 30 {
            self.bot_plan(a, bot);
            bot.planned_at = t;
        }
        // Stuck: the same spot too long, nothing to go for, no progress at all.
        let busy = self.textbox.open || self.held || self.cut.is_some() || self.job_pack().is_some() || self.death.page.is_some() || self.talk_run.is_some();
        match bot.anchor {
            _ if busy => bot.anchor = None,
            Some((p, since)) if (p[0] - hero[0]).hypot(p[2] - hero[2]) < 3.0 && (p[1] - hero[1]).abs() < 3.0 && bot.last_progress <= since => {
                if t > since + SAME_SPOT {
                    bot.same_spots += 1;
                    let v = json!({"stuck": "same spot", "why": format!("it stayed within 3 of here for {} s with no progress while it was {}", SAME_SPOT / 60, a.doing), "at": place(hero), "tick": t, "seconds": bot.seconds(t), "goal": bot.goal_now()});
                    bot.stuck.push(v);
                    bot.anchor = Some((hero, t));
                    if bot.same_spots >= MOST_SAME {
                        return self.bot_end(a, bot, "stuck");
                    }
                    // Try something else: what it was doing set aside for a minute.
                    if a.target != Target::None {
                        a.skip.insert((self.world.pack, a.target), t + 3600);
                        a.target = Target::None;
                    }
                }
            }
            _ => bot.anchor = Some((hero, t)),
        }
        if a.target == Target::None && !busy {
            let since = *bot.idle_since.get_or_insert(t);
            if t > since + IDLE {
                let goal = bot.goal_now().unwrap_or_default();
                let (reason, why) = if bot.wants.is_empty() {
                    ("nothing to do", if bot.note.is_empty() { format!("nothing the bot can go for toward `{goal}`") } else { bot.note.clone() })
                } else {
                    let left: Vec<&str> = bot.wants.iter().map(|w| w.1.as_str()).collect();
                    ("no route", format!("it gave up on everything it could go for: {}", left.join("; ")))
                };
                let v = json!({"stuck": reason, "why": why, "at": place(hero), "tick": t, "seconds": bot.seconds(t), "goal": bot.goal_now()});
                bot.stuck.push(v);
                return self.bot_end(a, bot, "stuck");
            }
        } else {
            bot.idle_since = None;
        }
        if t > bot.last_progress + NO_PROGRESS {
            let v = json!({"stuck": "no progress", "why": format!("nothing moved on for {} minutes while it was {}", NO_PROGRESS / 3600, a.doing), "at": place(hero), "tick": t, "seconds": bot.seconds(t), "goal": bot.goal_now()});
            bot.stuck.push(v);
            self.bot_end(a, bot, "stuck");
        }
    }

    fn bot_end(&self, a: &mut Autopilot, bot: &mut Bot, why: &str) {
        bot.over = Some(why.to_string());
        bot.ended_at = self.ticks;
        a.target = Target::None;
        a.route.clear();
        a.doing = format!("playtest over: {why}");
    }
}
