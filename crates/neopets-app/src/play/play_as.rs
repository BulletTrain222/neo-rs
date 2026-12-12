//! Play as (a built-in mod on the Mods page, off by default; this build's own, not in the original game): Tor is drawn
//! as another character, read from the disc when chosen (SPEC-0006 Character regions; SPEC-0005 families).
//!
//! Only the look changes. Tor's own skeleton still plays the game: his moves, hits, hurt capsules, reach and sounds
//! are his. Tor's armour and the Tattered Cloak are not drawn on a stand-in (they are Tor's own models). Roberta is
//! never swapped. Only player 1 is swapped.
//!
//! - **On Tor's skeleton** (Lucy, Papa Hubert, King Skarl: kind-3 records whose main family is the global set -7,
//!   header 492, with a scale set of their own): each tick the stand-in's body takes Tor's pose at its own proportions
//!   (`HeroAnim::follow_main`). The weapon, shield and Rope Gun are drawn at Tor's attach points on its bones.
//! - **On its own skeleton** (the Black Knight, the Darkest Faerie and the Faerie Sisters): it plays its own action
//!   ids (`Moves`, from the boss specs' animation tables), picked each tick from what Tor is doing. An attack lasts as
//!   long as Tor's. Its own held models (the Black Knight's sword, SPEC-0012 Rendered sword) are drawn in its hand at
//!   its attachment point 0; Tor's held items go to its own attach points, or are not drawn when it fights with its
//!   own weapon.
use super::*;

/// The character slot the stand-in's region is loaded into.
pub(super) const STAND_IN_SLOT: u8 = 246;
/// A stand-in on its own skeleton: the action ids it plays for each of Tor's kinds of move (`TorMove`), from the
/// boss specs' animation tables. An id its table names no clip for falls back to `idle`.
pub struct Moves {
    pub idle: u32,
    pub walk: u32,
    pub run: u32,
    /// Played in turn, one for each new attack of Tor's.
    pub attacks: &'static [u32],
    pub hurt: u32,
    pub death: u32,
    /// While Tor's shield is raised.
    pub guard: u32,
    /// While Tor jumps or falls.
    pub air: u32,
}

/// One choice after Tor himself.
pub struct Choice {
    /// The name the Mods page shows.
    pub name: &'static str,
    /// The region resource holding the record, and the record's name there.
    pub region: u32,
    pub record: &'static str,
    /// None: the record is on Tor's skeleton and takes his pose. Some: it plays its own moves.
    pub moves: Option<Moves>,
    /// It fights with its own held model (its attachment slot 0), so Tor's sword and shield are not drawn on it.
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

/// The choices after Tor himself, in the Mods page's order (mod_manager.rs `PLAY_AS` names them the same).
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

/// The id a stand-in's attachment models are drawn under (main.rs `sync_attachments`), plus its choice.
pub const STAND_IN_ATTACHMENTS: u64 = u64::MAX - 0x1000;

/// What Tor is doing, by his main action id (SPEC-0005 Hero action ids by role).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TorMove {
    Idle,
    Walk,
    Run,
    Attack,
    Hurt,
    Death,
    Guard,
    Air,
}

/// Tor's main action id as a kind of move: attacks 12 to 31; hurt 32 and 192; death 34, 136, 173 and 174; walks,
/// reverse walks and side steps; runs 4 and 9; guard 63 and 119 and the block impact 64; launches, landings, strafe
/// jumps and their tails; anything else is idle.
pub fn tor_move(id: u32) -> TorMove {
    match id {
        12..=31 => TorMove::Attack,
        32 | 192 => TorMove::Hurt,
        34 | 136 | 173 | 174 => TorMove::Death,
        4 | 9 => TorMove::Run,
        2 | 3 | 5..=8 | 10 | 11 | 38 | 98 | 99 | 101 | 106 | 149..=154 => TorMove::Walk,
        63 | 64 | 119 => TorMove::Guard,
        65..=68 | 70 | 76 | 78 | 102..=105 | 118 | 133 => TorMove::Air,
        _ => TorMove::Idle,
    }
}

/// The chosen stand-in: its choice (1 or 2), its model, its animation, and its record's colour slots (SPEC-0006
/// kind-3 colour words: the fur and clothes tints, as the character is drawn in its own world).
pub struct StandIn {
    pub choice: u8,
    /// Its own moves' state: the attacks played so far and Tor's action id last tick.
    attacks: usize,
    last_tor: u32,
    /// Ticks Tor has stood idle (NEOPETS_PLAY_AS_POSES steps through its poses by them).
    idle_ticks: u32,
    pub model: ModelData,
    pub anim: HeroAnim,
    pub slots: [[f32; 3]; 15],
    /// Its size against Tor's (its main skeleton's joints' distances from the root, summed, over his): the sword and
    /// shield's size at Fit.
    pub fit: f32,
}

/// The colour slots of a model drawn with no record (the hero's own).
const NO_TINT: [[f32; 3]; 15] = [[1.0; 3]; 15];

impl Play {
    /// Each frame: ask for the chosen stand-in's region once, or drop the stand-in when Tor himself is chosen
    /// (`play_as` is set from the Mods page each frame: 0 Tor, k the k-th of `CHOICES`).
    pub fn play_as_sync(&mut self) {
        let want = self.play_as;
        if self.stand_in.as_ref().is_some_and(|s| s.choice == want) {
            return;
        }
        if self.stand_in.take().is_some() {
            self.spawned = false;
        }
        if want == 0 {
            self.stand_in_asked = None;
            return;
        }
        if self.stand_in_asked == Some(want) {
            return;
        }
        let Some(region) = CHOICES.get(want as usize - 1).map(|c| c.region) else { return };
        self.stand_in_asked = Some(want);
        self.region_wanted.push((self.world.pack, STAND_IN_SLOT, region));
    }

    /// The stand-in's region arrives: its record by name, kept when it shares Tor's main skeleton.
    #[allow(clippy::type_complexity)]
    pub(super) fn stand_in_loaded(
        &mut self,
        region: u32,
        loaded: Vec<(neopets_data::region::Placement, ModelData, HeroAnim, Option<neopets_data::monster::Row>, Option<neopets_data::monster::Tuning>)>,
    ) {
        let want = self.play_as;
        let Some(choice) = CHOICES.get((want as usize).wrapping_sub(1)) else { return };
        let (label, name) = (choice.name, choice.record);
        if region != choice.region {
            return;
        }
        let Some((pl, model, mut anim, _, _)) = loaded.into_iter().find(|c| c.0.name == name) else {
            eprintln!("Play as {label}: no record named {name} in region {region}");
            return;
        };
        let fit = match &choice.moves {
            None if !anim.same_main_skeleton(&self.player.hero) => {
                eprintln!("Play as {label}: its main skeleton is not Tor's");
                return;
            }
            None => {
                anim.follow_main(&self.player.hero);
                size_against(self.player.hero.bones(), anim.bones(), self.player.hero.main_joints())
            }
            Some(m) => {
                anim.play(m.idle);
                let _ = anim.tick();
                1.0
            }
        };
        // NEOPETS_TRACE_PLAY_AS (diagnostic): the stand-in as it arrives; on its own skeleton, the action ids its main
        // table names a clip for (id:seconds) and its attach points.
        if std::env::var_os("NEOPETS_TRACE_PLAY_AS").is_some() {
            println!("PLAY AS {label}: record {} of region {region}, scale set {}, {} bones, {} parts, size {fit:.3} of Tor's, attachment slots {:?}", pl.name, pl.scale_set, anim.bones().len(), model.parts.len(), model.attachments.iter().map(|a| a.0).collect::<Vec<_>>());
            if choice.moves.is_some() {
                let ids: Vec<String> = (0..193).filter(|&i| anim.has(i)).map(|i| format!("{i}:{:.2}", anim.clip_seconds(i).unwrap_or(0.0))).collect();
                println!("PLAY AS {label} actions: {}", ids.join(" "));
                println!("PLAY AS {label} attach points: {:?}", anim.bones().attach);
            }
        }
        let slots = slot_colours(&pl.colours);
        self.stand_in = Some(StandIn { choice: want, attacks: 0, last_tor: u32::MAX, idle_ticks: 0, model, anim, slots, fit });
        self.spawned = false;
    }

    /// The stand-in drawn for player 1: only while Tor is the hero (and, for one on Tor's skeleton, while it still
    /// matches his).
    pub fn stand_in_drawn(&self) -> Option<&StandIn> {
        self.stand_in.as_ref().filter(|s| self.hero_index == 0 && (own_moves(s.choice).is_some() || s.anim.same_main_skeleton(&self.player.hero)))
    }

    /// Player 1's model as drawn: the stand-in's while it is shown, else the hero's own.
    pub fn drawn_hero_model(&self) -> &ModelData {
        self.stand_in_drawn().map_or(&self.player.model, |s| &s.model)
    }

    /// `drawn_hero_model`, to change (the hero model's build sets its program-6 parts solid).
    pub fn drawn_hero_model_mut(&mut self) -> &mut ModelData {
        if self.stand_in_drawn().is_some() {
            if let Some(s) = self.stand_in.as_mut() {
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

    /// After player 1's pose for the tick: the stand-in takes it, or plays its own move for what Tor is doing.
    pub(super) fn stand_in_follow(&mut self) {
        if self.hero_index != 0 {
            return;
        }
        let tor = &self.player.hero;
        let (action, rate, raised) = (tor.action(), tor.rate(), self.player.shield_raised);
        let tor_seconds = tor.clip_seconds(action).map(|s| s / rate.max(0.05));
        let Some(s) = self.stand_in.as_mut() else { return };
        let Some(m) = own_moves(s.choice) else {
            s.anim.follow_main(&self.player.hero);
            return;
        };
        let mut kind = tor_move(action);
        if raised && matches!(kind, TorMove::Idle | TorMove::Walk) {
            kind = TorMove::Guard;
        }
        // A new attack of Tor's (another attack id, or one after another move) starts the next of its attacks.
        let fresh = kind == TorMove::Attack && action != s.last_tor;
        if fresh {
            s.attacks += 1;
        }
        s.last_tor = if kind == TorMove::Attack { action } else { u32::MAX };
        let want = match kind {
            TorMove::Idle => m.idle,
            TorMove::Walk => m.walk,
            TorMove::Run => m.run,
            TorMove::Attack => m.attacks[s.attacks % m.attacks.len().max(1)],
            TorMove::Hurt => m.hurt,
            TorMove::Death => m.death,
            TorMove::Guard => m.guard,
            TorMove::Air => m.air,
        };
        let mut want = if s.anim.has(want) { want } else { m.idle };
        // NEOPETS_PLAY_AS_POSES="a,b,..." (diagnostic): while Tor stands idle, each of those action ids in turn for
        // 120 ticks, printed as it starts (to choose a stand-in's moves from pictures).
        if kind == TorMove::Idle {
            if let Some(list) = std::env::var("NEOPETS_PLAY_AS_POSES").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<u32>().ok()).collect::<Vec<u32>>()).filter(|l| !l.is_empty()) {
                let k = (s.idle_ticks / 120) as usize % list.len();
                if s.idle_ticks % 120 == 0 {
                    println!("PLAY AS pose {} (idle tick {})", list[k], s.idle_ticks);
                }
                want = list[k];
            }
            s.idle_ticks += 1;
        }
        s.anim.request(want, fresh);
        // An attack lasts as long as Tor's; a walk or run follows his play rate (the stick's tilt).
        let r = match (kind, s.anim.clip_seconds(want), tor_seconds) {
            (TorMove::Attack, Some(theirs), Some(his)) if his > 0.05 => theirs / his,
            (TorMove::Walk | TorMove::Run, ..) => rate,
            _ => 1.0,
        };
        s.anim.set_rate(r.clamp(0.25, 4.0));
        // Its own root motion is not used: it stands where Tor stands.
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
        Some((STAND_IN_ATTACHMENTS + s.choice as u64, &s.model.attachments))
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

    /// Tor's attach point `k` (SPEC-0005 Attach points) on the stand-in's bones as a world frame. It uses Tor's own
    /// bone, turns and offset (the grip), with the offset scaled by the stand-in's length of that bone against Tor's.
    /// Only points on the shared main skeleton.
    fn stand_in_attach(&self, k: usize) -> Option<neopets_data::anim::Affine> {
        use neopets_data::anim::BoneTable;
        let s = self.stand_in_drawn()?;
        if own_moves(s.choice).is_some() {
            // On its own skeleton: Tor's held items at its own attach points, at the chosen size (Fit is their own).
            let mut at = self.stand_in_own_point(k)?;
            let size = if self.play_as_size > 0.0 { self.play_as_size } else { s.fit };
            at.cols = at.cols.map(|c| c.map(|v| v * size));
            return Some(at);
        }
        let tor = self.player.hero.bones();
        let &(bone, angles, offset) = tor.attach.get(k)?;
        let bone = bone?;
        // A point on one of Tor's own extra bones (the sheath and the shield on his back hang from bone 33, a
        // child of his spine) is carried from the nearest bone of the shared main skeleton above it.
        let main = self.player.hero.main_joints();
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
            let own = self.player.hero.bone_frames();
            let mut rel = rigid_inverse(own.get(anchor)?).mul(own.get(bone)?);
            rel.t = rel.t.map(|v| v * scale);
            rel
        };
        let frames = s.anim.bone_frames();
        let (p, f) = (self.player.loco.position(), self.player.loco.facing);
        let mut at = placement(p, f).mul(frames.get(anchor)?).mul(&local).mul(&attach_rotation(offset.map(|v| v * scale), angles));
        // The Mods page's Sword and shield size: the held thing grows or shrinks about its grip.
        let size = if self.play_as_size > 0.0 { self.play_as_size } else { s.fit };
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
    fn tors_moves_by_action_id() {
        assert_eq!(tor_move(0), TorMove::Idle);
        assert_eq!(tor_move(158), TorMove::Idle);
        assert_eq!(tor_move(3), TorMove::Walk);
        assert_eq!(tor_move(4), TorMove::Run);
        assert_eq!(tor_move(12), TorMove::Attack);
        assert_eq!(tor_move(30), TorMove::Attack);
        assert_eq!(tor_move(32), TorMove::Hurt);
        assert_eq!(tor_move(34), TorMove::Death);
        assert_eq!(tor_move(70), TorMove::Air);
        assert_eq!(tor_move(119), TorMove::Guard);
    }
}
