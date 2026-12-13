//! Things that come and go (docs/EDITOR-ROADMAP.md part 89; this build's own, for the minigames anyone can make): an
//! event's `spawn PIECE ...` puts a copy of one of the level's added things or effects in the world, for a time, moved
//! by a rule, and `despawn` takes copies away. A copy is a new piece of `World::added` (or `World::user_effects`) with
//! an id of its own (`neopets_sim::spawned::SPAWNED_FIRST` up), so the game brings it in, draws it and plays it as it
//! does the piece it copies: `sync_added` brings a character or an item in and puts it where its place says,
//! added_view.rs draws a model or scenery, `user_effects_own` plays an effect. `neopets_sim::spawned` keeps the copies
//! and moves them; this file puts them in, takes them out, counts down their lives and tells the events.
//!
//! A copy goes when its time runs out (the `gone` events of the piece it copies run, the piece's id meaning the copy in
//! their actions), when a `despawn` takes it, when it is picked up or defeated (the piece's `pickup` and `defeat`
//! events run so), when more than `SPAWNED_MOST` stand (the oldest first), when the mode on is retried (part 91), and
//! when the hero leaves the world. None is kept in the saved game. Online (part 57) the host's copies stay the host's:
//! a joiner sees none of them (not built).
use super::*;
use neopets_sim::level_edit::{self as le, Happening, MoveRule, SpawnAt, SpawnCopy};
use neopets_sim::spawned::{self as sp, MoveRun, Spawn};

/// The most copies of characters at once (each is a whole character the game runs): a spawn past it takes the oldest
/// character copy away first.
pub const SPAWNED_CHARACTERS_MOST: usize = 16;
/// How far apart a chasing character stops beyond its body's and the hero's radii.
const CHASE_GAP: f32 = 0.05;

impl World {
    /// Part 89: a copy taken out of this world: out of the added things or effects and the lists, where it stood kept
    /// a while (the actions of its gone event may name it).
    pub(super) fn spawn_out(&mut self, s: &Spawn) {
        let at = self.added.remove(&s.id).map(|a| a.place.at).or_else(|| self.user_effects.remove(&s.id).map(|e| e.place.at));
        self.effects_on.remove(&s.id);
        self.added_moves.retain(|m| m.id != s.id);
        if let Some(at) = at {
            self.gone_places.push_back((s.id, at));
            while self.gone_places.len() > sp::SPAWNED_MOST {
                self.gone_places.pop_front();
            }
        }
        if let Some(l) = s.list {
            if let Some(members) = self.user_lists.get_mut(&l) {
                members.retain(|&m| m != s.id);
                // Its pick was the copy: the newest copy left in it, else a pick again (`lists_step`).
                if self.list_picks.get(&l) == Some(&s.id) {
                    match members.iter().rev().find(|&&m| sp::is_copy(m)) {
                        Some(&m) => {
                            self.list_picks.insert(l, m);
                        }
                        None => {
                            self.list_picks.remove(&l);
                        }
                    }
                }
            }
        }
    }

    /// Part 89: every copy taken out of this world (the hero left it, or the mode was retried).
    pub(super) fn spawns_clear(&mut self) -> usize {
        let all = self.spawned.clear();
        for s in &all {
            self.spawn_out(s);
        }
        self.spawn_by.clear();
        all.len()
    }
}

impl Play {
    /// Part 89: where piece `id` stands now: an added thing (a character where it has walked), a copy, a point, a
    /// block, an effect, or a copy that has just gone.
    pub(super) fn spawn_place(&self, id: u32) -> Option<[f32; 3]> {
        self.user_place(id)
            .or_else(|| self.world.user_effects.get(&id).map(|e| e.place.at))
            .or_else(|| self.world.gone_places.iter().rev().find(|(k, _)| *k == id).map(|(_, p)| *p))
    }

    /// Part 89: a `spawn PIECE ...` (or a bare `spawn` of an added thing or effect): a copy of the piece comes, where
    /// the spawn puts it (else where the piece stands), for its time, moved by its rule, joining its list.
    pub(super) fn spawn_copy(&mut self, x: SpawnCopy) {
        let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
        // A copy of a copy is a copy of the piece it copies.
        let source = self.world.spawned.source_of(x.id).unwrap_or(x.id);
        let added = self.world.added.get(&x.id).cloned();
        let effect = self.world.user_effects.get(&x.id).copied();
        let mut place = match (&added, &effect) {
            (Some(a), _) => a.place,
            (None, Some(e)) => e.place,
            (None, None) => {
                if trace {
                    println!("      SPAWN of {} on tick {}: no added thing or effect {} here", x.id, self.ticks, x.id);
                }
                return;
            }
        };
        // Where a piece stands as it is now (a character where it walked to): else where the piece itself stands.
        if added.is_some() {
            if let Some(p) = self.added_position(x.id) {
                place.at = p.0;
            }
        }
        match x.at {
            Some(SpawnAt::Place(p)) => place.at = p,
            Some(SpawnAt::Hero) => place.at = self.player.loco.position(),
            Some(SpawnAt::Piece(p)) => match self.spawn_place(p) {
                Some(at) => place.at = at,
                None => {
                    if trace {
                        println!("      SPAWN of {} on tick {}: no piece {p} to put it at", x.id, self.ticks);
                    }
                    return;
                }
            },
            None => {}
        }
        // A character copy past the most: the oldest character copy goes first.
        let character = added.as_ref().is_some_and(|a| matches!(a.thing, le::Thing::Character { .. }));
        if character {
            let copies: Vec<Spawn> = self.world.spawned.things.iter().filter(|t| self.world.added.get(&t.id).is_some_and(|a| matches!(a.thing, le::Thing::Character { .. }))).cloned().collect();
            if copies.len() >= SPAWNED_CHARACTERS_MOST {
                let old = copies[0].clone();
                self.world.spawned.remove(old.id);
                self.world.spawn_out(&old);
            }
        }
        let id = self.world.spawned.new_id();
        match (added, effect) {
            (Some(mut a), _) => {
                a.place = place;
                a.hidden = false;
                // Never kept in the saved game: not defeated for good, not for sale; one that moves has no walls, and a
                // character with a mover walks no path of its own.
                a.fight.stays = false;
                a.sale = None;
                if x.moves.is_some() {
                    a.solid = le::Collide::Off;
                    a.walks = None;
                }
                self.world.added.insert(id, a);
            }
            (None, Some(mut e)) => {
                e.place.at = place.at;
                e.off = false;
                self.world.user_effects.insert(id, e);
                if e.once {
                    self.world.effect_fires.push(id);
                } else {
                    self.world.effects_on.insert(id);
                }
                // A burst with no time of its own plays once, and nothing is kept of it (`user_effects_own` lets it go
                // once played).
                if e.once && x.seconds.is_none() {
                    if trace {
                        println!("      SPAWN burst {id} of {source} at {:.1} {:.1} {:.1} on tick {}", place.at[0], place.at[1], place.at[2], self.ticks);
                    }
                    return;
                }
            }
            (None, None) => return,
        }
        let s = Spawn { id, source, list: x.list.filter(|l| self.world.user_lists.contains_key(l)), left: x.seconds.map(sp::ticks), moves: x.moves.clone(), run: MoveRun::default(), born: self.world.visit_tick };
        if let Some(l) = s.list {
            if let Some(members) = self.world.user_lists.get_mut(&l) {
                members.push(id);
            }
            self.world.list_picks.insert(l, id);
        }
        if trace {
            println!(
                "      SPAWN copy {id} of {source} at {:.1} {:.1} {:.1} on tick {}{}{}",
                place.at[0],
                place.at[1],
                place.at[2],
                self.ticks,
                x.seconds.map_or(String::new(), |t| format!(" for {t}")),
                x.moves.as_ref().map_or(String::new(), |m| format!(" {} speed {}", m.rule.word(), m.speed))
            );
        }
        self.test_note(format!("spawned {id} of {source}"));
        if let Some(old) = self.world.spawned.add(s) {
            self.world.spawn_out(&old);
            self.test_note(format!("spawned {} went: more than {} stood", old.id, sp::SPAWNED_MOST));
        }
    }

    /// Part 89: a `despawn`: copy `id` goes, or (an added thing's or effect's id) every copy of it, or (None) every thing
    /// spawned. No `gone` event runs.
    pub(super) fn despawn(&mut self, what: Option<u32>) {
        let out: Vec<Spawn> = match what {
            None => self.world.spawned.clear(),
            Some(id) if sp::is_copy(id) => self.world.spawned.remove(id).into_iter().collect(),
            Some(id) => {
                let ids: Vec<u32> = self.world.spawned.of(id).map(|t| t.id).collect();
                ids.into_iter().filter_map(|k| self.world.spawned.remove(k)).collect()
            }
        };
        for s in &out {
            self.world.spawn_out(s);
        }
        if !out.is_empty() {
            self.test_note(format!("despawned {}", out.iter().map(|s| s.id.to_string()).collect::<Vec<_>>().join(" ")));
        }
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      DESPAWN {} on tick {}: {} went", what.map_or("all".to_string(), |t| t.to_string()), self.ticks, out.len());
        }
    }

    /// Part 89: the copies standing of piece `id` (a copy: 1 while it stands), or (None) every one.
    pub(super) fn spawned_count(&self, id: Option<u32>) -> i32 {
        let n = match id {
            None => self.world.spawned.things.len(),
            Some(id) if sp::is_copy(id) => usize::from(self.world.spawned.get(id).is_some()),
            Some(id) => self.world.spawned.of(id).count(),
        };
        n as i32
    }

    /// Part 89: this tick's pickups and defeats of copies, told as the pieces they copy (the events wait for those),
    /// with the copy each was kept for its event's actions (`spawn_by`).
    pub(super) fn spawn_happenings(&mut self, happened: &mut [Happening]) {
        for h in happened.iter_mut() {
            if let Happening::Pickup(t) | Happening::Defeat(t) = h {
                if let Some(source) = self.world.spawned.source_of(*t) {
                    self.world.spawn_by.insert(source, *t);
                    *t = source;
                }
            }
        }
    }

    /// Part 89: event `id`'s actions, its trigger's piece meaning the copy it happened to (a gone, a pickup or a
    /// defeat of a copy; part 90: the thing a touch or a hit was by, a copy or a list's piece): that put where the
    /// piece is named, but for what a spawn copies (it copies the piece again).
    pub(super) fn named_as(&self, id: u32, trigger: &le::Trigger, actions: Vec<le::Action>) -> Vec<le::Action> {
        let (source, copy) = match trigger {
            le::Trigger::Gone(t) | le::Trigger::Pickup(t) | le::Trigger::Defeat(t) => match self.world.spawn_by.get(t) {
                Some(&c) => (*t, c),
                None => return actions,
            },
            le::Trigger::Touch { .. } | le::Trigger::HitPiece { .. } => match self.world.event_by.get(&id) {
                Some(&(named, thing)) if named != thing => (named, thing),
                _ => return actions,
            },
            _ => return actions,
        };
        actions
            .into_iter()
            .map(|mut a| {
                let keep = match &a {
                    le::Action::SpawnCopy(x) => Some(x.id),
                    le::Action::Spawn { id, .. } => Some(*id),
                    _ => None,
                };
                neopets_sim::prefab::action_ids(&mut a, &mut |x| {
                    if *x == source {
                        *x = copy;
                    }
                });
                match (&mut a, keep) {
                    (le::Action::SpawnCopy(x), Some(k)) => x.id = k,
                    (le::Action::Spawn { id, .. }, Some(k)) => *id = k,
                    _ => {}
                }
                a
            })
            .collect()
    }

    /// Part 89, each tick after the movers: the copies picked up, defeated or taken by the editor let go, the lifetimes
    /// counted down (a copy whose time ran out goes, and its piece's `gone` events run next tick), and the movers a
    /// tick on. Nothing runs under an end screen (part 91). The world the hero left keeps none.
    pub(super) fn spawns_step(&mut self) {
        if let Some(o) = self.other.as_mut() {
            if !o.spawned.things.is_empty() {
                o.spawns_clear();
            }
        }
        if self.world.spawned.things.is_empty() || self.world.end_screen.is_some() {
            return;
        }
        let pack = self.world.pack;
        let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
        // Gone from play: picked up, defeated and fallen, or not to be had (an item the hero can't carry more of).
        let out: Vec<u32> = self
            .world
            .spawned
            .things
            .iter()
            .filter(|t| {
                let here = self.world.added.contains_key(&t.id) || self.world.user_effects.contains_key(&t.id);
                !here || matches!(self.added_here.get(&(pack, t.id)), Some(AddedState::Gone(..)))
            })
            .map(|t| t.id)
            .collect();
        for id in out {
            if let Some(s) = self.world.spawned.remove(id) {
                self.world.spawn_out(&s);
                if trace {
                    println!("      SPAWNED {id} of {} taken out of play on tick {}", s.source, self.ticks);
                }
            }
        }
        // Their time run out.
        for s in self.world.spawned.tick() {
            self.world.spawn_out(&s);
            self.world.spawn_by.insert(s.source, s.id);
            self.happened.push(Happening::Gone(s.source));
            self.test_note(format!("spawned {} of {} gone: its time ran out", s.id, s.source));
            if trace {
                println!("      GONE copy {} of {} on tick {}", s.id, s.source, self.ticks);
            }
        }
        // The movers.
        let hero = self.player.loco.position();
        let mut things = std::mem::take(&mut self.world.spawned.things);
        for t in things.iter_mut() {
            let Some(m) = t.moves.as_ref() else { continue };
            let Some(mut place) = self.world.added.get(&t.id).map(|a| a.place).or_else(|| self.world.user_effects.get(&t.id).map(|e| e.place)) else { continue };
            let (way, looped) = match &m.rule {
                MoveRule::Follow(ids) => match (ids.as_slice(), ids.first().and_then(|p| self.world.user_paths.get(p))) {
                    ([_], Some(path)) => (path.world_points(), path.closed),
                    _ => (ids.iter().filter_map(|p| self.world.user_points.get(p).map(|q| q.at)).collect(), false),
                },
                _ => (Vec::new(), false),
            };
            // A character chases until its body meets the hero's (their radii, which push each other apart: nearer, it
            // would shove him along).
            if m.rule == MoveRule::Chase && t.run.near.is_none() {
                let row = self.added_handle(t.id).and_then(|h| self.characters.iter().find(|c| c.id == h)).and_then(|c| c.row);
                t.run.near = row.map(|r| r.radius + neopets_sim::contact::HERO_RADIUS + CHASE_GAP);
            }
            let world = &self.world;
            sp::step(m, &mut t.run, &mut place, hero, &way, looped, |x, z, from| world.ground_at(x, z, from));
            if let Some(a) = self.world.added.get_mut(&t.id) {
                a.place = place;
            } else if let Some(e) = self.world.user_effects.get_mut(&t.id) {
                e.place = place;
            }
        }
        // (A spawn's actions can't run here: nothing was spawned meanwhile.)
        self.world.spawned.things = things;
    }

    /// Part 89: a retry (part 91) or a new run: every copy taken away, no `gone` event run.
    pub(super) fn spawns_reset(&mut self) {
        let n = self.world.spawns_clear();
        self.world.gone_places.clear();
        if n > 0 {
            self.test_note(format!("{n} spawned things taken away"));
        }
    }

    /// Part 89: a script's `spawned`: each copy standing, oldest first (its id, the piece it copies, where it is, the
    /// seconds it has left, its mover and whether it has landed), or none.
    pub fn spawned_report(&self) -> String {
        let all: Vec<String> = self
            .world
            .spawned
            .things
            .iter()
            .map(|t| {
                let at = self.world.added.get(&t.id).map(|a| a.place.at).or_else(|| self.world.user_effects.get(&t.id).map(|e| e.place.at)).unwrap_or_default();
                let left = t.left.map_or("for good".to_string(), |n| format!("{:.1}s left", n as f32 / 60.0));
                let mover = t.moves.as_ref().map_or(String::new(), |m| format!(" {}{}", m.rule.word(), if t.run.landed { " landed" } else { "" }));
                let list = t.list.map_or(String::new(), |l| format!(" in {l}"));
                format!("{} of {} at {:.1} {:.1} {:.1} {left}{mover}{list}", t.id, t.source, at[0], at[1], at[2])
            })
            .collect();
        if all.is_empty() { "spawned none".to_string() } else { format!("spawned {}: {}", all.len(), all.join("; ")) }
    }
}
