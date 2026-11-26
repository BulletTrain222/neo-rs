# Autoplay improvement plan

The autopilot (F7, `--autoplay`, `play/autopilot.rs`) is this build's test tool and co-op helper,
not part of the original game. This plan was written on 2026-11-26 at the user's request ("Can we
improve the autoplay? Let's plan it out before working on it"). The user asked for all four aims:
play the story by itself, be better co-op helpers, stop getting stuck, and fight better.

## Where it stands (measured 2026-11-26)

How it works now: one target at a time, chosen in a fixed order (a hostile enemy within 30, the
Whinny round-up, an item, anyone with a talk due, a script trigger's middle, an entry point not yet
passed, the next area, a door), walked to by the route search over the ground. It knows nothing
of the story's order.

Headless run from a new game (NEOPETS_TRACE_AUTO=2, god mode, 72,000 ticks = 20 game minutes):

- Story: it never got past the farm chores. Two Whinnies were penned only at tick 39,671, and
  each trip through a door reset the round-up (flags 107 and 108 went off three times). Patricia's
  water task (flag 111) never started. An older 20-minute run (STATUS.md, Autopilot) had reached
  the pump and the bucket, so this is worse than it was.
- Held a crate for 9,250 ticks (2.5 minutes): it pressed Square at the crate's grab prompt (hero
  state 18, `BLOCK`) and never let go, so every route failed.
- Time spent: exploring entry points 40 %, herding 15 %, "nothing left to do here" 10 %,
  trigger spots 10 %, "no routes from here" 8 %, stuck 6 %. 627 target changes were to
  places, mostly a burst of five failed routes every second while it could not move.

Window runs:

- A new game shows movies 88 and 1 (about 95 s); the autopilot waits them out instead of skipping.
- With Movie cutscenes Off (or NEOPETS_MOVIES=0) a new game's opening talk with Lucy never opens
  its box and nobody can move (the autopilot shows "reading (Lucy)"; hand-played runs with
  `--autowalk` stood still too). This is a game bug, not only the autopilot's. Skipped movies are
  reported as ended, so the cause is elsewhere; not found yet.

What exists to build on: SPEC-0058 has a "Goal list for an automated player" for every act
(99 goals in Act 1, 120 in Act 2, 153 in Act 3, 87 in Act 4). Each row has a kind (TALK, PICK,
SQUARE, DOOR, WALK, WAIT, FIGHT, PUSH, CLIMB, GAME and a few more), the pack, the target, what
it Needs and when it is Done (flags or items), so the autopilot can always tell which goal is
next, also after a load.

## Clean-room rule for the goal data

The goal rows are written in source as references only: goal kind, pack, flag and item numbers,
and the ids of what to act on (script trigger, door plane, entity, locator, block, item). Every
position is read from the disc at run time (trigger volumes, door planes, locators, entry
records, item pools, characters, blocks, ladders). The coordinate lists some rows give (walking
routes, mostly in Acts 2 and 4) are not copied: the route search finds the way, and a special
move (a jump, a hang, a block push) is a step aimed at a disc object. A row that cannot be done
that way goes to specs/REQUESTS.md.

## Progress

- Phases 0 and 1 done (2026-11-26). 20 game minutes from a new game: furthest goal 4 before,
  goal 9 at 386 s after (the round-up at 89 s; holding a block 80 s before, 0 after; no route
  42 s before, 0 after). The Movies-off opening hang is fixed for everyone. It now stops at
  goal 10 (push the crate, climb the two ladders): phase 2. Phase 1's own check (no stall over
  60 s) is not met there for that reason.
- Phase 4, first part, done (2026-11-26; the user's report that all autoplay players went the
  same way and for the same things): claims, a leash, a sector and post each, reviving, each
  herding its own Whinny, no doors, prompts or talks for helpers. Four players, 10 minutes:
  helpers 19 to 24 apart (5 to 10 before), the round-up at 19 s (72 s before). Still to do in
  phase 4: help with player 1's fight first, hold still while player 1 talks or shops, keep out
  of doorways and player 1's camera.
- Phase 3, first round (2026-11-26; `scripts/fight_check.py`): common enemies 46 damage taken
  a fight (75 before), 858 ticks a kill (992); boss plans for Juppie, the Ixi Chieftain and
  Gnarfas, potions drunk. No Act 1 boss won yet: Juppie's first stage cleared in every run
  (the hero then fell in two of three); the Ixi Chieftain's intro holds a hanging hero for good
  when its boxes are moved on quickly (fixed 2026-11-26: every text box is moved on, and the ledge
  rules wait for the scene); the developer menu's Gnarfas start reloads the arena without him
  when the hero walks about (not seen again 2026-11-26). Drinking: only items that restore health
  count, and a drink that gives nothing back rests the rule for 30 s (2026-11-26). Next for phase 3: Juppie's later stages (fewer hits
  taken), and the two boss starts (or testing those bosses on the story's own way in).

## Phases

Each phase ends with a measurable check, run headless from a new game unless it says otherwise.

### Phase 0: a yardstick

- A report for autoplay runs: the furthest SPEC-0058 goal whose Done holds, the tick each goal
  was reached, the longest time with no progress, time spent stuck or without a route, and deaths.
- Runs of 20 and 60 game minutes from a new game, kept as the before and after for every phase.

Done when the report runs and gives today's numbers (furthest goal about 3 of 99).

### Phase 1: stop getting stuck

1. Blocks: never grab a block unless the goal is a PUSH; if it is holding one otherwise, let go.
2. No route from here: step off what it stands on (to the nearest walkable lattice point, or a
   jump in the open direction) instead of failing five targets a second.
3. The Whinny round-up in one visit: no doors, next areas or other targets until flag 110,
   steering as `--trace-to herd` does (that pens all three in about 4,500 ticks).
4. Movies: skipped while the autopilot plays player 1 (holding Cross, as a player would). In
   co-op "players 2 to 4 only" nothing is skipped for you.
5. The Movies Off opening hang (a game bug; fixed for everyone).
6. A watchdog: three minutes with no progress makes it forget what it gave up on and go back to
   the current goal's area, and the report says where it happened.

Done when the 20-minute run has no stall over 60 s and the farm chores are finished.

### Phase 2: play Act 1 by the goal list

- A goal follower: the current goal is the first one whose Done is false; its Needs say whether
  it can be done now. Each kind becomes a short plan for the existing moves: TALK (walk into
  range, face, Square), PICK (touch), SQUARE (stand in the trigger, Square), DOOR (walk in, take
  the prompt), WALK (route to the trigger, locator or next area), WAIT (no input; boxes moved on),
  FIGHT (phase 3), PUSH (grab, push by lattice steps to the target), CLIMB (jump to the ladder
  face, climb), GAME (the round-up, the Meerca chase's waypoints, the drains).
- When a goal cannot be done (no route, Needs not met), it explores as it does now and comes back
  to the goal every minute.
- The window line shows the goal: for example "Goal 6 of 99: fill the bucket at the pump".

Done when a 60-minute run from a new game reaches the Juppie fight (goal 45), and then Gnarfas
(goal 97, the end of Act 1).

### Phase 3: fight better

- Common enemies: guard when an attack winds up, step out of charges, keep Roberta at range, use
  power attacks and Motes, drink below 40 % (as now) and pick up health.
- Act 1 bosses by their specs: the road fight (31 damage is enough), Juppie (tentacles first,
  then the head while stunned; SPEC-0015), the Ixi Chieftain (SPEC-0014), Gnarfas (SPEC-0020).
  Bosses of later acts come with their act.

Done when each Act 1 boss is beaten without god mode in at least four of five headless tries.

### Phase 4: better co-op helpers

- Pick up a fallen player (stand beside them for 2 s, the Revive rule).
- Help with player 1's fight: go for what player 1 is fighting before other enemies.
- Hold still while player 1 talks, reads or shops; don't stand in doorways, on prompts or in
  front of player 1's camera.
- Drink from their own panel when hurt; take items near them as now.
- In "every player" mode the helpers follow the story goal's leader (player 1).

Done when window runs show each of these (two and four players), and a 20-minute co-op trace has
no helper stuck for over 30 s.

### Phase 5: Acts 2 to 4

The same follower over the later goal lists: Roberta's lessons, the bell and block puzzles, the
helix pads, the Black Knight, the Werelupe King, the Darkest Faerie. Rows that need moves the
autopilot does not have yet (hangs, timed taps) are added as they come. One act at a time, each
with its own check (reach the act's last goal headless).

## Not planned

- Shops beyond what a goal needs, side quests, and collecting everything.
- Online: the autopilot plays only on the computer it runs on (as now).
