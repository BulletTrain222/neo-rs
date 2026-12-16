//! The level editor's puzzle pieces in play (docs/EDITOR-ROADMAP.md part 53; the pieces are this build's own level
//! editor's, their rules in `neopets_sim::puzzle`): push blocks joined to the world's blocks after its own (SPEC-0048
//! Movable blocks: the hero's grab, pushes and pulls, the clearance tests, the footprint step with the block's room as
//! its patch), pressure plates (the game's moving-rectangle contacts, for the hero and for blocks), hit switches
//! struck as the level's hit areas are, statues Square turns as SPEC-0041's 1353 statues turn, gates carried by `once`
//! movers (part 45) that their switches or actions open and shut, and reaction objects run as SPEC-0048's kind-5
//! group runs (its idle look looped, its reaction played once when set off, a set-off during a run left out).

use super::*;
use neopets_sim::level_edit::{self as le, BlockDo, GateDo, Happening, Piece, Puzzle, PuzzleKind};
use neopets_sim::puzzle as pz;
use std::collections::{BTreeMap, BTreeSet};

/// The level's puzzle pieces here and how each stands.
#[derive(Clone, Debug, Default)]
pub struct Puzzles {
    /// The pieces, by id.
    pub pieces: BTreeMap<u32, Puzzle>,
    /// How many of the world's `blocks` are its own (the level's blocks come after them), and each of those after's
    /// piece id, in order.
    pub own_blocks: Option<usize>,
    pub block_ids: Vec<u32>,
    pub plates: BTreeMap<u32, pz::Plate>,
    pub switches: BTreeMap<u32, pz::Switch>,
    pub statues: BTreeMap<u32, pz::Statue>,
    /// The statue whose turn holds the hero (Square turned it), until the turn's rest is over.
    pub holding: Option<u32>,
    /// Each gate's switches last tick (`puzzle::gate_wants`), and the end it last got to (true open, false shut).
    pub gate_by: BTreeMap<u32, Option<bool>>,
    pub gate_ends: BTreeMap<u32, bool>,
    /// The reactions under way (the ticks left of their reaction clips), and those whose idle clip is going.
    pub reacting: BTreeMap<u32, u32>,
    pub idling: BTreeSet<u32>,
    /// Where the pieces' added models rest, as their lines put them.
    pub rests: BTreeMap<u32, le::Place>,
}

impl Puzzles {
    /// Whether a plate, hit switch or statue is on (false for anything else).
    pub fn switch_on(&self, id: u32) -> bool {
        self.plates.get(&id).map(|p| p.on).or_else(|| self.switches.get(&id).map(|s| s.on)).or_else(|| self.statues.get(&id).map(|s| s.on())).unwrap_or(false)
    }

    /// The index in the world's `blocks` of block piece `id`.
    pub fn block_index(&self, id: u32) -> Option<usize> {
        Some(self.own_blocks.unwrap_or(0) + self.block_ids.iter().position(|b| *b == id)?)
    }
}

/// How far round a hit switch's or a reaction's sides a blow meets it (this build's choice: its box keeps the hero
/// his radius away, and a swing's sword reaches little past that), and above and below.
const BLOW_REACH: f32 = 1.0;
const BLOW_REACH_UP: f32 = 0.3;

/// Whether a point is where a blow meets a hit switch or a reaction: its box grown by `BLOW_REACH` round its sides
/// and `BLOW_REACH_UP` above and below.
fn in_box(place: &le::Place, p: [f32; 3]) -> bool {
    let l = place.local(p);
    let [w, h, d] = place.size;
    l[0].abs() <= w * 0.5 + BLOW_REACH && (-BLOW_REACH_UP..=h + BLOW_REACH_UP).contains(&l[1]) && l[2].abs() <= d * 0.5 + BLOW_REACH
}

impl World {
    /// The level's puzzle pieces as the file has them (part 53; `apply_edits`, after the solids, rocks and climbing
    /// pieces, so that a block is put on them): each piece's state kept while it stays as it was; the blocks made
    /// from their pieces (placed on what `probe` finds) after the world's own; the plates, switches and statues as
    /// they start; the looks shown and hidden. The gates' boxes and movers are made with the solids and movers.
    pub(super) fn apply_puzzles(&mut self, edits: &le::Edits) {
        let pieces: BTreeMap<u32, Puzzle> = edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Puzzle(x) = p { Some((id, x.clone())) } else { None }).collect();
        let old = std::mem::take(&mut self.puzzles.pieces);
        let same = |id: &u32| old.get(id).is_some() && old.get(id) == pieces.get(id);
        // The blocks: an unchanged one keeps where it was pushed to.
        let own = (*self.puzzles.own_blocks.get_or_insert(self.blocks.len())).min(self.blocks.len());
        let kept: BTreeMap<u32, neopets_sim::block::Block> = self.puzzles.block_ids.iter().zip(self.blocks.iter().skip(own)).filter(|(id, _)| same(id)).map(|(id, b)| (*id, b.clone())).collect();
        let mut blocks = Vec::new();
        for (&id, x) in &pieces {
            let PuzzleKind::Block { room } = x.kind else { continue };
            let b = kept.get(&id).cloned().unwrap_or_else(|| pz::user_block(&x.place, room.map(|_| id), |a, b, c| self.block_floor(a, b, c)));
            blocks.push((id, b));
        }
        self.blocks.truncate(own);
        self.block_meshes.truncate(own);
        let p = &mut self.puzzles;
        p.block_ids = blocks.iter().map(|b| b.0).collect();
        for (_, b) in blocks {
            self.blocks.push(b);
            self.block_meshes.push(None);
        }
        p.plates.retain(|id, _| same(id));
        p.switches.retain(|id, _| same(id));
        p.statues.retain(|id, _| same(id));
        p.gate_by.retain(|id, _| same(id));
        p.gate_ends.retain(|id, _| same(id));
        p.reacting.retain(|id, _| same(id));
        p.idling.retain(|id| same(id));
        if p.holding.is_some_and(|id| !same(&id)) {
            p.holding = None;
        }
        p.rests.clear();
        for (&id, x) in &pieces {
            match &x.kind {
                PuzzleKind::Plate { .. } => {
                    p.plates.entry(id).or_default();
                }
                PuzzleKind::Switch { .. } => {
                    p.switches.entry(id).or_default();
                }
                PuzzleKind::Statue { start, .. } => {
                    p.statues.entry(id).or_insert_with(|| pz::Statue::new(*start));
                }
                PuzzleKind::Gate { open, .. } => {
                    p.gate_ends.entry(id).or_insert(*open);
                }
                _ => {}
            }
            for m in [x.model, x.other].into_iter().flatten() {
                if let Some(a) = self.added.get(&m) {
                    p.rests.insert(m, a.place);
                }
            }
        }
        // A reaction's look as it is idle: its reaction model hidden.
        for (id, x) in &pieces {
            if let (PuzzleKind::Reaction { .. }, Some(r)) = (&x.kind, x.other) {
                if !p.reacting.contains_key(id) {
                    if let Some(a) = self.added.get_mut(&r) {
                        a.hidden = true;
                    }
                }
            }
        }
        p.pieces = pieces;
    }

    /// The level's puzzle pieces' boxes (part 53, with the solids): a gate's (its mover carries it), a statue's and
    /// a hit switch's, each by its piece's id; invisible (the pieces' looks are drawn as theirs).
    pub(super) fn puzzle_solids(edits: &le::Edits) -> Vec<(u32, le::Solid)> {
        edits
            .pieces
            .iter()
            .filter_map(|(&id, p)| match p {
                Piece::Puzzle(x) => x.solid().map(|s| (id, s)),
                _ => None,
            })
            .collect()
    }
}

impl Play {
    /// Part 53, each tick before the events: the plates pressed and let go, the hit switches' busy time, the statues'
    /// turns, the gates their switches open and shut (and the ends they get to), the reactions' runs, the pieces'
    /// models put and shown; what changed sets off `switched` events.
    pub(super) fn puzzles_step(&mut self) {
        if self.world.puzzles.pieces.is_empty() {
            return;
        }
        let pieces = self.world.puzzles.pieces.clone();
        let feet = self.player.loco.position();
        // Every standing player's feet press a plate (co-op and online; found by the multiplayer sweep, 2026-12-15: only
        // player 1's did). NEOPETS_COOP_LEVEL=0 (diagnostic): player 1's alone, as before.
        let coop_level = crate::envs::var("NEOPETS_COOP_LEVEL").map_or(true, |v| v.trim() != "0");
        let others: Vec<[f32; 3]> = self.others.iter().filter(|o| coop_level && o.down.is_none()).map(|o| o.loco.position()).collect();
        let mut changed: Vec<(u32, bool, &'static str)> = Vec::new();
        for (&id, x) in &pieces {
            match &x.kind {
                PuzzleKind::Plate { by, stays } => {
                    let vol = pz::plate_volume(&x.place);
                    let pressed = std::iter::once(feet).chain(others.iter().copied()).any(|f| pz::plate_pressed(&vol, *by, Some(f), &self.world.blocks));
                    let p = self.world.puzzles.plates.entry(id).or_default();
                    if p.step(pressed, *stays) {
                        changed.push((id, p.on, if p.on { "pressed" } else { "let go" }));
                    }
                }
                PuzzleKind::Switch { .. } => self.world.puzzles.switches.entry(id).or_default().tick(),
                PuzzleKind::Statue { start, .. } => {
                    let s = self.world.puzzles.statues.entry(id).or_insert_with(|| pz::Statue::new(*start));
                    let was = s.on();
                    match s.tick() {
                        Some(true) => {
                            let (on, angle) = (s.on(), s.angle);
                            if crate::envs::var_os("NEOPETS_TRACE_PUZZLES").is_some() {
                                println!("      PUZZLE statue {id} turned to {angle} on tick {} (on {on})", self.ticks);
                            }
                            if on != was {
                                changed.push((id, on, "turned"));
                            }
                        }
                        Some(false) if self.world.puzzles.holding == Some(id) => self.world.puzzles.holding = None,
                        _ => {}
                    }
                }
                PuzzleKind::Gate { by, .. } => {
                    if !by.is_empty() {
                        let all = by.iter().all(|b| self.world.puzzles.switch_on(*b));
                        let want = pz::gate_wants(all, self.world.puzzles.gate_by.entry(id).or_insert(None));
                        if let Some(open) = want {
                            self.gate_go(id, if open { GateDo::Open } else { GateDo::Shut });
                        }
                    }
                    if let Some(end) = self.gate_end(id) {
                        let last = self.world.puzzles.gate_ends.insert(id, end);
                        if last != Some(end) {
                            changed.push((id, end, if end { "open" } else { "shut" }));
                        }
                    }
                }
                PuzzleKind::Reaction { .. } => {
                    if let Some(t) = self.world.puzzles.reacting.get_mut(&id) {
                        *t = t.saturating_sub(1);
                        if *t == 0 {
                            self.world.puzzles.reacting.remove(&id);
                            self.reaction_idle(id, x);
                            changed.push((id, false, "idle again"));
                        }
                    } else if !self.world.puzzles.idling.contains(&id) {
                        if let Some(m) = x.model.filter(|m| self.model_motion(*m).is_some()) {
                            self.world.added_anims.entry(m).or_default().looped(1.0);
                            self.world.puzzles.idling.insert(id);
                        }
                    }
                }
                PuzzleKind::Block { .. } => {}
            }
        }
        self.puzzle_models(&pieces);
        for (id, on, what) in changed {
            if crate::envs::var_os("NEOPETS_TRACE_PUZZLES").is_some() {
                println!("      PUZZLE {} {id} {what} on tick {}", pieces.get(&id).map_or("piece", |x| x.kind.word()), self.ticks);
            }
            self.happened.push(Happening::Switched { id, on });
        }
    }

    /// The pieces' added models where the pieces have them: a block's moved with it (hidden while it is off), a
    /// statue's turned with it, a plate's or hit switch's shown while it is off and its `on` model while it is on.
    fn puzzle_models(&mut self, pieces: &BTreeMap<u32, Puzzle>) {
        let w = &mut self.world;
        for (&id, x) in pieces {
            match &x.kind {
                PuzzleKind::Block { .. } => {
                    let (Some(m), Some(i)) = (x.model, w.puzzles.block_index(id)) else { continue };
                    let (Some(b), Some(rest)) = (w.blocks.get(i), w.puzzles.rests.get(&m)) else { continue };
                    let d = [b.position[0] - x.place.at[0], b.position[1] - x.place.at[1], b.position[2] - x.place.at[2]];
                    let place = le::Place { at: [rest.at[0] + d[0], rest.at[1] + d[1], rest.at[2] + d[2]], ..*rest };
                    let hidden = b.active == 0;
                    if let Some(a) = w.added.get_mut(&m) {
                        a.place = place;
                        a.hidden = hidden;
                    }
                }
                PuzzleKind::Statue { .. } => {
                    let (Some(m), Some(s)) = (x.model, w.puzzles.statues.get(&id)) else { continue };
                    let Some(rest) = w.puzzles.rests.get(&m) else { continue };
                    let place = pz::turned_about(rest, x.place.at, x.place.axes()[1], s.drawn());
                    if let Some(a) = w.added.get_mut(&m) {
                        a.place = place;
                    }
                }
                PuzzleKind::Plate { .. } | PuzzleKind::Switch { .. } => {
                    let on = w.puzzles.switch_on(id);
                    for (m, hide) in [(x.model, on && x.other.is_some()), (x.other, !on)] {
                        if let Some(a) = m.and_then(|m| w.added.get_mut(&m)) {
                            a.hidden = hide;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// An added model's disc clip, once its object is read.
    fn model_motion(&self, id: u32) -> Option<neopets_sim::object::Motion> {
        let le::Thing::Model { pack, object } = self.world.added.get(&id)?.thing else { return None };
        let s = self.model_solids.get(&(pack, object))?.as_ref()?;
        s.motion.clone()
    }

    /// The hero's blow (`user_hit_segments`' segments): the hit switches it meets flip, the reactions it meets are
    /// set off (a melee attack meets each once).
    pub(super) fn puzzle_hits(&mut self, segments: &[([f32; 3], [f32; 3])], melee: bool) {
        if self.world.puzzles.pieces.is_empty() {
            return;
        }
        let met: Vec<(u32, Puzzle)> = self
            .world
            .puzzles
            .pieces
            .iter()
            .filter(|(_, x)| matches!(x.kind, PuzzleKind::Switch { .. } | PuzzleKind::Reaction { .. }))
            .filter(|(_, x)| neopets_sim::touch::blow_meets(segments, |p| in_box(&x.place, p)))
            .map(|(&id, x)| (id, x.clone()))
            .collect();
        // Each player's blow meets a switch once (part 57: the blows are each player's own).
        let who = self.stepping();
        for (id, x) in met {
            if melee && !self.world.blow_hits.insert((who, id)) {
                continue;
            }
            match x.kind {
                PuzzleKind::Switch { stays } => {
                    let s = self.world.puzzles.switches.entry(id).or_default();
                    if s.struck(stays) {
                        let on = s.on;
                        if crate::envs::var_os("NEOPETS_TRACE_PUZZLES").is_some() {
                            println!("      PUZZLE hitswitch {id} struck: {} on tick {}", if on { "on" } else { "off" }, self.ticks);
                        }
                        self.happened.push(Happening::Switched { id, on });
                    }
                }
                _ => {
                    self.react(id);
                }
            }
        }
    }

    /// Square at a statue (the interaction chooser, after the blocks): its prompt (context 4, as SPEC-0041 1353's)
    /// while the hero stands by one that isn't turning, and a press turns it its step, holding the hero through the
    /// turn and the half second after it. True while one holds him, or its prompt is shown.
    pub(super) fn statue_step(&mut self) -> bool {
        if self.world.puzzles.holding.is_some() {
            return true;
        }
        if self.world.puzzles.statues.is_empty() || neopets_sim::hero::busy_state(self.player.loco.state) || !(1..=6).contains(&self.player.loco.state) {
            return false;
        }
        let feet = self.player.loco.position();
        let near = self
            .world
            .puzzles
            .pieces
            .iter()
            .filter_map(|(&id, x)| match x.kind {
                PuzzleKind::Statue { step, .. } => {
                    let [w, h, d] = x.place.size;
                    let dist = (feet[0] - x.place.at[0]).hypot(feet[2] - x.place.at[2]);
                    let reach = 0.5 * w.max(d) + 1.5;
                    (dist <= reach && feet[1] >= x.place.at[1] - 1.0 && feet[1] <= x.place.at[1] + h).then_some((id, step, dist))
                }
                _ => None,
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((id, step, _)) = near else { return false };
        if self.world.puzzles.statues.get(&id).is_none_or(|s| s.busy()) {
            return false;
        }
        self.door_prompt = Some(4);
        if self.square_now {
            if let Some(s) = self.world.puzzles.statues.get_mut(&id) {
                s.start(step);
            }
            self.world.puzzles.holding = Some(id);
            if crate::envs::var_os("NEOPETS_TRACE_PUZZLES").is_some() {
                println!("      PUZZLE statue {id} turned by Square on tick {}", self.ticks);
            }
        }
        true
    }

    /// Whether a gate is at an end: Some(true) all the way open, Some(false) all the way shut, None on its way.
    pub(super) fn gate_end(&self, id: u32) -> Option<bool> {
        let m = self.world.user_movers.get(&id)?;
        let r = self.world.mover_runs.get(&id)?;
        if r.tick == 0 {
            Some(false)
        } else if r.tick >= m.ticks() {
            Some(true)
        } else {
            None
        }
    }

    /// A gate opened, shut or sent the other way (its mover started or sent back); the ticks until it gets there.
    pub(super) fn gate_go(&mut self, id: u32, go: GateDo) -> Option<u32> {
        let w = &mut self.world;
        let m = w.user_movers.get(&id)?;
        let r = w.mover_runs.entry(id).or_insert_with(|| m.run());
        let opening = if r.on { !r.back } else { r.tick > 0 };
        let open = match go {
            GateDo::Open => true,
            GateDo::Shut => false,
            GateDo::Toggle => !opening,
        };
        m.act(r, if open { le::MoverDo::Start } else { le::MoverDo::Back });
        m.left(r)
    }

    /// A `block` action: a block put back where its line puts it, onto a point, out of play or back in it.
    pub(super) fn block_action(&mut self, id: u32, go: BlockDo) {
        let (Some(i), Some(x)) = (self.world.puzzles.block_index(id), self.world.puzzles.pieces.get(&id).cloned()) else { return };
        if i >= self.world.blocks.len() {
            return;
        }
        let PuzzleKind::Block { room } = x.kind else { return };
        // A block the hero holds is let go.
        if self.player.hold.is_some_and(|h| h.block == i) && !matches!(go, BlockDo::On) {
            self.player.hold = None;
            if self.player.loco.state == hero_states::BLOCK {
                self.player.loco.state = hero_states::STANCE;
            }
        }
        match go {
            BlockDo::Home => {
                let b = pz::user_block(&x.place, room.map(|_| id), |a, b, c| self.world.block_floor(a, b, c));
                self.world.blocks[i] = b;
            }
            BlockDo::To(p) => {
                let Some(at) = self.world.user_points.get(&p).map(|p| p.at) else { return };
                // Its room stays its patch (the placement takes the probe's).
                let mut b = self.world.blocks[i].clone();
                b.move_to(at, |a, b, c| self.world.block_floor(a, b, c));
                b.footprint = room.map(|_| (pz::USER_ROOM, id));
                self.world.blocks[i] = b;
            }
            BlockDo::Off => self.world.blocks[i].active = 0,
            BlockDo::On => self.world.blocks[i].active = 1,
        }
    }

    /// A `flip` action: a plate or hit switch set on or off, or flipped; a change sets off `switched` events.
    pub(super) fn flip(&mut self, id: u32, on: Option<bool>) {
        let p = &mut self.world.puzzles;
        let now = if let Some(x) = p.plates.get_mut(&id) {
            &mut x.on
        } else if let Some(x) = p.switches.get_mut(&id) {
            &mut x.on
        } else {
            return;
        };
        let new = on.unwrap_or(!*now);
        if new != *now {
            *now = new;
            self.happened.push(Happening::Switched { id, on: new });
        }
    }

    /// A `turn` action: a statue turned by its step, by some degrees, or round to face some degrees the short way
    /// (the hero isn't held); false when it is turning already.
    pub(super) fn turn_statue(&mut self, id: u32, to: bool, degrees: Option<f32>) -> bool {
        let Some(PuzzleKind::Statue { step, .. }) = self.world.puzzles.pieces.get(&id).map(|x| x.kind.clone()) else { return false };
        let Some(s) = self.world.puzzles.statues.get_mut(&id) else { return false };
        let by = match (to, degrees) {
            (true, Some(d)) => pz::short_way(s.angle, d),
            (false, Some(d)) => d,
            _ => step,
        };
        s.start(by)
    }

    /// A reaction set off (SPEC-0048 reaction object, kind 5: its idle model hidden, its reaction model shown and its
    /// clip played once through); a set-off while it runs is left out. The ticks it takes.
    pub(super) fn react(&mut self, id: u32) -> Option<u32> {
        if self.world.puzzles.reacting.contains_key(&id) {
            return None;
        }
        let x = self.world.puzzles.pieces.get(&id)?.clone();
        let (PuzzleKind::Reaction { speed }, Some(idle), Some(react)) = (&x.kind, x.model, x.other) else { return None };
        if let Some(a) = self.world.added.get_mut(&idle) {
            a.hidden = true;
        }
        if let Some(a) = self.world.added.get_mut(&react) {
            a.hidden = false;
        }
        let ticks = match self.model_motion(react) {
            Some(m) => {
                self.world.added_anims.entry(react).or_default().play(&m, *speed);
                quests::clip_ticks(&m, *speed)
            }
            None => 60,
        };
        self.world.puzzles.reacting.insert(id, ticks.max(1));
        if crate::envs::var_os("NEOPETS_TRACE_PUZZLES").is_some() {
            println!("      PUZZLE reaction {id} set off for {ticks} ticks on tick {}", self.ticks);
        }
        self.happened.push(Happening::Switched { id, on: true });
        Some(ticks)
    }

    /// A reaction's run over: its reaction clip set back to its start and its model hidden, the idle model shown and
    /// looped again.
    fn reaction_idle(&mut self, _id: u32, x: &Puzzle) {
        if let Some(react) = x.other {
            if let Some(m) = self.model_motion(react) {
                self.world.added_anims.entry(react).or_default().set_time(&m, 0.0);
            }
            if let Some(a) = self.world.added.get_mut(&react) {
                a.hidden = true;
            }
        }
        if let Some(idle) = x.model {
            if let Some(a) = self.world.added.get_mut(&idle) {
                a.hidden = false;
            }
            if self.model_motion(idle).is_some() {
                self.world.added_anims.entry(idle).or_default().looped(1.0);
            }
        }
    }

    /// Part 53: the level's puzzle pieces as they stand (the script's `puzzles` and NEOPETS_TRACE_PUZZLES).
    pub(crate) fn puzzle_report(&self) -> Vec<String> {
        let w = &self.world;
        let mut out = Vec::new();
        for (&id, x) in &w.puzzles.pieces {
            let line = match &x.kind {
                PuzzleKind::Block { .. } => match w.puzzles.block_index(id).and_then(|i| w.blocks.get(i)) {
                    Some(b) => format!("block {id} at {:.2} {:.2} {:.2}{}{}", b.position[0], b.position[1], b.position[2], if b.moving { " moving" } else { "" }, if b.active == 0 { " off" } else { "" }),
                    None => format!("block {id} not in play"),
                },
                PuzzleKind::Plate { .. } => format!("plate {id} {}", if w.puzzles.switch_on(id) { "on" } else { "off" }),
                PuzzleKind::Switch { .. } => format!("hitswitch {id} {}", if w.puzzles.switch_on(id) { "on" } else { "off" }),
                PuzzleKind::Statue { .. } => match w.puzzles.statues.get(&id) {
                    Some(s) => format!("statue {id} angle {} drawn {:.1}{} {}", s.angle, s.drawn(), if s.busy() { " turning" } else { "" }, if s.on() { "on" } else { "off" }),
                    None => format!("statue {id}"),
                },
                PuzzleKind::Gate { .. } => format!(
                    "gate {id} {}",
                    match self.gate_end(id) {
                        Some(true) => "open".to_string(),
                        Some(false) => "shut".to_string(),
                        None => format!("moving ({:.2})", w.user_movers.get(&id).zip(w.mover_runs.get(&id)).map_or(0.0, |(m, r)| m.along(r))),
                    }
                ),
                PuzzleKind::Reaction { .. } => format!("reaction {id} {}", if w.puzzles.reacting.contains_key(&id) { "reacting" } else { "idle" }),
            };
            out.push(line);
        }
        if let Some(h) = w.puzzles.holding {
            out.push(format!("statue {h} holds the hero"));
        }
        out
    }
}
