//! A hero outfit playing its animations (SPEC-0005): three families (main, sub-part, face),
//! each with a playback record from neopets-sim, sampled into its joint list and composed into
//! skin matrices for the outfit's bone table.
use neopets_data::anim::{self, Affine, BoneTable, Family, FamilyData, Joint};
use neopets_sim::clip::{ClipInfo, PlaybackRecord};
use neopets_sim::hero::ClipState;

#[derive(Clone)]
struct FamilyState {
    data: FamilyData,
    record: PlaybackRecord,
    joints: Vec<Option<Joint>>,
    /// Mask bit of the family's first joint: 0 for main, N_main for sub-part and face.
    mask_base: u32,
    /// Skin bone of the family's first joint.
    skin_base: usize,
    current: Option<usize>,
    /// The playing clip is mirrored (SPEC-0005 Mirrored clips; main family only).
    mirror: bool,
    /// The kept root step of a mode 0 or 1 clip.
    kept: [f32; 3],
    /// The clip of the last tick and the first of the keys it passed (a fast clip passes two).
    passed: (usize, i32),
    /// The family's role: 0 main, 1 sub-part, 2 face (region characters may lack some).
    role: u8,
}

#[derive(Clone)]
pub struct HeroAnim {
    bones: BoneTable,
    families: Vec<FamilyState>,
    action: u32,
    /// The face override id (SPEC-0040 Behavior 3D): its face clip plays instead of the main
    /// id's until it reaches progress 0.99, then the main id's face clip returns.
    face: Option<u32>,
    /// The region's kind-16 effect lists (SPEC-0034 Layout section 1), shared by its characters.
    effect_lists: std::sync::Arc<Vec<Vec<neopets_data::region::EffectEntry>>>,
    /// The pendulum chains on the sub-part joints (SPEC-0040 Behavior 25, modes 1 and 2), and
    /// the owner's position on the last chain step.
    chains: Vec<neopets_sim::chain::Chain>,
    last_owner: Option<[f32; 3]>,
    /// The main family's translation scale selector (SPEC-0005; 0 for the heroes).
    scale_set: i16,
    /// The hero's head-look point in model space for this tick (SPEC-0040 Behavior 23A head
    /// step on joint 6), cleared when no look is requested.
    look: Option<[f32; 3]>,
    /// The neck look's joints and angles for this tick (SPEC-0040 Behavior 23A mode 1).
    neck: Option<(Vec<usize>, [f32; 6])>,
    /// The play rate last set (a clip start plays at 1 until it is set again).
    rate: f32,
    /// Online, joining: the host's clip for this character. Its own game's requests for another
    /// id and its rate changes are ignored (they restarted the host's clip every tick, so the
    /// joiner's enemies never moved).
    pinned: Option<u32>,
    /// Astride a Whinny (Whinny riding, the user's request of 2026-12-07; not in the original
    /// game): `apply_seat` bends the legs over its back.
    seat: bool,
}

/// The head joint of the hero's look (SPEC-0040 Behavior 23A, mode 0).
pub const HEAD_JOINT: usize = 6;
/// The seat's turns in radians (Whinny riding; tuned by eye on Tor): the thigh forward at the
/// hip, the shin back at the knee, the leg out over the back, the tail up.
const SEAT_HIP: f32 = -1.15;
const SEAT_KNEE: f32 = 1.35;
const SEAT_SPLAY: f32 = 0.55;
const SEAT_TAIL: f32 = 0.6;
/// Word A bit 13 of the main entry: head look allowed (SPEC-0005).
const HEAD_LOOK_BIT: u32 = 1 << 13;

/// Action ids valid for the hero tables (SPEC-0005: ids 0 to 192).
pub const ACTIONS: u32 = 193;

impl HeroAnim {
    /// `families` is main, sub-part, face, as in the hero resource table.
    pub fn new(bones: BoneTable, families: Vec<FamilyData>) -> Self {
        Self::with_roles(bones, families.into_iter().enumerate().map(|(i, f)| (i as u8, f)).collect())
    }

    /// Families with their roles (0 main, 1 sub-part, 2 face).
    pub fn with_roles(bones: BoneTable, families: Vec<(u8, FamilyData)>) -> Self {
        let n_main = families.first().map_or(0, |f| f.1.def.len());
        let mut skin_base = 0;
        let families = families
            .into_iter()
            .enumerate()
            .map(|(i, (role, data))| {
                let n = data.def.len();
                let state = FamilyState {
                    joints: vec![None; n],
                    mask_base: if i == 0 { 0 } else { n_main as u32 },
                    skin_base,
                    data,
                    record: PlaybackRecord::default(),
                    current: None,
                    mirror: false, kept: [0.0; 3], passed: (usize::MAX, 0),
                    role,
                };
                skin_base += n;
                state
            })
            .collect();
        let mut hero = Self { bones, families, action: 0, face: None, effect_lists: Default::default(), chains: Vec::new(), last_owner: None, scale_set: 0, look: None, neck: None, rate: 1.0, pinned: None, seat: false };
        hero.play(3);
        hero
    }

    pub fn action(&self) -> u32 {
        self.action
    }

    /// Whether the current main id's word A has the head-look bit (13) set (SPEC-0005).
    pub fn head_look_allowed(&self) -> bool {
        self.families.first().and_then(|f| f.data.actions.get(self.action as usize)).is_some_and(|&a| a & HEAD_LOOK_BIT != 0)
    }

    /// The head-look point in model space for this tick, or None (no look: the head keeps its
    /// animated pose).
    pub fn set_look(&mut self, point: Option<[f32; 3]>) {
        self.look = point;
    }

    /// Whether a head look is set for this tick (traces).
    pub fn has_look(&self) -> bool {
        self.look.is_some()
    }

    /// The neck look for this tick: each listed joint turned about the up axis by its angle.
    pub fn set_neck(&mut self, neck: Option<(Vec<usize>, [f32; 6])>) {
        self.neck = neck;
    }

    /// Turn joint `j` and the joints below it about the up axis through the joint by `angle`.
    fn turn_about_up(&self, m: &mut [Affine], parents: &[Option<usize>], j: usize, angle: f32) {
        self.turn_about(m, parents, j, [0.0, 1.0, 0.0], angle);
    }

    /// Astride or not (Whinny riding).
    pub fn set_seat(&mut self, on: bool) {
        self.seat = on;
    }

    /// How far the main clip of `action` carries the character each tick at rate 1: the mean
    /// length of its root steps across the ground times its clip speed (0 with no clip).
    pub fn travel(&self, action: u32) -> f32 {
        let Some(f) = self.families.first() else { return 0.0 };
        let Some(clip) = f.data.clip_for(action).and_then(|c| f.data.clips.get(c)) else { return 0.0 };
        if clip.root.is_empty() {
            return 0.0;
        }
        let mean = clip.root.iter().map(|r| r[0].hypot(r[2])).sum::<f32>() / clip.root.len() as f32;
        mean * neopets_sim::clip::clip_speed(clip.speed_byte, 1.0)
    }

    /// The seat (Whinny riding; this build's pose, not the original's): each leg turned forward
    /// at the hip and back at the knee, then out to the side over the back, and the tail
    /// lifted. A hip is a main joint beside the root, near its height, whose lowest child (the
    /// knee) hangs well below it; the tail's root is the first joint behind the hips on the
    /// middle line with a joint further back below it.
    fn apply_seat(&self, m: &mut [Affine]) {
        let parents = self.skin_parents();
        let rest = &self.bones.rest_position;
        let n = self.families.first().map_or(0, |f| f.data.def.len()).min(rest.len()).min(m.len());
        let Some(root_y) = rest.first().map(|r| r[1]).filter(|&y| y > 0.1) else { return };
        let pr = &parents;
        let children = |j: usize| (0..n).filter(move |&i| i != j && pr.get(i).copied().flatten() == Some(j));
        let mut legs: [Option<(usize, usize, f32)>; 2] = [None, None];
        for (j, r) in rest.iter().enumerate().take(n) {
            if r[0].abs() < 0.08 || (r[1] - root_y).abs() > 0.35 * root_y {
                continue;
            }
            let Some(knee) = children(j).min_by(|&a, &b| rest[a][1].total_cmp(&rest[b][1])) else { continue };
            let drop = r[1] - rest[knee][1];
            let side = usize::from(r[0] > 0.0);
            if drop > 0.25 * root_y && legs[side].is_none_or(|l| drop > l.2) {
                legs[side] = Some((j, knee, drop));
            }
        }
        let tail = (0..n)
            .filter(|&j| rest[j][0].abs() < 0.06 && (rest[j][1] - root_y).abs() < 0.3 * root_y && rest[j][2] < -0.1)
            .filter(|&j| parents.get(j).copied().flatten().is_some_and(|p| rest[p][2] > rest[j][2] + 0.02))
            .filter(|&j| children(j).any(|k| rest[k][2] < rest[j][2]))
            .max_by(|&a, &b| rest[a][2].total_cmp(&rest[b][2]));
        for (hip, knee, _) in legs.into_iter().flatten() {
            let side = rest[hip][0].signum();
            self.turn_about(m, &parents, hip, [1.0, 0.0, 0.0], SEAT_HIP);
            self.turn_about(m, &parents, knee, [1.0, 0.0, 0.0], SEAT_KNEE);
            self.turn_about(m, &parents, hip, [0.0, 0.0, 1.0], side * SEAT_SPLAY);
        }
        if let Some(t) = tail {
            self.turn_about(m, &parents, t, [1.0, 0.0, 0.0], SEAT_TAIL);
        }
    }

    /// Turn joint `j` and the joints below it by `angle` about the unit `axis` through the joint.
    fn turn_about(&self, m: &mut [Affine], parents: &[Option<usize>], j: usize, axis: [f32; 3], angle: f32) {
        let Some(o) = m.get(j).map(|a| a.apply(self.bones.rest_position.get(j).copied().unwrap_or_default())) else { return };
        let (s, c) = angle.sin_cos();
        let k = axis;
        // Rodrigues: v c + (k x v) s + k (k . v)(1 - c).
        let rot = |v: [f32; 3]| {
            let kv = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
            let x = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]];
            [0, 1, 2].map(|i| v[i] * c + x[i] * s + k[i] * kv * (1.0 - c))
        };
        let under = |mut i: usize| loop {
            if i == j {
                break true;
            }
            match parents.get(i).copied().flatten() {
                Some(p) if p != i => i = p,
                _ => break false,
            }
        };
        for (i, a) in m.iter_mut().enumerate() {
            if under(i) {
                a.cols = a.cols.map(rot);
                let d = rot([a.t[0] - o[0], a.t[1] - o[1], a.t[2] - o[2]]);
                a.t = [o[0] + d[0], o[1] + d[1], o[2] + d[2]];
            }
        }
    }

    /// The parent of each skin index across the families (main joints, then each other
    /// family's joints after its skin base).
    fn skin_parents(&self) -> Vec<Option<usize>> {
        let n_main = self.families.first().map_or(0, |f| f.data.def.len());
        let mut out = vec![None; self.bones.parents.len()];
        for (fi, f) in self.families.iter().enumerate() {
            for (i, p) in f.data.def.parents.iter().enumerate() {
                let skin = f.skin_base + i;
                let Some(slot) = out.get_mut(skin) else { break };
                *slot = p.map(|p| p as usize).map(|p| if fi == 0 || p < n_main { p } else { f.skin_base + (p - n_main) });
            }
        }
        out
    }

    /// The head step (SPEC-0040 Behavior 23A): joint 6 and the joints below it are turned about
    /// the head's position so that the head's forward axis (Z) points at the look point with its
    /// up axis levelled to world up (the level rotation and the yaw and pitch turn taken
    /// together; the stand-in for the spec's two-step joint math, Medium-Low there).
    fn apply_look(&self, m: &mut [Affine], point: [f32; 3]) {
        let Some(head) = m.get(HEAD_JOINT).copied() else { return };
        let o = head.apply(self.bones.rest_position.get(HEAD_JOINT).copied().unwrap_or_default());
        let norm = |v: [f32; 3]| {
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            (l > 1e-6).then(|| [v[0] / l, v[1] / l, v[2] / l])
        };
        let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        // The controller's look point lies below the head for a target above (its pitch quirk);
        // the head step's pitch is negated for a point above, so the elevation is mirrored back
        // (Medium-Low for the net direction in the spec).
        let Some(fwd) = norm([point[0] - o[0], o[1] - point[1], point[2] - o[2]]) else { return };
        let Some(side) = norm(cross([0.0, 1.0, 0.0], fwd)) else { return };
        let up = cross(fwd, side);
        // R = target frame x current frame transposed (the current frame's columns, made unit).
        let cur: Vec<[f32; 3]> = head.cols.iter().map(|&c| norm(c).unwrap_or(c)).collect();
        let tgt = [side, up, fwd];
        let mut r = [[0.0f32; 3]; 3];
        for (col, rc) in r.iter_mut().enumerate() {
            for (row, v) in rc.iter_mut().enumerate() {
                *v = (0..3).map(|k| tgt[k][row] * cur[k][col]).sum();
            }
        }
        let rot = |v: [f32; 3]| [0, 1, 2].map(|row| (0..3).map(|c| r[c][row] * v[c]).sum::<f32>());
        let parents = self.skin_parents();
        let under = |mut i: usize| loop {
            if i == HEAD_JOINT {
                break true;
            }
            match parents.get(i).copied().flatten() {
                Some(p) if p != i => i = p,
                _ => break false,
            }
        };
        for (i, a) in m.iter_mut().enumerate() {
            if !under(i) {
                continue;
            }
            a.cols = a.cols.map(rot);
            let d = rot([a.t[0] - o[0], a.t[1] - o[1], a.t[2] - o[2]]);
            a.t = [o[0] + d[0], o[1] + d[1], o[2] + d[2]];
        }
    }

    pub fn set_effect_lists(&mut self, lists: std::sync::Arc<Vec<Vec<neopets_data::region::EffectEntry>>>) {
        self.effect_lists = lists;
    }

    /// SPEC-0034 1.2 clip-to-list lookup: the main table entry's word A bits 14 to 21 name the
    /// region's effect list (0xFF none; an index past the table or the lists is none).
    pub fn effect_list(&self) -> Option<(usize, &[neopets_data::region::EffectEntry])> {
        let f = self.families.first()?;
        let a = *f.data.actions.get(self.action as usize)?;
        let i = ((a >> 14) & 0xFF) as usize;
        if i == 0xFF {
            return None;
        }
        self.effect_lists.get(i).map(|l| (i, l.as_slice()))
    }

    /// The actions whose effect list starts a swing trail (+0x48 = 0), with its window as
    /// fractions of the clip (diagnostic).
    pub fn trail_actions(&self) -> Vec<(usize, f32, f32)> {
        let Some(f) = self.families.first() else { return Vec::new() };
        let of = |a: u32| self.effect_lists.get(((a >> 14) & 0xFF) as usize).into_iter().flatten().filter(|e| e.trail).map(|e| (e.start, e.end)).collect::<Vec<_>>();
        f.data.actions.iter().enumerate().flat_map(|(i, &a)| of(a).into_iter().map(move |(s, e)| (i, s, e))).collect()
    }

    /// The main layer's cursor t, the clip's frame count D and the speed L in frames per tick.
    pub fn layer0_window(&self) -> Option<(f32, f32, f32)> {
        let f = self.families.first()?;
        let c = f.current?;
        Some((f.record.cursor(), f.data.clips[c].frames as f32, f.record.speed()))
    }

    /// The main family's playing clip, for the hero update of the next tick.
    pub fn clip_state(&self) -> ClipState {
        let record = self.families.first().map(|f| &f.record);
        ClipState {
            action: self.action,
            progress: record.map_or(0.0, |r| r.progress()),
            finished: record.is_some_and(|r| r.finished()),
        }
    }

    /// The main layer's clip for the block state (SPEC-0033 Behavior 4A.2): id, phase, cursor and
    /// key count.
    pub fn hold_clip(&self) -> neopets_sim::block::HoldClip {
        let record = self.families.first().map(|f| &f.record);
        neopets_sim::block::HoldClip {
            action: self.action,
            progress: record.map_or(1.0, |r| r.progress()),
            cursor: record.map_or(0.0, |r| r.cursor()),
            keys: record.and_then(|r| r.clip()).map_or(0, |c| c.frames as u32),
        }
    }

    /// Diagnostic: the main family's clip for an action: its key count, speed byte and the sum
    /// of its root records (the travel of one play at play rate 1 is this times 0.5 / speed).
    pub fn root_sum(&self, action: u32) -> Option<(usize, [f32; 3])> {
        let f = self.families.first()?;
        let c = &f.data.clips[f.data.clip_for(action)?];
        let mut sum = c.root.iter().fold([0.0f32; 3], |a, r| [a[0] + r[0], a[1] + r[1], a[2] + r[2]]);
        if f.data.actions.get(action as usize).is_some_and(|&a| a & anim::MIRROR_BIT != 0) {
            sum[0] = -sum[0];
        }
        Some((c.root.len(), sum))
    }

    /// How long the main family's clip for an action plays once through at play rate 1, in seconds (its key count
    /// over the speed byte's keys per tick, SPEC-0005; 60 ticks a second). None when the table names no clip.
    pub fn clip_seconds(&self, action: u32) -> Option<f32> {
        let f = self.families.first()?;
        let c = &f.data.clips[f.data.named_clip(action)?];
        let per_tick = neopets_sim::clip::clip_speed(c.speed_byte, 1.0).max(1e-3);
        Some(c.frames as f32 / per_tick / 60.0)
    }

    /// The main family's table names a clip for the action (no lookup-miss fallback to clip 0;
    /// SPEC-0038 Layout section 6 and Behavior 13: a missing phase is skipped).
    pub fn has(&self, action: u32) -> bool {
        self.families.first().is_some_and(|f| f.data.named_clip(action).is_some())
    }

    /// Request an action id. A change of main clip restarts the main, sub-part and face clips;
    /// the same main clip already playing starts nothing (SPEC-0005, Clip start).
    pub fn play(&mut self, action: u32) {
        self.request(action, false);
    }

    /// Request an action, restarting its clip even when it is current when `force` is set (the
    /// forced start of SPEC-0040, used by chained attack repeats). The main clip starts unless
    /// its layer holds the same clip with the same mirror flag (word A bit 12; SPEC-0005 Clip
    /// start, Mirrored clips). Sub-part and face clips are never mirrored (none is on disc).
    pub fn request(&mut self, action: u32, force: bool) {
        if self.pinned.is_some() {
            return;
        }
        self.action = action;
        // SPEC-0036: an id with no clip is not ignored; it plays clip 0 of the family.
        let main = self.families.first().filter(|f| !f.data.clips.is_empty()).map(|f| f.data.clip_for(action).unwrap_or(0));
        let mirror = self.families.first().and_then(|f| f.data.actions.get(action as usize)).is_some_and(|&a| a & anim::MIRROR_BIT != 0);
        let restart = main.is_some() && (force || main != self.families[0].current || mirror != self.families[0].mirror);
        if !restart {
            return;
        }
        let face = self.face;
        for f in &mut self.families {
            // The face clip is the override's when one is set, else the main id's.
            let id = if f.role == 2 { face.unwrap_or(action) } else { action };
            if f.data.clips.is_empty() {
                continue;
            }
            let c = f.data.clip_for(id).unwrap_or(0);
            let clip = &f.data.clips[c];
            f.record.start(
                ClipInfo {
                    frames: clip.frames as u32,
                    looping: clip.looping,
                    speed_byte: clip.speed_byte,
                    fade_in: clip.fade_in,
                },
                1.0,
            );
            f.current = Some(c);
            f.mirror = f.role == 0 && mirror;
        }
        self.rate = 1.0;
    }

    /// Online, joining: play the host's clip at the host's rate; this side's own requests for
    /// other clips (or a restart of this one) are ignored until the next pin (or `unpin`).
    pub fn pin(&mut self, action: u32, rate: f32) {
        self.pinned = None;
        if self.action != action {
            self.request(action, true);
        }
        self.set_rate(rate);
        self.pinned = Some(action);
    }

    pub fn unpin(&mut self) {
        self.pinned = None;
    }

    /// The play rate last set.
    pub fn rate(&self) -> f32 {
        self.rate
    }

    /// Set the play rate R of every family (hero clip speeds follow R every pass).
    pub fn set_rate(&mut self, rate: f32) {
        if self.pinned.is_some() {
            return;
        }
        self.rate = rate;
        // The face record is never re-timed: it keeps the speed of its clip start (SPEC-0005).
        for f in self.families.iter_mut().filter(|f| f.role != 2) {
            f.record.set_rate(rate);
        }
    }

    /// One game tick: step each family's record and combine its sample into its joints. Returns
    /// the main layer's root step for the next tick: the root record of the current key times
    /// the clip speed, doubled while a finished one-shot is held (SPEC-0040 Behavior 14C).
    pub fn tick(&mut self) -> [f32; 3] {
        self.face_step();
        let mut root = [0.0; 3];
        let sel = self.scale_set;
        for (i, f) in self.families.iter_mut().enumerate() {
            let before = f.record.cursor() as i32;
            let (Some(c), Some(s)) = (f.current, f.record.tick()) else { continue };
            let now = f.record.cursor() as i32;
            f.passed = (c, if before < now { before + 1 } else { now });
            if i == 0 {
                let clip = &f.data.clips[c];
                let scale = f.record.speed() * if f.record.finished() { 2.0 } else { 1.0 };
                // SPEC-0005 Root step in modes 0 and 1: the next key's root, set only while k < k2; otherwise the step is
                // kept. A finished clip stands still: the original doubles the kept step each tick, so a confused Flower
                // Monster is flung across the level until the border stops it (its bug, fixed here).
                if clip.mode != 2 {
                    if s.key < s.next_key {
                        f.kept = clip.root.get(s.next_key as usize).map_or([0.0; 3], |r| r.map(|v| v * f.record.speed()));
                    }
                    if f.record.finished() {
                        f.kept = [0.0; 3];
                    }
                    root = f.kept;
                    if f.mirror {
                        root[0] = -root[0];
                    }
                } else if let Some(r) = clip.root.get(s.key as usize) {
                    root = r.map(|v| v * scale);
                    // A mirrored clip's root step has its x negated (Playback 5).
                    if f.mirror {
                        root[0] = -root[0];
                    }
                }
            }
            anim::sample_into(
                &f.data.clips[c],
                s.key as usize,
                s.next_key as usize,
                s.fraction,
                f.mask_base,
                &mut f.joints,
                s.replace,
                s.blend,
                // Only main-family samples are scaled.
                &|j| if i == 0 { f.data.def.translation_scale(j, sel) } else { 1.0 },
                f.mirror.then_some(f.data.def.partners.as_slice()),
            );
        }
        root
    }

    /// Set the main family's translation scale selector (kind-3 data +0x8C).
    pub fn set_scale_set(&mut self, sel: i16) {
        self.scale_set = sel;
    }

    /// Whether `src` poses the same main skeleton as this character: the same joint count and the same parents
    /// (the Play as mod's check, play/play_as.rs).
    pub fn same_main_skeleton(&self, src: &HeroAnim) -> bool {
        match (self.families.first(), src.families.first()) {
            (Some(a), Some(b)) => !a.data.def.is_empty() && a.data.def.parents == b.data.def.parents,
            _ => false,
        }
    }

    /// The Play as mod (play/play_as.rs; this build's own, not in the original game): pose this character's main family
    /// as `src`'s is posed this tick. Each joint takes `src`'s turn, and its translation is moved from `src`'s scale set
    /// to this character's own (SPEC-0005 Per-bone translation scale), so the body keeps its own proportions on the
    /// shared skeleton. The head look, the neck turns and the Whinny seat are `src`'s too. The other families (hair,
    /// clothes, face) step their own clip of action 0, the character's standing one. Nothing changes when the main
    /// skeletons differ.
    pub fn follow_main(&mut self, src: &HeroAnim) {
        if !self.same_main_skeleton(src) {
            return;
        }
        if self.action != 0 {
            self.play(0);
        }
        self.look = src.look;
        self.neck = src.neck.clone();
        self.seat = src.seat;
        let _ = self.tick();
        let (sel, from_sel) = (self.scale_set, src.scale_set);
        let from = &src.families[0];
        let ratios: Vec<f32> = (0..from.joints.len())
            .map(|j| {
                let a = from.data.def.translation_scale(j, from_sel);
                let b = self.families[0].data.def.translation_scale(j, sel);
                if a.abs() > 1e-6 { b / a } else { 1.0 }
            })
            .collect();
        // NEOPETS_TRACE_HEADSWAY (diagnostic, report 442): the joints' size ratios once, with each joint's parent.
        if crate::envs::var_os("NEOPETS_TRACE_HEADSWAY").is_some() {
            static ONCE: std::sync::Once = std::sync::Once::new();
            let parents = self.families[0].data.def.parents.clone();
            ONCE.call_once(|| println!("FOLLOW ratios {:?} parents {:?}", ratios.iter().map(|r| (r * 1000.0).round() / 1000.0).collect::<Vec<_>>(), parents));
        }
        // Bug report 442: a joint's move away from its rest offset grows by the body's size (the root's ratio), not by
        // the joint's own ratio. Papa Hubert's head joint is 2.3 times Tor's from his chest, but he is only 1.2 times
        // Tor's size, so Tor's run, which moves the head joint itself, swung his head about twice as far for his size.
        // Nothing changes at rest, or for a joint no longer than the body's ratio. NEOPETS_PLAY_AS_BOB=0: the old rule.
        let body = ratios.first().copied().unwrap_or(1.0);
        let damp = crate::envs::var("NEOPETS_PLAY_AS_BOB").map_or(true, |v| v.trim() != "0");
        let rest = src.bones.rest_local.clone();
        if crate::envs::var_os("NEOPETS_TRACE_HEADSWAY").is_some() {
            use std::sync::atomic::{AtomicU32, Ordering};
            static N: AtomicU32 = AtomicU32::new(0);
            if N.fetch_add(1, Ordering::Relaxed) % 30 == 0 {
                let j = HEAD_JOINT;
                println!("FOLLOW head sampled {:?} rest {:?} own rest {:?} ratio {:.3} body {:.3}", from.joints.get(j).copied().flatten().map(|x| x.1), rest.get(j), self.bones.rest_local.get(j), ratios.get(j).copied().unwrap_or(1.0), body);
            }
        }
        let dst = &mut self.families[0];
        for (j, ((d, s), k)) in dst.joints.iter_mut().zip(&from.joints).zip(ratios).enumerate() {
            let r = rest.get(j).copied().filter(|_| damp && j > 0);
            *d = s.map(|(q, t)| (q, follow_translation(t, k, body, r)));
        }
        self.follow_look(src);
    }

    /// `follow_main` for a source whose main skeleton has the same joints under another header (Roberta's, 498, for a
    /// character on Tor's, 492: SPEC-0005 Hero animation data; the Play as mod's, play/play_as.rs). Each joint takes
    /// `src`'s turn on this character's own rest offset (both rest poses are translations only, with no rest turns),
    /// and the root's move is scaled by the two roots' rest offsets, so the body keeps its own build.
    pub fn follow_main_rest(&mut self, src: &HeroAnim) {
        if !self.same_main_skeleton(src) {
            return;
        }
        if self.action != 0 {
            self.play(0);
        }
        self.look = src.look;
        self.neck = src.neck.clone();
        self.seat = src.seat;
        let _ = self.tick();
        let len = |v: &[f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let root = match (self.bones.rest_local.first(), src.bones.rest_local.first()) {
            (Some(a), Some(b)) if len(b) > 1e-4 => len(a) / len(b),
            _ => 1.0,
        };
        let rest = self.bones.rest_local.clone();
        let from = &src.families[0];
        let dst = &mut self.families[0];
        for (j, (d, s)) in dst.joints.iter_mut().zip(&from.joints).enumerate() {
            *d = s.map(|(q, t)| (q, if j == 0 { t.map(|v| v * root) } else { rest.get(j).copied().unwrap_or(t) }));
        }
        self.follow_look(src);
    }

    /// Set the chain mode's chains. A link whose joint does not hang from its link joint in the
    /// sub-part skeleton is left out; returns how many were left out.
    pub fn set_chains(&mut self, chains: Vec<neopets_sim::chain::Chain>) -> usize {
        let Some(sub) = self.families.get(1) else {
            self.chains.clear();
            return chains.iter().map(Vec::len).sum();
        };
        let n_main = self.families[0].data.def.len() as u32;
        let parents = &sub.data.def.parents;
        let mut dropped = 0;
        self.chains = chains
            .into_iter()
            .map(|c| {
                c.into_iter()
                    .filter(|l| {
                        let ok = parents.get(l.joint).copied().flatten() == Some(n_main + l.hangs_from as u32);
                        dropped += usize::from(!ok);
                        ok
                    })
                    .collect()
            })
            .collect();
        self.last_owner = None;
        dropped
    }

    /// The chain step after the pose (SPEC-0040 Behavior 25, Per-tick step): the links of each
    /// chain in order, each from its link joint's world frame as the pose (with the links
    /// already stepped) gives it, with the owner placed at `position` facing `facing`. Each
    /// link's joint takes its yaw and pitch as local rotation and (0, 0, -a) as translation.
    pub fn chain_step(&mut self, position: [f32; 3], facing: [f32; 3]) {
        use neopets_sim::chain::{Frame, link_rotation, motion_unit, step_link};
        if self.chains.is_empty() || self.families.len() < 2 {
            return;
        }
        let moved = self.last_owner.map_or([0.0; 3], |l| std::array::from_fn(|i| position[i] - l[i]));
        let u = motion_unit(moved);
        self.last_owner = Some(position);
        // Characters face +Z in model space: the owner's frame turns +Z onto the facing.
        let (s, c) = facing[0].atan2(facing[2]).sin_cos();
        let root = Affine { cols: [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]], t: position };
        let base = self.families[1].skin_base;
        let mut chains = std::mem::take(&mut self.chains);
        for link in chains.iter_mut().flatten() {
            let Some(w) = self.bone_frames().get(base + link.hangs_from).copied() else { continue };
            let m = root.mul(&w);
            let f = Frame { x: m.cols[0], y: m.cols[1], z: m.cols[2], p: m.t };
            let (theta, phi) = step_link(link, &f, u);
            if let Some(j) = self.families[1].joints.get_mut(link.joint) {
                *j = Some((link_rotation(theta, phi), [0.0, 0.0, -link.k.a]));
            }
        }
        self.chains = chains;
    }

    /// Diagnostic: per main joint, (joint, parent, sampled translation, rest local translation).
    pub fn main_translations(&self) -> Vec<(usize, Option<u32>, Option<[f32; 3]>, [f32; 3])> {
        let Some(f) = self.families.first() else { return Vec::new() };
        (0..f.joints.len())
            .map(|i| (i, f.data.def.parents.get(i).copied().flatten(), f.joints[i].map(|j| j.1), self.bones.rest_local.get(i).copied().unwrap_or_default()))
            .collect()
    }

    /// The bone table the animation poses.
    pub fn bones(&self) -> &BoneTable {
        &self.bones
    }

    /// The main family's joint count (its joints are skin bones 0 to n - 1).
    pub fn main_joints(&self) -> usize {
        self.families.first().map_or(0, |f| f.data.def.len())
    }

    /// The face-id setter: writes only the override (its clip starts on the next step).
    pub fn set_face(&mut self, id: Option<u32>) {
        self.face = id;
    }

    fn start_face(f: &mut FamilyState, id: u32) {
        let Some(c) = f.data.clip_for(id) else { return };
        let clip = &f.data.clips[c];
        f.record.start(ClipInfo { frames: clip.frames as u32, looping: clip.looping, speed_byte: clip.speed_byte, fade_in: clip.fade_in }, 1.0);
        f.current = Some(c);
    }

    /// Behavior 3D step 6: the override's face clip starts unless the face record holds it;
    /// once it holds it at progress 0.99 or more, the override is cleared and the main id's face
    /// clip starts at once.
    fn face_step(&mut self) {
        let (Some(id), action) = (self.face, self.action) else { return };
        let Some(f) = self.families.iter_mut().find(|f| f.role == 2) else { return };
        let wanted = f.data.clip_for(id);
        if wanted.is_some() && f.current != wanted {
            Self::start_face(f, id);
        } else if wanted.is_some() && f.record.progress() >= 0.99 {
            self.face = None;
            Self::start_face(f, action);
        }
    }

    /// The main clip's and the face clip's progress and loop flags (SPEC-0040 Behavior 22B).
    pub fn emote_view(&self) -> neopets_sim::emote::Actor {
        let state = |role: u8| {
            self.families.iter().find(|f| f.role == role).map_or((1.0, false), |f| {
                let looping = f.current.is_some_and(|c| f.data.clips[c].looping);
                (if f.record.finished() { 1.0 } else { f.record.progress() }, looping)
            })
        };
        let (mp, ml) = state(0);
        let (fp, fl) = state(2);
        neopets_sim::emote::Actor {
            main: self.action as i32,
            main_progress: mp,
            main_looping: ml,
            face: self.face.map_or(-1, |f| f as i32),
            face_progress: fp,
            face_looping: fl,
        }
    }

    /// The packed sound word (word B) of an action in the main family's table (SPEC-0031
    /// section 10).
    pub fn sound_word(&self, action: u32) -> Option<u32> {
        self.families.first()?.data.sounds.get(action as usize).copied()
    }

    /// The blocks the first 167 entries of the main table name (creature-block references).
    pub fn sound_blocks(&self) -> Vec<u32> {
        let mut out: Vec<u32> = self.families.first().map_or(&[][..], |f| &f.data.sounds[..]).iter().take(167).filter_map(|&w| sound_block(w)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The layer-0 family's playing clip and the integer part of its frame cursor (the footstep
    /// rule's remembered frame, SPEC-0031).
    pub fn layer0(&self) -> Option<(usize, i32)> {
        let f = self.families.first()?;
        Some((f.current?, f.record.cursor() as i32))
    }

    /// The frame bits of the main layer's keys passed since `last` (its clip and key then): the keys after it up to the
    /// current one in the same clip, else the current one alone.
    pub fn passed_bits(&self, last: Option<(usize, i32)>) -> u32 {
        let Some(f) = self.families.first() else { return 0 };
        let Some((c, now)) = self.layer0() else { return 0 };
        let from = last.filter(|&(k, t)| k == c && t < now).map_or(now, |(_, t)| t + 1);
        let bits = &f.data.clips[c].frame_bits;
        (from.max(0)..=now).filter_map(|t| bits.get(t as usize)).fold(0, |a, b| a | b)
    }

    /// Table-B frame bits on the current frame of every family's playing clip, ORed (the
    /// attack window query of SPEC-0005/SPEC-0036), with the keys a fast clip stepped over on this tick.
    pub fn frame_bits(&self) -> u32 {
        self.families
            .iter()
            .filter_map(|f| {
                let c = f.current?;
                if f.record.finished() {
                    return None;
                }
                let now = f.record.cursor() as i32;
                let from = if f.passed.0 == c { f.passed.1.min(now) } else { now };
                let bits = &f.data.clips[c].frame_bits;
                bits.get(now as usize)?;
                Some((from.max(0)..=now).filter_map(|k| bits.get(k as usize)).fold(0, |a, b| a | b))
            })
            .fold(0, |a, b| a | b)
    }

    /// Bone world frames in model space: W_i = S_i × translate(rest position_i).
    /// Diagnostic: each family's role, joint count and skin base, and how many of its joints'
    /// parents agree with the model's bone table (a skeleton of another model would not).
    /// Diagnostic: joints whose posed distance to their parent differs from the rest distance
    /// by more than 20 % (a rotation-only pose keeps every bone's length): (bone, rest, posed).
    pub fn bone_lengths(&self) -> Vec<(usize, f32, f32)> {
        let frames = self.bone_frames();
        let d = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        (0..frames.len())
            .filter_map(|j| {
                let p = self.bones.parents.get(j).copied().flatten()?;
                let rest = d(self.bones.rest_position[j], self.bones.rest_position[p]);
                let posed = d(frames[j].t, frames[p].t);
                ((posed - rest).abs() > 0.2 * rest.max(0.05)).then_some((j, rest, posed))
            })
            .collect()
    }

    /// Diagnostic: for joints `js` of the main family, the mesh's rest offset length and, per
    /// clip, the first frame's translation length (None where the clip does not animate it).
    pub fn clip_offsets(&self, js: &[usize]) -> Vec<String> {
        let Some(f) = self.families.first() else { return Vec::new() };
        let len = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let mut out = vec![format!("rest {:?}", js.iter().map(|&j| self.bones.rest_local.get(j).map(|&v| (len(v) * 100.0).round() / 100.0)).collect::<Vec<_>>())];
        for (c, clip) in f.data.clips.iter().enumerate() {
            let row: Vec<Option<f32>> = js.iter().map(|&j| clip.bones.iter().position(|&b| b as usize == j + f.skin_base).filter(|_| clip.frames > 0).map(|i| (len(clip.translation(0, i)) * 100.0).round() / 100.0)).collect();
            out.push(format!("clip {c} ({} frames) {row:?}", clip.frames));
        }
        out
    }

    pub fn rig_check(&self) -> Vec<String> {
        self.families
            .iter()
            .map(|f| {
                let n = f.data.def.parents.len();
                let agree = (0..n).filter(|&j| {
                    let bone = f.skin_base + j;
                    let model = self.bones.parents.get(bone).copied().flatten();
                    let skel = f.data.def.parents[j].map(|p| f.skin_base + p as usize);
                    model == skel
                }).count();
                let sets = f.data.def.scales.first().map_or(0, |v| v.len());
                let sample: Vec<String> = [1usize, 3, 4, 5, 10].iter().filter_map(|&j| f.data.def.scales.get(j).map(|v| format!("{j}:{v:?}"))).collect();
                let modes: std::collections::BTreeMap<u8, usize> = f.data.clips.iter().fold(std::collections::BTreeMap::new(), |mut m, c| { *m.entry(c.mode as u8).or_insert(0) += 1; m });
                format!("role {} joints {n} skin base {} parents agree {agree}/{n} (model bones {}) scale sets {sets} selector {} scales {} | current clip mode {:?} | clip modes {modes:?}", f.role, f.skin_base, self.bones.parents.len(), self.scale_set, sample.join(" "), f.current.and_then(|c| f.data.clips.get(c)).map(|c| c.mode))
            })
            .collect()
    }

    pub fn bone_frames(&self) -> Vec<Affine> {
        self.skin_matrices()
            .into_iter()
            .zip(&self.bones.rest_position)
            .map(|(s, &rest)| Affine { cols: s.cols, t: s.apply(rest) })
            .collect()
    }

    /// The pose's skin matrices before the head look and the neck turns.
    fn posed_matrices(&self) -> Vec<Affine> {
        fn family(f: &FamilyState) -> Family<'_> {
            Family {
                def: &f.data.def,
                skin_base: f.skin_base,
                joints: &f.joints,
            }
        }
        // A stand-in with no families (placeholder models) has no bones to pose.
        let Some(main) = self.families.first() else { return Vec::new() };
        let others: Vec<Family> = self.families.iter().skip(1).map(family).collect();
        anim::skin_matrices(&self.bones, &family(main), &others)
    }

    /// The head's place in model space as the head look turns about it (`apply_look`'s origin).
    fn look_origin(&self) -> Option<[f32; 3]> {
        let m = self.posed_matrices();
        m.get(HEAD_JOINT).map(|h| h.apply(self.bones.rest_position.get(HEAD_JOINT).copied().unwrap_or_default()))
    }

    /// The Play as mod: `src`'s head look, moved by the two heads' places, so this head looks the way `src`'s does.
    /// The look point is made for `src`'s head; taken as it is, it swung a head at another place about as the hero
    /// walked (Papa Hubert's 16 degrees side to side and 26 up and down to Tor's 4.5 and 8: the user's report 436).
    fn follow_look(&mut self, src: &HeroAnim) {
        self.look = match (src.look, src.look_origin(), self.look_origin()) {
            (Some(p), Some(theirs), Some(mine)) => Some(std::array::from_fn(|i| p[i] + mine[i] - theirs[i])),
            (look, ..) => look,
        };
    }

    pub fn skin_matrices(&self) -> Vec<Affine> {
        let mut m = self.posed_matrices();
        if m.is_empty() {
            return m;
        }
        if let Some(p) = self.look {
            self.apply_look(&mut m, p);
        }
        if let Some((joints, angles)) = &self.neck {
            let parents = self.skin_parents();
            for (&j, &a) in joints.iter().zip(angles) {
                if a != 0.0 {
                    self.turn_about_up(&mut m, &parents, j, a);
                }
            }
        }
        if self.seat {
            self.apply_seat(&mut m);
        }
        m
    }

    pub fn status(&self) -> String {
        let Some(main) = self.families.first() else { return "Animation: no families".into() };
        match main.current {
            Some(c) => {
                let clip = &main.data.clips[c];
                format!(
                    "Animation (SPEC-0005): action {} -> main clip {c} ({} frames, {}, S {}), cursor {:.2}. - and = change action",
                    self.action,
                    clip.frames,
                    if clip.looping { "loop" } else { "one-shot" },
                    clip.speed_byte,
                    main.record.cursor()
                )
            }
            None => format!("Animation: action {} has no clip. - and = change action", self.action),
        }
    }
}

/// The Play as mod's translation for one joint (`HeroAnim::follow_main`; bug report 442): `t` is the source's sampled
/// translation, `k` the joint's own size ratio, `body` the root's. With the source's rest offset `rest`, the rest part
/// grows by `k` and the move away from it by `body` when `k` is the larger; else (or with no rest) all of it by `k`.
pub fn follow_translation(t: [f32; 3], k: f32, body: f32, rest: Option<[f32; 3]>) -> [f32; 3] {
    match rest {
        Some(r) if k > body => [0, 1, 2].map(|i| k * r[i] + body * (t[i] - r[i])),
        _ => t.map(|v| v * k),
    }
}

/// Skin one part: v' = Σ w_k S_(bone_k) v for positions; normals turn with the first bone's
/// rotation only, as the vertex program does (SPEC-0004). The normal is renormalised here; the
/// lit program uses it for lighting.
pub fn skin_part(
    matrices: &[Affine],
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    weights: &[[f32; 3]],
    bones: &[[u16; 3]],
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let get = |b: u16| matrices.get(b as usize).unwrap_or(&Affine::IDENTITY);
    let pos = positions
        .iter()
        .zip(weights.iter().zip(bones))
        .map(|(p, (w, b))| {
            let mut out = [0.0; 3];
            for k in 0..3 {
                let q = get(b[k]).apply(*p);
                for (o, v) in out.iter_mut().zip(q) {
                    *o += w[k] * v;
                }
            }
            out
        })
        .collect();
    let nrm = normals
        .iter()
        .zip(bones)
        .map(|(n, b)| {
            let v = get(b[0]).rotate(*n);
            let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if len > 0.0 { v.map(|c| c / len) } else { *n }
        })
        .collect();
    (pos, nrm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skinning_matches_spec_vector() {
        // SPEC-0004: bone 0 translates by (0, 1, 0), bone 1 by (0, 0, 2); p = (1, 0, 0).
        let m = [
            Affine { t: [0.0, 1.0, 0.0], ..Affine::IDENTITY },
            Affine { t: [0.0, 0.0, 2.0], ..Affine::IDENTITY },
        ];
        let (p, _) = skin_part(&m, &[[1.0, 0.0, 0.0]], &[], &[[0.5, 0.5, 0.0]], &[[0, 1, 0]]);
        assert_eq!(p[0], [1.0, 0.5, 1.0]);
        // Weights are not renormalised.
        let (p, _) = skin_part(&m, &[[1.0, 0.0, 0.0]], &[], &[[0.5, 0.25, 0.0]], &[[0, 1, 0]]);
        assert_eq!(p[0], [0.75, 0.5, 0.5]);
    }
}

/// The block a packed sound word names: bits 0 to 7 the index (255 none), bits 8 to 10 the group
/// (0: 347 + index, 1: 350 + index, 2: 395 + index).
pub fn sound_block(w: u32) -> Option<u32> {
    let index = w & 0xFF;
    if index == 255 {
        return None;
    }
    match (w >> 8) & 7 {
        0 => Some(347 + index),
        1 => Some(350 + index),
        2 => Some(395 + index),
        _ => None,
    }
}

/// The key of the clip at which a packed sound word's cue starts (bits 20 to 30; SPEC-0005 Cue start frame).
pub fn sound_start(w: u32) -> f32 {
    ((w >> 20) & 0x7FF) as f32
}

/// The cue of a packed sound word (bits 11 to 19; 511 none) and its keep-alive bit (31).
pub fn sound_cue(w: u32) -> Option<(i32, bool)> {
    let cue = (w >> 11) & 0x1FF;
    (cue != 511).then_some((cue as i32, w & 0x8000_0000 != 0))
}

#[cfg(test)]
mod sound_word_tests {
    use super::*;

    #[test]
    fn a_long_joint_moves_by_the_body_size() {
        // Report 442: the head joint is 2.3 times longer, the body 1.2 times: at rest the joint keeps its own length,
        // and a move of 0.1 away from rest becomes 0.12, not 0.23.
        let rest = [0.0, 0.2, 0.0];
        assert_eq!(follow_translation(rest, 2.3, 1.2, Some(rest)), [0.0, 2.3 * 0.2, 0.0]);
        let moved = follow_translation([0.1, 0.2, 0.0], 2.3, 1.2, Some(rest));
        assert!((moved[0] - 0.12).abs() < 1e-6 && (moved[1] - 0.46).abs() < 1e-6, "{moved:?}");
        // A joint no longer than the body, or with no rest offset, keeps its own ratio for all of it.
        assert_eq!(follow_translation([0.1, 0.2, 0.0], 0.9, 1.2, Some(rest)), [0.1 * 0.9, 0.2 * 0.9, 0.0]);
        assert_eq!(follow_translation([0.1, 0.2, 0.0], 2.0, 1.2, None), [0.2, 0.4, 0.0]);
    }

    #[test]
    fn packed_sound_word() {
        // 0x80002101: index 1, group 1, cue 4, keep-alive: block 351, cue 4.
        assert_eq!(sound_block(0x8000_2101), Some(351));
        assert_eq!(sound_cue(0x8000_2101), Some((4, true)));
        assert_eq!(sound_start(0x8000_2101), 0.0);
        // Key 10 beside the same cue.
        assert_eq!((sound_start(0x00A0_2101), sound_cue(0x00A0_2101)), (10.0, Some((4, false))));
        assert_eq!(sound_block(0x0000_21FF), None);
    }
}
