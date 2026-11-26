//! The story goals for an automated player (SPEC-0058, "Goal list for an automated player"), for
//! this build's autopilot (a test tool, not part of the game; docs/AUTOPLAY.md). Each goal names
//! what is done when it is met (story flags, items held, the current pack) by number only: no
//! positions or game text are kept here (the autopilot reads those from the disc at run time).
//!
//! Act 1 only so far (goals 1 to 99, New Game to the end of the Gnarfas fight). A goal whose Done
//! is not a flag, an item or a pack (a scene ending, a crate's place, a fight's damage) has an
//! empty `done` and is not checked. A goal met by entering a pack also needs the flag its row
//! names in Needs (the doors are not locked, so being there early is not the goal).

use crate::level::GameState;

/// What a goal asks the player to do (SPEC-0058's kinds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Talk,
    Pick,
    Square,
    Door,
    Walk,
    Wait,
    Fight,
    Push,
    Climb,
    Game,
}

/// One part of a goal's Done condition; all parts must hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Done {
    /// The story flag is on.
    Flag(u16),
    /// The item is held.
    Item(u16),
    /// The pack is the current world.
    Pack(u32),
}

/// One goal: its number in SPEC-0058, its kinds in order, the pack it starts in, a short
/// description (this build's words) and its Done condition.
#[derive(Clone, Copy, Debug)]
pub struct Goal {
    pub n: u16,
    pub kinds: &'static [Kind],
    pub pack: u32,
    pub what: &'static str,
    pub done: &'static [Done],
}

use Done::{Flag as F, Item as I, Pack as P};
use Kind::*;

const fn g(n: u16, kinds: &'static [Kind], pack: u32, what: &'static str, done: &'static [Done]) -> Goal {
    Goal { n, kinds, pack, what, done }
}

/// Act 1 (SPEC-0058 goals 1 to 99).
pub static ACT1: [Goal; 99] = [
    g(1, &[Wait], 909, "watch the opening", &[F(1), F(706)]),
    g(2, &[Game], 909, "round up the three Whinnies", &[F(110)]),
    g(3, &[Wait], 909, "the round-up's closing talk", &[]),
    g(4, &[Pick], 909, "pick up the bucket", &[I(6)]),
    g(5, &[Talk], 909, "talk at the farm: the water task", &[F(111)]),
    g(6, &[Square], 909, "fill the bucket at the pump", &[F(112)]),
    g(7, &[Talk], 909, "bring the water back", &[F(113)]),
    g(8, &[Talk], 909, "talk at the farm: the pliers", &[F(114)]),
    g(9, &[Wait], 909, "a short scene", &[F(115)]),
    g(10, &[Push], 909, "push the crate under the ladder", &[]),
    g(11, &[Climb], 909, "climb to the shelf", &[]),
    g(12, &[Climb], 909, "climb to the barn roof", &[]),
    g(13, &[Pick], 909, "pick up the pliers on the roof", &[I(34)]),
    g(14, &[Talk], 909, "hand over the pliers", &[F(116), F(117)]),
    g(15, &[Wait], 909, "two scenes", &[F(118), F(119)]),
    g(16, &[Door], 909, "go into the house", &[F(119), P(951)]),
    g(17, &[Wait], 951, "the house's first scene: the chest key", &[F(120)]),
    g(18, &[Walk], 951, "go up to the chest", &[]),
    g(19, &[Square], 951, "open the chest: the sword", &[I(98)]),
    g(20, &[Talk], 951, "talk in the house: the parcel", &[F(121), F(122)]),
    g(21, &[Door], 951, "leave the house", &[F(122), P(909)]),
    g(22, &[Walk], 909, "walk on to the road", &[]),
    g(23, &[Wait], 691, "the road scene", &[F(124)]),
    g(24, &[Fight], 691, "the road fight", &[]),
    g(25, &[Wait], 691, "after the road fight", &[F(125), F(126)]),
    g(26, &[Walk], 691, "walk to town", &[F(127)]),
    g(27, &[Wait], 1023, "the parcel is snatched", &[]),
    g(28, &[Game], 1023, "the chase through town", &[F(136)]),
    g(29, &[Door], 1023, "go into a town house (town door 6)", &[F(136), P(1131)]),
    g(30, &[Pick], 1131, "pick up the shield", &[I(106)]),
    g(31, &[Door], 1023, "go to the guard house (town door 5)", &[F(136), P(1148)]),
    g(32, &[Talk], 1148, "talk to the officer", &[F(137), F(138)]),
    g(33, &[Door], 1023, "go to the training master (town door 1)", &[F(136), P(1150)]),
    g(34, &[Talk], 1150, "talk to the training master", &[F(139)]),
    g(35, &[Pick], 1023, "pick up the three sword parts", &[I(40), I(41), I(43)]),
    g(36, &[Talk], 1148, "the trade in the guard house", &[F(140), F(644)]),
    g(37, &[Door], 1023, "go to the smith (town door 7)", &[F(138), P(1133)]),
    g(38, &[Talk], 1133, "talk to the smith", &[F(141)]),
    g(39, &[Talk], 1150, "talk to the training master again", &[F(142)]),
    g(40, &[Talk], 1148, "talk to the officer again", &[F(143), F(17), F(2)]),
    g(41, &[Walk], 1023, "walk back to the farm", &[F(145)]),
    g(42, &[Walk], 909, "walk to the woods' clearing", &[F(145), P(1217)]),
    g(43, &[Walk], 1217, "walk into the clearing", &[]),
    g(44, &[Wait], 1217, "the monster's entrance", &[]),
    g(45, &[Fight], 1217, "fight the Juppie monster", &[F(82), F(147)]),
    g(46, &[Wait], 1217, "after the fight", &[]),
    g(47, &[Door], 1217, "back to the farm", &[F(147), P(909)]),
    g(48, &[Door], 909, "go into the house again", &[F(148)]),
    g(49, &[Walk, Talk], 951, "take it to the officer in town", &[F(150)]),
    g(50, &[Door], 1023, "go to the castle (town door 0)", &[F(151)]),
    g(51, &[Talk], 1098, "talk to the training master in the castle", &[F(152)]),
    g(52, &[Square], 1098, "rest", &[F(22), F(153)]),
    g(53, &[Door, Walk], 1098, "go to the training ground: the chain lesson", &[F(154)]),
    g(54, &[Fight], 1056, "the chain lesson", &[F(155)]),
    g(55, &[Walk], 1056, "back to the trainer", &[F(632)]),
    g(56, &[Door, Talk], 1056, "the mouse keeper", &[F(156)]),
    g(57, &[Game], 1163, "catch five mice", &[F(158), F(23)]),
    g(58, &[Door, Walk], 1163, "the spin lesson's trainer", &[F(160)]),
    g(59, &[Fight], 1056, "the spin lesson", &[F(161)]),
    g(60, &[Walk], 1056, "back to the trainer", &[F(633)]),
    g(61, &[Door, Talk], 1056, "talk to the guard by the drains", &[F(162)]),
    g(62, &[Door, Square], 1152, "pull the lever", &[F(630)]),
    g(63, &[Square], 1173, "go down to the drains", &[F(630), P(1171)]),
    g(64, &[Fight], 1171, "clear the five drains", &[F(167), F(33)]),
    g(65, &[Door], 1171, "back to the training ground", &[F(24)]),
    g(66, &[Walk], 1056, "the Mote lesson's trainer", &[F(169)]),
    g(67, &[Pick], 1056, "pick up the fire Mote", &[F(170)]),
    g(68, &[Fight], 1056, "the Mote lessons", &[F(173)]),
    g(69, &[Walk], 1056, "back to the trainer", &[F(634)]),
    g(70, &[Talk], 1098, "talk in the castle hall", &[F(174)]),
    g(71, &[Game], 1056, "break the five nests", &[F(179)]),
    g(72, &[Talk], 1098, "talk in the castle hall again", &[F(180), F(185)]),
    g(73, &[Walk], 1056, "the shield lesson's trainer", &[F(187), F(188)]),
    g(74, &[Fight], 1056, "the shield lesson", &[F(189)]),
    g(75, &[Walk], 1056, "back to the trainer", &[F(190), F(191)]),
    g(76, &[Square], 1098, "rest again", &[F(27), F(193)]),
    g(77, &[Talk], 1098, "talk to the training master", &[F(194)]),
    g(78, &[Door, Talk], 1098, "talk to the knight", &[F(195)]),
    g(79, &[Door, Walk], 1098, "walk to the raided camp", &[F(197), F(53)]),
    g(80, &[Fight], 842, "fight the raiders", &[F(54), F(198)]),
    g(81, &[Walk], 842, "meet the camp's leader", &[F(199)]),
    g(82, &[Walk], 842, "walk to the chieftain", &[]),
    g(83, &[Fight], 800, "fight the Ixi chieftain", &[F(200), F(55)]),
    g(84, &[Walk], 842, "back through the camp", &[F(56), F(201)]),
    g(85, &[Door, Walk], 1023, "back to the castle", &[F(203)]),
    g(86, &[Walk], 1098, "a castle scene", &[F(204)]),
    g(87, &[Square], 1098, "rest again", &[F(29), F(205), F(63)]),
    g(88, &[Talk], 1098, "talk to the old knight", &[F(206)]),
    g(89, &[Door, Walk], 1098, "walk to the knights' camp", &[F(63), P(956)]),
    g(90, &[Fight], 956, "free the first knight", &[F(208)]),
    g(91, &[Fight], 956, "free the second knight", &[F(209)]),
    g(92, &[Fight], 956, "free the third knight", &[F(210)]),
    g(93, &[Fight], 956, "free the fourth knight", &[F(211)]),
    g(94, &[Square], 956, "ride the lift", &[]),
    g(95, &[Walk], 956, "leave the lift", &[F(212)]),
    g(96, &[Walk], 956, "climb to the high slab", &[F(212), P(985)]),
    g(97, &[Fight], 985, "fight Gnarfas", &[F(214)]),
    g(98, &[Walk], 985, "walk out after the fight", &[F(214), F(64)]),
    g(99, &[Wait], 956, "the end of Act 1", &[F(216), F(217)]),
];

/// Whether a goal's Done condition holds (None when it has none to check).
pub fn done(goal: &Goal, state: &GameState, pack: u32) -> Option<bool> {
    if goal.done.is_empty() {
        return None;
    }
    Some(goal.done.iter().all(|d| match *d {
        Done::Flag(f) => state.flag(f),
        Done::Item(i) => state.items.get(&i).is_some_and(|&n| n > 0),
        Done::Pack(p) => pack == p,
    }))
}

/// The furthest goal met: the highest-numbered goal whose Done condition holds (items are used
/// up and packs left later, so a goal before it may no longer show as done).
pub fn furthest(state: &GameState, pack: u32) -> Option<&'static Goal> {
    ACT1.iter().rev().find(|goal| done(goal, state, pack) == Some(true))
}

/// The goal after the furthest one met (the first goal at New Game).
pub fn next(state: &GameState, pack: u32) -> Option<&'static Goal> {
    let at = furthest(state, pack).map_or(0, |g| g.n as usize);
    ACT1.get(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(flags: &[u16], items: &[u16]) -> GameState {
        let mut s = GameState::default();
        s.flags.extend(flags.iter().copied());
        s.items.extend(items.iter().map(|&i| (i, 1)));
        s
    }

    #[test]
    fn numbered_in_order() {
        assert!(ACT1.iter().enumerate().all(|(k, g)| g.n as usize == k + 1 && !g.kinds.is_empty() && !g.what.is_empty()));
    }

    #[test]
    fn furthest_and_next() {
        // New Game: nothing done, the opening is next.
        let s = state(&[], &[]);
        assert_eq!((furthest(&s, 909).map(|g| g.n), next(&s, 909).map(|g| g.n)), (None, Some(1)));
        // The opening done, two Whinnies penned (107, 108): the round-up is next.
        let s = state(&[1, 706, 107, 108], &[]);
        assert_eq!((furthest(&s, 909).map(|g| g.n), next(&s, 909).map(|g| g.n)), (Some(1), Some(2)));
        // The round-up done and the bucket held: goal 4 met, the water task next.
        let s = state(&[1, 706, 110], &[6]);
        assert_eq!((furthest(&s, 909).map(|g| g.n), next(&s, 909).map(|g| g.n)), (Some(4), Some(5)));
        // The bucket used up later does not undo the water flags.
        let s = state(&[1, 706, 110, 111, 112], &[7]);
        assert_eq!(furthest(&s, 909).map(|g| g.n), Some(6));
        // A goal with a pack in its Done holds only in that pack.
        let s = state(&[1, 706, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119], &[]);
        assert_eq!((furthest(&s, 909).map(|g| g.n), furthest(&s, 951).map(|g| g.n)), (Some(15), Some(16)));
        // A goal with nothing to check.
        assert_eq!(done(&ACT1[2], &s, 909), None);
        // The end of Act 1.
        let s = state(&[214, 64, 216, 217], &[]);
        assert_eq!((furthest(&s, 956).map(|g| g.n), next(&s, 956).map(|g| g.n)), (Some(99), None));
    }
}
