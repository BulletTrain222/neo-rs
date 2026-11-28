# One-pass research plan for the named decompile

Written by the clean side (the implementation room) on 2026-11-28 for the user, who has a full
decompile of the game with every function named **on another computer**. Messages between the
two computers are slow, so this is one plan for one long research pass: everything the clean
side wants answered, in priority order, and the one package that should come back.

Nothing in this file or the files it points to comes from the research side; it is the clean
side's own questions. The answers must follow docs/CLEAN_ROOM.md, read together with
`AGENTS.md` in this folder.

## Rules for the research session (on top of AGENTS.md)

- The session works on the computer with the decompile, in a research folder of its own. It
  reads the decompile, the ISO and a copy of the neo-rs repository; it writes only `outbox/`.
  It never writes Rust and never changes the neo-rs repository.
- What may go into the outbox is what docs/CLEAN_ROOM.md allows in a spec: behaviour in plain
  words and maths, data layouts, constants, where data lives on the disc, small test vectors,
  confidence levels. **The decompile's function names count as decompiler names**: they stay
  in the research notes, like code addresses, pseudo-code and copied tables.
- **Pre-flight before hand-over.** Write a small script (research side) that scans every file
  in `outbox/` for: any name in the decompile's function list, hex numbers in the boot
  program's code range, `FUN_`/`DAT_`/`LAB_`-style names, and code-like lines. The name list
  never leaves the research computer. Put the script's clean result in `outbox/PREFLIGHT.txt`.
- One question the decompile cannot settle is answered "no evidence", not guessed.

## Setting up on the research computer

1. A research folder (for example `neopets-research/`) with `AGENTS.md` and `START_HERE.md`
   from this repository's `docs/research-kit/`, this plan, `GUESSES.md`, and an empty
   `outbox/`. START_HERE.md's Ghidra setup can be skipped: the named decompile replaces it.
2. The decompile, inside the research folder (never in the neo-rs copy).
3. The neo-rs repository, read-only: `git clone https://github.com/BulletTrain222/neo-rs`
   (public). It holds specs/ (67 specs, TEMPLATE.md, REQUESTS.md, PROGRESS.md) and docs/
   (STATUS.md, STORY-CHECK.md, MISSING.md, SPEC-CHECKLIST.md).
4. The user's own ISO (USA 1.00, SCUS-97367), to check layouts against real bytes.
5. For Part F only: the v0.1.0 release zip (the clean build) from the Releases page.
6. A fresh AI session started in the research folder (never one that has worked in the
   implementation room), told: "Read AGENTS.md, then DECOMPILE_PLAN.md, and work through it."

## Numbering

- New specs start at **SPEC-0068** (SPEC-0001 to SPEC-0067 exist).
- A corrected spec keeps its number: the whole file, with a dated "Revision" note at the top
  saying what changed and why (in plain words).
- Requests keep their R numbers; the research side adds none. New questions it finds for the
  clean side go in `ANSWERS.md` under "Found while working".
- Black-box checks are `VER-0001-<topic>.md` onward.

## The work, in priority order

If time runs short, stop after any part: each part's results are useful on their own.
Suggested order: A, then G (it finds differences nobody has asked about), then B, C, I, E, H,
D and F.

### Part A. The requests still waiting (26)

The rows below are Open in `specs/REQUESTS.md`, or have no status recorded there (R-0100 to
R-0103). R-0271 to R-0281 may already be answered by the 2026-11-11 update (STATUS says so;
their rows were never marked); confirm that rather than answer again. R-0282 to R-0292 are
newest and block visible problems. For each: the answer as a new or corrected spec section,
or "already answered by SPEC-NNNN section ...", or "no evidence: why".

| Request | Needed for | Status in REQUESTS.md |
|---|---|---|
| R-0000 | Progress tracking | Open (standing); first delivery in specs/PROGRESS.md |
| R-0100 | Pack 1398 stages 4 and 5, and flyers in play (SPEC-0043 1398; SPEC-0038 Behaviors 44 and 48; SPEC-0040 Behavior 14D item 7) | (none recorded) |
| R-0101 | Pack 1382: how the hero gets from the floor-switch level to the pedestal ring (SPEC-0041 1382 CB4 and the activate-world callback); pack 1397: how... | (none recorded) |
| R-0102 | The hero's candidate list and Roberta's aimed shots (SPEC-0040 Behavior 20; SPEC-0036 Roberta shot launch) | (none recorded) |
| R-0103 | Conflicts and gaps after the R-0080 to R-0102 update (SPEC-0041 1324 and 1382; SPEC-0043 1398; SPEC-0039 886; SPEC-0058 step 25) | (none recorded) |
| R-0271 | The direction of the state 0x12 turn lean (SPEC-0027 Hold and lean terms, Turn lean for state 0x12, field 0x1F8) | Open |
| R-0272 | The hero response to the Plague Serpent's mouth contact during its stun (SPEC-0016 Bite-state details sub 7; SPEC-0040 2a Pending contact shapes, t... | Open |
| R-0273 | Right-stick aim sight samples: two specs disagree (SPEC-0018 Camera and aim queries, corrected 2026-11-09; SPEC-0030 row 126; SPEC-0033 aim sweep) | Open |
| R-0274 | Mode-8 blocked latch: is the pushed eye kept or the entry position restored (SPEC-0027 Blocked latch; SPEC-0027 OQ 76 and SPEC-0018 position pass,... | Open |
| R-0275 | The swept-triangle vertex order of the single-weapon reach test (SPEC-0029 line ~1577; SPEC-0036 hero swing) | Open |
| R-0276 | Faerie Sisters' main-loop ball: aim error or none (SPEC-0011 line ~136 vs line ~390) | Open |
| R-0277 | Stall heals: exact decimal or single precision (SPEC-0050 line ~256 vs SPEC-0021 line ~233) | Open |
| R-0278 | The grab gate: the hero's touched flag and the carry path test (SPEC-0029 line ~1915; SPEC-0064 grab notes) | Open |
| R-0280 | The aim-view marker's model (SPEC-0033 section 23; SPEC-0036 Right-stick aim mode; SPEC-0023 reticle 0x0C) | Open |
| R-0281 | The buy chooser's reference point (SPEC-0050 section 3, Choosing the buyable object; SPEC-0021 Pickup search point) | Open |
| R-0282 | Which bodies fire pack 1335 triggers 8 and 9 (SPEC-0043 1335 Volumes; SPEC-0030 Fire paths, body contact) | Open |
| R-0283 | The grass fringe at the foot of pack 934's stone wall (SPEC-0003 alpha test and blending; SPEC-0046 frame order) | Open |
| R-0284 | Stopping a climb part way up a ladder (SPEC-0022 Square chooser, the ladder row "Stop Climbing"; SPEC-0033 Behaviors 13 and 22, the ladder grab tes... | Open |
| R-0285 | The Swamp Tentacle's target point and lock (SPEC-0040 Behavior 20 item 6 and Open question 210, R-0102; SPEC-0053 3.9; SPEC-0038) | Open |
| R-0286 | The Plague Serpent's mesmerize beams (SPEC-0016 Bite sub 1; SPEC-0034 effect objects and beams) | Open |
| R-0287 | Why the hero is not sent straight back out of pack 752 (SPEC-0006 Doors items 1 to 8, Door prompt and confirm, Edge cases stale door confirm; Inter... | Open |
| R-0288 | What the class 20 shell's two pending contact shapes do for the hero (SPEC-0047 Class 20 State 1 sub-steps 1 and 2; SPEC-0040 Behavior 14A item 2a... | Open |
| R-0289 | A mountain side hidden by the zone gate in pack 880 (SPEC-0006 Binary grids, Zone manager, Query; SPEC-0046 model-part visibility, type-3 node zone... | Open |
| R-0290 | The Sludgy's look (follow-up to SPEC-0004 Skinning and lighting in the vertex program, SPEC-0005 Combining a sample into the pose and Per-bone tran... | Open |
| R-0291 | Which walk call the 909 pump-repair scene uses for Hubert (follow-up to SPEC-0045 open question 29, flag-117 scene part A; SPEC-0030 rows 106 and 1... | Open |
| R-0292 | A flyer that hovers on a wall loses sight every few ticks (follow-up to SPEC-0038 outers 0, 4 and 9 and the lost-sight test; SPEC-0056 Wall confine... | Open |

R-0000 is the standing coverage request; it is Part E.

### Part B. The 40 story goals that failed (and 2 game overs)

`docs/STORY-CHECK.md` lists them ("Failed goals"): a headless run of SPEC-0058's goal lists, with the hero teleported to each goal and fights ended by the developer defeat.
A failure can be the checker's own (its Done flags are forced so the next goal can run). For
each failed goal: is the goal row wrong (correct the goal list's spec), or does a behaviour it
depends on differ from the original (which spec, and what the original does)? Start with
the first ones: Act 1 goals 49, 63, 65, 69 and 95.

### Part C. Our guesses and stand-ins (226, in GUESSES.md)

Every sentence in STATUS where the clean side made its own choice, drew a stand-in, or marked
something unverified, numbered G-001 to G-226 under the feature it belongs to. STATUS is a log,
so some were settled later. Answer by number. Order: hero movement and the camera, combat and
the bosses, level scripts and the story, items and menus, then looks and sound.

### Part D. Corrections to the 67 specs

STATUS records eleven spec corrections, several of which fixed bugs players could see, so
wrong spec statements are costly. With the named code, re-read each spec and send corrected files where a statement is
wrong or missing a case. `docs/SPEC-CHECKLIST.md` has every statement of every spec as a
checkbox: tick the ones the named code confirms and return the ticked copy (optional, but it
gives the clean side a measure of what is confirmed). Start with the specs Parts A to C touched
most.

### Part E. Coverage (standing request R-0000)

Bring `specs/PROGRESS.md` up to date in its own format: per subsystem, the share of the code
that the specs describe and the share confirmed. Add a plain list of game behaviour with no
spec yet, largest first, in words (no function names): this is what the clean side should ask
about next.

### Part F. Black-box checks (only if both games can run there)

Run the v0.1.0 build and the original side by side for the areas `scripts/scenarios.py` checks
and for the bosses, and write `VER-NNNN` reports: what was compared, pass or fail, and the
failing inputs. No explanations from the code; those go into specs.

### Part G. Side-by-side traces

The most direct way to find where the clean build differs from the original: the same button
presses on both, tick by tick, compared. The original's side is black-box recording (allowed
as test vectors); its numbers are what the original did, not how its code does it.

**Sequences.** Short ones (at most about 600 ticks, 10 seconds each), starting on the first
tick the hero accepts input after New Game, in the opening area (pack 909), with only the
sequence's presses from then on. Record at least:
1. Standing still 2 s, then walking forward (left stick fully up) 3 s, then stopping.
2. Running (R1 held) forward 3 s, then a 180-degree turn on the stick.
3. One jump from standing; one jump while running; a jump held against a wall.
4. The attack button tapped once; three times in a row; held.
5. Guard (L1) held while walking.
6. The camera: right stick fully left 2 s, then fully up 1 s; R3 (centre the camera).
7. Walking off a ledge and landing (any ledge near the start).
8. One sequence of your own that shows a difference you noticed.

**Files**, in `outbox/trace/`, two per sequence, comma-separated with a header row:
- `<name>.pad.csv`: `tick, lx, ly, rx, ry, cross, circle, square, triangle, l1, r1, l2, r2,
  l3, r3, start, select, up, down, left, right` (sticks as the pad's 0 to 255 bytes, 128 the
  centre and 0 up or left; buttons 0 or 1).
- `<name>.expect.csv`: `tick, pack, x, y, z, state, hp, mp, eye_x, eye_y, eye_z` from the
  original on the same ticks: the hero's position in world units with y up (the coordinates
  the specs use), the hero state number as the specs number them (SPEC-0033), health and
  magic, and the camera's eye point.
- A line in ANSWERS.md per sequence: its start state (pack, position, facing, flags, items),
  and anything that does not fit the columns.

**Optional:** run the same pad file in the v0.1.0 build too and report the first tick where
they part, with both rows, as a `VER-NNNN`. The clean side will also build a replayer for
these files, so each sequence becomes a permanent test.

### Part H. Whole-area write-ups

After Part E shows which areas the specs describe least, take the ones players meet most
(in this order: the bosses, the common enemies, the level scripts in story order, the hero's
moves, menus and the HUD) and write each area **completely**: every state and what leaves it,
every timer and constant, every edge case, the order things happen in within a tick. One spec
per area (or a corrected existing one), headed "Complete for <area>" with what, if anything,
is still left out.

### Part I. Exact numbers to test against

For the formulas and motions the specs describe, add small worked examples, at most about 20
rows each, in a "Test vectors" section of the spec they belong to: inputs, then the original's
exact result (as many decimals as the original keeps). The clean side turns each into a unit
test, so the build has to match to the number, not just look close. Most useful first:
- the hero's jump, fall and landing heights per tick, walking and running speeds and turning;
- damage and health: each attack's damage to an enemy, enemy damage to the hero, armour and
  charms, knockback distance;
- the camera's follow spring, recentre and collision pull-in;
- enemy and boss timers (attack wind-ups, stun lengths, phase changes);
- drops, prices and the wheel's odds (as rules and results, not tables: big tables stay on
  the disc and the spec says where).

## What comes back: one outbox

```
outbox/
  ANSWERS.md            one table per part: each request, goal, G-number and spec section,
                        its result, and the spec section that holds the answer; then
                        "Found while working"
  SPEC-0068-<topic>.md  new specs, from specs/TEMPLATE.md
  SPEC-00NN-<topic>.md  corrected specs (whole files, with a Revision note), with Part H's
                        "Complete for" write-ups and Part I's Test vectors sections
  PROGRESS.md           Part E
  SPEC-CHECKLIST.md     Part D's ticked copy (optional)
  VER-0001-<topic>.md   Parts F and G (optional)
  trace/                Part G: <name>.pad.csv and <name>.expect.csv per sequence
  PREFLIGHT.txt         the pre-flight scan's clean result
```

The user carries `outbox/` back, reads it, copies the specs into `specs/` and runs Check.cmd
(its spec audit is a second net). The clean side then builds the answers part by part, with a
scenario check for each change, and records them in docs/STATUS.md and REQUESTS.md.
