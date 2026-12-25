# SPEC-0037: Level scripts (set A)

- Answers: D1191 (side of the arrival cameras); D1038; D995 (gifts in shown lines, 1427 requests, reach of the Sun Mote in 1433); D642; R-0318 (CTL per site, packs 906 and 908); proactive (talk survey); proactive (open question sweep, world and talk); R-0061, proactive (level script behavior; extends SPEC-0030 and SPEC-0032), R-0192 (1251 thread A item activation), R-0225 (1427 requests and the resident packs 1429 to 1431); proactive (spec consistency pass), proactive (checklist pass 2026-11-29); D182; D369; D771; D781; D949
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: per module (see the Confidence line in each section and the table below). Host call names, argument values and the order of calls: High unless marked. Slot ids: High for the stored-slot rule (the slot a load uses is the SlotCreate result that the module stores); the call path does not remap -1 (High); a load through a slot word that no code stores does nothing (High for 837; the slot word of 906 is stored by Init, so its load uses the stored slot). Branch conditions: High unless a section says otherwise. Values not established: marked unknown and listed under Open questions.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (correction pass) Pack 947, low-health hint: may open while the hero is dying and then undoes the death.
- (correction pass) Pack 776, Proximity P: the routine shows one line per talk, not per visit; its counter runs on over several talks in one visit.
- (correction pass) Side of the arrival cameras stated.
- (correction pass) Summary conventions: WAIT 0 means not waiting for the action; the hero-animation call still yields one tick.
- (correction pass) Summary: module 799 tests only the shot word of the trigger record, not the attack word; only module 784 tests both. A dormant routine is one that nothing reaches, update and threads included (837 runs a routine from its update).
- (correction pass) The 1251 item-ask callback never runs.
- (correction pass) Item-ask routines of 856 (lines 6 to 9) are marked as never running; the edge cases list them together with 1251 line 24.
- (correction pass) Checked the trigger record offsets, the 1259 reload trigger, the 1429 buy refusal, the slot-to-pack identifiers of the world list, and the 947, 784, 799 and 906 sections against the module code; no wording change was needed.
- (correction pass) Atmosphere note: the default has a faint post-pass colour, not none.
- (correction pass) Modules 855, 856, 857 and 858: the first-visit thread keeps its own line counter and set-number pair, separate from the proximity routine's pair, so a talk after the thread's line starts its own cycle at the first line.
- (correction pass) 1238: thread T2 also ends once flag 568 is set, and it never restarts if flag 567 was clear when it first ran; the old text let it run while 567 stayed set.
- (correction pass) 947: thread G reads flag 375 only once at the start; the death watch does not read it again.
- (correction pass) 776: a third unused talk routine added (lines 0 to 3 by flag 68), which accounts for the lines the section said were never shown.
- (correction pass) 837: all four unused loads sit in one routine that nothing refers to; the confidence of the finding is High.
- (correction pass) Family table: 788, 787, 783 and 776 start no control thread (their unused routines are talk routines); 947 starts one thread or two, by flag 1.
- (correction pass) Smaller corrections: not every slot load is followed by a diagnostic line (1225, 1220, 809, 1152); 784 branches on flag 543 before its other Init calls; the 787 teleport waits on both paths; MoveHero orient is true at every call; several branch confidences raised to High.
- (correction pass) Pack 787: from a clean start flag 447 is never set, so Matkin only runs the rotation; the 500 Neopoint sale, flag 448 and item 64 are never reached.
- (correction pass) StartLeaveInterior busy conditions named (an enter-interior job thread or a leave-interior job thread of the exterior is running). MoveHero orient flag: the exact difference between the two forms stated (orient true rebuilds the facing from the locator's heading vector; false keeps the facing).
- (correction pass) The word passed to the 908 world-swap routine is an area slot number (0 to 193), so its comparison with 906 (a pack number) can never succeed and the routine always takes its second branch; the event-code question is resolved.
- (correction pass) Test vectors: the pack 787 flag 447 vector is marked synthetic.
- (correction pass) The last value of PlayAnim, PlayCamera, PlayLookAtPlayerCamera and PlayTrackHeroCamera was given in seconds in every section; it is a playback speed factor. Two values are not 1.0: the wall scene of pack 837 (0.8) and the fall of pack 1220 (0.5, so the wait is twice the track length).
- (correction pass) Pack 1391: the sound attached to object 0 has start and end fractions of the clip (0.0 and 1.0), not seconds. Trigger 0 is empty.
- (correction pass) Pack 799: how the closing half plays backwards, when it starts, and that the lever can be used again and again.
- (correction pass) Pack 1220: the arrival message is read from its own row 131 but the reset goes to row 132, so the fall repeats on each later activation until the board is cleared.
- (correction pass) A load into a slot without a buffer loads nothing; no shipped script makes one.
- (correction pass) Items given by shown lines are listed. Pack 1427: requests for 1429 to 1431 are recorded under pack 1433, so they are read again after every finished read.
- (correction pass) Vorsh shop: the Sun Mote can be reached by the ladder, the west deck and a running jump. Flag 243 has no reader. Teleport branches settled.
- (whole-area pass) 796: the button sequence of trigger 1 plays once per load (a once-word hides the prompt afterwards); the old text allowed repeats.
- (whole-area pass) 784: summary row now says the thread always starts (only its load is conditional) and the trigger is registered only while flag 543 is clear.
- (whole-area pass) 1259: the shared trigger reloads only when the volume's index differs from the set loaded last (kept in the module, -1 at load); the old text reloaded on every fire. Developer test world, not reached in play.
- (U1) Added the control value (CTL) of the hero call and its release for modules 796 and 837 (hold ends at the camera return with release); the other interior modules of this share already state CONTROL 1 at every call.
- (U2) Packs 906 and 908: added the CTL value of every hero call (all pass 1).
- (U3) Modules 1152 and 1220 now state the control value of every hero call (all CTL 1).
- (U4) Modules 1253 and 1369 sections: added the control argument of their hero calls (all 1).

## Summary

This spec describes the level script modules of 30 world packs: 1225, 1369, 1427, 908, 1299, 809, 1391, 1253, 1259, 796, 788, 799, 787, 789, 947, 1220, 783, 784, 837, 1238, 857, 776, 858, 906, 786, 1251, 855, 1152, 1429 and 856. The modules use the host API catalogue of SPEC-0030 and the trigger, thread and slot rules of SPEC-0030 and SPEC-0032. Each section lists the family, the init steps, every registered trigger, proximity, teleport and callback with its index and its actions, the control threads, the update and exit roles, and the edge cases.

Times are seconds unless marked as ticks. One tick is 1/60 s (SPEC-0007). Argument conventions follow SPEC-0032: WAIT 0 does not wait for the action to finish (PlayHeroAnim still yields one tick, SPEC-0030), WAIT 1 waits until the action finishes; CONTROL and CAMERA_WAIT values are passed through as the same integers the module passes.

Mapping of notation used below:
- "flag N" is game flag number N, read with the query call and set with the set call. A flag tested "set" is non-zero; "clear" is zero.
- "item N" is a world item id. "held" means the hero's item count is above zero unless stated otherwise.
- "object N" is an animated object id, "locator N" a locator id, "entity N" an entity id, "line N" a dialogue line id of the world's text, "set N" a slot character set (see SPEC-0030 section 5), "track N" a camera track id, "stream N" a sound stream id, "sound N" a sound id.
- "eW N" is a world identifier (area slot) passed to a world call. The pack and area name of each identifier used here are in Open question 4 (SPEC-0006 "Area names").
- Gifts made by a line's own text (High; SPEC-0021, Other gifts in shown lines). Some lines give an item or Neopoints when they are shown, with no script call beside them. The lines of this spec that do so, one item each: 783 line 12 gives item 152; 784 line 3 gives item 87; 786 line 13 gives item 154; 787 line 3 gives item 64 (not reached in play); 855 line 13 repeats the item 122 that the script call beside it gives; 858 line 7 gives item 174; 1251 line 28 gives 400 Neopoints.
- "fade black" is a colour of zero values (the colour buffer is cleared before the call).
- "the trigger record" is the callback record of SPEC-0030 section 3: state word at +0x10, trigger index at +0x14, object pointer at +0x1C, shot word at +0x20 (1 when a hero shot fired the trigger) and attack word at +0x24 (1 when the selected hero's body fired it during a hit-window frame). Module 784 tests both of the last two, so its trigger ignores hero shots and attacking bodies; module 799 tests only the shot word, so its trigger ignores hero shots but not attacking bodies (Open question 2).
- Calls shown as "Wait(T)" use seconds; "Sleep(N)" uses ticks.
- "speed s" as the last value of PlayAnim, PlayCamera, PlayLookAtPlayerCamera and PlayTrackHeroCamera is a playback speed factor, not a time: a clip or track of length L seconds takes L / s seconds (SPEC-0030 rows 2 and 34; High). The fade calls, in contrast, take a length in seconds. SetToNormalCamera(d, a, r) takes the camera distance d in units, an angle a in radians (0 = the eye in front of the hero, looking back at his face; pi = behind him) and the hero release flag r; StartCameraShakeMode(preset, T, k) takes a length T in seconds and a strength k (SPEC-0027).
- PlayAnim with a speed of zero or more does not rewind: it sets the object playing from the time it already has. Only a negative speed in the call itself first moves the object to the end of its clip (High).
- MoveHero's fourth argument (orient, below) is true at every call in these modules; the sections list only the locator, snap and CONTROL values (High).
- "Dormant" means a routine that is present in the module but is not reached from init, update, exit, the load and unload hooks, a registered callback or a started thread. Its behavior is recorded for completeness; a reimplementation must not run it unless stated. "Reachable" means statically reachable in the module's code from init, update, exit, the load and unload hooks, or a registered callback; whether play reaches a statically reachable routine depends on the flag gates stated in its section.
- Host-call behaviour that matters to the scripts (High):
  - Wait(T) yields the calling script thread for T times the tick rate, truncated to whole ticks, and returns at once when that is zero or less.
  - SlotLoad(W, slot, set, flag, start) blocks the calling thread: it unloads whatever the slot held, starts loading region number (pack number + 1 + set) into the slot, sleeps one tick at a time until the load is done, sleeps one more tick, and then, only when the slot holds a loaded region and the last argument is true, starts that region's own placements. ItemActivate(W, slot, ordinal, ...) does nothing unless the slot holds a loaded region.
  - StartExteriorReplacementLoad(eW, fade, colour) only stores a load request, and only when the current world is the exterior; in any other world nothing happens. StartLeaveInterior only starts when the current world is the interior, the exterior world is resident and two busy conditions of the exterior's script manager are both clear: no enter-interior job thread of the exterior is running, and no leave-interior job thread is running (a second call while the first job runs does nothing; High); otherwise nothing happens.
  - SetWorldLoadOverRide(id) records the id on the current world only when it is below 193; larger ids are ignored.
  - MoveHero(locator, snap, CONTROL, orient) does nothing when the locator number is outside the world's locator list. Otherwise it puts the hero in state 1 when CONTROL is 1 (state 33 for any other value), moves the hero to the locator, replaces the height with the ground height there when snap is true, and with orient true resets the hero's placement from the locator, while orient false resets only its transform. Exact difference (High): both forms put the hero's position at the locator's point, clear its movable-block index to none, reset the locomotion state of its animation, zero its force and velocity, refresh the ground surface under it and set its drawn position to the new point; orient true additionally rebuilds the facing from the locator's heading vector (the second vector of the locator record), while orient false leaves the hero's present facing unchanged.
- "The stored slot" means the slot number that the module's SlotCreate call returned and the module kept in a cell. SlotCreate returns the slot number of the buffer it reserves, in creation order, or -1 when no buffer is left (SPEC-0032 Slot rules). The slot word of a load is read from module data. In the modules where Init stores the SlotCreate result into that word, the load uses the stored slot. A SlotLoad or SlotReset through a slot word that no code stores does nothing; in this spec that is the 837 chooser (file value -1). The call path does not remap the value (Open question 1).

## Where it lives on the disc

- Each module is the level-script chunk (type 37, "SNR2") of the world pack with the same resource number, as in SPEC-0030 and SPEC-0032.
- The resource numbers are the world-pack numbers in this spec. Each module's family is the one whose Init name it exports.
- Several modules reference data tables inside the module that the clean side reads from the disc at run time, for example a slot-set table passed to SlotCreate, a nav-mesh table and a per-index callback table. Their contents are not copied here; the table is named in each section. Table contents are not described in this spec unless stated.

## Family and exit summary

| Module | Family | Exit exported | Triggers and callbacks registered from Init | Control threads |
| --- | --- | --- | --- | --- |
| 1225 | Transition | yes (empty) | none | 1 |
| 1369 | Exterior | yes (empty) | 2 triggers (index 0, 1) | none |
| 1427 | Transition | yes (empty) | 8 triggers (index 0 to 7) | none |
| 908 | Transition | yes (empty) | world-swap callback | none |
| 1299 | Exterior | yes (empty) | 2 teleport, 1 activate-world, 1 trigger | none |
| 809 | Transition | yes (empty) | none | 1 (thread D, started by Init) |
| 1391 | Transition | yes (empty) | 3 triggers (index 0, 1, 2) | none |
| 1253 | Exterior | yes (empty) | 1 trigger, 1 activate-world | none |
| 1259 | Exterior | yes (empty) | 50 triggers (index 0 to 49) | none |
| 796 | Exterior | yes (empty) | 2 triggers (index 0, 1) | none |
| 788 | Interior | no | 1 proximity, 1 teleport, 1 activate-world | none |
| 799 | Transition | yes (empty) | 3 triggers (index 0, 1, 3) | none |
| 787 | Interior | yes (empty) | 1 proximity, 1 teleport, 1 activate-world | none |
| 789 | Interior | no | 1 proximity, 1 teleport, 1 activate-world | none |
| 947 | Exterior | yes (empty) | 1 teleport, 3 triggers (index 0, 1, 2) | 1 or 2 (the second only while flag 1 is set) |
| 1220 | Transition | yes (empty) | 1 trigger, 1 activate-world | 1 |
| 783 | Interior | no | 1 proximity, 1 teleport, 1 activate-world | none |
| 784 | Interior | no | 1 proximity; 1 trigger only while flag 543 is clear | 1 (always started; its load is conditional) |
| 837 | Transition | yes (empty) | none | none |
| 1238 | Exterior | yes (empty) | 1 pickup callback | 1 or 2 |
| 857 | Interior | yes (empty) | 1 proximity | 2 |
| 776 | Interior | no | 1 proximity, 1 teleport, 1 activate-world | none |
| 858 | Interior | yes (empty) | 1 proximity | 2 |
| 906 | Exterior | yes (empty) | 3 script triggers, 1 activate-world, 1 pickup callback (all from Init) | 1 (started from Init) |
| 786 | Interior | yes (empty) | 1 proximity, 1 teleport, 1 activate-world | none |
| 1251 | Interior | yes (empty) | 1 proximity, 1 on-enter, 1 item-ask | 1 |
| 855 | Interior | yes (empty) | 1 proximity | 2 |
| 1152 | Exterior | no | 1 proximity, 2 teleport, 1 activate-world | 1 |
| 1429 | Interior | yes (empty) | 1 proximity, 1 teleport, 1 buy-item | 2 |
| 856 | Interior | yes (empty) | 1 proximity, 3 item-ask, 1 buy-item | 2 |

Exit is missing in 788, 789, 783, 784, 776 (Interior) and 1152 (Exterior). Update does nothing in most modules. The exceptions are 906 (per-tick character navigation, see its section), 1427 (clears its internal once-flag each tick, see its section) and 837 (watches breakable 2 and, once the hero has broken it, runs its break sequence and sets flag 636, see its section).

## Modules

### 1225: Transition, slot-set ladder on flags

- Family: Transition.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 4 entries at 0x540, result word 0x404.
- Init: SlotAllocate(W, 1). SlotCreate(W, 4 entries, slot table in module data); its return value is stored for the loads below. ControlThreadsAllocate(W, 1). ControlThreadStart(W, thread A, W).
- Thread A (runs once, started by Init): tests flag 84, then 83, then 82, then 81. The first set flag selects a load: flag 84 -> SlotLoad(W, the stored slot, set 3, true, true); flag 83 -> set 2; flag 82 -> set 1; flag 81 -> set 0. If none is set, nothing loads. (The diagnostic lines have no effect on play.)
- Triggers, proximity, teleport: none.
- Update: empty. Exit: empty.
- Edge cases: the slot argument is the stored SlotCreate result in every load of this module, so the loads use a real slot. The fifth argument (activate) is true.
- Confidence: High for the calls and their order and for the slot store; the meaning of the slot number is the SlotCreate numbering (SPEC-0032 Slot rules).

### 1369: Exterior, two triggers with a button-gated walk

- Control argument (CTL) of the hero and entity calls (R-0318; High): both sites pass CTL 1 (callback 1): WalkHeroAndOrient (wait) and PlayHeroAnim (no wait). No CTL 0 site.

- Family: Exterior.
- Init: InitObjOn(W, object 0, false); InitObjOn(W, object 1, false); AddBlackboardMessage(type 2, value 10, eW 157); RegisterScriptTrigger(W, T1, index 1); RegisterScriptTrigger(W, T0, index 0).
- Trigger index 1 (T1): if the trigger record's object pointer is non-null, StartExteriorReplacementLoad(eW 157, fade -1, no colour). This trigger has no state test and no once-word: the only test is the object pointer (High).
- Trigger index 0 (T0): if the object pointer is non-null and the module's once-word (file value 0) is still 0:
  - If the confirm button (host button 0) is not pressed: DisplaySquareButtonContext(context 4).
  - If pressed: the once-word is set to 1 first, so the sequence plays once per module load and the prompt is not shown again; then WalkHeroAndOrient(locator 1, WAIT 1, CONTROL 1); PlayHeroAnim(animation 140, WAIT 0, CONTROL 1); PlayAnim(object 1, WAIT 1, speed 1.0); PlayCamera(track 4, WAIT 0, CAMERA_WAIT 1, speed 1.0); PlayAnim(object 0, WAIT 1, speed 1.0); Wait(1.0 s); ReturnToNormalCamera(-1, true).
- Threads: none. Update: empty. Exit: empty.
- Edge cases: trigger index 1 acts on any engine call that has an object pointer. The engine gives a non-null object pointer only on the selected hero's own trigger-hit path (SPEC-0028, section 13; SPEC-0051), so the load starts only when the hero's body touches the volume, and it can be requested again on every tick the hero stays inside (High).
- Confidence: High for the calls and the trigger conditions.

### 1427: Transition, eight triggers that set the world load override once per tick

- Family: Transition.
- Module data tables (module offsets, SPEC-0030 section 1.6): routine table at 0x408: 8 words, word i is the callback routine of script trigger index i (Init registers index i with word i, in order). Words 1 and 2 are equal, as are 3 and 4, and 5 and 6, so there are 5 distinct values; the world pointer is at 0x400. The 8 words are routine offsets stored in the file (SPEC-0030 section 1.6). Check: 8 words, 5 distinct.
- Init: stores the world handle. Then registers eight triggers, index 0 to 7, in a loop. Each index gets a callback from a per-index callback table in module data. The callbacks, by index:
  - index 0: callback E0, which requests world override 187.
  - index 1 and 2: callback E1, world override 188.
  - index 3 and 4: callback E2, world override 189.
  - index 5 and 6: callback E3, world override 190.
  - index 7: callback E4, world override 191.
- Each callback calls the shared helper H with its id. H: if the module's once-flag is clear, SetWorldLoadOverRide(id), then set the once-flag. If it is set, nothing happens.
- Triggers do not test the trigger state or the object pointer; the callbacks run for any engine call of the trigger.
- Update: clears the once-flag (so the first trigger callback in each tick sets the override). Exit: empty.
- Edge cases: the first callback in a tick wins; later callbacks in the same tick do nothing. The override ids 187 to 191 are area slots 187 to 191, packs 1428 to 1432 (Open question 4).
- What a request does: the pending slot makes the pending step stream the named pack into the exterior buffer. 1427 stays current in T, nothing swaps, and the hero stays in 1427. 1427 has no door, no entry record and no character block. Its cells hold only the values 1 and 2, which name 1428 and 1429 through its neighbour list, so when no trigger fires the cell under the hero asks for 1428 or 1429 (SPEC-0006, Area numbering). A finished read of 1429, 1430 or 1431 is recorded under pack 1433, because the four share one zone id; the test for an already loaded pack then never matches, so while the hero stands on a cell of value 2 (or keeps asking for 1430 or 1431) the original reads the same pack again after every finished read. Nothing of it is seen; a rewrite may skip the repeated reads (High; SPEC-0006, Zone id). Packs 1428 and 1432 lie in the stairwell's coordinate frame; 1429, 1430 and 1431 are copies of a shop interior around the world origin, far from the stairwell, and the hero can never stand in them. They are resident beside 1427 and run no module (1429's section; SPEC-0006, Edge cases, Interior-kind packs in E).
- Confidence: High (confirmed against the module code).

### 908: Transition, world-swap with a camera and a hero walk

- Family: Transition.
- CTL values (R-0318; High): the world-swap routine places the hero and then walks him, once on each of its two paths (four calls); all four pass CTL 1. No CTL 0 call exists in this module.
- Init: RegisterScriptWorldSwap(W, W1). InitObjOn(object 4, false); InitObjOn(object 0, false); InitObjOn(object 1, false); InitObjOn(object 2, false).
- World-swap W1 (first word of the record is the area slot number e of the scene's pack; see Edge cases):
  - Diagnostic line, then one of two paths.
  - If e is 906: PlayCamera(track 5, WAIT 1, CAMERA_WAIT 1, speed 1.0); MoveHero(locator 0, true, CONTROL 1).
  - Otherwise: PlayCamera(track 4, WAIT 1, CAMERA_WAIT 1, speed 1.0); MoveHero(locator 1, true, CONTROL 1).
  - Then shared reset (both paths): SetObjToTime(object 0, 0.0 s); SetObjToTime(object 1, 0.0 s); SetObjToTime(object 2, 0.0 s); SetObjToTime(object 4, 0.0 s); PlayAnim(object 0, WAIT 0, speed 1.0); PlayAnim(object 1, WAIT 0, speed 1.0); PlayAnim(object 2, WAIT 0, speed 1.0); PlayAnim(object 4, WAIT 1, speed 1.0).
  - Then: if e is 906, WalkHero(locator 1, WAIT 1, CONTROL 1); otherwise WalkHero(locator 0, WAIT 1, CONTROL 1). Then ReturnToNormalCamera(-1, true).
- Threads: none. Update: empty. Exit: empty.
- Edge cases: the first word of the record the engine hands to this routine is the area slot number (0 to 192; 193 when the key is not found) of the pack that the scene was started for: the engine looks the named pack up in the world key table and passes the position of its entry (SPEC-0025, Lookups; SPEC-0030 row 283; High, D781). The routine compares that word with 906, which is a pack number, not a slot number; a slot number can never be 906, so the first path (the transition into the mine, by the module's own debug label) can never run and the second path (the transition to Drackon Ridge) always runs when the scene is started at all (High, D781: the comparison and the range of the passed word were both read in the code; the developers' intent was evidently pack 906 as the origin). The first path ends by walking the hero to locator 1, the second by walking to locator 0. The reset steps are the same in both. The callback is never run in play: no live script starts a transition scene, so neither code 906 nor any other code is ever delivered (Resolved question 5).
- Reload behaviour (class a; High): the routine that rewinds the swap animations (objects 0, 1, 2 and 4) is a reset to the start poses. This is a transition pack that is rebuilt from its image on every entry, so no state survives and none is expected.
- Confidence: High for the calls and order; High for the event word (D781, see Edge cases; the module is dormant in play).

### 1299: Exterior, two teleports, a world-activate hook and a sting trigger

- Family: Exterior.
- Init: RegisterTeleportCallback(index 1, T1, context kind 13, W); RegisterTeleportCallback(index 0, T0, context kind 13, W); RegisterActivateWorldCallback(A, W); RegisterScriptTrigger(W, S0, index 0).
- Teleport index 0 (T0): if flag 248 is set: AddBlackboardMessage(type 2, value 80, eW 154); StartExteriorReplacementLoad(eW 154, fade -1, no colour). If flag 248 is clear: LevelMsg(line 0, W, true, WAIT 1).
- Teleport index 1 (T1): if flag 248 is set: AddBlackboardMessage(type 2, value 80, eW 155); StartExteriorReplacementLoad(eW 155, -1, no colour). If flag 248 is clear: SetGameState(flag 243, true); AddBlackboardMessage(type 2, value 80, eW 154); StartExteriorReplacementLoad(eW 154, -1, no colour).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 150); AddBlackboardMessage(type 2, value -1, eW 150); if v is not -1: SetToNormalCamera(10.0, 0.0, true).
- Trigger index 0 (S0): if object pointer non-null and state is 1: PlayStingStream(stream 18, 1.0). The volume carrying index 0 is a sphere with the script-trigger flag 0x0008 at (-117.8, 31.4, -65.0), radius 6.6, on the lap of the stair between the pass of the pad line at y 35.45 and the pass at y 18.25 (SPEC-0028, Pack 1299 looping-door puzzle). Each entry fires it once; the sting itself plays only when no earlier sting is still playing (SPEC-0030 row 227).
- Threads: none. Update: empty. Exit: empty.
- Arrival (High). Pack 1335's teleport 1 sets flag 242, posts value 80 for worlds 150 and 155, queues movie 26 and sets world 150 (this pack) as the return world (SPEC-0043). The activate-world routine reads that value, clears it to -1 and sets the normal camera at a distance of 10.0 units (angle 0, hero released; the first argument of the call is a distance, not a time, SPEC-0027). The arrival is by the movie hand-off with a return world, so the pack is made current at once with no engine fade, and the music restarts from the first segment of bank 122. The hero is not moved by the module: he stands at entry 0, (-106.3, 62.3, -51.5), 3.8 units from the plane of teleport 0 (centre (-103.6, 61.9, -48.8)), which is shut until flag 248 (line 0: the hero says she cannot go back and has to escape). The only exit is teleport 1, a plane at (-111.4, 8.4, -78.6), 8.8 wide: with flag 248 clear it sets flag 243 and loads world 154 (pack 1327; the hero arrives at that pack's locator 27, SPEC-0044); with flag 248 set it loads world 155 (pack 1335). Flag 243 is read by no module (High).
- Content of the pack (High). No camera call, no music call, no placed effects, no item, no save point, no deadly ground; four keyless camera tracks that nothing plays (debug views); the follow camera is (distance 10.0, elevation 0.2), since all nine height patches are kind 0. Music: table offset 45 (flag-off bank 55, flag-on bank 122) with selector 7, so bank 122 plays in Act 2 (flags 92 set, 94 clear). Enemies: the pack's embedded character region holds three Evil Harris (common enemies, monster type 70, row 150: 75 HP, radius 1.0, height 2.0, strafing approach, no flight, two melee attacks of 10 damage with reach 5.0), default wander mode, at (-114.91, 27.14, -73.32), (-125.40, 29.28, -59.65) and (-141.49, 34.43, -74.80). They stand on the lap between the y 35.45 and y 18.25 passes (floors about y 25.0, 28.3 and 32.7 at those points), so the solution's route crosses them twice (before the first touch and between the third and fourth touch). They stream in within 280 units like any embedded enemy (SPEC-0006) and stay dead after a kill until the pack reloads. The pad puzzle shifts bound characters with the hero (SPEC-0028). Resolved (High for the rule; the exact walk is random, so follow the rule): the module never assigns a navigation mesh (the mesh-assign host call does not appear in it), but that is not the end of the story, because a Harris is a class-17 common enemy (monster-table row 150, default class 17, Can Fly 0) and the class-17 think loop looks for a mesh itself: on its first tick, if the character has none, it takes the first ground-kind (kind 1) mesh of the pack's list that has a triangle containing its position (horizontal test; SPEC-0029 Behavior 2). All three Harris home points lie inside ground mesh 0 of this pack (92 triangles), so each one gets mesh 0 and does wander: its goal is a point of the square of side 100 about the home point (x and z offsets each a whole number 0 to 99 minus 50), kept when it lies on mesh 0, otherwise moved halfway toward the Harris and tested again up to 10 times, then the home point; the walker steers by the mesh's route table and the mesh confines it (SPEC-0056, Wander; SPEC-0038 state 5). So the Harris do not stand at their placed points: they drift over mesh 0, turn to face the hero when they notice and chase over the mesh. The pad puzzle moves them only vertically (SPEC-0028). All three are bound for as long as the hero is in the pack (SPEC-0028).
- Look and sound of the pack (High from the pack data; not run in the original). Music row: stream offset 12 (stream 158, or 213 with the run-time flag), bank 122 with the flag on, sound block 409, stream cap 700, bank level 750; the bank is a plain loop (no combat segment). One ambient sound record (kind 8, sub-kind 0): cue 1, centre (-127.9, 44.1, -77.2), outer radius 75, inner radius 60, factor 1.0, positioned; it starts on the third tick inside the sphere. No adventure zone, no placed effect, no atmosphere zone (the built-in default applies: no screen tint, post-pass colour (206, 233, 255, 16); SPEC-0028 section 11), sky dome 1, and the neighbour world is never drawn while this pack is current. One character light set with three directional lights (colours (155, 72, 255), (162, 128, 196) and (195, 140, 227) at strengths 0.3, 0.1 and 0.05) and one ambient term. No level material scrolls. The only scripted sound is the sting of trigger 0.
- Effects and sounds in Act 2 (events; High from the module, the pack data and the character tables; not run in the original).
  - Arrival (movie 26 hand-off, which stops all sound, or the exterior load from pack 1327): the music restarts from its first segment (flagged bank 122 plain loop, stream 213 or 158, area block 409). The pack has no placed effect and no effect call.
  - Script sound: trigger 0 (the volume at the stair head) requests stinger 18 at volume 1.0 each time the hero's body is inside it and the trigger state is 1 (no latch); it plays only if the music system runs and no earlier stinger is still sounding (SPEC-0030), and is not positioned. No other sound call; the two teleports play no cue.
  - Ambient: one wind loop (cue 1, block 409) centred at (-127.9, 44.1, -77.2), outer radius 75, inner 60, factor 1.0, positioned, starting on the third tick inside.
  - Footsteps and landings: every walkable patch is stone (run 41, walk 21, other 1; landing 60; no dust). Falling to a lower lap lands with the landing cue of the surface below (there is no water and no void).
  - The three Evil Harris (creature block 380): walk loop cue 0 (keep-alive) on every walk, agro cue 3, attacks cues 5, 6, 7 and 8, dodge 4, take damage 9, laugh 11, die 10 with the death burst 1627 over the last 15 percent of the death clip; no drop. The embedded wild creature (type 108) was not read.
- Confidence: High for the calls, the teleport branches (flag 248 alone decides them) and the enemies' records and walking rule.

### 809: Transition, slot chooser thread and debug-mode flag writes

- Family: Transition.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 5 entries at 0x5f8, result word 0x484.
- Init: tests the debug-mode query (SPEC-0030: returns false in play). Only when the query returns nonzero does Init first set flags 54, 55, 56 and 57 to true (SetGameState, in that order). These four flag writes are the only host calls in this module that the query controls. In play and in debug mode alike, Init then runs SlotAllocate(W, 1); SlotCreate(W, 5 entries, slot table in module data), storing its return value in the module's slot word; ControlThreadsAllocate(W, 1); ControlThreadStart(W, thread D, W).
- Thread D (runs once, started by Init in play): tests flag 58, 57, 56, 55, 54 in that order. The first set flag loads: 58 -> SlotLoad(the stored slot, set 4, true, true); 57 -> set 3; 56 -> set 2; 55 -> set 1; 54 -> set 0. If none is set, nothing loads. The slot is the stored SlotCreate result, read from the slot word that Init stores, and the activate argument is true.
- Triggers: none. Update: empty. Exit: empty.
- Edge cases: thread D starts in play, so a character set loads whenever one of flags 54 to 58 is set in the game state. The debug flag writes do not run in play, so flags 54 to 57 are set in play only when the game state already holds them.
- Confidence: High (the debug query is the SPEC-0030 query that returns false; the store of the slot result by Init is confirmed against the module code).

### 1391: Transition, three triggers with a camera shake and an animation poll

- Family: Transition.
- Init: InitObjOn(W, object 0, false); RegisterScriptTrigger(W, S2, index 2); RegisterScriptTrigger(W, S0, index 0); RegisterScriptTrigger(W, S1, index 1); AddAnimObjSound(W, object 0, sound 6, start fraction 0.0, end fraction 1.0), so sound 6 starts with object 0's animation and is stopped at its end (the two numbers are fractions of the clip, not seconds; SPEC-0030 row 224); diagnostic line.
- Trigger index 2 (S2): if object non-null, the module's once-word (file value 0) is 0, and state is 1; the once-word is set to 1 before step 1, so the sequence plays once per module load:
  1. PlayLookAtPlayerCamera(track 4, WAIT 0, CAMERA_WAIT 0, speed 1.0).
  2. StartCameraShake with seven values: 5.5, 0.3, 25, 0.5, 0.8, 1.5708, 0.2.
  3. Wait(1.5 s).
  4. PlayAnim(object 0, WAIT 0, speed 1.0).
  5. Wait(4.0 s).
  6. SetToNormalCamera(10.0, 3.14159, true).
  7. GrabHeroControl().
  8. Poll: while IsObjAnimFinished(object 0) is false, Sleep(1 tick).
  9. ReturnHeroAnimToIdle().
- Trigger index 0 (S0): empty (returns at once; High).
- Trigger index 1 (S1): if object non-null: SetWorldLoadOverRide(165).
- Threads: none. Update: empty. Exit: empty.
- Edge cases: S0 does nothing; S1 has no state test.
- Confidence: High for the calls, the values and the poll.

### 1253: Exterior, a teleport-like trigger and a blackboard-driven arrival

- Control argument (CTL) of the hero and entity calls (R-0318; High): both sites are MoveHero calls in the activate-world callback, CTL 1. No CTL 0 site.

- Family: Exterior.
- Init: RegisterActivateWorldCallback(A, W); RegisterScriptTrigger(W, S0, index 0).
- Trigger index 0 (S0): if object non-null and state is 1: AddBlackboardMessage(type 2, value 40, eW 141); StartExteriorReplacementLoad(eW 141, -1, no colour).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 143); diagnostic line. Then:
  - Every value runs the same steps with a locator L and a camera track K: MoveHero(locator L, false, CONTROL 1); FadeScreenIn(fade black, 0.5 s, WAIT 0); StartHeroLongFall(); PlayTrackHeroCamera(track K, WAIT 1, CAMERA_WAIT 1, speed 1.0); Wait(1.5 s); ReturnToNormalCamera(-1, true); AddBlackboardMessage(type 2, value -1, eW 143).
  - v is 20: L = 1, K = 6. v is 30: L = 2, K = 7. v is 10: L = 0, K = 5. Any other value (including -1, no message): L = 0, K = 5, the same as 10 (only the diagnostic line differs).
  - So every arrival in this world, even one with no blackboard message, ends with the long fall from a locator.
- Threads: none. Update: empty. Exit: empty.
- Confidence: High.

### 1259: Exterior, a shared trigger that reloads a slot set by index

- Family: Exterior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 50 entries at 0x400, result word 0x388.
- Init: stores the world handle in a module cell, then SlotAllocate(W, 1); SlotCreate(W, 50 entries, slot table in module data), its return value stored in the slot word. Then RegisterScriptTrigger(W, S, index i) once for each entry of that slot table, in table order: 50 registrations. The table entries are 0 to 49 in order, so the registered indices are 0 to 49. The same routine S serves all of them.
- Trigger routine S: the module keeps the number of the set it loaded last (file value -1). If the trigger record's index (+0x14) differs from that number and the object pointer is non-null: SlotReset(W, the stored slot); SlotLoad(W, the stored slot, set = the trigger record's index, true, true); the kept number then becomes the index. Further fires of the same volume therefore do nothing until another volume has loaded a different set. There is no state test (High).
- No dormant routine: the one block that looks like an unreached routine starts at the slot table that Init passes to SlotCreate, so it is that table, not code (High: it holds the entries 0 to 49 described above).
- Threads: none. Update: empty. Exit: empty.
- Edge cases: the world handle used by the calls is read from the cell that Init stores before its SlotAllocate call (the world argument of Init). The slot word is read by the trigger routine after Init has stored it.
- Confidence: High for the trigger calls, the 50 registrations and the index sequence (confirmed against the module code).

### 796: Exterior, a button-gated sequence and a fade-and-load trigger

- Family: Exterior.
- Init: InitObjOn(object 1, false); InitObjOn(object 0, false); InitObjOn(object 17, false); RegisterScriptTrigger(W, S1, index 1); RegisterScriptTrigger(W, S0, index 0).
- Trigger index 1 (S1): a module once-word (cleared by Init) gates the whole routine: once it is set the volume does nothing, not even the prompt. While it is clear, if the confirm button is not pressed: DisplaySquareButtonContext(context 4). If it is pressed, the steps below run and the once-word is set after the last one, so the sequence plays once per load (High; no state or object test):
  1. WalkHeroAndOrient(locator 7, WAIT 0, CONTROL 0). This is the module's only hero or entity call. CTL 0 holds the hero (state 0x21) from the call; the hero is freed by the ReturnToNormalCamera of step 10, whose release flag is true (R-0318, High).
  2. PlayAnim(object 0, WAIT 1, speed 1.0).
  3. PlayAnim(object 17, WAIT 0, speed 1.0).
  4. DeactivateScriptGroup(group 19, W).
  5. ReActivateScriptGroup(group 20, W).
  6. ReActivateScriptGroup(group 21, W).
  7. PlayAnim(object 1, WAIT 0, speed 1.0).
  8. PlayCamera(track 5, WAIT 1, CAMERA_WAIT 1, speed 1.0).
  9. PlayCamera(track 4, WAIT 1, CAMERA_WAIT 1, speed 1.0).
  10. ReturnToNormalCamera(-1, true).
- Trigger index 0 (S0): if object non-null and state is 1:
  1. AddBlackboardMessage(type 2, value 80, eW 22).
  2. FadeScreenOut(fade black, 1.0 s, WAIT 0).
  3. StartExteriorReplacementLoad(eW 22, -1, no colour).
  4. FadeScreenIn(fade black, 1.0 s, WAIT 0).
- Threads: none. Update: empty. Exit: empty.
- Confidence: High for the calls and for the order of S0 (blackboard write, fade out, load request, fade in). The fade-in call comes straight after the load request and does not wait for the load to finish, since the request only stores the load.

### 788: Interior, proximity line, a teleport and a blackboard-driven arrival (no Exit)

- Family: Interior. Exit is not exported.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x508 and 0x50c.
- Init: RegisterEntityProximityCallback(W, entity 0, P, true); RegisterTeleportCallback(index 0, T, kind 13, W); RegisterActivateWorldCallback(A, W).
- Proximity P (entity; High): no flag test. Lines 4, 5, 6 in turn (branch marker plus counter, restarted on each entry), shown with SetConversationTarget(entity, true); LevelMsg(line, W, true, WAIT 1); EndConversation(entity).
- Teleport index 0 (T): diagnostic line; if the trigger index is 0: AddBlackboardMessage(type 2, value 50, eW 31) and StartLeaveInterior(eW 44, -1, -1, no colour). Then, in every case, Wait(3.0 s). The blackboard write is inside the index test (High).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 31); diagnostic line; if v is 50: MoveHero(locator 0, true, CONTROL 1). Then, if v is not -1 (whatever its value): SetToNormalCamera(5.0, 0.0, true). Then, in every case: AddBlackboardMessage(type 2, value -1, eW 31) (High). The three steps are independent tests, as in 787.
- Dormant routine (not registered): a two-line alternation on one counter and no flag test: counter 0 shows line 2 and sets the counter to 1; counter 1 shows line 3 and sets it to 0; each with SetConversationTarget(argument, true); LevelMsg(line, W, true, WAIT 1); EndConversation(argument) (High).
- Threads: none. Update: empty.
- Edge cases: the teleport waits 3.0 s after the call in both branches; the StartLeaveInterior call happens only when the trigger index is 0.
- Confidence: High for the calls and the teleport branch.

### 799: Transition, a button-driven lever sequence and a query-only trigger

- Family: Transition.
- Init: InitObjOn(object 1, false); InitObjOn(object 2, false); InitObjOn(object 0, false); RegisterScriptTrigger(W, S0, index 0); RegisterScriptTrigger(W, S1, index 1); RegisterScriptTrigger(W, S3, index 3).
- Trigger index 0 (S0): if the record's field at +0x20 is zero:
  - If the confirm button is not pressed: DisplaySquareButtonContext(context 6).
  - If pressed and flag 416 is set: RemoveAllOfItemFromHero(item 16); DeactivateObj(object 0); PlayAnim(object 1, WAIT 0, speed 1.0); SetSpeedFactor(object 1, 1.0); PlayAnim(object 2, WAIT 1, speed 1.0); SetSpeedFactor(object 2, 1.0); SetGameState(flag 663, true); WaitTillLeaveTrigger(record); Wait(1.5 s); PlayAnim(object 1, WAIT 0, speed 1.0); SetSpeedFactor(object 1, -1.0); PlayAnim(object 2, WAIT 0, speed 1.0); SetSpeedFactor(object 2, -1.0); ActivateObj(object 0, false).
  - If pressed and flag 416 is clear: LevelMsg(line 0, W, true, WAIT 1).
- Trigger index 1 (S1): empty.
- Trigger index 3 (S3): if object non-null and state is 1, the hero does not hold item 12 (DoesHeroHaveItem(item 12) is zero) and flag 416 is set: if the module's alternation counter (file value 0) is above zero, LevelMsg(line 1, W, true, WAIT 1); then the counter becomes (counter + 1) mod 2. Line 1 is therefore shown on every second qualifying entry (the first qualifying entry after load shows nothing and sets the counter to 1). When the hero holds item 12 or flag 416 is clear, nothing happens and the counter is unchanged.
- Threads: none. Update: empty. Exit: empty.
- Reverse playback (High): objects 1 and 2 have finished their forward play when the closing half starts, so they stand at the end of their clips. PlayAnim with speed 1.0 sets them playing again from there without a rewind, and the speed factor of -1.0 set in the same tick makes both run back to the start together, at normal speed; neither is waited for, and object 0 is switched on again in the tick in which the closing starts. The closing starts 1.5 s after the hero has left volume 0.
- Repeat (High): S0 never clears flag 416 and tests neither flag 663 nor item 16, so each later press in volume 0 plays the whole opening and closing again, with or without item 16.
- Edge cases: the S0 test of +0x20 is the shot word: a hero shot into volume 0 does nothing, any other fire runs S0. The S3 counter lives in module data, so it restarts at 0 whenever the module image is loaded fresh.
- Confidence: High for the calls, the S0 conditions and the S3 counter.

### 787: Interior, a money-gated line, a world-activate hook and a teleport (Exit exported)

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x588.
- Init: RegisterEntityProximityCallback(W, entity 0, P, true); RegisterTeleportCallback(index 0, T, kind 13, W); RegisterActivateWorldCallback(A, W).
- Proximity P (entity), one line per talk, each in the bracket SetConversationTarget(record entity, true); LevelMsg(line, W, true, WAIT 1); EndConversation:
  - Flag 447 set: m = GetNeopoints(). If m >= 500: SetGameState(flag 448, true), RemoveNeopoints(500), line 3. If m < 500: line 4. Flag 448 is not tested, so every talk with 500 or more Neopoints takes another 500.
  - Flag 447 clear: a rotation over lines 5, 6, 7, 8, 9 and 10 kept in a module counter (file value 0): the counter value c gives line 5 + c and then becomes (c + 1) mod 6. This is an interior, so the counter is 0 again on each entry and the first talk of a visit is line 5.
  - Reach (High): the only script write of flag 447 is in a pack 777 talk routine that nothing calls or registers (SPEC-0045, module 777), and no dialogue command, stage row or engine path writes it. From a clean start only the flag-447-clear rotation runs: no 500 Neopoints are taken, flag 448 stays off and item 64 (given by line 3) is never obtained.
- Teleport index 0 (T): diagnostic line; if the trigger index is 0: AddBlackboardMessage(type 2, value 30, eW 31) and StartLeaveInterior(eW 44, -1, -1, no colour); then, in every case, Wait(3.0 s).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 31). If v is 30: MoveHero(locator 0, true, CONTROL 1). If v is not -1: SetToNormalCamera(5.0, 0.0, true). Then, in every case: AddBlackboardMessage(type 2, value -1, eW 31).
- Dormant routine: a three-line cycle on one counter and no flag test: counter 0 shows line 0 (counter becomes 1), counter 1 shows line 1 (becomes 2), counter 2 shows line 2 (becomes 0); each with SetConversationTarget(argument); LevelMsg(line, W, true, WAIT 1); EndConversation(argument) (High).
- Threads: none. Update: empty. Exit: empty.
- Confidence: High.

### 789: Interior, a proximity routine with a hero and draw test, and a teleport (no Exit)

- Family: Interior. Exit is not exported.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x588.
- Init: RegisterEntityProximityCallback(W, entity 0, P, true); RegisterTeleportCallback(index 0, T, kind 13, W); RegisterActivateWorldCallback(A, W).
- Proximity P (entity):
  - Every line is shown with the bracket SetConversationTarget(entity); LevelMsg(line, W, true, WAIT 1); EndConversation (High). The routine keeps one counter c (0 on each entry, no branch marker).
  - If the active hero is hero 1 (WhichHeroIsActive() == 1) and Random(1, 3) returns 1 (one talk in three): lines 10, 11, 12 in turn by c (c = 0 shows 10 and sets c = 1; c = 1 shows 11 and sets 2; c = 2 shows 12 and sets 0).
  - Otherwise (hero 0, or hero 1 with a draw of 2 or 3), if flag 86 is set: line 4; otherwise line 7. This path sets c to 1, so the rotation resumes at line 11 after a flag line.
  - Test vector (fresh entry, hero 1, flag 86 clear, draws 1, 1, 2, 1): lines 10, 11, 7, 11. Hero 0 always shows line 4 or 7.
- Teleport index 0 (T): diagnostic line; if the trigger index is 0: AddBlackboardMessage(type 2, value 40, eW 31) and StartLeaveInterior(eW 44, -1, -1, no colour); then, in every case, Wait(3.0 s) (High).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 31); diagnostic line; if v is 40: MoveHero(locator 1, true, CONTROL 1). Then, if v is not -1: SetToNormalCamera(5.0, 0.0, true). Then, in every case: AddBlackboardMessage(type 2, value -1, eW 31) (High).
- Dormant routine: one counter shared by both cases, no marker, a two-line alternation (counter 0 shows the first line and sets 1; counter 1 shows the second and sets 0): flag 86 set gives lines 0 and 1; flag 86 clear gives lines 2 and 3; each with the bracket SetConversationTarget; LevelMsg; EndConversation (High).
- Threads: none. Update: empty.
- Confidence: High for the calls and the draw test.

### 947: Exterior, two threads, a slot load, a death watch and a hit-point watch

- Family: Exterior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 2 entries at 0x6a8, result word 0x584.
- Init: SlotAllocate(W, 2); SlotCreate(W, 2 entries, slot table in module data), its return value stored in the slot word (one call, one stored value); ControlThreadsAllocate(W, 2); ControlThreadStart(W, thread G, W); RegisterTeleportCallback(index 0, T0, kind 0, W). Then, by flag 1:
  - If flag 1 is set: ControlThreadStart(W, thread H, W).
  - On both flag-1 paths (set and clear): RegisterScriptTrigger(W, S0, index 0); RegisterScriptTrigger(W, S1, index 1); RegisterScriptTrigger(W, S2, index 2); RegisterMovableBlockSoundIndex(W, 7). Only the thread H start depends on flag 1.
- Teleport T0 (kind 0): empty (returns at once).
- Trigger index 2 (S2): if object non-null: sets the module's "armed" word (file value 0) to 1. No host call.
- Trigger index 0 (S0): if the armed word is non-zero, flag 375 is clear, the object is non-null and the state is 1: diagnostic line; LevelMsg(line 0, W, true, WAIT 1); then the armed word is cleared. So line 0 is shown once each time the hero passes through trigger 2 and then enters trigger 0, until flag 375 is set (by thread G).
- Trigger index 1 (S1): if object non-null and state is 1: diagnostic line; StartExteriorReplacementLoad(eW 69, 0, no colour).
- Thread G (runs once): flag 375 is read once, at the start. If it is set, the thread ends at once: no load and no watch. If it is clear: SlotLoad(W, the stored slot, set 0, true, true); diagnostic line. Then it tests IsAI_Dead(entity 3), once at once and then after each Sleep(1 tick), until it is true (flag 375 is not read again); then SetGameState(flag 375, true); LevelMsg(line 1, W, true, WAIT 1); LevelMsg(line 2, W, true, WAIT 1).
- Thread H (started when flag 1 is set): each tick it reads GetHitPointsPercentage(-1). When the reading is below 0.2 (strictly less), it shows LevelMsg(line 3, W, true, WAIT 1) and the thread ends after that tick's Sleep(1 tick); otherwise Sleep(1 tick) and poll again. Line 3 is shown at most once per thread start. The thread has no dead test: when a single blow takes the hero from 0.2 or more to 0, the box opens on the dying hero, and when the player closes it he stands in state 1 at 0 health with no switch and no game over (SPEC-0055, section 8C; High). The provider of GetHitPointsPercentage is not described here (SPEC-0030).
- Update: empty. Exit: empty.
- Hit-point reading: GetHitPointsPercentage(-1) is the selected hero's current health divided by its maximum health, a fraction from 0 to 1, so the threshold 0.2 is one fifth of full health (High). The index -1 means the selected hero; any other index is the hero of that table position.
- Confidence: High for Init, Thread G, the S0 and S2 armed word, Thread H's threshold and end, and the scale of the hit-point reading.

### 1220: Transition, slot ladder, a camera-and-walk trigger and a blackboard arrival

- Control options (CTL; R-0318; High; SPEC-0030 Layout section 2.1). All three sites pass CTL 1: the trigger's walk (not waited) and hero move, and the activate-world routine's hero move. Nothing is left in script hold.

- Family: Transition.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 4 entries at 0x7a0, result word 0x604.
- Init: SlotAllocate(W, 1); SlotCreate(W, 4 entries, slot table in module data), its return value stored; ControlThreadsAllocate(W, 1); ControlThreadStart(W, thread A, W); RegisterScriptTrigger(W, S0, index 0); RegisterActivateWorldCallback(A2, W).
- Thread A (runs once): flag 84 -> SlotLoad(W, the stored slot, set 3, true, true); flag 83 -> set 2; flag 82 -> set 1; flag 81 -> set 0 (first set flag wins; the stored slot is used in each load; with none set nothing loads).
- Trigger index 0 (S0): if object non-null and state is 1:
  1. Diagnostic line.
  2. PlayCamera(track 5, WAIT 0, CAMERA_WAIT 1, speed 1.0).
  3. WalkHero(locator 26, WAIT 0, CONTROL 1).
  4. FadeScreenOut(fade black, 1.0 s, WAIT 1).
  5. MoveHero(locator 29, true, CONTROL 1).
  6. AddBlackboardMessage(type 3, value 1, eW 129).
  The walk of step 3 does not wait, so the hero walks while the screen fades; the fade of step 4 waits until it ends.
- Activate-world A2: diagnostic line; v = GetBlackboardMessageValue(type 3, eW 131). If v is 1:
  1. FadeScreenOut(fade black, 0.0 s, WAIT 0).
  2. Wait(1.0 s).
  3. FadeScreenIn(fade black, 0.5 s, WAIT 0).
  4. MoveHero(locator 25, false, CONTROL 1).
  5. StartHeroLongFall().
  6. PlayCamera(track 4, WAIT 1, CAMERA_WAIT 1, speed 0.5): the track runs at half speed, so the wait is twice the track's length.
  7. Wait(0.5 s).
  8. ReturnToNormalCamera(-1, true).
  9. AddBlackboardMessage(type 3, value -1, eW 132).
  The reset of step 9 goes to row 132 (pack 1225), not to row 131, the row that was read. No script on the disc writes any other value than 1 to the type 3 entry of row 131 (the writers are the two burrow triggers of pack 1184, SPEC-0042), so once it is 1 it stays 1 until the whole board is cleared (SPEC-0030 row 149), and every further activation of pack 1220 in that time plays the fall again (High for the calls and the rows).
- Update: empty. Exit: empty.
- Confidence: High for the calls and their order.

### 783: Interior, a line ladder on flags, a teleport and an arrival (no Exit)

- Family: Interior. Exit is not exported.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x608.
- Init: RegisterEntityProximityCallback(W, entity 0, P, true); RegisterTeleportCallback(index 0, T, kind 13, W); RegisterActivateWorldCallback(A, W).
- Proximity P (entity):
  - The routine keeps one counter and no branch marker (shared counter, SPEC-0022 Line rotation patterns); the module restarts it on each entry. Every line is shown with the bracket SetConversationTarget; LevelMsg; EndConversation (High).
  - If flag 421 is set: lines 9, 10, 11 in turn.
  - Else if flag 420 is set: SetGameState(flag 421, true) and line 12 (no rotation; the next talk is in the 421 case).
  - Else if flag 419 is set: lines 13, 14, 15 in turn.
  - Else: SetGameState(flag 419, true) and line 16 (no rotation; the next talk is in the 419 case, which starts at line 13 on a fresh entry).
  - Test vector (fresh entry, flags 419 to 421 clear): talks show 16, 13, 14, 15, 13.
- Teleport index 0 (T): diagnostic line; if the trigger index is 0: AddBlackboardMessage(type 2, value 60, eW 31) and StartLeaveInterior(eW 44, -1, -1, no colour); then, in every case, Wait(3.0 s) (High).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 31); diagnostic line; if v is 60: MoveHero(locator 0, true, CONTROL 1). Then, if v is not -1: SetToNormalCamera(5.0, 0.0, true). Then, in every case: AddBlackboardMessage(type 2, value -1, eW 31) (High).
- Dormant routine: one counter shared by all cases, no marker, a two-line alternation (counter 0 shows the first line and sets 1; counter 1 shows the second and sets 0): flag 421 set gives lines 0 and 1; else flag 419 set gives lines 2 and 3; else lines 4 and 5. Each with the same bracket (High).
- Threads: none. Update: empty.
- Confidence: High.

### 784: Interior, conditional thread, a proximity line and a trigger with a hero walk (no Exit)

- Family: Interior. Exit is not exported.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 1 entry at 0x680, result word 0x600.
- Init first branches on flag 543:
  - Flag 543 clear: InitObjOn(object 2, false) and RegisterScriptTrigger(W, S1, index 1).
  - Flag 543 set: InitObjOn(object 3, false) is the call on this side.
- Init then, in every case: SlotAllocate(W, 1); SlotCreate(W, 1 entry, slot table in module data), its return value stored; RegisterEntityProximityCallback(W, entity 0, P, true); ControlThreadsAllocate(W, 1); ControlThreadStart(W, thread K, W).
- Proximity P (entity; High): one counter, no branch marker (shared counter, SPEC-0022 Line rotation patterns), restarted on each entry; every line is shown with the usual conversation bracket. If flag 591 is set: lines 0, 1, 2 in turn. If flag 591 is clear: SetGameState(flag 591, true) and line 3 (no rotation); the next talk is in the 591 case, which starts at line 0 on a fresh entry. Test vector (fresh entry, flag 591 clear): talks show 3, 0, 1, 2, 0.
- Thread K (runs once): if flag 590 is set and flag 591 is clear: SlotLoad(W, the stored slot, set 0, true, true); SetEntityUndamageable(entity 0, true, W).
- Trigger index 1 (S1), on every fire (no state test). Nothing happens when the shot word is set. Otherwise, in order:
  - If the confirm button (button 0) is not pressed and flag 543 is clear: DisplaySquareButtonContext(context 4), and the routine ends.
  - Otherwise (button pressed, or flag 543 set), and only when flag 543 is clear, the object is non-null and the attack word is zero:
    - Flag 542 clear: LevelMsg(line 5, W, true, WAIT 1).
    - Flag 542 set: WalkHeroAndOrient(locator 2, WAIT 1, CONTROL 1); PlayHeroAnim(animation 140, WAIT 0, CONTROL 1); PlayAnim(object 2, WAIT 0, speed 1.0); Wait(0.6 s); Wait(0.8 s); Sleep(15); LevelMsg(line 4, W, true, WAIT 1); SetGameState(flag 543, true).
  - With flag 543 set nothing runs, so the sequence plays once per save.
- Threads: thread K as above. Update: empty.
- Confidence: High.

### 837: Transition, a flag-driven world mask, a dormant chooser and a break routine called from Update

- Family: Transition.
- Module data tables (module offsets, SPEC-0030 section 1.6): the dormant slot word is at 0x604 (file value -1, no code stores it).
- Init, branch on flag 636:
  - If flag 636 is clear: InitObjOn(object 0, false); SetBreakableActive(breakable 3, false, W); SetWorldCollisMask(W, 1); SetWorldDisplayMask(W, 1).
  - If flag 636 is set: SetWorldCollisMask(W, 2); SetWorldDisplayMask(W, 2).
- No triggers or threads are registered.
- Chooser (dormant): tests flag 58, then 57, then 56. Flag 58 -> SlotLoad(W, slot word (file value -1, never stored), set 1, true, true); flag 57 -> set 2; flag 56 -> set 3; none -> set 0. Each has a diagnostic line. The four loads sit in one routine at the start of the module's code that nothing in the module refers to, so the runtime never reaches it (High; Open question 14). Each load would do nothing in the original in any case (SPEC-0032 Slot rules).
- Break routine (called from Update; see Update; live in play): PlaySound(sound 13, no position, false); PlayCamera(track 5, WAIT 0, CAMERA_WAIT 1, speed 1.0); MoveHero(locator 0, true, CONTROL 1); StartCameraShakeMode(shake type 2, 1.0, 1.0); Sleep(30); PlayAnim(object 0, WAIT 0, speed 0.8); WalkHero(locator 1, WAIT 0, CONTROL 0); Sleep(180); PlayCamera(track 6, WAIT 0, CAMERA_WAIT 1, speed 1.0); Sleep(40); StartCameraShakeMode(shake type 0, 1.0, 1.0); SetBreakableActive(breakable 3, true, W); Sleep(1); Break(breakable 3); SetWorldCollisMask(W, 2); SetWorldDisplayMask(W, 2); Wait(1.3 s); StartCameraShakeMode(shake type 0, 0.5, 1.0); Wait(2.0 s); ReturnToNormalCamera(-1, true). CTL (R-0318; High): MoveHero passes CTL 1 and WalkHero (not waited) passes CTL 0, so the hero is held from the walk call until the final ReturnToNormalCamera, whose release flag is true, puts the hero back in state 1; these are the only two hero or entity calls of the module.
- Update (runs every tick), using a module "armed" word (file value 0, written only by Update):
  - If flag 636 is set: nothing.
  - Else, if the armed word is 0: if IsBreakableIntact(breakable 2) is true, the armed word becomes 1. Nothing else happens on this tick.
  - Else (armed word non-zero): if IsBreakableIntact(breakable 2) is false: the break routine above runs, then SetGameState(flag 636, true).
  So the sequence runs once, on the first tick after breakable 2 has been seen intact and is then no longer intact (the hero broke it). Flag 636 then stops Update and makes the next Init take the flag-636-set branch (masks 2). The break routine and the flag 636 set are live in play, not dormant. Breakables 0, 1 and 2 are a three-stage switch group at one spot (SPEC-0048, Switch groups): breakables 1 and 2 are disabled at load and each appears when the one before it is broken, so breakable 2 becomes intact only when the second hit breaks breakable 1 (the break arms it); the armed word is therefore set only after two hits, and the scene starts after the third hit breaks breakable 2 (High; on a reload after a full break all three come back intact together, SPEC-0048, Switch groups). Breakable 3 is the wall that the scene itself breaks; its drop id is -1 and it has 7 pieces. Exit: empty.
- Edge cases: the dormant chooser's loads read a slot word that holds -1 in the file and is never stored in reached code (the same pattern as SPEC-0032 module 851), so they would do nothing in the original.
- Confidence: High for the Init branches, the break routine's calls, and the Update gates and flag 636 set.

### 1238: Exterior, a pickup watch, slot sets by flag and two threads

- Family: Exterior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 2 entries at 0x7f8, result word 0x604; 2 entries at 0x800, result word 0x608; 1 entry at 0x808, result word 0x60c.
- Init, in order: SlotAllocate(W, 3) when flag 50 is set, SlotAllocate(W, 2) when it is clear; SlotCreate(W, 2 entries, slot table A), its return value stored in the table A word; if flag 50 is set, SlotCreate(W, 2 entries, table B), its return value stored in the table B word; on both values of flag 50, SlotCreate(W, 1 entry, table C), its return value stored in the table C word; ControlThreadsAllocate(W, 2) when flag 50 is set, ControlThreadsAllocate(W, 1) when it is clear; ControlThreadStart(W, thread T1, W); if flag 50 is set, ControlThreadStart(W, thread T2, W); RegisterHeroPickupItemCallback(W, pickup P, false). (High: the thread count and the order follow flag 50.)
- Pickup P (hero picked up an item; the first word of the record is the item id): diagnostic line. If the item id is 83 and flag 579 is clear: SetGameState(flag 579, true); diagnostic line. Picking up item 83 therefore sets flag 579 once.
- Thread T1 (runs once), in order: diagnostic line.
  1. If flag 50 is set: diagnostic line; SlotLoad(W, the table A word, set 3, true, true). Then: if flag 567 is set and flag 568 is clear, SlotLoad(W, the table B word, set 1, true, true); otherwise (flag 567 clear, or flags 567 and 568 both set) SlotLoad(W, the table B word, set 2, true, true). Diagnostic line.
  2. If flag 50 is clear: SlotLoad(W, the table A word, set 0, true, true), with diagnostic lines (flag 49 is tested only to choose the diagnostic text; the load is the same either way).
  3. Then, on both flag-50 paths: if flag 578 is set and flag 579 is clear, SlotLoad(W, the table C word, set 4, false, true), in addition to the loads above. Diagnostic line.
  Each load reads the stored slot of the table named here (the table A word for sets 0 and 3, the table B word for sets 1 and 2, the table C word for set 4).
- Thread T2 (started only when flag 50 is set): while flag 567 is set and flag 568 is clear: if the hero holds at least four of item 82, SetGameState(flag 568, true); then Sleep(1 tick). Both flags are tested before the first pass and after every pass, and the thread ends for good as soon as flag 567 is clear or flag 568 is set. So when flag 567 is clear as the thread first runs, it ends at once, and setting flag 567 later in the same visit does not restart the watch (High).
- Update: empty. Exit: empty.
- Edge cases: the table B word is stored only when flag 50 is set, and T1 loads through it only on the flag-50-set path, so every load reads a stored slot.
- Confidence: High for Init, the pickup callback (flag 579), T1's set choice and T2 (the count test was confirmed against the module code).

### 857: Interior, two threads and a proximity line selector

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x610 and 0x614. Thread A keeps its own separate pair at 0x608 and 0x60c that the proximity routine never reads (High).
- Init: ControlThreadsAllocate(W, 2); ControlThreadStart(W, thread A, argument -1); ControlThreadStart(W, thread B, W); RegisterEntityProximityCallback(W, entity 0, P, true).
- Thread A (argument -1; runs once): if flag 59 is set: SetConversationTarget(argument); LevelMsg(line 0, W, true, WAIT 1); EndConversation. Else if flag 56 is set: LevelMsg(line 2) with the same bracket. Else LevelMsg(line 4) with the same bracket. Each case is the first line of a two-line alternation (lines 0 and 1, 2 and 3, 4 and 5; one counter, one marker); since the thread runs once, lines 1, 3 and 5 are never reached (High).
- Thread B (runs once): SetToNormalCamera(5.0, 0.0, true).
- Proximity P (entity; High): every line with the bracket SetConversationTarget(entity); LevelMsg; EndConversation; branch marker plus counter, restarted on each entry; each case is a three-line cycle that restarts at its first line when the case changes. Flag 59 set: lines 6, 7, 8 in turn. Else flag 56 set: lines 9, 10, 11 in turn. Else lines 12, 13, 14 in turn.
- Update: empty. Exit: empty.
- Confidence: High.

### 776: Interior, a proximity selector, a world-activate hook and a teleport (no Exit)

- Family: Interior. Exit is not exported.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x688.
- Init: RegisterEntityProximityCallback(W, entity 0, P, true); RegisterTeleportCallback(index 0, T, kind 13, W); RegisterActivateWorldCallback(A, W).
- Proximity P (entity): one routine; every line is shown with the conversation bracket (SetConversationTarget(entity, true); LevelMsg; EndConversation). Order (High):
  1. WhichHeroIsActive() is read first. If it is 1, Random(1, 3) is drawn, and the cycle of step 2 is taken only when the draw is 1. Otherwise go to step 3.
  2. Cycle (hero 1 and draw 1): lines 14, 15 and 16 in turn, from a position counter that starts at 0. Counter 0 shows line 14 and sets the counter to 1; counter 1 shows line 15 and sets it to 2; any other value shows line 16 and sets it to 0. Step 3 is skipped.
  3. Flag branch: flag 68 set -> line 8; flag 68 clear -> line 11. The position counter is set to 1 on this path.
  The routine shows exactly one line per talk. No test of this module shows line 0 or line 2 (see the dormant routines below).
- Teleport index 0 (T): diagnostic line; if the trigger index is 0: AddBlackboardMessage(type 2, value 10, eW 31) and StartLeaveInterior(eW 44, -1, -1, no colour); then, in every case, Wait(3.0 s) (High).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 31); if v is 10: MoveHero(locator 1, true, CONTROL 1). Then, if v is not -1: SetToNormalCamera(5.0, 0.0, true). Then, in every case: AddBlackboardMessage(type 2, value -1, eW 31) (High).
- Dormant routines: three routines that nothing registers or starts, each taking the talking entity as its argument and using the conversation bracket. One is a two-line alternation on its own counter, shared by both cases (counter 0 shows the first line and sets 1; counter 1 shows the second and sets 0): flag 68 set gives lines 0 and 1, flag 68 clear lines 2 and 3. The second shows line 4 when WhichHeroIsActive() returns 0, else line 5. The third shows line 7 when WhichHeroIsActive() returns 1, else line 6 (High).
- Update: empty.
- Confidence: High for the calls and the proximity order.

### 858: Interior, two threads and a proximity routine with item checks

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): proximity routine 1 at 0x690 and 0x694. Thread A keeps its own separate pair at 0x688 and 0x68c that the proximity routine never reads (High).
- Init: ControlThreadsAllocate(W, 2); ControlThreadStart(W, thread A, argument 0); ControlThreadStart(W, thread B, W); RegisterEntityProximityCallback(W, entity 0, P, true).
- Thread A (argument 0; runs once): if flag 59 is set: SetConversationTarget(argument); LevelMsg(line 0); EndConversation. Else if flag 56 is set: LevelMsg(line 2). Else LevelMsg(line 4). As in 857, each is the first line of a two-line alternation (second lines 1, 3, 5 are never reached by a thread that runs once; High).
- Thread B (runs once): SetToNormalCamera(5.0, 0.0, true).
- Proximity P (entity), in order:
  1. If flag 56 is set and flag 512 is clear: SetGameState(flag 512, true); LevelMsg(line 6) with the bracket.
  2. If flag 56 and flag 512 are set, and flag 514 is clear, and the hero holds item 73: RemoveItemFromHero(item 73, 1); SetGameState(flag 513, true); SetGameState(flag 514, true); LevelMsg(line 7).
  3. Otherwise a rotating line set chosen by flags: flag 59 set -> lines 8, 9, 10 (set 1); flag 59 clear and flag 56 set -> lines 11, 12, 13 (set 2); both clear -> lines 14, 15, 16 (set 3). Two module words keep the last set (file value 0) and a counter (file value 0). When the chosen set differs from the last set, the last set becomes the chosen one and the counter becomes 0. Then counter 0 gives the first line of the set and counter 1, counter 1 gives the second line and counter 2, any other counter gives the third line and counter 0.
  - Branch 1 runs only when flag 56 is set and flag 512 is clear. Branch 2 is tested when branch 1 does not run: flag 56 set, flag 514 clear and item 73 held. Branch 3 runs when neither does. Exactly one line is shown per talk, with the bracket SetConversationTarget(record entity, true); LevelMsg(line, W, true, WAIT 1); EndConversation.
  - This is an interior, so both words are 0 again on each entry.
- Update: empty. Exit: empty.
- Confidence: High.

### 906: Exterior, a per-tick navigation pass over 18 character slots, with routines registered from Init

- Family: Exterior.
- CTL values (R-0318; High): the only hero or entity call that takes CTL is the hero placement of the activate-world routine, with CTL 1. No CTL 0 call exists in this module.
- Module data tables (module offsets, SPEC-0030 section 1.6): navigation table at 0x800: 18 words, one per entity number 0 to 17 (the unit of the per-tick pass), zero in the file; Init sets all 18 to -1, and the pass replaces a -1 by the closest navmesh id once the host returns one. World pointer at 0x700. Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 1 entry at 0x7d8, result word 0x704.
- Init (no branch; every call runs on every load, High), in order: the world pointer W is kept in a module word; the table reset (below); RegisterActivateWorldCallback(A, W); RegisterScriptTrigger(W, button routine, index 2); RegisterScriptTrigger(W, long-fall routine L0, index 0); RegisterScriptTrigger(W, long-fall routine L1, index 1); SlotAllocate(W, 1); SlotCreate(W, 1 entry, slot table in module data), its return value stored in the slot word; RegisterHeroPickupItemCallback(W, pickup P, false); ControlThreadsAllocate(W, 1); ControlThreadStart(W, thread T, argument 0).
- Table reset (first step of Init): sets all 18 entries of the nav-mesh table (module data) to -1 (unassigned). No host call.
- Update (runs every tick, ungated): calls the navigation routine, then the assignment routine.
  - Navigation routine: for each slot 0 to 17 whose table entry is -1: entry = GetClosestNavMeshId(W, slot) (the result is always written back; a diagnostic line when it is not -1). Slots whose entry is already assigned are not queried again.
  - Assignment routine: for each slot 0 to 17: if the entry is not -1, CharacterNavmeshAssign(slot, entry); then DisableVillagerSocialize(slot), for every slot. Both run every tick, so an assigned slot is re-assigned each tick.
- Pickup P (hero picked up an item; the first word of the record is the item id): if the item id is 24: SetGameState(flag 406, true). Nothing else.
- Trigger index 2 (button routine; no record test): if the confirm button is not pressed: DisplaySquareButtonContext(context 6). If pressed: diagnostic line; StartExteriorReplacementLoad(eW 65, -1, no colour).
- Trigger index 0 (L0; no record test): StartHeroLongFall; PlayCamera(track 0, WAIT 1, CAMERA_WAIT 0, speed 1.0); SetToNormalCamera(0.3, 0.0, true).
- Trigger index 1 (L1; no record test): the same as L0 with camera track 1: StartHeroLongFall; PlayCamera(track 1, WAIT 1, CAMERA_WAIT 0, speed 1.0); SetToNormalCamera(0.3, 0.0, true).
- Activate-world A (no blackboard test; runs on every activation): sets the fade colour to black; FadeScreenOut(fade black, 0.0 s, WAIT 1); MoveHero(locator 0, true, CONTROL 1); SetToNormalCamera(10.0, 0.0, true); FadeScreenIn(fade black, 1.0 s, WAIT 0).
- Thread T (started by Init, runs once): SlotLoad(W, the stored slot, set 0, false, true). Init stores the SlotCreate result (count 1) into the word that this load reads, so the load uses that slot.
- Every routine above is live in play: Init registers or starts each one with no test in front of it, and the only gates inside them are the ones stated (button, item id, table entries).
- Exit: empty.
- Edge cases: the nav-mesh table is zero in the module file but Init resets it to -1 before Update first runs, so every slot is queried on the first tick. The two long-fall triggers have no record or state test, so they act on every call the runtime makes for them (SPEC-0030 trigger rules).
- Confidence: High for the Init order and arguments, the table reset, the Update routines and the write-back, the pickup flag, the three trigger bodies, activate-world A and the slot load.

### 786: Interior, a three-flag proximity line ladder, a teleport and an arrival (Exit exported)

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x708 and 0x70c.
- Init: RegisterEntityProximityCallback(W, entity 0, P, true); RegisterTeleportCallback(index 0, T, kind 13, W); RegisterActivateWorldCallback(A, W).
- Proximity P (entity):
  - The routine keeps a branch marker and a counter (SPEC-0022 Line rotation patterns); the module restarts both on each entry. Every line is shown with the bracket SetConversationTarget; LevelMsg; EndConversation (High).
  - If flag 425 is set: lines 10, 11, 12 in turn.
  - Else if flag 424 is set: SetGameState(flag 425, true) and line 13 (no rotation; the next talk is in the 425 case).
  - Else if flag 423 is set: lines 14, 15, 16 in turn.
  - Else if flag 76 is set: SetGameState(flag 423, true) and line 17 (no rotation; the next talk is in the 423 case).
  - Else: lines 18, 19, 20, 21 in turn (a four-line cycle).
  - Test vector (fresh entry, flags 423 to 425 clear, flag 76 set): talks show 17, 14, 15, 16, 14.
- Teleport index 0 (T): diagnostic line; if the trigger index is 0: AddBlackboardMessage(type 2, value 20, eW 31) and StartLeaveInterior(eW 44, -1, -1, no colour); then, in every case, Wait(3.0 s) (High).
- Activate-world A: diagnostic line; v = GetBlackboardMessageValue(type 2, eW 31); diagnostic line. If v is 20: MoveHero(locator 1, true, CONTROL 1). Then, if v is not -1: SetToNormalCamera(5.0, 0.0, true). Then, in every case: AddBlackboardMessage(type 2, value -1, eW 31) (High).
- Dormant routine: one counter shared by all cases, no marker; every case is a two-line alternation (counter 0 shows the first line and sets 1; counter 1 shows the second and sets 0). Flag 425 set gives lines 0 and 1; else flag 423 set gives lines 2 and 3; else flag 76 set gives lines 4 and 5; else the line depends on WhichHeroIsActive(): counter 0 shows line 6 for hero 0 and line 7 otherwise, counter 1 shows line 8 for hero 0 and line 9 otherwise. With the bracket (High; every path is determined).
- Update: empty. Exit: empty.
- Confidence: High for the calls and the proximity chain.

### 1251: Interior, an item-activation thread, an on-enter callback and an item-ask dialogue chain

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 1 entry at 0x780, result word 0x704. Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): entity 0 at 0x70c and 0x710.
- Init: SlotAllocate(W, 1); SlotCreate(W, 1 entry, slot table in module data), its return value stored; ControlThreadsAllocate(W, 1); ControlThreadStart(W, thread A, W); RegisterEntityProximityCallback(W, entity 0, P, true); RegisterOnEnterCallback(callback E, W, index 0); RegisterItemAskAboutCallback(W, item 154, callback Q, true).
- Thread A (runs once): SlotLoad(W, the stored slot, set 0, true, false). Then ItemActivate(W, the stored slot, ordinal, snap false, placed true, no position override, no facing override), with ordinal 0 when flag 460 is set and 1 when it is clear; the result (the item handle) is kept in a module word. The first integer is the SlotCreate result (the stored slot, 0 in play), not a separate item slot, and the ordinal counts the item placements of the region that the load put in that slot (High). The load has activate false, so the region spawns none of its own placements; only the chosen one appears.
  - The region of set 0 holds two Witch's Wand (item 114) shop records at the same point (-21.669, 2.918, -0.756): ordinal 0 is priced 3000 Neopoints and ordinal 1 is priced 10000. So until the hand-in of proximity branch 3 (flag 460 clear) the wand is on sale at 10000, and once flag 460 is set it is on sale at 3000 (SPEC-0021 and SPEC-0050 describe the shop records). Snap false keeps the stored height 2.918 (no ground snap); placed true makes it a static placed item that never expires; with no override vectors it sits at the placement's own point and facing (High).
- On-enter callback E (index 0): flag 460 set: line 18 when flag 273 is set, else line 19. Flag 460 clear and flag 457 set: line 20 when the hero holds item 49, else line 21. Both clear: line 22 when the hero holds item 49, else line 23. Each with the bracket SetConversationTarget(record entity, true); LevelMsg(line, W, true, WAIT 1); EndConversation.
- Item-ask callback Q (item 154): LevelMsg(line 24, W, true, WAIT 1). No condition is recorded. It never runs: item-ask callbacks never fire on disc (SPEC-0030, Item ask-about), so a rewrite must not show line 24.
- Proximity P (entity): at most one line per talk, with the same bracket as E. The first branch that applies runs:
  1. Flag 585 set and flag 586 clear: RemoveAllOfItemFromHero(item 84); SetGameState(flag 586, true); line 28.
  2. Flag 460 set: flag 273 set -> line 29; else flag 270 set -> line 30; else the rotating pair 31, 32.
  3. Flag 457 set and item 49 held: SetGameState(flag 460, true); line 33 when flag 270 is set, else line 34; then RemoveAllOfItemFromHero(item 49); ItemDeactivate(W, the item handle); ItemActivate(W, the stored slot, 0, false, 1, 0, 0). The line is shown after these item steps.
  4. Flag 457 set and item 49 not held: the rotating set 35, 36, 37.
  5. Otherwise (flags 460 and 457 clear): SetGameState(flag 457, true) and line 38 when flag 273 is set, else line 39 when flag 270 is set, else line 40.
  - Dormant routine (nothing registers or starts it): flag 460 set -> line 25; else flag 457 set -> line 26; else line 27, via LevelMsg alone (no bracket) (High).
  - Rotations: one set word and one counter in module data (both file value 0) serve both rotating sets, and both sets use the same set number 2. On entry to a rotating branch the counter is set to 0 only when the set word is not yet 2. Pair 31, 32: counter 0 gives 31 and counter 1; counter 1 gives 32 and counter 0; counter 2 (left by the other set) gives no line and stays 2. Set 35, 36, 37: counters 0, 1, 2 give 35, 36, 37 and the counter advances to 1, 2, 0.
  - This is an interior, so both words are 0 again on each entry. The item handle is the word that thread A's ItemActivate result was written to; the stored slot is the SlotCreate result.
- Update: empty. Exit: empty.
- Confidence: High.

### 855: Interior, two threads and an item-gated proximity line

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): proximity routine 1 at 0x710 and 0x714. Thread C keeps its own separate counter and set-number pair at 0x708 and 0x70c; the proximity routine never reads it, so a talk after the thread's line starts its own cycle at the first line (High).
- Init: ControlThreadsAllocate(W, 2); ControlThreadStart(W, thread C, argument 0); ControlThreadStart(W, thread B, W); RegisterEntityProximityCallback(W, entity 0, P, true).
- Thread C (argument 0; runs once): if flag 463 is set: LevelMsg(line 0). Else if flag 462 is set and the hero holds item 22: LevelMsg(line 2). Else if flag 462 is set and item 22 is not held: LevelMsg(line 3). Else if flag 59 is set: LevelMsg(line 5). Else if flag 56 is set: LevelMsg(line 6). Else LevelMsg(line 8). Each with the bracket (target = the argument). Lines 0, 3, 6 and 8 are the first lines of two-line alternations (second lines 1, 4, 7 and 9 are never reached by a thread that runs once); lines 2 and 5 are single lines (High).
- Thread B (runs once): SetToNormalCamera(5.0, 0.0, true).
- Proximity P (entity):
  - Every line is shown with the usual conversation bracket (High). The routine keeps a branch marker and a counter; a rotating case is a three-line cycle that restarts at its first line when the case changes, and the module restarts on each entry.
  - If flag 463 is set: lines 10, 11, 12 in turn.
  - Else if flag 462 is set and item 22 is held: SetGameState(flag 463, true); RemoveItemFromHero(item 22, 1); GiveItemToHero(item 122, 1, false); line 13 (no rotation; the next talk is in the 463 case).
  - Else if flag 462 is set and item 22 is not held: lines 14, 15, 16 in turn.
  - Else if flag 59 is set: SetGameState(flag 462, true) and line 17 (no rotation; the next talk is in the 462 case).
  - Else if flag 56 is set: lines 18, 19, 20 in turn.
  - Else lines 21, 22, 23 in turn.
- Update: empty. Exit: empty.
- Confidence: High.

### 1152: Exterior, a proximity ladder, two teleports, a world-activate branch and a slot choice

- Control options (CTL; R-0318; High; SPEC-0030 Layout section 2.1). Both sites, the hero moves of the activate-world routine, pass CTL 1. Nothing is left in script hold.

- Family: Exterior. Exit is not exported.
- Module data tables (module offsets, SPEC-0030 section 1.6): Slot tables (SlotCreate arrays; the values only size the buffer, SPEC-0030 row 207): 3 entries at 0x830, result word 0x78c.
- Init: SlotAllocate(W, 1); SlotCreate(W, 3 entries, slot table in module data), its return values stored; ControlThreadsAllocate(W, 1); ControlThreadStart(W, thread S, W); RegisterEntityProximityCallback(W, entity 0, P, true); RegisterTeleportCallback(index 1, T1, kind 13, W); RegisterTeleportCallback(index 0, T0, kind 13, W); RegisterActivateWorldCallback(A, W).
- Proximity P (entity), one line per talk with the bracket SetConversationTarget(record entity, true); LevelMsg(line, W, true, WAIT 1); EndConversation. The first test that holds picks the line:
  - Flag 29 set: rotating set 1, lines 1, 2, 3.
  - Flag 28 set: line 4 (no rotation; the set word and counter are unchanged).
  - Flag 27 set: rotating set 2, lines 5, 6, 7.
  - Flags 23 and 633 both set: flag 167 set -> rotating set 3, lines 8, 9, 10; else flag 162 set -> rotating set 4, lines 11, 12, 13; else SetGameState(flag 162, true) and line 14.
  - Otherwise (flag 23 clear or flag 633 clear): rotating set 5, lines 15, 16, 17.
  - Rotation rule: a set word and a counter in module data (both file value 0). When the chosen set differs from the set word, the set word takes the chosen set and the counter becomes 0. Counter 0 gives the first line and counter 1; 1 gives the second and 2; 2 gives the third and 0. This is an exterior, so the words keep their values while the pack stays resident (SPEC-0030, Module lifetime).
- Teleport index 1 (T1): diagnostic line; AddBlackboardMessage(type 2, value 90, eW 106); StartExteriorReplacementLoad(eW 106, -1, no colour).
- Teleport index 0 (T0): diagnostic line; AddBlackboardMessage(type 2, value 90, eW 126); StartExteriorReplacementLoad(eW 126, -1, no colour).
- Activate-world A: v = GetBlackboardMessageValue(type 2, eW 119). If v is 110: MoveHero(locator 1, true, CONTROL 1); SetToNormalCamera(10.0, 0.0, true). Otherwise (any other value, including 90): MoveHero(locator 0, true, CONTROL 1); SetToNormalCamera(10.0, 0.0, true).
- Thread S (runs once): if flag 31 is set: SlotLoad(W, the stored slot, set 2, true, true). Else if flag 30 is set: SlotLoad(the stored slot, set 1). Else SlotLoad(the stored slot, set 0). The activate argument is true in each load.
- Update: empty. Exit: none exported.
- Confidence: High.

### 1429: Interior, two threads, a proximity line selector, a buy-item line and a teleport

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): proximity routine 1 at 0x790.
- Init: stores the world; RegisterEntityProximityCallback(W, entity 0, P, true), made once through a small helper that reads the stored world, so it is a valid registration (High); RegisterTeleportCallback(index 0, T, kind 13, W); RegisterHeroBuyItemCallback(W, B, false); ControlThreadsAllocate(W, 2); ControlThreadStart(W, thread K, W); ControlThreadStart(W, thread C, argument 0).
- Thread C (argument 0; runs once): if flag 93 is set: SetConversationTarget(argument); LevelMsg(line 0); EndConversation. Else if flag 92 is set: LevelMsg(line 3). Else LevelMsg(line 6). Each with the bracket. Lines 0, 3 and 6 are the first lines of three-line rotations (0, 1, 2; 3, 4, 5; 6, 7, 8) on one counter, so the later lines are never reached by a thread that runs once (High).
- Thread K (runs once): SetToNormalCamera(5.0, 0.0, true).
- Proximity P (entity): a rotating line with one counter in module data (file value 0) shared by all three sets and never reset on a change of set: flag 322 set -> lines 11, 12, 13; else flag 236 set -> lines 14, 15, 16; else lines 17, 18, 19. Counter c (0, 1 or 2) gives the set's line c + 1 (first, second, third) and becomes (c + 1) mod 3. With the bracket SetConversationTarget(record entity, true); LevelMsg(line, W, true, WAIT 1); EndConversation. This is an interior, so the counter is 0 on each entry.
- Teleport index 0 (T): AddBlackboardMessage(type 2, value 60, eW 151); StartLeaveInterior(eW 156, -1, -1, no colour). The routine has no diagnostic line and no wait.
- Buy-item callback B: if the item id (first word of the record) is 109 and flag 248 is clear, it writes 1 into the record's flag word and shows LevelMsg(line 20, W, true, WAIT 1). The nonzero flag word cancels the buy (SPEC-0030 row 260), so item 109 (Golden Shield) cannot be bought here while flag 248 is clear. Any other buy keeps the flag word 0 (the registration passes false) and goes through.
- Update: empty. Exit: empty.
- Edge cases: there is exactly one proximity registration. Two further routines are present but nothing registers or starts them (dormant): each shows one line in the conversation bracket, line 9 in the first and line 10 in the second, on the stored entity (High).
- Resident in E: the module of 1429 is the same module as in 1430, 1431 and 1433, and 1427 streams 1429, 1430 and 1431 into the exterior buffer. A module is started by the family of the buffer it is loaded into, so none of the routines above runs for 1429, 1430 or 1431 in E: no proximity talk, no teleport callback (door 0 has no callback and takes the default door rule, which has no destination for these packs), no buy-item hook, no threads, no Update or Exit. The module runs only in 1433, which is entered from 1300 as an interior (SPEC-0006, Edge cases, Interior-kind packs in E). The hero cannot stand in 1429, 1430 or 1431 in play.
- The pack 1433 visit, in order (Act 2 reaches it from teleport 0 of pack 1300 while flag 94 is clear; High unless marked). Arrival: the interior's only entry record, entry 0 at (0.00, 1.16, 0.00) facing +z, is the landing (interior entry -1 means entry 0); the landing height is probed from 6.0 above and the highest ground at or below that is the floor, 0.0, so the hero stands at (0, 0, 0). Init then registers the callbacks and starts the two threads (the camera thread first). The greeting thread's first act is the line, on the first tick it runs: Vorsh, entity 0, is the conversation target, and the line is the first line of the set chosen by flag 93 (line 0), else flag 92 (line 3), else line 6. In Act 2 before the bed scene sets 92 that is line 6. The greeting thread keeps its own counter and branch marker at module data 0x788 and 0x78c (both 0 in the file); the talk rotation has the separate counter at 0x790, so a greeting never advances it. The box closes on the Square press after its last page; nothing else waits on it.
- Vorsh (High): one character in the pack's embedded block, entity 0: monster type 86, variant 1, townsfolk class, placement mode 0 (stands idle; no route), at (11.87, 0.00, -0.06) facing -x (0.07 toward +z); the landing is 11.9 from him and he faces it, so his greeting mode (SPEC-0056) starts when the hero comes within 6.0 with her in his front half and stays on until she is 12.0 away or behind him. He is the only character: no enemy, no other townsfolk, no pet. The proximity callback was registered with its flag set, so it fires on the Action press with Vorsh as the hero's candidate within 5.8 (SPEC-0056, Proximity callbacks and items); each press runs the rotation above (Act 2: flags 322 and 236 are clear, so the third set: first press line 17 (several pages, the "Oh!" / "Yes?" exchange), then 18, then 19, then 17 again; the counter is shared with the other two sets and is 0 on every entry). All 21 lines of the pack's table are spoken by Vorsh except line 20 (the hero's refusal for the Golden Shield). Lines 1, 2, 4, 5, 7 and 8 are never shown (they are the later lines of the three greeting rotations that a thread that runs once never reaches), and 9 and 10 belong to the dormant routines.
- Exit (High): the pack's only trigger-type volume is kind 7 volume 0, the teleport: a flat rectangle in the plane z = 17.64 (zero thickness), x from -4.42 to 4.61, y 0.03 to 10.67; the hero is inside it within 1.175 of the plane, so from z = 16.47 on. The floor runs to about z = 17.0 (a wall stops a hero just short of the plane), so the door is reached by walking 16.5 straight ahead of the entry. It shows the Square prompt (context 13) and the engine's door rule waits for a Square press; unlike the pack 1300 teleports this callback tests no press of its own. On confirm it posts value 60 for slot 151 (pack 1300) and starts the leave-interior with transition slot 156 (pack 1344), plane -1 and entry -1: the hero returns to the exterior and pack 1300's activate-world step puts her at its locator 6 (SPEC-0045); pack 1344 is queued for the transition buffer. No fade colour is passed. There is no save point, no other door, no breakable, no script object, no kind-4 volume that fires anything and no music change in the pack.
- What changes with flags (High): only the greeting set (93, 92), the talk set (322, 236) and the Golden Shield refusal (248; SPEC-0050). In Act 2 the visit always sees 322 clear; 236 is set by the bed scene together with 92, after which pack 1300 cannot be entered until the Act 3 start. The music row is the pack's own (type-1001 record: key 11070, selector 0, row 192: stream 173, bank 30, sound block kept, as in packs 1428 and 1432), and with selector 0 the run-time music flag is never set, so the music is the same at every point of the story.
- Items in the pack (SPEC-0050 for the economy): seven flag-1 stock points on counters at height 2.2 to 2.3 (snap byte 0, so the stored height is used) and one flag-0 point, a Sun Mote (item 171) at (13.37, 9.37, 10.05) with the luck gate set and the snap byte set: it is placed at the ground under it plus 0.5, 9.843 (ground 9.343 on the spiral's step, entry 12 of the pack's ground list), which is 9.8 above the floor. Corrected: a hero can reach it (High for the geometry and the jump rule, not played). No floor leads up, but a ladder stands on the floor at (-9.54, 8.57), facing the middle of the room (width 1.63, top 12.51), and its top is the west deck, a flat ground at 12.04 (x -19.2 to -6.6, z -6.2 to 16.8). The item's deck (9.34, x 5.0 to 19.5, z -3.8 to 18.1) lies 11.8 across open air from the west deck's edge at (-6.7, 11.5) and 2.7 lower; neither edge has a rail and no volume stands in the way, and a running jump carries more than 14 units on flat ground (SPEC-0033, Behavior 50). A hero who falls short lands on the floor. The Mote is there only on visits where the luck gate lets it spawn (SPEC-0021). All seven stock points are within 3.6 horizontally of floor a hero can stand on (SPEC-0050 buy range 4.0).
- Confidence: High.

### 856: Interior, an item-ask line set, a buy-item line and a proximity selector

- Family: Interior.
- Module data tables (module offsets, SPEC-0030 section 1.6): Words written by the proximity, on-enter and item-ask routines (in the common line rotation the lower word of a pair is the line counter and the next the branch marker or mode; other writes are latches; all 0 in the file): proximity routine 1 at 0x790 and 0x794. Thread C keeps its own separate pair at 0x788 and 0x78c that the proximity routine never reads (High).
- Init: ControlThreadsAllocate(W, 2); ControlThreadStart(W, thread C, argument 0); ControlThreadStart(W, thread K, W); RegisterEntityProximityCallback(W, entity 0, P, true); RegisterItemAskAboutCallback(W, item 100, Q1, true); RegisterItemAskAboutCallback(W, item 107, Q2, true); RegisterItemAskAboutCallback(W, item 113, Q3, true); RegisterHeroBuyItemCallback(W, B, false).
- Thread C (argument 0; runs once): if flag 59 is set: SetConversationTarget(argument); LevelMsg(line 0); EndConversation. Else if flag 56 is set: LevelMsg(line 2). Else LevelMsg(line 4). With the bracket. As in 857, each is the first line of a two-line alternation that a thread running once cannot advance (High).
- Thread K (runs once): SetToNormalCamera(5.0, 0.0, true).
- Proximity P (entity; High): with the bracket; branch marker plus counter, restarted on each entry; each case is a three-line cycle that restarts at its first line when the case changes. Flag 59 set: lines 10, 11, 12 in turn. Else flag 56 set: lines 13, 14, 15 in turn. Else lines 16, 17, 18 in turn.
- The three item-ask callbacks below never run in play (the host's item ask-about lookup finds no record for ids of 10 or more; SPEC-0030, Item ask-about; High). A rewrite must not show lines 6 to 9; they are listed for completeness only.
- Item-ask Q1 (item 100): SetConversationTarget(0); LevelMsg(line 6); EndConversation.
- Item-ask Q2 (item 107): SetConversationTarget(0); LevelMsg(line 7); EndConversation.
- Item-ask Q3 (item 113): line 8 when WhichHeroIsActive() returns 0, else line 9, in the bracket SetConversationTarget(0); LevelMsg; EndConversation.
- Buy-item callback B: if the item id is 113 and flag 220 is clear, it writes 1 into the record's flag word, which cancels the buy (SPEC-0030 row 260), and shows LevelMsg(line 19, W, true, WAIT 1). So item 113 (Enchanter's Wand) cannot be bought here while flag 220 is clear; other buys go through.
- Update: empty. Exit: empty.
- Confidence: High.

## Edge cases and error handling

- Null world registration: a registration whose world argument is null is refused and registers nothing (SPEC-0030). No module of this spec makes such a registration.
- Trigger index not in the table: ignored (SPEC-0030).
- Dormant routines: present in 788, 789, 783, 787, 776, 786, 1251 and 1429, and the chooser in 837 (not reached from init or from a registered callback; no reference to any of them exists in its module). A reimplementation must not run them. The routines of 906 registered or started by Init (button trigger, both long-fall triggers, activate-world A, pickup P, thread T) and the 837 break routine called from Update are live in play, not dormant. The item-ask callbacks of 856 (items 100, 107 and 113) and 1251 (item 154) are registered but never run (SPEC-0030, Item ask-about), so lines 6 to 9 of 856 and line 24 of 1251 are never shown.
- Update work: 906 does per-tick work (navigation and villager calls). 837's Update arms a word while breakable 2 is intact and, when it is later found broken, runs its break routine and sets flag 636. 1427 clears its once-flag. All other modules have an empty Update.
- Missing Exit: 788, 789, 783, 784, 776 and 1152 do not export Exit. Nothing is run for them on exit (SPEC-0030).
- Slot ids: the loads in 1225, 809, 1259, 947, 1220, 784, 1238, 1251 and 1152 use the slot number that the module's SlotCreate stored (SPEC-0032 Slot rules). The loads through a slot word that no code stores are in 837 (4 loads, High); all four are in a dormant routine and do nothing in the original. The call path does not remap the file value. The 906 word is stored by Init (SlotCreate, count 1), so its load in the thread T routine uses that slot.
- Slot words stored in play (confirmed against the module code): each SlotCreate result of this spec is stored by the straight-line code that follows its call, with no branch in between, so none is stored under the debug query. The only flag gate on a store is 1238's table B, which is created and stored only on the flag-50-set path. 1225, 1220, 784, 1251 and 1152 store one word each. 809 stores its word in Init (after its SlotCreate call, in play). 1259 and 947 store their word in Init. 1238 stores three words: table A always, table C always, and table B only on the flag-50-set path. The loads listed above read these same words.
- Slot rule: SlotCreate returns the slot number, or -1 when no slot is free. A SlotLoad or SlotReset through a slot word that no code stores does nothing in the original (the call path does not remap -1); a load into a slot number that has no SlotCreate buffer loads nothing, and no shipped script makes one (SPEC-0032 open question 13).
- Diagnostic lines: diagnostic output has no game-state effect and may be skipped.
- Blackboard value -1: used as a reset after a read (several modules write -1 back after reading the value).
- Trigger fields +0x20 (shot word) and +0x24 (attack word): 784 S1 ignores a hero shot and needs a non-attacking body for its line and walk; 799 S0 ignores a hero shot (SPEC-0030 section 3).
- Line sets: every line choice of this spec, the unused routines included, is fully given in its section.
- Rotating lines (787, 858, 1251, 1152, 1429) keep their counter, and for 858, 1251 and 1152 also a word naming the current set, in module data. An interior (all of these but 1152) restarts them at their file value 0 on each entry.
- Buy refusals: 1429 (item 109 while flag 248 is clear) and 856 (item 113 while flag 220 is clear) cancel the buy by writing 1 into the buy record's flag word.

## Test vectors

- 776, proximity routine with WhichHeroIsActive() 2 and flag 68 clear: LevelMsg(line 11) with the conversation bracket. With hero 1 and the draw 1 on the first visit: LevelMsg(line 14); the next such visit shows line 15, then line 16, then line 14 again.
- 1427, the first trigger callback in a tick is index 0 and the override is 187; a second index 2 callback in the same tick does nothing.
- 1152, activate-world with blackboard value 110 -> MoveHero(locator 1, true, CONTROL 1), then SetToNormalCamera(10.0, 0.0, true). Value 90 -> locator 0.
- 1253, activate-world with value 20 -> MoveHero(locator 1, false, CONTROL 1), FadeScreenIn(0.5 s), StartHeroLongFall, PlayTrackHeroCamera(track 6, speed 1.0), Wait(1.5 s), ReturnToNormalCamera.
- 1238, loaded with flags 50 and 567 set and flag 568 clear: once the hero holds four or more of item 82, thread T2 sets flag 568 on its next tick and ends.
- 809, with the debug-mode query returning false (play mode): SlotAllocate(W, 1), SlotCreate(W, 5 entries) with its return value stored, ControlThreadsAllocate(W, 1) and ControlThreadStart(W, thread D, W) run; no SetGameState call runs.
- 857, thread A (argument -1) with flag 59 clear and flag 56 set -> LevelMsg(line 2).
- 1259, trigger index 2 with the object pointer set, the first fire after load -> SlotReset(W, the stored slot), then SlotLoad(W, the stored slot, set 2, true, true). Another fire of index 2 -> nothing; a fire of index 3 -> reset and set 3; index 2 again -> reset and set 2.
- 837, flag 636 clear and the armed word 0: tick 1 with breakable 2 intact -> the armed word becomes 1, no other call. Tick 2 with breakable 2 still intact -> nothing. Tick 3 with breakable 2 broken -> the break routine runs, then SetGameState(flag 636, true); later ticks do nothing.
- 799, trigger index 3 entered three times (object set, state 1, item 12 not held, flag 416 set), counter starting at 0 -> no line, LevelMsg(line 1), no line.
- 947, thread H readings 0.5, 0.2, 0.19 on three ticks -> LevelMsg(line 3) on the third tick only, then the thread ends.
- 906, pickup of item 24 -> SetGameState(flag 406, true); pickup of any other item -> nothing.
- 1253, activate-world with value 30 -> MoveHero(locator 2, false, CONTROL 1), then the fall with PlayTrackHeroCamera(track 7). With no message (value -1) -> MoveHero(locator 0, false, CONTROL 1) and track 5.
- 787, flag 447 set (synthetic: a new game never sets it): talk with 520 Neopoints -> SetGameState(448, true), RemoveNeopoints(500), line 3; a second talk (20 left) -> line 4. Flag 447 clear, seven talks in one visit -> lines 5, 6, 7, 8, 9, 10, 5.
- 784, trigger index 1 with flag 543 clear, flag 542 set, button pressed, object set, shot and attack words 0 -> WalkHeroAndOrient(2), PlayHeroAnim(140), PlayAnim(2), Wait(0.6 s), Wait(0.8 s), Sleep(15), LevelMsg(4), SetGameState(543, true). The same with the attack word 1 -> nothing. Button not pressed -> DisplaySquareButtonContext(4) only.
- 858, flags 56 and 512 set, flag 514 clear, item 73 not held, flag 59 clear, four talks -> lines 11, 12, 13, 11. Then flag 59 set -> line 8 (the set changed, so the counter restarts).
- 1251, flag 585 clear, flag 460 set, flags 273 and 270 clear, three talks -> lines 31, 32, 31. On a new visit with flag 460 clear, flag 457 set and item 49 not held, four talks -> lines 35, 36, 37, 35.
- 1251 item activation: entering with flag 460 clear puts the 10000-Neopoint Witch's Wand at (-21.669, 2.918, -0.756). Talking with flag 457 set and item 49 held then sets flag 460, removes the 10000 wand and places the 3000-Neopoint wand at the same point. Entering with flag 460 set places the 3000 wand at once.
- 1152, only flag 23 and flag 633 set, flags 167 and 162 clear -> SetGameState(162, true), line 14; the next talk (flag 162 now set) -> line 11 (first talk of set 4 since the pack was loaded).
- The 1429 module running in 1433, a buy of item 109 with flag 248 clear -> line 20 and no purchase; with flag 248 set -> the purchase runs and no line.

## Open questions

1. Resolved: slot id and SlotCreate's return value. Every load of this spec uses a real slot: the stored slot is the SlotCreate result, each result is stored by straight-line code right after its call, and the only loads through a word that no code stores are the dormant ones of 837 (High). Default if unresolved (rewrite choice): none needed. SlotCreate returns the slot number of the buffer it reserves, in creation order, or -1 when no buffer is left (SPEC-0032 Slot rules; SPEC-0030 row 207). The loads in 1225, 809, 1259, 947, 1220, 784, 1238, 1251 and 1152 use the slot number that the module stored from its SlotCreate call. The call path does not remap -1 (High). Loads through a slot word that no code stores (file value -1): 837 (4 loads, not reached on any path found, High). They do nothing in the original. The 906 slot word is stored by Init (SlotCreate, count 1), and its load in the thread T routine uses that slot.
2. Resolved: +0x20 is the shot word (1 when a hero shot fired the trigger) and +0x24 the attack word (1 when the selected hero's body fired it during a hit-window frame), SPEC-0030 section 3. 784 S1 does nothing on a shot and runs its line and walk only for a non-attacking body; 799 S0 does nothing on a shot (High).
3. Resolved: 1369 trigger index 1 has no state test (only the object pointer); 1391 trigger index 2 tests the object pointer, a once-word and state 1, in that order, and sets the once-word before its first action; 1369 trigger index 0 tests the object pointer and a once-word that its confirmed press sets (High). Test vector: 1391 trigger 2 fired with state 2 does nothing; fired with state 1 it plays the camera, shake and animation once, and a second state 1 fire in the same module load does nothing.
4. Resolved: each world id is an area slot; the slot names its pack and the pack's map area gives its name (SPEC-0006 "Area names", SPEC-0051 "Map area names"). E exterior, I interior, T transition: 22 = 735 E, Bogshot Swamp; 31 = 758 E, Brightvale Village; 44 = 797 T, Brightvale Outskirts; 65 = 893 E, Drackon Ridge; 69 = 934 E, Farm Road; 106 = 1098 E, no map area of its own (its script registers 48 and 49, Meridell Castle 1st and 2nd Floor); 119 = 1152 E, Meridell Castle 1st Floor; 126 = 1173 E, no map area, adjoins Meridell Treasure Vault, Meridell Castle 1st Floor and Meridell Sewers; 129 = 1184 E, Shadowglen Woods; 131 = 1220 T, Shadowglen Burrows; 132 = 1225 T, Shadowglen Woods; 141 = 1250 E, Werelupe Woods; 143 = 1253 E, Werelupe Sinkholes; 150 = 1299 E, Fyora's Library; 151 = 1300 E, Fyora's Palace Gardens; 154 = 1327 E, Fyora's Library; 155 = 1335 E, Fyora's Palace; 156 = 1344 T, Fyora's Palace; 157 = 1350 E, Arena District; 165 = 1382 E, Heroes Rest. The override ids are slots too: 187 = 1428 E, Fyora's Tower; 188, 189 and 190 = 1429, 1430 and 1431, interior-kind packs streamed into the exterior buffer (SPEC-0006), no map area, adjoin Fyora's Palace; 191 = 1432 E, no map area, adjoins Fyora's Palace Gardens and Hall of Heroes (High).
5. Resolved: event codes 906 (908) and the world-swap events of the other modules. The world-swap callbacks (registered by the transition packs 797, 908, 1055 and 1254) run only when a script starts a transition scene, and no live script call does that (the only two calls on disc, in pack 758, are in code that nothing reaches), so the callbacks never run and the codes 906, 1253, 753 and 1098 they compare are never delivered in play (High; SPEC-0030 rows 268, 273 and 283; SPEC-0032 Open question 6). Resolved (D781, High): the code 906 is a world-pack number, and the word the engine passes is an area slot number (0 to 193), so the comparison with 906 can never succeed; the same holds for the other numbers these callbacks compare (753, 1253, 1098), which are pack numbers above the slot range. If a transition scene were ever started, the 908 routine would always take its second branch (camera track 4, hero to locator 1, walk to locator 0). Default for the rewrite: do not implement the world-swap callback of 908 (it never runs in play); if one is implemented, reproduce the always-second-branch behaviour.
6. Resolved: 1238's pickup callback sets flag 579 (when the item id is 83 and flag 579 is clear), and thread T1's set choice depends on flags 50, 567, 568, 578 and 579 as given in its section.
7. Resolved for 787: the money test is GetNeopoints() >= 500 (500 or more takes 500 and sets flag 448; flag 448 is not tested). Resolved for 947 thread H: the reading is compared strictly below 0.2, line 3 is shown once and the thread ends. Resolved: GetHitPointsPercentage returns current health over maximum health for the selected hero (index -1), a fraction in 0 to 1 (High).
8. Resolved for item names (SPEC-0021 "Item names"): 12 Rathbone Family Tree; 16 Rathbone Crypt Key; 22 Hammer of Thunder; 24 Kreludan Metal; 49 Wild Wartroot; 73 Growth Pod; 82 Poison Seed; 83 Pink Posies; 84 Creepy Package; 100 Knight's Sword; 107 Iron Shield; 109 Golden Shield; 113 Enchanter's Wand; 122 Defender's Armour; 154 Starry Negg (High). Resolved: the item-activation arguments of 1251 are the stored slot, the placement ordinal (0 when flag 460 is set, else 1), snap false, placed true and two null overrides; they select the 3000 or 10000 Witch's Wand record (module 1251 section).
9. Resolved: 784 trigger 1, the 1251 on-enter and proximity chains, the 858 proximity chain and the 1152 proximity chain are fully given in their sections, with their rotating line sets (High). Line text is in the world's text (not copied).
10. Resolved: every routine of 906 that Init registers or starts (button trigger, both long-fall triggers, activate-world A, pickup P, thread T) runs in play with only the gates stated in its section, and the 837 break routine runs once, when breakable 2 goes from intact to broken while flag 636 is clear.
11. Resolved: Init resets all 18 entries of the 906 nav-mesh table to -1, and the navigation routine writes each GetClosestNavMeshId result back into its slot's entry. Which values the host returns depends on the level's navigation meshes.
12. The fifth argument of SlotLoad (activate) is established: true in every call of this spec whose value is determined except 1251 thread A (false). The ItemActivate fifth, sixth and seventh arguments are 1, 0 and 0 in 1251: placed true and no position or facing override, so the item appears at the placement's own point (resolved).
13. Resolved: 1253 handles 20, 30 and 10 by locator and track and treats every other value like 10; the 1152 proximity chain is in its section; the 1429 buy-item callback cancels the buy of item 109 while flag 248 is clear (High).
14. 837: Resolved (High): the four chooser loads sit in one routine at the start of the module's code, and nothing in the module (no call, address or data word) refers to it. The host runs only the load hook (its start list is empty in this module), the family Init, Update and Exit, and the callbacks and threads they register (SPEC-0030, Which level routines run in play), so the four loads are dead code and the no-op verdict stands.
15. Resolved: 906 calls SlotAllocate(W, 1); its script triggers are index 2 (button routine), index 0 and index 1 (long-fall routines, no state condition); the pickup callback sets flag 406 for item 24; the activate-world callback is the fade-and-move sequence, with no blackboard test.
16. Resolved: the helper called first in 906's Init resets the nav-mesh table to -1 and makes no host call; it does not change any later argument.
17. Resolved: 837's Update arms a module word on the first tick that breakable 2 is intact; on a later tick with the word armed and breakable 2 no longer intact it runs the break routine and then sets flag 636.
