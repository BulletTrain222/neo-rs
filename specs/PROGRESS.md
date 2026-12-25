# Code coverage

- As of: 2026-12-24
- Disc build: SCUS-97367 v1.00
- Entries: 12947 (2892052 bytes): boot program, game code 7493; level modules 5454 in 163 distinct modules
- Coverage of list: game code of the boot program and every block of every level module. Left out are 1,291 routines identified as console library, C and mathematics library, sound driver, module loader or movie middleware. That split rests on identification, not on reading each one.
- Correction to the 2026-11-28 file: it said that all level module routines were listed. They were not. 728 blocks (94,660 bytes) were missing, among them the first routine of 110 modules. This file counts them; many turned out to be data or empty stubs.

## The new measure

Earlier files estimated "specced" by proxy: a routine counted when the evidence behind a spec referred to it, and a level module counted in full when it had a section. This time every single entry was opened, its behaviour was compared with the spec text, and one of five verdicts was written down: stated, partly stated, missing, wrong, or no statement needed.

| Entries | All | Boot program | Level modules |
| --- | --- | --- | --- |
| Judged | 12947 (none left out) | 7493 | 5454 |
| Need a statement in a spec | 7590 | 4930 | 2660 |
| Right before this round, by count | 89.0 % | 90.5 % | 86.0 % |
| Right before this round, by bytes | 80.0 % | 79.8 % | 80.2 % |
| Corrected or added in this round | 838 | 466 | 372 |
| Still open | 0 | 0 | 0 |

Of the 838 entries, 643 were incomplete or missing and 195 were wrong. 5357 entries (694864 bytes) need no statement: empty hooks, constructors, memory helpers, developer tools, data blocks, and routines that never run.

## How far to trust it

- "Stated" is the verdict of the reader who compared the entry. Three independent checks drew 168 entries and judged them again: 165 verdicts were fully right, 2 statements were incomplete and 1 was wrong. All were repaired. Expect one or two in a hundred elsewhere.
- "Stated" means that a spec says what the routine does. It does not mean that every sentence of a spec is right: sentences about looks, distances, routes and timing in play are not tied to one routine.
- 22 corrections and surprising findings of the first round were decided again from the code by a second reader; all 22 were right.
- After the level modules had been reproduced exactly, they were compared a second time as whole modules with their sections. All 163 have now been compared this way. It turned up about 25 further errors, nearly all small: which call waits, one entity number, one condition. That is a second estimate of what the entry-by-entry comparison leaves behind.
- All enemy, boss, townsfolk and Petpet behaviour was then reviewed a second time as whole behaviours, from the code to the text. Of 449 compared, 322 were right, 72 incomplete and 55 wrong; all were repaired. Small parts were not reached, such as a few simulated fight totals. The build guides for single enemy types were the weakest part (24 of 63 right). A second reader decided the 21 "wrong" corrections in those guides again: all 21 hold. This shows that a verdict of "stated" for one routine does not guarantee the order and interplay of a whole behaviour.
- The main story was compared step by step with the level modules: 443 rows, 403 right, 40 corrected. SPEC-0068 (roadmap) is new; in a sample of 25 of its 215 steps 24 were right, and the other was repaired.
- Rendering, effects, camera, menus, sound, items, saving, area loading, dialogue, start-up and the parts of hero combat, enemy rules and character movement not reached before were then reviewed the same way: 1101 comparisons (some behaviours twice), 662 right, 299 incomplete or missing, 140 wrong. All but a few small points were repaired. Surprising findings were decided by a second reader; where two readers disagreed (exit doors, loudness curve, coin slots) a further check decided. Hidden errors remain most likely in edge cases, made-up test vectors and answers to open questions that were only read.
- The specs still carry 149 "Low" and 1597 "Medium" or "Medium-High" labels, against about 360 and 4,870 before the round. Some are mentions in explanations. Most of the rest concern looks, sound, walking routes, console rounding or intent, which code cannot settle.

## Exact reproduction of the code

| Part | Reproduced exactly |
| --- | --- |
| Boot program | all 9,141 functions, 1,913,604 code bytes, library code included |
| Level modules | all 163 distinct modules; the 173 rebuilt level files equal those on the disc |

This confirms how the code was understood. It does not by itself confirm the specs. A few functions are assembly, only where the original was too.

**Implemented.** The state of the rewrite is not measured here.

## By owning spec

Specs without a row (stories, build guides, atlas, hazards, minigames, unused content) cut across these groups and own no routines.

| Owning spec | Routines | Code bytes | Need a statement | Right before | Fixed or added | of these wrong | Open |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SPEC-0001 GAMEFILE.DAT archive index | 9 | 936 | 6 | 83 % | 1 | 0 | 0 |
| SPEC-0002 Identifying resource types in GAMEFILE.DAT | 4 | 2140 | 1 | 0 % | 1 | 1 | 0 |
| SPEC-0003 Texture chunks, palettes, and material texture state | 60 | 15144 | 40 | 98 % | 1 | 0 | 0 |
| SPEC-0004 Static models and meshes | 36 | 8544 | 22 | 73 % | 6 | 3 | 0 |
| SPEC-0005 Skeletons, animation and skinning | 178 | 50412 | 120 | 92 % | 10 | 0 | 0 |
| SPEC-0006 Areas, world packs and what they place | 189 | 28332 | 97 | 87 % | 13 | 3 | 0 |
| SPEC-0007 Game-logic timing | 47 | 4136 | 41 | 88 % | 5 | 2 | 0 |
| SPEC-0009 Audio clips, music streams and music selection | 98 | 13840 | 56 | 88 % | 7 | 3 | 0 |
| SPEC-0010 Boss behavior: Cloud Beast | 55 | 16252 | 35 | 66 % | 12 | 4 | 0 |
| SPEC-0011 Boss behavior: the Faerie Sisters | 34 | 16104 | 28 | 89 % | 3 | 2 | 0 |
| SPEC-0012 Boss behavior: Black Knight | 55 | 24884 | 47 | 74 % | 12 | 1 | 0 |
| SPEC-0013 Boss behavior: Gelert Assassin | 79 | 24188 | 75 | 87 % | 10 | 3 | 0 |
| SPEC-0014 Boss behavior: Ixi Chief | 58 | 12904 | 42 | 95 % | 2 | 2 | 0 |
| SPEC-0015 Boss behavior: Juppie boss | 15 | 7648 | 15 | 100 % | 0 | 0 | 0 |
| SPEC-0016 Boss behavior: Plague Serpent | 13 | 7240 | 13 | 92 % | 1 | 0 | 0 |
| SPEC-0017 Encounter behavior: Spyder Nest | 10 | 2544 | 10 | 90 % | 1 | 1 | 0 |
| SPEC-0018 Ground height, navigation meshes and object collision queries | 219 | 72868 | 138 | 90 % | 14 | 4 | 0 |
| SPEC-0019 Boss behavior: Werelupe King | 46 | 15412 | 44 | 84 % | 7 | 3 | 0 |
| SPEC-0020 Boss behavior: Gnarfas | 29 | 11400 | 28 | 82 % | 5 | 0 | 0 |
| SPEC-0021 Items, pickups, drops and money | 325 | 55508 | 264 | 95 % | 13 | 5 | 0 |
| SPEC-0022 Dialogue, text and progress flags | 162 | 34544 | 100 | 84 % | 16 | 1 | 0 |
| SPEC-0023 In-game HUD | 182 | 23664 | 128 | 98 % | 3 | 0 | 0 |
| SPEC-0024 Game design tables (resource 533) | 60 | 6964 | 32 | 91 % | 3 | 2 | 0 |
| SPEC-0025 Save game | 129 | 22492 | 77 | 94 % | 5 | 0 | 0 |
| SPEC-0026 Game flow, attract mode and movies | 211 | 23384 | 111 | 86 % | 15 | 2 | 0 |
| SPEC-0027 Camera and projection | 230 | 58704 | 161 | 94 % | 9 | 4 | 0 |
| SPEC-0028 World lights, effect spawns, object records and collision primitives | 216 | 46272 | 136 | 88 % | 16 | 1 | 0 |
| SPEC-0029 Enemy and creature behavior framework | 479 | 130364 | 291 | 94 % | 18 | 5 | 0 |
| SPEC-0030 Level script modules and host API | 574 | 66252 | 500 | 95 % | 24 | 6 | 0 |
| SPEC-0031 Sound banks and sound blocks | 146 | 29484 | 82 | 93 % | 6 | 2 | 0 |
| SPEC-0032 Level scripts (pilot set) | 119 | 12740 | 45 | 87 % | 6 | 5 | 0 |
| SPEC-0033 Controller input, hero locomotion and hero height follow | 385 | 111296 | 274 | 94 % | 17 | 6 | 0 |
| SPEC-0034 Visual effects and particles | 546 | 83736 | 375 | 94 % | 21 | 10 | 0 |
| SPEC-0035 Front-end menus and UI database | 231 | 58432 | 197 | 84 % | 31 | 16 | 0 |
| SPEC-0036 Hero combat, health, magic and status effects | 471 | 101580 | 345 | 79 % | 72 | 5 | 0 |
| SPEC-0037 Level scripts (set A) | 266 | 36076 | 146 | 90 % | 14 | 14 | 0 |
| SPEC-0038 Common enemy behavior (behavior class 17) | 166 | 58904 | 128 | 94 % | 8 | 2 | 0 |
| SPEC-0039 Level scripts B | 418 | 91036 | 281 | 92 % | 22 | 8 | 0 |
| SPEC-0040 Character runtime (shared by heroes, NPCs and enemies) | 846 | 113548 | 299 | 93 % | 20 | 3 | 0 |
| SPEC-0041 Level scripts (25 modules) | 698 | 162572 | 493 | 92 % | 38 | 4 | 0 |
| SPEC-0042 Level scripts D | 971 | 221772 | 310 | 75 % | 77 | 14 | 0 |
| SPEC-0043 Level scripts E | 978 | 211600 | 329 | 76 % | 78 | 8 | 0 |
| SPEC-0044 Level scripts (12 modules) | 894 | 220640 | 423 | 88 % | 52 | 19 | 0 |
| SPEC-0045 Level scripts | 1110 | 351524 | 633 | 87 % | 85 | 10 | 0 |
| SPEC-0046 Rendering and draw order | 523 | 107380 | 234 | 89 % | 25 | 7 | 0 |
| SPEC-0047 Petpets (companion creatures) | 51 | 13896 | 47 | 91 % | 4 | 1 | 0 |
| SPEC-0048 World interactables: breakables, lock chests, switch groups and movable-block control | 69 | 20588 | 63 | 89 % | 7 | 0 | 0 |
| SPEC-0049 Story progression and game-state flags | 14 | 1696 | 11 | 100 % | 0 | 0 | 0 |
| SPEC-0050 Shops and economy | 11 | 1828 | 11 | 100 % | 0 | 0 | 0 |
| SPEC-0051 Map page (area pictures, area selection, icons, cursor, pulses, hero marker, return to the journal) | 35 | 23788 | 32 | 94 % | 2 | 0 | 0 |
| SPEC-0052 In-engine cutscenes | 18 | 3424 | 18 | 89 % | 2 | 0 | 0 |
| SPEC-0053 Hero switching and the party state | 23 | 5528 | 21 | 81 % | 4 | 0 | 0 |
| SPEC-0054 Boss behavior: the Darkest Faerie | 43 | 10280 | 41 | 95 % | 2 | 0 | 0 |
| SPEC-0055 Hero death, revive, respawn and falls | 17 | 2436 | 17 | 100 % | 0 | 0 | 0 |
| SPEC-0056 NPC AI modes, walk-to-point routines and proximity items | 55 | 18492 | 49 | 94 % | 3 | 1 | 0 |
| SPEC-0060 Foliage patches (type 16) | 32 | 14700 | 28 | 68 % | 9 | 2 | 0 |

## What is still not known

### A. Needs the original game to be run

1. How things look: many effects, blends, fades, the exact sampling of soft sprites, camera cuts.
2. Whole fights and enemy waves from start to end. Hit ticks and reach are computed for a hero who stands still.
3. Walking routes with a real hero: story routes were computed from ground, walls and jump rules, not played.
4. Real loading times, and what a player sees while something loads.
5. How sounds are heard: names of sound cues come from their labels.

### B. Needs the console itself

1. Rounding in the last digit of some results, and of the vector unit.
2. Controller rumble and the picture on a television.

### C. Cannot be known from the disc

1. Why something was built or cut, and the authors' names for most values.

### D. Left out on purpose (no effect on normal play)

1. Developer screens, debug text and debug drawing.
2. Routines, lines and areas that nothing starts (SPEC-0061, SPEC-0066).
3. The inside of the console library, the sound driver and the movie decoder, beyond what playing the disc's own data needs.
4. The checklist of the request pack (42,407 lines from the November texts) was not worked through line by line. It is replaced by the comparison above, which starts from the code. A fresh checklist would have to be made from the present specs.
