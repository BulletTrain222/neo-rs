//! The level editor's events, quests and worlds in play (docs/LEVEL-EDITOR.md, parts 4 to 6; this build's own
//! feature, from no spec). An event is set off by walking into its area, talking to a character the user added,
//! picking up an item the user added, defeating an added character, entering the world, or its tests coming true;
//! its actions then run in order (`events_step`). Quest values, quests and the `once ever` events are kept with the
//! saved game in a file beside the save (`progress_file`), matched to a save by a hash of the saved slot. The
//! user's own worlds are flat worlds with pack numbers from `USER_WORLDS` (`enter_user_world`).
use super::*;
use neopets_sim::level_edit::{self as le, Action as Do, Event, Happening, Once, Test, Trigger};

/// The first pack number of the user's own worlds, and how many there may be.
pub const USER_WORLDS: u32 = 91_000;
pub const USER_WORLD_COUNT: u32 = 1000;

/// Whether `pack` is one of the user's own worlds.
pub fn is_user_world(pack: u32) -> bool {
    (USER_WORLDS..USER_WORLDS + USER_WORLD_COUNT).contains(&pack)
}

/// How near an added character the hero must stand to talk to it, and how far above or below.
const TALK_REACH: f32 = 4.0;
const TALK_REACH_UP: f32 = 3.0;
/// How long a quest's "New quest" or "Quest complete" note stays up, in ticks.
const BANNER_TICKS: u64 = 4 * 60;
/// The events' progress kept for at most this many saves (the newest).
const PROGRESS_KEPT: usize = 200;

/// The text box's font has the plain letters only; anything else shows as a question mark.
fn box_bytes(t: &str) -> Vec<u8> {
    t.chars().map(|c| if c == '\n' || (' '..='~').contains(&c) { c as u8 } else { b'?' }).collect()
}

/// The file beside a save file that keeps its games' quest progress.
pub fn progress_file(save_file: &str) -> String {
    format!("{save_file}.quests.txt")
}

/// The key a saved slot's progress is kept under: a hash (FNV-1a) of the slot's bytes, which hold its date and time.
pub fn slot_key(slot: &neopets_sim::save::Slot) -> u64 {
    slot.0.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The progress kept for a saved slot (none when there is none).
pub fn progress_for(save_file: &str, slot: &neopets_sim::save::Slot) -> le::Progress {
    let key = slot_key(slot);
    let text = std::fs::read_to_string(progress_file(save_file)).unwrap_or_default();
    let (all, _) = le::Progress::parse_slots(&text);
    all.into_iter().find(|(k, _)| *k == key).map(|(_, p)| p).unwrap_or_default()
}

/// A game's progress kept for the slot just saved (the newest last; the oldest dropped past `PROGRESS_KEPT`).
pub fn keep_progress(save_file: &str, slot: &neopets_sim::save::Slot, progress: &le::Progress) -> Result<(), String> {
    let key = slot_key(slot);
    let path = progress_file(save_file);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let (mut all, _) = le::Progress::parse_slots(&text);
    all.retain(|(k, _)| *k != key);
    if progress.is_empty() && all.is_empty() {
        return Ok(());
    }
    all.push((key, progress.clone()));
    let drop = all.len().saturating_sub(PROGRESS_KEPT);
    all.drain(..drop);
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, le::Progress::write_slots(&all)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

impl Play {
    /// Whether one of an event's tests holds now.
    fn test_holds(&self, t: &Test) -> bool {
        match t {
            Test::Flag { flag, on } => u16::try_from(*flag).is_ok_and(|f| self.state.flag(f)) == *on,
            Test::Value { name, op, n } => op.holds(self.progress.value(name), *n),
            Test::Item { id, op, n } => {
                let held = u16::try_from(*id).ok().and_then(|i| self.state.items.get(&i)).copied().unwrap_or(0);
                op.holds(held.min(i32::MAX as u32) as i32, *n)
            }
            Test::Money { op, n } => op.holds(self.state.neopoints, *n),
            Test::Quest { name, is } => self.progress.quest(name) == *is,
        }
    }

    /// Whether an event may run now: its tests hold, and a `once ever` event hasn't run in this game.
    fn event_ok(&self, id: u32, e: &Event) -> bool {
        !(e.once == Once::Ever && self.progress.ran.contains(&(self.world.pack, id))) && e.tests.iter().all(|t| self.test_holds(t))
    }

    /// The events of the current world: those set off since the last tick queue their actions, which run in order
    /// here (a text waits for its box to close, a wait for its time, and a warp ends the list: main.rs makes the
    /// trip). Nothing runs while a world loads or the hero is down.
    pub(super) fn events_step(&mut self) {
        let happened = std::mem::take(&mut self.happened);
        // The quest note's time runs only while no text box covers it.
        if !self.dialogue_open {
            if let Some((_, left)) = &mut self.quest_banner {
                *left = left.saturating_sub(1);
            }
        }
        if self.job.is_some() || self.player.loco.state == hero_states::DEAD {
            return;
        }
        if !self.world.user_events.is_empty() {
            let feet = self.player.loco.position();
            let events = std::mem::take(&mut self.world.user_events);
            let mut run = std::mem::take(&mut self.world.event_run);
            let ids = run.step(events.iter().map(|(&id, e)| (id, e)), feet, &happened, |id, e| self.event_ok(id, e));
            self.world.event_run = run;
            self.world.user_events = events;
            for id in ids {
                let Some(e) = self.world.user_events.get(&id) else { continue };
                if e.once == Once::Ever {
                    self.progress.ran.insert((self.world.pack, id));
                }
                self.event_queue.extend(e.actions.iter().cloned());
                if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      EVENT {id} of {} ran on tick {} at {:?}: {:?}", self.world.pack, self.ticks, feet, e.actions);
                }
            }
        }
        while !self.dialogue_open && self.edit_warp.is_none() && self.edit_go.is_none() {
            if self.event_wait > 0 {
                self.event_wait -= 1;
                break;
            }
            let Some(a) = self.event_queue.pop_front() else { break };
            let shown = std::env::var_os("NEOPETS_TRACE_EVENTS").is_some().then(|| format!("{a:?}"));
            self.event_action(a);
            if let Some(a) = shown {
                println!("      EVENT ACTION {a} on tick {}: {} NP, items {:?}, values {:?}", self.ticks, self.state.neopoints, self.state.items, self.progress.values);
            }
        }
    }

    /// One event action.
    fn event_action(&mut self, a: Do) {
        let fill = |p: &Play, t: &str| le::fill(t, |n| p.progress.value(n));
        match a {
            Do::Text(t) => {
                let t = fill(self, &t);
                self.open_text(b"", &box_bytes(&t));
            }
            Do::Say { who, text } => {
                let t = fill(self, &text);
                self.open_text(&box_bytes(&who), &box_bytes(&t));
            }
            Do::Show(id) | Do::Hide(id) => {
                if let Some(x) = self.world.added.get_mut(&id) {
                    x.hidden = matches!(a, Do::Hide(_));
                }
            }
            Do::Flag { flag, on } => {
                if let Ok(f) = u16::try_from(flag) {
                    self.state.set(f, on);
                }
            }
            Do::Warp { pack, entry } => {
                self.edit_warp = Some((pack, entry));
                self.event_queue.clear();
            }
            Do::Go { pack, point } => {
                if pack == self.world.pack {
                    self.arrive_point(point);
                } else {
                    self.edit_go = Some((pack, point));
                    self.event_queue.clear();
                }
            }
            Do::Set { name, n } => {
                self.progress.values.insert(name, n);
            }
            Do::Add { name, n } => {
                let v = self.progress.values.entry(name).or_insert(0);
                *v = v.saturating_add(n);
            }
            Do::Give { item, n } => {
                if let (Ok(id), Ok(n)) = (u16::try_from(item), i32::try_from(n)) {
                    self.party_add(id, n);
                }
            }
            Do::Take { item, n } => {
                if let Ok(id) = u16::try_from(item) {
                    if let Some(held) = self.state.items.get_mut(&id) {
                        *held = held.saturating_sub(n);
                        if *held == 0 {
                            self.state.items.remove(&id);
                        }
                    }
                }
            }
            Do::Money(n) => {
                self.state.neopoints = self.state.neopoints.saturating_add(n).max(0);
            }
            // The save screen (main.rs opens it as a save point's press does); the rest wait until it closes.
            Do::Save => {
                self.save_open = true;
            }
            Do::Heal => {
                self.player.hero_hp = self.player.hero_max;
                self.player.hero_mp = self.player.hero_mp_max;
            }
            Do::Quest { name, text } => {
                if self.progress.set_quest(&name, &text) {
                    self.quest_banner = Some((format!("New quest: {name}"), BANNER_TICKS));
                }
            }
            Do::Done(name) => {
                if self.progress.finish(&name) {
                    self.quest_banner = Some((format!("Quest complete: {name}"), BANNER_TICKS));
                }
            }
            Do::Wait(s) => {
                self.event_wait = (s * 60.0).round().max(0.0) as u32;
            }
        }
    }

    /// The hero put on entry record `entry` of the current world, on the ground there (a warp event); nothing when
    /// there is no such record.
    pub fn arrive_entry(&mut self, entry: usize) {
        let Some(&(l, g)) = self.world.entries.get(entry) else { return };
        self.arrive_at(l, g);
    }

    /// The hero put on an entry point the user placed in the current world (a `go` action). Returns whether there is
    /// one.
    pub fn arrive_point(&mut self, point: u32) -> bool {
        let Some(place) = self.world.user_points.get(&point).copied() else { return false };
        let f = place.axes()[2];
        self.arrive_at(place.at, [f[0], 0.0, f[2]]);
        true
    }

    fn arrive_at(&mut self, l: [f32; 3], g: [f32; 3]) {
        let y = self.ground_in(self.world.pack, l[0], l[2], l[1] + 4.0).unwrap_or(l[1]);
        self.arrive(([l[0], y, l[2]], g));
        // Landing in an event area isn't walking into it.
        let feet = self.player.loco.position();
        let w = &mut self.world;
        w.event_run.arrived(w.user_events.iter().map(|(&id, e)| (id, e)), feet);
    }

    /// The interaction chooser's talk to a character the user added that a talk event names: within `TALK_REACH`
    /// and not behind the hero, the nearest offers "Talk", and Square sets its talk events off (the character turns
    /// to the hero). Returns whether one was offered (it claims the press).
    pub(super) fn edit_talk_step(&mut self) -> bool {
        let pack = self.world.pack;
        let talk: std::collections::BTreeSet<u32> = self.world.user_events.values().filter_map(|e| if let Trigger::Talk(t) = e.trigger { Some(t) } else { None }).collect();
        if talk.is_empty() {
            return false;
        }
        let (hero, f) = (self.player.loco.position(), self.player.loco.facing);
        let mut best: Option<(f32, u32, u64)> = None;
        for (&(p, id), st) in &self.added_here {
            let AddedState::Here(_, handle, _) = st else { continue };
            if p != pack || !talk.contains(&id) {
                continue;
            }
            let Some(c) = self.characters.iter().find(|c| c.id == *handle && c.dying.is_none() && !c.inactive) else { continue };
            let (dx, dz) = (c.position[0] - hero[0], c.position[2] - hero[2]);
            let d = dx.hypot(dz);
            if d > TALK_REACH || (c.position[1] - hero[1]).abs() > TALK_REACH_UP || (d > 0.75 && (dx * f[0] + dz * f[2]) / d < -0.2) {
                continue;
            }
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, id, *handle));
            }
        }
        let Some((_, id, handle)) = best else { return false };
        self.talk_prompt = true;
        if self.square_now {
            self.square_now = false;
            self.happened.push(Happening::Talk(id));
            // The two turn to face each other.
            if let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) {
                let (dx, dz) = (hero[0] - c.position[0], hero[2] - c.position[2]);
                let d = dx.hypot(dz);
                if d > 1e-3 {
                    c.facing = [dx / d, 0.0, dz / d];
                    self.player.loco.facing = [-dx / d, 0.0, -dz / d];
                }
            }
        }
        true
    }

    /// The quest list for the screen: each quest's name, its step's text with the values put in, and whether done;
    /// in the order they were started.
    pub fn quest_lines(&self) -> Vec<(String, String, bool)> {
        self.progress.quests.iter().map(|q| (q.name.clone(), le::fill(&q.text, |n| self.progress.value(n)), q.done)).collect()
    }

    /// Each tick: the added characters given a walking path (`Added::walks`), other than enemies (which patrol it by
    /// their own state, `added_loaded`), walk along it as a script walk does, from the sample nearest them, on to its
    /// end and back (a loop: round). The next sample is taken before the walk arrives, so the walk clip runs on. They
    /// stand while a text box is open, and a townsfolk stops for the hero in front of it as on a script walk.
    pub(super) fn path_walk_step(&mut self) {
        let pack = self.world.pack;
        // The added enemies: a changed path makes the patrol again; given a path or losing it, the enemy is brought
        // in again (its patrol state is chosen when it is bound), by `sync_added` next tick.
        self.enemy_paths.retain(|h, _| self.characters.iter().any(|c| c.id == *h));
        let enemies: Vec<((u32, u32), u64, Option<le::Path>)> = self
            .added_here
            .iter()
            .filter_map(|(&(p, id), st)| match st {
                AddedState::Here(_, handle, _) if p == pack && self.enemy_paths.contains_key(handle) => {
                    let now = self.world.added.get(&id).and_then(|a| self.world.user_paths.get(&a.walks?)).cloned();
                    Some(((p, id), *handle, now))
                }
                _ => None,
            })
            .collect();
        for (key, handle, now) in enemies {
            let was = &self.enemy_paths[&handle];
            if *was == now {
                continue;
            }
            let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { continue };
            if c.dying.is_some() {
                continue;
            }
            match (was.is_some(), now.as_ref().and_then(|p| patrol_on(p, c.position))) {
                (true, Some(patrol)) => {
                    if let Some(e) = c.enemy.as_mut() {
                        e.patrol = Some(patrol);
                    }
                    self.enemy_paths.insert(handle, now);
                }
                (false, None) => {
                    self.enemy_paths.insert(handle, now);
                }
                _ => {
                    self.characters.retain(|c| c.id != handle);
                    self.enemy_paths.remove(&handle);
                    self.added_here.remove(&key);
                }
            }
        }
        let walking: Vec<(u64, u32)> = self
            .added_here
            .iter()
            .filter_map(|(&(p, id), st)| match st {
                AddedState::Here(_, handle, _) if p == pack => Some((*handle, self.world.added.get(&id)?.walks?)),
                _ => None,
            })
            .collect();
        self.path_walkers.retain(|h, _| walking.iter().any(|w| w.0 == *h));
        let stand = self.dialogue_open || self.job.is_some();
        for (handle, pid) in walking {
            let Some(path) = self.world.user_paths.get(&pid) else {
                self.path_walkers.remove(&handle);
                continue;
            };
            let Some(c) = self.characters.iter_mut().find(|c| c.id == handle) else { continue };
            if c.enemy.is_some() || c.dying.is_some() || c.inactive {
                continue;
            }
            // A new walk when the path was changed (the editor) or there was none.
            if self.path_walkers.get(&handle).is_none_or(|(was, _)| was != path) {
                match le::PathWalker::new(path, c.position) {
                    Some(w) => {
                        self.path_walkers.insert(handle, (path.clone(), w));
                    }
                    None => continue,
                }
            }
            let Some((_, walk)) = self.path_walkers.get_mut(&handle) else { continue };
            if stand {
                if c.script_walk.take().is_some() {
                    c.anim.play(c.idle);
                }
                continue;
            }
            let near = |t: [f32; 3]| (t[0] - c.position[0]).hypot(t[2] - c.position[2]) < 1.2;
            // A few samples at most a tick (a walker placed far off the route catches up a sample at a time).
            for _ in 0..4 {
                if !near(walk.target()) {
                    break;
                }
                walk.advance();
            }
            c.held = true;
            c.script_walk = Some((walk.target(), None, 0.3));
        }
    }

    /// The "New quest" or "Quest complete" note while it lasts.
    pub fn quest_banner_text(&self) -> Option<&str> {
        self.quest_banner.as_ref().filter(|(_, left)| *left > 0).map(|(t, _)| t.as_str())
    }

    /// Go to one of the user's own worlds (a flat world of its own, `enter_flat`), keeping the game (story flags,
    /// items, Neopoints, quests): at entry point `point` when there is one, else at its start.
    pub fn enter_user_world(&mut self, pack: u32, point: Option<u32>) {
        self.enter_flat(pack);
        if let Some(p) = point {
            self.arrive_point(p);
        }
    }

    /// Where the hero is, when it's one of the user's worlds (kept with a save, which names only the disc's worlds).
    pub fn user_world_place(&self) -> Option<(u32, [f32; 3], f32)> {
        if !is_user_world(self.world.pack) {
            return None;
        }
        let (p, f) = (self.player.loco.position(), self.player.loco.facing);
        Some((self.world.pack, p, f[0].atan2(f[2]).to_degrees()))
    }

    /// A loaded game that was saved in one of the user's worlds goes back there, to the saved place.
    pub fn return_to_user_world(&mut self) {
        let Some((pack, at, yaw)) = self.progress.world else { return };
        if !is_user_world(pack) || !crate::level_editor::path(pack).exists() {
            return;
        }
        self.enter_flat(pack);
        let r = yaw.to_radians();
        self.arrive_at(at, [r.sin(), 0.0, r.cos()]);
    }
}

/// An enemy's patrol along a walking path (its own state 6), from where it is: round a loop from the sample nearest
/// it, else to the end and back from the end nearer it; no pause at the points and no random stops.
pub(super) fn patrol_on(path: &le::Path, from: [f32; 3]) -> Option<neopets_sim::npc::Patrol> {
    let walk = le::PathWalker::new(path, from)?;
    let mut points = walk.route.clone();
    if path.closed {
        points.rotate_left(walk.index);
    } else if walk.index > points.len() / 2 {
        points.reverse();
    }
    Some(neopets_sim::npc::Patrol::new(points, [0, u32::from(!path.closed), 0, 0, 0, 0, 0, 0]))
}
