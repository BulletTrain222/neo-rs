//! Enemy encounters of the level editor (docs/EDITOR-ROADMAP.md part 28; this build's own feature, from no spec):
//! spawners (`le::Spawner`) that bring copies of a disc character record in waves, and what an enemy drops and
//! keeps when it falls (`le::Fight`). A spawned enemy is the game's own character, bound as the level editor binds
//! an added one, and comes at the hero as a summoned enemy does (SPEC-0029 Behavior 31's start in agro).
use super::*;
use neopets_sim::level_edit::{self as le, Happening};

/// The characters slot spawned enemies are bound in (no region of the world: no entity id, so none of the game's
/// own kill memory).
pub(super) const SPAWN_SLOT: u8 = 247;

/// A spawner's state this visit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnRun {
    /// Started (the hero walked in, or a `spawn` action), and not stopped.
    pub on: bool,
    /// The wave under way, from 1 (0 before the first).
    pub wave: u32,
    /// Brought in this wave.
    pub made: u32,
    /// Its characters standing.
    pub live: Vec<u64>,
    /// The tick the next may come (after a wave's rest, or the gap between enemies).
    pub next: u64,
    /// All its waves cleared.
    pub done: bool,
    /// Its character's region asked for.
    pub asked: bool,
}

/// A character record copied by spawners: its placement, model, animations, monster row and tuning.
pub type Kit = (neopets_data::region::Placement, ModelData, HeroAnim, Option<neopets_data::monster::Row>, Option<neopets_data::monster::Tuning>);

impl Play {
    /// Whether a character has fallen: dying, or an enemy the game's own dead test calls dead.
    pub(super) fn has_fallen(c: &Character) -> bool {
        c.dying.is_some() || c.enemy.as_ref().is_some_and(|e| e.is_dead())
    }

    /// The kill memory's world number for world `pack` (a world on a disc world's land keeps the user's world's).
    pub(super) fn memory_pack(&self, pack: u32) -> u32 {
        [&self.world].into_iter().chain(self.other.as_ref()).find(|w| w.pack == pack).and_then(|w| w.land_of).unwrap_or(pack)
    }

    /// A region asked for by a spawner arrives: the records its spawners in that world copy are kept.
    #[allow(clippy::type_complexity)]
    pub(super) fn spawn_kit_loaded(&mut self, pack: u32, region: u32, loaded: Vec<Kit>) {
        let Some(w) = [&mut self.world].into_iter().chain(self.other.as_mut()).find(|w| w.pack == pack) else { return };
        let wanted: Vec<u32> = w.user_spawners.values().filter(|x| x.region == region).map(|x| x.ordinal).collect();
        for ordinal in wanted {
            match loaded.iter().find(|l| l.0.ordinal == ordinal as usize) {
                Some(kit) => {
                    w.spawn_kits.insert((region, ordinal), kit.clone());
                }
                None => self.last_boss = format!("level editor: no character {ordinal} in region {region} for a spawner"),
            }
        }
    }

    /// Each tick, before the events: each spawner of the current world starts when the hero first walks into its
    /// area this visit (unless it waits for a `spawn` action), brings its next enemy when the gap has passed and
    /// fewer than its most stand, and tells each wave cleared; and the fallen spawned enemies drop their things.
    pub(super) fn spawner_step(&mut self, happened: &mut Vec<Happening>) {
        self.spawned_falls_step();
        if self.world.user_spawners.is_empty() {
            return;
        }
        let pack = self.world.pack;
        let memory = self.memory_pack(pack);
        let feet = self.player.loco.position();
        let trace = std::env::var_os("NEOPETS_TRACE_EVENTS").is_some();
        let ids: Vec<u32> = self.world.user_spawners.keys().copied().collect();
        for id in ids {
            let Some(x) = self.world.user_spawners.get(&id).cloned() else { continue };
            let mut run = self.world.spawn_runs.remove(&id).unwrap_or_default();
            if x.fight.stays && self.progress.dead.contains(&(memory, id)) {
                run.done = true;
                run.on = false;
            }
            if !run.on && !run.done && run.wave == 0 && !x.off && x.contains(feet) {
                run.on = true;
            }
            run.live.retain(|h| self.characters.iter().any(|c| c.id == *h && !Self::has_fallen(c)));
            if trace && run.on && !run.done && self.ticks % 120 == 0 {
                let kit = self.world.spawn_kits.contains_key(&(x.region, x.ordinal));
                println!("      SPAWNER {id} wave {} made {} of {} live {:?} next {} kit {kit} on tick {}", run.wave, run.made, x.count, run.live, run.next, self.ticks);
            }
            if run.on && !run.done {
                if !self.world.spawn_kits.contains_key(&(x.region, x.ordinal)) {
                    if !run.asked {
                        run.asked = true;
                        self.region_wanted.push((pack, SPAWN_SLOT, x.region));
                    }
                } else if run.wave == 0 {
                    run.wave = 1;
                    run.made = 0;
                    run.next = self.ticks;
                } else if run.made < x.count {
                    if self.ticks >= run.next && (run.live.len() as u32) < x.most() {
                        if let Some(h) = self.spawn_one(&x, id) {
                            run.live.push(h);
                            if trace {
                                let at = self.characters.iter().find(|c| c.id == h).map_or([0.0; 3], |c| c.position);
                                println!("      SPAWN {id} wave {} enemy {} at {:.1},{:.1},{:.1} on tick {}", run.wave, run.made + 1, at[0], at[1], at[2], self.ticks);
                            }
                        }
                        // One that couldn't come counts too, so a wave always ends.
                        run.made += 1;
                        run.next = self.ticks + (x.every * 60.0).round().max(1.0) as u64;
                    }
                } else if run.live.is_empty() {
                    happened.push(Happening::Cleared(id, run.wave));
                    if trace {
                        println!("      CLEARED {id} wave {} of {} on tick {}", run.wave, x.waves, self.ticks);
                    }
                    if run.wave >= x.waves {
                        run.done = true;
                        run.on = false;
                        if x.fight.stays {
                            self.progress.dead.insert((memory, id));
                        }
                    } else {
                        run.wave += 1;
                        run.made = 0;
                        run.next = self.ticks + (x.rest * 60.0).round() as u64;
                    }
                }
            }
            self.world.spawn_runs.insert(id, run);
        }
    }

    /// One enemy of spawner `x` (id `spawner`) at a random place in its area, on the ground there unless it flies,
    /// facing the hero and coming at him. None while its record hasn't arrived.
    fn spawn_one(&mut self, x: &le::Spawner, spawner: u32) -> Option<u64> {
        let (mut pl, model, anim, row, tuning) = self.world.spawn_kits.get(&(x.region, x.ordinal))?.clone();
        let h = x.place.size[1];
        let p = self.spawn_spot(x);
        let grounded = row.as_ref().is_none_or(|r| r.can_fly == 0);
        let y = if grounded { self.world.ground_at(p[0], p[2], p[1] + h).unwrap_or(p[1]) } else { p[1] };
        let hero = self.player.loco.position();
        let (dx, dz) = (hero[0] - p[0], hero[2] - p[2]);
        let l = dx.hypot(dz).max(1e-6);
        pl.position = [p[0], y, p[2]];
        pl.facing = [dx / l, 0.0, dz / l];
        pl.summon = false;
        pl.ai_code = 0;
        pl.emerge_distance = 0.0;
        pl.words = [u32::MAX, 0, 0, 0, 0, 0, 0, 0];
        pl.alarm = x.fight.alarm.unwrap_or(0xFF);
        pl.drop = -1;
        let id = self.bind_character(self.world.pack, SPAWN_SLOT, u32::MAX, pl, (model, anim, row, tuning), None);
        let rng = &mut self.rng;
        if let Some(c) = self.characters.iter_mut().find(|c| c.id == id) {
            c.inactive = false;
            c.deactivated = false;
            if let Some(a) = c.enemy.as_mut().and_then(|e| e.summoned(false, hero, rng)) {
                c.anim.play(a);
            }
        }
        self.spawned_by.insert(id, (self.world.pack, spawner));
        Some(id)
    }

    /// Where spawner `x`'s next enemy comes: a random place in its area, one the world's walking mesh holds when the
    /// world has one and some of the area is on it (part 58: enemies off the mesh stand where they come, as bandits
    /// put in Meridell Village's river did), else the first place drawn.
    fn spawn_spot(&mut self, x: &le::Spawner) -> [f32; 3] {
        let [w, _, d] = x.place.size;
        let [ax, _, az] = x.place.axes();
        let mut first = None;
        for _ in 0..16 {
            let (u, v) = (self.rng.frange(-0.5, 0.5) * w, self.rng.frange(-0.5, 0.5) * d);
            let p = [x.place.at[0] + ax[0] * u + az[0] * v, x.place.at[1], x.place.at[2] + ax[2] * u + az[2] * v];
            if self.world.navmeshes.is_empty() || neopets_sim::navbuild::pick(&self.world.navmeshes, p).is_some() {
                return p;
            }
            first.get_or_insert(p);
        }
        first.unwrap_or(x.place.at)
    }

    /// The spawned enemies that fell since the last tick drop their spawner's things (once each).
    fn spawned_falls_step(&mut self) {
        if self.spawned_by.is_empty() {
            return;
        }
        let mut fell = Vec::new();
        self.spawned_by.retain(|h, (pack, spawner)| match self.characters.iter().find(|c| c.id == *h) {
            Some(c) if Self::has_fallen(c) => {
                fell.push((*pack, *spawner, c.position));
                false
            }
            Some(_) => true,
            None => false,
        });
        for (pack, spawner, at) in fell {
            let fight = [&self.world].into_iter().chain(self.other.as_ref()).find(|w| w.pack == pack).and_then(|w| w.user_spawners.get(&spawner)).map(|x| x.fight.clone());
            if let Some(f) = fight {
                self.fight_fall(pack, at, &f);
            }
        }
    }

    /// What a fallen enemy drops where it fell: each drop that its chance lets through, flying out as the game's
    /// dropped items do, and its NeoPoints as the game's coins (SPEC-0021 Coin pickups, split as an enemy's carried
    /// NeoPoints are).
    pub(super) fn fight_fall(&mut self, pack: u32, at: [f32; 3], fight: &le::Fight) {
        let mut dropped = Vec::new();
        for &(item, chance) in &fight.drops {
            if chance < 100 && self.rng.next_u32() % 100 >= u32::from(chance) {
                continue;
            }
            let Ok(id) = u16::try_from(item) else { continue };
            let spawn = neopets_sim::items::Spawn { id, point: at, placed: false, charm: self.item_kind(id) == 17, s0: 0.25, s1: 1.0, delay: 0.0, larg: -1.0, direction: None, flag: 0, map: 0, price: 0 };
            if self.spawn_item(pack, spawn) {
                dropped.push(id);
            }
        }
        if fight.money > 0 {
            let spawn = |id: u16| neopets_sim::items::Spawn { id, point: at, placed: false, charm: false, s0: 0.25, s1: 1.0, delay: 0.0, larg: -1.0, direction: None, flag: 0, map: 0, price: 0 };
            for id in neopets_sim::items::coin_split(fight.money.min(le::FIGHT_MONEY) as i32, &self.coins.0, &self.coins.1) {
                self.spawn_item(pack, spawn(id));
            }
        }
        if std::env::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      FALL at {:.1},{:.1},{:.1} on tick {}: items {dropped:?}, {} NP", at[0], at[1], at[2], self.ticks, fight.money);
        }
    }

    /// How many of spawner `id`'s enemies stand (an added character: 1 while it stands, else 0).
    pub(super) fn alive_count(&self, id: u32) -> i32 {
        if self.world.user_spawners.contains_key(&id) {
            return self.world.spawn_runs.get(&id).map_or(0, |r| r.live.iter().filter(|h| self.characters.iter().any(|c| c.id == **h && !Self::has_fallen(c))).count() as i32);
        }
        i32::from(self.added_standing(id).is_some())
    }

    /// An added character's health (0 once it has fallen or is gone).
    pub(super) fn added_hp(&self, id: u32) -> i32 {
        self.added_standing(id).map_or(0, |c| c.hp.max(0))
    }

    /// An added character of the current world while it stands.
    pub(super) fn added_standing(&self, id: u32) -> Option<&Character> {
        match self.added_here.get(&(self.world.pack, id)) {
            Some(AddedState::Here(_, h, _)) => self.characters.iter().find(|c| c.id == *h && !Self::has_fallen(c)),
            _ => None,
        }
    }
}
