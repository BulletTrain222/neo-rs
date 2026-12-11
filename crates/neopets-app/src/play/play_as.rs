//! Play as (a built-in mod on the Mods page, off by default; this build's own, not in the original game): Tor is drawn
//! as another of his family who shares his skeleton. These are kind-3 records whose main family is the global set -7
//! (SPEC-0006 Character regions; SPEC-0005 families): header 492, Tor's own main skeleton, with a scale set of their
//! own. The choices are Lucy, his sister (region 914), and Papa Hubert, his father (region 926), each read from the
//! disc when chosen.
//!
//! Only the look changes. Tor's own skeleton still plays the game: his moves, hits, hurt capsules, reach and sounds
//! are his. Each tick the stand-in's body takes Tor's pose at its own proportions (`HeroAnim::follow_main`). The
//! weapon, shield and Rope Gun are drawn at Tor's attach points on the stand-in's bones, so they sit in its hands.
//! Tor's armour and the Tattered Cloak are not drawn on it (they are Tor's own models). Roberta is never swapped:
//! her skeleton is another. Only player 1 is swapped.
use super::*;

/// The character slot the stand-in's region is loaded into.
pub(super) const STAND_IN_SLOT: u8 = 246;
/// The choices after Tor himself: the name the Mods page shows, the region resource holding the record, and the
/// record's name there.
pub const CHOICES: [(&str, u32, &str); 2] = [("Lucy", 914, "Lucy"), ("Papa Hubert", 926, "Hubert")];

/// The chosen stand-in: its choice (1 or 2), its model, its animation, and its record's colour slots (SPEC-0006
/// kind-3 colour words: the fur and clothes tints, as the character is drawn in its own world).
pub struct StandIn {
    pub choice: u8,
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
        let Some(&(_, region, _)) = CHOICES.get(want as usize - 1) else { return };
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
        let Some(&(label, wanted_region, name)) = CHOICES.get((want as usize).wrapping_sub(1)) else { return };
        if region != wanted_region {
            return;
        }
        let Some((pl, model, mut anim, _, _)) = loaded.into_iter().find(|c| c.0.name == name) else {
            eprintln!("Play as {label}: no record named {name} in region {region}");
            return;
        };
        if !anim.same_main_skeleton(&self.player.hero) {
            eprintln!("Play as {label}: its main skeleton is not Tor's");
            return;
        }
        anim.follow_main(&self.player.hero);
        let fit = size_against(self.player.hero.bones(), anim.bones(), self.player.hero.main_joints());
        // NEOPETS_TRACE_PLAY_AS (diagnostic): the stand-in as it arrives.
        if std::env::var_os("NEOPETS_TRACE_PLAY_AS").is_some() {
            println!("PLAY AS {label}: record {} of region {region}, scale set {}, {} bones, {} parts, size {fit:.3} of Tor's", pl.name, pl.scale_set, anim.bones().len(), model.parts.len());
        }
        let slots = slot_colours(&pl.colours);
        self.stand_in = Some(StandIn { choice: want, model, anim, slots, fit });
        self.spawned = false;
    }

    /// The stand-in drawn for player 1: only while Tor is the hero.
    pub fn stand_in_drawn(&self) -> Option<&StandIn> {
        self.stand_in.as_ref().filter(|s| self.hero_index == 0 && s.anim.same_main_skeleton(&self.player.hero))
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

    /// After player 1's pose for the tick: the stand-in takes it.
    pub(super) fn stand_in_follow(&mut self) {
        if self.hero_index != 0 {
            return;
        }
        if let Some(s) = self.stand_in.as_mut() {
            s.anim.follow_main(&self.player.hero);
        }
    }

    /// Tor's attach point `k` (SPEC-0005 Attach points) on the stand-in's bones as a world frame. It uses Tor's own
    /// bone, turns and offset (the grip), with the offset scaled by the stand-in's length of that bone against Tor's.
    /// Only points on the shared main skeleton.
    fn stand_in_attach(&self, k: usize) -> Option<neopets_data::anim::Affine> {
        use neopets_data::anim::BoneTable;
        let s = self.stand_in_drawn()?;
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
        if self.stand_in_drawn().is_some() {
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
