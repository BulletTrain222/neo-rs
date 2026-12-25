//! The game side of the sound blocks (SPEC-0031 Cue playback, Sound slots and their blocks,
//! Positional volume and pan, keep-alive and loop voices): the 25 bank slots and the block each
//! wants, the cue call with its checks, the 48-voice pool, the same-voice test, the hearing radii,
//! the positional volume and the pan angle (the original's sum, kept as written), the per-pass
//! voice update with the keep-alive counter, and the slot block rules for the hero's weapon,
//! shield and power. Requests for the driver are queued for the audio side.
//!
//! This build's mixer (no spec; the user's Sound page): each voice belongs to a group (sound
//! effects, voices, ambience or menu sounds) and its volume is scaled by that group's level in
//! `mix`, on start and on every resend, so a level change is heard at once. All levels 1.0
//! leaves every volume as the original computes it.

/// Slot numbers used here (the original's slot numbers are run-time choices; these are fixed).
pub const MAIN: usize = 0;
pub const VOICE: usize = 1;
pub const WEAPON: usize = 2;
pub const SHIELD: usize = 3;
pub const POWER: usize = 4;
pub const AREA: usize = 5;
pub const SLOTS: usize = 25;
pub const POOL: usize = 48;
/// The manager's hearing radius (set at sound-system start).
pub const RADIUS: f32 = 200.0;

/// The mixer groups (this build): an index into `SoundManager::mix`.
pub const EFFECTS: usize = 0;
/// Character voices: the voice slot's cues (the hero's grunts and shouts).
pub const VOICES: usize = 1;
/// Background ambience: the placed ambient loops of a world.
pub const AMBIENCE: usize = 2;
/// Front-end menu sounds.
pub const MENU: usize = 3;
pub const GROUPS: usize = 4;

/// A request for the driver side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Start cue `cue` of block `block` as instance `id` at volume and pan (None: cue default).
    Play { id: usize, block: u32, cue: i32, volume: i32, pan: Option<i32> },
    Set { id: usize, volume: i32, pan: Option<i32> },
    Stop { id: usize },
    /// Stop instance `id` at once, with none of its stop records.
    Cut { id: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    OneShot,
    Loop,
    KeepAlive,
}

/// The listener: the camera position plus 5 x its forward axis, and the camera's rows (right,
/// up, forward).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Listener {
    pub point: [f32; 3],
    pub rows: [[f32; 3]; 3],
    /// The original's pan sum (true), whose stereo side swaps as the camera turns; false (this
    /// build's default, report 160) gives each sound its side from the camera.
    pub original_pan: bool,
}

impl Listener {
    pub fn from_camera(position: [f32; 3], rows: [[f32; 3]; 3]) -> Self {
        let f = rows[2];
        Self { point: [position[0] + 5.0 * f[0], position[1] + 5.0 * f[1], position[2] + 5.0 * f[2]], rows, original_pan: false }
    }

    /// The positional volume of base volume `v` with radii `r` and `r0`: None out of range.
    pub fn volume(&self, emitter: [f32; 3], v: i32, r: f32, r0: f32) -> Option<i32> {
        let d = (0..3).map(|k| (emitter[k] - self.point[k]).powi(2)).sum::<f32>().sqrt();
        if d >= r {
            return None;
        }
        let e = d - r0;
        let out = if e < 0.0 {
            v
        } else {
            let s = if r0 < r { r - r0 } else { r };
            (v as f32 * (1.0 - e / s)) as i32
        };
        Some(out)
    }

    /// The pan angle (SPEC-0031 Positional volume and pan, Direction of the listener rotation).
    /// This build's default is the spec's correct stereo: x = v . right and z = v . forward, phi
    /// their angle and pan = 90 - phi degrees, so a sound on the screen's right is 90 (heard on
    /// the right), ahead 0, on the left 270 and behind 180. The screen's right is forward x world
    /// up, as the app's camera draws the view (row 0 of the play camera, up x forward, is the
    /// screen's left in this build's picture, so it is not used here). Before (report 160: "his sounds are coming from the
    /// wrong directions") every sound used the original's sum u = v.x row0 + v.y row1 + v.z row2
    /// and pan = trunc((1 - (phi / pi + 0.5) / 2) x 359), whose side swaps as the camera turns
    /// (a sound on the right heard on the left with the camera along z); `original_pan` keeps it.
    pub fn pan(&self, emitter: [f32; 3]) -> i32 {
        let v = [emitter[0] - self.point[0], emitter[1] - self.point[1], emitter[2] - self.point[2]];
        let r = &self.rows;
        let pi = std::f32::consts::PI;
        if !self.original_pan {
            let dot = |row: [f32; 3]| v[0] * row[0] + v[1] * row[1] + v[2] * row[2];
            let f = r[2];
            let right = [-f[2], 0.0, f[0]];
            let (x, z) = (dot(right), dot(f));
            if x.abs() < 1e-6 && z.abs() < 1e-6 {
                return 0;
            }
            let phi = z.atan2(x).to_degrees();
            return ((90.0 - phi).rem_euclid(360.0) as i32).min(359);
        }
        let u: [f32; 3] = std::array::from_fn(|k| v[0] * r[0][k] + v[1] * r[1][k] + v[2] * r[2][k]);
        let phi = if u[0].abs() < 1e-6 {
            if u[2] >= 0.0 { pi / 2.0 } else { -pi / 2.0 }
        } else {
            let a = (u[2] / u[0]).atan();
            if u[0] < 0.0 { a + pi } else { a }
        };
        ((1.0 - (phi / pi + 0.5) / 2.0) * 359.0) as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Voice {
    id: usize,
    slot: usize,
    block: u32,
    cue: i32,
    emitter: Option<[f32; 3]>,
    /// Whose position the emitter is (a character id): the same-voice test's emitter pointer.
    owner: Option<u64>,
    base: i32,
    r: f32,
    r0: f32,
    mode: Mode,
    counter: i32,
    group: usize,
    /// Told to stop: the voice updates since (SPEC-0031 Per-frame voice update: the record
    /// stays allocated, and counts for the same-voice test, until the driver reports its end).
    stopped: Option<u32>,
}

/// How a cue is played.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Play {
    pub emitter: Option<[f32; 3]>,
    /// The emitter's owner (a character id), when the emitter is a moving character's
    /// position: the same-voice test compares owners, as the original compares the emitter
    /// pointer, which follows its character (Cue playback rule 6).
    pub owner: Option<u64>,
    pub do_not_restart: bool,
    pub keep_alive: bool,
    pub looped: bool,
    /// Volume (1,024 = 1.0); None for the default.
    pub volume: Option<i32>,
    /// Hearing and full-volume radii (R, r0); None for the manager radius and 0.
    pub radius: Option<(f32, f32)>,
    /// The mixer group (this build); None for the slot's own (VOICES on the voice slot, else
    /// EFFECTS).
    pub group: Option<usize>,
}

/// The voice updates a stopped voice's record waits for the driver's end report before it is
/// freed anyway (this build's guard; the stop record of a cue is a one-shot of well under a
/// second, so a running driver reports first).
pub const STOP_HOLD: u32 = 30;

#[derive(Clone, Debug)]
pub struct SoundManager {
    /// The block each slot wants, and the blocks the audio side has loaded.
    pub slots: [Option<u32>; SLOTS],
    pub loaded: std::collections::HashSet<u32>,
    voices: Vec<Voice>,
    next: usize,
    /// The default cue volume (trunc(row Scale x Sound-effects gain); 1,024 at set-up).
    pub default_volume: i32,
    pub requests: Vec<Request>,
    pub listener: Listener,
    /// Split screen on one computer (this build's; the Multiplayer page's Split screen sound):
    /// the other players' listeners. A positioned sound is heard from whichever listener hears it
    /// loudest, on that one's left or right; none (the original's, and the default) hears from
    /// `listener` alone.
    pub more_listeners: Vec<Listener>,
    /// The share of its base volume a voice started now plays at (this build's; 0 to 1, 1.0 by
    /// default): split screen on one computer sets it while player 2, 3 or 4 is the running
    /// player (the Multiplayer page's Players 2 to 4 volume). A voice keeps the share it started
    /// with.
    pub gain: f32,
    /// The mixer's group levels (this build; 0 to 1, all 1.0 by default).
    pub mix: [f32; GROUPS],
    /// The levels the playing voices were last sent at (a change resends unpositioned voices).
    mix_sent: [f32; GROUPS],
}

impl Default for SoundManager {
    fn default() -> Self {
        let mut slots = [None; SLOTS];
        slots[MAIN] = Some(347);
        Self { slots, loaded: Default::default(), voices: Vec::new(), next: 1, default_volume: 1024, requests: Vec::new(), listener: Listener::default(), more_listeners: Vec::new(), gain: 1.0, mix: [1.0; GROUPS], mix_sent: [1.0; GROUPS] }
    }
}

/// The weapon slot's block: Tor 461 + (sword - 98), Roberta 469 + (wand - 111); 466 when the
/// index is negative or there is no weapon.
pub fn weapon_block(roberta: bool, weapon: Option<u16>) -> u32 {
    let base = if roberta { (469, 111) } else { (461, 98) };
    match weapon.map(|w| w as i32 - base.1) {
        Some(k) if k >= 0 => (base.0 + k) as u32,
        _ => 466,
    }
}

/// The shield slot's block: Tor 455 + (shield - 105), 456 with none; Roberta always 459.
pub fn shield_block(roberta: bool, shield: Option<u16>) -> u32 {
    if roberta {
        return 459;
    }
    match shield {
        Some(s) => (455 + s as i32 - 105) as u32,
        None => 456,
    }
}

/// The power slot's block: 477 + (weapon Mote - 160), 485 with none.
pub fn power_block(mote: Option<u16>) -> u32 {
    match mote.map(|m| m as i32 - 160) {
        Some(k) if k >= 0 => (477 + k) as u32,
        _ => 485,
    }
}

impl SoundManager {
    /// A base volume scaled by its group's mixer level.
    fn mixed(&self, base: i32, group: usize) -> i32 {
        let level = self.mix.get(group).copied().unwrap_or(1.0).clamp(0.0, 1.0);
        if level >= 1.0 { base } else { (base as f32 * level) as i32 }
    }

    /// The cue call (Cue playback rules 2 to 10). Returns whether a voice started.
    pub fn play(&mut self, slot: usize, cue: i32, how: Play) -> bool {
        let Some(block) = self.slots.get(slot).copied().flatten() else { return false };
        if !self.loaded.contains(&block) || cue < 0 {
            return false;
        }
        let base = how.volume.unwrap_or(self.default_volume);
        let base = if self.gain >= 1.0 { base } else { (base as f32 * self.gain.max(0.0)) as i32 };
        let group = how.group.unwrap_or(if slot == VOICE { VOICES } else { EFFECTS });
        if self.mixed(base, group) < 1 {
            return false;
        }
        let matches = |v: &Voice| v.block == block && v.cue == cue && (how.emitter.is_none() || if how.owner.is_some() { v.owner == how.owner } else { v.emitter == how.emitter });
        if how.do_not_restart && self.voices.iter().any(matches) {
            return false;
        }
        let mode = if how.keep_alive {
            Mode::KeepAlive
        } else if how.looped {
            Mode::Loop
        } else {
            Mode::OneShot
        };
        if self.voices.len() >= POOL {
            return false;
        }
        let (r, r0) = how.radius.filter(|x| x.0 > 0.0).unwrap_or((RADIUS, 0.0));
        let heard = self.mixed(base, group);
        let (volume, pan) = match how.emitter {
            Some(e) => match loudest(&self.listener, &self.more_listeners, e, heard, r, r0) {
                Some((v, pan)) => (v, Some(pan)),
                None => return false,
            },
            None => (heard, None),
        };
        let id = self.next;
        self.next += 1;
        self.voices.push(Voice { id, slot, block, cue, emitter: how.emitter, owner: how.owner, base, r, r0, mode, counter: 4, group, stopped: None });
        self.requests.push(Request::Play { id, block, cue, volume, pan });
        true
    }

    /// The same-voice test for a slot, cue and emitter.
    pub fn has(&self, slot: usize, cue: i32, emitter: Option<[f32; 3]>) -> bool {
        let block = self.slots.get(slot).copied().flatten();
        self.voices.iter().any(|v| Some(v.block) == block && v.cue == cue && (emitter.is_none() || v.emitter == emitter))
    }

    /// A keep-alive refresh: the matching voice's counter goes up by 1; with none, a start. A
    /// matching voice that has been told to stop takes the refresh and starts nothing.
    pub fn keep_alive(&mut self, slot: usize, cue: i32, emitter: Option<[f32; 3]>) {
        let block = self.slots.get(slot).copied().flatten();
        match self.voices.iter_mut().find(|v| Some(v.block) == block && v.cue == cue && (emitter.is_none() || v.emitter == emitter)) {
            Some(v) => v.counter += 1,
            None => {
                self.play(slot, cue, Play { emitter, do_not_restart: true, keep_alive: true, ..Default::default() });
            }
        }
    }

    /// A keep-alive refresh for a character's own voice (creature animation sounds): the voice
    /// is found by its owner, whatever the character's position now, and its emitter moves
    /// with it; with none, a start. Before, the test compared positions, so a moving creature's
    /// keep-alive cue never found its voice and started again every tick (user report 171).
    pub fn keep_alive_owned(&mut self, slot: usize, cue: i32, at: [f32; 3], owner: u64) {
        let block = self.slots.get(slot).copied().flatten();
        match self.voices.iter_mut().find(|v| Some(v.block) == block && v.cue == cue && v.owner == Some(owner)) {
            Some(v) => {
                v.counter += 1;
                v.emitter = Some(at);
            }
            None => {
                self.play(slot, cue, Play { emitter: Some(at), owner: Some(owner), do_not_restart: true, keep_alive: true, ..Default::default() });
            }
        }
    }

    /// Move the emitter of every voice of `owner` to `at`. A voice started with a pointer to a
    /// moving point keeps the pointer and reads it on each update (SPEC-0030 row 223), so a cue
    /// played at an animated object's reference centre (row 26) follows the object, and the
    /// voice update stops it once the object is out of range (SPEC-0031 Per-frame voice update).
    pub fn move_owned(&mut self, owner: u64, at: [f32; 3]) {
        for v in self.voices.iter_mut().filter(|v| v.owner == Some(owner)) {
            v.emitter = Some(at);
        }
    }

    /// The owners of the voices whose owner lies in `range` (each once).
    pub fn owners_in(&self, range: std::ops::Range<u64>) -> Vec<u64> {
        let mut out: Vec<u64> = self.voices.iter().filter_map(|v| v.owner).filter(|o| range.contains(o)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Stop the first voice of a slot and cue that belongs to `owner` (KillSound with a moving
    /// emitter: the voice is found by its owner, wherever the point is now).
    pub fn stop_owned(&mut self, slot: usize, cue: i32, owner: u64) {
        let block = self.slots.get(slot).copied().flatten();
        if let Some(k) = self.voices.iter().position(|v| v.stopped.is_none() && Some(v.block) == block && v.cue == cue && v.owner == Some(owner)) {
            self.stop_voice(k);
        }
    }

    /// The emitters of `owner`'s voices (diagnostic).
    pub fn owned_emitters(&self, owner: u64) -> Vec<[f32; 3]> {
        self.voices.iter().filter(|v| v.owner == Some(owner)).filter_map(|v| v.emitter).collect()
    }

    /// VisitLoopSound: refresh the matching voice's keep-alive counter; false where there is none (it starts nothing).
    pub fn refresh(&mut self, slot: usize, cue: i32, emitter: Option<[f32; 3]>) -> bool {
        let block = self.slots.get(slot).copied().flatten();
        if let Some(v) = self.voices.iter_mut().find(|v| Some(v.block) == block && v.cue == cue && (emitter.is_none() || v.emitter == emitter)) {
            v.counter += 1;
            return true;
        }
        false
    }

    /// Stop the first matching voice of a slot (KillSound; the same-voice test).
    pub fn stop(&mut self, slot: usize, cue: i32, emitter: Option<[f32; 3]>) {
        let block = self.slots.get(slot).copied().flatten();
        if let Some(k) = self.voices.iter().position(|v| v.stopped.is_none() && Some(v.block) == block && v.cue == cue && (emitter.is_none() || v.emitter == emitter)) {
            self.stop_voice(k);
        }
    }

    /// Tell voice `k` to stop: the stop request, and the record kept until the driver reports
    /// the end (SPEC-0031 Per-frame voice update).
    fn stop_voice(&mut self, k: usize) {
        let v = &mut self.voices[k];
        v.stopped = Some(0);
        self.requests.push(Request::Stop { id: v.id });
    }

    /// Cut every voice, with none of the cues' stop sounds (SPEC-0009 World-load audio reset; SPEC-0031 stop records).
    pub fn stop_all(&mut self) {
        for v in std::mem::take(&mut self.voices) {
            self.requests.push(Request::Cut { id: v.id });
        }
    }

    /// Online play (this build's feature): where voice `id` sounds from, with its base volume and
    /// radii (None for a voice with no emitter), so a second computer can hear it from its own
    /// listener.
    pub fn source(&self, id: usize) -> Option<([f32; 3], i32, f32, f32)> {
        self.voices.iter().find(|v| v.id == id).and_then(|v| Some((v.emitter?, self.mixed(v.base, v.group), v.r, v.r0)))
    }

    /// Voices the driver never started (its block not loaded yet, or the cue refused): forgotten
    /// whatever their mode. This build's glue: before, such a voice, never started and so never
    /// finished, was kept and sent a volume and pan every pass for good (20 minutes of play piled
    /// up about 40 of them).
    pub fn not_started(&mut self, ids: &[usize]) {
        if !ids.is_empty() {
            self.voices.retain(|v| !ids.contains(&v.id));
        }
    }

    /// The per-pass voice update: drop voices the driver finished, count keep-alive voices down
    /// (stopped below 1), and resend each positioned voice's volume and pan (stopped out of
    /// range unless it loops).
    pub fn update(&mut self, finished: &[usize]) {
        self.voices.retain(|v| !finished.contains(&v.id) || v.mode == Mode::Loop);
        let listener = self.listener;
        let more = std::mem::take(&mut self.more_listeners);
        let mut stops = Vec::new();
        let mut sets = Vec::new();
        let mix = self.mix.map(|l| l.clamp(0.0, 1.0));
        let mixed = |base: i32, group: usize| {
            let level = mix.get(group).copied().unwrap_or(1.0);
            if level >= 1.0 { base } else { (base as f32 * level) as i32 }
        };
        // A mixer change: the unpositioned voices are resent at their new volume (the
        // positioned ones are resent below every pass).
        let remix = mix != self.mix_sent;
        self.mix_sent = mix;
        // A stopped voice's record stays until the driver reports its end (SPEC-0031); a record
        // with no report after STOP_HOLD updates is freed (this build's guard for a driver that
        // never answers, such as a run with no audio device; the original frees a stop on a
        // voice with no driver sound after its third retry).
        for v in &mut self.voices {
            if let Some(n) = &mut v.stopped {
                *n += 1;
                continue;
            }
            if v.mode == Mode::KeepAlive {
                v.counter -= 1;
                if v.counter < 1 {
                    stops.push(v.id);
                    continue;
                }
            }
            let heard = mixed(v.base, v.group);
            if let Some(e) = v.emitter {
                match loudest(&listener, &more, e, heard, v.r, v.r0) {
                    Some((vol, pan)) => sets.push((v.id, vol, Some(pan))),
                    _ if v.mode == Mode::Loop => {}
                    _ => stops.push(v.id),
                }
            } else if remix {
                sets.push((v.id, heard, None));
            }
        }
        self.more_listeners = more;
        self.voices.retain(|v| v.stopped.is_none_or(|n| n < STOP_HOLD));
        for v in self.voices.iter_mut().filter(|v| stops.contains(&v.id)) {
            v.stopped = Some(0);
        }
        self.requests.extend(stops.into_iter().map(|id| Request::Stop { id }));
        self.requests.extend(sets.into_iter().map(|(id, volume, pan)| Request::Set { id, volume, pan }));
    }

    /// The voices started so far (diagnostic), and the id the next voice started takes.
    pub fn started(&self) -> usize {
        self.next
    }

    /// The voices started from now on are numbered from `base` at the least (this build's
    /// online joiner: its own player's sounds go to its sound driver beside the host's, whose
    /// ids come as 32-bit numbers, so its own are numbered above them).
    pub fn ids_from(&mut self, base: usize) {
        self.next = self.next.max(base);
    }

    /// The voices not told to stop.
    pub fn voices(&self) -> usize {
        self.voices.iter().filter(|v| v.stopped.is_none()).count()
    }
}

/// The volume and pan of a positioned sound from the listener that hears it loudest (`first`
/// on a tie): None when none hears it.
fn loudest(first: &Listener, more: &[Listener], emitter: [f32; 3], v: i32, r: f32, r0: f32) -> Option<(i32, i32)> {
    let mut best: Option<(i32, &Listener)> = None;
    for l in std::iter::once(first).chain(more) {
        if let Some(vol) = l.volume(emitter, v, r, r0).filter(|&x| x > 0) {
            if best.is_none_or(|(b, _)| vol > b) {
                best = Some((vol, l));
            }
        }
    }
    best.map(|(vol, l)| (vol, l.pan(emitter)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level() -> Listener {
        // A camera at the origin facing +z (rows right, up, forward) puts the listener 5 ahead.
        Listener::from_camera([0.0, 0.0, -5.0], [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
    }

    /// Split screen's Players 2 to 4 volume: a voice started under a gain plays at that share,
    /// placed or not, and keeps it on the updates; at 0 none starts; back at 1.0, full again.
    #[test]
    fn gain_scales_the_voices_started_under_it() {
        let mut m = SoundManager { listener: level(), ..Default::default() };
        m.loaded.insert(347);
        let placed = [10.0, 0.0, 0.0];
        let full = level().volume(placed, 1024, RADIUS, 0.0).unwrap();
        m.gain = 0.5;
        assert!(m.play(MAIN, 5, Play::default()));
        assert!(m.play(MAIN, 6, Play { emitter: Some(placed), ..Default::default() }));
        let vols: Vec<i32> = m.requests.iter().filter_map(|r| if let Request::Play { volume, .. } = r { Some(*volume) } else { None }).collect();
        assert_eq!(vols, [512, level().volume(placed, 512, RADIUS, 0.0).unwrap()]);
        m.gain = 0.0;
        assert!(!m.play(MAIN, 7, Play::default()), "silent: not started");
        m.gain = 1.0;
        m.requests.clear();
        m.update(&[]);
        assert_eq!(m.requests, [Request::Set { id: 2, volume: level().volume(placed, 512, RADIUS, 0.0).unwrap(), pan: Some(level().pan(placed)) }], "the placed voice keeps its share");
        assert!(m.play(MAIN, 8, Play { emitter: Some(placed), ..Default::default() }));
        assert!(matches!(m.requests.last(), Some(Request::Play { volume, .. }) if *volume == full));
    }

    /// Split screen: a sound by player 2's view, out of player 1's hearing, is heard from player
    /// 2's (its volume and side), and stays heard on the next update; without player 2's
    /// listener it never starts. Between the two, the louder one hears it.
    #[test]
    fn split_screen_hears_from_the_nearest_player() {
        // Player 2's camera 300 along x, facing +z as player 1's: its listener at (300, 0, 0).
        let p2 = Listener::from_camera([300.0, 0.0, -5.0], level().rows);
        let e = [297.0, 0.0, 0.0];
        let (v2, pan2) = (p2.volume(e, 1024, RADIUS, 0.0).unwrap(), p2.pan(e));
        assert!(level().volume(e, 1024, RADIUS, 0.0).is_none() && v2 > 1000 && pan2 != level().pan(e), "out of player 1's hearing, loud and on the other side for player 2");
        let mut alone = SoundManager { listener: level(), ..Default::default() };
        alone.loaded.insert(347);
        assert!(!alone.play(MAIN, 5, Play { emitter: Some(e), ..Default::default() }), "player 1 alone does not hear it");
        let mut m = SoundManager { listener: level(), more_listeners: vec![p2], ..Default::default() };
        m.loaded.insert(347);
        assert!(m.play(MAIN, 5, Play { emitter: Some(e), ..Default::default() }));
        let Some(Request::Play { volume, pan, .. }) = m.requests.last().cloned() else { panic!("a play") };
        assert_eq!((volume, pan), (v2, Some(pan2)));
        m.requests.clear();
        m.update(&[]);
        assert_eq!(m.requests, [Request::Set { id: 1, volume: v2, pan: Some(pan2) }], "kept, from player 2's");
        assert_eq!(m.more_listeners.len(), 1, "the listeners stay after the update");
        // 40 from player 1 and 260 from player 2: player 1's volume and side.
        let near1 = [-40.0, 0.0, 0.0];
        assert!(m.play(MAIN, 6, Play { emitter: Some(near1), ..Default::default() }));
        let Some(Request::Play { volume, pan, .. }) = m.requests.last().cloned() else { panic!("a play") };
        assert_eq!((volume, pan), (level().volume(near1, 1024, RADIUS, 0.0).unwrap(), Some(level().pan(near1))));
    }

    /// Report 259: a cue played at a moving object's centre follows it, and stops once the
    /// object is out of range; another owner's voice stays where it is.
    #[test]
    fn an_owned_voice_follows_its_point() {
        let mut m = SoundManager { listener: level(), ..Default::default() };
        m.loaded.insert(347);
        assert!(m.play(MAIN, 5, Play { emitter: Some([10.0, 0.0, 0.0]), owner: Some(7), ..Default::default() }));
        assert!(m.play(MAIN, 5, Play { emitter: Some([20.0, 0.0, 0.0]), owner: Some(8), ..Default::default() }));
        m.update(&[]);
        assert_eq!(m.voices(), 2);
        m.move_owned(7, [0.0, 0.0, 150.0]);
        assert_eq!((m.owned_emitters(7), m.owned_emitters(8)), (vec![[0.0, 0.0, 150.0]], vec![[20.0, 0.0, 0.0]]));
        m.update(&[]);
        assert_eq!(m.voices(), 2, "150 from the camera is still in range");
        m.move_owned(7, [0.0, 0.0, 300.0]);
        m.requests.clear();
        m.update(&[]);
        assert_eq!(m.voices(), 1);
        assert!(m.requests.iter().any(|r| matches!(r, Request::Stop { .. })));
    }

    /// A looping voice the driver never started is forgotten (no volume and pan sent for it
    /// again); a finished loop alone is kept.
    #[test]
    fn mixer_groups_scale_their_voices() {
        let mut m = SoundManager::default();
        m.loaded.insert(347);
        m.slots[VOICE] = Some(348);
        m.loaded.insert(348);
        m.mix = [0.5, 0.25, 0.0, 1.0];
        // Effects at half, the voice slot at a quarter, ambience off (refused), menu untouched.
        assert!(m.play(MAIN, 1, Play::default()));
        assert!(m.play(VOICE, 2, Play::default()));
        assert!(!m.play(MAIN, 3, Play { group: Some(AMBIENCE), ..Default::default() }));
        assert!(m.play(MAIN, 4, Play { volume: Some(1024), group: Some(MENU), ..Default::default() }));
        let volumes: Vec<i32> = m.requests.iter().filter_map(|r| match r { Request::Play { volume, .. } => Some(*volume), _ => None }).collect();
        assert_eq!(volumes, vec![512, 256, 1024]);
        // A level change resends the unpositioned voices at once; no change, nothing.
        m.requests.clear();
        m.update(&[]);
        m.requests.clear();
        m.mix[EFFECTS] = 1.0;
        m.update(&[]);
        assert!(m.requests.contains(&Request::Set { id: 1, volume: 1024, pan: None }), "{:?}", m.requests);
        m.requests.clear();
        m.update(&[]);
        assert!(m.requests.is_empty());
    }

    /// A moving creature's keep-alive cue (user report 171): refreshed each tick from a new
    /// position, it keeps its one voice, which follows the creature; a second creature's
    /// refresh starts a voice of its own.
    #[test]
    fn a_moving_keep_alive_voice_is_found_by_its_owner() {
        let mut m = SoundManager::default();
        m.loaded.insert(347);
        m.listener = level();
        for k in 0..30 {
            m.keep_alive_owned(MAIN, 5, [k as f32 * 0.3, 0.0, 0.0], 7);
            m.update(&[]);
        }
        let starts = m.requests.iter().filter(|r| matches!(r, Request::Play { .. })).count();
        assert_eq!((starts, m.voices()), (1, 1));
        assert_eq!(m.voices.first().and_then(|v| v.emitter), Some([29.0 * 0.3, 0.0, 0.0]));
        m.keep_alive_owned(MAIN, 5, [1.0, 0.0, 0.0], 8);
        assert_eq!(m.voices(), 2);
        // Unrefreshed, the voices stop after four updates.
        for _ in 0..4 {
            m.update(&[]);
        }
        assert_eq!(m.voices(), 0);
    }

    #[test]
    fn a_voice_never_started_is_forgotten() {
        let mut m = SoundManager::default();
        m.loaded.insert(347);
        m.listener = level();
        assert!(m.play(MAIN, 3, Play { emitter: Some([0.0, 0.0, 0.0]), looped: true, ..Default::default() }));
        let Some(Request::Play { id, .. }) = m.requests.first().copied() else { panic!() };
        m.requests.clear();
        m.update(&[id]);
        assert_eq!(m.voices(), 1, "a finished loop stays");
        m.not_started(&[id]);
        m.requests.clear();
        m.update(&[]);
        assert_eq!(m.voices(), 0);
        assert!(m.requests.is_empty(), "no volume or pan for a forgotten voice");
    }

    #[test]
    fn positional_volume_and_pan() {
        let l = level();
        let at = |d: f32| [d, 0.0, 0.0];
        assert_eq!(l.volume(at(0.0), 1024, 200.0, 0.0), Some(1024));
        assert_eq!(l.volume(at(50.0), 1024, 200.0, 0.0), Some(768));
        assert_eq!(l.volume(at(100.0), 1024, 200.0, 0.0), Some(512));
        assert_eq!(l.volume(at(199.9), 1024, 200.0, 0.0), Some(0));
        assert_eq!(l.volume(at(200.0), 1024, 200.0, 0.0), None);
        assert_eq!(l.volume(at(50.0), 768, 200.0, 0.0), Some(576));
        assert_eq!(l.volume(at(5.0), 768, 30.0, 10.0), Some(768));
        assert_eq!(l.volume(at(20.0), 768, 30.0, 10.0), Some(384));
        assert_eq!(l.volume(at(30.0), 768, 30.0, 10.0), None);
        // The original's pan: u = (1, 0, 0) gives 269; (-1, 0, 0) 89; (0, 0, 1) 179; (0, 0, -1) 359.
        let original = Listener { original_pan: true, ..l };
        for (u, p) in [([1.0, 0.0, 0.0], 269), ([-1.0, 0.0, 0.0], 89), ([0.0, 0.0, 1.0], 179), ([0.0, 0.0, -1.0], 359)] {
            assert_eq!(original.pan(u), p);
        }
        // This build's, looking along +z (the screen's right is -x): -x is 90 (right), +x 270
        // (left), ahead 0, behind 180 (the listener is 5 ahead of the camera at the origin).
        for (u, p) in [([-1.0, 0.0, 0.0], 90), ([1.0, 0.0, 0.0], 270), ([0.0, 0.0, 1.0], 0), ([0.0, 0.0, -10.0], 180)] {
            assert_eq!(l.pan(u), p, "{u:?}");
        }
        // Turned to look along +x, the screen's right is +z: a sound there is on the right.
        let turned = Listener::from_camera([0.0; 3], [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
        assert_eq!(turned.pan([5.0, 0.0, 3.0]), 90);
        assert_eq!(turned.pan([5.0, 0.0, -3.0]), 270);
    }

    #[test]
    fn slot_blocks() {
        assert_eq!(weapon_block(false, Some(100)), 463);
        assert_eq!(weapon_block(false, None), 466);
        assert_eq!(weapon_block(true, Some(111)), 469);
        assert_eq!(weapon_block(true, Some(118)), 476);
        assert_eq!(weapon_block(true, None), 466);
        assert_eq!(shield_block(false, Some(106)), 456);
        assert_eq!(shield_block(false, Some(110)), 460);
        assert_eq!(shield_block(false, None), 456);
        assert_eq!(shield_block(true, None), 459);
        assert_eq!((power_block(Some(160)), power_block(Some(173)), power_block(None)), (477, 490, 485));
    }

    #[test]
    fn ids_from_numbers_later_voices_from_the_base() {
        let mut m = SoundManager::default();
        m.loaded.insert(347);
        assert!(m.play(MAIN, 1, Play::default()));
        m.ids_from(1 << 20);
        assert!(m.play(MAIN, 2, Play::default()));
        m.ids_from(5);
        assert!(m.play(MAIN, 3, Play::default()));
        let ids: Vec<usize> = m.requests.iter().filter_map(|r| match r {
            Request::Play { id, .. } => Some(*id),
            _ => None,
        }).collect();
        assert_eq!(ids, [1, 1 << 20, (1 << 20) + 1], "a lower base changes nothing");
    }

    #[test]
    fn a_stopped_voice_blocks_a_restart_until_its_end_is_reported() {
        // SPEC-0031 Per-frame voice update and the rope-gun reel loop: a refresh with an emitter
        // never matches the voice started with none, so the voice stops on its fourth update;
        // until the driver reports the end, the do-not-restart start makes nothing.
        let mut m = SoundManager { listener: level(), ..Default::default() };
        m.loaded.insert(347);
        let reel = |m: &mut SoundManager| {
            m.refresh(MAIN, 185, Some([1.0, 0.0, 0.0]));
            m.play(MAIN, 185, Play { do_not_restart: true, keep_alive: true, ..Default::default() })
        };
        assert!(reel(&mut m));
        let id = m.next - 1;
        for _ in 0..3 {
            m.update(&[]);
            assert!(!reel(&mut m));
        }
        m.update(&[]);
        assert_eq!(m.voices(), 0, "stopped on the fourth update");
        assert!(m.requests.contains(&Request::Stop { id }));
        assert!(!reel(&mut m), "the stopped record still counts");
        m.update(&[]);
        assert!(!reel(&mut m));
        m.update(&[id]);
        assert!(reel(&mut m), "the end report frees it");
        // With no report, the guard frees it.
        let id = m.next - 1;
        m.stop(MAIN, 185, None);
        for _ in 0..STOP_HOLD {
            assert!(!reel(&mut m));
            m.update(&[]);
        }
        assert!(reel(&mut m), "freed after {STOP_HOLD} updates (voice {id})");
    }

    #[test]
    fn cue_call_rules_and_keep_alive() {
        let mut m = SoundManager { listener: level(), ..Default::default() };
        // Not loaded, a negative cue, an empty slot: nothing plays.
        assert!(!m.play(MAIN, 5, Play::default()));
        m.loaded.insert(347);
        assert!(!m.play(MAIN, -1, Play::default()));
        assert!(!m.play(WEAPON, 0, Play::default()));
        assert!(m.play(MAIN, 5, Play::default()));
        let five = m.next - 1;
        // Do not restart while a matching voice plays.
        assert!(!m.play(MAIN, 5, Play { do_not_restart: true, ..Default::default() }));
        // Out of range does not start.
        assert!(!m.play(MAIN, 6, Play { emitter: Some([300.0, 0.0, 0.0]), ..Default::default() }));
        // A volume of 0 is refused.
        assert!(!m.play(MAIN, 6, Play { volume: Some(0), ..Default::default() }));
        // Keep-alive: four updates without a refresh stop it on the fourth.
        m.requests.clear();
        m.keep_alive(MAIN, 168, None);
        for _ in 0..3 {
            m.update(&[]);
        }
        assert_eq!(m.voices(), 2);
        m.update(&[]);
        assert_eq!(m.voices(), 1);
        // VisitLoopSound refreshes without starting; KillSound stops the matching voice.
        m.refresh(MAIN, 200, None);
        assert_eq!(m.voices(), 1);
        m.loaded.insert(347);
        m.stop(MAIN, 5, Some([1.0, 2.0, 3.0]));
        assert_eq!(m.voices(), 1, "a different emitter does not match");
        m.stop(MAIN, 5, None);
        assert_eq!(m.voices(), 0);
        // The stopped records go when the driver reports their ends.
        let ended: Vec<usize> = (0..m.next).collect();
        m.update(&ended);
        assert_eq!(m.voices.len(), 0);
        let _ = five;
        // A refresh each pass keeps it.
        m.keep_alive(MAIN, 168, None);
        for _ in 0..10 {
            m.keep_alive(MAIN, 168, None);
            m.update(&[]);
        }
        assert_eq!(m.voices(), 1);
    }
}
