# Code coverage

- As of: 2026-11-28
- Disc build: SCUS-97367 v1.00
- Functions listed: 12217 (boot program, game code: 7491; level modules: 4726 in 163 distinct modules)
- Coverage of list: game code only. From the boot program, 1769 routines (345944 bytes) identified as console library, C and maths library, module loader, sound driver or movie middleware are left out. The split rests on identification, so a few small support routines the game does use (memory card, debug text, graphics helpers) may be on the left-out side. Level code modules (chunk type 37; 173 world packs, 163 distinct modules) are all listed, identical modules once.
- Not comparable with the 2026-10-23 file: that one included the library code, counted 163 table heading rows as level-module functions (4889 instead of 4726), and gave no described or confirmed share.

| Stage | Functions | Code bytes | % of bytes |
| --- | --- | --- | --- |
| Total | 12217 | 2779628 | 100.0 |
| Analyzed | 12217 | 2779628 | 100.0 |
| Specced | 10737 | 2716960 | 97.7 |
| Implemented | not measured | not measured | not measured |
| Verified | 6865 | 985864 | 35.5 |

Read "Specced" as a ceiling and "Verified" as a floor. The next section says why.

| Part | Code bytes | % Specced (ceiling) | % Specced (stricter) | % Verified |
| --- | --- | --- | --- | --- |
| Boot program, game code | 1566328 | 96.0 | 89.6 | 62.9 |
| Level modules | 1213300 | 100.0 | no stricter measure | not measured |
| Both | 2779628 | 97.7 | 94.1 (level modules as in the ceiling) | 35.5 (level modules counted as 0) |

## How the shares are measured

All shares are by bytes of original code. "Analyzed" means only that a routine has been assigned to a subsystem and an owning spec.

**Specced (described).** An estimate by proxy, not a statement-by-statement audit.

- Boot program: a routine counts when the written evidence behind the specs refers to that particular routine. Bulk inventory tables and the logs of the instruction comparison below do not count. "Stricter" requires two or more separate pieces of evidence.
- Level modules: a module counts in full when a level script spec has a section for it (all 163 do). This is coarser than the boot measure. Routines that never run are mostly not described, and some values inside a section are left unnamed.
- Reference to a routine is not the same as a spec stating all it does. A hand check of 20 counted boot routines, drawn at random with larger routines more likely, found 15 whose behaviour a spec states, 4 that a spec only implies or covers in part (mostly small set-up helpers) and 1 developer tool with no player-visible behaviour. So for the boot program a fair estimate of "a spec states what this does" is about three quarters (with so small a sample, anywhere from about 55 to 90 per cent), and about 90 per cent counting the partly covered ones.

**Verified (confirmed).** Boot program only: a routine counts when an independent restatement of it reproduces the original machine instructions exactly, compared word for word by an automatic test.

- This confirms how the routine has been understood. It does not confirm that every spec sentence about it is right or complete.
- Almost all of the remaining 580464 boot bytes have also been restated, but their comparison still shows differences. They are not counted, and some earlier restatements contained mistakes.
- Level modules: their sections come from the modules' own instructions and disc data, but this comparison has not been applied to them.
- Watching or driving the original game is not counted in any figure. It has covered only isolated points.
- 45 boot routines (40748 bytes) are developer tools (tuning screens, debug text and shapes). Without them the boot share is 63.8 per cent.

**Implemented.** The state of the rewrite is not measured here.

## By subsystem

A subsystem is the group of routines assigned to one owning spec. SPEC-0032, 0037, 0039 and 0041 to 0045 hold the level modules. The story, hazard, minigame, build guide and atlas specs (SPEC-0057 to 0059 and 0061 to 0067) cut across these groups and have no row.

| Subsystem | Code bytes | % Specced | % Verified |
| --- | --- | --- | --- |
| HUD (SPEC-0023) | 23664 | 93.6 | 77.9 |
| NPC AI and walk (SPEC-0056) | 18504 | 100.0 | 85.4 |
| archive (SPEC-0001) | 908 | 83.7 | 100.0 |
| areas and world packs (SPEC-0006) | 28332 | 94.8 | 78.3 |
| audio clips and music (SPEC-0009) | 12568 | 90.4 | 76.5 |
| boss: Black Knight (SPEC-0012) | 24884 | 99.4 | 47.2 |
| boss: Cloud Beast (SPEC-0010) | 16252 | 96.8 | 47.3 |
| boss: Darkest Faerie (SPEC-0054) | 10280 | 100.0 | 88.3 |
| boss: Faerie Sisters (SPEC-0011) | 16104 | 99.2 | 62.2 |
| boss: Gelert Assassin (SPEC-0013) | 24188 | 98.5 | 94.1 |
| boss: Gnarfas (SPEC-0020) | 11400 | 100.0 | 77.1 |
| boss: Ixi Chief (SPEC-0014) | 13104 | 97.2 | 73.8 |
| boss: Juppie (SPEC-0015) | 7608 | 100.0 | 49.3 |
| boss: Plague Serpent (SPEC-0016) | 7240 | 100.0 | 42.9 |
| boss: Werelupe King (SPEC-0019) | 15412 | 99.8 | 71.1 |
| camera (SPEC-0027) | 57408 | 91.7 | 49.4 |
| character runtime (SPEC-0040) | 113412 | 91.5 | 63.8 |
| chunk files and resource types (SPEC-0002) | 2140 | 100.0 | 39.1 |
| common enemies (class 17) (SPEC-0038) | 58888 | 98.6 | 63.4 |
| cutscenes (SPEC-0052) | 3424 | 100.0 | 70.3 |
| design tables (SPEC-0024) | 6908 | 95.0 | 82.1 |
| dialogue and flags (SPEC-0022) | 34388 | 94.8 | 48.9 |
| encounter: Spyder Nest (SPEC-0017) | 2544 | 100.0 | 68.6 |
| enemy framework (SPEC-0029) | 130884 | 97.8 | 51.4 |
| foliage patches (SPEC-0060) | 14700 | 100.0 | 58.3 |
| front end (SPEC-0035) | 57980 | 98.2 | 51.3 |
| game flow and movies (SPEC-0026) | 21952 | 78.6 | 69.9 |
| game timing (SPEC-0007) | 4172 | 90.9 | 85.8 |
| ground and navmesh (SPEC-0018) | 72868 | 97.4 | 45.4 |
| hero combat (SPEC-0036) | 101664 | 95.6 | 72.4 |
| hero death and respawn (SPEC-0055) | 2436 | 100.0 | 100.0 |
| hero switching (SPEC-0053) | 5528 | 100.0 | 55.5 |
| input and locomotion (SPEC-0033) | 109588 | 98.0 | 51.9 |
| items and drops (SPEC-0021) | 54384 | 96.2 | 76.1 |
| level script host API (SPEC-0030) | 63032 | 93.6 | 87.5 |
| level scripts (batch A) (SPEC-0037) | 25228 | 100.0 | not measured |
| level scripts (batch B) (SPEC-0039) | 71884 | 100.0 | not measured |
| level scripts (batch C) (SPEC-0041) | 150524 | 100.0 | not measured |
| level scripts (batch D) (SPEC-0042) | 209348 | 100.0 | not measured |
| level scripts (batch E) (SPEC-0043) | 200916 | 100.0 | not measured |
| level scripts (batch F) (SPEC-0044) | 205216 | 100.0 | not measured |
| level scripts (batch G) (SPEC-0045) | 342584 | 100.0 | not measured |
| level scripts (pilot) (SPEC-0032) | 7600 | 100.0 | not measured |
| map page (SPEC-0051) | 23788 | 100.0 | 10.6 |
| models and meshes (SPEC-0004) | 8544 | 95.1 | 69.5 |
| petpets (SPEC-0047) | 13896 | 98.7 | 92.4 |
| platform services, replaced (SPEC-0008) | 780 | 88.7 | 97.9 |
| rendering (SPEC-0046) | 103604 | 95.8 | 67.4 |
| save game (SPEC-0025) | 22172 | 94.6 | 70.6 |
| shops and economy (SPEC-0050) | 1828 | 100.0 | 58.6 |
| skeletons and animation (SPEC-0005) | 49796 | 97.6 | 55.9 |
| sound banks (SPEC-0031) | 26480 | 95.0 | 60.4 |
| story progression (SPEC-0049) | 1696 | 100.0 | 100.0 |
| textures and materials (SPEC-0003) | 14308 | 95.5 | 55.4 |
| visual effects (SPEC-0034) | 83828 | 93.5 | 74.2 |
| world interactables (SPEC-0048) | 20588 | 100.0 | 63.1 |
| world objects and lights (SPEC-0028) | 46272 | 98.0 | 61.5 |

The platform row is small because the library code is no longer counted. The low map page figure comes mostly from one large start-up routine that fills a table.

## Behaviour with no spec yet

No subsystem and no level module is without a spec. What is missing is narrower: single rules, values and conflicting readings inside existing specs. The order is a judgement of how much play each group can touch, largest first; it is not measured in bytes. This list comes from the open questions and "not known" statements of the current specs and from the answers of the 2026-11-28 request round written so far. It is a selection, not every open question.

### A. Gaps that affect play (worth a request when they come up)

1. **Story routes through scripted scenery.** In the shrine cluster before the end game (packs 1392 and 1393, story goals 540 and 541) the gate, platform and door rules are specified, but how the sinking corridor platforms leave a walkable way, and the way on past the first closed guard-room doors, are not settled. Several other written story routes were judged from floor heights only, without walls and rails (SPEC-0058).
2. **Conditions and values inside level scripts.** Some branch tests and arguments are not given, mostly in SPEC-0041: an extra condition on an idle-animation helper, the record tests that gate some trigger branches, which message some proximity calls pass on some paths, and which asset some movie and sound numbers name. Many story flags and level states have no known meaning beyond their use.
3. **Hero combat rules.** Which of two hero-stance tests gates the slow status and the boss weak points; where the value that makes a swing count as landed is cleared; one case that conflicts with Roberta never recoiling; the starting offset of the Lava charm's orbit (SPEC-0036).
4. **Enemy and boss rules.** What some enemy attack release handlers spawn and which enemy kinds use them; whether the Draik's spit expires and how fast its breath beam grows (SPEC-0029); how far ahead the Ixi Chieftain looks for hero shots (SPEC-0014); the contact shape of the Black Knight's floor-strike stun (SPEC-0012); which body parts two tracked points of the Gelert Assassin follow (SPEC-0013).
5. **Travel and area loading.** Whether arriving in an interior also moves the partner hero; whether reloading a character set keeps its activation filter; what the hero does when a destination has no entry list; whether a player can ever lose defeated-enemy memory through streaming (SPEC-0006, SPEC-0026). Where some deadly water lies in packs 1300, 1335 and 886 (SPEC-0055).
6. **Camera.** Which callers use the second object sweep; the settling steps of several less common eye collision shapes; which stored position of a movable block the camera sweep reads (SPEC-0027 open questions 69 to 72, 74 and 75).
7. **Ground and collision.** The constants of spring surfaces and where they come from (SPEC-0018).
8. **Script calls at low confidence.** Ten catalogued calls, mostly simple queries, do not have an established argument use, return value or effect (SPEC-0030, rows below 295 marked L).
9. **Smaller rules.** A speed test and a random draw order in foliage (SPEC-0060); a petpet rest timer (SPEC-0047); two readings of the stored frame-rate value (SPEC-0007); some stop and restart values of a sound held on a character (SPEC-0005); what switches on the fade of some HUD elements (SPEC-0035).
10. **Looks with no known rule.** The purpose of a second family of draw passes (shadow, reflection or overlay), and whether the game has any fog (SPEC-0046).

### B. Described from the game code and disc, never confirmed in play

These have rules but nobody has watched the original do them, so a wrong reading would not yet show. The specs carry about 170 "needs a runtime check" marks.

1. Whole fights and enemy waves from start to end, including the lobbed summon burst of the final boss.
2. Common enemies in play: rising again, confusion, how many of a group attack, alarm groups, hidden peers joining a chat.
3. Traversal: ledge, ladder, climb panel, block push and pull, and grab-line states and how they look, including a hang under a tilted edge that may never finish.
4. Level set pieces: camera arrivals on entering a world, moving platforms, breakable rooms and release scenes, and the full plate puzzle of pack 1324.
5. Story routes with a teleported or walked hero, especially those marked Low or Medium in SPEC-0058.
6. Picture and sound: appearance of many effects, audible timbre and timing, and controller rumble on real hardware.

### C. Left out on purpose (no effect on normal play)

1. Developer tuning screens, debug text and debug drawing.
2. Level-module routines that no known path starts (SPEC-0061).
3. Cut and developer worlds are only partly specified, with their own open questions (SPEC-0066).
4. Console library, sound driver and movie middleware internals beyond what SPEC-0008, SPEC-0009 and SPEC-0031 need for playing the disc's own data.
5. Memory-layout and allocator details, and save or card paths that nothing requests.
