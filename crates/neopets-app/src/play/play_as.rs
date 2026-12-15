//! Play as (a built-in mod on the Mods page, off by default; this build's own, not in the original game): Tor, and
//! Roberta, each drawn as another character, read from the disc when chosen (SPEC-0006 Character regions; SPEC-0005
//! families). Each hero has a row of its own.
//!
//! Only the look changes. The hero's own skeleton still plays the game: the moves, hits, hurt capsules, reach, shots
//! and sounds are the hero's. Tor's armour, Roberta's outfits and the Tattered Cloak are not drawn on a stand-in (they
//! are the heroes' own models). Only player 1 is swapped.
//!
//! - **On Tor's skeleton** (Lucy, Papa Hubert, King Skarl: kind-3 records whose main family is the global set -7,
//!   header 492, with a scale set of their own): each tick the stand-in's body takes Tor's pose at its own proportions
//!   (`HeroAnim::follow_main`). For Roberta, whose main skeleton has the same joints under another header, it takes her
//!   joints' turns on its own bones (`HeroAnim::follow_main_rest`), so it moves as she does. (Were her skeleton
//!   another, or with NEOPETS_PLAY_AS_VIA_TOR set, it takes the pose of a hidden copy of Tor's animation playing her
//!   action id, timed to hers, `StandIn::puppet`: the two heroes' action tables are laid out the same, SPEC-0005 Hero
//!   action ids by role.) The held items are drawn at the hero's attach points on its bones.
//! - **On its own skeleton** (the Black Knight, the Darkest Faerie and the Faerie Sisters): it plays its own action
//!   ids (`Moves`, from the boss specs' animation tables), picked each tick from what the hero is doing. An attack
//!   lasts as long as the hero's. Its own held models (the Black Knight's sword, SPEC-0012 Rendered sword) are drawn in
//!   its hand at its attachment point 0; the hero's held items go to its own attach points, or are not drawn when it
//!   fights with its own weapon.
//!
//! Roberta's wand is drawn in the stand-in's hand while it is out. Her magic shield, the wand's glows and the charge
//! effects are placed along the held weapon as drawn (play.rs `weapon_line`), so they sit at the stand-in's hand.
use super::*;

/// The character slots the stand-ins' regions are loaded into: Tor's, then Roberta's.
pub(super) const STAND_IN_SLOTS: [u8; 2] = [246, 245];

/// A stand-in on its own skeleton: the action ids it plays for each of the hero's kinds of move (`HeroMove`), from
/// the boss specs' animation tables. An id its table names no clip for falls back to `idle`.
pub struct Moves {
    pub idle: u32,
    pub walk: u32,
    pub run: u32,
    /// Played in turn, one for each new attack of the hero's.
    pub attacks: &'static [u32],
    pub hurt: u32,
    pub death: u32,
    /// While the hero guards (Tor's shield raised, Roberta's magic shield up).
    pub guard: u32,
    /// While the hero jumps or falls.
    pub air: u32,
}

/// One choice after the hero itself.
pub struct Choice {
    /// The name the Mods page shows.
    pub name: &'static str,
    /// The region resource holding the record, and the record's name there.
    pub region: u32,
    pub record: &'static str,
    /// None: the record is on Tor's skeleton and takes his pose. Some: it plays its own moves.
    pub moves: Option<Moves>,
    /// It fights with its own held model (its attachment slot 0), so the hero's sword, shield or wand is not drawn
    /// on it.
    pub own_weapon: bool,
}

/// The Black Knight (region 989; SPEC-0012 States and Locomotion clips): idle 0, the approach walk 3, the enraged
/// charge's run 27, the slow and angry swings 15 and 18 and the kick 17, the knee-hit reaction 45, the defeat 43,
/// the deflect stance 9.
const KNIGHT: Moves = Moves { idle: 0, walk: 3, run: 27, attacks: &[15, 18, 17], hurt: 45, death: 43, guard: 9, air: 0 };
/// The Darkest Faerie (region 1432; SPEC-0054 Attacks): the orb volley 7, the aimed bolt 8 and the shove 9; the
/// flinch 13; the absorb hold 14; the fall 20. Her 0 is a seated pose (where she lounges before her fight), so she
/// stands with 6, walks with 15 and runs with 19, chosen from pictures of her poses (NEOPETS_PLAY_AS_POSES).
const DARKEST: Moves = Moves { idle: 6, walk: 15, run: 19, attacks: &[7, 8, 9], hurt: 13, death: 20, guard: 14, air: 6 };
/// A Faerie Sister (region 1123; SPEC-0011 States): she flies with 1; the energy ball 17 and the status missile 18
/// (one clip); the flinch 23; the death 26.
const SISTER: Moves = Moves { idle: 1, walk: 1, run: 1, attacks: &[17], hurt: 23, death: 26, guard: 1, air: 1 };

/// The choices after the hero itself, in the Mods page's order (mod_manager.rs `PLAY_AS` names them the same). Both
/// heroes have the same choices.
pub const CHOICES: [Choice; 8] = [
    Choice { name: "Lucy", region: 914, record: "Lucy", moves: None, own_weapon: false },
    Choice { name: "Papa Hubert", region: 926, record: "Hubert", moves: None, own_weapon: false },
    Choice { name: "King Skarl", region: 1105, record: "King Skarl", moves: None, own_weapon: false },
    Choice { name: "Black Knight", region: 989, record: "Black Knight", moves: Some(KNIGHT), own_weapon: true },
    Choice { name: "Darkest Faerie", region: 1432, record: "Darkest Faerie", moves: Some(DARKEST), own_weapon: false },
    Choice { name: "Vanity", region: 1123, record: "Vanity", moves: Some(SISTER), own_weapon: false },
    Choice { name: "Spite", region: 1123, record: "Spite", moves: Some(SISTER), own_weapon: false },
    Choice { name: "Malice", region: 1123, record: "Malice", moves: Some(SISTER), own_weapon: false },
];

/// The id a stand-in's attachment models are drawn under (main.rs `sync_attachments`), plus its hero times 0x100 and
/// its choice.
pub const STAND_IN_ATTACHMENTS: u64 = u64::MAX - 0x1000;

/// What the hero is doing, by its main action id (SPEC-0005 Hero action ids by role; Tor's and Roberta's tables are
/// laid out the same).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HeroMove {
    Idle,
    Walk,
    Run,
    Attack,
    Hurt,
    Death,
    Guard,
    Air,
}

/// A hero's main action id as a kind of move: attacks 12 to 31 and Roberta's spin ends 147 and 148; hurt 32 and 192;
/// death 34, 136, 173 and 174; walks, reverse walks and side steps; runs 4 and 9; guard 63 and 119 and the block
/// impact 64; launches, landings, strafe jumps and their tails; anything else is idle.
pub fn hero_move(id: u32) -> HeroMove {
    match id {
        12..=31 | 147 | 148 => HeroMove::Attack,
        32 | 192 => HeroMove::Hurt,
        34 | 136 | 173 | 174 => HeroMove::Death,
        4 | 9 => HeroMove::Run,
        2 | 3 | 5..=8 | 10 | 11 | 38 | 98 | 99 | 101 | 106 | 149..=154 => HeroMove::Walk,
        63 | 64 | 119 => HeroMove::Guard,
        65..=68 | 70 | 76 | 78 | 102..=105 | 118 | 133 => HeroMove::Air,
        _ => HeroMove::Idle,
    }
}

/// The action Tor's copy plays for one of Roberta's ids that only her table has (SPEC-0005 Hero action ids, Coverage):
/// the charge hold loop 25 as the hold's start 17, the spin ends 147 and 148 as the spins 21 and 22; anything else as
/// the base idle.
fn tor_id_for(roberta: u32) -> u32 {
    match roberta {
        neopets_sim::roberta::HOLD_LOOP => neopets_sim::roberta::HOLD_START,
        neopets_sim::roberta::SPIN_CCW_END => neopets_sim::roberta::SPIN_CCW,
        neopets_sim::roberta::SPIN_CW_END => neopets_sim::roberta::SPIN_CW,
        _ => 0,
    }
}

/// A hero's chosen stand-in: its choice (1 the first of `CHOICES`), its model, its animation, and its record's colour
/// slots (SPEC-0006 kind-3 colour words: the fur and clothes tints, as the character is drawn in its own world).
pub struct StandIn {
    pub choice: u8,
    /// The hero it stands in for: 0 Tor, 1 Roberta.
    pub hero: usize,
    /// For Roberta, on Tor's skeleton: a copy of Tor's animation playing her action ids, whose pose it takes.
    puppet: Option<HeroAnim>,
    /// Its own moves' state: the attacks played so far and the hero's action id last tick.
    attacks: usize,
    last_action: u32,
    last_logged: u32,
    /// Ticks the hero has stood idle (NEOPETS_PLAY_AS_POSES steps through its poses by them).
    idle_ticks: u32,
    pub model: ModelData,
    pub anim: HeroAnim,
    pub slots: [[f32; 3]; 15],
    /// Its size against its hero's (its main skeleton's joints' distances from the root, summed, over the hero's): the
    /// held items' size at Fit. 1 on its own skeleton.
    pub fit: f32,
}

/// The colour slots of a model drawn with no record (the hero's own).
const NO_TINT: [[f32; 3]; 15] = [[1.0; 3]; 15];

impl Play {
    /// Hero `h`'s animation: player 1's while `h` is the active hero, else the parked hero's.
    fn hero_anim(&self, h: usize) -> Option<&HeroAnim> {
        if self.hero_index == h {
            Some(&self.player.hero)
        } else {
            self.parked.as_ref().map(|p| &p.anim)
        }
    }

    /// Each frame: ask for each hero's chosen stand-in's region once, or drop the stand-in when the hero itself is
    /// chosen (`play_as` is set from the Mods page each frame, Tor's then Roberta's: 0 the hero, k the k-th of
    /// `CHOICES`).
    pub fn play_as_sync(&mut self) {
        for h in 0..2 {
            let want = self.play_as[h];
            if self.stand_ins[h].as_ref().is_some_and(|s| s.choice == want) {
                continue;
            }
            if self.stand_ins[h].take().is_some() {
                self.spawned = false;
            }
            if want == 0 {
                self.stand_in_asked[h] = None;
                continue;
            }
            if self.stand_in_asked[h] == Some(want) {
                continue;
            }
            let Some(region) = CHOICES.get(want as usize - 1).map(|c| c.region) else { continue };
            self.stand_in_asked[h] = Some(want);
            self.region_wanted.push((self.world.pack, STAND_IN_SLOTS[h], region));
        }
    }

    /// A stand-in's region arrives for hero `h`: its record by name; one on Tor's skeleton is kept when it shares
    /// Tor's main skeleton.
    #[allow(clippy::type_complexity)]
    pub(super) fn stand_in_loaded(
        &mut self,
        h: usize,
        region: u32,
        loaded: Vec<(neopets_data::region::Placement, ModelData, HeroAnim, Option<neopets_data::monster::Row>, Option<neopets_data::monster::Tuning>)>,
    ) {
        let want = self.play_as[h];
        let Some(choice) = CHOICES.get((want as usize).wrapping_sub(1)) else { return };
        let (label, name) = (choice.name, choice.record);
        let who = if h == 0 { "" } else { " for Roberta" };
        if region != choice.region {
            return;
        }
        let Some((pl, model, mut anim, _, _)) = loaded.into_iter().find(|c| c.0.name == name) else {
            eprintln!("Play as{who} {label}: no record named {name} in region {region}");
            return;
        };
        let mut puppet = None;
        let mut fit = 1.0;
        match &choice.moves {
            None => {
                let Some(tor) = self.hero_anim(0).cloned() else {
                    eprintln!("Play as{who} {label}: Tor's animation is not loaded");
                    return;
                };
                if !anim.same_main_skeleton(&tor) {
                    eprintln!("Play as{who} {label}: its main skeleton is not Tor's");
                    return;
                }
                let her = (h == 1).then(|| self.hero_anim(1)).flatten();
                if let Some(r) = her.filter(|r| anim.same_main_skeleton(r) && crate::envs::var_os("NEOPETS_PLAY_AS_VIA_TOR").is_none()) {
                    // Roberta's own pose on its bones; at Fit her wand is as big in its hand as in hers.
                    anim.follow_main_rest(r);
                    fit = size_against(r.bones(), anim.bones(), r.main_joints());
                } else {
                    anim.follow_main(&tor);
                    fit = size_against(tor.bones(), anim.bones(), tor.main_joints());
                    if h == 1 {
                        // Against Roberta's size: her wand at Fit is as big in its hand as in hers.
                        let hers = her.map_or(1.0, |r| size_against(tor.bones(), r.bones(), tor.main_joints()));
                        if hers > 0.05 {
                            fit /= hers;
                        }
                        puppet = Some(tor);
                    }
                }
            }
            Some(m) => {
                anim.play(m.idle);
                let _ = anim.tick();
            }
        }
        // NEOPETS_TRACE_PLAY_AS (diagnostic): the stand-in as it arrives; on its own skeleton, the action ids its main
        // table names a clip for (id:seconds) and its attach points.
        if crate::envs::var_os("NEOPETS_TRACE_PLAY_AS").is_some() {
            let of = if h == 0 { "Tor's" } else { "Roberta's" };
            println!("PLAY AS {label}{who}: record {} of region {region}, scale set {}, {} bones, {} parts, size {fit:.3} of {of}, attachment slots {:?}", pl.name, pl.scale_set, anim.bones().len(), model.parts.len(), model.attachments.iter().map(|a| a.0).collect::<Vec<_>>());
            if choice.moves.is_some() {
                let ids: Vec<String> = (0..193).filter(|&i| anim.has(i)).map(|i| format!("{i}:{:.2}", anim.clip_seconds(i).unwrap_or(0.0))).collect();
                println!("PLAY AS {label}{who} actions: {}", ids.join(" "));
                println!("PLAY AS {label}{who} attach points: {:?}", anim.bones().attach);
            }
            if h == 1 && choice.moves.is_none() {
                println!("PLAY AS {label}{who}: takes {}", if puppet.is_some() { "the pose of Tor's copy playing her moves" } else { "her own pose on its bones" });
            }
        }
        let slots = slot_colours(&pl.colours);
        self.stand_ins[h] = Some(StandIn { choice: want, hero: h, puppet, attacks: 0, last_action: u32::MAX, last_logged: u32::MAX, idle_ticks: 0, model, anim, slots, fit });
        self.spawned = false;
    }

    /// The stand-in drawn for player 1: the active hero's (one on Tor's skeleton while it still matches Tor's).
    pub fn stand_in_drawn(&self) -> Option<&StandIn> {
        let s = self.stand_ins.get(self.hero_index)?.as_ref()?;
        (own_moves(s.choice).is_some() || s.anim.same_main_skeleton(s.puppet.as_ref().unwrap_or(&self.player.hero))).then_some(s)
    }

    /// Player 1's model as drawn: the stand-in's while it is shown, else the hero's own.
    pub fn drawn_hero_model(&self) -> &ModelData {
        self.stand_in_drawn().map_or(&self.player.model, |s| &s.model)
    }

    /// `drawn_hero_model`, to change (the hero model's build sets its program-6 parts solid).
    pub fn drawn_hero_model_mut(&mut self) -> &mut ModelData {
        if self.stand_in_drawn().is_some() {
            if let Some(Some(s)) = self.stand_ins.get_mut(self.hero_index) {
                return &mut s.model;
            }
        }
        &mut self.player.model
    }

    /// Player 1's colour slots as drawn: the stand-in's record's, else none (the hero's own colours).
    pub fn drawn_hero_slots(&self) -> &[[f32; 3]; 15] {
        self.stand_in_drawn().map_or(&NO_TINT, |s| &s.slots)
    }

    /// Player 1's skin matrices as drawn: the stand-in's while it is shown, else the hero's own.
    pub fn drawn_hero_skin(&self) -> Vec<neopets_data::anim::Affine> {
        self.stand_in_drawn().map_or_else(|| self.player.hero.skin_matrices(), |s| s.anim.skin_matrices())
    }

    /// After player 1's pose for the tick: the active hero's stand-in takes it (through Tor's copy for Roberta), or
    /// plays its own move for what the hero is doing.
    pub(super) fn stand_in_follow(&mut self) {
        let h = self.hero_index;
        if self.stand_ins.get(h).is_none_or(|s| s.is_none()) {
            return;
        }
        let hero = &self.player.hero;
        let (action, rate) = (hero.action(), hero.rate());
        let hero_seconds = hero.clip_seconds(action).map(|s| s / rate.max(0.05));
        // Guarding: the guard state (L1 with a shield) or the guard timer (SPEC-0036 Guard predicate). Not the
        // shield-raised flag, which only says the items are out (SPEC-0040 Behavior 29): with it, a stand-in stood
        // and walked in its guard pose after every attack.
        let guarding = self.player.loco.state == hero_states::GUARD || self.player.guard_timer > 0;
        let Some(s) = self.stand_ins[h].as_mut() else { return };
        let (prev, fresh) = (s.last_action, action != s.last_action);
        s.last_action = action;
        // Roberta's charge (the hold's start 17 and loop 25, SPEC-0036) and the shot that ends it are one cast.
        let charge = |id: u32| h == 1 && matches!(id, neopets_sim::roberta::HOLD_START | neopets_sim::roberta::HOLD_LOOP);
        let Some(m) = own_moves(s.choice) else {
            match s.puppet.as_mut() {
                // Roberta's move as Tor plays it, lasting as long as hers.
                Some(p) => {
                    let id = if p.has(action) { action } else { tor_id_for(action) };
                    p.request(id, false);
                    let r = match (p.clip_seconds(id), hero_seconds) {
                        (Some(his), Some(hers)) if hers > 0.05 => his / hers,
                        _ => 1.0,
                    };
                    p.set_rate(r.clamp(0.25, 4.0));
                    let _ = p.tick();
                    s.anim.follow_main(p);
                }
                None if s.hero == 1 => s.anim.follow_main_rest(&self.player.hero),
                None => s.anim.follow_main(&self.player.hero),
            }
            // NEOPETS_TRACE_HEADSWAY (diagnostic, user report 436): each tick, the hero's and the stand-in's head
            // forward in model space, and whether a head look was on.
            if crate::envs::var_os("NEOPETS_TRACE_HEADSWAY").is_some() {
                let fwd = |a: &crate::character::HeroAnim| a.bone_frames().get(crate::character::HEAD_JOINT).map(|f| f.cols[2]).map(|c| {
                    let l = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt().max(1e-6);
                    [c[0] / l, c[1] / l, c[2] / l]
                });
                // (And each head's place in model space, and the stand-in's size against Tor's, for report 442.)
                let at = |a: &crate::character::HeroAnim| a.bone_frames().get(crate::character::HEAD_JOINT).map(|f| f.t);
                // Every joint's place in model space, for both (report 442).
                if crate::envs::var_os("NEOPETS_TRACE_JOINTS").is_some() {
                    let all = |a: &crate::character::HeroAnim| a.bone_frames().iter().map(|f| f.t.map(|v| (v * 1000.0).round() / 1000.0)).collect::<Vec<_>>();
                    println!("JOINTS {} action {} hero {:?} stand-in {:?}", self.ticks, action, all(&self.player.hero), all(&s.anim));
                }
                println!("HEADSWAY {} action {} look {} hero {:?} stand-in {:?} at hero {:?} stand-in {:?}", self.ticks, action, self.player.hero.has_look(), fwd(&self.player.hero), fwd(&s.anim), at(&self.player.hero), at(&s.anim));
            }
            return;
        };
        let mut kind = hero_move(action);
        if guarding && matches!(kind, HeroMove::Idle | HeroMove::Walk) {
            kind = HeroMove::Guard;
        }
        // A new attack of the hero's (another attack id, or one after another move) starts the next of its attacks.
        let fresh = fresh && kind == HeroMove::Attack && !charge(prev);
        if fresh {
            s.attacks += 1;
        }
        let want = match kind {
            HeroMove::Idle => m.idle,
            HeroMove::Walk => m.walk,
            HeroMove::Run => m.run,
            HeroMove::Attack => m.attacks[s.attacks % m.attacks.len().max(1)],
            HeroMove::Hurt => m.hurt,
            HeroMove::Death => m.death,
            HeroMove::Guard => m.guard,
            HeroMove::Air => m.air,
        };
        let mut want = if s.anim.has(want) { want } else { m.idle };
        // NEOPETS_TRACE_PLAY_AS (diagnostic): each new action id of the hero's, and what the stand-in plays for it.
        if action != s.last_logged && crate::envs::var_os("NEOPETS_TRACE_PLAY_AS").is_some() {
            println!("PLAY AS hero {h} action {action} ({kind:?}) plays {want}");
        }
        s.last_logged = action;
        // NEOPETS_PLAY_AS_POSES="a,b,..." (diagnostic): while the hero stands idle, each of those action ids in turn
        // for 120 ticks, printed as it starts (to choose a stand-in's moves from pictures).
        if kind == HeroMove::Idle {
            if let Some(list) = crate::envs::var("NEOPETS_PLAY_AS_POSES").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<u32>().ok()).collect::<Vec<u32>>()).filter(|l| !l.is_empty()) {
                let k = (s.idle_ticks / 120) as usize % list.len();
                if s.idle_ticks % 120 == 0 {
                    println!("PLAY AS pose {} (idle tick {})", list[k], s.idle_ticks);
                }
                want = list[k];
            }
            s.idle_ticks += 1;
        }
        s.anim.request(want, fresh);
        // An attack lasts as long as the hero's (Roberta's charge at its own pace); a walk or run follows its play rate
        // (the stick's tilt).
        let r = match (kind, s.anim.clip_seconds(want), hero_seconds) {
            (HeroMove::Attack, ..) if charge(action) => 1.0,
            (HeroMove::Attack, Some(theirs), Some(hers)) if hers > 0.05 => theirs / hers,
            (HeroMove::Walk | HeroMove::Run, ..) => rate,
            _ => 1.0,
        };
        s.anim.set_rate(r.clamp(0.25, 4.0));
        // Its own root motion is not used: it stands where the hero stands.
        let _ = s.anim.tick();
    }

    /// The stand-in's own attach point `k` as a world frame; None when it has none (an unset point is bone 0 with no
    /// turn or offset).
    fn stand_in_own_point(&self, k: usize) -> Option<neopets_data::anim::Affine> {
        let s = self.stand_in_drawn()?;
        let &(bone, angles, offset) = s.anim.bones().attach.get(k)?;
        let bone = bone.filter(|&b| b != 0 || angles != [0.0; 3] || offset != [0.0; 3])?;
        let frames = s.anim.bone_frames();
        let (p, f) = (self.player.loco.position(), self.player.loco.facing);
        Some(placement(p, f).mul(frames.get(bone)?).mul(&attach_rotation(offset, angles)))
    }

    /// The stand-in's own held models (its attachment slots, drawn by `sync_attachments` under its id).
    pub fn stand_in_attachment_models(&self) -> Option<(u64, &[(u8, ModelData)])> {
        let s = self.stand_in_drawn()?;
        Some((STAND_IN_ATTACHMENTS + s.hero as u64 * 0x100 + s.choice as u64, &s.model.attachments))
    }

    /// Where the stand-in's own held models are, as `character_attachments` places a character's (SPEC-0046 Second
    /// walk and attachment slots): slot 0 in the hand (axes Z0, Y0, -X0 at T0), slot 6 at W5. Slot 1 (a thrown
    /// model) is not drawn.
    pub fn stand_in_attachments(&self) -> Vec<(u64, u8, neopets_data::anim::Affine)> {
        let Some((id, models)) = self.stand_in_attachment_models() else { return Vec::new() };
        models
            .iter()
            .filter_map(|&(slot, _)| {
                let f = match slot {
                    0 => self.stand_in_own_point(0).map(|w| neopets_data::anim::Affine { cols: [w.cols[2], w.cols[1], w.cols[0].map(|v| -v)], t: w.t }),
                    6 => self.stand_in_own_point(5),
                    _ => None,
                }?;
                Some((id, slot, f))
            })
            .collect()
    }

    /// The stand-in's own weapon in its hand (its attachment slot 0), when it fights with it.
    pub(super) fn stand_in_own_weapon(&self) -> Option<neopets_data::anim::Affine> {
        let s = self.stand_in_drawn()?;
        if !CHOICES.get(s.choice as usize - 1).is_some_and(|c| c.own_weapon) {
            return None;
        }
        self.stand_in_attachments().into_iter().find(|a| a.1 == 0).map(|a| a.2)
    }

    /// The hero's held items' size as drawn: the Mods page's size on a stand-in that holds them (Fit its own), else 1.
    pub(super) fn drawn_item_size(&self) -> f32 {
        match self.stand_in_drawn() {
            Some(s) if !CHOICES.get(s.choice as usize - 1).is_some_and(|c| c.own_weapon) => {
                if self.play_as_size > 0.0 {
                    self.play_as_size
                } else {
                    s.fit
                }
            }
            _ => 1.0,
        }
    }

    /// The hero's attach point `k` as drawn: on the stand-in while one is shown, else on the hero's own bones.
    pub(super) fn drawn_attach(&self, k: usize) -> Option<neopets_data::anim::Affine> {
        if self.stand_in_drawn().is_some() {
            self.stand_in_attach(k)
        } else {
            self.hero_attach(k)
        }
    }

    /// The hero's attach point `k` on the stand-in's bones as a world frame, at the held items' size. On Tor's
    /// skeleton it is Tor's attach point `k` (SPEC-0005 Attach points): Tor's own bone, turns and offset (the grip),
    /// with the offset scaled by the stand-in's length of that bone against Tor's; only points on the shared main
    /// skeleton. On its own skeleton it is its own attach point `k`.
    fn stand_in_attach(&self, k: usize) -> Option<neopets_data::anim::Affine> {
        use neopets_data::anim::BoneTable;
        let s = self.stand_in_drawn()?;
        let size = self.drawn_item_size();
        if own_moves(s.choice).is_some() {
            let mut at = self.stand_in_own_point(k)?;
            at.cols = at.cols.map(|c| c.map(|v| v * size));
            return Some(at);
        }
        // Tor's animation: his own, or for Roberta his copy that plays her moves.
        let tor_anim = s.puppet.as_ref().unwrap_or(&self.player.hero);
        let tor = tor_anim.bones();
        let &(bone, angles, offset) = tor.attach.get(k)?;
        let bone = bone?;
        // A point on one of Tor's own extra bones (the sheath and the shield on his back hang from bone 33, a
        // child of his spine) is carried from the nearest bone of the shared main skeleton above it.
        let main = tor_anim.main_joints();
        let mut anchor = bone;
        while anchor >= main {
            anchor = tor.parents.get(anchor).copied().flatten()?;
        }
        let length = |v: &[f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let ratio = |a: Option<&[f32; 3]>, b: Option<&[f32; 3]>| match (a.map(length), b.map(length)) {
            (Some(a), Some(b)) if a > 1e-4 => b / a,
            _ => 1.0,
        };
        let theirs: &BoneTable = s.anim.bones();
        // The offset grows or shrinks with the stand-in: by the bone's own length, or for an extra bone by how far
        // the anchor sits from the root.
        let scale = if anchor == bone {
            ratio(tor.rest_local.get(bone), theirs.rest_local.get(bone))
        } else {
            ratio(tor.rest_position.get(anchor), theirs.rest_position.get(anchor))
        };
        let local = if anchor == bone {
            neopets_data::anim::Affine::IDENTITY
        } else {
            let own = tor_anim.bone_frames();
            let mut rel = rigid_inverse(own.get(anchor)?).mul(own.get(bone)?);
            rel.t = rel.t.map(|v| v * scale);
            rel
        };
        let frames = s.anim.bone_frames();
        let (p, f) = (self.player.loco.position(), self.player.loco.facing);
        let mut at = placement(p, f).mul(frames.get(anchor)?).mul(&local).mul(&attach_rotation(offset.map(|v| v * scale), angles));
        // The Mods page's held item size: the held thing grows or shrinks about its grip.
        at.cols = at.cols.map(|c| c.map(|v| v * size));
        Some(at)
    }

    /// Player 1's held items as drawn: in the stand-in's hands when there is one, else as `hero_items` places them.
    pub fn hero_items_drawn(&self) -> Vec<(u32, neopets_data::anim::Affine, HeroItemScale)> {
        if let Some(s) = self.stand_in_drawn() {
            if CHOICES.get(s.choice as usize - 1).is_some_and(|c| c.own_weapon) {
                return Vec::new();
            }
            self.hero_items_with(&|k| self.stand_in_attach(k))
        } else {
            self.hero_items()
        }
    }
}

/// The inverse of a bone frame (a turn and a move, no scale).
fn rigid_inverse(a: &neopets_data::anim::Affine) -> neopets_data::anim::Affine {
    let c = &a.cols;
    let cols = [[c[0][0], c[1][0], c[2][0]], [c[0][1], c[1][1], c[2][1]], [c[0][2], c[1][2], c[2][2]]];
    let dot = |u: &[f32; 3], v: &[f32; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    neopets_data::anim::Affine { cols, t: [-dot(&c[0], &a.t), -dot(&c[1], &a.t), -dot(&c[2], &a.t)] }
}

/// How big one skeleton is against another: the summed distances of the first `joints` joints from the root at rest,
/// the second's over the first's (1 when the first has none).
fn size_against(a: &neopets_data::anim::BoneTable, b: &neopets_data::anim::BoneTable, joints: usize) -> f32 {
    let sum = |t: &neopets_data::anim::BoneTable| t.rest_position.iter().take(joints).map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()).sum::<f32>();
    let (a, b) = (sum(a), sum(b));
    if a > 1e-4 { b / a } else { 1.0 }
}

/// The own moves of choice `choice` (1 the first of `CHOICES`), None for one on Tor's skeleton.
fn own_moves(choice: u8) -> Option<&'static Moves> {
    CHOICES.get((choice as usize).wrapping_sub(1)).and_then(|c| c.moves.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mods_page_names_the_choices_in_order() {
        assert_eq!(crate::mod_manager::PLAY_AS.len(), CHOICES.len() + 1);
        for (k, c) in CHOICES.iter().enumerate() {
            assert_eq!(crate::mod_manager::PLAY_AS[k + 1].0, c.name);
        }
    }

    #[test]
    fn the_heroes_moves_by_action_id() {
        assert_eq!(hero_move(0), HeroMove::Idle);
        assert_eq!(hero_move(158), HeroMove::Idle);
        assert_eq!(hero_move(3), HeroMove::Walk);
        assert_eq!(hero_move(4), HeroMove::Run);
        assert_eq!(hero_move(12), HeroMove::Attack);
        assert_eq!(hero_move(30), HeroMove::Attack);
        assert_eq!(hero_move(148), HeroMove::Attack, "Roberta's spin end");
        assert_eq!(hero_move(32), HeroMove::Hurt);
        assert_eq!(hero_move(34), HeroMove::Death);
        assert_eq!(hero_move(70), HeroMove::Air);
        assert_eq!(hero_move(119), HeroMove::Guard);
    }

    #[test]
    fn roberta_only_ids_as_tor_plays_them() {
        assert_eq!(tor_id_for(25), 17, "the charge hold loop as its start");
        assert_eq!(tor_id_for(147), 21);
        assert_eq!(tor_id_for(148), 22);
        assert_eq!(tor_id_for(86), 0);
    }
}
