# SPEC-0025: Save game

- Answers: D1078; D1069; D1059; D473; D492, R-0019 (point 5 answered here; point 4 answered in SPEC-0035: vector A has w = 1 and B has w = 0); proactive (starting equipment); proactive (UI pass: save and load screens as the player sees them); proactive (open close-out); proactive (open question sweep, menus and HUD); proactive (open question sweep, round 10); proactive (camera and ground re-check 2026-11-29); game-code check 2026-11-29 (slot map and petpet offset note); D276 (card layer, name text and table re-check); D298 (loading steps, hero maxima, new game and reset, save points, request validator, diagnostic lines, count table, Mote slots, kill bits), D377, D381, D390, D402, D656, D666, D771, D781, D813 (R-0375), D942, D979, D987, D997
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: per section. Slot size, file size, progress-flag placement, options copy, slot index rule and save-start rule: High to Medium-High. World key tables (values and stride): High (from the boot program's data). Slot field map: High for offsets, sizes and owners of every byte, and High for the meanings unless a row says otherwise; hero vectors A (position) and B (facing): High. Treasure sets, once-per-area sets, per-world tables, item lists and the cloak flags, luck, swap mode, equipment words and hero status words: High. World entered after a load: High. Stat-up reset of the new game: High. Date text order: High (D666). Count table meaning: High (Open question 88 resolved). Load order: High. Validity rules (no checksum, empty marker, lookup misses): High. Hero maxima and restore: High (Open question 66 resolved). Status timers: High for the saved form and the restore (whole seconds, truncated, through the hero's status-apply method). Options: toggles, volumes and the sound-group mapping High (D666). Card jobs as the player sees them (boot check, save scan with the format offer, save write with the overwrite prompt, card gone, load scan, quit confirm), the message records each job shows and their Circle and Triangle answers: High. Busy-box minimum of 123 passes: High (D666). Card result rules (directory check and the two write requests): High; the unformatted card: High (the save scan offers a format, the load scan reports no save data; Open question 21 resolved). Top-level card request entry, the read-file job (13 states), the card query and card check jobs and the two support-file writes: High. Save job dispatcher (step records, the index rule and the kinds 0 to 8): High. Create-directory, write and delete jobs, their checks and the dispatcher end and failure rules: High. Delete job: High. Event codes: High for the one 24-code set, its names and its numbering; the -4 handling across the jobs: High (Open question 49, D781). Save-slot writer, per-slot form (slot index k below 4, 0x3100 bytes): High. Present flag and its agreement with the empty marker: High (Open question 57 resolved). Writer capacity groups: High (Open question 58 resolved). Request validator (codes 0 to 11, formerly called the save-slot planner): High. Save screen opener: High (a save point opens it by a direct screen set; Open question 65 resolved). Save screen stages, including the return to stage 0 on a nonzero card state word: High for the flow and High that 0 means "saved or cancel confirmed". Save and load timing (the write job asks before writing; a busy text stays up at least 123 passes; otherwise no fixed pass count): High. Restart point and the end-of-pass apply: High for the stores and the timing; Medium-Low for the camera placement. Save points (records, nearest-point selection, glow, sound including what the hum sounds like, prompt, Square opening, restart point): High; what the glow looks like: Medium (a visual question owned by SPEC-0034). Mote glow models and tints on load: High (D666). Name-field header block of the card save-description file and the icon file: High (D666). Session snapshot and pending flag: High. Engine block as the movie played words, and the white screen and fade-in on load: High. Options apply after a load: High.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (correction pass) Item lists, Loading steps 5 and 9, What is not saved, test vector 11a: a cloak worn by Tor comes off when the game is loaded with Tor selected; a load closes gaps in the item lists, puts the weapon away and lowers the shield; the quick-item marker is untouched by a load and by a new game; an interior in memory at the load is released by the posted transition load without writing its kill block. All were missing or stated otherwise.
- (correction pass) What is not saved, and what a load resets: added the complete three-part list (saved, kept until the area unloads, never kept), what stays in memory when the transition key is empty, and the important item dropped in an interior at the load. The list was scattered over several specs.
- (correction pass) What is not saved: the important item left in an interior at a load is now stated with its exact moment, the second give of an item that had already run out, what can and cannot be doubled, the empty transition key, and quit or Continue. Only the order was stated before.
- (correction pass) Swap to T after a load: at the end of the first pass whose ground search finds it, not on the next frame.
- (correction pass) Status restore: a saved 0 sets the timer to 0 for statuses 8, 9 and 10 too (it was said to leave them at -1), matching SPEC-0036; edge case and test vector updated.
- (correction pass) Item lists: the Act 3 stash merge was said to fill only empty party entries; general, quest and charm items are added through the normal add (counts stack), only the equipment lists fill empty entries.
- (correction pass) Options block: the apply rule also runs while a Controls page invert row is focused, so a fresh boot reaches gains 0.75 that way too.
- (correction pass) Validity rules: the list of load range checks now includes the clamp of current health and magic to the maxima. Options block: the stale "two open questions" line replaced by the resolved answer (empty slot options are zero).
- (correction pass) Petpet restore: there is no separate pet pending-load flag; the apply flag drives both the hero placement and the pet restore (Petpet fields, Loading step 6).
- (correction pass) Petpet test vector: it said nothing is written at 0x10C; that offset is word 31 of the movie played words and is written by every save.
- (correction pass) What a load resets: the item/effect entry was wrong (it is four held-item model slots, 17 attack and effect objects and two effect pools) and the zeroing of the level-script blackboard was missing. Loading step 17 now says what the last call does (places the hero and pet at the still-current world's spawn vector, then resets the camera).
- (correction pass) Pending flag: the teardown that clears it is also reached from the end of the end-game credits.
- (correction pass) Save failure vector: the card state word after a failed save is 1, not 2.
- (correction pass) Empty and damaged slots: only key A = -1 hides a slot from the load picker; another negative key A is offered and loads, only skipping the transition-world load.
- (correction pass) Open question 30: 0x10C was said to be neither read nor written; it is word 31 of the movie played words and every save and load copies it.
- (correction pass) Test vector for the write job: only a change-of-folder result of -4 raises event 0x11; a write-call result of -4 raises no event of its own (the dispatcher adds 0x16), as the shared-rules table already says.
- (correction pass) New game and reset: the stage events of indices 1, 4 and 5 call the hero-switch routine (a swap request to hero 1 for index 1, to hero 0 for indices 4 and 5, and to hero 0 for index 0), not a world-change routine. The title screen's start press also sets the hero swap mode to 0 (Tor only), which the start-point picker's index 0 does not. The world reset also sets both heroes' action state to 1 and their cached outfit index to -1, empties the live collected-treasure and held-map flags, drops the petpet and resets the movie manager, camera play state, projectile pools, attack objects and effect pools.
- (correction pass) What a load resets: added the movie manager (queue and return words; the 92 played words are then copied from the slot) and the game-flow timer pair with the game-flow flag set to 1.
- (correction pass) Request validator: replaced the loose list of error kinds with the exact meaning of codes 0 to 11 (empty target word, missing data record, missing token word, empty folder or file name, empty token name, repeated data record on a create-folder step, wrong icon-step count of 1 to 3, token name differing from the folder name, format not first, step after a format not a matching create-folder step, new-card check not alone, new-card check in a synchronous request). The earlier wording "a folder is used before the request creates it" was wrong for code 5.
- (correction pass) Diagnostic lines: the draft listed only six cases. The card jobs also log a finished format, a file read and a file written (each with port, slot, names and byte count), a folder created and a file deleted; the load and save callbacks log loaded, no data, saved and save failed; the text converter logs a bad character code.
- (correction pass) Save points step 3: added that the save-point cue's emitter is not the save point (plain cue with no emitter except pack 1080, where it is silent), matching SPEC-0031.
- (correction pass) Hero maxima and restore: the load's maximum and current-value setters re-arm the HUD bar timer (they are not without effect); the below-start fallback range is X 1 to 125 (health) and Y 1 to 75 (magic), not X 1 to 149.
- (correction pass) Name text: only the card header title uses glyph codes (the slot location name is plain text); the two-byte to ASCII ranges each include one more value (0x59, 0x7A, 0x9B) and the whole-string two-byte routine is never called.
- (correction pass) Saving: the rebuild list now also names the movie played words, the active hero index, luck, maxima, current health and magic, the hero status words and the item-obtained count table, and gives the order in which the writer fills the slot (present flag first, options block and date text last, guard byte set to 0). Checked against the writer and the loader; no value or offset changed.
- (correction pass) Second pass over the slot layout, container offsets, hero maxima, empty-slot template, new-game reset sizes and world-key lookups; no statement needed a change.
- (correction pass) Status timers: the source of the 1/60 scale is now stated (the tick-length word is set once at start-up as 1.0 divided by the first rate-table entry, 60.0; the table row and column picked are both 0). The save writer writes the tick count multiplied by that word, and 0.0 when the count is not above 0.
- (correction pass) Petpet fields: added the restore consumer (the pending type is acted on once at the end of the world-load pass, only when the apply flag is set; 0 or more activates that type, negative removes the petpet; on pet load the times are copied from the pending words, the pending type goes back to -1, the pending words are cleared, and the pet is placed 7 units ahead of the hero) and what is written for T and F with no petpet (0) or with T below 1 (live values). Card save header: the title field is 68 bytes, so at most 34 two-byte codes with the terminator, not 68 codes.
- (correction pass) Card request entry: the request is a 136-byte block (step count, eight step records, callback); the entry empties the event set and runs the validator; mode 0 runs the whole job inside the call (every player-visible job); a query is flagged before any job whose first step is not a query or card check.
- (correction pass) Transfer sub-machines: they are the two support-file writes of the create-folder job (icon.sys, then a file named like the folder holding 100 zero bytes). The built-in file is always written, not an unused fallback, so a new save folder holds four files.
- (correction pass) Card operation state machine: it is the read-file job of the save and load scans (player-visible), not a dormant path; state checks, polls and the close quirk restated; card query and card check jobs added; event code rows added for read, write (unformatted) and format.
- (correction pass) Card results item 4, query failure, test vectors for read, delete and create, and open questions 23, 41, 44, 46, 52 and 61 corrected to match.
- (correction pass) Options block and open question 73: the unlabelled +0x10 toggle acts on a new press of Left or Right, not while held.
- (correction pass) Card results item 3: the values 0x88 and 0x110 are not transfer block sizes. Every card request is a 136-byte block; folder present uses a one-step save request and folder missing a three-step request (create folder, icon file, save). Edge case, test vector and open questions 24 and 38 corrected.
- (correction pass) Placement camera: the side axis normalise(up x facing) is the screen-left row, not a "right axis".
- (correction pass) Card results item 2: the slot-rebuilding secondary save path, on an unformatted card, issues the four-step request (format, create folder, write icon file, write save file), not the one-step format request. Shared rules, Waiting: in synchronous mode (mode word 0, used by every player-visible job) a "still running" answer from the wait step fails the job at once with no event, as does "no call pending". Save and load screens: card boxes are drawn at translucency 0x80 of 0xFF; an empty picker row has a blank date line and row type 7.
- (correction pass) Loading, step 12: the reset of the cached outfit index to -1 happens after the current health and magic are restored and before the equipment words are passed, not with the maxima. Field map, item lists, template, options apply, name text and growth-word rows were re-checked and left unchanged.
- (correction pass) Options block: vibration word gates all controller rumble every pass (0 stops, nonzero enables; also silenced in game state 9); the two unlabelled option words are read only by the slot save and affect nothing in play. Byte order raised to High (boot program header declares little-endian). Name conversion: no failure path or fallback string exists; bytes outside 0x20 to 0x7E map to code 0 and end the title. Mote words on load: slot 0 resets the armour panel timer, slot 1 and 2 show the alternate and default panels, and for Tor slots 1 and 2 start a cosmetic Mote glow effect (coloured by Mote number, cleared by a negative value).
- (correction pass) Mote glow on load: model key is the equipped item id plus 201 in the shared effect model table, tint is a per-Mote-number colour table (pairs red, blue, green, cyan, magenta, yellow, then grey and white) with alpha 0x40; both heroes' setters and the selected hero must be Tor. Raised to High.
- (correction pass) Save-point cue 0xA8 audible effect: a flat, centred, looping two-voice hum at full cue volume inside 15 units, no distance fade; silent in pack 1080. Raised from Low.
- (correction pass) Kill memory byte 32 (per-world table T2): resolved, only moved by the block copies, always 0 in a game-made save.
- (correction pass) Date text field order raised to High; count table meaning raised to High; options volume labels and sound-group mapping raised to High; Invert Left-Right row identified.
- (correction pass) Card message text variable 1 (free space needed) is 106 KB, with the arithmetic; icon file is resource 491 with fixed size 49,858; icon.sys colour, light and alpha fields and the title line-break (26) added to the card save header table; nothing in the game reads icon.sys back.
- (correction pass) Session snapshot buffer is a fixed data-memory area set by the title screen's first pass, not allocated by the card state; a failed or cancelled write leaves a snapshot that Continue later uses.
- (correction pass) Save-point prompt gate stated exactly (in-play menu words clear, game-state code below 1); keyed record search compare is the standard bounded text compare; picker pad bits and busy-box pass counts raised to High; restart-point writers list extended.
- (correction pass) Save and load rows: heights raised to High (four rows of 79 pixels from y 77, filled or empty).
- (correction pass) The value -4 has exactly six single-out sites among the card jobs, listed; the read job, create, delete and write results are confirmed (High). The wait step fails a job on "still running" only in synchronous mode (confirmed). The save writer's per-slot form rebuilds the in-memory array only and the card write always sends the whole 0xC400 bytes. The save scan does not check the read, the load scan does (confirmed). Request validator error 11 is raised for an asynchronous request (the old text said synchronous); the validator also fills the three icon slots of the folder record. The dispatcher inserts a fresh card query when the next step's port, slot or data record differs, and before the first step unless it is a query or card check.
- (correction pass) A save from inside an interior would apply the saved position in the exterior; play never makes one.
- (correction pass) Status timers: the save writes 0.0 for every status that is inactive or run out; it never writes a negative status time (the earlier minus one sixtieth value was wrong). Edge case, test vectors and open question 71 updated.
- (correction pass) World keys: a forward-lookup miss or an empty world buffer is saved as -1 (0xFFFFFFFF), not 0x0000FFFF; such a key A reads as an empty slot. Present flag, validity rules, saving step 3, lookups, edge case, test vectors and open questions 8 and 57 updated.
- (correction pass) Loading: added the hero reset that ends every load (living heroes to state 1, a hero at 0 health gets the default death, selected hero to state 59); Cross on the load picker with cursor 4 applies no slot but still starts play at the default start world; the load picker still reads Cross on the pass that finds the card removed. Open questions 18 and 90 resolved.
- (correction pass) Save write job: the generic write-failed box (record 6) has no card watch; only the insufficient-space box (record 3) does. Edge case and card test 5 corrected.
- (correction pass) Treasure sets: the dig-site switch on load runs only when the current world has a switch-group table; the other world is searched only after it.
- (correction pass) Save and load screens: the load screen draws the same Select and Back hint line as the save screen while its four rows show; the text said it had none.
- (correction pass) Loading, steps 4 and 5: the two buffers get their new area and are unloaded at once before the loads are posted; the world key lookup uses the low 16 bits.
- (correction pass) Loading, step 18: the on-screen script counter is hidden at the end of the hero reset.
- (correction pass) Card operation state machine and Shared rules: the format job is described in full, with its exception to the general waiting rule.
- (correction pass) Save job dispatcher: start-up order of the card layer added (up to 100 tries for the card service, failure ignored, then slots, requests and icon load).
- (correction pass) The world entered after a load, the load screen timing and the loss of unstored kills are High. Roberta's fallback maxima use Tor's saved words only up to Roberta's own cap.
- (correction pass) The icon names of the card header, the create, delete and write jobs, the count table and the shortest busy time are High, and the card load step is never run.
- (correction pass) The second (unused) save routine always refreshes slot 0 and asks no question; High.
- (correction pass) Restart point: the list of writers now names all ten and points to SPEC-0055. Name conversion, item container act link, Golden Negg reset, slot writer and request validator are High.

## Summary

The game keeps four save slots. Each slot is 0x3100 (12,544) bytes, and the whole save image is 0xC400 (50,176) bytes. Saving is a manual action from the front-end save screen only: the game has no autosave and no automatic checkpoint save. The save screen is opened at save points: within 5 units of a save point in normal play the "Save Game" prompt shows, and a Square press records the hero's restart point and opens the screen (Behavior, "Save points"). A save starts only when the player confirms a slot there; the game then asks whether to overwrite (a filled slot) or whether to save (an empty slot) before it writes, and it never shows a success message. Loading is a separate front-end action. Confirming a slot in the save or the load picker also keeps a copy of that slot in memory, which the game-over Continue re-applies (SPEC-0055).

Each slot holds a location name and date text, the saved world ids of the worlds in the transition, exterior and interior buffers, a progress-flag bitmap, two item containers with fixed kind capacities (the party inventory and the stash), the party and stash Neopoints, luck, a block for each of the two playable heroes (current and maximum health and magic, status timers, poison and fire words, equipment Mote words), a 191-byte per-item collected count table, a 32-byte options block, the 92 movie "played" words, the hero swap mode, the Tattered Cloak flags, five once-per-area item sets, the collected-treasure and held-map sets, and two 193-entry per-world tables. The first per-world table holds each world's broken-breakable bits and the second its 256-bit kill memory, so broken breakables and killed characters stay that way across a save and load. The original has no checksum. Its validity checks are the empty marker, the slot index, the file size and the table lookups.

The clean side writes its own save file of the same 0xC400-byte layout to the user data folder. It does not write to any memory-card location. The original memory-card names and card result rules are given in this spec only so that an optional import feature can read an original card's save, and so that card-based behaviour can match the original. The clean side's own file needs none of the card blocks.

Every byte of the slot has an owner and a meaning in the field map under Layout. Only 66 bytes are touched by neither the save nor the load (0x08D to 0x08F, 0x307A to 0x307B, 0x3083 and 0x30C4 to 0x30FF). A clean implementation stores and returns those unchanged.

## Where it lives on the disc

- No save data is on the disc. Saves are created at run time, so the layout cannot be confirmed against disc bytes. The clean side writes its own file (see Summary).
- Data the clean side must read from the disc at runtime, from the boot program's data (virtual addresses, SPEC-0001 fingerprint):
  - World key table, part 1: 193 entries of 32-bit signed integers at virtual address 0x31EFA8. Each is a world key (16-bit game key; values seen 678 to 1433).
  - World key table, part 2: 193 entries of 32-bit values at virtual address 0x31F2B0, spaced 4 bytes apart. The upper 16 bits of every entry are zero, so each entry is an unsigned saved world id (0 to 11070). Entry i of part 2 is the saved world id for the key in entry i of part 1.
  - Read both parts as parallel arrays in order. Do not copy the arrays into the clean code.
  - World index: the position of a world's key in part 1 (0 to 192), found as the reverse lookup of the forward lookup of the key. Each world gets its index from its key when it is entered. The two per-world tables and the five once-per-area sets are indexed by it (High).
  - In the boot program's data, the 193 saved ids are all distinct. Exactly one id is zero (key 678, entry 0). 97 ids are at most 1326; the other 96 run up to 11070. Two world keys appear twice in part 1: key 1391 (entries 166 and 167, ids 10024 and 10025) and key 1414 (entries 179 and 180, ids 10045 and 10046). The start keys 691 and 909 map to ids 11 and 602.
  - Glyph tables for name text (see Layout, "Name text and glyph codes"): a run of 33 four-byte entries at virtual address 0x2ECD58 followed by a zero entry, and three base entries followed by a zero entry at virtual address 0x2ECDE0. The clean side needs them only if it implements the card name fields (the import feature). Read them at runtime; do not copy them.
  - Growth words (read on load; see SPEC-0036, Hero growth): twelve signed 32-bit words at virtual addresses 0x319BC0 to 0x319BEC, in three rows of four. Row 1: start values 150 (Tor health), 120 (Roberta health), 90 (Tor magic) and 150 (Roberta magic). Row 2: per-band gains 25 (Tor health), 20 (Roberta health), 15 (Tor magic) and 25 (Roberta magic). Row 3: caps 500 (Tor health), 400 (Roberta health), 300 (Tor magic) and 500 (Roberta magic). The reference and step of Roberta's banded fallback (Hero maxima and restore) are not fixed constants: they are Tor's start and gain words, 0x319BC0 (150) and 0x319BD0 (25) for health, 0x319BC8 (90) and 0x319BD8 (15) for magic. These words are also the heal tables of SPEC-0021, so the two specs share them. Read them at runtime; do not copy them.
  - Card-operation state words (run-time state of the card layer, not save data; for reference only, see Open question 22): the stage word at virtual address 0x2DD3E4, the request words at 0x2DD3E8 to 0x2DD3FC, the active word at 0x2DD400 and the clear-only word at 0x2DD404 are all zero in the boot program's data. The mode word at 0x2DD408 is 1 in the boot program's data. The clean side must not read these; they are listed so the open questions can be confirmed against the disc.
- Original memory-card names (for the import feature only; the clean side never uses these for its own file):
  - Card directory: `BASCUS-97367-0`, the product code `BASCUS-97367` followed directly by the suffix `-0`, with nothing between them. The card side builds the name by joining the two strings (High; Open question 13 resolved).
  - Save file inside it: `savegame.01`, 0xC400 bytes. This is the only save file name the card layer uses. The card layer names no other save, bonus, link, online or tie-in file: the boot program holds exactly two data records of file names for the card, the save file and the icon file, besides the support-file names used at folder creation (High; D666).
  - Icon file: `icon1.ico`. Card metadata file `icon.sys` carries the title "Neopets: The Darkest Faerie". The icon file's contents are GAMEFILE resource 491 (the contents are not described here), written with a fixed size of 49,858 bytes. The `icon.sys` colour, light and alpha values come from the boot program's data at data addresses 0x2DD330 (four background colours), 0x2DD370 (light directions), 0x2DD3A0 (light colours), 0x2DD3D0 (ambient) and 0x2DD3E0 (background alpha); their values are listed under Card save header (D666; High).
  - A fourth file in a new save folder has the folder's own name, `BASCUS-97367-0`, and holds 100 zero bytes (Create directory job). It carries no save data.
  - These strings exist in the boot program's data at virtual addresses 0x3163A0 (product code), 0x316378 (suffix), 0x316390 (save file name), 0x316380 (icon name).
- Card message text: the player-facing memory-card messages are text records in GAMEFILE resource 533 (see Behavior, "Card message records"). The record a card box shows is taken from design table 9 (SPEC-0024; 27 records of 16 bytes, the system message boxes), which the text-database loader fills from resource 533 at start-up. Data address 0x43C468 holds a pointer to that table's descriptor (a header pointer and a record base). The pointer lies outside the file image, so the clean side builds the table from resource 533 itself (High for the source and for which job shows which record). An index i is valid when 0 ≤ i < the record count in the table header, and record i starts at the record base + 16 × i.
- Busy-box hold time: the float word at data address 0x2DD410 holds 2.0 (seconds). A busy card box holds for trunc(2.0 x 60) = 120 passes after its first 3 (Behavior, "Card message records"; High).
- Card-layer event names: a table of 24 text pointers at data address 0x2ECCF8 names the 24 event codes of the card layer, one per code in code order (Behavior, "Event codes"). The names are developer text and are never shown on screen (High).
- Save-point hint text: GAMEFILE resources 678, 686 and 691 (the Act 1 chores area) carry the hint text about save points (see Behavior, "Save points").
- Save points: kind-4 records of each world pack's own embedded character region (chunk type 32; record layout in SPEC-0006). On disc there are 88 of them in 60 world packs, 1 to 4 per pack, all with flag word 0 (High). The save-point constants (225.0, 25.0 and 2.5e9) are fixed constants of the boot program, not data words (High).

## Layout

### File and slots

| Item | Value | Confidence |
| --- | --- | --- |
| File size | 0xC400 (50,176) bytes | High |
| Slots | 4, stored one after another | High |
| Slot k starts at | k x 0x3100 (slot 0 at 0, slot 1 at 0x3100, slot 2 at 0x6200, slot 3 at 0x9300) | High |
| Slot size | 0x3100 (12,544) bytes | High |
| Valid slot index | 0 to 3. An index of 4 or more has no slot (see "Slot index"). | High |
| Byte order | little-endian for all multi-byte fields | High (the boot program's header declares little-endian data, 32-bit, MIPS; every multi-byte field is a plain little-endian word or float; D656) |

### Slot field map (one slot, 0x3100 bytes)

Offsets are slot-relative. Sizes are in bytes. Hero index h is 0 for Tor and 1 for Roberta (SPEC-0036). "World index" is the key-table position of a world (Where it lives on the disc). Neither item container belongs to one hero: container A is the party inventory and container B the stash (Item lists). The spec named in a row owns the live state; this spec owns the slot layout of all of them.

| Offset | Size | Type | Meaning | Confidence |
| --- | ---: | --- | --- | --- |
| 0x000 | 16 | 4 x f32 | Hero vector A: the active hero's position (the position quad of its movement component, the sub-object at hero +0x16C, block +0x50). On load it becomes the hero's restart position at the end-of-pass apply (Behavior, "Restart point and the end-of-pass apply") | High |
| 0x010 | 16 | 4 x f32 | Hero vector B: the active hero's facing (the direction quad of the same movement component, block +0x2B0). On load it becomes the hero's restart facing | High |
| 0x020 | 4 | u32 | Active hero index (0 or 1), from the active hero's index word. On load, after the hero restore, the active hero is switched to it when it differs (SPEC-0053) | High |
| 0x024 | 4 | s32 | Key A: saved id of the world in the transition buffer (T). -1 (0xFFFFFFFF) = empty slot. On load it is posted into T, not as the current world (SPEC-0026) | High |
| 0x028 | 4 | s32 | Key B: saved id of the world in the exterior buffer (E). On load it is posted into E as the current world | High (see World keys) |
| 0x02C | 4 | s32 | Key C: saved id of the world in the interior buffer (I). Written, never read | High |
| 0x030 | 93 | bytes | Progress flags. Flag n is bit (n AND 7) of byte (n shifted right by 3). Flags 0 to 742 are valid | High |
| 0x08D | 3 | - | Not written, not read | High |
| 0x090 | 368 | 92 x u32 | Engine block: the movie "played" words. Word i (at 0x090 + 4i) belongs to movie-table index i; 1 = that movie has played, 0 = not yet. Read by HasMoviePlayed (SPEC-0030). Copied from the movie object on save and back on load | High |
| 0x200 | 4 | u32 | Party Neopoints wallet (container A +0x14; SPEC-0021, SPEC-0050) | High |
| 0x204 | 4 | u32 | Stash Neopoints (container B +0x14): the wallet that the Act 2 start moves into the stash (Item lists) | High |
| 0x208 | 4 | u32 | Luck, 0 to 24 (hero +0x15EC; SPEC-0021). Saved from Tor; both heroes always hold the same value. On load each hero's luck is set to 0, then this value is added with the clamp 0 to 24 (Loading, step 12d) | High |
| 0x20C | 4 | u32 | Tor maximum health (+0x158). Restored by maxima rule 1 | High |
| 0x210 | 4 | u32 | Tor maximum magic (+0x160). Restored by maxima rule 2 | High |
| 0x214 | 4 | s32 | Pet type id (SPEC-0047). -1 (0xFFFFFFFF) = no pet: written when there is no live petpet or its remaining time is below 1, and also the empty-slot value. On load a type of -1 removes any petpet at scene start | High |
| 0x218 | 4 | s32 | Petpet remaining time T (pet +0xE34). Restored into the pending remaining time on load | High |
| 0x21C | 4 | s32 | Petpet full time F (pet +0xE38). Restored into the pending full time on load | High |
| 0x220 | 160 | 20 x pair | Container A (party inventory), kind 0: the item grid (capacity 20) | High |
| 0x2C0 | 480 | 60 x pair | Container A, kind 7: quest items (capacity 60) | High |
| 0x4A0 | 112 | 14 x pair | Container A, kind 8: charms (capacity 14) | High |
| 0x510 | 16 | 2 x pair | Container A, kind 1: weapon family (capacity 2) | High |
| 0x520 | 16 | 2 x pair | Container A tail: the kind-5 (body outfit) entry of hero 0, then of hero 1. While a hero wears the Tattered Cloak, the outfit the cloak replaced | High |
| 0x530 | 16 | 2 x pair | Container A, kind 2: shield family (capacity 2) | High |
| 0x540 | 160 | 20 x pair | Container B (stash), kind 0 | High |
| 0x5E0 | 480 | 60 x pair | Container B, kind 7 | High |
| 0x7C0 | 112 | 14 x pair | Container B, kind 8 | High |
| 0x830 | 16 | 2 x pair | Container B, kind 1 | High |
| 0x840 | 16 | 2 x pair | Container B tail: body outfit entry of hero 0, then hero 1 (same rule as 0x520) | High |
| 0x850 | 16 | 2 x pair | Container B, kind 2 | High |
| 0x860 | 8 | 2 x u32 | Current health, hero 0 then hero 1 (+0x154 of each hero). Restored after the maximum is set, clamped to it | High |
| 0x868 | 8 | 2 x u32 | Current magic, hero 0 then hero 1 (+0x15C of each hero). Restored like 0x860 | High |
| 0x870 | 56 | 14 x f32 | Hero 0 status timers, in seconds (live ticks x 1/60). Status index 0 to 13 (see Status timers) | High |
| 0x8A8 | 56 | 14 x f32 | Hero 1 status timers | High |
| 0x8E0 | 8 | 2 x s32 | Fire amount word, hero 0 then hero 1 (hero +0x14DC; SPEC-0036). Always -1 for heroes (Hero status words) | High |
| 0x8E8 | 8 | 2 x s32 | Fire period word (hero +0x14E0) | High |
| 0x8F0 | 8 | 2 x s32 | Poison amount word (hero +0x14D4) | High |
| 0x8F8 | 8 | 2 x s32 | Poison period word (hero +0x14D8) | High |
| 0x900 | 17 x 193 = 3,281 | per-world record | Table T1: the broken-breakable sets (SPEC-0048). Row = world index. Bytes 0 to 15: 128 bits, bit = breakable script index (below 128). Byte 16: unused | High |
| 0x15D1 | 33 x 193 = 6,369 | per-world record | Table T2: the per-world kill memory (SPEC-0006). Row = world index. Bytes 0 to 31: 256 kill bits of that world. Byte 32: copied both ways as part of the block, and nothing else in the game reads or writes it, so it is 0 in every save the game makes (kept unchanged on rewrite; Per-world tables; D666) | High |
| 0x2EB2 | 25 | 193-bit set | Once-per-area set of item 19 (Four-Leaf Clover): bit = world index (Once-per-area sets) | High |
| 0x2ECB | 25 | 193-bit set | Once-per-area set of item 20 (Twelve-Leaf Clover) | High |
| 0x2EE4 | 25 | 193-bit set | Once-per-area set of item 151 (Golden Negg) | High |
| 0x2EFD | 25 | 193-bit set | Once-per-area set of item 174 (Red Negg) | High |
| 0x2F16 | 25 | 193-bit set | Once-per-area set of item 154 (Starry Negg) | High |
| 0x2F2F | 32 | 256-bit set | Collected-treasure set: bit i = row i of the collected table (rows 1 to 247; SPEC-0051). Bit 0 always 0 (Treasure sets) | High |
| 0x2F4F | 32 | 256-bit set | Held-map set: bit i = the held flag of treasure row i (rows 0 to 47; SPEC-0051) (Treasure sets) | High |
| 0x2F6F | 59 | text | Location name, zero-terminated (area name; "Unknown Location" if the area has none). "Empty" in an empty slot. Read by the picker only | High |
| 0x2FAA | 1 | u8 | Zero on save, a terminator guard after a 59-character name. Never read | High |
| 0x2FAB | 15 | text | Date text "%2d.%02d.%02d %2d:%02d": month, day, year, hour, minute in local time, 14 characters and a zero terminator. Read by the picker only | High (format and field order: the arguments are the clock's month, day, year, hour and minute bytes in that order; D666) |
| 0x2FBA | 1 | u8 | Progress tier = the act number, 1 to 4 (see Progress tier). Rebuilt on each save; display only | High |
| 0x2FBB | 191 | u8 x 191 | Per-item collected count. Index = item id (0 to 190), one byte each: how many of that item have been collected. Copied out on save and into the item-count object on load (Count table, luck and swap mode) | High (size and meaning: the number of item-obtained announcements per item, capped at 255; D666) |
| 0x307A | 2 | - | Not written, not read | High |
| 0x307C | 4 | u32 | Hero swap mode (SPEC-0053: 0 Tor only, 1 Roberta only, 2 free, 3 to 5 as there). Template value 2 (free) | High |
| 0x3080 | 1 | u8 | Tattered Cloak (item 126) owned: set on save when either hero's cloak entry (container A +0x50 record of that hero) is not empty. On load it gates the cloak step (Loading, step 9) | High |
| 0x3081 | 1 | u8 | Hero 0 wears the cloak: set on save when hero 0's body entry (container A +0x48 record) holds item 126. Acts on load only while 0x3080 is set | High |
| 0x3082 | 1 | u8 | Hero 1 wears the cloak (same rule as 0x3081) | High |
| 0x3083 | 1 | - | Not written, not read | High |
| 0x3084 | 32 | options | Copy of the live options block (see Options block) | High (copy and fields; the two unlabelled words keep only a Low meaning) |
| 0x30A4 | 24 | 3 x s32 per hero | Equipment Mote words: hero h, slot i at 0x30A4 + 12h + 4i; slot 0 armour Mote, 1 shield Mote, 2 weapon Mote; -1 = none (Equipment Mote words) | High |
| 0x30BC | 4 | u32 | Roberta maximum health (+0x158). Restored by maxima rule 3 | High |
| 0x30C0 | 4 | u32 | Roberta maximum magic (+0x160). Restored by maxima rule 4 | High |
| 0x30C4 | 60 | - | Not written, not read | High |

Written by the save and never read by the load: 0x02C (key C), 0x2F6F, 0x2FAB and 0x2FBA (picker display only), and 0x2FAA. Read by the load and not written by the save: none.

Never written and never read (keep unchanged; they belong to no apply step): 0x08D to 0x08F (3 bytes), 0x307A to 0x307B (2), 0x3083 (1), and 0x30C4 to 0x30FF (60). That is 66 bytes. The save writer does not zero the slot. On a save over an existing slot, these bytes keep their old values, and so do any other bytes the writer does not set.

- **Progress flags.** The bitmap is copied to the slot on save and back into the live progress state on load. The live state is the same 743-flag array the game reads for the progress tier (see Behavior, "Progress tier"). An empty slot has the bitmap zeroed. Example: flag 332 is byte 41, bit 4 (332 = 41 x 8 + 4). Flag 0x14C (332), flag 0xF8 (248, byte 31, bit 0) and flag 0xDC (220, byte 27, bit 4) are the three flags used for the progress tier.
- **Engine block (movie played words).** The 368 bytes at 0x090 are the 92 movie "played" words, one u32 per movie-table index (index i at 0x090 + 4i), where 1 means the movie has played. The game sets a movie's word to 1 just before that movie plays (SPEC-0026, Movies), and HasMoviePlayed reads the word (SPEC-0030). Saving copies the 92 words from the movie object into the slot; loading copies them back (Loading, step 3). Before the copy, the load resets the movie object: all 92 words 0, the movie queue emptied, the return world and return transition set to -1, and the no-skip word set to 0. The queue and the return words are not saved. Keep the block byte for byte when rewriting a slot (High).
- **Petpet fields (SPEC-0047).** The type id is at 0x214, the remaining time T at 0x218 and the full time F at 0x21C. The save writer stores the live petpet's type id, T and F; with no petpet, or T below 1, the type is written as -1 (0xFFFFFFFF), not 0xFFFF. On load the three values are copied into the pending pet type, remaining time and full time; the apply flag of the hero placement also drives the pet restore (there is no separate pet flag). At the next scene start a type of -1 removes any petpet, and a valid type spawns it 7 units in front of the hero with T and F from the slot (SPEC-0047; High). With no petpet object at all, T and F are written as 0; with a petpet whose T is below 1, the type is -1 but T and F still hold the live values. Restore consumer: the pending type is acted on once, at the end of the world-load pass, and only on a pass where the apply flag is set. After the hero is placed there, a pending type of 0 or more activates the petpet of that type, and a negative type removes the petpet. When the petpet's own data finishes loading (and it is not a wild petpet being adopted), its remaining and full times are copied from the pending words, the pending type is set back to -1, the pending words are cleared to 0, its state is set to 1, and it is placed at the hero's position plus 7 times the hero's body-forward vector, facing that vector (High). Byte 0x10C is not a petpet field.
- **Present flag.** The save writer computes the present flag from the sign bit of key A before it rebuilds the slot, and returns it to the caller as an output: the slot is present when that bit is clear. Loading treats a negative key A as empty (Loading, step 4), and the empty-slot template writes -1. The only negative key the game itself writes is -1 (the template, or a lookup miss), so the sign-bit rule and the -1 marker agree on every slot the game makes (High; Open question 57).

### Item lists

Each list entry is 8 bytes: u32 item id (the item's 16-bit id, sign-extended), then u32 value. The value is the entry's count word (High).

**Capacities (High).** Each container holds a fixed number of entries per kind: kind 0 (the Items grid, 20 entries), kind 7 (quest items, 60), kind 8 (charms, 14), kind 1 (weapon family, 2) and kind 2 (shield family, 2). A list never holds more entries than its capacity. The five kind blocks of one container hold 98 entries (0x310 bytes). The save writer fills each container's list in six groups, in the same order as the load (Loading, step 8): kind 0 (20), kind 7 (60), kind 8 (14), kind 1 (2), the tail (one entry per hero, 2) and kind 2 (2), 100 entries in all, which is the whole 0x320-byte container (Open question 58 resolved; High).

**Two item containers (High).** List A (0x220 to 0x52F) belongs to container A and list B (0x540 to 0x84F) to container B. Neither container belongs to one hero.
- Container A is the live party inventory, and 0x200 is its Neopoints wallet.
- Container B is a stash. The Act 2 start (TriggerActStart stage 2; SPEC-0053) copies the party inventory and wallet into B, then clears the party inventory and gives it a fresh kit: Red Juppie x3, Purple Juppie x3, Diplomat Dress (item 127) x1 as Roberta's body entry, and 1150 Neopoints (SPEC-0021, Starting equipment; the kit and the stash merge at the Act 3 start are confirmed 2026-11-09, High, by the act-start routine itself, which gives items 0x96 x3, 0x95 x3, 0x7F x1 and 1150 of item 0x87). The Act 3 start merges B back: in the four equipment lists (weapon, shield, body, cloak) an empty party entry takes B's entry; every B entry of the item grid, quest and charm lists with a count above 0 is added to the party through the normal add, so counts stack under the carry limit (SPEC-0053); then the wallets add and B is cleared. 0x204 is the stash's wallet.
- Each container is 0x320 bytes: the five kind blocks and a 16-byte tail. The tail sits between the kind 1 block and the kind 2 block (0x520 for container A, 0x840 for container B). Each tail holds the kind-5 (body outfit) entry of hero 0 followed by that of hero 1, in the same 8-byte format. Do not read the tails as equipment ids.
- Kind 9 (the cloak entry) is not stored as a list. The flags 0x3080 to 0x3082 carry it (Tattered Cloak below).
- Stat-up items (19, 20, 151, 154 and 174) never appear in the lists, because the add consumes them at once (SPEC-0021, Stat-up items).

**Save rule (High).**
- Each entry writes its id and its count. An entry with no item record still gets its count written, but its id word is left as it was in the slot. A list index past the list's count writes nothing.
- Tails: for hero h, the writer stores hero h's body entry (the container +0x48 record). When hero h wears the Tattered Cloak (its body entry holds item 126), it stores hero h's cloak entry (the container +0x50 record) instead, which then holds the outfit the cloak replaced. The B tail follows the same choice.

**Load rule (High).** Both containers are cleared and their wallets set from 0x200 and 0x204. Every pair is then re-added through that container's normal add (SPEC-0021), in the order of Loading, step 8.
- A pair whose value is below 1 is skipped, so a stale id under a count of 0 is harmless.
- The add caps a count at the item's carry limit.
- Kinds 1, 2 and 5 go to the hero named by the item's own owner field, not by the slot position.
- Kinds 0, 7 and 8 fill the lists from the first empty entry on, in saved order. A gap that play left in a list (an item used up) is therefore closed by a load: the items after it move forward (High).
- Clearing the party container also clears its weapon-drawn and shield-raised words and sets its four quick-panel entries to -1, so the hero always comes back with the weapon put away and the shield down (High).
- A kind-5 add to the party takes the Tattered Cloak off the hero who is selected at that moment, if that hero wears it (SPEC-0021, Tattered Cloak). During the load the selected hero is still the one from before the load (Loading, step 9).

**Tattered Cloak (item 126; High).**
- 0x3080 is set on save when either hero's cloak entry is not empty (count above 0 and an item), which means the cloak is owned. 0x3081 and 0x3082 are set when hero 0 or hero 1 wears it.
- On load, for h = 0 then 1: re-add A tail h and B tail h. Then, if 0x3080 is set:
  - when h = 0, add item 126 with count 1. Item 126 is category 9, so both heroes' cloak entries receive it;
  - if 0x3081 + h is set, swap hero h's body and cloak entries, so the cloak is worn and the outfit is stashed again.
- A cloak worn by Tor is lost from his back by the load, though not from the inventory, when Tor is the selected hero at the moment of the load. The order is: Tor's outfit, item 126, Tor's swap (cloak on), then Roberta's outfit; that last add is a kind-5 add and takes the cloak off the selected hero. Tor then stands in his outfit and must put the cloak on again. It happens whenever Roberta's pair has a count of 1 or more, which is always so once the cloak is owned (she has held a dress since the start of Act 2), and always from a fresh boot, where Tor is selected. The cloak stays on Tor when Roberta is the selected hero at the load, and a cloak worn by Roberta always stays on, because her outfit is added before her swap (High).
- The flags and the choice of record look at the party container only. A cloak in the stash would not be recorded as owned; the case does not arise, because the cloak is first given in Act 3, after the stash has been merged back (High).

### Equipment Mote words

Three 32-bit words are held per hero (slot index 0 to 2), at 0x30A4 plus 12 times the hero index plus 4 times the slot index: slot 0 the armour Mote, slot 1 the shield Mote, slot 2 the weapon Mote (hero +0x1544 + 4i; SPEC-0021). -1 means none, and the empty template holds -1. They are not stored in the item tails (High).

On load, slot i of hero h goes through the hero's equip setter with the cue flag 0:
- if the word already equals the saved value, nothing happens;
- otherwise the value is stored, and that slot's equipment-panel timer is set to 240 (SPEC-0023);
- slot 0 (armour) resets the armour panel timer only; slot 1 (shield) shows the alternate panel and slot 2 (weapon) the default panel. Only when the hero is Tor (hero index 0), slots 1 and 2 also set up an on-screen Mote glow effect. Slot 1 starts the shield glow (a light-sprite effect, drawn on the shield) and slot 2 the weapon glow (a draw-entry effect, drawn on the weapon). Each takes the Mote number (the saved value minus 0xA0, range 0 to 13), the effect model and a tint:
  - Model: the equipped entry's item record is looked up in the hero's weapon family (kind 1) for slot 2 or its shield family (kind 2) for slot 1, using the hero's own index; with no such entry nothing starts. The model key is the record's 16-bit model word (the item id) plus 201 in the shared effect model table: for slot 2 that is 299 + (id - 98), for slot 1 it is 307 + (id - 106) (SPEC-0046, Held items; test vector there: weapon id 100 gives 301, shield id 107 gives 308).
  - Tint: three bytes (red, green, blue) from a table of 4-byte entries indexed by the Mote number, in the boot program's data, with a fixed alpha byte of 0x40 stored beside them (the fourth byte of each entry is 0x80 and is not used). Mote numbers 0 and 1 give red (255, 0, 0), 2 and 3 blue (0, 0, 255), 4 and 5 green (0, 255, 0), 6 and 7 cyan (0, 255, 255), 8 and 9 magenta (255, 0, 255), 10 and 11 yellow (255, 255, 0), 12 grey (120, 120, 120) and 13 white (255, 255, 255). So Mote ids 160 to 173 map in pairs to the six colours, then grey and white.
  - Negative saved value: switches that glow off (no model lookup). Each glow needs both the hero whose word is set and the selected hero to be Tor at the moment of the call (the equipment words are set in step 12, before the active hero is switched in step 13, so when the selected hero is Roberta at that moment no glow starts from this call; whether a later Tor switch starts one is the swap rule of SPEC-0021 and is not decided here). Nothing else is changed: this effect is cosmetic and does not touch saved data (High for which slots, the Tor gate, the model key and the tint table; D666);
- no equip cue plays (cue 0xA3 plays only with the cue flag 1).

### Status timers

- Each of the 14 values per hero is a status-effect timer. The 14 statuses are the game's status set in index order: 0 stun, 1 curse, 2 poison, 3 slow, 4 strength, 5 speed, 6 confuse, 7 fire, 8 no-curse, 9 no-poison, 10 no-slow, 11 poison attack, 12 health regeneration, 13 magic regeneration (High: the restore passes the index as the status code of SPEC-0036).
- On save, each value is the hero's remaining time for that status, in seconds, written as a float32. When the live tick count is 1 or more, the value is the tick count multiplied by 1/60 (one tick is 1/60 s: the tick-length word is set once at start-up as 1.0 divided by the first entry, 60.0, of the rate table in the boot data, because the table row and column picked are both 0 in this build; SPEC-0007, SPEC-0008; High): 90 ticks left writes 1.5.
- Otherwise the value is 0.0. An inactive live timer (-1 after a reset) and a run-out timer (0) both write 0.0, so the game never writes a negative status time (High). The load truncates the value to 0, which sets the timer to 0, not -1, for every status the hero's method accepts, 8, 9 and 10 included (inactive either way; see Edge cases for the one visible effect). Only codes 6 and 11 keep -1.
- The scale is the length of one tick. It is not a stat multiplier.
- On load, the original passes each status through the hero's status-apply method (SPEC-0036, Status apply) with a four-word record: the status index, the saved value truncated toward zero to whole seconds, then -1 and -1 (High). The method sets the timer to the whole seconds x 60 ticks under its usual rules, so the fraction of a saved value is dropped and a status with under 1 s left is lost. Codes 6 (confusion) and 11 (poison attack) are ignored by the hero's method and are not restored. Every accepted code, 8, 9 and 10 included, sets its timer to 0 for a value of 0 (no status display starts). A restored immunity (8, 9 or 10) of 1 s or more clears the matching status (1, 2 or 3) if it was restored active just before it (the codes are applied in index order).
- Further restore rules (High):
  - before the restore, each hero's 14 timers are set to -1, the status display is reset and the hero's action state is set to 1;
  - the timer is set when the ticks are 0 or more, but the status display starts only when they are 1 or more;
  - code 1, 2 or 3 is refused, with its immunity effect, while status 8, 9 or 10 is active. In index order, statuses 8 to 10 are still -1 when 1 to 3 are restored, so this never refuses a restore. Live play never has both of a pair active, so nothing is lost;
  - a restored poison (code 2) or fire (code 7) first sets its two hero status words to -1. The four words are then set from 0x8E0 to 0x8FF (Hero status words).
- A clean implementation reproduces this: truncate each saved value toward zero, then apply it as whole seconds through the hero's status-apply rules. A clean side that keeps the fraction must mark it as a deviation.

Confidence: High that the values are status timers stored in seconds, for the order, for the save form and for the restore rule.

### Hero status words (0x8E0 to 0x8FF)

These are each hero's four poison and fire words: fire amount (0x8E0 + 4h), fire period (0x8E8 + 4h), poison amount (0x8F0 + 4h) and poison period (0x8F8 + 4h), one s32 per hero each (SPEC-0036). The hero constructor sets them to -1, and every caller that applies poison or fire to a hero passes -1, so a saved slot holds -1 in all eight words. -1 means the defaults: poison 2 HP every 4 s, fire 2 HP every 2 s. They are copied out on save and set after the status restore on load (High).

### Options block

The options block is 32 bytes at 0x3084. Saving copies the live options block into the slot. Loading copies the same 32 bytes back into the live block and then runs the options apply rule (SPEC-0035), so a load overwrites the current options. The apply sets only these: the three gains (each volume x 0.01, clamped to 0 to 1), the three slider knob positions, and the first pad's two inversion flags. Vibration is not applied by this step; the loaded value reaches the pad's rumble gate through the per-pass sync (SPEC-0033), within one pass. The unlabelled words +0x0C and +0x10 are copied but not applied (High).

| Offset in block | Size | Meaning | Confidence |
| --- | ---: | --- | --- |
| +0x00 | u32 | Invert Left-Right (0 or 1), default 0. Set by the Controls page. Flips the right stick X byte of the first pad. Not an audio setting | High (store and effect; the Controls row with focus index 1, Invert Left-Right, toggles this word and index 2 toggles +0x04; D666) |
| +0x04 | u32 | Invert Up-Down (0 or 1), default 0. Flips the right stick Y byte of the first pad. Not an audio setting | High (store and effect) |
| +0x08 | u32 | Vibration (0 or 1), default 1. Turns controller rumble on or off through the pad input (SPEC-0033). Every pass the pad layer reads it: 0 stops the controller's vibration output, nonzero enables it (and the six-slot rumble timeline then drives the level; the timeline is also silenced while game state 9 is active). It gates all rumble and nothing else. Not an audio setting | High (store and gate; D656) |
| +0x0C | u32 | Unlabelled three-value cycler (0 to 2), default 1. Its menu handler decrements on Left, wrapping 0 to 2, and increments on Right modulo 3. No shipped screen reaches that handler (Open question 73), and what the value means is unknown. Its only reader is the slot save, which copies it into the slot (its small equality getter has no caller); the value affects no game behaviour, so the meaning cannot matter to a rebuild: store, save and restore it unchanged | High (range, transitions, reachability, and that nothing in play reads it; D656); Low (the authors' intended meaning, not recoverable) |
| +0x10 | u32 | Unlabelled toggle (0 or 1), default 0. Its menu handler toggles the value on a new press of Left or Right. No shipped screen reaches that handler (Open question 73), and what the value means is unknown. As with +0x0C, only the slot save reads it (its getter has no caller), so it affects no game behaviour: store, save and restore it unchanged | High (range, transition, reachability and no reader in play; D656); Low (intended meaning, not recoverable) |
| +0x14 | f32 | Music volume, 0 to 100, default 75. Scaled by 0.01 and clamped to 0 to 1 for the Music gain. Its slider knob has UI element id 0xCE. Its gain scales the music (SPEC-0009) | High (values and label: the apply step pairs this field with the Music gain and knob 0xCE; D666) |
| +0x18 | f32 | Sound effects volume, 0 to 100, default 75. Same rule for the Sound effects gain. Its slider knob has UI element id 0xCF. Its gain scales the default cue volume (SPEC-0031) | High (values and label; D666) |
| +0x1C | f32 | Voice volume, 0 to 100, default 75. Same rule for the Voice gain. Its slider knob has UI element id 0xD0. Its gain scales the emote voice clips (SPEC-0009) | High (values and label; D666) |

- The live block is a boot-set object. Start-up writes the defaults before the front end runs: Invert Left-Right 0, Invert Up-Down 0, Vibration 1, cycler 1, toggle 0, and the three volumes 75. A new game does not reset the block (see New game and reset).
- Gains before any apply: the three gains start at 1.0 at boot. Start-up writes the volumes 75 into the block but does not run the apply rule, so the gains stay 1.0 until the first apply (SPEC-0035). The apply also runs while an invert row of the Controls page is focused (SPEC-0035). Outside the options menu, a load is the only event reachable in play that changes the gains. A game started from a fresh boot without visiting the Audio page or focusing an invert row runs at gains 1.0; after any load it runs at the slot's values (0.75 each for a slot saved with the default volumes) (High).
- The volume fields and knob ids do not send sound cues. Element ids 0xCE, 0xCF and 0xD0 are the knob elements of the three sliders, not cues.
- The three volume fields are Music (+0x14), Sound effects (+0x18) and Voice (+0x1C) (Open question 9).
- An empty slot's options block is all zero, not the defaults; only the live block holds the defaults (Open question 76, resolved).

### Location, date and progress

- The location name (0x2F6F, 59 bytes) is the area name from the game data, zero-terminated. It is taken from the current world's area record (the area word of its type-1001 record), or from the last transition-map area when that word is -1. If the area has no name, the text is "Unknown Location". An empty slot holds "Empty". The zero byte at 0x2FAA ends a name of the full 59 characters.
- The date text (0x2FAB, 15 bytes) has the pattern "%2d.%02d.%02d %2d:%02d": month (2 characters, space-padded), a dot, day (2, zero-padded), a dot, year (2, zero-padded), a space, hour (2, space-padded), a colon, minute (2, zero-padded) (High; D666: the five values handed to the format are the clock's month, day, year, hour and minute bytes in that order, each converted from BCD as high nibble x 10 + low nibble). It is taken from the real-time clock, whose record is (status, second, minute, hour, pad, day, month, year), all BCD. The clock is converted to local time with an offset of (zone minutes + 60 x daylight-saving flag - 540) minutes, from the console settings. Example: 20 October 2026 at 22:13 local time gives "10.20.26 22:13".
- The progress tier (0x2FBA) is set on each save from three progress flags and equals the act number (see Behavior, "Progress tier"). It is not applied on load.
- The five once-per-area sets and the two treasure sets are described below. Every one of them is saved and restored.

### Once-per-area sets (0x2EB2 to 0x2F2E)

Five 25-byte sets, one per stat-up item, at the offsets in the field map: item 19 (Four-Leaf Clover), 20 (Twelve-Leaf Clover), 151 (Golden Negg), 174 (Red Negg) and 154 (Starry Negg) (High).
- Each is a 193-bit set indexed by world index. Bit i is bit (i AND 7) of byte (i >> 3). The add of one of these items tests and sets the bit of the current world's index (SPEC-0021, Stat-up items).
- An index of 193 or more is never set and always tests clear, so bits 193 to 199 pass through a load and a save unchanged.
- The sets are copied out on save and copied back on load. The world reset clears them.

### Treasure sets (0x2F2F and 0x2F4F)

Two 32-byte (256-bit) sets for the treasures of SPEC-0051. Bit i is bit (i AND 7) of byte (i >> 3) (High).

- **Collected set (0x2F2F).** Let n be the collected table's row count (248 on disc), capped at 255. On save, for each row i from 0 to n - 1, bit i is set when row i's flag is above 0 and i is at least 1, and cleared otherwise. Bit 0 is always cleared. Treasure k is row 200 + k. Bits n to 254 keep the live set's previous value, and bit 255 is never written. On load, the 32 bytes are copied into the live set, then for each row i from 1 to n - 1 the row's flag becomes its bit (0 or 1). Row 0 is not changed.
- **Held-map set (0x2F4F).** Let m be the treasure table's row count (48 on disc). On save, bit i is treasure row i's held flag (nonzero = 1), for i from 0 to m - 1. On load, each row's held flag becomes its bit.
- **Dig-site switch on load.** For each held-map row i, if there is a current world with a switch-group table, the load searches it, and failing that the other resident world's table, for the switch-group entry with id 200 + i (the dig site of treasure i). With no current world, or none of its own table, nothing is switched. When the entry is found, the site is set active when the bit is 1 and inactive when it is 0. The load does not test the collected set when it switches a site (High).
- The live sets are zeroed at start-up and by the world reset, so bits beyond the table counts pass through a load and a save unchanged.
- Quirk: a debug switch word (zero on disc) makes every held test true, so a save would write bits 0 to 47 as 1. It is not set in play.

### Count table, luck and swap mode

- **Count table (0x2FBB; High, D666).** One byte per item id 0 to 190: how many times that item has been obtained. The +1 is made by the item-obtained announcement (the pop-up that names an item as the player gets it), once per announcement, whether the item was picked up by touch or handed to the hero by one of the two give paths; it is not raised by first sight of the item. The count stops at 255, and an id of 191 or more is ignored. While the announcement is already showing its large first-find panel, a further announcement is skipped as a whole, so that obtain is not counted. A count of 0 before the +1 marks the obtain as a first find. The count is compared with the item's carry limit in the drop spawner and in the pickup. The item screen shows it after the item's name as the count over the limit, in brackets, for items whose limit is above 1 (SPEC-0035). It is copied out on save and into the item-count object on load (Open question 88 resolved).
- **Luck (0x208; High).** Luck is 0 to 24 and raises the pickup luck gate (SPEC-0021). Every luck add (the clover pickups) adds to both heroes, so the two values are always equal. The save stores Tor's value.
- **Swap mode (0x307C; High).** The hero swap mode of SPEC-0053 (template 2 = free). It is saved and restored, so a slot saved during Roberta's locked act loads locked to Roberta.

### Per-world tables

Two tables with one entry per world key (193 entries each). The record index is the world index, the position in the world key table (High).

| Offset | Entry size | Count | Ends at | Meaning | Confidence |
| --- | ---: | ---: | --- | --- | --- |
| 0x900 | 17 | 193 | 0x15D1 | Table T1: bytes 0 to 15 the world's broken-breakable set, bit = breakable script index (below 128); byte 16 unused | High |
| 0x15D1 | 33 | 193 | 0x2EB2 | Table T2: the world's 33-byte kill memory block; bytes 0 to 31 are 256 kill bits, byte 32 is copied both ways with no reader and no writer anywhere else in the game, so it is always 0 in a save the game makes (D666) | High |

The saved ids run from 0 to 11070 (see Where it lives on the disc), so they cannot be direct indexes into a 193-entry table. Row n of T1 starts at 0x900 + 17n and row n of T2 at 0x15D1 + 33n.

- **T1 (SPEC-0048).** A break sets bit (script index) in the current world's row, for script indexes below 128. At world load each breakable's start mode is applied only when its broken bit is set: mode 1 gives state 0 (disabled), mode 2 gives state 1 with the drop cleared (back, but drops nothing), and any other mode, including the default 0, gives state 1. A breakable whose bit is clear keeps its pack state (1 on disc). The table is copied out on save and back on load.
- **T2 (SPEC-0006).** Each resident world holds a live 33-byte kill block (world record +0x40): 256 kill bits of its character records, then one byte. A world load copies its own row of the run-time kill table (data address 0x386740, 33 bytes per area slot) into the live block. Before the copy, the save flushes the live kill blocks of the resident worlds (the current and the second world) into their rows, so those worlds' kills are current in the slot. Between saves the run-time table is written only when a driver load releases a world for a request that is not a game load. A world released by streaming (a stream load into the transition or exterior buffer) or by an enter-interior or leave-interior job does not write its row, so kills made there since it was loaded are not stored and are not in a later save (SPEC-0006, Kill memory; High). On load the table is copied back, and a world loads its row when it is entered.
- Quirks: rows 167 and 180, the second entries of the duplicate keys 1391 and 1414, are never used, because the world index comes from the first match. Pack 532 is the only world pack with no key; its world index would be 193, past both tables. It is not reachable in play (High).

### Empty-slot template

A slot is empty when key A (0x024) is -1. An empty slot is built as follows (the whole slot is first zeroed):

| Offset | Value |
| --- | --- |
| 0x000 and 0x010 | the four floats (0, 0, 0, 1.0) each, so the w float of vector A (0x00C) and of vector B (0x01C) holds 1.0 (0x3F800000), not 0 |
| 0x020 | 0 (u32) |
| 0x024, 0x028, 0x02C | -1 (s32 each) |
| 0x200, 0x204 | 0 (u32 each) |
| 0x208, 0x20C, 0x210 | 0 (u32 each) |
| 0x214 | -1 (s32) |
| 0x218, 0x21C | 0 (u32 each) |
| 0x2F6F | `Empty` followed by a zero byte |
| 0x2FAB | space (0x20), then a zero byte at 0x2FAC |
| 0x307C | 2 (u32) |
| 0x30A4 to 0x30BB | -1 (s32 each, all 6 values) |
| 0x30BC, 0x30C0 | 0 (u32 each) |

Everything else is zero (a rewrite that stores a zero w in the two vectors differs from the original only in an empty slot, whose vectors are never read), including the progress bitmap (0x030 to 0x08C), the options block (0x3084 to 0x30A3; the defaults question is Open question 76), the item containers, the 191-byte count table and both per-world tables. The save writer does not use this template: it rebuilds one slot from live state. The template is used to fill the slots at start-up and before each card scan.

### Validity rules (no checksum)

- There is no checksum, CRC or sum field in the slot or in the file. The save writer and the load path compute no sum over the slot or the file (High for the save writer and the load path).
- Empty: key A is negative. The save writer's present flag is the sign bit of key A before the rebuild. For any negative key A the load posts no transition-world load, but it still applies the rest of the slot, key B included. The picker rows, and the load screen's search for its starting cursor, treat a slot as empty only when key A is exactly -1, so a slot with another negative key A is offered and loads. The template writes -1.
- Slot index: 0 to 3 only. An index of 4 or more copies and applies nothing (Loading, step 3).
- File read: a load needs a read that raises no general failure and returns exactly 0xC400 bytes; otherwise record 14 (Load failed) shows (High). The save scan does not check its own read (Edge cases).
- Saved ids: a forward lookup miss writes -1 (0xFFFFFFFF), the same value as the empty marker. A buffer with no world resident at save time holds world number -1, which matches no key, so its saved key is -1 too (High). The interior buffer is normally empty at a save point, so key C is normally -1. If key A itself were -1 the slot would read as empty; this does not happen in normal play, because the transition buffer holds a world from the start of a game. A reverse lookup miss on load (a positive id that matches nothing) gives 193; load then posts no world load for that key, and the slot is not refused.
- Other fields are not range-checked on load except the luck clamp (0 to 24), the hero maxima rules, the clamp of the current health and magic to those maxima, the carry-limit cap of the item add and the skip of item pairs with a value below 1. A damaged slot therefore loads without complaint whenever the picker offers it (key A other than -1).

### Card save header (card side, not the slot)

The card save header is the work area from which the card side builds the console's standard save-description file, `icon.sys`. Bytes 0x040 to 0x403 of the header (964 bytes, 0x3C4) are that file, written into the save folder as `icon.sys` when the folder is created (Create directory job). The header is not part of the 0xC400-byte save file, and the clean side's own file does not contain it. It is described for the optional import feature. Offsets are from the start of the header block; subtract 0x40 for the offset inside `icon.sys`.

| Offset | Size | Type | Meaning | Confidence |
| --- | --- | --- | --- | --- |
| 0x040 | 4 | ASCII | Tag: the letters P, S, 2 and D, in that order. This is the fixed signature that opens every console save-description file | High |
| 0x044 | 2 | u16 | Zero | High |
| 0x046 | 2 | u16 | Title line-break position in bytes: 26, which is after 13 two-byte codes, so the browser's title shows "Neopets: The" on the first line and "Darkest Faerie" on the second (the value is the second word of the title record the game passes; D666) | High |
| 0x048 | 4 | u32 | Zero | High |
| 0x04C | 4 | u32 | Background alpha: 0x60 (96), a word of the boot program's data (D666) | High |
| 0x050 | 64 | 4 x 4 words | Four background corner colours of the save-description file (one 16-byte record each): (0x60, 0x60, 0x80), (0x40, 0x40, 0x80), (0x20, 0x20, 0x60) and (0x30, 0x30, 0x60), fourth word 0. Copied from the boot program's data at set-up (D666) | High |
| 0x090 | 48 | 3 x 4 f32 | Three light directions: (0.57735, 0.57735, -0.57735, 0), (0, 0, -1, 0) and (0, -1, 0, 0) (copied from the boot program's data; D666) | High |
| 0x0C0 | 48 | 3 x 4 f32 | Three light colours, each (0.2, 0.2, 0.2, 0) (D666) | High |
| 0x0F0 | 16 | 4 x f32 | Ambient colour (0.5, 0.5, 0.5, 0) (D666) | High |
| 0x204 to 0x403 | 512 | bytes | Cleared (set to zero) before the name fields are written | High |
| 0x100 | 68 bytes (at most 34 two-byte codes with the terminator) | two-byte glyph codes | Title: a zero-terminated string of two-byte glyph codes made from the source text at 0x41C by the single-byte rule of Name text and glyph codes (offset 0xC0 of `icon.sys`, the title the console's browser shows). The conversion goes into a scratch buffer first and is then copied as a zero-terminated byte string, so the title ends at the first zero byte | High (D666) |
| 0x144 | up to 64 | ASCII | Icon file name for the list view: copied as a zero-terminated text from the name (at +4) of the icon object named by the save record's word at 0x34 | High |
| 0x184 | up to 64 | ASCII | Icon file name for the copy view: from the icon object named by the word at 0x38 when it is nonzero, otherwise the one at 0x34 | High |
| 0x1C4 | up to 64 | ASCII | Icon file name for the delete view: from the icon object named by the word at 0x3C when it is nonzero, otherwise the one at 0x34 | High |
| 0x408 | 20 | ASCII | Folder name, copied with a 20-byte bound when the header is set up: `BASCUS-97367-0` (the save folder). Outside the 964 bytes; not written to the card | High |
| 0x41C | up to 31 | ASCII | Source text for the title, copied with a 31-byte bound when the header is set up. The game always stores the fixed text `Neopets: The Darkest Faerie` (27 characters), followed by zero bytes. Outside the 964 bytes; not written to the card | High |

The fields are written in this order: tag, clearing of the 0x200-byte area, the title, then the three icon names. The 964 bytes from 0x040 to 0x403 are written as one file with the same write steps as the save file (Write job). The tag is written on every build of the header. The load scan reads only the save file: the only file names the game ever uses for a card read or write are `savegame.01` (read and write), `icon1.ico`, `icon.sys` and the folder-named 100-byte file (write only), and the text `icon.sys` appears only in the write step. So nothing in the game reads the tag or any other part of `icon.sys` back (High; D666); an import may check the tag to recognise a genuine save folder. The card manager's icon file record carries the name `icon1.ico` and the contents of GAMEFILE resource 491 with the fixed size word 49,858 bytes (the resource itself is stored in 25 sectors; the write uses the size word, not the sector count). Confidence: High for the range, the file names and the icon file.

### Name text and glyph codes

The title field of the card save header holds glyph codes, not plain text; the slot's own location name (0x2F6F) and the header's icon file names are plain text, and the only caller of the single-byte converter is the header builder. Each character is one 16-bit code, stored byte-swapped: the first byte in the file is the high byte of the code and the second is the low byte (High). The converter reads two tables from the boot program's data at runtime:

- Run table (virtual address 0x2ECD58): 33 entries of 4 bytes each, then a zero entry. Each entry is a u16 two-byte code with first byte 0x81, followed by a u16 ASCII value. The 33 entries form four runs by ASCII value: 16 entries for 0x20 to 0x2F, 7 for 0x3A to 0x40, 6 for 0x5B to 0x60, and 4 for 0x7B to 0x7E (High for the layout).
- Base table (virtual address 0x2ECDE0): three entries of 4 bytes, each a two-byte code with first byte 0x82 followed by an ASCII base value, for the digits, the upper-case letters and the lower-case letters in that order; then a zero entry (High for the layout).

Digits and letters are not stored as 10- or 26-entry tables. Each group uses its base entry plus an offset (High). The values themselves are not copied into this spec.

## Behavior

### Creating the save file

The file has four slots, each built in the order given under Layout. At start-up all four slots are set to the empty template before any card read. The save image is a plain byte array of 0xC400 bytes. It is not a memory pool.

### Slot index

- Valid slot indices are 0, 1, 2 and 3. The save screen draws four rows, one per index, and the slot copy on load accepts the same indices.
- A load with an index of 4 or more copies nothing and applies no slot data. The load screen still starts play (Loading, step 3) (High).
- Rows: the picker draws four rows, one per index. A filled slot's row shows the slot's location name, its date text and an act icon: the row type is the progress tier byte (0x2FBA, read as a signed byte) plus 2. A row is empty when key A is exactly -1; an empty slot's row shows the text "Empty" with a blank date line and row type 7 (the same 5 plus 2 rule; High) (SPEC-0035, section 7.1, for the row rules). No row shows a play time, because the slot holds none (High). The fourth row is slot index 3, the fourth 0x3100-byte record (High). The front-end labels "Game 1" to "Game 3" sit on a front-end page that nothing opens, and the picker never draws them; they are a leftover, not slot names, so no fourth label is needed (High; Open question 2). The row text is a display matter; it does not change the slot.

### Saving

1. Saving starts only from the front-end save screen, when the player confirms a slot. The save screen (it shows "Save Game" with Select and Back hints) is front-end record 18 (front-end state 22; SPEC-0035 section 7.3). It is opened only at a save point: a Square press within 5 units of a save point, in normal play with the hero not busy, sets the front end's current screen directly to record 18 (see "Save points"). No return code is involved, so no front-end handler returns its code value 0x168. The pause menu has no "Save Game" entry: its six items are View Map, View Quests, Load Game, Resume Game, Options and Quit (SPEC-0035), and no level host call opens the save screen (SPEC-0030). The labels "Game 1" to "Game 3" are not slot names (see Slot index); the slot picker draws four rows from the slot records. The game has no autosave and no automatic checkpoint save: reaching a save point only offers the save screen (High). A second save routine writes a slot with the same card rules, but nothing calls it, so it is dormant in this build (High). A clean implementation must not start a save on its own.
2. The save screen works in stages 0 to 4. Opening the screen sets the stage to 0 and the slot cursor to 0, so the picker starts on the first row. On every pass, in every stage, the selected hero is set to state 1 (idle), so the hero is held idle while the screen is open.
   - stage 0: start the save scan (Card jobs);
   - stage 1: wait until the save scan ends (Card jobs, Save scan; it reads the save file into the four slots and may offer a format), then show the four rows (each row shows the location name, or "Empty", the date text and the act icon). If the player cancels in the scan (record 9, Yes), the screen returns to play with no cue and nothing written;
   - stage 2, slot picker: the player moves the cursor between the four rows. The card is checked on every pass while the picker is up. Cross on a row rebuilds that slot (step 3), starts the save write job (step 4) and moves to stage 3. Triangle leaves without writing: it plays front-end menu sound 6, clears the music overrides and returns to play (front-end code 0x0B4) (High);
   - stage 3, write: wait until the save write job ends, then read the card state word. If it is 0 ("saved"), the save-complete sound (cue 0xA9) plays, the music overrides are cleared and the screen returns to play (code 0x0B4). If it is nonzero ("not saved"), the stage is set to 0 and the screen stays: the next pass starts a new card scan and the picker shows again;
   - stage 4, card gone: entered when the per-pass card check in the picker finds the card removed or swapped. It runs the save card-gone job (record 4, then record 9; Card jobs). Retry and No scan again (stage 0); Cancel save then Yes returns to play with no cue (High).
   Confidence: High for the stages and transitions, and High that a zero card state word means "saved, or the cancel confirm answered Yes inside the write job" (see Edge cases for the cue quirk); High for which pad bits are confirm and cancel in the picker: the save and load screens read the front end's pressed word, where bit 0x40 (Cross) confirms the row and, on the save screen, bit 0x10 (Triangle) backs out; Up (0x1000) and Down (0x4000) move the cursor and play front-end sounds 1 and 0 (Open question 12; D666).
3. The chosen slot is rebuilt from live game state, and only that slot is changed: hero vectors A (position) and B (facing), header keys (saved world ids of the worlds in the transition, exterior and interior buffers, each found by the forward lookup under Lookups, -1 on a miss or an empty buffer), location name, date text from the real-time clock (BCD converted to decimal), progress tier, the progress-flag bitmap, the two item containers, the petpet type, remaining time and full time (SPEC-0047), per-hero values, status timers (as seconds), the per-world tables (after the kill blocks of the current and the second world are flushed into their T2 rows; kills in worlds released by streaming or by an interior job were never stored, SPEC-0006), the once-per-area and treasure sets, the cloak flags, the swap mode, the equipment Mote words, and the options block. The same rebuild also stores the movie played words, the active hero index (0x020), luck and both heroes' maxima and current health and magic, the hero status words (0x8E0 to 0x8FF) and the item-obtained count table (High; each is described under Layout). The writer sets the present flag first, then the progress flags and movie words, then the vectors, pet values, keys, cloak flags, active hero index and wallets, then the item lists, the world tables, the sets, the per-hero block, the progress tier, the swap mode, the location name, the guard byte (0x2FAA, set to 0), the options block and the date text last; the order only matters in that nothing later reads an earlier field. The other three slots are not touched by this step. The rebuilt slot is then copied into the session snapshot and the pending flag is set, before the write starts and so before the card result is known (see "Session snapshot and pending flag"; High). Before the rebuild the writer keeps the chosen slot's present flag (1 when key A was 0 or more); that flag selects record 7 or record 10 in the write job (Open question 39).
4. After Cross the write job asks before writing: record 7 (overwrite) when the chosen slot held a game, record 10 (save to the card) when it was empty, and no question on a card formatted during this scan (Card jobs, Save write). Yes writes; No goes back to a new card scan and the picker (High; Open question 26 resolved).
5. The whole 0xC400-byte array is written (High, D781). Its four slots are, in order: the chosen slot (rebuilt in step 3) and the other three exactly as they stand in the array. The array is filled by the save scan that runs before the picker. Before each scan all four slots are reset to the empty template, and then, on a formatted card with the save folder, the save file is read into the array by a read-file request (dispatcher kind 2). The scan does not check the result of that read. So the other three slots are the bytes the scan read, or the empty template where the file was not read or could not be read (for example on a fresh card; see Edge cases). Whether the file is one card transfer or several is open (Open questions 24). The save writer also has a per-slot form: it takes a slot index k below 4 and rebuilds that slot's 0x3100 bytes at offset k x 0x3100 of the in-memory file image (High, D781: it writes into the session's save array only; it is the rebuild of step 3 and touches no card). The card write that follows always sends the whole array in one data request of 0xC400 bytes; no job sends a single slot. How the console's card service splits that request into physical transfers is not on the disc (Open question 24).
6. The write job starts on the pass of the confirm; there is no frame delay before it (High). It first asks its question (step 4), then shows the busy record 5 for at least 123 passes before and while the card write runs (Card message records). The save screen waits pass by pass until the job ends. The save and load screens have no frame counter of their own; apart from the busy-box minimum, the wait lasts as long as the card driver takes (High for the busy-box minimum: 3 passes plus 2 seconds of 60). The clean side may write immediately and leave the write stage as soon as its own write has completed, or keep the busy text for 123 passes (Clean-side mapping of the card jobs).

### Card results (what the game does with them)

The save and load screens act on the results of the memory card. They never act on the card library's own codes.

1. No card. The save scan shows record 4 (Retry / Cancel save) and the load scan record 13 (Retry / Cancel load). Nothing is written and nothing changes (High).
2. Unformatted card. The save scan offers a format (records 2, 20, 21 and, on failure, 24; Card jobs, Save scan); after a good format the save goes on with no overwrite question. The load scan never formats: it shows record 11 (no save data). The two test card paths whose unformatted rules differed (a main card-state path that writes nothing, and a secondary save path that writes a different transfer block) are both dormant: nothing sets their request words and nothing calls the second save routine (High; Open question 21 resolved). Added 2026-11-11 (High): the second save routine is not a pure card test. Before it issues its card request it runs a card query to its end, then rebuilds slot 0 (always slot 0, whatever its caller asks) from live state through the same slot writer that the save screen uses (no copy-out buffer, and the present-flag output is unused). Only when the writer reports success does it choose the request by the card state: no card gives a diagnostic line and no request; unformatted gives the four-step "format, create folder, write icon file, write save file" request (not the one-step format request); folder missing gives the create-folder block; folder present gives the save-only block.
3. Directory check. Each save first checks whether the game's save directory exists on the card. This holds for the reachable save write job too: folder missing, it makes the folder and its icon files and then writes the save file; folder present, it writes the save file only.
   - Directory present: the save-only request (one step: write the save file).
   - Directory missing: the create-folder request (three steps: create the folder with its two support files, write `icon1.ico`, write the save file).
   Both requests are 136-byte blocks of the same form (Save and load entry); there is no smaller or larger transfer block (High).
4. Query outcome in the dormant path. The first dormant card path (State words, Open question 22) runs a card query and then acts only on the request's completion value (Save and load entry): 0 (the job failed) stops it silently, with no retry and no message; 1 leads on: no card or an unformatted card writes nothing, a folder entry count of 0 starts the create-folder request, and otherwise the save-only request starts (High).
5. Card gone in the picker. The save and load pickers check the card on every pass. A card that is gone, or that is not the card seen before (swapped), counts as removed and starts the card-gone job (record 4 for save, record 13 for load; Card jobs). After a write or a card-gone job, a nonzero card state word sends the save screen back to stage 0: a new card scan, then the picker again (High).
6. Insufficient space. The card side reports it only when the save folder is missing and the free space is below the need; overwriting an existing save never needs free space. It shows record 3 in the save scan and the save write, and record 0 at the boot check (High).

These results apply to the save file only. The clean side writes its own file (Summary).

### Save and load entry (top layer)

Confidence: High.

Every card request (the save, load, query, format and card-check jobs) goes through one small top layer with five states: 0 idle, 1 start, 2 running, 3 finished with success and 4 finished with error. A status word beside the state reads 2 from the entry until the request ends, then 1 after success and 0 after failure.

A request is a block of 136 bytes (0x88): a step count (u32), eight step records of 16 bytes (Save job dispatcher) and a completion callback (one word, 0 for none). It is entered with a mode word.

Entry.

1. If the machine is busy (state 1, 2 or 3), the entry returns 1 and changes nothing. An idle machine (state 0) and a machine in the error state (state 4) accept a request.
2. The entry empties the event set (Event codes), sets the status word to 2 and runs the request validator. If the validator reports an error, the state becomes 4, the status becomes 0 and the entry returns 2; the request is not copied.
3. Otherwise the 136-byte request is copied, the current step index is set to 0, the mode is stored and the state becomes 1. A nonzero mode means asynchronous: the entry returns 0 and later steps carry the work. Mode 0 means synchronous: the entry steps the machine until it is idle again, without yielding, and returns 3.

Every player-visible card job is entered with mode 0, so a whole job runs inside its one entry call (the busy-box passes around it are in Card message records). Only the dormant card paths pass a mode word taken from data, which is 1 at boot.

Step (one call each):

- State 1 moves to state 2. When the first step record's kind is neither 0 (card query) nor 8 (card check), a card query is flagged, so it runs to the end before the first step. The dispatcher is then called once.
- State 2 calls the dispatcher once. The dispatcher moves the machine to state 3 or state 4 when the job ends.
- State 3 calls the completion callback with 1 if one is set, sets the status to 1 and returns to idle.
- State 4 calls the completion callback with 0 if one is set, sets the status to 0 and returns to idle.

The completion callback's argument (1 every step done, 0 a step failed) is the only outcome the callbacks see.

### Transfer sub-machines

Confidence: High. These are the two file writes inside the create-folder job (Create directory job, steps 3 and 4). Each uses the Write job and has four states: 0 prepare, 1 write, 2 done, 3 failed. It returns 1 (busy) in state 0 and while the write runs, 2 when the write is done and 3 on failure.

- Description file (the first). State 0 builds the card save header (Card save header) and sets up a file named `icon.sys` whose data are the 964 bytes from header offset 0x040.
- Folder-named file (the second). State 0 takes the create step's data record. The create steps the game builds carry none, so a built-in record is used: the file name is the 20-byte folder name (`BASCUS-97367-0`) and the data are 100 bytes of zero (the 100 is the byte size, not a retry count or a time limit).

### Card operation state machine

Confidence: High.

This is the read-file job (dispatcher kind 2). The save scan and the load scan run it to read the save file, so it is part of the player-visible save and load paths. It has 13 states (0 to 12). State 0 checks, states 1, 3, 5, 7 and 9 each start one card call, and states 2, 4, 6, 8 and 10 poll for that call's result. It answers busy (1) in states 0 to 9, done (2) in states 10 and 11 and failed (3) in state 12.

- **State 0 (checks).** Tested in order on the device information of the step and on the save-folder record, both filled by the card query that ran just before: no card gives event 0x0C; an unformatted card gives 0x10; a folder entry count of zero (folder missing or empty) gives 0x10; a file name that is not among the listed folder entries (compared on the first 20 bytes, at most 16 entries) gives 0x10. Each ends in state 12. Otherwise state 1.
- **State 1: card information call.** State 2 poll: a result of 0 moves to state 3. Any other result from -9 up (positive included) raises 0x0D (not the same card); a result below -9 raises 0x16.
- **State 3: make the save folder current.** State 4 poll: 0 or more moves to state 5; -4 raises 0x11, -2 raises 0x10 and any other negative value raises 0x0C.
- **State 5: open the file** by its bare name with open value 3 (read-write). State 6 poll: 0 or more is kept as the file handle and moves to state 7; -4 raises 0x10; any other negative value raises nothing.
- **State 7: read** the data record's buffer and size (the save: 0xC400 bytes). State 8 poll: 0 or more is stored as the byte count and moves to state 9; a negative value raises 0x16, and -3 raises 0x12 as well.
- **State 9: close.** State 10 stores state 11 for a result of 0 or more and state 12 for a negative one, raising nothing, but it answers done on that same pass in both cases. So a failed close does not fail the job.
- **State 11** writes a diagnostic line (not part of this spec) and answers done. **State 12** answers failed.
- Every error in states 2, 4, 6 and 8 ends in state 12. A card call that cannot be started ends in state 12 with no event. A poll with no result yet repeats on the next call, except at state 10, which answers done. A poll that finds no call pending (or, in mode 0, one still running) ends the job as failed. When a failed job has raised no event, the dispatcher adds 0x16.

The load scan accepts the read only when no event 0x16 was raised and the stored byte count is exactly 0xC400 (Edge cases).

**Card query job (kind 0).** Confidence: High. It starts by clearing the folder entry count to 0, a try counter to 10 and a stable counter to 0. It then repeats a round while the try counter is above 0 and the stable counter is below 2:

1. Use one try on a card information call (card type, free space, formatted flag). A result below -9, or a card that is not a type-2 card (the console's own card), marks the card absent and unformatted, clears the stable counter and starts the next round.
2. Otherwise the card is present. A result of -2 (a newly inserted unformatted card) marks it unformatted, clears the stable counter and starts the next round.
3. List the save folder (at most 16 entries). A result of 0 or more is stored as the folder entry count and marks the card present and formatted; a nonzero count adds 1 to the stable counter and a zero count clears it.
4. A negative listing result clears the stable counter; -2 marks the card unformatted with 0 free space, any other value marks it formatted; -4 (folder not found) stores an entry count of 0 and raises 0x15 when the free space is below the save's need.

The job then answers done. So a card with a non-empty save folder is accepted after two matching rounds, and a missing or empty folder or an absent card uses all 10 tries. It fails only when a card call cannot be started or no call is pending.

**Format job (kind 7).** Confidence: High. A card already marked formatted raises event 0x0F and fails the job, with no card call. Otherwise one format call for the card is started; a call that cannot be started fails the job with no event. The job then waits. A result of exactly 0 ends the job as done, with a diagnostic line; any other result, positive or negative, fails it with no event, so the dispatcher adds 0x16. This job ignores the failure flag of the shared wait step: a poll that finds no call pending, or one still running in synchronous mode, leaves it waiting and it polls again.

**Card check job (kind 8).** Confidence: High. One card information call. A result below -9, or a card that is not type 2, gives present = 0, same card = 0 and formatted = 0. Otherwise present = 1, and same card = 1 only when the result is 0 (a newly inserted card, formatted or not, is not the same card). Then done.

Test vectors (synthetic): read job state 2 with result 0 moves to state 3. State 0 on a formatted card with a folder entry count of 0 raises 0x10 and starts no card call. A close result of -5 still answers done. Query: an absent card uses 10 tries and ends done with present = 0; a card whose folder lists 3 entries ends after 2 rounds.

### Save job dispatcher

Confidence: High for the index rule, the end and the failure rule and for the kind table (Open questions 48 and 50 resolved; kind table confirmed D781).

- The save work is a list of step records. Each record is 0x10 bytes and holds a kind value; the kinds are 0 to 8. The list has a current index and a step count.
- The dispatcher is called once per pass and runs the step at the current index. Each step runs its own small state machine and answers busy, done or failed.
  - Busy: nothing changes; the same step runs again on the next pass.
  - Done: the index moves to the next record. If a record remains, its step starts. A fresh card query runs to done before that step when the next record is not itself a query and either its target's two values (port and slot) differ from the previous record's or its data record differs from the previous record's. The same query is run before the very first step of a request unless that step is a query (kind 0) or a card check (kind 8) (High, D781). When the index reaches the step count, the job's state word becomes 3 (finished, success).
  - Failed: the job's state word becomes 4 (finished, failure) and the list stops; later records do not run. If the job raised no event code before failing, the dispatcher raises 0x16 (general failure).
- Kinds and the steps they run:
  - kind 0: card query (Card operation state machine, Card query job). It counts the entries of the save folder and raises 0x15 (insufficient space) when the folder is missing and the free space is below the need (High);
  - kind 1: create folder (the create-directory job, below);
  - kind 2: read file (Card operation state machine). It can raise 0x0C, 0x0D, 0x10, 0x11, 0x12 and 0x16, and it stores the number of bytes read;
  - kinds 3 and 4: write file, one shared step: kind 3 the save file, kind 4 the icon file `icon1.ico` (the write job, below);
  - kind 5: delete (the delete job, below);
  - kind 6: not implemented; it raises 0x17 (High);
  - kind 7: format;
  - kind 8: new-card check: it reports whether a card is present and whether it is the same card as before (Card operation state machine, Card check job).
- Start-up order (High): the card service is initialised with up to 100 tries in a row, stopping at the first success, and a failure after the last try stops nothing: start-up goes on. Then the four slots and the save records are set up, the seven requests below are built, and the load of the icon contents (GAMEFILE resource 491) is requested.
- The game builds seven requests once at start-up (High): read (kind 2); save only (kind 3); create folder, then `icon1.ico` (kind 4), then save (kind 3); format (kind 7); format, create folder, icon, save; query (kind 0); and card check (kind 8). The create steps carry no data record.

### Shared rules for the card jobs

- **Path (High).** There is no joined path. Each file job first makes the save folder the card's current folder, using the absolute folder path: a slash, then the 20-byte (0x14) folder name held in the save record, which is `BASCUS-97367-0`. It then names the file by its bare name from the step record (for example the save file, `icon.sys` or an icon file), relative to that folder. Open question 55 resolved.
- **Waiting (High).** After each card call a job waits through one shared wait step. The wait helper's return describes readiness: 0 means "still running" (the job stays in its state and tries again next pass), a nonzero return means "finished" and the call's operation result is copied to a separate output, and "no call pending" makes the job fail at once with no event, so the dispatcher raises 0x16 (the format job is the exception: it ignores this failure and keeps polling; Card operation state machine, Format job). The "still running" answer is only tolerated when the request was entered in asynchronous mode: in synchronous mode (mode word 0, which every player-visible job uses) a "still running" answer also fails the job at once with no event (High, D781: the wait step reports "not ready" and raises the job's failure flag in both of those cases, and only in the second when the mode word is 0; whether the console's card service ever answers "still running" to a call made in synchronous mode is the service's own behaviour, not on the disc). The jobs then interpret the operation result according to the call; they do not use the card operation state machine's separate result rule (Open questions 41 and 53 resolved in part).
- **Results.** The value -4 is the card library's per-call result, and the game gives it a meaning per call, never in general. The complete list of places that single it out is six: the folder listing of the query job (folder not found: entry count 0, and event 0x15 when the free space is short); the folder create (the name is already taken: event 0x13, job fails); the change of folder in the read job (path not found: event 0x11) and in the write job (event 0x11); the open of the read job (file not found: event 0x10); and the delete call (the file is already gone: accepted as done). The delete job's change of folder does not single it out (any negative result fails with no event). No other call of any job tests -4. Each job's handling below is the natural one for its call and none is inverted. Which physical card condition the library reports as -4 is the library's own definition (not in the game or on the disc), and a rewrite needs only the six rules above (High, D781; Open question 49 resolved).
- **Events.** A failed job raises a code of the one card event set (Event codes), or none, in which case the dispatcher adds 0x16.

| Job | Result -4 | Other negative results | Zero or above |
| --- | --- | --- | --- |
| Create directory (kind 1), create call | The folder already exists: event 0x13, job fails | Treated as success (the job goes on) | Success |
| Delete (kind 5), change of folder | Job fails, no event (0x16 added) | Job fails, no event (0x16 added) | Goes on |
| Delete (kind 5), delete call | Accepted: the file is already absent; job done | Job fails, no event (0x16 added) | Job done |
| Write (kinds 3 and 4), change of folder | Path not found: event 0x11, job fails | Job fails, no event (0x16 added) | Goes on |
| Write, open, write and close calls | Job fails, no event (0x16 added) | Job fails, no event (0x16 added) | Goes on; the write call's value is the byte count |

### Create directory job (kind 1)

Confidence: High.

1. Checks, in order, on the device information of the step (the card state from the last card query) and on the save record. The first that fails raises its code and the job fails with nothing created:
   - card type word (device information +0x10) is 0: event 0x0C (no card);
   - formatted word (device information +0x14) is 0: event 0x0E (unformatted);
   - free blocks (device information +0x18) below the blocks the save needs (save record +0x840): event 0x15 (insufficient space);
   - the save record's folder-present word (+0x404) is 1 or more: event 0x13 (the folder already exists).
   Open question 51 resolved.
2. Create the folder at the absolute folder path (Shared rules) and wait. A result of -4 raises event 0x13 and the job fails. Any other result counts as created; the job logs a diagnostic line.
3. Write `icon.sys`: the 964 bytes of the card save header (Card save header), built just before this step, through the write job.
4. Write the second support file through the write job (Transfer sub-machines). The game's create steps carry no data record, so the built-in record is always used: a file named `BASCUS-97367-0` (the folder name) holding 100 zero bytes (High).
5. Done. The next two records of the list write the icon file `icon1.ico` (kind 4) and then the save file (kind 3). So a new save folder holds four files: `icon.sys`, `BASCUS-97367-0`, `icon1.ico` and `savegame.01`. This is the step the directory branch of Card results, item 3, runs (High). An import should ignore the 100-byte file.

### Delete job (kind 5)

Confidence: High.

1. Make the save folder current (Shared rules) and wait. Any negative result fails the job.
2. Delete the file named in the step record and wait.
3. A result of zero or above, or -4 ("not found", the file is already absent), ends the job as done, with a diagnostic line. Any other result fails the job with no event of its own, so the dispatcher raises 0x16 (Open question 56 resolved).

### Write job

Confidence: High for the order and the tests.

0. A write step (kinds 3 and 4) on a card whose formatted flag is zero raises event 0x0E (unformatted) and fails at once. The two support files of the create-folder job skip this check.
1. Make the save folder current (Shared rules) and wait. -4 (path not found) raises event 0x11 and fails the job; any other negative result fails it with no event.
2. Open the file by its bare name with the open value 0x203 and wait. In the card library's open modes 0x200 means "create the file if it is missing" and 3 means "read and write", so 0x203 is create plus read-write (Open question 54 resolved). A non-negative result is the file handle.
3. Write the data block of the step record (its data pointer and byte size words) and wait. A non-negative result is the byte count written; it is stored as the step's result. The count is not compared with the size asked for, so a short write still counts as success.
4. Close the file and wait. A non-negative result ends the job as done, with a diagnostic line giving the page, the slot and the byte count (the log text is not part of this spec).
5. A negative result at the open, write or close fails the job with no event, so the dispatcher raises 0x16. A failed open or write does not close the file.

### Event codes

Confidence: High for the set, the numbering and the names; High for the validation-error meanings (D781).

The card layer keeps one 24-bit event set. Each code 0 to 23 is one bit of it. A raise sets the code's bit and a test reads it; the values -1 and 24 are ignored by both. The status codes of the card operation state machine and the event codes of the jobs are the same family: they are all codes of this set. The names are developer text in a 24-entry pointer table at data address 0x2ECCF8 (Where it lives on the disc); no name is shown on screen.

- Codes 0 to 11: request validation errors, raised by the request validator before a request runs (Request validator below).
- Codes 12 to 23: run-time results.

| Code | Meaning |
| ---: | --- |
| 12 (0x0C) | No card |
| 13 (0x0D) | Not the same card as before |
| 14 (0x0E) | Unformatted |
| 15 (0x0F) | Already formatted |
| 16 (0x10) | No file found |
| 17 (0x11) | Path not found |
| 18 (0x12) | File corrupted |
| 19 (0x13) | Create folder: the folder already exists |
| 20 (0x14) | Save folder does not exist |
| 21 (0x15) | Insufficient space |
| 22 (0x16) | General failure |
| 23 (0x17) | Not yet implemented |

- A request that fails without raising any code raises 22 (general failure).
- The game's card jobs test only three things: whether any code is raised, whether 21 (insufficient space) is raised, and whether 22 (general failure) is raised. No other code changes what the player sees.

Codes raised by the jobs of this section:

| Event | Raised by | When |
| --- | --- | --- |
| 0x0C, 0x0E | Create directory | The device information shows no card (0x0C) or an unformatted card (0x0E) (job step 1) |
| 0x13 | Create directory | The save record says the folder is present, or the create call returns -4 (the folder already exists) |
| 0x15 | Create directory; card query | The free blocks are fewer than the blocks the save needs; the query finds the folder missing and too little free space |
| 0x11 | Write; read | The change to the save folder returns -4 (path not found) |
| 0x0E | Write (kinds 3 and 4) | The card is unformatted |
| 0x0F | Format | The card is already formatted (a format result other than 0 raises nothing of its own) |
| 0x0C, 0x0D, 0x10, 0x12, 0x16 | Read | As listed under Card operation state machine |
| 0x17 | Kind 6 | Always (not implemented) |
| 0x16 | Dispatcher | A step fails without having raised any code (for example a failed open, write or close) |

### Request validator

Confidence: High (every error rule re-read, D781). It has no player-visible effect.

This is the routine earlier called the save-slot planner. Before the card layer runs a request, the validator walks its list of four-word step records (the number of records is the list's first word) and raises a code from 0 to 11 for each request-building error it finds. Each step record has the kind and then three words: a target word, a token word and a data record. The errors, in plain words: 0, the target word is empty; 1, a step other than a format has no data record; 2, a step of any kind other than 1, 6 and 7 has no token word; 3, the data record's folder name or file name is empty (checked for every kind except 7); 4, the token's own name text is empty; 5, a create-folder step (kind 1) whose data record is the same as the data record of an earlier step; 6, a create-folder step is followed by none, or by more than three, icon-file steps (kind 4) that carry the same folder name (compared over 0x14 bytes) and the same two target values, so the icon count is wrong; 7, a create-folder step whose token name differs from its data record's folder name over 0x14 bytes; 8, a format (kind 7) that is not the first step; 9, the step after a format is not a create-folder step with the same two target values; 10, a new-card check (kind 8) in a request of two or more steps; and 11, a new-card check in a request that runs asynchronously (a nonzero mode word; the first version of this text said synchronously, which was wrong: D781). While it counts the icon-file steps of a create-folder step it also stores the token words (the icon objects) of the first three of them in the three icon slots of the folder's data record (the words at 0x34, 0x38 and 0x3C that the icon file names come from), and clears the unused slots to zero. The record kinds are the dispatcher kinds (Save job dispatcher). The validator reports success when no code was raised (the request's error count is zero).

### Diagnostic lines

The card layer writes developer status lines to a diagnostic log. Some of them carry a test marker. That text is developer text with no format effect: it does not change the file, the slots or the card result. The card-check and query lines cover six cases: the card is absent; the card is unformatted, so nothing is saved; the save folder is missing and is created with its support files; the save folder exists, so only the save file is written; a query completes; a query fails. The card jobs write further lines: a format finished, a file read (with the port, slot, names and byte count), a folder created, a file written (with the port, slot, names and byte count) and a file deleted. The card layer's load and save callbacks also write lines (data loaded, no data found, data saved, save failed), and the single-byte text converter logs a bad character code (High). They go to the console log only and are never shown on screen (High; Open question 29). A clean implementation has no reason to show them.

### Card message records

Confidence: High unless a line says otherwise.

**Records.** Every memory-card message is a record of design table 9 (resource 533, 27 records; SPEC-0024), shown in the shared dialogue box (SPEC-0022). Record r has a text, a first label, a second label and a colour. The first label is the Circle answer (result 1) and the second the Triangle answer (result 0); a record with only one label still accepts both buttons. If both buttons are pressed in the same pass, the answer is 1. Text variable 0 holds the card slot number shown in the texts, always 1, because only the first card slot is used. Text variable 1 holds the free space the game needs, in KB, computed by the card side from the file sizes: 106 (High; D666). The sum is 3 + ceil(50,176 / 1024) = 49 for the save file + 1 for the 100-byte file + ceil(49,858 / 1024) = 49 for the icon file (102 in all), plus (4 + 1) / 2 = 2 (integer division) for the three icon views that share one icon object, plus 2. The same number is the "blocks the save needs" of the create-folder check and of the card query (Card operation state machine, Create directory job). The clean side may use its own wording with the same meaning.

| Record | Meaning | Labels (Circle / Triangle) | Shown by |
| ---: | --- | --- | --- |
| 0 | Not enough free space; insert a card with at least the needed KB | Retry / Continue | boot check |
| 1 | No card inserted; to save, insert a card with at least the needed KB | Retry / Continue | boot check |
| 2 | Card unformatted; format it? | Yes / Cancel save | save scan |
| 3 | Not enough free space to save | Retry / Cancel save | save scan, save write |
| 4 | No memory card in slot 1 | Retry / Cancel save | save scan, save write, save card gone |
| 5 | Saving; do not remove the card (busy) | none | save write |
| 6 | Save failed | Retry / Cancel save | save scan, save write |
| 7 | Overwrite the previous save? | Yes / No | save write, chosen slot filled |
| 9 | Cancel save? | Yes / No | every save cancel |
| 10 | Save to the card in slot 1? | Yes / No | save write, chosen slot empty |
| 11 | No save data for this game | Retry / Cancel load | load scan |
| 13 | No memory card in slot 1 | Retry / Cancel load | load scan, load card gone |
| 14 | Load failed | Retry / Cancel load | load scan |
| 15 | Loading; do not remove the card (busy) | none | load scan |
| 17 | Cancel load? | Yes / No | every load cancel |
| 19 | Card error | OK / none | save scan; effectively unreachable |
| 20 | Confirm the format | Yes / No | save scan |
| 21 | Formatting; do not remove the card (busy) | none | save scan |
| 24 | Format failed | Retry / Cancel save | save scan |
| 25 | Analog controller not detected | none | controller box (SPEC-0022) |
| 26 | Quit the current game? Unsaved progress is lost | Quit / Resume | quit page (SPEC-0035) |

Records 8, 12, 16, 18, 22 and 23 are never shown: the three success texts (save, load, format), the load "unformatted" text, the "checking" text and the "cancel format" text. No success message exists: a good save plays cue 0xA9 and returns to play, and a good load goes straight into the world load.

**Question box.** It shows the record and waits, pass by pass, for an answer. After the answer it waits two more passes and returns 1 (Circle) or 0 (Triangle). A box opened with the card watch also checks the card on each waiting pass: if no card is present, or the card is not the card seen before (swapped), the box returns -1 at once. The text stays up until the next box replaces it.

**Busy box.** It shows a busy record (5, 15 or 21) with no labels, waits 3 passes, then holds for trunc(2.0 x 60) = 120 more passes (the seconds word at data address 0x2DD410; rate 60, SPEC-0007). Then the card operation runs; when it ends, the box is cleared and two more passes go by. A busy text therefore stays up at least 123 passes (about 2.05 s) even when the card is quick (High, D666: the seconds word is converted to the integer 2, multiplied by the rate 60.0 and truncated to 120, and the box code yields the task for one pass per call, 3 + 120 times; the box opens with translucency 0x80).

### Card jobs as the player sees them

Confidence: High.

Each card job runs alone as a global task (mask 3), and the screen that started it waits until it ends. "Cancel confirm" means: show record 9 (save) or record 17 (load); Yes ends the job cancelled, No starts the job again from its first step, unless a job below says otherwise. A watch cancel is the -1 answer of a question box with the card watch.

**Boot check** (once per session, from front-end state 0, before the start countdown; SPEC-0035). The slot-rebuilding secondary save path (Card results, item 2) is a separate, never-called routine and is not this check; this check rebuilds no slot (High; Open question 90):

1. Ask the card for its state.
2. No card: record 1. Retry: go to step 1. Continue: end.
3. Card formatted and the check reports a problem: if it is insufficient space (no save folder and less free space than needed), show record 0 with the card watch, otherwise record 1. Retry: go to step 1. Continue: end. A watch cancel shows record 1.
4. Unformatted card, or no problem: end with no message.

**Save scan** (start of the save screen):

1. Reset the four slots to the empty template and ask the card for its state.
2. No card: record 4. Retry: start again. Cancel save: cancel confirm.
3. Unformatted: record 2 with the watch. Cancel save: cancel confirm. Yes: record 20 with the watch; No there starts again. Yes on record 20: busy record 21, then format. Format ok: the card is new (state N below) and the scan ends. Format failed: record 24; Retry starts again, Cancel save goes to the cancel confirm. A watch cancel on record 2 or 20 shows record 4.
4. Formatted with a problem: insufficient space shows record 3, any other problem record 6. Retry: start again. Cancel save: cancel confirm.
5. Formatted, no problem, no save folder: state F (folder missing); the scan ends.
6. Formatted, no problem, save folder present: read the save file into the four slots; state P (present); the scan ends. The scan does not check this read (see Edge cases).
7. Cancel confirm Yes ends the scan cancelled: the save screen returns to play with no cue and nothing written.

**Save write** (after Cross on a slot; the slot is rebuilt first, and its present flag is kept):

1. State N: no question; go to step 3 with the "create folder" form.
2. State F: record 10 with the watch. State P: record 7 with the watch when the chosen slot was filled, record 10 when it was empty. Yes: go to step 3 (the "create folder" form for F, the "save file only" form for P). No: end with "not saved", so the save screen scans again and shows the picker. A watch cancel shows record 4.
3. Busy record 5, then write. Create-folder form: make the save folder and its icon files, then write the save file. Save-file-only form: write the save file.
4. Write ok: end with "saved".
5. Write failed: insufficient space shows record 3 with the watch, any other failure record 6 without the watch. Retry: end with "not saved" (a new scan and the picker, not an immediate rewrite). Cancel save: cancel confirm. A watch cancel shows record 4.
6. Record 4 here: Retry ends with "not saved"; Cancel save goes to the cancel confirm.
7. Cancel confirm: No ends with "not saved". Yes ends with "saved" (quirk; see Edge cases).

**Save card gone** (the save picker saw the card removed or swapped): record 4. Retry: "not saved" (a new scan). Cancel save: cancel confirm; No gives "not saved", Yes leaves the save screen to play with no cue.

**Load scan** (start of the load screen; it never formats):

1. Reset the four slots to the empty template; busy record 15; read the save file.
2. No card: record 13. Retry: start again. Cancel load: cancel confirm.
3. Unformatted card, or no save folder: record 11. Retry: start again. Cancel load: cancel confirm.
4. The read raised no general failure and returned exactly 0xC400 bytes: loaded; the scan ends. Otherwise record 14. Retry: start again. Cancel load: cancel confirm.
5. Cancel confirm Yes: the load screen is left with no load (SPEC-0035 section 7.2).

**Load card gone** (the load picker saw the card removed or swapped): record 13. Retry: scan again. Cancel load: cancel confirm; No scans again, Yes leaves the load screen.

**Quit confirm** (SPEC-0035): record 26. Quit (Circle) quits the game; Resume (Triangle) stays on the quit page. The quit path never writes a save.

### Clean-side mapping of the card jobs

A clean save system has no memory card, so it maps the jobs onto its own file. "No card", "unformatted" and "format" never happen, and the boot check has nothing to report. It keeps: the four-slot picker; the overwrite question (the meaning of record 7 when the chosen slot is filled, record 10 when it is empty); the cancel confirms; a failure box whose Retry goes back to the picker; and a load failure box (the meaning of record 14) when its file is missing, unreadable or not exactly 0xC400 bytes. It may keep the busy text for at least 123 passes to match the original feel. It may drop the save-cue quirk of the cancel confirm (Edge cases), but must say so.

### Save and load screens as the player sees them (UI pass)

Confidence: High for the order of boxes and the minimum times; High for the row heights (four rows of 79 pixels from y 77, whether the slot is filled or empty; SPEC-0035, G.6 and section 14.3). Positions of the rows, captions and hints are in SPEC-0035 (sections G.6 and G.7); the box layout is in SPEC-0022 (Dialogue box layout).

- Picture and caption: the load screen shows the load-game picture with the caption "Load Game", the save screen the identical picture with "Save Game". While the four rows show, both screens draw the same hint line (Cross "Select" at the lower left, Triangle "Back" at the lower right); while a card job runs neither draws it (High). Both captions are centred at x 256, baseline 40.
- Order on the save screen with a good formatted card that holds the save file: no box during the scan, then the four rows. Cross on a row: question box (overwrite if the slot holds a game, save-to-card if empty), then the busy box for at least 123 passes, then cue 0xA9 and play. With no card: record 4 (Retry / Cancel save) before any row; with an unformatted card: record 2, then record 20, then busy record 21 (at least 123 passes), then the rows with a freshly formatted card (no question on the later Cross).
- Order on the load screen: busy box (record 15, at least 123 passes) first, always; then the rows on success; or record 13 (no card), 11 (no save data) or 14 (load failed), each with Retry and Cancel load.
- Boxes are drawn over the unchanged picture at the box position of SPEC-0022, with the box translucency set to 0x80 of 0xFF (about half; question and busy boxes alike; High for the value, Medium for how SPEC-0022's renderer shows it): first baseline y = 345 - 10 L for L wrapped lines; the rows are not drawn while a box is open (the picker is shown only in the last stage). Circle answers the first label, Triangle the second; the box returns two passes after the answer.
- Worked example (save, card removed while the picker is up): rows shown, cursor on slot 1; the card is pulled; on the next pass the picker disappears and record 4 appears (Retry / Cancel save). Circle (Retry): the screen scans again; with the card back the rows reappear with the cursor still on slot 1 (High: only the screen's opening, the load screen's opening and the cursor-move rule write the cursor; the retry path resets only the stage, so a rewrite must not reset the cursor to slot 0). Alternatively Triangle (Cancel save) opens record 9 (Cancel save? Yes / No): Circle (Yes) returns to play at once with no cue and nothing written; Triangle (No) rescans.
- Worked example (load, one filled slot): busy box for 123 passes; rows appear with the cursor on the filled row and empty rows below it; Cross loads it. Up and Down only play cue 0x9A because no other filled slot exists.

### Save points

This spec owns the save-point rule. SPEC-0006 (kind 4) gives the record layout, SPEC-0034 the glow effects, SPEC-0031 the cue, SPEC-0035 (section 7.3) the save screen and SPEC-0055 the Continue path. Hint text in the Act 1 chores area (GAMEFILE resources 678, 686 and 691) tells the player that progress can be saved at the save points that glow; each of those three packs has one save point, at the same position.

**Records (High).** A save point is a kind-4 record of the world pack's own character region (the type-32 region created at world load; SPEC-0006). Its data holds the position (vec4, w = 1) at +0x00, a facing (vec4) at +0x10 and a u32 flag at +0x20. The facing in the record is not used by the save-point step; the restart facing comes from the hero. A region keeps at most 8 save points; further kind-4 records are dropped with an error report. On disc there are 88 save points in 60 world packs, and the flag is 0 in all 88. Save points are not trigger volumes, placed objects or placed effects (SPEC-0028). In the Act 2 packs: pack 1098 has one at (-15.3, -127.3, -83.3); packs 1174, 1299, 1324 and 1344 have none; pack 1300 has one at (15.4, 1514.5, 101.3); pack 1327 has one at (-61.6, 8.8, -35.8); pack 1335 has two, at (-212.2, 18.5, -192.7) and (190.2, 19.1, 115.9); the Act 3 arrival pack 886 has one at (1094.0, 49.7, -646.7). All flags are 0. A game saved in Act 2 therefore stores Roberta as the active hero, swap mode 1, the stash in container B with its wallet, and flag 220 in the progress bitmap (progress tier 2); a load resumes in the saved exterior and transition packs with every module fresh. Other loaded character regions of an area (sub-regions) are updated without the save-point step, so only the world pack's own save points work.

**Per-tick step (High).** The step runs once per tick for the current world's own region, inside the world update (so not while the world update is off; SPEC-0026). Let P be the selected hero's position. For each save point k in list order, d2(k) = dx² + dy² + dz², the squared 3D distance from P to the record position.

1. Selection. V is the nearest save point with a nonzero flag and U the nearest with a zero flag. Each starts as "none" with a best squared distance of 2.5e9. A point replaces the best only when its d2 is strictly smaller, so the lowest index wins a tie. A point at d2 of 2.5e9 or more is never chosen. On disc every flag is 0, so only U is ever set.
2. Glow. The region owns one glow made of two effect emitters, effect definitions 400 and 404 of shared effect group 3 (SPEC-0034). V and U each have a remembered index, both "none" at region reset. When the chosen index differs from the remembered index of its branch, the glow is stopped, moved to the chosen save point's position and started again, and the remembered index is updated. The glow is updated every tick. It is not distance-gated, so the glow always sits at the nearest save point. Region reset clears the save-point list, sets the remembered indices to "none" and stops the glow.
3. Sound. When d2 < 225 (15 units), cue 0xA8 is kept playing on the main bank slot (SPEC-0031): it is started when no voice with the same slot, cue and emitter is playing, otherwise that voice is refreshed. The cue is started with the "do not restart" flag and the default volume. This test is not under the gate of step 4. The emitter that goes with the cue in the zero-flag branch (every disc save point) is not the save point: in effect the cue plays with no emitter in every pack except 1080, and in pack 1080 it is silent (SPEC-0031, Save-point cue; Medium-High). What the player hears (D666; High for the content, Medium-High for the pack-1080 silence): cue 0xA8 is a sustained looping hum of two layered voices (two looping samples of 275 frames each, level 70, a few semitones apart, no reverb send, pan 0 and cue volume 120 of 127 before the Sound effects gain). Because it has no emitter it is not attenuated by distance and is centred: anywhere inside the 15-unit radius it plays at full volume, and it is kept alive each tick by the refresh. When the hero steps beyond 15 units the refresh stops and the loop ends after the keep-alive counter lapses (SPEC-0031, keep-alive rule). It is therefore a flat on/off hum rather than a swell toward the save point. The step has no other sound: opening the screen plays no cue of its own (cue 0xA9 plays only on a completed save).
4. Prompt gate. Steps 5 and 6 run only when neither of the two in-play menu sub-state words is set (the either-panel test of the HUD, which the pause menu's page states raise) and the game-state code is below 1, which means exactly 0 (SPEC-0026; the codes run 0 to 9). A running interior enter or leave sequence (code 6), a cut-scene, the game-over state or a timer state therefore hides the prompt and blocks the opening. Code 6 is raised only while the enter-interior or leave-interior sequence thread of the current or second world is alive (SPEC-0026, game-state table, rule 4), so ordinary level script threads do not raise it and do not hide the prompt (High; D666).
5. When d2 < 25 (5 units): the context prompt shows label 25 of text table 13 (SPEC-0035), the "Save Game" prompt, on this tick. If Square has a press edge on this tick (bit 0x0080 of the selected hero's pressed word) and the hero is not busy (the busy test of SPEC-0033), then, in the U (zero-flag) branch, the hero's restart point is set to (P, the hero's facing), and the save screen is opened (front-end section D record 18; SPEC-0035 section 7.3; Saving, steps 1 and 2). The prompt shows even when the hero is busy; only the opening is blocked.
6. When d2 >= 25: an away flag is set to 1. Opening the save screen sets it to 0. The flag has no reader: nothing reads the word directly, its getter has no caller and no stored pointer, and the only other writers (the world reset, the save-screen opener and one routine that nothing calls) all clear it. A rebuild may leave it out (Open question 82 resolved; High).

The V (nonzero-flag) branch runs the same steps 2 to 6, except that a Square press does not set the restart point. No disc record reaches it, and nothing in play writes a save-point flag (SPEC-0006, Open questions), so a clean build may leave this branch out.
**Order against the hero's Square handling (High).** The save-point step runs in the region tick, earlier in the world update than the hero update, and it reads the same Square press edge. Neither step consumes the edge. So one press within 5 units of a save point opens the save screen and, in the same tick, the hero's world interaction chooser (SPEC-0022) also acts on it: it can start a talk, run a purchase or confirm a door. The "Save Game" caption is set first in the pass, so any caption the chooser sets later in the pass replaces it (the last writer wins; SPEC-0023, section 33), and the chooser's hide step in its special-state branch hides it. A "Save Game" caption already shown in the pass also stops the chooser's idle list before Feed petpet, Read Book and the no-target Square stance entry, so those do not act on that press.

The three constants 225.0, 25.0 and 2.5e9 are fixed constants of the boot program (High). The save screen's first pass runs in the same tick as the Square press, because the front end runs after the world update in the frame loop (High). Saving does not move the hero: the restart point is the hero's own position and facing, not the save point's position.

### Restart point and the end-of-pass apply

- Each hero has a restart point: a position and a facing (16 bytes each). One hero method writes both (High). The placement routine puts the hero at the restart position. It puts the camera at (position − 10 × facing + 2.5 × W), where W is the constant up vector (0, 1, 0, 0) at data address 0x3932E0 (written once at boot, never changed), looking along the facing, with the camera's first (side) row = normalise(W × facing), which points to screen left (SPEC-0027) (High for W and the eye position; Medium for the follow-up camera steps, SPEC-0027).
- Writers of the restart point: Square at a save point (U branch, above); the end-of-pass apply (below); every world load and teleport (the entry point, or the hero's current pose), a change of the hero's world id, the interior enter and leave jobs, the level host call that sets the hero start position, a hero swap, the hero selection of a new game, load or act change, and game-state timer F. The full list of ten writers, with the pose each one stores, is in SPEC-0055 section 8, Restart point (High).
- Saved vectors. The save writes vector A (slot 0x000) = the active hero's position and vector B (slot 0x010) = the active hero's facing. These are the same values a save-point Square press records as the restart point (High).
- End-of-pass apply (High). A load (Loading, step 6) copies vectors A and B into a pending-placement block and sets the apply flag. At the end of every frame-loop pass, while the apply flag is set: the hero's restart point is set to (A, B), the hero is placed (and the camera with it), both stored vectors are set to (0, 0, 0, 1), and the flag is cleared. The pet restore of SPEC-0047 runs in the same step; where this spec or SPEC-0047 says the pet is restored "at the next scene start", this end-of-pass step is meant. It is not only a scene-start step: it runs at the end of whichever pass first sees the flag.

### Session snapshot and pending flag

- Confirming a slot in the save picker (Saving, step 3) or in the load picker (Loading, step 3) copies that slot (0x3100 bytes) into a session snapshot buffer in memory and sets the pending flag (High). The snapshot buffer is not allocated by the card code: it is a fixed area of the boot program's data memory, at data address 0x2DFB90 (already 16-byte aligned), and the title screen points the front end at it on the title screen's first pass, before any save or load screen can open (High; D666). It is not saved to the card. A clean implementation keeps the snapshot in its own memory.
- The save sets the flag when the write starts, before the card result is known, so a failed write still leaves the snapshot and the flag. The flag is read only by the game-over Continue and the world teardown, so after a failed or cancelled write a later game-over Continue re-applies the snapshot that was built for the failed save, as if it had been saved (High for the flow; D666).
- Only the world teardown clears the pending flag (High). It is reached from the quit page, from a game over without the flag, and from the end of the credits that follow the end of the game.
- Game-over Continue with the flag set re-applies the snapshot from memory, with no card access, exactly as a load applies a slot (Loading, steps 1 to 18), and returns to play (SPEC-0055 section 4). The flag stays set, so a later game over continues from the same snapshot. Before any save or load in the session, Continue leads to the title flow instead (High for the steps; Medium-High for the player view).

### Progress tier (byte 0x2FBA)

The save writer sets the tier byte at slot offset 0x2FBA on every save. The value is 4, 3, 2 or 1, chosen by three progress-flag tests, tested in this order: tier 4 if flag 0x14C (332) is set; otherwise tier 3 if flag 0xF8 (248) is set; otherwise tier 2 if flag 0xDC (220) is set; otherwise tier 1. Each test reads one bit of the progress-flag bitmap. A flag index at or above 743 reads as clear. High for the rule. The tier is a progress level, not a count of save slots, so it does not set how many slots exist (the slot count is four, see Slot index). The tier byte is a display field; it is rebuilt on each save and not applied on load (High).

The tier is the act number. The scene setup routine (SPEC-0036, Respawn) is the act-start setup of SPEC-0053 (TriggerActStart, section 3.7). It sets flag 220 (0xDC) at the start of Act 2 (stage 2), flag 248 (0xF8) at the start of Act 3 (stage 3), and flag 332 (0x14C) at the start of Act 4 (stage 4). These are the three flags the tier reads, so tier 1 means Act 1 and tiers 2, 3 and 4 mean Acts 2, 3 and 4 (High).

### Loading

Card read and copy-out (steps 1 to 3 of the card side):

1. The load scan reads the card file (Card jobs, Load scan). No card shows record 13; an unformatted card or a missing save folder shows record 11. Otherwise the read must raise no general failure and return exactly 0xC400 bytes; if not, record 14 (Load failed) shows with Retry / Cancel load. In every one of these cases nothing changes.
2. The load screen shows the four slot rows from the scan (same as saving).
3. On confirm, the chosen slot is copied out of the read image into the working area: the whole 0x3100-byte slot. The slot is also copied into the session snapshot and the pending flag is set (see "Session snapshot and pending flag"). An index of 4 or more copies and applies nothing (steps 1 to 17 below do not run), but the screen still goes on: the hero reset of step 18 runs, the pending flag is set, and play starts with a load of the default start world (key 909) into the exterior buffer. This can happen only when no row of a successfully read file is filled, which the game's own saves do not produce (High).

Apply order. After the slot is copied out, the steps below run in this order (the numbers are the order of the original's load path):

1. Reset the engine state that the slot does not hold (the list is under "What is not saved, and what a load resets"). This is not the world reset of New game and reset, and it does not read slot data.
2. Copy the progress bitmap (0x030, 93 bytes) to the live progress state.
3. Copy the engine block (0x090, 368 bytes, the 92 movie played words) back into the movie object. At the start of the apply the screen effect is also reset, the screen turns white at once (full fade alpha), and the post-load fade-in is armed: after the load, 6 consecutive non-busy passes later, the screen fades in from white over 8 ticks (SPEC-0026, load game; High).
4. Key A (0x024). If it is 0 or more and the reverse lookup finds it, the transition buffer (T) is first given the new area as its area and its resident world is unloaded at once, during the apply (a disc read still running for that buffer is cancelled); then a load of the world key at that index is posted into it, with the current flag 0. The lookup compares the low 16 bits of the key. If it is negative, or the lookup finds nothing (193), no load is posted for it. No error is raised. Confidence High.
5. Key B (0x028). If it is 0 or more and found, the exterior buffer (E) is given its new area and unloaded at once in the same way, and a load of that world key is posted into it, with the current flag 1, so E becomes the current world. A buffer whose key is negative or unknown is not unloaded here. The interior buffer is not touched by the apply; an interior resident at that moment (a load from the pause menu inside a house) is released when the posted transition load runs, without writing its kill block (High). This is applied even when key A was empty or unknown. Key C (0x02C) is not read. Both posts use the plane words -1 and -1, which mean "no named entry point" (see World keys and the world after a load). Confidence High (see "World keys and the world after a load").
6. Set the apply flag. Copy the hero vectors (0x000 position and 0x010 facing) to the pending-placement block, and copy the pet values 0x214, 0x218 and 0x21C into the pending pet type, remaining time and full time. The one apply flag drives both the hero placement and the pet restore (SPEC-0047), at the end of the first pass that sees it.
7. Container A (party): clear it and set its wallet from 0x200. Container B (stash): clear it and set its wallet from 0x204.
8. Re-add the list entries through each container's normal add, in this order: kind 0 (container A and B interleaved, 20 entries each); kind 7 (60 each); kind 8 (14 each); kind 1 (2 each); the tails (2 each, with the cloak step of step 9 for each hero); kind 2 (2 each). Each pair is re-added with its value, and a pair whose value is below 1 is skipped. The kind is not stored separately: the container derives it from the item (Item lists, Load rule).
9. Cloak step, run in the tail pass after hero h's two tails (h = 0, then 1), only when 0x3080 is set: when h = 0, container A gets item 126 with count 1, which fills both heroes' cloak entries; then, if 0x3081 + h is set, hero h's body and cloak entries are swapped, so hero h wears the cloak. When h = 1, container A's tail of hero 1 is added first, and that add takes the cloak off the hero who was selected before the load if that hero has it on: with Tor selected, a cloak worn by Tor is off again at this point (Item lists, Tattered Cloak; High).
10. World tables: write back all 193 T2 records (33 bytes each) and all 193 T1 records (17 bytes each).
11. Sets: write back the five once-per-area sets (0x2EB2 to 0x2F16). Then copy the collected-treasure set (0x2F2F) and the held-map set (0x2F4F) into their live sets and unpack them into the collected table and the held-map flags, switching the dig sites in the resident worlds (Treasure sets).
12. For each hero h = 0, then 1:
    a. Reset the hero's status timers to -1 (all 14), reset its status display, and set its action state to 1.
    b. Status restore: for status index 0 to 13, read the saved float, truncate it toward zero to whole seconds, and pass the four-word record (index, seconds, -1, -1) to the hero's status-apply method, which sets the timer to seconds x 60 ticks (Status timers; SPEC-0036).
    c. Set the hero's four status words from 0x8E0 + 4h, 0x8E8 + 4h, 0x8F0 + 4h and 0x8F8 + 4h (Hero status words).
    d. Luck: set the hero's luck to 0, then add the value at 0x208 with the clamp 0 to 24. Both heroes therefore receive the same value (High).
    e. Maxima: set the hero's maximum health and maximum magic by the rules under Hero maxima and restore, using 0x20C and 0x210 for hero 0 and 0x30BC and 0x30C0 for hero 1.
    f. Current values: set the current health from 0x860 + 4h, then the current magic from 0x868 + 4h. Each is clamped to the maximum set in step e: a value above the maximum becomes the maximum. There is no lower bound; a saved zero or negative value is stored as it is (High).
    g. After the current values (step f) and before the equipment words, the hero's cached outfit index (+0x156C) is set to -1, so the outfit model is loaded again. Equipment: pass the words at 0x30A4 + 12h + 4i (i = 0 to 2) to the hero's equip setter, with the cue flag 0 (Equipment Mote words).
13. Active hero: the outgoing hero's act resources are released first (every load does this). Then, if the value at 0x020 differs from the currently selected hero, the active hero is switched to that index directly (High): after the transition-busy wait the hero pool is rewound, that hero's resources are reloaded, its creation routine runs (state 1, statuses cleared again, so the statuses restored in step 12 for that hero are lost), the selected pointer is set and the camera is bound to it. This is not a swap request: the swap mode, the partner's state and the in-progress flag are not consulted, and no swap task, sound or flash runs. When the saved index equals the selected hero nothing is reloaded. So a slot saved in Act 2 (index 1) loaded from a fresh boot (Tor selected) brings Roberta in even though the mode is only set in step 16.
14. Count table: copy the 191 bytes at 0x2FBB into the item-count object.
15. Options: copy the 32 bytes at 0x3084 into the live options block, then run the options apply step. It sets only the three gains, the three knob positions and the first pad's inversion flags; Vibration reaches the pad through the per-pass sync, and +0x0C and +0x10 are not applied (see Options block).
16. Swap mode: set the hero swap mode (SPEC-0053) from 0x307C. A slot saved while the mode locks the party to Roberta therefore loads locked to Roberta.
17. The selected hero (and the pet, if one is live) is moved to the spawn vector of the world that is still current, with no hero switch, and the camera is reset. The player never sees this: the posted loads and then the end-of-pass apply place the hero again. The apply sets the restart point from the hero vectors (step 6), places the hero, and clears the flag.
18. Hero reset, on every load from the load screen and on Continue (High): each hero with health above 0 is set to action state 1; a hero with health of 0 or less gets the default death instead (SPEC-0055). Then the selected hero is set to state 59, the arrival state (SPEC-0055; the load screen's start-of-play step then asks for state 1, and the post-load fade-in of step 3 sets state 59 again, SPEC-0026). Last, the on-screen script counter (SPEC-0023 section 31) is hidden; its value and colour are kept.

Hero placement after a load (High). The hero is placed at the saved vectors by the end-of-pass apply, not at load time: at the end of the first frame-loop pass that sees the apply flag, the hero's restart point is set to vector A (slot bytes 0x000 to 0x00F, the position) and vector B (0x010 to 0x01F, the facing), the hero and the camera are placed there, both stored vectors are overwritten with (0, 0, 0, 1) and the flag is cleared (see "Restart point and the end-of-pass apply"; SPEC-0040 owns the movement component).

Load screen timing. The load screen starts the load scan, waits pass by pass for it (the busy record 15 stays up at least 123 passes), then shows the picker; confirm starts the copy-out. Apart from the busy-box minimum there is no fixed number of passes (High).

Refusals and checks: the read must raise no general failure and return exactly 0xC400 bytes, otherwise record 14 shows (High). A slot index of 4 or more copies nothing. There is no checksum.

Load picker on a card removal: unlike the save picker, the load picker still draws its rows and reads Cross on the one pass that finds the card removed (High).

Fields applied on load are the ones named in the steps above. The display-only fields (location name, date text, progress tier byte), key C and the guard byte 0x2FAA are not applied; they are rebuilt on the next save. The 66 untouched bytes listed under Layout are not applied.

### World keys and the world after a load

Confidence: High (Open question 81 resolved).

- The world objects of the three buffers hold their key in their first word. At save, key A is the world in the transition buffer (T), key B the world in the exterior buffer (E) and key C the world in the interior buffer (I), each as a saved id.
- On load:
  - key A, when found, posts a load into T with the current flag 0;
  - key B, when found, posts a load into E with the current flag 1, so E is current;
  - key C is never read, so a save made in an interior would resume in the saved exterior and transition pair, with the saved position and facing (the interior's coordinates) applied there; no door and no exterior start point is used. Play never produces such a save: no interior has a save point and the pause menu cannot save (R-0375);
  - both posts use the plane words -1 and -1. The first plane word is the entry-point index of the world being entered; -1 means "no named entry point" (High; Open question 89 resolved). The posted worlds are entered in the end-of-pass world-change step, T first and then E. On entry with no named entry point the hero (and the camera with it) is placed at the world's first start point: the position and facing of entry 0 of the world's start-point list, or the zero vector when that list is empty. In the same step, right after the entries, the apply flag is seen and the hero is placed again at vectors A and B (Restart point and the end-of-pass apply). No frame is drawn between the two placements, so the start-point placement is never visible. If the saved point is on transition ground, the normal ground search finds it in the first pass that runs it, and T becomes current at the end of that pass, after its draw (SPEC-0026).
- The world index of each world is set from its key when the world is entered (Where it lives on the disc).

### What is not saved, and what a load resets

High unless noted.

- Never in the slot:
  - the partner hero's position;
  - the interior world (key C is unused);
  - the game clock and play time;
  - level-module data words, which a reloaded module restores to its disc values (SPEC-0030);
  - the lock-chest table and switch-group progress (per world, rebuilt at world load; SPEC-0048);
  - world items lying in the world and taken placements: they respawn at region load unless a veto applies (carry limit, once-per-area set, held map, or equipment that is not an upgrade; SPEC-0021);
  - the pet's live state (only the type, the remaining time and the full time are saved);
  - the camera and the music;
  - the quick-item selection marker of each hero (SPEC-0021). A load and a new game do not touch it either: from a fresh boot no quick item is selected after a load, and a load during a session keeps the marker of the game that was being played. A kept marker shows and works only if the loaded party holds that item (High);
  - the weapon-drawn and shield-raised words and the four quick-panel entries (cleared by the load; Item lists, Load rule);
  - the journal's pending target and the selected map area;
  - the movie queue and the movie return words;
  - the hero action states (set to 1 on load);
  - the status display.
- The load also resets:
  - the movie manager (its queue and return words; the 92 played words are then copied from the slot) and the game-flow timer pair (zero and 1.0), with the game-flow flag set to 1;
  - the screen effect, with a 0-frame white fade-out (SPEC-0026, flag G);
  - the camera play state and the camera focal word (512);
  - the ten projectile pools;
  - the four held-item model slots (their loaded item models are released and the slots cleared);
  - the 17 boot-time attack and effect objects;
  - the two shared effect pools (every live effect is dropped);
  - the level-script blackboard (SPEC-0030): all of it is zeroed, so every stored message reads as absent after a load;
  - the camera, which is initialised again.
- The load does not run the world reset. Every saved live object is overwritten from the slot, and every other object is rebuilt when the posted T and E loads run.
- What stays when a key is empty: a load whose key A is -1 or unknown posts nothing into T, and the E load releases E only. A transition or an interior that was resident then stays in memory, with the state it had in the game being left, until the next load into T (High).
- Edge case: an important item that lies dropped in an interior when a load is confirmed there is given to the party when the interior is released (SPEC-0021, Important-item give). That release comes after the party was filled from the slot, so the item ends in the loaded party. Items lying in T and E are given before the party is cleared and are lost (High for the order; not run in the original). In detail:
  - When: the interior is released by the posted T load, after that load's transition wait and just before it reads the disc, so once per load. There is no pickup message or sound, and the give respects the carry limit of the item (SPEC-0021).
  - An important item that already ran out its lifetime in that interior was given to the party at that moment, but its record stays attached until its slot is used again. It is therefore given a second time at the release, here to the loaded party (High from the code; surprising).
  - Doubled or lost: nothing that the slot holds can be lost. The loaded party can gain an item that the save did not have. For an item with a carry limit of 1 the party still ends with one; only an item with another limit (8, 70, 78, 79, 80 and 82) can end one higher than the save.
  - When key A is empty or unknown, T and the interior stay resident, and both give their important items to the loaded party later, at the next load that releases them.
  - Quitting to the title releases all worlds first, so a load from the title brings nothing in. Continue after a death in an interior behaves like the load above.

#### The complete list: saved, kept until the area unloads, never kept

High. "Unloads" means that the world buffer is released: a load into it, or the interior jobs for T and I (SPEC-0006, World buffers and transitions). The exterior stays resident during an interior visit and while the hero is on the neighbouring transition, so everything in the second list survives both in the exterior. A transition is released when an interior is entered or left.

1. **Remembered in the save** (and carried from area to area):
   - place: the hero's position and facing, the transition and exterior worlds;
   - heroes: which one is active, the swap mode, current and maximum health and magic, luck, the 14 status times in whole seconds (the active hero's are lost when the load changes the active hero; Loading, step 13), the four status words, the worn weapon, shield and outfit, the cloak (with the loss on Tor; Item lists), the three equipped Motes;
   - items: both containers (party and stash) with counts and wallets, and the 191 item counts;
   - story: all game flags and the 92 movie played words;
   - once-only things: the five once-per-area item sets, the collected table (opened lock chests, opened element-sealed chests, dug treasure sites; the one lock chest of pack 822 has key 0 and is never remembered, SPEC-0048) and the held treasure maps;
   - enemies: the kill bits of all 193 areas. The bits of the current and the second world are stored by the save itself; other worlds count only if their bits were stored when they were released (SPEC-0006, Kill memory);
   - breakables: the broken bits of all 193 areas. They are saved and restored, but on the disc data they change nothing a player sees: a broken breakable is back, whole and with its drop, after its area is loaded again (SPEC-0048, Start mode and reset);
   - the petpet's type, remaining time and full time;
   - the options.
2. **Remembered until the area unloads** (never in the save; a load rebuilds them, except in a transition or interior that stays in memory because the transition key is empty, above):
   - breakables broken, disabled or made unbreakable; breakable chain stages; the state of a seal or a fuse, and the gas ring;
   - movable blocks: their position, footprint patch and active word. A block is built from the disc again at every world load, so a pushed block is back at its start; a solved block puzzle is remembered by game flags only (SPEC-0048, Movable blocks);
   - the lock table, trigger states, running script threads, script hooks and level-module words;
   - placed objects: shown or hidden, clip and pose, doors, lifts and plates moved by scripts, display and collision masks. A level script sets them again from the game flags when its world loads;
   - items lying in the world: placed items not taken yet, items taken (a taken placed item is back after a reload unless a veto applies), drops and coins;
   - characters: a released enemy's position and facing in its record, loaded script regions, and kills in a world that is released without a store.
3. **Never remembered**:
   - a released living enemy's health, state and patrol progress, even while its area stays loaded (it returns at full health);
   - debris, projectiles, blasts and running effects;
   - the partner hero's position, both heroes' action states and targets, the weapon drawn and the shield raised;
   - the camera, the music, open dialogs, prompts and the journal's selection;
   - play time and the clock. The date and time in a slot are only shown on its row;
   - an interior: no save point is in one, and its key is not read.

Two things last for the session and belong to none of the three: the level-script blackboard (it survives area changes and is cleared by a load, a new game and a quit to the title; SPEC-0030) and the quick-item marker (above).

### New game and reset

A new game (start index 0 to 8) writes no slot. It runs the world reset first, which:

- clears both item containers and their wallets (0x200 and 0x204), then adds the new-game kit to the party inventory through the normal add (SPEC-0021, Sources, New game);
- clears the 191-byte count table;
- clears the 93-byte progress bitmap;
- clears table T1 and table T2 (all 193 records each);
- clears the five once-per-area sets and the two live treasure sets;
- sets each hero's current and maximum pools to the start values: Tor 150 health and 90 magic, Roberta 120 health and 150 magic (current equals maximum);
- sets luck (+0x15EC) to 0 for both heroes;
- resets the status timers to -1 for both heroes;
- runs the engine's world reset.

The kit's Golden Negg is consumed by the add as a stat-up item, and the set and pool resets that follow undo its once-per-area bit and its stat-up, so a new game holds no Golden Negg and starts at the start pools (High; the kit is given first, then the sets are cleared, then the pools are set; SPEC-0021).

The kit that stays is Farmer's Clothes (119) x1, Red Juppie (150) x3 and Purple Juppie (149) x3. Farmer's Clothes is a real entry in Tor's body slot of the category-5 list (the kind-5 entry of hero 0 in the container tail, below), not an empty default; every other equipment entry, both cloak entries and all Mote words start empty (SPEC-0021, Starting equipment; High). A save made right after a new game therefore writes the pair (119, 1) in the hero 0 pair of container A's tail, and a count of 0 in the hero 1 pair.

Then:

- Index 0 (plain new game): sets the two start-key globals to -1, so the start worlds fall back to world key 691 (saved id 11) in the transition buffer and world key 909 (saved id 602) in the exterior buffer, which is current. The start-key globals hold -1 in the boot program's data, and every store to them (new game index 0 and the title state) writes -1, so every start that reads them falls back to these two defaults; a rebuild can drop the globals (Open question 67 resolved; High). Sets flag 707 (0x2C3) and no other flags.
- Indices 1 to 8: sets flag 707 for every index. Runs the stage events listed for those indices in SPEC-0035 section 5. Each event sets its flag only when the runtime stage table has a matching entry; that table is not in the boot program. Indices 1, 4 and 5 call the hero-switch routine (a request to swap to hero 1 for index 1 and to hero 0 for indices 4 and 5; nothing happens when that hero is already selected), the same routine that index 0 calls with hero 0. The cue calls in these indices reach a function that returns at once; it does nothing for any of its callers and no pointer to it is stored, so these calls play nothing and a rebuild plays no cue here (Open question 68 resolved; High). On every pass the new-game page also draws its queued text lines and adds their total height to the page's layout word (+0x20C of the front-end screen object); this is screen layout, not game state (Open question 72 resolved; High).

The title screen's start press does the same as index 0 (same two start-key stores, hero 0, flag 707) and also sets the hero swap mode to 0 (Tor only); the start-point picker's index 0 leaves the swap mode as it was (High).

The world reset also sets both heroes' action state to 1, sets each hero's cached outfit index (+0x156C) to -1, empties the live collected-treasure table flags and held-map flags, drops the petpet, resets the movie manager and the camera play state, and runs the same projectile, effect and attack-object resets as a load (High).

A new game does not reset the options block.

A fresh game has no pet. In play a petpet joins when the hero feeds a wild petpet (SPEC-0047, Acquisition); a pet in a loaded slot is restored at scene start. A new game writes no pet. It does not write the pet type id (0x214) or the two pet times (0x218 and 0x21C); those fields keep the empty-slot template values from start-up.

### Hero maxima and restore

The slot stores each hero's live maximum health and maximum magic, in the words named in the field map (0x20C and 0x210 for hero 0, 0x30BC and 0x30C0 for hero 1). It holds no experience and no level. Growth comes from stat-up items (SPEC-0036, Hero growth). On load, each maximum is taken from the first of its rules that applies, in the order below. The fallbacks use the caps and start values of SPEC-0036.

1. Tor health: if the word at 0x20C is from 1 to 500, the maximum is that word. Otherwise the maximum is 500.
2. Tor magic: if the word at 0x210 is from 1 to 300, the maximum is that word. Otherwise it is 300.
3. Roberta health: if the word at 0x30BC is from 1 to 400, the maximum is that word. Otherwise, let X be the word at 0x20C. If X is from 1 to 400, the maximum is 120 + 20 x T, where T = trunc((X - 150) / 25). Otherwise it is 400.
4. Roberta magic: if the word at 0x30C0 is from 1 to 500, the maximum is that word. Otherwise, let Y be the word at 0x210. If Y is from 1 to 500, the maximum is 150 + 25 x T, where T = trunc((Y - 90) / 15). Otherwise it is 500.

Current values. Each hero's current health and current magic are then restored from 0x860 + 4h and 0x868 + 4h, after the maxima are set, by the hero's current-value setters, which clamp only from above: a saved current value above the maximum is stored as the maximum, and any other value (including zero or a negative value) is stored unchanged. For a hero, the notifications of the maximum and current-value setters only re-arm the HUD bar change timer (SPEC-0023). This settles the question whether a slot word holds the current values (Open question 64). [High]

- The Roberta fallbacks (rules 3 and 4) read the hero 0 words (0x20C and 0x210), not Roberta's own words, and accept them only when they are above 0 and not above Roberta's own cap. Reproduce this cross-hero reading as written here (High).
- Truncation drops the fraction toward zero. So the health fallback is below 120 only for X from 1 to 125 (X = 126 to 149 gives T = 0 and 120; X = 100 gives 80; X = 1 gives T = -5 and 20). The magic fallback is below 150 only for Y from 1 to 75 (Y = 76 to 89 gives 150).
- Synthetic checks: words 0x20C = 275, 0x210 = 210, 0x30BC = 0 and 0x30C0 = 0 give Tor health 275, Tor magic 210, Roberta health 220 (T = 5) and Roberta magic 350 (T = 8). Words 0x20C = 600 and 0x30BC = 0 give Tor health 500 and Roberta health 400. Words 0x20C = 300 and 0x30BC = 0 give Roberta health 240 (T = 6). Words 0x20C = 100 and 0x30BC = 0 give Roberta health 80 (T = -2).

Round trip (High; Open question 66 resolved). When a hero's own stored word is from 1 to its cap, it is passed unchanged to the maximum setter, which also sets the current value to it before step f restores the current value. A save and load therefore round-trips the maxima. The banded form is used only on Roberta's fallback (rules 3 and 4), when her own word is 0 or above her cap.

- All the numbers in the rules are growth words, read at runtime: the starts at 0x319BC0, 0x319BC4, 0x319BC8 and 0x319BCC, the gains at 0x319BD0, 0x319BD4, 0x319BD8 and 0x319BDC, and the caps at 0x319BE0, 0x319BE4, 0x319BE8 and 0x319BEC (Where it lives on the disc).
- The fallback's reference and step are not fixed constants. They are Tor's start word and Tor's gain word: reference 150 (0x319BC0) and step 25 (0x319BD0) for health, reference 90 (0x319BC8) and step 15 (0x319BD8) for magic. Roberta's start (0x319BC4, 0x319BCC) and gain (0x319BD4, 0x319BDC) give the 120 + 20 x T and 150 + 25 x T forms.
- A stat-up Negg raises every hero's maximum by that hero's gain with no cap check (SPEC-0021). A maximum above its cap therefore becomes the cap on the next load. A word of 0 (the empty template) also becomes the cap for Tor, and the fallback for Roberta.
- The HUD bar change timer is set to 240 ticks when a maximum changes, when a current value changes (from the maximum just set), and when a saved current value above the maximum is clamped (SPEC-0023, section 4).

### Lookups

- Forward lookup (world key to saved id): search the key table (part 1) for the world key, compared as a 16-bit signed value against each 32-bit entry, in index order. Return the saved id at the same position in part 2 (read as a signed 16-bit value and widened; every table id is positive or zero). If no entry matches, the result is -1 (High). The save writer stores the result as a full 32-bit word for each of the three header keys, so a key with no entry is written as 0xFFFFFFFF (see Edge cases).
- Reverse lookup (saved id to world key): search the value table for the saved id. Return the position of the first match. If no entry matches, the result is 193 (not found).
- Keyed record search (High; D666): a memory-card job requests a directory listing for the selected folder, with capacity for 16 entries in 0x40-byte records; the returned entry count is stored with that listing. The file-read job checks those entries in order against its request key, which is the zero-terminated file name text (`savegame.01`) held in a 20-byte field. Each comparison is the standard bounded text compare over at most 20 bytes, so it matches when the two names agree up to their zero terminators (bytes after a terminator are not looked at; there is no case folding), and the job proceeds only when some entry matches and the folder entry count is nonzero. This is a runtime card-job result, not part of the save-file payload. (Open question 46 resolved.)

### Text conversion for name fields

Confidence: High for the byte ranges. There are two helpers, and they return different kinds of code.

- Single byte (used only for the card header title). A text is converted one byte at a time. Each byte's 16-bit result is written byte-swapped, then a zero code ends the field. The single-byte rule:
  - bytes 0x20 to 0x2F, 0x3A to 0x40, 0x5B to 0x60 and 0x7B to 0x7E: the two-byte code paired with that ASCII value in the run table;
  - digits: the digit base code plus (byte minus 0x30); upper-case letters: the upper base code plus (byte minus 0x41); lower-case letters: the lower base code plus (byte minus 0x61);
  - any other byte (control codes, 0x7F, bytes 0x80 and above): the result is 0 and an error message is logged.
- Two-byte text (first byte, then second byte). The result is an ASCII value, not a glyph code. Nothing calls the routine that converts a whole two-byte string (it would replace the string with a fixed 7-character placeholder at data address 0x323900 at the first pair that gives 0), so the game never uses this direction; only an import would.
  - First byte 0x82: a second byte from 0x4F to 0x59 gives the second byte minus 0x1F (the digits for 0x4F to 0x58; 0x59 gives the colon); from 0x60 to 0x7A gives the second byte minus 0x1F (the upper-case letters for 0x60 to 0x79; 0x7A gives the left square bracket); from 0x81 to 0x9B gives the second byte minus 0x20 (the lower-case letters for 0x81 to 0x9A; 0x9B gives the left brace). Any other second byte gives 0.
  - First byte 0x81: the 33-entry run table is searched for the entry whose second byte matches. The result is that entry's ASCII value; no match gives 0.
  - Any other first byte gives 0 (unmapped).

### Import (optional feature)

An import reads an original card's `savegame.01` (0xC400 bytes) from the card directory `BASCUS-97367-0`. It checks the file size and then reads slots with the same layout. The saved world ids are converted with the reverse lookup. The source format of the card (raw card image or folder export) is not determined (Open question). The card result rules above (not found, unformatted, directory, query result) apply to the import as they do to a load.

## Edge cases and error handling

- **Wrong file size**: a card file whose read does not return exactly 0xC400 bytes, or whose read raises a general failure, is refused on load with record 14 (Load failed; Retry / Cancel load). Reproduce this check. Example: a file of 50,175 bytes shows record 14.
- **Load with a slot index of four or more**: nothing is copied or applied, but play still starts: heroes reset, pending flag set, default start world (key 909) posted into the exterior buffer (Loading, step 3; High). A rewrite may instead ignore Cross, as a marked deviation.
- **Card not found**: the save scan shows record 4 and the load scan record 13, each with Retry and Cancel; nothing is written and nothing changes (Card results, 1).
- **Unformatted card**: the save scan offers a format (records 2, 20, 21; record 24 on failure), and after a good format the save goes on with no overwrite question. On load an unformatted card shows the "no save data" record 11, not the unused "unformatted" record 12 (High).
- **Directory missing on save**: the directory and its support files are created, then the icon file and the save file are written (Card results, 3).
- **Query failure**: in the dormant card path only, a failed query request ends it without a message and without a retry (High).
- **Card gone in the picker**: the save and load pickers check the card every pass. A card that is removed, or swapped for another card, counts as removed and shows record 4 (save) or record 13 (load). Retry, or Cancel then No, scans again; Cancel then Yes leaves the screen with no cue and no write or load (High).
- **Write that fails**: record 6, or record 3 for insufficient space. Only record 3 has the card watch, so record 4 replaces it when the card is gone; record 6 has no watch and waits for an answer even with the card out. Retry never rewrites in place: every Retry and every No in the write job ends with "not saved", the screen rescans the card and shows the picker, and the player must pick the slot again. The snapshot and the pending flag were already set when the write started, so they stay, and a game-over Continue later uses that snapshot (High; Session snapshot and pending flag).
- **No checksum**: a damaged slot loads without complaint whenever key A is not -1 (the only value the picker treats as empty). A damaged world id can load the wrong world or none.
- **Save with a world key that has no entry** (including an empty world buffer): the header key is written as -1 (0xFFFFFFFF). On load a negative key posts no world load (Loading, steps 4 and 5). A slot whose key A is -1 shows as "Empty" and the load picker skips it, even though the rest of the slot was written (High).
- **Duplicate keys**: world keys 1391 and 1414 each appear twice in the key table, with different saved ids. The forward lookup returns the first match in index order: key 1391 gives id 10024, and key 1414 gives id 10045 (High for the table values and the first-match rule, which the forward lookup scans from index 0 and stops at the first match; Open question 8).
- **Saved id 0**: only key 678 (entry 0) has saved id 0, so the reverse lookup of id 0 has one match.
- **Not found on load**: a saved id that matches no entry gives the not-found index (193). No load is posted for that key, and the other key is still applied (Loading, steps 4 and 5). The original does not refuse the slot. A clean implementation may refuse the slot, but it must say so.
- **Empty slot choice**: Resolved. When all four slots have key A = -1, the load picker starts at cursor 4, outside the four rows; Up or Down cannot move it to a filled slot, and Cross copies nothing but still starts play (Loading, step 3). This follows the load-picker rules in SPEC-0035, Behavior 7.1–7.2 and Open question 24. (Open question 18; High.)
- **Picker row text follows the key only**: a slot with key A = -1 shows the "Empty" text in its row even if its name field holds other text. A filled slot whose name field is empty shows a blank first line: the row routine draws the name field and the date field as stored, with no fallback text for an empty field; only the exact -1 key substitutes the text "Empty" and an empty date line (High; D666).
- **Status timers on save**: any timer that is not 1 tick or more (inactive at -1, or run out at 0) is saved as 0.0 (see Status timers). Do not truncate on save. On load the original truncates the saved value toward zero to whole seconds before the hero's status-apply call, so an inactive status comes back with its timer at 0 (not -1), statuses 8, 9 and 10 included; only codes 6 and 11, which the hero's method ignores, stay -1. Reproduce the truncation: a status with under 1 s left is lost on load. One visible effect: a health-regeneration timer (12) restored as 0 makes a later magic regeneration (13) give +2 MP on every tick (SPEC-0036, Edge cases).
- **Current values above the maximum**: a saved current health or magic above the restored maximum is clamped to the maximum on load (Hero maxima and restore).
- **Luck (0x208) out of range**: a saved value above 24 is restored as 24, and a value below 0 as 0, on both heroes (Loading, step 12d).
- **Options**: the options block is written on save and copied back on load (Loading, step 15). A clean implementation applies the saved block when a slot is loaded and keeps the player's live settings otherwise.
- **Unmapped bytes**: keep 0x08D to 0x08F, 0x307A to 0x307B, 0x3083 and 0x30C4 to 0x30FF unchanged when rewriting a slot (66 bytes in all). A save must not zero bytes it does not understand. The engine block at 0x090 to 0x1FF (the movie played words) is copied from and to the movie object and must also be kept byte for byte.
- **Unread card or fresh card**: when the save scan did not read the file, the three slots other than the chosen one are the empty template, and the written file carries those bytes (Saving, step 5). The scan does not check its own read: on a formatted card with the save folder, a save file that cannot be read gives four empty rows, and the next save writes empty slots over the other three slots (High).
- **Petpet type with no kind**: the no-pet value -1 (0xFFFFFFFF) removes any petpet at scene start, and a saved type with no kind spawns no petpet on load (SPEC-0047).
- **Body-outfit tails**: the 16-byte tails at 0x520 and 0x840 hold the kind-5 (body outfit) item pairs of hero 0 and hero 1, not equipment Mote words. Do not write Mote words there.
- **Cloak flags (0x3080, 0x3081, 0x3082)**: on load these flags have no effect unless 0x3080 is set. A slot with 0x3081 set and 0x3080 clear loads the tails without adding item 126 and without the swap. Item 126 itself is never stored in a list (kind 9 is not saved); only the flags carry it.
- **-4 in the card jobs.** The value -4 is handled differently in each job because it is the card library's per-call result: for the folder create it means the folder already exists (event 0x13), for the delete it means not found (treated as already absent), and for the change to the save folder before a write it means path not found (event 0x11). None of the three is inverted (Shared rules; High).
- **Free-space shortfall on create.** A create when the card has fewer free blocks than the save needs raises event 0x15 and creates nothing (Create directory job, step 1, third check). A card with no card type or no format stops at the earlier checks (0x0C or 0x0E) first.
- **Short write.** A write call that returns any byte count of zero or more counts as success, even when the count is below the size asked for (Write job, step 3). The load scan's exact-size check (0xC400 bytes) is the only size test.
- **Dispatcher failure.** A step that answers busy keeps the index where it is and runs again on the next pass. A failed step ends the whole list with the job state word 4, and the dispatcher raises 0x16 when the step raised no code of its own; after the last step the state word is 3 (Save job dispatcher; High).
- **Two helpers, two kinds of code.** The single-byte rule returns a two-byte glyph code; the two-byte rule returns an ASCII value. Do not mix the two in one name field (High).
- **Unmapped name bytes.** A byte with no mapping is written as code 0. Code 0 is also the name terminator, so the name ends there. Printable range is 0x20 to 0x7E only; every other byte, including 0x7F and all high bytes, maps to 0 (High; D656).
- **Two-byte conversion failure.** Resolved (D656): there is no failure path and no fallback string. The converter handles every source byte of the fixed title (whose length is taken up to its terminator), maps each byte to one glyph code by the table rules, and writes a zero code after the last one. The only odd case is a byte outside the printable range (below 0x20 or above 0x7E): it gives code 0 and a diagnostic line is printed, and because 0 ends the zero-terminated copy into the header title field, the title ends there. The fixed game title is all printable, so this never happens in play (High).
- **Entry while busy.** The save or load entry returns 1 and changes nothing (High).
- **Save-point ties and overflow.** Of two save points at equal squared distance, the lower list index is chosen. A region with more than 8 save points keeps the first 8 (High).
- **Save points outside the world pack's own region.** Kind-4 records in sub-regions are never checked (none exist on disc) (High).
- **Save-point cue emitter.** For zero-flag save points (all on disc) the cue 0xA8 emitter comes from the other branch's unset index, so in practice the cue starts with no emitter position; SPEC-0031 gives the quirk and the clean-side choice. The audible effect is a flat, centred, looping hum at full cue volume whenever the hero is within 15 units, with no distance fade (Save points, step 3; High for the rule and the content, Medium-High for the silence in pack 1080).
- **Restart point is the hero's, not the save point's.** Saving at a save point records where the hero stands and the way it faces; the save point's own position and facing are not used. Saving does not move the hero, so after the save screen closes the hero is still within 5 units and the prompt shows again (High).
- **No save point in an area.** 105 world packs with an embedded region have no save point. There the step finds none: no glow is placed, no cue plays and no prompt shows (High for the step).
- **Cancel confirm after the write prompts plays the save cue.** "Cancel save?" (record 9) answered Yes inside the write job, after record 7, 10, 3, 6 or 4, ends the job with "saved", so the save screen plays cue 0xA9 and returns to play although nothing was written. The same Yes in the save scan or in the save card-gone job leaves with no cue. Reproduce it, or document the deviation (High).
- **Insufficient space only without the folder.** Insufficient space is reported only when the save folder is missing; overwriting an existing save never needs free space (High).
- **Swapped card.** A card that is not the card seen before counts as removed, in the picker check and in the card watch of a question box (High).
- **Single card slot.** Only card slot 1 is used: text variable 0 is always 1, and the game never looks at the second card slot (High).
- **Record 19 is effectively unreachable.** It needs a general failure after a check that reported no problem (High).
- **No success texts.** The game never shows a save, load or format success box (records 8, 16 and 23); a good save plays cue 0xA9 and a good load goes straight into the world load (High).
- **Picker move sound.** The picker plays its move sound on every Up or Down press, even when the cursor cannot move (SPEC-0035 section 7.1; High).
- **Busy text minimum.** A busy record stays up at least 123 passes (about 2.05 s), even when the card is quick (Card message records; High).

## Test vectors

- Slot offsets: slot 0 at 0x0000, slot 1 at 0x3100 (12,544), slot 2 at 0x6200 (25,088), slot 3 at 0x9300 (37,632). The file ends at 0xC400 (50,176).
- Slot index: index 3 is accepted (slot at 0x9300). Index 4 is refused: no copy and no slot data applied (the load screen then starts play at the default start world, Loading, step 3).
- Card wait: with a card call still pending in asynchronous mode, the wait helper returns 0 and the job stays in its state. Once complete, the helper returns nonzero and places the call's result in its output.
- Card rules, synthetic: no card gives record 4 in the save scan and record 13 in the load scan, and no write; an unformatted card gives the format offer in the save scan and record 11 in the load scan; directory present gives the save-only request (one step); directory missing gives the three-step request (create folder, `icon1.ico`, save), each a 136-byte block.
- Empty template, the floats at 0x00C and 0x01C are 1.0; the other bytes of 0x000 to 0x01F are 0. Bytes 0x024 to 0x02F: all 0xFF (three -1 keys). Bytes 0x2F6F to 0x2F74: `E m p t y` then 0x00. Byte 0x2FAB: 0x20.
- Hero 1 status timers start at 0x8A8. That is hero 0 status timers (0x870) plus one 56-byte block (0x38).
- Unlabelled option handlers (synthetic): with +0x0C = 0, Left gives 2; with +0x0C = 2, Right gives 0; with +0x0C = 1, Right gives 2. For +0x10, a new press of Left or Right changes 0 to 1 and 1 to 0; holding it changes nothing more.
- Progress flags: a slot with byte 41 set to 0x10 has flag 332 set and no other flag in that byte. Flag 332 tests as set; flag 333 tests as clear.
- Status timer on save: a status with 90 remaining ticks is written as 1.5 (90 x 1/60, float32). A status with 0 remaining ticks and an inactive status (live value -1) are both written as 0.0.
- Status restore record, synthetic: a saved value of 1.5 gives a record value of 1 second (truncated), followed by -1 and -1, so the timer becomes 60 ticks. A saved value of 0.0 gives a record value of 0.
- Status restore, synthetic: a saved poison of 35.9 s gives a poison timer of 35 x 60 = 2100 ticks. A saved 0.0 gives 0 (inactive; the timer is 0, not -1). A saved 0.9 s gives 0 (the status is lost). A saved confusion of 20.0 s is not restored (the hero's method ignores code 6). A saved immunity to poison of 0.5 s truncates to 0 and sets timer 9 to 0 (inactive).
- Reverse lookup with a synthetic table: keys [700, 701], ids [0, 5]. Lookup of id 5 returns position 1. Lookup of id 9 returns 2 (not found). Lookup of id 0 returns position 0 (first match).
- Forward lookup with the same synthetic table: key 701 returns id 5. Key 702 (absent) gives the not-found result (-1, stored as 0xFFFFFFFF).
- Forward lookup on the boot program's table: key 1391 returns id 10024 (first match, entry 166). Key 678 returns id 0 (entry 0).
- Reverse lookup of 9999 (an id in no entry) on the boot program's table: 193 (not found).
- File size check: 50,176 bytes is accepted; 50,175 or 50,177 bytes is refused.
- Progress tier from scene setup: a slot whose progress bitmap has only flag 220 set (byte 27 = 0x10) has tier 2. Adding flag 248 (byte 31, bit 0 = 0x01) gives tier 3. Adding flag 332 (byte 41, bit 4 = 0x10) gives tier 4. Act-start stages 2, 3 and 4 set flags 220, 248 and 332 (SPEC-0053, section 3.7).
- Date text with synthetic fields (month 3, day 5, year 26, hour 7, minute 4): the pattern gives ` 3.05.26  7:04` (month, day, year). 20 October 2026 at 22:13 local time gives `10.20.26 22:13`.
- Item-list capacities (synthetic check): kind 0 has 20 entries, so entry 20 does not exist in that kind. The 98 entries of one container's kind blocks total 98 x 8 = 784 bytes (0x310). The next block starts 0x320 bytes after the first (0x220 to 0x540), which leaves the 16-byte tail at 0x520 to 0x52F. Kind 7 begins at 0x2C0, 0x2C0 - 0x220 = 0xA0 = 20 x 8 bytes after kind 0.
- Slot spacing: slots 0 to 3 start at 0x0000, 0x3100, 0x6200 and 0x9300. A save to slot 2 changes only its own slot, bytes 0x6200 to 0x92FF; slots 0, 1 and 3 keep their bytes. A slot index of 4 or more is outside the four-slot layout.
- Petpet fields: a save with pet type 703, remaining time 27000 and full time 27000 writes 703 at 0x214, 27000 at 0x218 and 27000 at 0x21C (little-endian). A save with no petpet writes -1 (0xFFFFFFFF), 0 and 0. A save with a live petpet whose remaining time is 0 writes -1, 0 and its full time. 0x10C takes no petpet value: it is word 31 of the movie played words and is written from the movie object.
- Equipment slot word: hero 1, slot index 2 is the four bytes at 0x30B8 to 0x30BB (0x30A4 + 12 + 8).
- Container tails: the hero 1 pair of container A's tail starts at 0x528. The hero 0 pair of container B's tail starts at 0x840. They hold the body outfit entries (kind 5).
- Luck (0x208): a saved value of 30 (a damaged slot) is restored as 24 on both heroes. A saved value of 7 is restored as 7 on both heroes.
- Cloak flags: with 0x3080 = 1, item 126 is added once with count 1 on load (both cloak entries receive it). With 0x3080 = 0 and 0x3081 = 1, no item 126 is added and no swap runs.
- Current health restore, synthetic: saved maximum health 275 and saved current health 300 (0x860). The restored current health is 275.
- Current magic restore, synthetic: saved maximum magic 60 and saved current magic 90: restored as 60. A saved current health of 0 with maximum 275 is restored as 0 (no lower bound); a saved current health of 120 is restored as 120.
- Dispatcher, synthetic: a list of two step records, the first reports done. The index goes from 0 to 1. If the first step reports not done, the index stays at 0.
- Create directory, synthetic: the checks pass and the create call returns -4. The job raises event 0x13 and writes no file. The create call returns 0: `icon.sys` and the 100-byte file `BASCUS-97367-0` are written.
- Create directory, synthetic: block count 10 with free-block count 9 raises event 0x15 and creates nothing.
- Delete, synthetic: a delete call returning -4 or 0 ends the job as done and logs a diagnostic line (text not given); -5 fails it. A change of folder returning -4 fails the job.
- Write, synthetic: a write-call result of 0 counts as written. A change-of-folder result of -4 raises event 0x11; a write-call result of -4 raises no event of its own, so the dispatcher adds 0x16.
- Engine block round trip, synthetic: a save followed by a load returns the same 368 bytes at 0x090 to 0x1FF, whatever those bytes contain.
- Movie played words, synthetic: after movie-table index 5 has played, a save writes u32 1 at 0x0A4 (0x090 + 4 x 5) and 0 at the words of movies not yet played. After loading that slot, HasMoviePlayed(5) is true and HasMoviePlayed of an unplayed index is false.
- Gains and load: fresh boot, Audio page never opened: gains 1.0 each. Load a slot whose volumes are 75, 40 and 100: gains 0.75, 0.40 and 1.0, and the knobs move to match; the Vibration value reaches the pad gate on the next pass.
- Header transfer: the 964 bytes from header offset 0x040 to 0x403 inclusive. 0x403 minus 0x040 plus 1 is 0x3C4 (964).
- Name codes: the letter A in a name field is the code 0x8260, stored as bytes 0x82 then 0x60. The text "AB" stores 0x8260, then 0x8261, then a zero code. The letter a is 0x8281 (bytes 0x82, 0x81). The digit 0 is 0x824F (bytes 0x82, 0x4F).
- Two-byte text, first byte 0x82 and second byte 0x60: ASCII 0x41 (A). first byte 0x82 and second byte 0x81: ASCII 0x61 (a). First byte 0x83: 0 (unmapped).
- Single byte 0x0A (line feed): code 0 and an error is logged. The name "AB" followed by that byte stores two codes and then a zero code, so the name ends after B.
- Entry, synthetic: state 0 with a nonzero mode returns 0 and moves to state 1. An entry while the state is 2 returns 1 and does not change the state. A request the validator rejects returns 2, sets state 4 and status 0. Mode 0 runs the job inside the call and returns 3.
- Name lengths, synthetic: the size word at 0x34 is 10 and the words at 0x38 and 0x3C are zero. Name fields 2, 3 and 4 then each take 14 bytes.
- Save success: after the write job reports done and the message box is idle, a card state word of 0 plays cue 0xA9 (index 169, save complete) and the save screen returns code 0x0B4. No pass count is involved.
- Save failure: the same point with a card state word of 1 (not saved) sets the stage to 0; the next pass starts a new card scan, and the picker shows again. The pending flag stays set.
- Save cancel: Triangle in the slot picker writes nothing, plays front-end menu sound 6, clears the music overrides and returns front-end code 0x0B4 (play).
- End of a frame-loop pass with the apply flag set to 1: the hero's restart point becomes (vector A, vector B) (slot bytes 0x000 to 0x00F and 0x010 to 0x01F) and the hero is placed there once. Afterwards the apply flag is 0 and both stored vectors read (0, 0, 0, 1). With the apply flag 0, the restart point is not changed and no placement is made.
- Camera at placement (High): restart position (0, 0, 0), facing (0, 0, 1) and the up vector W = (0, 1, 0) put the camera at (0, 2.5, −10). Restart position (10, 0, 5), facing (0.6, 0, 0.8): camera at (4, 2.5, −3).
- Save points (synthetic; all flags 0, normal play means game-state code 0 and no in-play menu sub-state). Distances are given first, squared distances in brackets; the tests compare squared distances.
  - Three save points at distances 20, 4 and 4 (squared 400, 16 and 16), indices 0, 1 and 2: the zero-flag choice is index 1 (the tie with index 2 goes to the lower index), and the glow moves there. 16 < 225, so cue 0xA8 plays; 16 < 25, so the "Save Game" prompt shows. A Square press edge with the hero idle sets the restart point to the hero's position and facing and opens the save screen with stage 0 and cursor 0.
  - One save point at distance 10 (squared 100): cue 0xA8 plays (100 < 225); no prompt (100 is not below 25); the away flag is set to 1.
  - One save point at distance 15 exactly (squared 225): no cue and no prompt (both tests are strict); the glow still sits there; the away flag is set.
  - One save point at distance 5 exactly (squared 25): cue 0xA8 plays; no prompt (25 is not below 25); the away flag is set.
  - Distance 3 (squared 9), Square pressed while the hero is attacking (busy): cue plays, prompt shows, the save screen does not open and the restart point is unchanged.
  - Distance 3 (squared 9), Square pressed while an interior enter or leave sequence runs (game-state code 6): cue plays, no prompt, the screen does not open, and the away flag is not touched.
  - Save point and a talk candidate, both 3 units from the hero, hero idle, Square press edge: the save screen opens and the talk callback starts in the same tick; the caption drawn on that pass is "Talk".
  - Save point and a book station both in range, hero idle: "Save Game" is shown, "Read Book" is not; a Square press opens the save screen only, and the pending book stays set.
  - A save point with flag 1 at distance 3 and Square pressed with the hero idle: the save screen opens, but the restart point is not changed.
  - Square held down for several ticks within 5 units: only the tick with the press edge opens the screen.
- Load world, on the boot program's key table: a slot with key A = 10024 and key B = 9999. The reverse lookup of 10024 gives entry 166, so a load of key 1391 is posted into the transition buffer. The reverse lookup of 9999 gives 193 (not found), so no load is posted into the exterior buffer. With key B = -1 no lookup is made and no load is posted into the exterior buffer.

Card jobs (synthetic; Circle answers 1, Triangle answers 0):

1. Save to an empty slot on a card that holds a save: Cross on slot 2 (key A -1) shows record 10. Circle (Yes): record 5 for at least 123 passes, the write succeeds, cue 0xA9 plays and the screen returns to play.
2. The same with slot 0 filled: Cross on slot 0 shows record 7 (overwrite). Triangle (No): nothing is written; the next pass rescans and the picker shows with the cursor where the player left it. The pending flag is set (it was set at Cross).
3. A fresh unformatted card, save: record 2; Circle; record 20; Circle; record 21 for at least 123 passes; the format succeeds; the picker shows four "Empty" rows. Cross on slot 0: no question, record 5, the folder and icon files are made, the file is written, cue 0xA9.
4. Card removed while the save picker is up: on the next pass record 4. Triangle (Cancel save): record 9. Triangle (No): rescan, and record 4 again while the card is out. Circle on record 9 (Yes): return to play, no cue.
5. Write fails because the card is pulled during record 5 (for a reason other than space): record 6, which has no card watch. Triangle (Cancel save), then Circle on record 9 (Yes): cue 0xA9 plays and the screen returns to play, with nothing written (quirk).
6. Boot with no card: record 1; Triangle (Continue): the start countdown follows (front-end code 0x258). Boot with a formatted card that has less than the needed space and no save folder: record 0. Boot with an unformatted card: no message.
7. Load with an unformatted card: record 15 for at least 123 passes, then record 11. Triangle (Cancel load), then Circle on record 17 (Yes): the load screen is left with no load.
8. Load with a file of 50,175 bytes: record 14.
9. Box answer: a record labelled Retry / Continue. Circle gives 1 (Retry), Triangle gives 0 (Continue); both in the same pass gives 1.
10. Event set: raise 21, then test 21 gives 1 and test 22 gives 0. A failed request with an empty set ends with code 22 set. Raising -1 or 24 changes nothing.

Save and load round trips (a save then a load gives the same state; synthetic values at real table positions):

1. World indexes, from the boot program's key table: key 678 is 0, 691 is 5, 909 is 68, 1174 is 127, 1391 is 166, 1414 is 179 and 1433 is 192. T1 rows start at 0x900 + 17n: 909 at 0xD84, 1391 at 0x1406. T2 rows start at 0x15D1 + 33n: 909 at 0x1E95, 1391 at 0x2B37.
2. Kill memory: in world 909, the character records with kill bits 0 and 9 are killed. The save writes T2 bytes 0x1E95 = 0x01 and 0x1E96 = 0x02. After a load and a re-entry into 909, those two records stay unbound and every other record binds. Unstored kill (High): kill the record with kill bit 3 in transition 691 (world index 5), then stream a different transition into the transition buffer from the exterior, then save: 691's row (0x15D1 + 33 × 5 = 0x1676) keeps bit 3 clear (byte 0x1676 bit 3, mask 0x08), and record 3 binds again when 691 is next loaded (SPEC-0006).
3. Broken breakable: in world 678, the breakable with script index 5 is broken. The save writes byte 0x900 = 0x20. After a load, world 678's setup applies that entry's start mode: mode 1 gives state 0, mode 2 gives state 1 with no drop, mode 0 gives state 1. An entry with script index 130 is not recorded.
4. Once-per-area: a Golden Negg bought in world 909 (index 68). The save writes byte 0x2EE4 + 8 = 0x2EEC = 0x10 (bit 4). After a load, a second Golden Negg in 909 is refused, and one in 1174 (index 127: byte 0x2EE4 + 15, bit 7) is accepted.
5. Treasures: maps 3 and 13 held, treasure 13 dug (collected row 213). The save writes 0x2F4F = 0x08, 0x2F50 = 0x20 and 0x2F2F + 26 = 0x2F49 = 0x20; every other byte of both sets is 0. After a load, maps 3 and 13 are held, row 213 is 1, and the dig sites with ids 203 and 213, where resident, are both switched on by their held bits.
6. Movie words: movies 16 and 88 played. The save writes u32 1 at 0x0D0 and at 0x1F0. After a load, HasMoviePlayed(16) is true and the movie queue is empty.
7. Status: a poison with 2100 ticks left is written as 35.0 and restored as 2100 ticks; 2154 ticks is written as 35.9 and restored as 2100; 54 ticks is restored as 0; an inactive status is written as 0.0 and restored as 0, not -1; a confusion is never restored.
8. Maxima: Tor 225 and 135 with Roberta 180 and 225 all round-trip. Roberta words 0 with Tor 225 and 135 give Roberta 120 + 20 x 3 = 180 and 150 + 25 x 3 = 225. A Tor health word of 525 (above the cap) gives 500.
9. Luck 7 is written as 7 and restored as 7 on both heroes. Luck 30 (a damaged slot) is restored as 24 on both heroes.
10. Equipment: hero 0 words (-1, -1, 0x54). Hero 0's slot 2 word is at 0x30AC. After a load the word is 0x54. If it differed before the load, equipment-panel timer 2 is 240. No cue plays.
11. Cloak: hero 1 wears the cloak over outfit 130. The save writes 0x3080 = 1, 0x3081 = 0, 0x3082 = 1, and A tail hero 1 (0x528) = (130, 1). On load, outfit 130 is added, item 126 is added once, then hero 1 swaps: hero 1's body entry is 126 and its cloak entry is 130. With the cloak owned and not worn, 0x3080 = 1 and 0x3081 = 0x3082 = 0; after a load both cloak entries hold 126 and each hero wears its own outfit.
11a. Cloak on Tor: Tor wears the cloak over outfit 123, Roberta's outfit is 130. The save writes 0x3080 = 1, 0x3081 = 1, 0x3082 = 0 and A tail pairs (123, 1) and (130, 1). Loaded with Tor selected: Tor's body entry ends as 123 and his cloak entry as 126, so he stands without the cloak. Loaded with Roberta selected: Tor's body entry ends as 126 and his cloak entry as 123, so he wears it.
12. Stash: during Act 2, with the party wallet 40 and the stash wallet 500, the save writes 0x200 = 40 and 0x204 = 500. After a load and then the Act 3 start, the wallet is 540.
13. Swap mode 1: 0x307C = 1. After a load, a switch to Tor is refused (SPEC-0053).
14. Keys: T = 691 and E = 909 give 0x024 = 11 and 0x028 = 602. After a load, 691 is in T and 909 is in E, with E current. Key C (an interior id) is ignored.
15. Empty pair: a kind-0 entry with no item and count 0, over an old slot id 50, leaves 0x220 = 50 and writes 0x224 = 0. After a load, nothing is added.
16. Count table: item 40 has count 0. The hero touches one: the announcement shows the first-find panel and the count becomes 1. A second item 40 is given while that panel is still up: the announcement is skipped and the count stays 1. After the panel closes a third one is picked up: the count becomes 2. An item whose count is already 255 stays at 255.
17. Load placement: a slot with key B for a world whose start-point list holds entry 0 at (10, 0, 5) and vector A at (40, 2, -8). In the world-change step the hero is first set at (10, 0, 5), then at (40, 2, -8) with facing B in the same step. The first drawn frame shows the hero at (40, 2, -8).
18. Create checks: device information with card type 1, formatted 1, free blocks 50, and a save record that needs 60: event 0x15, nothing created, job state word 4. With free blocks 60 and the folder-present word 1: event 0x13. With free blocks 60, the folder-present word 0 and a create result of -4: event 0x13. With type 0 the first check stops at 0x0C, even when the card would also lack space.
19. Write job: the folder change returns -4: event 0x11, state word 4, no 0x16. The open returns -2: no event from the job, so the dispatcher raises 0x16. The write of 0xC400 bytes returns 0x8000: success, the step result is 0x8000.
20. Delete job: the delete returns -4: done, as if deleted. It returns -2: state word 4 with event 0x16.
21. Paths: a write of the save file makes "/BASCUS-97367-0" the current folder and then opens the file by its bare name; there is no "/BASCUS-97367-0/" plus name string.
22. Header: bytes 0x040 to 0x043 of the header are 0x50, 0x53, 0x32, 0x44 ("PS2D"); those bytes are the first four of the folder's `icon.sys`, which is 964 bytes long.
22a. Header source text: bytes 0x41C to 0x436 hold the 27 characters of `Neopets: The Darkest Faerie` and bytes 0x437 to 0x43A are zero. The title at 0x100 is 27 two-byte glyph codes followed by a two-byte zero (56 bytes, 0x100 to 0x137). Bytes 0x408 to 0x415 hold `BASCUS-97367-0` and 0x416 to 0x41B are zero.
23. Dispatcher: a list of create folder then write, where the create step fails with 0x15: the write record never runs, the job state word is 4, and only code 0x15 is set.
24. Save scan file-read sequence: a folder-change result of -2 raises event 0x10, -4 raises 0x11, and another negative result raises 0x0C. An open result of -4 raises 0x10. A read result of -3 raises 0x12 and 0x16; another negative read result raises 0x16. A close result raises nothing, and the job still answers done.
25. Starting equipment (disc ids): a save written right after a new game holds, in container A's tail, hero 0's pair (id 119, count 1) and a count of 0 for hero 1, and the general list holds 150 x3 and 149 x3. Loading it adds 119 through the normal add: Tor's body entry holds 119 and the outfit is 0. A save written right after the Act 2 start holds, in container A's tail, a count of 0 for hero 0 and hero 1's pair (127, 1); container B's tail holds hero 0's pair (119, 1) if Tor had not replaced his outfit.

## Open questions

Numbers of removed questions are not reused.

1. **Status restore on load**. Resolved: each saved value, truncated toward zero, goes to the hero's status-apply method as whole seconds (Status timers; SPEC-0036, Status apply; High).
2. **Fourth slot label**: Resolved: there are four usable save slots and the fourth row is slot index 3, built from its own slot's text; "Game 1" to "Game 3" are a leftover of a front-end page that nothing opens, and no reserved slot is known (High; SPEC-0035 Open question 45).
3. **Lists A and B and the categories**: Resolved: container A is the party inventory and container B the stash; the value is the entry's count, and the kinds are as in Item lists (High).
5. **Per-world 256-bit state**: Resolved: bytes 0 to 31 of each T2 record are the 256 kill bits of one world (SPEC-0006, Kill memory), not a player-state bitmap (Per-world tables; High).
6. **Unlabelled fields**: Resolved: every field has an owner and a meaning in the field map (High).
8. **Duplicate and zero ids**: Resolved (High): the forward lookup scans the 193 key entries from index 0 upward and returns the saved id of the first entry whose key equals the sign-extended 16-bit input; it never looks past a match. Only key 678 has saved id 0, so the reverse lookup of id 0 has one match. Test vector (synthetic): if keys at indexes 5 and 90 were both K, the lookup of K returns the id stored at index 5; a key found nowhere returns -1.
9. **Options: volume groups**: +0x14 is Music, +0x18 is Sound effects and +0x1C is Voice. Each is a float from 0 to 100, scaled by 0.01 and clamped to 0 to 1 for its gain. Each is shown on its slider knob, with UI element ids 0xCE, 0xCF and 0xD0 (High for the knob ids, the apply step and the labels: each slider handler writes its own field and the apply step pairs each field with the gain and knob named above; D666). They do not send sound cues. A new game does not write the options block (see New game and reset). The live block is filled with the defaults at start-up (SPEC-0026).
10. **Audio apply after load**: Resolved: the apply sets only the three gains, the three knob positions and the first pad's inversion flags; +0x0C and +0x10 are copied but not applied (Options block; SPEC-0035; High).
12. **Save screen controls**: Resolved (D666; High, confirmed in the save and load screen routines): the slot picker uses the logical input mapping in SPEC-0035, section 4: 0x1000 Up, 0x4000 Down, 0x40 Cross confirms and 0x10 Triangle backs out. The card question boxes use bit 0x20 Circle (answer 1, cue 0x98) and bit 0x10 Triangle (answer 0, cue 0x99), as recorded above (High).
13. **Directory suffix**: Resolved: the product code and the `-0` string join with nothing between them, giving `BASCUS-97367-0` (High).
14. **Import source format**: a choice for the rewrite's import feature, not a game fact (unknowable from the disc). Default (rewrite choice): accept an extracted folder.
15. **Card icon and metadata**: the contents of `icon1.ico` and `icon.sys` are platform card metadata that the game does not define (unknowable); the import feature does not need them.
16. **Date field order**: Resolved: month, day, year, then hour and minute, in local time converted from the console clock (Location, date and progress; High, D666).
17. **Unmapped bytes**: the exact unmapped bytes are 0x08D to 0x08F, 0x307A to 0x307B, 0x3083 and 0x30C4 to 0x30FF (66 bytes). The rest of the slot is mapped in the field map. No reader or writer touches them in this build; default (rewrite choice): copy them unchanged on load and save (unknowable beyond that).
18. **Empty slot choice**: Resolved: when all four slots are empty, the load cursor is 4, outside the row range; Cross copies and applies nothing but still starts play (Edge cases; Loading, step 3; High).
19. **Scene modes 2, 3 and 4**: which callers pass each mode (SPEC-0053). Answered: they are the act-start setups of Acts 2, 3 and 4 (SPEC-0053 section 3.7).
20. **Progress tier meaning**: any use of the tier other than the save display field (none is known). Answered: the tier is the act number (Progress tier; High).
21. **Unformatted-card handling**: Resolved: the reachable save scan offers a format and the load scan shows record 11; the two other unformatted-card paths are dormant (Card jobs; High).
22. **Card-operation state words**: the stage, request, active and clear-only words (zero at boot) and the mode word (1 at boot). Resolved: nothing in this build sets the request words, so the card paths that use them are dormant (High).
23. **Card operation direction and mode meaning**: Resolved: the mode is a wait policy (0 runs the job to its end inside the entry; nonzero returns while it is pending), and the direction is given by each step record's kind (read, write and so on; Save job dispatcher). A nonzero mode also records event 0x0B during validation of a card-check step (High).
24. **Save file transfer structure**: Answered in part: the card staging object points to the complete 0xC400-byte four-slot array and gives that full size to the write job. The boot-side job makes one data request to the card service per write operation, then polls for completion. The directory setup picks one of two 136-byte requests (create folder, icon and save, or save only; open question 38). Whether the external card service splits that write into multiple physical card transfers remains open. D666: the game side is now fully pinned: the save file's data record holds a pointer to the whole four-slot array and the size 0xC400, the icon file's record holds the loaded icon resource and the size 49,858, and each write job hands its record's pointer and size to the card library in one call. How the console's card library breaks that call into card pages is library behaviour that is not in the game's own code or on the disc (unknowable from the game code; no effect on a rebuild).
25. **Trigger of the card load step**: Resolved: no code calls it and no pointer to it is stored in the boot data, so it never runs (High). It would clear a "card loaded" word, load a slot, refill both heroes and set the selected hero to state 59. Also answered: nothing calls the second save routine, so it is dormant in this build (High); it refreshes slot 0 only, writes the whole array, asks no question and passes no staging buffer (High; Saving, unformatted card).
26. **Overwrite prompt**: Resolved: yes; the save write job asks record 7 when the chosen slot held a game, record 10 when it was empty, and nothing on a card formatted in the same scan (Saving, step 4; High).
27. **Where card messages appear**: Resolved: every card job and the records it shows are under Card message records and Card jobs as the player sees them; there is no separate save-error screen (High).
29. **Diagnostic log destination**: Resolved (High): the log routine formats the text, collects it in a line buffer of 126 characters (the buffer restarts when full), and on each newline hands the line to the development-kit debug console channel of the system. Nothing is drawn on screen and nothing is written to the card, so no log line reaches the player. A rewrite may drop these lines.
30. **Petpet fields**: Resolved: the type is at 0x214, the remaining time T at 0x218 and the full time F at 0x21C; with no petpet, or T below 1, the type is written as -1 (0xFFFFFFFF) (Slot field map; High). No petpet value goes to 0x10C and no pet routine uses it; it is word 31 of the movie played words, which every save and load copies (Engine block).
31. **Equipment slot ids**: Resolved: the three words per hero at 0x30A4 are the armour, shield and weapon Mote words, and the tails at 0x520 and 0x840 are body outfit entries; do not write Mote words to the tails (Equipment Mote words; Item lists; High).
32. **Record loop**: the save writer rebuilds only the chosen slot. The four-slot loop at 0x3100 steps is a reset to the empty template, run before each card scan. Saving steps 3 and 5 state the correct behaviour. Resolved (proactive (open close-out)): the other three slots are the bytes the pre-picker save scan read from the card file, or the empty template where the file was not read (Saving, step 5 and Edge cases; High).
33. **Hero order of the item containers**: Resolved: neither container belongs to one hero; only the tails and the kind 1, 2 and 5 entries are per hero, through the item's owner field (Item lists; High).
34. **Shared 368-byte block at 0x090 to 0x1FF**: Resolved: the 92 movie "played" words, one u32 per movie-table index (Engine block; High).
35. **Item container counters**: Resolved: 0x200 is the party Neopoints wallet and 0x204 the stash wallet (Item lists; High).
36. **0x2FBB count table**: Resolved: one byte per item id 0 to 190, raised by one by each item-obtained announcement, capped at 255 (Count table, luck and swap mode; Open question 88; High).
37. **Array fill during the scans**: Resolved: both scans reset the slots and fill the array with a read-file request; only the load scan checks the read: after the read it accepts the file only when no general-failure event was raised and the stored byte count is exactly 0xC400, otherwise it shows record 14, while the save scan starts the read only when the folder listing is non-empty and no general-failure event is set, and goes straight on without looking at the outcome (Card jobs; High, D781).
38. **Card write block choice**: Resolved: both choices are 136-byte requests; they differ in their step lists (save only, or create folder, icon and save). Each file write issues one data call and then waits for it. The external card service and its physical packet sequence are not on the disc's boot program (unknowable from our data; see open question 24). (High)
39. **Overwrite flag**: Resolved: it is the chosen slot's present flag (key A 0 or more before the rebuild), which picks record 7 or record 10 (High).
40. **Item 126 grant and the cloak flags**: Resolved: item 126 is the Tattered Cloak; 0x3080 marks it owned and 0x3081 or 0x3082 worn by hero 0 or hero 1 (Item lists, Tattered Cloak; High).
41. **Card query result meaning**: Resolved: the dormant path reads only the request's completion value, 1 when every step succeeded and 0 when one failed; the query job's own rounds are under Card operation state machine, Card query job (High).
42. **Negative operation results**: Resolved for the file-read machine (see Card operation state machine, which gives the per-state mapping; High). In its path or file lookup poll -2 maps to event 0x10, -4 to 0x11 and other negative results to 0x0C. In its open poll -4 maps to 0x10 and other negative results write no code. In its read poll -3 maps to 0x12 (and 0x16 is raised as well) and other negative results map to 0x16. The close poll writes no code. These are job- and stage-specific branches; the external card-library meanings of -1 to -9 are defined by the console's card library, not by the game (unknowable from our data; the rewrite uses only the branches above and treats any other negative result of a job as that job's generic failure, a rewrite choice) (Card jobs; High for the branches, D781: every state of the read job was re-read).
43. **Planner codes**: Resolved: the planner is the request validator, and its codes 0 to 11 are request-building errors with no player-visible effect (Request validator; High, D781; code 11 is the asynchronous case).
44. **Callers**: Answered: the planner is the request validator, run on each request before the card layer (Open question 48), and the card operation state machine is the read-file job of the save and load scans (Card operation state machine; High).
45. **Status code meanings**: Resolved: 0x0C no card, 0x0D not the same card, 0x10 no file found, 0x11 path not found, 0x12 file corrupted, 0x16 general failure (Event codes; High).
46. **Keyed record search**: Resolved: the records are the card query's folder listing (0x40 bytes each, at most 16), and the read job compares the first 20 bytes of each entry's name with the 20-byte file name of its data record, stopping at a zero byte as a bounded text compare does (Card operation state machine; High for the search and for the compare stopping at zero; D666: the compare routine is the program's standard bounded text compare).
47. **Job event codes (0x0C, 0x0E, 0x11, 0x13, 0x15).** Resolved: they are bit numbers of the one 24-code event set (Event codes; High).
48. **Dispatcher kinds.** Resolved: 0 card query, 1 create folder, 2 read file, 3 and 4 write file, 5 delete, 6 not implemented, 7 format, 8 new-card check (Save job dispatcher; High, D781).
49. **Meaning of -4.** Resolved (D781, High): -4 is the card library's per-call result, so its meaning depends on the call; every game-side test of it is one of six listed in Shared rules, and none is inverted. The read job's states 4 and 6 and the delete and create jobs were re-read against the code: each rule in the table and in Card operation state machine holds.
50. **Dispatcher end and failure.** Resolved: busy keeps the index; done advances it and the state word becomes 3 after the last step; a failure stops the list with state word 4 and raises 0x16 when no code was raised (Save job dispatcher; High).
51. **Create checks.** Resolved: no card (device information +0x10 is 0) gives 0x0C, unformatted (+0x14 is 0) gives 0x0E, free blocks (+0x18) below the save record's need (+0x840) give 0x15, and the save record's folder-present word (+0x404) of 1 or more gives 0x13, tested in that order (Create directory job; High).
52. **Create job and the directory branch.** Resolved: the create-directory job is that step; after the folder it writes `icon.sys` (the 964 header bytes) and the 100-byte file named like the folder, and the next steps write `icon1.ico` and the save file (Create directory job; High).
53. **Job tests and the transfer poll rule.** Resolved: the jobs use one shared wait step (still running, finished, or no call pending, which fails the job) and then test the call's own result (Shared rules; High).
54. **Write open value.** Resolved: 0x203 is the card library's create flag (0x200) plus read-write (3) (Write job; High).
55. **Path joining.** Resolved: there is no joining; each job makes "/" plus the 20-byte folder name the current folder, then uses the bare file name (Shared rules; High).
56. **Other delete results.** Resolved: any result other than zero or above or -4, at the change of folder or at the delete, fails the job with no event of its own, so the dispatcher raises 0x16 (Delete job; High).
57. **Present-flag polarity.** Resolved (High): the writer's present flag is the sign bit of key A (0x024); the picker rows and the starting-cursor search treat only -1 as empty, while Loading treats any negative value as empty. The only negative value the game writes is -1 (the empty template, or a forward-lookup miss), so the rules agree on every slot the game makes. Default for a damaged file (rewrite choice): treat any negative key A as empty and write -1 for an empty slot.
58. **Writer capacity groups.** Resolved: per container the writer fills kind 0 (20), kind 7 (60), kind 8 (14), kind 1 (2), the tail (2) and kind 2 (2), the load order, 100 entries filling the 0x320 bytes (Item lists; High).
59. **Glyph use.** Which font or glyph set draws the two-byte codes, and whether the game reads the card name fields back; the import feature may need this. Resolved (D666; High): the glyph tables and conversion rules are in Name text and glyph codes; the game never reads the title glyph codes back (they are written once into `icon.sys`, which the game never reads), and the in-game picker draws the plain-text location and date fields, so no in-game font draws those two-byte codes; the console's own browser does.
60. **Header tag.** Resolved: the tag is the fixed signature of the console's save-description file; header bytes 0x040 to 0x403 are written as `icon.sys`. The load does not read it: the game has no read path for that file (Card save header; High, D666).
61. **Count of 100.** Resolved: it is the byte size of the built-in file written into a new save folder under the folder's own name; the file holds 100 zero bytes (Transfer sub-machines; High).
62. **Header extent and the source text.** Resolved: the 964 bytes from 0x040 to 0x403 are the `icon.sys` file, written in one write job; the text at 0x41C is the source of the title at 0x100, which the console's browser shows (Card save header; High, D666). The game puts the fixed game title `Neopets: The Darkest Faerie` at 0x41C, and the folder name `BASCUS-97367-0` at 0x408, both once when the card header is set up; no other value is ever stored there (High).
63. **Which helper the display uses.** Answered for the observed paths: the picker reads the saved location and date strings directly, and its row drawer renders the stored location glyph codes (SPEC-0035, section 7.1; SPEC-0022, Fonts). The card-browser title is written once from its fixed ASCII source through the single-byte name-field conversion; the game does not read that `icon.sys` title on load (Card save header, Open question 60). The two-byte text helper is not shown on either path. The two conversions are never mixed: the header builder is the only caller of the single-byte one, and nothing calls the two-byte one. (High; font identity is specified in SPEC-0022.)
64. Resolved: **Current values on load**: the current health and magic are saved at 0x860 and 0x868 (hero 0 then hero 1), and restored after the maxima, clamped from above only (a value above the maximum becomes the maximum; no lower bound) (High).
65. **Save prompt opener.** Resolved: the save screen (front-end record 18) opens only from a Square press near a save point (Behavior, Save points; SPEC-0035 section 7.3). High.
66. **Banded maxima.** Resolved: an own word from 1 to its cap is the maximum, so the maxima round-trip; the banded form is only Roberta's fallback, built from Tor's start and gain words (Hero maxima and restore; High).
67. **Start-key globals.** Resolved: every store writes -1 and the data value is -1, so every start that reads them uses the defaults 691 and 909 (New game and reset; High).
68. **New game cue calls.** Resolved: the target returns at once and is never reached through a pointer, so these calls play nothing (New game and reset; High).
69. **In-game clock and play time.** Resolved (High): the slot holds no clock and no play time. The calendar and the two play-time totals of SPEC-0007 are never saved and never restored. The save writer reads none of them, every byte of the slot that it writes is in the field map, and the 66 unmapped bytes are neither written nor read (question 17), so no second save path can carry a counter. The slot picker shows no play time for the same reason. Test vector: play 30 minutes, save, quit to the title and load: the calendar and totals continue from their values at the quit, not from the save.
70. Answered: the area-manager word (0x307C) is the hero swap mode; see SPEC-0053 (save and restore under Count table, luck and swap mode).
71. **Negative status timers.** Resolved (High): a live status timer is only ever -1 (after a reset or a clear) or 0 or more. The per-tick count-down touches a timer only while it is 1 or more, so it stops at 0, and the status apply sets a timer only when the new tick count is 0 or more (a negative duration other than the default -1 changes nothing; SPEC-0036, Status apply). The save writes 0.0 for every timer below 1 tick, so a save made by the game holds no negative status time. Test vector: a timer of 3 ticks reads 2, 1, 0 and then stays 0; its saved value is 0.0, and a cleared timer also saves 0.0.
72. **Pending increment.** Resolved: +0x20C is the layout word of the front-end screen object; the routine adds the height of the text lines it draws. It is not game state (New game and reset; High).
73. **Options fields +0x08, +0x0C and +0x10.** +0x08 is Vibration (0 or 1, default 1). It gates rumble through the pad input and is not an audio setting (High for the store and for the gate, see the Options block table). For +0x0C, a menu handler decrements on Left (wrapping 0 to 2) and increments on Right modulo 3; for +0x10, a menu handler toggles the value on a new press of Left or Right. These state transitions are established. Resolved (High): neither field can be reached from any shipped screen. The front end's two dispatch tables (node predicates and screen states, SPEC-0035) have a getter and a handler for each of the three toggles and a handler for each of the three volumes, but no slot for the +0x0C cycler handler, the +0x10 toggle handler, or their getters, and no other table, call or address constant in the program names them. A UI node can only name a table slot, so no disc data selects them, and the level scripts import no option function. No code reads either value for any purpose. Their meaning is not encoded anywhere (unknowable). Default if unresolved (rewrite choice): keep both words at their defaults (1 and 0), copy them through load and save unchanged, show no row for them and never read them. (High for the transitions and for the reachability; Low for meaning.)
74. **Hero value at 0x208.** Resolved: it is luck, always equal for both heroes; the save stores Tor's value, and the load sets each hero to 0 and then adds it with the clamp (Count table, luck and swap mode; SPEC-0021; High).
75. **Save offsets of the treasure bitsets**: Resolved: the collected-treasure set is at 0x2F2F and the held-map set at 0x2F4F, 32 bytes each, LSB-first (Treasure sets; High).
76. **Default options in an empty slot.** Resolved (proactive (open close-out)): the empty-slot template is right: an empty slot's options block is zero. At start-up the default-writing routine is run for each slot, but the empty-slot fill then zeroes the whole 0x3100-byte slot, so the defaults do not survive (High). Only the live block holds the defaults.
77. **Save-point object.** Resolved: a save point is a kind-4 record of the world pack's own character region (SPEC-0006), handled by the region's per-tick step, with no level host call (Behavior, Save points). High.
78. **Format flow.** Resolved: only the save scan formats (records 2, 20, 21, and 24 on failure); the load scan never does (Card jobs, Save scan; High).
81. **World entered after a load.** Resolved: the exterior (key B) is current after a load, and key C (the interior) is written but never read (World keys and the world after a load; High).
82. **Away flag.** Resolved: write-only. No code reads the word, and its getter has no caller and no stored pointer (Save points; High).
83. Resolved: **World update while the save screen is open.** The world is frozen (game-state code 9 from the pass after the Square press; SPEC-0026), the card job advances as a mask-3 global task, and a second Square press cannot reopen the screen (High).
84. **Square conflict.** Resolved: one Square press both opens the save screen and acts in the hero's chooser in the same tick (Per-tick step, Order against the hero's Square handling; High).
85. **Camera basis vector.** Resolved: W is the constant up vector (0, 1, 0, 0) at data address 0x3932E0, set once at boot (Restart point and the end-of-pass apply; High).
86. **T2 byte 32.** Resolved (D666): the last byte of each 33-byte kill memory row is only ever moved by the two block copies (the world's live 33-byte block to the row and back). The kill test and the kill set address bits 0 to 255 only (bytes 0 to 31), and no other instruction of the program loads or stores a byte at that offset of the world record. The row starts at 0 (new game and boot), so the byte is 0 in every game-made save, and nothing depends on it. A rewrite may store it as 0 or keep it unchanged; no meaning is encoded (High for the facts, no further meaning exists).
87. Resolved: **Interior save points.** None of the 60 save-point packs is an interior: 50 are exteriors and 10 are transitions (678, 686, 691, 699, 706, 851, 861, 1079, 1395, 1396). The interior buffer is empty whenever a save point is used, so key C is never needed to restore the hero's world, and not reading it changes nothing in play. (High)
88. **Count-table increment.** Resolved: the item-obtained announcement adds 1 for touch pickups and for both give paths; it is skipped while the announcement shows its first-find panel (Count table, luck and swap mode; High).
89. **Plane words of the posted loads.** Resolved: the first plane word is the entry-point index; with -1 the entered world places the hero at its first start point, and the apply flag moves the hero to vectors A and B in the same step, before any frame is drawn (World keys and the world after a load; High).
90. **Which routine is the "boot check".** Resolved (High): the front-end start state runs only the once-per-session job that shows records 0 and 1 and writes nothing (Card jobs as the player sees them, Boot check). The slot-rebuilding card routine is a different one and nothing calls it.

Settled here: the progress-flag bitmap is saved at 0x030 and restored on load; the options block is restored on load; the status-timer scale is one tick (1/60 s), not a stat multiplier; the status restore applies whole seconds, truncated, through the hero's status-apply method (Open question 1); the slot count is four, with no known reserved slot, and the fourth row needs no label (Open question 2); the save path starts only from the save screen (no autosave and no automatic checkpoint save), and the save screen is opened at save points (open question 65); vectors A and B are the hero's position and facing (Restart point and the end-of-pass apply); a slot index of 4 or more is refused on load; an unknown world key on load posts no world load for that key and does not refuse the slot; the petpet fields are at 0x214, 0x218 and 0x21C (open question 30); the save writer rebuilds one slot, and the four-slot loop is a reset (open question 32); the value at 0x2FBA is the progress tier, not a slot count (High); the per-world kill memory (T2) and broken-breakable sets (T1) are saved (open question 5); the 191-byte count table at 0x2FBB (open question 36, size only); the current health and magic are saved and restored (open question 64); the save write starts at once and the save and load screens wait for the card job with no fixed pass count (Saving, step 6); the fourth picker row is slot index 3 and the "Game 1" to "Game 3" labels are a leftover (open question 2); the card message table is design table 9 from resource 533 (Where it lives on the disc); the camera basis vector W at placement is the up vector (0, 1, 0, 0) (open question 85); every byte of the slot has an owner, with 66 bytes untouched (open question 6); the treasure sets are at 0x2F2F and 0x2F4F (open question 75); the five 25-byte records are the once-per-area sets (open question 6); containers A and B are the party inventory and the stash, and 0x200 and 0x204 their wallets (open questions 3, 33 and 35); 0x3080 to 0x3082 are the Tattered Cloak flags (open question 40); the maxima round-trip (open question 66); 0x208 is luck (open question 74); 0x307C is the swap mode (open question 70); key B is the current world after a load and key C is never read (open question 81); the date text is month, day, year (open question 16); the progress tier is the act number (open question 20); the card messages, the overwrite prompt, the format flow and the quit confirm (open questions 21, 26, 27, 39 and 78); the card event set and the dispatcher kinds (open questions 43 to 45 and 47 to 49); the folder name `BASCUS-97367-0` (open question 13).

