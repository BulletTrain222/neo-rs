//! Common enemies, class 17 (SPEC-0038): the think loop's pre-step (awareness countdown, alert
//! flag, per-state switch), the notice check (Behavior 3) with the band factors (Behavior 18),
//! the state setter (Behavior 5), the idle picker (Behavior 8), the agro machine (Behavior 44:
//! set-up, rush, keep distance, strafe, search after lost sight, hit reactions), the normal
//! attack choice (Behavior 7), the distance draws (Behavior 4), the attack sequencer (Behavior 13:
//! melee, charge and loop states), the agro tail with the leash (Behavior 23), the chase stop
//! (Behavior 48.6), the take-hit hook (Behavior 37), the dead state (Behaviors 34 and 36) and the
//! melee and missile defences (outers 5 to 8, with the defence hold and exit), and the
//! counter-attack choice (Behavior 14), the distance-hide gate (Behavior 24) and state 14,
//! retreat home and hide (Behavior 38), and the wait in line (outer 12) under the attack
//! manager (`attackmgr`, Behavior 45).
//!
//! The alarm groups (Behavior 3: the notice gate and the alarm-group check).
//!
//! Socialize (Behavior 10) is built without its companion-row branch for a script-held peer.
//! Not covered: the global AI pause (state 20; its word has no known writer) and state 9's +0xC4
//! branch (zero on every disc record). Theft is the host's; reanimation, state 16 of rows 224,
//! 226 and 227, is built. The alerted search (state 2) aims at the last-seen point and does not
//! walk, as the spec says.
//!
//! The grab-and-throw (SPEC-0038 Behavior 15, SPEC-0029 Behavior 23): a flag 0x08 slot's strike
//! state runs the machine in `grab`. The aim point of the grab point choice moves nothing, so it is
//! not computed. Not covered: the hold's touched-flag and path release (the host pins a held hero,
//! so neither can happen here; R-0158).
//!
//! Flyers (SPEC-0038 "Flyer", Behaviors 2 step 4, 34 step 2, 37 step 7, 41, 44 and 48; SPEC-0040
//! Behavior 14D item 7 and Behavior 21): the airborne test, the retarget countdown with the
//! re-launch (state 22), grounding on death and on hit kind 0, the flying animation ids, the
//! flying row speed along the movement class axis and the goal height the host's keeper follows.
//!
//! Statuses (SPEC-0029 Behavior 27): the apply with its element immunity and defaults, the
//! stunned state 4, poison and fire hits, the slow and speed scales and the outgoing curse and
//! strength scales, and confusion's outer 11 (Behavior 44). Not covered: the status display.

use crate::hero::Vec3;
use crate::rng::Rng;

pub const MELEE: u16 = 0;
pub const MISSILE: u16 = 1;
pub const UNUSED: u16 = 0xFFFF;

/// One attack slot k of the monster row (SPEC-0038 Layout section 2, offsets + 4k or + 2k).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slot {
    pub kind: u16,
    pub orient: bool,
    pub trigger_max: f32,
    pub trigger_min: f32,
    pub chance: f32,
    pub special: f32,
    pub wind_speed: f32,
    pub strike_speed: f32,
    pub recover_speed: f32,
    pub arc: f32,
    pub range: f32,
    pub delay_max: f32,
    pub delay_min: f32,
    pub charge: i32,
    pub charge_max: f32,
    pub charge_min: f32,
    pub damage: f32,
    pub knockback: f32,
    /// The grab-and-throw's throw speed (row 0x41C + 4k).
    pub throw_speed: f32,
    pub flags: u32,
    pub spawn_cap: u16,
    pub loopable: bool,
    pub loop_min: i32,
    pub loop_max: i32,
    pub loop_hold: f32,
    /// The blocked-charge kind (+0x2AC), the stun range (max +0x27C, min +0x28C) and type
    /// (+0x29C) of a blocked charge.
    pub blocked_charge: i32,
    /// The counter-attack trigger code and chance (SPEC-0038 Layout section 5, Behavior 14).
    pub counter_trigger: i32,
    pub counter_chance: f32,
    /// The slot's Neopoint steal (SPEC-0029 Behavior 11a): range, selector and chance.
    pub steal_min: i32,
    pub steal_max: i32,
    pub steal_selector: u32,
    pub steal_chance: f32,
    pub stun_max: f32,
    pub stun_min: f32,
    pub stun_type: i32,
    /// The attack's damage alignment (its element; SPEC-0029 Layout 4).
    pub alignment: i32,
    /// Spawn count (+0x33C) and the missile values of the spawners.
    pub spawn_count: i32,
    pub missile: crate::projectile::Missile,
}

/// The monster-row values class 17 reads (SPEC-0038 Layout section 2).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Params {
    pub approach: u16,
    pub hostile: bool,
    pub display_default: bool,
    pub can_fly: i32,
    pub search_max: f32,
    pub search_min: f32,
    pub attack_timer_max: f32,
    pub attack_timer_min: f32,
    pub approach_timer_max: f32,
    pub approach_timer_min: f32,
    pub turn: f32,
    /// The flyer words: turn (0x88), idle and agro velocity (0x8C, 0x90), ground timer max and
    /// min (0x98, 0x9C) and Max Fly Height (0xB4).
    pub fly_turn: f32,
    pub fly_idle: f32,
    pub fly_agro: f32,
    pub ground_max: f32,
    pub ground_min: f32,
    pub max_fly: f32,
    pub distance_hide: bool,
    pub weight: u16,
    pub standoff: f32,
    pub hide_distance: f32,
    pub hide_chance: f32,
    pub reanimate: Option<(i32, i32)>,
    pub flying_hit: i32,
    pub anger: bool,
    pub view_angle: f32,
    pub awareness: i32,
    pub awareness_timer: f32,
    pub chance_far: f32,
    pub chance_near: f32,
    pub range_far: f32,
    pub range_near: f32,
    pub always_sight: bool,
    pub rush: (f32, f32),
    pub desired: (f32, f32),
    pub retreat: (f32, f32),
    pub strafe: (f32, f32),
    pub backbiter: f32,
    pub disappear: i32,
    /// Alignment (+0x3C): the element of every projectile the enemy fires.
    pub element: i32,
    pub slots: [Slot; 4],
    pub defence: Defence,
    /// The map search of the item types 0 and 1 (Behavior 9): chance, cooldown draw (min,
    /// max), type and the greedy hostile range; None when the row's flag is clear.
    pub map_search: Option<MapSearch>,
    /// The socialize words when the row's flag (0x40) is set: only a flagged enemy is a peer.
    pub social: Option<Social>,
    /// The row's own pair distance and countdown ranges, flag or not: every enemy in states 5
    /// to 7 scans for a flagged peer and draws its own countdowns (SPEC-0038 Behavior 10,
    /// correction answered 2026-11-28; the build let only flagged enemies start a chat).
    pub chat_words: Social,
}

/// A row's socialize values (SPEC-0038 Behavior 10).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Social {
    pub pair: f32,
    pub talk: (f32, f32),
    pub quiet: (f32, f32),
}

/// A common enemy a socializer may pair with (Behavior 10's peer test inputs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peer {
    pub id: u64,
    pub position: Vec3,
    pub state: u32,
    pub quiet: i32,
    /// The peer's pair distance (its flag is set), and its navmesh.
    pub pair: f32,
    pub mesh: Option<usize>,
}

/// One character a caster's map search may pick (SPEC-0038 Behavior 43's picker inputs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    pub id: u64,
    pub position: Vec3,
    /// Status 4 (strength) is active: the one status the picker tests (SPEC-0038 Behavior 43,
    /// SPEC-0064 Map-search spells item 4; no animation is tested).
    pub strength: bool,
    /// Current HP below maximum.
    pub wounded: bool,
    /// Not hidden, not script-held, not a petpet.
    pub filter: bool,
    /// A positive reanimation countdown.
    pub reanimating: bool,
}

/// The character keys the spell picker never takes (SPEC-0038 Behavior 43 and SPEC-0064 Map-search spells item 1,
/// R-0378: 1362, 1364 and 1365, and the minion kinds' own keys).
pub fn spell_excluded_key(key: i16) -> bool {
    matches!(key, 1362 | 1364 | 1365 | 2831..=2837 | 2851..=2857 | 2862 | 2863 | 2871 | 2874..=2877)
}

/// A row's map search (Behavior 9): types 0 and 1 look for items, 2 to 8 for a spell's target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapSearch {
    pub distance: f32,
    pub chance: f32,
    pub timer: (i32, i32),
    pub kind: u32,
    pub greedy: f32,
}

/// The defence words of the monster row (SPEC-0038 Layout section 2, 0xE0 to 0x108).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Defence {
    /// Missile defend time (0xE0): the defence hold set when a defence starts, and the missile
    /// look-ahead in ticks.
    pub hold: i32,
    /// Missile dodge and block chances (0xE4, 0xE8).
    pub missile: (f32, f32),
    /// Melee block and dodge chances for quick, normal and heavy swings (0xEC to 0xF4, 0xF8 to
    /// 0x100).
    pub block: [f32; 3],
    pub dodge: [f32; 3],
    /// Defence timer min and max (0x104, 0x108), drawn when a defence ends.
    pub exit: (f32, f32),
    /// Blocking Angle (0x10C; SPEC-0036 Hit detection step 4).
    pub angle: f32,
}

/// The clip entry a locomotion mode plays from the seven values of the shared slot setter
/// (SPEC-0029 Behavior 2; R-0067): modes 0 to 4 read values 1 to 5, mode 6 the 6th and mode 5
/// the 7th; -1 (or any other mode) plays nothing.
pub fn slot_entry(slots: &[i32; 7], mode: u8) -> Option<u32> {
    let v = match mode {
        0..=4 => slots[mode as usize],
        5 => slots[6],
        6 => slots[5],
        _ => -1,
    };
    u32::try_from(v).ok()
}

/// The hero's reach and facing arc for the melee defence (hero +0x14B8 and +0x14B4, set at
/// spawn: 8.0 units and cosine 0.5 for both heroes).
pub const DEFENCE_REACH: f32 = 8.0;
pub const DEFENCE_ARC: f32 = 0.5;

/// The swing class of a hero attack sub-state (R-0017): 0 quick, 1 normal, 2 heavy, None for a
/// sub-state that never draws a block or dodge. `hero` 0 is Tor, 1 Roberta.
pub fn swing_class(hero: usize, sub: u8) -> Option<u8> {
    match (hero, sub) {
        (0, 5 | 6) => Some(0),
        (0, 2 | 3 | 9) => Some(1),
        (0, 4 | 7 | 8 | 12) => Some(2),
        (1, 5 | 6 | 7 | 10) => Some(0),
        (1, 2 | 3 | 8 | 11 | 12) => Some(1),
        (1, 4) => Some(2),
        _ => None,
    }
}

/// What the enemy sees this tick (computed by the caller from the world).
pub struct View<'a> {
    pub position: Vec3,
    pub facing: Vec3,
    pub hero: Vec3,
    pub hero_facing: Vec3,
    /// The hero is attackable (not dead, held, blocking or hit-locked; Behavior 7, step 1).
    pub hero_attackable: bool,
    /// A dialogue box or a book page is open: he stands in the wait state (state 20).
    pub paused: bool,
    /// The band factors F1 and F2 for the hero's action state (Behavior 18).
    pub bands: (f32, f32),
    /// The sight line to the hero is clear.
    pub sight: bool,
    /// Nothing stands between the hero and the hand that seizes him (asked while the grab machine runs).
    pub grab_path: bool,
    /// The active hero wears the Tattered Cloak (item 126).
    pub cloak: bool,
    /// The enemies this one has spawned that are still alive.
    pub summons_alive: u32,
    /// A navmesh route to the hero exists, and the hero is on the walk mesh.
    pub route: bool,
    pub hero_on_mesh: bool,
    /// Outer 9's search goal (`Enemy::search_goal`) lies on a triangle of the enemy's current
    /// navmesh (x and z only; SPEC-0038 Behavior 44 outer 9).
    pub goal_on_mesh: bool,
    /// The current walk waypoint (leash, waypoint arrival tests).
    pub waypoint: Vec3,
    /// The blocked flag (0xCC4), a fresh block (its timer at 120: a border pushed the enemy on
    /// the last motion step; SPEC-0056 Blocked flag) and the enemy's speed this tick (units per
    /// tick).
    pub blocked: bool,
    pub fresh_block: bool,
    pub speed: f32,
    /// The ground gap: position height minus the ground height under it (hit kind 7's landing).
    pub gap: f32,
    /// A weapon volume touches one of the hero's bone capsules this tick (the strike test).
    pub contact: bool,
    /// The hero guards and faces this enemy (dot of the facings at most -0.5).
    pub hero_blocks: bool,
    /// The hero is held by a grab (state 53).
    pub hero_held: bool,
    /// The hero's touched flag is set (his motion record's contact flag; SPEC-0029 Behavior 23,
    /// R-0278: the grab gate's test, not a stun status). The field keeps its old name.
    pub hero_stunned: bool,
    /// The hero's melee swing class while it swings (swing_class), None otherwise.
    pub hero_swing: Option<u8>,
    /// The swing query itself, true in Tor's sub-states 10 and 11 too, which have no class (SPEC-0038 Melee defence).
    pub hero_swinging: bool,
    /// The active hero's recover window: table-B bit 0x800 on one of its playing clips this tick
    /// (SPEC-0038 Behavior 14).
    pub hero_recover: bool,
    /// L1 held in pad slot 0 (mask 0x0004 of the held-button word; Behavior 14 code 5).
    pub l1_held: bool,
    /// A live hero shot's path over the look-ahead meets this enemy's body capsule, and whether
    /// any hero shot is live.
    pub missile_threat: bool,
    pub hero_shot_live: bool,
    /// How many live hero shot slots' look-ahead paths meet the body (each rolls both defence
    /// chances), and whether the LAST live slot's does (outer 6's repeated test).
    pub missile_hits: u8,
    pub missile_last: bool,
    /// The characters a caster may pick, this enemy's id, whether it is wounded, and the sight
    /// test from it to a point (Behavior 43).
    pub candidates: &'a [Candidate],
    pub self_id: u64,
    pub wounded: bool,
    pub sees: Option<&'a dyn Fn(Vec3) -> bool>,
    /// The socializing enemies of the world and this enemy's navmesh (Behavior 10).
    pub peers: &'a [Peer],
    pub mesh_id: Option<usize>,
    /// State 9's named target: its position and movement type, when it is present.
    pub followed: Option<(Vec3, u8)>,
    /// Event bits on the current frame: 0x20 is the release event (the missile slot's spawn
    /// event, SPEC-0005 table B), and 0x1 to 0x10 on that frame pick emit points 0 to 4.
    pub spawn_bits: u32,
    /// Own record radius plus the hero's.
    pub radii: f32,
    pub clip: Clip,
    /// The enemy's animation table holds an id.
    pub has: &'a dyn Fn(u32) -> bool,
    /// The attack manager holds this enemy back (Behavior 45).
    pub waits: bool,
    /// Behavior 3's gate: another Display-in-Default 0 enemy of a different alarm group is in
    /// state 19 or 2 (the host's test; only read when this row's word is 0).
    pub alarm_block: bool,
    /// The broadcast count of this enemy's alarm group (0 when none).
    pub alarm_serial: u32,
    /// Behavior 35's clear-area test: the hero at least 5.0 away and no other live pool member
    /// closer than 5.0.
    pub clear: bool,
    /// Whether a point locates on the enemy's navmesh (None: every point does).
    pub locate: Option<&'a dyn Fn(Vec3) -> bool>,
    /// The enemy's current navmesh (the wander's random triangle).
    pub mesh: Option<&'a crate::nav::NavMesh>,
    /// The world items of the enemy's world: (pool index, item id, position), for the map
    /// search of types 0 and 1 (Behaviors 9 and 39).
    /// and whether it can be picked up yet (R-0386: in state 1, or past its age while not in state 2).
    pub items: &'a [(usize, u16, Vec3, bool)],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clip {
    pub action: u32,
    pub progress: f32,
    pub finished: bool,
}

impl Clip {
    /// "Plays to its end": the clip progress gate at 0.99 (SPEC-0005 Clip progress), which a
    /// looping clip can also pass; a finished one-shot reads 1.0.
    pub fn ended(&self) -> bool {
        self.finished || self.progress >= 0.99
    }
}

/// How the enemy moves this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Go {
    /// A forward gait: navigate toward the point (the move direction steers the facing).
    Toward(Vec3),
    /// A back gait: the same walking step toward the point, the facing opposite to its direction (SPEC-0038
    /// Behavior 51 item 6). `hero`: a step away from the hero, which never turns its back to him.
    Back { to: Vec3, hero: bool },
    /// A side gait toward the point, the facing across its direction: `right` for modes 5 and 9, else 6 and 10
    /// (Behavior 51 item 7, circling).
    Side { to: Vec3, right: bool },
}

/// A missile slot's spawn event fired: spawner for slot k from emit point n, with the shot
/// counter before this shot (Behavior 13, state 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotRequest {
    pub slot: usize,
    pub emit: usize,
    pub counter: u32,
}

/// What a hit on an enemy was, beside its damage (Behavior 37 step 7).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
    /// Roberta's shots of homing mode 1 (the rapid shot and Water's full release): no reaction, the clip starts again.
    pub quiet: bool,
    /// The defence took a positive damage to nothing.
    pub absorbed: bool,
    /// Tor's power step, and some Mote effects.
    pub power: bool,
}

/// What the grab machine asks of the hero (SPEC-0029 Behavior 23).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grab {
    /// A strike-state tick of a hold (the rumble countdown).
    Hold,
    /// The seize failed its stun or path test: the hero is put in base state 1.
    Refuse,
    /// Into the held state 53, where he stands.
    Seize,
    /// Thrown with this velocity (state 48).
    Throw(Vec3),
}

/// A strike on the hero by slot k (Behavior 13, strike test or loop damage).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub slot: usize,
    pub damage: f32,
    pub knockback: f32,
    pub unblockable: bool,
    /// Slot flag 0x20: the hero shows the block reaction. On a normal strike it also makes the
    /// strike blocked (the shield applies); the loop strike passes it with `blocked` clear, so
    /// the hero blocks but takes the full damage (SPEC-0038 state 14; SPEC-0065 drain hit rule).
    pub force_blocked: bool,
    /// The strike was blocked (the hero guards facing the enemy, or flag 0x20).
    pub blocked: bool,
    /// The loop strike of state 14, which never sends the enemy to the victory pose.
    pub looped: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Act {
    pub anim: Option<u32>,
    /// Restart the requested clip even when it plays (the take-hit force-start).
    pub force: bool,
    /// The per-tick speed scale P stored by the sequencer (the clip rate this tick).
    pub rate: Option<f32>,
    pub go: Option<Go>,
    /// Turn toward a point with a weight.
    pub face: Option<(Vec3, f32)>,
    /// A turn made before the walking step's (a confused enemy's random one).
    pub face_first: Option<(Vec3, f32)>,
    /// Turn toward each live hero shot's position in slot order with this weight, after `face`
    /// (the missile block, outer 8).
    pub face_shots: Option<f32>,
    pub strike: Option<Strike>,
    /// The grab machine's request to the host (SPEC-0029 Behavior 23).
    pub grab: Option<Grab>,
    pub shot: Option<ShotRequest>,
    /// Discard this tick's root step (chase stop).
    pub stop: bool,
    /// Sink the corpse by this much along world up.
    pub sink: f32,
    /// This tick's poison and fire hits (Behavior 27.2 steps 3 and 8), each a take-hit.
    pub status_hits: [Option<i32>; 2],
    /// A flyer's row-speed step F in the character's own basis (x side B1, z forward B3), per
    /// tick (SPEC-0040 Behavior 14D item 7).
    pub fly: Option<Vec3>,
    /// Health back to its maximum (the reanimation's rise, Behavior 35).
    pub heal: bool,
    /// Set the position to this point (state 14's hide at home).
    pub snap: Option<Vec3>,
    /// Remove this world item (pool index): the map search's arrival (Behavior 39).
    pub consume: Option<usize>,
    /// A spell fires this tick: its target and attack sub-type (Behavior 43).
    pub cast: Option<(u64, u8)>,
    /// A socialize peer passed the test: it goes to state 3 with this enemy (Behavior 10).
    pub chat: Option<u64>,
    /// The group alarm woke this waiting enemy with cue word 0: the shared stinger 4 (SPEC-0038
    /// Behavior 40; no camera is started).
    pub sting: bool,
}

/// SPEC-0040 Behavior 21, the flyer goal height. `ambush` is the ambush word (+0xBC0); while it
/// is 0 the home height is used. Can Fly 1: hero y + min(H, 0.2 x the horizontal distance), at
/// least the ground + 2.0, then the home height while ambush is 0. Can Fly 2: hero y (or the home
/// height), at most ground + H. `ground` is the ground under the goal (None: no clamp).
pub fn fly_goal(can_fly: i32, max_fly: f32, hero: Vec3, at: Vec3, home: Vec3, ambush: i32, ground: Option<f32>) -> f32 {
    match can_fly {
        1 => {
            let mut y = hero[1] + max_fly.min(0.2 * hdist(at, hero));
            if let Some(g) = ground {
                y = y.max(g + 2.0);
            }
            if ambush == 0 {
                y = home[1];
            }
            y
        }
        2 => {
            let y = if ambush == 0 { home[1] } else { hero[1] };
            match ground {
                Some(g) if y - g > max_fly => g + max_fly,
                _ => y,
            }
        }
        _ => at[1],
    }
}

/// The flying form of an animation id (SPEC-0038 Behaviors 8, 44 and 48; SPEC-0040 Behavior 6
/// mode entries and the idle pick): locomotion (2 wander 98, 4 patrol 99, 11 state 9 100, 20 state
/// 1 154, rush 21/23 as 101/102, keep distance 24/26 as 107/108, strafe 28/32/29/30 as 103 to 106
/// for movement classes 7 to 10), the holds (22 155, 25 156, 31 132), the defences (55 140, 56
/// 150, 126 151, 53 138, 54 139), the reactions (60 158, 61 159, 62 160, 64 161), victory 73 163,
/// the base idle 0 as 97 and the fidgets 115 to 119 as 142. The flying strafe order (29 as 105,
/// 30 as 106) follows the class numbers of the gait swap (Medium-Low).
pub fn fly_anim(id: u32) -> u32 {
    match id {
        0 => 97,
        2 => 98,
        4 => 99,
        11 => 100,
        20 => 154,
        21 => 101,
        23 => 102,
        24 => 107,
        26 => 108,
        28 => 103,
        32 => 104,
        29 => 105,
        30 => 106,
        22 => 155,
        25 => 156,
        31 => 132,
        55 => 140,
        56 => 150,
        126 => 151,
        53 => 138,
        54 => 139,
        60 => 158,
        61 => 159,
        62 => 160,
        64 => 161,
        73 => 163,
        115..=119 => 142,
        n => n,
    }
}

/// The movement-class axis of a flying locomotion id in the character's basis: forward (+B3)
/// for 98 to 101, 103, 107 and 154; backward (-B3) for 102, 104 and 108; +B1 for 105 and -B1 for
/// 106 (SPEC-0040 Behavior 14D item 7).
fn fly_axis(id: u32) -> Option<Vec3> {
    match id {
        98..=101 | 103 | 107 | 154 => Some([0.0, 0.0, 1.0]),
        102 | 104 | 108 => Some([0.0, 0.0, -1.0]),
        105 => Some([1.0, 0.0, 0.0]),
        106 => Some([-1.0, 0.0, 0.0]),
        _ => None,
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

fn unit(a: Vec3) -> Vec3 {
    let l = len(a);
    if l > 0.0 { a.map(|c| c / l) } else { a }
}

/// SPEC-0040 Behavior 8c, the carry placement: from the attach frame's direction `d`, up `u` and
/// point `p`, the carried character's three basis rows and its position.
pub fn carry_place(d: Vec3, u: Vec3, p: Vec3) -> ([Vec3; 3], Vec3) {
    let cross = |a: Vec3, b: Vec3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let d = unit(d);
    let (b1, b2) = if dot(d, u) > 0.9999 {
        let b1 = unit(cross([0.0, 1.0, 0.0], d));
        (b1, unit(cross(d, b1)))
    } else {
        let b2 = unit(cross(d, u));
        (unit(cross(b2, d)), b2)
    };
    ([b1, b2, d], [p[0] - 1.25 * b2[0], p[1] - 1.25 * b2[1], p[2] - 1.25 * b2[2]])
}

/// The horizontal unit vector from `a` to `b` (zero when one is directly above the other).
fn hdir(a: Vec3, b: Vec3) -> Vec3 {
    let (x, z) = (b[0] - a[0], b[2] - a[2]);
    let l = x.hypot(z);
    if l > 1e-6 { [x / l, 0.0, z / l] } else { [0.0; 3] }
}

fn hdist(a: Vec3, b: Vec3) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// The status block of a region character (SPEC-0029 Behavior 27): the 14 timers in ticks (0x808 to 0x83C) and the poison
/// and fire (amount, period) words (0xCB4 to 0xCC0; -1 the defaults).
#[derive(Clone, Debug, PartialEq)]
pub struct Statuses {
    timers: [i32; 14],
    poison: (i32, i32),
    fire: (i32, i32),
}

impl Default for Statuses {
    fn default() -> Self {
        Self { timers: [0; 14], poison: (-1, -1), fire: (-1, -1) }
    }
}

impl Statuses {
    /// Behavior 27.1 for a character of target type `element`: the status' timer, -1 for its default length. Returns
    /// whether a timer was set.
    pub fn apply(&mut self, element: i32, code: i32, seconds: i32, amount: i32, period: i32) -> bool {
        let t = element;
        let default = match code {
            0 if t != 4 => 5,
            1 if t != 6 => 60,
            2 if t != 2 => 120,
            3 if t != 5 => 60,
            6 if t != 3 => 30,
            7 if t != 1 => 5,
            4 | 5 => 60,
            11 => 30,
            _ => return false,
        };
        let seconds = if seconds == -1 { default } else { seconds };
        if seconds < 0 {
            return false;
        }
        match code {
            2 => self.poison = (amount, period),
            7 => self.fire = (amount, period),
            _ => {}
        }
        self.timers[code as usize] = seconds * 60;
        true
    }

    /// Whether status `code` is active (its timer is 1 or more).
    pub fn active(&self, code: usize) -> bool {
        self.timers.get(code).is_some_and(|&t| t >= 1)
    }

    /// Behavior 27.2 steps 1, 3 and 8: the timers count down; the poison and the fire hit of this tick.
    pub fn tick(&mut self) -> [Option<i32>; 2] {
        for t in self.timers.iter_mut() {
            *t -= i32::from(*t >= 1);
        }
        let dot = |timer: i32, (amount, period): (i32, i32), (a0, p0): (i32, i32)| {
            let p = if period < 0 { p0 } else { period };
            let a = if amount < 0 { a0 } else { amount };
            (timer >= 1 && p > 0 && timer % (p * 60) == 0).then_some(a)
        };
        [dot(self.timers[2], self.poison, (2, 4)), dot(self.timers[7], self.fire, (2, 2))]
    }
}

impl Enemy {
    /// Outer 9's search goal (SPEC-0038 Behavior 44; R-0292): the last-seen point moved by the
    /// row's desired minimum (approach 3) or strafe minimum (approach 4) along the horizontal unit
    /// vector from the hero's current position to the enemy's, that is back toward the enemy
    /// (before R-0292 this build moved it the other way); any other approach uses the point.
    pub fn search_goal(&self, position: Vec3, hero: Vec3) -> Vec3 {
        let back = hdir(hero, position);
        match self.p.approach {
            3 => along(self.last_seen, back, self.p.desired.0),
            4 => along(self.last_seen, back, self.p.strafe.0),
            _ => self.last_seen,
        }
    }
}

fn along(p: Vec3, d: Vec3, s: f32) -> Vec3 {
    [p[0] + d[0] * s, p[1] + d[1] * s, p[2] + d[2] * s]
}

/// Behavior 18: the band factors F1 and F2 by hero action state, from the two boot tables of
/// seven words each.
pub fn band_factors(state: u8, f1: &[f32], f2: &[f32]) -> (f32, f32) {
    let i = match state {
        2 | 5 => 0,
        3 | 9 => 1,
        4 | 6 | 10 => 2,
        21 | 41 => 3,
        23 => 4,
        22 => 5,
        1 => 6,
        _ => return (1.0, 0.5),
    };
    (f1.get(i).copied().unwrap_or(1.0), f2.get(i).copied().unwrap_or(0.5))
}

/// Slot animation ids: A = 33 + 5k (wind-up) to E = 37 + 5k (recovery).
fn slot_anim(k: usize, n: u32) -> u32 {
    33 + 5 * k as u32 + n
}

/// The spawn record's words read by class 17 (SPEC-0038 Layout section 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spawn {
    /// The default-state word (u16 at 0x84).
    pub default_state: u16,
    /// Home point (the placement position), the emerge distance (f32 at 0xC0) and the selector
    /// word (0xC8: 0 to 4 pick the emerge and hide animations).
    pub home: Vec3,
    pub emerge_distance: f32,
    pub selector: u32,
    /// The alarm group (spawn record byte 0xB7; None for 0xFF).
    pub alarm: Option<u8>,
    /// The placed facing (the sentry's look direction) and the default state's words at +0xB8
    /// to +0xD4 (SPEC-0006 kind 3; SPEC-0038 states 5 to 7).
    pub facing: Vec3,
    pub words: [u32; 8],
}

impl Spawn {
    fn int(&self, at: usize) -> i32 {
        self.words[(at - 0xB8) / 4] as i32
    }
    fn float(&self, at: usize) -> f32 {
        f32::from_bits(self.words[(at - 0xB8) / 4])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    pub p: Params,
    pub spawn: Spawn,
    /// The spawn record's default-state word (u16 at 0x84).
    pub default_state: u16,
    /// State 8's sub-state (0xBC0).
    pub emerge: u32,
    pub state: u32,
    pub previous: u32,
    /// Base actor state 16 (dead), the disappear countdown and the corpse's release.
    pub dead: bool,
    pub disappear: i32,
    pub gone: bool,
    awareness: i32,
    alert: bool,
    cooldown: [i32; 4],
    pub recovery: i32,
    pub selected: Option<usize>,
    desired: f32,
    retreat: f32,
    charge: [f32; 4],
    search: i32,
    last_seen: Vec3,
    /// The gait index of the last attack-mode walk step (state 17's movement keeps it).
    last_walk: usize,
    /// The way of a flyer's last gait (its class axis).
    fly_way: Vec3,
    /// The point of the last forward walking step: the goal a confused enemy keeps walking to.
    walk_goal: Option<Vec3>,
    approach_dir: Vec3,
    approach_timer: i32,
    pub outer: u32,
    pub inner: u32,
    pub seq: u32,
    /// Set on entering agro: the host posts an alarm broadcast for the enemy's group.
    pub alarmed: bool,
    /// The alarm-group check countdown (+0xC88) and the last group broadcast seen.
    alarm_timer: i32,
    /// The grab machine's state word (SPEC-0029 Behavior 23): 1 choose, 2 strike, 3 recover, 4
    /// done; entering the sequencer sets 1.
    grab: u8,
    alarm_seen: u32,
    /// The reanimation countdown (+0xD14; -1 idle; Behavior 34 and 35).
    pub reanim: i32,
    /// Set on entering agro (the setter for state 19, the take-hit's send): the host grants an
    /// attack-manager entry and clears it (Behavior 45).
    pub joined: bool,
    /// Wait in line (outer 12): the countdown (0xBF8, not reset on entry) and the stand-off point.
    line_wait: i32,
    line_point: Vec3,
    /// The arrived flag (0x9B8): set within 0.25 of the line point, cleared by a new point.
    line_arrived: bool,
    /// State 9's repeat timer (+0xB10) of the keep-close follower.
    follow_timer: i32,
    /// State 14's phase word (+0xC04; Behavior 38).
    pub hide_phase: u8,
    hold: i32,
    lock: i32,
    route: bool,
    leash: u32,
    gaits: [u32; 7],
    react: u32,
    react_phase: u32,
    stun: i32,
    stun_type: i32,
    counter: u32,
    anger_count: u32,
    pub hit_recovery: u32,
    start: Vec3,
    ticks: u32,
    loop_count: i32,
    /// The strike-window word (0xBFC, SPEC-0038 Behavior 13 state 3): set while the strike
    /// test sees an open window, cleared in state 3 by a closed window (or one with bit 0x20).
    window: bool,
    /// The map-search cooldown (types 0 and 1 never re-arm it) and state 17's target, a world
    /// item's pool index (Behaviors 9 and 39).
    map_cooldown: i32,
    map_target: Option<usize>,
    /// The hero is on this enemy's hit list (cleared at each attack start).
    hit: bool,
    /// The shot counter and the spawn-pending flag of a missile slot.
    shots: u32,
    pending: bool,
    idle_timer: i32,
    idle_variant: Option<u32>,
    /// The idle states (SPEC-0038 states 5 and 7): the wander goal, the pause timer, the fidget
    /// counter; the sentry's stand timer and its look-in-progress word.
    goal: Option<Vec3>,
    pause: i32,
    fidget: i32,
    stand: i32,
    /// State 6's route (SPEC-0038 state 6; the path named by +0xB8), None when the path index
    /// names no path.
    pub patrol: Option<crate::npc::Patrol>,
    looking: bool,
    /// State 2's alert animation was requested (a notice pass or the group alarm).
    alerting: bool,
    through: Option<u32>,
    force: bool,
    /// The 14 status timers with the poison and fire words.
    statuses: Statuses,
    /// The defence hold (0xAB8) and the melee-defence swing latch (0xB88).
    defence_hold: i32,
    swing_latch: bool,
    /// Base actor state 20 (blocking): set by the melee block, read by the hero's swing.
    pub blocking: bool,
    /// The pending block-hit flag: the melee block plays 126 once.
    pub block_hit: bool,
    /// The retarget (grounded) countdown (0xBF4): -1 idle; a grounding sets it positive.
    pub retarget: i32,
    /// The ambush word (+0xBC0; SPEC-0040 Behavior 21): -1 at creation, 0 only while the enemy
    /// waits in state 8, 1 and 2 during the emerge and 2 afterwards; 0 keeps a flyer at its home
    /// height.
    pub ambush: i32,
    /// The flyer's goal height as last set (SPEC-0040 Behavior 21: computed when a walk target
    /// is set; sub-states that set none keep it). None until the first.
    pub goal_y: Option<f32>,
    /// A navmesh re-pick is pending (passed out through the next act).
    repick: bool,
    /// State 18's target and the sub-type fired flag (Behaviors 42 and 43).
    cast_target: Option<u64>,
    cast_fired: bool,
    /// Behavior 10: the quiet countdown (0 at creation), the talk countdown (-1 at creation), the
    /// partner, the chat clip chosen on stopping, and this build's limit on walking to a partner.
    pub quiet: i32,
    talk: i32,
    chat_with: Option<u64>,
    chat_clip: Option<u32>,
    /// The active hero wore the Tattered Cloak on the last tick: invisible kinds are shown to him
    /// (SPEC-0036 Invisible-kind rule; SPEC-0038 Edge cases).
    pub hero_cloak: bool,
    /// DisableInvisibility (SPEC-0030 row 121; +0xE60): an invisible kind (Display in Default
    /// 0) loses its hit and lock veto, and SetAI_Agro enters state 2, not 21.
    pub visible: bool,
    /// The collidable word for the last tick (motion record +0x284; SPEC-0038 Behavior 51 item
    /// 13, SPEC-0040 Behavior 11): set at the start of every tick, cleared for that tick while
    /// it stands hidden at home in state 8, while it lies as a reanimating corpse (until the
    /// rise 85 plays), and on the run ticks (sequencer state 7) of a kind-0 or kind-1 charge.
    /// Dead enemies are never collidable. A clear word takes the body out of the character
    /// push both ways: the hero walks through it and does not move it.
    pub body: bool,
    /// The attack sequencer was called on the last tick (agro outer sub-state 2). A ghost row
    /// (SPEC-0029 Behavior 33 step 1) is collidable only then: the ghost update clears the word
    /// and only the sequencer sets it again.
    pub sequencer_ran: bool,
}

impl Enemy {
    /// Creation: the distance draws (Behavior 4), the idle timer, and the think loop's start
    /// (Behavior 1, step 1: the setter with 0; state 8 when the default-state word is 8).
    pub fn new(p: Params, spawn: Spawn, rng: &mut Rng) -> Self {
        let default_state = spawn.default_state;
        let mut e = Self {
            hero_cloak: false,
            visible: false,
            body: true,
            sequencer_ran: false,
            p,
            spawn,
            default_state,
            emerge: 0,
            state: 0,
            previous: 0,
            dead: false,
            disappear: 0,
            gone: false,
            awareness: -1,
            alert: false,
            cooldown: [0; 4],
            recovery: 0,
            selected: None,
            desired: 0.0,
            retreat: 0.0,
            charge: [0.0; 4],
            search: -1,
            last_seen: [0.0; 3],
            last_walk: 0,
            fly_way: [0.0, 0.0, 1.0],
            walk_goal: None,
            approach_dir: [0.0; 3],
            approach_timer: 0,
            outer: 0,
            inner: 0,
            seq: 0,
            alarmed: false,
            alarm_timer: 0,
            grab: 0,
            alarm_seen: 0,
            reanim: -1,
            joined: false,
            line_wait: 0,
            line_point: [0.0; 3],
            line_arrived: false,
            follow_timer: 0,
            hide_phase: 0,
            hold: 0,
            lock: 0,
            route: true,
            leash: 0,
            gaits: [0; 7],
            react: 0,
            react_phase: 0,
            stun: 0,
            stun_type: 0,
            counter: 0,
            anger_count: 0,
            hit_recovery: 0,
            start: [0.0; 3],
            statuses: Statuses::default(),
            defence_hold: 0,
            swing_latch: false,
            blocking: false,
            block_hit: false,
            ticks: 0,
            loop_count: 0,
            window: false,
            map_cooldown: 0,
            map_target: None,
            hit: false,
            shots: 0,
            pending: false,
            idle_timer: 0,
            idle_variant: None,
            goal: None,
            pause: 0,
            fidget: 0,
            stand: 0,
            patrol: None,
            looking: true,
            alerting: false,
            through: None,
            force: false,
            retarget: -1,
            ambush: -1,
            goal_y: None,
            repick: false,
            cast_target: None,
            cast_fired: false,
            quiet: 0,
            talk: -1,
            chat_with: None,
            chat_clip: None,
        };
        e.draw_distances(rng);
        e.idle_timer = rng.range(120, 600);
        e.state = if default_state == 8 { 8 } else { e.default_case() };
        // Waiting in state 8 sets the ambush word to 0 (SPEC-0040 Behavior 21).
        if e.state == 8 {
            e.ambush = 0;
        }
        e
    }

    /// Behavior 4: the desired distance from the approach band (f = int[20, 80] / 100), the
    /// retreat distance, and one charge distance per slot with a charge type, from the selected
    /// slot's range (slot 0 when none is selected).
    fn draw_distances(&mut self, rng: &mut Rng) {
        let p = &self.p;
        let (lo, hi) = match p.approach {
            1 => p.rush,
            3 => p.desired,
            4 => p.strafe,
            _ => (5.0, 15.0),
        };
        // The draw order (SPEC-0038 Behavior 4): the retreat float, only for approach 3 (no
        // other approach reads it), then the f numerator, then the charge floats.
        if p.approach == 3 {
            self.retreat = rng.frange(p.retreat.0, p.retreat.1);
        }
        let f = rng.range(20, 80) as f32 / 100.0;
        self.desired = lo + (hi - lo) * f;
        // Only a slot whose charge type is not -1 gets a draw, from the selected slot's range
        // (SPEC-0038 Behavior 4 and Edge cases; charge kind 0, the Slorg's, draws too). Before
        // the first choice no slot is selected and the original reads two words below slot 0's
        // range; the rewrite default is a range of 0.0, so a counter charge then has length 0.
        let range = self.selected.map_or((0.0, 0.0), |k| (p.slots[k].charge_min, p.slots[k].charge_max));
        for k in 0..4 {
            if p.slots[k].charge != -1 {
                self.charge[k] = rng.frange(range.0, range.1);
            }
        }
    }

    fn default_case(&self) -> u32 {
        if self.p.display_default || self.default_state == 0 { 0 } else { 23 }
    }

    /// The setter (Behavior 5): saves the previous state, runs the entry work and stores the
    /// state. Value 0 is the default case.
    fn set(&mut self, s: u32, v: &View, rng: &mut Rng, a: &mut Act) {
        let mut s = if s == 0 { self.default_case() } else { s };
        match s {
            1 => {
                self.approach_dir = unit([v.hero[0] - v.position[0], 0.0, v.hero[2] - v.position[2]]);
                self.approach_timer = rng.frange(self.p.approach_timer_min, self.p.approach_timer_max) as i32;
            }
            2 | 21 => {
                // (One a script has made visible is not hidden again.)
                if s == 2 && !self.p.display_default && !self.visible {
                    s = 21;
                }
                // State 21 runs on its stored values (creation: countdown -1, the origin).
                if s == 2 {
                    self.search = rng.frange(self.p.search_min, self.p.search_max) as i32;
                    self.last_seen = v.hero;
                }
            }
            10 => {
                // A flyer's victory pose is 163 (SPEC-0065 Crokabek: the table has no 73).
                let pose = self.shown(73);
                if (v.has)(pose) {
                    a.anim = Some(pose);
                } else {
                    s = 0;
                }
            }
            19 => {
                self.outer = 0;
                self.recovery = 0;
                self.cooldown = [0; 4];
                self.defence_hold = 0;
                // The melee-swing latch is cleared too (SPEC-0038 state 19 entry work).
                self.swing_latch = false;
                self.joined = true;
                self.alarmed = self.spawn.alarm.is_some();
            }
            _ => {}
        }
        // SPEC-0040 Mode entry setup: the state's gait words. They stay until the next load, so an
        // enemy hit straight out of its patrol walks its attack approach with them.
        let fly = self.p.can_fly != 0;
        match s {
            1 => self.gaits[0] = if fly { 154 } else { 20 },
            5 | 7 | 8 => (self.gaits[0], self.gaits[2]) = (if fly { 98 } else { 2 }, 21),
            6 => (self.gaits[0], self.gaits[2]) = (if fly { 99 } else { 4 }, 21),
            9 => (self.gaits[0], self.gaits[2]) = (if fly { 100 } else { 11 }, 21),
            _ => {}
        }
        if s == 8 {
            self.emerge = 0;
            self.ambush = 0;
        }
        // The coin run plays the gait the last walk left; after the idle states 5, 7 and 8 that
        // is gait 0, the walk id 2 (SPEC-0064 Thief open question 5).
        if matches!(s, 5 | 7 | 8) {
            self.last_walk = 0;
        }
        // Behavior 10: the setter writes neither the quiet nor the talk countdown; both are drawn when a chat ends or
        // its pair breaks, and both go down in the partner search.
        if s != 3 {
            self.chat_with = None;
        }
        self.alerting = false;
        if s != self.state {
            self.previous = self.state;
        }
        self.state = s;
        self.through = None;
    }

    /// Behavior 40: state 8's pre-step (the emerge).
    fn emerge_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let sel = self.spawn.selector;
        match self.emerge {
            0 => {
                if hdist(v.hero, v.position) < self.spawn.emerge_distance * v.bands.0 {
                    self.emerge = 1;
                    self.ambush = 1;
                }
            }
            1 => {
                let id = if self.p.can_fly != 0 {
                    165
                } else {
                    match sel {
                        1..=4 => 132 + sel,
                        _ => 10,
                    }
                };
                if !(v.has)(id) {
                    self.set(19, v, rng, a);
                    return;
                }
                self.through(id, v, a);
                self.emerge = 2;
                self.ambush = 2;
            }
            _ => match self.through {
                Some(id) => {
                    if self.through(id, v, a) {
                        self.set(19, v, rng, a);
                    }
                }
                None => self.set(19, v, rng, a),
            },
        }
    }

    /// Behavior 38, state 14 (retreat home and hide), by its phase word: 0 plays 81 through; 1
    /// walks hidden with 125, toward the hero while he is on its navmesh (so it surfaces near
    /// him) and home otherwise, hides (state 8, snapped home) with no route to the hero within
    /// 3.0 of home, and plays 82 (phase 2) when the hero is closer than 5.0 (its own position on
    /// its mesh, taken as always true here) or else when animation 0 is current; 2 waits for 82
    /// and then goes to agro with the hero within 20.0, else the default. Distances drop the
    /// height difference (G-024, answered 2026-11-28; it was 3D and always walked home).
    fn retreat_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let home = self.spawn.home;
        let d = hdist(v.hero, v.position);
        match self.hide_phase {
            0 => {
                if self.through(81, v, a) {
                    self.hide_phase = 1;
                }
            }
            1 => {
                if !v.route && hdist(v.position, home) <= 3.0 {
                    a.snap = Some(home);
                    self.set(8, v, rng, a);
                } else if d < 5.0 || v.clip.action == 0 {
                    self.hide_phase = 2;
                    self.through = None;
                    self.through(82, v, a);
                } else {
                    a.anim = Some(125);
                    a.go = Some(Go::Toward(if v.hero_on_mesh { v.hero } else { home }));
                }
            }
            _ => {
                if self.through(82, v, a) {
                    let next = if d <= 20.0 { 19 } else { 0 };
                    self.set(next, v, rng, a);
                }
            }
        }
    }

    /// Behavior 40: state 8's handler in sub 0 (hide at home, or walk home with gait 0).
    fn hide_handler(&mut self, v: &View, a: &mut Act) {
        if self.emerge != 0 {
            return;
        }
        if hdist(v.position, self.spawn.home) <= 0.35 || self.p.distance_hide {
            // Standing hidden at home: the collidable word is cleared for the tick, whatever
            // the cue word (SPEC-0038 State 8 handler), so the hero walks through it.
            self.body = false;
            let sel = self.spawn.selector;
            a.anim = Some(match sel {
                1..=4 => 127 + sel,
                _ => 9,
            });
        } else {
            a.anim = Some(2);
            a.go = Some(Go::Toward(self.spawn.home));
        }
    }

    /// Behavior 3, the alarm-group check: with a group and a broadcast for it not yet seen,
    /// states 0, 3, 5, 6, 7 and 14 go to the alerted search (2) with animation 18; a hidden
    /// enemy (state 8) plays its emerge (emerge sub-state 2), or goes to agro when it has none.
    /// With cue word (spawn word 0xC4) 0 the wake asks for stinger 4.
    fn alarm_check(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        if self.spawn.alarm.is_none() || v.alarm_serial <= self.alarm_seen {
            return;
        }
        self.alarm_seen = v.alarm_serial;
        match self.state {
            0 | 3 | 5..=7 | 14 => {
                self.set(2, v, rng, a);
                a.anim = Some(if self.airborne() { 149 } else { 18 });
                // The group alarm needs no second pass: the alert animation runs to its gate.
                // A Display-0 row lands in state 21 instead and must pass its own notice check.
                if self.state == 2 {
                    self.alerting = true;
                }
            }
            8 => {
                a.sting = self.spawn.int(0xC4) == 0;
                // The alarm always requests 10, ignoring the emerge selector and the flyer code.
                let id = 10;
                if (v.has)(id) {
                    self.through(id, v, a);
                    self.emerge = 2;
                    self.ambush = 2;
                } else {
                    self.set(19, v, rng, a);
                }
            }
            _ => {}
        }
    }

    /// Behavior 3: the notice check (the alarm-group gate; a Tattered Cloak wearer is not noticed
    /// with the sight line blocked, and halves the chance within the band).
    fn notice(&self, v: &View, rng: &mut Rng) -> bool {
        let p = &self.p;
        if !p.display_default && v.alarm_block {
            return false;
        }
        if !p.hostile || self.awareness != 0 {
            return false;
        }
        if rng.range(1, 100) > p.awareness {
            return false;
        }
        let (f1, f2) = v.bands;
        let (mut near, mut far) = (p.range_near * f1, p.range_far * f1);
        // Behavior 3: halved while the talk countdown is positive (the sight rule below discards it).
        if self.talk > 0 {
            near *= 0.5;
            far *= 0.5;
        }
        if !v.sight && !p.always_sight {
            if v.cloak {
                return false;
            }
            (near, far) = (p.range_near * f2, p.range_far * f2);
        }
        // The notice distance is horizontal (Behavior 3 step 5).
        let d = hdist(v.hero, v.position);
        if d < near {
            return true;
        }
        if d > far {
            return false;
        }
        let span = p.range_far - p.range_near;
        let mut chance = if span != 0.0 { p.chance_near + (p.chance_far - p.chance_near) * (d - p.range_near) / span } else { p.chance_near };
        if dot(v.facing, unit(sub(v.hero, v.position))) < p.view_angle {
            chance *= 0.5;
        }
        if v.cloak {
            chance *= 0.5;
        }
        (rng.range(1, 100) as f32) < chance
    }

    /// Behavior 8: the idle picker (base 0, or 97 while moving; variants 115 to 119, or 142
    /// while moving, after a hold of int[120, 600] ticks).
    fn idle(&mut self, moving: bool, v: &View, rng: &mut Rng) -> u32 {
        // Step 1: in agro the pick is 1 (the flying form 141 is applied by `fly_step`), with no
        // fidget and the timer left alone (SPEC-0038 Behavior 8; SPEC-0064 and SPEC-0065,
        // corrections answered 2026-11-28: the agro idle id 1 plays, not 0).
        if self.state == 19 {
            return 1;
        }
        let base = if moving { 97 } else { 0 };
        if let Some(id) = self.idle_variant {
            if v.clip.action == self.shown(id) && !v.clip.ended() {
                return id;
            }
            self.idle_variant = None;
            self.idle_timer = rng.range(120, 600);
            return base;
        }
        if self.idle_timer > 0 {
            self.idle_timer -= 1;
            return base;
        }
        let id = if moving { 142 } else { 115 + rng.index(5) };
        if (v.has)(self.shown(id)) {
            self.idle_variant = Some(id);
            id
        } else {
            self.idle_timer = rng.range(120, 600);
            base
        }
    }

    /// The id that plays for a requested id: its flying form while airborne (`fly_step`; 141
    /// for the agro idle), else the id itself. A Can Fly 2 row (the Restless Spirit and the Death
    /// Knight among them) keeps the ground ids of the rush and strafe holds (22 and 31), of the
    /// idle outside agro and of its fidgets (SPEC-0038 Behavior 44 and Behavior 8).
    fn shown(&self, id: u32) -> u32 {
        if !self.airborne() {
            id
        } else if self.state == 19 && matches!(id, 0 | 1) {
            141
        } else if self.p.can_fly == 2 && matches!(id, 0 | 22 | 31 | 115..=119) {
            id
        } else {
            fly_anim(id)
        }
    }

    /// The aim weight of the holds: row 0x84, for a flyer 0x88 (SPEC-0038 Behavior 44).
    fn hold_turn(&self) -> f32 {
        if self.airborne() { self.p.fly_turn } else { self.p.turn }
    }

    /// The walking step arrived, or had nowhere to go (SPEC-0029 Behavior 25, SPEC-0056 Navigation
    /// step: within 0.25 of the goal point, or a fresh block in the goal's triangle): it asks for
    /// the idle clip in place of the walking clip `a` holds, agro 1 (flying 141), else the base
    /// idle 0 (97). Without this an enemy that could come no nearer, its hero standing off its
    /// mesh, kept running on the spot against the wall (user report 224). Not built: the idle
    /// pick's fidgets on those ticks.
    pub fn arrive(&self, a: &mut Act) {
        if a.anim.is_some_and(|id| matches!(id, 2 | 4 | 11 | 20 | 21 | 24 | 28 | 69 | 98..=101 | 103 | 107 | 125 | 154)) {
            a.anim = Some(self.shown(u32::from(self.state == 19)));
            a.fly = None;
        }
    }

    /// Play an animation to its end: true once it has finished (at once when the table lacks it).
    /// The table test and the end test read the id that actually plays (a flyer's flying form:
    /// a flying dodge requested as 55 plays 140, and comparing with 55 never ended it, so the
    /// flyer hung in the dodge, unhittable). The clip counts as finished from the tick after the
    /// request, even if it was never seen unfinished: an id that shares the playing clip does not
    /// restart it, so a follow-through asked for on a strike's last frames read as ended at once,
    /// and waiting to see it playing froze the Crokabek in the air (user's report 30).
    fn through(&mut self, id: u32, v: &View, a: &mut Act) -> bool {
        if !(v.has)(self.shown(id)) {
            return true;
        }
        self.asked(id, v, a)
    }

    /// The same for an ordinary request, which is made without a table test: an id the table
    /// lacks plays clip 0 of the main set, and the wait is for that clip's end (SPEC-0038
    /// Behavior 44 Melee defence, SPEC-0040 Behavior 3D). Only the attack phases, the fidgets and
    /// a few others are tested first (`through`). A Death Knight has no dodge clip: skipped, his
    /// dodge ended on the tick it began, and the swing he had dodged hit him (user report 242).
    fn asked(&mut self, id: u32, v: &View, a: &mut Act) -> bool {
        let shown = self.shown(id);
        a.anim = Some(id);
        if self.through != Some(id) {
            self.through = Some(id);
            return false;
        }
        v.clip.action == shown && v.clip.ended()
    }

    /// Gait n of the current set (gaits 5 and 6 are swapped in the lookup).
    fn gait(&self, n: usize) -> u32 {
        self.gaits[match n {
            5 => 6,
            6 => 5,
            n => n,
        }]
    }

    fn walk(&mut self, n: usize, to: Vec3, a: &mut Act) {
        if self.state == 19 {
            self.last_walk = n;
        }
        a.anim = Some(self.gait(n));
        a.go = Some(match n {
            3 => Go::Back { to, hero: true },
            5 | 6 => Go::Side { to, right: n == 5 },
            _ => Go::Toward(to),
        });
        if !matches!(n, 3 | 5 | 6) {
            self.walk_goal = Some(to);
        }
    }

    fn hold_anim(&self, id: u32, w: f32, v: &View, a: &mut Act) {
        a.anim = Some(id);
        a.face = Some((v.hero, w));
    }

    /// The outer sub-state entry routine (Behavior 44).
    fn enter(&mut self, event: u32, param: u32) {
        match event {
            1 => {
                self.inner = 1;
                self.gaits = [21, 21, 21, 23, 55, 0, 0];
            }
            3 => {
                self.inner = 4;
                self.gaits = [24, 24, 24, 26, 55, 0, 0];
            }
            4 => {
                self.inner = 10;
                self.hold = 0;
                self.gaits = [28, 28, 28, 32, 55, 30, 29];
            }
            2 => {
                self.seq = param;
                self.hit = false;
                self.window = false;
                self.shots = 0;
                self.pending = false;
            }
            10 => {
                self.react = param;
                self.react_phase = 0;
            }
            _ => {}
        }
        self.outer = event;
        self.through = None;
    }

    pub fn take_hit(&mut self, damage: i32, attacker: Vec3, rng: &mut Rng) -> (i32, Vec3) {
        self.struck(damage, attacker, Blow::default(), rng)
    }

    /// The take-hit hook (Behavior 37; a ghost's absorb is the host's, no hit lock, no stun): returns the
    /// damage to subtract and the point to face (the attacker), and sets the force-start.
    pub fn struck(&mut self, damage: i32, attacker: Vec3, blow: Blow, rng: &mut Rng) -> (i32, Vec3) {
        if self.dead {
            return (0, attacker);
        }
        let mut damage = damage;
        if self.state != 19 {
            damage *= 2;
            self.previous = self.state;
            self.state = 19;
            // The class-state setter's full agro entry (Behavior 37 step 6, Behavior 5): outer 0,
            // defence hold 0, recovery 0, the cooldowns 0, and the alarm post.
            self.outer = 0;
            self.defence_hold = 0;
            self.recovery = 0;
            self.cooldown = [0; 4];
            self.swing_latch = false;
            self.joined = true;
            self.alarmed = self.spawn.alarm.is_some();
        }
        // Behavior 37 step 7: no hit reaction while stunned (status 0), nor to a quick shot.
        if !self.status(0) && !blow.quiet && !(self.outer == 10 && self.react == 2 && self.stun_type == 1) {
            let kind = if self.p.can_fly != 0 && self.retarget < 1 {
                match self.p.flying_hit {
                    1 => Some(7),
                    2 if blow.power => Some(7),
                    0 | 2 => Some(6),
                    _ => None,
                }
            } else {
                Some(if blow.absorbed { 5 } else { 0 })
            };
            // Behavior 44 kinds 0 and 7: an airborne Can Fly 1 enemy draws the grounded countdown
            // (the navmesh pick follows through the host on the next tick). A further hit while
            // grounded is kind 0 and does not redraw it (SPEC-0065 Crokabek).
            if matches!(kind, Some(0 | 5 | 7)) && self.p.can_fly == 1 && self.airborne() {
                self.ground(rng);
            }
            if let Some(kind) = kind {
                if let (2, 14, Some(k)) = (self.outer, self.seq, self.selected) {
                    self.end_path(k, rng);
                    self.selected = None;
                }
                self.enter(10, kind);
            }
        }
        self.hit_recovery = 90;
        // Step 13: the force-start only when not stunned.
        self.force = !self.status(0);
        self.alert = true;
        if self.p.anger {
            self.anger_count += 1;
        }
        (damage, attacker)
    }

    /// Behavior 34 (no reanimation, no flyer grounding, no drops): base state 16 and the death
    /// disappear countdown.
    /// SetAI_Behavior on an enemy (SPEC-0030 row 119): the code change sets the mode word to 0.
    /// Taken here as the think loop's start (state 0, no search, no alert), the stand-in for the
    /// unrecovered patrol data (SPEC-0044 1393's guard resets).
    pub fn calm(&mut self) {
        if self.dead {
            return;
        }
        self.previous = self.state;
        self.state = 0;
        self.search = 0;
        self.alert = false;
        self.awareness = -1;
    }

    /// SetAI_Behavior's block copy (SPEC-0030 row 119): the AI block (+0xBC to +0xD7) over the
    /// placement words the wander and patrol read; the new values act at their next use.
    pub fn set_ai_block(&mut self, block: [u32; 7]) {
        self.spawn.words[1..8].copy_from_slice(&block);
        if let Some(p) = self.patrol.as_mut() {
            p.set_block(block);
        }
    }

    /// The attack-state query of a common enemy (SPEC-0040 Behavior 18; SPEC-0029 "attacking"):
    /// agro (class state 19) with the attack sequencer running (outer 2) in states 0 to 3. No
    /// common-enemy routine sets the 0xE58 latch, so this is the whole test for them.
    pub fn attacking(&self) -> bool {
        self.state == 19 && self.outer == 2 && self.seq <= 3
    }

    /// SetAI_Agro (SPEC-0030 row 115): a living enemy goes to state 2, the alerted search (21
    /// when the row's Display in Default word is 0), with the search countdown drawn from the
    /// row's search range and the last-seen point at the hero. Returns the animation it
    /// requests: 18, or 149 for a flyer (the same two class tests as the alarm's request,
    /// SPEC-0038 Behavior 3). In state 2 that request counts as the alert clip, so a visible
    /// enemy enters agro at its gate with no notice roll (SPEC-0030 row 115; SPEC-0014 How the
    /// script makes them aggressive); a Display-0 row in state 21 must still pass its own
    /// notice check. This build asked a flyer for 18, which the search took for a stranger
    /// clip: it replaced it with the look and waited on a notice pass, so the three Death
    /// Knights of the 1081 crypt, kept in state 2 by the script's wait loop, never fought a
    /// hero standing more than 7 away (the user's reports 364 and 365).
    pub fn agro_on(&mut self, hero: Vec3, rng: &mut Rng) -> Option<u32> {
        if self.dead {
            return None;
        }
        self.previous = self.state;
        self.state = if self.p.display_default || self.visible { 2 } else { 21 };
        // The countdown and the last-seen point are written only with state 2 (SPEC-0029
        // Behavior 34, correction answered 2026-11-28).
        if self.state == 2 {
            self.search = rng.frange(self.p.search_min, self.p.search_max) as i32;
            self.last_seen = hero;
        }
        self.alerting = self.state == 2;
        Some(if self.airborne() { 149 } else { 18 })
    }

    /// A summoned enemy's start (SPEC-0029 Behavior 31): the agro state 19, or for the minion
    /// keys (and the arrival flag) animation 82 and state 21, the search with the hero as the
    /// last-seen point. Returns the animation it requests.
    pub fn summoned(&mut self, arrive: bool, hero: Vec3, rng: &mut Rng) -> Option<u32> {
        if self.dead {
            return None;
        }
        self.previous = self.state;
        self.through = None;
        if arrive {
            self.state = 21;
            self.search = rng.frange(self.p.search_min, self.p.search_max) as i32;
            self.last_seen = hero;
            Some(82)
        } else {
            self.state = 19;
            self.outer = 0;
            self.recovery = 0;
            self.cooldown = [0; 4];
            None
        }
    }

    /// Behavior 34 step 2 with the death countdown: a can-fly 1 enemy that dies airborne is
    /// grounded (the countdown from the ground timer, max not reached).
    /// Step 1 for the rows with the reanimation flag (224, 226, 227): a first death (countdown
    /// idle at -1) draws the countdown from the row's range and sets class state 16; a death
    /// while it runs changes nothing. The enemy is then not `dead` (no corpse): it lies, counts
    /// as dead for the dead test while the countdown is above 0, and rises (Behavior 35).
    pub fn die(&mut self, rng: &mut Rng) {
        if self.dead {
            return;
        }
        if self.p.can_fly == 1 && self.retarget <= 0 {
            self.ground(rng);
        }
        if let Some((lo, hi)) = self.p.reanimate {
            if self.reanim == -1 {
                self.reanim = rng.range(lo, hi);
                self.previous = self.state;
                self.state = 16;
                self.outer = 0;
                self.through = None;
                self.statuses.timers = Default::default();
            }
            self.disappear = self.p.disappear;
            return;
        }
        self.dead = true;
        self.disappear = self.p.disappear;
    }

    /// A corpse whose reanimation countdown runs (the raising spell's target).
    pub fn reanimating(&self) -> bool {
        self.state == 16 && self.reanim > 0
    }

    /// The raising spell's contact (Behavior 43 sub-type 0): the countdown word becomes -1, so the
    /// next tick passes to the rise step.
    pub fn raise(&mut self) {
        if self.state == 16 {
            self.reanim = -1;
        }
    }

    /// The dead test (streaming's kill bit, the scripts' AI-dead watches, the live counts): a
    /// corpse, or a reanimating enemy while its countdown is above 0.
    pub fn is_dead(&self) -> bool {
        self.dead || (self.state == 16 && self.reanim > 0)
    }

    /// The grab machine holds the hero (its state 2): any hit on it frees him (SPEC-0038 Behavior 37 step 4).
    pub fn holds(&self) -> bool {
        self.state == 19 && self.outer == 2 && self.grab == 2
    }

    /// The held hero met a wall on the way: the hold ends and the recovery clip plays (SPEC-0029 Behavior 23 state 2).
    pub fn lose_grab(&mut self) {
        self.grab = 3;
        self.through = None;
    }

    /// Class state 16 refuses hits (the reanimating enemy lying or rising).
    pub fn lying(&self) -> bool {
        self.state == 16
    }

    /// Behavior 35, one tick of class state 16: the countdown (58, or 153 flying), then the rise
    /// 85 once the area is clear, health to the maximum and agro; with no animation 85, the
    /// heal and agro at once.
    fn reanimate_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let lie = if self.airborne() { 153 } else { 58 };
        // The lying body is passable in the countdown and the waiting ticks; it is solid again
        // while 85 plays (SPEC-0038 Behavior 35, steps 1 and 2).
        if self.reanim >= 0 {
            a.anim = Some(lie);
            self.reanim -= 1;
            self.body = false;
            return;
        }
        if !(v.has)(85) {
            a.heal = true;
            self.set(19, v, rng, a);
            return;
        }
        if v.clip.action != 85 {
            a.anim = Some(if v.clip.action != 85 && v.clear { 85 } else { lie });
            self.body = false;
            return;
        }
        a.anim = Some(85);
        if v.clip.progress >= 0.99 {
            a.heal = true;
            self.set(19, v, rng, a);
        }
    }

    /// The grounded countdown: trunc(float[ground min, ground max)).
    fn ground(&mut self, rng: &mut Rng) {
        self.retarget = rng.frange(self.p.ground_min, self.p.ground_max) as i32;
        self.repick = true;
    }

    /// A navmesh re-pick requested since the last call (grounding, retarget).
    pub fn take_repick(&mut self) -> bool {
        std::mem::take(&mut self.repick)
    }

    /// SPEC-0040 Behavior 20 item 1, the class-state eligibility veto for the hero's candidate
    /// list, the branch of rows whose Display in Default word is 0: vetoed in the configured
    /// default state, or in state 21 unless animation 82 plays (`clip` the current action).
    /// The active hero's cloak (item kind 126) lifts that branch's whole veto (correction pass),
    /// so a cloaked hero can also lock on to such an enemy while it waits hidden in state 8;
    /// the Display-in-Default branch has no exception. Its +0xE3C word is not built; the hide
    /// pick and state 14 stand in through `hidden`.
    pub fn lock_vetoed(&self, clip: u32) -> bool {
        if self.hero_cloak && !self.p.display_default {
            return false;
        }
        self.hidden(clip) || self.cloaked(clip)
    }

    /// SPEC-0038 Behavior 40 (the cue word): a waiting state-8 enemy is hidden (not drawn, not
    /// hittable, not auto-targetable) while its emerge sub-state is 0, its cue word (+0xC4) is 0
    /// and its current animation (`clip`) is the hide pick; the same rule hides a Display-1
    /// enemy in state 14 at phase 1. With cue word 1 it is drawn and hittable while it hides.
    pub fn hidden(&self, clip: u32) -> bool {
        if self.spawn.int(0xC4) != 0 {
            return false;
        }
        let pick = match self.spawn.selector {
            s @ 1..=4 => 127 + s,
            _ => 9,
        };
        (self.state == 8 && self.emerge == 0 && clip == pick) || (self.p.display_default && self.state == 14 && self.hide_phase == 1)
    }

    fn cloaked(&self, clip: u32) -> bool {
        !self.hero_cloak && !self.p.display_default && !self.visible && (self.state == self.default_state as u32 || (self.state == 21 && clip != 82))
    }

    /// Whether a ghost row waits out of sight, so that its phases stand still (SPEC-0029 Behavior 33 rule 4): the hidden
    /// test, and for a row not displayed in its default state its own veto (a cloaked hero sees it).
    pub fn ghost_waits(&self, clip: u32) -> bool {
        self.hidden(clip) || self.cloaked(clip)
    }

    /// Whether the body takes part in the character push (SPEC-0040 Behavior 11): its collidable
    /// word for the last tick, for a ghost row only while its attack sequencer ran (SPEC-0029
    /// Behavior 33 step 1: in the solid phase too), and not hidden by the hidden test (`clip`
    /// the current action; the same test as the lock-on veto).
    pub fn collidable(&self, ghost_row: bool, clip: u32) -> bool {
        self.body && !self.dead && (!ghost_row || self.sequencer_ran) && !self.lock_vetoed(clip)
    }

    /// The flyer test: can-fly 1 with the retarget countdown at most 0, or can-fly 2.
    pub fn airborne(&self) -> bool {
        (self.p.can_fly == 1 && self.retarget <= 0) || self.p.can_fly == 2
    }

    /// A strike left the hero at 0 HP: the victory pose (state 10).
    pub fn hero_down(&mut self, v: &View, rng: &mut Rng) -> Act {
        let mut a = Act::default();
        self.set(10, v, rng, &mut a);
        a
    }

    /// SPEC-0029 Behavior 27.1, the enemy's status apply: code, duration in whole seconds (-1:
    /// the default) and the poison or fire amount and period (-1: the default). Nothing on a
    /// dead enemy or one immune by its target type; stun enters state 4 at once. Returns whether
    /// a timer was set.
    pub fn apply_status(&mut self, code: i32, seconds: i32, amount: i32, period: i32) -> bool {
        if self.dead {
            return false;
        }
        if !self.statuses.apply(self.p.element, code, seconds, amount, period) {
            return false;
        }
        if code == 0 {
            self.previous = self.state;
            self.state = 4;
        }
        true
    }

    /// Whether status `code` is active (its timer is 1 or more).
    pub fn status(&self, code: usize) -> bool {
        self.statuses.active(code)
    }
    /// The outgoing damage scale of the enemy's projectiles (Behavior 13): x 0.5 under curse, x
    /// 1.5 under strength.
    pub fn shot_scale(&self) -> f32 {
        let mut g = 1.0;
        if self.status(1) {
            g *= 0.5;
        }
        if self.status(4) {
            g *= 1.5;
        }
        g
    }

    /// The attacker's status scale G of a strike on a hero (SPEC-0036 Enemy attack damage to a
    /// hero; SPEC-0040 Behavior 4): 0.5 under curse (non-heroes; a hero's is 0.75), 1.5 under
    /// strength, 0.75 with both (correction answered 2026-11-28; it used the hero's 0.75).
    pub fn strike_scale(&self) -> f32 {
        let mut g = 1.0;
        if self.status(1) {
            g *= 0.5;
        }
        if self.status(4) {
            g *= 1.5;
        }
        g
    }

    /// Behavior 27.2 steps 1 to 4 and 8 (the timers, stun, poison and fire): returns the poison
    /// and fire hits of this tick. The scales of steps 4 and 6 are applied to the act after the
    /// think tick (status_scale).
    fn status_tick(&mut self) -> [Option<i32>; 2] {
        let hits = self.statuses.tick();
        if self.status(0) {
            self.state = 4;
        }
        // Step 7: confusion requests outer 11 unless the enemy is attacking (outer 2).
        if self.status(6) && self.state == 19 && !matches!(self.outer, 2 | 11) {
            self.enter(11, 0);
        }
        hits
    }

    /// Steps 4 and 6: slow halves the scale when moving or attacking; speed doubles it when
    /// moving (tests A and B read as moving and attacking; Medium); stun sets it to 0.
    /// SPEC-0005 Playback 1b: P starts at 1.0 and the status factors act on it; a sequencer
    /// state that stores a slot word replaces P with it, status factors included (a slowed enemy
    /// entering a wind-up whose word is 1.0 plays at 1.0).
    fn apply_status_rate(&self, a: &mut Act) {
        let s = self.status_scale(a);
        if s != 1.0 && a.rate.is_none() {
            a.rate = Some(s);
        }
    }

    fn status_scale(&self, a: &Act) -> f32 {
        if self.status(0) {
            return 0.0;
        }
        // Only the forward and back gaits, not the side steps; in an attack only its approach, and for the slow its
        // recovery (sequencer states 0 and 3).
        let attack = (self.state == 19 && self.outer == 2).then_some(self.seq);
        let moving = matches!(a.go, Some(Go::Toward(_) | Go::Back { .. })) && matches!(attack, None | Some(0));
        let mut s = 1.0;
        if self.status(3) && (moving || matches!(attack, Some(0 | 3))) {
            s *= 0.5;
        }
        if self.status(5) && moving {
            s *= 2.0;
        }
        s
    }

    /// The sequencer's end path: outer 0, the recovery countdown and the slot cooldown.
    fn end_path(&mut self, k: usize, rng: &mut Rng) {
        let s = self.p.slots[k];
        self.outer = 0;
        self.recovery = rng.range(self.p.attack_timer_min as i32, self.p.attack_timer_max as i32);
        self.cooldown[k] = rng.range(s.delay_min as i32, s.delay_max as i32);
        self.through = None;
    }

    /// Behavior 36: the dead state (death clip 58 once, the disappear countdown from progress
    /// 0.95, the sink of 1/180 per tick, release below 0).
    fn dead_tick(&mut self, v: &View) -> Act {
        let mut a = Act { anim: Some(58), ..Act::default() };
        let flying = self.airborne();
        if flying {
            a.anim = Some(153);
        }
        if v.clip.action == a.anim.unwrap_or(58) && v.clip.progress >= 0.95 {
            self.disappear -= 1;
            if !flying && self.disappear < self.p.disappear - 30 {
                a.sink = 1.0 / 180.0;
            }
        }
        if self.disappear < 0 {
            self.gone = true;
        }
        a
    }

    /// One think-loop tick.
    pub fn tick(&mut self, v: &View, rng: &mut Rng) -> Act {
        if self.dead {
            self.body = false;
            self.sequencer_ran = false;
            return self.dead_tick(v);
        }
        // The shared update sets the collidable word every tick; the handlers below clear it.
        self.body = true;
        self.sequencer_ran = false;
        let dots = self.status_tick();
        let mut a = self.think(v, rng);
        a.status_hits = dots;
        if self.airborne() {
            self.fly_step(&mut a);
        }
        self.apply_status_rate(&mut a);
        a
    }

    /// The flying forms and the row speed (SPEC-0040 Behavior 14D item 7): the id that plays
    /// (`shown`), then F = v / 30 along the movement class axis while a flying locomotion id plays
    /// (v the agro velocity in state 19, else the idle velocity). In the sequencer's states 7, 8, 9
    /// and 12 any other animation gets F forward: for Can Fly 1 only during the attack (agro outer
    /// sub-state 2), for Can Fly 2 by the sequencer word alone, which keeps its value after the
    /// attack, so a Death Knight that has charged drifts on until his next attack (SPEC-0038
    /// Behavior 13 Flyers). The missile dodges 138 and 139 (Can Fly 1) or 53 and 54 (Can Fly 2)
    /// stop it.
    fn fly_step(&mut self, a: &mut Act) {
        a.anim = a.anim.map(|id| self.shown(id));
        let v = if self.state == 19 { self.p.fly_agro } else { self.p.fly_idle } / 30.0;
        let pushed = matches!(self.seq, 7..=9 | 12) && (self.p.can_fly == 2 || (self.state == 19 && self.outer == 2));
        let gait = a.anim.and_then(fly_axis);
        self.fly_way = gait.unwrap_or(self.fly_way);
        // Confused (69), he keeps the way of his last gait.
        let axis = gait.or((a.anim == Some(69)).then_some(self.fly_way)).or(pushed.then_some([0.0, 0.0, 1.0]));
        let dodge = if self.p.can_fly == 2 { matches!(a.anim, Some(53 | 54)) } else { matches!(a.anim, Some(138 | 139)) };
        a.fly = axis.filter(|_| !dodge).map(|d| d.map(|c| c * v));
    }

    /// The goal height for the host's height keeper (SPEC-0040 Behavior 14D item 7): can-fly 1
    /// in sequencer states 7 to 9 and 12 aims at the hero's height + 2.0, otherwise the goal of
    /// Behavior 21 (the move goal is taken as the enemy's own position).
    pub fn fly_target(&self, v: &View, ground: Option<f32>) -> f32 {
        // Behavior 21 item 1 (first, whatever the Can Fly value): in the kind-6 hit reaction the
        // walk target is the character's own position, its height only capped at Max Fly Height
        // (an absolute height).
        if self.reaction_goal() {
            return v.position[1].min(self.p.max_fly);
        }
        if self.p.can_fly == 1 && self.state == 19 && self.outer == 2 && matches!(self.seq, 7..=9 | 12) {
            return v.hero[1] + 2.0;
        }
        // The home-height rule applies only to an enemy waiting in state 8 (Behavior 21); one
        // that left state 8 without the emerge is not held at home.
        let ambush = if self.ambush == 0 && self.state != 8 { -1 } else { self.ambush };
        fly_goal(self.p.can_fly, self.p.max_fly, v.hero, v.position, self.spawn.home, ambush, ground)
    }

    /// The kind-6 hit reaction (agro sub-state word 10, reaction kind 6; SPEC-0040 Behavior 21
    /// item 1 tests these two words only): its walk target, set each tick, is the character's own
    /// position, so the host sets the flyer goal height on each of its ticks.
    pub fn reaction_goal(&self) -> bool {
        self.outer == 10 && self.react == 6
    }

    fn think(&mut self, v: &View, rng: &mut Rng) -> Act {
        let mut a = Act { force: std::mem::take(&mut self.force), ..Act::default() };
        // Pre-step (Behavior 2): awareness countdown, alert flag, the state switch.
        if self.awareness < 0 {
            self.awareness = self.p.awareness_timer as i32;
        } else {
            self.awareness -= 1;
        }
        // The wait flag, before the alert (Behavior 2): while a talk box or a book page is open he stands in state 20 and
        // goes back to what he did when it is gone. A stun, a rise and a death go on.
        if v.paused && ![4, 8, 16, 20].contains(&self.state) {
            self.previous = self.state;
            self.state = 20;
            self.through = None;
        } else if !v.paused && self.state == 20 {
            self.set(self.previous, v, rng, &mut a);
        }
        if std::mem::take(&mut self.alert) && ![19, 1, 4, 16, 20].contains(&self.state) {
            let s = if self.p.hostile { 19 } else { 1 };
            self.set(s, v, rng, &mut a);
        }
        // Step 4, the retarget countdown: at 0, unless the Action-19 gate blocks (state 19 with
        // the sequencer in states 0 to 3), the navmesh is picked again and the state becomes 22
        // directly; then the countdown goes down (at -1 nothing happens).
        // While the gate blocks the countdown stays at 0, and the write happens on the first
        // later tick it passes (SPEC-0065 Crokabek, the way out).
        let held = self.retarget == 0 && self.attacking();
        if self.retarget == 0 && !held {
            self.repick = true;
            self.previous = self.state;
            self.state = 22;
            self.through = None;
        }
        if self.retarget >= 0 && !held {
            self.retarget -= 1;
        }
        // Step 5, the alarm-group check countdown: at 0 it reloads with int[15, 45] and the
        // check runs (Behavior 3).
        let mut alarm_anim = None;
        if self.alarm_timer <= 0 {
            self.alarm_timer = rng.range(15, 45);
            self.alarm_check(v, rng, &mut a);
            alarm_anim = a.anim;
        } else {
            self.alarm_timer -= 1;
        }
        // Step 6, the map search.
        self.map_search(v, rng);
        match self.state {
            0 => self.set(self.default_state as u32, v, rng, &mut a),
            // State 4 (stunned): back to agro once status 0 is no longer active.
            4 if !self.status(0) => self.set(19, v, rng, &mut a),
            8 => self.emerge_step(v, rng, &mut a),
            3 | 5..=7 | 9 => {
                if self.notice(v, rng) {
                    self.set(2, v, rng, &mut a);
                } else if matches!(self.state, 5..=7) {
                    self.socialize(v, &mut a);
                }
            }
            10 => {
                if v.clip.action == self.shown(73) && v.clip.ended() {
                    self.set(0, v, rng, &mut a);
                }
            }
            19 => self.agro(v, rng, &mut a),
            14 => self.retreat_step(v, rng, &mut a),
            16 => self.reanimate_step(v, rng, &mut a),
            _ => {}
        }
        // State handlers.
        match self.state {
            1 => {
                a.anim = Some(20);
                a.go = Some(Go::Toward(along(v.position, self.approach_dir, 5.0)));
                self.approach_timer -= 1;
                if self.approach_timer < 1 {
                    self.set(0, v, rng, &mut a);
                }
            }
            2 | 21 => self.search_step(v, rng, &mut a),
            5 => self.wander_step(v, rng, &mut a),
            6 if self.patrol.is_some() => self.patrol_step(v, rng, &mut a),
            7 => self.sentry_step(v, rng, &mut a),
            10 if a.anim.is_none() && (v.has)(self.shown(73)) => a.anim = Some(self.shown(73)),
            22 => {
                if self.through(75, v, &mut a) {
                    self.set(0, v, rng, &mut a);
                }
            }
            23 => {
                if self.through(81, v, &mut a) {
                    self.set(self.default_state as u32, v, rng, &mut a);
                }
            }
            8 => self.hide_handler(v, &mut a),
            17 => self.fetch_step(v, rng, &mut a),
            18 => self.cast_step(v, rng, &mut a),
            // State 6 with no route stands here; the host sends a common enemy with an invalid
            // path index to entry 0 of the pack (play.rs, SPEC-0038 Patrol).
            3 if self.chat_with.is_some() => self.chat_step(v, rng, &mut a),
            9 => self.follow_step(v, rng, &mut a),
            0 | 3 | 6 | 20 => a.anim = Some(self.idle(false, v, rng)),
            _ => {}
        }
        // The alarm's animation (18, or the emerge) is the one requested on its tick.
        if alarm_anim.is_some() {
            a.anim = alarm_anim;
        }
        a
    }

    /// States 2 and 21, the alerted and the hidden search (SPEC-0038 state table): the search
    /// look (16, flying 147) unless the alert or lose-interest animation is current, the aim at
    /// the stored point (no walk), the notice test again (it passes only on an awareness-cycle
    /// tick): a pass requests the alert animation (18, flying 149; 82 for state 21), which runs
    /// to its 0.99 gate before agro (no clip: agro at once on a notice pass; an alarm wake waits
    /// for clip 0's gate). Without a pass the countdown runs (not while the alert plays); at 0
    /// or below the lose-interest animation (17, flying 148) plays through and the setter
    /// returns to the default state (no clip: at once). The aim uses the row's aim turn weight.
    fn search_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let fly = self.airborne();
        let alert = if self.state == 21 { 82 } else if fly { 149 } else { 18 };
        let (lose, look) = if fly { (148, 147) } else { (17, 16) };
        let cur = v.clip.action;
        if cur != alert && cur != lose {
            a.anim = Some(if (v.has)(look) { look } else { self.idle(false, v, rng) });
        }
        a.face = Some((self.last_seen, self.hold_turn()));
        if self.alerting || cur == alert {
            // An alarm wake requests the alert id even when the table lacks it: the lookup miss
            // plays clip 0 with the current id reading the alert id, and agro waits for that
            // clip's gate (SPEC-0038 state table, state 2; SPEC-0064 Dark Knight item 4: 59
            // ticks; SPEC-0065 Ixi: 57 and 79). A notice pass with no alert clip is in agro at
            // once (below).
            self.alerting = true;
            a.anim = Some(alert);
            if cur == alert && v.clip.progress >= 0.99 {
                self.set(19, v, rng, a);
            }
            return;
        }
        if self.notice(v, rng) {
            if (v.has)(alert) {
                self.alerting = true;
                a.anim = Some(alert);
            } else {
                self.set(19, v, rng, a);
            }
            return;
        }
        self.search -= 1;
        if self.search <= 0 && self.through(lose, v, a) {
            self.set(0, v, rng, a);
        }
    }

    /// State 5, wander (SPEC-0038 state table): R (+0xBC), the pause range (+0xC0, +0xC4) and
    /// percent (+0xC8). The pause timer counts down; with no goal one is chosen (R below 0.1:
    /// a random triangle's centroid of the navmesh; else a whole-number point in the square of
    /// side R about home, accepted on the navmesh, otherwise moved halfway toward the enemy, up
    /// to 10 tries, then home). While not paused the enemy walks to it (gait 2); within 0.5, on a
    /// fresh block (SPEC-0056 Blocked flag, Readers; this build first counted 120 blocked ticks,
    /// so it walked at the wall for two seconds) or with the goal off its mesh (no route), the
    /// goal is dropped and a roll below the percent starts a pause
    /// (pause and fidget drawn from the range) in the idle pick, with animation 3 played once
    /// each time the fidget counter runs out (the counter runs only when the table has 3).
    fn wander_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let s = self.spawn;
        if self.pause > 0 {
            self.pause -= 1;
        }
        if self.goal.is_none() {
            let r = s.float(0xBC);
            let goal = if r < 0.1 {
                v.mesh.filter(|m| !m.is_empty()).map(|m| {
                    let t = m.triangles[rng.index(m.len() as u32) as usize];
                    std::array::from_fn(|i| (t[0][i] + t[1][i] + t[2][i]) / 3.0)
                })
            } else {
                let n = r as i32;
                let home = s.home;
                let mut q = [home[0] + rng.range(0, n - 1) as f32 - r / 2.0, home[1], home[2] + rng.range(0, n - 1) as f32 - r / 2.0];
                let mut found = None;
                for _ in 0..10 {
                    if v.locate.is_none_or(|f| f(q)) {
                        found = Some(q);
                        break;
                    }
                    q = std::array::from_fn(|i| (q[i] + v.position[i]) / 2.0);
                }
                found
            };
            self.goal = Some(goal.unwrap_or(s.home));
        }
        if self.pause < 1 {
            let goal = self.goal.unwrap_or(s.home);
            let d = (goal[0] - v.position[0]).hypot(goal[2] - v.position[2]);
            if d < 0.5 || v.fresh_block || v.locate.is_some_and(|f| !f(goal)) {
                self.goal = None;
                let (lo, hi) = (s.int(0xC0), s.int(0xC4));
                if rng.range(1, 100) < s.int(0xC8) {
                    self.pause = rng.range(lo.min(hi), lo.max(hi));
                    self.fidget = rng.range(lo.min(hi), lo.max(hi));
                }
                a.anim = Some(self.idle(false, v, rng));
                return;
            }
            a.anim = Some(2);
            a.go = Some(Go::Toward(goal));
            return;
        }
        // Paused: the idle pick, and the fidget 3 when its counter runs out.
        if self.through == Some(3) || ((v.has)(3) && { self.fidget -= 1; self.fidget < 1 }) {
            if self.through(3, v, a) {
                self.through = None;
                let (lo, hi) = (s.int(0xC0), s.int(0xC4));
                self.fidget = rng.range(lo.min(hi), lo.max(hi));
            }
            return;
        }
        a.anim = Some(self.idle(false, v, rng));
    }

    /// State 6, patrol (SPEC-0038 state table): the route's points in order with the patrol gait
    /// (4, flying 99), a pause at each point and the random stop once per awareness cycle; while
    /// paused the idle pick, with animation 6 (flying 142) played through as the fidget whenever
    /// its counter (drawn from the pause's range) runs out.
    fn patrol_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let Some(route) = self.patrol.as_mut() else { return };
        let (go, paused) = route.enemy_step(v.position, self.awareness == 0, rng);
        if let Some((lo, hi)) = paused {
            self.fidget = rng.range(lo.min(hi), lo.max(hi));
        }
        if let Some(p) = go {
            self.through = None;
            a.anim = Some(4);
            a.go = Some(Go::Toward(p));
            return;
        }
        let fidget = if self.airborne() { 142 } else { 6 };
        if self.through == Some(fidget) || ((v.has)(fidget) && { self.fidget -= 1; self.fidget < 1 }) {
            if self.through(fidget, v, a) {
                self.through = None;
                let (lo, hi) = (self.spawn.int(0xC4), self.spawn.int(0xC8));
                self.fidget = rng.range(lo.min(hi), lo.max(hi));
            }
            return;
        }
        a.anim = Some(self.idle(false, v, rng));
    }

    /// State 7, sentry or guard (SPEC-0038 state table): farther than 0.5 from home it walks
    /// home (gait 2). At home with +0xC4 = 0 it stands in 7 (flying 144) and plays the look 8
    /// (flying 145) once whenever the stand timer (int[60, 600]) has run out, the look first
    /// (creation leaves the timer at 0). With +0xC4 nonzero it turns to the placed facing and
    /// holds 7. Interpretation: the aim weight 0.1.
    fn sentry_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let s = self.spawn;
        let home = s.home;
        if (home[0] - v.position[0]).hypot(home[2] - v.position[2]) > 0.5 {
            a.anim = Some(2);
            a.go = Some(Go::Toward(home));
            return;
        }
        let fly = self.airborne();
        let (stand, look) = if fly { (144, 145) } else { (7, 8) };
        if s.int(0xC4) != 0 {
            // The look is along the placed facing at the row's aim weight (SPEC-0065 Death
            // Knight open question 3).
            a.face = Some(([v.position[0] + s.facing[0], v.position[1] + s.facing[1], v.position[2] + s.facing[2]], self.hold_turn()));
            a.anim = Some(stand);
            return;
        }
        if self.looking {
            if self.through(look, v, a) {
                self.looking = false;
                self.through = None;
                self.stand = rng.range(60, 600);
            }
            return;
        }
        a.anim = Some(stand);
        self.stand -= 1;
        if self.stand <= 0 {
            self.looking = true;
        }
    }

    /// Behavior 9, the map search of the item types each tick (not in the confused outer 11,
    /// the map-search attack state 18 or while lying in state 16; the cooldown at 0): for each
    /// item id of the type in order (type 0: 145; type 1: 135 to 139), the nearest such item
    /// in the world; a roll int[1, 100] below the chance, a route to it (the item locates on
    /// the enemy's navmesh) and the hero farther than the greedy hostile range make it the
    /// target, the last passing id winning; a target sends the enemy to state 17. Types 0 and
    /// 1 do not re-arm the cooldown, so the rolls repeat every tick.
    fn map_search(&mut self, v: &View, rng: &mut Rng) {
        let Some(m) = self.p.map_search else { return };
        if self.map_cooldown > 0 {
            self.map_cooldown -= 1;
            return;
        }
        if self.outer == 11 || matches!(self.state, 16 | 18) {
            return;
        }
        let ids: &[u16] = match m.kind {
            0 => &[145],
            1 => &[135, 136, 137, 138, 139],
            _ => return self.cast_search(m, v, rng),
        };
        let mut target = None;
        for &id in ids {
            let nearest = v.items.iter().filter(|it| it.1 == id).min_by(|a, b| len(sub(a.2, v.position)).total_cmp(&len(sub(b.2, v.position))));
            let Some(&(index, _, at, _)) = nearest else { continue };
            if rng.range(1, 100) as f32 >= m.chance {
                continue;
            }
            if !v.locate.is_none_or(|f| f(at)) {
                continue;
            }
            // The hero must be strictly farther than the greedy range, horizontally.
            if hdist(v.hero, v.position) <= m.greedy {
                continue;
            }
            target = Some(index);
        }
        if let Some(t) = target {
            self.map_target = Some(t);
            self.state = 17;
            self.through = None;
        }
    }

    /// Behavior 40, state 9: the named target missing runs the wander body in place; else walk to it
    /// while at least the stay distance (0xC0) away, in the idle pick inside it. The gait is
    /// animation 11, flyers 100; a target at fast run is followed with class 2's id 21, as states
    /// 5 to 8 use it (the spec gives only gait 0's id; R-0185).
    fn follow_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let Some((at, gait)) = v.followed else {
            self.wander_step(v, rng, a);
            return;
        };
        let d = hdist(at, v.position);
        let walk = |a: &mut Act| {
            a.anim = Some(if gait == 2 && (v.has)(21) { 21 } else { 11 });
            a.go = Some(Go::Toward(at));
        };
        if d >= self.spawn.emerge_distance {
            walk(a);
        } else if self.spawn.int(0xC4) == 0 {
            a.anim = Some(self.idle(false, v, rng));
        } else if d < 6.0 {
            // The keep-close flag (+0xC4 nonzero; SPEC-0038 State 9, SPEC-0064 Follow state,
            // correction answered 2026-11-28): nearer than 6.0, animation 34 (slot 0's strike
            // clip, with no attack, window or damage) and a 60-tick gap after it passes 0.99;
            // the gap only counts down, and its end replays the clip.
            if self.follow_timer > 0 {
                self.follow_timer -= 1;
                if self.follow_timer == 0 {
                    a.anim = Some(34);
                    a.force = true;
                }
            } else {
                a.anim = Some(34);
                if v.clip.action == 34 && v.clip.progress >= 0.99 {
                    self.follow_timer = 60;
                }
            }
        } else {
            walk(a);
            self.follow_timer = 0;
        }
    }

    /// Behavior 10: the quiet countdown goes down (a zero one goes negative and scans at once); once
    /// below 1, the first peer with the flag, not in states 1, 2, 3, 19 or 21, with its own quiet
    /// countdown below 1, within the sum of both pair distances and on the same navmesh. A hidden
    /// peer in state 8 is pulled out with no emerge (route 6; R-0184); the host lists no script-held
    /// peer (R-0201).
    fn socialize(&mut self, v: &View, a: &mut Act) {
        let so = self.own_social();
        if self.airborne() {
            return;
        }
        self.quiet -= 1;
        self.talk = (self.talk - 1).max(-1);
        if self.quiet >= 1 {
            return;
        }
        let peer = v.peers.iter().find(|p| {
            p.id != v.self_id && !matches!(p.state, 1 | 2 | 3 | 19 | 21) && p.quiet < 1 && p.mesh == v.mesh_id && hdist(p.position, v.position) <= so.pair + p.pair
        });
        if let Some(p) = peer {
            a.chat = Some(p.id);
            self.join_chat(p.id);
        }
    }

    /// The enemy's own socialize words (the flagged set, else the row's words read anyway).
    fn own_social(&self) -> Social {
        self.p.social.unwrap_or(self.p.chat_words)
    }

    /// Into state 3 with a partner (the countdowns are drawn when the chat ends).
    pub fn join_chat(&mut self, with: u64) {
        self.chat_with = Some(with);
        self.chat_clip = None;
        self.previous = self.state;
        self.state = 3;
        self.through = None;
    }

    /// State 3: walk toward the partner with the wander gait; below the fixed 6.0 stop, draw the talk
    /// time and the chat clip (14 on a draw of 0, 111 to 114 on 1 to 4; the idle pick when the table
    /// lacks it), then back to the default state with both countdowns drawn. A partner gone or no
    /// longer in state 3 breaks the pairing with the same draws. No walk limit (R-0194).
    fn chat_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let so = self.own_social();
        let end = |e: &mut Self, rng: &mut Rng, a: &mut Act| {
            e.set(0, v, rng, a);
            e.talk = rng.frange(so.talk.0, so.talk.1) as i32;
            e.quiet = rng.frange(so.quiet.0, so.quiet.1) as i32;
        };
        let partner = self.chat_with.and_then(|id| v.peers.iter().find(|p| p.id == id)).filter(|p| p.state == 3);
        let Some(at) = partner.map(|p| p.position) else {
            end(self, rng, a);
            return;
        };
        if self.chat_clip.is_none() && hdist(at, v.position) >= 6.0 {
            a.anim = Some(2);
            a.go = Some(Go::Toward(at));
            return;
        }
        // The chat turn uses the row's aim turn weight (SPEC-0038 Behavior 10).
        a.face = Some((at, self.hold_turn()));
        // The pair has stopped: the talk time and the clip are drawn now.
        if self.chat_clip.is_none() {
            self.talk = rng.frange(so.talk.0, so.talk.1) as i32;
        }
        if self.talk < 1 {
            end(self, rng, a);
            return;
        }
        self.talk -= 1;
        let clip = *self.chat_clip.get_or_insert_with(|| match rng.range(0, 4) {
            0 => 14,
            k => 110 + k as u32,
        });
        a.anim = Some(if (v.has)(clip) { clip } else { self.idle(false, v, rng) });
    }

    /// Behaviors 9 and 43, types 2 to 8: a candidate by the type's picker inputs, within the search
    /// distance and in view, one of at most ten at random; the chance roll (type 7 instead runs
    /// only while the caster is wounded); the recovery countdown below 1; then state 18.
    fn cast_search(&mut self, m: MapSearch, v: &View, rng: &mut Rng) {
        // A Display-0 caster casts nothing while it stands in its default state (hidden); state
        // 21 is not blocked (SPEC-0064 hidden-start kinds item 1 and Map-search spells).
        if !self.p.display_default && self.state == self.default_state as u32 {
            return;
        }
        if m.kind == 7 && !v.wounded {
            return;
        }
        let eligible = |c: &&Candidate| {
            c.id != v.self_id
                && match m.kind {
                    2 => c.reanimating,
                    3..=5 | 7 => !c.strength && c.filter,
                    6 => c.wounded && c.filter,
                    8 => c.filter,
                    _ => false,
                }
                && hdist(v.position, c.position) < m.distance
                && v.sees.is_some_and(|f| f(c.position))
        };
        let list: Vec<u64> = v.candidates.iter().filter(eligible).take(10).map(|c| c.id).collect();
        if list.is_empty() {
            return;
        }
        if m.kind != 7 && rng.range(1, 100) as f32 >= m.chance {
            return;
        }
        if self.recovery >= 1 {
            return;
        }
        self.cast_target = Some(list[rng.range(0, list.len() as i32 - 1) as usize]);
        self.cast_fired = false;
        self.state = 18;
        self.through = None;
        self.map_cooldown = rng.range(m.timer.0.min(m.timer.1), m.timer.0.max(m.timer.1));
    }

    /// Behavior 42, state 18: animation 137 plays and aims at the target; its first frame with
    /// event bit 0x20 fires the spell once; at its end the recovery is drawn and agro follows.
    /// A table with no 137 goes straight to agro.
    fn cast_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        if !(v.has)(137) {
            self.set(19, v, rng, a);
            return;
        }
        if v.clip.action != 137 {
            a.anim = Some(137);
            return;
        }
        if v.clip.progress >= 0.99 {
            // The recovery is drawn, then the setter clears it: the caster may attack on the next tick (R-0382).
            rng.range(self.p.attack_timer_min as i32, self.p.attack_timer_max as i32);
            self.set(19, v, rng, a);
            return;
        }
        let target = self.cast_target.and_then(|t| v.candidates.iter().find(|c| c.id == t));
        if let Some(t) = target {
            a.face = Some((t.position, 0.1));
            if v.spawn_bits & 0x20 != 0 && !self.cast_fired {
                self.cast_fired = true;
                let sub = self.p.map_search.map_or(0, |m| m.kind.clamp(2, 8) - 2) as u8;
                a.cast = Some((t.id, sub));
            }
        }
    }

    /// Behavior 39, state 17: the hero closer than the greedy range sends it to agro; the target
    /// gone resets to the default state; within 1.0 of the item it is consumed (the pool slot freed, no
    /// give) with the idle pick and the reset; otherwise the enemy runs to it (gait 0).
    fn fetch_step(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let greedy = self.p.map_search.map_or(0.0, |m| m.greedy);
        // Step 1: the hero closer than the greedy range sends it to agro at once, with the
        // target kept (SPEC-0038 Behavior 39, corrected 2026-11-09; not the reset).
        if hdist(v.hero, v.position) < greedy {
            self.set(19, v, rng, a);
            return;
        }
        let item = self.map_target.and_then(|t| v.items.iter().find(|it| it.0 == t)).copied();
        match item {
            Some((index, _, at, ready)) => {
                // Arrival is horizontal (SPEC-0038 Behavior 39 step 2).
                if hdist(at, v.position) < 1.0 && !ready {
                    // Not ready yet (a coin still flying up): it waits beside it.
                    a.anim = Some(self.idle(false, v, rng));
                } else if hdist(at, v.position) < 1.0 {
                    a.consume = Some(index);
                    a.anim = Some(self.idle(false, v, rng));
                    self.map_target = None;
                    self.set(0, v, rng, a);
                } else if self.gaits[0] != 0 {
                    // State 17 sets no movement mode or gait ids, so the enemy keeps those of its
                    // last attack-mode walk (SPEC-0063 Stealing and the coin detour, Medium-High):
                    // the forward gaits run to the item; the back-step backs toward it with its
                    // face turned away. A side step is taken as the forward run here (which way
                    // its sideways travel points is not given).
                    let n = self.last_walk;
                    if n == 3 {
                        a.anim = Some(self.gait(3));
                        a.go = Some(Go::Back { to: at, hero: false });
                    } else {
                        let n = if matches!(n, 5 | 6) { 0 } else { n };
                        a.anim = Some(self.gait(n));
                        a.go = Some(Go::Toward(at));
                    }
                } else {
                    // No gait table yet (never in agro): the walk-home pick of state 8.
                    a.anim = Some(2);
                    a.go = Some(Go::Toward(at));
                }
            }
            _ => {
                self.map_target = None;
                self.set(0, v, rng, a);
            }
        }
    }

    /// Behavior 7: the normal attack choice.
    /// Diagnostic: what the attack choice reads this tick.
    pub fn debug_choice(&self, v: &View) -> String {
        let d = hdist(v.hero, v.position);
        let cos = dot(v.facing, hdir(v.position, v.hero));
        format!("outer {} inner {} seq {} attackable {} recovery {} cooldown {:?} route {} d {d:.1} cos {cos:.2} airborne {} sight {}", self.outer, self.inner, self.seq, v.hero_attackable, self.recovery, self.cooldown, v.route, self.airborne(), v.sight)
    }

    fn choose(&mut self, v: &View, rng: &mut Rng) {
        if !v.hero_attackable {
            return;
        }
        for c in &mut self.cooldown {
            if *c > 0 {
                *c -= 1;
            }
        }
        if self.outer == 2 {
            return;
        }
        self.selected = None;
        if ![1, 3, 4, 11].contains(&self.outer) || self.recovery >= 1 {
            return;
        }
        // R-0198: horizontal, the height difference dropped before the length and the normalisation.
        let d = hdist(v.hero, v.position);
        let cos = dot(v.facing, hdir(v.position, v.hero));
        for k in (0..4).rev() {
            let s = self.p.slots[k];
            if s.kind == UNUSED || self.cooldown[k] >= 1 {
                continue;
            }
            if !(s.trigger_min < d && d < s.trigger_max) || cos <= s.arc {
                continue;
            }
            let mut threshold = s.chance as i32;
            if self.p.approach == 4 && dot(v.facing, v.hero_facing) <= 0.0 {
                threshold = (threshold as f32 * self.p.backbiter) as i32;
            }
            if s.flags & 0x40 != 0 {
                threshold = (self.anger_count as f32 * 0.05) as i32;
            }
            if rng.range(1, 100) >= threshold {
                continue;
            }
            // Behavior 7 step 5e: a summoning slot needs fewer live summons of this enemy than its
            // cap (SPEC-0064: 4 Grunts a Wizard, 5 plants a Spore Monster).
            if s.flags & 0x02 != 0 && v.summons_alive >= s.spawn_cap as u32 {
                continue;
            }
            // Trigger special: 1 only while airborne, 2 only while not.
            match s.special as i32 {
                1 if !self.airborne() => continue,
                2 if self.airborne() => continue,
                _ => {}
            }
            let ok = if s.charge == -1 { v.route || (s.kind == MELEE && d < 10.0) || s.kind == MISSILE } else { v.route };
            if !ok {
                continue;
            }
            self.selected = Some(k);
            self.cooldown[k] = rng.range(s.delay_min as i32, s.delay_max as i32);
            if s.flags & 0x40 != 0 {
                self.anger_count = 0;
            }
            let start = if s.loopable {
                13
            } else if s.charge == -1 {
                0
            } else {
                6
            };
            self.start_sequencer(start, v, rng);
            self.draw_distances(rng);
            return;
        }
    }

    /// Behavior 14: the counter-attack choice, every agro tick after the normal choice, with no
    /// attackable, recovery or outer gate and no cooldown count-down. The last eligible slot (in
    /// range, in the melee arc, cooldown below 1, its trigger code holding) wins; when it is not
    /// already selected, one roll int[0, 100] below its chance selects it, draws its cooldown and
    /// starts the sequencer (state 0, or 6 with a charge type); the distances are not redrawn.
    /// Code 5: the sequencer in state 4 with L1 held in pad slot 0 (R-0117).
    fn counter_choose(&mut self, v: &View, rng: &mut Rng) {
        let d = hdist(v.hero, v.position);
        let cos = dot(v.facing, hdir(v.position, v.hero));
        let mut win = None;
        for k in 0..4 {
            let s = self.p.slots[k];
            if s.kind == UNUSED || self.cooldown[k] >= 1 {
                continue;
            }
            if !(s.trigger_min < d && d < s.trigger_max) || cos <= s.arc {
                continue;
            }
            let holds = match s.counter_trigger {
                1 => v.hero_recover,
                2 => matches!(self.outer, 5 | 6) && v.hero_recover,
                3 => matches!(self.outer, 7 | 8) && v.hero_recover,
                4 => self.outer == 2 && self.seq == 5,
                // The outer sub-state is not tested: an attack abandoned in state 4 leaves code
                // 5 live while L1 is held (SPEC-0038 Behavior 14, code 5).
                5 => self.seq == 4 && v.l1_held,
                6 => self.outer == 10,
                _ => false,
            };
            if holds {
                win = Some(k);
            }
        }
        let Some(k) = win.filter(|&k| self.selected != Some(k)) else { return };
        let s = self.p.slots[k];
        if (rng.range(0, 100) as f32) >= s.counter_chance {
            return;
        }
        self.selected = Some(k);
        self.cooldown[k] = rng.range(s.delay_min as i32, s.delay_max as i32);
        self.start_sequencer(if s.charge == -1 { 0 } else { 6 }, v, rng);
    }

    /// Outer event 2, the sequencer start: while the attack manager holds the enemy back and its
    /// approach is not 3, it waits in line (outer 12) instead (Behavior 45).
    fn start_sequencer(&mut self, start: u32, v: &View, rng: &mut Rng) {
        if v.waits && self.p.approach != 3 {
            self.enter(12, 0);
            self.line_point = self.stand_off(self.p.standoff, v, rng);
            self.line_arrived = false;
        } else {
            self.enter(2, start);
            self.grab = 1;
        }
    }

    /// The stand-off point: hero + (u - R/2, 0, v - R/2) with u and v from 0 to trunc(R) - 1;
    /// a point off the navmesh moves halfway toward the enemy, up to 10 times, then the enemy's
    /// own point.
    fn stand_off(&self, r: f32, v: &View, rng: &mut Rng) -> Vec3 {
        let n = r.max(0.0) as i32;
        let mut draw = || if n > 0 { rng.range(0, n - 1) as f32 } else { 0.0 };
        let (u, w) = (draw(), draw());
        let mut p = [v.hero[0] + u - r / 2.0, v.hero[1], v.hero[2] + w - r / 2.0];
        let Some(locate) = v.locate else { return p };
        for _ in 0..10 {
            if locate(p) {
                return p;
            }
            p = [0.5 * (p[0] + v.position[0]), 0.5 * (p[1] + v.position[1]), 0.5 * (p[2] + v.position[2])];
        }
        // Still off the mesh after ten halvings: the home point (SPEC-0038 Behavior 45).
        if locate(p) { p } else { self.spawn.home }
    }

    /// Outer 12, wait in line (Behavior 45): with the countdown at 1 or more, face the hero,
    /// the idle pick, count down, keep moving to P; at 0 or below and arrived at P, 73 once (163
    /// for flyers), then the countdown int[600, 800] and a new P with R = 50.0. Every tick, once
    /// the enemy no longer waits, outer 0 starts again.
    fn wait_in_line(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        let p = self.line_point;
        // The arrived flag is set within 0.25 of P and stays until a new P (SPEC-0038 Behavior
        // 45, corrected: the countdown does not walk; the turn uses the aim weight, row 0x84 or
        // 0x88 for a flyer; the walk is gait word 0 of the set, 2, or 98 for flyers).
        if hdist(v.position, p) <= 0.25 {
            self.line_arrived = true;
        }
        if self.line_wait >= 1 {
            a.anim = Some(self.idle(false, v, rng));
            a.face = Some((v.hero, self.hold_turn()));
            self.line_wait -= 1;
        } else if self.line_arrived {
            // A kind with no such clip sets the countdown at once (SPEC-0038 Behavior 45; SPEC-0065
            // Evil Harris), so the table is tested first.
            let id = if self.airborne() { 163 } else { 73 };
            if self.through(id, v, a) {
                self.through = None;
                self.line_wait = rng.range(600, 800);
                self.line_point = self.stand_off(50.0, v, rng);
                self.line_arrived = false;
            }
        } else {
            a.anim = Some(2);
            a.go = Some(Go::Toward(p));
        }
        if !v.waits {
            self.enter(0, 0);
        }
    }

    /// The attack manager's order-pass test: not in the sequencer's states 0 to 3, not
    /// blocking, not in the hit reaction (outer 10 stands for the +0xAF8 marker here).
    pub fn movable(&self) -> bool {
        !(self.outer == 2 && self.seq <= 3) && !self.blocking && self.outer != 10
    }

    /// Behavior 44 missile and melee defence (before the other choices). Each starts outer 6 or
    /// 8 (missile) or 5 or 7 (melee) and sets the defence hold.
    fn defend(&mut self, v: &View, rng: &mut Rng) {
        let d = self.p.defence;
        // The melee latch (0xB88): set whenever the hero swings with the defence hold below 1
        // (even when the reach or arc test then fails), cleared when the swing ends, so a swing
        // is judged once. The whole check, the latch with it, runs on no barred tick (outer 10, or
        // an attack past its wind-up): a swing that began while the enemy was cutting is judged on
        // the first tick he is free. It was used up unjudged before, and a Death Knight, who
        // attacks nearly without a pause, hardly ever defended (user report 242).
        let swinging = v.hero_swinging || v.hero_swing.is_some();
        let barred = self.outer == 10 || (self.outer == 2 && ![0, 1, 5].contains(&self.seq));
        let edge = !barred && swinging && !self.swing_latch && self.defence_hold < 1;
        if !barred {
            if !swinging {
                self.swing_latch = false;
            } else if self.defence_hold < 1 {
                self.swing_latch = true;
            }
        }
        if self.outer != 10 && !(self.outer == 2 && self.seq == 5) && self.defence_hold < 1 && v.missile_threat {
            // Every slot whose path meets the body rolls both chances, with no break after the
            // first success; the later success wins (SPEC-0038 Missile defence).
            let mut to = None;
            for _ in 0..v.missile_hits.max(1) {
                if rng.range(1, 100) < d.missile.0 as i32 {
                    to = Some(6);
                }
                if rng.range(1, 100) < d.missile.1 as i32 {
                    to = Some(8);
                }
            }
            if let Some(o) = to {
                self.start_defence(o, rng);
                return;
            }
        }
        if let (true, Some(class)) = (edge, v.hero_swing) {
            // Horizontal: the height is dropped before the length and the direction (D775).
            let mut off = sub(v.position, v.hero);
            off[1] = 0.0;
            let reach = len(off) < DEFENCE_REACH && dot(v.hero_facing, unit(off)) > DEFENCE_ARC;
            if reach {
                let (r1, r2) = (rng.range(1, 100), rng.range(1, 100));
                let c = class.min(2) as usize;
                if r1 <= d.block[c] as i32 {
                    self.start_defence(7, rng);
                } else if r2 < d.dodge[c] as i32 {
                    self.start_defence(5, rng);
                }
            }
        }
    }

    fn start_defence(&mut self, outer: u32, rng: &mut Rng) {
        self.outer = outer;
        // Outer 6 picks its dodge (53 or 54) when it runs, from the shot test then.
        let _ = rng;
        self.inner = 0;
        self.through = None;
        self.block_hit = false;
        self.defence_hold = self.p.defence.hold;
    }

    /// The defence exit: outer 0, base state 1, defence hold = int[int(0x104), int(0x108)].
    fn defence_exit(&mut self, rng: &mut Rng) {
        self.outer = 0;
        self.blocking = false;
        let (lo, hi) = (self.p.defence.exit.0 as i32, self.p.defence.exit.1 as i32);
        self.defence_hold = rng.range(lo.min(hi), lo.max(hi));
    }

    /// Outers 5 to 8.
    fn defence(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        match self.outer {
            5 | 6 => {
                // Outer 6 repeats the shot test while neither dodge clip is current: the last
                // live slot meeting the body plays 53 or 54 by int[0, 1]; with none it takes the
                // defence exit at once (SPEC-0038 Missile defence, refined 2026-11-09).
                if self.outer == 6 && self.inner == 0 {
                    if v.missile_last || (v.missile_hits == 0 && v.missile_threat) {
                        self.inner = 53 + rng.range(0, 1) as u32;
                    } else {
                        self.defence_exit(rng);
                        return;
                    }
                }
                let id = if self.outer == 5 { 55 } else { self.inner };
                if self.asked(id, v, a) {
                    self.defence_exit(rng);
                }
            }
            7 => {
                if v.hero_swinging || v.hero_swing.is_some() {
                    self.blocking = true;
                    if self.block_hit && (v.has)(self.shown(126)) {
                        if self.through(126, v, a) {
                            self.block_hit = false;
                        }
                        a.face = Some((v.hero, self.p.turn));
                    } else {
                        self.block_hit = false;
                        self.hold_anim(56, self.p.turn, v, a);
                    }
                } else {
                    self.defence_exit(rng);
                }
            }
            _ => {
                // Outer 8, the missile block (SPEC-0038 Missile defence): while a hero shot is
                // live it turns toward each shot's position with the aim-turn weight, plays the
                // block 56 (flyers 150) and sets base state 20, so a shot meets it as a guarding
                // target and bounces off (SPEC-0036 Quick shot meets a guarding target). Base
                // state 20 was never set here, and Roberta's shots hit a blocking Dark Ixi
                // Spearman instead of bouncing (user report 255).
                if v.hero_shot_live {
                    self.blocking = true;
                    a.anim = Some(56);
                    a.face_shots = Some(self.p.turn);
                } else {
                    self.defence_exit(rng);
                }
            }
        }
    }

    /// Behavior 44: one agro tick.
    fn agro(&mut self, v: &View, rng: &mut Rng, a: &mut Act) {
        if self.recovery > 0 {
            self.recovery -= 1;
        }
        // Base state 20 holds only through the blocks (outers 7 and 8).
        if self.blocking && !matches!(self.outer, 7 | 8) {
            self.blocking = false;
        }
        if self.defence_hold > 0 {
            self.defence_hold -= 1;
        }
        self.defend(v, rng);
        // Lost-sight test; it does not run during a grab-and-throw attack (Behavior 15).
        let grabbing = self.outer == 2 && self.selected.is_some_and(|k| self.p.slots[k].flags & 0x08 != 0);
        // The search counter is not reset here: outer 9 drops to 0 after each step that does not
        // keep it, the test re-enters it with a fresh last-seen point, and the count goes on
        // (SPEC-0038 outer 9, refined 2026-11-09).
        if self.outer != 9 && !v.sight && !grabbing {
            self.outer = 9;
            self.last_seen = v.hero;
        }
        self.choose(v, rng);
        self.counter_choose(v, rng);
        let d = hdist(v.hero, v.position);
        // Behavior 24, the distance-hide gate: in the rush (outer 1), with the row's flag, beyond
        // its hide distance and a roll int[0, 100] below its chance, state 14.
        if self.outer == 1 && self.state != 14 && self.p.distance_hide && d > self.p.hide_distance && (rng.range(0, 100) as f32) < self.p.hide_chance {
            self.hide_phase = 0;
            self.set(14, v, rng, a);
            return;
        }
        let dir = hdir(v.position, v.hero);
        let near_waypoint = hdist(v.position, v.waypoint) <= 1.0;
        match self.outer {
            0 => {
                let ap = self.p.approach as u32;
                self.enter(ap, 0);
                self.route = true;
                a.anim = Some(self.idle(false, v, rng));
            }
            1 => {
                let (rmin, rmax) = self.p.rush;
                // The inner state's test runs first and the state it leads to acts in the same
                // tick (SPEC-0038 Behavior 48 worked example: the think that sees d below the
                // desired distance requests the hold clip; SPEC-0065 Basher B2).
                self.inner = if !self.route {
                    if near_waypoint { 1 } else { 0 }
                } else {
                    match self.inner {
                        0 if d < self.desired => 1,
                        1 if d < rmin => 2,
                        1 if d > rmax => 0,
                        0 | 1 => self.inner,
                        _ if d > self.desired => 1,
                        n => n,
                    }
                };
                match self.inner {
                    0 => {
                        let g = if self.route && d > 2.0 * rmax { 2 } else { 0 };
                        self.walk(g, v.hero, a);
                    }
                    1 => self.hold_anim(22, self.hold_turn(), v, a),
                    _ => self.walk(3, sub(v.hero, dir.map(|c| c * (rmax + 2.0))), a),
                }
            }
            3 => {
                let (dmin, dmax) = self.p.desired;
                let (tmin, tmax) = self.p.retreat;
                if !self.route {
                    // No route: gait 0 and steer to the hero as in outer 1; inner 4 when the
                    // stored goal is within 1.0, otherwise the inner state is left unchanged
                    // (SPEC-0038 outer 3, corrected 2026-11-09).
                    self.walk(0, v.hero, a);
                    if near_waypoint {
                        self.inner = 4;
                    }
                } else {
                    // As in outer 1: the test first, then the new inner state acts this tick.
                    self.inner = match self.inner {
                        4 if d > dmax => 3,
                        4 if d < dmin => 5,
                        4 if d < tmin => 6,
                        3 if d < tmin => 6,
                        3 if d < self.desired => 4,
                        5 if d > self.desired => 4,
                        5 if d < tmin => 6,
                        3..=5 => self.inner,
                        _ if d >= self.retreat => 4,
                        n => n,
                    };
                    match self.inner {
                        // The 0.25 blend, then the class handler's aim at the row hold weight
                        // (0x84; 0x88 for a flyer): an effective 1 - 0.75 (1 - w) (SPEC-0038
                        // outer 3 inner 4).
                        4 => self.hold_anim(25, 1.0 - 0.75 * (1.0 - self.hold_turn()), v, a),
                        3 => self.walk(0, v.hero, a),
                        5 => self.walk(3, sub(v.hero, dir.map(|c| c * dmax)), a),
                        _ => self.walk(2, sub(v.hero, dir.map(|c| c * (tmax + 2.0))), a),
                    }
                }
            }
            4 => self.strafe(d, dir, v, rng, a),
            2 => self.sequencer(d, v, rng, a),
            9 => {
                if !v.sight {
                    let pt = self.search_goal(v.position, v.hero);
                    // Within 0.5: the counter up and outer 0 (re-entered next tick); farther: gait
                    // 2 to the goal, the counter reset while the goal lies on the enemy's navmesh
                    // (outer 9 stays), else up by one and outer 0. Above 120 the enemy leaves
                    // agro (R-0292, answered 2026-11-28: the on-mesh test of the goal, not a
                    // route to the hero).
                    let stay = if hdist(v.position, pt) < 0.5 {
                        self.counter += 1;
                        a.anim = Some(self.idle(false, v, rng));
                        false
                    } else {
                        self.walk(2, pt, a);
                        if v.goal_on_mesh {
                            self.counter = 0;
                            true
                        } else {
                            self.counter += 1;
                            false
                        }
                    };
                    if self.counter > 120 {
                        self.counter = 0;
                        self.set(0, v, rng, a);
                    } else if !stay {
                        self.outer = 0;
                    }
                } else {
                    self.outer = 0;
                    a.anim = Some(self.idle(false, v, rng));
                }
            }
            10 => self.reaction(v, a),
            5..=8 => self.defence(v, rng, a),
            12 => self.wait_in_line(v, rng, a),
            // Outer 11, confused (Behavior 44; SPEC-0029 Behavior 27.2 step 7): each tick a
            // random horizontal direction (x and z from [-1, 1), normalized) blended in at 0.05, before
            // the walking step's own turn, and animation 69; outer 0 once the status has ended. The sub-state
            // sets no goal: the walking step still runs toward the goal held when the confusion began, with
            // every gait playing 69, so the enemy keeps walking there and idles on arrival. The attack choice
            // has run as in any fight; touching the hero (the two radii plus 0.25) it runs a second time.
            11 => {
                // Every tick clears the grounded countdown: a Crokabek on the ground takes off at once.
                self.retarget = -1;
                if self.status(6) && hdist(v.position, v.hero) < v.radii + 0.25 {
                    self.choose(v, rng);
                    if self.outer != 11 {
                        return;
                    }
                }
                if self.status(6) {
                    let dir = unit([rng.frange(-1.0, 1.0), 0.0, rng.frange(-1.0, 1.0)]);
                    a.anim = Some(69);
                    if let Some(g) = self.walk_goal {
                        a.go = Some(Go::Toward(g));
                    }
                    a.face_first = Some(([v.position[0] + dir[0], v.position[1], v.position[2] + dir[2]], 0.05));
                } else {
                    self.enter(0, 0);
                    a.anim = Some(self.idle(false, v, rng));
                }
            }
            _ => {}
        }
        // The agro tail (Behavior 23).
        if self.state == 19 {
            if [1, 3, 4].contains(&self.outer) {
                self.route = v.route;
            }
            if [1, 3, 4].contains(&self.outer) && !self.route {
                if hdist(v.waypoint, v.hero) >= 15.0 {
                    self.leash += 1;
                } else {
                    self.leash = 0;
                }
            } else {
                self.leash = 0;
            }
            if self.leash > 180 {
                self.leash = 0;
                self.set(0, v, rng, a);
            }
        }
    }

    fn strafe(&mut self, d: f32, dir: Vec3, v: &View, rng: &mut Rng, a: &mut Act) {
        let (smin, smax) = self.p.strafe;
        if self.lock > 0 {
            self.lock -= 1;
        }
        if !self.route {
            self.inner = if hdist(v.position, v.waypoint) <= 1.0 { 10 } else { 7 };
        }
        let tests = |e: &mut Self| {
            if d > smax {
                e.inner = 7;
            } else if d < smin && e.lock < 1 {
                e.inner = 11;
            }
        };
        // The inner state's tests run first and the state they lead to acts in the same tick
        // (SPEC-0063 Vector A: "inner 0; request 21" on one tick), as in outers 1 and 3.
        match self.inner {
            7 => {
                if d < self.desired {
                    self.hold = 0;
                    self.inner = 10;
                }
            }
            8 | 9 => {
                self.hold -= 1;
                if self.hold < 1 {
                    self.inner = 10;
                }
                if v.blocked {
                    self.inner = 10;
                    self.lock = 120;
                }
                tests(self);
            }
            10 => {
                self.hold -= 1;
                if self.hold <= 0 {
                    let r = rng.range(1, 3);
                    self.inner = match r {
                        2 if self.lock < 1 => 8,
                        3 if self.lock < 1 => 9,
                        _ => 10,
                    };
                    self.hold = rng.range(60, 180);
                }
                tests(self);
            }
            _ => {
                if d > self.desired || v.blocked {
                    if v.blocked {
                        self.lock = 120;
                    }
                    self.hold = 0;
                    self.inner = 10;
                }
            }
        }
        match self.inner {
            7 => self.walk(0, v.hero, a),
            8 | 9 => {
                let side = unit([-dir[2], 0.0, dir[0]]);
                let s = if self.inner == 8 { -2.0 } else { 2.0 };
                let g = if self.inner == 8 { 6 } else { 5 };
                self.walk(g, along(v.position, side, s), a);
            }
            10 => self.hold_anim(31, self.hold_turn(), v, a),
            _ => self.walk(3, sub(v.hero, dir.map(|c| c * smax)), a),
        }
    }

    /// Behavior 44 hit reactions (outer 10).
    fn reaction(&mut self, v: &View, a: &mut Act) {
        let (first, second) = match self.react {
            0 => (57, None),
            5 => (127, None),
            6 => (152, None),
            7 => (76, Some(74)),
            2 => (60, Some(61)),
            3 => (62, Some(64)),
            _ => {
                self.outer = 0;
                return;
            }
        };
        if self.react_phase == 0 {
            let done = match self.react {
                // Kind 7 waits on 76 until the ground gap is at most 2.0 (not a speed test).
                7 => {
                    a.anim = Some(76);
                    v.gap <= 2.0
                }
                2 => {
                    a.anim = Some(60);
                    self.stun <= 0
                }
                _ => self.asked(first, v, a),
            };
            if !done {
                return;
            }
            self.react_phase = 1;
            self.through = None;
        }
        match second {
            Some(id) if (v.has)(id) => {
                if self.through(id, v, a) {
                    self.outer = 0;
                }
            }
            _ => self.outer = 0,
        }
    }

    /// State 2 of a missile slot: the spawn-pending flag and the spawn loop. True when the shot
    /// counter has reached the spawn count (go to state 3).
    fn missile_step(&mut self, k: usize, v: &View, a: &mut Act) -> bool {
        let active = v.spawn_bits & 0x20 != 0;
        if self.pending {
            if !active {
                self.pending = false;
            }
            return false;
        }
        if !active {
            return false;
        }
        let points = v.spawn_bits & 0x1F;
        let emit = if points == 0 { 0 } else { points.trailing_zeros() as usize };
        a.shot = Some(ShotRequest { slot: k, emit, counter: self.shots });
        self.shots += 1;
        if (self.shots as i32) < self.p.slots[k].spawn_count {
            self.pending = true;
            return false;
        }
        true
    }

    /// SPEC-0029 Behavior 23 from the strike state of a flag 0x08 slot. Choose: within the melee
    /// range, facing cosine above 0.5, touched flag clear (R-0278) and the path clear, the hero is seized and
    /// the follow-through clip C replaces B; otherwise recover through clip E with no contact.
    /// Strike: C plays until a frame with event bit 0x20 throws a held hero with
    /// normalize(15 facing + 8 up) x the throw speed and a take-hit of damage 0. The throw
    /// reports the blocked kind of result, so the sequencer goes to its blocked state 4: the
    /// slot's D clip replaces C, then state 5 skips the recovery clip and the end path runs
    /// (SPEC-0029 Behavior 23 state 4, correction pass; the Brute, Thug, Plant Monster and Swamp
    /// Tentacle end paths of SPEC-0064 and SPEC-0065).
    fn grab_step(&mut self, k: usize, d: f32, cos: f32, v: &View, a: &mut Act) {
        let s = self.p.slots[k];
        let (kc, ke) = (slot_anim(k, 2), slot_anim(k, 4));
        a.rate = Some(s.strike_speed);
        if self.grab == 1 {
            if cos > 0.5 && d < s.range {
                if !v.hero_stunned && v.grab_path {
                    a.grab = Some(Grab::Seize);
                    self.grab = 2;
                    self.through(kc, v, a);
                } else {
                    // The touched flag or the path test fails: he is put in base state 1, not held.
                    a.grab = Some(Grab::Refuse);
                    self.grab = 3;
                }
            } else {
                self.grab = 3;
            }
            return;
        }
        if self.grab == 2 {
            let done = self.through(kc, v, a);
            if v.hero_held {
                a.grab = Some(Grab::Hold);
            }
            if v.hero_held && v.spawn_bits & 0x20 != 0 {
                let aim = unit([15.0 * v.facing[0], 15.0 * v.facing[1] + 8.0, 15.0 * v.facing[2]]);
                a.grab = Some(Grab::Throw(aim.map(|c| c * s.throw_speed)));
                a.strike = Some(Strike { slot: k, damage: 0.0, knockback: 0.0, unblockable: true, force_blocked: false, blocked: false, looped: false });
                // The throw is a landed hit (SPEC-0038 Behavior 15): clip C goes on at rate 1.0 to its gate, then
                // the end path; no blocked clip, and the counter for a blocked strike does not open.
                self.grab = 4;
                self.seq = 3;
            } else if done {
                self.seq = 5;
            }
            return;
        }
        // The recover state requests E without a table test: a missing E plays clip 0 and the
        // strike state waits for its end (SPEC-0065 Swamp Tentacle slot 2 step 3: s + 65). The
        // sequencer is still in its state 2, which writes the strike speed.
        a.rate = Some(s.strike_speed);
        if self.asked(ke, v, a) {
            self.seq = 5;
        }
    }

    /// Behavior 13: the attack sequencer (outer 2).
    fn sequencer(&mut self, d: f32, v: &View, rng: &mut Rng, a: &mut Act) {
        // The sequencer sets the collidable word at the start of every call (what makes a ghost
        // row solid while it attacks; SPEC-0029 Behavior 33 step 1).
        self.sequencer_ran = true;
        self.body = true;
        let Some(k) = self.selected else {
            self.outer = 0;
            return;
        };
        let s = self.p.slots[k];
        let [ka, kb, kc, kd, ke] = std::array::from_fn(|n| slot_anim(k, n as u32));
        if s.orient && (1..=3).contains(&self.seq) {
            a.face = Some((v.hero, 1.0));
        }
        // SPEC-0038 state 2: a missile slot aims at the hero every tick whatever its orient flag,
        // at the row's aim turn weight (0x84; 0x88 for a flyer).
        else if s.kind == MISSILE && self.seq == 2 {
            a.face = Some((v.hero, self.hold_turn()));
        }
        let cos = dot(v.facing, hdir(v.position, v.hero));
        let strike = |e: &mut Self, a: &mut Act| -> Option<bool> {
            if v.contact && !e.hit {
                e.hit = true;
                let unblockable = s.flags & 0x01 != 0;
                let force_blocked = s.flags & 0x20 != 0;
                let blocked = force_blocked || (!unblockable && v.hero_blocks);
                a.strike = Some(Strike { slot: k, damage: s.damage, knockback: s.knockback, unblockable, force_blocked, blocked, looped: false });
                return Some(blocked);
            }
            None
        };
        let t = len(sub(v.position, self.start));
        match self.seq {
            0 => {
                let mut face_test = |e: &mut Self, a: &mut Act| {
                    if cos >= 0.95 {
                        e.seq = 1;
                    } else {
                        a.face = Some((v.hero, 0.1));
                        a.anim = Some(e.idle(false, v, rng));
                    }
                };
                if s.kind == MELEE && d > s.range {
                    self.walk(0, v.hero, a);
                    if !v.hero_on_mesh {
                        face_test(self, a);
                    }
                } else if v.hero_on_mesh {
                    self.seq = 1;
                } else {
                    face_test(self, a);
                }
            }
            1 => {
                a.rate = Some(s.wind_speed);
                if self.through(ka, v, a) {
                    if (v.has)(kb) {
                        self.through(kb, v, a);
                        self.seq = 2;
                    } else {
                        self.seq = 5;
                    }
                }
            }
            2 if s.flags & 0x08 != 0 && s.kind == MELEE => self.grab_step(k, d, cos, v, a),
            2 => {
                a.rate = Some(s.strike_speed);
                let done = self.through(kb, v, a);
                // The strike test sets the window word whenever the window is open.
                if v.spawn_bits & 0x1F != 0 {
                    self.window = true;
                }
                let struck = if s.kind == MELEE { strike(self, a) } else { None };
                if let Some(blocked) = struck {
                    self.seq = if blocked { 4 } else { 3 };
                } else if s.kind == MISSILE && self.missile_step(k, v, a) {
                    self.seq = 3;
                } else if done {
                    self.seq = 5;
                }
            }
            3 => {
                if (v.has)(kc) {
                    if self.through(kc, v, a) {
                        self.seq = 5;
                    }
                } else {
                    // Each separate open window of B allows one more strike: a closed window,
                    // or an open one on a frame with bit 0x20, clears the window word; an open
                    // window with the word clear goes back to state 2 with the hit list
                    // cleared and the word set (a B with three windows can hit three times).
                    let done = self.through(kb, v, a);
                    let open = v.spawn_bits & 0x1F != 0;
                    if done {
                        self.seq = 5;
                    } else if !open || v.spawn_bits & 0x20 != 0 {
                        self.window = false;
                    } else if !self.window && s.kind == MELEE {
                        self.hit = false;
                        self.window = true;
                        self.seq = 2;
                    }
                }
            }
            4 => {
                if self.through(kd, v, a) {
                    self.seq = 5;
                }
            }
            5 => {
                a.rate = Some(s.recover_speed);
                if s.flags & 0x08 != 0 || self.through(ke, v, a) {
                    self.end_path(k, rng);
                }
            }
            6 => {
                // Each tick of state 6 aims at the hero with the row turn weight (0x84), whatever
                // the orient flag says: the charge's only aim (SPEC-0038 Behavior 13).
                self.start = v.position;
                a.face = Some((v.hero, self.p.turn));
                a.rate = Some(s.wind_speed);
                if self.through(ka, v, a) {
                    if (v.has)(kb) {
                        // The strike word is stored from the tick the run clip is requested.
                        a.rate = Some(s.strike_speed);
                        self.through(kb, v, a);
                        self.seq = 7;
                        self.ticks = 0;
                    } else {
                        self.seq = 12;
                    }
                }
            }
            7 => {
                // The run ticks of a kind-0 or kind-1 charge clear the collidable word, so the
                // charger passes through a hero it misses; kinds 2 and 3 stay solid (SPEC-0065
                // Shared movement rules, item 10).
                if s.charge <= 1 {
                    self.body = false;
                }
                // The charge run plays B at the strike word (SPEC-0038 Behavior 13, play rate:
                // states 1, 2, 5, 6 and 7 store a slot word).
                a.rate = Some(s.strike_speed);
                self.ticks += 1;
                self.through(kb, v, a);
                let struck = if s.charge != 2 { strike(self, a) } else { None };
                if let Some(blocked) = struck {
                    self.seq = if blocked { 9 } else { 8 };
                } else if self.ticks > 100 && v.speed <= 0.001 {
                    self.seq = 12;
                } else {
                    let c = self.charge[k];
                    match s.charge {
                        2 if d <= s.range => self.seq = 8,
                        // Kind 3 keeps running only while the body is airborne: a ground gap
                        // of at most 0.1 ends it (SPEC-0038 Behavior 13, R-0252; not a speed).
                        3 if t >= c || d <= s.range || v.gap <= 0.1 => self.seq = 12,
                        3 => {}
                        _ if t >= c => self.seq = 12,
                        _ => {}
                    }
                }
            }
            8 => {
                let done = self.through(kc, v, a);
                match s.charge {
                    0 | 1 => {
                        if t >= self.charge[k] || v.blocked {
                            self.seq = 12;
                        }
                    }
                    2 => {
                        // The strike test runs once C plays (SPEC-0063 round 1, item 3): on the
                        // tick C is requested the run clip B still plays, and its frames strike
                        // nothing.
                        if v.clip.action == kc {
                            strike(self, a);
                        }
                        if done {
                            self.seq = 12;
                        }
                    }
                    _ => {
                        if done {
                            self.seq = 12;
                        }
                    }
                }
            }
            9 => {
                // The blocked charge, by the slot's blocked-charge kind.
                match s.blocked_charge {
                    0 => {
                        self.through(kd, v, a);
                        if t >= self.charge[k] {
                            self.seq = 12;
                        }
                    }
                    1 => {
                        if self.through(kd, v, a) {
                            self.seq = 12;
                        }
                    }
                    2 => {
                        self.stun = rng.frange(s.stun_min, s.stun_max) as i32;
                        self.stun_type = s.stun_type;
                        self.enter(10, 2);
                    }
                    _ => self.enter(10, 3),
                }
            }
            12 | 15 => {
                if self.through(ke, v, a) {
                    self.end_path(k, rng);
                }
            }
            13 => {
                if d > s.range {
                    self.walk(0, v.hero, a);
                } else {
                    self.seq = 14;
                    self.loop_count = 60;
                }
            }
            14 => {
                if (v.has)(kb) {
                    a.anim = Some(kb);
                }
                if self.loop_count == 0 {
                    // SPEC-0038 Behavior 15: the loop strike calls the take-hit directly, with
                    // no guard test, no hit list and no knockback. Its blocked flag is slot flag
                    // 0x20 (the Restless Spirit's 0x21 has it): the block reaction, with no shield
                    // block, so the full damage (SPEC-0038 state 14; SPEC-0065 drain hit rule).
                    let force_blocked = s.flags & 0x20 != 0;
                    a.strike = Some(Strike { slot: k, damage: s.damage, knockback: 0.0, unblockable: true, force_blocked, blocked: false, looped: true });
                    self.loop_count = rng.range(s.loop_min, s.loop_max);
                } else {
                    self.loop_count -= 1;
                }
                if d > s.loop_hold {
                    self.seq = 15;
                }
            }
            _ => self.end_path(k, rng),
        }
        // Chase stop (Behavior 48.6): within the two radii by the 3D distance (SPEC-0038
        // Behavior 48 item 6 and Behavior 51 item 10; SPEC-0065 Spirit Sword).
        if self.outer == 2 && self.seq <= 3 && len(sub(v.position, v.hero)) < v.radii {
            a.stop = true;
        }
    }
}

#[cfg(test)]
mod carry_tests {
    use super::*;

    /// SPEC-0040 Behavior 8c's placement example.
    #[test]
    fn the_carried_character_sits_off_the_attach_point() {
        let (rows, at) = carry_place([0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [10.0, 3.0, -4.0]);
        assert_eq!(rows, [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(at, [11.25, 3.0, -4.0]);
    }

    /// R-0198: a hero at (4, 3, 0) from an enemy at the origin is 4.0 away, straight ahead.
    #[test]
    fn the_facing_test_drops_the_height() {
        let (o, h) = ([0.0, 0.0, 0.0], [4.0, 3.0, 0.0]);
        assert_eq!(hdist(h, o), 4.0);
        assert_eq!(dot([1.0, 0.0, 0.0], hdir(o, h)), 1.0);
        assert_eq!(hdir(o, [0.0, 3.0, 0.0]), [0.0; 3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skeleton() -> Params {
        // SPEC-0038 test vectors: Dumb Skeleton, Awareness 65, band 3 to 5, chance 50 at 3 and 1
        // at 5; two melee slots with trigger band 0 to 10.
        let mut p = Params {
            approach: 1,
            hostile: true,
            display_default: true,
            awareness: 65,
            awareness_timer: 0.0,
            chance_near: 50.0,
            chance_far: 1.0,
            range_near: 3.0,
            range_far: 5.0,
            view_angle: 0.707,
            rush: (2.0, 6.0),
            attack_timer_min: 15.0,
            attack_timer_max: 30.0,
            disappear: 60,
            ..Params::default()
        };
        for s in &mut p.slots {
            s.kind = UNUSED;
        }
        p.slots[1] = Slot { kind: MELEE, trigger_max: 10.0, arc: 0.71, chance: 40.0, delay_min: 60.0, delay_max: 120.0, charge: -1, range: 3.0, damage: 6.0, ..Slot::default() };
        p.slots[0] = Slot { kind: MELEE, trigger_max: 10.0, arc: 0.92, chance: 60.0, delay_min: 30.0, delay_max: 240.0, charge: -1, range: 3.0, damage: 6.0, ..Slot::default() };
        p
    }

    fn view<'a>(hero: Vec3, has: &'a dyn Fn(u32) -> bool) -> View<'a> {
        View {
            position: [0.0; 3],
            facing: [1.0, 0.0, 0.0],
            hero,
            hero_facing: [-1.0, 0.0, 0.0],
            hero_attackable: true,
            paused: false,
            bands: (1.0, 0.5),
            sight: true,
            cloak: false,
            summons_alive: 0,
            route: true,
            hero_on_mesh: true,
            goal_on_mesh: true,
            waypoint: [0.0; 3],
            blocked: false,
            fresh_block: false,
            speed: 0.0,
            gap: 0.0,
            contact: false,
            hero_blocks: false,
            hero_held: false,
            hero_stunned: false,
            grab_path: true,
            hero_swing: None,
            hero_swinging: false,
            hero_recover: false,
            l1_held: false,
            missile_threat: false,
            missile_hits: 0,
            missile_last: false,
            hero_shot_live: false,
            candidates: &[],
            self_id: 0,
            wounded: false,
            sees: None,
            peers: &[],
            mesh_id: None,
            followed: None,
            spawn_bits: 0,
            radii: 2.0,
            clip: Clip::default(),
            has,
            waits: false,
            alarm_block: false,
            alarm_serial: 0,
            clear: true,
            items: &[],
            locate: None,
            mesh: None,
        }
    }

    #[test]
    fn the_lost_sight_search_goal_is_moved_back_toward_the_enemy() {
        // SPEC-0038 test vector (Search after lost sight; R-0292): approach 4, strafe minimum
        // 3.0, last-seen point and hero at the origin; the enemy at x = 8 aims at (3, 0, 0),
        // and so does an enemy at x = 1 (it flies away from the hero to the goal).
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.approach = 4;
        p.strafe = (3.0, 6.0);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.last_seen = [0.0; 3];
        assert_eq!(e.search_goal([8.0, 0.0, 0.0], [0.0; 3]), [3.0, 0.0, 0.0]);
        assert_eq!(e.search_goal([1.0, 0.0, 0.0], [0.0; 3]), [3.0, 0.0, 0.0]);
        e.p.approach = 1;
        assert_eq!(e.search_goal([8.0, 0.0, 0.0], [0.0; 3]), [0.0; 3], "other approaches use the point itself");
    }

    #[test]
    fn the_missile_block_guards_and_turns_toward_the_shots() {
        // SPEC-0038 Missile defence, outer 8: base state 20 (a guarding target for the shot),
        // the block 56 and a turn toward each live shot; the defence exit once none is live.
        let has = |_| true;
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.defence = Defence { hold: 30, missile: (0.0, 101.0), exit: (5.0, 5.0), ..Defence::default() };
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.outer = 1;
        let mut v = view([10.0, 0.0, 0.0], &has);
        (v.missile_threat, v.missile_hits, v.missile_last, v.hero_shot_live) = (true, 1, true, true);
        let mut a = e.tick(&v, &mut rng);
        if e.outer == 8 && a.face_shots.is_none() {
            a = e.tick(&v, &mut rng);
        }
        assert_eq!(e.outer, 8, "a missile block chance above every roll blocks");
        assert!(e.blocking, "the block is base state 20");
        assert_eq!(a.anim, Some(56));
        assert_eq!(a.face_shots, Some(e.p.turn));
        (v.missile_threat, v.missile_hits, v.missile_last, v.hero_shot_live) = (false, 0, false, false);
        e.tick(&v, &mut rng);
        assert_eq!(e.outer, 0, "no live shot: the defence exit");
        assert!(!e.blocking);
    }

    #[test]
    fn melee_defence_blocks_or_dodges_once_per_swing() {
        let has = |_| true;
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.defence = Defence { hold: 30, block: [100.0, 100.0, 100.0], dodge: [0.0; 3], exit: (5.0, 5.0), ..Defence::default() };
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.outer = 1;
        // The hero 4 units away, facing the enemy (dot 1 with the negated offset).
        let mut v = view([4.0, 0.0, 0.0], &has);
        v.hero_swing = Some(1);
        e.tick(&v, &mut rng);
        assert_eq!(e.outer, 7, "a 100 percent block chance blocks");
        assert!(e.blocking);
        v.hero_swing = None;
        e.tick(&v, &mut rng);
        assert_eq!(e.outer, 0, "the swing over: the defence exit");
        assert!(!e.blocking);
        // Out of the arc (the hero facing away) or beyond 8.0 units: nothing.
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.outer = 1;
        let mut v = view([4.0, 0.0, 0.0], &has);
        v.hero_facing = [1.0, 0.0, 0.0];
        v.hero_swing = Some(0);
        e.tick(&v, &mut rng);
        assert_ne!(e.outer, 7);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.outer = 1;
        let mut v = view([8.0, 0.0, 0.0], &has);
        v.hero_swing = Some(0);
        e.tick(&v, &mut rng);
        assert_ne!(e.outer, 7, "8.0 is not within the reach");
    }

    #[test]
    fn a_swing_begun_while_the_defence_is_barred_is_judged_afterwards() {
        // SPEC-0038 Behavior 44 Melee defence, the latch (user report 242).
        let has = |_| true;
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.defence = Defence { hold: 30, block: [100.0; 3], exit: (5.0, 5.0), ..Defence::default() };
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        (e.state, e.outer, e.seq) = (19, 2, 3);
        let mut v = view([4.0, 0.0, 0.0], &has);
        v.hero_swing = Some(0);
        e.defend(&v, &mut rng);
        assert_eq!((e.outer, e.swing_latch), (2, false), "barred mid-attack: nothing is judged or latched");
        e.outer = 1;
        e.defend(&v, &mut rng);
        assert_eq!((e.outer, e.swing_latch), (7, true), "the same swing is judged once he is free");
        // A swing that ends and one that begins while the check is barred count as one.
        (e.outer, e.seq, e.defence_hold) = (2, 3, 0);
        v.hero_swing = None;
        e.defend(&v, &mut rng);
        v.hero_swing = Some(0);
        e.outer = 1;
        e.defend(&v, &mut rng);
        assert_eq!(e.outer, 1);
    }

    #[test]
    fn a_dodge_without_a_clip_plays_clip_0_to_its_end() {
        // The Death Knight (Can Fly 2) lacks 138, 139 and 140 (SPEC-0065 rule 4; user report 242).
        let has = |id: u32| !matches!(id, 53..=55 | 138..=140);
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.can_fly = 2;
        p.defence = Defence { hold: 30, dodge: [101.0; 3], exit: (5.0, 5.0), ..Defence::default() };
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        (e.state, e.outer, e.recovery) = (19, 1, 1000);
        let mut v = view([4.0, 0.0, 0.0], &has);
        v.hero_swing = Some(0);
        assert_eq!((e.tick(&v, &mut rng).anim, e.outer), (Some(140), 5));
        v.hero_swing = None;
        v.clip = Clip { action: 140, progress: 0.5, finished: false };
        for _ in 0..77 {
            e.tick(&v, &mut rng);
            assert_eq!(e.outer, 5);
        }
        v.clip.progress = 1.0;
        e.tick(&v, &mut rng);
        assert_eq!(e.outer, 0);
        // An attack phase without a clip is still skipped.
        let mut a = Act::default();
        assert!(e.through(55, &v, &mut a) && a.anim.is_none());
    }

    #[test]
    fn can_fly_2_keeps_some_ground_ids_and_drifts_after_a_charge() {
        // SPEC-0038 Behaviors 8, 13 (Flyers) and 44.
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        (p.can_fly, p.fly_idle, p.fly_agro) = (2, 2.0, 6.0);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        assert_eq!([0, 115, 22, 31, 25, 21, 55].map(|id| e.shown(id)), [0, 115, 22, 31, 156, 101, 140]);
        e.state = 19;
        assert_eq!([0, 1, 22].map(|id| e.shown(id)), [141, 141, 22]);
        let step = |e: &mut Enemy, id: u32| {
            let mut a = Act { anim: Some(id), ..Act::default() };
            e.fly_step(&mut a);
            a.fly
        };
        // Outside the charge states only a gait clip moves him.
        assert_eq!((step(&mut e, 22), step(&mut e, 21)), (None, Some([0.0, 0.0, 0.2])));
        // After one (the word stays 12): forward on every other clip; the back-off keeps its axis,
        // a missing missile dodge (138) does not stop it, and the ground ids 53 and 54 do.
        (e.seq, e.outer) = (12, 1);
        assert_eq!([22, 23, 140, 53].map(|id| step(&mut e, id)), [Some([0.0, 0.0, 0.2]), Some([0.0, 0.0, -0.2]), Some([0.0, 0.0, 0.2]), Some([0.0, 0.0, 0.2])]);
        // A Can Fly 1 row only during the attack itself, and not in its dodge.
        e.p.can_fly = 1;
        assert_eq!(step(&mut e, 22), None);
        e.outer = 2;
        assert_eq!((step(&mut e, 44), step(&mut e, 53)), (Some([0.0, 0.0, 0.2]), None));
        assert_eq!([0, 115, 22, 31].map(|id| e.shown(id)), [141, 142, 155, 132]);
    }

    #[test]
    fn slot_entries() {
        // SPEC-0029 Behavior 2: the setter's 6th value is mode 6's clip, the 7th mode 5's.
        let knight = [3, 3, 3, -1, -1, 5, 4];
        assert_eq!([0, 3, 5, 6].map(|m| slot_entry(&knight, m)), [Some(3), None, Some(4), Some(5)]);
        let ixi = [9, 10, 30, 14, 15, 17, 16];
        assert_eq!([1, 5, 6, 9].map(|m| slot_entry(&ixi, m)), [Some(10), Some(16), Some(17), None]);
    }

    #[test]
    fn swing_classes() {
        assert_eq!(swing_class(0, 5), Some(0));
        assert_eq!(swing_class(0, 9), Some(1));
        assert_eq!(swing_class(0, 12), Some(2));
        assert_eq!(swing_class(0, 10), None, "Tor's power step never draws a defence");
        assert_eq!(swing_class(1, 10), Some(0));
        assert_eq!(swing_class(1, 4), Some(2));
        assert_eq!(swing_class(1, 9), None);
    }

    #[test]
    fn status_vectors() {
        // SPEC-0029 Behavior 27 test vectors.
        let has = |_| true;
        let mut rng = Rng::seeded(1);
        let mut run = |t: i32, code: i32, s: i32, amt: i32, per: i32| {
            let mut p = skeleton();
            p.element = t;
            let mut e = Enemy::new(p, Spawn::default(), &mut rng);
            let applied = e.apply_status(code, s, amt, per);
            let mut total = 0;
            for _ in 0..if s == -1 { 7300 } else { s.max(0) * 60 + 5 } {
                let a = e.tick(&view([50.0, 0.0, 0.0], &has), &mut rng);
                total += a.status_hits.iter().flatten().sum::<i32>();
            }
            (applied, total)
        };
        // Tor's Leaf: 34 s, 5 HP every 4 s: 8 hits, 40 HP; nothing on T = 2.
        assert_eq!(run(0, 2, 34, 5, 4), (true, 40));
        assert_eq!(run(2, 2, 34, 5, 4), (false, 0));
        // Fire 12 s, 5 HP every 2 s: 25 HP. The default poison: 2 HP every 4 s for 120 s.
        assert_eq!(run(0, 7, 12, 5, 2), (true, 25));
        assert_eq!(run(0, 2, -1, -1, -1), (true, 2 * 29));
        // Duration 0: the timer is set to 0 and nothing is active.
        assert_eq!(run(0, 7, 0, 5, 2), (true, 0));
        // Stun: nothing on T = 4; otherwise state 4 at once, timer 300, then back to agro.
        let mut p = skeleton();
        p.element = 4;
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        assert!(!e.apply_status(0, -1, -1, -1));
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        assert!(e.apply_status(0, -1, -1, -1));
        assert_eq!((e.state, e.statuses.timers[0]), (4, 300));
        let a = e.tick(&view([50.0, 0.0, 0.0], &has), &mut rng);
        assert_eq!((e.state, a.rate), (4, Some(0.0)));
        for _ in 0..300 {
            e.tick(&view([50.0, 0.0, 0.0], &has), &mut rng);
        }
        assert_eq!(e.state, 19);
        // Outgoing scales.
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        e.apply_status(1, -1, -1, -1);
        e.apply_status(4, -1, -1, -1);
        assert_eq!((e.shot_scale(), e.strike_scale()), (0.75, 0.75));
    }

    #[test]
    fn band_factor_lookup() {
        let f1 = [0.75, 1.5, 1.75, 0.5, 0.3, 0.5, 0.7];
        let f2 = [0.25, 0.75, 0.9, 0.3, 0.0, 0.0, 0.0];
        assert_eq!(band_factors(4, &f1, &f2), (1.75, 0.9));
        assert_eq!(band_factors(7, &f1, &f2), (1.0, 0.5));
        assert_eq!(band_factors(1, &f1, &f2), (0.7, 0.0));
    }

    #[test]
    fn notice_band_and_chance() {
        let has = |_| true;
        let mut rng = Rng::seeded(1);
        let mut e = Enemy::new(skeleton(), Spawn { default_state: 5, ..Spawn::default() }, &mut rng);
        e.awareness = 0;
        // Closer than the near edge: noticed whenever roll A passes (65 of 100).
        let close = (0..2000).filter(|_| e.notice(&view([2.0, 0.0, 0.0], &has), &mut rng)).count();
        assert!((1150..1450).contains(&close), "{close}");
        // Beyond the far edge: never; in hero action state 1 (F1 0.7) 4 units is beyond 3.5.
        assert!((0..500).all(|_| !e.notice(&view([5.5, 0.0, 0.0], &has), &mut rng)));
        let mut v = view([4.0, 0.0, 0.0], &has);
        v.bands = (0.7, 0.0);
        assert!((0..500).all(|_| !e.notice(&v, &mut rng)));
        // Only the countdown's zero tick can notice.
        e.awareness = 3;
        assert!((0..500).all(|_| !e.notice(&view([2.0, 0.0, 0.0], &has), &mut rng)));
    }

    #[test]
    fn hit_sends_to_agro_doubled_then_attacks() {
        let has = |id: u32| id != 22;
        let mut rng = Rng::seeded(7);
        let mut e = Enemy::new(skeleton(), Spawn { default_state: 5, ..Spawn::default() }, &mut rng);
        assert_eq!(e.state, 0);
        let (dmg, _) = e.take_hit(6, [2.5, 0.0, 0.0], &mut rng);
        assert_eq!((dmg, e.state, e.outer, e.react), (12, 19, 10, 0));
        let (dmg, _) = e.take_hit(6, [2.5, 0.0, 0.0], &mut rng);
        assert_eq!(dmg, 6, "the next hit in state 19 is not doubled");
        // Finish the reaction clip 57: outer 0, then rush set-up.
        let mut v = view([2.5, 0.0, 0.0], &has);
        v.clip = Clip { action: 57, progress: 0.5, finished: false };
        e.tick(&v, &mut rng);
        e.tick(&v, &mut rng);
        v.clip = Clip { action: 57, progress: 1.0, finished: true };
        e.tick(&v, &mut rng);
        assert_eq!(e.outer, 0);
        e.tick(&v, &mut rng);
        assert_eq!((e.outer, e.inner), (1, 1));
        // Within the band, facing the hero: a slot is eventually chosen and the sequencer runs.
        let mut chosen = false;
        for _ in 0..400 {
            e.tick(&v, &mut rng);
            if e.outer == 2 {
                chosen = true;
                break;
            }
        }
        assert!(chosen);
        assert_eq!(e.seq, 1, "within range on the mesh: wind-up at once");
    }

    #[test]
    fn stored_word_replaces_status_factors() {
        // SPEC-0005 Playback 1b test vector 2: slowed while walking, 0.5; entering a wind-up
        // whose stored word is 1.0, the word replaces the factor.
        let mut rng = Rng::seeded(2);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        e.statuses.timers[3] = 600;
        let mut walk = Act { go: Some(Go::Toward([5.0, 0.0, 0.0])), ..Act::default() };
        e.apply_status_rate(&mut walk);
        assert_eq!(walk.rate, Some(0.5));
        let mut wind = Act { rate: Some(1.0), go: Some(Go::Toward([5.0, 0.0, 0.0])), ..Act::default() };
        e.apply_status_rate(&mut wind);
        assert_eq!(wind.rate, Some(1.0));
    }

    #[test]
    fn state_9_follows_its_target() {
        let mut r = Rng::seeded(1);
        let mut p = Params::default();
        p.display_default = true;
        let mut e = Enemy::new(p, Spawn { default_state: 9, emerge_distance: 5.0, ..Spawn::default() }, &mut r);
        e.state = 9;
        let has = |id: u32| id == 11 || id == 21;
        let mut v = view([500.0, 0.0, 0.0], &has);
        v.followed = Some(([20.0, 0.0, 0.0], 0));
        let mut a = Act::default();
        e.follow_step(&v, &mut r, &mut a);
        assert_eq!((a.anim, a.go), (Some(11), Some(Go::Toward([20.0, 0.0, 0.0]))));
        // A target at fast run: class 2's id.
        v.followed = Some(([20.0, 0.0, 0.0], 2));
        let mut a = Act::default();
        e.follow_step(&v, &mut r, &mut a);
        assert_eq!(a.anim, Some(21));
        // Inside the stay distance: no walk.
        v.followed = Some(([4.0, 0.0, 0.0], 0));
        let mut a = Act::default();
        e.follow_step(&v, &mut r, &mut a);
        assert_eq!(a.go, None);
        // The keep-close flag (+0xC4 = 1) with stay distance 10.0: from 6.0 on it walks; nearer,
        // animation 34 until it passes 0.99, then 60 ticks of nothing and a forced replay.
        let mut spawn = Spawn { default_state: 9, emerge_distance: 10.0, ..Spawn::default() };
        spawn.words[3] = 1;
        let mut e = Enemy::new(Params::default(), spawn, &mut r);
        e.state = 9;
        v.followed = Some(([8.0, 0.0, 0.0], 0));
        v.position = [0.0; 3];
        let mut a = Act::default();
        e.follow_step(&v, &mut r, &mut a);
        assert_eq!((a.anim, a.go), (Some(11), Some(Go::Toward([8.0, 0.0, 0.0]))));
        v.followed = Some(([3.0, 0.0, 0.0], 0));
        let mut a = Act::default();
        e.follow_step(&v, &mut r, &mut a);
        assert_eq!((a.anim, a.go), (Some(34), None));
        v.clip = Clip { action: 34, progress: 1.0, finished: true };
        e.follow_step(&v, &mut r, &mut Act::default());
        for _ in 0..59 {
            let mut a = Act::default();
            e.follow_step(&v, &mut r, &mut a);
            assert_eq!(a.anim, None);
        }
        let mut a = Act::default();
        e.follow_step(&v, &mut r, &mut a);
        assert_eq!((a.anim, a.force), (Some(34), true));
    }

    #[test]
    fn agro_idle_pick_is_one() {
        // SPEC-0038 Behavior 8 step 1: in agro the idle pick is 1 with no fidget.
        let mut r = Rng::seeded(3);
        let mut e = Enemy::new(Params::default(), Spawn::default(), &mut r);
        let has = |_: u32| true;
        let v = view([5.0, 0.0, 0.0], &has);
        e.state = 19;
        for _ in 0..700 {
            assert_eq!(e.idle(false, &v, &mut r), 1);
        }
        e.state = 0;
        assert_eq!(e.idle(false, &v, &mut r), 0);
    }

    #[test]
    fn group_alarm_wakes_a_hidden_enemy_with_the_stinger() {
        let mut r = Rng::seeded(1);
        let has = |id: u32| id == 10;
        let mut v = view([500.0, 0.0, 0.0], &has);
        v.alarm_serial = 1;
        for (cue, sting) in [(0u32, true), (1, false)] {
            let mut words = [0u32; 8];
            words[3] = cue;
            let mut e = Enemy::new(Params::default(), Spawn { default_state: 8, alarm: Some(1), words, ..Spawn::default() }, &mut r);
            e.state = 8;
            let mut a = Act::default();
            e.alarm_check(&v, &mut r, &mut a);
            assert_eq!(a.sting, sting);
        }
    }

    #[test]
    fn unflagged_enemy_starts_a_chat_with_a_flagged_peer() {
        // SPEC-0038 Behavior 10: the scan runs whatever the initiator's own flag says; its own
        // pair distance (here 0) adds to the peer's 20.
        let mut p = Params::default();
        p.chat_words = Social { pair: 0.0, talk: (0.0, 0.0), quiet: (0.0, 0.0) };
        let mut r = Rng::seeded(2);
        let mut e = Enemy::new(p, Spawn { default_state: 7, ..Spawn::default() }, &mut r);
        e.state = 7;
        let has = |_: u32| true;
        let mut v = view([500.0, 0.0, 0.0], &has);
        v.self_id = 1;
        let list = [Peer { id: 2, position: [15.0, 0.0, 0.0], state: 5, quiet: 0, pair: 20.0, mesh: None }];
        v.peers = &list;
        let mut a = Act::default();
        e.socialize(&v, &mut a);
        assert_eq!((a.chat, e.state), (Some(2), 3));
    }

    #[test]
    fn socialize_pairs_walks_chats_and_returns() {
        let mut p = Params::default();
        p.social = Some(Social { pair: 20.0, talk: (120.0, 121.0), quiet: (420.0, 421.0) });
        p.display_default = true;
        let mut r = Rng::seeded(1);
        let mut e = Enemy::new(p, Spawn { default_state: 7, ..Spawn::default() }, &mut r);
        e.state = 7;
        let has = |id: u32| id == 14 || (111..=114).contains(&id);
        let mut v = view([500.0, 0.0, 0.0], &has);
        v.self_id = 1;
        // A peer already chatting, one too far, one on another mesh: no pair; the
        // zero quiet countdown goes negative and keeps scanning.
        let at = |id, x: f32, state, mesh| Peer { id, position: [x, 0.0, 0.0], state, quiet: 0, pair: 20.0, mesh };
        let none = [at(2, 10.0, 3, None), at(4, 41.0, 5, None), at(5, 10.0, 5, Some(1))];
        v.peers = &none;
        let mut a = Act::default();
        e.socialize(&v, &mut a);
        assert_eq!((a.chat, e.state), (None, 7));
        assert!(e.quiet < 1);
        // A peer within the sum of the pair distances (40): both are in state 3.
        let list = [at(2, 30.0, 5, None)];
        v.peers = &list;
        let mut a = Act::default();
        e.socialize(&v, &mut a);
        assert_eq!((a.chat, e.state), (Some(2), 3));
        // Far: it walks. The notice ranges are halved meanwhile.
        let list = [at(2, 30.0, 3, None)];
        v.peers = &list;
        let mut a = Act::default();
        e.chat_step(&v, &mut r, &mut a);
        assert_eq!((a.anim, a.go), (Some(2), Some(Go::Toward([30.0, 0.0, 0.0]))));
        // Within 6.0: it faces its partner and plays a chat clip for the talk time, then returns.
        let list = [at(2, 5.0, 3, None)];
        v.peers = &list;
        let mut clips = Vec::new();
        for _ in 0..120 {
            let mut a = Act::default();
            e.chat_step(&v, &mut r, &mut a);
            // The chat turn is at the row's aim turn weight (SPEC-0038 Behavior 10).
            assert_eq!(a.face, Some(([5.0, 0.0, 0.0], e.hold_turn())));
            clips.push(a.anim.unwrap());
        }
        assert!(clips.iter().all(|&c| c == clips[0] && has(c)));
        let mut a = Act::default();
        e.chat_step(&v, &mut r, &mut a);
        assert_eq!((e.state, e.chat_with, e.talk), (0, None, 120));
        // Both countdowns are drawn when the chat ends, and the partner search runs both down.
        assert_eq!(e.quiet, 420);
        let mut a = Act::default();
        v.peers = &none;
        e.socialize(&v, &mut a);
        assert_eq!((e.quiet, e.talk), (419, 119));
    }

    /// R-0199: row 212's bolt fires on the spawn bit; the flag word's 0x80 plays no part.
    #[test]
    fn a_missile_with_flag_0x80_fires_on_the_spawn_bit() {
        let mut p = Params::default();
        p.slots[0].kind = MISSILE;
        p.slots[0].flags = 0x80;
        p.slots[0].spawn_count = 1;
        let mut r = Rng::seeded(1);
        let mut e = Enemy::new(p, Spawn::default(), &mut r);
        let has = |_: u32| true;
        let mut v = view([0.0; 3], &has);
        v.spawn_bits = 0x02;
        let mut a = Act::default();
        assert!(!e.missile_step(0, &v, &mut a) && a.shot.is_none());
        v.spawn_bits = 0x20;
        let mut a = Act::default();
        assert!(e.missile_step(0, &v, &mut a) && a.shot.is_some());
    }

    #[test]
    fn map_search_casts_at_a_candidate() {
        let mut p = Params::default();
        p.attack_timer_min = 30.0;
        p.attack_timer_max = 30.0;
        p.map_search = Some(MapSearch { distance: 120.0, chance: 101.0, timer: (120, 120), kind: 2, greedy: 0.0 });
        let mut r = Rng::seeded(1);
        let mut e = Enemy::new(p, Spawn::default(), &mut r);
        e.state = 5;
        let sees = |_: Vec3| true;
        let has = |id: u32| id == 137;
        let corpse = Candidate { id: 7, position: [10.0, 0.0, 0.0], strength: false, wounded: true, filter: true, reanimating: true };
        let living = Candidate { id: 8, position: [5.0, 0.0, 0.0], strength: false, wounded: true, filter: true, reanimating: false };
        let list = [living, corpse];
        let mut v = view([100.0, 0.0, 0.0], &has);
        v.self_id = 1;
        v.candidates = &list;
        v.sees = Some(&sees);
        // Type 2 picks only the corpse.
        e.map_search(&v, &mut r);
        assert_eq!((e.state, e.cast_target), (18, Some(7)));
        assert_eq!(e.map_cooldown, 120);
        // The clip requested, then the release frame fires once and the end goes to agro.
        let mut a = Act::default();
        e.cast_step(&v, &mut r, &mut a);
        assert_eq!(a.anim, Some(137));
        v.clip = Clip { action: 137, progress: 0.5, ..v.clip };
        v.spawn_bits = 0x20;
        let mut a = Act::default();
        e.cast_step(&v, &mut r, &mut a);
        assert_eq!(a.cast, Some((7, 0)));
        let mut a = Act::default();
        e.cast_step(&v, &mut r, &mut a);
        assert_eq!(a.cast, None);
        v.clip = Clip { action: 137, progress: 0.995, ..v.clip };
        let mut a = Act::default();
        e.cast_step(&v, &mut r, &mut a);
        // The recovery that was drawn is cleared again: it may attack on the next tick.
        assert_eq!((e.state, e.recovery), (19, 0));
        // The contact: a corpse's countdown becomes -1.
        let mut c = Enemy::new(Params::default(), Spawn::default(), &mut r);
        c.state = 16;
        c.reanim = 500;
        assert!(c.reanimating());
        c.raise();
        assert_eq!(c.reanim, -1);
        // No candidate in reach: nothing.
        let mut e = Enemy::new(Params { map_search: Some(MapSearch { distance: 2.0, chance: 101.0, timer: (1, 1), kind: 2, greedy: 0.0 }), ..Params::default() }, Spawn::default(), &mut r);
        e.state = 5;
        e.map_search(&v, &mut r);
        assert_eq!(e.state, 5);
    }

    #[test]
    fn map_search_fetches_coins() {
        // SPEC-0038 Behaviors 9 and 39 (the Rogue's type 1, greedy range 10): a coin and the
        // hero farther than 10 send the enemy to state 17; it runs to the coin, consumes it on
        // arrival within 1.0 and resets to its default state; the hero coming within 10 sends
        // it to agro.
        let has = |_: u32| true;
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.map_search = Some(MapSearch { distance: 0.0, chance: 101.0, timer: (15, 120), kind: 1, greedy: 10.0 });
        let items = [(4usize, 137u16, [6.0, 0.0, 0.0], true), (2, 200, [1.0, 0.0, 0.0], true)];
        let mut v = view([-20.0, 0.0, 0.0], &has);
        v.items = &items;
        let mut e = Enemy::new(p, Spawn { default_state: 8, home: [0.0; 3], ..Spawn::default() }, &mut rng);
        e.state = 8;
        let a = e.tick(&v, &mut rng);
        assert_eq!((e.state, e.map_target), (17, Some(4)));
        assert_eq!(a.go, Some(Go::Toward([6.0, 0.0, 0.0])));
        v.position = [5.5, 0.0, 0.0];
        let a = e.tick(&v, &mut rng);
        assert_eq!((a.consume, e.state, e.map_target), (Some(4), 0, None));
        // The hero within the greedy range: no search, and a fetch turns to agro at once with
        // the target kept (corrected 2026-11-09).
        v.position = [0.0; 3];
        v.hero = [-8.0, 0.0, 0.0];
        let mut e = Enemy::new(p, Spawn { default_state: 8, home: [0.0; 3], ..Spawn::default() }, &mut rng);
        e.state = 8;
        e.tick(&v, &mut rng);
        assert_ne!(e.state, 17);
        e.state = 17;
        e.map_target = Some(4);
        let a = e.tick(&v, &mut rng);
        assert_eq!((a.consume, e.map_target, e.state), (None, Some(4), 19));
    }

    #[test]
    fn distance_hide_gate_and_retreat() {
        let has = |_: u32| true;
        let mut rng = Rng::seeded(5);
        let mut p = skeleton();
        for s in &mut p.slots {
            s.kind = UNUSED;
        }
        (p.distance_hide, p.hide_distance, p.hide_chance) = (true, 5.0, 30.0);
        let fresh = |rng: &mut Rng| {
            let mut e = Enemy::new(p.clone(), Spawn { home: [-10.0, 0.0, 0.0], ..Spawn::default() }, rng);
            (e.state, e.outer) = (19, 1);
            e
        };
        // d = 4: never.
        let v = view([4.0, 0.0, 0.0], &has);
        let mut e = fresh(&mut rng);
        for _ in 0..200 {
            e.outer = 1;
            e.agro(&v, &mut rng, &mut Act::default());
        }
        assert_eq!(e.state, 19);
        // d = 8: state 14 within a few ticks; the same row in outer 4 never.
        let v = view([8.0, 0.0, 0.0], &has);
        let mut e = fresh(&mut rng);
        e.outer = 4;
        e.agro(&v, &mut rng, &mut Act::default());
        assert_eq!(e.state, 19);
        let mut e = fresh(&mut rng);
        let n = (0..200).take_while(|_| {
            e.outer = 1;
            e.agro(&v, &mut rng, &mut Act::default());
            e.state != 14
        }).count();
        assert!(n < 200 && e.state == 14 && e.hide_phase == 0);
        // Phase 1 walks hidden with 125: toward the hero while he is on its navmesh, home
        // otherwise (G-024); within 3.0 of home with no route it hides there.
        e.hide_phase = 1;
        let mut v = view([8.0, 0.0, 0.0], &has);
        v.clip.action = 125;
        let mut a = Act::default();
        e.retreat_step(&v, &mut rng, &mut a);
        assert_eq!((a.anim, a.go), (Some(125), Some(Go::Toward([8.0, 0.0, 0.0]))));
        v.hero_on_mesh = false;
        let mut a = Act::default();
        e.retreat_step(&v, &mut rng, &mut a);
        assert_eq!((a.anim, a.go), (Some(125), Some(Go::Toward([-10.0, 0.0, 0.0]))));
        v.position = [-8.0, 0.0, 0.0];
        v.route = false;
        let mut a = Act::default();
        e.retreat_step(&v, &mut rng, &mut a);
        assert_eq!((e.state, a.snap), (8, Some([-10.0, 0.0, 0.0])));
    }

    #[test]
    fn waiting_enemies_stand_off_then_rejoin() {
        let has = |_: u32| true;
        let mut rng = Rng::seeded(9);
        let mut p = skeleton();
        p.standoff = 10.0;
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        (e.state, e.outer) = (19, 1);
        let mut v = view([2.5, 0.0, 0.0], &has);
        v.waits = true;
        // A chosen attack is held back: outer 12 with a stand-off point within R/2 of the hero.
        for _ in 0..400 {
            e.choose(&v, &mut rng);
            if e.outer == 12 {
                break;
            }
        }
        assert_eq!(e.outer, 12);
        let q = e.line_point;
        assert!((q[0] - 2.5).abs() <= 5.0 && q[2].abs() <= 5.0);
        // Walking there; once no longer held, outer 0 again.
        let mut a = Act::default();
        e.wait_in_line(&v, &mut rng, &mut a);
        assert_eq!(e.outer, 12);
        v.waits = false;
        e.wait_in_line(&v, &mut rng, &mut Act::default());
        assert_eq!(e.outer, 0);
        // Approach-3 enemies are never held back.
        let mut e = Enemy::new(e.p.clone(), Spawn::default(), &mut rng);
        e.p.approach = 3;
        v.waits = true;
        e.start_sequencer(0, &v, &mut rng);
        assert_eq!((e.outer, e.seq), (2, 0));
    }

    #[test]
    fn confusion_wanders_then_recovers() {
        let has = |_: u32| true;
        let mut rng = Rng::seeded(11);
        let mut p = skeleton();
        for s in &mut p.slots {
            s.kind = UNUSED;
        }
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        (e.state, e.outer) = (19, 1);
        e.walk_goal = Some([5.0, 0.0, 5.0]);
        assert!(e.apply_status(6, 1, -1, -1));
        let v = view([8.0, 0.0, 0.0], &has);
        let a = e.tick(&v, &mut rng);
        assert_eq!((e.outer, a.anim), (11, Some(69)));
        assert!(a.face_first.is_some_and(|(_, w)| w == 0.05) && a.face.is_none());
        // It keeps walking to the goal it held, not to the hero.
        let a = e.tick(&v, &mut rng);
        assert_eq!(a.go, Some(Go::Toward([5.0, 0.0, 5.0])));
        for _ in 0..70 {
            e.tick(&v, &mut rng);
        }
        assert_ne!(e.outer, 11, "back to outer 0 and on once the status ends");
    }

    #[test]
    fn reanimating_skeleton_lies_then_rises() {
        let has = |_: u32| true;
        let mut rng = Rng::seeded(12);
        let mut p = skeleton();
        p.reanimate = Some((10, 10));
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.die(&mut rng);
        assert!(!e.dead && e.lying() && e.is_dead() && e.reanim == 10);
        // A second death while lying does not restart the countdown.
        e.reanim = 4;
        e.die(&mut rng);
        assert_eq!(e.reanim, 4);
        let mut v = view([3.0, 0.0, 0.0], &has);
        for _ in 0..5 {
            assert_eq!(e.tick(&v, &mut rng).anim, Some(58));
        }
        assert!(!e.is_dead() && e.lying(), "countdown over: rising, no longer dead");
        // The area not clear (the hero within 5.0): it keeps lying.
        v.clear = false;
        assert_eq!(e.tick(&v, &mut rng).anim, Some(58));
        v.clear = true;
        assert_eq!(e.tick(&v, &mut rng).anim, Some(85));
        v.clip = Clip { action: 85, progress: 1.0, finished: true };
        let a = e.tick(&v, &mut rng);
        assert!(a.heal && e.state == 19);
    }

    #[test]
    fn alarm_groups() {
        let has = |_: u32| true;
        let mut rng = Rng::seeded(13);
        // Entering agro flags a broadcast for a group member only.
        let mut e = Enemy::new(skeleton(), Spawn { alarm: Some(3), ..Spawn::default() }, &mut rng);
        let v = view([40.0, 0.0, 0.0], &has);
        e.set(19, &v, &mut rng, &mut Act::default());
        assert!(e.alarmed);
        // A wandering member (state 5) sees a new broadcast on its check: the alerted search.
        let mut p = skeleton();
        (p.search_min, p.search_max) = (300.0, 300.0);
        let mut e = Enemy::new(p, Spawn { alarm: Some(3), default_state: 5, ..Spawn::default() }, &mut rng);
        e.state = 5;
        let mut v = view([40.0, 0.0, 0.0], &has);
        v.alarm_serial = 1;
        let a = e.tick(&v, &mut rng);
        assert_eq!((e.state, a.anim), (2, Some(18)));
        // Seen once: no second reaction to the same broadcast.
        e.state = 5;
        for _ in 0..60 {
            e.tick(&v, &mut rng);
        }
        assert_eq!(e.state, 5);
        // The notice gate: a Display-in-Default 0 row is blocked while another group is roused.
        let mut p = skeleton();
        p.display_default = false;
        let mut e = Enemy::new(p, Spawn { alarm: Some(3), ..Spawn::default() }, &mut rng);
        e.awareness = 0;
        let mut v = view([1.0, 0.0, 0.0], &has);
        v.alarm_block = true;
        assert!((0..50).all(|_| !e.notice(&v, &mut rng)));
    }

    #[test]
    fn counter_attack_choice() {
        let has = |_: u32| true;
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.slots[1].counter_trigger = 6;
        p.slots[1].counter_chance = 100.0;
        p.slots[0].counter_trigger = 1;
        p.slots[0].counter_chance = 100.0;
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        let mut v = view([2.5, 0.0, 0.0], &has);
        // Code 6 in the hit reaction (outer 10): slot 1 is chosen and the sequencer starts.
        e.outer = 10;
        e.counter_choose(&v, &mut rng);
        assert_eq!((e.selected, e.outer, e.seq), (Some(1), 2, 0));
        assert!(e.cooldown[1] >= 60);
        // Code 1 needs the hero's recover window; slot 0 alone holds then (slot 1 is cooling).
        let mut e = Enemy::new(e.p.clone(), Spawn::default(), &mut rng);
        e.outer = 1;
        e.counter_choose(&v, &mut rng);
        assert_eq!(e.selected, None);
        v.hero_recover = true;
        e.counter_choose(&v, &mut rng);
        assert_eq!(e.selected, Some(0));
        // A chance of 0 never passes.
        let mut e = Enemy::new(e.p.clone(), Spawn::default(), &mut rng);
        e.p.slots[0].counter_chance = 0.0;
        e.outer = 1;
        for _ in 0..50 {
            e.counter_choose(&v, &mut rng);
        }
        assert_eq!(e.selected, None);
    }

    #[test]
    fn grab_seizes_holds_and_throws() {
        // SPEC-0029 Behavior 23 with the Minion Brute's numbers: range 12, throw speed 17.
        let has = |_| true;
        let mut rng = Rng::seeded(3);
        let mut p = skeleton();
        p.slots[0] = Slot { kind: MELEE, flags: 0x08, range: 12.0, throw_speed: 17.0, damage: 50.0, strike_speed: 1.0, recover_speed: 1.0, trigger_max: 20.0, charge: -1, ..p.slots[0] };
        let start = |p: &Params, rng: &mut Rng| {
            let mut e = Enemy::new(p.clone(), Spawn::default(), rng);
            e.state = 19;
            e.selected = Some(0);
            e.enter(2, 2);
            e.grab = 1;
            e
        };
        let (kc, ke) = (slot_anim(0, 2), slot_anim(0, 4));
        let mut e = start(&p, &mut rng);
        let mut v = view([2.0, 0.0, 0.0], &has);
        // The seize requests C in the same tick and deals nothing.
        let act = e.tick(&v, &mut rng);
        assert_eq!((act.grab, act.anim, act.strike), (Some(Grab::Seize), Some(kc), None));
        // The hold: no strike until the release bit.
        v.hero_held = true;
        v.clip = Clip { action: kc, progress: 0.3, finished: false };
        let act = e.tick(&v, &mut rng);
        assert_eq!((act.grab, e.seq), (Some(Grab::Hold), 2));
        // The throw: damage 0, speed 17 along normalize(15 f + 8 up).
        v.spawn_bits = 0x20;
        let act = e.tick(&v, &mut rng);
        assert_eq!(act.strike.map(|s| s.damage), Some(0.0));
        let Some(Grab::Throw(t)) = act.grab else { panic!("{:?}", act.grab) };
        assert!((len(t) - 17.0).abs() < 1e-3 && (t[1] / len(t) - 8.0 / 17.0).abs() < 1e-3, "{t:?}");
        // The throw is a landed hit: C goes on to its gate, and the end path runs on the next tick with no recovery
        // clip and no blocked clip D.
        assert_eq!(e.seq, 3);
        v.spawn_bits = 0;
        v.hero_held = false;
        let act = e.tick(&v, &mut rng);
        assert_eq!((act.anim, e.seq), (Some(kc), 3));
        v.clip = Clip { action: kc, progress: 1.0, finished: true };
        e.tick(&v, &mut rng);
        assert_eq!(e.seq, 5);
        let act = e.tick(&v, &mut rng);
        assert_ne!(act.anim, Some(ke));
        assert_ne!(e.outer, 2);
        // Out of range: no seize; the recovery clip E instead.
        let mut e = start(&p, &mut rng);
        let v = view([12.5, 0.0, 0.0], &has);
        assert_eq!(e.tick(&v, &mut rng).grab, None);
        assert_eq!(e.tick(&v, &mut rng).anim, Some(ke));
    }

    #[test]
    fn a_clip_that_reads_ended_at_once_still_ends() {
        // The follow-through on a strike's last frames shares the clip, which does not restart:
        // the tick after the request it already reads as ended (user's report 30).
        let has = |_: u32| true;
        let mut rng = Rng::seeded(1);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        let mut v = view([2.0, 0.0, 0.0], &has);
        v.clip = Clip { action: 39, progress: 1.0, finished: true };
        let mut a = Act::default();
        assert!(!e.through(40, &v, &mut a));
        v.clip = Clip { action: 40, progress: 1.0, finished: true };
        assert!(e.through(40, &v, &mut a));
    }

    #[test]
    fn strike_hits_once_then_recovers() {
        let has = |_| true;
        let mut rng = Rng::seeded(3);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        e.state = 19;
        e.selected = Some(0);
        e.enter(2, 1);
        let mut v = view([2.0, 0.0, 0.0], &has);
        let (a, b) = (slot_anim(0, 0), slot_anim(0, 1));
        // Wind-up A plays to its end, then B starts.
        e.tick(&v, &mut rng);
        v.clip = Clip { action: a, progress: 0.5, finished: false };
        e.tick(&v, &mut rng);
        v.clip = Clip { action: a, progress: 1.0, finished: true };
        let act = e.tick(&v, &mut rng);
        assert_eq!((e.seq, act.anim), (2, Some(b)));
        v.clip = Clip { action: b, progress: 0.2, finished: false };
        v.contact = true;
        let act = e.tick(&v, &mut rng);
        assert_eq!(act.strike.map(|s| s.damage), Some(6.0));
        assert_eq!(e.seq, 3);
        // C plays to its end, then E, then the end path.
        let c = slot_anim(0, 2);
        e.tick(&v, &mut rng);
        v.clip = Clip { action: c, progress: 0.5, finished: false };
        assert!(e.tick(&v, &mut rng).strike.is_none());
        v.clip = Clip { action: c, progress: 1.0, finished: true };
        e.tick(&v, &mut rng);
        assert_eq!(e.seq, 5);
        let ee = slot_anim(0, 4);
        e.tick(&v, &mut rng);
        v.clip = Clip { action: ee, progress: 0.5, finished: false };
        e.tick(&v, &mut rng);
        v.clip = Clip { action: ee, progress: 1.0, finished: true };
        e.tick(&v, &mut rng);
        assert_eq!(e.outer, 0);
        assert!((15..=30).contains(&e.recovery));
    }

    #[test]
    fn a_guarding_hero_blocks_the_strike() {
        let has = |_| true;
        let mut rng = Rng::seeded(3);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        e.state = 19;
        e.selected = Some(0);
        e.enter(2, 2);
        let mut v = view([2.0, 0.0, 0.0], &has);
        v.clip = Clip { action: slot_anim(0, 1), progress: 0.2, finished: false };
        v.contact = true;
        v.hero_blocks = true;
        let act = e.tick(&v, &mut rng);
        assert_eq!(act.strike.map(|s| s.blocked), Some(true));
        assert_eq!(e.seq, 4, "a blocked strike plays D");
        // An unblockable slot (flag 0x01) is not blocked.
        let mut p = skeleton();
        p.slots[0].flags = 0x01;
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.selected = Some(0);
        e.enter(2, 2);
        assert_eq!(e.tick(&v, &mut rng).strike.map(|s| s.blocked), Some(false));
        assert_eq!(e.seq, 3);
    }

    #[test]
    fn spawn_count_loop() {
        // SPEC-0038 vector: count 3; spawn event on ticks 1, 2, off 3, on 4, 5, off 6, on 7.
        let has = |_| true;
        let mut rng = Rng::seeded(4);
        let mut p = skeleton();
        p.slots[0].kind = MISSILE;
        p.slots[0].spawn_count = 3;
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.selected = Some(0);
        e.enter(2, 2);
        let mut v = view([2.5, 0.0, 0.0], &has);
        v.clip = Clip { action: slot_anim(0, 1), progress: 0.2, finished: false };
        let mut fired = Vec::new();
        for (tick, on) in [true, true, false, true, true, false, true].into_iter().enumerate() {
            v.spawn_bits = if on { 0x20 } else { 0 };
            if let Some(s) = e.tick(&v, &mut rng).shot {
                fired.push((tick + 1, s.counter));
            }
        }
        assert_eq!(fired, vec![(1, 0), (4, 1), (7, 2)]);
        assert_eq!(e.seq, 3);
    }

    #[test]
    fn strafe_hold_and_circle() {
        let has = |_| true;
        let mut rng = Rng::seeded(11);
        let mut p = skeleton();
        p.approach = 4;
        p.strafe = (4.0, 15.0);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.enter(4, 0);
        e.desired = 9.5;
        let v = view([0.0, 0.0, 10.0], &has);
        // Strafe circle vector: enemy at the origin, hero at (0, 0, 10): inner 8 steers to
        // (2, 0, 0), inner 9 to (-2, 0, 0).
        e.inner = 8;
        e.hold = 50;
        let mut a = Act::default();
        e.strafe(10.0, [0.0, 0.0, 1.0], &v, &mut rng, &mut a);
        assert_eq!(a.go, Some(Go::Side { to: [2.0, 0.0, 0.0], right: false }));
        assert_eq!(a.anim, Some(30));
        e.inner = 10;
        e.hold = 1;
        e.lock = 50;
        e.strafe(10.0, [0.0, 0.0, 1.0], &v, &mut rng, &mut Act::default());
        assert_eq!(e.inner, 10, "locked: no circling");
        let mut vb = view([0.0, 0.0, 10.0], &has);
        vb.blocked = true;
        e.inner = 9;
        e.hold = 50;
        e.strafe(10.0, [0.0, 0.0, 1.0], &vb, &mut rng, &mut Act::default());
        assert_eq!((e.inner, e.lock), (10, 120));
    }

    #[test]
    fn emerge_from_hiding() {
        // Behavior 40 vector: emerge distance 10.0, hero in action state 1 (F1 0.7): 7.0 units
        // leaves it hidden; 6.99 starts sub 1; the next tick plays 10; finished: agro.
        let has = |_| true;
        let mut rng = Rng::seeded(2);
        let spawn = Spawn { default_state: 8, emerge_distance: 10.0, ..Spawn::default() };
        let mut e = Enemy::new(skeleton(), spawn, &mut rng);
        assert_eq!(e.state, 8);
        let mut v = view([7.0, 0.0, 0.0], &has);
        v.bands = (0.7, 0.0);
        assert_eq!(e.tick(&v, &mut rng).anim, Some(9), "hidden at home");
        assert_eq!(e.emerge, 0);
        v.hero = [6.99, 0.0, 0.0];
        e.tick(&v, &mut rng);
        assert_eq!(e.emerge, 1);
        assert_eq!(e.tick(&v, &mut rng).anim, Some(10));
        v.clip = Clip { action: 10, progress: 0.5, finished: false };
        e.tick(&v, &mut rng);
        v.clip = Clip { action: 10, progress: 1.0, finished: true };
        e.tick(&v, &mut rng);
        assert_eq!(e.state, 19);
    }

    #[test]
    fn flyer_goal_heights() {
        // SPEC-0040 vector 37 (Can Fly 1, H 10, ground 3, ambush 1).
        let h = |hero: Vec3, ambush| fly_goal(1, 10.0, hero, [0.0, 40.0, 0.0], [0.0, 1.0, 0.0], ambush, Some(3.0));
        assert_eq!(h([30.0, 0.0, 0.0], 1), 6.0);
        assert_eq!(h([10.0, 0.0, 0.0], 1), 5.0);
        assert_eq!(h([30.0, 0.0, 0.0], 0), 1.0);
        // Vector 156 (Can Fly 2, H 4, ground 10, ambush 1).
        assert_eq!(fly_goal(2, 4.0, [0.0, 20.0, 0.0], [0.0; 3], [0.0; 3], 1, Some(10.0)), 14.0);
        assert_eq!(fly_goal(2, 4.0, [0.0, 8.0, 0.0], [0.0; 3], [0.0; 3], 1, Some(10.0)), 8.0);
        // Behavior 21 item 1: in the kind-6 hit reaction the goal is the flyer's own height,
        // capped at Max Fly Height as an absolute height, whatever the Can Fly value.
        let has = |_: u32| true;
        let mut rng = Rng::seeded(1);
        let mut p = skeleton();
        (p.can_fly, p.max_fly) = (1, 10.0);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        let mut v = view([30.0, 0.0, 0.0], &has);
        v.position = [0.0, 14.0, 0.0];
        assert_eq!(e.fly_target(&v, Some(3.0)), 6.0, "Can Fly 1 outside the reaction");
        (e.outer, e.react) = (10, 6);
        assert!(e.reaction_goal());
        assert_eq!(e.fly_target(&v, Some(3.0)), 10.0);
        v.position[1] = 7.0;
        assert_eq!(e.fly_target(&v, Some(3.0)), 7.0);
        e.react = 5;
        assert!(!e.reaction_goal());
    }

    #[test]
    fn flyer_grounding_and_relaunch() {
        let has = |_| true;
        let mut rng = Rng::seeded(5);
        let mut p = skeleton();
        (p.can_fly, p.ground_min, p.ground_max, p.fly_idle, p.flying_hit) = (1, 60.0, 120.0, 6.0, 1);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        assert!(e.airborne());
        // Airborne idle: the flying base idle 97; wander id 2 flies as 98 at 6 / 30 per tick.
        let v = view([50.0, 0.0, 0.0], &has);
        let a = e.tick(&v, &mut rng);
        assert_eq!(a.anim, Some(97));
        let mut a = Act { anim: Some(2), ..Act::default() };
        e.fly_step(&mut a);
        assert_eq!((a.anim, a.fly), (Some(98), Some([0.0, 0.0, 0.2])));
        // A hit while airborne: flying hit 1 gives kind 7, which grounds a Can Fly 1 flyer for
        // the ground timer range.
        e.take_hit(1, [0.0; 3], &mut rng);
        assert_eq!((e.outer, e.react), (10, 7));
        assert!((60..120).contains(&e.retarget) && !e.airborne() && e.take_repick());
        // Grounded (as by a death or kind 0): not airborne, and on reaching 0 the re-launch.
        e.ground(&mut rng);
        assert!((60..120).contains(&e.retarget) && !e.airborne());
        assert!(e.take_repick());
        e.state = 0;
        e.retarget = 1;
        e.tick(&v, &mut rng);
        e.tick(&v, &mut rng);
        assert_eq!((e.state, e.retarget, e.take_repick()), (22, -1, true));
        // Death while airborne grounds a can-fly 1 enemy.
        let mut f = Enemy::new(p, Spawn::default(), &mut rng);
        f.die(&mut rng);
        assert!(f.retarget >= 60 && !f.airborne());
    }

    /// SPEC-0064 Dark Knight item 4 (and the Ixi rows of SPEC-0065): an alarm wake requests 18,
    /// which the table lacks; the lookup miss plays clip 0 with the current id reading 18, and
    /// agro comes at that clip's gate, not on the wake tick.
    #[test]
    fn an_alarm_wake_without_an_alert_clip_waits_for_the_gate() {
        let has = |id: u32| id != 18;
        let mut rng = Rng::seeded(5);
        let mut e = Enemy::new(skeleton(), Spawn { default_state: 5, alarm: Some(1), ..Spawn::default() }, &mut rng);
        e.state = 5;
        let mut v = view([500.0, 0.0, 0.0], &has);
        v.alarm_serial = 1;
        let mut a = Act::default();
        e.alarm_check(&v, &mut rng, &mut a);
        assert_eq!((e.state, a.anim), (2, Some(18)));
        v.clip = Clip { action: 2, progress: 0.3, finished: false };
        let a = e.tick(&v, &mut rng);
        assert_eq!((e.state, a.anim), (2, Some(18)));
        v.clip = Clip { action: 18, progress: 0.5, finished: false };
        let a = e.tick(&v, &mut rng);
        assert_eq!((e.state, a.anim), (2, Some(18)));
        v.clip = Clip { action: 18, progress: 0.99, finished: false };
        e.tick(&v, &mut rng);
        assert_eq!(e.state, 19);
    }

    /// SPEC-0064 Map-search spells: a Display-0 caster casts nothing in its default state, but
    /// can in state 21; types 3 to 5 and 7 skip a candidate under strength (status 4) and test
    /// no animation.
    #[test]
    fn a_hidden_caster_casts_only_outside_its_default_state() {
        let mut p = Params::default();
        p.display_default = false;
        p.map_search = Some(MapSearch { distance: 120.0, chance: 101.0, timer: (120, 120), kind: 3, greedy: 0.0 });
        let mut r = Rng::seeded(1);
        let mut e = Enemy::new(p, Spawn { default_state: 7, ..Spawn::default() }, &mut r);
        e.state = 7;
        let sees = |_: Vec3| true;
        let has = |id: u32| id == 137;
        let strong = Candidate { id: 7, position: [10.0, 0.0, 0.0], strength: true, wounded: false, filter: true, reanimating: false };
        let plain = Candidate { id: 8, position: [5.0, 0.0, 0.0], strength: false, wounded: false, filter: true, reanimating: false };
        let list = [strong, plain];
        let mut v = view([100.0, 0.0, 0.0], &has);
        v.self_id = 1;
        v.candidates = &list;
        v.sees = Some(&sees);
        e.map_search(&v, &mut r);
        assert_eq!((e.state, e.cast_target), (7, None));
        e.state = 21;
        e.map_search(&v, &mut r);
        assert_eq!((e.state, e.cast_target), (18, Some(8)));
        assert!(spell_excluded_key(2831) && spell_excluded_key(2877) && !spell_excluded_key(2838));
    }

    /// SPEC-0038 Behavior 4: every slot whose charge type is not -1 draws its charge distance
    /// (the Slorg's charge is kind 0); before the first choice the range is the rewrite's 0.0.
    #[test]
    fn a_kind_0_charge_draws_its_distance() {
        let mut p = Params::default();
        for k in 0..4 {
            p.slots[k].charge = -1;
        }
        p.slots[2] = Slot { kind: MELEE, charge: 0, charge_min: 12.0, charge_max: 25.0, ..Slot::default() };
        let mut r = Rng::seeded(3);
        let mut e = Enemy::new(p, Spawn::default(), &mut r);
        e.draw_distances(&mut r);
        assert_eq!(e.charge[2], 0.0);
        e.selected = Some(2);
        e.draw_distances(&mut r);
        assert!((12.0..25.0).contains(&e.charge[2]), "{}", e.charge[2]);
        assert_eq!(e.charge[0], 0.0);
    }

    /// SPEC-0040 Behavior 11 and SPEC-0038 Behavior 51 item 13: the collidable word is set each
    /// tick a living enemy runs and cleared by the handlers; a ghost row is solid only on a tick
    /// its sequencer ran; a dead enemy never is.
    #[test]
    fn the_collidable_word() {
        let has = |_| true;
        let mut rng = Rng::seeded(5);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        let v = view([500.0, 0.0, 0.0], &has);
        e.tick(&v, &mut rng);
        assert!(e.body && e.collidable(false, 0));
        assert_eq!(e.collidable(true, 0), e.sequencer_ran);
        e.sequencer_ran = true;
        assert!(e.collidable(true, 0));
        e.body = false;
        assert!(!e.collidable(false, 0));
        e.body = true;
        e.dead = true;
        assert!(!e.collidable(false, 0));
        e.tick(&v, &mut rng);
        assert!(!e.body && !e.sequencer_ran);
    }

    /// SPEC-0065 Crokabek: a hit on an airborne Can Fly 1 enemy grounds it (kind 7) and draws
    /// the countdown; a further hit while grounded is kind 0 and keeps the countdown.
    #[test]
    fn a_hit_on_a_grounded_flyer_keeps_its_countdown() {
        let mut p = skeleton();
        (p.can_fly, p.ground_min, p.ground_max, p.flying_hit) = (1, 300.0, 900.0, 1);
        let mut rng = Rng::seeded(9);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 19;
        e.retarget = 0;
        e.take_hit(1, [10.0, 0.0, 0.0], &mut rng);
        assert!(e.retarget >= 300, "{}", e.retarget);
        let left = e.retarget;
        e.take_hit(1, [10.0, 0.0, 0.0], &mut rng);
        assert_eq!(e.retarget, left);
    }

    #[test]
    fn search_alert_and_lose_interest() {
        let has = |_| true;
        let mut rng = Rng::seeded(5);
        // The group alarm's alert runs to its gate, then agro.
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        let mut v = view([500.0, 0.0, 0.0], &has);
        let mut a = Act::default();
        e.set(2, &v, &mut rng, &mut a);
        e.alerting = true;
        v.clip = Clip { action: 18, progress: 0.5, finished: false };
        let a = e.tick(&v, &mut rng);
        assert_eq!((e.state, a.anim), (2, Some(18)));
        v.clip = Clip { action: 18, progress: 0.99, finished: false };
        e.tick(&v, &mut rng);
        assert_eq!(e.state, 19);
        // No pass (the hero far away): the countdown runs out, 17 plays through, then the
        // default state.
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        let mut v = view([500.0, 0.0, 0.0], &has);
        let mut a = Act::default();
        e.set(2, &v, &mut rng, &mut a);
        e.search = 1;
        v.clip = Clip { action: 16, progress: 0.1, finished: false };
        let a = e.tick(&v, &mut rng);
        assert_eq!((e.state, a.anim), (2, Some(17)));
        v.clip = Clip { action: 17, progress: 0.5, finished: false };
        e.tick(&v, &mut rng);
        v.clip = Clip { action: 17, progress: 1.0, finished: true };
        e.tick(&v, &mut rng);
        assert_eq!(e.state, 0);
    }

    /// SetAI_Agro (SPEC-0030 row 115; SPEC-0042 1081 T2 step 4): a flyer asks for 149, and in
    /// state 2 that alert runs to its gate and starts the fight with no notice roll, even with
    /// the hero standing far outside the notice band and the script calling it again every tick
    /// (the user's reports 364 and 365: the Death Knights of the 1081 crypt never attacked).
    #[test]
    fn set_ai_agro_alerts_without_a_notice_roll() {
        let has = |_| true;
        let mut rng = Rng::seeded(7);
        let mut p = skeleton();
        (p.can_fly, p.fly_idle, p.fly_agro) = (2, 2.0, 7.0);
        (p.search_min, p.search_max) = (60.0, 240.0);
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.state = 8;
        let hero = [500.0, 0.0, 0.0];
        let mut v = view(hero, &has);
        assert_eq!(e.agro_on(hero, &mut rng), Some(149));
        assert_eq!(e.state, 2);
        let mut ticks = 0;
        for k in 0..=100 {
            // The script's wait loop: SetAI_Agro again on every tick until the mode reads 19.
            if e.state != 19 {
                assert_eq!(e.agro_on(hero, &mut rng), Some(149));
            }
            v.clip = Clip { action: 149, progress: k as f32 / 100.0, finished: false };
            let a = e.tick(&v, &mut rng);
            ticks += 1;
            if e.state == 19 {
                break;
            }
            assert_eq!((e.state, a.anim), (2, Some(149)));
        }
        assert_eq!((e.state, ticks), (19, 100));
        // A ground enemy asks for 18 and goes the same way.
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        assert_eq!(e.agro_on(hero, &mut rng), Some(18));
        v.clip = Clip { action: 18, progress: 0.99, finished: false };
        e.tick(&v, &mut rng);
        assert_eq!(e.state, 19);
        // A Display-0 row lands in state 21 and must still notice the hero (far away: no).
        let mut p = skeleton();
        p.display_default = false;
        let mut e = Enemy::new(p, Spawn::default(), &mut rng);
        e.agro_on(hero, &mut rng);
        assert_eq!(e.state, 21);
        v.clip = Clip { action: 18, progress: 0.99, finished: false };
        e.tick(&v, &mut rng);
        assert_ne!(e.state, 19);
    }

    /// The walking step's arrival swaps the walking clip for the idle, and no other clip.
    #[test]
    fn an_arrived_walk_idles() {
        let mut rng = Rng::seeded(5);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        let of = |e: &Enemy, id: u32| {
            let mut a = Act { anim: Some(id), ..Act::default() };
            e.arrive(&mut a);
            a.anim
        };
        e.state = 19;
        assert_eq!((of(&e, 21), of(&e, 28), of(&e, 2), of(&e, 34)), (Some(1), Some(1), Some(1), Some(34)));
        e.state = 6;
        assert_eq!((of(&e, 4), of(&e, 9)), (Some(0), Some(9)));
    }

    #[test]
    fn wander_and_sentry() {
        let has = |_| true;
        let mut rng = Rng::seeded(5);
        // Wander: a square of side 8 about home, pause 30 ticks every time.
        let mut words = [0u32; 8];
        words[1] = 8.0f32.to_bits();
        (words[2], words[3], words[4]) = (30, 30, 101);
        let spawn = Spawn { default_state: 5, words, ..Spawn::default() };
        let mut e = Enemy::new(skeleton(), spawn, &mut rng);
        e.state = 5;
        let mut v = view([500.0, 0.0, 0.0], &has);
        let a = e.tick(&v, &mut rng);
        let goal = e.goal.unwrap();
        assert!(goal[0].abs() <= 4.0 && goal[2].abs() <= 4.0, "{goal:?}");
        assert_eq!((a.anim, a.go), (Some(2), Some(Go::Toward(goal))));
        // At the goal: a pause of 30 ticks, in the idle pick.
        v.position = goal;
        e.tick(&v, &mut rng);
        assert_eq!((e.goal, e.pause), (None, 30));
        // A border that pushed it back on the last step ends the walk too, at once; an older
        // block (the flag without the fresh timer) does not.
        e.pause = 0;
        v.blocked = true;
        e.tick(&v, &mut rng);
        let goal = e.goal.unwrap();
        v.position = [goal[0] + 3.0, 0.0, goal[2]];
        assert_eq!(e.tick(&v, &mut rng).go, Some(Go::Toward(goal)));
        v.fresh_block = true;
        assert_eq!((e.tick(&v, &mut rng).go, e.goal, e.pause), (None, None, 30));
        // Sentry: at home it looks first (8), then stands (7).
        let mut e = Enemy::new(skeleton(), Spawn { default_state: 7, ..Spawn::default() }, &mut rng);
        e.state = 7;
        let mut v = view([500.0, 0.0, 0.0], &has);
        v.clip = Clip { action: 0, progress: 0.0, finished: false };
        assert_eq!(e.tick(&v, &mut rng).anim, Some(8));
        v.clip = Clip { action: 8, progress: 0.5, finished: false };
        e.tick(&v, &mut rng);
        v.clip = Clip { action: 8, progress: 1.0, finished: true };
        e.tick(&v, &mut rng);
        assert!(!e.looking && (60..=600).contains(&e.stand));
        assert_eq!(e.tick(&v, &mut rng).anim, Some(7));
        // Away from home it walks back.
        v.position = [3.0, 0.0, 0.0];
        assert_eq!(e.tick(&v, &mut rng).go, Some(Go::Toward([0.0; 3])));
    }

    #[test]
    fn patrol_walks_the_route_and_pauses_at_points() {
        let has = |_| true;
        let mut rng = Rng::seeded(5);
        // Loop route of three points, a 20-tick pause at each point, no random stop.
        let mut words = [0u32; 8];
        (words[3], words[4]) = (20, 20);
        let spawn = Spawn { default_state: 6, words, ..Spawn::default() };
        let mut e = Enemy::new(skeleton(), spawn, &mut rng);
        e.patrol = Some(crate::npc::Patrol::new(vec![[0.0; 3], [10.0, 0.0, 0.0], [10.0, 0.0, 10.0]], words));
        e.state = 6;
        let mut v = view([500.0, 0.0, 500.0], &has);
        v.position = [0.0; 3];
        // The route starts at point 1, with the patrol gait.
        let a = e.tick(&v, &mut rng);
        assert_eq!((a.anim, a.go), (Some(4), Some(Go::Toward([10.0, 0.0, 0.0]))));
        // Within 0.5 of it: the arrival tick still walks (Behavior 49), then a pause of P - 1 =
        // 19 ticks with no walk; then on to point 2.
        v.position = [9.8, 0.0, 0.0];
        assert_eq!(e.tick(&v, &mut rng).go, Some(Go::Toward([10.0, 0.0, 0.0])));
        for _ in 0..19 {
            assert_eq!(e.tick(&v, &mut rng).go, None);
        }
        assert_eq!(e.tick(&v, &mut rng).go, Some(Go::Toward([10.0, 0.0, 10.0])));
        // The loop wraps from the last point to point 0.
        v.position = [10.0, 0.0, 10.0];
        for _ in 0..21 {
            e.tick(&v, &mut rng);
        }
        assert_eq!(e.tick(&v, &mut rng).go, Some(Go::Toward([0.0; 3])));
    }

    #[test]
    fn a_random_stop_of_zero_ticks_keeps_walking() {
        // SPEC-0038 Behavior 49 and the Dark Knight vector: chance 50, stop range 0 to 0. The
        // roll is made on each awareness-cycle tick, but a stop of length 0 changes nothing: every
        // tick walks with the patrol gait (report 294: the knight dropped out of its walk clip).
        let has = |_| true;
        let mut rng = Rng::seeded(5);
        let mut words = [0u32; 8];
        words[1] = 1;
        (words[3], words[4], words[5]) = (150, 300, 50);
        let spawn = Spawn { default_state: 6, words, ..Spawn::default() };
        let mut e = Enemy::new(skeleton(), spawn, &mut rng);
        e.patrol = Some(crate::npc::Patrol::new(vec![[0.0; 3], [100.0, 0.0, 0.0]], words));
        e.state = 6;
        let mut v = view([500.0, 0.0, 500.0], &has);
        for k in 0..240 {
            v.position = [k as f32 * 0.05, 0.0, 0.0];
            let a = e.tick(&v, &mut rng);
            assert_eq!((a.anim, a.go), (Some(4), Some(Go::Toward([100.0, 0.0, 0.0]))), "tick {k}");
        }
    }

    #[test]
    fn the_tattered_cloak_shows_an_invisible_kind() {
        let mut rng = Rng::seeded(5);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        e.p.display_default = false;
        e.state = e.default_state as u32;
        assert!(e.lock_vetoed(0), "hidden in its default state");
        e.hero_cloak = true;
        assert!(!e.lock_vetoed(0), "shown to a cloak wearer");
        // Waiting hidden in state 8 on its hide pick: still lockable under the cloak.
        (e.state, e.emerge) = (8, 0);
        assert!(!e.lock_vetoed(9), "hidden waiter shown to a cloak wearer");
        e.hero_cloak = false;
        assert!(e.lock_vetoed(9), "hidden waiter");
        e.hero_cloak = false;
        e.visible = true;
        assert!(!e.lock_vetoed(0), "DisableInvisibility");
    }

    #[test]
    fn a_waiting_enemy_hides_on_its_hide_pick() {
        let mut rng = Rng::seeded(5);
        let mut e = Enemy::new(skeleton(), Spawn { default_state: 8, ..Spawn::default() }, &mut rng);
        e.state = 8;
        // Cue word 0, emerge sub-state 0, the hide pick 9 current: hidden.
        assert!(e.hidden(9) && e.lock_vetoed(9));
        assert!(!e.hidden(2), "walking home it is drawn");
        e.emerge = 1;
        assert!(!e.hidden(9));
        // Cue word 1: drawn and hittable while it hides; selector 2 hides on 129.
        let mut words = [0u32; 8];
        words[3] = 1;
        let mut e = Enemy::new(skeleton(), Spawn { default_state: 8, words, ..Spawn::default() }, &mut rng);
        e.state = 8;
        assert!(!e.hidden(9));
        let mut e = Enemy::new(skeleton(), Spawn { default_state: 8, selector: 2, ..Spawn::default() }, &mut rng);
        e.state = 8;
        assert!(e.hidden(129) && !e.hidden(9));
    }

    #[test]
    fn corpse_countdown_and_sink() {
        let has = |_| true;
        let mut rng = Rng::seeded(5);
        let mut e = Enemy::new(skeleton(), Spawn::default(), &mut rng);
        e.die(&mut rng);
        let mut v = view([9.0, 0.0, 0.0], &has);
        v.clip = Clip { action: 58, progress: 0.96, finished: false };
        let mut sunk = 0.0;
        let mut ticks = 0;
        while !e.gone {
            sunk += e.tick(&v, &mut rng).sink;
            ticks += 1;
        }
        // Timer 60: the countdown runs 59 down to -1 (61 ticks); 31 of them sink.
        assert_eq!(ticks, 61);
        assert!((sunk - 31.0 / 180.0).abs() < 1e-5, "{sunk}");
    }
}
