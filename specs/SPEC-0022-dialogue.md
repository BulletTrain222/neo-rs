# SPEC-0022: Dialogue, text and progress flags

- Answers: D1120; D1081 (which scenes and silent talks can be met, worked sequence); D1078 (shares of the repeated rewards); D1079 (line rotation over all modules, fixed partners of scenes, flag 125); D1074 (rewards that can be paid twice, flags the engine uses, draw order of a queued screen message); proactive (open question sweep, round 10); proactive (talk survey); proactive (open question sweep, world and talk); proactive (UI pass); R-0018 (point 3, the prompt icon is centred on its anchor point; see SPEC-0023 Open question 74), R-0093, R-0094, R-0095, R-0195; R-0223 (character counter); proactive (open question sweep, story flags); proactive (open question sweep, script details); proactive (open question sweep, flag watcher re-arm); proactive (open question sweep, round 5); proactive (spec consistency pass); proactive (open question sweep, round 12); R-0255 (the pack 842 reward line; answered from the code and disc data, not run in the original); R-0284 (Stop Climbing on a ladder; answered from the code, not run in the original); R-0287 (when the door-confirm flag is cleared); proactive (talk table disc check 2026-11-29); D112 (carry limit uses the obtained count); D119; D182; D185; D277; D300; D376; D386; D394; D410; D577; D657; D718; D738; D929; D975; D988; D1068 (what a repeated give does, which press moments cause it); D1056 (reveal with Cross held, codes behind the page end, same-text reopen, controller message)
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001). Line tables are read from world-pack resources in the archive; tuning words are read from the boot program's data by virtual address.
- Confidence: per section. Line use: High for the counts. Line table layout and control-code layout: High (true of every line table on the disc). Shared text engine (glyph records, break search, reveal arithmetic, rounding): High. Fonts (descriptors, glyph records, metrics, composite letters): High. Justification rule: High. Dialogue box layout: High. Speaker and choice rules: High (partner block read confirmed, D718). Memory-card and controller messages: High. Reveal rate, paging and release timing: High. Dialogue command kinds (flags, items, stage): High. Progress flag semantics: High for storage and set/clear/test, High for the stage table and the initial state, High for the engine-set flags in the Flags used by the engine table (D718). Quest rows (journal entries, Quests below): High for the fields, the listing gate and the stage (settled in Open questions 16 to 18; D718 aligned this line with the Quests section), Medium only for what a row's flags mean per quest (SPEC-0049 owns those). Which script line is chosen: Medium (the boundary described in Open questions). Text window draw layout: High. Interaction prompts (Square caption, prompt ids, gates, chooser order) and the talk candidate and talk entry: High, also for one press acting in several places. The leap branch tests no button: High. The Action button is Square (logical bit 0x0080, press edge): High. Conversation calls and level lines (LevelMsg, LevelPrompt): High, also for the hero state between two script lines. Dialogue control records (kinds, flag rule, counts): High for the layout, the kinds, the run-pass mask and the counts; kind 0x16 High (its label Medium-High); who each emote kind acts on High; the stale-emote quirk High; kind 0x13's use of the shared world-enable gate High, with the notice (quiet item popup) High and its on-screen look Medium. No spoken dialogue and no run-time lip sync: High (the meaning of face id 0 Medium). Line alignment, the case-insensitive compare, the page stop search and substitution codes: High; the same-text reopen of the box: High (2026-11-09). Screen build guide: High for the box host entry and exit, the draw order, the element positions, the choice screen and the shop refusal texts; also High for the camera during a talk, for the pause press on the pass a talk opens and for which item popup a give inside a line starts (the quiet one; its look is owned by SPEC-0021, Item showcase).

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (correction pass) Reveal and paging item 3 and new item 3b, G12: with Cross held the reveal can step over the first byte of a control code; it then crosses the rest of the code at the fast pace and the text halts for a few updates. The claim that codes take no time holds only when the first byte is met
- (correction pass) Reveal and paging items 4a and 4b, Open question 58: the progress goes on rising after the page end while it is ahead of the shown count; codes of the page before that lie just behind the end can run a second time (14 pages on disc, two of them item gives). The text said no case was known
- (correction pass) Edge cases (Same-text reopen) and Open question 65: the speaker override is cleared and the page stop is searched again at every open; only the choice mode, its labels, the last answer and the last button label are kept. A line whose later page is showing counts as a new text
- (correction pass) Memory-card and controller messages item 5: not every front-end state shows the controller message; in play the lost pad opens the pause page first
- (correction pass) Reveal and paging items 4b and new 4c, Open question 58: what a repeated give behind the page end does. The parcel and the shield stay at one because of their carry limits; only the notice can restart. The old record also survives into later texts, where a Neopoint reward can be paid twice; which press moments cause it
- (correction pass) Reveal and paging item 4c: the pack 893 example cannot happen in play (one follower is shown by no running call, the other needs flag 494, which nothing sets), so it is replaced by a full table of the unlimited rewards that can be paid twice within their pack (reward, following text, share of press moments, when that text can be opened) and by what the player must do
- (correction pass) Flags used by the engine: added flags 364, 220 (second use), 83, 368, 707, the act number stored by a save (332, 248, 220), the item records' own flag, the quest-row flags and the variant-key flags
- (correction pass) G1 draw order: a queued script screen message is drawn first, before the price lines (no running call queues one on this disc)
- (correction pass) Item 4c: the press-moment totals of the two lines and all shares of the table of repeated rewards corrected to the updates a page really takes; meaning of N stated; h marks named for pack 1023 lines 58 and 61.
- (correction pass) Line rotation patterns: every rotating branch of the 163 level modules compared; added the longer cycles of packs 1173, 787, 1066 and 1414, the shape "a, then b" (1133, 1148), the fourth lines of pack 956 that are never shown, how common each shape is, choices that share the counter, branches with the same number, and the case where a carried count makes a talk silent
- (correction pass) Fixed partners: added the table of scenes outside the talks (13 packs) with partner, lines and emote requests; the counts of the talk scenes are unchanged
- (correction pass) Flags used by the engine: added flag 125, whose test routine sits in a table that nothing uses
- (correction pass) Line rotation patterns: the silence after a carried line count exists in packs 758, 1163 and 1251 only and no player can meet it; the six branches with a silent ending are named and other silent talks (842, 1335, 1023, 1300) added
- (correction pass) Fixed partners: the scene listed under pack 678 belongs to 691 (678 and 686 are copies that are never entered); added when each listed scene can be met
- (correction pass) Text window: there are two box objects, the main box and the controller message box, with their start values
- (correction pass) Worked sequence 1: the first page now has 75 characters (25 cannot fill three lines), complete at update 225; the Finish label shows one update after the page is complete
- (correction pass) Open question 14: the dialogue record that would set flag 416 is never shown, so the talk in pack 991 is its only writer in play
- (correction pass) Failed-add note on carry limits: the refusal and sold-out removal follow the obtained count, not the held count.
- (correction pass) The Negg-Tender of pack 1423 is shown as Florin, not Wisdar
- (correction pass) Feeding a petpet from the Square chooser: the quick-item marker must hold one of the ten foods; food that is only carried does not count and the refusal cue plays.
- (correction pass) Fonts: the glyph sheets of fonts 1 and 2 are 256 x 108 texels (sampled as 256 x 128), not 256 x 128.
- (correction pass) Progress flags and edge cases: an out-of-range set or clear leaves the bit map unchanged but is not wholly silent in the original (the notification is still posted, and a set also reads past the cue table).
- (correction pass) Test vectors: the advance of "e" in font 0 is 14 (15 is its quad width); the out-of-range flag vector now matches the Progress flags text.
- (correction pass) Layout: the 0.5 text rounding offset is a code constant; the data word 0x2DD7D8 previously cited for it is the hero's run re-entry hold.
- (correction pass) Quests, Dialogue helper facts and open question 81: the "option list" scan is the quest-row reader of the journal and map page; start flag ids are 29 to 675 and done flag ids 6 to 675 (not 0 to 675); the map marker compares the scene id with the displayed map area.
- (correction pass) Edge cases: code-only page counts corrected (8 code-only last pages, 21 single code-only pages, one empty middle page in pack 1098 line 8).
- (correction pass) Screen build guide G11: the table 9 records without labels also include the three success messages (8, 16, 23).
- (correction pass) Screen build guide G11: the busy card message stays up through the card operation and is cleared after it returns; the 3 passes plus 2.0 s are only the minimum before the operation starts.
- (correction pass) Showing text: the dialogue-text host call (raw string or line record) also puts a hero that is not busy into the talking state, without saving the previous state.
- (correction pass) Morag's line about a ware is never shown.
- (correction pass) The item ask-about never acts on disc: prompt label 9 is never shown, the Square precedence list no longer lets it act, and a door confirm cannot also fire it.
- (correction pass) Chooser order: the ledge-hang "Let go" prompt applies in sub-modes 3, 5 and 6 (hanging, shimmying, corner crossing); the earlier text had the condition the wrong way round.
- (correction pass) Interaction prompt gates and edge cases: a Square press while guarding makes the chooser report "not handled", so L2, L1 and Cross still run that tick before the Square route ends the chain; the input-disabled edge case now matches the game-state gate; the stance-release edge case runs only when the chooser reaches its last step.
- (correction pass) Chooser order: the Read Book step needs a negative book cursor and clears the pending index on every tick it runs, not only on the press; the door prompt itself ends the idle list; a state 25 or busy hero with a closed box has the box cleared even when busy; the caption that blocks later steps is any other than "Feed petpet"; label 15 is named ("Stop Sneaking").
- (correction pass) Conversations and screen guide G2: the hero's talk turn is a 0.1 vector blend (with a side nudge when the partner is behind), not a fixed tenth of the remaining angle per tick.
- (correction pass) Level line calls: an out-of-range LevelPrompt still sets its choice labels (visible only if a box is already open).
- (correction pass) Text window: the list of screens that draw it now includes the pause page, the card wait screen and the shared card and controller message drawer.
- (correction pass) Edge cases and open question 35: the quest scan rejects only the id value -1; the idle-list grab-point leap puts the weapon away (there is no separate press latch), with no effect because it never fires there.
- (correction pass) Re-read of the line table layout, control-code census, font descriptors and glyph records, text layout, alignment, substitution, box layout, reveal, choices, speaker rules, accent rule, variant key check and quest rows against the game code and disc data: no statement changed.
- (correction pass) Re-read of the talk-range constants, the talk entry, the entity voice-set table rows for pack 1098, the emote and command handler bindings, the raw-string and table-line opening, the line alignment shifts and floor, the font sheet textures and the system message table against the game code and disc data: no statement changed.
- (correction pass) Script-prompt flag: the built-in lock-chest and sealed-chest prompts (labels 6, 29, 30) set it too.
- (correction pass) Reveal: the progress restarts only when the shown page differs from the page buffer; the screen guide no longer suggests that reopening the same line keeps the reveal.
- (correction pass) Screen build guide G3: while a script holds the letterbox, the box host still writes the 32-pixel bar heights; only progress and mode are left alone.
- (correction pass) Line alignment: only mode 0 skips the measure. Interaction chooser: it also ends the button chain without a press when a held attack starts an attack or a climb, ladder or ledge-climb entry fires.
- (correction pass) Line alignment: a non-zero alignment mode above 3 still takes the measure (it only applies no shift), instead of measuring nothing; mode 0 alone skips the measure.
- (correction pass) Reward controls: added the item-give control quirk (a count of exactly 18 is changed to 1 before the add request; never met on disc, whose give codes carry counts 1, 3, 6, 10, 11, 50 to 2,500).
- (correction pass) Progress flags, item 5: setting or clearing a level-scoped bit also posts a watcher notification (second slot list, any index of 0 or more, bit written only below 64 with a state block present).
- (correction pass) Second verification pass of the dialogue tables, control-code layout and run passes, substitution codes, command kinds 0x11 to 0x15, choice input, stage table, variant keys and quest rows against the code and disc; no statement needed correction.
- (correction pass) Line use: recounted from every level module with fixed-index calls. 2,570 lines are named by a live call in reached packs, 83 only by live calls in the 17 packs no route loads, 268 only by routines nothing calls or registers (255 and 13 by pack kind), 4,626 by no fixed-index call (4,587 and 39); ten tables have no call at all (16 lines), 1077 and 1129 are named only by uncalled routines, 1171 only by computed-index calls; eleven tables have more than 100 unnamed lines (largest 990 of 1,019, then 815 of 1,043). The older counts (2,131, 223, 32, 5,161) came from incomplete module listings.
- (correction pass) Added that a compressed face clip held as an override does not animate.
- (correction pass) Talk entity table: the two pack 1098 Squire Grayson rows share one callback and are one group; the fixed partner 33 is Sir Harlag, not Master Torak, and its scene cannot be reached; the voice set is a signed 16-bit field.
- (correction pass) Talk frame: the conversation call's second argument is 0 in some callbacks; line rotations also include one four-line cycle, two five-line cycles and a once-then-three-line branch.
- (correction pass) Screen build guide: the pass of a Next press keeps the old frame size and draws the new page at the old baseline (worked sequence corrected); the closing pass draws frame, name and prompt row without body; two section references fixed.
- (correction pass) Showing text: the fourth operation always shows line i; a second index picks the choice labels (a negative one selects the default Yes and No labels, not a missing line). The raw-string form clears a HUD display timer word before opening the box.
- (correction pass) Text encoding (type 19): item 135 has carry limit 0 (none) in the item text table, so the carry-limit step is skipped and the count goes straight to the wallet.
- (correction pass) Text comparison: noted that bytes of 0x80 and above are read with sign extension in the compare loop, which cannot produce a false match.
- (correction pass) Dialogue command 0x19 and the stage table now say the second argument grants the stage's items (no flag cue or notification) and that both callers set it. G9 states coin ids 135 to 139 and their values and that 140 to 144 write no caption; the live fixed-partner line count is 22 lines and 31 requests, listed by scene; the controller box wording in G11 is unambiguous; G5's Cross fast-forward reads controller port 1.
- (correction pass) Re-checked against the disc and the box code with no change to the rules: font descriptors and the composite-letter vector, all dialogue-table and control-code counts, empty-page counts (6 texts end in a stop, 8 end in a page of codes only, 21 are one page of codes), table 9 label pairs and colours, controller message parameters (record 25, offset -150, instant, alpha 128, no prompt row), box frame and prompt-row formulas.
- (correction pass) Screen guide G6: the hero-speaker test looks at the record's speaker name (Hero, [Hero] or a leading control-code marker byte), not at a type-32 code at the start of the text; the type-32 code acts separately when the reveal reaches it.
- (correction pass) Screen guide G10: the arena master shows a single line and no prompt once the ladder is complete (unless the last round was lost), and in pack 1023 a Yes during the Meerca chase shows line 83 and loads nothing.
- (correction pass) Proximity talk line counts: about 2,600 lines have the talked entity as partner (earlier figure omitted lines chosen by a flag test), and 21 lines (28 requests), not 17 (23), have no partner; they are listed. The pack 991 map-seller prompts have the seller as partner.
- (correction pass) Speaker name and colour: added rule 6 on the dialogue box's two colour vectors (both start at 128, 128, 128, 45; the fourth lane is the frame alpha) and the frame-alpha override byte (255 = none, 128 for instant card, save, load and controller boxes). Settles that these three fields are live and must not be zero-initialised.
- (correction pass) The reveal-time item give of a dialogue line (for example the package in the first house) is the only notice when the script's own grant is silent: one quiet item popup, obtained count plus 1, held count capped by the carry limit; if both grants announced, the second quiet start would restart the first popup and the obtained count would rise by 2; a quiet start while the full showcase is running is ignored. The dialogue give notice is the quiet popup, shown only while the world-enable field is non-zero.
- (correction pass) Raised to High: letter spacing multiplied by the scale twice when drawing; the measure reads the code as a signed byte; the partner name (+0x20) and colour (+0x40) read in the line-show call; R2 or Circle edge needs mode word 0 or 1; emote queue holds 4 entries and drops the oldest; talker-list corner case raised to Medium-High; camera during a talk Medium-High; flags 107 to 110 are set by the Whinny group routine (107 + penned count); quest-row header labels aligned with the Quests section; LevelPrompt with an out-of-range label index reads its labels from the first bytes of memory.
- (correction pass) Line use recounted over every level module, following the line numbers that branch chains and data tables hand to message calls and the lines named by prompt calls (the earlier count used fixed numbers only): 5,336 lines named by a live call in reached packs (2,570 fixed message numbers, 88 fixed prompt or chest-lock numbers, 2,678 picked numbers), 98 in unreached packs, 442 named only by routines nothing calls (429 reached, 13 unreached), 1,671 named by no call (1,647 and 24); only two tables (packs 1176 and 951) have more than 100 such lines; live-line emote kind counts 6,538 / 703 / 235 / 8.
- (correction pass) Shop screen guide: a successful buy runs the world pickup routine (popup and quick-item auto-select, now High); maps are also taken from the shelf; a buy that stores nothing is still charged.
- (correction pass) Answered the open question on substitution slots: the reading side has no range test.
- (correction pass) With the no-prompt-row flag the last page of a plain box ignores Square (the old sentence was garbled); choice-mode input with missing labels raised to High.
- (correction pass) Conversation target calls clear, not keep, a partner whose flag is off; a call on an unbound entity does nothing.
- (correction pass) Reveal: what the first update shows when a page begins with a control code, the scale right after a skipped code, the accent mark at the frontier, the last-glyph quirk on long pages and with Cross held, and the step past the page end.
- (correction pass) Text layout: when a control code counts as truncated, how a partly revealed line is stretched, the book page caps, and why a text colour carries over line ends.
- (correction pass) Box geometry constants: which margin word serves the left side and which the top; numbers unchanged.
- (correction pass) Speaker name and colour, rule 6: the second colour and name are the speaker override, not a stored line id.
- (correction pass) Conversations: no busy test when a talk is started by script; ending a talk with an unbound entity still releases the hero.
- (correction pass) Chooser order: full effect of Stop Climbing on a wall, and what the climb and leap entries from the jump states write and report.
- (correction pass) Progress flags: watcher slot counts, registration and callback argument. The one flag-setting dialogue code is in a line that is never shown.
- (correction pass) Line rotation: greetings chosen by an interior's on-enter routine always show the first line of their group.
- (correction pass) Line alignment: which texts use which alignment mode was partly wrong; the list now names the real users of each mode.
- (correction pass) Opening a talk: a Start or Select press on the same pass as the Square that opens the talk is ignored; the earlier text let the pause screen open.
- (correction pass) The kinds once called debug commands are ordinary handlers bound at start-up; no placed item uses an item id without a name.
- (correction pass) The table of talkers, their placement names and voice sets agrees with the disc in all 179 rows, and its groups match the talk registrations of 13 of its 14 modules (909 registers in loops).
- (correction pass) Line use: the counts are confirmed by a second count and raised to High; at least 98 of the 5,336 named lines can never be seen from a normal new game.
- (correction pass) Pack 842 lines 152 and 156 and their item gifts are never shown; two talk-table rows of pack 842 name characters who are never present.
- (whole-area pass) Let go from state 27 always writes state 1.
- (whole-area pass) Interaction prompts, button bits and chooser order: guard condition for the put-away, drawing-press carry-on, buy and talk skipped in state 25 and scripted states, grab-line entry never fires from the ground, sneak release skipped when an earlier entry applies.
- (R-0284) R-0284: chooser row for state 41: the return state depends on the previous state (22, 39 or 40 gives 22); nothing else is written and no grab test runs on that tick; a later re-grab needs the stick pushed into the ladder.
- (R-0287) Test vector 10 corrected: a script door's confirm flag survives only until a world is next made current (R-0287).
- Corrections from the 2026-11-14 verification pass that had not reached that copy (each statement was re-checked against the game then). Sections: Fonts; Line break search.

## Summary

The game shows dialogue through one shared text box. A line is a record in a per-world table: a speaker name, a text, and a colour. Text is single-byte with embedded control codes, the most important of which is a page stop. All dialogue, label and HUD text is drawn by one shared text engine: it lays out lines against a wrap width, breaks them at spaces and underscores, and draws each glyph from one of three fonts held in the front-end pack (archive resource 532). The box reveals text at 20 characters per second (five times faster while Cross is held), pages at stops, and takes a Square press to continue. It can also show two labelled choices, answered by Circle (result 1) or Triangle (result 0). Memory-card messages and the controller message reuse the same box. The engine only displays a line when a level script asks for it by index or by a raw string. The script, not the engine, decides which line to show, using the progress flags. Progress flags are one bitmap of 743 bits, set and cleared by scripts, read by scripts and the engine, and watched by registered callbacks. The bitmap starts with every flag off. Talking to a character is started by a Square press while the talk candidate (the leader of the hero's talker list: within 20 units and in front of the hero) is within 5.8 units; the press starts the level script's talk callback. One Square caption is shown at a time, chosen each tick by a fixed-order interaction chooser. Lines may also carry inline control records that change the text colour, request emotes, switch the speaker to the hero and back, set or clear progress flags, give items or apply a stage when the draw or the reveal reaches them (see Dialogue control records). All timings run on the 60 Hz game tick (SPEC-0007).

## Where it lives on the disc

- Dialogue lines: an IDMX table (chunk type 1000) at the top level of a world-pack resource. 131 of the 192 world-pack resources contain one. Table sizes run from 1 to 1,043 records (counts vary by table; none is a fixed size).
- Layout constants of the dialogue box: six 32-bit words in the boot program's data, at virtual addresses 0x2DCC18, 0x2DCC1C, 0x2DCC20, 0x2DCC24, 0x2DCC44 and 0x2DCC48 (file image; read as little-endian 32-bit integers). Values are in the Layout section.
- Glyph constants of the text engine: 32-bit words in the boot program's data at virtual addresses 0x2EC8F0, 0x2EC90C and 0x2EC910 (see Layout, Box geometry constants). The 0.5 used to round advances is a constant inside the code, not a data word.
- Character-class table used by the case-insensitive compare: 256 bytes of the C library's class table in the boot program's data, indexed from 0x329FC1 (see Text comparison and page stop search).
- Progress-flag default table: 743 32-bit entries at virtual address 0x0032C2A0. This table lies after the end of the file-backed part of the boot program's data, so it is zero-initialised memory, not file data. There are no default flag values on the disc (see Initial state).
- Fonts: the front-end pack, archive resource 532. Its type-38 chunk payload (the front-end database) holds the font count and the font table: three font descriptors of 0x110 bytes, followed by their glyph records. The glyph sheets are 4-bit sub-textures of the same resource's texture chunk (see Fonts).
- Canvas and box sprite words: 32-bit words in the boot program's data at 0x2EC900 (float 1.0, UI y scale), 0x2EC904 (448), 0x2EC908 (512), 0x2EC91C, 0x2EC920, 0x2EC924, 0x2EC928 (box border sizes 15, 28, 14, 26), 0x2EC92C and 0x2EC930 (box sprite size 64 and 64), and 0x2DCC40 (two 16-bit halves, 128 and 384: the prompt label x positions). Text colours: four bytes each at 0x3159F0 (speaker name), 0x3159F8 (body base colour) and 0x315A38 (prompt labels). See Dialogue box layout.
- Accent tables: the 40 accented Latin-1 codes at data address 0x321528, the four accent codes at 0x321550 and the ten vowels at 0x321558 (see Fonts and Accent rule).
- Message, label, hero colour and stage tables: design tables of archive resource 533 (SPEC-0024): table 9 is the system message table (memory-card and controller messages), table 10 the hero colours, tables 11 and 12 the stage table pairs and triples, table 13 the UI label table.
- Progress-flag bitmap and dialogue state: runtime memory only, not on the disc. The clean side keeps its own state.
- The 5.8-unit talk range, the talker-list range 20.0, its facing cosine 0.5 and its 90-tick leader hold are immediate constants in the code, not data words. The lock-on list words are at 0x2DD6A8 to 0x2DD6B8 (SPEC-0036). The Square caption buffer is run-time memory at 0x37C060, its shown count is the word at 0x2DCD40, and the six HUD prompt slots' caption and count pointer tables are at 0x315A98 and 0x315AB0 (see Interaction prompts).
- Quest rows (journal entries): table index 1 of the item-table file (archive resource 533, an IDMX table of 238 rows of 36 bytes). The layout is in Quests below. The journal and map rules that use them are in SPEC-0035 section 14.

## Layout

### Dialogue line table (chunk type 1000)

The table is a child of the chunk, starting at chunk start + 16 + the chunk's extra field. Call this position the table base. All offsets below are relative to the table base.

| offset | size | type | meaning |
| --- | --- | --- | --- |
| +0x00 | 4 | ASCII | magic "IDMX" (true on all 131 tables) |
| +0x04 | 4 | u32 | 0x4C on all 131 tables on disc; meaning not confirmed |
| +0x0C | 2 | u16 LE | record count N (1 to 1,043) |
| +0x0E | 2 | u16 LE | record stride, 12 on all 131 tables |
| +0x10 | 12 × N | records | dialogue line records |

Record (12 bytes, little-endian):

| offset | size | type | meaning |
| --- | --- | --- | --- |
| +0 | 4 | u32 | speaker-name offset, relative to the table base. Non-zero in all 7,547 records on disc |
| +4 | 4 | u32 | text offset, relative to the table base. Non-zero in all 7,547 records on disc |
| +8 | 4 | u32 | colour word. Bytes 0, 1, 2 are red, green and blue (0 to 255). Byte 3 is not used by the text box (see Behavior) |

Strings are NUL-terminated. Both offsets point at strings inside the same chunk (in the sample, after the record array). On disc, all 7,547 records across the 131 tables resolve to terminated strings. Checked on disc: 7,547 records, stride 12 on every table, and no record with a zero speaker or text offset. The record has no emotion, expression or voice field: speaker, text and colour are its only fields. Emote requests are inline control codes in the text (see Dialogue control records), not fields of the record.

### Box geometry constants

Read from the boot program's data (32-bit integers). Units are pixels of the 512 by 448 UI canvas (High; see Dialogue box layout).

| virtual address | value | use |
| --- | --- | --- |
| 0x2DCC18 | 20 | left margin: frame x = anchor − this word; also a term of the frame width |
| 0x2DCC1C | 16 | frame width term (width = wrap + 20 + 16) |
| 0x2DCC20 | 20 | top margin: frame y = base line − this word − line height; name baseline = base line − this word − half the line height; also a term of the frame height |
| 0x2DCC24 | 4 | bottom term: added in the frame height and in the prompt row baseline (base line + lines × line height + 4 − 3) |
| 0x2DCC40 | 128 and 384 (16-bit halves) | x positions of the left (Triangle) and right (Circle or continue) prompt labels |
| 0x2DCC44 | 410 | text wrap width given to the line counter; also a term in the box width; also the x position of the price caption (SPEC-0035 section 15) |
| 0x2DCC48 | 50 | box x anchor; the body text is drawn at this x; the speaker name at this x plus 20 |

Text engine constants (read from the boot program's data):

| virtual address | value | use |
| --- | --- | --- |
| 0x2EC8F0 | 1 (32-bit integer) | one-shot palette-load flag. The first front-end textured draw after boot (text or sprite) sets up its texture with the palette (CLUT) load forced to happen at once, then sets the word to 0. Nothing sets it again. Otherwise the font templates load the palette only when it changes. It has no visible effect, and a clean renderer may ignore it (High) |
| 0x2EC90C | 0.0 (float) | per-space extra spacing factor for justification (see Text layout and glyph drawing, rule 6) |
| 0x2EC910 | 1.5 (float) | per-glyph spacing cap for justification, in units |

The 0.5 added before truncation when advances are rounded (Text layout and glyph drawing, rule 2) is a code constant of the break search. The data word 0x2DD7D8 also holds 0.5 but is not a text value: it is the hero's run re-entry hold (SPEC-0033).

Speaker names on disc: 120 records carry the placeholder name "Hero" exactly; no other casing of it occurs, and "[Hero]" does not occur. 65 records carry a speaker name that is a single control code (type 32, no arguments). The rule for these is in Behavior.

Colour bytes on disc: byte 3 is 0x80 in the 528 records whose colour is not (0, 0, 0) and 0 in the other 7,019, so the editor wrote the colour as a 4-byte word with alpha 0x80 (full) for a set colour. Nothing reads byte 3 (High): the line display hands the box a pointer to the record's colour and the box takes bytes 0, 1 and 2 only, and no other code touches the dialogue records. The frame alpha is 45 whatever byte 3 holds. Write byte 3 as 0x80 for a non-black colour and 0 otherwise to match the disc; the value is irrelevant in play.

### Text encoding

Text is single-byte. Outside control codes, all bytes are printable ASCII. On disc no byte of 0x80 or above and no escape byte appears outside a control code (all 7,547 texts on disc).

A control code is a run of bytes that starts with the marker 0x01:

| offset from marker | size | meaning |
| --- | --- | --- |
| +0 | 1 | marker 0x01 |
| +1 | 1 | n. The code carries n − 2 argument groups |
| +2 | 1 | L. Total length of the code in bytes, marker included. The next byte after the code is at +L |
| +3 | 1 | type T |
| +4 | 1 | value V. V − 2 is a run-pass mask: bit 0 = the code runs each time the drawing reaches it; bit 1 = it runs when the reveal reaches it. Type 4 is handled as the stop whatever its mask |
| +5 | L − 5 | argument bytes, encoded (see escape rule) |

Escape rule for argument bytes: a byte 0xFD followed by a byte b in the range 0x40 to 0x60 stands for the single value b − 0x40 (so 0 to 0x20). 0xFD followed by 0x02 stands for the byte value 0xFD itself. 0xFD followed by any other byte gives 0 and is reported as an error. Any other argument byte stands for itself. No 0xFD 0x02 pair occurs in codes on disc. A code whose length runs past the end of its string ends the text. Decoding the argument bytes must give exactly 4 × (n − 2) bytes. This held for all 18,252 codes on disc.

Observed codes on disc (counts over all line tables):

| type T | codes | shape | notes |
| --- | --- | --- | --- |
| 4 | 2,538 | n = 2, L = 5, V = 6 | page stop (no arguments); V is 6 on all of them |
| 2 | 4,687 | n = 3, V = 3; L = 9 (3,532), 10 (759) or 11 (396) | text colour: the argument group is R, G, B, A; draw pass (mask 1) |
| 16 | 8,998 | n = 3, V = 4; L = 12 (6,917) or 13 (2,081) | kind 0x10, character body emote; reveal pass; most common |
| 23 | 923 | n = 3, V = 4; L = 9 (6), 12 (907) or 13 (10) | kind 0x17, hero body emote; reveal pass; the L = 9 codes are also present (see below) |
| 24 | 293 | n = 3, V = 4; L = 9 (3) or 12 (290) | kind 0x18, hero face emote; reveal pass; the L = 9 codes are also present (see below) |
| 32 | 434 | n = 2, L = 5, V = 4 | speaker override to the active hero; reveal pass; also used as the speaker-name case |
| 34 | 191 | n = 2, L = 5, V = 4 | speaker override clear; reveal pass |
| 19 | 166 | n = 4, V = 20; L = 19 (63), 20 (88) or 21 (15) | kind 0x13, give items (item, count); reveal pass. Item 135 pays its count in Neopoints through the coin rule (the common add routine adds the count to the wallet with no cap in that routine, and item 135's own carry limit, text row +0x08 of the item text table (SPEC-0021), is 0, meaning none, so the carry-limit step is skipped for it; a count below 1 adds nothing, and a count of exactly 18 is first replaced by 1); 67 lines on disc do, with counts from 50 to 2,500 (SPEC-0021, Neopoints, Sources). A reward line therefore changes the wallet when the line is shown. |
| 21 | 7 | n = 3, L = 13, V = 4 | kind 0x15, no effect (a cut dialogue-camera command); all seven in one line of pack 772 |
| 22 | 10 | n = 3, L = 12, V = 4 | kind 0x16, partner face emote with no clip; reveal pass |
| 33 | 4 | n = 2, L = 5, V = 6 | mask 4: never run |
| 17 | 1 | n = 4, L = 16, V = 12 | kind 0x11, set progress flags; reveal pass; one code on disc (pack 772, flag 416) |

Type 4 is the page stop. The meanings of the other types are in the table above and in Dialogue control records. Every registered handler has width 0: it adds nothing to a line's measured width. A type with no handler does nothing.

Types 23 and 24 also occur with L = 9 (six and three codes on disc); a reading that lists only L = 12 or 13 for them is incomplete.

Type 5 (n = 3, L = 13, V = 34) occurs in no line table. It is the substitution code of the system messages, design table 9 of SPEC-0024 (19 codes; see Substitution codes).

### Fonts

Confidence: High unless marked.

Fonts live in the front-end pack, archive resource 532. Its type-38 chunk payload (the front-end database) holds a font count (u32 at payload +0x44; 3 on disc) and the font table (u32 payload-relative offset at payload +0x90). The table is three font descriptors of 0x110 bytes each; their glyph records follow the three descriptors. The book layout chunk (type 2001, SPEC-0024) uses the same descriptor format.

Font descriptor (0x110 bytes, little-endian):

| offset | size | type | meaning |
| --- | --- | --- | --- |
| +0x00 | 4 | u32 | on disc: index of the font's texture record in the database (records of 0x88 bytes in the texture-record section named by the database header word at payload +0x8C). At load it is replaced by the record's address. The record's first 8 bytes are a GS texture template for the glyph sheet. Disc values 4, 31 and 146 |
| +0x04 | 1 | u8 | number of glyph records N (102, 89 and 91 on disc) |
| +0x05 | 1 | u8 | mode: 0 = codes from the first to the last code; 1 = as 0, with a to z folded to A to Z first; 2 = codes from the first code for N codes; 4 = code map. All three fonts on disc use mode 4 |
| +0x06 | 1 | u8 | first code (32 on disc) |
| +0x07 | 1 | u8 | last code (241 on disc) |
| +0x08 | 4 | u32 | 0 on disc; not read by the text paths |
| +0x0C | 256 | u8[256] | mode 4: glyph number for each code; 0 = no glyph; a value v gives glyph index v − 1 |
| +0x10C | 4 | u32 | on disc: offset of the glyph records from the database start; at load, their address |

Glyph record (18 bytes, little-endian), at the glyph array + 18 × index:

| offset | size | type | meaning |
| --- | --- | --- | --- |
| +0x00 | 2 | s16 | left texel bound of the glyph in its sheet, in 1/16 texel |
| +0x02 | 2 | s16 | top texel bound, in 1/16 texel |
| +0x04 | 2 | s16 | right texel bound, in 1/16 texel |
| +0x06 | 2 | s16 | bottom texel bound, in 1/16 texel |
| +0x08 | 2 | s16 | quad width in canvas pixels (on disc: the texel width rounded down, plus 1) |
| +0x0A | 2 | s16 | quad height in canvas pixels (on disc: the texel height) |
| +0x0C | 2 | s16 | advance in pixels |
| +0x0E | 1 | s8 | x bearing: quad left edge relative to the pen (−1 to 2 on disc) |
| +0x0F | 1 | s8 | descent: quad bottom edge relative to the baseline, positive = below (−3 to 7 on disc) |
| +0x10 | 1 | s8 | accent anchor x for composite letters (0 on all records) |
| +0x11 | 1 | s8 | accent anchor y (0 on all records) |

On disc, left < right and top < bottom hold on all 282 font glyph records and on the 91 glyph records of the book layout chunk.

Font metrics: the line height of a font is the height field (+0x0A) of its glyph record 1. The space advance is the advance field (+0x0C) of its glyph record 0. There is no kerning: the pen moves by each glyph's own advance.

| font id | glyphs | glyph sheet (sub-texture of the resource 532 texture chunk) | line height | space advance | use |
| --- | --- | --- | --- | --- | --- |
| 0 | 102 | sub-texture 110: 4-bit indexed, 256 × 256, 16-colour palette | 21 | 10 | dialogue body text and speaker name |
| 1 | 89 | sub-texture 87: 4-bit, 256 × 108 real size (GS sampling size 256 × 128) | 17 | 6 | dialogue prompt labels |
| 2 | 91 | sub-texture 116: 4-bit, 256 × 108 real size (GS sampling size 256 × 128) | 14 | 5 | in-play journal quest-objective text; the book uses a separate type-2001 descriptor and glyph records with the same code map (SPEC-0024) |

The sheet of a font is the sub-texture whose buffer base equals the base in the font's texture template (10,752, 11,136 and 11,072 for fonts 0, 1 and 2). The glyph art carries its own drop shadow, and the palette holds greys with alpha (Medium for the look).

Runtime use of font 2 in the in-play journal follows the objective label binding's font id through the journal row drawer to the shared text renderer. That renderer selects the resource-532 font-2 descriptor and its glyph sheet (sub-texture 116). The book reader uses its own type-2001 glyph records and book texture template; its descriptor shares font 2's code map, but it does not use the resource-532 font-2 glyph records or sheet (SPEC-0024, Book records). Survey of the front-end text bindings (High): text nodes bound to font 2 are only the journal's objective template and the map page's "Treasures:" and "of" words (the map's count and total follow the same line, SPEC-0035). Font 1 is bound by the button-prompt labels on every screen (Exit, Use, Activate, Deactivate, Close, Select, Back, View Map, View Quest, Next, Continue), the "NeoPoints" label of the item screen, the option value texts On, Off, Yes and No, and the texts of the two choosers that nothing enters (Choose A Start Point with its act labels, Choose A Game with its game labels). Every other front-end text uses font 0.

Button and currency glyphs of font 0: "@" is the Triangle icon, "#" Circle, "^" Cross, "~" Square, "_" SELECT, "=" START and "$" the NeoPoints logo. Fonts 1 and 2 have no glyph for these codes. Dialogue uses them as button prompts and as the currency mark (on disc: "$" 98 times, "#" 6, "_" 3, "~" 1, "^" 1).

Composite (accented) letters, mode 4: a map value v with v − 1 ≥ N names composite k = v − 1 − N (0 to 39). Its base glyph is the glyph of the vowel at position k mod 10 of the sequence A E I O U a e i o u (data address 0x321558). Its accent is the glyph of accent code number k div 10 of the four accent codes at data address 0x321550 (0x88 circumflex, 0xB4 acute, 0x60 grave, 0xA8 diaeresis). The 40 accented Latin-1 codes are at data address 0x321528, in the same order (accent-major, vowel-minor). At load, for each k whose accented code has map value 0 while its vowel and its accent both have glyphs, the map value is set to N + k + 1. On disc every font already carries all 40 values (highest map values 142, 129 and 131, which are N + 40). Drawing a composite draws the base glyph, then the accent glyph at the same pen, moved by (scale x times (base anchor x minus half the accent's advance), scale y times base anchor y) (High; the scales are 1 in dialogue, so the result is the same). The pen advances by the base glyph's advance. Measuring uses the base glyph only. Because all anchors are zero, an accent is drawn centred on the pen's left position at baseline height (High; no dialogue text on disc uses a code of 0x80 or above, so this is never seen in dialogue).

Lookup rule (all modes): a code is drawable only when it has a glyph. Mode 4 uses the code map. Modes 0 and 2 use the code minus the first code, inside their range. Mode 1 folds a to z to A to Z first. In mode 2 a space also adds the space advance on top of its own glyph advance. A code that is not drawable has no width and draws nothing.

## Behavior

### Text layout and glyph drawing

Confidence: High unless marked.

1. Glyph lookup: as in Fonts (Lookup rule). A code that is not drawable has zero width and draws nothing.
2. Advances are rounded to whole units: add 0.5 with the sign of the advance, then truncate. (So 2.4 becomes 2, 2.5 becomes 3, and −2.5 becomes −3.)
3. Break search (the only one in use; it serves the line counter, the reveal draw, labels and book pages alike): from the line start, each drawable glyph adds its advance times the transform's x scale, rounded as in rule 2, to a 16-bit running width. A space (0x20) or an underscore (0x5F) is a break candidate; at a candidate the width so far is remembered. A newline (0x0A) ends the line; the newline is consumed and the line is not stretched. A type-4 stop, the end of the text or a truncated control code ends the text. Other control codes add their handler's width, which is 0 for every handler on this build. A control code counts as truncated when fewer than 5 bytes, or fewer bytes than its length byte says, remain before the end of the string, counted from its marker (High).
4. When the running width exceeds the wrap width (strictly greater): if a candidate was seen, the line ends at the last candidate; the candidate byte is consumed with the line, and the line width is the remembered width. If no candidate was seen, the line ends just after the glyph that overflowed, so the line is wider than the wrap width by up to one glyph. The same width test is also made when the text, a page stop or a truncated control code ends the line (so a final line that is too wide still breaks at its last candidate); a newline ends the line without the test. The line's candidate count is the number of candidates seen before the break candidate (0 after a newline), which is what the stretch rule below uses.
5. The line text that is drawn includes the consumed candidate byte. A space draws nothing. An underscore at a break draws the SELECT glyph of font 0 at the end of the line, outside the measured width (High; on disc the 3 underscores sit inside leftover markup, see Edge cases).
6. Stretch (justification): only a line that ended at a candidate and has at least one more candidate before it is stretched. Leftover L = wrap width − line width; n = the number of bytes before the break byte, control-code bytes included. Each glyph's advance is raised by min(L / n, 1.5) pixels (the cap 1.5 is the data word at 0x2EC910). The remainder would go to spaces, capped at the space advance times the factor at 0x2EC90C, which is 0.0, so spaces get nothing extra. Last lines, lines ended by a newline and lines with only one candidate are not stretched. The body text is not centred. A line that is only partly revealed is already stretched as the whole line will be, so glyphs do not move while the rest appears (High). Book pages use the same rule with other caps: 2.0 pixels per glyph, and 2.5 times the space advance per space (High; SPEC-0035, Filling the blocks and breaking lines).
7. Drawing places glyphs at unrounded float pen positions: pen += (advance + spacing × s) × s, where s is the current x scale, so the letter spacing is multiplied by the scale twice (High, D718: the draw routine adds the glyph advance and the spacing times s, then multiplies the sum by s; the measure routine truncates spacing × s first and then multiplies by s again). With s = 1, which applies to all dialogue and to 110 of the 112 front-end labels, the step is advance + spacing. After a space, the per-space extra (0 on this build) is added unscaled. Canvas positions are converted to 1/16-pixel GS coordinates and rounded half away from zero.
8. Glyph quad: left = pen + x bearing; right = left + quad width × s; bottom = baseline + descent; top = bottom − quad height × s. The texture coordinates are the four texel bounds (in 1/16 texel). The quad size comes from the width and height fields, not from the bounds. s = 1 except for the reveal frontier glyph (Reveal and paging, item 4).
9. Measuring (used by aligned lines and labels) indexes the mode-4 map with the code read as a signed byte, so a code of 0x80 or above would read 128 bytes before the map (quirk; High, D718: the measure reads the code as a signed byte for the map index and the draw as unsigned; no dialogue code is in that range). The draw and the break search read the map with the code unsigned, so such a code measures as a wrong glyph but draws correctly. Font 0 has glyphs for 58 codes of 0x80 or above.
10. Label and HUD text use the same engine, with their own font ids. Front-end label text (node kind 2) gets its colour, letter spacing and font from its label binding (SPEC-0035, Section G).
11. Newline in drawing: a newline (0x0A) sets the pen x back to the line start and moves the baseline down by the font's line height.
12. Colour bytes: the colour that starts a draw, and each type-2 colour, is four unsigned bytes R, G, B, A, written as 0 to 255 into the GS packed colour (128 = neutral). A value computed above 255 has already wrapped to its low 8 bits when it is stored (SPEC-0035, Section G).

### Line alignment

Confidence: High unless marked.

Line draw:

1. **Empty line.** A line with no text draws nothing and returns 0.
2. **Metrics.** For alignment modes 1, 2 and 3 the line is measured first, with scale 1 and the caller's letter spacing. The measure gives a width W and a height Ht, both whole numbers cut toward zero to 16 bits:
   - W is the largest pen x reached. Each drawable glyph adds advance × s + trunc(spacing × s) × s, where s is the scale (1 here). A newline returns the pen to 0. A control code adds its handler width (always 0). A type-4 stop or a truncated code ends the measure.
   - Ht = (number of newlines × the font's line height) + the quad height (+0x0A) of the last glyph measured.
   - Mode 0 measures nothing (W = Ht = 0). Any non-zero mode takes the measure; a mode above 3 then applies no shift, so it draws like mode 0 apart from the cost. No caller passes a mode above 3.
3. **Alignment.** The mode is set by the caller.
   - **Mode 1, centre:** x = x − W/2, with W/2 rounded toward zero (width 33 gives 16; width 34 gives 17).
   - **Mode 2, right:** x = x − W.
   - **Mode 3, raised:** x is unchanged and y = y − Ht, so the text is lifted by its own measured height. It does not use the advance of the last glyph.
   - Other modes: no shift.
4. **Floor.** After step 3, a start x below 16 becomes 16, in every mode, including mode 0. It is a left-margin clamp on the start x, not a width rule.
5. The line is then drawn glyph by glyph from the adjusted start (Text layout and glyph drawing).

Users (High; the list is closed): mode 0 is used by the speaker name, by the labels of the dialogue prompt row (their x is already worked out from the measured width) and by the HUD's six prompt captions ("Talk", "Enter" and so on). Mode 1 is used by the item-count numbers, the credits lines (centre x 256, spacing -2) and the labels of the map icons (font 2). Mode 2 is used by the price, balance and coin-gain captions (right edge x 410). The item-screen rows and the front-end text nodes take the mode from the node's own alignment byte. Mode 3 is used only by the on-screen world message, the host call DisplayScreenMessage (SPEC-0030), which draws its label above its projected point. That call has 183 call sites in 42 level modules, and all of them lie in script code that is never reached, so mode 3 is never seen in play (High).

Front-end text nodes: the text-node draw of the front end (node kind 2 of resource 532) is owned by SPEC-0035 (Section G and the kind-2 draw). It draws through the same line-run routine; its colour, letter spacing and font come from the label binding.

Code constants (instruction operands, not disc data): the floor 16 and the mode numbers 1, 2 and 3.

### Showing text

The engine offers four operations. Scripts call them through the level script interface (the names are the host calls; the line index comes from the script):

1. Show a raw string: no speaker, colour (128, 128, 128), the box does not block the caller.
2. Show table line i: the line's speaker and colour are applied, no blocking.
3. Show table line i and wait until the box closes.
4. Show table line i (always shown, as in operation 2) with two choice labels, and wait. The result is 1 for Circle and 0 for Triangle, and LevelPrompt returns true for 1. A second index idx picks the labels: when idx is not negative, the name field of table line idx is the Circle label (right) and its text field the Triangle label (left); when idx is negative the labels are the table-13 labels 0x21 "Yes" (Circle) and 0x22 "No" (Triangle). An idx past the end of the table is not checked: the label record is then missing and the call reads its two label pointers from the first 8 bytes of memory (High for the code, D718: the lookup returns no record and the caller dereferences it unchecked; the resulting labels are not defined and no shipped case is known; Default if unresolved (rewrite choice): treat as the default Yes and No labels). See Choices, input and release. (High: a negative idx selects the default labels, not a missing line.)

Operations 2 and 3 are one host call that takes a record (text, name and colour pointers) and a wait value; it waits only when the wait value is exactly 1. The raw-string form (operation 1) also clears the fourth of the four HUD display timers set by the power-ready check (data word 0x2DCD78; SPEC-0036) before it opens the box (High).

Operations 1 to 3 (the two forms of the dialogue-text host call, raw string and line record) open the box through one shared routine that first puts a hero that is not busy (states 33, 48, 50 to 53 and 55) into state 25, without saving the previous state, as LevelMsg does (Showing a level line, item 2). A raw string therefore also holds the hero in the talking state (High).

An out-of-range table index returns no record. LevelMsg then shows nothing, changes no state and returns at once, whatever its wait value; LevelPrompt returns false at once (Showing a level line).

### Substitution codes

Confidence: High unless marked.

1. A code whose run-pass mask (V − 2) has bit 5 (value 32) set is a substitution code. No type has a handler for it, and the draw and reveal passes never run it. On disc these are the type-5 codes of design table 9 (SPEC-0024): n = 3, L = 13, V = 34.
2. When the dialogue box opens a text, it first scans the text byte by byte. Each substitution code is replaced by the text of substitution slot k, where k is the code's first argument:
   - the result (the text before the code, then the slot text, then the text after the code) is built in a 512-byte work area;
   - the scan continues one byte after the code's position;
   - codes without bit 5 are stepped over whole.
3. There are four slots (k = 0 to 3), each holding up to 63 characters. Corrected 2026-11-09 (High): the number writer does range-check k, and a slot of 4 or above is ignored (the reader side is not range-checked; only k = 0 and 1 occur on disc). The writer puts the decimal digits at the end of the 64-byte slot (at most 63 digits), moves them to the start and terminates the text; value 0 gives "0"; a negative value gives wrong characters, because the remainder arithmetic is signed.
4. Slot 0 holds the memory-card slot number, set to 1. Slot 1 holds the number of KB a save needs. Both are set by the card-state screen and by the load screens before a card message opens. A number is written in decimal (a negative value would give wrong characters; quirk, not met on disc). The KB value is always 106 (Open question 64; SPEC-0035, section 7.3).
5. Only the box performs substitution. Elsewhere a substitution code draws nothing and has width 0.

### Dialogue box layout

Confidence: High.

UI positions are in a 512 × 448 canvas: the UI-to-GS conversion centres a 512-wide, 448-tall area on the GS point (2048, 2048) and multiplies by 16 (data words 0x2EC908 = 512 and 0x2EC904 = 448; UI y scale 0x2EC900 = 1.0, applied about 2048). Let L = the number of wrapped lines of the current page at wrap width 410 with font 0 (at least 1), h = 21 (the font 0 line height) and Y0 = the box's y offset word (0 in play and on every screen except two: the memory-card check screen sets it to -100 while its messages are up and clears it afterwards, and the controller message box keeps -150; see Screen build guide G11).

- Base line y: yb = 345 − 10 L + Y0. The 345 and the 10 are code constants.
- Frame: x = 50 − 20 = 30; y = yb − 20 − h; width = 410 + 20 + 16 = 446; height = L h + 4 + h + 20 (data words in Box geometry constants).
- The frame is a nine-slice of the 64 × 64 box sprite (front-end logical sprite 0x19). Borders: left 15, right 28, top 14, bottom 26 pixels (data words 0x2EC91C, 0x2EC920, 0x2EC924, 0x2EC928; sprite size words 0x2EC92C and 0x2EC930 = 64). The texture splits are at u 15 and 36 and at v 14 and 38. The frame colour is the speaker colour (R, G, B, each 0 to 255, used as a GS modulate colour where 128 = unchanged) with alpha 45 (of 128, about 35 % opacity).
- Speaker name: font 0, left aligned at x = 70, baseline y = yb − 20 − floor(h / 2) = yb − 30, spacing −1 pixel per glyph, colour (128, 190, 128, 128) from data address 0x3159F0. It is drawn only when a name is set.
- Body text: font 0 at x = 50. The first baseline is yb and line i is at yb + 21 i; all L lines are drawn. Base colour (128, 128, 128, 128) from data address 0x3159F8. Wrap width 410.
- Prompt row (drawn only after the page is fully revealed): baseline y = yb + h L + 1. The continue label is at x = 384 with the Square icon (logical sprite 0x1B): label 0x10 "Next" when a stop is pending, label 0x11 "Finish" on the last page. In choice mode on the last page there is no continue label: the second label is at x = 128 with the Triangle icon (logical sprite 0x78) and the first label at x = 384 with the Circle icon (logical sprite 0x79). The x values are the two 16-bit halves of data word 0x2DCC40.
- A prompt label is font 1, spacing −1, colour (160, 160, 90, 127) from data address 0x315A38. With the label's text width tw (font 1, spacing −1) and the icon extent E = 32: group left gx = x − (tw + E/2) / 2 (halved toward zero); the icon is centred on (gx, y) (the sprite draw's centring mode, which subtracts half the sprite's width and height); the text is at x = gx + E/2, y = y + E/2 − th/2, where th is the measured label height (the height of its last glyph). High.
- The box grows upward by 10 pixels per line and downward by 11 pixels per line.

Lines per page on disc (font 0, wrap 410): 1 line on 2,707 pages, 2 on 4,767, 3 on 2,088, 4 on 462, 5 on 48, 6 on 10, and 7, 10 and 11 lines on one page each.

### Reveal and paging

Confidence: High unless marked.

1. A page is the text from the page start to the next type-4 stop or to the end. The page is copied into a 512-byte buffer (with no bound check; the longest page on disc is 345 bytes). The page length B counts bytes, control codes included. The reveal progress goes back to 0 only when the page now shown differs byte for byte from the page buffer (opening a text empties the buffer), so a page that is identical to the page before it would appear complete at once after Next (High for the rule).
2. Each box update (one per front-end pass; see Pacing below) draws first, then adds the time step to the progress p. The time step is 1/30 per pass (the fixed step of SPEC-0007), times 5 while Cross is held (held bit 0x0040). The reveal rate r is 10.0 characters per progress unit, set when the box is created. So normally one character appears every 3 passes (20 characters per second), and 100 per second with Cross held.
3. The visible index is n = floor(p × r + 0.001). Any control codes at or before the frontier are run (reveal pass) and skipped at once, and p is set to n / r after the skip, so a control code reached this way takes no time (with Cross held n can step over its first byte, item 3b). When p is still 0 after this step, n = 0 and the frontier fraction is taken as 0.1. When the page begins with a control code (very common), the codes run on update 0 and p becomes n / r, so the 0.1 does not apply. In any update that skips a code at the frontier the fraction is 0: the glyph after the code is drawn at scale 0 (invisible) in that update and at about 1/3 in the next (High).
3a. Code runs per update (High). Let m be the visible index of the previous update (taken from the progress the previous update ended its skip step with, before the time step was added) and n the new one. First, every control record that starts in m ≤ index < n is run once, in order, stepping over each record's length. Then records that start exactly at n are run and stepped over as in item 3. The next update's m is at or past every record already run, so no record runs twice in one reveal. A skip (item 5) moves n to B and runs every record not yet run, once, in that update. Test vector: page "ab" + record R + "cd" (R at index 2). Update with m = 1, n = 2: nothing runs in the range, R runs at the frontier and n becomes 2 + L. Later updates start at m ≥ 2 + L, so R does not run again.
3b. Cross held and codes (High for the rule, from the code and a run of the rule over every page of the disc; the player sees it as short halts of the text). With Cross held n rises by 1 or 2 bytes per update, so it can pass the first byte of a control code and land on the code's second byte (n = q + 1 for a code that starts at q). The code is then run once by the range rule of item 3a, but n is not moved to the code's end: that jump exists only when n lands exactly on q. The reveal then crosses the remaining L − 1 bytes of the code at the normal fast pace of 5 bytes per 3 updates, and during that time no further character appears and the characters before the code are drawn full size. So a code takes no time when n lands on its first byte, and about 0.6 × (L − 1) updates (7 updates for a code of 12 bytes) when n steps over it. It never happens without Cross, because n then rises by at most 1. With Cross held from the first update it happens on 1,771 of the 10,085 pages on disc. No code runs twice because of it. Test vector (record of 12 bytes, 10 letters after it, Cross held from update 0): with 1 letter before the record the page is complete in update 7, with 2 letters in update 15, with 3 letters in update 8.
4. Bytes before n are drawn in full. The glyph at byte n is drawn scaled by f = p × r − n (0 to 1) about its bottom-left corner, so each glyph grows in over its 3 passes. The accent mark of a composite letter does not grow: it is drawn at full size as soon as its letter is the frontier (High).
4a. Last glyph (quirk; High for the rule, Medium-High for the byte counts, which come from working the single-precision sums cut toward zero). When n equals B and p × r is above B, the page counts as complete, but the last glyph is drawn at the scale p × r − B instead of full size, and p goes on rising for as long as p × r is above n, also after n has passed B (item 4b). It shows only when the last byte of the page is a visible glyph. At normal speed the rounding error of the summed time step slowly pulls p × r below the whole numbers. While the error is under 0.001, up to about byte 140, n still reaches B on time with p × r not above B, and the page ends cleanly. On a page of 141 bytes or more (166 or more when a code at byte 100 was the last one skipped, because a skip removes the error) n reaches B one update late with p × r about 0.33 above it: the last glyph, almost full size in the update before, is drawn at about 0.33, 0.67 and 1.0 in the completing update and the two after it. With Cross held p × r passes whole numbers by 1/3 or 2/3 at any length, so the last glyph can show at that scale for one update. A Square skip always gives the full page at once. Input and the prompt row are not delayed. Default (rewrite choice): draw the last glyph full once n ≥ B.
4b. With Cross held n can step over B (from B − 1 to B + 1). The page is then complete, and all of it is drawn full. Behind the end (quirk; High for the rule and the disc cases; surprising): the completed page keeps adding the time step while p × r is above n, and the original goes on testing the page buffer behind the page's end, where the tail of a longer earlier page is still stored (opening a text or turning a page overwrites only the new page's bytes and one zero byte). A control code found there is run again. After a page read with Cross held, n usually comes to rest at B to B + 4, so only a code that starts within those bytes can run. Within single lines of the disc, 14 pages can meet one when Cross is pressed at some update and then kept down: twelve repeat an emote of an earlier page, and two repeat an item give: pack 951 line 59, third page (the parcel, item 32) and pack 1023 line 62, second page (the shield, item 106); item 4c says what comes of it. When Cross may also be released and pressed again, 20 pages can; the only further item give among them (pack 859 line 15) is in a line that is never shown. Without Cross, p stops on time on a page of up to 140 bytes; on 40 of the longer pages the rounding error of item 4a keeps p × r above n for good, so n walks on through the old bytes at 20 per second until the player turns the page. None of these 40 has a code behind it when the lines are read in table order. A Square skip ends the rise at once. Do not reproduce: a rewrite stops at n = B and runs each code once.
4c. What a repeated give does (High; Medium for how often a player meets the Neopoint case; surprising). The repeat is a full second give: the obtained count rises by 1 again and the small item notice starts again (neither while the full first-find showcase is running), then the normal add runs with the same count. The text engine has nothing that stops it; only the item rules do. The parcel (category 7) and the shield (category 2) both have carry limit 1, so in the two lines above the hero keeps one and the player sees at most the notice restart.
   - Which press: in both lines the old record starts 3 bytes behind the end (B is 96 and 85) and runs 1 or 2 updates after the page is complete, when the fast steps meet or step over its first byte before p × r comes to rest. With Cross pressed at update s of that page and then kept down, this happens for 101 of the 252 values s = 0 to 251 in the parcel line (1, 4, 6, 9, 11, 14, 16, ..., 251) and for 88 of the 219 values s = 0 to 218 in the shield line (1, 3, 6, 8, 11, 13, ..., 218): two presses in five. Without Cross these pages are complete in update 252 and 219, and a press from then on changes nothing. Cross held from update 0 repeats neither.
   - From one text to the next: opening a text clears only the first byte of the buffer, so an old record also survives into later lines, even of another character, until a page long enough to cover it is shown. A give of Neopoints (item 135) or of an item without a carry limit is then really paid twice (surprising). The table after this list names the reward lines where a player can meet it. Default (rewrite choice): never repeat a give.
   - What the player must do: read the reward text to its end; let the next text, or a run of only shorter texts, end with a page whose last letter stands 1 to 5 letters before the place where the reward record stood; press Cross in the middle of that page and keep it down, without Square, until the page is complete and a moment longer. A player who never touches Cross never gets a reward twice, and Square always prevents it. On the pages marked h, Cross held from the first letter to the end does it too.
   - No case in pack 893 (High): Douglas's 2,000 Neopoints (line 5, record at byte 42) would fit behind Gershwin's line 2 (40 bytes) and Korvin's line 3 (41 bytes), but no running call shows line 2, and line 3 belongs to the confrontation that needs flag 494, which nothing sets (SPEC-0049).

   Rewards without a limit that can be paid twice within their own pack. "n/N" is the number of press moments (updates of the following page at which Cross is pressed and then kept down) that repeat the reward, out of all N: N is the number of updates before the one in which the page is complete when Cross is not touched. It is 3 per byte of the page that is really revealed letter by letter, so the codes of a page add nothing to it. High for the byte positions and the shares; Medium-High for "can be opened next", which comes from the story flags and the order of the talk lines. A line marked "later" is the second or third text of its speaker's rotation and longer lines stand before it: it counts only when the player heard those before taking the reward.

   | Pack, line | Paid | Following text and share | When it can be opened next |
   | --- | --- | --- | --- |
   | 758, 1 Cinthia | Four-Leaf Clover (19) | sign 343, 8/39 | always, a shop sign in the same town |
   | 758, 151 Syd | 2,000 NP | Gillian 21, 45/75; Toby 34, 32/78 (later); Lilly 263, 45/75 (later) | flag 86 on |
   | 758, 151 Syd | 2,000 NP | Guardsman Jack 49, 32/78 (later); Sir Caradoc 114, 45/75 | flag 86 off, 76 on; Caradoc with Roberta only while 414 and 417 are off |
   | 842, 144 Mayor Jurgin | Twelve-Leaf Clover (20) | sign 202, 40/66 h | always, a sign in the same village |
   | 934, 41 Claire and 934, 92 Peter | Light Mote (170); Bagguss (145) | Peter 98, first page, 27/45 | flag 375 on; 137, 474 and 2 to 6 off |
   | 934, 41 Claire and 934, 92 Peter | the same | Addison 134, 20/48 (later) | flags 375 and 137 on, 2 to 6 off |
   | 934, 41 Claire and 934, 92 Peter | the same | Old Man Boggs 157, first page, 17/42 | flag 378 on, 379 and 2 to 6 off |
   | 934, 41 Claire | Light Mote (170) | Peter 106, 27/45 | flags 2 and 147 on, 3 to 6 and 474 off |
   | 934, 130 Addison | 100 NP | hide-and-seek line 59, 16/39; Tor's tired line 214, 13/66 | during a round of hide-and-seek; in the practice fight |
   | 934, 157 Old Man Boggs | Chokato (146) | hide-and-seek line 59, 24/39 h | during a round of hide-and-seek |
   | 934, 185 Farmer Tessa | Four-Leaf Clover (19) | Tessa herself 189, first page, 47/117 | flag 137 on: her very next talk |
   | 934, 185 Farmer Tessa | the same | Addison 135, 48/120; Boggs 157, second page, 23/117 | 375, 376 and 137 on; 378 on and 379 off |
   | 1023, 58 Shanra | 2,000 NP | 202, 234, 235, 328, 396, 528, 538, 577, 615, 618, 737, 835, 855, 940, 946, 994, 999; later: 166, 282, 285, 317, 613, 700; 20/129 to 108/129; h for 202, 234, 285, 317, 328, 538, 615, 700, 835, 940 and 999 | townsfolk of the same square, each at its own story stage |
   | 1023, 59 Shanra | 1,000 NP | 261, 339, 399, 808, 815, 821, 826, 849; later: 120, 128, 143, 271, 378, 492, 822; 13/63 to 42/69, all but 849 h | the same |
   | 1023, 60 Shanra | 750 NP | 261, 378, 399, 440, 502, 808, 815, 821, 822, 826, 849; later: 117, 120, 128, 140, 143, 271, 346, 492, 712, 810; 13/63 to 42/69, all but 849 h | the same |
   | 1023, 61 Shanra | 500 NP | 150, 225, 237, 261, 350, 376, 378, 382, 399, 440, 511, 658, 662, 684, 821, 822, 823, 825; later: 128, 271, 346, 619, 712; 11/57 to 38/63; h for 128, 271, 346, 378, 399, 440, 712, 821 and 822 | the same |
   | 1056, 88 Sir Cadmere | Silver Negg (152) | Sir Rufus 132, 81/201 h, and 133, 119/198 h | flag 179 on, 193 off |
   | 1066, 27 Prince Tourin | 1,019 NP | Bridge Builder Brendel 17, 25/204 | flag 127 on, 143 off |
   | 1140, 31 Mistress Morag | 750 NP | Morag 25, 78/192 h, her next talk (her line 14 would fit too, but it answers a question about a ware and is never shown: SPEC-0030, Item ask-about) | flag 150 on; 202, 216 and 301 off |
   | 1143, 27 Apothecary Angus | 500 NP | his greeting 10, second page, 32/162 | on entering the shop again with flag 7 on; 150, 202, 216 and 301 off |
   | 1300, 169 Old Lady | Potion of Power (55) | Primrose 11, 39/195 (third talk); Guardsman Digby 79, 121/201 h (later); Danvers 70, 81/201 h (third talk); Seradar 124, 78/195, or 128, 82/204 | Digby with flag 235 off; Danvers and Seradar 124 with 235 on; Seradar 128 with 234 on and 235 off |
   | 1350, 34 Sevaric | 2,000 NP | Cestius 89, 46/231 | at the right place of his talk rotation |
   | 1350, 35 Sevaric | 1,500 NP | Talos 139, 66/162 | the same |
   | 1350, 37 Sevaric | 750 NP | Gyrtias 104, 57/141 h | the same |
   | 1353, 53 Rogin | Starlight Potion (57) | Vitellius 78, 128/213 h | flag 690 off: his next talk |
   | 1353, 53 Rogin | the same | Feyara 12, 41/207; Hipponous 27, 41/207; Lucius 42, 128/213 h; Porthos 51, 84/210 | second talk of each; Feyara and Hipponous need the pair 688 and 690 not both on |
   | 1423, 7 Negg-Tender Wisdar | Silver Negg (152) | Wisdar 8, 48/120 | flags 102 and 104 on: his very next talk |

   None within the pack for the other unlimited rewards that running calls show, among them pack 745 line 11, 750 line 38, 777 line 105, 842 line 168, 1014 line 3, 1136 line 28, 1350 lines 36 and 38, 1407 line 14 and 1425 line 10. The buffer also survives a change of area, so a text of another pack can follow in the same way; those pairs are not listed.
5. Skip: on a Square press (press edge, logical bit 0x0080) with p above 0, p is set to B / r and the whole page shows in that update. The p > 0 guard keeps the press that turned the page from also skipping the new page. Holding Square does not skip; only the press edge does.
6. The page is complete when n ≥ B. Input for the prompt row is read only in an update that starts with the page already complete (set by the previous update). The box never advances on its own.
7. A box opened with the instant flag (the controller message) is complete on its first update.

Pacing (High): while a box is up, the box host state runs once per main-loop pass and updates the shared box once in that pass. Main-loop passes are paced to one per vertical blank and never catch up (SPEC-0007), and the step added each update is a fixed word, not measured time. So the reveal counts passes: 60 passes per second when no pass overruns, fewer under slow-down, and the characters per pass never change. While a front-end load is pending the pass ends before any state runs, so the box does not advance.

Timing: a page of 5 plain characters is complete in update 15 (the 16th update, 0.25 s). With Cross held from the start it is complete in update 3. A Square press in update 4 completes it in update 4.

### Choices, input and release

Confidence: High unless marked.

The box reads the OR of all pads' held words and the OR of their press-edge words from the input block (SPEC-0033 button bits). These come from the menu snapshot, which is pad slot 0.

1. Last page, not choice mode, prompt allowed: label "Finish". A Square press closes the box: the text is cleared. With the "no prompt row" flag set, the last page of a box that is not in choice mode shows no label and reads no button, so Square does not close it (High; on an earlier page the Next rule of item 2 still works, without a drawn label). The close plays no sound and runs no callback. On the next pass the box host state (SPEC-0035 state 23) sees the box idle, plays cue 0x97 (text box close) and returns to play. A script waiting in DisplayDialogText (wait form) or LevelPrompt resumes.
2. Stop pending: label "Next". A Square press moves to the page after the stop (finding the next stop), plays cue 0x98 (advance) and, if the box has an owner, runs the owner's action. During a talk the owner's action clears the speaker override (Speaker name and colour, rule 5).
3. Choice mode, last page: a Circle press sets the result to 1 and plays cue 0x98. A Triangle press sets the result to 0 and plays cue 0x99 (back). Either closes the box as in item 1. Circle wins when both are pressed in the same pass. On the earlier pages of a prompt the Next rule applies and no choice is shown.
4. In choice mode with an empty second label the confirm label of an earlier page would be drawn stale (2026-11-09, High; not seen on disc). LevelPrompt returns true when the result is 1 (the Circle answer). With no line index the labels are table-13 labels 0x21 "Yes" (Circle, right) and 0x22 "No" (Triangle, left). With a line index the record's name field is the Circle label and its text field is the Triangle label.
5. The result is −2 after start-up, −1 after a new text or a choice setup (no choice yet), and 0 or 1 after a choice. It stays readable until the next text or prompt.
6. The talk is not ended by the box. It ends when the script calls EndConversation (Conversations, item 5).

### Memory-card and controller messages

Confidence: High.

1. A memory-card operation that needs a message opens the shared dialogue box. The box shows the message text, two choice labels and a colour taken from the system message table: design table 9 of archive resource 533, 27 records of 16 bytes (SPEC-0024).
2. The routine then waits until the box returns a choice. The choice is read the same way as in Choices, input and release.
3. When the caller sets its wait flag, the card status is also checked on each pass. Two card-status fields are read; the wait returns early when either one is zero.
4. The save and load overwrite prompts are these card messages. The save spec describes the card operations that call them.
5. Controller message: a second box exists for it. While pad 0 is not ready, almost every front-end state runs this box (not the logo page and the book reader; in play the lost pad first opens the pause page with cue 0x94, which then shows the box, and the message appears over play itself only while pausing is refused; SPEC-0035, section 6) with table 9 record 25 (its text and colour), instant reveal, alpha 128 and no prompt row. Its y offset is -150, so its base line is 345 - 10 L - 150. The box goes away when the pad is ready again.

### Speaker name and colour

Confidence: High (the partner block read raised from Medium by D718; see Open question 4).

When a table line is shown:

1. If the record's speaker name equals "Hero" or "[Hero]" ignoring the case of A to Z (so "HERO" also matches; Text comparison and page stop search), or starts with a control-code marker, the name is the active hero's: "Tor" when the hero flag of the active hero record is 0, else "Roberta". The colour is design table 10 entry 0 or 1 (SPEC-0024): Tor (74, 100, 255), Roberta (0, 222, 0) (bytes R, G, B; byte 3 unused).
2. Otherwise, if the hero has a talk partner, the partner character's own name and colour are used: the name and the colour bytes of its placement data (name at placement data +0x20, colour bytes at +0x40). On disc 580 of 634 placed characters have white (255, 255, 255); named characters have their own colours. The record's name and colour are not used during a talk. Example (High for the data): the Negg-Tender of pack 1423 is named Florin in his placement data, while the label stored with his lines and the journal row say Wisdar; in his talks the plate shows Negg-Tender Florin.
3. Otherwise the record's name and its colour bytes 0 to 2 are used. On disc 7,019 records have colour (0, 0, 0), which gives a black translucent frame; 347 have Tor's colour and 40 Roberta's.
4. A raw string (DisplayDialogText with a string) has no name and the colour (128, 128, 128), with the frame alpha 45.
5. Override: a type-32 code (reveal pass) sets an override name and colour to the active hero's (rule 1). A type-34 code clears the override. While an override is set it replaces the name and the frame colour. During a talk, every page advance clears it (the talk owner's action). Opening a new text clears it. On disc, a type-32 code is at the start of its page in 382 of 434 codes, and a type-34 code in 189 of 191. Types 32 and 34 play no sound.

6. Frame colour and alpha state of the box record (D657; High). The box record keeps two four-float colour vectors, both set to (128, 128, 128, 45) when the record is created. The first is the colour given when the text was opened (the line's speaker colour), the second is the override colour. Opening a text copies only the three colour bytes of the colour passed in (or 128, 128, 128 when none) into the first vector's R, G, B and leaves its fourth float at 45; setting the override name (type-32 code, rule 5) likewise copies only the R, G, B of the override colour into the second vector, and clearing it leaves that vector as it was. When the frame is built, the first vector is used; while an override name is set the second vector is used instead. The name drawn follows the same choice: the override name when set, else the name given when the text was opened, else none. A separate frame-alpha byte, 255 at creation and set back to 255 by every open, replaces the fourth float with its own value whenever it is not 255. So the frame alpha is 45 for ordinary boxes and 128 for the instant boxes (card, save and load messages and the controller message), which set the byte to 128 right after opening. Both vectors and the byte are therefore live, not scratch: a clean build should initialise them to (128, 128, 128, 45) and 255 (Open question 61 of SPEC-0023, resolved).

### Control codes in the text

1. Type 4 is a page stop (see Reveal and paging).
2. Other types draw nothing and add no width. They take no reveal time (Reveal and paging, item 3). A type whose run-pass mask has bit 0 set runs each time the drawing reaches it; one with bit 1 set runs when the reveal reaches it (Text encoding, byte V).
3. Type 2 is a text colour code. Its one argument group is R, G, B, A, and the glyphs drawn after it use that colour. Each update starts the page with the base colour (128, 128, 128, 128); the colour then carries over line ends to the end of the page. This carry works because the box draws with the engine's current text colour; a caller that passes a colour of its own starts every wrapped line in that colour again (High). On disc there are 16 distinct colours: the most common is the reset (128, 128, 128, 128) in 2,340 codes, then (139, 35, 35) in 711, Roberta's green in 396 and Tor's blue in 333.
4. Handlers: types 2 and 3 are registered by the UI setup; types 16, 22, 23, 24, 32 and 34 by the front-end post-load; types 17 to 21 and 25 by a separate start-up registration. Types without a handler do nothing.

### Dialogue control records (emote, speaker and command records)

Confidence: High for the record layout, the kinds, the run rule, the counts and who each emote kind acts on. High for kind 0x16 (Medium-High for its label). High that kind 0x13 forwards the shared world-enable gate to the common item-add path; High for the notice itself (the quiet item popup, raised by D718: the dialogue give passes the quiet argument 1 to the showcase start whenever the world-enable gate is non-zero), Medium only for how the popup looks on screen.

A dialogue control record is a control code of the kind described under Control codes in the text. Its fields:

| offset from marker | size | meaning |
| --- | --- | --- |
| +0 | 1 | marker 0x01 |
| +1 | 1 | n: the group count plus 2. Every emote request on disc has n = 3 (one argument group); every kind 0x11 and 0x13 record has n = 4 (two groups) |
| +2 | 1 | encoded length of the record in bytes |
| +3 | 1 | kind (see the table below) |
| +4 | 1 | flag plus 2 (byte V of Text encoding). Every emote request on disc has the byte 4 (flag 2); the kind 0x11 and 0x13 records have flags 10 and 18 |
| +5 | 4 per group | argument groups, decoded with the escape rule (0xFD is the escape byte); each group is a signed 32-bit little-endian word |

For an emote request the first argument group is the emote id. For the command kinds, arg0 is the first group and arg1 the second. Every disc record of a two-argument kind has two groups, so a missing group never occurs on disc (High for the data). Default if unresolved (rewrite choice): read a missing group as empty.

Run rule. The draw pass tests bit 0 of the flag and the reveal pass tests bit 1. Every record of these kinds on disc has bit 1 set and bit 0 clear, so none runs on the draw pass. Each runs on the reveal pass, once, when the typewriter reveal reaches its position in the text.

| kind | meaning | records in line tables on disc |
| --- | --- | --- |
| 0x10 | Partner body emote. Acts on the selected hero's talk partner; with no partner it queues nothing. The emote id is a main animation id of the partner and a row of table 7 (SPEC-0024). The clip is offset by 74 times the partner's voice set (SPEC-0009, Emote clip lookup). The request goes to the partner's body queue (SPEC-0040). | 8,998 per line record (8,947 distinct strings) |
| 0x17 | Hero body emote. Acts on the selected hero. The emote id is a main animation id of the hero and a row of table 8. The clip is offset by 183 when the selected hero is Roberta (the hero directory's entry count shifted right by one). The request goes to the hero's body queue. | 923 (919) |
| 0x18 | Hero face emote. Acts on the selected hero. The emote id is a face animation id and a row of table 8. No hero shift is applied for either hero. The request goes to the hero's face queue. | 293 (290) |
| 0x16 | Partner face emote, no clip. Acts on the selected hero's talk partner; with no partner it queues nothing. It queues (no directory, position -1, emote id) on the partner's face queue, so the face animation plays with no voice. | 10: ids 126 (2) and 127 (8), all with flag 2 |
| 0x20 | Speaker override: the speaker becomes the active hero (Speaker name and colour, rule 5). No arguments. | 434 |
| 0x22 | Speaker override clear. No arguments. | 191 |
| 0x11 | Set progress flags. If arg1 < 1 or arg1 ≤ arg0, set flag arg0. Otherwise set every flag from arg0 to arg1 inclusive. This is the plain set: no watcher is notified. | 1 (pack 772, line 51: sets flag 416 alone, arg1 = −1; no routine of that pack shows line 51, so it never runs in play; High) |
| 0x12 | Clear progress flags. The same range rule; plain clear, no watcher is notified. | 0 |
| 0x13 | Give arg1 copies of item arg0 to the party inventory, by the same add as the level-script item grant. A count of exactly 18 is replaced by 1 before the give (quirk). Item 135 with a count is a Neopoint reward (the count is the amount). The handler passes the shared world-enable state to the common item-add operation, which requests the item-received notice (always the quiet item popup, SPEC-0021 Item showcase) before insertion when that state is on; this is not a dedicated notice preference. The field is off before a playable world is entered and turns on after successful new-game or start-point loading; pause does not clear it. Thus dialogue item rewards request a notice during ordinary in-world play. Other item-add paths choose notification separately, and downstream notice allocation or display can still fail. | 166 (counts 1 to 2,500; item 135 in 67 of them). Pack 842 line 168 (the mayor's line in the stage 55 reward scene) ends with such a record for item 174 (Red Negg) count 1, placed after the sentence that hands over the egg, so it is given when the reveal reaches the end of the last page; line 156 of the same pack has the same text and an equal record, but it is never shown, and neither is line 152 with its own gift: the talk routine that picks them belongs to the mayor, and no mayor is loaded at stages 55 and 58 outside the cutscenes (High; SPEC-0045, 842) |
| 0x14 | No effect: the handler calls an empty routine. | 0 |
| 0x15 | No effect: the handler only prints a debug message (a cut dialogue-camera command whose argument is a camera number). | 7 (all in one line of pack 772) |
| 0x19 | Apply stage arg0 from the stage table, item grants included (Stage table; the flags are set plainly, with no flag cue or notification). | 0 |

Command binding (High). The text engine keeps a 48-slot command table (run-time data 0x39B480), indexed by command kind. The six command handlers are bound into it once, at boot: the main boot function stores one handler object each into slots 0x11, 0x12, 0x13, 0x14, 0x15 and 0x19, after the game-globals setup and before the start-up loaders (SPEC-0026, boot order). The handler objects and the table are both built by start-up table entries (SPEC-0026, Start-up table). A store to a slot index of 48 or more is ignored.

Counts. Counted per line record, the emote request kinds give 8,998 / 923 / 293 / 10 records (kinds 0x10 / 0x17 / 0x18 / 0x16). 58 of these codes sit in text strings that two line records share; counting each string once gives 8,947 / 919 / 290 (and the same 10 for kind 0x16). A raw byte scan finds 29 more kind 0x10 matches outside the line tables (11 of them inside texture chunks of packs 776 to 789); none lies in a line table, so the text box never reads them. Kinds 0x10, 0x17 and 0x18 occur in 99, 66 and 53 resources.

Line survey (per line record). In lines named by a live call in reached packs (Line use) there are 6,538 kind 0x10, 703 kind 0x17, 235 kind 0x18 and 8 kind 0x16 requests (Medium-High; D738 recount over the 5,336 named lines, replacing 3,075 / 371 / 134 / 6 that counted only fixed-number calls). Over all lines on disc, by the row they name: kind 0x10, 8,235 a row that always plays a clip, 689 a row with no clip and 74 a row whose clip never plays; kind 0x17, 667 always, 250 no clip and 6 with id -2; kind 0x18, 288 always, 2 no clip and 3 with id -2.

Who emotes (High):

- Kinds 0x17 and 0x18 act on the selected (controlled) hero. The Roberta shift and the "Hero" speaker name both come from the selected hero, so the voice half always matches the name shown.
- Kinds 0x10 and 0x16 act on the selected hero's talk partner. The hero has a partner only after the level script calls SetConversationTarget, or SetConversationTargetWithOrient with t = 1 (Conversations). With no partner, these kinds queue nothing. In a proximity talk the partner is the talked entity, except for a few cutscene lines with a fixed partner and a few prompts and lines with none (Proximity talk frame and line rotation, item 6).
- The emote id is also the animation id: a main-table id for kinds 0x10 and 0x17, a face-table id for kinds 0x16 and 0x18.

No spoken lines (High). No line record field and no control code selects a spoken line or a line recording. The only audio a line can carry is the emote clips of kinds 0x10, 0x17 and 0x18: short gesture vocalisations (SPEC-0009, Emote clip playback).

No run-time lip sync (High; Medium-High for the meaning of face id 0, which is the character's idle face loop, Open question 63). Nothing drives a face from audio or from the text reveal, and no level-script call touches faces. While an actor is in the talking state, each tick its face override is held at the queued face emote id, or at face id 0 when its face queue is empty (SPEC-0040, Behavior 22). Any mouth motion is part of those face animations. A face clip stored compressed does not animate while it is held this way: it restarts every tick and shows its first key (SPEC-0005, Clip start). Matches of kinds 0x11 to 0x15 and 0x19 outside the line tables are false matches in texture and mesh data. Among the kind 0x13 rewards is item 23, given by Guildmaster Marl in pack 1017 (the Trader's Guild reward). No dialogue record sets or clears a main-story flag.

Emote row lookup, the roll and the directory position are in SPEC-0009 (Emote clip lookup). Queueing and playback are in SPEC-0040 (Behavior 22).

- Pack 951 line 59 contains a reveal-pass item-give control for item 32, quantity 1, reached when the text reveals the package phrase. Its callback grants the same item before opening the line, so two grants are requested; item 32 has category 7 and carry limit 1, leaving one package in inventory. Resolved (D718): the callback's grant is silent (its notification argument is false), so the reveal-time give is the only notice: one quiet item popup (SPEC-0021 Item showcase, mode 1) that raises the obtained count of item 32 by 1 (the held count stays 1 because of the carry limit). The only routines that start a showcase are the pickup collection, the script give with its notification argument true and the dialogue give; the inventory add itself never does. Had the script grant also been announced, the second quiet start would restart the first popup's timer and angle and the obtained count would rise by 2 in total (a quiet start while the mode is 4 is ignored, with no count change). Pack 951 does not do that (High for record, timing and notice).

### Text comparison and page stop search

**Case-insensitive compare (High).**
- Two strings are compared one character at a time after folding. Folding adds 0x20 to the codes 0x41 to 0x5A (A to Z) and leaves every other code unchanged. It uses the C library's character-class table in the boot program's data at 0x329FC1 + code, where bit 0 marks an upper-case letter. Among codes 0 to 255 the table marks only A to Z.
- The result is the difference of the first pair of folded characters that differ, so equal strings give 0.
- Its only user is the speaker test (Speaker name and colour, rule 1), which therefore ignores the case of A to Z. On disc only the exact name "Hero" occurs (120 records).
- A byte of 0x80 or above can never give a false match, because the two names compared against hold only ASCII. (The compare loop reads each byte with sign extension, so for a byte of 0x80 or above the fold reads entries just below the table, some of which have bit 0 set; that only turns one negative value into another and never equals an ASCII byte. The final difference uses unsigned bytes. High.)

**Page stop search (High).** This is the box's search for the next page stop, made against the control-code handler registry. Paging (Reveal and paging) and box open find the next page stop by testing every byte position from the page start; they do not step over codes. A position is a stop when its byte is the marker 0x01 and the type byte 3 positions later parses as 4. The pending stop is recorded as its position and its end (position + L), and the next page starts at that end. When no stop is found, both are cleared. A raw 0x01 byte inside a code's arguments could in theory fake a stop. On disc no code argument holds a raw byte 0x01 in any of the 18,252 line-table codes or the 274 design-table codes, because values 0 to 0x20 are always written as escape pairs.

### Conversations (talk start and end)

Confidence: High unless marked.

1. A talk starts when a Square press reaches the talk entry of the talk candidate (Interaction range and target choice). The press starts the level script's talk callback as a thread. The talking state and the partners are set by the script calls below, not by the press itself.
2. SetConversationTarget(id, b): the hero and the entity id enter the talking state (hero state 25). Each saves its previous state, unless it is already in state 25. The hero's talk partner becomes the entity. The entity's partner becomes the hero when b is 1; otherwise the entity's partner is cleared (High). When no character is bound to id, the call does nothing and returns false. Both characters' emote queues (body and face) are cleared. The call has no busy test: unlike LevelMsg it asks for state 25 whatever state the hero is in (High). The dialogue box's owner is set to the talk; the owner's action, run on each page advance, clears the speaker override (Choices, input and release, item 2).
3. SetConversationTargetWithOrient(id, b, t): the same as SetConversationTarget, except that the hero's partner is set to the entity only when t is 1 and is otherwise cleared (so a following line takes its record's own name and colour; High).
4. Turning (High): in state 25 the hero stops moving and, each tick, turns its facing toward its partner by the steering rule with weight 0.1: a vector blend v = 0.1 t + 0.9 c (t the horizontal unit direction to the partner, c the current facing), then normalised. When the dot product of c and t is below −0.99, 0.1 times the hero's side axis is added to v before normalising, so a partner directly behind does not stall the turn. The angular step is not a fixed share of the remaining angle: it is 6.34 degrees at 90 degrees remaining and approaches one tenth of the remainder only for small angles. An NPC in base state 25 with a partner and no pose turns by the same rule with weight 0.3, v = 0.3 t + 0.7 c (SPEC-0056, Talk facing). A character with no partner, or an NPC in a pose, does not turn.
5. EndConversation(id): the hero, if it is still in state 25, returns to its saved state, and its partner is cleared. The entity likewise returns to its saved state if it is still in state 25, and its partner is cleared. The box owner is cleared. When no character is bound to id, the hero's part and the clearing of the box owner still happen (High). The box itself does not release its owner and does not end the talk.
6. The hero's partner is the speaker source of Speaker name and colour, rule 2. A line shown while the hero has no partner uses the record's own name and colour.
7. Box closed in state 25: when the box is not open while the hero is in state 25, the chooser's special-state branch returns a hero that is not busy to state 1 and clears the box (Interaction prompts, chooser step 2). If that happens between two lines of a script, the next LevelMsg puts the hero back into state 25 (without saving its state), and EndConversation later finds the hero not in state 25 and leaves its state unchanged. The chooser does run between two lines: in each pass the hero update runs before the script step, so it returns the hero to state 1 before the next LevelMsg puts it back into state 25 (SPEC-0030, Per-tick script step; High).
8. Queries: IsHeroTalking is true when the hero's state is 25. IsDialogActive is true while the box has text or a pending stop. IsHeroOccupied is the special-state test of SPEC-0033 (the set used for Z in Interaction prompts).
9. The dialogue does not move the camera. The camera changes only through script commands (High; no camera mode call lies in the box or the conversation calls; Open question 80).

### Proximity talk frame and line rotation

Confidence: High unless marked. This spec owns the frame; the level specs give each callback's branches and lines and refer to it.

1. **Frame.** A talk callback (Interaction range and target choice, Talk entry) is a first-match chain of tests, or a small state machine kept in module data words, that chooses at most one line index. It then runs SetConversationTarget(the talked entity, t), LevelMsg(line, world, b, wait 1) and EndConversation(the talked entity). The second argument t is 1 in most callbacks and 0 in some, where the level specs say so (the character then gets no talk partner and does not turn toward the hero, Conversations, items 2 and 4). The talked entity is the entity whose talk entry fired; several entities may share one callback. When no line is chosen, the callback does nothing: no conversation starts, no state changes and no box opens. Some callbacks first return at once when the hero is already talking. A prompt line (LevelPrompt) inside a callback is shown with no conversation target, unless a line was shown just before it without EndConversation; the prompt's true answer is "yes".
2. **Branches.** The chain tests story flags in a fixed order, highest story stage first, and the first set flag picks the branch. Some callbacks also test the active hero (one line for Tor, another for Roberta), held items, the petpet type, Neopoints, an earlier prompt answer or a random draw.
3. **Rotation ("lines in turn").** A callback keeps two module data words, a branch marker M and a counter C, both 0 in the file. A rotating branch k first compares M with k; when they differ it sets M = k and C = 0, so the sequence restarts. Then C picks the line and steps. Four step patterns occur (cycle, first-once, two-line and stop), mostly over two or three lines and in a few branches over four or five; their rules are in Line rotation patterns below.
4. **Shared counter.** Some callbacks keep C and no M, so a change of branch does not restart the count (Line rotation patterns).
5. **Ownership and lifetime.** The words belong to the callback, not to an entity, so all entities that share a callback continue one sequence. They are ordinary module data words: they keep their values while the module's pack stays in its world buffer and return to their file values when the pack is loaded again (SPEC-0030, Behavior section 1.1). So an exterior keeps its rotations across interior visits, and an interior restarts them on every entry.
6. **Talk partner of the lines (High for the rule; Medium-High for the counts).** A proximity line is shown between SetConversationTarget and EndConversation, so the hero's talk partner during the line is the talked entity, and kind 0x10 emotes use that entity's voice set (SPEC-0009). For a shared callback the same line is voiced by whichever of its entities was talked to. Over the 14 level modules of the main path, counting the line indices that the callbacks' branches can select (lines picked by a flag or hero choice included): about 2,600 lines (about 3,200 kind 0x10 requests; Medium, because a few branches sit behind flags that nothing sets) have the talked entity as partner; 22 lines (31 requests), in cutscenes run from a proximity callback, have a fixed partner id (Fixed partners and lines without a partner; High); 21 lines (28 requests) are shown with no partner, so their kind 0x10 records queue nothing (Who emotes; High). The 21 are the arena-master question prompts (pack 1023 lines 38 to 43, 45 and 82; pack 1350 lines 14 to 21), the three cloak-offer prompts of pack 1023 (lines 881 to 883), the race-start line 157 of pack 758 and line 20 of pack 1098. The complete crosswalk of active proximity registrations in the 14 modules appears below, with shared callback groups shown together. Fixed partner IDs in proximity-run cutscenes and lines with no partner are listed separately.



#### Entity id to placement and voice set

Confidence: High for the entity-table, placement, row lookup and voice set. Each row groups the entity IDs registered to one callback; singleton registrations are shown separately. IDs are local to the pack. The voice set is the signed 16-bit field at +0x14 of the resource 531 row selected by the placement's type and variant. A value of −1 has no character emote voice set.


| Pack | Callback group entity ids | Placement name | Voice set |
| ---: | --- | --- | ---: |
| 909 | 31, 32, 33, 34, 35, 36 | Lucy | 11 |
| 909 | 37, 38, 39, 40, 41, 42 | Patricia | 10 |
| 909 | 43, 44, 45, 46, 47, 48, 49, 50 | Hubert | 9 |
| 1023 | 59, 96 | Wymond | 8 |
| 1023 | 60, 61 | Bermund | 5 |
| 1023 | 62, 95 | Grizwuld | 13 |
| 1023 | 72, 75, 94 | Rory the Shady Guy | 5 |
| 1023 | 76, 78 | Estrid | 6 |
| 1023 | 84, 88, 91 | Tristan | 3 |
| 1023 | 85, 92 | Jervis | 5 |
| 1023 | 89, 93 | Corthos | 14 |
| 1023 | 2 | Guardsman Darol | 2 |
| 1023 | 3 | Guardsman Conely | 2 |
| 1023 | 4 | Guardsman Ulfric | 2 |
| 1023 | 5 | Guardsman Hector | 2 |
| 1023 | 6 | Guardsman Henkel | 2 |
| 1023 | 7 | Guardsman Wade | 2 |
| 1023 | 57 | Sir Aldwin | 15 |
| 1023 | 58 | Sir Luthor | 14 |
| 1023 | 63 | Alexandra | 0 |
| 1023 | 64 | Sally | 1 |
| 1023 | 65 | Hawker Gamzan | 2 |
| 1023 | 66 | Shanra | 0 |
| 1023 | 67 | Miriam | 6 |
| 1023 | 68 | Master Gryth | 13 |
| 1023 | 69 | Ella | 0 |
| 1023 | 70 | Gram | 8 |
| 1023 | 71 | Sammy | 15 |
| 1023 | 73 | Vonkar | 8 |
| 1023 | 74 | Old Knight | 8 |
| 1023 | 77 | Guntur | 15 |
| 1023 | 79 | Otho | 4 |
| 1023 | 80 | Guff | 4 |
| 1023 | 81 | Paunch | 13 |
| 1023 | 82 | Sir Ignatius | 13 |
| 1023 | 83 | Sir Ebard | 8 |
| 1023 | 86 | Kendel | 3 |
| 1023 | 87 | Isolde | 0 |
| 1023 | 90 | Sowter | 8 |
| 1300 | 7, 8, 9, 10, 55 | Seradar | 3 |
| 1300 | 11, 12, 13 | Council Herald Kekou | 5 |
| 1300 | 14, 15, 16, 17, 74 | Old Lady | 1 |
| 1300 | 61, 76 | Queen Fyora | -1 |
| 1300 | 18 | Painter Howell | 5 |
| 1300 | 19 | Potionmaker Fizlar | 13 |
| 1300 | 20 | Shopkeep Visal | 12 |
| 1300 | 21 | Guardsman Digby | 2 |
| 1300 | 22 | Guardsman Renold | 2 |
| 1300 | 23 | Guardsman Gillard | 2 |
| 1300 | 24 | Guardsman Danvers | 2 |
| 1300 | 56 | King Hagen the Wise | 14 |
| 1300 | 57 | King Skarl | 14 |
| 1300 | 58 | Lucy | 11 |
| 1300 | 59 | Patricia | 10 |
| 1300 | 60 | Hubert | 9 |
| 1300 | 62 | Prince Tourin | 3 |
| 1300 | 63 | Princess Dona | 0 |
| 1300 | 64 | Chelsie | 6 |
| 1300 | 65 | Lexa | 6 |
| 1300 | 66 | Whitney | 6 |
| 1300 | 67 | Primrose | 6 |
| 1300 | 68 | Mistress Marion | 6 |
| 1300 | 69 | Illusen the Earth Faerie | -1 |
| 1300 | 70 | Old Knight | 8 |
| 1300 | 71 | Master Torak | 4 |
| 1300 | 72 | Servant Faun | 0 |
| 1300 | 73 | Gord the Merchant | 14 |
| 1300 | 75 | Kell the Beggar | 15 |
| 758 | 26, 28 | Syd | 4 |
| 758 | 23, 25 | Lady Deborah | 0 |
| 758 | 10, 12 | Harry | 15 |
| 758 | 11, 13 | Lady Margo | 1 |
| 758 | 27, 30 | Cinthia | 6 |
| 758 | 14 | Lilly | 6 |
| 758 | 15 | Corwill | 5 |
| 758 | 16 | Minerva | 1 |
| 758 | 17 | Flaebert | 3 |
| 758 | 18 | Lord Cedrick | 3 |
| 758 | 19 | Sir Caradoc | 4 |
| 758 | 20 | Gillian | 0 |
| 758 | 21 | Toby | 8 |
| 758 | 22 | Velhar | 2 |
| 758 | 31 | Sir Drew | 8 |
| 758 | 32 | Guardsman Wallace | 2 |
| 758 | 33 | Guardsman Kris | 2 |
| 758 | 34 | Guardsman Lisle | 2 |
| 758 | 35 | Guardsman Piero | 2 |
| 758 | 36 | Guardsman Jack | 2 |
| 777 | 0, 4 | Guardsman Burhold | 2 |
| 777 | 1, 3 | Herald Johfrit | 15 |
| 777 | 2, 5 | Guardsman Chester | 2 |
| 777 | 11 | Sir Kaherdin | 14 |
| 777 | 12 | King Hagen the Wise | 14 |
| 777 | 13 | Sir Drysdan | 4 |
| 777 | 14 | Lore the Librarian | 13 |
| 777 | 15 | Lady Bovonova | 6 |
| 777 | 16 | Lord Sydney | 5 |
| 842 | 3, 17, 22, 44 | Rose | 6 |
| 842 | 5, 16, 34, 43 | Gershwin | 15 |
| 842 | 7, 20, 23, 29, 37, 47 | Giovanni the Explorer | 14 |
| 842 | 10, 18, 33, 45 | Stanley | 8 |
| 842 | 11, 14, 27, 41, 48 | Tadd | 15 |
| 842 | 15, 26, 28, 42 | Ruffie | 4 |
| 842 | 21, 32, 35, 46 | Mayor Jurgin | 5 |
| 842 | 24, 39 | Ingmar Anvilmaster (registered, but never present while the hero is free; SPEC-0045, 842) | 4 |
| 842 | 25, 40 | Serene (registered, but never present while the hero is free) | 1 |
| 934 | 0, 40 | Farmer Tessa | 1 |
| 934 | 1, 43 | Luke | 3 |
| 934 | 3, 44 | Peter | 13 |
| 934 | 4, 5 | Old Man Boggs | 4 |
| 934 | 9, 42 | Claire | 1 |
| 934 | 2 | Farmer Addison | 13 |
| 1098 | 35, 36 | Master Torak | 4 |
| 1098 | 38, 43 | Guardsman Henry | 2 |
| 1098 | 40, 42 | Lady Anabel | 1 |
| 1098 | 19, 22, 31 | King Skarl | 14 |
| 1098 | 23, 33 | Sir Harlag | 4 |
| 1098 | 15 | Lord Adelheit | 8 |
| 1098 | 16 | Servant Eggbert | 13 |
| 1098 | 17, 18 | Squire Grayson | 8 |
| 1098 | 20 | Sir Lawrence | 15 |
| 1098 | 21 | Sir Cadmere | 13 |
| 1098 | 24 | Sir Rufus | 4 |
| 1098 | 25 | Sir Ebard | 8 |
| 1098 | 32 | Lord Cormac | 8 |
| 1098 | 34 | Chef Henry | 4 |
| 1098 | 37 | Servant Gottard | 5 |
| 1098 | 39 | Old Knight | 8 |
| 1098 | 41 | Lord Darius | 13 |
| 1098 | 44 | Guardsman Korbin | 2 |
| 1098 | 45 | Guardsman Oliver | 2 |
| 1098 | 46 | Guardsman Laertes | 2 |
| 1098 | 47 | Guardsman Eogan | 2 |
| 1098 | 48 | Lady Leonarda | 6 |
| 1098 | 49 | Chamberlain Lazlo | 3 |
| 1098 | 50 | Servant Quintin | 5 |
| 1350 | 24 | Sevaric | 14 |
| 1350 | 25 | Bremner | 15 |
| 1350 | 26 | Cestius | 4 |
| 1350 | 27 | Gyrtias | 3 |
| 1350 | 28 | Talos | 8 |
| 1350 | 29 | Tharius the Sage | 13 |
| 1350 | 30 | Nicodromos | 2 |
| 1350 | 31 | Tullus | 15 |
| 991 | 9, 12, 40 | Sir Jaceus | 15 |
| 991 | 10, 13 | Ironscale | 13 |
| 991 | 15, 42 | Steen | 15 |
| 991 | 16, 41 | Lady Marissa | 1 |
| 991 | 1 | Vernan | 2 |
| 991 | 2 | Luger the Swift | 3 |
| 991 | 3 | Zippy | 12 |
| 991 | 4 | Guardsman Melyn | 2 |
| 991 | 5 | Guardsman Kaethor | 2 |
| 991 | 6 | Guardsman Tonkin | 2 |
| 991 | 7 | Guardsman Palk | 2 |
| 991 | 8 | Guardsman Alfred | 2 |
| 991 | 11 | Lord Ulaf | 8 |
| 991 | 14 | Prince Tourin | 3 |
| 991 | 17 | Monty | 15 |
| 991 | 18 | Warren | 12 |
| 991 | 19 | Hiergard | 2 |
| 991 | 20 | Lord Sorguld the Humble | 3 |
| 722 | 10, 13, 6 | Finn | 3 |
| 722 | 8, 15, 4 | Calyn | 5 |
| 722 | 9, 16, 5 | Olga | 1 |
| 722 | 7, 11, 3 | Oscar | 4 |
| 722 | 12 | Arken | 15 |
| 722 | 14 | Chelsie | 6 |
| 722 | 17 | Haplo | 8 |
| 722 | 18 | Hank | 8 |
| 1327 | 1 | Guardsman Flit | 2 |
| 1327 | 2 | Henrik | 8 |
| 1327 | 3 | Klement | 15 |
| 1327 | 4 | Jensine | 1 |
| 1327 | 5 | Librarian Amaris | 6 |
| 1327 | 43 | Seradar | 3 |
| 1327 | 44 | Council Herald Kekou | 5 |
| 859 | 0 | Motara the Mote Merchant | 0 |
| 1005 | 0, 1 | Danthar | 3 |


#### Fixed partners and lines without a partner

The fixed partner IDs in proximity-run cutscenes resolve to: pack 1098 entity 39 = Old Knight (voice set 8) and entity 35 = Master Torak (voice set 4); pack 1300 entity 18 = Painter Howell (voice set 5); pack 934 entity 9 = Claire (voice set 1) (High). The live fixed-partner lines of these talks are: pack 1098, partner 39, lines 30 to 41 (7 requests); pack 1098, partner 35, lines 19 and 21 to 23 (9 requests; line 20, between them, is shown with no partner and has no request); pack 1300, partner 18, lines 104 and 105 (4 requests); pack 934, partner 9, lines 39 to 42 (11 requests). Pack 1098 also holds a scene with the fixed partner 33 (Sir Harlag, voice set 4; lines 24 to 29, 9 requests), but no shipped path reaches it (SPEC-0045, pack 1098 dead lines). The arena-master question prompts, the three cloak-offer prompts of pack 1023 and the race-start line have no partner either, so their kind-0x10 requests queue nothing. The map seller's price prompts in pack 991 (lines 90 to 92) do have the seller as partner, because its callback sets the conversation target before them, and so do prompts that follow a line without an end of conversation (such as pack 991 lines 71 and 77).

**Scenes with a fixed partner outside the talks (High for partner, lines and counts).** Scenes that a trigger, a thread or the level update starts name their partner as a fixed entity id too. The answer to an item question uses the character of that interior, the same entity as its talk, so it is not listed. The row of pack 1163, which is not one of the 14 modules of the main path, is a scene run from a talk (flag 194 on, 195 off). The number of kind-0x10 requests per line is in brackets; lines without any are left out, because the partner is then neither heard nor animated by the line. The voice is the partner's, whoever the speaker name of the line is.

| Pack | Partner entity: lines (requests) |
|---|---|
| 691 (and its copies 678 and 686) | 9: 1 (9) |
| 735 | 74: 0 (1), 1 (1) |
| 842 | 19: 206, 208, 210, 212 (1 each); 21: 168 (4); 34: 90 (1); 35: 164 (1), 165 (1), 166 (2); 48: 68 (1), 69 (1) |
| 864 | 43: 3 (3) |
| 909 | 47: 168 (1); 39: 169 (1); 31: 181, 183, 184 (1 each), 185 (2), 187 (2) |
| 956 | the freed prisoner: entity 5: 61 (1); 4: 77 (1); 3: 75 (1); 2: 73 (1) |
| 1017 | 0: 3 (4), 7 (2); 1: 0 (2), 4 (1); 2: 1 (2), 5 (2); 3: 2 (2), 6 (2) |
| 1023 | 1: 25 (4) |
| 1098 | 22: 43 (1), 45 (1); 36: 44 (2); 39: 3 (9) |
| 1163 | 15: 22 (2), 24 (4), 26 (3) |
| 1217 | 4: 0 (2); 5: 1 (1); 6: 4 (2) |
| 1257 | 0: 18 (1), 19 (2) |
| 1300 | 11: 178 (1); 14: 184 (9); 16: 169 (4) |

**Which of these scenes a player can meet (High for the start tests).** All of them, each once per game unless said otherwise. Only the copies 678, 686 and 970 (a copy of 956) are never entered; the player meets the same scenes in 691 and 956.

| Pack | What starts the scene |
|---|---|
| 691 | The end of the first raider fight, after movie 3. |
| 735 | Trigger 21 with flag 261 off. |
| 842 | Lines 206 to 212: trigger 3 with flag 54 on and 199 off. Lines 68 and 168: trigger 2 with 55 on and 56 off. Lines 69 and 164 to 166: trigger 2 with 58 on and 59 off. Line 90: trigger 4 with 57 on and 286 off; the talk of entity 34 can show the same line again. |
| 864 | Trigger 22 with flag 293 on; the talk of entity 43 shows the same line. |
| 909 | Lines 168 and 169: the pack becomes ready with 122 on and 123 off. Lines 181 to 187: the first herding task, as the animals go into the pen. |
| 956 | Square at an opened cage whose guard is dead, once per prisoner. |
| 1017 | The first load, with flag 297 off. |
| 1023 | Trigger 17 with flag 127 off. |
| 1098 | Lines 43 to 45: trigger 5 with 203 off. Line 3: trigger 10 or a talk with entity 39, whichever comes first, with 205 on and 206 off. |
| 1163 | A talk with entity 15 with 194 on, and 195 and 200 off. |
| 1217 | The end of the Act 3 fight (flag 83 on). |
| 1257 | Trigger 0 with flag 676 off. |
| 1300 | Lines 178 and 184: trigger 1 with 222 off. Line 169: trigger 4 with 222 on and 397 off. |

#### Line rotation patterns

Confidence: High. This is the shared notation for the rotating branches that the level specs list. A rotating branch has the number k and usually two or three line indices a, b, c. Its state is the callback's counter C (starting at 0) and, unless the callback is marked "shared counter", the callback's branch marker M. Each talk that reaches the branch does three steps:

1. **Reset check.** If the callback has M and M is not k, set M = k and C = 0. A callback with no M skips this step.
2. **Show.** Show the line that C selects in the table below. If C selects no line, the talk is silent: no conversation starts and nothing changes (Frame, item 1).
3. **Step.** Set C to the next value in the table.

C and M also return to 0 when the module's pack is loaded again (item 5). An interior pack is loaded again on every entry, and its on-enter routine runs once per entry, so a greeting that such a routine picks by a counter is always the first line of its group (High).

| Notation in the level specs | Pattern | C = 0 | C = 1 | C = 2 | Lines shown after a reset |
|---|---|---|---|---|---|
| "a, b, c" (also written as the range "a-c") | cycle | a; C = 1 | b; C = 2 | c; C = 0 | a, b, c, a, b, c, ... |
| "a; then b, c" | first-once | a; C = 1 | b; C = 2 | c; C = 1 | a, b, c, b, c, ... (a once per reset) |
| "a, b" | two-line | a; C = 1 | b; C = 0 | not reached | a, b, a, b, ... |
| "a, b, then silent" | stop | a; C = 1 | b; C = 2 | no line; C stays 2 | a, b, then silent until the branch changes |

**Longer branches.** A few branches carry more lines and let C run further; the level specs list every line of them.
- A cycle of N lines shows line number C and then sets C to C + 1, returning to 0 after the last line. Pack 786 has a four-line cycle (lines 18 to 21); pack 777 (flag 258, lines 94 to 98) and pack 909 (flag 114, lines 145 to 149) have five-line cycles.
- Pack 1173, entity 0, flag 30 off: a five-line cycle (lines 4 to 8). Pack 787, entity 0, flag 447 off: a six-line cycle (lines 5 to 10).
- Pack 1098, entities 17 and 18, flag 193 branch: line 376 once per reset, then 377, 378, 379 repeating (C runs 0, 1, 2, 3 and then returns to 1). Pack 1066, entity 19: line 0 once, then 1, 2, 3 repeating. Pack 1414, entity 6: line 0 once, then 1, 2, 3, 4, 5 repeating.
- "a, then b": the first talk shows a and every later talk shows b. Pack 1133 (flag 139: lines 10, then 11) and pack 1148 (line 41 before the first offer, 42 before each later one).
- Pack 956 has six branches with a fourth line that no count reaches, because C returns to 0 after the third: lines 5, 11, 36, 42, 48 and 54 are never shown by them.

**How common each shape is (High; every rotating branch of the 163 level modules was compared).** Cycles of three lines are by far the usual case (1,164 branches), then two-line branches (204) and first-once branches of three lines (34); six branches end in silence after two lines (one in pack 758, three in 934, one in 1023, one in 1358) and one after a single line (pack 1300, flag 397, which no player reaches). The rest are the longer and special ones above.

**Other silent talks (High).** These are in the original and are not faults of a rewrite: pack 842, entities 21, 32, 35 and 46 (two silent talks in a cycle of three, flag 516 on with 517 and 518 off); pack 1335, entity 34 (each talk has one chance in three of silence, and the count still steps); pack 1023, entity 90 (one silent talk after the player answers yes); pack 1300, entities 22 and 23 (always silent with flag 235 on).

**A choice inside a branch.** The reset check belongs to the flag branch. When the branch then chooses again, by a random draw or by which hero is active, the sets inside it share C: switching hero in the middle continues at the same position in the other hero's set, and a talk that shows a random line instead leaves C where it was (packs 777, 1098, 1163 and 1300).

**Two branches with the same number.** In a few callbacks two flag branches use the same k, so a change from one to the other does not restart the count: pack 753 (entities 5 and 6, the two heroes' sets), pack 934 (entity 4, lines 173 and 174 with 177 and 178), pack 951 (entity 2), pack 1148 (entity 3, lines 35 to 37 with 38 to 40), pack 1163 (entity 15, lines 84 to 86 with 85 and 86) and pack 1251 (entity 0, lines 31 and 32 with 35 to 37).

**Shared counter.** "Shared counter" marks a whole callback, not one branch. The callback keeps C but has no M, so step 1 never runs. When the branch changes, the count does not restart: the next talk shows the new branch's line at the current C. A later reload of the module still sets C back to 0.

**A count that the new branch does not know (High).** This can happen only when C is carried over (a shared counter or a shared number) from a three-line branch, left at 2, into a two-line branch. Most two-line branches of such callbacks then show their second line and set C to 0. The ones that test for 1 explicitly show nothing, and because nothing changes C they would stay silent until the pack is loaded again. All 319 talk routines with counters were compared, and three packs have such a pair. No player can meet the silence in any of them (High), because the flag never changes while the pack stays loaded:
- Pack 758, entities 11, 13, 18, 23 and 25: the thank-you pairs wait for flags 449 to 454, which only routines that never run would set.
- Pack 1251, entity 0: C is left at 2 by two talks in lines 35 to 37 (flag 457 on, item 49 not held). Lines 31 and 32 need flag 460, which only a talk with item 49 held sets. Item 49 is found only outside, and leaving the interior unloads the pack.
- Pack 1163, entity 15: C is left at 2 by two talks in lines 84 to 86 (flag 195 on). Lines 85 and 86 need flag 200, which only the boss fight of pack 800 sets, and every return to 1163 loads it again.

A rewrite that keeps the counters with the loaded module needs no special case. If it keeps them longer, it must return C to 0 at every load, or these characters fall silent.

**Who shares the state.** M and C belong to the callback, so every entity that uses the callback advances one sequence (item 5). The branch tests (item 2) choose the branch first, and the rotation then picks the line within it. When the callback has M, a talk in a different rotating branch of the same callback restarts the count at C = 0 (step 1).

### Showing a level line (LevelMsg and LevelPrompt)

Confidence: High.

1. LevelMsg(i, world, b, wait) looks up line i of the world's line table. When i is out of range, nothing happens: nothing is shown, no state changes and the call returns at once, whatever the wait value.
2. Otherwise the speaker and colour rule applies (Speaker name and colour). Then, if the hero is not busy (states 33, 48, 50 to 53 and 55), it is put into state 25 directly; its previous state is not saved, unlike SetConversationTarget. It does not clear the emote queues and does not set a partner. The shared box opens with the line.
3. With wait = 1 the call yields once per tick while the box is open and returns when it closes. With any other wait value it returns at once. On disc every LevelMsg that runs in play passes 0 or 1: 831 of the 841 live sites wait and 10 do not.
4. The argument b is stored and never read.
5. LevelMsg always uses the shared dialogue box. There is no other display path: no banner form, no auto-dismiss and no timer. The box closes only on the Square "Finish" press (Choices, input and release, item 1).
6. LevelPrompt(i, world, idx) shows line i the same way, sets the two choice labels (Choices, input and release, item 4), yields while the box is open and returns the answer. When line i is out of range, nothing is shown and, with the box closed, it returns false at once. (The choice labels are still set, so if another line were already open the call would put its buttons on that box and wait; High, no shipped case is known.)

### Interaction range and target choice

Confidence: High unless marked.

The Action button is Square (logical bit 0x0080); S below is its press edge. The hero's button chain that routes it is in SPEC-0033 Controls.

**Candidate lists.** The hero keeps two candidate lists of up to 15 characters each. They are rebuilt from the character list every tick after the hero's button step, so the button step uses the lists of the previous tick.

1. Talker list: the characters whose talker flag is set. The talker flag is the townsfolk flag (character word +0xC54; SPEC-0040 Behavior 3C and SPEC-0056), which is 1 exactly when the character's default behaviour class is 6, so the talker list is the townsfolk-flagged characters. An entry whose character's flag is clear is removed on the next update, but only when the character can still be looked up by its id; an entry whose character no longer exists is kept as it is (corrected 2026-11-09, High). Every update first adds each active townsperson that is not yet listed (the list holds 15 entries of 28 bytes: id, distance, counter, eligible flag, facing cosine). An entry is eligible when its 3-D distance to the hero is at most 20.0 units and the cosine between the hero's facing and the direction to it is at least 0.5 (both code constants).
2. Lock-on list: the targetable characters of SPEC-0036 (range 20.0 for Tor and 100.0 for Roberta, cosine 0.5; data words 0x2DD6A8, 0x2DD6AC, 0x2DD6B0 and 0x2DD6B4).
3. Leader: entry 0 of each list. A leader that stays eligible is kept for up to 90 ticks (code constant 90 for the talker list; data word 0x2DD6B8 for the lock-on list), even when a nearer entry appears. The count restarts when another entry becomes leader (confirmed 2026-11-09, High: the counters of all entries except entry 0 are zeroed on every update, entry 0's is incremented, and when it exceeds the hold count or entry 0 is not eligible it is reset and the whole list is re-sorted from position 0). A swap that brings a new eligible entry to position 0 also clears the leader counter. When the leader is not kept, the list is reordered in two passes (High). First every eligible entry is moved ahead of every ineligible one (for each position i from the start and each position j from i on, entries i and j swap when j is eligible and i is not). Then, with E the number of eligible entries this tick, the pairwise pass runs over positions 0 to E - 1 only: for each position i and each position j from i to E - 1, entries i and j swap (whole entry: id, distance, counter, flag, cosine) when distance(j) < distance(i) + 1.0; the cosine plays no part in the swap test. Ineligible entries sit at positions E and later, so the pass never touches them and an ineligible talker can never become leader through it. When the sticky leader is kept, both passes start at position 1 and the leader stays at position 0. When no entry is eligible (E = 0) the pairwise pass does not run and entry 0 stays as it was; its flag is clear, so it gives no candidate. A leader whose flag is clear is never kept (the keep test needs the flag), so the reorder always runs and brings an eligible entry to position 0 when one exists. The lock-on list uses the same two passes. This is not a strict nearest-first order (Edge cases). Corner (High: the refresh loop moves on to the next position after a removal and counts only entries it refreshed, and a missing character is skipped without refresh; the removed-entry case never happens on disc): on a tick when another entry is removed from the list (its character's talker flag cleared) or an entry's character can no longer be found, that tick's eligible count can be one lower than the number of entries with the flag set, because the shifted or missing entry is not refreshed; nothing on disc removes a talker in play. Default if unresolved (rewrite choice): refresh every entry each tick.
4. Talk candidate: the lock-on leader when it is eligible, unless the talker leader is eligible and strictly nearer. When only one leader is eligible, that one. When neither is, there is no candidate. So a nearer lock-on leader takes the candidate from a talker (the lock-on steal); at equal distance the lock-on leader wins.

**Talk entry.** Each world keeps one talk entry per character descriptor, written by RegisterEntityProximityCallback (SPEC-0030) with a callback, the descriptor index and a range flag. The talk is tested only when the hero is not busy (states 33, 48, 50 to 53 and 55), is not in state 25, no buyable item is chosen (SPEC-0050) and a talk candidate exists. With d the 3-D distance between the hero's and the candidate's positions, the entry of the candidate's descriptor gives:

1. No callback registered: no talk, and the candidate blocks nothing.
2. Callback registered and its thread still running: no caption and no new start, but the talk claims the press (below).
3. Range flag set: when d < 5.8, label 8 ("Talk") is shown, and on S in the same tick the callback starts as a thread; it receives a record with the descriptor index, d and the flag. When d is 5.8 or more, nothing is shown or started, but the talk still claims the press.
4. Range flag clear: the callback starts with no press and no range test. Every registration in the level modules on disc sets the flag, so this case is unused.

**Townsfolk with no talk entry (High).** Case 1 applies to every townsfolk-flagged character whose entity id has no registration in its pack: the character is in the talker list and can become the candidate, but pressing Square at it shows no "Talk" label, starts no conversation, claims nothing and does not move the hero out of the idle list (grab, doors and the rest run as if no one were there). The disc has 337 talk routines in 82 modules (444 registrations). The pack tables place townsfolk-flagged characters with no registration under these names (packs with fixed entity ids only; the farm, the town square, the guild and the interior packs that register through a table of ids are not counted): pack 678 Kell the Beggar (entity 3), 686 and 691 Kell the Beggar (3 and 9), 722 Eleanor, 753 Guardsmen Dubric and Marrok, 758 Velhar (a second copy), 772 Prince Tourin, 822 and 864 Otto the Old Miner, 842 Mayor Jurgin (a second copy), Rose (two copies) and Elspeth, 864 Elspeth, 880 and 1230 Gord the Merchant, 893 Gershwin, 956 and 970 Sir Cadmere, Sir Lawrence, Sir Ebard and Master Torak, 970 also Illusen, Hat-Maker Celestia, Killian, Random, Farmer Galvin, Myrtle and Caleb, 1098 Sir Earwobble, Master Tailwag and Lord Fatbat, 1122 King Skarl, 1159 Servant Kyle, 1176 Tiff, Jeffrey, Dorf and Shanra, 1259 Sophie the Swamp Witch, 1335 Council Herald Kekou and 1371 Sevaric. Many are second copies in character regions that are used only by a cutscene or for the other stage of a story step, so the list is not a list of characters the player can meet unanswered. A townsfolk-flagged character without a registration is silent, shows no prompt and leaves the idle list in charge: the talk step reports "not handled" for it, so the button chain goes on to the other actions.

The thread ends when the callback returns. Its handle is cleared in the world's script step after the hero update, so the next press can start the callback again.

**Claim.** In normal play (hero not in a special state, game-state code 0), when the candidate has a talk entry with a callback (cases 2 and 3) or a buyable item is chosen, no later idle step of the chooser runs that tick: no Grab, no door confirm, no book, no Feed petpet and no Square-with-no-target step. This holds even when the candidate is beyond 5.8 units. (High.)

### Text window (draw and init)

Confidence: High.

1. The text window is drawn only while its open check passes. It is drawn by the save and load screens, the pause page, the memory-card wait screen, the in-play dialogue box host, and the shared card and controller message drawer. The save and load card messages use this same box (see Memory-card and controller messages, and Edge cases).
2. The text is laid out with the line counter, using the wrap width of 410 from the layout constants. All L wrapped lines of the page are drawn, one below the other at a step of 21 pixels, the font 0 line height (see Dialogue box layout).
3. There is no choice cursor. The prompt row draws the button icons: logical sprite 0x78 is the Triangle icon, 0x79 the Circle icon and 0x1B the Square icon (32 × 32 each). Cue 0x98 plays on an advance and on a Circle answer, cue 0x99 on a Triangle answer (see Choices, input and release).
4. The game has two box objects, each built once at start-up: the main box at 0x37B910 and the controller message box at 0x37BBE0. Both start with no text, no choice mode, the answer −1, the reveal rate 10.0, the frame colour (128, 128, 128, 45), the width 512 and no speaker. The init of the second one also writes the HUD tint start colour, neutral 128 per channel (four floats of 128.0), and the neutral colour words of the two HUD elements that flash on timers (SPEC-0023 Layout and section 13). The init also writes other colour words of the window. The text-window init is a start-up table entry (SPEC-0026), so it runs once at boot, before any HUD pulse: the tint start colour (data address 0x37BF20) is 128.0 per channel from boot. Every HUD pulse copies this start colour when it begins (High).

### Interaction prompts (world action prompt)

Confidence: High for the caption rule, the prompt ids, the gates, the chooser order and the steps that share one press. The chooser is one routine with a fixed order. It is separate from the character idle-animation picker, which chooses idle (fidget) animations on a random timer and shows no prompt.

**Square caption.** The HUD has six prompt slots (their caption and shown-count pointer tables are at data addresses 0x315A98 and 0x315AB0). Only the Square slot (SPEC-0023 section 33) has a live writer. A writer sets the caption text (run-time buffer at 0x37C060) and a shown count of 1 (word 0x2DCD40). The in-play screen draws the six slots once per pass, after the world update, and lowers each count by 1 after drawing it. So a caption is visible only on passes in which something set it: every writer re-asserts its caption each tick, and when several writers set it in one pass, the last one wins. A writer that hides the caption (count 0) removes a caption set earlier in the same pass. While a quick-item panel is open the slots are not drawn and their counts are not lowered. Caption texts are table-13 labels (SPEC-0024) or the purchase text.

**Prompt ids.** Every prompt id is a label index of design table 13 (SPEC-0024); the id picks the caption text.

- Shown by the chooser and the talk: 8 (Talk), 10 (Grab block), 14 (Feed petpet), 18 (Stop Climbing), 19 (Stop Sidling), 20 (Let go), 22 (Grab Door), 23 (Grab Statue), 27 (Catch Miamouse), 28 (Drop Miamouse), 31 (Read Book), the door prompt (13 Enter or 26 Exit, or a script door's own context; SPEC-0006 Doors) and the purchase text.
- Dead in this build: 11 (Sidle), 12 (Fill water bucket) and 24 (Use Rope Gun) sit in the chooser behind tests that always fail, so they are never shown. 9 (What's this?, the item ask-about of SPEC-0030) is never shown either: the item ask-about lookup finds no record for any item id a level registers, and no level script asks for label 9 (SPEC-0030 section 3, Item ask-about; High).
- Other writers: 21 (Grab Wall) from the walk states, as the hero enters state 21; 25 (Save Game) from the save points (SPEC-0025); level scripts through DisplaySquareButtonContext.
- Label 15 ("Stop Sneaking") has no known writer, so the sneak state shows no release caption; labels 29 and 30 are the sealed-chest prompts (SPEC-0024, table 13).
- The value 0x8D (141) used by the idle-animation picker is an animation number, not a prompt id.

**DisplaySquareButtonContext(n, ...).** Shows label n of table 13 as the Square caption, formatted with the call's extra arguments, and sets the hero's script-prompt flag, which is cleared at the end of every hero input step. n = 0 hides the caption. The call is ignored entirely (no caption, flag unchanged) while the run-time game word at 0x35C9A0 is nonzero (flag D of SPEC-0026, the flag behind game-state code 4). Contexts used by level scripts on disc: 1 to 6, 13, 26 and 32. The built-in chest steps call the same routine (label 6 for a lock chest, labels 29 and 30 for an element-sealed chest; SPEC-0048), so their prompts set the flag too. While the script-prompt flag is set, a Square press with no target does not enter state 22 that tick (chooser step 3).

**Gates.**

1. The chooser runs each tick from the hero's button step, first in the chain, only while hero input is enabled: bit 0 of the run-time word 0x35C984 is set and the game-state code (SPEC-0026, run-time word 0x35C9DC) is below 1, or is 3 or 4 (SPEC-0033 Behavior 1A, rule 2). The latch words that choose the chain's mask are the two quick-panel flags.
2. Let Z be true when the hero is in a special state (the IsHeroOccupied set of SPEC-0033) or the game-state code is above 0. With code 3 or 4 the chooser therefore runs only its special-state branch.
3. Button bits: the chooser reads the held word and the press-edge word of the input record it is given (+0x150 and +0x154). Square held and Square edge are bit 7 (0x0080) of each. The attack edge is bit 1 or bit 5 (R2 or Circle) of the edge word, and counts only when the hero's mode word at +0xF80 is 0 or 1. Added 2026-11-09 (High): bits 1 and 5 of the held word (mask 0x22 at +0x150) are read too. Outside the special-state branch only (High): "weapon path" below means the weapon is out or the hero is guarding (state 20, guard timer above 0, or Roberta in attack sub-state 6 or 7). On the weapon path an attack edge enters state 13 and ends the chooser at once; otherwise a Square press ends the chooser at once with no effect when guarding, and puts the weapon away when not guarding; otherwise a held attack button (no edge) enters state 13 and ends the chooser, so holding the button repeats the attack. With the weapon not out, no guard and a non-empty slot-1 quick item, an attack edge draws the weapon, starts state 13 and lets the chooser carry on through the idle list in the same tick (a climb or ladder grab there replaces state 13), while a held button without an edge draws, starts state 13 and ends the chooser. After a put-away the chooser stops after the petpet and book tests (step 3 below).
4. The chooser ends the button chain for the tick whenever Square or the attack edge was pressed (SPEC-0033 rule 5), with one exception (High): on the weapon path outside the special-state branch, a Square press while guarding (and no attack edge) makes the chooser stop but report "not handled", so the later chain steps (L2, L1, Cross, then Square with no target) still run on that tick; the last of these ends the chain on the Square press and, because the hero is guarding, does nothing. The chooser also ends the chain without a press when a held attack button starts an attack (rule 3) and when a climb or ladder grab or the ledge-climb entry fires.

**Chooser order.**

1. Buy, then talk. Both are skipped while the hero is in state 25 or a scripted state (33, 48, 50 to 53, 55) (High). When a buyable item is chosen (SPEC-0050), without a press the caption is "Buy" followed by the item name, with the balance and price captions; with S the purchase runs. The purchase text comes from a template with one item-name slot at data address 0x319528. Talk (Interaction range and target choice) is tested only when there is no buyable item.
2. If Z, the first matching test below acts (its caption, and its action on S), and then the chooser ends:
   - state 57 carrying a Miamouse: "Drop Miamouse" (label 28); S drops it;
   - state 25 or a busy state: when the dialogue box is not open, a hero that is not busy returns to state 1, and the box is cleared (busy or not); when the box is open nothing happens. In either case nothing else runs;
   - state 21 (unless its sub-mode is 7): "Stop Climbing" (label 18); S sets the climb sub-mode to 0, returns the hero to state 1 (22 when the stance flag is set), then at once requests state 7 in air phase 5 with animation 67, so the hero drops off (SPEC-0033, Behavior 50; High);
   - state 41: "Stop Climbing" (every ladder sub-mode); S returns the hero to state 1, or 22 when the previous state is 22, 39 or 40. Nothing else is written: no grab cooldown, velocity, animation or flag, and no grab test runs on that tick. From the next tick the ladder grab test takes the hero again only if the stick is pushed into the ladder (length above 0.1; SPEC-0033 Behaviors 13 and 22); with the stick at rest he falls (High);
   - state 23: "Stop Sidling" (label 19); S leaves the sidle;
   - states 18 (stick centred and mode 40), 19 (mode 73), 26, and 27 (rope phase 4): "Let go" (label 20); S leaves the state (to 1, or 22 with the stance flag; from state 27 always to 1);
   - stance group (states 7 to 10 and 43 to 46): the climb entry (state 21) or the second climb entry (state 41), with no button; both set the grab cooldown to 0, put the weapon away if it is out, and report the button chain as handled (High);
   - state 28: "Let go"; S leaves it; while Square is not pressed, cue 0x8D is kept playing;
   - stance group: the leap entry (state 28; SPEC-0033 Behavior 9), with no button; unlike the climb entries it does not report the button chain as handled (High);
   - states 29 (mode 40) and 30 (ledge hang, only in sub-modes 3, 5 and 6: hanging or shimmying, and crossing either corner; High): "Let go"; S leaves the state. In the other ledge-hang sub-modes (grab, move to the hang point, pull-up) this step does not apply;
   - none of these: when no talk claims and no buyable item is chosen, the caption is hidden (count 0), so a caption set earlier in the pass (for example "Save Game") is not shown.
3. If not Z: first the attack part (Gates, rule 3): S with the weapon out (equipped state on) and the hero not guarding puts the weapon away (equipped state off, with its cue on the hero bank), and the press continues; S while guarding ends the chooser here. Then, if a talk claims or a buyable item is chosen, the chooser stops. Otherwise the first match below wins (the climb entries need no button, put the weapon away and report the button chain as handled):
   - Catch Miamouse (label 27): a class-21 character within 4.0 units with facing cosine above 0.5 while the Miamouse game runs and the Miamouse's catchable word is set (it is idle or wandering, not fleeing, landing or caged); distance and facing are horizontal; S enters state 57;
   - climb entry (state 21), with no button;
   - second climb entry (state 41), with no button;
   - leap entry (state 28; SPEC-0033 Behavior 9), with no button (its test passes only in the jump states, which are special states, so from here it never fires; High);
   - Grab block (label 10) while a block is in front; S enters state 18; after pushing for the tick count in data word 0x2DD574 (15), the hero enters state 58;
   - ledge-climb fit (after the Grab block test): when the ledge test passes, the hero is put into a ledge-climb state at once, with no caption and no button, and the chooser ends with its result set to 1 (the state is 58, 0x3A; High, 2026-11-09, and a hero already in state 58 returns 1 at once);
   - Sidle, Fill water bucket and Use Rope Gun: their tests always fail (dead);
   - Grab Statue (label 23); S enters state 26;
   - Grab Door (label 22); S enters state 29;
   - door prompt: when the hero's door prompt id is 0 or more, that label is shown, and S sets the door-confirm flag to 1 (SPEC-0006, Door prompt and confirm);
   - then (reached only when no door prompt applied, because the door prompt itself ends the list), if a caption other than "Feed petpet" has already been set this pass (for example "Save Game" or "Grab Wall"), the chooser stops;
   - Feed petpet (label 14); S enters state 49 when the hero's quick-item selection marker (SPEC-0021) holds one of the ten feedable foods (145, 146, 147, 149, 150, 152, 153, 155, 156, 157), else it plays cue 0xA2 and nothing starts. Food that is only carried, with the marker empty or on another item, does not count (High; SPEC-0047, Feeding a petpet).
   - Read Book (label 31) while a book is pending (SPEC-0028 book stations) and the book cursor is negative (no taken book still waiting to open); S copies the pending index to the book cursor (cue 0xAF). Every tick on which this step runs, pressed or not, then sets the pending index to none; the station sets it again later in the same tick while the hero stays inside (SPEC-0035 section 6.1; High). The prompt draws as the Square caption: slot 4 at (327, 395), the default caption colour, with the Square icon drawn in the same pass. It is not drawn while a quick-item panel is open (SPEC-0035 section 6.1);
   - then, if the weapon was put away this tick, the chooser stops;
   - Square with no target (SPEC-0033): outside the stance states 22, 39 and 40, S enters state 22 unless the hero is in state 20, 32 or 43 to 46, or the script-prompt flag is set this tick. In states 22, 39 and 40, nothing changes while Square is held, and the hero returns to state 1 when it is not held (hold to stay). This is the last step: on a tick on which anything earlier stopped the chooser (a claimed talk or buy, a grab, door, petpet or book entry) the release is not acted on and the hero stays sneaking (High).

**Precedence (one Square press edge on one tick, game-state code 0, hero input enabled).** The steps that read the same edge, in tick order:

| order | step | outcome when it acts | relation to the others |
| --- | --- | --- | --- |
| 1 | save point (region tick of the current world's own region, before the hero update; SPEC-0025) | "Save Game" caption; S opens the save screen when the hero is not in a special state | independent. A later caption overwrites "Save Game"; the special-state hide removes it; it stops the idle list before Feed petpet, Read Book and Square-with-no-target |
| 2 | level script threads and the chest press thread (IsButtonPressed) | script actions | after the hero update, before the front end (SPEC-0030, Per-tick script step; SPEC-0026, main loop step 8.1.12); the chest press skips its prompt when a caption is already set this pass (SPEC-0048) |
| 3a | chooser: Buy | purchase | beats talk and every idle step |
| 3b | chooser: talk | callback thread | beats every idle step (the claim, even beyond 5.8 units); loses to Buy; a nearer lock-on leader takes the candidate |
| 3c | chooser: special-state branch (Z) | state exit | runs after 3a and 3b, so both can act on the same press; no idle step runs |
| 3d | chooser: idle list | first match | loses to 3a and 3b; a caption other than "Feed petpet" set earlier in the pass stops Feed petpet, Read Book and Square-with-no-target |
| 4 | door step (the hero's motion-record trigger pass) | travel or door callback | needs the confirm flag set by 3d on the same press (SPEC-0006) |
| 5 | item ask-about hook (the hero's contact pass, nearest world item within 8.0 units) | nothing on disc: no prompt, no callback | never acts in the shipped game (SPEC-0030, Item ask-about; High) |
| 6 | dialogue box (front end) | page advance or finish | runs after the world steps, which have already used the edge |

One press can therefore act in more than one place: save screen and talk; save screen and door confirm; special-state exit and talk; weapon away and any idle step.

### Line use

Confidence: High for the counts (two separate call-by-call counts of every level module, both following the line numbers chosen by branches and tables, agree line by line). A call is counted whether or not the story flags that gate it can ever be met; how many lines that affects is counted below (High as a lower bound). A line is shown only through the shared box when a call names it (Showing a level line).

The 7,547 dialogue lines are held in 131 tables, one table per world pack. A line counts as named when a level-script message call, a prompt call or the chest-lock call of its pack's module names its record number, either as a fixed number or as one of the numbers a branch chain or a data table can hand to the call (Resolved D738: the earlier count of fixed numbers only missed every line picked by a chooser and every prompt line, so about 2,800 lines were wrongly reported as unnamed). A pack is reached when a route from the start of a new game loads it; 17 of the 191 game packs are not reached (SPEC-0006), and 135 of the lines sit in their tables. The lines split as follows:

- 5,336 lines are named by a live call in reached packs. Of them, 2,570 are named by a message call with a fixed number, 88 more by a prompt call or the chest-lock call with a fixed number, and 2,678 only by a number a branch or table picks (70 of the 131 tables have such a call).
- 98 lines are named only by live calls in the packs that no such route loads (83 by fixed message calls, 15 by picked numbers).
- 442 lines are named only by routines that nothing calls and nothing registers (not start-up, the per-tick update, exit, a hook, a registered callback, a jump table or a stored function pointer). Of these, 429 sit in reached packs and 13 in packs no route loads.
- 1,671 lines are named by no call at all. Of these, 1,647 sit in reached packs and 24 sit in packs that no route loads.

- Of the 5,336 lines in the first group, at least 98 are still never seen in a game from start index 0. 97 of them need a progress flag that such a game never has on (SPEC-0049, Every flag): 21 in pack 1098 (flags 25 and 183), 18 in 758 (flags 449, 451 and 453), 18 in 991 (flag 667), 12 in 1163 (flag 25), 10 in 1023 (flags 485 to 488), 5 in 859 (flag 48), 4 in 1056 (flag 25), 3 in 1140 (flag 499), 2 in 787 (flag 447), 2 in 893 (flag 494) and 1 each in 1250 and 1257 (flag 459). The last one, line 15 of pack 691, is behind the debug test. The count is a lower bound: a line can also be lost because its speaker is never loaded at the right stage (pack 842, lines 152 and 156).

The first four groups add up to 7,547. Two out-of-range indices (-1) exist in the calls; they name no line.

Ten tables have no call at all, and they hold 16 lines between them: tables 1159, 1238, 1245, 1247, 1253, 1254, 1255, 1256, 1397 and 1398. Tables 1077 and 1129 hold the same three lines and are named only by routines that nothing calls. Table 1171 (ten lines) is fully named; its lines 4 to 9 are reached only through a call whose index is the count of five progress flags plus 4.

Most unnamed lines sit in two large tables: only two tables have more than 100 lines named by no call and by no uncalled routine, 966 of 1,019 in the largest (pack 1176, whose uncalled routines name 40 more) and 162 of 182 in pack 951; the next largest are packs 1300 (77 of 218) and 909 (58 of 249). Some of the large unnamed groups repeat text held in other tables.

The 1,671 count is an upper bound on lines never shown: a named line is also not always reachable in play (flag-gated halves, counters that never reach a value). Examples with per-line checks are the pay-out lines of SPEC-0021 (pack 777 lines 163 to 198, pack 991 lines 62 to 67, 125 to 130 and 149 to 154, pack 758 lines 160 and 163 to 174 are named only by uncalled routines, and pack 1350 lines 34 to 38, which are live through a chooser, are not unused). The earlier counts (2,570, 83, 268 and 4,626) were fixed-number counts only (Open question 59, Resolved D738).

### Progress flags

The progress flags are one bitmap of 743 bits, numbered 0 to 742.

1. Test(i): returns on or off. For an out-of-range index, returns off.
2. Set(i): for an out-of-range index, the bit map is not written. (In the original, only the bit read and write are range-tested: with a world loaded, an out-of-range Set still posts the notification, which the watcher list's slot-count test is expected to drop, and still looks up the table 2 cue row past the end of the table, with a result that is not defined. Default if unresolved (rewrite choice): do nothing at all.) Otherwise, if a watcher list exists, it posts a notification with flag i, the new value on and the bit's value before the set. Then, only when the bit was off and a world is loaded, it runs the per-flag cue of design table 2 (SPEC-0024, Progress-flag cues): row i's stinger value v plays stinger v - 1 at volume 1.0 through the game's music and stinger player (SPEC-0009) when v is 1 or more, and a non-zero journal kind sets the journal-notification flag with its phase at 0 (SPEC-0023, section 8). Then the bit is set (always, even with no world). Script SetGameState(i, true) uses this path. **[High]**
3. Clear(i): for an out-of-range index, the bit map is not written (the original still posts the notification, which the slot-count test drops; no cue is involved). Otherwise it posts a notification with flag i, the new value off and the old bit, then clears the bit. Clear has no table 2 cue. Script SetGameState(i, false) uses this path. Clear posts on every call; unlike Set it does not first test that a world is loaded, so the clean side should skip the post when none is. **[High]**
4. Watcher callbacks: each flag i has its own watcher slot i (slot records are 24 bytes: callback, busy word, new value, old value, and two registration words: the global flag id, then the level flag id, the one not used being −1). There are 743 slots for the global flags and 64 for the level flags. Registering for flag i outside that range does nothing; otherwise it writes the callback and the two id words and leaves the busy word and values alone. The callback receives the address of its own slot record (High). A notification is delivered only when i is below the list's slot count, the slot has a callback and its busy word is 0. Delivery stores the new and old values in the slot, starts the callback on its own thread and stores the thread in the busy word. Otherwise the notification is dropped: it is not queued and not retried. Every slot is reset (no callback, busy 0) when the world's script manager is set up, so a callback does not survive a world change; a script registers again in each world. The world's per-frame step re-arms the slot: for each slot with a non-zero busy word it advances the callback's thread once, and when that thread has ended it frees the thread and sets the busy word back to 0, in the same frame. A slot therefore delivers again for every later notification once its callback has ended. The thread's own end code never touches the slot; only the per-frame step does. The callback thread is created at notification time but first runs in the next per-frame step (of the current world only; a world that is not current is not stepped). A callback with no waits therefore starts and ends inside that one step. Two notifications for one flag in the same frame, before that step, run the callback once: the second finds the busy word set and is dropped. Two notifications in different frames each run it, unless the first callback is still waiting across frames, in which case notifications during the wait are dropped. Set and Clear notify on every call, whether or not the bit changes. No shipped module registers a watcher (no module imports either registration call), so on disc every slot has no callback and every notification is dropped at the callback test. **[High for the drop rule, the re-arm and the empty use on disc]**
5. Level-scoped state is separate from the global bitmap. SetLevelState(i, value, world) changes one of 64 bits of that world's own state, with i below 64. Setting (and clearing) a level-scoped bit also posts a watcher notification for any i of 0 or more, through the second slot list of the same watcher object (the one for level state, not the one for the global flags), with the new value on (off for clear) and the bit's earlier value; the bit itself is written only when i is below 64 and the world has a state block (High for the code; no shipped module registers a watcher, so it is never seen). QueryLevelState is not described.

#### Initial state

Confidence: High for the disc side.

The default progress-flag table is 743 32-bit entries at the virtual address given under Where it lives. On disc, that table lies after the end of the file-backed part of the boot program's data, so it is zero in memory. At boot, all 743 entries are zero. A confirmed new-game start resets the world and clears all progress flags, then applies the chosen start index: index 0 applies no stage rows, and indices 1 to 8 apply their stage rows (SPEC-0026; SPEC-0049, New game and start indices). Every new-game start then sets flag 707. Thus index 0 begins world play with flag 707 on and the other flags off; the other start indices begin with their table flags plus 707. A loaded save restores its saved bitmap (SPEC-0026; SPEC-0025). On the new-game Act 1 path, pack 909's opening update then sets flag 1 and clears flag 706 before queuing movies 88 and 1 (SPEC-0026, Movie play sites). **[High for these initialization and opening writes]**

#### Stage table

Confidence: High for behavior and content (the lists are design tables 11 and 12 of the disc's design resource; rows, counts and start indices are in SPEC-0049, New game and start indices).

Changing to a stage id applies two lists:

1. Table 11 rows (stage id, flag index): each flag is set with the plain set (no cue and no watcher notification) when the flag index is zero or more.
2. Table 12 rows (stage id, item id, count), applied only when the caller's item-grant argument is set: when the item id is zero or more and the count is positive, that many of the item are added through the normal add-item action (item 135 adds Neopoints). Both callers set the argument: the start-point chooser path (SPEC-0049) and dialogue command kind 0x19.

The act-start setup (SPEC-0049, Act-start setup) is a separate routine with its own numbers 2, 3 and 4; it is not the stage table. The flags 220, 248 and 332 in the Flags used by the engine table below come from it, and the stage table also contains them (stage 0 has 220, stage 1 has 248, stage 2 has 332).

#### Flags used by the engine

| flag(s) | meaning in the engine |
| --- | --- |
| 220 (0xDC) | set by the act-start setup with number 2, and by stage-table stage 0; progress tier test |
| 248 (0xF8) | set by the act-start setup with number 3, and by stage-table stage 1; progress tier test |
| 332 (0x14C) | set by the act-start setup with number 4, and by stage-table stage 2 |
| 216 (0xD8) | gates the variant key lookup below |
| 273 (0x111) | set by the Werelupe King's death state, and by the stage table (High); it is not set when a boss world starts. Pack 1246 reads it (SPEC-0049) |
| 107 to 110 | set by the pack 909 Whinny group routine: flag 107 + p when p of the three Whinnies are penned (p = 0 to 3, so 110 means all three penned); the pack's activation clears all four unless all four are on (SPEC-0049, Who writes the flags, item 6; SPEC-0045; High, D718) |
| 364 | the Darkest Faerie runs her main fight controller only while it is on; while it is off she stays in one of two waiting loops, chosen by level state 18, and her attack chooser stops (it also stops while level state 10 is on) (High) |
| 220, second use | while it is on, a hit on the Faerie Sisters by the shared hit gate has no effect (High) |
| 83 | picks Juppie's Act 3 form, read once when Juppie's control loop starts (High) |
| 368 | while it is on, the in-play state goes over to the credits (SPEC-0026, Credits; High) |
| 707 | set by every new-game start (Initial state; High) |
| 332, 248, 220 | tested in this order for the act number a save stores: 4, 3 or 2 for the first one that is on, else 1 (High) |
| an item's own flag | the item record names a flag that picks the second of its two stored values when on (High) |
| start and done flags of the quest rows | a journal row is listed while its start flag is on and its done flag is off (Quests; High) |
| 125 | the program holds a routine that tests it, the last of twelve entries in a table of condition routines, but nothing in the program or in any level module reads that table, so the engine never uses the flag; leave it out (High) |
| the flags of the variant key check | see below |

Act-start setup: number 2 sets flag 220, number 3 sets flag 248, number 4 sets flag 332. Number 2 also switches the active hero and locks it to Roberta (SPEC-0058, Acts and heroes).

Progress tier (it is stored as the hero swap mode of SPEC-0053, "Rule M"; High): tier 0 if flag 220 is off; tier 1 if flag 220 is on and flag 248 is off; tier 2 otherwise. The rule runs at boot and at each new-game or start-point world load. Tier 0 locks the party to Tor, tier 1 to Roberta, tier 2 leaves the swap free.

#### Variant key check

When flag 216 is on and the world's variant key k (1 to 11 on the disc) is non-zero, the variant is chosen by the key check below. Otherwise the variant key check is not used. The variant key is the pack's sound selector word (the third word of the pack's type-1001 record; SPEC-0006, Zone id; SPEC-0009): a value stored on the disc, read when the check runs, and written by no run-time code (High). A pack without that record uses the default record, whose selector is 0. On the disc the selector takes only the values 0 to 11, so keys 12 and 13 never occur and key 0 always gives 0.

| key | result is 1 when |
| --- | --- |
| 1 | flag 83 is on and flag 5 is off |
| 2 | flag 10 is on and flag 322 is off |
| 3 | flag 64 is on and flag 283 is off |
| 4 | flag 57 is on and flag 58 is off |
| 5 | flag 74 is on and flag 263 is off |
| 6 | flag 85 is on and flag 298 is off |
| 7 | flag 92 is on and flag 94 is off |
| 8 | flag 248 is on |
| 9 to 12 | flag 332 is on and flags 100, 102, 104 and 106 are off, one for each key in order |
| 13 | always 1 |
| other | 0 |

For character rendering, a true result of the variant key check enables the per-character colour override at bind: the two skin-colour channels are set to RGB (155, 123, 193) and (101, 81, 126), while the other colour channels keep their placement values (SPEC-0040, Behavior 26). This check is not an alternate dialogue-line selector. The variant key is the pack's sound selector, a disc value that no run-time code writes (see above).

#### Quests

A quest row is one journal entry. The rows are table index 1 of the item-table file (archive resource 533): 238 rows of 36 bytes, read by row index. The owner of the quest rows is SPEC-0049 (Quest rows; Quest steps and the journal); this section is a summary. Confidence: High for the fields and the listing rule.

Checked on disc: 238 rows. Row kind 0 on the 158 rows 0 to 157 (main story) and 1 on the 80 rows 158 to 237 (side quests). Start flag ids run from 29 to 675 and done flag ids from 6 to 675; no row has −1 in either field. Stage 0 on 48 rows, 1 on 115 and 2 on 75. Scene id −1 on 40 rows. Every title and every objective is readable.

| Offset | Size | Type | Meaning |
| --- | --- | --- | --- |
| +0x00 | u32 | u32 | Row kind: 0 = main story (158 rows), 1 = side quest (80 rows) (SPEC-0049). |
| +0x04 | u32 | u32 | Start flag: a progress-flag id (0 to 742; values 29 to 675 on disc; done flags 6 to 675). −1 means none in the code; no disc row uses it. |
| +0x08 | u32 | u32 | Done flag: a progress-flag id, same rule. |
| +0x0C | pointer | text | Title (a short task name), a NUL-terminated string in the same resource. |
| +0x10 | pointer | text | Objective text (longer), a NUL-terminated string. All 238 readable. |
| +0x14 | u32 | u32 | Stage, 0 to 2 on disc (48, 115 and 75 rows): 0 = no map marker, otherwise 1 + row kind (1 on main rows, 2 on side rows). Fixed disc data; nothing writes it at run time (SPEC-0049; SPEC-0035 14.4). |
| +0x18 | f32 | float | Map position, first coordinate (for example −1840.0). |
| +0x1C | f32 | float | Map position, second coordinate (for example 1115.0). |
| +0x20 | s32 | s32 | Scene id, −1 on 40 rows. The map marker shows only when this equals the area the map page is displaying (SPEC-0051). |

Listing rule for a quest row (High; SPEC-0049, Quest steps and the journal): the row is ignored when either flag id is −1. Otherwise it is listed when its start flag is set and its done flag is clear. The show-all setting is a debug override whose word is zero on disc, so the flag test always applies. Rows of every stage are listed. A level script completes a step by setting its done flag; nothing else changes the row.

Test vector: a row with start flag 5 and done flag 6, on an all-off bitmap: not listed. Set 5: listed. Set 6: not listed.

A quest has no reward or objective table of its own. A quest's state is held by progress flags, which scripts set and clear (the flag rules above).

### Record search by run (owner: SPEC-0006 and SPEC-0030)

Owner: SPEC-0006 (tagged tables) and SPEC-0030 (host call GetAssetGroupCharacterRange).

This is not a text routine. It finds the run of entries with a given slot byte in the entity-id table (tag 0x12) and gives the first and last index of that run; it is the body of GetAssetGroupCharacterRange. A second form of the search, on the placement-id table (tag 0x13), has no caller. A clean dialogue implementation needs neither (High).

### Grouped record lookup (owner: SPEC-0006 and SPEC-0030)

Owner: SPEC-0006 (region pool and entity-id table) and SPEC-0030 (host call CharacterIndex).

This is not a text routine. It turns a character's spawn counter back into an entity id: group g = counter / 50 − 1 and ordinal o = counter mod 50; g = −1 gives o itself, and otherwise the result is the entity-id table entry under region pool key g with ordinal o, or −1. It is the body of CharacterIndex, which first gives −1 for the two heroes (ids 0 and 1) and for the ids 100 and 101 (High; the owning specs carry the table detail). Every spawned counter is below 50, so in play g is −1 and the result is the ordinal itself (SPEC-0030, row 222; High).

### Number formatting by category (owner: SPEC-0029)

Owner: SPEC-0029 (monster-parameter schema).

This is not a text routine. It is the value printer of the monster-parameter schema, part of a debug tuning editor that has no caller, so it never runs in retail. A clean implementation needs none of it (High).

### Text message ids for the shared box (owner: SPEC-0034 3.16)

Owner: SPEC-0034 3.16 (the one-shot effect at a point).

This is not a text routine and the ids are not message ids. It is a one-shot effect spawn: it takes shared effect group 3, picks effect definition 222 when its flag argument is 0 or 220 when it is 1, places the effect at a given position, starts it and detaches it (mode 2), so the effect plays once and frees itself. Nothing is shown in the dialogue box (High). SPEC-0034 3.16 holds its rules and the look of the two definitions.

### Accent rule (Latin-1 vowels)

Confidence: High. Input is a base character and one accent code.
- Four accent codes exist: 0x88, 0xB4, 0x60 and 0xA8 (game font codes; data address 0x321550). The fonts draw them as circumflex, acute, grave and diaeresis. The accent index is the position of the code in that list, or 4 when the code is none of them.
- The input character is first stripped of any accent it already carries (the reverse lookup below), so an already accented letter is re-accented from its plain vowel. The vowel index is the position of that plain character in the ten-letter sequence A E I O U a e i o u (data address 0x321558), or 10 when it is not a vowel.
- When both indices are valid, the result is the accented letter at position accent index x 10 + vowel index in the 40-entry Latin-1 table at data address 0x321528 (four accents, ten vowels each). The clean side reads the 40 codes from that address.
- Otherwise the input character is returned unchanged.
- Accent class of a letter: if the character is one of the 40 accented entries, the result is the accent code of its group of ten (entry position div 10 in the four-code list); otherwise the result is the space code 0x20. The test on a glyph-map value of the fonts works the same way (value minus 1 minus the glyph count, div 10 for the accent and mod 10 for the plain vowel).
- Test vectors: acute applied to "e" gives the acute-e entry (position 1 x 10 + 6 = 16 of the table); the circumflex code with "x" gives "x"; the diaeresis applied to the circumflex-o entry strips to "o" and gives the diaeresis-o entry.
- Reverse lookup (strip accent): if the character is one of the 40 accented entries, the result is the plain vowel at its position in the ten-letter sequence (index mod 10); otherwise the input is returned unchanged.

### Line break search

Confidence: High.

The program also holds a second break routine that treats only NUL and space as candidates and returns the limit when none is found. Refined 2026-11-09 (High): it also stops at a newline and when the position reaches the page byte length (page end or stop), returning that position, and it remembers the last end-or-space position. It has no caller and no stored address, so it is never used. The clean side need not implement it. The break rule in use is the one of Text layout and glyph drawing (rules 3 and 4): spaces and underscores are break points everywhere.

**Dialogue helper facts (added 2026-11-09, High unless marked).**
- Quest-row scan (not an option list): the scan over 0x24-byte rows with a start flag at +4 and a done flag at +8 is the reader of the quest rows (Quests). It lists a row only when neither flag id is -1 and either the show-all word (data address 0x2D7558, 0 on disc) is nonzero or the start flag is set and the done flag is clear. It returns the next listed row from its cursor, setting the selected index and moving the cursor past it; none left returns nothing and leaves both unchanged. The in-play journal and the map page's quest markers use it (High).
- Page-break helper: for a page it wraps up to 1000 lines and keeps the byte offsets of the last N line starts; when the end is reached it reports the oldest kept offset if that is not 0. At 1000 lines it logs the "too long" error and returns 1000.
- Scroll helper (debug console buffer): it drops the first N display lines of a scrolling text buffer by counting characters up to N line ends (a newline, or the printable count reaching the line width), moving the rest to the start and subtracting N from the line count. It belongs to the debug text path, not the dialogue box.
- Accent selector permutation: the accent selector (low byte) picks one of the four accent codes; for modes 2, 3 and 4 it is first permuted by a four-entry table (mode 2: 3, 1, 2, 0; mode 3: 2, 1, 0, 3; mode 4: 1, 0, 2, 3), other modes use it directly; a selector above 3 is not checked.
- Window colours: creating the window object also writes the colour quads after box 1: eight quads at the start of the colour block ((222, 160, 1, 128), (155, 155, 129, 128) twice, (78, 119, 174, 128) five times), several neutral (128, 128, 128, 128) quads, (128, 128, 128, 0) quads, one (0, -30, 0, 0) quad, one (128, 128, 128, 200) quad and two colour words of 0x80808080; it runs only when its message argument is 0xFFFF and its load flag is nonzero.
- Text packet details: an empty string still writes the 0x30-byte packet header with no quads and returns 0x30 (no visible effect), a null text returns 0. If a substitution splice returns null the whole text becomes null. The line-break and justification routines take no letter spacing; only the line draw and the measure use it. Opening a text keeps run state, choices and result when the substituted pointer equals the page pointer already shown.

## Screen build guide

Confidence: High unless marked. All positions are canvas pixels of the 512 × 448 UI canvas, origin top left. A pass is one main-loop pass (60 per second, SPEC-0007). "Update k" means the k-th box update since the box host started, counting from 0. This guide gathers the dialogue screens in the order the player meets them. Rules stated elsewhere in this spec are repeated here only where a build needs them in one place.

### G1. Screen set and draw order

| screen | when it exists | what draws it |
| --- | --- | --- |
| World action caption ("Talk", "Buy ...", "Enter", ...) | in play, on the passes a writer sets it | the in-play state, with the HUD (SPEC-0023 sections 30 and 33) |
| Dialogue box (level lines, prompts, shop refusals, item-give text) | from the pass after a script or the shop opens a text, until the box is idle | the box host state (SPEC-0035 state 23) |
| Memory-card, quit and save-point messages | save, load, format and quit flows | the same box, driven by those screens (G11) |
| Controller message | any front-end pass while pad 0 is not ready | a second box instance (G11) |

Draw order of one box-host pass, back to front: the 3D world (the world and the level scripts keep running, SPEC-0026); any screen message a script queued (no call that runs on this disc queues one, SPEC-0061); the price caption lines when their counters are above 0 (SPEC-0035 section 15.2); the frame; the speaker name; the prompt row; the body text; the controller message when needed; and last the screen effect (letterbox bars and fade, SPEC-0052), which covers everything. The HUD (bars, panels, monster bar, portraits, timers, the six prompt slots) is not drawn while the box host runs (SPEC-0023 section 4). There is no portrait, no face picture and no speaker icon: the box has the frame, one name, one body and the prompt row, and nothing else.

### G2. Talk start, in play (what the player sees and when)

Entry: the hero is not busy and not in state 25, a talk candidate exists (Interaction range and target choice), and its descriptor has a registered callback with the range flag set.

1. Every pass, while the hero is within 5.8 units of the candidate (3-D distance): the chooser writes the Square caption "Talk" (table-13 label 8). It is drawn in font 1, left-aligned, baseline at (327, 395), colour (160, 160, 90, 127), with the Square icon in the HUD tree (SPEC-0023 section 33). It lasts exactly the passes it is written on. Beyond 5.8 units (up to the 20-unit list range) no caption shows, but the candidate still claims the Square press (Claim).
2. Square press edge on pass N: the chooser starts the callback as a thread. No sound plays for the press itself.
3. The callback (Proximity talk frame) calls SetConversationTarget: the hero and the talked entity enter state 25 and the emote queues are cleared. Then LevelMsg opens the first line. If the thread runs in the same pass as the press, the box is opened in pass N. The in-play state sees a busy box at the end of pass N and returns the box host code. The box host screen is first current on pass N + 1 (a screen opened by a return code runs from the next pass; SPEC-0035 section 2a). Pass N therefore still draws the HUD and the caption's last frame, and no box.
4. Pass N + 1 is the box host's first pass (pass count 0). On that pass: the screen-effect object is set back to its start values (G3), the letterbox bars are requested up over 10 frames, the box update runs for the first time (update 0), and the Square edge of pass N is not seen again.
5. The hero turns toward the partner each tick by the steering blend with weight 0.1; an NPC in state 25 with a partner and no pose turns by the same blend with weight 0.3 (Conversations, item 4). Neither character walks.
6. The camera does not change mode. It follows as in play (the play-active word is set by the box host every pass, so the follow update keeps running), and the right stick still orbits it because nothing gates that input on the dialogue (High; Open question 80). The player cannot move the hero, use items, pause or open the map: the box host reads no opener and no shortcut, and the level script's button query returns false.
7. Reveal and paging follow G5. When the last page closes, the script continues (G6).

Default if unresolved (rewrite choice): none needed for this screen.

### G3. Letterbox bars and fade on entering and leaving the box host

Resolved: the box host does not fade the screen. It runs the screen effect of SPEC-0052. (High.)

- First pass (pass count 0): the screen-effect object is given its start values: bar heights 32 and 32, size 512 × 448, bar colour black with bar alpha 128, fade alpha 0, fade colour black, no fade step. Unless bars are held by a script (LetterBoxOn), the bar progress is also cleared to 0 and the bar mode set to the letterbox mode. Any fade in progress is cancelled (the screen returns to full brightness at once), whether or not the bars are held. Then, unless bars are held, a bars-up request over 10 frames is made. The bars do not become held; a script LetterBoxOff or a later box host entry treats them as ordinary.
- While the box host runs: top bar rows 0 to 32 and bottom bar rows 416 to 448 (black, opaque), height = 32 × progress, progress rising by 0.1 per pass: 3.2 px on the first pass, 32 px on the tenth. The bars are drawn after the box, so they cover the lowest rows of the box on tall pages (G4, Sizes).
- When the box is idle on a box-host pass: cue 0x97 plays, a bars-down request over 10 frames is made (ignored while held), and the state returns to play. The bars shrink by 0.1 per pass while the play state runs. The HUD returns at once.
- Chained lines (G6): when the next text is open again before the box host sees an idle box, none of this repeats: no cue, no bars restart.
- When a cutscene holds the bars (LetterBoxOn), the box leaves their progress and mode alone, but it still writes the start heights of 32 and 32, makes the bar colour black and cancels any fade, as above (High for the writes; no disc script was found that depends on a fade surviving a line).
- Default if unresolved (rewrite choice): implement the entry as a call that cancels the fade, resets the bar colour and heights, and requests bars up over 10 frames unless bars are held.

### G4. The dialogue box, element by element

Let L = wrapped line count of the current page (at least 1), yb = 345 − 10 L.

| order | element | art / font | position | size | colour and alpha |
| --- | --- | --- | --- | --- | --- |
| 1 | frame | nine-slice of the 64 × 64 box sprite (front-end logical sprite 0x19), borders 15, 28, 14, 26 | x 30, y yb − 41 | 446 × (21 L + 45) | speaker colour (or hero override colour), alpha 45 of 128; alpha 128 for card, quit and controller messages |
| 2 | speaker name (only when set) | font 0, left aligned, letter spacing −1 | x 70, baseline yb − 30 | one line | (128, 190, 128, 128) |
| 3 | prompt row (only when the page is complete) | icons 32 × 32 (Square 0x1B, Triangle 0x78, Circle 0x79) and labels in font 1, spacing −1 | row baseline yb + 21 L + 1; icon and label centres at x 384 (Square, Circle) and x 128 (Triangle) | | labels (160, 160, 90, 127) |
| 4 | body | font 0, wrap 410, justified | x 50, baseline yb + 21 i for line i | all L lines of the page | base (128, 128, 128, 128), changed by colour codes |

Sizes (L, yb, frame y and height, frame bottom, name baseline, prompt row): 1: 335, 294, 66, 360, 305, 357. 2: 325, 284, 87, 371, 295, 368. 3: 315, 274, 108, 382, 285, 379. 4: 305, 264, 129, 393, 275, 390. 5: 295, 254, 150, 404, 265, 401. 6: 285, 244, 171, 415, 255, 412. On a page of 5 lines the prompt icons reach one pixel into the bottom bar; a page of 6 or more lines has its prompt row partly under the bar (the Square icon spans rows 396 to 428 for L = 6 and the label text sits under the bar). Only 13 pages on disc have 6 or more lines, so a build may leave this as it falls.

The Square or Circle or Triangle label of the prompt row is not drawn for choices that have no label text, and the "Next" (table-13 label 0x10) or "Finish" (label 0x11) label shows only on a page that has revealed completely. Nothing blinks, bobs or fades: icons and labels are static once drawn. The frame, name and body are drawn every pass; there is no open or close animation, no scale-in and no fade of the frame (the only motion on entry is the bars of G3 and the glyph grow-in of G5).

### G5. Reveal, skip and fast-forward

- Update 0 of a page draws the first character at scale 0.1 (the frontier glyph) and nothing else; when the page begins with a control code, update 0 runs the code and its first character is at scale 0, so nothing shows (Reveal and paging, item 3). Updates then add 1/30 to the progress; 10 characters per progress unit; one character per 3 passes. The frontier glyph grows from scale 0 to 1 about its bottom-left corner during its 3 passes; characters before it are full size.
- Cross held (held word of controller port 1; SPEC-0026, Controller map): five times faster (a character per 0.6 passes).
- Square press edge while the reveal is running (and progress above 0): the whole page shows in that update. The next Square press is needed for Next or Finish. Holding Square does nothing. A press on update 0 is ignored.
- No sound plays while characters appear. No sound plays when the box opens.
- Prompt row appears on the update after the update that finished the page, and input is read in that update.
- No button skips the whole conversation, and Start, Select and the D-pad do nothing while the box host runs.

### G6. Level lines, conversation chains and who speaks

- LevelMsg and LevelPrompt open the box with the line's speaker, colour and text (Speaker name and colour). A new text starts at update 0 of its first page; the previous page's progress is not kept.
- Between two lines of one conversation the script usually opens the next line in the first world update after the Finish press. In that pass the box is already clear: the chooser puts the hero back to state 1 (hero update runs before the script step) and the next LevelMsg puts it into state 25 again, without saving a state. The box host, which runs later in the pass, finds the new text busy, so no cue 0x97 plays and no bars restart. If the script waits, walks or plays a camera track between two lines, the box host does see an idle box: cue 0x97, bars down; the next line re-enters (G3) with fresh bars.
- Who speaks next is decided only by the script's order of calls. The speaker of each line is, in this order: the active hero's name and colour when the record's speaker name is "Hero" or "[Hero]" or begins with the control-code marker byte; the hero's talk partner's own name and colour when a partner is set; otherwise the record's own speaker and colour. Separately, a type-32 code in the text switches to the hero's name and colour when the reveal reaches it, until a type-34 code or the next page advance of a talk (Speaker name and colour, rule 5). In a talk with a partner, the name box therefore alternates between the partner (record lines) and the hero (lines that start with the code or are named "Hero").
- Facing and emotes during a line: the partner's and the hero's emote queues play only in state 25. An emote record in a line queues its animation when the reveal reaches it (Dialogue control records).
- The last page's Finish press closes the box and clears the text; the script call that waited returns on the next world update.

### G7. Yes/No choice screen (LevelPrompt and card messages)

- Layout: the same box. Pages before the last one use Next. On the last page the prompt row shows two icon-and-label groups: Triangle at x 128 and Circle at x 384, both on the row baseline. The labels are font 1. For LevelPrompt with no line index the labels are "Yes" (Circle, right) and "No" (Triangle, left); with a line index they are that record's name field (Circle) and text field (Triangle).
- Input on the last page after completion: Circle press edge answers 1 and plays cue 0x98; Triangle press edge answers 0 and plays cue 0x99; Circle wins a tie; Square does nothing; Cross does nothing. The box closes at once with no further press. The answer stays readable until the next text.
- No cursor, no highlighted option, no default answer and no timeout. There is no multi-option list on the disc: the "four-option" and "five-option" prompts of some packs are one Yes/No prompt whose line depends on a count or on flags.
- A choice with a missing label still takes both buttons: a message with only a Circle label ("OK") closes on Triangle too, with answer 0 and cue 0x99, and a Triangle press on a message with no labels is accepted the same way (High; the two label draws test only their own label text, and the input test only the choice mode).

### G8. Shop: the Buy prompt, the price lines and the refusal boxes

There is no shop screen. The player stands in front of a priced item in a shop interior (SPEC-0050 section 8) and the world action caption does the work.

1. Prompt (each pass a buyable item is chosen, hero free): the Square caption "Buy" plus the item name (format "Buy %s", font 1, baseline at (327, 395), colour (160, 160, 90, 127)), the Square icon, and two number lines drawn in font 0, right-aligned to x 410: the price at baseline y 115 and the balance at baseline y 140 (nine-cell fields with thousands separators). The price is (160, 160, 90, 127) when it is within the balance, (128, 60, 90, 127) when it is above it, and the word "Exorbitant!" in that second colour for a price of 32767; the balance is (128, 128, 128, 127). There is no "cannot afford" label. These lines are drawn by the in-play state, so they appear only while the HUD does.
2. Square press, in the order of SPEC-0050 section 3: the buy hook (a script line, G6), then the refusal tests, then the add.
3. Success: no text, no sound from the shop; the balance falls by the price at once; the item is added by the world pickup routine itself, so the same pickup popup or showcase starts and the same quick-item auto-select applies (SPEC-0021, Auto-collect, steps 5 and 6; High). Equipment, stat-up items and treasure maps are taken from the shelf, other items are copied (SPEC-0050 section 8).
4. Refusal: a dialogue box with no wait, opened exactly like a level line: speaker = the active hero ("Tor" or "Roberta"), frame colour = the hero's design table 10 colour ((74, 100, 255) or (0, 222, 0)), the hero put into state 25 if it was not busy, and the active hero's stinger 9 played at volume 1.0 on the same pass (stinger indices 0 to 18 play; SPEC-0009). Three texts: "I could never afford that!" (price 32767; tested first); "I need another " + the shortfall (price minus balance, written with thousands separators) + the NeoPoints glyph + "!" (balance below the price); "I can't buy that now!" (the balance covers the price but the add failed). All three play the hero's stinger 9; a purchase that succeeds opens no box and plays no stinger. The add is made before the wallet is lowered, and the wallet is lowered by the price only if the add succeeded (a negative stored price therefore raises the wallet). "Succeeded" means that the add passed its gates; a buy that stores nothing in the inventory is still charged (SPEC-0050 section 3, step 5). One page, one line, "Finish" label, no sound on Finish, cue 0x97 when the box host sees it idle.
5. After the box closes the chooser returns the hero to state 1; the next pass the prompt shows again. A second press while the refusal box is open is not read by the shop (the buy test needs the hero outside state 25).
6. Carry limits: an item whose obtained count (SPEC-0021, Inventory, Obtained counts; not the held count) has reached its limit is not offered (it is not spawned, or it is removed as sold out after the pickup or purchase that brought the count to the limit), so a limit never produces its own message. The only text for a failed add is the third refusal.
7. Script sellers (map sellers and similar, SPEC-0050 section 6): a Yes/No prompt (G7) with a line that states the price, a "too poor" line when the balance is below the price, a thank-you line and the item give. They use the dialogue box only, and the money is removed by the script, not by the chooser.

Worked example (Tor, 80 Neopoints, standing before a 100-Neopoint potion placement): the caption shows "Buy" plus the item name; price line "100" in (128, 60, 90, 127) at y 115; balance line "80" at y 140. Square: the stinger-9 voice plays; a one-line box appears with the name "Tor" in blue, text "I need another 20" followed by the NeoPoints glyph and "!"; its letters appear one per 3 passes; after about one second the prompt row shows "Finish" with the Square icon. Square: the box clears. Next pass: cue 0x97, bars down. With 100 Neopoints instead: no box; the balance line reads 0, the price line turns to the second colour, and the potion is in the inventory.

### G9. Item gives and coin gives inside a line

A give record (kind 0x13) runs when the reveal reaches it, mid-line. The give has no text of its own. The pickup notice it asks for is the small item popup (quiet form): the item model grows near the screen centre, holds for 1.3 s and shrinks (SPEC-0021 Item showcase, modes 1 to 3); for coins it grows to scale 0.4 and shrinks at once. It is drawn in the 3D pass, so it shows beneath the box and bars. Coin gives (items 135 to 139: item 135 adds its count, 136 to 139 add 5, 10, 25 and 100) also write the coin-gain total to price caption line 1 (180 passes; added to the shown total while it is still up) and play cue 0xA5; the box host draws that caption every pass (SPEC-0035 section 15.2). Items 140 to 144 add no coins and write no caption. A give happens even when the same item was also granted by the script, and the carry limit still caps each request (Reward controls and script grants). High; the popup's size, place and spin are in SPEC-0021 (Item showcase).

### G10. Prize wheel and arena master interfaces

Both are dialogue prompts around a Square caption; neither has a menu.

- Wheel caption: label 5 "Spin Wheel" while the hero is at the trigger; once a spin has reached full speed, label 4 "Use" as the stop prompt. The caption rules are those of G2. The wheel host's walk-up greeting and every win, go-on, cash-out, loss and too-poor line is a level line in the box (G6); each go-on and the start question is a Yes/No prompt (G7) with the labels "Yes" and "No". The fee, pay-out tables, spin rules and lit-cell rules are in SPEC-0059 section 2. The fee is taken after the start prompt's Yes; the too-poor line shows at the press, before any prompt.
- Wheel worked example (pack 1023, 20 Neopoints): the caption shows "Spin Wheel"; Square: the box shows the start question (a Gamzan line about spinning for 15), with Triangle "No" on the left and Circle "Yes" on the right. Circle (cue 0x98): 15 Neopoints are taken, the music changes, the lamps flash for 70 passes, then a new lit pattern. After 1 s the wheel spins; the caption "Use" appears from the 92nd pass of the spin; Square stops it. On a win the go-on question names the new total (a line that states 20), Circle shows the go-on line and spins again, Triangle gives the cash-out line and 20 Neopoints as coins. On a loss a loss line shows and nothing is paid.
- Arena master (pack 1023 entity 66 and pack 1350 entity 24): a Yes/No prompt whose line depends on the ladder flags and on the last round's result, followed by a line for the answer. No selects a line and ends the talk. Yes selects a line, then starts the arena load (SPEC-0042 and SPEC-0045 give the packs and flags). One exception for each part: when the ladder's last flag is set (385 in pack 1023, 600 in pack 1350) and the round word is 0 or 1, there is no prompt, only one line (pack 1023 line 37 or 44, pack 1350 line 13 or 4); and in pack 1023, while flag 127 is set and flag 136 is clear, a Yes answer shows line 83 after the answer line and loads nothing. There is no list of fighters, and no Neopoint removal appears in the master's routines. The prompt has no talk partner, so its emote records queue nothing; the answer lines and the single lines are shown with the master as partner. (High.)

### G11. Card, quit and controller messages (box parameters)

| message kind | opener | reveal | alpha | prompt row | closes when |
| --- | --- | --- | --- | --- | --- |
| choice message (table 9 records with labels) | card choice routine | instant | 128 | labels: Circle label right, Triangle label left | Circle or Triangle |
| busy message (Saving, Loading, Formatting) | card busy routine | instant | 128 | none | not by the opener: after at least 3 passes plus 2.0 s the card operation starts with the box still up; when it returns the box is cleared and 2 more passes go by |
| quit confirmation (table 9 record 26) | pause page | as the choice message | 128 | Circle "Quit", Triangle "Resume" | Circle or Triangle |
| controller message (table 9 record 25) | any front-end state, each pass | instant | 128 | none | pad 0 ready again |

- Table 9 colours: errors and warnings (100, 0, 0); questions, saving and loading (74, 100, 255); the three success messages (0, 222, 0) (never shown in play; SPEC-0035 section 7). The text is single-page, wrapped at 410, with two substitution slots (Substitution codes).
- Table 9 label pairs (Circle label / Triangle label) are: records 0 and 1 "Retry" / "Continue"; records 2 and 7, 9, 10, 17, 20 and 22 "Yes" / "No" except record 2 "Yes" / "Cancel save"; records 3, 4, 6 and 24 "Retry" / "Cancel save"; records 11 to 14 "Retry" / "Cancel load"; record 19 "OK" / none; record 26 "Quit" / "Resume"; records with no labels are the busy messages (5, 15, 18 and 21), the success messages (8, 16 and 23) and the controller message (25).
- Box offsets: the controller message box is drawn with its y offset set to -150, so its base line is 345 - 10 L - 150. The memory-card check screen (the first screen after boot) draws the main box with the offset -100 while its messages are up (base line 345 - 10 L - 100) and sets it back to 0 when it leaves. The controller box has no name, no prompt row, and does not need the main box to be open. It draws over the box host and over every other front-end screen.
- Box placement for a message of one page in the card flows is otherwise as in G4.

### G12. Worked sequences

Sequence 1, a two-page line, Tor talks to a farmer (first page 75 plain characters on 3 lines, 1-line second page; a stop between them, no other control code):

1. Pass N: Square pressed with the caption "Talk" showing. Callback starts, both characters enter state 25, LevelMsg opens the line, the in-play state returns the box host code. HUD still drawn.
2. Pass N + 1 = update 0: HUD gone; bars 3.2 px; frame (30, 274, 446, 108); name "Farmer" in the partner's colour at (70, 285); first character at scale 0.1 at (50, 315). Hero and farmer turn.
3. Updates 1 to 224: one character per 3 passes; at update 30, 10 characters; bars reach 32 px at update 9.
4. Update 225 (3.75 s): the 75th character is drawn full; the page is flagged complete. Update 226: the prompt row appears: the label "Next" at x 384 and the Square icon, baseline 379. Square (update 230): cue 0x98 plays. That pass still draws the three-line frame, the name and the prompt row, and it draws the second page's update 0 (progress 0, first character at scale 0.1) at the old body baseline 315. From the next pass the frame is the one-line frame (30, 294, 446, 66), the name is at baseline 305 and the body at 335.
5. Cross held for the second page: five characters per 3 passes... the page completes in a fifth of the time, plus a short halt for each control code whose first byte is stepped over (Reveal and paging, item 3b).
6. On the update after the one that completes the second page, the label "Finish" shows at baseline 357. Square: text cleared, no sound. The next pass: the script resumes; if it has no further line, the hero returns to state 1 by the chooser; the box host sees an idle box: cue 0x97, bars shrink for 10 passes, play resumes with the HUD.

Sequence 2, a Yes/No question: update 0 as above. After the question has revealed, the row shows "No" at (128) with the Triangle icon and "Yes" at (384) with the Circle icon, baseline per G4. Triangle: cue 0x99, answer 0, box clears; the script reads false. Circle: cue 0x98, answer 1.

Sequence 3, button mashing: Square on update 0 (ignored); on update 1 (progress 1/30 above 0): the whole page shows; update 2: prompt row; Square on update 2: Next or Finish. So the fastest a one-page line can be dismissed is 3 updates (0.05 s).

### G13. Edge cases specific to the screens

- Order inside one box pass (High): the line count L is taken from the current page, the frame and name are drawn, then the buttons are read, then the prompt row is drawn, then the body. So on a Next press that same pass keeps the old page's frame, name and prompt-row positions and draws the new page's first update at the old body baseline; the new size appears on the next pass. On the pass that closes the box (Finish, Yes or No) the frame, name and prompt row are still drawn and the body is not.
- Empty page (text ending in a stop, 6 records) or a page of only control codes: the box shows the frame with no text (L = 1) and then "Finish"; the codes run when reached.
- Box open while the hero dies, a scene loads or a cutscene starts: the box is part of the world update/front end only; it is cleared with the world (a driver load clears the text; the same-text reopen quirk is in Edge cases).
- Start pressed while a line is open: ignored. Start pressed on the same pass as the Square that opened the talk: ignored too. The in-play state reads the openers before the box gate, but each opener first tests that nothing is busy, and a hero in state 25 counts as busy (SPEC-0035, Behavior 6); the callback has already put the hero into state 25 in that pass, so the box opens and no pause screen does (High). Select is refused in the same way.
- A script that opens a second line while one is open replaces it, and the new text starts at update 0 of its first page, also when it is the same line again (Edge cases, Same-text reopen, covers what is kept in that case).
- Extremely long names: the name is not wrapped or clipped and runs to the right; none on disc exceeds the frame.

## Edge cases and error handling

- Out-of-range flag index: test returns off; set and clear leave the bit map unchanged. The original still posts the notification (dropped by the slot-count test), and an out-of-range Set with a world loaded reads past the end of the cue table (result not defined; Progress flags, items 2 and 3). Default if unresolved (rewrite choice): do nothing and post nothing.
- Out-of-range table index: no record is returned; the caller shows nothing from the table.
- Watcher slot busy: the notification is dropped. It is not queued and not retried (Progress flags, item 4; High).
- Quest row with a start or done flag id of −1: never listed in the journal, whatever the gate or the show-all setting (the scan rejects only the exact value −1 in either id before any flag is read). This branch never applies to the disc data, since no row has −1.
- Quest row with stage 0: no map marker, even when its scene matches.
- Control types with no handler (and type 33, whose mask 4 never runs): skipped during reveal and draw nothing. A clean implementation must still advance past them using their length byte L. Types 23 and 24 occur with L = 9 as well as the longer lengths, so the length byte must be read for every code.
- Word wrap with no break opportunity: a word wider than the wrap width breaks just after its first overflowing glyph, so that line is wider than the wrap width by up to one glyph.
- Reveal back-scan: a back-scan for a space before the reveal frontier is computed, but its result is discarded, so it has no effect (confirmed 2026-11-09, High). The reveal uses the same line breaks as the line counter.
- Justification: a line is stretched only when it ended at a candidate and has another candidate before it, so a line with no gaps is never stretched. The divisor counts control-code bytes, so codes in a line reduce its stretch.
- Text ending with a stop (6 records on disc) leaves an empty last page: the box shows no text with "Finish" and needs one more Square press. 8 records have a last page holding only codes after a stop, and 21 records are a single page of codes with no visible character. One of the 6 (pack 1098, line 8) ends in two adjacent stops, so it has an empty middle page as well as the empty last page; no record has a middle page that holds codes only.
- Leftover authoring markup in a few lines (emote names ending in "]", with an underscore): "]" has no glyph in font 0 (8 uses) and draws nothing, and the underscore draws the SELECT glyph.
- The page buffer is 512 bytes with no bound check; a page longer than 511 bytes overruns it in the original (none on disc).
- A page whose line count reaches 1,000 logs an error (unreachable on disc; confirmed 2026-11-09, High). The page-break helper returns 1000 in that case; the page line counter prints a diagnostic at 1000 lines but keeps going.
- Kind 0x13 with a count of exactly 18 gives one item (quirk; Dialogue control records).
- Kinds 0x11 and 0x12 set and clear flags without notifying the watchers, unlike Set(i) and Clear(i) of Progress flags.
- Reproducible quirk: the speaker rule treats any name that begins with a control code as the hero, so a type-32 code alone is shown as the hero name.
- Memory-card messages use the same box as dialogue but are not table lines. Their text comes from design table 9 (see Memory-card and controller messages).
- The routines that set a flag range, clear a flag range and apply a stage are the handlers of command kinds 0x11, 0x12 and 0x19, bound at boot (Command binding). They have no other caller, so only a dialogue control record could run them, and the one such record on disc sits in a line that is never shown (High).
- Interaction prompt chooser with nothing to do: there is no default prompt. On the special-state branch the caption is hidden when no talk claims and no buyable item is chosen, so a caption set earlier in the pass (for example "Save Game") is not shown. On the idle path a Square press with no target goes to the stance rule (state 22).
- **Talker reorder tolerance (quirk)**: the reorder swaps entries i and j (j later) when distance(j) < distance(i) + 1.0, so a talker up to 1.0 unit farther can become leader. Reproduce it.
- **Sticky leader**: a leader that stays eligible is kept for 90 ticks even when a nearer talker is eligible.
- **Lock-on steal**: a lock-on leader that is nearer than the talker leader, or at the same distance, becomes the candidate; with no talk callback it starts nothing and the idle list runs.
- **Out-of-range claim (quirk)**: a candidate with a registered talk callback claims the press even beyond 5.8 units (up to the 20-unit list range), so no door prompt, Grab, Feed petpet, Read Book or Square-with-no-target step runs while it is the candidate. While its callback thread runs, the same holds.
- **Caption overwrite**: the last caption writer in a pass wins; a hide by the special-state branch removes a caption set earlier in the pass.
- **Dead prompts**: Sidle (11), Fill water bucket (12) and Use Rope Gun (24) are in the chooser, but their tests always fail in this build.
- **LevelMsg on a busy hero**: a busy hero is not put into state 25; the line is still shown. LevelMsg never saves the hero's previous state, so a later EndConversation can only restore a state saved by SetConversationTarget.
- **LevelMsg out of range**: nothing is shown and the call does not wait, even with wait = 1.
- **Stale emotes (quirk, High)**: the emote queues are cleared only at spawn and by SetConversationTarget (and its WithOrient form). Hero emotes requested while the hero is busy (not in state 25, so the consumer does not run) stay queued, up to the 4 newest (a push onto a full queue drops the oldest; High, D718: the push shifts the three older entries down by one when the count is already 4 and writes the new one last, with 12 bytes per entry). They play at the next level message that puts the hero into state 25. Reproduce.
- **Partner emotes with no partner**: a line shown by LevelMsg with no talk partner runs its kind 0x10 and 0x16 records but queues nothing; the hero kinds 0x17 and 0x18 still queue on the selected hero.
- **One press, several actions**: one Square edge can open the save screen and start a talk, or put the weapon away and act in the idle list (Interaction prompts, Precedence).
- **Leap with no pad input**: a hero in states 7 to 10 or 43 to 46 with a kind-3 candidate that passes the probes, and with no climb target (neither climb entry finds one), goes to the leap state even when no button is held (Behavior 9 of SPEC-0033; High).
- **R2 or Circle edge with the mode word outside 0 and 1**: the edge test fails even when the bit is set (High, D718: the attack edge counts only when the mode word is 0 or 1; see Interaction prompts, Gates, rule 3).
- **Square hold in the stance states**: in states 22, 39 and 40 the hero stays while Square is held and returns to state 1 on the first tick it is not held and on which the chooser reaches its last step (an earlier claim, grab, door, petpet or book entry keeps him sneaking). A level prompt (script-prompt flag) blocks the state 22 entry for that tick.
- Purchase prompt for an item with no name: the 18 nameless ids (SPEC-0021) are coins, hidden and removed rows; none of the 3,413 item placements on the disc names one, so no shelf or pickup ever offers one (High).
- Text window: its lines and the prompt row are drawn only while the open check passes.
- Chooser first: the chooser runs before the rest of the hero's button chain and ends the chain on any Square or attack edge, so the later chain steps do not run on such a tick (SPEC-0033 Controls, rule 5). The one exception is a Square press while guarding (Interaction prompts, Gates, rule 4).
- Input disabled: when the hero ignores the pad (input-enable setting off, or a game-state code of 1 or more other than 3 and 4), no Action press reaches the target rule (SPEC-0033 Controls, rule 2).
- Line with no text: nothing is drawn and the result is 0 (Line alignment, step 1).
- Centre mode with an odd width: the half width rounds toward zero, so the shift is one unit less than the exact half (step 3).
- Start x below 16 in any mode, including mode 0: the start x is raised to 16 before drawing (step 4). A right-aligned line wider than its start position therefore starts at 16, not at a negative x.
- Mode 3 lifts the text by its measured height (newlines × line height + the last glyph's quad height), not by a glyph advance (step 3). It is used only by DisplayScreenMessage, whose calls are never reached.
- Speaker test and case: "HERO", "hero" and "[HERO]" are also treated as the hero placeholder, because the compare ignores the case of A to Z (none occurs on disc).
- **Same-text reopen (High, raised 2026-11-09; the test is a pointer comparison, not a text comparison):** every substituted text lives at the same work-area address. When the box opens a text at the address it already shows (the same line again, or a second substituted message while one is open), it keeps the choice mode with its two labels, the last answer and the last Next or Finish label, which a new text would clear. The page stop is searched again from the start of the text, and the speaker override is always cleared, for the same text as for a new one. It still restarts at the first page and resets the reveal. On disc the table-9 messages hold no page stops, so the visible effect is limited to the kept choice. A line whose second or later page is showing does not count as the same text, because the box then holds the address of that page. No disc path shows a kept choice: every reopen that follows a pending choice is itself a choice message, which sets the choice again (Open question 65).
- Substitution slot index: k is not range-checked; only k = 0 and 1 occur on disc (Substitution codes).

### Edge cases: accents and breaks

- Accent: a non-vowel with a valid accent code returns the input. A vowel with an unknown code returns the input.

### Reward controls and script grants

A dialogue line's reveal-pass item control runs when the reveal reaches that record, even if the caller separately grants the same item before or after showing the line. The line engine does not skip the control based on the script's item grant. Inventory category limits still apply to each request: Howell's duplicate Faerie Bottle request remains capped at one carried item, while the uncapped Fire Mote requests can add one during line 52 and 100 after it finishes (SPEC-0045 pack 1300; SPEC-0044 pack 1327). The shared world-enable field controls whether the common add requests an item-received notice; Resolved (D718): the notice is the quiet item popup of Giving items inside a line (G9; SPEC-0021 Item showcase, mode 1), shown only while the world-enable field is non-zero; with it zero the item is added and no popup starts (High).

Quirk of the item-give control (kind 0x13; High for the code, never met on disc): a count of exactly 18 is replaced by 1 before the add request is made. No line on disc has that count (the 166 give codes carry counts 1, 3, 6, 10, 11, 50, 100, 200, 300, 350, 400, 500, 550, 750, 800, 1000, 1019, 1200, 1500, 1600, 2000 and 2500; 94 of them are 1), so the rewrite may treat the quirk as optional.

## Test vectors

Synthetic inputs, not copied from the disc.

- Control code: n = 3 (one argument group), L = 11, type 2. The argument bytes hold two escape pairs and two plain bytes and decode to four values (1, 0, 2 and 3). The next code starts 11 bytes on.
- Stop code: n = 2, L = 5, type 4, value 6. It is a page stop with no arguments.
- Advance rounding: an advance of 2.4 gives 2; 2.5 gives 3; −2.5 gives −3.
- Line break, synthetic font: letters with advance 8, space and underscore with advance 4, wrap width 30. Text "aaa aaa aaa" (spaces at indices 3 and 7): running widths reach 24, 28 (after the space), then 36 at the next letter, so the break falls after the space at index 3; the second line breaks after the space at index 7; the third line is "aaa". Text "aaa_aaa_aa" (underscores at indices 3 and 7): the line-break search gives the same breaks as the space version, after indices 3 and 7, and the last line is "aa".
- Glyph quad (synthetic): pen x 100, baseline 200, x bearing 1, quad width 17, quad height 21, descent 2, s = 1: the quad runs from x 101 to 118 and from y 181 (top) to 202 (bottom). Texel bounds 2,600 and 2,856 (sixteenths) give texture u from 162.5 to 178.5 texels; the bounds set the texture coordinates only, not the quad size.
- Font 0, code 0x41 (from the disc): map value 22, glyph index 21: advance 17, quad 17 × 21, x bearing 0, descent 2; texture bounds (162.5, 36) to (178.5, 57) texels.
- Composite, font 0, code 0xE9 (from the disc): map value 119, so k = 119 − 1 − 102 = 16: base "e", accent 0xB4 (acute); the advance is that of "e" (14; its quad width is 15).
- Break with stretch: letters advance 8, space advance 4, wrap width 30, text "aa a aa aaa". Line 1 is "aa a" plus the consumed space, width 28, stretch min(2 / 4, 1.5) = 0.5 per glyph. Line 2 is "aa" plus the space, width 16, not stretched (one candidate). Line 3 is "aaa".
- No candidate: "aaaaaa" with letters of advance 8 and wrap width 30: line 1 is 4 letters (width 32), line 2 is "aa".
- Box: L = 1 gives yb = 335, frame (30, 294, 446, 66) and prompt row y 357. L = 2 gives yb = 325, frame (30, 284, 446, 87), name baseline 295, body baselines 325 and 346, prompt row 368.
- Reveal at rate 10 with step 1/30: one character every 3 updates. A page of 5 plain characters is complete in update 15; with Cross held, in update 3.
- Speaker: during a talk, a record whose speaker is "Brigson" shows the partner's name. A record whose speaker is "Hero" with hero flag 1 shows "Roberta" with frame colour (0, 222, 0).
- Choice: a Circle press gives result 1 and LevelPrompt true; a Triangle press gives result 0 and false.
- Command record, set one flag (synthetic): marker, n = 4, length 16, kind 0x11, V = 12 (flag 10, reveal pass); first group the byte 0xA0 then escape pairs for 1, 0 and 0, decoding to 416; second group four bytes 0xFF, decoding to −1. Result: flag 416 on; no watcher is told.
- Watcher re-arm (synthetic): a callback registered for flag 5, ending in the same step it starts. Frame 10: Set(5) starts it; frame 10's step runs and ends it and the slot is free. Frame 12: Clear(5) runs it again (new value off, old value on). Two Set(5) calls both in frame 10 run it once. If the callback instead waits 3 frames, a Set(5) in frame 11 is dropped and one in frame 14 runs it.
- Set a range: kind 0x11 with arg0 = 100 and arg1 = 103 sets flags 100, 101, 102 and 103. With arg0 = 103 and arg1 = 100 only flag 103 is set.
- Money reward (synthetic): kind 0x13, length 19, V = 20 (flag 18); arg0 = 135, arg1 = 500: the party gets 500 Neopoints.
- Count quirk: kind 0x13 with arg0 = 50 and arg1 = 18 gives one item 50, not 18.
- Reveal count: progress 2.0 with rate 4 gives floor(8 + 0.001) = 8. Progress 0.2 with rate 5 gives floor(1.0 + 0.001) = 1.
- Progress tier: flag 220 off, flag 248 on → tier 0. Flag 220 on, 248 off → tier 1. Flags 220 and 248 on → tier 2.
- Variant: flag 216 on, key 2, flag 10 on, flag 322 off → 1. Set flag 322 on → 0.
- Range: distance 5.8 with Action pressed → does not fire. Distance 5.79 without Action → hint 8 shown, does not fire. Distance 5.79 with Action → fires.
- Out of range: test(1000) → off. Set(1000) → no bit changes (rewrite choice: no notification either; Progress flags, item 2).
- Set then clear: set(248) posts on, bit becomes on; clear(248) posts off, bit becomes off.
- Quest row: start flag 5 and done flag 7, flag 5 set and flag 7 clear: listed; with flag 7 set: not listed. A flag id of −1 in either position: not listed, even with the show-all setting on.
- Quest row: stage 0 with a matching scene: no map marker. Stage 2 with a matching scene: marker shown.
- Button bits (synthetic): held word with bit 7 set and edge word with bit 7 set: Square held and Square edge are both true. Held word with bit 5 only: R2 or Circle held is true and R2 or Circle edge is false. Edge word with bit 5 set and mode word 2: R2 or Circle edge is false.
- Leap without a button (synthetic): hero in state 8, pad word zero, the climb entry (state 21) and the second climb entry (state 41) find nothing, leap predicate passes. The hero goes to state 28.
- Stance group order (synthetic): hero in state 43 and the climb entry finds a target. The hero goes to state 21 and the second climb entry (state 41) does not run.
- Action edge (synthetic; High for the rule, D718): Square edge with a range-gated target 4.0 units away and no busy state: the target fires once. The same tick's Cross edge does not also run, because the first acting step ends the chain.

- Line alignment, centre: start x 100, width 33, mode 1. The start x becomes 84 (100 minus 16).
- Line alignment, right: start x 100, width 50, mode 2. The start x becomes 50.
- Floor: start x 10 in mode 0 gives 16. Start x 10 in mode 2 with width 50 gives −40, which the floor raises to 16.
- Mode 3: start (50, 200), a one-line text whose last glyph has quad height 17, gives start (50, 183) before the floor. A two-line text in a font of line height 14 whose last glyph has height 12 gives (50, 174). The x value is unchanged.
- Measure: letters of advance 8, spacing −2, scale 1: "aaa" gives W = 18. With spacing 0, W = 24.
- Compare: "hero" against "Hero" gives 0 (match). "Heroes" against "Hero" is not 0. "[HERO]" against "[Hero]" gives 0.
- Substitution: slot 0 = "1". The text "slot ", then a substitution code (marker, n = 3, L = 13, type 5, V = 34, then four escape pairs for the values 0, 0, 0 and 0), then "." gives "slot 1.". The page length after substitution is 7 bytes.
- Substitution: the same code with first argument 1 (the first escape pair for 1) and slot 1 = "96" gives "96" in place of the code. Two substitution codes in one text are both replaced, left to right.
- Substitution slot number: setting a slot to the number 0 gives "0"; setting it to 1234 gives "1234".

### Test vectors: talk, prompts and level lines (synthetic)

1. Caption lifetime: "Talk" is set on pass n only. It is drawn on pass n and the count is 0 after the draw; pass n+1 shows nothing.
2. Talk: hero idle, talker leader at 4.0 units, entry flag 1, no buyable item: "Talk" is shown; S starts the callback once. A second S while the callback still runs shows nothing and starts nothing.
3. Range edge: the same at 5.8 units: nothing is shown and nothing starts. A door prompt 13 posted on the previous tick is not shown, and S does not set the confirm flag (the claim).
4. Buy first: a buyable item and a talker leader at 3.0 units with a callback: "Buy" with the item name is shown; S buys; the callback does not start.
5. Lock-on steal: a lock-on leader with no talk callback at 3.0 units and a talker leader at 4.0 units: no talk, and the idle list runs. Talker at 2.9 units: talk. Both at 3.0 units: the lock-on leader wins.
6. Talker order quirk: eligible talkers at 5.0 units (entry 0) and 5.5 units (entry 1), on a reorder: 5.5 < 5.0 + 1.0, so they swap and the leader is the one at 5.5.
6a. Ineligible entries are left out (range 20.0, cosine 0.5): list A (3.0 units, behind the hero, cosine -1: ineligible), B (18.0, cosine 0.9), C (10.0, cosine 0.8), D (25.0: ineligible), leader not kept. E = 2. First pass: B, C, A, D. Pairwise pass over positions 0 and 1: C is 10.0 < 18.0 + 1.0, so they swap: C, B, A, D. The leader is C at 10.0. A pass over all four positions would swap A (3.0 < 11.0) to the front and an ineligible talker would hide both eligible ones; the original does not. With C at 18.5 instead (B 18.0 first): 18.5 < 19.0, they swap and C leads; with C at 19.0 they do not.
7. Sticky leader: the leader stays eligible and is kept for 90 ticks while a nearer talker is present; on the 91st tick the list is reordered.
8. Default door, exterior current: on tick t the door step posts 13. On tick t+1 "Enter" is shown; S on tick t+1 sets the confirm flag, and the door step on tick t+1 clears it and travels.
9. Interior current: the door prompt is 26 ("Exit").
10. Script door with context 13: S on the press tick starts the callback, and the confirm flag stays 1 until any world is next made current, which sets it to 0 for both heroes (SPEC-0006, Door prompt and confirm). If the callback makes no world current and the hero touches a default door before any such call, that door travels on the first contact tick, with no prompt. After a callback that enters an interior, a default door at the arrival point only shows its prompt.
11. Script door with context 0: the callback starts on the first contact tick, with no press.
12. Save point and talk, both 3 units away: S opens the save screen and starts the talk callback; the caption shown that pass is "Talk".
13. Save point and book station: "Save Game" is shown and "Read Book" is not; S opens the save screen only, and the pending book index stays set.
14. LevelMsg(500) on a 100-line table with wait 1: returns at once; the hero's state is unchanged and nothing is shown.
15. LevelPrompt(500, W, −1): returns false at once. LevelPrompt(3, W, −1) answered with Circle: true.
16. SetConversationTargetWithOrient(id, 1, 0): the entity's partner is the hero and the hero has no partner. A line whose speaker is "Brigson" shows "Brigson", and the hero does not turn.
17. Hero in state 25, the box closes, and the chooser runs before the next line: the hero goes to state 1.
18. Idle, no target, S: state 22. Next tick, Square still held: state 22. Square released: state 1. The same press with a script prompt up that tick: no state change.
19. Weapon out, S, door prompt 13 pending: the weapon is put away and the confirm flag is set in the same tick.
20. DisplaySquareButtonContext(4) while the word at 0x35C9A0 is 1: nothing is shown and the script-prompt flag is unchanged.
21. Emote target: SetConversationTarget(id, 0), then a line with a kind 0x10 record (id 51) and a kind 0x17 record: the 0x10 entry goes to the entity's body queue and the 0x17 entry to the selected hero's body queue. The same line shown by LevelMsg with no partner: only the 0x17 entry is queued.
22. Kind 0x16 with id 127 during a talk: the partner's face queue gets (no directory, position -1, 127); the face animation 127 plays and no clip starts.
23. Stale emotes: the hero is busy (state 48) when LevelMsg reveals five kind 0x17 records; the hero stays out of state 25 and the four newest stay queued. A later LevelMsg that puts the hero into state 25 plays them in order.
24. Rotation (Proximity talk frame and line rotation): one callback shared by entities 1 and 2, with branch 1 (flag F set) a first-once rotation of lines 10, 11, 12 and branch 2 (F clear) a cycle of lines 20, 21. With F clear: talks to entity 1, entity 2, entity 1 show 20, 21, 20. Set F: the next talks show 10, 11, 12, 11, 12. Clear F again: the marker differs, so the next talk shows 20. With a shared counter (no marker) instead, the first talk after setting F, made when C is 1, shows 11. A branch that chooses no line: no conversation starts and the hero's state is unchanged.
25. LevelMsg wait (synthetic): LevelMsg(3, W, 0, 0) on a valid line returns in the same tick with the box open; LevelMsg(3, W, 0, 1) returns in the tick after the Finish press.
26. Slow-down (synthetic): if every main-loop pass takes two vertical blanks, a page of 5 plain characters is still complete in update 15, which is now 0.5 s.
27. Card removed during a monitored choice message: the routine returns -1 with the box still open. The next message, a choice message, shows its own two labels, and its result is -1 until Circle or Triangle is pressed.

### Test vectors: accents (synthetic)

- Accent: base E with the second accent code gives the accented E of accent index 1 (position 11 of the 40 entries). Base X with any accent code returns X. Reverse lookup of an accented entry returns its plain vowel.

### Test vectors: real text and the real font (disc)

- Line breaks with the real font 0 advances (wrap width 410; advances of this disc: D 16, n 14, apostrophe 8, space 10, comma 10, period 9, a 15, e 14, H 15). Pack 909, first text table, lines 39 to 43 are Mama Patricia's, and each starts with one control code of width 0. The text after that code:
  - Line 41 (69 characters, total unwrapped width 837): line 1 is the first 32 characters (31 plus the consumed space), width 370, so the leftover is 40 and the per-glyph stretch is min(40 / n, 1.5) where n = 31 plus the length of the control code in bytes. Line 2 is the next 32 characters, width 381, leftover 29, stretch 29 / 31 = 0.9355 (no control code in this line). Line 3 is the last 5 characters, width 66, not stretched. The page has 3 lines.
  - Line 43 (59 characters): line 1 is 33 characters, width 396, leftover 14, n = 32 plus the control code; line 2 is the last 26 characters, width 314. 2 lines.
  - Line 40 (63 characters): line 1 is 33 characters, width 409 (one unit under the limit; the next word would pass 410), leftover 1, line 2 is 30 characters, width 387. 2 lines.
  - Sum: 370 + 10 (the consumed space) + 381 + 10 + 66 = 837, the sum of all 69 advances.
- Box for the 3-line page of line 41: yb = 345 - 10 x 3 = 315; frame (30, 274, 446, 108), where 274 = 315 - 20 - 21 and 108 = 3 x 21 + 4 + 21 + 20; speaker baseline 285; body baselines 315, 336 and 357; prompt row baseline 315 + 63 + 1 = 379.
- Prompt labels (font 1, spacing -1, E = 32, x = 384, row baseline 379). "Next": advances 9, 8, 10, 7, so the width is 34 - 4 = 30 and the label height (the last glyph's quad height) is 17. gx = 384 - trunc((30 + 16) / 2) = 361; text x = 361 + 16 = 377; text y = 379 + 16 - 8 = 387 (both halves, the icon extent 32 / 2 and the label height 17 / 2, are 16-bit integer halvings that truncate toward zero, so the text is placed on a whole pixel row; High). "Finish": advances 7, 5, 8, 5, 8, 8, width 41 - 6 = 35, height 17; gx = 384 - trunc((35 + 16) / 2) = 384 - 25 = 359; text x = 375; text y = 387.

## Open questions

Numbers of removed questions are not reused.

1. Resolved: the type-3 handler is never exercised: no type-3 record occurs in any line table on disc, so a rewrite need not implement it (High). Answers: proactive (open close-out).
2. Resolved: **Front-end pass rate while a box is up.** One box update per main-loop pass, at one pass per vertical blank with no catch-up and a fixed step, so 60 per second unless a pass overruns; the reveal then slows with the game (Reveal and paging, Pacing). **[High]**
3. After the final page. Resolved: a Square press clears the text, and the box host state then plays cue 0x97 and returns to play (Choices, input and release).
4. Resolved (High): the partner's data block is the character's own kind-3 placement record. The single routine that stores the block pointer in a character is the bind of a region character to its record, and every other reader of that block (default mode word, alarm group, emerge words, drop ordinal) uses kind-3 offsets (SPEC-0038, Open question 1; SPEC-0029, spawn record row). So name at +0x20 and colour at +0x40 are the record's fields. Raised (D718; High): the line-show call itself reads the partner's block pointer and takes the name from block offset +0x20 and the colour bytes from block offset +0x40 whenever a talk partner exists and the record's speaker is not the hero placeholder; with no partner it uses the record's own name and colour.
5. Resolved: a raw string has no name and the colour (128, 128, 128), with frame alpha 45.
6. Box buttons. Resolved: Square advances, Circle answers 1 (cue 0x98), Triangle answers 0 (cue 0x99) and holding Cross reveals five times faster, all read from pad slot 0 (Reveal and paging; Choices, input and release).
7. UI label table. Resolved: design table 13 of archive resource 533 (SPEC-0024); the box uses labels 0x10, 0x11, 0x21 and 0x22 (Dialogue box layout).
8. Resolved: what sets side-quest flag 593 (High). It is the done flag of side-quest row 229 (stop the traitor Sir Kaherdin) and is set by exactly one routine, a callback in resource 777 that waits until five enemies are dead: the three Thugs and two Rogues of that pack's character set 2 (AI 6 to 10). The callback is started only while flag 592 is set (a scene in pack 772, the Sir Kaherdin scene, sets it) and 593 is clear; it then sets 593 and gives the hero one item 152. No other script, stage row, dialogue command or boot routine sets or clears 593. In proximity talks, flag 593 selects between the two line sets for eight callbacks in resource 777, four in 1017 and one in 1300; the chain, its test vectors and the identified aftermath lines are in SPEC-0049, Flags 592 and 593, and OQ20. The 593-set line sets are shown only after that kill. This is script-specific selection, not a general dialogue-engine rule. The remaining per-module line-index and flag mapping stays with the level-script specs.
9. Resolved: the boot bitmap is zero; a confirmed new-game start clears all flags, applies the selected start-index stage rows (none for index 0), then sets flag 707. The Act 1 opening in pack 909 next sets flag 1 and clears flag 706. A loaded game instead restores its saved bitmap. The full start-index and stage-row behavior is in SPEC-0049, New game and start indices (SPEC-0026; High).
10. Resolved: the per-flag table is design table 2 of archive resource 533 (SPEC-0024, Progress-flag cues): per flag a journal kind and a stinger value. The weight-1.0 call plays stinger v - 1 at volume 1.0 through the game's music and stinger player (SPEC-0009). It runs only when the flag rises with a world loaded (Progress flags, item 2). **[High]**
11. Resolved: the distance for the 5.8 test is the 3-D length between the hero's and the candidate's positions (Interaction range and target choice).
12. Resolved: a notification for a busy slot is dropped, not delayed; Clear posts on every call (Progress flags, items 3 and 4). The world manager polls callback-task completion during its update and clears the slot’s busy handle after the callback task exits, so the slot can accept a later notification. **[High]**
13. Resolved in part: for character rendering, a true result of this check enables a bind-time override of the two skin-colour channels to RGB (155, 123, 193) and (101, 81, 126); the other colour channels retain their placement values (SPEC-0040, Behavior 26). This does not select alternate dialogue text. Resolved: the variant key is the pack's sound selector, a disc value from 0 to 11 that no run-time code writes (High); the override is therefore decided by the pack's selector and flag 216 alone.
14. Resolved: the writer classes and dialogue-control record survey are in SPEC-0049 (Who writes the flags). The only kind-0x11 dialogue control record sets side-quest start flag 416, in a line that is never shown; no kind-0x12 record occurs, and dialogue control records set or clear no main-story flag. A separate active level-script talk callback also sets 416: in Market Town (module 991), Prince Tourin (entity 14) sets it on the first eligible talk when flag 417 is clear and 416 is clear. Quest row 173, The Gelert Family Crypts, uses 416/417 (SPEC-0049, quest table). Thus, from a clean-zero flag bitmap, if play reaches that module and invokes this callback, the row passes its start-on/done-off listing gate after the talk. The callback later sets 417 and removes item 12 when 416 is already set and item 12 is held. This establishes a script-local clean-start path, not that a particular travel order or encounter is guaranteed. The dialogue control record in pack 772 that would also set 416 sits in a line that is never shown, so this talk is the only writer of 416 in play. [High for branch and row mapping; route conditional]
15. Resolved: the purchase rule is specified in SPEC-0050, section 3 (Shop purchase from a world prompt; High). Answers: proactive (open close-out).
16. Resolved: the show-all setting is a debug override whose word is zero on disc, and the test is "start flag set and done flag clear" (Quests; SPEC-0049, Quest steps and the journal; High). Concrete reachability boundary: Angry Mozitos row 204 (flags 521/522) stays unlisted from a clean new game because the known boot, stage-table and level-script survey finds no setter for either flag; see SPEC-0049, Open question 9. This does not cover externally modified saves.
17. Resolved: the two linked ids are the row's start flag and done flag, progress-flag ids in the 743-bit bitmap (Quests; SPEC-0049; High). Applied to main-story row 3, Talk to Mum, the gate is flag 110 on and flag 111 off. The static farm path supports this clean-start sequence: the Whinny group routine sets flags 107 through 110 as the count of penned Whinnies rises to three; then Patricia's first task talk with 110 on sets 111. Thus row 3 becomes listed after all three Whinnies are penned and before that talk, and is hidden after the talk sets 111. Pack 909 resets an incomplete roundup on activation but preserves the all-four-flags-complete state. This describes the known gates and callbacks; it does not claim a live-play run or prescribe a penning order (SPEC-0049, Who writes the flags; SPEC-0045 pack 909; SPEC-0058 Act 1 progression).
18. Resolved: +0x00 is the row kind (0 main story, 1 side quest). The stage is 0 (no map marker) or 1 + row kind; it is fixed disc data and no event moves it. A step is completed only by a script setting its done flag (Quests; SPEC-0049; High).
19. Line step. Resolved: 21 pixels (the font 0 line height), and all lines of the page are drawn (Dialogue box layout).
20. Resolved: there is no choice cursor. Cue 0x98 plays on an advance and on a Circle answer; cue 0x99 on a Triangle answer.
21. Chooser order. Resolved: the full order is in Interaction prompts; every prompt id is a table-13 label, and 0x8D is an animation number, not a line request.
22. Resolved: the rule after an accepted prompt is SPEC-0050, section 3 (price take, buy hook, carry limit; High). Answers: proactive (open close-out).
23. Resolved: the hint is table-13 label 8 ("Talk"), the caption of the talk entry, which is the chooser's second step (Interaction range and target choice).
24. Resolved in part: font 2 is used by the in-play journal's quest-objective rows (the row drawer reads font id 2; SPEC-0035, section 14.3 and OQ129). The book reader uses a separate type-2001 font descriptor with the same code map as font 2, but its own glyph metrics; it is not the resource-532 font-2 descriptor. Font 1 is confirmed for dialogue-box prompt labels. Front-end text nodes select a font through their label binding, but a complete screen-to-binding survey of font-1/2 users is not established here.
25. Resolved: the field at the array pointer plus 0x1C is the height field of glyph record 1, which is the font's line height. The array pointer points at the glyph records, with no header (Fonts).
26. Glyph bounds. Resolved: the four s16 values are the glyph's texel bounds in its sheet, in 1/16 texel (Fonts).
27. Resolved: no text uses composite letters: all accent anchors are zero on disc, and no dialogue on disc uses them, so the rewrite draws every letter as one glyph (High). Answers: proactive (open close-out).
28. Resolved: the stretch applies to every wrapped line that ended at a candidate and has another candidate before it; the leftover width is in canvas pixels (Text layout and glyph drawing, rule 6).
29. Resolved: the stage table pairs and triples are design tables 11 and 12, and the message table is design table 9, of archive resource 533 (SPEC-0024).
31. Prompt ids. Resolved: every prompt id is a table-13 label index (Interaction prompts, Prompt ids, Chooser order).
32. Chooser Square-hold rule. Resolved: it is the stance hold of states 22, 39 and 40 (Interaction prompts, chooser step 3); the R2 or Circle hold belongs to SPEC-0033 Controls.
34. Button-read gate. Resolved: the bit-0 global word gates the button reads, together with a game mode of 0, 3 or 4, or below 0 (Interaction prompts, chooser step 1; High).
35. Resolved: the chooser runs the grab-point leap predicate in two places (the stance-group step of the special-state branch and the idle list). Both places call the same predicate (it takes no second argument) and both write state 28 when it passes. The predicate itself requires the hero's state to be one of the jump states 7 to 10 and 43 to 46 (it also accepts state 11), the hero's +0xA04 cooldown at or below zero (the 60-tick grab-point cooldown of SPEC-0033, Behaviors 3A and 9) and the hero not already in state 28. So the cooldown is checked only for a hero in those states, never from a stance state. The special-state copy (the stance-group step) is run only after a gate that accepts the jump states without state 11, after the two climb entries (21 and 41) have failed, and it returns right after writing state 28. The idle-list copy runs after the two climb entries have failed and relies on the predicate's own state test; state 11 is an occupied state that does not reach the idle list (High). After writing state 28 the idle-list copy also puts the weapon away if it is out, as the idle climb entries do (it never fires from there, so this has no effect). Start the grab-point leap exactly as SPEC-0033 Behavior 9 describes, with no dialogue-specific state. **[High]**
36. Fold table. Resolved: the compare folds only A to Z to lower case, so the speaker test ignores case (Text comparison and page stop search; High).
37. Resolved: **Keyword scan.** It is the box's next-page stop search over the control-code handler registry: a position is a stop when it holds the marker and its type parses as 4 (Text comparison and page stop search). **[High]**
38. Floor: start x or width. Resolved: it is a left-margin clamp of the start x to at least 16, in every mode (Line alignment, step 4; High).
39. Mode-3 axis. Resolved: mode 3 lifts the screen y by the measured text height (Line alignment; High).
40. Offset source. Resolved: the four offset floats are the colour tint factors of the front-end text-node draw (SPEC-0035, Section G; High).
41. Resolved: **Byte storage of offsets.** The four values are the text's start colour R, G, B, A, stored and drawn as unsigned bytes; a value above 255 wraps to its low 8 bits (Text layout and glyph drawing, rule 12; SPEC-0035). **[High]**
42. Answered: see SPEC-0035, Section G (a front-end label binding record, not a glyph record).
43. Run search callers. Resolved: the search runs on the entity-id table for GetAssetGroupCharacterRange (Record search by run; SPEC-0006 and SPEC-0030; High).
44. Answered: see SPEC-0006 and SPEC-0030, CharacterIndex (region pool slot keys).
45. Grouped lookup tables. Resolved: the records are the entity-id table and the group keys are the world's region pool keys (Grouped record lookup; SPEC-0006 and SPEC-0030; High).
46. Answered: see SPEC-0029 (the debug value printer of the monster-parameter schema).
47. Answered: see SPEC-0029 (a schema field of a monster-parameter record).
48. Catalogue slot 3. Resolved: the routine is a one-shot effect spawn, not a message (Text message ids for the shared box; SPEC-0034 3.16; High).
49. Line-break conflict. Resolved: the routine that counts only NUL and space is never used (Line break search; Text layout and glyph drawing, rule 3).
50. **Accent table bytes.** Resolved: the 40 Latin-1 codes are at data address 0x321528, the four accent codes at 0x321550 and the ten vowels at 0x321558 (Fonts and Accent rule).
51. **Colour byte 3.** Resolved: byte 3 of the colour word is not used by the text box; the frame alpha is 45 whatever its value.
52. Kinds 0x16, 0x20 and 0x22 against the observed-codes table. Resolved: kinds 0x20 and 0x22 are the speaker override set and clear records, which have no arguments, and kind 0x16 is the partner face emote with no clip (Dialogue control records; High; Medium-High for the label).
54. Kinds 0x11 to 0x15 and 0x19. Resolved: they are the command kinds of Dialogue control records, none is a sound request, and the line tables hold 174 of them (166 of kind 0x13, 7 of kind 0x15 and 1 of kind 0x11).
55. Emote triggers. Resolved: emote records occur only in dialogue line text and run when the reveal of a shown line reaches them; there are no idle, hit or pickup lines and no barks or greetings (Dialogue control records, Who emotes; High).
56. **Hero record for kind 0x17.** Resolved: kinds 0x17 and 0x18 act on the selected (controlled) hero, and the Roberta shift of 183 is read from that hero, the same hero whose name a "Hero" line shows. **[High]**
57. **Kind 0x10 records outside line tables.** Resolved: the 29 extra kind 0x10 matches are not in any line table (11 lie inside texture chunks of packs 776 to 789), so the text box never reads them. **[High]**
58. Resolved: no. Within one reveal each control record runs exactly once (Reveal and paging, item 3a). A record runs again only when its page is revealed afresh, that is when the reveal of that page restarts from progress 0, or, as an original quirk, when it still lies in the page buffer just behind the end of a later page, of the same or of a later text (Reveal and paging, items 4b and 4c). **[High]**
59. Level-message dispatch. Resolved: LevelMsg always shows the named line in the shared box (Showing a level line). Resolved (D738): the earlier unnamed count of 4,626 came from fixed-number calls only and missed the lines a branch chain or a data table picks and the prompt-call lines; with those followed, 1,671 lines are named by no call (Line use; Medium-High).
60. Script thread order. Resolved: level-script threads and the chest press thread step after the selected hero's update and before the front end in each pass (SPEC-0030, Per-tick script step; SPEC-0026, main loop step 8.1.12; High).
61. Talker and lock-on flags. Resolved: the sets do not overlap in practice; the townsfolk routine clears its lock-on eligibility word +0x800 on its first tick (SPEC-0036), and a class-17 enemy is never a talker (Interaction range and target choice; Medium-High).
62. Resolved: **LevelMsg wait values.** Every LevelMsg that runs in play passes wait 0 or 1 (831 sites pass 1, 10 pass 0); no other value occurs. **[High]**
63. **Face id 0 during talks.** Resolved (Medium-High): face id 0 is the character's idle face loop, not a speech animation. Face ids index the same table space as the main ids, and id 0 is the face entry of the base idle id (main id 0), so the face held at 0 while talking is the face clip that the character shows when it stands idle. Heroes: Tor's entry 0 is face clip 47 (30 frames, looping), Roberta's is face clip 3 (33 frames, looping); neither moves face bone 12, which other face ids (for example Tor's id 1) do animate; Tor's clip animates bones 1, 3, 4, 7, 9 and 10, Roberta's bones 3, 4, 9 and 10 (rotation only). Other characters: of the 737 distinct (area, face table, face set) combinations on disc, 664 have an entry 0 whose clip loops (22 frames in 480 of them), 2 have a one-shot (an Undead Draik table and a Gnarfas table), and 71 have no entry 0, so the lookup miss starts clip 0 of the face set. Test vector: Tor in a talk with an empty face queue holds face id 0 and shows face clip 47 looping; a face emote request replaces it until the emote reaches 0.99, then the face returns to id 0. [Medium-High: the clips and their loop flags are exact; which bones are eyes or brows is not established]
64. Resolved: **Substitution slot 1 value.** The value is 106 (KB), the needed space the card layer computes once at start-up from the file sizes (3 + 49 for the 50,176-byte save file + 1 for the 100-byte file + 49 for the icon file + 2 + 2; SPEC-0035, section 7.3). The writer is the file-record set-up of the card layer, which stores the sum in the record that lies 0xC00 bytes into the card manager. Slot 1 therefore reads "106" on every card message. The set-up stores it through an offset into the file record, not by a fixed address. Test vector: the five terms 3, 49, 1, 49 and 2 + 2 add up to 106. **[High]**
65. Resolved: **Same-text reopen with a pending choice.** A choice is left pending with the box open only when the card is removed during a card-monitored choice message, which then returns -1 at once. In every such path the next message is again a choice message, and the choice opener sets choice mode and clears the result (-1) after the open, so the player sees that message's own two labels and no kept answer. Non-choice card messages follow only an answered choice, which has already closed the box and cleared its text, so they open as new texts. The speaker override is cleared at every open and the page stop is searched again, so neither is kept (Edge cases, Same-text reopen). **[High for the code; the card removal was not played]**
66. Resolved: **Entity id to placement and voice set.** The table above maps every active proximity registration in the 14 main-path modules to its disc placement name and resource-531 voice set, including the callback sharing groups. The fixed-partner cutscene IDs are also mapped; the lines without a partner queue no voice emotes. **[High]**
67. Resolved: **Farm row 4 clean-start gate.** SPEC-0049 row 4, Drawing Water, uses flags 111/112. From a clean bitmap, after flag 110 is reached, Patricia's task talk can set 111; while 112 is clear this makes row 4 pass the journal's start-on/done-off gate. Pack 909's pump interaction then succeeds only with 111 on, 112 off and item 6 (Empty Bucket) held; it consumes item 6, grants item 7 and sets 112, hiding row 4. The bucket has a placed pickup point in the farm and uses the normal pickup distance (SPEC-0058, vectors 14/18/43; SPEC-0045 pack 909; SPEC-0049). This is a conditional static sequence, not a live-play or route-order claim.
68. Resolved: **Farm row 6 clean-start gate.** SPEC-0049 row 6 is one of the Fixing the Water Pump entries and uses start flag 113 and done flag 114. The known pack 909 chain reaches 113 when, after the pump exchange has provided item 7 and set 112, Patricia's return talk consumes item 7 and sets 113; row 6 is listed while 114 is clear. Hubert's next talk sets 114, hiding row 6. The later repair step has a separate item-34 gate and sets 116/117. This is conditional on the listed flags and item/talk callbacks; it does not establish a live route or encounter order (SPEC-0049; SPEC-0045 pack 909; SPEC-0058 farm vector 19).
69. Resolved: **Farm row 8 item-dependent journal window.** SPEC-0049 row 8 uses start flag 116 and done flag 117. In pack 909's follow-up Hubert conversation with flag 114 on and 117 off, the no-item-34 branch sets 116 alone, so row 8 becomes listed while 117 stays clear. If item 34 is held instead, the branch sets 117 and 116 in the same interaction (and consumes the pliers), so row 8 does not pass the start-on/done-off gate after that interaction. Thus the row can appear when the player reaches Hubert before obtaining the pliers, but can be skipped when they already hold them. This is the known callback behavior, not a claim about which inventory state the normal route produces (SPEC-0049; SPEC-0045 pack 909; SPEC-0058 farm vector 19).
70. Resolved: **Farm row 9 cutscene flag window.** SPEC-0049 row 9, A Job from Dad?, uses start flag 118 and done flag 119. In pack 909, the Update path reached after flag 117 is set waits for any active dialogue to end, sets 118, then runs the house-job scene; a later part of that scene sets 119. During that interval, row 9's journal gate is true (118 on, 119 off), then the done write hides it. This is a static flag-state window; it does not establish that the journal can be opened or rendered during the scene, or that every clean-start route reaches the flag-117 prerequisite (SPEC-0049; SPEC-0045 pack 909; SPEC-0058 farm vector 37).
71. Resolved: **Farm-to-house row 10 gate.** SPEC-0049 row 10, A Job from Dad?, uses start flag 119 and done flag 120. Pack 909's flag-117 house-job sequence sets 119 near its end. On a first entry to the house in pack 951, the story thread sets 120 when it is clear, then plays FMV 2 and grants item 15. Therefore row 10 passes the journal gate in any state interval where 119 is on and 120 remains clear, and the pack-951 first-entry write hides it. This maps the two script transitions but does not establish that the normal clean-start route reaches the house in that order or that the journal is accessible during the scene (SPEC-0049; SPEC-0045 pack 909; SPEC-0058 farm/house vector 23).
72. Resolved: **House row 11 chest-and-parcel gate.** SPEC-0049 row 11, A Job from Dad?, uses start flag 120 and done flag 121. Pack 951's first-entry thread sets 120, so while 121 remains clear the row meets the journal gate. The upstairs chest consumes item 15 (Hubert's Chest Key) and drops item 98 (Wooden Sword); Dad gives item 32 (the parcel) only when the sword is held, and that handoff sets both 121 and 122. The parcel handoff therefore hides row 11. Because 121 and 122 are set together, the next row's 121/122 gate is not true after the handoff. These are script and item conditions, not proof of the player's route or journal access during the scenes (SPEC-0049; SPEC-0041 pack 951; SPEC-0058 step 4, vectors 23–24).
73. Resolved: **House row 12 simultaneous-start/done write.** SPEC-0049 row 12 uses flags 121/122. In pack 951, Dad's parcel callback requires the sword (item 98), then grants the parcel and sets 121 and 122 in the same callback. The resulting bitmap does not satisfy row 12's start-on/done-off journal gate; the handoff instead makes flag 122 available as the start of the next Deliver Package row. This conclusion is limited to the known pack-951 handoff and does not rule out a separate writer or modified save bitmap (SPEC-0049; SPEC-0041 pack 951; SPEC-0058 step 4).
74. Resolved: **What the box host does on entry and exit.** It does not fade the screen. On its first pass it resets the screen-effect object (fade cancelled, bar colour black, bar heights 32) and requests letterbox bars up over 10 frames unless a script holds the bars; when the box is idle it plays cue 0x97 and requests the bars down over 10 frames (Screen build guide, G3). **[High]**
75. Resolved: **Reveal sound and open sound.** None: the reveal plays nothing per character and opening a text plays nothing; the only box cues are 0x98 (Next, Circle), 0x99 (Triangle) and 0x97 (box host, on idle). The shop refusal plays the active hero's stinger 9. **[High]**
76. Resolved: **Shop refusal presentation.** The three refusal texts ("I could never afford that!", "I need another " + shortfall + NeoPoints glyph + "!", "I can't buy that now!") are shown through the shared box with no wait, speaker the active hero (name and design table 10 colour), the hero put into state 25 when not busy, and stinger 9 on the same pass. The buy test is outside the chooser while the hero is in state 25, so one press cannot buy twice (Screen build guide, G8). **[High]**
77. Resolved: **Box y offsets.** The offset is 0 in play and in the pause screen. The memory-card check screen uses -100 while its messages are up; the controller message box uses -150. Card choice messages and the busy messages are instant and use alpha 128; the busy messages have no prompt row (Screen build guide, G11). **[High]**
78. Resolved: **Choice buttons with missing labels.** In choice mode Circle and Triangle are both live whatever labels exist; only the drawing of a group depends on its label (Screen build guide, G7). **[High]**
79. Resolved: **Item give notice inside a line.** The give asks the quiet item popup (SPEC-0021 Item showcase, mode 1), not the full showcase. **[High, raised by D718: the dialogue give passes quiet = 1 to the showcase start, and a quiet start always takes the grow mode; see Giving items inside a line.]**
80. Resolved (High): camera during a talk. No dialogue or talk-start code changes the camera: the camera mode setter is called in the whole program only with the values 0, 12 and 3 (SPEC-0027, Mode entry points), and none of those calls is in the dialogue box or the conversation calls. A box leaves the game-state code at 4, so the world and the camera follow update keep running (the box host sets the play-active word), and the right-stick elevation and spin are read exactly as in play: the only exclusion of the stick values is the streaming-load freeze (SPEC-0027, Stick value and spin input), which a box does not raise. Only a level script's own camera call (a scripted play, SPEC-0027) changes the view during a talk.
81. Resolved: **Option-list caller.** The scan is the quest-row reader of the journal and the map page, not a dialogue option list (Dialogue helper facts, Quests). There is still no multi-option dialogue list. **[High]**
82. Resolved: **Substitution reader range.** The writer ignores slots of 4 or above; the splice that reads a slot uses the code's argument as the slot index with no range test. Only 0 and 1 occur on disc, so a rewrite may treat other values as an empty slot (Substitution codes; High).
