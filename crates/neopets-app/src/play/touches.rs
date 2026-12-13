//! Hits and touches (docs/EDITOR-ROADMAP.md part 90; this build's own, for the minigames anyone can make): the hero's
//! blows (the ones part 39's targets and part 53's hit switches take: `Play::user_hit_segments`) counted on the added
//! things they meet, for the `hit PIECE [times N]` trigger and the `hits` test, and the `touch A B` trigger's things
//! meeting. `neopets_sim::touch` has the bodies and the meeting; this file finds the things and tells the events.
//!
//! A touch or hit event's actions name its piece; the thing that touched or was hit is put in its place there
//! (`World::event_by`, used by `Play::named_as`): a copy (part 89) or a list's piece (part 88). The counts and the
//! touches go when the mode on is retried (part 91) and when the hero leaves the world (a new `World`).
use super::*;
use neopets_sim::level_edit::{Happening, Toucher, Trigger};
use neopets_sim::touch::{self as tc, Body};
use std::collections::BTreeSet;

/// How far from a blow's start a thing is looked at: a swing's edges and a shot's or power's path in a tick are short.
const BLOW_NEAR: f32 = 12.0;
/// The id a touch's hero side has in `World::touching`: player 1 this, each other player one less.
const HERO_MARK: u32 = u32::MAX;

impl Play {
    /// The things piece `id` stands for, for hits and touches: the piece, or a list's pieces (with the copies in it),
    /// and each one's copies.
    pub(super) fn things_of(&self, id: u32) -> Vec<u32> {
        let pieces = self.world.user_lists.get(&id).cloned().unwrap_or_else(|| vec![id]);
        let mut out = Vec::new();
        for p in pieces {
            if !out.contains(&p) {
                out.push(p);
            }
            for s in self.world.spawned.of(p) {
                if !out.contains(&s.id) {
                    out.push(s.id);
                }
            }
        }
        out
    }

    /// Whether added thing `id` is in play here: there, not hidden, not picked up or defeated and gone.
    fn added_in_play(&self, id: u32) -> bool {
        self.world.added.get(&id).is_some_and(|a| !a.hidden) && !matches!(self.added_here.get(&(self.world.pack, id)), Some(AddedState::Gone(..)))
    }

    /// The body thing `id` touches with now, if it is in play: an added thing (a character its own body where it
    /// stands, anything else the 2 by 3 box), an effect that plays, a point or a block.
    fn touch_body(&self, id: u32) -> Option<Body> {
        if self.world.added.contains_key(&id) {
            if !self.added_in_play(id) {
                return None;
            }
            let at = self.user_place(id)?;
            let row = self.added_handle(id).and_then(|h| self.characters.iter().find(|c| c.id == h)).and_then(|c| c.row);
            let size = row.map_or(tc::THING_BODY, |r| [2.0 * r.radius, r.height, 2.0 * r.radius]);
            return Some(Body::new(at, size));
        }
        if let Some(e) = self.world.user_effects.get(&id) {
            let plays = self.world.effects_on.contains(&id) || self.world.spawned.get(id).is_some();
            return plays.then(|| Body::new(e.place.at, tc::THING_BODY));
        }
        self.user_place(id).map(|at| Body::new(at, tc::THING_BODY))
    }

    /// One side of a touch: each player's body (the hero), or the things a piece stands for that are in play.
    fn toucher_bodies(&self, side: Toucher, feet: &[[f32; 3]]) -> Vec<(u32, Body)> {
        match side {
            Toucher::Hero => feet.iter().enumerate().map(|(k, &f)| (HERO_MARK - k as u32, Body::new(f, tc::HERO_BODY))).collect(),
            Toucher::Piece(id) => self.things_of(id).into_iter().filter_map(|t| self.touch_body(t).map(|b| (t, b))).collect(),
        }
    }

    /// Part 90, each events step: each `touch` event's two sides looked at (`feet`, every player's), and the event told
    /// as a pair comes to touch that didn't last step (the thing that touched kept for its actions). An event's first
    /// look only notes what touches already, as an area's first look notes who stands in it.
    pub(super) fn touches_step(&mut self, feet: &[[f32; 3]], happened: &mut Vec<Happening>) {
        let touches: Vec<(u32, Toucher, Toucher, f32)> = self
            .world
            .user_events
            .iter()
            .filter_map(|(&id, e)| if let Trigger::Touch { a, b, within_cm } = e.trigger { Some((id, a, b, within_cm.map_or(0.0, |cm| cm as f32 / 100.0))) } else { None })
            .collect();
        if touches.is_empty() {
            self.world.touching.clear();
            return;
        }
        let trace = crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some();
        for (eid, a, b, within) in touches {
            let (sa, sb) = (self.toucher_bodies(a, feet), self.toucher_bodies(b, feet));
            let mut now = BTreeSet::new();
            for &(ia, ba) in &sa {
                for &(ib, bb) in sb.iter().filter(|(ib, _)| *ib != ia) {
                    if tc::touching(ba, bb, within + tc::TOUCH_SLACK) {
                        now.insert((ia, ib));
                    }
                }
            }
            let Some(was) = self.world.touching.insert(eid, now.clone()) else { continue };
            let Some(&(ia, ib)) = now.difference(&was).next() else { continue };
            // The piece the actions name, and the thing that touched: B's, or A's when B is the hero.
            let by = match (a, b) {
                (_, Toucher::Piece(n)) => (n, ib),
                (Toucher::Piece(n), Toucher::Hero) => (n, ia),
                (Toucher::Hero, Toucher::Hero) => continue,
            };
            happened.push(Happening::Touched(eid));
            self.world.event_by.insert(eid, by);
            if trace {
                println!("      TOUCH event {eid}: {} with {} on tick {}", touch_word(ia), touch_word(ib), self.ticks);
            }
        }
    }

    /// Part 90: the added things a blow meets (`user_hit_segments`), each counted once an attack (`melee`), or once
    /// each time a shot or power comes into it.
    pub(super) fn piece_hit_segments(&mut self, segments: &[([f32; 3], [f32; 3])], melee: bool) {
        let Some(&(near, _)) = segments.first() else { return };
        let met: Vec<u32> = self
            .world
            .added
            .keys()
            .copied()
            .filter(|&id| self.added_in_play(id))
            .filter_map(|id| self.user_place(id).map(|at| (id, at)))
            .filter(|(_, at)| (0..3).map(|k| (at[k] - near[k]).powi(2)).sum::<f32>() < BLOW_NEAR * BLOW_NEAR)
            .filter(|(_, at)| tc::blow_meets(segments, |p| Body::new(*at, tc::THING_BODY).contains(p)))
            .map(|(id, _)| id)
            .collect();
        let who = self.stepping();
        let tick = self.ticks;
        for t in met {
            let fresh = if melee {
                self.world.piece_blows.insert((who, t))
            } else {
                self.world.shot_met.insert((who, t), tick).is_none_or(|last| last + 1 < tick)
            };
            if fresh {
                self.piece_hit(t);
            }
        }
    }

    /// Thing `t` (a piece or a copy) hit once: counted on it and on its piece, and the `hit` events naming its piece
    /// (or a list it or its piece is in) told when its count reaches their times.
    fn piece_hit(&mut self, t: u32) {
        let source = self.world.spawned.source_of(t).unwrap_or(t);
        *self.world.piece_hits.entry(source).or_default() += 1;
        let n = {
            let c = self.world.thing_hits.entry(t).or_default();
            *c += 1;
            *c
        };
        if crate::envs::var_os("NEOPETS_TRACE_EVENTS").is_some() {
            let of = if source != t { format!(" (of {source})") } else { String::new() };
            println!("      HIT piece {t}{of}: {n} on tick {}", self.ticks);
        }
        self.test_note(format!("piece {t} hit ({n})"));
        let lists = &self.world.user_lists;
        let names = |id: u32| id == source || lists.get(&id).is_some_and(|m| m.contains(&t) || m.contains(&source));
        let runs: Vec<(u32, u32)> = self
            .world
            .user_events
            .iter()
            .filter_map(|(&eid, e)| if let Trigger::HitPiece { id, times } = e.trigger { (names(id) && tc::hit_runs(n, times)).then_some((eid, id)) } else { None })
            .collect();
        self.world.struck.extend(runs.into_iter().map(|(eid, id)| (eid, id, t)));
    }

    /// Part 90, each events step: the `hit` events this tick's hits ran, told (the thing hit kept for their actions).
    pub(super) fn struck_step(&mut self, happened: &mut Vec<Happening>) {
        for (eid, named, t) in std::mem::take(&mut self.world.struck) {
            happened.push(Happening::Struck(eid));
            self.world.event_by.insert(eid, (named, t));
        }
    }

    /// How many times piece `id` and its copies have been hit this visit (the `hits` test).
    pub(super) fn hits_on(&self, id: u32) -> i32 {
        self.world.piece_hits.get(&id).copied().unwrap_or(0).min(i32::MAX as u32) as i32
    }

    /// Part 90: the hits and touches forgotten (the mode on retried from its end screen, part 91).
    pub(super) fn hits_reset(&mut self) {
        let w = &mut self.world;
        w.piece_hits.clear();
        w.thing_hits.clear();
        w.piece_blows.clear();
        w.shot_met.clear();
        w.struck.clear();
        w.touching.clear();
        w.event_by.clear();
    }

    /// The script's `hits`: the hits counted on each piece, then the things each touch event's sides touch now.
    pub fn hits_report(&self) -> String {
        let hits: Vec<String> = self.world.piece_hits.iter().map(|(id, n)| format!("{id}={n}")).collect();
        let touching: Vec<String> = self
            .world
            .touching
            .iter()
            .filter(|(_, pairs)| !pairs.is_empty())
            .map(|(eid, pairs)| format!("event {eid}: {}", pairs.iter().map(|&(a, b)| format!("{} with {}", touch_word(a), touch_word(b))).collect::<Vec<_>>().join(", ")))
            .collect();
        format!(
            "hits {} | touching {}",
            if hits.is_empty() { "none".to_string() } else { hits.join(" ") },
            if touching.is_empty() { "none".to_string() } else { touching.join("; ") }
        )
    }
}

/// A thing in a touch as the trace and the script name it: the hero (player 2 and on by number), or its id.
fn touch_word(id: u32) -> String {
    match HERO_MARK - id {
        0 => "hero".to_string(),
        k @ 1..=7 => format!("player {}", k + 1),
        _ => id.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neopets_sim::level_edit as le;

    #[test]
    fn touch_words_name_the_players_and_pieces() {
        assert_eq!(touch_word(HERO_MARK), "hero");
        assert_eq!(touch_word(HERO_MARK - 1), "player 2");
        assert_eq!(touch_word(3_000_000_000), "3000000000");
        assert_eq!(touch_word(30), "30");
    }

    #[test]
    fn a_touch_side_is_the_hero_or_a_piece() {
        assert_eq!(le::trigger_text(&Trigger::Touch { a: Toucher::Hero, b: Toucher::Piece(30), within_cm: None }), "touch hero 30");
    }
}
