# SPEC-0049: Story progression and game-state flags

- Answers: D1131; D1120; D1110; D1046 (Act 3 boss order, roadmap pointer); D1038; proactive (open question sweep, round 10); proactive (open question sweep, round 9); proactive (open question sweep, world and talk); proactive, none requested (story progression, game-state flags, new-game start and stage changes); R-0142 (what follows movie 85); R-0148 (flag 678 and the other characters of pack 1139); proactive (open question sweep, story flags); proactive (spec consistency pass); proactive (disassembly confirmation); proactive (flag and walk survey); proactive (timeline and reward check); correction pass 2026-11-28 (correction pass: flag 189 wording); proactive (side-quest, never-true and finale checks 2026-11-29); proactive (quest effects and lines re-check 2026-11-29); D133; D155; D292; D317; D333; D676; D696; D769; D791; R-0374 (side-quest steps); D929; D975; D988; D1169
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: per section. Bitmap rules, save copy and test vectors: High. New-game start rules and the stage-table contents: High for the rules and for the table contents (D769). Act-start flag writes: High for the three flags, for their not notifying watchers and for the act-start callers. Ending: High for the calls, the finale trigger's volume and the timeout ending's reachability; High that the finale is reachable in play (no play check). Movie gate flags: High. Writers of the bitmap: High (the list is closed). Script setters of the main-story flags: High. Flag 337 is set in pack 1382: High; that it also gates the final fight: High; the route through packs 1391 and 1382: High for the code, not played. Act structure by quest rows: Medium-High. Act 3 boss list: High for all five areas (the swamp settled by D791) and for the order. Boss gates: High for the Plague Serpent gate and victory flags (D791). Flags 592 and 593 chain: High. Side-quest flag owners and the never-true list: High. Music selector 4's bit 58 setter: High. Quest rows: row fields, widths and the start-flag and done-flag tests: High (D769); the completion meaning: High; the stage meaning as a map marker kind: High; the stage is fixed disc data with no writer: High.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (correction pass) Flag 189 needs a fire Mote on the shield, not a raised shield.
- (correction pass) Item 5: the south gate. Rows of flags 227 to 229: item 23.
- (correction pass) Act 3 bosses: the swamp does not have to come first; swamp, Market Town and Werelupe woods are free in order, only the farm and Cogham need the mended bridge; pointer to the roadmap added
- (correction pass) Harris rescue trigger is on a limb of the east tree, not on a hill
- (correction pass) World key 12 belongs to flag 106 and to Act 4; flags 107 to 110 also come on during the Whinny stage of pack 1398
- (correction pass) Side quests: start and done conditions of rows 167, 176, 180, 197, 212, 220, 221 and 225 to 229 corrected; two Silver Neggs at flag 593; posies need Josh first; new list of what happens when side quests are done out of order, too late or twice
- (correction pass) Flags 258, 274 and 562 corrected.
- (correction pass) Final-fight entry: the statement that nothing else leads into pack 1432 now excepts the fight's own stairwell 1427.
- (correction pass) Act-start setup: the teardown tail (combat, effects, petpet) runs only for numbers 1 to 4, not for other numbers; number 1 runs it too.
- (correction pass) Whinny round-up count: it writes at most one flag per frame, at the third member's turn; two Whinnies penned in one frame skip the flag in between (item 6, test vector 8 of Who writes the flags, Open question 30).
- (correction pass) Movie 69: pack 1411 registers its trigger (index 17) on every load with no flag test (the flag 95/334/336/338 registration condition was wrong). Movie 3 gate: the three characters' combined hit points must have fallen by 31 or more (now High).
- (correction pass) Pack 777 init: only object 0 depends on the 592/593 quest state; door objects 1 to 6 are posed on every load. A load keeps bitmap bit 743.
- (correction pass) Flag 13: the cloak sale works with entity 94 as well as 72 and 75 (one routine; only 94 is loaded when the story needs it).
- (correction pass) Journal rows during Act 2: rows 68 and 69 belong to the end of Act 1; Act 2 rows are 70 to 89.
- (correction pass) Edge cases: an out-of-range Set or Clear writes no bit but the notifying forms still send the script notice.
- (correction pass) Flag 9 is set by stages 0, 4 and 5; start index 4 as well as index 0 begins with flag 182 off.
- (correction pass) Boss gates, flag 83: pack 1217's init sets flag 83 only when the Act 3 start flag 248 is set, but sets flag 81 on every load; the text said both were set only when 248 is set.
- (correction pass) Flags with no script setter, flag 268: stages 2 and 3 also set the done flag 269 of row 129, so the row stays unlisted from start indices 3, 6, 7 and 8 (the text said those starts list it).
- (correction pass) Flag 668 is written twice by the end-scene thread itself: once inside a helper it calls for the boss's collapse, and once directly after the camera is restored, just before it starts the follow-up thread; the follow-up thread writes nothing to it.
- (correction pass) Survey: 512 flags have a fixed-number setting site that runs in play (490 named by a read or quest row); 34 more are set in play only through computed or shared-branch calls (128-135, 160, 166, 167, 169, 208-210, 253-256, 607-612, 623, 632, 634, 669-674).
- (correction pass) Quest steps rule 4: counts restated. Fixed-number setting sites cover 204 of 238 done flags and 196 of 238 start flags; with computed sites 214 and 212; with stage-table writes 220 and 220.
- (correction pass) Quest steps rule 6: rows with the done flag set at a fixed-number site are 38, 106 and 60 for stages 0, 1 and 2 (44, 110 and 60 with computed sites); the old 32, 96 and 55 were stale.
- (correction pass) Init rules: pack 1217 sets flag 81 on every load and flag 83 only when flag 248 is on (the old text said both under 248).
- (correction pass) Flag 0 (pack 1394): the read is an unconditional entry test, not a hero-death recovery step; the stale wording in Edge cases is replaced.
- (correction pass) Writers list: the world reset (clears all 93 bytes quietly, bit 743 included) is now listed as a writer.
- (correction pass) Boss gates: flag 83 is also set by the Act 3 start in pack 1327; flag 273 is also read by packs 1244, 1250, 1251 and 1255.
- (correction pass) Never-true flag 0: the pack 1394 read is an unconditional entry test for an already-solved room, not part of a hero-death recovery. Timeout ending: movie 80 is queued, not waited for. Finale volume height 3.0.
- (correction pass) Open question 35 resolved: both callers of the stage routine pass the award argument.
- (correction pass) Never-true rows: Sowter's offer word is read by his talk (the offer is not repeated), Mistress Morag's hidden lines are about her own wand, pack 753 loads character set 2, and the Money District draw for flag 105 comes first, and flag 510 gates lines of both Giovanni and Gershwin. Owners table: the effect of flags 688 and 690 on villager talk corrected; the treasury sets flag 699 before the barrier animation, which has one sound.
- (correction pass) World layout table, flag 89: the gated cylinder of pack 986 is a grab line that opens up, not a solid object. Oubliette row: a lever needs the hero standing in its trigger and a newly pressed Square; no lever object is tested.
- (correction pass) Added a compact story-flag reference (flag, role, set by, read by, flag-cue entry).
- (correction pass) Quest rows, flag glosses: arena rank flags 381 to 385 are set by pack 1023 on the return from the arena (win result), not by pack 1176, whose copy of that routine is never called; pack 1176 only sets flag 380 on a defeat.
- (correction pass) Survey and Open question 3: the list of flag calls whose number is not one constant was incomplete (arena rank, Master Torak lessons, Altador arena rounds, delivery tasks, and the 934 set calls added).
- (correction pass) Who writes the flags: flag 9 is set only by stage 0 (not stages 4 and 5); pack 1246 also re-writes flag 273 after it is already on; pack 1407 Init also writes flag 100, with no effect in play; level pickup callbacks can set flags; the on-branches of flag 52 choose character sets in packs 880, 886, 1083 and 1230, not only debug prints.
- (correction pass) Test vectors 17 and 20 and Open question 9: wrong pack numbers (1384, 1385, 1324) corrected to 1140, 1143 and 1074; the Magic Skull placement in resource 1076 is in a character set that pack 1074 loads during the quest step.
- (correction pass) Open questions: flags 447, 449, 451 and 453 now stated as written only by a talk routine that never runs (was: no known writer).
- (correction pass) Stage table rows are two signed 16-bit values (4 bytes, confirmed by the table's own row size), a negative flag is skipped (only -1 occurs, twice, both stage 7), twelve repeated rows are harmless; the item-grant table has 179 six-byte rows, one with item -1 is skipped, stage 2 lists item 36 twice so start indices 3 and 8 give 2 of it; a start index outside 0 to 8 applies nothing and behaves like index 0 without resetting the chosen-slot values or switching the hero; the final-fight landed-window counter starts at exactly 900 and the fight clock reaches 0.0 on pass 10797 (179.95 s) with the original's truncating subtraction, 10800 with round-to-nearest; the quest rows' widths and the journal's start-flag test are settled (36-byte rows, signed 32-bit ids at +4 and +8, start flag clear hides the row, done flag set hides it, the debug override lists every row with both ids valid).
- (correction pass) Plague Serpent gate settled from the swamp's own level module: it starts its watcher and the fight trigger only while flag 263 is clear; the hero's contact sets level state 8, the intro sets state 9, the serpent's death sets state 11, and the victory sequence sets flags 263, 75, 50 and 70, plays movie 38 and sets state 12. The neighbouring village module only reads 75 and 76. Act 3 boss list and writer list updated; quest row 116's listing window corrected to start at flag 322 (Faerie Sisters fight end), not the King Skarl rescue.
- (correction pass) Added a side-quest step table (rows 158 to 237: who sets each flag, where, and what is given), what disc data does and does not tie quests to, and the steps with more than one place.
- (correction pass) Plague Serpent victory: 1 tick wait, then camera track, line, 2.0 s, camera return, and only then the done marker.
- (correction pass) Quest table: start conditions of rows 168, 169, 173, 176, 177, 197, 213, 214 and the setter of flag 592 corrected.
- (correction pass) Lighthouse pay-out: the claimed permanent lock is removed; flag 591 has a setter and the talk is only suspended.
- (correction pass) Flags 592 and 593: the still pose of the characters, the full ending sequence, the single starter of the callback, and the slot rule raised to High.
- (correction pass) Item sources: only one Lodestone and only one resource with Spyder Venom drops are loaded in play; flag 64 is not set through the knights' table; flag 0 has no reader in the boot program; flags 596 to 600 belong to the Altador Coliseum, not to Meridell's arena; the flag 89 mechanism is the flagpole of pack 986.
- (correction pass) Side quests, steps and rewards: the flag conditions of the Magic Skull, Mote and similar quests, the places of the needed items and the rewards are now tied to the lines that give them; the Mote quest pays 500 charges of the Nova Mote and takes nothing.
- (correction pass) Flag 218: only the callback of pack 732 sets it in play; pack 742 is never entered.
- (correction pass) Movie gates: the rows for movies 52 to 54 follow the stages of the arena fight, and the movie 72 row waits ten ticks.
- (correction pass) Final chain through packs 1391 and 1382, and the Act 3 area order, are rewritten from the code: only the start flag of the act and the bridge builder's test force an order.
- (correction pass) Test vectors 11 to 14, 16, 17 and 19 to 23 and vector 25 (d) recomputed; open questions 8, 9, 14, 23, 27, 29 and 31 settled.
- (correction pass) Act structure: quest rows 116 to 119 are grouped with Act 3 (they finish before the Act 4 start flag); row 120 spans the change.
- (correction pass) New section "Every flag": for each of the flags that anything names, the packs, boot routines, item texts and quest rows that set, clear and read it, from every flag call of all level modules.
- (correction pass) Lists added: 21 flags that play sets and nothing reads, 60 flags that are read and never on in a game from start index 0, and the 31 quest rows that can never start and the 3 that can never finish.
- (correction pass) Survey counts rewritten with their counting rules: 546 flags set by level scripts in play, 551 with the boot program, 24 set only by code that never runs, 173 with no set call.
- (correction pass) Flags 128 to 135 are read by pack 1023 (to place the Meerca), and flag 74 by the world key check; both stood in the list of flags that nothing reads.
- (correction pass) Story-flag table: rows added for flags 60, 83, 216, 258, 273, 358, 364 and 368, with the boss and engine readers; flag 6 is not in the world key check.
- (correction pass) Flags 465, 546 and 458 also pick item description texts; 90, 146 and 458 join the flags that only the stage table sets.
- (correction pass) Quest-step counts corrected: two done and two start flags are set only by the boot program, four and six only by the stage table.
- (correction pass) The library books cannot be used out of order, so the dead end with flag 256 does not happen in play; open questions 3, 9 and 28 settled.
- (correction pass) Side-quest gates of the smithy and the village explorer rows, and the frame count of the final fight clock, corrected from the module code.

## Summary

The game keeps one story-progress bitmap of 743 flags, numbered 0 to 742. Level scripts read and set it through two script calls. The save slot copies it as a 93-byte block. New game sets flags from a stage table on disc: it applies the stage rows for the chosen start index. The act-start setup (script call TriggerActStart, SPEC-0053 3.7) sets one flag for each of acts 2, 3 and 4. A movie plays only when its level script condition on these flags holds. Flags 592 and 593 belong to a side quest (quest rows 228 and 229, the traitor knight) whose last step runs in archive resource 777 (see Behavior, flags 592 and 593). With this spec the clean side can build the flag store, the save copy, the new-game start, the act-start flag writes and the movie-gate checks. The order of the main story, step by step, is in SPEC-0058; the roadmap of all four acts is SPEC-0068. Quest steps use the same bitmap: each step has a start flag and a done flag, the journal lists a step when its start flag is set and its done flag is clear, and a level script completes the step by setting the done flag.

Note on SPEC-0035: its start-index table labels the per-index numbers as stage ids, the same as this spec. Those numbers are stage ids, not flag ids. The flags they set come from the stage table described here.

## Where it lives on the disc

- Live bitmap: runtime memory only, not on disc. The clean side keeps its own copy.
- Default table: 743 32-bit entries at virtual address 0x0032C2A0 in the boot program's data. The table lies after the file-backed part of that data, so it is zero in memory. There are no default flag values on disc (SPEC-0022, Progress flags).
- Stage table ("table 11"): in archive resource 533, read through the archive reader (SPEC-0001). 674 rows, of which 2 have flag -1 and are skipped.
- Save slot: the bitmap is 93 bytes at offset 0x030 of each save slot (SPEC-0025, Progress-flag bitmap).
- Script calls: QueryGameState (call 147) and SetGameState (call 148) (SPEC-0030).
- Movie play conditions: written in the level scripts; they are data the clean side reads from the level scripts, not from this spec.
- Flags 592 and 593: bits in the same bitmap. Their setters are in the level modules of archive resources 772 and 777 (see Behavior, flags 592 and 593).
- Quest table ("table 1"): 238 rows of 36 bytes each, in archive resource 533. Read it through the archive reader (SPEC-0001). Rows 0 to 157 are the main story and rows 158 to 237 side quests (SPEC-0058).

## Layout

### Flag bitmap

| Field | Size | Meaning |
| --- | --- | --- |
| Flag n | 1 bit | Bit (n AND 7) of byte (n shifted right by 3). Least significant bit first. |
| Valid ids | 0 to 742 | 743 flags. |
| Padding | bit 743 (byte 92, bit 7) | Not a flag. Not used by any read or write found. |

Examples: flag 707 is byte 88, bit 3 (707 = 88 x 8 + 3). Flag 332 is byte 41, bit 4 (332 = 41 x 8 + 4).

### Stage table rows (table 11, resource 533)

| Field | Type | Meaning |
| --- | --- | --- |
| Stage id | u16 | Stage id, 0 to 7 in the rows. |
| Flag | s16 | Flag id to set. A value of -1 means no flag; the row is skipped. |

A row is the two fields in that order: two signed 16-bit values, 4 bytes per row (High: the table's own row-size field reads 4 and the routine that applies a stage steps two 16-bit values per row; the stage id is compared as a signed 16-bit value against the stage asked for). Rows are applied in table order. A row's flag is skipped when it is negative (any negative value, not only -1; the only negative value on the disc is -1, in 2 rows, both of stage 7), and no flag on the disc is above 742. Twelve (stage, flag) pairs occur twice in the table (stage 0 flags 139 and 150, stage 4 flag 139, stage 6 flag 20, and stage 7 flags 348, 349, 351, 352, 353, 355 and 356, each in two rows; the two -1 rows are the other repeated pair); a repeated plain set changes nothing, so they have no effect (High).

Row counts by stage id: the 674 rows cover stage ids 0 to 7. Stage 0 has the most rows (184), then stage 2 (147). Stage 6 has the fewest (35).

A second table (table 12) holds three fields per row: stage id, item id a and count b. It is the start-point inventory grant (SPEC-0024, Tables 11 and 12). It sets no flag. Rows are 6 bytes, three signed 16-bit values; 179 rows on the disc (High). A row is used only when its item id is 0 or more and its count is above 0. One row has item -1 (stage 7, count 1) and is skipped. Rows are not merged: stage 2 lists item 36 in two rows of count 1, so start indices that apply stage 2 (3 and 8) add 2 of that item in all; stage 6 (index 7) and stage 7 (index 8) list it once.

### Quest rows (table 1, resource 533)

Confidence: High for the field offsets that carry the flag ids and the stage, for the row kind and for the two text offsets (all 238 texts decode). High for the widths (D769): the table header's row-size field reads 36, the nine 4-byte fields tile the row exactly, the row count is the 16-bit count in the table header (238), and the journal walker reads the start and done ids as signed 32-bit words at +4 and +8 and compares them with -1.

The table holds 238 rows of 36 bytes, read in table order.

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| +0x00 | 4 | 32-bit integer | Row kind: 0 = main story (rows 0 to 157), 1 = side quest (rows 158 to 237) (SPEC-0058). |
| +0x04 | 4 | 32-bit integer | Start flag id. The value -1 means none. |
| +0x08 | 4 | 32-bit integer | Done flag id. The value -1 means none. |
| +0x0C | 4 | text offset | Title text, an offset from the start of the table block to a NUL-terminated string (SPEC-0024, SPEC-0058). |
| +0x10 | 4 | text offset | Objective text, same rule as +0x0C. |
| +0x14 | 4 | 32-bit integer | Stage: 0 = no map marker, otherwise 1 + row kind (1 on main-story rows, 2 on side-quest rows). Fixed disc data; nothing writes it at run time. On disc: 0 on 48 rows (43 main, 5 side), 1 on 115 main rows, 2 on 75 side rows. |
| +0x18 | 4 | float32 | Map x position of the step's marker. |
| +0x1C | 4 | float32 | Map y position of the step's marker. |
| +0x20 | 4 | 32-bit integer | Scene id: the area where the marker shows; a row index into table 5 (area names), or -1 (SPEC-0058). |

Ids in the start and done fields are flag ids in the bitmap (0 to 742). A row is ignored when either id is -1.

Titles and flag glosses (High). A quest row's title is the text that +0x0C points to. The 238 rows carry 117 distinct titles, because a multi-step quest repeats its title on each of its rows (for example rows 0 to 2 are all "Herding Whinnies"). A progress flag that is some row's start flag or done flag can be named by that row's title: "start T" when it is the start flag of a row titled T, "done T" when it is the done flag. 308 of the 743 flags are such flags. Because steps chain (Quest steps and the journal, rule 5), one flag is often the done flag of one row and the start flag of the next, so its gloss has two parts ("done T1, start T2"), or reads "done/start T" when both rows have the same title. Other flags have no name on disc. Read the titles at run time; do not copy them. The Meridell Arena rank flags 381 to 385 do not occur in any quest row start- or done-flag field; they are challenge progression markers, so they have no quest-title gloss. Their only setter that runs is pack 1023's activate-world routine: pack 1176 (the arena) only reports the result in a blackboard value, and on the return pack 1023 sets the next rank flag for a win, in ladder order 381 to 385, or flag 380 for a loss (SPEC-0045, pack 1023; SPEC-0059, section 8). A copy of the same rank routine inside pack 1176 is called by nothing. Pack 1176 itself sets flag 380 when the hero is defeated (High).

## Behavior

### Bitmap operations

1. Test(n): if n is outside 0 to 742, the answer is off. Otherwise it is the bit's value.
2. Set(n) with notification (the script call and the engine setters): if a current world exists, its script manager (when present) is told n, the bit's previous value and the new value "on" (SPEC-0022, Progress flags). Then, when the bit was off before, the flag's table-2 sound cue is played if it has one, and the journal icon is raised if the flag's table entry marks it. After all that, when n is 0 to 742 the bit is set to on; an n outside the range never writes a bit (no shipped call uses one). Without a current world only the bit is written. Confirmed 2026-11-09 (High): the notice is sent only when the world has a script manager, and the notice, the stinger and the journal icon use the bit's value before the set (stinger and icon only when it was off); the second argument some callers pass is ignored. The clearing setter has no null test of the world or manager (a missing world crashes), sends the notice with the old value and new value off, then clears the bit (ids below 743 only), and plays no stinger and raises no icon.
2a. Plain set (stage rows, act start, the 0x11 dialogue code): when n is 0 to 742 the bit is set; no notification, cue or icon.
3. Clear(n) with notification: the script manager of the current world is told n, the bit's previous value and the new value "off", then the bit is cleared when n is in range. It plays no cue and raises no icon. The 0x12 dialogue code and the debug range clear use a plain clear (no notification). The world reset clears all 93 bytes at once, quietly.
4. SetGameState(n, true) uses Set. SetGameState(n, false) uses Clear. QueryGameState(n) returns the bit's value (SPEC-0030 calls 147 and 148).
5. Watchers: the boot program can add a watcher, but no level script found adds one. A level script's set or clear therefore does not call back into level code.

Confidence: High.

### Who writes the flags

Confidence: High for the writer list (it is closed: no other routine writes the bitmap), for the per-flag setter sites and for the code of the final-fight route (item 5); the route was not played.

1. The complete list of writers of the progress-flag bitmap:
   - script SetGameState (on: set with notification; off: clear with notification);
   - the stage table (New game, and dialogue command kind 0x19);
   - the act-start setup (TriggerActStart);
   - the default-table routine (for all 743 flags: set with notification when the flag's table entry is 1, otherwise clear with notification; nothing in the program calls it or holds its address, so it never runs; High);
   - the dialogue commands of kinds 0x11 and 0x12 (plain set and plain clear; see below);
   - four fixed engine setter paths: flag 707 at New game, flag 273 by the Werelupe King's death state (SPEC-0019), flags 107 to 110 by the Whinny group routine (item 6 below), and a separate indirect method-table hook that sets the caller-supplied flag (it has no caller and never runs; question 29);
   - save load, which copies the whole bitmap;
   - the world reset, which clears all 93 bytes of the bitmap at once and quietly (no notification), including the unused bit 743.
   No item pickup, item use, NPC action record, switch-keyed entry, placed object or quest-table row writes a flag by itself (a level script's pickup or use callback can call SetGameState, for example pack 893 setting 525 and pack 1238 setting 579). The quest table is read-only: the journal and the map only read each row's start and done flags, and completing a journal step sets nothing by itself. A six-entry table of setter routines in the boot program's data (its first entry sets the flag given as its argument) is unused (High: no stored word, jump or address pair in the boot program names the table or its header, and none of its routines is called directly).
2. Dialogue command codes (SPEC-0022, the command kinds): a dialogue line can carry a control code of kind 0x11, which sets one flag or an inclusive range of flags, or of kind 0x12, which clears one flag or a range; both are the plain write with no watcher notification. A code with first id f and last id l writes the whole range f to l only when l is at least 1 and l is greater than f; otherwise (l below 1, or l not above f) it writes f alone. On the disc exactly one kind-0x11 code exists, in a line of pack 772, and it sets flag 416 alone (the start of a side quest). That line, line 51, is never shown by any routine of pack 772, so the code never runs and in play 416 is set only by Prince Tourin's talk in pack 991. No kind-0x12 code exists. No dialogue code sets or clears a main-story flag. High.
3. Main-story setters. Every main-story flag the story tests has an ordinary SetGameState call in a level script. Many of these calls run only after a module variable (a puzzle counter, a phase number, a "done" or "door open" word) changes at run time, or are reached through a jump-table branch; a reading that treats module data as constant misses them (SPEC-0030). The setters:
   - 337 (Awaken Jerdana done) and 98: pack 1382, once all six elemental pedestals are lit. A pedestal lights when the hero strikes it with a weapon while a Mote of its element (lesser or greater) is equipped; a wrong or missing Mote drops that pedestal's lesser Mote instead. Lit pedestals stay lit for the rest of the load, and the order is free. On the first update with six lit: fade out, hide the puzzle entities, set 98 and 337, play movie 70, then arm a trigger that returns the hero to Altador (pack 1411). A "done" word stops a second run.
   - 106 (the Petpet-Handler legend), 356 and 724: pack 1398, when all Whinnies are on their plates; movie 67 plays.
   - 342, 343 and 344 (Coliseum waves): the wave controller of pack 1371, when every enemy of the current wave group is dead: wave 6 sets 342, wave 7 sets 343, wave 8 sets 344. Flags 345 and 100 follow in the same pack when 342 to 344 are on. Pack 1407's Init also sets 100 on every visit; its only entry is a pack 1350 door that already needs flag 100, so this second write changes nothing in play. Pack 1371 is the Coliseum, a five-round arena entered from the Arena district, pack 1350 (SPEC-0041, SPEC-0042).
   - 127: pack 1023, when the Meerca chase starts: the package (item 32) is taken from the hero and flag 7 is also set. 128 to 135: one flag per chase waypoint reached, in order. 136: when the hero catches the Meerca at the last waypoint; the package is given back and movie 4 plays.
   - 158 and 23: pack 1163 Update, on the first tick with level state 5 on while its game word is set; level state 5 comes from the fifth Miamouse delivery (SPEC-0029 Behavior 28).
   - 197: pack 842, on entry (its init) while 197 is off.
   - 200 and 55: pack 800, when the Ixi Raider Chieftain is defeated (the boss-defeated cutscene).
   - 233: pack 1327, when the magic-training target is destroyed.
   - 366: pack 1300, when it is entered with entry message 80, the return from the final fight after movie 85 (Ending, item 1). This lets the epilogue movies 79 and 83 play.
   - 708 to 719: pack 1381, read only by 1381 itself. 708 + k (k = 0 to 5) is set when the target of outer station k is struck or shot; 714 + k is set when movable block k is pushed onto its own pad spot (SPEC-0042).
   - 305: pack 1129's activate-world step, when it reads entry message 10 for world 109 (the drop after movie 49).
   - 35: pack 1129's Init, on every load.
   - 13: pack 1023, when the hero, wearing the tattered cloak, pays 1,000 Neopoints to the cloak seller (entity 72, 75 or 94, one shared routine; at the story point where the sale is needed only entity 94 is loaded, SPEC-0058) while flag 304 is off; also pack 1139's Init when 304 is off.
   - 678: pack 1139, on the first talk with its entity 0 (the thief, Heermedjet). Only entity 0 sets it. Entity 1 (the second thief) reads it to pick its lines. Entities 2, 3 and 4 (Gil the Fence, Drool and Lump) neither set nor read 678; they are talkers that never fight and read only flags 305 and 319 to pick their lines (SPEC-0058, Open question 16).
   - 74, 57, 49, 93, 85, 31, 19, 11, 83 and 4: the Act 3 start in pack 1327, after the act-start call (SPEC-0058 step 27).
   - 326 to 331: pack 1428, in order, during the trap scene (SPEC-0058 step 44).
   - 692: pack 1363, when four Mortogs are on their targets. This also opens the door into the Petpet shrine (pack 1398) for the rest of the visit; on later visits the pack opens it at entry from 692.
   - 694: pack 1353, when all statues are aligned. This opens the load into pack 1392, the cell cluster that holds the Rogue shrine (pack 1394).
   - 340, 347, 351 and 354 (the start flags of the four legend rows): pack 1411, at four of its sign triggers. Twelve sign triggers (indices 4 to 15) share one routine, which shows the Square prompt and, on Square, one line per sign; reading the sign at trigger 7 also sets 340, at 15 347, at 11 351 and at 5 354. No door is used, and a repeated reading sets the same flag again.
   - 163 to 167: the clog counter of pack 1171 computes the flag as 162 + n, where n (1 to 5) is the number of drains cleared.
   - 263, 75, 50 and 70 (D791): pack 735, the Plague Serpent's victory sequence, in that order, once the serpent is dead (Boss gates). 75 is the main-story flag that lets the Bogshot apothecary take the berries; 261 and 262 of the same pack are one-shot cue flags.
   - 252 and 69: pack 777, trigger index 0, on a later entry while 252 is off: movie 35 plays, the hero moves to locator 3, and 252 and 69 are set (SPEC-0045, 777).
   - 252 to 256 (the library): pack 777's shared routine for script trigger indices 4 to 8 looks up a five-record table in the module's own data, keyed by the trigger index. Trigger index 4 + k (k = 0 to 4) sets flag 252 + k. The same record names the line shown: none for index 4, and lines 237, 238, 239 and 240 for indices 5, 6, 7 and 8. Read the table from the module at run time. Gates (High): nothing runs once 256 is set; index 4 fires on contact, once per load, while 253 is clear; indices 5 to 8 each need Square and their own flag clear, with no order among them. Index 4 can fire before movie 35, and then 252 silences trigger index 0, so movie 35 and flag 69 are skipped (SPEC-0045, 777; Open question 28).
   - 273: the Werelupe King's death state sets it, through the same set as SetGameState (SPEC-0019, the death event 0x111 = 273). Pack 1246 reads it: with 273 on, its trigger 0 plays movie 42 and gives item 14 (SPEC-0039). The same trigger 0 also sets 273 again once level state 8 is on; level state 8 comes only after that branch has already seen 273 on, so this repeat write changes nothing. High for the setters.
4. Flags with no script or engine setter in play from a clean new game (start index 0). The stage table does set each of them for some start indices 1 to 8 (stage 0 sets 182; stage 2 sets 268, 323 and 324; stage 3 sets 268; stage 5 sets 182; stage 7 sets 341 and 352), so a game begun from one of those start-point indices has them on from the first frame. Journal-only or cut content; none blocks the main path:
   - 341 (done flag of row 145, start flag of row 146): no script sets or reads it (only the journal rows read it); the only setter is stage 7 (start index 8). From a clean start, row 145 stays listed once started and row 146 is never listed; after start index 8 the done flag is already on and the start flag of row 146 is already on.
   - 352: the same for rows 152 and 153 (stage 7, start index 8, sets it).
   - 268: row 129 (start 268, done 269) is never listed from a clean start. Stages 2 and 3 set 268 and also set its done flag 269 (start indices 3, 6, 7 and 8), so the row stays unlisted from those starts too.
   - 323 and 324: rows 117 and 118 are never listed from a clean start; stage 2 sets both (start indices 3 and 8).
   - 9, 48, 52, 90, 146, 294, 458 and 459: the same class, with readers and no quest row. For play only the stage table sets them (9 by stage 0; 48 by stage 2; 52, 90, 458 and 459 by stages 2 and 3; 146 by stages 0, 4 and 5; 294 by stages 2 and 6; 90 also has a setter in a routine of pack 986 that nothing calls, and 146 one behind the debug test in pack 691). 90 is read by pack 986's Init and 146 by pack 691's Init; 458 is read only by the text choice of item 49 (Wild Wartroot), which therefore always shows its flag-off text. So from a clean start every reader sees them off. Their on-branches are never shown in play: the extra talk lines that follow flag 48 in Motara's interior and the 459 lines of the Werelupe Woods graveyard talks, the branches that read 294 in Addison's talk callbacks, and the character sets that the load threads of packs 880 and 886 (set 3), 1083 (set 2) and 1230 (set 1) would load when 52 is on. The survey's count of these flags as having an engine writer means the stage table only; the start-point chooser that applies it is never entered in the shipped game (SPEC-0035, High), so for play they have no writer.
   - 182 (the lunge lesson, row 48): its only script setter is in a routine that nothing calls; the stage table sets it in stages 0 and 5, so every start index except 0 and 4 begins with it on (index 4 applies stage 4 alone). From a clean start (index 0) the lesson phase in pack 1098 (flag 25) needs 182, so the lunge lesson and the chef step that needs 635 do not run; from start indices 1 to 3 and 5 to 8 they can. The squire chain goes on without it: the report of the crokabek nests in pack 1098 sets 180 and 185, and pack 1056's next load then sets courtyard phase 26 (High).
5. The final-fight chain: 1411 (cell exit) -> 1391 -> 1382 (trigger 1 of 1391 sets the next load to 1382; it needs only the hero's contact and tests no flag) -> the pedestals (set 337, play movie 70) -> 1411. The two puzzle groups of pack 1381 (flags 708 to 719), the other neighbour of 1391, are not tested by any code of the chain, but on foot they are needed: the south gate of the hub stays shut until they are solved (SPEC-0042, 1381). In 1411 the movie 71 call (337 on, 338 off) sets 338, and the movie 72 call (338 on) returns the hero to the final-fight pack 1432 (Movie gates). High for the calls and the neighbour lists; the walks and the lift ride were not played (default: the goals of SPEC-0058, 563 to 575).
6. Flags 107 to 110 (the Whinny round-up, quest rows 0 to 2): the Whinny group routine runs on each Whinny's update. On each world pass it counts the Whinnies of the group and how many of them are penned. When the group count is 3, it sets flag 107 + p, where p (0 to 3) is the number penned, through the same set as SetGameState (with watcher notification); a flag that is already on is not set again. Refined 2026-11-09 (High): the census (stamp, members visited, members penned) is reset whenever its stamp differs from the world pass counter; each call adds 1 to visited and, when this member's penned flag is set, 1 to penned; the group acts only when visited is exactly 3 (never at 4 or more). So 107 is set as soon as the three Whinnies are counted with none penned, and 110 when all three are penned. Pack 909 clears 107 to 110 on activation unless all four are on (SPEC-0058, Edge cases). High. The same routine runs for the four Whinnies of pack 1398 (region 1401) while flag 723 is on and 724 is off: 107 comes on when they load, and 108 to 110 as the first three in update order are penned, if these flags are still off. No script of 1398 reads them (High). The group counts the same per-member marker that selects the Penned mode (SPEC-0029, Behavior 5). Each Whinny updates its mode before it joins the count. The count is keyed to the frame number and is acted on only at the third Whinny's turn of that frame, so at most one flag is written per frame, for the number penned at that moment. If two Whinnies enter the pen in the same frame, the flag in between is not written then or later (High).

Test vectors (synthetic):

1. Pack 1382 with five pedestals lit (in any order; they stay lit for the load): nothing happens. Strike the sixth with a matching Mote equipped: 98 and 337 turn on and movie 70 plays once.
2. Pack 1300 entered with entry message 80: 366 turns on and the hero is placed at landing 2.
3. Pack 1371 at wave 7 with every enemy of the wave dead: 343 turns on.
4. Pack 1171 with the third drain cleared: flag 165 (162 + 3) turns on.
5. Dialogue kind 0x11 with first argument 100 and second argument 103 sets 100, 101, 102 and 103; with 103 and 100 only 103 is set (SPEC-0022). With first 5 and last 5, only 5 is set; with first 7 and last 0, only 7 is set; with first 0 and last 2, flags 0, 1 and 2 are set.
6. Pack 777 with trigger index 6 fired: flag 254 turns on and line 238 is shown. With trigger index 4: flag 252 turns on and no line is shown.
7. Pack 1300 with 367 on and 368 off, trigger 3 fired: movie 83 plays and 368 turns on; on the next play pass the credits screen opens from play.
8. Whinny roundup in pack 909: with three group members and none penned, the group writes 107. If two Whinnies become penned in the same frame (none before), the third member's turn counts two and writes 109; 108 stays clear. When the third becomes penned, that frame's count writes 110.
11. Thunderhammer, pack 855: with flags 59, 462 and item 22 held, speaking to Ingmar sets 463, consumes one item 22 and gives one item 122. With 59 on, 462 off and item 22 absent, the interaction sets 462 without completing row 189. The hammer (item 22) lies in Abandoned Mines pack 861 from the moment that pack loads (High). Pack 861 is walked through on the main route into the mines (between the Cogham pack 822 and pack 864; SPEC-0058, step 37), so it can be collected on any normal pass.
12. Growth Pod, pack 858: with 56 on, 512 off, the first talk sets 512. Flag 513 can be set earlier: pack 1184 (Shadowglen Woods) runs a thread while 512 is on and 513 is off that sets 513 as soon as the hero holds item 73 (SPEC-0042, pack 1184), so row 199 can complete on the pick-up (High: the thread is started unconditionally by the module's load routine, tests 512 before 513 on its first pass, and ends after it sets 513). On a later talk in 858, if item 73 is held and 514 is clear, it is consumed and 513 (if still clear) and 514 are set; rows 199 and 200 then both fail the journal's start-on/done-off listing rule.
13. Mayor's Broken Watch: flag 59 on and 516 off lets pack 842 set 516. In pack 816, breakable entry 12 drops item 76 (White Crystal) through embedded-region item placement 12; the Init disables entry 12 unless 516 is on and 517 is clear, and disables entry 11 in that active acquisition window. The pickup callback sets 517 when item 76 is collected. At the Farm, with 516 on, 518 off and item 76 held, pack 909 removes items 74 and 76 and sets 518. In pack 842, with 516 and 518 on, a talk sets 519 and removes all item 75; items 74 and 75 are not gates. Breakables 11 and 12 stand at the same spot, (-706.7, 149.3, 2429.3), and only one is live at a time, so the quest swaps what the same barrel drops (SPEC-0048).
14. Lodestone: with flag 58 on, a talk in pack 842 sets 524. Pack 893's region run includes resources 899 and 905, each with a direct item-77 placement with flag 0, but only 905 is ever loaded (High): no routine of pack 893 requests 899. The load of 905 needs 524 on, 525 off and no item 77 held. So one Lodestone exists in play, at (206.7, 57.7, 905.5). The registered item-pickup callback in pack 893 sets 525 when item 77 is picked up. A talk to entity 41 sets 526 when it is clear, without checking 524 or 525. In pack 842, with 524, 525 and 526 all on, the talk sets 527 and requests removal of one item 77.

### Story-flag reference (D676)

Confidence: High for every "set by" and "read by" entry (they cover all level modules, the boot program's fixed flag reads, the stage table, the quest rows, the flag-cue table and the item text table; computed-number sites name other flags); High for the roles that are quest-row titles; the other role names are this spec's own wording for what the flag gates. "Stage" means a stage-table row for that stage id (start indices of the table above), a way the flag is set at a game begun from a later start index. "Act start" is the TriggerActStart call. Packs are archive resources. Packs 1077 and 1129 are one module; it runs as 1129. "Cue v" means the flag's row in the flag-cue table (SPEC-0024, table 2) has stinger value v, so stinger v - 1 plays when the flag rises through a script set; the journal icon is also raised for every cue flag here except 284, 304, 338 and 366 (journal kind 0). Flags without a cue entry have no stinger and no icon.

| Flag | Role | Set by | Read by |
| --- | --- | --- | --- |
| 1 | Act 1 start has run (opening movies 88 and 1) | pack 909 (first update of a new game, with 707 on); stages 0, 4, 5 | packs 909 (farm stage), 947 (second thread) |
| 2 | Sponsor paper handed over (farm stage 2) | pack 1148 (item 38 held, 142 on, 143 off); stages 0, 4, 5 | packs 909, 934, 951, 1066 |
| 3 | Consent form given (with 150) | pack 1148 (item 0 held, 143 on); stage 0 | packs 909, 934 |
| 4 | Act 3 started (farm stage 4) | pack 1327 Act 3 start (240 on, 245 off); stages 2, 3 | packs 909, 934, 1066 |
| 5 and 6 | Farm freed; 6 is the done flag of "Free Tor's Farm" | pack 1217 (both together, with 83 on); stages 2, 6 | 5: packs 696, 714, 909, 934 and the dialogue test of switch key 1 (83 on and 5 off); 6: packs 909, 934, 1066 |
| 9 | Start-point leftover; no story role (SPEC-0042, 1150) | stage 0 only | pack 1150 only |
| 13 | The thieves' hideout door (door 9 of pack 1023, to pack 1139) is open | pack 1023 (the 1000-Neopoint cloak seller), pack 1139 Init when 304 is off; stage 2 | pack 1023 (door 9) |
| 35 | Meridell sewer way in unlocked | pack 1129 Init, every load; stage 2 | packs 1139, 1023 (SPEC-0042, 1077) |
| 36, 38, 306 | Levers 21, 22 and 2 of the sewer pulled | pack 1129 (each by its lever); stage 2 | pack 1129 Init and lever 2's guard |
| 305 | Dropped into the sewers; done "Into Meridell" (row 106) and "The Darkest Faerie", start "Fyora's Rod"; cue 11 | pack 1129 activate-world (message value 10); stage 2 | packs 1139, 777 |
| 307, 308 | Second marks of levers 21 and 22; cue 15 each | pack 1129 (with 36, with 38); stage 2 | 307: pack 1129 lever 21 guard; 308: none |
| 98 and 337 | Jerdana awakened; 337 is done "Awaken Jerdana" | pack 1382 (six pedestals lit) | 98: pack 1411; 337: packs 1381, 1411 |
| 100, 102, 104, 106 | The four legends awake (Gladiator, Treasurer, Rogue, Petpet-Handler) | packs 1371 (and 1407 for 100), 1397, 1394, 1398; stage 7 | the Altador district, shrine and interior packs (talk and scenes; SPEC-0041, 0044) |
| 124, 125, 126, 149 | Farm Road raider fight (SPEC-0042, 678): 124 intro scene done (one-shot guard); 125 raiders beaten and end scene finished; 126 end scene played (later loads use its setup); 149 copy of 148 made at Init | pack 678 (all four; 149 copies 148); stages 0, 4, 5 for all four | 124 and 149: pack 678; 125: none; 126: packs 678, 909 |
| 143 | Signed sponsorship paper handed in; done "Becoming A Squire", start "Need Parent's Permission"; cue 17 | pack 1148; stages 0, 4, 5 | packs 678, 909, 1066, 1148 |
| 148 | Consent form signed (movie 6); done "Need Parent's Permission"; cue 18 | pack 951; stages 0, 4, 5 | packs 678, 909, 951, 1066 |
| 220 | Act 2 started | Act 2 start (pack 1174); stage 0 | packs 696, 699, 714, 856, 859, 909, 934, 951, 1140, 1184 and the boot program's save-slot tier |
| 248 | Act 3 started | Act 3 start (pack 1327; no module sets it directly); stage 1 | packs 706, 886, 934, 956, 1023, 1217, 1230, 1299, 1300, 1429 and the boot program |
| 284 and 301 | 284: Gelert Assassin fight over (wall rings and clouds off); cue 12, no icon; done "Into Meridell" row 103 and "Illusen the Earth Faerie". 301: cloud-wall scenes played or skipped; cue 13; start "Into Meridell" row 102 and "Illusen the Earth Faerie" | 284: packs 956, 985; 301: packs 696, 714, 985; stages 2, 6 | 284: packs 696, 714, 777, 934, 956, 985; 301: packs 696, 714, 777, 1023, 1131, 1133, 1136, 1140, 1143, 1172 |
| 304 | Thieves' hideout (pack 1139) entered; ends the cloak seller's 1000-Neopoint offer; start "Into Meridell" row 106, done row 105; cue 5, no icon | pack 1139 Init; stage 2 | packs 777, 1023, 1139 |
| 319 | "Save King Skarl": done row 114, start row 115 (later line sets in the town talks); cue 11 | pack 1173 | packs 777, 1139 |
| 322 | Start of "Save Queen Fyora" (row 116); cue 11 | pack 1122 (Faerie Sisters fight end, with 321 and 93); stage 2 | packs 1344, 1428, 1429 and the dialogue test of switch key 2 |
| 326 | Boss-room scene done; done "Save Queen Fyora" (row 118), start "It's a Trap!"; cue 5 | pack 1428; stage 2 | pack 1428 |
| 327, 328, 329, 330 | Trap puzzle steps: trigger 2 entered, ten hits on the target, trigger 1 touched, three-switch puzzle solved; cue 15 each | pack 1428; stage 2 | pack 1428 |
| 331 | Done "It's a Trap!", start "Find Jerdana's Orb"; cue 5 | pack 1428 (last step before the Act 4 start); stage 2 | none |
| 332 | Act 4 started; done "Save Queen Fyora" (row 116) | Act 4 start (called by pack 1428); stage 2 | boot program only (save-slot tier 4, dialogue switch keys 9 to 12) |
| 333 | Start of "Where Are We?"; cue 13 | pack 1428 after movie 91, and pack 1411 when still clear; stage 7 | pack 1411 |
| 338 | Done "Find Jerdana's Orb"; cue 12, no icon | pack 1411 (movie 71 call) | pack 1411 |
| 366 | Final fight finished; the epilogue plays; cue 14, no icon | pack 1300 (entry message 80) | pack 1300 |
| 60 and 358 | Fight mode of the Ixi Chieftain: 358 on gives mode 2, else 60 on gives mode 1 (SPEC-0014). 358 also starts row 156 | 60: pack 864 Init, stages 2, 6. 358: pack 1432 Init | the Ixi Chieftain controller (358 first, then 60); 60 also pack 864 Init |
| 83 | Act 3 form of the Juppie encounter | packs 1217 (Init, with 248 on) and 1327 (Act 3 start); stages 0, 2, 3 | Juppie's controller; packs 1184, 1217, 1220, 1225; world key 1 |
| 216 | The Glade aftermath has played: from now on characters and music follow the world key check | pack 956 (with 10, 18, 30, 47, 64 and 217, once 214 is on); stage 0 | the variant lookup for characters and music; packs 909, 956, 1023, 1098, 1131, 1133, 1136, 1140, 1143, 1172 |
| 258 | Movie 37 at the event sphere of pack 753 has played | pack 753 (control thread, after the movie); stages 2, 3 | packs 699, 753, 777; the Gelert Assassin: at his creation 258 picks his rules. Off (the road meeting, 753): no wait pose, no slip by timer, hits are counted and his script event 0 ends the meeting. On (the glade, 985): held by the arena script (SPEC-0013, 4.3) |
| 273 | Werelupe King dead; done row 97; cue 2, no icon | the Werelupe King's death state; pack 1246 repeats it; stages 2, 3 | packs 1244, 1246, 1250, 1251, 1255 |
| 364 | Done row 156, start row 157; cue 5 | pack 1432 (its Init and its fight thread) | the Darkest Faerie controller (SPEC-0054) |
| 368 | Movie 83 has played: the credits open | pack 1300 (trigger 3, with 367 on) | the in-play state, every play pass; pack 1300 |

Flags 5 and 322 appear in the world key check (SPEC-0022, Flags used by the engine): key 1 passes when 83 is on and 5 is off; key 2 passes when flag 10 is on and 322 is off. The atmosphere zones and the world block draw pass use the check directly; the variant lookup for characters and music uses it only while flag 216 is on. It never picks a dialogue line. Its other flags are 64 and 283 (key 3), 57 and 58 (4), 74 and 263 (5), 85 and 298 (6), 92 and 94 (7), 248 (8) and 332 with 100, 102 and 104 (9 to 11). Key 12 (332 and 106) is in no pack's record, so 106 has no effect through the check (High). The other roles agree with the level specs' resolved lines (SPEC-0041 packs 951, 1148, 1428; SPEC-0042 packs 678, 696, 1077 and 1150; SPEC-0044 pack 1411; SPEC-0045 packs 909 and 1023).

### Every flag: which packs set it and which read it

Confidence: High. The list comes from every set, clear and test call in all 163 different level modules, taken from the instructions with the flag number worked out for each branch or table entry, plus the boot program's own reads and writes, the world key check, the item texts and the quest rows. It says where, not under what condition; the conditions are in the level specs.

How to read it. Numbers are packs. A module that serves several packs is named by the pack that runs it: 691 for 678, 686 and 691; 956 for 956 and 970; 1129 for 1077 and 1129; "1429 group" for 1429, 1430, 1431 and 1433. Pack 742, which no route enters, is left out. "Boot" is the boot program. "World key k" is the world key check for packs with that key. "Text of item n" is the choice between that item's two description texts. "Q" means that the flag is a quest row's start or done flag (read table 1 for which). "Uncalled in" names a pack whose only routine for it never runs in play, because nothing calls it or because it sits behind the debug test. "Never met" means that the set needs a flag that a game from start index 0 never has on. "Stage table only" flags are on only in a game begun at start index 1 to 8; stage rows of other flags are not repeated here. Flags that no row names have no setter and no reader at all.

| Flags | Set by | Read by |
| --- | --- | --- |
| 0 | nothing | 1394 |
| 1 | 909 | 909, 947 |
| 2 | 1148 | 909, 934, 951, 1066 |
| 3 | 1148 | 909, 934 |
| 4 | 1327 | 909, 934, 1066 |
| 5 | 1217 | 696, 714, 909, 934; world key 1 |
| 6 | 1217 | 909, 934, 1066; Q |
| 7 | 1023 | 1023, 1131, 1133, 1136, 1140, 1143, 1172 |
| 8 | 1148 | nothing |
| 9 | stage table only | 1150 |
| 10 | 956 | 1023, 1133, 1136, 1140, 1143, 1172; world key 2 |
| 11 | 1327 | 1023, 1163 |
| 12 | uncalled in 1023 | nothing |
| 13 | 1023, 1139 | 1023 |
| 14, 32, 34, 37, 43, 61, 71 to 73, 157, 159, 168, 184, 186, 192, 215, 244, 257, 280, 285, 295, 325, 401, 404, 461, 619, 624, 646 | stage table only | nothing |
| 15 | 1098 | 1023, 1098 |
| 16, 144 | 1066 | 1066 |
| 17 | 1148 | 1066, 1230 |
| 18 | 956 | 1066, 1230 |
| 19 | 1327 | 1066, 1083, 1230 |
| 20 | 956 | 1066, 1083, 1230 |
| 21 | 1098 | 1098, 1163 |
| 22 | 1098 | 1056, 1098, 1163 |
| 23 | 1056, 1163 | 1056, 1098, 1152, 1163 |
| 24 | 1056 | 1056, 1098, 1122, 1163 |
| 25 | 1098 (never met) | 1056, 1098, 1163 |
| 26 | 1056 | 1056, 1098, 1163 |
| 27, 28 | 1098 | 1098, 1122, 1152, 1163 |
| 29 | 1098 | 1056, 1098, 1122, 1152, 1163; Q |
| 30 | 956 | 1056, 1098, 1122, 1152, 1156, 1159, 1163, 1173 |
| 31 | 1327 | 1098, 1122, 1152, 1156, 1159, 1163 |
| 33, 637 to 641 | 1171 | 1171 |
| 35 | 1129 | 1023, 1139 |
| 36, 38, 306, 307 | 1129 | 1129 |
| 39 | 1080 | nothing |
| 40, 309, 310, 669 to 674 | 1078 | 1078 |
| 41 | 1081 | 1081 |
| 42 | 1090 | nothing |
| 44, 316 | 1096 | nothing |
| 45 | 1096 | 1096 |
| 46, 390, 391 | 893 | nothing |
| 47 | 956 | 859, 893 |
| 48 | stage table only | 859, 893 |
| 49 | 1327 | 880, 1238 |
| 50 | 735 | 880, 886, 1238 |
| 51 | 989 | 880, 886 |
| 52 | stage table only | 880, 886, 1083, 1230 |
| 53 | 842 | 842 |
| 54 | 842 | 809, 842 |
| 55 | 800 | 800, 809, 822, 842 |
| 56 | 842 | 800, 809, 822, 842, 855, 856, 857, 858 |
| 57 | 1327 | 800, 809, 822, 842; world key 4 |
| 58 | 864 | 800, 809, 822, 842, 864, 874; world key 4 |
| 59 | 842 | 842, 855, 856, 857, 858, 956; Q |
| 60 | 864 | 864; boot: Ixi Chieftain |
| 62 | 706 | 706, 956 |
| 63 | 1098 | 706, 956 |
| 64 | 956, 985 | 706, 893, 956, 1023, 1230; world key 3 |
| 65, 66 | 956 | 706, 956 |
| 67 | 956, 985 | 706, 880, 956, 984, 1230; Q |
| 68 | 758 | 753, 776 |
| 69 | 777 | nothing |
| 70 | 735 | nothing |
| 74 | 1327 | world key 5 |
| 75 | 735 | 722, 735, 745, 750 |
| 76 | 745 | 722, 735, 745, 748, 749, 750, 752, 753, 758, 777, 786; Q |
| 77 | 1250 | 1250, 1257 |
| 78 | 1247 | 1247 |
| 79 | 1248 | 1248 |
| 80 | 1249 | 1249 |
| 81 | 1217 | 1220, 1225 |
| 82 | 1217 | 1184, 1217, 1220, 1225 |
| 83 | 1217, 1327 | 1184, 1217, 1220, 1225; boot: Juppie; world key 1 |
| 84 | 1217 | 1184, 1220, 1225 |
| 85 | 991, 1017, 1327 | 986, 991, 1017; world key 6 |
| 86 | 989 | 753, 758, 777, 789, 956, 986, 991, 1005, 1008, 1011, 1014, 1017, 1020; Q |
| 87 to 89 | 986 | 986 |
| 90 | uncalled in 986 | 986 |
| 91 | 1300 | 1098, 1300 |
| 92 | 1335 | 1300, 1327, 1335, 1344, 1429 group; world key 7 |
| 93 | 1122, 1327 | 1300, 1327, 1335, 1344, 1429 group |
| 94 | 1432 | 1300, 1327, 1335, 1344; world key 7 |
| 95, 96, 689, 691, 703 | 1411 | 1411 |
| 97 | 1411 | nothing |
| 98 | 1382 | 1411 |
| 99 | 1411 | 1350, 1358 |
| 100 | 1371, 1407 | 1350, 1358, 1371, 1405, 1407, 1411, 1417, 1419, 1421; world key 9 |
| 101, 103 | 1411 | 1363 |
| 102 | 1397 | 1358, 1397, 1407, 1409, 1411, 1414, 1417, 1419, 1421, 1423, 1425; world key 10 |
| 104 | 1394 | 1353, 1358, 1405, 1407, 1409, 1411, 1419, 1423, 1425; world key 11 |
| 105 | 1411 | 1358 |
| 106 | 1398 | 1358, 1363, 1398, 1405, 1409, 1411, 1417, 1421, 1423, 1425; boot: world key 12 (haze of 1363 and 1398, display layer 12) |
| 107, 110 | boot: Whinny group (packs 909 and 1398); cleared by 909 | 909; boot: Whinny group; Q |
| 108, 109 | 909; boot: Whinny group; cleared by 909 | 909; boot: Whinny group; Q |
| 111 to 114, 117, 118 | 909 | 909; Q |
| 115, 618 | 909 | 909 |
| 116 | 909 | 909; text of item 34; Q |
| 119 | 909 | 909, 951; Q |
| 120 | 951 | 951; Q |
| 121, 122 | 951 | 909, 951; Q |
| 123 | 909 | 909, 951 |
| 124, 149 | 691 | 691 |
| 125 | 691 | nothing |
| 126 | 691 | 691, 909 |
| 127 | 1023 | 1023, 1066; Q |
| 128 to 135, 478, 479 | 1023 | 1023 |
| 136 | 1023 | 1023, 1172; Q |
| 137 | 1148 | 696, 934, 1023, 1148; Q |
| 138 | 1148 | 1023, 1133, 1148, 1150; Q |
| 139 | 1150 | 1133, 1148, 1150; text of item 40, text of item 41, text of item 43; Q |
| 140 | 1148 | 1148 |
| 141 | 1133 | 1023, 1133 |
| 142 | 1148, 1150 | 1148, 1150; Q |
| 143 | 1148 | 691, 909, 1066, 1148; Q |
| 145 | 909 | 909, 934, 1066, 1184, 1217; Q |
| 146 | uncalled in 691 | 691 |
| 147 | 1217 | 909, 934, 951; Q |
| 148 | 951 | 691, 909, 951, 1066; Q |
| 150 | 1148 | 893, 909, 984, 1023, 1131, 1133, 1136, 1140, 1143, 1148, 1150, 1172, 1176; Q |
| 151 | 1098 | 1098, 1148; Q |
| 152, 206, 642 | 1098 | 1098; Q |
| 153, 194 | 1098 | 1098, 1163; Q |
| 154, 161, 169, 173, 190, 625 to 629 | 1056 | 1056; Q |
| 155, 160 | 1056 | 1056, 1163; Q |
| 156 | 1163 | 1163; Q |
| 158 | 1163 | 1056, 1163; Q |
| 162 | 1152 | 1098, 1152, 1173; Q |
| 163 to 166 | 1171 | Q |
| 167 | 1171 | 1056, 1098, 1152, 1173; Q |
| 170, 172, 175 to 178, 188, 652, 653, 658 | 1056 | 1056 |
| 171, 189 | 1056; cleared by 1056 | 1056 |
| 174, 502 | 1098 | 1056, 1098; Q |
| 179, 191, 501 | 1056 | 1056, 1098; Q |
| 180 | 1098 | 1056; Q |
| 181 | 1056 | uncalled in 1056; Q |
| 182 | uncalled in 1056 | 1056, 1098; Q |
| 183 | 1098, 1163 (never met) | 1098, 1163; Q |
| 185 | 1098; cleared by 1163 | 1056, 1098, 1163; Q |
| 187, 505 | 1056 | Q |
| 193 | 1098 | 893, 909, 934, 1023, 1056, 1098, 1150, 1172; Q |
| 195 | 1098, 1163 | 1098, 1163; Q |
| 196, 622 | 1098 | 1098 |
| 197 to 199, 286, 519, 527 | 842 | 842; Q |
| 200 | 800 | 1098, 1163; Q |
| 201 | 842 | 1098; Q |
| 202 | 1098 | 909, 934, 984, 1023, 1098, 1131, 1133, 1136, 1140, 1143, 1148, 1150, 1172, 1176; Q |
| 203 | 1098 | 1098, 1131; Q |
| 204 | 1098 | 1056, 1098 |
| 205 | 1098 | 706, 1098; Q |
| 207 | 706 | 706 |
| 208 to 211, 282, 623 | 956 | 956; Q |
| 212 | 956, 985 | 956 |
| 213 | 985 | nothing |
| 214 | 985 | 956, 985; Q |
| 216 | 956 | 909, 956, 1023, 1098, 1131, 1133, 1136, 1140, 1143, 1172; boot: variant lookup |
| 217 | 956 | Q |
| 218 | 1098, 1174 | 1098; Q |
| 219 | 1174 | Q |
| 220 | 1174; boot: act start 2 | 696, 699, 714, 856, 859, 909, 934, 951, 1140, 1184; boot: Faerie Sisters, save-slot tier, start hero mode |
| 221 | 1174, 1300 | Q |
| 222 | 1300 | 1300, 1327; Q |
| 223, 245 | 1327 | 1327 |
| 224 | 1327 | 1327; text of item 10, text of item 11; Q |
| 225 to 227, 397, 400 | 1300, 1327 | 1300, 1327; Q |
| 228 to 233 | 1327 | 1327; Q |
| 234 | 1327 | 1300, 1327; Q |
| 235 | 1327, 1335 | 1300, 1327, 1335; Q |
| 236 | 1335 | 1335, 1344, 1429 group; Q |
| 237 | 1335 | 1335, 1344; Q |
| 238 | 1344 | 1335, 1344; Q |
| 239 | 1324 | 1324, 1335, 1344; Q |
| 240 | 1344 | 1327, 1335, 1344; Q |
| 241, 242 | 1335 | 1335; Q |
| 243 | 1299 | Q |
| 246 | 1327 | nothing |
| 247 | 1327 | Q |
| 248 | boot: act start 3 | 706, 886, 934, 956, 1023, 1217, 1230, 1299, 1300, 1429 group; boot: save-slot tier, start hero mode; world key 8 |
| 249 | 886 | 886 |
| 250 | 886 | 886; Q |
| 251 | 758 | 886; Q |
| 252 | 777 | 702, 753, 777, 880, 886; Q |
| 253 to 255 | 777 | 777; Q |
| 256 | 777 | 753, 777; Q |
| 258 | 753 | 699, 753, 777; boot: Gelert Assassin |
| 259 | 699 | 699; Q |
| 260 | 745 | 745; text of item 3, text of item 4, text of item 5; Q |
| 261, 262 | 735 | 735 |
| 263 | 735 | 735; world key 5 |
| 264 | 745 | 745; Q |
| 265 | 752 | 699, 752; Q |
| 266 | 699 | 752 |
| 267 | 1250 | 777 |
| 268, 323, 324, 341, 352 | stage table only | Q |
| 269 | 1247 | 1248, 1249; Q |
| 270 | 1247 | 1251; Q |
| 271 | 1244 | nothing |
| 272 | 1244 | 1244 |
| 273 | 1246; boot: Werelupe King death | 1244, 1246, 1250, 1251, 1255; Q |
| 274 | 1255 (at a start of 1255 with 273 on; in play directly after movie 42, because a movie played outdoors reads the joining piece again, SPEC-0026, and at that moment it is 1255; High) | 777, 1255 |
| 275, 468, 469 | 1250 | 1250 |
| 276, 371, 372, 374, 377, 378 | 934 | 934; Q |
| 277, 645 | 1184 | 1184 |
| 278 | 1217 | 909, 1217; Q |
| 279 | 909 | 777; Q |
| 281 | 956 | 956, 985; Q |
| 283 | 985 | 956; world key 3 |
| 284 | 956, 985 | 696, 714, 777, 934, 956, 985; Q |
| 287 | 864 | Q |
| 288, 289, 292, 293 | 864 | 864; Q |
| 290, 291 | 864, 874 | 864, 874; Q |
| 294 | stage table only | 934 |
| 296 | 880 | 880; Q |
| 297 | 1017 | 1017; Q |
| 298 | 989 | 986, 1005, 1008, 1011, 1014, 1017, 1020; world key 6; Q |
| 299 | 1017 | 934, 991, 1017; Q |
| 300 | 1017 | 1017 |
| 301 | 696, 714, 985 | 696, 714, 777, 1023, 1131, 1133, 1136, 1140, 1143, 1172; Q |
| 302 | 956, 985 | 777, 909; Q |
| 303 | 1023 | 777; Q |
| 304 | 1139 | 777, 1023, 1139; text of item 23; Q |
| 305 | 1129 | 777, 1139; Q |
| 308 | 1129 | nothing |
| 311 | 1078, 1079 | 1078; Q |
| 312 | 1078 | 1078; Q |
| 313 | 1081 | nothing |
| 314 | 1081, 1090 | Q |
| 315 | 1081, 1096 | Q |
| 317, 318 | 1096 | Q |
| 319 | 1173 | 777, 1139; Q |
| 320 | 1122 | 1122 |
| 321 | 1122 | Q |
| 322 | 1122 | 1344, 1428, 1429 group; world key 2; Q |
| 326 | 1428 | 1428; Q |
| 327 to 330 | 1428 | 1428 |
| 331 | 1428 | Q |
| 332 | boot: act start 4 | boot: save-slot tier; world key 9, key 10, key 11, key 12; Q |
| 333 | 1411, 1428 | 1411; Q |
| 334 to 336, 338 | 1411 | 1411; Q |
| 337 | 1382 | 1381, 1411; Q |
| 340, 347, 351, 354 | 1411 | Q |
| 342 to 345 | 1371 | 1371; Q |
| 348, 604 | 1358 | 1358; Q |
| 349 | 1397 | 1350; Q |
| 353 | 1394 | 1350, 1353; Q |
| 355 | 1398 | 1363; Q |
| 356 | 1398 | 1398; Q |
| 358 | 1432 | boot: Ixi Chieftain; Q |
| 364 | 1432 | boot: Darkest Faerie; Q |
| 365 | 1432 | Q |
| 366, 367, 594 | 1300 | 1300 |
| 368 | 1300 | 1300; boot: credits test |
| 373, 376, 379, 471 to 473, 475 to 477 | 934 | 934 |
| 375 | 947 | 934, 947; Q |
| 380 | 1023, 1176 | 1023, 1176 |
| 381 to 384 | 1023 | 1023, 1150, 1176 |
| 385, 480 | 1023 | 1023, 1150 |
| 386 | 1143 | 1143; text of item 2; Q |
| 387 | 1143 | 1143; Q |
| 389 | 893 | 893; text of item 8; Q |
| 392 | 893 | 893; Q |
| 394, 395 | 893 | 714, 893 |
| 396, 399 | 1300 | 1300; Q |
| 398 | 1300 | nothing |
| 402, 403 | 1335 | 1335 |
| 405 | 748 | 748, 893; Q |
| 406 | 906 | 748; Q |
| 407 | 748 | 748; Q |
| 409 | 1066 | 1066; text of item 13; Q |
| 410 | 1066 | 793, 1066; Q |
| 412 | 793 | 793; Q |
| 414 | 1066 | 758, 793, 991, 1066; Q |
| 416 | 991 | 793, 799, 991; Q |
| 417 | 991 | 758, 793, 991, 1300; Q |
| 419 | 783 | 750, 783; Q |
| 420 | 750 | 750, 783; Q |
| 421 | 783 | 750, 783, 1300; Q |
| 423 | 786 | 786, 859; Q |
| 424 | 859 | 786, 859; Q |
| 425 | 786 | 786; Q |
| 427, 428 | nothing | 753; Q |
| 429, 466, 509, 521, 522, 533, 547, 564, 565 | nothing | Q |
| 431, 433, 435, 536 to 538 | 758 | 758 |
| 437, 445 | uncalled in 758 | uncalled in 758; Q |
| 438 to 444 | uncalled in 758 | uncalled in 758 |
| 447 | uncalled in 777 | 787; Q |
| 448 | 787 (never met) | uncalled in 777; Q |
| 449, 451, 453 | uncalled in 777 | 758; Q |
| 450, 452, 454 | 758 (never met) | 758; Q |
| 455 | uncalled in 777 | uncalled in 777; Q |
| 457 | 1251 | 1251; Q |
| 458 | stage table only | text of item 49 |
| 459 | stage table only | 1250, 1257 |
| 460 | 1251 | 1251; text of item 29; Q |
| 462 | 842, 855 | 842, 855; text of item 22; Q |
| 463 | 842, 855 | 842, 855; Q |
| 465 | nothing | text of item 35; Q |
| 470, 474 | 934; cleared by 934 | 934 |
| 481 | 1140 | 1074, 1140; Q |
| 482 | 1074 | 1074; Q |
| 483 | 1140 | 1140; Q |
| 485 to 488 | nothing | 1023 |
| 490 | 1136 | 893, 1136; Q |
| 491 | 893 | 893, 1136; Q |
| 492 | 1136 | 1136; Q |
| 494 | nothing | 893; Q |
| 495 | 893 (never met) | 893; Q |
| 496 | nothing | 1148; Q |
| 499 | nothing | 1140 |
| 503, 504 | 1056 | 1056, 1098 |
| 506, 507 | 859 | 859; Q |
| 510 | nothing | 842; Q |
| 512 | 858 | 858, 1184; Q |
| 513 | 858, 1184 | 1184; Q |
| 514 | 858 | 858; Q |
| 516 | 842 | 816, 842, 909; Q |
| 517 | 816 | 816, 842; Q |
| 518 | 909 | 842, 909; Q |
| 524 | 842 | 842, 893; Q |
| 525, 526 | 893 | 842, 893; Q |
| 529 | nothing | 1230; Q |
| 530 | uncalled in 1230 | 735, 1230, 1250; Q |
| 531 | 1250 (never met) | 735, 822, 1250; Q |
| 532 | uncalled in 822 | 822; Q |
| 539, 540 | 758 | 758; Q |
| 542 | 772 | 772, 784; Q |
| 543 | 784 | 772, 784; Q |
| 544 | 772 | 772; Q |
| 546 | nothing | text of item 81; Q |
| 548 | nothing | uncalled in 722; Q |
| 549 | uncalled in 722 | 722; Q |
| 561 | 722 | 722, 732; Q |
| 562 | 732 | 722, 732; Q |
| 567 | 745 | 745, 1238; Q |
| 568 | 745, 1238 | 745, 1238; Q |
| 569 | 745 | 722, 745; Q |
| 575 | uncalled in 991 | nothing |
| 578 | 1014 | 1014, 1238; Q |
| 579 | 1238 | 1014, 1238; Q |
| 580 | 1014 | 1014; Q |
| 585 | 1017 | 1017, 1251; Q |
| 586 | 1251 | 1017, 1251; Q |
| 587 | 1017 | 909, 1017; Q |
| 588 | 909 | 893, 909; Q |
| 589 | 893 | 893, 1017; Q |
| 590 | 1017 | 772, 777, 784, 1017; Q |
| 591 | 784 | 772, 777, 784; Q |
| 592 | 772 | 772, 777; Q |
| 593 | 777 | 777, 1017, 1300; Q |
| 595 | 1350, 1371 | 1350, 1371 |
| 596 to 599 | 1350 | 1350, 1371 |
| 600 | 1350 | 1350 |
| 603 | nothing | 1358 |
| 605 | 1358 | 1358, 1421; Q |
| 606 | 1358 | 1358, 1417; Q |
| 607 | 1358 | 1358, 1407; Q |
| 608 | 1358 | 1358, 1419; Q |
| 609 | 1358 | 1358, 1423; Q |
| 610 | 1358 | 1358, 1425; Q |
| 611 | 1358 | 1358, 1405; Q |
| 612 | 1358 | 1353, 1358; Q |
| 620 | 1083 | 1083 |
| 621 | 822 | 822 |
| 630 | 1173 | 1173 |
| 631 | uncalled in 1122 | uncalled in 1122 |
| 632, 635 | 1056 | 1098, 1163 |
| 633 | 1056 | 1152 |
| 634 | 1056 | 1098 |
| 636 | 837 | 837 |
| 644 | 1023, 1148 | 1023; Q |
| 647, 648 | nothing | 1056 |
| 659 | 699 | 699 |
| 660 | 753 | 753 |
| 661 | 1184 | 1184; Q |
| 663 | 799 | nothing |
| 664, 665 | 757 | 757 |
| 667 | uncalled in 991 | 991 |
| 668 | 864 | nothing |
| 675 | 1130 | 1130; Q |
| 676 | 1257 | 1257 |
| 678 | 1139 | 1139 |
| 679 | 1421 | 1358, 1421 |
| 680 | 1417 | 1358, 1417 |
| 681 | 1407 | 1358, 1407 |
| 682 | 1419 | 1358, 1419 |
| 683 | 1423 | 1358, 1423 |
| 684 | 1425 | 1358, 1425 |
| 685 | 1405 | 1358, 1405 |
| 686 | 1353 | 1353, 1358 |
| 687, 698 to 700 | 1397 | 1397 |
| 688, 690 | 1411 | 1353, 1411 |
| 692, 693 | 1363 | 1363 |
| 694 | 1353 | 1353 |
| 695 | 1397 | 1358 |
| 696 | 1392 | 1392 |
| 697 | 1393 | nothing |
| 706 | 909; cleared by 909 | 909 |
| 707 | boot: new game | 909 |
| 708 to 719 | 1381 | 1381 |
| 720 to 724 | 1398 | 1398 |
| 726 to 731 | 893; cleared by 893 | 893 |

What follows from the list (High; a game begun at start index 0):

- Set in play, read by nothing: 21 flags, 8, 39, 42, 44, 46, 69, 70, 97, 125, 213, 246, 271, 308, 313, 316, 390, 391, 398, 663, 668 and 697. A rewrite must still store them (they are in the save), but nothing depends on them. Four of them, 246, 308, 313 and 316, are still noticed by the player, because their rise plays a stinger and lights the journal icon (SPEC-0024, table 2).
- Read, but never on: 60 flags. 52 have no setter that runs: 27 have no writer anywhere (Never-true flags); 14 have only stage rows (9, 48, 52, 90, 146, 182, 268, 294, 323, 324, 341, 352, 458 and 459); 11 have only a setter that nothing calls (437, 445, 447, 449, 451, 453, 455, 530, 532, 549 and 667). The other 8 have a setter in code that runs, but it needs one of those flags: 25 and 183 (need 182), 448, 450, 452 and 454 (need 447, 449, 451 and 453), 495 (needs 494) and 531 (needs 530).
- Quest rows: 207 of the 238 rows have a start flag that can come on, and 204 of these also have a done flag that can. The three that can start and never finish are 48 (the lunge lesson, done flag 182), 145 and 152. The 31 rows that never start are 49, 50, 117, 118, 129, 146, 153, 178 to 188, 190, 195, 196, 198, 204, 208 to 211, 215 to 217 and 219.

### Flags that scripts clear

Confidence: High for the list and the moments (the level modules contain 55 calls that clear a flag; every other module write is a set).

- Which clears run. 28 of the 55 sit behind the debug-mode test: 27 modules carry a debug helper that clears the flag named by an entity record on a button combination, and pack 1096 clears flag 45 on a debug button press. Debug mode is off in play, so none of them runs. Four sit in routines that nothing calls (flag 374 in pack 934, flag 667 three times in pack 991), and two in a scene that no play reaches (183 and 185 in pack 1163). The other 21 run in play and are the entries below. No other flag is ever cleared by a script; the stage table, the act start, the dialogue codes and the save load do not clear single flags.
- Flags 107, 108, 109 and 110 (pack 909). The activate-world routine clears all four on every arrival at the farm unless all four are on. A finished round-up therefore stays; a partial one (for example 107 and 108 on) is reset to nothing at the next arrival, and the Whinny group routine rebuilds the flags as the Whinnies are penned again (Who writes the flags, item 6). Quest rows 0 to 3 are hidden after such a reset because their start flags are clear.
- Flag 706 (pack 909). Set by the arrival step of the activation thread, cleared once by the Act 1 start in the first update of a new game (the same block that sets flag 1). It is the only flag that an arrival step sets and a scene start clears. The arrival step sets it again later in that first visit, so it is on for the rest of the game; a port that sets it when the world becomes current loses it to the clear (SPEC-0045, 909). It is read only by pack 909.
- Flags 726 to 731 (pack 893). The Drackonack hunter's score routine clears all six bit flags and then sets the bits of the new score in the same call, so no other code sees the cleared state (SPEC-0044).
- Flags 470 and 474 (pack 934). These mark the one-target and the three-target find game as running. Whichever is set is cleared when the catch step ends the game, when the clock runs out, when the player answers yes to the quit prompt at the exit door, and when the player answers yes to the quit prompt on leaving by trigger 3, 4 or 5. They are read only by pack 934 (SPEC-0059 section 6, SPEC-0045).
- Flags 189 and 171 (pack 1056). Pack 1056's update clears 189 (the shield lesson's step "a fire Mote is equipped on the shield"; raising the shield is not needed) when flag 190 is clear, the shield's element is not fire, and either no deflected missile exists or the hero is not occupied. It clears 171 (the Mote lesson's "fire attack made" step) when flag 173 is clear, no melee attack is running, the attack element is not fire, and the lesson is between its steps 170 and 172. Both are read only inside pack 1056 (SPEC-0044).
- Flags 183 and 185 (pack 1163). The two clears belong to the guest-serving scene of entity 7, which no play reaches, so in play neither flag is ever cleared (High). The scene needs 25 and 635 on with 183 and 185 clear. Flag 25 is set in play only by pack 1098 while 182 is on, and 182 has no setter that runs; 635 comes only from stage row 0, which also sets 183 and 185, or from pack 1056's flag-25 branch. In the code the talk sets 183 and starts the scene, and the scene's one end that can run, after a 20 s window, clears 185, which is clear already. The other end would clear 183 when one of five counters reaches zero, but nothing starts the thread that watches the counters and nothing lowers them. Flags 183 and 185 are read by packs 1098, 1163 and 1056 for line choices (SPEC-0045, section 1163).
- Rules. A flag that an Init sets (for example 35 by pack 1129 on every load, 13 and 304 by pack 1139, 60 and 287 by pack 864, 358 by pack 1432, 26 by pack 1056, 81 by pack 1217 on every load, and 83 by pack 1217 only when 248 is on) is never cleared by any script, so a later scene cannot undo it and a rewrite must not clear it at a scene start. Flags that are cleared in play and read later are exactly these: 107 to 110 (journal rows 0 to 3 and the farm talk thread), 706 (pack 909 only), and the minigame, score and lesson flags, which are read only in their own pack.

### New game and start indices

Confidence: High for the rules and for the content of the stage tables (rows, widths and counts read again from the disc table and the routine that applies it).

When the player confirms a start index k from 0 to 8 on the start-point chooser (SPEC-0035, section 5):

0. Confirm tick (High). The chooser's confirm step acts only on a tick on which Cross is newly pressed: bit 0x40 of the menu rising-edge word, which is the OR of the newly-pressed words of the controlling pads (SPEC-0033, Controller map). On any other tick it runs only the controller check (which shows the controller message when pad slot 0 is not usable) and returns 0, so the chooser stays open and no flag, item or area load happens. On the Cross tick it plays cue 0x9A (154) and then runs steps 1 to 5. There is no path that starts a game and skips flag 707.
1. Indices 1 to 8 apply the stage ids in the table below, in list order. For each stage id, every stage-table row with that id is applied in table order: set the row's flag with the plain set (no table 2 cue, no notification), unless the flag is -1. Then, only when the caller's award argument is nonzero (added 2026-11-09, High), every table 12 row with that stage id, an item id of 0 or more and a count above 0 adds that many of the item through the normal add-item action (the item manager's add method with item and count; both tables are walked in full, with no early exit) (item 135 adds Neopoints; SPEC-0021, SPEC-0024). Index 0 applies no stage ids, so it sets no stage flag and grants no item. Indices 0, 1, 4 and 5 also select a hero (0, 1, 0, 0) and index 0 resets both chosen-slot values to -1; the number the chooser passes per index to an empty routine (SPEC-0035, section 5) gives no item and plays no cue, so table 12 is the only source of items here.
2. After the stage rows, flag 707 is set. It is the last flag written by a new game. It is set on every confirmed start index, 0 to 8 (step 0).
3. Flag 707 is also a row of stage 0. So indices 1 to 3 and 6 to 8 set 707 twice. Setting a flag that is already on changes nothing.
4. Because every step here only sets bits, the final bitmap is the same whichever order the 707 set and the stage rows are applied in.
5. The area load and the cue that follow are not part of this spec (SPEC-0026 and SPEC-0035).

Start index to stage ids (stage ids only; these are not flag ids):

| Start index | Stage ids applied |
| --- | --- |
| 0 | none |
| 1 | 0 |
| 2 | 0, 1 |
| 3 | 0, 1, 2 |
| 4 | 4 |
| 5 | 4, 5 |
| 6 | 0, 1, 3 |
| 7 | 0, 1, 3, 6 |
| 8 | 0, 1, 2, 7 |

Stage ids in the table, with the number of rows for each: stage 0 (184 rows), stage 1 (39), stage 2 (147), stage 3 (70), stage 4 (56), stage 5 (105), stage 6 (35), stage 7 (38). These counts include the rows with flag -1.

Examples of flags set by each stage (not the whole table): stage 0 sets 1, 2, 3, 220 and 707. Stage 1 sets 248. Stage 2 sets 332 and the flags 330 and 331. Stage 4 sets 1, 2 and 706. Stage 5 sets 1, 2, 21 to 26. Stage 7 sets 333 to 336, 95 to 97, 99 to 106, and 340 to 356 except 346, 350 and 354.

### Act-start setup (TriggerActStart)

Confidence: High for the three flag writes and for the callers.

The act-start setup is the routine behind the script call TriggerActStart (SPEC-0053 3.7). Its number is the act: level scripts call it with 1 in pack 909 (Act 1), 2 in pack 1174 (Act 2), 3 in pack 1327 (Act 3) and 4 in pack 1428 (Act 4) (SPEC-0058, Acts and heroes). This number is a separate namespace from the stage ids of the table above. It shares no meaning with them, even though the numbers overlap.

| Act-start number | Flag set | Note |
| --- | --- | --- |
| 1 | none | Swap mode 0 and a normal switch request to Tor, then the common tail below; no heal (SPEC-0053 3.7). |
| 2 | 220 (0xDC) | Swap mode 1; Roberta is made the selected hero directly and receives the act 2 kit (SPEC-0021, SPEC-0053 3.7). The pack 1174 end trigger has already set 219 and 220 before the call, so the write inside the call changes nothing; flag 221 is set by the same trigger after the call, and flag 220 stays set for the rest of the game. |
| 3 | 248 (0xF8) | Swap mode 2; the stash is merged back into the party inventory, then Tor is made the selected hero directly. The pack 1327 door routine that makes the call (it runs only with flag 240 on and 245 off) first sets 245, 246 and 247, then sets 400, 223 and 397 each if it is still clear, so the Faerie Dust Paint and Harris Rescue journal rows end at this point without a reward whatever the player did in the gardens (High; SPEC-0044, SPEC-0045). It queues movies 27 and 29 before the call and 90 and 30 after it. |
| 4 | 332 (0x14C) | Swap mode 2; selected hero unchanged. |
| other | none | Swap mode 2 and a heal of both heroes (SPEC-0053 3.7); no script passes another number. |

Acts 3, 4 and the other numbers heal both heroes; act 2 heals Roberta only; the heal restores hit points and magic and clears the status timers (SPEC-0053 3.7). The Act 3 call runs in the door routine of world 1327, in the same tick that queues the four movies: movies 27 and 29 are queued first (not yet shown), the act start is then applied, and movies 90 and 30 are queued after it, so the act start is already complete while movie 27 is on screen (the movies then play 27, 29, 90, 30 and pack 886 loads, SPEC-0058 goal 155). The Act 4 call runs in world 1428. The Act 2 call runs after movie 16 is queued and before it is shown (all three movies play afterwards), and has finished all its work when it returns (the done query always reports done). Numbers 1 to 4 run a common tail: the combat subsystems are shut down, the effect lists are released and freed, and the petpet is deactivated. Numbers 3 and 4 run it before their heal, number 2 after its heal. Any other number runs no tail: it only sets swap mode 2 and heals. The three flag writes are plain sets: they do not notify a watcher and play no cue (High).

### Movie gates

Confidence: High for the combining rule, the polarities in the table and the movie table positions.

Rules:

1. A story movie is played by a call in a level script. Each call has a condition over flags. Flags are read as on or off.
2. Combining rule (High). Along one route from the script entry to the play call, every test must pass: the condition is the AND of the tests on that route, each with its own polarity. When the script has several routes to the same call, any one route is enough (an OR of ANDs). In the 76 live play calls of the distinct modules the routes almost always reduce to one AND. For example, movie 6's condition reduces to 147 on, 148 off and 220 off: the flag 2 test on one branch does not change the result.
2a. Usual shape (High for the calls listed): a start flag must be on and a done flag must be off, and the call sets the done flag, so the movie plays once. Some calls test the played mark instead (movies 13, 14, 36, 41, 42 and 50 test that the movie has not played yet).
2b. Queueing (High). The play call adds the movie to the movie queue even when its played mark is already set; the played mark matters only through the has-played test. An index of 92 or more is ignored. The index is the position in the boot program's 92-entry movie name table (data address 0x2EB458; each name is prefixed by the disc folder of the movies).
3. Most gates name flags that a stage row or an earlier level script sets. A movie can therefore be unreachable when none of its gate flags can be set in play.
4. An act intro movie uses the same gate flags as the first scene of its act.
5. Movies 4, 67 and 70 are played by the chase catch in pack 1023, the Whinny plates in pack 1398 and the pedestal puzzle in pack 1382 (Who writes the flags). Movie 35 is played by pack 777's trigger index 0 on a later entry while flag 252 is off; the call also sets 252 and 69 (Who writes the flags). Movies 68 and 87 have no play call in the scripts. Movie 86 is the title sequence.
6. Movie 72's extra test is the trigger's first-fire state: the callback record's state word (SPEC-0030, Layout section 3) must be 1 (High). The whole 92-entry table is confirmed against the boot program, including indices 72 to 91 (High).

Examples (movie table index, name in the movie table, and gate flags as listed in the call):

| Index | Movie | Gate flags |
| --- | --- | --- |
| 1 | 101A | 707 must be on and 1 off; the call sets 1 and clears 706 (with movie 88, in pack 909) |
| 2 | 101F | 119 on and 120 off |
| 3 | 102A | 124 on, then the combined hit points of entities 0, 1 and 2 have fallen by 31 or more since the pack's fight thread started (High; pack 678) |
| 6 | 104E | 147 on, 148 off and 220 off |
| 19 | 203A | 228 on, 233 on, 234 off, entity 0 dead, and no world or character load active |
| 32 | 302A | 250 off, and entities 16, 17 and 18 dead |
| 33 | 303A | 68 off, on the module's teleport callback 0 with trigger index 0 |
| 49 | 312A | item 23 held, 678 on, 305 off and 319 off (pack 1139); the call removes item 23 and returns to world 109 (pack 1129), where 305 is set. Item 23 is the Golden Trove of Riches, granted by Guildmaster Marl in pack 1017 during the preceding main-story step (SPEC-0021 Dialogue grants; SPEC-0058 step 35) |
| 52, 53, 54 | 320A1 and the next two | Pack 1122's arena thread, which is started at load only with 31 on and acts only while 320 is on. Each movie waits for a stage bit of the module and marks the next one, so it plays once per load: 52 when the hero has crossed the arena's entry sheet, 53 and 54 at the fight's own stages; the 54 step also sets 321, 93 and 322 (High; SPEC-0011, Arena flow; SPEC-0043, 1122) |
| 59, 60 | 401A1, 401A2 | 59: 333 must be off (the call sets 333). 60: 334 must be off and the three mosaic pieces placed (the call sets 334). Pack 1428 sets 333 in its act-start sequence before the hero first reaches pack 1411, start index 8 sets it too, and nothing clears it, so movie 59 never plays in play (High; SPEC-0058, Open question 13) |
| 61 | 403A1 | 100 off, 342, 343 and 344 on, 345 off, on a first fire with a non-null object |
| 69 | 407A | 335 must be on and 336 must be off (336 is set when the movie plays) |
| 71 | 410A1 | 337 must be on and 338 must be off |
| 72 | 410A2 | 338 must be on, on a first fire of trigger index 1 (callback state word 1); the routine then waits 10 ticks and plays only if the contact still holds (state word not 0) |
| 78, 80, 85 | 416A2, 417A2, 418A | Final-fight entry, timeout ending and finale, gated by the fight's own script flags, not by game states (SPEC-0054) |
| 16, 89, 18 | 115A1, ACTINTRO ACT2, 200A | Pack 1174 trigger 1: all three queued in one tick (after the 0.3 s fade-out), the act start already applied while 16 plays; they play 16, 89, 18 back to back (SPEC-0054) |
| 88 | ACTINTRO ACT1 | 707 must be on and 1 off; the call sets 1 and clears 706 (queued before movie 1, in pack 909) |

Worked rule for movies 71 and 72: the play call for movie 71 runs only while flag 337 is on and flag 338 is off. When it runs, it sets flag 338 and plays movie 71. The play call for movie 72 needs flag 338 on and the trigger in its first-fire state (callback state word 1). Flag 338 is set only by the movie 71 call, so the chain starts at 337. Movie 72's call (pack 1411) also sets the return world to world 191, the final-fight pack 1432, and that return is the only first route into the final fight: apart from the fight's own stairwell (pack 1427, reached on foot only from 1432, whose top trigger streams 1432 back; SPEC-0006), no cell exit and no other script call leads there (High). Flag 337 therefore gates the final fight itself, not only the two movies. Flag 337 is set by the pedestal puzzle in pack 1382, which also plays movie 70 and returns the hero to pack 1411; there movie 71 sets 338, movie 72 follows and the final fight is entered (Who writes the flags, item 5; SPEC-0058).

Worked rule for movie 69: the trigger callback runs only while flag 335 is on and flag 336 is off. When it runs, it sets flag 336 and flag 97, then plays movie 69. Pack 1411's setup sets flag 335 only after flags 100, 102, 104 and 106 are all on; these are four required tests. Flag 95 does not gate this setter, because both values of flag 95 reach it when those four flags are on. The pack registers this trigger (index 17) on every load, with no flag test (High). Stage id 7 sets flag 336, and start index 8 applies stage id 7. So a game started from index 8 cannot play movie 69 through this call (see Edge cases).

### Act structure

Confidence: Medium-High for the quest-row ranges; High for the movie table ranges.

The acts are given by the main-story quest rows (row kind 0), whose start and done flags form the story chain (SPEC-0058):

| Act | Main quest rows | Act start |
| --- | --- | --- |
| 1 | 0 to 69 | pack 909, no flag |
| 2 | 70 to 89 | pack 1174, flag 220 |
| 3 | 90 to 119 and 121 to 141 (rows 116 to 119 run between flags 322 and 331, before the Act 4 start) | pack 1327, flag 248 |
| 4 | 120 (opens at flag 331, finished in Act 4) and 142 to 157 | pack 1428, flag 332 |

The flags of an act are the start and done flags of its rows, plus the flags its level scripts set along the way (SPEC-0058, Walkthrough). Rows 116 to 119 (the rescue of Queen Fyora) open and close before the Act 4 start sets flag 332, so they are grouped with Act 3; row 120 (flags 331 to 338) opens in Act 3 and is finished in Act 4. The quest row holds no act field; the grouping follows the act flags. Quest row 119 ("It's a Trap!", flags 326 to 331) is the pack 1428 trap sequence. Row 116 (start flag 322, done flag 332; its marker has stage 1 at map position (0, -224) in scene 60) is listed from the end of the Faerie Sisters fight in pack 1122, which sets 322, until the Act 4 start inside pack 1428's trap sequence sets 332 (High, D791: row data and the setter sites; the King Skarl rescue sets 319, the start flag of row 115, not 322).

Movie table index ranges (SPEC-0026): act 1 is 0 to 17, act 2 is 18 to 29, act 3 is 30 to 56, act 4 is 57 to 85, and the four act intros are 88 to 91.

Flag 248 is also an act-start flag (act 3) and a stage-1 row. Flag 220 ("Act 2 has started") is also an act-start flag (act 2) and a stage-0 row; it stays set for the rest of the game, so it is on in Acts 3 and 4 as well. Flags 332 and 333 to 336 are stage rows.

### Act 3 bosses (main story path)

Act 3 frees five areas from the Darkest Faerie's clouds, each through a boss fight. Each line gives the area, the boss, the archive resource of the level module that runs the fight, and the boss-fight instance number(s) that module passes to the level script API (SPEC-0030):

- Market Town (the Knight's Keep): Black Knight; resource 989; instance 7.
- Tor's Farm: Juppie Monster; resource 1217; instances 0 and 9.
- Cogham Village (the Cogham mines): Ixi Chieftain; resource 864; instance 8.
- Illusen's village (to win back Illusen's Charm): Werelupe King; resource 1246; instance 14.
- Bogshot swamp: Plague Serpent; resource 735; instance 10 (stage 0 at the start of the fight, stage 1 at its end).

The cloud wall around Meridell is passed with Illusen's magic, not by a fight. There is no Cloud Beast fight on the story path and no story slot for it: the boss is not placed on the disc (SPEC-0010, Placement and reachability). Confidence: High for Market Town, Tor's Farm, Cogham Village and Illusen's village (each has its fight, a boss-defeated state name and level dialogue); High for Bogshot swamp to the Plague Serpent (D791): the swamp's own module, resource 735, runs the fight and sets the victory flags (Boss gates, below). Resource 722 is the Bogshot village next door (world 20), not the fight: it only reads flags 75 and 76 (and 562, 569) to pick music and lines and sets flag 561; it sets neither 75 nor 263. Order: after flag 252 the Bogshot swamp, Market Town and the Werelupe woods can be done in any order. Tor's Farm and Cogham Village lie beyond the bridge of pack 699, so they need the Plague Serpent first: its flag 75 lets the Bogshot apothecary set flag 76, and the bridge builder's talk, which mends the deck, needs 76 (Flags that choose a world layout). Those two have no fixed order between them. Flag 76 is also the start flag of the quest rows of the other four areas, but that only decides when the journal lists them: no module of those areas tests 76 itself (High for the tests; the walks are in SPEC-0058, Walkthrough, and the order in SPEC-0068, Act 3, part 2).

### Ending

Confidence: High for each numbered item from the code; the ending was not played. The finale and the earlier encounter are specified in SPEC-0054 (the fight). This section gives only the flags, movies and world returns they touch.

1. The finale sequence in the Darkest Faerie level module (archive resource 1432) runs when level flag 4 is set, flag 5 is clear and flag 6 is clear. Flag 5 is never set by the module, so in practice flag 4 alone starts it. The sequence sets game-state flags 94 and 365, sets the hero swap mode to 2, deactivates object 1 and entities 0, 5, 6 and 7, sets boss instance 13 to stage 1, sets the return world to 151, adds blackboard message 2 with value 80 for world 151, and plays movie 85 (ACT4 418A). At its end it sets level flag 6, which stops the sequence from running again. Flag 4 is set only by trigger index 1 (the module's second script trigger), and only while countdown flag 8 is set (the landed window is open) and the trigger's object is non-null. The object is non-null only when the hero's own trigger-hit method fires the trigger (SPEC-0054). The final-fight world has one volume for trigger index 1, a cylinder of radius 6.0 and height 3.0 whose base is at (28.70, 270.61, -326.01) on the arena floor. The hero's own trigger-hit method fires it with a non-null object, so the finale runs when the hero reaches the cylinder during the landed window. The boss director holds flag 8 during a landed-window countdown of 15 seconds: the counter is set to trunc(frame-rate word x 15.0) when the window opens, the frame-rate word is the float 60.0 (SPEC-0007), so the counter starts at exactly 900, loses 1 on each director update, and the window closes on the update that leaves it at 0 or below, which is the 900th update after the opening one (the opening update itself does not count down). Both endings are reachable in play: the finale (movie 85) and the timeout ending (movie 80). Confidence: High for the calls, the volume and the countdown length; High (no play check) for play reachability.
2. The movie 80 sequence (ACT4 417A2) is the timeout failure ending of the final fight, which runs on a 180 s fight clock (SPEC-0054, Fight flow). The level control thread starts it when level flag 2 is set and flags 3 and 6 are clear. Flag 2 is set by the boss director when the fight clock reads exactly 0.0, level state 16 is clear and no hero swap is pending. The sequence fades to black, queues movie 80 (the call does not wait; the movie plays at the movie step of that pass) and a zero-length fade, and when that fade's wait ends, one or two ticks later, sets the game-over flag (SetGameOver(1)), sets level flags 3 and 6, and then holds without returning. It is not a death and it is not a pre-fight movie. It is reachable in normal play. It is not dormant, and it does not depend on the fight entry trigger having not fired: the entry sequence sets level flag 1, and the director runs after entry. The finale and this ending cannot both run in one fight. See SPEC-0055 for the game-over behaviour. The fight clock (Resolved, D769): it is started at 180.0 with the limit 0.0, counting down, and on each pass of the in-play state it loses the tick-length word (1/60 s as a single float); a result below the limit is replaced by the limit, so the clock reads exactly 0.0 from the pass that crosses it onward. With the original's single-precision subtraction (SPEC-0008: the smaller operand is aligned and cut to one guard bit, then the result is truncated) the clock reads about 0.0165 after 10,799 counting passes and 0.0 on the 10,800th (180 s), whichever way the tick-length word itself was rounded (SPEC-0054, Fight flow). The director sets flag 2 on the first update that reads exactly 0.0, so flag 2 follows the zero reading by at most one update (High for the arithmetic, Medium-High that the pass counts only while the in-play state runs). Confidence: High for the calls and the reachability; High for the clock step.
3. The earlier encounter in archive resource 1174 sets game-state flags 219 and 220 when script trigger index 1 fires. Resolved (proactive (open close-out)): that trigger is the end rectangle of the west strip, registered by the module's Init with no flag test, and its callback reads no game-state flag. The only condition is the selected hero's own body contact with the rectangle. The callback makes one module-local check (a stage bit that no registered code ever sets), so it always passes (High). On contact it fades out, sets 219 and 220, queues movie 16, runs the act start, then (same tick, no wait) queues movie 89, sets game-state flag 221, sets the return world 151 and queues movie 18 (ACT2 200A); the three play in that order with the act start already applied. See SPEC-0054 for the fight.
4. Credits. The credits screen is reached two ways. From the front-end Options page, the Credits item opens it. From play, flag 368 opens it: on every play pass the in-play state tests flag 368 first, and when it is on it sets a credits-pending flag and goes to the credits screen (SPEC-0026, Credits; SPEC-0035, section 6). Flag 368 is set by pack 1300's script trigger 3 after movie 83 (item 5). The credits from play end with a world teardown, which clears every flag, so 368 does not fire again, and the front end returns to its boot loop. High for the setters, the gate and the trigger volumes; the walk to them, south over the garden, was computed and not played (SPEC-0058, goal 584; default: it is open).
5. World 151 is pack 1300. The finale's return adds blackboard message 2 with value 80 for world 151. Pack 1300's activate-world callback reads it and sets flag 366. Script trigger 2 (366 on, 367 off) sets 367 and plays movie 79. Script trigger 3 (367 on, 368 off) fades out, plays movie 83 and sets 368, and the next play pass opens the credits (item 4). High for the setters (SPEC-0058, Endings). After movie 85 nothing else starts by itself: no closing scene, save prompt or title; the hero is placed at locator 2 of pack 1300 and walks south to trigger 2 (z 174.6 to 181.6) and back north over trigger 3 (z 87.2 to 105.8) to run movies 79 and 83 (SPEC-0026, Credits). The garden's one save point stays usable until the credits start.

### Boss gates

Confidence: High for the Plague Serpent gate (D791) and for the entries below; the map of the other bosses' defeat flags is given where each boss spec states it, not here.

- Plague Serpent (Bogshot swamp, resource 735; High, D791). Gates, in order:
  1. Module load. When flag 263 is clear the module starts the boss watcher thread and registers the fight trigger (script trigger index 23); when 263 is set neither exists, so a won fight never restarts (the same load also does not add the serpent). Flag 263 is a swamp-local "serpent beaten" flag that the module sets itself; it is not set by any stage row or act start.
  2. Start. The hero's contact with trigger 23, while 263 and level states 8 and 9 are all clear, sets level state 8. The watcher then runs the intro sequence once (level state 8 on, 9 clear): boss instance 10 to stage 0, level state 13 on, then level state 9 on (fight running).
  3. Death test. While level state 9 is on and 11 is clear, the watcher checks each update whether the serpent (the module's AI character 73) is dead; when it is, level state 11 is set. (The path to its death, including the stun rule, is in SPEC-0016.)
  4. Victory. With level state 11 on and 12 clear, the watcher runs the victory sequence once: it sets game flags 263, 75, 50 and 70 (script set with notification, in that order), moves the hero, queues movie 38, resets the boss slot (the serpent is unloaded), switches on objects 0 and 13 at their start pose and plays object 0's clip, switches boss instance 10 to stage 1 and waits 1 tick. The movie is shown at the end of that tick, so the serpent is gone and the two objects stand when the picture returns. Then it plays camera track 4 to its end, shows line 2 and waits for the box to close, waits 2.0 s and returns the camera to normal. Only then does it set level state 12 (the done marker). Flag 75 (serpent beaten) is what the Bogshot apothecary (pack 745) needs before the berry exchange that sets 76 (SPEC-0044, 745); flag 50 is read by the seed hunt there.
  5. Nothing else sets or clears 75, 50, 70 or 263 in this module; the hero-death callback only tests 263 (SPEC-0016). Flags 261 and 262 of the same module are one-shot cue flags (261: set by the hero's contact with trigger 21, which also runs the introductory camera scene once; 262: set at load by the first-visit setup) and gate nothing in the fight.

- Flag 83 (Juppie Monster Act 1/Act 3 branch): the stage table sets it in stages 0, 2 and 3, and in play the Act 3 start routine of pack 1327 sets it (with the other flags listed in Who writes the flags). On pack 1217 Init, the module sets flag 83 only when Act 3 start flag 248 is set, and sets flag 81 on every load whatever 248 holds, both before selecting its branch; with flag 83 set it takes the Act 3 Juppie setup, while flag 83 clear takes the Act 1 setup and its separate trigger/cutscene route. The same flag selects the boss variant. This is an encounter/setup selector, not a boss-defeat marker. High: in play 83 is off until the Act 3 start, so the clear branch is the Act 1 visit and the set branch the Act 3 visit. The branch then also tests whether a fight is due: with 83 set, while 278 is clear; with 83 clear, while 145 is on and 82 is off (SPEC-0045, 1217).
- Flag 273: set by the stage table (stages 2 and 3) and by the Werelupe King's death state (SPEC-0019). Read by pack 1246, the King's lair (Who writes the flags, item 3), and also by the level modules of packs 1244, 1250, 1251 and 1255 (High). High for the setters.
- Flag 60: set by the stage table (stages 2 and 6) and by pack 864's Init when clear. The pack 822 exit loads world 60, which is pack 864, so this script write is on the Cogham Mines entry path. The Ixi Chieftain's fight-mode test reads the flag. The module write is an entry-time write; it is not a boss-defeat marker. High.
- Flag 358: set unconditionally by pack 1432 when the Darkest Faerie final-fight world initializes (SPEC-0054, Game states). The Ixi Chieftain's controller reads it at fight start as its mode-2 selector; when it is set, the controller selects mode 2 before checking the mines-entry flag 60 (SPEC-0014, Fight mode). This is a boss-mode setup flag, not a boss-defeat marker. Pack 1432 is its only writer. High for the writer and mode read.
- Flags 107 to 110: not a boss gate. The Whinny group routine sets flag 107 + p (p Whinnies penned) when the group count is 3 (Who writes the flags, item 6).
- Flag 668 is not used as a boss gate. It is set twice by pack 864's fight-end sequence (SPEC-0044, 864):
  - once inside a helper that the end scene calls for the boss's collapse (flag, camera shake, camera cuts);
  - again directly in the end scene, after its camera is returned to normal and just before it starts the follow-up thread. Both writes belong to the end-scene thread; the follow-up thread it starts writes nothing to this flag (High).
- No level module reads it (High for the setter; High that no level-module read exists; the boot executable contains the number 668 as an immediate value once, and that use is an entry of an enemy animation-set table, not a flag query; so no boot code reads the flag by its number. The only boot-side readers that take a flag number from data are the quest rows and the item texts, and neither names 668 (High).)

### Flags 592 and 593 (the kill-five quest step)

Confidence: High (which callers set and test each flag, what is set and given, the quest rows, the script load from pack 758 into 777, and the lines that flag 593 selects in resources 777, 1017 and 1300).

These flags belong to side-quest rows 228 and 229 (row kind 1; the traitor knight), not to the main story: flag 592 is the done flag of row 228 and the start flag of row 229, and flag 593 is the done flag of row 229.

Steps:

1. Flag 592 is set by talking to Sir Kaherdin (entity 14 of archive resource 772). The talk routine is registered when that module's init runs and has no condition of its own: its first act is to set flag 592. He can be met only after flag 591, because his character set is loaded when 772 becomes the current world with 591 on and 592 off.
2. The level module of archive resource 777 starts one control thread from its own init, unconditionally, when the module loads. The thread reads flags 592 and 593.
3. While flag 592 is set and flag 593 is clear, the thread loads character regions 0 and 2 (and region 3), takes script control of the characters of the first slot and holds each in animation 53 at speed 0 (a still pose; High), and starts the callback. Otherwise it loads regions 1 and 4, and region 3 only when flag 591 is clear. The thread runs once per module load, so it starts the callback at most once per load. This is the only starter of the callback: the module's registration helpers are all called by its init and every host call is known, so no indirect route is left (High; SPEC-0045, resource 777).
4. The callback waits until AI 6, 7, 8, 9 and 10 are all dead (five AIs: the three Thugs and two Rogues of the pack's character set 2, which is loaded under the same 592-set, 593-clear test). Then, in order (High): it takes control of the hero; fades to white over 0.7 s; shuts the doors, switches off object 0, resets the second slot and loads region 4 into it; places the hero and five characters; waits 1.0 s; fades in from white over 0.7 s; returns the camera to normal; sets flag 593; shows line 105, whose text itself gives one item 152 when it is shown to its end, and waits for the box to close; and then gives the hero one more item 152: two Silver Neggs in all (SPEC-0021, Other gifts in shown lines). Item 152 has no once-per-area rule, so both count.
5. Flag 593 has no other setter, and no code clears flag 592 or flag 593. Archive resource 777 is on the main path: it holds the audience with King Hagen and the library search of main quest rows 91 to 96, and flags 252 to 256 are set only there. It is entered by a script load from pack 758 (Brightvale Castle; High for the call), and it is also one half of the area pair 758-777 (SPEC-0006, Area-pair rule). So the thread runs whenever 777 loads, and the callback can run once flag 592 is on (High).

Reads of flag 593 (22 reads, all in live code; one of them is in archive resource 777's teleport callback):

- Proximity talk callbacks: eight in archive resource 777, four in 1017 and one in 1300 choose their line set by flag 593. While 593 is clear, the first set of lines plays; with 593 set, the second (High; the second sets are the aftermath lines of Open question 20). Archive resources 1017 and 1300 are reached in play, so their 593-set lines are not shown while 593 stays clear.
- Character slots in archive resource 777: at init the module allocates 1 slot, plus 2 when flag 592 is set and flag 593 is clear, plus 1 when flag 591 is clear. The first slot (regions 0 and 1) and the second slot (regions 2 and 4) are always created; the third slot (region 3) is created when flag 592 is set and flag 593 is clear, and again when flag 591 is clear. A create beyond the allocated count fails (SPEC-0030), so outside the quest state the second slot (flag 591 set) or the third slot (flag 591 clear) has no buffer and its loads do nothing (High: a create at capacity returns −1). So with 591 set and no fight pending, the characters of region 4 are absent (who they are: SPEC-0045, 777). The thread's loads in step 3 use the same test on flags 592 and 593.
- Objects in archive resource 777's init: object 0 is initialised only when flag 252 and flag 592 are set and flag 593 is clear. Door objects 1 to 6 are posed on every load: at their start pose (shut) when flag 252 is clear or in that same quest state, otherwise at their end pose (open) (High; SPEC-0045, 777).

Test vectors (synthetic):

1. Flag 592 set, flag 593 clear, AI 6, 7, 8, 9 and 10 dead. The callback sets flag 593; the hero gains two of item 152, one from line 105 and one from the script. Afterwards flag 593 is set, so the thread no longer starts the callback.
2. Flag 592 set, flag 593 clear, AI 6, 7 and 8 dead, AI 9 alive. Flag 593 stays clear and no item is given.
3. Flag 592 clear, flag 593 clear. The thread starts no callback.
4. Flag 592 set, flag 593 clear, AI 6 to 9 dead, AI 10 alive. Flag 593 stays clear and no item is given.

### Side-quest flag owners (flags with a late setter or reader)

Confidence: High for the setter and reader sites, their gates and the lines and loads they select; the quest names are the row titles.

These flags were not placed by any earlier section. "Set by" says what the player does. Pack numbers are archive resources (SPEC-0006). Flags that nothing can set are in Never-true flags below.

| Flag | Owner | Set by | Read by | Effect |
| --- | --- | --- | --- | --- |
| 392 | Hunting Drackonacks (row 164), pack 893 (Drackon Ridge), Douglas the Drackonack Hunter | Talk to Douglas holding Drackonack Fangs (item 8) while 389 is on. The fang count is added to a running score S (capped at 40, kept in flags 726 to 731); 392 is set when the new S is 15 to 24 | Douglas's later talks; row 164 (done flag) | All fangs are taken, two of the 25-Neopoint item (item 138) are paid per fang, and row 164 leaves the journal. The other bands set 390 or 391 (S below 15) or 394 or 395 (S of 25 or more), so those hand-ins leave row 164 listed: S below 15 pays one 100-Neopoint coin (item 139) per fang, and S of 25 or more pays no coins for the fangs. Row 164 can therefore be completed only by a hand-in that lands S in 15 to 24; a first hand-in of 25 or more fangs at once never does, and nothing sets 392 later (High) |
| 501 | Courting Lady Prunella (row 162), pack 1056 (Meridell Castle Courtyard) | Talk to Lady Prunella after flag 179 (Crokabek Nests done), while 204 (the knighting step in pack 1098) is still off and none of 501, 503, 504 is on | Prunella and the two knights (pack 1056); pack 1098 Init, slot thread and update | Row 162 is listed. Pack 1098 now reserves and loads the region that holds Lady Prunella's Charm (item 72) while the hero does not hold it and 503 and 504 are clear |
| 502 | same, pack 1098 (Meridell Castle) | Pack 1098's per-tick update, once 501 is on and the hero holds the charm | The knights' prompts (pack 1056); row 162 (done) and row 163 (start) | Row 162 is done and row 163 is listed. Sir Cadmere and Sir Lawrence now ask whether the squire has the charm |
| 503, 504 | same: Sir Lawrence (503) and Sir Cadmere (504), pack 1056 | Answer yes to either knight's prompt while 502 is on and neither flag is on. The charm is removed, 503 or 504 is set, and 505 (row 163 done) is set. Each knight's routine needs both flags clear, so only one suitor ever wins | Prunella's and the knights' talks (pack 1056); castle villagers (pack 1098); the charm region load | The chosen knight thanks the squire, Prunella and the castle villagers remark on the winner, and the charm region stops loading |
| 530 to 532 | Hat Feathers (rows 209 to 211; Celestia, Illusen's Glade) | 530: a routine of pack 1230 that nothing calls (five black feathers, item 78). 531: a watcher in pack 1250 (four green feathers, item 79; it runs but needs 530 on) and an uncalled copy in pack 735. 532: an uncalled routine in pack 822 (three brown feathers, item 80) | Slot threads of packs 1230, 735 and 822; the pack 1250 watcher | None is ever on in play. The alternate character sets stay unloaded: set 5 of pack 1230, sets 1 and 3 of pack 735 and set 13 of pack 822 (High). Each pack loads its default set |
| 578, 579 | Pink Posies (rows 222 and 223), packs 1014 and 1238 | 578: talk to Josh (entities 1 and 3, pack 1014) once flag 86 (Market Town freed) is on while 578 and 580 are clear. 579: pick up Pink Posies (item 83) in pack 1238 while 579 is clear. The pickup itself does not test 578, but the posies are laid out only when 1238 loads with 578 on and 579 off, so in play Josh must be spoken to first | Pack 1014 residents (Nina, entities 0 and 2, and Josh); pack 1238 pickup and slot thread | 578 lists row 222; 579 completes it and lists row 223. With 578 and 579 on, giving all the posies to Nina sets 580 |
| 594 | Petpet ritual, pack 1300 (Fyora's Palace Gardens) | The ritual object's fade reaching full (pack 1300's update, when a module word is non-zero and the fade value is 255) | Script trigger 5 (the ritual); pack 1300 Init | The finished ritual persists: the hidden tower near the west wall of the gardens (Painter Howell's painting hint names the petpet that sees it, a Meowclops, pet kind 3) starts in its revealed state on the next load. The reveal is cosmetic: nothing else reads the flag, and the tower door (teleport 0 of pack 1300, the Vorsh shop) works whether or not it is set. No quest row |
| 670, 672 | Oubliette, pack 1078 (doors with levers) | Newly press Square while standing in a lever trigger whose door record's flag is clear: the flag is set, the hero walks to the lever, plays its animation and the record's door or door pair opens for good. Lever trigger 26 gives 670 and trigger 27 gives 672. The same table gives 669 to trigger 29, 673 to 28 and 671 to 30; 674 has a plate and no lever | Door set-up in Init (doors start open when the flag is on); pack 1078's per-tick update, which sets flag 40 when 670 is on | The doors open. Flag 40 has no other reader |
| 688 to 691 | Altador legends, pack 1411 control thread | When flag 100 (for 688), 102 (689), 106 (690) or 104 (691) is on and the pair flag is clear, a one-time camera cut from a script-group instance plays and the pair flag is set | Bazaar District villagers (pack 1353); pack 1411's own thread | 100 is the Gladiator legend, 102 the Treasurer, 104 the Rogue and 106 the Petpet-Handler. 688 and 690 change the villagers' talk in two ways. Some residents of pack 1353 (the shopkeepers' routines) change to a second line set only when both are on. Others draw a worried line before their ordinary ones: while 690 is clear, 1 time in 3 a line about the Park (tested first), and while 688 is clear, 1 time in 3 a line about the empty Arena; each flag removes its own worry. 689 is read only by the thread. 691 is read only by an uncalled routine of pack 1353 |
| 699 | Treasury, pack 1397 (button room) | Raise the objects of the three right-hand buttons (1, 3 and 6, each pressed once with Square). When all three are up and 699 is clear, 699 is set at once, then the barrier object plays its animation with sound 14 (stopped when it ends) and is removed | The button handler (guard); pack 1397 Init, which skips the button set-up when 699 is on | The barrier stays gone on later visits |
| 721, 723 | Petpet shrine, pack 1398 (five stages, flags 720 to 724) | 721: all three listed AIs of stage 2 are dead. 723: the stage 4 pass count reaches 6 (each pass is started by a firer other than the hero; the trigger refuses the hero) | Pack 1398 Init only | Init marks the stage finished, sets up its finished objects and starts the thread for the first unfinished stage. 723 also arms stage 4 |

### Flags that choose a world layout (the gates of the world mask calls)

Confidence: High for the setter sites, their gates and the layouts they select (SPEC-0042, World mask call sites); Medium-High for the story wording of each moment, which comes from the surrounding script and the quest rows. A module that calls the world-mask setters at load reads one flag and keeps one of two versions of a patch of ground or a wall. Each flag below is set once, by the moment named, and the layout changes on the next load of the pack (pack 1184 and the pack 837 collapse scene change it at once). Quest rows are by row number. These flags act only through the module code that reads them at load or in an Update step; the story-layer flags of SPEC-0046 are the one case that changes the picture on the next frame with no module code, and every other run-time object change is listed in SPEC-0028 (Run-time object changes).

| Flag | What it records | Set by | What the hero has just done | Layout it switches |
| --- | --- | --- | --- | --- |
| 205 | Done flag of quest row 62 (the audience with the king; start flag 203): the night after the knighting has passed. Stage 0 of the stage table also sets it | Pack 1098, script trigger 0, the rest prompt (Square). Third case, taken when flag 29 is clear and flag 204 is set and neither of the two earlier cases applies: sets 29, 205 and 63 and plays movie 10 | Been presented to the king (203, movie 8), been knighted (204, movie 9) and pressed Square at the rest prompt | Pack 706 (a Glade transition cell): from the next load the ground block x 20 to 86, z -505 to -467 is in its second version. Pack 1098 then lets trigger 10 and entity 39 run the follow-up talk, which sets 206 |
| 265 | Done flag of quest row 126 (the bridge repair; start flag 260): the bridge builder has been spoken to and the bridge is mended | Pack 752, entity 0 (the bridge builder), proximity talk, when flags 265 and 266 are clear and flag 76 is set: sets 265 and shows line 6. Stages 2 and 3 also set it | Beaten the Plague Serpent (flag 75) and traded the three items in pack 745, which sets 260, 76 and 264; then talked to the builder | Pack 699 (the bridge site): from the next load Init sets 266, display version 2 and collision bit 2, the mended deck (x 670 to 766, z -609 to -555) |
| 277 | No quest row (stages 2 and 6 also set it): the burrow-entrance scene of the farm rescue has played | Pack 1184, script trigger 7, registered only while flag 220 (Act 2 started) is set: the hero's contact while 277 is clear sets 277, fades out, sets the return world to eW 131 (pack 1220), plays movie 40 and places the hero at locator 44 | Walked into the trigger cylinder at (-907.7, 84.3, -159.7), radius 20, at the farm-rescue entrance | Pack 1184, every tick: collision 2 and display 2 (second version of the ground block x -920 to -820, z -189 to -125, with spheres 84 and 85). Trigger 8 then takes the hero into pack 1220 instead of replaying the movie |
| 414 | Done flag of quest row 172 (the love letters; start flag 412) | Pack 1066, entities 17 and 18, proximity talk: flag 410 set, the hero holds item 21, and flag 4 clear or flags 4 and 6 set: sets 414, removes item 21, line 27 | Passed the earlier steps of the same pair of characters (409 on the first talk, 410 when handed item 13, 412 set in pack 793, which takes item 13) and handed over item 21 | Pack 1066: collision bit 4 (part entry 137 and the two small platforms near (-802, 820)) exists only while 414 is clear and is gone from the next load |
| 636 | No quest row (stage 0 also sets it): the pack 837 passage has been broken open | Pack 837 Update: breakable 2 was seen standing and then no longer stands; the collapse scene runs (cameras 5 and 6, shake, object 0 animation, breakable 3 breaks, then collision and display word 2), and flag 636 is set after it | Destroyed breakable 2 and watched the collapse | Pack 837: the kind-4 wall volume (gate 1, at (184.4, 238.0, 2197.8)) and display node 2 are gone from the scene's end, and from every later load |
| 17 | No quest row (stages 0, 4 and 5 also set it): the squire's sponsorship paper has been handed in | Pack 1148 (the Recruitment Centre), entity 1, proximity talk: flag 142 set, 143 clear, the hero holds item 38 (the Signed Sponsorship Paper from pack 1150): sets 143, 17 and 2, removes item 38, line 22 | Handed the signed paper to entity 1 (quest row 16 done) | Pack 1066: Init sets flag 16 while 17 is clear; collision and display bit 1 (before) becomes bit 2 (after) from the next load. Pack 1230 also reads 17 |
| 89 | No quest row (stages 2 and 3 also set it): the pack 986 flagpole has been struck down | Pack 986, script trigger 1: a hero strike (attack word 1) inside its volume while 89 was clear at load: camera track 5 starts, the hero plays animation 12, object 2 (the flag on the pole) goes off, object 1 (the pole) plays its tip-over, collision word 1 turns on the slide line, the camera returns to normal, then 89 is set | Struck the flagpole | Pack 986: cylinder 0 (gate 1), a grab line (class bit 1; SPEC-0033, Behavior 9) that the hero never collides with, can be caught from then on and from every later load. It runs from (1118.7, 141.9, 9.5) for 51.2 units, gently downward |

In Act 2 (High): 205 and 17 are on; 265, 89, 636 and 277 are off and their packs are not visited; the pack 706 ground block is in its second version when the hero walks it at the start of Act 2. Flag 220 itself is off during that walk and on from the end of the escape run, so the wall rings of packs 696 and 714 (which need 220 on and 284 off) are not yet solid then. No Act 2 pack (1098, 1174 apart, 1300, 1327, 1335, 1344, 1324, 1299) calls a world-mask setter.

Flag 220 is the Act 2 flag (act table above). Flags 76 and 75 gate the freeing quests (rows 97 to 101 start on 76). Flag 266 is written by pack 699 Init (and by stages 2 and 3) and read by pack 752's builder talk.

### Never-true flags

Confidence: High that no writer exists (the writer list is closed: level-script calls including the computed-index sites, stage rows, the one dialogue code, the act-start writes and the fixed engine writers) and for the lines and loads that each gated branch selects.

27 flags have no writer anywhere. They stay off from every start index and from a clean save. Each line says what the read gates, so what the player never sees.

| Flags | Read by | What the player never sees |
| --- | --- | --- |
| 0 | Pack 1394 Init, once on every entry (no hero-death condition) | The set branch, an already-solved room: its countdown, shrine-room and exit words start as done, object 9 stays on, effect 3 keeps running and swap mode is 2. Only the clear branch runs (object 9 off, effect 3 stopped, swap mode 3) |
| 427, 428, 429 | Rows 178 and 179 (Wild Whinnies, Sillin; Brightvale Outskirts and Brightvale Village); pack 753's slot thread | Both rows. Character set 2 of pack 753 (its thread loads it in place of set 0 when 427 is on and 428 off) |
| 465, 466 | Row 190 (Crimson Ergyfruit, Motara the Mote-Keeper; Cogham Steppes); no script reads them. 465 also picks the description text of item 35 (Crimson Ergyfruit) | The row, and item 35's second description text |
| 485 to 488 | Sowter's talk, pack 1023 entity 90 (Meridell Village) | His three escalating weeding bets (20 seconds at four times pay, 30 seconds at double pay, 45 seconds double or nothing, picked by 487, 486, 485 in that order) and his refusal to hire (488). With none on he makes the basic 20-Neopoint offer. The answer is stored in a module word that only this talk routine reads: once it is set the offer is not made again (the next talk says nothing, later talks go on to the other lines), and no weeding job ever runs. In play none of this is reachable: entity 90 lives in region 1048, which the town never loads (it is only a reserved size; SPEC-0045) |
| 494 | Row 195 (Bounty Hunt, Drackon Ridge); pack 893's trigger 4 and boss-check thread | The confrontation with Korvin the Krusher (his taunt, the check at 50 hit points, his surrender line, the thieves' removal); that path sets 495 (test vector 12), but it needs 494, which nothing sets, so it never runs in normal play (proactive (open close-out)) |
| 496 | Row 196; pack 1148's load thread | Korvin in the Recruitment Centre jail (character set 0) |
| 499 | Mistress Morag's greeting, pack 1140 (first test of her cascade) | Her three-line rotation (lines 16 to 18) lamenting the wand that would not obey her and chose someone else, and asking for it back |
| 509, 510 | Row 198 only for 509; row 198 and the talks of Giovanni the Explorer and of his assistant Gershwin (pack 842) for 510 | The row (Missing Explorer, Shadowglen Woods) and the lines in which the two remember being saved from the plant things (Gershwin lines 89 and 98, Giovanni lines 114 and 119, each in its own story stage; the code also has Gershwin line 93 for the stage of flag 56, but no Gershwin is in the village then); the default line of the stage plays instead |
| 521, 522 | Row 204 only (Angry Mozitos, Cogham Village) | The row |
| 529, 533 | Rows 208 and 211 (Hat Feathers); pack 1230's slot thread for 529 | The whole feather quest. 530 to 532 also never come on (see the owners table) |
| 546, 547, 548 | Rows 215 to 217 (Signet Ring, Sir Magentius; Brightvale Outskirts, Brightvale Coast, Bogshot Village); 548 also by an uncalled routine of pack 722; 546 also picks the description text of item 81 (Signet Ring) | The three rows, and item 81's second description text |
| 564, 565 | Row 219 only (Mortog Races, Haplo, Bogshot Village) | The row |
| 603 | The four Money District residents, pack 1358 (entities 16 to 19) | The extra 1 in 4 chance of the "problems in the city" line set that flag 99 also gives (both flags on: 7 in 16). While flag 105 is on, its own 1 in 4 draw for another line set is tested first and wins |
| 647, 648 | Master Torak's training talks, pack 1056 | 648: an alternate cycle (lines 32, 15, 16, setting 633) in place of the cycle that sets 160. 647: nothing, because 155 selects the same cycle |

Flags that are set only by uncalled routines or behind the debug test (the 24 in the Survey) are never true in play either, unless a stage row sets them.

### Quest steps and the journal

Confidence: High for the done-flag test, the start-flag test (Resolved D769: the journal's row walker reads the start flag first and skips the row when it is clear, then lists the row only when the done flag is clear) and the row fields, for the chains (row data) and for completion (a listed row goes when its done flag is set; nothing else happens). High that the stage is fixed disc data with no writer.

Rules:

1. A quest step is one quest row (Layout). Its start flag and its done flag are ordinary bits in the same bitmap.
2. A row is ignored when its start flag id or its done flag id is -1.
3. The journal lists a row when its start flag is set and its done flag is clear. A debug override can switch this test off; its word is zero on disc, so the test applies. With the override on, the walker lists every row whose start and done ids are both not -1, whatever the flags (High, D769). The walker keeps a cursor, returns the next listed row from it and moves the cursor one past that row, so rows are offered in table order. The journal lists rows of every stage, including stage 0.
4. A step is completed when a level script sets its done flag (SetGameState(done, true)). A listed row then disappears from the journal. Completing a step writes nothing else: the quest table is read-only and the journal only reads it. Counting set calls that run in play: 196 of the 238 done flags and 192 of the 238 start flags are set by a call whose number is a constant, in the call itself or in each branch that leads to it. Calls that take the number from a table or a counter (the list is in the Survey) add 18 done flags and 20 start flags, giving 214 and 212. Two more of each are set only by the boot program: 110 and 332 (done), 107 and 110 (start). Four done flags (182, 324, 341, 352) and six start flags (182, 268, 323, 324, 341, 352) have only stage rows, and 18 of each have no setter that runs. Each of these counts is of rows whose flag is set somewhere, whatever its condition; the rows that can really be started and finished are counted under Every flag. Five done-flag ids are also cleared by scripts: 108, 109, 110, 183 and 185 (Open question 23).
5. Steps chain. For 138 of the 238 rows, the done flag equals the start flag of another row. Completing one step therefore usually makes the next step's start flag set, so the next step can be listed.
6. The stage does not decide completion. Among rows of stage 0, 1 and 2 (48, 115 and 75 rows), a script call with a constant number sets the done flag for 35, 101 and 60 rows (44, 110 and 60 when calls that take the number from a table or counter are included). On the map, a row is shown as a marker only when its start flag is set, its done flag is clear, its stage is not 0, and its scene id is the displayed area (rule details in SPEC-0051). Stage 1 gives marker kind 0 and stage 2 gives marker kind 1. Stage 0 shows no marker.
7. A row's marker kind is stage - 1, which equals its row kind. The stage is never changed at run time (no code or script writes it), so a row with stage 0 never gets a marker.

Test vectors (synthetic):

- Row A with start flag 5 and done flag 6, and row B with start flag 6 and done flag 7. On an all-off bitmap, row A is listed when flag 5 is set and flag 6 is clear. Then SetGameState(6, true): row A is no longer listed, and row B is listed when flag 7 is clear.
- Package Delivery (disc rows 230 to 237): the start flags are 605 to 612 and all eight rows share done flag 604. In pack 1358 the Postmaster sets 604 on the introductory talk; accepting task 1 sets 605 and gives item 33, and its resident later sets 679 on completion (tasks 2 to 8 use the corresponding flags 606 to 612 and 680 to 686). Since 604 is already on before a task can be accepted, none of these eight rows appears in the journal during this task flow, even while a task is active. The task prompts and deliveries continue normally (SPEC-0043 pack 1358; SPEC-0059 section 7).
- A row with start flag -1 is never listed, whatever the bitmap holds.

### Journal rows during Act 2 (Medium-High; derived from the flag order of SPEC-0058)

The Act 2 rows are the main rows 70 to 89 (rows 68 and 69, covered here too, close Act 1: they are done by flag 219, just before the Act 2 start) and the side rows 165 and 166 (Harris Rescue, start 396, done 397, map icon in area 57; Faerie Dust Paint, start 399, done 400, no icon). Row 68 (start 217, done 218) is listed until the castle trigger and row 69 (218 to 219) during the escape run. Row 70 (221 to 235) and row 72 (222 to 234) have stage 0, so they appear in the journal only. The wand-part rows 80 to 82 (start 224, done 225, 226, 227) are listed only when Seradar's first talk (224) comes before the part is held, because the per-tick item checks set 225 to 227. Rows 73 to 79 form the training chain; row 74 (start 228, done 229) is never listed, because the same call sets both. Rows 83 to 88 (237 to 238, 238 to 239, 239 to 240, 240 to 241, 241 to 242, 242 to 243) and row 71 (235 to 236) carry map icons in area 60; row 89 (243 to 247) has none. No row uses flags 402 or 403.

Side rows 165 and 166 in detail (High for the flags and the code; Medium-High for the walks). Harris Rescue (row 165; objective: get Aisha's pet Harris out of the tree; map marker at world (141, -47) in area 57): flag 396 is set at the end of the council scene in pack 1300 (flag 222 is set in the same step), so the row is listed from then on. The rescue is the box trigger on a limb of the east tree of pack 1300, reached by climbing (SPEC-0045; SPEC-0067, section 9.1). It needs flag 222 on and 397 off; it sets 397 (done), 396 if still clear and 398 (never read), shows a hero line, moves Harris and the hero to the lower garden, shows the Old Lady's thank-you line (which gives item 55, a Potion of Power) and plays a short walk scene. It can be finished at any time in Act 2 before the bed (flag 92), because pack 1300 cannot be walked into again after the bed until the Act 3 start. It does not carry into Act 3: the Act 3 start sets 397 if it is clear, so the row ends then with no reward and the trigger can never fire again. Faerie Dust Paint (row 166; start 399, done 400): 399 is set by Painter Howell's first talk (which also gives item 61); the pool exchange gives item 62 and sets 227; Howell's next talk with item 62 or flag 227 plays the painting reward scene and sets 400. The Act 3 start also sets 400 if it is clear. Both rows are optional and gate nothing else in Act 2.

### Side-quest steps: who, where and what is given (rows 158 to 237)

Confidence: High for the pack that sets each flag and the kind of event (talk, pickup, trigger, thread, fight), and for which reward belongs to which talk (the gives inside the lines that each talk picks, SPEC-0022, and the script gives). Numbers in brackets are item ids; NP is Neopoints. "Talk" is the level script's proximity talk; "pickup" is the script's pickup callback; "held" is a script thread that sets the flag once the hero holds the items. Rows 1 to 157 are the main path (SPEC-0058).

| Rows | Quest | Start flag set by | Done flag set by | Given |
| --- | --- | --- | --- | --- |
| 158 | Dangerous weeds | Talk, Farmer Tessa, 934 | 934 thread, the plant enemies dead | Tessa, at the report: (19) |
| 159 | Root cellar | Talk, Farmer Addison, 934 | 947 thread, the listed enemy dead | Addison: 100 NP |
| 160 | Boggs' field | Talk, Old Man Boggs, 934 | 934 thread, the raiders dead | Boggs: (146) |
| 161 | Arbendus flower | Talk, Apothecary Angus, 1143 | Same talk, hero holds (2), which is taken | 500 NP |
| 162 | Lady Prunella | Talk, Prunella, 1056 (flag 179 on) | 1098 per-tick update: hero holds charm (72) | Nothing |
| 163 | Lady Prunella | (row 162's done flag) | Yes to Sir Lawrence or Sir Cadmere, 1056; takes (72) | (152) from the chosen knight |
| 164 | Drackonack fangs | Talk, Douglas, 893 | Same talk, hand-in in the middle score band (owners table) | (138) coins; see owners table |
| 165 | Harris rescue | Council scene, 1300 | 1300 trigger on the limb of the east tree; forced by the Act 3 start (1327) | Old Lady: (55) |
| 166 | Faerie dust paint | Talk, Painter Howell, 1300; he gives (61) | Howell's later talk; forced by 1327 | Nothing more at the end beyond the scene |
| 167 | Swamp witch | Talk, Sophie, 1251 | A later talk (the first only sets 457) with at least one wartroot (49) held; every wartroot held is taken | Information on the burrows; no item |
| 168, 169 | Kreludan sword | Talk, Grimnar, 748, with 76 on and 405 and 407 off (before 76 he only speaks his sick lines); mine key (17) | Metal pickup in 906 sets 406; Grimnar then takes (24) and sets 407 | Blade (101) |
| 170 to 172 | Gelert prince, rose, letters | Talk, Prince Tourin, 1066 | 410: Tourin, hero holds rose (13). 412: Princess Dona, 793, takes (13), gives letters (21). 414: Tourin takes (21) | 350 NP and one rose (13) at 410: he asks the hero to carry it to Dona. The rose already held is not taken, and with its carry limit of 1 the hero goes on holding one. 1019 NP at 414; 414 also removes a barrier in 1066 |
| 173 | Family crypts | Prince Tourin, 991 | Tourin takes the family tree (12) | Crypt key (16) at the start, (19) at the end; in 799, while 416 is on, a Square trigger opens the way |
| 174, 175 | Worried sister | Talk, Mistress Marion, 783 | 420: Primrose, 750. 421: Marion | (155) from Primrose; (152) from Marion |
| 176, 177 | Motara | Talk, Sir Tallwick, 786, with 76 on (Bogshot cured, step 3.16) | 424: Motara, 859. 425: Tallwick | (173) at 424, except that when 506 is on, 507 off and all twelve Motes are held at that talk, the Mote-quest line replaces the line that gives (173), and (173) is not given; (154) at 425 |
| 178, 179 | Wild whinnies | No live setter | None | Never listed |
| 180 | Vermin guild | No live setter | No live setter | Nothing. The job and pay lines of Kescher (758) are never shown, so no job runs and neither the 100 NP a kill nor the (154) is ever given (SPEC-0021, Sources) |
| 181 to 188 | Lady Felina | No live setter for 447, so the chain cannot begin | Matkin 787, Cedrick, Deborah and Margo 758 hold setters for 448, 450, 452, 454 that need the unset flag before them | Unreached |
| 189 | Thunderhammer | Talk, Ingmar, 855 (the smithy) | Same talk, hero holds the hammer (22), which is taken | Armour (122). Pack 842 registers the same talk for two entities, but neither is ever present while the hero is free (SPEC-0045, 842) |
| 190 | Ergyfruit | No setter | No setter | Never listed |
| 191, 192 | Magic skull | Talk, Mistress Morag, 1140, only while flags 10, 216 and 301 are all off | 482: held (69), 1074. 483: Morag takes (69), under the same condition | 750 NP. From flag 216 on she speaks only story lines, and from flag 10 on she does not talk at all (her second placement has no talk routine; SPEC-0039, 1140), so a quest not finished by then stays open for good |
| 193, 194 | Spyder venom | Talk, Gamon, 1136 | 491: held, 5 of (70), 893. 492: Gamon takes 5 | (51) and 500 NP |
| 195, 196 | Bounty hunt | No setter for 494 | Fight in 893 would set 495; nothing sets 496 | Unreached; Korvin's surrender gives (71) |
| 197 | Mote quest | Talk, Motara, 859 (47, 48, 506 and 507 off, and not while 423 is on with 424 off; 424 need not be on). Flag 47 comes on at the end of Act 1 (step 1.61) and is never cleared, so the quest can be started in Act 1 only. When 506 is already on, the test for the twelve kinds runs at every later talk, in Act 3 too. A hero who holds all twelve kinds at the very first talk finishes the quest in that talk | Same talk with all the motes (none is taken) | 500 of (172), Nova Mote charges |
| 198 | Missing explorer | No setter | No setter | Never listed |
| 199, 200 | Growth pod | Talk, Elspeth, 858 | 513: held (73), 1184, or Elspeth. 514: Elspeth takes (73) | (174) |
| 201 to 203 | Broken watch | Talk, Mayor Jurgin, 842; gives (74) | 517: crystal pickup, 816. 518: Papa Hubert, 909, takes (74) and (76), gives (75). 519: Jurgin takes (75) | (20) |
| 204 | Angry mozitos | No setter | No setter | Never listed |
| 205 to 207 | Lodestone | Talk, Giovanni, 842 | 525: pickup, 893. 526: talk, Gershwin, 893. 527: Giovanni takes (77) | 1600 NP |
| 208 to 211 | Hat feathers | No setter | See owners table | Never listed |
| 212 | Cynthia's Noil | Talk, Cinthia, 758 | Same talk with a Noil (pet kind 6) | (19), but only if this area has not given a Four-Leaf Clover yet. Brightvale Village (758) also has a Four-Leaf Clover bed (SPEC-0021, Clover patches), and an area gives item 19 once: if the bed's clover was picked up first, her clover is refused and the quest closes with no gain; if she gives hers first, the bed never yields one |
| 213, 214 | Lighthouse | Talk, Isaac, 772 (542, 543 and 544 off; not while 590 is on with 591 off, nor while 591 is on with 592 off) | 543: Square trigger in 784. 544: Isaac | 400 NP |
| 215 to 217 | Signet ring | No setter | No setter | Never listed |
| 218 | Missing kid | Talk, Finn, 722 | Enemy dead, thread in 732; also by one reserved Sludgy that shares its kill mark (Open question 21) (pack 742 has a second setter, but is never entered: SPEC-0006) | No give found |
| 219 | Mortog races | No setter | No setter | Never listed (Haplo's 1500 NP line in 722 is separate) |
| 220, 221 | Poison seeds | Talk, Apothecary Fautt, 745 | 568: at least 4 of (82) held with 567 on, tested in 1238 and at each entry into 745. Fautt's talk does not count the seeds: a hero who gathers them and then stands before him must have entered the shop (or been in 1238) with them. 569: talk, Fautt, 568 on; he takes every (82) held | 750 NP |
| 222, 223 | Pink posies | Talk, Josh, 1014 | 579: pickup of (83), 1238. 580: Nina, 1014, takes all | (152) |
| 224 | Guild: creepy package | Guinoch, 1017 (flag 299 on); gives (84) | Sophie, 1251, takes it | 400 NP |
| 225 | Guild: spare parts | Fearghas, 1017 (flag 586 on, 587 off: the creepy package must be delivered first); gives (85) | Papa Hubert, 909, takes it and gives spyglass (86) | |
| 226 | Guild: spyglass | (row 225's done flag) | Douglas, 893, takes (86) | 2000 NP |
| 227 to 229 | Guild: Red Jack, traitor | Griselda, 1017 (flag 589 on, 590 off: the spyglass must be delivered first) | 591: Red Jack, 784, gives plans (87). 592: talk, Sir Kaherdin, 772. 593: the kill-five thread, 777 | Two of (152) at 593: one inside line 105, one from the script. Nothing gives item 23 here: it comes only from Marl's first talk after the Black Knight (flag 298 set, flag 299 clear) |
| 230 to 237 | Package delivery | Postmaster, 1358; gives package (33) | Flag 604 (already on) | Coins (135 to 139) in 1358 (SPEC-0059) |

What a build can read at run time (High). No disc table ties a quest row to a character, a pack or a reward. The quest row has only its kind, two flags, two texts, stage, map position and scene id. A dialogue give record names an item and count in one pack's line table but no flag or row. Table 0's flag id at +0x1C (SPEC-0024) only picks between two description texts; 17 items have one that is a quest row's start or done flag (for example (2) flag 386, (8) 389, (13) 409, (22) 462, (81) 546). Table 2 (SPEC-0024) gives each flag a journal cue and a stinger. So who and what must come from the scripts.

More than one place, and choices (High). Besides the two suitors (row 163) and the fang score bands (row 164): row 200's 513 can be set in 1184 or at Elspeth; row 218 is done by the fight in 732 only (742 is never entered); row 221's 568 has setters in 1238 and 745; rows 165 and 166 are force-closed by the Act 3 start. No other side step has a choice that changes which step follows.

**Out of order, too late, or twice (High for the flag and item tests).**

1. *Item already held at the first talk.* The first talk only opens the quest; the item is taken at the next talk. This holds for the Arbendus flower, the fangs, the Golden Rose, the hammer, the Growth Pod, the family tree, the wartroot, the Kreludan metal and the Noil. Two exceptions: twelve Motes held at Motara's first talk finish her quest at once, and the three farm jobs below.
2. *Farm jobs (rows 158 and 160).* The plants and the raiders on Farm Road are there on every load with flags 3 to 5 off until they are killed, asked for or not. If they are killed first, the first talk is at once the thanks with the reward (while flag 2 is off), the start flag never comes on and the journal never lists the job. The cellar (row 159) opens only after Addison has asked.
3. *Journal.* A kill or collect row closes when the kill or pickup flag comes on, not at the report; between that moment and the reward the journal shows nothing for the three farm jobs.
4. *Farm jobs after Officer Kendrick takes the signed paper (flag 2).* No reward any more. The enemies stay and can be killed, which closes the row; a row not closed that way stays open for good.
5. *Items that lie about only while asked for.* Venom Vials (490 on, 491 and 64 off), the magic skull (481 on, 482 off), Prunella's charm (501 on, none held, 503 and 504 off), Growth Pods in 1184 (512 on, 513 off), Poison Seeds (567 on, 568 off), Pink Posies (578 on, 579 off), the Lodestone (524 on, 525 off, none held) and the White Crystal (516 on, 517 off). The test is made when the area loads.
6. *Found twice.* Items with a carry limit of 1 cannot be gathered twice. Of the others, Fautt takes all seeds, Sophie all wartroots and Douglas all fangs; Gamon takes five vials.
7. *Too late.* Quests tied to the darkness of Act 1 stay open in the journal for good: Angus, Gamon, Morag, and Prunella if she had asked. No quest item can be sold or thrown away.
8. *Which hero.* No side quest tests the active hero; only some lines differ.

### Save and load

Confidence: High (SPEC-0025).

- Save: the bitmap is copied as a block of 93 bytes into the slot at offset 0x030.
- Load: the 93-byte block is copied back into the live bitmap. Nothing else is written per bit.
- Empty slot: its bitmap is zero.
- A load restores flag 337 (and every other flag) exactly as saved; the only setter of 337 is the pedestal puzzle in pack 1382.

## Survey (facts about the data)

Confidence: High for the counts and for the flags that can and cannot come on in a game from start index 0. The counts use every set, clear and test call in the 163 different level modules, read from the instructions. A call is said to run in play when a chain of calls and registrations leads to it from a module entry and no debug-mode test blocks it; module data words are not assumed to keep their load-time values. Where one call serves several branches or takes its number from a table, it counts for every flag it can name. The boot program's writers are counted apart.

Call counts. Set and clear calls: 680 places. 559 sets and 22 clears run in play; 29 sets and 24 clears are behind the debug test; 36 sets and 8 clears are in routines that nothing calls (4 of these 8 clears are further copies of the debug helper, so 28 clears in all belong to debug code); one set is in pack 742, which is never entered; one clear is in a routine that nothing starts. Test calls: 3,639 places, 3,321 that run in play, 53 behind the debug test, 260 uncalled and 5 in pack 742. Of the 581 set and clear calls that run, 548 name one constant, 19 are one call shared by branches that each pick a constant, and 14 take the number from a table, a counter or a record. The debug helper pair, whose flag number comes from an entity's record, accounts for the other calls without a constant; it never runs in play.

- 743 flags exist (ids 0 to 742).
- 546 flags have a set call that runs in play: 490 through a call that names a constant (449 by a call of their own, 41 only through a call shared by branches) and 56 only through a table, a counter or a record. The earlier split into 512 and 34 counted some of the table and shared calls as constants; the total is the same. The boot program sets 5 more by itself (107, 110, 248, 332 and 707) and repeats 108, 109, 220 and 273, so 551 flags have a setter in play. 8 of them can never be reached from start index 0 (Every flag), which leaves 543 flags that such a game can turn on.
- 22 of the 546 are named by no script test and no quest row; one of these, 74, is read by the world key check (key 5), so 21 are read by nothing (Every flag). Flag 668 is one of them: live code in pack 864 sets it.
- The 56 flags set only through a table, a counter or a record: 128 to 135, 163 to 167, 173, 208 to 210, 253 to 256, 381 to 385, 472, 597 to 600, 605 to 612, 623, 625 to 628, 637 to 641, 658 and 669 to 674 (Who writes the flags, item 3, and Open question 3). All of them are read. 128 to 135 are read by pack 1023 itself, through the same waypoint table: the load thread uses them to put the Meerca at the first waypoint not yet reached, and 669 to 674 by pack 1078 through its door table. The 41 flags set only through a shared call: 108, 109, 114, 139, 160, 169, 174, 181, 188, 230 to 232, 342, 344, 394, 395, 399, 405, 407, 423, 425, 431, 433, 435, 512, 514, 518, 524, 527, 567, 586, 588, 632 to 635 and 708 to 712.
- 24 flags are set only in routines that nothing calls or registers, or only behind the debug-mode test: 12, 90, 146 (the debug-gated one), 182, 437 to 445, 447, 449, 451, 453, 455, 530, 532, 549, 575, 631 and 667. 14 of them are read in play (90, 146, 182, 437, 445, 447, 449, 451, 453, 455, 530, 532, 549 and 667); 438 to 444 and 631 are read only by routines that nothing calls; 12 and 575 are read by nothing.
- 173 flags have no set call in any level module. 5 of them are set by the boot program in play (107, 110, 248, 332 and 707). 39 have only stage rows: 9, 14, 32, 34, 37, 43, 48, 52, 61, 71 to 73, 157, 159, 168, 184, 186, 192, 215, 244, 257, 268, 280, 285, 294, 295, 323 to 325, 341, 352, 401, 404, 458, 459, 461, 619, 624 and 646; eleven of these are read (9, 48, 52, 268, 294, 323, 324, 341, 352, 458 and 459). The other 129 have no writer at all: 27 are read (Never-true flags lists what each gates) and 102 are named by nothing, except that 30 of those have a row in the flag-cue table that can never play. 546 + 24 + 173 = 743. A flag with no writer stays off from a clean start (High).
- The stage table has 674 rows. 672 have a flag value of zero or more.
- Flags 592 and 593: flag 592 has one setter (Sir Kaherdin's talk in archive resource 772) and 14 reads (2 in 772, 12 in 777). Flag 593 has one setter (the callback in archive resource 777) and 22 reads (17 in 777, 4 in 1017, 1 in 1300). No code clears either flag, no boot code reads or writes them, no stage-table row sets them, and no computed-index setter reaches them. All of these sites are in code that runs in play: reads in a world-activation callback in 772 and in a teleport callback in 777 sit in callbacks that each module's init registers unconditionally. Both flags are in the group that is set in play and read (High for the site counts). Flag 593's setter thread needs flag 592 on and 593 off, so it runs only once the player has reached that state.

## Edge cases and error handling

- Out-of-range ids: Test returns off. Set and Clear write no bit (the notifying forms still send their script notice; no shipped call passes such an id). Negative ids from a script are out of range: the bounds test is an unsigned comparison against 743, so a negative id (sign-extended or zero-extended, either way a huge unsigned value) reads off and is never stored (High; proactive (open close-out)).
- Stage rows with flag -1 are skipped.
- Setting a flag that is already on changes nothing. Flag 707 is set twice on indices 1 to 3 and 6 to 8, which has no effect.
- Movie 69 start behavior: start index 8 applies stage 7, which pre-sets both 335 and 336, so movie 69 is blocked from that start. Indices 0 to 7 do not apply stage 7; in the known normal route, pack 1411 later sets 335 after flags 100, 102, 104 and 106 are on, while the only earlier 336 writer is stage 7. Its trigger therefore sees 335 on and 336 off and can play movie 69, which then sets 336. A saved bitmap may begin with other flag values and is outside this clean-start conclusion (Open question 14).
- Start indices outside 0 to 8 are not offered by the chooser and cannot be selected in normal play (Resolved: Open question 13; proactive (open close-out)).
- Act-start numbers other than 1 to 4 set no flag (SPEC-0053 3.7).
- Save slot with a bitmap that has bit 743 set: that bit is not a flag. A load copies the 93 bytes unchanged, so the bit is kept, and no flag read or write can reach it (High). The world reset clears it with the rest.
- Reads of a flag with no writer return its current bit, which is off unless a stage row or a loaded save sets it. The pack 1394 Init consumer of flag 0 is an unconditional test on every entry (no hero-death condition; SPEC-0041, section 1394): clean progression takes the clear branch, which leaves object 9 off, stops effect 3 and sets hero-swap mode 3. No boot routine reads flag 0: every boot-side flag test names a fixed flag other than 0, except the quest-row scan and the item-text lookup, which take the number from their tables (High for the routines). Flags 341, 352, 268, 323, 324 and 182 have no script setter, only stage rows for start indices 1 to 8 (Who writes the flags, item 4); their rows behave as stated there.
- Older saves: a load restores whatever was saved. No migration is applied.
- Quest rows: a row whose start flag is clear is not listed, even when its done flag is clear. A row with a done flag already set is not listed, even when its start flag is set.
- Quest rows with stage 0 are listed in the journal but show no map marker.

## Test vectors

Synthetic, hand-checkable.

1. Start index 3, starting from an all-off bitmap. Stages applied: 0, 1, 2.
   - On: 707, 1, 2, 3, 220, 248, 332.
   - Off: 333, 337, 338.
   - Why: stage rows are applied first, and 707 is set last, after them (index 3 is not index 0). Stage 0 sets 1, 2, 3, 220 and 707. Stage 1 sets 248. Stage 2 sets 332.

2. Start index 8, starting from an all-off bitmap. Stages applied: 0, 1, 2, 7.
   - On: 707, 1, 2, 3, 220, 248, 332, 333, 334, 335, 336.
   - Off: 337, 338.
   - Movie 71 (410A1) condition: 337 is off, so the movie is blocked. Movie 72 (410A2) is blocked because 338 is off.

3. Save copy of flag 707 alone: bitmap byte 88 becomes 0x08 (bit 3). Flag 332 alone: byte 41 becomes 0x10 (bit 4).

3a. Chooser tick with no newly pressed Cross (rising-edge word 0x0000, or 0x0100 for Select alone) on start index 5: no flag changes, no item is added, the chooser stays open. Same tick with the word 0x0040: cue 154 plays, stages 4 and 5 are applied, then 707 is set.

3b. Movie 6 gate: 147 on, 148 off, 220 off, with flag 2 on or off: the call runs. With 220 on: it does not. Movie 61 gate on a first fire with an object, 342 to 344 on, 100 and 345 off: the call runs; with 345 on it does not.

3c. Movie table positions: 16 is ACT1 115A1, 18 is ACT2 200A, 78 is ACT4 416A2, 80 is ACT4 417A2, 85 is ACT4 418A, 89 is ACTINTRO ACT2. Index 92: the play call queues nothing.

4. Test(742) on an all-off bitmap: off. Set(743): no change. Test(743): off.

5. Act start 3 on an all-off bitmap: flag 248 on, nothing else. Act start 1: no flag on.

6. Quest rows A (start 5, done 6) and B (start 6, done 7), synthetic. Start from an all-off bitmap and set flag 5. Row A is listed (start set, done clear). Row B is not listed (start 6 is clear). Then set flag 6. Row A is no longer listed (done set). Row B is listed (start 6 set, done 7 clear).

7. Quest row C with start -1 and done 9, on any bitmap: not listed.

8. Whinny group with three Whinnies counted and two penned: flag 109 is set. With 109 already on, nothing changes. With only two Whinnies counted: no flag is set.

9. Flag glosses (disc check values; read table 1 to check a reader). Flag 107: start "Herding Whinnies" (row 0). Flag 108: done/start "Herding Whinnies" (rows 0 and 1). Flag 110: done "Herding Whinnies" (row 2), start "Talk to Mum" (row 3). Flag 174: done "Chores" (row 40), start "Crokabek Nests" (rows 41 to 46). A flag that is no row's start or done flag gets no gloss.

10. Quest row visibility after clearing a done flag: row 0 (start 107, done 108) is listed with 107 set and 108 clear; setting 108 hides it; clearing 108 while 107 remains set lists it again. Row 50 (start 183, done 185) is listed with 183 set and 185 clear; setting 185 hides it; clearing 185 while 183 remains set lists it again. Pack 909's incomplete-roundup activation clears 107 to 110 together, so rows 0 to 3 are hidden after that reset because their start flags are clear.


11. Spyder Venom: begin with flags 301, 216, 492, 490, 491 and 64 clear. A Gamon interaction in pack 1136 sets 490. In pack 893, with 490 on, 491 and 64 clear, and five item 70 held, the active watcher sets 491. Back in pack 1136, with 301 and 216 still clear and 492 still clear, a Gamon interaction sets 492 and removes five item 70. Row 193 (490/491) and row 194 (491/492) are then hidden by the done-flag rule. The item-source survey finds only direct flag-3 enemy-drop placements for item 70: six records in each of resources 697 and 698 (owned by pack 696), and five in resource 903 (owned by pack 893). The module of pack 696 makes no character-set call, so 697 and 698 are never loaded; in play only resource 903 can drop item 70 (High). Resource 903 is a character set of pack 893, loaded only with 490 on and 491 and 64 off. Its five Poison Spyders, around (423, 67.4, 1112), each drop one vial when killed: exactly the five needed, so all five must be killed (High for the placements; the walk was not played).

12. Bounty Hunt (conditional script path): start with flag 494 on, 495 and 496 off, and enter trigger 4 in pack 893 with AI 39 at 50 hit points, then let its hit points fall to 49 while the hero remains inside. The boss-check path sets 495, deactivates entities 36–38 and displays line 4. Under the journal start/done rule, row 195 (494/495) is hidden and row 196 (495/496) becomes visible. Flag 496 also selects set 0 in pack 1148, but nothing sets it. Flag 494 has no source either (Never-true flags), so from a clean game this state never arises and the Bounty Hunt is unreachable; pack 893 only reads 494 (High).

13. Mote Quest row 197: with flags 423, 48, 47, 506 and 507 clear and eleven distinct items from 160–171 held, Motara's talk in pack 859 sets 506 but leaves 507 clear; row 197 is visible. With the twelfth distinct item held, the next talk sets 507 and loads set 0; row 197 is then hidden by the done-flag rule. If all twelve are held on the first talk, 506 and 507 can both be set during that interaction. This does not establish the complete route to pack 859 or the order in which the items are obtained.

14. Missing Explorer row 198: with flag 56 set, flags 527, 524 and 58 clear, the first talk to Giovanni in pack 842 shows line 115; it would show line 114 with flag 510 set. The row uses start/done flags 509/510, so this confirms a consumer of its done flag but does not complete the row or identify the writer for either flag. Six entities share this talk, but at this stage only entity 29 is present; at the stage of flag 54 it is entity 20 (line 120, or 119 with 510 set), before flag 54 entity 7, and from flag 59 on entity 47 (SPEC-0045, 842). No quest transition is implied.

15. Cynthia's Noil row 212: start with flags 539 and 540 clear. Cinthia's first interaction in pack 758 sets 539, so row 212 (539/540) becomes visible. On a later interaction with 539 set, 540 clear and an active petpet of kind 6, the handler sets 540 and the row is hidden. A wild type-1460 petpet can join as kind 6; this vector does not establish the route or visit order between its placement and pack 758.
16. Poison Seeds rows 220/221 use flags 567/568 and 568/569. Pack 1238 starts a watcher only when flag 50 is set; while 567 is set and 568 clear, it sets 568 once the hero holds at least four item 82. Pack 745 also sets 568 during Init when 567 is set and the hero holds at least four item 82; no clear-568 gate applies there. Its registered Apothecary Fautt interaction does two jobs, chosen by the flags: with 76 set and 567, 568, 569 clear it sets 567 (the start of row 220, and the only writer of 567); with 568 set and 569 clear it sets 569 and removes all item 82. Resolved: both rows work end to end in play. The seeds come from enemy drops: while 567 is set and 568 is clear, pack 1238 (flag 50 set) loads its character set 1, region 1240, whose five Flower Monsters have drop ordinals 0 to 4 naming five flag-3 placements of item 82 (flag 3 is the enemy-drop flag, so the placements need no region-load spawn). The ground route from Brightvale to Bogshot Village runs through pack 1238, and 745 is the apothecary's interior in Bogshot Village. Test vector: 76 set, 567 to 569 clear: talk, 567 set (line 15); kill four of the five Flower Monsters in the Steppe Plateau: 4 item 82, 568 set; talk, 569 set, item 82 removed (line 11) (High; SPEC-0044 pack 745).

17. A Magic Skull rows 191/192: start with 481, 482 and 483 clear and flags 10, 216, 301 and 499 clear (with 216 or 301 on the talk only shows story lines, and with 10 on there is no talk). Mistress Morag's first interaction in pack 1140 sets 481. With 481 set, 482 clear and item 69 held, the pack-1074 watcher sets 482, making row 191 done and row 192 visible. A later eligible interaction with Morag sets 483 and removes one item 69, hiding row 192. The item-source survey found one direct item-69 placement candidate in resource 1076, with placement flag 3; flag-3 placements are enemy drops and do not spawn during region load. Resource 1076 is character set 1 of Haunted Tombs, pack 1074, which that pack loads while 481 is set and 482 is clear (set 0 otherwise), so the skull is in play during exactly this step. It is the drop of the set's single Skeleton Wizard, placed at (595.3, -39.5, 313.9) (High). Her 483 branch does not test 482, but the watcher sets 482 on the next pass after the pickup, so in play 482 comes first.

18. The Lighthouse rows 213/214: start with flags 590, 591, 542, 543 and 544 clear. Entity 2's default conversation in module 772 sets 542, so row 213 (542/543) becomes visible. With 542 set and 543 clear, confirm pressed, an object present, and shot and attack words clear, trigger 1 in module 784 runs its scene and sets 543; row 213 is hidden and row 214 (543/544) becomes visible. A later entity-2 conversation in module 772 sets 544 and hides row 214. This vector describes script conditions; it does not establish travel/revisit order or a guaranteed route between the two modules. Pause (High; replaces an earlier claim of a permanent lock): Isaac's quest talk is suspended while 590 is on and 591 off (he speaks line 9 instead) and while 591 is on and 592 off (line 10), and it resumes afterwards. Flag 591 is set by the first talk to Red Jack in module 784, who is loaded there while 590 is on and 591 off; flag 592 is set by Sir Kaherdin in 772. So setting 590 before collecting Isaac's 400 Neopoints only delays them.

19. Pink Posies rows 222/223: start with flags 578, 579 and 580 clear. Picking up item 83 while module 1238's callback is active sets 579 even though 578 is clear; row 222 is not listed and row 223 (579/580) is listed. In pack 1014 (Nina's shop, entered from 991), with 578 and 579 set and 580 clear, a talk to entity 0 or 2 sets 580 and removes all item 83; row 223 is then hidden. The talk does not test that any posies are held, and its line gives item 152. A direct flag-0 item-83 placement is present in resource 1243, a region of pack 1238, at (2006.4, 198.4, -1308.8), so the posies are picked up in the pack whose callback sets 579 (High). 578 is set by the talk to Josh (entities 1 and 3) in pack 1014 once flag 86 is on.

20. The Arbendus Flower row 161: start with flags 301, 216, 386 and 387 clear and item 2 absent. A talk to Angus in pack 1143 sets 386; row 161 (386/387) becomes visible. With 386 on, 387 off, and item 2 held, a later talk sets 387 and removes one item 2; row 161 is hidden. The flower lies in pack 1184.

21. Missing Kid row 218: with flag 76 on and flags 561/562 clear, an R1 talk in module 722 sets 561 and lists row 218. With 561 on and 562 off, module 732's watcher sets 562 when AI entity 0 is dead; this completes the row. Pack 742 holds a second setter (its entity 6 Giant Slorg dead, with no test of 561), but no route enters that pack, so 562 never comes before 561 in play (High). The kill mark of entity 0, the Giant Slorg of 732, is shared with the first reserved Sludgy of the pack (entity 7; SPEC-0006, Embedded ids that collide). Killing that Sludgy, which a breaking object brings, makes the dead test of entity 0 true and sets 562 with the Slorg alive. If the mark was stored on an earlier visit, the Slorg never appears and 562 comes at the load, once 561 is on (High for the rule, not watched).

22. Angry Mozitos row 204 uses flags 521/522, stage 2, scene 66. Nothing sets 521 or 522 and only the row itself reads them, so row 204 is never listed and there is no pond encounter (High).
23. Motara the Mote-Keeper rows 176 and 177: with flags 423–425 clear, module 786's registered proximity callback sets 423 when flag 76 is set. That exposes row 176 (423/424). Motara's registered callback in pack 859 sets 424 when 423 is set and 424 is clear, completing row 176 and exposing row 177 (424/425). A later eligible module-786 callback sets 425 when 424 is set and 425 is clear, completing row 177.24. World-layout flags (Flags that choose a world layout). Pack 1098 rest prompt with Square newly pressed, flag 29 clear, flag 204 set, and neither earlier case applying: flags 29, 205 and 63 turn on and movie 10 plays; pack 706 then loads with collision and display 2. Pack 752 builder talk with 265 and 266 clear and 76 set: 265 turns on and line 6 shows; the next load of pack 699 sets 266 and uses display 2 (with 220 set and 265 on: collision 2 + 8 = 10). Pack 1148, entity 1, flags 142 on and 143 off, item 38 held: 143, 17 and 2 turn on and item 38 is removed; pack 1066 then loads with collision bit 2 in place of bit 1 (with 414 clear: 6). Pack 1066 entity 17 with 410 on, item 21 held, flag 4 clear: 414 turns on, item 21 is removed and line 27 shows; the next load of 1066 drops bit 4 (word 2 with 17 on). Pack 1184 trigger 7 with 220 on and 277 off: 277 turns on and movie 40 plays; the Update then sets collision 2 and display 2 every tick.
25. Flags that scripts clear (synthetic, from the cases above). (a) Pack 909 activated with 107 and 108 on and 109 and 110 off: all four flags are off after the activation step; with all four on, nothing changes. (b) New game, pack 909: update tick 1 sets 1 and clears 706; the arrival step sets 706 again a few ticks later; a second visit finds 706 on and the arrival step does only its talk-thread start. (c) Pack 934 with 474 on and the three-target game's last target caught: 475, 476 or 477 is set by the time tier and 474 is cleared in the same step; 470 is untouched. (d) Pack 1163 with 25 and 635 forced on and 183 and 185 off (no play reaches this state): the talk sets 183 at once; 20 s after the scene has faded in, 185 is cleared (it was clear, so nothing changes) and 183 stays on.

## Open questions

1. Resolved: the 0x40 bit is Cross in the menu rising-edge word (SPEC-0033). Without it the confirm step only runs the controller check and returns 0, so no game starts that tick; with it the game starts and 707 is always set (High; New game, step 0).
2. Resolved: flag 337 is set (with flag 98) by the six-pedestal puzzle in pack 1382, which plays movie 70 and returns the hero to pack 1411, where movies 71 and 72 lead into the final fight (Who writes the flags, items 3 and 5; SPEC-0058, Open question 1).
3. Resolved (High): variable-argument setters. Every set and clear call that runs resolves to a closed list of flags (Every flag, Survey). The clog counter of pack 1171 sets 162 + n for n = 1 to 5 (163 to 167). A loop of five sets 637 to 641. A table lookup in pack 777, keyed by trigger index 4 to 8, sets 252 to 256 (Who writes the flags, item 3); another table (packs 956 and its unused copy 970) sets 208, 209, 210 and 623 (its fifth record names flag 64 only as an "already done" test: that record has no cage trigger, so nothing is set through it; pack 956 sets 64 by a fixed number in its darkness scene; High), and another sets 669 to 674 (pack 1078's door table). The chase thread of pack 1023 sets 128 + k for waypoint k (128 to 135). The calls whose flag number is not a single constant are the debug helpers' pair (never run in play) and these, which run in play: the table of 777 (252 to 256), the table of 956 and 970 (208 to 210 and 623), the door table of 1078 (669 to 674), 1023 (128 to 135), the two sites of 1171 (163 to 167 and 637 to 641), and calls shared by several branches that each pick a fixed number: 934 (sets one of 471 to 473; clears 470 or 474), 1023's arena rank call (381 to 385), the two Master Torak lesson calls of 1056 (one of 160, 169, 181, 188 and 632 to 635; 173 or 658), 1350 (597 to 600) and the delivery-task call of 1358 (605 to 612). None of them reaches a flag of the never-true list (High). Fixed ids are 703, 579, 402 and 403. A clear helper clears 470 or 474. None of these is 337. The level module of pack 956 (its byte-identical copy under resource 970 is not used in play) sets flag 211 (a fixed id) when flags 208, 209, 210 and 623 are all on, and does nothing if 211 is already on (Medium-High). The four flag ids it tests come from the module's own data table, not from an engine object. Pack 934's own calls name constants (371 to 379 and 470 to 477, two of them through shared calls); none of them sets flag 2 or 337 (High).
4. Resolved: the two range commands that set and clear a range of flags are the dialogue control kinds 0x11 and 0x12 (SPEC-0022). They run when a dialogue line carrying such a code is revealed. On the disc one kind-0x11 code exists (pack 772, sets side-quest flag 416, in a line that is never shown) and no kind-0x12 code exists, so they touch no main-story flag (Who writes the flags, item 2).
5. Resolved: table 12 is the start-point inventory grant, not a flag table. For each stage id that a start index applies, each row (stage, item a of 0 or more, count b above 0) adds b of item a through the normal add-item action; item 135 adds b Neopoints. Start index 0 applies no stages, so a plain new game grants nothing from it (SPEC-0024, Tables 11 and 12). The SPEC-0022 reading of its rows as flag sets does not hold.
6. Resolved: the stage-change routine is the act-start setup behind the script call TriggerActStart, called with 1 to 4 from packs 909, 1174, 1327 and 1428. For other numbers it sets no flag, sets swap mode 2 and heals both heroes (SPEC-0053 3.7).
7. Resolved: stage-table pair entries are set with the plain set, which plays no table 2 stinger, lights no journal icon and posts no flag notification (SPEC-0024, Tables 11 and 12).
8. Resolved: a movie's condition is the AND of the tests on the route to its play call, and an OR across routes; the polarities in the Movie gates table are confirmed for every listed movie, and tests on module words and puzzle state are described in words (High).
9. Resolved: the main-story flags (including 98 and 337) are set by level scripts in code that runs only after a module variable changes (Who writes the flags, item 3); a count that treats module data as constant would miss them. Every main-story flag has a named setter there: 98 and 337 (pack 1382), 366 (pack 1300), 708 to 719 (pack 1381), 694 (pack 1353) and 724 (pack 1398); none of them needs a start-index row. Minigame results have setters too: 478 to 480 (prize wheel of pack 1023), 536 to 538 (prize wheel of pack 758), 475 to 477 (the hiding-place timer result) and 596 are each set by a call with its own constant, and 597 to 600 (the later round flags of the Altador Coliseum challenge) by one call that counts up; each is described in its pack's spec. The flags that are read and stay clear from a clean start are listed under Every flag (the only script writes of 447, 449, 451 and 453 are in one talk routine of pack 777 that nothing calls or registers; High). A reader of such a flag sees it off. Test vector: a prize wheel win streak of five in pack 1023 sets 480; before it the flag reads off. Default if unresolved (rewrite choice): every flag with no setter named here or in Who writes the flags stays clear from a clean start. Also 341, 352, 268, 323, 324 and 182 have no script setter (item 4; the stage table sets them for some start indices). Flag 0's pack 1394 consumer is described in SPEC-0041, section 1394; the boot program has no reader of flag 0 (Edge cases; High). Flags 596 to 600 are the cumulative won-round markers for the Altador Coliseum challenge, whose rounds are fought in pack 1371 (it picks the round from 596 to 599 and sets 595 on a loss); Meridell's arena uses 380 to 385 instead (High). Pack 1350 advances them in order after a round, and setting 600 ends the challenge offer (SPEC-0042, module 1350). The side quests are settled one by one in Side-quest steps, Side-quest flag owners, Never-true flags and Test vectors 11 to 23: the flags, their setters and the item sources are High. Quests that can be done in play need packs that are all reached (SPEC-0006, Reach); the walks between them were not played, and a rewrite needs no rule for them beyond the flag tests and placements given. Rows that nothing can start: 178 to 188, 190, 195, 196, 198, 204, 208 to 211, 215 to 217 and 219. Lady Felina's chain (181 to 188) lacks 447, 449, 451 and 453: one talk routine of pack 777 holds the only writes of all four, and nothing calls or registers it; Matkin's step in 787 would also need 500 Neopoints, which it takes. The Signet Ring chain (215 to 217) lacks its flags and its item too: item 81 has no source, and the pack 722 routine that would set 549 is called by nothing.
10. Resolved for flags 60 and 358's level-module sources: pack 864's Init sets flag 60 when clear, and pack 822's normal exit loads world 60 (pack 864). Pack 1432's Init unconditionally sets flag 358. The Ixi Chieftain reads 358 first as mode 2, then 60 as mode 1 (SPEC-0014); flag 358 is a fight-mode setup value, not a defeat marker. These are separate from the Werelupe King's death-state setter for flag 273. The Plague Serpent's gates and victory flags (263, 75, 50, 70) are now settled from its own module (Boss gates; High, D791). The map for the remaining bosses stays in their own specs; the fixed creature routine described under Who writes the flags (item 1) is the Werelupe King's death state (flag 273).
11. Resolved: acts are given by the main-story quest rows (Act 1 rows 0 to 69, Act 2 rows 70 to 89, Act 3 rows 90 to 119 and 121 to 141, Act 4 rows 120 and 142 to 157); see Act structure and SPEC-0058.
12. Resolved: level-scoped state is separate from this global progress bitmap. Each world has its own 64 level-state flags; SetLevelState and QueryLevelState use indices 0 to 63 and world 0 for the current world (SPEC-0022, Progress flags; SPEC-0030, rows 152–153).
13. Resolved for the shipped user route: an index outside 0 to 8 cannot be selected in normal play. The only page with those nine start-point items is the debug-only chooser, which the front-end never enters; the title's New Game path runs the index-0 setup directly (SPEC-0035, section 5). Resolved (D769, High): an abnormal direct invocation with a value outside 0 to 8 (negative or 9 and above) matches none of the nine cases, so it applies no stage, grants no item, switches no hero and plays no scripted-dialogue step; the common ending still runs (level reset, cue 154, flag 707 set with notification, the start-point load), so it behaves like index 0 except that the two chosen-slot values are not reset and the hero is not switched to Tor. A stage id given to the stage routine directly is compared as a signed 16-bit value, so one outside 0 to 7 matches no row and does nothing.
14. Resolved: Motara the Mote-Keeper rows 176/177 use flags 423/424 and 424/425. The module-786 callback gates the initial 423 and final 425 writes; Motara's pack-859 callback performs the 424 transition. See test vector 23. The flags alone force the visit order: pack 786 (with 76 on), pack 859, pack 786 again (High).
14. Resolved for clean new-game starts and the known normal route: indices 0 to 7 omit stage 7, and pack 1411 later sets 335 after flags 100, 102, 104 and 106 are all on; flag 95 does not gate that setter. Trigger 17 is registered on every load with no flag test; its callback needs 335 on and 336 clear. The known normal route can therefore play movie 69. Index 8 applies stage 7 and pre-sets 336, so movie 69 cannot play from that start. Arbitrary saved flag bitmaps are outside this conclusion (SPEC-0044, trigger 17; SPEC-0058, step 45; R2 stage-table survey).
15. Resolved: archive resource 777 loads in play. It is on the main path (quest rows 91 to 96; flags 252 to 256 are set only there) and is entered by a script load from pack 758, so flag 593 can be set once flag 592 is on (SPEC-0058, Open question 7).
16. Resolved: Flags 592 and 593, the extra term near the callback start. It is the loop over the first slot's character range (each character is held in a still pose); it is not a gate on the callback start. The callback starts when flag 592 is set and flag 593 is clear.
17. Resolved for the setter: Flags 592 and 593. Flag 593 is set by exactly one routine, the five-enemy death callback of resource 777 (AI 6 to 10, the three Thugs and two Rogues of its character set 2). No other module, stage row, dialogue command or boot routine writes it: the only module code that loads 593 for a flag set is that callback, and the library table of 777 (the one computed flag index in the module) holds only flags 252 to 256 (High). That callback's only starter is thread 12, which Init starts unconditionally and which starts it when 592 is set and 593 is clear; every host call of the module is known and no other route exists (High; SPEC-0045, resource 777).
18. Resolved: Flags 592 and 593, once or again. The thread runs once per module load and starts the callback at most once per load.
19. Resolved: Flags 592 and 593, clears. No code clears either flag (every write sets it), and no boot code or stage-table row writes them.
20. Resolved: the flag-593-selected dialogue lines in resources 777, 1017 and 1300 match their saved disc text tables. In 777 they are aftermath reactions: guards praise the heroes (0–2, 14–16), the herald reports victory (29–31), Sir Drysdan reacts to Kaherdin's treachery (106–108), library characters react to the attack and cleanup (127–129, 145–147, 199–201), and Kaherdin admits his attempted takeover (232–234). In 1017 lines 8, 31, 54 and 77 have four Traders Guild speakers reacting to the kingdom's rescue and its trading prospects. In 1300, King Hagen's line 36 celebrates the affair's conclusion and the safety of Faerieland, Meridell and Brightvale. The texts establish aftermath content; they do not establish developer intent or that every line is encountered on every route.
21. Resolved: the quest stage (+0x14) is fixed disc data with no writer by design. It is 0 (no map marker) or 1 + kind (1 for main-story rows, 2 for side-quest rows). On disc 48 rows have stage 0 (43 main, 5 side), 115 main rows have stage 1 and 75 side rows have stage 2. **[High]**
22. Resolved: a quest row is nine 32-bit fields (36 bytes). The fields are row kind (+0x00), start and done flag ids (+0x04 and +0x08), title and objective text offsets (+0x0C and +0x10), stage (+0x14), map coordinates x and y as 32-bit floats (+0x18 and +0x1C), and scene id (+0x20), which indexes area names in table 5 (SPEC-0058). The journal and map readers access these fields at those offsets; see Quest rows.
23. Resolved. The five cleared done-flag ids are 108, 109, 110, 183 and 185, corresponding to quest rows 0, 1, 2, 49 and 50. A row is listed when its start flag is set and its done flag is clear, so clearing a done flag re-lists its row only while the start flag stays set. Pack 909's incomplete-roundup activation clears 107 through 110 together; the related starts are also cleared, so rows 0 to 3 are hidden until their start flags are set again. The clears of 183 and 185 sit in pack 1163's serving scene, which no play reaches, so rows 49 and 50 are never changed by a clear (Flags that scripts clear; High).
24. Resolved (High, no play check): finale reachability. The final-fight world has a volume for trigger index 1 (a cylinder on the arena floor), which the hero's own trigger-hit method fires with a non-null object, so the finale (movie 85) runs when the hero reaches it during the landed window; the epilogue (flag 366, movies 79 and 83) can then follow the finale's return. See SPEC-0054. A play check is still useful.
25. Resolved: trigger-state transitions and the actor pass that fires each main-story trigger are specified in SPEC-0058, Open question 12, with the shared trigger-pass rules in SPEC-0028 and SPEC-0030.
26. Resolved (High for the calls; the landing on the lift and the walk to trigger 1 need a run; default: the goals of SPEC-0058, 563 to 575): pack 1381's two puzzle groups are the station targets (708 to 713) and the blocks pushed onto their pad spots (714 to 719), described in SPEC-0042. No module outside 1381 reads 708 to 719, and the load from 1391 into 1382 tests no flag, so in code the load does not wait on them. In 1391, trigger 1's large rectangle volume is anchored at (-40.77, -229.62, 180.55), with extent lengths 160, 80 and 80; trigger 2's lift volume is a vertical cylinder based at (-0.02, 0.08, 220.55), height 0.5 and radius 20. Both callbacks are registered without flag gates, and trigger 2 animates the module's sole placed object. These records establish no 708–719 code gate. Computed from the ground data and not played: the on-foot doorway through the hub stays shut until the six blocks are placed, and falls from above reach the lift patch without them (SPEC-0058, Open question 1). Pack 1411 names pack 1391 as a streamed neighbor in cells with exit values 1–4. The world swap tests the hero at the same x/z position, with no per-pack coordinate transform, and pack 1391 has no fixed arrival locator or teleport plane. At the seam sample (x=0,z=190), pack 1411's height sample is about y=149.6. That x/z position lies within the long lift's rest height patch in pack 1391 (approximately x=[−39,49], z=[187,275]), which samples about y=0.07 there; trigger 2 lies over the same patch. The common frame locates the target surface, but the roughly 149.5-unit drop, collision opening/order and lift behavior during arrival are unresolved, so no safe landing or route is established. The path from the lift to trigger 1 and any blocker tied to the six block placements remain unproven. The pack has type-5 ground-height and type-11 collision data but no type-21 navmesh; the absence of a navmesh is not itself a reachability result (SPEC-0018).
27. Resolved for the static main-path dependencies (High): pack 1098's entity-49 routine sets flags 180 and 185 together at the Crokabek report; pack 1056's Init then sets the courtyard stage flag 26 when either of them is on (pack 1098 itself never sets 26). Stage 26 is the fire-shield lesson, so the next training phase does not depend on flag 182. Flag 182 has no script setter that runs (only the stage table sets it, for start indices 1 to 3 and 5 to 8); it is the only condition for flag 25, and flag 25 is needed for the lunge-only branch in pack 1056 that sets 635. Pack 1163's guest-serving branch reads 25 and 635 before setting flag 183; 183/185 are the side-quest start/done flags for row 50. Thus the serving branch is cut in a game begun at start index 0 and does not gate the main story. This establishes program dependencies, not intended design or behavior under a modified save/script state (SPEC-0044; SPEC-0045; SPEC-0058).
28. Resolved for script order and static placement (High), and for the reach (Medium-High, computed and not played): the library triggers (indices 4 to 8 of pack 777) are registered on every load with no flag gate. Index 4 (the entry plate, flag 252) fires on contact once per load while 253 is clear, and can fire before movie 35; it then makes trigger index 0 silent, so movie 35 and flag 69 are skipped. Indices 5 to 8 (flags 253 to 256, lines 237 to 240) each need Square and their own flag clear; the code imposes no order among them, but 256 stops the whole routine, and the exit stays shut while 252 is set and any of 253 to 256 is clear. The four trigger boxes sit on similar pedestals on the library floor; index 8's middle pedestal is a low dais, with no object from the library object table on or around it. The one object between the middle and west pedestals is removed by index 6, but the module and trigger data do not gate index 8 on flags 253 to 255. The bookcases force the order: the pedestal tops are 20 above the floor, and each book's slide brings the bookcases that lead to the next one, so index 8 can be reached only after index 7 (SPEC-0058, goals 309 to 313; SPEC-0045, 777). If index 8 could be used while flags 253 to 255 are clear, 256 would disable the other books and the exit would stay shut for good. A build that leaves out the bookcases' solid sides or their moves creates that dead end; the original does not have it in play.
29. Resolved (High): the additional indirect method-table hook never runs in play. It is the first of six small routines stored one after another in boot data. No jump, call, address pair or data word anywhere in the program refers to any of the six or to the start of their table. The one indexed lookup into the neighbouring table reads only entries 1 to 39 of the table that follows them, so it cannot reach them. Flag 273 is therefore first set only by the Werelupe King's death state (SPEC-0019) or the stage table; the one level-script write of it (pack 1246, trigger 0) runs only after it is already on. Test vector: none observable; the setter's other callers are listed under Who writes the flags.
30. Resolved (High): the group counts the per-member mark used by the Whinny Penned mode (SPEC-0029, Behavior 5). The count restarts each frame and writes only when the third member has been counted, so two pen transitions in one frame raise the penned number by two at once and the flag in between is skipped (Who writes the flags, item 6).

11. Resolved (High for the flag logic and the order; the route needs no play check beyond walking the doors): Worried Sister rows 174 and 175. With flags 419, 420 and 421 clear, the talk with Mistress Marion (module 783 entity 0, the house in Brightvale Village) sets 419, so row 174 (map scene 61, Bogshot Village) is listed; she is the only place that can set 419. The talk with Primrose (module 750 entity 2, Bogshot Village) sets 420 only when 419 is on and 420 is clear, hiding row 174 and listing row 175 (map scene 15, Brightvale Village); with 419 clear she changes no flag and shows one of her ordinary lines (39 when flag 76 is set, otherwise 42). A further talk with Marion while 420 is on sets 421 and hides row 175; with 419 on and 420 clear she repeats her waiting line and changes nothing. Both callbacks are registered by their module's Init and run, so the only possible order is Marion, then Primrose, then Marion. Test vector: all three clear: Primrose first, no change; Marion, 419 on (row 174 listed); Primrose, 420 on (row 174 hidden, row 175 listed); Marion, 421 on (row 175 hidden). A second Primrose talk with 420 on sets nothing.
31. Resolved: Kreludan Sword rows 168 and 169: with 405 on and 406 off, row 168 is listed. Pack 906’s region run contains a direct flag-0 item-24 (Kreludan Metal) placement in resource 907, so loading that region spawns the item; pack 906’s pickup callback sets 406 when item 24 is picked up, hiding row 168 and listing row 169 while 407 is clear. In pack 748, its item-check routine consumes item 24 and sets 407 when 405 is on; this hides row 169. The metal lies at (269.1, 38.9, 731.8) and no further script condition guards it (High; the walk was not played).
32. Resolved: the side-quest flags that earlier text left unplaced (392, 485 to 488, 496, 499, 501 to 504, 529 to 532, 578, 579, 594, 603, 670, 672, 688 to 691, 699, 721 and 723) are set out in Side-quest flag owners and Never-true flags. The count of flags that are read and never written is 27, because 670 is set by the Oubliette lever (pack 1078). Pink Posies' start flag 578 is set by Josh's talk in pack 1014 once flag 86 is on. High.
33. Resolved: bit 58 of the music selectors (SPEC-0009, selector 4) is set by the exit cutscene of pack 864 (the Cogham mines) after the Ixi Chieftain fight: script trigger 22 fires with the hero inside and flag 293 on, and sets 58 together with 288 to 292 before loading pack 822. Stage rows of stages 2 and 6 also set it, so start indices 3, 7 and 8 begin with it on. No dialogue code, boot writer or computed site sets it. High.
34. Resolved (R-0148; High for the script, Medium-High for the design reading): the three class-17 placements of pack 1139 (Gil the Fence, Drool, Lump) play no part in the flags of the thieves' scene. Flag 678 is set by entity 0 only; the three are idle talkers (default mode 0, so they never notice the hero) and no flag is written by their talks. They read flags 305 and 319 only, to pick a line group. They are not fought in the story. Details: SPEC-0058, Edge cases (thieves' crew in 1139).
35. Resolved: **Award argument of the stage setter.** The stage routine gives table 12 items only when its second (award) argument is nonzero. It has two callers, the start-point chooser path of the new-game screen and dialogue command kind 0x19, and both pass 1, so items are always given. (High)
