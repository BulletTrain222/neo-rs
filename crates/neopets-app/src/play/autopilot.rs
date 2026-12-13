//! The autopilot (this build's test tool, not part of the game): it plays the current world the
//! way a simple player would, so a long run can be watched in the window (F7 or `--autoplay`)
//! or traced headless (NEOPETS_TRACE_AUTO). Each tick it answers boxes and prompts, drinks a
//! potion when hurt, and otherwise works toward one target, chosen in this order: a hostile
//! common enemy close by (fought with `fight_rules`), a world item lying about, a townsperson
//! it has not talked to, a place of the world (an entry record) it has not been near, and last
//! a door it has not used; on the farm, Whinnies not yet penned come before places. It walks by
//! the route search over the ground (`route_avoiding`); when it stops making progress it backs
//! off sideways, remembers the blocked step so later routes go round it, jumps, and gives up on
//! a target it cannot reach. A place counts as seen once the hero passes within 6 of it.
//! Nothing here reads anything a player could not see on screen except to choose a target and
//! a route.
//!
//! In local co-op (split screen) it plays every other player too while it plays player 1 (the
//! user's request). F7 steps through every player, then players 2 to 4 only (player 1 is the
//! player's own, the companions keeping beside it), then off; in single player it is on and
//! off. Each other player has its own memory and plays as a helper (the user's request: they
//! all walked the same way and went for the same things). Each autoplay player claims what it
//! goes for, and a later one (player 1, then players 2, 3 and 4) leaves an enemy, an item, a
//! place or a Whinny an earlier one claimed (it joins a fight only close by). A helper stays
//! within its leash of player 1 (`Play::helper_leash`), stands beside a fallen teammate (the
//! Revive rule), herds a Whinny of its own, and otherwise explores the places it has not seen
//! in its own sector round player 1 (the sectors share the circle), or keeps a post 7 to 14
//! out in that sector, moved every 8 s. It takes no doors, prompts or talks: player 1 leads.
use super::*;
use std::collections::{HashMap, HashSet};

mod playbot;

/// What the autopilot is working toward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Target {
    #[default]
    None,
    Enemy(u64),
    Item(usize),
    Talk(u64),
    Place(usize),
    /// A script trigger volume's middle (a pump, a chest, a gate: where a prompt comes up).
    Spot(usize),
    Door(usize),
    /// Herding: get behind the nearest Whinny that is not penned.
    Herd,
    /// The overworld: walk on into a neighbouring area not loaded yet (the route found when
    /// chosen).
    Onward,
    /// A co-op companion: keep beside player 1 (held in `others` at this index while the
    /// companion is swapped in).
    Follow(usize),
    /// A co-op helper: stand beside the fallen teammate at this `others` index.
    Revive(usize),
    /// A co-op helper: its post in its own sector round player 1 (`Autopilot::post`).
    Post,
    /// An Act 1 boss (Juppie, the Ixi Chieftain, Gnarfas), fought by its own plan
    /// (`boss_plan`; docs/AUTOPLAY.md phase 3).
    Boss(u64),
    /// The player bot's (part 75, `playbot`): something its goals want.
    Want(playbot::Aim),
}

/// The autopilot's memory.
#[derive(Clone, Debug, Default)]
pub struct Autopilot {
    /// One line for the screen: what it is doing now.
    pub doing: String,
    target: Target,
    route: Vec<[f32; 2]>,
    chosen_at: u64,
    /// The last tick the hero got 1.0 nearer the next waypoint, and that distance.
    progress_at: u64,
    best: f32,
    jumps: u32,
    /// Targets given up on, by world.
    /// Targets given up on, by world, until a tick (a minute on).
    skip: HashMap<(u32, Target), u64>,
    /// Townsfolk talked to, by world and name, with the story-flag count at that talk: a talk
    /// is due again once the story has moved on. Places, spots and doors visited, by world.
    talked: HashMap<(u32, String), usize>,
    places: HashSet<(u32, usize)>,
    /// Spots visited, with the progress mark (`progress_mark`) at that visit: a spot is due
    /// again once the story or the inventory has changed (the pump once the bucket is held).
    spots: HashMap<(u32, usize), usize>,
    /// The tick each door was last used (or arrived by).
    doors: HashMap<(u32, usize), u64>,
    /// Route lattice cells found blocked, by world.
    blocked: HashMap<u32, HashSet<(i32, i32)>>,
    /// Ticks at a Talk prompt with no conversation opening yet.
    talk_wait: u32,
    /// A sideways back-off in progress: until this tick, with this stick.
    backoff: Option<(u64, (f32, f32))>,
    /// The end point of the route chosen for `Onward`, and the worlds where none was found.
    onward: Option<[f32; 3]>,
    no_onward: HashSet<u32>,
    onward_rest: u64,
    /// The last tick this world's places and spots were forgotten.
    refreshed: u64,
    /// Targets in a row with no route from here (the hero may stand on something the route
    /// search does not see): five start a short wander.
    no_route: u32,
    /// Prompts pressed, by world, prompt label and spot (the hero's 4-unit cell), with the
    /// progress mark then: the same prompt there is pressed again only after progress.
    pressed: HashMap<(u32, u16, i32, i32), usize>,
    pack: u32,
    /// The co-op seat it plays (`others` index), None for player 1's.
    seat: Option<usize>,
    /// The tick it began hanging from a ledge or a hang point (let go after a while).
    hanging_since: Option<u64>,
    /// Wanders started for want of a route (each goes toward another open point).
    wanders: u32,
    /// The watchdog's last start-afresh tick.
    watchdog_at: u64,
    /// Herding's stuck test: where the hero stood and when (it is stuck only when it has not
    /// moved, the point behind the Whinny moving with it).
    herd_still: Option<([f32; 3], u64)>,
    /// Co-op: what the autoplay players before it (player 1, then the lower seats) went for
    /// (enemies, items, places) and the Whinnies they herd, set before each tick.
    claimed: Vec<Target>,
    claimed_whinnies: Vec<u64>,
    /// The Whinny it herds (its claim).
    herd_id: Option<u64>,
    /// A helper's post: the point now, and its offset from player 1 (angle, distance) until a
    /// tick.
    post: Option<[f32; 3]>,
    post_offset: Option<(f32, f32, u64)>,
    /// A boss's attack seen last tick, and the tick its opening after an attack ends.
    boss_was_attacking: bool,
    boss_open_until: u64,
    /// How far Juppie's head reaches from its root in a slam (measured in the slams seen; 0
    /// until one is).
    juppie_reach: f32,
    /// The tick it arrived in this world (it waits 2 s there before moving).
    arrived_at: u64,
    /// A drink being tried: since when, and the health then; and the tick it may try again
    /// after giving up.
    drink_since: Option<(u64, i32)>,
    drink_rest_until: u64,
    /// The run's yardstick (player 1's autopilot only).
    report: Report,
    /// Counts for the summary.
    pub fights: u32,
    pub items: u32,
    pub talks: u32,
    pub worlds: Vec<u32>,
    /// The player bot (part 75): goals given, it goes for what they want instead of exploring.
    bot: Option<Box<playbot::Bot>>,
    /// A target given up on this tick, and why (for the bot's log).
    gave_up: Option<(Target, &'static str)>,
}

/// The yardstick of an autoplay run (docs/AUTOPLAY.md, phase 0): how far it got in the story
/// goals (`neopets_sim::autogoal`), the longest stretch with no progress, and where its time went.
#[derive(Clone, Debug, Default)]
struct Report {
    /// The first tick measured.
    started: Option<u64>,
    /// Each new furthest goal, with the tick it was met.
    reached: Vec<(u16, u64)>,
    best_goal: u16,
    best_mark: usize,
    worlds: usize,
    /// The last tick with progress (a goal, a new flag or item, a new world), and the longest
    /// stretch without (ticks, from tick).
    last_progress: u64,
    longest_gap: (u64, u64),
    /// Ticks stuck (backing off or giving up), with no route, holding a block, with nothing left
    /// to do.
    stuck: u64,
    no_route: u64,
    block: u64,
    idle: u64,
    deaths: u32,
    was_down: bool,
    /// The watchdog's starts afresh: the tick and the pack.
    watchdogs: Vec<(u64, u32)>,
}

/// Three minutes with no progress start the autopilot afresh where it is.
const WATCHDOG: u64 = 3 * 60 * 60;

impl Play {
    /// One tick of the yardstick, after the autopilot's tick.
    fn autopilot_measure(&self, a: &mut Autopilot) {
        let t = self.ticks;
        let goal = neopets_sim::autogoal::furthest(&self.state, self.world.pack).map_or(0, |g| g.n);
        let mark = self.progress_mark();
        let r = &mut a.report;
        if r.started.is_none() {
            r.started = Some(t);
            r.last_progress = t;
            (r.best_goal, r.best_mark, r.worlds) = (goal, mark, a.worlds.len());
        }
        let mut progress = false;
        if goal > r.best_goal {
            r.best_goal = goal;
            r.reached.push((goal, t));
            progress = true;
        }
        if mark > r.best_mark {
            r.best_mark = mark;
            progress = true;
        }
        if a.worlds.len() > r.worlds {
            r.worlds = a.worlds.len();
            progress = true;
        }
        if progress {
            r.last_progress = t;
        }
        let gap = t.saturating_sub(r.last_progress);
        if gap > r.longest_gap.0 {
            r.longest_gap = (gap, r.last_progress);
        }
        let doing = a.doing.as_str();
        if doing.starts_with("stuck") {
            r.stuck += 1;
        } else if doing.starts_with("no route") || doing.starts_with("no way") {
            r.no_route += 1;
        } else if doing.starts_with("nothing left") || doing.starts_with("seen everything") {
            r.idle += 1;
        }
        if self.player.loco.state == neopets_sim::hero::BLOCK {
            r.block += 1;
        }
        let down = self.death.page.is_some() || self.player.hero_hp <= 0;
        if down && !r.was_down {
            r.deaths += 1;
        }
        r.was_down = down;
    }

    /// The yardstick's line (player 1's autopilot), for the trace and the log.
    pub fn autopilot_report(&self) -> Option<String> {
        let a = self.autopilot.as_ref()?;
        let r = &a.report;
        let s = |ticks: u64| ticks as f32 / 60.0;
        let furthest = neopets_sim::autogoal::ACT1.get((r.best_goal as usize).wrapping_sub(1)).map_or("none".to_string(), |g| format!("{} ({})", g.n, g.what));
        let next = neopets_sim::autogoal::next(&self.state, self.world.pack).map_or("none".to_string(), |g| format!("{} ({})", g.n, g.what));
        let reached: Vec<String> = r.reached.iter().map(|(n, t)| format!("{n}@{:.0}s", s(t - r.started.unwrap_or(0)))).collect();
        let dogs: Vec<String> = r.watchdogs.iter().map(|(t, p)| format!("{:.0}s in {p}", s(t - r.started.unwrap_or(0)))).collect();
        Some(format!(
            "AUTOREPORT tick {}: furthest goal {furthest} of 99, next {next} | reached {} | longest without progress {:.0} s (from tick {}) | stuck {:.0} s, no route {:.0} s, holding a block {:.0} s, nothing to do {:.0} s | deaths {} | worlds {} | watchdog {} [{}]",
            self.ticks,
            reached.join(" "),
            s(r.longest_gap.0),
            r.longest_gap.1,
            s(r.stuck),
            s(r.no_route),
            s(r.block),
            s(r.idle),
            r.deaths,
            a.worlds.len(),
            dogs.len(),
            dogs.join(", ")
        ))
    }

    /// F7: the autopilot on or off. In local co-op on one PC it steps: every player, then
    /// players 2 to 4 only (you play player 1), then off.
    pub fn toggle_autopilot(&mut self) {
        let coop = self.coop_local();
        // (Players 2 to 4 only is left behind once local co-op has stopped: F7 starts again.)
        (self.autopilot, self.autoplay_helpers) = match (self.autopilot.take(), self.autoplay_helpers && coop) {
            (Some(_), _) if coop => (None, true),
            (Some(_), _) | (None, true) => (None, false),
            (None, false) => (Some(Autopilot { doing: "starting".into(), ..Default::default() }), false),
        };
    }

    /// Local co-op on one PC: other players here, none of them online.
    fn coop_local(&self) -> bool {
        !self.others.is_empty() && !self.coop_remote && !self.net_follow
    }

    /// Which players the autopilot plays now, for the log: "off", "on", "every player" or
    /// "players 2 to 4".
    pub fn autoplay_mode(&self) -> &'static str {
        match (self.autopilot.is_some(), self.autoplay_helpers) {
            (true, _) if self.coop_local() => "every player",
            (true, _) => "on",
            (false, true) => "players 2 to 4 (you play player 1)",
            (false, false) => "off",
        }
    }

    /// Local co-op: the autopilot's input for each other player while it plays player 1, each
    /// with that player swapped in (its hero, HUD, panels and captions) and its own memory; its
    /// panel presses go to that player's D-pad. On with player 1's, or alone (F7's players 2
    /// to 4 only).
    pub fn coop_autopilot(&mut self, inputs: &mut [(HeroInput, CameraPad)]) {
        let on = self.autopilot.is_some() || self.autoplay_helpers;
        for i in 0..self.others.len().min(inputs.len()) {
            if !on {
                self.others[i].autopilot = None;
                continue;
            }
            let mut a = self.others[i].autopilot.take().unwrap_or_else(|| Autopilot { doing: "starting".into(), seat: Some(i), ..Default::default() });
            (a.claimed, a.claimed_whinnies) = self.autopilot_claims(Some(i));
            self.swap_coop_hud(i, true);
            // Its own weapon and shield for the fight rules (the hero index is its own now).
            let who = self.hero_index.min(1);
            let gear = (self.weapon, self.shield);
            (self.weapon, self.shield) = (self.equipment.entries[0][who], self.equipment.entries[1][who]);
            let latch = std::mem::take(&mut self.panel_latch);
            self.autopilot_tick(&mut a, &mut inputs[i].0);
            let mine = std::mem::replace(&mut self.panel_latch, latch);
            (self.weapon, self.shield) = gear;
            self.swap_coop_hud(i, false);
            let d = &mut self.others[i].dpad;
            (d.up, d.left, d.right, d.down, d.triangle) = (d.up | mine.up, d.left | mine.left, d.right | mine.right, d.down | mine.down, d.triangle | mine.triangle);
            self.others[i].autopilot = Some(a);
        }
    }

    /// What the autoplay players before `seat` claimed (player 1's for every helper, then the
    /// lower seats'; none for player 1's own, `seat` None): the enemies, items, places and spots
    /// they go for and the Whinnies they herd. With player 1 played by hand, the Whinny nearest
    /// player 1 within 15 is its. Read before the seat is swapped in.
    fn autopilot_claims(&self, seat: Option<usize>) -> (Vec<Target>, Vec<u64>) {
        let Some(seat) = seat else { return (Vec::new(), Vec::new()) };
        let before = std::iter::once(self.autopilot.as_ref()).chain(self.others.iter().take(seat).map(|o| o.autopilot.as_ref())).flatten();
        let mut targets = Vec::new();
        let mut whinnies = Vec::new();
        for a in before {
            if matches!(a.target, Target::Enemy(_) | Target::Item(_) | Target::Place(_) | Target::Spot(_)) {
                targets.push(a.target);
            }
            whinnies.extend(a.herd_id);
        }
        if self.autopilot.is_none() {
            let p = self.player.loco.position();
            if let Some((id, w, _)) = self.herd_target_skipping(&[]) {
                if (w[0] - p[0]).hypot(w[2] - p[2]) < 15.0 {
                    whinnies.push(id);
                }
            }
        }
        (targets, whinnies)
    }

    /// How far a helper may go from player 1: 60 % of the Teleport distance while Stay together
    /// is on (so it is not brought back), at least 12; 40 with it off.
    pub fn helper_leash(&self) -> f32 {
        if self.coop_together { (0.6 * self.coop_range).max(12.0) } else { 40.0 }
    }

    /// A helper's sector round player 1 (world directions, so it does not swing as player 1
    /// turns): its middle angle and half width.
    fn helper_sector(&self, seat: usize) -> (f32, f32) {
        let n = self.others.len().max(1) as f32;
        let tau = std::f32::consts::TAU;
        (0.8 + tau * seat as f32 / n, tau / (2.0 * n))
    }

    /// Each autoplay player's target, player 1's first (None for one it does not play), as
    /// `Debug` text (for the trace's spread figures).
    pub fn autopilot_targets(&self) -> Vec<Option<String>> {
        std::iter::once(self.autopilot.as_ref()).chain(self.others.iter().map(|o| o.autopilot.as_ref())).map(|a| a.map(|a| format!("{:?}", a.target))).collect()
    }

    /// The autopilot's line for the screen, when it is on.
    pub fn autopilot_line(&self) -> Option<String> {
        let coop = self.coop_local();
        if let Some(a) = self.autopilot.as_ref() {
            let who = if coop { "every player (F7: you play player 1)" } else { "(F7 stops)" };
            return Some(format!("AUTOPLAY {who}: {}  |  {} fights, {} items, {} talks, {} worlds", a.doing, a.fights, a.items, a.talks, a.worlds.len()));
        }
        if !(self.autoplay_helpers && coop) {
            return None;
        }
        let doing: Vec<String> = self.others.iter().enumerate().map(|(i, o)| format!("P{} {}", i + 2, o.autopilot.as_ref().map_or("starting", |a| a.doing.as_str()))).collect();
        let who = if self.others.len() == 1 { "player 2".to_string() } else { format!("players 2-{}", self.others.len() + 1) };
        Some(format!("AUTOPLAY {who} (you play player 1; F7 stops): {}", doing.join("  |  ")))
    }

    /// One tick of the autopilot: fills the stick and buttons of `input` (and the quick panel's
    /// latches).
    pub fn autopilot_input(&mut self, input: &mut HeroInput) {
        let Some(mut a) = self.autopilot.take() else { return };
        self.autopilot_tick(&mut a, input);
        self.autopilot_measure(&mut a);
        self.bot_watch(&mut a);
        self.autopilot = Some(a);
    }

    fn autopilot_tick(&mut self, a: &mut Autopilot, input: &mut HeroInput) {
        let t = self.ticks;
        let pack = self.world.pack;
        let hero = self.player.loco.position();
        let keep = HeroInput { square_held: input.square_held, ..Default::default() };
        *input = keep;
        // The player bot's run over: it stands.
        if a.bot.as_ref().is_some_and(|b| b.over()) {
            return;
        }
        if a.pack != pack {
            a.pack = pack;
            a.arrived_at = t;
            a.onward = None;
            // The door it arrived by (the nearest within 12) counts as used, so it does not
            // walk straight back out.
            if let Some((k, _)) = self.world.planes.iter().enumerate().map(|(k, pl)| (k, ((pl.p[0] + 0.5 * pl.w * pl.d[0]) - hero[0]).hypot((pl.p[2] + 0.5 * pl.w * pl.d[2]) - hero[2]))).filter(|(_, d)| *d < 12.0).min_by(|x, y| x.1.total_cmp(&y.1)) {
                a.doors.insert((pack, k), self.ticks);
            }
            a.target = Target::None;
            a.route.clear();
            if !a.worlds.contains(&pack) {
                a.worlds.push(pack);
            }
        }
        // The watchdog (docs/AUTOPLAY.md phase 1; player 1's, which keeps the yardstick): three
        // minutes with no progress and it forgets what it gave up on here, the cells it found
        // blocked and the places and spots seen, sets the round-up aside for two minutes if that
        // is what it was doing, and chooses again. Again every three minutes while none comes.
        if a.seat.is_none() && a.report.started.is_some() && t > a.report.last_progress + WATCHDOG && t > a.watchdog_at + WATCHDOG {
            a.watchdog_at = t;
            a.report.watchdogs.push((t, pack));
            a.skip.retain(|(p, _), _| *p != pack);
            a.blocked.remove(&pack);
            a.places.retain(|(p, _)| *p != pack);
            a.spots.retain(|(p, _), _| *p != pack);
            if a.target == Target::Herd {
                a.skip.insert((pack, Target::Herd), t + 7200);
            }
            a.target = Target::None;
            a.route.clear();
            a.onward = None;
            a.no_onward.remove(&pack);
            a.backoff = None;
            a.doing = "no progress for 3 minutes: starting afresh here".into();
            if crate::envs::var_os("NEOPETS_TRACE_AUTO").is_some() {
                println!("      AUTO watchdog on tick {t} in {pack} at {:?}", hero.map(|v| v.round()));
            }
            return;
        }
        // NEOPETS_TRACE_BOSSPLAN: every boss character every 5 s (id, pack, active, held, dying,
        // hp) (diagnostic).
        if a.seat.is_none() && crate::envs::var("NEOPETS_TRACE_BOSSPLAN").is_ok_and(|v| t % if v == "fine" { 10 } else { 300 } == 0) {
            let all: Vec<String> = self.characters.iter().filter(|c| Self::is_boss(c)).map(|c| format!("{} id {} pack {} inactive {} held {} dying {} hp {}", c.name, c.id, c.pack, c.inactive, c.held, c.dying.is_some(), c.hp)).collect();
            println!("      BOSSES tick {t} in {pack}: {}", all.join(" | "));
        }
        // The game-over page: Continue.
        if self.death.page.is_some() {
            a.doing = "game over: continuing".into();
            input.jump = t % 60 == 0;
            return;
        }
        // Boxes and prompts: a question gets Yes, a box gets Square, a prompt is taken (not the
        // save point's or a shop's, which open screens of their own).
        if self.textbox.asking() {
            a.doing = "answering a question".into();
            input.attack = t % 10 == 5;
            return;
        }
        // A box that holds this player (co-op: not another player's item box, which it plays on
        // through), or any other text box up: a scene's message lines are not a dialogue, and the
        // prompt rule below takes the same prompt at the same spot once until progress, so a
        // scene's second line went unanswered and the scene held the hero for good (the Ixi
        // Chieftain's Act 1 intro, with the hero hanging from a ledge meanwhile).
        let other_item_box = self.showcase.as_ref().is_some_and(|s| s.opened.is_some() && s.seat != a.seat);
        if self.box_holds(a.seat) || (self.textbox.open && !other_item_box) {
            // A conversation with someone counts as their talk (at the story's mark now).
            if let Some(n) = self.talk_partner.clone() {
                a.talked.insert((pack, n), self.state.flags.len());
            }
            a.talk_wait = 0;
            a.doing = format!("reading{}", self.talk_partner.as_ref().map_or(String::new(), |n| format!(" ({n})")));
            input.square = t % 10 == 0;
            return;
        }
        // Just arrived in this world: 2 s still, so an arrival scene can take the hero first
        // (wandering off at once, it walked off a ledge in the Ixi Chieftain's arena before the
        // intro held it, and the intro then waited for good on a hero it could not walk).
        if t < a.arrived_at + 120 {
            a.doing = "arriving".into();
            return;
        }
        // A door's Enter (13) or Exit (26) only when a door is the target, so walking past a
        // door does not take it.
        let door_prompt = matches!(self.prompt_shown, Some(13 | 26));
        // Not a block's grab (10) or a hold's let-go (20): those are the hold rule's above.
        let hold_prompt = matches!(self.prompt_shown, Some(10 | 20));
        // A helper takes none (a lever or a chest would pull player 1 into its scene).
        if let Some(id) = self.prompt_shown.filter(|_| a.seat.is_none() && !self.save_prompt && self.buyable.is_none() && !hold_prompt && (!door_prompt || matches!(a.target, Target::Door(_)))) {
            let key = (pack, id, (hero[0] / 4.0).round() as i32, (hero[2] / 4.0).round() as i32);
            let mark = self.progress_mark();
            // A door it means to use is always taken.
            if (door_prompt || a.pressed.get(&key).is_none_or(|&m| m < mark)) && t % 10 == 0 {
                input.square = true;
                a.pressed.insert(key, mark);
            }
        }
        // A script holding the hero (a scene) or a load: wait.
        if self.held || self.job_pack().is_some() || self.cut.is_some() {
            a.doing = "watching a scene".into();
            return;
        }
        // (After the boxes and the scene wait: a scene that holds the hero is never fought.)
        // Holds it never means to be in (SPEC-0058's PUSH and CLIMB goals are not played yet):
        // a block is let go at once (the stick centred until the let-go label, 20, shows; then
        // Square: SPEC-0033 Behavior 4A.2); a ledge or a hang point after 2 s.
        let state = self.player.loco.state;
        if state == neopets_sim::hero::BLOCK {
            a.doing = "letting go of a block".into();
            input.square = self.prompt_shown == Some(20) && t % 10 == 0;
            return;
        }
        if matches!(state, neopets_sim::hero::LEDGE | neopets_sim::hero::HANG) {
            let since = *a.hanging_since.get_or_insert(t);
            // The first 2 s the stick stays still (steering on kept the hero gripping a ledge
            // for good at the Ixi Chieftain's arena, where one let alone drops off at once).
            if t <= since + 120 {
                a.doing = "hanging from a ledge".into();
                return;
            }
            if t > since + 120 {
                // The let-go label (20) when it shows; when it does not (the hang's clip is
                // not the still one), 2 s pushing up the ledge, then a jump, in turn (it hung
                // for good waiting for the label in the Act 1 raider leader's arena).
                a.doing = "letting go of a ledge".into();
                // (The stick is read against the camera, so "up the ledge" is aimed along the
                // hero's facing: during a scene the camera can face anywhere.)
                let f = self.player.loco.facing;
                let toward = |dx: f32, dz: f32| self.stick_toward(hero[0] + 3.0 * dx, hero[2] + 3.0 * dz);
                if self.prompt_shown == Some(20) {
                    input.square = t % 10 == 0;
                } else {
                    (input.forward, input.side) = match (t - since - 120) / 120 % 4 {
                        0 => toward(f[0], f[2]),
                        1 => toward(-f[2], f[0]),
                        2 => toward(f[2], -f[0]),
                        _ => {
                            input.jump = (t - since) % 30 == 0;
                            toward(f[0], f[2])
                        }
                    };
                }
                return;
            }
        } else {
            a.hanging_since = None;
        }
        // Below 40 % health: a drink from the quick panel. Only an item that restores health
        // counts (SPEC-0021 consumables: stat 4, not equipment; item 58 restores 100): any
        // owned item did, and one that restores only magic is refused with full magic, so it
        // tried for ever (the user's report). With none on the panel, the held item that restores
        // the most health goes into a slot first, as a player sets the panel up on the item
        // screen (opening the panel refills its slots, so this is looked at every tick). 5 s of
        // trying with no health back (a use refused, the panel not opening) rests it for 30 s.
        let low = self.player.hero_hp > 0 && self.player.hero_hp * 5 < self.player.hero_max * 2;
        if low && t >= a.drink_rest_until {
            let heals = |id: i32| -> i32 {
                let Ok(id) = u16::try_from(id) else { return 0 };
                if !self.state.items.get(&id).is_some_and(|&n| n > 0) {
                    return 0;
                }
                if id == 58 {
                    return 100;
                }
                self.items.get(id).filter(|it| !(1..=6).contains(&it.kind) && it.kind != 17).map_or(0, |it| it.stats[4] as i32)
            };
            if !(0..4).any(|k| heals(self.quick.entries[k]) > 0) {
                let best = self.state.items.keys().map(|&id| (id, heals(id as i32))).filter(|&(_, h)| h > 0).max_by_key(|&(id, h)| (h, std::cmp::Reverse(id)));
                if let Some((id, _)) = best {
                    // The slot shown first when the panel opens (up), else any.
                    let k = if heals(self.quick.entries[1]) > 0 { 1 } else { (0..4).find(|&k| heals(self.quick.entries[k]) <= 0).unwrap_or(1) };
                    self.quick.entries[k] = id as i32;
                }
            }
            if let Some(k) = (0..4).find(|&k| heals(self.quick.entries[k]) > 0) {
                let hp = self.player.hero_hp;
                match a.drink_since {
                    Some((_, before)) if hp > before => a.drink_since = None,
                    Some((since, _)) if t > since + 300 => {
                        a.drink_since = None;
                        a.drink_rest_until = t + 1800;
                        a.doing = "could not drink: trying again later".into();
                        if self.quick.open {
                            self.panel_latch.triangle = true;
                        }
                        return;
                    }
                    None => a.drink_since = Some((t, hp)),
                    _ => {}
                }
                a.doing = "drinking a potion".into();
                if !self.quick.open {
                    self.panel_latch.up |= t % 20 == 0;
                } else if self.quick.selection == k {
                    input.jump = t % 10 == 0;
                } else {
                    match k {
                        0 => self.panel_latch.right = true,
                        1 => self.panel_latch.up = true,
                        2 => self.panel_latch.left = true,
                        _ => self.panel_latch.down = true,
                    }
                }
                return;
            }
        }
        if !low {
            a.drink_since = None;
        }
        if self.quick.open {
            self.panel_latch.triangle = true;
        }
        // Places passed within 6 count as seen.
        for (k, e) in self.world.entries.iter().enumerate() {
            let across = (e.0[0] - hero[0]).hypot(e.0[2] - hero[2]);
            if (across < 6.0 && (e.0[1] - hero[1]).abs() < 4.0) || across < 3.0 {
                a.places.insert((pack, k));
            }
        }
        let mark = self.progress_mark();
        for (k, v) in self.world.all_volumes.iter().enumerate() {
            let c = Self::volume_middle(v);
            if (c[0] - hero[0]).hypot(c[2] - hero[2]) < 3.0 && (c[1] - hero[1]).abs() < 6.0 {
                a.spots.insert((pack, k), mark);
            }
        }
        if let Some((until, stick)) = a.backoff {
            if t < until {
                (input.forward, input.side) = stick;
                return;
            }
            a.backoff = None;
        }
        // A helper's post moves with player 1 (a new offset every 8 s).
        if let Some(seat) = a.seat {
            a.post = self.helper_post(a, seat);
        }
        // Keep the target while it is valid; look again every 2 s when it is not a fight.
        // Herding re-aims every tick (its point moves with the Whinny).
        let valid = self.autopilot_valid(a, a.target);
        let fighting = matches!(a.target, Target::Enemy(_) | Target::Herd | Target::Boss(_));
        // A companion looks again every half second (an enemy or an item close by).
        let again = if a.seat.is_some() { 30 } else { 120 };
        if !valid || (!fighting && t >= a.chosen_at + again) {
            let next = self.autopilot_choose(a);
            // A walk to a place, a door or on is kept until reached or given up, unless
            // something better (a fight, an item, a talk, herding) turns up.
            let better = matches!(next, Target::Enemy(_) | Target::Item(_) | Target::Talk(_) | Target::Herd | Target::Revive(_) | Target::Follow(_) | Target::Boss(_));
            let next = if valid && !better && matches!(a.target, Target::Place(_) | Target::Spot(_) | Target::Door(_) | Target::Onward) { a.target } else { next };
            if next != a.target {
                // NEOPETS_TRACE_AUTO=2: each change of target.
                if crate::envs::var("NEOPETS_TRACE_AUTO").is_ok_and(|v| v == "2") {
                    println!("      AUTO target on tick {t}: {:?} -> {:?} ({})", a.target, next, self.autopilot_describe(next, 0.0));
                }
                a.target = next;
                a.route.clear();
                a.chosen_at = t;
                a.progress_at = t;
                a.best = f32::MAX;
                a.jumps = 0;
                match next {
                    Target::Enemy(_) => a.fights += 1,
                    Target::Item(_) => a.items += 1,
                    Target::Talk(_) => a.talks += 1,
                    _ => {}
                }
            } else {
                a.chosen_at = t;
            }
        }
        a.herd_id = if a.target == Target::Herd { self.herd_target_skipping(&a.claimed_whinnies).map(|h| h.0) } else { None };
        let Some(goal) = self.autopilot_point(a) else {
            // Nothing left: forget the places and spots seen here (at most every 30 s) and look
            // round again; the way out of a script-entered room is often a spot already seen.
            if t >= a.refreshed + 1800 {
                a.refreshed = t;
                a.places.retain(|(p, _)| *p != pack);
                a.spots.retain(|(p, _), _| *p != pack);
                a.skip.retain(|(p, _), _| *p != pack);
                a.doing = "seen everything here: looking round again".into();
            } else {
                a.doing = "nothing left to do here".into();
            }
            if t % 600 == 0 && crate::envs::var("NEOPETS_TRACE_AUTO").is_ok_and(|v| v == "2") {
                let doors: Vec<_> = a.doors.iter().filter(|((p, _), _)| *p == pack).collect();
                let skips: Vec<_> = a.skip.iter().filter(|((p, _), _)| *p == pack).collect();
                println!("      AUTO idle on tick {t} in {pack}: doors used {doors:?}, given up {skips:?}, planes {}, held {} job {:?} cut {}", self.world.planes.len(), self.held, self.job_pack(), self.cut.is_some());
            }
            input.forward = 0.0;
            return;
        };
        let d = (goal[0] - hero[0]).hypot(goal[2] - hero[2]);
        // A fight close by uses the fighter's rules (no route).
        if let Target::Enemy(id) = a.target {
            if let Some(c) = self.characters.iter().find(|c| c.id == id) {
                if d < 14.0 && (c.position[1] - hero[1]).abs() < 6.0 {
                    let plan = self.fight_rules(c);
                    a.doing = format!("fighting {} ({} HP)", c.name, c.hp.max(0));
                    input.guard = plan.guard;
                    input.attack = plan.attack;
                    input.attack_held = plan.attack_held;
                    input.jump = plan.jump;
                    input.run = plan.run;
                    if !plan.close {
                        let (f, s) = self.stick_toward(plan.goal[0], plan.goal[1]);
                        let k = if plan.slow { 0.15 } else { 1.0 };
                        (input.forward, input.side) = (k * f, k * s);
                    }
                    self.autopilot_unstick(a, input, d);
                    return;
                }
            }
        }
        // A boss close by: its own plan (no route).
        if let Target::Boss(id) = a.target {
            if let Some(c) = self.characters.iter().find(|c| c.id == id) {
                if d < 30.0 && (c.position[1] - hero[1]).abs() < 10.0 {
                    let (plan, words) = self.boss_plan(c, a);
                    a.doing = format!("boss: {} ({} HP): {words}", c.name, c.hp.max(0));
                    // NEOPETS_TRACE_BOSSPLAN (diagnostic): the boss's state line and the plan
                    // once a second.
                    if t % 60 == 0 && crate::envs::var_os("NEOPETS_TRACE_BOSSPLAN").is_some() {
                        let hp = self.player.hero_hp;
                        let gd = (plan.goal[0] - hero[0]).hypot(plan.goal[1] - hero[2]);
                        println!("      BOSSPLAN tick {t}: {} d {d:.1} goal {gd:.1} away held {} | {:?} | hero hp {hp} state {} y {:.1} | {words} {plan:?}", c.name, c.held, self.boss_lines().get(1), self.player.loco.state, hero[1]);
                    }
                    input.guard = plan.guard;
                    input.attack = plan.attack;
                    input.attack_held = plan.attack_held;
                    input.jump = plan.jump;
                    input.run = plan.run;
                    if !plan.close {
                        let (f, s) = self.stick_toward(plan.goal[0], plan.goal[1]);
                        let k = if plan.slow { 0.15 } else { 1.0 };
                        (input.forward, input.side) = (k * f, k * s);
                    }
                    a.progress_at = t;
                    return;
                }
            }
        }
        a.doing = self.autopilot_describe(a.target, d);
        // A companion beside player 1: it waits within 3.5, walks straight back within 30 (player
        // 1 moves on), and takes a route from further.
        if let Target::Follow(_) | Target::Post | Target::Revive(_) = a.target {
            let (there, words) = match a.target {
                Target::Post => (2.0, "keeping watch on its side"),
                Target::Revive(_) => (1.5, "beside a fallen player"),
                _ => (3.5, "keeping beside player 1"),
            };
            if d < there {
                a.doing = words.into();
                a.progress_at = t;
                a.best = d;
                return;
            }
            if d < 30.0 {
                (input.forward, input.side) = self.stick_toward(goal[0], goal[2]);
                input.run = d > 8.0;
                a.route.clear();
                self.autopilot_unstick(a, input, d);
                return;
            }
        }
        // Herding: straight at the point behind the Whinny once near (the Whinny moves), at a
        // walk (0.7 of the stick, as `--trace-to herd` and NEOPETS_COOP_HERD do: those pen all
        // three in about 4,500 ticks); within 2 of it, stand.
        // On the pen's side of the Whinny (more than 60 degrees off the point behind it) and
        // within 9, it circles round at 7 (a Whinny flees inside 5 and settles beyond 8), toward
        // the point 45 degrees behind on its own side, so it does not drive the Whinny away from
        // the pen on the way. Stuck only when the hero has not moved 0.5 in a second.
        if a.target == Target::Herd && d < 20.0 {
            let mut aim = [goal[0], goal[2]];
            if let Some((_, w, pen)) = self.herd_target_skipping(&a.claimed_whinnies) {
                let (ux, uz) = (w[0] - pen[0], w[2] - pen[2]);
                let ul = ux.hypot(uz).max(1e-6);
                let (ux, uz) = (ux / ul, uz / ul);
                let (vx, vz) = (hero[0] - w[0], hero[2] - w[2]);
                let dist = vx.hypot(vz);
                if dist < 9.0 && vx * ux + vz * uz < 0.5 * dist {
                    // The side the hero is on (left or right of the line from the pen).
                    let side = if ux * vz - uz * vx >= 0.0 { 1.0 } else { -1.0 };
                    let (px, pz) = (-uz * side, ux * side);
                    let (ax, az) = (ux + px, uz + pz);
                    let al = ax.hypot(az).max(1e-6);
                    aim = [w[0] + 7.0 * ax / al, w[2] + 7.0 * az / al];
                    a.doing = "herding: circling round a Whinny".into();
                }
            }
            if (aim[0] - hero[0]).hypot(aim[1] - hero[2]) > 2.0 {
                let (f, s) = self.stick_toward(aim[0], aim[1]);
                (input.forward, input.side) = (0.7 * f, 0.7 * s);
            }
            match a.herd_still {
                Some((at, since)) if (at[0] - hero[0]).hypot(at[2] - hero[2]) < 0.5 => {
                    if t > since + 60 && (input.forward != 0.0 || input.side != 0.0) {
                        a.herd_still = None;
                        let side = if (t / 60) % 2 == 0 { 1.0 } else { -1.0 };
                        a.backoff = Some((t + 30, (-0.5, side)));
                        input.jump = true;
                        a.doing = "herding: stuck, backing off".into();
                    }
                }
                _ => a.herd_still = Some((hero, t)),
            }
            return;
        }
        // The player bot's targets once there (talk, press, hit, open, wait).
        if let Target::Want(aim) = a.target {
            if self.bot_act(a, aim, goal, input) {
                return;
            }
        }
        // Talk: the Talk label is up and the target is within talking range (5.8), facing it, so
        // press Square (the talk is counted when the conversation opens with them).
        if matches!(a.target, Target::Talk(_)) && self.talk_prompt && (goal[0] - hero[0]).hypot(goal[2] - hero[2]) < 4.5 {
            // Someone with nothing to say shows the prompt and opens nothing: give up on them.
            a.talk_wait += 1;
            if a.talk_wait > 240 {
                a.talk_wait = 0;
                a.skip.insert((pack, a.target), t + 3600);
                a.target = Target::None;
                return;
            }
            input.square = t % 15 == 0;
            if t % 15 != 0 {
                (input.forward, input.side) = self.stick_toward(goal[0], goal[2]);
                input.forward *= 0.15;
                input.side *= 0.15;
            }
            return;
        }
        // The route: planned once per target (again after 10 s), followed waypoint by waypoint.
        if a.route.is_empty() || t >= a.chosen_at + 600 && t % 600 == 0 {
            let avoid = a.blocked.get(&pack).cloned().unwrap_or_default();
            match self.route_escaping(60_000, Goal::PointAt([goal[0], goal[2], goal[1]]), &avoid).or_else(|| self.route_escaping(60_000, Goal::Point([goal[0], goal[2]]), &avoid)) {
                Some(mut r) => {
                    a.no_route = 0;
                    // The route ends on a lattice point up to 3 short: finish at the exact point
                    // (an item is taken by touch).
                    r.push([goal[0], goal[2]]);
                    a.route = r;
                }
                // Close but off the walkable ground (a door's middle sits in its wall): straight
                // at it.
                None if d < 8.0 => a.route = vec![[goal[0], goal[2]]],
                // The herding point can sit off the ground (the Whinny by a fence): straight at
                // it; it moves as the Whinny does.
                None if a.target == Target::Herd => a.route = vec![[goal[0], goal[2]]],
                None => {
                    a.skip.insert((pack, a.target), t + 3600);
                    a.gave_up = Some((a.target, "no route"));
                    a.target = Target::None;
                    a.doing = "no way there; choosing again".into();
                    a.no_route += 1;
                    if a.no_route >= 5 {
                        // Wander a second toward an open point near by (another each time), else
                        // in a direction from the tick count, with a jump.
                        a.no_route = 0;
                        a.wanders += 1;
                        let stick = match self.open_point_near_hero(a.wanders as usize) {
                            Some(q) => self.stick_toward(q[0], q[2]),
                            None => {
                                let ang = (t % 628) as f32 / 100.0;
                                (ang.cos(), ang.sin())
                            }
                        };
                        a.backoff = Some((t + 60, stick));
                        input.jump = true;
                        a.doing = "no routes from here: wandering".into();
                    }
                    return;
                }
            }
        }
        while a.route.len() > 1 && (a.route[0][0] - hero[0]).hypot(a.route[0][1] - hero[2]) < 2.0 {
            a.route.remove(0);
        }
        let Some(&w) = a.route.first() else { return };
        let dw = (w[0] - hero[0]).hypot(w[1] - hero[2]);
        // A door is walked into, not stopped at; the edge on to a neighbour is reached within 4
        // (the ground often ends short of it).
        let reached = match a.target {
            Target::Door(_) => dw < 0.6,
            Target::Onward => d < 4.0,
            // A spot's or place's point can lie inside something solid: close by and getting no
            // nearer counts as there.
            Target::Spot(_) | Target::Place(_) => dw < 1.5 || (dw < 4.5 && t > a.progress_at + 30),
            _ => dw < 1.5,
        };
        if a.route.len() == 1 && reached {
            // Arrived: a place or a door counts as visited; an item is taken by touch.
            match a.target {
                Target::Place(k) => {
                    a.places.insert((pack, k));
                }
                Target::Spot(k) => {
                    a.spots.insert((pack, k), self.progress_mark());
                }
                Target::Door(k) => {
                    a.doors.insert((pack, k), self.ticks);
                    input.forward = 0.6;
                }
                Target::Onward => {
                    // At the edge the neighbour streams in (the world changes); if it does not
                    // (a way the story has not opened), this world's edges rest for a minute.
                    a.onward = None;
                    a.no_onward.insert(pack);
                    a.onward_rest = t + 3600;
                }
                _ => {}
            }
            a.target = Target::None;
            return;
        }
        (input.forward, input.side) = self.stick_toward(w[0], w[1]);
        input.run = d > 10.0;
        self.autopilot_unstick(a, input, dw + 4.0 * a.route.len() as f32);
    }

    /// Progress toward the target: 1.0 nearer within 1 s, or a jump (up to three), then the
    /// target is given up.
    fn autopilot_unstick(&mut self, a: &mut Autopilot, input: &mut HeroInput, distance: f32) {
        let t = self.ticks;
        if distance < a.best - 1.0 {
            a.best = distance;
            a.progress_at = t;
            return;
        }
        if t > a.progress_at + 120 && matches!(a.target, Target::Enemy(_)) && distance < 6.0 {
            // A fight in place is progress enough.
            a.progress_at = t;
            return;
        }
        if t > a.progress_at + 60 {
            if a.jumps < 3 {
                a.jumps += 1;
                a.progress_at = t;
                // Remember the step it could not take, back off sideways (alternating sides)
                // for half a second with a jump, and plan again round it.
                if let Some(w) = a.route.first().filter(|_| a.target != Target::Herd) {
                    a.blocked.entry(self.world.pack).or_default().insert(((w[0] / 4.0).round() as i32, (w[1] / 4.0).round() as i32));
                }
                let side = if a.jumps % 2 == 0 { 1.0 } else { -1.0 };
                a.backoff = Some((t + 30, (-0.5, side)));
                input.jump = true;
                a.doing = format!("stuck: backing off ({})", a.jumps);
                a.route.clear();
            } else if a.target == Target::Herd {
                // The round-up resets when the farm is left, so herding is never given up here
                // (the watchdog may set it aside): back off and go on.
                a.jumps = 0;
                a.progress_at = t;
                a.best = f32::MAX;
                a.route.clear();
            } else {
                a.skip.insert((self.world.pack, a.target), t + 3600);
                a.gave_up = Some((a.target, "blocked on the way"));
                if a.target == Target::Onward {
                    a.onward = None;
                    a.no_onward.insert(self.world.pack);
                }
                a.doing = "stuck: giving up on it".into();
                a.target = Target::None;
            }
        }
    }

    /// How far the story and the inventory have come: the story flags set plus the items held.
    fn progress_mark(&self) -> usize {
        self.state.flags.len() + self.state.items.values().map(|&n| n as usize).sum::<usize>()
    }

    /// A trigger volume's middle.
    fn volume_middle(v: &neopets_sim::trigger::Volume) -> [f32; 3] {
        use neopets_sim::trigger::Shape;
        match v.shape {
            Shape::Sphere { centre, .. } => centre,
            Shape::Cylinder { base, axis, length, .. } => std::array::from_fn(|k| base[k] + 0.5 * length * axis[k]),
            Shape::Rectangle { origin, axes, extents } => std::array::from_fn(|k| origin[k] + 0.5 * (extents[0] * axes[0][k] + extents[1] * axes[1][k])),
        }
    }

    fn autopilot_valid(&self, a: &Autopilot, target: Target) -> bool {
        let pack = self.world.pack;
        if a.skip.get(&(pack, target)).is_some_and(|&until| self.ticks < until) {
            return false;
        }
        match target {
            Target::None => false,
            Target::Enemy(id) => self.characters.iter().any(|c| c.id == id && Self::autopilot_foe(c)),
            Target::Item(k) => self.pools.get(&pack).is_some_and(|p| p.slots.get(k).is_some_and(|s| s.is_some())),
            Target::Talk(id) => self.characters.iter().any(|c| c.id == id && !c.inactive && a.talked.get(&(pack, c.name.clone())).is_none_or(|&n| n < self.state.flags.len())),
            Target::Place(k) => !a.places.contains(&(pack, k)),
            Target::Spot(k) => a.spots.get(&(pack, k)).is_none_or(|&m| m < self.progress_mark()) && k < self.world.all_volumes.len(),
            // A door is due when unused, or not used for 30 s (so it does not bounce between
            // two worlds).
            Target::Door(k) => a.doors.get(&(pack, k)).is_none_or(|&u| self.ticks > u + 1800),
            Target::Herd => self.herd_target_skipping(&a.claimed_whinnies).is_some(),
            Target::Onward => a.onward.is_some(),
            Target::Follow(i) => i < self.others.len(),
            Target::Revive(i) => self.others.get(i).is_some_and(|o| o.down.is_some()),
            Target::Post => a.post.is_some(),
            Target::Boss(id) => self.characters.iter().any(|c| c.id == id && Self::autopilot_boss(c)),
            Target::Want(aim) => self.bot_valid(a, aim),
        }
    }

    /// A common enemy worth fighting: hostile, alive, active, not held by a script, and not one
    /// waiting hidden for its alarm or a script (emerge distance 1 or less).
    fn autopilot_foe(c: &Character) -> bool {
        !c.inactive
            && !c.held
            && c.dying.is_none()
            && c.hp > 0
            && c.row.is_some_and(|r| r.hostile && r.class == Some(17))
            && c.enemy.as_ref().is_some_and(|e| !e.is_dead() && !(e.state == 8 && e.spawn.emerge_distance <= 1.0))
    }

    /// An Act 1 boss to fight: Juppie, the Ixi Chieftain or Gnarfas, alive and active (one the
    /// script holds is waited for beside it). Later acts' bosses come with their acts.
    fn autopilot_boss(c: &Character) -> bool {
        // (One gone inactive for a while, Gnarfas up a tree, stays the target: it is waited for.)
        c.dying.is_none() && c.hp > 0 && (c.boss.is_some() || c.ixi.is_some() || c.gnarfas.is_some())
    }

    /// A boss's plan for one tick (docs/AUTOPLAY.md phase 3), with a few words for the screen.
    /// Gnarfas (SPEC-0020): hit only while he is open (his jump, tiredness or laugh), guard his
    /// whip, rapid strike, power strike and butt, jump his slam, and otherwise keep 6 away.
    /// The Ixi Chieftain (SPEC-0014): hit right after a charge or a swipe (for 1.5 s) and while
    /// he reels, side-step the charge, guard the swipes, the whirl and the kick, back off from
    /// his blocks and counters, and otherwise keep 5 away to draw an attack. Juppie (SPEC-0015):
    /// hit the head while it is down (its slam's stun), get clear while a slam comes, and
    /// otherwise stand beyond the nearest unused mark of the stage, so its slam lands on the
    /// mark (the hero inside the slam band, the impact clear of him). A boss the script holds
    /// is waited for 8 away.
    fn boss_plan(&self, c: &Character, a: &mut Autopilot) -> (FightPlan, &'static str) {
        let hero = self.player.loco.position();
        let t = self.ticks;
        let at = [c.position[0], c.position[2]];
        let d = (at[0] - hero[0]).hypot(at[1] - hero[2]);
        let away = |r: f32| {
            let (dx, dz) = (hero[0] - at[0], hero[2] - at[1]);
            let l = dx.hypot(dz).max(1e-3);
            [at[0] + r * dx / l, at[1] + r * dz / l]
        };
        let keep = |r: f32| {
            let g = away(r);
            let close = (g[0] - hero[0]).hypot(g[1] - hero[2]) < 1.0;
            FightPlan { goal: g, close, run: (g[0] - hero[0]).hypot(g[1] - hero[2]) > 8.0, ..Default::default() }
        };
        let hit = |every: u64| FightPlan { goal: at, close: d < 3.8, attack: d < 4.5 && t % every == 0, attack_held: d < 4.5 && t % every < 3, run: d > 8.0, ..Default::default() };
        let guard = FightPlan { goal: at, close: true, guard: true, ..Default::default() };
        let side_step = || {
            let f = c.facing;
            let (px, pz) = (-f[2], f[0]);
            let side = if (hero[0] - at[0]) * px + (hero[2] - at[1]) * pz >= 0.0 { 1.0 } else { -1.0 };
            FightPlan { goal: [hero[0] + 6.0 * side * px, hero[2] + 6.0 * side * pz], run: true, ..Default::default() }
        };
        if c.held || c.inactive {
            return (keep(8.0), "waiting for it");
        }
        if let Some(g) = &c.gnarfas {
            use neopets_sim::gnarfas::State as S;
            return match g.state {
                S::Jump { .. } | S::Exhaust | S::Laugh if d < 12.0 => (hit(10), "he is open: hitting"),
                S::Whip { .. } | S::Rapid { .. } | S::Power { .. } | S::Butt { .. } if d < 9.0 => (guard, "guarding his strike"),
                S::Slam { .. } if d < 9.0 => (FightPlan { jump: t % 20 == 0, ..keep(7.0) }, "jumping his slam"),
                _ => (FightPlan { guard: d < 4.0, ..keep(6.0) }, "keeping 6 away until he is open"),
            };
        }
        if let Some(k) = &c.ixi {
            use neopets_sim::ixi::State as S;
            let attacking = matches!(k.state, S::Charge(..) | S::ForwardSwipe | S::WideSwipe | S::Whirl | S::BuckKick);
            if a.boss_was_attacking && !attacking {
                a.boss_open_until = t + 90;
            }
            a.boss_was_attacking = attacking;
            return match k.state {
                S::Hold | S::Transition | S::Lava => (keep(8.0), "waiting"),
                S::Charge(..) => (side_step(), "side-stepping his charge"),
                S::ForwardSwipe | S::WideSwipe | S::Whirl | S::BuckKick if d < 9.0 => (guard, "guarding his swipe"),
                S::GetHit => (hit(10), "he reels: hitting"),
                _ if t < a.boss_open_until => (hit(10), "after his attack: hitting"),
                S::BlockMelee | S::DodgeMelee(_) | S::Counter => (keep(6.0), "he blocks: backing off"),
                _ => (FightPlan { guard: d < 3.5, ..keep(5.0) }, "drawing an attack"),
            };
        }
        if let Some(b) = &c.boss {
            use neopets_sim::juppie::Top;
            let w = &self.juppie_words;
            if t % 600 == 0 && crate::envs::var_os("NEOPETS_TRACE_BOSSPLAN").is_some() {
                println!("      JUPPIE words: slam {}..{} impact {} locator distance {} cone {}", w.slam_min, w.slam_max, w.impact, w.locator_distance, w.cone);
            }
            let place = placement(c.position, c.facing);
            let frames = c.anim.bone_frames();
            let head = frames.get(neopets_sim::juppie::HEAD_BONE).map_or([c.position[0], c.position[1] + 2.0, c.position[2]], |f| place.mul(f).t);
            let dh = (head[0] - hero[0]).hypot(head[2] - hero[2]);
            // The head's reach, from the slams seen (35 until one is: about what they show).
            if matches!(b.top, Top::Slam(1)) {
                a.juppie_reach = a.juppie_reach.max((head[0] - at[0]).hypot(head[2] - at[1]));
            }
            let reach = if a.juppie_reach > 10.0 { a.juppie_reach } else { 35.0 };
            if matches!(b.top, Top::Slam(1)) && t % 5 == 0 && crate::envs::var_os("NEOPETS_TRACE_BOSSPLAN").is_some() {
                println!("      JUPPIE slam tick {t}: head {:.1} from its root, {dh:.1} from the hero, hero {d:.1} from its root", (head[0] - at[0]).hypot(head[2] - at[1]));
            }
            return match b.top {
                Top::Slam(2 | 3 | 5) => {
                    // (The head is a blocker: the hero stops about 5 from its middle.)
                    let plan = FightPlan { goal: [head[0], head[2]], close: dh < 5.6, attack: dh < 6.5 && t % 12 == 0, attack_held: dh < 6.5 && t % 12 < 3, run: dh > 8.0, ..Default::default() };
                    (plan, "its head is down: hitting")
                }
                // A slam coming: inside the head's reach, clear of the impact (the head comes
                // down about 35 from its root, along the line to the hero; a third of a second
                // is too short to side-step it). Step in if not already there.
                Top::Slam(0 | 1) => {
                    let safe = reach - w.impact - 4.0;
                    if d > safe {
                        (FightPlan { run: true, ..keep(safe - 1.0) }, "stepping inside the slam")
                    } else {
                        (FightPlan { goal: [hero[0], hero[2]], close: true, ..Default::default() }, "waiting out the slam inside its reach")
                    }
                }
                Top::Slam(_) => (FightPlan { goal: [hero[0], hero[2]], close: true, ..Default::default() }, "waiting out the slam"),
                _ => {
                    // The nearest mark of this stage whose flag is clear (the locator by its
                    // tag: the first entry record with it), and the point beyond it from the
                    // boss where its slam lands on the mark and the impact misses the hero.
                    let world = &self.world;
                    let locator = |k: usize| world.tags.iter().position(|&tg| tg as usize == k).and_then(|i| world.entries.get(i)).map(|e| e.0);
                    let mark = neopets_sim::juppie::stage_locators(b.stage).iter().filter(|(_, flag)| !self.state.level(*flag)).filter_map(|&(id, _)| locator(id)).min_by(|p, q| {
                        let dd = |m: [f32; 3]| (m[0] - hero[0]).hypot(m[2] - hero[2]);
                        dd(*p).total_cmp(&dd(*q))
                    });
                    match mark {
                        Some(m) => {
                            let (dx, dz) = (m[0] - at[0], m[2] - at[1]);
                            let l = dx.hypot(dz).max(1e-3);
                            // On the line through the mark, inside the head's reach by more than
                            // the impact radius (the Juppie faces the hero, so its slam comes down
                            // along the line, about 35 out: on a mark there, clear of the hero),
                            // and inside the slam band. (Beyond the reach is outside the arena;
                            // at the reach the impact hits.)
                            let r = l.min(reach - w.impact - 4.0).max(w.slam_min + 1.0);
                            let g = [at[0] + r * dx / l, at[1] + r * dz / l];
                            let gd = (g[0] - hero[0]).hypot(g[1] - hero[2]);
                            (FightPlan { goal: g, close: gd < 1.0, run: gd > 8.0, ..Default::default() }, "luring its slam onto a mark")
                        }
                        None => (keep((reach - w.impact - 4.0).max(w.slam_min + 1.0)), "drawing a slam"),
                    }
                }
            };
        }
        (keep(6.0), "keeping away")
    }

    fn autopilot_choose(&self, a: &mut Autopilot) -> Target {
        let pack = self.world.pack;
        let hero = self.player.loco.position();
        let d3 = |p: [f32; 3]| (p[0] - hero[0]).hypot(p[2] - hero[2]) + 2.0 * (p[1] - hero[1]).abs();
        // The player bot's goals (player 1's only).
        if a.bot.is_some() && a.seat.is_none() {
            return self.bot_choose(a);
        }
        // The validity test reads a copy, so the onward search and the door reset can write.
        let snap = a.clone();
        let ok = |t: Target| self.autopilot_valid(&snap, t);
        let armed = self.weapon.is_some() || self.hero_index == 1;
        let nearest = |list: Vec<(Target, [f32; 3])>, range: f32| list.into_iter().filter(|(t, p)| ok(*t) && d3(*p) < range).min_by(|x, y| d3(x.1).total_cmp(&d3(y.1))).map(|(t, _)| t);
        // A co-op helper (player 1 is `others[seat]` while it is swapped in).
        if let Some(seat) = a.seat {
            let lead = self.others.get(seat).map_or(hero, |o| o.loco.position());
            let leash = self.helper_leash();
            let from_lead = |p: [f32; 3]| (p[0] - lead[0]).hypot(p[2] - lead[2]);
            let near = |p: [f32; 3]| from_lead(p) < leash;
            let free = |t: &Target| !snap.claimed.contains(t);
            // Past its leash: back toward player 1 first.
            if from_lead(hero) > leash {
                return Target::Follow(seat);
            }
            // A fallen teammate (player 1 too) within the leash: stand beside them.
            let fallen = self.others.iter().enumerate().filter(|(_, o)| o.down.is_some() && near(o.loco.position())).map(|(j, o)| (Target::Revive(j), o.loco.position())).collect();
            if let Some(t) = nearest(fallen, f32::MAX) {
                return t;
            }
            // An enemy no one before it went for, within 30 and the leash; else help with one
            // within 15.
            if armed {
                let foes: Vec<(Target, [f32; 3])> = self.characters.iter().filter(|c| c.pack == pack && Self::autopilot_foe(c) && near(c.position)).map(|c| (Target::Enemy(c.id), c.position)).collect();
                if let Some(t) = nearest(foes.iter().copied().filter(|(t, _)| free(t)).collect(), 30.0) {
                    return t;
                }
                if let Some(t) = nearest(foes, 15.0) {
                    return t;
                }
                // A boss within the leash (its henchmen and tentacles first, above).
                let bosses = self.characters.iter().filter(|c| c.pack == pack && Self::autopilot_boss(c) && near(c.position)).map(|c| (Target::Boss(c.id), c.position)).collect();
                if let Some(t) = nearest(bosses, f32::MAX) {
                    return t;
                }
            }
            // A Whinny of its own to herd.
            if ok(Target::Herd) {
                return Target::Herd;
            }
            let items = self.pools.get(&pack).map(|p| p.slots.iter().enumerate().filter_map(|(k, s)| s.as_ref().map(|i| (Target::Item(k), i.position))).filter(|(t, p)| free(t) && near(*p)).collect()).unwrap_or_default();
            if let Some(t) = nearest(items, 30.0) {
                return t;
            }
            // A place it has not seen in its own sector, within the leash.
            let (mid, half) = self.helper_sector(seat);
            let in_sector = |p: [f32; 3]| {
                let ang = (p[2] - lead[2]).atan2(p[0] - lead[0]);
                let off = (ang - mid + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                off.abs() <= half
            };
            let places = self.world.entries.iter().enumerate().map(|(k, e)| (Target::Place(k), e.0)).filter(|(t, p)| free(t) && near(*p) && in_sector(*p)).collect();
            if let Some(t) = nearest(places, f32::MAX) {
                return t;
            }
            return if snap.post.is_some() { Target::Post } else { Target::Follow(seat) };
        }
        if armed {
            let foes = self.characters.iter().filter(|c| c.pack == pack && Self::autopilot_foe(c)).map(|c| (Target::Enemy(c.id), c.position)).collect();
            if let Some(t) = nearest(foes, 30.0) {
                return t;
            }
            // An Act 1 boss of this world (its henchmen and tentacles first, above).
            let bosses = self.characters.iter().filter(|c| c.pack == pack && Self::autopilot_boss(c)).map(|c| (Target::Boss(c.id), c.position)).collect();
            if let Some(t) = nearest(bosses, f32::MAX) {
                return t;
            }
        }
        // The farm's Whinnies (SPEC-0049): herding them is the first task there.
        if ok(Target::Herd) {
            return Target::Herd;
        }
        let items = self.pools.get(&pack).map(|p| p.slots.iter().enumerate().filter_map(|(k, s)| s.as_ref().map(|i| (Target::Item(k), i.position))).collect()).unwrap_or_default();
        if let Some(t) = nearest(items, 60.0) {
            return t;
        }
        // Anyone friendly: townsfolk and the other named characters with no fight in them (not
        // enemies, bosses, Whinnies or the petpet).
        let pet = self.pet_char;
        let folk = self.characters.iter().filter(|c| c.pack == pack && !c.inactive && c.enemy.is_none() && c.whinny.is_none() && Some(c.id) != pet && !Self::is_boss(c) && c.row.is_none_or(|r| !r.hostile)).map(|c| (Target::Talk(c.id), c.position)).collect();
        // Any townsperson in the world with a talk due (the story moves on through their talks).
        if let Some(t) = nearest(folk, f32::MAX) {
            return t;
        }
        let spots = self.world.all_volumes.iter().enumerate().map(|(k, v)| (Target::Spot(k), Self::volume_middle(v))).collect();
        if let Some(t) = nearest(spots, 80.0) {
            return t;
        }
        let places = self.world.entries.iter().enumerate().map(|(k, e)| (Target::Place(k), e.0)).collect();
        if let Some(t) = nearest(places, f32::MAX) {
            return t;
        }
        if armed {
            let foes = self.characters.iter().filter(|c| c.pack == pack && Self::autopilot_foe(c)).map(|c| (Target::Enemy(c.id), c.position)).collect();
            if let Some(t) = nearest(foes, f32::MAX) {
                return t;
            }
        }
        // An exterior: on into a neighbouring area not loaded yet (again after a rest).
        if a.onward_rest != 0 && self.ticks > a.onward_rest {
            a.onward_rest = 0;
            a.no_onward.clear();
        }
        if !a.no_onward.contains(&pack) && a.onward.is_none() {
            match self.route_escaping(120_000, Goal::NewNeighbour, a.blocked.get(&pack).unwrap_or(&HashSet::new())) {
                Some(r) => {
                    let e = *r.last().unwrap_or(&[hero[0], hero[2]]);
                    a.onward = Some([e[0], hero[1], e[1]]);
                    return Target::Onward;
                }
                None => {
                    a.no_onward.insert(pack);
                }
            }
        }
        if a.onward.is_some() && ok(Target::Onward) {
            return Target::Onward;
        }
        // Doors (scripted ones too: their prompt is taken): the one used longest ago, never one
        // used in the last 30 s; a door given up on is tried again after a minute.
        let used = |k: usize| a.doors.get(&(pack, k)).copied();
        self.world
            .planes
            .iter()
            .enumerate()
            .map(|(k, _)| k)
            .filter(|&k| ok(Target::Door(k)))
            .min_by_key(|&k| used(k).unwrap_or(0))
            .map_or(Target::None, Target::Door)
    }

    /// A helper's post: player 1's place plus its offset in its sector (angle within the sector,
    /// 7 to 14 out; a new one every 8 s, from the tick and the seat), on ground no more than 6
    /// above or below player 1's; nearer in if not, none if never.
    fn helper_post(&self, a: &mut Autopilot, seat: usize) -> Option<[f32; 3]> {
        let lead = self.others.get(seat)?.loco.position();
        let t = self.ticks;
        let (ang, dist) = match a.post_offset {
            Some((ang, dist, until)) if t < until => (ang, dist),
            _ => {
                let mut h = (seat as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (t / 480).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
                h ^= h >> 29;
                let (u, v) = ((h & 0xFFFF) as f32 / 65535.0, ((h >> 16) & 0xFFFF) as f32 / 65535.0);
                let (mid, half) = self.helper_sector(seat);
                let o = (mid + (2.0 * u - 1.0) * 0.8 * half, 7.0 + 7.0 * v);
                a.post_offset = Some((o.0, o.1, t + 480));
                o
            }
        };
        for r in [dist, 0.6 * dist, 4.0] {
            let (x, z) = (lead[0] + r * ang.cos(), lead[2] + r * ang.sin());
            let h = self.world.probe(x, z, lead[1] + 6.0);
            if h.found && (h.height - lead[1]).abs() < 6.0 {
                return Some([x, h.height, z]);
            }
        }
        None
    }

    fn autopilot_point(&self, a: &Autopilot) -> Option<[f32; 3]> {
        let pack = self.world.pack;
        let (target, onward) = (a.target, a.onward);
        match target {
            Target::None => None,
            Target::Enemy(id) | Target::Talk(id) => self.characters.iter().find(|c| c.id == id).map(|c| c.position),
            Target::Item(k) => self.pools.get(&pack)?.slots.get(k)?.as_ref().map(|i| i.position),
            Target::Place(k) => self.world.entries.get(k).map(|e| e.0),
            Target::Spot(k) => self.world.all_volumes.get(k).map(Self::volume_middle),
            Target::Door(k) => self.world.planes.get(k).map(|pl| [pl.p[0] + 0.5 * pl.w * pl.d[0], pl.p[1], pl.p[2] + 0.5 * pl.w * pl.d[2]]),
            // 3.5 behind its Whinny on the far side from the pen.
            Target::Herd => self.herd_target_skipping(&a.claimed_whinnies).map(|(_, w, pen)| {
                let (dx, dz) = (w[0] - pen[0], w[2] - pen[2]);
                let l = dx.hypot(dz).max(1e-6);
                let g = [w[0] + 3.5 * dx / l, w[2] + 3.5 * dz / l];
                let y = self.player.loco.position()[1];
                [g[0], self.world.ground_at(g[0], g[1], y + 3.0).unwrap_or(y), g[1]]
            }),
            Target::Revive(i) => self.others.get(i).map(|o| o.loco.position()),
            Target::Post => a.post,
            Target::Boss(id) => self.characters.iter().find(|c| c.id == id).map(|c| c.position),
            Target::Want(aim) => self.bot_point(aim),
            Target::Onward => onward,
            // Three units beside player 1 (right, behind or left by seat, as `place_seat`).
            Target::Follow(i) => self.others.get(i).map(|o| {
                let (at, f) = (o.loco.position(), o.loco.facing);
                let (rx, rz) = match i {
                    0 => (f[2], -f[0]),
                    1 => (-f[0], -f[2]),
                    _ => (-f[2], f[0]),
                };
                [at[0] + 3.0 * rx, at[1], at[2] + 3.0 * rz]
            }),
        }
    }

    fn autopilot_describe(&self, target: Target, d: f32) -> String {
        let name = |id: u64| self.characters.iter().find(|c| c.id == id).map_or("someone".to_string(), |c| c.name.clone());
        match target {
            Target::None => "looking around".into(),
            Target::Enemy(id) => format!("going after {} ({d:.0} away)", name(id)),
            Target::Item(_) => format!("picking up an item ({d:.0} away)"),
            Target::Talk(id) => format!("going to talk to {} ({d:.0} away)", name(id)),
            Target::Place(k) => format!("exploring: place {k} ({d:.0} away)"),
            Target::Spot(k) => format!("checking a spot (trigger {k}, {d:.0} away)"),
            Target::Door(_) => format!("heading for a door ({d:.0} away)"),
            Target::Herd => format!("herding a Whinny to the pen ({d:.0} to get behind it)"),
            Target::Onward => format!("heading on to the next area ({d:.0} away)"),
            Target::Follow(_) => format!("catching up with player 1 ({d:.0} away)"),
            Target::Revive(_) => format!("going to a fallen player ({d:.0} away)"),
            Target::Post => format!("going to its side ({d:.0} away)"),
            Target::Boss(id) => format!("going after {} ({d:.0} away)", name(id)),
            Target::Want(aim) => self.bot_describe(aim, d),
        }
    }
}
