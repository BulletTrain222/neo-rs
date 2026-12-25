# SPEC-0023: In-game HUD

- Answers: D1078; D1067; D1055; D1046; proactive, none requested (in-game HUD); proactive (UI pass); R-0018 (in part: point 1 is open question 137 in SPEC-0035; points 2 to 5 answered, Open question 74); proactive (open close-out: Open question 74 point 4, the prompt icon keys and sizes); R-0020 (answered: open question 75 resolved, item-id child rule and flag modes); R-0094; R-0116 (health/pool decrease placement: the handler places a group-3 particle effect at the camera-relative point and starts its emitter, then re-anchors it every pass; proactive (verify pass)); proactive (open close-out); proactive (open question sweep, menus and HUD); proactive (open question sweep, round 5); proactive (open question sweep, item pickup recheck); proactive (spec consistency pass); proactive (open question sweep, round 9); proactive (open question sweep, round 10); proactive (reachability check); proactive (open question sweep, round 12); proactive (screen position check); R-0247 (answered from the code; not run in the original); R-0280 (the reticle element is not the aim marker; answered from the code); G-049 (the loss burst's offset factors); proactive (whole-area pass: HUD show and hide rules, timers and update order); proactive (death, geometry and movement check 2026-11-29); correction pass 2026-11-28 (spec re-check); proactive (HUD data, vectors and code re-check 2026-11-29); proactive (HUD draw order, captions and unchecked sections re-check 2026-11-29); D182; R-0317; D265, D282, D306, D375, D384, D399, D496, D510, D525, D657, D768, D926, D979, D987, D996
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: per section. On-screen countdown timer (section 31): High for the limit and freeze rules, the clamp order, the running gate on the clamp (count-up included), the step size (the start-up rate word 1/60), the default colour and the counter element. Section 24 is a pointer to the Mote panel of SPEC-0021 (High). Canvas size and bar scale: High (values from the boot program's data; the canvas is always 512 by 448). HUD screen, node fields and art chain (resource 532, screen record 9): High (every sheet asset resolves on disc). Visibility timers and pulse timing: High for the rules and the tick rate (once per front-end pass, once per game tick). Petpet meter (section 7) arithmetic and identity: High; its warning has no visible effect on disc (High). Journal-notification icon (section 8): High, including its record table (design table 2). D-pad hint icon (section 9): High. Monster health bar arithmetic, timer, fade, tick order and tuning words: High (from the boot program's data and fixed constants); which monster kinds show it: High (every region character except townsfolk through the take-hit, plus the boss arms of section 10.1); that no shipped monster has a zero maximum: Medium. Tint target and byte rounding (section 2): High. The whole HUD is not drawn while a dialogue box is open (section 4.1): High. Health and pool bars: fill rule, frame pieces, dividers and loss-effect response High; the wrap mode of a fill wider than its texture: clamp from start-up, High; the in-play wrap state Medium (HUD screen and art). Item-keyed centred scale (section 3.1; answers open question 41): arithmetic, gates, item sources and sprite identities High; exact design meaning of the percentage-scaled icon emblems Medium-Low. The health and pool bars do not use it. Low-health warning (section 32): High. Button prompts (section 33): High for the six slots and the single live slot. Tint start colour (neutral 128 per channel from boot, written by the text-window init, a start-up table entry): High. Quick-item icons and counts: High. The four icons are the four entries of the quick-item panel (SPEC-0021), with a fixed direction-to-entry mapping, and the three equipped-slot counts are value texts in the three equipment panels (section 11). HUD node draw path shared with the front end: High. Hero-switch portrait swing (section 12): High, with 31 increments in both directions under float32 with truncation (SPEC-0008). Countdown timer display (section 13): High. Group hide and element alpha push: High. Number captions: High, including the overflow and negative quirks; there is one number format (section 26). Overlay cell canvas margin: Medium-High. Percent gauges (arc and bar, section 16): geometry High (table and angle rule); the bar as a quad emitter with optional label High; the gauge caller and the input scale are resolved: there is no caller, so no gauge is ever drawn (Open questions 34 and 35, High). Screen-to-fixed-point conversion (section 17): High; only the book reader's flat page image uses it. Canvas (Canvas mapping): High; the canvas words are never rewritten. Ping-pong oscillator (section 18): arithmetic and bounds High (boot data values); owners High (the front end's save and load picker and the quest journal). HUD id pairs (section 19): table High; the meaning is settled, they are the Darkest Faerie orb effect pairs (Open question 44, High). Book-load sequence and page angle (section 20): High. Six-slot effect pool (section 21): High (the icon tweens of section 11.1). Section 22 (memory-card job starters, not HUD): High. Section 23 is a pointer: the equipped weapon and shield model loader belongs to SPEC-0002 and SPEC-0046 (High). Section 25 is a pointer: the two routines once read as an element placement start and stop Tor's weapon and shield Mote glows, owned by SPEC-0046 (Medium-High). HUD icon tweens (section 11): High for the triggers, speeds and motion. Prompt caption draw (section 30): High. Three-option cycler (section 27): High for the rule (Left steps down, Right steps up, on the rising edge); it belongs to an unused option word and never runs. Mote charge re-arm of the equipment-panel timers (section 4): High for which timer each charge use sets; Medium-Low for the intent. Loading spinner (section 35): High for art, rate, position and the busy test. Item feedback pointer (section 36), petpet panel (section 37), equipment panels (section 38): High. Value-text fonts, formats, anchors and baselines (section 39): High. Screen build guide: High.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (guesses) Gave the health and pool loss burst its actual offset factors (1.33 across and 1.0241 up at depth 1.1), replacing the statement that the projection values were unknown.
- (correction pass) Three pointers repaired (orb kinds; Mote panel)
- (correction pass) Section 4: the bars and the item panel come back for the marked quick item only when the change of marker is accepted, or when a copy is added while the party already holds at least one; the first copy after running out, or one refused by the carry limit, shows nothing by this rule
- (correction pass) Section 11: with no marked item, or one that has run out, the selected-item panel is still drawn, as an empty ring with the number 0
- (correction pass) Section 32: the two low warnings repeat end to end without stacking and keep the bars in view on every tick; the test runs after regeneration
- (correction pass) Section 34: the spinning coin beside the coin and price caption added, with its place and its condition
- (correction pass) Section 12: order of the layers of the hero-switch portraits added (pivot disc, Tor's group, Roberta's group on top)
- (correction pass) Section 20: the page tilt takes exactly 75 passes; the open choice between 75 and 76 removed
- (correction pass) A running screen fade does not block the Start and Select pages; pointer to the list in SPEC-0021.
- (correction pass) Monster bar draw test: only the first quick panel hides the bar; an open Mote panel does not.
- (correction pass) Prompt captions and the two price caption lines are drawn with letter spacing -1 pixel per glyph; the value called a depth of -1 was that spacing.
- (correction pass) Damage worked example: the HUD handler runs on the same pass as the damage (after the world update), so every pushed-alpha pass number is one earlier; bars first drawn on pass 1 and not drawn from pass 240.
- (correction pass) Bars group draw order corrected (health frame over fill, dividers and gloss; pool dividers and gloss over the pool frame); equipment panel draw order differs for armour and shield panels (equipment icon over the Mote icon).
- (correction pass) Added the quick-item cross arc pieces and the four coloured cell discs; screen-guide openers now list the map and journal keys and cues 0x94 and 0x9A.
- (correction pass) Section 22 and open question 47: the record is the memory-card manager and the routines start card jobs; section 19: the second selector's use is stated.
- (correction pass) Dormant percent gauge: the record word called a colour is the vertex depth, the bar is a 6-vertex fan, the label words are scales, the arc end on a table point is repeated, and only the arc clamps at 100.
- (correction pass) Section 29 and open question 59: the routine is the never-called starter of the third loss-effect slot; screen guide: selected-item count at x 64, and a Mote equip does not show the bars.
- (correction pass) Act 2 start HUD: the full heal does re-arm the bar change timer; the bars show during the first fade of pack 1300 and the first camera play hides them.
- (correction pass) The caption writers list now says the item ask-about step never writes its caption on disc.
- (correction pass) Item showcase (section 36 and worked example 5): the floating model is hidden for equipment in the full form; the HUD returns as soon as the box is closed while the showcase lasts at least 2 s from the text; a coin pickup shows the running coin total on the price caption.
- (correction pass) Worked example 4 (area load): the spinner disappears as soon as nothing is loading, normally before the six settle passes and the fade-in, not a few passes into the fade-in; it resumes from its last frame.
- (correction pass) Section 26: zero padding does occur (timer fields, save date text), and there is more than one float-printing debug helper; none of them shows a number on a game screen.
- (correction pass) Section 28 and open question 58: the six-channel update is the effect pairs of the hero's six shot slots; each armed slot places its pair with the shot frame and per-tick movement, otherwise the pair is detached.
- (correction pass) Section 3: described the loss burst's sprite texture (a soft four-pointed sparkle, centre opacity 124 of 128, thin horizontal and vertical rays), its filtering and how particle colour and additive blend use it.
- (correction pass) Section 17 and open question 38: the claim that the screen-to-fixed conversion has no caller was too strong; a routine of that shape is called (full-screen quad builder, list-cursor step) and reads its size pair from the screen record. Confidence lowered to Medium.
- (correction pass) Behavior, full order of one in-play pass, step 9: a new D-pad Left press always plays its cue, but the pass leaves for the map only when the current area has a map entry; with no area (negative area index) the entry is zero, the pass goes on and the D-pad Right test is skipped that pass. D-pad Right always leaves for the journal.
- (correction pass) Behavior section 12, refused swap: the refusal cases (modes 3 and 5, and the one-hero modes 0 and 1 for the selected hero) are now listed on the line that gives the 240-tick hold.
- (correction pass) Layout, rate table: only entry 0 of row 0 (60.0) is read, because the display start-up call passes entry 0; the writer also stores 30 / rate (0.5) in a third word, and nothing else writes these words.
- (correction pass) Layout, percent gauge record, +0x20: described as the fill state word, which is the track colour used for the 0 to 100 percent pass and for the bar's four edge vertices.
- (correction pass) Section 17: the screen-to-fixed-point routine takes its size pair from the screen record (display width and height), not from its arguments, and has two callers (a full-screen quad builder and, through a wrapper, a list-cursor step); the claim that nothing calls it is removed.
- (correction pass) Section 3.1: the centring offset is trunc(W x 0.5 - (s x W) x 0.5); it equals trunc((W / 2) x (1 - s)) up to float rounding.
- (correction pass) Section 31: the Activate(5, -1, counting up) vector now reads about 6.0 (5.99998 with truncated additions); the step rounding of 1/60 is stated as nearest.
- (correction pass) Section 38: the Mote icon group holds a never-shown copy second in tree order and a tween-only copy third; the draft had them the other way round. Confidence High.
- (correction pass) Petpet panel gate: it needs at least 1 tick of petpet time.
- (correction pass) The two 16-byte vectors in the record defaults are both copies of one boot-data block at 0x315A00 (floats 128.0, 128.0, 128.0, 45.0); the table is the dialogue box's record. The alpha push takes a timer value: 0 to 29 gives trunc(t x 4.266667), any other value gives 128, and only the element's own subtree is covered.
- (correction pass) Per-tick order: the bar update does not touch the divider sprites (their visibility comes from node gates); the health-loss step compares against the value stored on the previous update. Book-load sequence: the reset path taken when the lifecycle gate is not 0 also clears busy but leaves completion as it was; the page-turn takes 75 or 76 passes depending on single-precision rounding of the last step. Screen build guide G1: the in-play handler itself reads Start, Select, the controller-removed state, the hero-swap chord and D-pad Left and Right; L3 is read by the hero update.
- (correction pass) Section 2 (tint pulse): the reversal test is "ramp at least 1" and the stop test is "ramp at most 0", applied after each add; with the truncated step the pulse lasts 41 updates (ramp 0.9999995 after update 20, exactly 1 at update 21, 0.04999985 after update 40, below 0 at update 41), so the 40-tick figure is only a rounding.
- (correction pass) Item-screen states: element 0xBF is the whole item-screen side panel (balance block, equipped-icon strip 0xBE as its child, a sub-group, a text pair and two edge sprites), drawn together with a tab group (0xC2 or 0xC0); its top node is gated by an always-false slot so only the direct draws show it. The equipped-icon routine also fills two icons of the item-tab group (categories 9 and 5). Loading spinner: the slot is exactly three terms; a fourth term never holds on its own; the fade test is strictly above 100.0 and the read-channel test covers four 32-byte records. Mote panel: the name node reads its own buffer filled with the same name text; blank and empty-text cases stated. HUD elements: keys 0x15, 0x03 and 0x14 are on several nodes and the map picks one. Hero available words are run-time flags rewritten by each swing request, not constants.
- (correction pass) Behavior 28: a channel is also reset when neither of its two effects holds a live spawner (not only when its shot slot is unarmed); the channel holds exactly two effects. Behavior 26: the page tree's value-text draw has a float format and a clock-time format that no node uses (only string, plain decimal and the M:SS:CC timer are selected). Gate table row 1: the six prompt-icon gates each need both panels closed and the caption's own shown counter not 0; only the Square counter is set during play (the Cross counter is set only by the map and journal pages).
- (correction pass) Petpet panel (section 37): the kind the panel tests is read from the live petpet's own package record id and mapped through the primary id table only (ids 450, 703, 1314, 1460, 2090, 2094 give kinds 0, 1, 3, 6, 7, 8; anything else gives none). Kinds 2, 4, 5 and 9 (second-table ids 805, 1350, 1368, 2335) are never returned by that test, and they cannot become the live petpet either: activation by feeding or by the scene-start restore maps through the same primary table and loads only the primary kinds' packages. Kind 8 is also never live in play (its package carries id 2090, so it reads as kind 7). Replaces the shorter earlier statement.
- (correction pass) Item feedback (section 36): the showcase has exactly three starters (world pickup with the quiet flag clear, the script or dialogue grant with its popup flag which starts it quiet, and the pickup give path which also starts it quiet); a shop purchase has no call of its own to the showcase and only goes through the ordinary inventory add.
- (correction pass) Screen build guide G6, act changes: the act-start step does not touch the HUD timers, but each start of play from the load screen runs the full reset and the camera plays, chest opens and digs run the lighter reset; the four watched-value caches are never reset (Medium for which act changes pass through the load screen).
- (correction pass) In-play pass: a blocked pause with the controller removed draws the controller message box; a new Start press is tested before Select and the removed controller.
- (correction pass) Record defaults table and open question 61: resolved; the two vectors are the box colour and speaker colour of the dialogue box and the byte at +0x274 is the frame-alpha override. Section 17: the uncalled 2048-origin conversion routine takes the size pair as two arguments; it is the live sibling (screen-record size) that has callers; the section no longer confuses them. Section 20: the book reset path sets the stored id to -1, the gate to 1 and clears completion (previously said it left completion unchanged). Section 16: bar x positions are computed as p x (Rx x 0.01) in single precision.
- (correction pass) A sprite of zero or negative width or height: screen corners are the node origin and the origin plus the signed size (each rounded half away from zero) while the texture window uses the absolute size; a zero size shows nothing; only the hardware outcome of a reversed quad is undecided (rewrite draws nothing). Loading spinner busy conditions raised to High after re-reading the three terms. Stale Low labels for the orb id pairs and the percent gauge caller corrected to their resolved state.
- (correction pass) Tint pulse length: it runs 41 updates, not 40 (single-precision truncated adds leave the ramp just under 1 after 20 updates); section 2, Summary, the worked example and the pulse test vector now agree.
- (correction pass) Hero-switch portraits: Roberta's x at tick 15 of the side-0 vector is -5 (not -4); side-1 end scales are 1.0167 and 0.4833; the step is 0.10471976; a swap request is also refused in the one-hero modes for the hero already selected.
- (correction pass) Layout facts: the HUD tree does hold four label nodes (quick-panel and Mote-panel button hints); the D-pad hint does not read the neutral colour word; the draw offset is a float pair that the node draw clears itself; several HUD state words are zero words inside the file-backed data, not beyond it.
- (correction pass) Monster health bar: the take-hit skips townsfolk characters (not a dead flag); a monster with an empty name still gets the name plate with a 10-pixel centre piece, because the plate has no draw gate.
- (correction pass) Loading spinner: the loader has four read channels in the busy test, not three.
- (correction pass) Countdown and icon-tween test vectors corrected for truncated additions: counting up to 600 takes 36,008 ticks, half a second needs 31 ticks, and the two icon tweens end one tick later than the exact quotient.
- (correction pass) Tor's Mote glow: the weapon index is weapon id minus 98 with no second rule above 110 and no range test; the glow follows a weapon or shield change; Motes 172 and 173 have different colours.
- (correction pass) The ping-pong highlight value is shared: the quest journal calls it each pass and resets it on Up and Down, as the save and load picker does.
- (correction pass) Quick-cross emblems: on the left entry the two percentage rules are applied to the opposite icons (a real swap); the centring offset formula is now written in the original's order of operations.
- (correction pass) Section 3, hero switch: the four stored bar values are shared by both heroes, so a switch or a load that brings lower values starts the red pulse and the loss bursts; test vectors added.
- (correction pass) Section 11.1, tween step: the colour is written to the moved node, its subtree and its later siblings, not only the subtree; the effect on the spare icon of an equipment slot is given.
- (correction pass) Section 9: the D-pad hint's colour also reaches the countdown texts and the journal icon, which shows for the one pass on which they first appear.
- (correction pass) Section 10.5: added the gloss strip of the monster bar and the draw order inside its group.
- (correction pass) The NeoPoints balance on the item screens is one pass late, and the first pass shows the last text of a buffer shared with the price caption.
- (correction pass) The rules that a dialogue box hides the HUD and holds the countdown, the portrait swing counts, the row pulse and the book load are High; the five group timers still step once on the pass that finds a box open.
- (correction pass) A bought item is announced by the item showcase exactly like a picked-up one; the text had said a purchase does not start it. The showcase item slides toward the upper right.
- (correction pass) A hero shot channel is reset when its shot slot is unarmed or when neither flight effect has a definition bound, not when no particles are alive; a third effect plays at the impact.
- (correction pass) The live screen conversion is used only by the book reader's flat page image; the dormant percent arc's table points follow whole percents.
- (correction pass) The orb visuals of the Queen Fyora chamber fight: shot types 0 and 2 belong to the Darkest Faerie and type 1 to Queen Fyora.
- (correction pass) The loss burst's size on screen, travel and draw order are given; all its values are High.
- (correction pass) The full HUD reset runs only on the load of a save slot; no act change and no new game runs it. A book can not be closed while it loads.
- (correction pass) The Cross icon shows for exactly one pass after a Triangle return from the map or the journal when its hint applied; text baselines, the wallet floor and the equipped-model loader are High.
- (whole-area pass) Gave the exact order of one in-play HUD pass with the passes that skip it; stated what switches fades; completed the timer re-arm list (Mote panel open, refused power attack, item use and item adds); corrected the reset (it closes the panels and leaves the counter running) and the hide rules for the monster bar, D-pad hint, journal icon, quick cross and Mote panel; corrected the gates of the emblem scaling. Added the quick-panel and Mote-panel text, hints and highlight pulse, the countdown timer's automatic deactivation, the counter's only clear paths, the quick-item icon flight, the petpet meter's lack of a fade, the journal icon's hide rule and clear, the pulse freeze, the one-pass Cross icon after the map or journal, and a completeness note. Corrected the cutscene rule: every scripted camera play, element-sealed chest opening and treasure dig resets the HUD.
- (whole-area pass) Counter element: a slot load and a game-over Continue also hide the counter.
- (R3) Section 11.2 Mote text rows and section 24: name, description and per-cell count texts and their conditions; section 11.1: which nodes the Mote fly-in and fly-out move (slot icon node versus a spare third node), why neither tween cancels the other, and when each node is drawn.

## Complete for the in-game HUD

Checked against the game code and the disc's HUD page: the in-play pass order and its early exits, every draw gate the page's nodes use (the item-screen slots excepted), every timer with all its writers, the fades, the reset paths, the quick-item and Mote panel nodes, and the countdown and counter calls (High). Later passes also checked the loss burst's placement and particle values (section 3), the percent gauge routines, the orb visual selector, the book-load record, the memory-card job starters and the draw order and rows of the screen guide. The gauge, screen conversion, event post, shot-slot, book-load, icon-tween, number-format, equipment-model and item-feedback sections (16, 17, 19 to 23, 26, 28, 29 and 36) and the Screen build guide have been compared with the code as well. The panel node animation's look is Medium. Nothing was compared with the running game.

## Summary

The in-game HUD is a 2D overlay drawn on a 512 by 448 canvas centred on the screen. It is one screen of the front-end UI database in resource 532 (SPEC-0035): screen record 9 (state code 0xB4, front-end state 11), whose page node is 322. Its art, layout and colours are all in that resource, and it is drawn by the same node draw path as the menus. It shows the hero's health bar and magic-pool bar, each framed from its maximum and filled from its current value (2/3 pixel per unit), with upgrade dividers, a selected-quick-item panel, three equipment panels with item counts, and a set of groups that fade out 240 ticks (4 s) after the last change. Losing health starts a red tint pulse that lasts 41 ticks and starts a short particle burst (effect 4002) at a point derived from the bar's prior fill edge (section 3); a pool decrease starts the same kind of burst (effect 4003) without a tint pulse. While the hero is poisoned, a green tint pulse plays whenever no other pulse is running. Every change to a health or pool value re-arms the visibility timers. While a dialogue box is open, the whole HUD is not drawn (section 4.1).

Further in-play elements: the active petpet's meter (60 pixels wide at full), a journal-notification icon that pulses after a new journal-linked progress flag is set, a D-pad hint icon shown after L3, the countdown timer and counter of section 31, the hero-switch portrait swing, a monster health bar at the bottom left for the monster hit most recently (section 10), the quick-item cross (four icons with counts, only while the quick panel is open), and six button-prompt slots of which only the Square slot is used (section 33). A low-health warning plays a sound cue only (section 32). A loading spinner sits at the lower middle of the canvas during area loads (section 35). There is no NeoPoints counter in play; the balance is shown on the item screens. The HUD has no damage numbers, no area-name or save-point banner and no quest-update banner. A newly collected item is announced by the item showcase of SPEC-0021 (a spinning model near the screen centre, or the hero's pose with a text line), which is not a HUD element (section 36). An idle HUD (all timers run out) shows only the faint D-pad icon (section 9). The Screen build guide after section 39 puts the pieces together.

Captions use a nine-character number format with thousands separators, and value-text nodes format bound game words as integers, strings or times.

The overlay also has a ping-pong oscillator that moves a value between 1.2 and 1.8 (section 18; it belongs to the front end's save and load picker and quest journal, not the HUD), two logical id pairs chosen by a small switch (section 19), a one-slot effect sequence and a six-slot effect pool (sections 20 and 21). The memory-card job starters of section 22 are not part of the overlay. Section 23 points to SPEC-0002 and SPEC-0046 for the equipped weapon and shield models, section 24 points to SPEC-0021 for the Mote panel, and section 25 points to SPEC-0046 for Tor's weapon and shield Mote glow. The canvas is fixed at 512 by 448 (Canvas mapping).

A percent gauge is a dial (arc) or a bar that shows a value from 0 to 100 percent. Its arc is drawn as a polyline of at most 16 steps around the circle, clockwise from 12 o'clock, using a table of sine and cosine pairs in the boot data. The same drawing routine, with a four-corner quad, serves the bar variant. A gauge can carry a percent label. Nothing in the program calls the gauge update, so no gauge is ever drawn in the shipped game (section 16).

The clean side can build the overlay from the HUD screen's node tree in resource 532 (sprites, value texts, positions and colours) plus the rules below for the bars, the pulse, the timers, the gauges and the elements.

## Where it lives on the disc

- Canvas and colour defaults are 32-bit words and bytes in the boot program's data, read at runtime by virtual address (SPEC-0001 gives the fingerprint). Values and addresses are in the Layout table. The file-backed part of the program image starts at the executable's load address (the lowest virtual address of its loadable segment, given in the ELF program header). The file offset of a virtual address is that address minus the load address, plus the segment's file offset (0x80 in this build).
- The HUD's per-frame state (timers, tint ramp, bar caches, element counters, phases, and the monster bar's target and timer) is set at run time and carries no data from the disc. Apart from the bar caches (set to -1 at program start, section 4) it starts at zero. The visibility, monster-bar and countdown timer words and the swing angle, blend and active words are zero words inside the file-backed data; the tick-rate and frame-step words, the tint ramp, the swing hold and the countdown colours and flags lie beyond the file-backed part of the program and are zero-filled at load. The tick-rate words are written once at start-up from row 0 of the boot rate table at 0x30C598 (SPEC-0008, Display mode): ticks per second 0x368FA0 = 60.0 and frame step 0x368FA8 = 1/60. The tint start colour is also zero-filled at load, but the text-window init, a start-up table entry, sets it to 128.0 per channel at boot, before the first frame.
- The gauge's own record values (current value, rate, centre, radii, mode) are run-time values set by the owner of the gauge. They are not on disc.
- The monster bar's tuning values are boot-program data words, listed in the second table of the Layout section.
- The HUD is screen record 9 of the front-end database in resource 532 (state code 0xB4, front-end state 11, page node 322; SPEC-0035). Its node tree holds every HUD sprite and value text, with positions, sizes and colours, and its art is the texture chunk of the same resource (Layout, HUD screen and art). Besides sprites and value-text nodes the tree holds four label (text) nodes: the "Use", "Activate" and "Close" hints of the quick-item panel and the "Close" hint of the Mote panel (section 11.2).
- The hero divider table (per-hero base and step of the upgrade dividers) is eight 32-bit words of boot data at 0x319BC0 (Layout).
- The value-text variable table (pointers to the game words that value-text nodes show) is in boot data at 0x2DD200.
- The hero's values (health, pool, quick-item slots) come from the character's run-time state. They are not HUD data.

## Layout

### Boot-program data read by the HUD

| Name | Address | Type | Value at boot | Use |
| --- | --- | --- | --- | --- |
| Canvas scale | 0x2EC900 | float | 1.0 | Vertical scale of the 2D canvas (a further 1.0 sits at 0x2EC8FC). The only writer of the canvas words is a setter that is never called, so they keep their boot values (Canvas mapping). |
| Canvas height | 0x2EC904 | int32 | 448 | Canvas height in pixels. |
| Canvas width | 0x2EC908 | int32 | 512 | Canvas width in pixels. |
| Draw offset (x, y) | 0x2EC8F4, 0x2EC8F8 | float32 pair | 0, 0 | One-shot offset of the node draw: the draw adds it to the node it was called on and clears it at once. The item screens set it to (60, 23) just before they draw the bar group 0x31; in normal play it stays (0, 0) (section 34). |
| Pulse half-length | 0x2DCDDC | float | 20.0 | Ticks for the rise of a tint pulse, and again for its fall. |
| Red tint | 0x2DCDE8 | 4 bytes (R, G, B, A) | 200, 0, 0, 128 | Tint for health loss. |
| Green tint | 0x2DCDE0 | 4 bytes (R, G, B, A) | 0, 200, 0, 128 | Tint for poison. |
| Neutral colour | 0x2DCDD8 | 4 bytes | 128, 128, 128, 128 | Neutral colour value, read only when a tint pulse starts: it is copied into the current pulse colour, and the advance of the same tick overwrites that copy before it is shown. The interpolation starts from the run-time start colour below. The D-pad hint (section 9) uses a fixed 128 per channel and does not read this word. |
| Bar offset table A | 0x2DCE00 | int16, entries 0 and 1 used | -9, -9 (entries 2 and 3 are 0 and not used; entries 4 and 5 are the two words of table B) | Right-cap offset, entry 0 health and entry 1 pool, in pixels (section 3). |
| Bar offset table B | 0x2DCE08 | int16 x 2 | 6, 6 (the words after them are the section 3.1 scale constants, below) | Frame inset, entry 0 health and entry 1 pool, in pixels: middle width = L - B, right cap x = L + B + A (section 3). |
| Item scale constants, rule A | 0x2DCE0C, 0x2DCE10, 0x2DCE14, 0x2DCE18 | float32 x 4 | 0.8, 1.8, 8.0, 100.0 | Section 3.1: scale at the low end, scale at the high end, value at the low clamp, value at the high clamp. |
| Item scale constants, rule B | 0x2DCE1C, 0x2DCE20, 0x2DCE24, 0x2DCE28 | float32 x 4 | 0.8, 1.8, 8.0, 100.0 | Same roles as rule A, for the second rule. The word after them, 0x2DCE2C (800.0), is not used by these routines; it is the fly-in speed of the HUD icon tweens (section 11). |
| Icon tween fly-out speed | 0x2DCED0 | float32 | 100.0 | Canvas units per second of an icon that flies out of an equipment slot (section 11). |
| Tint start colour | 0x37BF20 | 4 floats | 128.0 per channel (neutral) from boot. Zero-filled at load (beyond the file-backed part; no file bytes), then written at boot by the text-window init, which is a start-up table entry (SPEC-0026) | Start colour of a tint pulse. The text-window init (SPEC-0022, Text window) writes four floats of 128.0 here before the first frame. A run-time value. |
| Timer-flash colour start | 0x2DD040 | 4 bytes (word 0x80808080) | 128, 128, 128, 128 | Starting colour word of the two timer-flashed elements (section 13). It is also the default colour of the countdown timer's Activate, the counter's Show and the colour setters when no colour is given (section 31). |
| Quick-item icon list | 0x2DCCD0 | 4 int32 | -1, -1, -1, -1 | Item ids for the four quick-item icon elements (section 11): the four entries of the quick-item panel (SPEC-0021), written each tick while the panel is open. Entries 1 to 3 are the item index words at 0x2DCCD4, 0x2DCCD8 and 0x2DCCDC of section 3.1. |
| Arc-swing constants | 0x2DCEE8, 0x2DCEF0, 0x2DCEF4, 0x2DCEF8, 0x2DCEFC, 0x2DCF00 | float32 | 0.5, -0.5236 (-pi/6), 2.6180 (5pi/6), 0.5, 2.0, 4.0 | Section 12: swing duration in seconds, the start angle for side 0 and for side 1 in radians, the low end of the scale blend, and the hold lengths in seconds after an accepted swap (2.0) and after a refused one (4.0). |
| Gauge sine and cosine table | 0x2ECEA0 | 17 pairs of float32 (sine, then cosine), 8 bytes per pair | Pair k holds the sine and cosine of k x 2 pi / 16, for k = 0 to 16 (see section 16) | Angle table of the percent arc (section 16). |
| Label font block | 0x2ECE18 | block of words | First word 0 | Font data of the percent label (section 16). Read only by the gauge routines, which never run, so it has no visible effect (Open question 37, resolved). |
| Oscillator lower bound | 0x2DCDB4 | float32 | 1.2 | Lower bound of the ping-pong oscillator (section 18). |
| Oscillator upper bound | 0x2DCDB8 | float32 | 1.8 | Upper bound of the ping-pong oscillator (section 18). |
| Oscillator step | 0x2DCDBC | float32 | 0.02 | Added to the oscillator value on each call; its sign is reversed at each bound (section 18). |
| Oscillator value | 0x37BF14 | float32 | 0 at load (zero-filled, beyond the file-backed part); run-time value | Current value of the oscillator (section 18). |
| Book page angle start | 0x2DB2E0 | float32 | 1.2 radians | Start angle for the two-page turn animation (section 20; SPEC-0035 section 6.1). |
| Label words | 0x2ECE30, 0x2ECE34, 0x2ECE38, 0x2ECE3C, 0x2ECE40, 0x2ECE44 | float32, float32, float32, float32, float32, float32 | 1.0, 1.0, 640.0, 512.0, 640.0, 512.0 | Initial values of six words of the label's text state; the gauge draw overwrites the first two (section 16). Used only by the gauge label draw, which never runs, so they keep these values and have no visible effect (Open question 37, resolved). |
| Hero divider table | 0x319BC0 | 8 int32 | health base Tor 150, Roberta 120; pool base Tor 90, Roberta 150; health step Tor 25, Roberta 20; pool step Tor 15, Roberta 25 (in that order) | Upgrade dividers of the two bars (section 3). Hero = the active hero's index (game object word +0x14C: 0 Tor, 1 Roberta). |
| Value-text variable table | 0x2DD200 | table of pointers | pointers to game words | Value-text nodes (kind 6) pick their bound word by index into this table (Layout, HUD screen and art). |
| Journal pulse step | 0x2DCF18 | float32 | 0.15 | Phase step per tick of the journal-notification icon (section 8). |
| D-pad hint alpha words | 0x2DCF1C, 0x2DCF20 | int32 x 2 | 128, 32 | Full and floor alpha of the D-pad hint ramp (section 9). |
| Hero available words | 0x2DCF08, 0x2DCF0C | int32 x 2 | 1, 1 | Run-time words, rewritten by every portrait-swing request (section 12): the word of the other hero is set to 1, and the word of the requested hero is set to 1 for an accepted request and 0 for a refused one. A 0 shows that hero's switch portrait dimmed (High). |
| Petpet warning latch | 0x2DCF10 | int32 | run-time latch | Keeps the last petpet-meter warning state (section 7.2). |
| Ticks per second | 0x368FA0 | float32 | 0 at load (zero-filled); 60.0 from start-up | Written once at start-up from the rate table (SPEC-0008). Used by the monster bar timer (section 10) and the portrait swing (section 12). |
| Frame step | 0x368FA8 | float32 | 0 at load (zero-filled); 1/60 (0.016666668) from start-up | Written once at start-up as 1 / ticks per second. Step of the countdown timer and of the counter duration (section 31). |
| Rate table | 0x30C598 | 4 float32 | 60.0, 30.0, 50.0, 25.0 | Row 0 (60.0, 30.0) is always the row used; the second row is the PAL row, which is unreachable (SPEC-0008). The display start-up call passes entry 0 of the row, so only 60.0 is read; it is stored as ticks per second, with its reciprocal as the frame step and 30 / rate (0.5) in a third word. Nothing else writes these words (High). |
| Prompt caption colour | 0x315A38 | 4 bytes (R, G, B, A) | 160, 160, 90, 127 | Default colour of the button-prompt captions (section 30). |
| Prompt caption positions | 0x315A78 (x), 0x315A88 (y) | 6 16-bit values each | x 207, 207, 327, 327, 327, 327; y 395, 418, 395, 418, 395, 418 | Caption cell of each of the six prompt slots (section 30). |

Monster health bar tuning words (boot-program data, read at boot; section 10):

| Name | Address | Type | Value at boot | Use |
| --- | --- | --- | --- | --- |
| Frame divisor | 0x2DD01C | float32 | 1.5 | Frame width = maximum health / this value, plus 1, truncated. |
| Frame maximum | 0x2DD020 | int32 | 250 | Upper clamp on the frame width in pixels. |
| Frame minimum | 0x2DD024 | int32 | 64 | Lower clamp on the frame width in pixels. |
| Name margin | 0x2DD028 | int32 | 24 | The frame is at least the name width plus this value (section 10.3). It takes effect for names wider than 40 px. |
| Piece offset A | 0x2DD02C | int32 | -5 | Frame right cap x = frame middle x + frame width + this value (section 10.5). |
| Piece offset B | 0x2DD030 | int32 | -5 | Name plate right piece x = name plate centre piece x + name width + this value (section 10.5). |

Fixed constants, not boot data (values as used by the HUD): 240 ticks (visibility timers), 30 ticks (fade length), 0.6666667 (float32) px per unit (bar scale, frame and fill), 1/512 and 1/448 (loss-effect point normalisation, section 3), 4.266667 (alpha per fade tick, 256 / 60), 60 (full width of the petpet meter in pixels), 1792 and 1824 (canvas origin for the overlay cell margin, Canvas mapping), 9 (width of a number caption, section 15), 128 (full alpha byte), 45 and 14 (warning thresholds of section 7), 64 (journal icon pulse, section 8), 0.033333335 (one thirtieth, D-pad hint ramp, section 9), 0.15 (low-health threshold, section 32), 14 (dividers per bar), 600 ticks (monster bar timer after an arm, trunc(ticks per second x 10.0)), 60 ticks (monster bar timer cut at zero health, trunc(ticks per second)), 10 px (name width used when the monster name is empty), 1.0 (fill scale, full), 31 characters (monster name length), 2048 (screen centre, Screen-to-fixed-point conversion), 16 (units per pixel in the fixed-point screen format), 16 steps per full circle (percent arc, section 16).

### Percent gauge record (run-time, one per gauge)

| Offset | Type | Meaning |
| --- | --- | --- |
| +0x00 | float | Current value, in percent. Starts at 0. |
| +0x04 | float | Rate. The value is multiplied by the input (see section 16). |
| +0x08 | float | Centre x (for the bar, the left end). |
| +0x0C | float | Centre y. |
| +0x10 | u32 | Depth value written into every vertex (the label uses this value plus 1). It is not a colour; colours are the update call's colour and the track colour at +0x20. |
| +0x14 | float | Horizontal radius (for the bar, the length of 100 percent). |
| +0x18 | float | Vertical radius (for the bar, the half height). |
| +0x1C | integer | Mode: 1 = arc; 3 = arc with label; 0 = bar; 2 = bar with label. Read as an integer bit pattern. |
| +0x20 | 8 bytes | Fill state word (run-time): the track colour, a 64-bit GS colour value. The update passes it as the colour of the 0 to 100 percent track, and the bar uses it for its two edge-vertex colours. |
| +0x28 | 8 bytes | Label state word (run-time; used when the label is on). |
| +0x30, +0x34 | float | Label width and height scale (run-time; copied into the label state before each label draw). |

### HUD elements

| Element | Count | Size or source | Remarks |
| --- | --- | --- | --- |
| Health bar group | 1 | Inside group 0x31. Frame middle 0x07, right cap 0x06, fill 0x01, plus a left cap, a gloss strip and 14 dividers per hero | Frame from the maximum, fill from the current value (section 3). |
| Pool bar group | 1 | Inside group 0x31. Frame middle 0x09, right cap 0x08, fill 0x02, same other pieces | Shown only while the pool maximum is above 0. |
| Monster health bar | 1 | Group 0x24 at the bottom left: name plate 0x21 (centre) and 0x22 (right), frame middle 0x1F, right cap 0x20, fill 0x23 | Shows the most recently hit monster (section 10). |
| Selected quick item panel | 1 | Group 0x30: ring, item icon 0xA0, count text 0x15, effect icons | Section 11. |
| Equipment panels | 3 | Groups 0x1C, 0x1D and 0x1E, each with a ring, a hero-specific icon and a count text | Equipped-slot counts (section 11). |
| Quick-item cross icon | 4 | Element ids 0x9C (right), 0x9B (up), 0x9E (left) and 0x9D (down) | Entries 0, 1, 2 and 3 of the four-entry list (section 11). Shown only while the quick panel is open. |
| Tint element | 1 | Element 0x3B (node 649): the health frame group, holding the left cap, the right cap 0x06 and the frame middle 0x07 (nodes 650 to 652) | Its colour word is replaced each tick while a pulse runs (section 2). |
| Petpet meter | 1 | Element id 0x12. Full width 60 px | Section 7. |
| Petpet portraits | 5 | Element ids 0x3C to 0x3F and 0x03 | The warning of section 7.2 targets them; it has no visible effect. |
| Fade groups | 5 | Element ids 0x31 (bars), 0x30 (item panel), 0x1C, 0x1D and 0x1E (equipment panels) | Each has its own 240-tick timer (section 4). |
| D-pad hint icon | 1 | Element id 0xBB | Section 9. |
| Countdown timer texts | 2 | Element ids 0xD8 (timer) and 0xD9 (counter) | Section 13. |
| Group-hide elements | 3 | Element ids 0x31, 0x30 and 0x0C | Set to alpha 0 by the post-load reset (section 14). |
| Journal-notification icon | 1 | Element id 0xDF | Pulsing alpha (section 8). |
| Hero-switch portraits | 2 | Element ids 0x2A (Tor) and 0x2B (Roberta) around pivot 0x29 | Section 12. |
| Button-prompt slots | 6 | L1, L2, R1, R2, Square and Cross slots | Only the Square slot is live (sections 30 and 33). |
| Reticle | 1 | Element id 0x0C | Its group predicate is always false, so it is never drawn. (The red star seen while aiming is not this element: it is the aim-view marker model of SPEC-0033, Behavior 23, drawn as a 3D object in front of the camera; R-0280.) |
| Item-screen extras | 2 | Element 0xBF (item-screen side panel with the NeoPoints balance) and its child 0xBE (equipped-item icons) | Drawn only on the item screens (section 34). |
| Percent gauge (arc or bar) | 1 or more | One gauge record (section 16) | Arc or bar, with or without a label. Never drawn: the gauge update has no caller (section 16). |

Element ids are the section C keys of the front-end database (Layout, HUD screen and art); the clean side finds each element's node through that map. Some keys are written on more than one node of the tree; the map entry names one of them (High; from the disc). Key 0x15 is on five value texts (the selected-item count and the four cross counts) and its entry is the selected-item count; key 0x03 is on the fifth petpet portrait and on the petpet meter's frame middle, and its entry is the portrait; key 0x14 is on the inner disc of each equipment panel, the selected-item ring and the four cross cells. A rewrite that needs the other nodes reaches them through their parent group. It may give the elements its own names, as long as the rules below apply to the same elements.

Hero values read each tick (logical names): health current, health maximum, pool current, pool maximum, and for each equipped quick-item slot (slots 0, 1 and 2) the item id (-1 when empty) and the owned count of that item. The count is 0 when the slot is -1 or the item is not valid.

### Canvas mapping

- Canvas pixel (x, y) is measured from the top-left corner of the 512 by 448 canvas, with y increasing downward.
- The canvas is centred on the screen point (2048, 2048), in the screen's pixel space. Its top-left corner sits 256 pixels left of and 224 pixels above that centre.
- In the screen's fixed-point units (12.4 format) each pixel is 16 units. The conversion of a screen coordinate to these units is in section 17.
- Sprite scale is 4.12 fixed point: a stored value of 4096 means 1.0.
- Menu overlay cells (SPEC-0035 section 15) are drawn only when their canvas position satisfies -10 < x < 522 and -10 < y < 458. That is a 10-pixel margin outside the 512 by 448 canvas. The projection subtracts the canvas origin values 1792 and 1824 (the screen-space origin above: 2048 minus 256, and 2048 minus 224). Confidence: High (raised 2026-11-09). The identical rule with the same origin values is also used by the world-space screen message draw of DisplayScreenMessage (SPEC-0030 row 97), which additionally needs the projected w above 1.0. The text-record default table (colour (160, 160, 90, 127), font 0, last control -1, max lines 3, 10.0 characters per progress unit, wrap 512, show-all 0, x and y 0) is confirmed (High, 2026-11-09).
- The HUD's node tree is drawn by the same node draw dispatcher as the front-end node tree (SPEC-0035, section 12). Node kinds, visibility conditions, draw-offset values and the canvas rule are shared, so the HUD's layout is not changed by that path. Confidence: High for the shared dispatcher.
- The canvas is always 512 by 448 with scale 1.0, for the HUD and for every front-end page. The canvas words (vertical scale 0x2EC900 = 1.0, height 0x2EC904 = 448, width 0x2EC908 = 512, and a further 1.0 at 0x2EC8FC) have exactly one writer, a four-word setter, and that setter is never called: no call reaches it and no pointer to it exists in the program. Confidence: High.
- Canvas to the screen's fixed-point units: x_screen = (x + 2048 - 512 / 2) x 16 and y_screen = (((y + 2048 - 448 / 2) - 2048) x s + 2048) x 16, with the vertical scale s = 1.0. The vertical scale acts about the screen centre; the horizontal axis has no scale. Confidence: High.
- The two routines that pass 512 and 448 together with 32, 32 or 256, 256 are not canvas set-ups. They are the screen-effect object's init (SPEC-0052): width, height, letterbox bar heights of 32 or 256, and a platform word. Confidence: High.
- The record that holds height 448, or 512, is the video-mode record of the display set-up and belongs to SPEC-0008 (Display mode). Its 512-high branch needs the PAL flag, which is never set because the region detector always reports NTSC in this build. So no 512-high canvas or screen occurs. Confidence: High.
- **Canvas setup helpers (Medium).** The screen/canvas initialiser prepares a four-corner quad in 1/16-unit coordinates with extent 128; a flag adds an 8-unit nudge. The meaning of that flag and the nudge's purpose are not known. The same initialiser calls a clip-rectangle helper that converts four object fields to 1/64 units, truncating toward zero, and writes clip value 16,380. The exact source fields, the conditions for its 0 or -1 result, and what the clip value limits remain open. These are screen/canvas setup details, not camera behavior.

### HUD screen and art (resource 532)

Confidence: High (every HUD element id below resolves to a node of the HUD tree on disc, and all 244 sheet assets resolve to the texture chunk).

- The HUD is section D record 9 of the front-end database (SPEC-0035): state code 0xB4, front-end state 11, page node 322. Element ids in this spec are section C keys; section C maps each key to a section J node. Examples (key -> node): 0x01 -> 617 (health fill), 0x02 -> 654 (pool fill), 0x06 -> 651, 0x07 -> 652, 0x08 -> 656, 0x09 -> 657, 0x31 -> 615 (bars group), 0x3B -> 649, 0x12 -> 578 (petpet meter fill). The clean side looks each element up through section C at run time rather than hard-coding node numbers.
- Art chain of a sprite node (kind 1): node -> its section E sprite record -> the asset index at E +0x08 -> the section O record. For a sheet asset (kind word 2), bytes +0x00 to +0x07 of the O record are a GS texture register value (TEX0): base block, buffer width 8, pixel format 8-bit or 4-bit indexed, texture width and height exponents, and palette base block. The texture is the sub-entry of the resource-532 texture chunk whose base block and pixel format equal the asset's; the palette is the 32-bit sub-entry whose base block equals the palette base. The chunk's pixel block is uploaded at GS block 0x2A00 (256 by 512 pixels, 32-bit; SPEC-0003, Chunking), and decoding follows SPEC-0003. All 244 sheet asset records on disc resolve this way (207 at 8 bits, 37 at 4 bits).
- A sprite is a quad from the node's local (0, 0) to (width, height), after the node transform, with width at J +0x22 and height at J +0x20 (signed 16-bit). The texture is sampled one texel per pixel from the top-left of the sprite's frame cell, so a sprite wider than its art shows more texture; it is not stretched. Colour = the E record's colour bytes (R, G, B, A at E +0x04), modulating the texture (128 = 1.0).
- Texture wrap of a sprite wider or taller than its art. The sprite draw sends only the texture register (TEX0) with each quad. It sets no wrap mode: it draws in GS context 1 and uses the context-1 wrap register (CLAMP) as it stands. Start-up sets that register to clamp on both axes, and no front-end or HUD draw writes it afterwards. The only later writers are world materials with a second texture context (500 of the 15,592 material groups on disc, in 121 resources; of their 1,000 context-1 wrap words, 882 are repeat on both axes and 118 are horizontal clamp with vertical repeat) and the pass-1 texture animator (region repeat). So on screens shown before any world is drawn (card check, logo, attract, title) a wide sprite clamps: every column past the art's right edge shows the last texel column. In play the mode is whatever the last such material drawn earlier in the frame left, most often repeat. The clean side should clamp on both axes (the start-up value); the 64-texel bar strips are almost uniform across, so either mode looks close. Confidence: High for the missing wrap write and the start-up value; Medium for the in-play state, which depends on draw order.
- Node fields used for placement: x = J +0x14 and y = J +0x16 (signed, relative to the parent). Alignment J +0x2E: 0 x is the left edge, 1 x is the centre (x minus width x own scale / 2), 2 x is the right edge. Row spacing: the parent's byte J +0x2A times n is added to y, where n is 0 for the parent's first child and otherwise the number of visible siblings from the second child up to and including this node. J +0x2D nonzero means absolute positioning (the parent's transform is discarded). After translation, the node's scale (J +0x18, +0x1A, 4.12) multiplies everything drawn under it, about the node's own origin. J +0x1C and +0x1E are an authoring pivot and are not used for placement. J +0x30 nonzero hides the node. Mode J +0x2C: 0 always drawn, 2 drawn while its predicate (J +0x24, argument J +0x2F) is true, 3 drawn while it is false.
- Kind 6 is a value-text node. Its section K record holds a variable index (K +0x08) into the boot table at 0x2DD200 (pointers to game words), a font id (K +0x0A) and a format (K +0x0F): 0 string, 1 integer, 3 time (M:SS:CC, or HH:MM when K +0x10 is 2). The integer format is plain decimal with no padding.

### Normal-play layout (canvas pixels, top-left origin, no draw offset)

Confidence: High (laid out from the disc tree with the node rules above). The clean side reads these from resource 532; the values are given as a check.

- Health bar: bar origin (71, 19). Left cap at (69, 19), 16 by 20. Frame middle 0x07 at (80, 19), (L - 6) by 20. Right cap 0x06 at (68 + L, 19), 16 by 20. Fill 0x01 at (76, 24), F by 9, colour (135, 30, 30). Gloss strip at (81, 26), 32 by 4. Dividers 5 by 6 at y 26. L and F are given in section 3.
- Pool bar: the same pieces 17 px lower (frame y 36, fill at (76, 41), gloss at (81, 43), dividers at y 43), with frame middle 0x09, right cap 0x08 and fill 0x02, colour (30, 30, 200). The fill sprites' disc alpha (100) is replaced by the fade alpha (128 when fully visible).
- Selected quick item panel 0x30: ring at (15, 21), about 57.6 px; item icon 0xA0 at about (22, 25), 41.6 px (absolute); count text 0x15 centred at (64, 72).
- Equipment panels 0x1C, 0x1D and 0x1E at y = 106, 166 and 226: ring at (434, y), hero icon at (461, y), count text centred at (459, y + 60).
- Petpet panel (while a petpet is active): portrait 32 by 32 at (78, 59); meter frame from (108, 56) to the right cap at (176, 56); meter fill 0x12 at (114, 61), height 9, colour (200, 10, 10).
- Monster bar 0x24: name plate at y 387 (left piece at x 60, centre piece 0x21 at x 77), frame at y 408 (left cap at x 51, middle 0x1F at x 62), fill 0x23 at (58, 413), height 9, colour (135, 30, 30).
- Hero-switch portraits around pivot 0x29 at (437, 17), 56 by 64. D-pad hint 0xBB, 128 by 128 at (16, 304). Journal icon 0xDF, 36 by 36 at (99, 349). Timer text 0xD8 right-aligned at x 436, y 77; counter text 0xD9 right-aligned at x 437, y 77. Loading spinner 25 by 30 with its top-left corner at (256, 371) (section 35).
- Quick-item cross (only while the quick panel is open): rings about 57.6 px at right (135, 174), up (85, 114), left (35, 174) and down (89, 234); count texts centred at (184, 226), (133, 169), (84, 226) and (138, 286).

### HUD record defaults (record of 0x2A0 bytes; Open question 62)

Confidence: High for the stores; Medium for the meaning of the fields. Offsets are from the start of the record. The base defaults are applied first; the record init then overwrites some of them.

| Offset | Size | Value | Meaning |
| --- | --- | --- | --- |
| +0x004 | 1 | 160 | Byte; not changed by the record init |
| +0x005 | 1 | 160 | Colour byte 1 |
| +0x006 | 1 | 90 | Colour byte 2 |
| +0x007 | 1 | 127 | Colour byte 3 |
| +0x008 | 4 | 0 | Font index passed to the text draw (font 0) |
| +0x00C | 4 | -1 | Default (sentinel): character index of the last inline control sequence the reveal skipped over (none yet) |
| +0x010 | 4 | 3 | Maximum number of lines passed to the text draw |
| +0x014 | 4 | 10.0 (float) | Characters revealed per unit of reveal progress |
| +0x018 | 4 | 0 | Reveal progress (float; characters shown = progress times the value at +0x014) |
| +0x01C | 4 | 0 | Reveal progress at the previous update (float) |
| +0x020 | 1 | 0 | First byte of the 512-byte text buffer (empty string) |
| +0x220 | 4 | 0 | Text x position (integer) |
| +0x224 | 4 | 0 | Text y position (integer) |
| +0x228 | 4 | 512 | Wrap width in pixels passed to the text draw |
| +0x22C | 4 | 0 | Show-all flag: when nonzero the whole text is drawn at once instead of being revealed |
| +0x000 | 4 | 0 | Set last by the record init |
| +0x230 to +0x24C | 8 words | two 16-byte vectors | Both vectors are copies of the same 16-byte block of boot data at 0x315A00: four float32 values 128.0, 128.0, 128.0, 45.0 (the first at +0x230 to +0x23C is the box colour, the second at +0x240 to +0x24C the speaker colour; the fourth float of each is the frame alpha, 45; D657, High) |
| +0x250 to +0x260 | 5 words | 0 | Cleared |
| +0x270 | 4 | 0 | Cleared |
| +0x274 | 1 | 255 | Frame-alpha override byte: 255 = none; any other value replaces the frame alpha (set to 255 at every open, and to 128 by instant boxes) |
| +0x278 | 4 | -2 | State word |
| +0x27C to +0x288 | 4 words | 0 | Cleared |
| +0x294 | 4 | 0 | Cleared (last offset written; the record is at least 0x298 bytes) |

This table is the layout of the dialogue box's record (the record of the text-box host, SPEC-0022): the same default stores run for every box, and the box-open step later sets the box colour and result word. It is listed here because the HUD tree shares the typewriter reveal. Confidence for the state word and the byte at +0x274: High. The fields from +0x004 to +0x22C form a typewriter text-reveal sub-object (Medium-High for the roles above; the reveal shows 20 characters per second at the normal rate, five times that while the fast-forward button is held, and inline control sequences are skipped whole rather than revealed one character at a time). The names of the other fields are not established and have no effect on play. Default if unresolved (rewrite choice): use the values in the table and treat the unnamed fields as scratch state.

## Behavior

Time is in game ticks. The HUD screen (front-end state 11) runs once per front-end pass, which is once per game tick (60 ticks per second; SPEC-0007, SPEC-0035 Behavior 1).

### 1. Per-tick order

The bar update (steps 1 to 9) runs on an in-play tick only while the change-detector timer C is not 0 (section 4). It does, in this order:

1. Compare the four watched values (health current, health maximum, pool current, pool maximum) with the values stored last time. If any differ, set C and the timers G0 and G1 to 240 (section 4).
2. If the pool current fell, start the pool loss response (section 3).
3. Store the four values for the next comparison.
4. If the health current is below the value stored last time (step 3 has already stored the new one), start the red pulse with the red tint and a half-length of 20 ticks, and start the health loss response (section 3).
5. Otherwise, if the poison status is active and no pulse is running, start the green pulse.
6. If a pulse is running, advance it (section 2) and set the tint element's colour from it.
7. Lay out the health bar: frame and fill from its maximum and current value (section 3). The update does not touch the dividers; their visibility comes from the node gates of section 3.
8. If the pool maximum is at least 1, lay out the pool bar the same way.
9. Push alpha(C) to the subtree of group 0x31 (section 4), then lower C by 1 if it is above 0.

Steps 1 and 9 together mean that a change in this tick is counted once: C shows 239 after the update that re-armed it.

Full order of one in-play pass (High). "Panels" are the quick-item panel and the Mote panel (SPEC-0021); each has one open word.

1. Page changes that end the pass before any HUD step: a switch asked for by a progress flag, by a book request or by a death or game over (SPEC-0026, SPEC-0035 section 6), and a Start press (item screens) or a Select press or removed controller (pause page) while no load, script or other busy condition blocks the menu (the list is in SPEC-0021, Panel visibility and clears, item 6; a running screen fade is not one of them) (SPEC-0026). Start and Select also reset the HUD (section 4.1). On such a pass nothing below runs. A blocked press is ignored and the pass goes on; while the controller is removed and the pause is blocked, the controller message box (row 25 of the message table the card screens use) is drawn on each such pass instead. A Start press is tested first: on a pass with a new Start press, Select and the removed controller are not tested.
2. Read the selected-item count and the three equipped-slot counts.
3. The bar update above, only while C is not 0.
4. The five group fades (section 4).
5. A position step of the unused element 0x0C (never drawn; nothing to reproduce).
6. Only while both panel words are 0: draw the six prompt captions (section 30), then the price caption lines (SPEC-0050).
7. If a dialogue box is ready to open: both panel words are cleared (the panels close) and the front end switches to the box host. Nothing below runs on this pass, although steps 2 to 6 already ran.
8. Draw the queued script screen messages (SPEC-0030).
9. Only while hero-swap controls are allowed (SPEC-0053 3.13): if the quick-item panel word is set, set G0, G1 and C to 240; otherwise, if the Mote panel is closed, read the hero-swap chord, then D-pad Left (map) and D-pad Right (journal; SPEC-0035). A new D-pad Left press always plays cue 0x9A, but the pass leaves for the map only when the current area has a map entry; when the area index is negative (no area) the entry is zero, the press only plays the cue, and the pass goes on (the D-pad Right test is skipped on that pass, because Left is tested first). A new D-pad Right press plays cue 0x9A and always leaves for the journal. A pass that leaves for the map or the journal ends here (High).
10. D-pad hint: lower D, then write the colour (section 9).
11. Journal icon, only while its flag is set (section 8).
12. Petpet meter and its warning, only while a petpet is active (section 7).
13. Only while the quick-item panel is open and the camera mode is 0: read the four cross counts, scale the four cross emblems (section 3.1) and set the four cross icons (section 11).
14. Scale the three selected-panel emblems (section 3.1), swap in the equipped Mote icons (section 38), set the selected-item icon while G1 is not 0, then step the icon tweens (section 11.1).
15. Portrait swing (section 12), countdown and counter (sections 13 and 31), then the monster bar (section 10).

The panels themselves are opened, steered and closed earlier in the pass, by the hero update (SPEC-0021). The hero update also makes the L3, low-health and most other timer re-arms of section 4.

All of these, and the on-screen countdown timer of section 31, step only on passes when the in-play front-end state runs (SPEC-0026, main loop step 14). They do not step under any other page, so they freeze under game-state code 9 (the pause page, the item screens, the map and the other freezing screens of SPEC-0026) and also while a dialogue box is up, although the world keeps running during a dialogue box (High). On the pass that finds a box open, the five group timers still step once before the state hands over; the hint timer, the monster bar timer and the countdown do not. While a dialogue box is up the HUD is also not drawn (section 4.1).

Draw order and the one-pass lag (High). In each front-end pass the current page's node tree is drawn first, and the state handler (here the in-play state) runs afterwards (SPEC-0035 Behavior 1b). So every change the in-play state makes to node widths, positions, colours or alpha reaches the screen on the next pass. Caption texts that the handler draws itself (the prompt captions of section 30 and the price caption) appear in the same pass.

### 2. Tint pulse

- A pulse has a half-length D (20 ticks), a colour target, and a ramp value t that starts at 0.
- Each tick while a pulse runs, t increases by 1/D. When t reaches 1, the direction reverses and t is held at 1. When t falls to 0 on the way down, the pulse stops.
- Total length is 41 updates, counting the start update, not 40 (single precision with truncated adds, SPEC-0008). After 20 updates the ramp is just under 1 (0.9999995, which already rounds to the full target colour); update 21 sets it to exactly 1 and reverses it; update 40 leaves about 0.05 (red tint 132, 122, 122, 128); update 41 reaches 0 and stops the pulse. The reversal test is "ramp at least 1" and the stop test is "ramp at most 0", each applied after the add; with the truncated step the ramp after update 40 is 0.04999985 and the step of update 41 takes it just below 0, so the count is 41 updates (the older figure of about 40 ticks with the peak at tick 20 is only a rounding of this). **[High]**
- The displayed colour is the start colour plus t times (target minus start), per channel. Each channel is rounded half away from zero to a whole byte (add 0.5 and truncate, for the non-negative values that occur). The start colour is neutral, 128 per channel, from boot (Layout, tint start row). So at t = 0 the tint is neutral (no tint), and at t = 1 it is the target.
- Target (High). The colour goes to element 0x3B, the health bar's frame group: the left cap, the right cap 0x06 and the frame middle 0x07. Each tick while a pulse runs, the pulse colour replaces the whole colour word (R, G, B and A) of these three sprites. Sprite colour modulates the texture with 128 = 1.0, so the tint acts as a per-channel multiplier of the frame art. The fill, the gloss strip, the dividers and the whole pool bar keep their own colours.
- After the last pulse tick the ramp is 0, so the frame is left at the start colour (128 per channel), which equals its colour on disc.
- Starting a new pulse (for example a second health loss during a pulse) restarts the ramp from 0 with the new target. The start call sets the ramp to 0 and the step to 1 / D, and the same tick's pulse advance then runs once, so the ramp is 1 / D after the start tick (High).
- Red has priority over green in the same tick. Green never starts while a pulse runs.
- The pulse advances only inside the bar update. If the change timer C is set to 0 while a pulse runs (opening the pause page or the item screens, section 4.1), the ramp and the frame's tinted colour stay as they are; the pulse resumes from that point at the next bar update (High).

### 3. Bars

Confidence: High (fill, frame, dividers and the loss-triggered effect start and re-anchoring, and the burst's timing, size, colour curves, sprite texture and size on screen; the picture itself was not compared with a run). A negative width: the corners and texture window are High (G6), whether the hardware shows a mirrored picture or nothing needs a run on hardware.

- Scale K = 0.6666667 (float32). For each bar, L = trunc(maximum x K) and F = trunc(current x K): the float32 product, truncated toward zero. The product itself is a single-precision result truncated toward zero, and the conversion to an integer truncates (SPEC-0008, Platform arithmetic). Since K is stored slightly above 2/3, the product of a whole value never falls below its exact value, so the widths are the same under either rounding of the product. Both bars use the same scale. Example: health maximum 150 gives L = 100; pool maximum 90 gives L = 60.
- Frame: the middle piece is L - B wide and the right cap sits at x = L + B + A, relative to the bar origin, with A = -9 (table A, 0x2DCE00) and B = 6 (table B, 0x2DCE08) for both bars. So the middle is L - 6 wide and the right cap is at x = L - 3. The left cap and the gloss strip do not move.
- Fill: the fill sprite (0x01 health, 0x02 pool) gets width F each time the bar update runs. There is no animation, no clamp and no rounding: the width is set directly. A current value above the maximum gives a fill longer than the frame.
- The pool bar is laid out only when the pool maximum is at least 1, and drawn only while the pool maximum is above 0 (section 4).
- Upgrade dividers: each bar has 14 divider sprites per hero (only the active hero's set is drawn). Divider k (0 to 13) is shown when k < (maximum - base) / step, with integer division truncating toward zero, using the active hero's base and step from the hero divider table at 0x319BC0 (Layout): health base Tor 150, Roberta 120, step Tor 25, Roberta 20; pool base Tor 90, Roberta 150, step Tor 15, Roberta 25. A maximum at or below the base shows no divider. The divider x positions come from the HUD tree.
- Hero switch: the bars, dividers and panels read the selected hero every tick, so they show the incoming hero from the tick it is selected (SPEC-0053). The four stored values belong to the bars, not to a hero, so the first bar update that reads the incoming hero compares that hero's values with the outgoing hero's (High). A lower health current therefore counts as a health loss (red pulse and health burst) and a lower pool current as a pool loss (pool burst), although nobody was hurt. The same holds after a load that brings lower values than the last ones shown. Test vectors: Tor at 150 health and 90 pool, switch to Roberta at 120 and 150: red pulse and health burst, no pool burst. Switch back: pool burst, no pulse.
- Loss response: when the health (pool) current falls and that bar's effect slot has no live spawner, the previous tick's fill right edge and vertical center are divided by (512, 448) and converted to a camera-relative world point. For normalized x and y, the point is E + 1.1D + (0.5 − x)qR + (0.5 − y)0.88qaU, where E is the camera translation, R/U/D are its first three basis vectors, q = (1.1 − (−0.23)) P[+0x2C] / P[+0x14] / P[+0x0C], and a = P[+0x10] / P[+0x0C] for the camera's projection record P (the record the HUD effect holder keeps when it binds its effects). Thus the depth offset is 1.1 times D; x and y offsets are centered at 0.5 and run opposite R and U. In P, +0x0C is the viewport width (512), +0x10 the viewport height (448), +0x14 the near distance (1.0) and +0x2C the focal length (512 in normal play; SPEC-0046, Camera projection). So q = 1.33 and a = 0.875: the point is E + 1.1 D + 1.33 (0.5 − x) R + 1.0241 (0.5 − y) U. These two factors are close to, but not equal to, the width and height of the view at depth 1.1 (1.375 and 1.03125), so the burst sits about 3 percent (across) and about 1 percent (down) nearer the screen centre than the fill end. Test vector: x = 0.25, y = 0.1 gives offsets 1.1 forward, 0.3325 along R and 0.4096 along U. The point is not a HUD-node destination. It is written as the position of a particle effect object of shared effect group 3, and the object is then updated with no listener, which starts its state-0 emitters (SPEC-0034, 3.16). A health decrease uses definition 4002 and a pool decrease definition 4003; each has one emitter with gate 0, a single burst (base period −1.0) of 4 particles, particle life 0.8 s (jitter 0.05 s) and follow mode on. What the burst looks like (High for every value; from the code and the effect record, not seen in a run): the 4 particles are additive sprites of one shared 64 by 64 texture (resource 9, material group 22 of the effect shader list, used by definitions 4001, 4002 and 4003; SPEC-0034 section 2.8), all born together at the point. The texture is a soft four-pointed sparkle, not a round disc (High): its colour is light grey (207 of 255 on each channel) at the centre and near white where it is faint, and its opacity (on the 128 scale) peaks at 124 in the centre, is still about 67 at 5.5 texels and 11 at 11.5 texels along the horizontal and vertical axes, and trails off at 1 to 5 from about 15 to 27 texels, forming four thin rays; along the diagonals it has fallen to about 11 to 18 at 8 texels and to about 1 at 10.6 texels. It is sampled with bilinear filtering and clamped edges. The texel colour is multiplied by the particle colour (a byte of 128 leaves it unchanged), the texel opacity likewise by the particle alpha, and the result is added to the screen. Each starts at size 0.2 (a half-extent of 0.1 world unit) and shrinks in a straight line to 0.02 at the end of its life. The colour never changes: red (1.0, 0.14, 0.14; bytes 127, 17, 17) for health and blue (0.17, 0.17, 1.0; bytes 21, 21, 127) for the pool. Alpha climbs from 0 to full in the first 4.4% of life (about two ticks) and stays full until the particle ends; there is no fade-out, only the shrink. The particles spin at 2 rad/s, launch in random directions at only about 0.1 unit per second and sag at about 0.2 unit per second squared, so they hover as a small cluster of glowing dots at the bar's old fill end, drifting with the re-anchored point. On the canvas a sprite is about 74 px wide and 87 px high at birth (0.2 / 1.375 x 512 and 0.2 / 1.03125 x 448) and a tenth of that at the end, but only the middle of the sparkle is bright: its opacity has halved about 6 px from the centre at birth. In 0.8 s a particle travels at most about 0.08 unit (30 px) from its launch and sags about 0.064 unit (28 px). The burst is a world effect, so it is drawn with the world's effects, before the HUD page: the bars and icons lie over it (High). A health decrease also starts the red tint pulse above; a pool decrease starts no pulse. The effect starts only when its slot has no live spawner: a decrease while the previous burst is still alive starts nothing and does not move the stored point. On every pass the stored normalized point of each slot that has a live spawner is converted again with the current camera and written back as the effect position, which moves that spawner, and follow-mode particles then move by its displacement. Particles are not individually reprojected. The effect holder also binds definition 4001 to a third slot, but nothing in the program starts it (High: its start routine has no caller and no stored address). A single-burst spawner stays in the effect's live slot until its particles have expired (SPEC-0034, 3.4), so the slot is busy for about 0.8 s after a start. **[High]**

#### 3.1 Item-keyed centred scale (identified; answers open question 41)

Confidence: arithmetic, gates and sprite identities High; the design meaning of the percentage-scaled icons Medium-Low. The scaled nodes are quick-item effect emblems using the Health_Icon or Magic_Add_Icon art (see the element list below). This rule is not a health or pool fill; the bars use the rule of section 3.

Two variants share one form. Rule A reads the item's pool-A percentage and rule B its pool-B percentage. Both are signed 16-bit fields of the item record, at record offset 0x28 (rule A) and 0x2A (rule B). If the item's type code (signed 16-bit at record offset 0x0E) is 1 to 6 or 17, the value is 0.

Rule, for a value v:

1. If v is not above 0, the element is left unchanged.
2. Otherwise clamp v to the range 8 to 100, and compute the scale s = 0.8 + (clamp(v) - 8) x (1.8 - 0.8) / (100 - 8). The four constants are the float words of the Layout table for the rule in use.
3. Store the scale as 4.12 fixed point, trunc(s x 4096). The range is 3276 to 7372. Both axes get the same scale.
4. Centre the scaled element on its unscaled centre. The x offset is trunc(W x 0.5 - (s x W) x 0.5) and the y offset is trunc(H x 0.5 - (s x H) x 0.5), computed in that order in single precision (SPEC-0008); mathematically this is trunc((W / 2) x (1 - s)) and trunc((H / 2) x (1 - s)), and the two forms differ only by float rounding. W is the element's width and H its height in pixels. There is one offset per axis for the whole element. It is not applied to each end of a bar.

Element fields written (node offsets, section J; High): x offset at +0x14 (from the width at +0x22), y offset at +0x16 (from the height at +0x20), x scale at +0x18, y scale at +0x1A. These are the node's position and scale fields of the Layout section.

Which elements (High for the ids, item sources, art and tree ownership; Medium-Low for design intent):

- On every in-play pass: rule A on elements 0x16 and 0x27; rule B on element 0x28. The item id is the active hero's effective quick-item selection marker (SPEC-0021, Quick-item selection marker, rule 2): the marker's id while the party holds 1 or more of it, otherwise -1, and then nothing is written (High). Test: the marker holds an item whose pool-A percent is 54 and the party holds 2: s = 0.8 + 46 x 1.0 / 92 = 1.3, both scales trunc(1.3 x 4096) = 5324 on elements 0x16 and 0x27. With the count at 0, both elements keep their old values.
- Only while the quick-item panel is open and the camera mode is 0: rule A on element 0x26 with the item index in boot word 0x2DCCD4; rule B on element 0x25 with the index in boot word 0x2DCCDC; rule A on element 0xBC and rule B on element 0xBD, both with the index in boot word 0x2DCCD8.
- The three index words are entries 1, 2 and 3 of the four-entry quick-item list at 0x2DCCD0 (section 11): -1 in the file image and written each tick while the quick panel is open. While an entry is -1 its lookup fails and nothing is written.
- The art identifies the scaled nodes as item-effect emblems: 0x16 and 0x27 use Health_Icon, while 0x28 uses Magic_Add_Icon in the selected-item panel; 0x26 and 0xBD use Health_Icon, while 0x25 and 0xBC use Magic_Add_Icon in the quick-item cross. The two panel trees place them beside or over the corresponding quick-item visuals. Rule A (the pool-A percentage) therefore scales the health icon art and rule B the magic-add icon art, except on the left cross entry: there rule A is applied to 0xBC, which carries the magic-add art, and rule B to 0xBD, which carries the health art, so on that cell the two emblem sizes are swapped (that pair is drawn only when the item has both percentages above 0). Reproduce the swap. **[High]** The exact gameplay meaning behind the item-flag modes and the design reason for scaling these emblems remain uncertain.

Test vectors (synthetic, from the stored constants):

- v = 5 is clamped to 8, s = 0.8, scale 3276.
- v = 54 gives s = 1.3, scale 5324.
- v = 100 gives s = 1.8, scale 7372.
- v = 0 leaves the element unchanged.
- An element 64 px wide at scale 1.3 has x offset trunc(32 - (1.3 x 64) x 0.5) = trunc(-9.6) = -9.

### 4. Visibility timers, fade and hiding

Confidence: High.

Timers (integers; 240 = re-armed): C, the change detector; G0, the bars group 0x31; G1, the selected quick item panel 0x30; G2, G3 and G4, the equipment panels 0x1C, 0x1D and 0x1E; D, the D-pad hint (section 9). All are 0 at program start. The four watched-value caches of the bar update start at -1.

Each in-play tick (front-end state 11):

1. If C is not 0, run the bar update (Behavior 1). It ends by pushing alpha(C) to the subtree of 0x31 and lowering C by 1 if it is above 0.
2. For (0x30, G1), (0x1C, G2), (0x1D, G3), (0x1E, G4) and (0x31, G0), in that order: if the timer is above 0, push alpha(timer) to that element's subtree, then lower the timer by 1.

alpha(t) = 128 when t < 0 or t >= 30; otherwise trunc(t x 4.266667). The push sets the alpha byte of every sprite and text under the element. So after the last re-arm a group stays at full alpha for 210 ticks, fades over the last 30 ticks, and is hidden when its timer reaches 0: 240 ticks (4 s) in all.

Draw gates (node predicates): group 0x31 is drawn only while G0 is not 0; its bar group only while C is not 0; the pool bar only while C is not 0 and the pool maximum is above 0. Group 0x30 is drawn only while G1 is not 0, and 0x1D only while G3 is not 0. 0x1C is drawn only while G2 is not 0 and the hero has an unconsumed item of category 1; 0x1E only while G4 is not 0 and the hero has one of category 2.

What switches a fade on or off (High): only these timers. There is no per-element fade flag, option or script call. On an in-play pass each group with a timer above 0 gets that timer's alpha and the timer drops by 1; a timer at 0 pushes nothing and the group's draw gate hides it. The monster bar does the same with its own timer (section 10.2). The D-pad hint writes its alpha on every pass (section 9), the journal icon while its flag is set (section 8) and the petpet fill while a petpet is active (section 7). The other HUD elements have no alpha fade: they appear and disappear with their draw gates.

Re-arms (set to 240):
- Any call of the hero's health or pool accessors (add, damage, spend, reaching zero, a set that changes the value, a maximum change; SPEC-0040), also when an add or a damage leaves the value as it was, for example a heal at full health: C.
- The bar update, on any difference in the four watched values: G0, G1 and C.
- Changing an equipped Mote word to a different Mote: slot 0 sets G3, slot 1 G4, slot 2 G2.
- While the Mote panel is open (and the camera mode is 0), on every hero update, including the one on which Triangle closes it: G2, G3 and G4. C, G0 and G1 are not set, so the bars and item panel are not held by this panel.
- A refused power attack (SPEC-0036, power-ready check; only with an even-numbered Mote, 160 to 172, in the weapon word): G0, G1, C and G2. Tor's check runs when the attack hold reaches 50 ticks and Roberta's from 7 ticks; a failed check restarts the hold count, so a held button repeats the re-arm.
- Spending Mote charge (SPEC-0021, Mote charge): each use sets the timer of the equipment panel of the equipment word whose Mote it spends to 240, the same timer as equipping that slot: word 2 (weapon Mote) G2, word 1 (shield Mote) G4, word 0 (armour Mote) G3. So a landed swing, a release, a quick-shot hit, a shield block or an armour-Mote hit that uses charge shows the matching panel again for 4 s, under that panel's draw gate. C, G0 and G1 are not set by it. (High for which timer each use sets; Medium-Low for the design intent, a charge display.)
- L3 newly pressed, read by the hero update while the hero accepts pad input (SPEC-0033): C, G0 to G4 and D. This is the only re-arm of D.
- A hero switch made with the extra flag (the L1+R1 chord, a hero-down switch and the Potion of Revival; SPEC-0053) sets all six of C and G0 to G4 at the end of the swap. D is not set.
- G0, G1 and C are also set by: Cross or Circle on an entry of the quick-item panel; Triangle with both panels closed (use the selected item), even when nothing is used; an accepted change of the selected-item marker (also the automatic one at a pickup; SPEC-0021, Quick-item selection marker); and an inventory add (pickup, script grant or purchase) of the marked item while the party already holds 1 or more of it. The add test uses the effective marker, before the count is raised, so the first copy of a marked item that had run out sets nothing by this rule, and neither does an add that the carry limit cuts (SPEC-0021, Inventory add). (High)
- While the quick-item panel is open and hero-swap controls are allowed (SPEC-0053 3.13), the in-play state sets G0, G1 and C to 240 on every pass, after the fades (section 1, step 9), so the bars and item panel stay at full alpha.
- A script call that shows plain text as a dialogue sets C to 0 instead, which hides the bar contents until the next re-arm. No level module makes that call, so it has no effect on play.
- The low-health warning: C only (section 32). C alone does not keep the bars drawn, since group 0x31 also needs G0.

Apart from the bar update's change detection and the quick-panel hold above, the in-play state re-arms no timer itself. The item-screen tab states (front-end states 8, 9 and 10) set G0, G1 and C to 240 on every tick (section 34).

#### 4.1 Hiding

- Menus and other screens are separate front-end states, so the HUD tree is not drawn while they run.
- Opening the pause page or the item screen sets G0 to G4, C and D to 0, closes both quick panels, and clears the prompt counts, the first line of the price caption and the monster bar timer. The HUD stays hidden on return until the next re-arm. The same reset runs at the start of every scripted camera play of the PlayCamera family (PlayCamera, PlayTrackHeroCamera, PlayLookAtPlayerCamera, PlayTrackAICamera, PlayLookAtAnimObjCamera and PlayTrackAnimObjCamera), on the opening of an element-sealed chest, on a treasure dig (SPEC-0051 section 10), on the first pass of the game-over page and on the FrontendHUDReset host call (one level module makes it) (High; SPEC-0021). This reset does not touch the countdown timer, the counter of section 31, the journal flag or the portrait swing, which are as they were on return.
- When play starts from the load screen, a full reset runs (it also deactivates the countdown timer of section 31): all timers 0 and C = -1, so the bar update runs every tick at full alpha and C does not count down until it is re-armed; groups 0x31, 0x30 and 0x0C get alpha 0 (section 14). The reset does not touch the four watched-value caches of the bar update, so after a load the bars appear (all of G0, G1 and C set to 240) only when health, pool or either maximum differs from the cached values of the previous session. At program start the caches are -1, so the first game after boot always shows the bars for 4 s. A load that restores the same four values as before shows nothing until the next change (High: the four cache words are read and written only by the bar update, and no reset, load or screen change touches them). A rewrite keeps four persistent caches initialised to -1 at program start and never reset by a load.
- Screen effect busy means: the screen fade or the letterbox bars are still moving to a target, or the bars are showing, or the fade alpha is 1 or more (SPEC-0046). The monster bar is hidden while the effect is busy or the quick-item panel is open (not for the Mote panel). The D-pad hint and the journal icon are hidden while the effect is busy, while either quick panel (quick-item or Mote) is open, and while the monster bar is showing (High).
- The quick-item cross and the Mote panel are drawn only while their panel is open and the camera mode is 0, the normal follow camera (SPEC-0027). The prompt icons and captions are hidden while either panel word is set, whatever the camera does.
- The bars, the selected item panel, the equipment panels, the petpet panel, the portraits, the countdown texts and the spinner are not hidden by a quick panel or a screen effect; only their own gates apply.
- Dialogue hides the whole HUD (High). While a dialogue box is open, the in-play state hands the front end to the box host state (SPEC-0035, table B state 23, record 19). The box host's page (node 924) holds only the box, its name and its prompt icons, and the front end draws only the current screen's page. So the whole HUD (bars, panels, monster bar, portraits and timer texts) is not drawn while a box is up. The box host also raises letterbox bars over 10 ticks on entry and lowers them when the box closes. The HUD timers do not step meanwhile (section 1), so on return every group resumes at the alpha it had.
- A scripted cutscene that starts a camera play therefore removes the bars, the selected item panel and the equipment panels at once (all timers 0), clears the monster bar and drops the D-pad hint to its faint level. They stay hidden during and after the play until something re-arms them, for example a health or pool change during the scene. The monster bar, the D-pad hint and the journal icon are also hidden through the screen-effect gate above while letterbox bars or a fade are on screen. A scripted scene with no camera play, no dialogue box and no reset leaves the bars to their normal 240-tick fade.

### 5. Quick-item slots

- Three equipped slots, in order 0, 1, 2, held in the hero record at offsets +0x1544, +0x1548 and +0x154C (SPEC-0053, section 2.1). Each count is the owned count of the item in that slot, read each tick; it is 0 when the slot is -1 or the item is not valid.
- The counts are value-text nodes in the three equipment panels: slot 0 in panel 0x1D (armour icon for Tor, robe for Roberta), slot 1 in panel 0x1E (shield, magic shield) and slot 2 in panel 0x1C (weapon, wand). Each count text is shown while its count is above 0 (section 11).
- The four-entry quick-item panel is a separate control, specified in SPEC-0021; its four entries are the quick-item cross of section 11.

### 6. Map icons

The map icon list is not part of the in-game HUD overlay. It belongs to the map screen, which is a front-end page (it is not drawn from the HUD's own element records). The list holds up to 32 icons. Each icon record holds a position pair and a type or index. The icon positions and the map scale are not fully described. Added 2026-11-11 (High): adding an icon to a list that already holds 32 adds nothing and logs a "too many icons" error line. An icon record is 24 bytes: x float, y float, kind, label, quest reference and treasure reference words (SPEC-0051).

### 7. Petpet meter (element 0x12)

Confidence: arithmetic and identity High.

- The meter shows the active petpet's meter (SPEC-0047): A = the petpet's current meter value and B = its meter maximum (SPEC-0047 calls them score A and score B). It runs in play, once per tick, while a petpet is active; the petpet panel shows the portrait group whose predicate argument matches the active petpet's kind index.
- Width in pixels W = round half away from zero (A x (60 / B)). Full width is 60 px. The fill node's x scale (about 1.11) widens it on screen.
- A maximum of zero (Medium-High): B is set together with A when the petpet is fed or restored, and A only counts down from it, so B = 0 occurs only with A = 0. Then W = 0 and the fill is hidden. A rewrite should treat B = 0 as W = 0 rather than divide by zero. Test: A = 0, B = 0 gives W = 0, fill alpha 0.
- Visibility: if W is 1 or more, the fill is shown at alpha 128. If W is below 1, the fill gets alpha 0. Confirmed 2026-11-11 (High): the width field is written only when W is above 0; with W of 0 or less only the alpha is cleared and the width keeps its previous value.

The meter has no fade and no timer (High): the panel appears and disappears with its draw gate (an active petpet with at least 1 tick of time left, so it goes while a petpet whose time has run out is still leaving), and the fill alpha is either 128 or 0. The panel is not hidden by a quick panel, a screen effect or the HUD timers.

#### 7.2 Warning

- When A is below 45.0 and W is 14 or less, the warning starts the node tracks of class mask 4 on the five petpet portraits (0x3C to 0x3F and 0x03); otherwise it stops them. A latch (boot data word 0x2DCF10) keeps the last state, so the start and stop run only when the state changes.
- No visible effect (High). A node track plays only when a start call's mask has the bit of the track's class. Resource 532 has 20 node tracks: 18 of class 0 and 2 of class 4, on portraits 0x3C and 0x3E. Mask 4 selects class 2, which no track has. The class-4 tracks would need mask 16, which nothing uses (the only masks used are 3, every page on entry; 4, this warning; and 8, the focused item). So the two class-4 tracks never play, and the warning changes nothing on screen. Reproduce it as a no-op, or omit it.

### 8. Journal-notification icon (element 0xDF)

Confidence: High.

- Setting a progress flag for the first time (SPEC-0022), when that flag has a journal record, sets the journal-notification flag and resets the phase to 0.
- The journal record table is design table 2 of resource 533 (SPEC-0024 Table 2, progress-flag cues), loaded at start-up by the design-table loader. It is not built at run time. A flag has a journal record when its row's word +0 (journal kind) is nonzero. Opening the quest journal (SPEC-0035, section 14.3) clears the flag.
- Each tick while the flag is set: phase = phase + 0.15 (boot data 0x2DCF18). Let f be the fraction of |phase|/(2*pi) (0 to just under 1; the original reduces it with an add-and-subtract trick, and the console's truncating adder makes that trick floor, so round-to-nearest is wrong) and t = |f - 0.5| - 0.25, which stays between -0.25 and 0.25. The alpha byte = round half away from zero (64 x (1 + P(t))), where P is the same truncated sine series as SPEC-0034 pulse kind 3 (constants 6.283185, 41.34167, 81.60223, 76.57496 and 39.71066).
- No quirk (Resolved, proactive (open close-out), High): because t stays within -0.25 to 0.25, the series equals the ideal sine to about 5e-8, so the alpha is 64 x (1 + cos(phase)) rounded to a whole number: it swings between 128 and 0 and does fall to 0 near the bottom of each cycle. Test vector (computed with the truncating adder, phase started at 0 and stepped by 0.15 per tick): ticks 17 to 25 give alpha 11, 6, 3, 1, 0, 1, 3, 7, 11 (phase 2.55, 2.7, 2.85, 3.0, 3.15, 3.3, 3.45, 3.6, 3.75); tick 1 gives 127 and tick 2 gives 125. In later cycles the bottom is 0 for one or two ticks in a row (for example ticks 62 and 63 give 0 and 0).
- The icon is drawn while the flag is set, the screen effect is not busy, both quick panels are closed and the monster bar is not showing (section 4.1). The phase advances on every in-play pass with the flag set, also while the icon is hidden. The flag is cleared only by opening the quest journal: no pause, load or HUD reset clears it.

### 9. D-pad hint icon (element 0xBB)

Confidence: High.

- D is the hint's timer. L3 (pressed) sets D = 240, together with the other HUD timers (section 4). Each tick D is lowered by 1 if it is above 0.
- Alpha = 128 when D >= 30; otherwise round half away from zero (D x (128 - 32) x 0.033333335 + 32), with 128 and 32 from boot data 0x2DCF1C and 0x2DCF20. The colour (128, 128, 128, alpha) is set each tick on the icon's subtree and on the elements that follow it in the page: the two countdown texts 0xD8 and 0xD9 and the journal icon 0xDF. The journal icon (while its flag is set) and the countdown texts (while visible) get their own colours later in the same pass, so the hint's colour shows on them only on the first drawn pass after they become visible: for that one pass a new timer, counter or journal icon is drawn neutral at the hint's alpha (32 when D is 0), and from the next pass in its own colour (High for the writes and their order; Medium-High for the one drawn pass, which follows from the one-pass lag of section 1).
- So the hint is at full alpha for 210 ticks after L3 and then ramps down to alpha 32 at D = 0.
- D is set to 0 when the pause page or item screen opens. The icon is hidden while the letterbox or screen fade is busy, while the quick-item panel or the Mote panel is open and while the monster bar is showing.
- The icon is not gated by D. It is drawn on every pass in which none of those hiding conditions holds, at the alpha above. At D = 0 that is alpha 32 of 128 (25 percent), so an idle HUD keeps a faint D-pad icon at canvas (16, 304) until a quick panel, the monster bar or a fade hides it (High). The colour is written every pass, so the alpha follows D with no extra fade.

### 10. Monster health bar

Confidence: High (arithmetic, timer, fade, tick order, tuning words and the set of users); Medium that no shipped monster has a maximum health of 0.

One bar shows one monster at a time: the monster that was armed most recently. Its target is replaced when another monster is armed.

10.1 Who arms the bar
- Every non-hero character in a world region is the same kind of game object. Its take-hit step (SPEC-0029, SPEC-0038 Behavior 37) arms the bar on every hit it receives, before damage is applied. Two cases skip it: the target is a townsfolk character (its townsfolk word, +0xC54, is set; class 6, SPEC-0036 hittable predicate), or the target is in base state 16 (death). So every common enemy and every boss that receives the hero's hits through the take-hit shows the bar: melee swings, shots, Mote objects and petpet hits. The hit does not have to deal damage; a hit-locked target still arms the bar.
- These bosses also arm the bar from their own hit code, at the point where their own damage rule applies (each is the same arm step):
  - Black Knight: in the four enraged stun states (charge, high swing, floor strike, sword spin), after a part loses HP.
  - Cloud Beast: on the first tick of the special-reply state.
  - Undead Draik: the arm runs after the subtraction in hit reactions 1, 3 and 5; in the lethal stage-5 branch it runs with health 0 before one hit point is added back, so the bar timer is cut to 60 ticks at once.
  - Faerie Sisters: the dodge reaction, when the sister's health is at least the hit's damage (High).
  - Gelert Assassin: when its hit detection applies damage, and on its flinch.
  - Gnarfas: its own hit detection.
  - Ixi Chieftain: incoming hits.
  - Juppie Monster: slam, stun and dazed hits.
  - Plague Serpent: the bite and mesmerize state.
  - Spyder nest: a valve in valve state 5. The bar then shows the valve, with the valve's own name, health and maximum.
- The name is the target's spawn-record name (SPEC-0029 4c). A record with an empty name shows no text, but the name plate pieces are still drawn, with a 10-pixel centre piece (section 10.6).
- No roster row has a maximum health of 0: the smallest maximum is 5 (a boss row), and common enemies have at least 16. So the divide by zero of the Edge cases does not occur on disc (Medium: spawn health is the row health, SPEC-0029 Scaling).

10.2 Arm and tick
- Arm: target = the monster; name = its first 31 characters; timer T = trunc(tps x 10.0) = 600, where tps is the ticks-per-second word (60.0, Layout); then the layout of 10.3 to 10.5 runs once. Arming again restarts T at 600 and may change the target.
- Each in-play tick, after the countdown timer texts, and only while T is not 0: T = T - 1, then the layout runs. The layout ends with the zero-health cut: if the target's current health is 0 and float(T) is above tps, T = trunc(tps) = 60. Then alpha(T) of section 4 is pushed to group 0x24.
- So the bar is at alpha 128 while T is 30 or more, fades as trunc(T x 4.266667) for T = 29 down to 1, and is hidden when T reaches 0. The draw predicate is: T not 0, the first quick panel (the item panel) closed and the screen effect idle; an open Mote panel does not hide the bar.
- The take-hit arms before it applies damage, so a killing hit through the take-hit first arms the bar with the health before the hit. The cut does not happen at that arm; it happens in the layout of the next in-play tick, after the kill. A boss that arms after its own damage can be cut at the arm itself, since the arm's own layout already sees zero health.
- T does not step while the in-play state is not running: under pause and every other page, and while a dialogue box is open. Opening the pause page or the item screen, the HUD reset, and every world load set T to 0.

10.3 Frame width, in pixels
- Let M be the monster's maximum health. Compute M divided by 1.5 (the tuning word in Layout), add 1.0, and truncate to a whole number.
- Limit that result to the range 64 to 250 (the frame minimum and maximum words in Layout).
- Then raise it to at least N + 24, where N is the measured width of the monster's name in the name node's font (10 when the name is empty) and 24 is the name margin word at 0x2DD028. This final value is the frame width used below.
- Example: M = 150 gives 101 px. M = 60 gives 64 px (41 before the limit). M = 600 gives 250 px (401 before the limit). M = 60 with a name 60 px wide gives 84 px.

10.4 Fill width, in pixels
- Let C be the monster's current health and B the frame width. Compute v = truncate(C x (B / M) + 1.0), in float32. B / M is computed first, then multiplied by C, then 1.0 is added. With the platform arithmetic of SPEC-0008 (a divide rounds to nearest; a multiply or add result is truncated toward zero), a product whose exact value is a whole number can land just below it, so the fill is then 1 px less than exact arithmetic gives (see the test vectors).
- The fill width is the smaller of v and the frame width.
- The +1.0 means a monster at zero health still shows a 1-pixel fill while the bar is visible (until the timer runs out, 60 ticks after the health reached zero if the timer was longer).

10.5 Pieces (High)
- The bar group 0x24 sits at the bottom left of the canvas (Layout, normal-play layout).
- Frame: a left cap, the middle 0x1F with the frame width B, and the right cap 0x20 at x = middle x + B - 5 (piece offset A, 0x2DD02C).
- Name plate: a left piece, the centre piece 0x21 with the name width N, and the right piece 0x22 at x = centre x + N - 5 (piece offset B, 0x2DD030).
- The fill 0x23 is drawn with its x scale reset to 1.0 and the fill width of 10.4.
- Gloss: a 32 by 4 strip at (63, 414), neutral colour, that never moves or changes width. Draw order inside the group: name text, name plate left, centre and right pieces, then fill, frame left cap, frame right cap, frame middle, the four tick marks that never show (section 37), gloss. So the plate sprites are blended over the name text, the frame over the fill and the gloss over the frame (High for the order).
- The bar is hidden while the letterbox or screen fade is busy and while the quick panel is open (section 4.1), and its timer is cleared when the pause page or item screen opens.

10.6 Name panel
- The name plate has no gate of its own: its three pieces and its text node belong to group 0x24 and are drawn whenever the bar is. The first character of the name buffer is tested only to decide whether the name is measured: for an empty name N stays 10, so the left piece, a 10-pixel centre piece and the right piece (centre x + 5) are drawn with no text. **[High]**

10.7 Reads
- The monster's current and maximum health are read through the same character accessors the hero HUD uses.

### 11. Quick-item cross, counts and equipped icons

Confidence: High.

- The quick-item cross has four icon elements, one per D-pad direction, each showing one entry of the four-entry quick-item list at 0x2DCCD0 (the quick-item panel of SPEC-0021): right 0x9C = entry 0, up 0x9B = entry 1, left 0x9E = entry 2, down 0x9D = entry 3. The list is -1 in the file image and is written each tick while the panel is open. Each icon is shown when its entry's count is above 0.
- The cross, its rings and its four count texts are shown only while the quick panel is open and the camera mode is 0 (section 4.1). The four counts, emblems and icons are refreshed only on such passes. The panel's candidate lists, cycling, selection, marker and use are specified in SPEC-0021.
- Item icons are found from the item id: the icon is the child at zero-based index equal to the item id, in the item-icon node of the HUD tree (the node reached by section C key 0x9F; the disc gives it 160 children). The art is in resource 532 like every other HUD sprite. Ids with no child draw nothing, and the element keeps its previous art.
- The selected quick item panel 0x30 shows the selected item's icon (0xA0), its count (0x15) and effect icons for what the item restores (health, magic, cure or both; SPEC-0021).
- With no marked item, or a marked item that has run out, the panel is still drawn whenever G1 is not 0: the ring, the discs and the count text have no gate of their own, so the count reads "0" beside an empty ring. Only the item icon and the effect icons are hidden, because they need an effective marker. A hero who has marked nothing yet therefore shows an empty ring with "0" on the first damage or L3 press. The icon's art is refreshed only while G1 is not 0. **[High]**
- The three equipped-slot counts are value texts in the equipment panels: slot 0 -> panel 0x1D, slot 1 -> panel 0x1E, slot 2 -> panel 0x1C (section 5). Each count text is shown while its count is above 0. The three slots hold Mote ids and the count is the Mote's remaining charge (section 38).
- Element 0xBE is not a count. Its children hold the item-screen equipped-item icons (categories 1, 5 and 2, the last for hero 0 only), with alpha 0 when the slot is empty (High: the slot of category 2 is filled only while the selected hero is hero 0; the first child takes category 1, the second 5, the third 2). The same routine, run on every item-screen tick, also fills two single icons of the item-tab group 0xC2: element 0xCB takes the item of category 9 and element 0xCC the item of category 5, each at alpha 128 when that slot holds an item and left as it was when it does not (Medium-High). It is drawn only on the item screens (section 34).

11.1 Icon tweens (High for the triggers and the speeds; High for the motion, the colours and the step)
- The HUD has a pool of six icon tweens. A tween moves an icon node from a start point to an end point at a fixed speed in canvas units per second. Starting a tween on a node that already has one cancels the old one first.
- Fly-in speed: 800 canvas units per second (0x2DCE2C). Fly-out speed: 100 canvas units per second (0x2DCED0).
- Quick-item marker: when the quick-item panel (SPEC-0021) moves its marker to a chosen entry, the selected-item icon (element 0xA0) flies in at 800 from the position of the chosen cross icon (0x9C, 0x9B, 0x9E or 0x9D) to the position of element 0xA1, an anchor that is never drawn and has the same place as 0xA0.
- Mote equip from the Mote panel (SPEC-0021): the new Mote's icon flies in at 800 from its panel cell to the slot's equipment icon. When the slot held a Mote with a count above 0 before the press (it is replaced or cleared), the old icon flies out from the slot by a fixed start-up offset at 100. The equipment icons are refreshed after every equip or clear.
- Which nodes move (High; from the code and the disc tree). Each equipment slot of the in-play HUD owns a list of three sprite nodes with the same rest position (the slot's icon spot, absolute, for example (459, 126) for the first slot). The first is the slot's icon node, the second is an anchor that is never moved, and the third is a spare node used only by the fly-out. The fly-in moves the first node from the panel cell's position to the anchor's position. The fly-out moves the third node: it first receives the picture of the old Mote (the picture is copied from the Mote icon list entry of the old id), then runs from the anchor's position to that position plus (0, -30). The equipment icons are refreshed (the first node takes the new Mote's picture) before either tween starts, so the first node shows the new Mote from the start of its flight. The two tweens belong to different nodes, so starting one never cancels the other; starting a new tween on a node cancels only that node's earlier tween. A clear (no fly-in) runs only the fly-out. The anchor is never drawn (its condition is the always-false library gate), and the third node is drawn only while a tween for it is live (the tween-live condition of SPEC-0035, section 9c, slot 18, which asks the pool about this third node), so no extra icon is seen at rest. The first node is drawn while the slot's Mote count is above 0.
- These tweens are not the hero-switch portrait swing (section 12).
- Tween set-up (High). The start point and end point are the canvas positions of two nodes: each node's x and y plus those of its parents, up to and including the first node with the absolute flag. The duration is T = distance / speed seconds (straight-line distance). Each tween also has a start colour and an end colour (R, G, B, A, 128 = 1.0), and the colour moves linearly from the first to the second over T.
- Tween step (High). On each tick of the in-play state and of the item screen's Charms tab (front-end state 9, where the Mote picker runs), every live tween adds speed x frame step (the frame-step word, 1/60) to its position along the line, adds the colour change for one frame step, and adds the frame step to its elapsed time. When the elapsed time reaches T, the position and the colour are set exactly to the end values and the tween ends after that tick. The position is rounded half away from zero and written as the moved node's x and y. Each colour channel is limited to 0 to 255 for R, G and B and to 0 to 128 for A, rounded half away from zero, and written as the whole colour word of the node, of everything under it, and of every later sibling of the node with everything under those (unlike the alpha push of section 14, which stops at the node's own subtree). In an equipment slot the fly-in on the first of the three sprites therefore also colours the anchor and the spare sprite. When a fly-in and a fly-out start on the same press, the fly-in always holds the earlier pool entry and steps first, so the fly-out's own colour is the one the spare sprite is drawn with and its fade is not disturbed. The selected-item icon's only later sibling is the anchor 0xA1, which is never drawn.
- Colours and offset (High; start-up values). Quick-item fly-in: start (128, 128, 128, 0), end (128, 128, 128, 128), so the icon fades in while it flies. Mote fly-in: start and end (128, 128, 128, 128), no fade. Mote fly-out: the end point is the slot icon's position plus (0, -30), so the old icon rises 30 canvas units (y grows downward), in 30 / 100 = 0.3 s; its colour runs from (128, 128, 128, 200) to (128, 128, 128, 0). The alpha limit of 128 keeps it at full alpha for the first 0.108 s (until 200 - 200 t / 0.3 falls below 128), then it fades to 0 at 0.3 s.

11.2 Quick-panel and Mote-panel text, hints and highlights (High for the nodes, gates and positions; from the disc tree and the node rules; Medium for the pulse as seen)

Positions are canvas pixels. Button glyphs are 32 by 32 sprites; their top-left corner is given. Label y values are text baselines. The strings come from the front-end database.

| Panel | Element | Glyph or text position | Shown when |
| --- | --- | --- | --- |
| Quick-item | Name of the selected entry's item (font 0, left-aligned) | (30, 405) | panel drawn and the selected entry's count is above 0 |
| Quick-item | Its description (font 1, left-aligned) | (30, 424) | same |
| Quick-item | Cross glyph and "Use" | glyph (391, 344), label (421, 367) | same |
| Quick-item | Circle glyph and "Activate" (it never reads "Deactivate" here) | glyph (391, 372), label (421, 395) | same |
| Quick-item | Triangle glyph and "Close" | glyph (391, 400), label (421, 424); one row (28) higher, (391, 372) and (421, 396), while the two rows above are hidden | panel drawn |
| Mote | Name of the selected Mote (font 0, left-aligned; node 393) | (30, 404) | panel drawn; the text is the selected Mote's name while its owned count is above 0, otherwise a blank (a single space); "No Mote" shows only until the first handler call after boot |
| Mote | Description of the selected Mote (font 1, left-aligned; a second text node of the panel group, drawn in play) | (30, 423) | panel drawn; blank while the selected Mote is not owned |
| Mote | Owned count of the selected Mote (font 1, centred; one text node per cell) | the selected cell | the cell is selected and the owned count is above 0 |
| Mote | Circle, Cross and Square glyphs beside the weapon, armour and shield sockets | (419, 141), (419, 201), (419, 261) | panel drawn |
| Mote | Triangle glyph and "Close" | glyph (391, 400), label (421, 424) | panel drawn |

In both panels the highlight sprite of the selected cell (each cross ring has one, shown while the panel's selected entry is that ring: right 0, up 1, left 2, down 3) carries a looping node animation that starts when the HUD page is entered: a scale pulse, in four steps of 1 s each (1.0, 0.85, 0.95, 0.90 and back to 1.0 in the cross; 1.0, 1.15, 1.05, 1.10 and back to 1.0 in the Mote panel; SPEC-0035, sections M and N). These are the only node animations that play on the HUD page.

Cell discs (disc tree of resource 532; none of these nodes has an element id, so the values are the disc's own). Each cross cell starts with a coloured backing disc, a 32 by 32 sprite at scale 7372 (about 57.6 px), whose colour tells the cells apart: right (11, 170, 19) green, up (170, 11, 11) red, left (105, 11, 170) purple, down (11, 50, 170) blue, alpha 128. Over it is a 64 by 64 ring sprite, colour 128 per channel with alpha 128 on the right cell and 90 on the other three. Then come the highlight (selected cell only), a second 64 by 64 frame sprite at alpha 128, and the item icon. Cure icons for poison, slow and curse sit at (150, 215) on the right cell; the health emblem of the up cell at (96, 151), the pair of the left cell at (44, 211) and (59, 219), and the magic emblem of the down cell at (100, 271). **[High]**

### 12. Hero-switch portrait swing

Confidence: High, including the tick counts (recomputed with 32-bit floats cut toward zero, SPEC-0008, Platform arithmetic).

The swing is the hero-switch portrait animation: the Tor portrait group 0x2A and the Roberta portrait group 0x2B move along an ellipse around the pivot element 0x29.

Start.
- Every hero-swap request (SPEC-0053 3.2) starts the swing with three inputs: side s = 1 when Tor is the selected hero (going to Roberta) and 0 when Roberta is (going to Tor); accepted (the swap mode, game-state word +8, allows it: it is refused in modes 3 and 5, in mode 0 while Tor is selected and in mode 1 while Roberta is selected); blocked (the target hero is dead; tested only for an accepted request). A forced request (the script form) is always accepted and never blocked.
- Available words (boot words 0x2DCF08 for Tor and 0x2DCF0C for Roberta, both 1 in the file image): the word of hero (1 - s), the current hero, is set to 1. The word of hero s, the target (Roberta when s = 1), is set to 1 when the request is accepted and not blocked, otherwise to 0. A portrait whose available word is 0 is drawn dimmed (colour 20, 20, 20); so after a refused request the target's portrait shows dimmed. A dead icon is drawn while that hero slot's death test is true, that is while that hero's action state is 16, the death state (SPEC-0053).
- The active flag is set only when the in-play controls gate passes (SPEC-0053 section 3.13: the hero is not in state 25, the second hero test is false, and the game-state words +0x20 and +0x5C are both 0).
- Accepted and not blocked: angle a = the start angle of side s (side 0: -0.5236, side 1: 2.617993; boot words 0x2DCEF0 and 0x2DCEF4); end = a + 3.141593; angle step = ((end - a) / 0.5) / tps per tick (pi / 30 at 60 ticks per second). Blend b starts at 0.5 and rises for side 0, or starts at 1.0 and falls for side 1, with a step of ((1 - 0.5) / 0.5) / tps per tick (+1/60 for side 0, -1/60 for side 1). Hold H = 2.0 x tps = 120 ticks.
- Refused (swap mode 3 or 5, the lock modes, or the one-hero modes 0 and 1 for the selected hero as listed in Start above) or blocked: no new swing; H = 4.0 x tps = 240 ticks. So a refused swap does not move the portraits; it only dims the target and shows the group for 4 s.

Tick (in-play state; it does not run during a dialogue box).
- While the angle step is not 0, place the portraits (below). Then, if a equals end, set the step to 0. Otherwise add the steps to a and b, limit a to at most end and b to at most 1.0 (b has no lower limit).
- Increment count: in both directions the angle equals the end only after 31 increments (float32 with the truncating arithmetic of SPEC-0008), so the portraits are placed on 32 ticks, the last one at the end angle, and the step then becomes 0. Under round-to-nearest arithmetic side 0 would need 30 increments and side 1 still 31. Side 0's blend reaches the 1.0 limit. Side 1's blend has no lower limit and ends at 0.48333 (0.483332 with truncation), so the last placement has Tor at scale word 1980 and Roberta at 4164 (1.016668), not at 0.5 and 1.0.
- While the step is 0 and H is above 0: H = H - 1. When H reaches 0, the active flag clears.
- Draw gate: the group is drawn while the active flag is set and the SPEC-0053 swap mode (game-state word +8) is 2. In swap modes 0, 1, 3, 4 and 5 the portraits are not drawn. Through Act 2 (mode 1) the HUD therefore never shows the portrait group: it shows only Roberta's bars (health base 120 and step 20, pool base 150 and step 25; the dividers appear only for the stat-ups collected in Act 1 and Act 2) and her equipment panels. The Act 2 start's full heal of Roberta goes through the health setter whose hero hook re-arms the change timer C (section 4; corrected: the hook is not empty). The bar update runs while C is not 0, and neither the movies nor the pack 1300 load runs a reset (only the load from a save slot runs the full reset, section 4.1), so on the first in-play passes of pack 1300 it sees Roberta's values differ from those stored for Tor, sets G0, G1 and C to 240 and draws the bars during the first-arrival fade-out (Medium-High; if all four watched values happened to be equal, no bars would appear). The scene's first camera play then runs the HUD reset (section 4.1), which hides them. They stay hidden for her first control until the next re-arm: a health or pool call, a changed value, a quick-item select or use, a change or add of the marked item, a refused power attack or an L3 press (section 4; the equipment panels have their own re-arms).

Layers (High). The pivot element 0x29 is a visible disc of its own and is drawn first, at (437, 17). Tor's group follows and Roberta's group is always drawn last, so where the two meet hers covers his, whichever of them is coming in. Each group is drawn in this order: its round plate, the face, the dimmed copy of the face (only while the available word is 0), then the dead icon.

Placement.
- R = half the pivot element 0x29's width, truncated (56 gives 28). (Px, Py) = the pivot element's authoring pivot fields (J +0x1C and +0x1E: 28, 32).
- Tor's group 0x2A is at angle a with scale b. Roberta's group 0x2B is at angle a + 3.141593 with scale b' = 0.5 + (1 - (b - 0.5) / 0.5) x 0.5, which is 1.5 - b.
- For a group with its own pivot (qx, qy) (Tor 28, 29; Roberta 29, 32), angle t and scale k: x = round(Px + 0.8 x R x cos t - qx x k) and y = round(Py + R x sin t - qy x k), where round goes half away from zero. Both are written to the group's position, relative to the parent at canvas (437, 17). The x and y scale are both round(k x 4096) (4.12). The horizontal radius is 0.8 R, so the path is an ellipse.
- cos and sin are the truncated series of SPEC-0034 pulse kind 3: one cosine function c, built on a 9th-order odd polynomial for sin(2 pi x) after a range fold, gives cos t = c(t) and sin t = c(t - pi/2). The clean side may use exact cos and sin; at R = 28 the difference is below one pixel (High for the series; Medium for the size of the difference).
- End state: the incoming hero is at 150 degrees (left of and below the pivot) and the outgoing hero at -30 degrees (right of and above the pivot). After a side-0 swing (to Tor) their scales are 1.0 and 0.5. After a side-1 swing (to Roberta) they are 1.0167 (scale word 4164) and 0.4833 (1980), because that side's blend runs one step past 0.5. **[High]**

### 13. Countdown timer display (elements 0xD8 and 0xD9)

Confidence: High.

- Elements 0xD8 and 0xD9 display the on-screen countdown timer of section 31. 0xD8 is drawn while the timer is visible and shows its value as M:SS:CC: hundredths h = round half away from zero (value x 100), taken as unsigned and clamped to 59 999, then M = h / 6000, SS = (h / 100) mod 60, CC = h mod 100. A negative value therefore shows 9:59:99.
- 0xD9 is drawn while the secondary element of section 31 is visible and its stored duration is not 0, and shows its counter value as a plain integer.
- On each in-play pass the stored timer colour is written to element 0xD8 while the timer is visible, and the stored counter colour to element 0xD9 while the counter is visible (colours set by Activate, SetTimerColor and Show). Both colour words start as neutral 128 per channel (word 0x80808080, Layout).
- Neither element is hidden by the quick panels, a screen effect or the HUD timers, and opening the pause page or the item screens clears neither (section 4.1).

### 14. Element alpha push and group hide

Confidence: High.

- An alpha value given to an element is passed down its tree: it sets (does not multiply) the alpha byte of every sprite and text under the element. An alpha of 0 hides the element and everything under it. The value handed to the push is a timer value t, not a byte: for t from 0 to 29 the byte is trunc(t x 4.266667); any other t (negative or 30 and above) gives 128. The push covers the element's own node and its descendants only, not its later siblings.
- The full reset that runs when play starts from the load screen pushes alpha 0 to three elements (ids 0x31, 0x30 and 0x0C), together with the timer reset of section 4.1 (all timers 0, C = -1). They stay at alpha 0 until a re-arm makes the fade push a new alpha.
- The visibility rule of section 4 sets the group alphas from their timers. This hide gives the three elements alpha 0 directly.

### 15. Number captions (fixed width)

Confidence: High.

- There is one number formatter for captions. It writes an integer into a text field of a fixed width of N cells. The price caption of SPEC-0035 and the NeoPoints balance use N = 9.
- Digits are right-aligned. A comma goes before each group of three digits, counted from the right.
- Leading zeros are blanked: their cells are spaces. The last digit is always written, so the value 0 shows a single 0 at the right.
- Cells to the left of the number are spaces.
- Exact rule. Cell i (0 to N - 1, left to right) has rank r = N - 1 - i. A cell with r mod 4 = 3 is a separator cell: ',' when a nonzero digit has already been written to its left, otherwise a space. Every other cell is a digit cell. The digit cells take the decimal digits of the value from the highest power down, starting at p = 10^(N - 1 - trunc(N / 4)). In each digit cell: d = trunc(v / p), v = v - d x p, p = p / 10 (integer division toward zero). If d is not 0, the cell is the character with code 48 + d, and digits have now started. If d is 0, the cell is '0' when digits have started or when it is the last cell, otherwise a space.
- N = 9 has 7 digit cells, so the largest value shown correctly is 9,999,999.
- Overflow (quirk, reproduce): a value of 10,000,000 or more gives a first digit d of 10 or more, and that cell holds the character with code 48 + d, which is not a digit. 12,345,678 shows "<,345,678".
- Negative values (quirk): division truncates toward zero, so every nonzero d is negative and its cell holds a character code below 48. For example -5 in 9 cells is eight spaces and then '+'. On disc the formatter is used only for the shop price and the NeoPoints balance, which are never negative (High: every removal sets a balance below 0 to 0, and the shop takes a price only when the balance covers it).
- Users: the buy-price caption (SPEC-0050) and the NeoPoints balance on the item screens (section 34).
- Value-text nodes are separate: format 1 (counts, the counter) is plain decimal with no padding and no separators, and format 3 is the M:SS:CC timer of section 13.

### 16. Percent gauges (arc and bar)

Confidence: High that no gauge is drawn in the shipped game (the update has no caller). Arc geometry and angle table High (from the boot data); bar, quad emitter and label High (raised 2026-11-11 after the routines were checked against the original instructions). The rules below describe the dormant routine only.

Reach (High). The gauge update is not called from anywhere in the boot program: no call, jump, stored routine address or address load names it, and the arc and bar draws are reached only from it. The label font block and label words are used only by these routines. So no arc gauge, bar gauge or percent label appears on any screen, and the clean side need not draw one. A gauge holds a percent value p from 0 to 100 (Layout, gauge record).

Update. Given an input k, the value advances by k x rate: new value = old value + k x rate (the record's rate at +0x04). With no caller, the input has no source and its scale has no effect. When the old value is 0, the track is drawn first (the full arc, or the full bar, from 0 to 100 percent). Then the fill is drawn from the old value to the new value, with the label when the mode has one. Then the new value is stored. Corrected 2026-11-11 (High): only the arc routine clamps its two percents to 100 before drawing; the bar routine does not clamp, so a bar percent above 100 draws past the length of 100 percent.

Mode. Mode 1 is an arc, mode 3 is an arc with label, mode 0 is a bar, and mode 2 is a bar with label. Any other mode stores the new value and draws nothing (High). The bar routine has its own label path with the same font block, label words and text form (High).

Arc angle. A percent p maps to the angle theta = p x 2 pi / 100, measured clockwise from 12 o'clock. A point at theta is (cx + Rx sin theta, cy - Ry cos theta), where (cx, cy) is the centre, Rx the horizontal radius and Ry the vertical radius. Percent 0 is the top point, 25 is the right point, 50 is the bottom point, and 75 is the left point (screen y increases downward).

Arc polyline. The arc is drawn with at most 16 steps around the full circle, one step per 6.25 percent. The points of the arc from p1 to p2 are: the point at p1; the table points between the two ends (the index rule below, which works on whole percents, so a table point can lie up to one percent before p1, and one just before p2 can be missing; an end on a table point is emitted twice); and the point at p2. Every x and y is truncated to a whole number. For each multiple of 6.25 percent the sine and cosine come from the boot-data table of 17 pairs at 0x2ECEA0 (Layout). Pair k is the sine and cosine of k x 2 pi / 16, so the table index for a sample is computed on the percent truncated to a whole number first: index = (trunc(p) x 16) / 100 with integer division (Corrected 2026-11-11, High; this is not floor(p x 16 / 100) on the fractional percent). The table is 17 entries of 8 bytes each (two float32 values per entry, sine then cosine, at boot data 0x2ECEA0); entry 16 repeats entry 0. The stored values are rounded to four decimal places (the largest difference from the exact sine or cosine is about 2e-5). The clean side should compute the exact sine and cosine rather than reproduce the table. If p2 - p1 is not more than 0.0625 percent, only the two end points are drawn. The table points are emitted only when p2 - p1 is greater than 0.0625; the polyline is the centre vertex, the start point, the table points from index (trunc(p1) x 16) / 100 + 1 up to (trunc(p2) x 16) / 100, and the end point (High). Example: 0 to 6.25 percent gives (6 x 16) / 100 = 0, so no table point is emitted, only the two ends.

Bar. A bar from p1 to p2 is a band from x = cx + p1 Rx / 100 to x = cx + p2 Rx / 100 (each cut toward zero to a whole number; the single-precision order is p x (Rx x 0.01) with the constant 0.01 as a float, which can differ from p x Rx / 100 by one when the exact product is a whole number; High), and from y = cy - Ry to y = cy + Ry. Rx is the length of 100 percent. It is drawn as one smooth-shaded triangle fan of 6 vertices, in the order left centre, left top, right top, right centre, right bottom, left bottom. The two centre-line vertices (at y = cy) take the colour passed to the update; the four edge vertices take the track colour (+0x20). The track pass passes the track colour itself, so the track is flat. Every vertex has the depth of +0x10. The arc is also a smooth-shaded triangle fan, with every vertex in the colour passed to the arc draw. **[High]**

Label. When the label is on, the integer part of the end percent (for the arc, after the clamp to 100) is formatted as the integer followed by a percent sign, and drawn at the arc end point (for the bar, at its end x and at y = cy). The label uses the font block at boot data 0x2ECE18 and the label words at 0x2ECE30 to 0x2ECE44 (Layout). Each label draw first stores the +0x10 depth value plus 1 at boot data 0x2ECE50 and copies the record's words +0x30 and +0x34 into the first two label words (0x2ECE30 and 0x2ECE34, both 1.0 in the file; they act as the label's width and height scale, Medium-High; no gauge runs, so nothing shows it), then sets the colour from +0x28. The other four label words are not written by the gauge. (High for the stores.)

### 17. Screen-to-fixed-point conversion (12.4)

Confidence: High for the rule and for the two routines (settled D657). There are two routines with the identical conversion and rounding, and they differ only in where the size pair (Sx, Sy) comes from. The routine with callers takes the size pair from the display record (its first two fields, unsigned 16-bit display width and height; a pointer to the record is stored in a global when a book has loaded). Both of its users belong to the book reader's flat page image (SPEC-0035, section 6.1, rule 11): the paper quad (corner (0, 0), 448 by 448 pixels, texture coordinates 0 to 128) and every glyph of the page's two text blocks (High). No other text goes through it; all other text draws build their own quads (SPEC-0022). The sibling routine that this section was first written about takes the size pair as two extra float arguments from its caller; it has no caller, no stored routine address and no address load anywhere in the boot program, so it never runs in the shipped game (High). A clean build needs only the live one.

Each routine takes a rectangle (corner x, y, width w, height h) in pixels and four texture coordinates (u and v of the first corner, then u and v of the second). It writes two corner vertices of a sprite (each a texture-coordinate word followed by a position word) in the 12.4 fixed-point screen format:

1. For each axis, the origin is 2048 minus half the size: Ox = 2048 - Sx / 2 and Oy = 2048 - Sy / 2. With the 512 by 448 canvas as the size pair, the origins are 1792 and 1824, the canvas origin of Canvas mapping.
2. The first corner is (x + Ox) x 16 and (y + Oy) x 16; the second is (x + w + Ox) x 16 and (y + h + Oy) x 16. The origin is added in pixels before the multiply by 16.
3. Each value, and each texture coordinate times 16, is rounded to the nearest integer with halves going away from zero: for a positive value add one half and truncate; for a negative value subtract one half and truncate.
4. Both vertices get the fixed depth 0xFFFFFE.

No HUD element is placed through it. The live HUD draw uses the canvas origin of Canvas mapping, which is the same origin a 512 by 448 screen record gives (High). The rounding is the same rule used for the 4.12 positions of the arc swing (section 12).

Worked vectors (from the rule): with Sx = 512, x = 10.03 gives (10.03 + 1792) x 16 = 28832.48, which rounds to 28832. With Sy = 448, y = -10.03 gives (1813.97) x 16 = 29023.52, which rounds to 29024. With a size of 0, x = 0.03125 gives 2048.03125 x 16 = 32768.5, which rounds to 32769 (a tie goes away from zero).

### 18. Ping-pong oscillator

Confidence: arithmetic and bounds High (boot data at the Layout addresses); owner High.

- The oscillator keeps one run-time float value v. Its step and two bounds are boot-program data words.
- Each call adds the step to v. Then, if v is above the upper bound (1.8) or below the lower bound (1.2), v is set to the bound it passed and the step's sign is reversed.
- So v sweeps between 1.2 and 1.8 in steps of 0.02, reversing at each bound; one sweep is about 30 calls (0.6 divided by 0.02). The exact count depends on float rounding.
- Owners (High): it is not a HUD element. Two front-end screens share the one value: the save and load slot picker and the quest journal (SPEC-0035 section 14.3, journal highlight). Each calls it once per pass while it is open, and each sets it to 1.8 on a cursor move (the journal on Up and on Down). Neither changes the step's sign on that reset.
- Use (High): the focused slot row's colour is multiplied by v on all four channels, then limited to 0 to 255 for R, G and B, with alpha held at 128. So the focused row pulses brighter and back.
- Reset: each time the picker cursor moves to another slot, or the journal takes an Up or Down press, v is set to the upper bound 1.8. The sweep then runs downward from the next call (after one call held at 1.8 if the step was still positive).
- Start: v is zero in memory before either screen first moves its cursor. From zero, the first call sets v to 1.2 and makes the step negative; the next call clamps back to 1.2 and makes the step positive. This quirk shows only until the first cursor move (High).

Test vectors: v = 1.8 after a cursor move, step +0.02 as stored: the next call gives 1.82, which is above 1.8, so v = 1.8 and the step becomes -0.02; the call after gives 1.78. A row colour of (100, 200, 50, 128) at v = 1.5 shows (150, 255, 75, 128).

### 19. Darkest Faerie orb visual pairs (cross-reference SPEC-0054)

Confidence: High.

- A small effect record's integer at +0x34 selects a pair of logical effect ids. The mapping is: 1 gives (0x643, 0x3DF); 2 gives (0x645, 0x3E1); 3 gives (0x648, 0x3DC); 4 gives (0x644, 0x3E0); 5 gives (0x646, 0x3DD); 6 gives (0x647, 0x3DB); any other value gives (0x84F, 0x19C).
- For the six elemental orb kinds, the first dispatch selects the orb's flight effect and impact effect in that order (SPEC-0054, Orb kinds). These are projectile visuals, not HUD icons, text, or the Square prompt.
- The pair is passed with the effect record's node at +0x40 and a middle argument of -1. The dispatch helper looks the three ids (first, middle, last) up in the effect-definition resource and fills three consecutive effect slots of the node (offsets 0, 0x90 and 0x120 from the node). An id of -1 finds no definition, and a bind without a definition leaves the slot as it was, so the middle slot stays empty: it adds no effect and has no visible role. The start step updates the first two slots once each; the third slot is placed and updated once when the shot ends (High).
- A second routine uses id 0x84F, or 0x45F when the integer at +0x30 is not 2, with an empty middle slot, 0x3DE as the third (impact) id, and the same dispatch helper. It selects the visuals of the shots in the four shared orb slots of the Queen Fyora chamber fight (SPEC-0054, loop B). Its only callers are the three shot spawners, one per shot type (the integer at +0x30): type 0 and type 2 are fired by the Darkest Faerie, type 1 by Queen Fyora (Open question 44). **[High]**
- This is an effect-resource cross-reference; keep the pairings above when reproducing the orb visuals. See SPEC-0054 for the boss attack behavior.

### 20. Book-load sequence and page angle

Confidence: High, including the callback: it walks the book file's chunks (page data, text block, texture set, textures, page models; SPEC-0024, Book records) and then marks the book loaded.

- The sequence record holds a busy flag (+0x240), a requested book id (+0x238), a completion flag (+0x23C), a lifecycle gate (+0x274), and a page angle (+0x278). The 1.2 start value belongs to the page angle, not the lifecycle gate (Layout).
- The completion query is true only when the requested id matches the stored id and the completion flag is set.
- Starting is accepted only when the record is idle. A request for the already-completed id is left alone; starting while busy does nothing. A new request sets the lifecycle gate to 0, clears completion, sets busy, stores the id and sets the page angle to 1.2 radians, then starts an asynchronous book-resource operation with a completion callback.
- The callback parses the loaded book data into its page records when the lifecycle gate still permits it, then clears busy and sets completion. If the book has been closed/reset during the operation (the lifecycle gate is not 0), it runs the reset path instead and then clears busy. Corrected (D657, High): the reset path (the same one the reader's Cross exit runs to unload the book) sets the stored book id to -1, sets the lifecycle gate to 1 and clears the completion flag; it does not leave completion as it was. The late branch never runs in the shipped game: the reader is the only caller of both the request and the reset, and it tests Cross only on passes on which the book is complete, so a Cross press during the load does nothing (High). After an exit no id is stored, so opening any book, even the same one, starts a fresh load and the page angle starts again at 1.2.
- While the book is complete, the frame-loop page driver draws the two pages using the page angle and lowers that angle once per frame-loop pass. It clamps the angle to 0.12 radians. The step is (1.2 - 0.12) / 75 = 0.0144 radians per pass, so the transition takes exactly 75 passes at 60 passes per second, 1.25 s: after 74 steps the angle is 0.1344, and the 75th step lands just below 0.12 and is set to 0.12 (the same count with truncated and with nearest rounding; High). The step is computed from the 1.2 start value, the 0.12 limit and the factor 1/75 (a fixed float, 0.013333334). This is the book page-turn animation described in SPEC-0035 section 6.1, not the HUD's arc-swing or timer-flash elements.

The book request has exactly one caller, the front-end book screen (Open question 45, resolved; High).

### 21. Six-slot effect pool

Confidence: High. This pool is the six icon tweens of section 11.1.

- The pool has six slots of 0x60 bytes each, followed by six consecutive active-flag words (the flag of slot i is the i-th word after the 6 x 0x60 bytes of slot data). Each slot has a key (word at +0x50 of the slot). A query answers whether any active slot holds a given key.
- Allocation: the first slot whose active flag is clear is taken. Its flag is set to 1 and the slot is set up as a fly-in or a fly-out tween (section 11.1); the two allocators differ only in that set-up. When all six slots are active, an error is logged and no tween starts.
- Release by key: the first slot that is active and whose key equals the argument has its active flag cleared. The key is not cleared. If no slot matches, nothing happens.

### 22. Event posts

Confidence: High for the writes and the owner. These are not HUD events: the record is the memory-card manager, and the routines start memory-card jobs (SPEC-0025 owns the card screens and their behaviour). A clean build needs nothing from this section for the HUD.

- Several one-line routines start by getting that record. Four set the word at +0xD04 (a card job is busy) to 1. Two set the word at +0xD14 (the load hand-shake is busy) to 1. Each queues its own task with selector 3 on the shared global task system (SPEC-0026, Main loop, global task step).
- The slot-write starter first tries to begin the write. If that fails, no field changes and no task is queued. If it succeeds, the routine clears +0xD00, sets +0xD04 to 1, stores the write's result number at +0xD10, and queues the task.
- The shared task system runs these selector-3 entries from the main-loop task step. Each task waits for its card job, stores the outcome in the record and clears its busy word; the card wait screen, for example, polls +0xD04 until it is 0.
- Getter routines for the same record read +0xD00, +0xD04, +0xD08, +0xD14, +0xD18 and +0xD1C (High).

### 23. Equipped weapon and shield models (not HUD; see SPEC-0002 and SPEC-0046)

Confidence: High. This is not a HUD element and not a prompt. It is the hero's equipped weapon and shield model loader. It runs near the start of every hero update tick and asks for the models of the selected hero's equipped weapon (weapon index 0 to 15) and shield (0 to 4) and for the Rope Gun; a model that is already in its slot is not loaded again, and nothing is asked for on a tick on which a sound bank is loading. The resource numbers are in SPEC-0002, the draw in SPEC-0046 (Held items and character attachments). Nothing in the HUD depends on it.

### 24. Mote panel (see SPEC-0021)

Confidence: High. This is the Mote panel of SPEC-0021 (the second quick panel). SPEC-0021 holds its cursor table, directions, label, assign rules and timer re-arms. In the HUD tree the panel is group node 392, drawn while the Mote panel is open, with its label text at canvas (30, 404); Mote k's icon shows while it is owned, and its highlight shows while the selection is k. Text of the panel (High; from the tree): the label (node 393, font 0, left aligned) shows the selected Mote's name, not its count, and is blank while the selected Mote is not owned; a second text node of the group (font 1, left aligned) shows the description at (30, 423) and is also blank then; each of the 14 cells has a count text (font 1, centred) that shows the selected Mote's owned count and is drawn only while that cell is selected and the count is above 0. The description node reads the shared item description buffer. The name node reads a buffer of its own that the cursor handler fills with the same name text (up to 31 characters), and the handler also copies the name into the shared item name buffer; with no Mote selected, or a selected Mote that is not owned, the name buffer is set to a single blank and the shared buffers to the fixed empty text. So they are the same text the item screens show (SPEC-0021, Second quick panel and Mote equipping, items 5 and 5c). None of the panel's three texts has a condition of its own beyond the panel's.

### 25. Tor's weapon and shield Mote glow (not HUD; see SPEC-0046)

Confidence: Medium-High. The draw itself belongs to SPEC-0046. This is not a HUD element and not a placement.

- The two routines once listed here start Tor's weapon Mote glow and shield Mote glow. They run when a Mote is put into or taken out of equipment word 2 (weapon) or word 1 (shield), and only while the active hero is hero 0 (Tor).
- Inputs: the Mote index m = Mote id - 160, and the record index = weapon id - 98 (weapon glow; Tor's swords are 98 to 105, so 0 to 7) or shield id - 106 (shield glow; Tor's shields are 106 to 110, so 0 to 4). The glow code has no range test on either index. Its per-draw step also carries other base numbers for hero 1 (111 for the weapon), which are never used because both glows run only for Tor. While a glow is on, each draw compares the index of the weapon or shield Tor now holds with the stored one and switches the glow model if it changed. A negative Mote index (no Mote) stops the glow. **[High]**
- The glow uses registry model 299 + weapon index (weapon) or 307 + shield index (shield). All thirteen models 299 to 311 are registered at boot from the boot item stream (resource 9; 13 models in the 283 to 322 id range), so the glow always has a model to draw (High).
- Colour: row m of the 4-byte RGB rows at 0x2DCA60, one row per Mote id from 160 to 173; for ids 160 to 171 the two Motes of each element pair share a colour; id 172 is grey (120, 120, 120) and id 173 white. Preset alpha: the byte at 0x2DCA58 (64). The draw-time vertex animator replaces alpha with a pulse from 64 to 250 per eligible mesh draw (SPEC-0046).
- Test vector: Fire Mote (160) in Tor's weapon word with weapon id 98 starts glow model 299 with preset colour (255, 0, 0) and preset alpha 64; the draw-time pulse determines rendered alpha. Clearing the word stops the glow.

### 26. No second number format (High)

- The HUD has one caption number format, the formatter of section 15. A second, unpadded formatter exists for text that is built into a sentence (the shop's "I need another" line, SPEC-0022): it writes the decimal digits with a comma before each group of three counted from the right, no padding and no blank cells, and writes nothing at all (an empty string) for a value of 0 or less. On the HUD, the only numbers padded with zeros are the two-digit fields of the timer format (section 13). Outside the HUD, the save picker's date text also pads with zeros (SPEC-0025). No fractional number is formatted as text on any screen of the shipped game: the routines that do it are debugging helpers that nothing calls, or belong to the hidden watch screen, which lists no variables (SPEC-0026). The page tree's value-text draw also has a float format (with a chosen digit count) and a clock-time format, but none of the tree's value-text nodes selects either: they use only the string format, the plain whole-number format (signed decimal, no padding) and the M:SS:CC timer (sections 13 and 39). A clean build needs none of those helpers.

### 27. Three-option cycler (High for the rule; not used in the shipped game)

- The cycler is the front-end handler of the options block word +0x0C (SPEC-0035, the unlabelled three-value option, default 1). It reads the rising-edge menu word, so one press makes one step.
- Order in one pass: first Left (mask 0x8000, D-pad or stick Left): v becomes 2 if v is below 1, else v - 1. Then Right (mask 0x2000): v becomes (v + 1) mod 3. With both pressed in one pass the two steps cancel.
- No table entry, focus item or pointer reaches the handler, so the shipped game never runs it, and the word keeps its default.

### 28. Six-channel update (the effects of the hero's six shot slots; not HUD)

Confidence: High for the update, its call rate and gate; the shot slots themselves are in SPEC-0036 (Hero shot slots).

This is not a HUD element. The hero effect object holds six channels in a row, starting at its offset 0x600 and 0x1C0 bytes apart, one for each of the hero's six shot slots. A channel is a pair of flight effects and an impact effect. When an armed shot is built in slot k, the channel's running effects are detached, all three effects are cleared to "none", and the shot's definitions are bound; an id with no definition leaves its effect at "none". The updater is part of the hero's attack and effect driver: in the main-loop active-hero branch it is called once for the selected hero during that pass, after the hero's regular update and before the global task step. The boot program has one call site of that driver. The branch requires the selected hero record, its motion record and its animation object to be present, with that object's active word set. It sits inside the world branch of the main loop (SPEC-0026 step 8.1.9), which runs only when the game-state code is below 9 and the world is enabled, so the updater does not run on any frozen screen (pause page, item screens, map, journal, options, pickers, book reader, credits, game-over page) and not outside that branch (High). Each update uses the game tick length, 1/60 second (SPEC-0007).

For each channel k in order 0 to 5:
1. If shot slot k is not armed (its armed word is 0), or neither of the channel's two flight effects has a definition bound (each effect keeps the id of its definition, -1 meaning none), the channel is reset: if it had been started, both flight effects are detached and it is marked not started. Nothing else happens. The test is the bound id, not whether particles are alive, so a flight effect whose particles have all expired does not reset the channel. The two flight effects are 0x90 bytes apart; the placing, start and movement steps skip an effect whose id is -1. A third effect behind them is the impact effect; this update never touches it (the shot's own step plays it where the shot ends, SPEC-0036).
2. Otherwise the bound flight effects are placed with the shot's frame (side axis, up axis, direction and position); the pair is started if it was not yet (one update of each effect); and both get the shot's movement for one tick, a vector equal to direction x speed x tick length (1/60 second), as the motion vector of their live spawners.

### 29. Placing a 2D element by canvas pixel

Confidence: High. This is the starter of the third HUD effect slot of section 3 (definition 4001), not a general element placement. Nothing calls it, so it never runs and a clean build may omit it.

1. Given a canvas position (x, y) in pixels, measured from the top-left of the 512 by 448 canvas, first check whether the third effect slot has a live spawner. If it has, nothing is done.
2. Otherwise store the normalised position u = x / 512 and v = y / 448 for that slot. The original multiplies by the reciprocals; the result is the same to rounding.
3. Turn (u, v) into the camera-relative world point of section 3, write it as the effect position, and update the effect with no listener (this last step passes empty arguments; it is the same update the two loss effects use). The per-pass follow step of section 3 then covers this slot too.

Examples: (256, 224) gives (0.5, 0.5); (512, 448) gives (1, 1); (0, 0) gives (0, 0).

### 30. Prompt caption draw

Confidence: High.

This is the per-slot caption draw of the button prompts. Section 33 gives the slots, their writers and when they show; this section gives the draw of one caption.

- Positions. The six slots have fixed caption cells at x (207, 207, 327, 327, 327, 327) and y (395, 418, 395, 418, 395, 418), for slots 0 to 5 (boot data 0x315A78 and 0x315A88). The Square slot (slot 4) is at (327, 395).
- Colour. The caption uses the colour given, or the default caption colour (160, 160, 90, 127) at 0x315A38 when none is given.
- Font and alignment (High). The six prompt captions are drawn with font 1 of the shared font table, the same font that the dialogue box uses for its prompt label (SPEC-0022); the font number is not a HUD record field. The two words at +0x208 and +0x20C of the HUD record are draw-queue context words that the text draw passes through, not font ids. The caption is left-aligned: its cell x is the left edge of the first glyph (alignment mode 0, no centring and no right alignment), and its cell y is the baseline of the line (the glyph quads lie above it). Every text draw then raises an x below 16 to 16, which does not affect the cells above. The price captions of the buy screen use font 0 with right alignment and are a separate draw (SPEC-0050).
- Shown counter. Each slot has its own shown counter. A caption is skipped when its counter is 0 or less. Otherwise its text is drawn at the slot's cell with letter spacing -1 pixel per glyph (each glyph advances the pen by its advance minus 1, as for the dialogue speaker name; SPEC-0022, Text layout and glyph drawing). The same draw serves the two price caption lines, so they are drawn with spacing -1 too, and their right alignment uses the width measured with it (High). The number the text draw returns is added to a running word of the HUD record (+0x20C), and the counter is lowered by 1, even when nothing was drawn.
- The chooser and the other writers of section 33 set the Square counter to 1 (0 to clear) on every tick that an interaction applies. So the caption shows on exactly the ticks it is set. The slot's icon in the HUD tree is drawn while the counter is not 0; since the tree draw comes before the in-play state's caption draw in the same pass (section 1), the icon and the caption show on the same pass.
- Feed petpet uses this ordinary Square-caption path without a custom colour: its caption therefore uses the default (160, 160, 90, 127), alpha 127. Its shown counter is reasserted on eligible chooser passes, and it is suppressed with the other prompts while the quick-item or Mote panel is open (SPEC-0022, SPEC-0047).
- Caption and icon are both skipped while the quick panel or the Mote panel is open.

### 31. On-screen countdown timer (High)

A countdown timer shows a time value in seconds. Level scripts use it for timed hero swaps (SPEC-0039 and SPEC-0041). It has these fields: a visible flag, a running flag, a value (a decimal number of seconds), a limit (a decimal number), a direction (0 counts down; any other value counts up) and a colour.

Host calls:

- Activate(start, limit, direction, colour): value = start; visible on; running on; limit and direction stored. The colour is the one given, or the default colour when none is given: the word at 0x2DD040, (128, 128, 128, 128). The colour setters and the counter's Show use the same default (High).
- Deactivate: visible off. Running and the value are kept. The game makes the same call on its own when play starts from the load screen and whenever the loaded worlds are shut down to leave play (quit from the pause page, the credits and the game-over page), so a running timer does not carry into the next game (High).
- Start and Stop: running on and running off. Visibility and the value are kept.
- GetTimer: returns the value.
- SetTimerColor: sets the colour.

Limit rule: a limit of 0 or more is a floor when counting down and a cap when counting up. A negative limit means there is no limit.

Per tick, only while visible:

1. If running, step by the frame-step word at 0x368FA8, which start-up sets to 1 / ticks per second = 1/60 (float32 0.016666668, the divide rounding to nearest as in SPEC-0008; High). Counting down: value = value - step. Counting up: value = value + step.
2. If running and the limit is 0 or more, clamp: counting down, a value below the limit is set to the limit; counting up, a value above the limit is set to the limit.

The clamp runs only on ticks when the timer is running: a stopped timer is neither stepped nor clamped. Activate does not clamp, so a start value beyond the limit is kept until the first running tick. Counting up with a limit of 0 pins the value at 0.0 from the first running tick (High for the clamp order and the running gate).

While hidden the update does nothing, so the value freezes. Starting or stopping while hidden does not change the value.

The update is run by the in-play state only (section 1). Under game-state code 9 (pause and the other freezing screens) and while a dialogue box is up, it is not run, so the value holds even while the timer is visible and running. During a dialogue box the world and the level scripts keep running, so a scripted time limit does not count down while a box is shown (High).

Secondary element (the counter, auto-hide; High):

- Show(value, duration, colour) stores the value and the colour and sets visible. A duration above 0 replaces the stored duration. A duration of 0 or less keeps the stored one (0 at boot).
- The counter is drawn while it is visible and the stored duration is not 0.
- Each in-play tick while it is visible and the duration is above 0: duration = duration - 1/60. When it goes below 0, it is set to 0 and visible is cleared.
- So Show with a duration of 0 at boot, or after an expiry, sets visible but draws nothing.
- DeactivateCounter clears visible. A slot load from the load screen and a game-over Continue also clear it, because their hero reset after applying the slot makes the same call (SPEC-0055, section 4). Apart from those and the expiry nothing clears it: no pause or HUD reset does (High).
- No level module shows the counter, so it never appears in the shipped game (High).

Test vectors (synthetic):

- Activate(50, 0, counting down), then 60 ticks while visible and running: value about 49.0 (48.99979 with truncated single-precision steps; the text shows 0:49:00).
- The same timer after 3000 ticks in total: value 0.0, and it stays at 0.0.
- Activate(12.5, 0, counting down), then Deactivate, then 600 ticks: value stays 12.5.
- Activate(30.0, 0, counting down), Stop, then 120 ticks: value stays 30.0.

- Activate(0, 600, counting up), 60 ticks while visible and running: value about 1.0 (0.9999993). The truncated additions fall behind: after 36,000 ticks the value is 599.868, and it reaches the cap 600.0 on tick 36,008 and stays there.
- Activate(0, 0, counting up): the value is 0.0 on every tick (the cap is 0). A level script uses this call.
- Activate(5, 0, counting up), Stop, 120 ticks: value 5.0 (no step and no clamp while stopped). Start, then 1 tick: value 0.0 (5 + 1/60 is above the cap 0).
- Activate(5, -1, counting up), 60 ticks: value about 6.0 (5.99998 with truncated additions; a negative limit means no cap).

Confidence: High for the limit rule, the freeze rule, the clamp order, the running gate on the clamp, the step size, the default colour and the secondary element.

### 32. Low-health warning (sound only)

Confidence: High.

- Each hero update tick (SPEC-0040), using the active hero's own values: if float(health current) < float(health maximum) x 0.15, play cue 0x9D (157) and set C = 240. Then, independently, if pool current < pool maximum x 0.15, play cue 0x9E (158) and set C = 240.
- Both cues are requested with the do-not-restart flag (SPEC-0031): a tick on which the same cue is still sounding starts nothing, so each warning repeats end to end for as long as its value stays low and never stacks. C is set on every such tick all the same. The test runs after the tick's own regeneration has been added, and it has no test for a dead hero, so it goes on at 0 health while the hero's update runs. **[High]**
- Cue 158 is the magic-pool warning, not a second hero's health warning. The rule is the same for both heroes.
- The bars get no low-health visual. Setting C alone keeps the bar update running but does not keep the bars drawn (group 0x31 also needs G0; section 4).
- A maximum of 0 gives no warning (0 is not below 0).

### 33. Button prompts

Confidence: High.

- The HUD tree has six button-prompt slots: L1, L2, R1, R2, Square and Cross icons, stacked around x 295, y 371 to 400, each with a caption at x 207 or 327, y 395 or 418 (exact cells and the default caption colour in section 30). Each slot has a caption text and a shown count. The in-play front-end state reaches the six captions and the six counts through two tables of six entries (data addresses 0x315A98 for the captions and 0x315AB0 for the counts).
- Only the Square slot (slot 4) has a live writer. Its caption buffer is at data address 0x37C060 and its shown count at 0x2DCD40. The setter copies the caption text and sets the count to 1; setting the caption to nothing sets the count to 0 (hidden). The setters of the other five slots (and of two spare caption buffers that no slot table lists) have no caller, no table entry and no module that names them, so those slots are never given a caption and never shown (High). One count word, the Cross slot's, is also used as a plain flag by the map page and the quest journal: each clears it on every pass and sets it to 1 while its Cross hint applies, with the caption staying empty. Opening the pause page or the item screens and starting play from the load screen clear it, but a Triangle return from the map or the journal does not, so when the hint applied on the last map or journal pass, the first in-play pass after the return shows the HUD's Cross icon once: that pass draws the page tree with the word still 1, then draws the empty caption, which lowers the word to 0 (High; a one-frame effect that may be omitted).
- Draw rule (the caption draw of section 30): once per pass, after the world update, the in-play state draws each slot whose count is above 0 and lowers that count by 1 after drawing. The slot's icon, drawn by the tree earlier in the same pass, shows on the same pass. So a caption is visible only on passes in which something set it during that pass; a caption set on pass n is drawn on pass n and is gone on pass n + 1 unless it is set again. Every writer therefore sets its caption again on each tick it wants it shown.
- When several writers set the Square caption in one pass, the last one wins. Writers, in their order within a pass: the save-point step ("Save Game", label 25; SPEC-0025) in the region tick; the hero's world interaction chooser (SPEC-0022: Talk, Buy, the state labels, the door prompt, Feed petpet, Read Book and others) and the walk states ("Grab Wall", label 21) in the hero update (the item ask-about step in the hero's contact pass would write "What's this?", label 9, but it never does on disc; SPEC-0030 section 3); level scripts (DisplaySquareButtonContext, SPEC-0030 row 96) and the chest press thread ("Open", context 6; SPEC-0048). Both of those run in the world's script step (SPEC-0026 main loop step 8.1.12: script threads and trigger callbacks), after the region tick (8.1.3) and the hero update (8.1.9) and before the front end draws the captions (step 14) in the same pass. So a script's Square caption overrides the save-point and hero-chooser captions set earlier in that pass (last writer wins), and the chest thread, which skips its prompt whenever a Square caption is already set, yields to every hero and region caption of that pass (High). Captions are table-13 labels (SPEC-0024) or the purchase text.
- While the quick panel or the Mote panel is open, the captions and icons are not drawn and the counts are not lowered.

### 34. Item screens and NeoPoints

Confidence: High.

- The item-screen tab states (front-end states 8, 9 and 10; SPEC-0035 section 14.1) draw the bar group 0x31 with the draw offset set to (60, 23) on its top node, and clear the offset afterwards. This offset applies only on the item screens; the in-play HUD is drawn with no offset.
- These states set G0, G1 and C to 240 on every tick, so the bars are always shown there.
- Each of the three states draws, besides the bar group, two element groups straight from the HUD tree: element 0xBF and a tab group of its own (0xC2 for the two item-tab states, drawn before 0xBF; 0xC0 for the charms state, drawn after 0xBF). Element 0xBF is the whole item-screen side panel, not only the balance: it holds the NeoPoints block (a centred label at (102, 324) and a centred value text 18 px lower, at y 342), the equipped-item strip 0xBE (a child at (91, 113) with three 64 by 64 icons at offsets (0, 0), (2, 61) and (0, 122); section 11), a sub-group 0xC1 at (100, 305), a two-line text pair at (63, 388) and a pair of 60 by 42 edge sprites. Drawing 0xBF therefore draws 0xBE with it. The top node of 0xBF is gated by predicate slot 12, which is always 0, so only these direct draws show it (High).
- Each item-screen tick formats the party balance (party word +0x14) with the 9-cell formatter of section 15 into the buffer at 0x2DCC68. The value-text node under element 0xBF shows that buffer as a string (variable 0). There is no count-up or roll-up. The buffer is written after the group is drawn, so the number shown is always one pass old: a change shows one pass late, and the first pass of a visit shows whatever text the buffer last held. The price caption writes its line 1 into the same buffer, so that text can be a price; before any use it is the boot text "  200,000" (High).
- There is no NeoPoints counter in play. The balance is shown only there and as line 2 of the buy-price caption (SPEC-0050). Coin gains show as a running total on caption line 1 for 180 passes (SPEC-0035 section 15.2; SPEC-0021, Neopoints, Display). While that line's counter is above 0 and both quick panels are closed, a small 3D coin spins to the left of the number, centred at 0.65 of the screen width and 0.24 of its height, about canvas (333, 107). It is drawn with the world pass, not on the HUD page (SPEC-0035 section 15.2). It also shows beside the price while a buy prompt is up, because the prompt uses the same line. (High)

### 35. Loading spinner

Confidence: High for the art, the frame grid, the rate, the position, the draw order and the three busy conditions (all three re-read in the game code 2026-12-07: the slot's test is the boundary pair, or the transition-busy test with the fade above 100, or flag A; the transition-busy test is the world-buffer and region-slot load test, or any of the four read channels at state 2, or a nonzero disc-request word).

- The HUD page has a spinner group (predicate slot 61, mode 2: drawn while the slot's result is true) holding one sprite. The sprite is 25 by 30 pixels with its top-left corner at canvas (256, 371), no alignment shift. Colour neutral (128, 128, 128, 128). It has no element id and no text.
- Art: a sheet of 10 frames, 5 columns by 2 rows of 25 by 30 cells. Frame f is at column f mod 5 and row f div 5. The frame is not set by any code. The sprite draw itself advances it: every draw adds 1 to the sprite's counter, and when the counter reaches the sprite's rate (2) the counter returns to 0 and the frame rises by 1. After frame 9 the frame returns to frame 0, forever (the loop flag is set and the repeat limit is 0). So the spinner turns through its 10 frames in 20 draws: 3 turns per second at 60 passes per second. A hidden sprite is not drawn and does not advance. Frame, counter and repeat count are set to 0 when the HUD page becomes current (every sprite of a page is reset on page entry).
- The spinner is shown while any of these holds (slot 61):
  1. Boundary wait: the boundary-contact word and the load-busy word are both set (the two flags that give game-state code 9 in SPEC-0026, Boundary wait).
  2. Something is loading, and the screen fade's alpha is above 100 of 128 (the fade is nearly opaque; the test is strictly above 100.0). "Something is loading" is true when any of these holds: any of the three world buffers, or the embedded region block or a region slot of one of them, is loading; any of the loader's four asynchronous read channels is busy (channel state 2); or the disc request object is not idle (its state word is nonzero). The same busy test as the load-busy word of condition 1 is not used here; this test is wider (High for the three parts).
  3. The exterior replacement load's fade-out phase: the game object's flag A (SPEC-0026, Flags, timers and six-pass rules) is nonzero (the test is the flag alone; the accumulator is not part of it), which lasts from the load request until the flag is cleared (the accumulator reaching 0.1 s, about 7 passes, is the SPEC-0026 rule for clearing it).
- The slot's test is exactly these three terms joined by "or" (condition 2 is the busy test and the fade test joined by "and"). A fourth term in the slot, "flag word set and a timer at or above 0.1 s", is only looked at when flag A is zero, and then it can never hold on its own, so it adds nothing (High). The fade test is the screen fade's alpha value compared strictly above 100.0; the four read channels of condition 2 are four consecutive 32-byte records, each tested for the busy state.
- The HUD page is drawn last in the frame, over the screen fade and the letterbox bars (SPEC-0046, step 12), so the spinner is visible on top of the black fade of a door or area load. It draws no text and no progress.
- Reproduce: draw the sprite whenever the condition holds, with the frame stepping every second draw. The three conditions are now fully specified; a rewrite that has no separate disc request object treats that part as a load in progress and keeps the rest as written.
- Test vector: the spinner is first drawn on pass 0 with frame 0; frame 1 is drawn on passes 2 and 3; frame 9 on passes 18 and 19; frame 0 again on pass 20. Cell of frame 7: column 2, row 1, texel origin (50, 30).

### 36. Item feedback is not a HUD element

Confidence: High that no HUD node shows it; the showcase itself is specified in SPEC-0021 (Item showcase).

- A new item (world pickup with the quiet flag clear; a script or dialogue grant whose popup flag is set, which starts the showcase with the quiet flag set; the pickup give path, which also sets the quiet flag; these are the only three starters of the showcase, High) is announced by the item showcase. A shop purchase runs the world pickup routine on the shop item, so a bought item is announced exactly like a picked-up one, with the quiet flag clear (corrected; High). The showcase is either a spinning item model that grows near the screen centre and slides toward the upper right (High; modes 1 to 3: grow, hold 1.3 s, shrink; coins and Tal use only a small grow and shrink), or, for an idle hero and a pickup that is not quiet, when the item has a line of text for this find (the first-find line on a first find, the repeat line otherwise, or the flag pair; SPEC-0021, Item showcase), the hero's pose and the line in the dialogue box, with the item model floating above the hero (mode 4). For the hero's own sword or wand, Tor's shield and the hero's own armour or dress the floating model is hidden at once (SPEC-0021, Item showcase). Script grants with the popup flag are quiet and always show the small spinning form; a find that is quiet or happens while the hero is busy still counts as found. The showcase draws with the world, not on the HUD page, and it neither re-arms nor moves any HUD element (the inventory add itself can re-arm the timers, section 4).
- Lines of text: table 0 of the design tables (SPEC-0024) holds the line. The row's first pointer (+0x24) is the first-find line and its second pointer (+0x28) is the repeat line; the choice uses the per-item obtained count that the save file keeps (SPEC-0025, Count table: one byte per item id 0 to 190, raised by 1 at every popup start of either form, quiet or not, so it is not the number the party holds), where "first find" means the count is below 1 before this find. When the chosen pointer is absent, the row's progress-flag id (+0x1C) selects the alternate pointer (+0x2C when the flag is clear, +0x30 when set). 153 of the 181 rows have at least one line. The lines are the hero's spoken reactions in the dialogue box with the speaker name "Tor" or "Roberta" (High).
- Neopoints: a coin shows the showcase in its small form and plays cue 0xA5. No wallet balance or counter appears on the HUD page in play; the only number is the running total of the coin gains on price caption line 1 for 180 passes (section 34; SPEC-0035 section 15.2). The balance can only be read on the item screens (section 34) and in the buy caption (SPEC-0050).
- Stat-up items: the showcase and cue 0x9F; the hero-voice stinger the add requests (37 or 61) is outside the player's range of 0 to 18, so no voice plays (SPEC-0021); the bars re-arm through the health and pool accessors (section 4), so the lengthened bar appears with its normal 4 s fade. There is no level number, experience bar or "level up" text in the shipped game.

### 37. Petpet panel (nodes under the panel group with predicate 38, argument 255)

Confidence: High.

- The panel is drawn while a recognised petpet is active (SPEC-0047 slot 38). The meter (section 7) and its caps are always part of the panel: left cap (108, 56), middle (117, 56) 64 by 20, right cap (176, 56) 16 by 20, gloss strip (118, 63) 32 by 4, fill (114, 61) 9 high with colour (200, 10, 10, 128) and an x scale of about 1.11. The 15 tick marks (5 by 8 each, one every 4 pixels from x 119) are gated by slot 39, which is always false, so they never draw. The monster bar's four tick marks are gated by slot 40, also always false.
- One portrait group per kind, drawn at (78, 59), 32 by 32, when the active kind equals the group's argument, with the ability icons (16 by 16) at y 75 beginning at x 110:

| Pet kind | Portrait | Ability icons |
| --- | --- | --- |
| 0 | Doggle fox | damage (110) |
| 1 | Gallion | armour (110) |
| 3 | Meowclops | magic-add (110) |
| 6 | Noil | health (110) |
| 7 | Turmac | health (110), magic-add (126), armour (142), damage (158) |
| 8 | none: the panel would show the meter only (kind 8 is never live; see below) | none |

  The kind numbers are those of SPEC-0047. The kind the panel tests is read from the live petpet's own package record id and mapped through the primary id table only (ids 450, 703, 1314, 1460, 2090 and 2094 give kinds 0, 1, 3, 6, 7 and 8; every other id, and no live petpet, gives -1). The four ids of the second table (805, 1350, 1368 and 2335, kinds 2, 4, 5 and 9) are never mapped by this test, so those kinds can never make the panel or any portrait group show. They also cannot become the live petpet: activation (by feeding a wild petpet or by the scene-start restore of a saved type) maps through the same primary table and spawns nothing for an unmapped id, and it only loads the packages of the primary kinds, so the packages of kinds 2, 4, 5 and 9 are never loaded in play (High; SPEC-0047, Pet type id to kind and Acquisition). Kind 8 would match the argument-255 panel but no portrait group has argument 8; in play it is never live either, because the package that id 2094 loads carries id 2090, so such a petpet reads as kind 7 and shows the Turmac group (SPEC-0047, Kind 8 note).
- The portrait art of kinds 6 and 1 carries a node animation (class 4) that never starts (section 7.2).

### 38. Equipment panels (Mote sockets)

Confidence: High for contents, gates and the Mote icon placement.

- The three panels at y = 106 (0x1C), 166 (0x1D) and 226 (0x1E) are the sockets for the weapon Mote (hero word 2), the armour Mote (word 0) and the shield Mote (word 1) in that order from the top. Each panel has a ring (66.7 by 76.8 at (434, y)), an inner disc (50.4 by 57.6 at (442, y + 9)), the hero's equipment icon (36.4 by 42, top-left (461, y); Tor: sword, armour, shield; Roberta: wand, robe, magic shield; chosen by slots 14 and 52) and, when the slot's count is above 0, the Mote icon and the count. The draw order differs between the panels (disc tree, High). Weapon panel 0x1C: ring, disc, equipment icon, Mote icon, count, so the Mote icon lies over the equipment icon where they overlap (x 461 to 475). Armour panel 0x1D and shield panel 0x1E: ring, disc, Mote icon, count, equipment icon, so there the equipment icon lies over the Mote icon.
- The three slots hold Mote ids (160 to 173) or -1. The count is the remaining charge of that Mote (100 when new; SPEC-0021, Mote charge). A slot with -1 or a charge of 0 draws no Mote icon and no count; the ring and the equipment icon still draw while the panel is visible.
- The Mote icon is the icon of Mote k = id - 160 taken from the Mote icon list (the key 0xBA node's k-th child), drawn 32 by 32 centred on x = 459 (left edge 443) with its top at y + 20 (High). The in-play icon node is not fixed on the disc: its sprite asset is overwritten at run time with the sprite of Mote k from the Mote icon list (the same swap as the Charms tab overlay, SPEC-0035 G.13 Slot overlay; done on every in-play pass and on hero swap, for words whose count is above 0; the disc's fixed Fire Mote sprite is never shown; the fly-in moves this icon node and the fly-out moves the third copy with the old Mote's sprite, section 11.1; High, from the game code, not run in the original). The icon is an absolute-placed sprite node (it ignores its parent group's offset) whose own position is (459, y + 20) with centre alignment, in all three panels (y + 20 = 126, 186, 246); an earlier reading of 443 as the centre was wrong by 16 pixels. The same group holds two more copies of the icon: one that is never shown (it comes second in tree order) and one shown only while an icon tween is live for that slot (it comes third; section 11.1); the static icon is shown while the slot's item count is above 0. Test vector: panel 0x1C (weapon Mote), Mote id 160 (k = 0): the icon covers x 443 to 475 and y 126 to 158. The count is drawn as plain decimal in font 1, centred on x = 459 with its baseline at y + 60 (High; see the note under the anchor table).
- Visibility: panel 0x1D when its timer is above 0; 0x1C when its timer is above 0 and the hero owns a category-1 item (weapon or wand); 0x1E when its timer is above 0 and the hero owns a category-2 item (shield). The timers are the 240-tick equipment timers of section 4 (Mote charge spending, equipping, L3, the Mote panel being open).
- The panels are drawn under the group with predicate 56 (always true), after the selected item panel and before the hero-swap portraits.

### 39. Value texts: fonts, anchors and colours

Confidence: High. The baselines follow from the draw: a value text is drawn by the same line-run routine as every other text, whose first baseline is the node's transformed y.

| Text | Font | Align | Anchor (canvas) | Format |
| --- | --- | --- | --- | --- |
| Selected item count (0x15) | 1 | centred | (64, 72) | decimal, no padding |
| Quick cross counts | 1 | centred | (184, 226), (133, 169), (84, 226), (138, 286) | decimal |
| Equipment panel counts | 1 | centred | (459, 166), (459, 226), (459, 286) | decimal |
| Monster name (0x32) | 1 | left | (75, 407) | string, 31 characters at most |
| Countdown timer (0xD8) | 0 | right | right edge at x 436, baseline y 77 | M:SS:CC |
| Counter (0xD9) | 0 | right | right edge at x 437, baseline y 77 | decimal |
| Mote panel label (node 393) | 0 | left | (30, 404) | string |

- All texts have colour (128, 128, 128, 128) on disc (neutral); the countdown texts take the stored script colour each pass (section 13) and everything under a faded group takes the group's alpha (section 4). The y of a text node is the baseline of its first line (SPEC-0022).
- Fonts 0 and 1 are fonts 0 and 1 of the shared font table (SPEC-0003, SPEC-0022).
- Centring rule (High): a value text measures its current string and stores the measured width in the node before the alignment shift, so a centred count is centred on its real text at the node's position after the parent offsets (the stored width on disc plays no part). The anchors above are those positions; an earlier version of this table subtracted half of the stored width and so was 4 to 8 pixels left of the real centre. A right-aligned text (the timer and counter) ends at its stated x. Test vector: a count of 5 in the equipment panel at y = 106 is a single glyph centred on x = 459 with its baseline at y 166.

## Screen build guide

Confidence: High unless a line says otherwise. This guide assembles the sections above into what a port builds. Sizes and positions are canvas pixels (512 by 448, y down).

### G1. The in-play HUD overlay

- Opens: whenever front-end state 11 is the current page, i.e. all normal play (SPEC-0035 section 6). It is not a screen the player enters; it is the base page that pause, items, map, journal, dialogue and the other pages replace and return to.
- Closes: the pause page (Select, or the controller removed), the item screens (Start; both openers play cue 0x94), the map (D-pad Left) and journal (D-pad Right; both play cue 0x9A), the box host (dialogue), the book reader, the game-over page and the credits replace it. Each return to play re-arms nothing; timers resume from where they stopped, except that the resets of section 4.1 (pause, item screens, camera plays and the others listed there) zero them.
- Inputs read by the in-play handler itself: Start and Select (and the controller-removed state), the hero-swap chord and D-pad Left and Right (section 1, steps 1 and 9). L3 (pressed: shows everything for 4 s; sections 4 and 9) is read by the hero update (SPEC-0033), not by the handler. Quick-item and Mote panels are driven by SPEC-0021; the HUD only draws them.
- Sounds: the opener cues above (0x94 and 0x9A) and the low-health cues 0x9D and 0x9E (section 32). The HUD elements themselves are silent.

### G2. Per pass

1. The page tree is drawn (pre-order, G3), using the values the handler stored on the previous pass (one-pass lag, section 1).
2. The handler runs in the order of section 1: page-change gates; counts; bar update; group fades; prompt captions and price caption (text drawn in this same pass); dialogue gate; script messages; panel hold and map or journal keys; hint, journal icon, petpet meter; quick-cross and item icons and tweens; swing, countdown texts, monster bar.
3. The HUD page is drawn last in the frame, over the world, the screen fade and the letterbox bars (SPEC-0046 step 12).

### G3. Elements in draw order

Each row is a group or sprite of the page tree, in the order the page draws them (parents before children, children in order). "Gate" is the node's predicate slot (SPEC-0035 section 9c) or the timer that decides drawing.

| # | Element | Gate | Position and size | Colour or alpha |
| --- | --- | --- | --- | --- |
| 1 | Prompt icons L1, R1 (295, 380), L2, R2 (295, 400), all 32 by 16; Square (295, 371) and Cross (295, 392), 32 by 32 | slots 21 to 26, each true when the quick panel and the Mote panel are both closed and its own shown counter is not 0 (slot 21 counter of caption 0, 23 of caption 1, 22 of caption 2, 24 of caption 3, 25 of caption 4 = Square, 26 of caption 5 = Cross); during play only the Square counter is ever set (the other five setters have no caller; the map and journal pages set the Cross counter to 1 for their own prompt icons, and two front-end reset routines clear all six) | as listed | neutral |
| 2 | Reticle 0x0C | slot 27, always false | (237, 200) 38 by 48 | never drawn |
| 3 | Quick-item cross: four 32 by 32 arc pieces that join the cells (art UL, UR, LL and LR circle; top-left corners (67, 148), (133, 146), (66, 224) and (135, 224), neutral colour), then the cells in the order right, up, left, down, each with its disc, rings, highlight, icon, count and effect icons (section 11.2, Cell discs), then the name, description and button hints (section 11.2) | slot 32 (quick panel open, camera mode 0) | sections 11 and 11.2 | as on disc |
| 4 | Mote panel (node 392) with its text and hints (section 11.2) | slot 37 (Mote panel open, camera mode 0) | section 11.2; SPEC-0021, Second quick panel and Mote equipping | as on disc |
| 5 | Petpet panel (section 37) | slot 38, arg 255 | portrait (78, 59); meter (108..192, 56) | meter fill alpha 128 or 0 |
| 6 | Monster bar 0x24 (section 10) | slot 41 | name plate y 387; frame y 408; fill (58, 413) | alpha 128 down to 4 |
| 7 | Bars group 0x31: health fill 0x01, Tor dividers, Roberta dividers, gloss, frame group 0x3B (left cap, right cap 0x06, middle 0x07); then the pool 17 px lower in a different order: fill 0x02, left cap, right cap 0x08, middle 0x09, Tor dividers, Roberta dividers, gloss | group slot 48; health set slot 44; pool set slot 47; dividers slots 42, 43, 45, 46 | health origin (71, 19); sizes in section 3 | fill (135, 30, 30) / (30, 30, 200), frame neutral or pulse tint; alpha from the timers |
| 8 | Selected item panel 0x30: ring (15, 21), discs, icon 0xA0 (22, 25) 41.6 px, count 0x15 centred at (64, 72), effect icons (26, 57) and (40, 65) | slot 51; icon slot 49; effect icons slot 50 | as listed | alpha from G1 |
| 9 | Equipment panels 0x1C, 0x1D, 0x1E (section 38) | slots 53, 54, 55 | y = 106, 166, 226 | alpha from G2, G3, G4 |
| 10 | Hero-swap portraits (pivot 0x29, groups 0x2A and 0x2B) | slot 60 | around (437, 17), 56 by 64 | section 12 |
| 11 | Loading spinner (section 35) | slot 61 | (256, 371) 25 by 30 | neutral |
| 12 | D-pad hint 0xBB | slot 62 | (16, 304) 128 by 128 | (128, 128, 128, alpha) with alpha 32 to 128 (section 9) |
| 13 | Countdown texts 0xD8, 0xD9 | slots 63, 64 | right edges 436 and 437, baseline 77 | stored script colour |
| 14 | Journal icon 0xDF | slot 65 | (99, 349) 36 by 36 | alpha 0 to 128 (section 8) |
| after | Text drawn by the handler: Square caption (327, 395) font 1; price caption lines (SPEC-0035 section 15.2: font 0, right edge x 410, y 115 and 140). Both with letter spacing -1 | counters | section 30 | caption (160, 160, 90, 127); price lines as in SPEC-0035 15.2 |

Order inside the bars group (disc tree, High). Health: fill, both heroes' dividers, gloss strip, then the frame group (left cap, right cap, middle), so the health frame is drawn over the fill, the dividers and the gloss. Pool: fill, left cap, right cap, middle, then both dividers sets, then the gloss strip, so on the pool bar the dividers and the gloss are drawn over the frame.

### G4. What is on screen in each situation

| Situation | Drawn |
| --- | --- |
| Idle, all timers 0, no petpet | D-pad hint at alpha 32 only. |
| Any health or pool change, L3, quick item select or use | Bars and item panel for 4 s; equipment panels as their timers dictate; hint at alpha 128 only after L3. A Mote equip or a Mote charge use sets only its equipment panel's timer, not the bars (section 4). |
| Petpet active | Petpet panel at all times while active (no timer). |
| Enemy hit | Monster bar for 10 s after the last hit (1 s after the target's health reaches 0), hiding the D-pad hint and the journal icon. |
| Quick-item panel open | Cross with counts, item text and hints; bars and item panel held at full alpha (equipment panels follow their own timers); prompts, D-pad hint, monster bar and journal icon hidden. |
| Mote panel open | Mote panel; the equipment panels held at full alpha (under their ownership gates); bars and item panel follow their own timers; prompts, D-pad hint and journal icon hidden; the monster bar still shows. |
| Letterbox or fade busy | Monster bar, D-pad hint and journal icon hidden; the bars are not gated by it. |
| Scripted camera play, sealed chest, treasure dig | HUD reset at the start: bars, item and equipment panels and monster bar gone until re-armed. |
| Dialogue box open | No HUD at all; timers stand still. |
| Pause, items, map, journal | A different page; timers zeroed on pause and items. |
| Load in progress | Spinner (section 35). |
| Hero swap | Portrait swing for 32 passes plus a hold of 120 (accepted) or 240 (refused) passes, only while the swap mode is 2. |
| Scripted timer | Timer text, right-aligned, from Activate until Deactivate. |

### G5. Worked examples

Example 1, damage. Tor at 150 of 150 health and 90 of 90 pool, all timers 0, a 30-point hit applied in the world update of pass 0.
- Pass 0, world update: health 120. The health accessor sets the change timer C to 240.
- Pass 0, front end (the same pass, after the world update; SPEC-0026 main loop step 14). The tree is drawn first, still with the idle values, so only the D-pad hint shows (alpha 32). Then the handler runs: C is not 0, so the bar update runs. Health 120 differs from the cached 150, so C, G0 and G1 are set to 240. The health fell, so the red pulse starts and already advances once: ramp 0.05, frame tint (132, 122, 122, 128). L = 100 so the middle stays 94 wide at x 80 and the right cap at x 168; F = trunc(120 x 0.6666667) = 80, so the fill is 76 to 156. Alpha 128 is pushed to group 0x31 and C becomes 239. The fades then push alpha 128 to the item panel (G1 239) and the bars group (G0 239). The loss effect point is derived from the previous fill's right end (176, 28.5), normalised (0.344, 0.064), and the health-loss effect (definition 4002) starts there when its slot has no live spawner. The hit cue belongs to combat (SPEC-0036).
- Pass 1: the bars are drawn for the first time: fill 80 px, frame tinted, item panel ring visible, the pool bar 17 px below with a 60 px fill (pool 90: L = 60, F = 60; its frame middle is 54 wide).
- Tint as drawn: pass 10 (164, 64, 64, 128), pass 20 (200, 0, 0, 128), pass 40 (132, 122, 122, 128), pass 41 neutral again (section 2).
- Alpha: the handler of pass n pushes alpha(240 - n). Passes 0 to 210 push 128; pass 211 pushes 123, pass 225 pushes 64 (value 15), pass 239 pushes 4 (value 1) and leaves G0 = 0. Each pushed value is seen on the next pass's draw, so the bars first fade on pass 212, the last drawn value is 8 on pass 239, and from pass 240 the bars are not drawn (the value 4 is never seen). Equipment panels stay hidden unless their own timers were set. **[High]**

Example 2, L3 on an idle HUD (hero Tor with a sword and a shield, D = 0). On pass 0 L3 sets C, G0 to G4 and D to 240. Pass 1 onward: bars, item panel and the three panels (the sword and shield panels because Tor owns a weapon and a shield), the D-pad hint at alpha 128. D falls by 1 on every pass: at D = 29 the alpha is 125 (the round of 29 x 96 x 0.033333335 + 32 = 124.8), at D = 1 it is 35, and at D = 0 the faint hint stays at 32 for good.

Example 3, boss. A boss with maximum health 600 and a name 90 pixels wide is hit on pass 0 and has 300 left. The take-hit arms the bar: T = 600, name copied, layout run. Frame width: trunc(600 / 1.5 + 1) = 401, limited to 250, and at least 90 + 24 = 114, so 250. Fill: 250 / 600 = 0.41666666; x 300 gives 124.99999 after truncation; +1.0; so 125 px. Pieces: frame left cap (51, 408); middle (62, 408) 250 wide; right cap x = 62 + 250 - 5 = 307; fill (58, 413) 125 by 9, x scale 1.0; name plate left piece (60, 387), centre piece (77, 387) 90 wide, right piece x = 77 + 90 - 5 = 162; name text baseline (75, 407). With the hit on pass 0 as in section 10's vectors, T is 599 after pass 0: alpha 128 until T is 30 (pass 569), 123 on pass 570, and hidden when T reaches 0 on pass 599. The D-pad hint is hidden for all of it. A further hit on pass 100 sets T back to 600 and re-reads health.

Example 4, area load through an exit. The hero reaches an exit that starts an exterior replacement load with a fade. Pass 0: the load handler, which runs after the front end in the main loop (SPEC-0026 step 22), starts the 6-pass fade-out and sets flag A, so the spinner is drawn from pass 1 on top of the darkening world. It shows frame 0 if it has not been drawn since the HUD page became current, and otherwise continues from the frame where it last stopped (section 35). The fade reaches alpha 128 after 6 passes. At about pass 7 flag A is cleared and the load starts; the spinner stays through condition 2 while anything is loading. It disappears as soon as nothing is loading, normally when the load finishes, although the screen then stays covered for at least the six settle passes of flag B before the 5-pass fade-in (SPEC-0026; Medium-High that no read of the wider busy test is still running by then). If something is still loading when the fade-in starts, the spinner stays only while the fade alpha is above 100. The HUD bars are not affected.

Example 5, item pickup. Roberta collects a Purple Juppie (never found before) while idle. Within the same pass the showcase starts; the item has a first-find line, so the mode is 4: the hero strikes the pose (SPEC-0021), the model hovers 2.8 units above and 1.1 ahead of her, the line is shown in the dialogue box, so the HUD page is replaced by the box host while the box is open (section 4.1) and the HUD timers stand still. The HUD page returns as soon as the player closes the box and its timers resume. The showcase itself (camera, pose, floating model and held control) ends only when the box is closed and at least 2 s have passed since the text was shown, so a box closed sooner leaves the HUD on screen for the rest of that time. The showcase does not reset the HUD. If item 149 is her selected-item marker, the add has already set C, G0 and G1 to 240, and they show when the box closes (section 4). A coin pickup instead draws the small showcase model for about 0.43 s (grow 0.27 s, shrink 0.16 s), plays cue 0xA5, re-arms no HUD timer and shows the coin total on price caption line 1 for 180 passes (section 34). No coin item has a text line, so a coin never gets the full form.

### G6. Edge cases for the whole overlay

- Page entry: the first pass after the page becomes current draws the tree with the colours the previous run left (only the very first entry after start-up uses the disc colours, including a D-pad hint at alpha 128 for one pass; ignore that pass).
- Controller removed: the in-play state hands over to the pause page (SPEC-0033) and the HUD is not drawn. While the pause is blocked (section 1, step 1) the HUD stays and the controller message box is drawn over it.
- Both heroes: the HUD always shows the selected hero's bars and panels, the idle hero's state appears only in the swing portraits.
- Act changes: the act-start step itself does not touch the HUD timers; no act change passes through the load screen. The full reset of section 4.1 (all timers 0, change timer -1, three groups at alpha 0) has one caller, the load of a save slot from the load screen, so a new game does not run it either; the camera plays and chest or dig starts run the lighter reset of section 4.1; and the four watched-value caches are never reset by either (High).
- Memory card missing or full: not a HUD matter (SPEC-0025 save page).
- Fully zero maximum health: L = 0, the middle is -6 wide (see the next point for how a width at or below zero is drawn).
- Drawing a sprite whose width or height is zero or negative (High for the code, read 2026-12-07; the hardware outcome of a reversed quad can only be decided on hardware). The sprite draw takes the two screen corners as the node origin and the origin plus the signed width and height, each rounded half away from zero to a whole pixel; the texture window comes from the absolute values of the width and height, so a negative size never changes which texture cell is sampled. A zero width or height gives two equal coordinates, a quad of no area that shows nothing. For a negative size the second corner lies left of or above the first; whether the graphics synthesiser then draws a mirrored picture or nothing is the one point only a run on hardware can decide. Default if unresolved (rewrite choice): draw nothing for a width or height of zero or less (the case arises only for the frame middle at maximum 0 and for a negative current value, neither of which occurs on disc).

### G7. Guess points settled in this guide

- Where the HUD lies relative to the fade (above), the idle content (faint D-pad), the equipment panel contents (Mote socket and charge), the fonts of all value texts, the petpet portrait per kind, the spinner and the absence of banners are settled above. The Mote icon placement in the equipment panels is settled in section 38. The screen position of the item showcase is in SPEC-0021 (Item showcase, Draw).

## Edge cases and error handling

- A health change in either direction re-arms the timers. A health gain never starts the red pulse or the loss response, but it does re-arm the timers.
- A health loss starts the red pulse even if the hero is poisoned. A poisoned hero sees green only on ticks with no health loss and no running pulse.
- A pool maximum of 0 leaves the pool bar hidden and its layout skipped, but the timers still react to the pool values.
- Maximum values can be 0 for the health bar as well. L is then 0, so the frame middle is -6 wide (how a negative width draws: see Screen build guide, G6; it does not occur on disc).
- Bar current above its maximum: the fill is longer than the frame (no clamp). A negative current gives a negative fill width; the draw takes its corners and texture window as described in G6 (the mirrored-or-nothing outcome needs hardware; the clean side draws nothing).
- A decrease while that bar's effect slot still has a live spawner starts no new burst and does not replace the stored point.
- Monster health bar with a maximum of 0: the frame width is 64 px (the clamp applies; more for a name wider than 40 px), but the fill divides by zero. No shipped monster has a zero maximum (section 10.1, Medium), so this does not occur on disc. The clean side shows an empty fill (a zero-width fill) and keeps the frame at 64 px.
- Monster health bar, killing hit through the take-hit: the arm sees the health before the hit (timer 600); the cut to 60 comes at the next in-play tick (section 10.2).
- Monster health bar with current health above the maximum: the fill width is limited to the frame width, so it never exceeds the frame.
- Monster health bar, zero health: the timer is cut to 60 ticks (10.2), and the fill is 1 px (10.4). The bar is not hidden at once.
- Monster health bar, repeated hits: each accepted hit resets the timer to 600 ticks and re-reads the monster's health and maximum.
- A pulse that is running when the hero's health changes again restarts its ramp from 0 with the new target. The start update advances the ramp once in the same tick, so the colour is set back near the start colour (neutral) and then rises again, as described in Section 2.
- Equipped-slot count of 0 or less: the count text is hidden.
- Petpet meter: a meter maximum of 0 is not guarded in the original, but it occurs only with a meter value of 0, so the fill is hidden (section 7). A rewrite treats it as width 0.
- Petpet meter: a current value above the maximum gives a width above 60 px (no clamp).
- Petpet meter: a width exactly on .5 rounds away from zero.
- D-pad hint: at D of 30 or more the alpha is 128 with no ramp. The ramp applies only below 30.
- Journal icon: the phase keeps advancing while the flag is set and is reset to 0 each time the flag is newly set. The alpha follows 64 x (1 + cos(phase)) rounded (section 8); there is no series quirk.
- Quick-item cross icon whose entry is -1 or has a count of 0: the icon is not shown.
- Countdown timer display of a negative value: 9:59:99 (section 13).
- Portrait swing: an accepted request sets the angle back to its side's start angle and the hold to 120 ticks, so it restarts the swing even if one is running. A refused request starts no swing and sets the hold to 240 ticks (section 12).
- Portrait swing, both sides (quirk, High): the float angle reaches its end only after 31 increments, so the last placement is drawn at the end angle. For side 1 the blend has no lower limit and that placement uses blend 0.48333; side 0's blend is limited to 1.0 (section 12 test vectors).
- Group hide: the three elements stay at alpha 0 until a re-arm makes the fade push a new alpha (section 14).
- Number caption wider than its field: the first digit cell holds the character 48 + d with d of 10 or more (12,345,678 shows "<,345,678"). A negative value fills its digit cells with codes below 48 (-5 shows eight spaces and '+'). Neither occurs on disc (section 15).
- Percent gauge at value 0: the track is drawn first, then the fill from 0 to the new value.
- Percent gauge value above 100 percent: only the arc draw clamps its two percents to 100; the bar draw does not, so a bar runs past its 100 percent length. The stored value is not clamped (section 16).
- Percent gauge arc with a fill of at most 0.0625 percent: only the two end points are drawn, so the polyline is a single segment.
- Percent gauge whose mode is outside 0 to 3: the new value is stored and nothing is drawn. (No gauge runs in the shipped game; section 16.)
- Percent gauge with end before start (p2 less than p1): not reachable, since no gauge runs in the shipped game (section 16).
- Screen-to-fixed-point conversion: a negative value rounds away from zero (section 17). A value that falls exactly on a half is always pushed away from zero, not towards the centre.
- Oscillator: the first call from zero lands on 1.2 with the step reversed, and the upward sweep starts on the third call (section 18).
- Six-slot pool with all six slots active: an allocation logs an error, takes no slot and returns nothing (section 21). A release with two active slots carrying the same key clears only the first one (section 21).
- Event post whose lookup returns nothing: no flag changes and no event is posted (section 22).
- One-slot sequence started again with the same id while its flag at +0x23C is set: nothing changes, not even the timer (section 20).

## Test vectors

Synthetic values, not disc data:

- Item-keyed centred scale (section 3.1): its synthetic vectors are listed in that section (v = 5, 54, 100 and 0; the 64 px element at scale 1.3).
- Health maximum 150: L = 100. Pool maximum 90: L = 60. Maximum 0: L = 0.
- Bar scale trunc(v x 0.6666667), float32: 0 -> 0; 1 -> 0; 2 -> 1; 22 -> 14; 75 -> 50; 99 -> 66; 100 -> 66; 120 -> 80; 149 -> 99; 150 -> 100; 200 -> 133; 500 -> 333.
- Tor at health 150 of 150 (bar origin x 71): frame middle 94 px wide at x 80, right cap at x 168, fill from x 76 to 176. At health 75 of 150: fill 50 px (76 to 126), frame unchanged.
- Dividers: Tor health maximum 200 shows dividers 0 and 1 ((200 - 150) / 25 = 2); 150 and 140 show none; Roberta health 200 shows 4 ((200 - 120) / 20); Tor pool 135 shows 3 ((135 - 90) / 15); maximum 500 with base 150 and step 25 shows all 14.
- Change detector: a change in the watched values during an update leaves C at 239 after the update. Ten more ticks with no change: 229.
- Mote charge use: a landed Tor swing that spends word-2 charge, with all timers 0 and a weapon held, sets G2 = 240. Panel 0x1C draws at full alpha for 210 ticks, fades over 30 and is hidden 240 ticks after the use. A shield block that spends word-1 charge sets G4 = 240 (panel 0x1E) instead.
- Fade alpha: alpha(29) = 123; alpha(15) = 64; alpha(2) = 8; alpha(1) = 4; alpha(30) = 128; alpha(-1) = 128.
- Damage at tick 0 with all timers 0: the health hook sets C = 240. On the HUD step of the same tick (after the world update) the bar update sees the change and sets G0 = G1 = C = 240, the bars draw at full alpha, and after that tick G0 = C = 239. The bars stay at full alpha until G0 = 30, fade, and vanish when G0 reaches 0.
- Low-health warning: Tor health 22 of 150 plays cue 157 (22 < 22.5); 23 plays none. Pool 13 of 90 plays cue 158 (13 < 13.5). Maximum 0: no warning.
- Mote glow (section 25): Mote 162 (Bubble) in Tor's shield word gives Mote index 2 and colour row 2, (0, 0, 255), with alpha 64; Mote -1 stops the glow.
- Option cycler (section 27): value 1, Right gives 2; value 2, Right gives 0; value 0, Left gives 2; value 1, Left gives 0; value 1, Left and Right on the same pass gives 1.
- Timer 30: alpha byte 128. Timer 29: trunc(29 x 4.266667) = 123. Timer 15: 64. Timer 0: hidden (the group gate fails).
- Red pulse started in the update where health falls. The start update already advances the ramp once, so after the n-th update the ramp is n / 20 until the peak. With the neutral start colour: at the 10th update the ramp is 0.5 and the tint is (164, 64, 64, 128). The 20th update shows the full tint (200, 0, 0, 128) with the ramp at 0.9999995; the 21st sets the ramp to exactly 1.0 and turns it. The 40th shows (132, 122, 122, 128) and the ramp is 0 at the 41st, where the tint is neutral (128, 128, 128, 128). Green pulse at the 10th update, with the neutral start: (64, 164, 64, 128).
- Poison active, no health loss, no pulse running: green pulse starts. Poison active during a red pulse: no green pulse starts until the red pulse ends.
- Petpet meter: A 30, B 60 gives width 30 px, shown. A 1, B 100 gives 0.6, which rounds to 1 px, shown. A 0 gives 0 px, hidden. A 60, B 60 gives 60 px, full. A 1, B 120 gives 0.5, which rounds away to 1 px.
- Petpet warning: A 10, B 60 gives width 10 px, below 45 and at most 14, so the warning starts (no visible change on disc). A 10, B 40 gives width 15 px, above 14, so it stops.
- Journal icon, ticks after the flag is set (tick: alpha): 1: 127, 5: 111, 10: 69, 15: 24, 20: 1, 21: 0, 24: 7, 30: 51, 35: 97, 42: 128 (recomputed under the flooring fold, proactive (open close-out)).
- D-pad hint: D 0 gives alpha 32; 1 gives 35; 15 gives 80; 29 gives 125; 30 or more gives 128.
- Countdown timer text: 49.0 gives "0:49:00"; 125.5 gives "2:05:50"; 600 gives "9:59:99"; -1 gives "9:59:99".
- Monster health bar, maximum 150, current 150: frame = trunc(150 / 1.5 + 1.0) = 101 px (inside 64 to 250). Fill = min(trunc(150 x (101 / 150) + 1.0), 101) = min(102, 101) = 101 px.
- Monster health bar, maximum 150, current 75: frame 101 px. 101 / 150 = 0.67333335 (float32), times 75 = 50.5, plus 1.0 = 51.5, fill 51 px.
- Monster health bar, maximum 150, current 0: fill trunc(1.0) = 1 px while the timer is not 0.
- Monster health bar, maximum 60: frame = trunc(40 + 1.0) = 41, raised to the minimum 64 px.
- Monster health bar, maximum 600, current 300: frame = trunc(400 + 1.0) = 401, limited to 250 px. 250 / 600 = 0.41666666 (float32); times 300 is just below 125, and the product is truncated to 124.99999; plus 1.0 = 125.99999; fill 125 px. Exact arithmetic would give 126 (Medium-High: rests on the platform arithmetic of SPEC-0008).
- Monster health bar, non-lethal hit through the take-hit on pass 0 (60 ticks per second). T after each pass: 599 on pass 0; 30 on pass 569 (alpha 128); 29 on pass 570 (alpha 123); 1 on pass 598 (alpha 4); 0 on pass 599 (hidden).
- Monster health bar, lethal hit through the take-hit on pass 0 (health 0 after the hit). Pass 0: 600 - 1 = 599, then the cut to 60, alpha 128. Pass 30: T = 30, alpha 128. Pass 31: T = 29, alpha 123. Pass 59: T = 1, alpha 4. Pass 60: T = 0, hidden.
- Monster health bar, two hits: the second hit on a different monster moves the bar to that monster and sets the timer to 600 again.
- Hero health bar, maximum 150, current 100: L = 100 (no +1 and no clamp, unlike the monster bar), fill 66 px.
- Monster bar with a name 60 px wide and maximum 60: frame 84 px (64 raised to 60 + 24); right cap at middle x + 79; name plate right piece at centre x + 55.
- Number caption, width 9: 200000 gives "  200,000" (two spaces). 1234 gives "    1,234" (four spaces). 1000000 gives "1,000,000" with no padding. 9999999 gives "9,999,999". 0 gives eight spaces and a 0. 12345678 gives "<,345,678". -5 gives eight spaces and '+'.
- Quick-item occupancy: a count of 0 is occupied (only -1 is empty), if the category check for the slot passes.
- Portrait swing, side 0 (positions relative to the parent at canvas (437, 17); float32 run): tick 0, Tor (33, 3) at scale 2048 and Roberta (-20, 14) at 4096. Tick 15: Tor (18, 34) at 3072 and Roberta (-5, -16) at 3072 (Roberta's x is 28 - 11.2 - 29 x 0.75 = -4.95, rounded to -5). Last placement (tick 31, at the end angle after 31 increments, blend limited to 1.0): Tor (-19, 17) at 4096 and Roberta (33, 2) at 2048. Roberta's y is round(32 + 28 x sin(5.759586) - 32 x 0.5) = round(1.99998) = 2; Tor at the side-0 start has y = round(32 - 14.00001 - 29 x 0.5) = round(3.49997) = 3, because the two groups' y pivots differ (Tor 29, Roberta 32). Then the hold runs 120 ticks, so the group is shown for 32 + 120 ticks.
- Portrait swing, side 1: tick 0, Tor (-19, 17) at 4096 and Roberta (33, 2) at 2048. Increments of 0.10471976 per tick; after 31 of them the angle equals the end and the 32nd tick is the last placement, with blend 0.483332: Tor scale 1980, Roberta 4164 (High; float32 with truncation, 0.483334 under round-to-nearest).
- Portrait swing offsets with R = 28 (pivot width 56): at the side 0 start angle -0.5236 the Tor offset 0.8 R cos a, R sin a is (+19.40, -14.00) before the pivot terms; at 2.617993 it is (-19.40, +14.00).
- Portrait swing, refused swap: no movement, the target is dimmed, and the group is shown (in swap mode 2) for 240 ticks.
- Countdown timer (section 31), synthetic: a timer starting at 0, with a frame step of 1/60 and an upward direction and a limit of at least 0.5, holds 0.49999976 after 30 ticks (truncated additions) and reaches 0.5 or passes it on tick 31.
- Group hide: pushing alpha 0 to element 0x31 hides that element and its children at once.
- Quick-item panel opened with all timers 0, hero-swap controls allowed: on the opening pass no fade runs (C is 0) and G0, G1 and C are then set to 240; the next in-play pass runs the bar update and the fades and ends with 240 again. The equipment panels stay at 0.
- Mote panel open with all timers 0: G2, G3 and G4 read 240 at each fade step and 239 after it; C, G0 and G1 stay 0, so no bars appear.
- Journal flag set with the monster bar showing: the journal icon is not drawn, the phase still advances by 0.15 per in-play pass.
- A scripted camera play starts while G0 = 200: C, G0 to G4, D and the monster bar timer read 0 on that tick and the bars are not drawn from the next pass; a hit on the hero during the scene sets C, and the next bar update sets G0 and G1 to 240.
- Pause 10 ticks into a red pulse (ramp 0.5), then return and press L3: the pulse continues from ramp 0.5 at the next bar update.
- Canvas margin: a cell at canvas x = -9 is drawn, x = -10 is not, x = 521 is drawn, and x = 522 is not. A cell at y = 457 is drawn, and y = 458 is not.
- Percent arc, p = 0 is the top point; p = 25 is the point to the right of the centre; p = 50 is the bottom point; p = 75 is the point to the left (synthetic, with Rx and Ry given).
- Percent arc, 0 to 50 percent: after the centre come the start point, then table points 1 to 8 (6.25, 12.5, 18.75, 25, 31.25, 37.5, 43.75 and 50 percent), then the end point at 50 again. That is ten rim points. Table pair 1 is the 22.5-degree pair (6.25 percent).
- Percent bar, centre x 100, horizontal radius 200, from 0 to 50 percent: the band runs from x = 100 to x = 200.
- Percent gauge update (synthetic): value 40, input 0.5 and rate 10 gives a new value of 45; the fill is drawn from 40 to 45.
- Percent gauge above 100 (dormant rule): an arc draws a new value of 120 as 100; a bar of length 200 draws it 240 long. Both store 120.
- Percent gauge reach: no gauge appears on any screen of the shipped game, so a black-box run never shows an arc, a bar gauge or a percent label.
- Percent gauge, mode 5 (dormant rule): value 40, input 1 and rate 10 stores 50 and draws nothing.
- Wide sprite, clamp (start-up wrap mode): a 100 px fill on a 64-texel strip shows texel columns 0 to 63 in pixel columns 0 to 63, and texel column 63 in pixel columns 64 to 99. Pixel column 70 shows texel column 63 (under repeat it would show column 6).
- Quick-item fly-in from a cross icon at canvas (300, 200) to the selected-item icon at (300, 320): distance 120, T = 120 / 800 = 0.15 s = 9 ticks. After tick 1 the icon is at y = 200 + 800 / 60 = 213.33, written as 213, with alpha 0 + 128 / 9 = 14.2, written as 14. After tick 9 it already shows (300, 320) with alpha 128; the summed time is still a hair under T (truncated additions), so the tween ends on tick 10.
- Mote fly-out from a slot icon at (100, 50): it ends at (100, 20) after 0.3 s. Alpha after tick 1 is 200 - 200 / 18 = 188.9, limited to 128; after tick 7 it is 122.2, written as 122; after tick 18 it is 0 (position 20), and the tween ends on tick 19 because the summed time after 18 ticks is just under 0.3.
- Screen conversion: with the size pair 512 by 448, x = 10.03 gives 28832 and y = -10.03 gives 29024 (section 17).
- Oscillator from zero (Layout values): call 1 gives 1.2 with the step at -0.02; call 2 gives 1.2 with the step at +0.02; call 3 gives 1.22.
- Oscillator at 1.79 with step +0.02: 1.81 is above the upper bound, so the value becomes 1.8 and the step becomes -0.02. At 1.21 with step -0.02: 1.19 is below the lower bound, so the value becomes 1.2 and the step becomes +0.02.
- HUD id pairs: value 3 gives (0x648, 0x3DC); value 7 gives (0x84F, 0x19C).
- Six-slot pool (section 21): slots 0 to 5 active with keys 1, 5, 2, 5, 3, 4. Release key 5 clears slot 1 only, and slot 3 stays active.
- Square caption (section 33): "Talk" set on pass n only: drawn on pass n, count 0 after the draw, nothing shown on pass n + 1. "Save Game" and then "Talk" set on the same pass: "Talk" is drawn.
- Event post (section 22): lookup returns nothing gives no change; lookup returns output 7 gives +0xD00 = 0, +0xD04 = 1, +0xD10 = 7.

### Test vectors: placement, prompt captions and defaults (synthetic)

- Placement: (256, 224) gives (0.5, 0.5); (0, 0) gives (0, 0); (512, 448) gives (1, 1).
- Prompt caption draw (section 30): shown counter 2. Draw 1 draws the caption and leaves 1; draw 2 draws it and leaves 0; draw 3 is skipped and leaves 0. With no colour given, the caption is (160, 160, 90, 127). The Square caption cell is (327, 395). The Square caption "Talk" is drawn in font 1 with its first glyph's left edge at x = 327 and its baseline at y = 395, each later glyph starting at the previous start plus that glyph's advance minus 1, in colour (160, 160, 90, 127) when no colour is given.
- Counter (section 31): Show(7, 0, no colour) at boot sets visible with duration 0, so nothing is drawn and the colour is (128, 128, 128, 128). Show(7, 2.0) then draws the counter for about 120 ticks, after which visible clears. A later Show(8, 0) keeps the stored duration 0 and draws nothing.
- Countdown timer step: 0x368FA8 = 0.016666668 (float32) after start-up (the divide rounds to nearest, SPEC-0008); the word at 0x368FA4 is 0.5 (30 / 60).
- Six channels: the update covers exactly channels 0 to 5; no seventh channel exists.
- HUD record defaults: a new record reads -1 at +0x00C, 3 at +0x010, 10.0 at +0x014, 512 at +0x228, the state word -2 at +0x278, and 255 at +0x274; bytes +0x005 to +0x007 are 160, 90, 127.
- Petpet meter, zero maximum (section 7): A = 0 and B = 0 give W = 0 and fill alpha 0. A = 900 and B = 3600 give W = 15 and alpha 128.
- Outer-gate scale (section 3.1): marker item with pool-A percent 4 (below 8 after the clamp, so 8): s = 0.8, scale 3276, x offset trunc(W x 0.5 - (0.8 x W) x 0.5) for an element of width W; with W = 40 that is 20 - 16 = 4 (the shorter form 20 x (1 - 0.8) would truncate to 3 in single precision).
- Oscillator owner (section 18): with the save and load picker closed, v does not change on any HUD tick.
- Mote glow (section 25): Tor equips Mote 162 into word 2 with sword 100: model 301 (299 + 2), colour row 2 (0, 0, 255), alpha 64.

## What is not present

These are not present in the shipped build, as far as is known. Treat them as absent unless shown otherwise (Medium confidence for each).

- The monster health bar is present in the shipped build. It is described in section 10, and is not part of this list.
- Damage numbers over characters.
- Button prompts other than Square. The HUD has six prompt slots, but only the Square slot is ever set (by the world interaction chooser, SPEC-0022, and the other writers of section 33); the other five are never shown (section 33).
- HUD pickup notices. Item pickup callbacks only register handlers. The pickup itself is announced by the item showcase of SPEC-0021 (section 36), which is a world-side draw, not a HUD element. Coins show the same showcase in its small form; no Neopoints counter changes on screen.
- Area-name, save-point and quest-update banners. None exists. The only on-screen world text call is unreachable (SPEC-0061). A save point shows the Square caption "Save Game" and then the save page; a quest flag shows the journal icon (section 8).
- An in-play money (NeoPoints) counter. The balance is shown only on the item screens (element 0xBF) and in the buy-price caption (section 34, SPEC-0050). Coin gains show as a running total on caption line 1 for 180 passes (SPEC-0035 section 15.2; SPEC-0021, Neopoints, Display).
- Enemy-side hit flashes are not covered by this spec.

## Open questions

- Resolved (R-0018 5): the Square caption is drawn with font 1 of the shared font table (the dialogue prompt-label font), left-aligned, with its cell y as the baseline (section 30). **[High]**

Numbers of removed questions are not reused.

1. HUD screen identity. Answered: screen record 9 of the front-end database in resource 532 (Layout, HUD screen and art). **[High]**
3. HUD update rate. Answered: once per front-end pass, which is once per game tick (Behavior, opening paragraph). **[High]**
5. Answered: see section 3 (loss response); the handling starts the group-3 loss effects 4002 and 4003 and re-anchors them each pass.
7. Resolved: **Main-frame flag tied to game mode 9.** It is not a HUD control. It is the global task step of the main loop (SPEC-0026): tasks whose mask has bit 1 run while the game-state code is 0 to 8, and tasks whose mask has bit 2 run while it is 9. It does not show or hide any HUD element; the hiding rules are those of section 4.1. **[High]**
12. Resolved: a zero meter maximum occurs only with a zero meter value, so the width is 0 and the fill is hidden; treat B = 0 as W = 0 (section 7; Medium-High). The width is not clamped above 60.
15. Element 0xDF. Answered: it is the journal-notification icon (section 8). **[High]**
19. Which monsters arm the monster bar. Answered: every non-hero region character except townsfolk through its take-hit, plus ten boss routines (section 10.1). **[High]**
27. Portrait swing sides. Answered: side 1 is Tor selected, side 0 Roberta selected (section 12). **[High]**
32. Tint start colour. Answered: 128 per channel from boot, set by a start-up table entry (section 2).
34. Resolved: **Percent gauge caller.** The gauge update has no caller in the boot program (no call, jump, stored routine address or address load names it), and the arc and bar draws are reached only from it. No gauge is drawn in the shipped game, so whether the fill persists across frames has no visible effect (section 16). **[High]**
35. Resolved: **Percent gauge input.** With no caller the input has no source; its scale has no visible effect (section 16). **[High]**
36. Resolved: **Percent gauge modes.** A mode outside 0 to 3 stores the new value and draws nothing. The end-before-start case is not reachable, since no gauge runs (section 16). **[High]**
37. Resolved: **Label font block and label words.** They are used only by the gauge routines, which never run, so they have no visible effect and the clean side need not reproduce them (Layout; section 16). **[High]**
38. Resolved: the conversion subtracts half of a size pair passed with the call from 2048 and adds it in pixels before the multiply by 16; with the canvas size this is the 1792 and 1824 origin. The variant that takes its size pair from the display record is used only by the book reader's flat page image; the variant with the size passed in the call is never called (section 17). **[High]**
39. Resolved: **Percent bar and quad emitter.** Whether they are one routine has no visible effect, since no gauge is drawn (section 16). **[High]**
40. Resolved: **Percent gauge label format and position.** Not visible in the shipped game, because no gauge is drawn (section 16). **[High]**
41. Resolved: the item id of the every-pass rule is the active hero's effective quick-item selection marker (section 3.1; SPEC-0021; High).
42. Resolved: the oscillator is the highlight pulse shared by the front end's save and load slot picker and the quest journal (SPEC-0035), called once per pass of whichever is open; it multiplies the selected row's colour (section 18; High).
43. Resolved: both screens set the value to 1.8 on a cursor move; the zero start shows only before the first move (section 18; High).
44. Resolved: the first dispatch is the Darkest Faerie elemental-orb visual selector; for kinds 1 to 6 its pair is flight effect then impact effect (SPEC-0054, Orb kinds). It is not a HUD icon/text pair or the Square prompt. The separate routine that picks effect 2127 or 1119 together with effect 990 is the same kind of visual selector for the shots of the Queen Fyora chamber fight (it is not a HUD routine): shot type 2 gets flight effect 2127 (the aimed-bolt flight effect), and types 0 and 1 get flight effect 1119, with impact effect 990 for all of them. Its callers are exactly the three shot-spawn routines (types 0 and 2 the Darkest Faerie's, type 1 Queen Fyora's). Both ids are effect definitions of the shared effect group (resource 9). The -1 argument is an empty middle slot: the effect bundle holds three definition slots (flight, a second effect that would start with the flight, and impact); start-up starts only the first two when they hold a definition, and the impact slot is played at the end. All known callers leave the middle slot empty. **[High]**
45. Resolved: the sequence loads book resources asynchronously; its callback parses the book page records and marks the requested book complete. The frame-loop book page driver reads the separate angle at +0x278, in radians, and animates each loaded page pair from 1.2 to 0.12 over 75 passes (section 20; SPEC-0035 section 6.1). This is the book page-turn path, separate from arc-swing and timer-flash HUD elements. There are no other callers. **[High]**
46. Answered: the six-slot pool is the six icon tweens of section 11.1; its two set-ups are the fly-in and fly-out tweens (section 21; High).
47. Resolved (section 22): the record is the memory-card manager and the queued tasks are its card jobs on the global task system (SPEC-0026, Main loop; SPEC-0025). The step called a lookup is the start of a slot write. Nothing here belongs to the HUD. **[High]**
48. Canvas size. Answered: always 512 x 448 with scale 1.0 (Canvas mapping). **[High]**
49. Answered: see SPEC-0021 (equipped weapon and shield models; section 23).
51. Answered: the Mote display is the SPEC-0021 Mote panel (section 24). **[High]**
52. Answered: the HUD draws the Mote panel as group node 392 while it is open (section 24). **[High]**
53. Mote panel label. Answered: the label and its "No Mote" text belong to the SPEC-0021 Mote panel (section 24). **[High]**
54. Resolved: registry models 299 to 311 are registered at boot from the boot item stream, so the glow has a model (section 25; High).
57. Resolved: **Option cycler** (section 27). It is the handler of the unlabelled option word +0x0C of the options block (SPEC-0035). Left (0x8000) steps down and Right (0x2000) steps up, both on the rising edge. No screen, item or pointer reaches the handler, so it never runs. **[High; its meaning Low]**
58. Resolved (section 28): the updater is part of the selected hero's attack and effect driver and runs once per eligible pass inside the world branch, so it does not run on any frozen screen. Its six channels are the flight effects of the hero's six shot slots (SPEC-0036); the source test is the slot's armed word and a bound flight definition, and the vector it passes on is direction x speed x tick length. **[High]**
59. Resolved: section 29 is the never-called starter of the third loss-effect slot; its position is the camera-relative point of section 3, and the step once read as writing a zero vector is the effect update with no listener. **[High]**
61. Resolved (D657): **Record base init.** The two vectors are the dialogue box's box colour (+0x230) and speaker colour (+0x240), both (128, 128, 128, 45); only their R, G, B lanes are overwritten later, so the fourth lane (45) is the frame alpha of every ordinary box. The byte at +0x274 is the frame-alpha override: 255 means no override, any other value replaces the alpha lane (instant card, save, load and controller boxes set 128). All three are live; initialise them to those values, not zero (SPEC-0022, Speaker name and colour rule 6). **[High]**
62. Resolved: **Record size.** The record is 0x2A0 (672) bytes, a 16-byte multiple. It is the dialogue box record: the program has two instances, at data addresses 0x37B910 (main box) and 0x37BBE0 (second box), 0x2D0 apart. Fields of the second instance are used up to +0x294, and the next object starts exactly 0x2A0 after it (0x37BE80). The first instance is followed by unrelated variables from +0x2B4. A clean build needs only the fields in the table; the size matters only if the two instances are laid out in one block. **[Medium-High]**
67. Resolved: **Wrap mode of wide sprites.** The sprite draw sets no wrap mode and uses the context-1 wrap register as it stands. Start-up sets it to clamp on both axes and no front-end or HUD draw changes it; only two-context world materials (mostly repeat) and the pass-1 texture animator write it later. Before any world is drawn a wide sprite clamps; in play the mode is the one left by the last such material in the frame. The clean side should clamp (HUD screen and art). **[High for the draw and start-up value; Medium for the in-play state]**
68. Answered: the portraits are drawn only in swap mode 2 (section 12). The main-frame flag is Open question 7. **[High]**
69. Resolved: **Value-text byte K +0x0E.** It is a draw gate: the value text draws only when the byte is not 0 (SPEC-0035, Section K). All HUD value texts have non-zero values, so all draw. **[High]**
72. Answered: see SPEC-0034 (content of effects 0xFA1, 0xFA2 and 0xFA3).
73. Resolved: **Icon tween details** (section 11.1). Duration = distance / speed; position and colour move linearly by one frame step (1/60 s) per tick and snap to the end values at the end. Quick-item fly-in colour (128, 128, 128, 0) to (128, 128, 128, 128); Mote fly-in (128, 128, 128, 128) throughout; fly-out offset (0, -30) over 0.3 s with colour (128, 128, 128, 200) to (128, 128, 128, 0), alpha limited to 128. **[High]**
74. Resolved (R-0018 2 to 5). (2) Resolved: a text node's transformed y is the baseline of its first line. The node draw passes its position to the shared line-run routine, whose first baseline is that y, and each glyph's quad lies above it (SPEC-0022, glyph quads; SPEC-0035, text node draw; High). The monster name plate agrees: the name's baseline sits 7 pixels above the plate's bottom edge. (3) Resolved: the dialogue prompt icon is centred on (gx, y). The sprite draw's centring mode subtracts half the sprite's scaled width and height (High; SPEC-0022, Prompt label). (4) Resolved (High; proactive (open close-out)): the dialogue box looks up four section C keys of resource 532. Key 0x19 maps to J node 929, the 64 by 64 frame sprite (not a prompt icon). The three prompt icons are key 0x1B (Square, J node 926), key 0x78 (Triangle, J node 927) and key 0x79 (Circle, J node 928). All three icon nodes are sprite nodes of 32 by 32 pixels (height word 32 and width word 32 in the node record; the authoring pivot words are 16 and 16), with no scale change (4096) and the neutral colour 128, 128, 128. The prompt draw reads the width and height from the node record, so each icon is drawn at 32 by 32 and centred on (gx, y) with half-sizes of 16. (5) Resolved: the Square caption uses font 1 of the shared font table, left-aligned, with its cell y as the baseline (section 30). The word at +0x208 of the draw context is a draw-queue context word, not a font; the font number is chosen inside the caption draw (font 1 for the six prompt captions, font 0 for the price captions) (High).
75. Resolved: (1) the kind is the item id itself: the id is the zero-based index of the child of the item-icon node (section 11). Ids beyond the last child (the disc has 160) draw nothing. (2) The icon replaces the element's sprite art. The art link of the child is copied into the element; the element keeps its own position, width, height, scale and parent, and the item grids set its alpha to 128 when an icon is found and to 0 when the item is not shown. The child node itself is never drawn. (3) The item flag test reads three 16-bit fields of the item record: C at +0x26, A at +0x28 and B at +0x2A. For item types 1 to 6 and 17 all three read as 0. Mode 0 is true when A > 0 and B < 1; mode 1 when B > 0; mode 2 when C > 0; modes 3 and 4 are always false; mode 5 when A >= 1 and B >= 1. Predicate 31 tests the item in the right cross entry with the table argument as the mode; predicate 35 tests the item in the left cross entry with mode 5, and only when that entry's count is above 0; predicate 50 tests the selected item with the table argument as the mode. Test vectors: item 0 uses child 0 and item 5 uses child 5; item -1 draws nothing. Type 0 with A 2, B 0, C 0: mode 0 true, the others false. A 3, B 1: modes 1 and 5 true. C 4 alone: mode 2 true. Type 3 with A, B and C all 5: every mode false. **[High for (1) and (3); High for the copy in (2); Medium for the meaning of the copied word]**
76. Resolved: **Loading spinner.** Predicate slot 61 of the HUD page is a loading indicator, not a save icon: a 10-frame sprite that animates itself and shows during the boundary wait, while a load runs under a nearly opaque fade, and in the fade-out before an exterior replacement load (section 35). **[High for art, rate, position and the busy test (D768)]**
77. Resolved: **Idle HUD.** The D-pad hint is not gated by its timer; it stays at alpha 32 whenever no panel, monster bar or fade hides it (section 9). **[High]**
78. Resolved: **Equipment panels.** They are Mote sockets showing the equipped Mote's icon and charge, with the hero's equipment icon behind (section 38). The Mote icon is an absolute sprite at (459, y + 20), centre aligned, so it covers x 443 to 475 (section 38). **[High]**
79. Resolved: **Banners and notices.** The shipped game has no area-name banner, save-point banner, quest banner, level-up text or in-play Neopoints display; item announcements are the item showcase of SPEC-0021 (sections 36 and What is not present). **[High]**
