//! SPEC-0021 Tattered Cloak, the removal sequence in play: when the active hero wears the cloak
//! and either its state is set to 13 (the attack step) or its hit reaction starts, a task runs
//! that takes the cloak off with a white flash and ends with the hero in state 1.
//!
//! The host runs it one tick at a time and does what each step says. In order: one effect
//! (0xFB8 of effect bank 3) at the hero, cue 0xA1, a fade to white to alpha 128 over 37 ticks
//! and the hero's one-shot cue 0xB1 in state 0x33; the task waits while the hero is in state
//! 0x33, then two ticks, then until the fade reaches its target; then the cloak swap (the
//! cloak comes off); two more ticks; a fade back to clear over 8 ticks; the hero's state 1.
//!
//! This build's choices: the rope gun, which the original enters from the attack step, does not
//! start the task (user's report 333), and neither does an attack: the hero attacks and guards
//! under the cloak and keeps it on (the user's request); only a hit takes it off, and every
//! unblocked hit does, also one landing in the attack sub-states that skip the hit reaction.

/// The effect started at the hero (effect bank 3).
pub const EFFECT: i32 = 0xFB8;
/// The cue played at the start (the cloak swap's own cue).
pub const CUE: i32 = 0xA1;
/// The hero's one-shot cue, played in state 0x33.
pub const ONE_SHOT_CUE: u32 = 0xB1;
/// The white fade: alpha 128 over 37 ticks, back to clear over 8.
pub const FADE_ALPHA: u8 = 128;
pub const FADE_OUT_TICKS: u32 = 37;
pub const FADE_BACK_TICKS: u32 = 8;

/// What the host does at a task step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The effect, the cue, the white fade and the hero's one-shot (state 0x33).
    Start,
    /// The cloak swap for the hero: the cloak comes off.
    Swap,
    /// The fade back to clear and the hero's state 1; the task ends.
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Start,
    /// Waiting while the hero is in state 0x33.
    OneShot,
    /// Two ticks after the one-shot.
    Settle(u8),
    /// Waiting for the fade to reach its target.
    Fade,
    Swap,
    /// Two ticks after the swap.
    After(u8),
    Done,
}

/// The removal task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Removal {
    phase: Phase,
}

impl Default for Removal {
    fn default() -> Self {
        Self { phase: Phase::Start }
    }
}

impl Removal {
    /// One tick: `one_shot` is the hero in state 0x33, `fade_done` the fade alpha at its
    /// target. Returns the step the host runs; after `Step::Done` the task is over.
    pub fn tick(&mut self, one_shot: bool, fade_done: bool) -> Option<Step> {
        match self.phase {
            Phase::Start => {
                self.phase = Phase::OneShot;
                Some(Step::Start)
            }
            Phase::OneShot => {
                if !one_shot {
                    self.phase = Phase::Settle(1);
                }
                None
            }
            Phase::Settle(n) => {
                self.phase = if n >= 2 { Phase::Fade } else { Phase::Settle(n + 1) };
                None
            }
            Phase::Fade => {
                if fade_done {
                    self.phase = Phase::Swap;
                }
                None
            }
            Phase::Swap => {
                self.phase = Phase::After(1);
                Some(Step::Swap)
            }
            Phase::After(n) => {
                if n >= 2 {
                    self.phase = Phase::Done;
                } else {
                    self.phase = Phase::After(n + 1);
                }
                None
            }
            Phase::Done => Some(Step::Done),
        }
    }

    /// Whether the task is over (its last step has run).
    pub fn over(&self) -> bool {
        self.phase == Phase::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order() {
        let mut t = Removal::default();
        let mut log = Vec::new();
        // The one-shot lasts 5 ticks; the fade reaches its target on tick 12.
        for tick in 0..30 {
            let one_shot = (1..=5).contains(&tick);
            if let Some(s) = t.tick(one_shot, tick >= 12) {
                log.push((tick, s));
                if s == Step::Done {
                    break;
                }
            }
        }
        // Start; the one-shot is seen over on tick 6, two ticks (7 and 8), the fade wait to
        // tick 12, the swap on 13, two ticks (14 and 15), the fade back and state 1 on 16.
        assert_eq!(log, vec![(0, Step::Start), (13, Step::Swap), (16, Step::Done)]);
    }

    #[test]
    fn waits_for_the_one_shot_and_the_fade() {
        let mut t = Removal::default();
        assert_eq!(t.tick(true, true), Some(Step::Start));
        for _ in 0..50 {
            assert_eq!(t.tick(true, true), None);
        }
        // The one-shot over, two ticks, then a fade that is still running holds the swap.
        assert_eq!(t.tick(false, false), None);
        assert_eq!(t.tick(false, false), None);
        assert_eq!(t.tick(false, false), None);
        assert_eq!(t.tick(false, false), None);
        assert_eq!(t.tick(false, true), None);
        assert_eq!(t.tick(false, true), Some(Step::Swap));
    }
}
