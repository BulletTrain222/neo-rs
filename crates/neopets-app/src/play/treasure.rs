//! Buried treasure and the game's placing rules in the level editor's worlds (docs/EDITOR-ROADMAP.md part 48): the
//! `dig` pieces, dug up as the game's dig sites are (SPEC-0051 section 10), their maps given by the level's Treasure
//! Maps and `map` actions; the added items picked up staying gone in the saved game; the game's region-load vetoes
//! (SPEC-0021 Pickup dispatch: the once-per-area items, the equipment, item 126, a held map, the carry limit) for the
//! level's added items, with the once-per-area items of the user's worlds kept in the saved game's progress; and the
//! clover beds' find (SPEC-0021 Clover patches, SPEC-0060 section 10), in every world.
use super::*;
use neopets_sim::level_edit::{self as le, DigIs, Happening};

/// A dig site of the disc as the user's dig sites use it, read from its own world by `added_view::sync_digs`: its
/// chest-like parts (`quests::ChestSource`: the placed objects with their rest matrices, the hero's locator, the dig
/// sphere, the two cameras), each object's own clip (SPEC-0051 section 10: [0] undug, [1] the reveal, [2]
/// the dug look), and its marker (the group's placed effect: the effect, its frame and its point in that world).
#[derive(Clone, Debug, Default)]
pub struct DigSource {
    pub site: quests::ChestSource,
    pub motions: Vec<neopets_sim::object::Motion>,
    pub marker: Option<(i32, [[f32; 3]; 3], [f32; 3])>,
}

impl DigSource {
    /// Object k's matrix in the disc site's world at clip time `t` (as `ChestSource::object_matrix`, each object by its
    /// own clip).
    pub fn object_matrix(&self, k: usize, t: f32) -> Option<[f32; 16]> {
        let (_, rest) = self.site.objects.get(k)?;
        let Some(m) = self.motions.get(k).filter(|m| m.keys > 0) else { return Some(*rest) };
        let (q, root, scale) = m.sample(t);
        let r = neopets_sim::object::rotation(q);
        let c = |k: usize| r[k].map(|v| v * scale[k]);
        let (c0, c1, c2) = (c(0), c(1), c(2));
        Some([c0[0], c0[1], c0[2], 0.0, c1[0], c1[1], c1[2], 0.0, c2[0], c2[1], c2[2], 0.0, rest[12] + root[0], rest[13] + root[1], rest[14] + root[2], 1.0])
    }

    /// The seconds object k's clip runs (0 with none).
    pub fn length(&self, k: usize) -> f32 {
        self.motions.get(k).map_or(0.0, |m| m.duration())
    }

    /// Its locator at a user's dig's place: P (the hero's dig point) and D (the way he digs, level), as the game's
    /// dig reads them (SPEC-0051 section 10); a site with no locator digs from the place itself, along its turn.
    pub fn locator(&self, d: &le::Dig) -> ([f32; 3], [f32; 3]) {
        let frame = self.site.frame(&d.place);
        let level = |f: bevy::math::Vec3| bevy::math::Vec3::new(f.x, 0.0, f.z).normalize_or(bevy::math::Vec3::Z).to_array();
        match self.site.locator {
            Some((l, f)) => (frame.transform_point3(l.into()).to_array(), level(frame.transform_vector3(f.into()))),
            None => (d.place.at, level(d.place.axes()[2].into())),
        }
    }

    /// Its dig sphere at a user's dig's place (the disc site's: radius 4.0 at P + 1.31 D on every live site), sized
    /// with the place.
    pub fn sphere(&self, d: &le::Dig) -> ([f32; 3], f32) {
        let scale = d.place.size.iter().copied().fold(0.0f32, f32::max).max(0.01);
        match self.site.sphere {
            Some((c, r)) => (self.site.frame(&d.place).transform_point3(c.into()).to_array(), r * scale),
            None => {
                let (p, f) = self.locator(d);
                ([p[0] + 1.31 * f[0], p[1], p[2] + 1.31 * f[2]], 4.0 * scale)
            }
        }
    }
}

/// Part 48's state of the play.
#[derive(Default)]
pub struct Treasure {
    /// The disc's dig sites read for the user's, by (world, group); None for one not found.
    pub sources: HashMap<(u32, u32), Option<std::sync::Arc<DigSource>>>,
    /// The digs under way or done this visit, by (the world's memory pack, id): the tick each started.
    pub open: HashMap<(u32, u32), u64>,
    /// The ticks the hero has stood in each of this world's dig spheres, by id.
    contact: HashMap<u32, u32>,
    /// The markers' effect objects, by (world, id).
    fx: HashMap<(u32, u32), usize>,
    /// The clover beds that have given their find this load, by (world, patch).
    found: std::collections::HashSet<(u32, usize)>,
    /// The plants rustling: each one's effect object, and its world, patch and place in it.
    rustles: Vec<(usize, (u32, usize, usize))>,
    /// The player pushes the stick this tick (the clover beds' test, SPEC-0021 Clover patches step 1).
    pub pushing: bool,
    /// NEOPETS_TRACE_EVENTS: the markers on, and the digs whose spheres were told, by (world, id).
    shown: std::collections::HashSet<(u32, u32)>,
    told: std::collections::HashSet<(u32, u32)>,
}

/// The once-per-area items (SPEC-0021 Stat-up items).
const ONCE_PER_AREA: [u16; 5] = [19, 20, 151, 154, 174];

impl Play {
    /// Once-per-area item `id` gained in area `area` (SPEC-0021 Stat-up items step 6): false when it was gained there
    /// before. One of the user's worlds keeps it in the saved game's progress (the save's sets hold the disc's worlds
    /// only).
    pub(super) fn once_gain(&mut self, id: u16, area: u32) -> bool {
        let new = self.once.insert((id, area));
        if new && quests::is_user_world(area) {
            self.progress.stats.insert((area, id as u32));
        }
        new
    }

    /// The once-per-area items of the user's worlds kept in the saved game's progress, after a load.
    pub fn once_from_progress(&mut self) {
        for &(area, id) in &self.progress.stats {
            if let Ok(id) = u16::try_from(id).map_err(|_| ()).and_then(|i| if ONCE_PER_AREA.contains(&i) { Ok(i) } else { Err(()) }) {
                self.once.insert((id, area));
            }
        }
    }

    /// The once-per-area marks carried from one world's play to the next (a warp, a trip onto a land).
    pub fn carry_once(&mut self, old: &Play) {
        self.once = old.once.clone();
    }

    /// Where dig site `id` of this world stands (the `dig ID new|held|dug` test).
    pub(super) fn dig_is(&self, id: u32) -> DigIs {
        let pack = self.edit_pack();
        if self.progress.ran.contains(&(pack, id)) {
            DigIs::Dug
        } else if self.progress.maps.contains(&(pack, id)) {
            DigIs::Held
        } else {
            DigIs::New
        }
    }

    /// A dig site's map given (the `map` action, a level's Treasure Map picked up or bought): as the game's map add
    /// (SPEC-0021 Treasure maps; `map_held`), cue 159 when it wasn't held; its marker shows from the next tick.
    pub(super) fn give_dig_map(&mut self, world: Option<u32>, dig: u32) {
        let w = world.unwrap_or_else(|| self.edit_pack());
        let new = self.progress.maps.insert((w, dig));
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      MAP of dig {dig} of world {w} given on tick {}{}", self.ticks, if new { "" } else { " (held already)" });
        }
        self.last_pickup = format!("map of dig {dig} of world {w} given on tick {}{}", self.ticks, if new { "" } else { " (held already)" });
        if new {
            self.cue(159);
        }
    }

    /// The game's region-load vetoes (SPEC-0021 Pickup dispatch and Spawning) for added item `id` (item `item`) of world
    /// `pack`: an equipment item that ranks no higher than the active hero's, a once-per-area item gained in that area,
    /// item 126 held, an item at its carry limit, and a Treasure Map whose dig's map is held. One vetoed isn't put
    /// down this visit.
    pub(super) fn added_vetoed(&self, pack: u32, id: u32, item: u16) -> bool {
        if self.vetoed(item, pack) || self.at_carry_limit(item) {
            return true;
        }
        if item != level::TREASURE_MAP {
            return false;
        }
        let memory = self.memory_pack(pack);
        let world = [&self.world].into_iter().chain(self.other.as_ref()).find(|w| w.pack == pack);
        world.and_then(|w| w.user_digs.iter().find(|(_, d)| d.map == Some(id))).is_some_and(|(&dig, _)| self.progress.maps.contains(&(memory, dig)))
    }

    /// The level's added items just picked up (not bought) kept gone in the saved game (`Progress::taken`), but for a
    /// find or targets game's things, which its start brings back.
    pub(super) fn keep_taken(&mut self, picked: Vec<(u32, u32)>) {
        for (pack, id) in picked {
            // Part 89: a thing spawned is never kept.
            if neopets_sim::spawned::is_copy(id) {
                continue;
            }
            let Some(w) = [&self.world].into_iter().chain(self.other.as_ref()).find(|w| w.pack == pack) else { continue };
            let game = w.user_games.values().any(|g| matches!(&g.kind, le::GameKind::Find { things, .. } | le::GameKind::Targets { things, .. } if things.contains(&id)));
            if !game {
                let memory = w.land_of.unwrap_or(w.pack);
                self.progress.taken.insert((memory, id));
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      TAKEN item {id} of {memory} on tick {}", self.ticks);
                }
            }
        }
    }

    /// The level's added item that world item `token` of world `pack` is, if it is one.
    pub(super) fn added_token(&self, pack: u32, token: u32) -> Option<u32> {
        self.added_here.iter().find_map(|(k, s)| match s {
            AddedState::Here(le::Thing::Item { .. }, h, _) if k.0 == pack && *h == token as u64 => Some(k.1),
            _ => None,
        })
    }

    /// A Treasure Map picked up or bought (SPEC-0021 Treasure maps): when it is the level's added item, the map of the
    /// dig that names it is given (none: nothing; never the game's own map 1), and true is returned.
    pub(super) fn user_map_pickup(&mut self, pack: u32, token: u32) -> bool {
        let Some(id) = self.added_token(pack, token) else { return false };
        let world = [&self.world].into_iter().chain(self.other.as_ref()).find(|w| w.pack == pack);
        let dig = world.and_then(|w| w.user_digs.iter().find(|(_, d)| d.map == Some(id)).map(|(&k, _)| k));
        match dig {
            Some(dig) => {
                let memory = self.memory_pack(pack);
                self.give_dig_map(Some(memory), dig);
            }
            None => self.last_pickup = format!("picked up added Treasure Map {id}, which no dig names, on tick {}", self.ticks),
        }
        true
    }

    /// The user's dig sites a tick on, after the hero's update (SPEC-0051 section 10, When a dig starts): the hero's
    /// body in a site's sphere for a second tick running, with its map held, not dug and no dig under way, starts the
    /// dig. No button, prompt or hero state is asked for; a text box holds it. In co-op, any standing player's body
    /// counts (the multiplayer sweep, 2026-12-16: player 2 on a site did nothing), and player 1 is brought to dig it, as
    /// at a user's chest player 2 opens; NEOPETS_COOP_LEVEL=0 is the old rule (player 1's only).
    pub(super) fn user_dig_step(&mut self) {
        if self.world.user_digs.is_empty() {
            self.treasure.contact.clear();
            return;
        }
        let pack = self.edit_pack();
        let coop_level = crate::envs::var("NEOPETS_COOP_LEVEL").map_or(true, |v| v.trim() != "0");
        let feet: Vec<[f32; 3]> = std::iter::once(self.player.loco.position())
            .chain(self.others.iter().filter(|o| coop_level && o.down.is_none()).map(|o| o.loco.position()))
            .collect();
        let digs: Vec<(u32, le::Dig)> = self.world.user_digs.iter().map(|(&id, d)| (id, *d)).collect();
        self.treasure.contact.retain(|id, _| digs.iter().any(|(k, _)| k == id));
        for (id, d) in digs {
            let Some(src) = self.treasure.sources.get(&(d.pack, d.group)).cloned().flatten() else { continue };
            let (centre, radius) = src.sphere(&d);
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() && self.treasure.told.insert((self.world.pack, id)) {
                let (p, f) = src.locator(&d);
                println!("      DIG {id} of {pack}: sphere at {centre:?} radius {radius}, dug from {:?} facing {f:?}", [p[0] - 2.2 * f[0], p[1], p[2] - 2.2 * f[2]]);
            }
            let sphere = neopets_sim::trigger::Volume { kind: 1, flags: 8, mask: 0xFFFF, index: 0, surface: 0, shape: neopets_sim::trigger::Shape::Sphere { centre, radius } };
            let touching = feet.iter().any(|&f| sphere.touches(f));
            let n = self.treasure.contact.entry(id).or_default();
            *n = if touching { n.saturating_add(1) } else { 0 };
            if *n < 2 || self.progress.ran.contains(&(pack, id)) || self.treasure.open.contains_key(&(pack, id)) || !self.progress.maps.contains(&(pack, id)) || self.dialogue_open {
                continue;
            }
            self.user_dig_start(id, d, &src);
        }
    }

    /// The dig sequence (SPEC-0051 section 10, steps 1 to 13) at a user's dig site: the hero to P - 2.2 D facing D,
    /// held, holstered and the HUD reset; camera 0; the marker off; effect 4036 at P + 2.9 D; the camera shake; the
    /// undug clip (object 0), then the reveal (objects 2 and 1, object 1 playing), timed by `dig_object_time`; a
    /// tick, effect 790 at P + 2.9 D facing D; a second, camera 1 and the hero's animation 186; the reward from P +
    /// 2.2 D along -D; two seconds, the normal camera and the hero let go; then dug in the saved game.
    fn user_dig_start(&mut self, id: u32, d: le::Dig, src: &DigSource) {
        let pack = self.edit_pack();
        self.treasure.open.insert((pack, id), self.ticks);
        let (p, f) = src.locator(&d);
        let at = [p[0] - 2.2 * f[0], p[1], p[2] - 2.2 * f[2]];
        let y = self.ground_in(self.world.pack, at[0], at[2], at[1] + 4.0).unwrap_or(at[1]);
        self.place_hero(([at[0], y, at[2]], f));
        let table = self.effect_table.clone();
        self.effects.one_shot(&table, 4036, [p[0] + 2.9 * f[0], p[1] + 2.9 * f[1], p[2] + 2.9 * f[2]], neopets_sim::effect::IDENTITY, &mut self.rng);
        let shots: Vec<Option<usize>> = (0..2).map(|k| src.site.camera(k, &d.place).map(|t| self.user_track_put(k + 1, t))).collect();
        let camera = |k: usize| shots[k].map(|track| Action::PlayCamera { track, wait: false, end: 0, speed: 1.0 });
        let clips = ((src.length(0) + src.length(1)) * 60.0).round() as u32;
        let mut v = vec![Action::HoldHero, Action::Equip { on: false }, Action::HudReset];
        v.extend(camera(0));
        v.push(Action::CameraShake { t: 2.0, a: 0.3, s: 25.0, p4: 0.5, r: 0.8, phi: 1.5708, z: 0.2 });
        v.extend([Action::Sleep { ticks: clips }, Action::Sleep { ticks: 1 }, Action::UserDigStep { id, step: 8 }, Action::Sleep { ticks: 60 }]);
        v.extend(camera(1));
        v.extend([
            Action::HeroAnim { anim: 186, wait: false },
            Action::UserDigStep { id, step: 11 },
            Action::Sleep { ticks: 120 },
            Action::ReturnCamera { preset: -1, release: true },
            Action::UserDigStep { id, step: 13 },
            Action::Sleep { ticks: 1 },
        ]);
        self.apply(&v);
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            println!("      DIG {id} of {pack} started on tick {}: P {p:?} D {f:?}, hero at {:?}, reward {:?}", self.ticks, [at[0], y, at[2]], d.reward);
        }
    }

    /// A user's dig's thread steps (SPEC-0051 section 10): 8, effect 790 at P + 2.9 D facing D; 11, the reward dropped
    /// at P + 2.2 D flying along -D, the coins 0.4 s apart (as a chest's); 13, dug in the saved game, and its `dug`
    /// events set off.
    pub(super) fn user_dig_thread(&mut self, id: u32, step: u8) {
        let pack = self.edit_pack();
        let Some(d) = self.world.user_digs.get(&id).copied() else { return };
        let Some(src) = self.treasure.sources.get(&(d.pack, d.group)).cloned().flatten() else { return };
        let (p, f) = src.locator(&d);
        match step {
            8 => {
                let table = self.effect_table.clone();
                self.effects.one_shot(&table, 790, [p[0] + 2.9 * f[0], p[1] + 2.9 * f[1], p[2] + 2.9 * f[2]], [[f[2], 0.0, -f[0]], [0.0, 1.0, 0.0], f], &mut self.rng);
            }
            11 => {
                let at = [p[0] + 2.2 * f[0], p[1] + 2.2 * f[1], p[2] + 2.2 * f[2]];
                self.chest_drop = Some((at, f, d.reward));
                self.user_chest_reward();
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    let n = self.pools.get(&self.world.pack).map_or(0, |pool| pool.slots.iter().flatten().count());
                    println!("      DIG {id} of {pack} reward {:?} dropped at {at:?} on tick {} ({n} world items)", d.reward, self.ticks);
                }
            }
            13 => {
                self.progress.ran.insert((pack, id));
                self.happened.push(Happening::Dug(id));
                if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                    println!("      DIG {id} of {pack} dug on tick {}: reward {:?}", self.ticks, d.reward);
                }
            }
            _ => {}
        }
    }

    /// Object k of a user's dig site as it is drawn now (SPEC-0051 section 10, Site set-up and the dig's step 7): its
    /// clip's time, or None when it isn't shown. Undug: object 0 at its start. Digging: object 0 playing; once it
    /// ends, object 2 at its start and object 1 playing. Dug: object 2 at its start and object 1 at its end.
    pub fn dig_object_time(&self, pack: u32, id: u32, k: usize, src: &DigSource) -> Option<f32> {
        let memory = self.memory_pack(pack);
        let (l0, l1) = (src.length(0), src.length(1));
        let e = match self.treasure.open.get(&(memory, id)) {
            Some(&s) => Some(self.ticks.saturating_sub(s) as f32 / 60.0),
            None if self.progress.ran.contains(&(memory, id)) => Some(f32::INFINITY),
            None => None,
        };
        match (e, k) {
            (None, 0) => Some(0.0),
            (None, _) => None,
            (Some(e), 0) => (e < l0).then_some(e),
            (Some(e), _) if e < l0 => None,
            (Some(_), 2) => Some(0.0),
            (Some(e), 1) => Some((e - l0).min(l1)),
            _ => None,
        }
    }

    /// The user's dig sites' markers a tick on (SPEC-0051 section 10: on exactly while the map is held and the site
    /// isn't dug; the dig's step 4 turns it off): each one on has its effect object, made when first wanted, at the
    /// disc site's marker moved with the dig, updated with the camera as the listener; one off is stopped; those gone
    /// are let go.
    pub(super) fn user_dig_markers(&mut self, rng: &mut neopets_sim::rng::Rng) {
        use neopets_sim::effect::EffectObject;
        let table = self.effect_table.clone();
        let pack = self.world.pack;
        let memory = self.edit_pack();
        let mut want: Vec<((u32, u32), i32, [[f32; 3]; 3], [f32; 3], bool)> = Vec::new();
        for (&id, d) in &self.world.user_digs {
            let Some(Some(src)) = self.treasure.sources.get(&(d.pack, d.group)) else { continue };
            let Some((fx, axes, at)) = src.marker else { continue };
            let frame = src.site.frame(&d.place);
            let (_, rotation, _) = frame.to_scale_rotation_translation();
            let turn = |a: [f32; 3]| (rotation * bevy::math::Vec3::from(a)).to_array();
            let on = self.progress.maps.contains(&(memory, id)) && !self.progress.ran.contains(&(memory, id)) && !self.treasure.open.contains_key(&(memory, id));
            want.push(((pack, id), fx, axes.map(turn), frame.transform_point3(at.into()).to_array(), on));
        }
        let gone: Vec<(u32, u32)> = self.treasure.fx.keys().filter(|k| !want.iter().any(|w| w.0 == **k)).copied().collect();
        for k in gone {
            self.treasure.shown.remove(&k);
            if let Some(h) = self.treasure.fx.remove(&k) {
                self.effects.stop(&table, h);
                self.effects.release(h);
            }
        }
        let listener = self.camera_listener();
        for (key, fx, axes, at, on) in want {
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() && on != self.treasure.shown.contains(&key) {
                println!("      MARKER of dig {} of {} {} on tick {} (effect {fx})", key.1, key.0, if on { "on" } else { "off" }, self.ticks);
            }
            if on {
                self.treasure.shown.insert(key);
            } else {
                self.treasure.shown.remove(&key);
            }
            if !on {
                if let Some(&h) = self.treasure.fx.get(&key) {
                    self.effects.stop(&table, h);
                }
                continue;
            }
            let h = match self.treasure.fx.get(&key) {
                Some(&h) => h,
                None => {
                    let h = self.effects.add_object(EffectObject::new(&table, fx, at, axes));
                    self.treasure.fx.insert(key, h);
                    h
                }
            };
            if self.effects.objects.get(h).and_then(|o| o.as_ref()).is_some_and(|o| o.position != at || o.frame != axes) {
                self.effects.set_placement(h, axes, at);
            }
            self.effects.update(&table, h, Some(listener), rng);
        }
    }

    /// The clover beds a tick on (SPEC-0021 Clover patches; SPEC-0060 section 10), the disc's and the level's painted
    /// ones: only while the player pushes the stick or the hero is in action state 7 to 11 or 0x2B to 0x2E; for each
    /// plant of a Four-Leaf (model 239) or Twelve-Leaf (268) Clover bed whose footprint holds the hero (a sphere of
    /// radius 0.7, 1.0 above the plant, touching his body, within 5.0 across), while the bed hasn't given its find this
    /// load and the clover wasn't gained in this area, a roll of 0 to 100: under 2, the clover (item 19 or 20) at the
    /// hero (11.2 s, random direction) and the bed's find is given. The other beds rustle as he walks through them
    /// (rule 5): each plant's effect starts at the hero, not again while it still plays, five at most.
    pub(super) fn clover_step(&mut self) {
        let resident: Vec<u32> = self.foliage.keys().copied().collect();
        self.treasure.found.retain(|(p, _)| resident.contains(p));
        let playing = std::mem::take(&mut self.treasure.rustles);
        for (h, at) in playing {
            if self.effects.objects.get(h).and_then(|o| o.as_ref()).is_some_and(|o| o.live()) || self.effects.started_any(h) {
                self.treasure.rustles.push((h, at));
            } else {
                self.effects.release(h);
            }
        }
        let state = self.player.loco.state;
        if !(self.treasure.pushing || matches!(state, 7..=11 | 0x2B..=0x2E)) {
            return;
        }
        let hero = self.player.loco.position();
        let area = self.edit_pack();
        let mut finds = Vec::new();
        let mut rustles = Vec::new();
        for (&pack, patches) in &self.foliage {
            for (k, p) in patches.iter().enumerate() {
                let (item, effect): (u16, i32) = match p.model {
                    239 => (19, 0),
                    268 => (20, 0),
                    197 => (0, 166),
                    221 => (0, 182),
                    233 => (0, 183),
                    234 | 235 => (0, 4016),
                    _ => continue,
                };
                if !p.on || (effect == 0 && (self.treasure.found.contains(&(pack, k)) || self.once.contains(&(item, area)))) {
                    continue;
                }
                for (n, q) in p.plants.iter().enumerate() {
                    let centre = [q.position[0], q.position[1] + 1.0, q.position[2]];
                    let near = (centre[0] - hero[0]).hypot(centre[2] - hero[2]) <= 5.0;
                    if !near || !(neopets_sim::trigger::Volume { kind: 1, flags: 8, mask: 0xFFFF, index: 0, surface: 0, shape: neopets_sim::trigger::Shape::Sphere { centre, radius: 0.7 } }.touches(hero)) {
                        continue;
                    }
                    if effect != 0 {
                        rustles.push((effect, (pack, k, n)));
                        continue;
                    }
                    if self.rng.range(0, 100) < 2 {
                        finds.push((pack, k, item));
                        break;
                    }
                }
            }
        }
        let table = self.effect_table.clone();
        for (id, at) in rustles {
            if self.treasure.rustles.len() < 5 && !self.treasure.rustles.iter().any(|r| r.1 == at) {
                let h = self.effects.add_object(neopets_sim::effect::EffectObject::new(&table, id, hero, neopets_sim::effect::IDENTITY));
                self.effects.update(&table, h, None, &mut self.rng);
                self.treasure.rustles.push((h, at));
            }
        }
        let here = self.world.pack;
        for (pack, k, item) in finds {
            let spawn = neopets_sim::items::Spawn { id: item, point: hero, placed: false, charm: false, s0: 1.0, s1: 1.0, delay: 0.0, larg: -1.0, direction: None, flag: 0, map: 0, price: 0 };
            // With all 50 item places taken nothing comes out, and the bed keeps its find for another time (the original
            // counts it as found).
            let made = self.spawn_item(here, spawn);
            if made || self.at_carry_limit(item) {
                self.treasure.found.insert((pack, k));
            }
            if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
                println!("      CLOVER bed {k} of {pack} found item {item} at {hero:?} on tick {} (spawned {made})", self.ticks);
            }
        }
    }

    /// The `digs` script command's lines: each dig site of this world and how it stands, and the added items picked up
    /// for good.
    pub fn dig_report(&self) -> Vec<String> {
        let memory = self.edit_pack();
        let mut out: Vec<String> = self
            .world
            .user_digs
            .iter()
            .map(|(&id, d)| {
                let state = match (self.progress.ran.contains(&(memory, id)), self.treasure.open.contains_key(&(memory, id)), self.progress.maps.contains(&(memory, id))) {
                    (true, ..) => "dug",
                    (false, true, _) => "digging",
                    (false, false, true) => "held",
                    _ => "new",
                };
                let marker = self.treasure.fx.get(&(self.world.pack, id)).and_then(|&h| self.effects.objects.get(h)).and_then(|o| o.as_ref()).is_some_and(|o| o.live());
                let read = match self.treasure.sources.get(&(d.pack, d.group)) {
                    None => " (not read yet)",
                    Some(None) => " (no such site on the disc)",
                    Some(Some(_)) => "",
                };
                format!("dig {id} {} {} {state} marker {}{read}", d.pack, d.group, if marker { "on" } else { "off" })
            })
            .collect();
        out.extend(self.progress.taken.iter().map(|(w, id)| format!("taken {w} {id}")));
        out
    }
}
