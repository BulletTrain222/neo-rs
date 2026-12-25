# SPEC-0064: Common enemy build guides

- Answers: D1190 (stand-off square of waiting Bandits and Thugs); D1198 (victory pose of the Warrior, pointer to the defence rules); D1174 (facing while circling); D1170 (turning while walking, order of the two script commands, Warrior outside his charge band); D1134 (loads of packs 1353, 1371, 1382 and 1414, flyers without a flying mesh, walls behind a shooter); D1107 (release and hit windows join three clips, Minion Wizard casts); D1078; D1073; D1045 (guarded shots, Dark Knight and Grunt damage per second); D1044 (confused and slowed enemies, Act 2 damage taken, Dark Knight group size); D1037 (confused enemies, turning and spacing after attacks for the Brute, Warrior and plants, which summons are counted, Coliseum ring, Act 2 fights); D1031 (brigands, Drackonacks, skeletons, minion casters and Dark Knight compared whole: example ticks, entry into the hold, drain spell); D1015 (guarding Wizard hit from any side); D1002 (resolved questions checked, load lists, minion-changing spell); D999 (ranged hit ticks per kind, failed grabs, idle states, set loads); D980 (reach, first-touch ticks and example timelines recomputed per kind); D959; D906; D912 (grab throw is a landed hit, new end ticks); D816 (R-0386, R-0390, R-0391); R-0278 (grab gate is the touched flag, not a stun test); proactive (open question sweep, round 5); proactive (open question sweep, enemy details); proactive (weapon box); proactive (common enemy AI); proactive (open close-out); R-0124, R-0127; proactive (patrol paths); proactive (combat core pass 3); proactive (timing pass); proactive (enemy reach pass); proactive (reach pass 2); proactive (movement pass); proactive (enemy sweep); R-0146 (Park Shrine Drackonacks are undamageable); R-0149 (player's answer per ranged kind), R-0156 (when the Farm Road Thieves and Bandits load); R-0158 (the grabbed hero is carried at the attach point); R-0184 (a hidden brigand can be pulled into a chat; chat timing and the unread talk distance); R-0199 (Minion Wizard row 212 bolt); R-0202 (reserved records are reusable after the corpse is released); proactive (open question sweep, animation root travel); proactive (user request, Spore Monster seed); proactive (user request, Spore Monster); proactive (spec consistency pass); proactive (disassembly confirmation); proactive (timeline and reward check); proactive (open question sweep, round 9); proactive (open question sweep, round 10); proactive (open question sweep, round 12); proactive (open question sweep, round 12 recheck); R-0229 (answered from the code; not run in the original); R-0240 (answered from the code and disc data; not run in the original); R-0292 (direction of the lost-sight search point); test-vector pass 2026-11-28 (armour and theft correction); correction pass 2026-11-28 (correction pass: blocked-charge stun, lost-sight search point); whole-area pass 2026-11-28 (spell target pickers); whole-area pass 2026-11-28 (Thug map search flag); proactive (death, geometry and movement check 2026-11-29); proactive (clip root travel recheck, 2026-11-29); proactive (shot, attack volume and reach check, 2026-11-29); proactive (shared behaviour, placement and animation table check, 2026-11-29); proactive (caster, skeleton and shared rule check, 2026-11-29); proactive (alarm timing wording 2026-11-29); proactive (animation table, travel, hit timing, drop and timeline check 2026-11-29); D241 (row and distance checks); D256 (grab end path, Corps B rows); D275 (D clip rate); D324 (single-row distance tables, brigand and Drackonack rows); D363 (Thief and brigand travel recheck, Artillery notice); D335 (one-shot travel figures, bulk row checks); D432 (ranged-reach rows, chase-stop figures), D483 (summon-reserved flag and counts, per-kind placement counts), D460 (weapon-reach tables rerun with the unblended root step; weapon volumes and attachment bones; skeleton animation tables), D444 (emit-point timing, animation clip tables), D476 (quick-chain rhythm sweep), D535 (defence hold and roll details, Warrior status, row and clip checks), D568, D690 (open-item sweep: flyer walk home, summon first step, Spore wait in line, labels); D711 (open-item sweep: hidden draw, tough hide, footstep words, corpse blocking, invalid patrol index); D751 (Wizard sight lines, state-9 self-follow, Wizard kind-7 reaction), D780; D815 (R-0378, R-0380, R-0381, R-0382, R-0383)
- Status: Draft
- Disc build: SCUS-97367 v1.00 (same fingerprint as SPEC-0001)
- Confidence: High for the row values, animation tables, clip gate ticks, attack arithmetic and the notice, wake, hidden and alarm rules. High for the idle states (wander, patrol, sentry), the tick offsets of the sequencer and the grab machine. High for weapon contact (reach, first-touch ticks) and hurt shapes. Medium for the places a section marks Medium. Each kind states its own confidence.

## Revision, 2026-12-24

Changed since the copy in the clean side's specs folder:

- (correction pass) The think loop does not count down a blocked-charge stun; lost-sight search goes to the search point, not always the last-seen point.
- (correction pass) Attack manager: the stand-off point is redrawn after arrival with a square of side 50.0 (not the row value), the enemy stands for int[600, 800] ticks before walking again, animation 73/163 plays on arrival, and weight-0 predecessors do not block.
- (correction pass) Grab: a seize that fails on the touched flag or the blocked path sets the hero to base state 1 and clears his velocity; the Thug throw is an ordinary (unblocked) strike hit that passes the steal gate without damage.
- (correction pass) Field Rogue: only the Western Brightvale guard holds its facing (the Bandit Caves guards look around); per-cycle notice chance at 30 units is 36 percent; the three-hit sequence reaches 4.4 behind; alarm group 3 holds two Thugs and group 4 a Bandit.
- (correction pass) Flyers: the row velocity is also added forward in sequencer states 7, 8, 9 and 12 and is dropped during the flying dodge clips; kind-6 flinch goal rule added. Leash count limited to outer sub-states 1, 3 and 4.
- (correction pass) Counter choice: one roll per tick for the highest-numbered eligible slot only, never the selected slot; trigger codes 1 to 4 spelled out (1 to 3 need Tor's recover window).
- (correction pass) Skeleton legion: alarm wake with cue word 0 has no camera; Skeleton Archer state table column error fixed (keys 56 / 39, gates 110 / 77); no Dungeon Ruins Archer wanders; Archer also in alarm group 6.
- (correction pass) Skeleton Archer and Wizard missile dodge figures are per roll (one per tick of predicted hit), not per shot, matching the shared defence rule.
- (correction pass) Skeleton Fighter: alarm group 6 holds one Archer and one other Fighter (not two Archers); wake distances for emerge 4 and 6 restated.
- (correction pass) Minion Wizard: row 214 shot defence is a 49-of-100 block roll overriding the dodge on every predicted-hit tick; release times against a hero 30 away corrected (fire 111 to 123, bolts 111, homing 23 to 39 ticks after the choice).
- (correction pass) Minion Wizard: a landed fire or slow lob does pulse (from 61 ticks after landing, at most 9 times); the stale sentence saying it never pulses is replaced. Ids 150 and 151 are mapped on every Wizard row.
- (correction pass) Minion Magician: the decloak clip moves it forward about 20 units (it does not rise); the corpse slide differs by row (only row 199 slides at 0.52 then 1.04).
- (correction pass) Minion Artillery: the ten hidden-at-home records and their alarm groups listed in full; the single idle record in Fyora's Palace has no alarm group and stays inert unless the Tattered Cloak makes it hittable.
- (correction pass) Spore Monster: the unused emerge clip's root keys run from 10 to 29.
- (correction pass) Skeleton Wizard bolt spacing is 75 to 225 ticks (was 100 to 230), matching its own timing figures.
- (correction pass) Default states, follow: names the block-relative ordinal and the lost link after a second bind
- (correction pass) Eleven resolved questions raised to High after a check against the game's rules (shot blocks, patrol return, capsule scale, coin-run gait, first charge draw, dodge hop at mesh edges, tough hide, chat reach, corpses, kind-7 wait, sentry clip); gate formula for clips of 25 keys or more; Brute grab and start states
- (correction pass) Wizard row 213 spell: the changed minion keeps its current and maximum HP
- (correction pass) Labels settled: Skeleton Legion interactions, weapon and cast order, Poison Flower Monster drift and phantom slot, Spore Monster loads, walk lengths and corpse times, trails; reasons added where a label stays
- (correction pass) Section confidence lines brought into line with the settled items
- (correction pass) Minion Wizard (row 214): while it guards, no non-power swing harms it from any side; the text said only from the front
- (correction pass) Thief: the shot timeline was one tick early (release 166, end 196 ticks after the start mark, not 165 and 195)
- (correction pass) Thief: it turns toward the hero during the throw itself; the text said the hero is followed only on the release tick
- (correction pass) Thief: stand-in reach of the steal strike is 2.5 behind to 9.3 ahead, matching the reach table; blocked-clip rules added (slot 2 never plays its blocked clip, slot 0 steps back)
- (correction pass) Bandit and Thug: they enter the rush holding, not walking, so after a swing or a hit one that is 3 to 6 units away stays put
- (correction pass) Bandit and Thug: four Coliseum placements, not three, can be hit while hidden
- (correction pass) Thug: the empty slot 1 ends two ticks after the choice, not in the same tick, and is chosen far more often while the grab cools
- (correction pass) Bandit and Thug: notice chances in the examples corrected for the strict whole-number roll (24.3 and 55 percent per cycle)
- (correction pass) Thug: removed the odd slot 2 clip of a map that is not in play; the chat clip added to the clips whose footsteps rumble; hero's grab cry added to the seize tick
- (correction pass) Drackonack and Giant: which clips shake the camera, the slower second charge of the Giant, the limits of the distance example, and the hold after a charge corrected
- (correction pass) Drackonack and Giant: walking fidget of the Drackonack, its idle sounds and the confused state added
- (correction pass) Minion Wizard row 216: its drain spell starts at the target and flies toward the caster; the text let it fly from the caster like the others; no free shot slot means no effect at all
- (correction pass) Minion Artillery: confused walk, silent dodge of row 167 and the look sound of row 162 added
- (correction pass) Minion Corps B: missing Dark Knight placement in the place list added; the soundless Wizard table marked as not in play
- (correction pass) Skeleton Fighter, Archer and Wizard examples: the first distance decision comes one tick after the set-up tick, not on it
- (correction pass) Confused enemies, shared rule added: they go on to the goal they had with a slight wobble, the clip depends on the last movement, attacks are still chosen at the usual bands; the text spoke only of a random heading
- (correction pass) Confused rows of all movement tables refer to that rule; rows added for the Grunt, Archer, Brute, Warrior, Wizard and Magician, which had none
- (correction pass) Spore Monster: confused behaviour corrected (not a new random direction, and the lob is still chosen)
- (correction pass) Reading the tables: the confused strike distance is only where a second attack roll is made
- (correction pass) Brute: only the club swing turns toward the hero; clips with footsteps named; block-hit cue corrected; what follows a swing added to the example
- (correction pass) Warrior: no slot turns during its strike; back-off after either melee attack added to the example
- (correction pass) Flower Monster, melee build: distance after a hitting claw is about 7.4, not 5, so the slam starts after a short walk; start delays 36 and 13 ticks (were 33 and 8); back-off after a slam; no turning during strikes
- (correction pass) Poison Flower Monster: turning during the lob only; back-off after a slam
- (correction pass) Plant Monster: its claw does not turn, unlike the Spore Monster's swipe whose table it shares
- (correction pass) Spore Monster and fire Wizard: the summon limit works only where the summons' entity ids are low enough to be counted; places named; examples and tables adjusted
- (correction pass) Notice gate between groups (two places): the other enemy counts only when its entity id is low enough; the alert state added in the second place
- (correction pass) Wizard of row 216: missing health at which its spell kills an Archer, a Grunt or a Warrior added
- (correction pass) Minion Grunt state table: slot 1 row points to the nine older-layout records
- (correction pass) Coliseum rounds: direction of the bearings, the six distances, and how near the centre a standing hero must be to wake all six (about 1.3 units)
- (correction pass) Act 2 fights: Evil Harris already in agro costs 75 magic, not 70; spread of the times against the two spellbooks added
- (correction pass) Confused enemies, shared rule: goal moves while sight is blocked or after a wait-in-line choice; no flinch; one-tick defences; the carrying hit breaks an attack off
- (correction pass) Spore Monster, slow: only walking, the approach and the follow-through are halved; it said the whole attack timeline doubles
- (correction pass) Act 2 encounters, damage taken: guarded shots (1 and 2, not 6 and 7), Grunt 15 per second, Dark Knight 10 or 4.5 per second, in line with the guides' own examples
- (correction pass) Dark Knight: the group in pack 1098 is six, not twelve
- (correction pass) Dark Knight example and Act 2 damage taken: the knight moves closer with every swing, so about 97 damage in 600 ticks from 12 units (not 45) and about 9 per second; Grunt by row
- (correction pass) Plant Gunner lob and shot, skeleton arrow: the shield value counts only for a blocked hit; a blocked one does a quarter of what is left, at least 1
- (correction pass) Two blocked-shot sentences: the quarter is taken of the reduced damage (skeleton arrow: 12 with no reduction, 7 with 20 taken off)
- (correction pass) Drackonack charge row and the explanation of late cue keys brought in line with SPEC-0005.
- (correction pass) What does not count down: a dialogue box is not a frozen world; exceptions under the frozen screens named.
- (correction pass) Minion Wizard: rows 211 and 215 throw one lob per cast on tick 108 (not four on 110 to 122), row 213 one homing shot on tick 20 (not five); single casts leave 2 ticks earlier; launch points, flights, reach, lob shares, pool use, worked timelines, support casts and port mistake 4 follow.
- (correction pass) Hero swing window h + 4 to h + 23; skeleton slot 0 window to tick 53 (no change to the hits).
- (correction pass) Set contents of packs 1353, 1371, 1382 and 1414 corrected (waves of the Coliseum load one at a time); flyers without a flying mesh in Act 4, by row; walls behind a shooter
- (correction pass) Only one of the Darkest Faerie's three Grunts is of row 183
- (correction pass) "Steer" defined exactly, with ticks for a 90-degree turn; turning arcs matched; a walking turn has no side nudge. The invisibility-off command must come before the hostile order to give the open alert. Minion Warrior: a drawn distance above about 17 keeps him outside his charge band.
- (correction pass) Minion Warrior: the clip for a stopped charge is on the disc but is never played, because the shield does not stop the charge; the strike clip runs to its end.
- (correction pass) Circling enemies use the side-gait turning, not the row's weight; facing and distance near mesh corners corrected, also in the Dark Knight's attack chances. All back-off rows: facing away from the point steered to, not always at the hero.
- (correction pass) Region 941 (Farm Road Spore Monster): the zone part of the streaming test is settled; all six records are bound, so no plant grows until one of them is killed and released. Open question 10 closed.
- (correction pass) Map-search spells item 3: after a cast the caster does not choose an attack on the very next tick; with T the tick of the agro setter, T + 1 is the set-up tick and T + 2 the first normal choice.
- (correction pass) Waiting Bandits and Thugs: the stand-off point lies in a square of side 20 round the hero, not 20 units away
- (correction pass) Dungeon Ruins: nothing is loaded at the start and the two sets are never there together (was: both at the start).
- (correction pass) Grunt, Rogue-type, Bandit, Thug, skeletons, Skeleton Wizard: chances against Tor's chain corrected to the normal class; look-ahead and pause per minion kind
- (correction pass) Minion Warrior: victory pose added to the movement table (clip 16, a looping clip, over after 116 ticks); pointer to the defence rules of SPEC-0038 Behavior 44
- (correction pass) Minion Archer: the reserved Archers are never summoned in play.
- (correction pass) Plant Gunner, Skeleton Archer, Skeleton Wizard and Minion Magician: the keep-distance back-off lasts one tick (the retreat test follows it and is already true), so a close hero makes them turn and retreat instead of walking backward.
- (correction pass) Roberta-shot dodge and block figures of the Plant Gunner, Plant Monster, Thief, Bandit, Thug, Drackonacks and Dumb Skeleton are per roll (one on each tick the shot is predicted to hit), not per shot.
- (correction pass) Thief state table: the circle also ends on a wall contact and needs a spent lock to back off; the back-off also ends when blocked.
- (correction pass) Dumb Skeleton wanderers recounted: the single other 50-unit wanderer does rest; sizes and rest values of all six non-Oubliette wanderers given. Skeleton Archer hugged: it runs facing away and cannot shoot until it faces the hero again.
- (correction pass) Dark Knight back-off also ends when blocked; an Artillery closer than 15 to the hero retreats (its back-off lasts one tick below 25).
- (correction pass) Alarm-group wake delay is 0 to about 45 ticks after the broadcast (the member's check timer runs free), not 15 to 45. Clip-gate vector: a 30-key one-shot passes at 116 ticks, not 117.
- (correction pass) Shared missile defence: each predicted-hit tick rolls dodge and then block, the block overriding.
- (correction pass) Alarm wake delay wording: 0 to 46 ticks (checks every 16 to 46 ticks) wherever 15 to 45 or about 45 was said.
- (correction pass) Shared record table: the wander value at +0xBC of an enemy placement is the side of the goal square, not a radius (agrees with SPEC-0038).
- (correction pass) Grab texts (shared machine, Minion Brute, Plant Monster, Thug): one rumble when the hero is seized, no repeat during the hold.
- (correction pass) Thug grab clip: the weapon 2 bit runs on keys 0 to 25, including the release key. Bandit slot 1 hit window is s + 23 to s + 32.
- (correction pass) Skeleton drops recounted over reachable placements (nothing on Dumb 30 of 86, Fighter 11 of 36, Archer 28 of 48, Wizard 10 of 14) and every paying kind listed.
- (correction pass) Giant Drackonack charge row: the run clip is clip 34, the same as the approach id (not a clip 21).
- (correction pass) Dark Knight slot 3 weapon window ends at s + 43 (clip keys 5 to 10), not at the end of the clip.
- (correction pass) Worked Grunt exchange marked its s + 24 contact as an assumption; Artillery test vector marks b + 10 as a stationary-target figure and a reversed sentence about outrunning the charge was fixed.
- (correction pass) Minion Magician corpse removal: about 58 to 101 ticks after death by row (was 80 to 105).
- (correction pass) Minion Archer: arrows are 140 to 260 ticks apart only when no pose comes between them (about 270 or more with one); test-vector recovery end corrected by one tick.
- (correction pass) Spore seed rate table: the largest times follow the 99-tick longest gap (they used 102); launch tilt at distance 59 is 42 degrees.
- (correction pass) Minion Artillery camera shake added: it comes from the clips' effect lists (run, back off, charge, bite and dodges); no clip has a footstep bit, so the row's footstep classes never fire.
- (correction pass) Skeleton rush and keep-distance speeds restated to four places from the clip data: the forward walk is 0.2501 units per tick (15.01 per second) and the back-off 0.2909 per tick (17.45 per second); the slowest wander step inside a cycle is 0.001. The older 0.2502 and 0.2908 came from the rounded per-second figures.
- (correction pass) Dumb Skeleton notice ranges: a standing hero is noticed for certain inside 2.1 units and still on a falling chance (72 percent at 2.1, 38 percent at 3.5) out to the far edge 3.5, not only inside 2.1; a walking hero for certain inside 4.5 then 13 percent falling to 1 percent at 5.0; a running hero for certain inside 5.25 and never beyond (the interpolated chance is already negative there). The blocked-sight multiplier list is 0.25 slow walk, 0.75 walk, 0.9 run, 0.3 in states 21 and 41, 0.0 standing and in states 22 and 23, otherwise 0.5 (0.3 had been missing).
- (correction pass) Dark Knight dodge side travel: 7.31 by the gate at tick 37 (7.07 before the finishing pass); 7.54 is the whole-clip key sum.
- (correction pass) Grab timelines corrected for the Minion Brute, Thug and Plant Monster: when the throw is done the sequencer goes to its blocked state, not its follow-through state, so the slot's D clip (id 36 + 5k) replaces the follow-through clip on the next tick and the end path comes 2 ticks after that clip's gate request plus its gate. Brute: throw s+93, D clip 5 (14 keys), end path s+148 (was s+138); Thug: throw s+101, D clip 17 (14 keys), end path s+156 (was s+126); Plant Monster: throw s+113, D clip 7 (12 keys), end path s+160 (was s+150). Failed-catch timings (recovery clip E from s+2) are unchanged.
- (correction pass) The D clip after a grab plays at rate 1.0 (no speed word is written in the blocked state and the per-tick reset leaves 1.0), not at the strike speed word; no numbers change for the Brute, Thug and Plant Monster.
- (correction pass) Answers line extended. Re-checked against the monster rows and clip data and left unchanged: the single-kind distance tables from Flower Monster to Skeleton Wizard, the Bandit, Thug, Thief and Drackonack row tables, and the Bandit, Thug and Drackonack movement and state tables. One small note: the waking clip travel of the Bandit and Thug is 6.07 units by the clip data against 6.08 in the movement table; left as is (rounding).
- (correction pass) One-shot reaction travel figures are now stated as travel over the passes before the gate pass, with the gate pass's finishing step shown separately; Flower Monster and Poison Flower hit rows and the Flower Monster hit-windows sentence corrected (9.19 over 56 passes, 9.13 with the finishing step, plain key sum 9.07). Dumb Skeleton outer-10 push-back corrected from 5.72 to 5.68 to match the clip data.
- (correction pass) Thief movement table, confused row: the sideways travel is 3.61 over the passes before the gate pass (3.60 with the gate pass's finishing step), following the one-shot travel method; the forward 5.59 is unchanged.
- (correction pass) Skeleton Fighter field-notice timeline: the two requests are named by animation id (id 18, clip 18 with 32 keys; id 44, the lunge, which plays clip 21) instead of calling the ids clips.
- (correction pass) Answers line extended. Re-checked against the monster rows and clip data and left unchanged: the ranged-reach rows (bands, arcs, shot speeds, radii, lifetimes, travel figures, release ticks including the wind-up rate effect on the Plant Gunner, Skeleton Archer and Skeleton Wizard) and the chase-stop and confused-strike figures of every kind.
- (correction pass) Ranged reach: the release-tick emit points are read from the weapon frames built at the end of the previous tick, so they use the pose of the previous animation pass and the enemy position before that pass's own root step; a pass's root step (the root record of the key under the cursor, not blended with the next key, times the clip speed) is added to the position only at the start of the next tick. The travel counted at release tick s + j is the sum of the steps of passes 0 to j - 2. The tabulated emit points already follow this rule (all re-computed and equal); no value changed. Clip tables of the Grunt, Brute, Wizard, Magician, Artillery and Dark Knight rechecked against the disc (key counts, loops, event bits, root travel per second, gates) without change.
- (correction pass) Weapon reach tables rerun with the root step taken from the key under the cursor alone (no blend with the next key) and with a finer search grid for the hero's feet band (0.1 steps instead of 0.5). Minion Grunt: slot 1 feet band -7.0 to 9.3; slot 2 weapon 1 at the tick -2.8 to 7.9, from the start -0.3 to 10.1, feet -6.8 to 7.9; slot 2 weapon 2 feet -6.9 to 8.3; a note that tick s+19 only grazes the head of a level hero standing 0.6 to 1.3 behind the Grunt.
- (correction pass) Minion Brute weapon reach: slot 0 at the tick 4.4 to 12.9, from the start 6.2 to 14.4, feet -2.6 to 3.4; slot 2 (20 by 20 volume) at the tick and from the start -12.5 to 11.9 and feet -24.5 to 23.5 (the earlier 22 below to 14 above was cut short by the search range); the Open question text follows.
- (correction pass) Minion Warrior weapon reach: slot 0 -2.3 to 7.4 / 0.9 to 10.4 / feet -5.2 to 4.2; slot 1 weapon 1 -1.4 to 7.1 / 3.1 to 11.0 / feet -5.4 to 6.3; slot 1 weapon 2 feet -6.1 to 6.3; slot 2 first window -2.5 to 6.0 / -0.6 to 7.7 / -4.6 to 3.9; second -4.6 to 6.7 / -1.2 to 10.6 / -3.5 to 3.8; third feet -4.1 to 4.3; Open question example now 2.3 behind.
- (correction pass) Flower Monster, Poison Flower Monster (melee and spitter builds) weapon reach: slot 1 B feet -6.0 to 7.5; slot 2 at the tick -4.4 to 6.6, from the start -2.2 to 11.1, feet -5.0 to 5.5. Spore Monster and Plant Monster: second window of weapon 2 feet -5.0 to 3.5.
- (correction pass) Thief steal swing (slot 2, second clip) weapon reach: at the tick -3.0 to 9.2, from the start -2.5 to 10.4, feet -6.5 to 6.5. Skeleton Fighter lunge: at the tick 1.6 to 5.6, from the start 5.3 to 14.5. Bandit slot 0: the window counts through s+35, so at the tick -0.4 to 7.2 and from the start 1.3 to 9.0, with a note that the last tick only touches a hero within 0.7 of the Bandit. Thug slot 0: at the tick 3.6 to 9.4, from the start 5.4 to 11.2.
- (correction pass) Puddle note: it pulses at most once, from the 61st tick on, when the hero is in it (same rule as SPEC-0029).
- (correction pass) Worked-fight rhythm corrected to launch gaps 24 and 32, chains at least 107 ticks apart, arrival gaps 24, 31 to 24 and 52 to 59; fight times updated: Grunt 4.5 s, Magician 6.6 s, Practice book 3.7 s, Biting Spellbook 4.8 s (in agro: about 17 shots, 9.4 to 10.2 s), Evil Harris 5.9 s (in agro: 13 shots, 11 hits, 70 magic, 7.3 s). Medium.
- (correction pass) Summon-reserved records are those whose own flag byte (record offset 0xB6) is above zero; the key alone does not make a record reserved (24 ordinary Grunt records carry key 2844 and 10 ordinary row-193 Archer records carry key 2807). Streaming never queues a flagged record; a summon takes the first flagged record of the wanted key that has no bound character. The key comes from the summoner's monster row; the Darkest Faerie's burst and the Wizard's lobbed summon search only their own region block, the world-level request tries the embedded block and then each loaded region slot in order. Of 64 flagged Grunt records on disc 56 are in play (pack 949 and developer pack 1269 hold the rest); of 16 flagged Warrior records 12 are in play (pack 1349 holds four); all 6 Archer records are in play. Record lists now say disc total and in-play count; Brute row 172 and Warrior row 207 give their in-play counts (8 and 2); Dark Knight alarm groups reach 11, others stated per kind.
- (correction pass) Agro defence: both melee defence rolls (block, then dodge) are always drawn on a judged swing; on a block or dodge the defence hold is set to the row's missile defend time (120 on the minion rows, 45 on the Brute) and is redrawn from the row's defence timer range when the action ends. The shared element-status line now says the Warrior rows 204 to 210 carry no status on any slot.
- (correction pass) Weapon reach: the field Skeleton Fighter lunge row and its sentence now give the full-window ranges (at the tick 1.5 to 5.6, from the start 4.9 to 14.5), matching the arena guide.
- (correction pass) Hit-reaction lines for the Thief and the shared enemy guide: kind 0 only for an unblocked hit on an unstunned enemy; kind 5 for a still-set absorbed word.
- (correction pass) Flyers in state 8 walk home with the flyer wander id (98, clip 20 for the Archer) because the movement-mode setter remaps gait 0 to the flyer gait for Can Fly 1 or 2 rows; summons first update on the same tick when their slot number is above the summoner's and on the next tick when it is below (lowest free slot of the block, slot-order update loop); the attack manager holds a Spore Monster like any agro enemy not of approach 3; the Drackonack and Artillery first charge distance draw is re-read (formula and range confirmed, Medium-High); the map-search cooldown has no creation write and is inherited by a later occupant of a slot; the Wizard's raising spell never affects other classes (the reanimation word is -1 for every NPC and only the class-17 death handler stores a positive value); patrol with an invalid path index, hidden-plant drift, corpse root step and the Brute grab machine confidence raised; the Spore Monster patrol navigation text corrected to the off-mesh retarget rule; the Brigand wait-in-line text corrected so that later stand-off points use a square of side 50.
- (correction pass) Open-item sweep: hidden enemies are not drawn (the model-queue routine is gated by the drawable test); the tough-hide word and the footstep sound and visual words of the rows are read by nothing; the avoid-point retarget has no effect on any shipped record; a lying skeleton is walked through (collidable flag cleared) until the rise clip; the Skeleton Archer cone uses strict comparisons; the abandoned-grab timing and the single grab decision confirmed; the launch tilt of a lobbed plant is not kept; the invalid patrol index rule now notes the off-mesh case and that no plant record on the disc has an invalid index.
- (correction pass) Skeleton Wizard map search: the three sight lines all end at the candidate's status anchor point and start at the point 1.5 above the Wizard and at the two points 1.0 to either side of it (horizontal, perpendicular to the first line); they converge and are not parallel. The follow-itself case of the two Haunted Tombs state-9 skeletons is raised to High (the named-target lookup takes only an id, so it cannot exclude the caller). The Wizard's kind-7 hit reaction ends 2 ticks after the hit on level ground (Can Fly 2 bodies keep gravity and stay within tenths of a unit of the floor).
- (correction pass) Added a section giving, for every placement group of the batches, whether and under which flags, stage or act it loads, with reachable counts; noted regions and sets that never load.
- (correction pass) Map-search excluded keys 1362, 1364 and 1365 named; map-search casts leave no recovery countdown (Skeleton Wizard included); Display-0 enemies stay hidden during the state-8 emerge clip; row 215 ghost wakes with its frozen countdown
- (correction pass) Thief coin fetch: a near hero sends it to agro (not the default state); a fresh coin is not ready until it starts falling.
- (correction pass) Seed spawn: the plant keeps only the horizontal part of the launch direction, at once rather than by turning.
- (correction pass) Poison Flower slot 0 takes one tick per sequencer state and ends two ticks after it leaves state 0, not on the choice tick.
- (correction pass) Minion placement figures recounted without resources that never load: 56 reserved Grunts, 12 reserved Warriors, 27 wandering and 6 patrolling Warriors (the Illusen's Glade copy in the unreached pack 970 had been counted twice), with the matching wander, patrol, drop and alarm-group numbers.
- (correction pass) State 9 follow: the flag word is a keep-close flag (a nonzero follower walks on to 6.0 and then repeats its slot-0 strike clip with no attack, 60 ticks apart); the flag-1 followers on disc are Mountain Crokabeks and one Poison Spyder.
- (correction pass) State 8: hide selector is nonzero on many Spyder, Crokabek, Werelupe Basher and Biting Spellbook records (emerge ids 133 to 136); an enemy standing hidden is not solid.
- (correction pass) Hero stance factor of the wake and notice distances: 0.5 in action states 21, 22 and 41 and 0.3 in state 23, not 1.0; the notice chance interpolation is unclamped and a blocked sight line drops the talk halving.
- (correction pass) A group alarm wakes a hiding enemy through animation 10 only, so flying minions without it enter agro with no emerge clip; the sound sting for cue word 0 belongs to the alarm wake only; the between-groups notice gate applies to every hidden-kind enemy.
- (correction pass) Socialize: the scan is run by every common enemy in the idle states and tests only the partner's socialize flag, so an unflagged enemy can start a chat; both countdowns are drawn again when a chat ends, which restarts the halved notice ranges.
- (correction pass) The doubled-damage wake applies from every class state other than agro, including chat, follow and casting.
- (correction pass) The coin search draws no cooldown and tests no recovery countdown (only the support casts do).
- (correction pass) Minion Grunt: ids 1 and 141 exist (agro idle pick is the hover clip 4, not clip 0); table shared by 171 of 180 records. Minion Archer: ids 34 to 36, 39 and 41 have clips for unused slots.
- (correction pass) Minion Brute: id 1 exists (clip 17), so the agro idle pick is the hold clip, not clip 0.
- (correction pass) Row 210 Warrior also lacks the appear and disappear ids, so it enters agro with no decloak clip; the Glade patrols number 5, not 10.
- (correction pass) Melee defence "in front" means the hero faces the enemy (dot above 0.5), judged once when the swing is first seen.
- (correction pass) The out-of-agro idle pick includes the timed idle fidgets (ids 115 to 119, 142 for flyers).
- (correction pass) Row 189 Grunt slot 2 has orient flag 0; a Warrior chat can be started by any scanning enemy.
- (correction pass) Shadowglen Plants: 85 reserved spitters in play (90 on disc); two melee Flower Monsters have cue word 0 and cannot be hit while hiding; spitter alarm groups include 3; spitter awareness cycle is 62 ticks; only the two melee wanderers never rest.
- (correction pass) Plant Monster grab clip: its first key also carries weapon bits 0x4 and 0x8 and bit 0x4 runs through key 28.
- (correction pass) Brigand field rules: fuller patrol pause values, Bandit Caves alarm group 3 and Thug groups, doubled damage from every non-agro state, alarm wake plays a sting without a camera, Drackonacks can start but never receive a chat.
- (correction pass) Thief: id 1 exists (clip 23), so the agro idle pick is not clip 0.
- (correction pass) Bandit, Thug, Drackonack, Giant and all skeleton tables have id 1 (agro idle clips 30, 33, 25 and 26), not clip 0; skeleton patrol-pause clip 16 travels -1.17 units.
- (correction pass) Minion Wizard agro idle is id 141 clip 4 and the Dark Knight has id 1 (clip 23); neither falls back to clip 0.
- (correction pass) Minion Corps B records: no Wizard 10-unit hider has cue word 1; Dark Knight patrols use 15 paths, 5 looping and 12 back and forth.
- (correction pass) Hidden casters: the support search is blocked only in the default state, so an invisible caster in state 21 can cast; an alarm wake uses id 10 only (Magicians and many Wizards skip the emerge clip).
- (correction pass) The cue word of hiding enemies only adds the sound sting to an alarm wake; the camera-cue wording is removed.
- (correction pass) The Wizard bolt slot of row 212 stores a drain amount of 100, not 0; only a landed melee strike reads it, so the bolt still drains nothing.
- (correction pass) Plant Gunner missile: the four shots show the flight ribbon, they are not undrawn
- (correction pass) Grab timelines of the Minion Brute, Thug and Plant Monster follow the corrected throw rule: shorter attacks, no D clip.
- (correction pass) Added a shared section on sounds, clip effects and shots, and a "Sounds and clip effects" part for the Minion Grunt, Archer, Brute and Warrior (block, cue by animation, effect by animation, differences between rows)
- (correction pass) Minion Archer: row 196 stuns instead of cursing; flight and hit effect of every row's arrow added
- (correction pass) Load census: Meridell Village set 5 is not there together with sets 3 and 4; Darrick the Blade named in Bandit Caves sets 3 and 4
- (correction pass) Plant Gunner: the flight ribbon is up to 16 units long, not 18
- (correction pass) Minion Warrior: the socialize text now follows the shared rule
- (correction pass) Shadowglen plants and road brigands: added the sound cue, clip effect and shot look of every action; the Spore Monster's seed trails the shared flight ribbon and flies with effect 2127 (it was said to draw a short streak of its own).
- (correction pass) Skeleton Legion: added one table of sound cues for the four kinds, their clip effects and the look of arrow, bolt and raising spell; corrected the Skeleton Wizard's hero-action row (it never casts at a living skeleton, wounded or not).
- (correction pass) Minion Wizard, Magician, Artillery and Dark Knight: added sound cues, clip effects, footstep feedback and the effect ids of every shot.
- (correction pass) Ranged reach: the statement that no lob has a working area was wrong and contradicted the Minion Wizard section; rows 211 and 215 leave a damaging patch (first hit on the 61st tick after landing).
- (correction pass) Dark Knight: a blocked strike still costs the damage left after shield and armour; the stand-in reach of its quick cut now matches the reach table (9.4).
- (correction pass) Minion Grunt: worked exchange, contact ticks and the test vector corrected; first hit and hits per 600 ticks recomputed
- (correction pass) Minion Brute: slot 0 lands on tick 44 from every start up to 10 units; gate 94 and end 95; example timeline and slam corrected
- (correction pass) Minion Warrior: flurry hits are ticks 16, 47 and 77 on a still hero; charge row and example timeline corrected
- (correction pass) Flower Monster and Poison Flower Monster: claw hit ticks by distance, slam reach and example timeline corrected; the follow-through clip never hits
- (correction pass) Dumb Skeleton and Skeleton Fighter: slot 0 contact ticks and reach, lunge hit ticks and reach corrected
- (correction pass) Rogue, Thief, Bandit, Thug and Werelupe Elite: hit ticks and reach corrected (Thief slot 0 tick 26, 27 beyond 4.75 units; Bandit and Thug third attack by distance)
- (correction pass) Drackonack bite lands 4 ticks and Giant Drackonack 6 ticks after the bite clip starts
- (correction pass) Minion Artillery: the bite starts with the hero 9.0 to 9.5 ahead and lands 7 ticks later; example timeline corrected; the run is at strike speed from its first tick
- (correction pass) Dark Knight: hit ticks per slot, one reach row and the example timeline corrected; slot 0 misses in the example
- (correction pass) Hurt shapes: stored lengths and radii are used as they are, a larger variant is not given larger capsules; all raised to High
- (correction pass) The alarm wait without an alert clip does slide the knight along (raised to High)
- (correction pass) Ranged hit ticks of the archer, wizard, magician, artillery, skeleton and plant shots recomputed from release point, speed, gravity and the exact shot test
- (correction pass) A lob with radius 0 does touch the hero when its centre enters his body cylinder; the slow lobs of Wizard row 215 therefore can hit a hero who stands still (13 to 15 of 100 with their scatter)
- (correction pass) Spore Monster: seed release point, flight and landing places corrected; the landing place varies inside a range
- (correction pass) Failed grabs of the Brute, Thug and Plant Monster: end ticks settled (High)
- (correction pass) Wander, patrol, guard and hidden start states settled (High); a goal is dropped on the tick after a mesh border contact, not on the same tick
- (correction pass) Pack 1122: set 1 loads with flag 30 set and 31 clear; sets 3, 4 and 5 are three waves of one guardroom fight
- (correction pass) Crossroads Dark Knights load from the bridge trigger and leave with the hero; Heroes Rest groups replace each other; Drackon Ridge sets 4 and 7 have simpler conditions than stated
- (correction pass) Meridell Village: the 5 second wait comes before the camera scene, not after it
- (whole-area pass) The Thug (row 154) has map search flag 0, so it never searches for or fetches coins; only the Thief and Rogue do.
- (whole-area pass) Minion Warrior reach table: the distances measured from the swing's start recomputed with the single-key root step.
- (whole-area pass) Weapon reach tables: the flyer, Restless Spirit, Skull Spirit, Thief, Bandit and Thug tables hold under the full finite-cylinder rule.
- (whole-area pass) Minion Brute, Flower Monsters, Spore and Plant Monster, Minion Warrior and the first-touch timing table: from-the-start reach distances and first-touch ticks recomputed with the current key's root record alone (no blend between keys).
- (whole-area pass) Thief, Bandit, Thug, Drackonack, Skeleton, Artillery and Dark Knight reach rows and first-touch ticks recomputed with the current-key root step.
- (whole-area pass) Ranged reach: emit points, farthest hit distances and some hit ticks for the Archers, Wizards, Magicians, Poison Flower lob, Plant Gunner and Thief recomputed with the current-key root step.
- (whole-area pass) Weapon reach tables: all enemy reach tables confirmed with the full overlap rule and the current-key root step; three from-the-start figures of the Minion Warrior corrected (10.4, -0.5, 10.5); reach of the Illusen's Glade Grunt hover volume added.
- (whole-area pass) Ghost Minion Wizard row 215 can be walked through outside its attacks.
- (whole-area pass) Spell target pickers: the Skeleton Wizard needs only a positive reanimation countdown; the Magician and Minion Wizard casts filter by status 4 (strength) instead of by animation ids; townsfolk are excluded by the candidate filter.
- (whole-area pass) Knock-down length is the row's ground timer range, not always 300 to 900 ticks.
- (test vectors) Corrected the Thief's armour and theft statements in the same way.
- (LEAD-1224) Movement tables: added what a clip played once gives in its last key, with the travel of the dodge and hit rows counted by it
- (R-0292) Meaning of "last seen + x" corrected: moved back toward the enemy.

## Summary

The game has 49 kinds of ordinary enemy that fight the hero and are not bosses. All of them are behaviour class 17, the common enemy controller of SPEC-0038: they share the think loop, the pre-step (notice, alarm, hit hooks), the agro machine, the attack choosers, the attack sequencer, the attack manager and the death hook. They differ by their monster row (SPEC-0029) and by their own animation table, which is what each kind's guide records: the row numbers, the animation-id-to-clip map with gate ticks, the attack slots with their bands, rolls, damage and clips, the movement speeds, the defence and counter rolls, a worked timeline, the mistakes a port is most likely to make, and the open questions.

Where the kinds are covered:

- This spec and SPEC-0065 together: nine batches covering 41 kinds, in the order Minion Corps A (Grunt, Archer, Brute, Warrior), Shadowglen Plants (Flower Monster, Poison Flower Monster, Spore Monster, Plant Gunner, Plant Monster), Road and Ridge Brigands (Thief, Bandit, Thug, Drackonack, Giant Drackonack, plus the field Rogue), Skeleton Legion (Dumb Skeleton, Skeleton Fighter, Skeleton Archer, Skeleton Wizard), Minion Corps B (Wizard, Magician, Artillery, Dark Knight), Bog and Sewer Creatures (Swamp Tentacle, Tentacle, Slorg, Giant Slorg), Flyers (Biting and Shooting Spellbook, Crokabek, Mountain Crokabek, Swamp Crokabek), Crypt Spirits and Knights (Restless Spirit, Skull Spirit, Spirit Sword, Death Knight) and the Cogham Ixi Force (Ixi Spearman, Ixi Archer, Dark Ixi Spearman, Dark Ixi Archer, plus the Henchman rows in the field).
- Arena fighters: Rogue, Ixi Henchman, Sludgy, Skeleton Fighter and Werelupe Elite as the five rounds of the Meridell arena are in SPEC-0063. The batches here give what is different for the same kinds in the field, where the default state is 5, 6, 7 or 8 instead of the arena start.
- Spiders: Spyder, Poison Spyder and Giant Spyder are in SPEC-0017.
- Boss minions: the Tentacle of the Juppie fight, the Henchmen of the Ixi Chieftain and the Minion Warrior and Grunt summoned by the Darkest Faerie are in the boss specs (SPEC-0014, SPEC-0015, SPEC-0054); the batches describe the same rows where they also stand in the field.
- The Werelupe Basher, Werelupe Bone Thrower and Evil Harris, and the Werelupe Elite in the field, are in the last section, "Werelupe Burrows and Library Oddities", in SPEC-0065.
- The Altador Coliseum rounds (module 1371) are spread over the batches: round 1 (brigands) in the Road and Ridge Brigands section, round 2 (the Dark Ixi group) in the Cogham Ixi Force section, round 3 (Drackonacks) in Road and Ridge Brigands and the skeleton round in the Skeleton Legion section.

Whole-game facts the batches rely on: spawning is proximity streaming (an embedded block holds at most 6 live enemies, 12 in two packs, and releases an enemy when the hero is more than 280 units away); a killed enemy stays dead except the reanimating Skeleton rows; element-variant rows of one kind differ only by the target type and the status or projectile words, never by hit points or clips unless a section says so.

All times are ticks (60 per second) unless stated. "c" is the tick on which an attack is chosen, "s" the tick on which the sequencer requests the strike clip, and "gate" the number of ticks after a clip request at which the clip's progress first reaches 0.99. A clip with the common speed byte 2 advances 0.25 keys per tick at play rate 1.0, so a one-shot clip of F keys passes its gate 4(F - 1) + 1 ticks after the request (clips longer than 24 keys can pass one tick earlier; Timing table below).

This spec holds the roster, the shared field behaviour and the first five batches (Minion Corps A, Shadowglen Plants, Road and Ridge Brigands, Skeleton Legion, Minion Corps B). The other five batches (Bog and Sewer Creatures, Flyers, Crypt Spirits and Knights, Cogham Ixi Force, Werelupe Burrows and Library Oddities, which also holds the Altador Coliseum overview) are in SPEC-0065, which uses the shared field behaviour defined here.

## Roster

HP is per row (two values where rows of one kind differ). "Rows" are the monster rows of resource 530 (SPEC-0029). Section names are the batch headings: Minion Corps A, Shadowglen Plants, Road and Ridge Brigands, Skeleton Legion and Minion Corps B are in this spec; Bog and Sewer Creatures, Flyers, Crypt Spirits and Knights, Cogham Ixi Force and Werelupe Burrows and Library Oddities are in SPEC-0065.

| Kind | Rows | HP | Main areas | Where described |
|---|---|---|---|---|
| Minion Grunt | 183 to 189 | 50 | Meridell Plains, Fyora's Palace, Heroes Rest, Meridell Castle first floor | Minion Corps A |
| Minion Archer | 190 to 196 | 40 | Fyora's Palace, Meridell Village, Heroes Rest, Bogshot Swamp | Minion Corps A |
| Minion Brute | 169 to 174 | 300 | Meridell Village, Arena District, Bazaar District, Park District | Minion Corps A |
| Minion Warrior | 204 to 210 | 100 | Black Keep Grounds, Heroes Rest, Meridell Plains, Illusen's Glade | Minion Corps A |
| Flower Monster | 147, 149 | 23 (melee), 16 (spitter) | Shadowglen Woods, Shadowglen Burrows, Steppe Plateau, Farm Road | Shadowglen Plants |
| Poison Flower Monster | 148 | 25 | Shadowglen Woods | Shadowglen Plants |
| Spore Monster | 221 | 35 | Shadowglen Woods, Farm Road | Shadowglen Plants |
| Plant Gunner | 220 | 35 | Shadowglen Woods | Shadowglen Plants |
| Plant Monster | 219 | 50 | Shadowglen Woods | Shadowglen Plants |
| Thief | 152 | 50 | Bandit Caves, Farm Road, Meridell Plains, Brightvale Coast | Road and Ridge Brigands |
| Rogue | 153 | 80 | Bandit Caves, Farm Road, Western Brightvale | SPEC-0063 round 0; field differences in Road and Ridge Brigands |
| Bandit | 151 | 60 | Bandit Caves, Farm Road, Meridell Plains, Brightvale Coast | Road and Ridge Brigands |
| Thug | 154 | 120 | Bandit Caves, Western Brightvale, Coliseum, Farm Road | Road and Ridge Brigands |
| Drackonack | 144 | 55 | Abandoned Mines, Drackon Ridge, Bandit Caves, Cogham Steppes | Road and Ridge Brigands |
| Giant Drackonack | 145 | 300 | Drackon Ridge, Cogham Steppes, Meriload Mine, Abandoned Mines | Road and Ridge Brigands |
| Dumb Skeleton | 226 | 50 | Oubliette, Haunted Tombs, Meridell Plains, Werelupe Graveyard | Skeleton Legion |
| Skeleton Fighter | 227 | 75 | Crypt of the Fallen, Old Mine, Dungeon Ruins, Haunted Tombs | SPEC-0063 round 3; field variant in Skeleton Legion |
| Skeleton Archer | 224 | 50 | Crypt of the Exiled, Dungeon Ruins, Oubliette, Ancient Castle Spires | Skeleton Legion |
| Skeleton Wizard | 225 | 100 | Old Mine, Ancient Castle Spires, Haunted Tombs, Crypt of the Exiled | Skeleton Legion |
| Minion Wizard | 211 to 216 | 200 | Meridell Village, Heroes Rest, Illusen's Glade, Meridell Plains | Minion Corps B |
| Minion Magician | 197 to 202 | 80 | Market Town, Fyora's Palace, Arena District, Fyora's Palace Gardens | Minion Corps B |
| Minion Artillery | 162 to 167 | 300 | Bazaar District, Meridell Outskirts, Heroes Rest, Steppe Plateau | Minion Corps B |
| Dark Knight | 139 | 150 | Market Town, Black Keep Grounds, Meridell Village, pack 1098 | Minion Corps B |
| Swamp Tentacle | 238 | 75 | Bogshot Swamp, Bogshot Village, Werelupe Burrows | Bog and Sewer Creatures |
| Tentacle | 237 (sewers), 239 (Juppie pack, Shadowglen Woods) | 60, 18 | Meridell Sewers, Ancient Sewers, Secret Sewers | Bog and Sewer Creatures |
| Slorg | 229 | 75 | Meridell Sewers, Ancient Sewers, Black Keep Dungeon, Treasure Vault | Bog and Sewer Creatures |
| Giant Slorg | 230 | 250 | Secret Sewers, Treasure Vault, Black Keep Dungeon | Bog and Sewer Creatures |
| Sludgy | 231 | 80 | Bogshot Swamp, Meridell Treasure Vault, Werelupe Woods | SPEC-0063 round 2 |
| Biting Spellbook | 134 | 35 | Fyora's Library, Rathbone Family Crypts | Flyers |
| Shooting Spellbook | 135 | 35 | Fyora's Library | Flyers |
| Crokabek | 136 | 25 | Meridell Plains, Meridell Castle Courtyard, Drackon Ridge | Flyers |
| Mountain Crokabek | 137 | 55 | Cogham Steppes, Brightvale Outskirts, Steppe Plateau | Flyers |
| Swamp Crokabek | 138 | 35 | Bogshot Swamp, Werelupe Woods | Flyers |
| Restless Spirit | 222 | 75 | Ancient Castle Spires, Dungeon Ruins, Black Keep Dungeon | Crypt Spirits and Knights |
| Skull Spirit | 228 | 300 | Ruined Caves, Ancient Castle Spires, Crypt of the Sentries | Crypt Spirits and Knights |
| Spirit Sword | 140, 141 | 50, 65 | Knights Crypts, Crypt of the Sentries, Ancient Castle Spires | Crypt Spirits and Knights |
| Death Knight | 143 | 200 | Knights Crypts, Ancient Castle Spires, Crypt of the Fallen | Crypt Spirits and Knights |
| Ixi Spearman | 159 | 50 | Cogham Steppes, Cogham Village | Cogham Ixi Force |
| Ixi Archer | 156 | 65 | Cogham Steppes, Abandoned Mines, Cogham Village | Cogham Ixi Force |
| Ixi Henchman | 157, 160 | 65 | Cogham Steppes, Meridell Village | SPEC-0063 round 1; field notes in Cogham Ixi Force |
| Dark Ixi Spearman | 161 | 170 | Cogham Steppes, Abandoned Mines, Coliseum | Cogham Ixi Force |
| Dark Ixi Archer | 158 | 200 | Abandoned Mines, Cogham Steppes, Coliseum | Cogham Ixi Force |
| Spyder | 234 | 25 | Mountain Passage, Ruined Caves, Root Cellar | SPEC-0017 |
| Poison Spyder | 235 | 16 | Ruined Caves, Mountain Passage, Drackon Ridge | SPEC-0017 |
| Giant Spyder | 236 | 150 | Mountain Passage, Ruined Caves, Abandoned Mines | SPEC-0017 |
| Werelupe Basher | 240 | 75 | Illusen's Glade, Werelupe Burrows, Werelupe Woods | Werelupe Burrows and Library Oddities (SPEC-0065) |
| Werelupe Bone Thrower | 241 | 85 | Illusen's Glade, Werelupe Burrows | Werelupe Burrows and Library Oddities (SPEC-0065) |
| Werelupe Elite | 242 | 110 | Werelupe Burrows Lower | SPEC-0063 round 4; field notes in Werelupe Burrows and Library Oddities (SPEC-0065) |
| Evil Harris | 150 | 75 | Park Shrine, Fyora's Library (the three of the Endless Staircase, pack 1299, not the 1327 library hall) | Werelupe Burrows and Library Oddities (SPEC-0065) |

## Shared field behaviour

This is the one description of the rules every batch reuses. The base machine (think loop, setter, pre-step, agro order, sequencer) is SPEC-0038; this section gives the field-facing rules in plain terms so that a kind's section only has to state its own numbers. Where a section says "the shared rules" it means this section.

### Start states and what a spawn record supplies

The spawn record (SPEC-0006, kind 3) carries a default-state word, an alarm group byte (255 means none), a drop ordinal (-1 means none), a summon key, and a block of type-dependent words:

| Default state | Words read | Meaning |
|---|---|---|
| 0 | none | Stand idle for ever. Wakes only by a hit or by the alarm group. No notice check |
| 5 wander | float R, pause range (two integers, either order), pause percent | Wander square of side R about home |
| 6 patrol | path index, loop flag (0 loop, else back and forth), point pause range, random-stop percent, random-stop range | Walk the entry records of an area path, pausing at every point |
| 7 sentry or guard | one flag word | 0: stand at home and look around. Nonzero: hold the placed facing |
| 8 hide | emerge distance (float), cue word, selector (0 on most records; 1 on the hiding Spyders, Crokabeks and Werelupe Bashers, 1 or 2 on the hiding Biting Spellbooks) | Wait hidden at home |
| 9 follow | target character (the ordinal of a record in the follower's own region block, SPEC-0038, State 9), stay distance, keep-close flag | Follow a named character (Cogham Village Spearmen and two Dumb Skeletons, flag 0; Mountain Crokabeks and one Poison Spyder, flag 1). A follower that streams out and is bound again in the same visit loses its target and wanders |

Start of life: default 8 starts state 8 directly; every other word runs the setter with 0. The setter's default case gives state 0 for a row whose Display in Default is 1, and the first pre-step, which the think loop runs in the same step right after this start (SPEC-0038 Behavior 1), enters the default state, so a visible kind is in state 5, 6 or 7 from its first think tick. On a later return (an exit from agro, below) the setter runs inside a handler, so the enemy stands one tick in state 0 and the next tick's pre-step enters the default state. For a row whose Display in Default is 0 the setter gives state 23 instead (see the hidden kinds below). Default 0 stays in state 0. A record bound by a summon key skips all of this and starts in agro. Every exit from agro (leash, lost-sight search, victory pose, or the search of state 2 giving up) runs the setter with 0 and so repeats this entry. The home point is the placed position, rewritten from the position where an enemy is released alive by streaming, except for default 7 which always returns to its disc position.

### Idle states

- **State 5, wander.** Each tick the pause timer counts down while positive. With no goal held, a goal is chosen: if R is below 0.1 the goal is the centroid of a random triangle of the enemy's current navmesh (so it can cross the whole mesh); otherwise it is a point in the square of side R centred on home (x and z each a whole number drawn from 0 to R - 1, minus R / 2), tested against the navmesh, moved halfway toward the enemy and retried up to 10 times, then home. While the pause timer is below 1 the enemy walks to the goal with the wander gait (id 2 on the ground, 98 for flyers). The goal counts as reached when it is within 0.5, or the navmesh blocked flag is set with its counter at 120, or the walker reports no route (its route flag is clear, which happens when its search for the goal's navmesh triangle has swept the whole mesh without a hit); then the goal is dropped. These three tests run on every walking tick, after that tick's steer-and-walk step, and they are the only ways a goal ends: a goal has no age limit and no step budget, so a goal that is never within 0.5 and never trips the other two tests is walked toward for ever (High). The blocked-flag test is exact: only the counter value 120 releases the goal. The mesh border step runs after the think and sets the counter to 120, and the count is lowered before it is set, so the goal is dropped in the next tick's think after the contact, and again after every further tick of contact, not after the count has fallen (High). After the drop, a roll int[1, 100] below the pause percent starts a pause: the pause timer and the fidget counter are each drawn from the pause range. A percent of 0 never rests (the enemy walks from goal to goal). While paused the enemy plays the idle pick and, whenever the fidget counter is below 1 and the table has animation 3, plays it once through and redraws the counter.
- **State 6, patrol.** The record's +0xB8 names a path of the area's path list, a run of entry records of the pack (SPEC-0006, Tagged tables, tag 0x0A); the route is set up on the first tick, once in the life of the enemy, and the first target is point 1 (point 0 is first reached only when the path wraps or turns back). Loop mode (+0xBC = 0) goes 1, 2, ..., last, 0, 1, ... and back-and-forth mode (any other value) goes 1, ..., last, last - 1, ..., 0, 1, ...; neither repeats an end point. While the hold timer is below 1 the enemy walks to the current point with the patrol gait (id 4, flyers 99) over the navigation mesh, at the root speed of that clip (1.88 to 11.26 units per second for ground kinds, SPEC-0038 Behavior 49); when its horizontal distance is below 0.5 it has arrived and the hold timer and fidget counter are drawn from the point pause range. The next point is chosen on the following tick; the enemy stands for the draw minus 1 ticks (no stand for a draw of 1 or less), at every point including the middle ones. On the one tick of each awareness cycle on which the awareness countdown is 0, and only while walking, a roll below the random-stop percent stops it for a draw from the random-stop range (a range of 0 to 0 stops nothing). Holding plays the idle pick and, when the table has animation 6 (flyers 142), plays it once through each time the fidget counter has run down. After a notice, an alarm, a chat or a fight the enemy resumes at the point it was heading to (the offset, direction and remaining hold are kept); only a streaming release and rebind restarts the route, from the saved position, toward point 1. An invalid index sets no route: the enemy walks to entry 0 of the pack and rests there for ever (High). Rows with Display in default 0 patrol unseen and replay the appear animation (81) after each return.
- **State 7, sentry or guard.** Farther than 0.5 from home: walk home. At home with the flag 0: stand with animation 7 (flyers 144); whenever the fidget counter is below 1 play animation 8 (flyers 145) once through, then draw the counter from int[60, 600] and return to 7. The counter is 0 at creation, so a fresh sentry looks first. With the flag nonzero the enemy aims at its stored look point (the placed facing) with its aim turn weight every tick and plays animation 7. A sentry pushed off its post walks back.
- **State 8, hidden at home.** Stands at home playing the hide pick (id 9, or 128 to 131 by the selector), walking home first when more than 0.35 away (a row with the distance-hide flag, the two Tentacles, does not walk home). The wake test runs every tick: the horizontal distance to the hero against the emerge distance times F1, where F1 is 0.7 for a standing hero (action state 1), 0.75 slow walking (2, 5), 1.5 walking (3, 9), 1.75 running (4, 6, 10), 0.5 in action states 21, 22 and 41, 0.3 in state 23 and 1.0 in any other action state (SPEC-0038, Behavior 18); the test is strictly below, so a distance of 0 never wakes. Passing sets sub-state 1; the next tick requests the emerge clip (id 10, or 133 to 136 for selector 1 to 4; 165 for flyers whatever the selector) and sets sub-state 2; the enemy enters agro when that clip passes its gate. While it stands in the hide pick the enemy also clears its collidable flag every tick, so the hero can walk through it, including a cue-word-1 enemy that is drawn and hittable (SPEC-0038, State 8). A table without the emerge clip enters agro at once. Entering agro runs the setter with 19: outer sub-state 0, hold 0, recovery 0, all attack cooldowns 0, and the alarm broadcast.
- **State 9, follow.** Each tick find the character with the named id; if it is gone the wander body of state 5 runs in place (the state stays 9); otherwise adopt its gait number, then steer toward it and walk while the horizontal distance is at least the stay distance. Inside the stay distance the keep-close flag decides. Flag 0: stand in the idle pick. Flag nonzero: at 6.0 or farther walk on toward it and set the repeat timer to 0; nearer than 6.0, while the timer is 0 or below request animation 34 (the strike clip id of slot 0, played with no attack, window test or damage) and set the timer to 60 on the tick that clip passes progress 0.99, and while the timer is positive only count it down (SPEC-0038, State 9). The notice check runs, the alarm check does not include state 9, and socialize does not run.

### Noticing the hero

The notice check runs in states 3, 5, 6, 7, 9 and 2. The awareness countdown reloads with the row's awareness timer and counts down once per tick, so a cycle is the timer plus 2 ticks and the check can pass on one tick per cycle. On that tick roll A, int[1, 100], must be at most the awareness value. Then the row's distance band, scaled at both edges by F1, decides: nearer than the scaled near edge is noticed with no further roll; farther than the scaled far edge is never noticed; between them roll B, int[1, 100], must be strictly below the chance interpolated linearly from the near chance (at the near range) to the far chance (at the far range) over the unscaled band, halved when the hero is outside the view cone and halved again when the hero wears the Tattered Cloak. The interpolation uses the real distance and the unscaled ranges and is not clamped: with F1 above 1 a hero between the unscaled and the scaled far edge gets a chance below the far chance (zero or less never passes), and with F1 below 1 a hero between the scaled and the unscaled near edge gets a chance above the near chance. A blocked sight line replaces F1 by F2 (0.0 to 0.9 by action state) unless the row has the always-sees flag; both edges are then computed afresh from the row, so the talk halving (Socialize) is lost on a blocked line. The Tattered Cloak makes a blocked line never noticed. The interpolated chance is not truncated: roll B passes when it is strictly below it, so a chance of 66 passes on 65 of 100 draws and a chance of 25.5 passes on 25.

**Stage 1 and stage 2 (visible kinds, Display in Default 1).** A pass in states 5, 6, 7 or 9 calls the setter with 2: it draws the search countdown from the row's search range, stores the hero's present position as the last-seen point and enters state 2. State 2 runs its body on that same tick and on every later tick:

1. If neither the alert clip (id 18; 149 for flyers) nor the lose-interest clip (id 17; 148) is current, request the look clip (id 16; 147). A missing id 16 plays the idle pick.
2. Aim at the last-seen point with the row's aim turn weight. The enemy does not walk.
3. Run the notice check again with fresh rolls on the same tick. It can pass only on a cycle tick, so after the entry tick it is tested once per cycle. A pass requests the alert clip and the enemy enters agro when that clip passes its gate; the alert then runs to its end even if later checks fail. A table without id 18 sends a pass straight to agro on that tick.
4. With no pass the search countdown goes down by 1 each tick, but only while the alert clip is not current. At 0 or below the enemy requests the lose-interest clip and, when it finishes, runs the setter with 0 (back to the default state). A table without id 17 runs the setter with 0 at once. A row with a search countdown of 0 therefore returns to its default state on the entry tick when the repeat test fails. The notice check keeps running during the lose-interest clip, and a pass there still leads to agro.

The first pass is therefore a false start unless a second pass follows within the search window; a hit at any time skips the whole sequence (damage doubled, agro at once).

**Hidden kinds (Display in Default 0): state 21 instead of state 2.** Every Minion Grunt, Archer, Brute, Warrior, Wizard, Magician and Artillery row has Display in Default 0. Such an enemy is **hidden** whenever its class state equals its record's default-state word, and in state 21 until animation 82 is the current animation. Unless the active hero wears the Tattered Cloak or a script has run the invisibility-off command, a hidden enemy is not drawn, not hittable (swings, shots and power objects pass through it, so a hit cannot wake or double it), not auto-targetable, and does not occupy a navmesh triangle for others; it is still simulated and still notices the hero. With the Cloak worn, or after the invisibility-off command (scripted encounters run it together with the agro command), none of this applies. The order of the two commands matters: the agro command puts the enemy in state 2 only when the invisibility-off command came before it. When it comes after, as in pack 1122, the enemy is already in state 21, the alert of a hidden kind: it is drawn, but fights only after its own notice check or a hit (High). The Cloak affects only this predicate; it does not reveal the cue-word hiding below.

For these rows a notice pass calls the setter with 2, which gives state 21 and stores neither a countdown nor a point: state 21 keeps the values it was created with (countdown -1, last-seen point at the origin). Each tick state 21 runs, in this order:

1. If neither animation 82 nor animation 17 (148) is current, request animation 16 (147).
2. Aim at the stored point with the aim turn weight.
3. Run the notice check again with fresh rolls. If it passes, or animation 82 is current: if 82 is not current and the table has it, request 82 and stay; if 82 is current, wait for its gate and then call the setter with 19 (agro); with no clip 82, go to agro at once.
4. If the check failed and 82 is not current: the stored countdown goes down by 1; at or below 0 (always, on the first tick) request animation 17 (148) and, when it finishes, call the setter with 0 (state 23, then the default state). The notice check repeats every tick meanwhile, so a pass during clip 17 still leads to 82.

The enemy becomes visible and hittable on the first tick of clip 82 and a hit then gives agro with doubled damage. State 23 plays animation 81 through its gate and then runs the setter with the default word; it is not a hidden state, so a freshly bound or returning enemy is visible and hittable while it plays 81. Every start and every return to the default state of a Display-0 row passes through state 23. Default 0 rows of this kind stand in state 0, hidden.

**Cue-word hiding (Display in Default 1, state 8).** A waiting state-8 enemy is hidden while its emerge sub-state is 0, its cue word is 0 and its current animation is the hide pick; the same applies in the first, buried phase of state 14 for the two Tentacles. Hidden by this rule means not drawn, not hittable, not auto-targetable. With cue word 1 the enemy is drawn and hittable while it hides, and a hit wakes it with doubled damage. A hit never wakes a cue-0 enemy that is still hidden. When the cue word is 0, a group-alarm wake also starts the ambush sound sting (shared stinger 4, SPEC-0009); no camera is started, and a wake by distance never plays it (High).

### Alarm groups

A record with a group byte other than 255 broadcasts to its group every time it enters agro (including after a rise or a support cast). Each member checks for a new broadcast on a timer reloaded with int[15, 45] ticks (a check every 16 to 46 ticks, the timer running whether or not a broadcast is pending), so a member picks a broadcast up between 0 and 46 ticks after it is posted, depending on where its timer stands. This is the delay meant wherever a kind's section speaks of group members waking after a broadcast. A member in state 0, 3, 5, 6, 7 or 14 goes to state 2 (state 21 for a Display-0 row) and requests the alert id 18 (149) directly; a member in state 8 is woken whatever its distance from the hero: the alarm always asks for animation 10, never 165 or the selector ids; a table with id 10 plays it and enters agro at its gate, and a table without it enters agro on that tick with no emerge clip (so the flying minions that have 165 but no 10, every Grunt and Archer and many Wizards and Magicians, appear already in agro; High); members in any other state, and members in state 9, do nothing. For a visible kind the alert clip then runs to its gate and the member enters agro with no notice roll. For a Display-0 kind the alert request is replaced on the next tick by the look request, and the member must pass the notice check on its own or it returns to its default state. The group is by byte value and spans every enemy of the area with that byte, whatever its kind. A group number only means something inside its area, and a group of one is inert.

**Alarm with a missing alert clip.** A request of an id the table lacks plays clip 0 of the table's main set while the current-id word still reads the requested id; the state-2 handler waits for that clip's gate with no notice roll and then enters agro. The wait is the gate of whatever clip 0 is for the kind: 57 ticks for the Ixi Spearman (a jab swing), 79 for the Ixi Archer (a hold loop), 59 for the Dark Knight and Spirit Sword (a strafe-forward loop that also slides the knight about 10 units forward). A notice pass with a missing id 18 does not do this; it goes to agro at once.

**Notice gate between groups.** A Display-0 enemy (in any state in which it runs the notice check) cannot notice the hero while another Display-0 enemy in agro or state 2 belongs to a different alarm group, both bytes being other than 255. The other enemy blocks it only when its entity id is below the number of loaded character objects (SPEC-0038 Behavior 47, item 8); with few regions loaded many enemies lie above that and block nobody. Visible kinds are never gated.

### Hits, doubled damage and reactions

A hit on an enemy that is not in agro doubles the damage once, takes agro through the setter with 19, starts hit-reaction kind 0 (animation 57, outer sub-state 10; flyers use kind 6 or 7, below) and turns the enemy to face the attacker. The rule is the same from every class state other than agro: idle 0, chat 3, search 2, wander, patrol, sentry, follow, 8 (when not hidden), 14, the coin fetch 17, the support cast 18, and the Display-0 states 21 and 23 once the enemy is visible. Hero swings and shots pass through a hidden enemy, so only noticing or an alarm wakes it.

### Socialize

Rows with the socialize flag (row word 0x40 equal to 1; rows 139, 142, 151 to 154, 156 to 161, 204 to 210, 224, 228, 233 to 235 and 240 to 243, which include the Thief, Bandit, Thug, Rogue, the Minion Warrior rows and the six Ixi rows) can be picked as chat partners. The scan that starts a chat is run by every common enemy in states 5, 6 or 7, whether or not its own row has the flag: only the partner's flag is tested (High). The quiet countdown starts at 0, so the first scan happens on the first tick; each scanning enemy lowers only its own quiet countdown and talk countdown, by 1 per scan tick. While its quiet countdown is below 1 the enemy looks for a peer with a nonzero flag, not in states 1, 2, 3, 19 or 21 (a peer hidden in state 8 is allowed and is pulled out of hiding into the chat), whose own quiet countdown is below 1, within the sum of both pair radii and on the same navmesh. Both go to state 3, walk toward each other, stop below 6.0 (a fixed distance; the row's 5.0 at 0x48 is not read), turn, and play a chat clip (id 14, or 111 to 114 by a draw; the idle pick when the table lacks it) for a talk time drawn from the row's talk range at the moment of the stop (the walk does not use it up), then return to their default state; a pulled hidden enemy hides at home again. The setter itself never writes the countdowns, but the end of a chat (or a broken pairing: partner missing, no longer chatting or on another navmesh) draws both the talk and the quiet countdown afresh from the row. While the talk countdown is positive the notice ranges are halved, so a pair that has just parted stays short-sighted for the new talk draw. Drackonacks, Giants and the flyers can never be picked, and can start a chat only when a flagged partner on their own navmesh is within the pair-radius sum: on disc the placed positions allow this for a Giant Spyder beside a hidden Spyder in the Mountain Passage and for sentry or wandering Minion Artillery near Minion Warriors (pack 1414 and Steppe Plateau), where the chat makes the hidden-kind pair visible (Medium for whether the navmesh test passes at these places: the triangle under each of them was not worked out. Default if unresolved (rewrite choice): run the test as stated, with no special case).

### Map search and support casts

Rows with the map-search flag run a search every tick in every class state except state 18 itself, outer sub-state 11 (confused), a hidden Display-0 enemy standing in its default state, and any tick on which its own search cooldown is positive. The candidate is picked first (for the coin kinds, the nearest world item of each coin kind 135 to 139 in order), then a roll int[1, 100] below the row's chance is made every tick until it passes. For the support types (2 to 8) a pass counts only while the recovery countdown is at 0, and the search cooldown is drawn only then. The coin search tests no recovery countdown and draws no cooldown: the coin kinds (Thief and Rogue; the Thug's row has coin-search numbers but its map search flag is 0) go to state 17 to fetch the coin when a route to it exists and the hero is farther than the row's stop-greed distance (10.0 on both). The support types (Skeleton Wizard raising, Minion Wizard and Magician healing and buffing, polymorph, and the others in each kind's section) put the caster in state 18: it requests animation 137, aims at the target, fires its spell once on the first tick that the clip's event bit 0x20 is current, and at the end of the clip runs the setter with 19. That setter clears the recovery countdown and every attack cooldown, restarts the outer sub-state at 0 and re-broadcasts the alarm group, so a caster that cast from a non-agro state enters agro without having seen the hero. A row whose chance and range are both 0 never casts.

### Grab machine

A slot with the grab flag (0x08) runs the grab machine in place of a weapon test, every tick of sequencer state 2 (the strike state). On its choose tick the machine seizes the hero if the enemy's facing dot toward the hero is above 0.5, the hero is within the slot's melee range, the hero's touched flag is clear (the contact flag of his motion record; no stun status is tested, R-0278) and the straight path from the hero to the grab point is clear (the line-of-sight segment query of SPEC-0018 with the restriction flag clear). While he is held, every tick of the hold tests the same touched flag and the same path query from his last good position to his carried position; a set flag or a blocked path ends the hold at once (hero back in base state 1, velocity cleared, put back at the last good position). The hero is put in the held base state and the enemy requests the slot's follow-through clip (id 35 + 5k, the C clip) in the same tick, at the strike speed word. The hero is carried at the enemy's attach point (the enemy's model step places him there every tick of the hold, SPEC-0029 Behavior 23) while the enemy stays in the strike state; one controller rumble is requested on the seize tick and it does not repeat during the hold, and the hero's grab cry (cue 3 of the hero's own voice bank, unpositioned) starts on the same tick. The throw happens on the first tick the current clip frame (of C, which now plays) carries event bit 0x20: the hero is thrown with the row's throw speed, the strike test reports a hit for that tick (a take-hit of damage 0, plus the steal roll for the Thug), and the sequencer, for which a completed grab is an ordinary landed hit, goes to its follow-through state (not its blocked state) on that tick. The follow-through clip is C itself, which is already playing, so it is not restarted: it plays on to its gate at rate 1.0 (the follow-through state writes no speed word, so a slot with a strike word above 1.0, such as the Swamp Tentacle's 1.5, slows to 1.0 from the tick after the throw). A slot with the orient flag turns the enemy to the thrown hero at weight 1.0 on each of these ticks. On the tick of C's gate the sequencer goes to its recovery state, and on the next tick, because the grab flag skips the recovery clip E, the end path runs. The D clip is never played by a grab, and no blocked-strike cue sounds (High). Per kind: Minion Brute throw s + 93, C's gate s + 137, end path s + 138; Thug s + 101, s + 125, s + 126; Plant Monster s + 113, s + 149, s + 150; Swamp Tentacle s + 76, s + 131, s + 132. **A grab deals 0 damage on every row**, whatever damage word the slot lists. A hit that reaches the grabber frees the hero at once. A choose test that passes distance and facing but fails on the touched flag or the path puts the hero in base state 1 and clears his velocity; a failure on distance or facing leaves him alone (High). If the choose test fails, the machine requests the slot's recovery clip E (id 37 + 5k) on the next tick when the table has it; the strike state waits for that clip's gate and the end path follows on the next tick (no contact; High). Per-kind ticks: Minion Brute, Thug and Plant Monster sections.

### Weapon contact and the hero's hurt shape (the general rule)

Every melee strike of every kind in these guides uses the asymmetric weapon-versus-body collision rule in SPEC-0018 (SPEC-0038 Behavior 13, Strike test and Weapon test). On a tick when the strike clip's current frame has the weapon window bit (bit 0x1 for weapon 1, 0x2 for weapon 2, 0x4, 0x8 and 0x10 for weapons 3 to 5), the weapon volume is tested against the hero's previous-tick body pose. Use the weapon's listed radius and full height, the clip's attachment point and frame, and the frame's Z row as its axis; the body side uses Tor's nine small capsules or Roberta's one (radius 0.37 to 0.44; SPEC-0036 Hero body cylinder in the enemy hit tests). The exact decision follows SPEC-0018's near-parallel summed-radius and axial-interval case, or its general finite-cylinder-to-facing-card case. Do not replace this asymmetric test with a symmetric round-cylinder overlap or an oriented-box approximation. No enemy-centre distance, extra facing gate or sight test is part of the weapon contact test. A hero's guard changes only what happens after contact (SPEC-0038 Behavior 13, steps 3 to 5). Each kind's "Weapon reach" table gives distances produced by that rule for its strike clips. A port that poses the attachment frames can reproduce the test; a port that cannot may use the table's "at the tick" range as a fixed band in front of the enemy (a rewrite choice that loses height and sideways limits).

### Weapon reach tables (how the per-kind figures are made)

Confidence: High for the method, the window ticks and the distance ranges (Tor idle and level, on a 0.1 grid, so each end is good to about 0.1, and to about 0.5 in the last column, which was sampled more coarsely; two independent calculations agree). A hero in another pose shifts the ranges by up to about 1.0. The contact shape is asymmetric as defined in SPEC-0018; diagonal and moving-target outcomes depend on its facing-card branch and the sampled poses. Every "Weapon reach" table of this spec, of SPEC-0063 and of SPEC-0065, and the spider table of SPEC-0017, has been confirmed against the full decision table of that rule, with the clip's root travel taken from the current key's record alone (SPEC-0005, root step) (High for the volume test in those rows; Medium for the posed frames, which are worked out from the clips for a hero in his idle pose and not compared with a running game).

Method. For each kind and each attack slot that has a strike clip, the clip is played tick by tick as in the timing table. The strike test of tick s + j uses the window bits of the cursor reached after j passes, and the attachment frames of the pose sampled by the pass of the tick before (one pass old). The first pass runs at the wind-up speed word, later passes at the strike speed word, and second clips (C) at 1.0. The clip's root motion moves the enemy from the next tick on. Each attachment frame is the bone's world matrix, then the pose entry's offset, then its three angle rotations (SPEC-0005 Attach points and carrying); the weapon centre is the frame's translation and its axis is the frame's third row. The enemy's placement matrix is the facing basis and there is no extra model scale; the size of the Giant kinds comes only from the per-joint translation scale of SPEC-0005. The collision decision is the exact asymmetric rule in SPEC-0018, evaluated against the previous-tick hero pose.

Hero shapes. Tor idle, with Tor turned to face the enemy: a stack of small capsules from 0.19 to 3.16 above his feet, 0.89 behind to 0.85 in front of his origin along the facing, and 0.66 to the side on one side and 0.34 on the other. Roberta idle: one capsule from 0.97 to 2.08 above her feet, radius 0.436, within 0.44 of her origin across the facing. Swinging or walking poses move Tor's capsules by up to about 1.0; idle breathing moves them by less than 0.05.

Conventions of every "Weapon reach" table.
- Slot (phase, clip): the attack slot, whether the strike clip is the first one requested on tick s (B) or the second one requested on tick sC after a charge (C), and the clip index.
- Weapon: the weapon number, radius by height.
- Window ticks: the ticks on which the clip's frame carries that weapon's window bit; "level contact" is the part of them on which some position of an idle, level hero straight ahead is touched. The tick on which a hit lands is the one given in the kind's hit and hurt windows text (that text is authoritative); the reach tables only add where the hero must stand.
- Centre forward / up / side: the range of the weapon cylinder's centre in the enemy's own frame (forward along its facing, up from its origin, then across its facing) over the window.
- Tor ahead, at the tick: the range of distances of Tor's origin ahead of the enemy's position on the same tick (negative is behind) over which some window tick touches him.
- Tor ahead, from where the enemy stood at s: the same range measured from the enemy's position on the tick the clip was requested, so it includes the enemy's own travel during the clip.
- Tor feet vs enemy origin: the range of heights of Tor's feet relative to the enemy's origin over which some window tick touches him.
- Each range is the union over all ticks of the row; a single tick touches a narrower band.

Test vectors.
- A weapon of radius 3.0 and height 1.0 with its axis vertical, centred 10 ahead of the enemy and 1 up, touches Roberta's capsule when her origin is 11 or 13.4 ahead and misses at 13.44 (the threshold is 10 + 3.0 + 0.436 = 13.436).
- Minion Grunt, slot 1, weapon 1 (radius 3.0, height 1.0), window s + 16 to s + 27. On ticks s + 16 and s + 17 the weapon centre is about 6.4 and 6.2 above the enemy's origin and no level hero is touched; the first level contact is s + 24 (a level Tor 4.0 to 6.8 ahead). On tick s + 27 the centre is about 1.6 ahead and 0.1 up, and a level Tor whose origin is 0.3 to 4.0 ahead of the Grunt is touched.

### Timing table and units (every common enemy; timing pass)

Confidence: High for the units, the counters and the gate arithmetic. The first-touch ticks are computed, not observed in play: High for the case they describe (Tor idle, straight ahead, on the enemy's floor, the enemy walking in or already in range, with the clip fade, the chase stop and the body push included); a hero who moves, turns or swings shifts them, and so does the flinch pose in the later windows of a multi-hit swing (Medium there).

**Units.** One tick is one pass of the main loop, 1/60 s (SPEC-0007). Every counter in these guides is a whole number of ticks that the enemy's think lowers by one per think tick: slot cooldowns, the recovery countdown, the defence hold, the strafe hold and lock, the awareness cycle, the alarm countdown, the loop-strike countdown, the death disappear countdown and the reanimation countdown. A range written int[a, b] is drawn with both ends included. Row fields written in seconds are already ticks on the disc except the status durations, which are drawn in ticks and then divided by 60 and truncated to whole seconds (SPEC-0038 Behavior 13). Clip time is in keys: at play rate R a clip of speed byte S advances R x 0.5 / S keys per tick, so speed byte 2 at R = 1 is 4 ticks per key; a window on keys a to b is read by the strike test on ticks s + 4a to s + 4b + 3 (s = the request tick), and a one-shot clip of F keys passes its 0.99 gate on s + 4(F - 1) + 1 for F of 24 keys or fewer (SPEC-0005, Clip progress; longer clips can pass one tick earlier). The rate words of a slot are stored before the same tick's re-time: the pass of the request tick of B runs at the wind-up word, the passes of state 2 (including the pass of the contact tick) at the strike word, and the passes of state 3 and later at 1.0.

**What does not count down.** None of these countdowns runs while the world is frozen (the pause page, the item screens and the other code-9 screens; only the hit-flash ramp, the tint and the 3 s of a thief's shown item go on there, SPEC-0046), while its zone is inactive, or while its base state is one in which the think is not stepped (16 dead, 25, 33 script-held, 36, 42, 53, 55). The four slot cooldowns also stop on every tick on which the hero is not attackable (hurt, knocked down, held, talking and the other busy states of SPEC-0036); the recovery countdown and the defence hold keep counting on those ticks. A dialogue box does not freeze the world: the enemies stand in the pause state 20, but the awareness, grounded and alarm-check countdowns go on, and status effects still hurt (SPEC-0038).

**Phases of one melee attack** (choice tick c; s = the tick the strike clip B is requested):

| Phase | Ticks | Notes |
| --- | --- | --- |
| Choice | c | Normal choice runs only while the hero is attackable, the recovery countdown is below 1 and the outer sub-state is 1, 3, 4 or 11; the cooldown is drawn here and again at the end path |
| Approach (sequencer state 0) | c to s - 1 | Walk at gait 0 until d is at most the slot's melee range, then state 1 on the next tick; the chase stop drops the step within the sum of the radii (enemy radius + 1.175 for either hero) |
| Wind-up A | s_A to gate | Skipped in the same tick when the kind has no A clip (most kinds) |
| Strike B, window | from the first window tick | The strike test runs every tick of state 2 |
| Hit | first window tick on which a weapon overlaps a hero capsule | Not the window start; one hit per window (hit list) |
| Follow-through C or B to its gate | after the hit | A window that reopens in the same clip re-enters state 2 one tick after it reopens |
| Recovery E, end path | gate of the last present phase, + 1 | Recovery countdown drawn; cooldown redrawn |
| Next choice | end path + recovery draw, at the earliest | And only while the hero is attackable |

**Window start against first touch** (the hit tick for an idle, level Tor straight in front, at the start distances the approach leaves; counted from the request tick of the clip named):

| Kind and attack | Window opens | First touch (hit tick) |
| --- | --- | --- |
| Minion Grunt slot 1 / slot 2 | s + 16 / s + 32 | s + 25 / s + 38 for every rest height from 1.5 to 3.0 above the hero's feet and every start distance up to the range of 5.0 (rows 183 to 189 share the clips, volumes and speeds; the older record layout of Illusen's Glade excepted). A Grunt level with the hero's feet, which the 2.0 floor of its hover height does not allow on flat ground, would touch on s + 26 |
| Dumb Skeleton and Skeleton Fighter slot 0 / slot 1 | s + 36 / s + 28 | s + 40 / s + 29 |
| Skeleton Fighter lunge (slot 2) | s + 29 | s + 33 up to 6.5 ahead, s + 34 at 7.0 to 7.5, s + 35 at 8.0 to 8.5, s + 36 at 9.0, s + 37 at 9.5, s + 38 at 10.0 (the band ends at 10) |
| Dark Knight slot 0 / slot 1 / slot 2 / slot 3 | B + 6 / s + 48 / s + 16 / s + 20 | slot 0: B + 7 up to 10.5 ahead, B + 10 at 11.0, no touch from 11.5 (its range is 13); slot 1: s + 49 up to 8.5, s + 50 at 9.0 to 11.5, s + 49 at 12.0; slot 2: s + 19 up to 8.0, s + 20 at 8.5 to 9.0, s + 21 at 9.5 to 10.0 (the band ends at 10); slot 3: s + 20 up to 7.0. The bodies keep the hero at least 4.175 from the knight, so nearer starts do not occur |
| Rogue slot 3 (three windows) / slot 0 / slot 2 bite | s + 16, 40, 60 / s + 20 / c0 + 36 | s + 17, 41, 61 / s + 26 up to 4.75 ahead, s + 27 from there to 5.0 / c0 + 38 |
| Spyder and Poison Spyder swing; Giant Spyder swing | s + 17 | Spyder and Poison Spyder: s + 17 (hero up to 2.1 ahead), s + 18 at 2.2 to 2.3, s + 19 at 2.5, s + 20 at 3.0, s + 22 at 3.5, s + 25 at 3.8, no touch from 3.9. Giant Spyder: s + 17 up to 3.2 ahead, s + 19 at 3.5, s + 20 at 4.0, s + 21 at 4.5, no touch from 4.8 |
| Werelupe Basher and Elite jab / Elite three-hit swing | s + 20 / s + 28, 52, 76 | s + 20 / s + 29, s + 53 and s + 77 (the bodies are 2.35 apart by the first window; the last two for a hero who keeps his idle pose) |
| Sludgy swipe / slam | s + 32 / s + 19 | s + 36 / s + 21 to 22 |
| Evil Harris slot 0 / slot 1 | s + 28 / s + 32 | s + 28 (to 4.0 ahead), s + 30 at 4.5, s + 31 at 5.0 / s + 35 |
| Ixi Spearman and Henchman jab / lunge | s + 20 / c8 + 24 | no touch on a still level hero straight ahead at the 3.175-unit chase stop / c8 + 28 |
| Minion Brute slot 0 (rate 1.5) | s + 40 | s + 44 from every start distance up to the range of 10.0 |
| Flower Monster and Poison Flower claw / slam | s + 32 / s + 32 | s + 32 (7 or nearer), s + 36 (9.5 to 9.8, the usual end of a walk-in), s + 37 (10) / s + 32 (8 or nearer), s + 33 (8.5), s + 34 (9), s + 35 (9.5), s + 36 (10) |
| Thief slot 0 / slot 2 bite | s + 20 / sC + 16 | s + 26 / sC + 16 |
| Bandit slot 0 / slot 1 / slot 2; Thug slot 0 / slot 2 | s + 28 / s + 23 / b + 4; s + 28 / b + 4 | Bandit: s + 28 / s + 23 / b + 7 (b + 4 when the hero is within 3.5 at b, b + 5 at 4.0). Thug: s + 29 up to 5.5 ahead and after a walk-in, which ends 6.6 to 6.8 ahead (s + 28 at 6.0 and at 7.0) / b + 8 (b + 4 up to 4.0, b + 5 at 4.5, b + 9 at 5.0 to 5.5). The slot range of both kinds is 7.0 |
| Drackonack bite; Giant Drackonack bite | c0 + 4 | c0 + 4; c0 + 6 (the bodies keep the hero 4.675 or more ahead, too far for the first two ticks of the window) |
| Minion Artillery bite | b + 4 | b + 7 after a run (b + 8 from some starting distances); the hero is 9.0 to 9.5 ahead when the bite is requested |
| Minion Warrior slot 0 / slot 2 / charge C | s + 28 / s + 16 / sC + 24 | s + 28 / s + 16, then s + 47 and s + 77 / sC + 24 (the range of slots 0 and 2 is 4.0; the charge strikes from about 7.6 ahead) |

**Being hit.** There is no invulnerability timer on a common enemy: a countdown of 90 ticks is set by every hit but nothing reads it. A hit restarts the reaction clip (force start), so a reaction ends one gate length after the last hit: kind 0 (id 57) and kind 6 (id 152) run to their clip's gate (for example 37 ticks for a 10-key clip, 49 for 13 keys, 65 for 17 keys). The only times an enemy cannot be hit are its dodges (outer 5 and 6), the dead and rising states, the hidden kinds while hidden, a ghost in its ghost phase, a script hold, and a flyer while ids 74 to 76 of hit-reaction kind 7 are current. A hit cancels a running attack without the end path, so no recovery countdown is drawn and the slot cooldown keeps the value drawn at the choice.

**Death.** The death clip starts on the death tick and plays once; the disappear countdown (row value, ticks) starts on the first think tick on which the clip's progress is at least 0.95 and falls by one per tick; the corpse sinks 1/180 unit per tick once 30 ticks of the countdown have run (flyers do not sink); it is gone on the tick the countdown falls below 0. Reanimating skeletons never run this countdown.

**Worked exchange (Minion Grunt row 184 against Tor holding a weapon, both at full health, hero idle 12 units away; c = the choice tick).** The contact tick is computed with the Grunt at its real hover height (it comes in between 1.6 and 2.7 above Tor's feet and strikes from 2.0 above them); High for the order of events and the gates, Medium for the contact tick itself, which holds for Tor standing idle.

| Tick | What happens |
| --- | --- |
| c | Slot 1 chosen (49 percent per tick); cooldown drawn; sequencer state 0 |
| c to c + 30 | The Grunt flies at 0.2333 per tick, from the choice tick on (a flyer's row speed applies on the tick its flying clip is requested; a walker's first step comes one tick later); the step is dropped within 3.175 of Tor |
| s = c + 31 (c + 32 when rounding breaks the tie at 5.0 the other way) | State 0 sees d at most 5.0 on the tick before; B (clip 10) requested; the pass of s runs at 1.3 |
| s + 16 | Window opens; the weapon does not reach Tor yet |
| s + 25 | First touching tick: 25 damage (before armour and shield) and the status roll, inside the Grunt's think (item 6 of the tick). Tor is in the hurt state when his own update runs on s + 25, and his flinch clip (36 ticks with a weapon) starts in his animation pass of s + 25 |
| s + 26 to s + 62 | The Grunt's think (which runs before Tor's update in every tick) sees Tor hurt: its slot cooldowns stop counting and no new attack can be chosen; its recovery countdown still counts |
| s + 37 | B passes its gate (the passes after the hit run at 1.0) |
| s + 38 | End path: recovery int[15, 60] drawn, slot 1 cooldown redrawn (int[120, 240]) |
| s + 62 | Tor's flinch done test passes in his own update; he is back in state 1 |
| s + 63 | The Grunt sees Tor attackable again; its cooldowns resume |
| h (at least s + 62) | Tor presses a swing; the Grunt's melee defence sees it on h + 1 (the enemy thinks before the hero) and rolls a dodge at 9 of 100, because a first blow counts as normal (49 only for a quick one, such as Roberta's close swat) |
| h + 4 to h + 23 | Tor's swing window (sub-state 2): if the Grunt did not dodge and is in reach, the first touching tick deals Tor's damage; the Grunt plays reaction 152 from that tick and leaves it 37 ticks after Tor's last hit |

**What a port most likely gets wrong (timing).**
1. Landing the hit on the first window tick. The hit tick is the first window tick on which the weapon touches the hero, often 4 to 8 ticks later (table above).
2. Counting cooldowns in seconds, or letting them run while the hero is hurt or busy. They are ticks and they freeze on every tick the hero is not attackable.
3. Playing the whole strike clip at the strike word after a hit. The rate falls to 1.0 from the tick after the contact, which lengthens the swing (the Grunt's slot-1 end path comes on s + 38 to s + 41 after a hit and on s + 36 after a miss).
4. Giving enemies invulnerability frames after a hit, or not restarting the reaction clip on every hit.
5. Using 30 Hz frames or 50 Hz: one key of a speed-byte-2 clip is 4 ticks at 60 Hz.
6. Starting the disappear countdown at the death tick instead of at the 0.95 point of the death clip.
7. Drawing the slot cooldown only once; it is drawn at the choice and again at the end path.

### Attack manager

All class-17 enemies in agro share one attack-manager list (SPEC-0038 Behavior 45). Each kind has a weight (its difficulty value); an enemy may start an attack when the weights of the entries listed before it sum to at most the capacity, and the first listed one always may. The starting gear has capacity 0, so then only the first listed attacker (and any enemy preceded only by weight-0 entries) may start. Every other enemy that would start one waits in line (outer sub-state 12), unless its approach routine is 3 (keep distance, e.g. the Minion Archer, which never waits). On entry a waiting enemy walks to a stand-off point drawn in a square of side equal to the row's stand-off value around the hero. On arrival it plays animation 73 once (163 for flyers; skipped when missing), then draws int[600, 800] ticks and a new point in a square of side 50.0 around the hero; it stands facing the hero for those ticks and only then walks to the new point. It starts its approach again as soon as it no longer has to wait. Capacity 15 allows two weight-8 attackers and 39 allows five. A waiting enemy that rolls a counter is put back in the wait state, because the sequencer start is refused while it waits.

### Agro: idle pick, defence and counters

- **Agro idle pick.** In agro the idle pick (set-up on outer sub-state 0, and the idle animation of stand-still sub-states) is id 141 when the enemy is flying or its row has Can Fly 2, and id 1 otherwise. Outside agro the idle pick is id 0 (97 while a Can Fly 1 flyer is in the air) with idle fidgets: while the request already is the idle id a repeat timer falls by 1 on each call of the pick, and when it reaches 0 one of ids 115 to 119 is drawn evenly (a flying Can Fly 1 row uses 142 instead); a table that has the drawn id plays it once through, after which the pick returns to the idle id, and the timer is drawn again from int[120, 600] whenever another animation was playing, a fidget ends or the drawn id is missing (SPEC-0040; High). A table with no entry for the id plays clip 0 of its main set, which for some kinds is not an idle clip; each kind's animation table says which.
- **Defence is rolled once per swing.** The melee defence roll is latched per hero swing: it runs only when the defence hold is below 1, the enemy is not in a hit reaction and not mid-attack (except sequencer states 0, 1 and 5), and the hero is within 8.0 and facing the enemy (the dot of the hero's facing with the horizontal direction from the hero to the enemy is above 0.5; the enemy's own facing is not tested; SPEC-0038 Behavior 44). The swing is marked as judged as soon as the cooldown and swing tests pass, so a swing that fails the range or facing test is not judged again. The first roll, int[1, 100] at or below the block chance for the swing class (quick, normal, heavy), gives a block; otherwise a second roll below the dodge chance gives a dodge. Both rolls are always drawn (two draws of the shared random stream per judged swing, whether or not the first passes). On a block or dodge the defence hold is set to the row's missile defend time (minion rows: 120 for Grunt, Archer and Magician, 60 for Warrior and Wizard, 45 for Brute, 30 for the artillery) and the action starts; when the dodge or block action ends the hold is redrawn from the row's defence timer range (int[120, 300] for Grunt and Archer; the other kinds in their own sections, Warrior 0), which holds off further defence for that many ticks. Missile defence is not latched: on every agro tick, every live hero shot whose straight path over the row's look-ahead meets a hurt capsule gets fresh rolls (int[1, 100] below the row's missile dodge, then a second int[1, 100] below its missile block; a passing block overrides a passing dodge), so a shot that is predicted to hit for n ticks is dodged (on a row that only dodges) with probability 1 - (1 - q)^n, q = (chance - 1) / 100 (SPEC-0038 Behavior 44). The roll is off while the defence hold is above 0, in a hit reaction and in the recovery state of an attack; the per-kind "dodged on N of 100" figures below are the single-roll q, not the chance per shot. A dodge makes the enemy unhittable for its clip and abandons any swing in progress. A linked chain of Tor's blows is one swing with one roll, a blocking enemy turns to the hero on every tick, and a stopped blow ends the block one tick later; these rules, the answer out of a block and the way out of the fight after killing the hero stand once, for all kinds, in SPEC-0038 Behavior 44 ("The defence in plain words").
- **Counters are rolled every tick of a hit reaction.** While the enemy is in a hit reaction, the counter choice rolls every tick for each slot whose trigger is "own hit reaction" (trigger 6, with that slot's chance), so a counter with a high chance is near certain within the reaction's length. Only one slot is rolled per tick, the highest-numbered eligible one, and only when it is not the selected slot. The normal choice clears the selection on every tick outside an attack on which the hero is attackable, so this mainly keeps a running attack from being rolled again; while the hero is not attackable the last selected slot stays excluded (SPEC-0038 Behavior 14; High). Other triggers: 1 (the hero's recover window is open), 2 (dodging) and 3 (blocking), both also needing the recover window, which only Tor's swings open; 4 (own attack in sequencer state 5); 5 (sequencer blocked while the hero holds L1).
- **Confused (outer sub-state 11; High, from the code).** A confused enemy does not wander at random. Every tick it turns by blend 0.05 toward a fresh random direction and then, in the same tick, takes the ordinary pursuit step toward the walk goal it held when the confusion began (blend 0.3 in the goal's triangle, 0.1 twice per tick toward another triangle), so it goes on to that old goal with a slight wobble. The confused step itself never moves the goal, but while a wall blocks the sight line to the hero the lost-sight search re-aims it at the hero's present position every tick, and a choice that must wait in line gives it a stand-off point near the hero. The clip follows the way it last moved: after walking forward (approach, retreat, wander) it is id 69; after backing off or circling no id is named and clip 0 of its table plays, and after backing off the steering is turned round, so the enemy faces away from the goal. It moves by the root travel of the clip that plays; a flyer also gets its row's agro speed, forward or, after a back-off, backward. Within 0.25 of the goal it plays the agro idle pick (id 1 or 141) and turns toward the hero by 0.1 per tick. The normal attack choice still runs every tick with the usual bands, arcs and cooldowns, so a confused enemy that faces the hero attacks, ranged kinds included; within its radius + 1.425 of the hero the choice is rolled a second time on the same tick. The status itself does not break off a running attack (the hit that carries it does); while an attack runs, the confused state waits until it ends. Hits on a confused enemy show no flinch, and a dodge or block it starts lasts one tick. It never attacks other enemies. The full rule is in SPEC-0038 Behavior 44, Confused enemies. A table without id 69 plays clip 0. The "Confused" rows of the movement tables give the forward case.
- **Per-tick order in agro** (SPEC-0038 Behavior 44): recovery countdown, block-state fix, missile defence, melee defence, lost-sight test, normal choice (slots tested from the highest down, first pass wins), counter choice, distance-hide gate (the two Tentacles), outer switch, agro tail (route flag and leash). The normal choice runs only while the hero is attackable, the recovery countdown is below 1 and the outer sub-state is 1, 3, 4 or 11.

### Losing the hero, death and drops

Agro exits to the default state, through the setter with 0, by the leash (no route to the hero for 181 consecutive ticks while the walk waypoint is at least 15.0 from the hero, counted only in outer sub-states 1, 3 and 4; any other tick, including the stop branch of SPEC-0038 Behavior 44, resets the count), the lost-sight search (outer sub-state 9: the sight line is blocked, the enemy walks to the search point, which is the last-seen point, for approach 3 and 4 rows moved back toward itself (SPEC-0038 Behavior 44, outer 9), and gives up after the search counter passes 120) and the victory pose after a killing blow (id 73, 163 for flyers). There is no distance give-up: an enemy with a route follows the hero indefinitely.

Death runs the death hook (SPEC-0038 Behavior 34 and 36): base state 16, death animation 58 (153 for a flyer that is not grounded), payout of the placement's drop ordinal, then the disappear countdown starts when the clip passes progress 0.95 and the corpse is released when it passes below 0. A killed enemy stays dead (SPEC-0038 Behavior 47) except the reanimating Skeleton rows. Only rows that steal carry Neopoints; most rows steal nothing and carry 0.

### Flyers

Rows with Can Fly 1 fly while their ground countdown is not positive; rows with Can Fly 2 always fly. Flyers pick only flying-kind navmeshes (ground rows only ground-kind ones), and the goal point is set to the enemy's own position when the mesh index first becomes valid. The goal height is set whenever a walk target is set, and it differs by Can Fly value. Can Fly 1 (Minion Grunt, Minion Archer, Crokabeks): the hero's height plus the smaller of the row's maximum fly height and 0.2 times the horizontal distance to the hero, raised to at least 2.0 above the ground under the goal point, and the hero's height plus 2.0 in sequencer states 7, 8, 9 and 12. Can Fly 2 (Minion Wizard, Minion Magician): the hero's own height, lowered to the ground under the goal plus the maximum fly height when it is higher than that, with no 0.2 term and no lower bound, so a Can Fly 2 enemy flies level with the hero's feet, not above the hero. Both use the home point's height while the enemy waits in state 8. The height moves at most 0.1 per tick and skips dead or parked characters; a hold sub-state keeps the last goal. Hit-reaction kind 7 (a Can Fly 1 flyer with flying-hit value 1) grounds the flyer for the row's ground timer range (300 to 900 ticks on the Crokabek and Swamp Crokabek, 600 to 900 on the Mountain Crokabek; other rows differ, up to 3600 to 10800): the wait is on the ground gap (height above ground) at most 2.0, not on speed, and when the countdown ends the flyer relaunches (state 22) and returns to its default state; a missing clip 76 plays clip 0. The airborne attack-slot test is a Can Fly 1 test only: a trigger special of 1 (airborne only) passes only while a Can Fly 1 flyer is in the air, special 2 (grounded only) passes while its ground countdown is positive, and a Can Fly 2 row never passes special 1 and always passes special 2. A flying agro or idle velocity of the row is added along the class axis of the gait (forward, back or side) on top of the clip's own root travel, while the gait clip of the current class is the one playing (SPEC-0038 Behavior 51 item 4). Two exceptions: in attack sequencer states 7, 8, 9 and 12 the row velocity is added forward whatever clip plays, and during the flying dodge clips (138 and 139 for Can Fly 1, 53 and 54 for Can Fly 2) only the clip's root travel moves the enemy (SPEC-0040 Behavior 14D). In the hit reaction of kind 6 no new walk target is chosen away from the enemy's own position and the goal height is only capped at the maximum fly height.

### Movement tables (how to read the per-kind tables; movement pass)

Every kind below has a "Movement table". The shared rules behind it (root travel only, no walk or run switch, turning weights, circling direction, one extra step after a stop, flinch slides, corpse slides, giants, ledges) are in SPEC-0038 Behavior 51; read that first. Columns:
- Mode: the state or sub-state (wander = state 5 and the walk home of states 7 and 8; patrol = state 6; approach, hold, back off, retreat and circle = the agro archetype inners of SPEC-0038 Behavior 44; flinch = hit reaction; corpse = the held death clip).
- Source: "root" (clip root travel), "root + row" (flyers: clip root plus 2 x the row's flying velocity) or "none".
- Clip: the action id, then its key count; every clip has speed byte 2 (0.25 key per tick at rate 1) unless the row says S1 (0.5 key per tick).
- u/tick and u/s: the mean travel at rate 1 on flat ground, 60 ticks per second; a slow status halves both, a speed status doubles both. One-shots give the distance over the clip and its tick count instead.
- Last key of a clip played once: the body gets the travel of all earlier keys in full. Of the last key it gets half when the next clip is asked for on the tick on which progress passes 0.99 (dodge, flinch), and all of it when the next clip is asked for one tick later (blow, stopped clip). From 25 keys on it is none and half. Some dodge and hit rows below were counted without this; the travel by the end of the action is: Grunt hit 15.35, dodge back 14.13, side 11.39; Brute hit 4.27; Wizard dodge back 13.82; Magician side dodge 8.01; Thief hit 6.09, dodge back 10.02; Drackonack side dodge 8.12, hit 8.37; Giant Drackonack hit 3.74; skeletons hit 5.70, side dodges 6.01 and 6.07. High for blows, Medium-High for dodges (at most 0.5 units).
- Turn: the facing rule in that mode ("steer" = the navigation blend of SPEC-0038 Behavior 51, item 6: 0.3 per tick when the goal lies in the enemy's own mesh triangle; two turns of 0.1 in the same tick, together 0.19, when it lies in another triangle, the usual case far from the goal; one turn of 0.1 off the mesh, toward a goal point outside the mesh and on a tick on which either triangle changes; a 90-degree turn is within 10 degrees after 7, 12 and 23 ticks in these three cases; "aim w" = blend w toward the hero per tick; "snap" = 1.0).
- The patrol leg arithmetic and test vectors are in SPEC-0038 Behavior 49; the chase and flinch worked examples in SPEC-0038 Behavior 51.

Port mistakes shared by every kind: using a speed constant or a navmesh speed instead of the clip root; scaling travel by the giant size; speeding the walk clip up to "run" when the hero is far; turning on the spot; stopping exactly at a threshold (the original takes one more step); pushing the enemy back on a hit with a velocity (the slide is the reaction clip's root, straight away from the attacker); freezing corpses (a death clip that ends with root keeps sliding); circling toward the steering point (the side clip carries the enemy the other way).

### Sounds, clip effects and shots (how to read the per-kind lines)

High for every id, tick rule and block (disc tables and code); the subject named after a cue is Medium: the disc names no sample, so the subject is inferred from the action that plays the cue. Default if unresolved (rewrite choice): play the sample of the listed id, whatever it is called.

- **Where an enemy's sound comes from.** No class-17 routine plays a voice or attack sound of its own. Every sound an ordinary enemy makes is named by its own animation table: the entry of the animation id that is requested carries one cue of one creature sound block (SPEC-0005, Choosing an animation, word B; SPEC-0031). "39 -> 6 (swipe)" below means: when the main animation id changes to 39, cue 6 of the kind's block plays once at the enemy's position on the first tick of the clip. "from key 10" means that it plays when the clip reaches that key, and also once at the request when the clip before it already stood at that key or later, so such a cue can be heard twice (Dark Knight 6, 8, 16 and 17, Drackonack and Giant 18, Minion Brute 48; chances in SPEC-0005, Which cues can sound twice). "Loop" marks a keep-alive cue, held while that id stays current. An id that is not listed is silent. The exceptions that are not in the table are the hero's weapon hit sound on a hit, the hero's blocked-strike cue (SPEC-0031) and the alarm sting of cue word 0.
- **When a cue does not repeat.** The cue starts only when the id changes. A hit during a hit reaction restarts the clip of 57 or 152 but not its cue, so quick chained hits give one cry until the reaction ends. The same holds for a looping id that wraps (except a cue with a start key above 0, which plays once per loop).
- **Clip effects.** The same table entry can name an effect list (SPEC-0034 section 1). "58: 1623 at 0.90" means that effect 1623 starts when the clip of id 58 is 0.90 through and is let go at the end of the clip. A "shake" is the camera shake and rumble of SPEC-0034 5.3, given as seconds, strength and the two radii (full inside the first, none beyond the second). A "swing trail" is the ribbon between two points of the model (SPEC-0034 3.8), coloured by the slot's element.
- **Shots.** Every live shot of the enemy pool, whatever its row, model part or effect ids, trails a white additive ribbon 1.0 wide, level across the flight path, over the last 8 ticks of flight: 16 units behind a shot of speed 2.0, 8 behind one of speed 1.0. It fades out within 6 draw passes after the shot has gone (SPEC-0029 Behavior 9, Flight ribbon). This holds for arrows, bolts, stones, spells and lobbed summons; a kind's section adds only what the shot shows besides the ribbon: a model part (visual kind below 5) and its flight and hit effects.

### Missing animation ids

A requested id that the kind's table lacks is not an error. By category: a missing look id 16 plays the idle pick; a missing lose-interest id 17 runs the setter with 0 at once; a missing alert id 18 sends a notice pass straight to agro, and an alarm request plays clip 0 and waits for its gate (above); a missing emerge id plays nothing and the enemy enters agro at once; a missing attack phase id (wind-up, follow-through, recovery or blocked clip) is skipped in the same tick; any other missing id plays clip 0 of the main set, whose root travel then moves the enemy (the Poison Flower Monster's and the melee Flower Monster's clip 0 are walking clips, so their idle, hide and hold creep forward at 2.97 units per second; the Plant Monster's, Spore Monster's and Plant Gunner's clip 0 has no root travel). The detail for each kind is in its animation table.

### The batch sections

Five batch sections follow in roster order (the other four are in SPEC-0065). Each starts with the rules specific to the batch (placements and default-state counts, record values on disc, notice numbers, hidden or visible, animation tables) and then gives one build guide per kind. Where a batch section repeats a number of this section (a notice cycle, an emerge gate), the batch section's figure is the value for its own rows.


## When each placement group is loaded (load census for the batches of this spec)

Most field enemies are not part of an area's own region. The area's script loads one character set at a time into a slot (set j of pack P is region P + 1 + j, SPEC-0006); some sets load together, most are chosen by story flags, and a set that no call names is never present. Records embedded in an area's own region are present whenever the area is loaded and are not listed. "Flag n" is game-state flag n; flag 248 set is the Act 3 version of an area. The counts are placement records of the kinds of this spec in the set. Confidence: High for which call names which set and for the flag tests (every load call of each script has its full path condition, including the condition under which the thread that makes it starts); High for the pairing of a set number with its region (the load asks for the resource numbered P + 1 + j, and the character counts agree). Where a script already has a full section (SPEC-0039 to SPEC-0045) the figures agree with it; this section only collects them by enemy group. The Crokabek, flyer, spirit, Ixi, Tentacle, Slorg and Werelupe groups are in SPEC-0065.

**Present together (one load at a time per slot).** A thread that resets its slot before it loads removes the previous set, so a count below is the number present after the last load of that slot, never the sum over sets. Where a row says "one of" the sets exclude each other by their flags.

- **Farm Road (pack 934; High, SPEC-0045 threads 13 and 18 to 20).** Set 6 (10 spitter Flower Monsters and 1 Spore Monster) is the first ambush wave: it loads at the start of the module when flags 3, 4, 5 and 372 are clear, and is released when every one of its characters is dead (flag 372 is then set; it never reloads). Set 7 (Minion group: 8 Grunts, 1 Archer, 1 Wizard, 1 Artillery) loads at the start when flag 5 is clear and flag 4 is set. Set 8 (4 Bandits and 4 Thieves) loads at the start when flag 5 is set, or when flags 5 and 4 are clear and flag 3 is set. When flags 5, 4 and 3 are all clear neither 7 nor 8 loads. Sets 7 and 8 stay for the life of the module. The transition pack 691 (the road fight before the farm; one script shared with the never-reached packs 678 and 686) loads set 0 (a Bandit, a Thief and a Rogue) on the first visit (flags 124 to 126, 143, 146, 148 and 149 clear) and set 3 (one Thief) on a later visit (flag 126 set, 143, 146, 148 and 149 clear) or after the road-fight dialogue (flag 124 set); Medium-High for the order in which a player meets the visits, which the player's route decides; the flag tests are High.
- **Illusen's Glade.** Pack 706: one of its six sets loads by the highest of flags 63 to 67 that is set; set 3 (2 Grunts) while flag 65 is the highest, set 4 (2 Grunts) while flag 66 is (High). Pack 956: set 7 (15 Werelupe Bashers and 5 Bone Throwers) when flags 248 and 64 are clear; set 8 (3 Archers) when flag 64 is set and 248 clear; set 9 (3 Warriors of row 204, 4 of row 209, 4 Wizards of row 213, 4 of row 216) when flag 248 is set and flag 67 is clear (High). So the Act 1 and Act 2 glade holds Werelupes before the Gnarfas fight and 3 Archers after it, and the Act 3 glade holds the 15 Minions until flag 67 is set. The 15 records of region 980 belong to the unreached pack 970 and never appear.
- **Drackon Ridge.** Pack 714: sets 0 and 1 load together when flag 395 is clear (7 Drackonacks and 6 Giant Drackonacks in all). Pack 893: sets 1, 2 and 3 are the item-exchange herds and load one at a time by flags 394 and 395 (SPEC-0044): set 1 (11 Drackonacks, 7 Giants) with both clear, set 2 (5 Drackonacks, 4 Giants) with 394 set and 395 clear, set 3 (3 Giants) with both set; nothing when only 395 is set. Set 4 (3 Thieves and a Thug) loads when flag 494 is set and flags 47 and 495 are clear; set 7 (5 Brutes of row 172, 8 Grunts, 3 Archers) loads whenever flag 47 is set. Both tests are made once, by a thread that every load of the pack starts; flags 524 to 526 and item 70 decide only other sets and story steps (High).
- **Bandit Caves (pack 1083; High).** Set 0 (1 Bandit, 2 Thieves) always. Then exactly one of: set 1 with flags 19, 20 and 52 clear (3 Drackonacks, 3 Bandits, 6 Thieves); set 4 with flag 19 set and 20, 52 clear and set 3 with flag 20 set and 52 clear (both: 4 Drackonacks, 3 Bandits, 1 Thief, 3 Rogues and Darrick the Blade, who is a Rogue of row 153 at (-601.7, 21.7, 974.1), 2 Thugs); set 2 with flag 52 set (4 Drackonacks, 3 Bandits, 6 Thieves).
- **Brightvale.** Outskirts (pack 753): set 0 (3 Dumb Skeletons) loads in every state the module can reach; set 2 needs flag 427 set and 428 clear and no writer of 427 exists, so its 2 Mountain Crokabeks never appear (SPEC-0065). Coast (pack 772): set 1 (2 Bandits, 3 Thieves) loads unconditionally at the start.
- **Dungeon Ruins (pack 790; High).** Nothing is loaded at the start. The two sets share one place in memory and each replaces the other: set 1 (3 Fighters, all Archers, the Wizard, all Dumb Skeletons) at the way in and at the top of the way to the lower hall, set 0 (2 Fighters) in the lower hall. In both together: 5 Skeleton Fighters, 9 Skeleton Archers, 1 Skeleton Wizard and 4 Dumb Skeletons (plus the spirits of SPEC-0065).
- **Cogham Steppes (packs 809 and 822, SPEC-0041; High).** Pack 809 loads exactly one Giant Drackonack by the stage flags 54 to 58 (set 0 with flag 54 set and 55 to 58 clear, then flag 55, 56, 57, 58 in turn). Pack 822 loads one set from each of its groups by flags 55 to 58: Drackonacks are in set 2 (1, flag 56), set 5 (2, flag 55), set 6 (2, flag 56), set 12 (1, flag 58 with 531 clear or 532 set) and set 13 (1, flag 58 with 531 set and 532 clear). Pack 837 never loads any of its four sets.
- **Abandoned Mines (pack 864; SPEC-0044).** Set 0 with flag 58 set (10 Drackonacks, 2 Giants), set 1 with flag 58 clear (11 Drackonacks, 2 Giants, 10 Dark Ixi Archers). The miners' sets never load.
- **Crossroads (pack 880).** Set 0 (1 Brute, 3 Archers, 1 Magician, 1 Wizard) loads while flags 50 to 52 are clear (with flag 49 set or clear); set 4 (3 Dark Knights) loads when the hero enters the bridge trigger while flag 296 is clear: the townsfolk slot is emptied first, and when the hero leaves the trigger the knights are removed and the townsfolk set is loaded again (High).
- **Western Brightvale (pack 886; High).** By the stage flags 50 to 52: set 0 (2 Grunts, 1 Magician, 2 Warriors, 1 Wizard) with 50 to 52 clear and flag 251 set; set 5 (1 Brute, 2 Archers) with 50 to 52, 250 and 251 all clear; set 4 (1 Magician) with 250 set and 50 to 52, 251 clear; set 1 (1 Rogue, 2 Thugs) with flag 50 set and 51, 52 clear; set 2 (1 Bandit, 1 Rogue) with flag 51 set and 52 clear; nothing of these kinds once flag 52 is set.
- **Steppe Plateau (pack 1238; High).** Set 0 (3 Archers, 4 Warriors) with flag 50 clear. With flag 50 set: set 3 (7 Drackonacks, 2 spitter Flower Monsters; also 2 Mountain Crokabeks) plus one of set 1 (5 spitters; flags 567 set and 568 clear) or set 2 (5 spitters; otherwise).
- **Meridell Plains (pack 1230; High).** Stage sets: set 0 (2 Bandits, 2 Thieves, 3 Dumb Skeletons) with flags 18 to 20 and 52 clear; set 1 (3 Bandits, 2 Thieves, 3 Dumb Skeletons) with 52 set and 18 to 20 clear; set 2 (10 Grunts, 5 Archers, 3 Dumb Skeletons) with flag 18 set and 19, 20 clear; set 3 (3 Artillery, 12 Grunts, 2 Archers, 8 Warriors, 6 Wizards including the ghost Wizard) with flag 19 set and 20 clear. The Crokabek sets 4 and 5 are in SPEC-0065. After flag 20 is set none of these groups loads.
- **Meridell Outskirts (pack 1066; SPEC-0043).** The stage is the highest set flag of 16 to 20. Stage 18 loads set 1 (1 Artillery, 1 Grunt, 3 Archers); stage 19 loads set 2 (4 Artillery, 1 Brute, 1 Archer, 3 Magicians); the other stages load none of these kinds.
- **Meridell Castle Courtyard (pack 1056).** Set 6 (4 Grunts and 4 Archers) loads when flag 30 is set; the Crokabek sets are in SPEC-0065 (High).
- **Meridell Castle first floor (packs 1152, 1156, 1159, 1163).** Grunts of row 189 (5) in pack 1152 sets 1 and 2, and 1 Grunt of row 183 (pack 1156 set 0), 3 Grunts (set 1), pack 1159 sets 1 and 2 (3 Grunts) load when flag 30 or flag 31 is set (flag 30 set and 31 clear for pack 1156 set 0; flag 31 for set 1); pack 1163 set 2 (2 Warriors) when flag 11, 30 or 31 is set (SPEC-0045; High for the pairing of set numbers to regions).
- **Meridell Village (pack 1023, SPEC-0045; High).** In the flag-11 town without the Tattered Cloak on (on arrival, or after it is taken off), a 5 second wait comes first; if the cloak is still off, set 5 (1 Dark Knight) is loaded alone for a camera scene. It is removed at the end of the scene, and sets 4 (11 Brutes of row 170) and 3 (11 Wizards of row 216) then load at once, one after the other behind the black screen, so the Dark Knight is never there with them. Putting the cloak on also loads set 5 for its scene and then leaves both slots empty (SPEC-0045). Set 6 (4 Dark Knights, 13 Archers of row 190, 9 of row 195) loads when flag 10 is set and flag 11 clear. The 1023 sets 3 and 4 hold only these kinds and are the largest Minion group that can be present at once.
- **Black Keep Grounds (pack 986, SPEC-0042) and Market Town (pack 991; High).** Black Keep Grounds set 0 (10 Dark Knights, 4 Magicians, 13 Warriors) loads unless flag 86 is set. Market Town set 8 (11 Dark Knights, 8 Magicians) loads while flag 86 is clear; set 3 (flag 86 set) holds none of these kinds.
- **Packs 1098 and 1122 (unnamed areas).** Pack 1098 set 0 (6 Dark Knights, flag 30 set and 31 clear), set 1 (6 Dark Knights, flag 31 set) and set 9 (4 Warriors, flag 30 set and 31 clear); pack 1122 set 1 (1 Dark Knight, 2 Warriors) with flag 30 set and 31 clear. Pack 1122 also has the guardroom fight, three waves in one slot: entering its trigger with flag 320 clear (once per load of the pack) loads set 3 (3 Warriors); when every character of the wave is dead, 3 seconds pass, the slot is emptied and set 4 (3 Brutes) loads; the same again brings set 5 (2 Artillery); when those are dead, 3 seconds later flag 320 is set. Each wave is put into agro right after its load, except the third Brute, which wakes by the common rules (High).
- **Fyora's Palace (pack 1335, SPEC-0043; High).** The chooser picks one set: with flags 92 to 94 all clear the Minion regions are not loaded (the guest rooms use sets 3 to 7); with flag 93 set (94 clear) set 2 (1 Artillery, 1 Grunt, 1 Warrior); with flag 92 set (93, 94 clear) set 1 (14 Minions: 2 Grunts, 8 Archers, 4 Magicians) when flag 241 is set, else set 0 (13 Minions: 6 Grunts, 3 Archers, 4 Magicians); the bed scene and the flag-240 trigger can also load sets 0 and 1; with flag 94 set nothing. Pack 1344 (the palace's upper floor) loads its sets 0 to 2 together when any of flags 92 to 94 is set (3 sets, each 3 Grunts, 4 Archers, 2 Warriors).
- **Fyora's Library and Palace Gardens (packs 1327 and 1300).** Library set 4 (14 Minions: 3 Brutes, 5 Grunts, 4 Magicians, 2 Warriors) and Gardens sets 15 (9 Grunts, 7 Archers) and 16 (3 Brutes, 5 Magicians, 6 Warriors) load when flag 92 or 93 is set and flag 94 clear.
- **Arena, Bazaar, Money and Park districts (packs 1350, 1353, 1358, 1363; High).** Arena set 0 (9 Brutes, 4 Grunts, 6 Magicians, 2 Wizards) loads while flag 100 is clear; Bazaar set 0 (6 Artillery, 6 Brutes, 3 Warriors) while flag 104 is clear; Money set 0 (3 Brutes, 5 Archers, 3 Magicians, 3 Wizards) while flag 102 is clear; Park set 0 (6 Brutes, 12 Grunts, 12 Archers, 3 Wizards) while flag 106 is clear. Pack 1414 set 0 (2 Artillery, 2 Archers, 2 Warriors) while flag 102 is clear.
- **Coliseum (pack 1371; SPEC-0041).** Sets 6, 7 and 8 are the three waves of the trial. Each is loaded by its own gate into the same place, after the set before it has been thrown out; two are never there at once. They hold 6, 6 and 10 Minions, the last four being reserve Grunts (High).
- **Heroes Rest (pack 1382).** Sets 1 to 6 are the six trigger groups (4, 8, 4, 4, 4 and 6 records). Four of each set stand in the room; the other 4 of set 2 and 2 of set 6 are summon records, and one record of set 5 (row 207) has no name (High). Each loads when the hero enters its trigger area (no flag test). The slot is emptied before each load, so one group replaces the other, and entering the area of the group that was loaded last does nothing (High). Set 7 (18 Minions) is loaded by a thread that starts when the platform has reached the bottom, with the keep flag clear (High).
- **Park Shrine (pack 1398; SPEC-0043).** Region 1399 (2 Drackonacks, 3 Giant Drackonacks, undamageable) loads while flag 720 is clear; region 1402 (3 Warriors) loads when flag 720 is set and flag 721 is clear.
- **Shadowglen (packs 1184, 1220, 1225; High, SPEC-0042).** The woods story set s is 0 (flags 82 to 84 clear), 1 (82 set), 2 (83 set) or 3 (84 set). Each of the five woods triggers loads one region, replacing the previous one: set 0 gives sets 0, 1, 3, 4 and 5 (3 spitters and a Plant Gunner; 8 spitters, a Poison Flower Monster, a Gunner and a Spore Monster; 10 spitters, 2 melee, a Poison Flower Monster and the Plant Monster; 6 spitters and 4 melee; 5 spitters, 1 melee and a Spore Monster), set 1 gives sets 9 to 13, set 2 gives sets 17 to 21 (including the Minion group of set 19: 7 Grunts and 3 Wizards) and set 3 gives sets 23, 24, 26, 27 and 28; while the Growth Pod quest is active (flag 512 set, 513 clear) the trigger values 1, 5, 13, 21, 24 and 28 load the next set instead. The area also loads one ambient set at the start (sets 7 or 8 in story set 0, sets 15 or 16 in story set 1; 5 or 7 spitters and a Spore Monster). Pack 1220 (Shadowglen Burrows) loads one of sets 0 to 3 by flags 81 to 84: 1, 1, 15 and 15 melee Flower Monsters. Pack 1225 (Shadowglen Woods transition) loads one of its sets 0 to 3: 2, 4, 2 and 2 melee Flower Monsters. Only one woods set (the last trigger's) and one ambient set are present at a time. The Tentacle region of story set 2 is in SPEC-0065.
- **Ellis Family Farm (pack 909; High for the flags, SPEC-0045).** Set 0 (5 spitter Flower Monsters) with flags 2 to 6 and 110 clear; set 1 (3 spitters) with flag 110 set and 2 to 6 clear; set 3 (the farm raid: 1 Brute, 6 Grunts, 3 Archers, 1 Wizard) with flag 4 set and 5, 6 clear.
- **Arena (pack 1176, SPEC-0041).** The five-round fighters are loaded one at a time by the rank flags 381 to 384: round 0 a Rogue, round 1 a Henchman, round 2 a Sludgy, round 3 a Skeleton Fighter, round 4 a Werelupe Elite.
- **Haunted Tombs (pack 1074).** One Skeleton Wizard per set: set 0 when flag 482 is set or 481 is clear, set 1 when 481 is set and 482 clear.

**Never loaded (High).** Root Cellar region 949 (4 Grunts, 1 Wizard): pack 947's script names only its set 0. Pack 837's four sets (Ixi Spearmen, SPEC-0065). Pack 753's set 2. Records of the packs listed as unreached in SPEC-0006 and region 980. A port must not place these.

**Not settled here.** The Coliseum round order beyond its flag tests was not followed further.

## Minion Corps A: rank and file

Four kinds make up the rank and file of the Darkest Faerie's minions: the Minion Grunt (monster type 80, variants 0 to 6, rows 183 to 189), the Minion Archer (type 80, variants 7 to 13, rows 190 to 196), the Minion Brute (type 78, variants 0 to 5, rows 169 to 174) and the Minion Warrior (type 82, variants 0 to 6, rows 204 to 210). All are class-17 common enemies and follow SPEC-0038 exactly (think loop, pre-step, attack choosers, sequencer, attack manager). Within a kind the variant changes the element (target type T), the status the hero suffers and a few timers, never the hit points or the clips. The Warrior built by the Darkest Faerie's bolt (row 204, key 2864) is specified in SPEC-0054; this section gives its field behaviour and the deltas of rows 205 to 210. Confidence: High for the row values, clips, attack arithmetic and the hidden rule; High for the start-state behaviours, weapon contact and the grab-and-throw of the Brute. All times are ticks (60 per second); "s" is the tick on which the sequencer requests the strike clip (the choice was one tick earlier), and every clip of these kinds has speed byte 2 (0.25 keys per tick at play rate 1.0, so a one-shot clip of F keys passes its 0.99 gate 4(F - 1) + 1 ticks after the request, and one tick earlier from 25 keys on).

### Shared rules for the four minion kinds

#### What they have in common

- **Invisible kinds.** Every row of the four kinds has Display in default 0. This single field decides how they behave in the field (next heading): they are not drawn, not hittable and not auto-targetable while they stand in their default state, they use state 21 instead of state 2 when they notice the hero, and they decloak with animation 82.
- **Weights in the attack manager** (SPEC-0038 Behavior 45): Grunt 8, Archer 8, Brute 12, Warrior 12. With the starting gear (capacity 0) only the first listed attacker of any group may start an attack; every other enemy that would start one waits in line (outer 12) unless its approach routine is 3 (the Archer never waits).
- **Rows differ by element only** within a kind, with the named exceptions in each kind's table. The hero status each element applies: T 1 fire (status 7), T 2 poison (2), T 3 confusion (6), T 4 stun (0), T 5 slow (3), T 6 curse (1), T 7 none (Warrior row 210 only; the Warrior rows 204 to 210 carry no status on any slot, so the Warrior's hit applies none whatever T is); the status roll is int[0, 100] strictly below the row chance (SPEC-0038 Behavior 13, Strike test), so a chance of 50 succeeds on 50 of 101 draws and 100 on 100 of 101; for missiles the compare includes the threshold (SPEC-0029 Behavior 9).
- **Hurt shapes** (body capsules of the model, SPEC-0040 Behavior 12A): Grunt and Archer: bone 0 length 2.95 radius 1.0 plus eleven small limb capsules (radius 0.15 to 0.51); Brute: seven capsules of length 2.25 with radii 2.62, 2.58, 1.56, 0.75, 1.1, 0.75, 1.1; Warrior: bone 0 length 1.02 radius 0.64 and bone 4 length 1.8 radius 1.01. Row radius and height are used only for the chase stop and spacing. High, for every kind of this spec and of SPEC-0065: the lengths, radii and base points are stored with the model's bones and are used as stored; the size selector of a larger variant spreads the bones apart but never scales a capsule. Each capsule follows its bone's posed frame of the current tick (SPEC-0036, Hurt shapes).
- **Drops.** The death hook pays the placement's drop ordinal (record offset 0xB0; -1 on 123 of 155 Grunt, 76 of 153 Archer, 39 of 58 Brute and 50 of 89 Warrior records in play) with the rules of SPEC-0038 Behavior 34; none of the four rows steals, so carried Neopoints are always 0.
- **Death.** Death hook, then base state 16 and the death clip once (id 58); the disappear countdown starts when the clip reaches progress 0.95 and the corpse is gone when it passes below 0 (Grunt and Archer timer 1, Warrior 4, Brute 6). Death clips: Grunt and Archer clip 30 (10 keys, gate s+37, 0.95 at s+36), Brute clip 11 (61 keys, gate s+240, 0.95 at s+231), Warrior clip 17 (27 keys, gate s+104, 0.95 at s+100). A Grunt or Archer is a can-fly-1 flyer, which the death hook grounds, so it plays 58 (not 153) and sinks like a ground corpse (SPEC-0038 Behavior 36).

#### The hidden rule: how an invisible kind lives in the field

An enemy of these rows is **hidden** (SPEC-0029 Behavior 2b, hidden test) whenever its class state equals the default-state word of its spawn record, or its class state is 21 and animation 82 is not the current animation. Unless the active hero wears the Tattered Cloak (item 126, SPEC-0021) or a level script has run the invisibility-off command on it, a hidden enemy:

1. is **not drawn** (the draw routine skips hidden characters), so the player cannot see it;
2. is **not hittable**: hero swings, hero shots and power attacks pass through it, so a hit cannot wake it and cannot be doubled;
3. is **not auto-targetable** and does not occupy a navmesh triangle for the navmesh pick of other characters.

It is still simulated and it still notices the hero. It stops being hidden when it leaves its default state or state 21 (to state 19, 2, 23, 10, 3 and so on) or when animation 82 starts. Examples with a default-state word of 5: while it wanders in state 5 it is hidden; in state 23 (the 81 clip, below) it is visible; in state 21 it is hidden until animation 82 plays and visible from then on.

With the Tattered Cloak worn by the active hero the whole rule is off for that hero: the enemies are drawn and hittable in every state. The cloak also affects noticing: a hero wearing it is not noticed when the sight line is blocked, and every clear-sight chance is halved (SPEC-0038 Behavior 3). Scripted encounters in Illusen's Glade, Western Brightvale, the Treasury and a few other places run the invisibility-off command together with the agro command on named entities; those enemies are not hidden from then on and enter state 2 (the search animation, then agro) instead of state 21 when the invisibility-off command comes first (pack 1122 gives it second: state 21).

#### Where they stand: default states and counts

Counts are placements the player can meet (confirmed or plausibly loaded), without the CUT blocks; summon-reserved records are listed separately because they are created by a summoner and start in agro by the summon rules (SPEC-0029 Behavior 31).

| Kind | State 0 | State 5 (wander) | State 6 (patrol) | State 7 (sentry) | State 8 (hide, emerge) | Summon-reserved (key) |
|---|---|---|---|---|---|---|
| Grunt | 4 | 50 | 0 | 17 | 28 | 56 (key 2844) |
| Archer | 0 | 61 | 0 | 33 | 53 | 6 (2807) |
| Brute | 0 | 6 | 2 | 11 | 39 | 0 |
| Warrior | 1 | 27 | 6 | 21 | 22 | 12 (2864) |

Main places (default state counts): Grunt: Fyora's Palace (5: 11, 8: 6), Meridell Castle first floor, Meridell Plains (8: 5, 5: 4), Heroes Rest (7: 10), Fyora's Palace Gardens (5: 9), Drackon Ridge, Fyora's Library (8: 5), Farm Road (8: 4). Archer: Fyora's Palace (5: 12, 8: 7, 7: 4), Meridell Village (5: 18, 8: 4), Bogshot Swamp (8: 14), Heroes Rest (7: 13), Park District (8: 10), Treasury (7: 8), Fyora's Palace Gardens (5: 7). Brute: Meridell Village (8: 11), Arena District (8: 9), Bazaar District (8: 6), Park District (8: 4, 7: 2), Coliseum regions (8: 5), Drackon Ridge (5: 2, 7: 3), Fyora's Library (6: 2). Warrior: Illusen's Glade (6: 5, 5: 2), Black Keep Grounds (8: 7, 7: 5, 5: 1), Heroes Rest (7: 9), Meridell Plains (8: 3, 5: 4, 6: 1), Fyora's Palace and Gardens (5: 12), Coliseum regions (8: 4). Alarm group byte (record offset 0xB7): 255 (none) on 141 of 155 Grunt, 85 of 153 Archer, 31 of 58 Brute and 69 of 89 Warrior records; the rest use groups 1 to 10. Resources that no level can load hold further records of these kinds and are not counted: 949, 980 (the copy of the Illusen's Glade resource 966 that belongs to the unreached pack 970), 1349 and the test and shrine blocks (High).

#### Spawn record values that drive the field states

All are in the character's spawn record (SPEC-0006, kind 3). Words read as floats or integers depending on the state:

| State | Record values | Meaning |
|---|---|---|
| 5 | float at +0xBC (R); integers at +0xC0 and +0xC4 (pause range, ticks); integer at +0xC8 (pause percent) | Wander square side R. Pause range and chance below |
| 6 | s32 at +0xB8 (path index; the path is a run of entry records of the pack); integer at +0xBC (0 loop, nonzero back and forth); integers +0xC4, +0xC8 (pause range at each point, either order); +0xCC (percent), +0xD0, +0xD4 (random-stop range while walking) | Patrol of an entry range (SPEC-0038 Behavior 49) |
| 7 | integer at +0xC4 (0 or 1) | 0: fidget at home; 1: keep facing the placed direction |
| 8 | float at +0xC0 (emerge distance); integer +0xC8 (emerge selector, always 0 here); +0xC4 (cue word: 0 adds the sound sting to an alarm wake) | Wake rule of SPEC-0038 Behavior 40 |
| any | byte +0xB7 (alarm group), word +0xAC (key) | Alarm broadcast; summon key |

Values on disc (Grunt / Archer / Brute / Warrior). State 5 wander side R: 0 on 17 / 20 / 1 / 6 records; 10 on 9 / 7 / 3 / 6, every one with a pause of 90 to 150 ticks at 50 percent; 50 on 13 / 7 / 2 / 3 (no pause except one Warrior, 60 to 300 ticks at 25 percent); 15 on 16 Archers (no pause); and singles or small groups of 16, 20, 30, 32, 40, 60, 100 and 200, a few with a pause (Archer R = 30: three records at 60 to 120 ticks at 25 percent; Grunt R = 40: one at 120 to 480 at 25; Warrior: R = 16 at 0 to 60 at 50, R = 30 at 120 to 240 at 25, R = 40 on two records, 60 to 300 and 60 to 480 at 25). State 8 emerge distance (records): Grunt 10 (3), 15 (6), 16 (4), 20 (2), 25 (3), 30 (3), 40 (4), 200 (3); Archer 0 (9, woken only by the alarm group), 1 (2), 10 (9), 12 (2), 15 (4), 16 (1), 20 (10), 25 (4), 30 (5), 40 (7); Brute 0 (14, alarm only), 10 (5), 15 (3), 40 (5), 45 (1), 100 (11); Warrior 0 (3), 1 (1), 10 (3), 15 (5), 20 (5), 40 (5). State 6 patrols (no pause at the points except one record): Warrior path index 4 (ping-pong on 4 records, loop on 1) and one record on path index 8 (ping-pong, pause 120 to 480 at each point); Brute path indices 3 and 4 (one record each, loop). State 7: +0xC4 is 0 on every Grunt, Archer and Brute record and 1 on one Warrior.

#### State 5: wander (the pre-step notice check runs every tick)

The wander rules (goal square of side R about home, R below 0.1 meaning a random triangle centroid of the navmesh, pause rolls, fidget 3) are the common ones in "Shared field behaviour" at the top of this spec. The record values are in the table above.

#### State 6: patrol

The patrol rules (path group named by +0xB8, loop or ping-pong by +0xBC, point pauses, random stops) are the common ones in "Shared field behaviour" at the top of this spec.

#### State 7: sentry

The sentry rules (walk home, look first, stand and fidget, or hold the placed facing when +0xC4 is nonzero) are the common ones in "Shared field behaviour" at the top of this spec. Every record in play has +0xC4 = 0 except one Warrior.

#### State 8: hidden at home and the wake

The enemy stands at home playing the hide pick (id 9, which none of the four tables has, so clip 0 plays) or walks home (gait 0) when more than 0.35 away; the hidden rule applies because the class state equals the default word 8. The wake rule is SPEC-0038 Behavior 40: sub-state 0 tests the horizontal distance against the record's emerge distance times F1 of the hero's action state (0.7 standing, so 40.0 wakes at 28.0; 0.75 slow walking; 1.5 walking, states 3 and 9; 1.75 running, states 4, 6 and 10; 0.5 in states 21, 22 and 41; 0.3 in state 23; 1.0 in any other state); a distance of 0 never wakes it. Sub-state 1 (the next tick) requests the emerge animation (id 165 for the flyer kinds, id 10 for Brute and Warrior) and sets sub-state 2; sub-state 2 goes to agro when the clip passes its gate. The enemy is hidden and untouchable for the whole emerge clip because state 8 equals the default word. An alarm broadcast of the enemy's group in state 8 asks for id 10 only: a Brute or Warrior plays its emerge clip and then enters agro; a Grunt or Archer, whose table has no id 10, enters agro at once with no emerge clip. Entering agro runs the setter (SPEC-0038 Behavior 5): outer sub-state 0, hold 0, recovery 0, all cooldowns 0.

#### Start of life, and returning to the default state

The think loop starts as follows (SPEC-0038 Behavior 1): default word 8 starts state 8 directly; any other word runs the setter with 0. For these kinds the setter's default case gives state 23 when the default word is nonzero (Display in default is 0), and state 0 when it is 0. State 23 plays animation 81 through its gate (Grunt and Archer clip 31, 18 keys, gate 69; Brute clip 29, 24 keys, gate 93; Warrior clip 18, 20 keys, gate 77) and then runs the setter with the default word, giving state 5, 6 or 7 (or 8 for a word of 8). State 23 is not a hidden state, so a freshly bound enemy is visible and hittable while it plays 81 (a hit then wakes it into agro with the doubled damage), and vanishes when 81 ends. The same route is the way home: every exit from agro (leash, search give-up, victory pose) runs the setter with 0 and passes through state 23, then the default state, where a wanderer or sentry walks back to its home point and a hide-in-place enemy (state 8) walks home hidden. Default word 0 enemies sit in state 0 (hidden, idle) and never move on their own.

#### Noticing the hero and decloaking (states 5, 6, 7 and the alarm group)

In states 5, 6 and 7 the pre-step runs the notice check every tick (it can pass only on the one tick of each cycle on which the awareness countdown is 0: every awareness timer + 2 ticks) and a pass calls the setter with 2. Because Display in default is 0, that setter gives state 21 and does not record the hero's position or draw a search countdown: state 21 keeps the values it already holds (last-seen point (0, 0, 0), countdown -1 at creation). State 21 (flyers use the ids in brackets) then runs each tick, in this order:

1. If neither animation 82 nor animation 17 (148) is current, request animation 16 (147). A request of the id that already plays changes nothing.
2. Aim at the stored point with the row's aim turn weight (row 0x84, or 0x88 for flyers).
3. Run the notice check again (a new pair of rolls on the same tick; the awareness countdown is still 0). If it passes, or animation 82 is current: if 82 is not current and the table has it, request 82 and stay; if 82 is current, wait until it passes its 0.99 gate and then call the setter with 19 (agro); if the table has no 82 go to agro at once.
4. If the check failed and 82 is not current: the stored countdown goes down by 1; at or below 0 (always, on the first tick) the enemy requests animation 17 (148) and, when that clip finishes, calls the setter with 0 (state 23, then the default state). The notice check is repeated every tick meanwhile, so a pass during the 17 clip still leads to 82.

So a noticed minion decloaks on the same tick with probability p (the chance of passing the notice check once, given in each kind's section; about 0.66 for a Grunt at 10 units, 0.5 for a Brute, 0.76 for a Warrior at 8). Otherwise the look clip (16) starts and the enemy is committed to animation 17 (172 ticks for the Grunt, 69 for the Warrior, 256 for the Brute) unless a later awareness cycle (62, 62 or 32 ticks apart) passes the check, which restarts the chain with clip 82. If none passes before 17 ends, the enemy runs the setter with 0 and goes back to its default state. The 82 clip: Grunt and Archer clip 32 (17 keys, gate 65, the model rises 9.0 units per second), Brute clip 24 (20 keys, gate 77), Warrior clip 5 (20 keys, gate 77). The enemy is hittable from the first tick of 82 (it is no longer hidden) and a hit then sends it to agro with doubled damage. Agro starts at the gate tick A; the agro machine first runs on A + 1 (outer sub-state 0 sets the archetype), the first attack choice is possible on A + 2.

Notice values per kind are in each table below. The chance is the interpolation of SPEC-0038 Behavior 3: the near-edge chance at the minimum range and the far-edge chance at the maximum range, both scaled by F1 of the hero's action state for the band edges only; a hero closer than the near edge is noticed with no roll B.

Alarm groups (SPEC-0038 Behavior 3): the first member of a group to enter agro broadcasts; every other member in state 0, 3, 5, 6, 7 or 14 goes, at its next alarm check (0 to 46 ticks later), to state 2 (so state 21 for these kinds) and plays 18 (149), which the step 1 request replaces on the next tick. Such a member does not go to agro by itself: it must pass the notice check on its own, within its own notice band, or it plays 16, then 17 and returns to its default state. A member in state 8 is woken whatever its distance from the hero: a Brute or Warrior plays emerge clip 10 and then enters agro, a Grunt or Archer (no id 10) enters agro on that tick. The group is by byte value and spans every enemy of the area that has that byte, whatever its kind.

Notice gate between groups (SPEC-0038 Behavior 3, step 1): a hidden minion cannot notice the hero at all while another Display-in-default-0 enemy that is in agro or state 2 belongs to a different alarm group, both group bytes being other than 255. Two groups of the same area therefore do not fight the hero at once; a minion with group 255 is never blocked and never blocks.

#### Losing the hero

Agro exits to the default state (setter 0, then state 23) by: the leash (no route to the hero for 181 consecutive ticks while the walk waypoint is at least 15.0 from the hero, SPEC-0038 Behavior 23); the lost-sight search (outer sub-state 9: the sight line is blocked, the enemy walks to the search point, which is the last-seen point, for approach 3 and 4 rows moved back toward itself (SPEC-0038 Behavior 44, outer 9), and gives up after the search counter passes 120); the victory pose after a killing blow (73, 163 for flyers, then the default). There is no distance give-up and no leash on distance alone: a minion with a route follows the hero indefinitely. The Archer's sense flag "always has line of sight" does not stop the sight-line search; it only widens its notice test.

#### Altador exterior waves

The 11 Brute, Warrior and Grunt records of the Altador exterior wave regions (loaded by the legend-gate sequence, SPEC-0041) are ordinary state-8 minions: hidden, woken by the emerge distance or their alarm group, no script call hands them to agro, so a wave is fought with the same decloaking as the field. The wave controller counts a wave won when the six placed characters, numbers 0 to 5 of the set, are dead; Grunts thrown in by the fire Wizard of wave 3 are not counted (High).

#### Hero actions against the shared model

| Hero action | Result |
|---|---|
| Walks within range of a hidden minion | Notice rolls once per awareness cycle; on a pass the look-then-82 sequence of state 21 starts; nothing is visible until 82 plays |
| Swings or shoots at the spot of a hidden minion | Passes through; no wake, no damage, no doubling |
| Hits it while 82 or 81 plays, or in agro | It is hit: damage doubled if it was not in agro, agro at once, hit reaction |
| Wears the Tattered Cloak | Minions are drawn and hittable in every state; the hero is almost never noticed through a blocked sight line and is noticed at half the chance otherwise |
| Stands still within the wake distance of a state-8 minion | The emerge distance is scaled by 0.7 for a hero in action state 1 (40.0 wakes at 28.0), 0.75 slow walking, 1.5 walking, 1.75 running (0.5 in action states 21, 22 and 41, 0.3 in 23, 1.0 in the rest) |
| Fights one member of an alarm group | Within 46 ticks (each member's next group check) state 8 members wake into agro (Brutes and Warriors through their emerge clip, Grunts and Archers at once); wandering, patrolling and sentry members go to state 21 and decloak only if their own notice check passes |

#### What a port most likely gets wrong, shared by the four kinds

1. Drawing them. They are invisible in states 5, 6, 7, 8, 0 and in state 21 until 82 plays; the player sees a minion only after it decloaks (or with the cloak). The first thing the player sees is clip 82.
2. Letting a hit or a Mote wake a hidden minion. It cannot be hit; only noticing or an alarm wakes it.
3. Sending a noticed minion straight to agro. There is always state 21 and clip 82 first (65 to 77 ticks of vulnerable emerge) unless the script ran the invisibility-off command, and a false start (clip 16, then 17, then back to the default state) happens when the second notice roll fails.
4. Treating state 5 as a standing idle. It walks goal to goal over a square of side R about home (or the whole navmesh when R is 0), resting only when the pause percent says so.
5. Waking state-8 minions on a timer or notice roll. They use only the emerge distance and the alarm group; an emerge distance of 0 means the alarm group is the only trigger.
6. Returning at once to the default state. Every exit passes through state 23 and clip 81 (visible, hittable), then the default state.

### Minion Grunt (rows 183 to 189)

#### Identity and tunables

| Item | Value |
|---|---|
| Records | Monster type 80, variants 0 to 6 (rows 183 to 189), name "Minion Grunt"; one clip table shared by 171 of the 180 records (the other nine are the four Illusen's Glade records described under Edge cases and five in the unreached test block). 93 placements of row 183 on disc (64 of them summon-reserved, key 2844; 56 in play, see Edge cases), 17 of row 184, 14 of 185, 11 of 186, 15 of 187, 22 of 188 and 8 of 189 |
| Class and approach | Class 17; approach routine 1 (rush); Can fly 1 (flies while the retarget countdown is at most 0, which it always is: its hit reaction never grounds it) |
| Hit points, body | 50; radius 2.0, height 2.0, weight 5.5; attack-manager weight 8; hostile; Display in default 0 |
| Flight | Row speeds idle 3.0, agro 7.0 (6 and 14 units per second on top of the clip's own root travel, SPEC-0040 Behavior 14D item 7); max fly height 10.0; wait-in-line radius 25 |
| Notice | View cosine 0.5, awareness 90, timer 60 (cycle 62 ticks), near range 0, far range 20, chance 98 at the near end and 50 at the far end, no always-has-line-of-sight; search timer 60 to 240 (unused: state 21 does not draw it) |
| Turn | Aim turn weight in the hold sub-states 1.0 (ground) and 0.8 (flying) |
| Agro bands | Rush band 8.0 to 15.0 (hold between them), desired distance 8 + 7 f for f from 0.20 to 0.80 (9.4 to 13.6), redrawn after every normal attack choice |
| Recovery after an attack | int[15, 60] ticks |
| Missile defence | Hold 120; dodge chance 10 (9 of 100); block 0 |
| Melee defence | Block 0, 0, 0 (quick, normal, heavy); dodge 50, 10, 0 (49, 9 and 0 of 100); defence timer after a defence int[120, 300] |
| Other | Blocking Angle 0 (never guards), Damage Reduction 0, no steal, no map search, knockback 0 on both slots, no projectiles |

Attack slots (slots 0 and 3 are unused, type 0xFFFF; both used slots are melee and both carry trigger special 1 = usable only while airborne, which is always true):

| Slot | Distance band (strict) | Chance | Facing arc (dot above) | Melee range | Delay after the choice | Damage | Flags | Counter |
|---|---|---|---|---|---|---|---|---|
| 1 | 0 to 15 | 50 | 0.966 | 5.0 | int[180, 300] (row 183), int[120, 240] (others) | 25 | blockable | trigger 2 (after a dodge), chance 25 |
| 2 | 1 to 20 | 40 | 0.966 | 5.0 | int[180, 360] (row 183), int[120, 240] (others) | 50 | unblockable (flag 0x1) | trigger 6 (own hit reaction), chance 5 (row 183) or 10 (rows 184 to 189) |

Wind-up and strike speed words: slot 1 1.3 (wind-up and strike), recovery 1.0; slot 2 all 1.0. Both slots have orient flag 1 on rows 183 to 188 (the Grunt aims at the hero with weight 1.0 in sequencer states 1 to 3); on row 189 slot 2 has orient flag 0. Weapon volumes (finite cylinders): weapon 1 radius 3.0 height 1.0, weapon 2 radius 3.0 height 1.0, weapon 3 radius 4.0 height 2.0, weapons 4 and 5 radius 3.0 height 1.0.

Differences between rows (everything not listed is identical to row 183):

| Row | T | Hero status on a hit (id, chance 50 on both slots) | Slot 1 duration | Slot 2 duration | Other |
|---|---|---|---|---|---|
| 183 | 1 | 7 fire | 30 to 60 s | 5 to 10 s | delays 180 to 300 and 180 to 360, slot 2 counter chance 5; one of the Darkest Faerie's three Grunts (entity 6; the others are rows 187 and 188, SPEC-0054) and the Minion Wizard summons use this row |
| 184 | 2 | 2 poison | 30 to 60 s | 5 to 10 s | delays 120 to 240 on both slots |
| 185 | 3 | 6 confusion | 30 to 60 s | 5 to 10 s | |
| 186 | 4 | 0 stun | 6 to 8 s | 6 to 8 s | |
| 187 | 5 | 3 slow | 30 to 60 s | 5 to 10 s | |
| 188 | 6 | 1 curse | 30 to 60 s | 5 to 10 s | |
| 189 | 6 | 0 stun | 30 to 60 s | 5 to 10 s | slot 2 band 0 to 30, range 8.0, delay int[0, 120], orient flag 0 (no aiming during that swing), counter trigger 5 (the sequencer is in its blocked state and L1 is held) at chance 75 |

(Status durations are trunc(int[lo, hi] / 60) seconds; the roll is int[0, 100] strictly below 50.)

#### Animation ids and clips (shared by all rows)

| Id | Use | Clip |
|---|---|---|
| 0, 97 | idle pick | clip 0 (10 keys, loops); no fidgets (ids 115 to 119 absent) |
| 1, 141 | agro idle pick | clip 4 (21 keys, loops) |
| 98, 99, 100 | flyer wander, patrol, named-target walk | clip 20 (12 keys, loops, root travel 8.68 units per second) |
| 101 | rush forward (flying) | clip 2 (10 keys, loops, no root travel; the speed is the row's 14 per second) |
| 102 | rush back-step (flying) | clip 3 (10 keys, loops, root travel -11.02 per second, plus the row's 14 backward) |
| 155 | rush hold (flying) | clip 4 (21 keys, loops) |
| 39 / 44 | slot 1 / slot 2 strike (B) | clip 10 (12 keys, one-shot, weapon bit 0x1 on keys 5 to 8) / clip 12 (13 keys, one-shot, bits 0x3 on keys 8 to 10) |
| 41 / 46 | blocked (D) | clip 9 (7 keys, gate s+25) / clip 11 (7 keys) |
| 33, 37, 38, 40, 42, 43, 45, 47 | wind-ups, follow-throughs, recoveries of slots 1 and 2 | none: skipped in the same tick (ids 34 to 36 and 49 have clips, but they belong to the unused slots 0 and 3 and are never requested) |
| 138, 139 | missile dodge (flying) | clip 18 (10 keys, one-shot, sideways 17.1 per second), gate s+37 |
| 140 | melee dodge (flying) | clip 17 (10 keys, one-shot, backward 21.9 per second), gate s+37 |
| 152 | hit reaction kind 6 (flying) | clip 19 (10 keys), gate s+37 |
| 58 | death | clip 30 (10 keys), gate s+37 |
| 16 (147), 17 (148), 18 (149) | look, lose interest, search (ground / flyer) | clip 21 (75 keys, gate s+295), clip 27 (44 keys, gate s+172), clip 1 (18 keys, gate s+69) |
| 81, 82, 165 | disappear, appear, flyer emerge | clip 31 (18 keys, gate s+69), clip 32 (17 keys, gate s+65), clip 32 |
| 73 (163) | victory pose | clip 15 (37 keys, gate s+144) |

#### Per-tick order, start and wake

The shared field model above gives the start (state 23 or state 8, wander, sentry, hidden, decloak). The Grunt's own numbers: a hidden Grunt in state 5 notices a standing hero (F1 0.7, far edge 14.0) at distance d with probability per cycle p = 0.9 x (chance - 1) / 100 where chance = 98 - 2.4 d (halved if the hero is outside the 60 degree half-cone), for example p = 0.66 at 10 units and p = 0.58 at 14; it then decloaks with clip 82 (gate 65) and enters agro 65 ticks after the request. A state-8 Grunt uses clip 165 (gate 65) the same way. In agro (SPEC-0038 Behavior 44) each tick runs: recovery countdown, missile defence, melee defence, lost-sight test, normal choice, counter choice, outer switch, leash. The outer switch starts at outer 0 (set-up), then outer 1 (rush).

#### State table (agro)

| State | Action id and clip | Keys | Gate / exits |
|---|---|---|---|
| Set-up (outer 0) | agro idle pick 141 while flying, else 1 (both are clip 4) | 21, loops | one tick, then outer 1 inner 1 |
| Rush hold (inner 1) | 155 -> clip 4 | 21, loops | d < 8.0 gives back off; d > 15.0 gives approach |
| Approach (inner 0) | 101 -> clip 2 | 10, loops | row speed 14 per second (0.2333 per tick); gait 2 (same clip) when d > 30; ends when d < desired |
| Back off (inner 2) | 102 -> clip 3 | 10, loops | about 25.0 per second backward (0.417 per tick) toward the point 17.0 from the hero; ends when d > desired |
| Slot 1 swing (outer 2; not the nine older-layout records, see Illusen's Glade Grunts under Edge cases) | 39 -> clip 10, speed 1.3 in states 1 and 2 | 12 | window s+16 to s+27; one hit at most, on the first tick the weapon touches the hero: s+25 for a hero straight in front, from any start distance up to 5.0, with the Grunt 1.5 to 3.0 above the hero's feet (its rest height over flat ground is 2.0; s+24 at 1.0 above, s+26 when level). After a hit on s+25: gate s+37, end path s+38. No contact: gate s+35, end path s+36. |
| Slot 2 swing | 44 -> clip 12 | 13 | window s+32 to s+43; one hit at most; earliest touch of a level hero s+36 (s+32 to s+35 reach only a hero high in the volume); a hero straight in front where the approach stops is first touched on s+38; gate s+49; end path s+50 |
| Blocked slot 1 (state 4) | 41 -> clip 9 | 7 | strike blocked on its contact tick b (s+25 for a hero in front; s+16 at the earliest): state 4 on b+1, gate b+26, end path about b+27 |
| Melee dodge (outer 5) | 140 -> clip 17 | 10 | gate s+37, then the defence exit |
| Missile dodge (outer 6) | 138 or 139 -> clip 18 | 10 | gate s+37, then the defence exit |
| Hit reaction kind 6 (outer 10) | 152 -> clip 19 | 10 | gate s+37, then outer 0 |
| Wait in line (outer 12) | 98 -> clip 20 | 12 | walks to a stand-off point (SPEC-0038 Behavior 45) |
| Victory pose (state 10) | 163 -> clip 15 | 37 | gate s+144, then the default state |
| Dead | 58 -> clip 30 | 10 | plays once; corpse removal as in the shared section |

#### Attack chooser

Each tick before the outer switch, while the hero is attackable and the recovery countdown is below 1 and the outer sub-state is 1, 3, 4 or 11: slot 2 first (cooldown below 1, 1 < d < 20, facing above 0.966, roll int[1, 100] below 40, a route exists or d < 10), then slot 1 (0 < d < 15, roll below 50, same route rule). Chance of a start in a tick with both eligible (d from 1 to 15): 1 - 0.61 x 0.51 = 69 percent; from 15 to 20: 39 percent (slot 2 only); inside 15 with slot 2 on cooldown: 49 percent. The sequencer starts in state 0; for a melee slot with d above 5.0 it flies toward the hero (gait 0, 14 units per second, the step dropped within 3.175 of the hero) until d is 5.0 or less, then state 1 on the next tick. With the wind-up missing, state 1 requests the strike clip B and enters state 2 in the same tick. After the choice the slot cooldown is drawn; at the end path it is drawn again and the recovery countdown int[15, 60] starts.

#### Movement

Rush archetype with the flyer gait set: approach at 14 per second while d is above the desired distance (hold 8 to 15), back off at 25 per second when d is below 8. Height: each tick the Grunt moves its height by at most 0.1 toward the hero's y + min(10.0, 0.2 x d), and at least 2.0 above the ground under the goal; during the sequencer states 7 to 9 and 12 (unused here) the target is the hero's y + 2.0. A route is needed for the approach archetype; with no route the leash of the shared rules applies. A Grunt in agro is never a ground walker.

Movement table (rows 183 to 189, all the same clips; row flying velocity 3 idle and 7 agro, so the row term is 6 per second outside agro and 14 in agro; Can Fly 1; radius 2.0; flying turn 0.8):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, walk home, wait in line | root + row | 98 (12) | 0.245 | 14.68 (8.68 + 6) | steer | arrival 0.5, notice |
| Approach (inner 0) | row only | 101: no root | 0.233 | 14.0 | steer | d below the drawn desired 9.4 to 13.6 |
| Hold (inner 1), 8 to 15 | none | 155 | 0 | 0 | aim 0.8 | d below 8 or above 15 |
| Back off (inner 2), below 8 | root + row, facing away from the point steered to | 102 (10) | 0.417 backward | 25.02 (11.02 + 14) | steer, back gait | d above desired |
| Charge | none: slot 0 has the unused type, so its leftover charge words (kind 2, distances 40 to 50 on row 183, 15 to 45 on the others) are never read and the Grunt never charges | | | | | |
| Hit (reaction kind 6) | root | 152 (10) | | back 15.02 over 40 ticks, away from the attacker | snap to attacker | gate, outer 0 |
| Dodge 138 / 139, 140 | root | (10) each | | side 11.36 over 40 ticks; back 13.63 over 40 | | gate |
| Confused (outer 11) | root + row | 69 (30, loops) | 0.279 | 16.75 (2.75 + 14); after a back-off clip 0, 14.0 backward | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root, falls | 58 (10), then grounded by the death hook | | back 11.82 over 40 ticks | facing kept | disappear timer 1 tick: no held slide |

Height: Can Fly 1 rule (shared section): the goal is the hero's height + min(10, 0.2 d), at least 2.0 above the ground, moved 0.1 per tick. A Grunt holding 8 to 15 away hovers 1.6 to 3.0 above the hero's feet (at least 2.0 above the floor). Port mistakes: giving the approach a clip speed (101 has no root; all 14 per second come from the row); forgetting the 15-unit flinch slide (a Grunt hit at close range is thrown out of sword reach); lifting the 0.1-per-tick height limit.

#### Hit and hurt windows

Strike windows are tested against the hero's body capsules by weapon 1 (bit 0x1) and, for slot 2, weapons 1 and 2 (bits 0x1 and 0x2 together, keys 8 to 10). A single hit per window is registered; neither clip reopens a window, so each swing hits at most once. The window start is not the hit tick: the hit lands on the first window tick on which a weapon cylinder overlaps a hero capsule, which for a hero whose feet are level with the Grunt's origin is s+24 at the earliest (slot 1, window from s+16) and s+36 (slot 2, window from s+32), and for a hero straight in front where the approach stops, with the Grunt at its real hover height, s+25 (slot 1) and s+38 (slot 2). Damage before armour and shield (SPEC-0036 Enemy attack damage): 25 and 50 plus the status roll. Knockback on the hero is 0 on both slots. The hurt side: the Grunt can be struck in every agro sub-state except the melee and missile dodges (outer 5 and 6), while dead, or while hidden; the hero's swing tests its body capsules (shared rules).

#### Sounds and clip effects

Block 375. 18 and 149 -> 4 (spots the hero); 39 -> 6 (swipe); 44 -> 7 (big swipe); 138 to 140 -> 9 (dodge); 57 and 152 -> 10 (hurt); 58 and 153 -> 11 (dies); 81 -> 3 (vanishes); 82 and 165 -> 2 (appears). Silent: every walking and hover clip, the look and lose-interest clips, the blocked swing 41, and the victory pose: the cackle (cue 12) is on id 73, while a flying Grunt poses with 163.

Clip effects: 82: 1646 from the start; 165 (the emerge of a state-8 Grunt): none; 81: 1654 at 0.83; 58: 1623 at 0.90 on every row. The bursts by element (1625, 1628, 1624, 1626 and 1627 on rows 184 to 188) are on id 153, which a Grunt never plays because the death hook grounds it. The four Illusen's Glade records differ: no cue on the swings, the dodges, 81, 149 and 152, so they are heard only when they appear and die; 82 shows 1642 and 4021, 81 shows 1650, and 58 shows no burst.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Rows 183 to 189; High.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 1 (B, clip 10) | w1 (3.0 x 1.0) | s+16 to s+27 (s+24 to s+27) | -1.2 to 4.6 / -1.0 to 6.4 / -3.2 to 1.4 | 0.0 to 7.4 | 2.0 to 9.3 | -7.0 to 9.3 |
| 2 (B, clip 12) | w1 (3.0 x 1.0) | s+32 to s+43 (s+36 to s+43) | -0.6 to 5.3 / -0.7 to 5.5 / -2.0 to -0.3 | -2.8 to 7.9 | -0.3 to 10.1 | -6.8 to 7.9 |
| 2 (B, clip 12) | w2 (3.0 x 1.0) | s+32 to s+43 (s+36 to s+43) | -0.1 to 5.3 / -0.7 to 5.7 / 0.1 to 1.6 | -2.8 to 8.0 | -0.3 to 10.2 | -6.9 to 8.3 |

The slot 1 "at the tick" and "from the start" columns count window ticks s+24 to s+27 only; on tick s+19 the weapon brushes the top of a level Tor standing 0.6 to 1.3 behind the Grunt's origin (not a position a hero ahead of it can occupy), while the feet column counts every window tick. The Grunt's hover height (2.0 above the hero's feet at rest on flat ground) is not folded into the feet column: read it as a hero whose feet are 2.0 below the origin. The sequencer starts the swing only at d <= 5.0; the clip's own root motion carries the Grunt about 2 forward over a swing (the difference between the two range columns). One placement in Illusen's Glade has an older animation layout; there a hover clip carries weapon 3 (4.0 x 2.0) on every key and touches a level hero 0.2 to 6.0 ahead, and the swing itself is the second clip.

#### Defence and counter rules

Melee defence (once per hero swing, hold below 1, not in a hit reaction, not mid-attack except sequencer states 0, 1 and 5, hero within 8.0 and in front): the block roll never passes (chance 0); the dodge roll passes below 50 for a quick swing, 10 for a normal one and 0 for a heavy one. A dodge sets outer 5, the hold to 120 and plays 140 (gate s+37); after the exit the hold is int[120, 300], so a second dodge cannot start for 120 to 300 ticks. Missile defence: on every agro tick, for each live hero shot whose path within 120 ticks meets a hurt capsule of the Grunt, int[1, 100] below 10 (9 of 100 per tick) gives outer 6 (clips 138 or 139, gate s+37), so a quick shot fired from 12 units is dodged with probability about 0.64 and one fired from 6 units about 0.38; a landed hit locks the Grunt out of defence for 37 ticks (SPEC-0038 Behavior 44). Hit reactions: kind 6 (clip 152) starts on every hit, restarts on the next, and ends 37 ticks after the last. Counters: slot 2 (trigger 6) each tick of the reaction when its cooldown is below 1, 1 < d < 20 and the hero is in front: roll int[0, 100] below 5 (row 183) or 10 (rows 184 to 189) starts the slot-2 swing (replacing the reaction); slot 1 (trigger 2) in outer 5 or 6 while the hero's recover window (Tor only) is open: roll below 25 starts the slot-1 swing. Row 189 adds slot 2 as the counter after a blocked swing with L1 held, at roll below 75.

#### Hero actions against this enemy

| Hero action | What the Grunt does |
|---|---|
| Stands still within 14 units of a hidden Grunt | Notice roll once per 62 ticks; the Grunt decloaks and attacks about 65 ticks after a pass |
| Walks or runs near a hidden Grunt | The far edge grows by F1: 30 units when walking (1.5), 35 when running (1.75) |
| Quick swing (Tor 5, 6; Roberta 5, 6, 7, 10) inside 8 units, in front | Dodge 49 of 100, once per swing |
| Normal swing | Dodge 9 of 100 |
| Heavy swing | Never dodged |
| Roberta's shots | A 9-in-100 roll on every tick a shot is on course (about 0.65 of first shots from 12 units, 0.38 from 6; then a window of 120 to 300 ticks in which everything lands); a landed hit locks it out of defence for 37 ticks |
| A landed hit | Damage by SPEC-0036 (doubled if it was not in agro), hit reaction 152 for 37 ticks, counter chance each tick |
| Guarding (L1) | Blocks slot 1 when the hero faces the Grunt (dot at most -0.5); does nothing against slot 2 |
| Hero hurt, knocked down or dead | No new choice; cooldowns stop; a running swing finishes |

#### Edge cases for implementers

- **Illusen's Glade Grunts (row 183, four records in two regions).** Their own clip table is an older layout with the swing split differently: B of each slot (ids 39 and 44) is a looping 10-key hover clip with weapon bit 0x4 on every key, and the true swing clip is the follow-through C (ids 40 and 45: slot 1 clip 10, bits on keys 5 to 8, gate 45; slot 2 clip 12, bits on keys 8 to 10, gate 49). Because the weapon-3 volume (radius 4.0, height 2.0) is live on the first tick of B, a hero inside it (for a level Tor straight ahead, 0.2 to 6.0 from the Grunt) is struck on the first tick of state 2 (s+1), then C plays as follow-through with no further hits; with no contact B's gate ends the swing at s+30 (slot 1) or s+39 (slot 2); after the early hit the end path comes at s+48 (slot 1) or s+52 (slot 2). Their table also has idle fidgets 115 and 116 and lacks the flyer emerge id 165 (the other differences are ids no field state of these four wanderers asks for).
- **Always airborne.** Both attack slots need the airborne flag, so a Grunt that was somehow grounded could not attack. Never ground a Grunt: its hit reaction is kind 6 (the stop-and-stagger), not kind 0.
- **Summon-reserved Grunts** (key 2844). A record is summon-reserved when its own flag byte (record offset 0xB6, signed) is above zero; the key word alone does not make it so (24 non-reserved records of row 183 also carry key 2844 and are ordinary placements). The streaming test never queues a flagged record, a summon looks for records of the wanted key whose flag is set, and the record is treated as free while no character is bound to it. The wanted key is a field of the summoner's own monster row (the burst uses one row field, the Wizard's lobbed summon the first attack-spawn key field), and these two summoners search only the region block that holds them (a block whose attached count has reached its cap refuses). The separate world-level request, used by scripts, tries the world's embedded block and then each loaded created region slot in order, stopping at the first block that accepts. High. Of the 64 flagged Grunt records on the disc, 56 are in play (eight blocks with four flagged records each and two blocks with twelve); the four in pack 949 and the four in the developer pack 1269 can never load. High. Summoners: the Darkest Faerie's burst, the Minion Wizard's lobbed summon, the fire Wizard row 211): created in state 21 with clip 82 requested by the spawner and enter agro after the gate (SPEC-0029 Behavior 31); they are visible only from the first tick of 82.
- The attack choice with the hero closer than 1 unit: slot 2 is out of band; slot 1 (0 < d < 15) still passes. The sequencer starts in state 1 and swings.
- The Grunt's step is dropped within 3.175 units of the hero while it is in sequencer states 0 to 3, so it can end its approach just outside the weapon volume; the strike still hits because the volume radius (3.0 or 4.0) exceeds the gap.
- Row 189's slot 2 has no waiting time worth the name (delay up to 120), so a hero who stays in range sees back-to-back unblockable stuns.

#### What a port most likely gets wrong

1. Making the Grunt visible and attackable while it wanders. It is invisible until clip 82 plays (shared rules).
2. Treating the wake as agro. There are 65 ticks of clip 82 (and, from state 5, the clip 16 / 17 false start) before the first attack choice, which is two ticks after agro.
3. Giving it ground movement. Its speeds are the row's 14 per second plus the clip's root, flying at hero height + min(10, 0.2 d); the back-step is 25 per second.
4. Using the wind-up ids. Only the strike clips 39 and 44 exist; slot 1 plays at speed 1.3 until the hit, then at 1.0.
5. A single melee slot. The Grunt has two: a blockable 25-damage swing and an unblockable 50-damage swing, 69 percent per tick to start when both qualify.
6. Letting it dodge freely. Tor's chain is dodged 9 times in 100 (one roll, as a normal swing), Roberta's close swat 49 times; after one dodge there is a 120 to 300 tick quiet period.
7. Missing the status. Every hit rolls 50 of 101 for its row's status (stun for rows 186 and 189), duration 30 to 60 seconds for slot 1 on most rows.

#### Test vector

Row 184 Grunt, already in agro (t = 0 the tick the setter ran), hero standing still 12.0 units in front, hero guard off, nothing else near. t = 1: set-up. t = 2: first choice, 69 percent per tick (slot 2 39, else slot 1 49), so the choice falls on t = 2 with 69 percent, t = 3 with 21, later otherwise; call it c. The Grunt flies toward the hero at 0.2333 per tick from tick c on, and the state-0 test sees d <= 5.0 on tick c + 30 or c + 31 (12.0 is an exact tie after 30 steps, see Open questions); s = c + 31 or c + 32. The Grunt arrives between 1.6 and 1.9 above the hero's feet, rises to 2.0 within three ticks and is parked 3.175 from him by the chase stop. Slot 2: window s + 32, hit s + 38 (50 damage, unblockable, status roll), gate s + 49, end path s + 50. Slot 1: window s + 16, hit s + 25 (25 damage, status roll), gate s + 37, end path s + 38. Then recovery int[15, 60] and a slot cooldown int[120, 240], which stands still for the ticks the hero is hurt. Over 600 ticks of a hero who neither moves nor guards: four hits, two of each slot, 150 damage before armour in over 90 percent of runs (20,000 runs of these rules); the first hit lands between t = 59 and t = 74 (median 72). High for the rules and gates, Medium for the two contact ticks (Tor idle).

#### Open questions

- Whether a Grunt in sequencer state 0 sees d <= 5.0 on tick c + 30 or c + 31 from exactly 12.0 units. Resolved (High): both occur. Thirty steps of 0.23333 make exactly 7.0, so the test is a tie that the single-precision rounding (toward zero) of the two world positions decides: for example a Grunt that starts at world coordinate 0 needs one step more than one that starts at 12 and flies toward 0. A build with other rounding may land on either tick; any start distance more than 0.01 off the tie is unambiguous.
- Weapon contact geometry. Resolved: the general rule of the shared field behaviour (weapon cylinders on attachment frames 0 to 2 against the hero's capsules, no facing test); the sequencer only starts the swing at d <= 5.0. The distances are in the Weapon reach table. Stand-in only for a port without attachment frames (rewrite choice): count a window tick as hitting when a level hero is inside the "at the tick" range of the slot's row (1.0 behind to 7.4 ahead for slot 1, 2.8 behind to 8.0 ahead for slot 2) and the tick is at or after the row's first level-contact tick.
- Resolved (timing pass): blocked-strike timing. Only slot 1 can be blocked (slot 2 is unblockable). The blocked tick is b; state 4 runs from b + 1 and requests D (id 41, clip 9, 7 keys), whose gate passes on b + 26 (4 x 6 + 1 ticks after the request); state 5 follows on b + 27 and, with no recovery clip, the end path runs on b + 27 (High for the arithmetic).
- Resolved (High, raised D711; proactive (open close-out)): the actor render loops gate each actor with a drawable predicate that requires a render handle and that the hidden test, the hold word and the "cannot be seen" flag are all clear, so a hidden minion is skipped by those loops. The routine that queues each character's model for the frame is one of the loops gated by that predicate (the other draw passes of the frame use it as well), so a hidden minion is not drawn. Rule: do not draw hidden minions.

### Minion Archer (rows 190 to 196)

**Player's answer (R-0149).** Roberta's shots: it rolls a 9-in-100 dodge on every tick a shot is on course (about half of the shots from 10 units) and dodges a quick swing 49 in 100 (normal 9, heavy never), so it is the easy ranged kind, with a window of 120 to 300 ticks after each dodge; it holds 15 to 60 units away and never gives up (SPEC-0038 Behavior 44).

#### Identity and tunables

| Item | Value |
|---|---|
| Records | Monster type 80, variants 7 to 13 (rows 190 to 196), name "Minion Archer"; one clip table for all 156 records. Placements: row 190 38, 191 15, 192 18, 193 16 (6 summon-reserved, key 2807), 194 34, 195 34, 196 1 |
| Class and approach | Class 17; approach routine 3 (keep distance); Can fly 1 (airborne always) |
| Hit points, body | 40; radius 2.0, height 3.5, weight 5.5; attack-manager weight 8 (never waits in line: approach 3); hostile; Display in default 0 |
| Flight | Row speeds idle 4.0, agro 8.0 (8 and 16 units per second on top of root travel); max fly height 15.0 |
| Notice | View cosine 0.5, awareness 90, timer 60, always has line of sight 1; row 190: range 5 to 80; rows 191 to 196: range 10 to 100; chance 98 at the near end, 50 at the far end |
| Turn | Hold aim weights 0.5 (ground) and 0.1 (flying: the Archer turns slowly in the hold) |
| Agro bands | Desired band 15.0 to 60.0 (hold between), desired distance 15 + 45 f (24 to 51), retreat band 0 to 0 (unused) |
| Recovery after an attack | int[15, 30] ticks |
| Defence | Same as the Grunt: missile hold 120, dodge 10, block 0; melee block 0, dodge 50, 10, 0; defence timer int[120, 300] |
| Other | Blocking Angle 0, Damage Reduction 0, no steal |

Attack slots (slots 0 and 1 unused):

| Slot | Kind | Band (strict) | Chance | Facing arc | Range | Delay | Damage | Counter |
|---|---|---|---|---|---|---|---|---|
| 2 | melee (a pose) | 15 to 100 | 5 | 0.966 | 25.0 | int[180, 600] | 0 | trigger 5 (blocked state with L1) chance 75: never reached |
| 3 | missile, flight mode 0 | 10 to 100 | 75 | 0.0 (anywhere in front) | 30.0 (unused for missiles) | int[60, 180] | 10 | none |

Slot 3 projectile: speed 2.0 per tick, range 70 (lifetime 35 ticks), radius 0.05, spawn count 2 (see Edge cases: only one arrow is fired), element T of the row, hero status at chance 100 (value trunc(int[lo, hi] / 60)), visual kind 23. Speed words: all 1.0 on rows 190 and 191; wind-up, strike and recovery 1.3 on slot 3 of rows 192 to 196.

Differences between rows (everything else identical):

| Row | T | Slot 3 status (id, duration) | Slot 3 speeds | Notice range |
|---|---|---|---|---|
| 190 | 1 | 7 fire, 10 to 30 s | 1.0 | 5 to 80 |
| 191 | 2 | 2 poison, 10 to 30 s | 1.0 | 10 to 100 |
| 192 | 3 | 6 confusion, 10 to 30 s | 1.3 | 10 to 100 |
| 193 | 4 | 0 stun, 6 to 8 s | 1.3 | 10 to 100 |
| 194 | 5 | 3 slow, 30 to 60 s | 1.3 | 10 to 100 |
| 195 | 6 | 1 curse, 30 to 60 s | 1.3 | 10 to 100 |
| 196 | 6 | 0 stun, 30 to 60 s | 1.3 | 10 to 100 |

What each arrow looks like (effect ids of slot 3, SPEC-0029 Behavior 9): flight effect 1603, 1605, 1608, 1604, 1606 and 1607 on rows 190 to 195 in order, and the hit effect (blocked hit, hit on the hero and world impact alike) 991, 993, 988, 992, 989 and 987. Row 196 (one Archer, Meridell Castle Courtyard set 6) flies with the fire effect 1603 and hits with effect 983. No row has an expiry effect. Every arrow also trails the flight ribbon of the shared section.

#### Animation ids and clips

Locomotion, dodges, hit reaction, death, look, appear, disappear and emerge ids are the same as the Grunt's (the Archer and the Grunt share the rig and the 34-clip set). The keep-distance flyer gait set is: forward 107 (clip 5, 10 keys, loops, weapon bit 0x4 on every key, which is ignored outside a strike state; the speed is the row's 16 per second), back 108 (clip 3, root travel -11.02 per second plus the row's 16 backward, 27 per second in all), hold 156 (clip 4). Attack ids that exist: slot 2 wind-up 43 = clip 15 (37 keys, one-shot, no event bits, gate s+144); slot 3 strike 49 = clip 14 (20 keys, one-shot, the spawn event bit 0x20 on key 14 only) and blocked 51 = clip 9 (7 keys). Ids 34 to 36, 39 and 41 have the Grunt's clips but belong to the unused slots 0 and 1 and are never requested; ids 33, 37, 38, 40, 42, 44 to 48, 50 and 52 have no clip. With speed 1.0 the spawn event is active on ticks s+56 to s+59 and the clip gate is s+77; with speed 1.3 the event is active on s+44 to s+46 and the gate is s+59.

#### Wake and start

As the shared rules, with these numbers: the notice check in states 5, 6, 7 passes on a standing hero within 56 units (row 190: far edge 80 x 0.7) with p = 0.9 x (chance - 1) / 100, chance = 98 - 0.64 (d - 5) on row 190 (for example p = 0.73 at 30 units) and sees through walls; decloak clip 82 (gate 65) then agro; state 8 uses emerge 165 (gate 65).

#### State table (agro)

| State | Action id and clip | Keys | Gate / exits |
|---|---|---|---|
| Hold (inner 4) | 156 -> clip 4 | 21, loops | d > 60 gives approach; d < 15 gives back off |
| Approach (inner 3) | 107 -> clip 5 | 10, loops | 16 per second; ends when d < desired (24 to 51) |
| Back off (inner 5) | 108 -> clip 3 | 10, loops | 27 per second, toward the point 60 units from the hero; ends when d > desired |
| Slot 3 shot | 49 -> clip 14 | 20, one-shot | arrow at s+56 (s+44 on rows 192 to 196), gate s+77 (s+59), end path s+78 (s+60) |
| Slot 2 pose | 43 -> clip 15 | 37, one-shot | gate s+144, end path s+145 |
| Dodges, hit reaction, death, look, appear | as the Grunt | | |

#### Attack chooser

Slot 3 first: cooldown below 1, 10 < d < 100, facing above 0.0, roll int[1, 100] below 75 (74 of 100); a missile slot needs no route. Then slot 2: cooldown below 1, 15 < d < 100, facing above 0.966, roll below 5 (4 of 100), a route to the hero (the pose is melee and d is above 10). While slot 3 is on cooldown (60 to 180 ticks after each shot, drawn at the choice and again at the end path) and recovery is over, slot 2 is tried every tick at 4 percent, so it starts within 25 ticks with probability 64 percent and within 100 ticks with 98 percent: the Archer almost always poses once between two arrows. With the pose chosen at d above 25.0 the sequencer state 0 flies toward the hero (gait 0, 16 per second) until d <= 25.0, then plays clip 15 for 145 ticks with no damage and an end path that starts the recovery int[15, 30]; the pose cooldown is drawn again at the end path (180 to 600). Inside 10 units the Archer has no attack at all; it backs off.

#### Movement

Keep-distance archetype with the flyer gait set: hold between 15.0 and 60.0 from the hero; beyond 60 approach to a drawn distance 24 to 51; under 15 back off toward a point 60 from the hero until beyond the drawn distance (27 per second, so it re-opens the gap quickly). The hold aim is slow (blend 0.1), but the sequencer aims at weight 1.0 in states 1 to 3, so the arrow leaves toward the hero. The flyer height rule is the Grunt's with max fly height 15.0.

Movement table (rows 190 to 196, all the same clips; row flying velocity 4 idle and 8 agro, so the row term is 8 per second outside agro and 16 in agro; Can Fly 1; radius 2.0; flying turn 0.1):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home | root + row | 98 or 99 (12) | 0.278 | 16.68 (8.68 + 8) | steer | arrival 0.5, notice |
| Approach (inner 3), d above 60 | row only | 107: no root | 0.267 | 16.0 | steer | d below the drawn desired 24 to 51 |
| Hold (inner 4), 15 to 60 | none | 156 | 0 | 0 | aim 0.25 then 0.1 (effective 0.325) | d above 60 or below 15 |
| Back off (inner 5), below 15 | root + row, facing away from the point steered to | 108 (10) | 0.450 backward | 27.02 (11.02 + 16) | steer, back gait | d above desired |
| Retreat (inner 6) | never: the retreat minimum is 0 | | | | | |
| Shot (sequencer) | none | slot clips (the slot-3 shot clip creeps 2.2 forward) | 0 | 0 | aim 1.0 in states 1 to 3 | gate |
| Hit (reaction kind 6) | root | 152 (10) | | back 15.02 over 40 ticks | snap to attacker | gate |
| Dodge 138 / 139, 140 | root | (10) each | | side 11.36 over 40; back 13.63 over 40 | | gate |
| Confused (outer 11) | root + row | 69 (30, loops) | 0.313 | 18.75 (2.75 + 16); after a back-off clip 0, 16.0 backward | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root, falls | 58 (10) | | back 11.82 over 40 ticks | facing kept | timer 1 tick: no held slide |

An Archer holding 15 to 60 away hovers 3 to 12 above the hero's feet (0.2 d, capped at 15, at least 2.0 above the floor).

#### Hit and hurt windows

The arrow is a pool projectile (SPEC-0029 Behavior 9): launch at emit point 0 (the event bit 0x20 selects point 0), aim point hero + (0, 2.5, 0), aim scatter 0 inside the camera cone and a fixed horizontal offset of 5.0 units in a random direction when the Archer is outside the camera cone (dot of camera forward and unit(Archer - camera) below 0.85) plus 3.0 when the attack manager would hold it (never for approach 3), velocity 2.0 per tick along the aim line, first contact on a hero standing 20 units away at tick 10 after the spawn (about 15 ticks for a hero 30 units away), expiry after 35 ticks (36 moves, 72 units of travel; a standing hero is hit out to about 70 to 70.5 units, Distances and ranged reach). Damage 10 (before armour and shield) with the row's status at 100 percent; no knockback. The Archer is hit-able in every state except dodges, death and hidden.

#### Sounds and clip effects

Block 375, as the Grunt: 149 -> 4 (spots the hero); 49 -> 14 (shot, on the tick the clip starts, 56 or 44 ticks before the arrow leaves); 43 and 163 -> 12 (cackle: the pose of slot 2 and the victory pose); 152 -> 10 (hurt); 58 -> 11 (dies); 81 -> 3 (vanishes); 82 and 165 -> 2 (appears). The dodges 138 to 140 are silent on the Archer.

Clip effects: 82: 1642 at 0.10 and 4021 from the start; 165: none; 81: 1654 at 0.83; 58 at 0.90: 1623 on rows 190, 193, 195 and 196, 1625 on row 191, 1628 on row 192, 1626 on row 194. (The bursts 1624 and 1627 of rows 193 and 195 are on id 153, which an Archer never plays.)

#### Defence and counter rules

As the Grunt: melee dodge 49 of 100 for quick swings, 9 for normal, 0 for heavy (once per swing, hero inside 8.0 and in front); missile dodge 9 of 100; the post-defence quiet period int[120, 300]; the hit reaction is kind 6 (clip 152, 37 ticks). The Archer has no usable counter: its slot 2 counter trigger needs the sequencer in its blocked state with L1 held, and the pose never strikes.

#### Hero actions against this enemy

| Hero action | What the Archer does |
|---|---|
| Stands 30 units away | Fires the first arrow 57 ticks after the choice (choice at t = 2: arrow at t = 59). Without a pose in between, arrows are 140 to 260 ticks apart; the usual case is that a 145-tick pose (chosen while the shot cools) comes in between, and then the gap is longer, about 270 ticks or more |
| Closes inside 15 units | Backs off at 27 per second to 24 to 51 units; it has no attack at all inside 10 units |
| Stands still in the open | Takes 10 damage per arrow plus the status (100 percent) when the Archer is inside the camera cone; an Archer outside the cone aims 5.0 units off in a random direction |
| Roberta's shots at it | 9 of 100 to dodge |
| Hits it in melee | Damage by SPEC-0036 (doubled if it was not in agro), reaction 152, no counter |
| Guarding (L1) | Does not stop arrows by the guard rule of melee; arrows follow the projectile guard rules (SPEC-0029 Behavior 9) |

#### Edge cases for implementers

- **One arrow per attack.** Spawn count 2 would need a second spawn-event window, and the strike clip has exactly one, so only one arrow is fired per attack, on every row. (SPEC-0029 and SPEC-0038 test vectors that mention "two arrows" are wrong for the Archer.)
- **The unfired slot.** Slot 2 (damage 0, no strike clip) is a 145-tick pose, not an attack; it is still an "attack" for the sequencer (outer 2, recovery, cooldown, melee defence allowed in states 0, 1 and 5) and it makes the Archer fly toward the hero until d <= 25. It never damages and never steals.
- **Arrows through walls.** The shot needs only that the hero is in front of the Archer (facing above 0.0); the Archer notices the hero through walls (always-has-line-of-sight), and in agro it keeps firing until the real sight-line test starts its search.
- Summon-reserved Archers (key 2807, six records with the reserve flag, all in play: two in each of three region blocks; ten more row-193 records carry the same key without the flag and are ordinary placements) are never summoned in play: the only row that names their key is the Minion Wizard row 215, and its slot 0 has the unused type (corrected; High). By the rule they would start in state 21 with clip 82 like the Grunt.
- Arrows are shared with every other enemy projectile: the pool has ten slots; a full pool fires nothing but the shot counter still advances.

#### What a port most likely gets wrong

1. Firing two arrows because the row says two. One window means one arrow.
2. Making the Archer a melee fighter. It has no damaging melee; inside 10 units it only retreats.
3. Treating the 145-tick pose as nothing. It is a full attack cycle and it makes the Archer step in toward 25 units first.
4. Aiming at a moving target with lead. The aim is the hero's present position + 2.5 up (+ 5.0 sideways off camera); a running hero escapes.
5. Using wind-up ids or the Grunt's rush bands. The Archer holds between 15 and 60 and retreats at 27 per second.
6. Ignoring the sight-line-free notice. The Archer notices through walls from 56 units and more.

#### Test vector

Row 190 Archer, in agro (t = 0 the setter tick), hero standing still 30.0 units in front, in the camera's cone. t = 1 set-up; t = 2 choice at 74 percent per tick (slot 3), else slot 2 at 4 percent; take slot 3 at c = 2: s = 3, arrow spawned on t = 59 at the hero's chest height, hits a hero 30 units away on t = 59 + 15 (about 15 ticks of flight at 2.0 per tick, depending on the capsule), 10 damage and fire (status 7, 10 to 30 s), end path t = 81. Recovery int[15, 30] (spent by t = 96 to 111) and slot 3's cooldown int[60, 180] from t = 81 (free between t = 141 and t = 261): during the wait slot 2 is tried at 4 percent per tick, so the Archer usually (about 95 percent) starts a pose before the cooldown ends: it flies in from 30 to 25 units (about 19 ticks), poses for 145 ticks (end path s + 145), recovers 15 to 30 ticks and draws the pose cooldown 180 to 600. The second arrow follows about 1.4 ticks after the later of the two clocks (the recovery end and the slot 3 cooldown end). In 600 ticks: 3 arrows (2 to 4) and 1 pose (0 to 2); 20 to 40 damage and a status at 100 percent from each arrow that connects.

#### Open questions

- Resolved (High; proactive (open close-out)): no lead and no flight-time compensation. Every shot aims once, at its release tick, at the hero's position at that tick plus 2.5 up, with the scatter of the arrow paragraph (SPEC-0038 Behavior 13 aim rule; SPEC-0029 Behavior 13); a running hero escapes.
- Resolved (D690, High): the hidden-state walk home of a flyer in state 8. The state-8 set-up writes the ground gait id 2 and the flyer gait id 98 (the same pair as the wander state); the walk home asks for gait 0, and the movement-mode setter remaps gaits 0 to 2 to the flyer gait 0 for any row with Can Fly 1 or 2 whose grounded countdown is below 1. The Archer therefore flies home with id 98, which is clip 20 (root 8.68 units per second) plus the row's idle speed, exactly as the wander row of the gait table above says; the ground id 2 (clip 0 of the Archer's table, no travel) is not used.
- Resolved: the arrow's contact geometry is the pool's sphere against the hero's body cylinder (radius 1.175, height 3.5, both heroes), tested after each move (SPEC-0029 Behavior 13a); hit ticks by distance are in Distances and ranged reach.

### Minion Brute (rows 169 to 174)

#### Identity and tunables

| Item | Value |
|---|---|
| Records | Monster type 78, variants 0 to 5 (rows 169 to 174), name "Minion Brute"; one clip table for every record in play (the other records of variant 0 are in unreached test regions). Placements: row 169 10 (5 in play), 170 21, 171 1, 172 11 (8 in play), 173 16, 174 7 |
| Class and approach | Class 17; approach routine 1 (rush); Can fly 0 |
| Hit points, body | 300; radius 4.0, height 7.0; weight 3.0 (row 169) or 5.5 (rows 170 to 174); attack-manager weight 12; hostile; Display in default 0; footstep camera shake class 2 and rumble class 2 (SPEC-0029 Behavior 32) |
| Notice | View cosine 0.92388, awareness 80, timer 60 (cycle 62), near range 5, far range 20, chance 90 at the near end and 10 at the far end, line of sight required; search timer 15 to 45 (unused) |
| Turn | Hold aim weight 0.2 (ground) |
| Agro bands | Rush band 9.0 to 17.0 (hold between them), desired distance 9 + 8 f (10.6 to 15.4); wait-in-line radius 30 |
| Recovery after an attack | int[15, 60] (row 169) or int[15, 120] (rows 170 to 174) |
| Missile defence | Hold 45; dodge 0; block 75 (74 of 100) |
| Melee defence | Block 75, 75, 75 (row 169) or 25, 25, 25 (rows 170 to 174), the roll passing at or below the chance (75 or 25 of 100); dodge 0; defence timer after any defence int[30, 60] (row 169) or int[60, 240] |
| Guard | Blocking Angle 0.92388: in the block state (base state 20) a hero swing from the front (dot of facings below 0.924) is blocked; a non-power swing with the dot at or above 0.924 (from behind or very close to behind) has no effect at all (SPEC-0036, Hit detection step 4); power attacks ignore the guard |
| Other | Damage Reduction 0, no steal; no projectiles; weapon volumes: weapon 1 radius 5.0 height 2.0, weapon 2 radius 4.0 height 1.0, weapon 3 radius 20.0 height 20.0, weapons 4 and 5 radius 5.0 height 2.0 |

Attack slots (all four are melee; slot k phase ids are 33 + 5k + p):

| Slot | Role | Band (strict) | Chance | Arc | Range | Delay (cooldown) | Damage | Knockback | Flags | Counter |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | club swing | 4 to 20 | 25 | 0.924 | 10.0 | int[60, 180] | 25 | 6.0 | blockable, status | trigger 6 (own hit reaction), chance 40 |
| 1 | grab and throw | 10 to 20 | 25 | 0.966 | 12.0 | int[600, 900] | 50 | 0 (throw speed 17.0) | flag 0x8 | none |
| 2 | slam | 5 to 30 | 20 | 0.707 | 10.0 | int[30, 120] | 100 | 14.0 (rows 169 to 172) or 7.0 (rows 173, 174) | unblockable | none |
| 3 | roar (a pose) | 0 to 20 | 10 | 0.0 | 20.0 | 0 | 0 | 0 | none | trigger 5 (sequencer blocked, L1 held), chance 75 |

Slot 0 speeds: wind-up and strike 1.5, recovery 1.0; the other slots 1.0. The hit on slot 0 carries the row's status (50 of 101): fire (T 1), poison (2), confusion (3), stun (4, 6 to 8 s), slow (5), curse (6), 30 to 60 s except stun; slot 3's status fields are never used (damage 0). Differences between rows: the element and slot 0 status above; row 169 has recovery 15 to 60, melee block 75, defence timer 30 to 60, weight 3.0; rows 170 to 174 have recovery 15 to 120, block 25, timer 60 to 240, weight 5.5; slot 2 knockback 7.0 on rows 173 and 174; row 172 uses stun for slot 0 (6 to 8 s).

#### Animation ids and clips

| Id | Use | Clip |
|---|---|---|
| 0 | idle | clip 0 (35 keys, loops) |
| 1 | agro idle pick | clip 17 (25 keys, loops; also the rush hold) |
| 2, 4, 11 | walk (wander, patrol, named target) | clip 23 (40 keys, loops, root travel 1.88 units per second) |
| 21 | rush forward | clip 20 (20 keys, loops, 13.54 units per second) |
| 23 | rush back-step | clip 2 (20 keys, loops, -6.05 per second) |
| 22 | rush hold | clip 17 (25 keys, loops) |
| 34 | slot 0 strike | clip 4 (30 keys, one-shot, weapon bit 0x2 on keys 15 to 18) |
| 36 | slot 0 blocked | clip 3 (13 keys, bits 0x2 on keys 0 to 2, gate s+49) |
| 39 | slot 1 strike | clip 7 (10 keys, bit 0x1 on key 9) |
| 40 | slot 1 follow-through and grab hold | clip 6 (35 keys; bit 0x1 on keys 0 to 22; bits 0x21 on key 23 = the release event) |
| 41, 42 | slot 1 blocked, recovery | clip 5 (14 keys), clip 25 (20 keys) |
| 44 | slot 2 strike | clip 9 (28 keys, bit 0x4 on keys 24 to 27, so the window opens at s+96 and stays open to the clip's end) |
| 47 | slot 2 recovery | clip 8 (31 keys, bit 0x2 on keys 15 to 18, not tested in recovery) |
| 48 | slot 3 wind-up (the roar) | clip 19 (38 keys, one-shot, gate s+148) |
| 56 | block | clip 10 (1 key, loops) |
| 57 | hit reaction kind 0 | clip 12 (7 keys, knocked back 9.2 per second), gate s+25 |
| 58 | death | clip 11 (61 keys), gate s+240 |
| 10, 82 | emerge, appear | clip 24 (20 keys), gate s+77 |
| 81 | disappear | clip 29 (24 keys), gate s+93 |
| 16, 17, 18 | look, lose interest, search | clip 21 (49 keys, gate 192), clip 16 (65 keys, gate 256), clip 19 (38 keys, gate 148) |
| 73 | victory pose | clip 26 (116 keys at speed byte 1, gate s+230) |

Ids absent: 33, 35, 37, 38, 43, 45, 46, 49 to 52 (phase ids), 9 (hide pick: clip 0 plays), 53 to 55 (dodges, never used: dodge chances 0), 126 (block-hit cue: it is asked for only when the table has it, so a blocked hero swing leaves the block pose as it is).

#### Wake and start

As the shared rules, with the Brute numbers: notice band edges 3.5 and 14.0 for a standing hero, chance 90 at 5 and 10 at 20, so p = 0.8 x (chance - 1) / 100 per cycle (for example p = 0.5 at 10 units); the view cone is narrow (22.5 degrees), so a hero outside the cone halves the chance. Decloak with 82 (gate 77) then agro; state 8 emerges with clip 10 (gate 77) once the hero is closer than the emerge distance x F1: 100 (11 records, a 70-unit trigger for a standing hero), 40 (5), 45, 15, 10 or 0 (8 records woken only by their alarm group). State 6 records walk the patrol group at 1.88 units per second.

#### State table (agro)

| State | Action id and clip | Keys | Gate and exits |
|---|---|---|---|
| Set-up (outer 0) | agro idle pick 1 -> clip 17 (the hold clip) | 25, loops | one tick, then outer 1 inner 1 |
| Hold (inner 1) | 22 -> clip 17 | 25, loops | d < 9.0 gives back off, d > 17.0 gives approach |
| Approach (inner 0) | 21 -> clip 20 | 20, loops | 13.54 per second (0.2257 per tick); ends when d < desired |
| Back off (inner 2) | 23 -> clip 2 | 20, loops | 6.05 per second toward the point 19.0 from the hero |
| Slot 0 swing | 34 -> clip 4, speed 1.5 | 30 | weapon 2 window s+40 to s+50; a level hero straight ahead is first touched on s+44 from every distance at which the swing can start (up to the range of 10.0; a hero closer than 5.175 is pushed out to that distance by the Brute's body). A hit is 25 plus status, knockback 6.0. After the hit the clip finishes at speed 1.0: gate s+94, end path s+95 (High for the arithmetic). No contact: gate s+78, end path s+79; blocked on the contact tick b: state 4 at b+1, 36 -> clip 3, gate b+50, end path b+51. |
| Slot 1 grab | 39 -> clip 7 then 40 -> clip 6 | 10, 35 | see the grab section: seized on s+1, held to s+93, throw (no damage) on s+93, clip 6 plays on to its gate s+137, end path s+138; 41 -> clip 5 is not played by the grab |
| Slot 2 slam | 44 -> clip 9 | 28 | weapon 3 window opens s+96 (radius 20.0, height 20.0); one hit at s+96; gate s+108; recovery 47 -> clip 8 (31 keys) with gate s+120 after it is requested at s+109; end path s+229 (hit or miss) |
| Slot 3 roar | 48 -> clip 19 | 38 | gate s+148, end path s+149; no damage |
| Block (outer 7) | 56 -> clip 10 | 1, loops | while the hero's swing predicate is true, then the defence exit |
| Hit reaction kind 0 (outer 10) | 57 -> clip 12 | 7 | gate s+25, then outer 0 |
| Dead | 58 -> clip 11 | 61 | plays once |

#### Attack chooser

Slots are tested 3, 2, 1, 0, first pass wins (cooldown below 1; band strict; facing above the arc; roll int[1, 100] below the chance; route rule: with charge type -1 a route exists or the slot is melee and d < 10, which is every Brute slot at d < 10). Per tick when all cooldowns are 0 and the hero is in front at 13 units: slot 3 9 percent, then slot 2 19, then slot 1 24, then slot 0 24, so any attack starts with 57 percent per tick; at 25 units only slot 2 qualifies (19 percent). Slot 3 has no cooldown at all, so after every recovery the Brute roars with about 9 percent of its choice ticks and 148 ticks of nothing. Slot 1 (cooldown 600 to 900) is rare. Closing: the sequencer state 0 runs the rush gait (0.2257 per tick) until d is at most the slot's range (10, 12, 10 or 20) and then goes on to state 1.

#### Movement

Rush archetype: hold between 9 and 17 from the hero, approach if beyond 17, back off toward the point 19.0 from the hero when closer than 9 (slowly: 6.05 per second). The Brute does not retreat quickly and does not strafe. Its footsteps shake the camera and rumble the pad (SPEC-0029 Behavior 32): two steps per cycle of the walk (2, 4, 11), the patrol fidget (3, 5, 12), the approach (21) and the back-off (23); no attack, hold or confused clip has footstep frames.

Movement table (rows 169 to 174, all the same clips; ground; radius 4.0; ground turn 0.2):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home, wait in line | root | 2 or 4 (40) | 0.0313 | 1.88 | steer | arrival 0.5, notice |
| Approach (inner 0), above the desired distance | root | 21 (20), 0.147 to 0.257 per tick inside the cycle | 0.226 | 13.54 | steer | d below the drawn desired 10.6 to 15.4 |
| Hold (inner 1), 9 to 17 | none | 22 | 0 | 0 | aim 0.2 | d below 9 or above 17 |
| Back off (inner 2), below 9 | root, facing away from the point steered to | 23 (20) | 0.101 backward | 6.05 | steer, back gait | d above desired |
| Strike clips | root | slot clips | | slot 0 clip creeps 2.35 forward, slot 1 lunges 2.43 (at the slot's speed word) | slot 0: aim 1.0 in sequencer states 1 to 3; slots 1 to 3: none, they keep the heading they start with | gate |
| Confused (outer 11) | root | 69 (30, loops) | 0.0645 | 3.87 | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Hit (reaction kind 0) | root | 57 (7) | | back 4.26 over 28 ticks | snap to attacker | gate |
| Dodge | none: ids 53 to 55 missing (clip 0, no root) | | 0 | 0 | | |
| Corpse | root | 58 (61) | | wobbles, net 4.04 back over 244 ticks | facing kept | timer 6 ticks: released before the clip ends |

At 13.54 per second the Brute's approach equals a walking hero (13.51): a walking hero neither gains nor loses ground; a running hero (19.29) escapes.

#### Grab and throw (slot 1)

The strike state of slot 1 runs the grab machine of SPEC-0029 Behavior 23 in place of a weapon test: on the first tick of the strike state, if the hero is closer than 12.0, the dot of the Brute's facing toward the hero is above 0.5, the hero's touched flag is clear (no stun test) and the path test is clear, the hero is put in base state 53 (held) and the Brute plays the follow-through clip (id 40, 35 keys). The hero stays held while the Brute remains in its strike state; one controller rumble (magnitude 0.7, 1 s) is requested when he is seized and does not repeat. When the Brute's clip shows the release event (bit 0x20, key 23, 92 ticks after the clip starts) the hero is thrown with velocity normalize(15 x facing + 8 x up) x 17.0 and takes no damage (the grab path deals 0 damage on every row; the slot damage word 50 is not applied), and the sequencer moves to its follow-through state (not its blocked state): clip 6 plays on to its gate on s+137 and the end path runs on s+138 with no recovery clip (the grab flag skips it). The slot's D clip (id 41) is not played. Any hit that reaches the Brute while it holds the hero frees the hero at once. While held the hero is carried at the Brute's attach point for its current clip frame (placed every tick by the Brute's model step). If any grab test fails the machine falls to its recover state, which requests the slot's recovery clip (id 42, clip 25, 20 keys) on s+2; the strike state waits for that clip's gate (s+79) and the end path runs on s+80, with no contact (High for the state flow and the throw velocity, re-checked D690 against SPEC-0029 Behavior 23 as corrected by D670; High for the failed-grab ticks). The seize also starts the hero's voice cue 3 (the grab cry, SPEC-0031) for either hero. Confidence High for the machine and the failed-grab ticks.

#### Hit and hurt windows

Slot 0: window s+40 to s+50 (weapon 2: radius 4.0, height 1.0 at attachment point 1); a level hero is touched only on s+44 and s+45, so the hit lands on s+44 (s+45 only when the first touch is missed, for example by a hero moving in). Slot 2: s+96, weapon 3, radius 20.0 and height 20.0, centred on attachment point 2, a very large volume pointing forward and about 24 degrees down: it touches a level hero from 12.4 behind to 11.8 ahead of the Brute (Weapon reach; the slam is a ground-pound area attack, unblockable, 100 damage and knockback 14.0), and a hero inside 10 is struck on s+96. Single hit per window; neither clip reopens a window. Knockback on the hero is the slot's value (SPEC-0029 Behavior 10.1a: velocity 0.6 K along the facing and 0.8 K up). Damage before armour and shield.

#### Sounds and clip effects

Block 374. Every row: 10 and 82 -> 0 (roar of anger as it appears); 48 -> 0 from key 10, 40 ticks into the slot-3 roar; 44 -> 3 (slam, at the start of the clip, 96 ticks before the blow); 47 -> 7 (gets up); 57 -> 4 (hurt); 58 -> 5 (dies). Row 169 also has 34 -> 2 (club swing), 39 -> 1 (grab), 16 -> 6 (sniff) and 18 -> 0; on rows 170 to 174 those four ids are silent, so their club swing and grab make no sound of their own.

Clip effects: 44 at 0.85 (about 95 ticks into the clip): 1665 on the ground under its weapon with a shake (0.8 s, strength 2.5, radii 20 and 100), whether the slam hits or not; 58 at 0.97: 1651 twice and 1643 with a shake (0.4 s, strength 1.0, radii 10 and 50) as the body lands; 81 at 0.95: 1643 on the ground; 82 at 0.10: 1643; 10: none.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Rows 169 to 174; High.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 0 (B, clip 4) | w2 (4.0 x 1.0) | s+40 to s+50 (s+44 to s+45) | -2.5 to 8.7 / 1.8 to 5.5 / -7.2 to 7.5 | 4.4 to 12.9 | 6.2 to 14.4 | -2.6 to 3.4 |
| 2 (B, clip 9) | w3 (20.0 x 20.0) | s+96 to s+108 (s+96 to s+108) | -0.7 / 0.8 to 1.6 / 0.0 | -12.5 to 11.9 | -12.5 to 11.9 | -24.5 to 23.5 |

Slot 0 never touches a level hero closer than 4.4 ahead and then only on two ticks. In slot 2 the volume is 20 by 20 and its axis points forward and about 24 degrees down, so "roughly 20 units" above is the volume's size and the real reach is the range in the table (12.5 behind to 11.9 ahead, Tor's feet from about 24.5 below to 23.5 above the Brute's origin, found on a 0.5 grid; an earlier 22 below to 14 above was cut short by the search range).

#### Defence and counter rules

Melee defence is rolled once per hero swing (hold below 1, hero within 8.0 and in front, not mid-attack except sequencer states 0, 1, 5, not in a hit reaction): r1 = int[1, 100] at or below the block chance (75 or 25) gives outer 7 (block) with the hold set to 45; dodge is 0. In the block the Brute plays 56 and is in base state 20 (guarding) while the hero swings; a frontal non-power swing is blocked (no damage), a swing from behind has no effect at all, a power attack hits normally. After the swing the defence exit sets the hold to int[30, 60] (row 169) or int[60, 240], so a second block cannot start sooner. Missile defence: dodge 0; block roll below 75 (74 of 100) gives outer 8 (play 56 while a hero shot is live, then exit). Hit reactions: kind 0, clip 57, 25 ticks; each hit restarts it. Counters: slot 0 (trigger 6) every tick of a hit reaction when its cooldown is below 1, 4 < d < 20 and the hero is in front: roll int[0, 100] below 40 starts the slot-0 swing (40 of 101); so a Brute with slot 0 off cooldown counters a hit in about 2 to 3 ticks; if slot 0 is still on cooldown (60 to 180 ticks after each use) it staggers for the 25 ticks. Slot 3 (trigger 5): when a blockable swing of the Brute is blocked by a hero holding L1 (sequencer state 4), the roar starts at roll below 75.

#### Hero actions against this enemy

| Hero action | What the Brute does |
|---|---|
| Stays beyond the wake distance | Hidden, invisible |
| Swings at a Brute that is blocking from the front (rows 170 to 174: 25 percent of swings, row 169: 75 percent) | Blocked: no damage, no hit reaction; swings from behind do nothing at all |
| Swings while the Brute's defence hold is above 0 | Cannot be blocked: hits as normal |
| Power attack | Never blocked |
| Guard (L1) against slot 0 | Blocks it (hero facing the Brute), the Brute roars with 75 percent per tick of the blocked state; slot 2 and the grab are unaffected |
| Roberta's shots | 74 of 100 blocked when the path meets the body |
| Stays at 13 to 17 units in front | Chooser starts an attack 57 percent per tick; the hero is hit by whichever lands first |
| Runs away | The Brute hunts at 13.54 per second (the hero walks at 13.5, runs at 19.3) |

#### Edge cases for implementers

- Slot 3 and slot 1 do not damage by a swing: slot 3 is only the 148-tick roar (the Brute is in outer 2 and cannot start anything else), slot 1 deals no damage at all; the throw only moves the hero.
- The slam's window never closes once open (the clip ends on its last key with the bit set): the hit list allows one hit per window, so one hit.
- Each slam costs 229 ticks of sequencer time even when it misses; with recovery up to 120 ticks the Brute can be attack-free for 350 ticks.
- A Brute that is blocking is in base state 20; the hero's non-power swing from behind is silently dropped, so stunlocking from behind works only for power attacks.
- Weights: the Brute's attack-manager weight is 12; with the starting gear (capacity 0) a second enemy in agro waits in line while the Brute is listed first.

#### What a port most likely gets wrong

1. Letting the hero hit a hidden Brute (it is invisible and untouchable in states 5, 6, 7, 8, 21 before clip 82).
2. Treating the Brute as a rusher. It holds between 9 and 17 units and attacks from range 10 to 12 after a short approach; back-stepping is slow (6.05 per second).
3. Giving the roar damage or a cooldown. Slot 3 is a 148-tick pose with a zero cooldown and no damage; it is chosen first at 9 percent per tick.
4. Making the slam hit like a swing at the club's reach. The window is weapon 3 (radius 20, height 20) and opens at s+96, with 100 damage and a knock of 14.
5. Always blocking. Row 169 blocks 75 of 100 swings, the other rows 25 of 100, once per swing, with a quiet period of 30 to 240 ticks, and a swing from behind never connects while it blocks.
6. Skipping the missing wind-ups. Slot 0 and 2 have only strike phases (slot 2 also a recovery), so a swing starts when the Brute is in range.

#### Test vector

Row 170 Brute, already in agro (t = 0 the setter tick), hero standing still 13.0 units in front, in front of the Brute. t = 1 set-up; the first choice from t = 2 at 57 percent per tick: 9 percent roar (slot 3), else 19 slam (slot 2), 24 grab (slot 1, needs d from 10 to 20 and arc 0.966), 24 club (slot 0). Take slot 0 at c = 2: the Brute walks in from 13.0 (0.2257 per tick on average; the clip's first keys carry less) and s = c + 18 with the hero 9.7 ahead. The club touches him on s + 44 = c + 62, 8.0 ahead: 25 plus the poison roll, then the clip finishes at speed 1.0: gate s + 94, end path s + 95 = c + 113; slot 0 cooldown redrawn int[60, 180]. He is then about 7.2 ahead, inside 9, so the Brute backs off facing him (6.05 per second) toward its desired distance while the recovery runs. Take slot 2 at c = 2: the same walk, s = c + 18, slam hit at s + 96 for 100 (knockback 14.0), end path s + 229. Roar chosen at c = 2: s = c + 1, end path s + 149. Over 600 ticks the Brute makes 2 to 4 attack choices (typically 3, about 1 in 11 of them a roar); a hero who stays loses up to 25 or 100 in each (the grab deals no damage).

#### Open questions

- Resolved (enemy sweep): grab timing. The strike state first runs on s + 1, where the choose step seizes the hero and requests clip 40; the release event is seen 92 ticks later: grab on s + 1, throw on s + 93; the throw tick sends the sequencer to its follow-through state, in which clip 6 plays on to its gate on s + 137, and the end path runs on s + 138 (no recovery clip with the grab flag; clip 5 is not played). A failed choose step: recovery clip 42 on s + 2, end path s + 80.
- Resolved: the thrown hero takes no damage; the grab path deals 0 damage on every row (bog and sewer creatures, Swamp Tentacle grab).
- The slam volume's geometry (weapon 3 radius 20, height 20 centred on the anchor of attachment point 2). Resolved by the Weapon reach table: the volume points forward and about 24 degrees down and touches a level hero from 12.5 behind to 11.9 ahead of the Brute, with the hero's feet from about 24.5 below to 23.5 above the Brute's origin. Default if unresolved (rewrite choice): hit a level hero within those limits.
- Resolved (High): a hero shot is judged by the shot rules, not by the Blocking Angle (SPEC-0036, hero shot against a guarding target), so there is no facing test: a shot whose path meets the body is blocked 74 of 100 from any side (the missile-defence roll above).

### Minion Warrior (rows 204 to 210)

Row 204 is the summon of the Darkest Faerie (SPEC-0054, Minion AI: Minion Warriors, with the full swing and charge arithmetic). This guide adds the field behaviour and the deltas of rows 205 to 210.

#### Identity and tunables

| Item | Value |
|---|---|
| Records | Monster type 82, variants 0 to 6 (rows 204 to 210), name "Minion Warrior". Clip tables: one set of tables for variants 0 to 5 (they differ only in sound words), a different table for the one row-210 record (Edge cases). Placements: row 204 38 on disc (16 summon-reserved, key 2864; 12 in play, the other four are in the unreached pack 1349), 205 8, 206 9, 207 7 (2 in play), 208 8, 209 36, 210 1 |
| Class and approach | Class 17; approach routine 4 (strafe); Can fly 0 |
| Hit points, body | 100; radius 1.25, height 3.0, weight 5.5; attack-manager weight 12; hostile; Display in default 0; wait-in-line radius 10 |
| Notice | View cosine 0.92388, awareness 80, timer 30 (cycle 32), near range 10, far range 30, chance 90 at the near end and 30 at the far end; search timer 120 to 240 (unused); socialize flag 1 (below) |
| Turn | Hold aim weight 1.0 |
| Agro bands | Strafe band 12.0 to 20.0, desired distance 12 + 8 f (13.6 to 18.4) |
| Recovery after an attack | int[15, 60] |
| Defence | Missile look-ahead 60 ticks, dodge 100 (99 of 100 on every tick a shot is on course, so a shot from 15 units is dodged with probability 1 minus 0.01 to the power of 14), block 0, dodge clip 37 ticks; melee block 60 at or below (60 of 100) for all swing classes, then dodge 59, 39 or 29 of 100 for quick, normal, heavy; defence timer after a defence 0 to 0, so no open window follows a dodge. Roberta's wand cannot kill a Warrior (Act 2 encounters below) |
| Guard | Blocking Angle 0.92388 (same rule as the Brute) |
| Other | Damage Reduction 0, no steal, no projectiles; weapons 1 to 3 radius 3.0 height 2.0 |

Attack slots (slot 3 unused), identical on every row:

| Slot | Kind | Band | Chance | Arc | Range | Delay | Damage, knockback | Counter |
|---|---|---|---|---|---|---|---|---|
| 0 | melee | 3 to 10 | 60 | 0.9239 | 4.0 | int[30, 60] | 7, 1.0 | trigger 5 (blocked, L1 held), chance 25 |
| 1 | charge kind 2 | 10 to 17 | 50 | 0.966 | 8.0 | int[180, 300] | 7, 3.0 | none; charge distance 8 to 20 |
| 2 | melee flurry | 3 to 10 | 40 | 0.707 | 4.0 | int[120, 240] | 15, 3.0, unblockable | trigger 6 (hit reaction), chance 25 |

Differences between rows 204 to 210: only the element T (1, 2, 3, 4, 5, 6, 7) and no status on any slot; the status fields are all 0, so a Warrior's hit applies no status on any row; row 210 has T 7 (matched only by Nova). Rows 208 to 210 also differ in an unused word.

#### Animation ids and clips (rows 204 to 209)

Locomotion: strafe forward 28 -> clip 3 (6 keys, loops, 12.5 units per second), back 32 -> clip 4 (6 keys, 12.5 per second backward), sidesteps 29 and 30 -> clip 36 (6 keys, 12.5 per second sideways), hold 31 -> clip 2 (8 keys), walk 2 and 4 -> clip 37 (10 keys, 6.0 per second), idle 0 -> clip 0 (20 keys), sentry stand 7 -> clip 22 (40 keys, loops), sentry fidget 8 -> clip 23 (68 keys, one-shot, gate 268). Attacks: slot 0 B 34 -> clip 6 (13 keys, bit 0x1 on keys 7 to 9), D 36 -> clip 7 (10 keys); slot 1 B 39 -> clip 32 (6 keys, loops; the run, 12.5 per second), C 40 -> clip 11 (18 keys, bits 0x3 on keys 6 to 8), D 41 -> clip 9 (11 keys; on the disc but never played, because this charge takes no notice of the shield: the strike clip runs to its end and the hero only takes less damage; High); slot 2 B 44 -> clip 12 (30 keys, bit 0x1 on keys 4 to 6 and 19 to 22, bit 0x2 on keys 11 to 14). Reactions: hit 57 -> clip 21 (13 keys, gate s+49), melee dodge 55 -> clip 19 (10 keys, gate s+37), missile dodge 53 and 54 -> clip 20, block 56 -> clip 13 (15 keys, loops), block-hit cue 126 -> clip 14 (10 keys), death 58 -> clip 17 (27 keys, gate s+104). Field clips: look 16 -> clip 26 (43 keys, gate 168), lose interest 17 -> clip 27 (18 keys, gate 69), search 18 -> clip 35 (23 keys, gate 89), appear 82 -> clip 5 (20 keys, gate 77), disappear 81 -> clip 18 (20 keys, gate 77), emerge 10 -> clip 5. Absent: 33, 35, 37, 38, 42, 43, 45 to 47 (phase ids) and the dodge shortcuts of the flyers.

#### Wake and start

Shared rules. The Warrior's own numbers: standing hero (F1 0.7) band edges 7.0 and 21.0; chance 90 at 10 and 30 at 30, 96 at 8; p per 32-tick cycle = 0.8 x (chance - 1) / 100 (0.76 at 8 units), halved outside the 22.5 degree cone; decloak with clip 82 (gate 77), agro at the gate, first choice two ticks later. A state-6 patroller notices while it walks and then stops where it is. State 8 wakes at the emerge distance x F1 (40 on 5 records, four of them with cue word 1; 20, 15, 10, 1, 0); the emerge clip is 10 (gate 77). Socialize: all Warrior rows have the socialize flag with talk range 120 to 180 ticks, quiet range 420 to 480; a chat needs a partner within the sum of the two pair radii (20.0 on a Warrior; the 5.0 is not read), on the same navmesh (Socialize, shared section; SPEC-0038 Behavior 10).

#### State table (agro)

| State | Action id and clip | Keys | Gate and exits |
|---|---|---|---|
| Hold (inner 10) | 31 -> clip 2 | 8, loops | hold timer int[60, 180], then hold, left or right circle; d > 20 gives approach; d < 12 gives back off |
| Approach (inner 7) | 28 -> clip 3 | 6, loops | 12.5 per second (0.2083 per tick); ends when d < desired |
| Circle left / right (inner 8, 9) | 30 / 29 -> clip 36 | 6, loops | 12.5 per second sideways; a wall contact ends it with a lock of 120 ticks |
| Back off (inner 11) | 32 -> clip 4 | 6, loops | 12.5 per second backward; ends when d > desired |
| Slot 0 swing | 34 -> clip 6 | 13 | window s+28 to s+39, hit at s+28; gate s+49; end path s+50 |
| Slot 1 charge | 39 -> clip 32, then 40 -> clip 11 | 6 (loops), 18 | run until d < 8.0 or the drawn distance; C requested on sC (the tick after the run ends); window sC+24 to sC+35, hit on sC+24 (sC+25 for a hero 8.0 to 8.5 ahead); gate sC+69; end path sC+70 |
| Slot 2 flurry | 44 -> clip 12 | 30 | hits at s+16, s+47, s+77 (the second window is tested from s+45, but its weapon first touches a hero parked at the 2.425 chase stop on s+47); gate s+116; end path s+117 |
| Melee dodge (outer 5) | 55 -> clip 19 | 10 | gate s+37 |
| Missile dodge (outer 6) | 53 or 54 -> clip 20 | 10 | gate s+37 |
| Block (outer 7) | 56 -> clip 13 | 15, loops | while the hero swings; block-hit cue 126 -> clip 14 once |
| Hit reaction kind 0 (outer 10) | 57 -> clip 21 | 13 | gate s+49 |
| Dead | 58 -> clip 17 | 27 | gate s+104, 0.95 at s+100 |

#### Chooser, movement, windows, defence

Identical to SPEC-0054's Minion AI for row 204, with the field start replacing the summon start: strafe archetype (hold 31, forward 28, back 32, sidesteps 29 and 30 at 12.5 per second, lock of 120 ticks after a wall contact); slot test order 2, 1, 0 (39 percent, 49 percent, 59 percent per tick; slot 1 needs d from 10 to 17 and a route); slot 0 hit at s+28 for a hero up to 6.0 ahead (s+29 to s+33 from 6.5 to 10.5, farther than the 4.0 at which the swing starts; gate s+49, end path s+50, 7 damage, knockback 1.0, blocked D at s+29 to gate s+66); slot 2 hits at s+16, s+47, s+77 for 15 each (unblockable; gate s+116, end path s+117); slot 1 runs clip 32 until the hero is within 8.0 or the drawn charge distance (8 to 20) is covered, then C (requested on sC): hit at sC+24 for 7 and knockback 3.0 (sC+24 for a hero 2.0 to 7.5 ahead when C starts, sC+25 at 8.0 to 8.5, sC+26 at 9.0 to 9.5), gate sC+69, end path sC+70. Hit reaction kind 0 (clip 57, 49 ticks); counters: slot 2 each tick of a reaction at roll below 25 (25 of 101); slot 0 after a blocked swing with L1. Melee defence is rolled once per hero swing at the start of the swing: block at or below 60, then dodge below 59, 39 or 29; no waiting time after a defence. Hero shots meeting the body inside 60 ticks are re-rolled on every tick and dodged at 99 of 100 each time (practically always).

Movement table (rows 204 to 209; ground; radius 1.25; ground turn 1.0; strafe band 12 to 20):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home, wait in line | root | 2 or 4 (10) | 0.100 | 6.01 | steer | arrival 0.5, notice |
| Approach (inner 7), above 20 | root | 28 (6) | 0.208 | 12.50 | steer | d below the drawn desired 13.6 to 18.4 |
| Hold (inner 10) | none | 31 | 0 | 0 | aim 1.0 (snap) | after int[60, 180] ticks: stay, circle 8 or circle 9 |
| Circle (inners 8 and 9) | root, sideways | 30 (inner 8) or 29 (inner 9), 6 keys | 0.208 | 12.50 | side gait (SPEC-0038 Behavior 51, items 6 and 7) | hold count, the blocked flag (lock 120), d above 20, d below 12 |
| Back off (inner 11), below 12 | root, facing away from the point steered to | 32 (6) | 0.208 backward | 12.50 | steer, back gait | d above desired or blocked |
| Charge (slot 1) | root | 39 = clip 32 (6) at slot speed 1.0, then C | 0.208 | 12.50, then C lunges 8.22 over 72 ticks | none (straight) | within 8.0 of the hero or the drawn 8 to 20 covered |
| Hit (reaction kind 0) | root | 57 (13) | | back 6.08 over 52 ticks | snap to attacker | gate (49 ticks) |
| Dodge 53 / 54, 55 | root | (10) each | | side 7.67 over 40; back 7.97 over 40 | | gate |
| Slots 0 and 2 | root | 34 (13), 44 (30) | | forward to the chase stop, 2.42 from the hero | none: no slot of this kind turns once its strike clip runs | gate |
| Confused (outer 11) | root | 69 (40, loops) | 0.0187 | 1.12 | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Return to the default state (state 23, clip 81) | root | 81 (20) | | back 8.81 over 80 ticks | kept | end, then the default state |
| Victory pose (state 10; only after its own blow left the hero at 0 health) | none | 73 -> clip 16 (30 keys, a looping clip) | | 0 | kept | the 0.99 test passes 116 ticks after the request, in the first round of the loop; then the row above |
| Corpse | root | 58 (27) | | back 3.36 over 108 ticks | facing kept | timer 4 ticks: a held slide of about 2 ticks at 0.084 |

The drawn desired distance (13.6 to 18.4) changes only after a normal attack choice, not with time. A Warrior that drew more than about 17 stops outside its charge band (10 to 17), stands and circles there, and does not attack a hero who stands still; it attacks again when the hero comes nearer (High for the rule, Medium for how often it is met). Drawing a new distance at every hold is a port mistake.

The Warrior's rush and keep-distance ids (20 to 26) are missing; they are never requested by its strafe archetype. The record of pack 1269 (developer showroom) has a different table and is not in play.
#### Sounds and clip effects

Block 377. 34 -> 3 (swipe); 40 -> 4 (big swipe at the end of the charge; the run itself is silent); 44 -> 5 (claw flurry, one cue for the three strikes); 36, 41 and 57 -> 6 (hurt; also when the hero blocks its swing); 58 -> 7 (dies); 81 -> 1 (vanishes); 10 and 82 -> 0 (appears). The missile dodge 53 plays cue 0; its mirror 54 and the melee dodge 55 do so only on row 204. The one row-210 record has only 18 -> 0, 57 -> 6 and 58 -> 7 among the ids it plays.

Clip effects: swing trails on 34 (0 to 0.90, first weapon) and 44 (first weapon 0 to 0.30, second 0.30 to 0.60, first 0.70 to 1.00); 82: 1646 from the start; 10: none; 81: 1654 at 0.83; 58 at 0.90: 1623, 1625, 1628, 1624, 1626 on rows 204 to 208, and 1627 at 0.85 on row 209. Row 210 shows none of these.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Rows 204 to 209; High. The hit ticks stated above are authoritative; the window columns below are the ticks on which the weapon volume is live.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 0 (B, clip 6) | w1 (3.0 x 2.0) | s+28 to s+39 (s+28 to s+39) | 0.7 to 3.7 / -0.5 to 3.8 / -2.2 to 1.3 | -2.3 to 7.4 | 0.9 to 10.4 | -5.2 to 4.2 |
| 1 (C, clip 11) | w1 (3.0 x 2.0) | sC+24 to sC+35 (sC+24 to sC+35) | 0.7 to 3.7 / 0.6 to 3.4 / -1.5 to 0.4 | -1.4 to 7.2 | 2.6 to 11.1 | -5.1 to 6.6 |
| 1 (C, clip 11) | w2 (3.0 x 2.0) | sC+24 to sC+35 (sC+24 to sC+35) | 0.8 to 4.0 / 0.2 to 3.3 / -0.3 to 1.9 | -2.0 to 7.4 | 1.6 to 11.3 | -6.1 to 6.3 |
| 2 (B, clip 12) | w1 (3.0 x 2.0) | s+16 to s+27 (s+16 to s+27) | 0.0 to 2.4 / 0.5 to 2.3 / -2.4 to 1.9 | -2.5 to 6.0 | -0.6 to 7.7 | -4.6 to 3.9 |
| 2 (B, clip 12) | w2 (3.0 x 2.0) | s+44 to s+59 (s+44 to s+59) | -1.9 to 3.0 / 0.7 to 2.7 / -2.6 to 2.8 | -4.6 to 6.7 | -1.2 to 10.6 | -3.5 to 3.8 |
| 2 (B, clip 12) | w1 (3.0 x 2.0) | s+76 to s+91 (s+76 to s+91) | -0.6 to 2.7 / 0.6 to 2.3 / -2.0 to 2.3 | -3.2 to 6.4 | 2.3 to 12.3 | -4.1 to 4.3 |

#### Hero actions against this enemy

| Hero action | What the Warrior does |
|---|---|
| Walks up to a hidden Warrior | Notice roll once per 32 ticks (p about 0.76 at 8 units); then 77 ticks of clip 82 before the first attack |
| Hits it during clip 82 | Doubled damage, agro at once |
| Swing from the front (inside 8.0) | 60 percent block (no damage), else dodge 59, 39 or 29 percent |
| Power attack | Not blocked or dodged |
| Roberta's shots | Dodged on every tick a shot is on course (99 percent per tick: practically every shot), with no open window; only a shot that lands before it is in agro (during clip 82 or 81), or while a landed hit keeps it in its 49-tick reaction, hurts it; a stream of dodged shots also keeps it from swinging (a dodge abandons a swing) and costs her no magic |
| Stays at 10 to 17 units | Charge (7 damage, knockback 3.0) at 49 percent per tick, then melee flurries when it is close |
| Retreats beyond 20 | The Warrior walks in with clip 28 (12.5 per second) to 13.6 to 18.4 units |

#### Edge cases for implementers

- **The one row-210 record** (Western Brightvale, region 887, default state 5, key 2866) has a different clip table: it has no strafe forward 28, hold 31 or back 32 (a request of a missing id starts clip 0, the idle loop, so it plays the idle clip and does not move), but it has 21 (clip 3), 23 and 26 (clip 4), 29 and 30; slot 1 has a 30-key wind-up A (id 38, clip 8, gate 116), no run clip B (so the charge goes straight to its end state) and a recovery E (id 42, clip 10, 25 keys, gate 96); slot 0 and slot 2 are the same as the others. It also has no appear id 82 and no disappear id 81: a notice pass in state 21 takes it to agro on that tick with no decloak clip, and its return through state 23 plays clip 0 (High). Result: this Warrior circles and swings when the hero is in range but never approaches or backs off.
- The Illusen's Glade patrols (5 records on path index 4) and the Meridell Plains patroller (path index 8) are hidden while they walk; the scripted event in Illusen's Glade runs the invisibility-off command on named entities.
- A summoned Warrior (key 2864) starts in state 21 playing 82 (SPEC-0054); a field Warrior has a wake of its own.
- Row 206's patroller on group 8 pauses 120 to 480 ticks at each point.

#### What a port most likely gets wrong

1. Showing patrolling Warriors. They are invisible while hidden.
2. Giving rows 205 to 210 a status or a different damage; only the element changes.
3. Attacking at 20 units. The Warrior holds at 12 to 20 and attacks from 3 to 10 (melee) or charges from 10 to 17 only when the hero is within 15 degrees of dead ahead.
4. Applying the block roll as "below": it is at or below (60 of 100) while the dodge is strictly below (59, 39, 29 of 100).
5. Wake distance from the hero standing: a hero in state 1 shrinks the emerge distance to 0.7.

#### Test vector

Row 205 Warrior in state 7 (+0xC4 = 0), hero standing still 8.0 units away inside its 22.5 degree cone, hero in action state 1. The notice check can pass only on the tick the 32-tick awareness cycle shows 0 (the first such tick falls within the first 32 ticks); at 8 units the chance is 96, so p = 0.8 x 0.95 = 0.76 per cycle; on a pass the setter gives state 21 and the same tick's second roll (p again) requests 82, otherwise clip 16 (168 ticks) then clip 17 (69 ticks) unless a later cycle passes. Taking a pass at tick T with a second pass at T: 82 requested on T, agro at T + 77, set-up T + 78, first choice T + 79 at distance 8 (slot 2 39 percent, else slot 0 59 percent, so 75 percent per tick). The Warrior then closes the 4 units to its 4.0 reach at 0.2083 per tick, so for a choice on T + 79 the strike clip is requested on T + 101: slot 0 hits on T + 129 (end path T + 151), slot 2 hits on T + 117, T + 148 and T + 178 (s + 16, s + 47 and s + 77; end path T + 218); either attack leaves it 2.42 from the hero, far inside 12, so after the end path it backs off facing him (12.5 per second); a Warrior that picks neither on T + 79 backs off to 12 to 20 units (clip 32 backward, 12.5 per second) and uses the charge. In 600 ticks after the decloak the Warrior makes 2 to 5 attack choices; damage per choice 7, 7 + 15 x 3 or 15 x 3. Charge: from 12 to 17 units at 49 percent per tick with the hero within 15 degrees of dead ahead: B (clip 32) at 12.5 per second until the hero is within 8.0, then C on the next tick (sC): hit 7 at sC + 24.

#### Open questions

- Resolved (High, flag checked on rows 204 to 210: flag 1, pair values 20.0 and 5.0; proactive (open close-out)): the Warrior rows carry the socialize flag, so the shared Socialize rules apply to them unchanged (peer test and pair radii as in Socialize above and SPEC-0038 Behavior 10; talk range 120 to 180, quiet range 420 to 480). A chat with a Warrior needs a scanning common enemy in state 5, 6 or 7 (of any kind; it need not have the flag) on the same navmesh within the pair-radius sum; the Warrior picked may be hidden in state 8. The earlier default of "no socialize effect" is withdrawn.
- The geometry of the weapon volumes (3.0 by 2.0 on attachment points 0 to 2). Resolved: the general rule of the shared field behaviour. The distances are in the Weapon reach table. Stand-in only for a port without attachment frames (rewrite choice): a window tick hits a level hero inside the "at the tick" range of the slot's row (for example 2.3 behind to 7.4 ahead for slot 0).
- Resolved (D690, High for the rule): first state-21 step of a summon created on tick Q. The block's characters are updated once per tick in slot order, each slot being tested for "bound" at the moment its turn comes, and a summon is bound into the lowest-numbered free slot of the summoner's own block (the first slot whose bound word is 0, provided the wanted record is not already bound). So the summon's first update, with its first state-21 step, runs on the same tick Q when its slot number is higher than the summoner's slot, and on tick Q + 1 when it is lower. Which of the two applies is fixed by which slots the block's other characters occupy at that moment; a port that keeps the block's six slots and the lowest-free-slot rule reproduces it exactly. Default if a port does not model slots (rewrite choice): Q + 1 (a one-tick error at worst).
- Whether the row-210 record's missing ids are an intended design or a leftover table. Default if unresolved (rewrite choice): reproduce the missing clips (the Warrior idles in place).


## Shadowglen Plants

Six monster rows make the five plant kinds of Shadowglen Woods, Shadowglen Burrows and a few farm-side areas: the Flower Monster (two builds: a walking melee plant, row 147, and a rooted spitter, row 149), the Poison Flower Monster (row 148), the Spore Monster (row 221), the Plant Gunner (row 220) and the Plant Monster (row 219). All six run the common-enemy think routine of SPEC-0038 (class 17). This section gives, for each kind, everything a rewrite needs on top of that spec: the row values, how the kind starts from each default state, which animation plays for each state, tick counts, the attack chooser, defence and counters, summons, death, test vectors and open points. Confidence: High for the row values, the clip tables, the attack arithmetic, the chooser, defence and counter rules, the summon rule and the start from state 8; High for the wander, patrol and sentry states; High for weapon reach and the Plant Monster grab; High for the hidden Poison Flower Monster's drift.

Time and notation are as in SPEC-0063: ticks are 1/60 s; s is the tick in which the attack sequencer requests a clip; "gate" is the number of ticks after the request tick on which the clip's 0.99 progress gate first passes; a phase whose animation id has no clip in the kind's table is skipped in the same tick; int[a, b] is a closed integer draw; a roll "below N" from int[1, 100] passes on N - 1 of 100 values (so "chance 50" is 49 %). Every plant clip has speed byte 2 (4 ticks per key at play rate 1.0) except the Plant Monster family's backward walk (speed byte 1, 2 ticks per key).

### Family facts shared by all five kinds

#### Rows at a glance

| Kind | Row | Type / variant | Spawn key | Clips in the set | HP | Approach | Body (radius / height) | Weight (attack manager) | Target type T | Death timer |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Flower Monster, melee | 147 | 68 / 1 | 620 | 23 | 23 | 1 (rush) | 2.5 / 3.0 | 12 | 4 | 300 |
| Poison Flower Monster | 148 | 68 / 2 | 621 | 23 | 25 | 1 (rush) | 2.5 / 2.0 | 12 | 2 | 300 |
| Flower Monster, spitter | 149 | 69 / 0 | 619 | 7 | 16 | 3 (keep) | 1.0 / 5.0 | 1 | 2 | 10 |
| Plant Monster | 219 | 85 / 0 | 1621 | 24 | 50 | 1 (rush) | 3.5 / 7.0 | 5 | 4 | 300 |
| Plant Gunner | 220 | 85 / 1 | 1622 | 24 | 35 | 3 (keep) | 3.5 / 7.0 | 5 | 2 | 300 |
| Spore Monster | 221 | 85 / 2 | 1623 | 24 | 35 | 1 (rush) | 3.5 / 7.0 | 5 | 2 | 300 |

The spawn key is the character kind key in the placement record (+0xAC). The Spore Monster's lobbed summon asks for key 619, the spitter build of the Flower Monster. The melee build has key 620 and no summoner ever asks for it. All six rows: class 17, hostile, Display in default 1, can fly 0, no map search, no anger rule, no ghost phase, no reanimation, no distance hide, no socialize timers, Damage Reduction 0, steal fields unused, drop fields as the placement says. The animation table of every record has 166 entries. A target type of 4 makes the kind immune to stun (the Water Mote), a type of 2 makes it immune to poison (the Leaf Mote); neither matters for the hero's plain swings.

#### Notice, search and defence values

| Kind | View cone cosine | Awareness percent | Awareness timer (ticks) | Notice band near / far | Chance at near / far | Sight-line test | Search timer (ticks) | Turn weight of the hold |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Flower Monster, melee (147) | 0.707 | 75 | 30 | 3.5 / 50.0 | 70 / 10 | required | 0 to 0 | 1.0 |
| Poison Flower Monster (148) | 0.707 | 75 | 30 | 3.5 / 50.0 | 70 / 10 | required | 0 to 0 | 1.0 |
| Flower Monster, spitter (149) | 0.707 | 100 | 60 | 1.0 / 10.0 | 90 / 10 | not needed | 0 to 0 | 1.0 |
| Plant Monster (219) | 0.9239 | 100 | 30 | 5.0 / 100.0 | 70 / 25 | required | int[60, 239] | 0.7 |
| Plant Gunner (220) | 0.9239 | 100 | 30 | 5.0 / 100.0 | 70 / 25 | required | int[60, 239] | 0.7 |
| Spore Monster (221) | 0.9239 | 100 | 30 | 5.0 / 120.0 | 70 / 25 | required | int[60, 239] | 0.7 |

| Kind | Missile look-ahead and defence hold (ticks) | Missile dodge / block | Melee block (quick, normal, heavy) | Melee dodge (quick, normal, heavy) | Defence timer after any defence |
| --- | --- | --- | --- | --- | --- |
| 147, 148 | 60 | 100 / 0 | 0, 0, 0 | 75, 50, 30 | int[60, 240] |
| 149 | 0 | 0 / 0 | 0, 0, 0 | 0, 0, 0 | 0 (no defence) |
| 219 | 60 | 25 / 0 | 0, 0, 0 | 90, 80, 75 | int[15, 45] |
| 220 | 60 | 25 / 0 | 0, 0, 0 | 40, 25, 10 | int[15, 45] |
| 221 | 60 | 25 / 0 | 0, 0, 0 | 40, 25, 10 | int[60, 120] |

Blocking Angle is 0 on rows 147 to 149 and 0.924 on rows 219 to 221, but no plant has a block chance above 0, so no plant ever guards and the angle never matters. No plant has an attack that can be blocked by anything but the hero's guard.

#### Where each kind is placed and what default state it starts in

The default-state word (record u16 +0x84) decides how a placed plant behaves until it meets the hero: 5 wander, 6 patrol, 7 sentry at its post, 8 hidden at home until the hero comes near. Counts below are the placements in shipped areas (the unreached test pack is left out). Placements come in pairs of regions (two copies of the same field), so about half of each count is present in one play of an area; for the Spore Monster the copy is chosen by the Growth Pod side quest and the act decides which fields exist (its section, Placements).

| Kind | Hidden (8) | Wander (5) | Patrol (6) | Sentry (7) | Summon-reserved (start in agro) | Main places |
| --- | --- | --- | --- | --- | --- | --- |
| Flower Monster, melee (147) | 43 | 2 | 16 | 0 | 0 | Shadowglen Burrows 20 hidden and 12 patrol; Shadowglen Woods 17 hidden and 2 wander; Woods transition 6 hidden and 4 patrol |
| Poison Flower Monster (148) | 3 | 0 | 0 | 0 | 0 | Shadowglen Woods |
| Flower Monster, spitter (149) | 100 | 1 | 0 | 3 | 85 | Woods 79 hidden and 80 reserved; Steppe Plateau 12 hidden; Ellis Family Farm 5 hidden and 3 sentry; Farm Road 4 hidden, 1 wander and 5 reserved |
| Plant Monster (219) | 0 | 0 | 1 | 0 | 0 | Shadowglen Woods |
| Plant Gunner (220) | 0 | 0 | 6 | 0 | 0 | Shadowglen Woods |
| Spore Monster (221) | 0 | 2 | 6 | 9 | 0 | Woods 2 wander, 6 patrol, 8 sentry; Farm Road 1 sentry |

Every Spore Monster region (all 18) holds exactly five summon-reserved spitter records (key 619, default word 5, no drop, alarm group none, position (0, 0, 0)); those 90 records (85 in the 17 regions that can be played; one region of the 18 belongs to the unreached test pack) are the only reserved spitters on disc, and no other region and no world's own character block holds any. They are bound only by the Spore Monster's lobbed shot (below) and then start in agro, not in state 5. The default word 5 of a reserved plant matters only after it has lost the hero. A region's block also holds its ordinary records (the Spore Monster itself and the neighbouring plants), and a region loaded into a script slot with the keep flag, as every Spore region is, keeps at most 6 characters bound at once; reserved plants count against that limit (see "Seed spawn, step by step", step 8, and the per-region table there).

Emerge distances of the hidden plants (record f32 +0xC0, in world units, before the hero-state factor): melee Flower Monster 10.0 on 24 records, 15.0 on 1, 20.0 on 10, 30.0 on 2 and 45.0 on 6; Poison Flower Monster 10.0 on all 3; spitter 10.0 on 2, 15.0 on 30, 20.0 on 12, 30.0 on 1, 40.0 on 25, 50.0 on 14, 60.0 on 12 and 70.0 on 4.

Alarm groups (record byte +0xB7, 255 = none): 32 of the 43 hidden melee Flower Monsters, 37 of the 100 hidden spitters and none of the Poison Flower Monsters or the other three kinds are in a group. Group members wake together (below).

#### Starting from each default state

All start states share the think loop of SPEC-0038 Behavior 1: at creation the loop runs the setter with 8 when the default word is 8 and otherwise with 0; the first pre-step then runs the setter with the default word. A record bound by a spawn-by-key request skips all of this and takes agro (class state 19) at once.

**State 8, hidden at home (all hidden plants).** Home is the record position (the character's placed position; it is rewritten from the character's position whenever the character is released alive by streaming, except for default state 7, see below). The think loop's state-8 handler: when the plant is within 0.35 of home it stands and requests the hide pose (animation 9, or 128 to 131 by the record's +0xC8 selector, which is 0 on every plant, so 9); otherwise it walks home with gait 0. A plant that was never moved is therefore always standing in its hide pose. The pre-step wake test runs every tick: sub-state 0 compares the horizontal-or-3D distance to the hero (open question 5) with the emerge distance times F1, F1 being the hero's action-state factor (SPEC-0038 Behavior 18: 0.7 for the idle state 1, 0.75 for states 2 and 5, 1.5 for 3 and 9, 1.75 for 4, 6 and 10, 0.5 for 21, 22 and 41, 0.3 for 23, and 1.0 for any other state). Below the threshold it sets sub-state 1. On the next tick sub-state 1 requests the emerge animation (id 10, 165 for a flyer, or 133 to 136 by the selector, which is 0 here): if the table has no clip for it the plant takes agro on that same tick, otherwise it plays the clip and sub-state 2 takes agro when the clip's gate passes. Let a be the tick of the distance test. The request is on a + 1, class state 19 on a + 1 + G (G is the emerge gate), the first agro-machine tick on a + 2 + G (it only sets the outer sub-state) and the first normal attack choice on a + 3 + G (High). A hit on a hiding plant skips all of this: the take-hit doubles the damage, takes agro and starts hit reaction kind 0 at once. Two melee Flower Monster records are the exception: their cue word is 0 (every other hiding plant has 1), so while they wait they are not drawn and cannot be hit, and only the distance test or their group wakes them (High). A group wake (below) also skips the distance test.

Emerge gates: melee Flower Monster: animation 10 is clip 18, 35 keys, G = 136. Spitter: animation 10 is clip 2, a one-key loop, G = 3 (so it is in agro 4 ticks after the test). Plant Monster, Plant Gunner and Spore Monster are never hidden. The Poison Flower Monster has no clip for animation 10: it takes agro on a + 2.

**State 5, wander.** The plant picks a goal, walks to it, optionally rests, and repeats. Every tick: a rest timer (T1) and a fidget counter (T2) are counted down as below; if no goal is held, one is chosen: when the record's +0xBC float is below 0.1 the goal is the centroid of a random triangle of the plant's navmesh; otherwise the goal is home + (u, 0, v) with u and v each an integer drawn from 0 to trunc(+0xBC) - 1 minus half of +0xBC, accepted if it lies on the navmesh, else moved half the way toward the plant (up to 10 tries, then home). While T1 is below 1 the plant walks toward the goal (gait 0 of state 5: animation 2) and tests arrival: the horizontal distance to the goal below 0.5, or the blocked flag with the stuck counter at 120, or no route. On arrival the goal is dropped and a roll int[1, 100] below the record's +0xC8 starts a rest: T1 = int[+0xC0, +0xC4] and T2 = a second draw of the same range (both words are read as integers here; the order of the two ends does not matter). While T1 is 1 or more the plant stands: it plays the idle pick (animation 0) and, whenever T2 has run out and the table has animation 3, plays animation 3 once as a fidget, then redraws T2. So a rest is idle, fidget, idle, fidget until T1 ends. With +0xC8 = 0 (the two melee wander records) the roll never passes: the plant walks from goal to goal without stopping. Values: melee Flower Monster 2 records, +0xBC = 128.0 (a square 128 on a side around home), no rests; spitter 1 record, +0xBC = 50, rests with chance 4 % (+0xC8 = 5) of int[30, 60] ticks; Spore Monster 2 records, +0xBC = 10, rest chance 49 % (+0xC8 = 50) of int[60, 300] ticks. Wander speed is the root travel of animation 2: 2.97 units per second for the melee Flower Monster (clip 0), 3.92 for the Plant Monster family (clip 1); the spitter's animation 2 is a one-key pose with no travel, so a spitter in state 5 never reaches a goal (it stands in place).

**State 6, patrol.** The record's +0xB8 selects a path of the area (a path of the area's path list, SPEC-0006, Tagged tables); when it is outside the list the plant sets no route and steers toward entry 0 of the pack's entry list, idles there for good and never advances; if entry 0 lies off the plant's own navigation mesh, the off-mesh rule of SPEC-0056 applies instead (walk to the centre of the nearest triangle of its own mesh and pause there). No plant record on the disc has an invalid index: all 29 patrol records of the Flower Monster, Plant Gunner, Plant Monster and Spore Monster kinds (packs 1184, 1220 and 1225) name a valid path (Resolved D711, High; the only invalid patrol indices among all common-enemy records are the Lower Burrows Elite, SPEC-0065, and one Tentacle of the never-loaded test pack 1259) (High, raised D690 to match SPEC-0038 Behavior 49: the route is never installed, so the reached flag stays set after each arrival and each later walking tick draws a new pause; SPEC-0056, Path walk). The plant walks the path points in order (gait of state 6: animation 4), arrival tolerance 0.5 horizontal. The next point is the following one; at the last point a record with +0xBC = 0 wraps to point 0 (4 of the 16 melee Flower Monster patrols and 4 of the 6 Plant Gunner patrols), while a non-zero +0xBC (read as a whole number; the disc holds 1) turns the plant around and walks the route back and forth without repeating the end points: 12 melee Flower Monster patrols, the Plant Monster's one and the other 2 Plant Gunner patrols, and all 6 Spore Monster patrols. On arrival the plant pauses for int[+0xC4, +0xC8] ticks (a second draw of the same range is the fidget counter) with the same idle and fidget pattern as state 5 but the fidget animation is 6. Mid-walk pauses (chance +0xCC per awareness-cycle tick, length int[+0xD0, +0xD4]) exist in the routine but every shipped record has +0xD0 = +0xD4 = 0, so they never pause the plant. Pause ranges on disc: melee Flower Monster: no pause on 12 records, int[0, 5] on 2, int[3, 10] on 2; Plant Monster and Plant Gunner: int[120, 480] on 5 records and int[0, 240] on 2; Spore Monster: int[120, 480] on all 6. Patrol walk speed is the root travel of animation 4: 2.97 units per second (melee Flower Monster), 3.92 (Plant Monster family).

**State 7, sentry.** The plant stays at its post: if it is more than 0.5 from home it walks home (gait 0, animation 2) and does nothing else. At the post, a record whose +0xC4 is 0 (all shipped sentries) stands in animation 7 and counts a timer down; when the timer has run out it plays animation 8 once and then redraws the timer from int[60, 600] ticks and returns to animation 7 (the timer is 0 at creation, so a fresh sentry looks first). A non-zero +0xC4 would instead turn the plant toward the record's facing and hold animation 7. Sentries are the one kind of placement whose release keeps the disc position: a sentry that has been streamed out and back in is bound again at its record position.

**Notice from states 5, 6 and 7.** Each pre-step the plant runs the notice check of SPEC-0038 Behavior 3: one tick of each awareness cycle (the countdown is 0; the cycle is the awareness timer plus 2 ticks, so 32 ticks for the 30-tick rows and 62 for the spitter) draws roll A (at most the awareness percent) and, inside the band, roll B (below the interpolated chance, halved outside the view cone). The plant takes class state 2 (alerted search) on that tick. State 2 runs its handler on the same tick and repeats the notice test once more with fresh rolls (the awareness countdown has not moved yet). If that second test passes, the plant plays animation 18 when its table has a clip for it (melee Flower Monster: clip 17, 30 keys, gate 116, it hops forward about 3.8 units; spitter: clip 1, a 5-key loop, gate 19) and takes agro when that clip's gate passes (or at once when the table has no clip for 18: Plant Monster, Plant Gunner, Spore Monster). If the second test fails, the search timer decides: for rows 147 to 149 it is 0, so the plant is sent back to its default state on that very tick (the notice was a false start); for rows 219 to 221 it counts int[60, 239] failing ticks, during which the plant stands (animation 16, absent from the table, so the idle pick) and faces the last-seen point, and any later passing notice test takes agro at once; when the timer runs out the plant returns to its default state.

**Alarm groups.** Entering agro (by notice, wake or hit) posts a broadcast for the plant's group when the group byte is not 255. Every group member checks for a new broadcast on a timer reloaded with int[15, 45] ticks (a check every 16 to 46 ticks). A member in default-mode states 0, 3, 5, 6, 7 or 14 takes state 2 and requests animation 18 (the plant then plays that request's clip, or clip 0 of its set when the table has none, waits for its gate and takes agro); a member in state 8 plays the emerge animation 10 (taking agro at once when the table has none) and skips the distance test. So hitting or waking one plant of a group wakes the rest 0 to 46 ticks later (+ the emerge gate). Members of one group are not tied by distance. Groups on disc: melee Flower Monster groups 0, 1, 3, 7, 10, 11, 12 (the largest group, number 10, has 10 members in each copy of the large Burrows field and 1 more in each copy of the small one); spitter groups 1, 2, 3, 4, 7.

**Returning to the default state.** Leaving agro always runs the setter with 0 and then the default word: the leash (no route to the hero for 180 ticks with the walk waypoint 15 or more units from the hero), the lost-sight search (more than 120 ticks of search at the last-seen point with the sight line still blocked), and the search timeout of state 2. A hidden plant then walks home with gait 0 and, at 0.35 from home, takes its hide pose again; a wanderer, patroller or sentry goes back to its routine from wherever it stands. A plant that is released alive by streaming (hero farther than 280 units) is bound again at the position and facing it had, at full health, except the sentries, which return to their disc position.

#### Agro in one paragraph

All six kinds use the agro machine of SPEC-0038 Behavior 44 unchanged. The rush plants (147, 148, 219, 221) enter outer sub-state 1 with inner 1 (hold, faces the hero with the row's turn weight, animation 22); the keep-distance plants (149, 220) enter outer 3 with inner 4 (hold, aim blend 0.25, animation 25). The normal attack choice runs every agro tick in outer 1, 3, 4 and 11 with the recovery countdown below 1, and the counter choice runs every tick in every outer sub-state. The think-loop details that differ per kind are in the kind sections. Movement is only the root motion of the animation that plays, so a kind whose walk clips carry no root travel does not move (the spitter) and a missing animation id plays clip 0 with its root travel.

#### Death and drops (all kinds)

A killing hit sets base state 16; the death animation (58) plays once; the corpse stays until its death countdown (row +0x80) has run out after the clip passes progress 0.95 and then the streaming block releases it. Non-flying corpses sink 1/180 unit per tick once the countdown is more than 30 ticks into its run. Coin and item payout follows the placement's drop ordinal (record +0xB0; SPEC-0021) on the first death tick; summon-reserved spitters have ordinal -1 and pay nothing. A killed placement is remembered and never rebound (the plants have no reanimation). A summon-reserved spitter is the exception: its kill is not consulted when a summon looks for a record, so once its corpse is released its record is free and a later seed can bind it again (SPEC-0029 Behavior 31, Reuse of a reserved record).

| Kind | Death animation | Clip, keys, gate (0.99 / 0.95) | Total ticks from the killing hit until the corpse is released |
| --- | --- | --- | --- |
| 147, 148 | 58 | clip 8, 30 keys, 116 / 112 | about 413 |
| 149 | 58 | clip 4, 3 keys, 9 / 9 | about 20 (the 10-tick countdown ends before the sink starts) |
| 219, 220, 221 | 58 | clip 13, 33 keys, 128 / 124 | about 425 |

### Flower Monster

Two different enemies share this name. The melee build (row 147, spawn key 620) walks and fights in the Shadowglen Burrows and the Woods (High throughout). The spitter build (row 149, spawn key 619) is a rooted plant that lobs a slowing seed; it is the plant the Spore Monster summons and the most common enemy in the game (195 records, 90 of them reserved for summoning). The record's key and variant tell them apart; the screen name is the same. The two builds are given one after the other.

#### Flower Monster, melee build (row 147)

**Identity and tunables.** Type 68, variant 1; clip set of 23 clips shared with the Poison Flower Monster; the other values are in the family tables above (HP 23, radius 2.5, height 3.0, weight 12, target type 4). Rush band: hold while the distance is between 4.0 and 17.0; walk when above 17.0 (gait 2 above 34.0, the same clip as gait 0); back off when below 4.0 to the point 19.0 units behind the hero. Desired distance 4.0 + 13.0 f with f = int[20, 80] / 100 (6.6 to 14.4), drawn at creation and after every normal choice. Recovery after an attack int[15, 30]. Turn weight in the hold 1.0 (the plant faces the hero exactly on the first hold tick). Weapon volumes: weapon 1 radius 3.0 length 1.0; weapons 2 to 5 radius 5.0 with lengths 2.0, 3.0, 2.0, 2.0.

| k | Type | Band (strict) | Chance, per tick | Facing cosine above | Range | Cooldown draw | Speeds (wind-up, strike, recovery) | Damage / knockback | Status | Counter |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | melee, no use | 0 to 0 | 0 | 0.9239 | 13.0 | int[60, 120] | 1, 1, 1 | 7 / 0 | none | none |
| 1 | melee claw lunge | 0 to 20 | 50, 49 % | 0.9914 | 10.0 | int[120, 300] | 1, 1, 1 | 5 / 0 | none | none |
| 2 | melee slam | 0 to 9 | 50, 49 % | 0.0 | 7.0 | int[60, 240] | 1, 1, 1 | 10 / 0 | none | code 6, chance 50 |
| 3 | unused | | | | | | | | | |

Slot 0 can never be chosen: its band 0 to 0 is empty (the test is strict at both ends) and its chance is 0. Its animation (clip 1, 23 keys) exists but is unreachable. Counter code 6 on slot 2 fires during hit reactions.

**Animations (this kind's table).** Idle 0 is clip 12 (30 keys, loop). Walk in the wander and patrol states (ids 2 and 4) is clip 0 (15 keys, loop; 2.97 units per second). Rush walk 21 is clip 11 (13 keys, loop; 12.57 units per second, 10.89 units per cycle). Rush hold 22 is clip 6 (20 keys, loop, no travel). Back off 23, and the melee dodge 55, are clip 13 (13 keys, loop; 4.71 units per second backward, 4.08 units per cycle, gate 51). Missile dodge 53 and 54 are clip 14 (13 keys, one shot, gate 49; it side-steps 2.9 units). Hit reaction 57 is clip 10 (15 keys, gate 57; the plant is pushed 9.07 units backward over the clip). Death 58 is clip 8 (30 keys, gates 116 and 112). Emerge 10 is clip 18 (35 keys, no travel, gate 136). Hide 9 is clip 7 (one key). Search 16 is clip 16 (50 keys), alert 18 is clip 17 (30 keys, hops forward 3.77 units, gate 116). Fidget 3 is clip 9 (50 keys, gate 196). Victory 73 is clip 9. Ids 63 and 64 are clips 20 and 22.

**Start and wake.** See the shared section. Hidden records (43): the emerge distance is 10, 15, 20, 30 or 45 times F1, the emerge animation is clip 18 (G = 136), and the plant enters agro on a + 137. Patrol records (16, Burrows and the Woods transition) walk their path at 2.97 units per second and notice the hero as in the shared section: false starts are common because the search timer is 0 (the second notice test, same tick, fails 25 % of the time even inside the near edge). The two wander records (Woods, +0xBC = 128) roam a square 128 units wide at the same speed and never rest.

**Per-tick order.** As SPEC-0038 (Behavior 44, steps 1 to 5). Normal choice tests slot 2, then slot 1 (slots 3 and 0 never pass). The counter choice runs after it every tick, so during a hit reaction (outer 10) slot 2 gets a roll every tick (below).

**State table.** All gates are ticks after the request tick at play rate 1.0.

| State | Animation id -> clip | Keys | Gate | Exits |
| --- | --- | --- | --- | --- |
| Hidden (class 8) | 9 -> clip 7 | 1 | none | wake test, hit, group wake |
| Emerge | 10 -> clip 18 | 35 | 136 | agro |
| Rush hold (outer 1, inner 1) | 22 -> clip 6 | 20, loop | none | d below 4.0 to inner 2; d above 17.0 to inner 0 |
| Rush walk (inner 0) | 21 -> clip 11 | 13, loop | none | d below desired to inner 1 |
| Back off (inner 2) | 23 -> clip 13 | 13, loop | none | d above desired to inner 1 |
| Slot 1 claw | A 38 skipped; B 39 -> clip 3 (11 keys, travels forward 4.09 units); C 40 -> clip 4 (6 keys, 1.09 units) after a hit; D 41 -> clip 2 (15 keys, backward 9.09 units) when blocked; E 42 skipped | | B 41, C 21, D 57 | end path |
| Slot 2 slam | A 43 skipped; B 44 -> clip 5 (18 keys, travels forward 6.56 units); C, D, E skipped | | B 69 | end path |
| Melee dodge (outer 5) | 55 -> clip 13 | 13, loop | 51 | defence exit |
| Missile dodge (outer 6) | 53 or 54 -> clip 14 | 13 | 49 | defence exit |
| Hit reaction (outer 10, kind 0) | 57 -> clip 10 | 15 | 57 | outer 0 |
| Alert (state 2 after notice or group wake) | 18 -> clip 17 | 30 | 116 | agro |
| Dead | 58 -> clip 8 | 30 | 116 (0.95 at 112) | corpse released after 413 ticks |

**Attack chooser.** Slots are tested from the highest down and the first pass wins (SPEC-0038 Behavior 7): slot 2 when 0 < d < 9, the plant is facing the hero (cosine above 0), the slot cooldown int[60, 240] is spent and a roll int[1, 100] is below 50; then slot 1 when 0 < d < 20, facing cosine above 0.9914 (about 7.5 degrees), cooldown int[120, 300] spent and a second roll below 50. Both pass the charge rule (a route exists, or the slot is melee and d is under 10). Per tick from the hold band: d under 9: slot 2 49 %, else slot 1 about 25 % (74 % in all); d from 9 to 17: slot 1 49 %. Both slots then walk to their range first (state 0 pursues with gait 0 while d is above 10.0 for slot 1 or 7.0 for slot 2), so a claw chosen at d = 17 begins 36 ticks later, and a slam chosen at d = 8.5 begins 13 ticks later (the first keys of the walk clip are slow).

Claw (slot 1), s = first tick of state 1: B 39 requested on s. The weapon 3 window (B keys 8 to 10) is open on ticks s + 32 to s + 40 (the clip's gate passes on s + 41). One hit, 5 damage, on the first touching tick h: for a level hero straight ahead h = s + 32 when he is up to 7.0 ahead at s, s + 33 at 7.5 to 8.0, s + 34 at 8.5, s + 35 at 9.0, s + 36 at 9.5 to 9.8 (the usual end of a walk-in from outside the range) and s + 37 at 10.0. A hit goes to state 3, where C is requested on h + 1, its gate passes on h + 22 and the end path runs on h + 23 (s + 55 for h = s + 32, s + 60 for h = s + 37). A miss ends on s + 42. A hero guard blocking at facing dot at most -0.5 plays D (gate 57) and the strike still deals its reduced damage.

Slam (slot 2): B 44 requested on s, weapon 4 (B keys 8 and 9) open on s + 32 to s + 39, one hit of 10 on s + 32 for a hero up to 8.0 ahead (s + 33 at 8.5, s + 34 at 9.0, s + 35 at 9.5, s + 36 at 10.0, s + 37 at 10.5, s + 38 at 11.0, no touch from 11.5); with or without a hit the clip's gate passes on s + 69 and the end path runs on s + 70 (there is no C, so a hit just waits for the gate).

The end path sets outer 0, the recovery countdown int[15, 30] and redraws the slot cooldown. The plant moves while striking by the root travel of B: a claw that misses carries it forward about 4.1 units, one that hits about 2.3 (the follow-up clip cuts the lunge short), the slam about 6.6; it stops stepping 3.67 from the hero while in sequencer states 0 to 3 (SPEC-0038 Behavior 48). It does not turn during the claw or the slam: both keep the heading they start with. A slam therefore normally ends 3.67 from a hero who stood still, just inside 4.0, and the plant then backs off facing him (4.71 per second) toward its desired distance; a claw started near 10 ends about 7.4 away, inside the hold band, and the plant stands.

**Movement.** Rush outer 1 only: inner 1 holds and turns to the hero at weight 1.0; the plant walks at 0.2095 units per tick (12.57 per second); the first step comes one tick after the request. Back off walks backward at 4.71 per second while facing the hero. It never strafes. Wander and patrol speed 2.97 per second.

Movement table (row 147; ground; radius 2.5; ground turn 1.0; rush band 4 to 17, desired 6.6 to 14.4):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home; any missing id (20, 24 to 32, 127) | root | 2, 4 or clip 0 (15) | 0.0495 | 2.97 | steer | arrival 0.5, notice |
| Approach (inner 0) | root | 21 (13), 0.127 to 0.298 per tick inside the cycle | 0.2095 | 12.57 | steer | d below desired |
| Hold (inner 1) | none | 22 (20) | 0 | 0 | aim 1.0 | d below 4 or above 17 |
| Back off (inner 2), below 4 | root, facing away from the point steered to | 23 (13); the keys swing between 0.13 forward and 0.28 backward per tick | 0.0785 backward | 4.71 | steer, back gait | d above desired |
| Hit (reaction kind 0) | root | 57 (15) | | back 9.19 over the 56 passes before the gate pass (9.13 with the gate pass's finishing step) | snap to attacker | gate |
| Dodge 53 / 54, 55 | root | (13) each | | side 2.91 over 52; back 4.08 over 52 | | gate |
| Confused (outer 11) | root | 69 -> clip 19 (55, one-shot; frame-stored root, mode 0) | 0 to 0.042 inside the clip, then the last step 0.0836 doubled every tick once the clip has ended (SPEC-0005, Root step in modes 0 and 1) | 6.14 forward over 220 ticks (1.67), then 0.167, 0.334, 0.669 and so on per tick | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root | 58 (30) | | back 0.87 over 120 ticks, nothing held | kept | timer 300 |

**Sounds and clip effects.** Block 378 (High). 10 -> 7 (uproots, as it emerges); 18 -> 9 (alert); 2, 4 and 11 -> 0 (walk, loop); 69 -> 0 (confused, loop); 21, 23 and 53 to 55 -> 3 (hop: the rush walk, the back-off and all dodges); 39 -> 6 (claw); 44 -> 4 (slam); 57 -> 1 (hurt); 58 -> 2 (dies). Silent: the hold, the idle, the fidget, the search, the follow-up 40, the blocked claw 41 and the victory pose. Clip effects: 10 at 0.20 (about 28 ticks in): 1404; 21 at 0.20: 1405; 57 at 0.20: 1402; 58 at 0.95: 1407. The strikes have no swing trail and no shake.

**Hit and hurt windows.** Attack windows as above. The plant is hittable in every state except the dodges (outer 5 and 6) and base state 16. The hit-reaction clip restarts on every hit; each restart pushes the plant back by the clip's root travel (9.19 units over the 56 passes before the gate pass, 9.13 with the gate pass's finishing step; the plain 15-key sum is 9.07), so a chain of fast hits drives it backward without letting the clip finish.

**Weapon reach.** Conventions are those of "Weapon reach tables" in the shared field behaviour; High. The window columns are computed from the clips; where the timeline above names a window or a hit tick, that text is authoritative. The claw uses weapon 3 (radius 5.0, height 3.0) and the slam weapon 4 (radius 5.0, height 2.0), not weapon 1.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 1 (B, clip 3) | w3 (5.0 x 3.0) | s+32 to s+41 (s+32 to s+41) | 3.2 to 10.2 / 1.6 to 2.6 / -0.5 to 0.1 | -1.2 to 12.4 | -1.8 to 14.7 | -6.0 to 7.5 |
| 1 (C, clip 4) | w3 (5.0 x 3.0) | sC+1 to sC+7 (sC+1 to sC+7) | 3.8 to 11.2 / 1.5 to 2.5 / -0.1 to 0.2 | 1.8 to 15.4 | 2.7 to 15.4 | -6.5 to 7.0 |
| 2 (B, clip 5) | w4 (5.0 x 2.0) | s+32 to s+39 (s+32 to s+39) | 0.5 to 0.9 / 1.5 to 2.5 / -0.7 to -0.5 | -4.7 to 6.6 | -2.5 to 11.1 | -5.7 to 5.9 |

The claw reaches far: the weapon swings out to 10 to 11 ahead of the plant, so a level hero is touched up to 12.4 ahead on the strike clip. The follow-up clip (row C) also carries the window bit and would reach 15.4, but it only plays after a hit, in sequencer state 3, where a slot with its own follow-up clip runs no strike test: it never hits (High). The slam stays close to the body (the weapon is 0.5 to 0.9 ahead) and touches 6.6 ahead at most at the tick (11.1 measured from where the plant started, after its own travel). Slot 0 has no table because it can never be chosen.

**Defence and counters.** Melee dodge: once per hero swing, on the first plant tick that sees the swing (not in outer 10, in outer 2 only in sequencer states 0, 1 and 5), when the defence hold is below 1, the plant is within 8.0 units and 60 degrees of the hero's facing. The block roll never passes (chance 0). The dodge roll passes with 74 % (quick Tor sub-states 5 and 6), 49 % (normal 2, 3, 9) or 29 % (heavy 4, 7, 8, 12). On a dodge the defence hold is 60 ticks, clip 13 plays for 51 ticks (the plant backs 4 units, unhittable) and the exit sets the hold to int[60, 240]. Missile defence: any live hero shot whose next 60 ticks of path touch the plant's body is dodged with chance 99 % (first roll below 100), the hold is 60 and the exit sets int[60, 240]. Counter code 6 (slot 2): during every tick of a hit reaction (57 ticks) the counter choice finds slot 2 eligible when 0 < d < 9, the plant faces forward and the slot cooldown is spent, then rolls int[0, 100] below 50 (50 of 101): the slam starts at once, interrupting the reaction. A hit on a plant within 9 units therefore almost always draws a slam (about 1 - 0.505^k over k ticks).

**Hero actions against this enemy.**

| Hero action | Result |
| --- | --- |
| Swing at a hidden plant | Hittable (cue word 1) with the damage doubled; agro at once; no emerge; no dodge. Starting sword (stat A 4): 8, so HP 23 leaves 15. The two records with cue word 0 (one Shadowglen Woods resource, alarm group 7, emerge distance 20) are hidden while they wait and swings pass through them |
| Tor swing at a plant in agro, in front, hold below 1 | Dodged 74 % (quick), 49 % (normal) or 29 % (heavy), else 4 damage (finisher 8), hit reaction kind 0 with the push-back, slam counter next |
| Tor swing while the plant attacks (sequencer 2 to 4) | Not defended; hits; the hit cancels the attack without the end path |
| Tor power step with a Mote | Never defended; Water (stun) does not work (target type 4); Leaf poison works |
| Roberta shot | 99 % dodged when the hold is below 1 and the shot path meets the body; the first shot after a dodge is hit-eligible only once the hold (60) has run down |
| Hero standing still | Wakes a hidden plant inside emerge distance x 0.7; notices from the wander and patrol states by the band of the shared table |
| Hero guard | Reduces the plant's strikes; a blocked claw plays D |
| Killing a plant | 23 HP; death clip 8; corpse released after about 413 ticks; payout by the placement ordinal |

**Edge cases for implementers.**
- Slot 0 has a full set of numbers (damage 7, range 13) and a clip, and must still never be chosen: the strict empty band decides.
- The claw's 0.9914 cone needs the exact facing of the hold: the plant turns at weight 1.0 each tick, so it passes on the second agro tick.
- Hit reaction kind 0 interrupts any attack with no end path; the only wait left is the slot cooldown drawn at the choice.
- Both slot cooldowns are drawn twice (at the choice and at the end path).
- A false-start notice (search timer 0) returns the plant to wander or patrol with the notice cycle restarted (32 ticks).
- Hidden plants of one alarm group wake together within 46 ticks of the first agro entry (each at its own next group check).
- The back-off clip (13) is also the dodge clip; a dodging plant therefore moves exactly like a backing-off plant.

**What a port most likely gets wrong.**
1. Treating the Flower Monster as one enemy: rows 147 and 149 have different movement, attacks and defence.
2. Letting slot 0 fire (it is the only slot with a high base damage and a clip, but it can never pass).
3. Forgetting the 99 % missile dodge against Roberta.
4. Playing clip 0 for the missing phases (every slot has only a B clip; slot 1 also C and D).
5. Using 50 % instead of 49 % per tick and ignoring the 0.9914 cone of the claw.
6. Giving the plant ground speed by a row value; the walk is root motion of 12.57 units per second.
7. Making the search after a notice last: a false start returns the plant to its routine immediately.
8. Stopping the counter after one roll: the slam counter is rolled on every tick of the 57-tick reaction.

**Timeline test vector (hidden record, emerge distance 20.0, hero idle, 12.0 units in front, hero facing the plant).** Tick 0: wake test passes (12 below 20 x 0.7 = 14). Tick 1: animation 10 (clip 18) requested. Tick 137: class state 19. Tick 138: outer 1, inner 1, the plant faces the hero. Tick 139: first normal choice: slot 2 fails (d = 12 above 9), slot 1 passes with 49 % per tick: choice tick c = 139 + G with G geometric (mean 1.0). The plant walks in (0.2095 per tick on average, slower in the first keys of the clip): s = c + 16 with the hero 9.7 ahead; window from s + 32, first touch and hit on s + 36 (5 damage; the hero is hurt 36 ticks); C on s + 37; end path s + 59; recovery int[15, 30]. After the lunge the plant is about 7.4 units from the hero and holds, so slot 2 is eligible (49 % per tick) as soon as the recovery has run out; it first walks about 5 ticks to get within 7.0, so the slam starts about s + 80 to s + 96, hits on that start + 32 (10 damage), end path 70 ticks after its start. The slam leaves it 3.67 from the hero, so it then backs off at 4.71 per second. The slot cooldowns (claw 120 to 300, slam 60 to 240, both redrawn at each end path) let the next claw come no earlier than about s + 175 and the next slam no earlier than about s + 190. By tick 600 the hero has taken between 4 and 6 attacks (5 and 10 damage alternately), minus armour. A hero who is hit and then moves away more than 17 units makes the plant walk after it; it never leaves agro unless the leash or lost-sight rules fire.

**Open questions.**
1. Weapon reach geometry. Resolved: the general rule of the shared field behaviour (weapon 3 for the claw and weapon 4 for the slam, radius 5.0 each, against the hero's capsules; the anchor is wherever the clip puts the attachment frame), with the distances in the Weapon reach table above. Stand-in only for a port without attachment frames (rewrite choice): the claw touches a level hero from 1.2 behind to 12.4 ahead of the plant, the slam from 4.7 behind to 6.6 ahead.
2. Wake test: Resolved, horizontal (High; proactive (open close-out); batch question 1). Chooser: Resolved, horizontal (High): the choice, the notice test and the wake test all take their distance from the same helper, which zeroes the height difference before it measures.
3. First step latency of the walk after the choice (plus or minus one tick). Default: one tick.

#### Flower Monster, spitter build (row 149)

**Identity and tunables.** Type 69, variant 0; 7 clips; HP 16; approach 3 (keep distance): desired band 3.0 to 35.0 (desired = 3.0 + 32.0 f), retreat band 0 to 0; radius 1.0, height 5.0; weight 1; target type 2; hold turn weight 1.0 but the keep-distance hold aims at blend 0.25 per tick; recovery int[15, 30]; death timer 10. Awareness 100 percent, awareness timer 60 (cycle 62 ticks), notice band 1.0 to 10.0 (times F1), sight-line test skipped. No defence at all: it never dodges or blocks. One attack slot.

| k | Type | Band (strict) | Chance | Facing cosine above | Cooldown draw | Speeds | Damage | Projectile |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | missile, flight mode 1 (lob) | 3 to 60 | 100, 99 % | 0.9914 | int[60, 240] | 1, 1, 1 | 10 | launch speed 0.5, speed at the near edge 0.1, radius 1.0, status 3 (slow) 25, value 0, area 0 and 0, effects 1400, none, 1399, none, 1399, 1399 |

Slots 1 to 3 unused. Counter and charge: none.

**Animations.** Hold 25 is clip 0 (20 keys, loop). Keep-distance walk 24 and back 26 and the alert 18 are clip 1 (5 keys, loop, no travel). Idle 0 and all of 2 to 12 (including emerge 10 and hide 9) are clip 2, a one-key loop pose. Spit 34 is clip 5 (13 keys, one shot, release frame 6). Hit reaction 57 is clip 6 (20 keys, gate 77). Death 58 is clip 4 (3 keys, gate 9). Id 81 is clip 2 and 82 is clip 3. The table has no clip for 21, 22, 23, 55 or 53 and 54: a missing id plays clip 0, but none of those ids is requested by this kind's states. Because the walking and hold clips carry no root travel, the plant never moves.

**Start and wake.** Hidden records (100): emerge distance 10 to 70 times F1; the emerge animation is the one-key clip 2, so the plant enters agro 4 ticks after the test (class state 19 on a + 4, first agro tick a + 5, first choice a + 6). Sentries (3, Ellis Family Farm) stand at post; the wander record (Farm Road) tries to reach goals it can never reach and so stands; summon-reserved records start in agro (below).

**Per-tick order.** As SPEC-0038 Behavior 44: recovery countdown, guard reset, missile defence (never passes: no defence), melee defence (never passes), lost-sight test, normal choice (slot 0 only), counter choice (nothing to counter), distance-hide gate (off), outer sub-state switch, agro tail (route flag and leash). The lost-sight test and the leash can send the plant back to its default state; a plant that can see the hero from its fixed position does not.

**State table.**

| State | Animation id -> clip | Keys | Gate | Exits |
| --- | --- | --- | --- | --- |
| Hidden / sentry / wander / alert | 9, 7 or 8, 2, 18 -> clips 2, 2, 2, 1 | 1 or 5 | 3 or 19 | agro |
| Keep hold (outer 3, inner 4) | 25 -> clip 0 | 20, loop | none | d above 35 to inner 3 (walk, no motion); d below 3 to inner 5 (back, no motion) |
| Lob (slot 0) | A 33 skipped; B 34 -> clip 5; C, D, E skipped | 13 | B 49 | end path |
| Hit reaction (kind 0) | 57 -> clip 6 | 20 | 77 | outer 0 |
| Dead | 58 -> clip 4 | 3 | 9 | corpse released after about 20 ticks |

**Attack chooser.** Only slot 0: 3 < d < 60, facing cosine above 0.9914, cooldown int[60, 240] spent, roll below 100, route or missile rule satisfied (a missile slot always passes). In the outer-3 hold the 0.25 blend is followed in the same tick by the hold aim at the row's turn weight 1.0, an effective blend of 1.0 (SPEC-0038 Behavior 44), so the plant faces the hero exactly on its first hold tick whatever the start angle and the 0.9914 cone passes on the next tick. Lob: choice on c, state 0 (missile: continues once the hero and the steer point are on the walk mesh), s = c + 1: B requested; the spawn event bit 0x20 is on key 6, seen first on s + 24; one projectile is created there (emit point 0); the gate passes on s + 49; the end path runs on s + 50 with recovery int[15, 30] and the cooldown redrawn.

Lob flight: aim point = hero position (feet) + scatter e (uniform 0 to 0, so none) + 5.0 when the plant is outside the camera cone (cosine below 0.85). With d the horizontal distance to the aim point, u = 1 - (d - 3) / 57 (not clamped) and speed s_v = 0.5 - 0.4 u^2, flight time T = d / s_v ticks: d = 5 gives T 39, d = 10 gives 52, d = 20 gives 66, d = 40 gives 89, d = 60 gives 120. T is the time to the aim point at the feet; a standing hero's body cylinder is met earlier, on the way down: hit ticks after release 16 (d 4), 40 (10), 58 (20), 65 (25), 83 (40), 113 (59) (Distances and ranged reach). The shot is ballistic (gravity 32 / 3600 per tick squared); lifetime trunc(60 T) + 1, so it always lands before it expires. A contact with the hero's body (shot radius 1.0) in flight deals 10 (minus armour; the shield value counts only for a blocked hit), and a roll int[0, 100] at most 25 (26 of 101) applies slow with value 0 seconds (a zero-length slow). A blocked hit (hero guarding, shot heading against the hero's facing) deals max(1, a quarter of what the shield value and the armour leave), cut to a whole number, and gives no slow. On landing the shot enters area mode with duration 0 and radius 0, so it ends on the next tick and the ground does nothing.

**Movement.** None. The turn is the hold's aim only. Every clip of this table, the walk ids 2 and 4 (a one-key clip), the keep-distance gaits, the hit reaction and the death clip included, has zero root travel, so the spitter never changes position in any state: no wander, no patrol, no flinch slide and no corpse slide (movement pass; High). A port must still run its steering and gait requests (they decide which pose plays) but must move nothing.

**Sounds, clip effects and the look of the seed.** Block 378 (High). 34 -> 5 (spit, on the tick the clip starts, 24 ticks before the seed leaves); 6 and 8 -> 8 (looks around; a sentry's look); 26 -> 0 (loop, while the hero is inside 3 units); 57 -> 1 (hurt); 58 -> 2 (dies). Silent: waking, the alert, the hold and the victory pose. Clip effects: 57 at 0.20: 1402; 58 at 0.20: 1403. The seed has no model part. It shows flight effect 1400 and the flight ribbon of every enemy shot (white, 1.0 wide, the last 8 ticks of flight, so about 2 to 4 units long at this shot's horizontal speeds), and effect 1399 on a hit on the hero, on a blocked hit and on the world.

**Hit and hurt windows.** Spit release s + 24 (single). The plant is hittable in every state; it has no dodge state. A hit restarts clip 6 (77 ticks) and cancels a lob in progress without an end path; the lob that was already created keeps flying.

**Defence and counters.** None (all defence values 0; counter -1).

**Hero actions against this enemy.** Any swing or shot hits (no defence); first hit while hidden or not in agro doubles the damage (starting sword: three swings, 8 then 4 and 4, against HP 16). The plant cannot hurt a hero closer than 3.0 units: the band is strict, so a hero standing at the foot of the plant is safe from the lob. A hero farther than 60 units is never targeted. The lob can be walked out of: flight time is 39 to 120 ticks and the aim point is fixed at the launch tick.

**Edge cases for implementers.**
- The sixteen-HP plant has its own table of 7 clips; the keep-distance gaits play real clips with zero root travel, so any "walk toward the hero" step must move nothing.
- With the spit band starting at 3.0, a summoned plant that lands at the hero's feet (distance about 0) cannot fire until the hero moves more than 3 units away.
- Only slot 0 exists, so the counter choice never runs anything.
- The hit reaction (77 ticks) is the plant's only recovery; with the starting sword (4 per swing, 8 for the finisher) it dies in four plain swings or in three when the first one is doubled (8, 4, 4).
- A hidden spitter with a group byte wakes when a member of its group enters agro, at its next group check (0 to 46 ticks later).
- The wake animation is one key: no visible emerge.

**What a port most likely gets wrong.**
1. Moving the plant (it is rooted; the "keep distance" numbers 3 to 35 only decide which hold or walk animation plays).
2. Giving the lob a straight flight. It is a slow lob, 0.13 to 0.5 units per tick.
3. Letting the lob's slow last: the status value is 0 seconds.
4. Firing at a hero inside 3.0 units.
5. Giving the spit a ground area: area duration is 0.
6. Waking hidden spitters only by distance: groups wake together.
7. Treating the 90 reserved records as streamed placements.

**Timeline test vector (hidden record, emerge distance 40.0, hero idle, 25.0 units away; the plant faces 90 degrees off the hero).** Tick 0: wake test passes (25 below 28). Tick 1: animation 10 requested (clip 2). Tick 4: class state 19. Tick 5: outer 3, inner 4; the hold's aim (effective blend 1.0) turns the plant fully onto the hero in this tick. Tick 6: the cone test passes; c = 6 + G (G geometric, 99 % per tick, so G is 0 almost always). s = c + 1 = 7: B requested. Tick 31: the lob is created (aim point at the hero's feet; d = 25 gives u = 0.614, speed 0.349, about 72 ticks to the aim point): it meets the body of a hero who has not moved on tick 96 (s + 89; 10 damage, then 26 of 101 for a zero-length slow). Tick 56: gate. Tick 57: end path, recovery int[15, 30], slot cooldown redrawn int[60, 240]. The next lob starts (s) no earlier than tick 118 and no later than about tick 300 (cooldown drawn at the choice on tick 6 has long run out; the redrawn one decides, plus recovery plus a geometric wait). By tick 600 the plant has thrown between 3 and 5 seeds; a standing hero takes 10 each time it hits.

**Open questions.**
1. Resolved (High; proactive (open close-out)): the lob's world test runs once it is more than 2.0 units from its start and tests the static meshes and the world's collision primitives of the cell, so trees and walls with collision catch it (SPEC-0029 Behavior 9, World collision). Whether a given tree model has collision is level data.
2. Resolved (enemy sweep): facing in the keep-distance hold. The 0.25 blend is followed in the same tick by the aim at the row turn weight 1.0 (SPEC-0038 Behavior 44), so the plant faces the hero exactly every hold tick.
3. Resolved (High): a wander goal that cannot be reached does not hold the plant for long. The wander body counts the goal as reached when the horizontal distance is below 0.5, when the walker reports no route, or on the body tick that sees the blocked flag set while its counter still reads exactly 120 (a navmesh border push sets both, and the counter falls by 1 on each later tick of the flag, so this fires once per push, normally on the first body tick after it). The goal is then dropped, the pause roll is made and a new goal is drawn after the pause. A plant pressed against its border therefore gives up its goal on the tick after the push and picks another one; the 120-tick counter only keeps the flag set for the other users of it.

### Poison Flower Monster

Row 148, type 68, variant 2, spawn key 621. It shares the melee Flower Monster's body and 23-clip set, but its own animation table is shorter and its attack list differs: a poisoning claw, a slam, a poison lob and one attack that has no animation at all. Only 3 placements exist, all hidden (default state 8) in Shadowglen Woods, none in an alarm group, emerge distance 10.0 on each. Confidence: High for the row and table; High for the phantom slot and the lookup-miss consequences (clip 0 stands in for every missing id); High for the hidden-pose drift.

**Identity and tunables.** HP 25; approach 1 (rush band 4.0 to 17.0, desired 4.0 + 13.0 f, back off to 19.0 behind the hero); radius 2.5, height 2.0; weight 12; target type 2 (immune to poison); recovery int[15, 30]; hold turn weight 1.0; notice, search and defence exactly as the melee Flower Monster. Weapon volumes as the melee Flower Monster (weapon 1 radius 3.0; weapons 2 to 5 radius 5.0).

| k | Type | Band (strict) | Chance | Facing cosine above | Range | Cooldown draw | Damage / knockback | Status | Counter |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | melee, no animation | 8 to 17 | 50, 49 % | 0.9239 | 13.0 | int[60, 120] | 7 / 0 | none | none |
| 1 | melee claw lunge | 0 to 20 | 50, 49 % | 0.9914 | 10.0 | int[120, 300] | 5 / 0 | status 2 (poison), chance 50, duration int[1800, 3600] / 60 = 30 to 60 s | none |
| 2 | melee slam | 0 to 9 | 50, 49 % | 0.0 | 7.0 | int[60, 180] | 10 / 0 | none | none |
| 3 | missile, lob, flight mode 1 | 15 to 30 | 25, 24 % | 0.0 | 20.0 (unused) | 0 | 10 / 0 | status 2, chance 50, 30 to 60 s | none |

Slot 3 projectile: launch speed 1.0, speed at the near edge 0.7, radius 0.2, range 30 (unused by the lob), area duration 90 ticks, area radius 3.0, effects 1400, none, 1401, none, 1401, 1401. The rush plant has no counter attack at all (every counter code is -1).

**Animations (this kind's table).** Walk 2, 4 and 5 are clip 0 (15 keys, loop; 2.97 units per second); rush walk 21 is clip 15 (10 keys, loop; 10.51 units per second, 7.0 units per 40-tick cycle); back 23 and melee dodge 55 are clip 13 (as the melee Flower Monster); 53 and 54 clip 14; hit 57 clip 10; death 58 clip 8; victory 73 clip 9. Slot 1: B 39 clip 3, C 40 clip 4, D 41 clip 2. Slot 2: B 44 clip 5. Slot 3: B 49 clip 1 (23 keys, one shot, the release bit on key 9, gate 89). Slot 0: ids 33 to 37 all absent. Absent from the table: idle 0, hide 9, emerge 10, hold 22, search 16, alert 18, 34 and every other id not listed. A request for an absent id plays clip 0 of the set, with its forward root travel.

**Start and wake.** Hidden at home. The hide pick (animation 9) is absent, so the hidden plant plays clip 0 and its root travel moves it about 0.2 units forward every 4 ticks until it is 0.35 from home, when the state-8 handler turns it and walks it back (gait 0, also clip 0): the plant shuffles around its home point instead of standing still (High, open question 1; D690 re-read the state-8 handler: within 0.35 horizontal of home, or with a distance-hide row, it only asks for the hide pick and stops steering; beyond 0.35 it sets walk mode, steers at home and runs the shared chase step with gait 0, whose id 2 is also missing, so clip 0 plays in both branches and its root step moves the plant in both). The wake test is the usual emerge distance 10.0 x F1 (7.0 for an idle hero); the emerge animation is absent, so agro starts on the tick after the test: wake test on a, sub-state 1 on a + 1 (animation missing: class state 19 at once), first agro tick a + 2, first choice a + 3. A hit wakes it as for any hidden plant (damage doubled, hit reaction kind 0).

**Per-tick order.** As SPEC-0038 Behavior 44: recovery countdown, guard reset, missile defence, melee defence, lost-sight test, normal choice (slots 3, 2, 1, 0), counter choice (none eligible), distance-hide gate (off), outer switch, agro tail.

**State table.**

| State | Animation id -> clip | Keys | Gate | Exits |
| --- | --- | --- | --- | --- |
| Hidden (class 8) | 9 -> absent, plays clip 0 | 15, loop | none | wake test, hit |
| Rush hold (outer 1, inner 1) | 22 -> absent, plays clip 0 | 15, loop | none | d below 4.0 to inner 2; d above 17.0 to inner 0 |
| Rush walk | 21 -> clip 15 | 10, loop | none | d below desired to inner 1 |
| Back off | 23 -> clip 13 | 13, loop | none | d above desired to inner 1 |
| Slot 0 (no animation) | A to E all skipped | | none | end path on the first tick of state 5 |
| Slot 1 claw | A skipped; B 39 -> clip 3; C 40 -> clip 4 after a hit; D 41 -> clip 2 | 11, 6, 15 | B 41, C 21, D 57 | end path |
| Slot 2 slam | B 44 -> clip 5; others skipped | 18 | B 69 | end path |
| Slot 3 lob | A skipped; B 49 -> clip 1; C, D, E skipped | 23 | B 89 | end path |
| Melee dodge, missile dodge, hit reaction, dead | 55, 53/54, 57, 58 -> clips 13, 14, 10, 8 | | 51, 49, 57, 116 | as the melee Flower Monster |

**Attack chooser.** Slots are tested 3, 2, 1, 0 and the first to pass wins.
- Slot 3: 15 < d < 30, any facing in front (cosine above 0), roll below 25 (24 % per tick), no cooldown (cooldown draw 0). It passes the missile rule.
- Slot 2: 0 < d < 9, cosine above 0, cooldown int[60, 180], roll below 50.
- Slot 1: 0 < d < 20, cosine above 0.9914, cooldown int[120, 300], roll below 50.
- Slot 0: 8 < d < 17, cosine above 0.9239, cooldown int[60, 120], roll below 50. When it is chosen the sequencer finds no clip for any phase and still takes one tick per state: on the tick s that leaves state 0 (the choice tick when d is already within 13) it goes to state 1, on s + 1 state 1 finds neither wind-up nor strike clip and goes to state 5, and on s + 2 state 5 finds no recovery clip and runs the end path (SPEC-0038 Behavior 13): recovery int[15, 30] and a fresh slot-0 cooldown, no damage, no animation. States 1 and 5 are never run together in one tick. High (from the game code; not run in the original). If d is above 13 the sequencer first walks the plant toward the hero until d is at most 13 (state 0), so slot 0 looks like an approach. In the hold band (4 to 17) the other slots are tried first, so slot 0 appears only when slots 3, 2 and 1 fail their rolls.
Walking rule of state 0 for the real melee slots: the plant walks with gait 0 (clip 15) while d is above the slot's range (10 for the claw, 7 for the slam).

Claw: s = first tick of state 1; B on s; weapon 3 open on s + 32 to s + 40; one hit of 5 on the first touching tick h (s + 32 for a hero 7 or less ahead at s, s + 36 after a walk-in that ends 9.7 ahead, s + 37 at 10.0, as the melee Flower Monster) plus a poison draw (int[0, 100] below 50, 50 of 101, duration 30 to 60 s, default amount 2 HP every 4 s, never below 1 HP); C on h + 1; end path h + 23 (s + 55 to s + 60); miss: end path s + 42. Slam: hit 10 on s + 32, end path s + 70. Lob: choice on c, s = c + 1, B 49 requested on s, the projectile is created on s + 36 (release bit on key 9, first seen on s + 36), gate on s + 89, end path s + 90. Flight: u = 1 - (d - 15) / 15, speed s_v = 1.0 - 0.3 u^2, T = d / s_v ticks: d = 15 gives 21, d = 20 gives 23, d = 25 gives 26, d = 30 gives 30. A flight contact with the hero (radius 0.2) deals 10 and rolls the poison (a draw 0 to 100 at most 50). The shot then lands (landing tick L) and enters area mode for 90 ticks with radius 3.0. The pulse timer is loaded once at landing, so the first pulse is on tick L + 61 and the next would be 60 ticks later; with a duration of 90 only one pulse fits (SPEC-0029 Behavior 9, Area mode). It hurts only a hero whose horizontal distance from the landing point is below 3.0 and whose feet are within 1.0 of the ground at that tick: 10 damage (no block test) and the poison draw (a draw 0 to 100 at most 50). A standing hero 29 units away is hit by the flight, but at 30 the lob lands 1.6 short (as at a few distances from 24 up; Distances and ranged reach); a hero who stays within 3.0 of the landing point for 61 ticks takes the one pulse.

**Movement.** Rush outer 1 only. Walk 10.51 units per second (0.175 per tick) from the first step one tick after the request; the hold plays clip 0, so the plant creeps forward at 2.97 units per second (0.05 per tick) toward the hero while it holds, until d falls below 4.0 and the back-off starts. The back-off ends when d is above the desired distance (6.6 to 14.4). It does not turn during the claw or the slam; during the lob it turns to the hero every tick until the shot has left, and the lob clip carries it 4.85 forward. A slam ends 3.67 from a hero who stood still, so a back-off follows it.

Movement table (row 148; ground; radius 2.5; ground turn 1.0; rush band 4 to 17):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home, hide pick, hold and every other missing id | root | clip 0 (15) | 0.0495 | 2.97 | steer; in the hold aim 1.0 | as the state |
| Approach (inner 0) | root | 21 (10) | 0.175 | 10.51 | steer | d below desired |
| Back off (inner 2), below 4 | root, facing away from the point steered to | 23 (13), keys swing 0.13 forward to 0.28 backward per tick | 0.0785 backward | 4.71 | steer, back gait | d above desired |
| Hit (reaction kind 0) | root | 57 (15) | | back 9.19 over the 56 passes before the gate pass (9.13 with the gate pass's finishing step) | snap to attacker | gate |
| Dodge 53 / 54, 55 | root | (13) each | | side 2.91 over 52; back 4.08 over 52 | | gate |
| Confused (outer 11) | root | 69 -> clip 19 (55, one-shot; frame-stored root, mode 0), as the Flower Monster | 0 to 0.042 inside the clip, then the last step 0.0836 doubled every tick once the clip has ended (SPEC-0005, Root step in modes 0 and 1) | 6.14 forward over 220 ticks (1.67), then 0.167, 0.334, 0.669 and so on per tick | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root | 58 (30) | | back 0.87, nothing held | kept | timer 300 |

Because the hold creeps at 2.97 and the back-off retreats at only 4.71, a Poison Flower Monster held at its desired distance closes on a still hero at 2.97 per second until d is below 4, then backs off: it oscillates between about 4 and its desired distance instead of standing still.

**Sounds, clip effects and the look of the lob.** Block 378 (High). As the melee Flower Monster for 2, 4 and 11 -> 0 (loop), 21, 23 and 53 to 55 -> 3, 39 -> 6, 44 -> 4 and 57 -> 1. Its own: 49 -> 5 (spit, 36 ticks before the shot leaves) and 58 -> 10 (dies; the melee Flower Monster has cue 2). The confused walk 69 is silent, and so are the hide, idle and hold requests, which have no table entry although the walking clip plays. Clip effects: 57 at 0.20: 1409; 58 at 0.95: 1408; none on the rush walk. The lob has no model part: it shows flight effect 1400 and the flight ribbon (up to about 8 units long), and effect 1401 on a hit on the hero, on a blocked hit and on the world.

**Hit and hurt windows.** Claw weapon 3 at s + 32 to s + 40, slam weapon 4 at s + 32 to s + 39, lob release s + 36 (the landed puddle pulses once, on tick L + 61 after the landing tick L, for a hero inside its radius 3.0). Hittable in every state except the two dodges and the dead state.

**Weapon reach.** Conventions are those of "Weapon reach tables" in the shared field behaviour. Row 148; High. The window columns are computed from the clips; where the timeline above names a window or a hit tick, that text is authoritative. The geometry is the same as the melee Flower Monster's (the weapons are weapon 3 for the claw and weapon 4 for the slam, not weapon 1); as there, the row for the follow-up clip C is geometry only, no strike test runs while it plays.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 1 (B, clip 3) | w3 (5.0 x 3.0) | s+32 to s+41 (s+32 to s+41) | 3.2 to 10.2 / 1.6 to 2.6 / -0.5 to 0.1 | -1.2 to 12.4 | -1.8 to 14.7 | -6.0 to 7.5 |
| 1 (C, clip 4) | w3 (5.0 x 3.0) | sC+1 to sC+7 (sC+1 to sC+7) | 3.8 to 11.2 / 1.5 to 2.5 / -0.1 to 0.2 | 1.8 to 15.4 | 2.7 to 15.4 | -6.5 to 7.0 |
| 2 (B, clip 5) | w4 (5.0 x 2.0) | s+32 to s+39 (s+32 to s+39) | 0.5 to 0.9 / 1.5 to 2.5 / -0.7 to -0.5 | -4.7 to 6.6 | -2.5 to 11.1 | -5.7 to 5.9 |

**Defence and counters.** As the melee Flower Monster (melee dodge 74 %, 49 %, 29 % by swing weight; missile dodge 99 %; defence timer int[60, 240]) but with no counters.

**Hero actions against this enemy.** As the melee Flower Monster. The extra rule: Leaf Motes do not poison it (target type 2). A hero standing at 15 to 30 units draws the lob 24 % of ticks; a hero at 8 to 17 sometimes draws the empty slot 0, which wastes the plant's time (15 to 30 ticks plus cooldown).

**Edge cases for implementers.**
- Slot 0 has damage 7 and a range but no animation: it must run as an empty attack (recovery and cooldown only), not as an error and not as a clip 0 loop.
- Missing animation ids play clip 0 of the set; this plant's clip 0 is a walking clip with forward travel, so its idle, hide and hold all creep forward.
- The puddle pulses at most once: the timer is loaded once at landing, the pulse can fire from the 61st tick after the landing tick (on that tick for a hero standing in it, otherwise on the first later tick he is in it), and the 90-tick duration ends before a second (SPEC-0029 Behavior 9).
- The claw's poison roll is a draw 0 to 100 below 50 (50 of 101); the lob's roll is a draw 0 to 100 at most 50 (51 of 101).
- No alarm group, no notice from other states: only the distance wake and hits start it.

**What a port most likely gets wrong.**
1. Giving it the melee Flower Monster's idle and hold animations (this table lacks them).
2. Skipping the slot-0 phantom attack or giving it a swing and damage.
3. Making the puddle hurt more than once, or at once on landing: it pulses only on tick L + 61 (a single pulse for the 90-tick duration).
4. Applying the claw's poison on every hit; it is a 50 % roll.
5. Letting it counter after a hit (it has no counters).
6. Lobbing from the hold band: the lob band is 15 to 30, outside the usual hold distance of 6.6 to 14.4, so it lobs only when the hero stands far (the plant also walks when d is above 17).

**Timeline test vector (hidden, hero idle 6.0 units in front).** Tick 0: wake test passes (6 below 7.0). Tick 1: sub-state 1, animation 10 absent, class state 19. Tick 2: outer 1, inner 1 (the hold plays clip 0 and the plant creeps forward, facing the hero). Tick 3: first choice: d about 6; slot 3 fails (d under 15), slot 2 passes 49 % (0 < 6 < 9), slot 1 49 % of the rest (about 25 %), slot 0 fails (d under 8). With the plant's first pick c = 3 + G (G geometric with success about 0.74): slot 2 start on s = c + 1 (d is under the range 7): hit on s + 32 (10 damage), end path s + 70, recovery 15 to 30. The claw (if picked: s + 32 hit 5 and poison 50 %, end path s + 55) comes next as slot 2's cooldown (60 to 180) is redrawn at s + 70. Between tick 3 and tick 600 the plant makes 4 to 7 attacks (slams of 10 and claws of 5, at intervals of about 90 to 180 ticks); each claw hit also poisons with probability 50 of 101.

**Open questions.**
1. Resolved (movement pass): a character that plays a clip with root travel moves by it in every state, holds included: the motion step of a region character has no state gate and takes the root step of whatever clip is playing (SPEC-0038 Behavior 51; SPEC-0040 Behavior 14D). The plant shuffles around its home while it hides and creeps toward the hero at 2.97 units per second while it holds (High).
2. Resolved (High; proactive (open close-out)): the lob is caught by static world collision after 2.0 units of flight, exactly as for the melee-build Flower Monster above (SPEC-0029 Behavior 9).
3. Resolved: reach geometry of the claw and slam is the general rule of the shared field behaviour, with the distances in this kind's Weapon reach table (the same as the melee Flower Monster's).

### Spore Monster

Row 221, type 85, variant 2, spawn key 1623. A stationary-to-slow caster that lobs seeds which grow into spitter Flower Monsters (key 619) where they land. 18 placements on disc: 17 can load in play (16 in Shadowglen Woods, 1 on the Farm Road) and 1 sits in a region that no script loads. By default state: 9 sentries (state 7; 8 in the Woods, 1 on the Farm Road), 6 patrols (state 6), 2 wanderers (state 5) and the 1 cut record (default word 0). No Spore Monster is hidden and none is in an alarm group. Each Woods placement exists in two copies (two regions of the same field, chosen by the Growth Pod side quest, below), and the Woods hold at most two Spore Monsters at a time. Confidence: High for the row, the placement records, the regions and their load rules, the attack arithmetic and the animation and cue tables; High for the sentry, patrol and wander rules; High for the places they reach (Placements, navigation limits; open question 5 of this kind).

**Placements.** Positions are world coordinates as stored (the bind may replace the height by the probed ground height); the heading is atan2(x, z) of the stored facing vector, 0 along +Z and 90 along +X. Every live region holds exactly five summon-reserved spitter records (key 619, no drop) besides the Spore Monster; the embedded block of the Woods holds no characters.

| Where | Default state | Position | Facing (heading) | Walk values | Drop |
| --- | --- | --- | --- | --- | --- |
| Woods, post A | 7 sentry (stands, fidgets) | (-916.27, 50.90, -100.41) | (1.000, 0, -0.013), 90.7 | none | group 0, or Growth Pod |
| Woods, post B | 7 sentry | (-922.52, 64.08, 218.14) | (0.737, 0, 0.676), 47.5 | none | group 0, or Growth Pod |
| Woods, meadow patrol | 6 patrol, route paths 8, 19 or 13 of the Woods | (-1275.89, 34.53, 255.22) | (-0.140, 0, -0.990), 188.0 | pause int[120, 480] at every point, loop word 1 (back and forth), mid-walk stop chance 10 % of length 0 | group 0, or Growth Pod |
| Woods, meadow wanderer | 5 wander | same spot | same | square side 10 around home, rest chance 49 % of int[60, 300] ticks | group 0, or Growth Pod |
| Farm Road | 7 sentry | (-1269.17, 49.33, 964.28) | (0.334, 0, 0.942), 19.5 | none | group 2 |
| Cut (pack 1259, never loaded) | 0 | (69.83, 0.00, 24.66) | (0, 0, -1), 180.0 | none | none |

Which copy loads in the Woods (world 129; the Woods module of SPEC-0042 loads one character region per script step, region = 1185 + j): the story set s is 3 when flag 84 is set, else 2 when flag 83 is set, else 1 when flag 82 is set, else 0, and it is fixed when the world starts. A base region is replaced by its next-numbered copy while the Growth Pod side quest is open (flag 512 set and flag 513 clear); the copy differs by the drop (below) and by the route index, nothing else. Region numbers (base / copy):
- Post A: s = 0 regions 1192 / 1193 and s = 1 regions 1200 / 1201, loaded when the world starts (into the second region slot).
- Post B: s = 0 regions 1186 / 1187 (script trigger index 3) and s = 3 regions 1209 / 1210 (script trigger index 3). Each trigger fire clears the first region slot and loads the region for that trigger, so only one trigger region is present at a time.
- Meadow patrol: s = 0 regions 1190 / 1191 (path 8), s = 1 regions 1198 / 1199 (path 19) and s = 2 regions 1206 / 1207 (path 13), all from script trigger index 6.
- Meadow wanderer: s = 3 regions 1213 / 1214, from script trigger index 6.
- s = 2 has no post sentry, and s = 3 has no meadow patrol. Farm Road (world 69, region 941): loaded by the Farm Road module as the first ambush wave when story flags 3, 4 and 5 are all clear and flag 372 is clear; flag 372 is set, and the region cleared, once every character of that wave is dead. The cut record belongs to pack 1259, which is not reachable.
- Confidence: High for the records, the region numbers and the trigger index of each load (the volumes are in open question 6 of this kind).

Navigation limits (mesh sizes computed from the disc, High; the patrol outcome is the one of open question 5 of this kind, High). A region character never leaves the navigation mesh it started on, and the patrol never switches mesh. Post A lies on a 17-triangle mesh about 68 by 45 units (x -972 to -905, z -120 to -75), post B on an 8-triangle mesh about 62 by 68 (x -976 to -914, z 188 to 256), the meadow spot on a 21-triangle mesh about 58 by 65 (x -1309 to -1251, z 216 to 281). The meadow wanderer therefore roams a 10-unit square well inside its mesh. The meadow patrol cannot follow its route: the first target (point 1 of the path, at (-1013.76, 89.97, -164.85) for all three paths) is about 495 units away on a different mesh, so (corrected D690, see open question 5 of this kind) the off-mesh rule of the navigation step retargets it to the centre of the triangle of its own mesh nearest to point 1; it walks there, arrives, idles facing the hero and never advances the route; the later points of the three paths (points 5 and on, up to 38 points) are on other meshes too. A build that gives it a straight line to its first target would walk it off its platform and is wrong.

**Drops.** The drop ordinal of each record names a drop placement of its own region (flag 3). The base copies name group 0 with fixed count 0: on death a money roll succeeds on 50 of 100 (25 to 75 Neopoints, split into coins at the plant); otherwise one item roll with R = 50: values 0 to 19 pick sub-table 0 (items 146, 157, 153, 156, 147, 155 at weights 30, 30, 15, 10, 10, 5), values 20 to 49 pick sub-table 4 (items 162, 164, 166, 160, 168, 170 at 20, 20, 20, 15, 15, 10); so 50 % coins, 20 % an item of sub-table 0, 30 % an item of sub-table 4. The Farm Road record names group 2: 40 % coins of 10 to 40, otherwise R = 60: values 0 to 19 sub-table 1 (items 150, 149, 146, 157, 145, 153 at 35, 35, 10, 10, 5, 5), 20 to 29 sub-table 4, 30 to 59 nothing (40 % coins, 20 % sub-table 1, 10 % sub-table 4, 30 % nothing). The Growth Pod copies name a direct item: item 73 (Growth Pod, the side quest item) spawns at the plant's position on its first death tick every time, with no roll and no coins. The roll runs once, on the first death tick (SPEC-0021, When a drop roll runs). The game has no experience, level or score: killing a Spore Monster gives only the drop. Its summoned plants have no drop (ordinal -1).

**Identity and tunables.** HP 35; approach 1: rush band 10.0 to 30.0, desired 10.0 + 20.0 f (14.0 to 26.0), back off to the point 32.0 units behind the hero; radius 3.5, height 7.0; attack-manager weight 5 (motion weight 5.5); target type 2 (blocks poison, see Status effects); hostile; class 17; death timer 300; display in default 1; can fly 0; recovery int[15, 60]; hold turn weight 0.7; weapons 1 to 3 radius 4.0, length 1.0. Notice and search as in the family table (awareness 100, cycle 30, band 5 to 120, chance 70 to 25, search timer int[60, 239]).

| k | Type | Band (strict) | Chance | Facing cosine above | Range | Cooldown draw | Damage / knockback | Status | Counter |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | unused | | | | | | | | |
| 1 | melee, four-hit swipe, orient 1 | 0 to 15 | 40, 39 % | 0.9239 | 7.0 | int[120, 300] | 10 / 0 per hit | status 3 (slow), chance 25, 10 to 15 s | code 6, chance 5 |
| 2 | unused | | | | | | | | |
| 3 | missile, lobbed summon, flight mode 1, flag 0x02 | 10 to 60 | 100, 99 % | 0.0 | 5.0 (unused) | int[15, 60] | 5 / 0 (unused) | none | none |

Slot 3: launch speed 0.5 (the summon flies at exactly this speed), spawn count 5, summon key 619, summon limit 5. The row's speed at the near edge (0.1) and range (10) are not used by the summon.

**Model and rig.** One skeleton of 50 joints with no sub-part or face skeleton, 24 clips in the main set, a 166-entry animation table, every clip in evaluation mode 2 (so the special root rule of modes 0 and 1 never applies to this kind). The drawn model is one model set of 298,848 bytes (shader list 12,532, textures 67,148, skeleton table 4,512, meshes 214,640), the same bytes in every live region; the record's model-set index is 0, 1 or 2 depending on the region (0 for posts A and the wanderer, 1 for the patrol, post B copies of s = 3 and the Farm Road, 2 for post B of s = 0). There is no per-joint translation scale block and the size selector is 0, so the model is drawn at scale 1.0. Colour words (red, green, blue): w0 white, w1 (211, 135, 65), w2 (218, 176, 80), w3 (123, 86, 53), w4 (158, 133, 73), w5 to w14 (255, 255, 196); draw mask all bits. Hurt volumes: 28 joint capsules (base point, length, radius): joint 0 (0, -0.184, 0) 1.381 and 0.585; joint 3 (0, -0.204, 0.111) 1.328 and 0.453; joint 6 (0, 0.132, 0.107) 0.852 and 0.453; two arm chains, joints 7 to 18 and 19 to 30, each running from 0.454 by 0.310 down to 0.290 by 0.063 (joints 7/19 0.454 and 0.310, 8/20 0.535/0.539 and 0.211, 9/21 0.699 and 0.134, 10/22 and 11/23 0.699 and 0.088 to 0.172, 12/24 0.491 and 0.172, 13/25 0.434/0.439 and 0.219/0.172, 14/26 0.368 and 0.153, 15/27 0.293 and 0.153, 16/28 0.344 and 0.072, 17/29 0.290 and 0.063, 18 0.290 and 0.063, 30 0.256 and 0.063); and the large bulb, joint 32 (0, -0.429, 0.655) 1.913 and 1.283. Attach points 0 to 8 (joint; offset in the joint frame; all angles 0): 0 joint 28; 1 joint 16; 2 joint 32 (0, 0.099, 1.226); 3 joint 32; 4, 5, 6 and 8 joint 0; 7 joint 31 (0, 0.624, 1.959). The swipe uses attach points 0 and 1 (weapons 1 and 2, radius 4.0, full height 1.0); the lob's emit point 0 is attach point 0; weapons 4 and 5 are unused. Footstep frame bits exist on the walk clips, but the row's shake and rumble classes are 0, so walking shakes nothing.

**Animations (this kind's table; High).** A phase or state whose id is absent plays clip 0 of the main set (30 keys, loop, no travel). Ticks per key are 4 (speed byte 2) except clip 19 (2). "Gate" is the tick after the request on which the 0.99 progress gate first passes (0.95 gate after the slash). Root is the sum of the clip's key records (z forward, x to the plant's left); a mean speed is that sum over the cycle time. Every clip is mode 2: the step of a tick is the key record of the current key times 0.25 (0.5 for clip 19).

| Ids | Clip, keys, kind | Gate | Root travel | Sound cue (block 370) |
| --- | --- | --- | --- | --- |
| 0 idle, 7 sentry stand | 0, 30, loop (120 ticks) | 116 / 112 | none | none |
| 1 agro idle pick, 22 rush hold, 25, 27 | 2, 20, loop (80) | 79 / 75 | none | none |
| 2 wander and walk home, 4 patrol, 11 | 1, 15, loop (60) | 59 / 55 | 3.916 per cycle = 3.92 per second = 0.0653 per tick (0.20 to 0.34 per key) | cue 0 kept alive |
| 21 rush walk, 24 | 3, 10, loop (40) | 39 / 36 | 1.0004 per key = 10.004 per cycle = 15.01 per second = 0.2501 per tick | cue 0 kept alive |
| 23 back off, 55 melee dodge | 19, 30, loop at speed byte 1 (60) | 60 / 56 | keys 0 to 5 forward 1.509 (about 12 ticks, up to +0.19 per tick), keys 6 to 18 backward 11.409 (26 ticks, up to -0.65 per tick), keys 19 to 29 none (22 ticks); net -9.9 per cycle | cue 0 kept alive |
| 3 wander rest fidget, 8 sentry look, 5, 68 | 15, 47, one shot (188) | 184 / 176 | none | none |
| 6 patrol pause fidget, 12, 73 victory pose | 16, 50, one shot (200) | 196 / 188 | none | cue 2 |
| 9 hide | 4, 30, loop | 116 / 112 | none | none (never used) |
| 10 emerge, 19 | 17, 35, one shot (140) | 136 / 131 | +2.53 over keys 10 to 29 | cue 1 (never used) |
| 39 swipe (slot 1 phase B) | 8, 30, one shot (120) | 116 / 112 | +4.281 (keys 5 to 22; 0.393, 0.709, 0.387, 0.117, 0.152, 0.355, 0.404, 0.263, 0.124, 0.164, 0.333, 0.367, 0.206, 0.053, 0.047, 0.138, 0.135, 0.023 per key, then -0.007, -0.041, -0.041) | cue 5; swing trail and rumble |
| 49 lob (slot 3 phase B) | 12, 10, one shot (40) | 37 / 36 | none | cue 4 |
| 53 side-step left | 14, 20, one shot (80) | 77 / 75 | +13.002 sideways to the plant's left (keys 2 to 13; peak 2.776 per key) | cue 8 |
| 54 side-step right | 14 mirrored | 77 / 75 | 13.002 to the right (the mirror flag negates the step's x) | cue 8 |
| 57 hit reaction | 18, 15, one shot (60) | 57 / 55 | -10.408 (keys 0 to 9: -1.997, -1.745, -1.489, -1.284, -1.092, -0.913, -0.746, -0.565, -0.310, -0.268; keys 10 to 14 none): 0.499 per tick at first down to 0.067, nothing after tick 40 | cue 9 |
| 58 death | 13, 33, one shot (132) | 128 / 124 | -5.798 (keys 0 to 15 backward from -0.587 to -0.035, keys 16 to 21 forward up to +0.077, keys 22 to 25 backward down to -0.162, key 26 +0.023; keys 27 to 32 none) | cue 10; death burst |
| 69 confused | 21, 57, loop (228) | 224 / 215 | +6.555 per cycle = 1.725 per second (0.06 to 0.30 per key) | cue 0 kept alive |
| 63, 64 | 23 (1 key loop), 22 (24 keys one shot) | 3, 93 | none | none (reached only by hit reaction kind 3, which this kind never gets) |
| 34, 35, 36, 37 (slot 0), 43, 44 (slot 2) | clips 5, 6, 7, 20, 9, 10 | | | slot 0 and slot 2 are unused rows; never played |

Loops are clips 0, 1, 2, 3, 4, 19, 21 and 23; every other clip is a one shot that holds its last pose. The side-step ids 53 and 54 are chosen by int[0, 1]. Id 26, a mirrored copy of clip 3, is never requested by a rush kind. Absent ids (clip 0 plays, no travel): 16 (search), 17 (lose interest), 18 (alert), 20, 28 to 32, 56 (block), 60 to 62 (stun reaction), 76, 97 to 119, 127, 152 and every other id not above, including the idle fidget picks 115 to 119 (the idle picker's fidget plays the idle clip again, so there is no visible fidget outside the explicit ids). Slot 1 phases A, C, D and E and slot 3 phases A, C, D and E are absent and skipped in the same tick. Events: weapon bits 0x1 (weapon 1) on keys 7 to 9 and 17 to 20 and 0x2 (weapon 2) on keys 12 to 15 and 22 to 25 of clip 8; release bit 0x20 on key 1 of clip 12 (ticks 4 to 7 after the request).

**Effects and sound (what the kind plays).** Sound: each cue of the table above plays once at the start of its clip (start frame 0) on the plant's own creature sound block (block 370), at the plant's position; the cue-0 entries are kept-alive voices that last while the walk, back-off or confused clip stays current. No cue plays in base state 42. Visual effects come from the clip's effect list: the swipe (ids 39 and 44) has two entries, both with no effect definition, that start a swing trail between attach points 0 and 4 and between attach points 1 and 4 for the span 0.2 to 0.8 of the clip (ticks 24 to 96 of the swipe) and fire a positional mode 0 request each pass (camera shake and controller rumble of 0.5 s at full intensity within 10 units, falling to nothing at 50 units, SPEC-0034 5.3); the death clip (id 58) starts effect 1201 (SPEC-0034: bursts of 10 particles, lives of 3 to 5 s) at attach points 7 and 4 for the last tenth of the clip (it starts on tick 119 of the clip and stops on tick 128, ground snap on) so about 8 ticks of bursts leave the plant as it falls. The lob, hit, dodge and walk clips have no effect list. The plant's hit flash, hit spark and damage numbers are the hero's side (SPEC-0036). Nothing plays for a notice (no alert, search or lose-interest clip).

**Start and wake.** Sentries (9) stand at their post in animation 7 (clip 0) and play the look fidget 8 (clip 15, 188 ticks) first (the stand timer is 0 at creation) and then each time a timer of int[60, 600] ticks has run out; a sentry that is more than 0.5 from home walks home first (animation 2, 3.92 per second). Patrols (6) walk their path with the patrol walk (animation 4) and pause at every point for int[120, 480] - 1 ticks in animation 0, with the fidget 6 (clip 16, 200 ticks) whenever its counter has run out; the first target is point 1, and the loop word is 1, so the route is walked back and forth without repeating the end points (1, 2, ..., n - 1, n - 2, ..., 0, 1, ...). Wanderers (2, Woods; +0xBC = 10, rest chance 49 %, rest int[60, 300]) roam a 10-unit square around home with the same walk (animation 2) and rest in animation 0 with the fidget 3 (clip 15). Notice as in the family section (cone half-angle 22.5 degrees, awareness 100 percent, one test per 32 ticks, band 5 to 120 scaled by the hero's action state): the first pass moves the plant to the alerted search (class state 2), which repeats the test on the same tick with new rolls; a second pass goes to agro on that tick (no alert animation exists: id 18 is absent), a second failure leaves it standing in the search for int[60, 239] ticks (animation 16 is absent, so the idle clip plays; it faces the last-seen point and a later passing test, one per 32 ticks, takes agro at once) and then returns it to its default state; a hit in the search state also doubles the damage and takes agro. A hit in any state other than agro takes agro, doubles the damage and starts hit reaction kind 0. The think loop's first normal choice follows the first agro tick (one tick after the setter).

**Per-tick order.** As SPEC-0038 Behavior 44: recovery countdown, guard reset, missile defence, melee defence, lost-sight test, normal choice (slots 3, then 1), counter choice (slot 1 during hit reactions), distance-hide gate (off), outer switch, agro tail. Cooldowns count down only while the hero is attackable (not hurt, not knocked down).

**State table.**

| State | Animation id -> clip | Keys | Gate | Exits |
| --- | --- | --- | --- | --- |
| Rush hold (outer 1, inner 1) | 22 -> clip 2 | 20, loop | none | d below 10.0 to inner 2; d above 30.0 to inner 0 |
| Rush walk (inner 0) | 21 -> clip 3 | 10, loop | none | d below desired to inner 1 |
| Back off (inner 2) | 23 -> clip 19 | 30, loop (speed byte 1) | none | d above desired to inner 1 |
| Slot 1 swipe | B 39 -> clip 8; A, C, D, E skipped | 30 | B 116 | end path |
| Slot 3 lob | B 49 -> clip 12; A, C, D, E skipped | 10 | B 37 | end path |
| Melee dodge (outer 5) | 55 -> clip 19 | 30 | 60 | defence exit |
| Missile dodge (outer 6) | 53 or 54 -> clip 14 | 20 | 77 | defence exit |
| Hit reaction (outer 10) | 57 -> clip 18 | 15 | 57 | outer 0 |
| Dead | 58 -> clip 13 | 33 | 128 (0.95 at 124) | corpse released after about 425 ticks |

**Attack chooser.** Slot 3, then slot 1.
- Slot 3 (summon): 10 < d < 60, cosine above 0, cooldown int[15, 60] spent, roll below 100 (99 %), and fewer than 5 counted plants bound to it (a corpse counts until its object is released; seeds still in the air are not counted; at most places the count misses the plants, so this limit does nothing there: "Seed spawn, step by step", step 1). A missile slot passes the charge rule. The full rule is in "Seed spawn, step by step", step 1.
- Slot 1: 0 < d < 15, cosine above 0.9239, cooldown int[120, 300], roll below 40 (39 %). If d is above 7.0 the swipe first walks (clip 3) until d is at most 7.0.
So from the hold band the plant lobs whenever its summon cooldown, recovery and live limit allow, and swipes only when the hero is within 15 units (it backs off below 10).

Lob timeline: choice on c, s = c + 1: B 49 requested on s; the release bit is on key 1 (ticks 4 to 7 of the clip), so one lobbed shot is created on s + 4 (emit point 0), gate on s + 37, end path s + 38 (recovery int[15, 60], slot cooldown redrawn int[15, 60]). The shot count of 5 in the row is not reached: the clip has one release window, a second spawn needs a second window, and the clip ends first. One attack lobs exactly one seed. The seed is a kind-8 projectile with the aim point at the hero's feet (scatter 0, plus 5.0 outside the camera cone, plus 3.0 while waiting in line), speed 0.5, T = d / 0.5 ticks to the aim point (d = 20 gives 40, d = 28 gives 56, d = 60 gives 120), ballistic, harmless to characters. It leaves 4.4 to 4.8 above the ground and lands (its centre less than 1.0 above the ground) before T and short of the aim point: at d = 20 29 to 31 ticks after release, 18.0 to 18.4 from the Spore Monster; at d = 28 45 to 47 ticks after release, 26.0 to 26.4 away; at d = 40 69 to 71 ticks, 38.2 to 38.8 away (Distances and ranged reach). When it lands or touches the world after 2.0 units of flight, a world-level spawn-by-key request for key 619 runs at that point, facing along the shot's forward axis (the Spore Monster's spawner does not copy the row's spin rate of 1.0, so the seed does not turn: the axis stays the launch direction, that is, the heading from the emit point toward the aim point, tilted up or down by the launch angle; the plant's hold then levels it): the embedded block is searched first and then each slot in order; the first unbound reserved spitter record of the first block that has one and room is bound there at full health in agro (class 17 state 19), with the Spore Monster as its summoner. The request fails (nothing appears) when no block has a free reserved record (five per Spore Monster region) or every such block's bound count is at its cap (6 for every Spore region, counting the Spore Monster and its neighbours as well as the plants). An expiry in the air spawns nothing (it cannot happen: the lifetime is far longer than any flight).

Swipe: B 39 requested on s (orient 1: the plant aims at the hero at weight 1.0 in states 1 to 3). Weapon 1 and 2 windows (keys 7 to 9 and 17 to 20 for weapon 1, keys 12 to 15 and 22 to 25 for weapon 2): four separate windows, each re-arming the hit list, so up to four hits per swing at s + 28, s + 49, s + 69 and s + 90 for a hero straight ahead 5.5 to 8.0 units away at the request (the second and third are one tick after their window opens, the tick the sequencer re-enters its strike state; the fourth window's first touch on a level hero is s + 90, one tick later than that re-entry tick s + 89, and s + 91 to s + 93 when the hero is only 2.0 to 3.0 away). Each hit deals 10 and rolls slow (draw 0 to 100 below 25, 25 of 101, 10 to 15 s). Gate s + 116, end path s + 117.

**Movement.** Rush outer 1 (the only archetype this kind uses). The three inner states have a band with hysteresis: the hold (inner 1) lasts while d is from 10 to 30; below 10 it switches to the back-off (inner 2), which keeps going until d is above the desired distance (14.0 to 26.0, drawn at creation and after each normal choice), not just above 10; above 30 it switches to the walk (inner 0), which keeps going until d is below the desired distance. So the plant walks in to 14 to 26, holds there, and after the hero steps inside 10 it backs away to the desired distance and holds again; a hero between the desired distance and 30 never moves it. The back-off steers to the point 32.0 behind the hero, facing the hero, at a net 9.9 units per second (clip 19, see the table of animations: it surges forward 12 ticks, backward 26 ticks and stands 22 ticks per 60-tick cycle). The walk is 15.0 units per second (0.2501 per tick). Every switch overshoots by one step (the motion of the switching tick still uses the old clip). The chase stop (the step dropped inside the radii sum of 4.675, the plant's 3.5 plus the hero's 1.175) applies only in sequencer states 0 to 3, so a walking or backing-off plant can walk into the hero and the push separates them. Turning is an arc (blend 0.3 in the goal's triangle, 0.1 twice per tick toward a goal in another triangle, SPEC-0038 Behavior 51), so a reversal from walking to backing off is not a pivot. Wander and patrol walk at 3.92 per second.

Limits. The plant cannot leave its navigation mesh (a border acts as a wall; the plants' posts are small islands, see Placements), so it walks no farther than the border toward a hero who stands off its mesh. A step is projected onto a slope while the ground gap is under 1.0 (cos a times the flat speed), and a body already off a ledge drops under gravity with its steps cancelled; the 2.0 edge guard reverses a step only when the ground gap before it is above 2.0 (SPEC-0038 Behavior 51, items 12 and 14). With a route to the hero (the hero's position on the same mesh) the plant routes round mesh obstacles; with no route the rush states steer straight at the hero, the leash counts up while the walk waypoint is 15.0 or more from the hero, and 181 ticks of that return the plant to its default state (a sentry walks home at 3.92 per second, a patrol resumes its pause or its walk, a wanderer resumes its goal; then the notice test, one per 32 ticks, can bring it back to agro). While it has no route the lob (a missile slot) is still chosen, and the swipe only when d is under 10 (SPEC-0038 Behavior 7, step 5g). A hero who leaves its notice band (beyond 120 scaled by his action state) while the plant is in agro does not end agro: the plant keeps walking in (above 30) and lobbing (under 60) until it loses sight (outer 9: it walks to the search point of SPEC-0038 Behavior 44 and gives up 121 ticks after it arrives) or until it is released by streaming (hero more than 280 units away: it is bound again later at full health, a sentry at its post, any other state where it stood).

Movement table (row 221; the Plant Gunner (220) and Plant Monster (219) use the same clips; ground; radius 3.5; ground turn 0.7; rush band 10 to 30, desired 14 to 26):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home | root | 2 or 4 (15) | 0.0653 | 3.92 | steer | arrival 0.5, notice |
| Approach (inner 0) | root | 21 (10) | 0.250 | 15.01 | steer | d below desired |
| Hold (inner 1) | none | 22 | 0 | 0 | aim 0.7 | d below 10 or above 30 |
| Back off (inner 2), below 10 | root, facing away from the point steered to | 23 (30, S1); the keys swing from 0.19 forward to 0.65 backward per tick | 0.165 backward | 9.90 | steer, back gait | d above desired |
| Hit (reaction kind 0) | root | 57 (15) | 0.499 falling to 0.067 | back 10.41 within the first 40 ticks (1.997 at tick 4, 3.742 at 8, 5.231 at 12, 6.515 at 16, 7.607 at 20, 8.520 at 24, 9.266 at 28, 9.831 at 32, 10.141 at 36, 10.408 at 40), none after | snap to attacker | gate 57; restarts on every hit |
| Dodge 53 / 54, 55 | root | 53 left, 54 right (20), 55 = the back-off loop | | side 13.00 to the plant's left (53) or right (54), nearly all of it in ticks 8 to 56 (peak 0.69 per tick at ticks 24 to 27); 55: back 9.90 per 60 ticks while it plays, so about 9.9 at its gate | | gate 77 / 60 |
| Swipe | root | 39 (30) | 0 to 0.177 | forward 4.281 over ticks 20 to 92 (stopped by the chase stop inside 4.675) | aim 1.0 | gate 116 |
| Confused (status 6) | root | 69 (57, loop) | about 0.013 to 0.075 | forward 1.725 per second | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root | 58 (33) | | back 5.80 over 132 ticks, nothing held | kept | timer 300 |
| Missing ids (16 to 18, 20, 28 to 32, 56, 60 to 62, 76, 127, 152 and the others of the animation table's gaps) | none | clip 0, no root | 0 | 0 | | |

The back-off clip moves in surges: 22 of its 60 ticks carry no travel, 12 go forward and 26 go backward at up to 0.65 per tick; a port that averages it to 0.165 per tick moves the same distance per cycle but loses the stagger.

**Hit and hurt windows.** Swipe windows above; lob release s + 4. Hittable in every state except the dodges and dead.

**Weapon reach.** Conventions are those of "Weapon reach tables" in the shared field behaviour. Row 221; High. The window columns are computed from the clip; the hit ticks above are authoritative (the second and third hits land one tick after their window's first tick, because the sequencer re-enters its strike state then; the fourth lands on its first touching tick, s + 90).

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 1 (B, clip 8) | w1 (4.0 x 1.0) | s+28 to s+39 (s+28 to s+39) | 5.2 to 7.9 / 0.5 to 4.5 / -3.7 to 0.9 | 1.2 to 12.4 | 2.9 to 13.9 | -3.5 to 5.0 |
| 1 (B, clip 8) | w2 (4.0 x 1.0) | s+48 to s+63 (s+48 to s+63) | 3.1 to 5.6 / 0.5 to 2.9 / 0.2 to 3.7 | 1.2 to 10.0 | 4.2 to 12.9 | -4.5 to 5.0 |
| 1 (B, clip 8) | w1 (4.0 x 1.0) | s+68 to s+83 (s+69 to s+83) | 4.3 to 8.1 / 1.3 to 4.6 / -4.5 to -0.2 | 3.0 to 12.6 | 7.1 to 16.6 | -2.5 to 7.0 |
| 1 (B, clip 8) | w2 (4.0 x 1.0) | s+88 to s+103 (s+90 to s+103) | 3.3 to 5.5 / 0.2 to 2.7 / 0.3 to 4.3 | 1.4 to 10.2 | 5.8 to 14.6 | -5.0 to 3.5 |

No swipe touches a level hero closer than 1.2 ahead of the plant at the tick. The reach is long (12.4 to 12.6 ahead at the tick, 16.6 from where the plant started) because the plant lunges forward during the swipe.

**Defence and counters.** No block (all block chances 0). Melee dodge: one roll per hero swing (decided on the first tick the swing is on, before its window), r2 = int[1, 100] below 40, 25 or 10 for a quick, normal or heavy swing (39 %, 24 %, 9 %), only when the hero is within 8.0 and the plant is inside the hero's 60-degree front arc, only when the defence hold is spent, and not while the plant runs its sequencer in a state other than 0, 1 and 5 (a strike or lob in progress cannot be dodged by melee, but a missile dodge can interrupt it). The dodge is animation 55 (clip 19), outer 5, to its gate (60 ticks, about 9.9 units backward), while it plays the plant cannot be hit; the defence hold is set to 60 at the start and, at the exit, redrawn int[60, 120]; the hold falls by 1 per tick and no defence is tried while it is 1 or more. Missile dodge: for each live hero shot (Roberta's, up to six) the path from the shot to its position plus 60 ticks of its velocity is tested against the plant's body every tick, with no latch, outside outer 10 and outside the sequencer's recovery state; each such tick rolls int[1, 100] below 25 (24 %), and a pass starts the side-step (53 or 54, int[0, 1]) with the same hold. The 24 % is a per-tick roll, not the chance that a shot is dodged: a shot that spends n ticks inside the look-ahead is dodged with 1 - 0.76^n (94 % at n = 10, 99.6 % at n = 20), so a shot fired from beyond a few units is practically always dodged except in the 60 to 120 ticks after a dodge or while the plant is in its swipe recovery or hit reaction. Hero Mote power attack objects are not tested by the missile defence.

Counter. Code 6 on slot 1, chance 5: the counter choice runs on every tick of a hit reaction (outer 10, clip 18, gate 57 ticks); code 6 is the only counter this kind has. Slot 1 is eligible on a tick when 0 < d < 15, the cosine of the plant's facing to the hero is above 0.9239 (a hit turns the plant to the attacker at weight 1.0, so this holds), and its cooldown is below 1; then one roll int[0, 100] below 5 (5 of 101 = 4.95 %) starts a swipe (the sequencer in state 0, the cooldown redrawn int[120, 300]) and ends the reaction clip. Two things limit it: the reaction slides the plant 10.41 units away from the hero (table above), so d must stay under 15, and the cooldown (a swipe redraws it at its end; it counts down only while the hero is attackable). With the cooldown spent and the hero standing still at distance d0 when he hits: d0 up to 4.6 keeps the plant inside 15 for all 57 ticks and the chance is 1 - (96/101)^57 = 94.5 %; d0 = 5.0 gives 35 eligible ticks and 83 %; d0 = 8.0 gives 18 and 60 %; d0 = 12 gives 7 and 30 %. The expected delay from the hit is about 20 ticks (the mean of the geometric draw); half of the counters come within 14 ticks. A hit while the plant is still on a swipe cooldown (for example a second hit 100 ticks after the swipe) draws no counter. A killing hit draws none (the plant is dead).

**Hero actions against this enemy.**

| Hero action | Result |
| --- | --- |
| Swing at a sentry, patrol or wander plant before it has noticed (or while it searches, or while it is stunned) | Damage doubled (8 with the starting sword), agro at once, hit reaction kind 0 (57 ticks, pushed back 10.4 units over the first 40); a stunned plant is doubled on every hit |
| Tor swing at a plant in agro | Defended by dodge with 39 % (quick), 24 % (normal), 9 % (heavy) when the plant is free to defend; else 4 damage and the push-back; the swipe counter follows with 94 % when the hero stands within 4.6 units, 83 % at 5, 60 % at 8 |
| Roberta shot | Dodged with 24 % on every tick the shot's look-ahead path meets the plant: practically always dodged unless the plant is in its 60 to 120 tick window after a dodge, in recovery or in a hit reaction; the sidestep is 13 units |
| Mote element attack (status) | Stun works (T = 2 does not block it); curse, slow, confusion and fire work; poison is blocked (target type 2) |
| Hero between 10 and 60 units away | The Spore Monster lobs a seed every 54 to 99 ticks (mean 84, about 1.4 s) until the count of its plants reaches five; where the count misses them (most places, "Seed spawn, step by step", step 1) it never stops, and seeds that find no free record or room raise nothing |
| Hero within 10 units | The plant backs off at 9.9 units per second and uses the swipe only inside 15 |
| Killing a Spore Monster | 35 HP; the plants it summoned stay and fight |
| Hero standing where a seed lands | The new spitter appears at the hero's feet (d under 3): it cannot spit until the hero moves out of its 3-unit band |

**Edge cases for implementers.**
- The row says shot count 5 and live limit 5; only the live limit applies. The shot count is the number of release windows the clip would need.
- The plants it summons stay counted until their objects are released: a killed spitter frees its summon slot about 20 ticks after the killing hit (its death countdown), not at the killing hit.
- Seeds still in the air are not counted, so with the hero far away (30 units and more) a seed can be lobbed before the previous one has landed, and more than five plants can result.
- The Spore Monster aims the seed at the hero's feet, not at a free spot.
- Its first normal choice after waking is the lob whenever the hero is 10 to 60 away: the lob is the highest slot (3) and has a 99 % chance.
- The flight starts 4 ticks after the B request (s + 4, s = c + 1); nothing lands before the landing time of the Distances table (for example s + 34 at 20 units).

**What a port most likely gets wrong.**
1. Spawning five plants per attack.
2. Spawning the plants at a fixed spot or in agro without the 4-tick lead and the flight time.
3. Letting the summon limit be 5 per room instead of 5 per Spore Monster, or making it work everywhere: at most places its plants are not counted and it goes on lobbing. Equally wrong: ignoring the region's own limit of 6 bound characters, which most Spore regions reach before the fifth plant (the per-step lists of mistakes are in "Seed spawn, step by step").
4. Treating reserved records as used up by kills. They are tried in record order and a record is unavailable only while a character is bound to it (alive, or a corpse until its release, about 20 ticks after a spitter's death); after that the same record is bound again by the next seed that lands, at full health.
5. Counter code 6 chance 5 read as rare: it is rolled every tick of the 57-tick reaction.
6. Giving the swipe one hit; it has four windows.
7. Missing the slow roll per hit.
8. Reading the missile dodge as "24 % of Roberta's shots miss". It is a roll on every tick a shot is on a collision course, so nearly every shot is dodged unless the plant is inside its 60 to 120 tick open window after a dodge, in swipe recovery or in a hit reaction.
9. Reading the counter as a flat 94 %. It needs the plant within 15 of the hero for the tick in question; the reaction slides it 10.41 units away over 40 ticks, and the swipe cooldown (120 to 300 ticks, redrawn at the end of every swipe, frozen while the hero is hurt) blocks it after a swipe.
10. Walking the patrol as a loop starting at point 0. The six patrol records are back and forth, begin by walking to point 1, and cannot reach their points at all (their mesh is an island); a build that gives them a clean route sends them across the Woods.
11. Putting both copies of a Woods region, or one copy chosen by story act, into the world. One copy of each region loads at a time: the base copy normally, the next-numbered copy while flag 512 is set and flag 513 is clear. The act (flags 82 to 84) chooses which regions exist.
12. Giving every Spore Monster the same drop. Base copies drop money or an item of group 0, the Farm Road one drops group 2, and the Growth Pod copies drop item 73 and nothing else. There is no experience or score.
13. Backing off only to 10 units. The back-off runs until the distance is above the desired distance (14 to 26), and the walk-in runs until it is below it; the hold is 10 to 30 only for a hero who comes and goes inside it.
14. Making the two side-steps the same: 53 goes to the plant's left, 54 (mirrored) to its right, 13 units each.
15. Forgetting that a stunned or searching plant counts as unaware: every hit on it is doubled, and a stunned plant is doubled on every hit.
16. Ignoring the attack manager: a Spore Monster with other agro enemies ahead of it in the list, or its own spitters (weight 1) on a low capacity, waits in line (stand-off square of 20) instead of lobbing or swiping.

**Death, corpse and revisits.** A hit that takes the health to 0 sets the health to 0 and runs the death hook on that tick: base state 16, all status timers cleared, and, once, the drop (above) and the death countdown set to 300. The plant is not stepped again; the corpse step requests animation 58 (clip 13) every tick, which starts it once on the next tick (cue 10), the plant slides 5.80 units back along its facing (turned to the attacker by the killing hit, so away from the hero) over 132 ticks and the death burst (effect 1201 at attach points 7 and 4) runs on clip ticks 119 to 128. The countdown starts when the clip's progress reaches 0.95 (tick 124 of the clip) and runs 300 ticks; the corpse sinks 1/180 unit per tick once the countdown is below 270; when it is below 0 the plant counts as gone (not targetable) and streaming releases it, about 425 ticks after the killing hit. A killing hit does not start a hit reaction or a counter. The plants it summoned keep fighting. Nothing is set or scored by the death itself: no flag, no score, no experience. Revisits: the death sets the record's kill bit (one per region copy; entity ids in the Woods table 8, 19, 51, 58, 64, 70, 100, 107, 113, 121, 155, 162, 174, 184, 208, 214; Farm Road 11), which stays set only if the world's kill block is stored when the world is released (replacement loads and saves store it; stream loads and interior trips do not). While the bit is set the record is never bound again, and no seed or trigger brings the Spore Monster back; if the bit was lost (stream load, interior trip, a new session of the world) every region reloads with its Spore Monster at full health at its disc post, in its default state. A trigger fire that clears and reloads the first region slot rebuilds the region from its disc record, so a Spore Monster that was alive but released (or whose region slot was reset) comes back at full health at its disc position, with a patrol restarted at point 1.

**Status effects on this enemy.** Target type 2 blocks poison only (the Leaf and Rock Mote attacks and the poison status); stun, curse, slow, confusion and fire all apply. Stun (Water Mote, 8 s): class state 4 every tick, play rate 0 (the pose freezes), no flinch, no attack, and every hit doubled. Curse: its swipe hits for half (5), the lob is unaffected (kind 8 deals no damage). Slow (Fog, Wind): play rate halved while a walk, rush or back-off clip plays, on the approach walk of an attack and in the follow-through, so those take twice as many ticks. The wind-up, strike and recovery of an attack keep their normal length, because the row's speed words replace the halved rate on the same tick; the cooldown and recovery timers count ticks as always (SPEC-0038 Behavior 44, other statuses). Confusion (Light, Sun): outer 11 unless the plant is in the sequencer; it plays animation 69 (clip 21, a mode 2 loop, no held-pose compounding) and creeps on about 1.7 units per second, with a slight wobble, toward the walk goal it had when the confusion began (after a back-off it stands in clip 0 facing away from that goal instead). It still chooses attacks every tick at the usual bands when it faces the hero, the lob included; inside 4.925 of the hero the choice is rolled twice per tick. Fire (Lava, Fire Motes): 2 HP every 2 s by default or the Mote's values; no freeze status exists. Only a Mote of kind 5 (the kind paired with target type 2) or kind 7 (Nova) gets the match bonus of SPEC-0036; a sword swing has none. A status that outlasts the plant's death is cleared at death.

**Update order, interruptions and edge cases.** Per tick: the plant's update resets the play rate, runs the status tick, then (unless it is dead, parked or held) steps the think loop once: pre-step (global pause, awareness countdown, alert flag, alarm countdown, class state switch) then the class state's handler. It is not stepped while the world is frozen or its zone is inactive, in base states 16, 25, 33, 36, 42, 53 and 55, or while its cell flag is 0 (it is then also not drawn and is released). The global AI pause puts it in state 20 (idle pick) and returns it afterwards (which scripted holds set that word is listed with the scripts, not here); the world freeze stops it entirely; neither depends on distance. The plant is released when the hero is more than 280 units away; a sentry is bound again at its disc post, a patrol or wanderer where it stood, all at full health. When the hero is hurt, knocked down or dead (not attackable) no new attack is chosen and the four cooldowns stand still; a running swipe finishes; a swipe that takes the hero to 0 HP sends the plant to the victory pose (animation 73, clip 16, 200 ticks, cue 2) and then back to its default state. On a hero swap the attack-manager capacity (3 x (weapon + armour index), from the new hero's gear) and all distances switch to the new hero on the next frame; the plant keeps its state. A world change releases the Woods' region slots with the world; the plant does not carry over. Two Spore Monsters (two regions in the two region slots): each has its own state, cooldowns and count of living plants it summoned (limit 5 each); they share the attack-manager list (up to 20 agro enemies of every area, capacity above) and the 10-slot enemy projectile pool; a seed's spawn-by-key search visits the first region slot (trigger-loaded region) before the second (the world-start region), so a Spore Monster of the second slot may bind a spitter that belongs to the first slot's region.

**Test vector without seeds (fight inside 15 units; Medium, computed from the disc values and not observed).** The Spore Monster is in agro, outer 1, inner 1 (hold), facing the hero (cosine 1.0); the hero stands still 8.0 units ahead on level ground (the plant's 3D distance equals its horizontal one); no other enemy; recovery 0; all cooldowns 0; the desired distance was drawn as 20.0. Assumed rolls: the slot 1 roll passes on tick 0. The plant's walk step is 0.2501 per tick (clip 3), the chase stop is at 4.675.
- Tick 0: normal choice. Slot 3: 8.0 is not above 10, refused. Slot 1: 0 < 8.0 < 15, cosine 1.0 > 0.9239, cooldown 0, roll int[1, 100] below 40 (39 %): chosen. Slot 1 cooldown = int[120, 300] (take 200); the desired and retreat words are redrawn; sequencer state 0. Because the choice replaces the outer state this tick, the back-off never starts. State 0: melee slot and d = 8.0 above its range 7.0, so the plant requests the walk (id 21, clip 3). If the 39 % roll fails, the plant instead starts the back-off (inner 2, id 23) and re-rolls every tick (geometric, mean 2.6 ticks) while it moves backward, so the sequencer is then entered with d already larger.
- Ticks 1 to 4: the plant steps 0.2501 per tick; d at the think of tick t is 8.0 - 0.2501 (t - 1): 8.000, 7.750, 7.500, 7.250.
- Tick 5: d = 6.9996, no longer above 7.0: state 1 on tick 6 (this tick's step still happens).
- Tick 6 (s): state 1: phase A (id 38) absent; B (id 39, clip 8) is requested and the sequencer enters state 2 in the same tick; d = 6.7495; cue 5 starts. The swing trail and the positional rumble request start at clip tick 24 (tick s + 24) and end at clip tick 96.
- The plant lunges: its steps are the key records of clip 8 times 0.25; it moves 0.393, 0.709, 0.387, 0.117, 0.152, 0.355 over keys 5 to 10 (ticks s + 20 to s + 43) and its distance reaches 4.636 by tick s + 44, inside the chase stop of 4.675 (states 0 to 3), after which it stands still at about 4.64 to 4.68 from the hero for the rest of the swipe.
- Tick 34 (s + 28): window 1 (weapon 1, keys 7 to 9) first touches: hit 1: 10 damage before armour; the slow roll int[0, 100] below 25 (25 of 101); the hero goes to the hurt state (no knockback); the plant goes to the follow-through (state 3, no C clip).
- Tick 55 (s + 49): window 2 (weapon 2, keys 12 to 15, opened on s + 48) re-enters the strike state, clears the hit list; hit 2 (10, a second slow roll). Tick 75 (s + 69): window 3 (weapon 1, keys 17 to 20): hit 3. Tick 96 (s + 90): window 4 (weapon 2, keys 22 to 25): hit 4. Total 40 before armour; chance of at least one slow over four hits 1 - (76/101)^4 = 68 %.
- Tick 122 (s + 116): the clip's gate passes; follow-through to recovery (no E clip) the same tick. Tick 123 (s + 117): the end path: outer 0, recovery countdown = int[15, 60] (take 40), slot 1 cooldown = int[120, 300] again (take 250). The hero has been in the hurt state since tick 34 (hits 20 ticks apart), so the cooldown has not run down at all; it starts running when the hero can act again (about tick 140 for a 44-tick flinch after the last hit).
- Ticks 124 on: outer 1 inner 1 with d about 4.7 < 10: inner 2, back-off (id 23), steering to the point 32 behind the hero at a net 9.9 per second in surges. The recovery ends at tick 163; with the hero attackable the choice runs again each tick: slot 3 is refused while d is 10 or less and is chosen with 99 % on the first tick d is above 10 (the lob starts and the back-off stops, see the seed vector); slot 1 stays on cooldown for 250 attackable ticks after the hero can act again.
- Counter variant: at tick 200 the hero hits the plant from 5.0 units with the slot 1 cooldown spent. The hit doubles nothing (agro), 4 damage, hit reaction kind 0 (clip 18) and the slide above start; each of the next 35 ticks rolls 5 of 101 for the counter; with, say, a pass on the 10th tick (tick 210) the swipe starts at once from state 0 with d = 5.0 + 4.7 = 9.7 above 7.0, so the plant walks back in (0.2501 per tick) about 11 ticks before its wind-up; without a pass the reaction ends at tick 257 and the plant is at 15.4 (hold between 10 and 30).

**Timeline test vector (Spore Monster in agro, outer 1 hold, hero standing 28.0 units away, no seeds alive, cooldowns 0).** The full tick-by-tick vector with the disc values of one placement is at the end of "Seed spawn, step by step". Summary: choice on tick 0 (slot 3 passes, 99 %), B 49 requested on tick 1, seed created on tick 5 (aim about 25 horizontally from the emit point, about 50 ticks of flight at speed 0.5), gate on tick 38, end path on tick 39 (recovery and cooldown each drawn int[15, 60]), the seed lands on tick 51 (50 to 52, by the pose of the hold clip; 46 ticks after release, about 26.3 units from the Spore Monster, 1.7 short of the hero) and a spitter (key 619) is bound there in agro. Next choice: the recovery and the cooldown both must be spent: at the earliest tick 54 and the latest 99, plus a 1 % geometric wait. Seeds 2 to 5 land between ticks 105 and 150, 159 and 249, 213 and 348, and 267 and 447 (mean 135, 219, 304 and 388). Where its plants are counted (region 1186) the slot is refused with five bound, so after the fifth seed the plant stays in the hold and uses only the swipe if the hero is inside 15; at most places they are not counted and it goes on lobbing at the same rate, with seeds that raise nothing until a plant dies. A hero standing at 28 units is hit by none of the spitters if they land within 3 units of him; once he steps 3 or more units away each spitter fires its 10-damage lob.

#### Seed spawn, step by step

Confidence: High for the chain, the gates, the draws, the arithmetic, the emit point and the landing ticks and places (level ground, hero standing still straight ahead); Medium-High (raised D711) for the launch tilt: the plant keeps none of it, because the bind flattens the steering facing to the horizontal and every ordinary tick rebuilds the basis from that flat facing (SPEC-0006 record runtime use); only the unused height lane of its home facing holds the tilt. A tick is 1/60 s. c is the tick of the choice and s = c + 1.

**Step 1. The choice and its live-count gate.**
1. Every agro tick runs in this order: the recovery countdown goes down by 1 when positive; the pre-steps; the normal choice; the outer switch. The recovery countdown therefore moves on every agro tick, whatever the hero is doing.
2. The normal choice does nothing at all, and no cooldown moves, unless the hero is attackable (not hurt, not knocked down, not otherwise busy). When it runs, each of the four slot cooldowns first goes down by 1 if positive, also while an attack is running. It then stops if an attack is running (outer 2). Otherwise it goes on only in outer 1, 3, 4 and 11, and only with the recovery countdown below 1.
3. Slot 3 is tested before slot 1. It passes when all of these hold: 10 < d < 60 (horizontal, both strict), facing cosine above 0 (strict), its cooldown below 1, a roll int[1, 100] below 100 (99 %), and the live count below the slot's limit of 5. A failed roll chooses nothing that tick and the test repeats on the next tick.
4. The live count. The Spore Monster keeps no list of its plants. Each plant carries a summoner word holding the character id of the Spore Monster that lobbed its seed (set at the bind, step 5; -1 on every other character). The count is made on the spot: it visits the characters whose entity id is below N, where N is the number of character objects, used or not, in the world's own block and its loaded slots (SPEC-0038 Behavior 47, item 8; the same for a second loaded world), and adds 1 for each whose summoner word equals this Spore Monster's id. A plant with an id of N or more is never counted. In the Woods the limit therefore works only for the Spore Monster of region 1186 (its reserved records have ids 9 to 13, N is 17); for region 1187 (ids 20 to 24, N 17) and the other fourteen regions (ids 52 and up) no plant is ever counted, and on the Farm Road (region 941, ids 12 to 16) it works only when N is 17 or more, which depends on the story state (High for the ids; Medium for the regions loaded together). Where nothing is counted the slot stays open for good: the Spore Monster goes on lobbing, and what limits the plants is the five reserved records, each bound once at a time, and the cap of 6 in the region, so many seeds raise nothing. A plant stays in the count from its bind until its object is released: killing it does not remove it (a spitter corpse is released about 20 ticks after the killing hit, so the entry leaves then), and a plant released while alive (the hero went more than 280 units away, or its slot was reloaded) leaves at once. Seeds in the air are not characters and are not counted. The slot is refused when the limit is not above the count, so it is refused at a count of 5.
5. On a choice: the slot cooldown is drawn as int[15, 60] (both ends possible), the shot counter and the release latch are cleared, and outer sub-state 2 starts with sequencer state 0. This first cooldown draw is overwritten at the end of the attack (step 2), so only the second draw matters for the next lob. If the attack manager holds this enemy waiting in line, the wait state is entered instead of the attack; that needs other attackers.
Mistakes: counting a plant as gone when it dies instead of when it is released; counting seeds in the air; making the count per room or per world; refusing only above 5; choosing again while an attack runs; letting the cooldowns run down while the hero is hurt or knocked down; counting a plant lobbed by another Spore Monster.

**Step 2. Release.**
1. Tick c: the sequencer's state 0 runs. For a missile slot with the Spore Monster and the hero both on the walk mesh it goes to state 1 at once; otherwise it turns toward the hero (weight 0.1 a tick) until the facing cosine is 0.95. Tick s = c + 1: the slot has no wind-up clip, so animation 49 is requested and state 2 starts. The animation start plays creature cue 4 of creature block 370 once, at the Spore Monster.
2. The release is the first tick on which the strike clip's current frame carries bit 0x20. Clip 12 has that bit on key 1 only (ticks 4 to 7 after the request), so the seed is created on tick s + 4 = c + 5. A latch then holds until the bit is gone (tick s + 8), so the four ticks of the window make one seed. The shot counter is 1, below the row's spawn count of 5, so the sequencer stays in state 2 for another window; the clip has none and ends: the gate passes on s + 37 and the end path runs on s + 38 = c + 39. One attack makes exactly one seed.
3. Emit point. Bit 0x20 alone selects emit point 0, the first attachment frame of the Spore Monster as posed by the previous tick's animation pass. The release comes inside the 8-tick cross-fade that starts the strike clip, so that pose is a blend of the strike clip with the pose the hold clip had at the request, and the point differs from lob to lob: 1.8 to 2.8 to the right of the facing (Open questions item 4), 4.4 to 4.8 up and 2.4 to 3.3 ahead of the Spore Monster's feet; the average over the hold clip is 2.2, 4.6 and 3.0. A port without the cross-fade can use that average. The strike clip has no root travel, so the Spore Monster does not step during the attack.
4. Aim point: the hero's feet on the release tick, plus a random horizontal offset of length e. e = U[0, 0] = 0 (the row's inaccuracy), plus 5.0 when the Spore Monster is outside the camera cone (the dot of the camera's forward vector and the unit vector from the camera to the Spore Monster is below 0.85), plus 3.0 when it is waiting in line. The offset direction has x and z each drawn in [-1, 1] and normalised. The aim is taken once, at the release; the seed is never steered, so a hero who moves after the release is missed.
5. Launch. d_h is the horizontal distance from the emit point to the aim point (not from the Spore Monster), v = 0.5 units a tick, T = d_h / 0.5 ticks. The horizontal velocity is 0.5 toward the aim point. The vertical velocity is vy = (0.5 g' T^2 + (aim height - emit height)) / T with g' = 32 / 3600 = 0.0088889 per tick squared. Every tick after that vy goes down by g' and then the position moves by the velocity. The seed's first move happens in the release tick itself (the projectile pool runs after the characters). The stored direction is the unit velocity. The lifetime is trunc(60 T) + 1 ticks (977 at the shortest), which never runs out first.
6. The projectile pool has ten slots shared by all enemies; the seed takes the first free one. When all ten are busy no seed is made, but the shot counter, the end path, the recovery and the cooldown run as if it had been.
Mistakes: releasing on every tick of the 4-tick window (four seeds); reading the spawn count 5 as five seeds; measuring T or the aim distance from the Spore Monster's origin instead of the emit point; launching from the origin or from the hero's feet; steering or re-aiming in flight; starting the flight a tick late (the pool moves it in the release tick); letting the Spore Monster step during the attack, or leaving it unturned (a missile slot turns it toward the hero every tick of the strike state at the row's aim turn weight 1.0, whatever the orient flag says; SPEC-0038 Behavior 13, state 2).

**Step 3. The seed in flight.**
1. Kind 8, damage 3.0, radius 1.0, element 2, spawn key 619, owner the Spore Monster. Nothing in the character hit test can touch it: it passes through the hero and every other character, and the damage is never used.
2. Visual kind 23: no model, no trail part (only visual kinds below 5 draw one), no spin (the spawner leaves the spin rate at 0; the row's 1.0 is not copied) and no scale. It is drawn by effect objects only: flight effect 2127, the same flight effect as the Darkest Faerie's aimed bolt, placed on the seed's frame every drawn frame; no second flight effect; and the flight ribbon that every enemy shot trails, a white additive band 1.0 wide and level over the last 8 ticks of flight (about 4 units long at this speed; SPEC-0029 Behavior 9). Effect 412, a one-shot pulse, plays at the ground point of a ground landing only. The appearance of 2127 and 412 is defined in the shared effect group.
3. Sounds: none from the seed. The only sound of the attack is creature cue 4 at the animation start (step 2). The landing cue the original sends is silent.
4. World contact is tested only once the seed is more than 2.0 units from where it started. Each tick, after the move, in this order: the ground (the seed's centre less than 1.0 above the ground height under it); the world cell's static meshes (a short segment trailing the seed along its velocity, about 1.25 units at most); the cell's collision primitives; world objects; moving objects within 150 units. Water surfaces, kill zones and other hazards are never asked: the seed falls to the ground surface under it, which under water is the floor. A tree or wall stops it only if it is one of the meshes, primitives or objects above.
Mistakes: giving the seed a model, a trail or a spin; letting it hit or push the hero; stopping it at water or a hazard; testing walls from the first tick; stopping it at the aim point instead of the ground.

**Step 4. Landing.**
The rule: the seed is released on the first update after which any contact of step 3 holds, at its position after that move. It is not moved to the aim point and not projected onto the ground. On level ground the contact is the centre dropping below 1.0, so the seed lands short of the aim point. Hero in front on level ground at horizontal distance D from the Spore Monster, update 1 being the release tick:

| D | Updates in flight | Lands on tick | Distance from the Spore Monster | Short of the aim point |
| --- | --- | --- | --- | --- |
| 11 | 13 to 15 | c + 17 to 19 | 9.5 to 9.9 | 1.1 to 1.5 |
| 20 | 30 to 32 | c + 34 to 36 | 18.0 to 18.4 | 1.6 to 2.0 |
| 28 | 46 to 48 | c + 50 to 52 | 26.0 to 26.4 | 1.6 to 2.0 |
| 40 | 70 to 72 | c + 74 to 76 | 38.2 to 38.8 | 1.2 to 1.8 |
| 59 | 109 to 111 | c + 113 to 115 | 57.6 to 58.0 | 1.0 to 1.4 |

(The ranges cover every pose of the hold clip at the request.)

Outcomes:
- Ground contact: effect 412 at the ground point, then the spawn request of step 5 at the seed's position.
- Tree, wall, collision primitive or object contact (Resolved, open question 3): the same request at the seed's position at the contact, which may be in the air. A release by the world is the same release as a ground landing; only a lifetime expiry and a world reset spawn nothing. Step 5 then puts the plant on the surface found within 8 units above that point.
- Owner dying in flight: each tick, before moving, the seed looks its owner up by id among the bound characters. A dead Spore Monster is still found (its corpse stays bound for about 425 ticks after the killing hit), so its seeds keep flying and land normally. When the owner is no longer found (the corpse is released, the hero is more than 280 units away, or the owner's slot is reloaded) the seed is released at once, where it is, even in the air: a plant is bound there whose summoner word names an owner that no longer exists, so it is counted by nobody.
- Expiry: never in play; an expiry in the air spawns nothing.
- Landing off the plant's navigation mesh or on a slope: nothing is tested. The plant is bound at the contact's x and z; the navigation mesh used is the one the record names; the slope only changes the height (step 5).
- World change or world reload: all pool slots are cleared when a world starts; a seed in the air is dropped and no plant appears.
- No free reserved record, or every block that has one is at its cap: nothing appears. The seed vanishes after its landing effect; there is no retry, and the attack's recovery and cooldown run as usual.
Mistakes: spawning at the aim point or at the hero; spawning on the ground only; spawning nothing for a wall or tree release; letting the owner's death or corpse remove the seed; spawning on expiry.

**Step 5. Binding (Resolved, open question 2).**
1. The block is never chosen by where the seed lands or by which region the Spore Monster belongs to. The search goes: the world's own embedded block first, then the created slots in slot-number order (slot 0 first, unloaded slots skipped), and stops at the first block that binds a plant. In the Shadowglen Woods world (two slots, A then B) the seeds of a Spore Monster in slot B's region are bound in slot A's region first when it has a free reserved record and room, even though it lies elsewhere. No world's own block holds a key-619 record, so the search always ends in the slots.
2. A block that already has as many bound characters as its cap is skipped. In the others, records are tried in record order and the first record qualifies when: its key is 619, its summon byte is above 0, no object is bound to it, and the block has a free object. If creating the character fails the next record is tried. A record is unavailable only while an object is bound to it (alive, or a corpse until released). Kills are not consulted.
3. The cap is the block's own: 6 for every Spore region (each is loaded into a script slot with the keep flag, which leaves the default of 6). It counts every bound character of the block: the Spore Monster, its neighbours, the other plants. A seed whose block is full is lost, whatever the summoner's own count says.
4. What is written and reset: the record's position and facing are overwritten with the seed's position and forward axis. The character is created from the record's monster row and reset as a new character: full health, all statuses clear, cooldowns 0, recovery 0, the summoner word set to the owner's id. The class state is set to agro (19); the alarm broadcast of that setter is skipped because the record's group byte is none. No arrival animation is requested (only characters bound by a breakable get one).
5. Position: the x and z of the seed. The height is the ground height found from 8.0 above the point (the highest ground at or below that, when any exists; this row is not a flyer); the ground entry and the zone of the plant come from the same probe. The plant's home point and home facing are set to this position and facing.
6. Facing: the seed's forward axis, which is the unit launch velocity (the shot has roll 0 and spin 0, so it keeps that axis for the whole flight). The plant keeps only the horizontal part: its heading is set at binding to the flattened axis, and its body facing, built from the full tilted axis at binding, is rebuilt from flattened directions on its first movement step, so no tilt lasts past the binding tick. The plant therefore starts level, facing along the horizontal line from the emit point toward the aim point (about 4 degrees off the Spore Monster's own facing at D = 28 straight ahead), and then turns toward the hero by its own hold (aim blend 0.25 a tick). Do not face it at the hero on the binding tick. High (from the game code; not run in the original). Not random.
7. Navigation mesh: the record's mesh index (0 to 3, the table below) picks one of its region's meshes for the plant; nothing checks that the landing point is on it.
8. Link to the owner: the summoner word only. There is no pointer, no list on the Spore Monster, and no reference from the plant to the Spore Monster.
9. The block's bound count rises by 1 at this moment.
Mistakes: binding in the Spore Monster's own region only; ignoring the cap of 6 and the neighbours' share of it; binding a record that has a corpse; binding the last record first; keeping the old health or state of a reused record; giving the plant the record's zero position; facing it at the hero by hand; having it start in state 5; counting an owner pointer.

**Step 6. The plant's first ticks.** L is the bind tick (the pool update, after every character has updated that tick).

| Tick | What happens |
| --- | --- |
| L | Bound. It is drawn from the next draw pass. No sound and no effect play. |
| L + 1 | First update. The outer sub-state is 0, so the attack choice cannot pick anything; the entry for its approach (keep distance) runs: outer 3, hold, animation 25, aim blend 0.25. |
| L + 2 | First possible choice (slot 0: 3 < d < 60, within 7.5 degrees of the hero, cooldown 0, recovery 0, roll below 100, hero attackable). Call it c_p. |
| L + 3 | Animation 34 requested (c_p + 1). |
| L + 27 | First seed spat (release bit on ticks 24 to 27 of the clip; first sight on c_p + 25). |
| L + 52 | Gate passes. |
| L + 53 | End path: recovery int[15, 30], cooldown int[60, 240]. |

A hero within 3 units never qualifies. A seed lands 1.0 to 1.5 short of the aim point, so a hero who has not moved is 1.0 to 1.5 from his plant and stays out of its band until he is 3 units away. A plant that cannot yet choose keeps holding and turning at weight 0.25.
Mistakes: an emerge animation or delay; letting it spit on its first update; using the hold band of the Spore Monster; letting it spit at the hero inside 3 units; starting it in wander.

**Step 7. The end.**
- Plant death: base state 16, death animation 58 (3 keys); the death countdown (10 ticks) starts when the clip passes 95 % and the corpse is released when it is below 0, about 20 ticks after the killing hit. The release lowers the block's bound count and the Spore Monster's live count by 1 and frees the record for the next seed (full health). Reserved plants drop nothing.
- Spore Monster death: its plants stay, keep fighting and stay counted for nobody; seeds already in flight land. Nothing tests the owner.
- Hero away: a plant or a Spore Monster more than 280 units from the hero is released (the plant's position and facing are written back into its record, which the next seed overwrites). The Spore Monster, a sentry, comes back at its disc point. Returning, it lobs again from a count of zero.
- Slot reload or world unload: every character of the slot or world is released and the records are read again; the seeds in the air are dropped. Plants never persist, and no plant death is remembered. The Spore Monster's own kill is remembered like any ordinary enemy's (SPEC-0006, Kill memory).
Mistakes: freeing the live count at the killing hit; removing plants when the Spore Monster dies; keeping plants across a region reload; remembering a plant's death; leaving a corpse in the count forever.

**Step 8. Reserved records of every placement.** All 18 Spore Monster placements are listed. In every region the five reserved records have key 619, default word 5, position (0, 0, 0) and facing (1, 0, 0), drop none, alarm group none; they are bound in record order. No region has fewer than five. "Plants at once" is the cap of 6 minus the Spore Monster minus the other records the streaming keeps bound for a hero within 60 units of the Spore Monster (records within 280 units of the hero); kills and released corpses raise it.

| Regions | Spore Monster at (x, y, z), facing | Default | Records | Reserved ordinals (mesh) | Other records (distance from the Spore Monster) | Plants at once |
| --- | --- | --- | --- | --- | --- | --- |
| 941 (Farm Road) | (-1269.17, 49.33, 964.28), (0.334, 0, 0.942) | 7 sentry | 11 | 2 to 6 (mesh 0) | 4 hidden spitters and 1 wandering spitter at (-1228.78, 60.27, 1007.81), state 5: 27.5 to 72.8 | 0 |
| 1186, 1187 | (-922.52, 64.08, 218.14), (0.737, 0, 0.676) | 7 sentry | 11 | 5 to 9 (mesh 0) | 3 hidden spitters 103 to 112, 1 hidden Poison Flower Monster 112.5, 1 Plant Gunner (default 6) 86.5 | 0 |
| 1209, 1210 | same point and facing | 7 sentry | 10 | 4 to 8 (mesh 0) | 3 hidden spitters 103 to 112, 1 Plant Gunner 86.5 | 1 |
| 1190, 1191, 1198, 1199, 1206, 1207 | (-1275.89, 34.53, 255.22), (-0.14, 0, -0.99) | 6 patrol | 7 | 2 to 6 (mesh 2) | 1 hidden melee Flower Monster 149.6 | 4 |
| 1213, 1214 | same point and facing | 5 wander | 6 | 1 to 5 (mesh 1) | none | 5 |
| 1192, 1193 | (-916.27, 50.90, -100.41), (1.0, 0, -0.013) | 7 sentry | 6 | 1 to 5 (mesh 1) | none | 5 |
| 1200, 1201 | same point and facing | 7 sentry | 8 | 1 to 5 (mesh 1) | 2 hidden spitters 403.8 and 434.0 (never bound for a hero within 60 of the Spore Monster) | 5 |
| 1267 (cut, not reachable) | (69.83, 0.00, 24.66), (0, 0, -1) | 0 | 8 | 3 to 7 (mesh 3) | 1 Plant Monster 10.6, 1 Plant Gunner 5.5 | 3 |

**Region 941 in detail (from the code; not run in the original; High).** Region 941 is loaded by the Farm Road module (pack 934) when flags 3, 4, 5 and 372 are clear. Its block holds eleven records: the Spore Monster, five reserved plants, four hidden spitters and one wandering spitter (at (-1228.78, 60.27, 1007.81), state 5). Streaming never binds the reserved plants; it binds the six others nearest-first within 280 units of the hero, which equals the block's cap of 6, so a landing seed binds nothing. Expected at (-1266, 977): 0 plants in 1,500 ticks. The count includes the Spore Monster, the hidden and wandering spitters and corpses until they are released (a spitter 20 ticks after its death clip starts: its 3-key clip reaches progress 0.95 on tick 9 and the timer of 10 then has to pass below 0; High). Killing one spitter lets one plant bind after its release, and a killed record is not bound again, so the freed place stays free for a plant. The zone part of the streaming test refuses none of the six (High, from the disc data): the ground under the hero's spot and under all six records belongs to zones 4 and 12 of the pack, and the pack's zone matrix marks both zones active from both.

The Spore Monster's ordinal is 1 in 941, 1190, 1191, 1198, 1199, 1206, 1207; 4 in 1186 and 1187; 3 in 1209 and 1210; 2 in 1267; 0 in the rest. In regions 941, 1186, 1187 and 1209 and 1210 the original therefore shows few or no plants from a Spore Monster's seeds until neighbours die. If a second Spore region is loaded at the same time in the Woods world, its Spore Monster takes room in the same shared search (step 5): the seeds of the Spore Monster in slot B bind slot A's free reserved records first.

**Seed rate: what the original does.**
- The gap between two choices is 39 + max(R, C): the attack takes 39 ticks from the choice to the end path, then the next choice waits for both the recovery R and the cooldown C, each drawn int[15, 60] at the end path (the cooldown from the end path's draw, not the choice's). Both count in ticks of 1/60 s. The recovery counts on every agro tick; the cooldown only on ticks on which the hero is attackable. The earliest choice is on end path + R or + C, whichever is later, so the gap is 54 to 99 ticks, mean 84.2 ticks (1.40 s), plus on average 0.01 ticks of the 1 % roll miss.
- Re-choice during the attack is impossible: the choice stops while outer 2 runs. A hit reaction or a dodge that interrupts the attack skips the end path, so the recovery and the cooldown are not redrawn: the next lob can then follow right after the reaction, since the recovery is still 0 and the cooldown has been counting since the choice.
- Time from the first choice to the landing (the bind) of plant k, hero in front at D, in seconds (mean, with the smallest and largest in brackets); the first choice comes one tick after the wake:

| D | Plant 1 | Plant 2 | Plant 5 |
| --- | --- | --- | --- |
| 11 | 0.30 | 1.70 (1.20 to 1.95) | 5.91 (3.90 to 6.90) |
| 20 | 0.58 | 1.99 (1.48 to 2.23) | 6.19 (4.18 to 7.18) |
| 28 | 0.85 | 2.25 (1.75 to 2.50) | 6.46 (4.45 to 7.45) |
| 40 | 1.25 | 2.65 (2.15 to 2.90) | 6.86 (4.85 to 7.85) |
| 59 | 1.90 | 3.30 (2.80 to 3.55) | 7.51 (5.50 to 8.50) |

The largest values leave out the extra ticks of a failed 99 percent roll.

- Overlap: with the hero 30 or more units away a seed lands more than 54 ticks after its choice, so a next lob can be chosen while the last seed is still in the air; the count ignores seeds in the air, so a sixth plant is possible, and each extra seed binds if its block has room.
What makes a build too fast: releasing the seed on each tick of the 4-tick window (four seeds a lob); reading the spawn count 5 as five seeds; drawing the cooldown only at the choice (it has run out during the 38-tick attack, so only the recovery gates the next lob: mean gap 76.5 instead of 84.2; with neither the gap falls to 39); counting in 1/30-second steps or in frames of another length; running the cooldowns while the hero is hurt or knocked down; counting the recovery after the choice test instead of before it; running the normal choice twice a tick; choosing again during the attack; counting a dead plant as freed at the killing hit instead of at its release (about 20 ticks later); ignoring the cap of 6 of the region (more plants than the original); letting the seed's flight be skipped (a plant appearing at the choice or the release).

**Test vector: region 1192 (Woods world, slot B), tick by tick.** Spore Monster at (-916.27, 50.90, -100.41), facing (1.0, 0, -0.013), sentry, in agro; hero standing at (-888.27, 50.90, -100.77), 28.0 units straight ahead; level ground at 50.90 assumed; one more region of the same world is not loaded or has no free reserved record; the Spore Monster is the only bound record (bound count 1 of 6); no seeds alive; cooldowns and recovery 0; the roll passes; the hold pose gives the emit point 2.90 ahead, 2.30 to the right and 4.60 up (near the average). Heights are above the Spore Monster's feet. Computed, not observed.

| Tick | Event |
| --- | --- |
| 0 | Choice: 10 < 28.0 < 60, cosine 1.0, live count 0, roll below 100. Cooldown C drawn int[15, 60] (overwritten on tick 39). State 0 then state 1. |
| 1 | Animation 49 requested; creature cue 4 of block 370 plays; state 2. |
| 2 to 4 | Clip cursor 0.5, 0.75, 1.0 keys; waiting for bit 0x20. |
| 5 | Bit seen on key 1: seed made at the emit point (2.90 ahead, 2.30 aside, 4.60 up), aim = hero's feet (e = 0), d_h = 25.21, T = 50.41, horizontal speed 0.5, vy at launch 0.1328 per tick, lifetime 3025. Update 1: 3.40 ahead, 4.72 up. Latch set; counter 1. |
| 14 | Update 10: 7.88 ahead, 5.44 up (vy 0.044). |
| 24 | Update 20: 12.86 ahead, 5.39 up. |
| 34 | Update 30: 17.84 ahead, 4.45 up. |
| 38 | Gate of animation 49 passes (s + 37). |
| 39 | End path: recovery R and cooldown C' each drawn int[15, 60]; outer 0. |
| 44 | Update 40: 22.82 ahead, 2.62 up. |
| 50 | Update 46: 25.80 ahead, 1.10 up (still above 1.0). |
| 51 | Update 47: 26.30 ahead (0.16 to the emit side), 0.81 up: below 1.0, so the seed is released. Effect 412 plays at the ground; the request for key 619 starts. The world's own block has no key-619 record; slot A is searched first (here assumed without a free reserved record); slot B (region 1192): bound count 1 below the cap 6, record ordinal 1 is the first unbound key-619 record, a free object exists. Record 1 gets position (-889.97, ground height, -100.75 give or take 0.16), facing = launch direction (5.2 degrees off the Spore Monster's facing, tilted 15 up on the binding tick only; level afterwards), and the spitter is bound in agro with summoner = the Spore Monster. Bound count 2; the live count stays 0 here, because the plants of this region are never counted (Step 1). |
| 52 | Spitter's first update (outer 0 to outer 3, hold). The hero is 1.7 units away: no choice is possible (band starts at 3). |
| 54 to 99 | The Spore Monster's next choice, on tick 39 + max(R, C') (mean 84; the 1 % roll miss adds a tick now and then). |

If the hero walks out to 6 units from the spitter by tick 60, its first choice is on the first tick with the cosine above 0.9914: tick 60 if it already faces him, its animation is requested on tick 61 and its first seed leaves on tick 85.

**Open questions.**
1. Reach geometry of the four swipe windows. Resolved: the general rule of the shared field behaviour with the distances of the Weapon reach table above. Stand-in only for a port without attachment frames (rewrite choice): a swipe touches a level hero from 1.2 to 12.6 ahead of the plant (to 16.6 from where it started).
2. Resolved: which block's cap applies to a summon landing in a region loaded into a created slot. The search never looks at the landing point: the world's own block first, then the created slots in order, and the first block that has a free matching reserved record and fewer bound characters than its own cap binds the plant. The cap that applies is that block's (6 for every Spore region); a full block is skipped and the next one tried (Seed spawn, step by step, step 5). High.
3. Resolved: whether a seed that touches a tree or wall before it reaches the ground still spawns the plant. It does: every release of a lobbed summon except a lifetime expiry and a world reset makes the spawn request at the seed's position, whether the release came from the ground, a static mesh, a collision primitive, an object or the owner vanishing. Which scenery stops it is read from the world's collision data, with no list of trees: a primitive of the cell (sphere, cylinder, box; cones are tested but none exists in the Woods) stops the seed when bit 0 of its id word is set and its mask word passes the world mask gate (SPEC-0018, Primitive class bits and mask gate), and the contact is the seed's own sphere (radius 1.0) at its position against the primitive. In the Shadowglen Woods pack the object chunk holds 313 cylinders, of which 302 have bit 0 set (4 have only bit 1 and 7 only bit 3, so they do not stop a seed), plus 70 spheres and 78 boxes with bit 0 set. Foliage patches of the key-4 tree kind add a solid trunk only against the hero (SPEC-0060), so they never stop a seed. High for the rule and the counts; what each cylinder depicts (tree, post or stone) is art data and is not needed. Default if a port lacks that collision data (rewrite choice): only ground contact stops the seed.
4. Resolved (High): the emit side. In the Spore Monster's own frame x runs along the first row of its placement basis (up cross facing, which points to the character's left in this right-handed world) and z along the facing. The first attachment frame has a negative x at the release, so the emit point lies to the RIGHT of the facing, at the place given in step 2 item 3, and a seed for a hero 20 to 59 units ahead lands 0.03 to 0.3 to the right of the line toward the aim. (With the strike clip alone, without the cross-fade, the point would be 1.77 right, 5.38 up and 3.06 ahead; the original never uses that pose here.) The clip is not mirrored. Resolved: a Spore Monster that streams out and back in keeps its character id. The id is the block's base id plus the record's ordinal in the block, written when the character is bound; it does not depend on which object slot the bind picks. A Spore Monster released by distance and bound again in the same region block therefore gets the same id, and every plant of it that is still bound is still counted. Only a whole region reload into a different created slot gives new ids (50 ids per created slot), and that discards the plants of the old load anyway. High. The look of effects 2127 (five emitters) and 412 (three emitters) is defined by their entries in the shared effect group (SPEC-0034 gives the emitter fields); the same two effects are the Darkest Faerie's aimed bolt (SPEC-0054). Default if unresolved (rewrite choice), for a port that cannot read those entries: any bolt-like flight effect and a small burst.
5. Resolved: what the patrol Spore Monsters do on screen. Their first target (route point 1) and every later point lie on other navigation meshes than the one they stand on, so the off-mesh rule of SPEC-0056 (Walkers held at a mesh edge, route points off the walker's mesh) applies to all six. A few ticks after the target is set (the goal latch runs out after one batch per 50 triangles of the mesh), the goal becomes the centre of the triangle of their own mesh that is nearest, by three-dimensional centre distance, to route point 1 (searched from that point shifted by at most 2.0, not from the Spore Monster). The Spore Monster walks to that centre at the patrol speed, arrives (below 0.25), plays its idle clip, turns toward the hero on every tick and stays there; the route never advances, so there is no pause and no second point. On the disc all six end on the same spot, the centre of triangle 6 of the Woods mesh at about (-1264.3, 29.8, 219.2), 38.1 units from (-1275.9, 34.5, 255.2), where all six are placed; the six stand stacked there until one notices the hero. They are not held at a mesh border and never cross a mesh. High.
6. Resolved: the volumes that fire the Woods region loads, and the Farm Road wave. The volume with script trigger index 3 is a rectangle record centred at (-1005.4, -61.0, 100.7) with stored extents 338.0, 384.2 and 158.7 (it loads the post-B regions 1186 and 1187 in story set 0); the volume with index 6 is a vertical cylinder whose base point is (-1354.4, -9.4, 179.5), with radius 107.8 and length 314 (it loads the meadow patrol regions 1190 and 1191 in story set 0; the patrol Spore Monsters' spot, about 109 units from the axis, lies just outside it). Indices 2 and 4 are the other two rectangles and index 5 a cylinder of the same pack (SPEC-0042, pack 1184, thread C). A volume fires when the hero is inside it (SPEC-0028, Trigger volume records). High for the indices and the region each one loads; Medium for the volume shapes (the third extent of a rectangle is read as stored). The Farm Road ambush wave's completion does not wait for the reserved spitters: the module's dead query answers 1 (dead) for a summon-reserved record that has no bound character, and for a bound one it answers 1 only when that character is in base state 16 or 42. The wave is therefore complete once the Spore Monster and every spitter that has actually been lobbed and is still bound are dead; spitters that were never lobbed, or that were released while alive (the hero went more than 280 units away), do not hold the wave open, and a released one counts as dead. High (read at the routine that answers the query).
7. Resolved: the camera shake of the swipe. Both swipe entries (the claws on attachment slots 0 and 1) are positional mode 0 with base intensity 1.0, inner radius 10, outer radius 50 and duration 0.5 s, and both start in the same tick (0.2 of the clip). Each start takes the intensity from the squared distance between the Spore Monster and the camera (full 1.0 up to 10 units, then 1 - (d^2 - 100) / 2600, zero beyond 50; SPEC-0034 section 5.3), and requests the camera shake of type 0 with that duration and strength: peak sway amplitude 0.3 x intensity (0.3 units at full intensity), straight up and down only, 12 cycles a second, rising linearly to the peak over the first 0.3 s and then, because the fade-out of 0.5 s is as long as the whole shake, dropping at 0.3 s to 0.4 of the peak and fading to zero at 0.5 s (SPEC-0027, Camera shake). The second entry only restarts the same shake from its beginning. Nothing starts when the effect pool has no free slot. The controller rumble gets the same intensity as its strength with the same 0.5 s. A camera 10 units behind the hero and a Spore Monster 12 units ahead of the hero is about 22 units from the camera, so the intensity is 0.85 and the peak 0.26. High for the entry values and the request arguments; Medium-High for the 0.4 drop (it follows the envelope rule of SPEC-0027 for a ramp as long as the shake). Not settled: the sample that the cue ids of the plant's sound block play. Default if unresolved (rewrite choice): any short claw whoosh, hit thud and death cry.
8. Resolved (D690, High for the rule): the attack manager holds a Spore Monster exactly as it holds any other agro enemy. Its approach routine is 1, not 3, so it is not exempt, and its weight is 5. It waits in line (stand-off point, idle clip, 600 to 800 ticks per point) on any frame on which it is not first on the list and the weights of the enemies listed before it add up to more than the capacity of the hero's gear (0 with the starting gear, so any listed enemy ahead of it holds it back; up to 39 or 42 with the best gear, which lets one weight-8 enemy and a Spore Monster fight together). Alone on the list, or first on it, it never waits. The order of the list turns over from frame to frame among enemies less than 5.0 apart, so which of two such enemies waits changes during a fight and cannot be fixed in advance; it is the rule of SPEC-0038 Behavior 45 and the stand-off square of 20 (the row's wait-in-line radius). What is held back is the start of the attack sequencer (SPEC-0038 Behavior 45, refused enemy).
9. Resolved for the word at +0xB4 (High): it is read as a float by the flyer goal-height rule, which runs only for rows whose Can Fly value is 1 or 2 and limits the height of the flyer's goal point; a Spore Monster (Can Fly 0) never reaches it, so the stored 100 has no effect. Resolved (D711, High): the two halves of +0xBC (1 and 1) are the row's footstep sound effect and footstep visual effect words; a whole-game search of the row's readers finds none for either, so they do nothing. Ignore them.
10. Resolved (High, from the disc data): the zone part of the streaming test for region 941's records. The hero's spot at (-1266, 977) and all six records stand on ground of zones 4 and 12, which are active from each other, so all six are bound and no plant can grow until one of them is killed and released (Seed spawn, step 8).

### Plant Gunner

**Player's answer (R-0149).** Close in: both of its slots work down to 0 units, it dodges only 39, 24 and 9 swings in 100 (shots 24 in 100 per roll, one roll each tick a shot is predicted to hit) with a 15 to 45 tick window, and its keep-distance never gives up, so the answer is simply to stay in melee range (SPEC-0038 Behavior 44).

Row 220, type 85, variant 1, spawn key 1622. A keep-distance shooter that fires a burst of four fast poison darts. Six placements, all patrols (default state 6) in Shadowglen Woods; none hidden, none in an alarm group. Confidence: High for the row, the burst arithmetic, the movement rule and the patrol routine.

**Identity and tunables.** HP 35; approach 3 (keep distance): desired band 10.0 to 20.0 (desired = 10.0 + 10.0 f, 12.0 to 18.0), retreat band 20.0 to 30.0 (the retreat distance is a draw from 20.0 to 30.0 made with the desired distance); radius 3.5, height 7.0; weight 5; target type 2; recovery int[60, 120] (the row stores 60 and 120 in reverse order; the draw takes either order); hold aim: the keep-distance blend 0.25 then the row turn weight 0.7 in the same tick (effective 0.78, SPEC-0038 Behavior 44); notice and search as the family table (band 5 to 100, chance 70 to 25). Weapon volumes unused by its one attack.

| k | Type | Band (strict) | Chance | Facing cosine above | Cooldown draw | Speeds (wind-up, strike, recovery) | Damage / knockback | Status | Counter |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0, 1, 3 | unused | | | | | | | | |
| 2 | missile, flight mode 0 (straight), four shots | 5 to 40 | 50, 49 % | 0.0 | int[120, 240] | 2.0, 1.0, 1.0 | 16 / 0 per shot | status 2 (poison), chance 25, int[600, 900] / 60 = 10 to 15 s | code 6, chance 25 |

Projectile: launch speed 2.0 units per tick, range 60 (lifetime trunc(60 / 2) = 30 ticks), radius 0.2, spawn count 4, no aim inaccuracy, no effect ids, visual kind 0. No model and no effect is drawn for the four shots, only the flight ribbon that every pool shot trails (SPEC-0029 Behavior 9: a white additive band 1.0 wide, level, over the last 8 ticks of flight, so up to 16 units long at this speed): visual kind 0 draws only a model part from the plant's model-set table (counter 0 to 3 request parts 1, 7, 8 and 9), and the plant's set holds only the body, so all four are null; the shots still move, hit and do their damage and poison. The only other visual of the attack is the strike clip's swing trail on the plant's own body (High for its start; SPEC-0034 section 3.8). From the code and disc data; not run in the original; High (SPEC-0029, Shots with no part).

**Animations (this kind's table).** Idle 0 is clip 0 (30 keys, loop). Patrol and wander walk 2 and 4 are clip 1 (15 keys, loop; 3.92 units per second). Keep-distance hold 25 is clip 2 (20 keys, loop). Walk toward the hero 24 is clip 3 (10 keys, loop; 15.0 units per second); back-off 26 and 27 are clip 19 (30 keys at speed byte 1, 60 ticks per cycle; 9.9 units per second backward). Slot 2: A 43 is clip 9 (15 keys, one shot), B 44 is clip 10 (43 keys, one shot, travels forward 13.0 units over the clip, release bit 0x20 on keys 7, 14, 22 and 30). Melee dodge 55 is clip 19; missile dodge 53 and 54 are clip 14 (20 keys, gate 77, 13 units sideways); hit reaction 57 is clip 18 (15 keys, gate 57, pushed back 10.41 units); death 58 is clip 13 (33 keys); victory 73 is clip 16. Emerge 10 is clip 17 and hide 9 is clip 4 but this kind is never hidden. Alert 18 and search 16 are absent.

**Start and wake.** Patrol (state 6): the path index in the record, pauses int[120, 480] on four records and int[0, 240] on two. Notice as in the family section; a pass goes to agro on the same tick (no alert animation), a failed second test starts the search timer int[60, 239] (the plant stands facing the hero's last position and re-tests at each awareness cycle).

**Per-tick order.** As SPEC-0038 Behavior 44: recovery countdown, guard reset, missile defence (24 %), melee defence, lost-sight test, normal choice (slot 2), counter choice (slot 2 during hit reactions), distance-hide gate (off, and the plant is not in outer 1 anyway), outer switch (outer 3 keep-distance sub-states), agro tail.

**State table.**

| State | Animation id -> clip | Keys | Gate | Exits |
| --- | --- | --- | --- | --- |
| Keep hold (outer 3, inner 4) | 25 -> clip 2 | 20, loop | none | d above 20.0 to inner 3; d below 10.0 to inner 5; otherwise d below 20.0 to inner 6 |
| Walk in (inner 3) | 24 -> clip 3 | 10, loop | none | d below 20.0 to inner 6 (the retreat minimum equals the desired maximum, so the desired band is never reached) |
| Back off (inner 5) | 26 -> clip 19 | 30, loop | none | d above desired to inner 4; otherwise d below 20.0 to inner 6 (always true here, since desired is at most 18, so this state lasts one tick) |
| Retreat (inner 6) | 24 -> clip 3, faces away | 10, loop | none | d at or above the retreat distance to inner 4 |
| Burst (slot 2) | A 43 -> clip 9 (rate 2.0); B 44 -> clip 10; C, D, E skipped | 15, 43 | A 29, B 167 | end path |
| Melee dodge (outer 5) | 55 -> clip 19 | 30 | 60 | defence exit |
| Missile dodge (outer 6) | 53 or 54 -> clip 14 | 20 | 77 | defence exit |
| Hit reaction (outer 10) | 57 -> clip 18 | 15 | 57 | outer 0 |
| Dead | 58 -> clip 13 | 33 | 128 (0.95 at 124) | corpse released after about 425 ticks |

**Attack chooser.** Only slot 2: 5 < d < 40, facing cosine above 0.0 (the plant must face roughly toward the hero: during a retreat it faces away and cannot fire), cooldown int[120, 240] spent, recovery below 1, roll below 50 (49 % per tick). A missile slot passes the charge rule. The choice can be made in outer 1, 3, 4 and 11; with approach 3 the plant is in outer 3.

Burst: choice on c; state 0 for a missile slot continues once the hero and the steer point are on the walk mesh; s = c + 1: A 43 requested with the wind-up speed word 2.0 (the clip plays at twice the rate; gate 29); B 44 is requested on s + 29 by state 1, so the pass of that tick still runs at the wind-up word 2.0 (half a key) and the later passes at the strike word 1.0; the four shots are created on s + 56, s + 84, s + 116 and s + 148 (the first tick on which each release bit is seen, at B + 27, + 55, + 87 and + 119; each run of the bit lasts 4 ticks and the pending flag re-arms between runs, so each run fires one shot, emit point 0). After the fourth shot the sequencer goes to state 3, waits for B's gate on s + 196 (B + 167) and the end path runs on s + 197 (recovery int[60, 120], cooldown redrawn int[120, 240]). A whole burst lasts about 198 ticks. The orient flag is 0, but a missile slot still turns the plant toward the hero every tick of the strike state at the row's ground aim turn weight (SPEC-0038 Behavior 13, state 2); each shot is aimed independently from the launch point to the hero's position + (0, 2.5, 0) at the moment it is created, with no scatter, plus 5.0 units of random horizontal scatter (a random unit direction times 5.0) when the plant is outside the camera cone (dot of the camera's forward vector and the direction from the camera to the plant below 0.85), plus 3.0 while it is waiting in line. During B the clip's root travel carries the plant forward 13 units in the direction it faces (4.5 units per second), within the usual chase-stop rule near the hero.

Shot: speed 2.0 per tick, lifetime 30 ticks (it reaches 60 units), radius 0.2, straight flight with no gravity, ends on the ground, the world or a character. On contact with the hero's body: 16 damage (minus armour; the shield value counts only for a blocked hit), then a draw int[0, 100] at most 25 (26 of 101) applies poison for 10 to 15 s (default 2 HP every 4 s, never below 1 HP). A blocked hit (hero guarding, shot heading against the hero's facing) deals max(1, a quarter of what the shield value and the armour leave), cut to a whole number, and no poison.

**Movement (keep distance, outer 3).** The row's retreat band begins where the desired band ends (both at 20.0), so the plant never settles inside the desired band. Inner 4 (hold) sends it to walk-in when d is above 20, to back-off when d is below 10 and otherwise to retreat (inner 6) because d is below the retreat minimum 20. The walk-in (inner 3) sends it to retreat as soon as d is below 20 (the check that follows the desired-distance check always wins, since the desired distance is at most 18). The retreat runs away at 15 units per second (the forward walk clip, facing away) until d is at least the retreat distance (a draw from 20 to 30), then the hold sends it to walk in again while d is above 20. The Gunner therefore paces between 20 and its retreat distance (up to 30) from a standing hero, facing the hero during the walk-in and the hold and facing away during the retreat; one cycle takes up to about 80 ticks. It fires only while facing roughly toward the hero (walk-in and hold), not during a retreat. The back-off (entered from the hold when d is below 10) lasts a single tick: on its first tick d is still below the desired distance (12 to 18) and below the retreat minimum 20, so it passes straight to the retreat. A hero who closes in therefore sees the Gunner turn and run; it never walks backward for any visible time.

Movement table: the Spore Monster's table (same clips) with the keep-distance ids: walk-in and retreat play 24 (the 15.01 per second forward clip, 0.250 per tick; the retreat turns its back by the steering blend, 0.3 in the goal's triangle and 0.1 twice per tick toward another triangle, so it runs in an arc while it turns), back-off asks for 26 (9.90 per second backward) for its single tick only, hold plays 25 (no root, aim 0.25 then 0.7). Each pacing reversal therefore takes the turning arc of SPEC-0038 Behavior 51 item 6 (to come within 10 degrees, from 90 / 170 degrees off: 7 / 12 ticks when the goal lies in its own mesh triangle, 12 / 22 when it lies in another one), plus one extra step at each switch (item 9).

**Sounds and clip effects.** Block 370 (High). 43 -> 3 (draws back, on s); 44 -> 5 (one swipe cue on s + 29 for the whole burst: the four shots make no sound of their own); 2, 4, 11, 21, 23, 24, 26, 27, 55 and 69 -> 0 (movement, loop); 53 and 54 -> 8 (side-step); 6 and 73 -> 2 (patrol fidget, victory pose); 57 -> 9 (hurt); 58 -> 10 (dies). There is no notice cue. Clip effects: during the burst clip 44, from 0.20 to 0.80 (about ticks 34 to 134 of the clip), two swing trails, from attachment points 0 and 1 to point 4, each with a shake (0.5 s, strength 1.0, radii 10 and 50); 58 at 0.90: effect 1201 on the ground at points 7 and 4.

**Hit and hurt windows.** Shot creation ticks above. The plant is hittable in every state except the two dodges and dead. A hit cancels a burst in progress without the end path; shots already in the air keep flying.

**Defence and counters.** Melee dodge 40, 25, 10 (39 %, 24 %, 9 % by swing weight), block 0; missile dodge 25 % (24 of 100 per roll, one roll on every tick a hero shot is predicted to hit); hold 60; timer int[15, 45]. Counter code 6 on slot 2 (chance 25): on every tick of the 57-tick hit reaction the counter choice finds slot 2 eligible when 5 < d < 40, the facing cosine is above 0 and the cooldown is spent, and rolls int[0, 100] below 25 (25 of 101); the burst begins within about 4 ticks of the hit and interrupts the reaction.

**Hero actions against this enemy.**

| Hero action | Result |
| --- | --- |
| Swing at a patrolling plant that has not noticed | Damage doubled (8 with the starting sword), agro and reaction kind 0 at once; HP 35 leaves 27 |
| Tor swing at a plant in agro | Dodged 39 % (quick), 24 % (normal), 9 % (heavy); else 4 damage, push-back 10.4 units (restarted on every hit), burst counter nearly certain |
| Roberta shot | A 24 % dodge roll on every tick the shot is predicted to hit (while the defence hold is spent and the plant is not in a hit reaction), so a shot seen coming for several ticks is usually dodged |
| Hero beyond 40 units | The plant never fires; it walks in while d is above 20 |
| Hero inside 5 units | No burst (the band begins at 5); the plant retreats |
| Hero walks straight at the plant | The plant retreats at 15 units per second, faster than the hero walks, and fires when it stops and turns |
| Killing a Plant Gunner | 35 HP; corpse after about 425 ticks |

**Edge cases for implementers.**
- The wind-up clip runs at twice speed because the row's wind-up speed word is 2.0; the strike clip runs at 1.0.
- Each release window gives exactly one shot; the row's count of 4 equals the four windows, so the burst ends on the fourth.
- Row recovery 60 and 120 in reverse order are one range int[60, 120].
- The plant retreats facing away, so it cannot start a burst in the middle of a retreat; the burst starts in the walk-in or the hold.
- Shots ignore the plant's facing: a plant that turned its back during the sequencer still fires toward the hero.
- The burst carries the plant 13 units forward along its facing.

**What a port most likely gets wrong.**
1. Giving the Gunner a fixed standoff distance: it oscillates between walking in and retreating.
2. Firing at once at 4 shots a tick or all four on one tick: the shots are 28 to 32 ticks apart.
3. Forgetting the 5-unit scatter when the plant is outside the camera cone.
4. Using the wind-up speed word as a stat of the strike (the 2.0 applies to the wind-up clip only).
5. Poison on every shot (25 %) or a lasting 120 s poison (10 to 15 s).
6. Letting the plant fire from d under 5 or over 40.
7. Forgetting that the burst interrupts a hit reaction by the counter.

**Timeline test vector (patrol plant, hero standing 25.0 units away, already noticed and in agro, outer 3 walking in, cooldowns 0, plant facing the hero).** Tick 0: normal choice, d = 25 inside 5 to 40: c = 0 + G (G geometric, 49 % per tick, mean 1; the plant may have walked a little closer first). s = c + 1: A requested (plays at rate 2.0). s + 29: B requested; during B the plant drifts forward about 13 units along its facing (to about 12 units from the hero). Shots at s + 56, s + 84, s + 116, s + 148; each is aimed at the hero's feet + 2.5 up at the moment of creation and hits a standing hero about 3 to 11 ticks later (speed 2.0; the emit point moves forward with the clip, Distances and ranged reach) (a standing hero in the camera view takes 16 per hit, 64 for the volley, and each hit has a 26 in 101 chance of 10 to 15 seconds of poison). s + 196: gate; s + 197: end path (recovery 60 to 120, cooldown redrawn 120 to 240). The next burst begins no earlier than s + 197 + 120 and no later than about s + 197 + 240 + waiting time: so by tick 600 the plant has fired two volleys (the second with its choice between about 320 and 440 and its shots over the following 150 ticks); a third burst begins after tick 600 in most draws. Between volleys the plant paces between 20 and 30 units as described.

**Open questions.**
1. Resolved (High; proactive (open question sweep, round 5)): the 5 to 40 band is tested against the horizontal distance. The shared distance helper zeroes the height difference before taking the length (see the Flower Monster item above).
2. Resolved (High): whether a patrolling plant that is hit while walking away from the path point resumes its path from the start. It does not: after losing the hero it goes to state 0, then to the default state again. The path is set up only once per bind and neither the fight nor the state change touches the current point, so it walks on to the point it had.
3. The facing used while a Gunner is retreating (it faces its move direction, away from the hero). Default: as stated.

### Plant Monster

Row 219, type 85, variant 0, spawn key 1621. A heavy melee plant with a hold-and-throw grab (no damage) and a four-hit poison claw; the player meets one, patrolling in Shadowglen Woods, and beats it with heavy swings (it dodges most quick ones) while staying out of the grab's 60-degree front. One placement in play (default state 6, Shadowglen Woods; path 6, pauses int[120, 480]), one in the cut test pack. Confidence: High for the row, the claw, the defence, the grab and the patrol.

**Identity and tunables.** HP 50; approach 1 (rush band 3.0 to 10.0; desired 3.0 + 7.0 f = 4.4 to 8.6; back-off point 12.0 behind the hero); radius 3.5, height 7.0; weight 5; target type 4 (immune to stun: Water Motes do not stun it); recovery int[15, 60]; hold turn weight 0.7; notice and search as the family table; death 300; weapons 1 to 4 radius 4.0, length 1.0.

| k | Type | Band (strict) | Chance | Facing cosine above | Range | Cooldown draw | Speeds | Damage / knockback | Status | Counter |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | melee grab-and-throw (flag 0x08), orient 1 | 0 to 20 | 25, 24 % | 0.0 | 9.0 | int[600, 900] | 1, 1, 1 | 20 / 0 (not applied, see below) | none | code 6, chance 50 |
| 1 | melee claw, four windows | 0 to 10 | 40, 39 % | 0.9239 | 7.0 | int[120, 180] | 1, 1, 1 | 7 / 0 per hit | status 2 (poison), chance 50, int[600, 900] / 60 = 10 to 15 s | none |
| 2, 3 | unused | | | | | | | | | |

Throw speed 15.0 (slot 0). Mote drain 0.

**Animations (this kind's table).** Idle 0 is clip 0 (30 keys, loop); wander and patrol walk 2 and 4 are clip 1 (15 keys, loop; 3.92 units per second); rush walk 21 is clip 3 (10 keys, loop; 15.0 units per second); hold 22 is clip 2 (20 keys); back-off 23 and melee dodge 55 are clip 19 (30 keys at speed byte 1; 9.9 units per second backward, gate 60); missile dodge 53 and 54 are clip 14 (gate 77); hit reaction 57 is clip 18 (gate 57); death 58 is clip 13 (gates 128 and 124); emerge 10 is clip 17, hide 9 clip 4 (unused, never hidden); 81 clip 4; 82 clip 17. Slot 0: A 33 absent; B 34 is clip 5 (7 keys, one shot, gate 25, bits 0x4 and 0x8 on the last key); C 35 is clip 6 (38 keys, bits 0x4 and 0x8 on key 0, bit 0x4 on keys 1 to 27, bits 0x20 and 0x4 on key 28, no weapon bit after that, gate 148); D 36 is clip 7 (12 keys); E 37 is clip 20 (10 keys). Slot 1: B 39 is clip 8 (30 keys, gate 116, weapon bit 1 on keys 7 to 9 and 17 to 20, weapon bit 2 on keys 12 to 15 and 22 to 25); A, C, D, E absent. Alert 18 and search 16 absent.

**Start and wake.** Patrol (state 6) as in the family section; a notice pass goes to agro on the same tick; a failed second test starts the int[60, 239] search. A hit takes agro with doubled damage and reaction kind 0.

**Per-tick order.** As SPEC-0038 Behavior 44: recovery countdown, guard reset, missile defence (24 %), melee defence (74 to 89 %), lost-sight test (not run while a grab slot's sequencer is active), normal choice (slots 1 then 0), counter choice (slot 0 during hit reactions), distance-hide gate (off), outer switch, agro tail. The held hero is released as soon as the plant's sequencer leaves its strike state.

**State table.**

| State | Animation id -> clip | Keys | Gate | Exits |
| --- | --- | --- | --- | --- |
| Rush hold (outer 1, inner 1) | 22 -> clip 2 | 20, loop | none | d below 3.0 to inner 2; d above 10.0 to inner 0 |
| Rush walk | 21 -> clip 3 | 10, loop | none | d below desired to inner 1 |
| Back off | 23 -> clip 19 | 30, loop | none | d above desired to inner 1 |
| Slot 1 claw | B 39 -> clip 8; others skipped | 30 | B 116 | end path |
| Slot 0 grab | A skipped; B 34 -> clip 5; on a catch C 35 -> clip 6 (the hold, the throw and the rest of the clip); on a failed catch E 37 -> clip 20; D 36 -> clip 7 is not played by the grab | 7, 38, 10 | B 25, C 148, E 37 | end path s + 150 (catch: throw s + 113, C's gate s + 149) or s + 40 (miss: E's gate); the grab flag skips E after a catch |
| Melee dodge (outer 5) | 55 -> clip 19 | 30 | 60 | defence exit |
| Missile dodge (outer 6) | 53 or 54 -> clip 14 | 20 | 77 | defence exit |
| Hit reaction | 57 -> clip 18 | 15 | 57 | outer 0 |
| Dead | 58 -> clip 13 | 33 | 128 | corpse after about 425 ticks |

**Attack chooser.** Slot 1 is tested before slot 0 (slots go down from the highest used: 1, then 0). Slot 1: 0 < d < 10, cosine above 0.9239, cooldown int[120, 180], roll below 40 (39 %). Slot 0: 0 < d < 20, cosine above 0.0, cooldown int[600, 900], roll below 25 (24 %). A melee slot walks to its range first (7.0 for the claw, 9.0 for the grab) with gait 0 (15 units per second).

Claw: s = first tick of state 1. B 39 on s; four hits of 7 at s + 28, s + 49, s + 69 and s + 90 (weapons 1 and 2, each window re-arming the hit list; the second and third hits come one tick after their window opens, the fourth on its first touching tick, s + 90, for a hero 3.5 or more ahead); each hit rolls poison with a draw int[0, 100] below 50 (50 of 101) for 10 to 15 s. Gate s + 116, end path s + 117. B moves the plant forward 4.28 units.

Grab: choice on c; state 0 walks until d is at most 9.0, then state 1 (the orient flag aims the plant at the hero at weight 1.0 in states 1 to 3, except while the hero is held); B 34 requested on s. On s + 1 (the first tick of the strike state) the grab machine runs its choose step: if the plant's facing dot toward the hero is above 0.5, d is below 9.0, the hero's touched flag is clear (no stun test) and the path to the grab point is clear, the hero is put into base state 53 (held; carried at the plant's attach point) and a rumble of 0.7 for 1.0 s starts (once; it does not repeat during the hold), and in the same tick the machine requests the follow-through C (id 35, clip 6, 38 keys) at the strike word 1.0, replacing clip 5. The hero stays held while any enemy is in the strike state with a grab slot. Clip 6 carries the release bit 0x20 on key 28, first seen on s + 113: the hero is thrown with velocity normalize(15 x facing + 8 x up) x 15.0 and takes a take-hit of damage 0 (the 20 in the row is never applied: a grab deals 0 on every row). The sequencer then goes to its follow-through state (not its blocked state): clip 6 plays on to its gate on s + 149, the plant turning to the thrown hero at weight 1.0 each tick, and the end path runs on s + 150 (recovery int[15, 60], cooldown redrawn int[600, 900]; no recovery clip after a catch, flag 0x08; the D clip, id 36, is not played). If the choose step fails, the machine's recover state requests the recovery clip E (id 37, clip 20, 10 keys) on s + 2; the strike state waits for its gate (s + 39) and the end path runs on s + 40, with no contact (High). So on shipped data the Plant Monster's grab is a hold of 112 ticks ended by a harmless throw.

**Movement.** Rush outer 1 only; 0.25 units per tick forward, 0.165 backward, with the chase stop in sequencer states 0 to 3. Movement table: the Spore Monster's table (same clips, same speeds, turn 0.7, radius 3.5) with the rush band 3 to 10 (desired 4.4 to 8.6, back-off below 3) and one difference: the claw does not turn (only the grab slot aims), so it keeps the heading it starts with, where the Spore Monster's swipe follows the hero. The claw ends 4.67 from a hero who stood still, inside the hold band, so the plant stays and turns to him. Its clip 0 has no root, so its idle, hide and hold stand still (it does not creep like the Flower Monsters).

**Sounds and clip effects.** Block 370 (High). 34 -> 6 (bite, the grab's reach); 35 -> 7 (bite snap, on the tick of the catch); 39 -> 5 (claw, one cue for the four windows); 2, 4, 11, 21, 23, 24, 26 and 55 -> 0 (movement, loop); 53 and 54 -> 8 (side-step); 6 and 73 -> 2 (patrol fidget, victory pose); 57 -> 9 (hurt); 58 -> 10 (dies). The missed-grab recovery 37 and the confused walk 69 are silent. Clip effects: 39 from 0.20 to 0.80: the two swing trails and the shake of the Spore Monster's swipe (0.5 s, strength 1.0, radii 10 and 50); 58 at 0.90: effect 1201 on the ground at attachment points 7 and 4.

**Hit and hurt windows.** Claw hits above; grab s + 1, throw s + 113; hittable in every state except the dodges and dead. The hit reaction pushes the plant back about 10.4 units over 57 ticks.

**Weapon reach.** Conventions are those of "Weapon reach tables" in the shared field behaviour. Row 219; High. The window columns are computed from the clip; the hit ticks above are authoritative. The claw is the same clip and geometry as the Spore Monster's swipe.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 1 (B, clip 8) | w1 (4.0 x 1.0) | s+28 to s+39 (s+28 to s+39) | 5.2 to 7.9 / 0.5 to 4.5 / -3.7 to 0.9 | 1.2 to 12.4 | 2.9 to 13.9 | -3.5 to 5.0 |
| 1 (B, clip 8) | w2 (4.0 x 1.0) | s+48 to s+63 (s+48 to s+63) | 3.1 to 5.6 / 0.5 to 2.9 / 0.2 to 3.7 | 1.2 to 10.0 | 4.2 to 12.9 | -4.5 to 5.0 |
| 1 (B, clip 8) | w1 (4.0 x 1.0) | s+68 to s+83 (s+69 to s+83) | 4.3 to 8.1 / 1.3 to 4.6 / -4.5 to -0.2 | 3.0 to 12.6 | 7.1 to 16.6 | -2.5 to 7.0 |
| 1 (B, clip 8) | w2 (4.0 x 1.0) | s+88 to s+103 (s+90 to s+103) | 3.3 to 5.5 / 0.2 to 2.7 / 0.3 to 4.3 | 1.4 to 10.2 | 5.8 to 14.6 | -5.0 to 3.5 |

No claw touches a level hero closer than 1.2 ahead of the plant at the tick; the 12.4 to 12.6 reach is far beyond the 3 units a stand-in point would give.

**Defence and counters.** Melee block 0; melee dodge chances 90 (quick), 80 (normal) and 75 (heavy), so 89 %, 79 % and 74 % of swings are dodged (once per swing, first plant tick that sees it, hold below 1, hero within 8.0 and 60 degrees); the dodge animation 55 (clip 19, gate 60) throws the plant backward about 9.9 units and it cannot be hit for 60 ticks; defence hold 60, timer int[15, 45]. Missile dodge 25 % (24 of 100 per roll, rolled on every tick a hero shot is predicted to hit), animation 53 or 54 (clip 14, gate 77, 13 units sideways). Counter code 6 on slot 0, chance 50: on every tick of a hit reaction the counter choice finds slot 0 eligible when 0 < d < 20, facing cosine above 0 and the cooldown is spent (the first time it is always spent), and rolls int[0, 100] below 50 (50 of 101): a hit on a Plant Monster almost always starts the grab within a few ticks, interrupting the reaction. After the grab the 600 to 900 tick cooldown prevents another for 10 to 15 seconds.

**Hero actions against this enemy.**

| Hero action | Result |
| --- | --- |
| Swing at a patrolling plant | Damage doubled (8); agro; reaction kind 0; grab counter within a few ticks |
| Tor swing at a plant in agro | Dodged 89 % (quick), 79 % (normal), 74 % (heavy); a hit does 4 damage and restarts the 57-tick push-back |
| Roberta shot | A 24 % dodge roll on every tick the shot is predicted to hit (while the defence hold is spent and the plant is not in a hit reaction) |
| Hero held by the grab | Hero action state 53 for 112 ticks, then thrown (speed 15.0, no damage); a hit on the plant frees the hero at once (the take-hit hook releases a held hero) |
| Killing a Plant Monster | 50 HP; corpse after about 425 ticks |

**Edge cases for implementers.**
- The grab picks its grab point (attachment 0 to 4) from the plant's clip at the choose tick; on s + 1 the clip is on its first key, so the point is attachment 0.
- Freeing the hero by hitting the plant works only while the grab phase is 2 and the hero is held.
- The throw is reachable (the catch itself requests clip 6, which holds the release bit); its speed is 15.0 and its damage 0: the slot's damage word 20 is never applied.
- The claw's later three hits come one tick after their window opens; the first is on the window's first tick.
- The Plant Monster counters with the grab on every tick of any hit reaction, including the reaction it enters from the very first (doubled) hit.

**What a port most likely gets wrong.**
1. Applying the grab's 20 damage, or ending the hold at clip 5's gate: the catch switches to clip 6, holds 112 ticks and throws for 0 damage.
2. Forgetting that the plant dodges 89 % of quick swings with a 60-tick, 9.9-unit leap.
3. A single-hit claw (it has four windows, 28 damage in all).
4. Holding the hero until the plant's recovery ends, or letting the hero act while held.
5. Treating the grab's cooldown as 10 to 15 ticks (it is 600 to 900).
6. Giving it a stun (target type 4 blocks Water).

**Timeline test vector (agro, hero 6.0 units in front, first hit just landed on tick 0, cooldowns 0).** Tick 0: take-hit: damage doubled (8 with the starting sword, HP 42), outer 10 kind 0 (clip 18, 57 ticks), the plant faces the hero. Ticks 1 on: counter choice: slot 0 (0 < 6 < 20) passes with 50 of 101 per tick: c = 1 + G (mean 1). The grab starts: d is under 9, so state 1 runs on the next tick and s = c + 1; on s the plant requests B (clip 5). On s + 1 the hero is grabbed (base state 53) if the plant faces within 60 degrees, and clip 6 starts; on s + 113 the hero is thrown (15.0, no damage) and lands some units away; clip 6 plays on, s + 149 its gate, s + 150 end path (recovery int[15, 60], cooldown int[600, 900]). From s + 150 + recovery the claw is chosen with 39 % per tick once the hero is inside 10 (the plant walks to 7.0 first). Claw: hits of 7 at +28, +49, +69, +90, end path +117, poison on 50 of 101 of the hits. The claw's own cooldown int[120, 180] restarts at its end path. By tick 600 the hero has been held and thrown once and clawed 1 to 2 times (up to 28 damage each and, with probability 1 - 0.505^hits, poisoned), minus armour.

**Open questions.**
1. Resolved (enemy sweep): the throw is reachable. The catch requests the follow-through clip 6 in the same tick (SPEC-0038 Behavior 15), and its release bit on key 28 throws the hero on s + 113 with 0 damage.
2. Reach geometry of the claw windows. Resolved: the general rule of the shared field behaviour with the distances of the Weapon reach table above. Stand-in only for a port without attachment frames (rewrite choice): a claw touches a level hero from 1.2 to 12.6 ahead of the plant (to 16.6 from where it started).
3. Whether the grab's choose step can run on a later tick when the first fails. Resolved (High, raised D711; proactive (open close-out)): no; the grab decision is made once, on the first strike-test tick of the attack, and a failure gives the recovery clip and the end path (SPEC-0038 grab machine, SPEC-0029 Behavior 23; the Brute-class grab timing is the same machine).



## Road and Ridge Brigands

Kinds: Thief (monster row 152), Bandit (row 151), Thug (row 154), Drackonack (row 144) and Giant Drackonack (row 145). The Rogue (row 153) already has its full guide in SPEC-0063 (round 0); this section only adds what is different for a field Rogue. All five kinds are class-17 common enemies (SPEC-0038). They share the think loop, pre-step, notice check, agro machine, attack chooser, sequencer, counter choice, hit hook and death hook with every other class-17 enemy; this section gives their rows, their animation tables, the numbers that follow from them, and the start behaviour that the field placements use (the arena guides only cover default state 8). Confidence: High for the row values, the animation tables, the gate ticks and the strike windows; High for the wake and notice rules; High for the wander, patrol and guard states; High for hurt shapes; High for the Thug's grab machine and its ticks.

### Common field rules for this batch

#### Where they stand

Placements in play (reached packs and confirmed slot loads; unreached test blocks excluded), by the spawn record's default-state word. "0" is the idle default: the enemy never runs the notice check and only wakes by a hit or by a group alarm.

| Kind | Placements | Default 0 | Default 5 (wander) | Default 6 (patrol) | Default 7 (guard) | Default 8 (hidden) | Main places |
|---|---|---|---|---|---|---|---|
| Thief | 36 | 4 | 6 | 1 | 12 | 13 | Bandit Caves 16, Farm Road 7, Meridell Plains 4, Brightvale Coast 3, Drackon Ridge 3 |
| Bandit | 32 | 3 | 6 | 4 | 6 | 13 | Bandit Caves 13, Farm Road 6, Meridell Plains 5, Brightvale Coast 4 |
| Thug | 12 | 1 | 1 | 1 | 6 | 3 | Bandit Caves 4, Western Brightvale 2, Coliseum 2, Farm Road 1 |
| Drackonack | 85 | 0 | 36 | 16 | 3 | 30 | Abandoned Mines 27, Drackon Ridge 23, Bandit Caves 15, Cogham Steppes 7, Steppe Plateau 7, Coliseum 4, Park Shrine 2 |
| Giant Drackonack | 40 | 0 | 22 | 8 | 6 | 4 | Drackon Ridge 20, Cogham Steppes 5, Meriload Mine 5, Abandoned Mines 5, Park Shrine 3, Coliseum 2 |
| Rogue (field) | 16 | 4 | 6 | 0 | 3 | 3 | Bandit Caves 8, Farm Road 3, Western Brightvale 2 |

Cut placements (unreached packs, never-loaded regions): Thief 7, Bandit 5, Thug 6, Rogue 9, Drackonack 1, Giant Drackonack 1. They are not described.

When the Farm Road Thieves and Bandits exist (High): the Farm Road exterior (the pack with the find-the-petpet game, SPEC-0045) loads them from its region set 8 (region 943, the Thieves and Bandits of the road) at once when the area starts, in two story stages: whenever flag 5 is set, and when flags 5 and 4 are clear and flag 3 is set. When flag 5 is clear and flag 4 is set, it loads region set 7 (region 942, the Minion group) instead and no set 8 is loaded, so the road then holds Minions and no Thieves or Bandits from that load. With flags 5, 4 and 3 all clear neither set loads. The load needs no trigger and no area entry, it is never reset, and the characters stay until the exterior unloads (SPEC-0045, threads 18 to 20). A placement count that includes the Farm Road Thieves and Bandits therefore counts them only in the flag-5 and flag-3 stages. Default if unresolved (rewrite choice): none needed; a rewrite that omits these loads shows no Thieves or Bandits on the road after the farm.

Word meanings of the spawn record's seven-word block (offsets +0xBC to +0xD4) depend on the default state (SPEC-0038 open question 20; SPEC-0056, Placement values). The block values on disc for these kinds:

| Default | Words | Values on disc for these kinds |
|---|---|---|
| 5 wander | +0xBC square side r (float; not a radius, SPEC-0038 Behavior 5); +0xC0 and +0xC4 pause range (ticks); +0xC8 pause chance (percent) | Drackonack: r 20 to 200, usually 20, 30, 32 or 200; pause range 0 to 120 at chance 25 on 12 of 36, 30 to 260 at chance 15, 45, 50 or 60 on 4, 60 to 240 at chance 25 on 2, none on 18. Giant: r 0 to 100; pause 60 to 200 or 240 at chance 25 on 8 of 22. Bandit: r 60 or 200, pause 60 to 240 at chance 50 on all 6. Thief: r 18 to 60, pause 60 to 240 at chance 50 on 2 of 6. Thug: r 32, no pause |
| 6 patrol | +0xB8 route index into the area's path list (0 to 40 on disc, always valid); +0xBC loop mode (0 loop, other = back and forth); +0xC4 and +0xC8 point-pause range; +0xCC random-stop chance; +0xD0 and +0xD4 random-stop range | Drackonack 16 placements, Giant 8, Bandit 4, Thief 1, Thug 1. Values are per placement: point pauses of 60 to 240, 120 to 600 (two Bandits), 240 to 480, 600 to 1800 (the Thug) or 0 to 500 ticks, random-stop chances of 15 to 50 with stops of 60 to 240, 240 to 480 or 0 to 480 ticks (some with a stop range of 0 to 0, which stops nothing), and a few patrols with every value 0 (they never pause) |
| 7 guard | +0xC4 non-zero: face the home facing; zero: do not turn. +0xBC is not read by this state | +0xC4 is 0 on 27 of the 33 guard placements of these kinds and 1 on 6 (1 Drackonack, 1 Giant, 3 Thieves, 1 Thug); +0xBC holds 0 to 100 and is not read |
| 8 hidden | +0xC0 emerge distance (float); +0xC4 cue word; +0xC8 selector (0 on every placement) | Thief: 10 (1), 15 (3), 20 (1), 30 (4), 40 (2), 120 (2). Bandit: 10 (1), 15 (4), 20 (4), 30 (1), 40 (2), 120 (1). Drackonack: 5 (13), 10 (2), 15 (9), 40 (4), 60 (1), 100 (1). Giant: 10 (2), 40 (2). Thug: 0 (1) and 40 (2). The cue word is 1 on every Drackonack, on all Coliseum records and on one wave record, and 0 on the remaining brigand ambushes |

Alarm groups (spawn byte +0xB7, 255 = none): groups 1 to 6 appear on Thief, Bandit, Thug, Drackonack and Giant placements in Abandoned Mines (groups 2, 4 and 5 hold 14 hidden Drackonacks with emerge distance 5 or 15; group 3 holds Giants), Bandit Caves (groups 1, 3, 4, 5 and 6, mixed Thief, Bandit and Drackonack), Farm Road, Meridell Plains (groups 2 to 4, one hidden Thief plus one hidden Bandit per group, emerge distance 15 to 30), Brightvale Coast, Western Brightvale and Drackon Ridge. A group number only means something inside its area.

#### Start, wake and return (applies to every kind in this batch)

1. Start. The think loop enters hidden state 8 when the default word is 8, and otherwise sets state 0, which the pre-step turns into the default state on the same tick (so default 5, 6 and 7 are entered at once). Default 0 stays in state 0.
2. State 0 (default 0): plays the idle pick (clip of id 0, or a fidget 115 to 119 when the table has it, after int[120, 600] ticks). No notice check. It leaves only by a hit (agro, damage doubled) or by a group alarm (below).
3. Notice check (states 5, 6, 7 and 2 only; SPEC-0038 Behavior 3). The awareness countdown is reloaded with the row's awareness timer and counts down once per tick, so a cycle is the timer plus 2 ticks and the check can pass on one tick per cycle (Thief 32, Bandit 62, Thug 17, Drackonack and Giant 32). On that tick: roll A int[1, 100] must be at most the awareness value; then the distance band of the row scaled by F1 of the hero's action state (0.7 standing, 0.75 slow walk, 1.5 walk, 1.75 run; SPEC-0038 Behavior 18); closer than the scaled near edge is noticed with no further roll; farther than the scaled far edge is never noticed; between them roll B int[1, 100] must be below the chance interpolated from the near chance to the far chance over the unscaled range values, halved when the hero is outside the view cone (Thief, Drackonack and Giant cosine 0.92388; Bandit and Thug 0.707) and halved again by the Tattered Cloak; a blocked sight line replaces F1 by F2. No cone gate exists inside the near edge. A hero standing still is much harder to notice than a walking one (scaled ranges 0.7 against 1.5).
4. Wake from 5, 6 or 7. A pass moves the enemy to state 2 (alerted search): it stops walking, turns to the last-seen point (turn blend is the row's ground turn value) and plays id 16 (long search idle) when the table has it. The notice check runs again in the same tick, and then again once per awareness cycle. A pass while id 18 is not playing requests id 18 (alert) and the enemy goes to agro when that clip reaches its 0.99 gate; the alert clip then plays to its end even if later checks fail. Alert clip gate ticks: Thief id 18 77, Bandit and Thug 132, Drackonack and Giant 96. With no pass the search countdown (int of float[60, 240)) runs down, only while id 18 is not playing; at zero id 17 plays (Thief 69, Bandit and Thug 156, Drackonack and Giant 108) and the enemy goes back to its default state. So noticing is two stages: a pass puts the enemy in search, and a second pass inside the 60 to 239 tick search window (the next cycle ticks) starts the alert; the chance of the second stage on the first tick is the same chance again.
5. A hit at any time (take-hit hook, SPEC-0038 Behavior 37): damage doubled once when the state was not agro, state 19, hit reaction kind 0 on the same tick, attacker turned to face. This works from every class state other than agro (idle, search, chat, wander, patrol, guard, hidden when it can be hit, coin fetch).
6. Group alarm. When any member of an alarm group enters agro, every other member runs its alarm check at its next check tick (a countdown of int[15, 45] after each check, so checks come every 16 to 46 ticks and the delay is 0 to 46 ticks). Members in states 0, 3, 5, 6, 7 and 14 go to state 2 and play id 18 at once, then to agro when it ends (no second notice needed); members in state 8 play their emerge clip (id 10) and, when the cue word is 0, start the ambush sound sting (shared stinger 4; no camera is started; High); members in any other state do nothing. A hidden member without an emerge clip goes to agro at once.
7. Hidden state 8 (SPEC-0038 Behavior 40, same as Round 0): sub-state 0 stands at home playing the hide pick id 9 (a missing id starts clip 0), walking home first when more than 0.35 away (walk id 2, state 8 uses the walk gait); wakes when the hero is closer than the emerge distance times F1 (a standing hero 0.7: distances 5, 10, 15, 20, 30, 40, 60, 100 and 120 become 3.5, 7, 10.5, 14, 21, 28, 42, 70 and 84; a running hero 1.75); sub-state 1 requests the emerge clip id 10 on the next tick; the enemy enters agro when that clip's gate passes. A distance of 0.0 never wakes. While hidden with the cue word 0 the enemy is also not hittable and not targetable (SPEC-0036 invisible rule: the hide pick is its current animation); with cue word 1 (all Drackonacks, the Coliseum, the Rogue arena) it can be hit and a hit wakes it with doubled damage.
8. Return to the default state after losing the hero. Three exits leave agro for the default state: the leash (no route to the hero and the walk waypoint 15.0 or more from the hero for more than 180 ticks), the lost-sight search timing out (counter above 120), and a victory pose. The setter then gives state 0, which on the next tick becomes the default: 5 resumes wandering from the current spot, 6 resumes the patrol, 7 walks back to the home point and stands, 8 walks home and hides again (the whole wake and emerge sequence repeats), 0 stands idle. Nothing else brings an enemy home; a hero who simply stays out of reach is chased until the leash or the lost-sight search fires.
9. Socialize (among the brigands: Thief, Bandit, Thug and Rogue carry row socialize flag 1, pair radius 20.0; the full flagged-row list, which also has the Warriors, Ixi and others, is in the shared Socialize section). While idle in state 5, 6 or 7 the quiet countdown (int of float[420, 480)) runs; at zero the enemy looks for a peer with a non-zero socialize flag, not in states 1, 2, 3, 19 or 21, whose own quiet countdown has also run out and who is within the sum of both pair radii (40.0) and on the same navmesh. Both go to state 3 (walk toward each other, stop within 6.0, turn, play a chat clip (id 14 or 111 to 114 by a draw of 0 to 4; the idle pick when the table lacks it) for a talk time of int of float[120, 180) ticks), then return to the default state. While the talk countdown is positive the notice ranges are halved, and the end of a chat draws both countdowns again. Drackonacks and Giants (flag 0) can never be picked; like every common enemy they run the scan, so one could start a chat with a flagged brigand on its navmesh within 20.0 (no placed pair is that close). A hidden peer in state 8 is not excluded by the peer test, so a wandering or guarding brigand pulls a hidden brigand within 40.0 out of hiding into the chat (High; the pulled one walks in the open, then goes back to hiding at home; see the shared Socialize section). The talk time starts counting only when the pair has stopped, and the row's second pair value (5.0 at 0x48) is not read: the stop distance is the fixed 6.0.

#### Idle states in detail (default 5, 6 and 7)

These are the class-17 states 5, 6 and 7 (SPEC-0038 Behavior 5). Each tick the pre-step runs first (awareness countdown, notice check, socialize check, map search for the coin kinds), then the state body.

The wander (state 5), patrol (state 6) and guard (state 7) bodies are the common ones in "Shared field behaviour" at the top of this spec (High); the record values for this batch are in the table above. Two points specific to this batch: the patrol marks its route as just reached on its first tick, so the first target is route point 1; and the avoid-point retarget of SPEC-0038 Behavior 25 is live only when a script has set its scalar, which none of these kinds has: the only script that sets one touches six entries of one pack and has no effect (Resolved D711, High).

Walk speeds at play rate 1 (root travel of the clip, units per second): walk id 2 Thief 4.25, Bandit and Thug 5.63, Drackonack 7.50, Giant 3.28; patrol id 4 Thief 4.25, Bandit and Thug 3.96, Drackonack 3.28, Giant 3.28.

#### Packs, the attack manager and waiting in line

All class-17 enemies in agro share one attack-manager list (SPEC-0038 Behavior 45). With starting gear the capacity is 0, so exactly one of them (plus any entry that only has weight-0 enemies before it) may start an attack at a time; the others are held out of the sequencer and play the wait-in-line behaviour (outer sub-state 12): they walk (id 2) to a stand-off point drawn in a square around the hero whose side is the row's stand-off value (Thief and Rogue 10, Drackonack and Giant 15, Bandit and Thug 20; first pick only), face the hero, stand int[600, 800] ticks after arriving, and then pick each later point in a square of side 50 around the hero (SPEC-0038 Behavior 45, D658). Difficulty values: Thief, Bandit, Thug and Drackonack 8, Giant 12. Strafers (approach 4) are held back like the rest; only approach 3 enemies are exempt. A waiting enemy that is hit and rolls a counter is put back in the wait state, because the sequencer start is refused while it waits (counters are not a way around the queue). A pack of 6 therefore fights mostly one at a time until the hero wears better gear (capacity 15 allows two weight-8 attackers, 39 allows five).

#### Coins and the detour (Thief and the Rogue)

The Thug never runs it (High): row 154 stores type 1, distance 100, chance 100 and greedy range 10.0, but its map search flag (0x11C) is 0, so the search step ends before reading them. The Thief and the Rogue (map search flag 1, chance 50, greedy range 10.0) run the coin search of SPEC-0038 Behavior 9 every tick in every state (their display-in-default value is 1, so the default-state exception does not apply): for coin kinds 135 to 139 in order, the nearest world item of the kind anywhere in the world pool; a roll int[1, 100] below the chance (49 of 100 per kind per tick for both), a route to the coin and the hero farther than 10.0 send the enemy to state 17 with that coin; the last passing kind wins. In state 17 it runs to the coin with the gait set that the previous state loaded (the walk id 2 after states 5, 7 and 8; after a fight the clip of the gait number the last agro tick left: usually the approach gait, id 28 for the Thief and Rogue, but id 32 (backing off) or the side clips if it was backing off or circling; see Open questions item 5; High), deletes it on arrival within 1.0 unit once the coin is ready (a fresh coin is not, until it starts falling; SPEC-0038 Behavior 39), and turns on the hero (agro at once) when the hero is closer than 10.0; the default state follows only when the coin is gone. This covers coins lying anywhere in the area, not only stolen ones: a Thief or Rogue that is wandering, guarding or fighting at range leaves its post for any coin on the ground. Bandits, Thugs and Drackonacks have no map search.

#### Deaths and drops (all five kinds)

Death hook and corpse as SPEC-0038 Behaviors 34 and 36: no carried Neopoints (the steal does not add to them), the death clip plays once, the corpse sinks and is removed after the death-disappear timer once the clip passes 0.95 progress: Thief, Bandit and Thug 600 ticks, Drackonack 300, Giant 420. Death clip gate ticks: Thief 73, Bandit and Thug 77, Drackonack and Giant 85. Drop placement ordinal (spawn word +0xB0): -1 on 31 of the 85 Drackonack placements in play and 19 of the 40 Giants; the rest name a placement in the area's item list (values 0 to 21). Killed enemies stay dead (SPEC-0038 Behavior 47).

### Thief

The Thief (monster type 72, variant 0, monster row 152; on-screen names Thief, Drub, Gil the Fence and Drool, all the same row) is the Rogue's cheaper twin: the same skeleton, the same strafe machine, the same Neopoint steal and the same coin detour, but with 50 hit points, a shorter fuse, a ranged shot, no three-hit combo, and its own set of clips. Read Round 0 for the machinery; this guide gives every Thief value and every place it differs.

#### Identity and tunables

| Item | Value |
|---|---|
| Row | 152; class 17; approach 4 (strafe); 50 hit points; difficulty 8; target type 0; hostile; socialize flag 1 (pair radius 20.0) |
| Body | Radius 2.0, height 2.0, weight 5.5. Hurt shape: one capsule on the root bone, radius 1.05, length 3.04, base 0.82 below the root joint (the Rogue's capsule; no other hurt capsule; High) |
| Weapon volumes | Weapon 1 radius 3.0, full height 1.0 (attach point 0, bone 20); weapon 2 radius 5.0, full height 1.0 (attach point 1); weapons 3 to 5 size 0 |
| Notice | View cosine 0.92388, awareness 60, timer 30 (cycle 32 ticks), chance 60 at range 3 falling to 10 at range 30 (scaled by F1 of the hero's action state; standing hero: near 2.1, far 21) |
| Strafe | Desired band 6 to 16 (desired = 6 + 10 f, f = int[20, 80] / 100, so 8.0 to 14.0, redrawn after every attack choice); backbiter 1.0; turn value 0.9 |
| Recovery after an attack | int[15, 120] ticks (row timer max 120, min 15) |
| Missile defence | Hold 60, dodge 75, block 0. Melee defence: block 0 / 0 / 0, dodge 50 / 25 / 25 (quick / normal / heavy), defence timer 0 to 0, blocking angle 0, damage reduction 0, knockback 0 on every slot |
| Map search | Enabled: type 1 (coins), chance 50, distance 100, greedy range 10.0 (Round 0, "Stealing and the coin detour"; common rules above) |
| Death | Disappear timer 600; carried Neopoints 0 |
| Spawn values | 36 placements in play: default 8 on 13, 7 on 12, 5 on 6, 0 on 4, 6 on 1 (table above). Emerge cue word 0 on 11 of the 13 hidden ones: those can neither be hit nor targeted until they emerge |

Attack slots (slot 3 is unused: type 0xFFFF). All wind-up, strike and recovery speed words are 1.0, so every clip runs at its natural rate (speed byte 2: 0.25 keys per tick, 4 ticks per key).

| Slot | Kind | Band (strict) | Chance | Arc (dot above) | Range | Delay (cooldown) | Charge | Damage | Flags | Counter |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | melee | 0 to 10 | 50 | 0.92388 | 5.0 | int[30, 60] | none | 4 | none (blockable) | trigger 6, chance 25 |
| 1 | missile | 5 to 50 | 50 | 0.966 | 40 (unused by a missile) | int[30, 120] | none | 7 | none | none |
| 2 | melee | 5 to 20 | 50 | 0.92388 | 5.0 | int[60, 120] | kind 2, distance float[15, 25) | 1 | steal | trigger 6, chance 25 |

Slot 1 shot: flight mode 0 (straight), speed 1.2 units per tick, range 75 (life trunc(75 / 1.2) = 62 ticks), radius 0.2, inaccuracy 0, spawn count 1, visual kind 1, no status, no area. Steal slot 2: Neopoints int[10, 100], chance 50, selector 0.

| Slot | Phase ids and clips |
|---|---|
| 0 | A 33 none; B 34 = clip 8 (15 keys, loops, weapon 1 on keys 5 to 12); C 35 none; D 36 = clip 11 (11 keys); E 37 none |
| 1 | A 38 = clip 19 (15 keys, one-shot, gate 57); B 39 = clip 9 (20 keys, one-shot, release bit on key 12, gate 77); C, D, E (40 to 42) none |
| 2 | A 43 none; B 44 = clip 10 (12 keys, loops, run); C 45 = clip 33 (18 keys, one-shot, weapon 2 on keys 4 to 6, gate 69); D 46 = clip 11 (never played: a kind-2 charge ignores the block result, so a blocked steal strike plays C to its end); E 47 none |

A slot 0 swing that the hero blocks requests D (clip 11, 5.2 units backward) on the tick after the contact; its gate is 41 ticks later and the end path one tick after that gate.

Animation ids and what the Thief's table gives them (clips from its own 166-entry table; one table serves every Thief placement in play):

| Id | Use | Clip |
|---|---|---|
| 0, 7 | idle, guard stand | clip 0 (25 keys, loops) |
| 1 | agro idle pick | clip 23 (15 keys, loops) |
| 2, 4 | walk (states 5, 7, 8) and patrol walk | clip 22 (15 keys, loops, 4.25 u/s) |
| 3, 6, 8 | rest fidget, patrol fidget, guard look | clips 18 (37 keys), 18, 19 (15 keys) |
| 9, 10 | hide pick, emerge | clip 37 (10 keys, one-shot), clip 36 (15 keys, one-shot, gate 57, travels 11.1 units forward) |
| 16, 17, 18 | search idle, search end, alert | clips 30 (45 keys), 31 (18 keys, gate 69), 32 (20 keys, gate 77, travels 4.2 units) |
| 28 | gait 0 (approach, charge, coin run) | clip 7 (12 keys, loops, 10.95 u/s) |
| 32 | gait 3 (back step) | clip 6 (12 keys, loops, 11.58 u/s backward; unlike the Rogue's one-shot hop it keeps going) |
| 29, 30 | circles | clips 20 and 21 (8 keys, loops, 6.5 u/s sideways) |
| 31 | strafe hold | clip 5 (23 keys, one-shot, gate 89) |
| 53, 54 | missile dodge | clips 16, 17 (13 and 12 keys, 10.6 units sideways, gates 49 and 45) |
| 55 | melee dodge | clip 15 (20 keys, one-shot, 10.0 units backward, gate 77) |
| 56 | block | none (never used) |
| 57 | hit reaction kind 0 | clip 25 (11 keys, one-shot, 6.2 units backward, gate 41) |
| 58 | death | clip 24 (19 keys, gate 73) |
| 70, 71, 73 | intro, victory, victory pose | clips 35 (38 keys), 12 (28 keys), 12 (gate 108) |
| 111 to 114 | chat | none (idle pick) |
| 115 to 119 | idle fidgets | clips 26, 34, 29, 13, 19 |

#### Start and wake

Default 8 (13 placements): hidden at home, wakes inside emerge distance x F1 (common rules). The emerge clip id 10 exists, so the full sequence is: wake test tick w (sub-state 1), tick w + 1 requests the emerge clip, the clip carries the Thief about 11 units forward over its 58 ticks, tick w + 58 sets agro, w + 59 is the set-up tick (outer 4, hold 0), and the first attack choice can happen on w + 60. Unlike the arena Rogue there is no skipped emerge. Default 5, 6 and 7 (6, 1 and 12 placements): the idle states and notice rule of the common rules; the alert clip is 77 ticks, so a notice at tick n starts agro at about n + 78 plus the wait for the second notice pass. Default 0 (4): idle until hit or alarmed.

#### Per-tick order (agro)

As Round 0: pre-step (awareness, alert flag, retarget, alarm check, coin search), agro machine (recovery countdown, guard reset, missile defence, melee defence, lost-sight test, normal choice, counter choice, distance-hide gate that does nothing, outer sub-state switch, leash), class-19 handler (defence hold, hold-state facing and id 31, idle pick), animation pass, motion pass. A slot picked in tick c runs its first sequencer state in tick c.

#### Attack chooser

Slots are tested 3 (unused), 2, 1, 0, once per tick while the hero is attackable, the outer sub-state is 1, 3, 4 or 11 (the Thief's movement state is outer 4) and the recovery countdown is below 1. A slot passes when its cooldown is below 1, d is inside its band (strict), the facing dot is above its arc, a roll int[1, 100] is below its chance (the backbiter is 1.0, so the roll threshold is the chance whatever the hero faces), and: slot 2, a route to the hero exists; slot 1, always; slot 0, a route exists or d is below 10.0. One roll is drawn per slot that passes the earlier tests, in order, and the first success ends the test. All three chances are 50 (49 of 100).

| Distance d to the hero (all cooldowns 0, hero in front) | Slots in play | Probability that an attack starts in a tick |
|---|---|---|
| 0 < d <= 5 | 0 | 49 % |
| 5 < d < 10 | 2, 1, 0 | 1 - 0.51 x 0.51 x 0.51 = about 87 % (slot 2 49 %, slot 1 25 %, slot 0 13 %) |
| 10 <= d < 20 | 2, 1 | about 74 % (slot 2 49 %, slot 1 25 %) |
| 20 <= d < 50 | 1 | 49 % (the arc for slot 1 is 15 degrees) |
| d >= 50 | none | 0 |

On a choice: the slot's cooldown is drawn (slot 0 int[30, 60], slot 1 int[30, 120], slot 2 int[60, 120]), the sequencer starts in state 0 (slots 0 and 1) or 6 (slot 2), and the desired and charge distances are redrawn from the chosen slot's ranges (slot 2 gets float[15, 25); a normal choice of slot 0 or 1 sets slot 2's charge distance to 0). The counter choice does not redraw them (counters below).

#### State table

Ticks are relative to the tick s in which the state requests its clip; "gate" is the first tick in which the clip's progress is at least 0.99.

| State | Action id and clip | Keys | Speed | Gate and exits |
|---|---|---|---|---|
| Hidden (class 8, sub 0) | 9 -> clip 37 | 10, one-shot | 1.0 | Wake rule; the clip plays once and holds its last pose |
| Emerge (class 8, sub 1 and 2) | 10 -> clip 36 | 15, one-shot | 1.0 | Gate s + 57, then agro the same tick |
| Wander / patrol / guard | 2 / 4 / 7 (see common rules) | | | Notice leads to state 2 |
| Search (class 2) | 16 -> clip 30, then 18 -> clip 32 or 17 -> clip 31 | 45 / 20 / 18 | 1.0 | 18: gate s + 77 then agro; 17: gate s + 69 then default state |
| Agro set-up (outer 0) | agro idle pick 1 -> clip 23 | 15, loops | 1.0 | One tick, then outer 4 with inner 10 and hold 0 |
| Strafe hold (outer 4, inner 10) | 31 -> clip 5 | 23, one-shot | 1.0 | Hold timer int[60, 180]; then the circle or approach tests |
| Strafe approach (inner 7) | 28 -> clip 7 | 12, loops | 1.0 | Until d is below the desired distance |
| Circle (inner 8 travels to the Thief's right, inner 9 to its left) | 30 -> clip 21 / 29 -> clip 20 | 8, loops | 1.0 | Hold timer or a wall contact (blocked, with the 120-tick circle lock) gives inner 10; d above 16 gives inner 7; d below 6 with the lock spent gives inner 11 |
| Back off (inner 11) | 32 -> clip 6 | 12, loops | 1.0 | Until d is above the desired distance or it is blocked, which also starts the 120-tick circle lock (it keeps travelling at 11.6 u/s until then) |
| Slot 0 swing | 34 -> clip 8 | 15, loops | 1.0 | Window from s + 20; one hit on first contact: s + 26 for a hero up to 4.75 ahead at the request, s + 27 from there to the range of 5.0; gate s + 59, end path s + 60 |
| Slot 1 shot | A 38 -> clip 19, then B 39 -> clip 9 | 15 / 20 | 1.0 | A gate s + 57, B requested the same tick (call it b = s + 57), shot at b + 48 = s + 105, B gate b + 77, end path b + 78 = s + 135 |
| Slot 2 charge run (state 7) | 44 -> clip 10 | 12, loops | 1.0 | 10.95 u/s until the hero is within 5.0 (then state 8) or the charge distance is travelled (then state 12) |
| Slot 2 strike (state 8) | 45 -> clip 33 | 18, one-shot | 1.0 | Hit at c0 + 16; gate c0 + 69; end path c0 + 70 (c0 = tick the strike clip is requested) |
| Melee dodge (outer 5) | 55 -> clip 15 | 20, one-shot | 1.0 | Gate s + 77, then the defence exit |
| Missile dodge (outer 6) | 53 -> clip 16 or 54 -> clip 17 (int[0, 1]) | 13 or 12 | 1.0 | Gate s + 49 or s + 45, then the defence exit |
| Hit reaction kind 0 (outer 10) | 57 -> clip 25 | 11, one-shot | 1.0 | Gate s + 41, then outer 0 |
| Victory pose (class 10) | 73 -> clip 12 | 28 | 1.0 | After a strike leaves the hero at 0 HP; at the gate the default state runs |
| Coin fetch (class 17) | the gait set left by the previous state | | | Common rules |
| Dead (base state 16) | 58 -> clip 24 | 19, one-shot | 1.0 | Plays once; the disappear countdown (600) starts at progress 0.95 |

Defence exit: outer 0, base state 1, defence hold int[0, 0] = 0.

#### Movement

The strafe rules are the Rogue's (Round 0, "Movement rules") with the band 6 to 16 in place of 6 to 20: inner 10 holds still (face the hero, id 31) for int[60, 180] ticks and then rolls int[1, 3] (1 stay, 2 circle inner 8, which travels to the Thief's right, 3 circle inner 9, which travels to its left; SPEC-0038 Behavior 51 item 7; a circle is refused while the lock is above 0); d above 16 gives the approach (inner 7, 10.95 u/s), d below 6 with no lock gives the back off (inner 11, 11.58 u/s; it does not stop after one hop). Inside 6 to 16 the Thief does not close in by itself; the sequencer does the closing in for melee slots (state 0: gait 0 at 10.95 u/s until d is at most the range 5.0; the step is dropped within the sum of the body radii, 2.0 plus the hero's 1.175). The hero outruns it (walk 13.5 and run 19.3 u/s against 10.95). Slot 2's charge (state 7) runs straight, never steers, and stops at the drawn distance of 15 to 25 units, 82 to 137 ticks of running. The slot 1 shot is a missile slot: the orient flag is 0, but the strike state turns the Thief toward the hero every tick at the row's aim turn weight (0.9), and the shot is aimed at the hero's position of the release tick.

Movement table (row 152; the Rogue in the field differs as noted in its section; ground; radius 2.0; ground turn 0.9; strafe band 6 to 16, desired 8 to 14):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home | root | 2 or 4 (15) | 0.0708 | 4.25 | steer | arrival 0.5, notice |
| Wait in line | root | 2 (15) | 0.0708 | 4.25 | steer, then aim | waiting ends |
| Approach (inner 7), above 16; sequencer state 0 | root | 28 (12) | 0.1825 | 10.95 | steer | d below desired; state 0: d at most 5.0 |
| Hold (inner 10) | none (keys sway 0.02) | 31 (23) | 0 | 0 | aim 0.9 | int[60, 180] ticks, then the roll |
| Circle inner 9 / inner 8 | root, sideways | 29 / 30 (8) | 0.108 / 0.110 (0.07 to 0.15 per tick inside the cycle) | 6.47 / 6.58 | side gait (SPEC-0038 Behavior 51, items 6 and 7) | hold count, blocked (lock 120), d out of the band |
| Back off (inner 11), below 6 | root, facing away from the point steered to | 32 (12) | 0.193 backward | 11.58 | steer, back gait | d above desired or blocked |
| Charge (slot 2) | root | 44 (12) | 0.1825 | 10.95 | none (straight) | drawn 15 to 25 covered, or blocked |
| Waking (decloak or emerge 82 or 10) | root | (15) | | forward 11.10 over 60 ticks | | gate |
| Hit (reaction kind 0) | root | 57 (11) | | back 6.02 over 44 ticks | snap to attacker | gate |
| Dodge 53 / 54, 55 | root | (13), (12), (20) | | side 10.81 over 52 / 10.85 over 48; back 10.00 over 80 | | gate |
| Confused (outer 11) | root | 69 (75, one-shot) | | 5.59 forward and 3.61 sideways over 300 ticks (3.60 sideways with the gate pass's finishing step) | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | none | 58 | 0 | 0 | kept | timer 600 |

Worked example (circling, away from mesh corners). A Thief 11 units from a still hero rolls 2 (inner 8) and the hold redraws 120: it slides along its right side at 0.110 per tick, re-facing the hero every tick, and covers 13.2 units of arc in 120 ticks (about 69 degrees around the hero) while its distance grows by less than 0.1. A wall push ends the circle at once (inner 10, lock 120).
#### Hit and hurt windows

| Attack | Window (ticks after the request tick) | Hits | Damage per hit before the hero's armour and shield |
|---|---|---|---|
| Slot 0 (clip 8) | s + 20 to s + 51 | one, on the first touching tick (s + 26 for a level hero up to 4.75 ahead, s + 27 from there to 5.0) | 4, blockable |
| Slot 2 (clip 33, weapon 2, c0 = request of C) | c0 + 16 to c0 + 27 | one, at c0 + 16 | 1 (no health lost after any body armour, but the strike still lands), blockable, steal roll 50 of 101, int[10, 100] Neopoints |
| Slot 1 (shot) | release at b + 48 (frame 12 is seen on b + 48 to b + 51; one projectile) | one shot, 1.2 units per tick for up to 62 ticks, radius 0.2, aimed at the hero's position plus 2.5 up, plus U[0, 5.0] scatter when the Thief is outside the camera cone and 3.0 more when it waits in line | 7, pool projectile rules of SPEC-0029 Behavior 9 |

He can be struck while hidden (cue word 1 only), walking, circling, holding, attacking, recovering, reacting or fetching coins; not during a melee dodge or missile dodge (outer 5 and 6), not dead. A hit while attacking cancels the attack (counters below). A hurt, knocked-down or dead hero is not attackable: no new choice and cooldowns stop, but a running swing continues and can land.

#### Sounds, clip effects and the look of the shot

Block 372 (High). 34 -> 12 (knife thrust, slot 0; the clip loops but the cue plays once); 39 -> 11 (knife throw, on b, 48 ticks before the shot leaves); 45 and 80 -> 20 (the steal strike, on c0); 53 and 54 -> 18 (dodge roll); 55 and 82 -> 7 (flip); 57 -> 16 (hurt); 58 -> 17 (dies); 70 -> 8 (greedy start); 14 -> 10 and 115 -> 21 (laughs, chat and fidget). Silent: the emerge 10, the alert 18, every walk, the charge run 44, the wind-up 38 and the victory pose 73.

Clip effects: a swing trail between two points of attachment point 0's frame (the knife) on 34, 39 and 44 from 0.10 to 0.80 and on 45 for the whole clip (it is drawn as a ribbon coloured by the attacker's element, SPEC-0034 section 3.8; High); 58 at 0.90: effect 1201 on the ground at points 7 and 4; 82 at 0.10: effect 427 on the ground. The emerge 10 has no effect.

The shot is drawn as the model part of the Thief's own model set that the first shot of an attack asks for (visual kind 1; the part exists in every placed Thief) and trails the flight ribbon, about 10 units long at 1.2 per tick. It has no flight, hit or expiry effect.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Row 152; High.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 0 (B, clip 8) | w1 (3.0 x 1.0) | s+20 to s+51 (s+20 to s+51) | -0.5 to 2.8 / 0.7 to 1.3 / -2.1 to -0.7 | -1.8 to 4.0 | -1.4 to 6.2 | -5.0 to 4.0 |
| 2 (C, clip 33) | w2 (5.0 x 1.0) | sC+16 to sC+27 (sC+16 to sC+27) | 0.6 to 3.8 / 1.2 to 3.7 / 0.0 to 1.5 | -2.5 to 9.3 | -1.7 to 10.5 | -6.5 to 6.5 |

The slot 0 swipe is short: 4.0 ahead at most at the tick. The steal swing reaches 9.3 ahead because it is a lunge.

#### Defence and counters

- Melee defence: decided once per hero swing, on the first Thief tick on which the hero's swing query is true, only when the defence hold is below 1, the Thief is not in outer 10 and not in the middle of a sequencer state other than 0, 1 and 5, the hero is within 8.0 and inside 60 degrees. Two rolls int[1, 100]: the block roll uses chance 0 and never passes; the dodge passes when the second roll is below 50 (Tor quick: 49 of 100) or below 25 (normal and heavy: 24 of 100). A dodge sets outer 5, hold 60 and plays id 55 at once (gate s + 77, hop back about 10 units, unhittable throughout). Tor's power step (sub-state 10) is never dodged.
- Missile defence: on every tick (defence hold below 1, not in a hit reaction) on which a hero shot's 60-tick path meets his body: roll int[1, 100] below 75 gives outer 6 (id 53 or 54, gate s + 49 or s + 45), hold 60.
- No block: he is never a guarding target, so every swing that reaches his capsule hits, from any side (SPEC-0036 Hit detection step 4 never applies).
- Hit reaction: every hit that is not blocked, on a thief that is not stunned, sets outer 10, kind 0 (id 57, 41-tick gate; SPEC-0038 Behavior 37, step 7), restarts the clip on a repeated hit, and no knockback. The first hit on a non-agro Thief is doubled.
- Counters (trigger 6, every tick of the reaction, no other gate): slot 0 is eligible when its cooldown is below 1 and d is below 10 with the hero within 22.5 degrees; slot 2 when its cooldown is below 1 and 5 < d < 20 with the hero within 22.5 degrees; the later slot wins (slot 2 over slot 0); one roll int[0, 100] per tick below 25 (25 of 101) starts it. With a slot eligible the Thief counters inside the 41-tick reaction with probability about 99.999 percent and on average about 4 ticks in. A counter by slot 2 uses the stale charge distance of the last normal choice: after a normal choice of slot 0 or 1 it is 0 and the charge ends at once unless the hero is within 5.0 (no run, no hit); after a normal choice of slot 2 it is the drawn 15 to 25. Slot 1 has no counter. The Thief is only staggered for the full 41 ticks when no slot is eligible: the hero inside 5 with slot 0 on cooldown, or behind it.
- Stealing and coins: as Round 0. After a landed slot 2 strike (computed damage above 0 before truncation, so an armoured hero, who loses no health, is robbed too; a shield block stops it; SPEC-0038 Behavior 13, step 6) a roll below 50 (50 of 101) takes int[10, 100] Neopoints (limited to the wallet) and spawns the coins at the hero's position. Then the coin detour of the common rules applies: once the hero is farther than 10.0 it runs to the coins, deletes them, and walks home.

#### Hero actions against this enemy

| Hero action | What the Thief does |
|---|---|
| Stands still beyond the notice ranges (or beyond the emerge distance) | Nothing: wanders, patrols, guards, idles or stays hidden |
| Walks inside the scaled notice range | Notice chance per cycle (32 ticks) 0.6 x chance(d) in the cone; then two-stage wake as in the common rules |
| Tor quick swing | Only when the roll comes late, inside the chained variant: dodge 49 of 100. A chain from its first blow is judged once, as a normal swing (next row), if within 8.0 and 60 degrees, else the swing can hit |
| Tor normal or heavy swing | Same evaluation, dodge 24 of 100 |
| Tor power step | Never dodged; damage by the power table |
| Roberta's near swat | One evaluation at its start, quick class: dodge 49 of 100 |
| Roberta's shots | Missile defence: a 74-in-100 dodge roll on every tick the path touches within 60 ticks (so a shot seen coming is nearly always dodged unless the hold is running or he is in a hit reaction); a shot cannot bounce off him |
| A landed hit | Damage by SPEC-0036 (no defence); doubled when not in agro; reaction kind 0; counter roll each tick when a slot is eligible |
| Hero guard (shield) | Does not change his AI. It blocks slots 0 and 2 when the hero faces him (dot at most -0.5); the shot (slot 1) follows the enemy projectile rules of SPEC-0029 Behavior 9 and SPEC-0036 |
| Hero hurt, knocked down or dead | No new choice, cooldowns stop, a running swing continues |
| Hero swap | Next tick every test uses the new hero |
| Hero moves out of the band during a swing | A melee approach (state 0) keeps chasing at 10.95 u/s; a running swing plays out and misses; a charge runs its distance |

#### Edge cases for implementers

- The recovery countdown is drawn from 15 to 120, so after a swing, shot or charge the Thief may stand strafing for up to two seconds before it chooses again; the slot cooldowns run in parallel (the chosen slot's cooldown is drawn at the choice and again at the end path, so it restarts when the attack ends).
- A shot that fires at b + 48 travels the hero's range at 1.2 per tick: at 16 units it arrives 10 ticks later (the emit point is 1.83 in front and 3.51 up). The shot is aimed once, at release; the Thief does not turn during the 57-tick wind-up; from b + 1 on it turns toward the hero every tick (weight 0.9), and the shot goes to where the hero is on the release tick.
- Missing phases are skipped in the same tick (slot 0 has only B, slot 2 has B and C): playing clip 0 for ids 33, 35, 37, 43 or 47 is wrong.
- A dodge or hit reaction aborts the sequencer without an end path: the recovery countdown is not started and the chosen slot keeps the cooldown drawn at the choice.
- A strike that leaves the hero at 0 hit points sends the Thief to the victory pose (id 73, gate 108), after which it runs the default-state step.
- A hidden Thief with cue word 0 is not hittable and not targetable (a shot or lock-on passes it) until its emerge clip starts; with the Rogue-style cue word 1 it is hittable and a hit wakes it with doubled damage.
- Group alarm wake of a hidden Thief: the emerge clip id 10 plays (58 ticks), with the ambush cue when the cue word is 0.
- The Thief fetches any coin on the ground (even one dropped by another enemy) while the hero is more than 10.0 away, from any state, 49 of 100 per tick per coin kind; a Thief that is wandering or patrolling therefore breaks its route for coins.

#### What a port most likely gets wrong

1. Treating the Thief as a Rogue with fewer hit points: it has no slot 3 combo, it shoots (7 damage at up to 50 units, after a 105-tick delay), and its melee hits are 4 and 1.
2. Skipping the shot's 57-tick wind-up (clip 19) or dropping the release frame: the first shot arrives about 120 ticks after the choice.
3. Giving the charge the Rogue's strike clip: the Thief's charge strike is clip 33 with a 12-tick window starting 16 ticks in, on weapon 2 (radius 5.0).
4. A one-hop back step. The Thief's back step loops and carries it away at 11.6 u/s while the back-off state lasts.
5. Waking from the default states with one roll; it needs two passes of the notice check with the search window between them, and the alert clip is 77 ticks.
6. Ignoring the coin detour from the idle states, and the cue-word rule that keeps ambushing Thieves untargetable.
7. Counter charges with a stale distance of 0.
8. Forgetting the shared attack manager: in a pack only one Thief or Bandit attacks at a time at starting gear.

#### Timeline test vector

Hero standing (F1 0.7), a hidden Thief (default 8, emerge distance 40, cue word 0, alarm group none) 27 units away, hero never moves. Tick numbers count from the wake test; random draws are shown as ranges.

| Tick | Event |
|---|---|
| 0 | 27 < 40 x 0.7 = 28: sub-state 1 |
| 1 | Emerge clip 36 requested (gate 57); the Thief leaps about 11 units toward the hero over the clip: d is about 16 at tick 58 |
| 58 | Gate passes; class state 19 set |
| 59 | Set-up tick: outer 4, inner 10, hold 0 |
| 60 | First choice tick: slot 2 49 %, else slot 1 25 %, else none (26 %); each later tick the same until one passes; also inner 10 rolls (d about 16 is inside 6 to 16: no approach) |
| 60 + G | Slot 2 chosen (G geometric): charge starts (state 6 skips A, B requested, state 7 the next tick); run at 0.1825 per tick, reaches d <= 5 about 60 ticks later |
| about 122 + G | State 8: clip 33 requested (c0); hit at c0 + 16 = about 138 + G (damage 1, steal roll); gate c0 + 69; end path c0 + 70 = about 192 + G; recovery int[15, 120]; slot 2 cooldown int[60, 120] counted from c0 + 70 |
| 60 + G | Alternatively slot 1 chosen (sequencer state 0): A requested at 61 + G, its gate at 118 + G, B requested the same tick, shot released at 166 + G (7 damage if it hits), B gate 195 + G, end path 196 + G |
| 195 to 330 | Next choice from end path + N (N = 15 to 120): over 600 ticks a still hero is attacked about 2 to 3 times from range, with the charge hitting for 1 and the shot for 7 |

If the hero walks in and swings at the hidden cue-0 Thief, nothing happens until the wake test has passed (not hittable). A swing that lands after the wake tick is doubled and sends the Thief straight to agro, cutting the emerge short; it then reacts for 41 ticks and counters with 25 of 101 per tick when slot 0 or 2 is eligible.

#### Open questions

1. Resolved (High, raised D711; proactive (open close-out)): a hidden cue-0 ambusher is not drawn, because the same hidden test that makes it untargetable and unhittable (SPEC-0036 invisible rule) is part of the actors' drawable predicate, and the routine that queues each character's model for the frame is gated by that predicate (see the hidden-minion item in the Minion Grunt section). Rule: do not draw it until the emerge clip starts.
2. Model scale of the hurt capsule: Resolved (High): scale 1; neither the row nor the spawn record carries a scale and the spawn bind applies none (SPEC-0006; SPEC-0038 Open question 94). Use the Rogue's capsule values unchanged.
3. The second-stage wake chance: Resolved (High; proactive (open close-out)): the state-2 notice check on the entry tick is a separate roll with fresh draws from the pre-step's pass that entered the state (SPEC-0038 Behavior 5, state 2). So there are two independent passes on the first tick (the second is the same chance again), then one per awareness cycle.
4. Weapon contact geometry (as Round 0): Resolved by the general rule of the shared field behaviour. The distances are in the Weapon reach table. Stand-in only for a port without attachment frames (rewrite choice): count a contact on a window tick when a level hero is between 1.8 behind and 4.0 ahead of the Thief (slot 0) or between 2.5 behind and 9.3 ahead (slot 2) at the tick.
5. The gait left for the coin run after a fight: Resolved (High). Entering state 17 changes no mode word and no gait-set word, and the run plays the clip of the gait number that the last gait call left, with the facing rule of that gait. So after a fight the clip depends on the last moving sub-state: the approach or a sequencer closing step leaves gait 0 (the strafe set's word 0, id 28 for the Thief and Rogue); a back-off leaves gait 3 (id 32 for the Thief; the enemy then faces away from the coin and runs backwards toward it); a circle leaves gait 5 or 6 (ids 29 and 30, with the side-gait facing); the hold sub-state makes no gait call and keeps the earlier one. After the idle states 5, 7 and 8 it is the walk id 2. Rewrite: store the last gait number per enemy and use it unchanged.

### Bandit and Thug

One guide for both: the Bandit (monster type 71 variant 0, row 151; on-screen names Bandit, Sid the Vicious, Lump) and the Thug (type 73 variant 0, row 154; Thug, Thud, Korvin the Krusher) are rush-approach melee brawlers on the same class-17 machine and nearly the same animation table (42-bone human skeleton, 43-clip set; the ids below give the same clip for both unless a column says otherwise). They differ in row values, in the Bandit's three blockable swings against the Thug's grab-and-throw, and in the Thug's dead slot. Both can guard against the hero's swings and shots, which no other kind in this batch does.

#### Identity and tunables

| Item | Bandit (row 151) | Thug (row 154) |
|---|---|---|
| Hit points | 60 | 120 |
| Body: radius, height, weight | 2.0, 4.0, 5.5 | 2.5, 5.0, 3.0 |
| Class, approach | 17, approach 1 (rush) | 17, approach 1 (rush) |
| Difficulty, target type | 8, 0 | 8, 0 |
| Hurt shape | One capsule on bone 1: radius 0.97, length 2.01, base at the bone | One capsule on bone 1: radius 1.41, length 2.93, base offset (0, -0.09, 0.05) from the bone |
| Weapon volumes (finite cylinders; attach point 0 is bone 29, point 1 bone 11) | Weapon 1: radius 4.0, full height 1.5 | Weapon 1: radius 5.0, height 1.5; weapon 2: radius 3.0, height 1.0 |
| Notice | Cone cosine 0.707, awareness 90, timer 60 (cycle 62), chance 70 at range 1 falling to 5 at range 30 | Cone 0.707, awareness 100, timer 15 (cycle 17), chance 90 at range 5 falling to 10 at range 40 |
| Rush band | Rush melee distance 3 to 6; desired = 3 + 3 f, f = int[20, 80] / 100 (3.6 to 5.4, redrawn after every attack choice) | same |
| Turn value | 1.0 | 0.5 |
| Stand-off radius (wait in line) | 20 | 20 |
| Recovery after an attack | int[60, 180] | 0 to 0 (none) |
| Missile defence | Hold 10, dodge 0, block 50 | same |
| Melee defence | Block 50 / 40 / 30 (quick / normal / heavy), dodge 0, defence timer int[30, 120], blocking angle 0.92388 | Block 50 / 30 / 30, dodge 0, defence timer int[30, 120], blocking angle 0.92388 |
| Socialize | flag 1, pair radius 20 | flag 1, pair radius 20 |
| Map search | none | none: map search flag 0 (the unused words hold type 1, distance 100, chance 100, greedy range 10) |
| Death | Disappear 600 | Disappear 600 |
| Placements in play | 32: default 8 on 13, 5 on 6, 7 on 6, 6 on 4, 0 on 3 | 12: default 7 on 6, 8 on 3, 0, 5 and 6 on 1 each |

Attack slots (slot numbers from 0; test order 3, 2, 1, 0). Speeds are the wind-up, strike and recovery words.

| Slot | Kind | Band (strict) | Chance | Arc | Range | Delay | Damage | Speeds | Flags | Counter |
|---|---|---|---|---|---|---|---|---|---|---|
| Bandit 0 | melee | 0 to 10 | 75 | 0.92388 | 7.0 | int[60, 180] | 10 | 1 / 1 / 1 | none | none |
| Bandit 1 | melee | 0 to 6 | 50 | 0.92388 | 5.0 | int[60, 120] | 15 | 1 / 1.25 / 1 | none | trigger 6, chance 25 |
| Bandit 2 | melee | 0 to 15 | 20 | 0.92388 | 7.0 | int[60, 120] | 20 | 1 / 1 / 1 | none | none |
| Thug 0 | melee | 0 to 10 | 25 | 0.92388 | 7.0 | int[60, 180] | 10 | 1 / 1 / 1 | none | none |
| Thug 1 | melee | 0 to 6 | 25 | 0.92388 | 5.0 | int[60, 180] | 15 | 1 / 1.25 / 1 | none | none (trigger 0) |
| Thug 2 | melee | 0 to 15 | 20 | 0.92388 | 7.0 | int[60, 240] | 25 | 1 / 1 / 1 | none | none |
| Thug 3 | melee, grab-and-throw | 0 to 15 | 75 | 0.92388 | 6.0 | int[120, 240] | 0 (steal) | 1 / 1 / 1 | steal and grab (0x04 and 0x08) | trigger 6, chance 50 |

No slot has a charge, knockback, status or projectile. Slot 3 of the Bandit is unused; slot 3 of the Thug is the grab. Thug steal: Neopoints int[20, 200], chance 50, selector 0; throw speed 15.

| Slot | Phase ids and clips |
|---|---|
| Bandit / Thug 0 | A 33 none; B 34 = clip 12 (19 keys, one-shot, weapon 1 on keys 7 and 8, root 1.6 units forward); C 35 none; D 36 = clip 33 (Bandit, 13 keys) or clip 13 (Thug, 13 keys); E 37 none |
| Bandit 1 | A 38 none; B 39 = clip 14 (20 keys, weapon 1 on keys 7 to 9); C 40 none; D 41 = clip 34 (10 keys); E 42 none |
| Bandit / Thug 2 | A 43 = clip 38 (4 keys, gate 13); B 44 = clip 37 (12 keys, weapon 1 on keys 1 to 3, root 2.1 forward); C 45 none; D 46 = clip 35 (Bandit, 9 keys; none for the Thug); E 47 none |
| Thug 1 | None of the five ids has a clip: ids 38 to 42 are all missing |
| Thug 3 | A 48 none; B 49 = clip 16 (10 keys, one-shot, weapon 2 on key 9); C 50 = clip 18 (32 keys, one-shot, weapon 2 on keys 0 to 25, release bit on key 25 as well, gate 124); D 51 = clip 17 (14 keys); E 52 = clip 39 (35 keys, gate 136) |

Animation ids and clips (identical for both unless stated; speed byte 2, 0.25 keys per tick, except clip 0):

| Id | Use | Clip |
|---|---|---|
| 0, 7 | idle and guard stand | clip 0 (40 keys, speed byte 1: 0.5 keys per tick, 80 ticks a pass, loops) |
| 1 | agro idle pick | clip 30 (16 keys, loops) |
| 2 / 4 | walk (states 5, 7, 8) / patrol walk | clip 1 (12 keys, loops, 5.63 u/s) / clip 31 (15 keys, loops, 3.96 u/s) |
| 3, 8 / 6 | rest fidget and guard look / patrol fidget | clip 3 (11 keys) / clip 2 (35 keys) |
| 9 | hide pick | Bandit clip 28 (20 keys, one-shot, gate 77); Thug none (clip 0 plays) |
| 10 | emerge | clip 29 (15 keys, one-shot, gate 57, 6.1 units forward) |
| 16, 17, 18 | search idle, search end, alert | clips 8 (50 keys), 9 (40 keys, gate 156), 10 (34 keys, gate 132) |
| 21 | rush forward (gaits 0 and 2) | clip 32 (8 keys, loops, 12.6 u/s) |
| 22 | rush hold | clip 30 (16 keys, loops) |
| 23 | rush back step | clip 11 (9 keys, loops, 11.2 u/s backward) |
| 28 to 32, 53 to 55 | strafe set and dodges | none (never requested: the approach is rush and the dodge chances are 0) |
| 56 | block | clip 19 (10 keys, one-shot, gate 37) |
| 126 | block-hit | clip 36 (8 keys, gate 29) |
| 57 | hit reaction kind 0 | clip 20 (11 keys, one-shot, gate 41) |
| 58 | death | clip 21 (20 keys, gate 77) |
| 73 | victory pose | clip 27 (33 keys, gate 128) |
| 14, 111 to 114 | chat | Bandit: id 14 clip 25, ids 111 to 114 clips 4, 5, 6, 7; Thug: id 14 clip 5, ids 111 to 113 clips 4, 6, 7 (114 missing); 30 to 52 keys |
| 115 to 119 | fidgets | clips 2, 3, 5, 0, 0 |

#### Start and wake

Default 8 (Bandit 13, Thug 3): hidden at home; 11 of the Bandit's 13 hidden placements and 1 of the Thug's 3 have cue word 0 (not hittable until the emerge starts); the other 4 (two Bandits and two Thugs, all in the Coliseum) have cue word 1. The Bandit's hide pick plays its clip 28 (20 keys) once; the Thug has no hide clip and shows clip 0. Emerge: id 10, clip 29, 57-tick gate: wake test tick w, request w + 1, agro w + 58, set-up w + 59, first choice w + 60. A Thug with emerge distance 0.0 never wakes by distance (only by hit or alarm). Default 5, 6 and 7: idle states and the two-stage wake of the common rules; the alert clip is 132 ticks and the search-end clip 156 ticks. The Thug's short notice cycle (17 ticks) and high awareness make it notice at once inside the near range (5 x F1): a standing hero inside 3.5 units is always noticed; the Bandit's near range is 0.7 standing.

#### Per-tick order (agro)

As Round 0 with these differences: the rush machine replaces the strafe machine (below); neither runs a coin search; the Bandit and Thug evaluate the melee defence for blocks, not dodges. Pre-step, agro machine (recovery, guard-state reset, missile defence, melee defence, lost-sight test, normal choice, counter choice, hide gate, outer switch, leash), class-19 handler, animation and motion passes.

#### Attack chooser

Slots tested 3, 2, 1, 0, once per tick while the hero is attackable, the outer sub-state is 1, 3, 4 or 11 (the rush machine is outer 1) and the recovery countdown is below 1. A slot passes when its cooldown is below 1, d is inside the band (strict), the facing dot is above 0.92388 (22.5 degrees), a roll int[1, 100] is below the chance (rush enemies have no backbiter factor), and a route exists or d is below 10.0. Probabilities per tick with all cooldowns 0, recovery 0 and the hero in front:

| d | Bandit | Thug |
|---|---|---|
| 0 < d < 6 | 89 % (slot 2 19 %, slot 1 40 %, slot 0 31 %) | 88 % (slot 3 74 %, slot 2 5 %, slot 1 5 %, slot 0 4 %); slot 1 is the empty feint |
| 6 <= d < 10 | 79 % (slot 2 19 %, slot 0 60 %) | 84 % (slot 3 74 %, slot 2 5 %, slot 0 5 %) |
| 10 <= d < 15 | 19 % (slot 2 only) | 79 % (slot 3 74 %, slot 2 5 %) |
| d >= 15 | 0 | 0 |

On a choice the slot's cooldown is drawn, the sequencer starts in state 0 (no slot has a charge), and the desired distance is redrawn. State 0: while d is above the slot's range the enemy walks toward the hero at the rush speed (12.6 u/s; the step is dropped within the sum of the radii: Bandit 2.0 plus the hero's 1.175, Thug 2.5 plus 1.175), then state 1. So a Bandit at d between 7 and 15 that picks slot 2 first closes to 7.0, winds up and strikes.

#### Movement (rush, outer sub-state 1)

Entered with inner 1 (hold) and the gait set 21, 21, 21, 23 and 55; every return from an attack, a block or a hit reaction enters it the same way, so an enemy that is then 3 to 6 units from the hero stays where it is and only one farther than 6 walks in to the desired distance. With a route: inner 0 gait 0 (or gait 2 when d is above 12), id 21 at 12.6 u/s, steering at the hero, until d is below the desired distance (3.6 to 5.4), then inner 1; inner 1 holds, facing the hero (turn blend: Bandit 1.0, Thug 0.5) with id 22; d below 3 gives inner 2 (back off, id 23 at 11.2 u/s, to the point 8 units from the hero along the hero line, until d is above the desired distance), d above 6 gives inner 0. Without a route the enemy walks the waypoint list and the leash counter runs (common rules). Because the hero walks at 13.5 and the rush at 12.6 u/s, a walking hero keeps its distance; a running hero (19.3) escapes. The wait-in-line state (outer 12, id 2 walking) holds the rest of a pack (common rules).

Movement table (row 151 Bandit and row 154 Thug, the same clips; ground; radius 2.0 (Bandit) and 2.5 (Thug); ground turn 1.0 (Bandit) and 0.5 (Thug); rush band 3 to 6, desired 3.6 to 5.4). The Thug's size selector enlarges its body only; its travel is the Bandit's (SPEC-0038 Behavior 51 item 16).

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, walk home, wait in line, named-target follow | root | 2 or 11 (12) | 0.094 | 5.63 | steer | arrival 0.5, notice |
| Patrol | root | 4 (15), 0.008 to 0.161 per tick inside the cycle | 0.066 | 3.96 | steer | arrival 0.5 |
| Approach (inner 0), sequencer state 0 | root | 21 (8) | 0.210 | 12.60 | steer | d below desired; state 0: the slot range |
| Hold (inner 1) | none | 22 (16) | 0 | 0 | aim 1.0 (Bandit) or 0.5 (Thug) | d below 3 or above 6 |
| Back off (inner 2), below 3 | root, facing away from the point steered to | 23 (9) | 0.187 backward | 11.20 | steer, back gait | d above desired |
| Waking (10 or 82) | root | (15) | | forward 6.08 over 60 ticks | | gate |
| Confused (outer 11) | root | 69 (38, loop) | 0.130 | 7.81 | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Hit (reaction kind 0) | none (0.02) | 57 (11) | 0 | 0 | snap to attacker | gate |
| Dodge | none: ids 53 to 55 missing (clip 0, no root) | | 0 | 0 | | |
| Corpse | none | 58 | 0 | 0 | kept | timer 600 |

Worked example: the chase from 30 units in SPEC-0038 Behavior 51 (the Bandit stops at 4.17 with a desired distance of 4.5, 123 ticks after it starts walking). The Bandit and Thug do not flinch: a hit stops them where they stand.
#### State table

Ticks are relative to the tick s in which the state requests its clip.

| State | Action id and clip | Keys | Speed | Gate and exits |
|---|---|---|---|---|
| Hidden (class 8, sub 0) | 9 -> clip 28 (Bandit) or clip 0 (Thug) | 20 / 40 | 1.0 | Wake rule |
| Emerge | 10 -> clip 29 | 15, one-shot | 1.0 | Gate s + 57 then agro |
| Search (class 2) | 16 -> clip 8, 18 -> clip 10, 17 -> clip 9 | 50 / 34 / 40 | 1.0 | 18: gate s + 132 then agro; 17: gate s + 156 then the default state |
| Agro set-up (outer 0) | agro idle pick 1 -> clip 30 (the rush hold clip) | 16, loops | 1.0 | One tick, then outer 1 |
| Rush approach (inner 0) | 21 -> clip 32 | 8, loops | 1.0 | Until d is below the desired distance |
| Rush hold (inner 1) | 22 -> clip 30 | 16, loops | 1.0 | Faces the hero; leaves on d below 3 or above 6 |
| Back off (inner 2) | 23 -> clip 11 | 9, loops | 1.0 | Until d is above the desired distance |
| Slot 0 swing | B 34 -> clip 12 | 19, one-shot | 1.0 | Window s + 28 to s + 35; hit on the first touching tick: Bandit s + 28, Thug s + 29 for a level hero up to 5.5 ahead and after a walk-in, which ends 6.6 to 6.8 ahead (s + 28 at 6.0 and at the range limit of 7.0); gate s + 73; end path s + 74 |
| Bandit slot 1 swing | B 39 -> clip 14 | 20, one-shot | 1.25 | Hit at s + 23; the request tick's pass runs at the wind-up word 1.0 and the later passes at 1.25; gate s + 62 (miss path) or s + 71 (after a hit, state 3 runs at 1.0); end path one tick after the gate |
| Slot 2 swing | A 43 -> clip 38, then B 44 -> clip 37 | 4 / 12, one-shot | 1.0 | A gate s + 13; B requested the same tick (b = s + 13); window from b + 4; hit on the first touching tick, which for a level hero straight ahead by his distance at b, for the Bandit b + 4 up to 3.5 units, b + 5 at 4.0 and b + 7 from 4.5 to 7.0 (always after a walk-in, which ends 6.4 to 6.6 ahead), and for the Thug b + 4 up to 4.0, b + 5 at 4.5, b + 9 at 5.0 to 5.5 and b + 8 from 6.0 to 7.0 (always after a walk-in) (High); B gate b + 45; end path b + 46 = s + 59 |
| Blocked swing (hero blocked it) | D: 36 -> clip 33 or 13 / 41 -> clip 34 / 46 -> clip 35 | 13 / 10 / 9 | 1.0 | D plays to its end (gates 49 / 37 / 33), then state 5 and the end path |
| Block (outer 7) | 56 -> clip 19 | 10, one-shot | 1.0 | Held while the hero's swing query is true; block-hit 126 -> clip 36 once on a blocked hit; then the defence exit |
| Hit reaction kind 0 (outer 10) | 57 -> clip 20 | 11, one-shot | 1.0 | Gate s + 41, then outer 0 |
| Victory pose | 73 -> clip 27 | 33 | 1.0 | Gate s + 128, then the default-state step |
| Dead | 58 -> clip 21 | 20, one-shot | 1.0 | Plays once; 600-tick disappear countdown from progress 0.95 |

Defence exit: outer 0, base state 1, defence hold int[30, 120].

#### Thug slot 3: grab, steal and throw (High for the machine and its ticks)

The Thug's slot 3 does not use the weapon test. When it is chosen and the Thug is within 6.0 (state 0 closes in first):

1. Tick s: state 1 (A 48 missing) requests B (id 49, clip 16) and enters state 2.
2. Tick s + 1 (the grab machine's choose step; it is in its choose state from the start of the sequencer): if the Thug's facing dot toward the hero is above 0.5 and the hero is within 6.0, the hero's touched flag is clear (no stun test) and the straight path to the grab point is open, the hero is put in base state 53 (held; the hero cannot act, animation 143 each tick) and the grab point is the attach point named by the event bits of the current frame (none on clip 16's first keys, so point 0). One rumble of magnitude 0.7 for 1.0 s starts; it does not repeat while the hero is held (SPEC-0029 Behavior 23). In the same tick the machine requests C (id 50, clip 18; call that tick c = s + 1). If the dot is 0.5 or lower, or d is 6.0 or more, the grab is abandoned and the hero is not touched. If those two tests pass but the touched flag is set or the path test fails, the grab is also abandoned, and the hero is put in base state 1 with his velocity cleared (High). Either way, on s + 2 the machine's recover state requests the recovery clip E (id 52, clip 39, 35 keys), the strike state waits for its gate on s + 138 and the end path runs on s + 139 (High).
3. From tick s + 2 the held hero is carried: each tick the machine sets the carry slot to him and the enemy's model step places him at the enemy's attach point (SPEC-0029 Behavior 23). Each tick the machine checks that the hero's touched flag is clear and the straight path from the last good position to his present (carried) position is open; if not, the hold ends (hero back in base state 1 at the last good position).
4. The release bit is on key 25 of clip 18, first seen on tick c + 100 = s + 101. On that tick the hero's velocity is set to normalize(15 x facing + 8 x up) x 15 (throw speed) and the machine ends (state 4).
5. In the same tick s + 101 the strike test reports an ordinary hit (not a blocked one). The sequencer goes to state 3 (follow-through), the hero's take-hit runs with damage 0 (with the throw velocity the hero is knocked into action state 48, SPEC-0038 Behavior 15; no health is lost to the throw itself), and the steal rolls: a roll int[0, 100] below 50 (50 of 101) takes int[20, 200] Neopoints (limited to the wallet) and spawns the coins at the hero's position. The steal needs no positive damage result here, so armoured heroes are robbed too (a completed throw passes the steal gate by itself, SPEC-0029 Behavior 11a).
6. State 3 lets C (clip 18, 32 keys) play on to its gate on s + 125; state 5 then skips the recovery clip E because the slot has the grab flag (SPEC-0038 Behavior 13, state 5), so the end path runs on s + 126: recovery int[0, 0], slot 3 cooldown int[120, 240] counted from that tick. D (id 51) is not played. The whole grab cycle takes about 2.1 seconds (126 ticks).
7. The hero is held for about 100 ticks (1.7 seconds). A hit on the Thug while it holds the hero frees the hero at once (take-hit hook step 4) and starts the 41-tick reaction.

The slot has damage 0 and no weapon-volume path: guarding, blocking angle and the unblockable flag play no part, and the hero's shield does nothing against it.

#### Hit and hurt windows

| Attack | Window (ticks after request) | Hits | Damage (before armour) |
|---|---|---|---|
| Slot 0 (both) | s + 28 to s + 35 | one, on the first touching tick (Bandit s + 28; Thug s + 29 from its hold distance) | 10, blockable |
| Bandit slot 1 (R 1.25) | s + 23 to s + 32 | one, at s + 23 | 15, blockable |
| Slot 2 (both), B requested at b | b + 4 to b + 15 | one, on the first touching tick (b + 4 to b + 9 by distance, state table) | Bandit 20, Thug 25, blockable |
| Thug slot 3 | no window; hero seized at s + 1, thrown at s + 101 | steal roll at s + 101 | 0, steal 50 of 101, 20 to 200 Neopoints |
| Thug slot 1 | none (no clip) | none | 0 |

Hittable: always except while dead or script-held, and while hidden with cue word 0. The Bandit and Thug are hittable while blocking (the guard rule below) and during hit reactions. A hurt, knocked-down or dead hero is not attackable; a running swing still lands.

#### Sounds, clip effects and footsteps

Both use block 371 (High). Each cue starts when its id becomes current:

| Moment | Id | Bandit cue | Thug cue |
|---|---|---|---|
| Fidgets | 3 and 5 / 8 | silent | 0 / 15 |
| Emerge | 10 | 9 | 2 |
| Gives up the search | 17 | 1 | 16 |
| Alert | 18 | silent | 17 |
| Slot 0 swing | 34 | 3 | 18 |
| Slot 1 swing | 39 | 4 | silent (no clip) |
| Slot 2 wind-up, then smash | 43, then 44 | 20, then 28 | 20, then 28 |
| Grab reach, then the hold | 49, then 50 | not used | 25, then 27 |
| Own swing blocked by the hero | 36 / 41 / 46 | 26 / 11 / 11 | 26 / not used / silent |
| Block, block hit | 56, 126 | 11, 26 | 26, 26 |
| Hurt, dies | 57, 58 | 6, 7 | 21, 22 |
| Victory pose | 73 | silent | 15 |

Clip effects: 44 at 0.40 (about 19 ticks after b): effect 936 on the ground with a shake (0.4 s, strength 1.0, radii 10 and 50), whether the blow lands or not, and a swing trail for the whole clip; the Bandit alone also has a swing trail on 34 and 39 from 0.10 to 0.80; 58 at 0.90: effect 1201 on the ground at attachment points 7 and 4. The emerge 10 has no effect.

Footsteps: the Thug's row has rumble class 1 and shake class 0, so each footstep frame of its walk, patrol, rush, back-off and confused clips, and of the chat clip of id 113, rumbles the pad (magnitude 0.5 close by, fading to nothing at 30 units, SPEC-0029 Behavior 32) and moves no camera. The Bandit has neither.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Rows 151 (Bandit) and 154 (Thug); High.

| Kind, slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| Bandit 0 (B, clip 12) | w1 (4.0 x 1.5) | s+28 to s+35 (s+28 to s+33) | 2.1 to 3.7 / 0.5 to 2.2 / -1.8 to 2.5 | 1.7 to 7.2 | 3.2 to 9.0 | -6.3 to 5.8 |
| Bandit 1 (B, clip 14) | w1 (4.0 x 1.5) | s+23 to s+32 (s+23 to s+32) | -1.4 to 2.9 / 0.7 to 2.0 / -2.9 to 1.4 | -5.2 to 7.4 | -3.7 to 8.0 | -5.5 to 5.0 |
| Bandit 2 (B, clip 37) | w1 (4.0 x 1.5) | b+4 to b+15 (b+4 to b+15) | 2.2 to 3.8 / 0.3 to 5.1 / -0.8 to -0.4 | -0.2 to 8.2 | 0.9 to 9.5 | -6.5 to 9.0 |
| Thug 0 (B, clip 12) | w1 (5.0 x 1.5) | s+28 to s+35 (s+28 to s+33) | 3.0 to 5.1 / 0.7 to 3.1 / -2.5 to 3.5 | 3.5 to 9.2 | 5.3 to 11.0 | -6.9 to 7.4 |
| Thug 2 (B, clip 37) | w1 (5.0 x 1.5) | b+4 to b+15 (b+4 to b+15) | 3.1 to 5.2 / 0.5 to 7.1 / -1.2 to -0.5 | 0.4 to 10.6 | 1.5 to 11.9 | -7.5 to 12.0 |

On the last two window ticks of slot 0 (s+34 and s+35) neither weapon reaches a level hero straight ahead or behind. The Thug's slot 0 swing never touches a level hero closer than 3.5 ahead (the weapon is 3.0 to 5.1 in front of it). Thug slot 3 (grab), slot 1 (no clip) and the Bandit's unused slots have no weapon test.

#### Defence and counters

- Block (outer 7), melee. Decided once per hero swing as in Round 0 (latch; hold below 1; not in outer 10 and not mid-sequence except sequencer states 0, 1 and 5; hero within 8.0 and inside 60 degrees). Two rolls int[1, 100]: the first at most the block chance (Bandit 50 quick, 40 normal, 30 heavy; Thug 50, 30, 30) gives outer 7; the dodge chances are 0. In outer 7 the enemy faces the hero, plays 56 and is in the guard state for as long as the hero's swing query is true; a blocked hit plays 126 once; then the defence exit sets the defence hold to int[30, 120], during which no new defence decision is made. Tor's power step (sub-state 10) is never blocked or dodged.
- Missile block (outer 8): on every tick (defence hold below 1, not in a hit reaction) on which a hero shot's 10-tick path (hold value 10) meets the body: dodge roll below 0 never, block roll below 50 gives outer 8, which plays 56 while a shot is live; Roberta's quick shots bounce off a guarding enemy (SPEC-0036).
- What a guard does to the hero's swing: for a guarding Bandit or Thug and a hero swing that is not a power swing, let c = dot(enemy facing, hero facing). If c is below the blocking angle 0.92388 the hit is blocked: no damage, no reaction, a block effect, and the block-hit clip. If c is 0.92388 or more (the hero swings from behind within about 22 degrees of the enemy's own heading) the swing has no effect at all: no damage, no reaction, no cue. This is one of three states in which a swing does nothing (SPEC-0036 Hit detection step 4).
- Hit reaction: a hit that is not blocked, on an enemy that is not stunned, sets outer 10, kind 0 (id 57, 41-tick gate; kind 5 instead when the absorbed word is still set from an earlier hit its defence cancelled; a blocked or stunned hit starts no reaction; rule in SPEC-0038 Behavior 37, step 7); the first hit on a non-agro enemy is doubled and wakes it. No knockback.
- Counters: Bandit slot 1 only (trigger 6, chance 25): eligible when its cooldown is below 1 and d is below 6.0 with the hero within 22.5 degrees; one roll int[0, 100] below 25 per tick of the reaction (25 of 101): almost certain within 41 ticks. Thug slot 3 (trigger 6, chance 50): eligible when its cooldown is below 1 and d is below 15 within 22.5 degrees, 50 of 101 per tick: the Thug answers a hit with a grab almost every time slot 3 is off cooldown. The Bandit's slots 0 and 2 and the Thug's slots 0, 1 and 2 do not counter. A counter does not reset the shared recovery.

#### Hero actions against this enemy

| Hero action | What the Bandit or Thug does |
|---|---|
| Stands still outside the notice range | Idles, guards, wanders, patrols or hides |
| Quick swing in front of it (within 8.0, 60 degrees): Roberta's close swat, or a late roll inside Tor's chained variant | Blocks with 50 of 100 (the first roll must be at most 50), even if the swing would hit. Tor's chain from its first blow gets one roll, as a normal swing (next row) |
| Tor normal swing | Bandit blocks 40 of 100, Thug 30 of 100 |
| Tor heavy swing | Bandit 30 of 100, Thug 30 of 100 |
| Tor power step | Never blocked; damage by the power table |
| Swing from behind the guard (hero facing nearly the same way) | No effect at all when the enemy is guarding; a normal hit when it is not |
| Roberta's shots | Bandit and Thug roll a 49-in-100 block on every tick the path meets the body within 10 ticks (defence hold spent); a blocked shot bounces |
| A landed hit | Normal damage; doubled when not in agro; reaction kind 0; Thug counter-grab 50 of 101 per tick; Bandit slot 1 counter 25 of 101 |
| Hero guard (shield) | Blocks slots 0 to 2 when the hero faces the attacker (dot at most -0.5); does nothing against the Thug's grab |
| Hero hurt, knocked down or dead | No new choice; cooldowns stop; a running swing continues |
| Hero held by the Thug | Cannot act for about 100 ticks; a hit on the Thug frees it |
| Hero swap | Next tick all tests use the new hero |

#### Edge cases for implementers

- The Thug's recovery countdown is 0, so after slot 0 or 2 it can choose again as soon as the slot cooldowns allow; slot 3's cooldown (120 to 240) and the long grab keep the cadence slow.
- The Thug's slot 1 is a feint: when chosen (inside 6 units about 6 percent of choices while slot 3 is ready and over a third while slot 3 cools) the Thug walks up to 5.0 units from the hero, finds no wind-up and no strike clip, and ends the swing: choice c, sequencer state 1 on c + 1 (when it needs no walk), end path on c + 2, set-up on c + 3, next possible choice on c + 4. Damage 0, no animation of its own, recovery 0, cooldown int[60, 180].
- The Bandit's slot 1 plays its strike at 1.25 times speed; once the hit lands the rest of the clip drops to 1.0, so a swing that connects lasts 71 ticks and one that misses 62.
- A blocked swing (hero shield up and facing) adds the D clip (49 / 37 / 33 ticks) before the end path.
- The first state-2 tick of slot 3 grabs a hero who is within 6.0 even if the hero is mid-swing or mid-step; the hero's sub-state does not matter, only the touched flag, facing and path.
- Bandits and Thugs that are waiting in line (outer 12) walk to a random stand-off point in a square of side 20 centred on the hero (at most 10 from him along each axis) and do not swing; a group of four Bandits at starting gear produces one attacker at a time.
- The two defence rolls are made at the start of the hero's swing, before its window opens; a Bandit that blocked cannot block again for 30 to 120 ticks.
- Group alarms: the Bandit Caves, Farm Road and Meridell Plains ambush groups mix Bandits, Thieves and Thugs; the first to see the hero wakes the others within 46 ticks; hidden members play their emerge clip (57 ticks) and, with cue word 0, start the ambush sound sting (no camera).

#### What a port most likely gets wrong

1. Giving the Bandit and Thug a strafe machine and dodges. They rush, hold 3.6 to 5.4 units from the hero and block; there is no dodge clip.
2. Missing the block rules: a block is one decision per hero swing, takes the whole swing (hit from the side is blocked, from behind within 22 degrees does nothing, power steps always land).
3. Treating the Thug as a heavy puncher: its main attack deals no damage, steals 20 to 200 Neopoints at 50 of 101 (even through armour), and holds the hero for about 100 ticks.
4. Playing a clip for the Thug's slot 1; every id of that slot is missing, so the choice ends two ticks later (plus any walk to 5.0) with no swing, and still consumes the cooldown.
5. Using one recovery: the Bandit rests 60 to 180 ticks after each swing, the Thug none.
6. Missing the Bandit's slot 2 wind-up (13 ticks) and the 1.25 times speed of slot 1.
7. Giving every ambusher a hittable hidden state; only cue-word-1 records are hittable.
8. Waking from the idle states with a single roll; the two-stage wake and the 132-tick alert apply.
9. Letting every Bandit in a pack swing at once (the attack manager caps it).

#### Timeline test vector

Bandit at default 7 (guard, +0xC4 = 0), awareness 90 with timer 60, hero standing (F1 0.7) 20 units in front, hero never moves, Bandit facing the hero. Notice at 20 units: near 0.7, far 21; the chance is 70 + (5 - 70) x (20 - 1) / 29 = 27.4 inside the cone, which 27 of 100 draws pass, so one check passes with probability 0.9 x 0.27 = 24.3 percent per 62-tick cycle.

| Tick | Event |
|---|---|
| 0 to 62 x k | Notice checks on ticks 0, 62, 124, ... (24.3 % each; expected first pass at the fourth check, tick about 186) |
| n | Pass: state 2, id 16 starts; a second check on the same tick (same chance) and then one every 62 ticks inside the search window of 60 to 239 ticks (at most 4 more checks) |
| n or n + 62 ... | Second pass: id 18 requested (gate 132); the alert plays to its end even if later checks fail |
| n' + 132 | Agro set; n' + 133 set-up; n' + 134 first choice |
| n' + 134 on | Rush: d = 20, no slot band reaches it: id 21 at 12.6 u/s; at d < 15 slot 2 becomes eligible (19 % a tick) |
| about n' + 134 + 24 | d about 15; at d about 10 slot 0 enters; choices in the 7 to 10 range come with slot 2 19 %, slot 0 60 % |
| choice at d <= 7 | Slot 0: B at s, hit s + 28 (10 damage, blockable), end path s + 74, recovery int[60, 180]: next swing 135 to 255 ticks after the first |
| 600-tick horizon | A still hero is struck about 2 to 4 times by one Bandit; each cycle is 135 to 255 ticks |

A Thug in the same set-up (default 7, awareness 100, timer 15, near 5, far 40; standing hero at 20 units: chance 90 - 80 x 15 / 35 = 55.7 in the cone, so 55 percent per 17-tick cycle) notices within the first 2 or 3 checks (tick 0 to 34), plays the 132-tick alert, then rushes to about 4.5 units, chooses slot 3 at 74 percent a tick (arc permitting), walks to 6.0, grabs on s + 1, throws on s + 101, steals on the same tick with 50 of 101, and ends on s + 126; the next grab is eligible when slot 3's cooldown (120 to 240 counted from the end path) has run out, so after the first grab one or two more fit in 600 ticks, with swings of slots 2, 1 and 0 in between (53 percent a tick to start one at d below 6 while slot 3 is cooling: slot 2 19 %, slot 1 19 %, slot 0 15 %).

#### Open questions

1. Resolved (enemy sweep; High: the grab machine's failed choose tick only sets its recover state, and the clip request is made by the recover state on the next tick): an abandoned grab plays the recovery clip E (id 52) from s + 2; the strike state ends at its gate (s + 138) and the end path runs on s + 139.
2. Resolved (High; proactive (open question sweep, enemy details)): a hero in a shield or guard animation can be grabbed. The seize tests only that the hero's touched flag is clear (not a stun status; R-0278), the facing and range of the strike, and a clear path to the enemy's attach point; no guard, shield or action-state test exists, and the held state is written straight over the guard.
3. Resolved: the hero's reaction when thrown. The throw velocity is set first and the 0-damage take-hit then puts the hero in action state 48 (knocked), with no health change (SPEC-0038 Behavior 15).
4. Weapon contact geometry: Resolved by the general rule of the shared field behaviour. The distances are in the Weapon reach table. Stand-in only for a port without attachment frames (rewrite choice): count a window tick as a hit when a level hero is inside the "at the tick" range of that slot's row (for example 3.5 to 9.2 ahead for the Thug's slot 0).
5. Resolved (High; R-0184): a hidden Bandit or Thug in state 8 is not excluded by the peer test (it excludes only states 1, 2, 3, 19 and 21; SPEC-0038 Behavior 10), and the setter writes state 3 over state 8, so a hidden brigand within 40 units of a wandering one on the same mesh is pulled out to chat, with no emerge animation and no agro, and returns to hiding afterwards (SPEC-0038 Behavior 40, route 6).
6. Resolved (High; proactive (open close-out)): a guarding Bandit hit from behind (c at least its Blocking Angle) is not landed, so Tor pays no magic (SPEC-0036, block rule).

### Drackonack and Giant Drackonack

One guide for both. The Drackonack (monster type 66 variant 0, row 144) and the Giant Drackonack (type 67 variant 0, row 145) are the ridge and mine beasts: a 31-bone quadruped skeleton and a 40-clip set, two bite-charge attacks each, no projectiles, no steal, and no block. The Drackonack strafes (approach 4) and sprints at 26 u/s; the Giant rushes (approach 1), is nearly impossible to hit with a normal swing because it dodges 84 to 89 percent of them, and bites for 25 or 50. Both attacks are charges of kind 2 (a straight run with no steering, then a short bite window), which is the part a port most often gets wrong.

#### Identity and tunables

| Item | Drackonack (row 144) | Giant Drackonack (row 145) |
|---|---|---|
| Hit points | 55 | 300 |
| Body: radius, height, weight | 1.5, 2.0, 5.5 | 3.5, 4.5, 5.5 |
| Class, approach | 17, approach 4 (strafe) | 17, approach 1 (rush) |
| Difficulty, target type | 8, 1 | 12, 1 |
| Hurt shape | One capsule on the root bone: radius 1.6, length 2.18, base (0, -0.52, 0.57) | Root bone: radius 1.63, length 1.96, base (0, -0.58, 0.61) (as stored; no size factor is applied to it, High) |
| Weapon volumes | Weapon 3 only: radius 5.0, full height 3.0, at attach point 2 (bone 9) | Weapons 1 to 5 all radius 3.0, height 3.0 (the clips use weapon 3, attach point 2) |
| Notice | Cone 0.92388, awareness 75, timer 30 (cycle 32 ticks), chance 65 at range 3 falling to 10 at range 50 | same |
| Turn value | 1.0 | 0.5 |
| Movement band | Strafe desired 4 to 10 (desired = 4 + 6 f, 5.2 to 8.8), backbiter 0.5 | Rush melee distance 5 to 15 (desired = 5 + 10 f, 7 to 13) |
| Stand-off radius | 15 | 15 |
| Recovery after an attack | int[15, 30] | int[15, 30] |
| Missile defence | Hold 30, dodge 75, block 0 | same |
| Melee defence | Block 0; dodge 50 / 50 / 50 (quick / normal / heavy); defence timer 0 to 0 | Block 0; dodge 85 / 85 / 90; defence timer 0 to 0 |
| Other | Blocking angle 0, no damage reduction, knockback 0 on both slots, no map search, no socialize | same; its row also carries a tough-hide word of 1 that no code in the game reads; ignore it (High, Resolved D711: a whole-game search of the row's readers finds none) |
| Death | Disappear 300 | Disappear 420 |
| Placements in play | 85: default 5 on 36, 8 on 30, 6 on 16, 7 on 3 | 40: default 5 on 22, 6 on 8, 7 on 6, 8 on 4 |
| Alarm groups | Abandoned Mines groups 2, 4 and 5 (14 hidden Drackonacks in two region copies, emerge 5 or 15; 9 more hidden ones there have no group), Bandit Caves group 1, Drackon Ridge group 2 | Abandoned Mines group 3 (idle and patrolling), Drackon Ridge group 2 |

Attack slots (slots 2 and 3 are unused on both rows; test order 1, 0):

| Slot | Band (strict) | Chance | Arc | Range | Orient | Delay | Charge | Damage | Speeds | Counter |
|---|---|---|---|---|---|---|---|---|---|---|
| Drackonack 0 | 0 to 10 | 25 | 0.966 | 5.0 | yes | int[240, 420] | kind 2, float[5, 15) | 7 | 1 / 1 / 1 | trigger 2, chance 50 |
| Drackonack 1 | 0 to 15 | 50 | 0.966 | 5.0 | yes | int[240, 420] | kind 2, float[5, 15) | 7 | 0.8 / 0.8 / 0.8 | trigger 6, chance 30 |
| Giant 0 | 0 to 10 | 25 | 0.966 | 5.0 | no | int[30, 120] | kind 2, float[5, 15) | 25 | 1 / 1 / 1 | trigger 2, chance 60 |
| Giant 1 | 0 to 25 | 50 | 0.966 | 5.0 | yes | int[60, 120] | kind 2, float[5, 15) | 50 | 0.8 / 0.8 / 0.8 | trigger 6, chance 60 |

Slot 1 of each also has a damage-special flag 0x100 that nothing in class 17 reads, and a blocked-charge value that the kind-2 charge never uses (kind 2 never enters the blocked-charge state). The backbiter 0.5 of the Drackonack halves the roll threshold of both slots (to int(0.5 x chance): 12 and 25) whenever dot(enemy facing, hero facing) is 0 or less, that is, whenever the hero is not facing away from the Drackonack; the Giant has no strafe and no backbiter.

| Slot | Phase ids and clips |
|---|---|
| 0 | A 33 none; B 34 = the run clip (Drackonack clip 35: 10 keys, loops, 30.4 u/s; Giant clip 34: 10 keys, loops, 13.8 u/s); C 35 = clip 19 (8 keys, one-shot, weapon 3 on key 1, gate 29); D 36 = clip 18 (14 keys, backs 22 units; played only after a blocked charge, which kind 2 does not produce); E 37 none |
| 1 | A 38 none; B 39 = the run clip at speed 0.8 (24.3 / 11.0 u/s); C 40 = clip 19; D 41 = clip 18; E 42 none |

Animation ids (the Drackonack column first, then the Giant where it differs; one table serves every placement in play):

| Id | Use | Clip |
|---|---|---|
| 0 | idle | clip 15 (18 keys, loops) |
| 1 | agro idle pick | clip 33 (22 keys, loops) |
| 2 / 4 | walk (states 5, 7, 8) / patrol walk | Drackonack clip 26 (8 keys, loops, 7.5 u/s) / clip 30 (10 keys, 3.28 u/s); Giant clip 30 for both (3.28 u/s) |
| 3, 6, 7, 8 | rest fidget, patrol fidget, guard stand, guard look | clip 11 (43 keys), clip 20 (20 keys) or Giant clip 22 (30 keys), clip 24 (50 keys, one-shot) or Giant clip 33 (22 keys), clip 29 (18 keys) or Giant clip 11 |
| 9, 10 | hide pick, emerge | clip 2 (20 keys, loops), clip 1 (22 keys, one-shot, gate 85, 0.6 units forward) |
| 16, 17, 18 | search idle, search end, alert | clips 23 (40 keys), 13 (28 keys, gate 108), 25 (25 keys, gate 96) |
| 28 | Drackonack strafe gait 0 | clip 21 (12 keys, loops, 26.5 u/s) |
| 29, 30 | Drackonack circles | both clip 27 (8 keys, loops, 7.5 u/s sideways); id 29 plays it mirrored (root x negated), so id 29 travels along +x and id 30 along -x, the same signs as the Thief's two clips |
| 31 | Drackonack strafe hold | clip 0 (32 keys, speed byte 1: 0.5 keys per tick, loops) |
| 32 | Drackonack back step | clip 32 (8 keys, loops, 7.5 u/s backward) |
| 21, 22, 23 | Giant rush forward, hold, back | clips 34 (10 keys, loops, 13.8 u/s), 33 (22 keys, loops), 37 (10 keys, loops, 13.8 u/s backward) |
| 53, 54 | missile dodge | both clip 10 (9 keys, one-shot, 8.4 units to one side, gate 33) |
| 55 | melee dodge | Drackonack clip 8 (23 keys, one-shot, 19.8 units backward over its length, gate 89); Giant clip 37 (10 keys, loops, 9.2 units backward, gate 39) |
| 57 | hit reaction kind 0 | Drackonack clip 31 (14 keys, 8.3 units backward, gate 53); Giant clip 36 (9 keys, 3.8 units backward, gate 33) |
| 58 | death | clip 9 (22 keys, gate 85) |
| 73 | victory pose | clip 22 (30 keys, gate 116) |
| 115 to 117 | fidgets | Drackonack clips 11, 20, 24 (118 and 119 missing); the Giant has none |

The Drackonack's clip 20 (ids 6 and 116) is a walking loop with root travel (3.28 u/s), so each patrol fidget and each fidget 116 carries it about 4.3 units forward along its facing. The Giant's id 6 is clip 22, which stands.

#### Start and wake

Default 8 (Drackonack 30, Giant 4): hidden; the cue word is 1 on every one of them, so a hidden Drackonack or Giant can be hit and targeted; a hit wakes it with doubled damage. Emerge distances in play: Drackonack 5 (13 placements, 3.5 for a standing hero, 8.75 for a running one), 15 (9), 10 (2), 40 (4, Coliseum), 60 and 100 (1 each); Giant 10 (2) and 40 (2). The emerge clip is id 10 (22 keys, 85-tick gate): wake test tick w, request w + 1, agro w + 86, set-up w + 87, first choice w + 88. Groups: when one wakes, its group mates in states 8 wake 0 to 46 ticks later and play the same 85-tick clip; there is no ambush cue (cue word 1). Default 5, 6 and 7: the idle states and two-stage wake of the common rules: the alert clip is 96 ticks, the search idle 156 and the search end 108; at 20 units a standing hero is noticed with probability 0.75 x (65 - 55 x 17 / 47) = 34 percent per 32-tick cycle in the cone. Return to the default after losing the hero as the common rules.

#### Per-tick order (agro)

As Round 0 (the Drackonack in the strafe machine, the Giant in the rush machine). The coin search and the distance-hide gate do nothing for these rows.

#### Attack chooser

Slots tested 1 then 0, once per tick while the hero is attackable, the outer sub-state is 1, 3, 4 or 11 and the recovery countdown is below 1. A slot passes when its cooldown is below 1, d is inside the band (strict), the facing dot is above 0.966 (15 degrees), a roll int[1, 100] is below the threshold, and a route to the hero exists (a charge slot needs a route even inside 10 units). The threshold is the chance, except for the Drackonack when the hero is not facing away (above): 25 for slot 1 and 12 for slot 0.

| d | Drackonack, hero facing it or sideways | Drackonack, hero facing away | Giant |
|---|---|---|---|
| 0 < d < 10 | 32 % (slot 1 24 %, slot 0 11 %) | 61 % (slot 1 49 %, slot 0 24 %) | 61 % (slot 1 49 %, slot 0 24 %) |
| 10 <= d < 15 | 24 % | 49 % | 49 % (slot 1 only) |
| 15 <= d < 25 | 0 | 0 | 49 % |
| d >= 25 | 0 | 0 | 0 |

On a choice the slot's cooldown is drawn (long: Drackonack 240 to 420 ticks per slot), the sequencer starts in state 6 (the charge), and all distances are redrawn (the charge distance for either slot is float[5, 15)). A counter choice starts the same state 6 without redrawing, so it uses the value of the last normal choice. The Drackonack's slot cooldowns are so long that over 600 ticks each slot is used about twice and the Drackonack spends most of the time strafing.

#### Charge (sequencer states 6, 7, 8, 12), the only way these enemies hurt

1. Tick c (the choice tick, sequencer state 6). The enemy aims at the hero once, with blend weight equal to its turn value (Drackonack 1.0 = faces the hero exactly, Giant 0.5 = half way from its heading). A 33 or 38 is missing, so the run clip B is requested in the same tick at the slot's strike speed (slot 0: 1.0, slot 1: 0.8) and state 7 begins on the next tick. The start point is the enemy's position.
2. State 7 (run), from c + 1: the root travel of the run clip moves the enemy along its fixed heading, no steering and no strike test. Per-tick travel: Drackonack slot 0 0.5065, slot 1 0.405; Giant slot 0 0.230, slot 1 0.184. Each tick: if the hero is within the melee range 5.0 (distance between the two positions), state 8; otherwise if the distance travelled from the start point has reached the drawn charge distance (5 to 15), state 12. Also state 12 when more than 100 ticks have passed and the speed is at most 0.001.
3. State 8 (bite): its first tick c0 is the tick after state 7 saw the hero within 5.0, and it requests C (id 35 or 40, clip 19) at rate 1.0: weapon 3 is live only on key 1 of the clip, which is seen on ticks c0 + 4 to c0 + 7, so one hit: on c0 + 4 for the Drackonack from every distance at which the bite can start, and on c0 + 6 for the Giant, whose body keeps a level hero 4.675 or more ahead, just beyond its weapon on c0 + 4 and c0 + 5 (High) (damage 7, 25 or 50, blockable). C passes its gate at c0 + 29, state 12 is set, and the end path runs on c0 + 30 (E is missing): recovery int[15, 30], slot cooldown redrawn.
4. Because the run does not steer, a hero who steps aside is missed. Because it does not test strikes, the run never damages the hero by contact; only the bite does. A hero who steps aside is run past (the chase-stop rule applies only to sequencer states 0 to 3). A hero who stays is never run into: the run ends when he is within 5.0, more than the sum of the radii (2.675 and 4.675). A kind-2 charger stays solid in states 7 and 8 (SPEC-0038 Behavior 13, state 7), so if the bite clip's small forward travel brings the bodies together, the hero's own body push moves the hero, not the enemy (SPEC-0033 Behavior 53).
5. If the drawn charge distance is shorter than the hero's distance minus 5.0 the charge stops short with no bite; for a standing hero at distance d between 10 and 20 the probability that the bite is reached is (20 - d) / 10, at 10 or less it is 1, at 20 or more 0. A counter charge may use the stale distance of the last normal choice.

#### Movement

Drackonack (strafe, outer 4): as the Thief's strafe rules with the band 4 to 10: inner 10 holds (face the hero at turn 1.0, id 31 clip 0) for int[60, 180] ticks and then rolls int[1, 3] (stay, circle inner 8 travelling to its right, circle inner 9 travelling to its left, with the lock rule; SPEC-0038 Behavior 51 item 7); d above 10 gives the approach (inner 7, id 28 at 26.5 u/s, which no hero can outrun); d below 4 with no lock gives the back off (inner 11, id 32 at 7.5 u/s, to the point 10 units from the hero, until d exceeds the desired distance 5.2 to 8.8); circling is 7.5 u/s. Giant (rush, outer 1): inner 0 walks at 13.8 u/s (id 21) toward the hero until d is below the desired distance (7 to 13), inner 1 holds facing the hero at turn 0.5 (id 22), d below 5 gives inner 2 (back off, id 23 at 13.8 u/s, to the point 17 units from the hero) and d above 15 gives inner 0; with no route the waypoint walk and leash apply. Sequencer state 0 is never used (both slots charge).

Movement table, Drackonack (row 144; ground; radius 1.5; ground turn 1.0; strafe band 4 to 10, desired 5.2 to 8.8):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, walk home, wait in line, named-target follow | root | 2 or 11 (8) | 0.125 | 7.50 | steer | arrival 0.5, notice |
| Patrol | root | 4 (10) | 0.0547 | 3.28 | steer | arrival 0.5 |
| Approach (inner 7), above 10 | root | 28 (12) | 0.441 | 26.49 | steer | d below desired |
| Hold (inner 10) | none | 31 (clip 0) | 0 | 0 | aim 1.0 | int[60, 180] ticks, then the roll |
| Circle inner 9 / inner 8 | root, sideways | 29 / 30 (8) | 0.125 | 7.50 | side gait (SPEC-0038 Behavior 51, items 6 and 7) | hold count, blocked, band |
| Back off (inner 11), below 4 | root, facing away from the point steered to | 32 (8) | 0.125 backward | 7.50 | steer, back gait | d above desired or blocked |
| Charge run (state 7) | root | 34 or 39 (10) at 1.0 / 0.8 | 0.5065 / 0.405 (0.31 to 0.72 inside the cycle at 1.0) | 30.38 / 24.30 | none (straight) | within 5.0, the drawn 5 to 15, or blocked |
| Bite (state 8) | root | 35 or 40 (8) | | forward 0.78 over 32 ticks | none | gate |
| Hit (reaction kind 0) | root | 57 (14) | | back 8.38 over 56 ticks | snap to attacker | gate |
| Heavy hit 62 | root | 62 (35) | | back 22.80 over 140 ticks | | gate |
| Dodge 53 / 54, 55 | root | (9), (23) | | side 7.89 over 36; back 19.79 over 92 | | gate |
| Corpse | root | 58 (22) | | back 6.01 over 88 ticks, nothing held | kept | timer 300 |

Movement table, Giant Drackonack (row 145; radius 3.5; ground turn 0.5; rush band 5 to 15, desired 7 to 13; size selector 1, body about 1.9 times larger, travel not scaled):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home, wait in line | root | 2 or 4 (10) | 0.0547 | 3.28 | steer | arrival 0.5, notice |
| Approach (inner 0) | root | 21 (10) | 0.230 | 13.79 | steer | d below desired |
| Hold (inner 1) | none | 22 (22) | 0 | 0 | aim 0.5 | d below 5 or above 15 |
| Back off (inner 2), below 5 | root, facing away from the point steered to | 23 (10) | 0.230 backward | 13.79 | steer, back gait | d above desired |
| Charge run (state 7) | root | 34 or 39 (clip 34, the same clip as the approach id 21; 10 keys) at 1.0 / 0.8 | 0.230 / 0.184 | 13.79 / 11.03 | none (straight) | within 5.0, the drawn 5 to 15, or blocked |
| Bite (state 8) | root | 35 or 40 (8) | | forward 0.78 over 32 ticks | none | gate |
| Hit (reaction kind 0) | root | 57 (9) | | back 3.71 over 36 ticks | snap to attacker | gate |
| Dodge 53 / 54, 55 | root | (9), 55 = the back-off clip | | side 7.89 over 36; back 13.79 per second while it plays | | gate |
| Confused (outer 11), both kinds | none | 69 missing: clip 0 | 0 | 0 | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root | 58 (22) | | back 6.01 over 88 ticks, nothing held | kept | timer 420 |

The Giant's id 11 (named-target follow) is missing and plays clip 0 (no root), so a Giant in state 9 cannot follow. Port mistakes: scaling the Giant's speed by its size (its charge is less than half the small kind's, 13.79 against 30.38); letting the charge steer; using one speed for the Drackonack's wander (7.50) and patrol (3.28).
#### State table

| State | Action id and clip | Keys | Speed | Gate and exits |
|---|---|---|---|---|
| Hidden (class 8, sub 0) | 9 -> clip 2 | 20, loops | 1.0 | Wake rule |
| Emerge | 10 -> clip 1 | 22, one-shot | 1.0 | Gate s + 85 then agro |
| Search (class 2) | 16 -> clip 23, 18 -> clip 25, 17 -> clip 13 | 40 / 25 / 28 | 1.0 | 18: gate s + 96 then agro; 17: gate s + 108 then the default state |
| Agro set-up (outer 0) | agro idle pick 1 -> clip 33 (the out-of-agro idle 0 is clip 15) | 22, loops | 1.0 | One tick, then outer 4 (Drackonack) or outer 1 (Giant) |
| Strafe hold / approach / circle / back off (Drackonack) | 31 -> clip 0; 28 -> clip 21; 29, 30 -> clip 27; 32 -> clip 32 | 32 / 12 / 8 / 8 | 0.5 keys per tick for clip 0, otherwise 0.25 | As the strafe rules |
| Rush approach / hold / back off (Giant) | 21 -> clip 34; 22 -> clip 33; 23 -> clip 37 | 10 / 22 / 10 | 1.0 | As the rush rules |
| Charge run (state 7) | 34 or 39 -> run clip | 10, loops | slot 0 1.0, slot 1 0.8 | Until the hero is within 5.0 or the charge distance is travelled |
| Bite (state 8) | 35 or 40 -> clip 19 | 8, one-shot | 1.0 | Hit at c0 + 4 (Drackonack) or c0 + 6 (Giant); gate c0 + 29; end path c0 + 30 |
| Melee dodge (outer 5) | 55 -> clip 8 (Drackonack) or clip 37 (Giant) | 23 / 10 | 1.0 | Gate s + 89 (Drackonack) or s + 39 (Giant); then the defence exit |
| Missile dodge (outer 6) | 53 or 54 -> clip 10 | 9 | 1.0 | Gate s + 33; then the defence exit |
| Hit reaction kind 0 (outer 10) | 57 -> clip 31 (Drackonack) or clip 36 (Giant) | 14 / 9 | 1.0 | Gate s + 53 / s + 33, then outer 0 |
| Victory pose | 73 -> clip 22 | 30 | 1.0 | Gate s + 116 |
| Dead | 58 -> clip 9 | 22, one-shot | 1.0 | Plays once; disappear countdown (300 or 420) from progress 0.95 |

Defence exit: outer 0, base state 1, defence hold int[0, 0] = 0.

#### Hit and hurt windows

| Attack | Window | Hits | Damage per hit before armour |
|---|---|---|---|
| Drackonack slot 0 or 1 bite | c0 + 4 to c0 + 7 | one, at c0 + 4 | 7, blockable |
| Giant slot 0 bite | c0 + 4 to c0 + 7 | one | 25, blockable |
| Giant slot 1 bite | c0 + 4 to c0 + 7 | one | 50, blockable |

The run is not a hit. The enemy can be struck in every state except a melee dodge or missile dodge (outer 5, 6), while dead, while script-held, and (never for these rows) while hidden with cue word 0. A hit while charging cancels the charge (hit reaction); a hit in the bite window cancels the bite. A hurt, knocked-down or dead hero is not attackable (no new choice, cooldowns stop), but a charge already running continues and its bite still lands.

#### Sounds, clip effects and footsteps

Both use block 369 (High); the Giant has its own deeper cues for most moments.

| Moment | Id | Drackonack cue | Giant cue |
|---|---|---|---|
| Walk (states 5, 7, 8) | 2 | 4 | 4 |
| Rest and patrol fidgets, guard look | 3, 6, 8 | 0, 1, 1 | 16 |
| Guard stand, hide pose | 7, 9 | 7, 1 | 7, 17 |
| Emerge | 10 | 2 | 18 |
| Search | 16 | 34 | 35 |
| Alert | 18 | 2, from key 8 (32 ticks in) | 18, from key 12 (48 ticks in) |
| Approach | 28 (Drackonack), 21 (Giant) | 15 | 15 |
| Hold | 31, 22 | 5 | 4 |
| Circle, back step | 29 and 30, 32 | 4 | not used |
| Back off | 23 | not used | 32, loop |
| Charge run, slot 0 | 34 | 5 | 21 |
| Charge run, slot 1 | 39 | silent (its cue 5 has start key 30 on a 10-key clip); heard once, at the request, in the 2 of 32 cases where the charge starts from the last two keys of the strafe hold 31 (SPEC-0005) | 21 |
| Bite | 35 or 40 | 6 | 22 |
| Missile dodge | 53, 54 | 9 | 25 |
| Melee dodge | 55 | 32, loop | 33, loop |
| Hurt, dies | 57, 58 | 10, 11 | 26, 27 |

The victory pose 73, the search end 17 and the patrol walk 4 are silent on both. The Drackonack's idle fidgets 115, 116 and 117 have cues 0, 3 and 7.

Clip effects (all on the ground under the body): dust effects 1415 or 1416 run for the whole of most clips. Drackonack: 1416 on 2, 4, 18, 29, 30, 35 and 40; 1415 on 3, 6, 10, 28, 39, 53 to 55 and 73; none on 34. Giant: 1416 on 2, 4, 10, 18, 21, 35, 40 and 53 to 55; 1415 on 3, 6, 22, 23 and 73; its slot-1 run 39 shows effect 1417 at attachment point 3 for the whole clip and 1416 from 0.70. Both: 58 at 0.90: effect 1201 at attachment points 7 and 4. The bites have no swing trail and no shake.

Footsteps: the Giant's row has shake class 2 and rumble class 2, so each footstep frame of its walk, rush, charge run, back-off, dodge and emerge clips (the alert clip has none) shakes the camera (strength 1.0 within 10 units, nothing beyond 50) and rumbles the pad (magnitude 0.75, nothing beyond 30) (SPEC-0029 Behavior 32). The Drackonack has neither.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Rows 144 and 145; High. Both slots use the same bite clip, so the two slots give the same figures; c0 is the tick the bite clip is requested.

| Kind, slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| Drackonack 0 and 1 (C, clip 19) | w3 (5.0 x 3.0) | c0+4 to c0+7 (c0+4 to c0+7) | 1.1 to 1.9 / 1.6 to 2.3 / -0.1 | -4.2 to 7.0 | -3.4 to 7.9 | -6.0 to 6.0 |
| Giant Drackonack 0 and 1 (C, clip 19) | w3 (3.0 x 3.0) | c0+4 to c0+7 (c0+4 to c0+7) | 0.7 to 2.7 / 3.9 to 4.4 / -0.1 to 0.1 | -1.8 to 6.2 | -1.0 to 7.3 | -2.0 to 7.0 |

The figures are measured from where the bite clip starts; the run before it is not counted. The Giant's volume is smaller but sits about 4 above its origin and its skeleton is scaled up, so it reaches 6.2 ahead against the small one's 7.0, and its feet band is narrow (2 below to 7 above its origin).

#### Defence and counters

- Melee dodge (outer 5): one decision per hero swing, on the first tick the swing query is true, only when the defence hold is below 1, not in outer 10, not in mid-sequence except sequencer states 0, 1 and 5, hero within 8.0 and inside 60 degrees. The block roll never passes (block 0). The dodge passes when the second roll int[1, 100] is below the chance: Drackonack below 50 for every swing class (49 of 100); Giant below 85 for quick and normal swings (84 of 100) and below 90 for heavy swings (89 of 100). The dodge sets the hold to 30 and plays id 55; the Drackonack's dodge is a 89-tick hop of 19.8 units backward (mostly early), the Giant's a 39-tick slide of 9.2 units; both are unhittable for the whole dodge. Tor's power step is never dodged; Roberta's swat is a quick swing.
- Missile dodge (outer 6): on every tick (hold below 1, not in a hit reaction) on which a hero shot's 30-tick path meets the body: roll below 75 (74 of 100 per roll) gives outer 6 and hold 30; id 53 or 54 (both clip 10) for 33 ticks.
- No block, no guard: every swing that reaches the capsule hits (SPEC-0036 Hit detection step 4 never applies).
- Hit reaction: kind 0 (id 57), Drackonack 53 ticks, Giant 33 ticks; no knockback on the hero; the reaction moves the enemy backward (8.3 and 3.8 units). First hit on a non-agro enemy is doubled.
- Damage taken from the hero's sword (R-0146; High): both rows have defence 0 and no element or area rule beyond the Mote match (target type 1, matched by Mote kind 4), so a plain swing deals the sword's stat A (7 for the Squire's Sword, 40 for the Altadorian Sword), the finishing swing twice that and the chained repeat 0.75 times it (SPEC-0036, Damage). Drackonack 55 hit points: sword 105 kills it in 2 plain swings (or 1 on a first hit, 80); the Giant Drackonack, 300 hit points, in 7 swings from a first hit. The Park Shrine (pack 1398) Drackonacks (2 Drackonacks and 3 Giant Drackonacks) are the one exception: the pack script keeps them undamageable at every tick, so a sword hit computes its normal figure and plays the reaction but removes no hit points; they cannot be killed and no player action hurts them (SPEC-0043, 1398; SPEC-0038 Behavior 37). Every other placement, including Drackon Ridge (pack 714), takes the full damage.
- Counters. Slot 1 (trigger 6): eligible each tick of the reaction when its cooldown is below 1, d is inside its band (Drackonack 0 to 15, Giant 0 to 25) and the hero is within 15 degrees of dead ahead; one roll int[0, 100] below 30 (Drackonack) or 60 (Giant) per tick. For the Giant that is 60 of 101 a tick over 33 ticks, so a hit from inside 25 units is answered by the 50-damage charge unless slot 1 is on cooldown (60 to 120 ticks after its last use). The Drackonack answers 30 of 101 a tick over 53 ticks (essentially always) but its slot 1 cooldown is 240 to 420 ticks. Slot 0 (trigger 2, chance 50 or 60): eligible only while the enemy is in a dodge (outer 5 or 6) and the active hero's swing recover window is open (Tor's attack clips carry it; Roberta's never do), with the cooldown below 1, d below 10 and the hero within 15 degrees: one roll per tick; a success replaces the dodge with a charge. The slot-0 counter therefore only appears against Tor, in the first few ticks of a dodge, and is rare.
- Drackonack: also, every counter uses the stale charge distance of the last normal choice.

#### Hero actions against these enemies

| Hero action | What the Drackonack does | What the Giant does |
|---|---|---|
| Stands still outside the notice range | Wanders, patrols, guards or hides | same |
| Walks into the scaled notice range | Notice chance per 32-tick cycle 0.75 x chance(d) in the cone; two-stage wake and 96-tick alert | same |
| Tor quick or normal swing in front, within 8.0 | Dodges 49 of 100 (89-tick hop back 19.8 units) | Dodges 84 of 100 (39-tick slide back 9.2 units) |
| Tor heavy swing | 49 of 100 | 89 of 100 |
| Tor power step | Never dodged | Never dodged |
| Roberta's shots | A 74-in-100 dodge roll on every tick the path touches within 30 ticks (hold spent, not in a hit reaction) | same |
| A landed hit | Damage by SPEC-0036 (no defence); doubled when not in agro; reaction 53 ticks; slot 1 counter 30 of 101 a tick | Reaction 33 ticks; slot 1 counter 60 of 101 a tick |
| Hero guard (shield) | Blocks the bite when the hero faces it (dot at most -0.5) | same |
| Hero runs from a charge | The run goes straight to its drawn distance (5 to 15) and ends | same |
| Hero walks past a sprinting Drackonack | The approach is 26.5 u/s and the charge 30.4 (slot 0) or 24.3 u/s (slot 1); walking (13.5) and running (19.3) cannot outrun it | The Giant's rush is 13.8 u/s, slightly faster than the hero's walk |
| Hero hurt, knocked down or dead | No new choice; cooldowns stop; a running charge continues | same |
| Hero swap | Next tick every test uses the new hero | same |

#### Edge cases for implementers

- The charge distance is a draw of 5 to 15 units and the bite range is 5.0, so an attack from d > 20 never connects. A standing hero at d = 12 is bitten with probability 80 percent per charge (draw at least 7); at d = 17, where only the Giant's slot 1 can start (the Drackonack's bands end at 15), with probability 30 percent.
- The Giant's slot 1 is eligible out to 25 units (49 percent a tick), so a Giant that wakes 25 units from a standing hero usually spends its first charge on empty ground.
- A dodge or hit reaction aborts the sequencer with no end path: no recovery countdown, and the slot keeps the cooldown drawn at the choice.
- The Drackonack's strafe approach runs at 26.5 u/s and circles at 7.5 u/s; the lock rule (wall contact gives 120 ticks without circling) is the strafe rule of Round 0.
- Alarm groups in the Abandoned Mines hold 1 to 3 hidden Drackonacks each (group 3 holds Giants that are not hidden); waking one wakes the rest of its group within 46 ticks.
- A strike that leaves the hero at 0 hit points sends the enemy to the victory pose (id 73, 116 ticks), then the default-state step.

#### What a port most likely gets wrong

1. Treating the Drackonack bite as a normal swing. It is a run of 5 to 15 units at 24 to 30 u/s (Giant 11 to 14) followed by a 4-tick window; a hero who is more than 20 units away is never hit.
2. Steering the charge. The run keeps its heading from the choice tick and the bite hits only a hero who is still within 5.0.
3. The cooldowns. The Drackonack's slots wait 240 to 420 ticks each; the Giant's 30 to 120.
4. Dodge rates. The Giant dodges 84 to 89 percent of swings and the Drackonack 49 percent; the dodge animation carries it back 9 to 20 units.
5. The Giant's counter: 60 of 101 a tick on a hit makes a 50-damage charge almost certain when it is off cooldown.
6. Forgetting that hidden Drackonacks and Giants are hittable (cue word 1) and that the group wakes together.
7. Using the strafe machine for the Giant (it rushes) or the rush machine for the Drackonack (it strafes).
8. The backbiter: a facing hero halves the Drackonack's attack rolls, a hero looking away doubles the rate.
9. Playing the blocked-charge clip or the stun clips; kind-2 charges never enter them.

#### Timeline test vector

Drackonack, default 8, emerge distance 5, cue word 1, alarm group none; the hero stands still facing it, 3 units away from tick 0 (3 < 5 x 0.7 = 3.5).

| Tick | Event |
|---|---|
| 0 | Wake test passes: sub-state 1 |
| 1 | Emerge clip 1 requested (gate 85) |
| 86 | Gate passes: agro; 87 set-up (outer 4, inner 10, hold 0) |
| 88 | First choice: d = 3, slot 1 24 %, slot 0 11 % per tick (hero facing it); also inner 10 sees d below 4: inner 11, back step at 7.5 u/s |
| 88 + G | A slot chosen (G geometric, mean about 2): state 6; B requested; d at least 3 (the Drackonack may have backed off a little) |
| 89 + G | State 7: the hero within 5.0, so state 8 next tick |
| 90 + G | State 8: C requested (c0) |
| 94 + G | Hit, 7 damage (weapon 3 window c0 + 4 to c0 + 7) |
| 119 + G | C gate; 120 + G state 12 end path (c0 + 30): recovery int[15, 30], the used slot's cooldown int[240, 420] |
| about 135 to 150 + G | The other slot (cooldown 0) may start: slot 1 24 % a tick, slot 0 11 %: the second bite lands within about 160 ticks; both slots are then cooling for 240 to 420 ticks |
| 600 | A motionless hero has taken about 3 to 4 bites, 21 to 28 damage with no armour; the Drackonack strafes between them |

Giant, default 8, emerge distance 40, hero standing 25 units away facing it: wake at tick 0 (25 < 28); agro at 86; first choice at 88 with d about 25: slot 1 49 percent a tick (arc permitting). The charge (R 0.8, 0.184 per tick) runs 5 to 15 units (27 to 82 ticks) and stops short at d = 10 to 20: no bite (probability 0 of reaching 5.0 from 25), end path, recovery int[15, 30], cooldown int[60, 120]. The rush machine then enters its hold: if the hero is still more than 15 away the approach (id 21, 13.8 u/s) closes to 7 to 13 units, otherwise the Giant stands at its 10 to 15 units and turns to him; slot 1 again at 49 percent a tick from d of 25 down to 10 (bite reached with probability (20 - d) / 10) and 100 percent below 10, with slot 0 (24 percent, 25 damage) added inside 10. After arriving, the Giant starts a new bite about every 55 to 125 ticks (each slot repeats every 31 ticks of attack plus its 30 to 120 tick cooldown, and the two slots interleave): about 7 to 9 bites over 500 ticks on a motionless hero, 50 or 25 damage each, which is why the Giant is dangerous to stand in front of.

#### Open questions

1. The length of the bite window: the Drackonack's C clip has weapon 3 only on key 1 (seen on 4 ticks). Resolved by the Weapon reach table (window c0 + 4 to c0 + 7). Default if unresolved (rewrite choice): the bite hits a level hero from 4.2 behind to 7.0 ahead of the Drackonack (1.8 behind to 6.2 ahead for the Giant) during those 4 ticks.
2. Resolved (High; proactive (open question sweep, enemy details)): the "within 5.0" test of state 7 uses the horizontal distance. The shared hero-distance helper subtracts the two positions, sets the height difference to zero and only then measures, so a hero on a higher or lower level is measured as if level with the Drackonack.
3. The first charge distance at creation (before any normal choice): the creation draw reads the two row words just below slot 0's charge range (SPEC-0038 Edge cases, charge distance draws). On the Drackonack rows these are the all-ones word (a not-a-number float) and 0.0, so the drawn value depends on how the float draw treats that bound. Resolved (High; the draw is lo + (hi - lo) x U x 2^-32 with U the unsigned 32-bit random word, which with lo = -6.8e38 and hi = 0.0 gives -6.8e38 x (1 - U / 2^32), and the difference hi - lo = 6.8e38 is still inside the float unit's range): the console's float unit has no not-a-number value; an all-ones word is an ordinary, very large negative number (about -6.8e38) and the unit has no overflow to infinity: its largest magnitude is an ordinary value. The draw therefore returns a very large negative number (anywhere from -6.8e38 up to just below 0, so practically always below -1e30). Every comparison "distance run at least the charge distance" is then true on the first test, so a charge that starts before the first normal choice (a counter-attack at creation) ends at once, exactly like the zero-length counter charge in SPEC-0038. It matters only if a counter-attack starts before the first normal choice. A rewrite on ordinary floats uses a charge distance of 0.0 for that first draw, which gives the same result.
4. Resolved (movement pass): ids 29 and 30 share clip 27, id 29 mirrored; inner 8 (id 30) travels to the Drackonack's right and inner 9 (id 29) to its left, as the Thief (SPEC-0038 Behavior 51 item 7).
5. Resolved (High): the dodge hop of clip 8 (19.8 units) cannot leave the navmesh. Every region character, whatever clip it plays, is confined each tick by the mesh step: the border edges of its current triangle act as walls, and a character found off the mesh is put back at its last on-mesh position (SPEC-0040). A hop toward a mesh edge therefore stops short at the edge and slides along it, so the hop can be shorter than 19.8 units next to walls; this depends on the level mesh near each placement.
6. The tough-hide word of the Giant: no routine of the game reads it. Resolved (High): no effect.

### Rogue in the field (differences from Round 0)

The Rogue (row 153, monster type 72 variant 1) keeps every value of Round 0: hit points 80, strafe band 6 to 20, the three-hit unblockable slot 3, the steal charge of slot 2, the 53-tick hit reaction and the coin detour. In the field only the start differs. 16 placements are in play: default 0 on 4 (Farm Road 3 and one pack record, idle until hit or alarmed), default 5 on 6 (all in the Bandit Caves, wandering), default 7 on 3 (guards: the two in the Bandit Caves have sentry flag 0 and look around, the one in Western Brightvale has a nonzero flag and holds its placed facing), default 8 on 3 (Western Brightvale, Meridell Village, and one Coliseum record). Cut: 9 more. Field-specific facts:

- Notice (used from states 5, 6, 7 and 2): cone 0.92388, awareness 75, timer 30 (cycle 32 ticks), chance 75 at range 10 falling to 10 at range 60; a standing hero inside 7 is noticed whenever roll A passes (75 percent per cycle) and out to 42 with falling chance (36 percent per cycle at 30 units in the cone); a running hero out to 105. This is a much longer sense range than the Thief (21).
- Alert and search clips: id 18 (clip 32, 20 keys, gate 77), id 17 (clip 31, gate 69), id 16 (clip 30, 45 keys, gate 176). The stand-by clips: walk id 2 and patrol id 4 are clip 1 (12 keys, loops, 6.26 u/s), rest fidget id 3 and patrol fidget id 6 clip 18 (37 keys), guard look id 8 clip 19 (15 keys).
- Sounds and clip effects are those of Round 0 (SPEC-0063, block 372): the field Rogue walks, looks, notices and circles without a sound; its first sound is a swing, a roll or a cry.
- Hidden placements: the table has no hide clip (id 9) and no emerge clip (id 10), so the Rogue shows clip 0 while hidden and goes straight to agro on the tick after the wake test (Round 0, "Arena start and wake-up"); it is hidden from hits only when its cue word is 0 (one of the three hidden ones; the Coliseum and Meridell Village records have cue word 1 and emerge distance 40).
- The three field records with alarm groups are group 1 (Farm Road, default 0), group 3 (Western Brightvale, shared with two Thugs) and group 4 (Western Brightvale, shared with a Bandit).
- Socialize: flag 1, pair radius 20.
- Weapon reach: the same as Round 0 (SPEC-0063, Round 0 "Weapon reach"): slot 0 touches a level hero from 1.8 behind to 4.0 ahead at the tick, the steal swing 2.4 behind to 9.0 ahead, and the slot 3 three-hit sequence 4.4 behind to 8.6 ahead (the union of its three blows).
- Movement (movement pass; the Thief's table with these differences): wander and patrol 6.26 u/s (0.104 per tick, with a small side drift on the last key); approach 28 and charge 44 are clip 40 at 10.90 u/s (0.142 to 0.242 per tick inside the cycle); the named-target follow (id 11) is the same 10.90 clip; circles 29 and 30 as the Thief (6.47 and 6.58). The back-off id 32 is a one-shot clip of 12 keys (constant 0.417 per key): it moves 0.104 per tick backward for its first 48 ticks and then, held finished, 0.209 per tick (12.5 u/s) for as long as the back-off lasts (SPEC-0038 Behavior 51 item 15). The hit reaction 57 slides 2.84 back over 56 ticks; dodges as the Thief; corpse no travel.

### Coliseum rounds (Altador Coliseum, pack 1371)

Not covered by the Meridell arena spec. Round 1 loads region 1372 (a mixed brigand ring) and round 3 loads region 1374 (a Drackonack ring) (round numbers as in SPEC-0041, module 1371); the round is won when all six characters of the region are dead and lost when both heroes are dead. Each region holds six records on a ring of radius about 26.4 around the point (0, 7.2, 0), at bearings 0, 45, 90, 180, 225 and 270 degrees (counted from +X toward +Z; distances 25.8, 26.7, 26.3, 26.4, 26.2 and 26.5), each facing the centre. Every record has default 8, emerge distance 40.0 (28 for a standing hero, 70 for a running one), emerge selector 0, cue word 1 (hittable while hidden), alarm group none and no drop.

| Round | Ring, in bearing order | Notes |
|---|---|---|
| 1 | Bandit (0), Rogue (45), Thug (90), Bandit (180), Thug (225), Thief (270) | Emerge clips: Bandit, Thug and Thief 57 ticks; the Rogue none. Attack manager at starting gear: one attacker at a time, the rest wait in line (stand-off 20 for Bandits and Thugs, 10 for the Thief and Rogue) |
| 3 | Giant Drackonack (0), Drackonack (45), Drackonack (90), Giant Drackonack (180), Drackonack (225), Drackonack (270) | Emerge clip 85 ticks. Capacity 0 allows one attacker (weights 12 and 8); the others wait in line at stand-off 15 |

With no alarm group each enemy wakes by its own distance test; a hero standing within about 1.3 units of the centre of the ring (every record within 28 units) wakes all six on the same tick; standing farther off he wakes only the nearer ones, and a run (70 units) wakes them all from anywhere in the ring. A hit on any of them while hidden wakes it with doubled damage. Everything else is the single-kind guides above (the Thug's grab, the Bandit's blocks, the Thief's shot and coin detour, the Drackonack charges).

### Batch open questions

1. Which hero distance feeds the notice and wake tests when the hero is airborne. Resolved for the wake test and for the notice test (High): the horizontal distance (SPEC-0038 Behavior 40 worked example: a hero 30 units above and 6.99 horizontal units away still wakes the enemy; the notice check measures its band the same way, so with a clear sight line a hero 30 units above and 4 horizontal units away is inside a near edge of 5).
2. Resolved (High, raised D711; proactive (open close-out)): same as the Thief item above: a hidden cue-0 ambusher is not drawn.
3. The reach of a chat pair: Resolved (High): the test compares the separation of the two actors' current positions with the sum of their pair values (SPEC-0038 Behavior 10); the peer's home plays no part.
4. Resolved (High; proactive (disassembly confirmation); earlier wording withdrawn): one script does rewrite the default state of two default-0 common-enemy placements, in the opening. The only script command that changes a placed enemy's default state is SetAI_Behavior (SPEC-0030); it appears at 30 call sites in six distinct level scripts (the road-fight module that packs 678, 686 and 691 share, and the modules of packs 722, 934, 1392, 1393 and 1398). (a) Road-fight module: the opening road scene (SPEC-0042, pack 678, step 6 of the first trigger sequence) sets code 7 on entities 1 and 2, Sid the Vicious (Bandit) and Drub (Thief), whose placements carry default code 0, and then puts both in agro; the fight's end scene (SPEC-0042, fight-watch thread) sets both back to code 0 and gives them movement type 2. The first part runs in normal play, once (flag 124 gates it). Between the two, those enemies would return to guard (7) instead of idle if they lost the hero. (b) Pack 722 (entity 15, Calyn, a villager whose default is 6; codes 6 and 0) and pack 934, the Farm Road (entities 9, 42, 43 and 44: Claire, Claire, Luke and Peter, villagers whose default is 5; codes 0 and 5) touch only townsfolk. (c) Pack 1393 (a wave script) applies code 6 to its eight Minion Brutes and Warriors, whose default is already 6, so only the settings block is copied. (d) Pack 1398 sets its six Evil Harris (default 5) to code 0 and later back to 5; pack 1392 applies code 8 to Minion Grunts whose default is 8. No other script touches a default-0 common-enemy placement, so every other default-0 enemy stays idle until hit or alarmed.


## Skeleton Legion

Kinds: Dumb Skeleton (monster type 88, variant 0, row 226), Skeleton Fighter (type 88, variant 1, row 227; field variant, the arena copy is Round 3 of the arena-fighters spec), Skeleton Archer (type 87, variant 0, row 224) and Skeleton Wizard (type 87, variant 1, row 225). All four are class 17 (common enemy, think loop and agro machine of the common-enemy spec) and use one skeleton rig: the four character records carry the same 34 clips and differ only in which action id points at which clip. Three of the rows (224, 226, 227) are the reanimating rows: they do not stay dead. The Wizard is the one enemy that can raise a dead skeleton before its timer runs out. Act 3 is where the player meets them (Oubliette, Haunted Tombs, the Crypts, Dungeon Ruins, Old Mine, Ancient Castle Spires, Black Keep Dungeon, Werelupe Graveyard, Rathbone Family Crypts, Meridell Plains and the Coliseum skeleton round).

Confidence: High for the row values, the clip data, the tick counts of each phase and the placement counts; High for the reanimation steps, the Wizard's spell steps and the streaming consequences; Medium-High for the ordering of a few same-tick steps (plus or minus one tick, stated where it matters); High for weapon contact; High for the state-9 target of two Haunted Tombs records (the second follows itself; see Open questions, raised D751).

Sections below: shared rules of the legion (animation table, timings, field start states and wake rules, notice values, the alert sequence, alarm groups, breakable summons, dying and rising), then one build guide per kind. Rules that the common-enemy spec already states (think loop, pre-step, notice, setter, attack sequencer, counter choice, defence, take-hit hook, attack manager, kill memory, streaming) are used as written there; this section gives only the values and the combinations that are specific to the legion.

### Shared rules of the legion

#### Animation ids and clips (all four kinds)

The four tables hold 34 clips (numbers below are clip numbers of the character's own set; every clip has speed byte 2, 0.25 keys per tick at play rate 1.0, except clips 13 and 14 which have speed byte 1, 0.5 keys per tick). Ids not listed are absent from that table (a lookup miss starts clip 0, except the slot-phase ids and fidgets, which are skipped).

| Use (action id) | Dumb (88/0) | Fighter (88/1) | Archer (87/0) | Wizard (87/1) |
| --- | --- | --- | --- | --- |
| Idle base (0) | 0 | 0 | 5 | 5 |
| Agro idle pick (1) | 25 | 25 | 26 | 26 |
| Named-target walk (11); hide-pose id (81); id 5 | 2; 11; 16 | 2; 11; 16 | 6; 11; 16 | 6; 11; 16 |
| Wander walk (2), sentry walk home (2) | 2 | 2 | 6 | 6 |
| Patrol walk (4) | 2 | 2 | 6 | 6 |
| Wander rest fidget (3), sentry fidget (8) | 15 | 15 | 15 | 15 |
| Patrol pause fidget (6) | 16 | 19 | 16 | 16 |
| Sentry hold (7) | absent (clip 0) | absent (clip 0) | absent (clip 0) | absent (clip 0) |
| Hide pick (9) | 11 | 11 | 11 | 11 |
| Emerge (10), arrival (82) | 10 | 10 | 10 | 10 |
| Search while alerted (16) | 17 | 17 | 32 | 29 |
| Alert start (18) | 18 | 18 | 18 | 18 |
| Give-up (17) | 2 | 2 | absent | absent |
| Rush walk (21), rush back-off (23) | 24, 12 | 24, 12 | not used | not used |
| Rush hold (22) | 25 | 19 | not used | not used |
| Keep-distance walk (24), hold (25), back-off (26) | not used | not used | 24, 20, 12 | 24, 25, 12 |
| Strike (34) / second strike (39) / third (44) | 4 / 3 / not used | 4 / 3 / 21 | 9 / not used | 9 / 9 (never chosen) |
| Blocked (36, 41, 46) | 22, 22, not used | 22, 22, 22 | not used | not used |
| Melee dodge (55) | 27 | 27 | 33 | 27 |
| Missile dodge (53, 54) | 7, 8 | 7, 8 | 7, 8 | 7, 8 |
| Block (56), block flash (126) | 23, 28 | 23, 28 | 23, none | 23, 28 |
| Hit reaction kind 0 (57) | 1 | 1 | 1 | 1 |
| Death (58) | 13 | 13 | 13 | 13 |
| Rise (85) | 14 | 14 | 14 | 14 |
| Victory pose (73) | 19 | 20 | 20 | 20 |
| Map-search attack (137) | absent | absent | absent | 9 |
| Idle fidgets (115, 116, 117, 118, 119) | 16, 19, 20, 15, 17 | 19, 20, 16, 15, 17 | 19, 15, 20, 32, 16 | 15, 19, 16, 32, 20 |

Clip data (keys, loop, ticks to the 0.99 progress gate at play rate 1.0, root travel over the whole clip in units along the facing; z is forward):

| Clip | Keys, loop | Gate (ticks) | Root travel / events |
| --- | --- | --- | --- |
| 0 | 22, loop | 87 per cycle | none |
| 1 (hit reaction) | 17, one-shot | 65 | -5.72 (pushed back) |
| 2 (walk/give-up) | 17, loop | 67 per cycle | +3.52 per cycle (3.11 units per second) |
| 3 (strike B of slot 1) | 17, one-shot | 65 | +5.49; weapon 1 on keys 7 and 8 |
| 4 (strike B of slot 0) | 14, one-shot | 53 | +3.53; weapon 1 on keys 9 to 12 |
| 5 (Archer and Wizard idle) | 18, loop | 71 per cycle | none |
| 6 (Archer and Wizard walk) | 10, loop | 39 per cycle | +3.95 per cycle (5.92 units per second) |
| 7, 8 (missile dodge right, left) | 13 and 15, one-shot | 49 and 57 | +6.07 and -6.08 sideways |
| 9 (Archer and Wizard cast) | 15, one-shot | 57 at rate 1.0 | none; release bit 0x20 on key 10 |
| 10 (emerge, arrival) | 46, one-shot | 180 | none |
| 11 (hide pick) | 1, loop | 3 | none |
| 12 (back-off) | 10, loop | 39 per cycle | -11.64 per cycle (-17.45 per second) |
| 13 (death) | 56, speed byte 1, one-shot | 110 | -0.82 (back) and 0.16 to the side (-x) over 112 ticks, at most 0.05 per tick; frame-stored root (mode 0); last key 0 |
| 14 (rise) | 39, speed byte 1, one-shot | 77 | +0.82 |
| 15 (fidget) | 22, one-shot | 85 | none |
| 16 (patrol pause) | 19, one-shot | 73 | -1.17 |
| 17, 32 (search) | 71, one-shot | 280 | none |
| 18 (alert) | 32, one-shot | 124 | none |
| 19 | 32, one-shot | 124 | none |
| 20 | 36, one-shot | 140 | none |
| 21 (slot 2 lunge, Fighter) | 14, one-shot | 53 at rate 1.0 | +9.62; weapon 1 on keys 5 to 13 |
| 22 (blocked) | 15, one-shot | 57 | -11.07 |
| 23 (block) | 16, loop | 63 per cycle | none |
| 24 (walk forward) | 11, loop | 43 per cycle | +11.0 per cycle (15.01 units per second, 0.2501 per tick) |
| 25 (Dumb hold, Wizard hold; Dumb and Fighter agro idle) | 22, loop | 87 per cycle | none |
| 26 (Archer and Wizard agro idle) | 22, loop | 87 per cycle | none |
| 27 (melee dodge, Dumb, Fighter, Wizard) | 17, one-shot | 65 | none |
| 28 (block flash) | 6, one-shot | 21 | -1.67 |
| 29 (Wizard search) | 37, one-shot | 144 | +0.55 |
| 33 (Archer melee dodge) | 22, one-shot | 85 | none |

The gate is the first tick after the request tick in which the clip's progress reaches 0.99 (common-enemy spec, Behavior 13). Hit windows for the melee strikes and the release bit of clip 9 are given in the kind sections.

#### Sounds, clip effects and the look of the shots

All four kinds use block 361 (High). Each cue plays once when its id becomes current; none of them is a kept-alive loop, so a skeleton that keeps walking is silent after the first step cue.

| Moment | Id | Dumb | Fighter | Archer | Wizard |
| --- | --- | --- | --- | --- | --- |
| Wander and patrol walk | 2, 4 | 0 | 21 | 0 | 0 |
| Rest and sentry fidget | 3, 8 | 17 | 17, 19 | 19 | 19 |
| Patrol pause fidget | 6 | 0 | 16 | 17 | 17 |
| Emerge, rise | 10, 85 | 1 | 1 | 1 | 1 |
| Search | 16 | 4 | 4 | 4 | 4 |
| Alert | 18 | 6 | 5 | 6 | 6 |
| Forward gait | 21 (rush), 24 (keep distance) | 17 | 21 | 19 | 19 |
| Hold | 22 (rush), 25 (keep distance) | 20 | 16 | 2 | 2 |
| Back-off | 23 (rush), 26 (keep distance) | 19 | 21 | 19 | 18 |
| Strike or cast, slot 0 | 34 | 7 | 7 | 14 | 13 |
| Slot 1 | 39 | 8 | 10 | not used | never chosen |
| Slot 2 lunge | 44 | not used | 9 | not used | not used |
| Own strike blocked | 36 and 41 | 18 | 10 | not used | not used |
| Raising spell | 137 | not used | not used | not used | 13 |
| Dodges | 53 and 54, 55 | never | never | 17 | 17, 18 |
| Block, block hit | 56, 126 | 18, 10 | 10, 11 | never | never |
| Hurt, dies | 57, 58 | 11, 12 | 11, 12 | 11, 12 | 11, 12 |
| Victory pose | 73 | 2 | 2 | 2 | 2 |

The hide pose 9 is silent. Clip effects: on the Dumb Skeleton, the Fighter and the Wizard the emerge 10 (and the arrival 82) runs effect 939 three times, on the ground at attachment points 0, 1 and 2, for the whole clip, and the death 58 starts effect 938 on the ground at 0.20 of the clip. The Archer's table names no clip effect at all. The rise 85 has none on any kind, and no strike has a swing trail or a shake.

Shots: the Archer's arrow and the Wizard's bolt have visual kind 10, for which the pool itself supplies the look: no model part, flight effect 410, and effect 412 when the shot ends on the ground or the world; a hit on the hero shows no hit effect of the shot. The raising spell has no model part either: flight effect 2120, and effect 412 on contact and on the world. All three trail the flight ribbon of every enemy shot, up to 16 units long behind the arrow (speed 2.0) and 8 behind the bolt and the spell (speed 1.0).

#### Field placements and start states

Records are counted over the shipped, reachable placements (the unreached test block excluded). Default-state word 5 = wander, 6 = patrol, 7 = sentry, 8 = hide and emerge, 9 = approach a named target.

| Kind | State 5 | State 6 | State 7 | State 8 | State 9 | Total | Summon-reserved (included) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Dumb Skeleton | 26 | 1 | 1 | 56 | 2 | 86 | 6 (Haunted Tombs breakables) |
| Skeleton Fighter | 4 | 2 | 1 | 29 | 0 | 36 | 2 (Haunted Tombs breakables) |
| Skeleton Archer | 16 | 1 | 11 | 20 | 0 | 48 | 0 |
| Skeleton Wizard | 4 | 0 | 6 | 4 | 0 | 14 | 0 |

Main places. Dumb: Oubliette 23 (20 wanderers, 3 hidden), Haunted Tombs 15, Meridell Plains 9 (three groups of three, hidden), Werelupe Graveyard 9 (hidden), Black Keep Dungeon 6, Old Mine 6, Crypt of the Exiled 6, Rathbone Family Crypts 5, Dungeon Ruins 4, Brightvale Outskirts 3. Fighter: Crypt of the Fallen 10 (all hidden), Old Mine 6, Dungeon Ruins 5, Haunted Tombs 5, Crypt of the Exiled 4, Rathbone Family Crypts 2, Coliseum 2, Ancient Castle Spires 1, Meridell arena 1. Archer: Crypt of the Exiled 10, Dungeon Ruins 9, Oubliette 8, Ancient Castle Spires 6 (all wanderers over a 1000-unit square), Black Keep Dungeon 5, pack 685 3 (sentries), Old Mine 3, Coliseum 2, Rathbone Family Crypts 2. Wizard: Old Mine 3, Ancient Castle Spires 3, Haunted Tombs 2, Crypt of the Exiled 2, Black Keep Dungeon 1, Dungeon Ruins 1, Coliseum 2.

Coliseum skeleton round: six records (two Archers, two Wizards, two Fighters), all default state 8, emerge distance 40.0, hittable while hidden (cue word 1), no alarm group. They start exactly like the arena Fighter of the arena-fighters spec.

How a record reads its words (spawn record offsets; confidence High):

| Default state | Words read | Behaviour |
| --- | --- | --- |
| 5 wander | +0xBC side of the wander square (float), +0xC0 and +0xC4 rest range in ticks (integers, either order), +0xC8 rest chance in percent | Per tick the rest timer counts down while positive. With no goal a goal is chosen: when +0xBC is below 0.1, the centroid of a random triangle of the enemy's navmesh; otherwise home plus (u, 0, v) with u and v each an integer from 0 to trunc(+0xBC) - 1 minus +0xBC / 2, accepted when it lies on the navmesh and otherwise moved half the way toward the enemy (up to 10 times, then home). While the rest timer is below 1 the enemy walks to the goal with the wander gait (action id 2) and tests arrival (horizontal distance below 0.5, or blocked with the stuck counter at 120, or no route). On arrival the goal is dropped and a roll int[1, 100] below +0xC8 starts a rest of int[+0xC0, +0xC4] ticks (idle, with the rest fidget id 3 whenever a second draw of the same range has run out). +0xC8 = 0 means the enemy never rests: 23 of 26 Dumb wanderers, 2 of 4 Fighters and 10 of 16 Archers keep walking from goal to goal |
| 6 patrol | +0xB8 path index of the area (valid from 0 up to the area's path count), +0xBC (0 = loop the path, nonzero = reverse at the ends), +0xC4 and +0xC8 pause range at each point, +0xCC mid-walk pause chance, +0xD0 and +0xD4 its range (0 on all shipped records, so a mid-walk pause lasts 0 ticks) | Walks the path points in order with the patrol gait (id 4, arrival 0.5 horizontal); at each point pauses int[+0xC4, +0xC8] ticks with the pause fidget (id 6). Shipped: Dumb path 0 with a pause of 120 to 300, Fighter path 5 (pause 20 to 120, mid-walk chance 20 %) and path 1 (no pause), Archer path 4 (no pause) |
| 7 sentry | +0xC4 | More than 0.5 from home: walks home with the wander gait. At home with +0xC4 = 0: stands, plays the sentry fidget (id 8, clip 15) each time a timer of int[60, 600] ticks has run out (the timer is 0 at creation, so a fresh sentry looks first); hold id 7 is absent from the tables, so the base idle of clip 0 plays. With +0xC4 nonzero (3 Archers, 1 Fighter: value 1 or -1): turns to the record's facing and holds. A released sentry is bound again at its disc position |
| 8 hide | +0xC0 emerge distance, +0xC4 cue word, +0xC8 selector (0 on every skeleton record: ids 9 and 10) | Stands at home playing the hide pick (id 9, clip 11). The first think tick on which the hero's horizontal distance is below +0xC0 times F1 sets sub-state 1; the next tick requests the emerge (id 10, clip 10, 180 ticks) and sets sub-state 2; the tick the gate passes the enemy enters agro (setter 19). F1 by hero action state: 0.7 idle, 0.75 slow walk, 1.5 walk, 1.75 run, 0.5 in states 21, 22 and 41, 0.3 in state 23, 1.0 otherwise. Cue word 0: hidden kind (not hittable, not targetable and not an auto-target while the hide clip is current; the emerge makes it visible). Cue word 1: hittable while hidden; a hit skips the emerge, doubles the damage and enters agro |
| 9 approach | +0xBC target character id (integer), +0xC0 stop distance, +0xC4 | Walks toward the character with that id until the horizontal distance is below +0xC0, then (+0xC4 = 0) stands in the idle pick. A missing target runs the wander routine. Only two Dumb Skeletons use it (Haunted Tombs, target id 10, stop distances 5.0 and 10.0) |

Emerge distances per kind (state 8): Dumb 1.0 (1), 4.0 (5), 5.0 (10), 6.0 (13), 10.0 (5), 15.0 (8), 20.0 (14) with cue word 1 on 19 and 0 on 37; Fighter 0.0 (3), 4.0 (11), 6.0 (3), 10.0 (2), 15.0 (4), 18.0 (1), 20.0 (2), 40.0 (3) with cue word 1 on 6; Archer 4.0 (2), 5.0 (1), 7.0 (2), 10.0 (9), 12.0 (1), 16.0 (1), 20.0 (2), 40.0 (2) with cue word 1 on 3; Wizard 10.0 (2) and 40.0 (2) with cue word 1 on 2. A distance of 0 never passes the emerge test (the test is strict and the product is 0): the three Fighters with distance 0 (one in Old Mine with no alarm group, two in the Crypt of the Exiled in alarm groups 3 and 6) wake only through their alarm group or a script, and with cue word 0 they cannot be hit while they hide.

Losing the hero. Every way out of agro that does not end in a death ends in the default case of the setter (setter 0): the leash (no route to the hero for 181 consecutive ticks while the walk waypoint is at least 15.0 from the hero), the lost-sight search giving up (counter above 120), the search timer of state 2 running out, and the victory pose after the hero dies. The setter leaves class state 0 (these rows show in their default state), and the pre-step of the next tick runs the setter with the record's default-state word. The enemy then wanders, patrols, returns to its sentry post, or walks home and hides again in state 8 (the same emerge distance and cue word as before). The enemy keeps no memory of the lost fight.

#### Notice values (states 3, 5, 6, 7 and 9)

Notice is evaluated once per awareness cycle (the countdown is 0 for exactly one tick; cycle length = awareness timer + 2 ticks). Roll A is int[1, 100] at most the awareness value; then the band, the sight line and roll B as in Behavior 3 of the common-enemy spec.

| Item | Dumb | Fighter | Archer | Wizard |
| --- | --- | --- | --- | --- |
| Awareness (roll A passes when at most) | 65 | 80 | 65 | 100 (always) |
| Cycle length | 32 ticks | 32 | 52 | 52 |
| Sense band (near / far, times F1) | 3 / 5 | 3 / 5 | 10 / 120 | 10 / 120 |
| Chance at the near edge / far edge | 50 / 1 | 75 / 1 | 50 / 100 | 50 / 100 |
| View cone (cosine; chance halved outside) | 0.9239 | 0.9239 | 0.0 | 0.0 |
| Always sees through obstacles | no | no | no | no |
| Search countdown after a notice | int[60, 119] | same | same | int[60, 179] |

Inside the near edge the check passes at once after roll A. Between the edges the chance falls (Dumb, Fighter) or rises (Archer, Wizard) linearly with distance, computed over the unscaled band (so for a hero whose F1 is below 1 the chance just outside the near edge can exceed the near-edge value: a Dumb Skeleton gives 62 % at 2.5 units against a standing hero). Example: Dumb with a standing hero (F1 0.7) is noticed (after roll A) for certain at 2.1 units or nearer, then with a chance that falls from 72 % at 2.1 to 38 % at its far edge 3.5; with a walking hero (F1 1.5) for certain at 4.5 or nearer, then 13 % falling to 1 % at 5.0 (the chance is negative beyond 5.0, so it never passes there) out to the far edge 7.5; with a running hero (1.75) for certain inside 5.25 and never beyond it (the chance there is already negative). An Archer notices a standing hero inside 7 units for certain (after roll A), and out to 84 units with a chance of about 49 % at 7 units rising to about 84 % at 84 units (the interpolation runs over the unscaled 10-to-120 band); a running hero is noticed out to 210 units, and beyond 120 units the chance is above 100 %. Sight blocked: the band is multiplied by F2 instead of F1 (0.25 slow walk, 0.75 walk, 0.9 run, 0.3 in states 21 and 41, 0.0 standing and in states 22 and 23, otherwise 0.5), so a standing hero behind a wall is never noticed. Taking a hit sends the skeleton to agro at once (the first hit is doubled).

#### Alert sequence (every notice or alarm in the field)

1. Notice from state 3, 5, 6, 7 or 9, or an alarm-group check of a member in state 0, 3, 5, 6, 7 or 14: the setter for state 2 draws the search countdown, stores the hero's position as the last-seen point, and the state-2 handler runs on the same tick with a second notice test (fresh rolls). A hidden member (state 8) instead starts its emerge (sub-state 2): 180 ticks, then agro.
2. State 2, each tick: face the last-seen point; if neither the alert clip nor the give-up clip is current, play the search clip (id 16; Dumb and Fighter clip 17, Archer clip 32, Wizard clip 29), and use the idle pick when id 16 is absent; run the notice test; when it fails and the alert clip (id 18, clip 18) is not current, the search countdown goes down by 1 (60 to 119 ticks; the Wizard 60 to 179).
3. When the notice test passes, or the alarm check requested clip 18 directly: play id 18 (32 keys, 124 ticks to the gate; the skeleton stands still and keeps turning toward the last-seen point) and, when the gate passes, enter agro (setter 19). The notice result no longer matters once clip 18 is current.
4. When the countdown reaches 0 with the test failing: Dumb and Fighter play id 17 (clip 2, a looping walk clip; 67 ticks to the gate) and then run the setter with 0 (back to the default state). Archer and Wizard have no id 17 and leave at once.
5. A hit at any point of the sequence: the take-hit hook enters agro immediately, the first hit's damage is doubled, and the skeleton starts its hit reaction.

So a field skeleton that notices the hero starts fighting 124 ticks (about 2 seconds) after its first passing test or alarm check, and the whole sequence is interrupted by any hit.

#### Alarm groups

A record with alarm group byte not 255 broadcasts to its group when it enters agro (setter 19, including after a rise and after a Wizard cast). Every 16 to 46 ticks each member checks for a new broadcast: members in states 0, 3, 5, 6, 7, 14 enter state 2 and play id 18 (124 ticks, then agro); a member in state 8 plays the emerge clip (180 ticks) and enters agro (cue word 0 also starts the ambush sound sting; no camera is started). Groups of the legion: Haunted Tombs 0, 1, 2, 3, 8, 10 (groups of 2, 3, 2, 2, 2 and 1 records; groups 2, 3 and 10 are breakable summons), Crypt of the Exiled 1 (4 Archers), 2 (3 Dumb, 1 Wizard), 3 (2 Fighters), 4 (4 Archers, 1 Wizard), 6 (1 Archer, 2 Fighters; two of them sentries), Crypt of the Fallen 1 (3 Fighters), Oubliette 3 (3 Archers), Meridell Plains 5 (three Dumb in each of three regions), Werelupe Graveyard 1 (3 Dumb), Rathbone Family Crypts 3 (2 Fighters), Black Keep Dungeon 15 (2 Dumb, 2 Archers) and 20 (2 Dumb, 2 Archers, 1 Wizard). A group of one is inert. Waking a group is the usual way a crowd arrives together: one hit on one member wakes the whole group.

#### Breakable summons (Haunted Tombs)

Six Dumb Skeleton records and two Skeleton Fighter records of Haunted Tombs have the summon byte set and no position. Six breakable objects of that area carry the spawn key of the Dumb Skeleton (1950) and two carry the key of the Skeleton Fighter (1941). Breaking one makes a world-level spawn by key at the break point: the first unbound reserved record with that key is bound there, in agro, with the arrival flag (animation 82 is requested once; the agro think tick replaces it with the first idle or gait request, so it shows for at most a tick). The request does nothing when the embedded block already has 6 active characters (corpses included) or no reserved record with the key is free. The reserved records carry drop ordinals 31 to 38. A summoned corpse that is later released by streaming is not bound again by streaming (summon byte); a new break can bind it again.

#### Dying, rising and streaming (rows 224, 226, 227)

Death (High). The killing hit runs the death hook: HP 0, class state 16, the reanimation countdown drawn once as int[min, max] ticks (Dumb 8000 to 12000, Archer 3600 to 18000, Fighter 12000 to 18000; the death-disappear timer 240 or 320 never runs), payout of the drop (below), status timers cleared. The skeleton keeps its body and plays the death clip (id 58, clip 13, 110 ticks to the gate; it holds the last key). It is not a hit candidate, is dead for scripts and for the streaming dead test while the countdown is above 0, cannot be hurt or pushed by the hero, and takes no part in the attack manager (leaving agro releases its entry on the next frame).

Countdown (High). Each tick that the think loop is stepped (the enemy's zone active, world not frozen) a countdown of 0 or more plays the death clip and goes down by 1. A countdown that has reached -1 starts the rise.

Rise (High). Each tick: if the rise clip (id 85, clip 14, 39 keys, 77 ticks) is not current, it is requested only when the clear-area test passes (the hero's horizontal distance is at least 5.0 and no other character of the shared pool is within 5.0 horizontally; the skeleton itself is skipped); otherwise the death clip is requested again and nothing else happens. While the rise plays the skeleton is still class state 16 and cannot be hit. When the rise has passed its gate (77 ticks), HP is set to its maximum and the setter for agro runs (alarm broadcast to its group, outer sub-state 0, all cooldowns 0, attack manager entry): the skeleton stands up where it fell, already fighting, without a notice test or an alert clip. The countdown stays at -1, so a second death draws a new countdown and pays the drop again.

Wizard raising (High for the steps). A Skeleton Wizard's spell sets the countdown of its target to -1. A skeleton whose countdown is still running therefore skips the rest of it, and rises 1 tick after contact if the clear-area test passes (77 more ticks for the rise itself). A living target is unaffected (its countdown is already -1).

Drops (High). Each death, the first one and every later one after a rise, pays out the record's drop ordinal (SPEC-0021 groups and fixed items) and splits any carried Neopoints. Counts over the reachable placements (drop ordinal -1, or a placement with no item, no group and no fixed count, pays nothing): nothing on Dumb 30 of 86, Fighter 11 of 36, Archer 28 of 48, Wizard 10 of 14. Dumb: drop group 2 on 27, item 150 on 10, 50 coins on 9, group 0 on 5, item 146 on 2, item 170 on 1, 20 coins on 1, 150 coins on 1. Fighter: group 0 on 6, group 2 on 5, 17 coins on 4, 25 coins on 2, 10, 19, 20, 50 and 72 coins on 1 each, items 146, 150 and 172 on 1 each. Archer: group 2 on 11, group 0 on 2, 20 coins on 2, item 150 on 2, 100 coins on 1, items 49 and 148 on 1 each. Wizard: group 0 on 2, items 69 and 166 on 1 each. A skeleton that is killed repeatedly pays repeatedly.

Streaming and cap (High). A corpse stays bound to its object slot and counts as active in its block's cap (6, or 12 in the two packs that raise it) for as long as it lies there: its death-disappear countdown never runs, so it is not released for being dead. It is released only when the hero is more than 280 units away (or the cell flag is clear), or when a nearer record swaps it out as the farthest bound character (the swap condition of the streaming rule). A released skeleton writes its current position and facing back to its record (a sentry still in mode 7 keeps its disc position) and is eligible again at once, because the reanimating rows ignore the kill bit: when the hero comes back within 280 units it is bound fresh from its row, full HP, in its default state, at that position. So the commonest way a player sees a skeleton "come back" is to leave the area and return. Entering another world and coming back restarts every skeleton from its disc point.

Interactions to keep (High): a pile of corpses can fill the six slots of a block and keep further records from being bound until the hero moves away; a lying skeleton does not block movement of the hero at all: the reanimation state clears its collidable flag on every tick of the countdown and of the clear-area wait, so the hero walks through it; the body is solid again only while the rise clip plays (Resolved D711, High, SPEC-0038 Behavior 35); the kill bit of a corpse is set every tick and ignored by the bind.

### Dumb Skeleton

The rush skeleton. It is the Skeleton Fighter's smaller sibling (same two swing clips, same rush movement, no lunge) and the most numerous undead in the game. Confidence: High for the row, clips and tick counts; High for the weapon geometry (posed frames of an idle, level hero).

#### Identity and tunables

| Item | Value |
| --- | --- |
| Character record, monster row | name "Dumb Skeleton", type 88, variant 0, row 226 (resource 530) |
| Class, approach | 17 (common enemy), approach 1 (rush) |
| Hit points, radius, height, weight | 50, 2.0, 3.5, 5.5 |
| Difficulty (attack-manager weight), alignment, hostile, display in default | 5, 0, 1, 1 |
| Reanimation | flag set; countdown int[8000, 12000] ticks; death-disappear timer 240 never runs |
| Damage reduction, anger, can fly, map search, distance hide | 0, 0, 0, 0, 0 |
| Rush band | 3.5 to 5.0; desired distance 3.5 + 1.5 f with f = int[20, 80] / 100 (3.8 to 4.7), redrawn after every normal attack choice; back-off aims at the point hero minus direction x 7.0 |
| Recovery after an attack | int[15, 30] ticks |
| Search countdown on a notice | int[60, 119] |
| Melee defence | block chance quick / normal / heavy swing 40 / 25 / 10; dodge 0 / 0 / 0 (never dodges); defence timer after a defence int[45, 90]; Blocking Angle 0.707 |
| Missile defence | defend time 60 ticks; dodge 0; block 20 (19 of 100 rolls pass); only Roberta's shots trigger it |
| Weapon volumes (radius x length) | weapon 1: 2.0 x 2.0 (the only one its clips use); weapon 3: 3.0 x 3.0 (unused) |
| Stand-off radius (wait in line) | 12.0 |
| Notice | awareness 65, timer 30, cone 0.9239, band 3 to 5, chance 50 to 1 (shared table above) |

Attack slots (slots 2 and 3 unused). Ids A to E are 33 + 5k to 37 + 5k; "none" means the table has no clip and the phase is skipped in the same tick.

| Slot | Band (strict) | Chance (roll below) | Arc | Melee range | Cooldown draw | Speed words (wind-up / strike / recovery) | Damage | Knockback | Counter code / chance | Clips by phase |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 < d < 10 | 60 (59 of 100) | 0.9239 | 7.0 | int[30, 240] | 1.0 / 1.0 / 1.0 | 30 | 0 | 3 (after its own block) / 25 | A none, B 34 = clip 4 (14 keys), C none, D 36 = clip 22, E none |
| 1 | 0 < d < 10 | 40 (39 of 100) | 0.707 | 7.0 | int[60, 120] | 1.0 / 1.0 / 1.0 | 40 | 0 | none | A none, B 39 = clip 3 (17 keys), C none, D 41 = clip 22, E none |

Flags, status and steal fields are all clear. Only weapon 1 is ever active, because both strike clips carry bit 0x1 only.

#### Start and wake

The 86 shipped placements start in default state 5 (26), 6 (1), 7 (1), 8 (56, 6 of them summon-reserved) and 9 (2). Start behaviour, notice values, the alert sequence, alarm groups and the way back to the default state are in the shared rules above. Kind-specific numbers:

- Wanderers (state 5, 26 records): the Oubliette crowd (20 records) walks a 50-unit square around home with the wander gait (clip 2, 3.11 units per second) and never rests; two in Black Keep Dungeon (20-unit square) and one in the Old Mine (32) never rest either. The other three rest: Haunted Tombs (10-unit square, 120 to 300 ticks, 25 %), Old Mine (32, 60 to 240, 50 %) and Brightvale Outskirts (50, 60 to 240, 40 %). All notice only within 5 units of the hero (see the notice table).
- Hidden (state 8): emerge distances 1.0 to 20.0; 37 records have cue word 0 (hidden kind: not hittable and not targeted while the hide clip plays), 19 have cue word 1 (hittable while hidden: Haunted Tombs, Meridell Plains and others). The hide clip is a single key, so a hidden skeleton is a standing pose.
- Meridell Plains: three regions each hold a group of three hidden skeletons (emerge distance 5.0, cue word 1, alarm group 5): the first one to be hit or to emerge wakes the other two within 46 ticks, each at its next group check (they emerge, 180 ticks).
- Haunted Tombs: 6 reserved records are bound by breakables (shared rules); 2 records use state 9 (see Open questions).
- Return home after a lost fight: a hidden record walks home with the rush gait and hides again.

#### Per-tick order (agro)

As in the arena Skeleton Fighter guide: pre-step (pause test, awareness, alert flag, retarget, alarm check, map search flag (row flag 0, never), class switch); then the agro machine (recovery countdown; melee and missile defence; lost-sight test; normal attack choice; counter choice; distance-hide gate, never fires; outer sub-state switch; route flag and leash); then the class handler (defence hold down by one, hold animation or pursuit step), the animation pass and the motion pass.

#### State table

| State | Condition | Action id -> clip | Keys / speed | Gate ticks | Exits |
| --- | --- | --- | --- | --- | --- |
| 5 wander / 6 patrol / 7 sentry | default state of the record | 2 -> clip 2 (gait), 0 -> clip 0 (idle), 3 -> clip 15, 6 -> clip 16, 8 -> clip 15 | see shared table | see shared table | notice -> state 2 |
| 8 hide | hero not near | 9 -> clip 11 | 1 key, loop | none | hero inside emerge distance x F1 -> sub 1 |
| 8 sub 1 / sub 2 | next tick, then wait | 10 -> clip 10 | 46 keys | 180 | agro (setter 19) |
| 2 alerted search | notice or alarm | 16 -> clip 17, then 18 -> clip 18, give-up 17 -> clip 2 | 71 / 32 / 17 keys | 280 / 124 / 67 | 18 gate -> agro; timer out -> default |
| Agro outer 1 inner 1 (hold) | d between 3.5 and 5.0 | 22 -> clip 25 | 22 keys, loop | none | d < 3.5 inner 2; d > 5.0 inner 0 |
| inner 0 (approach) | d above desired | 21 -> clip 24 | 11 keys loop | none | d < desired inner 1 |
| inner 2 (back off) | d < 3.5 | 23 -> clip 12 | 10 keys loop, -0.2909 per tick | none | d > desired inner 1 |
| Outer 2, slot 0 | chosen | A skipped; B 34 -> clip 4; D 36 -> clip 22; E skipped | 14 keys | 53 | end path at +54 |
| Outer 2, slot 1 | chosen | B 39 -> clip 3; D 41 -> clip 22 | 17 keys | 65 | end path at +66 |
| Outer 2 state 4 | own strike blocked | D -> clip 22 | 15 keys | 57 | state 5, end path |
| Outer 5 / 7 | hero swing edge | 55 -> clip 27 (never) / 56 -> clip 23, 126 -> clip 28 | 17 / 16 / 6 keys | 65 / 63 per cycle / 21 | defence exit |
| Outer 6 / 8 | Roberta shot | 53 or 54 (never) / 56 | | | defence exit |
| Outer 10 kind 0 | any damaging hit | 57 -> clip 1 | 17 keys, -5.68 push-back | 65 | outer 0 |
| Class 10 | its strike leaves the hero at 0 HP | 73 -> clip 19 | 32 keys | 124 | setter 0, default state |
| Class 16 | killed | 58 -> clip 13 | 56 keys, 0.5 per tick | 110, holds | countdown, then rise 85 -> clip 14 (77), then agro |
| Breakable arrival | spawned by key | 82 -> clip 10 requested once, replaced by the first agro request | 46 keys | not waited for | agro |

#### Attack chooser

Runs each agro tick in outer 1 (3, 4 or 11) while the recovery countdown is below 1 and the hero is attackable (the hero's hurt, knockback and busy states pause the choice and the cooldown countdown). Slots are tested 1 then 0. A slot passes when its cooldown is below 1, 0 < d < 10, the facing cosine exceeds the arc (slot 1: 0.707, about 45 degrees; slot 0: 0.9239, about 22.5 degrees), and a roll int[1, 100] is below the chance. Per eligible tick: slot 1 39 %, then slot 0 59 % of the rest, so a choice has probability 1 - 0.61 x 0.41 = 75 % when both are off cooldown; 39 % when only slot 1 is, 59 % when only slot 0 is. On a choice the cooldown is drawn, the sequencer starts in state 0 and the desired distance is redrawn. The end path draws the cooldown a second time, so each cooldown is counted from the end of its swing; slot 0 stays off for 30 to 240 ticks, slot 1 for 60 to 120. Counter choice: slot 0 triggers after this skeleton's own block while the hero's swing is in its recovery window (Tor only), roll int[0, 100] below 25; the slot must be off cooldown, in band and in arc.

Sequencer: for d above the melee range 7.0 the sequencer first walks at the rush speed toward the hero (state 0, gait 0) until d is at most 7.0 (about 12 ticks from d = 10), then starts the strike clip. There is no wind-up, follow-through or recovery clip.

#### Movement

Rush archetype exactly as the arena Fighter: hold 3.5 to 5.0 from the hero, walk at 0.2501 units per tick (clip 24), back off at 0.2909 per tick, never faster. Field walking skeletons (states 5, 6, 7) move at 3.11 units per second only.

Movement table (row 226 Dumb Skeleton and row 227 Skeleton Fighter, the same clips; ground; radius 2.0; ground turn 1.0; rush band 3.5 to 5.0, desired 3.8 to 4.7):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home, wait in line, follow, confused (69, Dumb only) | root | 2, 4, 11 or 69 (17); 0.001 to 0.102 per tick inside the cycle | 0.0518 | 3.11 | steer | arrival 0.5, notice |
| Approach (inner 0), sequencer state 0 | root | 21 (11) | 0.250 | 15.01 | steer | d below desired |
| Hold (inner 1) | none | 22 | 0 | 0 | aim 1.0 | d below 3.5 or above 5.0 |
| Back off (inner 2), below 3.5 | root, facing away from the point steered to | 23 (10) | 0.291 backward | 17.45 | steer, back gait | d above desired |
| Strike clips | root | slots 0, 1, 2 (B) | | forward 3.49 over 56 ticks (slot 0), 5.62 over 68 (slot 1), 9.55 over 80 (Fighter slot 2 at speed 0.7) | sequencer aim | gate |
| Hit (reaction kind 0) and heavy hit 62 | root | 57 or 62 (17) | | back 5.68 over 68 ticks | snap to attacker | gate |
| Dodge 53 / 54 | root | (13) / (15) | | side 5.95 over 52 / 6.06 over 60 | | gate |
| Lying (class state 16) | root (held) | 58 (56, S1) | see below | | kept | the reanimation countdown |

The rush is the fastest gait of the legion: from the hold band, a hero that steps back is followed at 15 u/s, faster than a walking hero (13.5). Lying corpse (High for the data and for the step being applied to a dead body: the region character loop runs the class update, the motion tick and the animation pass for every bound, active slot with no test of the base or class state, so a body in the dead state is moved by its clip's root step like any other; SPEC-0040 Behavior 14D): the death clip 58 (clip 13, 56 keys at speed byte 1, 112 ticks) is a frame-stored clip (mode 0; SPEC-0005), so its root record is the last eight bytes of each frame record, not the root table. Its keys move the falling skeleton smoothly backward, at most 0.05 units per tick, 0.82 back and 0.16 to the side (-x) over the clip; the last key is 0, so the held clip adds nothing and the corpse lies still for the whole reanimation countdown. (Read from the root table instead, the clip would seem to jump between about +1.6 and -1.5 per key and slide the corpse at 67 u/s; a port must not do that.)

#### Hit and hurt windows (tick 0 = tick the sequencer requests the strike clip; the choice happened one tick earlier)

| Slot | Window (weapon 1) | First tick any level hero can be touched | First touch of a level hero straight ahead at the strike request | Gate tick | End path tick | Damage | Forward travel of the clip |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | keys 9 to 12 -> ticks 36 to 51; open to tick 53 through the other two clips (no touch there on a hero kept out by the body push) | 36 | 40 (any start distance from 3.5 to 7) | 53 | 54 | 30 | 3.53 |
| 1 | keys 7 to 8 -> ticks 28 to 35 | 29 | 29 (any start distance from 3.5 to 7) | 65 | 66 | 40 | 5.49 |

One hit per swing, on the first window tick on which the weapon touches a hero capsule; the window start is not the hit tick. A level hero (feet at the skeleton's origin height) is touched by slot 0 only on ticks 36 to 47 of its window and by slot 1 on ticks 29 to 35. The "straight ahead" column counts the chase stop of the sequencer (SPEC-0038: in states 0 to 3 the root step is dropped while the two bodies are within the sum of their radii, 2.0 + 1.175 = 3.175 for Tor), so the clip's forward travel parks the skeleton against the hero and the first touch does not depend on where in the band it started. The hit list is cleared when the next attack starts. The weapon-1 cylinder is radius 2.0, length 2.0 at the attachment frame (High).

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Row 226; High. The hit table above is authoritative for the first tick that touches; the table below gives where the hero must stand.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 0 (B, clip 4) | w1 (2.0 x 2.0) | s+36 to s+53 (s+36 to s+47) | -1.5 to 3.6 / 0.9 to 3.8 / -2.3 to 3.0 | -2.8 to 6.1 | -0.7 to 9.0 | -3.6 to 5.6 |
| 1 (B, clip 3) | w1 (2.0 x 2.0) | s+28 to s+35 (s+29 to s+35) | 2.2 to 3.3 / 0.5 to 4.8 / -0.4 to 1.0 | 0.6 to 5.6 | 2.8 to 7.5 | -4.5 to 6.0 |

The weapon is small (radius 2.0), so slot 1 touches a level hero only from 0.6 to 5.6 ahead at the tick, and slot 0 from 2.8 behind to 6.1 ahead. The skeleton walks 3.5 (slot 0) or 5.5 (slot 1) forward during the clip (the forward travel column above), which is why the "from the start" column is larger.

#### Defence and counters

- Melee defence is evaluated once per hero melee swing (on the swing-start edge), only when the defence hold is below 1, the skeleton is within 8.0 units of the hero and inside the hero's front arc (dot above 0.5), and not mid-swing. One roll int[1, 100] at or below the block chance blocks: quick swing 40 %, normal 25 %, heavy 10 %. Tor's quick swing = attack sub-state 6, normal = 2, 3, 9, heavy = 4, 7, 8, 12; sub-state 10 never triggers a defence.
- Block (outer 7): faces the hero, plays 56 (clip 23, loops), base state 20 while the hero's swing lasts; a blocked swing sets the block-hit flag and plays 126 (clip 28) once; defence hold 60, then redrawn int[45, 90] at the exit. Hero swings arriving while it guards are blocked when the dot of the two facings is below 0.707; from behind (dot at least 0.707) they do nothing at all.
- Missile defence (Roberta's shots): on every tick (hold below 1, not in a hit reaction) on which a shot's 60-tick path meets the body, a 19 % block roll; it never dodges. A shot seen coming for many ticks is therefore likely to be blocked (about 88 % over 10 rolls).
- Counter: slot 0 after its own block (25 %), see the chooser.

#### Hero actions against this enemy

| Hero action | Result |
| --- | --- |
| Tor swing on a hittable skeleton, not guarding | damage = swing product, truncated, no reduction; hit counter, face attacker, outer 10 kind 0 (clip 1 restarted at key 0 on every hit), cancels a swing in progress (no recovery countdown; the slot cooldown keeps running), alert flag |
| Tor finisher (step factor 2.0) | double damage; in a linked chain no roll of its own (the one roll on the first blow, 25 %, settled it); 10 % only when a roll comes late, on the finisher itself |
| First hit while not in agro (states 2, 3, 5, 6, 7, 8) | damage doubled once; the skeleton enters agro with full setter work and starts the hit reaction; a hidden skeleton with cue word 1 skips the emerge; with cue word 0 it cannot be hit until it begins to emerge |
| Killing blow | class 16, countdown drawn, drop paid, the rise or a Wizard spell brings it back |
| Hit on a rising or dying skeleton | none: not a hit candidate |
| Roberta shot | 19 % block roll on each tick the shot is predicted to hit (hold spent); a shot that gets through is a normal hit |
| Hero guard (L1, state 20, shield) | blocks the strike when the facing dot is at most -0.5; the hero takes the strike's damage reduced by the shield's stat A; no counter for slot 1 (none); slot 0's counter only follows the skeleton's own block |
| Hero standing still | a hidden skeleton emerges inside emerge distance x 0.7; a wanderer notices for certain (after roll A) inside 2.1 units and with a chance falling from 72 % to 38 % out to 3.5 |
| Hero running | emerge distance x 1.75; notice for certain inside 5.25 units and never beyond |

#### Edge cases for implementers

- A hidden record with cue word 0 is invisible to the hero's swing and to auto-targeting until its emerge starts (sub-state nonzero); do not make it hittable just because it stands there.
- Slot chances are strict rolls (59 and 39 of 100). The cooldown is drawn twice (choice and end path).
- Notice happens once per 32 ticks; a standing hero outside 3.5 units is never noticed (inside 2.1 units after roll A alone, between 2.1 and 3.5 on a falling chance). The skeleton then needs 124 ticks of alert clip before it fights.
- The back-off, hold and approach inner states chatter at the band edge when the hero stands still.
- Death does not remove the skeleton. It keeps a slot in its block's cap (see the shared rules) and rises again; drops pay on every death.
- The summoned records of Haunted Tombs start in agro with no notice and no alert clip.

#### What a port most likely gets wrong

1. Making skeletons permanent corpses (or respawning them on a timer): the right rules are the countdown and the rise, plus fresh binds after streaming.
2. Giving every field skeleton the arena start (all in state 8). Only 56 of 86 are hidden; 26 wander and walk about.
3. Treating the hide state as hittable for all records, or as unhittable for all.
4. Missing the 124-tick alert clip after a notice, or using one notice radius for every hero action state.
5. Using the Fighter's numbers (arc 0.707 for both slots, damage 50 and 60, block 50 %): the Dumb Skeleton's slot 0 needs a tight 22.5 degree arc and does 30.
6. Playing a wind-up or substituting clip 0 for the missing phases.
7. Letting the first swing hit at once, or on the first window tick: the windows open 28 or 36 ticks after the strike request, and a hero standing in front (5 to 7 units, where the walk-in stops) is first touched 29 (slot 1) or 40 (slot 0) ticks after it.

#### Timeline test vector

Setup: a Dumb Skeleton in default state 8, emerge distance 20.0, cue word 1, no alarm group; the hero idle 12 units away on its facing line, never acting. T0 = first think tick of the skeleton with the hero in range (12 < 20 x 0.7 = 14).

| Tick | Event |
| --- | --- |
| T0 | State 8 sub 0: sub 1 |
| T0 + 1 | Request clip 10; sub 2 |
| T0 + 181 | Gate passes; setter 19 (alarm broadcast skipped: no group; cooldowns 0; attack manager entry) |
| T0 + 182 | Outer 0: outer 1, inner 1 |
| T0 + 183 | d = 12 > 5.0: inner 0, request clip 24; chooser first runs (d above 10: nothing) |
| T0 + 184 | AI sees d = 12.00; first root step applied after the AI |
| T0 + 192 | d = 9.999 < 10: chooser 75 % per tick (slot 1 first); expected choice at T0 + 192 to 194 |
| T0 + 193 to 206 | Sequencer state 0 pursues until d <= 7.0 (12 more ticks), then state 1 |
| T0 + 205 to 207 | Strike clip requested |
| T0 + 233 to 235 (slot 1) or T0 + 241 to 243 (slot 0) | Weapon window opens |
| T0 + 234 to 236 (slot 1) or T0 + 245 to 247 (slot 0) | First hit on the hero (29 or 40 ticks after the strike request): 40 or 30 damage |
| T0 + 259 to 261 (slot 0) or T0 + 271 to 273 (slot 1) | End path; recovery int[15, 30] |
| later | Next choice from the other slot (or the same one after its cooldown) at once after the recovery |

From the end of the emerge, with every swing connecting and the hero always attackable: 5 to 7 swings in 600 ticks (mean 5.8); slot 1 about 57 % of them (slot 0's cooldown is 30 to 240, slot 1's 60 to 120).

#### Open questions

1. First contact tick. Resolved (High): slot 1 touches on tick 29 and slot 0 on tick 40, for a level hero straight ahead at any distance from which the swing can start; the Fighter's slot 2 is in the timing table above. The distances are in the Weapon reach table. Stand-in only for a port without attachment frames (rewrite choice): count a contact on a window tick when a level hero is inside the "at the tick" range of the slot's row (2.8 behind to 6.0 ahead for slot 0, 0.6 to 5.6 ahead for slot 1).
2. State 9 target (two Haunted Tombs records, target character id 10). Resolved (High, raised D751: the named-target lookup takes only the wanted id and no searcher, so it cannot exclude the caller, and it scans the pack's own block first; proactive (open close-out)): a character of the pack's own block has as id its plain ordinal, and ordinal 10 of the Haunted Tombs block is the second of the two state-9 Dumb Skeletons itself (the first is ordinal 9; stop distances 5.0 and 10.0; neither is hidden or reserved). So the first skeleton walks to the second and stops within 5.0, and the second finds itself at distance 0, inside its 10.0 stop distance, and stands in the idle pick; neither runs the wander body. Rewrite choice if a port excludes the searcher from the lookup: the second one would then wander (no known exclusion).
3. Resolved (High): the sequencer's state 0 runs in the tick of the choice. The agro tick runs the normal choice, the counter-attack choice and the distance-hide gate first, and only then reads the outer sub-state to pick its branch, so a choice that stores outer sub-state 2 is followed by the sequencer in the same tick.
4. Resolved (High): a corpse does not collide with the hero. A dead enemy is in base state 16, and the character push (SPEC-0040) skips any body in that state both as the pushed body and as a candidate, so the hero walks through the corpse. It becomes solid again only when it leaves state 16 after rising; the clear-area test keeps the hero at least 5.0 units away when the rise starts.

### Skeleton Fighter (field variant)

The arena Skeleton Fighter (Round 3 of the arena-fighters spec, row 227) is this same enemy with the arena start. Everything in that guide applies to the field Fighter once it is in agro: identity and tunables, the three slots (slot 2 lunge), phase timing, movement, defence, hero actions, the chooser order 2, 1, 0, and all test vectors from agro on. This section gives only what changes in the field. Confidence: High.

#### What differs from the Dumb Skeleton (same rig and rush movement)

| Item | Dumb (226) | Fighter (227) |
| --- | --- | --- |
| Hit points, difficulty | 50, 5 | 75, 8 |
| Reanimation countdown | 8000 to 12000 | 12000 to 18000 |
| Slots | 0 and 1 | 0, 1 and 2 (lunge: range 50, chance 100, arc 0, fixed cooldown 180, strike speed 0.7, damage 50, clip 21) |
| Slot 0 arc / damage / cooldown / counter | 0.9239 / 30 / int[30, 240] / 3 at 25 | 0.707 / 50 / int[30, 180] / 3 at 50 |
| Slot 1 arc / damage / cooldown / counter | 0.707 / 40 / int[60, 120] / none | 0.707 / 60 / int[60, 180] / 5 at 50 (own strike blocked while the hero holds L1) |
| Melee block (quick / normal / heavy) | 40 / 25 / 10 | 50 / 35 / 10 |
| Missile block | 20 | 90 |
| Notice: awareness / near-edge chance | 65 / 50 | 80 / 75 |
| Rush hold clip (id 22) | clip 25, loops | clip 19, 32 keys, stays on its last key after 124 ticks |
| Victory clip (73) | clip 19 | clip 20 |

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Row 227; High. Slots 0 and 1 have the same clips as the Dumb Skeleton (table in that guide); the lunge is new. The window columns are computed from the clip; the tick text of the arena guide is authoritative for hit ticks.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 0 (B, clip 4) | w1 (2.0 x 2.0) | s+36 to s+53 (s+36 to s+47) | -1.5 to 3.6 / 0.9 to 3.8 / -2.3 to 3.0 | -2.8 to 6.1 | -0.7 to 9.0 | -3.6 to 5.6 |
| 1 (B, clip 3) | w1 (2.0 x 2.0) | s+28 to s+35 (s+29 to s+35) | 2.2 to 3.3 / 0.5 to 4.8 / -0.4 to 1.0 | 0.6 to 5.6 | 2.8 to 7.5 | -4.5 to 6.0 |
| 2 (B, clip 21) | w1 (2.0 x 2.0) | s+29 to s+74 (s+32 to s+74) | -0.1 to 3.7 / 1.8 to 4.5 / -2.4 to -0.6 | 1.5 to 5.6 | 5.0 to 14.6 | -3.2 to 6.0 |

The lunge runs the weapon for 46 ticks while the skeleton travels about 9 units forward (about 1.6 of it before the window opens on s+29), so a level hero is touched from the 4th tick of its window on, 1.5 to 5.6 ahead of the skeleton at that tick and 5.0 to 14.6 ahead of where it started (at the slot's 0.7 speed, which holds until the first contact; the chase stop then parks the skeleton against a nearer hero, who is hit just the same).

#### Field start states

36 shipped placements: state 5 (4), 6 (2), 7 (1), 8 (29; 2 of them Haunted Tombs breakable summons).

- State 8, 29 records, the arena's own state. Emerge distance 0.0 (3 records, never emerge by distance), 4.0 (11), 6.0 (3), 10.0 (2), 15.0 (4), 18.0 (1), 20.0 (2), 40.0 (3: the Coliseum round and the arena region). Cue word 1 (hittable while hidden) on 6 records, cue word 0 (hidden kind) on 23. Arena rules for the hero's distance and F1 apply unchanged; 4.0 and 6.0 mean the Fighter springs up only when the hero is almost on it (a standing hero at 2.8 or 4.2 units, a running one at 7 or 10.5).
- State 5, 4 records: a 1000-unit wander square with a 10-tick rest at 10 % (Ancient Castle Spires), squares of 20, 32 and 40 units (rest 60 to 240 ticks at 25 % on the 40-unit one, none on the others).
- State 6, 2 records: Dungeon Ruins and Haunted Tombs; paths 5 and 1.
- State 7, 1 record (Crypt of the Exiled, alarm group 6): its +0xC4 is -1 (nonzero), so it turns to its record facing and holds there; its group holds one Archer and one other Fighter.
- The three emerge-distance-0 Fighters (Old Mine with no group; Crypt of the Exiled in groups 3 and 6) have cue word 0.

A wandering, patrolling or sentry Fighter notices at 3 to 5 units (awareness 80), then runs the alert sequence (search clip 17 for up to 60 to 119 ticks, alert clip 18 for 124 ticks) before agro; the first hit skips all of it.

#### Arena versus field, in one list

1. No scripted intro and no camera: the field Fighter begins in its record's default state.
2. Death: in the arena the win sequence deactivates it about 100 ticks after the kill. In the field it is a corpse for int[12000, 18000] ticks (200 to 300 seconds of loaded play), then rises where it fell with full HP and fights at once; or a Skeleton Wizard raises it earlier; or leaving and re-entering the area (280 units) rebinds it fresh.
3. The Fighter's drop is paid on every death.
4. Alarm groups (Crypt of the Fallen: three Fighters in group 1; Crypt of the Exiled: two in group 3) wake each other.
5. In the Haunted Tombs the two reserved Fighters are bound by breakables in agro, with no alert clip, in alarm group 3.

#### Hero actions, edge cases, port mistakes

As in the arena guide, plus the field items above and the Dumb Skeleton lists (hidden kind, 124-tick alert, summoned records, corpse behaviour, streaming). What a port most likely gets wrong in the field: treating all Fighters as emerge-at-40 ambushers (the emerge distance is 0 to 40 by record), and making the Fighter permanently dead after its first kill.

#### Timeline test vector (field notice)

A Fighter in default state 7 (hold), facing +z, hero idle 2.0 units in front of it (inside the near edge 3 x 0.7 = 2.1). N = the tick of its awareness cycle (every 32 ticks, phase arbitrary).

| Tick | Event |
| --- | --- |
| N | Roll A (at most 80, 80 %): pass -> noticed at once (inside the near edge, no roll B); state 2; the handler repeats the test (80 %): pass -> requests clip 18; fail -> search clip 17 plays |
| N + 32 k | Each later cycle: 80 % again; at most 60 to 119 ticks of search remain before the Fighter gives up (clip 2, 67 ticks, then back to hold) |
| M (the first passing tick) | Animation id 18 requested (clip 18, 32 keys) |
| M + 124 | Gate passes; setter 19 |
| M + 125 | Outer 0: outer 1, inner 1 (hold; the distance is not tested on this tick) |
| M + 126 | Chooser: slot 2 at 99 %, else 1, 0 (d = 2.0 inside every band). Only if all three fail does the hold see d = 2.0 < 3.5 and go to inner 2 |
| M + 127 | Strike animation id 44 (lunge, clip 21) requested; window opens 29 ticks later (M + 156) |
| M + 160 | First touching tick, 33 ticks after the request (the bodies keep the two 3.175 apart); 50 damage before armour (the pass of this tick still runs at 0.7). The lunge is a melee swing, so the chase stop applies and the fighter does not step into Tor; a Tor displaced before the strike can shift the tick. Gate M + 190 (63 ticks after the request), end path M + 191 |

From the first agro tick, 600 ticks hold 7 to 8 swings (arena guide). A hit on the Fighter at any tick before M + 124 cancels the alert and enters agro at once (double damage on that hit).

#### Open questions

1. Old Mine Fighter with emerge distance 0, cue word 0 and no group: Resolved (High; proactive (open close-out)): the emerge test is strict (distance below 0 times F1), so it never passes; the placement has no alarm group, no script call wakes it and a hidden cue-0 enemy cannot be hit, so it stays hidden, undrawn, untouchable and non-solid for the whole game (SPEC-0038 Behavior 40, "Every way out of state 8" and the list of twelve such placements, which names this Fighter). Reproduce it as an inert placement.
2. Hit geometry and the same-tick start of the sequencer: as in the arena guide (same defaults).

### Skeleton Archer

**Player's answer (R-0149).** Close in with heavy swings: it dodges quick and normal swings 99 times in 100 and heavy ones 49 in 100, and a missile on 89 of 100 rolls (a roll each tick the shot is predicted to hit), but each dodge opens 30 to 120 ticks; it holds 20 to 25 units away, turns and retreats from a hero closer than 20, and never gives up (SPEC-0038 Behavior 44).

The keep-distance skeleton archer. One missile slot (a straight arrow), no melee, dodges instead of blocking. Confidence: High for the row, clips, and timings; High for the order of the cast (SPEC-0038, Behavior 13, states 0 to 5); High for the arrow's launch point and hit ticks and for the scenery stop.

#### Identity and tunables

| Item | Value |
| --- | --- |
| Character record, monster row | name "Skeleton Archer", type 87, variant 0, row 224 (resource 530) |
| Class, approach | 17, approach 3 (keep distance) |
| Hit points, radius, height, weight | 50, 2.0, 2.5, 5.5 |
| Difficulty, alignment, hostile, display in default | 8, 0, 1, 1 |
| Reanimation | flag set; countdown int[3600, 18000] ticks (1 to 5 minutes); death-disappear timer 320 never runs |
| Keep-distance bands | desired min 15.0, desired max 25.0; retreat min 20.0, retreat max 30.0. Desired distance = 15 + 10 f (17.0 to 23.0), retreat distance = a draw in [20, 30]; both redrawn after every normal choice |
| Recovery after an attack | int[30, 120] ticks |
| Search countdown on a notice | int[60, 119] |
| Melee defence | block 0 / 0 / 0; dodge quick / normal / heavy 100 / 100 / 50 (rolls below: 99 %, 99 %, 49 %); defence timer int[30, 120] |
| Missile defence | defend time 120; dodge 90 (89 % per roll, one roll per tick of predicted hit; clip 7 or 8 at random); block 0 |
| Stand-off radius | 20.0 (never used: approach-3 enemies are not held back by the attack manager) |
| Notice | awareness 65, timer 50, cone 0.0 (the front half-plane), band 10 to 120, chance 50 rising to 100 (shared table) |

Attack slot 0 (the only slot; slots 1 to 3 unused):

| Item | Value |
| --- | --- |
| Type, band, arc | missile, 0 < d < 75, facing cosine above 0.0 |
| Chance, cooldown | 75 (74 of 100 rolls), int[30, 60] |
| Speed words wind-up / strike / recovery | 0.9 / 0.8 / 1.0 |
| Projectile | straight (flight mode 0), speed 2.0 per tick, range 100.0 (lifetime 50 ticks, 51 moves, at most 102 units), radius 0.1, scatter 0, spawn count 1, visual kind 10, no status, no area |
| Damage, knockback word | 50, 1.0 (the projectile path does not read the knockback word) |
| Counter code / chance | 4 / 100 (cannot fire: see below) |
| Clips | A none, B 34 = clip 9 (15 keys, release bit 0x20 on key 10), C none, D none, E none |

#### Start and wake

48 shipped placements: state 5 (16), 6 (1), 7 (11), 8 (20). Shared rules apply. Specifics:

- Wanderers: the six Ancient Castle Spires archers walk a 1000-unit square (a goal within 500 units of home on each axis, moved toward the archer until it lies on the mesh) and rest 10 ticks with 10 % chance; the Old Mine and Oubliette ones (no Dungeon Ruins Archer wanders) use squares of 20 to 50 units and never rest. Walking speed 5.92 units per second (clip 6).
- Sentries (11): bound at their disc point when released; three of them (+0xC4 = 1) hold the record facing; eight play fidget id 8 from a timer of 60 to 600 ticks.
- Hidden (20): emerge distances 4.0 to 40.0, cue word 0 on 17 (not hittable while hiding). The Coliseum pair has 40.0 and cue word 1.
- Notice: far, forgiving and facing-dependent (awareness 65 % per 52-tick cycle times a chance of about 50 to 100 %; half that behind its back). A standing hero is noticed at once inside 7 units and has an about 49 % to 84 % chance per roll out to 84 units. An alerted Archer plays the search clip 32 for up to 60 to 119 ticks, then leaves at once (no give-up clip).
- Alert and alarm: clip 18 for 124 ticks, then agro. Groups: Crypt of the Exiled 1 and 4 (four Archers each) and 6 (one Archer), Oubliette 3, Black Keep Dungeon 15 and 20.

#### Per-tick order (agro)

As the common-enemy agro machine: recovery countdown; missile defence; melee defence; lost-sight test; normal choice; counter choice; outer sub-state switch (outer 3 = keep distance); route flag and leash; class handler; animation pass; motion pass.

#### State table

| State | Condition | Action id -> clip | Keys / speed | Gate ticks | Exits |
| --- | --- | --- | --- | --- | --- |
| 5, 6, 7, 8, 2 | as the shared rules | wander/patrol clip 6, idle clip 5, hide 11, emerge 10, search 32, alert 18 | | | agro |
| Outer 0 | agro entry | agro idle pick 1 -> clip 26 (22 keys, loops; the out-of-agro idle 0 is clip 5) | | | outer 3, inner 4 |
| Outer 3 inner 4 (hold) | 20 <= d <= 25 | 25 -> clip 20 | 36 keys one-shot, then holds the last key | 140 | d > 25 inner 3; d < 15 inner 5; d < 20 inner 6 |
| Inner 3 (approach) | d above desired | 24 -> clip 24 | 11 keys, +0.2501 per tick | | d < desired inner 4; d < 20 inner 6 |
| Inner 5 (back off) | d < 15 (from the hold) | 26 -> clip 12 | -0.2909 per tick | | d > desired inner 4; else d < 20 inner 6 (true on its first tick, so the state lasts one tick) |
| Inner 6 (retreat) | 15 <= d < 20 | 24 -> clip 24 (walks away) | +0.2501 per tick, steering to hero minus direction x 32 | | d at least the retreat distance inner 4 |
| Outer 2 slot 0 | chosen | A skipped; B 34 -> clip 9 at 0.9 for the first tick, then 0.8 until the arrow; C, D, E skipped | 15 keys | 67 | end path at 68 |
| Outer 5 / 7 | hero swing | 55 -> clip 33 | 22 keys | 85 | defence exit |
| Outer 6 / 8 | Roberta shot | 53 / 54 -> clip 7 / 8 (89 %), 56 -> clip 23 (never) | 13 / 15 keys | 49 / 57 | defence exit |
| Outer 10 kind 0 | hit | 57 -> clip 1 | 17 keys | 65 | outer 0 |
| Class 16 | killed | 58 -> clip 13, then rise 85 -> clip 14 | 56 / 39 (speed byte 1) | 110 / 77 | agro |

Aim turn: the hold blends 0.25 and then aims at the row turn weight 1.0 in the same tick, so it faces the hero exactly (SPEC-0038 Behavior 44); approach and retreat face their steering direction.

#### Attack chooser

Runs in outer 1, 3, 4 or 11 whenever the recovery countdown is below 1 and the hero is attackable. Slot 0 passes when its cooldown is below 1, 0 < d < 75, the Archer faces within 90 degrees of the hero, and int[1, 100] is below 75 (74 %). The charge rule passes for a missile slot with or without a route. The Archer therefore shoots from as far as 75 units, on the first agro tick in outer 3 that satisfies this (agro tick 2 from the setter), while it is still approaching. On a choice: cooldown int[30, 60], sequencer state 0, desired and retreat distances redrawn.

Sequencer for the missile slot: tick c choice (state 0 goes to state 1 at once, no walking); tick c + 1 state 1 stores the wind-up word 0.9, finds no wind-up clip, requests the strike clip (rate 0.9 for that tick) and enters state 2; ticks c + 2 onward store 0.8 until the release bit; the arrow spawns on the first tick on which the clip's key 10 (release bit 0x20) is current, which is tick c + 51 (tick 50 of the clip); the shot counter reaches 1 (the spawn count), so the next tick is state 3, and from then on nothing replaces the rate, so the clip plays at 1.0; with no follow-through clip state 3 waits for the strike clip's gate (tick c + 68; progress 0.99), state 5 follows (no recovery clip), and the end path runs in the next tick (tick c + 69): outer 0, recovery int[30, 120], cooldown int[30, 60] again.

Counter choice: code 4 needs the sequencer in state 5; the slot it would pick is already the selected slot, and a re-pick of the selected slot draws no roll and changes nothing. The counter never fires (High).

#### Movement

Keep distance. The archer stops moving for the whole cast (about 69 ticks) because the missile sequencer never walks. Between casts it holds between 20 and 25 units, approaches when d exceeds 25 and retreats when the hero comes inside 20: the retreat walks the forward clip toward a point 32 units behind it (hero minus direction x 32) and the archer turns to run, not to back off; the hold's test order sends a hero below 15 units to the back-off (inner 5, the backward walk), but that state lasts one tick: the desired distance (17 to 23) is not yet exceeded and d is below the retreat minimum 20, so the next state is the retreat. A close hero therefore also makes the Archer turn and run. Retreating or backing off never blocks a shot; it is interrupted by the sequencer. The Skeleton Wizard behaves the same way (back-off below 15 for one tick, then the retreat, since its retreat minimum is also 20).

Movement table (row 224 Skeleton Archer and row 225 Skeleton Wizard, the same gait clips; ground; radius 2.0; ground turn 1.0; Archer desired 15 to 25 (draw 17 to 23), retreat 20 to 30; Wizard desired 15 to 30 (draw 18 to 27), retreat 20 to 40; size selector 1, travel not scaled):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home, wait in line, follow, confused | root | 2, 4, 11 or 69 (10), with a small side sway | 0.0987 | 5.92 | steer | arrival 0.5, notice |
| Approach (inner 3) | root | 24 (11) | 0.250 | 15.01 | steer | d below desired, then d below 20 sends it to retreat |
| Hold (inner 4) | none | 25 | 0 | 0 | aim 0.25 then 1.0 (a snap) | d above 25 (Wizard 30), below 15, below 20 |
| Back off (inner 5), below 15 | root, facing away from the point steered to | 26 (10) | 0.291 backward | 17.45 | steer, back gait | d above desired, or (on its first tick) d below 20 to the retreat |
| Retreat (inner 6), below 20 | root, back to the hero | 24 (11) | 0.250 | 15.01 | steer (an arc of a few ticks to turn round) | d at least the retreat draw |
| Shot or spell (sequencer) | none | slot clips | 0 | 0 | sequencer aim | gate |
| Hit (reaction kind 0) | root | 57 (17) | | back 5.68 over 68 ticks | snap to attacker | gate |
| Heavy hit 62 | root | Archer 62 (21); Wizard 62 = 57 | | Archer back 20.78 over 84 ticks; Wizard as 57 | | gate |
| Dodge 53 / 54 | root | (13) / (15) | | side 5.95 / 6.06 | | gate |
| Lying | root (held) | 58 (56, S1), as the Dumb Skeleton: back 0.82 over 112 ticks, then nothing held | | | kept | Archer (reanimating): the reanimation countdown; Wizard (not reanimating, base state 16): the disappear timer of 320 ticks, then the release |

Speeds: approach and retreat 0.2501 units per tick (15.01 per second), back-off 0.2909 per tick (seen for one tick only).

#### Arrow

Launch at the archer's emit point 0 (the event word 0x420 carries no emit bit, so point 0) on the release tick, aimed at the hero's position plus (0, 2.5, 0) with scatter 0 (plus 5.0 only if the archer is outside the camera cone). It flies straight at 2.0 units per tick for at most 51 moves. Hero hit test: sphere radius 0.1 against the hero's body cylinder (radius 1.175, height 3.5; SPEC-0029 Behavior 13a). Hit: damage 50 (armour reduces it; the shield value counts only for a blocked hit), no status. Blocked (hero guarding and the shot's direction against the hero's forward): the hero takes a quarter of what the shield value and the armour leave, cut to a whole number, minimum 1 (12 with both 0; 7 with 20 taken off); an element 0 shot is reflected like any other when the hero has a Mote in the shield slot (SPEC-0029 Behavior 9). A hit releases the slot. The arrow is destroyed by the ground and by static scenery once it is more than 2.0 units from its start. The pool has ten slots shared by all enemies; a full pool drops the shot (the shot counter still counts).

#### Hit and hurt windows (tick 0 = tick the sequencer requests the strike clip)

| Event | Tick |
| --- | --- |
| Release bit seen, arrow spawned | 50 (rate 0.9 for the first tick, 0.8 after) |
| Strike clip gate | 67 |
| End path | 68 |
| Arrow reaches a standing hero at distance d | about 50 + (d - 3) / 2 (5: 51; 20: 58; 40: 68; 74: 85; Distances and ranged reach) |

The Archer can be damaged at every tick except during the melee dodge and missile dodge (outer 5 and 6) and while it plays the dying and rising clips.

#### Defence and counters

- Melee: no block. The first roll (block, chance 0) never passes; the second (dodge) passes with 99 % for quick and normal swings and 49 % for heavy. A dodge plays 55 (clip 33, 85 ticks, no root travel) with the archer standing still and not hittable; defence hold 120, redrawn to int[30, 120] at the exit. Same conditions as the other kinds: hold below 1, within 8.0 units of the hero and inside the hero's front arc, not mid-sequence (sequencer states 0, 1, 5 allowed).
- Missile: Roberta's shots only; the dodge passes on 89 of 100 rolls, and a fresh roll is made on every agro tick on which the shot is predicted to hit (Shared field behaviour, defence), so a shot seen coming for several ticks is almost always dodged (clip 7 or 8 at random: 6.07 units right or 6.08 left over 49 or 57 ticks), no block.
- Counter: none (code 4 cannot fire).

#### Hero actions against this enemy

| Hero action | Result |
| --- | --- |
| Tor swing, archer in agro, defence hold below 1, within 8.0 and in front | 99 % dodge for quick or normal swings (49 % heavy): the swing misses, the archer is not hittable for 85 ticks, and it cannot dodge again until its hold (30 to 120) runs out; a hero who swings again in that window hits it |
| Tor swing at an archer in a non-agro state or in its defence hold | hits; first hit doubles damage, ends the alert sequence and enters agro |
| Roberta shot | 89 % dodge on each roll (one per tick while the shot is predicted to hit), unless its defence hold is above 0 |
| Hero standing 25 units away in front | arrows every 99 to 190 ticks |
| Hero hugging the archer | it turns its back and retreats at 15 units per second to its retreat distance (20 to 30); it cannot start a shot while facing away, and shoots once it holds (or walks back in) facing him |
| Hero killing it | corpse for int[3600, 18000] ticks, rises at full HP, fights at once (drops pay again) |

#### Edge cases for implementers

- Slot band 75 with arc 0.0: an Archer that faces away (just after a retreat turn) cannot shoot until it turns.
- A hit during the cast cancels it (hit reaction kind 0), the arrow not yet spawned is lost; the slot cooldown keeps its value.
- The spawn count of 1 means one arrow per cast.
- The map search flag is 0: Archers do not raise skeletons.
- No melee swing exists: an archer in the hero's face never strikes; it retreats and shoots.
- Hidden archers with cue word 0 cannot be shot, hit or targeted before they emerge.

#### What a port most likely gets wrong

1. Making the Archer move while it shoots, or giving it a wind-up clip: the cast is 69 ticks, motionless, with the arrow at tick 50.
2. A 0.8 rate for the whole clip (the arrow tick would be 51 and the gate 71); the rate returns to 1.0 after the arrow.
3. Using the rush band or an attack distance of 10: the band is 0 to 75.
4. Giving it a block: it dodges, with 99 % for normal swings.
5. Letting the counter code 4 fire a second shot.
6. Forgetting the search clip's missing give-up: when the search timer runs out an Archer returns to its default state at once.
7. Treating the notice as a short radius: it reaches 84 units for a standing hero and 210 for a running one.

#### Timeline test vector

Setup: the Archer in agro (alert finished), hero idle 40 units away in front (outer 0 at the agro entry A0; 600 ticks).

| Tick | Event |
| --- | --- |
| A0 + 1 | Outer 0: outer 3, inner 4 (hold clip; the distance is not tested on this tick) |
| A0 + 2 | If no shot is chosen: d = 40 > 25, inner 3, request clip 24. The chooser runs first: d < 75, facing ok, 74 %: expected choice at A0 + 2 to A0 + 3 (the roll repeats each tick) |
| c (about A0 + 2) | Choice; the Archer stops walking; cooldown int[30, 60] |
| c + 1 | Strike clip requested (rate 0.9) |
| c + 51 | Arrow spawned at the release bit; with the hero at 40 units it hits 18 ticks later (c + 69, s + 68) and deals 50 |
| c + 68 | Gate; c + 69 end path: recovery int[30, 120], cooldown int[30, 60] |
| c + 69 + max(recovery, cooldown) | Next choice (mean 77, range 30 to 120), then the same 69 ticks |
| About c + 150 to c + 190 | Second request, arrow 50 ticks later |

In 600 ticks of agro: 4 to 5 arrows (mean spacing about 147 ticks, range 99 to 189). After its first cast the archer closes to 20 to 25 units and holds there unless the hero comes closer.

#### Open questions

1. Resolved: position of emit point 0 at the arrow launch: 0.80 to the side, 1.37 up and 1.65 in front of the archer's feet (posed strike clip on the release tick; Distances and ranged reach).
2. Resolved (High; proactive (open close-out)): scenery with collision (static meshes, the world's collision primitives and world objects of the cell) and the ground stop an arrow once it is more than 2.0 units from its start, because the ignore-world flag is clear (SPEC-0029 Behavior 9, World collision); the pool tests the hero's body only, so other characters do not stop it. Which props carry collision is level data.
3. Resolved (D711, High): the cone. The attack slot passes the facing test only when the horizontal facing cosine is strictly above its arc value, here 0.0, so a hero exactly side-on fails; the notice chance is halved only when the cosine is strictly below the view value 0.0, so a hero exactly side-on is not halved (SPEC-0038 Behaviors 3 and 7).

### Skeleton Wizard

**Player's answer (R-0149).** Use heavy swings or shots in the 30 to 60 tick windows between its dodges (swing dodge 74, 49 and 24 in 100 for quick, normal, heavy; shot 49 in 100 on each tick it is predicted to hit); it holds 15 to 30 units away and never gives up (SPEC-0038 Behavior 44).

The keep-distance caster and the only enemy that raises the dead. Its normal attack is a slow bolt; its map search casts the raising spell at a skeleton that has died and is waiting to rise (a character whose reanimation countdown is above 0) within 120 units and in sight. Confidence: High for the rows, clips, the map-search steps and the spell contact effect; High that no other kind of character can be a target (open question 1 of this kind).

#### Identity and tunables

| Item | Value |
| --- | --- |
| Character record, monster row | name "Skeleton Wizard", type 87, variant 1, row 225 |
| Class, approach | 17, approach 3 (keep distance) |
| Hit points, radius, height, weight | 100, 2.0, 2.5, 5.5 |
| Difficulty, alignment, hostile, display in default | 12, 0, 1, 1 |
| Reanimation | none (flag 0): a dead Wizard stays dead (base state 16, death clip, removal after 320 ticks counted from 0.95 of the death clip, sinking 1 unit per 180 ticks after the first 30) |
| Keep-distance bands | desired min 15.0, desired max 30.0; retreat min 20.0, retreat max 40.0. Desired distance = 15 + 15 f (18.0 to 27.0), retreat distance a draw in [20, 40] |
| Recovery after an attack | int[30, 180] |
| Search countdown on a notice | int[60, 179] |
| Melee defence | block 0 / 0 / 0; dodge quick / normal / heavy 75 / 50 / 25 (74 %, 49 %, 24 %); defence timer int[30, 60] |
| Missile defence | defend time 120; dodge 50 (49 %); block 0 |
| Map search | flag 1, type 2, distance 120.0, chance 75, timer int[120, 300]; greedy hostile range 0 |
| Notice | awareness 100, timer 50, cone 0.0, band 10 to 120, chance 50 rising to 100 |

Attack slots: slot 0 is the bolt; slot 1 is a dead slot (chance 0: its roll can never pass, damage 0, strike clip 39 = clip 9, never used).

| Slot | Band | Chance | Arc | Cooldown | Speed words | Projectile | Damage | Counter | Clips |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 < d < 25 | 100 (99 of 100) | 0.0 | int[30, 60] | 1.0 / 1.5 / 1.0 | straight, speed 1.0 per tick, range 100.0 (lifetime 100, 101 moves), radius 0.1, scatter 0, count 1, visual kind 10 | 50 (knockback word 4.0, unread) | none | B 34 = clip 9; A, C, D, E none |
| 1 | 0 < d < 75 | 0 | 0.0 | 0 | 1.0 / 2.0 / 1.0 | speed 2.0, range 75 | 0 | none | B 39 = clip 9 |

#### Start and wake

14 shipped placements: state 5 (4: Ancient Castle Spires three with a 100-unit square and a 10-tick rest at 10 %; Crypt of the Exiled one in group 2 with a 64-unit square), state 7 (6: Old Mine 3, Haunted Tombs 2, Crypt of the Exiled 1), state 8 (4: emerge distance 10.0 twice and 40.0 twice; Coliseum pair and Dungeon Ruins, Black Keep Dungeon). Shared rules apply. Awareness 100 means roll A always passes: a Wizard notices a standing hero at once inside 7 units and with about 49 to 84 % per 52-tick cycle out to 84 units (210 for a running hero). It gives up with no give-up clip.

The map search (below) starts independently of notice.

#### Per-tick order

The pre-step of every tick includes the map-search step (step 6 of the pre-step), in every class state. Then as the Archer.

#### State table

| State | Condition | Action id -> clip | Keys / speed | Gate ticks | Exits |
| --- | --- | --- | --- | --- | --- |
| 5, 6, 7, 8, 2 | shared rules | wander clip 6, idle clip 5, search clip 29 (37 keys, 144 ticks), alert 18 (124) | | | agro |
| Outer 3 inner 4 (hold) | 20 <= d <= 30 | 25 -> clip 25 | 22 keys, loop | none | d > 30 inner 3; d < 15 inner 5; d < 20 inner 6 |
| Inner 3, 5, 6 | | 24 / 26 / 24 -> clip 24 / 12 / 24 | +0.2501, -0.2909, +0.2501 per tick | | as the Archer, with the Wizard's bands |
| Outer 2 slot 0 | chosen | A skipped; B 34 -> clip 9 at 1.0 for the first tick, then 1.5 until the bolt; C, D, E skipped | 15 keys | 43 | end path at 44 |
| Class 18 (map-search cast) | map search | 0 (setter), then 137 -> clip 9 | 15 keys at 1.0 | 57 | setter 19 |
| Outer 5 / 7 | hero swing | 55 -> clip 27 | 17 keys | 65 | defence exit |
| Outer 6 / 8 | Roberta shot | 53 / 54 -> clip 7 / 8 (49 %) | 13 / 15 keys | 49 / 57 | defence exit |
| Outer 10 kind 0 | hit | 57 -> clip 1 | 17 keys | 65 | outer 0 |
| Class 16 | not used | death is the plain base-state death: 58 -> clip 13 | 56 keys | 110, then removal | |

#### Attack chooser (the bolt)

As the Archer's with the Wizard's numbers: slot 1 (dead) is tested first and never passes; slot 0 passes with cooldown below 1, 0 < d < 25, facing cosine above 0.0 and int[1, 100] below 100 (99 %). The Wizard therefore fires when the hero is inside 25 units; its hold zone is 20 to 30 units, so it shoots from 20 to 25 units, or while approaching or retreating inside 25. Sequencer: choice tick c, state 0 to 1 at once; c + 1 request (rate 1.0 for that tick); c + 2 onward rate 1.5; bolt spawned at the first tick with key 10 current, tick c + 28 (tick 27 of the clip: the quicker rate makes the release window only 4 ticks); state 3 from then on at rate 1.0; gate at tick 43 of the clip; state 5; end path at tick 44 (c + 45); recovery int[30, 180], cooldown int[30, 60]. The bolt moves 1.0 unit per tick, so a bolt launched at 25 units arrives 22 ticks later (emit point 1.68 in front) and a hero running sideways usually avoids it; it deals 50.

#### Map search and the raising spell (High)

Each tick (pre-step step 6, every class state, 8 and 16 included): the cooldown counts down while positive; the step is skipped while the cooldown is positive, while the Wizard is confused (outer 11) or already in class state 18. Otherwise:

1. Pick a candidate from the list of active region characters (enemies and the other characters of the list; not the heroes): not the Wizard, horizontal distance below 120.0, a reanimation countdown above 0 (no health, status or character-kind test), and three sight lines to it clear. All three end at the candidate's status anchor point (the aim point). They start at the point 1.5 above the Wizard's position and at the two points 1.0 to either side of that start, the side being horizontal and perpendicular to the horizontal direction of the first line (world up crossed with that direction, normalised); the lines are therefore not parallel but converge on the target. A line is clear when the world segment test (the same one the shared sight-line tests use) does not report a block; the lines are tested in the order centre, one side, other side, and the first block rejects the candidate (D751, High). Up to ten candidates are kept and one is chosen at random. No candidate: nothing else happens this tick.
2. Roll int[1, 100]: the step continues only when the roll is below 75 (74 %). The roll is drawn only on ticks that have a candidate and is repeated every tick until it passes, since the cooldown is set only on success.
3. The recovery countdown must be below 1; otherwise the step ends (and repeats next tick).
4. Success: target stored; class state 18 (the setter requests the idle clip), the cooldown becomes int[120, 300] ticks.

State 18, per tick: if clip 137 (the cast, clip 9) is not current, request it; otherwise, if it has not passed its gate, aim at the target at blend 0.1; on the first tick that the clip's release bit (key 10) is current, fire the spell (once). When the clip passes its gate: recovery countdown int[30, 180] is drawn and the setter for agro runs (alarm broadcast to the group, outer 0, recovery countdown cleared to 0, all four slot cooldowns 0, attack manager entry), so the drawn recovery is lost at once (High). So after any cast the Wizard is fighting the hero, whether or not it had noticed the hero.

Timeline (tick 0 = tick the cast starts): state 18 at tick 0 (the request is made this tick); spell spawned at tick 40; gate at tick 57; setter for agro at tick 57. The spell is a straight projectile (kind 2) from the Wizard's sample point toward the target's position plus (0, 1.5, 0), speed 1.0 per tick, lifetime trunc(distance) + 5 ticks, radius 1.0, no damage. It touches only its target. On contact: the target's reanimation countdown is set to -1, and the spell is released. It is released early by the ground or world contact.

Effect on a corpse of a reanimating skeleton (High): the next tick the skeleton passes to the rise step; it rises if the clear-area test passes (hero at least 5.0 away horizontally, no other character within 5.0), plays clip 14 (77 ticks) and stands up at full HP in agro. Effect on a living skeleton or any other class-17 enemy: none (the countdown is already -1). Effect on other character classes: none (Resolved D690, High): the countdown word is set to -1 when any character of the shared NPC kind is created, and the only routine that ever stores a positive value is the class-17 death handler of the reanimating rows, so a townsperson, a boss or a wild pet is never a candidate. Living characters, wounded or not, are never picked: the search accepts only a character whose reanimation countdown is above 0. Each cast puts the Wizard into agro.

Spell lead times: a corpse at 30 units: spell at tick 40, contact at about tick 70, rise starts tick 71, the skeleton stands at about tick 148 and joins the fight.

#### Movement

Keep distance with the Wizard's bands. It never walks while it casts a bolt or a spell. Movement table: the Skeleton Archer's (same gait clips), with the Wizard's bands and corpse rule given there.

#### Hit and hurt windows (tick 0 = request tick)

| Event | Tick |
| --- | --- |
| Bolt spawned (slot 0) | 27 |
| Strike gate / end path | 43 / 44 |
| Map-search spell spawned | 40 |
| Map-search gate and agro | 57 |
| Bolt hits a standing hero 25 units away | 27 + 22 = 49 (the emit point is 1.68 in front and the hero's body radius is 1.175) |

(Tick 0 is the strike request, one tick after the choice tick c; the end path therefore runs at c + 45.)

#### Defence and counters

- Melee: dodge only: 74 % (quick), 49 % (normal), 24 % (heavy), clip 27 (65 ticks, no travel), not hittable while dodging; defence hold 120, redrawn to int[30, 60] at exit.
- Missile: 49 % per roll against a Roberta shot, rolled again on every tick on which the shot is predicted to hit (so a slow approach is dodged far more often than half the time); clip 7 or 8 at random.
- Counter: none.
- The take-hit hook cancels a cast in class state 18: the Wizard is not in agro (class state 18), so the hit is doubled and the agro setter runs at once.

#### Hero actions against this enemy

| Hero action | Result |
| --- | --- |
| Kill a skeleton near a living Wizard | the Wizard casts the raising spell at the corpse on the first ticks after its reanimation countdown starts (74 % per tick once the corpse is in sight and the Wizard's search cooldown is spent), raising it 70 to 150 ticks later unless the hero stands within 5 units of the corpse |
| Wound a skeleton and leave it alive | nothing: the Wizard's search takes only a character whose reanimation countdown is above 0, so a living skeleton, wounded or not, is never a target and draws no cast |
| Hit the Wizard during its cast | cast cancelled, damage doubled (not in agro), agro entered |
| Hero inside 25 units | bolts every 75 to 225 ticks (end path 45 ticks after the choice, then the longer of the recovery and cooldown draws), about 150 on average |
| Hero at melee reach | 49 % dodge of Tor's chain (one roll, normal class), 74 % of Roberta's close swat (quick); after a dodge a new swing inside its pause lands |
| Kill the Wizard first | no more raising; the Wizard does not reanimate |

#### Edge cases for implementers

- The map search ignores class state: a hidden (state 8) Wizard casts at a waiting corpse in sight and, when finished, enters agro with its group alerted. A dead (class 16) skeleton never reaches the sight test if the Wizard is behind a wall.
- The roll is drawn every tick while a candidate exists and the cooldown is 0; do not roll once per cooldown.
- The candidate must have a reanimation countdown above 0; health is not tested.
- A Wizard casting while its recovery countdown is positive is delayed (the roll is spent).
- The cast sets all slot cooldowns and the recovery countdown to 0 at its end (the agro setter), so a bolt can follow the spell on the next tick.
- The map search can start while a bolt cast is in progress (it needs only the recovery countdown below 1, which holds during a cast): the bolt cast is abandoned at once, even before the bolt has spawned, and the Wizard casts the spell instead.
- Slot 1 is a decoy: never choose it.
- The spell's lifetime is the distance plus 5 ticks, and only the chosen target is tested.

#### What a port most likely gets wrong

1. Not implementing the raising spell at all (the Wizard then plays as a weak archer), or making it heal.
2. Running the map search only in agro: it runs in every state.
3. Letting a skeleton rise while the hero stands within 5 units, or with no clear-area test.
4. Choosing slot 1 or giving the bolt the Archer's speed 2.0: it is 1.0, with damage 50.
5. Using a single rate for the bolt clip: the strike runs at 1.5 until the bolt and 1.0 after.
6. Forgetting that the cast ends in the agro setter (cooldowns cleared, group alerted).
7. Giving the Wizard the Archer's notice (awareness 65): the Wizard's is 100.

#### Timeline test vector

Setup A (bolt): Wizard in agro (alert finished), hero idle 40 units away, no waiting corpse in sight.

| Tick | Event |
| --- | --- |
| A0 + 1 | Outer 3, inner 4 (hold clip; the distance is not tested on this tick) |
| A0 + 2 | d = 40 > 30: inner 3 (approach, 0.2501 per tick) |
| A0 + 62 to A0 + 63 | d < 25: chooser 99 % per tick, choice c |
| c + 1 | Strike clip requested |
| c + 28 | Bolt spawned; hits the hero (just inside 25 units) 22 ticks later (c + 50) |
| c + 45 | End path: recovery int[30, 180], cooldown int[30, 60] |
| next choice | about 106 ticks later on average (30 to 180) |

In 600 ticks of agro: 4 to 5 bolts (mean spacing about 152 ticks).

Setup B (raising): a Dumb Skeleton lies dead (countdown running) 30 units from a sentry Wizard; the hero is 60 units from both and not noticed. Tick 0 = first tick on which the corpse is a candidate (HP 0, in sight, within 120).

| Tick | Event |
| --- | --- |
| 0 to 2 | Roll below 75 (74 % per tick); state 18; map-search cooldown int[120, 300] |
| m + 40 | Spell spawned (m = the casting tick) |
| m + 57 | Gate: recovery int[30, 180], agro setter, group alert |
| about m + 70 | Spell touches the corpse (distance 30 plus the aim offset): countdown -1 |
| m + 71 | Rise requested (clear-area passes) |
| m + 148 | Rise gate: full HP, agro, group broadcast; the skeleton and the Wizard now fight the hero |
| m + 120 to m + 300 | Next possible map-search cast |

#### Open questions

1. Resolved (High, raised D690: the countdown word is -1 for every created NPC-kind character and is stored positive only by the class-17 death handler; proactive (open close-out)): the search scans the other characters of the active region list, but the Wizard's search type requires a positive reanimation countdown (SPEC-0038 Behavior 43, type 2) and no candidate filter, and only skeletons that died and wait to rise have such a countdown, so townsfolk and wild pets are never candidates and the spell's contact on them never arises.
2. The map-search cooldown at creation. Partly resolved (D690): the cooldown is written only by the map search itself (on a successful cast) and counted down by it; neither the character constructor nor the per-bind reset writes it, and a slot's character object is kept when its enemy streams out and another is bound later, so a later occupant of a slot starts with the previous occupant's remaining cooldown (at most the row's cooldown range, in ticks, and only counted down while the slot's character is updated). The value of a slot used for the first time is whatever the pool memory held, which the code does not show (Low). Default if unresolved (rewrite choice): 0 for every new enemy (the first cast can start on the first tick; a difference of at most one cooldown, 120 to 300 ticks for the Wizard).
3. The three sight lines' geometry. Resolved (D751, High): three segments from the Wizard's position raised 1.5, and from the points 1.0 to either side of it, all ending at the candidate's status anchor point (step 1 above); the earlier wording "parallel lines" was wrong.
4. Resolved: the spell's start point is the Wizard's emit point, the same one every missile of the shared attack code uses: attachment frame 0 as posed by the previous tick's animation pass, unless the clip frame in force carries one of the window bits 0x1, 0x2, 0x4, 0x8 or 0x10, which pick attachment frames 0 to 4 (the cast frames carry only bits 0x20 and 0x400, so it is frame 0). For the Wizard that frame is bone 20 with a bone-local offset of (-0.25, -0.15, 0): in its flying idle pose it lies 2.0 to its right, 3.1 up and 0.25 ahead of its origin, and it moves with the cast pose. The 1.5 above the Wizard's position is not the start point; it is the height added to the target's position to make the aim point. High for the rule, Medium for the numbers of the pose, which are those of the idle clip; the pose of the release frame itself shifts them, and a build takes them from the posed frame anyway.
5. Resolved: position of emit point 0 for the bolt: 0.83 to the side, 1.64 up and 1.68 in front of the feet on the release tick (Distances and ranged reach).


## Minion Corps B: casters and heavies

Four kinds: the Minion Wizard (monster type 83, rows 211 to 216), the Minion Magician (type 81, rows 197 to 202), the Minion Artillery (type 77, rows 162 to 167) and the Dark Knight (type 64 variant 0, row 139). All are class-17 common enemies and follow SPEC-0038 (think loop, pre-step, notice, attack choosers, sequencer, counter choice, take-hit hook, death hook). Two warnings first. The six Wizard rows and the six Magician rows are not element variants of one enemy: each row has its own attack slots, and the Wizard rows differ in what they cast (a summoner, a fire-patch lobber, a homing shot, a stunning guard, a ghost, a curse-bolt healer), so the Wizard section has a per-row guide. The Artillery and Dark Knight rows do share one design per kind and differ by element only. Confidence: High for row values, clips, attack arithmetic, gate ticks and the hidden rule; High for the caster map-search spells and the start-state behaviours; High for weapon contact and the Artillery's lunge reach; Medium for the flyer reaction wait. All times are ticks (60 per second). "c" is the tick on which an attack is chosen, "s" the tick on which the sequencer requests its first clip (s = c + 1 for a slot whose first phase needs no approach), and "s + j" means j ticks after a clip request (the tick a gate or an event window is seen by the behaviour step, SPEC-0038 Behavior 13).

### Placements and start states (in play, all four kinds)

Counts are placements the player can meet (confirmed or plausibly loaded); cut placements (test block, never-loaded regions) are left out: Wizard 10 (four each of rows 213 and 216 in one Illusen's Glade region set, one of row 211 in a Root Cellar region and one in the test block), Artillery 1, Magician 1, Dark Knight 2. The Wizard, Magician and Artillery are never summon-reserved; their records are streamed in by distance like any other enemy.

| Kind | Placements | State 0 | State 5 (wander) | State 6 (patrol) | State 7 (sentry) | State 8 (hidden) |
|---|---|---|---|---|---|---|
| Wizard | 56 (row 211: 14, 212: 3, 213: 14, 214: 3, 215: 3, 216: 19) | 0 | 10 | 4 | 11 | 31 |
| Magician | 49 (row 197: 7, 198: 7, 199: 13, 200: 4, 201: 6, 202: 12) | 2 | 8 | 2 | 21 | 16 |
| Artillery | 28 (row 162: 8, 163: 11, 164: 1, 165: 5, 166: 2, 167: 1) | 1 | 4 | 0 | 13 | 10 |
| Dark Knight | 42 (row 139) | 1 | 18 | 17 | 6 | 0 |

Main places (default state in brackets). Wizard: Meridell Village 11 (8), Heroes Rest 9 (7), Illusen's Glade 8 (5: 4, 6: 2, 7: 1, 8: 1), Meridell Plains 6 (5: 3, 6: 1, 8: 2), Coliseum-area wave regions 5 (8), Shadowglen Woods 4, Money District 3 (8), Park District 3 (8), Arena District 2 (8). Magician: Market Town 8 (7: 7, 8: 1), Fyora's Palace 8 (7: 5, 8: 2, 0: 1), Arena District 6 (8: 5, 6: 1), Fyora's Palace Gardens 5 (5), Black Keep Grounds 4 (7: 3, 8: 1), Fyora's Library 4 (7), Money District 3 (8), Western Brightvale 3, Meridell Outskirts 3, Coliseum-area wave regions 2 (8). Artillery: Bazaar District 6 (8), Meridell Outskirts 5 (5: 2, 7: 1, 8: 2), Steppe Plateau 4 (7), Heroes Rest 4 (7), Meridell Plains 3 (7: 2, 8: 1), Farm Road 1 (8), Fyora's Palace 1 (0). Dark Knight: one pack of 12 (5, wander over a 90-unit square), Market Town 11 (6: 10, 7: 1), Black Keep Grounds 10 (6: 5, 7: 3, 5: 2), Meridell Village 5 (5: 4, 0: 1), Crossroads 3 (7: 2, 6: 1), pack 1122 1 (6).

Spawn record values that drive the states (record offsets, SPEC-0006; meanings in the field rules of the Minion Corps A and Road and Ridge Brigands sections):
- State 5 wander: side R at +0xBC; pause range +0xC0 to +0xC4, percent +0xC8. Wizard: R 50 on 5 records, 20, 30, 100 and 0 (whole navmesh) on one each, one with pause 120 to 480 at 15 percent, the rest never pause. Magician: R 10 with pause 90 to 150 at 50 percent on 5, R 100 on 2, R 20 on 1. Artillery: R 50 (2), 100 (1), 0 (1), no pauses. Dark Knight: R 90 on 12 (no pause), R 15 with pause 120 to 480 at 25 percent (2), R 40 with 0 to 120 at 50 and 60 to 300 at 25, R 20 with 120 to 240 at 25, R 20 with no pause.
- State 6 patrol: path index +0xB8, loop mode +0xBC (0 loop, other back-and-forth), point pause +0xC4 to +0xC8. Wizard: path 4 back-and-forth with no pause (2), path 11 pause 120 to 480, path 7 pause 60 to 150. Magician: path 1 (no pause) and path 0 pause 60 to 240. Dark Knight: 17 patrol records on 15 path indices (0, 2 to 5 and 9 to 18), pauses of 50 to 300 ticks at the points (one record has none), 5 records loop and 12 walk back and forth.
- State 7 sentry: +0xC4 zero on every Wizard and Magician record (they fidget at home), nonzero on 6 of 13 Artillery records and 2 of 6 Dark Knight records (they hold the placed facing).
- State 8 hidden: emerge distance +0xC0, cue word +0xC4 (only decides the sound sting of an alarm wake; these kinds are hidden by Display anyway), selector +0xC8 always 0. Wizard: 100 (11), 10 (6), 40 (5, cue 1), 15 (5), 30 (2), 20 (2), and one of the 15s also has cue 1. Magician: 20 (5), 10 (3), 40 (4, two with cue 1), 15 (2), 30 (1), 1 (1). Artillery: 20 (5), 100 (2), 200 (1), 30 (1), 0 (1, woken only by its alarm group).
- Alarm groups (+0xB7, 255 = none): Wizard 22 of 56 records use groups 1 to 10 (1 to 4, 6 to 8 and 10 occur); Magician 25 of 49 (1 to 10); Artillery 15 of 28 (1 to 7); Dark Knight 17 of 42 (1 to 3, 5 to 11; group 11 occurs only here). Drop ordinal (+0xB0) is -1 (no placement drop) on 28 of 56 Wizards, 13 of 49 Magicians, 13 of 28 Artillery and 14 of 42 Dark Knights. None of the four rows steals.

### Shared rules for the hidden-start kinds (Wizard, Magician, Artillery)

These three rows have Display in default 0 (the Dark Knight has 1). The hidden rule, the start through state 23, the false start (look clip, lose-interest clip, back to the default state), the decloak through state 21 and the alarm-group behaviour are exactly those of the Minion Corps A section ("Shared rules for the four minion kinds"); only the numbers differ and are given per kind below. The points a port must keep:

1. A hidden enemy (class state equal to its default-state word, or state 21 until its decloak clip 82 starts) is not drawn, not hittable and not auto-targetable. It casts no map-search spell while it stands in its default state; the search is not blocked in state 21, so a still invisible caster there can cast (the code tests only the default state). It still runs the notice check every tick of its awareness cycle.
2. A pass of the notice check in state 5, 6 or 7 enters state 21 (not state 2) and the state-21 handler repeats the check on the same tick with fresh rolls. A second pass requests the decloak clip 82 and the enemy goes to agro when that clip passes its gate; a failed second pass starts the look clip (ids 147 for flyers, 16 on the ground) and then the lose-interest clip (148, 17), after which the enemy runs the setter with 0 (state 23, clip 81, then the default state). A pass during the look or lose-interest clip still leads to clip 82.
3. State 8 enemies wake only by the emerge distance (scaled by F1 of the hero's action state: 0.7 standing, 0.75 slow walk, 1.5 walk, 1.75 run) or by their alarm group (a hit or a script call also moves them; a flagged socializer can be pulled out into a chat without waking, SPEC-0038 Behavior 40). A distance wake plays the emerge clip (flyers 165, ground 10) and goes to agro when it passes its gate. An alarm wake asks only for id 10: the Artillery plays it; every Magician and the Wizards whose table lacks id 10 go to agro on that tick with no emerge clip. Emerge distance 0 never wakes by distance.
4. A hit while 82, 81 or any non-hidden non-agro state plays is a normal hit: doubled damage, agro, hit reaction. A hidden enemy cannot be hit. An enemy whose default word is 8 stays hidden (not drawn, not hittable, not auto-targetable) for the whole state-8 emerge clip, a distance wake or an alarm wake alike, because its class state still equals the default word until agro (High); it first appears on the tick it enters agro. Only the Tattered Cloak or the invisibility-off command shows it earlier.
5. Every exit from agro (leash 181 ticks without a route while the walk waypoint is 15.0 or more from the hero, lost-sight search above 120 ticks, victory pose) passes through state 23 (clip 81, visible and hittable) and then the default state.
6. Group alarm: a group member entering agro (including re-entering it after a map-search cast) broadcasts; members in states 0, 3, 5, 6, 7 and 14 go to state 21 at their next group check (0 to 46 ticks later), members in state 8 are woken as in item 3 (id 10, or straight to agro).

Per-kind numbers for the notice and decloak chain (rows within a kind differ only where stated; "gate" = the tick j after the request at which progress reaches 0.99, SPEC-0005):

| Item | Wizard | Magician | Artillery |
|---|---|---|---|
| Awareness (roll A at most) | 100 | 90 | 75 |
| Awareness timer, cycle length | 50, 52 ticks | 60, 62 | 60, 62 |
| View cosine (half the chance outside) | 0.92388 | 0.707 | 0.92388 |
| Notice range near, far (unscaled) | 10, 20 | 3.5, 50 | 3.5, 200 |
| Chance at near end, at far end | 50, 100 (row 212: 90) | 70, 50 | 80, 30 |
| Sees through walls (always has line of sight) | no | yes | no |
| Standing hero (F1 0.7): always noticed inside, never beyond | 7, 14 | 2.45, 35 | 2.45, 140 |
| Look clip, gate | 147: clip 28, 65 keys, 256 | 147: clip 22, 60 keys, 236 | 16: clip 26, 45 keys, 176 |
| Lose-interest clip, gate | 148: clip 26, 18 keys, 69 | 148: clip 20, 30 keys, 116 | 17: clip 24, 38 keys, 148 |
| Decloak clip 82, gate | clip 6, 35 keys, 136 | clip 6, 23 keys, 89 | clip 2, 24 keys, 93 |
| Emerge clip (state 8), gate | 165: clip 13, 30 keys, 116 | 165: clip 6, 89 | 10: clip 2, 93 |
| State 23 clip 81, gate | clip 30, 23 keys, 89 | clip 30, 17 keys, 65 | clip 14, 10 keys, 37 |
| Alarm clip 18 (149 flyers) | absent | clip 6 (replaced next tick) | clip 2 (replaced next tick) |
| First agro choice after the decloak request | request + 136 + 2 | + 89 + 2 | + 93 + 2 |

The chance of one notice check passing is P(roll A) x P(roll B below the chance), where the chance is interpolated linearly between the near and far values over the unscaled range, and halved outside the view cone: for a standing hero in the cone, Wizard at 10 units 0.49, at 12 units 0.59, at 14 units 0.69, inside 7 units 1.0; Magician at 10 units 0.9 x 0.67 = 0.60, at 30 units 0.9 x 0.58 = 0.52, inside 2.45 units 0.9; Artillery at 20 units 0.75 x 0.75 = 0.56, at 60 units 0.75 x 0.65 = 0.49, at 100 units 0.75 x 0.55 = 0.41, inside 2.45 units 0.75. A walking hero (F1 1.5) or running hero (1.75) widens the far edge to 1.5 and 1.75 times the unscaled far range.

#### Flyer rules (Wizard and Magician: Can fly 2, always airborne)

- Gait ids for flyers: wander 98, patrol 99, named-target walk 100, sentry stand 144 and fidget 145, patrol fidget 142, keep-distance forward 107, back 108, hold 156, melee dodge 140, missile dodge 138 or 139, hit reaction 152 (kind 6) or 76 (kind 7), death 153, victory pose 163. A flyer moves by the root travel of its clip plus the row speed: 2 x flying idle velocity outside agro and 2 x flying agro velocity in agro (Wizard 1.8 and 1.8, Magician 1.0 and 2.0 units per second), along the class axis of the animation being played.
- Height (corrected, movement pass): both kinds are Can Fly 2, so the goal height, set whenever a walk target is set, is the hero's own height, lowered to the ground under the goal plus the row's maximum fly height (+0xB4, 20.0 for both kinds) when it is higher than that; there is no 0.2 x distance term and no 2.0 floor (those belong to Can Fly 1 rows). The home point's height replaces it only while the enemy sits in state 8's waiting sub-state. The height moves at most 0.1 per tick toward the goal and a hold sub-state keeps the last goal. Can Fly 2 rows keep gravity (SPEC-0040 Behavior 14D item 7), so a Wizard or Magician fights at about the hero's foot height, within a few tenths of a unit of the ground when both stand on the same floor, and rises only toward a hero standing higher (at 6 units per second, against gravity). The earlier text (hovering 3 to 8 units above the hero) applied the Can Fly 1 rule and was wrong.
- Attack-slot trigger specials: the airborne-only special (1) is a can-fly-1 test, so a Can fly 2 row never passes it, and the grounded-only special (2) always passes for a Can fly 2 row. A Wizard or Magician slot carrying special 1 would stay closed for ever, and one carrying special 2 would be open on every tick.
- The flyer test is true for both kinds, so death plays 153 (not 58), the death hook never grounds them (that applies to Can fly 1 only) and the corpse does not sink.

#### Map-search spells (Magician rows 197 to 199 and 201; Wizard rows 213 and 216)

These rows carry a map-search flag and cast support spells on other characters while they are awake. The pre-step runs the search every tick for an enemy whose row has the flag, in every class state except: state 11 outer (confused), state 18 itself, a Display-0 enemy standing in its default state (hidden), and any tick on which its own search cooldown is positive. Each cast:

1. Candidate pick. The enemy scans the list of active region characters (not itself) and keeps the ones that pass the type's filters: within the row's search distance of the caster (the same distance lane as the notice check), for types 3, 4, 5 and 7 not under status 4 (strength; the one status tested), not hidden, not script-held, not townsfolk, not the active petpet or a petpet-keyed character, not one of a short list of excluded character keys (the minion kinds' own keys 2831 to 2837, 2851 to 2857, 2862, 2863, 2871, 2874 to 2877, and the keys 1362, 1364 and 1365; on disc 1362 is one Minion Magician placement, 1364 two Minion Wizard placements and 1365 one Flying Minion placement; the key is the placement record's own key number, High) and, for type 6 only, wounded (current HP below maximum). Their sight lines from the caster must not be blocked (SPEC-0038 Behavior 43). One of at most ten eligible characters is picked at random. Apart from these tests there is no allegiance test: enemies and other creatures are candidates. The hero is never a candidate.
2. Gate. A roll int[1, 100] must be below the row's map-search chance (Magician 25 percent per tick, Wizard 213 100 percent; Wizard 216 has no roll but needs the caster itself wounded), and the caster's recovery countdown must be 0 (it is 0 while an attack runs, so a cast can interrupt a wind-up).
3. Cast. The enemy enters class state 18 and draws its search cooldown (Magician int[120, 300], Wizard 213 int[300, 600], Wizard 216 int[120, 300]) at once. State 18 requests animation 137 and plays it to its gate (Magician: clip 8, 12 keys, gate 45, event bit 0x20 first seen at j = 4, so the spell leaves 4 ticks after the request; Wizard 213: clip 8, 86 keys at speed byte 1, gate 170, event first seen at j = 108 (on the sub-part and face clips; the body clip's comes at 110); Wizard 216: clip 12, 36 keys at speed byte 1, gate 71, event at j = 20 (body clip 22); the other Wizard rows map 137 to a 65-key clip with no event, which their missing map-search flag never plays), aims at the target with weight 0.1, fires its spell once, on the first tick any of its three clips shows event bit 0x20, and when the clip passes its gate draws a recovery countdown and runs the setter with 19 (agro). That setter clears the recovery countdown and all four attack cooldowns, restarts the outer sub-state at 0, and re-broadcasts the alarm group. So no recovery wait follows a cast: with T the tick of that setter, T + 1 is the set-up tick of agro (outer sub-state 0, in which no normal attack is chosen) and the first normal attack choice is on T + 2 (High). A caster that cast from a non-agro state (state 21, 23, 2, 3) enters agro without having seen the hero.
4. Spell. A projectile (kind by type, speed 1.0 unit per tick, lifetime distance + 5 ticks, damage 0, radius 1.0) flies from the caster's launch point to the target's position + 1.5 up and touches only that target (type 7, row 216, is the exception: its spell starts at the target and flies toward the caster, see that row). Contact effects, by the type of the row: type 3 (row 197) status 4 strength for 60 s (enemy damage times 1.5); type 4 (row 198) status 11 (poison attack) for 30 s; type 5 (row 201) status 5 speed for 60 s; type 6 (row 199) target HP set to its maximum (candidates must be wounded); type 8 (Wizard 213) the target's variant becomes a random whole number 0 to 5, its monster row is chosen again and a colour preset is loaded (High: from then on every row value read during play, such as element, status, damage and timers, comes from the new row, while the current and the maximum HP, which were copied from the row at the bind, stay as they were); type 7 (Wizard 216) see that row. Status filter: types 3, 4, 5 and 7 skip a candidate whose status 4 (strength) is active, and no other status or animation is tested, so a poison-attack or speed cast can pick an ally that already has that status; types 6 and 8 have no status filter.
5. A caster that is hit while in state 18 takes doubled damage and the hit sends it to agro at once, ending the cast (state 18 is not state 19, so the take-hit hook treats it like any non-agro state).

The Magician rows 200 and 202 and the Wizard rows 211, 212, 214 and 215 have no map-search flag.

### Minion Wizard (rows 211 to 216)

**Player's answer (R-0149).** It never closes in and never gives up its hold of 25 to 60 units, so beat it with shots or swings timed to its dodge: each dodge (57 ticks melee, 61 missile) is followed by 0 to 60 open ticks in which everything lands, and its melee dodge is off while it stands still in its strike states (SPEC-0038 Behavior 44).

Six rows, one rig (monster type 83, variants 0 to 5, name "Minion Wizard"), one body of rules, six different weapons. Records: 56 in play (row 211 14, 212 3, 213 14, 214 3, 215 3, 216 19). Every row table in play has the same 166 entries for the flyer ids used here; the rows differ in which attack ids are mapped (below).

#### Identity and tunables (all six rows unless a row is named)

| Item | Value |
|---|---|
| Class, approach | Class 17; approach 3 (keep distance); Can fly 2 (always flying) |
| Hit points, body | 200; radius 1.75, height 6.0, weight 5.5; hostile; Display in default 0 (invisible kind); attack-manager weight 12 but approach 3 never waits in line |
| Element T and name | Row 211 T 1 (fire), 212 T 2, 213 T 3, 214 T 4, 215 T 5, 216 T 6. T sets the damage element and the hero status of the row's own statuses |
| Flight | Idle velocity 0.9, agro velocity 0.9 (1.8 units per second on top of root travel); maximum fly height 20.0; hold aim weight (flying) 0.7 |
| Notice | Awareness 100, timer 50 (cycle 52 ticks), view cosine 0.92388, range 10 to 20, chance 50 at 10 and 100 at 20 (row 212: 90 at 20), no line-of-sight flag, search timer 60 to 240 (unused: state 21 does not draw it) |
| Agro bands | Hold between 25.0 and 60.0; desired distance 25 + 35 f, f from 0.20 to 0.80 (32.0 to 53.0), redrawn after every normal attack choice; retreat when below 20.0, retreat distance drawn in 20.0 to 25.0 |
| Recovery after an attack | int[30, 60] ticks |
| Missile defence | Hold 60 ticks, dodge chance 60 (59 of 100), block 0 (row 214: block 50, 49 of 100 on the later roll) |
| Melee defence | Dodge 90 for quick, normal and heavy swings (89 of 100); block 0 (row 214: 100, 85, 75 for quick, normal, heavy, the roll passing at or below); defence timer after a defence int[0, 60]; row 214 Blocking Angle 0.9914 (others 0.92388, never in a block state) |
| Hit reaction | Flying hit value 1: kind 7 (animation 76; the rig has no clip for 76 or 74, so clip 0 plays) |
| Death | Flyer: animation 153 = clip 17 (70 keys at speed byte 1, gate 138); the corpse is gone 180 ticks after the clip passes progress 0.95 (about tick 132 after death), so about 313 ticks; the corpse does not sink |
| Other | No steal, no knockback on the hero (projectile knockback is not applied), weapon volumes of radius 1.0 and height 1.0 (never used: no melee slot). Footstep shake and rumble 0 |

#### The six rows (attack slots; slots are tested from the highest slot down, so slot 1 first)

All slots are missile slots (type 1), spawn count 1 or more, orient flag 0, speed words 1.0, and none has a counter except where stated. Slot ids: slot 0 uses animation ids 33 to 37, slot 1 uses 38 to 42; only the strike id (B) is mapped on every row (no wind-up, follow-through, blocked or recovery clips: those phases are skipped in the same tick). Strike clips are one-shot at speed byte 1 (0.5 keys per tick, 2 ticks per key). "Release j" is the tick j after the B request on which the spawn event (event bit 0x20 of the clip frame) is seen; one projectile leaves per separate event window, up to the slot's spawn count.

| Row | Slot | Role | Band (strict), chance, arc | Cooldown | B clip, gate, release j | Projectile | Status on hero |
|---|---|---|---|---|---|---|---|
| 211 | 1 | Fire patches | 10 to 60, 75, 0.0 | int[300, 480] | 39 = clip 7 (86 keys), 170; 108 only | 1 lobbed shot (flight mode 1; the row asks for 4, see the release note below), damage 5, launch speed 4.0 per tick at 60 units falling to 0.04 at 10 units, scatter U[0, 10] (+5 outside the camera cone), landing area radius 5.0 for 600 ticks (pulses of 5 on L + 61, L + 121, ..., up to 9 pulses while the hero is inside the radius and on the ground) | 7 fire, 100 percent per pulse, 30 to 60 s |
| 211 | 0 | Summon Grunts | 10 to 60, 50, 0.0 | int[180, 300] | 34 = clip 10 (41 keys), 81; 48 | Lobbed summon of key 2844 (Minion Grunt row 183), launch speed 1.0 per tick at the hero's position, live cap 4 | none |
| 212 | 1 | Poison orb | 0 to 100, 100, 0.0 | int[180, 300] | 39 = clip 11 (96 keys), 190; 156 | 1 straight shot, damage 1, speed 0.06 per tick (3.6 per second), radius 1.5, lifetime 1666 ticks | 2 poison, 100 percent, 30 to 60 s |
| 212 | 0 | Bolt | 0 to 100, 100, 0.9914 | int[300, 600] | 34 = clip 8 (86 keys), 170; 108 | 1 straight shot, damage 5, speed 3.0, radius 0.5, lifetime 33 | none (the slot's mote-drain flag is not read by a missile) |
| 213 | 1 | Homing shot | 0 to 100, 100, 0.0 | int[30, 300] | 39 = clip 12 (36 keys), 71; 20 only | 1 homing shot (flight mode 2; the row asks for 5, see the release note below) from the second emit point, damage 10, launch speed 1.0, radius 0.5, spin 5.0, lifetime 200 | none |
| 214 | 1 | Stun bolt | 0 to 100, 100, 0.0 | int[180, 300] | 39 = clip 8 (86 keys), 170; 108 | 1 straight shot, damage 10, speed 2.0, radius 0.5, lifetime 50 | 0 stun, 100 percent, int[380, 460] / 60 = 6 or 7 s |
| 215 | 1 | Slow patches (ghost) | 10 to 60, 75, 0.0 | int[300, 480] | 39 = clip 7 (86 keys), 170; 108 only | 1 lobbed shot (the row asks for 4), damage 2, launch speed 0.5 per tick at 60 units falling to 0.02 at 10, scatter U[0, 10], area radius 5.0 for 600 ticks (pulses of 2 on L + 61, L + 121, ..., up to 9 pulses while the hero is inside the radius and on the ground) | 3 slow, 100 percent per pulse, 30 to 60 s |
| 216 | 1 | Curse bolt | 0 to 100, 100, 0.0 | int[30, 300] | 39 = clip 8 (86 keys), 170; 108 | 1 straight shot, damage 10, speed 2.0, radius 0.5, lifetime 50 | 1 curse, 100 percent, 30 to 60 s |

**Release note: the volleys of rows 211, 213 and 215 fire one shot (High, from the game code and the disc clips; surprising).** A strike request starts three clips together, body, sub-part and face, and the release test passes while any of them shows the release bit (SPEC-0036, Hit detection; the same query serves every character). The sequencer fires one shot when the test first passes and then waits until the test fails on some tick before it fires again. The Wizard's body clip has separate one-key windows with gaps (ticks 110, 114, 118 and 122 on rows 211 and 215; 22, 26, 30, 34 and 38 on row 213), but the sub-part clip has half as many keys at half the rate and shows the bit without a gap: ticks 108 to 123 on rows 211 and 215, ticks 20 to 39 on row 213. The gaps are covered, so the test never fails between the shots and only the first shot leaves, on tick 108 or 20. The Wizard then keeps turning to the hero with its aim weight until the clip passes its gate (170 or 71) and the attack ends on the same tick as a complete volley would. The single-shot casts leave 2 ticks earlier than the body clip alone says for the same reason; only the poison orb of row 212 is unchanged. No other common enemy's volley is affected.

Row 213 also carries map-search type 8 (polymorph; distance 200, chance 100, cooldown int[300, 600]) and row 216 type 7 (below), with the support-spell rules of the shared section. Row 214 has the counter: slot 1 trigger 6 (own hit reaction) chance 75. The slot cooldowns are drawn at the choice and again at the end path (restarting when the attack ends).

Row 216's map-search spell (type 7): it runs only while the caster itself is wounded (current HP below maximum) and needs no chance roll. At the build tick the caster deals its own missing HP (maximum minus current) to the picked target as plain damage (High: the damage is the shared plain HP subtraction, not the take-hit hook, so there is no doubling, no alert and no agro change; when it reaches 0 the death hook runs), and the spell then sets the target's HP to its maximum on contact. The spell starts at the target's own position + 1.5 up and flies toward the caster's position + 1.5 up at 1.0 per tick, still testing only the target, so it touches the target as it leaves him and nothing is seen to fly from the caster to the target (High for the start point and direction). With no free projectile slot neither the damage nor the spell happens. The caster's own HP is not changed. A target whose HP is at or below the caster's missing HP dies at the build tick (death hook, drops), so a Wizard (200 HP) that has lost 40 HP kills a full-health Archer, 50 a Grunt and 100 a Warrior; any other target ends at full health. The picker skips a candidate whose status 4 (strength) is active and does not ask whether the candidate is wounded.

Hero-status roll for projectiles: a random integer 0 to 100 at most the chance, so 100 percent means every hit applies the status (status 0, stun, is skipped while a stun is already active). A projectile deals damage first, then the status; the area shots (rows 211 and 215) roll the status on every pulse.

#### Animation ids and clips (flyer ids; the same for every row except the attack and cast ids above)

| Id | Use | Clip |
|---|---|---|
| 0, 97 | idle pick | clip 0 (30 keys, loops); fidget ids 115 to 119 absent |
| 98, 99, 100 | wander, patrol, named-target walk | clip 25 (30 keys, loops, 2.51 units per second root travel) |
| 107 | keep-distance forward, retreat | clip 1 (10 keys at speed byte 1, loops, root travel 45.0 per second; with the row speed 46.8 per second) |
| 108 | back off | clip 2 (10 keys, loops, root -15.0 per second; with the row speed -16.8) |
| 156 | hold | clip 4 (30 keys, loops) |
| 144, 145 | sentry stand, sentry fidget | clip 24 (30 keys, loops), clip 20 (60 keys, gate 236) |
| 142 | patrol hold fidget | clip 23 (60 keys, gate 236) |
| 138, 139 | missile dodge | clip 19 (31 keys at speed byte 1, gate 61, sideways 12.1 per second) |
| 140 | melee dodge | clip 18 (15 keys, gate 57, backward 13.9 per second) |
| 153 (58) | death | clip 17 (70 keys at speed byte 1, gate 138, backward 6.4 per second) |
| 147, 148 | look, lose interest | clips 28 (65 keys, gate 256) and 26 (18 keys, gate 69) |
| 82, 165 | decloak, emerge | clip 6 (35 keys, gate 136), clip 13 (30 keys, gate 116) |
| 81 | state 23 | clip 30 (23 keys, gate 89) |
| 163 | victory pose | clip 15 (40 keys, gate 156) |
| 76, 74, 149, 56, 150, 151 | hit kind 7, its follow-up, alert, block | 76, 74 and 149 are absent; every row maps 150 and 151 to clip 14, a 1-key pose, and only row 214 also maps 56 to it |

#### Sounds, clip effects and the look of the shots

Block 383 (High), the same for every row except where a row is named:

- 82 -> 9 (appears); 138, 139 and 140 -> 1 (dodge); 153 -> 4 (dies), but row 213 dies with the dodge cue 1; 165 (the emerge of state 8) -> 0 on rows 212, 215 and 216 and silent on rows 211, 213 and 214.
- Casts: 39 -> 5 (volley) on rows 211 and 215, 6 (bolt) on rows 212, 214 and 216, 7 on row 213; 34 -> 5 on row 211 (the summon) and 6 on row 212; the support cast 137 -> 6 on row 213 and 7 on row 216.
- No cry when hit: the hurt cue 3 belongs to id 152, but a struck Wizard asks for id 76, which its table lacks. Flying, holding, looking and the victory pose are silent. The row 211 Wizard of one region that is not in play (archive 949) has a table with no cue and no clip effect on any of these ids.
- Clip effects at attachment point 7 (root): 82: 1646 for the whole clip; 81: 1654 at 0.83; the death 153: 1623 (row 211), 1625 (212), 1628 (213), 1624 (214), 1626 (215), all at 0.90, and 1627 at 0.25 (row 216). A few regions carry tables without the entries (one record or two each). No cast clip has an effect of its own: the spell shows only when it leaves.

| Row, slot | In flight | Ends on the ground or world | Hits the hero | Blocked or reflected |
|---|---|---|---|---|
| 211, 1 (fire lobs) | the ribbon only | 1629 | 1629 | 984 |
| 211, 0 (summon) | 2127 | 412 | cannot hit | - |
| 212, 1 (poison orb) | 1633 | 1399 | 1399 | 1399 |
| 212, 0 (bolt) | 1400 | 1399 | 1399 | 1399 |
| 213, 1 (homing) | 1639 | 988 | 995 | 981 |
| 214, 1 (stun bolt) | 433 and 434 | 999 | 999 | 985 |
| 215, 1 (slow lobs) | 544 | 1635 | 989 | none |
| 216, 1 (curse bolt) | 1637 | 1627 | 1627 | 1627 |
| 213 and 216, support spell | 2125 and 2124 | 412 | never touches him (412 on its target) | - |

No shot has a model part or an expiry effect. The summon's effects are fixed by its kind: the effect words of row 211 slot 0 are not used. The ribbon of every shot covers its last 8 ticks of flight: 24 units behind row 212's bolt, 16 behind the bolts of rows 214 and 216, 8 behind the homing shots, the summon and the support spells, and only 0.5 behind the poison orb. For the landed patches of rows 211 and 215 the effect of the landing is all that marks the 5.0 radius.

#### Start, wake, per-tick order

Start and wake are the shared rules above with the Wizard column of the notice table. A Wizard in states 5, 6 and 7 is hidden; the first thing the player sees is clip 82 (35 keys, a 136-tick appear). Agro runs the standard order (SPEC-0038 Behavior 44): recovery countdown, missile defence, melee defence, lost-sight test, normal attack choice, counter choice, distance-hide gate (off), outer switch, leash. The outer switch starts at outer 0 (set-up) and moves to outer 3 (keep distance). The map search of the shared section also runs in the pre-step.

#### State table (agro)

| State | Action id and clip | Keys | Gate and exits |
|---|---|---|---|
| Set-up (outer 0) | agro idle pick 141 (Can fly 2) -> clip 4 (the hold clip) | 30, loops | one tick, then outer 3 inner 4 |
| Hold (inner 4) | 156 -> clip 4 | 30, loops | d > 60 gives approach; d < 25 gives back off |
| Approach (inner 3) | 107 -> clip 1 | 10, loops | 46.8 per second (0.78 per tick) toward the hero; ends when d < desired (32 to 53) |
| Back off (inner 5) | 108 -> clip 2 | 10, loops | 16.8 per second (0.28 per tick) toward the point 60 from the hero; ends when d > desired; d < 20 gives retreat |
| Retreat (inner 6) | 107 -> clip 1 | 10, loops | 46.8 per second away (steers to hero - dir x 27, facing away); ends when d is at least the drawn retreat distance (20 to 25) |
| Attack (outer 2) | the row's B id | per row table | missile slot: sequencer state 0 goes to state 1 at once, state 1 requests B (no wind-up) and enters state 2 on the same tick (s = c + 1); shots at s + release j; the shot counter reaches the spawn count or B passes its gate, then state 3 (no C), state 5 (no E), end path at gate + 1 |
| Melee dodge (outer 5) | 140 -> clip 18 | 15 | gate 57, then the defence exit (outer 0, base state 1, hold int[0, 60]) |
| Missile dodge (outer 6) | 138 or 139 -> clip 19 | 31 | gate 61, then the defence exit |
| Melee block (outer 7, row 214 only) | 56 -> clip 14, base state 20 | 1 | while the hero swings; then the defence exit |
| Missile block (outer 8, row 214 only) | 56 -> clip 14 | 1 | while a hero shot is live |
| Hit reaction kind 7 (outer 10) | 76 -> clip 0 | 30 | see Hit and hurt windows |
| Cast (class state 18) | 137 -> clip per row | per row | map-search rows only; setter 19 at the gate |
| Victory pose (state 10) | 163 -> clip 15 | 40 | gate 156, then the default state |
| Dead | 153 -> clip 17 | 70 | plays once |

#### Attack chooser

Each agro tick while the hero is attackable, the recovery countdown is below 1 and the outer sub-state is 1, 3, 4 or 11: slot 1 first, then slot 0 where the row has it (rows 211 and 212). A slot passes when its cooldown is below 1, d is inside its band (strict), the facing dot is above its arc (0.0 means in front of the Wizard; row 212's bolt needs 0.9914, 7.5 degrees) and the roll int[1, 100] is below the chance (74 of 100 for chance 75, 49 of 100 for 50, 99 of 100 for 100). A missile slot needs no route. Row 211: fire first, so a tick with both off cooldown starts fire 74 percent, summon 13 percent (0.26 x 0.49); with fire on cooldown the summon 49 percent per tick. The summon slot also needs fewer than 4 counted Grunts bound to this Wizard as their summoner; a dead Grunt still counts until its corpse is released (about 37 ticks after its death, death timer 1). Only characters with an entity id below the number of loaded character objects are counted (SPEC-0038 Behavior 47, item 8, with a table by place), and at most places the reserved Grunts lie above it: at 942, 913, 1204, 1234, 1351, 1380 and 1390 no Grunt is ever counted, at 1385 they are counted only while 1390 is loaded too, and at 1364 only the records with ids 5 to 8 and 18 are. Where none is counted the Wizard goes on choosing the summon with four Grunts out, and those shots raise nothing, because each reserved record can be bound only once at a time (High for the ids; Medium for the regions loaded together). Rows 213 and 216 have cooldowns of only 30 to 300, so they attack again as soon as their recovery (30 to 60) and cooldown (re-drawn at the end path) allow. After a choice the cooldown is drawn and the desired distance is redrawn. The sequencer cannot aim at weight 1.0 (orient flag 0), but state 2 aims at the hero every tick with the row's hold aim weight 0.7; projectile directions come from the emit point to the hero's position at the release tick anyway.

#### Movement

Keep-distance archetype with the flyer gaits (shared section): approach at 46.8 per second when d is above 60, back off at 16.8 per second when below 25, retreat at 46.8 per second when below 20, hold in between, so a Wizard never closes inside 25 on its own and out-runs any hero. It flies level with the hero's feet (Can Fly 2 height rule, corrected in the shared section; it does not hover 5 to 12 units above the hero). A Wizard that reaches the leash (no route for 181 ticks) goes home; a hero in the open is fought indefinitely.

Movement table (rows 211 to 216; row flying velocity 0.9 idle and agro, so the row term is 1.8 per second; Can Fly 2; radius 1.75):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home | root + row | 98 or 99 (30) | 0.0718 | 4.31 (2.51 + 1.8) | steer | arrival 0.5, notice |
| Approach (inner 3), d above 60 | root + row | 107 (10, S1) | 0.780 | 46.82 (45.02 + 1.8) | steer | d below the drawn desired 32 to 53 |
| Hold (inner 4), 25 to 60 | none | 156 | 0 | 0 | aim 0.25 then 0.7 (effective 0.775) | d above 60, below 25, below 20 |
| Back off (inner 5), below 25 | root + row, facing away from the point steered to | 108 (10) | 0.280 backward | 16.81 | steer, back gait | d above desired |
| Retreat (inner 6), below 20 | root + row, back to the hero | 107 (10, S1) | 0.780 | 46.82 | steer | d at least the retreat draw 20 to 25 |
| Cast (sequencer) | root | slot clips; row 211's have no root, the 86-key cast clip of rows 212, 214 and 216 creeps 9.1 forward over its 172 ticks | 0 to 0.053 | 0 to 3.2 | aim (sequencer) | gate |
| Hit (reaction kind 7, flying-hit value 1) | none | 76 missing: clip 0, no root | 0 | 0 | snap to attacker | ground gap at most 2.0, then outer 0 |
| Dodge 138 / 139, 140 | root | 138/139 (31, S1), 140 (15) | | side 12.48 over 62 ticks; back 13.73 over 60 | as dodge | gate |
| Confused (outer 11) | row only | 69 missing: clip 0, no root | 0.030 | 1.8 forward, or backward after a back-off | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root (held) | 153 = clip 17 (70, S1), constant -0.214 per key | 0.107 during the clip, then 0.214 held | 6.4, then 12.8 | facing kept | disappear timer 180 ticks; a flying corpse does not sink |

The Wizard has no ground gaits (ids 2, 4 and 21 to 32 are missing), so every ground request plays clip 0 (no root). Its corpse drifts backward 14.98 units during the death clip and then slides at the doubled last key until the navmesh border or its release (SPEC-0038 Behavior 51 item 15).

#### Hit and hurt windows

- Shots leave on the release ticks of the table; the first contact on a hero standing 30 units away is 11 ticks after release for the 2.0 bolts of rows 214 and 216 and 7 ticks for the 3.0 bolt of row 212 (their emit point is 6.1 in front: the clip has carried the Wizard 2.88 forward by then), 24 ticks for the homing shot of row 213, or 411 ticks (the poison orb, 0.06 per tick, not a practical threat for a moving hero); per-row figures are in Distances and ranged reach. Lobbed patches (rows 211 and 215) fly the ballistic arc of SPEC-0038 Behavior 13: for a hero 30 units away and a launch speed ramp u = 1 - (d - 10) / 50 = 0.6, speed 4.0 + 0.36 x (0.04 - 4.0) = 2.57 per tick (row 215: 0.5 + 0.36 x (0.02 - 0.5) = 0.33), flight 11.7 ticks (row 215: 91 ticks), and the landing point is the aim point (hero position at the release tick + scatter). A landed lob then pulses as an area (SPEC-0029 Behavior 9, Area mode; High): once landed its own motion and ground test no longer run, so the pulse timer loaded at landing counts down, and from the 61st tick after landing a hero inside radius 5.0 and less than 1.0 above the ground is hit (5 or 2 and the status), at most once every 60 ticks and at most 9 times in the 600 ticks. A direct hit of the lob in flight also hurts, but with the row's 0.1 radius (row 215: 0) the fast row-211 lob passes through a hero standing 25 or more units away.
- The Wizard can be hit in every agro sub-state except its dodges (outer 5 and 6), while dead and while hidden. During the cast (state 18) and the decloak (82, 81) a hit counts as a hit from a non-agro state: damage doubled, agro at once.
- Ghost row 215: hits are absorbed during the ghost phase (shared ghost rule below).

#### Defence and counters

Melee defence is rolled once per hero swing (latch), only when the defence hold is below 1, the Wizard is not in a hit reaction, not mid-attack except sequencer states 0, 1 and 5, the hero is within 8.0 and in front within 60 degrees: r1 at most the block chance (row 214: 100, 85, 75 for quick, normal, heavy swings) gives a block; otherwise r2 below 90 gives a dodge (clip 18, 57 ticks, then the hold int[0, 60] ticks, so a second dodge can follow after at most 60 ticks). Quick swings: Tor 5, 6, Roberta 5, 6, 7, 10; heavy: Tor 4, 7, 8, 12 and Roberta 4 (SPEC-0038 Behavior 44). While it guards, a row-214 Wizard takes nothing from a non-power swing on any side (SPEC-0036 Hit detection step 4); the guard dot 0.9914 only decides whether the swing shows as blocked (below it) or does nothing at all (at or above it, from almost exactly behind). Missile defence: for each live hero shot whose next 60 ticks of path meet the capsule, int[1, 100] below 60 gives a dodge (clip 19), then on row 214 int[1, 100] below 50 gives a block that overrides it. Counters: only row 214, slot 1, trigger 6, chance 75: eligible on every tick of a hit reaction when the slot's cooldown is below 1 (the roll int[0, 100] is below 75 on 74 of 101 draws per tick). Because the reaction lasts about 2 ticks, a hit on a Wizard whose bolt is off cooldown is answered with a stun bolt about 90 percent of the time.

#### Ghost row 215 (3 placements: Meridell Plains 1 patrol, Heroes Rest 2 sentry)

Row 215 is a ghost row: solid phase int[120, 180] ticks, ghost phase int[120, 180] ticks, opacity 0.2 (ghost) to 0.7 (solid), reveal int[30, 180] ticks (SPEC-0029 Behavior 33). Its hidden state forces the ghost branch with S = 0, so a decloaked row-215 Wizard starts in its ghost phase (for what is left of the countdown it drew on its first tick, a solid-phase length when its default state is not 0; waiting does not run or redraw it): hits are absorbed (no damage, no hit reaction, no doubling), the first hit starts a reveal of int[30, 180] ticks during which it is hittable and fades in, and a ghost that is attacking is targetable at all times. Solid phases are hittable and are the only time the hero's auto-target locks it. As a body it is passable whenever its attack sequencer is not running, in either phase: the hero walks through it (SPEC-0029 Behavior 33, step 1). The row's unused slot 0 still holds the Archer key 2807, but a slot of the unused type is never chosen and the key is never read, so this Wizard summons nothing.

#### Hero actions against this enemy

| Hero action | Result |
|---|---|
| Stands 30 units away | Fire row: one fireball leaves 109 ticks after the choice; poison row: orb, drifts to the hero in about 8 s; rows 214 and 216: a 10-damage bolt (row 214 stuns for 6 to 7 s) leaves 109 ticks after the choice; row 213: one homing shot leaves 21 ticks after the choice |
| Closes inside 25 units | The Wizard backs off at 16.8 per second; inside 20 it retreats at 46.8 per second; the hero cannot catch it |
| Melee swing within 8 units | Dodged on 89 of 100 swings (row 214: blocked on 100, 85, 75 percent of quick, normal, heavy swings); after one dodge there are at most 60 quiet ticks |
| Roberta's shots | A roll every tick the shot is predicted to hit: dodge on 59 of 100; row 214 then also rolls a block (49 of 100) that overrides the dodge (per tick about 49 block, 30 dodge, 21 neither); a success sets the hold to 60 ticks |
| A landed hit | Damage by SPEC-0036 (doubled out of agro), hit reaction of about 2 ticks, attack cancelled, counter chance (row 214) |
| Stands in a fire patch | The patch pulses on the 61st tick after its landing and every 60 ticks after that while he is inside its radius 5.0 and on the ground: 5 and fire each time (row 215: 2 and slow); up to 9 pulses in 600 ticks (SPEC-0029 Behavior 9, Area mode). A lob whose centre comes into his body cylinder (radius 1.175, plus the lob's own radius 0.1 on row 211 and 0 on row 215) also hurts, once: 5 and fire, or 2 and slow on row 215; that lob then leaves no patch. With the scatter this is about one lob in seven on row 215, and on row 211 one in four or five close up, one in twelve at 30, one in six at 45 and none at 59 (Distances and ranged reach) |
| Kills a Wizard row 211 | Its Grunts keep fighting; their summon cap frees as each corpse is released, about 37 ticks after its death |

#### Edge cases for implementers

- The summoned Grunts (key 2844, row 183) are summon-reserved records in the Wizard's own block (four in every block that holds a row-211 Wizard; the larger regions hold 8 to 14 reserved records for the Wizards and other summoners). A request binds the first unbound reserved record of the key. They start in state 21 with clip 82 requested by the spawner and enter agro 65 ticks later; they are visible and hittable from the first tick of 82. A Grunt that lands where the hero stands is already inside its swing range when it appears.
- Row 215's slot 0 key (2807) is never read: slot 0 has the unused type, so no chooser or sequencer can reach it.
- The pool of ten enemy projectiles is shared: a landed patch of row 211 or 215 occupies one slot for about 600 ticks. Each such Wizard adds one patch per cast (at least 470 ticks apart), so it holds one or two slots at a time and does not fill the pool alone. With the pool full a cast fires nothing and the attack still ends on schedule.
- Kind 7 hit reaction waits on the character's height above the ground (the motion record's ground gap, zero when its floor flag is set), not on a speed: the reaction ends on the first tick after the request on which that gap is at most 2.0. A Wizard hovering more than 2 units above the ground under it (hero on a ledge or a stair, ground dropping away) stays in the reaction, unable to attack or move by archetype, until it descends (High; on level ground the gap is small and the wait passes at once).
- The map-search spell and the attack both set up at the pre-step and choice; a cast that begins while a wind-up runs abandons the wind-up (the shot window may already have fired).
- Row 214's Blocking Angle 0.9914 makes the block cover everything except a swing from within 7.5 degrees of the Wizard's own facing.
- Death-pose and corpse: flyers do not sink; the corpse is gone about 313 ticks after death.

#### What a port most likely gets wrong

1. Treating the six rows as one enemy. Rows 211, 215 and the others have different weapons, ranges and cooldowns; the element (T) is not the only difference.
2. Giving the Wizard a melee fear or a retreat that the hero can catch: it retreats at 46.8 per second and approaches at the same speed, and it hovers at the hero's own height.
3. Playing a hit-stagger clip. The kind-7 reaction has no clip on this rig; it lasts about 2 ticks and only cancels the attack.
4. Firing the full volleys that the rows ask for. Rows 211 and 215 release one lob per cast, not four, and row 213 one homing shot, not five (Release note, above): a build that reads the release bit from the body clip alone fires them all. The lob lands as a 600-tick area that pulses every 60 ticks from the 61st tick after landing for a hero inside it (and holds a pool slot); the poison orb crawls at 3.6 per second.
5. Ignoring the summon cap (4 live Grunts per Wizard) or letting Grunts appear without the 82 clip.
6. Letting a row-215 ghost take damage during its ghost phase.
7. Using the Magician's casts here: only rows 213 and 216 cast support spells, and they cast on any nearby character, not only enemies of the hero.
8. Forgetting the double damage on a Wizard hit during its decloak (136 ticks), its state 23 (89 ticks) and its cast (state 18).

#### Test vector

Row 211 Wizard, agro at t = 0 (the tick the setter ran), hero standing still 30 units in front inside the camera cone, nothing else near. t = 1 set-up. t = 2 first choice: fire 74 percent, otherwise summon 13 percent, otherwise try again each tick (c = 2 with 87 percent). Fire at c: s = c + 1; the one fireball leaves at c + 109 and lands 11 ticks later (hero 30 units away, scatter up to 10 units) without touching him in flight (the lob steps past his body; the landed area is a separate matter: it pulses from 61 ticks after landing if he is inside its radius 5.0); end path c + 172; recovery int[30, 60]; fire cooldown int[300, 480] from c + 172 (next fire no earlier than c + 472). With fire on cooldown the Wizard chooses the summon at 49 percent per tick after its recovery: lob leaves at c' + 49, the Grunt appears 25 ticks later, 26.9 units from the Wizard (lob speed 1.0, d = 30; it lands when its centre is 1.0 above the ground), plays 82 for 65 ticks (requested on the landing tick c' + 74, gate 65 ticks later) and enters agro at c' + 139 (c' + 140 if its first animation pass falls on the tick after it is created); end path c' + 83; summon cooldown int[180, 300] from c' + 83. Over 600 ticks: 2 to 4 choices (mean 3: 1.3 fire casts of one lob each, 1.7 summons), up to 4 live Grunts, and a hero who stands still 30 units away is touched in flight by about one lob in twelve; mostly he takes fire damage from a landed patch that falls within 5.0 of him (scatter up to 10: about 42 lobs in 100), 5 per pulse from 61 ticks after that patch landed, every 60 ticks. Row 216 under the same conditions: curse bolt released at c + 109, hits 11 ticks later for 10 and a 30 to 60 s curse, end path c + 172, next choice after recovery int[30, 60] and the cooldown int[30, 300] from c + 172: 2 or 3 bolts in 600 ticks.

Row 212 Wizard (bolt), agro at t = 0, hero standing still 30 units away, in front, inside the camera cone. t = 1 set-up. t = 2: the poison orb (slot 1, tested first, 99 percent per tick) is chosen at c = 2 and released at c + 157; its gate passes on c + 191 and the end path runs on c + 192 (recovery int[30, 60], orb cooldown int[180, 300] from c + 192). The bolt (slot 0) cannot be chosen before that: from the end of the recovery, and while the orb is on cooldown, it passes on 99 percent of the ticks (distance inside 0 to 100, the Wizard facing the hero within 7.5 degrees, its own cooldown 0 at the start). Say it is chosen on c' = c + 232: B is requested on c' + 1, the single bolt leaves on c' + 109 from 6.1 in front of where the Wizard stood on c' + 1 (2.88 of that is the clip's creep), 5.06 up, aimed at the hero's chest, and reaches him on c' + 116 (30 units: 8 moves of 3.0 from the release tick, the first on the release tick itself) for 5 damage and no status; the gate passes on c' + 171, the end path on c' + 172, recovery int[30, 60], bolt cooldown int[300, 600] from c' + 172. At other distances the hit comes 0 ticks after the release at 10 units, 5 at 25, 10 at 40, 14 at 50, 17 at 60 and 30 at 99 (hit tick = release + ceil((D - 7.74) / 3.0) - 1, D the distance when B was requested). So the bolt is a rare attack (about one attack in two or three), but every time it is chosen it fires.

#### Open questions

- Resolved (High; R-0199): whether row 212's bolt (slot 0, flag word 0x80, arc 0.9914) fires. It does, every time it is chosen and the cast is not cancelled: nothing in the missile path reads the flag word's 0x80 bit (it is the melee Mote-drain bit; the slot's drain amount is the whole number 100, but only a landed melee strike reads it, so the bolt drains nothing), the strike's single release window opens on the 108th tick after B is requested (key 27 of the sub-part and face clips; the body clip's own key 55 comes 2 ticks later), and the shot is a plain straight shot (speed 3.0, range 100, so 33 moves and a reach of 108 units from the emit point, beyond the slot's band). A build that chooses it and never spawns the shot (for example one that treats the 0x80 flag as a melee strike, or tests the whole event word instead of its spawn bit) is wrong. Timing and distances are in the Test vector. Not a slot that never lands: a standing hero at any distance the Wizard can choose it from (25 to 99 in play) is hit 5 to 30 ticks after the release.
- Whether the kind-7 reaction's ground-gap wait is reached on level ground at all (the Wizard's own height versus the ground under it). Resolved (High): the wait is entered but passes at once on level ground. A Can Fly 2 body keeps gravity and sits within a few tenths of a unit of the floor when it shares the hero's floor (Height rule above), so the gap is well under 2.0 and the reaction ends 2 ticks after the hit, as the default said; it lasts longer only when the ground under the Wizard drops more than 2.0 below it. The gap is the one left by the motion tick of the tick before.
- Whether row 216's missing-HP damage goes through the target's take-hit hook (doubling, alert, agro): Resolved (High; proactive (open close-out)): no. The spell builder calls the shared HP subtraction directly (current HP minus the amount, or HP 0 and the death hook when the amount is not below the current HP); the take-hit hook is never entered.
- Whether row 213's polymorph reloads the target's HP from the new row: Resolved (High; proactive (open close-out)): no. The variant re-pick selects the monster row again and loads the colour preset only; the target's current and maximum HP words are not touched (SPEC-0029 Edge cases, run-time variant re-pick), so no clamp is needed either.
- The distance lane of the candidate filter: Resolved (High; proactive (open close-out)): horizontal. The picker takes the distance from the shared two-actor helper, whose second value is the distance with the height difference dropped (the same helper as the wake test of SPEC-0038 Behavior 40).
- Resolved: the one fire lob of a cast does not strike a hero standing at 30 units even with scatter 0: its step (about 2.6 per tick) carries it past the body cylinder between two tests and it lands at his feet; the landed area then pulses from 61 ticks after landing, every 60 ticks while he stands inside it (Distances and ranged reach; SPEC-0029 Behaviors 9 and 13a).

### Minion Magician (rows 197 to 202)

**Player's answer (R-0149).** It holds 15 to 40 units away and dodges a quick swing 89 times in 100 and a normal or heavy swing 24 times in 100; each dodge leaves 30 to 120 open ticks, so heavy swings are the answer; shots are dodged on almost every first try (49 in 100 on every tick of their flight) but a landed hit locks it for 77 ticks, so a quick chain that lands once keeps landing; it never closes in or gives up (SPEC-0038 Behavior 44).

Monster type 81, variants 0 to 5, name "Minion Magician"; the six rows share one table of animation ids and clips except the death clip (below) and, on rows 200 and 202, the slot-1 ids 38 and 39. 49 records in play (row 197 7, 198 7, 199 13, 200 4, 201 6, 202 12). A weak flyer (80 hit points) that stays at range, throws one slow 25-damage bolt, and on four of its six rows buffs or heals other characters.

#### Identity and tunables

| Item | Value |
|---|---|
| Class, approach | Class 17; approach 3 (keep distance); Can fly 2 (always flying) |
| Hit points, body | 80; radius 2.5, height 5.0, weight 2.0; attack-manager weight 12 (approach 3 never waits); hostile; Display in default 0 |
| Element T | Row 197 T 1, 198 T 2, 199 T 3, 200 T 4, 201 T 5, 202 T 6 (damage element only; the bolt carries no status) |
| Flight | Idle velocity 0.5, agro velocity 1.0 (1.0 and 2.0 units per second on top of root travel); maximum fly height 20.0; hold aim weight 0.5 |
| Notice | See the notice table: awareness 90, cycle 62, cone 0.707, range 3.5 to 50, sees through walls |
| Agro bands | Hold between 15.0 and 40.0; desired distance 15 + 25 f (20.0 to 35.0); retreat when below 15.0, retreat distance drawn in 15.0 to 35.0 |
| Recovery after an attack | int[15, 60] |
| Missile defence | Hold 120 ticks, dodge 50 (49 of 100), block 0 |
| Melee defence | Dodge 90 for quick swings (89 of 100), 25 for normal and heavy (24 of 100); block 0; defence timer int[30, 120] |
| Hit reaction | Flying hit value 0: kind 6 (animation 152 = clip 16, 20 keys, gate 77, pushed back 12.2 units per second) |
| Death | Animation 153, a clip that differs by row: 197 clip 27 (20 keys, gate 77), 198 clip 26 (22 keys, gate 85), 199 clip 23 (17 keys, gate 65), 200 clip 11 (21 keys, gate 81), 201 clip 24 (50 keys at speed byte 1, gate 98), 202 clip 25 (14 keys, gate 53). The corpse is gone 6 ticks after the clip reaches progress 0.95 (disappear timer 5): the 0.95 point is 75, 83, 63, 79, 94 and 52 ticks into the clip for rows 197 to 202, so about 58 to 101 ticks after death (shortest on row 202, longest on row 201); no sink |
| Other | No steal; footstep effects 0 |

Attack slots (strict bands; the attack-choice order is slot 1 then slot 0):

| Rows | Slot | Band, chance, arc | Cooldown | Clips (B gate; release j) | Projectile | Counter |
|---|---|---|---|---|---|---|
| 197, 198, 199, 201, 202 | 0 | 10 to 60, 50, 0.0 | int[180, 420] | B id 34 = clip 7 (44 keys): 172; j = 136 (event at ticks 136 to 139) | 1 straight shot, damage 25, speed 3.0, radius 0.5, range 150 (lifetime 50 ticks), no status | trigger 6, chance 10 |
| 200, 202 | 1 | 10 to 60, 50, 0.0 | int[60, 180] | A id 38 = clip 9 (38 keys): 148; B id 39 = clip 8 (12 keys): 45; j = 4 | 1 straight shot, damage 0, speed 3.0, radius 0.5, lifetime 50; row 200 status 3 (slow) 100 percent, row 202 status 1 (curse) 100 percent, each 30 to 60 s | none |

Map-search rows (shared section): 197 type 3 (strength), 198 type 4 (status 11), 201 type 5 (speed), 199 type 6 (heal to full); each with search distance 50, chance 25 percent per tick, cooldown int[120, 300]. Rows 200 and 202 have none.

#### Animation ids and clips (flyer ids)

| Id | Use | Clip |
|---|---|---|
| 0, 97, 99, 100, 157 to 161, 164 | idle pick and unmapped ids | clip 0 (30 keys, loops, no root travel) |
| 98 | wander | clip 18 (10 keys, loops, 6.76 per second root; 7.8 with the row speed) |
| 107 | forward / retreat | clip 3 (10 keys, loops, root 18.0 per second; 20.0 with the row speed) |
| 108 | back off | clip 2 (12 keys, loops, root -10.5; -12.5 with the row speed) |
| 156 (141) | hold | clip 5 (25 keys, loops) |
| 137 | map-search cast | clip 8 (12 keys, gate 45, event bit 0x20 at ticks 4 to 7) |
| 138, 139 | missile dodge | clip 13 (10 keys, gate 37, sideways 12.7 per second) |
| 140 | melee dodge | clip 12 (15 keys, gate 57, backward 11.1 per second) |
| 152 | hit reaction kind 6 | clip 16 (20 keys, gate 77, backward 12.2 per second) |
| 153 | death | the row's clip (table above) |
| 147, 148 | look, lose interest | clip 22 (60 keys, gate 236), clip 20 (30 keys, gate 116) |
| 82, 165, 149 | decloak, emerge, alert | clip 6 (23 keys, gate 89; its root carries the Magician about 20 units forward, none upward) |
| 81 | state 23 | clip 30 (17 keys, gate 65) |
| 144, 145, 142 | sentry stand, sentry fidget, patrol fidget | clip 15 (30 keys, loops), clip 14 (30 keys, gate 116), clip 19 (63 keys, gate 248) |
| 163 | victory pose | clip 10 (57 keys, gate 224) |

#### Sounds, clip effects and the look of the shots

Block 376 (High), the same for every row except where a row is named:

- 97 to 100, 107 to 109, 138 to 141, 147, 148, 154 and 156 -> 0 (wing flap): one flap each time the id changes, not one per wing beat, so a Magician that holds is silent after the first. 82 and 149 -> 1 (appears); the emerge 165 -> 1 on row 197 only. 152 -> 6 (hurt), 153 -> 7 (dies), 163 -> 5 (cackle).
- The 25-damage bolt: 34 -> 10 on the first tick of the clip, 136 ticks before the bolt leaves. It is the clearest warning the Magician gives.
- The status bolt of rows 200 and 202: the wind-up 38 holds a charge loop (cue 9 on row 200, 8 on row 202) for its 148 ticks, then 39 -> 10 as the bolt is thrown. Support cast 137 -> 10 on rows 197, 198 and 201, and the held charge loop 8 on row 199.
- Clip effects: a glow at attachment point 0 (the casting hand) from 0.10 to 0.80 of the attack clips: 34 with 1617 (row 197), 1619 (198), 1622 (199), 1620 (201) and 1621 (202); 38 and 39 with 1618 (row 200) and 1621 (row 202; on this row all of them last to the end of the clip). The support cast 137 has no glow. At attachment point 7: 82 with 1646 for the whole clip, 81 with 1654 at 0.83, and the death 153 with 1623 (row 197), 1625 (198), 1628 (199), 1624 (200) and 1626 (201) at 0.90 and 1627 (202) at 0.85.

Shots: no model part and no expiry effect. The 25-damage bolt flies with 1603, 1605, 1608, 1606 and 1607 on rows 197, 198, 199, 201 and 202, and ends (hero or world) with 991, 993, 988, 989 and 987; a blocked one shows 984, 986, 981, 982 and 980. The status bolt flies with 1604 (row 200) and 2124 (row 202) and ends or is blocked with 985 and 980. At speed 3.0 the ribbon is up to 24 units long. The support spells fly with 2121 (row 197, strength), 2126 (row 198, poison attack), 2123 (row 199, healing) and 2122 (row 201, speed), with a ribbon of 8 units, and show 412 on their target or the world.

#### Start, wake, per-tick order

Shared hidden rules with the Magician column of the notice table; sentries stand (144) and fidget (145) at home; wanderers (5) walk clip 18 and pause with fidget 3 (absent: clip 0). A decloaked Magician enters agro 89 ticks after the 82 request and chooses first two ticks later. The agro order, the keep-distance movement, the map search and the counter choice are the standard ones.

#### State table (agro)

| State | Action id and clip | Keys | Gate and exits |
|---|---|---|---|
| Hold (inner 4) | 156 -> clip 5 | 25, loops | d > 40 gives approach; d < 15 gives back off |
| Approach (inner 3) | 107 -> clip 3 | 10, loops | 20.0 per second (0.333 per tick); ends when d < desired (20 to 35) |
| Back off (inner 5) | 108 -> clip 2 | 12, loops | 12.5 per second backward; d above desired gives hold, else d < 15 gives retreat (so it lasts one tick unless the hero steps out past 15 on that tick) |
| Retreat (inner 6) | 107 -> clip 3 | 10, loops | 20.0 per second away until d is at least the drawn retreat distance |
| Bolt (slot 0) | B 34 -> clip 7 | 44 | s = c + 1; bolt leaves at s + 136; B gate s + 172; end path s + 173 |
| Slow or curse bolt (slot 1) | A 38 -> clip 9, then B 39 -> clip 8 | 38, 12 | A requested at s = c + 1, gate s + 148; B requested on that tick; bolt leaves at s + 152; B gate s + 193; end path s + 194 |
| Cast (class state 18) | 137 -> clip 8 | 12 | request; spell at +4; gate +45; setter 19 |
| Melee / missile dodge | 140 -> clip 12 / 138 or 139 -> clip 13 | 15 / 10 | gate 57 / 37, then the defence exit hold int[30, 120] |
| Hit reaction kind 6 (outer 10) | 152 -> clip 16 | 20 | gate 77 after the last hit, then outer 0; restarts on every hit |
| Dead | 153 -> the row's clip | 14 to 50 | plays once |

#### Attack chooser

Each tick while the hero is attackable, recovery is below 1 and the outer sub-state is 1, 3, 4 or 11: slot 1 (rows 200, 202): cooldown below 1, 10 < d < 60, facing above 0.0 (anywhere in front), int[1, 100] below 50 (49 of 100); then slot 0: the same band and roll. Rows with one slot start an attack on 49 percent of eligible ticks. A missile slot needs no route. The hold lies at 15 to 40, so a Magician always sits inside the band of a hero that stays still, and a hero closer than 10 is only retreated from (no attack inside 10). Cooldowns: slot 0 int[180, 420] and slot 1 int[60, 180], drawn at the choice and again at the end path, so a bolt is fired at most once per 180 to 420 ticks after its previous end path. A counter (trigger 6, chance 10) rolls int[0, 100] below 10 on every tick of a hit reaction while its slot's cooldown is below 1, 10 < d < 60 and the hero is in front: a 77-tick reaction therefore ends with a counter bolt on essentially every hit that lands while the slot is off cooldown (99.96 percent), so a Magician with its bolt ready answers a hit by starting the wind-up that interrupts the reaction.

#### Movement

Keep-distance with the flyer gaits: approach at 20.0 per second above 40, hold in 15 to 40. Below 15 the hold sends it to the back-off (12.5 per second), which lasts a single tick because the retreat minimum is also 15; it then turns and retreats at 20.0 per second until it reaches the drawn retreat distance (15 to 35). The hero (walk 13.5, run 19.3 per second) cannot outrun the 20.0 approach but also cannot catch the retreat. It flies level with the hero's feet (Can Fly 2 height rule, corrected in the shared section; it does not hover 3 to 8 units above the hero).

Movement table (rows 197 to 202; row flying velocity 0.5 idle and 1.0 agro, so the row term is 1.0 per second outside agro and 2.0 in agro; Can Fly 2; radius 2.5):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, walk home | root + row | 98 (10) | 0.129 | 7.76 (6.76 + 1.0) | steer | arrival 0.5, notice |
| Patrol | row only | 99: clip 0, no root | 0.0167 | 1.00 | steer | arrival 0.5 |
| Decloak on waking (82) | root | 82 (23) | | forward 19.91 over 92 ticks | aim | gate, then agro |
| Approach (inner 3), d above 40 | root + row | 107 (10) | 0.334 | 20.01 (18.01 + 2.0) | steer | d below the drawn desired 20 to 35 |
| Hold (inner 4), 15 to 40 | none | 156 | 0 | 0 | aim 0.25 then 0.5 (effective 0.625) | d above 40 or below 15 |
| Back off (inner 5), below 15 | root + row, facing away from the point steered to | 108 (12) | 0.208 backward | 12.46 | steer, back gait | d above desired, else (first tick) d below 15 to the retreat |
| Retreat (inner 6) | root + row, back to the hero | 107 (10) | 0.334 | 20.01 | steer | d at least the retreat draw 15 to 35 |
| Hit (reaction kind 6, flying-hit value 0) | root | 152 (20) | | back 16.28 over 80 ticks, away from the attacker | snap to attacker | gate, outer 0 |
| Dodge 138 / 139, 140 | root | 138/139 (10), 140 (15) | | side 7.31 by the gate (tick 37; 7.07 before the finishing pass, 7.54 is the whole-clip key sum); back 11.06 over 60 | | gate |
| Confused (outer 11) | row only | 69 missing: clip 0, no root | 0.033 | 2.0 forward, or backward after a back-off | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root (held) | 153, a different clip by row; last key (backward) row 197 0.18, row 199 2.08, row 202 0.64, rows 198, 200 and 201 zero | row 199: 0.52 per tick during the last key, then 1.04 held; row 202: 0.16 then 0.32; row 197: 0.04 then 0.09; rows 198, 200 and 201 stop | | facing kept | disappear timer 5 ticks from progress 0.95 |

The Magician has no ground gaits; a ground request plays clip 0 (no root).

#### Hit and hurt windows

The bolt is a straight shot at 3.0 per tick from the emit point to the hero's position + 2.5 at the release tick; first contact for a hero 25 units away is 7 ticks after release (emit point 7.05 up and 0.87 in front), 25 damage (before armour and shield), no status, no knockback. The 0-damage bolts of rows 200 and 202 still apply their status at 100 percent. A Magician can be hit in every agro sub-state except the two dodges, while dead, while hidden; a hit during the cast (state 18), the decloak and state 23 is doubled. Hurt shapes (High): bone 0 length 2.95 radius 1.0 plus eight limb capsules (radius 0.40 to 0.51).

#### Defence and counters

Melee defence once per swing (hold below 1, not mid-attack except sequencer states 0, 1, 5, hero within 8.0 and in front): quick swing 89 of 100 dodges, normal and heavy swings 24 of 100 (a 57-tick dodge clip, then hold int[30, 120]). Missile defence: a 49-in-100 dodge roll on every tick a hero shot is on course within 120 ticks (a shot from 25 units is dodged almost surely), clip 13 (37 ticks), then a hold of int[30, 120]; while the 77-tick hit reaction runs no defence runs, so once a first shot has landed a continuous chain of shots keeps landing (the counter of slot 0 can still start one bolt wind-up, which the next landing cancels). Hit reaction kind 6 as above; a hit cancels a running wind-up or cast. Counter on slot 0 as above (chance 10 per tick).

#### Hero actions against this enemy

| Hero action | Result |
|---|---|
| Stands 25 units away | Bolt 137 ticks after the choice (choice about 3 ticks after agro), hits 7 ticks later for 25; next bolt 180 to 420 ticks after the first bolt's end path |
| Walks in | The Magician retreats (20.0 per second) below 15; the hero cannot reach it |
| Quick melee swing inside 8 | Dodged on 89 of 100 swings |
| Normal or heavy swing inside 8 | Dodged on 24 of 100 |
| Roberta's shots | A 49-in-100 roll on every tick a shot is on course (almost every first shot from the usual 20 to 35 units is dodged); a landed hit locks it out of defence for 77 ticks, which bridges the gap between two of her quick chains, so the plain wand needs 12 landed hits (80 magic) in about 6.6 s |
| A landed hit | Damage by SPEC-0036 (doubled out of agro and out of the cast), hit reaction 77 ticks, counter bolt at about 10 percent per tick |
| Wounded allies within 50 units | Rows 197, 198, 199, 201 buff or heal them with a 45-tick cast (clip 8's gate) |
| Kills the Magician | Corpse gone about 58 to 101 ticks later, by row; no drop beyond the placement's ordinal |

#### Edge cases for implementers

- Four rows are support casters: the first Magician to cast also re-broadcasts the alarm group, and its caster state 18 gives the hero a double-damage window (the cast takes 45 ticks).
- Row 199's heal needs a wounded candidate; rows 197, 198 and 201 buff any eligible character in range, wounded or not, so a Magician near a boss or another Magician gives them strength, speed or poison attacks repeatedly (every 120 to 300 ticks).
- The map search cooldown, the recovery countdown and the slot cooldown are three separate clocks; the cast clears the recovery and slot cooldowns on exit, so the Magician bolts at once after a cast.
- Rows 200 and 202 have a wind-up (A, 148 ticks) before the 0-damage bolt; row 202 chooses slot 1 first.
- The buff types (rows 197, 198 and 201) have no wounded-ally filter; all three skip allies under strength; the cast is never aimed at the hero.
- Wander gait 98 plays a walking clip, patrol gait 99 plays the idle clip (patrolling Magicians slide at the row speed of 1.0 per second).

#### What a port most likely gets wrong

1. Making the Magician a melee or rush enemy: it never approaches closer than 15 and never attacks inside 10.
2. Using the Grunt's stagger: the Magician reaction is 77 ticks with a pushback, and its counter bolt fires at 10 percent per tick.
3. Firing the bolt at once. The strike clip has a 136-tick windup before the event; a hit during that time cancels it.
4. Skipping the support casts, or aiming them at the hero.
5. Omitting the bolt-less statuses of rows 200 and 202 (damage 0, status 100 percent).
6. Forgetting that row 200 and 202 slot 1 are checked before slot 0.

#### Test vector

Row 197 Magician, agro at t = 0, hero standing still 25 units in front in the camera cone, no other character within 50 units. t = 1 set-up. t = 2: choice 49 percent per tick (mean about t = 3). Slot 0: s = c + 1, bolt released at c + 137, hits at c + 144 for 25, end path c + 174, recovery int[15, 60], cooldown int[180, 420] from c + 174, so the second choice falls between c + 356 and c + 598 and its bolt releases between c + 493 and c + 735. In 600 ticks: 1 to 2 bolts (25 or 50 damage), no statuses, plus a counter bolt only if the hero hit it. With a wounded character within 50 units (row 199): a cast roughly every 120 to 300 ticks, each costing the Magician 45 ticks.

#### Open questions

- Whether the buff types exclude characters that are not enemies of the hero (townsfolk, petpets): Resolved (High; proactive (open close-out)). There is no allegiance test. The candidate list is every other character of the active region list (enemies, bosses and other creatures; never the heroes), minus the townsfolk, the hidden ones, the script-held ones, the active petpet and petpet-keyed characters, and the fixed list of excluded character keys given in the shared section (the casters' own keys; Dark Knights and Artillery are not excluded).
- The distance lane (horizontal or three-dimensional) of the candidate test: Resolved (High; proactive (open close-out)): horizontal (see the Wizard item of the same name).
- Whether the strength, speed and status-11 spells stack or refresh on a target that already carries the status: Resolved (High; proactive (open close-out)): they refresh. The enemy status-apply method sets the status timer to the new duration (seconds times 60) whatever its old value, and has no other gate for these three codes (SPEC-0029 Behavior 27.1).

### Minion Artillery (rows 162 to 167)

**Player's answer (R-0149).** Run in while it fires its volley or runs its charge (it cannot dodge a swing in its strike states, and inside 15 units it cannot fire at all); every dodge (41 ticks, 99 of 100) leaves a 60 to 120 tick window, and a retreat (20.2 per second against the run's 19.3) ends at a wall or at its drawn retreat distance, never in a give-up (SPEC-0038 Behavior 44).

Monster type 77, variants 0 to 5, name "Minion Artillery"; one table of animation ids and clips for every record in play; 28 records in play. A slow ground gunner (300 hit points) that fires a ten-shot volley from range and answers anyone who comes within 40 units with a 100-damage lunge. The Artillery has a ground rig (Can fly 0): no flyer ids, no map search.

#### Identity and tunables

| Item | Value |
|---|---|
| Class, approach | Class 17; approach 3 (keep distance); Can fly 0 |
| Hit points, body | 300; radius 2.0, height 4.0, weight 5.5; attack-manager weight 8 (approach 3 never waits); hostile; Display in default 0; footstep shake class 1, rumble class 1 |
| Element T and statuses | Row 162 T 1 fire (7), 163 T 2 poison (2), 164 T 3 confusion (6), 165 T 4 stun (0, 6 to 8 s), 166 T 5 slow (3), 167 T 6 curse (1); others 30 to 60 s |
| Notice | Awareness 75, cycle 62, cone 0.92388, range 3.5 to 200, chance 80 at 3.5 falling to 30 at 200, line of sight required (F2 0 for a still hero) |
| Agro bands | Hold between 40.0 and 75.0; desired 40 + 35 f (47 to 68); retreat when below 25.0 (retreat distance drawn in 25 to 100); hold aim weight 0.1 |
| Recovery after an attack | int[30, 120] |
| Missile defence | Hold 30 ticks, dodge 100 (99 of 100), block 0 |
| Melee defence | Dodge 100 for quick, normal, heavy (99 of 100), block 0; defence timer int[60, 120] |
| Hit reaction | Ground: kind 0 (animation 57 = clip 15, 10 keys, gate 37, pushed back 2 per second); the follow-up kind 5 (animation 127) is absent |
| Death | Animation 58 = clip 11 (36 keys, gate 140); the corpse is gone 600 ticks after progress 0.95 (about tick 735) and sinks after the first 30 of those ticks |
| Other | No steal; weapon 1 radius 3.0 height 4.0, weapons 2 to 5 radius 2.0 height 2.0 |
| Camera shake | No clip of its table carries the footstep frame bit, so the row's footstep classes never fire. The shake comes from the clips' effect lists (High): ids 20, 24, 26, 27, 39, 40 and 53 to 55 each have one entry with no effect, positional mode 0, duration 0.4 s, intensity 0.6, inner radius 15 and outer radius 90, starting at 0.8 of the clip on every pass (SPEC-0034). So its run, back off, charge, bite and dodges shake the camera and rumble the pad; the wander and patrol walks (ids 2 and 4) do not |

Slots (tested slot 1 then slot 0):

| Slot | Role | Band (strict), chance, arc | Range, cooldown | Damage, status | Clips |
|---|---|---|---|---|---|
| 1 | Charge (kind 2) | 15 to 40, 50, 0.966 (15 degrees) | melee range 10.0; charge distance float[30, 50); cooldown int[60, 120]; orient 0 | 100, unblockable (flag 0x1), knockback 17 (hero), row status at 25 percent per hit, 30 to 60 s (stun 6 to 8 s) | A absent; B id 39 = clip 5 (10 keys, loops, root 19.3 per second at rate 1.0); C id 40 = clip 6 (15 keys, gate 57, weapon 3 (radius 2.0) at ticks 4 to 23, root 17.1 per second); D, E absent |
| 0 | Ten-shot volley | 15 to 100, 25, 0.0 | cooldown int[300, 900]; orient 1 | 4 per shot, row status at 100 percent per hit | A id 33 = clip 4 (20 keys, gate 77); B id 34 = clip 3 (40 keys, gate 156, ten event windows); C, D, E absent |

Speed words: slot 0 1.0 for all phases; slot 1 wind-up 1.0, strike 1.5, recovery 1.0 (the run clip B is requested by state 6, which sets the strike word 1.5 together with the request, so the run plays at 1.5 from its first pass: 28.95 per second, 0.4826 per tick; the bite C plays at rate 1.0). Slot 0 projectile: straight shot, speed 1.3 per tick, range 110 (lifetime 84 ticks), radius 0.1, aim scatter 0 (+5 outside the camera cone), visual kind 23, launch from the first emit point; spawn count 10 and the clip has exactly ten event windows, so ten shots leave.

#### Animation ids and clips

| Id | Use | Clip |
|---|---|---|
| 0 | idle | clip 0 (30 keys, loops); fidgets 115, 116 = clips 23, 22 (48 keys) |
| 2 | wander | clip 29 (30 keys, loops, root 2.26 per second) |
| 4 | patrol | clip 25 (20 keys, loops, 3.75 per second) |
| 3, 6 | wander fidget, patrol fidget | clip 21 (48 keys, gate 188), clip 23 (48 keys) |
| 7, 8 | sentry stand, fidget | clip 7 (40 keys, loops), clip 19 (58 keys, gate 228) |
| 24 | keep-distance forward, retreat | clip 16 (15 keys, loops, root 20.2 per second) |
| 25 | hold | clip 1 (20 keys, loops) |
| 26 | back off | clip 20 (15 keys, loops, root -15.3 per second) |
| 53, 54, 55 | missile dodge, melee dodge | clip 13 (11 keys, gate 41, sideways 16.5 per second), clip 12 (11 keys, gate 41, backward 18.7) |
| 57 | hit reaction kind 0 | clip 15 (10 keys, gate 37) |
| 58 | death | clip 11 (36 keys, gate 140) |
| 16, 17, 18, 82, 10, 81 | look, lose interest, alert, decloak, emerge, state 23 | clips 26, 24, 2, 2, 2 (gate 93; the model advances 7.25 per second) and 14 |
| 73 | victory pose | clip 28 (45 keys, gate 176) |

#### Sounds, clip effects and the look of the shells

Block 382 (High). On every row: 10, 18 and 82 -> 7 (appears), 34 -> 10 (one cue for the whole volley, 8 ticks before the first shell, not one per shell), 57 -> 2 (hurt), 58 -> 3 (dies). The bite of the charge: 40 -> 8 on rows 162, 163, 164, 166 and 167; on row 165 the cue sits on the run 39 instead, so its bite is silent. Rows 162, 166 and 167 also have 20, 24, 26 and 27 -> 0 (one step cue when the run or back-off starts), and rows 162 and 166 have 53 to 55 -> 11 (dodge); rows 163, 164 and 165 move and dodge silently, and row 167 dodges silently. Row 162 alone has a cue on the look clip, 16 -> 13.

Clip effects: the wind-up 33 with 1617 at attachment point 0 from 0.10 to 0.80; the death 58 with 1201 on the ground at points 7 and 4 at 0.90; 81 with 1643 at 0.90 and 82 with 1648 at point 6 from 0.10; and the camera shakes of the tunables table.

Each shell flies with 1603, 1605, 1608, 1604, 1606 and 1607 on rows 162 to 167 in order and ends with 991, 993, 988, 992, 989 and 987, the same effect for the hero, the world and a blocked or reflected hit. There is no model part and no expiry effect. The ribbon is up to 10.4 units long (speed 1.3).

#### Start, wake, per-tick order

Shared hidden rules with the Artillery column. A state 8 Artillery (10 records: Bazaar District 6, Meridell Outskirts 2, Farm Road 1, Meridell Plains 1) wakes at its emerge distance (20 on five of them, up to 200 on one; one Bazaar District record has 0 and never wakes by distance) scaled by F1 and plays the emerge clip 10 (93 ticks, advancing 7.25 per second); agro runs two ticks after the gate. The Bazaar District records carry alarm groups 1, 3, 4 and 5.

#### State table (agro)

| State | Action id and clip | Keys | Gate and exits |
|---|---|---|---|
| Hold (inner 4) | 25 -> clip 1 | 20, loops | d > 75 gives approach; d < 40 gives back off |
| Approach (inner 3) | 24 -> clip 16 | 15, loops | 20.2 per second (0.337 per tick); ends when d < desired (47 to 68) |
| Back off (inner 5) | 26 -> clip 20 | 15, loops | 15.3 per second backward toward the point 75 from the hero; ends when d > desired; d < 25 gives retreat |
| Retreat (inner 6) | 24 -> clip 16 | 15, loops | 20.2 per second away; ends when d is at least the drawn retreat distance (25 to 100) |
| Volley wind-up (state 1) | 33 -> clip 4 | 20 | s = c + 1, gate s + 77, B requested on that tick |
| Volley fire (state 2) | 34 -> clip 3 | 40 | shots at B + 8, 16, 28, 40, 56, 68, 84, 96, 108, 120; B gate B + 156; state 3 then state 5; end path B + 157 |
| Charge run (states 6 then 7) | 39 -> clip 5 | 10, loops | B requested on the choice tick c, at the strike word 1.5 from that tick's pass on; state 7 from c + 1; ends when the hero is within 10.0 (state 8) or the drawn distance (30 to 50) is covered (state 12) |
| Bite (state 8) | 40 -> clip 6 | 15 | requested on the tick after state 7 saw the hero within 10.0 (call it b); weapon 3 live at b + 4 to b + 23; gate b + 57; end path b + 58 |
| Charge end (state 12) | E absent | | end path on the next tick |
| Dodges, reaction, death | as the table above | | gates 41, 41, 37, 140 |

#### Attack chooser

Tick by tick while the hero is attackable, recovery is below 1 and the outer sub-state is 1, 3, 4 or 11: slot 1 (charge): cooldown below 1, 15 < d < 40, facing above 0.966, a route to the hero exists (a charge needs one even inside 10), int[1, 100] below 50 (49 of 100). Then slot 0: cooldown below 1, 15 < d < 100, in front, a roll below 25 (24 of 100). Start probabilities per tick: 15 < d < 40 facing: 49 percent charge, otherwise 24 percent volley (61 percent in all); 40 <= d < 100: volley 24 percent; d <= 15: nothing (the Artillery backs off and then retreats). After a choice the slot's cooldown is drawn (charge 60 to 120, volley 300 to 900) and again at the end path; the desired distance and the charge distance (float[30, 50)) are redrawn.

#### Movement

Ground keep-distance: hold in 40 to 75, approach at 20.2 per second above 75, back off at 15.3 per second below 40 (toward a point 75 from the hero) until beyond the drawn desired distance, retreat at 20.2 per second below 25 (running away from the hero to a distance of 25 to 100). Because the retreat minimum (25) is below the desired minimum (40), the retreat is reached only from the back-off state, never from the hold. The charge is committed: the heading is set once at the choice (turn blend 0.1), the run is straight at 28.95 per second and ignores the hero afterwards.

Movement table (rows 162 to 167; ground; radius 2.0; ground turn 0.1; desired 40 to 75 (draw 47 to 68), retreat 25 to 100):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, walk home, wait in line | root | 2 (30) | 0.0377 | 2.26 | steer | arrival 0.5, notice |
| Patrol | root | 4 (20) | 0.0625 | 3.75 | steer | arrival 0.5 |
| Waking (emerge 10 or decloak 82) | root | (24) | | forward 11.57 over 96 ticks | | gate, agro |
| Return to the default state (81, state 23) | root | 81 (10) | | forward 11.76 over 40 ticks | kept | end |
| Approach (inner 3) and retreat (inner 6) | root | 24 (15); surges from 0.0 to 0.94 per tick inside the 60-tick cycle | 0.337 | 20.23 | steer | desired; retreat: d at least the retreat draw |
| Hold (inner 4) | none | 25 | 0 | 0 | aim 0.25 then 0.1 (effective 0.325) | d above 75 or below 40 |
| Back off (inner 5), below 40 | root, facing away from the point steered to | 26 (15); 0 to 0.61 per tick inside the cycle | 0.255 backward | 15.31 | steer, back gait | d above desired |
| Charge run (slot 1, state 7) | root | 39 (10) at 1.5 | 0.4825 | 28.95 | none (straight) | the drawn 30 to 50, or blocked |
| Bite after the run (C) | root | 40 (15) | | forward 16.79 over 60 ticks | none | gate |
| Hit (reaction kind 0) | root | 57 (10) | | back 1.34 over 40 ticks | snap to attacker | gate |
| Dodge 53 / 54, 55 | root | (11) each | | side 12.03 over 44; back 13.44 over 44 | | gate |
| Confused (outer 11) | root | 69 (30, loops) | 0.034 | 2.02 | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Corpse | root | 58 (36) | | back 12.30 over 144 ticks, nothing held | kept | timer 600 |

The approach and back-off clips move in surges (a lunge every cycle), so a port that averages them to a constant speed travels the right distance with the wrong rhythm. Because the ground turn is 0.1, a hero that circles the Artillery is tracked slowly in the hold; the retreat's turn to run takes the steering arc of SPEC-0038 Behavior 51 item 6 (weight 0.3 in the goal's triangle, 0.1 twice per tick toward another triangle; a walking turn has no side nudge, SPEC-0056, Steering and turn rate), so the Artillery runs out in a curve.
#### Hit and hurt windows

- Volley: ten shots 8 to 120 ticks after B, each aimed at the hero's position + 2.5 up at its own release tick; flight 1.3 per tick (first contact for a still hero 50 units away 36 ticks later). With the hero standing: 10 hits of 4 damage, each with the row's status at 100 percent (the shots are removed by walls after 2.0 units and by the pool when full; the counter still advances). A hero who moves sideways while the volley runs has each shot re-aimed at where he stands at that tick, with no lead.
- Charge: the run does no damage. The bite's weapon 3 (radius 2.0, height 2.0) is live at b + 4 to b + 23 and the bite clip lunges the Artillery forward 16.8 units over its 57 ticks, unevenly (0.07 to 0.66 per tick, most of it early). The run hands over when the hero is within 10.0, so the bite is requested with a hero who stands still 9.0 to 9.5 ahead, and it touches him on b + 7 (b + 8 for some starting distances), 5.4 to 5.9 ahead (High, with the lunge, the weapon and the body push worked out together). The body reaches the hero only 2 to 4 ticks after that, so the push never changes the contact.
- Hurt: the Artillery can be hit in every state except the dodges (outer 5 and 6), dead and hidden; the charge and the volley are cancelled by a hit (hit reaction kind 0, 37 ticks, restarting on every hit). Hurt shapes (High): body capsule of length 2.54 radius 1.64 and a smaller one of length 1.14 radius 0.86.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Rows 162, 163, 165 and 166; High. The bite window is b + 4 to b + 23 as above; b is the tick the bite clip is requested.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 1 (C, clip 6) | w3 (2.0 x 2.0) | b+4 to b+23 (b+4 to b+19) | 2.7 to 4.0 / 0.9 to 6.9 / 0.1 to 0.4 | 0.4 to 6.6 | 2.7 to 16.5 | -3.5 to 8.5 |

A level hero is touched from b + 4 to b + 19 and only 0.4 to 6.6 ahead of the Artillery at the tick; measured from where the Artillery stood when the bite clip began, the contact band runs from 2.7 to 16.5 ahead, because the bite clip carries it forward (about 10 units by b + 19, 16.8 over the whole clip). The weapon centre moves between 0.9 and 6.9 above the Artillery's origin over the window, so a hero's feet from 3.5 below to 9 above its origin are covered across the window.

#### Defence and counters

Melee: dodge on 99 of 100 swings in reach (8.0, in front), hold 60 to 120 ticks after any dodge; missile: dodge on 99 of 100 shots meeting the capsule inside 30 ticks, hold 30. No counter slot. The reaction (clip 15, 37 ticks) starts on every hit and restarts on the next.

#### Hero actions against this enemy

| Hero action | Result |
|---|---|
| Stands 50 units away | One ten-shot volley every 300 to 900 ticks after the first (first shot 86 ticks after the choice) |
| Walks in below 40 | The charge starts at 49 percent per tick while the Artillery faces him within 15 degrees: a 100-damage bite about 40 to 60 ticks later if the hero is still there |
| Stands beside the Artillery | The Artillery backs off (15.3 per second), retreating below 25; the running hero (19.3) cannot outrun the charge (28.95) |
| Swings at it | 99 of 100 dodged when in reach |
| Roberta's shots | 99 of 100 dodged inside the 30-tick hold |
| A landed hit | Damage by SPEC-0036 (doubled out of agro), reaction 37 ticks, volley or charge cancelled |

#### Edge cases for implementers

- Ten shots fill the whole projectile pool; any other shooter that tries during the volley gets nothing, and a full pool makes the Artillery's own shots vanish (the counter still advances, so the volley still ends at its gate).
- The first two ticks after waking: the volley chooser needs d > 15 and d < 100; a hero closer than 15 is not attacked, only fled from (the back-off lasts one tick that close, because d is below the retreat minimum 25, and the retreat follows).
- The charge distance is a draw of 30 to 50, always at least the 25 units needed to close from 35 to 10, so a hero at 35 or less is always reached by the run unless the heading is off. The run ignores the hero's sidesteps.
- Row 167 (one record, pack 1414) and the other rows are identical apart from element.
- State 0 (idle): one record, in the Fyora's Palace character set loaded from Act 3, with no alarm group. Nothing in its area wakes it by itself, and a hidden minion in state 0 notices nothing and cannot be hit, so it normally stays invisible and inert; only with the Tattered Cloak worn is it drawn and hittable, and a hit then wakes it.

#### What a port most likely gets wrong

1. Firing one projectile because the row says ten: ten windows, ten shots, 4 damage each with the status every time.
2. Missing the 77-tick wind-up before the volley.
3. Making it approach the hero: it keeps 40 to 75 and runs away inside 25.
4. Letting the hero outrun or out-dodge the charge: the run is fixed in heading and fast, the bite is unblockable.
5. Forgetting that melee and Roberta's shots are dodged 99 percent of the time.
6. Using one walk speed: forward 20.2, back 15.3, wander 2.26, patrol 3.75.

#### Test vector

Row 163 Artillery, agro at t = 0, hero standing still 50 units in front, in the camera cone. t = 1 set-up. t = 2 on: volley chosen at 24 percent per tick (mean about t = 5). With c the choice tick: s = c + 1, B at c + 78, shots at c + 86, 94, 106, 118, 134, 146, 162, 174, 186, 198, each reaching the standing hero 36 ticks later (c + 122 to c + 234) for 4 damage and poison; B gate c + 234, end path c + 235, recovery int[30, 120], cooldown int[300, 900] from c + 235. In 600 ticks: one volley (40 damage, 10 poison applications), a second only when the cooldown is below 365 (about 9 percent). If the hero steps to 30 units: 49 percent per tick the charge starts (cooldown 0 at first): B at c, run 0.4826 per tick, within 10 on c + 43, bite requested at b = c + 44, weapon window b + 4 to b + 23, first touch on b + 7 = c + 51, 100 damage and poison at 25 percent per hit, end path b + 58 = c + 102, recovery int[30, 120], charge cooldown int[60, 120].

#### Open questions

- The Artillery's weapon 3 contact geometry during the lunge. Resolved by the general rule of the shared field behaviour (the lunge moves the enemy and its attachment frame together, and the test follows the frame tick by tick). The distances are in the Weapon reach table. Stand-in only for a port without attachment frames (rewrite choice): count the bite as hitting if a level hero is 0.4 to 6.6 ahead of the Artillery at a tick of b + 4 to b + 19.
- The first charge distance before any normal choice: Resolved (High; proactive (open close-out)). The creation draw reads the two row words below slot 0's charge range, which on all six Artillery rows are an all-ones word (not a number) and 0.0, so its value is meaningless; but it is never used. The Artillery has no counter slot, and its charge (slot 1) can start only through a normal choice, which redraws the distance from the slot's own range float[30, 50) before the run begins. Every charge therefore runs float[30, 50); no creation draw is needed.
- Whether the volley's shots are blocked by the guard: Resolved (High; proactive (open question sweep, enemy details)). The shots are ordinary pool shots, so the pool rules of SPEC-0029 Behavior 9 apply: a guarding hero facing the shot (shot direction against the hero's forward below zero) blocks it, takes max(1, a quarter of the defence-adjusted damage), which is 1 for a 4-point shot, and receives no poison. A reflecting shield Mote can send the shot back only for a shot element the Mote accepts; a shot of element 0 is always reflectable when a Mote is in the shield slot (SPEC-0029 Behavior 9).

### Dark Knight (row 139)

Monster type 64 variant 0, name "Dark Knight"; one table of animation ids and clips for all 42 records in play (the 41-clip set of the armoured knight rig). A visible, armoured brawler with four melee swings and no ranged attack, met on patrol in Market Town, Black Keep Grounds, Meridell Village and one wander group of six (pack 1098). Unlike the hidden minion kinds it has Display in default 1: it is drawn and hittable in every state and it uses the ordinary state-2 search (the rules of the Road and Ridge Brigands section: two-stage notice, alert and search clips), not state 21.

#### Identity and tunables

| Item | Value |
|---|---|
| Class, approach | Class 17; approach 4 (strafe); Can fly 0 |
| Hit points, body | 150; radius 3.0, height 5.0, weight 3.0; defence value 10.0 (SPEC-0036 damage formula); attack-manager weight 12 (approach 4: it can wait in line, stand-off radius 15.0); hostile; Display in default 1; element T 6 |
| Notice | View cosine 0.92388, awareness 100 (roll A always passes), timer 10 (cycle 12 ticks), range 10 to 50, chance 50 at 10 and 40 at 50, no line-of-sight flag; search timer float[180, 300) ticks |
| Turn | Hold aim weight 0.1 |
| Strafe band | 6.0 to 16.0 (hold between); desired distance 6 + 10 f (8.0 to 14.0) redrawn after every normal attack choice; backbiter factor 1.0 (no effect) |
| Recovery after an attack | int[60, 180] ticks |
| Slot cooldowns | All four slots draw int[0, 0]: a slot is never on cooldown |
| Missile defence | Hold 60, dodge 75 (74 of 100), block 0 |
| Melee defence | Dodge 75 for every swing class (74 of 100), block 0; defence timer int[120, 300]; Blocking Angle 0 (never guards) |
| Hit reaction | Ground: kind 0 (animation 57 = clip 26, 13 keys, gate 49, pushed back 5.5 per second) |
| Death | Animation 58 = clip 25 (56 keys, gate 220); corpse gone 510 ticks after progress 0.95 (about 720 ticks after death); it sinks after the first 30 of them |
| Socialize | Flag 1, pair radius 15.0 (separation at most 30), talk time float[120, 180), quiet countdown float[600, 900); the settled socialize rules apply (chat id 14 = clip 24, 38 keys, on a draw of 0; ids 111 to 114 are absent and play the idle) |
| Other | No steal; footstep shake class 0, rumble class 1; weapon volumes: weapons 1 and 2 radius 6.0 height 2.0, weapons 3 to 5 radius 4.0 height 2.0 |

Attack slots (all four melee; slots tested 3, 2, 1, 0; the slot bands overlap):

| Slot | Band (strict) | Chance (rolled below) | Arc (dot above) | Melee range | Damage and effect | Orient | Counter | Clips (phase ids 33 + 5 k + p) |
|---|---|---|---|---|---|---|---|---|
| 3 | 0 to 8 | 100 (99 of 100) | 0.9239 | 7.0 | 10, blockable, no status | 1 | none | B 49 = clip 16 (20 keys, gate 77, weapon 5 radius 4.0 at ticks 20 to 43 of B); others absent |
| 2 | 0 to 10 | 60 (59 of 100) | 0.707 | 15.0 | 50, blockable | 0 | none | B 44 = clip 10 (10 keys, gate 37, weapon 1 radius 6.0 from tick 16); D 46 = clip 11 (10 keys, gate 37) |
| 1 | 7 to 15 | 15 (14 of 100) | 0.707 | 12.0 | 50, unblockable (flag 0x1), curse (status 1) at chance 75 (75 of 101 draws), 30 to 60 s | 0 | trigger 5 (sequencer blocked with L1 held), chance 50 | B 39 = clip 13 (20 keys, gate 77, weapon 1 from tick 48 of B); D 41 = clip 14 (10 keys, gate 37) |
| 0 | 0 to 16 | 50 (49 of 100) | 0.707 | 13.0 | 20, blockable | 1 | none | A 33 = clip 17 (10 keys, gate 37); B 34 = clip 18 (10 keys, rate 1.5 then 1.0, gate 25 at rate 1.5; weapon 1 radius 6.0 ticks 6 to 10 of B); D 36 = clip 9 (12 keys, gate 45, backward 12.9 per second) |

Speed words: slot 0 wind-up 1.0, strike 1.5, recovery 1.0; all other slots 1.0. Knockback on the hero is 0 on every slot. Phase ids not listed have no clip and are skipped in the same tick; slots 1 to 3 have no wind-up, so their strike clip is requested on the first sequencer tick.

#### Animation ids and clips

| Id | Use | Clip |
|---|---|---|
| 0 (13, 15) | idle pick | clip 28 (40 keys, loops); fidgets 115, 116 = clip 31 (63 keys, gate 248), clip 32 (60 keys, gate 236) |
| 1 | agro idle pick | clip 23 (20 keys, loops) |
| 2, 4 | wander, patrol walk | clip 5 (30 keys, loops, 3.0 per second) |
| 3 | wander fidget | clip 6 (30 keys, loops, 1.6 per second) |
| 6 | patrol fidget | clip 21 (40 keys, one-shot, gate 156) |
| 7, 8 | sentry stand, fidget | clip 30 (40 keys, loops), clip 32 (60 keys, gate 236) |
| 28 | strafe forward (approach, charge-less pursuit) | clip 0 (15 keys, loops, 10.0 per second) |
| 29, 30 | circle (side gaits) | clip 1 (12 keys, +4.2 per second sideways), clip 2 (12 keys, -4.5 per second) |
| 31 | strafe hold | clip 23 (20 keys, loops) |
| 32 | strafe back off | clip 7 (12 keys, loops, -6.0 per second) |
| 53, 54, 55 | missile dodge, melee dodge | clip 3 and clip 4 (13 keys, gate 49, sideways 16.3 per second), clip 27 (10 keys, gate 37, backward 7.7) |
| 57 | hit reaction kind 0 | clip 26 (13 keys, gate 49) |
| 58 | death | clip 25 (56 keys, gate 220) |
| 16, 17 | look, lose interest | clip 21 (40 keys, gate 156), clip 29 (23 keys, gate 89) |
| 18 | alert | absent |
| 81, 82 | state 23 / hidden clips | clip 23 and clip 22 (not used by this kind: Display is 1, state 21 never runs) |
| 73 | victory pose | clip 24 (38 keys, gate 148) |
| 14 | chat | clip 24 |

#### Sounds, clip effects and footsteps

Block 355 (High):

- Loops held while the id stays: 2, 3, 4 and 11 -> 0 (walk), 28 -> 1 (run, the approach).
- Armour creak, cue 14: at once on 29, 30, 32 (circles and back-off), 55, 116, 126 and 127; from key 5 on 17, from key 10 on 6 and 16, from key 15 on 8. The strafe hold 31 is silent.
- Fight: 33 -> 3 (wind-up) and 34 -> 4 (slot 0), 39 -> 5 (slot 1), 44 -> 6 (slot 2), 49 -> 7 (slot 3, a kick), 36, 41 and 46 -> 8 (its swing was blocked), 53 and 54 -> 9 (sidestep), 57, 59 and 60 -> 11 (hurt), 58 -> 12 (dies), 14 and 73 -> 13 (laugh, chat and victory pose).
- 19 (named-target start) and 120 -> 2. A knight that notices the hero has no cue for it: id 18 is absent, so the first sound of the fight is its run loop or its swing.
- Clip effects: a swing trail between two points of attachment point 0's frame (the sword) for the whole clip on 34, 36, 39 and 46, so slots 0 and 1 draw a trail and slot 2's strike 44 and the kick 49 do not; the death 58 with 1201 on the ground at points 7 and 4 at 0.90. No clip shakes the camera.
- Footsteps: rumble class 1 and shake class 0, so its foot frames rumble the pad (magnitude 0.5, fading to nothing 30 units away) and never shake the camera. The walks, circles, back-off, both sidesteps and slot 2's strike carry foot frames.

#### Start, wake, return

1. Start: default word 5, 6 or 7 enters the default state on the first think tick (the start sets state 0 and the pre-step of the same tick runs the setter with the default word). Default 0 (one Meridell Village record) stands in state 0: no notice check, it wakes only by a hit or by its alarm group.
2. Wake from 5, 6, 7: the notice check (shared rules, Dark Knight values) passes on the one tick of each 12-tick awareness cycle. A pass enters state 2 (search countdown float[180, 300)); the state-2 handler runs on the same tick, aims at the stored hero position with blend 0.1, requests the look clip 16 (clip 21, 40 keys, 156-tick gate), and repeats the check with fresh rolls. A second pass on that tick or on a later cycle tick finds no alert clip (id 18 is absent from the table) and runs the setter with 19: the Dark Knight is in agro at once, with no further wait. If no pass occurs before the countdown ends, it requests the lose-interest clip 17 (89 ticks) and runs the setter with 0 afterward (state 0, then on the next tick the default state: there is no state-23 step because Display is 1).
3. Chance that a still hero within the cone is noticed per cycle: inside 7.0 units 1.0 (no roll B), otherwise (ceil(c) - 1) / 100 with c = 50 - 10 (d - 10) / 40: 0.49 at 10 to 12 units, 0.47 at 20 units, 0.44 at 30 units, 0.43 at 35 units; halved outside the cone. Expected wake: within one to three cycles (12 to 36 ticks) for a hero who stays; the search countdown allows 15 to 24 further tests.
4. Alarm group: a member entering agro broadcasts; Dark Knights in states 0, 3, 5, 6, 7 go to state 2 at their next group check (0 to 46 ticks later) and request id 18 directly. Because the table has no clip for 18, the lookup miss plays clip 0 of the table, which on the knight rig is the strafe-forward loop (15 keys, 59-tick gate, about 10 units per second of forward travel, so 9.8 units of forward slide over the wait), and the state-2 handler waits for that clip's gate and then enters agro: always 59 ticks after the request, with no notice roll in between (High).
5. A hit at any time wakes it into agro with doubled damage and a kind-0 reaction (13 keys, 49 ticks), from state 0, 2, 3, 5, 6, 7. Return to the default state: the leash (181 ticks without a route while the waypoint is 15.0 or more from the hero), the lost-sight search (above 120 ticks) or the victory pose end in the setter with 0, and the next tick's pre-step runs the default state (walk home and wander, patrol or stand).

#### Per-tick order (agro) and state table

Standard agro order. The outer switch starts at outer 0 and moves to outer 4 (strafe, inner 10).

| State | Action id and clip | Keys | Gate and exits |
|---|---|---|---|
| Set-up (outer 0) | agro idle pick 1 -> clip 23 (the strafe hold clip) | 20, loops | one tick, then outer 4 inner 10 |
| Strafe hold (inner 10) | 31 -> clip 23 | 20, loops | hold counts down from int[60, 180]; at 0 a roll int[1, 3]: 1 stay, 2 circle inner 8 (travels to the knight's right), 3 circle inner 9 (travels to its left) (a circle is refused to a stay while the strafe lock is above 0) |
| Circle (inner 8 / 9) | 30 / 29 -> clip 2 / 1 | 12, loops | steer 2.0 to the side; sideways about 4.5 / 4.2 per second; hold int[60, 180]; ends at hold 0 (back to inner 10), blocked (lock 120), d > 16 (approach) or d < 6 with the lock below 1 (back off) |
| Approach (inner 7) | 28 -> clip 0 | 15, loops | 10.0 per second (0.167 per tick); ends when d < desired (8 to 14) |
| Back off (inner 11) | 32 -> clip 7 | 12, loops | 6.0 per second backward toward the point 16 from the hero; ends when d > desired or it is blocked (which also starts the 120-tick circle lock) |
| Slot 3 swing | 49 -> clip 16 | 20 | s = c + 1; window from s + 20; first touch of a level hero 2 to 4 units ahead s + 20; gate s + 77; end path s + 78 |
| Slot 2 swing | 44 -> clip 10 | 10 | s = c + 1; window s + 16 to s + 37; first touch of a level hero s + 19 up to 8.0 ahead, s + 20 at 8.5 to 9.0, s + 21 at 9.5 to 10.0 (the bodies never come closer than 4.175); gate s + 37; end path s + 38 |
| Slot 1 swing | 39 -> clip 13 | 20 | s = c + 1; window s + 48 to s + 77; first touch of a level hero s + 49 up to 8.5 ahead, s + 50 at 9.0 to 11.5, s + 49 at 12.0; gate s + 77; end path s + 78 |
| Slot 0 swing | 33 -> clip 17 then 34 -> clip 18 | 10, 10 | A requested at s = c + 1 (after any approach to 13.0), gate s + 37; B requested then (rate 1.5), window B + 6 to B + 10 (s + 43 to s + 47). A level hero straight ahead is touched on B+7 up to 10.5 ahead, on B+10 at 11.0 and not at all from 11.5 to the range of 13.0. After a hit the clip finishes at rate 1.0: a hit on B+7 gives gate B+33 and end path B+34 (s+71), a hit on B+10 gate B+32 and end path B+33 (s+70); no contact: gate B+25, end path B+26 (s+63). |
| Blocked swing (state 4) | D 36 -> clip 9 (slot 0), D 46 -> clip 11 (slot 2), none for slot 3, D 41 for slot 1 (never blocked) | 12, 10 | blocked on the hit tick; state 4 on the next tick; gates 45, 37; then state 5 and the end path |
| Melee dodge (outer 5) | 55 -> clip 27 | 10 | gate 37, then the defence exit (hold int[120, 300]) |
| Missile dodge (outer 6) | 53 or 54 -> clip 3 / 4 | 13 | gate 49, then the defence exit |
| Hit reaction kind 0 (outer 10) | 57 -> clip 26 | 13 | gate 49 after the last hit, then outer 0 |
| Wait in line (outer 12) | walk 2 -> clip 5 | 30 | stand-off point 15.0 from the hero (SPEC-0038 Behavior 45) |
| Victory pose (state 10) | 73 -> clip 24 | 38 | gate 148, then the default state |
| Dead | 58 -> clip 25 | 56 | plays once |

#### Attack chooser

Each tick while the hero is attackable, recovery is below 1 and the outer sub-state is 1, 3, 4 or 11: slot 3 (0 < d < 8, facing within 22.5 degrees, 99 of 100), then slot 2 (0 < d < 10, within 45 degrees, 59 of 100), then slot 1 (7 < d < 15, 14 of 100), then slot 0 (0 < d < 16, 49 of 100). A route to the hero is required for a slot only when d is 10 or more (a melee slot with no charge passes when a route exists or d < 10). With the Dark Knight facing the hero (the hold state turns him there; a circle can face beside the hero near a mesh corner, the more so with the Knight's radius of 3.0, and beyond 22.5 degrees slot 3 then fails its arc; SPEC-0038 Behavior 51, item 6), the per-tick chance of starting some attack and which slot: d < 7 about 99.8 percent (slot 3 99 percent); 7 to 8 slot 3 99 percent; 8 to 10 82 percent (slot 2 59, slot 1 6, slot 0 17); 10 to 15 56 percent (slot 1 14, slot 0 42); 15 to 16 slot 0 49 percent. Because there is no cooldown, the next attack starts as soon as recovery (int[60, 180]) ends, at the per-tick chances above. A melee slot with d above its range first walks toward the hero (gait 0, id 28 at 10.0 per second, the step dropped within the sum of the radii 3.0 + 1.175): slot 3 to 7.0, slot 1 to 12.0, slot 0 to 13.0. After a choice the desired distance is redrawn.

#### Movement

Strafe archetype with the settled rules (hold 60 to 180 ticks then a draw of stay, inner 8 (travels to its right), inner 9 (travels to its left); circle with the strafe lock; approach beyond 16; back off below 6). The Dark Knight is slow: approach 10.0 per second, circle 4.2 to 4.5, back off 6.0, wander and patrol 3.0 per second; the hero (13.5 walking, 19.3 running) out-walks every gait of the knight. An approach is steered; a swing's own root travel carries it forward 0.9 to 11.3 per second during the strike clip (slot 2: 11.3 per second, so it closes distance by up to 7 units during its 37 ticks).

Movement table (row 139; ground; radius 3.0; ground turn 0.1; strafe band 6 to 16, desired 8 to 14):

| Mode | Source | Clip (keys) | u/tick | u/s | Turn | Exit |
| --- | --- | --- | --- | --- | --- | --- |
| Wander, patrol, walk home, wait in line | root | 2 or 4 (30) | 0.050 | 3.00 | steer | arrival 0.5, notice |
| Named-target follow (state 9) | root | 11 (30) | 0.027 | 1.60 | steer | distance rule |
| Approach (inner 7), above 16; sequencer state 0; every missing id (20 to 26, the alert 18, the emerge 10) | root | 28 = clip 0 (15) | 0.167 | 10.01 | steer | d below desired |
| Hold (inner 10) | none | 31 (20) | 0 | 0 | aim 0.1 | int[60, 180] ticks, then the roll |
| Circle inner 9 / inner 8 | root, sideways | 29 / 30 (12) | 0.070 / 0.075 | 4.22 / 4.52 | side gait (SPEC-0038 Behavior 51, items 6 and 7) | hold count, blocked, band |
| Back off (inner 11), below 6 | root, facing away from the point steered to | 32 (12) | 0.100 backward | 5.98 | steer, back gait | d above desired or blocked |
| Confused (outer 11) | root | 69 (20) | 0.074 | 4.44 | random 0.05, then steer to the old goal ("Agro: idle pick, defence and counters") | status end |
| Hit (kinds 0 and 2, heavy 64) | root | 57, 60 or 64 (13) | | back 4.72 over 52 ticks | snap to attacker | gate |
| Dodge 53 / 54, 55 | root | (13), (10) | | side 14.16 over 52; back 5.15 over 40 | | gate |
| Corpse | root | 58 (56) | | back 1.33 over 224 ticks, nothing held | kept | timer 510 |

With turn 0.1 the knight's hold tracks a moving hero slowly (a 90-degree change needs about 22 ticks to come within 10 degrees). Its dodge (14.16 sideways in 52 ticks) is faster than any of its walks. A group alarm makes it play clip 0 (the walk) for 59 ticks before agro, sliding about 10 units forward (SPEC-0038 Behavior 3).
#### Hit and hurt windows

Slot 3: B requested at s = c + 1, weapon 5 (radius 4.0) live from s + 20 to s + 43 (clip keys 5 to 10), one hit of 10 per window; slot 2: weapon 1 (radius 6.0) live from s + 16, one hit of 50; slot 1: weapon 1 from s + 48, one hit of 50 plus the curse roll; slot 0: weapon 1 from B + 6 (s + 43) to B + 10, one hit of 20. In every slot the window start is not the hit tick: the hit comes on the first window tick on which the weapon touches a hero capsule, which depends on where the hero stands (first-touch ticks in the state table; slot 0 first touches a level hero on B + 7, not B + 6). A hit on the hero is the strike test of SPEC-0038 Behavior 13 (the hero's capsules against the weapon volume). Hit damage before armour and shield: 10, 50, 50, 20. A guarding hero (L1, facing the Dark Knight) blocks slots 0, 2 and 3 and not slot 1: a blocked swing puts the knight in state 4 and still costs the hero its damage minus the shield's stat A, then armour (SPEC-0036, Enemy attack damage to a hero); blocking slot 0 or 2 at 7 < d < 15 opens slot 1 as a counter (chance 50 per tick of the blocked state, which lasts 45 or 37 ticks, so almost certain when the hero holds guard). The Dark Knight is hittable in every state except its dodges (outer 5 and 6) and while dead; hurt shapes (High): body capsule length 2.55 radius 1.45 and eleven limb capsules of radius 0.6 to 1.03.

#### Weapon reach

Conventions are those of "Weapon reach tables" in the shared field behaviour. Row 139; High. Ticks in this table count from the tick on which the slot's clip is requested (for slot 0 that is B above); the first-touch ticks in the state table are authoritative. The Spirit Sword (rows 140 and 141) has the same figures.

| Slot (phase, clip) | Weapon | Window ticks (level contact) | Centre forward / up / side | Tor ahead, at the tick | Tor ahead, from the start | Tor feet vs origin |
|---|---|---|---|---|---|---|
| 0 (B, clip 18) | w1 (6.0 x 2.0) | s+6 to s+10 (s+7 to s+10) | 3.3 to 4.9 / 1.2 to 4.0 / -3.1 to 2.9 | 3.0 to 9.4 | 4.9 to 11.3 | -7.0 to 9.0 |
| 1 (B, clip 13) | w1 (6.0 x 2.0) | s+48 to s+77 (s+48 to s+77) | 1.4 to 4.4 / 0.1 to 5.2 / -2.4 to -0.6 | -4.0 to 10.8 | -0.9 to 15.0 | -8.5 to 10.0 |
| 2 (B, clip 10) | w1 (6.0 x 2.0) | s+16 to s+37 (s+16 to s+37) | 0.3 to 4.6 / 1.1 to 2.5 / -2.6 to -0.6 | -0.4 to 6.4 | 1.8 to 13.5 | -8.0 to 8.0 |
| 3 (B, clip 16) | w5 (4.0 x 2.0) | s+20 to s+43 (s+20 to s+43) | 0.0 / 1.9 to 2.4 / -0.5 to -0.3 | -4.2 to 4.7 | -1.3 to 8.3 | -4.6 to 6.1 |

Slot 0 never touches a hero closer than 3.0 ahead; slots 1 and 2 reach 10.8 and 6.4 ahead at the tick and 15.0 and 13.5 from where the knight started (the clips carry it forward). The weapon 5 jab of slot 3 stays close to the body (4.2 behind to 4.6 ahead).

#### Defence and counters

Melee: once per hero swing (hold below 1, not in a reaction, not mid-attack except sequencer states 0, 1 and 5, hero within 8.0 and in front), a dodge on 74 of 100 swings of any class (clip 27, 37 ticks, then a hold of 120 to 300 ticks with no further defence). Missile: a 74-in-100 roll on every tick a live shot is on course inside 60 ticks (clips 3 and 4, 49 ticks; practically every shot). The hold after any dodge (120 to 300 ticks) means one dodge per 2 to 5 seconds; swings in that window land. Counters: slot 1 only, trigger 5 (above). The hit reaction does not trigger a counter (no slot has trigger 6).

#### Hero actions against this enemy

| Hero action | Result |
|---|---|
| Stands within 7 units of a patrolling knight | Noticed on the next awareness tick (within 12 ticks); agro on the same tick if the repeat check passes, otherwise within a few cycles |
| Stands at 12 units | About 49 percent per cycle; the knight circles at about 4.4 per second and attacks with slot 0 (20) or slot 1 (50 and curse) every 100 to 270 ticks |
| Closes inside 8 | Slot 3 (10 damage, 77 ticks) at 99 percent per tick when the knight faces within 22.5 degrees; slot 2 (50) and slot 0 (20) at the ranges above |
| Quick, normal or heavy swing inside 8 | Dodged on 74 of 100 swings, then no dodge for 120 to 300 ticks |
| Roberta's shots | A 74-in-100 roll on every tick a shot is on course (practically every shot is dodged); a dodge is followed by 120 to 300 open ticks. Her wand and Tor's Wooden Sword (stat A 4) deal 0 anyway: the defence value 10 absorbs every swing and shot (an absorbed hit still wakes it and costs magic). In the Act 2 route the Dark Knights of pack 1098 are met by Tor alone |
| Guards (L1) | Slots 0, 2 and 3 are blocked and may be answered by slot 1; slot 1 hits through the guard |
| A landed hit | Damage (150 hit points, defence value 10; doubled out of agro), reaction 49 ticks that cancels the swing, no counter |
| Alarm group | Group members wake within 46 ticks, slide forward about 10 units during a 59-tick wait, then enter agro |

#### Edge cases for implementers

- Dark Knights are never hidden and never use state 21. A port that gives them the Minion decloak is wrong; a port that gives them the Brigands' alert clip is wrong too: id 18 is absent, so a noticed knight is in agro on the tick of the second pass.
- All four slot cooldowns draw 0 to 0, but the recovery int[60, 180] and the choice rolls decide the pace; slot 3 at 99 percent dominates inside 8 units, which makes the fastest and weakest swing (10 damage, 77 ticks) the common one.
- The swing clips carry strong root travel (slot 2 moves the knight forward about 7 units), but the chase stop (step dropped within 4.175 of the hero, the sum of the radii) covers sequencer states 0 to 3, so the whole swing: a knight that chose slot 2 at 9 units ends 4.175 from a hero who stands still, not inside him. Only the recovery phase and the blocked phase (states 4 and 5) are free of the stop, and there the body push keeps the two apart.
- Weapon 1 has radius 6.0: slot 2 and slot 1 hit from farther than the nominal range of 12 to 15 units suggests only if the swing clip's weapon moves that far; use the melee ranges for the approach and the volume for the hit.
- The group of six in pack 1098 (one of two sets of six, chosen by flag 31) wanders over a 90-unit square without pausing and socializes; the Market Town knights patrol 10 different paths with pauses of 50 to 300 ticks.
- Default 0 (one record): idle until hit or alarmed.

#### What a port most likely gets wrong

1. Treating it as one of the hidden minions: it is visible and hittable from the start and has real search and alert behaviour.
2. Playing an alert clip that does not exist: the second notice pass goes to agro immediately.
3. Using the slot order as a priority list from slot 0: the order is 3 first, and slot 3 (10 damage) is the usual swing at close range.
4. Giving the knight cooldowns: none exist; only recovery and the rolls.
5. Missing the unblockable curse of slot 1 and its counter use after a blocked swing.
6. Forgetting the 74 percent dodge with a 120 to 300 tick quiet period after each dodge.
7. Giving it a fast gait: approach 10.0, circle 4.4, back off 6.0 per second.

#### Test vector

Dark Knight in agro (t = 0 the tick the setter ran), hero standing still 12 units in front, hero guard off. t = 1 set-up. From t = 2 the per-tick chance of starting an attack is 56 percent (slot 1 14 percent, slot 0 42 percent), so the first choice is at t = 2 with 56 percent, t = 3 with 25 percent, later otherwise (mean 2.8). Slot 0 at c: d = 12 is inside its range 13, so s = c + 1 with no approach, A to s + 37 (A has no root travel), B requested at c + 38. At 12 units slot 0 misses (end path c + 64); at 10 it touches at B+7 (c+45). Slot 1 at c: window from c + 49, contact at 12 units on c+50 (50 damage and curse on 75 of 101 draws), end path c + 79. Recovery int[60, 180] follows the end path, then the next choice at 56 percent per tick, so one attack every 130 to 270 ticks. The knight does not stay at 12 units: each swing carries it forward (a slot 0 from 12 ends 9.7 away, a slot 1 ends 8.9 away) and it backs off only once it is inside 6 units, so later swings land and slots 2 and 3 come into range. In 600 ticks: 3 to 5 attacks (mean 3.8: 1.7 of slot 0, 0.6 of slot 1, 1.2 of slot 2, 0.4 of slot 3) and about 97 damage (30 to 170 in 90 of 100 runs) on a hero who never moves, with a 74 percent curse on each slot-1 hit; from any start between 5 and 14 units the mean is 77 to 115, and over a full minute it settles at about 9 per second (Medium: computed from the hit ticks, root travel, pauses and choice rolls; the sideways circling is left out). Over the same window a hero who strikes it is dodged on 74 of 100 swings.

#### Open questions

- Weapon contact geometry (volume anchor and the hero's capsule pose). Resolved by the general rule of the shared field behaviour. The distances are in the Weapon reach table. Stand-in only for a port without attachment frames (rewrite choice): a window hits when a level hero is inside the "at the tick" range of the slot's row (4.2 behind to 4.7 ahead for weapon 5, and for weapon 1 3.0 to 9.4, -4.0 to 10.8 or -0.4 to 6.4 ahead by slot).
- Whether the group-alarm wait (clip 0 as id 18) ends at that clip's 59-tick gate with the full forward slide: Resolved (High). The animation request stores the requested id (18) as the current animation even when the table has no such id, so the state-2 handler sees "alert playing", does not request the look clip, and waits for the progress gate of the clip that actually plays (clip 0, 59 ticks) before entering agro. The clip's root travel moves the knight by the ordinary root-motion rule, about 10 units forward over the wait.
- Which wait clip a Dark Knight with a nonzero +0xC4 sentry plays (it holds the placed facing): Resolved (High). The shared sentry state applies: it aims at the stored look point every tick and plays animation 7, the stand clip 30 (the fidget animation 8 is not used while the flag is nonzero). Two Dark Knight placements use it (one in Black Keep Grounds, one in Market Town).



## Act 2 encounters (the kinds Roberta can meet, and the Dark Knights Tor meets before her)

Confidence: High for the placements, row values, binding, alarm and defence rules (SPEC-0006, SPEC-0038 Behaviors 3, 6, 37 and 44); Medium-High for the shot timings; Medium for the fight totals, which are arithmetic over those rules for a player who presses at the fastest rhythm. No Act 2 goal needs a kill except the practice book of the library lesson (SPEC-0044); every other enemy can be left alone.

**Who stands where.**

| Pack, set | Enemies (home points and default modes are in the census of SPEC-0039, SPEC-0043 and SPEC-0044) |
|---|---|
| 1098, set 0 (before the act start; Tor, swap mode 0) | six Dark Knights (row 139), wander square 90, one 18 units from the arrival point; the Darkest Faerie, King Skarl and four summon-reserved Warriors stand in set 9 |
| 1335, set 0 (after the bed, until the west stairs) | 13 minions: Grunts rows 184, 187, 185, 183, 188, 187; Magicians rows 199, 201, 199, 202; Archers rows 192, 195, 195. Two Grunts and one Magician wander or stand near the hall, one Magician sentries at (224.3, 0.4, 150.4), nine are hidden (state 8, emerge distance 10 to 30). Alarm group 3 joins the two Grunts at (-163.8, 5.3, 53.8) and (-140.6, 5.3, 79.4) |
| 1335, set 1 (after the west stairs) | 14 minions: Grunts rows 185 and 185; Magicians rows 199, 199, 197, 197; Archers rows 192, 195, 194, 195, 190, 194, 190, 194. Alarm groups 2 (Grunt and Magician at the west), 5 (the two sentry Archers in the east), 4 and 6 (single members) |
| 1344, set 2 (the first step of 1344's thread as the current world, after the bed) | nine wanderers: Grunts rows 185, 189, 188, Warriors rows 208 and 209, four Archers row 194; no group, no drop; the Warrior of row 208 stands at (0.0, 7.4, -100.5) beside the crossing |
| 1299 (embedded) | three Evil Harris row 150 (wander square 100) |
| 1327, set 2 (post-bed visit) | five Biting Spellbooks row 134 (wander square 50, drop group 2); the practice Shooting Spellbook row 135 is set 0 of the lesson, state 0 |

**Rules that apply to all of them.**
- Navigation mesh. At the start of its think loop every class-17 enemy takes the first mesh of the kind it needs (ground for Can Fly 0, flying for Can Fly 1 and 2) that contains its home point, and keeps it (SPEC-0038 Behavior 6). Every Act 2 home point lies in such a triangle except one Archer of the 1344 set at (72.3, 51.7, -186.1), which has no flying mesh under it and stays at its home point. So the 1344 wanderers do walk, each over its own mesh (R = 0 picks a random triangle centroid): the Warrior of row 208 over a 29-triangle ground mesh around the crossing, the flyers over one 187-triangle mesh.
- Binding. Every set above is a slot loaded with keep true, so its cap is 6 bound characters (the embedded block of 1299 also 6): of the 13 or 14 hall minions at most six are alive in the world at a time, chosen nearest first within 280 units, and the next nearest binds when one dies or is released. A released character rebinds fresh at full health at the place it was released (SPEC-0006).
- Alarm groups. One board per world with no radius; a member entering agro posts for 100 ticks; members in states 0, 3, 5, 6, 7 and 14 go to state 21 0 to 46 ticks later (they still pass their own notice check or give up), state-8 members emerge and enter agro at once; a hidden Display-0 enemy cannot notice the hero while another Display-0 enemy of a different group (neither 255) is in agro or in its alert (state 2), if that enemy's entity id is low enough to be visited ("Notice gate between groups" in the shared section).
- Reload and leaving. A movie reload of a pack forgets the kills of that pack; a teleport or a driver release stores them; a character that is released or whose world is unloaded loses all state, and no enemy follows Roberta through a world change. Inside one world an enemy with a route follows without a distance limit; it gives up after 181 ticks without a route while its waypoint is 15.0 or more from her, or after the lost-sight search (120 ticks at the search point of SPEC-0038 Behavior 44).
- Drops. A killed minion pays its record's drop ordinal: group 2 (40 percent coins 10 to 40; item 30 percent) for hall ordinals 0, 1, 3 of set 0, ordinals 0, 1 of set 1 and all five spellbooks; group 0 (50 percent coins 25 to 75; item 50 percent, of which 60 percent a Mote, the Fire Mote 160 at 15 percent of those: 4.5 percent per kill) for the other hall minions; two Archers of set 1 and the whole 1344 set, the Harris and the practice book pay nothing.

**Defence against Roberta's shots, per kind** (single roll q per tick; look-ahead L; dodge clip; hold after the exit):

| Kind | q | L | Dodge clip | Hold after the exit | Hit-reaction gate |
|---|---|---|---|---|---|
| Grunt (rows 183 to 189) | 0.09 | 120 | 37 | int[120, 300] | 37 |
| Magician (197 to 202) | 0.49 | 120 | 37 | int[30, 120] | 77 |
| Warrior (204 to 210) | 0.99 | 60 | 37 | 0 | 49 |
| Biting and Shooting Spellbook (134, 135) | 0.29 | 180 | 61 | int[30, 60] | 37 |
| Evil Harris (150) | 0.99 | 180 | 57 | int[60, 120] | 116 |
| Dark Knight (139) | 0.74 | 60 | 49 | int[120, 300] | 49 |

A shot that needs n ticks to arrive after it is first on course is dodged with probability 1 - (1 - q)^n; every landed hit restarts the reaction and, until the gate has run out after the last hit, no defence and no swing happens (SPEC-0038 Behavior 44).

**Worked fights** (wand 111, quick chain pressed at the fastest rhythm: shots leave 24 and 32 ticks apart, damage 5, 5, 10, magic 5, 5, 10 paid at the hit, chains start at least 107 ticks apart, arrival gaps 24, 31 down to 24, and 52 to 59 between chains; first hit on an unaware enemy doubled; no Mote bonus because no Act 2 enemy has type 4). The Fire Mote changes the damage to 5, 5, 11 and the cost to 1 magic and 2 Mote charge per hit.

| Enemy | Health | Landed hits | Magic plain | Magic with the Fire Mote | Time | Remarks |
|---|---|---|---|---|---|---|
| Grunt, 12 units | 50 | 7 | 45 to 50 | 7 | 4.5 s | about 9 shots fired; the Grunt's 37-tick lock is bridged inside a chain, not between chains, so it may dodge the first shot of the second chain |
| Magician, 25 units | 80 | 12 | 80 | 12 | 6.6 s | locked for the whole fight after the first landing; a counter bolt (136-tick wind-up) is cancelled by the next landing |
| Warrior, 15 units | 100 | 3, then none | 20 | 3 | never dies | the first chain (10 + 5 + 10) lands on a decloaking Warrior, then it dodges every shot with no window; walk away |
| Practice book (lesson 233, state 0), 12 units | 35 | 5 | 30 | 5 | 3.7 s | first landing 10 (doubled); 4 or 5 hits, and the time varies with the dodges between chains from 2.3 s to more than 10 s |
| Biting Spellbook, unaware, 10 units | 35 | 5 | 30 | 5 | 4.8 s | the time varies as for the practice book; already in agro: about 15 to 18 shots, typically 8 to 10 s and between about 5 and 20 s |
| Evil Harris, unaware, 10 units | 75 | 11 | 70 | 11 | 5.9 s | already in agro: 13 shots, 11 hits, 75 magic, 7.3 s (the first two shots are dodged) |
| Dark Knight | 150 | none | - | - | - | defence 10: the Wooden Sword (4, 8 and 3 on its three swing kinds), her wand and her Fire full release all deal 0 |

Fire full release (hold 80 ticks): 10 damage plus 25 burn over 12 s (not on a type-1 target: Grunt row 183, Magician row 197), 20 magic and 25 Mote charge paid at launch whether or not it hits; no better than the chain in any row above.

Damage taken if she stands still and never guards: Grunt 50 or 25 per swing with a 50-in-101 status roll (about 15 health per second, 150 in ten seconds), Magician 25 per bolt (one per 340 to 600 ticks), Warrior 7, 7 and 45 (10 to 15 per second), Biting Spellbook 30 or 20 and Harris 10 per swing only while she faces away, Dark Knight about 9 per second at any starting distance from 5 to 14 units (its first swing from 12 units often misses, but it ends closer and the next ones land). By row the Grunt does about 13 per second (row 183), 15 (rows 184 to 188) and 20 (row 189) over the first ten seconds. With the rhythm above the reaction cancels every swing before contact and she takes about nothing; each missed beat costs about one Grunt swing or Magician bolt. A guarding Roberta with the library book (stat A 20) takes: melee swing damage minus 20 (Grunt slot 1 25 to 5, Warrior 7 to 0, Harris 10 to 0, bite 30 to 10, lunge 20 to 0); shots a quarter of what is left after the 20 are taken off, with a minimum of 1 (Magician bolt 25: 1; Shooting Spellbook 30: 2); the Grunt's 50-damage swing and the Warrior's flurry cannot be guarded. Roberta walks 13.5 and runs 19.3 units per second: she outruns every kind here except the Magician's 20-unit approach.

## Distances and ranged reach (every kind of this spec)

Confidence: High for the row values and the rules (SPEC-0038 Behaviors 3, 4, 7, 13, 23, 44 and 45; SPEC-0029 Behaviors 9, 13 and 13a), for the emit points (posed strike clip of the most common record group, cross-fade with the clip before it and root travel included) and for the flight, landing and hit ticks, straight shots and arcs alike, in the case they describe (flat ground, hero standing still straight ahead, feet level with the enemy's ground, scatter 0). The melee weapon reach is in each kind's own section and is not repeated here. The Rogue, the Skeleton Fighter and the Ixi Henchman row 160 are in SPEC-0063.

**A wall behind the shooter.** A shot faster than 1.0 per tick can be ended in the air, without a burst, by a wall behind the shooter: up to 8 units behind the start at speed 2.0, up to 27 at 3.0 (High; SPEC-0029 Behaviors 9 and 13a). The reaches below take no account of it.

**Flyers without a flying mesh in Act 4 (High for the rule, Medium for the times).** Packs 1350 and 1358 hold no flying mesh, and the six trigger rooms of pack 1382 have none under their places. So 8 placed flyers of 1350, 11 of 1358 and 17 of 1382 (sets 1 to 6), and the Grunts called there, have no mesh for their whole life (the general rule and the other packs: SPEC-0065, Edge cases, No flying mesh). In agro the Archers, Magicians and Wizards among them stand still, turn to the hero and shoot; the Grunts take the walking step and fly off toward negative x and negative z, unless the hero is within 10 in front of them at the start. The 181-tick leash always runs for them: 181 ticks without an attack, dodge or hurt end the fight, except while the hero is within 15 of the place where he was last seen once he has been lost from sight. Archers and Magician rows 200 and 202 are ready again within 180 ticks, so they stay for as long as the hero is inside their shot band (from 10 up to 100 for Archers, up to 60 for Magician 202) and leave after about 3 s when he is outside it. Magician rows 197 to 199 and 201 leave after one bolt, about 6 s. Wizard rows 211, 214 and 215 leave after their ready attacks (6 to 8 s), row 212 fires three to five shots first (14 to 23 s), rows 213 and 216 one to three. Grunts do not give up by this leash.

**Reading the tables.** d is the distance from the enemy to the selected hero, as the agro machine measures it. The notice band is the row's near and far range; a hero standing still scales both by 0.7 and a running hero by 1.75 (SPEC-0038 Behavior 18); through a wall the band is scaled by F2 instead (0 for a standing hero) unless the row sees through walls. The sight cone only halves the notice chance outside it; it is not a hard edge. "Walk-in target" is the drawn desired distance (min + (max - min) x f, f from 0.2 to 0.8), redrawn after every normal attack choice; "back-off point" is the point that far from the hero on the hero-to-enemy line. A slot is chosen only while its band holds strictly and the hero is inside its arc; a melee slot then walks in until d is at most its close-in distance. "Last seen + x" is the lost-sight search point: the last-seen point moved x back toward the enemy, along the horizontal line from the hero to the enemy (SPEC-0038 Behavior 44, outer 9). Shared by every kind and not repeated: hold sub-states face the hero every tick with the row's turn weight (there is no separate facing distance); the strafe circle steers to a point 2.0 to the side every tick with the side-gait turning of SPEC-0038 Behavior 51 (items 6 and 7), not the row's weight: it faces the hero and keeps d, except near a mesh corner, where it faces beside him and d changes by up to one step per tick either way (more often for large bodies and small triangles); a back-off uses the back-gait turning of the same item 6: away from the point steered to, which is at the hero in open mesh, beside him near a mesh corner and up to turned round when the retreat point lies outside the mesh; the only leash is 181 ticks with no route to the hero while the walk waypoint is 15.0 or more from the hero (an enemy with a route never gives up by distance); the lost-sight search gives up after 121 ticks at its point; streaming releases an enemy beyond 280; a melee slot with no charge and no route is still allowed below d = 10.0; the chase stop is the enemy's radius + 1.175 (the hero's body radius, both heroes); the "confused strike" distance, radius + 1.425, is only where a confused enemy rolls its attack choice a second time per tick (it attacks at the usual bands as well); the wait-in-line square is the side of the square around the hero in which a held-back enemy picks its stand-off point (later picks use 50), and keep-distance kinds are never held back. Hover heights are above the hero's feet (Can Fly 1: min(max fly height, 0.2 d), at least ground + 2; Can Fly 2: the hero's own height).

**Ranged reach.** s is the tick the strike clip B is requested (c + 1 when the slot has no wind-up clip; after the wind-up gate otherwise, see each kind's timing). The emit point is given on the release tick as side, up and forward from the enemy's feet in its own frame (side is the model's x axis), root travel of the clip included; it turns with the enemy. The point is read from the weapon frames the animation system builds at the end of the tick before the release tick: the pose is the one of the previous animation pass (cursor before its advance) and the enemy's position is the one before that pass's own root step, because a pass's root step (the record of the key the cursor is on, not blended with the next key, times the clip speed) is added to the position only at the start of the following tick. So at release tick s + j the travel counted is the sum of the root steps of passes 0 to j - 2 (High). The vertical part of a root step is not counted for a ground enemy on level ground (it is projected away). A release inside the strike clip's cross-fade (only the Spore Monster's here, on s + 4 in a fade of 8 ticks, and the 0-damage Magician bolt, on s + 4 at the end of a fade of 4) is posed from the blend of the clip before and the strike clip. Every shot makes its first move on the release tick itself, so a shot that touches on its n-th move hits on release + n - 1. Every shot aims once, at release, from the emit point at the hero's feet + (0, 2.5, 0) for straight and homing shots or at the feet for arcs, plus the row's scatter; there is no lead. The hit volume is the shot's sphere against the hero's body cylinder (radius 1.175, height 3.5, the same for Tor and Roberta), tested only at the positions after each move (SPEC-0029 Behavior 13a): between his feet and 3.5 above them a shot touches when its centre is less than 1.175 + its radius from his axis, so a shot of radius 0 touches too when its centre is inside the cylinder. Every shot is stopped by the hero, a facing guard, the ground and the world once 2.0 from its start, and its lifetime; other enemies never stop it. "Reach" is the farthest standing hero (feet level, straight in front, scatter 0) that is still hit. A lob whose row has an area radius (Minion Wizard rows 211 and 215 only) keeps a damaging patch where it lands: a grounded hero inside the radius 5.0 is hit from the 61st tick after the landing, at most every 60 ticks (SPEC-0029 Behavior 9, Area mode); there is no splash at the moment of landing, and the other arcs simply end there. Worked examples: hero standing still at distance D, scatter 0, enemy facing the hero.

| Kind, row, slot | Fires when | Release tick; emit point (side, up, forward) | Flight | Lifetime; travel; reach | Radius | Hero at D: tick of the hit |
|---|---|---|---|---|---|---|
| Minion Archer 190, 191, slot 3 | 10 < d < 100, in front, airborne; holds 15 to 60 | s + 56; (-0.61, 3.90, -1.42), the Archer hovering min(15, 0.2 d) above the hero | straight 2.0 per tick | 35; 72; 70.0 | 0.05 | 12: s + 62; 20: s + 66; 30: s + 71; 50: s + 81; 70: s + 91 |
| Minion Archer 192 to 196, slot 3 | as above | s + 44; (-0.27, 3.74, -1.05) | as above | 35; 72; 70.5 | 0.05 | 30: s + 59 |
| Minion Wizard 211, slot 0 (lobbed summon) | 10 < d < 60, in front, fewer than 4 counted Grunts (most places count none, see the Wizard's chooser) | s + 48; (0.24, 4.93, 0.85), the Wizard at the hero's height | arc at 1.0 per tick, aimed at the feet, touches no one | lands when its centre is 1.0 above the ground | 1.0 (no hit test) | lands and binds a Grunt: 15: s + 59, 12.9 from the Wizard; 30: s + 73, 26.9 from the Wizard |
| Minion Wizard 211, slot 1 (one fire lob) | 10 < d < 60, in front | s + 108, once (Release note of the Wizard's rows); (-2.25, 7.30, 1.45) | arc, speed 4.0 at d 60 ramping to 0.04 at d 10; scatter U[0, 10] | lands | 0.1 | scatter 0: 12: s + 166; 20: s + 121; 45: s + 119; 30 and 59: lands at the hero's feet (s + 119, 122) without touching, because one step is longer than the cylinder. With the row's scatter about 23 in 100 lobs touch him at 12, 19 at 20, 8 at 30, 16 at 45, none at 59; a further 18, 33, 42, 29 and 51 in 100 land within 5.0 of him |
| Minion Wizard 212, slot 0 | 0 < d < 100, within 7.5 deg | s + 108; (-0.57, 5.06, 6.07), the clip carries the Wizard 2.88 forward by then | straight 3.0 | 33; 102; 109.7 | 0.5 | 10: s + 108; 30: s + 115; 60: s + 125 |
| Minion Wizard 212, slot 1 (poison orb) | 0 < d < 100, in front | s + 156; (-1.11, 7.90, 3.15) | straight 0.06 per tick | 1666; 100; 105.5 | 1.5 | 10: s + 251 to s + 255; 30: s + 567 or s + 568 (the Wizard's small bob shifts it) |
| Minion Wizard 213, slot 1 (one homing shot) | 0 < d < 100, in front | s + 20, once; emit point 1 (0.15, 5.01, 3.73) | homing: launch 1.0, then 0.75 old direction + 0.25 toward the hero's feet + 2.0 each tick (speed at most 1.0) | 200; at most 200; 206 | 0.5 | 15: s + 29; 30: s + 44; 60: s + 74 |
| Minion Wizard 214, 216, slot 1 | 0 < d < 100, in front | s + 108; (-0.57, 5.06, 6.07) | straight 2.0 | 50; 102; 109.7 | 0.5 | 15: s + 111; 30: s + 119; 60: s + 134 |
| Minion Wizard 215, slot 1 (one slow lob) | 10 < d < 60, in front | s + 108, once; (-2.25, 7.30, 1.45) | arc, 0.5 at d 60 ramping to 0.02 at d 10; scatter U[0, 10] | lands | 0 | touches a hero who stands still when its centre falls inside his cylinder (2 damage and slow, and then no patch); scatter 0: 12: s + 412; 20: s + 209; 30: s + 196; 59: s + 221. With the row's scatter about 13 to 15 in 100 lobs touch him; the others land and leave a patch |
| Minion Magician 197 to 199, 201, 202, slot 0 | 10 < d < 60, in front | s + 136; (-1.36, 7.05, 0.87) | straight 3.0 | 50; 153; 155.25 | 0.5 | 15: s + 140; 25: s + 143; 30: s + 145; 59: s + 154 |
| Minion Magician 200, 202, slot 1 | 10 < d < 60, in front | s + 4 (s after the 38-key wind-up); (-0.82, 5.00, 1.82) | straight 3.0 | 50; 153; 156 | 0.5 | 15: s + 7; 30: s + 12; 59: s + 22 |
| Minion Artillery 162 to 167, slot 0 (ten shells) | 15 < d < 100, in front (aims at weight 1.0) | s + 8, 16, 28, 40, 56, 68, 84, 96, 108, 120; (0, 1.73 to 1.92, 0.76 to 1.31) | straight 1.3 | 84; 110.5; 112.5 | 0.1 | each shell, after its own release: 16: + 10; 30: + 21; 50: + 36; 60: + 44; 99: + 74 |
| Flower Monster 149 (spitter), slot 0 | 3 < d < 60, within 7.5 deg | s + 24; (0, 1.17, 0) | arc, 0.1 at d 3 ramping to 0.5 at d 60 | lands | 1.0 | 4: s + 40; 10: s + 64; 20: s + 82; 40: s + 107; 59: s + 137 |
| Poison Flower Monster 148, slot 3 | 15 < d < 30, in front | s + 36; emit point 2 (0, 1.72, 2.67) | arc, 0.7 at d 15 ramping to 1.0 at d 30 | lands | 0.2 | 16: s + 54; 20: s + 56; 29: s + 61; 30: lands 1.6 short on s + 61 (miss; a few other distances from 24 up also land short) |
| Spore Monster 221, slot 3 (lobbed summon) | 10 < d < 60, in front, fewer than 5 counted plants bound to it (corpses count until released; most places count none, "Seed spawn, step by step", step 1) | s + 4; inside the cross-fade, so it depends on the pose of the hold clip at s: side -2.8 to -1.9, up 4.4 to 4.8, forward 2.4 to 3.3 | arc at 0.5 per tick, touches no one | lands when its centre is 1.0 above the ground, or at the first wall, tree, primitive or object it meets | 1.0 (no hit test) | lands and binds a spitter if a block has a free reserved record and room under its cap of 6: 11: s + 16 to 18 at 9.5 to 10.0; 20: s + 33 to 35 at 18.0 to 18.3; 40: s + 73 to 75 at 38.2 to 38.8; 59: s + 112 to 114 at 57.6 to 57.9 from the Spore Monster |
| Plant Gunner 220, slot 2 (four shots) | 5 < d < 40, in front | s + 27, 55, 87, 119 (s after the wind-up); first (-4.02, 5.53, 7.02): the clip has carried the plant 2.76 forward by then and the emit point moves between shots (up to 13.1 forward) | straight 2.0 | 30; 62; 70.0 (first shot) | 0.2 | first shot: 6: s + 28; 15: s + 30; 30: s + 38; 39: s + 42 |
| Thief 152, slot 1 | 5 < d < 50, within 15 deg | s + 48 (s after the wind-up); (-0.72, 3.51, 1.54) | straight 1.2 | 62; 75.6; 78.5 | 0.2 | 6: s + 50; 16: s + 58; 20: s + 62; 49: s + 86 |
| Skeleton Archer 224, slot 0 | 0 < d < 75, in front | s + 50; (-0.80, 1.37, 1.65) | straight 2.0 | 50; 102; 104.75 | 0.1 | 5: s + 51; 20: s + 58; 25: s + 61; 40: s + 68; 74: s + 85 |
| Skeleton Wizard 225, slot 0 | 0 < d < 25, in front | s + 27; (-0.83, 1.64, 1.68) | straight 1.0 | 100; 101; 103.75 | 0.1 | 5: s + 29; 15: s + 39; 25: s + 49 |

Slots that fire nothing: Skeleton Wizard slot 1 (chance 0); the Archer's slot 2 pose (no shot, no damage).

**Grabs: the real catch volume (Minion Brute slot 1, Thug slot 3, Plant Monster slot 0).** A grab slot has no weapon test. On the first tick of sequencer state 2 (s + 1) the grab machine makes one test: the horizontal distance from the enemy to the hero must be below the slot's close-in distance, the dot of the enemy's facing with the direction to the hero above 0.5 (within 60 degrees), the hero's touched flag clear (the contact flag of his motion record; there is no separate stun test, R-0278) and the straight path clear. That single tick decides: a failure ends the grab for this attack (no retry while the clip plays). The catch volume is therefore a 60-degree sector of a flat disc around the enemy, of radius 12.0 for the Minion Brute, 6.0 for the Thug and 9.0 for the Plant Monster, with no height limit and no weapon cylinder. The hero is held at the enemy's attach point (placed there every tick of the hold; his position at the catch is kept as the first last good position), and the throw (Brute 17.0, Thug 15.0, Plant Monster 15.0) starts from his carried position. Worked example: a Brute chooses slot 1 at d = 15, walks in until d is at most 12 and requests B on s (it has no wind-up); a hero still standing 11.9 away and within 60 degrees of its facing on s + 1 is caught; one at 12.1, or 61 degrees off, is not, and the Brute plays its recovery clip with no contact (end path s + 80).

#### Minion Grunt

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 0 to 20 (0 to 14; 0 to 35) |
| Sight cone half-angle | 60 deg |
| Rush: hold band; walk-in target; back-off point | 8 to 15; 9.4 to 13.6; 17 |
| Slot 1 | melee, 0 < d < 15, within 15 deg, closes to 5, only while airborne |
| Slot 2 | rows 183 to 188: melee, 1 < d < 20, within 15 deg, closes to 5, only while airborne; row 189: melee, 0 < d < 30, within 15 deg, closes to 8, only while airborne |
| Lost-sight search point | last seen |
| Wait-in-line square | 25 |
| Hover height above the hero | min(10, 0.2 d), floor ground + 2 |
| Chase stop; confused strike | 3.17; 3.42 |

#### Minion Archer

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | row 190: 5 to 80 (3.5 to 56; 8.75 to 140); rows 191 to 196: 10 to 100 (7 to 70; 17.5 to 175); sees through walls |
| Sight cone half-angle | 60 deg |
| Keep distance: hold band; walk-in target; back-off point | 15 to 60; 24 to 51; 60 |
| Retreat: below; to point; stops at | none (0 to 0) |
| Slot 2 | melee pose, 15 < d < 100, within 15 deg, closes to 25, only while airborne |
| Slot 3 | missile, 10 < d < 100, in front, only while airborne |
| Lost-sight search point | last seen + 15 |
| Hover height above the hero | min(15, 0.2 d), floor ground + 2 |
| Chase stop; confused strike | 3.17; 3.42 |

#### Minion Brute

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 5 to 20 (3.5 to 14; 8.75 to 35) |
| Sight cone half-angle | 22.5 deg |
| Rush: hold band; walk-in target; back-off point | 9 to 17; 10.6 to 15.4; 19 |
| Slot 0 | melee, 4 < d < 20, within 22.5 deg, closes to 10 |
| Slot 1 | grab, 10 < d < 20, within 15 deg, closes to 12 (catch below 12, within 60 deg) |
| Slot 2 | melee, 5 < d < 30, within 45 deg, closes to 10 |
| Slot 3 | melee, 0 < d < 20, in front, closes to 20 |
| Lost-sight search point | last seen |
| Wait-in-line square | 30 |
| Chase stop; confused strike | 5.17; 5.42 |

#### Minion Warrior

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 10 to 30 (7 to 21; 17.5 to 52.5) |
| Sight cone half-angle | 22.5 deg |
| Strafe: circle band; walk-in target; back-off point | 12 to 20; 13.6 to 18.4; 20 |
| Slot 0 | melee, 3 < d < 10, within 22.5 deg, closes to 4 |
| Slot 1 | melee, 10 < d < 17, within 15 deg, charge run 8 to 20 (ends early when d <= 8) |
| Slot 2 | melee, 3 < d < 10, within 45 deg, closes to 4 |
| Lost-sight search point | last seen + 12 |
| Wait-in-line square | 10 |
| Chase stop; confused strike | 2.42; 2.67 |

#### Minion Wizard

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 10 to 20 (7 to 14; 17.5 to 35) |
| Sight cone half-angle | 22.5 deg |
| Keep distance: hold band; walk-in target; back-off point | 25 to 60; 32 to 53; 60 |
| Retreat: below; to point; stops at | 20; 27; 20 to 25 |
| Slot 0 | row 211: missile, 10 < d < 60, in front; row 212: missile, 0 < d < 100, within 7.5 deg; rows 213 to 216: none |
| Slot 1 | rows 211, 215: missile, 10 < d < 60, in front; rows 212, 213, 214, 216: missile, 0 < d < 100, in front |
| Lost-sight search point | last seen + 25 |
| Hover height above the hero | 0 (cap ground + 20) |
| Map search distance; greedy range | row 213: 200; 0; row 216: 120; 0; other rows: none |
| Chase stop; confused strike | 2.92; 3.17 |

#### Minion Magician

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 3.5 to 50 (2.45 to 35; 6.12 to 87.5); sees through walls |
| Sight cone half-angle | 45 deg |
| Keep distance: hold band; walk-in target; back-off point | 15 to 40; 20 to 35; 40 |
| Retreat: below; to point; stops at | 15; 37; 15 to 35 |
| Slot 0 | rows 197, 198, 199, 201, 202: missile, 10 < d < 60, in front; row 200: none |
| Slot 1 | rows 200, 202: missile, 10 < d < 60, in front; other rows: none |
| Lost-sight search point | last seen + 15 |
| Hover height above the hero | 0 (cap ground + 20) |
| Map search distance; greedy range | rows 197, 198, 199, 201: 50; 0; rows 200, 202: none |
| Chase stop; confused strike | 3.67; 3.92 |

#### Minion Artillery

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 3.5 to 200 (2.45 to 140; 6.12 to 350) |
| Sight cone half-angle | 22.5 deg |
| Keep distance: hold band; walk-in target; back-off point | 40 to 75; 47 to 68; 75 |
| Retreat: below; to point; stops at | 25; 102; 25 to 100 |
| Slot 0 | missile, 15 < d < 100, in front |
| Slot 1 | melee, 15 < d < 40, within 15 deg, charge run 30 to 50 (ends early when d <= 10) |
| Lost-sight search point | last seen + 40 |
| Chase stop; confused strike | 3.17; 3.42 |

#### Dark Knight

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 10 to 50 (7 to 35; 17.5 to 87.5) |
| Sight cone half-angle | 22.5 deg |
| Strafe: circle band; walk-in target; back-off point | 6 to 16; 8 to 14; 16 |
| Slot 0 | melee, 0 < d < 16, within 45 deg, closes to 13 |
| Slot 1 | melee, 7 < d < 15, within 45 deg, closes to 12 |
| Slot 2 | melee, 0 < d < 10, within 45 deg, closes to 15 |
| Slot 3 | melee, 0 < d < 8, within 22.5 deg, closes to 7 |
| Lost-sight search point | last seen + 6 |
| Wait-in-line square | 15 |
| Chase stop; confused strike | 4.17; 4.42 |

#### Flower Monster

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | row 147: 3.5 to 50 (2.45 to 35; 6.12 to 87.5); row 149: 1 to 10 (0.7 to 7; 1.75 to 17.5), sees through walls |
| Sight cone half-angle | 45 deg |
| Spacing | row 147 rush: hold 4 to 17; walk-in target 6.6 to 14.4; back-off point 19. Row 149 keep distance: hold 3 to 35; walk-in target 9.4 to 28.6; back-off point 35; no retreat |
| Slot 0 | row 147: never chosen (band 0 to 0, chance 0); row 149: missile, 3 < d < 60, within 7.5 deg |
| Slot 1 | row 147: melee, 0 < d < 20, within 7.5 deg, closes to 10; row 149: none |
| Slot 2 | row 147: melee, 0 < d < 9, in front, closes to 7; row 149: none |
| Lost-sight search point | row 147: last seen; row 149: last seen + 3 |
| Wait-in-line square | row 147: 10; row 149: never waits |
| Chase stop; confused strike | row 147: 3.67; 3.92; row 149: 2.17; 2.42 |

#### Poison Flower Monster

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 3.5 to 50 (2.45 to 35; 6.12 to 87.5) |
| Sight cone half-angle | 45 deg |
| Rush: hold band; walk-in target; back-off point | 4 to 17; 6.6 to 14.4; 19 |
| Slot 0 | melee, 8 < d < 17, within 22.5 deg, closes to 13 |
| Slot 1 | melee, 0 < d < 20, within 7.5 deg, closes to 10 |
| Slot 2 | melee, 0 < d < 9, in front, closes to 7 |
| Slot 3 | missile, 15 < d < 30, in front |
| Lost-sight search point | last seen |
| Wait-in-line square | 10 |
| Chase stop; confused strike | 3.67; 3.92 |

#### Spore Monster

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 5 to 120 (3.5 to 84; 8.75 to 210) |
| Sight cone half-angle | 22.5 deg |
| Rush: hold band; walk-in target; back-off point | 10 to 30; 14 to 26; 32 |
| Slot 1 | melee, 0 < d < 15, within 22.5 deg, closes to 7 |
| Slot 3 | missile (lobbed summon), 10 < d < 60, in front (the choice distance is measured from the Spore Monster; the flight distance is measured from the emit point, 2.4 to 3.3 ahead and 1.8 to 2.8 aside) |
| Seed landing | 1.0 to 1.5 short of the hero's feet (1.1 at d = 11, 1.5 from 20 to 40, 1.0 at d = 59); a seed aimed outside the camera cone is scattered 5.0 |
| Lost-sight search point | last seen |
| Wait-in-line square | 20 |
| Chase stop; confused strike | 4.67; 4.92 |

#### Plant Gunner

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 5 to 100 (3.5 to 70; 8.75 to 175) |
| Sight cone half-angle | 22.5 deg |
| Keep distance: hold band; walk-in target; back-off point | 10 to 20; 12 to 18; 20 |
| Retreat: below; to point; stops at | 20; 32; 20 to 30 (the retreat minimum is not below the hold maximum, so it paces between 20 and its retreat draw) |
| Slot 2 | missile, 5 < d < 40, in front |
| Lost-sight search point | last seen + 10 |
| Chase stop; confused strike | 4.67; 4.92 |

#### Plant Monster

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 5 to 100 (3.5 to 70; 8.75 to 175) |
| Sight cone half-angle | 22.5 deg |
| Rush: hold band; walk-in target; back-off point | 3 to 10; 4.4 to 8.6; 12 |
| Slot 0 | grab, 0 < d < 20, in front, closes to 9 (catch below 9, within 60 deg) |
| Slot 1 | melee, 0 < d < 10, within 22.5 deg, closes to 7 |
| Lost-sight search point | last seen |
| Wait-in-line square | 30 |
| Chase stop; confused strike | 4.67; 4.92 |

#### Thief

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 3 to 30 (2.1 to 21; 5.25 to 52.5) |
| Sight cone half-angle | 22.5 deg |
| Strafe: circle band; walk-in target; back-off point | 6 to 16; 8 to 14; 16 |
| Slot 0 | melee, 0 < d < 10, within 22.5 deg, closes to 5 |
| Slot 1 | missile, 5 < d < 50, within 15 deg |
| Slot 2 | melee, 5 < d < 20, within 22.5 deg, charge run 15 to 25 (ends early when d <= 5) |
| Lost-sight search point | last seen + 6 |
| Wait-in-line square | 10 |
| Map search distance; greedy range | 100; 10 |
| Chase stop; confused strike | 3.17; 3.42 |

#### Bandit

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 1 to 30 (0.7 to 21; 1.75 to 52.5) |
| Sight cone half-angle | 45 deg |
| Rush: hold band; walk-in target; back-off point | 3 to 6; 3.6 to 5.4; 8 |
| Slot 0 | melee, 0 < d < 10, within 22.5 deg, closes to 7 |
| Slot 1 | melee, 0 < d < 6, within 22.5 deg, closes to 5 |
| Slot 2 | melee, 0 < d < 15, within 22.5 deg, closes to 7 |
| Lost-sight search point | last seen |
| Wait-in-line square | 20 |
| Chase stop; confused strike | 3.17; 3.42 |

#### Thug

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 5 to 40 (3.5 to 28; 8.75 to 70) |
| Sight cone half-angle | 45 deg |
| Rush: hold band; walk-in target; back-off point | 3 to 6; 3.6 to 5.4; 8 |
| Slot 0 | melee, 0 < d < 10, within 22.5 deg, closes to 7 |
| Slot 1 | melee, 0 < d < 6, within 22.5 deg, closes to 5 |
| Slot 2 | melee, 0 < d < 15, within 22.5 deg, closes to 7 |
| Slot 3 | grab, 0 < d < 15, within 22.5 deg, closes to 6 (catch below 6, within 60 deg) |
| Lost-sight search point | last seen |
| Wait-in-line square | 20 |
| Chase stop; confused strike | 3.67; 3.92 |

#### Drackonack

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 3 to 50 (2.1 to 35; 5.25 to 87.5) |
| Sight cone half-angle | 22.5 deg |
| Strafe: circle band; walk-in target; back-off point | 4 to 10; 5.2 to 8.8; 10 |
| Slot 0 | melee, 0 < d < 10, within 15 deg, charge run 5 to 15 (ends early when d <= 5) |
| Slot 1 | melee, 0 < d < 15, within 15 deg, charge run 5 to 15 (ends early when d <= 5) |
| Lost-sight search point | last seen + 4 |
| Wait-in-line square | 15 |
| Chase stop; confused strike | 2.67; 2.92 |

#### Giant Drackonack

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 3 to 50 (2.1 to 35; 5.25 to 87.5) |
| Sight cone half-angle | 22.5 deg |
| Rush: hold band; walk-in target; back-off point | 5 to 15; 7 to 13; 17 |
| Slot 0 | melee, 0 < d < 10, within 15 deg, charge run 5 to 15 (ends early when d <= 5) |
| Slot 1 | melee, 0 < d < 25, within 15 deg, charge run 5 to 15 (ends early when d <= 5) |
| Lost-sight search point | last seen |
| Wait-in-line square | 15 |
| Chase stop; confused strike | 4.67; 4.92 |

#### Dumb Skeleton

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 3 to 5 (2.1 to 3.5; 5.25 to 8.75) |
| Sight cone half-angle | 22.5 deg |
| Rush: hold band; walk-in target; back-off point | 3.5 to 5; 3.8 to 4.7; 7 |
| Slot 0 | melee, 0 < d < 10, within 22.5 deg, closes to 7 |
| Slot 1 | melee, 0 < d < 10, within 45 deg, closes to 7 |
| Lost-sight search point | last seen |
| Wait-in-line square | 12 |
| Chase stop; confused strike | 3.17; 3.42 |

#### Skeleton Archer

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 10 to 120 (7 to 84; 17.5 to 210) |
| Sight cone half-angle | 90 deg |
| Keep distance: hold band; walk-in target; back-off point | 15 to 25; 17 to 23; 25 |
| Retreat: below; to point; stops at | 20; 32; 20 to 30 |
| Slot 0 | missile, 0 < d < 75, in front |
| Lost-sight search point | last seen + 15 |
| Chase stop; confused strike | 3.17; 3.42 |

#### Skeleton Wizard

| Distance (units) | Value |
|---|---|
| Notice band (x0.7 standing, x1.75 running) | 10 to 120 (7 to 84; 17.5 to 210) |
| Sight cone half-angle | 90 deg |
| Keep distance: hold band; walk-in target; back-off point | 15 to 30; 18 to 27; 30 |
| Retreat: below; to point; stops at | 20; 42; 20 to 40 |
| Slot 0 | missile, 0 < d < 25, in front |
| Slot 1 | never chosen (chance 0); band 0 < d < 75 |
| Lost-sight search point | last seen + 15 |
| Map search distance; greedy range | 120; 0 |
| Chase stop; confused strike | 3.17; 3.42 |

**What a port most likely gets wrong (distances).**
1. Firing from the enemy's centre or a fixed offset, or posing the emit point without the clip cross-fade (it moves the Spore Monster's point by up to 1 unit). The emit point is a posed attachment frame and can be 6 units in front (Minion Wizard rows 212, 214, 216, carried by the clip's root travel), 13 units in front (Plant Gunner's later shots) or 4 units behind and 8 up (Skull Spirit, SPEC-0065); hit ticks move by up to 5 ticks.
2. Testing shots against the bone capsules, or sweeping them. The pool tests the body cylinder (1.175 by 3.5) at the post-move positions only, so the Wizard's fast fire lob, aimed at the feet of a hero 25 or more units away, usually steps over him. The test is the shot's centre against 1.175 + its radius, so a shot of radius 0 (row 215) still hits.
3. Giving the arcs a burning or slowing patch with a different timing: the area pulses on the 61st tick after landing and every 60 ticks while the hero is inside (SPEC-0029 Behavior 9, Area mode).
4. Counting the first move on the tick after the spawn. The first move is in the spawn tick (hit on T0 + n - 1).
5. Adding a leash radius or a give-up distance. Only the no-route counter (waypoint 15.0 from the hero, 181 ticks), the lost-sight search and streaming at 280 end a chase.
6. Making the view cone a hard edge, or the grab a weapon test: the cone halves a chance; the grab is a one-tick 60-degree disc test.

## Test vectors

Every kind has its own worked timeline and numbers in its section. These cross-kind vectors check the shared rules:

1. **Emerge threshold.** A state-8 enemy with emerge distance 40.0 wakes for a standing hero (F1 0.7) closer than 28.0, a slowly walking hero (0.75) closer than 30.0, a walking hero (1.5) closer than 60.0 and a running hero (1.75) closer than 70.0. An emerge distance of 0.0 never wakes by distance, whatever the hero does.
2. **Clip gate.** A one-shot clip of 18 keys at speed byte 2 and play rate 1.0 passes its gate 4 x 17 + 1 = 69 ticks after the request (the Minion Grunt's clip 81 is this clip). A one-shot clip of 30 keys passes it after 116 ticks, not 117: progress is the advanced cursor plus the fraction of the previous pass, which reaches 0.99 before the last key once a clip has 25 keys or more (at this speed).
3. **Notice chance.** A Dark Knight or Spirit Sword (awareness 100, near range 10 with chance 50, far range 50 with chance 40, cycle 12 ticks) notices a still hero 20 units away, in its view cone, on 0.47 of its cycle ticks. Outside the cone the chance is halved. A hero inside 7.0 units (10 x 0.7) is noticed on every cycle tick.
4. **Two-stage notice.** An Ixi Spearman (row 159) that passes the notice check at tick t0 is in agro on that tick with the probability of the check (the repeat is made on the same tick and no Ixi table has an alert clip). If the repeat fails it stands in the search state for a countdown of 60 to 239 ticks plus the 57-tick search-end clip, tested once per 32-tick cycle, so it gives up 117 to 296 ticks after the first pass if none of those tests passes.
5. **Alarm with no alert clip.** A group alarm sent to an Ixi Spearman in state 5 reaches it at its next group check (0 to 46 ticks after the broadcast), plays clip 0 (a swing) for 57 ticks and then the Spearman is in agro with no notice roll. The same alarm sent to an Ixi Archer waits 79 ticks, and to a Dark Knight 59 ticks (sliding about 10 units forward). A notice pass on the same rows never waits: it goes to agro on the pass tick.
6. **Hidden decloak.** A Minion Grunt (Display in Default 0) in state 5 that passes the notice check enters state 21 on that tick. If the repeat check on the same tick passes, clip 82 (17 keys, gate 65) is requested at once and the Grunt is in agro at the tick the gate passes; if it fails, the look clip 16 starts and the 17 clip is committed, and a later cycle pass restarts the chain with clip 82.
7. **Agro idle pick.** On the first agro tick (outer sub-state 0) a Can Fly 2 row (Minion Wizard, Magician, Restless Spirit, Death Knight) requests id 141 and a ground row requests id 1; a table with no entry for the id plays clip 0.
8. **Grab.** A grab that seizes the hero deals 0 damage on every row; the Thug's grab on a throw tick takes a steal roll of 50 of 101 draws for 20 to 200 Neopoints.

## Open questions

Each kind's open questions are in its own section ("Open questions" under the kind). The questions that apply to every kind:

- **Weapon and hurt-shape contact geometry.** Resolved: the general rule of the shared field behaviour (weapon cylinders on the attachment frames against the hero's bone capsules; no arc or facing test at contact). The per-kind "Weapon reach" tables give the distances for each kind. Stand-in only for a port without attachment frames (rewrite choice): a weapon window hits when a level hero is inside the "at the tick" range of the slot's row.
- **Facing of a sentry with a nonzero flag.** The look point is taken from the placed facing. Default if unresolved (rewrite choice): the facing stored in the spawn record.
- **Length of the clip-0 wait for an alarm with a missing alert clip.** The wait is the gate of clip 0 of each kind's table; the slide of the knight rig is played, because the root travel of whichever clip plays moves the body (SPEC-0038 Behavior 51). High.
- **Streaming of enemies the hero never sees.** Release at 280 units and rebinding in the default state are applied to every enemy; no level script rewrites the default state of a default-0 common-enemy placement in play except the opening road scene, which sets Sid the Vicious and Drub to guard and agro (High; Batch open question 4), so every other default-0 enemy stays idle until hit or alarmed.
- **Order of the shared bookkeeping on the exact tick of a state change** (setter, pre-step, handler in one tick) can move a kind's timeline by one tick; the sections give their offsets to plus or minus one tick.
