# SPEC-0069: Act 4 build guide

- Answers: D1099 to D1171 (each part written from the game code and the disc by one reader and compared with them again by a second)
- Status: Draft
- Disc build: SCUS-97367 v1.00
- Confidence: per section

## 1. Summary and scope

This guide is the one place to read when building Act 4 (steps 4.1 to 4.46 of the roadmap, SPEC-0068). It has thirteen parts. Seven follow the places in the order of play; two go through the fights of the Coliseum enemy by enemy; four hold what all places share. Each part has its own checklist of the route, tick tables, a list of what a rewrite most likely gets wrong, tests, and open points with a default. Positions are (x, y, z) in the pack named; flags are story flag numbers (SPEC-0049); 60 ticks are one second. Nothing marked "computed" was watched in play.

If a part and an owning spec disagree about a detail of this act, the part holds: it was written later and compared twice.

| Part | What | Steps | Packs |
| --- | --- | --- | --- |
| C | Arrival, Hall of Heroes, the city and its four districts, hostile and friendly, return to the hall | 4.1 to 4.5, 4.29 to 4.31 | 1411, 1370, 1350, 1353, 1358, 1363 |
| A | Coliseum: three waves, Torakar, the arena rounds | 4.6 to 4.10 | 1350, 1371 |
| E | Money District roads, Library, Treasury | 4.11 to 4.17 | 1358, 1414, 1397 |
| F | Bazaar statues, Sewer Shrine | 4.18 to 4.22 | 1353, 1392 to 1396 |
| D | Mortogs, Park Shrine | 4.23 to 4.28 | 1363, 1398 |
| G | Heroes Rest, six rooms, lift, temple | 4.32 to 4.37 | 1391, 1381, 1382 |
| B | Last fight and ending | 4.38 to 4.46 | 1411, 1432, 1300 |
| L | The enemies of the three Coliseum waves one by one: movement, attacks, what to print and compare | 4.6 to 4.8 | 1371 |
| M | The enemies of the five arena rounds one by one, with a card for each kind | after 4.10 | 1371 |
| H | Every enemy of the act: places, waking, noticing, fighting | all | all |
| I | Engine rules the act depends on: order of a pass, start of a level, triggers, waits | all | all |
| J | People, talk, shops, chests, journal, music, light | all | all |
| K | Ways to get stuck, and what to do about each | all | all |

## 2. Where to look first when something is wrong

| What you see | Read |
| --- | --- |
| Nothing happens after a load; a script seems never to start | Part I, start order of a level; then the start routine in the part of the place |
| A trigger fires once and never again, or not at all | Part I, the rules; the volume table in the part of the place |
| **All enemies move or attack wrongly, though nothing is broken** | "Shared rules to test first when all enemies feel wrong", directly before part L: 15 tests with the right number |
| One kind of enemy in the Coliseum feels wrong | Its page or card: part L for the waves, part M for the rounds |
| Enemies stand still, or never notice the hero | Part H, checklist "the enemy stands still" |
| Enemies never come out | Part H, waking and the group alarm |
| The arena ring looks empty | Part A, the wave trial; Part H, waking; then the kills kept from a lost round (Part A, "What is kept, what is new") |
| A wave or a round never ends | Part A: which enemies count |
| A gate or door stays shut | The part of the place, script in run order; Part K |
| The hero stays frozen after a scene | Part I, camera and hold rules; the scene's tick table |
| The hero drops through or falls on a sinking floor | Part F, the corridor (F4) |
| The hero dies in the middle of the temple, or the floor there never closes | Part G, the temple (G6): an open pit that six switches fill ring by ring |
| An enemy shoots but never moves, flies off, or vanishes after some seconds | Part H, in the fight (H5): flyers without a flying mesh |
| Animals leave the plate or pen, or the count is wrong | Part D |
| A district looks empty after its legend is free | Part C, hostile and friendly; Part J, the district |
| Music or light changes at the wrong time | Part J, music and sound, tint and haze |
| The ending never starts | Part B, the gardens after the fight |
| Progress is gone or enemies are missing after a load | A8, B11, C15, D.4, E10.7 and E12, F10 or G7, by place; Part K |

## 3. Suggested order of building

1. The engine rules of Part I, with its own tests. Most faults of the later parts come from here.
2. Loading of the city (Part C): the hub and one district in memory, hostile state, enemies waking (Part H).
3. The shared rules of movement and attacks (the section before part L), with one single enemy, before any fight is judged.
4. The hall up to the exit, then the four groups in any order: Coliseum, Treasury, Sewer Shrine, Park Shrine.
5. Friendly states of the districts, people and shops (Part J).
6. Return to the hall, Heroes Rest and the temple.
7. The last fight, the gardens, the credits.
8. The traps of Part K, once the act can be played through.

## Part C: the frame of Act 4 (steps 4.1 to 4.5 and 4.29 to 4.31, the city and its districts)

### C0. Scope and how to read this

This part covers the arrival from Act 3, the Hall of Heroes (pack 1411) at every stage of the story, the hub (1370), the four districts as places (Arena 1350, Bazaar 1353, Money 1358, Park 1363), what is in memory while the hero walks between them, and the change of each district from hostile to friendly. The insides of the Coliseum, Treasury, Library, Sewer Shrine, Park Shrine and Heroes Rest, the Mortog yard and the statue puzzle belong to other parts; here they are only doors with a value. The hall after flag 337 is in part B, section B2, and is only summed up here.

Positions are (x, y, z), y up, in the pack named. One tick is 1/60 s. "Flag n" is a story flag and is saved. "Record n" is entry record n of a pack. "Set n" is character set n of a pack (its region n); "entity n" is the pack's entity number. "Arrival value" is the message left for a pack before it is loaded (SPEC-0030, Category 7: Game-state and blackboard flags); the pack reads it when it becomes current, moves the hero, and puts it back to -1. A distance to a cylinder is to its axis; the hero's body adds 1.0 to a radius. For a box the hero's feet point counts, with the box grown by 1.175 to every side; they must be no lower than 1.175 below its bottom and at least 0.1 below its top (SPEC-0028).

Unless marked, statements are High (from the game code and the disc; not played). "Walk" statements are computed from floors and walls and are Medium-High.

Six rules hold everywhere in this part.

1. **A scripted camera shot holds the hero.** The hero is frozen in his standing pose from the first tick of a shot until the script returns to the normal camera, even when the script never blocks the player (SPEC-0027, Scripted cameras).
2. **A movie is only queued** when a script asks for it. The rest of that script tick still happens; the movie then plays before the next tick, and its end clears any fade.
3. **A script trigger** gives "first tick" (state 1), then "still inside" (state 2). It must lose contact for some ticks before "first tick" comes again (SPEC-0030, section 3).
4. **Every arrival by a load builds the pack anew.** Objects, private words, dialogue counters and character sets start from the disc and the flags. Only flags, items, the collected-item record and the kill record carry over.
5. **A district never changes while the hero stands in it.** Its legend flag is set in another pack, and the hero comes back by a load, so the start routine alone picks hostile or friendly.
6. **At an arrival with a value the camera looks the hero in the face.** Where any part of this guide gives only a camera distance, the angle is 0, and angle 0 is the side the hero faces: the eye stands at his feet point plus the distance times his facing, raised to 3.5 above his feet, nearer if a wall is in the way, and looks back at him. The door he came by is behind him in the picture. The camera does not swing round by itself; from the next tick the ordinary follow only brings the distance to its usual value (SPEC-0027, First-frame eye for the angle form). Only angle pi puts it behind him. High.

### C1. The route as a checklist

| Step | Pack | What the player does | Needs | Sets | Movie |
| --- | --- | --- | --- | --- | --- |
| start | 1428 | Nothing: end of Act 3 | 330 | 331, 332, 333 | 56, 91, 57, 58 |
| 4.1 | 1411 | Arrives in the ring; may meet the view scene on a terrace | - | 95, 99, 101, 103, 105 at the first load; 703 by the scene | none |
| 4.2 | 1411 | Picks up three mosaic pieces | - | nothing | none |
| 4.3 | 1411 | Stands on the floor mosaic with all three | pieces 25, 26, 27 | 334; exit block rises | 60 |
| 4.4 | 1411 to 1363 | Square at the exit door | 4.3 for the way | nothing | none |
| 4.5 | 1370 | Walks off the Park's ledge onto the hub; stairs to four districts | - | nothing | none |
| 4.6 to 4.28 | other parts | Wakes four legends | - | 100, 102, 104, 106 | 61, 63, 65, 67 |
| 4.29 | 1363 to 1411 | Square at the hall door | all four for the next step | 96, 335 at the load; 688 to 691 as each statue is shown | none |
| 4.30 | 1411 | Walks west to King Altador | 335, 336 off | 336, 97; west passage opens; Altadorian Sword | 69 |
| 4.31 | 1411, city | Optional errands; then west on foot to 1391 | 336 for the passage | nothing | none |
| 4.38, 4.39 | 1411 | Part B, B2 | 337 | 338 | 71, 72 |

The four legends may be woken in any order. The player may return to the hall after each one; nothing requires it before the fourth.

### C2. The arrival (start and 4.1)

In pack 1428, with flag 330 on, one script runs: flag 331; movie 56; Act 4 begins (flag 332, both heroes healed, the player may swap heroes freely, a following petpet leaves); movie 91; flag 333; movie 57; the next world is set to pack 1411; movie 58. The four movies play one after the other. Each can be skipped, but only by itself: a skip goes on to the next movie, which needs its own (SPEC-0026, Movie skip). When the last ends, pack 1411 is loaded. There is no fade: the hall is seen at once after the movie (part I, I2.1).

The hero stands at record 0, (-8.0, 136.94, 48.0) facing +x, in the middle of the ring, and is free at once. No arrival value was left, so the hall makes no camera call; the follow camera takes its usual place behind him. Items, health and Motes are those of the end of Act 3.

Movie 59 belongs to the hall's mosaic but can never play: it needs flag 333 off.

### C3. Pack 1411, the Hall of Heroes: the place

**Kind.** An exterior world, area slot 178. Its neighbour list names only pack 1391 (the passage and lift to Heroes Rest), at every used position. So the hall and 1391 are the two worlds in memory. The hub and the Park are not neighbours: the only way to them is the door. No fight takes place in the hall and no enemy is ever placed there.

**Records.**

| Record | Position | Facing | Used by |
| --- | --- | --- | --- |
| 0 | (-8.0, 136.94, 48.0) | +x | every arrival without a value: from 1428 and from 1382 |
| 1 | (80.0, 130.48, 48.0) | -x | arrival value 10 (the Park's hall door) |
| 2 | (-76.14, 136.83, 56.32) | -z | end of King Altador's walk |
| 3 | (-56.0, 144.63, 130.41) | +z | view scene |
| 4 | (-71.71, 135.66, 48.33) | -x | end of the hero's walk in the sword scene |
| 5 | (81.56, 159.63, 48.0) | -x | not used by the script |

With value 10 the camera is placed at distance 10, angle 0: **in front of the hero**, at (70.0, 133.1, 48.1), looking back at him and the exit door (C0, rule 6).

**Script volumes.** Boxes are given by their extents.

| Trigger | Shape | Job |
| --- | --- | --- |
| 0 | upright cylinder, base (40.0, 129.63, 48.0), radius 10.66, length 11.31 | floor mosaic |
| 1 | upright cylinder, base (-8.0, 134.30, 48.0), radius 5.54, length 13.34 | ring (338) |
| 3 | box x 83.6 to 90.7, y 126.6 to 153.1, z 41.9 to 54.0 | exit door |
| 4 to 15 | twelve boxes, below | signs |
| 16 | upright cylinder, base (-42.53, 129.63, 48.47), radius 10.73, length 15.42 | legends after 337 |
| 17 | box x -97.5 to -66.0, y 135.1 to 162.2, z 31.6 to 64.5 | sword scene |
| 18 | sphere, centre (-54.49, 145.97, 129.33), radius 8.42 | view scene |

| Sign | Centre | Line | Also sets |
| --- | --- | --- | --- |
| 4 | (61.4, 162.2, 47.9) | 51 | - |
| 5 | (106.9, 161.6, -3.0) | 52 | 354 |
| 6 | (106.9, 161.5, 98.5) | 53 | - |
| 7 | (-122.6, 168.5, 98.5) | 54 | 340 |
| 8 | (-122.6, 168.6, -3.0) | 55 | - |
| 9 | (-80.4, 170.2, 47.6) | 56 | - |
| 10 | (-53.2, 148.2, 131.4) | 57 | - |
| 11 | (-7.5, 153.6, 136.7) | 58 | 351 |
| 12 | (37.1, 148.2, 133.5) | 59 | - |
| 13 | (37.1, 148.2, -36.6) | 60 | - |
| 14 | (-53.2, 148.2, -36.6) | 61 | - |
| 15 | (-8.9, 153.6, -40.0) | 62 | 347 |

A sign shows the "Examine" prompt while the hero is inside; Square shows its line. It can be read any number of times. The four flags start the journal rows of the Petpet Handler (354), Gladiator (340), Rogue (351) and Treasurer (347). They gate nothing.

**Two solid blocks.** Each is about 24 units tall and stops the hero.

| Block | Place | At the load | Changes |
| --- | --- | --- | --- |
| Exit block (object 0) | x 68.6 to 69.8, z 41.3 to 54.8 | 334 off: down, shuts the corridor to the exit. 334 on: up at once, no animation | rises by 19.9 in the mosaic scene |
| West block (object 1) | x -90.8 to -83.8, z 38.6 to 57.4 | 336 off: there. 336 on: not there | vanishes in the first tick of the sword scene |

The west block lies inside trigger 17, so the hero can always reach the trigger from the east.

**Items on the floor.** Mosaic Corner Piece 25 (56.08, 159.71, -60.92); Mosaic Side Shard 26 (82.23, 159.71, 114.05); Mosaic Top Fragment 27 (-98.18, 159.71, -17.90); Fire Mote 160 (-10.03, 166.29, -55.81); Smoke Mote 168 (1.84, 166.29, 138.91); Supernova Mote 173 (-97.05, 166.76, 47.50); a Sorcerer's Wand 116 (55.38, 166.29, 47.83); one element-sealed chest at (79.08, 159.63, 48.0). Its seal is of the Lava kind: only an attack with a Fire Mote (160), a Lava Mote (161) or a Nova or Supernova Mote in use breaks it, and the Fire Mote on the floor of this hall is enough. It pays one roll of drop group 3, the common chest group (SPEC-0048, Element gate on hits; SPEC-0021). The place given is the body of the chest; the hero stands 2.5 further along +x to open it (part J, J6).

**Effects that burn from the load on.** One of definition 974 at the sealed chest, (80.73, 162.0, 48.0), until the chest is opened. Two of definition 104 at scale 0.6 beside the way to the exit, at (65.6, 135.46, 40.45) and (65.6, 135.46, 55.47); the script never touches them. The ring effect of 338 (definition 4030) is at (-8.0, 134.4, 48.0). The eight bowls of the legends are in C8.

Walks from record 0: piece 25 is 163 units and piece 26 is 210 units, both all walking; piece 27 is 208 units with two ledge climbs and one drop of 3. The mosaic is 48 units east of the ring. SPEC-0058, goal 563, lists the way points.

**Save point.** One, at (-59.64, 130.49, 14.64).

**Look.** The hall keeps its own warm tint in all of Act 4 and its music never changes with the legends.

### C4. The hall at every stage

| Stage | Flags | Exit | West | Who stands there | What runs |
| --- | --- | --- | --- | --- | --- |
| H1 first arrival | 334 off | shut | shut | nobody | view scene, signs, mosaic |
| H2 mosaic done | 334 | open | shut | nobody | exit, signs |
| H3 one to three legends awake | some of 100, 102, 104, 106 | open | shut | nobody | one statue shot per new legend |
| H4 all four awake | 96, 335 | open | shut | set 1 | last statue shots, sword scene |
| H5 passage open | 336, 97 | open | open | set 1 | the way to 1391 |
| H6 orb found | 98, 337 | open | open | set 0 | part B, B2 |
| H7 ring alight | 338 | open | open | set 0 | ring, part B, B2 |

A very common mistake is to put the legends in the hall one by one. **They appear all together, on the first load with all four flags on.** Before that only their statues glow.

**Set 1 (H4, H5).** Torakar 6 (-51.45, 129.63, 26.75); Gordos 7 (-49.82, 129.63, 69.29); Kelland 8 (-30.91, 129.63, 29.61); Fauna 9 (-31.42, 129.63, 68.75); King Altador 10 (-76.14, 136.83, 48.08) facing +x.

**Set 0 (H6, H7).** Torakar 0, Gordos 1, Kelland 2 and Fauna 3 in the same four places; King Altador 4 (-44.09, 129.63, 54.32); Jerdana 5 (-43.89, 129.63, 42.19).

The choice is made once per load: 98 on gives set 0; else 96 on gives set 1; else no set. None of them walks except King Altador in the sword scene. Each plays standing clip 0 (Torakar of set 0: clip 50) and, every 8 to 12 s, one gesture drawn from his or her list, for 2.5 s: King Altador and Torakar 51, 40; Gordos 51, 40, 95; Kelland 96, 42; Fauna 96, 95, 41 (hers of 41 only 1.2 s); Jerdana 96, 95, 41. The rule is the shared routine of SPEC-0043.

**Talk.** Each talk shows one line and steps through a group of three, round and round. The group depends on the stage; a change of stage, and every load, starts at the first line.

| Speaker | 338 on | 337 on, 338 off | 337 off |
| --- | --- | --- | --- |
| King Altador (10, 4) | 0 to 2 | 3 to 5 | 6 to 8 |
| Fauna (9, 3) | 9 to 11 | 12 to 14 | 15 to 17 |
| Gordos (7, 1) | 18 to 20 | 21 to 23 | 24 to 26 |
| Jerdana (5) | 27 to 29 | 30 to 32 | - |
| Kelland (8, 2) | 33 to 35 | 36 to 38 | 39 to 41 |
| Torakar (6, 0) | 42 to 44 | 45 to 47 | 48 to 50 |

### C5. Start routine of the hall, in order

1. Flag 95 off: set 95, 99, 105, 101 and 103. This is the first load of the game only. **99, 101, 103 and 105 are therefore on for the whole act**, and other packs that test them always see them on.
2. 100, 102, 104 and 106 all on: set 96 and 335. This happens at the load and nowhere else.
3. 334 on: the three pieces of the mosaic are shown and the exit block starts raised. 334 off: the exit block starts down and no piece is shown, even when pieces were placed in an earlier load.
4. 336 off: the west block is there.
5. 338 off: the ring effect is stopped.
6. All triggers of the table in C3 are active from the start, whatever the flags; each tests its own flags.
7. One character slot is made; the set is loaded by a background script (C4).
8. The statue script starts (C8).

Every tick after that: the idle gestures; line 67, once per load, on the first tick on which all three mosaic pieces are held; and the glow of the statues of legends that are awake (C8).

### C6. Scenes of the hall before the exit

#### C6.1 The view scene (optional, once per game)

It fires on the first tick of a contact with the sphere of trigger 18 while 703 is off. The sphere is on the terrace on the +z side, beside sign 10; it is **not** at the arrival place and a player can finish the act without it. Flag 703 is set only at the end.

| Tick | What happens |
| --- | --- |
| 0 | the hero in play is blocked (only he; the return to the normal camera frees him); fade to white, 1.0 s |
| 60 | black bars on at once; weapon put away; hero to record 3 facing +z; white fades away in 0.7 s; shot 6 (a still) |
| 105 | line 64; the player closes it (T1) |
| T1 | shot 7, 3.97 s long, played at 0.75 speed (235 posed ticks at full speed, about 313 here); line 65; the player closes it (T2). The scene does not wait for the shot |
| T2 | shot 8, 0.97 s |
| T2 + 60 | fade to black, 0.7 s |
| T2 + 102 | normal camera, hero free, bars off |
| T2 + 103 | black fades away in 0.5 s; 703 on |

#### C6.2 The mosaic (4.3)

**Start.** Three empty places in the floor pattern. The routine runs on every tick with the hero's body in the cylinder; it needs no button and tests no entry state for the pieces.

**Move.** If 334 is off and at least one of 25, 26, 27 is held, then in one tick: each held piece is taken away for good, its part of the floor is shown (item 25: object 2, 26: object 3, 27: object 4), and a count goes up by one for each. Then shot 5 plays and is waited for. Then the normal camera.

**Test.** Count equal to 3. The count is a private word: it starts at 0 at each load and is never saved.

**Too few.** With 334 still off at the end, and only on the first tick of a contact, line 63 is shown. So stepping on with nothing gives line 63 at once; stepping on with one or two gives shot 5 and then line 63. Staying inside does not repeat it.

**The trap.** Placed pieces are gone and never come back, because each may be obtained only once. If the player places one or two and then leaves by a load, or saves and loads, the count is 0 again, three can never be reached, and the exit stays shut for good. Keep this only if exact behaviour is wanted. The gentle fix, which also heals old saves, is in part K, K3.1.

| Tick | What happens (all three held) |
| --- | --- |
| 0 | pieces taken and shown; shot 5 begins, hero held |
| about 196 | shot 5 ends; normal camera, **hero free for these 30 ticks**; count is 3; 334 on; fade to black 0.5 s |
| about 226 | black fades away 0.5 s; hero held again; shot 4 (a still on the exit block); sound 6 starts; the block rises, 1.93 s |
| about 342 | block is up; sound 6 stops; fade to black 0.5 s |
| about 372 | normal camera, hero free, black fades away; movie 60 queued |
| next tick | movie 60, 99.2 s; then play goes on where the hero stands |

With one or two pieces the hero is free again at about tick 196, unless line 63 follows.

#### C6.3 The exit (4.4)

While inside trigger 3 the "Enter" prompt shows. Square leaves value 10 for pack 1363 and loads it. No flag is tested; only the exit block guards the way. The hero arrives at record 1 of the Park.

### C7. Coming back to the hall (4.29)

The door is trigger 2 of pack 1363: a box x -5.6 to 5.6, y 29.9 to 51.6, z 66.7 to 69.4. "Enter" prompt, Square. It never tests a flag, so the player may return at any time. It leaves value 10 for the hall and value 10 for the Park, and loads pack 1411. The hero stands at record 1, inside the exit corridor, facing the hall.

At this load step 2 of C5 decides whether the four are awake.

### C8. The statues

Four groups of objects and effects in the hall stand for the legends. The statue script runs once per load. It first stops all four groups' effects, then goes through this list in order:

| Order | Legend flag | "Shown" flag | Group | Side of the hall | Objects | Its two effects at | Shot |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 100 Gladiator | 688 | 3 | west (-x) | 11, 12 | 8, 9: (-71, 176, 24) and (-71, 176, 72) | 11 |
| 2 | 102 Treasurer | 689 | 4 | -z | 13 to 16 | 10, 11: (16, 157, -40) and (-32, 157, -40) | 12 |
| 3 | 106 Petpet Handler | 690 | 1 | east (+x) | 5, 6 | 4, 5: (57, 171, 24) and (57, 171, 72) | 9 |
| 4 | 104 Rogue | 691 | 2 | +z | 7 to 10 | 6, 7: (16, 157, 136) and (-32, 157, 136) | 10 |

All eight effects are placed effects of kind 107. The four shots are stills without an end of their own; only the normal camera ends them.

**What a group looks like.** It is not a figure of the legend: it is one wall of windows lighting up. Group 1 and 3 have one slanting shaft, groups 2 and 4 three; the last object of each group is a flat panel behind the windows; the two effects are flames in bowls. That the shafts are light falling through the windows is a reading of shape and place (Medium); places, sizes and times are High.

| Group | Shafts (x; y; z) | Panel |
| --- | --- | --- |
| 1 | object 5: 35.8 to 115.6; 144.7 to 210.6; 35.3 to 60.9 | object 6: at x 115.6; y 163.3 to 213.9; z 32.3 to 63.7 |
| 2 | objects 7, 8, 9: middles at x 39.9, -8.1, -56.1; 135.8 to 201.7; 92 to 173 | object 10: at z 171.6; x -71.2 to 56.0; y 156.5 to 207.1 |
| 3 | object 11: -131.7 to -51.9; 151.4 to 217.3; 35.2 to 60.8 | object 12: at x -131.5; y 172.4 to 223.0; z 32.3 to 63.7 |
| 4 | objects 13, 14, 15: middles at the same three x; about the heights of group 2; -77 to 4 | object 16: at z -75.7; x -71.2 to 56.0; y 154.3 to 204.9 |

- **Before its legend is awake** no shaft and no panel of a group is drawn and its bowls are dark (but see the crossed glow below). So on the first visit the hall has no shafts and none of the eight bowls burns.
- **The clip of a shaft:** only its width across the window grows, evenly, from 0.01 to 0.948 of full size. At speed 1.2 that takes 0.5 s (30 ticks). Then it stays as it is.
- **The dark bowls crackle all the same (original quirk).** The eight placed crackle sounds (part J, J9.1) depend only on where the camera is; no flag and no script reaches them (SPEC-0031, Placed sound emitters). High from the rules; not heard in play.
- **They light the characters all the same.** The hall's light set has one orange point light (255, 128, 48), strength 0.5, radius 25, just above each of the eight bowls, and no flag switches it. So a hero who comes within 25 of a dark bowl's light is tinted orange (SPEC-0028, section 2; SPEC-0046, Character lights). The walls and the floor take no light from it. High for the records and the rule; not seen in play.

**What the script does for each line of the list:**

- Legend flag off: nothing.
- Legend flag on, shown flag off: the new-statue shot of the table below. The shown flag is set first.
- Both on: the group's objects play once from their first pose at speed 1.2 and the effects start. No shot, no wait.

| Tick from the start of one shot | What happens |
| --- | --- |
| 0 | shown flag on; sound 5 started and stopped in the same tick (nothing is heard); objects start at speed 1.2; the first camera shot listed in the group's record; hero held |
| 12 | the group's effects start |
| 72 | normal camera, hero free; the next statue of the list starts in the same tick |

A player who comes back only after the fourth legend sees four shots in a row, about 288 ticks (4.8 s). The first starts on the first ticks after the arrival, while the picture is still covered by the fade of the load. The picture comes up only after 6 passes without a read (part I, I2.1). On the visit with all four awake the set of people is read at the same time, so the first shot, on a slow drive also the next, can pass partly or wholly unseen; the script does not wait. A rewrite that wants all four seen starts the list when the picture is up (rewrite choice).

**Crossed glow (original quirk).** Besides the script, a per-tick rule keeps the effects of awake legends on, and its list is not the same: 100 to group 3, 106 to group 1, but **102 to group 2 and 104 to group 4**. So with the Treasurer awake and the Rogue not, the script serves group 4 and the per-tick rule serves group 2; with the Rogue awake and the Treasurer not it is the other way round. Only the effects of the wrong group start; its objects do not play. With both awake all is right again.

**Which bowls burn while only one of 102 and 104 is on.** Every start asks first whether the bowl is in the camera's view: more than 15 away and more than 60 degrees off the view direction, the start is refused (SPEC-0034, section 5.2). The per-tick rule asks again on every tick, the script only once per load.

| Visit | The legend's own bowls (script) | The other group's bowls (per tick) |
| --- | --- | --- |
| the one with the new-statue shot | burn from tick 12 of the shot, for the whole visit, because the shot looks at them | burn whenever they are in view |
| every later one through the hall door | **stay dark for the whole visit**, though the shafts and the panel show: at the single try all four side bowls lie outside the view | burn whenever they are in view |
| after a save is loaded in the hall | each bowl burns or stays dark by the way the hero faced when he saved | burn whenever they are in view |

High for the rules and the places; Medium-High for the refusal at the hall door, which is worked out from the camera places and was not seen in play. Groups 1 and 3 have no such trouble, since both lists serve the same group.

The per-tick rule also starts the effects before the 12 ticks of the shot have passed. If the rewrite wants the picture the designers meant, use the script's list for both; for an exact copy keep both lists.

**What 688 to 691 do elsewhere.** The Bazaar's people read 688 and 690 (part J, J3). They worry until the player has *visited the hall* after waking those legends.

### C9. The sword scene (4.30)

Trigger 17 fires on any tick of contact with 335 on and 336 off. It does not test who or what touches the box, or the entry state: either hero starts it, and so does a shot of his that flies into the box. The scene then runs from where he stands, and the walk brings him there. The walk has no time limit: started by a shot from a bad place, it can hold him for good (part K, K5). It runs once per game.

| Tick | What happens |
| --- | --- |
| 0 | 336 and 97 on; west block gone; movie 69 queued |
| - | movie 69, 61.87 s |
| 1 | shot 13 (0.6 s, then held on its last picture); hero held |
| 2 | the hero walks to record 4 and turns to -x; waited (W ticks, by where he stood) |
| 2 + W | line 66; it gives one Altadorian Sword (item 105); the player closes it (T3) |
| T3 + 1 | the hero draws his weapon; King Altador starts to walk to record 2 and stops 1.1 short (not waited); the hero plays clip 164, waited: about 148 ticks for Tor, who moves 1.5 forward in it, about 236 for Roberta, who stays in place |
| clip end + 60 | normal camera, hero free |

- The sword is a gift of the line, not of the script. A rewrite that shows its own text must give the item itself. It is the only source of that sword.
- The scene works with either hero; the item goes to the common bag and only Tor can use it.
- King Altador may still be walking when the hero is free.
- If the game is saved after flag 336 and before line 66, the sword is lost. This cannot happen in play: the hero is held and the save point is out of reach.

After it the west passage is open: walk west past x -91 into pack 1391. That pack is already in memory as the hall's neighbour, so there is no load picture. The passage and lift belong to part G.

**Errands of 4.31.** The exit still works. All four districts are friendly now. Everything optional ends at step 4.39.

### C10. The city: which worlds are in memory

All five outdoor packs of the city share one coordinate frame.

| Pack | Buffer | Where | Floor height |
| --- | --- | --- | --- |
| 1370 hub (no script, no people, no items) | transition | plateau around (0, 0), radius about 164 | 30 |
| 1363 Park | exterior | z 72 to 582 (in front of the hall door) | about 0 |
| 1350 Arena | exterior | z -585 to -105 | 0 |
| 1358 Money | exterior | x -585 to -105 | 0 |
| 1353 Bazaar | exterior | x 112 to 592 | 0 |

**Memory holds the hub and exactly one district.** Each district's neighbour list names only the hub. The hub's list names the four districts; the cell of 25 by 25 under the hero says which one is wanted.

**Which district the hub asks for.** Roughly the quadrant he stands in: |x| < z Park; |x| < -z Arena; x > |z| Bazaar; x < -|z| Money. The true borders are stairs of cells 25 wide. West of the middle range the cell asks for Money, east of it for the Bazaar:

| z from, to | Middle range of x | It asks for |
| --- | --- | --- |
| -203.6 to -178.6 | -23.9 to 26.1 | Arena |
| -178.6 to -153.6 | -73.9 to 101.1 | Arena |
| -153.6 to -128.6 | -148.9 to 151.1 | Arena |
| -128.6 to -103.6 | -123.9 to 151.1 | Arena |
| -103.6 to -78.6 | -98.9 to 126.1 | Arena |
| -78.6 to -53.6 | -73.9 to 101.1 | Arena |
| -53.6 to -28.6 | -48.9 to 76.1 | Arena |
| -28.6 to -3.6 | -23.9 to 51.1, without the cell 1.1 to 26.1 | Arena |
| -3.6 to 21.4 | -23.9 to 51.1 | nothing new |
| 21.4 to 46.4 | -48.9 to 76.1 | Park |
| 46.4 to 71.4 | -73.9 to 101.1 | Park |
| 71.4 to 146.4 | -148.9 to 151.1 | Park |
| 146.4 to 171.4 | -73.9 to 101.1 | Park |
| 171.4 to 196.4 | -23.9 to 51.1 | Park |

So the two sides are not alike: from z 71.4 on the whole width of the plateau belongs to the Park, also its corners such as (120, 80). The ramps down to the Money District and the Bazaar (part I, I2.4) end at z 70.5, just before that line, so on a ramp the district ahead is never exchanged.

**What happens at a border.** The wanted district is read in the background into the one exterior place, and the old district is thrown away. Play goes on and nothing is shown, except at the gates below. When the hero later steps from hub ground onto ground that only the district has, that district becomes the current world and its start routine's arrival step runs with no value, so he is not moved.

**Loading gates.** Thirteen unseen boxes of the hub keep the hero from outrunning the read. While he touches one and any world or character set is still being read, the whole game world stands still, as in the pause but without a page, and the small loading spinner turns (SPEC-0023, section 35). When the read is done, play goes on from the same spot. With nothing being read the boxes do nothing; they never push (High; rule in SPEC-0026, Boundary wait).

| Gates | Where (x, z) | Heights |
| --- | --- | --- |
| 8, on the stairs, one across the upper flight of each | x 104 to 115.4 or -116.4 to -104.9, with z -32 to -25 or 32.4 to 39.4; and x -35.5 to -28.5 or 24.3 to 31.3, with z -115.8 to -104.3 or 105.3 to 116.7 | 18 to 42 |
| 4, along the parapet above each pair of stairs, for a hero who jumps over it | about 3 thick at x or z 104 to 107 and -107 to -104, from about -34 to 38 along the side | 27 to 50 |
| 1, before the hall door | x -16 to 15.7, z 63.7 to 95.8 | 30 to 53 |

**Nobody jumps off the hub.** An unseen wall closes the plateau all round. It stands along the outer rail, at x or z 117.4 and -117.4 with cut corners, from height 29.9 to 63. The strip of floor behind it cannot be reached. A hero who jumps the parapet (top 32.3, so 2.3 above the floor; it cannot be grabbed) comes down inside the wall, on the stair flight below, at height 15 to 30 according to the place; the fall costs no health. So the stairs are the only way down (High for wall and heights; not played). A rewrite that leaves this wall out lets the hero fall 30 onto ground that may belong to a district not in memory.

A rewrite that loads faster needs no gates, but it must not let the hero step off the hub before the district is there: he would fall to height 0.

**What this means for a district's memory:**

- A district that was replaced starts afresh when it is asked for again: its people, objects and private words are new.
- A district he only left for the hub, without crossing a border on the plateau, is kept as it was. Its scripts and script triggers stand still while the hub is current, but **its characters do not**: they are updated on every tick that is not paused, so its enemies go on thinking and moving while he stands on the plateau.
- Walking around the plateau replaces the district each time a border is crossed. Do not keep all four in memory: the other three districts are absent, and nothing of them thinks.

**No deadly ground.** The hall, passage 1391, the hub, the four districts and the Library have none and no hurting ground, and all their water is shallow: at most 1.64 deep (Money District), while water kills from more than 2.3 (SPEC-0055). So a fall there, also from the edge of the plateau, never harms and needs no return place (High).

**Ways.** Four pairs of spiral stairs lead down from the plateau, one pair to each district. Each stair ends in a ramp. The feet of the two ramps are at (x, z):

| District | Feet |
| --- | --- |
| Arena 1350 | (-70.5, -137) and (70.5, -137) |
| Bazaar 1353 | (136, -70.4) and (136, 70.4) |
| Money 1358 | (-136, -70.5) and (-136, 70.5) |
| Park 1363 | (-70.5, 136) and (70.5, 136) |

All are plain walking with no step above 2.9. A hero coming down changes from the hub to the district exactly at the foot, because the hub's ground ends there; going up he changes high on the stair (part I, section I2.4).

| From | Way | Units |
| --- | --- | --- |
| hall door to Arena stair foot, Coliseum door | east round the middle, north, down | 574 |
| hall door to Money, ground floor under the Treasury | west, down | 654 |
| hall door to Bazaar statues | east, down | 487 |
| Bazaar (218, -32) to hall door | up the east stair | 333 |

**The districts do not join each other at ground level (Medium-High).** Their floors nearly touch along the diagonals, and between 1353 and 1363 they overlap a little near (160, 160). But a wall 53 units high, about 14 units inside each edge, runs along every diagonal from the hub cliff to the outer rim. The way between any two districts is up one stair and down another.

**The dark cloud.** The hub holds four large layers of scenery, each about 659 across, one above each district, about 70 to 180 units up. Layer over the Arena is shown while 100 is off, Money 102, Bazaar 104, Park 106 (all need 332 on). They vanish as the legends wake. That they are the dark clouds over the city is a reading of their size and place (Medium); when they show is High.

**Hub tint.** While the camera is on the plateau the hub also has one tinted area per district with the same four flags, and one in the middle that is always on. Rules in SPEC-0006, Zone records.

**Music in the hub.** The hub's row has no tune: the district's tune fades out over 6 s.

### C11. Hostile and friendly: the common rule

| District | Flag | Set by | Hostile set | Friendly sets |
| --- | --- | --- | --- | --- |
| Arena 1350 | 100 | Coliseum 1371 | 0 | 1 |
| Money 1358 | 102 | Treasury 1397 | 0 | 1 always; 2 or 3 by place |
| Bazaar 1353 | 104 | Sewer Shrine 1394 | 0 | 2 always; 1 or 3 by place |
| Park 1363 | 106 | Park Shrine 1398 | 0 | 1, 2 or 3 by place |

The Smithy 1407 also sets flag 100, but its door needs 100, so that never matters.

With the flag off:

- the hostile set is there and nobody else, apart from a wild petpet in three districts and the Mortogs of the Park;
- shop doors show the prompt and answer Square with line 0;
- stalls have no goods, except four pieces of food in the Arena district (below);
- signs, floor items, digs, story doors and save points work as usual.

With the flag on: the hostile set is never loaded again; the people, stalls and shop doors work.

**Look and music follow different flags.** This is an original quirk and easy to get wrong.

| Pack | Dark tint ends with | Dark tune ends with |
| --- | --- | --- |
| Arena 1350, Coliseum 1371 | 100 | never (it needs only flag 248, on since Act 3) |
| Money 1358 | 102 | **100** |
| Library 1414, Treasury 1397 | no dark tint | **100** |
| Park 1363, Park Shrine 1398 | 106 | **102** |
| Bazaar 1353 | 104 | 104 |
| Sewer Shrine, all five packs | no dark tint | 104 |

So in the usual order the Money District has its bright tune before its Treasurer is awake, and the Park before its Petpet Handler is. The Arena district keeps the dark tune for good. The tune changes at the moment the flag changes, not at the next load. The same key also gives characters their violet skin tint (SPEC-0022, Variant key check). Shops and the Hall use one tune always. Rules: SPEC-0009, Music selection and Area to music row.

**Killed minions.** A minion that is killed stays dead while its district stays in memory. What happens later depends on how the district leaves memory:

| The district leaves memory by | Kills |
| --- | --- |
| a door that loads another outdoor pack (Hall, Coliseum, Treasury, Library, Sewer, Park Shrine, Secret Sewers) | remembered: they stay dead for the rest of the game, also after saving |
| a save, for the hub and the district present at that moment | remembered |
| being replaced from the plateau by another district | **forgotten**: all of them stand there again |

After a load of a save the hero stands where he saved, and the hub and district of that moment are read again. After a game over the last save (or session copy) is used in the same way. When one hero dies and the other lives, nothing is reloaded.

Unless a script says otherwise, at most 6 characters of one set are active at once. They are taken up as the hero comes near and let go beyond 280 units (SPEC-0006, Character activation, streaming and kill memory).

### C12. The districts one by one

Flames, fountains, dig sparks and bushes of each district, and the light on the characters there and in the Hall: part J, J10.1 to J10.3.

#### C12.1 Arena District, pack 1350

**In.** On foot by the stair, or:

| Value | From | Record | Camera |
| --- | --- | --- | --- |
| 30 | Smithy 1407 | 1 | distance 10 |
| 50 | Magic shop 1419 | 3 | distance 10 |
| 60 | Coliseum 1371, ordinary | 5 | distance 10 |
| 10 | Secret Sewers 1369 | 4 | distance 10 |
| 20 | Coliseum, after a bout or the wave trial | 6 (0, 0.5, -338.1) | set by the talk that follows (part A) |

Value 40 (record 2) has no sender in play.

**Out.** Door 2, the Coliseum: plane at z -346.4, x -5 to 5; "Enter", no flag. Doors 0 (Smithy, near (-325, -404)) and 1 (Magic shop, near (288, -383)): need 100, else line 0. Trigger 2, an upright cylinder at (0, -1.2, -571), radius 4: the Secret Sewers, on contact, **no prompt and no flag**.

**Hostile set 0.** All wait at their places; how they wake and fight is part H. The Magicians, the Wizards and the Grunts they call have no flying mesh in this pack: Magicians and Wizards shoot from the spot and most of them soon hide again, a called Grunt flies off (part H, H5).

| Kind | Entities at (x, z) |
| --- | --- |
| Brutes, 9 | 2 (-22, -285) and 3 (19, -284), both 17 up; 5 (-128, -294); 6 (-146, -296); 8 (276, -407) 35 up; 9 (307, -377) 10 up; 11 (124, -479); 14 (-192, -432); 15 (-224, -440) |
| Magicians, 6 | 4 (0, -255) 17 up; 10 (314, -409) 26 up; 12 (180, -465); 13 (128, -416); 16 (-202, -457) 18 up; 22 (173, -249) |
| Wizards, 2 | 7 (-144, -272); 17 (172, -262) |
| Grunts, 4 | 18 to 21, no place: they come only when a Wizard calls them |

Two wild petpets are part of this set (0 at (-362, -417), 1 at (0, -304)); in the friendly set one is there (23 at (-368, -400)).

**Friendly set 1.** Sevaric 24, arena master, (0, 0, -342); Bremner 25, food stall, (-209.5, 0, -387.8); Cestius 26, Gyrtias 27, Talos 28, Tharius 29, Nicodromos 30 and Tullus 31, who walk rounds. Sevaric greets the hero when he comes within 15; leaving the volume of radius 100 around him only allows the next greeting. Both only when 100 was on at the load.

**Stall goods.** Four pieces of food at Bremner's stall belong to the pack itself, so they lie there in the hostile time too.

**Secret Sewers, pack 1369 (optional, always open).** No flag, no talk, no save point; the same at every stage. Enemies: part H; chests and pots: part J, J6.

- *In.* The hero lands on record 0, (-39.4, 7.46, 201.7), facing -z, at the foot of the ladder he came down. The script makes no camera call.
- *Out.* Trigger 1, the box x -44.3 to -34.3, y 15.6 to 25.6, z 197.8 to 210.0, at the upper end of that ladder. The ladder's face is at x -40.1 to -38.4, z 206.0, climbed facing +z, from y 6.2 to 23.8; the platform at its foot is at y 4.55 (x -47.8 to -31.5, z 197.6 to 211.8), and the hero jumps down from it into the water. On any tick of contact it loads 1350, with no prompt. The value 10 for 1350 is left when the Sewers load, not at the exit.
- *Lever.* Trigger 0, an upright cylinder, base (-34.4, -5.7, -40.6), radius 3.1, length 5.4, in the sunken basin behind the gate. "Use"; a fresh Square works once per load, and the prompt then stays away. The hero walks to record 1 (the same point, facing +z), waited; hero animation 140; lever object 1 plays, waited (56 ticks); shot 4, a still, hero held; gate object 0 plays, waited (72 ticks), and rises 10.2; 60 ticks; normal camera, hero free.
- *Gate.* It stands across x -27.8 to -3.2 at z -35, between the first hall and the basin, solid while shut and shut again at every load. It is a short way back and locks nothing: without it the hero goes round by the west passages and climbs down into the basin at (-41.4, -68.9). High for the script and the shapes, Medium-High for the way round (computed, not played).
- *Shape.* One storey of shallow water (bed about -0.7, surface about 0) runs as a ring: from the ladder south to the first hall (x -58 to 17, z -26 to 74), west (x -203 to -115, z -23 to 58), south-west with the sealed chest (x -193 to -115, z -119 to -28), east again to the south hall (x -67 to 18, z -184 to -103) with a dry platform 7.4 up, x -24.6 to -8.3, z -165 to -151, that holds the plain chest. In the middle lies the basin, x -53 to 19, z -104 to -31, bed -8.9, water to -7.7. Three small landings at 0.73 lead into it, each with a ladder (top at y 1.9, reaching below the bed): north, behind the gate, x -20 to -10, ladder at (-15.0, -40.7); west, z -73 to -63, ladder at (-41.1, -68.1); south, z -104 to -95, ladder at (-15.1, -94.5). The west and south landings are open from the ring. Both chests can be reached without the lever (Medium-High, computed).
- *Coins.* The 16 coins of 1 NP lie at y 2.2, at (x, z): two at (-9.0, -150.9), then (-46.1, -134.3), (-58.9, -128.1), (-84.8, -131.6), (-109.6, -136.3), (-118.6, -124.9), (-146.9, -120.0), (-146.9, -96.9), (-116.3, -67.5), (-107.9, -73.9), (-96.8, -68.4), (-78.7, -62.5), (-59.2, -72.7), (-39.6, -3.9), (-7.0, -26.1).

#### C12.2 Money District, pack 1358

**The tables are in part E:** the six doors, the arrival values and the landing places in E3.1, the fourteen hostile minions (3 Brutes, 3 Wizards, 5 Archers, 3 Magicians, no Grunts) in E3.3, the friendly sets with their two boxes in E3.4. In short: the two shop doors need 102, the lower Treasury door needs 695, the other three need nothing; the upper Treasury door can be reached only along the raised roads, and those only through the Library.

**Friendly sets.** Set 1 is there at once. A second place holds set 2 (Claudius, Centurius) or set 3 (Postmaster Tilbar; Adale with the prize wheel), by the last box entered: box 3 (trigger 3) loads set 2, box 4 (trigger 4) loads set 3. Entering a box whose set is already there does nothing. The two boxes meet, with a gap of about 10 units, along the line x + z = -230. Box 3 is the strip on the side of the Park, box 4 all the rest.

**The two sets are split across that line.** Claudius (set 2) and Tilbar (set 3) stand in box 3; Centurius (set 2) and Adale (set 3) stand in box 4. So Adale is there whenever the hero is on her side, but **Tilbar is taken away as the hero walks up to him**, in every ordinary way of walking (High from the rules and places; not played):

- Tilbar's place is 61 units inside box 3 from its nearest side, and 94 from the side toward box 4. Talking needs the hero closer than 5.8, so the hero is always well inside box 3 by then.
- Box 3 reaches from height -157 to 155, so neither the ground nor the raised roads pass it.
- The first tick of a contact by the hero with 102 on starts the change at once: the script first writes down which set is wanted, then empties the place, then loads set 2. Tilbar is gone in that moment, not when the load ends.
- Nothing puts set 3 back while the hero stays in box 3. The feet of the two Money ramps lie outside both boxes: (-136, 70.5) is 18 units from box 3, (-136, -70.5) is 19 units from box 4, so the ramp he takes decides which box he meets first. The shops inside box 3 change nothing.

One exception exists. The pack runs at most two set changes at a time and drops a third one asked for meanwhile. A hero who enters box 3, then box 4, then box 3 again across the gap of 10 units, all while the first two loads still run, is left with set 3 and can talk to Tilbar. That needs each leg of about 8 units (0.4 s of running) inside loads of about 1 MB each; whether a disc drive is slow enough is Medium. It is not ordinary play.

So the seven deliveries cannot be started in ordinary play. An exact copy keeps this. A rewrite that wants them playable must have set 3 there while the hero is near Tilbar, for example by keeping both sets loaded (rewrite choice).

The prize wheel works only when 102 was on at the load. The wheel, the deliveries and the talk lines are in SPEC-0059 and SPEC-0043. A wild petpet, entity 0, is at (-527, 0, -85) at all times.

#### C12.3 Bazaar District, pack 1353

**In.** Value 10, Armourer 1405 and also the exit of the Sewer Shrine: record 1 (218.0, 3.0, -32.3). Value 20: record 3 (301.5, 1.5, -202.6), with a placed effect started; no pack sends this value in play. The Sewer Shrine's exit sends no value of its own: value 10 was left when the hero dropped in, and nothing clears it on the way. Camera distance 10.

**Out.** Door 0, Armourer: needs 104, else line 0. The statue puzzle and the drop into the Sewer Shrine work until both 104 and 353 are on (they are set together); at the next load neither is there.

**Hostile set 0.**

| Kind | Entities at (x, z) |
| --- | --- |
| Brutes, 6 | 1 (276, 3); 2 (346, 25) 23 up; 4 (307, 163); 5 (386, 172); 13 (413, -175); 14 (458, -135) |
| Artillery, 6 | 3 (310, 16); 6 (352, 207); 9 (305, -150); 11 (467, 34) 12 up; 12 (444, 28); 15 (447, -159) |
| Warriors, 3 | 7 (278, -162) 11 up; 8 (302, -175) 12 up; 10 (458, 46) 11 up |

**Friendly sets.** Set 2 at once: Windsor 18 (stall, (360.5, -2.7, -113.9)), Feyara 19 (stall, (450.4, -3.2, -88.9)), Timon 20, Lucius 21, Porthos 22, and the stall goods. A second place holds set 1 (Rogin the Wretched 16, Zethus 17) or set 3 (Hipponous 23, Vitellius 24).

| Trigger | Box corners (x, z) | Loads |
| --- | --- | --- |
| 7 | (724, -454), (-27, -521), (-66, -79), (685, -12) | set 1 |
| 8 | (682, 18), (-69, -48), (-108, 394), (643, 460) | set 3 |

Each fresh entry empties the place and loads again, even when that set is already there; so its people jump back to their first places.

Between the two boxes runs a strip some 31 wide that belongs to neither, and record 1 lies in it. After the Sewer Shrine, or a load of the pack with that record, the second place is therefore empty: Rogin and Zethus come when the hero goes to -z, Hipponous and Vitellius when he goes to +z. Record 0 and the save point (181.9, 0.5) lie in box 8, record 3 and the save point (249.6, -208.7) in box 7, the feet of the hub ramps in one box each.

**Rogin sells his three maps only in the friendly time.** He is in set 1, and set 1 is never loaded with 104 off.

**Goods and talk.** The goods of both stalls with their prices, the lines, and the draw between worried and ordinary lines are in part J, J3. The worried lines end only when the player has been in the hall after the Petpet Handler and the Gladiator woke (690 and 688). A wild petpet, entity 0, is at (403.6, 0, -114.9) at all times.

#### C12.4 Park District, pack 1363

**In.**

| Value | From | Record |
| --- | --- | --- |
| 10 | Hall | 1 (0, 31.04, 79.23), facing +z |
| 20 | Park Shrine | 3 (0.3, 9.3, 447.8), facing -z |
| 30 | Food shop 1409 | 5 (-124.8, 2.9, 227.4) |
| 40 | Negg shop 1423 | 2 (-312.6, 3.0, 421.7) |
| 50 | Potion shop 1425 | 4 (321.8, 2.8, 390.1) |

Camera distance 15. Record 1 is on a small ledge of the Park itself, x about -7 to 7, z 68 to 88, level with the plateau. Every cell of the Park names the hub, so the hub is read at once; one step further south or to the side is hub ground.

**Out.** Trigger 2, the hall door (C7). Trigger 3, the Park Shrine: box x -3.2 to 3.8, y 0.1 to 18.5, z 448 to 455; "Enter"; opens when the Mortog puzzle is done in this load, or was done before (692), or 355 is on; else line 0. Doors 0 (Negg shop, (-310.0, 421.8)), 1 (Potion shop, (321.6, 387.6)) and 2 (Food shop, (-122.4, 227.3)) need 106, else line 0; each is about 3.5 to 3.8 wide and "Enter" shows in the reach of a door (High).

**The lever.** Trigger 1, box round (-0.3, 4.2, 235.9): prompt 6; Square opens two gate leaves at (0, 230) for good and sets 693 at once. The leaves swing for 65 and 69 ticks; no camera, no sound from the script, and the hero stays free (High). A short cut, not needed.

**Always there.** Four Mortogs, entities 0 to 3, also in the friendly time. The puzzle is in part D.

**Hostile set 0.**

| Kind | Entities at (x, z) |
| --- | --- |
| Wizards, 3 | 4 (182, 283); 17 (-335, 402); 27 (-120, 416) |
| Grunts, 12 | 5 to 8, 18 to 21, 28 to 31, no place: called by the Wizards |
| Archers, 12 | 9 (182, 298); 10 (194, 289); 11 (300, 395); 14 (-143, 237); 22 (-343, 384); 23 (-310, 409); 25 (-13, 371); 26 (12, 367); 32 (-158, 409) 24 up; 33 (-112, 439); 35 (188, 447); 36 (208, 385) |
| Brutes, 6 | 12 (293, 396); 13 (301, 388); 15 (-160, 208); 16 (-174, 219); 24 (0, 352); 34 (187, 408) 16 up |

**Friendly sets.** There is one place for people, and it is **empty after every load** until the hero enters one of three boxes.

| Trigger | Box corners (x, z) | Loads | Who |
| --- | --- | --- | --- |
| 8 (south) | (2, 165), (-354, 517), (-3, 872), (353, 521) | set 1 | Valerian 37 |
| 6 (west) | (-148, 13), (-496, 357), (-351, 503), (-3, 159) | set 2 | Hamaul 38, Detheda 39 |
| 7 (east) | (6, 159), (332, 484), (449, 365), (124, 41) | set 3 | Gelon 40, Rizon 41, Eryx 42 |

All three boxes reach from height -35 to 71, so heights do not matter. The hall ledge is in none of them: arriving from the hall the Park is empty until the hero is down the stair. Records 2 and 5 are in the west box, 4 in the east, 3 in the south. Each fresh entry empties the place and loads again, also when that set is there. As in the Money District at most two set changes run at a time and a third asked for meanwhile is dropped; a hero who crosses three box borders within the reads can so stand in a box with the people of another loaded, until he enters a box afresh (High for the rule; whether a drive is slow enough is Medium).

**Talk quirk.** The six people go on worrying for the whole game, because their worries hang on 101 and 103, which never go off. Lines and shares: part J, J5.

### C13. Shops

Each is one room. Going in keeps the district in memory, so nothing in the district changes; going out puts the hero at the record of the tables above. Each keeper stands there only with the district's flag. Keepers, lines, goods and prices: part J, J8.

| Pack | District | Flag | Keeper's worried lines until | Parcel handed in (flags) |
| --- | --- | --- | --- | --- |
| 1407 Smithy | Arena | 100 | 102 and 104 | 607, sets 681 |
| 1419 Magic shop | Arena | 100 | 102 and 104 | 608, sets 682 |
| 1417 Potion shop | Money | 102 | 100 and 106 | 606, sets 680 |
| 1421 Mote shop | Money | 102 | 100 and 106 | 605, sets 679; never happens, this task is never offered (part J, J4.1) |
| 1405 Armourer | Bazaar | 104 | 100 and 106 | 611, sets 685 |
| 1409 Food shop | Park | 106 | 102 and 104 | none |
| 1423 Negg shop | Park | 106 | 102 and 104 | 609, sets 683 |
| 1425 Potion shop | Park | 106 | 102 and 104 | 610, sets 684 |

**Camera.** In all eight, once the keeper's set is loaded (at once if the flag is off), the script asks for the normal camera at distance 15, angle 0: in front of the hero, looking back at his face and the door (C0, rule 6), nearer where a wall is in the way. So the first picture of a shop shows the hero from the front, not the counter. High for the call; Medium-High for the picture, since the room may cut the distance.

A parcel: with the first flag on and the second off, the talk shows the thank-you line once, takes every parcel (item 33) from the bag and sets the second flag. Task 612 (686) is Rogin's.

### C14. Motes of Act 4 lying on the ground

Some Motes are placed only when a luck draw at the load of the district allows it (SPEC-0021, Pickup dispatch and the luck gate). **With luck 0 they are never there**, and with luck n the chance is the whole part of 4.1667 n, divided by 101, each Mote by its own draw. They are marked "luck". All others are there at every load, taken before or not (SPEC-0025). The packs outside the hall and the districts: part J, J8.

| Element needed in 1382 | Hall | Park | Arena | Money | Bazaar |
| --- | --- | --- | --- | --- | --- |
| Smoke (168) | (1.8, 166.3, 138.9) | - | - | - | (206.7, 0, -39.3) |
| Fire (160) | (-10.0, 166.3, -55.8) | - | (-6.4, 1.9, -341.8) | - | luck (561.5, 1.9, -19.7) |
| Fog (166) | - | luck (-71.3, 2.0, 428.5) | - | - | (354.0, 0, 170.2) |
| Light (170) or Sun (171) | - | - | Sun (-147.1, 10.3, -488.7) | Light (-356.6, -0.7, 66.0) | - |
| Bubble (162) or Water (163) | - | luck Bubble (106.6, 2.7, 464.5); Water (-74.5, 0.3, 292.4), (152.4, 0.3, 501.1) | - | Bubble (-156.5, 3.4, 0.1); luck Bubble (-330, -0.5, 296); luck Water (-218.2, -0.5, -122.7) | luck Water (261.1, 0, 79.8) |
| Leaf (164) or Rock (165) | - | Leaf (102.7, 0.3, 388.1); luck Leaf (-129.8, 0.8, 505.4); luck Rock (-119.2, 0.3, 248.9) | Rock (82.4, 0.3, -505.1); luck Rock (115.7, 0, -153); luck Leaf (-203.3, 0.2, -258.8) | luck Leaf (-450.6, 0.4, -261.6) | luck Rock (451.9, 0, -304.9) |

Others: Supernova in the Hall (-97.0, 166.8, 47.5) and the Bazaar (520.8, 30.1, -104.9); Lava by luck in the Arena (6.4, 1.8, -341.8) and the Bazaar (355.6, 2.3, -220.4); Shadow in the Money District (-428.6, 0, 269.9), and by luck in the Arena (-132.6, 0, -202.5) and the Bazaar (416.7, 0, 295.2); Wind in the Park (-61.6, 0.3, 517.7), and by luck in the Money District (-305.2, 22.4, 79.9); a Nova in the Arena (225.4, 22.3, -350.1).

**Four of these lie high up.** No walk, ledge or jump leads to the first two from the street, and these packs have no ladders (Medium-High, computed from the ground data).

| Mote | It lies on | The way |
| --- | --- | --- |
| Supernova, Bazaar | a pointed roof that stands alone, about 34 across, 21 high at the edge and 30 at the top | **Rope Gun.** The pack has one aim target, (522.8, 36.7, -103.2), just above the pole on the roof's top. Let go with Square: he drops onto the roof |
| Nova, Arena | a narrow bar at height 22, from (210, -335) to (240, -365) | **Rope Gun.** Two aim targets, (214.0, 33.5, -338.7) and (236.1, 33.5, -360.9), one above each end of the bar |
| Wind, by luck, Money District | the far end of a side branch of the raised roads | on foot: from the road at (-320, 0) go to +z, the branch ends at the Mote. The raised roads are reached only through the Library (part E, section E3.2) |
| Sun, Arena | a flat roof, top 10.07, x -165 to -130, z -513 to -478 | on foot, by a **bounce pad**: a stone step at (-134.5, -483), top 4.26, which he climbs from the street; a jump from it onto the slanting pad beside it, middle (-140, -480), height 7.0 to 8.65; the bounce, 7.7 high, puts him on the roof (Medium-High, computed with walls, not played). Pad rule: SPEC-0033, Behavior 10 |

The three aim targets are on from the load, in the hostile time too; no script touches them. The camera must be nearer than 110 to the target. They are the only aim targets in the hub and the four districts. Shot and pull: SPEC-0033, state 27.

**Each pedestal of step 4.36 takes either of two Motes**, the lesser or the greater one. All six pairs can be had with luck 0 and without money:

| Pair | Sure places (no luck draw) |
| --- | --- |
| Smoke 168 or Shadow 169 | Smoke in the Hall and the Bazaar; Shadow in the Money District |
| Fire 160 or Lava 161 | Fire in the Hall and the Arena |
| Fog 166 or Wind 167 | Fog in the Bazaar; Wind in the Park |
| Light 170 or Sun 171 | Light in the Money District; Sun in the Arena |
| Bubble 162 or Water 163 | Bubble in the Money District; Water in the Park |
| Leaf 164 or Rock 165 | Leaf in the Park; Rock in the Arena |

**A player who saved none can still finish.** In the temple, the first strike on a pedestal with a wrong Mote, or with none, makes the lesser Mote of its pair appear beside it, once per load of the temple. Take it, put it in the weapon, strike again (part G, section G6.3). So the luck draw can never stop the story. This holds for the first Mote of each pedestal: if it is used up in fights before the pedestal is lit, no second one appears in that load, and he has to load the last save (part G, G6.3; part K, K5). The last fight needs a shield with a shield Mote (part B).

### C15. After a load, a death, or a second visit

| Case | Hall | District |
| --- | --- | --- |
| Load of a save | the hero stands where he saved; the start routine runs; statues awake before glow with no shot; the placed-piece count is 0 | hub and one district read again; friendly or hostile by the flag; people of the "by place" boxes come when he stands in a box |
| One hero dies | nothing reloads | nothing reloads; the minions stay as they are |
| Both dead | game over, last save or session copy | the same |
| Second visit in the same game | view scene not again (703); signs again; sword scene not again (336) | see Killed minions in C11 |

There is no save point in the Park or the hub. The Arena District has one, (0, 1.6, -277.1), on a round base under the raised middle, 69 units before the Coliseum door; it works in the hostile time too. The Bazaar has two, (181.9, 0.9, 0.5) and (249.6, 0.9, -208.7). The Money District has one at (-526.4, 30.4, -9.8), on the raised slab before the Treasury.

### C16. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| The hero walks out of the hall without the mosaic | The exit door tests nothing. The solid block at x 69 is the lock; it must be there, and solid, while 334 is off |
| The hero is shut in after the mosaic, on a later visit | With 334 on the block starts raised, at once, before the hero appears at record 1 right behind it |
| The four legends never appear, or come one by one | They are one set, chosen at the load by 96, which only the hall's start routine sets when all four flags are on. Test at the load, not at the moment of the fourth flag |
| Sword scene does not start | It needs 335, set in the same place. It must not depend on "first tick of a contact" |
| No sword in the bag | Line 66 carries the gift |
| The way west stays shut | The west block goes in the first tick of the sword scene, and must stay away at every load with 336 on |
| The hero is stuck after the mosaic or statue shot | A shot holds him; only the return to the normal camera frees him |
| Two or more districts in memory, enemies from another quarter shooting | One district at a time; the cell under the hero on the plateau chooses it |
| A load picture between hub and district | Read in the background; swap by ground |
| The hero falls after the hall door | He stands on a ledge of the Park; the hub must be read before he steps off it. Let the first read of the hub finish before the picture comes up, if in doubt (rewrite choice) |
| A district stays hostile after its legend woke | The choice belongs in the start routine. The return from the inner pack must be a real load of the district, not a return to a kept copy |
| A district turns friendly but minions are still there | With the flag on, set 0 must not be loaded at all; the kill record has nothing to do with it |
| The friendly Park is empty | Its people come only on entering a box. A fresh contact must be reported also when the hero is placed inside a box by an arrival or a load |
| Postmaster Tilbar cannot be talked to | So in the original too: he stands inside the box that takes him away (C12.2). To make the deliveries playable, keep both sets loaded (rewrite choice) |
| People of a district double | A place is emptied before the next set goes in |
| Killed minions come back, or never do | See the table in C11: it depends on how the district was left |
| Bright music in the wrong district | The original does this; see C11 |
| The hero can walk from the Bazaar to the Park below | The wall along the diagonal is missing |
| Too many Motes on the ground | The 17 Motes marked "luck" in C14 are not there at luck 0 |
| Dark clouds over the city never go | Four scenery layers of the hub, one per flag |

### C17. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 330 on, pack 1428 | let the end run | movies 56, 91, 57, 58; hero at (-8.0, 136.94, 48.0) in 1411 facing +x, free; 332, 333, 95, 99, 101, 103, 105 on |
| 2 | after 1 | walk to the exit | stopped at x about 68 by the block |
| 3 | no pieces | step on the mosaic | line 63 once; again only after leaving and entering |
| 4 | piece 25 only | step on the mosaic | piece gone, one part shown, free after about 196 ticks, line 63; 334 off |
| 5 | after 4, take 26 and 27, no load between | step on | 334 on, block up, movie 60 |
| 6 | after 4, save and load, take 26 and 27 | step on | both taken; 334 stays off; exit shut (original trap) |
| 7 | all three | step on | movie 60 queued about 372 ticks after contact |
| 8 | 334 on | load 1411 | block up from the first picture |
| 9 | 100 on, 688 off | enter the hall from the Park | hero at record 1; held 72 ticks; 688 on; nobody stands in the hall |
| 10 | after 9 | leave and enter again | no shot, hero free at once |
| 11 | all four on, 688 to 691 off | enter | four shots, about 288 ticks, order 100, 102, 106, 104; 96 and 335 on; five persons |
| 12 | after 11, Roberta selected | walk into the west box | 336 and 97 on, movie 69, walk, line 66, item 105 +1, free; west block gone |
| 13 | after 12, load a save | walk west | no scene; passage open; hero reaches 1391 with no load picture |
| 14 | only 102 on | look at the hall, then leave, come back and look again | first visit: shafts of group 4, bowls of groups 4 and 2; second visit: shafts of group 4, but only the bowls of group 2 burn (C8) |
| 15 | hub, all flags off | walk once round the plateau | exterior pack goes Park, Bazaar, Arena, Money (or the reverse); never two |
| 16 | 104 off | kill Brute 1 in the Bazaar, climb the stair, cross to the Arena quarter, come back | Brute 1 is there again |
| 17 | 106 off, in the Park | kill Archer 14, climb to the hall door without leaving the Park's quarter, enter the hall, come back | Archer 14 is not there, the others are |
| 18 | 106 off | Square at a Park shop door | line 0, no load |
| 19 | 106 on, load from the Park Shrine | stand at record 3 | set 1 loads on the first ticks; no minion anywhere |
| 20 | 106 on, from the hall | stand at record 1 | no people in the Park until a box is entered |
| 21 | 100 on, 102 off | enter the Money District | minions there, dark tint, bright tune |
| 22 | 102 on, 106 off | enter the Park | minions there, dark tint, bright tune |
| 23 | 100 on | Arena District | friendly, no tint, dark tune |
| 24 | 104 off | look for Rogin | not there |
| 25 | Bazaar, on the ground at (190, 140) | walk toward (160, 180) | stopped by the wall near (177, 157); he never reaches a place with x smaller than z (Medium-High) |
| 26 | Arena District, 100 off | walk into the cylinder at (0, -571) | Secret Sewers load with no prompt |
| 27 | luck 0, new visit to the Park | look at (-71.3, 2.0, 428.5) | no Fog Mote, however often the Park is loaded |
| 28 | 102 on, Money District, from the slab at (-527, 0) | walk to (-240, 150) on the ground | Tilbar and Adale are loaded in box 4; both go in the tick the hero enters box 3; Claudius and Centurius load; nobody stands at (-239.7, 149.9) |
| 29 | 335 on, 336 off | from the east, shoot into the box of trigger 17 without entering it | the sword scene starts; the hero walks to record 4 from where he stood |
| 30 | all three pieces | step on the mosaic, hold the stick from tick 200 to 220 | the hero moves during the fade, then is held again for shot 4 |
| 31 | 690 and 688 off, Bazaar, friendly | talk 900 times to Timon | about 300, 200 and 400 lines of the three groups |

### C18. Open points

| Question | Default if unresolved |
| --- | --- |
| Whether a real disc drive is slow enough for the box 3, box 4, box 3 step that leaves Tilbar in reach (in ordinary walking he is out of reach, High) | keep the original rule, or keep sets 2 and 3 both loaded as a stated change |
| Whether a hero can get over the diagonal wall by climbing (Medium-High that he cannot) | treat it as closed |

Settled: the hub is always read before the player sees the hall ledge. The hall door is a load at the end of a pass, and such a load keeps the picture covered until nothing has been loading for 6 passes in a row, and only then fades in (High; part I, section I2.1).

## Part A: the arena of Altador (steps 4.6 to 4.10, and the arena rounds)

### A0. Scope and how to read this

This part covers the Arena District (pack 1350) as the front yard of the arena, the Coliseum (pack 1371) with its wave trial, the podium, the doors, the dais and Torakar, and the five arena rounds that Sevaric offers afterwards. The district as a place (enemies, shops, stairs, stall) is in part C, section C12.1.

- Positions are (x, y, z) in units. "Distance" is horizontal unless said otherwise. A heading of 0 looks along +z, 90 along +x, 180 along -z.
- 60 ticks are one second. A wait may be 1 tick longer or shorter than the tables where two script steps meet.
- "Record n" is entry n of the pack's own entry list. "Object n", "trigger n", "camera n" and "line n" are the pack's own numbers. "Set n" is character region number pack + 1 + n.
- "First contact" means the first tick of the hero's touch (part I, section I3.8). Standing in a trigger when a condition becomes true does nothing; he has to leave it and come in again.
- "Message a = b for the district" is a value left on the message board for the next level: kind 2 says where the hero comes from, kind 1 carries the result of a round. The board is not saved and a loaded game empties it.
- A camera given here by its distance alone stands **in front of the hero** and looks at his face (angle 0; part C, C0, rule 6). That holds for both arrivals and for the opening of a round, also for the 12 at the moment the fight begins.
- Confidence is High unless a line says otherwise. Nothing here was watched in the running game.

**There are two arenas in the game.** The fights against one single enemy (Rogue, Ixi Henchman, Sludgy, Skeleton Fighter, Werelupe Elite) are held in the Meridell village arena, pack 1176, in Act 1: SPEC-0063. In Altador every round is a ring of **six** enemies. No enemy of the wave trial or of the rounds is a Mote creature; the waves are Minions.

### A1. The route as a checklist

| Step | Place | What the player does | What comes on |
| --- | --- | --- | --- |
| 4.6 | 1350 | Walks to the arena door, Square ("Enter"). No flag is needed | - |
| 4.7 | 1371 | Steps on the left square of the ring floor, beats 6 Minions | 342 |
| 4.8 | 1371 | Steps on the right square, beats 6 Minions | 343 |
| 4.9 | 1371 | Steps on the middle square, beats 6 Minions | 344 |
| 4.10 | 1371 | Goes through the north door, down the ramp, toward Torakar's dais | 345 and 100, movie 61 |
| 4.10 | 1371 | Steps onto the dais, or goes back out by the arena door | dais: 596 and a prize (A7) |
| free | 1350 | Asks Sevaric for a round | 595 after a loss; 597 to 600 after wins |

All flags of this part: 100 district and arena friendly; 342, 343, 344 waves won; 345 Torakar awake; 595 has lost at least once; 596 to 600 round 1 to 5 won. All are permanent and saved.

### A2. Pack 1350 as the way in

**Door to the arena.** Upright plane at z -346.4, x -5 to 5; the hero comes from the +z side. While he touches it, "Enter" is shown. Square leaves message kind 2 = 60 for the Coliseum and loads pack 1371. It tests no flag, so it works in hostile and friendly times.

**The last save point** before the trial is in the district at (0, 1.6, -277.1). The Coliseum has none.

**Start of the pack, in order.**
1. The arrival step is set up.
2. If flag 100 is on *at this moment*, trigger 0 (sphere at (0, 0, -342), radius 15) and trigger 1 (same centre, radius 100) are switched on. They serve only Sevaric's greeting.
3. Doors, the sewer trigger, three signs, and the talks of the people.
4. A thread loads one character set: set 1 (friendly) with flag 100, otherwise set 0 (hostile). Flag 99 changes nothing. The choice is made once per load of the pack.

**Arrival step from the arena.**

| Message kind 2 | Meaning | What happens |
| --- | --- | --- |
| 60 | walked out by the arena door | hero at record 5 (0, 2.9, -345.3), heading 0; camera at distance 10 |
| 20 | dais, or end of a round | see below |

With 20, in this order:
1. **Each hero below full health is raised to full health**, also one who has 0. (The script asks for "below 50, set to 50", but the values are fractions where 1 is full. So every hero passes the test, and 50 is cut to the maximum. It is a full heal, not half.) The heal fills the health only. **A partner who died in the wave trial stays out of play**, with a full health bar: he cannot be chosen until one of these: a revival potion (SPEC-0055, section 2, item 8); **a save made after this heal and loaded again** (a loaded hero with health above 0 is always in play, so saving in the district and loading is enough; a save made while he has 0 health loads him dead); the loading of the shrine's course 1394; or the start of the final fight. The potion and the last two also need free swaps. The heal, a door, a change of pack and a round do not bring him back (High). Until then the full bar misleads: if the other hero falls outside a round, it is game over at once, as with any dead partner. A hero who fell in a round is not "dead" in that sense, and is ready again after the heal.
2. Hero to record 6 (0, 0.5, -338.1), heading 180.
3. The result is read from kind 1: 1 is won, anything else is lost.
4. Sevaric counts as "has greeted". The weapon is put away.
5. Wait until nothing is loading, then the result talk (A7).

After every arrival kind 2 is set back to -1 and kind 1 to 0. For value 20 no camera call is made.

### A3. Pack 1371: the place

A round building. The hero comes in at the south. Torches and other placed effects: part J, J10.2. The darker light in the passages: "Light on the characters", below.

| Part | Where | Floor height |
| --- | --- | --- |
| Entrance passage | z 126 down to about 45, x near 0 | 0 |
| South ramp and south door (object 10) | door at z 39.6 | rises 0 to 6 |
| The ring | round the centre (0, 0), radius about 31; the edge of the walk mesh is about 30 from the middle, with bulges to 36 to 38 | 6.0, rim 6.2 |
| Three squares in the ring floor | 4 by 4 units each, centres (-4, 0), (0, 0), (4, 0) | 6.1, flush at the start |
| North door (object 9) | z -39.9 | 3 |
| North ramp | z -36 down to -80 | 4.8 down to -15 |
| Lower hall | z -80 to about -175 | -15 to -15.6 |
| Dais with Torakar | centre (0.2, -144.7) | top -14.0 |
| Outer corridors, stands, cellar | round the ring; stands 12.9, cellar -17.2 | loot only |

**How it hangs together** (from the floors and walls on the disc; Medium-High):
- With the south door open and the north door shut, the hero can walk between entrance, ring, corridors, stands and cellar. **He cannot get to the lower hall by any other way than the north door.**
- With both doors shut and the invisible ring wall on, nobody leaves the ring and nobody gets in.
- **The ring has no slow ground.** The pack has five patches on which the hero walks slowly (ground kind 1; SPEC-0033, Behavior 4A.1), all far outside on the east side, 80 to 110 from the middle, at heights 10, 20 and 41. No enemy fights there, and such ground slows only heroes. A hero who is slow in the ring is slowed by a status or by a fault (High for places and kind).

**The objects and what they are.** Get this right first; it explains the whole script.

| Object | What it is | Motion |
| --- | --- | --- |
| 1 | left square, x -6 to -2 | a solid column that **rises** 2.9 out of the floor, top at 9.0; 77 ticks |
| 3 | right square, x 2 to 6 | rises 4.3, top at 10.4; 97 ticks |
| 2 | middle square, x -2 to 2 | rises 5.9, top at 12.0; 117 ticks |
| 10 | south door | swings through a quarter turn; 117 ticks |
| 9 | north door | swings through a quarter turn; 117 ticks |
| 4 | **invisible** wall round the ring | none; it is on or off |
| 8 | Torakar's still figure on the dais, with a solid block round it: 7 by 7 on the ground, turned 45 degrees, middle (0.2, -144.6), y -15.9 to -5.9 | none; it is on or off |
| 5, 6, 7 | the element-sealed chest in the cellar at (41.1, -17.2, 44.8), with trigger 5 | SPEC-0048, Element gate on hits |

The three squares together become a winners' podium: left low, right higher, middle highest. For objects 9 and 10 "start pose" is shut and "end pose" is open. For the squares "start pose" is down and "end pose" is up.

**Triggers of the trial.**

| Trigger | Place | Shape |
| --- | --- | --- |
| 2 | left square | flat box x -5.1 to -2.9, z -1.2 to 1.2, y 5.8 to 6.65 |
| 4 | right square | the same with x 2.9 to 5.1 |
| 3 | middle square | the same with x -1.1 to 1.1 |
| 1 | lower hall round the dais | upright cylinder, centre (0.2, -144.7), radius 21.3, y -15.6 to -4.6 |
| 0 | over the dais | upright cylinder, centre (0.2, -144.8), radius 2.8, y -14.0 to -4.5 |

**Height counts.** The three flat boxes end at 6.65. Once a square has risen, its box is buried inside the column, and the hero on top (9.0 and more) or beside it cannot touch it. That, and nothing else, keeps a gate from firing again during its own wave.

**The way out.** Plane at z 131.6, x -2.2 to 2.4. "Enter", Square: with flag 100 it leaves kind 2 = 60 for the district and loads 1350. With flag 100 off it only shows line 2. **So from the moment the hero walks in for the first time he cannot leave until the trial is finished.** With no save point either, the only other end is a game over or loading a save from the menu; both throw away flags 342 to 344 of this visit.

**Neighbour.** No cell of this pack names a neighbour world, so no transition world is in memory while the hero is here.

**Look and music.** The dark tint ends with flag 100; the dark tune stays (part C, section C11). Sounds 9 and 10 of the pack's own sound block are the door and the rising square.

**Light on the characters.** The Coliseum has light sets, 60 records; pack 1350 has none, so there every character has the four default lights of SPEC-0046 everywhere. Light sets reach characters only, never the building (High for the disc data and the rule). Part J, J10.1, has the same values beside those of the other packs.

- **The base light of this pack is dark**: ambient (23, 23, 23) instead of (50, 50, 50), one weak sun of colour (255, 255, 195) at strength 0.15, travelling (0.22, -0.96, 0.17), and the other two directions at strength 0.
- **A second record brings the default lights back** (ambient 50, three directions at 0.25). It has zone key 1, so it counts only while the followed hero stands on ground of a zone that sees zone 1; his zone decides for every character in the picture. Those are the ring, the ground close round it (south ramp, balcony) and the zone 0 pieces: zones 0, 3, 4, 6, 7 and 8.
- So hero and enemies are lit as usual in the ring, and are clearly darker in the entrance passages, the lower hall, the corridors, the stands and the cellar.
- 58 point lights help there, all of strength 0.5: 57 white ones of radius 13 to 16 along the galleries, at height 16.6 and 3.7, and one orange one (255, 128, 48), radius 13.7, at (10.7, 10.3, 25.7) beside the ring. Each lights a character only near it and only from the zones that see it.

**The dark cloud over the ring.** The Coliseum has its own four cloud layers, apart from those of the hub (part C, C10, "The dark cloud"). All are pieces of scenery that need 332 on, and each goes with one flag (SPEC-0046, Culling, the story layers; High for place and flag, Medium that they are meant as clouds). They may be drawn from every zone of the pack; no zone hides them.

| Goes with flag | x | y | z |
| --- | --- | --- | --- |
| 100, Arena | -330 to 329 | 109 to 115 | -330 to 329 |
| 102, Money | -1140 to -481 | 109 to 210 | 223 to 882 |
| 104, Bazaar | 235 to 894 | 63 to 182 | 38 to 697 |
| 106, Park | -330 to 329 | 73 to 182 | 732 to 1391 |

So during the whole trial a flat layer hangs about 100 above the open ring. It is gone once 100 is on, for the rounds and every later visit. The other three lie outside the building and stay until their own legend is awake.

**Things that break.** 39 pots with the common pot drop: 13 in the corridors (y 0), 11 in the stands (y 12.9), 10 in the cellar, 5 in the lower hall. Two of the cellar pots stand on the same spot, (35.7, 30.8). Four more things on the balcony break and give nothing: (-12 and 12, 20.8, -42) and (-11 and 11, 20.9, -43.5) (High).

### A4. Pack 1371: start routine

One question decides what the pack is: **is the kind 2 message for the district equal to 20 at load time?**

- Yes: an arena round (A6).
- No: the trial, or a plain visit.

Always: placed effect 0 is stopped; the way out and the arrival step are set up.

**Trial or plain visit.**
1. Triggers 0 to 4 are switched on (always; each tests its own flags).
2. With flag 345 off, object 8 (Torakar's figure) is shown.
3. With flag 100 off, the three squares are shown, all down. (Square 1 would be shown up if 342 were on. That cannot happen in play, see A8.)
4. With flag 100 on, the squares are **not shown at all**. The ring has its own floor at 6.0 below them, so nothing is missing under the hero's feet.
5. South door shown open, north door shown shut. The ring wall is off.
6. One place for a character set is made. **Nothing is loaded into it.** Set 6 is wave 1, set 7 wave 2, set 8 wave 3; each is loaded by its gate.

**Arrival step.** With message kind 2 for the Coliseum equal to 60 the hero stands at record 16 (0.1, 1.9, 126.5), heading 180, and the camera is set at distance 15. The message is then set to -1.

### A5. The wave trial (4.7 to 4.10)

#### A5.1 The three gates

A gate runs on first contact of the selected hero, with flag 100 off, and only if its own line holds:

| Order | Trigger | Needs on | Needs off | Must be at rest | Hero goes to | Square | Set | Flag won |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 2 (left) | - | 342, 343, 344 | square 1 | record 23 (-4, 0) | 1 | 6 | 342 |
| 2 | 4 (right) | 342 | 343, 344 | square 1 | record 25 (4, 0) | 3 | 7 | 343 |
| 3 | 3 (middle) | 342, 343 | 344 | squares 3 and 2 | record 24 (0, 0) | 2 | 8 | 344 |

If the line does not hold, nothing happens: no sound, no text. All three records have heading 180 (facing north, toward the shut door).

**The gate scene.** Black fades. All steps wait except where noted.

| Tick | What happens | Hero |
| --- | --- | --- |
| before 0 | he **walks** to the record and turns; not a jump | held from the first contact |
| 0 to 60 | fade out | held |
| 60 | both doors shown shut, ring wall on, camera 8 starts (not waited; 117 ticks, then it stays on its last picture) | held |
| 60 to 120 | fade in | held |
| 120 | sound 10 starts, the square starts to rise with the hero on it | held, carried up |
| 197, 217 or 237 (wave 1, 2, 3) | square at the top, sound 10 cut off | held |
| + 60 | fade out done: 257, 277 or 297 | - |
| the same tick | normal camera, **hero free**, old set thrown out, a thread starts to load the wave's set | free, picture black |
| + load time | set is there; the wave now counts; fade in starts | free |
| + 60 | picture clear | free |

The hero must be carried by the rising square while he is held. If he is not, he ends inside the column.

#### A5.2 The waves

All 18 stand on the same six places, all looking at the centre: P0 (25.8, 0), P1 (18.5, 19.3), P2 (0, 26.3), P3 (-26.4, 0), P4 (-18.3, -18.7), P5 (-0.1, -26.5) in x and z, height 7.2 on the disc; put them on the floor. The number in the table is the character's number in its set; it matters for the count.

| No. | Wave 1 | Wave 2 | Wave 3 |
| --- | --- | --- | --- |
| 0 | Brute at P0, variant 4 | Brute at P0, variant 1 | Brute at P0, variant 5 |
| 1 | Warrior at P1, variant 0 | Warrior at P1, variant 5 | Brute at P1, variant 4 |
| 2 | Warrior at P2, variant 2 | Wizard at P3, variant 1 | Brute at P3, variant 1 |
| 3 | Warrior at P3, variant 5 | Wizard at P4, variant 2 | Wizard at P4, variant 2 |
| 4 | Grunt at P4, variant 5 | Magician at P2, variant 4 | Wizard at P2, variant 5 |
| 5 | Grunt at P5, variant 0 | Magician at P5, variant 5 | Wizard at P5, variant 0 |
| 6 to 9 | - | - | four Grunts, variant 0, in reserve |

- The four reserve Grunts have no place. They come only when the Wizard of variant 0 throws one, and only while fewer than six characters of the set are active, a corpse that still lies there included. So none can come before the first of the six is dead and gone. How one arrives: part L, L4.4.
- No drops. No alarm group: waking one does not wake another.
- **They cannot be seen at first.** Minions in their waiting state are not drawn and cannot be hit (without the Tattered Cloak). When the picture comes back, the ring looks empty. A Minion that wakes first plays its emerge clip **still unseen and untouchable**, and stands there all at once when that clip has ended and it begins to fight: about 1.1 s after the wake for a Grunt, 1.3 s for a Brute or Warrior, 1.5 s for a Magician, 2 s for a Wizard. Only the Tattered Cloak shows them earlier. Rules: SPEC-0064, Shared rules for the four minion kinds.
- **Wake.** Waiting state 8. Each tick each waiting Minion compares its own distance to the selected hero with 40 times a factor for what the hero does *in that tick*. It wakes when the distance is smaller. The distance is horizontal, so standing high on a square changes nothing. The partner does not count. The script wakes nobody.

  | The hero | Factor | Wakes within |
  | --- | --- | --- |
  | stands idle | 0.7 | 28 |
  | walks slowly | 0.75 | 30 |
  | walks | 1.5 | 60 |
  | runs | 1.75 | 70 |
  | strikes, shoots, holds the shield, is hit | 1.0 | 40 |

  The full list by hero state is in SPEC-0038, Behavior 18.
  - Wave 1, hero standing idle on the left square: P0 (29.8) and P1 (29.6) stay asleep, the other four wake.
  - Wave 2, on the right square: P3 (30.4) and P4 (29.1) stay asleep.
  - Wave 3, in the middle (25.8 to 26.7): all six wake.
  - One step, one stroke or one hit taken wakes the rest: nobody is farther than 30.4.
  - Once awake, a Minion does not go back to sleep because the hero stands still. The one exception that is seen: a Brute, Warrior or Grunt whose own blow has killed a hero poses, fades and hides, and comes out again against the partner some seconds later (part L, L5).
- **Where they may go.** One ground mesh for walkers and one mesh for flyers (the Wizards), 36 triangles each, cover the whole ring (edge about 30 from the middle, with bulges to 36 to 38), *with no hole for the squares*. **The columns do not stop Brutes and Warriors at all.** A risen square has only wall faces and a patch of floor on top, and enemies never test wall faces (they test the border of their mesh, blocks and breakable things). So they walk through a column as if it were open floor; only the hero is stopped by it (High for the data and the rule, not seen in play). Nothing else is needed: no goal points, no guard areas.
- The hero is not put down from the column. He is free on top and has to jump or drop off. Falls never hurt (SPEC-0055, Falls, kill volumes and hazards).
- **A column is no safe place** (Medium-High, from the reach tables of SPEC-0064). The hero's feet are 3.0, 4.4 and 6.0 above the ring floor on the left, right and middle column.

  | Attacker | Left | Right | Middle |
  | --- | --- | --- | --- |
  | Brute, swing | can hit (reaches feet up to 3.4 above it) | no | no |
  | Brute, slam | can hit | can hit | can hit |
  | Warrior, first and third attack | can hit (4.2 and 3.9) | no | no |
  | Warrior, second attack | can hit | can hit | can hit (6.6; only just) |
  | Grunt | flies up to him | flies up to him | flies up to him |
  | Wizard, Magician | shoot | shoot | shoot |

  There is no special rule for this in the level. It follows from the ordinary contact test between the weapon and the body, with its real height. Because the column does not stop them, a Brute or Warrior comes as near to the hero on top as on open floor. The push between bodies works there too: a Brute nearer than 5.175 (its radius 4 and the hero's 1.175) moves the hero aside and can shove him off the column (Medium, computed).

#### A5.3 When a wave is won

A check runs every tick while a wave counts. It goes through characters **0 to 5** of the loaded set in order and stops at the first one that is not dead. For each dead one it waits a tick. So a wave is won about 6 ticks after the last death, and the thrown Grunts do not count. "Dead" is the kill mark of SPEC-0006, Character activation, streaming and kill memory; it comes at death, not when the body is gone.

Then, once:
1. The wave's flag goes on.
2. South door: shown open pose, sound 9, its clip is played (117 ticks, not waited). The ring wall goes off **in that same tick**.
3. After waves 1 and 2 that is all. The hero is never held. He can walk to the next square at once.
4. After wave 3, when 342, 343 and 344 are all on, the closing scene runs:

| Tick | What happens | Hero |
| --- | --- | --- |
| 0 to 60 | black fade out | free |
| 60 | camera 9 (a still shot on the north door) | held by the shot |
| 60 to 120 | fade in | held |
| 120 to 237 | sound 9, the **north door** opens | held |
| 237 to 297 | fade out | held |
| 297 | normal camera | free |
| 297 to 357 | fade in | free |

If the hero stands on the middle square when wave 2 is won, he has to step off and on again to start wave 3. Grunts thrown in wave 3 may still be alive; they stay and fight, but nothing waits for them.

#### A5.4 Torakar

**Trigger 1, first contact**, with 342, 343 and 344 on, 345 and 100 off. The hero comes down the ramp and touches it at about z -122.

1. Flags 345 and 100 on.
2. Black fade out, 60 ticks, waited. The hero is not held; he can go on walking.
3. In one tick: object 8 off (figure and its solid block), movie 61 asked for, placed effect 0 (on the dais, (0.2, -14.0, -144.8)) started, the word "exit open" set, fade in asked for.
4. The movie plays at the end of that pass; the game stands still. It can be skipped (SPEC-0026, Movies).
5. After it the picture is clear at once (the movie clears the fade), the camera is normal, the music starts from its beginning. No neighbour world is in memory, so nothing is loaded again: the hero stands where he was, and the pack, its open doors and the word "exit open" are unchanged.

**Trigger 0, first contact**, with "exit open" set: message kind 2 = 20 and kind 1 = 1 for the district, load of 1350. No button, no prompt.

- While object 8 stands there, its block keeps the hero out of reach of trigger 0. So he cannot already be on the dais when the movie comes, and the first contact is always still to be had.
- "Exit open" is a private word of this visit. It is not saved and is 0 on every later visit.

#### A5.5 The two ways out are not the same (surprising; reproduce)

| Way | Message | In the district |
| --- | --- | --- |
| Onto the dais | 20, result 1 | **Counts as the first arena win.** Both heroes full health; Sevaric's line 38, which pays 500 NP; two of item 147; flag 596. The next round offered is round 2 |
| Back through the ring and out by the arena door | 60, no result | Nothing. 596 stays off, round 1 (the brigands) can be fought and pays the same prize |

The district cannot tell the dais from a won round, because both leave the same two messages. After leaving by the door the dais can never pay: on later visits the north door is shut, and the word is 0.

### A6. The arena rounds in pack 1371

#### A6.1 How a round is asked for

Sevaric is character 24 of the friendly district, at (0, 0, -342), and stands still.

**Greeting** (trigger 0, radius 15, first contact, only if he has not greeted yet and no round result has been read in this visit). Line by the highest flag that is on: 600 line 4; 599 line 5; 598 line 6; 597 line 7; 596 line 8; 595 lines 9 and 10 in turn; none lines 11 and 12 in turn. "Has greeted" is cleared when the hero comes into the radius of 100 from outside. After a round or the dais he says only the result line (A7), and there is no greeting until the district is loaded afresh, however far the hero goes; the talk with Square still works.

**Talk** (Square at him):

| State | Question or line | Yes | No |
| --- | --- | --- | --- |
| 600 on | line 13 (line 4 if he has just won); no offer | - | - |
| 599 on | 14 | 22 | 28 |
| 598 on | 15 | 23 | 29 |
| 597 on | 16 | 24 | 30 |
| 596 on | 17 | 25 | 31 |
| only 595 on | 18 | 26 | 32 |
| none | 19 | 27 | 33 |

The highest flag that is on decides. If this visit began with a won result, the question is line 20 instead, after a loss line 21; the answers stay as in the table. Yes: after the answer line, message kind 2 = 20 for the district (its own message, read by the Coliseum) and load of 1371. It costs nothing. **The player cannot choose a round**; it is always the lowest one not yet won, and a won one never comes back.

#### A6.2 The five rounds

| Round | Chosen when | Set | At P0 | P1 | P2 | P3 | P4 | P5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 596 off | 0 | Bandit | Rogue | Thug | Bandit | Thug | Thief |
| 2 | 596 on | 1 | Dark Ixi Spearman | Dark Ixi Spearman | Dark Ixi Archer | Dark Ixi Archer | Dark Ixi Spearman | Dark Ixi Archer |
| 3 | 597 on | 2 | Giant Drackonack | Drackonack | Drackonack | Giant Drackonack | Drackonack | Drackonack |
| 4 | 598 on | 3 | Skeleton Fighter | Skeleton Archer | Skeleton Wizard | Skeleton Fighter | Skeleton Archer | Skeleton Wizard |
| 5 | 599 on | 4 | Werelupe Elite | Werelupe Basher | Werelupe Bone Thrower | Werelupe Bone Thrower | Werelupe Elite | Werelupe Basher |

The highest flag wins. All wait in state 8 with wake distance 40, no group, no drop, and are **visible and can be hit while they wait** (a hit then does double damage). The mesh is the same as in the trial.

How each fights: SPEC-0064, "Coliseum rounds (Altador Coliseum, pack 1371)" for rounds 1 and 3 and "Skeleton Legion" for round 4; SPEC-0065, "Altador Coliseum round 2: the Dark Ixi group" and "Altador Coliseum round 5: the Werelupe ring". Who may attack at the same time: SPEC-0038, section 45. From which tick a hero's blow counts: SPEC-0036.

#### A6.3 Start of a round

1. The death routine and the item routine of the round are set. **Every use of an item is refused**, from the quick panel and from the item page; nothing is used up. The ordinary death does not run (A6.5).
2. South door, north door and ring wall are shown shut. The squares and the figure on the dais are not shown.
3. A black fade out of 6 ticks.
4. A thread loads set 5 (Sevaric alone, character 30), then the set of the round, and waits for each.
5. It starts the watcher (A6.4) and at once the opening:

| Tick | What happens |
| --- | --- |
| 0 | All six and the hero held. Hero to record 14, the centre, heading 133. Sevaric to record 15, the balcony (5.6, 21.1, -32.5). Fighters to records 8 to 13, which are P0 to P5, each with a looping clip (table below). Camera at distance 5 |
| 1 | Black fade in, 41 ticks, not waited. Camera 4, 237 ticks long |
| 216 | White fade out, 41 ticks, waited; it cuts camera 4 short |
| 257 | White fade in, 41 ticks, not waited. Camera 5, still. Sevaric's line: 47, 46, 45, 44, 43 for rounds 1 to 5. Waits for the player |
| line closed | White fade out, 41 ticks, waited |
| + 41 | In one tick: fighters free and in their idle clip, hero free and standing, camera at distance 12. White fade in, 41 ticks, not waited |
| next tick | The hero stands 25.8 to 26.7 from each of the six, less than 28: all six wake together |

After that Sevaric walks to record 15 (he is there already) and repeats clip 55 for the whole round. He cannot be reached.

Opening clips, by place P0 to P5:

| Round | P0 | P1 | P2 | P3 | P4 | P5 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 121 | 70 | 3 | 122 | 113 | 70 |
| 2 | 7 | 10 | 8 | 19 | 13 | 39 |
| 3 | 3 | 5 | 7 | 18 | 18 | 5 |
| 4 | 115 | 18 | 85 | 118 | 118 | 85 |
| 5 | 16 | 5 | 6 | 18 | 16 | 6 |

#### A6.4 The watcher: won or lost

It runs once per tick from the start of the opening. It ends when all six are dead or the word "lost" is set. When it ends it looks at "lost" once more, and lost beats won.

**What "dead" means here decides rounds 4 and every second try.** The question is answered by the kill mark, which stays on once it is set. So:

- **Round 4.** Fighters and Archers of the skeletons lie down and get up again, after minutes by themselves or sooner when a Wizard raises them. That does not undo the kill: each of the six has to go down **once**, not all at the same moment. A skeleton that stands again can still hurt the hero, but it is not needed for the win.
- **A second try after a loss (surprising; High from the code, not watched).** Enemies killed in a lost round **stay killed**. In the next try only the others are there, and only they have to be beaten. The places of the killed ones stay empty; the others keep their own places and clips. In round 4 the killed Fighters and Archers are there again, stand in the opening and fight, but already count as dead; killed Wizards are gone.

**How the kills are kept.** Every enemy of every set has a mark of its own (sets 0 to 4 are thirty separate marks), so a kill in one round never touches another round.

| Moment | What happens to the marks |
| --- | --- |
| an enemy dies | its mark goes on in the next tick, in the pack in memory. This goes on until the pack is left, so a death by poison, fire or a shot in flight during the loss scene counts too |
| the round ends and 1350 is loaded | the marks are copied from the pack into the party's table of kills, **won or lost alike** |
| any later load of 1371 | the marks are copied back from the table; a marked enemy is not put down (the skeleton Fighters and Archers are, marked) |
| saving | the table is part of the save |
| loading a save | the whole table is replaced by the one in the save. What was killed since is forgotten, also in a pack that is just being left |
| new game | all marks off |

So: lose, save in the district, load, try again: the killed ones are still gone. Lose, load an older save: all six are there again. Nothing in the Coliseum ever takes a mark away.

**All six marked at the start.** This happens after a round in which the last fighter and the last hero fell so close together that the loss counted, or in which the last fighters died during the loss scene. The next try is **won at once and pays as usual**; it is not fought again and does not hang:

| Tick | What happens |
| --- | --- |
| 0 | the opening starts; the watcher finds six dead at its first look |
| about 61 | the winning scene begins over the opening: white fade out |
| about 102 | hero on record 14, camera 6, winning clip, line 48 |
| 216 to 257 | the opening goes on by itself: white fade, camera 5, and its own line takes the place of line 48 if that is still open |
| box closed | messages "won", load of 1350: result line, money, next flag |

In round 4 with six marks the four Fighters and Archers stand there, but there is no fight either.

There is no clock, no way out and no giving up: the doors are shut, the ring wall is on, and nothing in the level takes the hero out except winning or losing. The game menu's own choices (load, quit) work as everywhere.

**Won:**

| Tick | What happens |
| --- | --- |
| 0 to 60 | The hero can still move |
| 60 | Hero held, weapon away, white fade out 41 ticks |
| 101 | All six taken away, also one that stands again. Hero to record 14. White fade in, not waited; camera 6, still; hero's winning clip 182; line 48, waits for the player |
| line closed | Changing heroes allowed again; messages kind 2 = 20, kind 1 = 1 for the district; load of 1350 |

**Lost:**

| Tick | What happens |
| --- | --- |
| 0 | Flag 595 on. Hero held, weapon away, white fade out 41 ticks |
| 41 | Hero to record 14. The fighters **without a kill mark**, in order, to records 17, 18, 19 and so on (they were held at tick 0). A skeleton that stands again but is marked is neither held nor placed; it stays free where it is. White fade in; camera 7, still. Each plays a clip once; the clip belongs to its own place P0 to P5, not to the new record |
| 131 | White fade out 41 ticks |
| 172 | White fade in; camera 6; hero loops clip 190 |
| 352 | Line 53, 52, 51, 50, 49 for rounds 1 to 5, waits for the player |
| line closed | As for won, but kind 1 = -1 |

Clips of the survivors:

| Round | P0 | P1 | P2 | P3 | P4 | P5 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 73 | 71 | 73 | 73 | 73 | 71 |
| 2 | 73 | 73 | 73 | 73 | 14 | 73 |
| 3 | 73 | 23 | 73 | 127 | 73 | 23 |
| 4 | 73 | 73 | 116 | 73 | 115 | 73 |
| 5 | 73 | 22 | 92 | 22 | 92 | 73 |

#### A6.5 A hero falls

| Case | Trial (no routine of its own) | Round |
| --- | --- | --- |
| First hero falls | Ordinary rule: change to the partner; the fallen one can be revived by a potion (SPEC-0055) | The routine changes to the partner with sound and flash, then locks the change. No revival, items are refused. The fighter who struck the last blow steps out of the fight for some seconds (part M, M10) |
| Second hero falls | Game over | He loops clip 34; "lost" is set; no game over |
| Last fighter and last hero fall in the same tick, or the hero one tick later | - | Lost, with all six marked (A6.4) |
| Last fighter dead, last hero falls after that but within the next 60 ticks | - | Still won |
| Partner already dead **before the round starts** (died in the trial and not yet back in play, A2 item 1; nobody asks) | - | **The round cannot be lost.** At 0 health the change to the partner is refused, so "lost" is never set. The hero goes on fighting at 0 health and further hits do nothing. Only winning ends the round |

The last row is High from the code, not watched. It is surely an oversight; a rewrite may treat the fall of the only living hero as the loss, as a choice of its own.

### A7. The result talk and the prizes (pack 1350)

Right after the arrival with value 20. Sevaric speaks without being asked. The next flag is set as soon as the line is chosen, before it is shown; the items and 596 follow at once; then the box opens.

| Highest flag before | Won: line | NP paid by the line | New flags | Lost: line |
| --- | --- | --- | --- | --- |
| none, or 595 | 38 | 500 | 596 | 43 |
| 596 | 37 | 750 | 597 | 42 |
| 597 | 36 | 1,000 | 598 | 41 |
| 598 | 35 | 1,500 | 599 | 40 |
| 599 | 34 | 2,000 | 600 | 39 |

- Every win also gives two of item 147, without the pick-up display. All five wins together: 5,750 NP and ten of item 147.
- The money is part of the dialogue line (SPEC-0021, Dialogue pay-outs), not of the level script. A rewrite that only follows the script pays none.
- A loss sets 595, costs nothing and takes no rank away.
- Pack 1371 also holds lines and routines for prizes. They are never used. Do not pay twice.
- Bremner (25) and the six walkers (26 to 31) change their talk with the ranks: SPEC-0042, module 1350.

### A8. What is kept, what is new

| Situation | 1371 | 1350 |
| --- | --- | --- |
| Hero dies in the trial with the partner alive | the fight goes on | - |
| Game over, or a save loaded, during the trial | back at the saved place; 342 to 344 and the kill marks as in the save, so off; the whole trial again **with all its Minions**. Nothing killed in the failed trial is kept | hostile |
| Round lost, then a new try | the killed fighters stay away, all six marked is won at once (A6.4) | - |
| Later visit by the door, flag 100 on | South door open, north door shut, no squares, no figure, no enemies, no Sevaric. Gates and Torakar's trigger do nothing. Corridors, stands and cellar with pots and chest are open. The dais cannot be reached | friendly |
| Load of a save during a round | cannot be made there; a load empties the board, so no round goes on | as saved |
| Killed Minions of the district | - | stay dead after the hero went into the Coliseum (part C, section C11) |

**A state that cannot arise.** "342 on, 100 off, at the start of the pack" would leave the player shut in: with all three waves won and 345 off, the north door would be shut again and nothing would open it. In the original nobody can leave, save or reload the pack between wave 1 and Torakar. **A rewrite that adds an automatic save, a quick save or a debug warp makes this trap real.** Then show the north door open at the start when 344 is on and 345 is off. The same goes for the marks: if the kills of a wave are kept while its flag is still off, its gate loads six dead Minions, and the wave is won without a fight a few ticks later. Clear the marks of sets 6, 7 and 8 whenever their flag is off.

### A9. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| Wave starts, but the ring is empty and nothing attacks | Waiting Minions are not drawn. They must still be there and test the wake distance every tick (A5.2) |
| Two or three Minions never come, the wave does not end | The far ones wake only by distance: 28 for a hero who stands idle, 60 or 70 for a moving one, 40 while he strikes or is hit (A5.2). A fixed 28 is wrong: the far ones then never wake for a hero who keeps to one side |
| Minions flicker in, or can be hit while they appear | They stay unseen and untouchable until the emerge clip has ended (A5.2) |
| A wave is won at once with nobody in the ring | Kills of an earlier, failed trial were kept. After a game over the marks come from the save (A8) |
| A round is won at once in the next try | Right if all six were already killed in the lost try (A6.4) |
| All three waves appear at once | Sets 6, 7 and 8 are loaded one at a time by their gate |
| Wave starts again and again, or a gate fires on the podium | Boxes have a top at 6.65; first contact only (A3) |
| Second or third gate does nothing | Order is left, right, middle, not left to right. A hero already standing on it must step off and on |
| Hero stuck in a block after the gate scene | The squares are columns that rise and carry him while he is held |
| Fight goes on outside, or enemies run off | Ring wall (object 4) has no picture but is solid; shut both doors at tick 60 of the scene |
| Player walled in after wave 1 or 2 | Ring wall off and south door open after **every** wave |
| Wave never won although everybody is dead, or the thrown Grunts have to be killed | Count characters 0 to 5 only, by the kill mark |
| No way on after wave 3 | The north door opens in the closing scene, and only there |
| Hero steps on the dais and nothing happens | The dais opens after the movie; the solid block must go with the figure; the word must survive the movie. Do not reload the pack after movie 61 |
| 1350 still hostile after the trial | Its set is chosen at load by flag 100, which is set before the movie |
| Round starts as a trial, or the trial as a round | The board value 20 decides, and must be cleared by the district's arrival step |
| Round 1 is never offered | Not a fault if the player left over the dais (A5.5) |
| Round 4 never ends | A skeleton that got up still counts as dead (A6.4) |
| Game over in a round, or frozen hero after the first fall | The ordinary death must not run in a round (A6.5) |
| Heroes come back with half health | Full heal (A2) |
| No money for a win | The dialogue line pays it (A7) |
| The hero is free too early or too late | Trial: free while the screen is still black. Round: free when the second white fade out has ended |

### A10. Order of building

1. The place: floor, ramps, both doors, ring wall, three rising squares that carry the hero.
2. Start routine with the one question of A4.
3. One gate with its scene, then load of a set, wake, the count, the opening of the south door.
4. The other two gates, the closing scene, the north door.
5. Trigger 1, the movie, trigger 0, messages.
6. The district's arrival with value 20, result talk, prizes.
7. Talk with Sevaric, round choice, opening, watcher.
8. The two deaths, the loss scene, kill marks kept between tries.

### A11. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 100 off | Square at the arena door of 1350 | 1371; hero at (0.1, 126.5) facing -z; south door open, north door shut, three squares flush, no enemy |
| 2 | after 1 | Square at the way out | line 2, no load |
| 3 | after 1 | step on the middle, then on the right square | nothing |
| 4 | after 1 | step on the left square | scene; hero on a column at height 9.0; both doors shut; free 257 ticks after the end of his walk, plus or minus 3 |
| 5 | after 4, no input, no Tattered Cloak | look 2 s after the set has loaded (before the first blow lands) | four Minions stand there; Brute (25.8, 0) and Warrior (18.5, 19.3) do not |
| 6 | after 5 | run one step | the other two stand there 77 to 80 ticks later |
| 7 | wave 1 | try to leave the ring at any side | not possible |
| 8 | wave 1 | kill the sixth | 342 on within about 7 ticks; south door swings; ring open; hero never held |
| 9 | 342 on | stand on the left column, then beside it | no gate fires |
| 10 | wave 2 running, hero on the middle square | kill the last | 343 on, no scene; step off and on: wave 3 |
| 11 | wave 3, one thrown Grunt alive | kill the sixth placed Minion | 344 on; closing scene; north door open; the Grunt still attacks |
| 12 | wave 2 | both heroes die | game over; after loading, 342 off, trial from the start |
| 13 | 344 on | walk down to z -122 | 345 and 100 on, fade, movie 61, clear picture, hero where he was, figure gone |
| 14 | before 13 is reached | walk along the wall of the figure's block | trigger 0 is never touched |
| 15 | after 13, 596 off, 40 NP | step on the dais | 1350 friendly; hero at (0, -338); both heroes full; line 38; 540 NP; item 147 up by 2; 596 on |
| 16 | after 15 | ask Sevaric, Yes | question line 20, answer line 25; round 2: three Spearmen and three Archers |
| 17 | after 13 | go out by the arena door | hero at (0, -345); no talk, no prize, 596 off |
| 18 | after 17 | ask Sevaric, Yes | question line 19, answer line 27; round 1: the brigands |
| 19 | 100 on, no round | go into 1371 by the door | ring empty, no squares, north door shut, way out works |
| 20 | round running | use a potion | refused, count unchanged |
| 21 | round, both alive | Tor falls | Roberta takes over, no change back, no game over |
| 22 | after 21 | Roberta falls | loss scene; 595 on; 1350, line for the rank, both heroes full |
| 23 | round 3, two Drackonacks killed, then lost | ask again | round 3 with four enemies; the two places are empty |
| 23a | after 23 lost, save in 1350, load that save | ask again | still only the ones not yet killed |
| 23b | save before the first try of round 3; two killed, lost; load that save | ask again | six enemies |
| 23c | round lost with all six marked | ask again | no fight; line 48 or the opening line, back in 1350 with the prize |
| 23d | wave 1, three Minions killed, both heroes die, save loaded | start wave 1 | all six Minions are there |
| 23e | partner died in wave 3; no potion, no load since | step on the dais | both health bars full, but the change to the partner is refused |
| 23f | after 23e | save in the district, load that save | the change to the partner works |
| 24 | round 4, Wizard raises a Fighter that was down | kill the ones that have not been down yet | won, though the Fighter stands |
| 25 | last fighter dead; 30 ticks later the last hero falls | wait | won |
| 26 | 599 on | win | line 34, 2,000 NP, 600 on; Sevaric then says only line 4 in this visit, line 13 later |
| 27 | after 22, stay in 1350 | leave the radius of 15 and return | no greeting; the talk asks with line 21 |

### A12. Open points

1. **Kept kills after a lost round.** Settled from the code (A6.4, High); not watched in the running game. It looks like an oversight of the makers. Default: reproduce it. A rewrite that wants a clean second try may clear the thirty marks of sets 0 to 4 when a round starts, as a choice of its own.
2. **Blows at a hero on a column.** The table in A5.2 comes from reach limits, not from a fight that was watched. The way to the hero is settled: a column does not stop a Brute or Warrior (A5.2), so each comes as near as on open floor. Nor does a column hide the hero: the sight test uses the walls of the squares in their lowered pose, top 6.09 against a floor of 6.0, so every enemy sees him on it and behind it. Open is only how often a Brute's body shoves the hero off before its blow lands (Medium). Default if unresolved: apply the general contact and push rules and add nothing special.
3. **The walk to the record** at a gate has no time limit. If something blocked the hero it would wait for ever. Nothing on the disc stands there. Default if unresolved: keep the wait without a limit.
4. **What object 8 shows.** That it is Torakar's still figure follows from its place, its size and the moment it goes (Medium). Default if unresolved: show the object as it is on the disc.

## Shared rules to test first when all enemies feel wrong

When one kind feels wrong, its numbers are wrong. When **all** kinds feel wrong, a rule they share is wrong. This section lists those rules, worst first, each with a test that takes a minute and the right number. Test them in this order, with **one Bandit alone** (round 1 row: approach clip number 32 with 8 keys, radius 2.0, turn 1.0 when standing) unless a line names another kind. Do not touch the pages of the kinds before all of this is right.

**Three ways to test, all on the same rules.** Section 1 is the full list of rules with a test for each, for a build that can print. Section 9 is the short form of it: five numbers out of one log. Section 11 is the form without a log: ten things to look at while playing. Sections 2 to 8 hold the rules in full, section 10 what a hit and a death look and sound like.

Units: 60 ticks are one second. Shares of a turn are per tick. Confidence is High unless a line says otherwise; the rules come from the game's own program, the speeds and lengths from the disc. No line was compared with a running game.

### 1. The table

| No. | Shared rule | What the player notices when it is wrong | Test | Right number |
| --- | --- | --- | --- | --- |
| 1 | **Rules and clips step 60 times a second.** A clip with speed byte 2 moves on by 0.25 key per tick, so one key lasts 4 ticks | Everything too fast or too slow by the same factor | Time 10 rounds of the approach clip | 320 ticks for 10 x 8 keys, 5.3 s |
| 2 | **The body moves by the travel of the key now playing, times 0.25, on every tick.** There is no speed value, no easing, no run at a distance | Sliding feet, wrong pace, enemies on ice | Print the step per tick of an approach | Bandit 0.210 on average, 12.6 per second, at 30 away as at 7 away |
| 3 | **A blow freezes the facing.** Only attacks marked "turns" keep aiming; charges aim in the wind-up only | Side steps never help, every blow hits | Step aside 20 ticks after the blow clip began | Facing unchanged to the end of the clip (exceptions: Spearman's jab, the Brute's club, the Grunt's dive and claw; shooters in the throwing clip, most until the shot leaves, but the Minion Wizard's fire lob, seeker and curse bolt to the end of the clip). A wind-up clip before a shot does not turn |
| 4 | **The attack ends with its clip, not with its hit.** Hit or miss, the clip plays on. Then the rest and the wait of that attack are thrown | They never stop attacking, or have no opening | Print the first tick of the blow clip and the tick on which the attack is over | Bandit's swing: 74 ticks. Then a rest of 60 to 180 |
| 5 | **The choice is made 60 times a second.** What holds an enemy back is rest, wait, distance and angle, not the chance | Tame enemies (one roll a second) or a frenzy (no rest) | Chance 50, all else fits: count the ticks until it is taken | 49 in 100 on each tick, two ticks on average |
| 6 | **The flinch can be broken by a counter.** Rolled on every tick of the flinch, without the rest and without asking whether the hero can be hit | Fights feel one-sided: a hit enemy always waits politely to the end | Bandit's slash ready, hit him once, 100 times | Slash begins within 10 ticks in 94 of 100; on average after about 4 |
| 7 | **No new attack is chosen while the hero cannot be hit** (exact test in 4 below). The waits stand still in that time, the rest does not | Hit again and again with no chance; or, with the waits running on, all strike together when he gets up | Let one hit the hero, print all choices | No choice for the 36 ticks of Tor's flinch (43 for Roberta), except counters |
| 8 | **Turning is a share of the rest, and there are three shares while walking** (see 2 below) | They turn like machines, or cling to the hero in every curve | Enemy 20 away walks, hero steps so that the wanted direction is 90 degrees off | In the arena most often 77, 66, 55, 45, 37 degrees left after ticks 1 to 5. Not 67, 48, 34, 24, which is right only when both are in the same triangle of the walk mesh |
| 9 | **One defence roll per swing**, a linked chain of blows counting as one swing (5 below), and an open pause after each defence | They block or dodge everything | Swing 20 times at a Spearman without pause | After a defence no other for 60 to 240 ticks |
| 10 | **Only as many attack as the budget allows** | All at once, or only one | Print the budget | First sword and first armour 0: one. Razor Sword and Royal Armour 30: four of weight 8 |
| 11 | **Clips change with a short blend, but the travel changes at once** | Hard cuts, or soft and late blows | Print clip, blend and step on the change | See 3 below |
| 12 | **One tick of delay** between asking for a clip and its first step | Hits one tick early or late, stops too short | Ask on tick 0, print the way | No step of the new clip on tick 0, a full one on tick 1. On stopping, one more full step. The fixed row speed of a flyer has no delay, neither at the start nor at the stop |
| 13 | **Bodies push apart by the whole overlap at once.** Enemies move out of enemies; between hero and enemy it is the hero who is moved, in his own turn, as a rule | They stand inside each other, or bounce | Put two Bandits 3.0 apart | On the next tick 4.0 apart, moved by the one whose turn is first |
| 14 | **They do not walk round each other.** The look-ahead of SPEC-0029 (2a) counts another character only while it still waits in its hiding state and can be seen. One that has come out, wanders, patrols or lies dead does not count | Strange arcs and detours | Two in a line, the front one stands | The back one walks straight on and is stopped by the push |
| 15 | **Slow and fast statuses act on walking, not on the blow** | A slowed enemy strikes in slow motion | Slow a Bandit | Walk 0.105 per tick on average. A swing that misses still takes 74 ticks |

Rows 3, 4, 6, 7 and 5 are what "the attacks feel different" most often means. Rows 1, 2, 8 and 12 are what "the movement feels different" most often means.

### 2. Turning, exactly

New direction = old x (1 - share) + wanted x share, then brought to length 1. The body steps where it faces, so a turn is an arc.

| What it does | Share |
| --- | --- |
| Stands | the row's value, for instance 1.0 or 0.5. A kind that holds its distance first takes 0.25, then the row's value, both on the same tick |
| Walks, and the goal lies in **the same triangle** of the walk mesh | 0.3 |
| Walks, and the goal lies in **another triangle**: it steers to the point where the way crosses the next edge | 0.1, **twice** on the same tick (first to the point of the last tick, then to the new one), together 0.19 |
| The tick on which it changes triangle, or the goal does | 0.1, once |
| Walks, and the goal lies **outside the mesh** (many run-away, back-off and circle points) | 0.1, once. The new goal is the centre of the triangle whose centre is nearest to the point. The enemy turns toward the point where its way to that triangle crosses the next edge, not toward the centre itself; only when it stands in that triangle does it turn toward the centre, by 0.3 |
| Is off the mesh | 0.1, toward the middle of the nearest triangle |
| Circles | 0.1 while more than 26 degrees off the direction square across its way, then 1.0. It does **not** use the row's value. The point it steers for is 2 units beside it, and the number of turns per tick goes by the triangle of that point, as in walking: **once** when it lies in the enemy's own triangle or outside the mesh, or when a triangle changes; **twice**, together 0.19, when it lies in another triangle |
| Is hit | 1.0 toward the attacker |
| Walk-up of an attack | as walking |
| Charge | the row's value: on every tick of its wind-up clip, or, where it has none, on the first tick only |
| Shots | the row's value (Minion Wizard 0.7, Minion Magician 0.5) in the throwing clip until the shot leaves. The attack counts the shots its row asks for, so where it asks for more than the one that leaves (Minion Wizards 211 fire lob, 213, 214, 215, 216) the turning goes on to the end of the clip. Not in a wind-up clip before it |
| Spearman's jab, Brute's club, Grunt's dive and claw | 1.0 on every tick to the end of the clip; not in the "stopped" clip |
| Run of a charge, other blows | none |

**The edge point is held off the corners.** On the way to another triangle the enemy steers for the place where its way crosses the next edge, but never nearer to the two other sides of its triangle than its radius + 0.25. If the edge is too short for that, it takes the middle of the edge. So near a corner of a triangle the point it steers for lies beside the straight way. This matters for the two gaits that do not run forward:

- **Backing off.** The enemy faces exactly **away from the point it steers for**; it does not look at the hero as such. The shares are those of walking (0.3, twice 0.1, once 0.1), never a snap. In open mesh this looks at the hero. With the edge point held off a corner it looks beside him and backs away slantwise. When the point it retreats to lies outside the mesh, it faces away from the edge point, or from the centre of the nearest triangle, and can even turn its back to the hero (High for the rule, Medium-High for this last case).
- **Circling.** The enemy faces **square across the way to the point it steers for**, which is the hero as long as that point is the one 2 units beside it. While the edge point is held off a corner it looks beside him, and the distance then changes by up to one step per tick. As soon as it stands again, it turns to the hero with the share for standing.

What a player sees in the arena, computed on its mesh of 36 triangles for circles of 60 to 180 ticks with the hero within 12 of the middle (Medium):

| Kind | Circles in which it looks more than 10 degrees off at some time | How far off then: usual, nine tenths below | For how long: half, nine tenths below | Most changes of distance |
| --- | --- | --- | --- | --- |
| Warrior | 46 of 100 | 33, 56 degrees | 12, 26 ticks | outward |
| Thief, Rogue, Spearman | 37 to 39 of 100 | about 61, 100 to 106 degrees | 33 to 36, 59 to 70 ticks | outward |
| Small Drackonack, Werelupe Elite | 15 to 16 of 100 | about 60, 102 to 115 degrees | 23 to 36, 36 to 80 ticks | outward |

All circling ticks together, 5 to 14 in 100 are more than 5 degrees off (Drackonack 1 to 6). Most circles are clean and round, and the distance ends within 0.2 of where it began. In a disturbed one the enemy turns its side to the hero and drifts away from him, for instance a Thief from 10 to 16, until the band is left and it comes again, or the circle ends. One circle in ten ends 2 to 5 farther away. This is right; do not correct the facing toward the hero.

**Why the triangles matter in the arena.** Its ground mesh is 36 long thin triangles. At 26 away enemy and hero share one in about 6 of 100 random places, at 10 in 27, at 6 in 46, at 3 in 66. So the slower turn is the usual one, and the quick one comes only close to the hero. A rewrite with a plain circle as walk mesh and 0.3 everywhere makes all enemies too nimble.

| Angle left after ticks | 1 | 2 | 3 | 4 | 5 | 6 | below 15 after |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 90 degrees, same triangle | 67 | 48 | 34 | 24 | 17 | 12 | 6 |
| 90 degrees, other triangle | 77 | 66 | 55 | 45 | 37 | 31 | 10 |
| 170 degrees, same triangle | 163 | 150 | 132 | 108 | 83 | 61 | 11 |
| 170 degrees, other triangle | 167 | 164 | 160 | 155 | 148 | 141 | 20 |
| 90 degrees, goal outside the mesh, or circling with one turn | 84 | 77 | 71 | 66 | 60 | 55 | walking 19, circling 15 |
| 90 degrees, circling with two turns | 77 | 66 | 55 | 45 | 37 | 31 | 8 |

Circling is over sooner because the rest is taken at once below 26 degrees. In the arena about 3 of 4 circling ticks have the point in the own triangle and turn once, 1 of 4 turn twice (Medium: computed for random places). Away from corners this cannot be seen: a circling enemy already looks at the hero there, and then the turn is at once in both cases.

The direction to the point on the edge is taken as the direction to the goal in this table; near a corner it differs, as said above.

### 3. Clips, exactly

- **Asking for the clip that already runs does nothing.** It does not start again and does not blend again. The one exception is a hit: it starts the flinch from its first key every time.
- **A new clip** starts at key 0 and replaces the old one at once. The old clip stops; it is not played on during the blend. The blend goes from the *picture last shown* to the new clip. Two clips never run side by side.
- **Picture.** With a fade of n ticks, the part taken from the new clip on tick k is w + (1 - w) / n, where w = (k - 1) / n; on tick n it is all. Old picture left with a fade of 8: 88, 67, 44, 24, 11, 3, 1, 0 percent; with 4: 75, 42, 16, 0.
- **Travel is not blended.** The new clip's step counts in full from its first tick, the old one's not at all.
- **Progress starts at the change**, not after the blend. Hit marks, sounds and the end count from there.
- **End.** A clip counts as over when 0.99 of its keys are past. 21 keys, played once: asked for on tick s, over on tick s + 81.
- **A loop** goes on from key 0 with no new blend.
- **A clip that is played once and then kept** holds its last picture, but goes on moving the body by twice the last key's step on every tick (the Rogue's glide backwards). When the last key has no travel, it stands.
- **How far a clip played once carries the body.** Every key but the last counts in full. From the tick on which the last key is reached the clip counts as finished, and each tick gives twice the normal step, at 0.25 key per tick half of the last key's travel. The old clip still gives the step of the tick on which the next clip is asked for. So it depends on who asks:
  - **dodge, flinch, coming out, wind-up:** the next clip is asked for on the same tick on which the clip is over. **Half** of the last key's travel counts, none when the clip has 25 keys or more.
  - **blow, clip after a hit, stopped clip:** the attack ends one tick later. The last key counts **in full**, half of it from 25 keys on.
  - Example, the Grunt's dodge back: 13.62 by the first nine keys, 1.00 in the last, so about 14.1 in all. All slide lengths of parts L and M follow this rule. High.
- **Rate.** Reset to 1.0 at the start of each tick. Then slow (half) or fast (double) is put in; fast only while a walking clip runs, slow also in an attack. Then an attack writes its own rate for wind-up, blow and recovery over it, so slow does not lengthen a blow.

### 4. When the hero can be attacked

The choice of a new attack asks this on every tick. The answer is no when the hero is:

- in his flinch (Tor 36 ticks, Roberta 43), dead, or knocked away and until he is up again;
- held or carried by an enemy, or held by a scene;
- Roberta in her leap and its landing.

Everything else is yes: a hero who runs, jumps, swings, blocks, hangs, is stunned, or staggers after his own swing was blocked.

An attack that already runs is not stopped by this. Its blow can still hit him, and each blow marks him once per hit window, whatever others do. There is no safe time after a hit. The counters (row 6 of the table) do not ask the question at all.

### 5. One enemy, one tick, in order

1. Rate back to 1.0; statuses.
2. Rest down by 1.
3. Roll against a shot on its course. Allowed at any time but in the flinch, in the recovery part of an attack, and while the defence pause runs.
4. Roll against a swing. Allowed outside an attack, and inside one only in its walk-up, wind-up and recovery. **Not** in the blow, after a hit, in the stopped clip, or in any part of a charge.
5. Is the hero out of sight? ("Out of sight", below.)
6. Choice. If the hero can be attacked: all four waits down by 1, also while an attack runs. Then, if no attack runs, it is in its way of moving and the rest is 0: attacks 3, 2, 1, 0; the first that fits is taken.
7. Counter: attacks 0, 1, 2, 3; here the **last** that fits is taken. One roll for it.
8. One step of what it does. A chosen attack begins on this same tick.
9. Defence pause down by 1; turning.
10. The body moves by the step the clip gave on the **last** tick. In the walk-up, wind-up and blow of an attack, and in its clip after a hit, this step is dropped when hero and enemy are nearer than the sum of their radii (not in the stopped clip, the recovery or a charge). Then the border of the mesh, then the push.
11. The clip asked for is started or goes on.

After all enemies: shots, then the order of attack, then the hero. So an enemy sees the hero of the last tick, and on the same tick its hit comes before his.

**The swing roll once more.** It is thrown on the first tick of the swing on which it is allowed. Then never again for this swing, also when it failed or when the enemy was too far away. If the pause ran out in the middle of a swing, the roll comes on that tick. Block passes when the roll of 1 to 100 is **not above** its chance (50 is 50 in 100). Then dodge passes when a second roll is **below** its chance (50 is 49 in 100).

**What one swing is.** From the first tick of the blow (the button is let go) until Tor is out of his blows. Blows that are linked into a chain follow without a gap, so **the whole chain is one swing and gets one roll**. The class is that of the blow running on the tick of the roll:

| Class | Tor's blows |
| --- | --- |
| normal | the first and the second blow of the plain chain, the lunge |
| heavy | the third blow, the two circle blows, the falling blow out of a jump |
| quick | the short blows of the fast chain |
| none, never defended | the held power blow |

A plain chain is therefore judged as *normal*, though its last blow is heavy. The other classes are met when a circle blow comes first, or when the roll is late. The fast chain too begins with the first blow of the plain one, so against Tor the quick chances count only for a late roll. Holding the button before the blow is not yet a swing. Roberta: her swat is quick, the one in the air normal; so against her the quick chances are the usual ones. What each kind rolls: part L, L2.4, part M, M8, and part H, H7.

**When it can roll again.** The enemy must, on a tick on which it may defend, once see the hero not swinging. An enemy that flinches does not look. So a hero who hits it and begins the next chain before its flinch is over meets no new roll: the two chains count as one.

**A block lasts** until the swing is over, and the enemy turns to the hero all the while with its standing share. A stopped blow of the plain chain makes Tor stagger, and that ends the swing: one tick later the enemy is out of its block, with its pause thrown. The clip for a blocked hit is therefore seen only against circle blows and the lunge, which do not make him stagger. High.

**A blow from behind a blocking enemy** does nothing at all: no damage, no spark, no sound, no stagger. "Behind" means that Tor looks nearly the same way as the enemy; how nearly depends on the kind: within 22.5 degrees for Brute, Warrior, Bandit, Thug and Werelupe Elite, within about 7.5 for Minion Wizard 214, within 45 for the Skeleton Fighter, and within 90 for the Dark Ixi Spearman, the Basher and the Bone Thrower. From every other side the blow is stopped. Since most blockers turn to the hero at once, this is met mainly with the slow turners, Brute and Thug. High.

**Striking back after a block.** A counter out of the block (Fighter, Elite) needs the last part of a blow that still runs: from tick 24 of Tor's first blow, 28 of the second, 36 of the third, 20 of a short one, 49 of a circle blow, 32 of the lunge. A stopped blow is cut off before that (only a very late touch of the third or a short blow leaves one single roll). So this counter comes only when the blade did not reach the blocking enemy, or against a circle blow or the lunge. After a stopped blow the enemy makes its **normal choice**, at the earliest on the third tick after the stop and only when its rest is over; Tor still staggers then (36 ticks) and can be hit. High.

**Roberta's rapid shots** (the quick ones that follow a shot) and her full shot with the Water Mote do their damage and turn the enemy to her, but cause **no flinch** and break nothing off. Instead the clip the enemy is playing **starts again from its first key** on every such hit. A blow that is hit in this way before it lands therefore begins again, and with shot upon shot it never lands. High for the rule, not seen in a running game.

**Out of sight.** When a wall comes between the two, the enemy drops what it is doing on that tick and goes, with its approach gait, to the place where it last saw the hero. This also cuts a walk-up, a charge, a blow in the middle, a flinch, a dodge or a block; only an attack that grabs goes on. A blow cut off in this way throws no rest, and the wait thrown at its choice stays. As soon as the line is free again it goes back to its way of moving on that tick. High.

**The shield, seen from the enemy.** There are three cases, and they are easily mixed up:

| Attack | The enemy | The hero |
| --- | --- | --- |
| can be stopped (club, claw, swing, most single blows) | plays its "stopped" clip, or is over two ticks later if it has none | plays his block, reduced damage |
| a charge (not that of Slorgs, the plain Crokabek and the Death Knight, which the shield does stop: SPEC-0071, part G, G4.1) | goes on to the end of its blow clip | plays his block, reduced damage |
| **ignores the guard**: Grunt's dive, Warrior's flurry, Brute's slam, Rogue's three cuts, Elite's three blows | **goes on to its follow-through as after any hit**, free on the same tick as after a hit; never the "stopped" clip | plays his block all the same, but takes the **full** damage |

So the block picture of the hero does not mean that the enemy was stopped. High.

**Shots against the shield.** A shot is not a blow; it has rules of its own (SPEC-0029, Behavior 9; High):

- The shield works when the hero looks at all toward the shot, within 90 degrees, not only within 60.
- A shot stopped by a shield without the right Mote still does damage: a quarter of what is left after shield and armour, at least 1. It brings no status.
- **With a Mote in the shield a straight shot flies back at the shooter**, at the same speed, and does the hero nothing. It hits the shooter with its own damage, and the shooter does not try to dodge it. Which Mote is needed: any Mote for a shot without an element, else a Mote of the **same** element as the shooter, or a Nova or Supernova Mote. Lobs and shots that steer never come back.
- A shot that hits does not push the hero, whatever push its data name. Only blows push.

**The element of an enemy.** Every kind has an element or none. It decides three things (SPEC-0036, Damage; SPEC-0029, Behavior 27; High):

| Element | Mote in the weapon that hurts it more | Status that never takes on it | Motes in the shield that send its straight shots back |
| --- | --- | --- | --- |
| 0, none | Nova, Supernova | - | every Mote |
| 1, fire | Bubble, Water | burning | Fire, Lava |
| 2, earth | Fog, Wind | poison | Leaf, Rock |
| 3, light | Smoke, Shadow | confusion | Light, Sun |
| 4, water | Fire, Lava | stun | Bubble, Water |
| 5, air | Leaf, Rock | slowness | Fog, Wind |
| 6, dark | Light, Sun | curse | Smoke, Shadow |

Nova and Supernova count as the right Mote in every row, in the weapon and in the shield. A swing with a lesser Mote does 1.15 times the damage, with a greater one 1.25 times (Nova and Supernova 1.0). Against the element in the table this is multiplied once more, by 1.5 for a lesser Mote or Nova and by 2.0 for a greater one or Supernova. So the right greater Mote makes 2.5 times the damage, the wrong one 1.25. A rewrite without this makes some enemies feel twice as tough as others are meant to be.

### 6. From one attack to the next

An attack is over on tick t. The rest R and the wait W of that attack are thrown on that tick. The earliest next choice of any attack is on t + the greater of 2 and R; of the same attack also not before t + W. W runs only on ticks on which the hero can be attacked.

- Bandit, R = 60, W = 120, hero stands: any other attack from t + 60, the same from t + 120.
- Thug, R = 0: from t + 2.
- Broken off by a flinch: no rest. The wait thrown at the choice runs on. The first normal choice is 2 ticks after the end of the flinch.
- Refused by the queue: the wait is spent all the same.

### 7. Walls, slopes, falls

- An enemy tests only the border of its walk mesh, blocks and breakable things, never the drawn walls. At the border the part of the step that goes outward is lost, the part along the border stays, so it slides. A step that would end off the mesh in spite of this is taken back whole.
- Touching the border ends a circle or a back-off of a circling kind and forbids both for 120 ticks. A rushing kind goes on pressing against it.
- On a slope of angle a the step along the ground is cos a times the flat one, its flat part cos a squared: at 30 degrees 0.87 and 0.75. The arena floor is flat.
- An enemy does not jump down. Its mesh ends at the ledge.

### 8. The first ticks after waking

Tick 0 is the tick on which the distance test passes. On tick 1 the coming-out clip is asked for (or, with no such clip, the fight begins). When the clip is over, on tick e, it enters the fight: rest, all four waits and pause 0. On e + 1 it takes up its way of moving. **On e + 2 comes the first choice.** Rogue: e = 1, choice 3. Bandit: e = 58, choice 60. A wait or rest given at the start makes all of them late by that much.

### 9. If time is short

Log one Bandit for 600 ticks against a hero who stands still, and check five numbers: 0.210 per tick walking; swing 74 ticks from clip start to the end; facing equal on all those ticks; 60 to 180 ticks from there to the next choice; a slash about 4 ticks after he is hit. If these five are right and all kinds still feel wrong, look at the turn shares (2) and at the budget (row 10). No log? Use section 11.

### 10. What a hit, a step and a death look and sound like

The same for every common enemy. What differs by kind stands in part L, L2.5, and part M, M8. High unless marked.

| Event | Sound | Picture |
| --- | --- | --- |
| Tor's blade lands | cue 14 of the sword's own block, once for each enemy hit. On a **skeleton** cue 22 of block 361 instead. The power blow with a Mote: cue 2 of the Mote's block | spark 222 where the blade touches; the whole enemy reddish (1.5, 0.5, 0.5) for 14 frames |
| Roberta's own swing lands | cue 14 of the wand's block, on skeletons too | the same |
| Roberta's shot lands | quick shot cue 9 of the wand's block, full shot cue 3 of the Mote's block | the end effect of the shot, and the reddish 14 frames |
| The enemy's block stops the blade | no hit cue; with a circle blow or the lunge the cry of its "blocked hit" clip, if it has one (after the other blows that clip is not seen, section 5) | spark 223 where the blade touches, no reddish tint |
| The enemy's blow lands on the hero | the cry of the hurt hero (cue 0 or 1 of his voice, even chance), and a blow cue of the shared block: 170 for Roberta and for Tor without body armour, 187 for Tor in the first body armour, 186 in any better one. The enemy's weapon makes no difference | spark 220 where it touches, the hero reddish for 14 frames |
| An enemy's shot hits the hero | the same cry, and 171 for both heroes | the end effect of the shot, the hero reddish |
| The hero's shield stops the blow | cue 1 of the hero's voice, once | spark 221 |

- **An enemy speaks only through its clips.** A clip change starts its sound, once. A looping clip does not repeat it, and a second hit during the flinch starts the clip again but gives no second cry. There are no idle voices by chance. Only two sounds run on as long as their clip: 32 and 33 of the Drackonacks (backing off, dodging a swing) and the charging sound 8 of Magician 202.
- **There are no footstep sounds of enemies.** Three kinds make the pad or the picture shake with each step instead: Brute and Giant Drackonack shake the camera (strength 1.0 within 10 of it, none from 50 on) and the pad (0.75, none from 30 on); Thug shakes only the pad (0.5, none from 30 on). Distances are from the camera.
- **No enemy has a shadow.** Only the hero throws one. A round dark spot under the enemies is an addition.
- **A hit starts nothing else:** no blood and no freeze of the picture.
- **Statuses.** The effect stands at the body as long as the status lasts: stun 204 with the whole body steadily blue; curse 190 purple, poison 200 green, slowness 203 blue, these three swelling and fading once a second; confusion 201 and fire 202 without a tint. With several at once the picture changes every 240 ticks. The end of a stun shows effect 205. A status the enemy cannot get shows nothing. Medium-High for enemies (the rule is the common one for all characters).
- **Corpses.** The death clip plays once and holds its last picture. The time "body gone after" of the pages begins when 95 in 100 of the clip are over. From 30 ticks later a body on the ground sinks 1 unit in 180 ticks, until it is taken away in one tick; it does not fade. A dead Minion Wizard or Magician does not sink. A Grunt killed in the air falls to the ground (part L, L2.4). Skeleton Fighters and Archers do not sink and are not taken away: they lie, the hero walks through them, and they get up.

### 11. Ten checks to do while playing the rounds

The same rules as in section 1, for the eye instead of a log. The last column says where the rule stands in full; "row" is a row of the table in section 1. High unless the place named says otherwise.

| # | Do this | Right when | Rule |
| --- | --- | --- | --- |
| 1 | Let a lone Bandit walk up | 12.6 units a second (0.210 a tick on average) from the first step, no speeding up, no gliding, feet do not slide | rows 1, 2, 12 |
| 2 | Step aside once a Bandit's swing has begun | he does not turn after the hero; the swing misses | row 3 |
| 3 | Time the Bandit | 74 ticks from the start of a swing to its end, then 1 to 3 s before the next choice | row 4; section 6 |
| 4 | Hit a Bandit once while his slash is ready | in 94 of 100 cases he slashes back within about 10 ticks instead of finishing the flinch | row 6 |
| 5 | Round 1 with the first sword and the first armour | never two that begin an attack at the same time (one that already runs goes on); with better gear several do. In all fights Archers, Bone Throwers, Wizards and Magicians never wait their turn | row 10; part M, M11 |
| 6 | Get hit | nobody starts a new attack during the hero's flinch (Tor 36 ticks, Roberta 43), except a counter of an enemy that was just hit; blows under way still land | row 7; section 4 |
| 7 | Start of round 1 | all wake on the same tick; the Rogue fights about 1 s before the others | section 8; part M, M10 |
| 8 | Hold up the shield | it stops a Bandit's swing, not the Rogue's three cuts, the Elite's three blows, the Grunt's dive, the Warrior's flurry or the Brute's slam, and no charge of the arena | section 5, "The shield, seen from the enemy" |
| 9 | Round 4, stand still in the middle | the skeleton Wizards shoot only at a hero within 25; with any Mote in the shield a skeleton's arrow flies back and kills the Archer | part M, M6; section 5, "Shots against the shield" |
| 10 | Look and listen | no enemy shadow, no footsteps; a struck enemy is reddish for 14 frames; a body lies, sinks and is gone at once, without fading (skeleton Fighters and Archers stay) | section 10 |

If 1 to 4 are right and all kinds still feel wrong, go on as at the end of section 9.

## Part L: the enemies of the three Coliseum waves

### Compare first: one card per kind

Hold these cards against your own enemies before you read on. They take a few minutes. The waves have **five kinds**: Brute, Warrior, Grunt, Wizard, Magician. There is no Archer in any wave; Archers of this family are in part H, H7.2.

**Twelve rules that are most often wrong. They hold for all five cards.**

1. The body moves by the travel of the clip, on every tick, at full speed from the first step to the last. No easing. Only the flyers (Grunt, Wizard, Magician) add a fixed speed of their row.
2. One approach gait at all distances. The slow walk is only for waiting in line.
3. Turning while walking has three shares: **0.3** when the goal lies in the enemy's own triangle of the walk mesh (near the hero), **0.19** when it lies in another triangle (the usual case beyond 6 units), **0.1** when the goal lies outside the mesh (above all a Wizard who backs off).
4. From the first tick of the blow the facing is **frozen** in slam, grab, swing, flurry and charge. **Club, dive and claw** look at the hero anew on every tick, until the clip is over. Shots: see the cards.
5. An attack ends with its **clip**, hit or miss. Then come the rest and the wait. The slam holds the Brute for 229 ticks.
6. The choice is rolled 60 times a second. The pauses come from rest and wait, not from the chance.
7. No new attack is chosen while the hero cannot be hit (in his flinch, thrown, held), nor by an enemy that waits in line. Only the counters ask nothing.
8. A flinch can be broken by a counter, rolled on every tick. **The Wizard does not flinch at all.**
9. A swing is never blocked or dodged by an enemy that is in its own blow or in any part of a charge. A shot can be dodged there too. A linked chain of blows is one swing and gets one roll (L2.4).
10. The shield does **not** stop slam, grab, flurry, dive and the Warrior's charge. It stops club, swing and claw. Through slam, flurry and dive the hero shows his block but takes the **full** damage, and the enemy goes on as after any hit, never in a "stopped" clip.
11. They do **not** walk round each other. They walk straight on, and the bodies push apart.
12. The gear of the hero decides how many attack at once (L7.1): with starting gear one, with middling gear two.

**How to read a card.** "Ticks" of a loop is one round; of a clip played once, the time until it is over. "Moves" is in units per second for a loop, and the whole way for a clip played once; + is forward. "Turns": *walk* is rule 3, for a back-off with the face away from the point it steers for; *circle*, square across its way, is 0.1 per tick beyond 26 degrees (0.19 when the point beside him lies in another triangle), else at once; a number is the share of the remaining angle per tick; *follows* looks at the hero anew on every tick; *no* is frozen. s is the tick on which the clip is asked for. "Tries" gives the attacks in the order of trying: distance, hero within this angle to each side, chance, wait. Clip numbers are the places in the kind's own clip list. All High.

#### Card 1. Brute (rows 170, 173, 174)

Rush, band 9 to 17. Rest [15, 120]. Radius 4. Health 300. **Tries:** roar 0 to 20, 90, 10, no wait; slam 5 to 30, 45, 20, [30, 120]; grab 10 to 20, 15, 25, [600, 900]; club 4 to 20, 22.5, 25, [60, 180].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out, unseen | 24, 77 | 6 | 0 | no | clip over |
| Approach | 20, loop 80 | 8 | +13.54 | walk | nearer than "wants"; in an attack at 10 (grab 12) |
| Back-off | 2, loop 80 | 8 | -6.05 | walk | farther than "wants" |
| Stands | 17, loop 100 | 8 | 0 | 0.2 | band left, or a choice |
| Waits in line | 23, loop 160 | 9 | +1.88 | walk | mark gone |
| Slam | 9, 108; getting up 8, 120 | 8; 9 | 0; +1.54 | no | hits s + 96, free s + 229 |
| Club | 4 at 1.5 times the rate, 78 (after a hit 94) | 6 | +2.4 | **follows** | hits s + 44, free s + 79 (95) |
| Club stopped by the shield | 3, 49 | 6 | 0 | no | clip over |
| Grab | 7, seen 1 or 2 ticks | 6 | 0 | no | decided once, on s + 1 |
| Holds and throws; missed | 6, 136; 25, 77 | 6; 7 | +0.5; +0.6 | no | throws s + 93, free s + 138; free s + 80 |
| Roar | 19, 148 | 8 | 0 | no | free s + 149 |
| Block | 10, one pose held | 6 | 0 | 0.2 | the swing is over; pause [60, 240] |
| Flinch | 12, 25 | 6 | -4.27 | at once, on the hit | clip over, or club 40 of 101 per tick |
| Dies | 11, 240 | 8 | about -4.0 | no | gone at about 237 |

#### Card 2. Warrior (rows 204, 206, 209)

Circle, band 12 to 20. Rest [15, 60]. Radius 1.25. Health 100. **Tries:** flurry 3 to 10, 45, 40, [120, 240]; charge 10 to 17, 15, 50, [180, 300]; swing 3 to 10, 22.5, 60, [30, 60].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out, unseen | 5, 77 | 4 | 0 | no | clip over |
| Approach | 3, loop 24 | 4 | +12.50 | walk | nearer than "wants"; in an attack at 4 |
| Back-off | 4, loop 24 | 4 | -12.50 | walk | farther than "wants" |
| Stands | 2, loop 32 | 4 | 0 | 1.0 | counter [60, 180], band |
| Circles; other side | 36; 36 mirrored, loop 24 | 4 | 12.50 sideways | circle | counter [60, 180], band, wall |
| Waits in line | 37, loop 40 | 4 | +6.01 | walk | mark gone |
| Charge, run | 32, loop 24 | 4 | +12.50 | 1.0 on its first tick only | nearer than 8: blow; or after 8 to 20 |
| Charge, blow (clip asked for on k) | 11, 69 | 4 | +8.22 | no | hits k + 24, free k + 70; the shield does not stop it |
| Swing | 6, 49 | 4 | +3.5 | no | hits s + 28, free s + 50 |
| Swing stopped | 7, 37 | 4 | -8.30 | no | clip over |
| Flurry | 12, 116 | 4 | +5.91 | no | hits s + 16, 47, 77, free s + 117 |
| Dodge: a swing; a shot | 19; 20, 37 | 4 | -7.97; 7.66 sideways | no | clip over, pause 0 |
| Block | 13, loop 60 | 4 | 0 | 1.0 | the swing is over, pause 0 |
| Flinch | 21, 49 | 4 | -6.08 | at once, on the hit | clip over, or flurry 25 of 101 per tick |
| Dies | 17, 104 | 4 | -3.4 | no | clip over |

#### Card 3. Grunt (rows 183, 188)

Rush, flies 2 to 3 above the ground when the hero is on the floor. Band 8 to 15. Rest [15, 60]. Radius 2. Health 50. **Tries:** dive 1 to 20, 15, 40, [180, 360] (188: [120, 240]); claw 0 to 15, 15, 50, [180, 300] (188: [120, 240]).

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out, unseen | 32, 65 | 4 | 0 | no | clip over |
| Approach | 2, loop 40 | 8 | +14.0, all of it from the row | walk | nearer than "wants"; in an attack at 5 |
| Back-off | 3, loop 40 | 8 | **-25.0** | walk | farther than "wants" |
| Hovers | 4, loop 84 | 8 | 0 | 0.8 | band left, or a choice |
| Waits in line | 20, loop 48 | 8 | +14.7 | walk | mark gone |
| Dive | 12, 49 | 4 | +3.12 | **follows** | hits s + 36, free s + 50; the shield does not stop it |
| Claw | 10 at 1.3 times the rate, 35 (after a hit 37) | 4 | +2.88 | **follows** | hits s + 24, free s + 36 (38) |
| Claw stopped | 9, 25 | 4 | -10.6 | no | clip over |
| Dodge back; side | 17; 18, 37 | 6 | -14.1; 11.4 sideways | no | clip over, pause [120, 300] |
| Flinch | 19, 37 | 4 | -15.35 | at once, on the hit | clip over, or dive 5 (188: 10) of 101 per tick |
| Dies | 30, 37 | 7 | -12.3 | no | clip over |

#### Card 4. Wizard (rows 211, 212, 213, 216)

Keeps his distance, floats only 0.14 to 0.23 above the ground. Band 25 to 60, flees below 20. Rest [30, 60]. Radius 1.75. Health 200. **Tries:** 211 fire lob 10 to 60, 90, 75, [300, 480], then call 10 to 60, 90, 50, [180, 300]; 212 orb 0 to 100, 90, 100, [180, 300], then bolt 0 to 100, 7.5, 100, [300, 600]; 213 seeker 0 to 100, 90, 100, [30, 300]; 216 curse bolt 0 to 100, 90, 100, [30, 300]. The spells on friends come before all this (L7.4).

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out, unseen | 13, 116 | 4 | 0 | no | clip over |
| Approach, and flight with the back turned | 1 at 0.5 key per tick, loop 20 | 8 | **+46.8** | walk | nearer than "wants"; flight at 20 to 25 |
| Back-off, face away from the point he steers for (mostly to the hero; L1.1, rule 6) | 2, loop 40 | 10 | -16.8 | walk, nearly always 0.1 | farther than "wants" |
| Hovers | 4, loop 120 | 8 | 0 | 0.775 | band left, or a choice |
| 211 fire lob | 7, 170 | 6 | 0 | 0.7 to the end of the clip | leaves s + 108, free s + 171 |
| 211 call | 10, 81 | 4 | 0 | 0.7 until it leaves | leaves s + 48, free s + 82 |
| 212 orb | 11, 190 | 6 | +3.7 | 0.7 until it leaves | leaves s + 156, free s + 191 |
| 212 bolt | 8, 170 | 6 | +9.1 | 0.7 until it leaves | leaves s + 108, free s + 171 |
| 213 seeker | 12, 71 | 6 | +1.4 | 0.7 to the end of the clip | leaves s + 20, free s + 72 |
| 216 curse bolt | 8, 170 | 6 | +9.1 | 0.7 to the end of the clip | leaves s + 108, free s + 171 |
| Dodge side; back | 19, 61; 18, 57 | 6 | 12.5 sideways; -13.8 | no | clip over, pause [0, 60] |
| Is hit | **none** | - | 0 | at once | free after about 2 ticks; his cast is broken off |
| Dies | 17, 138 | 8 | -14.8, then slides on | no | body stays to about 313 |

#### Card 5. Magician (rows 201, 202)

Keeps his distance, floats as low as the Wizard. Band 15 to 40, flees below 15. Rest [15, 60]. Radius 2.5. Health 80. **Tries:** 202 curse 10 to 60, 90, 50, [60, 180]; both rows bolt 10 to 60, 90, 50, [180, 420]. The speed spell of 201 comes before all this (L7.4).

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out, unseen | 6, 89 | 4 | 0 | no | clip over |
| Approach, and flight with the back turned | 3, loop 40 | 4 | +20.0 | walk | nearer than "wants"; flight at 15 to 35 |
| Back-off, one tick only | 2, loop 48 | 4 | -12.5 | walk | flight |
| Hovers | 5, loop 100 | 4 | 0 | 0.625 | band left, or a choice |
| Bolt | 7, 172 | 4 | +2.8 | 0.5 until it leaves | leaves s + 136, free s + 173 |
| 202 curse: wind-up; throw | 9, 148; 8, 45 | 4 | 0; -1.0 | **no** in the wind-up; 0.5 for the last 4 ticks before it leaves; then no | leaves s + 152, free s + 194 |
| Dodge side; back | 13, 37; 12, 57 | 4 | 8.0 sideways; -11.1 | no | clip over, pause [30, 120] |
| Flinch | 16, 77 | 4 | -16.3 | at once, on the hit | clip over, or bolt 10 of 101 per tick |
| Dies | 201: 24, 98; 202: 25, 53 | 4 | 0 | no | gone at about 101; 58 |

### L0. Scope and how to read this

This part is for a builder whose Coliseum works, but whose enemies "act differently", above all in their attacks and their movement. It covers the 18 enemies of the three waves in pack 1371 (sets 6, 7 and 8) and the four Grunts in reserve. The five rounds of the arena master are part M. Scenes, squares, flags and the end of a wave are in part A.

**Order here:** the cards (above), movement (L1), attacks (L2), "it feels wrong, but nothing is broken" (L3), one page per kind with a column for each row (L4), the decision of one tick (L5), the course of the fights (L6), the group (L7), symptoms (L8), what to print and right values (L9), tests (L10), pointers to other parts (L11), sight and open points (L12). The rules that hold for all enemies of the game are in "Shared rules to test first when all enemies feel wrong"; this part repeats only what the waves need.

**Units and words**

- 60 ticks are one second. Speeds are units per second (u/s) or per tick (u/t). Distance d is horizontal, centre to centre.
- **c** is the tick of the choice. **s** is the tick on which the clip of the blow is asked for. Windows and ends are given as s + n.
- **Chance n**: roll a whole number from 1 to 100, pass when it is **below** n. So chance 50 passes 49 times in 100. The block roll alone is "at or below".
- **[a, b]** is a whole number drawn from a to b, both included.
- **Arc x** means the hero is within x degrees to each side of straight ahead.
- Attack numbers 0 to 3 are places in the enemy's data. They are **tried from the highest to the lowest**.
- Damage is before shield and armour.

**Who stands where.** Facing 0 looks along +z, 90 along +x. All 18 look at the middle.

| Place | x, z | Facing | Wave 1 (set 6) | Wave 2 (set 7) | Wave 3 (set 8) |
| --- | --- | --- | --- | --- | --- |
| P0 | 25.8, 0 | 270 | 0 Brute 173 | 0 Brute 170 | 0 Brute 174 |
| P1 | 18.5, 19.3 | 223 | 1 Warrior 204 | 1 Warrior 209 | 1 Brute 173 |
| P2 | 0, 26.3 | 180 | 2 Warrior 206 | 4 Magician 201 | 4 Wizard 216 |
| P3 | -26.4, 0 | 90 | 3 Warrior 209 | 2 Wizard 212 | 2 Brute 170 |
| P4 | -18.3, -18.7 | 48 | 4 Grunt 188 | 3 Wizard 213 | 3 Wizard 213 |
| P5 | -0.1, -26.5 | 0 | 5 Grunt 183 | 5 Magician 202 | 5 Wizard 211 |

The number before the name is the place in the list. It matters in L7. The four reserve Grunts of wave 3 are row 183. Only Wizard 211 calls them.

**Hero's square:** wave 1 left (-4, 0), feet 3.0 above the floor; wave 2 right (4, 0), 4.4 above; wave 3 middle (0, 0), 6.0 above.

**Confidence.** High for row values, clip lengths, speeds, windows (from the disc) and for the rules (from the code). Medium for L6 and L9: they come from a model of these rules, not from the running game.

### L1. Movement

#### L1.1 Eleven rules that make the feel

1. **The walkers' speed is the travel stored in the clip.** Brutes and Warriors have no speed value. A key lasts 4 ticks, so a quarter of its travel is moved on every tick. The flyers add a fixed speed of the row to the travel of the clip (Grunt 14.0, Wizard 1.8, Magician 2.0 u/s). The Grunt's approach clip has no travel at all: there the row speed does everything.
2. **Nothing speeds up or slows down.** The first step comes one tick after the clip is asked for, at full speed. On stopping, one more full step follows. Then the body stands. **The flyers' fixed speed has no such delay:** it counts from the tick on which the flying clip is asked for, and is gone on the tick on which another clip is asked for. So a Grunt who approaches moves 0.233 on the very first tick and does not glide on after it; only the clip's own travel comes a tick later.
3. **The clip runs at its own fixed rate.** It is never matched to the distance. Clips run at 0.25 key per tick, some Wizard clips at 0.5 (L4.4).
4. **One approach gait per kind.** No walk that becomes a run by distance. The slow walk belongs only to an enemy that waits in line.
5. **Turning is a share, not an angle.** While it walks, the facing takes over a share of the wanted direction per tick. The body goes where it faces, so a turn is an arc and never a slide. The share is
   - **0.3** when the goal lies in the same triangle of the walk mesh as the enemy;
   - **0.1, taken twice in the tick, together 0.19,** when it lies in another triangle. The enemy then steers for the point where its way crosses the next edge. In the ring, with its 36 long thin triangles, this is the usual case: enemy and hero share a triangle in 66 of 100 places at 3 away, 46 at 6, 27 at 10 and 6 at 26;
   - **0.1, once,** on the tick on which either triangle changes, when the enemy is off the mesh, and when the **goal lies outside the mesh**. In that last case the goal becomes the centre of the triangle whose centre is nearest; the enemy turns toward the next edge on its way there, and only inside that triangle toward the centre, by 0.3. A Wizard who backs off does this nearly always, because his goal is 60 away from the hero; the others only near the wall.
   - **Circling** has its own rule: 0.1 while more than 26 degrees off, else at once. The 0.1 is taken twice when the point 2 units beside him lies in another triangle and no triangle changed.
6. **Backing off and side steps look at the hero only because of where they steer.** They are clips of their own.
   - *Backing off* he faces exactly away from the point he steers for, by the shares of rule 5, never at once. In open mesh that is toward the hero. Near a corner of a triangle, where the edge point is held off the other two sides by his radius + 0.25, he looks beside the hero and backs away slantwise. When his point of retreat lies outside the mesh (a Wizard nearly always) he faces away from the edge point, or from the centre of the nearest triangle, and can even turn his back to the hero (Medium-High for this last case, the rule High).
   - *Circling* he faces square across his way. In open mesh that is at the hero; near a corner it is beside him.
   - Only Wizards and Magicians flee with the approach clip and the back turned.
7. **Most blows freeze the facing.** See L2.2 for the few that do not.
8. **Blends are short:** 4 ticks for Warrior and Magician, 6 to 10 for the others. Travel is never blended: the new clip's step counts in full at once.
9. **Nobody walks round another fighter.** They go straight on and are kept apart by the push alone. The game has a look-ahead with obstacles of radius 5, but it counts only a character that still waits in its hiding state and can be seen. The sleepers of the waves cannot be seen, and one that has come out, was called or lies dead never counts.
10. **Bodies push apart at once.** On its own tick an enemy is moved out of another body by the whole overlap. It does not pass through and does not bounce. Not solid: hidden enemies and dead ones. A Warrior stays solid while he charges and pushes a standing hero before him. Another enemy in his way he does not push: he is put back out of it himself and slides round it (part M, M3).
11. **The columns do not stop them.** Brutes and Warriors walk straight through the three stone squares. Only the heroes are stopped. It looks wrong and is right (L11).

What a turn looks like, angle left after ticks 1 to 6:

| Share per tick | From 90 degrees | From 170 degrees | Below 15 degrees after |
| --- | --- | --- | --- |
| 0.1 (goal outside the mesh, or on arrival) | 84, 77, 71, 66, 60, 55 | 169, 167, 166, 164, 162, 160 | 19 / 40 ticks |
| **0.19 (all, walking, goal in another triangle: the usual case)** | 77, 66, 55, 45, 37, 31 | 167, 164, 160, 155, 148, 141 | 10 / 20 |
| 0.2 (Brute standing) | 76, 63, 52, 42, 34, 27 | 167, 162, 157, 149, 140, 129 | 9 / 18 |
| 0.3 (all, walking, goal in the same triangle) | 67, 48, 34, 24, 17, 12 | 163, 150, 132, 108, 83, 61 | 6 / 11 |
| 0.625 (Magician standing) | 31, 12, 4, 2, 1, 0 | 14, 5, 2, 1, 0, 0 | 2 / 1 |
| 0.7 (Wizard casting) | 23, 7, 2, 1, 0, 0 | 7, 2, 1, 0, 0, 0 | 2 / 1 |
| 0.775 (Wizard standing) | 16, 4, 1, 0, 0, 0 | 4, 1, 0, 0, 0, 0 | 2 / 1 |
| 0.8 (Grunt hovering) | 14, 3, 1, 0, 0, 0 | 3, 1, 0, 0, 0, 0 | 1 / 1 |
| 1.0 (Warrior) | 0 | 0 | 1 / 1 |

Rule of the blend: new direction = old x (1 - share) + wanted x share, then brought to length 1.

#### L1.2 Speeds of every gait

| | Brute 170, 173, 174 | Warrior 204, 206, 209 | Grunt 183, 188 | Wizard 211, 212, 213, 216 | Magician 201, 202 |
| --- | --- | --- | --- | --- | --- |
| Way of moving | rush | circle | rush, flies | keep distance, flies | keep distance, flies |
| Approach u/s (u/t) | 13.54 (0.226 mean; 0.147 to 0.257 by key) | 12.50 (0.208) | 14.00 (0.233) | **46.82** (0.780) | 20.01 (0.334) |
| Approach loop, ticks | 80 | 24 | 40 | 20 | 40 |
| Back off u/s | 6.05 | 12.50 | **25.02** | 16.81 | 12.46, one tick only |
| Back-off loop, ticks | 80 | 24 | 40 | 40 | 48 |
| Flee, back turned, u/s | - | - | - | 46.82 | 20.01 |
| Side step u/s | - | 12.50, both sides | - | - | - |
| Waiting-in-line walk u/s | **1.88** | 6.01 | 14.68 | never waits | never waits |
| Turn share, standing | 0.2 | 1.0 | 0.8 | 0.775 | 0.625 |
| Fade of the gaits, ticks | 8 (slow walk 9, stand 8) | 4 | 8 | 8 (back off 10) | 4 |

For comparison: the hero walks at 13.5 and runs at 19.3. So he can outrun Brute, Warrior and Grunt, but not a fleeing caster.

#### L1.3 When each starts and stops moving

"Wants" is a distance drawn when the enemy is created and **again only after a normal choice of attack**: band minimum + band width x [20, 80] / 100.

| Kind | Band | Wants | Below the band | Above the band | Inside |
| --- | --- | --- | --- | --- | --- |
| Brute | 9 to 17 | 10.6 to 15.4 | backs off toward a point 19 from the hero until d > wants | comes until d < wants | stands and turns |
| Warrior | 12 to 20 | 13.6 to 18.4 | backs off toward a point 20 from the hero until d > wants | comes until d < wants | stands or circles |
| Grunt | 8 to 15 | 9.4 to 13.6 | backs off toward a point 17 from the hero until d > wants | comes until d < wants | hovers on the spot |
| Wizard | 25 to 60 | 32 to 53 | backs off below 25; below **20** flees until a drawn distance of 20 to 25 | comes until d < wants | hovers on the spot |
| Magician | 15 to 40 | 20 to 35 | below 15 one tick back, then flees until a drawn distance of 15 to 35 | comes until d < wants | hovers on the spot |

- **Warrior, inside the band.** He stands. A counter of [60, 180] ticks runs. At 0 a roll of 1 to 3 decides: stand on, circle one way, circle the other way. Each roll draws the counter anew. The circle runs at 12.5 u/s. Mostly he faces the hero and keeps his distance. In about 46 of 100 circles he passes near a corner of a mesh triangle: then he looks beside the hero, slowly more, mostly up to about 33 degrees, for about 12 ticks (one time in ten for more than 26), and drifts outward by up to one step per tick, until the corner is behind him or the band is left (Medium, computed on the arena's mesh). Standing again he turns to the hero at once. Touching the wall ends circle and back-off and locks both for 120 ticks.
- **Side steps are one clip, mirrored.** The travel must be mirrored too. If both sides move the same way, this is the fault.
- **A Warrior can hang back for a long time, and this is right.** His charge starts only from 10 to 17, his other blows from 3 to 10. If "wants" was drawn above 17 he stands and circles just outside 17 and cannot attack until the hero moves. "Wants" changes only with a choice, so nothing frees him. It happens to about one draw in four (17 to 18.4 of 13.6 to 18.4, plus the overshoot of one step).
- **Casters stay far away.** The border of the ring's mesh is about 30 from the middle, with bulges to 36 to 38, so a Wizard in his band of 25 to 60 is near the wall, on the other side of the ring.
- **Arrival.** Within 0.25 of a goal point the enemy stops, and turns with a share of 0.1.
- **The wall.** Who runs or backs off into the edge of the ring loses the outward part of the step and slides along the edge.

#### L1.4 Height of the flyers

- Height changes by at most 0.1 per tick (6 u/s), up or down, apart from the clip.
- **Grunt.** Goal = hero's feet + the smaller of 10 and 0.2 x d, never less than 2 above the ground. Against a hero on the floor that is 2.0 to 3.0 at 8 to 15 away. The goal height is set only together with a goal of the way (approach, walk-up, back-off, line); while he hovers or strikes he keeps the last one. He is the only melee enemy who rises to a hero on a square.
- **Wizard and Magician alike.** Goal = the hero's own feet, with nothing added and at most 20 above the ground, and gravity pulls as well. So both sink and bob 0.14 to 0.23 above the ground (0.06 to 0.29 in the first moments). They do not rise to a hero on a square: the 0.1 per tick does not win against the pull. A Wizard or Magician high in the air is wrong.
- No other bobbing is computed. What else is seen is in the clip.

### L2. Attacks

#### L2.1 The steps of one attack

1. **Choice** on tick c (L5). The wait of this attack is thrown now, and "wants" anew.
2. **Walk up.** Melee attack with d above its "starts at": the enemy walks up with the approach gait. **There is no time limit.** A Brute can follow a running hero for minutes with one slam in mind.
3. **Blow.** On the tick after d is small enough the blow clip is asked for: tick s. With nothing to walk, s = c + 1. There is no separate wind-up clip for Brute, Warrior swing and flurry, Grunt and Wizard; the raising of the arm is the first part of the blow clip. Only the Warrior's charge has a run before it, and Magician 202's curse a wind-up of 148 ticks.
4. **Window.** The weapon can hit only in the window. It is a real touch of weapon and body, one hit per window.
5. **End.** The clip plays to its end, hit or miss. Then the **rest** (no new choice) and the wait of this attack are thrown.
6. **Back to moving** on the next tick. A new choice at the earliest when the rest is over.

**In the walk-up, the wind-up, the blow and the after-hit part** (not in the stopped clip, the getting up, or any part of a charge) the enemy drops its own step on any tick on which it is nearer than its radius + 1.175 to the hero (Brute 5.175, Warrior 2.425, Grunt 3.175). So it does not shove him along.

**A hit on the enemy cancels its attack at any moment.** It plays the hurt clip, no rest is thrown, and the wait thrown at the choice runs on. There is no "cannot be stopped" phase, also not for the Brute.

#### L2.2 All attacks in one table

"Starts at": the walk-up ends here. "From": band in which it may be chosen. "Free": tick on which the attack is over.

| Attack | From | Chance, arc | Starts at | Window (ticks after s) | Free | Damage, push | Shield stops it | Turns during the blow | Body moves | Wait after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Brute 3 roar | 0 to 20 | 10, 90 | - | none | 149 | 0 | - | no | 0 | none |
| Brute 2 slam | 5 to 30 | 20, 45 | 10 | 96 to 108 | **229** | 100, push 14 (row 170), 7 (173, 174) | **no** | no | 0; 1.54 forward while getting up | 30 to 120 |
| Brute 1 grab | 10 to 20 | 25, 15 | 12 | one test at 1, d below 12, within 60 | 138; miss 80 | 0; throws at 93 | no | no | about 0.6 forward (the reaching clip is seen for 1 or 2 ticks only) | 600 to 900 |
| Brute 0 club | 4 to 20 | 25, 22.5 | 10 | 40 to 50 | 95 after a hit, 79 after a miss | 25, push 6, status 50 in 101 | yes | **yes, to the end of the clip** | 2.40 forward | 60 to 180 |
| Warrior 2 flurry | 3 to 10 | 40, 45 | 4 | 16 to 27, 44 to 59, 76 to 91 | 117 | 3 x 15, push 3 | **no** | no | 5.91 forward | 120 to 240 |
| Warrior 1 charge | 10 to 17 | 50, 15 | run 8 to 20 long | 24 to 35 after the strike clip | 70 after the strike clip | 7, push 3 | **no** | no; he faces the hero once, on the first tick of the run | run at 12.5 u/s, then 8.22 forward | 180 to 300 |
| Warrior 0 swing | 3 to 10 | 60, 22.5 | 4 | 28 to 39 | 50 | 7, push 1 | yes | no | 3.50 forward | 30 to 60 |
| Grunt 2 dive | 1 to 20 | 40, 15 | 5 | 32 to 43 | 50 | 50 | **no** | **yes, to the end of the clip** | 3.12 forward | 183: 180 to 360; 188: 120 to 240 |
| Grunt 1 claw | 0 to 15 | 50, 15 | 5 | 16 to 27 | 38 after a hit, 36 after a miss | 25 | yes | **yes, to the end of the clip** | 2.88 forward | 183: 180 to 300; 188: 120 to 240 |
| Wizard 211 fire lob | 10 to 60 | 75, 90 | - | leaves at 108 | 171 | patch: 5 and fire every 60 ticks | - | 0.7, to the end | 0 | 300 to 480 |
| Wizard 211 call | 10 to 60 | 50, 90 | - | ball leaves at 48, the Grunt comes where it lands | 82 | - | - | 0.7 until it leaves | 0 | 180 to 300 |
| Wizard 212 orb | 0 to 100 | 100, 90 | - | leaves at 156 | 191 | 1 and poison, slow orb | - | 0.7 until it leaves | 3.69 forward | 180 to 300 |
| Wizard 212 bolt | 0 to 100 | 100, 7.5 | - | leaves at 108 | 171 | 5 | - | 0.7 until it leaves | 9.1 forward | 300 to 600 |
| Wizard 213 seeker | 0 to 100 | 100, 90 | - | leaves at 20 | 72 | 10 | - | 0.7, to the end | 1.42 forward | 30 to 300 |
| Wizard 216 curse bolt | 0 to 100 | 100, 90 | - | leaves at 108 | 171 | 10 and curse | - | 0.7, to the end | 9.1 forward | 30 to 300 |
| Magician bolt | 10 to 60 | 50, 90 | - | leaves at 136 | 173 | 25 | - | 0.5 until it leaves | 2.80 forward | 180 to 420 |
| Magician 202 curse | 10 to 60 | 50, 90 | wind-up 148 | leaves at 152 | 194 | 0 and curse | - | **no** in the wind-up, 0.5 on the 4 ticks before it leaves, then no | about 1 back | 60 to 180 |

**How the turning blows turn.** Club, dive and claw set the facing straight to the hero on every tick from s on, the whole angle at once, before, in and after the window. Only the clip after a stop by the shield does not turn. So walking round a clubbing Brute never gets the hero out of his front; only distance helps (the club reaches 4.4 to 12.9).

So nothing stops Wizards 212, 213 and 216 from shooting anywhere in the ring but their waits, and for the bolt of 212 the narrow arc.

**First real touch on a level hero:** club s + 44 to 45, dive s + 36, claw s + 24 to 25. The slam hits on the first tick of its window, s + 96, from 12.5 behind the Brute to 11.9 ahead. So standing behind a slamming Brute does not help; going more than 12.5 away does. The hero has 1.6 seconds for it.

**Against a hero on a square:** the club, swing and flurry reach only the left square of wave 1 (feet at 3.0). Slam and charge reach all three. The Grunt flies up. The casters shoot.

**The charge.** The direction is taken at the start. Then he runs dead straight. Nearer than 8 to the hero, the strike clip starts on the next tick. If the drawn length is used up first, the attack is over with no blow. The run itself hurts nobody, but he is solid and pushes a hero who stands in his way. Another enemy in the way holds him up or turns him aside (part M, M3). For a body that stands still, with the hero 17 away (free run 44 ticks): touched 1 off centre the run takes 8 ticks more past a Warrior, 15 past a Grunt, 39 past a Brute, and it goes on 1.5, 2.2 and 4.2 beside the old line; 0.1 off centre 35, 51 and 99 ticks more. Over chance places in the ring half of such runs lose no more than 5 to 7 ticks, one in ten 23 to 43. The run does not turn back toward the hero, so after a big body the blow can pass beside him. Dead centre he stands until tick 101 of the run and gives up with no blow. (Computed from the push rule, Medium-High; a Grunt counts only while he flies lower than 3, the Warrior's height.) The hero's shield does not stop the blow: the hero plays his block and takes less damage, the clip goes on to its end.

#### L2.3 What the hit does to the hero

- **Flinch.** It lasts 36 ticks for Tor and 43 for Roberta; the first free tick is the 37th and the 44th. In that time no enemy chooses a new attack and the waits stand still. Attacks that already run go on and can hit him. Further hits do not make it longer. There is no time without damage after a hit, and the picture does not freeze.
- **Flash.** The body is tinted reddish for 14 frames, hero and enemy alike.
- **Push.** Direction away from the enemy, 9 forward to 12 up, brought to length 1, times the push. It **replaces** the hero's speed.

| Push | Way on flat ground | Back in control after |
| --- | --- | --- |
| 1 (swing) | 0.04 | - |
| 3 (charge, flurry) | 0.72 | 90 ticks |
| 6 (club) | 3.39 | 102 |
| 7 (slam of 173, 174) | 4.93 | 110 |
| 14 (slam of 170) | **20.74** | 148 |
| 17 (Brute's throw, 15 forward to 8 up) | - | 162 |

- **Shield.** It works when hero and enemy face each other within 60 degrees (the two facings are compared, not the places) and the attack can be stopped (table above). Against slam, flurry and dive only the hero shows his block: the damage is the full one, and the enemy goes on to its follow-through as after any hit, free at the tick of the table. A stopped hit that still leaves damage pushes all the same. Tor's block lasts 16 ticks and slides him 3.30 back, Roberta's 44.
- **Shots against the shield, and elements** (rules: shared rules, section 5; High). A stopped shot still does a quarter, at least 1, and brings no status. With the right Mote in the shield (or Nova, Supernova) these fly back at the caster: the bolt of Magician 201 (Fog, Wind) and of 202 (Smoke, Shadow), 25 of its 80 health each; the curse of 202 and the curse bolt of Wizard 216 (Smoke, Shadow; the curse does not take on them, the bolt does 10); the orb and the bolt of Wizard 212 (Leaf, Rock). The fire lob and the called Grunt of 211 and the seeker of 213 never come back. The row "Element" on the pages in L4 also names the Mote that hurts each enemy more.
- **Caught by the Brute.** From s + 1 the hero hangs in the Brute's hand: his place and facing come from the hand on every tick of the clip, no gravity, held pose (clip id 143), no control. The shield, a jump or a flinch does not save him from the catch, only being 12 or more away, more than 60 degrees off the Brute's front, touching a wall or a body on that tick, or having something between him and the hand. If the way of the hand brings him against a wall, he is let go at the last free place and the Brute plays the clip of a miss. At s + 93 he is thrown, 0 damage. The pad shakes once, at the catch.
- **The hero raises the shield by himself.** Standing idle with weapon and shield, he does it for 40 ticks when an attacker within 10 in front is before its blow.

#### L2.4 What a hit does to the enemy

| | Brute | Warrior | Grunt | Wizard | Magician |
| --- | --- | --- | --- | --- | --- |
| Hurt clip, ticks | 25 | 49 | 37 | **about 2, no clip** | 77 |
| Slides back | 4.27 | 6.08 | 15.35 | 0 | 16.28 |
| Blocks a swing | 25 in 100 | 60 in 100 | no | no | no |
| Else dodges a quick / normal / heavy swing, in 100 | no | 59 / 39 / 29 | 49 / 9 / 0 | 89 / 89 / 89 | 89 / 24 / 24 |
| Shot coming | blocks, 74 in 100 | dodges, 99 per tick | 9 per tick | 59 per tick | 49 per tick |
| Own blow stopped by a shield | 51 ticks from the block | swing 39 ticks from the block (clip 37), 8.30 back; flurry and charge are never stopped | 27 ticks, 10.6 back | - | - |
| Dodge way | - | side 7.66, back 7.97 in 37 | side 11.39, back 14.13 in 37 | side 12.48 in 61, back 13.82 in 57 | side 8.01 in 37, back 11.06 in 57 |

- **The slide is in the clip.** No push value is added to an enemy. On the hit it snaps to face the attacker, then slides straight back.
- **Every hit starts the hurt clip again from the front.** So fast blows hold a Brute, Warrior, Grunt or Magician in place. A Wizard is not held: he has no hurt clip, so for the two ticks he only begins to blend into the first clip of his set, and then stands or casts again. **Roberta's rapid shots** make no enemy flinch, but start the clip it is playing again from the front (shared rules, section 5).
- **Counter-attacks.** While it is hurt, each tick has a chance of a blow back: Brute club 40, Warrior flurry 25, Grunt dive 5 (183) or 10 (188), Magician bolt 10. Roll 0 to 100, below. This is what makes long chains of blows risky. A Brute answers nearly always at once.
- Also: when the hero's shield stopped his blow and the hero still holds the shield, Warrior swing 25 and Brute roar 75; Grunt claw 25 after a dodge while the hero gets his weapon back.
- **Power attacks** are never blocked and never dodged.
- The swing roll is made **once per swing**, only if the enemy is within 8.0 and in the hero's front 60 degrees. A dodging enemy cannot be hit.
- **A linked chain is one swing.** Tor's three blows in a row get one roll, on the first tick of the first blow, and that blow counts as *normal*. So against a plain chain a Warrior blocks 60 in 100 and dodges 39 in 100 of the rest, a Grunt dodges 9, a Magician 24. Which blow is quick, normal or heavy: shared rules, section 5.
- **Behind a block.** While the swing lasts, the blocking enemy turns to the hero on every tick (Brute 0.2, Warrior 1.0). A blow from behind, that is, with Tor looking the same way as the enemy to within 22.5 degrees, does **nothing at all** (the other kinds: shared rules, section 5). From every other side it is stopped: no damage, Tor staggers 36 ticks and goes 4.5 back, and his chain is over. The block then ends on the next tick. Roberta never staggers.
- **Against a shot** the Brute turns to it with 0.2 per tick and holds the same pose until no shot of the hero is flying any more, also one that has long passed him.
- **When a swing can be defended:** outside an attack, and in its walk-up, wind-up and recovery. Never in the blow, after a hit, in the stopped clip or in any part of a charge. So Wizards and Magicians cannot dodge a swing while they cast, except Magician 202 in the wind-up of the curse. Striking into an enemy's blow always hits.
- **When a shot can be defended:** on every tick on which it is on course, also in the middle of a blow or a charge, which is then broken off. Not in the recovery (the Brute getting up), not while hurt, and not in the pause after a defence.
- **A Grunt who dies in the air falls.** Dead, he loses his flight: he drops with the common gravity while the death clip slides him back, and from 2 to 3 up he lies on the floor after about 11 to 13 ticks. He does not hang in the air and does not sink into the floor; the body is gone with the end of the clip. High for the rule, the ticks are computed.
- **Statuses from the hero's Motes.** A *stunned* enemy stands frozen, does not flinch when hit, takes double damage, and afterwards enters the fight anew with rest and all waits 0. Each hurt from *poison* or *fire* is a hit: the enemy flinches and its attack is broken off. A *confused* enemy walks on, wobbling by a few degrees, to the goal it had when it was struck, stands there, and never turns on its friends; it still chooses attacks at the usual distances (SPEC-0038, Behavior 44). A *slowed* one walks at half pace, its blows keep their pace; a *cursed* one deals half damage. Who is immune, and for how long: SPEC-0029, Behavior 27. Damage by element: SPEC-0036. High.

#### L2.5 Clips, blends, sounds and light

| Kind | Fade of blows, hurt, death | Sounds (tick in the clip) | Light and trails |
| --- | --- | --- | --- |
| Brute | club, grab, hurt 6; slam 8, getting up 9; roar, death 8 | coming out 0; slam 3 at its first tick, getting up 7; hurt 4; death 5; roar 0 at tick 40; **club and grab are silent** | slam ring and shaking ground about tick 95 (0.8 s, strength 2.5, full within 20, none beyond 100); each step of the approach and the back-off shakes the camera (1.0 within 10, none at 50) and the pad; death at 0.97 of the clip: 1651 twice and 1643 with a short shake |
| Warrior | all 4 | swing 3; charge strike 4, the run is silent; flurry 5, one sound for all three blows; blocked and hurt 6; death 7; vanishing 1; coming out 0; dodge 0 (row 204 every dodge, 206 and 209 only a shot dodge to the left) | swing trail weapon 1 over 0 to 0.90; flurry weapon 1 over 0 to 0.30, weapon 2 over 0.30 to 0.60, weapon 1 over 0.70 to 1.00; charge none; death burst at 0.90: 1623 (204), 1628 (206), and 1627 (209) at 0.85 |
| Grunt | blows and hurt 4; death 7 | claw 6; dive 7; dodge 9; hurt 10; death 11; vanishing 3; coming out 2 | no trails; death burst 1623 at 0.90 |
| Wizard | casts 6 (call 4); hurt 6; death 8 | cast 5 (211), 6 (212, 216), 7 (213); dodge 1; death 4 (213: 1); coming out 0 on 212 and 216; **no cry when hurt** | the shot itself, nothing at the hands; death burst at 0.90: 1623 (211), 1625 (212), 1628 (213), and 1627 (216) at 0.25 |
| Magician | all 4 | bolt 10 at the first tick; 202 wind-up 8 as a loop, then 10; hurt 6; death 7; wings 0 | glow at the hand: 201 effect 1620 from 0.10 to 0.80 of the cast, 202 effect 1621 from 0.10 to the end of the clip; death burst 1626 (201) at 0.90, 1627 (202) at 0.85 |

The number is the place in the kind's sound block (Brute 374, Grunt 375, Magician 376, Warrior 377, Wizard 383). Hit sounds, sparks, tint, statuses and corpses are the same for all: shared rules, section 10.

**The blend.** A clip with a fade of n starts from the picture last shown. Share of the old picture left after ticks 1, 2, 3 ...:

| Fade | Old picture left, percent |
| --- | --- |
| 4 | 75, 42, 16, 0 |
| 6 | 83, 58, 32, 13, 4, 0 |
| 8 | 88, 67, 44, 24, 11, 3, 1, 0 |
| 10 | 90, 73, 52, 33, 18, 8, 3, 1, 0, 0 |

Windows, sounds and the end of the clip count from the first tick, not from the end of the blend.

**Lengths of slides.** The numbers of the cards, L2 and L4 follow one rule, given in the shared rules, section 3: a dodge or flinch takes half of the last key's travel with it, a blow or a stopped clip all of it.

### L3. It feels wrong, but nothing is broken

Every number of L4 can be right and the fight still feel strange. These are the causes in the waves, worst first. "Test" is a quick way to be sure. If the enemies of other places feel wrong too, begin with "Shared rules to test first when all enemies feel wrong".

| Cause | How it looks | Right | Test |
| --- | --- | --- | --- |
| **Rules run once per drawn picture**, not 60 times a second | At 30 pictures a second everything takes twice as long; at 120 it is a frenzy. All kinds are off by the same factor | Rules and clips step 60 times a second. Drawing is separate | Slam: from s to the ground hit must take 1.6 seconds by the clock |
| **Clips run at 30 or at 60 keys a second** | Blows come at twice or four times the speed, too fast to answer. Walks look hasty | 15 keys a second (0.25 key per tick); some Wizard clips 30 | Brute walk-up loop: 80 ticks |
| **Speed set by hand** instead of from the clip | Feet slide. The body glides on after the legs have stopped | Body step = travel of the key now playing. Only the flyers add the row speed | Warrior: 5.00 forward per loop of 24 ticks |
| **Speed eased in and out** | Enemies feel heavy, like on ice. They overrun the hero | Full speed on the first step, dead stop after one step more | Step length on ticks 1, 2, 3 is equal (Warrior 0.208) |
| **Turning at a fixed angle per tick** | Small turns jerk, large turns are slow, all look like machines | A share of the rest (L1.1): fast at first, soft at the end | 90 degrees leave 77, 66, 55, 45 when the goal is in another triangle; 67, 48, 34, 24 in the same one |
| **0.3 everywhere**, for instance on a ring with a plain circle as walk mesh | All are too nimble, no curve opens a gap | 0.3 only near the hero, mostly 0.19, 0.1 to goals outside the mesh | Enemy 20 away, goal 90 degrees off: 77 left after one tick, not 67 |
| **Turning during every blow** | Side steps never help. Every blow hits. The hero feels cheated | Slam, grab, swing, flurry and charge are frozen from s on. Club, dive and claw follow to the end of the clip | Step aside at s + 10 of a swing: it must miss |
| **Never turning during a blow** | Club and Grunt miss too often, the fight feels weak | The three named above turn | Walk round a clubbing Brute: he follows to s + 78 |
| **Attacks chosen while the hero flinches** | Hit again and again, no way out | No choice in the 36 (Roberta 43) ticks; the waits stand still | Print all choices after a hit: only counters |
| **Blows of a hit enemy always broken off, never answered** | Hitting fast is always safe | Counters are rolled on every tick of the flinch | Hit a Brute whose club is ready: he answers within 10 ticks nearly always |
| **No blend, or a long one** | Hard cuts: puppets. Or with 15 to 20 ticks: soft, late, blows seem to hit before they are seen | 4 ticks for Warrior and Magician, 6 to 10 for the others | Table in L2.5 |
| **The blow ends with the hit** | The enemy is free too early and strikes again at once | The clip plays to the end: slam free at s + 229, flurry at s + 117 | Print s and the end of each attack |
| **No getting up after the slam** | The Brute feels light and never gives an opening | 120 ticks of getting up. This is the hero's time to strike | From the ground hit to the next step at least 133 ticks |
| **No rest and no wait** | They never stop attacking | Rest after each end: Brute 15 to 120, Wizard 30 to 60, others 15 to 60. Plus the wait of the attack | No choice while the rest is above 0 |
| **Rest thrown after a hurt too** | Beaten enemies are too tame | A cancelled attack throws no rest | Hit a Warrior: he may choose on the tick after his 49 |
| **Hurt clip without its slide** | Blows feel weak, enemies stick to the hero | The slide is in the clip: Grunt 15 back, Warrior 6 | Measure the way over the hurt clip |
| **Hurt clip not started again** by a second hit | Chains of blows do not hold the enemy | Each hit starts it again from the front | Two hits 20 ticks apart: Warrior free 49 after the second |
| **Hit freeze or time without damage added** | Fights feel like another game | Neither exists here | - |
| **Side step not mirrored** | All Warriors circle the same way | Clip and travel mirrored for the other side | Two circles: one each way |
| **Everybody runs to the hero at once** | A clump round the hero | Bands (L1.3), waiting in line (L7), casters far off | Median distance: Warrior about 17, Magician about 30, Wizard about 34 |
| **Walking round each other added** | Arcs and detours, nobody is ever in the way | Straight on, then the push | Two in a line: the back one runs up to the front one |
| **Rules in the wrong order in the tick** | Blows hit one or two ticks early or late, hits at the edge are missed | Enemies in list order: decide, move, then step the clip; then shots; then the order of attack; then the hero | L5 |

### L4. Pages

All values are for the row named at the top of the column.

#### L4.1 Brute

| | 170 (wave 2 no. 0, wave 3 no. 2) | 173 (wave 1 no. 0, wave 3 no. 1) | 174 (wave 3 no. 0) |
| --- | --- | --- | --- |
| Health | 300 | 300 | 300 |
| Radius, height | 4, 7 | 4, 7 | 4, 7 |
| Weight in the attack budget | 12 | 12 | 12 |
| Element, club status (50 in 101) | 2, poison | 5, slow | 6, curse |
| Band; wants | 9 to 17; 10.6 to 15.4 | 9 to 17; 10.6 to 15.4 | 9 to 17; 10.6 to 15.4 |
| Turn standing / walking | 0.2 / 0.19 or 0.3 (L1.1) | the same | the same |
| Comes / backs off / waits, u/s | 13.54 / 6.05 / 1.88 | 13.54 / 6.05 / 1.88 | 13.54 / 6.05 / 1.88 |
| Slam push | **14** | 7 | 7 |
| Block of a swing | roll at or below 25 | roll at or below 25 | roll at or below 25 |
| Dodge | none | none | none |
| Block of a shot | 74 in 100, looks 45 ticks ahead | 74 in 100, 45 | 74 in 100, 45 |
| No new defence after one | 60 to 240 ticks | 60 to 240 | 60 to 240 |
| Rest | 15 to 120 | 15 to 120 | 15 to 120 |
| Waiting square | 30 wide | 30 wide | 30 wide |
| Coming out | 77 ticks | 77 | 77 |
| Hurt | 25 ticks, 4.27 back | 25, 4.27 | 25, 4.27 |
| Death | 240 ticks, about 4.0 back, gone at about 237 | 240, 4.0, 237 | 240, 4.0, 237 |

**Attacks, in the order they are tried.** All waits start at 0. Same for the three rows but for push and status.

1. **Roar (3).** d 0 to 20, chance 10, arc 90. No damage, no wait. Free at s + 149. It is a pause that the hero can use.
2. **Slam (2).** d 5 to 30, chance 20, arc 45. Walks up to 10. Window s + 96 to 108, hits at s + 96, 100 damage. The shield does not stop it. Getting up from s + 109, free at s + 229. Wait 30 to 120.
3. **Grab (1).** d 10 to 20, chance 25, arc 15. Walks up to 12. One test at s + 1. Caught: throw at s + 93, no damage, free at s + 138. Missed: free at s + 80. Wait 600 to 900.
4. **Club (0).** d 4 to 20, chance 25, arc 22.5. Walks up to 10. Clip at 1.5 times the normal rate. Window s + 40 to 50, touch at s + 44, reach 4.4 to 12.9. Follows the hero to the end of the clip. 25 damage, push 6. Free at s + 95 after a hit, s + 79 after a miss, 51 ticks after a block. Wait 60 to 180.

**Counter:** club, 40 per tick while hurt; roar, 75 when the hero's shield stopped his blow and is still held.

**How it feels:** slow to turn, long blows, long pauses. Alone against a hero who stands, he is inside an attack for about 72 percent of the time. The hero wins by striking him while he gets up after a slam, not by going round him while he clubs.

#### L4.2 Warrior

| | 204 (wave 1 no. 1) | 206 (wave 1 no. 2) | 209 (wave 1 no. 3, wave 2 no. 1) |
| --- | --- | --- | --- |
| Health | 100 | 100 | 100 |
| Radius, height | 1.25, 3 | 1.25, 3 | 1.25, 3 |
| Weight in the attack budget | 12 | 12 | 12 |
| Element (no status) | 1 | 3 | 6 |
| Band; wants | 12 to 20; 13.6 to 18.4 | 12 to 20; 13.6 to 18.4 | 12 to 20; 13.6 to 18.4 |
| Turn standing / walking | 1.0 / 0.19 or 0.3 (L1.1) | the same | the same |
| Comes, backs off, circles, u/s | 12.5 each | 12.5 each | 12.5 each |
| Waits in line, u/s | 6.01 | 6.01 | 6.01 |
| Time between circle rolls | 60 to 180 | 60 to 180 | 60 to 180 |
| Block of a swing | roll at or below 60 | roll at or below 60 | roll at or below 60 |
| If not blocked: dodge of a quick / normal / heavy swing | 59 / 39 / 29 in 100 | 59 / 39 / 29 | 59 / 39 / 29 |
| Dodge of a shot | 99 in 100 on every tick, looks 60 ahead | 99, 60 | 99, 60 |
| No new defence after one | 0 | 0 | 0 |
| Rest | 15 to 60 | 15 to 60 | 15 to 60 |
| Waiting square | 10 wide | 10 wide | 10 wide |
| Coming out | 77 ticks | 77 | 77 |
| Hurt | 49 ticks, 6.08 back | 49, 6.08 | 49, 6.08 |
| Death | 104 ticks, about 3.4 back | 104, 3.4 | 104, 3.4 |

**Attacks, in the order they are tried.** The same for the three rows. All waits start at 0.

1. **Flurry (2).** d 3 to 10, chance 40, arc 45. Walks up to 4. Windows s + 16 to 27, 44 to 59, 76 to 91, each 15 damage and push 3. The shield does not stop it. Steps 5.91 forward. Free at s + 117. Wait 120 to 240.
2. **Charge (1).** d 10 to 17, chance 50, arc 15, needs a free way. Faces the hero once, then runs 8 to 20 straight at 12.5 u/s, solid all the way. Nearer than 8: strike clip, window 24 to 35 after it, 7 damage, push 3, 8.22 forward, free 70 after it. The shield does not stop it. Wait 180 to 300.
3. **Swing (0).** d 3 to 10, chance 60, arc 22.5. Walks up to 4. Window s + 28 to 39, 7 damage, push 1, 3.50 forward. Free at s + 50. Wait 30 to 60.

**Counter:** flurry, 25 per tick while hurt; swing, 25 when the hero's shield stopped his blow and is still held.

**How it feels:** a fencer. He keeps 13 to 18 away, circles, dashes in, strikes once, jumps back. Against a hero who stands still he mostly charges. Swing and flurry come when the hero goes to him or stays near after a charge.

#### L4.3 Grunt

| | 183 (wave 1 no. 5; the four called ones of wave 3) | 188 (wave 1 no. 4) |
| --- | --- | --- |
| Health | 50 | 50 |
| Radius, height | 2, 2 | 2, 2 |
| Weight in the attack budget | 8 | 8 |
| Element, status (50 in 101) | 1, fire | 6, curse |
| Band; wants | 8 to 15; 9.4 to 13.6 | 8 to 15; 9.4 to 13.6 |
| Turn hovering / flying | 0.8 / 0.19 or 0.3 (L1.1) | the same |
| Comes / backs off / waits, u/s | 14.0 / 25.0 / 14.7 | 14.0 / 25.0 / 14.7 |
| Dive: wait | 180 to 360 | **120 to 240** |
| Claw: wait | 180 to 300 | **120 to 240** |
| Dodge of a quick / normal / heavy swing | 49 / 9 / 0 in 100 | 49 / 9 / 0 |
| Dodge of a shot | 9 in 100 per tick | 9 |
| No new defence after one | 120 to 300 | 120 to 300 |
| Rest | 15 to 60 | 15 to 60 |
| Waiting square | 25 wide | 25 wide |
| Coming out | 65 ticks (called: a visible arrival of 65) | 65 |
| Hurt | 37 ticks, 15.35 back | 37, 15.35 |
| Death | 37 ticks | 37 |

**Attacks, in the order they are tried.** All waits start at 0.

1. **Dive (2).** d 1 to 20, chance 40, arc 15. Flies up to 5, turning all the way. Window s + 32 to 43, touch at s + 36. 50 damage. The shield does not stop it. Free at s + 50.
2. **Claw (1).** d 0 to 15, chance 50, arc 15. Flies up to 5. Clip at 1.3 times the normal rate. Window s + 16 to 27, touch at s + 24 or 25. 25 damage. Free at s + 38 after a hit, s + 36 after a miss, 27 ticks after a block.

**Counter:** dive while hurt, 5 per tick (183), 10 (188); claw 25 after a dodge while the hero's weapon is still out.

**How it feels:** quick in, quick out. The back-off at 25 u/s is nearly twice his approach. He never hits a hero who keeps running or walks a wide circle.

#### L4.4 Wizard

| | 211 (wave 3 no. 5) | 212 (wave 2 no. 2) | 213 (wave 2 no. 3, wave 3 no. 3) | 216 (wave 3 no. 4) |
| --- | --- | --- | --- | --- |
| Health | 200 | 200 | 200 | 200 |
| Radius, height | 1.75, 6 | 1.75, 6 | 1.75, 6 | 1.75, 6 |
| Weight in the attack budget | 12 | 12 | 12 | 12 |
| Element | 1 | 2 | 3 | 6 |
| Band; wants; flees below | 25 to 60; 32 to 53; 20 | 25 to 60; 32 to 53; 20 | 25 to 60; 32 to 53; 20 | 25 to 60; 32 to 53; 20 |
| Comes and flees / backs off, u/s | 46.8 / 16.8 | 46.8 / 16.8 | 46.8 / 16.8 | 46.8 / 16.8 |
| Turn hovering / casting | 0.775 / 0.7 to the end of the lob; until it leaves in the call | 0.775 / 0.7 until it leaves | 0.775 / 0.7 to the end | 0.775 / 0.7 to the end |
| Turn flying | 0.19 or 0.3; 0.1 backing off | the same | the same | the same |
| Tried first | fire lob: chance 75, d 10 to 60, leaves s + 108, free s + 171, wait 300 to 480 | orb: chance 100, d 0 to 100, leaves s + 156, free s + 191, wait 180 to 300 | seeker: chance 100, one shot, leaves s + 20, free s + 72, wait 30 to 300 | curse bolt: chance 100, leaves s + 108, free s + 171, wait 30 to 300 |
| Its effect | patch of radius 5 for 600 ticks, 5 damage and fire every 60 | speed 0.06 per tick, 1 damage, poison | speed 1 per tick, turns after the hero, lives 200 ticks, 10 damage | speed 2 per tick, 10 damage, curse 30 to 60 seconds |
| Tried second | call a Grunt: chance 50, d 10 to 60, at s + 48, free s + 82, wait 180 to 300 | bolt: arc 7.5, leaves s + 108, free s + 171, speed 3 per tick, 5 damage, wait 300 to 600 | - | - |
| Spell on a friend (L7.4) | - | - | new shape | heals |
| Dodge of any swing / of a shot | 89 / 59 per tick | 89 / 59 | 89 / 59 | 89 / 59 |
| No new defence after one | 0 to 60 | 0 to 60 | 0 to 60 | 0 to 60 |
| Rest | 30 to 60 | 30 to 60 | 30 to 60 | 30 to 60 |
| Coming out | 116 ticks | 116 | 116 | 116 |
| Hurt | about 2 ticks, no clip | about 2 | about 2 | about 2 |
| Death | 138 ticks, body stays to about 313 | 138, 313 | 138, 313 | 138, 313 |

- Approach, flight, side dodge, death and all casts run at 0.5 key per tick. Stand, back off and the dodge to the back run at 0.25.
- After death the body slides back at 6.4 u/s, later 12.8 u/s, until it is gone.
- Called Grunts: at most four, and only while fewer than six fighters are in play, dead bodies counted. So the first call can work only after one of the six has gone.
- **How a called Grunt comes.** On s + 48 a ball flies in an arc to the place where the hero's feet were on that tick, 1.0 per tick over the ground; it hurts nobody. Where it lands, 2 to 3 short of that place, the Grunt stands at once: with the hero 15 away on s + 59, 30 away on s + 73, facing the way the ball flew, mostly toward the hero. He plays his coming-out clip 32 for 65 ticks, **seen and open to blows** (a hit in this time does double damage and starts his fight at once), then fights with rest and all waits 0. He is not one of the hidden sleepers and has no home in the ring.

**How it feels:** a far figure near the wall. He floats just above the sand, casts for almost three seconds, and shoots away backwards like an arrow when the hero comes near.

#### L4.5 Magician

| | 201 (wave 2 no. 4) | 202 (wave 2 no. 5) |
| --- | --- | --- |
| Health | 80 | 80 |
| Radius, height | 2.5, 5 | 2.5, 5 |
| Weight in the attack budget | 12 | 12 |
| Element | 5 | 6 |
| Band; wants; flees below | 15 to 40; 20 to 35; 15 | 15 to 40; 20 to 35; 15 |
| Comes and flees / backs off, u/s | 20.0 / 12.5 | 20.0 / 12.5 |
| Turn hovering / flying | 0.625 / 0.19 or 0.3 | the same |
| Turn casting | 0.5 until the bolt leaves | the same; curse: none for 148 ticks, then 0.5 until it leaves |
| Tried first | bolt | curse: d 10 to 60, chance 50, wind-up 148, leaves s + 152, free s + 194, no damage, wait 60 to 180 |
| Tried second | - | bolt |
| Bolt | d 10 to 60, chance 50, leaves s + 136, free s + 173, 25 damage, speed 3 per tick, wait 180 to 420 | the same: 10 to 60, 50, 136, 173, 25, 3, 180 to 420 |
| Spell on a friend (L7.4) | speed | - |
| Dodge of a quick / normal / heavy swing | 89 / 24 / 24 in 100 | 89 / 24 / 24 |
| Dodge of a shot | 49 per tick, looks 120 ahead | 49, 120 |
| No new defence after one | 30 to 120 | 30 to 120 |
| Rest | 15 to 60 | 15 to 60 |
| Coming out | 89 ticks | 89 |
| Hurt | 77 ticks, 16.28 back | 77, 16.28 |
| Counter while hurt | bolt, 10 per tick | bolt, 10 per tick |
| Death | 98 ticks, gone at about 101 | 53 ticks, gone at about 58 |

**How it feels:** the main damage of wave 2 comes from these two. They hover about 30 away (21 to 38) and just above the sand, like the Wizards. A cast is 2.3 seconds before the bolt leaves; the light at the hands is the warning.

### L5. The decision of one tick

**Start values.** On entering the fight: every wait 0, rest 0, defence hold 0. Entering happens A ticks after the tick on which the distance test passes. A is the coming-out clip and one tick more, because the clip is asked for on the tick after the test: Grunt 66, Brute and Warrior 78, Magician 90, Wizard 117. A + 1 is set-up, A + 2 is the first tick with a choice (shared rules, section 8). The model behind L6 and the samples of L9 leaves this one tick out; its ticks can be 1 too early.

**Order of all in one tick:** every enemy in list order (decide, move with the step of the last clip tick, step the clip), then the shots, then the order of attack (L7.1), then the hero.

**One enemy, in order:**

1. **Asleep?** Compare the distance to the chosen hero with 40 x f. f = 0.7 when he stands, 0.75 slow walk, 1.0 strike, shoot, shield or hurt, 1.5 walk, 1.75 run. Smaller: wake. Then it is hidden and cannot be hit until A.
2. **Spell on a friend** (201, 213, 216 only). Tried on every tick, also in the middle of an own attack, when the rest is 0. It replaces everything else.
3. **Count down:** rest by 1. The waits of all attacks by 1, but only while the hero can be attacked (not hurt, not flying from a push, not held, not dead).
4. **Shot coming?** Block or dodge roll on every tick on which the shot is on its course, also in the middle of a blow or a charge, which it breaks off. Not in the recovery, not while hurt, not in the pause after a defence.
5. **Swing coming?** One roll per swing, hero within 8.0 and the enemy in his front 60 degrees: first block, then dodge. Only outside an attack, or in its walk-up, wind-up or recovery. Never in the blow, after a hit, in the stopped clip or in any part of a charge.
6. **Hero out of sight?** Then it drops what it does, also a walk-up or a blow but not a grab, and the goal is the place where he was last seen (shared rules, section 5). The columns do not hide him (L12).
7. **Choice.** Only when the hero can be attacked, the enemy is in its way of moving (comes, stands, backs off, circles, flees) and the rest is 0. **Not while it waits in line,** searches, defends, is hurt or is still coming out. Go through the attacks from the highest number down. For each: wait 0? d inside the band (edges excluded)? hero inside the arc? free way, where needed? roll below the chance? The first that passes all is taken. If none passes, the same is done again on the next tick.
8. **Counter choice** in the cases of L2.4. The attacks are gone through from 0 to 3 and the last that fits is taken; then one roll. Its wait must be 0 and distance and arc must fit. The rest is not asked for, nor whether the hero can be attacked.
9. **May not attack yet?** If the enemy carries the mark "wait" (L7.1), the choice is lost, its wait is already thrown, and the enemy goes to stand in line.
10. **Act:** next step of the attack, or the moving rules of L1.3.

**Because the choice is rolled 60 times a second**, a chance of 50 means a mean delay of two ticks, not "every second time". What holds the enemies back is rest, wait, band and arc, not the chance. A rewrite that rolls once a second is far too tame.

**They never go back to sleep** by distance. But there are two ways out of the fight, and both end in hiding:

1. **It has killed the hero.** An enemy whose own body blow leaves the hero at 0 health (club, slam, swing, charge, flurry, claw, dive; also a blow that came through the shield) leaves the fight on that tick. Shots never do this, so a Wizard or Magician fights on. All others go on against the partner without a break (L7.5).
2. **It has no way to the hero** for 181 ticks in a row while it comes, stands, backs off or circles, and the last point it walked to is 15 or more from him. It leaves without the pose. In the ring this hardly happens.

| After the killing blow | Brute | Warrior | Grunt |
| --- | --- | --- | --- |
| Victory pose, on the spot | clip 26, 230 ticks | clip 16, 116 | clip 15, 144 |
| Vanishing, seen | clip 29, 93 | clip 18, 77, slides 8.81 back | clip 31, 69 |
| Hidden: comes out again where it is | 77 | 77 | 65 |
| Fights again after about | 400 | 270 | 280 |

In pose and vanishing it does nothing else, is drawn and can be hit: such a hit does **double damage** and puts it back into the fight at once with a flinch. When it is hidden the wake test of step 1 runs on every tick from the place where it stands, not from its home. So with a hero inside the limit it comes out at once; else it walks home unseen, with the slow walk, and still tests. It starts again with rest and all waits 0. Until then it does not count in the order of attack. The change to the partner comes about 64 ticks after the blow, so the partner has some seconds with one enemy less. High for the rules and lengths, not seen in a running game.

### L6. The course of the fights

Tick 0 is the first tick on which the set runs. Numbers are from 24 modelled fights of 3600 ticks for each case; "median (least to most)". The hero does not die in the model. L6.3 is from 24 fights each, too. **All of it is approximate.** The table of L6.2 was computed with a simpler rule for corners and circles than L1.1 gives. A second set of runs with the whole rule changed hits and damage by a tenth or less in most rows, by up to a quarter in some; first hits stayed within a few ticks, except for a running or striking hero in wave 1, where they come later (middle values about 410 and, with budget 0, 830). L6.3 and the sample of wave 1 in L9 are from the second set.

#### L6.1 Who wakes

| Hero does | Wave 1 | Wave 2 | Wave 3 |
| --- | --- | --- | --- |
| Stands on the square | 2, 3, 4, 5 at 0. **0 and 1 sleep** (29.8 and 29.6 away, limit 28) | 0, 1, 4, 5 at 0. **2 and 3 sleep** (30.4 and 29.1) | all at 0 |
| Holds the shield or strikes | all at 0 (limit 40) | all at 0 | all at 0 |
| Walks or runs | all at 0 | all at 0 | all at 0 |

The sleepers wake when the hero is first hit (his state "hurt" lifts the limit to 40), or on his first step. In wave 1 that is tick 145 with good gear.

#### L6.2 Wave as a whole

"At once" is the share of the time in percent with 0 / 1 / 2 / 3 or more melee enemies in an attack. "In line" is the share of their fighting time that melee enemies wait in line. Damage is before armour and shield.

| Wave | Hero | Budget | First hit, tick | Hits per minute | Damage per minute | At once | In line |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | stands on the square | 0 | 144 (133 to 497) | 23 | 580 | 36 / 62 / 2 / 0 | 42 |
| 1 | stands on the square | 18 | 141 (133 to 144) | 26 | 880 | 25 / 46 / 26 / 2 | 11 |
| 1 | stands on the square | 36 | 144 (144 to 144) | 36 | 1170 | 18 / 33 / 28 / 20 | 1 |
| 1 | stands in the middle | 0 | 150 (139 to 398) | 22 | 540 | 36 / 63 / 1 / 0 | 43 |
| 1 | stands in the middle | 18 | 150 (148 to 150) | 24 | 850 | 23 / 47 / 27 / 3 | 12 |
| 1 | stands in the middle | 36 | 150 (148 to 150) | 34 | 1210 | 18 / 36 / 26 / 19 | 1 |
| 1 | walks a circle | 18 | 187 (125 to 938) | 15 | 460 | 21 / 44 / 33 / 2 | 23 |
| 1 | runs | 18 | 250 (130 to 1491) | 10 | 360 | 9 / 24 / 56 / 11 | 38 |
| 1 | strikes all the time | 0 | 639 (167 to 1612) | 4 | 90 | 60 / 39 / 1 / 0 | 33 |
| 1 | strikes all the time | 18 | 159 (159 to 270) | 7 | 160 | 40 / 47 / 12 / 1 | 6 |
| 1 | strikes all the time | 36 | 159 (159 to 460) | 12 | 320 | 34 / 42 / 19 / 6 | 0 |
| 1 | stands, holds the shield | 18 | 141 (133 to 144) | 27 | 840 | 22 / 47 / 24 / 7 | 10 |
| 2 | stands on the square | 0 | 236 (213 to 255) | 38 | 830 | 38 / 61 / 1 / 0 | 20 |
| 2 | stands on the square | 18 | 213 (113 to 218) | 38 | 960 | 22 / 58 / 20 / 0 | 2 |
| 2 | stands on the square | 36 | 184 (113 to 213) | 37 | 960 | 26 / 57 / 18 / 0 | 0 |
| 2 | stands in the middle | 0 | 230 (221 to 255) | 38 | 820 | 31 / 67 / 2 / 0 | 16 |
| 2 | stands in the middle | 18 | 221 (131 to 226) | 39 | 940 | 23 / 55 / 22 / 0 | 3 |
| 2 | stands in the middle | 36 | 196 (196 to 221) | 38 | 960 | 18 / 45 / 37 / 0 | 0 |
| 2 | walks a circle | 18 | 314 (314 to 316) | 31 | 570 | 41 / 46 / 13 / 0 | 13 |
| 2 | runs | 18 | 240 (236 to 255) | 33 | 640 | 25 / 61 / 14 / 0 | 11 |
| 2 | strikes all the time | 0 | 178 (100 to 255) | 25 | 320 | 83 / 17 / 0 / 0 | 7 |
| 2 | strikes all the time | 18 | 163 (100 to 254) | 24 | 340 | 77 / 19 / 3 / 0 | 1 |
| 2 | strikes all the time | 36 | 163 (100 to 254) | 25 | 350 | 76 / 20 / 4 / 0 | 0 |
| 2 | stands, holds the shield | 18 | 213 (113 to 218) | 39 | 950 | 23 / 54 / 23 / 0 | 3 |
| 3 | stands on the square | 0 | 238 (150 to 238) | 26 | 800 | 20 / 80 / 0 / 0 | 55 |
| 3 | stands on the square | 18 | 238 (149 to 238) | 28 | 1080 | 14 / 33 / 54 / 0 | 19 |
| 3 | stands on the square | 36 | 238 (238 to 238) | 32 | 1460 | 15 / 20 / 31 / 34 | 0 |
| 3 | walks a circle | 18 | 236 (236 to 316) | 21 | 650 | 15 / 41 / 44 / 0 | 30 |
| 3 | runs | 18 | 268 (203 to 340) | 24 | 810 | 13 / 38 / 49 / 0 | 31 |
| 3 | strikes all the time | 0 | 240 (108 to 241) | 20 | 300 | 48 / 52 / 0 / 0 | 42 |
| 3 | strikes all the time | 18 | 174 (108 to 240) | 22 | 580 | 26 / 37 / 36 / 0 | 11 |
| 3 | strikes all the time | 36 | 234 (171 to 239) | 22 | 750 | 23 / 27 / 30 / 20 | 0 |
| 3 | stands, holds the shield | 18 | 238 (149 to 238) | 30 | 1090 | 12 / 34 / 53 / 1 | 18 |

In wave 1 a hero who strikes all the time, with the weapon power used in the model, has all six down within the 60 seconds in 62 of 72 fights, mostly after about 43 seconds (27 to 59). In wave 2 he manages it in 15 of 72. Better gear brings more attackers: for a hero who stands, from budget 0 to 36 the damage before armour doubles in wave 1 and grows by four fifths in wave 3; in wave 2, with only two melee enemies, it hardly changes.

**What the player should see**

- **Wave 1, on the square.** For one second nobody is there. At 65 the two Grunts, at 77 the Warriors of the south (P2, the side of the entrance) and the west (P3). The first Grunt starts at once and hits at about 145. The Warrior from the west charges. Then the Brute and the last Warrior come out in the east. The Brute chooses his first attack after 4 to 14 seconds, mostly about 8 (with the best gear always before 6). Usually one or two attack, the others circle or hover.
- **Wave 2, on the square.** Brute and Warrior at 77, Magicians at 89. The Brute walks through the ring and slams at once. The Warrior often only circles. The Wizards appear after the first hit and stay at the wall. The damage comes from the air.
- **Wave 3, on the square.** All six wake at 0. Three Brutes at 77, the Wizards at 116. With middling gear two Brutes come and the third waits. The Wizards' first act is 118 (211, 216); 213 first gives a Brute a new shape.
- **Walking in a circle** takes away about four of ten hits in wave 1, **running** six of ten. Of ten Grunt attacks three hit a circling hero, instead of nine. In waves 2 and 3 moving helps less, 12 to 27 percent fewer hits: seekers go on hitting.

#### L6.3 Each alone against a hero who stands

| Row | First hit, tick | Hits per minute | What it does |
| --- | --- | --- | --- |
| Brute, wave 3 | 250 (248 to 252) | 8 | club 3 to 4, slam 5, roar 3, grab 1 to 2 per minute; 72 percent of the time in an attack |
| Brute, wave 2 (hero 4.4 up) | 232 (232 to 378) | 5 | club 2 to 3, slam 4, roar 2, grab 1 per minute; the first slam throws the hero off the square, and he must walk after him |
| Warrior 206, 209 in wave 1 | 196; 176 | 6; 10 | about 3 charges, 1 to 1.5 flurries, 1 to 2.5 swings a minute, of which the flurries hit three times; often stands outside 17 (L1.3) |
| Warrior 209 in wave 2 (hero 4.4 up) | 184 | 3 | only the charges hit; swing and flurry pass below him |
| Grunt 188 | 144 | 17 to 23 | dive and claw in turn |
| Grunt 183 | 151 | 19 | the same, longer waits |
| Magician 201 | 237 | 8 | bolts |
| Magician 202 | 245 | 6 bolts and 8 curses | curse first |
| Wizard 211 | 315 | 6 | 6 lobs and 9 calls tried a minute |
| Wizard 213 | 164 | 14 | seekers |
| Wizard 216 | 238 | 11 | curse bolts |
| Brute 173 and Warrior 204 in wave 1, Wizards 212 and 213 in wave 2 | never | 0 | alone they sleep for ever while he stands idle: nobody hits him (L6.1) |

Against a hero who walks a circle: Grunt none, Warrior 0 to 1, Brute 4 a minute; Wizard 212 5 bolts and 8 orbs tried, 1 hit; 213 14; 216 3; Magician 201 6, 202 8. Against one who runs: Grunt, Warrior and Brute none (the Brute follows him with one slam in mind); 212 2, 213 13, 216 5, 201 3, 202 12.

**Where the dice decide:** the first choice comes 0 to 20 ticks after the enemy is ready (Grunt 188 75 to 82, Grunt 183 82 to 96), the first hit of wave 1 hardly at all with good gear (133 to 144), but by up to six seconds with starting gear (133 to 497), because then only one may attack.

### L7. The group

#### L7.1 Who may attack

After all enemies have run, once per tick:

1. **Budget.** Tor: 3 x ((weapon - 98) + (armour - 119)). Roberta: 3 x ((weapon - 111) + (dress - 127)). An empty place counts as -1. The numbers are the item numbers.
2. **Order.** The list is sorted a little: an enemy that is free (not in a blow, not blocking, not hurt) changes places with a later one if that one is nearer by more than -5, that is, if its distance is less than the own distance + 5. So the order changes on nearly every tick.
3. **Marks.** Go through the list and add up weights (Grunt 8, all others 12). The first is never marked. Each later one is marked "wait" when the sum of those before it is **above** the budget.

| Gear | Budget | Enemies of weight 12 that may attack | Grunts |
| --- | --- | --- | --- |
| Starting gear | 0 | 1 | 1 |
| Middling, as bought in act 3 | about 18 | 2 | 3 |
| Good | 24 to 27 | 3 | 4 |
| Best bought (Razor Sword 104, armour 125) | 36 | 4 | 5 |
| With the Altadorian Sword 105 | 39 | 4 | 5 |

**Better gear means more attackers at once.** This is the game's hidden difficulty. A rewrite that gives a fixed number, for example "all six" or "one", feels wrong with every gear but one.

Casters count in the sum but never wait. A marked caster shoots all the same, with more scatter.

#### L7.2 Waiting in line

- Only melee enemies wait, and only after a choice (L5, step 9). An enemy without a choice keeps its band.
- It walks with the slow gait to a random point: hero + ([0, R - 1] - R / 2) in x and in z. R is 30 for Brutes, 25 for Grunts, 10 for Warriors. Off the mesh, the point is halved toward the enemy.
- There it plays one short gesture, then stands [600, 800] ticks and faces the hero. A later point uses R = 50.
- It goes back to its band on the tick on which the mark is gone. With middling gear that is often after a few ticks. With starting gear it can be many seconds.

#### L7.3 How six share the ring

- Against a hero who stands (middle value; eight of ten ticks lie between the numbers in brackets): Grunts 11 (8 to 14), Brutes 12 (9 to 19), Warriors 17 (10 to 20), Magicians 30 (21 to 38), Wizards 34 (24 to 50). These rings give the picture of the fight.
- There are no fixed places round the hero, no signals between enemies, no taking of turns but the budget.
- Dead bodies still count as fighters in play for the call of 211. They are no obstacle for the others and do not push.

#### L7.4 Spells on friends

These are tried on every tick when the rest is 0 and the spell's own wait is over, also in the middle of an own attack, which is then broken off. The friend must be near enough and in clear sight; one is drawn at random from at most ten that fit. The caster turns to him with a share of 0.1, stands in its own spell clip, then enters the fight anew with **all waits of its attacks at 0**.

| Row | Spell | Within | Chance per tick | Wait | Works at | Cast | Effect |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 213 | new shape | 200 | 99 | 300 to 600 | 108 | 170 | the friend becomes one of the six variants 0 to 5 of **his own kind**, drawn at random, with the row and the colours of that variant (a Brute stays a Brute, a Grunt can become another Grunt). Health and full health stay |
| 201 | speed | 50 | 24 | 120 to 300 | 4 | 45 | 60 seconds: walk-up and back-off at double rate (Brute 27 u/s). Not blows, not side steps, not flyers |
| 216 | healing | 120 | **none: no roll** | 120 to 300 | 20 | 71 | only when his own health is below full: the friend loses as much health as the caster lacks, and if it lives it is then healed to full. **The caster gets nothing** |

- **216 and the missing roll.** The disc holds a chance value for him, but his spell does not ask for it. Once he is hurt, he casts on the first tick on which rest and wait are over and a friend is near.
- **213 casts this first**, before any seeker. It is never thrown at the hero.
- **Who can be chosen.** Wave 2: Brute 170 and Wizard 212. Wave 3: the three Brutes, Wizard 216 (not by himself) and called Grunts. Never Warrior 209, Wizards 211 and 213, Magicians 201 and 202.
- If the Brute of wave 2 runs at double speed, that is 201's work and right.

#### L7.5 The partner

All enemies look only at the hero who is played now: for waking, distance, order and aim. The partner is not hit and is not counted. After a change they turn to the new hero at once, and the budget is that of his or her gear. Only the enemy whose body blow killed the first hero drops out for some seconds (L5, "They never go back to sleep").

### L8. Symptoms

| What you see | Rule that is wrong | Right | In a log |
| --- | --- | --- | --- |
| They all attack at once | Budget or marks missing | L7.1 | With budget 18, more than two of weight 12 in an attack that began after the marks were set |
| Only one attacks | Budget always 0 (item numbers not read) | L7.1 | Budget 0 with good gear |
| Some never appear in waves 1 and 2 | Mostly right: two sleep until the hero is hit or moves | L6.1 | Hero idle, d above 28, state asleep |
| None appears | Wake test uses the wrong hero state, or the set does not run | Limit 28 / 30 / 40 / 60 / 70 | d and limit on each tick |
| They are there from the start | The hidden start is not kept. **Right** if the hero wears the Tattered Cloak: then hidden enemies are drawn and can be hit | Otherwise hidden and not to be hit until A | Visible before tick 65 |
| They come too fast | Time of coming out left out, or clip rate | 65, 77, 89, 116 ticks | Wake tick and first free tick |
| They stand still | No choice passes: wait never counts down, or arc never met because standing does not turn | L5 steps 3 and 7; turn shares | Waits, angle and d on each tick |
| A Warrior stands or circles for a long time | **Right** when d is above 17 | L1.3 | d between 17 and 20, "wants" above 17 |
| They stand still and look at the hero from afar | Right for a marked enemy; else the mark is never taken away | Marks are set anew on every tick | Marked for minutes with budget 27 |
| They slide | Speed not from the clip; or travel blended | L1.1 rules 1, 2, 8 | Step per tick against the table |
| They turn like machines, or too slowly | Fixed angle | L1.1 table | Angle on ticks 1 to 4 |
| They cling to the hero in every curve | 0.3 everywhere | 0.19 when the goal is in another triangle | 90 degrees off, 20 away: 77 after one tick |
| They walk round each other in arcs | Look-ahead that counts awake fighters | L1.1 rule 9 | Facing of the back one of two in a line |
| A Warrior in a circle, or a caster backing off, looks past the hero and drifts away | **Right** near a corner of a mesh triangle | L1.1 rule 6, L1.3 | Edge point beside the straight way |
| My shield throws a Grunt out of his dive, or ends a slam or flurry | Guard-ignoring blow treated as a stopped one | L2.3 "Shield" | A "stopped" clip after dive, slam or flurry |
| My shield throws a charging Warrior back | Charge treated like a swing | L2.2 | Clip after the touch: the strike clip goes on |
| They run through the columns | **Right** for Brute and Warrior | L1.1 rule 11 | - |
| They run through each other | Push apart missing | Whole overlap in one tick | Distance of two below the sum of their radii |
| They never stop attacking | No rest, or end of the attack too early | L2.2 "Free", L4 "Rest" | Choice less than 15 ticks after an end |
| They attack too seldom | Rolled once a second; or rest thrown at every flinch | L5 | Ticks between "rest 0, d in band" and the choice: mean 2 to 10 |
| Every blow hits | Turning in frozen blows, or reach by distance instead of touch | L2.2 | Facing changes after s in a swing |
| The Brute follows me for ever | **Right**, no time limit | L2.1 | - |
| Casters come close | Band or flight missing | 25 to 60 and 15 to 40 | d of a Wizard below 20 for more than a second |
| Wizards or Magicians hang in the air | Height rule of the Grunt used for them | L1.4 | Height above ground more than 0.3 |
| Grunts do not reach the square | No height goal, or faster falling than 0.1 per tick | L1.4 | Height against 0.2 x d |
| Hits do nothing | Enemy still coming out; or dodging; or blocked; or struck from behind while it blocks | L2.4 | State at the hit |
| They block or dodge in the middle of my chain | A new roll for every blow of the chain | One roll per chain (L2.4) | Two rolls between two ticks on which the hero does not swing |
| A Grunt dies and stays in the air | Flight kept after death | L2.4 | Height 20 ticks after death |
| An enemy poses, fades and comes back | **Right** after it has killed the hero | L5 | Health of the fallen hero 0 on the tick of the blow |
| They do not flinch | Hurt clip not forced; right only for the Wizard | L2.4 | Clip after the hit |
| They cannot answer when I keep striking | Counter-attack missing | L2.4 | Brute: no club within 10 ticks of the first flinch |
| The shield does nothing | Right against slam, grab, flurry and dive: full damage, though the hero shows his block at slam, flurry and dive. A charge goes on, but does less damage. Else the angle | L2.2, L2.3 | Attack number at the hit |
| Everything hits too hard | Marks missing, or a flurry window hits on every tick | One hit per window | More than three hits in a flurry |
| Hero is thrown across the ring | **Right** for the slam of row 170: 20.7 | L2.3 | Push 14 |
| A Brute changes its looks | **Right**: spell of 213 | L7.4 | - |
| My hero changes shape | Spell of 213 aimed at the hero | Only at friends | - |
| A Brute runs twice as fast | **Right**: spell of 201 | L7.4 | - |
| Called Grunts never come | Mostly right: six fighters are in play | L4.4 | Count before the call |
| Wave does not end | Called Grunts counted | Only places 0 to 5 count, about 6 ticks after the last death | Kill marks |

### L9. What to print, and right values

**One line per enemy and tick:** tick; place in the list; row; state (asleep, coming out, band, attack, line, dodge, block, hurt, friend spell, dead); step inside the state; attack number; clip, key, fade left; x, y, z; facing in degrees; d; angle to the hero; "wants"; rest; the waits 0 to 3; mark "wait"; budget. One line for the hero: tick, x, y, z, state, limit of waking.

**What must be equal in every fight** (hero idle on the square, no input):

| Wave | Tick | Must be |
| --- | --- | --- |
| 1 | 0 | 2, 3, 4, 5 wake; d 26.6, 22.4, 23.5, 26.8. 0 and 1 asleep, d 29.8 and 29.6 |
| 1 | 66 / 78 | 4 and 5 in the fight / 2 and 3 in the fight; same d as at 0 |
| 1 | 68 / 80 | first choice possible |
| 1 | first hit + 79 | 0 and 1 in the fight (they wake on the tick after the hit) |
| 2 | 0 | 0, 1, 4, 5 wake; d 21.8, 24.1, 26.6, 26.8. 2 and 3 asleep, d 30.4 and 29.1 |
| 2 | 78 / 90 | 0 and 1 in the fight / 4 and 5 in the fight |
| 3 | 0 | all wake |
| 3 | 78 / 117 | Brutes in the fight / Wizards in the fight |

**Sample, wave 1.** Tor idle on the left square (-4, 0), budget 18. One modelled fight; other dice give other choices. Each cell is state and d.

| Tick | Hero x, z | 0 Brute 173 | 1 Warrior 204 | 2 Warrior 206 | 3 Warrior 209 | 4 Grunt 188 | 5 Grunt 183 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | -4.0, 0.0 | asleep | asleep | coming out | coming out | coming out | coming out |
| 30 | -4.0, 0.0 | asleep | asleep | coming out | coming out | coming out | coming out |
| 60 | -4.0, 0.0 | asleep | asleep | coming out | coming out | coming out | coming out |
| 90 | -4.0, 0.0 | asleep | asleep | comes 24.5 | comes 20.3 | attack 12.4 | attack 15.6 |
| 120 | -4.0, 0.0 | asleep | asleep | comes 18.3 | attack 14.1 | attack 3.8 | attack 4.3 |
| 150 | -3.5, 0.6 | coming out | coming out | circles 17.1 | attack 8.4 | attack 3.2 | attack 3.6 |
| 180 | -3.2, 1.4 | coming out | coming out | circles 16.3 | attack 4.3 | stands 12.3 | backs off 9.0 |
| 210 | -2.6, 1.4 | coming out | coming out | stands 15.9 | attack 1.2 | stands 12.7 | stands 11.6 |
| 240 | -2.6, 1.4 | comes 25.4 | comes 24.5 | stands 15.9 | backs off 3.4 | stands 12.7 | stands 11.6 |
| 270 | -2.6, 1.4 | in line 18.5 | comes 18.4 | attack 15.9 | attack 9.3 | in line 11.7 | stands 11.6 |
| 300 | -2.6, 1.4 | in line 17.7 | stands 17.5 | attack 9.6 | attack 3.4 | in line 14.2 | stands 10.5 |

Events: 77 Grunt 4 chooses dive (d 18.9). 83 Grunt 5 chooses dive (19.3). 108 Warrior 3 charges (16.8). 144 dive of 4 hits. 145 Brute 0 and Warrior 1 wake. 153 dive of 5 hits. 179 charge of 3 hits. 222 0 and 1 are free. 269 Warrior 3 chooses swing (9.3); Grunt 4 chooses, is marked and goes to stand in line. 270 Brute 0 the same (18.6); Warrior 2 charges (15.9). 276 Grunt 5 chooses and is sent into line, free again one tick later.

**Sample, wave 2.** Tor idle on the right square (4, 0), budget 18.

| Tick | Hero x, z | 0 Brute 170 | 1 Warrior 209 | 2 Wizard 212 | 3 Wizard 213 | 4 Magician 201 | 5 Magician 202 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 4.0, 0.0 | coming out | coming out | asleep | asleep | coming out | coming out |
| 30 | 4.0, 0.0 | coming out | coming out | asleep | asleep | coming out | coming out |
| 60 | 4.0, 0.0 | coming out | coming out | asleep | asleep | coming out | coming out |
| 90 | 4.0, 0.0 | attack 19.9 | comes 22.1 | asleep | asleep | stands 26.6 | stands 26.8 |
| 120 | 4.0, 0.0 | attack 8.8 | stands 17.7 | asleep | asleep | friend spell | attack 27.8 |
| 150 | 4.0, 0.0 | attack 8.8 | stands 17.7 | asleep | asleep | attack 27.6 | attack 27.8 |
| 180 | 4.0, 0.0 | attack 8.8 | stands 17.7 | asleep | asleep | attack 27.6 | attack 27.8 |
| 210 | 4.0, 0.0 | attack 8.8 | stands 17.7 | asleep | asleep | attack 27.6 | attack 27.8 |
| 240 | -3.0, 0.0 | attack 15.8 | comes 20.3 | coming out | coming out | attack 27.4 | attack 27.7 |
| 270 | -10.8, 0.0 | attack 23.6 | comes 20.6 | coming out | coming out | attack 28.3 | attack 29.5 |
| 300 | -16.7, 0.0 | attack 29.5 | comes 19.8 | coming out | coming out | friend spell | stands 32.1 |

Events: 79 Brute 0 chooses slam (d 21.8). 91 Magician 5 chooses the curse. 92 Magician 4 casts speed on the Brute, works at 96. 140 Magician 4 chooses the bolt. 214 the slam hits, push 14. 215 Wizards 2 and 3 wake. 222 the hero has left the square through the push. 244 the curse leaves. 271 Magician 4 casts speed again.

### L10. Tests

| No. | Set-up | Do | Expect |
| --- | --- | --- | --- |
| 1 | Wave 1, no input | wait 60 ticks | Nobody visible; four awake |
| 2 | Wave 1, no input, enemies cannot hurt | wait 10 seconds | 0 and 1 never appear |
| 3 | Any Warrior, hero 25 away | print his step | 0.208 on every tick from the first; one step after the stop |
| 4 | Brute standing, hero jumps to 90 degrees beside him | print the angle | 76, 63, 52, 42 |
| 5 | Brute slams, hero 10 in front | step aside after s | Facing does not change; hit at s + 96 if within 12.5 |
| 6 | Same, hero goes 14 away | wait | No hit; Brute free at s + 229 |
| 7 | Warrior swings, hero steps 4 aside at s + 10 | wait | Miss; free at s + 50 |
| 8 | Hit a Grunt once | measure | 15.35 back in 37 ticks |
| 9 | Hit a Wizard once | watch | Flash, no flinch; he may cast 2 ticks later |
| 10 | Wave 1, starting gear | count attackers that began after a mark was set | Never more than one of weight 12 |
| 11 | Same, Razor Sword 104 and armour 125 | count | Up to four |
| 12 | Hold the shield toward a flurry | wait | Three hits of 15 before armour, the hero shows his block; the Warrior plays on, free at s + 117 |
| 12a | Hold the shield toward a charging Warrior | print his clip after the touch | The strike clip goes on, free 70 after it was asked for; no slide back |
| 12b | Brute clubs, hero runs round him inside his reach from s + 10 | print his facing | It points at the hero on every tick to s + 78 |
| 12c | Enemy 20 away walks up; move the hero so that the way is 90 degrees off, in another triangle of the mesh | print the angle left | 84 on the tick of the change, then 71, 60, 50. With 0.3 it would be 84, 62 |
| 12d | Two Grunts in a line, the front one held still | watch the back one | Flies straight on and is stopped by the push; no arc |
| 12e | Magician over flat ground, hero on a square | print his height above the ground | 0.06 to 0.29 |
| 12f | Shield down, hit Tor once | print the choices of all | No normal choice for 36 ticks |
| 12g | Strike a Warrior with the plain chain of three, 100 times, each time from standing | count the rolls | One block roll per chain, 60 of 100 pass; no second one before the hero has stopped |
| 12h | Tor at 1 health is clubbed by a Brute, Roberta alive | watch this Brute | Pose 230 ticks, vanishing 93, unseen 77, then back in the fight; one hit in the pose does double damage |
| 13 | Hero 18 from a Wizard | watch | He turns and flies off at 46.8 u/s until d is 20 to 25 |
| 14 | Wave 2, wait until 213 is out | watch his first spell | Goes to the Brute or Wizard 212, never to the hero |
| 15 | Warrior with "wants" 17.6 | hero stands 20 seconds | No attack, only standing and circling |
| 16 | Wave 3, kill one Brute, wait until the body is gone | watch 211 | The ball leaves 48 ticks into the cast; with the hero 30 away a called Grunt appears 25 ticks later, 3 before him, and fights 65 ticks after that |
| 17 | Kill places 0 to 5, leave a called Grunt alive | wait | The wave ends |

### L11. Pointers to other parts

- **Rules for all enemies** (clips, turning, order of one tick, defence): "Shared rules to test first when all enemies feel wrong".
- **Placing, waking, hidden start, end of a wave:** part A, A5.2 and A5.3.
- **The columns.** Enemies test only the border of the walk mesh and blocks, never wall faces. The three squares have only wall faces, and the mesh has no hole there. So Brutes and Warriors walk through them. High for data and rule, not seen in a running game; part A, A5.2 says the same.
- As a result a Brute can stand inside a column. Nearer than 5.175 he pushes the hero who stands on it sideways, so he can shove him off. Medium.
- **Wizards and Magicians of all rows,** also those not in the waves: part H, H7.5 and H7.6.
- **The other fighters of the ring:** part M, with cards of the same form in M17.

### L12. Sight, and open points

**Sight, settled.** The line of sight goes from a point above the enemy's head to one above the hero's head, both raised by 1.5. It tests wall faces only, and only those of the two map cells (25 wide) in which the two ends lie. The walls of the squares count there in their **lowered** pose, with the top at 6.09 against a floor at 6.0. So a raised column never hides the hero, neither when he stands on it nor behind it. High for the rule and the data.

1. **Sight at the north edge.** The unseen wall round the ring counts for sight. An enemy pushed behind it (beyond z = -29.4, on the side of the north door) loses the hero from sight and goes to the place where he was last seen. How often this happens is not known. Medium. Default if unresolved: let nothing in the ring block sight.
2. **Enemies inside the columns.** Follows from data and rules, but no fight was watched. Default if unresolved: let them pass, as written.
3. **The numbers of L6 and L9.** They leave out statuses on the hero, the new shapes and the scatter of shots; the table of L6.2 also takes the way to a goal outside the mesh as straight. Default if unresolved: use them as a rough measure (a third more or less is no fault), not as a test.

## Part M: the enemies of the arena master's five rounds

### M0. Scope and how to read this

This part is for a builder whose arena works, but whose enemies "feel different" or "move differently". It covers the thirty fighters of the five rounds in pack 1371 (sets 0 to 4). The three waves of the trial are part L. Part L also has the section on general causes ("it feels wrong, but nothing is broken"); read that section first, then come back here. Rules of the round itself (doors, talk, prizes, flags) are in part A, A6.

**In a hurry? Go to M17.** It has one card per kind: which clip in which state, how fast, who moves the body, whether it turns, and when it ends. Put your own enemy next to its card and compare line by line. The rules most often wrong stand at the head of M17.

**Order here:** movement (M1, M2), attacks kind by kind (M3 to M7), defence and flinch (M8), the decision of one tick (M9), rules only the rounds have (M10), the group (M11), courses (M12), symptoms (M13), log and samples (M14), tests (M15), open points (M16), cards (M17).

**Units and words**

- 60 ticks are one second. Speeds are units per second (u/s) or units per tick (u/t).
- **Distance** is horizontal, from centre to centre, unless a line says otherwise.
- **c** is the tick of the choice. **s** is the tick on which the clip of the blow is asked for. **h** is the tick of the hit.
- **Chance n** means: roll a whole number from 1 to 100, pass when it is **below** n. So "50" passes 49 times in 100. For counters the roll is 0 to 100, also "below".
- **[a, b]** is a whole number drawn from a to b, both included.
- **Facing within x degrees** is measured to each side.
- **Own right** and **own left** are the enemy's own.
- Attack numbers 0 to 3 are the places in the enemy's data. They are **tried from the highest to the lowest**.

**Confidence.** High for all row values, clip lengths, speeds and windows (from the disc) and for the rules (from the code). Medium-High for hit ticks at a given distance. **M12 and the samples in M14 are computed**: they come from a model of these rules, not from the running game (Medium). The model treats the blow as a reach by distance with the first touch of the pages, moves the striking hero in a simple way, and leaves out coins, statuses and the raising of skeletons.

### M1. Movement: seven rules that make the feel

1. **An enemy has no speed value.** Every step is the forward travel stored in the clip it plays. A key of these clips lasts 4 ticks, so a quarter of the key's travel is moved on **each** tick. The body moves exactly as the feet do. If the feet slide, the speed was put in by hand.
2. **Nothing speeds up or slows down.** The first step comes one tick after the clip is asked for, at full speed. When the enemy decides to stop, one more full step follows. Then it stands.
3. **There is one approach gait per kind.** No walk that becomes a run by distance. The slow walk (M2, last column) is used only by an enemy that waits in line, and to go home.
4. **Turning is a share, not an angle.** The facing takes over a share of the wanted direction per tick, and the body goes where it faces, so a turn is an arc.
   - **Walking, goal in the same triangle of the walk mesh:** 0.3. A 90 degree turn leaves 67, 48, 34 and 24 degrees after ticks 1 to 4.
   - **Walking, goal in another triangle:** 0.1, taken twice in the tick, together 0.19. It leaves 77, 66, 55 and 45 degrees. The ring's mesh is 36 long thin triangles, so **this is the usual case**: about 94 of 100 places at 26 from the hero, 73 at 10, 54 at 6.
   - **Walking, goal outside the mesh:** 0.1, once; it leaves 84, 77, 71 and 66 degrees (M10, "The ring").
   - **Standing:** the value "turn" of M2. 1.0 is at once, 0.9 leaves a tenth, 0.5 leaves half per tick. The kinds that hold (M2) first take 0.25, then their value, on the same tick.
   - **Circling:** 0.1 when it is more than 26 degrees off, else at once. It does **not** use the value of M2. The 0.1 is taken once in the tick when the point it steers for, 2 units beside it, lies in its own triangle (about 3 of 4 ticks) or outside the mesh, and twice, together 0.19, when it lies in another triangle.

   A 0.3 everywhere makes them too nimble. The section "Shared rules to test first" has the full table.
5. **Backing off and circling look at the hero only because of where they steer.** They are clips of their own, not the approach clip played backwards.
   - *Backing off* an enemy faces exactly away from the point it steers for, by the shares of walking, never at once. In open mesh that is toward the hero. When the way leads near a corner of a triangle, the point on the edge is held off the other two sides by the radius + 0.25; then it looks beside the hero and backs away slantwise. When the point of retreat lies outside the mesh, it faces away from the edge point, or from the centre of the nearest triangle, and can even turn its back to him (Medium-High for this last case, the rule High).
   - *Circling* it faces square across the way to the point it steers for: at the hero in open mesh, beside him near a corner (M2).
   - Only the skeleton Archer and Wizard run away with the approach clip and the back turned.
6. **During a blow the facing is frozen**, except where M3 to M7 say "turns". From s on, a hero who steps aside is missed. This is what makes these fights fair. A **charge** aims only before it runs: never in the run, never in the blow at its end.
7. **Clips are blended for a few ticks only** (4 to 8 for most; M2 and the pages). A fade of n ticks mixes on ticks 1 to n - 1 and shows the new clip alone from tick n. Hit ticks do not wait for the blend. A flinch of the Dark Ixi and the Drackonacks has a fade of 1: no blend, a hard cut.

**Body contact.** An enemy in the approach, wind-up or blow part of an attack drops its own step on any tick on which it is nearer than its radius + 1.175 to the hero (last column but one in M2). So it does not push the hero while it walks up. A **charge** has no such stop: it pushes a standing hero ahead of it. Fighters push each other apart: the one whose turn it is moves out by the whole overlap.

### M2. Movement: all kinds in one table

Fade is in ticks. "Band" is the pair of distances that makes it move; "wants" is the distance at which the movement ends, drawn anew at every choice of an attack: band minimum + (band width) x [20, 80] / 100.

| Kind | Way | Comes out | Approach: clip, keys, fade, speed | Backs off: clip, fade, speed | Stands: clip, fade | Turn | Band | Wants | Radius; step stop | Slow walk |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Bandit | rush | 57 ticks, 6.1 forward | 32, 8, 8, 12.60 | 11, 6, 11.20 | 30, 8 | 1.0 | 3 to 6 | 3.6 to 5.4 | 2.0; 3.175 | 1: 5.63 |
| Thug | rush | 57, 6.1 forward | 32, 8, 8, 12.60 | 11, 6, 11.20 | 30, 8 | 0.5 | 3 to 6 | 3.6 to 5.4 | 2.5; 3.675 | 1: 5.63 |
| Thief | circle | 57, 11.1 forward | 7, 12, 8, 10.95 | 6, 8, 11.58 | 5, 8 | 0.9 | 6 to 16 | 8 to 14 | 2.0; 3.175 | 22: 4.25 |
| Rogue | circle | none, fights at once | 40, 10, 4, 10.90 | 4, 8, see page | 5, 8 | 0.9 | 6 to 20 | 8.8 to 17.2 | 2.0; 3.175 | 1: 6.26 |
| Dark Ixi Spearman | circle | 77, on the spot | 22, 11, 6, **5.67** | 29, 6, 9.56 | 31, 8 | 1.0 | 10 to 20 | 12 to 18 | 2.0; 3.175 | 20: 5.00 |
| Dark Ixi Archer | hold | 77, on the spot | 22, 11, 6, **5.00** | 12, 2, 6.93 | 0, 6 | 1.0 | 10 to 40 | 16 to 34 | 1.5; - | - |
| Giant Drackonack | rush | 85, 0.6 forward | 34, 10, 4, 13.79 | 37, 4, 13.79 | 33, 4 | 0.5 | 5 to 15 | 7 to 13 | 3.5; - | 30: 3.28 |
| Drackonack | circle | 85, 0.6 forward | 21, 12, 4, **26.49** | 32, 4, 7.50 | 0, 4 | 1.0 | 4 to 10 | 5.2 to 8.8 | 1.5; - | 26: 7.50 |
| Skeleton Fighter | rush | **180**, on the spot | 24, 11, 7, 15.01 | 12, 6, **17.45** | 19, 4 (one-shot, last pose held) | 1.0 | 3.5 to 5 | 3.8 to 4.7 | 2.0; 3.175 | 2: 3.11 |
| Skeleton Archer | hold | 180 | 24, 11, 7, 15.01 | turns and runs, 15.01 | 20, 4 (one-shot, last pose held) | 1.0 | **15 to 25**, runs away below 20 | 17 to 23 | 2.0; 3.175 | - |
| Skeleton Wizard | hold | 180 | 24, 11, 7, 15.01 | turns and runs, 15.01 | 25, 8 | 1.0 | **15 to 30**, runs away below 20 | 18 to 27 | 2.0; 3.175 | - |
| Werelupe Elite | circle | 104, on the spot | 0, 11, 8, 7.56 | 11, 8, **23.58** | 24, 6 | 1.0 | 10 to 20 | 12 to 18 | 1.175; 2.35 | 0: 7.56 |
| Werelupe Basher | rush | 104 | 9, 8, 6, **23.58** | 11, 8, 23.58 | 24, 6 | 0.9 | 3.5 to 5 | 3.8 to 4.7 | 1.175; 2.35 | 0: 7.56 |
| Werelupe Bone Thrower | hold | 104 | 9, 8, 6, 23.58 | 11, 8, 23.58 | 24, 6 | 0.9 | 10 to 50 | 18 to 42 | 1.175; 2.35 | - |

For comparison: the hero walks at 13.5 and runs at 19.3. So he can outrun everybody but the Drackonack and the Basher; and an Elite that walks up slowly at 7.56 jumps back three times as fast.

**The three ways, as rules.** d is the distance, "min" and "max" the band.

- **Rush.** Begins standing. Standing: d below min, back off; d above max, approach. Approach ends when d is below "wants". Backing off steers for a point max + 2 from the hero and ends when d is above "wants".
- **Circle.** Begins standing with its counter at 0. When the counter is used up it rolls [1, 3]: 1 stands on, 2 circles to its own right, 3 to its own left. Each roll also draws the counter anew, [60, 180] ticks. When a circle, an approach or a back-off has come to its end by itself, it stands for one tick and rolls on the next. On every tick d above max means approach, and d below min means back off (not while the wall lock runs). Approach ends below "wants"; backing off steers for a point max from the hero and ends above "wants". Touching the wall during a circle or a back-off ends it and sets a wall lock of 120 ticks: no circle, no back-off, and a roll of 2 or 3 means "stands on". After a circle ended by the wall it stands for the **rest** of the running counter before it rolls again.
- **Hold.** Begins standing. d above max: approach until below "wants". d below min: back off until above "wants". It never circles.
- **Hold, skeleton Archer and Wizard.** They also run away. Standing, the tests come in this order: d above max, approach; d below 15, one step backwards; d below 20, run away. The approach too breaks into the run-away as soon as d is below 20. Running away, they turn their back and steer for a point behind them, 2 beyond the largest run-away distance (32 from the hero for the Archer, 42 for the Wizard), until d reaches a distance drawn at each choice (evenly, Archer 20 to 30, Wizard 20 to 40). **So an Archer that "wants" less than 20 (half of the draws) walks up, turns round, runs off, and stands again.** This to and fro is right.

**A circle is not always round.** Away from corners of the mesh the enemy faces the hero and the distance stays the same. Near a corner it turns its side to him within a few ticks, usually by about 60 degrees, and side-steps almost straight outward, for instance a Thief from 10 to 16, a Spearman from 14 to 19, a Drackonack from 5 to 9. Then the band is left and it comes again, or the circle ends and it turns back with its value "turn". This happens in 37 to 39 of 100 circles of Thief, Rogue and Spearman and in 15 to 16 of the Drackonack and the Elite, for about half a second (Medium, computed on the ring's mesh). No attack that asks for a narrow facing is chosen in that time.

**Circling speed:** Thief and Rogue 6.47 to the own left (clip 20), 6.58 to the own right (clip 21); Spearman 5.67 (left 27, right 28); Elite 4.04 (left 12, right 13); **Drackonack 7.50 both ways: clip 27 to the own right, the same clip mirrored to the own left.** All with a fade of 8, Drackonack 4.

**Mirrored clips.** Some actions use one clip for both sides; the table of actions has a mirror mark for one of them. Then the pose is mirrored and the sideways travel changes its sign. Here: the Drackonack's circle to the left, the shot dodge to the left of both Drackonacks (clip 10), and the shot dodge to the **right** of the Werelupes (clip 29). A rewrite that ignores the mark sees them always go the same way.

**Special points**

- **Rogue, backing off.** The clip is not a loop. It moves 6.26 u/s for 44 ticks, then its last pose stays on and the body **glides** back at twice the last step, 12.5 u/s and 3.1 to the side, until it is far enough. It looks odd and is right.
- **Fighter, skeleton Archer, Thief, Rogue: standing** plays its clip once (124, 140, 89 and 89 ticks) and holds its last picture. It does not breathe in a loop.
- **Thug** turns to the hero by half the rest per tick. It is the slowest to turn, with the Giant.
- **Skeleton run-away.** The body makes a loop towards the hero and round. Until it faces away it takes about 10 ticks when the point it runs to is in its own triangle, about 20 when it is in another, and about 30 when it lies outside the mesh. With the hero near the middle that last case is every run of the Wizard, whose point is 42 away, and half of the Archer's. Then it does not run straight away from the hero but to the centre of a triangle at the edge (M10). If the drawn distance lies beyond that centre, it stops there, stands, and turns to the hero by 0.1 per tick; it can still shoot. (High for the rule, Medium for the counts, which are computed.)

### M3. Attacks: how to read the pages

**Steps of one attack.** Choice on tick c. If the hero is farther than "starts at", it walks up with the approach gait until he is not. Then, on the next tick, the wind-up clip if it has one, then the blow clip (s). When nothing has to be walked and there is no wind-up, s = c + 1. The blow counts while the hit marks of the clip are on ("window", in ticks after s) and the weapon touches the hero. One hit per window. The clip goes on to its end after a hit; it is not cut. "Free at" is the tick on which the attack is over.

**After the end** two dice are thrown: the **rest** (no new choice while it runs) and the wait of that attack (its "cooldown", which was also thrown at the choice). On the next tick it goes back to its way of moving, on the tick after that it may choose again.

**All waits start at 0** when it enters the fight. So the first choice comes at once.

**Play rate.** All clips play at 1.0 but those with a rate in the pages. The rate holds until the blow has touched (or the shot has left); from the next tick on the clip goes on at 1.0. The first tick of a blow clip plays at 1.0 (skeleton Archer 0.9). The clips of the ways of moving always play at 1.0.

**Charge, tick by tick**

1. With no wind-up clip the run clip is asked for **on the choice tick c itself**, and on this tick it turns to the hero by its value "turn". The first step comes at c + 1. (Elite and Basher: wind-up clip at c, turning on each of its 37 ticks; run clip at c + 37.)
2. The Giant's turn is 0.5, so it takes off only half of what is left of the angle. It may run a few degrees beside the hero.
3. Then it runs dead straight: no steering, no blade, no step stop. The body is solid and pushes the hero. **Another enemy in the way is not pushed:** the runner itself is put back out of it on every tick. Hit off centre it slides round that body and runs on beside its old line; hit dead centre it is held, and gives up once more than 100 ticks have passed since the run began. (High for the rule; the sliding is worked out from it.) Whether a body stands in the way is not asked at the choice, only whether the mesh gives a way.
4. On every tick of the run, first: is the hero at "strikes at" or nearer? Then one more step follows, and on the **next** tick the blow clip is asked for. That tick is **k**. Second: is the drawn length used up? Then the attack is over on the next tick, with no blow.
5. The blow clip plays at rate 1.0, does not turn, and can touch once.

**Shield.** Works when hero and enemy face each other within 60 degrees (the two facings are compared, not the places).

- A blocked blow of a **standing attack** plays the enemy's "stopped" clip from h + 1, and the attack is over when that clip is through. If the kind has no such clip, it is over two ticks after the block.
- A blocked blow of a **charge does not stop the enemy**. It takes no notice of the shield: the blow clip plays to its end and the attack is over at the usual tick. The hero plays his own block, and the damage is reduced as always. So steal run, lunge, both runs of the Drackonacks and the charge of Elite and Basher never show a "stopped" clip, though their data name one. A Drackonack thrown 22 back by a shield is a mistake.
- **The Rogue's three cuts and the Elite's three blows ignore the guard.** When one lands on a raised shield, the hero plays his block reaction but takes the **full** damage, and the enemy goes on as after any hit: next cut or blow, clip to its end, free at the usual tick. It never plays a "stopped" clip and the attack is not over early.
- Damage in the pages is before shield and armour.

**Shots, shield and elements.** The rules are in the shared rules, section 5. For the rounds they mean (elements and shots from the disc, High):

| Kinds | Element | Right Motes in the weapon | Its shot against a shield with a Mote |
| --- | --- | --- | --- |
| Bandit, Thug, Rogue | none | Nova, Supernova | - |
| Thief | none | Nova, Supernova | **any** Mote sends it back, 7 damage |
| Skeleton Fighter | none | Nova, Supernova | - |
| Skeleton Archer | none | Nova, Supernova | **any** Mote sends the arrow back: 50 damage, all its health |
| Skeleton Wizard | none | Nova, Supernova | **any** Mote sends the bolt back: 50 of its 100 health |
| Dark Ixi Spearman | 6, dark | Light, Sun, Nova, Supernova | - |
| Dark Ixi Archer | 6, dark | Light, Sun, Nova, Supernova | the lob never comes back |
| Both Drackonacks | 1, fire | Bubble, Water, Nova, Supernova | - |
| Werelupe Elite, Basher | 1, fire | Bubble, Water, Nova, Supernova | - |
| Werelupe Bone Thrower | 1, fire | Bubble, Water, Nova, Supernova | Fire, Lava, Nova or Supernova sends the bone back: 25 of its 85 health |

A shot sent back does not live longer for it: its ticks in the pages count from the first launch, there and back together.

### M4. Round 1: Bandit, Thug, Thief, Rogue

#### Bandit (places P0 and P3)

Health 60. Rest after an attack **[60, 180]**. In the queue it weighs 8. Looks for a place 20 wide when it waits.

| Tried | Attack | Distance | Facing within | Chance | Wait | Starts at | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 2, smash | 0 to 15 | 22.5 | 20 | [60, 120] | 7 | wind-up clip 38, 13 ticks, fade 4; blow clip 37, 45 ticks, fade 4; window blow + 4 to + 15; first touch + 4 when nearer than 3.5, + 5 at 4, + 7 up to 7 | 20 |
| 2nd | 1, slash | 0 to 6 | 22.5 | 50 | [60, 120] | 5 | clip 14, rate 1.0 on the first tick, then **1.25**, after a hit 1.0; fade 8; window s + 23 to + 32; touch s + 23; free s + 63, after a hit s + 72 | 15 |
| 3rd | 0, swing | 0 to 10 | 22.5 | 75 | [60, 180] | 7 | clip 12, fade 8; window s + 28 to + 35; touch s + 28; free s + 74 | 10 |

- It moves during the blow: 1.6, 1.9 and 2.1 forward by the clip. It does not turn after s.
- Stopped by the shield: clips 33 (49 ticks, 2.4 back), 34 (37, 4.2 back), 35 (33, 3.8 back).
- Sounds, block 371: comes out 9; swing 3, slash 4, smash wind-up 20 and blow 28; stopped 26, 11, 11; blocks 11, blocked hit 26; hurt 6; dies 7.
- Pictures: the smash makes effect 936 and a camera shake (0.4 s, full within 10, none at 50) at 0.40 of the blow clip, about blow + 19, **hit or not**. Swing trails on all three.
- Look of the kind: walks up, smashes or swings once, then **stands before the hero for one to three seconds and does nothing**. That pause is right.

#### Thug (P2 and P4)

Health 120. Rest **0**. Weighs 8. Waiting place 20 wide. Turn 0.5.

| Tried | Attack | Distance | Facing within | Chance | Wait | Starts at | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 3, grab | 0 to 15 | 22.5 | **75** | [120, 240] | 6 | reaching clip 16, fade 6, seen for **one or two ticks only**; on **s + 1** it decides, once: hero nearer than 6, within 60 degrees in front, way clear. Yes: holding clip 18, fade 8, from s + 1; throws at s + 101; free s + 126 | 0; steals |
| 2nd | 2, smash | 0 to 15 | 22.5 | 20 | [60, 240] | 7 | as the Bandit's: wind-up 13 ticks; touch blow + 4 when nearer than 4, + 5 at 4.5, + 9 at 5 to 5.5, + 8 from 6 to 7 (always after a walk) | 25 |
| 3rd | 1 | 0 to 6 | 22.5 | 25 | [60, 180] | 5 | **has no clip: nothing is seen, over on c + 2** | none |
| 4th | 0, swing | 0 to 10 | 22.5 | 25 | [60, 180] | 7 | clip 12; window s + 28 to + 35, touch s + 29; free s + 74 | 10 |

- **The grab.** The shield does not help. The hero cannot act, rumble runs. The throw goes along the Thug's facing, about 24 units on open ground, and the hero can move again 154 ticks after the throw. In half of the throws (50 of 101) it takes [20, 200] Neopoints. A hit on the Thug during the hold sets the hero free, for instance from a burning or poisoned state that ticks. A missed grab does not play the reaching clip out: from s + 2 on it stumbles (clip 39, 136 ticks, fade 4) and is over at s + 139. For more than two seconds it is open to any swing.
- While the hero is held or flies, **no enemy chooses an attack** and the waits stand still. The whole ring stands around and watches. That is right.
- Stopped by the shield: swing clip 13 (49 ticks, 2.4 back). The smash has none: it is over two ticks after the block.
- Sounds, block 371: comes out 2; swing 18; smash 20, 28; grab 25, then 27; blocks 26; hurt 21; dies 22. Each step is a rumble of 0.5 within 30.

#### Thief (P5)

Health 50. Rest **[15, 120]**. Weighs 8. Waiting place 10 wide.

| Tried | Attack | Distance | Facing within | Chance | Wait | Starts at | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 2, steal run | 5 to 20 | 22.5 | 50 | [60, 120] | runs 15 to 25 long at 10.95; strikes at 5 | run clip 10, fade 8; then clip 33, fade 6: window k + 16 to + 27, touch k + 16; free k + 70 | 1; steals [10, 100] in half the hits |
| 2nd | 1, shot | 5 to 50 | 15 | 50 | [30, 120] | any | wind-up clip 19, 57 ticks, **does not turn**; throw clip 9 at s, turns 0.9 per tick; shot leaves s + 48; speed 72 u/s, lives 62 ticks; free s + 78 | 7 |
| 3rd | 0, swipe | 0 to 10 | 22.5 | 50 | [30, 60] | 5 | clip 8, fade 8; window s + 20 to + 51, touch s + 26; reach only 4.0; free s + 60 | 4 |

- Swipe stopped by the shield: clip 11, 41 ticks, 5.3 back. The steal run is not stopped (M3). No theft through a shield that takes all the damage.
- **Steal run as a counter (M8):** it keeps the length thrown at the last normal choice. If that choice was the shot or the swipe, or there was none yet, the length is 0: it breaks off the flinch, takes a step or two and the attack is over, with its rest. That small twitch is right.
- Sounds, block 372: swipe 12, throw 11, blow of the steal run 20 (wind-up and run are silent), dodge of a shot 18, of a swing 7, hurt 16, dies 17.

#### Rogue (P1)

Health 80. Rest **[15, 30]**: the busiest of the four. Weighs 8. Waiting place 10 wide. It has no clip for coming out, so it fights **57 ticks before the others**.

| Tried | Attack | Distance | Facing within | Chance | Wait | Starts at | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 3, three cuts | 5 to 15 | 90 | 25 | 0 | 5 | clip 38, fade 4; windows s + 16 to 31, 40 to 51, 60 to 71; touches s + 17, + 41, + 61; free s + 82; 3.8 forward | 10 each; **the shield does not stop it** |
| 2nd | 2, steal run | 5 to 20 | 22.5 | 50 | [60, 120] | runs 15 to 25 at 10.90; strikes at 5 | run clip 40, fade 4; then clip 39, fade 4: window k + 36 to + 43, touch k + 38; free k + 82; 6.6 forward, pushes the hero | 1; steals as the Thief |
| 3rd | 0, swipe | 0 to 10 | 22.5 | 50 | [30, 60] | 5 | clip 8; window s + 20 to + 51, touch s + 26; reach 4.0; free s + 60 | 6 |

- Stopped: the swipe has no clip for it, over two ticks after the block. The steal run is not stopped (M3).
- Sounds, block 372: swipe 1, blow of the steal run 2 (the run is silent), three cuts 3 (one sound for all), dodge of a shot 6, of a swing 7, hurt 4, dies 5.

**Thief and Rogue run for coins** (Bandit and Thug never). When a coin lies in the ring and the hero is more than 10 away, a roll is made on every tick, 49 in 100 for each kind of coin. So they leave the fight almost at once, fetch it, go home and wait there to be woken again. This happens in the arena too, for instance after a theft was paid back in coins. Right, though odd.

### M5. Rounds 2 and 3: Dark Ixi, Drackonacks

#### Dark Ixi Spearman (P0, P1, P4)

Health 170. Rest **[30, 180]**. Weighs 8. Waiting place 10 wide.

| Tried | Attack | Distance | Facing within | Chance | Wait | Starts at | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 2, lunge | 0 to 50 | 15 | 25 | [60, 120] | **no wind-up**; runs 10 to 50 long at **20.0**; strikes at 5 | run clip 6, fade 4, asked for at c, moves from c + 1; then clip 4, fade 2: window k + 24 to + 47, touch k + 28; free k + 86 | 50, and push 1 |
| - | 1 | 7 to 12 | - | 0 | - | - | never chosen | - |
| 2nd | 0, jab | 0 to 10 | 22.5 | 25 | [30, 60] | 4 | clip 0, fade 2, **turns to the hero at once on every tick**; window s + 20 to + 39; free s + 58; 3.4 forward | 25 |

- A lunge over a distance d longer than 15 arrives with the chance (55 - d) in 40, about 7 in 10 from the start places. Otherwise it stops short with no blow.
- The jab reaches only 2.8 in front. On level ground it mostly **misses a hero who stands still** at 3.2. Do not make it reach.
- Jab stopped: clip 2, 9 ticks, 1.0 back. The lunge is not stopped (M3).
- Sounds, block 373: comes out 2, jab 5, lunge blow 15, dodge of a shot and block 8, hurt 10, dies 10. Silent: walk, circle, back-off, the run of the lunge, dodge of a swing. Dust 1410 and 1411.

#### Dark Ixi Archer (P2, P3, P5)

Health 200. Rest **[30, 120]**. Never waits in line, but weighs 8 for the others.

| Attack | Distance | Facing within | Chance | Wait | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- |
| 2, burning lob | 0 to 80 | 90 | 50 | [60, 240] | wind-up clip 10, 77 ticks, fade 4, **does not turn**; throw clip 2, fade 4, turns at once; leaves at throw + 8 = c + 86; free c + 112 | 4, and fire for 8 to 12 s |

- It is a **high arc aimed at where the hero stands**, slow: 71 ticks of flight from 10 units, 76 from 20, 82 from 30, 89 from 40. A walking hero is never hit in flight.
- Where it lands on the ground a burning patch of radius 5 stays 300 ticks and hurts 61 ticks after landing and every 60 after that, at most four times, 4 damage and fire each. A direct hit leaves no patch.
- It has a second attack in its data with chance 0. **It never strikes with the bow.**
- It hardly moves: from its place 26 units away it is inside its band. It walks up only beyond 40 and backs off only below 10.
- Sounds, block 373: comes out and wind-up 16, throw 13, dodge 8, hurt 10, dies 11. Effects: 1413 in flight, 1629 on the ground, 991 on the hero.

#### Drackonack (P1, P2, P4, P5)

Health 55. Rest [15, 30], but long waits, so each one bites about once in three seconds. Weighs 8. Waiting place 15 wide.

| Tried | Attack | Distance | Facing within | Chance | Wait | Run | Bite | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 1, slow run | 0 to 15 | 15 | 50, but **25 when the hero does not look away** | **[240, 420]** | clip 35 at rate 0.8, 24.3 u/s, 5 to 15 long, from c + 1 | strikes at 5: clip 19, fade 1, window k + 4 to + 7, touch k + 4; free k + 30 | 7 |
| 2nd | 0, fast run | 0 to 10 | 15 | 25, or 12 | [240, 420] | clip 35 at rate 1.0, **30.4** u/s, 5 to 15 long | as above | 7 |

- "Does not look away" means the two facings do not point the same way. Turn your back and they come twice as often.
- **The shield does not stop it** (M3): the bite clip plays on, free at k + 30. The clip that throws it 22 back (18) is never seen. It does not turn while it runs or bites.
- As a counter (M8) the run keeps its old length; before the first normal choice that is 0, and then it bites only if the hero is within 5.
- Sounds, block 369: comes out 2, approach 15, stands 5, circles 4, fast run 5, slow run silent, bite 6, dodge 9 and 32, hurt 10, dies 11.

#### Giant Drackonack (P0 and P3)

Health 300. Rest [15, 30]. Weighs **12**. Waiting place 15 wide. Turn 0.5.

| Tried | Attack | Distance | Facing within | Chance | Wait | Run | Bite | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 1 | 0 to 25 | 15 | 50 | [60, 120] | clip 34 at rate 0.8, 11.0 u/s, 5 to 15 long | as the small one, touch k + 6; does not turn | 50 |
| 2nd | 0 | 0 to 10 | 15 | 25 | [30, 120] | 13.8 u/s, 5 to 15 long | touch k + 6 | 25 |

- It is a big body but **not faster and not slower** than its clip. Do not scale the step with the size.
- From more than 20 away the run always ends short. It trots a piece, stops, trots again. That is right.
- It takes only half of the rest of the angle on the start tick (turn 0.5) and then runs straight, so it often passes a little beside the hero.
- The shield does not stop it, as with the small one. Sounds, block 369: comes out 18, approach 15, stands 4, back 32, run 21, bite 22, dodge 25 and 33, hurt 26, dies 27. Steps shake the camera (full within 10, none at 50) and rumble.

### M6. Round 4: skeletons

#### Skeleton Fighter (P0 and P3)

Health 75. Rest **[15, 30]**. Weighs 8. Waiting place 12 wide.

| Tried | Attack | Distance | Facing within | Chance | Wait | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 2, leap | 0 to 10 | 90 | 100 | 180 | starts at once from any place in its band; clip 21, fade 3, rate **0.7** until it hits, then 1.0; 9.6 forward; window from s + 29 to the end; touch s + 33 up to 6.5 away, s + 38 at 10; free s + 63 to 65 after a hit, about s + 75 after a miss | 50 |
| 2nd | 1, cut | 0 to 10 | 45 | 40 | [60, 180] | starts at 7; clip 3, fade 2; window s + 28 to + 35, touch s + 29; 5.5 forward; free s + 66 | 60 |
| 3rd | 0, cut | 0 to 10 | 45 | 60 | [30, 180] | starts at 7; clip 4, fade 2; window s + 36 to + 51, touch s + 40; 3.5 forward; free s + 54 | 50 |

- All three stopped by the shield: clip 22, 57 ticks, thrown 11 back.
- When a cut was stopped and the player still holds L1, it can answer with attack 1 at once (50 of 101 per tick).
- **Leap, touch by distance at s:** s + 33 up to 6.5, + 34 at 7 to 7.5, + 35 at 8 to 8.5, + 36 at 9, + 37 at 9.5, + 38 at 10. It moves only 1.7 in the first 28 ticks and 7.7 in the next 29: it crouches, then it flies.
- Sounds, block 361: comes out 1, walks 21, stands 16, cut of attack 0 7, cut of attack 1 10, leap 9, a stopped cut 10, a stopped leap 18, blocks 10, blocked hit and hurt 11, dies 12. Walk and stand sound again on every change between the two.
- **It never catches a running hero** (15 against 19) and then never strikes at all.

#### Skeleton Archer (P1 and P4)

Health 50. Rest [30, 120]. Never waits, weighs 8.

| Attack | Distance | Facing within | Chance | Wait | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- |
| 0, arrow | 0 to 75 | 90 | 75 | [30, 60] | clip 9, fade 4, rate 0.9 on the first tick and 0.8 until the shot, then 1.0; **no wind-up**; arrow leaves s + 50, flat, 120 u/s, lives 50 ticks; turns at once with the hero until the shot; free s + 68; stands still | 50 |

- No blow at close range. It shoots at any distance.
- Between two shots it is seldom still: beyond 25 it walks up, below 20 it turns its back and runs (M2, "Hold").
- Sounds, block 361: comes out 1, walks up and runs away 19, stands 2, shot 14, dodges 17, hurt 11, dies 12.

#### Skeleton Wizard (P2 and P5)

Health 100. Rest [30, 180]. Never waits, weighs **12**.

| Attack | Distance | Facing within | Chance | Wait | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- |
| 0, bolt | 0 to **25** | 90 | 100 | [30, 60] | clip 9, fade 4, rate 1.5 until the shot; bolt leaves s + 27, 60 u/s, lives 100 ticks; free s + 44 | 50 |
| spell, raises a dead skeleton | 120 | - | 74 on every tick | [120, 300] | clip 57 ticks, spell leaves at 40, 60 u/s | - |

- **The Wizards do nothing against a hero who stays in the middle.** They stand 26 away: inside the range in which they stand (20 to 30), outside their shot (25). They start to shoot when the hero comes nearer. That is right.
- They raise a fallen Fighter or Archer whenever the rest is over and nothing stands in the way, in any state, even before they have come out. The raised one is up about 70 to 150 ticks later, with full health, and fights at once.
- Sounds, block 361: comes out 1, walks up and runs away 19, stands 2, backs off 18, bolt and raising spell 13, dodge of a shot 17, of a swing 18, hurt 11, dies 12.

### M7. Round 5: Werelupes

#### Werelupe Elite (P0 and P4)

Health 110. Rest [15, 60]. Weighs **12**. Waiting place 10 wide.

| Tried | Attack | Distance | Facing within | Chance | Wait | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 2, three blows | 0 to 10 | 45 | 40 | [30, 120] | starts at 5; clip 7, fade 8; windows s + 28 to 43, 52 to 59, 76 to 83; touches s + 29, + 53, + 77; **12.4 forward**; free s + 109 | 40 each; **the shield does not stop it** |
| 2nd | 1, charge | 10 to 50 | 15 | 25 | [60, 120] | wind-up clip 27, 37 ticks, fade 6, **turns with the hero**; then run clip 41 at **28.1**, 10 to 50 long; strikes at 3.5: clip 28, fade 5, window k + 4 to + 15, touch k + 4; free k + 26 | 35, and push 4 |
| 3rd | 0, blow | 0 to 10 | 22.5 | 60 | [30, 60] | starts at 5; clip 8, fade 6; window s + 20 to + 31, touch s + 20; 4.3 forward; free s + 58 | 35 |

- Blow 0 stopped: clip 26, 65 ticks, 6.3 back; free s + 87. The charge is not stopped by the shield (M3), the three blows neither.
- The three blows can miss and land one by one: a hero who comes in late is hit by the second and third only. The hits land though he still flinches.
- After each attack near the hero it **jumps back at 23.6** to 12 to 18 away. Then it circles at 4.0 or walks up at 7.6.
- Sounds, block 350: comes out 6, blow 0, charge 1 three times (wind-up, run, blow), three blows 10 (one sound), dodge of a shot and block 3, hurt 4, dies 5. Walk, circle and jump back are silent. No trails, no dust.

#### Werelupe Basher (P1 and P5)

Health 75. Rest [15, 30]. Weighs 8. Waiting place 10 wide. Turn 0.9.

| Tried | Attack | Distance | Facing within | Chance | Wait | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| - | 2 | 5 to 20 turned round | - | - | - | its limits are the wrong way round: **never chosen** | - |
| 1st | 1, charge | 20 to 50 | 15 | 50 | [30, 120] | as the Elite's, strikes at 5; the run is silent | 15, and push 2 |
| 2nd | 0, blow | 0 to 12 | 22.5 | 50 | [30, 60] | as the Elite's: touch s + 20, free s + 58 | 25 |

- It runs up at 23.6, faster than the hero runs, and stands at about 4. It is the one that stays close.
- Blow stopped: 65 ticks, 6.3 back; free s + 87. The charge is not stopped (M3).
- Sounds as the Elite's; the run of the charge is silent.

#### Werelupe Bone Thrower (P2 and P3)

Health 85. Rest [30, 120]. Never waits, weighs 8. Turn 0.9.

| Tried | Attack | Distance | Facing within | Chance | Wait | Clips and ticks | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1st | 2, bone | 10 to 75 | 90 | 50 | [60, 240] | clip 2, fade 8, no wind-up, turns; bone leaves s + 40, 120 u/s, lives 50 ticks; free s + 66 | 25 |
| 2nd | 0, club | 0 to 12 | 22.5 | 85 | [30, 60] | starts at 5; clip 8; touch s + 20; free s + 58 | 25 |

- It walks up only beyond 50 and backs off only below 10, so it mostly stands where it came out.
- Its club and its throw share sound 10; the rest as the Elite's.
- Club stopped by the shield: clip 26, 65 ticks, 6.3 back; free s + 87, as the Basher's.

**Aim of all straight shots.** At the hero, 2.5 above his feet, at the moment of leaving. The spread is 0 when the shooter is on the screen, 5.0 when it is outside the camera's view, and 3.0 more when it would have to wait in line. So shots from behind the camera mostly miss. A rewrite without this spread is too hard.

### M8. Defence, flinch, counter-attack, death

**When it defends.** Once per swing, normally on the first tick of the swing, before the blade is live. Tor's linked chain of three blows is **one** swing with one roll, judged as normal; what is quick, normal and heavy, and when a new roll is possible, is in the shared rules, section 5.

- **It may roll** while it stands, walks, backs off, circles or waits in line, and in an attack only while it still walks up, during its **wind-up clip** (Bandit and Thug smash 13 ticks, Thief shot 57, Dark Ixi Archer 77), and in the last part after the blow clip. **It may not roll** in the blow, the "stopped" clip, the wind-up or run or blow of a **charge** (so not in the 37 ticks of Elite and Basher), and the flinch; nor while its defence pause runs.
- If the first tick of the swing falls into such a time and that time ends during the same swing, it rolls then, late. After its one look at a swing it does not look again, also when the hero was too far away.
- Then: the hero nearer than 8.0, and the enemy within 60 degrees in front of the hero. How the enemy itself is turned does not matter.
- First the block roll: a number from 1 to 100, passes when it is **not above** the chance. Then the dodge roll with a new number: passes when it is **below**. So an Elite blocks each quick swing (100) and never dodges one, and a Spearman blocks nine swings of ten and dodges most of the rest.
- Tor's quick, normal and heavy swings have their own chances. The held power blow is never defended.

**Against Roberta's shots** the roll is made **on every tick** on which a shot on its present course will meet the body within the look-ahead time, while the pause is 0, not in a flinch and not in the last part of an attack. It may break off its own attack for it, even in the middle of the blow; then there is no rest. Dodge is rolled first, then block, and a block replaces a dodge. Look-ahead in ticks: Bandit, Thug 10; Drackonacks 30; Thief, Rogue, Spearman, Fighter, Werelupes 60; skeleton Archer and Wizard 120; Dark Ixi Archer 180. Because it rolls again and again, "dodge 50" with 60 ticks of look-ahead means nearly always.

**How long.** A dodge lasts as long as its clip. A block of a swing lasts as long as the swing, a block of a shot as long as any shot of the hero flies. While it blocks, the enemy turns to the hero on every tick by its value "turn" (M2). Then the pause of the table is drawn, and on the next tick it goes back to its way of moving.

| Kind | Block quick/normal/heavy | Dodge q/n/h | Against shots | Dodge clip | Pause after |
| --- | --- | --- | --- | --- | --- |
| Bandit | 50/40/30 | - | block 50 | block clip 19 | [30, 120] |
| Thug | 50/30/30 | - | block 50 | block clip 19 | [30, 120] |
| Thief | - | 50/25/25 | dodge 75 | 15: 77 ticks, 10.0 back, fade 12 | 0 |
| Rogue | - | 50/25/25 | dodge 75 | the same | 0 |
| Spearman | **90/90/90** | 100/90/90 | dodge 100, block 75 | 12: 61 ticks, 7.4 back | [60, 240] |
| Dark Ixi Archer | - | 90/75/60 | dodge 100, looks 180 ticks ahead | 12: 63, 7.4 back | [60, 120] |
| Drackonack | - | 50/50/50 | dodge 75 | 8: 89 ticks, **19.8 back** | 0 |
| Giant | - | 85/85/90 | dodge 75 | 37: 39 ticks, 9 back | 0 |
| Fighter | 50/35/10 | - | block 90 | block clip 23 | [45, 90] |
| Skeleton Archer | - | 100/100/50 | dodge 90, 120 ahead | 33: 85 ticks, on the spot | [30, 120] |
| Skeleton Wizard | - | 75/50/25 | dodge 50, 120 ahead | 27: 65 ticks, on the spot | [30, 60] |
| Elite | 100/75/50 | 75/40/30 | dodge 25, block 75 | 11: 31 ticks, 12 back | [60, 240] |
| Basher | 50/15/5 | - | dodge 50 | block clip 10 | [120, 240] |
| Bone Thrower | 50/15/5 | - | dodge 50 | block clip 10 | [60, 120] |

- A dodging enemy cannot be hit. A blocking one stops Tor's swing: he staggers 36 ticks and 4.5 back (not after a circle blow or the lunge). A blow from behind it does nothing at all; what counts as behind for each kind is in the shared rules, section 5.
- Dodging a shot goes to the side, **left or right by an even throw**, for all kinds: Thief, Rogue 10.7 (left 49 ticks, right 45); Spearman, Dark Ixi Archer left 4.8, right 4.6 (69); skeleton Archer and Wizard left 6.0, right 6.1 (left 49, right 57); Drackonacks 8.1 (33, one clip, mirrored to the left); Werelupes 6.0 (49, one clip, mirrored to the right).
- After the pause the enemy is open. **Without the pause the Spearman and the Elite are nearly unbeatable.**

**Flinch.** Every hit that lands turns the enemy to the hero **in one tick**, breaks its attack off and starts the flinch clip again from the front. The push you see is the clip, not a push by the hero. (Half of the last key's travel counts in a flinch and a dodge, all of it in a blow and a stopped clip: shared rules, section 3.)

| Kind | Ticks | Slides back | Fade | Death clip ticks | Body gone after |
| --- | --- | --- | --- | --- | --- |
| Bandit, Thug | 41 | **0** | 8 | 77 | 600 |
| Thief | 41 | 6.1 | 6 | 73 | 600 |
| Rogue | 53 | 2.8 | 8 | 73 | 600 |
| Spearman | 49 | 2.9 | **1** | 108 | 360 |
| Dark Ixi Archer | 49 | 3.0 | 1 | 53 | 360 |
| Drackonack | 53 | 8.4 | 1 | 85 | 300 |
| Giant | 33 | 3.7 | 1 | 85 | 420 |
| Skeletons | **65** | 5.7 | 2 | 110 | Wizard 320; the others lie |
| Werelupes | 33 | 3.5 | 8 | 77 | 300 |

**No flinch** from Roberta's rapid shots: they hurt, but the enemy goes on, and the clip it plays starts again from the front with every hit (shared rules, section 5).

An attack broken by a flinch gives **no rest**. The wait thrown at the choice stays. So after a flinch it may strike again 2 ticks later if another attack is ready.

**Counter-attack out of the flinch (the rule most often missed).** Some attacks may break the flinch off. They are tried **on every tick of the flinch**, without the rest and without asking whether the hero can be hit. Needed: the wait of that attack is 0, distance and facing fit (the facing always does, it was just turned).

| Kind | Attack | Chance per tick | Usually comes after |
| --- | --- | --- | --- |
| Bandit | 1, slash | 25 of 101 | about 4 ticks; 94 % within 10 |
| Thug | 3, grab | 50 of 101 | about 2 ticks |
| Thief | 0 and 2 (the higher one wins) | 25 | about 4 |
| Rogue | 0 and 3 (3 beyond 5 away) | 25 | about 4 |
| Dark Ixi Archer | 2, lob | 25 | about 4 |
| Drackonack | 1 | 30 | about 3 |
| Giant | 1 | 60 | about 2 |

So a Bandit whose slash is ready hardly flinches at all: he is hit, twitches for a few ticks and slashes. Spearman, skeletons and Werelupes never do this; they flinch to the end. Three hits in a row are safe only because the slash then has its wait running.

**After its own defence** (only while Tor's swing is in its last part, rolled on every tick of it; never against Roberta): Fighter attack 0 after a block 50 and Elite attack 0 after a block 25. They come when Tor swings and the blade does not reach the blocking enemy, or with a circle blow or the lunge. A blow that the block has **stopped** has no last part, so there it is no counter: the enemy is out of the block one tick later and strikes by its normal choice as soon as its rest is over, often while Tor still staggers (shared rules, section 5). The data also give Drackonack attack 0 after a dodge 50, Giant attack 0 after a dodge 60, Elite attack 2 after a dodge 25, Basher and Bone Thrower attack 0 after a dodge 25. They are seen rarely or never: the dodge has carried the first three out of reach before Tor's swing comes to its last part, and the last two dodge only shots.

**A counter uses the old run length.** The length of a charge is thrown only at a normal choice, never at a counter. See Thief (M4) and Drackonack (M5).

**First hit on one that still waits at home or is coming out:** double damage, no more coming-out clip, a flinch, in the fight at once.

**Trails, dust and light by kind** (shares are parts of the clip; the sounds stand on the pages; hit sounds, sparks, tint, statuses and corpses are the same for all: shared rules, section 10). High.

| Kind | Weapon trail | Dust and light | At death |
| --- | --- | --- | --- |
| Bandit | swing and slash 0.10 to 0.80, smash whole clip | smash: effect 936 on the ground at 0.40 with a short shake (0.4 s, full within 10, none at 50) | dust 1201, twice, at 0.90 |
| Thug | smash only, whole clip | smash as the Bandit | the same dust |
| Thief | blow of the steal run whole clip, the others 0.10 to 0.80 | - | the same dust |
| Rogue | steal run 0.10 to 0.80, the others whole clip | - | the same dust |
| Spearman | none | 1410 or 1411 at the feet in most clips; none in the jab and the block | the same dust |
| Dark Ixi Archer | none | 1410 at the feet when it moves | the same dust |
| Drackonack | none | 1415 or 1416 at the feet in most clips, 1416 also at the bite; none in the fast run and the flinch | the same dust |
| Giant | none | 1415 or 1416 at the feet in most clips, also at the bite; in the run of attack 1 also 1417; none in the flinch | the same dust |
| Fighter, skeleton Wizard | none | coming out: 939 in three places for the whole clip | 938 at 0.20 |
| Skeleton Archer | none | nothing, also when it comes out | nothing |
| Werelupes | none | nothing | nothing |

Every enemy shot draws a white ribbon over its last 8 ticks of flight.

### M9. The decision of one tick, in order

Start values when it enters the fight: rest 0, all four waits 0, defence pause 0, no attack chosen, circle counter 0, wall lock 0. "Wants" (and the run-away distance) was drawn once when the fighter was set up, long before; it is not drawn again on entering the fight, but at every normal choice, also one that ends in the waiting line.

1. The dead, held or hidden do not get here.
2. Rest down by 1, if above 0.
3. Is a hero's shot on course to me? Defence roll against shots, on every tick (not while an attack is in its last part).
4. Has a new swing begun? Defence roll of M8, once per swing.
5. Is the hero out of sight? In this open ring it hardly happens (M10, "The ring").
6. **Choice.** Only while the hero can be hit; he cannot while he flinches (Tor 36 ticks, Roberta 43), is held, thrown, lies, or is dead. If he can: all four waits down by 1. Then go on only if no attack runs, I am in my way of moving (not flinching, defending or waiting in line) and the rest is 0. Try attacks 3, 2, 1, 0. The first one that passes all is taken: wait 0; distance strictly inside; facing inside; roll below the chance.
7. **Counter** (M8). No question about rest or hero.
8. If an attack was taken: throw its wait; draw "wants" and the charge length anew (the charge length and "wants" not for a counter). Then ask the queue (M11). If it must wait: go to wait in line, **the wait just thrown is spent**. Else the attack begins on this same tick.
9. Do one step of what I am doing: way of moving, attack, flinch, defence or wait in line.
10. Defence pause down by 1. Standing: turn to the hero.
11. Then the body moves by the step of the clip shown on the **last** tick, bodies are pushed apart, and the clip goes on. The step goes along the facing that was set on **this** tick.

After all enemies: shots fly, then the queue is sorted, then the hero acts. So an enemy sees the hero as he was a tick ago, and an enemy's hit comes before the hero's swing of the same tick.

**What each may roll on one free tick** when everything is ready and it faces the hero: Bandit under 6 away 89 %, 6 to 10 79 %, 10 to 15 19 %. Thug under 6 88 %, 74 % of it the grab. Rogue 5 to 10 80 %, 10 to 15 61 %, 15 to 20 49 %. Spearman 24 % beyond 10, 42 % below. Drackonack below 10 32 % (hero turned to it), 10 to 15 24 %. Giant below 10 61 %, 10 to 25 49 %. Fighter below 10 99 %. Elite below 10 75 % (a wait on three blows leaves 59 %), beyond 24 %. Basher below 12 49 %, beyond 20 49 %, between nothing. They do not think it over; they strike within a few ticks once the rest is gone. **The pauses come from the rest and the waits, not from the chances.**

### M10. Rules only the rounds have

**Held in the opening scene.** All six stand on their places from tick 0 of the scene and play the clip of part A, A6.3 as a loop. They do not think, cannot be hit, do not turn. This is right: **here they are visible from the start.** (In the waves they are not.)

**Release.** 41 ticks after Sevaric's line is closed, all six and the hero are freed in one tick and go to their standing clips. On the next tick each tests its own distance: 40 x 0.7 = 28 for a hero who stands still (30 slow walk, 60 walk, 70 run, 40 while he swings or flinches). He stands 25.8 to 26.7 away, so **all six wake on the same tick**. Call it tick 0.

| Kind | Coming-out clip begins | In the fight | First choice possible |
| --- | --- | --- | --- |
| Rogue | none | 1 | 3 |
| Bandit, Thug, Thief | 1 | 58 | 60 |
| Dark Ixi | 1 | 78 | 80 |
| Drackonacks | 1 | 86 | 88 |
| Werelupes | 1 | 105 | 107 |
| Skeletons | 1 | **181** | **183** |

The white picture needs the first 41 ticks to fade. They come out of the white. A player can already hit them while they come out: the hit does **double damage**, ends the coming out, and that enemy is in the fight at once.

**Heroes.** No item can be used. First hero down: change to the partner with sound and flash, on the spot; the change is then locked. The enemies keep on fighting: the queue looks at the new hero's gear and at his distance from the next tick on. Fighters go on living and dying during the change: one that falls then, by a status or by a shot still on its way, is dead for good and counts for the win (High). Second hero down: he lies in clip 34, "lost" is set, the fight is broken off.

**The fighter who felled the first hero** steps out of the fight for some seconds, if it did so with a blow of its body (not with a shot, a shell or a throw). It plays its victory clip once on the spot (id 73: Drackonacks 116 ticks, Thief and Rogue 108, Bandit and Thug 128, Spearman and Dark Ixi Archer 144, skeletons 140, Werelupes 156). Then it goes back to waiting, sees the partner within its limit and plays its coming-out clip where it stands, with the ticks of the table above; the Rogue has none and fights again at once. All waits and the rest are 0 then. All this time it is seen and can be hit, and a hit does **double damage** and brings it back at once. The other five go on without a break. High for the rules, not seen in a running game.

**The partner.** The hero who is not played is not in the ring for them. Nobody looks at him, nobody aims at him.

**Skeletons that fell.** A Fighter gets up by itself after 12,000 to 18,000 ticks, an Archer after 3,600 to 18,000, or as soon as a Wizard raises it. It needs the hero 5 or more away and nobody within 5. Getting up takes 77 ticks, then full health and in the fight at once with all waits 0. For the win each of the six has to fall **once**; one that got up again need not. Kill the Wizards first; they stay down.

**After a lost round.** Whoever was killed stays killed. In the next try his place is empty, and the others stand on their own places, not closed up. Fighters and Archers are there again, but count as dead already. If all six were killed, the next try is won at once (part A, A6.4).

**The end.** Lost: the living are held and set on the six places of the loss picture, each with the clip of his own place. Won: 60 ticks later the hero is held; at 101 all are taken away.

**The ring.** One flat mesh. Its border is about 30 from the middle on the long sides, with bulges to 36 to 38; it is not a circle. No columns, no walls between, always a way to the hero. Nobody gives up for want of a way, and nobody loses sight, but perhaps one who is pushed behind the unseen ring wall (part L, L12, point 1). Whoever backs off to the edge does not stop there: the outward part of the step is lost, the part along the edge stays, so it **slides along the edge**. A circling kind then stops backing off or circling for 120 ticks (M2).

**A goal outside the mesh** (a point behind a back-off, a run-away or a circle can lie there): the goal becomes the centre of the triangle whose centre is nearest to the point (flat distance), and the enemy turns by 0.1 once per tick, toward the point where its way to that triangle crosses the next edge. Only when it stands in that triangle does it turn toward the centre itself, by 0.3. SPEC-0029, Behavior 2b, has the rule. High.

### M11. The group

**The queue decides who may strike.** Budget = 3 x (steps of the weapon above the first + steps of the body armour above the first), read on every tick from the hero being played. The enemies stand in a list by distance. An enemy may start an attack when the weights of those **before** it add up to no more than the budget. The first always may.

| Likely gear in Act 4 | Budget | Enemies of weight 8 that may strike together |
| --- | --- | --- |
| first sword, first armour (not in a normal game) | 0 | 1 |
| Battle Blade, third armour | 18 | 3 |
| **Razor Sword, Royal Armour** | **30** | **4** |
| Razor Sword and the armour sold in Act 4 | 36 | 5 |
| Altadorian Sword and that armour | 39 | 5 |
| Roberta, last wand and last dress but one | 39 | 5 |

Weights: 12 for Giant, Skeleton Wizard and Elite, 8 for all others. So with normal Act 4 gear **several attack at once, and that is right**. A game tested with starting gear shows only one. The gear is an estimate from what the shops sell (Medium); the sum is High.

**Order.** Every tick, going through the list, an enemy changes places with a later one whose distance is less than its own + 5.0. So those within 5.0 of each other keep changing places from tick to tick. One that is walking up, winding up, striking, blocking or flinching keeps its place. The effect: who waits this tick may strike on the next. A strict sort by distance makes one enemy hog the attack.

**Who never waits:** Dark Ixi Archer, Skeleton Archer, Skeleton Wizard, Bone Thrower. They shoot whenever they like, but their weight counts when they are near.

**What a waiting one does.** Only one that has *chosen* an attack and is refused goes to wait; the others go on with their way of moving. It walks with its **slow walk** to a random point in a square around the hero (20 wide for Bandit and Thug, 15 for Drackonacks, 12 for the Fighter, 10 for the rest). There it plays its victory clip once, faces the hero and stands for [600, 800] ticks, then takes a point in a square 50 wide. **On the tick on which it need not wait any more it is back in its way of moving**, and most often strikes a few ticks later. With Act 4 gear nobody waits long: on average 0.2 of six in round 1 with budget 30, against 3.7 with budget 0.

**There is no formation.** They do not share the circle, keep no angles, and do not take turns. What keeps them apart is only the push of the bodies. **They do not walk round each other**: each goes straight on until the push stops it. (The look-ahead of SPEC-0029, 2a, counts only a character that still waits, visible, in its hiding state; these have left it.) High.

**At one time striking** (still hero, budget 30, computed): round 1 most often 2 or 3; round 2 none to 2, with shells in the air; round 3 none or 1, sometimes 2; round 4 none or 2; round 5 none to 3. In round 1, nobody strikes for a seventh of the time.

### M12. Course of the fights

**All of M12 is computed**, with the model of M0; nothing here was seen in the running game. Tick 0 is the common wake tick. Each line is 24 runs. The walking turn is the whole rule of M1, rules 4 and 5: the triangles of enemy and goal, the edge point held off the corners, goals outside the mesh, circles that drift, and the true border of the ring. **All figures are approximate.** Use the numbers to compare the *kind* of course; a single tick may differ (Medium).

#### The rounds as a whole, budget 30, 1200 ticks (20 s)

"Attacks" counts attacks begun, "hits" those that touched. Damage is before armour.

| Round | Hero | First choice | First hit (half of the runs by) | Attacks | Hits | Damage |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | stands in the middle | 42 to 46 (Rogue) | 133 (Thug's grab) to 143 (steal run, smash) | 23 | 18 | 205 |
| 1 | walks a circle of 12 | 56 to 62 | 133 | 21 | 15 | 160 |
| 1 | runs a circle of 22 | 61 to 63 | 101 | 12 | 2 | 40 |
| 1 | holds the shield, turns to the nearest | 42 to 46 | 143 | 23 | 12 | 125 |
| 2 | stands | 80 to 81 | 175 (lunge) or 245 (three shells together) | 20 | 16 | 480 |
| 2 | walks | 80 to 81 | 607, or none | 26 | 3 | 70 |
| 2 | runs | 80 to 81 | 125 | 23 | 4 | 100 |
| 2 | shield | 80 to 81 | 632 | 26 | 6 | 195 |
| 3 | stands | 91 to 94 | 141 | 24 | 19 | 390 |
| 3 | walks | 88 to 91 | 130 | 25 | 14 | 235 |
| 3 | runs | 90 to 94 | 109 | 26 | 11 | 170 |
| 3 | shield | 91 to 94 | 142 | 30 | 10 | 260 |
| 4 | stands | 183 to 184 | **246** (both arrows on one tick or the next) | 30 | 29 | 1500 |
| 4 | walks | 183 | 438 | 36 | 10 | 490 |
| 4 | runs | 183 | 216 | 26 | 3 | 150 |
| 4 | shield | 183 to 184 | 915 or later, often none | 32 | 1 to 2 | 70 |
| 5 | stands | 107 to 109 | 160 (bones) | 25 | 23 | 620 |
| 5 | walks | 107 to 108 | 156 | 35 | 8 | 210 |
| 5 | runs | 107 to 108 | 157 | 31 | 8 | 190 |
| 5 | shield | 107 to 109 | 198 | 33 | 7 | 200 |

**A hero who strikes** (runs a three-swing chain with the Razor Sword at whoever is near): the first hit on him comes at much the same tick, in round 2 mostly by the shells. Damage in 20 s about 135, 145, 330, 955, 420 in rounds 1 to 5; fallen 4, 2, 4, 2, 3. In round 1 expect 3 counters and 2 to 3 blocked swings, in round 3 3 counters and 5 dodges.

The square on which the hero is set **is** the middle, so "stands on the square" and "stands in the middle" are the same case here.

#### Each kind alone, 1200 ticks

| Kind | Hero stands: first hit | Attacks in 20 s | Between attacks (tenth, half, nine tenths) | Keeps at | Hero walks | Hero runs |
| --- | --- | --- | --- | --- | --- | --- |
| Bandit | 143 | 6 | 141, 196, 245 | 3 to 4.5 | a hit in one run of three | 1, when he cuts the circle |
| Thug | 131 to 169 | 10, some unseen | 9, 77, 281 | 3.9; after a throw 13 | 3 to 4 hits | 1 |
| Thief | 176 | 7 | 140, 184, 247 | 5 to 14 | 1 hit | none |
| Rogue | 163 | 11 | 85, 108, 193 | 3 to 6 | 2 hits | none |
| Spearman | 176 | 5 | 183, 250, 294 | 4 to 16 | one hit in 3 runs | 1 |
| Dark Ixi Archer | 246 | 4 | 225, 290, 369 | 27, does not move | none in flight; patches only | none |
| Drackonack | 143 | 6 | 64, 167, 344 | 3 to 9 | 4 hits | 3 hits |
| Giant | 285 | 11 | 72, 98, 150 | 5 to 13 | **none** | 2 |
| Skeleton Fighter | 282 | 10 | 80, 89, 136 | 3 to 7 | none; follows at 8 to 17 | **never even chooses** |
| Skeleton Archer | 246 | 7 | 134, 152, 179 | 21 to 26 | 1 | none |
| Skeleton Wizard | **never** | 0 | - | 26.3 | 5 shots, nearly all miss | 1 hit |
| Elite | 199 | 5 | 218, 250, 279 | 2 to 18, in and out | seldom, one hit in 2 runs | none |
| Basher | 195 | 10 | 93, 105, 121 | 2 to 5 | none | 1 |
| Bone Thrower | 161 | 5 | 165, 226, 309 | 18 to 25 | 2 | under 1 |

With the shield up and the hero facing it, alone, no kind gets a hit through but the Rogue (three cuts), the Thug (grab) and the Elite (three blows).

### M13. Symptoms

| What you see | The rule behind it | Right value | What the log shows when it is wrong |
| --- | --- | --- | --- |
| "The attacks feel different" | wind-up and hit ticks | pages M4 to M7 | ticks from s to the hit differ |
| | the counter out of the flinch is missing | M8 | after a hit always the full 41 or 53 ticks |
| | the rest is missing, or one value for all | Bandit 60 to 180, Thug 0, Rogue 15 to 30 ... | the next choice comes 2 ticks after the end |
| "Movement feels different" | one speed for all, or run and walk mixed | M2 | step per tick is not the clip's |
| "They come too fast" | the approach clip of another kind, or the lunge speed used for walking | Spearman and Dark Ixi Archer 5.0 to 5.7, Elite 7.6 | speed 20 while walking |
| "They come too slowly" | key travel moved once per key, not per tick | four times too slow | step on every fourth tick only |
| "They slide" | speed and clip do not belong together; or a fade is too long | clip travel; fades 4 to 8 | - |
| | but: the Rogue's glide backwards is right | M2 | - |
| "They turn wrongly" | snap turn while walking, one share for all cases, or turning during a blow | 0.3 per tick near the hero (same mesh triangle), 0.19 farther off, 0.1 when the goal lies outside the mesh; while circling 0.1 or 0.19 beyond 26 degrees, else at once; none after s (M1, rule 4) | facing changes between s and the end |
| "They follow me during the charge" | a charge aims before it runs, never in the run or in its blow | straight | facing changes in the run |
| "He turns after me when I step aside" | right in the walk-up only. The wind-up clips of the Bandit, Thug, Thief and Dark Ixi Archer do not turn, nor do the blows. Those that do: jab of the Spearman (all of it), throw and shot clips until the shot leaves, the 37 ticks before the charge of Elite and Basher | M4 to M7 | facing changes after the walk-up |
| "They always circle or dodge the same way" | the mirror mark in the table of actions is ignored | M2, "Mirrored clips" | circles to one side only |
| "The skeleton Archer comes up, then runs away" | right: it wants less than 20 in half of the draws | M2, "Hold" | - |
| "A Drackonack flies back 22 when I hold the shield" | wrong: a charge is not stopped by the shield | bite plays on, free at k + 30 | a "stopped" clip after a charge |
| "My shield does not stop the runners" | right: they take no notice, but the damage is reduced and the hero plays his block | M3 | - |
| "They all attack at once" | right with Act 4 gear: up to four or five | budget line in the log | more strikers than the budget allows |
| "Only one attacks" | test gear, budget 0; or the list is never re-ordered | M11 | budget 0; the same enemy always first |
| "They stand still" | rest running; or hero flinches, is held or thrown; or waits in line | up to 3 s for a Bandit | rest above 0 |
| | the two Skeleton Wizards at 26 | right | - |
| "They never strike a second time" | waits are counted only while the hero can be hit; or the waits are not counted while an attack runs | they are counted during attacks | waits do not go down |
| "They never stop attacking" | rest or waits not thrown at the end; or the wait counted in milliseconds or frames of another rate | M3 | rest 0 at the end of an attack |
| "They are there from the start" | right in the rounds, wrong in the waves | M10 | - |
| "They never come out" | wake test uses 40 for a standing hero but he stood elsewhere; or the release did not free them | 28, all at once | held state still on |
| "They come out one after another" | the scene must free all in one tick; only the Rogue is early | M10 | different wake ticks |
| "They attack before the picture is clear" | the Rogue may, nobody else can | first choice 60 or later | - |
| "They run through the columns" | there are none inside the ring | mesh border 30 to 38 from the middle | - |
| "They crowd inside each other" | the push between bodies | the sum of the radii apart | distance of two below it |
| "They push me about" | step stop missing in the approach; charge pushes by right | M2 | distance below radius + 1.175 in the approach |
| "Casters come close" | skeleton Archer and Wizard run below 20; Dark Ixi Archer and Bone Thrower only below 10 | M2 | - |
| "The Archer of the Dark Ixi hits me with the bow" | chance 0 | never | attack 1 chosen |
| "Shots always hit" | spread missing | 5.0 off camera, 3.0 in line | - |
| "Hits do nothing" | it dodges (cannot be hit), or blocks, or is struck from behind while it blocks | M8 | in a defence state |
| "They block everything" | pause after a defence missing, or rolled every tick instead of once per swing | M8 | two rolls in one swing |
| "The shield does nothing" | grab, three cuts and three blows go through it by right, the cuts and blows with full damage while the hero shows his block; others need facing within 60 degrees | M3 | a "stopped" clip, or an early end, after a cut or one of the three blows |
| "He circles, then looks past me and drifts off" | right near a corner of a mesh triangle | M2, "A circle is not always round" | - |
| "They do not flinch" | right for Roberta's rapid shots, and after a few ticks when the counter comes; wrong if nothing turns or slides | M8 | - |
| "I am hit by one swing twice" | one hit per window; three windows are three hits | M3 | two hits in one window |
| "I get hurt again and again without a chance" | there is no safe time after a hit, but **nobody begins a new attack while the hero flinches** | Tor 36 ticks, Roberta 43 | choices in that time, other than counters |
| "The Thug does nothing for a moment" | its attack 1 has no clip | over in 2 ticks | - |
| "Everyone waits while I am thrown" | right | about 255 ticks | - |
| "A dead skeleton gets up" | right, and it does not matter for the win | M10 | - |
| "Fighters are missing in the second try" | right | M10 | - |

### M14. What to print, and right values

**One line per enemy and tick:** tick; place; kind; state (home, coming out, stands, approach, back-off, circle right or left, run-away, wind-up, blow, stopped, charge run, defence, flinch, waits in line, dead); clip number and key; x, z, facing; distance; step moved this tick; rest; the four waits; attack chosen; place in the queue and "must wait"; defence pause; circle counter. **One line per tick for the hero:** x, z, facing, can he be hit, budget, health.

Print separately each roll: who, for what, the number, the limit. With this a wrong rule is found in a minute.

**Quick checks on such a log**

1. Step per tick in the approach: Bandit 0.210, Thug 0.210, Thief 0.183, Rogue 0.182, Spearman 0.095, Drackonack 0.441, Giant 0.230, skeletons 0.250, Elite 0.126, Basher 0.393 (averages over the clip; single keys differ).
2. No enemy's facing changes between s and the end of a blow. Exceptions: the Spearman's jab, and shooters until the shot leaves. The bites of the Drackonacks are no exception.
3. No "chosen" while the hero's "can be hit" is no, but for counters.
4. After every "attack over" a rest in the kind's range.

**Samples (computed, see M0).** Hero Tor, stands in the middle and does nothing, Razor Sword and Royal Armour, budget 30. One throw of the dice each; your dice will differ, the *kind* of course must not. Tick 0 is the wake tick; all six wake there.

*Round 1*

| Tick | Who | What |
| --- | --- | --- |
| 1 | P1 Rogue | in the fight at 26.7; from 3 walks up |
| 42 | P1 Rogue | at 19.9: steal run, length 24.2 |
| 58 | the other five | in the fight; Bandits and Thugs at about 20, the Thief at 15.4 |
| 60 | P5 Thief | chose the shot, must wait; 63 steal run at 15.3, length 15.7 |
| 60 | Bandits, Thugs | walk up at 12.6 |
| 86, 94 | P4 Thug | chose the grab, then the smash, and must wait both times |
| 90 | P0, P3 Bandits | at 13.6 and 14.2: smash, walk on |
| 117 | P4 Thug | at 9.4: swing, walks on; clip at 130 from 6.7 |
| 122, 125 | Thief, Rogue | blow clips of the steal runs begin |
| 136 | P0 Bandit | blow clip of the smash begins at 6.5 |
| 138 | Thief | **hit, 1** (k + 16) |
| 143, 159, 161, 163 | P0, P4, P3, Rogue | hits of 20, 10, 20 and 1; they come although he still flinches |
| 182, 192, 200, 207 | P0, Thief, P3, Rogue | over; rests 88, 117, 73, 25; Thief and Rogue back off |
| 204 | P4 Thug | over, no rest |
| 206, 220, 229 | P2 Thug | at 6.8: smash; blow clip; hit, 25 |
| 268, 271 | Rogue | at 5.1: three cuts; clip begins; **288, 312, 332 hit, 10 each** (s + 17, 41, 61) |
| 273, 302 | P3 Bandit | at 5.3: swing; hit, 10 (s + 28) |

In other runs the Thug's grab passes first: at 133 it seizes the hero, 101 ticks after the clip began it throws him about 24 away, and nobody chooses until he is up again.

*Round 2*

| Tick | Who | What |
| --- | --- | --- |
| 78 | all six | in the fight, 25.8 to 26.7 away |
| 80, 81, 82 | P2, P3, P5 Archers | choose the lob, wind-up 77 |
| 80 | P1 Spearman | lunge from 26.7, length 42.0; runs at 20.0 |
| 80, 85 | P4, P0 Spearmen | chose the lunge too and must wait; walk up at 5.7 |
| 148 | P1 | blow clip begins (k); **176 hit, 50** (k + 28) |
| 158, 159, 160 | Archers | throw clips begin; shells leave at 166, 167, 168 |
| 192 to 194 | Archers | over; rests 99, 41, 95 |
| 194, 195 | P0, P4 | at 16.7 and 16.1: circle or stand |
| 234 | P1 | over (k + 86); rest 171; from 236 backs off at 9.6 |
| 245, 246, 247 | shells | three hits of 4, and fire |
| 292 | P0 | lunges again from 16.7, length 22.7 |

*Round 3*

| Tick | Who | What |
| --- | --- | --- |
| 86 | all six | in the fight, 25.2 to 26.1 away; from 88 walk up, the small ones at 26.5, the Giants at 13.8 |
| 92, 94 | P0, P3 Giants | run from 24.6 and 24.7, lengths 5.7 and 8.5: **both end short**, at 124 and 142 |
| 114, 116, 118, 122 | the four small ones | begin runs between 14.7 and 11.4 |
| 130, 132 | P1, P2 | end short at 8.0 and 7.1, circle |
| 138 | P4, P5 | bite clips begin (k); **142 hit, 7 each** (k + 4) |
| 168 | P4, P5 | over (k + 30); from 170 back off at 7.5 |
| 182, 189, 193 | P1 | fast run from 8.1; bite clip; hit, 7 |
| 179, 195, 201 | P0 Giant | run from 7.2; bite clip; hit, 25 (k + 6) |

*Round 4*

| Tick | Who | What |
| --- | --- | --- |
| 1 to 181 | all six | rise out of the ground, three seconds |
| 183, 184 | P1, P4 Archers | choose at once; clips begin 184 and 185 |
| 183 | P0, P3 Fighters | walk up at 15.0. P2, P5 Wizards stand at 26.3 and 26.5 **and stay there** |
| 234, 235 | Archers | arrows leave; **246 and 247 hit, 50 each** |
| 252, 253 | Archers | over; rests 120 and 77; walk up |
| 272 | P0 Fighter | stands at 3.8; the other still walks up |
| 279, 282 | Archers | at 19.9: turn away and run, until 347 and 320; one of them walks up again |
| 283 | Fighters | at 3.6 and 6.2: choose the leap when the hero can be hit again; clip at 284, **317 both hit, 50 each** |

*Round 5*

| Tick | Who | What |
| --- | --- | --- |
| 105 | all six | in the fight |
| 107 | P1 Basher | charge from 26.7: 37 ticks of wind-up; runs from 144, length 20.0 |
| 107, 108 | P2, P3 Bone Throwers | choose the bone; leave at 148 and 149, **hit at 160 and 161**, 25 each |
| 107, 116 | P4, P0 Elites | chose the charge, must wait; walk up at 7.6 |
| 107 | P5 Basher | runs up at 23.6 |
| 149 | P5 Basher | at 11.4: blow; clip at 167 from 4.4; **187 hits, 25** |
| 178, 207 | P4, P0 Elites | stand at 17.6 and 13.4, then circle at 4.0 |
| 189 | P1 Basher | the charge ends short at 5.1, no blow; stands |
| 224, 244 | P1 Basher | blow clip; hit, 25; from 284 runs back to 3.9 |
| 284, 321 | P4 Elite | charge from 17.1; runs after 37 ticks |

### M15. Tests

| No. | Setup | Expect |
| --- | --- | --- |
| 1 | Round 1, hero does nothing after the line | all wake on one tick; Rogue in the fight 57 ticks before the rest |
| 2 | Bandit alone, hero stands | walks 0.210 per tick; no blow sooner than tick 60; between two attacks 2.3 to 4.1 s |
| 3 | Bandit's slash ready, hit him once | slash clip begins within 10 ticks in 94 of 100 cases |
| 4 | Fighter, hit him once | flinches the whole 65 ticks, slides 5.7 |
| 5 | Any blow, step aside after s | the enemy does not turn after you |
| 6 | Shield up against Rogue's three cuts | three hits of 10 before armour, not lowered by the shield; the hero shows his block; the clip plays on, free at s + 82 |
| 7 | Hero with first sword and first armour | never two of Bandit, Thug, Thief, Rogue in a new attack at the same time (an attack that already runs goes on) |
| 8 | Hero runs in a circle, round 4 | the Fighters never strike |
| 9 | Round 4, hero stays in the middle | no Wizard shoots |
| 10 | Thug seizes the hero | no other enemy chooses until the hero is up |
| 11 | Drackonack circles, 50 times | about half to each side; the picture to its own left is the mirrored one |
| 12 | Spearman's jab at a hero who stands still on flat ground | misses mostly |
| 13 | Raise a Fighter after all Wizards, Archers and the other Fighter fell once | round is won when the sixth falls the first time, though one stands |
| 14 | Lose round 1 with P0 dead, try again | P0's place empty, five in the opening |
| 15 | Round 2, walk without stopping | no shell hits in flight; patches burn behind you |
| 16 | Shield up against a Drackonack's bite | the bite clip plays to its end, free at k + 30, it is not thrown back |
| 17 | Shield up against the Bone Thrower's club | "stopped" clip 26, 65 ticks, 6.3 back; free at s + 87 |
| 18 | Thief whose last normal choice was the shot, hit him when the steal run is ready | a short twitch: the flinch breaks off, a step or two, then a rest |
| 19 | Skeleton Archer alone, hero stands | walks up, and in about half of the cases turns at 20 and runs off |
| 20 | Roberta shoots at a Thief 20 times | dodges to the left and to the right about evenly |
| 21 | Enemy walks at 20 away, hero steps so that the way is 90 degrees off | 77, 66, 55, 45 degrees left after ticks 1 to 4 when the two are in different triangles |
| 22 | Bandit's swing misses | over at s + 74 all the same, then a rest of 60 to 180 |

### M16. Open points

- The table of courses is from a model (M0). Default if unresolved: compare the kind of course and the ranges, not the single tick.
- Resolved: arrow, bolt and lob name a push in their data (1, 4, 1), but shots push nobody (High, from the game's own rule for a shot that touches the hero).
- Which gear a player really wears in the rounds. Default if unresolved: test with budgets 18, 30 and 39.

### M17. One card per kind, to hold against your own enemy

**First these ten rules. They are the ones most often wrong, and they hold for all cards.**

1. The body moves by the travel of the clip, every tick, at full speed from the first step. No speed value, no easing.
2. One approach gait at all distances. The slow walk is only for waiting in line.
3. Turning while walking is 0.3 near the hero, 0.19 farther off, and 0.1 when the goal lies outside the mesh, never at once (M1, rule 4).
4. From s on the facing is frozen, also in a charge and in its bite or blow. Only the cards' "turns" are exceptions.
5. The attack ends with its **clip**, hit or miss. Then come the rest and the wait.
6. The choice is rolled on every tick. The pauses come from the rest and the waits.
7. A flinch can be broken by a counter, rolled on every tick (Bandit, Thug, Thief, Rogue, Dark Ixi Archer, both Drackonacks). The others flinch to the end.
8. One defence roll per swing, then a pause (0 for some kinds). Tor's linked chain is one swing (M8).
9. The shield does not stop a charge. It stops standing blows, but not the grab, the three cuts and the three blows; the cuts and blows do full damage and go on as after any hit.
10. Way of moving: rush (stands and waits), circle (stands or goes round), hold (stands far off). M2 has the rules.

**How to read a card.** "Ticks" of a loop is one round of it; of a clip played once, the time until it is over. "Moves" is in units per second for a loop and the whole way for a clip played once; + is forward. "Turns": *walk* is rule 3, for a back-off with the face away from the point it steers for; *circle*, square across its way (M2), is 0.1 per tick beyond 26 degrees (0.19 when the point beside it lies in another triangle), else at once; a number is the share per tick; *no* is frozen. "Tries" gives the attacks in the order of trying: distance, facing within, chance, wait. All High but where M4 to M8 say otherwise.

#### Card 1. Bandit

Rush, band 3 to 6. Rest [60, 180]. Radius 2.0. Health 60. **Tries:** smash 0 to 15, 22.5, 20, [60, 120]; slash 0 to 6, 22.5, 50, [60, 120]; swing 0 to 10, 22.5, 75, [60, 180].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 29, 57 | 8 | +6.1 | no | clip over |
| Approach | 32, loop 32 | 8 | +12.60 | walk | nearer than "wants"; in an attack at 7 (slash 5) |
| Back-off | 11, loop 36 | 6 | -11.20 | walk | farther than "wants" |
| Stands | 30, loop 64 | 8 | 0 | 1.0 | band left, or a choice |
| Swing | 12, 73 | 8 | +1.6 | no | hit s + 28, free s + 74 |
| Slash | 14 at 1.25, 62 (after a hit 71) | 8 | +1.9 | no | hit s + 23, free s + 63 (72) |
| Smash wind-up, blow | 38, 13; then 37, 45 | 4; 4 | 0; +2.1 | no | hit blow + 4 to + 7, free blow + 46 |
| Stopped: swing, slash, smash | 33, 49; 34, 37; 35, 33 | 8 | -2.4; -4.2; -3.8 | no | clip over |
| Block; swing hits it | 19, 37, last pose held; 36, 29 | 8 | 0; -1.2 | as M8 | the swing is over; pause [30, 120] |
| Flinch | 20, 41 | 8 | 0 | at once, on the hit | clip over, or slash 25 of 101 per tick |
| Dies | 21, 77 | 8 | 0 | no | gone after 600 |

#### Card 2. Thug

Rush, band 3 to 6. Rest **0**. Radius 2.5. Health 120. **Tries:** grab 0 to 15, 22.5, 75, [120, 240]; smash 0 to 15, 22.5, 20, [60, 240]; empty attack 0 to 6, 22.5, 25, [60, 180]; swing 0 to 10, 22.5, 25, [60, 180].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out, approach, back-off | as the Bandit | 8, 8, 6 | as the Bandit | walk | grab starts at 6, the others at 7 |
| Stands | 30, loop 64 | 8 | 0 | **0.5** | as the Bandit |
| Grab | 16, seen 1 or 2 ticks | 6 | 0 | no | decided once, on s + 1 |
| Holds and throws | 18, 124 | 8 | 0 | no | throws s + 101, free s + 126 |
| Grab missed | 39, 136 | 4 | 0 | no | free s + 139 |
| Smash | 38, 13; then 37, 45 | 4; 4 | 0; +2.1 | no | hit blow + 4 to + 9, free blow + 46 |
| Empty attack | none | - | 0 | - | c + 2 |
| Swing | 12, 73 | 8 | +1.6 | no | hit s + 29, free s + 74 |
| Swing stopped | 13, 49 | 8 | -2.4 | no | clip over; the smash is over 2 ticks after the block |
| Block, flinch, dies | as the Bandit | 8 | as the Bandit | as the Bandit | counter: grab, 50 of 101 per tick |

#### Card 3. Thief

Circle, band 6 to 16. Rest [15, 120]. Radius 2.0. Health 50. **Tries:** steal run 5 to 20, 22.5, 50, [60, 120]; shot 5 to 50, 15, 50, [30, 120]; swipe 0 to 10, 22.5, 50, [30, 60].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 36, 57 | 4 | +11.1 | no | clip over |
| Approach | 7, loop 48 | 8 | +10.95 | walk | nearer than "wants" |
| Back-off | 6, loop 48 | 8 | -11.58 | walk | farther than "wants" |
| Circles left; right | 20; 21, loop 32 | 8 | 6.47; 6.58 sideways | circle | counter [60, 180], band, wall |
| Stands | 5, 89, last pose held | 8 | 0 | 0.9 | counter, band |
| Steal run | 10, loop 48 | 8 | +10.95 | 0.9 on c only | at 5: blow; or after 15 to 25 |
| Its blow | 33, 69 | 6 | 0 | no | hit k + 16, free k + 70 |
| Shot wind-up | 19, 57 | 8 | 0 | no | clip over |
| Throw | 9, 77 | 8 | +2.5 | 0.9 until it leaves | leaves s + 48, free s + 78 |
| Swipe | 8, 59 | 8 | +2.6 | no | hit s + 26, free s + 60 |
| Swipe stopped | 11, 41 | 8 | -5.3 | no | clip over |
| Dodge back; left; right | 15, 77; 16, 49; 17, 45 | 12; 8; 8 | -10.0; 10.7 sideways | no | clip over, pause 0 |
| Flinch | 25, 41 | 6 | -6.1 | at once | clip over, or steal run or swipe 25 |
| Dies | 24, 73 | 8 | 0 | no | gone after 600 |

#### Card 4. Rogue

Circle, band 6 to 20. Rest [15, 30]. Radius 2.0. Health 80. **Tries:** three cuts 5 to 15, 90, 25, 0; steal run 5 to 20, 22.5, 50, [60, 120]; swipe 0 to 10, 22.5, 50, [30, 60].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | none | - | - | - | fights at once |
| Approach | 40, loop 40 | 4 | +10.90 | walk | nearer than "wants" |
| Back-off | 4, 45, last pose held | 8 | -6.26, then a glide at -12.5 | walk | farther than "wants" |
| Circles; stands | as the Thief | 8 | as the Thief | circle; 0.9 | as the Thief |
| Three cuts | 38, 81 | 4 | +3.8 | no | hits s + 17, 41, 61; free s + 82 |
| Steal run | 40, loop 40 | 4 | +10.90 | 0.9 on c only | at 5: blow; or after 15 to 25 |
| Its blow | 39, 81 | 4 | +6.6 | no | hit k + 38, free k + 82 |
| Swipe | 8, 59 | 8 | +2.6 | no | hit s + 26, free s + 60; stopped: 2 ticks after |
| Dodges | as the Thief | 12; 8; 8 | as the Thief | no | clip over, pause 0 |
| Flinch | 3, 53 | 8 | -2.8 | at once | clip over, or three cuts or swipe 25 |
| Dies | 24, 73 | 8 | 0 | no | gone after 600 |

#### Card 5. Dark Ixi Spearman

Circle, band 10 to 20. Rest [30, 180]. Radius 2.0. Health 170. **Tries:** lunge 0 to 50, 15, 25, [60, 120]; jab 0 to 10, 22.5, 25, [30, 60].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 25, 77 | 4 | 0 | no | clip over |
| Approach | 22, loop 44 | 6 | **+5.67** | walk | nearer than "wants" |
| Back-off | 29, loop 44 | 6 | -9.56 | walk | farther than "wants" |
| Circles left; right | 27; 28, loop 44 | 8 | 5.67 sideways | circle | counter, band, wall |
| Stands | 31, loop 56 | 8 | 0 | 1.0 | counter, band |
| Lunge | 6, loop 28 | 4 | **+20.0** | 1.0 on c only | at 5: blow; or after 10 to 50 |
| Its blow | 4, 85 | 2 | +0.6 | no | hit k + 28, free k + 86 |
| Jab | 0, 57 | 2 | +3.4 | **1.0 all the time** | window s + 20 to + 39, free s + 58 |
| Jab stopped | 2, 9 | 2 | -1.0 | no | clip over |
| Block; swing hits it | 8, loop 60; 5, 25 | 6; 2 | 0; -2.0 | as M8 | swing over; pause [60, 240] |
| Dodge back; left; right | 12, 61; 23, 69; 24, 69 | 2; 3; 3 | -7.4; 4.8; 4.6 sideways | no | clip over; pause [60, 240] |
| Flinch | 11, 49 | **1** | -2.9 | at once | clip over, no counter |
| Dies | 10, 108 | 4 | -1.7 | no | gone after 360 |

#### Card 6. Dark Ixi Archer

Hold, band 10 to 40. Rest [30, 120]. Radius 1.5. Health 200. Never waits in line. **Tries:** burning lob 0 to 80, 90, 50, [60, 240].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 10, 77 | 4 | 0 | no | clip over |
| Approach | 22, loop 44 | 6 | **+5.00** | walk | nearer than "wants" |
| Back-off | 12, loop 64 | 2 | -6.93 | walk | farther than "wants" |
| Stands | 0, loop 80 | 6 | 0 | 0.25, then 1.0 | band |
| Lob wind-up | 10, 77 | 4 | 0 | no | clip over |
| Throw | 2, 33 | 4 | 0 | 1.0 until it leaves | leaves c + 86, free c + 112 |
| Dodge back; left; right | 12, 63; 6, 69; 7, 69 | 2 | -7.4; 4.8; 4.6 sideways | no | clip over; pause [60, 120] |
| Flinch | 25, 49 | **1** | -3.0 | at once | clip over, or lob 25 |
| Dies | 24, 53 | 4 | 0 | no | gone after 360 |

#### Card 7. Drackonack

Circle, band 4 to 10. Rest [15, 30]. Radius 1.5. Health 55. **Tries:** slow run 0 to 15, 15, 50 (25 when the hero does not look away), [240, 420]; fast run 0 to 10, 15, 25 (12), [240, 420].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 1, 85 | 2 | +0.6 | no | clip over |
| Approach | 21, loop 48 | 4 | **+26.49** | walk | nearer than "wants" |
| Back-off | 32, loop 32 | 4 | -7.50 | walk | farther than "wants" |
| Circles right; left | 27; 27 **mirrored**, loop 32 | 4 | 7.50 sideways | circle | counter, band, wall |
| Stands | 0, loop 64 (two ticks per key) | 4 | 0 | 1.0 | counter, band |
| Slow run; fast run | 35 at 0.8; at 1.0 | 4 | +24.3; +30.4 | 1.0 on c only | at 5: bite; or after 5 to 15 |
| Bite | 19, 29 | 1 | +0.9 | no | hit k + 4, free k + 30, **shield or not** |
| Dodge back; right; left | 8, 89; 10, 33; 10 mirrored, 33 | 3 | **-19.8**; 8.1 sideways | no | clip over, pause 0 |
| Flinch | 31, 53 | **1** | -8.4 | at once | clip over, or slow run 30 |
| Dies | 9, 85 | 2 | -6.0 | no | gone after 300 |

#### Card 8. Giant Drackonack

Rush, band 5 to 15. Rest [15, 30]. Radius 3.5. Health 300. Weighs 12. **Tries:** slow run 0 to 25, 15, 50, [60, 120]; fast run 0 to 10, 15, 25, [30, 120].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 1, 85 | 2 | +0.6 | no | clip over |
| Approach | 34, loop 40 | 4 | +13.79 | walk | nearer than "wants" |
| Back-off | 37, loop 40 | 4 | -13.79 | walk | farther than "wants" |
| Stands | 33, loop 88 | 4 | 0 | **0.5** | band |
| Slow run; fast run | 34 at 0.8; at 1.0 | 4 | +11.0; +13.8 | **0.5 on c only** | at 5: bite; or after 5 to 15 |
| Bite | 19, 29 | 1 | +0.9 | no | hit k + 6, free k + 30, shield or not |
| Dodge back; right; left | 37, 39; 10, 33; 10 mirrored, 33 | 4; 3; 3 | -9.0; 8.1 sideways | no | clip over, pause 0 |
| Flinch | 36, 33 | **1** | -3.7 | at once | clip over, or slow run 60 |
| Dies | 9, 85 | 2 | -6.0 | no | gone after 420 |

#### Card 9. Skeleton Fighter

Rush, band 3.5 to 5. Rest [15, 30]. Radius 2.0. Health 75. **Tries:** leap 0 to 10, 90, 100, 180; cut 1 0 to 10, 45, 40, [60, 180]; cut 0 0 to 10, 45, 60, [30, 180].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 10, **180** | 2 | 0 | no | clip over |
| Approach | 24, loop 44 | 7 | +15.01 | walk | nearer than "wants"; for a cut at 7 |
| Back-off | 12, loop 40 | 6 | **-17.45** | walk | farther than "wants" |
| Stands | 19, 124, last pose held | 4 | 0 | 1.0 | band |
| Leap | 21 at 0.7 until it hits, about 75 | 3 | **+9.6**, most of it after tick 28 | no | hit s + 33 to + 38, free s + 63 to 65; missed s + 75 |
| Cut 1 | 3, 65 | 2 | +5.5 | no | hit s + 29, free s + 66 |
| Cut 0 | 4, 53 | 2 | +3.5 | no | hit s + 40, free s + 54 |
| Any of them stopped | 22, 57 | 2 | **-11.1** | no | clip over, or cut 1 while L1 is held |
| Block; swing hits it | 23, loop 64; 28, 21 | 8; 2 | 0; -1.7 | as M8 | swing over, may answer with cut 0; pause [45, 90] |
| Flinch | 1, **65** | 2 | -5.7 | at once | clip over, no counter |
| Dies | 13, 110 | 4 | 0 | no | lies, may get up (M10) |

#### Card 10. Skeleton Archer

Hold, band 15 to 25, runs away below 20. Rest [30, 120]. Radius 2.0. Health 50. Never waits in line. **Tries:** arrow 0 to 75, 90, 75, [30, 60].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 10, **180** | 2 | 0 | no | clip over |
| Approach | 24, loop 44 | 7 | +15.01 | walk | nearer than "wants", or below 20: runs away |
| Runs away | 24, back to the hero | 7 | +15.01 | walk | drawn distance, 20 to 30 |
| Stands | 20, 140, last pose held | 4 | 0 | 0.25, then 1.0 | band |
| Shot | 9 at 0.8, about 68 | 4 | 0 | 1.0 until it leaves | leaves s + 50, free s + 68 |
| Dodge; left; right | 33, 85; 7, 49; 8, 57 | 2; 4; 4 | 0; 6.0; 6.1 sideways | no | clip over; pause [30, 120] |
| Flinch | 1, **65** | 2 | -5.7 | at once | clip over, no counter |
| Dies | 13, 110 | 4 | 0 | no | lies, may get up |

#### Card 11. Skeleton Wizard

As the Archer, with these differences. Band 15 to 30, run-away distance 20 to 40. Rest [30, 180]. Health 100. Weighs 12. **Tries:** bolt 0 to **25**, 90, 100, [30, 60]. So it does nothing to a hero in the middle, 26 away.

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Stands | 25, loop 88 | 8 | 0 | 0.25, then 1.0 | band |
| Shot | 9 at 1.5, about 43 | 4 | 0 | 1.0 until it leaves | leaves s + 27, free s + 44 |
| Raises a dead one | spell, 57 | - | 0 | - | spell leaves at 40 |
| Dodge | 27, 65 | 2 | 0 | no | clip over; pause [30, 60] |
| Dies | 13, 110 | 4 | 0 | no | gone after 320 |

#### Card 12. Werelupe Elite

Circle, band 10 to 20. Rest [15, 60]. Radius 1.175. Health 110. Weighs 12. **Tries:** three blows 0 to 10, 45, 40, [30, 120]; charge 10 to 50, 15, 25, [60, 120]; blow 0 to 10, 22.5, 60, [30, 60].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Comes out | 33, 104 | 10 | 0 | no | clip over |
| Approach | 0, loop 44 | 8 | **+7.56** | walk | nearer than "wants"; for a blow at 5 |
| Back-off | 11, loop 32 | 8 | **-23.58** | walk | farther than "wants" |
| Circles left; right | 12; 13, loop 40 | 8 | 4.04 sideways | circle | counter, band, wall |
| Stands | 24, loop 72 | 6 | 0 | 1.0 | counter, band |
| Three blows | 7, 108 | 8 | **+12.4** | no | hits s + 29, 53, 77; free s + 109 |
| Charge wind-up | 27, 37 | 6 | +0.9 | **1.0 on each tick** | clip over |
| Charge run | 41, loop 32 | 8 | +28.1 | no | at 3.5: blow; or after 10 to 50 |
| Its blow | 28, 25 | 5 | +3.1 | no | hit k + 4, free k + 26, shield or not |
| Blow | 8, 57 | 6 | +4.3 | no | hit s + 20, free s + 58 |
| Blow stopped | 26, 65 | 6 | -6.3 | no | free s + 87 |
| Block; swing hits it | 10, loop 60; 42, 33 | 6; 1 | 0; -0.8 | as M8 | swing over, may answer with the blow; pause [60, 240] |
| Dodge back; left; right | 11, 31; 29, 49; 29 mirrored, 49 | 8 | -12.2; 6.0 sideways | no | clip over; pause [60, 240] |
| Flinch | 4, 33 | 8 | -3.5 | at once | clip over, no counter |
| Dies | 3, 77 | 8 | 0 | no | gone after 300 |

#### Card 13. Werelupe Basher

As the Elite, with these differences. Rush, band 3.5 to 5. Rest [15, 30]. Health 75. Weighs 8. **Tries:** charge 20 to 50, 15, 50, [30, 120]; blow 0 to 12, 22.5, 50, [30, 60]. No three blows, no circling.

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Approach | **9**, loop 32 | 6 | **+23.58** | walk | nearer than "wants"; for a blow at 5 |
| Stands | 24, loop 72 | 6 | 0 | **0.9** | band |
| Charge | as the Elite | 6; 8; 5 | as the Elite | 0.9 in the wind-up | at **5**: blow |
| Defence | block clip 10 | 6 | 0 | as M8 | pause [120, 240]; dodges only shots |

#### Card 14. Werelupe Bone Thrower

As the Elite, with these differences. Hold, band 10 to 50. Rest [30, 120]. Health 85. Weighs 8. Never waits in line. **Tries:** bone 10 to 75, 90, 50, [60, 240]; club 0 to 12, 22.5, 85, [30, 60].

| State | Clip, ticks | Fade | Moves | Turns | Ends |
| --- | --- | --- | --- | --- | --- |
| Approach | **9**, loop 32 | 6 | +23.58 | walk | only from beyond 50; for the club at 5 |
| Stands | 24, loop 72 | 6 | 0 | 0.25, then 0.9 | band |
| Bone | 2, 65 | 8 | 0 | 0.9 until it leaves | leaves s + 40, free s + 66 |
| Club | 8, 57 | 6 | +4.3 | no | hit s + 20, free s + 58; stopped s + 87 |
| Defence | block clip 10 | 6 | 0 | as M8 | pause [60, 120]; dodges only shots |

## Part E: Money District roads, Library, Treasury (steps 4.11 to 4.17)

### E0. Scope and how to read this

This part covers the Money District as far as the way to the Treasury needs it (pack 1358, world 159), the Library (pack 1414, world 180) and the whole Treasury (pack 1397, world 173). The frame of the city, its loading and its shops are in part C.

Positions are (x, y, z) with y up, in the pack named. One tick is 1/60 s. North is +z, east is +x. "Flag" with a number is a story flag and is saved. "Mark" is a private word of the level script: clear at every load, never saved. "Record n" is entry (locator) record n of the pack; a hero placed on a record stands at once on the ground below it and takes its facing. "Shown" and "hidden" speak of world objects: a hidden object has no walls and no floor either. Every statement is High unless it carries another level.

General rules are in: triggers SPEC-0028 "Trigger pass: who is tested, where, and when"; doors SPEC-0006; script waits, fades and calls SPEC-0030; script cameras SPEC-0027 "Scripted cameras"; hero holds SPEC-0052 "Control locks"; blocks SPEC-0048 "Movable blocks" and SPEC-0033 "4A.2 Push and pull a block"; death SPEC-0055; save SPEC-0025; minions SPEC-0064.

### E1. The route as a checklist

| Step | Pack | What the player does | Needs | Sets |
| --- | --- | --- | --- | --- |
| 4.11a | 1358 | From the hub side walk to the Library's ground door (door 4) | - | - |
| 4.11b | 1414 | Cross the hall from the south door to the upper east door | - | - |
| 4.12 | 1358 | Follow the raised roads to the upper Treasury door (door 2) | arrival by the Library's upper door | 348 |
| 4.13a | 1397 | Push block 0 four steps south into the doorway | 687 off | 687 |
| 4.13b | 1397 | Climb out of the start room; wheel lever 1, then wheel lever 2 | 687 | 698, with lever 2; 21 coins |
| 4.14 | 1397 | Buttons 1, 3 and 6, any order | third maze layout | 699 |
| 4.15 | 1397 | Statues: 0, 3, 2 and 1 pulls; then the check lever | grate gone (699) | 700 |
| 4.16 | 1397 | Block 3 on plate 11, block 1 on plate 10, block 2 on plate 9 | 700 (the way) | nothing |
| 4.17 | 1397 | Walk to the end of the hall, take the coins, walk on | three lifts up | 102, 349 |

### E2. Seven engine rules this part leans on

1. **Waits.** A script wait of t seconds is 60 t ticks, cut to a whole number: 0.2 gives 12, 0.4 gives 24, 0.5 gives 30, 0.6 gives 36, 0.8 gives 48. A fade has the same count; a routine that waits for a fade out goes on one tick later still (31 for 0.5 s; part I, I5). The tick tables of this part leave that one tick out, so each waited fade out in them makes the later rows one tick later.
2. **A script camera holds the hero.** While a script camera is running, every update puts a hero who is in a free state back into the hold state. So a lever animation that "gives control back at its end" does not free him once the camera has started. He is free when the script asks for the normal camera with release, or when it asks for control back and the script camera has ended. A held hero cannot be hit.
3. **Triggers.** A trigger volume is tested each tick and starts its routine only when no routine of that same volume is still running. A volume that asks for an entering hero fires on the first tick of the contact only. The wheel levers, buttons, statue levers and the check lever do not ask who touches them: a shot of the hero inside the volume and a fresh Square on the same tick work them from afar, and the hero is put in front of them (part I, I3.8).
4. **A block fires a volume** while it is moving and on the tick its move ends. A block that has come to rest goes on touching the last volume it hit, on every tick, until its next move starts; at the volumes of this part that changes nothing, because each is used up by then. A block taken out of play fires nothing. The hit test: the block's centre comes within 0.6 S (2.954) of the box's footprint, and the block's top is above the box's bottom. S is the block's side, 4.9234. The volumes offered to the block are those listed in the ground cell **the selected hero stands in**. In the Treasury all the right grips satisfy this.
5. **Blocks move in whole steps** of L = S/2 = 2.4617 along x or z. A push or pull goes away from or toward the hero; a side move goes across him. One held step takes Tor 43 ticks (push), 51 (pull) or 39 (side); Roberta 41, 41 or 33. A scene that holds the hero does not stop a step that has begun.
6. **Death.** On ordinary ground the living partner takes over on the spot. Nothing in the world is reset: blocks, plates, levers and marks stay. When both are down, or the hero dies on deadly ground without a return record (all the pits of the last hall), the game is over and Continue loads the last save.
7. **After a load of a save** the hero stands at the save point, the world is built from the flags alone, and arrival values are gone.

### E3. Pack 1358, Money District

#### E3.1 Doors and landing places

The prompt is "Enter" and wants a fresh Square. Every door routine waits 180 ticks after it has asked for the load.

| Door | Opening (x; y; z) | Leads to | Condition | Value posted |
| --- | --- | --- | --- | --- |
| 0 | -291.7 to -288.7; 0.1 to 7.8; 106.9 to 109.9 (slanted) | Potion shop 1417 | 102, else message line 0 | see part C |
| 1 | -365.8 to -363.7; 0.1 to 6.4; 324.3 to 326.4 (slanted) | Mote shop 1421 | 102, else line 0 | see part C |
| 2 | x -529.57; 29.06 to 37.45; -2.80 to 1.61 | Treasury, upper | none; sets 348 | 40 |
| 3 | -261.7 to -250.2; 19.2 to 35.2; -194.5 to -183.4 (slanted) | Library, upper | none | 10 |
| 4 | -344.0 to -339.4; 0.9 to 19.9; -205.8 to -201.1 (slanted) | Library, ground | none | 50 |
| 5 | x -529.37; 7.66 to 16.05; -2.80 to 1.61 | Treasury, lower | 695, else line 0 | 60 |

| Value found on arrival | Record | Place | Facing |
| --- | --- | --- | --- |
| 10 (Library, upper) | 2 | (-254.05, 26.12, -186.92), on the raised roads | (0.69, 0, 0.73) |
| 20 (Potion shop) | 3 | (-291.52, 2.46, 109.77) | (-0.68, 0, 0.74) |
| 30 (Mote shop) | 4 | (-363.79, 1.33, 324.31) | (0.70, 0, -0.72) |
| 40 (Treasury, upper) | 5 | (-527.25, 32.35, -0.73), on the slab | +x |
| 50 (Library, ground) | 6 | (-341.71, 10.37, -203.43) | (-0.72, 0, 0.69) |
| 60 (Treasury, lower) | 77 | (-527.25, 8.17, -0.73) | +x |

With a value posted the camera is set to distance 15, angle 0: in front of the hero, looking back at his face (part C, C0, rule 6; High). Without one (walking in from the hub, or a load) nobody is moved and the camera is left alone.

**Save point.** (-526.35, 30.42, -9.81), on the raised slab next to door 2. This is the save to make before the Treasury. After loading it the hero stands on the slab, so the raised roads need not be walked again.

#### E3.2 The raised roads

The upper Treasury door stands on a slab: floor 29.56, x -532 to -519, z -20 to 19. No ground route, climb or jump leads up to the slab from the street. The network joins only at the balcony of Library door 3.

- From record 2 follow roads between y 21 and 25 westward, about 480 units, with four hops over gaps. One hop is near (-261, -170), close to the start.
- At the slab's east side lie two bouncing surfaces, both sagging in the middle like a hammock, z -30 to 29. The first, coming from the road, is the bridge piece: x -503.2 to -493.7, height 21.9 at z 0, 23 to 24 at z 10 and -10, about 37 at the ends. The second is the arched strip: x -515.6 to -509.3, height 23.4 at z 0, 24.3 at z 8 and -8, 25 at z 12 and -12, about 37 at the ends. Their ground kind is 17.
- **The bounce** starts only when the hero comes down on such ground out of the air (SPEC-0033, Behavior 10). Walking onto it does nothing: the road's end (20.4 at x -492) joins the first piece as a step that can be walked up, so the player has to jump once. With the stick centred until he is off the ground, a bounce carries the feet 7.68 above the point of landing, 37 ticks after the launch; if the stick is pushed only then, he is still 7.6 up after 3 units and 6.3 after 5. With the stick held away from the camera **through** the bounce the push follows the camera's downward look and takes about 0.9 off the rise (camera at its usual 0.2 radians): 5 units along, 6.4 up; 7 units, 6.8 (the top); 10 units, 6.1; 12 units, 5.0.
- **First gap**, piece to strip: 6.1 wide, and the strip is 1.5 higher. One bounce clears it with much to spare.
- **Second gap**, strip to slab: 2.4 to 5 wide. The slab has a raised rim: 31.06, against 29.56 for its floor. A normal jump (3.2) does not reach it. From the middle of the strip the rim is 7.6 up: only a bounce with the stick centred at first gets there, by hardly 0.05, and with the stick held the feet stay 0.8 below it. From z 8 or -8 the rim is 6.8 to 6.9 up: just level with a bounce with the stick held, 0.8 to 0.9 below one with the stick centred at first. From z 12 or -12 it is 5.8 to 6.1 up, and both clear it. So the hero should bounce well away from the middle. (High for the heights and the arc; Medium-High for the crossing, computed without the walls.)
- Falling off costs only the way back: the street below is ordinary ground, and the hero must go through the Library again.

From the foot of the north ramp of the hub, (-136, 70.5), to door 4 it is about 480 units over the street. The foot of the south ramp, (-136, -70.5), is nearer to that door: about 245 units in a straight line.

#### E3.3 The enemies while flag 102 is off

Set 0 (region 1359) is chosen once, at the load. Fourteen minions, all hidden and all facing +z. Each belongs to one of five alarm groups. When one member has come out and starts to fight (a Wizard needs 117 ticks for that, a Magician 90, a Brute 78), the others of its group hear it 0 to 46 ticks later (part H, H3 path C and H9). "Notice" is the distance at which this one wakes by itself; it is multiplied by a factor for the hero's gait, 0.7 standing to 1.75 running. 0 means it wakes only with its group.

| Group | Entity | Kind (variant) | Place | Notice |
| --- | --- | --- | --- | --- |
| 1 | 1 | Brute (1) | (-265.6, 0, -68.7) | 0 |
| 1 | 2 | Brute (4) | (-216.6, 0, -75.3) | 0 |
| 1 | 3 | Wizard (3) | (-243.4, 0, -102.7) | 10 |
| 2 | 4 | Archer (9) | (-222.0, 0, 125.9) | 0 |
| 2 | 5 | Archer (7) | (-238.7, 0, 111.9) | 0 |
| 2 | 6 | Wizard (2) | (-215.4, 0.06, 104.8) | 10 |
| 3 | 7 | Archer (9) | (-309.3, 0, 250.4) | 0 |
| 3 | 8 | Archer (7) | (-351.9, -0.9, 282.4) | 0 |
| 3 | 9 | Wizard (2) | (-349.4, 18.46, 256.8) | 15 |
| 4 | 10 | Magician (2) | (-396.1, 0, -19.2) | 20 |
| 4 | 11 | Archer (7) | (-395.6, 22.33, 16.8) | 0 |
| 5 | 12 | Magician (1) | (-432.0, 0, -207.9) | 15 |
| 5 | 13 | Brute (4) | (-397.0, 0, -179.8) | 15 |
| 5 | 14 | Magician (5) | (-396.2, 0, -143.9) | 15 |

There is no wave, no gate and no kill count. The player may run past all of them. The Wizards, Archers and Magicians have no flying mesh in this pack: they shoot from the spot, never follow and never back away, and all but the Archers and Magician 14 soon hide again (part H, H5). How each kind fights: SPEC-0064 "Minion Brute", "Minion Wizard", "Minion Magician", "Minion Archer" and "Shared rules for the hidden-start kinds".

#### E3.4 After flag 102

Sections E3.1, E3.3 and E3.4 are the full tables for this district. How the two sets are split across the line x + z = -230, and why Tilbar cannot be reached, is in part C, section C12.2.

The change takes effect at the next load of the pack, which is the walk out of the Treasury. Set 1 loads at once: Pedaleus (entity 16) at (-396.0, 0, 11.9), Dolon (17) at (-515.3, 6.9, 12.0) and a petpet (15). A second place holds set 2 or set 3, chosen by the last of two large volumes the hero entered:

| Volume | Corners (x, z) | Set | Who |
| --- | --- | --- | --- |
| 3 | (-517, 294), (-409, 404), (-117, 115), (-225, 5) | 2 | Claudius (18) at (-431.0, 0, 340.0), Centurius (19) at (-438.2, 0, -223.7) |
| 4 | (-817, -9), (-525, 287), (-89, -144), (-382, -439) | 3 | Postmaster Tilbar (20) at (-239.7, 0.06, 149.9), Adale (21) at (-229.5, 0.06, -101.1) |

Rules: the hero must enter (first tick of a contact), 102 must be on, and the wanted set must differ from the one loaded. Then the place is emptied and the new set loaded. Until a volume has been entered none of the four is there. Centurius (set 2) stands inside volume 4, and Tilbar (set 3) inside volume 3. So a person can vanish while the hero walks up to him. That is the original's behaviour; copy it.

Prize wheel, greeting and deliveries: SPEC-0059 sections 2 and 7. The wheel and Adale's greeting work only when 102 was on at the load.

#### E3.5 Things to find

Signs with the prompt "Examine": (-357.8, 1.6, 305.7) shows line 2 and (-302.7, 1.3, 97.6) shows line 4. A third volume of the same size at (-236.9, 1.4, 141.8) does nothing. Dig sites (SPEC-0051 "Treasure pieces and the dig"), spheres of radius 4: (-385.0, 0, 350.5) gives 1,676 Neopoints; (-376.1, 0, -257.0) gives item 173. A Starry Negg (item 154) lies on the slab at (-526.0, 29.9, 10.5).

### E4. Pack 1414, Library

**Doors.**

| Door | Opening | Leads to | Value |
| --- | --- | --- | --- |
| 0, south | z 114.80; x -5.1 to 5.1; y -0.5 to 16.4 | 1358 door 4 side | 50 |
| 1, upper east | x 161.70; z -5.1 to 5.1; y 28.5 to 45.3 | 1358 raised roads | 10 |

The prompt is "Enter" and wants a fresh Square; the load is asked for at once, without the wait of 180 ticks that pack 1358 has. Neither tests a flag. Both work in both directions from the first visit.

**Landing.** Value 50: record 13, (0, 1.185, 110.57), facing -z. Value 10: record 12, (159.26, 30.84, 0), facing -x. With a value the camera is set to distance 5. There is no save point.

**The walk.** South door to upper east door is about 330 units over floor, ramps and stairs. No jump is needed. There is no lock and no fight that must be won.

**Script, 102 off.** At the load set 0 (region 1415) is chosen. A thread then waits 180 ticks, makes entities 0 and 1 hostile and then visible, and asks for the normal camera at distance 15 with release. That call puts the camera 15 **in front of the hero**, looking back at his face (angle 0), wherever he is and wherever it stood, about 3 s after arrival. If he is walking, the picture jumps round and the stick then leads him the other way (High for the call, Medium-High for the look). It also puts him in the free state even in the middle of a move.

From that tick on the two Artillery are drawn and can be hit. But "hostile" is ordered before "visible", so it does not start their fight: it only alerts them, and each fights after it has passed its own notice test (part H, H3 path D and H8). There is no fixed tick for the first shell.

| Entity | Kind (variant) | Place | Start |
| --- | --- | --- | --- |
| 0 | Artillery (5, curse) | (-69.6, 0, 2.5) | wanders within 50 |
| 1 | Artillery (0, fire) | (78.7, 0, 0.2) | wanders within 50 |
| 2 | Warrior (0) | (93.4, 0.27, -9.3) facing -x | sentry |
| 3 | Warrior (0) | (-122.5, 4.56, -0.6) facing +x | sentry |
| 4 | Archer (12) | (28.2, 0.27, -16.7) | wanders within 100 |
| 5 | Archer (12) | (-24.7, 0.27, -16.2) | wanders within 100 |

No alarm groups: each notices the hero for itself. Guides: SPEC-0064 "Minion Artillery", "Minion Warrior", "Minion Archer".

**Script, 102 on.** Set 1 (region 1416) and the camera at distance 15 at once, without the 180 ticks. Luckett (6) at (53.0, 0, -13.8), Balbinius (7) at (-84, 11, -58.7), Farrah (8) at (-83.5, 11, 59.6), Alastor (9) at (83.6, 0, 59.2), a petpet (10). Lines: Luckett says 0 first and then goes round 1 to 5; Alastor goes round 6 to 8, Balbinius 9 to 11, Farrah 12 to 14. Walks: SPEC-0041, section on pack 1414.

**The 14 books.** They can be read on every visit, with 102 off or on, during the fight too; no flag is tested. Each is an upright cylinder of radius 2.5 and length 8.191, standing on the point given. While the hero is inside, the caption is "Read Book"; a fresh Square opens the reader (SPEC-0035, section 6.1; the volumes: SPEC-0028, section 13). The number is the book value; the text shown is the book record at the number minus 1 (SPEC-0024). High.

| Book value | Base (x, y, z) | Book value | Base (x, y, z) |
| --- | --- | --- | --- |
| 41 | (20.46, 0.61, -85.39) | 48 | (64.65, 23.57, 100.20) |
| 42 | (23.64, 23.57, -85.39) | 49 | (-64.54, 23.57, 100.20) |
| 43 | (-24.05, 23.57, -85.39) | 50 | (-65.31, 10.75, 72.72) |
| 44 | (-64.71, 23.57, -75.70) | 51 | (-103.99, 23.57, 60.33) |
| 45 | (64.62, 23.57, -75.70) | 52 | (-129.18, 23.57, -60.32) |
| 46 | (128.00, 23.57, -60.21) | 69 | (-83.68, 11.14, -60.30) |
| 47 | (104.20, 23.57, 60.41) | 70 | (-0.03, 0.61, 35.93) |

Book 70 lies on a solid round stand in the middle of the hall: base (0, 0.61, 35.7), radius 0.83, height 2.1. The hero reads it from beside the stand.

A second petpet stands at (52, 11, 40) on every visit. It shares its kill memory with entity 0 of set 0 (SPEC-0006).

### E5. Pack 1397, Treasury: the place

#### E5.1 In and out

| Door | Opening | Rule |
| --- | --- | --- |
| 0, upper | x 0.76; y 16.07 to 21.44; z -1.84 to 1.84 | to 1358 with value 40 |
| 1, floor | x 1.39; y 0.24 to 9.67; z -2.41 to 2.41 | sets 695, then to 1358 with value 60 |

| Value on arrival | Record | Place |
| --- | --- | --- |
| 40 | 0 | (2.94, 17.29, 0) facing +x, on the upper ledge |
| 60 | 1 | (2.94, 1.24, 0) facing +x, on the floor |
| none | - | nobody is moved |

Both doors show the prompt "Enter", want a fresh Square and ask for the load at once. On every arrival, also after a load, the value is cleared and the normal camera is asked for at distance 15 with release.

**The ledge is one-way.** The upper ledge (height 16.0, x 0 to 26, z -15 to 15) has no stair. The hero has to drop: to the floor (about -0.6), or by a jump to one of the two landings (8.0, x 0 to 10, z 21 and beyond on either side). From the floor a ramp leads up to each landing (x 44 down to 10, z 21 to 27 and z -21 to -27, height 0 to 8), and from each landing a second ramp leads up to the ring walkway (x 10 to 38, z 33 to 39 and z -33 to -39, height 8 to 16). The ledge is 8.0 above the landings, more than a jump with a hang can reach (6.7), so door 0 cannot be used again in that visit; whoever wants to leave early uses door 1. (High for the heights, Medium-High that there is no other way up.)

Door 1 is the only thing that sets 695 and so opens the lower street door. **The walk out at the end of the Treasury does not set it.** A player who never used door 1 finds the lower street door still refusing after the Treasury is done.

**Save points.** (256.08, 1.67, 0), in the sunken court of the maze, and (377.73, -35.32, 9.94), at the head of the way down to the last hall.

#### E5.2 The rooms in order

| Room | Where | Closed by |
| --- | --- | --- |
| Start room with block 0 | x 0 to 150, floor about 0, ring walkway 16 | the climb needs the platform raised by the block scene |
| Maze hall | x 151 to 328, z -128 to 128, walls y 16.9 to 32.9 | three wall layouts |
| Button wall | z -140, x 80 to 116, y 16.9 | third layout |
| Grate | (342.3, 9.6, 0) | the three right buttons |
| Statue room | x 344 to 625, floor about -5 | the check lever's gate at its far side |
| Way down | (508, -34), a drop near (490, -20), to (400, -14) at -36 and a ramp to -50.1 | - |
| Last hall | x 342 to 432, z -81 to -325, floor -50.1 | three pits across its full width |

**What is drawn from where** (High for the table on the disc; rule: SPEC-0006, Binary grids). The rooms are drawn, and their flames and characters run, only from near by. From the start room: itself and the gantry behind the north doorway (z 42 and beyond, E6). From the gantry: those two and the maze hall. From the maze hall: gantry, maze and grate passage. From the grate passage: maze, passage and statue room. From the statue room: all from the gantry to the way down. From the way down: statue room, way down and last hall. From the last hall: itself and the way down. On a few small pieces, such as the raised stones of the two save points and the round pillar at (80, 19.7), everything counts as seen.

Flames, other placed effects, light on the characters and the repeated pieces of the maze hall: part J, J10.1 to J10.3.

#### E5.3 What the flags build at a load

| Flag | Off | On |
| --- | --- | --- |
| 687 | object 6 shown, platforms 0, 1 and 3 down, block 0 in place | object 7 shown, 0, 2 and 3 in end pose; block 0 is back at its start and can still be pushed, but the doorway is dead |
| 698 | maze layout 1 (object 45), both wheel levers ready | layout 3 (object 47), both levers down and dead |
| 699 | six buttons ready, grate object 8 and locks 9, 10 and 11 shown | six pressed buttons, no grate, no locks |
| 700 | statues at start angles, five levers ready | gate object 41 and object 48 in end pose, five levers down and dead, sparks on; the four statues (56 to 59) and centre piece 40 are not shown at all |
| 102 | three plates ready, three lifts down, object 35 shown | lifts up, blocks 1 to 3 gone from play, exit ready |

Everything that is not in this table starts afresh at every load: block places, the plates and lifts while 102 is off, statue angles, single buttons, the first wheel lever, the count of wrong buttons, uncollected coins. So:

- Leave or load between wheel lever 1 and 2: layout 1 again, lever 1 must be pulled again. A save made in the court in between is no trap: from the court the south stair leads to lever 1 in layout 1 (E7, Ways).
- Leave or load after two right buttons: all six buttons are up again.
- Leave or load in the last hall before the treasure: all three blocks and lifts start again.
- On a later visit with 102 on, the floor pieces that are shown by plates 11 and 10 are not shown. Nothing needs them, because the blocks are out of play.

Handlers are registered at every load, so a solved scene is dead only through its flag or mark.

#### E5.4 Threads that run all the time

| Thread | Work |
| --- | --- |
| Statues | each tick turns every statue 1 degree toward its count of quarter turns; moves the column 0.25 per tick toward its wanted depth, and gate 41 with it at the end |
| Followers | each tick, with 700 on, keeps object 48 at +10 and gate 41 at +25.1; keeps three groups of small effects on the lifts 29, 30 and 31 |
| Small effects | five groups; in each one effect at a time, 10 to 30 ticks, never the same one twice running. In its first round each group draws nothing, so its first effect comes 10 to 30 ticks after the load |
| Sparks | while on: once a second a count goes down; at 0 one random effect of thirteen draws for 5 to 30 ticks, then a pause of 1 to 3 s |
| Archer respawn | every 10 ticks, section E10.6 |

At the load archers 5, 6 and 7 are placed on records 77, 78 and 79.

**Archers 0 to 4 at the load.** Twice, once while the world is set up and once on the first update after it, the script takes archers 0 to 4 out of play for good. The call works only on a character who is in play at that moment; for the others it does nothing, not even a mark. What follows depends on where the hero stands:

| The hero arrives by | Archers 0 to 4 | Result |
| --- | --- | --- |
| door 0 or door 1 | more than 280 units away, not in play | the calls do nothing; they come into play later, as sentries, when the hero gets near |
| a loaded save at either save point | 56 to 215 units away and in view, so the first character pass has just brought them into play | all five are removed. They stay away for this load, **and from then on for the rest of that game**: the marks go into the kill memory when he leaves the pack or saves, and come back at every later load of it. Only a wrong button brings an archer back (0, 1 or 2), because that entry is forced, and it clears his mark until he is killed. 3 and 4 do not appear in the statue room again |

High for the calls, the distances and the order of the passes; Medium-High for the whole, which was not played. No more than six characters are in play at once; at both save points the five are the nearest.

### E6. Block 0 and the climb (4.13a)

Block 0 stands at (98.60, 16.00, 33.36) on the ring walkway. On the first tick of a visit with 687 off its height is searched again from far above, so it rests on the walkway at 16.00.

**Solution: four pushes south.** The hero stands north of the block. Centre z after each: 30.90, 28.44, 25.98, 23.52. The volume is x 92.27 to 105.01, y 16.82 to 26.82, z 14.62 to 22.44. It fires during the fourth push, when the centre passes z 25.39. The routine demands: fired by a block, first tick of the contact, 687 off. The hero's own body does nothing.

**Where block 0 can go** (centres; step 2.4617):

| z of the centre | x from - to |
| --- | --- |
| 45.67 | 101.06 - 108.45 |
| 43.21 | 98.60 - 110.91 |
| 40.75 | 96.14 - 150.29 |
| 38.29 to 30.90 | 93.68 - 150.29 |
| 28.44 | 96.14 - 150.29 |
| 25.98 to 18.59 | 96.14 - 103.52 and 137.99 - 150.29 |
| 16.13 to -25.72 | 137.99 - 150.29 |
| -28.18 | 88.75 - 150.29 |
| -30.64 to -40.49 | 41.98 - 150.29 |
| -42.95 | 46.90 - 59.21 and 98.60 - 110.91 |
| -45.41 | 49.36 - 59.21 and 101.06 - 110.91 |

Straight from the start: 4 north, 21 east, 6 south, 1 west. A wrong push is never fatal: every place can be left again, and leaving the pack puts the block back.

| Tick | What happens |
| --- | --- |
| 0 | hero held; fade to black 30, waited |
| 30 | behind the black picture block 0 is taken away (no longer drawn, no longer solid); camera 0; object 1 hidden, 2 shown, which is the same platform with a like block standing on it; fade in 30, not waited |
| 90 | cue 4 at record 72; platforms 0, 2 and 3 move at half speed, 145 ticks, waited |
| 235 | cue ended; object 7 shown, 6 hidden |
| 295 | 687 on; fade to black 30, waited |
| 325 | normal camera with release: hero free; fade in 30 |

Platform 0 rises from 10.6 to 18.0 (its step from 14.6 to 22.0).

**What the player sees: a balance.** Two platforms hang on one beam (object 3, only a picture). The block weighs the near one down and the far one goes up. High for all of this:
- *Before.* The near platform (object 1), x 92.6 to 104.8, z 14.6 to 24.7, lies level with the walkway, top 16.2. The walkway's own floor (object 6, 16.0) reaches out over the same place, so the block slides on without a step.
- *During.* The near platform goes down 7.7 with the block on it. That block is now part of object 2: x 96.6 to 101.0, z 17.5 to 21.9, solid on all sides, its flat top carries the hero.
- *After.* The near platform stays at 8.5, the block's top at 14.2. The walkway changes to object 7: it ends at z 24.7 to 26 there, and the place over the platform is open. A hero who steps off drops to 8.5; from there down to the floor, about 0. Object 0 on the other side carries him at 18.0 and 22.0.
- *After a load with 687 on* the balance hangs the same way with its block, and the loose block 0 is on the walkway again: two blocks are to be seen.

**The climb out.** From the arrival first down from the ledge and up the ramps to the ring walkway (E5.1); this is also the way to block 0. Then: ring walkway near (64, 27) at 16.0; platform x 55.2 to 67.4, z 14.6 to 24.7 at 18.0; step x 62.2 to 67.2, z 17.2 to 22.2 at 22.0; jump east to the pillar round (80, 19.7), radius 2.8, top 26.5: catch the edge and pull up; jump north to the gantry (z 25, x 75.8 to 84.9, height 33.1), with Cross, for the top of this pillar is slow ground (kind 1: about 3.4 units a second, and at the edge he hangs and does not leap; SPEC-0033, Behavior 4A.1; High for the kind); through the doorway at z 42; gantry at 32.9 to z 96; ramps down to the maze hall at (113, 90), 16.9.

### E7. The two wheel levers (4.13b)

| | Lever 1 | Lever 2 |
| --- | --- | --- |
| Volume (upright cylinder, radius 1.36, length 5.4) | base (324.89, 16.88, -126.31) | base (323.77, 16.88, 126.02) |
| Hero placed on | record 16, (324.89, 16.88, -125.69), facing -z | record 15, (323.77, 16.88, 125.41), facing +z |
| Lever object, up and down | 27, 28 | 25, 26 |
| Maze layout, before and after | object 45, 46 | object 46, 47 |
| Camera | 5 | 6 |
| End angle of the maze | 60 degrees | 45 degrees |
| Pays and sets | nothing | 21 coins of 100 Neopoints; 698 |

The order is forced only by the walls: layout 1 lets the hero reach lever 1 only, layout 2 lever 2, layout 3 the buttons. The script itself tests neither. If the second lever could be pulled first in a rewrite, a wall is missing.

Layouts 45, 46 and 47 carry the walls. The seven turning pieces (49 to 55) are only picture: no walls, no floor.

| Tick | Lever 1 or 2 |
| --- | --- |
| 0 | Square under the prompt "Use"; hero placed and held; lever animation; lever object plays |
| 36 | cue 12; lever objects changed; fade to black 60, waited |
| about 68 | the lever animation ends and the hero is free for a moment while the picture darkens |
| 96 | old layout hidden; pieces 49 to 55 shown; camera: hero held again; fade in 60; cue 5 at record 73 |
| 96 on | the angle a grows by 0.15 degrees per tick; pieces turn by -a, a, -2a, a, -a for 49 to 53; 54 and 55 stand still |
| 297 | a passes 30: fade to black 60, not waited; the turning goes on |
| about 498 (lever 1), 397 (lever 2) | end angle; cue ended; normal camera with release: hero free, picture still black; new layout shown; pieces hidden and set back; done mark. Lever 2 also: coins and 698 |
| 12 ticks later | fade in 36 |
| about 546 (lever 1), 445 (lever 2) | picture clear |

The fade that starts at 30 degrees must not wait. If it does, the maze stops at 30.

The coins lie at x 318 to 323, z 82 to 94, height about 17.5, near lever 2.

**Ways.** To lever 1: (155, 77), (174, 66), (193, 64), (212, 69), (251, 64), (259, 45), drop into the court at (264, 34) height 0.9, (286, 10), (305, -9), (310, -25), stairs (291, -27), (292, -36), (312, -41) up to 16.7, (316, -59), (310, -78), (294, -97), (313, -116), (321, -124). From lever 1 to lever 2: (302, -105), (297, -86), (313, -67), (315, -48), down (283, -33), (302, -32), (315, 2) at 0.9, up (299, 26), (284, 37), (304, 37), (313, 48), (275, 53), (256, 69), (246, 88), (243, 108), (259, 120), (297, 120), (321, 122). From lever 2 to the buttons: (264, 119), (243, 93), (256, 55), the court, its south stair, (294, -51), (217, -52), (179, -68), (140, -70), (121, -89), (115, -128).

A sealed chest (SPEC-0048 "Element gate on hits") stands beside the buttons: sphere of radius 4 at (111.55, 16.88, -115.38). It is not part of the puzzle.

### E8. The six buttons and their archers (4.14)

| Button | x | Right? | What it does |
| --- | --- | --- | --- |
| 1 | 113.83 | yes | opens lock object 9 |
| 2 | 107.91 | no | archer |
| 3 | 100.86 | yes | opens lock object 10 |
| 4 | 94.73 | no | archer |
| 5 | 87.82 | no | archer |
| 6 | 82.09 | yes | opens lock object 11 |

Volumes: upright cylinders, radius 1.36, length 5.4, base (x, 16.88, -140.23). The prompt is "Use" and wants a fresh Square. The hero is placed at (x, 16.88, -139.62) facing -z. Button number i is object 11 + 2i, and its pressed look, drawn instead of it at a load with 699 on, is object 12 + 2i. Each button works once per load; a wrong one stays down and costs nothing more. The right ones may be pressed in any order, with wrong ones between.

| Tick | Right button | Wrong button |
| --- | --- | --- |
| 0 | mark set; hero placed; button and hero animation | same, without the mark |
| 36 | cue 12, camera 1 (hero held from here on), lock plays, cue 13 | cue 12, camera 1, cue 7 |
| 72 | - | archer enters |
| 96 | cue 13 ended; not the third: normal camera, **hero free** | - |
| 96 | third: 699 on, cue 14, grate 8 begins to move | - |
| 156 | cue 14 ended | - |
| 192 | - | normal camera, **hero free** |
| 216 | grate hidden (its movement is cut off there), normal camera, **hero free** | - |

Between the end of the hero's animation (about tick 68) and the end of the scene he stays held, because the camera runs.

**The archers.** All are Minion Archers with curse arrows, 40 health (SPEC-0064 "Minion Archer", row 195). They are placed in the pack from the start as sentries behind the grate and may be seen or met there, except once a save has been loaded at a save point in here (E5.4).

| Wrong press of this load | Archer | Placed on |
| --- | --- | --- |
| first | 0 | record 19, (328.08, 4.82, 0), facing -x |
| second | 1 | record 18, (334.06, 2.92, -7.94) |
| third | 2 | record 17, (334.81, 2.92, 7.85) |

Each entry, in this order: an archer of that number who is in play already is moved to the record; the archer is put into play by force from his placement, alive even if he was killed before, however far the hero is; he is made visible and hostile; then a wait of 120 ticks with the camera still on. The forced entry does not ask whether he is in play: if he is, a second copy appears (his placement has the same x and z as his record). The orders "visible" and "hostile" then reach only one of the two, the one in the lower of the six places; the other goes on as a sentry. The pack holds at most six of its characters in play at once; beyond that the entry does nothing. No more than three wrong presses are possible in one load. Killing them is not needed.

### E9. The statues (4.15)

Four statues sit on one axis at (515.19, 0), one above the other. Each lever is an upright cylinder, radius 3.12, length 5.4.

| Trigger | Statue object | Lever at (x, z) | Start angle | Pulls needed | Lever objects: resting, pulled | Hero placed at, facing (x, z) |
| --- | --- | --- | --- | --- | --- | --- |
| 17 | 59 (lowest) | (440.5, 37.0) | 0 | 0 | 60, 61 | record 81, (-0.71, 0.71) |
| 18 | 58 | (440.5, -37.1) | 90 | 3 | 62, 63 | record 82, (-0.71, -0.71) |
| 19 | 57 | (589.5, -37.1) | -180 | 2 | 64, 65 | record 83, (0.71, -0.71) |
| 20 | 56 (highest) | (589.5, 37.1) | 270 | 1 | 66, 67 | record 84, (0.71, 0.71) |

The base of the four volumes and the height of the four records is y -5.11; each record is the centre of its lever's volume. The check lever is trigger 21 at (620.22, -3.10, 0), objects 68 (resting) and 69 (pulled); the hero is put on record 85, the same point, facing +x. All five show "Use" on every tick of contact and need a fresh Square.

Four pulls more than needed are right again. The number of pulls has no limit and no counter on screen. **The exact test:** the statue's angle in degrees, cut to a whole number, is divisible by 360. While a statue turns, its angle grows by 1 per tick and 360 is taken off when it reaches 360 or more; a whole turn more or less makes no difference. So keep whole degrees and test the remainder; do not compare facings with a tolerance.

**One pull.**

| Tick | What happens |
| --- | --- |
| 0 | hero placed and held; lever animation; lever object plays |
| 36 | cue 12; pulled lever shown |
| 66 | cue 6; camera 7; the statue turns +90 at 1 degree per tick |
| 166 | cue ended (the script looks every 10 ticks, so the 90-tick turn takes 100) |
| 196 | normal camera without release; the pulled lever plays |
| 232 | cue 12; resting lever shown; **hero free** |

**The check.** The first part is the same: 36 and 30 ticks. Then the statues are tried in the order 59, 58, 57, 56. Each starts camera 7.

| Statue | Depth when right | Depth when wrong |
| --- | --- | --- |
| 59 | -16 | -12 |
| 58 | -21 | -17.6 |
| 57 | -26.2 | -22.8 |
| 56 | -31.6 | -28.2 |

The depths are measured from the start height of the whole column, which sinks as one: after statue 59 has passed at -16 the column stands at -16, and statue 58 takes it on to -21.

- Right: cue 6; the column sinks 0.25 per tick to the depth (80, 30, 40 and 40 ticks, because the script looks every 10 ticks); 30 ticks; cue 9; **all four** statues spin one whole turn, 3 degrees per tick for 120 ticks (59 and 57 backwards, 58 and 56 forwards), and centre piece 40 turns the way of the statue being tested; 30 ticks. Together 260, 210, 220 and 220.
- Wrong: it sinks to its shallower depth; cue 8; 60 ticks; back up to 0; 60, 10 and 60 ticks; normal camera; the check lever plays back 49 ticks; hero free. About 425 ticks when the first is wrong, about 675 when the second is. **The angles are kept.** The player corrects one statue and checks again.

After four right ones, from tick 976:

| Tick | What happens |
| --- | --- |
| 976 | wait 60 |
| 1036 | piece 40 hidden; camera 8 |
| 1084 | cue 15; the central lift goes to +10 at 0.25 per tick, 180 ticks; gate 41 rises beside it to +25.1 |
| 1264 | wait 60 |
| 1324 | puzzle closed, sparks on, 700 on, normal camera, **hero free** |

Closed means: all five levers show no prompt from now on. The room has two archers, 3 at (468.24, -9.02, 28.60) and 4 at (467.69, -9.02, -34.20), both sentries facing +x. Coming from the doors the player meets them as ordinary sentries; once a save has been loaded at a save point in here they are not there (E5.4). They are not needed for anything.

**Way on.** From (588, -36) to (508, -34), fall of 17.4 near (490, -20) to -24.5, (440, -10) at -34.8, (400, -14) at -36.1, ramp (400, -54), (382, -90) at -50.1. The save point (377.73, -35.32, 9.94) is on this way; use it before the blocks.

### E10. The three blocks (4.16)

#### E10.1 The hall

Floor -50.115. Three pits cross the full width of the hall. A walker without lifts stops at the first.

| Pit | z | Lift | Column of floor when up (x) | Plate that raises it | Block that fits |
| --- | --- | --- | --- | --- | --- |
| 1 | -148 to -180 | 29 | 363 to 378 | 11 | 3 |
| 2 | -208 to -240 | 30 | 379.5 to 395 | 10 | 1 |
| 3 | -269 to -301 | 31 | 394 to 409 | 9 | 2 |

A lift column lies at -60.6 when down and at -50.1 when up (it rises 10.476). The rest of each pit is deadly ground at about -70 to -72, without a return record: game over. The deadly ground is part of the lift object, so it rises with it by the same amount and stays deadly. A raised lift is a bridge about 15 wide, with the pit open beside it.

| Block | Start centre (x, z) |
| --- | --- |
| 1 | (387.157, -115.748) |
| 2 | (406.969, -96.354) |
| 3 | (367.226, -96.058) |

| Plate | Volume x | Volume z | Before it |
| --- | --- | --- | --- |
| 11 | 366.33 to 367.90 | -106.13 to -104.81 | pit 1, near the start |
| 10 | 406.61 to 407.62 | -197.82 to -196.72 | beyond pit 1 |
| 9 | 366.58 to 367.65 | -258.43 to -257.40 | beyond pit 2 |

All three volumes have y -51.61 to -48.48. The order 11, 10, 9 is fixed by the pits: each plate behind a pit can be reached only when the lift before it is up.

**The test of a plate.** Fired by a block; the block is this plate's own block; this plate not yet used in this load; no other plate scene running. A wrong block, or the hero's feet, do nothing: no sound, no reset, and the plate stays ready. The right block may be pushed over the plate at any later time.

#### E10.2 Where the blocks can go

A block is held to the outline of the one floor piece it stands on. At the load that is the hall's own floor before pit 1. Its outline is x 355.89 to 418.33, z -149.36 to -77.87; the hero can walk further to the sides than a block can go. Two unseen floor pieces, objects 33 (reaching to z -210.1) and 34 (to z -270.75), are hidden at the load and are shown one after the other by the plate scenes. They cover the bridges too. (A third, object 32, is only ever hidden.) A refused push leaves the block where it is; the hero only plays the push. Centres, step 2.4617, other blocks not counted:

**At the load.** x 360.08 to 414.24 (23 columns), z -81.28 to -145.29 (27 rows). That is the first field, before pit 1.

**After plate 11 (floor piece 33), lattice of block 1:**

| z | x | |
| --- | --- | --- |
| -81.28 to -147.75 | 360.08 to 414.24 | first field, 28 rows |
| -150.21 to -177.29 | 365.00 to 377.31 | bridge 1, 6 columns |
| -179.75 to -206.83 | 360.08 to 414.24 | second field, 12 rows |

**After plate 10 (floor piece 34 in place of 33), lattice of block 2:**

| z | x | |
| --- | --- | --- |
| -81.58 to -148.05 | 360.20 to 414.35 | first field |
| -150.51 to -177.59 | 365.12 to 377.43 | bridge 1 |
| -180.05 to -209.59 | 360.20 to 414.35 | second field, 13 rows |
| -212.06 to -236.67 | 379.89 to 394.66 | bridge 2, 7 columns |
| -239.13 to -266.21 | 360.20 to 414.35 | third field, 12 rows |

After plate 9 no new floor piece is shown: no block can cross bridge 3, and none needs to.

Number of straight steps from the start (north, east, south, west), with the other two blocks where they are:

| Block | At the load | After plate 11 (block 3 resting) | After plate 10 (blocks 3 and 1 resting) |
| --- | --- | --- | --- |
| 1 | 14, 11, 12, 11 | 14, 11, 12, 11 | 5, 4, 5, 18 |
| 2 | 6, 3, 20, 14 (block 3 stops it) | 6, 3, 20, 19 | 6, 3, 20, 19 |
| 3 | 6, 14 (block 2 stops it), 20, 3 | 9, 19, 42, 3 | 9, 19, 42, 3 |

A block also stops at another block. Pushing alone never traps a block: from every place a block can reach, alone or with one other block moving too, there is a way back to its start. If the hero stands on the wrong side, he can walk round.

**One trap: block 2 on the west edge of bridge 1 when plate 10 fires.** At tick 600 of that scene every block looks for its floor again (E10.4), and it looks below its **south-west corner**, S/2 west and S/2 south of its centre. Floor piece 34 is exactly as wide as the bridge there, x 363.23 to 378.29. For a block in these places the corner lies over the open pit, and the block is set down on the deadly ground of lift 29, at about y -60 to -61 instead of -50.1:

| Centre z | Centre x |
| --- | --- |
| -150.51 to -175.13 (11 rows) | 365.12 (the most western of the six columns) |
| -148.05 (the last row before the pit) | 360.20 to 365.12, and 382.35 to 414.35 |

Ten units down, block 2 can no longer touch plate 9, whose volume begins at -51.61. The puzzle cannot then be finished in this load; loading a save or leaving the pack puts everything back. The place is easy to avoid: leave block 2 in the first field, or beyond the bridge, while block 1 goes to plate 10. The orders of E10.3 never come near it. Block 1 rests on plate 10 at that moment and block 3 on plate 11, both safe. Nothing of the kind happens at plate 11: every place of the first field finds floor piece 33. High for the floors, the corner and the search; not played. Default: copy the rule. A rewrite that prefers to be kind may search below the centre instead; that is a change.

#### E10.3 A solution, step by step

"South" means pushed with the hero north of the block, unless said otherwise. All counts are lattice steps and were tested with the block rules of SPEC-0048.

1. **Block 3 to plate 11.** 3 south. The plate fires during the third, near z -101.9; the block rests at (367.226, -103.44).
2. **Block 1 to plate 10.** 12 south to (387.16, -145.29); 4 west to (377.31, -145.29); 20 south over bridge 1 to (377.31, -194.52); 11 east. The plate fires during the last step; the block rests at (404.39, -194.52).
3. **Block 2 to plate 9.** 20 south to (406.97, -145.59); 12 west to (377.43, -145.59); 25 south over bridge 1 to (377.43, -207.13); 1 east to (379.89, -207.13); 15 south over bridge 2 to (379.89, -244.06); 4 west to (370.04, -244.06); 5 south. The plate fires during the last step, near z -254.5; the block rests at (370.04, -256.37).

The west and east legs can be done as side moves from the north side, so one grip lasts for the whole way. Block 2's way costs Tor about 3,460 ticks.

**Other orders, and the other sides.** Each block can be brought to its plate with one grip on any of its four sides. The fewest steps for each (High; every step tested for the block and for the hero who holds it):

| Hero holds the | Block 3 | Block 1 | Block 2 |
| --- | --- | --- | --- |
| north side | 3 | 47: 12 S, 4 W, 15 S, 11 E, 5 S | 82: 20 S, 12 W, 15 S, 1 E, 30 S, 4 W |
| south side | 3 | 47: 11 S, 4 W, 15 S, 11 E, 6 S | 82: 19 S, 12 W, 15 S, 1 E, 31 S, 4 W |
| west side | 3 | 47: 12 S, 4 W, 14 S, 11 E, 6 S | 86: 20 S, 12 W, 14 S, 3 E, 31 S, 6 W |
| east side | 3 | 51 | 86 |

A hero on the south side goes before the block, and his own feet reach the edge of the pit first. That is why his first leg is one step shorter (11 instead of 12, 19 instead of 20): the 12th step south of block 1 is refused to him where it is allowed from the north. He then goes west to the line of the bridge and pulls the block over it. There are many more orders; the steps east and west may be spread in any way that keeps the block on the floor.

#### E10.4 The scene of a plate

| Plate | Lift | Camera | Effects | Floor piece afterwards |
| --- | --- | --- | --- | --- |
| 11 | 29 | 2 | 0, 1 | 33 shown |
| 10 | 30 | 3 | 4, 5 | 33 hidden, 34 shown |
| 9 | 31 | 4 | 8, 9 | no change |

| Tick | What happens |
| --- | --- |
| 0 | hero held; archers 5, 6 and 7 held; sparks paused; camera |
| 60 | cue 11; effects on |
| 180 | lift starts, at one fifth of normal speed |
| 480 | effect 0 off (in every plate scene, so with plate 11 its first effect ends here) |
| 540 | second effect off |
| 561 | lift 29 up; lifts 30 and 31 at 581 |
| 600 | first effect off; plates 11 and 10 only: floor pieces swapped, then **blocks 2, 1 and 3 find their floor again**, searching from 3 above themselves, below their south-west corner; cue ended; hero free; normal camera |
| 660 | archers released; sparks as before; the next plate may fire |

The search for the floor again is needed: a block remembers the floor piece it stands on. Without it the block goes on using the old piece and stops at the edge of the pit, though the bridge is up.

#### E10.5 Enemies in the hall

| Archer | Placed on | Plate that lets it come again |
| --- | --- | --- |
| 5 | record 77, (401.52, -48.72, -164.20) | 11 |
| 6 | record 78, (363.79, -48.92, -226.56) | 10 |
| 7 | record 79, (386.55, -40.86, -274.23) | 9 |

At the load they stand there as sentries beyond the pits and shoot curse arrows.

#### E10.6 Their return

A thread looks every 10 ticks, at 5, then 6, then 7. If the archer is dead or not in play, and its plate has been used: it is taken out of play; 300 ticks; it is put into play and plays its arrival (animation 82); 90 ticks; then the script makes an archer hostile. The thread deals with one archer at a time, so each return blocks the others for 390 ticks.

**Where it comes back: at the place where it fell**, not at its record. The script does ask for the record, but while the archer is out of play, and such a placement does nothing (part I, I3.2). Only an archer who at the moment of being taken away stood at his post as a sentry keeps that place.

Two quirks of the original: the last order always goes to archer 5, whoever returned. So archer 6 stays held after a return, and cannot be hit, until the scene of plate 9 releases all three. Archer 7 stays held for good. Default for a rewrite: copy it; making all three hostile is a visible change in difficulty.

There is no end to the returns. No kill count is asked anywhere.

#### E10.7 Death, leaving, load

- One hero dies on the hall floor: the partner goes on; blocks, plates and lifts stay as they are.
- A hero falls into a pit: game over, then the last save.
- Leaving or loading: blocks at the start, lifts down, plates ready. There is no save of a half-solved hall. The save point at (377.73, -35.32, 9.94) lies before the hall.

**What resets what, for the whole Treasury:**

| Thing | Partner takes over | Load or leave |
| --- | --- | --- |
| Solved scenes (687, 698, 699, 700, 102) | stay | stay |
| Block places, plates, lifts, floor pieces | stay | start again, until 102 is on |
| Wheel lever 1 alone, single buttons, count of wrong buttons, statue angles | stay | start again |
| Coins lying on the ground | stay | gone |
| Archers in play | stay | placed anew; those killed stay away by the kill memory (SPEC-0038 "Respawn and kill memory"), except by a forced entry |

### E11. The end of the hall (4.17)

Way: over the three bridges, then x 378 to 396 to (396, -284) and (396, -324). The treasure floor is about -47.9 at (387, -320).

**Treasure** (trigger 12): box x 377.89 to 395.59, y -50.72 to -40.72, z -325.02 to -314.85. Fires for an entering hero, once.

| Tick | What happens |
| --- | --- |
| 0 | fade to black 24, waited; the hero can still move |
| 24 | hero placed on record 22, (386.86, -47.53, -312.14), facing -z; movie 63 asked for |
| - | movie 63, 39.57 s: the Treasurer awakens. Gordos is seen only in it; he never stands in the pack |
| 25 | object 35 (the statue) hidden; effect 12 on; **102 and 349 on**; 12 coins of 100 Neopoints on records 24 to 35 (x 384 to 389, z -320 to -318); fade in 60, waited |
| 85 | control given back to both heroes |

The placement itself leaves the hero in the free state, so he may already walk during the fade in.

**Exit** (trigger 13): box x 385.91 to 387.27, y -50.72 to -40.72, z -322.89 to -321.44. It lies inside the treasure box, behind the coins. It fires for an entering hero, only when the treasure has been taken (in this visit, or 102 on at the load). Because the scene has put the hero back on z -312.14, he must walk in again. That gives the time to take the coins: those left are lost.

**The statue and its foot.** The exit box lies inside the footprint of the statue (object 35), a solid block x 385.1 to 388.1, z -323.5 to -320.9, reaching from its foot up to y -38.8. While it stands (102 off, up to tick 25) the hero's body stops 1.7 or more from the box and cannot touch it, also not during the 24 ticks of the first fade. When the statue is hidden its walls go with it, but the low foot stays for good: the same footprint, a rim with its top at -46.4, 1.5 above the floor (-47.9). So to leave, the hero walks or runs straight at the foot and hops up by himself (SPEC-0033, the automatic hop); the exit fires as he comes over it. Without the hop he can only get out by jumping onto the foot. High for the shapes and the rule, Medium-High for the hop (computed, not played).

| Tick | What happens |
| --- | --- |
| 0 | fade to white 24, not waited; hero held |
| 24 | value 60 posted; pack 1358 asked for, with white |
| arrival | record 77, (-527.25, 8.17, -0.73), at the lower street door; the district is friendly |

**A later visit** with 102: come in by door 2 (always) or door 5 (695). All solved things are open, the lifts are up, no scene plays, no coins lie there, and the exit box works at once. Object 35 is not shown. Archers 0 to 4 stand at their places as at any load, unless the kill memory still holds one of them (SPEC-0038 "Respawn and kill memory"). It holds all five once a save was loaded at one of the two save points in here, except those a wrong button has brought back since. The same goes for archers 5 to 7; the plates have not been used in this visit, so they do not come again.

### E12. What is saved

| Flag | Set when | Read for |
| --- | --- | --- |
| 348 | Square at the upper street door | story only |
| 687 | block 0 scene, tick 295 | start room |
| 698 | end of wheel lever 2 | maze, both wheel levers |
| 699 | third right button, tick 96 | grate, all six buttons |
| 700 | end of the right check | statue room |
| 102 | after movie 63 | last hall; the state of 1358 and 1414; music (part C) |
| 349 | with 102 | story only |
| 695 | Square at the Treasury's floor door | lower street door |

### E13. What a rewrite most likely gets wrong here

| What the builder sees | Rule behind it |
| --- | --- |
| The upper Treasury door cannot be reached | It is reached only by the Library's upper door. The two bouncing surfaces (ground kind 17) must throw the hero up |
| The hero lands in the street after the Library | Values 10 and 50 were mixed up. 10 is the upper door in both packs |
| Minions stand about, or never appear | All fourteen start hidden. Those with notice 0 wake only through their alarm group |
| The hero walks or is shot during a button or statue scene | The script camera holds him, also after his animation has ended |
| Hero stays stuck after a scene | The normal camera with release (or the control call) is missing. After a statue pull the camera returns without release, and the control call 36 ticks later frees him |
| Block 0 does nothing at the doorway | The doorway is fired by the block, during the fourth push; the test uses 0.6 S round the centre. Or the block stands at a wrong height because its floor was not searched again on the first tick |
| Block 0 scene plays when the hero steps in | The routine must refuse the hero's body |
| No way out of the start room | Platforms 0, 2 and 3 must be left in their end pose, with their floors moved too |
| Lever 2 can be reached first, or no lever at all | The walls belong to layouts 45, 46 and 47. Hidden layouts must lose their walls at once; the turning pieces have none |
| Maze stops at 30 degrees | The second fade must not wait |
| The first wheel lever is done after a load | It has no flag |
| Grate remains solid | It is hidden after 120 ticks, not at the end of its movement |
| Right buttons "do not count" | Any order counts, wrong ones between do not reset |
| Check fails with statues that look right | Test the whole degrees for a remainder of 0 when divided by 360, not for equality with 0: after a good check the angles stand at plus or minus 360 |
| Check scene never ends | Its waits look every 10 ticks whether two samples are equal |
| All angles reset after a failed check | They must stay |
| Plate 10 cannot be reached with block 1 | After plate 11 floor piece 33 must be shown and all three blocks must search their floor again |
| Block 2 stops before pit 2 | Same with floor piece 34; and 33 must be hidden |
| Block 2 lies in the pit after plate 10 | It stood on the west edge of bridge 1, or on the last row before the pit, when the floor pieces were changed (E10.2). The original does the same; only a load helps |
| The bounce never starts, or starts at every step | It starts on a landing from the air only |
| No archers in the statue room after a load | Right, if any save of this game was ever loaded at one of the two save points in here (E5.4) |
| A wrong block locks a plate | Only the right block uses it up |
| The hero can walk into a pit and live | Deadly ground, no return record |
| Puzzle resets when the partner takes over | Only a load of the pack resets |
| The end scene throws the hero out at once, without coins | The exit asks for a new entry, and the hero has been put back to z -312.14 |
| The hero stands before the statue's place and nothing happens | The exit box lies on the statue's foot, 1.5 high. He must hop onto it, and the statue's own walls must be gone |
| The lower street door is open after the Treasury | It asks for 695, which only the floor door sets |
| The district is still hostile after the Treasury | Its set is chosen at the load from 102; the pack must be loaded anew |

### E14. Test list

| # | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 102 off, 1358 | Square at door 5 | message line 0, no load |
| 2 | 102 off | door 4, cross the Library, door 1 | landing at (-254.05, about 26, -186.92) on the raised roads |
| 3 | 1414, 102 off | stand still at the south door | at 180 ticks both Artillery are drawn and can be hit, camera distance 15; each fights only once it has noticed the hero |
| 4 | 1358, 102 off | stand near (-243.4, -102.7) within 7 | Wizard 3 begins to come out at once and is seen 117 ticks later; Brutes 1 and 2 hear him 0 to 46 ticks after that |
| 5 | raised roads | go to door 2, Square | 348 on; record 0 of 1397 |
| 6 | 1397, 687 off | hero walks into the doorway volume | nothing |
| 7 | same | push block 0 south four times | scene in the fourth push; block rests at z 23.52; 687 on; free 325 ticks after the start |
| 8 | after 7 | leave by door 1 and return by street door 5 | arrival on the floor, record 1; platforms up, object 7 shown, no scene; 695 on |
| 9 | 698 off | pull wheel lever 1, leave, return | layout 1, lever 1 ready |
| 10 | lever 1 pulled | pull lever 2 | 21 coins, 698 on, layout 3 |
| 11 | 698 on, 699 off | buttons 2, 1, 4, 3, 5, 6 | archers 0, 1 and 2 enter after 2, 4 and 5; 699 on with button 6; grate gone 216 ticks after that press |
| 12 | 699 off | buttons 1 and 3, then load | six buttons up again |
| 13 | 700 off | check lever at once | statue 59 passes, 58 fails; free after about 675 ticks; angles as before |
| 14 | same | 3 pulls at trigger 18, 2 at 19, 1 at 20, check | 700 on; free after about 1,324 ticks |
| 15 | same | 1 pull at trigger 17, check | fails at the first statue, about 425 ticks |
| 16 | same, fresh | 4, 7, 6 and 5 pulls, check | right |
| 17 | last hall | push block 3 south 3 | plate 11 in the third step; lift 29 up at tick 561; hero free at 600 |
| 18 | fresh hall | push block 1 onto plate 11 | nothing; block 3 still works there afterwards |
| 19 | after 17 | block 1: 12 S, 4 W, 20 S, 11 E | rests at (404.39, -194.52); lift 30 up |
| 20 | after 19 | block 2: 20 S, 12 W, 25 S, 1 E, 15 S, 4 W, 5 S | rests at (370.04, -256.37); lift 31 up |
| 21 | fresh hall | push block 1 south 13 times | the 13th is refused |
| 22 | after 17 | Tor dies on the floor | Roberta goes on; lift 29 up, block 3 at z -103.44 |
| 23 | after 17 | hero walks off bridge 1 | game over |
| 24 | after 17 | save before the hall, load | blocks at the start, lifts down |
| 25 | after 17 | kill archer 5, wait | it returns where it fell, 300 to 310 ticks later, and is hostile 90 later |
| 26 | lifts up | walk into the treasure box | movie 63; 102 and 349 on; hero at (386.86, about -50, -312.14); 12 coins |
| 27 | after 26 | walk south at x 386.6 against the statue's foot (z -320.9) | he hops up onto the foot; white; 1358 at record 77; no minions; 695 unchanged |
| 28 | after 27, floor door never used | Square at door 5 of 1358 | line 0 |
| 29 | 102 on, 1358 | walk from (-527, 0) to (-240, 150) | Adale and Tilbar loaded first, then changed for Claudius and Centurius when volume 3 is entered |
| 30 | after 17, hero on the south side of block 1 | 11 S, 4 W, 15 S, 11 E, 6 S with one grip | plate 10 fires in the last step |
| 31 | fresh hall, hero on the south side of block 1 | 12 steps south | the 12th is refused |
| 32 | after 17 | block 2: 20 S, 17 W, 6 S, to (365.12, -160.36); then block 1: 12 S, 4 W, 15 S, 11 E, 5 S (it passes beside block 2) | at tick 600 block 2 drops to about y -60; plate 9 can no longer be fired; after leaving and coming back block 2 is at its start |
| 33 | as 32, but block 2 left at (367.58, -160.36) | same | block 2 stays at -50.1 |
| 34 | 1358, arched strip | jump on it at z 12, camera behind the hero, stick held to the west | feet peak at about 32.0 (25.2 + 6.8); landing on the slab |
| 35 | 1358 | walk from the road onto the bridge piece | no bounce |
| 36 | save at (377.73, -35.32, 9.94) with 700 on, load, go back to the statue room | look for archers 3 and 4 | not there |
| 37 | after 36 | leave by a door and come back | archers 0 to 4 are still not there |

### E15. Open points

- Whether the bounce from the middle of the arched strip always clears the slab's rim, with only 0.05 to spare (Medium). Default: apply the landing rule of SPEC-0033; from z 8 or -8 the margin is 0.9.
- Whether archers 0 to 4 are really gone after a load at a save point was worked out from the order of the passes and not played (Medium-High). Default: as in E5.4.
- Sounds asked for as running sounds in the block and maze scenes (cues 4 and 5) are never renewed by the script, so by the rule of SPEC-0030 they fall silent after about 4 updates. High for the rule, Medium for how it is heard. Default: follow the rule.

## Part F: the Bazaar statues and the Sewer Shrine (steps 4.18 to 4.22)

### F0. Scope and how to read this

This part covers the statue puzzle of the Bazaar District (pack 1353) and the whole Sewer Shrine: 1392 (the corridor with three sinking floors), 1395 (hall), 1393 (guard rooms), 1396 (hall) and 1394 (the lever course and Kelland's room). The Bazaar as a place (people, stalls, enemies, hostile or friendly) is part C, section C12.3. Torches, bowl fires and the light on the characters of all these packs are in part J, J10.1 and J10.2.

Positions are (x, y, z), y up, in the pack named. One tick is 1/60 s. "Flag n" is a story flag and is saved. A "private word" belongs to a level script: it starts at its disc value at every load of the pack and is never saved. "Record n" is entry record n of a pack. "Object n" is placed object n. "First tick" means the first tick of a new contact with a trigger; "each tick" means every tick inside. A fade out "waited" takes one tick more than its length, and so does a fade in of more than 36 ticks; a shorter fade in takes just its length (part I, I5). One tick either way is not seen in play. "Speed 1" clip lengths are in ticks. Feet are tested against a box that is 1.175 larger on each side, from 1.175 below its bottom to 0.1 below its top (SPEC-0028).

Unless marked, statements are High (from the game code and the disc; not played). Walk routes are computed from floors and walls and are Medium-High.

Rules that hold everywhere here:

1. **A scripted camera shot holds the hero** from the call that starts it until the script returns to the normal camera, even when the script does not block the player (SPEC-0027, Scripted cameras).
2. **A script routine keeps running** when the hero leaves its trigger. Two routines of the same pack can run at the same time.
3. **Nothing in the shrine is saved except flags 694, 696, 697, 104 and 353**, the item and chest records and the kill record.

### F1. The route as a checklist

| Step | Pack | What the player does | Needs | Sets | Movie |
| --- | --- | --- | --- | --- | --- |
| 4.18a | 1353 | Turns three statues with Square: 2, 6 and 7 presses | 694 off | 694, the opening shows | none |
| 4.18b | 1353 to 1392 | Walks into the opening (no button) | solved word | arrival value 10 left for 1353 | none |
| 4.19a | 1392 | Falls in; the script holds him 3 s | 696 off | nothing | none |
| 4.19b | 1392 | Three times: rides a floor down, finds the way up to its lever, pulls it, crosses the floor on the free lane | - | private words | none |
| 4.19c | 1392 | Reaches the north end | - | 696 | none |
| 4.20a | 1395 to 1393 | Walks through the hall into the guard rooms; opening scene | - | 697, rooms active | none |
| 4.20b | 1393 | Five times: entry box, plate, drawbridge | rooms active | private words | none |
| 4.21a | 1396 to 1394 | Walks into the course; scene; Tor is chosen | - | clock 50 s | none |
| 4.21b | 1394 | Four levers, a new hero and a new start after each | - | private words | none |
| 4.21c | 1394 | Walks under the held door | - | clock off for good | none |
| 4.22a | 1394 | Enters Kelland's room | - | 104 and 353 | 65 (ACT4/405A1, 40.13 s) |
| 4.22b | 1394 to 1353 | Walks to its centre | the movie scene in this load | loads 1353 | none |

There is no boss and no fight that must be won. Every enemy can be avoided.

### F2. What is in memory, and when it changes

One exterior and one transition pack are in memory side by side (SPEC-0006, World buffers and transitions). 1353, 1392, 1393 and 1394 are exteriors. 1395 and 1396 are transitions; they have no level script. The grid cell under the hero names the neighbour to keep; it loads in the background. The current world changes at the end of the tick in which the hero's own world has no ground under him (also not at eight points 0.2 around him) and the other one has.

| Where the hero stands | Current | Other world in memory |
| --- | --- | --- |
| Arrival in 1392 to about z -128 | 1392 | cells name 1395: it starts to load on the first ticks |
| 1392, z -128 to -415 | 1392 | 1395 (other cell values, same pack) |
| 1395, from the seam to about z -485 in the passage between the walls | 1395 | 1392 |
| 1395, the south end of that passage and everything west of it | 1395 | **1393 replaces 1392** |
| 1393, rooms 0 and 1 up to door 1 | 1393 | 1395 |
| 1393, from door 1 to door 2 and round to about z -1010 | 1393 | 1396 and 1395 in turn: the cells change name about four times on the way |
| 1393, south of about z -1010 and the last hall | 1393 | **1396** for good |
| 1396, from the seam to about x 118 at z -1137 | 1396 | 1393 |
| 1396, west of that | 1396 | **1394 replaces 1393** |
| 1394 | 1394 | 1396 stays; the cells of 1394 name nothing |

Hand-over places:

| From, to | Where | Ground on both sides |
| --- | --- | --- |
| 1392, 1395 | corridor x about 5, between z -400 and -420 | 4.1, then 6.2 |
| 1395, 1393 | x about -125, between z -544 and -552 | 6.2 |
| 1393, 1396 | x between 90 and 94, z -981 | 6.2 |
| 1396, 1394 | x about -50, between z -1180 and -1186 | 6.2, then 6.6 |

Consequences.

- The changes between 1395 and 1396 while he is in 1393 show nothing: neither has a script. But each is a full load, so loading must not stop the game.
- **Turning round is a reload.** A hero who goes to the south end of the passage in 1395 and walks back finds 1392 freshly built: floors up, doors shut, breakables back. Because 696 is on by then, all three levers count as pulled. The same holds for 1393: every door shut again, rooms not active, and the opening scene runs again when its box is entered.
- The background load must be complete before the hero reaches the seam. If it is not, he has no ground on the far side and stands at the edge as at any edge of the world. Do not swap to a half-built pack.
- When 1394 is current nothing loads, whatever the hero does. He cannot walk back: after the opening scene he stands about 11 below the way in.
- 1353 is not joined to the shrine by cells. Both ways are loads by script. (1392 has a few cells that name 1353, but an exterior never streams another exterior.)
- The pair 1392 and 1370 is never drawn together (SPEC-0046). The hub may still be in the transition buffer when the hero lands; it must not show.

Music: 1392 has its own row, the four later packs share another; the hostile or friendly half follows flag 104 (SPEC-0009). Save points: 1395 at (-69.2, 8.0, -526.0), 1393 at (-15.7, 8.0, -861.0), 1396 at (-19.1, 7.9, -1132.3), 1394 at (-57.2, 0.1, -1603.2). None in 1392.

### F3. Pack 1353: the three statues (4.18)

#### F3.1 Start routine and states

| Flags | Statues | Opening | Triggers |
| --- | --- | --- | --- |
| 694 off | angles 270, 90, 45 | closed look (object 6 shown; doors 3 and 4 at their start) | registered |
| 694 on, 104 and 353 not both on | all at 0 | open look (object 5 shown; doors 3 and 4 at their end); solved word set at once | registered; walking in loads 1392 again |
| 694, 104 and 353 on | all at 0 | **closed look again**, solved word clear | none registered: the statues and the opening are dead for good |

Presses made before the puzzle is solved are not saved. A later load starts at 270, 90 and 45 again. A visit to a shop, or to the hub without the hub asking for another district, is no load: the angles stay.

#### F3.2 Statues

| Statue | Trigger (upright cylinder: base, radius, length) | Object | Start | Presses |
| --- | --- | --- | --- | --- |
| A | (272.5, 1.2, -231.5), 7.14, 11.7 | 2 | 270 | 2 |
| B | (301.4, 1.2, -231.5), 7.14, 11.7 | 1 | 90 | 6 |
| C | (272.5, 1.2, -202.7), 7.14, 11.7 | 0 | 45 | 7 |

Each tick inside, while not solved: without a new Square press the Square prompt shows. With a new press:

1. The hero is held. Sound 7 is stopped and started.
2. For 30 ticks (i from 0 to 29) the drawn angle is start + 45 (2u - u²) with u = i / 30: fast first, slow at the end.
3. Sound 7 stops. The stored angle grows by 45.
4. The statue is "right" when the stored angle is a whole multiple of 360, else "not right".
5. 30 ticks of waiting, then the hero is free. One press costs 60 ticks.

A statue starts as "not right" and only becomes right by a press. One press too many takes it away again; 8 presses go round. The order of the statues does not matter. There is no timer.

#### F3.3 The opening scene

A check runs every tick, also during the last turn's 30 ticks of waiting. On the first tick with all three right and not solved: flag 694 on; solved word set; sound 8; doors 3 and 4 play (76 ticks); object 6 off, object 5 on; camera shot 6 (71 ticks), waited; 60 ticks; normal camera, hero free. About 131 ticks. The last statue's own routine ends 30 ticks into it and gives the player block back; the shot still holds the hero.

**What is solid at the opening.** The two door leaves (3, 4) are only pictures in every pose. The closed opening carries the hero on an unseen round floor, object 6: middle (287, -217), radius 5.2, top 3.0, inside a stone rim whose top is at 2.4. It goes in the first tick of the scene, while the leaves have only begun to move. From then on the ground inside the rim is at 1.0, that is, 1.4 below the rim: he walks over the rim, drops in, and is in the trigger of F3.4. In its place object 5 brings unseen walls 18 high, meant for the two standing leaves. Those of the leaf on the +x, -z side stand where they should, x 288.5 to 297.2, z -227.3 to -218.5: he must go round them. Those of the other leaf lie by a fault of the data far outside the district, so he walks through that leaf. Default: copy it, or give both leaves walls. After a load the same holds for the look the table of F3.1 names. High for the shapes, not played.

#### F3.4 Going in

Trigger: upright cylinder, base (287.0, -3.4, -217.1), radius 4.95, length 5.3. First tick of contact with the solved word set, no button: arrival value 10 is left for 1353 and pack 1392 (world 168) is loaded as a replacement. A hero who already stands in it when the scene ends does not go in: he must leave and come back.

**That value 10 is what brings him home.** Nothing in the shrine writes another one. So the way out of 1394 lands at record 1 of 1353, (218.0, 3.0, -32.3), in front of the armour shop, and not at the statues. The script of 1353 also has a place beside the statues (value 20, record 3), but nothing ever leaves that value.

**A loaded save has no such value.** Arrival values are not saved, and loading a save (also Continue after a game over) clears them all (SPEC-0025, SPEC-0030). A player who saves in the shrine, loads and then finishes it finds 1353 without a value: its script moves nobody, and he stands where a plain load puts him, at entry record 0, (193.1, 2.2, 0.1), facing +x, at the other end of the district. Nothing is lost by it: flags, shop and people are the same. Keep it, or set the value again after a load if you want both ways to look alike.

### F4. Pack 1392: the corridor (4.19)

#### F4.1 Start and arrival

On load, all three floors (objects 10, 12, 14) are up and all nine side doors are shut, always. Then:

| Flag 696 | Levers | Floor markers (objects 11, 13, 15) | Lever effects 13 to 18 | Arrival fall |
| --- | --- | --- | --- | --- |
| off | up, not pulled | hidden | off | yes, once per load |
| on | all three count as pulled, drawn pulled | shown | running | no scripted one. A hero who walks in from 1395 is not moved. A hero who comes from 1353 again is put at record 0, 33.6 high, by the load itself (no ground search) and drops the same way, but free and with the ordinary camera |

Arrival with 696 off, on the first tick the pack runs: hero to record 0 (6.3, 33.6, 10.9), facing north (-z), exact height with no ground search; long fall (SPEC-0055, SPEC-0033); fixed camera 10 follows him; 180 ticks; normal camera, hero free. He lands on the floor at 2.9. Falls do no harm.

**The first move is a hop.** He lands in a round basin about 40 across. Its only way out is the passage north, x -4 to 15.5 between high walls, and a low stone rim about 4 thick, top at 6.4, runs right across it at z about -8 to -12. The rim is 3.5 above the floor and carries ordinary ledge records: a hero who walks or runs straight at it hops onto it by himself (SPEC-0033, the automatic hop), and drops to 2.9 behind it. At z -36 the floor steps up by 1.5 to 4.4, which plain walking takes. A jump with Cross and a climb onto the edge works too. With neither, the player is shut in at the arrival. High for shapes and rule; not played.

Do not run this with 696 on. Do not run it a second time in the same load.

Flag 696 is set by the box x -16.7 to 28.2, y 4 to 22.1, z -418.4 to -376.4 at the north end. Nothing else sets it and no other pack looks at it.

#### F4.2 The three sinking floors

| Floor | Object | x | z | Marker | Lever | Raise box (lower floor) |
| --- | --- | --- | --- | --- | --- | --- |
| A | 10 | -22 to 31.6 | -240.7 to -191.9 | 11 | 25 | x -40.8 to -34.9, z -239.3 to -181.2 |
| B | 12 | -22 to 31.6 | -304.1 to -255.3 | 13 | 26 | x 44.3 to 50.1, z -308.4 to -250.3 |
| C | 14 | -22 to 31.6 | -367.4 to -318.6 | 15 | 27 | x -41.4 to -35.6, z -415.3 to -327.2 |

Tops are at 3.8 to 4.2. The raise boxes span y -20 to -10. Each floor is the only corridor ground there; the fixed lower floor is at about -18.5.

**What makes a floor sink.** Two kinds of box, y 2.5 to 8.5, tested on the first tick of the hero's contact:

- One wide box (A and C: over every way across; B: only the middle, x -10.1 to 11.5). It works only while that floor's lever is **not** pulled.
- A set of small boxes (4 on A, 5 on B, 8 on C) that leave a zigzag lane free. They work **always**, also after the lever.

So a lever does not make a floor safe. It switches off the wide box and shows a marker drawing the safe way.

**Sinking, step by step.** Marker hidden; fixed-point camera shot starts and holds the hero; loop sound 5 at record 1, 2 or 3; the floor plays its clip, waited; sound off; 60 ticks; camera back to the normal mode, first set at record 11, 12 or 13; hero free; "down" word set. Nothing tests whether the floor is already down: another box entered then runs all of it again, with a floor that no longer moves (the wait is then one or two ticks plus 60).

While the lever is not pulled, the wide box and a small box can fire together. Two runs then overlap. The floor sinks once; the later one frees the hero. Build it as two independent routines, not as one with a lock.

**Rising.** First tick in the raise box, only if the "down" word is set: marker hidden; loop sound 6; the clip plays backward, waited (48 ticks); sound off; word cleared; marker shown again if the lever is pulled. No camera, no hold. The raise box lies outside the floor's outline, so the hero is not on the floor when it rises.

**The clip.** 13 keys, 0.8 s, played in 49 ticks. On the first tick nothing moves; on each of the other 48 the floor drops 0.44 (26.4 units per second), at constant speed with no slowing, 21.12 in all. It stops at about -17.3.

#### F4.3 What the hero does on a sinking floor

The rule is in SPEC-0040, Behavior 14A, item 6b: a hero does not stick to a sinking floor. The numbers there are for a slower platform. For this floor they are:

| Tick of the clip | Floor below its start | Feet above the floor |
| --- | --- | --- |
| 1 | 0 | 0 |
| 2 | 0.44 | 0.44 (he has not moved) |
| 5 | 1.76 | 1.55 |
| 10 | 3.96 | 2.68 |
| 14 | 5.72 | **2.95, the largest gap** |
| 20 | 8.36 | 2.28 |
| 25 | 10.56 | 0.75 |
| 26 | 11.00 | 0.39 (caught) |
| 27 to 49 | to 21.12 | 0.39 to 0.55 |
| 50 | at rest | 0.13 |
| 51 on | at rest | 0.02 below the top, steady |

High for the rule and the arithmetic; Medium-High for the start (a hero who stands or walks on the floor with no height speed).

- **What the player sees:** the floor drops away under a hero frozen in his standing pose; he hangs in the air for about 0.4 s, up to 2.95 units above it, comes down on it halfway, hovers about half a unit above it, and settles when it stops. The model is drawn at the true height. Only the point the camera follows is smoothed.
- **Is he "on" the floor for the script?** The script never asks. It tests fixed boxes in the world, not the floor. The engine keeps the floor as his ground object the whole way down, whatever the gap.
- **When does he fall?** Not at all, in the sense of the fall state. That needs a gap above 3.0, a downward speed past 3.0 and a hero who is walking or standing free (SPEC-0033, Behavior 9A). The gap stays just under 3.0, and the shot holds him anyway. No fall animation, no landing, no damage.
- **A hero who jumps into the box** starts higher and is further above the floor on the way down (5 to 12 units). The shot has already put him in the held state, so again no fall state starts; he meets the floor later, or after it has stopped.
- **After the stop** the engine keeps the last movement of the finished clip as the floor's "movement". This is why he rests 0.02 low instead of level. A rewrite may set it to 0 here; the picture is the same.
- A rewrite that glues the hero to the floor reaches the same end place at the same time (within 2 ticks). It only looks stiffer. It is not a reason for a failure in the puzzle. What does break the game is a hero who loses his ground object on the way and drops through, or who enters the fall state and lands with a landing clip while the script waits.

#### F4.4 The three main levers

| Lever | Trigger (cylinder radius 3.1, length 5.4, base) | Hero to record | Lever object | Shot | Effects | Marker |
| --- | --- | --- | --- | --- | --- | --- |
| 25 (A) | (-18.6, 15.2, -218.5) | 16 | 20 | 4 | 13, 14 | 11 |
| 26 (B) | (30.3, 15.2, -282.1) | 17 | 22 | 6 | 15, 16 | 13 |
| 27 (C) | (30.3, 15.2, -345.2) | 18 | 24 | 8 | 17, 18 | 15 |

Each tick of contact while its own word is clear: Square prompt; on a new press: word set; hero moved to the record and held; hero animation 140; lever plays (56 ticks, with sound 11 in its second half); shot, waited (237 ticks); sound 7; two effects; 20 ticks; marker shown; 120 ticks; normal camera, hero free. About 377 ticks. Once per load. No floor moves. (A hero's shot that crosses the cylinder counts as contact too. Square on that same tick pulls the lever from afar and puts the hero on its ledge; nothing is lost by it. The side levers of F4.5 want the hero's body.)

The levers stand on ledges 11 above the floors and cannot be reached from the corridor. **Riding the floor down is the way to its lever.** Routes, in SPEC-0058, goal 540, with every point:

- A: from the sunk floor west, side lever 35, its door, the west ramp (about 340 units, walking only).
- B: out by the east wall opening, climb the fallen stone near (67, -305), the ceiling panel, a balcony, the ladder at (153.1, -243.6), side lever 36 and its door, a stone, the walkway (about 370 units).
- C: west across the pit at x -70 to -49, z -382 to -361 by its south ledge, a passage under the corridor, the ramp at x 106 (about 490 units). The pit's own floor at -112 is deadly ground **with a return place**: about 1.5 s after the fall the same hero stands at the start of the corridor, (6.1, 4.9, -115.2), facing -z, and has lost up to 5 hit points (SPEC-0055, section 8A). No game over; floors, levers and doors stay as they are.

Each piece on foot of the three ways was tried against all walls with the side doors open: all are free. Between the told points the hero must go round corners at these places (x, z): A, off the sunk floor by (-22, -212) and along z -213 to (-50, -215), then back to z -220; B, from (58, -292) to the fallen stone by (55, -300) and (57, -307); C, round the corner at (82, -455). The other pieces are straight or nearly so. (High for the walls, not played.)

Two ladders lead from the lower floor back to balconies at the corridor's start: (-63.2, -144.9) and (74.2, -144.9).

**Free lanes after the lever** (feet, x and z, going north): A (-6.3, -192), (-6.3, -220.3), (15.9, -220.3), (15.9, -243). B (-6.3, -254), (-6.3, -274.3), (7.0, -274.3), (7.0, -292.9), (-6.3, -292.9), (-6.3, -306). C (20.4, -318), (20.4, -337.9), (7.0, -337.9), (7.0, -332.6), (-10.9, -332.6), (-10.9, -356.4), (16.0, -356.4), (16.0, -370). The lanes are 3.3 to 3.8 wide for the feet point.

A wrong step only costs time: the hero rides down, walks out through the raise box and comes back by ladder. The lever stays pulled.

#### F4.5 The nine side levers and doors

Contact each tick; Square; once per load. All share one routine.

| Trigger | Lever at | Hero to record | Shot | Lever object | Door object | Rises | Grunt behind it |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 31 | (-75.7, -18.4, -326.7) | 22 | 20 | 29 | 1 | 9.7 | 14 |
| 30 | (-31.5, -17.2, -326.7) | 21 | 18 | 28 | 2 | 9.6 | 13 |
| 29 | (-49.1, -18.3, -415.4) | 20 | 15 | 27 | 3 | 9.5 | 12 |
| 28 | (-76.2, -18.3, -415.5) | 19 | 14 | 26 | 4 | 9.6 | 11 |
| 32 | (-98.0, -18.3, -384.3) | 23 | 21 | 30 | 5 | 9.6 | 15 |
| 33 | (-98.0, -18.3, -350.8) | 24 | 23 | 31 | 6 | 16.8 | none |
| 35 | (-75.9, -18.6, -219.8) | 26 | 27 | 33 | 7 | 11.5 | none |
| 36 | (60.1, 6.1, -250.2) | 27 | 30 | 34 | 8 | 9.7 | none |
| 34 | (60.8, 5.8, -191.5) | 25 | 25 | 32 | 9 | 16.7 | none |

Order: word set; hero moved and held; shot; 60 ticks; hero animation 141; 30; lever plays (8 ticks, not waited), with its own sound 12 as it passes 30 percent of its clip; 60; sound 13; door plays, waited (129 ticks); sound off; 30; the Grunt, if any, gets a new hiding order with a wake distance of 10; normal camera, hero free. About 310 ticks. Only 35 (floor A) and 36 (floor B) are needed for the route.

#### F4.6 The sixteen Grunts

All are Minion Grunts, 50 hit points, flyers (SPEC-0064, Minion Grunt). All belong to the pack itself, so they are there from the first tick; there are no waves, no gates that wait for a kill, and the script never counts them. All **hide at home and are not drawn** until the hero is near; with the Tattered Cloak worn they can be seen.

| Entity | Row | Hits may cause | Place | Facing (x, z) | Wake distance | Alarm group |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 184 | poison | (-34.5, -18.2, -222.4) | (0.16, 0.99) | 15 | - |
| 1 | 184 | poison | (-70.1, -18.2, -228.1) | (0.93, 0.36) | 20 | - |
| 2 | 183 | fire | (-99.6, -11.6, -301.3) | (-0.34, 0.94) | 20 | - |
| 3 | 183 | fire | (-120.8, -12.0, -284.7) | (0.17, 0.99) | 20 | - |
| 4 | 184 | poison | (-35.8, -2.9, -317.9) | (-0.73, 0.69) | 20 | - |
| 5 | 185 | confusion | (107.7, -17.9, -296.6) | (-0.73, 0.69) | 20 | 10 |
| 6 | 188 | curse | (113.6, -17.9, -259.7) | (-0.92, -0.40) | 20 | 10 |
| 7 | 186 | stun | (53.6, -17.9, -259.7) | (0.17, -0.99) | 20 | - |
| 8 | 187 | slow | (91.2, 5.4, -235.1) | (0.82, 0.57) | 20 | 15 |
| 9 | 188 | curse | (44.1, 5.4, -208.0) | (1.00, -0.04) | 20 | - |
| 10 | 183 | fire | (88.9, 5.4, -200.4) | (-0.62, -0.78) | 20 | 15 |
| 11 | 187 | slow | (-86.0, -18.5, -422.0) | (0.10, 1.00) | 3, then 10 | - |
| 12 | 188 | curse | (-40.6, -18.5, -422.0) | (0.10, 1.00) | 3, then 10 | - |
| 13 | 183 | fire | (-40.6, -16.6, -320.1) | (-0.05, -1.00) | 3, then 10 | - |
| 14 | 184 | poison | (-66.5, -18.5, -319.9) | (-0.05, -1.00) | 3, then 10 | - |
| 15 | 186 | stun | (-103.2, -18.5, -393.1) | (1.00, 0.05) | 3, then 10 | - |

The wake distance is horizontal, height ignored, and is multiplied by the hero's noise factor (0.7 while he stands, up to 1.75 while he runs; SPEC-0038, Behaviors 18 and 40). So a hero in the corridor can wake a Grunt on the floor far below him. "3, then 10": the five behind doors almost cannot be woken through the shut door; opening it raises the distance to 10. A rewrite that starts them at 10 lets them come out through a shut door.

Killed Grunts stay dead when the pack loads again (SPEC-0006, Kill memory). When a Grunt kills a hero, the other one takes over on the spot and floors, levers and doors stay. There is no save point in this pack, so a game over goes back to the last save, on the first way through one made before the shrine, with the fall and all three levers to do again.

Two chests stand here, at (-67.9, -58.3, -476.5) and near (56.9, 15.2, -174.2): SPEC-0048 and SPEC-0050. They are not on the route.

### F5. Pack 1395

A hall with no script, no enemies and one save point. Its floor is flat at 6.2. On it lies a broken walkway, about 9 wide, top at 8.9 to 9.3, in separate pieces with gaps of 6 to 25 between them. The hero may cross each gap on the low floor or jump it.

- **Getting on and off (also in 1396 and 1393).** Most edges of a piece are sheer, 2.7 to 3.1 high, and carry ordinary ledge records. A hero who walks or runs straight at one hops up by himself (SPEC-0033, the automatic hop); he needs no button, and a sneaking hero does not hop. Many pieces also have, at one end, a slab about 2 wide that is tilted **across** the walkway: about 9 high on one side, 6.5 to 7 on the other. At the start, from (5, -414) to (5, -423), the walkway is a plain ramp from 6.3 to 9.1. A rewrite that only lets the hero step up a small height leaves him stuck on the low floor.
- **Stakes.** 59 thin round posts stand here (133 in 1396) in two loose rows along the sides of the walkway, 6 to 9 apart across it: radius 0.75, 18.1 long, foot at about 6.8, each leaning its own way by up to 45 degrees. They are solid to the hero, do no harm and cannot be broken. The middle of the way is free. Place, axis and length are in the pack's cylinder records. High.

Way: (5, -415), (-20, -435), (-65, -480), then between walls x -74 and -54 down to z -508, west along z -516 to -532, (-110, -520) over a 9.1 ledge, (-125, -545).

### F6. Pack 1393: five guard rooms (4.20)

#### F6.1 State at load

All five drawbridges are shut (wall on, walkway piece missing), guards at home on patrol. Rooms are "not active": entry, plate and alarm boxes do nothing. Nothing is remembered from an earlier visit.

**The watching eyes.** Above each drawbridge, at a height of about 22.5, sits a stone eye: a ball of radius 1.8 between an upper and a lower lid, each half a shell about 4.3 wide. The lids are what other texts call the room's "gates"; they bar nothing. The eye tells the player the state of the room:

| Eye | Room word | Drawn |
| --- | --- | --- |
| **open** | "alarmed" | lids parted (56 ticks to part), the ball looks at the hero |
| **shut** | "calm" | lids together (117 ticks to close) |

At load every room is "alarmed" and every eye is drawn **open**. Lids tilt about the ball's centre by 30 degrees, the upper one up and the lower one down. Object numbers: SPEC-0044, 1393 (lids 48 to 67, balls 0 to 9).

**The guards are not drawn at first.** Both kinds are minions that stay hidden while they patrol (SPEC-0064, "Shared rules for the four minion kinds"). The start routine does ask for their hiding to be switched off, but it runs while the pack loads in the background: the hero's own pack is still the current one and no guard exists yet, so the request finds nobody. Every time a guard is created or switched on again his hiding is back. Only an **alarm** switches it off, for the guards that are alive in that room, until they are switched off and on by the entry box. So the player sees a guard: when he appears because he has noticed the hero; after an alarm; for the moment of a vanish clip; while two Warriors of room 3 stand together and talk (part H, H7.4); and at any time with the Tattered Cloak on. High for each rule; Medium-High for the whole, which was not played.

#### F6.2 Opening scene

Box x -148.1 to -122.7, y 5.7 to 20.8, z -573.6 to -560.1, first tick, once per load, while the rooms are not active.

| Step | Ticks |
| --- | --- |
| Fade to black 0.5 s, waited | 31 |
| Guard 0 made hostile, set to patrol, moved home, switched off; hero to record 4, held; plate 10 goes down at speed 10 | 4 |
| Fade in 0.2 s, not waited; shot 8, waited | 227 |
| wait; shot 10; wait | 90 + 60 |
| Hero walks to record 5, still held | as long as the walk takes |
| Entry plate 12 down and up at speed 0.75 | 43 + 43 |
| wait; shot 4; wait | 60 + 60 |
| Room 0's eye shuts; the room is "calm"; wait | 180 |
| shot 9; wait; plate 10 up at half speed; wait | 60 + 64 + 60 |
| Normal camera, hero free | - |
| Guard 0 switched on, moved home; patrol | 0 |
| Rooms active; flag 697 | 0 |

About 980 ticks plus the walk. The guard's vanish clip (animation 81) is asked for here too, but he was switched off in the second row, so there is nobody to play it and it costs no time: the hero is free and the rooms are active in the same tick. Only with the Tattered Cloak on does the guard play his appear clip (animation 82, 77 ticks) first; the hero is free for that time and the plate does nothing. Flag 697 is read by no pack.

A second box, x -38.0 to 5.8, y 4.7 to 19.4, z -877.2 to -842.7 (behind door 1), also makes the rooms active. It is a safety for a hero who was loaded at the save point nearby.

#### F6.3 The rooms

| Room | Entry box (x, z) | Plate box (x, z) | Bridge at | Guards | Alarm slab below |
| --- | --- | --- | --- | --- | --- |
| 0 | -137.5 to -133.3, -590.3 to -586.0 | -136.9 to -134.0, -626.2 to -623.2 | (-135, -665) | Warrior, entity 0 | x -187.4 to -83.4, z -667.1 to -569.2 |
| 1 | -5.1 to -1.0, -754.0 to -750.1 | -99.6 to -96.7, -791.3 to -788.2 | (-3, -829) | Brute, 1 | x -121.3 to 41.8, z -832.4 to -747.1 |
| 2 | -180.3 to -176.0, -906.4 to -902.3 | -305.4 to -302.5, -905.6 to -902.6 | (-249, -978) | Brutes, 2 and 3 | two: x -251.2 to -154.1, z -1016.4 to -856.1; x -342.1 to -245.0, z -953.7 to -856.1 |
| 3 | -92.0 to -86.6, -1057.4 to -1051.9 | 42.4 to 45.3, -1076.7 to -1073.6 | (59, -981) | Warriors, 4 to 7 | x -109.1 to 60.7, z -1105.3 to -931.7 |
| 4 | same box as room 3 | -55.2 to -52.3, -982.4 to -979.3 | (77, -981) | none | same as room 3 |

Guard homes: 0 (-135.3, 10.7, -646.3); 1 (-59.5, 9.7, -795.4); 2 (-224.3, 9.8, -910.4); 3 (-239.9, 9.7, -910.5); 4 (26.4, 10.1, -999.2); 5 (22.7, 9.7, -1024.3); 6 (-33.9, 10.5, -979.6); 7 (-33.1, 9.9, -1055.0). Each walks its own path of the pack's path list (SPEC-0044, 1393, Guard rows). Brutes have 300 hit points, Warriors 100 (SPEC-0064).

Walkways are at about 9, the floor under shallow water at 6.18. The alarm slabs end at 6.7 to 6.9: only a hero who has left the walkway touches them. **Back up:** the edges of the room platforms and of the walkway are sheer, 2.7 to 2.9 above the water floor, with ordinary ledge records nearly all the way round. He walks or runs straight at any of them and hops up by himself (F5). He needs this after every alarm, to reach the entry box again.

**Three words per room:** eye ("calm" or "alarmed"), door (shut or open), plate used or not. At load every room starts as "alarmed", door shut, plate not used. So each room needs its entry box first; for room 0 the opening scene does it too.

**Entry box** (first tick, rooms active): entry plate down at 0.75, waited (43 ticks); sound 12; plate up. If the room's plate was used: it comes up again and counts as not used. If the room is "alarmed": the eye shuts, the room is "calm". If the door is open and nobody stands in the standing box: the door shuts. Then every guard of the room, one after the other: animation 81 (vanish) to its end, off, home, on, home, patrol. **A guard who was killed is back** (switching him on clears his kill mark). So the entry box is the reset of the room.

- The wait ends when the clip is 0.99 done: 93 ticks for a Brute and 77 for a Warrior (animation 81), the same as in part H, H3 (High for the rule, Medium-High for the last tick). A guard who is dead or not created costs no time. With the Tattered Cloak on, animation 82 (77 ticks for both) is waited for as well.
- The plate works as soon as the room is "calm", so about 43 ticks after the contact; it does not wait for the guards. The box itself does not start again while its routine still runs.
- **The box of rooms 3 and 4 is one box and one routine.** Room 3 is reset first, with its four Warriors one after the other (about 310 ticks when all four live); only then is room 4 reset, with the same entry plate going down and up again. So room 4's plate stays dead for about 395 ticks after the contact, room 3's for 43.

**Plate** (first tick; rooms active, room "calm", plate not used): plate down at 0.6, waited (54 ticks). If the door is shut: opening picture on, closing picture off; room shot; sound 7; picture plays, waited (133 ticks); 60; **walkway piece on and wall off**; 60; normal camera; door word "open". In every case the plate counts as used. The way is free 247 ticks after the first contact and the hero 307 ticks after it.

The plate fires while he walks up to it, not when he stands on top: its box is flat and just under the raised plate's top.

**Alarm** (hero in a slab from the second tick on, or, checked every 10 ticks for rooms 0 to 3, any guard of the room hostile; rooms active):

1. If the room is "calm": sound 5; the hiding of all guards of the room is switched off, and each one that is not hostile yet is alerted (part H, H3, path D; SPEC-0038, Behavior 40, the script call).
2. If the door is open and nobody stands in the standing box: closing picture on, walkway piece off, opening picture off, sound 7, picture plays (241 ticks, not waited), wall on. The wall and the gap are back **at once**, not when the picture ends.
3. If the room is "calm": the eye opens (56 ticks), its waking ball replaces the still one, the room is "alarmed".
4. First alarm of this room in this load: room shot for 120 ticks, then the still ball replaces the waking one, camera back. On a later alarm the waking ball simply stays.
5. While "alarmed": the still ball turns toward the hero a little each pass: its forward direction becomes 0.985 of the old one plus 0.015 of the straight line from the ball to the hero (height included), made length 1 again. Four tall boxes that cover the rooms (one each for 0, 1 and 2, one for 3 and 4 together) do the same on every tick of contact, also before the rooms are active (SPEC-0044, 1393).

After an alarm **the plate does nothing** until the hero goes back through the entry box. The eye never blocks anyone.

Overlaps. The slab of rooms 3 and 4 is one routine too: room 3's alarm with its shot first, then room 4's. An alarm that comes while the plate's routine still runs cannot shut the bridge, because the door still counts as shut; it is shut by the next pass of the slab or of the 10-tick check after the routine ends. The slab and the 10-tick check can both be in the first alarm at once; the shot may then start twice and the hero is held a little longer.

The standing box works only in room 0 (x -139.5 to -130.9, z -671.8 to -651.8, around the bridge). In rooms 1 and 2 the box floats 6 and 10 above the walkway and is never touched; rooms 3 and 4 have none. There, an alarm shuts the bridge even under the hero: he drops to the water floor.

**A death here** is an ordinary death (SPEC-0055, section 8): the other hero takes over, or the game is over. The script does nothing: bridges, eyes and plates stay as they are. One exception: a hero who has been in the west half of 1396 and turned back brings the lock on swaps with him (F8.2). The partner cannot take over then, and one death here is a game over (High for the rules, not played).

**Who counts.** All boxes of this pack want the hero's own body. Guards who walk through a slab or over a plate do nothing, nor do shots or the petpet.

**Order.** 0, 1, 2, then 3 and 4, whose bridges stand one behind the other on the only way out: both plates of the last hall are needed.

### F7. Pack 1396

A hall with one walkway at about 9 in broken pieces over a flat floor at 6.2, with 133 leaning solid posts along it; edges, slabs and posts as in F5. No script, no enemies, one save point. Way: (95, -981), (118, -985), south along x 128 to z -1118, west along z -1137 to (-30, -1137), south along x -41 to z -1179.

### F8. Pack 1394: the course under the falling door (4.21)

#### F8.1 What is sinking

It is **a door**: a slab about 9.4 by 6.4 and 34 high that hangs over the way into Kelland's room, at x -47.7 to -38.3, z -1627.8 to -1621.4. Raised, its lower edge is about 24 above the floor; when the clock ends it is about 23 to 25 lower (F8.4), that is, shut. It is not a platform and not a ceiling. It is only a picture: no floor, no wall, no harm. Roberta's line in the scene says it: the door is dropping (line 4).

| Object | What it is |
| --- | --- |
| 1 | the door at rest, held up |
| 7, 8 | two bolts that hold it; they slide 10.8 out and in (165 ticks) |
| 2 | the moving door while the clock runs |
| 0 | the door going up again after the clock ran out (480 ticks, 22.9) |
| 9 | the stone figure in the room |
| 3, 4 | gates beside the starts at the first and second far lever (117 ticks, rise 9.6) |
| 5, 6 | two **ramps**, shown and solid from the start: 17 long, 5.9 wide, rising about 33 degrees. Ramp 5 stands beside the third lever (foot near (-109, 1, -1561), tip near (-94, 12, -1566)), ramp 6 beside the fourth (foot near (19, -2, -1552), tip near (4, 9.6, -1558)). Both point over the gap at the last island. In the last scene they dip by about 1 at the tip (117 ticks) and go back (F8.8) |
| 10 to 17 | four levers, each as a pair "not pulled" and "pulled" |

#### F8.2 State at load

A dead hero is brought back only if the swap word allows free swaps (SPEC-0053). Levers up, door held, bolts in, figure standing, effect 3 off. **Swapping is locked.** All words clear; checkpoint = record 0 with camera 2. **"Camera 2, 3, 4 or 5" in F8 always means the ordinary follow camera, placed at the point of that record** when it is given back: 2 (-47.2, 2.5, -1198.9), 3 (-31.7, 2.5, -1198.9), 4 (-215.3, 6.2, -1382.8), 5 (117.2, 4.1, -1374.9). From there it follows the hero. A still or moving picture is called a "shot"; shots have numbers of their own. Flags 104 and 353 are not looked at. The hero's death is reported to the script, and the normal death handling runs as well.

This start routine runs when the pack is **loaded**, that is, in the background while the hero is still in 1396, west of about x 118 (F2). From that moment the swap button is refused, before he sees the course. Turning back does not undo it: the lock holds until trigger 14, Kelland's room or the end of the last lever's scene, and it goes into a save made in between, for example at the save point of 1396. A dead hero, if swaps are free just then, is alive again at the same moment.

#### F8.3 The scene at the way in

Box x -65.6 to -21.7, y 8.4 to 38.7, z -1203.9 to -1176.7, first tick, once per load.

| Step | Ticks |
| --- | --- |
| Fade to black 0.5 s, not waited; hero held; wait | 30 |
| Shot 9 at half speed; fade in 0.3 s; wait | 96 |
| Shot 10 at half speed; wait | 60 |
| Line 2 (Roberta sees Kelland across the chasm), until closed | player |
| Shot 12 at half speed; line 3 (Tor), **not** waited; wait | 120 |
| Bolts slide out, waited; wait | 165 + 120 |
| Moving door on, held door and bolts off; its clip lowers it 2.4 over 805 ticks and runs on into the course; wait | 30 |
| Sound 4 (loop); line 4 (Roberta: the door is dropping), **not** waited; wait | 540 |
| Fade to black 0.5 s, not waited | - |
| Swaps allowed, switch to Tor, swaps locked; line 5 (Tor: split up), until closed | player |
| Hero to record 0 (-55.7, -3.4, -1210.0), free; camera 2; fade in 0.5 s, not waited; clock starts; sound 4 off | - |

Whichever hero walked in, the course begins with Tor.

#### F8.4 The clock

50.0 s, shown on screen, counting down (SPEC-0023, section 31). Each tick, with t seconds left, the door hangs 0.46 x (50 - t) below the place its own clip gives it. Until the clock has run out once, that clip place is itself 2.4 below the held door (F8.3), so at 0 s the door is 25.4 down; after the first run-out it is the held door's place, and 23 down at 0 s. At 10 s or less the figures turn red; from 5 s they flicker eight times a second between red and white, red while the whole part of 8t is even.

**At 0:** hero held; sound 5; clock off; fade out 0.5 s; moving door off, rising door on; shot 11; fade in 1.0 s; the door rises (480); swap back; fade out 1.0 s; hero to the checkpoint; its camera; fade in 2.0 s; clock 50 s again; free. About 750 ticks. If a fall or a death is being handled at that moment, only the clock stops and that handling goes on. No damage, no limit on tries.

**In the air at 0.** The hold stops the hero's run but not his fall. If he drops into a fall box while the scene runs, the fall is handled as in F8.6 beside it: black, checkpoint, clock 50 s, hero free, with the door still rising. The scene then ends as always and puts him back at the checkpoint with 50 s once more. During the scene the four levers show no prompt. (High for the script, Medium-High for the whole.)

#### F8.5 The four legs

| Leg | Hero | Start | Lever (trigger, place) | After it |
| --- | --- | --- | --- | --- |
| A | Tor | record 0 (-55.7, -3.4, -1210.0) | 15, (-236.4, -3.7, -1406.0) | Roberta at record 1, camera 3 |
| B | Roberta | record 1 (-26.6, -4.3, -1212.0) | 16, (132.7, -3.7, -1392.7) | Tor at record 15, camera 4, gate 3 rises |
| C | Tor | record 15 (-236.4, -3.7, -1406.0) | 18, (-115.8, 0.1, -1573.3) | Roberta at record 16, camera 5, gate 4 rises |
| D | Roberta | record 16 (132.7, -3.7, -1392.7) | 17, (22.4, -2.4, -1541.1) | Tor at record 8, no clock |

So each hero goes on from the lever that he or she reached before. Lever triggers are upright cylinders, radius 3.1, length 5.4. Each works once per load and needs only the Square press; the script does not demand an order. The order comes from the starts. It does not ask for the hero's body either: a shot of Roberta inside the cylinder and a fresh Square on the same tick pull the lever from afar, and the rest of the leg is saved (part I, I3.8).

A is a walk of about 300 units. B is a chain of stones, some of them bounce pads. C needs bounce pads and two slide lines. D is a walk with two jumps. All points: SPEC-0058, goals 543 to 546; pads and lines: SPEC-0033. Without bounce pads and grab lines leg C cannot be done. The three movable blocks are no help and are not needed (SPEC-0048); each push or pull plays sound 11.

**The four beams of leg B.** Four narrow beams, each 2.4 wide, stick out from the stone islands toward the bounce pads:

| Beam | From the island, at (x, z) | Tip at (x, z) | Height | Length outside the island |
| --- | --- | --- | --- | --- |
| 1 | (11, -1222) | (22, -1225) | -4.3 | about 11 |
| 2 | (57, -1255) | (62.5, -1262.5) | -2.8 | about 9 |
| 3 | (87, -1285) | (80, -1277) | -3.9 | about 10 |
| 4 | (116.5, -1291.5) | (126, -1311) | -2.9 | about 21 |

Their ground is of kind 6, one of the two kinds with the slow walk (SPEC-0033, Behaviors 4A.1 and 5.3). On a beam the hero walks at about 3.4 units a second whatever the stick or the run button says, against 19.3 at a run. All four from end to end cost about 15 of the 50 seconds. A hero who steps over the edge of a beam does not leap off, as he would from other stone; he lowers himself into a hang under the edge. Cross still jumps as usual, so a player may leap from the island over most of a beam. Beam 3 is met tip first: he comes to it from the pads. Build the slow ground and the hang: beams at full speed change both the timing and the danger of this leg. High for shapes, kind and rules; Medium-High for the time, which was worked out and not played.

**A good line through leg B** (worked out from the jump and pad numbers, not played; Medium): run from record 1 to beam 1, walk about 4 units of it and leap to the first pad, (24 to 36, -1235 to -1223); bounce to the long island; run to (57, -1255); leap past beam 2 to the pad at (59 to 70, -1277 to -1266); bounce to the pad at (72 to 83, -1272 to -1262) and from it over beam 3 to the island near (89, -1283); run to (117, -1291); leap along beam 4 to about z -1304 and walk the last 6 or 7 units, because no leap from the island reaches the next pad (about 34 away); press Cross just before the tip; then the four pads to the lever's island. This takes about 1,265 ticks (21 s). Walking every beam to its tip makes it about 1,750 ticks (29 s). Both fit into the 50 s. Cross must come before the tip: a hero who walks over the tip hangs from it as well. From the edges of the islands, which are ordinary ground, a running hero leaps by himself.

**A lever, common start:** clock off, sound 5; hero moved to the lever and held; hero animation 140; "not pulled" lever on; it plays, waited (56); "pulled" lever on; shot 11; 60; sound 6; the door climbs 0.046 a tick from where it was until it is up; sound 6 off; 60. The climb takes 10 ticks for each second that had passed, plus about 48. The 48 are the 2.4 that the scene at the way in lowered the door. After the first run-out the moving door is shown anew at the start of its clip, without that 2.4: from then on the climb is 10 ticks a second less about 4, and the door hangs 2.4 higher at every point of the clock.

Then:

- **15:** fade out (31); swaps allowed, silent switch to Roberta, locked; hero to record 1; camera 3; 60; fade in 1.0 s (61); checkpoint; clock. In all about 330 ticks plus the climb.
- **16 and 18:** fade out (31); switch to the other hero; hero to record 15 or 16; shot of the gate (shot 4 for lever 16, shot 5 for lever 18); 60; fade in 0.5 s (30); 60; gate rises with sound 13, waited (117); checkpoint; camera 4 or 5; clock. About 475 plus the climb.
- **17:** shot 12; held door and bolts on, moving door off; bolts slide in, waited (165); 30; shot 7; ramp 6 plays; Roberta walks to record 7 on it; 90; fade out (31); hero to record 18; switch to Tor (here the move comes first); shot 6; 60; fade in, not waited; 60; ramp 5 plays; Tor walks to record 6 on it; 120; fade out (31); Tor to record 8 (-47.6, 0.2, -1558.2); normal camera; both ramps go back; fade in (30); swaps blocked, then **free**; checkpoint record 8. No clock from here on. About 795 plus the climb.

The word "this lever is done" and the checkpoint are written at the **end** of the routine.

#### F8.6 Falling and dying

Eleven flat boxes under the course (ten at y about -54.5, one at -24.0 under the last island) catch a fall on the first tick. A hero's death does the same.

**Every deadly spot a hero can reach has a box above it.** Deadly floor without a box lies only west of the course, beyond a wall that stands 50 and more above it, so there is no ordinary death by ground here (High for boxes and walls; the jumps toward that side were computed, not played). **But two sloping rock terraces lie above the boxes, and there a fall is not caught:**

| Terrace | Where (x, z) | Height |
| --- | --- | --- |
| under the start of leg C | about x -250 to -120, z -1590 to -1440 | from about -16 down to -52 |
| under leg B | about x 20 to 160, z -1375 to -1200 | from about -17 at the outer side down to -47 |

A hero who falls on a terrace lands hard, takes no damage and is free, while the clock runs on. Nothing leads back up: the course is 12 or more above, and there is no ladder and no pad. He must walk or leap off the low side, where a box catches him, or wait for the clock. Medium-High (computed).

"After it" means that the last-lever word is on: the last lever's scene has ended, or trigger 14 was touched, whichever comes first.

| | Before the last lever | After it |
| --- | --- | --- |
| Clock | off, sound 5 | off (it was off already), sound 5 all the same |
| Fade out | 0.8 s | 1.0 s |
| Move | to the checkpoint, its camera, door back up | to record 8 |
| wait | 60 | 60 |
| Fade in | 1.0 s | 1.0 s |
| Clock | 50 s again | - |

A dead hero is put on his feet by the move about 48 ticks after he fell, **with 0 hit points**, before the game-over choice is made (SPEC-0055, section 5). So a death in the course is never a game over by itself, but his next hit is another death. Medium-High for the 0 hit points in play.

#### F8.7 The end (4.21c and 4.22)

| Trigger | Shape | When | Does |
| --- | --- | --- | --- |
| 14 | box x -68.1 to -46.4, y -3.5 to 11.4, z -1613.0 to -1591.0 | contact, once per load | clock off for good, last-lever word on, swaps free. It does not ask for any lever |
| 11 | cylinder at (-42.7, -0.3, -1673.0), radius 21.6, length 13.7 | first tick, once per load | swaps free; clock off; **104 and 353**; hero held; fade out 0.5 s; hero to record 9 (-42.9, 2.8, -1648.8); movie 65; stone figure off, effect 3 on; fade in 1.0 s; free; room word on |
| 12 | same axis, radius 0.54 | first tick, room word on | hero held; fade to **white** 0.5 s; 1353 loads |

After the movie nothing is on screen to say where to go: the exit is the centre of the room, where the figure stood. The hero stands 24 from it.

Lines 0 and 1 of this pack (Kelland speaking) are never shown by the script; what he says is in the movie. High.

The way out reads the arrival value of F3.4: record 1 of 1353 when the shrine was entered in this session, record 0 after a loaded save.

#### F8.8 The course can be cut short

The ramps are not only scenery. A hero can walk up one before its lever is pulled and leap to the last island, where trigger 14 takes the clock and the lock away without asking for a lever.

| From | Ramp | Gap to the nearest ground of the last island | Drop | Then |
| --- | --- | --- | --- | --- |
| third lever's island (Tor, leg C) | 5 | 9.8, from (-94.5, 12.1, -1569.0) to (-85.0, 0.2, -1571.5) | 11.9 | walk to trigger 14 at (-57, -1602), about 40 |
| fourth lever's place (Roberta, leg D) | 6 | 12.8, from (4.5, 9.4, -1559.0) to (-6.5, -1.9, -1565.5) | 11.3 | walk to trigger 14, about 65 |

- A running jump covers about 14.1 on level ground (SPEC-0033, worked example B) and more with this drop, so both leaps are within reach. The slope is just flat enough for the jump button (upright part of the ground's direction 0.83; 0.82 is needed). The walls round a ramp face outward: its foot is a low edge of 0.5 to walk over, its sides and tip do not stop a hero who is on it. The jump must be a running one and must begin on the last 3 to 4 units of the ramp; begun lower down it ends on the ramp itself, which rises faster than the leap carries. From the tip the hero comes down about 21 to 22.5 away (ramp 5, about 76 ticks) or 20 to 21 (ramp 6, about 71 ticks), so 8 to 12 beyond the edge of the island. With the stick let go he covers only about 3 and falls short. High for shapes, rules and arithmetic; the leap was not played.
- What follows: Tor who leaps in leg C never needs levers 18 and 17, and Roberta in leg D does not need 17. The moving door stays where the clock left it; it is a picture, so he walks through it. Then Kelland's room works as always.
- Keep the ramps solid, and do not add a test for levers to trigger 14 or to the room: both would shut a way that the original leaves open. If a rewrite wants to close it, that is a change of the game.

### F9. Afterwards

Back in 1353, at record 1 or, after a loaded save, at record 0 (F3.4): 104 is on, so the district is friendly, the armour shop's door works, and the statues and the opening are dead with the closed look (F3.1). The shrine cannot be entered again. Kelland's statue in the hall and flag 691 follow at a later visit to 1411 (part C, C8).

### F10. After a load of a save

| Saved in | Found again |
| --- | --- |
| 1395 | 1393 beside it, freshly built (the save point stands where the cells name 1393); 696 on |
| 1393 | all doors shut, rooms not active; behind door 1 the second box makes them active |
| 1396 | 1394 or 1393 fresh. At the save point the swap lock of 1394 is already on and stays on (F8.2) |
| 1394 (point beside the held door, under trigger 14) | the whole course reset: levers up, swaps locked, clock off until the scene box is entered. The hero stands at the save point, past the course, and trigger 14 and the room work at once. The same when he walked back and saved **after** the movie: 104 and 353 are on, but the stone figure stands again, the room's scene and movie 65 play a second time, and only then does the centre let him out |

The chosen hero, items and flags come from the save (SPEC-0025). In every row the arrival value for 1353 is gone (F3.4).

### F11. What a rewrite most likely gets wrong here

1. **The door is built as a floor or a ceiling that hurts.** Symptom: heroes crushed, or blocked at the shrine. Rule: object 2 is a picture; only the clock counts (F8.1, F8.4).
2. **The lever makes the floor safe.** Symptom: the player strolls over; or, the other way, he can never cross. Rule: a lever switches off the wide box only; the small boxes always work and leave a lane (F4.2).
3. **A sunk floor is treated as a failure.** Symptom: reset, damage or no way on. Rule: riding down is the way to the lever; the floor rises only from the raise box, on the lower floor (F4.4).
4. **Both boxes of a floor share a lock, or the "down" word is tested before sinking.** Symptom: the hero is never freed or the sound loops on. Rule: independent runs, no test (F4.2).
5. **The hero falls while the floor sinks.** Symptom: fall clip, hard landing, dropping through. Rule: the gap stays under 3.0, his ground object stays the floor, the shot holds him (F4.3).
6. **The arrival fall repeats** when he walks back from 1395. Rule: only while 696 is off (F4.1).
7. **All neighbours are kept in memory.** Symptom: doors and guards keep their state on turning back, or 1394 starts its clock early. Rule: two packs at a time, and a pack that comes back is new (F2).
8. **Grunts are visible or come out through shut doors.** Rule: hidden until woken; 3 units behind doors, 10 once opened (F4.6).
9. **The guard-room plate "does not work".** Causes: rooms not active yet; the room is "alarmed" and the hero has not gone back through the entry box; the test asks him to stand on top of the raised plate; or room 4's plate is tried while room 3's guards are still being put back (F6.3).
10. **The bridge's picture and its wall are one object.** Symptom: he walks through a bridge that is still up, or stands before one that is down. Rule: opening frees the way 60 ticks after the picture ends; shutting blocks at once (F6.3).
11. **The hero change leaves the new hero where the old one stood.** Rule: switch first, then move the new hero to the record of the next leg, under a black screen. At the last lever the hero is moved to record 18 first and switched there; both orders must end with the new hero at the named record (F8.5).
12. **The lock on swaps blocks the script too.** Rule: the script opens it, switches, and closes it again; the switch is silent.
13. **The clock goes on during a lever scene** or restarts at the press. Rule: off at the press, 50 s at the end of the scene.
14. **A death in the course ends the game.** Rule: F8.6.
15. **The exit lands at the statues** or the hero is not moved. Rule: value 10 from the way in is still there, unless a save was loaded in between; then record 0 is right (F3.4).
16. **The opening stays open after the shrine is done.** Rule: closed look and no triggers with 104 and 353 on (F3.1).
17. **The eye over a drawbridge is the wrong way round, or is taken for a gate.** Symptom: the room looks calm when the plate is dead. Rule: eye open = alarmed, plate dead; eye shut = calm, plate works; open at load (F6.1).
18. **The guards are drawn all the time.** Rule: hidden on patrol until they notice the hero or an alarm runs (F6.1).
19. **The ramps are missing or are walls.** Symptom: nothing beside the last two levers, or a hero stuck there. Rule: solid ramps from the start (F8.1, F8.8).
20. **Low edges need a button or cannot be climbed.** Symptom: the player is shut in at the arrival of 1392, or stays on the water floor of 1393 after an alarm. Rule: the automatic hop (F4.1, F5, F6.3).
21. **The narrow beams of leg B are crossed at full speed, or the hero leaps off their sides.** Rule: slow ground, and a hang at the edge (F8.5).

### F12. Test list

| Setup | Action | Result |
| --- | --- | --- |
| 1353, 694 off | Press at A twice, B 6 times, C 7 times | On the last press: 694 on, scene of about 131 ticks, doors open |
| same | Press at A 3 times | A is not right; 7 more presses are needed |
| 1353, all right but C | Save, load | 270, 90, 45 again |
| 1353, 694 on, 104 off | Load, walk into the opening | 1392 loads without a button |
| 1392, 696 off | Arrive | Fall from 33.6 to 2.9; free after 180 ticks |
| 1392, no lever | Walk north from z -185 | Floor A sinks 21.12 in 49 ticks; largest gap under the feet 2.95 on tick 14, 0.39 on tick 26; free about 110 ticks after the first contact, at about -17.3; no damage |
| same, on the lower floor | Walk west through x -38 | Floor A is up again 48 ticks later, no camera |
| 1392, lever A pulled | Follow lane A | Floor stays |
| same | Walk straight along x 5 | Floor sinks; lever still pulled |
| 1392, north end reached | Go into 1395 to (-65, -505) and walk back | Floors up, levers pulled, no fall, side doors shut |
| 1392, door 1 shut | Run past it, 8 units from Grunt 14 (height ignored) | He sleeps on (3 x 1.75 = 5.25). With the door opened first he wakes (17.5) |
| 1393 fresh | Walk into the first box | Scene of about 980 ticks plus the walk; then plate 0 works |
| 1393, room 0 | Step to the plate | Wall gone after 247 ticks, free after 307 |
| 1393, room 1, bridge open | Step into the water | Nothing on the first tick of contact. On the second: alarm sound, guards ordered hostile, wall and gap back at once; plate dead until the entry box |
| 1393 fresh | Look at any drawbridge | Eye above it open; no guard to be seen without the cloak |
| 1393, any room but 0 | Walk through the entry box | 43 ticks later the eye begins to shut (117 ticks) and the plate works; rooms 3 and 4: room 4 about 350 ticks after room 3 while all four Warriors live |
| 1393, room 1, guard killed | Entry box again | Guard is back at home, hidden |
| 1394 | Enter with Roberta | Scene; Tor at record 0; clock 50.0 |
| 1394 | Wait 25 s | Door 13.9 below the held door's place; 11.5 if the clock ran out once before |
| 1394 | Wait 50 s | Scene of about 750 ticks, checkpoint, 50 s |
| 1394, leg A done in 20 s | - | Climb of about 248 ticks (about 196 if the clock ran out once before); Roberta at record 1; swap button refused |
| 1396, coming from 1393 | Press the swap button at x 0, z -1137 | Refused, although 1394 was never entered |
| 1394, leg C, lever 18 not pulled | Tor runs up ramp 5, jumps at the tip, walks to (-57, -1602) | Clock gone for good, swaps allowed; the door hangs where it was; the room starts the movie scene |
| 1395 or 1393, save, load, finish the shrine | Walk to the room's centre | 1353 at (193.1, 2.2, 0.1), not at (218.0, 3.0, -32.3) |
| 1392, after the arrival | Walk north from (6, 0) without a button | Hops onto the rim at z about -8, drops behind it, walks on past z -36 |
| 1393, on the water floor | Run straight at a platform edge | Hops up to about 9 by himself |
| 1394, leg B | Hold run along beam 4 from (116.5, -1291.5) | About 3.4 units a second, some 6 s to the tip; over its side edge he hangs, he does not leap |
| 1394, leg B | Fall off a stone | Black after 0.8 s, record 1, clock 50 s; no damage |
| 1394, leg C | Tor killed | On his feet at record 15 after about 48 ticks with 0 hit points; no game over |
| 1394, last lever | - | Tor at record 8, no clock, swaps allowed |
| 1394 | Kelland's room, then its centre | 104 and 353, movie 65, white fade, 1353 at (218.0, 3.0, -32.3) when no save was loaded since 1353, friendly |
| 1353 after it | Go to the statues | No prompt; opening shut |

### F13. Open points

- The leap from a ramp to the last island (F8.8) was computed, not played. Default if unresolved: build ramps, jump and trigger as given and let them decide.
- That the guards of 1393 are hidden until noticed or alarmed (F6.1) follows from the order of loading, not from a view of the running game. Default if unresolved: hidden.
- Whether a player can use the 0 hit points after a death in the course (F8.6) in any visible way, since no enemy lives there. No evidence. Default if unresolved: keep 0.
- The exact last tick of animations 81 and 82 in the entry-box reset (F6.3), one tick at most, since the clip's first tick depends on the order of script and enemies within a tick. Default if unresolved: 93 and 77.

## Part D: the Mortogs of the Park District and the Park Shrine (steps 4.23 to 4.28)

Covers pack 1363 (only the Mortog plate and the shrine door) and the whole of pack 1398. The frame of the city is part C. Positions are (x, y, z) in units; "distance" is horizontal unless said otherwise; 60 ticks are one second. "Point N" is entry N of the pack's own entry list. Confidence is High unless a line says otherwise.

### D.1 The whole chain

| Step | Place | What the player does | Flag that comes on | What it opens |
|---|---|---|---|---|
| 4.23 | Park yard | Drives four Mortogs onto the round plate | 692 | The shrine door |
| 4.24 | Trap hall | Steps on a plate, crosses without being hurt | 355 at arrival, 720 at the far end | The guards appear |
| 4.25 | Guard room | Beats three Minion Warriors | 721 | Double door to the Miamouse hall |
| 4.26 | Miamouse hall | Carries four Miamice into the cage | 722 | Gate to the arena |
| 4.27 | Arena | Gets six Evil Harrises to cross the beam | 723 | Gate to the Whinny field |
| 4.28 | Whinny field | Drives four Whinnies into four corner pens | 724, 356, 106, movie 67 | The circle in the middle takes the hero to the exit |

Rooms along +z: entrance 450 to 500, trap hall to 688, guard room 733 to 798, Miamouse hall 813 to 942, arena 1001 to 1091, Whinny field 1162 to 1251. Each room is shut from the next by a door that only the stage before opens.

### D.2 Can the player kill the animals? No

This decides whether the story can lock up, so it is stated first.

- Every Mortog, Miamouse and Whinny on the disc carries a pet type number in its placement: 1368, 1350 and 2335. The small changed creature of the arena carries 805.
- Before any hero attack touches a character, it asks that character whether it can be hit. The answer is no when the pet type number is one of the ten petpet numbers: 450, 703, 805, 1314, 1350, 1368, 1460, 2090, 2094, 2335.
- Tor's and Roberta's swings, Roberta's shots, the Mote power attacks and the automatic aim all ask this question. So all of them pass through the animals: no damage, no hit reaction, no spark, no sound, no entry in the hit list.
- The scripts of packs 1363 and 1398 do not protect the animals by a call, because they do not need to. They have no rule for a dead animal either, and none is needed.
- Consequences: the hit points in their monster rows (20, 5, 7) are never used in play; no kill is stored for them; a save or a door cannot lose one. The story cannot lock up in this way.
- Not covered: whether some attack that is not the hero's could reach them. The common enemies of the two packs aim only at the hero, and none stands in a room with the animals while a stage runs, except the Park's own patrols. No evidence of any such damage was seen. Default if unresolved: animals take no damage from anything.

A rewrite that lets them be hit creates a dead end that the original does not have. Put the question in one place, as a property of the character, not in each script.

### D.3 Step 4.23: the Mortog plate (pack 1363)

#### Start state

- Four Mortogs belong to the pack itself, so they are present on every visit, before and after the puzzle: (9.07, 394.47), (-29.27, 349.05), (-16.95, 330.75), (11.26, 327.93) in x and z, all facing +z. Put them on the ground at load.
- Their yard is navigation mesh 3: 68 triangles, x -38.6 to 38.6, z 323.1 to 400.3. The plate area is part of the mesh, with no hole.
- Target zone: a disc round (0.0, 361.73) of radius 5.20 (squared 27.08). Height is ignored. It is smaller than the plate's trigger, which has radius 7.0.
- Every load of the pack sets the zone, the hold time (25 to 30 seconds) and the count of holding Mortogs (0), whatever flag 692 says.

#### How a Mortog moves

One step per tick. Four states.

| State | What it does | Ends when |
|---|---|---|
| Idle | Stands. A timer drawn as a whole number of seconds from 2 to 8 | Hero nearer than 5: flee. Timer out: picks the centre of a random triangle of the yard and wanders |
| Wander | Walks to its goal, 1.96 units per second on average | Hero nearer than 5: flee. Goal nearer than 2: idle with a new timer |
| Flee | See below | See below |
| Hold | Stands still. Does not look at the hero at all | Its timer runs out |

**Flee, each tick, in this order.**
1. If the Mortog is nearer than 5.20 to the zone centre, it goes into hold: the count rises by 1 and it draws a hold time. The rest of the flee step still runs in this tick.
2. If the hero is nearer than 15 and the point 8 units straight away from the hero lies on the yard mesh, it moves toward that point. It walks when the hero's squared distance is above 112.5 (10.6 units) and runs otherwise (5.96 units per second on average).
3. Otherwise it becomes idle.

**Wander keeps out of the zone.** On each wander tick, look 6 units ahead along its facing. If that point's squared distance to the zone centre is below 54.16 (twice the squared radius), the goal becomes the Mortog's own position plus 81.2 units (three times the squared radius) straight away from the centre. So a Mortog never settles on the plate by itself: it has to be fleeing when it gets there.

**End of a hold.** The count falls by 1 and the Mortog wanders. Its new goal is a point 4 to 8 units from the *world origin*, in the direction from the zone centre to the Mortog; its own position is not added. That point is far outside the yard, so in practice it is overruled at once by the wander rule or the Mortog pushes against the yard's edge until the hero scares it. Reproduce it.

#### The plate and the gate

| Count change | What the script does |
|---|---|
| Count goes up | Camera shake (strength 1.0, 0.3 seconds) only when the count is below 4 and higher than the number of shakes given so far in this visit. So there are at most three shakes a visit, and a count reached a second time gives none. On every odd-numbered rise of the visit (1st, 3rd, 5th, 7th and so on) both hold limits grow by 5 seconds. The plate sinks one notch: 11 ticks, sound 11 on during the move |
| Count goes down | The plate comes up one notch the same way |
| Count is exactly 4 when read | Solved (below), after the notch |

- The count is read once, then the notch is played, then that same reading is tested against 4. A change of two during one move gives one notch. A Mortog that lets go during the last notch no longer matters.
- Hold times in a run without losses therefore are: first Mortog 25 to 30 seconds, second and third 30 to 35, fourth 35 to 40. Each time is drawn when that hold starts and is not changed later. The first one is the player's limit: at least 1,500 ticks to bring the other three.
- Rises are never taken back. A Mortog that lets go and is driven on again is a new rise, so later tries in the same visit hold longer: a hold that starts after five rises lasts 40 to 45 seconds, after seven 45 to 50. A new load starts at 25 to 30 again.
- **Solved:** both hold limits become 0, which means "for ever"; camera 4; the shut gate is hidden and the opening gate shown; sound 7; the gate opens (53 ticks); 1.0 second; the camera returns; flag 692. About 113 ticks. The door accepts the hero in the same visit.
- **Hero on the plate.** Only his body counts, within 7.0 of the centre, and only while the puzzle is unsolved. The plate sinks the rest of its way, one step a tick with sound 11 (40 ticks from the top, 10 fewer for each notch already down); then the shut gate is hidden and the opening one plays (53 ticks, no sound of its own). When he has left, the plate comes up again and the gate shuts with sound 8 (41 ticks), unless the puzzle was solved meanwhile. The first time in a visit camera 4 shows both halves, each followed by 1.0 second and the camera's return; later times have no camera. This is only a hint: the door still refuses. Standing there also keeps every Mortog away.
- **The door** is a box x -3.2 to 3.8, y 0.1 to 18.5, z 448 to 455. Square: with 692, or the puzzle solved in this visit, or 355, it loads pack 1398; otherwise it shows its line 0.
- **What is solid here.** The gate is only a picture, shut, moving and open: x -4.3 to 4.9 at z 455, it rises 16.9. It stops nobody. Behind it is a shallow niche with a solid back wall at z 456.7, so the hero gets no further whether it is open or shut; only Square at the door takes him in. The plate is solid and carries the hero: eight-sided, 11.6 across, top 1.0, on a round base 15 across with its top at 0.4. Its whole way down is only 0.25, slow at both ends, a quarter of that for each notch.
- **After a load with 692 on** the gate is drawn open and the plate is drawn *up* again, not sunk.
- Coming back from the shrine the hero stands at (0.32, 9.31, 447.83) facing -z.

#### The odd count (reproduce, or cure as below)

Two things raise the count for the rest of the visit although nobody holds.

**Case 1, rare.** If step 1 of the flee starts a hold and step 3 of the same tick makes the Mortog idle (the hero is 15 or more away, or the point 8 units off is not on the mesh), the count stays raised. On this disc the plate lies more than 8 units inside the yard on every side, so only the "15 or more away" case can happen.

**Case 2, walking away.** Characters farther than 280 units from the hero (height included) are taken out of play and come back, at the place where they were, when he returns. They start afresh in idle. A Mortog taken out while it *holds* never lowers the count again. So a player who puts two on the plate, walks to the far end of the Park and returns finds the count still 2 with nobody holding, and each repeat adds more.

- One to three such extra counts *help*: fewer real holds are needed.
- Five or more counts at the test never solve the plate, because the test is "exactly 4". The way out is to leave the pack and come back, which sets the count to 0.
- Default for a rewrite: when a holding Mortog is taken out of play, lower the count by 1. The player loses nothing by it.

#### What is kept

Nothing until 692. Leaving, a game over or loading puts the four back at their places with count 0. With 692 on, the gate is open at load and the thread does not run; the Mortogs still wander and still hold for 25 to 30 seconds when chased onto the plate.

### D.4 The Park Shrine: arrival, leaving, loading

| Item | Rule |
|---|---|
| Way in | Only the Park door above. The hero stands at (0.1, 1.36, 453.16) facing +z; camera distance 10, angle 0 |
| Way out | Door 0, the plane z 449.9, x -15.7 to 15.7. Prompt 13 "Enter"; it loads only on Square, never by walking into it (High). It is in reach from 3.525 before the plane, and the arrival point is 3.26 before it, so the prompt already shows when the hero has just come in (computed). No flag is asked for: he may leave whenever he can walk to it (not during the arena stage, whose gate is shut). Loads pack 1363 at the point above |
| At every load | Flag 355 comes on, so the Park door opens for good |
| Save points | Two: (0.0, 485.3) near the entrance and (0.0, 741.0) at the start of the guard room |
| Chest | One, sealed, at (84.4, 740.9), beside the start of the guard room (SPEC-0048, "Element gate on hits"). Its seal is of the Shadow kind: only an attack with a Shadow Mote or a Nova Mote in use breaks it. It holds no fixed item; it pays one roll of drop group 3 (SPEC-0021): 30 in 100 for 400 to 1,000 Neopoints, otherwise one item of that group. No stage needs it. There are no pots |
| Music, talk | The script has no talk line and no music call. It never holds the hero by a call of its own; its camera shots do that (below). The area's own music plays |
| Light, effects | The characters go dark in the Harris arena; fountain, bowl fires and sprays: part J, J10.1 and J10.2 |
| Dark clouds | Four cloud layers of its own, each about 659 by 659, seen from every room; all need 332 on, and each goes with its legend's flag (SPEC-0046, "World tree", the world layer mask). Lowest corner and height: Park (106) (-333, 36, -849), 109 high; Bazaar (104) (-661, 92, -102), 119 high; Money (102) (214, 72, -329), 101 high; Arena (100) (-329, 64, 881), 154 high (High for place and flag) |
| Hostile or friendly | No Park enemies here. With 106 on, no characters load except the arena's two hidden ones |

**What each load builds.** The stages are remembered one by one by flags 720 to 724. For each flag that is on, its door stands open. The room of the first unfinished stage gets its characters:

| First flag that is off | Characters loaded at arrival |
|---|---|
| 720 | Five Drackonacks |
| 721 | Three Minion Warriors |
| 722 | Four Miamice, cage count set to 0 |
| 723 | The four Whinnies (not the Harrises: those come when the hero enters the arena, and replace the Whinnies) |
| 724 | The four Whinnies |

Only one of these groups is in memory at a time. Loading a group removes the one before it.

**A game over or leaving** in the middle of a stage starts that stage again. When only one hero dies, the partner takes over and nothing is reset; the loss of health trips an armed trap, though. A death in the swamp of D.7 loads nothing either. A new start undoes the stage: a caged Miamouse and a penned Whinny are back in their field. Two things are remembered like any kill: a dead guard, and a Harris removed by the beam. The second matters only when the arena was started from outside (D.8), because a hero inside it cannot leave or save during the stage. Finished stages stay. A game over goes back to the last save.

**Walking far away without leaving.** Characters more than 280 units from the hero are taken out of play and start afresh when he is near again, at the place where they stood. In this pack that happens only when he walks from the later rooms back to the trap hall or the entrance (the save point at z 485). There the zone rule (SPEC-0006) also takes out of play, at any distance, what stands at the front of the Miamouse hall, in the arena or in the Whinny field; the cage and the guards go by distance only. The save point at z 741 is near enough to the cage. What it does: a penned Whinny is not counted while it is out of play, and is counted again when it is back, because it stands in its pen and picks that pen's mesh again; a caged Miamouse can be caught again (D.7).

**Some scenes stop the per-tick routine.** The script has one routine that runs every tick. Three scenes are played by that routine itself: the trap tripping, the guards' door and the cage gate. While one of them waits, no Harris or Whinny is tested against triggers and no other stage is looked at. All scenes that a trigger starts (trap plate, arena start, a Harris pass, pen plates, the circle) run beside it, one at a time per trigger, and stop nothing. The routine's order each tick: triggers for the Harrises, then the Whinnies; protection of the Drackonacks and Harrises; Harrises back to full health while the arena stage runs; trap hall; guards; cage; pens.

**Roberta's shots count as contact.** A flying shot of hers that touches a trigger of this pack fires it like a body, wherever she stands herself (High for the rule, not played). It is refused only by the beam (D.8). So a shot can end the trap hall, start the arena or use the circle. In pack 1363 the plate and the door refuse shots.

**Sounds of the doors.** Each leaf or gate plays one cue for as long as it moves, at its own place: cue 7 when it opens (the leaves of the trap hall, the guards' door, the cage gate, and after the sixth pass that same gate again together with the arena's far gate), cue 8 when it shuts (the trap's closing leaves, the arena gate behind the hero). The trap plate and the pen plates have no such cue. How it works: SPEC-0031, Animated-object sounds (High).

**The camera's return frees the hero.** Every scene of D.3 and of the shrine that names a camera is a shot, and a shot holds the hero: from its first tick he stands still and cannot be hit, until the camera returns and he is put in his free state (part C, C0, rule 1; High). He can move only while no shot runs yet: during the 21 ticks in which the trap plate sinks, the first 13 ticks of a Harris pass, and while the Mortog plate moves.

**Where the shots stand** (High). All eight are still pictures with focal length 791.4; none moves or ends by itself.

| Camera | Shows | Eye | Looking along |
| --- | --- | --- | --- |
| 4 | door of the trap hall | (11.18, 19.21, 645.80) | (-0.165, -0.505, 0.847) |
| 5 | guards' double door | (-1.14, 28.10, 748.88) | (0.017, -0.275, 0.961) |
| 6 | cage gate | (0.68, 21.57, 933.15) | (-0.024, -0.100, 0.995) |
| 7 | arena, start of a pass | (0.44, 19.31, 1032.02) | (-0.002, -0.560, 0.828) |
| 8 | second walk, passes 4 to 6 | (2.51, 39.67, 1062.02) | (0.603, -0.626, 0.495) |
| 9 | second walk, passes 1 to 3 | (-0.39, 44.54, 1060.37) | (-0.489, -0.674, 0.554) |
| 10 | gate behind the hero, arena start | (0.61, 31.06, 1028.20) | (0.010, -0.325, -0.946) |
| 11 | gate ahead, after the sixth pass | (0.31, 29.88, 1066.49) | (-0.003, -0.325, 0.946) |

### D.5 Step 4.24: the trap hall

- A double door across z 688.5 to 689.0 (x -6.8 to 6.9, 16 high) is **shut after the load**. The end trigger is just behind it.
- The plate: a round trigger at (0.0, 617.3), radius 2.9.
- In the order of the disc: a Drackonack (55 health) at (98.5, 640.0); Giant Drackonacks (300) at (20.8, 618.0) and (-8.3, 658.1); a Drackonack at (-97.4, 617.5); a Giant at (-97.4, 685.7). In that order they patrol points 2 to 12, 13 to 18, 19 to 22, 23 to 28 and 29 to 32, always onward and from the last point back to the first. At each point they pause for a random 0 to 500 ticks. Fight values: SPEC-0064, "Drackonack and Giant Drackonack".
- They take hits and react, but **lose no health, ever**.
- They walk straight along their paths and do not go round each other; only the push of the bodies keeps them apart.

| Tick | Hero steps on the plate |
|---|---|
| 0 | His health is stored; the trap is armed; the plate sinks (21 ticks) |
| 21 | Camera 4; both door leaves swing open (61 ticks) |
| 82 | The camera returns; hero free |

While armed, each tick:
- The trap trips if one of the five is in its hit reaction, or if the selected hero's health is lower than on the tick before. The cause does not matter. Healing never trips it.
- Changing to a hero with fewer health points trips it as well.

| Tick | The trap trips |
|---|---|
| 0 | Disarmed; the open leaves are swapped for a second pair that swings shut; camera 4 |
| 41 | The wait for the leaves ends (the slower leaf needs 4 ticks more) |
| 101 | The camera returns; the plate comes up (21 ticks) |

Then the hero steps on the plate again, as often as needed. He must leave it and enter it anew. Camera 4 holds him until tick 101. The script itself would take a new step from tick 0 on, so a shot of Roberta's still in the air can arm the trap again earlier.

**Trip in the first 21 ticks.** The trap is armed at tick 0, but the leaves open only when the plate is down. If it trips in between, the plate's own scene still goes on: at its tick 21 it hides the closing leaves and opens the door. The door then stands open with the trap off, and nothing can shut it until the plate is stepped on again. This helps the player. Default for a rewrite: keep it, or let the trip end the plate's scene.

**Done** when the hero's body (or a shot of Roberta's) touches the end trigger (x -7.4 to 7.4, z 689.5 to 701.3). Flag 720; the Drackonacks vanish and the three guards load. No scene. The door stays as it is. If a shot of Roberta's gets there while the leaves are closing, the door is shut for this visit and the plate is dead: she must leave by the exit and come back, and then it stands open (part K, K5).

### D.6 Step 4.25: the guards

- Three Minion Warriors, 100 health each, at (-0.1, 744.5), (9.7, 777.8), (-9.7, 779.1), facing +z, away from the hero as he enters. They wander over a square of side 32 round their places. Goals for walking come from mesh 5 (68 triangles, z 733 to 798). Fight values: SPEC-0064, "Minion Warrior".
- No gate shuts behind the hero; he may go back to the save point at z 741, which lies inside this room.
- The script counts the dead each tick and acts on the tick after the count reaches 3.
- A dead guard stays dead when the hero leaves by the exit or saves: kills are remembered. So the stage can be finished over several visits.

| Tick | Third guard dead |
|---|---|
| 0 | Camera 5; both leaves at (-6.8 to 6.4, 820.4 to 820.8) open (49 and 57 ticks; the script waits for the second) |
| 57 | Flag 721; the Miamice load |
| 117 | The camera returns; catching is switched on; cage count 0 |

### D.7 Step 4.26: the Miamice and the cage

#### Places

| Thing | Place |
|---|---|
| Miamice | (67.45, 835.20), (-25.01, 907.23), (-67.95, 842.98), (-33.40, 931.19) |
| Field | Mesh 15: 66 triangles, x -92.8 to 95.0, z 812.9 to 942.5 |
| Cage | Mesh 16: two triangles, x -2.54 to 2.15, z 915.85 to 919.57. It fills a hole of the same shape in the field; there is no gap between them |
| Gate | x -4.8 to 5.6, z 988 to 991; rises 18.3 |

#### The swamp kills the hero

The hall is no plain floor. A swamp lies across it between the entrance and the cage, a flat deadly floor at height -7.05 that shows wherever the ground dips below it (High for the places):

| Pool | Where it shows, about |
|---|---|
| West | x -112 to -34, z 858 to 900; widest at z 880 |
| Middle | x -18 to 20, z 878 to 889, straight on the way from the entrance to the cage |
| East | x 46 to 94, z 856 to 900, with an arm 8 to 16 wide that runs on to (32 to 46, 957) |

- Two dry ways lead through between them: x -33 to -20 and x 20 to 44. Each has a raised hump in the middle, top 2.4 and 4.5.
- There is a third, longer dry way: along the east bank (x about 88 to 98), up the steps at (80, 936 to 956) to the ledge of height 9.6 along the north wall, west over it past the end of the arm, and down the middle steps at (0, 956) to the cage. In the west there is none, because that pool reaches the wall (Medium-High: computed from floor and walls, not walked).
- Two of the four Miamice, (67.45, 835.20) and (-67.95, 842.98), start on the entrance side and have to be carried across. The other two start on the side of the cage.
- The disc holds a second deadly floor of the same outline 1.8 lower, without a respawn record. The upper one is always met first. A build that picks the lower one turns every fall into a game over (High).
- A hero who comes down on the swamp dies the deadly-ground death with a respawn record (SPEC-0055, section 8A): death clip 136, no splash; after a little more than 1.5 seconds the **same** hero stands at (0.0, 9.87, 827.0), facing +z, in the rising state for 81 ticks, with 5 health less, but never below 1. No game over, no change of hero, no load.
- So the stage goes on: caged Miamice stay caged and the count stays. A Miamouse he was carrying is let go; over the swamp it is on neither mesh and goes back to its first place (High for the rules, not played).

#### A free Miamouse

- **Wander.** Walks to the centre of a random triangle of the field; within 1.0 it pauses for 120 to 210 ticks. While the pause counts down it plays its little emote each time the timer stands at a multiple of 90. It can be caught in this state only.
- **Notice**, each tick, with the hero nearer than 10:
  - hero standing still: **never** noticed, at any distance;
  - hero sneaking: noticed only inside 57.3 degrees to either side of where it looks;
  - anything else: noticed. "Standing still" is only the plain stand. A hero who swings, holds up his shield, picks up or **carries another Miamouse** is noticed even when he does not move, so the way to the cage should keep 10 units away from the free ones (High).
- **Flee.** Runs; cannot be caught.
  - Hero within 20: steps of 4 units straight away from him. If that point is off the field, or it bumped into something, it runs to the centre of a random triangle more than 10 from the hero.
  - Hero beyond 20: runs to the centre of a random triangle more than 30 from him, and on arrival (0.5) wanders again.
- "Centre of a random triangle more than R away": draw up to as many triangles as the mesh has; take the first that fits; if none fits take the last one drawn.

#### Catch, carry, drop

1. **Prompt "Catch Miamouse"** when catching is on, the animal is wandering or pausing, nearer than 4.0, and the cosine between the hero's facing and the direction to it is above 0.5 (60 degrees). All tests are strict. Works for both heroes.
2. **Square:** the hero plays the pick-up (clip 178). From the second tick on the animal hangs at his attach point and its own thinking is stopped.
3. **Carrying:** stands (179) or walks (180). The hero turns toward the stick at 0.25 per tick. He cannot be hit while carrying. The prompt is "Drop Miamouse". Until he has put it down he cannot attack, jump, change hero, save or use a door; Square always means "drop" (High).
4. **Square:** puts it down (181). One tick later the animal is let go: moved 1.0 forward along the hero's facing, speed 0, falling clip 13.
5. Anything else that ends the carry (an event that changes the hero's state) lets it go at once in the same way.

#### Where it lands

| At the end of the landing clip it is | Result |
|---|---|
| Inside the cage rectangle | Counted. It stays there, wanders between the two triangles, and can never be caught again |
| On the field | It flees; catch it again |
| On neither mesh | It is put back at its first place |

- Being in the cage is tested by x and z only; height is ignored. The hero has to stand so that the point 1.0 ahead of the held animal is inside; from any side of the cage, close and facing its middle, works.
- While it falls inside the cage it is moved every tick to the centre of one of the two triangles. It may flicker between them until it lands; that is only looks.
- Nothing is counted at the drop itself, only when the landing clip has ended.

| Tick | Count reads exactly 4 |
|---|---|
| 0 | Camera 6; the gate rises (41 ticks) |
| 41 | Flag 722 |
| 101 | The camera returns |

#### A caged Miamouse after a long walk

If the hero goes more than 280 units from the cage (into the trap hall) and comes back, a caged Miamouse starts afresh: it wanders inside the cage, but it can be caught once more, and dropping it in the cage again adds 1 again. In the original fewer than four animals can thus fill the count. Nothing locks up. Default for a rewrite: keep it caged and not catchable.

#### The count that outlives a load

The cage count and the catching switch belong to the program, not to the pack. Only two things write the count: "catching on" sets it to 0, and a delivery adds 1. A load does not touch it. The cage check of this pack runs from the first tick, even while earlier stages are unfinished.
- Symptom in the original: cage four Miamice here, then load a save from before the guards were beaten without switching off. The gate scene plays right after arrival and flag 722 comes on early. The player gains a stage; nothing breaks.
- The other user of the count, pack 1163, ends on 5, which does not match. Only a player who leaves 1163 with exactly four caged and enters the shrine without switching off sets the scene off in the same way.
- Default for a rewrite: set the count to 0 at every load of this pack. This is safe, because the four Miamice are back on the field after a load anyway.

### D.8 Step 4.27: the Harris arena (all six in one visit)

#### Places

| Thing | Place |
|---|---|
| Floor | Mesh 0: 88 triangles, x -45.7 to 46.2, z 1000.7 to 1091.2, height 9.6 to 11 |
| Start trigger | Box x -44.0 to 44.8, z 1007.2 to 1079.8 |
| Gate behind the hero | x -4.8 to 5.6, z 988 to 991; falls 18.1 |
| Beam | Column x -0.70 to 1.51, z 1042.40 to 1044.61, from height 6.8 up to 61.8; centre (0.405, 1043.51) |
| Harrises | (30.4, 1076.7), (30.4, 1051.7), (30.4, 1024.3), (-30.6, 1051.7), (-30.6, 1076.7), (-30.6, 1024.3), all turned toward the middle |
| Twelve scatter points | (-33.1, 1012.9), (30.6, 1012.7), (-0.2, 1011.5), (-34.2, 1033.9), (-35.0, 1059.2), (32.9, 1035.8), (34.5, 1063.1), (0.0, 1073.2), (-15.5, 1031.0), (16.6, 1031.5), (17.0, 1059.6), (-15.7, 1059.8) |
| Way ahead | Gate x -4.8 to 5.6, z 1098.8 to 1100.2 |

#### Start

| Tick | Hero enters the start trigger (first tick of the contact only) |
|---|---|
| 0 | Camera 10; the gate behind him falls (41 ticks) |
| 18 | Camera shake: strength 0.7, 0.3 seconds |
| 41 | Gate shut |
| 101 | The camera returns; the stage is on; the six Harrises start to load (the hero does not wait for them) |

The gate keeps the hero in until the sixth pass. The exit and both save points are behind it. **This gate is what makes the stage safe**; see D.12.

**Started from outside.** The start scene does not ask who touched the box or where the hero is. A shot of Roberta's from south of the open gate (z below 988) into the box (from z 1007.2) starts it with her outside, and the gate then shuts her out (High for the rule, not played). The Harrises load and wander; now and then one crosses the beam by itself, so the stage can still end after some minutes. But she can also save or leave after a pass, and then the removed Harrises are gone for good: a dead end. Default for a rewrite: let only the hero's body start the arena.

#### The Harrises

- 75 health, but they lose none, and they are set back to full every tick. Hits still make them react.
- They wander the whole floor without pause. Each notices the hero for itself (standing within 21 units, walking 45, running 52.5). They belong to no alarm group: a hit or a notice involves only that Harris, and the others go on wandering.
- In a fight a Harris stays 7 to 14 units from the hero. It never swings while the hero looks at it; it swings (10 damage) only when both face the same way. Full values: SPEC-0065, "Evil Harris".

#### How one gets into the beam

The beam does not pull, and no rule keeps them out of it. Three ordinary movements bring a Harris there:

| Movement | Value |
|---|---|
| Wandering | 7.5 units per second, from triangle centre to triangle centre, 50 units a leg on average (6.7 seconds). 6 legs in 100 cross the beam. One Harris needs about 110 seconds on average; the first of six that all wander about 20 seconds (Medium-High, computed with straight legs, not timed in play). A Harris that fights does not wander |
| Backing away | When the hero is nearer than 7, it backs straight away from him at 15.9 units per second until he is 8.4 to 12.6 away |
| Knock-back from a melee hit | About 14.6 units straight away from the hero in 116 ticks |

So the player puts the Harris between himself and the beam, then closes in or strikes. Shots are of no use: it dodges 99 of 100.

**Contact test.** The script tests the six Harrises against the trigger list every tick. The volume is widened by the walker's own size, so the middle of the Harris may be up to about 2.1 from the centre along x or z. The pass is refused when:
- the stage is not on, is done, or a pass is running;
- the one that fired is the hero, or the hero has been in the column within the last three ticks;
- the fire comes from an attack: the Harris is in the hitting part of its swing.

The hero should therefore stay out of the column himself.

#### One pass

| Tick | What happens |
|---|---|
| 0 | Count + 1. Fade to black (0.2 seconds; the wait ends on the 13th tick) |
| 13 | The other Harrises are each put at a random scatter point (two may get the same) and stand idle. The one in the beam is removed for good. Its double appears where it was. Camera 7. Fade in, 30 ticks |
| 43 | The flash (effect 17) at the spot, height 10.15; it is started for one tick only |
| 44 | The double is gone and a small creature stands there. It walks to its first goal at z 1089.35 (stops within 1.1) |
| 254 | It is put at a second point near the way ahead and walks to the same line; camera 9 for passes 1 to 3, camera 8 for 4 to 6 |
| 555 | Effect stopped once more. Fade to black (0.5 seconds; 31 ticks) |
| 586 | The creature is gone; the remaining Harrises wander again; fade in; the camera returns; the next pass is possible |

- First goals for passes 1 to 6 by x: -39.7, -29.5, -18.9, 19.9, 30.5, 40.0. Second start points: (-13.4, 1069.9), (-12.1, 1071.3), (-8.1, 1075.1), (10.8, 1076.7), (13.4, 1073.2), (15.0, 1071.9).
- About 9.8 seconds a pass. A waited fade of n ticks holds the script n + 1 ticks for the lengths used here (SPEC-0052); a waited clip or pause holds it its own length.
- The hero is held from tick 13, when camera 7 starts, to tick 586, wherever he stands. Nothing can hit him in that time (High).
- The flash and the double use the place of the Harris at the contact, not the centre of the beam.

**After the sixth**, from tick 586 of that pass: the stage is done; camera 11; the gate behind the hero opens and the gate ahead rises (41 ticks). At tick 627, all in one tick: flag 723; the Whinnies start to load, which clears the arena; the camera returns.

### D.9 Step 4.28: the Whinnies and the four pens

#### Places

| Pen | Pen point (x, z) | Inner area (counts) | Entrance area (catches) |
|---|---|---|---|
| 1 | (33.62, 1173.95) | Mesh 7: x 27.8 to 39.5, z 1168.0 to 1179.7 | Mesh 11: x 16.8 to 45.3, z 1161.9 to 1192.0 |
| 2 | (-31.61, 1173.95) | Mesh 8: x -37.7 to -26.0, z 1168.0 to 1179.7 | Mesh 12: x -43.9 to -15.7, z 1161.4 to 1191.9 |
| 3 | (-31.61, 1240.56) | Mesh 9: x -37.7 to -26.0, z 1234.4 to 1246.1 | Mesh 13: x -43.7 to -18.6, z 1226.1 to 1250.9 |
| 4 | (33.87, 1240.56) | Mesh 10: x 27.5 to 39.2, z 1234.4 to 1246.1 | Mesh 14: x 19.0 to 45.1, z 1226.5 to 1251.3 |

- The inner and entrance areas are round shapes, not boxes; use the disc's triangles.
- Whinnies: (22.0, 1185.5), (25.0, 1232.6), (-20.7, 1226.4), (-21.7, 1189.8).
- Field: mesh 6, 48 triangles, x -34.4 to 35.2, z 1177.6 to 1241.5. Each entrance area overlaps a corner of the field: about 55, 48, 30 and 31 square units for pens 1 to 4. The inner areas do not touch the field. So a Whinny can only get in through "led", below.
- The meshes are stored at different heights than the floor. All "is it inside" tests use x and z only.

#### How a Whinny moves

| Mode (first that fits) | Rule |
|---|---|
| Penned | Walks between random triangle centres of its inner area, pausing 120 to 400 ticks. Never leaves. Ignores the hero |
| Led | Runs to the pen point on the entrance mesh; bodies pass through it. Within 3.0 of the point and inside the inner area: penned |
| Flee | From the hero nearer than 5, until he is farther than 8 |
| Wander | Random triangle centres of the field; run when farther than 10, walk when 3 to 10, then idle 120 to 400 ticks |

- **Being caught by a pen** is tested at the top of each *flee* tick only: inside the entrance area of a pen that has no Whinny yet. That pen is then taken for the rest of the visit. A Whinny that wanders into an entrance area is not caught, even in the middle of it, until the hero scares it.
- **Flee steps.** Away from the hero by 4 units, if that point is on the field and it is not blocked; run for at most 15 ticks or until 2.5 from the point. Otherwise run to the centre of a random triangle more than 10 from the hero, for at most 25 ticks or until 2.0.
- Speeds: run 13.51 units per second, the same as the hero's walk; walk 4.16. The hero's run is 19.29.
- A pen holds one. A second Whinny in the same corner is not caught; take it to another corner.

#### Flags 107 to 110 come on here too

The common Whinny rule of the farm (SPEC-0029, Behavior 5, "Group progress flags"; SPEC-0049) also runs in this field. Each tick, when the third Whinny takes its turn, it counts how many of the first three are penned (0, 1, 2 or 3) and sets flag 107, 108, 109 or 110 if it is still off. So 107 is on as soon as the Whinnies have loaded, and the fourth Whinny in that order never changes these flags. They are journal flags of the farm's round-up and normally on already; no stage of the shrine reads them.

#### The corner plates

- Each pen point has a round trigger of radius 6.1. They work only after flag 723 and before 724, and for anyone, the hero too.
- On entry the plate sinks (21 ticks). When the one who fired it has left, the plate comes up again (21 ticks), unless all four Whinnies are penned at that moment.
- They are **only looks**. Whether a Whinny counts is decided each tick by the mesh it belongs to, not by the plate.

#### The end

On the first tick on which all four belong to inner areas: flag 724; movie 67 is queued; the solid cover over the middle circle (x -0.9 to 2.0, z 1209.6 to 1212.1) vanishes; the glow (effect 15) starts; flags 356 and 106. All in one tick, before the movie starts. After the movie the hero is where he was, free, in the same loaded pack.

#### Way out

- The circle: a round trigger at (0.54, 1210.82), radius 1.1. With 356 on: white fade out (0.5 seconds, 31 ticks); the hero is put at (0.1, 1.36, 500.36) facing -z, toward the exit; fade in 30 ticks; effect 16; camera distance 15, angle half a turn: behind him, so the picture shows the way to the exit.
- Then he walks some 47 units to the exit door and presses Square at "Enter" (D.4). He may also walk back on foot; all doors are open.
- On later visits the cover is absent from the load, the glow over the circle runs from the load on, and the circle works.
- **Fauna is not in this pack.** No character with that name is placed here; the movie shows the awakening, and Fauna stands in the Hall of Heroes (character region 1412) afterwards.

### D.10 Tick table

| Scene | From | To hero free | Ticks |
|---|---|---|---|
| Mortog plate solved | Count seen at 4 | Camera returns | 113, after the last 11-tick notch |
| Hero on the Mortog plate, first time | Contact | Camera returns | 153 from a raised plate (40 + 53 + 60) |
| Hero off it, first time | Plate starts to rise | Camera returns | 141 (40 + 41 + 60) |
| Trap armed | Foot on the plate | Camera returns | 82 |
| Trap tripped | Loss of health | Camera returns | 101; plate up at 122 |
| Guards beaten | Tick after the third death | Camera returns | 117 |
| Cage full | Count 4 | Camera returns | 101 |
| Arena start | Entry | Camera returns | 101; the load of the Harrises starts then |
| One Harris pass | Contact | Camera returns | 586 |
| Last pass | Contact | Camera returns | 627; the load of the Whinnies starts then |
| Circle | Contact | Hero placed | 31 |

### D.11 What a rewrite most likely gets wrong

1. **Animals that can be hit.** Symptom: one dies and the stage can never end. Rule: the ten petpet numbers are never hit candidates (D.2).
2. **Mortogs never stay on the plate.** Cause: they were driven too slowly and only wander there, or the zone was taken as 7.0. Rule: hold starts only from flee, inside 5.20; a wandering Mortog avoids the plate.
3. **Mortogs run off the plate when the hero comes near.** Rule: a holding Mortog ignores him.
4. **The four never hold together.** Cause: hold time fixed at 25 seconds, or not made endless at 4. Rule: 25 to 30, then 30 to 35, then 35 to 40, longer after every second rise, and for ever at 4.
5. **The trap door is open from the start, or shuts for good.** Rule: shut at load, opens by the plate, shuts on any loss of health, can be opened again without limit.
6. **Drackonacks or Harrises die.** Symptom: fewer than six Harrises, stage stuck. Rule: they react but lose nothing.
7. **A Miamouse cannot be approached.** Cause: noticing by distance alone. Rule: a standing hero is never noticed, a sneaking one only from the front.
8. **A caged Miamouse is not counted, or is counted twice.** Rule: count once, when the landing clip ends, by x and z only.
9. **The arena gate is missing.** Symptom: the player leaves after two passes; the removed Harrises stay away, the count starts at 0 and six can no longer be reached. Rule: the gate falls at the start and rises only after the sixth.
10. **The beam never fires.** Cause: only the hero is tested against triggers. Rule: this pack tests ten characters against its triggers every tick; the hero never fires the beam.
11. **The beam is made to attract or to repel.** The original asks for a repel point before the Harrises exist, so it has no effect. Do neither.
12. **The next pass never comes.** Cause: the "pass is running" mark is not cleared, or the Harrises stay in their idle mode. Rule: both are reset at the end of each pass.
13. **Whinnies cannot be penned.** Cause: a hard wall between field and pen, or the pen test placed in wander. Rule: test the entrance area on flee ticks, then put the Whinny on the entrance mesh at once.
14. **Two Whinnies in one pen count as two pens or block each other.** Rule: a taken pen is ignored.
15. **The end waits for the plates.** Rule: count the Whinnies by mesh.
16. **The hero stands on the circle and nothing happens.** Cause: the cover is still solid after the movie, or the pack was built again and 356 was not read.
17. **Everything is built again after a death.** Rule: finished stages stay; only the current one starts anew.
18. **Counts are not lowered when an animal is taken out of play by distance.** Symptom: the plate stays half sunk with nobody on it. Rule: see D.3, case 2.
19. **All six Harrises attack at once.** Cause: they were given one alarm group. Symptom: none wanders any more, so none reaches the beam by itself, and the hero is crowded. Rule: each notices and fights for itself.
20. **The whole script stops during a Harris pass.** Symptom: the Harrises are not set back to full health while the pass runs. Rule: only the three scenes named in D.4 stop the per-tick routine.
21. **The swamp of the Miamouse hall can be walked through, or a fall into it ends the game or starts the stage again.** Rule: the same hero is back at (0.0, 827.0) with up to 5 health less; the cage keeps its count (D.7).
22. **The hero is thrown out of the shrine by walking near its entrance.** Cause: the exit loads on contact. Rule: "Enter" and Square (D.4).

### D.12 How each step can fail or hang

| Step | Can it lock up in the original? |
|---|---|
| Mortogs | Only when the count goes past 4 without being seen at 4, by the odd counts of D.3. Loading the Park again cures it |
| Trap hall | Only until the hero leaves and comes back, when a shot ends the hall as the door shuts (D.5, "Done") |
| Guards | No |
| Miamice | No |
| Harrises | Not when the hero walks in, thanks to the gate. Without it, yes, for good: removed Harrises are remembered, the count is not. The one way round the gate is a shot from outside (D.8, "Started from outside") |
| Whinnies | No |

Safe extra for a rewrite: if the arena stage is unfinished at a load, forget the removals of the six Harrises. This changes nothing in normal play.

### D.13 Tests

| # | Setup | Action | Exact result |
|---|---|---|---|
| 1 | Park, 692 off | Swing and shoot at a Mortog at 2 units | No damage, no reaction to the blow; it only flees |
| 2 | Mortog idle, hero at 5.0, then 4.99 | Wait one tick each | Nothing; flee |
| 3 | Mortog fleeing, 5.21 from the centre, then 5.20 | One tick each | Flees on; holds and the count is 1 (squared distance below 27.08) |
| 4 | One Mortog holding | Hero walks through it | It stays |
| 5 | First hold drawn as 25.0 s | Wait | It ends on its 1,500th hold tick; count 0; plate up one notch |
| 6 | Three holding | Fourth enters | Hold limits 0; gate opens; 692; door loads 1398 in the same visit |
| 7 | 692 off, 355 off | Square at the door | Line 0, no load |
| 8 | Shrine, first visit | Arrive, walk to z 688 round the plate | 355 on; door shut |
| 9 | On the plate | Wait | Door open at tick 82 |
| 10 | Armed | Lose 1 health | Door shuts; stepping on the plate again opens it |
| 11 | Armed, Tor 100, Roberta 60 | Change hero | Trips |
| 12 | Armed | Strike a Giant Drackonack | Its health stays 300; the trap trips |
| 13 | Two guards dead | Save at z 741, load | One guard left |
| 14 | Miamouse pausing | Hero stands still at 1 unit | Not noticed; prompt shown when he faces it |
| 15 | Same | Hero walks at 9.9; at 10.0 | Flees; no reaction |
| 16 | Hero sneaks at 5 units, behind it | - | No reaction |
| 17 | Miamouse 3.9 ahead; 4.0 ahead | - | Prompt; none |
| 18 | Carrying, drop lands at (0, 917) | Wait for the landing clip | Count 1; cannot be caught again |
| 19 | Drop lands at (6, 917) | - | Count unchanged; it flees |
| 20 | Three caged | Leave and come back | Four on the field, count 0 |
| 21 | Fourth caged | - | 722 on at 41 ticks, gate open |
| 22 | Enter the arena | Walk back at once | Gate shut at 41 ticks; no way out |
| 23 | Harris between hero and beam, 7 from the beam | Strike it | It slides through the column; count 1; five left |
| 24 | Hero stands in the beam | A Harris walks in | Refused |
| 25 | Pass running | Second Harris is moved | Not possible to fire until tick 586 |
| 26 | Five passes done | Sixth | 723; both gates open; four Whinnies present |
| 27 | Whinny wanders inside an entrance area, hero at 20 | Wait | Not caught |
| 28 | Same, hero comes to 4.9 | One or two ticks | Led to the pen point, then penned |
| 29 | Pen 1 taken | Chase a second Whinny there | Not caught |
| 30 | Three penned | Hero stands on the fourth plate | Plate sinks; stage not done |
| 31 | Fourth penned | - | Same tick: 724, 356, 106 on; movie 67 |
| 32 | After the movie | Step on the circle | White fade; hero at z 500.4 facing the exit |
| 33 | Two Mortogs holding | Walk more than 280 units away and return | Original: count still 2 with nobody holding. Rewrite default: count 0 |
| 34 | One Miamouse caged | Walk to the save point at z 485 and return | Original: it can be caught again. Rewrite default: it cannot |
| 35 | 106 on, new visit | Walk through | All doors open, no enemies, the circle works |
| 36 | Count goes 1, 0, 1, 2 | - | Shakes at the first 1 and at 2 only. The rises are the 1st, 2nd and 3rd, so the limits are 30 to 35 after the first and 35 to 40 after the third |
| 37 | Six Harrises wander, one notices the hero | Wait 100 ticks, the others out of their own notice range | Only that one fights |
| 38 | Trap armed at tick 0 | Lose 1 health at tick 10 | Trap off; at tick 21 the door opens all the same and stays open |
| 39 | Fresh game state with 107 off, 723 on | Arrive | 107 on once the Whinnies are loaded; none of 108 to 110 |
| 40 | Two Miamice caged, hero at 60 health | Drop into the middle pool at (0, 883) | Same hero at (0.0, 827.0), 55 health; two still caged; no load |
| 41 | Same, hero at 3 health | Same | 1 health |
| 42 | Just arrived, stick at rest | Wait; then Square | "Enter" shows and nothing loads; Square loads 1363 |

### D.14 Open points

- How often a Harris crosses the beam by itself is computed, not timed in play (Medium-High): 6 legs in 100. Default if unresolved: use the ordinary enemy rules and add nothing.
- The scene ticks follow from the lengths of the waits and clips; they were not timed in play (High for the sums). Loads from the disc come on top where a scene starts one.
- Damage to the animals from anything but the hero: no evidence of it (D.2). Default if unresolved: none.

## Part G: Heroes Rest, the six rooms, the lift and the temple (steps 4.32 to 4.37)

### G0. Scope and how to read this

This part covers the way from the Hall of Heroes to Jerdana: the west passage and lift (pack 1391), the hub of Heroes Rest with its six rooms (pack 1381) and the temple (pack 1382). The hall itself is part C; what follows in the hall is part B. The coloured light on the characters in the six rooms, the lamps and the torches of all three packs are in part J, J10.1 and J10.2.

Positions are (x, y, z) with y up. All three packs share one frame, so a place in one pack is the same place in the next. Sides are named by axis, not by compass: the roadmap's "south gate" is on the **+z** side of the hub. One tick is 1/60 s. "Feet test" means the test of SPEC-0028 for a hero in a flat box: his feet inside the box grown by 1.175 sideways and 1.175 downward, and at least 0.1 below its top. A wait of n seconds is given as 60 n ticks; the game may take one tick more. Lengths of camera tracks and clips are nominal, within 2 ticks. Every statement is High unless it carries another level. Routes were computed from the floors, walls and volumes on the disc and not played; they carry their own level.

Details beyond this part: SPEC-0037 (1391), SPEC-0042 (1381) and SPEC-0041 (1382) for every object and effect number; SPEC-0048, Movable blocks; SPEC-0033, Behaviors 9 (grab lines), 10 (bounce pad) and 50 (jumps); SPEC-0021, Motes and elements; SPEC-0064 for the Minions; SPEC-0055 for death.

### G1. The route as a checklist

| Step | Pack | What the player does | Needs | Sets |
| --- | --- | --- | --- | --- |
| 4.32 | 1391, 1381 | Walk from the hall's west passage down to the hub | 336 (part C) | nothing |
| 4.33a | 1381 | Six rooms, any order: stand on a pad, press Square, cross the room, strike the target | nothing | 708 to 713, one a room |
| 4.33b | 1381 | Push the block each room gives onto its spot in the hub | the room's flag | 714 to 719, one a block; the sixth opens the gate |
| 4.34 | 1391 | Walk +z through the gate onto the lift | gate open | nothing; asks for pack 1382 |
| 4.35 | 1382 | Step on and off six floor switches, then stand on the middle | - | nothing saved |
| 4.36 | 1382 | Light six pedestals | platform down | 98 and 337 with the sixth; movie 70 |
| 4.37 | 1382 | Walk to the centre of the ring | six lit in this same load | nothing; loads 1411 |

Rooms and blocks can be mixed: a block can be pushed as soon as its room is solved.

**The gate is a wall, not a flag test.** No code outside pack 1381 reads 708 to 719. The lift and the temple test no flag at all.

### G2. Pack 1391: passage and lift

**Kind.** A transition, in memory beside the hall and later beside the hub. It has no characters, no entry records, no save point and no flag test. Which exterior is held beside it depends on the ground cell under the hero: the hall (1411), then the hub (1381). There is no door and no load picture between hall, passage and hub.

**The walk down** (Medium-High): (-300, 83.2, -100), (-238, 68.2, -166), (-172, 49.9, -232), (-106, 35.5, -242), (-18, 16.1, -242), (-12, 8.0, -200), then the hub floor at (-12, 0, -156). Nobody stands in the passage. The Minions the roadmap lists for step 4.32 stand in the hub and in two of its rooms (G3).

**The lift.** Placed object 0 is a floor, x -39 to 39, z 186.8 to 254.3, height 0.07. It is reached from the hub by the gate (x -7.8 to 8.2, z 75.9 to 90.4) and a corridor (x -24 to 24, z 120 to 190, height 0). Its clip takes it straight down 218.41 in 19.93 s, 0.1826 a tick, to height -218.34.

**The scene.** Script trigger 2 is an upright cylinder, base (0, 0.08, 220.6), radius 20, length 0.5. It fires on the first tick of a contact by the hero's body, once per load of the pack.

| Tick | What happens | Hero |
| --- | --- | --- |
| 0 | camera track 4, aimed at the hero, starts; the camera shakes for 5.5 s, up and down | the camera play holds him from its first update |
| 90 | the lift starts, sound 6 with it | held; the floor carries him |
| 330 | back to the normal camera, 10 behind him (angle pi); at once the script holds him | held |
| about 472 | the lift enters the box of script trigger 1 | held |
| about 1287 | the lift has stopped; the script sets him free | free |

Script trigger 1 is a box x -40.8 to 39.2, y -229.6 to -69.6, z 180.6 to 260.6. On every tick of contact by the hero's body it asks for pack 1382 as the exterior beside 1391. That replaces the hub in memory. The read has about 13.6 s before the lift stops.

**Into the temple.** There is no placement. The hero walks off the lift toward **-z**. At z about 187 the ground of 1391 ends and the ground of 1382 goes on at nearly the same height (-218.3, then -219.4). The world changes there by the ordinary ground rule (SPEC-0006, World buffers and transitions), without a picture. Record 0 of pack 1382, (0.26, -204.71, 57.73) facing -z, only becomes the start pose; nobody is moved to it.

**No way back.** The lift does not go up again in the same load, and the temple has no other exit before step 4.37. The way back is a load of a save.

**A passage that stayed in memory.** The hero can walk between hall, passage and hub as often as he likes: as long as he has not ridden, the lift is up and its trigger is still unused. After the ride it stands at the bottom for the rest of that memory. He may step from the temple back onto it: nothing moves, no scene comes, and the temple keeps its switches, enemies and pedestals. A passage with the lift down can never be met from above, because the hub cannot be reached from below. (High for the script, Medium-High for the ways.)

### G3. Pack 1381: the hub

**Kind.** An exterior. One entry record matters for arrivals inside the pack: record 0, (0, 0.79, 0) facing +z, the middle of the hub.

**Save point.** One, at (25.74, 0.82, -67.61), prompt within 5 units. It is the last one before the temple; the next is in the hall after it.

**Characters.** Nine, part of the pack itself. They come and go with distance, at most six at a time, and a killed one stays dead for as long as the per-pack kill memory holds (SPEC-0006, Kill memory). No script waits for them and no gate depends on them.

| Entity | Kind (row, health) | Place | Where |
| --- | --- | --- | --- |
| 0, 1, 2 | Minion Warrior (205, 100) | (4.9, 37.6, -138.6) facing +x; (-12.9, 37.1, -120.6) facing -z; (-53.2, 37.3, -114.4) facing +z | room 5 |
| 3, 4, 5 | Minion Warrior (209, 100) | (-123.7, 37.6, -97.6) facing (0.82, -0.57); (-67.2, 37.6, -54.2) facing -z; (-131.1, 37.6, -50.2) facing (0.82, -0.57) | room 0 |
| 6 | Minion Archer (190, 40), fire | (28.6, 19.6, -53.7) | hub |
| 7 | Minion Archer (193, 40), stun | (-60.5, 19.6, -1.7) | hub |
| 8 | Minion Archer (192, 40), confusion | (30.3, 19.6, 50.7) | hub |

The three Archers face (0.82, -0.57) and are put on the ground found from 8 above their height.

**Start of the pack, in order.** All objects are put to their first look (six rooms unsolved, gate shut, blocks 0 to 5 switched off). The six falling hazards start, 0.4 s apart, and run for as long as the pack is current. Then, each time the pack becomes current (also on the way back from the passage), the flags are applied (G7), the light field is reset, and 3 s later a sound starts at records 1, 3 and 5.

**The six stations.** Station k has a pad in the hub, a room about 35 above it, a target in the room, a block in the hub and a spot for the block.

| k | Pad (x, z) | Arrival in the room, facing (x, z) | Target | Room | Flags |
| --- | --- | --- | --- | --- | --- |
| 0 | (-0.1, -47.4) | (-94.7, 36.7, -129.2), (-0.08, 1) | (-170.9, 40, -9.8) | floor of tiles | 708, 714 |
| 1 | (41.2, -23.8) | (157.6, 36.7, -17.4), (-0.91, -0.42) | (94.2, 40, -143.9) | falling hazards | 709, 715 |
| 2 | (41.0, 23.5) | (94.6, 36.7, 127.2), (-0.41, -0.91) | (171.8, 40, 9.8) | bounce pads and lines | 710, 716 |
| 3 | (-0.1, 47.2) | (-64.0, 36.7, 145.7), (0.92, -0.39) | (76.2, 40, 153.1) | light field | 711, 717 |
| 4 | (-41.0, 24.3) | (-157.4, 36.7, 18.2), (0.89, 0.45) | (-93.7, 40, 140.6) | sinking platforms | 712, 718 |
| 5 | (-41.1, -23.8) | (64.7, 36.7, -146.1), (-0.08, 1) | (-76.9, 40, -153.2) | 51 blocks | 713, 719 |

**Pad.** An upright cylinder, radius 3.37, from y 1.59, 6.96 high. While the hero's body is in it, the station is unsolved and the gate is not open, the Square prompt (13) shows. The test is "Square is down", so a button already held counts.

**What a pad looks like.** A six-sided stone in two steps, about 9 from the middle to a side, its flat top 1.5 above the floor. It has no wall: the hero walks up its slope. When the station is solved the stone sinks into the floor in 181 ticks and the place is flat from then on, so that the block can be pushed onto it (High).

**Each station has its colour.** Over each pad a column of light hangs from height 19.5 down through the floor: a bolt in the middle, about 4.5 wide and 24 long, inside a faint glow with a radius of up to 7, with slow sparkles, and white sparks from height 19.8. It starts anew every 90 ticks with a short blink. Violet at station 0, red at 1, pale blue at 2, yellow at 3, blue at 4, green at 5 (High for places and colours, Medium for the picture). The script never touches these lights: they are on from the first tick, also over a solved pad and a placed block. The glow of block k has the same colour as column k, and that is how the player knows which block belongs where.

| Tick | Trip to a room |
| --- | --- |
| 0 | pad 3 (station 3) puts all lights back and pad 5 puts all 51 blocks back; sound 169; hero moved to the room; normal camera, 10 behind; hero held; pad effect on |
| 60 | hero free; effect off; sound 5 at records 1, 3 and 5 |

Pad 1 also arms the falling hazards; the next return to the hub disarms them.

**Return to the hub.** The same routine serves every failure and every strike on a target. After a touch of a return volume it first waits 30 ticks (the hero keeps moving), then: sounds, hero moved to record 0 facing +z, normal camera 10 behind him, hero held, one tick, effect 0, 90 ticks, hero free. A busy mark makes further requests do nothing while a trip or return runs. No health is lost.

**Target.** Two spheres round the target point: a near sphere of radius 20 and a strike sphere of radius 3.5. The strike counts when the hero's body has entered the near sphere and either his swing is in its hit window while his body touches the strike sphere, or one of his shots hits the strike sphere. Element and weapon do not matter. Every counted strike ends with a return to the hub, also in a room solved before.

| Tick | Solve scene |
| --- | --- |
| 0 | the turning piece stops; two pieces of the target play at half speed (the second is waited for, 65 ticks), with sound 7; the hero is still free |
| 65 | the pad sinks (181 ticks) with sound 7; first camera of the station plays (about 180 ticks); hero held |
| about 247 | the pad's raised ground goes, the floor there is flat; the picture of the block rises 8.0 out of the floor (241 ticks) with sound 7, its glow with it; second camera (about 276 ticks) |
| about 523 | 30 ticks of rest |
| about 553 | normal camera; the low mound at the block's place (G5) goes and a flat floor piece is shown there; the real block k takes the place of the picture, with four effects; **flag 708 + k on**; return to the hub begins, without the 30-tick wait |
| about 645 | hero free in the middle of the hub |

### G4. The rooms and their solutions

Each room below lists its return volumes, the rule and a way across.

#### G4.0 Station 0: the tiles

66 turned square tiles, 7 by 7, lie flat on one floor at 34.98. Each is a return volume (y 34.92 to 35.32), so with the feet test each keeps the hero 4.68 from its centre along its own sides. The tiles lie in rows along (0.866, 0.5) and (0.5, -0.866), about 9.05 apart, with some places left empty. The floor between looks like a maze of paths.

**No path on foot goes all the way** (High for the volumes, Medium-High for the way): between two tiles side by side the two borders meet or leave less than a tenth of a unit. The empty places form 16 separate dry islands, and the hero jumps from one to the next. He is above the volumes as soon as his feet are over 35.22. A running jump with the stick held carries about 14 on level ground (SPEC-0033, worked example B).

One way: walk (-103, -114), (-85, -103), (-108, -62.9); jump 9.5 to (-99.8, -58.2); walk to (-92.8, -54.2); jump 10 to (-84.2, -49.2); walk (-69, -40.4), (-73.8, -32.2), (-81.1, -36.5); jump 9.6 to (-85.9, -28.2); walk (-91.9, -19.7), (-94.9, -14.2); hop 1.9 to (-94.5, -12.4); walk (-99, -4.6), (-154, -36), then to the target. The three long jumps may also be made with the stick held all the way: 13.5 on, the floor is dry too. The walks run close along tiles (High for the three jumps, Medium-High for the walks).

Three Warriors stand here. A knockback can put the hero on a tile, which is a normal way to fail.

#### G4.1 Station 1: the falling hazards

The floor is open. Six hazards fall on fixed places again and again: a clip of 1.47 s, then for 1.5 s an upright cylinder (radius 7.5, from y 34.5, 12 high) hurts, then the next fall. They start 0.4 s apart. A touch costs 5 health and the same hazard cannot hurt again for 2.0 s. They hurt only while armed by pad 1.

**What a hit does.** It is an ordinary hit without an attacker: the hero flinches (Tor 36 ticks, Roberta 43; SPEC-0036, "Taking a hit") and is not thrown. Neither shield nor armour lessens the 5. It can kill: at 5 health or less he dies, the partner takes over and the hazards stay armed. The hazard does not ask for his body, so a shot of Roberta's that flies through a hurting cylinder also costs her the 5, wherever she stands (High for the rule, not played).

Places (x, z): (139.5, -54.0), (125.8, -77.4), (111.7, -48.5), (97.8, -71.4), (83.1, -41.8), (69.4, -66.0). Return volumes 6 to 11 are six long strips that leave a winding lane.

A lane that keeps at least 1.5 clear of every strip, beyond the feet test (Medium-High): (157.5, -17.5), (115.5, -90), (96.5, -78.5), (112, -42), (93, -30.5), (59.5, -88.5), (93.5, -140.5). It passes through all six hazards; the player waits for the 1.47 s of a fall, or takes the 5.

#### G4.2 Station 2: bounce pads and lines

**This room cannot be crossed by walking and jumping.** The way built for it uses ten bounce pads and five grab lines. The pads are ordinary floor patches of the pack with ground kind 17 (SPEC-0033, Behavior 10). Each is a square of 6.5, turned by 30 degrees, set 0.28 deep into a stone 8.5 wide. Only the inner square bounces; a landing on the stone rim is an ordinary landing.

**How a pad works here.** Walking onto a pad does nothing. The bounce starts when the hero comes down over it, so he jumps once on the spot. With a centred stick his feet rise 7.68 above the pad, with the stick held 6.8, and then he comes down about 17 further on. From the moment he is falling over a pad the stick no longer steers him: one who arrives fast flies on past it.

**How a line works here.** SPEC-0033, Behavior 9. It is caught only in its first half. Directly under it, it must be 1.5 to 4.0 above his feet; when he passes 1 to 1.6 to its side, up to about 5.5. So a small step to the side makes L1 and L4 easy. After letting go he keeps the speed of the slide: with a centred stick he comes down 5 to 8 further along the line, with the stick pushed ahead up to 20.

| Pad | Centre (x, z) | Height of pad / rim | | Line | From | To |
| --- | --- | --- | --- | --- | --- | --- |
| a | (79.5, 103.4) | 35.8 / 36.1 | | L1 | (76.5, 48.3, 130.6) | (94.7, 44.7, 10.7) |
| b | (100.1, 31.6) | 35.8 / 36.1 | | L2 | (84.1, 52.1, 11.1) | (140.6, 47.9, 118.4) |
| c | (103.2, 44.1) | 42.0 / 42.2 | | L3 | (124.9, 63.6, 138.3) | (69.5, 60.0, 30.5) |
| d | (124.9, 98.1) | 40.2 / 40.5 | | L4 | (52.3, 75.3, 78.5) | (115.0, 73.1, 41.6) |
| e | (120.3, 105.8) | 46.4 / 46.6 | | L5 | (99.4, 74.2, 58.5) | (184.6, 71.2, 8.5) |
| f | (115.7, 113.7) | 52.7 / 53.0 | | | | |
| g | (78.5, 50.7) | 35.8 / 36.1 | | | | |
| h | (74.0, 58.6) | 45.4 / 45.7 | | | | |
| i | (69.5, 66.4) | 54.8 / 55.0 | | | | |
| j | (65.1, 74.2) | 63.3 / 63.5 | | | | |

Way (High for pads, lines and heights; Medium-High for the play). The z values are those of the hanging hero when he lets go:
1. From the arrival walk to pad a, jump, bounce. Catch L1, which passes 11.6 above the pad and 1.1 to its side.
2. Slide toward -z and let go (Square) while z is between 38 and 31. He comes down on dry floor beside pad b, z 32 to 24. Later than z 30 is too late.
3. Jump onto b, bounce to c, bounce there and catch L2, 8.8 above it. Slide toward +z and hold on until z 92 or more, then let go. Holding on to the end works too: the wall there stops him at z 96 and he drops onto the rim of d. The line passes about 4 to the side of the pad's centre.
4. Bounce d, e, f. From f catch L3, 10.1 above it and 3.0 to its side. Let go between z 68 and 63 with the stick held toward pad g. With a centred stick only z 59 to 58 lands on it. There is no dry floor round g, so a miss is a return.
5. Bounce g, h, i, j. Each step is 8.5 to 9.6 high, more than the bounce. Hold the stick toward the next pad from the bounce on: he meets its side, catches the edge and pulls up. The edge is then up to 3.75 above his feet. Pushing late often misses. After the pull-up he stands still and must jump again.
6. From j catch L4, 11.6 above it and 2.8 to its side. After more than 51 of its 72.9 units (x above 96) hold Cross and push the stick to the side of L5, 6.7 away toward +z, and leap over.
7. Let go of L5 anywhere past x 146, or hold on: the wall at the end drops him on the same floor. That is the target's floor.

Any other place under the lines is a return volume (23 to 28, y 34.55 to 35.55).

**A short cut** (Medium): from the side of c nearest to g, a bounce with the stick held toward g just reaches pad g. It leaves out d, e, f, L2 and L3. The room does not forbid it.

#### G4.3 Station 3: the light field

Ten columns (x = -40.7 + 9.04 c, c 0 to 9) by nine rows (z = 84.4 + 9.04 r, r 0 to 8) of light squares, about 5.9 by 6.1, on a flat floor at 34.98. A lit square is a return volume (y 34.95 to 35.18); a dark one is nothing.

71 squares are always lit. 19 are lit for 2.0 s and dark for 4.0 s, each from its own start value: a clock runs from the start value; above 2.0 the square goes dark; above 6.0 the clock goes to 0 and it is lit again. All 90 are lit, and the clocks set to these values, at each reset (pack becomes current, or pad 3).

| Row | Timed squares: column (start value in s) |
| --- | --- |
| 0 | 4 (0), 8 (2) |
| 1 | 1 (4), 8 (1) |
| 2 | 1 (0), 5 (2), 8 (2) |
| 3 | 2 (5), 3 (3) |
| 4 | 2 (5), 6 (0) |
| 5 | 1 (0) |
| 6 | 0 (1), 6 (5) |
| 7 | 3 (0), 7 (4), 8 (3) |
| 8 | 2 (5), 6 (3) |

**Way.** Between two rows of lit squares a strip 0.4 to 0.6 wide is safe, between two columns one of 0.7 to 0.9. One straight walk needs no timing: from the arrival to (-47, 145.7), (-44.8, 143.2), then along z 143.1 (dry from 142.9 to 143.35) to x 62, then to the target (High for the strip, Medium-High for the play). The timed squares make wider places to stop; jumping over lit squares also works, because the volumes are only 0.2 high.

#### G4.4 Station 4: the sinking platforms

Six platforms at height 34.77. Each is a round trigger, radius 3.9, over a floor that moves. The pack's own reaction groups run them; the level script does not touch them.

| Platform | Rest (x, z) | Slides to (x, z) |
| --- | --- | --- |
| 0 | (-99.0, 22.7) | (-93.5, 31.6) |
| 1 | (-102.1, 44.9) | (-112.3, 47.1) |
| 2 | (-126.4, 52.1) | (-126.3, 62.5) |
| 3 | (-122.5, 79.5) | (-112.3, 81.3) |
| 4 | (-94.1, 82.5) | (-86.0, 75.9) |
| 5 | (-72.8, 64.3) | (-69.5, 74.2) |

A step on a platform at rest starts its ride: about 3.1 s level toward the next one, half a second of rest, then it sinks 4.9 until about 5.3 s, is back at 8.0 s and can start again at 10.0 s. The floor below is a return volume, and the hero is taken when the platform has sunk about half a unit, about 4 s after the step.

**Way** (Medium-High): a running jump of about 11 from the arrival floor to platform 0; ride to the end of the slide; hop on. The gaps between edges are then 8.0, 7.1, 9.6, 10.4 and 9.7, and about 11 from platform 5 to the target's floor.

#### G4.5 Station 5: the block room

51 blocks, 8.99 square and 12.1 high, on a floor at 34.98. One push moves a block half its size, 4.49. The rules are those of every movable block (SPEC-0048, Push start): the step is refused when another block is in the way or the leading edge would leave the floor outline (x -45.2 to 45.7, z -160.9 to -80.1). Pad 5 puts all blocks back, so every try starts from this picture. Column c is at x = -40.39 + 8.99 c, row r at z = -147.57 + 8.99 r; a dot is an empty place.

| Row | c0 | c1 | c2 | c3 | c4 | c5 | c6 | c7 | c8 | c9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| r7 | . | . | . | . | . | . | . | . | 53 | 54 |
| r6 | . | . | 23 | 27 | 29 | . | . | 42 | 47 | 9 |
| r5 | 11 | 17 | 24 | . | . | . | 39 | 43 | 48 | 8 |
| r4 | 12 | 18 | . | 28 | 30 | 35 | 40 | 44 | 49 | 7 |
| r3 | 13 | 19 | . | . | 31 | 36 | . | . | 50 | 6 |
| r2 | 16 | 22 | 26 | . | 34 | 38 | 41 | . | . | . |
| r1 | 14 | 20 | . | . | 32 | . | . | 45 | 51 | 10, 56 |
| r0 | 15 | 21 | 25 | . | 33 | 37 | . | 46 | 52 | 55 |

The hero comes in from +x along row 2 and must get out at x below -48. The empty floor is not all safe. These return volumes (y 34.71 to 35.31) lie in the gaps and under blocks: x -43.8 to 44.2, z -159.9 to -153.1; x -17.2 to 44.8, z -88.1 to -81.3; x -44.1 to -28.1, z -151.3 to -107.3; x 19.8 to 43.8, z -114.7 to -90.7; x -7.9 to 8.1, z -132.9 to -108.9; x 19.7 to 43.7, z -151.6 to -135.6. They see only the hero's body, never a block.

**Solution: seven moves, five grabs.** No shorter one exists under these rules (Medium-High).

| Move | Block | Hero stands at (x, z) | He does | Block ends at (x, z) |
| --- | --- | --- | --- | --- |
| 1 | 41 | (13.5, -123.6), on its +z side | pulls once toward +z | (13.5, -125.1) |
| 2 to 4 | 32 | (1.6, -138.6), on its +x side | pushes three times toward -x | (-17.9, -138.6) |
| 5 | 28 | (-13.4, -117.6), on its -z side | pulls once toward -z | (-13.4, -116.1) |
| 6 | 24 | (-16.4, -102.6), on its +x side | moves it sideways once toward -z | (-22.4, -107.1) |
| 7 | 23 | (-22.4, -99.6), on its -z side | pushes once toward +z | (-22.4, -89.2) |

Then walk along z -95.3 toward -x until x is below -49, and round to the target at (-76.9, -153.2). High that every move is allowed, every standing place is free and each can be walked to; Medium-High as a whole.

Three Warriors stand in the lanes. A wrong move loses nothing but the place: touch a return volume and use the pad again.

**The player cannot lock himself in** (Medium-High). Every push and every pull is undone by the opposite move at the same face, so there is always a way back. Only some sidesteps, about one in twenty, cannot be undone from the same face. The hero can shut himself into a place without a return volume and without a way out, but no such place without a further move turned up in more than 200,000 positions tried. No emergency exit is needed.

### G5. The blocks of the hub and the gate

Block k rises when room k is solved and stands at its start centre. Size 5.5, one push 2.75, floor height 0. Until then only its top is seen there, about 1.4 above the floor, and the hero can walk over it (a low mound of ground, radius about 2). A push has sound 4. A solved block wears a glow in the colour of its station (G3). After a load of the pack only block 0 gets its glow back, and only while it is not yet placed; the other blocks stand there without one (High).

| k | Start (x, z) | Shortest pushes | Done when it stands near |
| --- | --- | --- | --- |
| 0 | (0.0, -25.9) | 7 toward -z | (0.2, -45.9) |
| 1 | (22.4, -12.8) | 4 toward -z, 6 toward +x | (39.8, -22.9) |
| 2 | (22.5, 12.8) | 3 toward +z, 6 toward +x | (39.6, 23.0) |
| 3 | (0.0, 25.9) | 7 toward +z | (-0.1, 45.9) |
| 4 | (-22.4, 13.0) | 6 toward -x, 3 toward +z | (-39.7, 22.8) |
| 5 | (-22.4, -13.0) | 6 toward -x, 3 toward -z | (-39.8, -23.0) |

**Exact test.** Each spot has two thin upright cylinders (radius 0.1): a goal point and, 3 to 4 further out, an arm point. The block counts as a cylinder of radius 5.5 round its centre. Block k is done on a tick on which it touches its own arm point and any goal point. Touching only the goal point does nothing: block 0 does nothing after six pushes and is done with the seventh. The test runs only while the hero's own ground cell lists the points, which it does when he holds the block.

| Tick | Placing scene |
| --- | --- |
| 0 | **flag 714 + k on**, before anything is shown; hero held |
| 30 | camera track 0 (about 127 ticks) |
| about 157 | sound 9; **one of the six pieces of the emblem on the gate goes out** (below); nothing changes at the spot itself |
| about 187 | blocks one to five: hero free, normal camera |
| about 187 | sixth block: the gate object plays for 241 ticks with its sound; then its wall goes, the pads close for good; 30 ticks more; hero free at about 458 |

**The gate** is a wall box, x -10.5 to 11.0, z 81.6 to 84.3, up to y 35, solid from the first tick of every load on which it is shut.

**The emblem on the gate** counts the blocks. Six separate flat pieces lie on the gate's hub side (z 81.2, x -4 to 4.5, y 4.6 to 14.4), like the parts of a ring. All six are there at first. Placing block k takes away piece k: block 0 the bottom one, 1 the lower one on the +x side, 2 the upper one on the +x side, 3 the top one, 4 the upper one on the -x side, 5 the lower one on the -x side. That is why camera 0 of the placing scene looks at the gate. After a load the pieces of the placed blocks are missing (High).

Each piece is one flat, unshaded colour (red, green, blue, 0 to 255; High): bottom (255, 64, 255) violet, lower +x (255, 60, 60) red, upper +x (132, 148, 255) blue, top (255, 255, 92) yellow, upper -x (84, 255, 255) pale blue, lower -x (84, 255, 94) green. These are the colours of the stations, **but the two upper ones are exchanged**: when the pale blue block 2 is placed the blue piece goes out, and with the blue block 4 the pale blue one. This is a slip of the original. Copy it, or exchange the two colours as a choice; the count of six is not touched by it.

A block that is not yet placed is not remembered. After a load of the pack it stands at its start again. No position is a dead end: every place a hub block can reach has a way back.

### G6. Pack 1382: the temple

**Kind.** An exterior with no neighbour but itself, no save point, no flag test and no memory of its own. Every load starts from nothing: switches up, the pit in the middle open, pedestals dark.

**Shape.** The entry bridge (x -12 to 12, z 185 to 72, height -219.4) is walled on both sides. It ends in a six-sided gallery round an **open pit**. The pit has its centre at (0, -72.8); its corners lie 126 from the centre and its sides 109. Six gateways lead from the gallery to six rooms at height -212.9. About 218 below lies the pedestal ring, centre (-4.8, -438.2, 298.6).

**The pit kills.** Its floor, at height -306.8, is deadly ground without a respawn entry (SPEC-0055, section 8A). No rail stands at the edge, and it lies straight ahead of the bridge, at z 36.6. A hero who runs or jumps over it falls 87, both heroes die, and the game is over about 1.5 s later. Continue then leads back to the last save, at best the one in the hub (High for the records and the rule, Medium-High for the play). This floor is switched off when the platform scene starts.

#### G6.1 The six rooms and switches

Each gateway is a box 14 high. On contact by the hero's body its set is read into one shared place, unless it was the last set read. The set before it is emptied first, so only one room has enemies at a time. The rooms do not lock and no switch needs a fight. The flyers of these rooms (Archers, Wizards, Grunts) have no flying mesh: they shoot from the spot or drift off (part H, H5). A sealed chest and 45 pots (24 of them with something inside) stand in these rooms (part J); nothing on the way needs them.

| Gateway trigger, centre (x, z) | Set | Who (row) and where (x, z) | Switch trigger, centre (x, z) |
| --- | --- | --- | --- |
| 9, (-86.6, -222.2) | 1 | Archer 195 (-120.4, -279.9); Grunt 188 (-55.3, -263.5); Wizard 216 (-137.3, -215.0); Warrior 209 (-154.1, -336.9) | 3, (-152.6, -337.1) |
| 10, (86.9, -223.5) | 2 | Artillery 162 (142.9, -321.5); Archer 190 (161.3, -255.4); Grunt 183 (78.4, -303.7); Wizard 211 (119.7, -279.7) | 4, (119.4, -279.8) |
| 11, (173.6, -72.7) | 3 | Wizard 212 (238.5, -25.6); Grunt 184 (237.0, -121.1); Archer 191 (190.2, -72.8); Artillery 163 (239.5, -74.4) | 5, (238.8, -72.6) |
| 12, (87.0, 78.4) | 4 | Warrior 206 (77.4, 157.1); Wizard 213 (161.0, 110.2); Grunt 185 (95.1, 93.0); Archer 192 (125.8, 149.0) | 6, (127.9, 149.2) |
| 13, (-86.8, 78.3) | 5 | Warrior 207, no name shown (-77.1, 157.4); Grunt 186 (-96.5, 93.6); Archer 193 (-144.8, 175.1); Artillery 165 (-160.1, 110.5) | 7, (-143.9, 175.8) |
| 14, (-173.6, -72.7) | 6 | Archer 194 (-238.8, -77.3); Artillery 166 (-238.8, -17.7); Grunt 187 (-241.5, -112.4); Wizard 215 (-290.0, -72.3) | 8, (-288.4, -72.8) |

All stand at height -210.97 before the ground search and face (0.5, 0.87). Health: Grunt 50, Archer 40, Warrior 100, Wizard 200, Artillery 300. Set 2 holds four more records (Grunt 183) that only its Wizard can call. Set 6 holds two more (Archer 193) that are never seen: its Wizard does not use the spell that would call them (part H, H7.5). A set of two flyers (row 177) is on the disc but nothing ever reads it: **no flyer of that kind appears in the temple.**

**Switch.** A flat turned box 3.2 by 3.2. It acts on the first tick of a contact by the hero's body.

| Tick | First step on a switch |
| --- | --- |
| 0 | sound 5; the plate goes down; this switch is marked |
| 30 | sound 6; the next of six floor rings starts to rise in the pit (600 ticks, 190 upward; only a picture); camera track 4 (about 397 ticks), hero held |
| about 427 | hero free; sound stops; the ring's **solid floor** appears at its place, while the rising picture still has about 200 ticks to go |
| when he steps off | sound 4; the plate comes up; **only now** the script looks whether all six are marked |

**The six rings close the pit from the outside to the middle.** They are six-sided like the pit, flat at -219.6 (the first) and -219.9 (the others), and fit together without a gap. Corner distances from the centre:

| Switches done | New ring, outer to inner corner | Open hole left (corner distance) |
| --- | --- | --- |
| 0 | - | 126 |
| 1 | 126 to 103 | 103 |
| 2 | 103 to 80 | 80 |
| 3 | 80 to 58 | 58 |
| 4 | 58 to 37 | 37 |
| 5 | 37 to 15 | 15 |
| 6 | 15 to the centre | none |

The order is that of stepping, whichever switch it is. A second step on a marked switch only moves the plate. With the sixth switch the middle works only after he has stepped off it. That happens by itself: the rooms lie outside the pit, so he always leaves the switch before he reaches the middle.

#### G6.2 The platform

Script trigger 2 is an upright cylinder, base (0, -220.46, -72.76), radius 90, length 3: most of the closed rings. With all six marked, contact by the hero's body starts the scene, once per load. Before that a contact does nothing.

| Tick | What happens | Hero |
| --- | --- | --- |
| 0 | two sets of walls appear (objects 0 and 1): one stands round the whole platform; the deadly floor below goes | free, on the rings, shut in by the walls |
| 120 | camera track 5, aimed at him (about 177 ticks); the solid rings go and the platform appears in their place at -220.4; sound 6; platform and ring pictures start to run backward at 0.7 speed | falls about 0.5 onto the platform; held by the camera play |
| about 297 | camera ends | free, riding; the walls keep him on the platform |
| about 978 | platform at height -410.4; object 1, the wall across the ramp, goes; sound stops; the guards' set (set 7) starts to load | free |

The platform is the ground under him; nothing moves him by script. The way on is a ramp toward +z from z 36, x -13 to 8, falling gently to the ring at -438.2. No jump is needed (Medium-High).

**The ring's edge.** Outside the ring lies deadly ground at about -458. A fall there costs up to 5 health and puts the hero at record 2, (-4.92, -438.21, 225.69) facing +z, the entrance of the ring (SPEC-0055, section 8A).

#### G6.3 The six pedestals

| No. | Centre (x, z) | Lit by (lesser or greater) | Drops, at (x, z) | First guard | Second guard |
| --- | --- | --- | --- | --- | --- |
| 0 | (-4.9, 353.0) | 168 Smoke or 169 Shadow | 168, (-4.8, 317.3) | Grunt 184 (5.1, 341.8) | Archer 195 (-12.0, 342.3) |
| 1 | (-52.0, 271.5) | 160 Fire or 161 Lava | 160, (-20.9, 288.9) | Grunt 183 (-48.1, 282.9) | Wizard 215 (-39.3, 267.7) |
| 2 | (-52.0, 325.8) | 166 Fog or 167 Wind | 166, (-21.1, 308.0) | Archer 193 (-40.3, 328.6) | Archer 193 at (0, 0): see below |
| 3 | (-4.9, 244.3) | 170 Light or 171 Sun | 170, (-4.8, 279.9) | Grunt 185 (-15.1, 253.1) | Archer 194 (4.5, 252.8) |
| 4 | (42.2, 325.8) | 162 Bubble or 163 Water | 162, (11.2, 308.1) | Grunt 186 (36.0, 313.0) | Archer 193 at (0, 0): see below |
| 5 | (42.2, 271.4) | 164 Leaf or 165 Rock | 164, (11.5, 289.5) | Archer 190 (38.9, 282.4) | Wizard 211 (-48.5, 313.1): beside pedestal 2 |

**The guards do not all stand where one expects.** The set has 18 records; the pedestals name records 0 to 11 by number. Records 9 and 10 are two Archers meant to be called by a Wizard. They have no place of their own, so the script wakes them at (0, 0) in x and z. There they stand still at the origin, far above the fight, and are never met (part H, H8). So pedestals 2 and 4 bring one guard in sight, and pedestal 5 brings its Wizard to the other side of the ring. Two more Wizards of the set (rows 216 and 213, beside pedestals 4 and 5) are never woken. For a faithful build keep this. A build that gives every pedestal two near guards must say so as a change.

**Strike.** The hero's body must be in the stand cylinder (radius 3, 3 high, round the centre), and either his swing is in its hit window while his body touches the strike box (3 by 3 by 0.6 at the centre), or his shot hits the box. Then the script looks at one thing: the Mote in the **weapon** slot of the active hero.

- It is one of the pedestal's two: 30 ticks later the pedestal lights with sound 7 and a flame in the colour of its element at height -430, and 15 ticks after that both guards are woken. In that same tick a tall column of light (about 31 high) stands behind the pedestal, a beam runs from it to the centre of the ring, and a small glow of the same colour appears at the figure there. So the player sees at the centre how many are lit. All of it stays until the sixth is lit.
- Anything else, also no Mote or a Nova Mote: nothing is lit, nothing is lost and nobody is woken. The first time in each load the pedestal's lesser Mote appears at its drop place. A second wrong strike does nothing more.

So all six can be lit by a player who brings nothing: strike, take the Mote, put it in the weapon slot, strike again. Either hero can do it, and heroes can be changed in between. The dropped Mote hops on its place and never vanishes.

**A player can waste a Mote.** A picked-up Mote has 100 charge, and hits on enemies use it up (SPEC-0021, Mote charge). A plain swing of Tor at a pedestal costs nothing: only a hit on an enemy does. A lesser Mote is gone after 100 hits or on the fifth power attack of Tor, on the fourth full release of Roberta, or after 50 of her quick shots that hit. If that happens before its pedestal is lit, the pedestal gives no second one in this load. Unless a killed enemy happens to drop the right Mote, he is then stuck in the ring: there is no way back up and no save point. He must load the last save, or let both heroes die and choose Continue. Nothing is lost for good, because after the load the temple starts from nothing and drops all six again. **Keep this rule in a faithful build.** A build that wants no such trap may drop the Mote again while its pedestal is dark, and must say so as a change.

**Rules a builder must keep.**
- Any order. No time limit. Nothing puts a lit pedestal out except a new load of the pack. Guards need not be killed.
- Striking a lit pedestal again with a right Mote does not raise the count, but it wakes both its guards **again**: a second living copy beside the first, or a new one for a dead one, up to 15 characters.
- Pedestals can be lit before the guards' set has finished loading; then no guard comes.

**The sixth.**

| Tick | What happens |
| --- | --- |
| 0 | the first update with six lit; screen begins to fade to black (60 ticks); hero not held |
| 90 | all pedestals go dark and are locked; all guards are removed; **flags 98 and 337 on**; movie 70 (18.9 s) |
| after the movie | the figure on the pillar in the ring's centre goes (a picture only, 5.3 high, feet at -434.9); a large pulsing glow starts there; script trigger 28 begins to work |

#### G6.4 The way out

Script trigger 28 is an upright cylinder, base (-4.8, -438.2, 298.6), radius 2.75, length 7. On contact by the hero's body, once: the screen fades to white in 30 ticks, then pack 1411 is loaded in place of the temple. He arrives at the hall's record 0 (part B, B2).

**The centre stays solid.** An upright solid cylinder of the pack (radius 2.38, from -438.2 to -429.0, same axis) stands there from the first to the last tick; no script call removes it. Round it runs a six-sided stone rim, 1.6 above the ring's floor, 5.0 to 6.8 from the axis (measured to the sides); inside it the floor is 0.9 above the ring's. The rim has holdable edges, so a hero who walks or runs straight at it hops onto it by himself (SPEC-0033, Behavior 13A). The hero, with his radius of 1.175, can come no nearer than 3.56 to the axis. The trigger tests his body as a cylinder of radius 1.0, so it fires within 3.75: it is enough to go over the rim and up against the pillar, from any side. A rewrite that tests only the middle of the hero against 2.75 can never leave the temple (High for the numbers, Medium-High for the play).

The trigger has no routine until the sixth pedestal is lit in this load. Flag 337 alone does not open it.

**Can the player always finish?** Yes (High for the script).
- Some pedestals lit, one hero dies: the other goes on, the pedestals stay lit.
- Some or all lit, then a load or Continue: the place is the last save, at best the hub. Flags 98 and 337 are off again if they were set after that save. Gate, lift, switches and pedestals can all be done again.
- 337 can only be kept by reaching the hall, because the temple has no save point. So no save exists with 337 on and the hero in the temple. A build that adds a save point here, or a quick save, must also keep the lit pedestals or open the exit when 337 is on. If it does not, the player only has to light all six again.

### G7. What each flag does, and what a load, a death or a second visit keeps

| Flag | Set | Used by |
| --- | --- | --- |
| 708 + k | at the end of solve scene k | only pack 1381, each time it becomes current: pad k shut, block k there, solved look |
| 714 + k | first thing when block k is placed | only pack 1381: block k put on its spot, piece k of the gate's emblem gone; all six with 337 off: gate open |
| 98, 337 | sixth pedestal, before movie 70 | the hall (parts B and C) |

| Case | Hub and rooms (1381) | Passage (1391) | Temple (1382) |
| --- | --- | --- | --- |
| Back from the passage, hub still in memory | everything as left; flags applied again; lights reset | - | - |
| Hub loaded anew, or a save loaded | solved rooms and placed blocks from the flags; an unplaced block is at its start; the 51 blocks and the lights are reset | the lift is up and works again | dark: all of G6 again |
| Hero falls or touches a return volume | back in the hub's middle, no health lost | - | round the pedestal ring: record 2, up to 5 health; the open pit of the upper floor: **game over** |
| One hero dies | the other takes over; nothing is reset | the same | the same |
| Both dead | game over; Continue goes to the last save or load of the session; flags set since are lost | the same | the same: at best the hub's save point |
| After 337 | a new load of the hub shows the gate **shut**, though all six are placed, and the pads are shut too | the lift still works if reached | no use |

So a player should save at (25.7, -67.6) in the hub after the gate has opened: everything from there to the hall is lost with a death of both heroes.

### G8. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| Room 2 cannot be crossed | Ground kind 17 must bounce, and the grab lines must work. Ten pads and five lines, G4.2 |
| Room 2: pads g to j cannot be climbed | The side of a stone must be caught in the air, up to 3.75 above the feet; then he pulls up |
| Room 2: the hero lands on a pad and does not bounce | Right on the stone rim and after a pull-up or a walk. Wrong when he comes down on the inner square |
| Room 5 cannot be solved | One push is half a block. Blocks must be free to pull and to move sideways, not only to push. Two blocks touching side by side do not stop each other's sideways slide |
| Room 5: the hero is thrown out while a block is pushed | Return volumes see only the hero's feet, with 1.175 around, never the block |
| Rooms 0 and 3 throw the hero out while he jumps over | The volumes are flat; test the height of his feet too |
| Room 4: the platform drops at once, or never | The ride belongs to the pack's reaction groups; it starts on a contact, not on standing for a time |
| The hero hangs in the room after the strike | The strike routine itself brings him back; no return volume takes part |
| Block pushed onto the spot, nothing happens | Two points must be touched on one tick; the last push is needed. The test must also run on the last tick of a push |
| Block gone after a load | Restore: switch the block on for 708 + k and move it to its record for 714 + k |
| Gate open too early, or the last scene freezes the hero | Open on six done marks; hold until the gate clip has ended, then free him |
| Gate shut after the sixth block and a load | Test 714 to 719 all on and 337 off when the pack becomes current |
| The hero is hurt at the hub's save point | A damage box round it (x 17.9 to 33.9, z -76 to -60) belongs to the falling hazards. It acts only while pad 1 has armed them, so never in the hub |
| The lift goes down and the hero stays, or falls | The lift is a moving floor under a held hero. The same holds for the temple platform |
| A load picture on the lift, or the hero appears at record 0 | Read 1382 in the background when the lift enters the box; change worlds by ground when he walks off toward -z |
| The hero cannot move after the lift | The script holds him from tick 330 and must free him when the clip has ended |
| Temple: the middle can be walked on from the start, or a fall into it is harmless | The pit is open, its floor is deadly without a respawn entry. Each switch adds one solid ring, from the outside in (G6.1) |
| Temple: the hero falls through a ring he can see | The rising ring is only a picture. The solid ring is a second object, shown when the camera ends |
| Temple middle does nothing | The six marks are looked at when he steps **off** a switch |
| Temple platform: hero falls to his death as the scene starts | Switch the deadly floor off at the start, show the platform at its **top** place in the same tick in which the solid rings go |
| Stuck at the bottom of the platform | The wall across the ramp (object 1) must go when the platform has stopped |
| Pedestal ignores the strike | It looks at the Mote in the weapon slot only, not at shield, armour or bag. Both the lesser and the greater one count |
| No Mote appears, or endless Motes | One lesser Mote per pedestal per load, on the first wrong strike |
| Guards come before the strike | Their set is read without waking anyone |
| Pedestals lit after a load | Nothing of the temple is saved |
| Centre of the ring does nothing, 337 is on | All six must be lit in this load |
| The hero cannot reach the exit in the ring's centre, or walks through the figure there | The pillar is solid before and after movie 70; only the figure on it (object 28, no collision) goes. The exit fires on touching the pillar with a body radius of 1.0 (G6.4) |
| The player cannot tell which block belongs to which pad | The six coloured columns over the pads and the glow of the blocks (G3) |

### G9. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 336 on | walk from the hall to (-12, 0, -156) | no load picture; no enemy in the passage |
| 2 | 1381, no flags | walk to the gate | stopped at z about 80.4 |
| 3 | hold Square, walk onto pad 0 | - | trip starts at the first contact; free 60 ticks later at (-94.7, 36.7, -129.2) |
| 4 | room 0 | step on a tile | 30 ticks later at the hub's middle; free about 91 ticks after that; health unchanged |
| 5 | room 1 | stand at (139.5, -54.0) | 5 health lost, then none for 2.0 s from that hazard |
| 6 | room 2 | jump on the spot in the middle of pad a, stick centred | feet peak at about 43.5 after the bounce |
| 7 | room 2 | G4.2, steps 1 to 7 | hero on the target's floor |
| 8 | room 3, just arrived | watch square row 1, column 8 | dark after 1.0 s, lit after 5.0 s, dark after 7.0 s |
| 9 | room 4 | stand on platform 0 | taken about 4 s after the step |
| 10 | room 5 | the seven moves of G4.5 | all accepted; way out along z -95.3 |
| 11 | after 10, use another pad, then pad 5 again | look | all 51 blocks at their start |
| 12 | room k unsolved | strike the target | 708 + k on after about 553 ticks; free in the hub after about 645; block k there |
| 13 | block 0 there | push six times toward -z, then once more | nothing; then 714 on, free after about 187 ticks |
| 14 | five placed | place the sixth | gate opens; free after about 458 ticks; walk to z 120 |
| 15 | 708 on, 714 off, block 0 pushed three times | save, load | block 0 at (0, -25.9) |
| 16 | 714 to 719 on, 337 off | load the hub | gate open at once, pads dead |
| 17 | 714 to 719 on, 337 on | load the hub | gate shut |
| 18 | gate open | step on the lift | free after about 1287 ticks at height -218.3; walk to z 180: pack 1382 is current |
| 19 | temple | enter gateway 9, then 10, then 9 | set 1; set 2 with set 1 gone; set 1 again, the killed ones missing |
| 20 | five switches done | step on the sixth, stay on it, wait; read the script's "middle armed" mark | off as long as he stands on it, on when he has stepped off |
| 21 | six done | walk to (0, -72.8) | platform down about 978 ticks after the first contact, hero on it at -410.4 |
| 22 | weapon Mote 161 | strike pedestal 1 | lit; Grunt at (-48.1, 282.9), Wizard at (-39.3, 267.7) |
| 23 | weapon Mote 162 | strike pedestal 1 twice | Mote 160 at (-20.9, 288.9) once; not lit |
| 24 | after 22 | strike pedestal 1 again with 161 | count unchanged; a second Grunt and a second Wizard |
| 25 | right Mote | light pedestal 5 | Archer at (38.9, 282.4); Wizard at (-48.5, 313.1) |
| 26 | five lit | light the sixth | 98 and 337 on 90 ticks later; movie 70; no guard left |
| 27 | after 26 | walk to (-4.8, 298.6) | white fade, pack 1411, hero at (-8.0, 136.94, 48.0) |
| 28 | force 337 on, new load of 1382 | walk to the ring's centre | nothing |
| 29 | ring | jump off the edge | hero at (-4.9, -438.2, 225.7) facing +z, up to 5 health less |
| 30 | temple, no switch done | run along x 0 toward -z over the edge at z 36.6 | he falls to -306.8, both heroes die, game over page about 1.5 s later |
| 31 | temple, two switches done | stand at (0, -219.9, 0), then run on toward -z | firm ground at z 0; the fall begins at z about -3 |
| 32 | three pedestals lit, then both heroes die | Continue | hero at the last save; in a new visit all switches and pedestals are off |
| 33 | pedestal 1 dark, its Mote 160 dropped and used up on the guards | strike it with no Mote | no second Mote; after a load of the save and a new visit it drops one again |
| 34 | room 2 | jump down onto the stone rim of a pad, 3.8 from its centre along a side | ordinary landing, no bounce |
| 35 | room 2, on pad g | bounce with the stick held toward pad h from the start | he hangs on the side of h, then pulls up |
| 36 | 1381, only 714 and 717 on | look at the gate from inside | the bottom and the top piece of the emblem are missing, the other four are there; all six columns of light stand over the pads |
| 37 | six lit, movie 70 over | run at the pillar in the ring's centre from any side | he hops onto the rim, is stopped about 3.6 from the axis, and the white fade begins on that contact |

### G10. Open points

| Question | Default if unresolved |
| --- | --- |
| Rooms 0, 1, 3, 4 and 5: the ways are computed, not played | use them for a test; the rules decide, not the way |
| Room 2: the short cut from pad c to pad g (Medium) | build pads and jumps by the rules and add no wall against it |
| Past the gate from above: a search of walks, jumps and edge climbs found no way from the hall or the passage onto the lift corridor (Medium-High; loose objects were only partly included) | add no test to the lift: a hero who gets there may ride |
| Temple: how a hero behaves who walks slowly over the pit's edge (Medium) | the ordinary edge rules of SPEC-0033, Behavior 49; he may hang from the edge instead of falling |

## Part B: the final arena and the ending (steps 4.38 to 4.46)

### B0. Scope and how to read this

This part covers the end of the game: the Hall of Heroes after the orb is found (pack 1411, steps 4.38 and 4.39), the final arena (pack 1432, steps 4.40 to 4.43) and the palace gardens after the fight (pack 1300, steps 4.44 to 4.46), the credits, and what a save holds.

Positions are (x, y, z) with y up, in the pack named. One tick is 1/60 s. "Flag" with a number is a story flag, kept in a save. "Arena state" with a number is a level state shared by the arena script and the boss; "arena mark" with a name is a private word of the arena script. Both start clear at every load of the pack and are never saved. "Record n" is entry (locator) record n of the pack. "A" is the boss's place in the fight, (28.713, 270.63, -326.005). A fade "waited" for n seconds takes 60 n + 1 ticks. Every statement is High unless it carries another level. Details beyond this part: boss SPEC-0054, hero change SPEC-0053, death SPEC-0055, attacks SPEC-0036, minions SPEC-0038, 0064 and 0065, movies SPEC-0026, save SPEC-0025.

A rule that holds everywhere here: asking for a movie only puts it in a queue. The script goes on in the same tick. The movie is shown at the end of that pass, no game tick runs while it plays, and its end clears the screen fade at once. So whatever the script did after the request in that tick is already in place when the picture returns, and a wait for a fade that was started in that same tick ends on the next tick.

Every movie of this part can be skipped, each by itself: Cross or Start held for 5 counted movie frames, counted only once both buttons have been seen up in that movie. A skip is the same as a normal end, and the next movie in the queue needs its own (SPEC-0026, Movie skip).

A second rule: while a screen fade or the black bars are moving, the hero is busy. He is not frozen, but the player cannot start anything: a hero who stands cannot begin to walk, and attack, jump, guard and Square (the save page too) do nothing. A hero who was already walking goes on walking at 0.225 per tick, even if the stick is let go; the stick still turns him. "The hero stays busy" below means this. A fade of 61 ticks can so carry him about 13.7 units.

The order inside a tick matters twice below: first the characters move and the boss acts, then the contacts of the hero with the volumes are reported, then the arena script runs. A contact is therefore answered by the script in the same tick.

### B1. The route as a checklist

| Step | Pack | What the player does | Fires when | Sets | Movie |
| --- | --- | --- | --- | --- | --- |
| 4.38 | 1411 | Walk west from the ring to the legends | 337 on, 338 off | 338 | 71 |
| 4.39 | 1411 | Walk back into the ring | 338 on | nothing; loads 1432 | 72 |
| 4.40a | 1432 | Nothing: a 90-tick opening runs by itself | pack current | 364 and 358 at the load; both heroes refilled | none |
| 4.40b | 1432 | Walk east into the barrier | once per load | clock 180 s, Tor selected, no hero change allowed | 78 |
| 4.41 | 1432 | Tor: three counted stuns | - | arena states only | none |
| 4.42 | 1432 | Roberta: three shots absorbed | - | arena states only | none |
| 4.43 | 1432 | Be within 7.0 of A in the 15 s after she lands | landed window open | 94, 365; loads 1300 | 85 |
| 4.44 | 1300 | Arrive on the north stair | message 80 | 366 | none |
| 4.45 | 1300 | Walk south to the far end | 366 on, 367 off | 367 | 79 |
| 4.46 | 1300 | Walk back north | 367 on, 368 off | 368 | 83, then the credits |

Step 4.39 is the point of no return: no pack after it leads back.

### B2. Pack 1411, Hall of Heroes, after flag 337

**In.** From pack 1382 the hall is loaded as a replacement with no message, so the hero stands at record 0, (-8.0, 136.94, 48.0) facing +x. That is the centre of the ring. Coming by the hall's own door (message 10) he stands at record 1, (80.0, 130.48, 48.0) facing -x.

**What stands there.** With flag 98 on, character set 0 (entities 0 to 5, Jerdana among them) is loaded on every visit and after every load of a save. Placed effect 0 is off while 338 is off and runs once 338 is on, also after a reload.

**Volumes.**

| Volume | Shape | Fires | Does |
| --- | --- | --- | --- |
| Legends (script trigger 16) | upright cylinder, base (-42.53, 129.63, 48.47), radius 10.73, length 15.42 | 337 on and 338 off | in one tick: 338 on, effect 0 starts, movie 71 queued |
| Ring (script trigger 1) | upright cylinder, base (-8.0, 134.30, 48.0), radius 5.54, length 13.34 | first tick of a contact, 338 on | waits 10 ticks; if the contact still holds: next world is pack 1432, movie 72 queued |

The hero's body adds 1.0 to each radius. Neither volume asks what touched it, so a shot of the selected Roberta that flies through the legends also fires them; at the ring a shot is gone before the second test and does nothing. Nothing holds the hero, fades the picture, changes the camera or selects a hero in either scene.

**Rules a builder must keep.**
- The ring asks for the first tick of a contact. A hero who already stands in it when 338 comes on does not fire it. He must be out of contact for at least 3 ticks and enter again. In play this happens by itself, because the legends are 34.5 west of the ring.
- With 338 off the ring does nothing, however often it is entered. That is the state on arrival.
- The 10-tick wait only refuses a hero who grazes the edge. A straight walk through the ring takes over 50 ticks.
- The swap mode is 2, so either hero can enter. Tor is not chosen here.

**Save point.** (-59.64, 130.49, 14.64). It is the last one before the fight. Prompt within 5 units. A save made here after movie 71 holds 338; after loading it, movie 71 does not play again and the ring works.

**Talk.** After 338 the hall's speakers use the first group of their lines (SPEC-0044).

| Tick (ring) | What happens |
| --- | --- |
| 0 | first contact |
| 10 | contact tested again; next world set; movie 72 queued |
| end of tick 10 | movie 72 (650 frames, 21.67 s), then pack 1432 loads |

### B3. Pack 1432: the place

**In and out.** The only way in is movie 72. The ways out are the finale (to pack 1300) and game over. There is no door, no save point and no way back. Nothing of the arena is remembered: every load starts from the disc state. Drifting motes, grass and the violet light on the characters: part J, J10.1 to J10.3.

**Shape.** A round hall, radius about 40.1 round (0, -326), flat floor at y 270.63. Three mouths (east, west, north) are each closed by a solid box, y 268.77 to 291.49, on from the first tick:

| Barrier | Object | x | z |
| --- | --- | --- | --- |
| East | 2 | 36.81 to 41.37 | -340.48 to -310.44 |
| West | 0 | -40.95 to -36.39 | -340.48 to -310.44 |
| North | 1 | -8.50 to 8.66 | -287.38 to -282.81 |

The barrier objects have no model and never move: they are invisible walls. What the player sees is a row of placed effect 4035 on each (scale 1.5, height 272.04; 8 on the east, 8 on the west, 5 on the north), and each effect of a row runs only while the camera is within 15 units of it. From the middle of the hall nothing is seen. Each effect has two large pictures and two small ones. Large: a wisp like a low flame with three tongues, which brightens what is behind it, and a round, mottled cloud, drawn half transparent over it; both change between pink and pale cyan. Small: a long, slanting glint in cyan and a four-pointed star in yellow, both brightening. (High for the pictures and colours, Medium for the look in motion, High for the walls and the 15 units.) The script never stops these effects, also not when the barrier itself is removed.

Four solid pillars, radius 2.12, stand at (12.53 or -12.53, -301.67) and (12.53 or -12.53, -349.24). Enemies keep to an eight-sided walk area whose edge is 32 to 38.5 from the hall centre, with holes at the pillars. The hero's centre reaches about 38.9 along the round wall (the wall less his radius 1.175), and x -35.2 and 35.6 at the west and east barriers. No floor the hero can reach hurts. There is no chest, breakable or placed pickup.

**Entry records.**

| Record | Place | Facing | Use |
| --- | --- | --- | --- |
| 0 | (0.05, 273.84, -265.06), floor 270.63 | +z | arrival, in the closed north alcove |
| 1 | (0.04, 271.79, -325.72), floor 270.63 | +x | hall centre, opening |
| 2 | (28.713, 272.489, -326.005) | -x | the boss; she is put on the floor, 270.63 |
| 3 | (-10.79, 272.49, -325.42), floor 270.63 | +x | hero at the start of the fight |
| 4 | (22.94, 286.635, -326.005) | -x | where a living Grunt is moved; height kept, no floor search |

**Characters.**

| Entity | Who | Placed at | Enters |
| --- | --- | --- | --- |
| 0 | Darkest Faerie | (57.66, 270.64, -326.07), behind the east barrier | with the pack |
| 1 to 4 | Minion Warrior, 100 health, hits 7, 7 and 15 | no place of their own | only when one of her bolts ends: 4 units from the hero, on her side |
| 5 | Minion Grunt (curse) | (24.33, 286.91, -325.46) facing +z | by the script only |
| 6 | Minion Grunt (fire) | (24.33, 286.91, -328.41) facing +z | by the script only |
| 7 | Minion Grunt (slow) | (24.33, 286.91, -322.96) facing +z | by the script only |

Grunts have 50 health and hit for 25 or 50. The normal filling of the world must refuse entities 5, 6 and 7. A Warrior starts to act 77 ticks after it appears and drops one Nova Mote (item 172) when it dies. At most six characters can be bound at once; a seventh is refused silently.

**Volumes.**

| Volume | Shape | Fires for |
| --- | --- | --- |
| Fight entry (script trigger 0) | upright rectangle, corner (36.376, 269.20, -343.997), 37.25 along z, 20.85 tall, facing -x | the selected hero's body, from x 35.17 on the walking line (a walking hero can fire it one tick earlier, from x 35.06). The barrier stops him at x 35.63, so pressing into the barrier is enough. There is no other condition, not even that it was the body: a shot of the selected Roberta that crosses the rectangle starts the fight from afar |
| Landing place (script trigger 1) | upright cylinder, base (28.702, 270.608, -326.005), radius 6.0, length 3.0 | the selected hero's body only (7.0 from the axis), again and again while he is inside, and only while the landed window is open. A shot does not fire it |

**Camera.** The opening uses one fixed shot (track 4: eye (-10.55, 274.85, -330.69), looking along (0.963, -0.016, 0.269), focal length 493). At the end of the opening and at the start of the fight the follow camera is put 10 units behind the hero. Everything else, hero changes included, is the ordinary follow camera. There is no boss camera and no lock from the script.

**On screen.** The ordinary play display and the clock. The Darkest Faerie never gets the monster health bar, because no hit is ever dealt to her; Warriors and Grunts get it when hit (SPEC-0023, section 10). Nothing on screen shows the stun count, the shots held or the 15 s window.

**Music.** Stream 173, bank 30 (music row 191), from the load to the end. The script never touches it. The tune is a plain loop without parts: it has no combat part, so it sounds the same whether or not an enemy has noticed the hero (SPEC-0009, Music selection). The movies bring their own sound.

### B4. Pack 1432: the script in run order

**At the load.** Flags 364 and 358 go on. Placed effects 3 and 4 are stopped. When the pack becomes current: arena state 10 on (it holds the boss still), the three barriers on, effects 18 to 25 (the row on the east barrier) started.

**The control rule.** Once per tick the first true line of this list is done, and only that one:
1. The fight is over: nothing, for good.
2. The hero has reached the landing place in the window: the finale.
3. The clock has run out: the timeout ending.
4. The entry rectangle was touched and the fight has not begun: the start of the fight.
5. Arena state 11 is on: the director (B7, B8).
6. The opening has not been played: the opening.

Two ends can therefore never both run, and the finale wins if both fall on one tick. While a hero change runs, this list and the helper rule of B8 do not run.

**The opening (4.40a), once per load.**

| Tick | What happens |
| --- | --- |
| 0 | black bars on, fixed camera, both heroes' health and magic set to their maximum (a partner who was down is revived first), fade in over 0.5 s not waited, effects 3 and 4 start |
| 30 | hero to record 1, facing +x; bars slide away over 0.7 s |
| 90 | normal camera, hero free |

This refill is the only one in the arena. There is none at the barrier, at a hero change, or at the end.

**The start of the fight (4.40b), once per load.** Tick 0 is the tick on which the rectangle is touched.

| Tick, Tor selected | Tick, Roberta selected | What happens |
| --- | --- | --- |
| 0 to 13 | 0 to 13 | fade to black over 0.2 s, waited; the hero stays busy (B0) |
| 13 | 13 | all in one tick: movie 78 queued; hero to record 3; camera 10 behind him; Faerie to A on the floor; barriers on again; a silent change to Tor is asked for |
| end of 13 | end of 13 | movie 78 plays (877 frames, 29.23 s); the picture is clear after it |
| - | 14 to 79 | Roberta is seen at record 3, then Tor in her place |
| - | 80 to 140 | effects 18 to 25 again, black, then a 1.0 s fade in |
| 14 | 141 | control given, weapon drawn, clock set to 180 s, shown and started (it already counts this tick), swap mode 3, 364 on, arena state 11 on, arena state 10 off |

With Tor selected the 1.0 s fade-in is started on tick 13 and wiped out by the end of the movie, so no fade is seen. The Roberta column assumes the reload after the movie is done by tick 36; if not, all later ticks move by the delay (Medium; default: it is done).

### B5. The clock

- 180.0 s, shown on screen, counting down by 1/60 s per tick, floor 0. It reaches exactly 0.0 on its 10,800th counting tick.
- In play it never rests: it runs while she waits for the hero, during every stun, during Roberta's 50 s and during the 15 s landed window. The quick Mote panel (SPEC-0021) does not stop it or the world.
- The script stops it only from the tick the director starts a hero change to the tick he sees it ended (82 ticks).
- The pause page, the item screens, the map and the journal freeze the clock together with the whole arena, so a Mote can be changed there without losing time.
- An open text box stops the clock but not the arena: she, her orbs and the Warriors go on (SPEC-0026). In the fight this happens at one place only, the first Nova Mote (B6, Helpers).
- It is not raised, reset or given back by anything during the fight.
- The end is tested by the director only, and only while no landed window is open and no change is running. If the clock reaches 0 inside the 15 s window, the player still has the rest of the window. If the hero reaches the landing place, he wins with the clock at 0. If not, the director on the tick after the window closes does two things at once: he marks the time as over and starts the change back to Tor. The script stands still during a change, so the timeout ending begins only when the change is over, about 82 ticks later, with Tor selected. The same happens when the third stun is seen on the very tick the clock is at 0: first the change to Roberta, then the timeout ending.

**The timeout ending** (Tor selected at the start, no hero change):

| Tick from the touch | What happens |
| --- | --- |
| 10,813 | clock reads 0.0 |
| 10,814 | director marks the time as over |
| 10,815 | clock hidden; fade to black over 0.5 s, waited; the hero stays busy (B0) |
| 10,846 | Faerie, Grunts and all three barriers removed; swap mode 2; movie 80 queued and shown (786 frames, 26.2 s) |
| 10,847 | game over is set |

After the movie the hall is seen clear and empty behind the game-over page. No health changes and it is not a death. The page accepts Cross about 122 passes later. Each finished hero change before the end moves these ticks by the time the clock stood still.

### B6. Tor's phase (4.41): three counted stuns

She can never be hurt. Her health is not a measure of anything.

**What Tor needs.** A shield, and in the shield Mote place a Mote whose element equals the orb's, or the Nova Mote, which answers all six. An element Mote answers one orb in six on average. Without a fitting Mote no orb can be turned back; the only help inside the arena is a Nova Mote from a killed Warrior.

**Her cycle.**
1. At the start of the fight she stands on the floor at A and does nothing until the hero comes within 10 (horizontal). The clock runs meanwhile. She waits like this only once per load: after a return to Tor (B8) she attacks without waiting.
2. Within 10 at any time, except while she is stunned: a shove. No damage; the hero is thrown up and away from her and knocked down (speeds in SPEC-0054). The shove lasts 153 ticks and is chosen again as long as the hero is within 10.
3. Hero at 10 or more: when her pause has run out she picks once. One time in 11, or whenever the hero is guarding at that moment, a bolt. Otherwise an orb of one of six kinds, each equally likely. The pause is 60 to 240 ticks, drawn at the start of the fight and again each time a cast plays to its last tick. It counts down in every state of hers, also during a cast, a shove or a stun, until the third count.
4. A cast that is cut off, by a shove or by her own orb coming back before tick 65, draws no new pause. The old one is used up, so she casts again on the first tick she stands free with the hero at 10 or more. This is the usual case when Tor turns orbs back from up to about 17 units; from 20 or more the orb comes back after tick 65 and the pause has been drawn (Medium for the distances, which are computed).

**Which Mote.** A glow at her hand shows the kind of the orb from the first tick of the cast to the release. A bolt has no glow.

| Glow | Motes that turn it back |
| --- | --- |
| red | 160 Fire, 161 Lava |
| green | 164 Leaf, 165 Rock |
| yellow | 170 Light, 171 Sun |
| blue | 162 Bubble, 163 Water |
| slate grey | 166 Fog, 167 Wind |
| purple | 168 Smoke, 169 Shadow |
| any | 172 Nova, 173 Supernova |

She turns toward the hero only while she stands free and while she casts, a quarter of the remaining way per tick. Her clips and sounds are in SPEC-0054.

| Attack | Opens on tick | Whole cast | Flight | End |
| --- | --- | --- | --- | --- |
| Orb | 24 | 65 | 0.75 per tick, follows the hero in all directions | 10 damage at 1.5 from him, or turned back |
| Bolt | 32 | 93 | the same | no damage; at 2.0 from him a Warrior appears; cannot be turned back |

A hero who guards on tick 24 of an orb cast gets a bolt instead. So the shield must be down at the pick and at the release, and up before the orb arrives.

**Turning an orb back.** All must hold on the tick the orb is within 1.5: the shield was already up at the end of the tick before; the hero faces the orb (the flat angle between his facing and the direction to it is under 60 degrees); the Mote's element equals the orb's, or it is the Nova Mote. It costs no magic and no Mote charge. If one is missing, the hero takes 10, which no armour lowers, and flinches. No orb, bolt or shove of hers puts a status on him, whatever the colour of the orb (High). A jump does not avoid an orb. A Warrior or Grunt that attacks in front of an idle hero with weapon and shield out raises his guard by itself, and that counts as guarding too: it can turn her next orb into a bolt. The flight takes 13, 20, 26, 40 and 53 ticks for a first distance of 10, 15, 20, 30 and 40 between orb and hero. The orb opens at her hand, about 2 units nearer than A, so counted from A it takes about 10, 17, 24, 37 and 50 (Medium).

**Stun.** The orb flies back at the same speed and stuns her at 1.5, whatever she is doing. She stays stunned 180 ticks on the floor; there is no shove in this time. The stun alone counts nothing.

**The strong hit.** Only these end the stun and count: the third swing of Tor's chain, the clockwise or counter-clockwise gesture swing, and the plunge from the air. The first two swings, the lunge and the charged attack only make her flinch. A strong hit counts on any tick of the stun. One count is complete 37 ticks after the hit. If the stun runs out without it, nothing is counted and nothing is lost: earlier counts stay.

After the first and second count she goes on as before, and shoves at once if Tor is within 10. After the third count she no longer shoves, casts or counts her pause, and arena state 12 goes on.

**Helpers.** None in the first round except the Warriors her bolts make; after a return to Tor, living Grunts are there too (B8). A Warrior stays until the player kills it: stuns, counts, hero changes, her fall and the finale do not remove it.

**The first Nova Mote.** The Mote a dead Warrior leaves does not run out of time and gives 100 charge. If it is the first Nova Mote of the save and the hero is not occupied when he takes it, the full find scene plays (SPEC-0021, Item showcase): near camera, pose, and a text box that stays at least 2.0 s and until the player has closed it. The clock stands still while the box is open. She and the Warriors go on, but every hit on the hero is thrown away while the box is open (SPEC-0036, Taking a hit), so he loses no health. An orb that arrives in that time is used up without effect, and it cannot be turned back. Her shove is not a hit and is not thrown away: within 10 of her he is pushed off at the usual speed, without damage. The scene sets his pose again in the same tick, so he slides away in the pose instead of falling, and the box stays open (High for the push, Medium for the look). Later Nova Motes show only the small pop and stop nothing.

**Sound working distance.** 15 to 30 units west of A. From more than about 35 the walk and three swings do not fit into 180 ticks.

### B7. The change of hero

The player can never change hero in the fight. The director does it twice at most per round.

| Tick | What happens |
| --- | --- |
| S | arena state 12 is seen with Tor selected: clock stops, change with sound, effects and white flash is asked for |
| S + 37 | picture white |
| S + 38 | Roberta stands exactly where Tor stood, same facing; camera does not jump |
| S + 81 | the change ends |
| S + 82 | Grunts 7, 6 and 5 enter at their records; state 12 off, state 14 on; clock runs again |

The change back to Tor is the same with state 13 in place of 12, nobody entering, and state 15 set at the end.

- Health and magic belong to each hero. The one who leaves keeps what is left, nothing changes it while away, and the one who enters has what he or she left with. Roberta's first entry is at full, from the opening.
- The incoming hero's timed effects (curse, slow and so on) are cleared. The outgoing hero's placed Mote attacks mostly end.
- No control during the change, but enemies move and a hit counts.
- The weapon is put away by the change.

### B8. Roberta's phase (4.42) and the landing (4.43)

**She floats.** State 14 goes on at S + 82, after she has acted in that tick. She takes it up at S + 83 and makes her first step up at S + 84: 0.05 per tick from the floor toward 15 above it. She stays over A, attacks nothing and does not shove. She waits 3,000 ticks (50 s), counted from S + 84.

**Three shots.** Every shot of Roberta's that overlaps her body is taken in. No aim point, colour or Mote matters.

| Shots held | She moves toward |
| --- | --- |
| 0 | 15 above the floor |
| 1 | 10 |
| 2 | 5 |
| 3 | falls |

- A held shot lasts 180 ticks. The next one must come within 179 ticks, or the number drops by one, and by one more after each further 180.
- A shot needs at least 1 magic to leave the wand. A shot that is taken in costs no magic and no Mote charge. So Roberta cannot run dry on the Faerie, only on Grunts.
- Shots fly at the first enemy of her target list, and a Grunt that is nearer can be that one. Best place: 3.5 to 4 east of A (x about 32.2 to 32.7), facing west. The first shot needs no target: for about 40 ticks a level shot meets the rising body.

**The fall.** Third shot: straight down at 0.1 per tick, about 50 ticks from height 5. On the floor arena state 16 goes on.

**The 15 seconds.** Let T be the tick the director first sees state 16. This is the tick she lands. He opens the window at the end of T, so contacts count on the 900 ticks T + 1 to T + 900, the last one included. If the hero's body is in the landing cylinder on any of these ticks, also if she was there before, the finale runs in that same tick. No button is needed. The boss is not tested and Grunts do not matter.

**Missed.** If there was no contact on T + 900 either, the window closes in that tick, state 16 goes off and 13 on, and the change back to Tor starts on T + 901. If instead the 50 s run out, she sinks at 0.05 per tick, there is no 15 s window, and state 13 goes on when she is down. Either way Tor returns where Roberta stood, her stun count is 0, and the round begins again on what is left of the clock. It is not a loss. She does not wait for Tor to come near this time. State 15 goes on 82 ticks after the change starts, she takes it up one tick later, and one tick after that she makes her first choice: a shove if Tor is within 10, which is usual because Roberta stood close; otherwise a cast as soon as the rest of the pause left over from the third count has run out.

**Helpers.** Beside the three Grunts at S + 82 a second rule runs while Roberta is selected and state 12 is off. It goes through Grunts 7, 6, 5 in this order, for ever. A Grunt takes its turn if it has not yet had a first turn since the load, or if it is dead. A turn waits 8.0 s; if Roberta is still selected, the Grunt is moved to record 4 (only a living one moves) and brought in again. Bringing in does not ask whether it is already there, so:

| Ticks after Roberta's turn starts | What happens with all three alive |
| --- | --- |
| 480 | Grunt 7 jumps to record 4 and a second Grunt 7 appears at its record |
| 960 | the same for Grunt 6 |
| 1,440 | Grunt 5 jumps to record 4; the second one is refused, six characters are bound |

Each living Warrior takes a place and makes a refusal come earlier. A killed Grunt comes back 8 s after its turn begins, at the spot where its body was removed. After a return to Tor, living Grunts stay and fight Tor; the rule pauses. At the next change to Roberta all three are brought in once more, as further copies where places are free.

**The finale**, all in one tick: clock hidden; north barrier removed; swap mode 2; flags 94 and 365 on; Faerie and Grunts removed (Warriors stay); next world pack 1300 with message 80; movie 85 queued (1629 frames, 54.3 s). No fade. Pack 1300 loads after the movie. The refill call made here does nothing: health and magic stay as they are.

### B9. Every way to lose, and what a retry gives

| What happens | Result |
| --- | --- |
| The clock ends | timeout ending (B5) |
| The selected hero dies in the fight | game over about 154 ticks later; the partner does not take over, because swap mode 3 refuses it |
| Window missed or 50 s over | not a loss; back to Tor |
| Shot too late | not a loss; one shot fewer |

Exceptions to the death row, both real:
1. **The shove lifts a dead hero.** She does not ask whether the hero is alive. If a shove hits the body in the first 63 ticks or so of the death, he flies, gets up and plays on with 0 health. The next hit that costs health kills him again.
2. **A director's change saves the fight.** If the hero dies less than about 63 ticks before a director's change starts, the change goes through, the other hero plays on and there is no game over. The dead one stays down for the rest of the fight.

After exception 2 the fight cannot be won any more once the dead hero is needed. The change to a dead hero is refused, but the director does not look at the answer: on the next tick he acts as if it had worked. There is no white flash, and the clock stands still for that one tick only.
- Roberta down, third stun: the Grunts enter and the Faerie rises, but Tor stays selected and cannot shoot. After 50 s she sinks, nobody can be changed, and she stays still until the clock ends. The 8 s Grunt rule does not run, because it asks for Roberta.
- Tor down, return to Tor: the Faerie starts her cycle again, but Roberta stays selected, and none of her attacks counts a stun. The 8 s Grunt rule goes on, because Roberta is still selected.
In both cases only the clock or a death ends the fight. High for each rule; Medium for the whole chain, which was put together from the rules and not seen in play. Default: build it this way.

The timer that leads to game over does not stop the clock or the boss. There is no revival by potion in this pack.

**Retry.** Continue on the game-over page applies the last save or load of the session, or goes to the title if there was none. The usual place is the hall's save point, before the ring. Movies 72 and 78 play again. Everything in the arena is new: clock 180 s at the next touch, no counts, no Warriors, Grunts outside, barriers on, both heroes refilled by the opening. Items, money and Mote charges are those of the snapshot, so a Nova Mote won in the lost try is gone.

### B10. Pack 1300, the gardens after the fight

**Arrival (4.44).** In the activation tick: message 80 sets 366, puts the hero at record 2, (0.05, 1537.66, -124.13) facing -z (floor 1536.38), the normal camera at distance 15, angle 0, so 15 **in front of him** at (0.05, 1539.9, -139.1), looking back south at his face (High; part C, C0, rule 6); the message is used up. The hero is free at once. The selected hero is the one who ended the fight, normally Roberta; swap mode is 2, so the player may change. Flag 366 comes from message 80 only. Loading the pack with 94 on and no message gives neither the place nor 366.

**What is different from Act 2.** Old townsfolk, guards and enemies are gone. The two stalls' goods still lie there and the ordinary Buy prompt works without a keeper (Medium). All three doors show "Enter" and answer Square with line 176, so nobody leaves the garden. Music: stream 158, bank 26, the plain one.

**Guests before 367.** One character place in memory holds one group at a time. A group loads on the first tick of a contact of the selected hero's body, with 94 on, 367 off, and only if it is not the group already there; it replaces the other.

| Trigger | Where | Group | Condition |
| --- | --- | --- | --- |
| 6 | box x -42.5 to 42.7, y 1503.9 to 1616.0, z -255.5 to -58.7 | north: Seradar (-26.1, -143.2), King Hagen (-21.9, -132.5), King Skarl (-17.3, -124.5), Lucy (26.9, -142.7), Patricia (22.7, -133.7), Hubert (18.0, -125.7), Queen Fyora (0.0, -133.8) facing south; floor 1536.38 | none |
| 7 | box x -42.4 to 42.8, same heights, z -55.8 to 266.7 | south: Illusen (2.95, 1513.63, 73.86) | none |
| 8 | sphere (124.9, 1530.5, -65.7), radius 75.4 | east: Chelsie (170.9, -33.7), Lexa (147.6, -28.8), Whitney (130.3, -27.7), Primrose (179.6, -50.1), Mistress Marion (170.9, -58.2); floor 1531.0 | 421 |
| 9 | sphere (-125.8, 1530.5, -66.2), radius 76.0 | west: Prince Tourin (-183.4, -29.2), Princess Dona (-179.6, -25.8); floor 1531.05 | 417 |

(Pairs are x and z.) The arrival point lies inside trigger 6, so the north group comes as soon as it is loaded, with Queen Fyora 9.7 in front of the hero. She loops animation 26 and cannot be hurt.

**The walk.** Down the stair and south. The straight line x = 0 is blocked twice: a divider with walls at x -15.3 to 15.4, z -93 to -67, and a round platform at x -9.3 to 9.3, z 53 to 71. Go round on either side (free line: x 17 at z -80, x 10 from z -55 to 160; Medium-High, computed and not walked).

**The farewell (4.45), script trigger 2.** Box x -17.9 to 18.0, y 1508.8 to 1536.2, z 174.6 to 181.6. First tick of a contact, selected hero's body, 366 on, 367 off.

| Tick | What happens |
| --- | --- |
| 0 | 367 on; fade to black over 1.0 s, waited; the hero stays busy (B0) |
| 61 | guests removed; movie 79 queued (1115 frames, 37.17 s); the farewell group is asked for |
| end of 61 | movie 79; afterwards the picture is clear |
| 62 to L | wait until the group is loaded (L is the tick this ends) |
| L | Queen Fyora loops animation 26 and cannot be hurt |
| L + 30 | the picture turns black at once and clears over 1.0 s, not waited |

So the garden is seen clear for at least half a second, then goes black and fades in. This follows from the order of the steps (High for the order, Medium-High for the look). The hero was never moved: he stands where he touched the box, or up to 13.7 units further if he was walking. He is busy again during the 1.0 s fade in.

The group (set 21): Old Knight (-3.0, 223.0), Master Torak (-9.0, 221.5), Servant Faun (14.5, 219.0), Gord the Merchant (-14.5, 219.0), Old Lady (3.0, 223.0) and Kell the Beggar (9.0, 221.5) stand in a row south of the box at floor 1523.72, facing north. Queen Fyora stands apart at (0.1, 1514.1, 81.97) facing south, on the far side of the ending band. The hero can talk to the six. They are the legends in the disguises of the earlier acts, and the name plate keeps the disguise: Old Knight is King Altador, Master Torak Torakar, Servant Faun Fauna, Gord the Merchant Gordos, Old Lady Jerdana, Kell the Beggar Kelland. Do not show the true names (SPEC-0022, Speaker name and colour; High). He cannot reach Fyora before the ending starts.

**The ending (4.46), script trigger 3.** Box x -97.9 to 98.0, y 1509.3 to 1536.7, z 87.2 to 105.8, the full width of the garden. First tick of a contact, selected hero's body, 367 on, 368 off.

| Tick | What happens |
| --- | --- |
| 0 | fade to black over 1.0 s, waited; the hero stays busy (B0) |
| 61 | movie 83 queued (1072 frames, 35.73 s); 368 on in the same tick |
| end of 61 | movie 83 |
| next play pass | the credits open because 368 is on |

On the way south the band does nothing, because 367 is off. The first-tick rule matters here too: a hero inside the band when 367 comes on must leave for 3 ticks and return.

**The credits.** 623 rows, 235.4 s, own music (bank 18). They cannot be left with any button. At the end the world is taken down, all flags are cleared, and the logo, the attract movies and the title follow. No save is offered and there is no free play.

**Lines of the guests.** Each speaker steps through a triple on repeated talks, one line for each talk. The steps start again at every load of the pack. Tor and Roberta get different lines only where two triples are given; the step is shared, so a change of hero goes on at the same place in the other triple.

| Speaker | Lines |
| --- | --- |
| Seradar | Tor 118 to 120, Roberta 121 to 123 |
| King Hagen | 36 to 38 with flag 593 on, else 39 to 41 |
| King Skarl | 215 to 217 |
| Lucy, Patricia, Hubert | 145 to 147; 139 to 141; 142 to 144 |
| Queen Fyora (both places, one shared counter) | 115 to 117 |
| Tourin, Dona | 188 to 190; 42 to 44 |
| Chelsie, Lexa, Whitney, Primrose, Marion | 0 to 2; 3 to 5; 6 to 8; 9 to 11; 12 to 14 |
| Illusen | 148 to 150 |
| Old Knight, Torak, Faun, Gord, Kell | 154 to 156; 173 to 175; 157 to 159; 160 to 162; 136 to 138 |
| Old Lady | Tor 163 to 165, Roberta 166 to 168 |

### B11. What a save holds after the end

- The game never saves by itself. The garden has one save point, (15.43, 1514.50, 101.27), inside the band of trigger 3. It works from the arrival until 367 comes on.
- A save made there holds 94, 358, 364, 365 and 366, and either hero may be selected. Loading it puts the hero back at the save point with no message. The guests are empty until a guest trigger is touched; the save point lies inside trigger 7, so Illusen comes at once. Trigger 2 and the ending work as usual.
- After 367 the save point cannot be used: its 5-unit range ends at z 106.3, the band takes the hero from z 107.0 on, and during the fade that follows he is busy, so Square does not open the save page. A save with 367 on and 368 off therefore cannot be made in play. The pack has a rule for it all the same: with 367 on at the load the farewell group is loaded with the pack, without the looping animation and the protection of Queen Fyora. Build the rules as they are; no special case is needed.
- 368 is never in a save.
- A player who ends the game without saving in the garden has, at best, the save made in the hall before the fight. That is how the original is.

### B12. What a rewrite most likely gets wrong here

| What the player sees | The rule that was missed |
| --- | --- |
| The ring does nothing, or fires as soon as the hall loads | It needs 338 on and the first tick of a contact. The hero arrives inside it with 338 off |
| Stuck in the alcove at the start | The opening moves the hero to the hall centre on tick 30, by itself |
| The fight never starts | The entry fires at x 35.17, before the barrier stops him at 35.63. The barrier must not be thicker and the body reach of 1.175 must count |
| The clock is already well down after movie 78, or the picture stays black | No tick runs during a movie; its end clears the fade and lets the waiting script go on |
| The boss attacks behind the barrier, or never attacks | State 10 holds her until the start of the fight. After it she waits until the hero has once been within 10 |
| Orbs cannot be turned back | Shield down at the pick and at tick 24, up one tick before arrival, facing it, Mote in the shield place with the orb's element |
| She only throws bolts | The hero holds the shield all the time. That is correct |
| Stuns do not count | Only a strong hit counts, not the stun. The first two swings must not end the stun |
| The stun count falls back | It is kept until a full return to Tor |
| Roberta comes in weak or Tor is healed | One refill for both, in the opening. None at a change |
| The player can change hero, or the partner takes over after a death | Swap mode 3 from the start of the fight |
| The clock runs during the change of hero, or stops in the 15 s | The script stops it only from the start to the end of a change; a freezing screen or an open text box holds it too (B5) |
| After a missed window she waits again until Tor comes near | She waits only at the start of the fight (B6, B8) |
| She rests after an orb was turned back early | A cut-off cast draws no pause (B6) |
| Roberta's shots do nothing | The boss takes in shots by overlap even though she cannot be hurt, and only while she floats |
| Three shots do not bring her down | Each must follow within 179 ticks; the nearest Grunt may take the shot |
| Roberta has no magic left | A shot taken in by the boss costs nothing |
| Only one wave of Grunts, or endless Grunts | Three at the change, then one turn every 8 s, at most six characters in all |
| The end does not come although the hero stands beside her | The cylinder must be tested on every tick of the window (T + 1 to T + 900), not only on entering |
| The hero stands frozen, or can still fight and save, while the picture fades | He is busy: nothing new can be started, but a walk that has begun goes on (B0) |
| A missed window ends the game | It leads back to Tor with the stun count at 0 |
| After movie 85 the hero stands at the garden gate and nothing more happens | Message 80 must reach pack 1300. It alone sets 366 |
| The ending starts on the way south | The band needs 367 |
| Nothing after movie 83 | 368 opens the credits on the next pass |

### B13. Order of building

1. Movie queue rule (B0), hall triggers, load of 1432. Check test 1 and 2.
2. Arena place, barriers, opening, entry, clock, timeout ending. Tests 3 to 5. The timeout needs no boss.
3. Boss cycle: wait, shove, orb, bolt. Then turning back, stun, strong hit, count.
4. Hero change by the director, with the clock standing still.
5. Floating, shots, fall, window, finale, return to Tor.
6. Grunts and the 8 s rule; Warriors and the Nova Mote.
7. Death, retry, the two exceptions.
8. Garden, farewell, ending, credits, save.

### B14. Test list

| No. | Setup | Action | Result |
| --- | --- | --- | --- |
| 1 | 1411, 337 on, 338 off, hero at record 0 | wait 60 ticks | nothing |
| 2 | the same | walk to (-32, 48), back to (-8, 48) | movie 71 and 338 at the legends; 10 ticks after the ring contact movie 72; then 1432 current |
| 3 | 1432 fresh, both heroes at half health and magic, Tor selected | wait | tick 0 both full; tick 30 hero at (0.04, 270.63, -325.72); tick 90 free; 364 and 358 on; no clock |
| 4 | after 3 | hold east | touch at x between 35.05 and 35.63; movie 78 at the end of tick 13; tick 14 clock running; Tor at (-10.79, 270.63, -325.42); Faerie at A |
| 5 | after 4 | stay at record 3 (39.5 from her) | no attack; clock 0.0 on tick 10,813; movie 80 on 10,846; game over on 10,847 |
| 6 | as 3 with Roberta selected | touch the entry | Tor selected; clock starts on tick 141 |
| 7 | fight | hold the shield without pause at 20 units | only bolts; each makes one Warrior 4 units from the hero |
| 8 | fight, fire orb, Mote of another element | shield up, facing | 10 damage, no stun |
| 9 | the same with a Nova Mote | shield up after tick 24 | no damage, no magic used; she is stunned 180 ticks |
| 9a | orb of red glow at 12 units, Mote 161 in the shield place | turn it back, then stay at 12 units without a strong hit | cast cut off before tick 65; stunned 180 ticks; the next cast starts on her first free tick |
| 9b | no Nova Mote found in this save | take the one a Warrior left, close the box | find scene; clock value unchanged while the box is open; hits in that time cost no health. A second Nova Mote gives only the small pop |
| 9c | as 9b, Mote taken 8 from her while she is not stunned | leave the box open | the hero is pushed away from her in the pose; health unchanged; box still open; clock unchanged |
| 10 | stunned | first and second swing only | one flinch each; count stays; after 180 ticks she goes on |
| 11 | stunned | third swing | count + 1 37 ticks after the hit |
| 12 | third count done at tick S (director) | - | clock value equal on S and S + 81; Roberta at Tor's spot; Grunts 7, 6, 5 at their records on S + 82 |
| 13 | Roberta with 1 magic | three shots into the boss 100 ticks apart | hover goal 10, 5, then the fall; no magic spent (ordinary regeneration may add some) |
| 14 | Roberta | second shot 180 ticks after the first | number held is 1, not 2 |
| 15 | landed on tick T, Roberta 8.5 from A | wait | change to Tor starts on T + 901; stun count 0; clock went on until then |
| 16 | landed on tick T, Roberta 3.6 from A | nothing | finale on T + 1: movie 85; 94 and 365 on |
| 17 | clock at 5 s when the window opens | walk in after 10 s | movie 85, no timeout |
| 17a | as 17 | stay outside | change to Tor from T + 901; timeout ending starts about T + 983 with Tor selected; movie 80; game over |
| 17b | landed on tick T | first contact on T + 900; again with T + 901 | T + 900: finale. T + 901: no finale |
| 18 | Roberta's turn, no kills, no Warriors | wait 1,440 ticks | five Grunts; the sixth refused |
| 19 | Tor dies at 20 units, no change due | wait | game over about 154 ticks later; Roberta does not enter |
| 20 | after 19, last save in the hall | Continue | hall, 338 as saved; the arena starts new; clock 180.0 at the next touch |
| 21 | after the finale | - | 1300, hero (0.05, floor, -124.13) facing -z; 366 on; north group present |
| 22 | after 21 | walk south through z 87 to 106 | nothing; Illusen present |
| 23 | after 22 | touch z 173.5 | 367 on at once; movie 79 on tick 61; six guests at z 219 to 223 |
| 24 | after 23 | walk north to z 106 | movie 83 on tick 61; 368 on; credits; title; all flags off |
| 25 | 1300 loaded with 94 on, no message | walk to z 175 | 366 off; no movie |
| 26 | garden save made in 22 | load | hero at the save point; 366 on, 367 off; 23 and 24 work |

### B15. Open points

- How long the reload after movie 78 takes when Roberta is selected (B4). Default: done by tick 36.
- The look of the picture between movie 79 and its fade-in (B10). Default: clear, then black, then a 1.0 s fade.
- The chain with a hero left down (B9). Default: as written.
- The garden walk was computed, not walked. Default: the free line given.

## Part H: every enemy of Act 4, as it acts in its places

### H0. Scope and how to read this

This part covers the ordinary enemies of Act 4 in packs 1350, 1353, 1358, 1363, 1371, 1381, 1382, 1392, 1393, 1397, 1398, 1414 and 1432. It has the table of every placement (H2), the common life of an enemy with the traps of these places (H3 to H6), one page for each kind (H7), what each pack's script does to them (H8), a tick table (H9), a checklist for an enemy that stands still (H10), the mistakes to expect (H11), a test list (H12) and the open points (H13).

- **Packs with no enemy at all:** 1370 (hub), 1391, 1394, 1395, 1396, 1411. If a rewrite shows an enemy there, it is wrong.
- **Pack 1369** (Secret Sewers) is beside the route. Its Tentacles and Giant Slorgs are in H2 for completeness; their guides are SPEC-0065 "Tentacle" and "Slorg and Giant Slorg".
- The places themselves, their doors, scenes and puzzles are in the other parts: city and districts in part C, Mortogs and Park Shrine in part D, Money District, Library and Treasury in part E, Bazaar and Sewer Shrine in part F, final arena in part B. The Coliseum and Heroes' Rest have parts of their own; H8 has what their enemies need. This part repeats only what an enemy needs.
- The full build guide of a kind is in SPEC-0064 or SPEC-0065. The pages here hold the numbers that matter in Act 4, and the corrections.

**If all enemies feel wrong, not one kind,** begin with the section "Shared rules to test first when all enemies feel wrong". It lists the rules every kind shares (tick rate, travel, frozen facing, turning, choice, defence, push), worst first, each with a test of one minute. Come to the pages of the kinds (H7) only when those are right.

**Units.** 60 ticks are one second. Distances are world units. Facing is in degrees: 0 looks along +z, 90 along +x. "Set n" is the character region pack + 1 + n; "in the pack" means the characters come with the pack itself. "s" is the tick on which the strike animation is requested; the choice was made one tick earlier. Chances: a "chance 50" passes on 49 of 100 rolls, because the roll (1 to 100) must be strictly below it.

**Confidence.** High from code and disc data unless a line says otherwise. Nothing in this part was watched in the running game.

### H1. The four rules that decide whether an enemy lives at all

A rewrite in which enemies "stand still" nearly always breaks one of these. They come before any AI.

1. **Is the set loaded?** The four districts and the Library load the hostile set only while their flag is off (Arena 100, Money and Library 102, Bazaar 104, Park 106), in a thread, so the enemies come some ticks after the pack. Coliseum, Heroes' Rest and the Park Shrine load sets by script (H8).
2. **Is the enemy taken up?** Each block of characters (the pack's own, and each loaded set) is walked once per tick. An enemy is taken up when it is not killed, not reserved for a summoner, not refused by the script, its ground cell is switched on, and it is nearer than 280 to the hero (in three dimensions). The nearest comes first. A block holds **at most 6** at once. An enemy beyond 280, or in a cell switched off, is let go; a farther one is swapped for a nearer one, one swap per tick. An enemy let go alive comes back at full health where it was let go (a sentry who was still on his post: at his placed point; a sentry let go while he fights: where he was let go).
3. **The exception:** a set loaded without the keep word is not walked. It holds up to 15 and brings nobody by itself; only a script's activation does. In Act 4 two sets with enemies in the table of H2 are loaded so: set 7 of Heroes' Rest, and set 5 of the Park Shrine (the double of Harris and the small creature, both only for the scene of part D, D.8). Their characters are not let go by distance either.
4. **Does it get its tick?** An enemy whose ground cell is switched off gets no tick at all: no AI, no movement, no animation. An enemy held by a script gets its animation but no AI until the script lets it go.

Then the AI itself: H3.

### H2. Every placement

Columns: entity id for script calls; kind and row of the monster table; hit points; home; facing; how it starts; alarm group (- is none); drop ordinal (- is none; what it gives: the list "What the drop ordinals give" below).

Starts:

- **hide w**: hidden at home, comes out when the hero is nearer than w times the factor of his gait (H4). **hide 0** never comes out by distance, only with its alarm group.
- **wander R**: walks to random points in a square of side R around home. R 0 means anywhere on its walk mesh.
- **sentry**: stands at home and looks around, notices as in H4.
- **patrol n**: walks path n of the pack's path list.
- **idle**: stands for ever.
- **reserved**: has no place of its own; only a summoner or a script brings it.

Damage of each kind: H7. Seven harmless creatures carry the same "hostile" mark on the disc and are left out here: one in set 0 and one in set 1 of 1350, four in 1363 itself (Mortogs) and one in set 4 of 1363. They never fight.

**What the drop ordinals give.** Only the enemies listed here leave anything of their own when they die; all other enemies of Act 4 have no drop. "G1 + 200" means: one roll of drop group 1; if its money roll fails, 200 NP are paid instead and no item is rolled. "G1" alone: if the money roll fails, the item roll follows. Odds in 100: G0: 50 times 25 to 75 NP, 20 one food or small Negg, 30 one Bubble, Leaf, Fog, Fire, Smoke or Light Mote. G1: 40 times 300 to 800 NP, 25 one Water, Rock, Wind, Lava, Shadow or Sun Mote, 20 a Silver Negg, 15 a Nova or Supernova Mote. G2: 40 times 10 to 40 NP, 20 one food, 10 a Mote as in G0, 30 nothing. Groups and rolls: SPEC-0021, Drop and money flow. High (disc and code; not played).

| Pack | Entity: what it leaves |
| --- | --- |
| 1350, set 0 | 2, 3, 11, 14: G1. 15: G1 + 200. 7, 8: G0 + 200. 10: G0 + 250. 22: G0 |
| 1353, set 0 | 1, 5: G1 + 200. 2: G1 + 25. 12, 14: G1. 7, 11: G2. 8: G2 + 50 |
| 1358, set 0 | 2, 6: G1. 3: G1 + 150. 7: G2 + 50. 11: G2 + 25. 12: G0. 14: G0 + 75. **9: a Sun Mote. 10: a Potion of Power** (always) |
| 1363, set 0 | 4, 15, 17: G1 + 100. 13, 24, 27: G1. 11: G2. 22, 33: G2 + 25 |
| 1369 | 1 and 4: 100 NP. 5: 75 NP. 12: 125 NP. **3: a Shadow Mote. 7: a Red Juppie** (always) |

#### Pack 1350, Arena District

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 2 | Brute (169) | 300 | -21.7, 17.3, -284.7 | 0 | hide 10 | 5 | 1 |
| 0 | 3 | Brute (172) | 300 | 19.2, 17.3, -284.1 | 0 | hide 10 | 5 | 2 |
| 0 | 4 | Magician (198) | 80 | -0.1, 17.3, -255.2 | 0 | patrol 0 | 5 | - |
| 0 | 5 | Brute (169) | 300 | -128.0, 0.0, -293.5 | 0 | hide 10 | 6 | - |
| 0 | 6 | Brute (173) | 300 | -145.9, 0.0, -296.5 | 0 | hide 10 | 6 | - |
| 0 | 7 | Wizard (214) | 200 | -144.0, 0.0, -272.0 | 0 | hide 10 | 6 | 3 |
| 0 | 8 | Brute (169) | 300 | 275.9, 35.2, -406.9 | 0 | hide 0 | 7 | 4 |
| 0 | 9 | Brute (172) | 300 | 307.5, 9.5, -377.0 | 0 | hide 0 | 7 | - |
| 0 | 10 | Magician (198) | 80 | 314.0, 26.0, -409.1 | 0 | hide 10 | 7 | 5 |
| 0 | 11 | Brute (173) | 300 | 123.7, 0.0, -478.6 | 0 | hide 10 | 8 | 6 |
| 0 | 12 | Magician (198) | 80 | 180.0, 0.0, -464.8 | 0 | hide 10 | 8 | - |
| 0 | 13 | Magician (202) | 80 | 128.0, 0.0, -416.0 | 0 | hide 10 | 8 | - |
| 0 | 14 | Brute (169) | 300 | -192.0, 0.0, -432.0 | 0 | hide 0 | 9 | 7 |
| 0 | 15 | Brute (172) | 300 | -224.0, 0.0, -440.3 | 0 | hide 0 | 9 | 8 |
| 0 | 16 | Magician (198) | 80 | -202.0, 18.0, -456.7 | 0 | hide 20 | 9 | - |
| 0 | 17 | Wizard (211) | 200 | 172.0, 0.0, -261.7 | 0 | hide 20 | 10 | - |
| 0 | 22 | Magician (199) | 80 | 172.6, 0.0, -248.8 | 0 | hide 20 | 10 | 9 |
| 0 | 18, 19, 20, 21 | Grunt (183) | 50 | none | - | reserved | - | - |

#### Pack 1353, Bazaar District

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | Brute (170) | 300 | 276.0, 0.0, 3.2 | 0 | hide 0 | 1 | 0 |
| 0 | 2 | Brute (173) | 300 | 346.1, 22.6, 24.9 | 0 | hide 0 | 1 | 1 |
| 0 | 3 | Artillery (162) | 300 | 310.0, 0.0, 15.7 | 0 | hide 20 | 1 | - |
| 0 | 4 | Brute (170) | 300 | 307.4, 0.0, 163.3 | 0 | hide 0 | 1 | - |
| 0 | 5 | Brute (173) | 300 | 385.7, 0.0, 171.5 | 0 | hide 0 | 1 | 2 |
| 0 | 6 | Artillery (164) | 300 | 352.3, 0.0, 207.1 | 0 | hide 20 | 1 | - |
| 0 | 7 | Warrior (209) | 100 | 277.6, 11.2, -162.5 | 0 | hide 0 | 3 | 3 |
| 0 | 8 | Warrior (209) | 100 | 302.0, 12.4, -174.5 | 0 | hide 0 | 3 | 4 |
| 0 | 9 | Artillery (163) | 300 | 305.3, -2.6, -150.3 | 0 | hide 20 | 3 | - |
| 0 | 10 | Warrior (209) | 100 | 457.8, 11.2, 46.1 | 0 | hide 0 | 4 | - |
| 0 | 11 | Artillery (163) | 300 | 466.8, 12.4, 34.1 | 0 | hide 0 | 4 | 5 |
| 0 | 12 | Artillery (162) | 300 | 444.4, -2.6, 28.5 | 0 | hide 20 | 4 | 6 |
| 0 | 13 | Brute (170) | 300 | 413.5, -2.7, -175.3 | 0 | hide 0 | 5 | - |
| 0 | 14 | Brute (173) | 300 | 458.2, -2.8, -134.5 | 0 | hide 0 | 5 | 7 |
| 0 | 15 | Artillery (166) | 300 | 446.6, -2.8, -159.4 | 0 | hide 20 | 5 | - |

#### Pack 1358, Money District

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | Brute (170) | 300 | -265.6, 0.0, -68.7 | 0 | hide 0 | 1 | - |
| 0 | 2 | Brute (173) | 300 | -216.6, 0.0, -75.3 | 0 | hide 0 | 1 | 0 |
| 0 | 3 | Wizard (214) | 200 | -243.4, 0.0, -102.7 | 0 | hide 10 | 1 | 1 |
| 0 | 4 | Archer (192) | 40 | -222.0, 0.0, 125.9 | 0 | hide 0 | 2 | - |
| 0 | 5 | Archer (190) | 40 | -238.7, 0.0, 111.9 | 0 | hide 0 | 2 | - |
| 0 | 6 | Wizard (213) | 200 | -215.4, 0.1, 104.8 | 0 | hide 10 | 2 | 2 |
| 0 | 7 | Archer (192) | 40 | -309.3, 0.0, 250.4 | 0 | hide 0 | 3 | 3 |
| 0 | 8 | Archer (190) | 40 | -351.9, -0.9, 282.4 | 0 | hide 0 | 3 | - |
| 0 | 9 | Wizard (213) | 200 | -349.4, 18.5, 256.8 | 0 | hide 15 | 3 | 4 |
| 0 | 10 | Magician (199) | 80 | -396.1, 0.0, -19.2 | 0 | hide 20 | 4 | 5 |
| 0 | 11 | Archer (190) | 40 | -395.6, 22.3, 16.8 | 0 | hide 0 | 4 | 6 |
| 0 | 12 | Magician (198) | 80 | -432.0, 0.0, -207.9 | 0 | hide 15 | 5 | 7 |
| 0 | 13 | Brute (173) | 300 | -396.9, 0.0, -179.8 | 0 | hide 15 | 5 | - |
| 0 | 14 | Magician (202) | 80 | -396.2, 0.0, -143.9 | 0 | hide 15 | 5 | 8 |

#### Pack 1363, Park District

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 4 | Wizard (211) | 200 | 182.2, -1.8, 282.7 | 0 | hide 10 | 1 | 0 |
| 0 | 9 | Archer (192) | 40 | 182.2, -1.8, 298.1 | 0 | hide 10 | 1 | - |
| 0 | 10 | Archer (190) | 40 | 194.1, -1.8, 288.7 | 0 | hide 20 | 1 | - |
| 0 | 11 | Archer (190) | 40 | 300.2, 1.1, 394.8 | 0 | sentry | 2 | 1 |
| 0 | 12 | Brute (170) | 300 | 293.2, 1.1, 396.4 | 0 | sentry | 2 | - |
| 0 | 13 | Brute (173) | 300 | 300.6, 1.1, 387.6 | 0 | sentry | 2 | 2 |
| 0 | 14 | Archer (190) | 40 | -143.1, 0.2, 237.0 | 0 | sentry | 3 | - |
| 0 | 15 | Brute (170) | 300 | -160.1, 0.2, 208.0 | 0 | hide 0 | 3 | 3 |
| 0 | 16 | Brute (173) | 300 | -173.7, 0.2, 219.0 | 0 | hide 0 | 3 | - |
| 0 | 17 | Wizard (211) | 200 | -335.1, 0.3, 402.4 | 0 | hide 15 | 4 | 4 |
| 0 | 22 | Archer (192) | 40 | -343.2, 0.2, 384.1 | 0 | hide 0 | 4 | 5 |
| 0 | 23 | Archer (190) | 40 | -310.3, 0.3, 409.4 | 0 | hide 0 | 4 | - |
| 0 | 24 | Brute (173) | 300 | 0.0, 0.2, 352.1 | 0 | hide 15 | 5 | 6 |
| 0 | 25 | Archer (190) | 40 | -12.9, 0.9, 371.1 | 0 | hide 10 | 5 | - |
| 0 | 26 | Archer (192) | 40 | 12.4, 0.9, 366.6 | 0 | hide 10 | 5 | - |
| 0 | 27 | Wizard (211) | 200 | -119.9, 0.2, 416.1 | 0 | hide 10 | 6 | 7 |
| 0 | 32 | Archer (192) | 40 | -158.3, 24.3, 408.6 | 0 | hide 10 | 6 | - |
| 0 | 33 | Archer (190) | 40 | -112.1, 0.2, 438.6 | 0 | hide 20 | 6 | 8 |
| 0 | 34 | Brute (173) | 300 | 186.6, 16.5, 407.6 | 0 | hide 15 | 7 | - |
| 0 | 35 | Archer (192) | 40 | 187.5, 0.3, 447.0 | 0 | hide 0 | 7 | - |
| 0 | 36 | Archer (190) | 40 | 208.2, 0.2, 384.5 | 0 | hide 0 | 7 | - |
| 0 | 5, 6, 7, 8, 18, 19, 20, 21, 28, 29, 30, 31 | Grunt (183) | 50 | none | - | reserved | - | - |

#### Pack 1369, Secret Sewers

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Tentacle (237) | 60 | -25.5, -0.7, 19.7 | 47 | wander 20 | - | - |
| pack | 1 | Tentacle (237) | 60 | 3.9, -0.7, -2.9 | 326 | wander 20 | - | 0 |
| pack | 2 | Tentacle (237) | 60 | -40.7, -0.7, 3.7 | 55 | wander 20 | - | - |
| pack | 3 | Tentacle (237) | 60 | -14.3, -0.7, -25.2 | 26 | wander 30 | - | 1 |
| pack | 4 | Giant Slorg (230) | 250 | -98.3, -0.7, 0.0 | 96 | patrol 0 | - | 2 |
| pack | 5 | Giant Slorg (230) | 250 | -98.3, -0.7, -132.9 | 96 | patrol 0 | - | 3 |
| pack | 6 | Tentacle (237) | 60 | 6.5, -0.7, -149.2 | 337 | wander 40 | - | - |
| pack | 7 | Tentacle (237) | 60 | -14.3, -0.7, -117.5 | 26 | hide 10 | - | 4 |
| pack | 8 | Tentacle (237) | 60 | -41.1, -0.7, -136.1 | 2 | hide 15 | - | - |
| pack | 9 | Giant Slorg (230) | 250 | -30.6, -0.7, -118.4 | 65 | patrol 0 | - | - |
| pack | 10 | Giant Slorg (230) | 250 | -1.0, -0.7, -118.4 | 308 | wander 30 | - | - |
| pack | 11 | Giant Slorg (230) | 250 | 0.6, -8.3, -59.6 | 308 | patrol 0 | - | - |
| pack | 12 | Giant Slorg (230) | 250 | -29.9, -8.3, -73.6 | 355 | patrol 0 | 10 | 5 |

#### Pack 1371, Coliseum

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Bandit (151) | 60 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 0 | 1 | Rogue (153) | 80 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 0 | 2 | Thug (154) | 120 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 0 | 3 | Bandit (151) | 60 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 0 | 4 | Thug (154) | 120 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 0 | 5 | Thief (152) | 50 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 1 | 6 | Dark Ixi Spearman (161) | 170 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 1 | 7 | Dark Ixi Spearman (161) | 170 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 1 | 8 | Dark Ixi Archer (158) | 200 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 1 | 9 | Dark Ixi Archer (158) | 200 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 1 | 10 | Dark Ixi Spearman (161) | 170 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 1 | 11 | Dark Ixi Archer (158) | 200 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 2 | 12 | Giant Drackonack (145) | 300 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 2 | 13 | Drackonack (144) | 55 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 2 | 14 | Drackonack (144) | 55 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 2 | 15 | Giant Drackonack (145) | 300 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 2 | 16 | Drackonack (144) | 55 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 2 | 17 | Drackonack (144) | 55 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 3 | 18 | Skeleton Fighter (227) | 75 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 3 | 19 | Skeleton Archer (224) | 50 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 3 | 20 | Skeleton Wizard (225) | 100 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 3 | 21 | Skeleton Fighter (227) | 75 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 3 | 22 | Skeleton Archer (224) | 50 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 3 | 23 | Skeleton Wizard (225) | 100 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 4 | 24 | Werelupe Elite (242) | 110 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 4 | 25 | Werelupe Basher (240) | 75 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 4 | 26 | Werelupe Bone Thrower (241) | 85 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 4 | 27 | Werelupe Bone Thrower (241) | 85 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 4 | 28 | Werelupe Elite (242) | 110 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 4 | 29 | Werelupe Basher (240) | 75 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 6 | 31 | Brute (173) | 300 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 6 | 32 | Warrior (204) | 100 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 6 | 33 | Warrior (206) | 100 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 6 | 34 | Warrior (209) | 100 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 6 | 35 | Grunt (188) | 50 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 6 | 36 | Grunt (183) | 50 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 7 | 37 | Brute (170) | 300 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 7 | 38 | Warrior (209) | 100 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 7 | 39 | Wizard (212) | 200 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 7 | 40 | Wizard (213) | 200 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 7 | 41 | Magician (201) | 80 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 7 | 42 | Magician (202) | 80 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 8 | 43 | Brute (174) | 300 | 25.8, 7.2, 0.0 | 270 | hide 40 | - | - |
| 8 | 44 | Brute (173) | 300 | 18.5, 7.2, 19.3 | 223 | hide 40 | - | - |
| 8 | 45 | Brute (170) | 300 | -26.4, 7.2, 0.0 | 90 | hide 40 | - | - |
| 8 | 46 | Wizard (213) | 200 | -18.3, 7.2, -18.7 | 48 | hide 40 | - | - |
| 8 | 47 | Wizard (216) | 200 | 0.0, 7.2, 26.3 | 180 | hide 40 | - | - |
| 8 | 48 | Wizard (211) | 200 | -0.1, 7.2, -26.5 | 0 | hide 40 | - | - |
| 8 | 49, 50, 51, 52 | Grunt (183) | 50 | none | - | reserved | - | - |

#### Pack 1381, Heroes' Rest, hub

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Warrior (205) | 100 | 4.9, 37.6, -138.6 | 90 | sentry | - | - |
| pack | 1 | Warrior (205) | 100 | -12.9, 37.1, -120.6 | 180 | sentry | - | - |
| pack | 2 | Warrior (205) | 100 | -53.2, 37.3, -114.4 | 0 | sentry | - | - |
| pack | 3 | Warrior (209) | 100 | -123.7, 37.6, -97.6 | 125 | sentry | - | - |
| pack | 4 | Warrior (209) | 100 | -67.2, 37.6, -54.2 | 180 | sentry | - | - |
| pack | 5 | Warrior (209) | 100 | -131.1, 37.6, -50.2 | 125 | sentry | - | - |
| pack | 6 | Archer (190) | 40 | 28.6, 19.6, -53.7 | 125 | sentry | - | - |
| pack | 7 | Archer (193) | 40 | -60.5, 19.6, -1.7 | 125 | sentry | - | - |
| pack | 8 | Archer (192) | 40 | 30.3, 19.6, 50.6 | 125 | sentry | - | - |

#### Pack 1382, Heroes' Rest, temple

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Flyer (177) | 700 | -61.5, -153.9, -73.4 | 30 | wander 50 | - | - |
| 0 | 1 | Flyer (177) | 700 | 60.6, -153.9, -72.7 | 30 | wander 50 | - | - |
| 1 | 2 | Archer (195) | 40 | -120.4, -211.0, -279.9 | 30 | sentry | - | - |
| 1 | 3 | Grunt (188) | 50 | -55.3, -211.0, -263.5 | 30 | sentry | - | - |
| 1 | 4 | Wizard (216) | 200 | -137.3, -211.0, -215.0 | 30 | sentry | - | - |
| 1 | 5 | Warrior (209) | 100 | -154.1, -211.0, -336.9 | 30 | sentry | - | - |
| 2 | 6 | Artillery (162) | 300 | 142.9, -211.0, -321.5 | 30 | sentry | - | - |
| 2 | 7 | Archer (190) | 40 | 161.3, -211.0, -255.4 | 30 | sentry | - | - |
| 2 | 8 | Grunt (183) | 50 | 78.4, -211.0, -303.7 | 30 | sentry | - | - |
| 2 | 9 | Wizard (211) | 200 | 119.7, -211.0, -279.7 | 30 | sentry | - | - |
| 3 | 14 | Wizard (212) | 200 | 238.5, -211.0, -25.6 | 30 | sentry | - | - |
| 3 | 15 | Grunt (184) | 50 | 237.0, -211.0, -121.1 | 30 | sentry | - | - |
| 3 | 16 | Archer (191) | 40 | 190.2, -211.0, -72.8 | 30 | sentry | - | - |
| 3 | 17 | Artillery (163) | 300 | 239.5, -211.0, -74.4 | 30 | sentry | - | - |
| 4 | 18 | Warrior (206) | 100 | 77.4, -211.0, 157.1 | 30 | sentry | - | - |
| 4 | 19 | Wizard (213) | 200 | 161.0, -211.0, 110.2 | 30 | sentry | - | - |
| 4 | 20 | Grunt (185) | 50 | 95.1, -211.0, 93.0 | 30 | sentry | - | - |
| 4 | 21 | Archer (192) | 40 | 125.8, -211.0, 149.0 | 30 | sentry | - | - |
| 5 | 22 | Warrior (207) | 100 | -77.1, -211.0, 157.4 | 30 | sentry | - | - |
| 5 | 23 | Grunt (186) | 50 | -96.5, -211.0, 93.6 | 30 | sentry | - | - |
| 5 | 24 | Archer (193) | 40 | -144.8, -211.0, 175.1 | 30 | sentry | - | - |
| 5 | 25 | Artillery (165) | 300 | -160.1, -211.0, 110.5 | 30 | sentry | - | - |
| 6 | 26 | Archer (194) | 40 | -238.8, -211.0, -77.3 | 30 | sentry | - | - |
| 6 | 27 | Artillery (166) | 300 | -238.8, -211.0, -17.7 | 30 | sentry | - | - |
| 6 | 28 | Grunt (187) | 50 | -241.5, -211.0, -112.4 | 30 | sentry | - | - |
| 6 | 29 | Wizard (215) | 200 | -290.0, -211.0, -72.3 | 30 | sentry | - | - |
| 7 | 32 | Grunt (184) | 50 | 5.1, -433.0, 341.8 | 0 | sentry | - | - |
| 7 | 33 | Grunt (183) | 50 | -48.1, -433.0, 282.9 | 0 | sentry | - | - |
| 7 | 34 | Grunt (185) | 50 | -15.1, -433.0, 253.1 | 0 | sentry | - | - |
| 7 | 35 | Grunt (186) | 50 | 36.0, -433.0, 313.0 | 0 | sentry | - | - |
| 7 | 36 | Archer (195) | 40 | -12.0, -433.0, 342.3 | 200 | sentry | - | - |
| 7 | 37 | Archer (193) | 40 | -40.3, -433.0, 328.6 | 0 | sentry | - | - |
| 7 | 38 | Archer (194) | 40 | 4.5, -433.0, 252.8 | 0 | sentry | - | - |
| 7 | 39 | Archer (190) | 40 | 38.9, -433.0, 282.4 | 0 | sentry | - | - |
| 7 | 40 | Wizard (215) | 200 | -39.3, -433.0, 267.7 | 0 | sentry | - | - |
| 7 | 43 | Wizard (211) | 200 | -48.5, -433.0, 313.1 | 0 | sentry | - | - |
| 7 | 48 | Wizard (216) | 200 | 26.4, -433.0, 327.3 | 0 | sentry | - | - |
| 7 | 49 | Wizard (213) | 200 | 29.3, -433.0, 267.2 | 0 | sentry | - | - |
| 2 | 10, 11, 12, 13 | Grunt (183) | 50 | none | - | reserved | - | - |
| 6 | 30, 31 | Archer (193) | 40 | none | - | reserved | - | - |
| 7 | 41, 42 | Archer (193) | 40 | none | - | reserved | - | - |
| 7 | 44, 45, 46, 47 | Grunt (183) | 50 | none | - | reserved | - | - |

#### Pack 1392, Sewer Shrine, corridor

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Grunt (184) | 50 | -34.5, -18.2, -222.4 | 9 | hide 15 | - | - |
| pack | 1 | Grunt (184) | 50 | -70.1, -18.2, -228.1 | 69 | hide 20 | - | - |
| pack | 2 | Grunt (183) | 50 | -99.6, -11.6, -301.3 | 340 | hide 20 | - | - |
| pack | 3 | Grunt (183) | 50 | -120.8, -12.0, -284.7 | 10 | hide 20 | - | - |
| pack | 4 | Grunt (184) | 50 | -35.8, -2.9, -317.9 | 313 | hide 20 | - | - |
| pack | 5 | Grunt (185) | 50 | 107.6, -17.9, -296.6 | 313 | hide 20 | 10 | - |
| pack | 6 | Grunt (188) | 50 | 113.6, -17.9, -259.7 | 246 | hide 20 | 10 | - |
| pack | 7 | Grunt (186) | 50 | 53.6, -17.9, -259.7 | 170 | hide 20 | - | - |
| pack | 8 | Grunt (187) | 50 | 91.2, 5.4, -235.1 | 55 | hide 20 | 15 | - |
| pack | 9 | Grunt (188) | 50 | 44.1, 5.4, -208.0 | 93 | hide 20 | - | - |
| pack | 10 | Grunt (183) | 50 | 88.9, 5.4, -200.4 | 218 | hide 20 | 15 | - |
| pack | 11 | Grunt (187) | 50 | -86.0, -18.5, -422.0 | 6 | hide 3 | - | - |
| pack | 12 | Grunt (188) | 50 | -40.6, -18.5, -422.0 | 6 | hide 3 | - | - |
| pack | 13 | Grunt (183) | 50 | -40.6, -16.6, -320.1 | 183 | hide 3 | - | - |
| pack | 14 | Grunt (184) | 50 | -66.5, -18.5, -319.9 | 183 | hide 3 | - | - |
| pack | 15 | Grunt (186) | 50 | -103.2, -18.5, -393.1 | 87 | hide 3 | - | - |

#### Pack 1393, Sewer Shrine, guard rooms

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Warrior (207) | 100 | -135.2, 10.6, -646.3 | 270 | patrol 0 | - | - |
| pack | 1 | Brute (172) | 300 | -59.7, 9.1, -795.5 | 0 | patrol 2 | - | - |
| pack | 2 | Brute (172) | 300 | -224.3, 9.8, -910.4 | 0 | patrol 4 | - | - |
| pack | 3 | Brute (172) | 300 | -239.8, 8.5, -910.4 | 0 | patrol 5 | - | - |
| pack | 4 | Warrior (207) | 100 | 26.4, 10.1, -999.2 | 0 | patrol 8 | - | - |
| pack | 5 | Warrior (207) | 100 | 22.7, 9.0, -1024.3 | 0 | patrol 9 | - | - |
| pack | 6 | Warrior (207) | 100 | -33.1, 10.0, -978.2 | 0 | patrol 10 | - | - |
| pack | 7 | Warrior (207) | 100 | -33.1, 8.9, -1054.9 | 0 | patrol 13 | - | - |

#### Pack 1397, Treasury

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Archer (195) | 40 | 328.1, 3.0, 0.0 | 180 | sentry | - | - |
| pack | 1 | Archer (195) | 40 | 334.1, 1.1, -7.9 | 190 | sentry | - | - |
| pack | 2 | Archer (195) | 40 | 334.8, 1.1, 7.8 | 181 | sentry | - | - |
| pack | 3 | Archer (195) | 40 | 468.2, -9.0, 28.6 | 90 | sentry | - | - |
| pack | 4 | Archer (195) | 40 | 467.7, -9.0, -34.2 | 90 | sentry | - | - |
| pack | 5 | Archer (195) | 40 | 401.5, -48.7, -164.2 | 345 | sentry | - | - |
| pack | 6 | Archer (195) | 40 | 363.8, -48.9, -226.6 | 92 | sentry | - | - |
| pack | 7 | Archer (195) | 40 | 386.6, -40.9, -274.2 | 181 | sentry | - | - |

#### Pack 1398, Park Shrine

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Drackonack (144) | 55 | 98.5, -7.0, 640.0 | 225 | patrol 1 | - | - |
| 0 | 1 | Giant Drackonack (145) | 300 | 20.8, 3.7, 618.0 | 225 | patrol 2 | - | - |
| 0 | 2 | Giant Drackonack (145) | 300 | -8.3, -11.0, 658.1 | 225 | patrol 3 | - | - |
| 0 | 3 | Drackonack (144) | 55 | -97.4, -7.0, 617.5 | 140 | patrol 4 | - | - |
| 0 | 4 | Giant Drackonack (145) | 300 | -97.4, -7.0, 685.7 | 140 | patrol 5 | - | - |
| 3 | 13 | Warrior (209) | 100 | -0.1, 20.0, 744.5 | 0 | wander 32 | - | - |
| 3 | 14 | Warrior (209) | 100 | 9.7, 20.0, 777.8 | 0 | wander 32 | - | - |
| 3 | 15 | Warrior (209) | 100 | -9.7, 20.0, 779.1 | 0 | wander 32 | - | - |
| 4 | 16 | Evil Harris (150) | 75 | 30.4, 9.6, 1076.7 | 236 | wander 0 | - | - |
| 4 | 17 | Evil Harris (150) | 75 | 30.4, 9.6, 1051.7 | 236 | wander 0 | - | - |
| 4 | 18 | Evil Harris (150) | 75 | 30.4, 9.6, 1024.3 | 236 | wander 0 | - | - |
| 4 | 19 | Evil Harris (150) | 75 | -30.6, 9.6, 1051.7 | 140 | wander 0 | - | - |
| 4 | 20 | Evil Harris (150) | 75 | -30.6, 9.6, 1076.7 | 140 | wander 0 | - | - |
| 4 | 21 | Evil Harris (150) | 75 | -30.6, 9.6, 1024.3 | 140 | wander 0 | - | - |
| 5 | 23 | Evil Harris (150) | 75 | 0.4, 9.6, 1043.5 | 181 | idle | - | - |

#### Pack 1414, Library

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Artillery (167) | 300 | -69.6, 0.0, 2.5 | 173 | wander 50 | - | - |
| 0 | 1 | Artillery (162) | 300 | 78.7, 0.0, 0.2 | 276 | wander 50 | - | - |
| 0 | 2 | Warrior (204) | 100 | 93.4, 0.3, -9.3 | 269 | sentry | - | - |
| 0 | 3 | Warrior (204) | 100 | -122.5, 4.6, -0.6 | 77 | sentry | - | - |
| 0 | 4 | Archer (195) | 40 | 28.2, 0.3, -16.7 | 2 | wander 100 | - | - |
| 0 | 5 | Archer (195) | 40 | -24.7, 0.3, -16.2 | 2 | wander 100 | - | - |

#### Pack 1432, final arena

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 5 | Grunt (188) | 50 | 24.3, 286.9, -325.5 | 0 | hide 200 | - | - |
| pack | 6 | Grunt (183) | 50 | 24.3, 286.9, -328.4 | 0 | hide 200 | - | - |
| pack | 7 | Grunt (187) | 50 | 24.3, 286.9, -323.0 | 0 | hide 200 | - | - |
| pack | 1, 2, 3, 4 | Warrior (204) | 100 | none | - | reserved | - | - |

**When they appear and go, in short**

| Where | Appears | Goes for good |
| --- | --- | --- |
| 1350, 1353, 1358, 1363 set 0 | after the load, while the flag is off; then by H1 rule 2 | killed; or when the flag is on at the next load. See part C, "C11. Hostile and friendly: the common rule", for when kills are forgotten |
| 1371 sets 0 to 4 | the arena round that names the set | when the round ends and the set is unloaded |
| 1371 sets 6 to 8 | wake waves, one after another | the six placed ones dead, then the next wave replaces the set (a called Grunt goes with it, alive or not) |
| 1381, 1392, 1393 | with the pack | killed. In 1393 a killed guard comes back with the reset of his room (part F, F6.3) |
| 1382 sets 1 to 6 | the room's trigger | another room's trigger empties the set |
| 1382 set 7 | two for each pedestal lit | all six lit: every one is removed at once |
| 1382 set 0 | never (nothing loads it) | - |
| 1397 | with the pack; 0 to 2 also by wrong buttons, 5 to 7 again by the blocks | part E, E8 and E10.6 |
| 1398 | by stage of the shrine | part D |
| 1414 set 0 | after the load while 102 is off | killed |
| 1432 | Grunts 5 to 7 only by the script: all three when Roberta takes over after the third stun, then one turn every 480 ticks while she is selected; Warriors 1 to 4 by the boss | part B |

### H3. From asleep to fighting

All minions (Grunt, Archer, Brute, Warrior, Wizard, Magician, Artillery) are **hidden kinds**. While such an enemy is in its start state it is **not drawn, cannot be hit, cannot be aimed at**, and the hero walks through it. It is there all the same and watches. Only the Tattered Cloak, or the script order "visible", shows it. An empty street is right; a builder who sees nobody has not yet found a fault.

**The first moment.** A hidden kind that starts as wander, patrol or sentry plays its **vanishing** animation first, every time it is taken up; for that time it is drawn and can be hit. Ticks: Artillery 37, Magician 65, Grunt and Archer 69, Warrior 77, Wizard 89, Brute 93. One that starts as "hide" is hidden from the first tick.

**One minion of Act 4 fights without having noticed anybody: Wizard 19 of the temple's fourth room (1382).** Vanishing is not hiding, so his spell on others (H7.5) already works in that time, and the other three of the room, who vanish at the same moment, are open to it. On his first tick or a few ticks later he begins the spell on one of them; Grunt 20 at least stands in clear sight. He stays in sight, and 171 ticks after the beginning, when the clip is through, he is **in the fight**, wherever the hero is. His first homing shot can be chosen 2 ticks later if the hero is within 100 and before him. The other three hide and notice for themselves as usual. High for the rule and the places, Medium for the tick; not seen in a running game. The same rule lets any helping Wizard or Magician whose spell is ready go straight back into the fight, and give the alarm again, when one it may choose is still fighting in reach and in clear sight while it vanishes.

Evil Harris, the Drackonacks, the arena fighters, Tentacles and Slorgs are **shown kinds**: drawn and hittable from the start.

**Path A, start "hide":**

1. Every tick: is the flat distance (x and z only) to the hero **strictly below** wake distance x gait factor? If yes, go on. No roll, no view cone, no wall test.
2. Next tick: the coming-out animation is asked for. The enemy stays hidden and cannot be hit until it ends.
3. At its end the enemy is in the fight state and is drawn. Two ticks later it can choose its first attack.

| Kind | Coming out by distance (ticks) | Coming out by alarm (ticks) |
| --- | --- | --- |
| Grunt, Archer | 65 | 0, fights at once |
| Magician | 89 | 0 |
| Wizard | 116 | row 211: 136; the other rows 0 |
| Brute, Warrior | 77 | 77 |
| Artillery | 93 | 93 |
| Drackonack, Giant | 85 | 85 |

**Path B, start "wander", "patrol", "sentry":**

1. The notice test of H4 runs. It can pass on one tick of each cycle only (Grunt, Archer, Brute, Magician, Artillery every 62 ticks, Wizard 52, Warrior, Harris and Drackonack 32).
2. A pass must be followed at once by a second pass with fresh rolls. If both pass, a hidden kind plays its **appearing** animation: Grunt and Archer 65 ticks, Brute and Warrior 77, Magician 89, Artillery 93, Wizard 136. It is drawn and can be hit from the first tick of that animation; a hit then does double damage and starts the fight at once.
3. If the second fails, it looks around, then gives up, and returns to its start state. It may pass again meanwhile. While it looks around it stays hidden, but the return plays the vanishing animation: the enemy **flashes up for 37 to 93 ticks** (list above), can be hit in that time, and is hidden again. This false start is normal; do not repair it.
4. A shown kind looks toward the hero first and plays an alert; then it fights.

**Path C, alarm.** Every time a member of an alarm group enters the fight state it posts an alarm. Every other member **that is in play** (H1 rule 2: taken up, so among the nearest 6 and within 280) hears it 0 to 46 ticks later; the distance to the one who posted does not matter. A post stays for 100 ticks: a member taken up within that time hears it on its first tick, one taken up later never does. A hiding member comes out (table above). A wandering, patrolling or sentry member of a hidden kind only becomes alert: it must still pass the notice test itself, or it goes back. That is so for Magician 4 of the Arena District (group 5) and for the sentries of the Park's groups 2 and 3.

**Who depends on it.** 27 of the 67 placed enemies of the four districts have wake distance 0. They are members of these groups, and only the named one can wake them:

| Pack | Group | Wake distance 0 | Who gives the alarm |
| --- | --- | --- | --- |
| 1350 | 7 | Brutes 8, 9 | Magician 10 |
| 1350 | 9 | Brutes 14, 15 | Magician 16 |
| 1353 | 1 | Brutes 1, 2, 4, 5 | Artillery 3 or 6 |
| 1353 | 3 | Warriors 7, 8 | Artillery 9 |
| 1353 | 4 | Warrior 10, Artillery 11 | Artillery 12 |
| 1353 | 5 | Brutes 13, 14 | Artillery 15 |
| 1358 | 1 | Brutes 1, 2 | Wizard 3 |
| 1358 | 2 | Archers 4, 5 | Wizard 6 |
| 1358 | 3 | Archers 7, 8 | Wizard 9 |
| 1358 | 4 | Archer 11 | Magician 10 |
| 1363 | 3 | Brutes 15, 16 | Archer 14 (a sentry, by H4) |
| 1363 | 4 | Archers 22, 23 | Wizard 17 |
| 1363 | 7 | Archers 35, 36 | Brute 34 |

If the one who gives the alarm is killed and his group is not in play then, or has gone back into hiding, the others never come out until the kills are forgotten. That is the original's rule, not a fault.

**Path D, script.** "Make hostile" gives the enemy back from any hold. It does nothing when the enemy is not in play or is dead. What follows depends on whether "visible" was ordered **before** it:

- A shown kind, or a hidden kind made visible first: it takes the hero's place as last seen, plays its alert, then fights. No roll.
- A hidden kind not yet visible: it only becomes alert, as after an alarm. It must pass the notice test itself, or it goes back to its start state. "Visible" ordered after "make hostile" shows it but does not change this. The Library does it in that order (H8).

**Path E, summoned.** A summoned Grunt appears where the ball ends its flight (on the ground, or on the wall that stops it), plays its appearing animation for 65 ticks and fights. In these 65 ticks it is seen and can be hit, for double damage; the hit starts its fight at once.

**Path F, talking.** See "Warriors who talk" in H7.4: the one way in which a guard is seen standing about before a fight, apart from the two Artillery that the script of the Library shows (H8, 1414).

### H4. The notice test, exactly

On the one tick of the cycle:

1. **Group gate.** A hidden kind with an alarm group does not notice while another hidden kind of a *different* group is fighting or searching. Members without a group neither block nor are blocked. The gate does **not** apply to hiding enemies: these come out by distance or alarm whatever the others do. In Act 4 the gate therefore matters only for the wandering or sentry members of a group: 1350 entity 4 and 1363 entities 11 to 14. The gate asks no distance, but it looks only at enemies in play with an entity id below the number of character places loaded (SPEC-0038, Behavior 47, item 8): below 15 in 1350, below 19 in 1363. So in all of Act 4 it comes to this:

   | Who does not notice | While one of these fights or searches | Homes apart |
   | --- | --- | --- |
   | 1350: Magician 4 (group 5) | group 6: 5, 6, 7 | 134 to 152 |
   | | group 8: 11, 12, 13; group 7: 8, 9, 10; Brute 14 of group 9 | 205 and more |
   | 1363: Archer 11, Brutes 12, 13 (group 2) | group 1: Wizard 4, Archers 9, 10 | 145 to 163 |
   | | Archer 14 (group 3) and those he has roused, Wizard 17 (group 4) | far more |
   | 1363: Archer 14 (group 3) | Wizard 17 (group 4) | 253 |
   | | groups 1 and 2 | far more |

   Group 10 of 1350 and groups 5, 6 and 7 of 1363 hold nobody back, although group 7 stands nearest to the sentries 11 to 13: their ids are too high. No two groups of Act 4 stand so close that the player meets the gate often. Everywhere else it never works: the Money District, the Bazaar District and the corridor of the Sewer Shrine (1392) have only hiding groups, the one grouped enemy of the Secret Sewers (1369) is a Slorg, which is no hidden kind, and **the Coliseum's sets, waves and rounds alike, have no alarm group at all**, like Heroes' Rest, the guard rooms (1393), the Treasury, the Library, the Park Shrine and the last fight. For Act 3, where it matters more, see SPEC-0071, part G, G5.1.
2. **Attention roll:** 1 to 100, at most the kind's attention.
3. **Range.** Near and far edge of the kind, both times the gait factor: 0.7 standing, 0.75 slow walk, 1.5 walk, 1.75 run, 1.0 otherwise (the full list: SPEC-0038, Behavior 18).
4. **Wall between?** Then a kind that does not see through walls uses other factors, 0 for a hero who stands still. With the Tattered Cloak on, never.
5. Nearer than the near edge: noticed, whatever way it faces. Farther than the far edge: never.
6. Between: the chance falls (or rises) in a straight line from the near to the far figure; half outside the view cone; half with the Cloak. A roll of 1 to 100 must be strictly below it. The line runs over the kind's **own** edges, without the gait factor: chance = near + (far - near) x (d - N) / (F - N), with N and F the edges of the table divided by 0.7. Only the limits of steps 5 and 6 move with the gait. Example: Brute, N 5, F 20, hero standing at 13: 90 - 80 x 8 / 15 = 47.

| Kind | Attention | Near to far (hero standing) | Chance near, far | Half view angle | Through walls |
| --- | --- | --- | --- | --- | --- |
| Grunt | 90 | 0 to 14 | 98, 50 | 60 | no |
| Archer (row 190) | 90 | 3.5 to 56 | 98, 50 | 60 | yes |
| Archer (191 to 195) | 90 | 7 to 70 | 98, 50 | 60 | yes |
| Brute | 80 | 3.5 to 14 | 90, 10 | 22.5 | no |
| Warrior | 80 | 7 to 21 | 90, 30 | 22.5 | no |
| Wizard | 100 | 7 to 14 | 50, 100 (row 212: 50, 90) | 22.5 | no |
| Magician | 90 | 2.45 to 35 | 70, 50 | 45 | yes |
| Artillery | 75 | 2.45 to 140 | 80, 30 | 22.5 | no |
| Evil Harris | 100 | 0.7 to 21 | 75, 5 | 22.5 | no |
| Drackonack, Giant | 75 | 2.1 to 35 | 65, 10 | 22.5 | no |

A hero who stands still 15 units from a sentry Brute is never seen. That is right.

### H5. In the fight

**Order of one tick:** recovery countdown; missile defence; swing defence; have I lost sight; choose an attack; counter; move or attack; route test. The choice runs only when the hero can be attacked (not dead, flinching, held, thrown or in a scene, and not Roberta in her leap or its landing); while he cannot, the cooldowns stand still too. A stunned, blocking, jumping or swinging hero can be attacked. Besides this the enemy must be in its way of moving (not waiting in line, not searching, not defending or hurt), the recovery countdown must be below 1 and no attack may run. The counter out of a flinch is a rule of its own and asks neither for the hero's state nor for the recovery countdown (shared rules, 1, row 6). The slots are tried from the highest number down; the first that passes wins. A slot passes when its cooldown is out, the distance lies strictly inside its band, the enemy faces the hero closely enough, the roll passes, and for a melee slot from 10 units on a route exists.

**Four ways to keep distance**

| Way | Kinds | What it does |
| --- | --- | --- |
| rush | Grunt, Brute, Giant Drackonack | comes in to its band, stops, backs off when too near |
| strafe | Warrior, Drackonack, Evil Harris | keeps a ring, circles left or right for 60 to 180 ticks; the distance is kept only roughly (see "Turning while walking") |
| hold distance | Archer, Wizard, Magician, Artillery | shoots from afar, backs away, runs when the hero is close |
| stay | Tentacle | does not travel |

The speeds that Grunt, Archer, Wizard and Magician have from their row act from the tick on which they are asked for and end at once; walkers begin and stop one tick late (shared rules, 1, row 12).

**One attacker at a time.** Rush and strafe kinds share a budget. With the hero's starting gear only the first one attacks; the others walk to a stand-off point near him and wait (SPEC-0038, Behavior 45). Better gear lets more in: the budget is 3 x (steps of the weapon above the first + steps of the armour above the first). In order of distance, an enemy may attack while the weights of those **before** it add up to no more than the budget; the first always may. Weights: Grunt, Archer, Artillery, Drackonack 8; Brute, Warrior, Wizard, Magician, Giant Drackonack 12; Evil Harris 5. So the second one joins from budget 9 on when the first weighs 8 (the budget goes in steps of 3), and from 12 on when it weighs 12. **With the gear a player has in Act 4 the budget is about 18 to 39** (High for the sum, Medium for the gear): then three to five enemies of weight 8, or two to four of weight 12, may attack together. Part M, M11, has the figures for the arena rounds. Enemies that stand around in a wave of the Coliseum are not broken if one of them attacks. Kinds that hold distance never wait and shoot at the same time as everybody, but they stand in the order too, and their weight counts against the others.

**Turning while walking.** Each tick the facing takes over a share of the wanted direction, and the body steps where it faces, so a turn is an arc. The share depends on the walk mesh:

| Enemy and its goal | Share | A turn of 90 degrees, left after ticks 1 to 4 |
| --- | --- | --- |
| in the same triangle of the mesh | 0.3, once | 67, 48, 34, 24 |
| in two different triangles | 0.1, twice in the tick, together 0.19 | 77, 66, 55, 45 |
| on the tick on which either changes its triangle | 0.1, once | - |
| enemy off the mesh, or without one | 0.1, once | - |
| goal outside the mesh, for instance a point to back off to | 0.1, once, toward the edge its way to the nearest triangle crosses next; in that triangle itself 0.3, toward its middle | 84, 77, 71, 66 |

With a goal in another triangle the enemy walks toward the point where its way crosses the next edge. Beyond a few units this is the usual case, so a rewrite that uses 0.3 everywhere makes all enemies too nimble. Circling enemies turn by 0.1 while more than 26 degrees off, once or twice in the tick by the same rule, and at once below that. Backing off, an enemy faces away from the point it steers for; circling, it faces square across its way. Both look at the hero in open mesh and beside him near a corner of a triangle, where the edge point is held off the other sides by the radius + 0.25; a circle then drifts outward. Standing and striking have shares of their own: see "Shared rules to test first when all enemies feel wrong", 2.

**Walk mesh.** Movement needs a route on the pack's walk mesh. There are two kinds of mesh: ground meshes for walkers (Brute, Warrior, Artillery, Harris, Drackonacks, arena casts) and flying meshes for flyers (Grunt, Archer, Wizard, Magician). At the start of its life an enemy takes the first mesh **of its own kind** in the pack's list that lies over or under its place, seen from above, and keeps it. Height is not asked. A route exists when the hero stands, seen from above, on a triangle of that same mesh. After 181 ticks in a row of approaching or holding without a route and without an attack, dodge or hurt, while its last walk point is 15 or more from the hero, an enemy gives up and goes home. This holds for shooters too.

**Which mesh, where several lie over each other.** The drawn heights of the meshes are of no use for this: many are flat plates at one height for a whole pack. Only the order in the list counts, and only three enemies of Act 4 have a choice: Brute 24 and Archers 25 and 26 of the Park District stand over a large mesh and a small high one of their kind, and take the large one, which comes first.

**Enemies with no mesh.** The packs 1350 and 1358 have ground meshes only, and the six rooms of 1382 too. Every flyer there has **no** mesh for its whole life (36 placed enemies and the Grunts they call):

| Pack | Entities with no mesh |
| --- | --- |
| 1350 | 4, 7, 10, 12, 13, 16, 17, 22, and the called Grunts 18 to 21 |
| 1358 | 3 to 12 and 14 |
| 1382, sets 1 to 6 | 2, 3, 4, 7, 8, 9, 14, 15, 16, 19, 20, 21, 23, 24, 26, 28, 29, and the called Grunts 10 to 13 |
| 1414 | Warrior 3: a walker, and no ground mesh lies at (-122.5, 4.6, -0.6) |

**No script of Act 4 gives them a mesh later.** Some packs of the other acts do: their script asks on every tick for a mesh for each enemy without one and hands it over as soon as he is above or below one (SPEC-0071, part G, G5.3). Do not carry that over to Act 4.

They live by other rules (High for the rules; not seen in the running game):

- **A walking step without a mesh always goes the same way:** toward negative x and negative z at 45 degrees, wherever the goal is. Neither walls nor mesh borders stop a flyer.
- **Shooters without a mesh (Archer, Wizard, Magician) stand still in the fight.** They turn to the hero and shoot, but neither come nearer nor back away, not even when he stands beside them.
- **Most of them give up quickly, but not all.** They never have a route, so 181 ticks without an attack, dodge or hurt end the fight: they vanish and hide. How long they last depends on the row and on the hero's distance. The table is worked out from the rules and the monster rows, for a hero who stands still in plain sight; helping spells, dodges and hurts make it longer (Medium for the counts):

| Kind and row | Hero within its shot band | Hero outside the band |
| --- | --- | --- |
| Archer, all rows | stays and shoots on, about 18 arrows in a minute | nearer than 10 or beyond 100: gone after 3 s |
| Magician 202 | stays and shoots on (its second bolt is ready within 180 ticks) | nearer than 10 or beyond 60: gone after 3 s |
| Magicians 198, 199 | one bolt, then gone about 6 s after the start | as 202 |
| Wizard 211 | one lob and one summon, then gone after about 8 s | as 202 |
| Wizard 215 | one lob, then gone after about 6 s | as 202 |
| Wizard 214 | one bolt, then gone after about 6 s | beyond 100: gone after 3 s; it has no lower limit |
| Wizard 212 | its two spells fill each other's pauses: three to five shots, gone after 14 to 23 s | as 214 |
| Wizards 213, 216 | gone after one to three shots | as 214 |

- They come out again by their start rule: wake distance, alarm or the notice test.
- One exception to the giving up: after such an enemy has once lost the hero from sight, the place where it last saw him is its last walk point. While he stays within 15 of that place the 181 ticks do not run.
- **Grunts without a mesh fly off.** Their fight begins with the approach, and the approach is a walking step: 14 per second toward negative x and z. They strike only when the hero is within 10 and in front of them: at the very start, or when he happens to lie on their way. They do not give up by the 181 ticks, because their walk point is the hero himself.
- **Warrior 3 of the Library** does the same on foot at 12.5 per second as soon as he fights. He never walks to the hero.
- When the hero goes out of sight, all of these drift that way for up to 2 seconds before they give up, and once away from home their walk home is a drift as well, hidden and without end. A drifting sentry comes back to his post only when he is let go beyond 280 while on sentry duty. Magician 4 of the Arena District should patrol; from the start he drifts at about 1 per second instead.

A rewrite that gives these flyers the ground mesh makes them stronger than in the original: they keep distance, chase and never give up. If that is wanted, make it a choice, not an accident.

**Walls and gates.** A wall between enemy and hero makes it run to the last place it saw him, search for 120 ticks, then go home. There is no give-up by distance alone. A shut gate counts as a wall when its collision is on. Edges: a ground kind stops at the border of its mesh and slides along; it never jumps down. Grunt, Archer, Wizard and Magician follow the same rules on their flying mesh, if they have one.

**Going home.** A hidden kind always passes through the vanishing animation (seen, can be hit), then takes up its start state where it stands, hidden again. A shown kind has no such animation and simply takes up its start state. From then on:

- "hide" and "sentry" walk back to their place at their slow walk (units per second: Brute 1.9, Artillery 2.3, Wizard 4.3, Warrior 6.0, Magician 7.8, Grunt 14.7, Archer 16.7). "Wander" walks to its next point round its home, "patrol" goes on to the point of the path it was making for.
- It is awake on the way. A "hide" enemy tests its wake distance on every tick **from where it is, not from its home**; the others test as in H4. So a hero who stays near sees the enemy vanish and come out again soon after.
- It starts the next fight with all waits at 0, but keeps the health it has. Only being let go beyond 280 heals it (H1).

**The hero dies or wins.** An enemy whose own body blow leaves the hero at 0 health (a shot does not count) leaves the fight on that tick. It plays its victory pose, goes home as above, and with the partner near comes out again at once, from the place where it stands. In the pose it is seen and can be hit for double damage.

| Kind | Pose | Then |
| --- | --- | --- |
| Brute, Warrior, Grunt | 230, 116, 144 ticks | part L, L5 |
| Artillery (only its charge can do it) | 176 | vanishing 37; a "hide" one comes out again in 93 |
| Drackonack, Giant Drackonack | 116 | patrol or hide, no vanishing |
| Tentacle | 116 | its hiding rules |
| Giant Slorg | 224 | its start state |
| Evil Harris | none | wanders on from the next tick |
| Archer, Wizard, Magician | never | their shots do not count: they fight on |

Nobody attacks a hero who is dead or held. High for the rule and the lengths; not seen in a running game.

**Live ticks: when does a swing touch?** The game asks each tick whether the hit mark is set in **any** of the enemy's four animation records: main, second main, sub-part and face. It does not ask the main one only. This is the same question that decides the hero's own hits. In Act 4:

- Grunt, Archer, Brute, Warrior, Artillery, Drackonack, Bandit, Thug, Spearman, Slorg and Tentacle have a main record only. Nothing changes.
- Wizard, Magician, Evil Harris, Dark Ixi Archer and the Skeletons have a sub-part and a face as well; Rogue, Thief and Werelupes have a face.
- It changes the Minion Wizards (H7.5) and lengthens one Skeleton Fighter swing (H7.10). For all others the result equals the main record.

**One shot for each separate window.** A shooting attack lets one shot go when the shot mark appears, and is armed again only on a tick on which the mark is off in **all** records. If any record keeps the mark on, there is one shot, however many marks the main record shows.

### H6. Hits, statuses, death, coming back

**Hits.** A hit on an enemy that does not fight yet does double damage and starts the fight. A hit in the fight starts the hurt animation and breaks a running attack (not for a stunned enemy, and not for Roberta's rapid shots). Dodging enemies cannot be hit. Defence against a swing is rolled once per swing, only when the hero is within 8 units and faces the enemy. **Tor's linked blows are one swing: a whole chain gets one roll**, normally on the first tick of its first blow and therefore with the chance for *normal*. The figures for quick swings in H7 count mainly against Roberta's swat; the held power blow is never defended (shared rules, 5, has the class of every blow). It is never rolled in the enemy's flinch, in its blow, in the clip after a hit, in the stopped clip or in any part of a charge; in the walk-up, wind-up and recovery of an attack it is. Defence against a shot is rolled on every tick on which the shot is on course, also in the middle of a blow, which it breaks off; not in the flinch and not in the recovery of an attack. Neither is rolled while the pause after the last defence runs.

**A block, tick by tick** (Brute, Warrior, Wizard 214). As long as the swing lasts, the blocking enemy turns to the hero on every tick (Brute by a share of 0.2, Warrior at once, Wizard by 0.775). A blow that comes from behind, that is, with Tor looking the same way as the enemy to within 22.5 degrees (Wizard 214: about 7.5), does nothing at all: no damage, no spark, no sound. From every other side it is stopped, Tor staggers for 36 ticks and is thrown 4.5 back, and his chain is over; the block ends on the next tick. Walking round a blocking enemy is therefore no answer; the power blow is.

**Elements.** Each minion variant has an element T, 1 to 6. Attack element and defence follow SPEC-0036; which statuses it can take and for how long: SPEC-0029, Behavior 27.

| T | Status its hits may put on the hero |
| --- | --- |
| 1 | fire |
| 2 | poison |
| 3 | confusion |
| 4 | stun |
| 5 | slow |
| 6 | curse |

This holds for Grunt, Archer, Artillery and the Brute's club (chance 50); the Wizard's and Magician's own statuses are on their pages.

**Death.** Health at 0: death animation, drop, kill mark. The body goes after:

| Kind | Body gone after death (ticks, about) |
| --- | --- |
| Grunt, Archer | 37 |
| Warrior | 104 |
| Brute | 237 |
| Wizard | 313 |
| Magician | 58 to 101 |
| Artillery | 735 |
| Drackonack, Giant | 85 and then 300 or 420 |
| Evil Harris | 48 |

A script's dead test is true from the tick of death, not when the body is gone.

**Coming back.** A killed enemy never returns by itself, except the Skeleton Fighter and Skeleton Archer of the Coliseum: they lie, and rise again by themselves (Fighter after 200 to 300 seconds, Archer after 60 to 300) or sooner when a Skeleton Wizard raises them (SPEC-0038, Behavior 47). The kill mark is set as soon as they lie and **stays set when they rise**; for the script they are dead from the first time they went down. A script's activation brings it back whatever its mark says: Treasury archers, corridor guards, Heroes' Rest. A summoned Grunt's record can be used again by the summoner after its death. When kills are saved and when they are forgotten: part C, "C11. Hostile and friendly: the common rule".

### H7. The kinds

**"Over"** in this section is the tick on which the last clip of the attack is through. The attack itself ends one tick later; parts L and M call that tick "free". A dive over at 49 is free at 50.

#### H7.1 Minion Grunt (rows 183 to 188)

SPEC-0064 "Minion Grunt". 50 hit points, radius 2, height 2, flies.

- **Move:** rush. Holds between 8 and 15; approaches at 14 per second, backs off at 25. It hovers above the hero by 0.2 x distance, at most 10, and at least 2 above ground.
- **Slot 1, claw:** band 0 to 15, facing within 15 degrees, chance 50; flies in to 5, strikes. Live ticks s + 16 to 27, animation over at s + 35. 25 damage. Can be blocked. In claw and dive he looks at the hero anew on every tick, from the first tick of the clip to its end.
- **Slot 2, dive:** band 1 to 20, chance 40. Live s + 32 to 43, over at 49. 50 damage. **Cannot be blocked:** against a raised shield the hero shows his block but takes the full damage, and the Grunt plays on as after any hit.
- Cooldowns: row 183 slot 1 180 to 300 and slot 2 180 to 360 ticks; the others 120 to 240. Recovery 15 to 60.
- **Status:** chance 50 for each hit, by row (H6).
- **Defence:** dodges quick swings 49 of 100, normal 9, heavy never; shots 9. Hurt 37 ticks.
- **In Act 4:** 16 in the Sewer corridor, 10 in Heroes' Rest and its last fight, 2 in the first wake wave, 3 with the boss, and the summons of the fire Wizards.

#### H7.2 Minion Archer (rows 190 to 195)

SPEC-0064 "Minion Archer". 40 hit points, radius 2, height 3.5, flies.

- **Move:** holds distance 15 to 60. Below 15 it backs off at 27 per second until it is 24 to 51 away (drawn anew for each attack); beyond 60 it comes in at 16 to the same distance. It hovers above the hero's feet by 0.2 x distance, so 3 to 12, and at least 2 above ground. It turns slowly but aims fully when it shoots.
- **Slot 3, arrow:** band 10 to 100, chance 75, needs only that the hero is in front. **One arrow**, although the table says two: its two marks touch, so they are one window. It leaves at s + 56 on rows 190 and 191, s + 44 on 192 to 195. 10 damage and the row's status always. Speed 2.0 per tick, range 70 from the launch. Cooldown 60 to 180. Free again at s + 78 (rows 190, 191) or s + 60, then a rest of 15 to 30. It aims at the point 2.5 above the hero's feet where he is on that tick, with no lead, so a hero who runs across is missed. **When the Archer is outside the picture, it aims 5.0 to one side:** an arrow from behind the camera nearly always misses a hero who stands still.
- **Slot 2, pose:** band 15 to 100, chance 5, wait 180 to 600: from farther than 25 it first flies in to 25, then poses for 145 ticks without a hit. While the arrow waits it is tried on every tick, so nearly every second attack is a pose. Keep it; it gives the pauses: about 270 ticks from arrow to arrow with a pose between, 140 to 260 without. **It needs a route.** The Archers without a mesh (1350, 1358, the rooms of 1382) therefore never pose and shoot about a third more often.
- It never waits in line. Inside 10 units it has no attack.
- **Defence:** as the Grunt. Hurt 37 ticks.
- An arrow of 2.0 can be stopped by a wall *behind* the archer: H7.11.

#### H7.3 Minion Brute (rows 169 to 174)

SPEC-0064 "Minion Brute". 300 hit points, radius 4, height 7, on the ground.

- **Move:** rush. Holds between 9 and 17; approaches at 13.5 per second, backs off at 6.
- Slots, tried 3, 2, 1, 0:

| Slot | Band | Chance | Live ticks | Over | Effect |
| --- | --- | --- | --- | --- | --- |
| 3 roar | 0 to 20 | 10 | none | about 148 | nothing. No cooldown |
| 2 slam | 5 to 30 | 20 | s + 96 to 108, one blow | 108, then recovery animation 120 | 100 damage, knock-back 14 (rows 173 and 174: 7), cannot be blocked (full damage through the shield, and the Brute goes on as after any hit); reaches a hero on the same level up to about 12 away, before or behind the Brute |
| 1 grab | 10 to 20 | 25 | one test only, at s + 1: seizes a hero closer than 12 and within 60 degrees of its front | throws 92 ticks into the hold (s + 93), over at 137; after a miss 79 | thrown away (speed 17; SPEC-0029, Behavior 23); **no damage**. Cooldown 600 to 900 |
| 0 club | 4 to 20 | 25 | s + 40 to 50 | 78 | 25 damage, knock-back 6, can be blocked |

- Recovery 15 to 60 on row 169, 15 to 120 on the others. Cooldown: club 60 to 180, slam 30 to 120.
- The club looks at the hero anew on every tick to the end of the clip, so walking round the Brute does not help. Slam and grab keep the facing of their first tick, and so do all three attacks of the Warrior (H7.4).
- The recovery animation of the slam carries a second hit mark at ticks 60 to 75. **It does not hit**: recovery has no hit test.
- **Defence:** blocks swings, 75 of 100 on row 169, 25 on the others; shots 74 of 100. Never dodges. Power attacks go through. Hurt 25 ticks. A blocking Brute takes nothing from behind either (H6, "A block, tick by tick").

#### H7.4 Minion Warrior (rows 204 to 209)

SPEC-0064 "Minion Warrior". 100 hit points, radius 1.25, height 3, on the ground.

- **Move:** strafe ring 12 to 20 at 12.5 per second.
- **Slot 2, flurry:** band 3 to 10, chance 40; steps in to 4; three blows, live s + 16 to 27, 44 to 59, 76 to 91; over at 116. 15 each, cannot be blocked: full damage through the shield, and the Warrior goes on with the next blow.
- **Slot 1, charge:** band 10 to 17, chance 50; runs straight 8 to 20 units, stops within 8; then strikes, live 24 to 35 ticks into the strike. 7 damage, knock-back 3. The hero's shield lowers the damage but does not stop the Warrior: the clip plays to its end. He is solid during the run and pushes.
- **Slot 0, swing:** band 3 to 10, chance 60; live s + 28 to 39, over at 49. 7 damage, knock-back 1.
- Recovery 15 to 60.
- **Defence:** blocks 60 of 100; else dodges 59, 39 or 29 of 100 (quick, normal, heavy). Shots 99 of 100: Roberta should hit it while it appears or while it is hurt. Hurt 49 ticks.
- **Warriors who talk.** This happens regularly in Act 4, and it is the one time a minion **stands about in plain sight** before a fight of its own accord. An enemy that wanders, patrols or keeps sentry looks on every tick for a Warrior to talk to: neither fighting, alert nor talking, on the same walk mesh, and nearer than 40 between two Warriors, 20 between a Warrior and another kind. Both must be ready to talk; at first they are.
  1. Both walk to each other, Warriors at 6 per second, and stop when less than 6 apart.
  2. They face each other and stand idle for 120 to 180 ticks (drawn by each).
  3. Then each plays the vanishing animation (77 ticks) and goes back to its duty, hidden. It is ready again after 420 to 480 ticks.
  - From the first step to the end of step 3 both are drawn and can be hit, for double damage.
  - They go on noticing (H4), at half the range while they stand, and for another 120 to 180 ticks on duty. On a pass a talker drops out of sight and at once plays the appearing animation, or, if the second pass fails, is gone.
  - Where: 1381, Warriors 0 and 1, 25 apart, as soon as they have vanished after the load; 1393, Warriors 4 and 5 of guard room 3 likewise, and any two of 4 to 7 whose paths bring them within 40; 1398, Warriors 13 to 15; 1414, Artillery 1 and Warrior 2, 17.5 apart: they walk together and part at once, because an Artillery has no time to talk. Nowhere else in Act 4 do two that may talk stand near enough. High for the rule and the distances, Medium-High for the picture; not seen in a running game.

#### H7.5 Minion Wizard (rows 211 to 216)

SPEC-0064 "Minion Wizard". 200 hit points, radius 1.75, height 6, flies: goal is the hero's own height, and in fact it floats 0.14 to 0.23 above the ground and does not rise to a hero who stands higher.

- **Move:** holds 25 to 60; below 20 it flees at 46.8 per second. Never comes inside 25 by itself.
- Six variants with different weapons. **Every attack lets go exactly one shot**, although the monster table asks for four on rows 211 and 215 and for ten on rows 213, 214 and 216, and the main animation of row 213 shows five marks: the sub-part animation keeps the shot mark on from first to last (H5; SPEC-0064, the release note of the Wizard's rows).

| Row | Attack | Band, chance | Shot leaves | Over | Shot | Cooldown |
| --- | --- | --- | --- | --- | --- | --- |
| 211 | fire lob (slot 1) | 10 to 60, 75 | s + 108, **one** (not four) | 170 | arc; lands within 10 of the hero; burning patch radius 5 for 600 ticks, 5 damage and fire every 60 ticks | 300 to 480 |
| 211 | summon Grunt (slot 0) | 10 to 60, 50 | s + 48 | 81 | lobbed, one Grunt of row 183, up to 4 | 180 to 300 |
| 212 | poison orb (slot 1) | 0 to 100, 100 | s + 156 | 190 | 0.06 per tick, 1 damage, poison | 180 to 300 |
| 212 | bolt (slot 0) | 0 to 100, 100, within 7.5 degrees | s + 108 | 170 | speed 3.0, 5 damage | 300 to 600 |
| 213 | homing shot | 0 to 100, 100 | s + 20, **one** (not five) | 71 | follows the hero, speed 1.0, 10 damage, lives 200 ticks | 30 to 300 |
| 214 | stun bolt | 0 to 100, 100 | s + 108 | 170 | speed 2.0, 10 damage, stun 6 to 7 s | 180 to 300 |
| 215 | slow lob | 10 to 60, 75 | s + 108, **one** (not four) | 170 | arc, slow; patch 2 damage and slow | 300 to 480 |
| 216 | curse bolt | 0 to 100, 100 | s + 108 | 170 | speed 2.0, 10 damage, curse | 30 to 300 |

- Recovery 30 to 60.
- **Where the one-shot rows stand in Act 4** (pack: entities). Row 211: 1350: 17; 1363: 4, 17, 27; 1371: 48; 1382: 9, 43. Row 213: 1358: 6, 9; 1371: 40, 46; 1382: 19 (and 49, never called). Row 215: 1382: 29, 40. All use the same animations, so the rule holds for each of them.
- The helping spell leaves 108 ticks after its request on row 213 and 20 ticks on row 216.
- Row 215 is a ghost: 120 to 180 ticks solid, 120 to 180 not; a hit in the ghost time does nothing but makes it solid soon (SPEC-0029, Behavior 33).
- **Spells on others, never on the hero** (SPEC-0064, "Map-search spells", also for who can be chosen). Both are tried on every tick while the recovery countdown is 0, even in the middle of an own attack, and also while the Wizard vanishes or is alert, but not while he is hidden. When the clip of the spell is through (170 ticks on row 213, 71 on row 216) he is in the fight, also when he has never seen the hero (H3, "The first moment"):
  - Row 213 gives another enemy within 200 a new shape: one of the variants 0 to 5 of its own monster type, drawn at random, with the values of that variant. Its health and full health stay as they were. 99 of 100 for each tick, then a wait of 300 to 600 ticks. So with somebody to choose, this usually comes before its first homing shot.
  - Row 216 casts only while it is hurt itself, with no further roll, on another enemy within 120; then a wait of 120 to 300. That one loses as much health as the caster lacks and, if it lives, is then healed to full. **The caster gets nothing.**
- The reserved Archers in the sets of a 215 Wizard are never summoned: its second slot is not in use.
- **Defence:** dodges swings 89 of 100, shots 59. Row 214 also blocks: quick swings always, normal 85 and heavy 75 of 100, shots 49. A hit only breaks its attack for about 2 ticks; there is no stagger.

#### H7.6 Minion Magician (rows 197 to 202)

SPEC-0064 "Minion Magician". 80 hit points, radius 2.5, height 5, flies low like the Wizard: goal is the hero's own height, and in fact it floats 0.14 to 0.23 above the ground.

- **Move:** holds 15 to 40, 20 per second; below 15 backs off, then flees.
- **Bolt (slot 0, not on row 200):** band 10 to 60, chance 50; leaves at s + 136, over at 172. 25 damage, speed 3.0, range 150. Cooldown 180 to 420.
- **Second bolt (slot 1, rows 200 and 202):** band 10 to 60, chance 50; wind-up 148 ticks, the shot leaves 4 ticks into the strike (s + 152). No damage, slow (200) or curse (202). Cooldown 60 to 180.
- Both bolts leave on the same tick whether one or all animation records are asked; the one-shot rule changes nothing here.
- **Helps others** within 50: 198 a protecting spell, 199 heals an ally to full, 201 speeds one up; 24 of 100 on each tick, cooldown 120 to 300. So **kill Magician 199 first**.
- **Defence:** dodges quick swings 89 of 100, others 24, shots 49. Hurt 77 ticks.

#### H7.7 Minion Artillery (rows 162 to 167)

SPEC-0064 "Minion Artillery". 300 hit points, radius 2, height 4, on the ground.

- **Move:** holds 40 to 75 at 20 per second; flees below 25.
- **Slot 0, ten shells:** band 15 to 100, chance 25; wind-up 77 ticks; shells at 8, 16, 28, 40, 56, 68, 84, 96, 108 and 120 ticks of the strike, which lasts 156. Ten real windows, ten shells: here the count is right. 4 damage each and the row's status always. Speed 1.3, range 110. Cooldown 300 to 900.
- **Slot 1, charge:** band 15 to 40, chance 50, within 15 degrees, needs a route; runs at 29 per second for 30 to 50 units, bites within 10, live 4 to 23 ticks into the bite. **100 damage**, knock-back 17, cannot be blocked. Cooldown 60 to 120.
- Within 15 units it has no attack.
- **Defence:** dodges 99 of 100 swings and shots, then is open for 60 to 120 ticks after a swing dodge. Hurt 37 ticks.

#### H7.8 Evil Harris (row 150)

SPEC-0065 "Evil Harris (row 150)". 75 hit points, shown kind. In Act 4 only in the Park Shrine, where they cannot lose health (part D).

- **Move:** strafe ring 7 to 14; approach 12.7, back off 15.9 per second.
- Two swings, band 0 to 15, chance 50, step in to 5, 10 damage: live s + 28 to 51 and s + 32 to 43, over at 77 and 69.
- **It attacks only when it and the hero look the same way**, that is, from behind. Face it and it never strikes. This is its whole nature, not a fault.
- Dodges swings 24, 14, 14 of 100, shots 99. Hurt 116 ticks, pushed back 15 units: this is how they are herded.
- Entity 23 is the double that is shown in the beam at each pass (part D, D.8), not a fighter.

#### H7.9 Drackonack (row 144) and Giant Drackonack (row 145)

SPEC-0064 "Drackonack and Giant Drackonack". Shown kinds, 55 and 300 hit points.

- **Move:** Drackonack strafes at 4 to 10, Giant rushes to 5 to 15.
- **Only a charge hurts:** straight run of 5 to 15 units; within 5 of the hero it bites, live 4 to 7 ticks into the bite on both slots. Damage 7 (Drackonack), 25 or 50 (Giant). The run itself never hurts. A step aside is enough.
- The Drackonack's attack chances are halved while the hero does not look away from it (SPEC-0064). The Giant's are not.
- Dodge 49 of 100 (Giant 84 to 89), shots 74. Hurt 53 and 33 ticks.
- **Park Shrine:** entities 0 to 4 patrol and cannot lose health; their bodies push the hero and each other, as in any fight, but nobody walks round them: a patrolling enemy never counts as an obstacle on another's way (part D, D.5). **Coliseum:** set 2, killable, 40 wake distance.

#### H7.10 The arena casts (Coliseum, sets 0 to 4)

Each has its own guide: Rogue, Skeleton Fighter and Werelupe Elite in SPEC-0063; Bandit and Thug, Thief, Drackonacks, Skeleton Archer and Wizard in SPEC-0064; Dark Ixi Spearman and Archer, Werelupe Basher and Bone Thrower in SPEC-0065. The rounds: SPEC-0064 "Coliseum rounds (Altador Coliseum, pack 1371)" and SPEC-0065 "Altador Coliseum (pack 1371): rounds, casts and where each is described".

All stand on the ring of radius about 26, face the centre and hide with wake distance 40. A hero standing still wakes those within 28, a running hero all.

Set 3: Fighters and Archers rise again, but the kill mark stays (H6). So each of the six has to go down **once**; they need not lie at the same moment. One that has risen fights on and can hurt the hero, but the bout is won without it. More: part A, "A6. The arena rounds in pack 1371".

Live ticks measured with every record:

| Kind | Slot: live ticks after s |
| --- | --- |
| Skeleton Fighter | 0: 36 to **53** (main record alone 36 to 51; the added ticks touch nobody, SPEC-0063, Round 3); 1: 28 to 35; 2: 29 to 75 at its slowed rate |
| Skeleton Archer | arrow at 50 |
| Dark Ixi Spearman | jab 20 to 39; charge strike 24 to 47. Its attack 1 (48 to 63) has chance 0 in the enemy's data and is never chosen |
| Dark Ixi Archer | burning lob only, 8 ticks after a 77 tick wind-up. Its swing with the bow (48 to 63) has chance 0 and is never chosen |
| Bandit | 28 to 35; 23 to 32; 4 to 15 |
| Rogue | 20 to 51; charge strike 36 to 43; 16 to 31, 40 to 51, 60 to 71 |
| Thief | 20 to 51; shot at 48; charge strike 16 to 27 |
| Werelupe Elite | 20 to 31; charge strike 4 to 15; 28 to 43, 52 to 59, 76 to 83 |

**A hero who stays in the middle of the ring is not shot at by the two Skeleton Wizards.** They stand 26 away; they are content between 20 and 30, and their bolt is chosen only below 25. So they stand and do nothing until he comes nearer. That is right.

#### H7.11 Shots that die in the air behind the shooter

The wall test of a shot looks *back* along its path by speed x speed x (moves so far, at most 5). Above speed 1.0 this is longer than the way flown, so a wall behind the shooter can stop the shot, silently, once it is 2.0 from its start (SPEC-0029, Behavior 9).

| Shot | Speed | Looks back behind the start by at most |
| --- | --- | --- |
| Archer, Wizard 214 and 216 | 2.0 | 8 |
| Magician, Wizard 212 bolt | 3.0 | 27 |
| Artillery shell | 1.3 | 0.65 |
| Wizard 211 fire lob, thrown far | up to 4.0 | more than 27 |
| Wizard 213, 215, orb, summon | 1.0 or less | 0, never happens |

**Does it happen in Act 4? Yes, rarely.** Shooting level from the placed home in 72 directions, only these lose any shot:

| Pack | Entity | Directions lost of 72 |
| --- | --- | --- |
| 1350 | Magician 10 at (314, 26, -409.1) | 11 |
| 1358 | Archer 4 at (-222, 0, 125.9) | 2 |
| 1358 | Archer 5 at (-238.7, 0, 111.9) | 4 |
| 1363 | Archer 23 at (-310.3, 0.3, 409.4) | 25 |
| 1371 | Magician 42 at (-0.1, 7.2, -26.5) | 3 |

None in 1381, 1382, 1397 or 1414. Medium: gates and loose objects were left out, and enemies move. A rewrite that tests only the way flown differs in these few cases; copy the rule if exactness is wanted, but it is **not** the reason for an archer who never hits.

### H8. What the places do to their enemies

**What a door, a load or a set change does.** For all kinds alike:

| Event | What becomes of an enemy |
| --- | --- |
| A gate shuts between it and the hero | a wall: it runs to the last place it saw him, searches 120 ticks, goes home (H5). The walk mesh does not change, so it may push against the gate meanwhile |
| The script empties its set, or loads another in the same place | gone on that tick, in the middle of a blow too, without an animation, a drop or a kill mark. Its shots in the air and its burning patches go with it on the next tick (Medium-High) |
| The same set is loaded again | the killed ones stay away, the others stand at home at full health and begin as at the first load |
| The hero goes beyond 280 and comes back | let go where it was, taken up there at full health (H1) |
| The hero leaves for a pack that is not kept in memory | everything begins anew; when kills are remembered: part C, C11 |

**1350, 1353, 1358, 1363.** One line of script: flag off, load set 0. No waves, no gates, no count, no "make hostile". In many groups only one member has a wake distance above 0 and the others wait for the alarm (table in H3). If the alarm does not work in a rewrite, 27 of the 67 placed enemies never come out: 4 in 1350, 10 in 1353, 7 in 1358, 6 in 1363. In 1350 and 1358 the flyers have no mesh (H5): they shoot from the spot, and most of them soon hide again (not the Archers and Magician 202).

**1371, wake waves** (the trial itself, flag 100 still off; part A, A5). Each wave: the hero is walked in, picture fades out, gate shuts, the set is emptied and the next loaded, picture fades in over 60 ticks. Six fighters on the ring, hidden, wake distance 40. A wave is won when **the six placed enemies of the set are dead**, each by its kill mark or while its body lies:

- the four reserved Grunts of the third wave are never asked about. A called Grunt that still lives does not hold the wave up; he stays and fights until the hall is emptied;
- a set that is not loaded counts as **not** dead.

The three waves use sets 6, 7 and 8 and end with flags 342, 343 and 344.

**1381.** The nine sentries are never touched by the script. Warriors 0 and 1 meet and talk in plain sight soon after the load (H7.4).

**1382, rooms.** Triggers 9, 10, 14, 12, 13, 11 load sets 1, 2, 6, 4, 5, 3. Loading one empties the set before, so only one room lives at a time. Killed ones stay dead. All flyers of these rooms are without a mesh (H5): Archers and Wizards stand and shoot, the Grunts fly off. Only the Warriors and the Artillery move as usual. In the fourth room (gateway trigger 12) the Wizard does not wait to be found: about three seconds after the hero has passed the gateway he fights (H3, "The first moment"). The middle, round which the rooms lie, is an open pit with a deadly floor until the six switches have closed it ring by ring (part G, G6.1).

**1382, last fight.** Set 7 is loaded without the keep word: **nobody appears.** Each pedestal, when lit, forces two records into play:

| Pedestal (strike trigger) | Records | Entities | Who |
| --- | --- | --- | --- |
| 19 | 0, 4 | 32, 36 | Grunt 184, Archer 195 |
| 21 | 1, 8 | 33, 40 | Grunt 183, Wizard 215 |
| 20 | 5, 9 | 37, 41 | Archer 193, and a **reserved** Archer |
| 16 | 2, 6 | 34, 38 | Grunt 185, Archer 194 |
| 18 | 3, 10 | 35, 42 | Grunt 186, and a **reserved** Archer |
| 17 | 7, 11 | 39, 43 | Archer 190, Wizard 211 |

- The reserved Archers 41 and 42 have no place of their own: they come into play at the world origin (0, 0, 0), more than 500 units from the fight, facing +x, and are never met. A reserved enemy gets its mind only from the one who summons it; a script's call does not give it one. So these two never think, never hide, never notice and never shoot: two still figures far above, which only use up two of the 15 places until the set is emptied. The pedestals of triggers 20 and 18 bring **one** enemy each. The player meets ten, not twelve. Wizards 48 and 49 are in the set and are never called.
- The ten others start as sentries: they play the vanishing animation, are hidden, and must then notice the hero by H4. The ring of pedestals is about 54 in radius, so Archers notice him from nearly everywhere and Grunts only when he is near.
- **Striking a lit pedestal again calls its two again.** The call does not ask whether they are in play or dead: a living one gets a second copy, a dead one comes back, up to 15 in play. The count of lit pedestals does not rise.
- Nobody has to be killed. The sixth pedestal ends the fight: 90 ticks after its fade starts all are removed.

**1392.** Eleven Grunts hide in the corridor. Five (entities 11 to 15) hide behind doors with wake distance 3; the lever of the door sets it to 10. Part F, F4.6.

**1393.** Eight guards on patrol; a guard who starts to fight is the alarm. After a reset they are back at home, alive. Part F, F6.3. In room 3 the hero may see two of the four Warriors standing together, talking (H7.4); that is no alarm.

**1397.** Part E, E8 to E10.6. The three button archers are placed as sentries from the start as well.

**1398.** Part D. Warriors 13 to 15 are ordinary; the gate behind them asks for their death.

**1414.** 180 ticks after the load the two Artillery are made hostile and then visible, wherever the hero is. Because "visible" comes second, the order does **not** start their fight (H3, path D): they stand there, seen and open to hits from then on, look around, and go back to wandering unless they pass the notice test. They notice from afar (up to 140 units from a standing hero, half as likely outside their narrow view), so a fight usually starts soon, but not on a fixed tick. The other four notice for themselves. Warrior 3 has no mesh (H5).

**1432.** The three Grunts have wake distance 200 but **the script refuses them** to the walk of H1; nobody comes while Tor fights the first phase. All three come together when the change to Roberta after the third stun is done; from then on, while Roberta is selected, one of them has a turn every 480 ticks (moved and called in again), so a killed one is back 480 ticks after its turn begins. The four Warriors are the boss's own summons. Part B.

### H9. Tick tables

**Archer group of the Money District** (hero walks in; entity 6 wakes by distance, 4 and 5 by alarm):

| Tick | What |
| --- | --- |
| 0 | flat distance to Wizard 6 below 10 x 1.5 = 15 |
| 1 | Wizard's coming-out animation asked for; still unseen |
| 117 | Wizard fights, is seen; alarm given |
| 117 to 163 | Archers 4 and 5 hear it, each at its own tick A; they fight at once, seen at once |
| A + 2 | first possible choice of an Archer |
| A + 2 + 1 + 44 (row 192) or + 56 (row 190) | first arrow |
| 119 | first possible choice of the Wizard (99 of 100 for each tick) |
| 120 + 20 | its homing shot |

**Library:**

| Tick | What |
| --- | --- |
| 0 | set 0 loaded |
| 180 | Artillery 0 and 1 made hostile, then visible; camera to 15. They are drawn from now on and look around |
| at a passed notice test (one try every 62 ticks each) | that one fights: shells within 100, charge within 40 |

**Pedestal of the last fight:**

| Tick | What |
| --- | --- |
| 0 | right strike seen |
| 30 | sound, first flame |
| 45 | the rest of the flames, two enemies in play (vanishing animation first: Grunt and Archer 69 ticks, Wizard 89; seen and can be hit) |
| 114 or 134 | hidden sentries |

### H10. Checklist: "the enemy stands still" or "never notices me"

Go down the list; the first "no" is the cause.

| # | Ask | If not |
| --- | --- | --- |
| 1 | Is the district's flag off, and has the thread finished loading the set? | nobody is there. Correct when the flag is on |
| 2 | Is the enemy one of the nearest 6 of its block, within 280? | it waits outside play. Do not raise the limit |
| 3 | Is it reserved, refused by the script (1432), or in a set loaded without keep (1382 set 7, 1398 set 5)? | only a call brings it |
| 4 | Is its ground cell switched on? | no tick at all: frozen picture. A rewrite that forgets to switch cells on freezes everybody |
| 5 | Has the script let it go after a scene? | held: it animates but does nothing. Every hold needs its release |
| 6 | Is it a hidden kind? | then "nothing there" is right until it comes out |
| 7 | Start "hide 0"? | wakes only by alarm. Check that the group number is read, that entering the fight gives the alarm, and that hiding members obey it at once |
| 8 | Start "hide w": is the test flat, strict and times the gait factor? | a standing hero needs 0.7 x w; 10 means 7 |
| 9 | Start wander, patrol, sentry: does the notice test run on every tick, and pass only on its cycle tick? | testing on another rhythm makes it blind or far too sharp |
| 10 | Is the second pass made on the same tick? | one pass alone gives only the look and the return |
| 11 | Is the group gate limited to notice tests, to other groups, and to group members? | applied to hiding enemies it leaves whole groups asleep |
| 12 | Wall test from anchor to anchor, above the floor? | measured at the feet, the floor blocks every line; nobody but Archer and Magician notices |
| 13 | Has the enemy a mesh of its own kind (ground or flying), and is the hero on it, seen from above? | flyers of 1350, 1358 and the rooms of 1382 have none: standing still while shooting, or a Grunt flying off, is right there (H5). Elsewhere: do not compare heights, take the first mesh of the right kind in the list |
| 14 | Does another enemy hold the attack budget? | it waits in line; right |
| 15 | Is the hero attackable? | after a scene his held or hurt state must be cleared, or nobody ever attacks |
| 16 | Is it a Harris in front of him, or an Archer or Artillery inside 10 or 15 units? | no attack is right |
| 17 | Did a "make hostile" come before the enemy was in play? | it does nothing and is not remembered. Order for a sure fight: activate, visible, hostile. Hostile before visible gives only an alert |
| 17a | Do two Warriors stand together in plain sight and do nothing? | they talk (H7.4); right for about 5 seconds at a time |
| 18 | Did it fight and vanish again after about 3 seconds without an attack? | right for shooters without a mesh (Archers and Magician 202 only when the hero is outside their shot band, H5), and for anyone who has no route to the hero that long |

### H11. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| Many of a district's minions never come out (all ten of wake distance 0 in the Bazaar District) | wake distance 0 means alarm only; the alarm reaches every member in play within 46 ticks |
| Wizards, Magicians and Archers of the Arena and Money District chase the hero or keep their distance | they have no flying mesh: they stand still (H5) |
| Library Artillery always fire three seconds after the arrival | hostile was ordered before visible: they still need the notice test |
| Brutes and Archers stand in the streets, visible, before the fight | hidden kinds are not drawn in their start state |
| The player kills them asleep | hidden means cannot be hit |
| All six of a wave strike together | the attack budget (H5): one at a time with starting gear, two to five with the gear of Act 4; shooters are free |
| All enemies turn too fast and cling to the hero | share 0.3 only within one triangle of the mesh, otherwise 0.19 (H5) |
| A Wizard changes the hero's shape, or heals itself | rows 213 and 216 cast on other enemies only (H7.5) |
| Four fire patches or five homing shots from one Wizard | one shot for each attack: a window counts as open while any record shows the mark |
| Heroes' Rest: twelve or eighteen enemies at once when the platform lands | the set is loaded empty; two calls per pedestal, ten enemies in all |
| Heroes' Rest cannot be finished because enemies live | only the six pedestals count |
| A wave of the Coliseum never ends | only the six placed enemies count, reserved Grunts never; the set must count as loaded |
| Round 4 of the Coliseum never ends | a skeleton that rises keeps its kill mark: down once is enough |
| Sewer Grunts come through shut doors | wake distance 3 until the lever |
| Treasury archers come only once | a forced call ignores the kill mark |
| Shrine Drackonacks and Harrises die | they take the hit and the stagger, not the damage |
| Boss Grunts swarm at the start of the last fight | their wake distance of 200 is never used; the script refuses the walk |
| An enemy sees the hero from behind a wall | only Archer and Magician do |
| Enemies dodge or block in the middle of a chain | one roll for the whole chain (H6) |
| Archers hit a hero who stands with his back to them | outside the picture they aim 5.0 to one side (H7.2) |
| Guards are never seen before they fight | Warriors talk in plain sight (H7.4) |
| Enemies walk back at half health | let go beyond 280 and taken up again: full health |

### H12. Test list

| # | Setup | Do | Must happen |
| --- | --- | --- | --- |
| 1 | 1358, flag 102 off, hero set down 8 from Wizard 6 | stand still 5 s, then walk one step | nothing while he stands (his limit is 7); on the first walking tick the limit is 15, and the Wizard is seen 117 ticks later |
| 2 | same | go on | Archers 4 and 5 appear 0 to 46 ticks after the Wizard, without an appearing animation |
| 3 | 1358, flag 102 off | swing at (-222, 0, 125.9) with the Wizard asleep | nothing is hit |
| 4 | same, Tattered Cloak on | look there | the Archer is drawn and can be hit; the hit does double damage |
| 5 | 1381, hero standing 20 in front (toward +z) of Warrior 2, who looks that way and stands alone | wait | noticed after some cycles of 32 ticks; at 22 never |
| 6 | 1358 with flag 102 on | walk the roads | no minion |
| 7 | any Wizard 213, hero 30 away | let it attack once | exactly one homing shot, 20 ticks after the strike starts |
| 8 | any Wizard 211, hero 30 away | let it lob once | one shot at 108; one patch; first burn 61 ticks after landing |
| 9 | Artillery, hero 60 away | let it fire | ten shells |
| 10 | Archer, hero 30 away | let it fire | one arrow for each attack |
| 11 | Brute slam | stand within 5 after the blow, during recovery | no second hit |
| 12 | 1371 third wave | let the fire Wizard call a Grunt (one of the six must be dead and gone first), kill the six, leave the Grunt | the wave is won though the Grunt lives |
| 13 | 1382, platform down | wait 10 s, light nothing | no enemy |
| 14 | same | light the pedestal of trigger 20 | one Archer |
| 15 | same | strike the lit pedestal of trigger 19 again | another Grunt and another Archer |
| 16 | same | light all six with enemies alive | all vanish, the ending runs |
| 17 | 1392, the door of Grunt 14 shut, hero standing 6 from him | wait; then open the door and stand 6 from him again | nothing at first (limit 2.1); after the lever he comes out (limit 7) |
| 18 | 1414, flag 102 off | stand at the south door for 180 ticks | both Artillery are drawn from then on; each fights only after it has noticed the hero, on no fixed tick |
| 19 | Harris in 1398 | face it for 20 s; then turn away within 10 | no blow; then blows of 10 |
| 20 | any district, hero 290 from a wounded enemy, then back | look at its health | full |
| 21 | 1350, Magician 10 at home, hero in the open | let it shoot in all directions | about one direction in seven loses the bolt near the start (only if the rule of H7.11 is copied) |
| 22 | 1358, wake Magician 10, kill Archer 11 (whom he wakes), then stand 40 from the Magician in clear sight | wait without attacking | he does not move from his spot; one bolt; about 3 s after it he vanishes and stays hidden while the hero keeps away |
| 23 | 1371, round 4 | bring a Skeleton Archer down, wait until he has risen, then bring the other five down | the round is won |
| 24 | 1358, Wizard 3 killed before the Brutes 1 and 2 were in play | walk over their places | nobody comes out |
| 25 | 1381, just loaded, hero more than 30 from Warriors 0 and 1 | wait | after 77 ticks of vanishing both walk to each other, seen, stand less than 6 apart for 120 to 180 ticks, vanish; again after 7 seconds or more |
| 26 | 1382, first visit, gateway 12 | walk in and stand 40 from Wizard 19, in his sight | he does not hide; within about 3 seconds he fights and shoots, without the appearing animation |
| 27 | Archer of 1397, hero 30 away in the open, then the same in 1358 | time the arrows for a minute | 1397: poses between arrows; 1358: no pose, about 18 arrows |
| 28 | 1382, Archer's arrow in the air | step through the next gateway | the arrow is gone with its Archer |

### H13. Open points

- Wizard 19 of 1382 (H3): open are the exact tick, and whether his first spell still reaches the Grunt, who is hidden before it leaves. The wait of a spell and the readiness to talk are not set back when an enemy is taken up, so after other enemies have used the same place in memory either can come late. Default if unresolved: both ready at every load; the spell works.
- The lost-shot figures of H7.11 come from geometry only and from the placed homes. Medium. Default if unresolved: copy the rule; do not tune it.
- The two reserved Archers of 1382: settled (High). They stand at the world origin without a mind and are never met. Default: do not create them; the only effect lost is two of the 15 places, which matters only when lit pedestals are struck again many times.
- A second strike on a lit pedestal calling second copies: High in the code; whether players of the original ever saw it is not known. Default: copy it.
- Enemies with no mesh (H5): High for the rules and for who has none. Medium for how often a Magician or Wizard gives up in real play, because helping spells, dodges and hurts start the 181 ticks anew, and because the count needs the last walk point to be 15 or more from the hero, which is a leftover value when the enemy has not walked yet. Default if unresolved: count as if it were far.
- Warrior 3 of the Library: High that he has no mesh and that his walk leads toward negative x and z. Open: how far he gets before a drop of more than 2 stops him. Default: let him turn and strike from his place.

## Part I: Engine rules Act 4 depends on

### I0. Scope and how to read this

The scenes, gates and waves of Act 4 are made of a small set of script calls. This part lists the rules of those calls that decide whether a scene works, says where in Act 4 each one is met, and what the player sees when it is built wrong. The levels themselves are in parts A to G, their ordinary enemies in part H.

One tick is 1/60 s, and one pass of the main loop is one tick. "Record n" is entry (locator) record n of the pack named. "Trigger n" is a script volume. The states of a trigger are 0 idle, 1 first tick of a contact, 2 contact goes on, 3 just ended. "Arrival step" is the callback a level registers for the moment its world becomes current. "Load at the end of a pass" means a load that stops the game until it is done. Every statement is High unless it carries another level.

General rules: SPEC-0030 sections 3 (Triggers, callbacks and proximity), 4 (Threads and waits), 5 (Slot loading and characters) and 6 (Transitions and area loads); SPEC-0006 "World buffers and transitions (area exits)" and "Interior entry steps"; SPEC-0026 "The main loop, one pass"; SPEC-0053 "The swap task, in order"; SPEC-0055 sections 5 and 8C; SPEC-0056 "Walk-to-point routine".

**The packs by kind.** It decides which rules can matter.

| Kind | Packs | Consequence |
| --- | --- | --- |
| Outdoor worlds with a script | 1300, 1350, 1353, 1358, 1363, 1369, 1371, 1381, 1382, 1392, 1393, 1394, 1397, 1398, 1411, 1414, 1432 | kept in memory only while the hero is in a neighbouring transition or in an interior |
| Transitions without a script | 1370 (the hub), 1395 (between 1392 and 1393), 1396 (between 1393 and 1394) | no script runs while the hero stands there |
| Transition with a script | 1391 (from 1411 to 1381 and 1382) | has triggers of its own |
| Interiors | shops and the Smithy: 1405, 1407, 1409, 1417, 1419, 1421, 1423, 1425; 1433 behind 1300 | the outdoor world stays in memory. Its scripts, triggers and placed objects stand still; its characters do not (I2.5) |

These ways always give a fresh world: 1350 and 1371 both ways, 1350 and 1369 both ways, 1353 to 1392, 1394 to 1353, 1358 and 1397, 1358 and 1414, 1363 and 1398, 1363 and 1411, 1382 to 1411, 1411 to 1432 to 1300.

### I1. The order of one pass

1. Status timers, then the script camera or the follow camera.
2. The world: placed objects, movable blocks, characters. A character that comes into range is bound here and takes its first AI step in the same pass. A character's death is taken over into its kill mark here. If a second world is loaded, its characters follow (I2.5).
3. The selected hero: shots, movement, then contact with triggers.
4. The petpet.
5. The scripts of the current world, in this order: the Update thread that was made in an earlier pass; hero-death, arrival and on-enter threads; trigger threads; other callbacks; control threads in slot order; last, a new Update thread is made if there is none. It is made only, not run: its first step comes in the next pass.
6. Drawing, fades, menus.
7. End of the pass: a change of world on foot; a queued movie; a requested load.

So a trigger touched in a pass runs its routine in the same pass. What a script does to a character is seen by that character one pass later. An enemy killed by the hero in step 3 does **not** yet count as dead for the scripts of the same pass: they ask the kill mark, and that is set in step 2 of the next pass. So "all dead" is seen one pass after the last blow. The exception is an enemy of a kind that rises again: it counts as dead at once, while its countdown to rising runs. It gets the mark too, and nothing takes the mark away when it rises. So a wave is over when each of its enemies has gone down **once**; they need not lie there together.

### I2. The start order of a level

#### I2.1 A load at the end of a pass (all the "fresh world" ways of I0)

| Pass | What happens |
| --- | --- |
| 0 | A script asks for the load. Its routine goes on. The end of this pass starts a fade-out of 6 frames |
| 1 to 7 | The old level lives on: enemies, hero and all its scripts. Its scripts run 7 more steps |
| end of 7 | The game stands still. Old world out; new pack read; its start routine runs as one plain call; the hero is placed; the new world becomes current; arrival and on-enter threads are made but not run |
| 8, step 2 | Characters in range are bound and take their first AI step |
| 8, step 3 | The hero makes his first trigger contacts |
| 8, step 5 | First step of the arrival thread, then on-enter, then the triggers just touched, then other callbacks, then the control threads that the start routine made, in slot order; then the Update thread is made |
| 9 | Update runs for the first time |
| 15 at the earliest | After 6 passes in a row without any load running, and at least 0.1 s, the picture starts to come up in 5 frames, if the request asked for that. A character set asked for by a script starts the count again, so with a set it comes later |

When a movie brings the next world (1428 to 1411 at the start of the act, 1411 to 1432, 1432 to 1300), passes 1 to 7 are missing: the movie is shown at the end of the pass that asked for it and the load follows at once. The order of the first steps is the same. But there is no fade-out and **no fade-in by the engine**: the new level is seen at once, unless its own script covers the picture.

Four consequences:

- **The start routine cannot wait and cannot see the hero.** Whatever needs him belongs in the arrival step.
- **The first contacts use the landing place of the load**, not the place to which the arrival step moves the hero. The arrival step runs after the contacts of pass 8. The contacts of the place he is moved to come in pass 9.
- **A character set asked for by a control thread is not yet asked for when the arrival step runs first.** So "wait until nothing loads" in the first step of the arrival looks only at loads that already run, and can end at once.
- **Update is one pass behind.** It is made at the end of pass 8 and runs from pass 9 on, there as the first script of the pass. What a trigger or a control thread changes in one pass, Update sees in the next.

#### I2.2 Into an interior

| Step | Time |
| --- | --- |
| Hero free (state 1); fade-out of 0.3 s starts (18 frames), nobody waits for it | tick 0 |
| Transition out of memory; two ticks; interior read in the background | from tick 0 |
| Interior current, hero on record 0 put on the ground, normal camera with release | tick R, when it is read |
| First trigger contacts and first script steps of the interior | R + 1 |
| Fade-in of 0.3 s | after 5 idle counts in a row; the first two fall in tick R, so R + 4 at the earliest |

While the interior is current, only the arrival, on-enter and interior-job threads of the outdoor world are stepped. Its triggers, control threads, hero-death thread and Update stand still. Its characters go on (I2.5).

#### I2.3 Out of an interior

| Step | Time |
| --- | --- |
| Hero free; picture covered at once | tick 0 |
| Outdoor world current, hero on record 0. In the same script step the arrival thread takes its first step, so a level that has a value posted moves the hero on at once; then its triggers, other callbacks and control threads run as well | tick 2 |
| Interior out; the transition (the hub) is read in the background | from tick 2 |
| First trigger contacts, at the place to which the arrival step moved him | tick 3 |
| Fade-in of 0.3 s, **and the normal camera with release** | after 5 idle counts in a row |

**The last line is a trap.** The outdoor scripts already run while the hub is read. A camera shot or a hold of the hero that they start in that time is cut off at the end. No shipped arrival from an interior in Act 4 starts one, so the rule shows only in a rewrite that adds a scene there, or that uses this path for the return from the Coliseum. That return is a load at the end of a pass. In Act 1 a shipped scene does meet the rule: the farewell on the farm (909) after the house (951), whose first shot is cut off (Medium-High; SPEC-0070, part A, section A6).

#### I2.4 On foot between a district and the hub

The change is made at the end of the pass in which the hero finds no ground of the world he is in, but ground of the neighbour. The scripts, triggers and placed objects of the world left stand still from the next pass on and its threads wait where they are; its characters go on (I2.5). When the hero comes back, its arrival thread runs again with no value. Update and the start routine do not start over.

The stairs lie in the ground of both worlds, so the two directions change at different places. Going up, he stays in the district until its ground ends high on the stair. Coming down, he stays in the hub until its ground ends, and that is **at the foot of the ramp**:

| District | Feet of the two ramps, where a hero coming down enters the district (x, z) | Script volume there |
| --- | --- | --- |
| 1350 | (-70.5, -137) and (70.5, -137) | none that loads people |
| 1353 | (136, -70.4) and (136, 70.4), ramp x 130 to 143 | north box (trigger 7); south box (trigger 8) |
| 1358 | (-136, -70.5) and (-136, 70.5) | none at the second; the first lies in the volume of radius 100 round Adale, which only allows her next call |
| 1363 | (-70.5, 136) and (70.5, 136) | west box (trigger 6); east box (trigger 7) |

A hero who drops off the side of a ramp changes there, because the hub has no low ground beside it.

#### I2.5 The characters of the other loaded world

Every tick that is not paused, the characters of the current world are stepped, and then those of the other loaded one: the district while the hero is in the hub or in one of its shops, the hub while he is in the district. They are also brought in and taken away by the usual rule: beyond 280 units from the hero a character is taken away. In a shop this distance is measured from the hero's place in the shop's own coordinates, which lie near the origin. Nearly every townsperson of 1350, 1353, 1358 and 1363 is farther than that, so he is taken away during the visit. When the hero comes back he is brought in again where he stood when he was taken away, with full health and in his default behaviour; a hold, a script walk or a script animation is gone. A character that was killed stays away.

**Which characters this rule serves.** Those placed in the pack itself, and those of a set that the script loads with the "keep" option. All sets of the four districts, of the Coliseum and of the Library are loaded so. A set loaded without it is never taken away by distance and brings nobody in by itself: each of its characters comes only when the script activates it by number; a dead one is still removed. In Act 4 these are the guards of the last fight in Heroes Rest (1382, set 7), the two figures of the beam scene in the Park Shrine (1398, set 5) and several scene sets of the garden (1300). A rewrite that treats them like the others shows them too early, or loses them in the middle of a scene.

### I3. The rules

#### I3.1 Leaving a world marks its triggers

When another world becomes current, every script trigger of the world left is changed once: 3 becomes 0, everything else, idle included, becomes 3. Breakables and the volumes of placed objects are left out. A freshly loaded world has all triggers at 0 and never touched.

| How the hero comes back | He stands in the volume at the first contact | Result |
| --- | --- | --- |
| Fresh load | yes | first tick of a contact, as usual |
| From an interior | yes | as usual: the scripts run once before his contact and set the trigger to 0 |
| On foot from a transition, the volume was touched by him before | yes | **no first tick**: the trigger stays 3 until he has left it for 2 ticks and enters again |
| On foot from a transition, never touched | yes | as usual |

**How long he must be out.** A trigger loses its contact in two steps, one a tick: first it goes to 3, then to 0. Only from 0 does a contact give a first tick. After an ordinary contact (state 1 or 2) he must therefore be out for 3 ticks; coming back sooner, he finds the trigger at 3 and gets no first tick. A trigger that already stands at 3 needs only 2 ticks.

Where it is met:

- **Bazaar 1353 and Park 1363, friendly time.** The foot of each ramp from the hub lies inside a box that loads people (table in I2.4). A hero who has been in that box, goes up to the hub and comes down the same ramp, without the district having been replaced, is in the box at his first contact and gets no first tick. The set is not read again. In the Bazaar the people who were moved by the script stand where they were.
- **Shops.** The way back out of a shop is the interior case, so the first tick is given again. In the Park all three shop doors land inside a box: records 2 and 5 in the west box, 4 in the east box. The Park and the Bazaar empty the place and load it again on every first tick, so in the Park the people start anew after each visit to a shop. In the Bazaar the Armourer's landing, record 1, lies in neither box: the set is not read again, and each of its people is back where he stood when the hero went in (I2.5). In the Money District record 3 lies in box 3 and record 4 in box 3; the set there is remembered, so nothing is loaded twice.
- **Sewer 1392, 1393 and 1394** over the transitions 1395 and 1396: the same rule for every plate and box near the ends, as long as the pack has stayed in memory (part F, F2 tells when it is thrown out).

#### I3.2 Script calls and the dead

No call looks whether its target is dead. For the hero, these calls put him in another state and so end his death: a script line, a script camera (each tick it runs), camera return with release, a hold, a walk, a placement, an animation. His health stays 0. Only "restore player control" leaves a dead hero alone. SPEC-0055 section 8C gives the whole table.

For a character the same holds: walk, placement, animation, hold and release take it out of the dying state. But its **kill mark** stays. The mark is set in the world step of every pass in which it is dead. "Is it dead?" is answered yes from then on, even if the character stands and fights. Only a forced activation (a script activation by number) clears the mark. A script that takes a character away sets the same mark: he counts as dead, and does not come back by himself, until he is activated by number. Taking away by distance sets no mark.

The four or so records that a set keeps in reserve for a summoner answer the question in another way: "dead" when nobody stands for the record at that moment, or the one who does is dying or being removed. Their kill mark is not asked.

**Where an activated character appears.** Three rules decide it:

- Taking a character away stores the place where he (or his body) is; the only exception is one who at that moment stands or walks as a sentry at his post, who keeps his old place. Activation brings him in at the stored place.
- A placement works only on a character who is in play. On one who was taken away it does nothing, without a sign. So "take away, place, activate" does **not** move him; "activate, place" does.
- Activation does not ask whether he is in play already. If he is, a second one appears.

| Place | What the rule does |
| --- | --- |
| 1393, guards (part F, F6.3) | The entry box deals with the guards of its room one after the other: disappearing clip (81), waited for; taken away; activated; placed at his home by the placement **after** the activation; appearing clip (82), waited for, only if the hero wears the Tattered Cloak; walking his path again. **A killed guard is back at his home.** |
| 1397, archers 5, 6, 7 | A thread asks every 10 ticks, for 5, 6 and 7 in this order. If the archer is dead or not in play, and his plate is solved: taken away, 5.0 s, activated, appearing clip, 1.5 s. The placement stands before the activation and does nothing, so **a killed archer comes back where he fell**, not at his record. The thread handles one archer at a time (part E, E10.6). The plate itself brings nobody |
| 1432, helpers | Counted dead, then 8.0 s, then a placement and an activation. The body is long gone by then, so the placement does nothing: **he comes back where his body lay**, alive and counted as alive, not at record 4. Record 4 is only for a helper who is alive at that moment: he is moved there, and a second one appears at his stored place |
| 1394 | Placement with control after a death in the course puts the hero on his feet with 0 health (part F, F8.6). There is no heal |
| 1371, bout | The hero-death routine replaces the default death; see I4 |
| 1398, the three guards (part D, D.6) | Nothing revives them; the count of three is safe |

#### I3.3 Two walk calls in one tick

- The character's AI is running (the usual case): both calls write the target, the final facing, the stop distance and the control option; the **kind** of walk stays that of the first call. "Walk", then "walk and turn", goes to the second target and does not turn.
- No AI routine is running for it: the second call wins whole.
- One call per tick: a later call always replaces an earlier walk, and the first caller waits until the second walk ends.

No level of Act 4 gives one character two walks in one tick, so only the third line is met there: a rewrite that keeps a list of orders walks every point in turn, while the original keeps only one order.

#### I3.4 A placement does not end a walk

Placing a character ("move entity") changes where it stands and its held or free state, and nothing about its walk. A walk under way goes on from the new place to the old target. The level must end it by a hold, another walk, or by taking the character away. The place in Act 4 where it shows is the beam scene of 1398 (part D, D.8): the small creature that the caught Harris turns into (entity 22) is sent to its goal, and 3.5 s later it is placed on a nearer point and sent to the same goal again. It goes on without a stop. A rewrite whose placement ends the walk after the new order leaves the creature standing there. In 1371, 1393, 1397 and 1432 the characters placed are held, taken away or new, so the rule does not show.

#### I3.5 A wait on the hero ends after a hero change

A wait for the hero's clip or walk watches the hero who was selected at the call. During a hero change the trigger, other callback and control threads stand still, and no new Update is made; an Update that is already in a wait goes on. The change ends with a hold of 41 ticks. When the scripts go on, the old hero is out of his clip, so the wait is over. The new hero does not carry on the clip.

In 1394 and 1432 the levels use this order, all in one tick: mode "free", switch, mode "locked". The switch is accepted by the mode at the call, so locking right after it does not cancel it. In 1394 a placement follows in that same tick. It moves the hero who is still selected; the new one then takes over that place. A rewrite that places the new hero by itself, or that reads the mode only later, leaves the hero at the wrong start of the course (part F, F8.5) or does not change him at all.

#### I3.6 The old level lives on for 7 script steps after a load request

- The hero stays free if he was free. He can be hurt, touch a door or fall.
- A second request in this time replaces the first, with its world, plane and colour of the fade-in. The fade that runs keeps its colour.
- Messages posted for the next level in the same tick as the request are in time; so are messages posted in the 7 steps.
- Nearly every door routine of Act 4 waits 3.0 s after its request. The wait never ends: the level is gone after 7 steps. It is there so that the routine is still running and a second press cannot start it again. A rewrite whose door routine ends at once can ask twice, or show the prompt again under the fade.

#### I3.7 One line, one camera shot, one clip

There is one text box, one script camera and one clip per character or object.

- A new line replaces the one shown. The first caller then waits until the **new** line is closed.
- A new shot replaces the running one at once. The first caller waits for the end of the new one. A shot number the world does not have changes nothing.
- A new clip on the hero, a character or an object replaces the old one. The first caller waits for the new one.
- **A running shot holds the hero by itself.** On every camera step of a shot a free hero is put into the hold again, whatever the script said before. Left alone is only a hero in a long fall, in a scripted walk or clip, in talk, or pushing or hanging on a block. A shot without movement does this until it is replaced.
- After the end of a moving shot in mode 1 the last picture stays and a held hero stays held, but nothing holds him anew. One who is then freed by a walk, a clip or a placement that asks for "free" stays free until the next shot or hold. Otherwise he is held until the script asks for the normal camera.

Where two routines can meet:

| Pack | Meeting |
| --- | --- |
| 1363 | The view of the gate and the view when the plate is solved use the same shot |
| 1393 | An alarm plays the room's shot and asks for the normal camera 2.0 s later; the room's plate may be playing the same shot |
| 1411 | The reminder line against a line of a speaker |
| 1394 | The opening uses the rule on purpose: two lines are shown without a wait, and each next line takes the place of the one before while the shots go on |

#### I3.8 "First tick" and "not first tick"

Most routines ask for state 1. A few do not, and then the difference is the behaviour:

- 1393, the slab that raises a room's alarm (part F, F6.3): the routine asks for a contact that is **not** the first tick. It therefore starts again on every tick the hero stays inside after the first, as soon as its last run has ended. Only the run that finds the room calm sounds the alarm, wakes the guards and opens the eye, and only the first alarm **of each room** in a load shows the room's shot (2.0 s). The later runs just shut the drawbridge again if it is open. The slab of rooms 3 and 4 does all of this for room 3 and then for room 4.
- 1382, the pedestals take states 1 and 2, because the hero may stand there before the pedestal can be used.
- 1392 and 1391, lifts and trap floor take only state 1. Standing on them when they become ready does nothing.

A routine is not started a second time while it still runs. That is what keeps a long scene from starting on every tick, so each trigger needs its own "still running" test.

**Who can touch a trigger volume of a level.** The hero in play, his shots, and a moving block. Enemies, townspeople, the petpet and the hero who is not in play never start one (High). The one exception in Act 4 is pack 1398: its script tests the six Harrises and the four Whinnies too, for the beam and the pen plates (part D, D.8 and D.9). So no guard or petpet holds down a plate or sinks a floor. Most routines also ask for the hero's **body**; those that do not are started by a shot as well. A lever without that test still wants a fresh Square on a tick on which the shot is inside its volume. When the two meet, the lever works from afar: the hero is put at the lever and the scene runs as usual (High for the rule, Medium-High for play, since the shot is inside for a few ticks only).

| Steps | Body only | Shot counts too |
| --- | --- | --- |
| 4.1 to 4.4, 1411 | view scene, mosaic, exit | the signs; later the sword scene (part C, C9) |
| 4.13 to 4.17, 1397 | treasure and exit boxes; doorway and plates only by a block | wheel levers, buttons, statue levers, check lever |
| 4.18, 1353 | statues and opening | - |
| 4.19, 1392 | every floor box, raise box, side lever and the box of 696 | the three main levers |
| 4.20, 1393 | everything | - |
| 4.21 and 4.22, 1394 | fall boxes, scene boxes, trigger 14, the room and its centre | the four levers |
| 4.23, 1363 | Mortog plate, shrine door | - |
| 4.24 to 4.28, 1398 | - | trap plate, end of the trap hall, arena start, pen plates, circle. The beam refuses hero and shot |
| 4.32 and 4.34, 1391 | the lift and the box that asks for 1382 | - |
| 4.33, 1381 | pads, return volumes, the near sphere of a target; the spots only by a block | strike sphere of a target; the hurting hazards, against him |
| 4.35 to 4.37, 1382 | gateways, switches, platform, exit | the strike box of a pedestal, while his body stands at it |

### I4. The bout in 1371 as an example

The arena uses six of these rules at once.

| Moment | What happens |
| --- | --- |
| Start routine | A posted value of 20 makes this a bout. Hero-death routine set to replace the default death; two control places; the start thread takes the first |
| First thread steps | Owner set, then the fighters' set of the round is loaded; the thread waits for each |
| Opening | The watcher starts in the second control place **in the same pass** and already counts the dead while the opening plays. All fighters are held, the hero is held and stands on record 14; two shots; the opening line; white fade; fighters freed and set to their idle clip |
| Watcher | Every tick: are all fighters of the set dead, or are both heroes down? |
| First hero down | His routine switches to the partner and then locks the change. He does not get up |
| Second hero down | He loops the death clip; the "lost" word goes on. No game over |
| Won | 1.0 s wait, then hold, weapon away, white fade 41 frames, fighters removed, hero on record 14, shot 6, winning clip, line |
| Lost | Hold, white fade, living fighters held and placed, shot 7, their clips, 1.5 s, white fade, shot 6, sad clip, 3.0 s, line |
| Both | Change of hero free again; values 20 and 1 or -1 posted; load of 1350 at its plane 0; 7 more script steps |

- **"Lost" beats "won" when both come in the same tick**, because the word is looked at again after the count. If the last hero falls in the 1.0 s after a won count, the bout stays won: the word is not looked at a third time, and the hold of the scene ends his death clip. He comes home with 0 health.
- **Back in 1350** the arrival step heals **both** heroes to full health, whatever they had (the level looks like "below 50 %, then 50 %", but health is a fraction from 0 to 1, so the test is always true and 50 is cut to the maximum). It then places the selected one on record 6, puts the weapon away, waits until nothing loads and gives the talk about the result. The people's set is asked for by a control thread that runs after the arrival step in that same pass (I2.1, pass 8), so the wait ends at once and the line opens in pass 8, before the people stand there and while the picture is still covered. In pass 9 the text box takes over and clears every fade: the empty place is seen behind the box. The people appear when their set is read. After 6 passes without a load the engine's own fade still comes: the picture turns black and comes up in 5 frames, with the box in front of it (High for the order, Medium-High for the look). Do not add a wait for the people.
- **Sevaric does not greet after a bout**, for as long as this load of the district lasts. Record 6 lies inside the greeting volume (radius 15) and the volume around it (radius 100), and leaving and coming back does clear the word "greeted". But the greeting has a line only while no result has been read in this load. With a result there is only the talk on Square: after a won bout line 20 asks for the next one, or line 4 comes without a question when 600 is on; after a lost one line 21 asks. The greeting is back when the district has been loaded afresh by any other way.

### I5. Waits

| Wait | Length |
| --- | --- |
| Sleep n | goes on n ticks later; 0 or less does not wait |
| Wait s seconds | the whole part of 60 s ticks; the product is formed in single precision and cut, never rounded. All values Act 4 uses, for waits and fades: 0.1 s 6, 0.2 s 12, 0.25 s 15, 0.3 s 18, 0.4 s 24, 0.5 s 30, 0.6 s 36, 0.7 s **41**, 0.8 s 48, 1.0 s 60, 1.5 s 90, 1.6 s 96, 2.0 s 120, 3.0 s 180, 3.5 s 210, 3.6 s **215**, 4.0 s 240, 5.0 s 300, 8.0 s 480, 9.0 s 540. Only 0.7 and 3.6 lose a tick |
| A fade with wait | the same count of frames n, at least 1. The routine goes on n ticks after the call when the steps are added exactly. The console cuts each addition, so a fade **out** needs one more: 0.5 s goes on after 31 ticks, 1.0 s after 61. A fade **in** needs n for n = 6 to 36, n + 1 from 37 on (SPEC-0052 "Test vectors"; Medium-High). Either count is good for play; use one of them everywhere |
| A walk with wait | until the character's walk has ended; no time limit. If he is blocked, or the hero stands close in front of him, it lasts |
| A clip with wait on a character who is not there | does not wait |
| A line with wait | until the player closes the box |
| A set load with wait | until read, and one tick more |
| Under pause | no thread runs |
| During a hero change | trigger, other callback and control threads stand still, no new Update is made; arrival, hero-death and a waiting Update go on |
| During a text box | enemies, other threads and tick counts of scripts run. The countdown shown on the screen stands still. The hero is in the talking state |

No wait has a time limit. A scene that hangs is waiting for something that never ends: look for a walk that is blocked, a shot replaced by one without an end, or a routine that asked for a control place when all were taken. **Such a request is dropped without a sign.** 1350, 1382 and 1414 have 1 place, 1358, 1363, 1371 and 1432 have 2, 1300, 1353, 1398 and 1411 have 3, 1393 has 4, 1397 has 5, 1381 has 7.

### I6. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| The scene after a load does not start, or runs with the hero in the wrong place | The arrival step runs after the placement, in the first script step, before the triggers of that pass (I2.1) |
| A trigger fires for the landing place although the hero was moved on | The contact of the landing place comes first; it is real and must be handled in that pass (I2.1) |
| Nobody in the friendly Park after a load or a shop | A hero who is put into a box must give a first tick (I3.1) |
| The people of the Bazaar are read again each time the hero returns from the hub | The trigger must stay at 3 (I3.1) |
| After a shop townspeople are still held, or go on with a walk they had before | They were taken away and brought in afresh during the visit (I2.5) |
| Townspeople are gone after a shop | They must be brought in again as soon as the hero is near once more (I2.5) |
| Guards of the Sewer stay dead after a reset, so the room is empty | Activation clears the kill mark (I3.2) |
| Archers of the Treasury or Grunts of the last fight come back at their records | The placement stands before the activation and does nothing (I3.2) |
| A wave never ends because a "dead" enemy got up | Ask the kill mark, not the state (I3.2) |
| Game over in the middle of the arena, or a frozen hero after the first fall | In a bout the default death must not run at all (I4) |
| The partner cannot be selected in 1394 or 1432 | The switch is accepted at the call; the lock after it does not cancel it (I3.5) |
| Hero stuck after a shot | Only the normal camera with release, or another call that frees him, ends the hold (I3.7) |
| Two loads, or the prompt again under the fade | The door routine must still be running until the level is gone (I3.6) |
| No alarm when the hero drops to the water floor of a guard room | That volume asks for "not the first tick" (I3.8) |
| A lift or plate does nothing after a visit to another world | Same as the first rows: first tick lost or never reset (I3.1) |
| The enemies of the old level freeze at the request | They act for 7 more passes (I3.6) |
| Scenes are one tick short or long | 0.7 s is 41 ticks, not 42; 3.6 s is 215, not 216 (I5) |

### I7. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | Any outdoor pack with an arrival step, a control thread made by the start routine, a trigger over the landing record, and an Update | load it by a script request | order of first steps: arrival, trigger, control thread, all in one pass; Update in the next pass |
| 2 | Any script request for an outdoor load at pass 0 | count script steps of the old level after pass 0 | 7; the new world is current at the end of pass 7 |
| 3 | As 2, a second request for another world in pass 3 | wait | the second world is loaded, still at the end of pass 7 |
| 4 | No outdoor world loaded, request in pass 0 | wait | taken at the end of pass 0 |
| 5 | 1363, 106 on, hero in the west box, Hamaul moved away from his place | into the Food shop and out again | hero at record 5; the west box gives a first tick; the set is emptied and read again; Hamaul at his first place |
| 6 | 1353, 104 on, Rogin's set present, hero at record 1 | into the Armourer and out | no box gives a tick; the set is not read again; each person stands where he stood when the hero went in, free and in his default behaviour |
| 7 | A trigger the hero has touched, he is outside, the world is left on foot | come back on foot to a point inside | state 3 for as long as he stays; the routine for state 1 does not act; out for 2 ticks and in again: state 1. With a contact that was at 1 or 2 when he left the volume, 3 ticks are needed |
| 8 | The same, never touched before | the same | state 1 on the first contact |
| 9 | The same trigger, fresh load with the landing point inside | load | state 1 on the first contact |
| 10 | 1393, rooms active, the guard of room 0 killed | enter the room's entry box | after the entry plate has gone down (43 ticks) the guard is taken away and set at his home; he is there and alive |
| 11 | 1393, rooms active, the room calm, its drawbridge open | walk into the alarm slab and stay | nothing on the first tick; on the second the alarm sounds, guards hostile, the eye opens, the drawbridge is shut; no second alarm sound until the entry box has made the room calm again |
| 12 | An enemy in the dying state, seen by at least one world step | script frees it | it stands up; "is it dead?" still says yes |
| 13 | As 12 | script activates it by number after taking it away | alive; the answer is no |
| 14 | A townsperson with running AI | in one tick: walk to A, then walk and turn to B | walks to B, does not turn |
| 15 | The same | tick 0: walk to A with wait; tick 10: walk to B | goes to B from where he is; the first caller goes on when B is reached |
| 16 | A character walking to A | place him at C | he is at C and walks on to A |
| 17 | Thread waits for Tor's clip of 100 ticks | at tick 20 change to Roberta | the thread stands still during the change and goes on in the first script step after it |
| 18 | Swap mode locked, Tor selected | one tick: free, switch to Roberta, locked, place the hero on record r | Roberta selected, standing at r; the player cannot change back |
| 19 | 1371, bout, Tor selected, both alive | Tor falls | Roberta selected; no change possible; no game over |
| 20 | After 19 | Roberta falls | death clip loops; loss scene; 1350 with result -1; both heroes at full health |
| 21 | 1371, bout, one hero left | last fighter and last hero go down in the same tick | lost |
| 22 | 1371, bout | last fighter dead; last hero falls 30 ticks later | won; result 1; back in 1350 both heroes at full health |
| 23 | After 22, talk closed, hero at record 6 | walk more than 100 units away and come back to Sevaric; then press Square | no greeting; Square asks with line 20 (line 4 without a question if 600 is on) |
| 24 | Two routines, line A with wait, 10 ticks later line B with wait | close the box | A was replaced by B; both routines go on in the same tick |
| 25 | Routine 1 plays shot X with wait; routine 2 plays shot Y 10 ticks later | wait | the picture jumps to Y; both waits end with Y |
| 26 | Hero with 0 health in the death clip | script camera starts | he leaves the death clip; no game over; health 0 |
| 27 | 1432, Roberta's phase, first turns over, one helper lured 10 units from his record and killed | wait | 480 ticks after the thread sees it he stands where he died, alive, not at record 4 |
| 28 | A script asks for a control place when all are taken | - | nothing runs, no message; the calling routine goes on |
| 29 | Wait 0.7 s in a thread at tick 100 | - | goes on at tick 141 |
| 30 | An interior left; the outdoor script starts a shot in the first pass | wait until the hub is read | the shot is cut, normal camera, hero free, together with the fade-in |
| 31 | 1397, plate 11 solved, archer 5 lured 20 units from record 77 and killed | wait | 300 to 310 ticks later, if the thread is not busy with another archer, he stands where he died |
| 32 | 1353, 104 on, hero in the north box, people there | up the ramp at (136, -70.4), into the hub, down the same ramp | back in the district at the foot; trigger 7 stays at 3; no set is read |
| 33 | One ordinary enemy left, a script that counts the dead each tick | the hero's blow kills it in pass n | the script counts it from pass n + 1 on |
| 34 | A movie, then a load, new level without a fade of its own | watch the first pictures | seen at once, no fade-in |

### I8. Open points

- How the picture looks in the moments after the result talk of 1350 has opened: clear behind the box, then one short black (I4). It follows from the order of the steps. Default: as I4 says.

## Part J. What surrounds the places of Act 4: people, talk, shops, things, journal, music, light

### J0. Scope and how to read this

This part gives the people and furnishings of every pack of Altador. It does not repeat:

- doors, landing places, minion lists, the boxes that bring people in and floor Motes: part C, sections C10 to C15, and for the Money District part E, section E3;
- the hall's people and scenes: part C, sections C3 to C9;
- the Coliseum rounds: part A; the Treasury, Sewer Shrine, Park Shrine and Heroes Rest: their own parts;
- the last fight and the garden guests: part B, sections B3 to B10.

Conventions. Places are (x, z), or (x, y, z) where height matters. Yaw is in degrees: 0 looks along +z, 90 along +x. "Line n" is entry n of the pack's own message list. "A, B, C in turn" means one line per talk, then A again. Flags are story bits. A pointer such as C8, E5.4 or G3 means that section of the part with that letter. Confidence is High unless a line says otherwise.

General rules used here: SPEC-0022, Conversations (talk start and end); SPEC-0056, Route step and Route table (walkers); SPEC-0006, Zone records (tint); SPEC-0009, Area to music row (music); SPEC-0021, Pickup dispatch and the luck gate; SPEC-0025, Save points; SPEC-0049, Quest rows and Side-quest steps; SPEC-0059, Prize wheel (section 2), delivery tasks (section 7), arena ladder (section 8).

### J1. What each story flag changes round about

| Flag comes on | Where it is set | People | Things and doors | Tint | Music |
| --- | --- | --- | --- | --- | --- |
| 332, 333, 95, 99, 101, 103, 105 | end of Act 3; first hall load | all four districts hostile | shop doors answer with line 0 | dark in the districts, hub clouds shown | dark tunes start for keys 9, 10 and 11 of J9 |
| 334 | mosaic | none | hall exit open | - | - |
| 100 Gladiator | Coliseum | Arena friendly: Sevaric, Bremner, six walkers | Smithy and Magic shop open | Arena and Coliseum tint ends | Money, Treasury and Library turn bright |
| 102 Treasurer | Treasury | Money friendly: Pedaleus, Dolon, then Claudius and Centurius, or Tilbar and Adale; Library people | Potion and Mote shops open, wheel works | Money tint ends | Park and Park Shrine turn bright |
| 104 Rogue | Sewer Shrine | Bazaar friendly: Windsor, Feyara, Timon, Lucius, Porthos, then Rogin and Zethus, or Hipponous and Vitellius | Armourer opens, both stalls have goods | Bazaar tint ends | Bazaar and Sewer Shrine turn bright |
| 106 Petpet Handler | Park Shrine | Park friendly: six people, by place | Food, Negg and Potion shops open | Park and Park Shrine tint ends | nothing |
| 688 to 691 | the statue shots of the hall | 690 and 688 each end one of the two worries of the Bazaar people; 689 and 691 change nobody | - | - | - |
| 96, 335 | hall load with all four legends awake | four legends and King Altador stand in the hall | - | - | - |
| 336, 97 | sword scene | - | the west passage opens | - | - |
| 337, 98 | Heroes Rest | Jerdana stands in the hall too, lines change | - | - | - |
| 338 | orb scene | hall lines change once more | the ring to the last fight works | - | - |
| 94 | last fight won | garden guests | garden doors shut (line 176) | - | the garden plays its plain tune |

The change of a district's people is decided when the district is loaded, not in the tick of the flag. Tint and music follow the flag at once.

### J2. Arena District, pack 1350

**With 100 off:** no people. One wild petpet of kind 1 at (-362.3, -416.9), roaming 10, and one of kind 6 at (0, -304), roaming 20. **With 100 on:** one wild petpet of kind 6 at (-368.1, -400.0), roaming 20 (kinds, feeding and what each does for the hero: SPEC-0047), and these people:

| Who | Place, yaw | What he does |
| --- | --- | --- |
| Sevaric, arena master | (0, -342), 0 | stands before the Coliseum door |
| Bremner, food stall | (-209.5, -387.8), 291 | stands |
| Cestius | (192, -304), 46 | walks a round |
| Gyrtias | (-185.1, -423.3), 44 | walks a round |
| Talos | (323.5, -393.9), 224 | walks a round |
| Tharius the Sage | (108.3, -300.7), 225 | walks a round |
| Nicodromos | (-94.3, -229.6), 225 | walks a round |
| Tullus | (-210.5, -457.3), 316 | walks a round |

The rounds never end. Areas crossed: Cestius the east side from (166, -249) to (79, -356), (205, -468) and (248, -409); Gyrtias the west side from (-145, -383) by (-98, -333) to (-246, -402); Talos the south-east from (285, -416) to (95, -534); Tharius the middle, from (7, -326) north to (0, -210) and by (-125, -283) back; Nicodromos the north-west, (-161, -310) to (-144, -222); Tullus the west, (-251, -397) to (-116, -497). Each route as stored ends with the next walker's first points; walk them as stored (SPEC-0056, Route table).

**Sevaric.** Within 15 of him, once: a greeting. Going more than 100 away only arms it again; the greeting itself always waits for the 15. Both volumes stand round (0, -342) and exist only when 100 was on at the load. A question comes up at once on Square, before any conversation begins, so he does not turn to the hero for it.

| Highest of flags 595 to 600 that is on | Greeting | Question on Square | Yes | No | Prize if won | Loss |
| --- | --- | --- | --- | --- | --- | --- |
| none | 11, 12 in turn | 19 | 27 | 33 | 500 NP (line 38) | line 43 |
| 595 | 9, 10 in turn | 18 | 26 | 32 | 500 NP (38) | 43 |
| 596 | 8 | 17 | 25 | 31 | 750 NP (37) | 42 |
| 597 | 7 | 16 | 24 | 30 | 1000 NP (36) | 41 |
| 598 | 6 | 15 | 23 | 29 | 1500 NP (35) | 40 |
| 599 | 5 | 14 | 22 | 28 | 2000 NP (34) | 39 |
| 600 | 4 | no question, line 13 | - | - | - | - |

Each win also gives two Ergyfruit and sets the next flag, 596 to 600. A loss sets 595 and costs nothing. The result line comes by itself on the return, once, and nothing follows it. On every return from a round **both heroes are filled up completely**. The way back is in part A.

**The first win is a present.** Stepping onto the dais after Torakar has woken takes the hero home with "won" as well (part A). So the first meeting is usually line 38 at once: 500 NP, two Ergyfruit, 596 on, no greeting. The rows "none" and "595" of the table are met only by a hero who left the Coliseum by the arena door instead.

**The result is remembered** until the Arena District is loaded afresh. A visit to one of its shops keeps it, and so does a walk up to the plateau and back, as long as no other district has taken its place in memory meanwhile. Coming back through a story door drops it. While it is remembered:

- there is **no greeting at all**, however far the hero goes;
- Square does not ask the question of the table:

| Remembered | Flag 600 | Square gives |
| --- | --- | --- |
| won | off | line 20 as a Yes or No question |
| won | on | line 4, no question |
| lost | off | line 21 as a Yes or No question |

Yes and No to line 20 or 21 give the lines of the table, by the flags as they stand now, and Yes starts the next round.

**Bremner** talks by the same flags: 600: 70, 71, 72 in turn; 599: 67, 68, 69; 598: 65, 66; 597: 63, 64; else 61, 62.

**The six walkers.** Let N be the number of flags 596 to 600 that are on. Each talk draws a whole number 1 to 6. If it is below N, he speaks of the arena; else he uses his ordinary three lines in turn. So N = 0 or 1: never; 2: 1 in 6; 3: 2 in 6; 4: 3 in 6; 5: 4 in 6. Arena lines and ordinary lines share **one step counter** per walker, so the first line heard from a set need not be its first.

| Walker | First line b |
| --- | --- |
| Cestius | 73 |
| Gyrtias | 90 |
| Nicodromos | 107 |
| Talos | 124 |
| Tharius | 141 |
| Tullus | 158 |

| Highest win flag | Arena line |
| --- | --- |
| 597 | b + 1 |
| 598 | b + 2 |
| 599 | b + 3, b + 4 in turn |
| 600 | b + 5, b + 6, b + 7 in turn |

Ordinary: b + 14, b + 15, b + 16. Line b (one win) can never come, because with one win the draw cannot be below 1. Lines b + 8 to b + 13 (hints about the Treasury and the Bazaar) can never come either: the original asks for them only in a case that cannot occur. A rewrite that adds them changes the game.

**Signs** (caption Examine): trigger 3 by the smithy (-296.1, -414.7), line 1; trigger 4 by the food stall (-223.7, -395.3), line 2; trigger 5 by the magic shop (272.2, -386.6), line 3. Each is a box of about 4.7 by 3.6 on the ground and 4.0 high; those of triggers 4 and 5 are turned 45 degrees, that of trigger 3 only 7 (High).

**Things.** Food at Bremner's stall: Red Juppie 25, Chokato 60, Purple Juppie 20, Starberry 40, near (-207, -391). It belongs to the pack itself, so it can be bought in the dark time too, with nobody there. A free Chokato lies at (-269.1, 0.5, -355.8) both before and after 100: the hostile set and the friendly set each place one at the same spot (High). No save keeps a mark for a placed item that was taken, and a Chokato has no carry limit. So the player can take both in one game, and each lies there again whenever its set is loaded afresh (High, from the item rules of SPEC-0021 and SPEC-0025). 41 pots, 31 of them with the common pot drop and 10 empty. Digs: J8. Save point (0, 1.57, -277.12).

### J3. Bazaar District, pack 1353

**With 104 off:** no people. **Always:** a wild petpet of kind 0 at (403.6, -114.9). **With 104 on:**

| Who | When | Place, yaw | What he does |
| --- | --- | --- | --- |
| Windsor (Altadorian Trove) | always | (360.5, -2.7, -113.9), 149 | stands |
| Feyara (Curious Aisha) | always | (450.4, -3.2, -88.9), 309 | stands |
| Timon | always | (431.0, 12.8), 316 | round: west along z about 22 to (191, -16), (136, -80), back by (262, -118) |
| Lucius | always | (500.9, 54.8), 15 | round: ring by (490, 87) and (463, 67), then (437, 12), up to (507, -59) and (572, -17), 8 up |
| Porthos | always | (329.9, 22.4), 252 | round: (248, 0), (193, 39), (295, 153), (409, 37) |
| Rogin the Wretched | box 7 | (217.4, -192.7), 45 | round: (289, -134), (371, -215), (304, -280), (455, -292), back |
| Zethus | box 7 | (516.8, -2.7, -83.8), 225 | round: (373, -217), (281, -176), (350, -240), (438, -146), (508, -77) |
| Hipponous | box 8 | (348.8, 202.5), 225 | round: (300, 153), (416, 37), (461, 82), (441, 107) |
| Vitellius | box 8 | (348.5, 207.9), 134 | round: (419, 139), (478, 197), (361, 317), (275, 230) |

Boxes 7 and 8 are in part C, section C12.3. Every fresh entry of a box empties the second place and loads its set, **even when that set is already there**: the two people of the box then stand at their first places again.

**Talk.** The people do not always worry; each talk draws. Worry A (the Park) is open while 690 is off, worry B (the Arena) while 688 is off, so a worry closes only when its statue shot has been seen in the hall. For the six residents below each talk makes one draw per open worry, 1 in 3 each. A hit on A shows set A; else a hit on B shows set B; else the ordinary set.

| Open | Set A | Set B | Ordinary |
| --- | --- | --- | --- |
| both | 3/9 | 2/9 | 4/9 |
| A only | 1/3 | - | 2/3 |
| B only | - | 1/3 | 2/3 |
| none | - | - | always |

Each set has three lines in turn, but **all three sets share one step counter**, so the first line heard from a set need not be its first.

| Resident | Set A | Set B | Ordinary |
| --- | --- | --- | --- |
| Hipponous | 26 to 28 | 29 to 31 | 32 to 34 |
| Lucius | 35 to 37 | 38 to 40 | 41 to 43 |
| Porthos | 44 to 46 | 47 to 49 | 50 to 52 |
| Timon | 69 to 71 | 72 to 74 | 75 to 77 |
| Vitellius | 78 to 80 | 81 to 83 | 84 to 86 |
| Zethus | 87 to 89 | 90 to 92 | 93 to 95 |

Rogin has his own talk. Feyara: 8, 9, 10 in turn with 688 **and** 690 on, else 11, 12, 13. Windsor: 20 to 22 with both, else 23 to 25. Lines 4 to 7 and 14 to 19 are never shown.

**Rogin.** First test: 612 on and 686 off (his parcel). Then the parcel goes, 686 comes on, and line 53 gives a Starlight Potion. Otherwise line 54 on the first talk of a load, and then he offers maps one after another, on one talk each. A map held at the moment of the talk is passed over, and the next one is offered at once:

| Map | Price | Question | Yes | No |
| --- | --- | --- | --- | --- |
| 36 | 200 | 55 | 62 | 65 |
| 40 | 200 | 56 | 63 | 66 |
| 38 | 300 | 57 | 64 | 67 |

Yes with too little money: line 68, nothing taken. Every answer, also No and Yes without the money, moves on to the next map. After the third comes line 58 on a talk of its own, then the first map again (line 54 does not come back). With all three held every talk is line 58. Lines 59 to 61 are never shown.

**Goods.** Feyara: Four-Leaf Clover 400, Potion of Meerca Speed 500, Starlight Potion 300, Treasure Map 41 for 260. Windsor: Legendary Shield 2500, Treasure Map 39 for 210, Potion of Power 400, Nova Mote 400. With 104 off none of it is there.

**Signs:** middles of the boxes: trigger 6 (429.3, -90.9) line 1 Curious Aisha; trigger 5 (362.7, -129.8) line 2 Altadorian Trove; trigger 4 (212.6, -39.2) line 3 Armoury. Each box is 7.0 wide, 3.8 deep and 4.7 high; 5 and 6 are turned by 45 degrees, 4 stands with its width along z (High). Save points (181.88, 0.86, 0.51) and (249.59, 0.86, -208.70).

### J4. Money District, pack 1358

**With 102 off:** no people. **Always:** a wild petpet of kind 7 at (-527.0, -84.9). **With 102 on:** one of kind 1 at (-479.9, -207.9), roaming 20, and:

| Who | When | Place, yaw | What he does |
| --- | --- | --- | --- |
| Pedaleus | always | (-396.0, 11.9), 0 | round: (-403, 150), (-386, 169), (-272, 55), (-317, 0), (-390, 3) |
| Dolon | always | (-515.3, 6.9, 12.0), 91 | round on the raised road: (-393, 0), (-389, -149), (-336, -103), (-336, -7), (-516, -13) |
| Claudius | box 3 | (-431.0, 340.0), 135 | round: (-354, 280), (-267, 224), (-290, 192), (-240, 129) and back |
| Centurius | box 3 | (-438.2, -223.7), 135 | round: (-344, -318), (-442, -243), (-331, -106), (-265, -120), (-292, 0), back |
| Postmaster Tilbar | box 4 | (-239.7, 149.9), 225 | stands |
| Adale, wheel host | box 4 | (-229.5, -101.1), 277 | stands |

**The boxes.** Entering a box whose set is already there does nothing here (other than in the Bazaar and the Park).

**Tilbar cannot be talked to in ordinary play.** He stands inside box 3, and box 3 takes him away (part C, section C12.2). So the deliveries cannot be started in the original. The original's choice is to leave them out of reach; a rewrite that wants them keeps the sets of both boxes loaded together. For that case section J4.1 gives the whole quest.

**Residents' talk.** Draws of 1 in 4: set A (the Park) if 105 is on; set B (the city) if 99 is on. A before B, else ordinary. As both flags come on at the first hall load and never go off: A 4/16, B 3/16, ordinary 9/16, for the whole game. **Dolon tests 99 the wrong way round**, so he never uses set B: A 1/4, ordinary 3/4. Flag 603 would add one more draw for B, but no script of the game sets it. One step counter per person for all three sets, as in the Bazaar.

| Resident | Set A | Set B | Ordinary |
| --- | --- | --- | --- |
| Centurius | 39 to 41 | 42 to 44 (44 is an empty text) | 45 to 47 |
| Claudius | 51 to 53 | 54 to 56 | 57 to 59 |
| Dolon | 63 to 65 | 66 to 68, never | 69 to 71 |
| Pedaleus | 75 to 77 | 78 to 80 | 81 to 83 |

**Adale.** Within 15: line 87, the next time 88, then silent; more than 100 away re-arms the call. On Square: 90, 91, 92 in turn. The wheel (caption Spin Wheel) at (-231.8, -107.8) costs 100 NP, line 109 when too poor, and pays 140, 180, 250, 400 or 700 NP by the round reached. Rules: SPEC-0059, section 2.

**Signs:** trigger 5 by the Mote shop, (-357.8, 305.7), line 2; the box of trigger 6, (-236.9, 141.8), does nothing; trigger 7 by the Potion shop, (-302.7, 97.6), line 4.

**Things.** Starry Negg on the Treasury slab (-526.0, 29.9, 10.5); Speckled Neggs at (-384.7, -343.0), (-531.1, 89.8) and (-418.9, 303.0); 48 pots, 40 of them with a drop and 8 empty. Save point (-526.35, 30.42, -9.81), reached by the raised road only.

#### J4.1 The deliveries, for a rewrite that lets Tilbar be reached

Rules by the original's script, High. None of this is seen in ordinary play of the original. The rules of SPEC-0059, section 7 are the same.

**What Tilbar does on Square.** The first case that fits:

| Case | What happens |
| --- | --- |
| 1. 604 off | 604 comes on; line 32; no offer on this talk |
| 2. a task is open (its task flag on, its done flag off) | its reminder, line 4 + k for task k |
| 3. else | the draw below |

**The draw.** Make a list, in the order of the table, of the tasks that are not done and whose district flag is on. Task 1 needs no flag, so it is always on the list. Let n be the length. Draw a whole number r from 1 to n, each equally likely, and take entry r **counted from 0**. So entry 0, which is task 1, is never taken, and r = n takes nothing.

- r = n: no question; at once a refusal, one of lines 29, 30, 31 with 1 in 3 each. Nothing changes.
- otherwise: the Yes or No question 12 + k. It opens before the conversation begins, so he turns to the hero only for the line that follows.
- Yes: the task flag comes on, and line 20 + k gives one Strange Package (item 33) with the usual notice.
- No: one of lines 29, 30, 31 as above. Nothing is lost; the next talk draws again.

An offer comes with chance (n - 1)/n; each task on the list except task 1 has chance 1/n. When tasks 2 to 8 are done, n is 1 and every talk is a refusal, for ever: there is no closing line.

| Task k | Task flag | Done flag | On the list with | Question, Yes, reminder | Receiver | Thank-you line | Gift |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 605 | 679 | always | 13, 21, 5: never shown | Cerilith, 1421 | 13, never | Nova Mote, never |
| 2 | 606 | 680 | always | 14, 22, 6 | Symond, 1417 | 10 | Potion of Meerca Speed |
| 3 | 607 | 681 | 100 | 15, 23, 7 | Magnar, 1407 | 14 | Lava Mote |
| 4 | 608 | 682 | 100 | 16, 24, 8 | Kalima, 1419 | 13 | Sun Mote |
| 5 | 609 | 683 | 106 | 17, 25, 9 | Negg-Tender, 1423 | 7 | Silver Negg |
| 6 | 610 | 684 | 106 | 18, 26, 10 | Bernard, 1425 | 10 | Potion of Power |
| 7 | 611 | 685 | 104 | 19, 27, 11 | Tharbad, 1405 | 14 | Shadow Mote |
| 8 | 612 | 686 | 104 | 20, 28, 12 | Rogin, 1353, box 7 | 53 | Starlight Potion |

**Handing over.** Square at the receiver while the task flag is on and the done flag is off. This test comes before all other talk of that person. In order: every Strange Package leaves the hero; the done flag comes on; the thank-you line is shown, and **the line itself gives the gift**, one piece, once. The script does not look whether the hero holds the package. No Neopoints are paid. The next talk with that person is ordinary.

**Limits.** One task at a time. No time limit. A task cannot fail, be given back or be offered twice. The district flag of a task is the same flag that opens the receiver's shop door, so the way is always open. The receivers stand at the places given in J8 and J3.

**What is saved.** Flags 604 to 612 and 679 to 686, and the package among the hero's items. A save in the middle of a task goes on with the reminder. Nothing of the draw is saved.

**Journal.** The rows of the deliveries never show, since 604 is their done flag and comes on first (J7). A rewrite that wants rows must tick each off by its own done flag; that is a change.

### J5. Park District, pack 1363

**Always:** four Mortogs (part D). **With 106 on** nobody else until a box is entered:

| Who | Box | Place, yaw | What he does |
| --- | --- | --- | --- |
| Valerian | 8 | (-164.6, 437.9), 147 | walks to (-51, 410), (69, 406), (124, 465), (197, 421), (189, 379), **and back the same way** |
| Hamaul | 6 | (-313.8, 419.8), 220 | walks to (-327, 392), (-270, 384), (-193, 326), (-209, 272), (-129, 224), and back the same way |
| Detheda | 6 | (-352.3, 400.1), 198 | wanders within 5 of her place |
| Gelon | 7 | (267.6, 409.1), 136 | round: (323, 354), (235, 320), (159, 248), (64, 181), about the ring at (112, 174), and back by (225, 324) |
| Rizon, child | 7 | (201.3, 312.5), 247 | wanders within 5 |
| Eryx, child | 7 | (187.6, 296.5), 33 | wanders within 5 |

There is one place for the three sets. Every fresh entry of a box empties it and loads the set of the box, even when that set is already there; the people then start at their first places again.

**Talk.** Each talk makes two draws of 1 in 3: set A (the Money District) as 101 is on, set B (the Bazaar) as 103 is on. A before B: 3/9, 2/9, ordinary 4/9, for the whole game, whatever has been freed. One step counter per person for all sets.

| Resident | Set A | Set B | Ordinary |
| --- | --- | --- | --- |
| Eryx | 3 to 5 | 6 to 8 | 9 to 11 |
| Rizon | 12 to 14 | 15 to 17 | 18 to 20 |
| Detheda | 21 to 23 | 24 to 26 | 27 to 29 |
| Gelon | 30 to 32 | 33 to 35 | 36 to 38 |
| Hamaul | 39 to 41 | 42 to 44 | 45 to 47 |
| Valerian | 48 to 50 | 51 to 53 | 54 to 56 |

**Signs:** trigger 4 by the Food shop (-123, 210) and trigger 5 by the Potion shop (323, 403); lines 1 and 2. The lever (caption Open) is in part C, section C12.4.

**Things.** Wild Wartroot (0, 3.7, 388.4), free; element-sealed chest (55.9, 512.9) with 1487 NP, but 3 in 10 times 400 to 1000 NP instead (the common chest group draws first; SPEC-0021). 47 pots, 41 of them with the common pot drop and 6 empty. No save point. Two slanting patches at a flat roof near (220, 343), top 10.28, are bounce pads (SPEC-0033, Behavior 10): about (231, 354) and (209, 332), height 7.2 to 8.9. A hero who lands on one from the air is thrown up some 7.7 units. Nothing to collect lies there, and no step of the story needs them (High for the places). The way up: beside the second pad stands a round stone about 3.8 across, centre (203.2, 334.9), top 4.49. That is 4.2 above the ground, so the hero can pull himself onto it. From there an ordinary jump (3.2 high) reaches the low side of the pad (7.2), and the bounce carries him over the roof's edge (Medium-High: computed from floor, walls and jump heights, not played). The way goes on from there, marked by the seven white star glints of J10.2: over the flat roof to the other pad; from it to the awning, top 10.4, round (239, 365); up the sloping roof behind it, 11 to 16; to the flat ridge at 22.7 round (236, 376); and onto the long wall, top 23.5, at (229, 383). It ends there with no reward (Medium-High, computed the same way).

### J6. Hall, Library, shrines and the hub

**Hall 1411.** Places and lines are in part C, sections C3 and C4. In short: nobody until all four legends are awake; then four legends and King Altador (at (-76.1, 136.8, 48.1), yaw 90); after 337 all six stand in a ring in the west half, Jerdana at (-43.9, 42.2), Altador at (-44.1, 54.3). Three lines in turn each, and other three after 337 and after 338. Idle gestures every 8 to 12 s. A **second Sorcerer's Wand** (item 116) lies free at (55.4, 166.3, 47.8). Sealed chest at (81.6, 159.6, 48.0). Save point (-59.64, 130.49, 14.64).

**Library 1414.** With 102 off: 2 Artillery, 2 Warriors, 2 Archers. A wild petpet of kind 3 at (52, 11, 40) always. With 102 on, a second one of kind 3 at (-73.8, 0, 1.7) and:

| Who | Place, yaw | What he does | Lines |
| --- | --- | --- | --- |
| Librarian Luckett | (53.0, -13.8), 0 | wanders, range 80 | 0 once, then 1 to 5 in turn (books, legends) |
| Balbinus | (-84.0, 11, -58.7), 180 | walks between three spots of the same shelf, x -84 to -75 | 9, 10, 11 in turn |
| Farrah | (-83.5, 11, 59.6), 0 | four spots, x -86 to -73 | 12, 13, 14 in turn |
| Alastor | (83.6, 0, 59.2), 0 | five spots, x 73 to 87 | 6, 7, 8 in turn |

The minions of the dark Library: 3 s after their load the two Artillery are shown; each fights once it has noticed the hero (part E, E4).

The three readers stand and gesture 5 to 7 s, and change their spot every 8 to 12 s. They do not turn to the hero when he talks to them; Luckett does. The name plate shows "Balbinius" (spelling of the disc). The Library has 14 books to read ("Read Book", Square), with 102 off or on: places and numbers in part E, E4. It has no chest, no pots, no save point. Both doors show Enter and test nothing.

**The other inner packs have nobody to talk to in play.** What lies there:

| Pack | Save points | Chests | Other |
| --- | --- | --- | --- |
| 1371 Coliseum | none | sealed (39.3, -17.2, 43.0) | 43 pots, 39 of them with a drop; exit door locked with line 2 while 100 is off; Sevaric stands at (5.6, 21.1, -32.5) during his rounds |
| 1369 Secret Sewers | none | plain (-16.4, 7.4, -154.7), Red Negg; sealed (-162.5, 1.4, -85.3) | 16 loose coins of 1 NP; 12 pots; lever (caption Use) with one camera shot |
| 1392 | none | sealed (-66.3, -58.3, -474.6); plain (56.8, 15.2, -174.2), one roll of the common chest group as well | 129 pots, 88 of them with a drop |
| 1395, 1396, 1393, 1394 | (-69.23, 8.01, -526.01); (-19.09, 7.87, -1132.32); (-15.69, 7.99, -860.98); (-57.17, 0.12, -1603.24) | none | - |
| 1397 Treasury | (256.08, 1.67, 0); (377.73, -35.32, 9.94) | sealed (110.8, 16.9, -116.4) | 74 pots, 50 of them with a drop and 24 empty; 21 coins of 100 NP at the second wheel lever and 12 at the awakening (part E) |
| 1398 Park Shrine | (0, -2.19, 741); (0, 0.81, 485.26) | sealed (84.1, -3.0, 743.4) | no pots: nothing but the chest's seal can be broken. The pack holds 24 drop records without any pot to use them; they never give anything (High) |
| 1391 Heroes Rest | none | none | lift down to 1382 |
| 1381 Heroes Rest | (25.74, 0.82, -67.61) | none | - |
| 1382 temple | none | sealed (202.5, -212.9, 164.5) | 45 pots, all in the six rooms: 24 can give something, 21 never do; the middle is an open pit with a deadly floor until the six switches have closed it (part G, G6) |
| 1370 hub, 1432 last arena | none | none | nothing to pick up, nobody |

The place given for a chest in this part is the spot before it, where the hero stands and faces it. The body of a sealed chest is 2.5 units further on; other parts give that point.

Sealed chests open only for a weapon Mote of the right element (caption Need To Equip Proper Mote); their content is one roll of the common chest group unless a fixed sum is given. The element of each seal (High): Park District 1363 Water; Hall 1411 Lava; Coliseum 1371 Wind; Secret Sewers 1369 Sun; 1392 Rock; Treasury 1397 Sun; Park Shrine 1398 Shadow; temple 1382 Lava. The weaker Mote of the same element does it too (for Lava the Fire Mote, for Water the Bubble Mote, and so on), and a Nova or Supernova Mote opens every one. Which items are of which element: SPEC-0021, Motes and elements.

### J7. Journal

Rows appear on their first flag and are ticked off by the second. Titles: SPEC-0049, Quest rows.

| Opens | Ticked off | Task | Seen by the player |
| --- | --- | --- | --- |
| 331 | 338 | find Jerdana's Orb | through the whole act |
| 333 | 334 | where are we | from the first hall load to the mosaic |
| 334 | 335 | awaken the legends | until the first hall visit after the fourth legend |
| 336 | 337 | awaken Jerdana | from the sword to Heroes Rest |
| 340 | 341 | Gladiator, find the entrance | opens only by reading his plaque in the hall; **never ticked off** |
| 341 | 342 | Gladiator, enter and fight | **never appears** |
| 342, 343, 344 | 343, 344, 345 | Gladiator, waves and waking him | during the Coliseum |
| 347 | 348 | Treasurer, entrance | plaque; ticked off by the Treasury's upper door |
| 348 | 349 | Treasurer, wake him | - |
| 351 | 352 | Rogue, entrance | plaque; **never ticked off** |
| 352 | 353 | Rogue, wake him | **never appears** |
| 354 | 355 | Petpet Handler, entrance | plaque; ticked off by the load of the Park Shrine |
| 355 | 356 | Petpet Handler, wake her | - |
| 358 | 364 | chase the Darkest Faerie | both flags come at the same load, so it is never seen open |
| 364 | 365 | use the orb | the last fight |
| 605 to 612 | 604 | the eight deliveries | **never appear**: 604 is on before any of them |

Flags 341 and 352 are set by no script in play. Skipping a plaque only leaves its row out; nothing else depends on 340, 347, 351 or 354. The plaques: trigger 7 sets 340, 15 sets 347, 11 sets 351, 5 sets 354. An entrance row whose end flag comes on before the plaque is read is listed as done.

**On the map page** (SPEC-0051). Of all these rows only one can show a marker in play: the Gladiator's entrance (340), at (0, -349) on the map of the Arena District. As 341 never comes, it **stays there for the rest of the game** once the plaque was read. The eight deliveries have markers too, but never open. All other rows name no map area, or have no marker by their kind (the Coliseum rows). High.

The line "Treasures: n of m" counts chests and digs. The m of each area of Act 4: Hall of Heroes 1, Secret Sewers 2, Coliseum 1, Treasury 1, Arena District 2, Bazaar District 2, Money District 2, Park District 5 (four digs and the sealed chest), Park Shrine 1; Sewer Shrine 2 for pack 1392 and no line in 1393 to 1396; Heroes Rest 1 for the temple 1382 and no line in 1381; no line for the hub and the gardens. Packs 1391, 1414, 1432 and the eight shops have no map area of their own: there the map does not open. (A level script can lend such a pack an area until the next transition world is loaded, but no level of Act 4 does; SPEC-0051.) High.

### J8. Shops, maps and digs

**Rules common to the eight shops.** The keeper stands there only when the district's flag is on; the door needs it as well. The greeting comes once per entry. The keeper has a pair of greeting lines and picks by a pair of flags; his counters start afresh at every entry, so only the first line of the pair is ever heard. A parcel is tested before the ordinary talk. Buying: SPEC-0022, G8, and SPEC-0050, sections 3 and 10.

| Pack | Keeper: place, yaw | Flag pair | Greeting: pair on / else | Talk: pair on / else | Parcel line |
| --- | --- | --- | --- | --- | --- |
| 1405 Armourer | Tharbad (-7.2, -0.9), 60 | 100, 106 | 0 / 2 | 8 to 10 / 11 to 13 | 14 |
| 1407 Smithy | Magnar (-4.9, -4.3), 89 | 102, 104 | 0 / 2 | 8 to 10 / 11 to 13 | 14 |
| 1409 Food | Lady Cera (5.3, -13.5), 72 | 102, 104 | none | 0 to 2 / 3 to 5 | none |
| 1409 Food | Chef Kapsis (11.7, -9.0), 302 | 102, 104 | none | 10 to 12 / 13 to 15 | none |
| 1417 Potions | Symond (-8.6, -7.1), 30 | 100, 106 | 0 / 2 | 4 to 6 / 7 to 9 | 10 |
| 1419 Motes | Sorceress Kalima (6.8, -22.7), 358 | 102, 104 | 0 / 2 | 4 to 6 / 7 to 9 | 13 |
| 1421 Motes | Magician Cerilith (3.3, -10.4), 270 | 100, 106 | 0 / 2 | 4 to 6 / 7 to 9 | 13, never |
| 1423 Neggs | Negg-Tender (5.1, 2.0), 308 | 102, 104 | 0 / 3 | 8 to 10 / 11 to 13 | 7 |
| 1425 Potions | Brewer Bernard (17.6, 1.0), 270 | 102, 104 | 0 / 2 | 4 to 6 / 7 to 9 | 10 |

Special talk: Kalima and Cerilith speak a hint, 10 to 12 in turn, on 1 talk in 3; hints and ordinary lines share one step, so after ordinary line 4 the next hint is 11, not 10. In the food house the step goes back to the first line when the flag pair changes. The Negg-Tender's own name is Florin, while his lines are labelled Wisdar, as is the journal; the plate of a talk shows the person's own name (SPEC-0022, Speaker name and colour).

| Pack | Goods and prices (NP) |
| --- | --- |
| 1405 | Altadorian Plate 6000, Legend Robes 5500 |
| 1407 | Razor Sword 4000, Wand of the Ancients 4500 |
| 1409 | Bagguss 50, Ergyfruit 100, Peachpa 150 |
| 1417 | Potion of Revival 150, Unguent of Curing 300, Fyora's Potion 600, Kauvara's Potion 800, Map 42 120 |
| 1419 | Bubble 80, Fog 100, Fire 110, Smoke 120, Light 130, Supernova 750 Motes, Map 43 150 |
| 1421 | Rock 230, Wind 250, Lava 260, Water 270, Sun 280 Motes, Map 44 200 |
| 1423 | Striped Negg 250, Silver Negg 600, Golden Negg 2000, Map 45 250 |
| 1425 | Potion of Revival 100, Dispelling Potion 150, Ointment of Quickness 150, Spyder Juice Elixir 150, Map 37 250 |

The goods of 1423 belong to the room, the others to the keeper's set.

**No keeper asks a special question about a ware.** Lines for it lie on the disc (4 to 7 in 1405 and 1407, 6 in 1423), but the original never shows them: only the ordinary buy question appears (SPEC-0030, the item ask-about records). The later lines of each greeting are never shown either: 1 and 3 in the shops with 0 / 2, and 1, 2, 4 and 5 in 1423.

The keepers gesture from time to time while standing: every 8 to 15 s, Tharbad every 5 to 8 s, Magnar and Kalima every 8 to 14 s.

**Ten digs.** Each needs its map held. The map is not used up: it stays held, and the dig is marked as done, so its icon and journal row go. Walking into the sphere of radius 4 is enough.

| Map | District | Sold by | Dig at | Reward |
| --- | --- | --- | --- | --- |
| 36 | Arena | Rogin 200 | (26.4, -547.7) | Kauvara's Potion |
| 37 | Arena | 1425, 250 | (-31.6, -224.1) | 2256 NP; 3 in 10 instead 400 to 1000 |
| 38 | Money | Rogin 300 | (-385.0, 350.5) | 1676 NP |
| 39 | Money | Windsor 210 | (-376.1, -257.0) | Supernova Mote |
| 40 | Park | Rogin 200 | (-368.4, 411.2) | Supernova Mote |
| 41 | Park | Feyara 260 | (273.1, 446.2) | 1892 NP; 3 in 10 instead 400 to 1000 |
| 42 | Park | 1417, 120 | (-139.0, 276.8) | Fyora's Potion |
| 43 | Park | 1419, 150 | (145.7, 326.4) | Kauvara's Potion |
| 44 | Bazaar | 1421, 200 | (214.2, 157.2) | Supernova Mote |
| 45 | Bazaar | 1423, 250 | (288.6, -256.3) | 3044 NP |

The dig itself: SPEC-0051. The digs do not test the district's flag.

**Loose things: which are sure and which hang on luck.** Some Motes are laid out only when a luck draw at the load of the pack allows it (SPEC-0021, "Pickup dispatch and the luck gate"): with luck 0 **never**, with luck n in trunc(4.1667 n) of 101 loads, each Mote by its own draw. Everything else in the table is laid out without a draw at every load, but a Negg, a thing with a carry limit, or a wand no better than the one held still follows its own rule (SPEC-0021). Goods for sale never hang on luck. High (disc and code). Heights and the ways to the Motes of the districts: part C, C14.

| Pack | Only by luck | Without a draw |
| --- | --- | --- |
| 1350 Arena | Lava (6, -342); Leaf (-203, -259); Rock (116, -153); Shadow (-133, -203) | Fire (-6, -342); Nova (225, -350); Rock (82, -505); Sun (-147, -489); a free Chokato (-269, -356) |
| 1353 Bazaar | Fire (562, -20); Lava (356, -220); Rock (452, -305); Shadow (417, 295); Water (261, 80) | Fog (354, 170); Smoke (207, -39); Supernova (521, -105) |
| 1358 Money | Bubble (-330, 296); Leaf (-451, -262); Water (-218, -123); Wind (-305, 80) | Bubble (-157, 0); Light (-357, 66); Shadow (-429, 270); Starry Negg; three Speckled Neggs |
| 1363 Park | Bubble (107, 465); Fog (-71, 429); Leaf (-130, 505); Rock (-119, 249) | Leaf (103, 388); Water (-75, 292) and (152, 501); Wind (-62, 518); Wild Wartroot |
| 1411 Hall | none | Fire (-10, -56); Smoke (2, 139); Supernova (-97, 48); Sorcerer's Wand; the three mosaic pieces |
| 1369 Secret Sewers | none | 16 coins of 1 NP |
| 1300 garden, after the last fight | Fog (-118, -41); Nova (56, 132); Wind (196, -50) and (-182, -47) | six Bubbles round the fountain (0, -161); Fog (1, 65), (1, 58) and (-4, 62); Light (92, -79) and (-63, -105); Stone of Illumination (40, -16); Faeriewood Stick (-108, -64) |

The Library, the Coliseum, 1392, the Treasury, the Park Shrine, Heroes Rest, the temple, the hub, the last arena and the shops have no loose thing laid out at the load, apart from the goods for sale. Vorsh's shop 1433 has a Sun Mote by luck, but its door stays shut in this act.

### J9. Music and sound

Each pack has a row of three numbers: stream, bank and sound block. Resources: stream + 146, bank + 10, block + 395. In the dark version stream gets + 55 and bank + 67; the block never changes. The dark version plays while the row's key passes and flag 216 is on (it always is by Act 4).

| Pack | Stream, bank, block | Key | Dark version plays |
| --- | --- | --- | --- |
| 1350 Arena | 35, 46, 37 | 8 | always (248 on since Act 3) |
| 1371 Coliseum | 54, 46, 37 | 8 | always |
| 1369 Secret Sewers | 41, 14, none | 8 | always |
| 1391 Heroes Rest | 37, 48, 58 | 8 | always |
| 1358 Money | 39, 50, 42 | 9 | 332 on, 100 off |
| 1397 Treasury | 44, 55, 47 | 9 | same |
| 1414 Library | 27, 50, 42 | 9 | same |
| 1363 Park, 1398 Park Shrine | 40, 51, 43 | 10 | 332 on, 102 off |
| 1353 Bazaar | 36, 47, 38 | 11 | 332 on, 104 off |
| 1392 | 41, 52, 44 | 11 | same |
| 1393 to 1396 | 42, 53, 45 | 11 | same |
| 1411 Hall | 38, 49, 40 | 0 | never |
| 1381; 1382 | 37, 48, 39; 37, 48, 58 | 0 | never |
| 1405 | 35, 47, 37 | 0 | never |
| 1407 | 35, 46, 37 | 0 | never |
| 1409, 1423, 1425 | 36, 51, 38 | 0 | never |
| 1417, 1421 | 36, 50, 38 | 0 | never |
| 1419 | 36, 46, 38 | 0 | never |
| 1432 last arena | 27, 20, keep | 0 | never |
| 1300 garden | 12, 16, 14 | 7 | 92 on, 94 off: plain after the last fight |
| 1370 hub | 54, no tune, no block | 0 | the bank fades to silence over 6 s |

**The music keys are one step behind the tint keys.** Same key numbers, but the districts carry different ones:

| District | Tint key, ends with | Music key, ends with |
| --- | --- | --- |
| Arena | 9, flag 100 | 8, never |
| Money | 10, flag 102 | 9, flag 100 |
| Bazaar | 11, flag 104 | 11, flag 104 |
| Park | 12, flag 106 | 10, flag 102 |

The original has this. Keep it for an exact copy. Going into a shop from the district keeps the music system running; a story door restarts it. The wheel of the Money District plays its own tune (bank offset 64, bank 74) from the first Yes until the game with Adale ends; then the district's tune comes back.

#### J9.1 Placed ambient sounds

How they work: SPEC-0031, Placed sound emitters and Positional volume and pan. In short, with V the area volume (1024 times the Sound-effects gain), d the distance from the listener (5 in front of the camera, not the hero), R the outer and r the inner radius:

- d up to r: full V; between r and R: V x (1 - (d - r)/(R - r)), cut to a whole number; from R on: silent.
- Every loop of this act has the factor 1.0, so V is never cut down by the record.
- On top of that each cue has its own volume, 0 to 127, in the sound block.
- A loop starts on the third tick inside its sphere, and stops when the camera leaves it.

**Everything that can be heard:**

| Pack | Sound, cue | Cue volume | Places, R and r |
| --- | --- | --- | --- |
| 1350 | torch, 0 | 55 | Coliseum door (0, 0, -352.6), 70 and 20; (6.5, 2, -341.8) and (-6.5, 2, -341.8), 15 and 3; smith's side (284.2, 13.3, -379.9), 14 and 2.5; four small ones, 4 and 1.5: (-162.7, -493.1), (-157.8, -488.2), (243.9, -266.6), (234.5, -257.2) |
| 1350 | brazier, 5 | 55 | five small ones, 4 and 1.5: (-326.9, -401.8), (-323.0, -405.7), (-211.7, -403.8), (-193.0, -216.6), (-202.3, -226.0) |
| 1350 | fountain, 6 | 65 | five basins, height 1: (201.5, -420.1), (162.5, -518.9) and (-273.1, -289.9), 55 and 35; (116.1, -349.0), 50 and 30; (-139.0, -343.0), 45 and 25. 16 jets at their rims, height 1.8, R 30 to 41, r 4 or 5 |
| 1353 | torch, 0 | 120 | 23, height 3 to 3.5, 12 and 3.5 |
| 1353 | brazier, 5 | 55 | 25 on the ground, 22 of them under a torch of the row above and three alone at (429.4, 30.1), (415.9, 17.2) and (400.5, 35.7), 8 and 5; three at the fountains, (280, -211), (294, -223) and (252, 69), 20 and 5 |
| 1353 | fountain, 4 | 65 | (141.4, 0), 50 and 30; (249.8, 69.7), 20 and 5; (277.7, -208.2) and (294.8, -225.0), 10 and 5 |
| 1371 | torch, 0 | 55 | 65 along the ways and stands, 12 and 3.4 to 4.5; 8 on the ring of the pit at height 15.6, 13 and 4; 8 spheres under those at height 12.1, heard to 12.6, with R 30 and r 0 |
| 1397 | torch, 0 | 55 | 72 of 16 and 4; 4 of 20 and 5; 5 of 21 and 7 |
| 1411 | fire bowl, 4 | 100 | eight, 30 and 10: (57.0, 171.1, 72.0), (60.1, 170.0, 21.5), (16.0, 157.1, -40.0), (-32.0, 157.1, -40.0), (-71.0, 176.1, 24.0), (-70.3, 175.8, 71.3), (-32.7, 156.9, 135.9), (16.0, 156.0, 135.7) |
| 1405 | brazier, 5 | 55 | (10.6, 2.5), 15 and 7; (-15.5, 2.4), 10 and 5 |
| 1407 | brazier, 5 | 55 | (-8.8, -4.7), 40 and 10 |
| 1423 | torch, 0 | 120 | (3.4, 3.8, 22.7) and (-2.8, 3.8, 22.7), 5 and 1.5 |
| 1300 | fountain, 5 | 55 | (0, 1536.7, -161.3), 75 and 25 |

**Everything else is silent in the original.** The packs hold many more loops, but their cue has no sound in the block of the pack: all 28 of the Money District, all 18 of the Park (fountains, creek and torches), 1392 to 1396, 1398, 1369 (its row takes the block away), 1432, the wind of the Bazaar, the wind, creek, waterfall and torch spheres of the hall, the workshop loop of the Smithy, the Armourer and the Arena, and the other 16 of the garden. Packs 1358, 1363 and 1398 therefore have music and script sounds only. The packs not named have no placed loop.

**Sounds of the scripts in the districts and the hall.** All without a place, at full V:

| Pack | Cue | When |
| --- | --- | --- |
| 1353 | 7, stone turning | while a statue turns |
| 1353 | 8, hatch | when the three statues are right |
| 1358 | 7 and 6 | wheel stopped on a lit field; on a dark field |
| 1363 | 11, switch | while the plate of the gate sinks or rises, under the hero or under Mortogs |
| 1363 | 7, gate opens | only when four Mortogs open it; the gate opens without a sound for the hero's own weight |
| 1363 | 8, gate shuts | when the hero has left the plate |
| 1411 | 6, cage rising | from the start to the end of the block's rise after the mosaic |
| 1411 | 5, beam | started and stopped in one tick at each statue shot, so not heard |

The inner packs' script sounds are told with their scenes in the parts of their places; the cue lists are in SPEC-0009, Script cue ids.

#### J9.2 Places where the music swells

Certain spheres make no sound of their own but raise the adventure level of the music, so that an extra layer of the running tune can be heard near them without any enemy. The rule, with its fall between the inner and the outer radius: SPEC-0009, "Adventure zones". High for the places. Centre, then outer and inner radius:

| Pack | Spheres |
| --- | --- |
| 1350 Arena | (-209.1, 1.9, -400.3), 40 and 15; (286.0, 5.2, -383.5), 50 and 10; (-317.0, 15.1, -395.1), 40 and 10 |
| 1371 Coliseum | (-0.3, 32.7, -41.3), 70 and 15; (40.2, -24.0, 46.8), 30 and 15 |
| 1369 Secret Sewers | (-163.4, 1.9, -86.3), 30 and 10 |
| 1358 Money | (-366.2, 1.2, 326.4), 30 and 7; (-289.8, 1.6, 107.8), 40 and 10; (-345.8, 7.0, -198.4), 80 and 20; (-512.4, 7.0, -1.8), 140 and 50 |
| 1397 Treasury | (80.0, 0, 16.9), 44.6 and 31.2; (341.0, 5.6, 0), 30.8 and 15.8; (515.2, -9.5, 0), 88.4 and 46.8; (385.2, -47.9, -320.7), 68 and 29.2 |
| 1363 Park | (1.0, 5.0, 457.0), 45 and 20; (0, 0.9, 361.7), 80 and 25; (-123.6, 1.8, 231.0), 30 and 7; (-307.6, 1.6, 426.6), 30 and 8 |
| 1398 Park Shrine | (0.3, -3.9, 1210.9), 40 and 10; (0.1, 9.7, 1043.6), 30 and 10; (0, 9.6, 925.6), 55 and 15; (0.3, 9.4, 968.0), 40 and 30; (-22.7, -10.0, 694.8), 65 and 20 |
| 1353 Bazaar | (285.7, 1.4, -218.1), 80 and 20; (360.5, -2.7, -113.9), 30 and 10; (450.4, -3.2, -88.9), 30 and 10; a fourth at (482.5, 2.3, 65.3) has outer radius 0 and is hardly ever met |
| 1392 | (37.4, 19.4, -281.9), 30 and 10; (-59.7, -62.9, -392.2), (46.2, 25.0, -342.5) and (-29.0, 19.4, -218.4), 30 and 15 |
| 1393 | (-53.7, 9.1, -980.8), (-304.2, 10.0, -904.3), (-178.2, 9.1, -904.4), (-89.2, 9.1, -1054.9) and (43.8, 9.1, -1075.1), 20 and 5 |
| 1394 | (-236.6, -2.9, -1407.9), (132.5, -0.5, -1394.1), (-117.1, 2.1, -1575.8) and (24.2, -0.4, -1540.2), 100 and 10 |
| 1411 Hall | (40.0, 129.1, 48.0), 20 and 10 |
| 1381 Heroes Rest | (-110.5, 44.2, -66.3), (0, 44.5, -121.5), (103.4, 44.5, -60.8), (103.4, 44.5, 60.3), (0.4, 44.5, 120.7) and (-107.3, 44.5, 58.2), 60 and 40 |
| 1382 temple | (-143.9, -212.6, 175.8), 50 and 10; (-286.6, -213.2, -72.8), (-152.6, -212.4, -337.1), (119.4, -212.6, -279.8), (238.2, -213.4, -72.8) and (69.4, -391.4, 411.0), 40 and 10 |
| 1300 garden | (-209.6, 1543.5, 0.5) and (163.3, 1538.5, -84.0), 100 and 40; (-135.6, 1543.1, -133.5), 80 and 25; (-2.8, 1553.6, -233.9), 75 and 25; (196.0, 1531.7, -11.7) and (27.4, 1537.7, -188.9), 20 and 7 |

The Library, 1370, 1391, 1395, 1396 and 1432 have none, and neither do the shops and houses.

**The extra layer is really there** (High, from the tunes on the disc): in both the bright and the dark tune of every pack of the table, the part for levels 70 to 100 has notes of its own that the part for 50 to 69 lacks. The one exception is the **Hall (1411)**: its tune is a plain loop without parts, so its sphere raises the level but nothing changes for the ear. The tune of the last fight (1432) is a plain loop too.

### J10. Tint and haze

Colours are red, green, blue, 0 to 255. "Haze" is the colour that far things fade to, with its strength out of 128. "Overlay" is the flat colour drawn over the whole picture with the strength alpha, also out of 128. How both are drawn: SPEC-0028, section 11.

| Pack | Haze; strength | Overlay; alpha | When |
| --- | --- | --- | --- |
| four districts, 1398, bright | 166, 126, 68; 60 | 179, 138, 77; 15 | after the district's flag |
| four districts, 1398, dark | 19, 0, 51; 80 | 35, 0, 55; 28 | before it |
| hub | as the districts | same | five circles, below |
| 1371 | as the districts | alpha 10 when bright | dark while 100 is off |
| 1411 Hall | 116, 101, 71; 40 | 255, 204, 0; 6 | always; a second zone never comes on |
| 1414 Library | 116, 101, 71; 40 | 255, 204, 0; 6 | always |
| 1397 Treasury | 116, 101, 71; 40 | 166, 141, 0; 12 | always |
| 1391 | 116, 101, 71; 40 | none | always |
| 1381, 1382 | 33, 29, 20; 40 | none | always; the second zone of 1382 is never used |
| 1392 | 58, 50, 35; 25 | 255, 238, 168; 6 | always |
| 1395 | 58, 50, 35; 25 | 77, 85, 89; 15 | always |
| 1394 | 205, 99, 48; 12 | 255, 210, 119; 8 | always |
| 1369 | 33, 58, 36; 84 | none | always |
| 1432 | 255, 255, 255; 32 | 160, 84, 171; 16 | always |
| 1300 | 197, 197, 197; 15 | none | always |
| 1393, 1396 and the eight shops | 206, 233, 255; 16 | none | always: they have no zone, so the built-in default holds |

Depth range maximum of these zones: 100,000; but 38,100 in 1392 and 1395, 80,000 in 1394, 40,000 in 1369, and 225,000 for the built-in default.

The dark overlay stands on the disc with alpha 75, but the loader sets the alpha of every zone that waits for a flag to **28**. So the dark districts have 28 from the first picture; 75 is far too dark and is never seen.

Hub circles: (0, -416) with key 9, (-416, 0) with key 10, (416, 0) with key 11, (0, 416) with key 12, each with radius 416 and dark while its legend sleeps; and one of radius 188 in the middle that is always on. Outside a circle its effect falls to nothing over 49 units.

#### J10.1 Light on the characters

These lights fall on characters only; walls and floors keep their own painted light (rules: SPEC-0028, section 8; SPEC-0046, Character lights). No flag and no script changes them. High for the values and the rules; not compared with a running game.

**The usual light.** A sun (255, 255, 195) of strength 0.25 that shines along (0.67, -0.52, 0.53); two side lights (205, 205, 255) of 0.25 each, along (0.19, -0.60, -0.78) and (-0.65, -0.67, 0.37); an even light (50, 50, 50) of strength 1. It holds in 1350, 1353, 1358, 1363 and 1370, and in 1398 but for the arena. Elsewhere:

| Pack, place | Sun; strength | Side lights | Even light; strength |
| --- | --- | --- | --- |
| 1411, 1391 | usual colour and strength, along (0.53, -0.52, -0.67) | usual strength, along (-0.78, -0.60, -0.19) and (0.37, -0.67, 0.65) | (50, 50, 50); 0.4 |
| 1414 | (176, 209, 169); 0.15 | none | (187, 187, 187); 0.15 |
| 1371, ring, south ramp, balcony | usual | usual | usual |
| 1371, entrance passage, lower hall, corridors, cellar | (255, 255, 195); 0.15, along (0.22, -0.96, 0.17) | none | (23, 23, 23); 1 |
| 1369 | almost black | one of the usual two is left, the other almost black | (18, 15, 10); 1 |
| 1397, start room | (255, 255, 195); 0.2 | 0.2 and 0.15 | (33, 33, 33); 1 |
| 1397, all other rooms | (243, 231, 255); 0.1 | none | (210, 210, 210); 0.15 |
| 1392 to 1396 | (210, 191, 122); 0.2 | none | (145, 135, 111); 0.15 |
| 1398, Harris arena | (31, 31, 24); 0.25 | usual | (10, 8, 12); 1 |
| 1381, hub | (255, 255, 195); 0.15 | usual | (56, 52, 45); 0.35 |
| 1382 | (255, 255, 195); 0.15 | none | (255, 255, 255); 0.1 |
| 1432 | (255, 222, 227); 0.15 | usual | (195, 158, 215); 0.25 |
| 1300 | (218, 187, 255); 0.27 | 0.22 and 0.25 | (99, 64, 98); 0.6 |

**The six rooms of Heroes Rest are lit from below** in the colour of their station (G3). The coloured light replaces the sun, and there are no side lights:

| Station | Light from below; strength | Even light; strength |
| --- | --- | --- |
| 0 | (242, 191, 255); 0.1 | (50, 46, 50); 0.4 |
| 1 | (255, 106, 112); 0.2 | (50, 39, 40); 0.5 |
| 2 | (159, 248, 255); 0.25 | (76, 97, 98); 0.5 |
| 3 | (255, 253, 157); 0.3 | (89, 86, 67); 0.5 |
| 4 | (180, 182, 255); 0.25 | (70, 72, 97); 0.5 |
| 5 | (187, 255, 183); 0.25 | (57, 69, 57); 0.5 |

Where one pack has two lights, the zone of the ground under the followed **hero** decides, for every character in the picture (SPEC-0006, Binary grids). A side effect: on the raised stones of the save points at (0, 485.3) in 1398 and at (256.1, 0) and (377.7, 9.9) in 1397, the hero stands on ground of zone 0, from which every zone counts as seen. There he gets the light of the Harris arena, or of the start room (Medium).

**Lamps.** Point lights that tint a character near them; full to half the radius, nothing from 0.9 of it:

| Pack | Colour; strength; radius; number |
| --- | --- |
| 1371 | white; 0.5; 13 to 16; 57 along the ways and stands |
| 1369 | green (157, 233, 66); 0.5; 13.6; 17; and one very strong orange (239, 145, 13); 12.2; 9.6 at (-15.7, 9.4, 0.1) |
| 1381 | six at height 7.5 over the pads of the hub, radius 26 to 28, each in the colour of the column there: station 0 (255, 63, 255), 1 (255, 63, 61), 2 (84, 255, 255), 3 (255, 255, 91), 4 (132, 147, 255), 5 (84, 255, 94) |
| 1382 | (255, 200, 60); 0.5; 15 to 23; 40 |
| 1391 | (255, 200, 60); 15.4; 5 |
| 1392 | (255, 100, 3); 0.45; 5 to 7; 53; and (255, 98, 39); 2.2; 8 to 14; 52 |
| 1393 | (255, 128, 48); 0.5; 20; 27; and (255, 100, 3); 0.45; 7.3; 40 |
| 1395, 1396 | (255, 128, 48); 20; 12 and 8 |
| 1397 | (255, 128, 48); 0.5; 14.4; 73 |
| 1398 | (255, 255, 163); 0.2; 25; one at the beam (0.4, 15.0, 1043.5) |
| 1411 | (255, 128, 48); 0.5; 25; 8 at the fire bowls (C8) |

#### J10.2 Placed effects

A placed effect runs from the load on, for as long as its zone is seen and the camera is near enough, unless the table names a script (rules: SPEC-0028, section 9). None makes a sound by itself (J9.1). Of those marked "always" two kinds depend on the player's own progress: the dig sparks run only while the map of that dig is held and the dig is not yet done (SPEC-0051, section 10), and the element glow of a sealed chest ends when its seal is broken and stays off. No other depends on a flag. High for kinds, places and scripts; Medium for the words on the look. Numbers in brackets are effect kinds (SPEC-0034).

**Kinds.** Small flame (101), tiny flame (102), torch (105), larger flame (104), brazier (108): flames with a warm halo. Bowl fire (107): a big flame with a wide halo. Spray (130): white mist where water falls. Jet (122): water thrown up that falls back. Dig sparks (399): a few orange sparks every 2 s on the ground of a dig place. Element glow (970 violet, 971 yellow, 972, 974 red, 975, 976): soft sparkles in one colour. Ring glow (4030): a lasting blue-white ring with rising sparks and a white light. Ring flash (4023): the same colours, one burst.

| Pack | Always | By script |
| --- | --- | --- |
| 1350 | small flames: two of scale 2 at the Coliseum door (±6.5, 2.0, -341.8), five more; 6 tiny ones at the smith's forge (280 to 289, 2.4, -376 to -384), sparks (767) at its chimney (284.2, 13.3, -379.9); 16 sprays at the fountains; dig sparks (26.4, -546.5), (-31.1, -223.0) | - |
| 1353 | 26 braziers; 3 sprays (280.4, 1.4, -210.8), (293.6, 1.4, -223.4), (251.8, 1.3, 69.4); dig sparks (214.3, 158.4), (288.2, -257.4) | ring flash (301.4, 1.5, -202.6): only on arrival with value 20 |
| 1358 | 6 small flames; 8 tiny ones round (-363, 3, 320); 14 sprays; dig sparks (-384.2, 351.3), (-375.2, -256.2) | - |
| 1363 | 10 small flames; a brazier with slow smoke (117) above it at (337.1, 405.6); 6 sprays; 7 lone white star glints (792, one about every 4 s) from (203, 5, 335) to (229, 24, 383); dig sparks (-369.3, 412.0), (274.2, 446.5), (-138.2, 277.6), (144.7, 325.8); glow 975 on the sealed chest (55.9, 2.4, 512.1) | - |
| 1369 | 16 slow green glows (751); glow 971 (-162.8, 3.8, -86.0) | - |
| 1370 | 2 small flames (±7.6, 35.6, 72.8); 8 sprays at height 3.9 at (±3.5, ±152.7) and (±152.7, ±3.5); 12 large ones at 51.7 on a ring of 123 | - |
| 1371 | 8 larger flames round the ring at height 15.6; 67 torches; glow 972 (39.9, -14.9, 43.6) | ring glow on the dais (A5.4) |
| 1381 | light columns over the pads (G3) | ring flashes at the pads' rooms and the hub, hazards, glow of the blocks (part G) |
| 1382 | 240 torches; 2 small jets at the ring's middle; glow 974 (203.2, -210.5, 165.1) | pedestal fires, ring glow (part G) |
| 1391 | 30 torches, each with a tiny flame of scale 3 | - |
| 1392 | 46 bowl fires of half size; one larger flame (-27.3, -9.5, -235.4); glow 976 (-66.9, -55.9, -475.3) | 6 bowl fires, a pair for each of the main levers 1, 2 and 3 |
| 1393 | 27 torches at height 14.4; 40 bowl fires of quarter size at 23.0 | - |
| 1394 | 15 small bowl fires; 3 large sprays at the bottom of the pit near (-4, -87, -1576) | ring glow (-42.8, 0.5, -1672.8) with 104 (part F) |
| 1395, 1396 | 12 and 8 torches at 14.4 | - |
| 1397 | 69 torches; bowl fires: 4 of half size at (436.2, ±41) and (593.5, ±41), one at (626.6, 3.3, 0); glow 971 (111.3, 19.3, -115.8) | 12 streams of falling dust in the last hall, a set for each plate scene; ring glow (386.6, -47.3, -322.2) with 102; small sparks (E5.4) |
| 1398 | fountain (-0.6, 1.0, 764.7): one jet, 4 small sprays; 8 bowl fires of quarter size; sprays (42.0, -6.2, 949.8), (-98.5, -6.9, 878.5); glow 970 (84.2, -0.7, 742.5); grey dust (1600) at the beam (0.4, 10.2, 1043.5) | ring flash at the entrance, ring glow (0.5, -3.6, 1210.8) with 724 (part D) |
| 1411 | 2 flames (65.6, 135.5, 40.4) and (65.6, 135.5, 55.5); glow 974 (80.7, 162.0, 48.0) | 8 bowl fires, a pair for each legend (C8); ring glow (-8.0, 134.4, 48.0) with 338 |
| 1414 | fountain in the pool: a jet of scale 1.5 in the middle and 4 at (±10, 0), (0, ±10); 2 flames (±12.7, 7.1, 109.9) at the south door | - |
| 1432 | fine drifting motes (701) at (±51, 291, -325.7) and (0, 293, -325.7); 21 barrier shimmers (B3) | two ring flashes at the middle, at the start |
| 1300 | mist (123) in a ring of 6 round (0, 1537.7, -161); 2 lone white star glints (792) (177.0, 1532.2, -72.2), (-117.9, 1536.0, -52.7); violet dots (4041) at (86.2, 1534.5, -122.8) | a second kind of violet dots (4042) at the same place: runs while 227 is off |

#### J10.3 Bushes, clovers, grass and repeated pieces

Rules of growing, cutting and drops: SPEC-0060. High for places and kinds. x and z of the middle of each patch:

| Pack | What | Where |
| --- | --- | --- |
| 1350 | 4 patches of 9 bushes that may drop a Chokato | (141, -196), (-58, -272), (-344, -430), (28, -306) |
| 1350 | coin bushes, 9 | (-356, -414) |
| 1353 | 3 patches of 9 bushes that may drop a Red or Purple Juppie | (280, -180), (438, -51), (387, 345) |
| 1353, 1358, 1363 | one coin bush each | (411, 380); (-383, -349); (-158, 342) |
| 1363 | 5 patches of 9 Juppie bushes | (238, 475), (-122, 342), (284, 424), (-346, 374), (130, 162) |
| 1363 | Four-Leaf Clover bed, height 59.5 | (-240, 464); gone for good once taken |
| 1370 | 10 patches of 9 Juppie bushes at height 32 | in the four corners, x and z about ±91 to ±97 |
| 1300 | coin bushes, 3, height 1554 | (96, -131) |
| 1300 | Twelve-Leaf Clover bed, height 1549.5 | (-175, -67); gone for good once taken |
| 1432 | 7 patches of grass, no drops | on the arena floor, x -26 to 26, z -346 to -294 |

The other Act 4 packs have no plants of this kind. The clovers and the coin bushes do not ask for a district's flag.

**Repeated pieces.** Only the Treasury uses them: three pillars about 9 wide and 15 high at (79.6, 16.0, -25.7) and (422.7, -36.1, ±19.9), and in the maze hall 15 tall wall corners about 31 high, standing on the floor at 16.9. A rewrite that skips this kind of record has gaps in the maze's picture (High for places and sizes, Medium for what they show).

### J11. Captions

| Number | Text | Where in Act 4 |
| --- | --- | --- |
| 3 | Examine | signs, plaques |
| 4 | Use | levers, Bazaar statues |
| 5 | Spin Wheel | wheel |
| 6 | Open | Park lever |
| 8 | Talk | people |
| 13 | Enter | every door of the districts, and the ways out of the hall, the Library, the Coliseum, the Treasury and the Park Shrine; also the pads of the stations in Heroes Rest, 1381 (part G) |
| 26 | Exit | the way out of each of the eight shops |
| 25 | Save Game | save points |
| 29 | Need To Equip Proper Mote | sealed chest without the Mote |
| 30 | Hit Chest To Open | sealed chest with the Mote |
| 33, 34 | Yes, No | questions |

No prompt at all: the way down to the Secret Sewers, the drop into the Sewer Shrine, the lift, all white-fade exits.

### J12. Movies and scenes by number

| Movie | Pack | When |
| --- | --- | --- |
| 56, 91, 57, 58 | 1428, before 1411 | end of Act 3 and arrival (part C, C2) |
| 60 | 1411 | mosaic done (59 is only for the case 333 off, which play never has) |
| 61 | 1371 | Torakar wakes |
| 63 | 1397 | Gordos wakes |
| 65 | 1394 | Kelland wakes |
| 67 | 1398 | Fauna wakes |
| 69 | 1411 | sword |
| 70 | 1382 | Jerdana wakes |
| 71, 72 | 1411 | orb; ring |
| 78, 80, 85 | 1432 | start, lost, won |
| 79, 83 | 1300 | farewell; ending |

Tick tables of these scenes are in the parts of their places. The small scene of this part, the call-out (Sevaric, Adale), has no camera and no wait: the line comes on the first tick inside the 15 sphere and holds the hero until it is closed.

### J13. What a rewrite most likely gets wrong here

| What the player sees | The rule that was missed |
| --- | --- |
| Districts friendly but empty | Two or three sets exist per district; the second place is filled only by a fresh entry of a box |
| Sevaric says two lines after a round, or greets again and again after it | Only the result line comes; while the result is remembered there is no greeting, and Square gives line 20 or 21 as a question (J2) |
| Tilbar never there, deliveries cannot start | So in the original: the box he stands in takes him away. To have the quest, keep both sets loaded (J4.1) |
| Tilbar offers nothing on many talks | The draw counts from 0 and one entry too far; a refusal with chance 1/n is right |
| Torches and fountains of the Money District or the Park are heard | Their cue is empty in the pack's block; only the packs of J9.1 have placed sounds |
| Dark districts far too dark | The overlay alpha is 28, not the 75 stored on the disc (J10) |
| Heroes look the same in every room | Each pack has its own light on characters; the six rooms of Heroes Rest are lit from below in the station's colour (J10.1) |
| Fires and fountains missing, or lit only after a flag | They burn from the load; only the effects named in the last column of J10.2 are switched by scripts |
| Shop asks "is this for Tor or Roberta" | Such lines exist but are never shown (J8) |
| The first delivery (Cerilith) is offered | It must never be |
| Parcel handed in but no gift | The gift hangs on the thank-you line; give it when that line is shown |
| Bazaar people worry on every talk, or never | Each talk draws: 3/9, 2/9, 4/9 ordinary while both worries are open |
| Bazaar people still worry now and then after everything is freed | They wait for 688 and 690, set only by the statue shots in the hall |
| Money and Park people go on worrying for ever | The original does that: 99, 101, 103 and 105 never go off |
| Arena walkers never speak of the arena after the first win | Right: it needs two wins |
| The music changes in the wrong district | See J9: right in the original |
| The dark tint stays after a legend woke | Tint is tested every tick against 100, 102, 104, 106, not at the load |
| Food at the Arena stall missing in the dark time, or other stalls full | Only Bremner's food belongs to the pack itself |
| Heroes come back from a round hurt | Both are filled up completely |
| Greeting repeated without end | It is armed again only beyond 100 |
| Hamaul and Valerian jump back to the start | They walk to the end and back; all other walkers go round |
| Journal shows the deliveries, or ticks the Gladiator's first row | See J7 |
| Shop keeper says his second greeting | His counters start afresh at every entry |
| No save point in the Arena | There is one at (0, 1.57, -277.12) |
| Every Mote of a district lies there at every load | Four or five in each district stand behind the luck gate and are never there with luck 0 (J8) |

### J14. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 100 on, no win flag | walk to 15 from Sevaric | line 11; step back to 50 and return: silence; go beyond 100 and return: line 12 |
| 2 | 599 on, 600 off | win the round | on the return line 34 only, +2000 NP, +2 Ergyfruit, 600 on; both heroes full |
| 3 | after 2 | talk to Sevaric; then load the district afresh, wait for his greeting, talk again | line 4, no question; then greeting line 4 and line 13 on Square, no question |
| 4 | 596 only | talk to Cestius 50 times | only 87, 88, 89 in turn |
| 5 | 596 to 600 on | talk to Cestius 600 times | about 400 arena lines, from 78 to 80; never 73 to 77 or 81 to 86 |
| 6 | 100 off | walk to the stall at (-207, -391) | four foods for sale, nobody there |
| 7 | 104 off | visit both Bazaar stalls | no goods, nobody |
| 8 | 104, 688 and 690 on | talk to Timon | only 75 to 77 |
| 9 | 104 on, 688 on, 690 off | talk to Feyara | 11, 12, 13 in turn |
| 10 | 104 on, no maps, 700 NP, fresh load | talk to Rogin four times, always Yes | line 54; then maps 36, 40, 38; 0 NP left; a fifth talk gives line 58 |
| 11 | 612 on, 686 off | talk to Rogin | line 53, Starlight Potion +1, parcel gone, 686 on |
| 12 | rewrite with Tilbar in reach; 102 and 604 on, 100, 104 and 106 off, no task done or open | talk to Tilbar 100 times, always No | n = 2: about half of the talks open question 14; every talk ends with 29, 30 or 31 |
| 13 | the same; tasks 2 to 8 done | talk to Tilbar | always 29, 30 or 31, no question |
| 14 | 102 on | talk to Dolon 100 times | never 66 to 68 |
| 15 | 106 on, all freed | talk to Gelon 90 times | about 30, 20 and 40 lines of the three sets |
| 16 | 100 off, then on, in the Money District | listen and look | tune turns bright, tint stays dark |
| 17 | 106 off, 102 on | Park | bright tune, dark tint |
| 18 | plaque 7 never read, Torakar awake | open the journal | no entrance row for the Gladiator |
| 19 | plaque 7 read, all of Act 4 played | open the journal | that row still open |
| 20 | any delivery taken | open the journal | no delivery row |
| 21 | map 45 held | walk to (288.6, -256.3) | dig, 3044 NP; the map icon and journal row go; a second visit gives nothing |
| 22 | 104 on, 100 and 106 on | enter 1405 twice | line 0 both times |
| 23 | Library, 102 on | talk to Luckett six times | 0, 1, 2, 3, 4, 5; the seventh is 1 |
| 24 | 338 off | upper gallery of the hall at (55.4, 47.8) | a Sorcerer's Wand can be taken, unless the wand held is as good (SPEC-0021, equipment veto) |
| 25 | 595 to 598 off, 100 on, lose the first round | on the return, then Square | line 43; then line 21 as a question; Yes starts a round, No gives line 32 |
| 26 | after 25 | walk 150 away and come back to 10 | no greeting |
| 27 | the same rewrite; 604, 606 on, 680 off, one package held | talk to Symond in 1417 | package gone, 680 on, line 10, Potion of Meerca Speed +1; the next talk is ordinary |
| 28 | 100, 102, 104 and 106 on, 604 on, no task done (n = 8) | talk to Tilbar 800 times, always No | about 100 offers of each of the tasks 2 to 8, about 100 talks without a question, never task 1 |
| 29 | Sound-effects option 100, Money District | walk everywhere, no music | no placed sound at all |
| 30 | V 1024, 1350, listener 45 from the point (0, 0, -352.6) | listen | the torch of the Coliseum door at 1024 x (1 - 25/50) = 512; at 70 silent |
| 31 | 102 off, Money District | first picture | overlay (35, 0, 55) with alpha 28, not 75 |
| 32 | inside any of the eight shops | stand in the door | caption Exit |
| 33 | 100 on, 1405 entered with 104 on | choose the Altadorian Plate | only the ordinary buy question |
| 34 | 104 on, standing in box 7 with Rogin there | leave the box and enter it again, no other box between | Rogin and Zethus stand at their first places again |
| 35 | luck 0, five fresh loads of 1353 | look at the eight places of its Motes (J8) | each time only Fog, Smoke and Supernova |

### J15. Open points

| Question | Default if unresolved |
| --- | --- |
| Whether three quick box changes can leave Tilbar in reach on a slow disc (part C, C12.2); in ordinary walking he is not (High) | leave him out of reach, or keep both sets loaded as a stated change |

## Part K. Ways to get stuck in Act 4

### K0. Scope and how to read this

This part answers one question for every step of Act 4: can the player lose something the story needs, and if so, for how long? Section K6 does the same in short form for Acts 1 to 3.

Three classes are used.

- **Permanent.** A save can be made from which the story can never be finished. Only a different, older save helps.
- **Until a reload.** The way is blocked for this visit. Leaving the area and coming back, or loading the last save, puts it right.
- **Not real.** It looks like a trap, but the original's rules prevent it.

Positions are (x, y, z) with y up, in the pack named. One tick is 1/60 s. "Flag" with a number is a story flag and is saved. "Step" numbers are those of the roadmap (SPEC-0068). Confidence is High unless a line says otherwise. The statements come from the game's rules and the disc data; none of the traps was played.

### K1. The answer in short

| Case | Step | Class | Rewrite default |
| --- | --- | --- | --- |
| Mosaic pieces placed one or two at a time, then a load | 4.3 | **Permanent** | Gentle fix (K3.1) |
| Six Evil Harrises: arena started by a shot from outside the gate, then a save or a way out after one to five passes | 4.27 | **Permanent** | Only the hero's body starts the arena; forget the removals while 723 is off (K3.2) |
| Mortogs, Miamice or Whinnies killed | 4.23, 4.26, 4.28 | **Not real**: they cannot be hit | Keep them out of reach of every attack (K4.1) |
| Miamouse dropped into the swamp | 4.26 | Not real: it is put back | Keep the "put back" rule (K4.2) |
| Mortog plate counts five or more | 4.23 | Until a reload | Lower the count when a holding Mortog is taken out of play |
| Treasury: block 2 stands over the pit's edge when plate 10 fires | 4.16 | Until a reload | Keep, or set the block down on the ground under its centre (K5) |
| Last Mote used up in the temple | 4.36 | Until a reload | Keep, or let a pedestal drop its Mote again |
| Last fight without a shield, or without a Mote in it and none won from a Warrior | 4.41 | Until an older save is loaded | Keep; a warning in the hall is kind |

So two traps in Act 4 can really hold a player for good: the mosaic, which is easy to meet, and the Harris arena, which needs an odd shot and then a save or a way out at the wrong time.

### K2. The rules that decide it

1. **What a save holds.** Story flags, the inventory, how many of each item were ever obtained, and the kill memory: one bit for each character placed in an area (SPEC-0006, SPEC-0025). It does not hold block places, lever and plate states, counts of a level script, items lying on the floor, or which stage a scene had reached.
2. **When a kill is stored.** The bits of the current and the second loaded area are written by a save. They are also kept when an area is released by a scripted load or a door. A stream load, and an area released by loading a save, do not store them.
3. **What a stored kill does.** The character does not appear again. A test "is this one dead?" still answers yes, although he is absent. So a group that must be dead, and was partly beaten before a save, needs only the rest.
4. **What a script removal does.** A character taken away by the level script gets the same bit as a killed one. This is the root of the Harris case.
5. **Death and Continue.** While the partner stands, nothing in the area is reset. After a game over, Continue loads the last save, kill bits included; everything after that save is forgotten.
6. **Items.** No quest item can be sold or thrown away. A required item dropped by an enemy lasts about 11.2 s. After 4.5 s it can be taken from 25 units away, and if nobody takes it, it is given to the party when it ends or when its area is released. A pickup that was obtained up to its limit never appears again, also when the item has been used up since. This is the root of the mosaic case.

**The general fault to look for** is therefore: something remembered (a kill bit, an obtained item) is counted by something forgotten (a script count). A rewrite can test its own level scripts for this one pattern.

### K3. Permanent traps

#### K3.1 The mosaic in the Hall of Heroes (pack 1411, step 4.3)

**What happens.** The three pieces (items 25, 26, 27) lie on the upper terraces. While the hero's body is in the cylinder at (40.0, 129.6, 48.0), radius 10.7, every piece he holds is taken and shown in the floor. It needs no button, so walking across with one piece is enough. The script counts the placed pieces from 0 in each load. At exactly three it sets 334 and raises the block before the exit corridor.

**Why it locks.** The pieces are gone from the inventory and were obtained up to their limit, so they do not appear again. The count is not saved.

**How a player gets there.**

1. Takes one or two pieces and walks over the mosaic.
2. Saves at the save point of the hall, (-59.6, 130.5, 14.6).
3. Loads this save, at once or after a game over later.

Now at most two pieces can still be placed and three are needed. The corridor to the exit is shut, no other way leads out, and 334 can never come on. Leaving the hall is not possible before 334, so a load is the only trigger.

**What is safe.** Placing the pieces one by one within one load works. A save made before any piece is placed is safe, with any number of pieces held.

**Default for a rewrite: gentle fix.** Keep a set of three marks, one for each piece, in place of the running count.

1. At each load of the hall with 334 off, mark a piece when its obtained count is 1 or more and it is not held, and show it in the floor.
2. Placing a held piece sets its mark. The mosaic is complete when all three marks are set.
3. Test for completion also right after step 1. An old save can hold all three pieces already used up (one placed, saved, loaded, two placed, saved). The original's scene needs a held piece to run, so without this test such a save stays locked. Set 334 and raise the block; movie 60 may play when the hero next steps on the mosaic.

This works in every order:

| Pieces at the save | After the load with the fix |
| --- | --- |
| None obtained | No mark; all three lie on the terraces |
| Some held, none placed | No mark; the held ones can be placed |
| Some placed, some held | The placed ones are marked; the held ones can be placed |
| Some placed, the rest not yet found | The placed ones are marked; the rest still lie on the terraces |
| All three used up, 334 off | Complete at the load |

A set cannot count a piece twice; a count added to a running sum could. The pieces cannot be sold or dropped, so "obtained and not held" has no other meaning. A piece that was picked up without being counted as obtained appears on the terraces again, so it is not lost either. Nothing changes for a player who does it in one go. A rewrite that wants the exact original keeps the fault and says so in its list of kept faults.

#### K3.2 The six Evil Harrises (pack 1398, step 4.27): permanent when a shot starts the arena

**What happens.** Each Harris that runs through the beam is removed by the script, which stores him as gone. The count to six starts from 0 at each load. A save, or a walk out and back, between the first and the sixth leaves fewer than six Harrises for a count that needs six. Then 723 can never come on.

**Why the player does not meet it when he walks in.** When the arena scene plays, a gate at z 988 to 991 falls in about 41 ticks behind the hero. The exit (z about 450) and both save points (z 485 and z 741) lie beyond the gate. It opens only after the sixth pass. A game over returns to a save that was made before the first Harris was gone.

**How the hero can be shut outside.** The start volume is the box x -44 to 45, y -9 to 48, z 1007 to 1080. It answers to the hero's body and also to a shot of Roberta. The scene asks only whether it has started before; it does not ask who touched the box or where the hero stands, and it does not move the hero.

1. With 722 on the gate is open. Roberta stands south of it (z below 988) and shoots north through the opening. The box begins about 20 units on; an ordinary quick shot flies up to 180 units, the rapid one 60.
2. The scene plays, the gate falls, and the six Harrises appear. Roberta is outside.
3. The Harrises wander while she stays within 280 units of them, and now and then one runs through the beam by himself. The first of the six needs about 20 s on average, all six some minutes (Medium: computed from their random walk).

**What happens then.**

- She waits near the gate until all six have passed: 723 comes on and the gate opens. Nothing is lost.
- She leaves the area or loads before the first pass: the gate is open again and the arena starts afresh. Nothing is lost.
- She saves at (0, -2.2, 741), or leaves the area, after at least one pass and before the sixth: **permanent**. The gate is open after the load, but there are too few Harrises.

**Default for a rewrite: two locks.** Let only the hero's body start the arena, not a shot. And forget the removal of the six Harrises at each load while 723 is off. The second lock also cures old bad saves, and it is needed at once if the rewrite saves automatically, allows a save anywhere, or lets a debug key leave the area. Neither changes anything in normal play.

### K4. Things that look like traps and are not

#### K4.1 The animals: Mortogs, Miamice, Whinnies

**The claim.** All four of each kind are needed, no spare one is placed, and none rises again. If the hero could kill one and save, the Park Shrine could never be finished.

**The answer: they cannot be hit.** Every attack first asks whether a character is a hit candidate (SPEC-0036, Hittable predicate). One of its tests refuses every character whose placement carries the number of a wild petpet. All placed animals carry one:

| Animal | Needed | Placed | Petpet number | Health (never used) |
| --- | --- | --- | --- | --- |
| Mortog, 1363 (4.23) | 4 | 4 | 1368 | 20 |
| Miamouse, 1398 (4.26) | 4 | 4 | 1350 | 5 |
| Whinny, 1398 (4.28) | 4 | 4 | 2335 | 7 |
| Miamouse, 1163 (step 1.33) | 5 | 5 | 1350 | 5 |

| Source of harm | Reaches the animals? |
| --- | --- |
| Tor's swing, chain, spin and charged attack | No, refused by the test |
| Roberta's shots, and her choice of a target | No, refused by the test; the aim never picks them |
| Mote effects, floor and area effects | No, each looks for victims with the same test |
| Enemy blows, grabs, drains | No, they act on the heroes only |
| Enemy shots; shots turned back by the shield | No. They test the heroes, or the one who fired |
| Spell of a Wizard on another character | The spell's own choice does not refuse them, but no Wizard comes near: in 1398 the groups with enemies and those with animals replace each other, and none of them has a Wizard; in 1363 the nearest Wizard stands about 113 units over the ground from the nearest Mortog |
| Deadly or hurting ground | None in 1163 and 1363. In 1398 see K4.2 |
| The level script | Shows and removes whole groups only |

**After leaving, saving, loading, a hero's death.** Nothing is stored about the animals, because none is dead. An unfinished stage starts afresh with all of them and with count 0. A hero's death while the partner lives changes nothing.

**Default for a rewrite: keep.** Do not give the animals a hit test. If a rewrite wants them to flinch from a blow, let them flee, but never lower their health. Test: strike and shoot each animal with the strongest weapon from 2 units; health and count must not change.

#### K4.2 A Miamouse and the swamp of the field (pack 1398)

The Miamouse field has pools of deadly ground, floor at -7.05. This ground would kill a Miamouse that touched it, and that death would be stored. It cannot happen:

- the walk mesh of the field covers no point of the pools; its nearest point is about 0.7 away and about 2.7 higher;
- a creature's step over a drop of more than 2.0 is turned back;
- a Miamouse that the hero lets go over a pool is outside both the field and the cage. On the first tick of its fall it is put back at its starting place, long before it reaches the floor.

High for the rules, Medium-High for the whole (computed). **Keep the third rule.** A rewrite that lets the dropped animal fall by plain physics makes a real, permanent trap here.

#### K4.3 Guards and minions that must be dead

The three guards of 4.25 and the wave minions of the Coliseum are counted by asking for each one whether he is dead. The kill memory answers yes after a load, so a half-beaten group stays half beaten and can always be finished. The waves of the Coliseum cannot be left before the end anyway. The guards of the temple are never counted: only the six lit pedestals end that fight (part G, G6.3). The Treasury takes its archers 0 to 4 away for the rest of the game when a save is loaded inside it (part E, E5.4). That blocks nothing, because no puzzle waits for them.

#### K4.4 Doors and falls without a way back

- The Bazaar opening drops the hero into the Sewer Shrine and there is no way back up before 4.22. The way forward asks for nothing he could lack, and the minions, levers, gates and the course under the falling door start afresh at each load. The save point of 1394 lies past the course, beside the door.
- The Money District needs no key for the raised roads.
- A block in the Treasury's last hall can be pushed or pulled out of any place it can reach, with one exception: block 2 in the pit (K5).
- The four legs of 1394: a leap past the last levers loses nothing (part F, F8.8). No flag belongs to a lever. 104 and 353 come on in Kelland's room, whose scene asks for no lever, and the same scene stops the clock and frees the change of hero. The way out asks only for that scene. Levers and doors start afresh at each load, and after a load at (-57.2, 0.1, -1603.2) the scene works at once.
- The temple (1382) has neither exit nor save point before its end; the last save in Heroes Rest (1381) is always good.

### K5. Blocked until a reload

| Place | How | Cure | Default |
| --- | --- | --- | --- |
| 1363, Mortog plate (4.23) | A Mortog that is holding is taken out of play when the hero goes more than 280 units away; the count stays raised. At five or more the test "exactly four" can no longer be met | Leave the pack and return, or load; the count starts at 0 | Lower the count when a holding Mortog is taken out of play |
| 1397, block 2 (4.16) | It stands on the west edge of bridge 1, or at most places on the last row before the pit, when plate 10 fires. It is set down in the pit on deadly ground, about y -60, below the reach of plate 9, which stays dead | Leave the pack and return, or load; blocks are not saved before 102. The hero can still walk out and save | Keep, or look for the ground under the block's centre |
| 1397, other blocks (4.16) | Blocks, plates and lifts are not saved before 102 | None needed; every other push can be undone, and leaving puts all back | Keep |
| 1398, trap hall (4.24) | A shot of Roberta into the end volume (z 689 to 701) ends the hall while its doors 3 and 4 are shut again; the plate then does nothing | Leave the pack and return, or load: 720 is on and the doors stand open | Keep, or let only the hero's body end the hall |
| 1397, wheel levers and buttons (4.13, 4.14) | Half-done work is forgotten | Do it again | Keep |
| 1411, the sword scene (step 4.30, 335 on and 336 off) | A shot of Roberta into the box x -97 to -66, y 135 to 162, z 32 to 64 plays the scene from afar. Then the hero walks in a straight line to (-71.7, 135.7, 48.3), and the script waits. A scripted walk has no time limit: with a rail or a wall in the way he walks on the spot for ever (Medium: rule High, places computed) | Load the last save; nothing of the scene is stored | Let only the hero's body start it, and end a waited walk after 10 s by putting the hero on its point |
| 1381, hub blocks (4.33) | A block not yet on its pad returns to its start at a load. Finished rooms (708 to 713) and set blocks (714 to 719) stay | None needed | Keep |
| 1382, pedestals (4.36) | Each pedestal drops its lesser Mote once in a visit. If that Mote is used up on other things before the pedestal is lit, and none of the pair is held, this visit cannot be finished (Low: unlikely) | Load the last save | Let a pedestal drop its Mote again when none of the pair is held |
| 1382, switches and pedestals (4.35, 4.36) | A game over forgets all twelve. A fall into the open pit in the middle, before the six switches have closed it, is a game over at once (part G, G6) | Do them again; the enemies are there as they stand in the save | Keep |
| 1392, 1395, 1393, 1396, 1394 (4.19 to 4.21) | Levers, sunken floors, the drawbridges of the guard rooms and the course with its clock start afresh at each load | Do them again | Keep |
| 1432, last fight (4.41) | Tor without a shield or without a Mote in it cannot turn back an orb. The arena gives no shield. The only Mote to be had there is the Nova Mote of a Warrior, who comes when one of her bolts ends (part B, B6) | The 180 s run out, the game is over, and Continue goes to a save before the ring; from there every shop can be reached | Keep, or say so before the ring |

Losses that do not touch the story: coins of the Treasury left lying, the two chests of the Sewer Shrine after 4.22, all shops, digs and side quests after the ring (4.39).

### K6. The rest of the game in short

The scripts of all level packs were gone over for the same pattern: groups that must be dead, characters and blocks removed by script, breakables, items taken and items dropped.

#### K6.1 Permanent

| Case | Step | How likely | Default |
| --- | --- | --- | --- |
| **Knight's Crypt Keys, pack 685.** The Oubliette's gate has shut behind the hero, and the keys drop from one Restless Spirit of the channel, start (-349.1, -12.2, -706.3). A save made after the kill, but before the keys are taken or given (at most about 11 s), holds the dead spirit and no keys. After a load, 312 cannot come on and the gate stays shut | 3.51 | Unlikely, but in reach; see below. Medium: computed, not played | Gentle fix: at a load with the carrier dead, 312 off and the keys not held, give the keys; or refuse to save while a required item lies on the floor |
| **Mines after the Ixi Chieftain, pack 864.** The defeat stores 293 and the killed Chieftain; 58 comes only from the exit scene. A hero who passes beside the exit sphere, leaps to the mines side, drops to the platform of the save point (-899.5, 41.4, 2217) and saves there has no way to the exit after a load: the two blocks hang high again and no fight comes to bring them down. Only this save is lost: at the other three save points of the mines, and anywhere once 58 is on, a load leaves the way open | 3.36, 3.37 | Unlikely, but in reach: two leaps away from the exit. High for the script, Medium for the ways: computed, not played | At a load with 293 on and 58 off: no start scene, walkway up, both blocks in their fallen place, exit armed. Works for a save already made |

**The Crypt Keys: which save point is in reach.**

- *Not by a shot from the upper floor.* The near save point (-395.0, 1.7, -698.0) is only about 46 units from the carrier's start, one floor up. But the rooms above are closed toward the channel by walls from the floor (y 0.9) up to y 14.3, and the floor itself stops a shot. No line leads down.
- *By the stairs.* The channel's only way out is a straight stair at x about -378, from (z -621, y -13.5) up to (z -520, y 12.5). It goes on in the same line down to the other save point, (-377.0, 1.7, -434.0). From the foot of the stair to 5 units from that point is about 182 units, 9.4 s at a run (19.3 units per second). A shot from halfway up the stair saves some 3 s more.
- *The keys do not follow in time.* From a distance they are collected only after 4.5 s and only within 25 units; by then he is more than 80 units away. They are given to the party at about 11.2 s.

So the player must kill the carrier at or near the foot of the stair, leave the keys, run straight to the save point and save within about 2 to 5 s. Killed at its starting place, about 90 units from the stair, the spirit is too far away for this. **It does follow him to the foot of the stair, but not up it** (Medium-High, from the area it may fly over and the rules of the chase; not played). That area covers the whole channel, x -449 to -309, z -745 to -606. On the stair above z -606 the hero is outside it, and the spirit gives up. So the trap is real, but rare. See SPEC-0071, part E, E6.6.

No other permanent trap of the story is known in Acts 1 to 3 besides these two.

#### K6.2 Real in the rules, prevented in play

- **Library of Brightvale Castle (777), four books, steps 3.5 to 3.10.** The order of the books is held only by the bookcases. They must be solid and move as in the original.
- **The end of Act 3 (pack 1428), 327 on and 328 off.** The meter of the last scene is started only by the scene that sets 327, and that start is not saved. A load in between would find no meter and no second start. The pack's only save point, (-11.2, 8.3, -257.9), lies behind the wall that shuts in the opening scene, so no save can be made there. A rewrite that saves automatically or anywhere must start the meter at a load with 327 on and 328 off. The dials start unset at each load and can be solved from any setting.
- **The first road ambush (pack 678), 124 on and 126 off.** The fight is started only by the scene that sets 124. A load in between finds 124 on, no fight and no way to 126. During the fight a closed fence stands around x -1661 to -1555, z 1094 to 1162, and the save point (-1706.4, 45.6, 1193.2) is outside it. A rewrite that saves anywhere must play the scene again while 126 is off.
- **The Gelert Assassin on the road (pack 753), 258 off after movie 36.** The scene looks at the saved list of movies already played, and it runs only once. A load between movies 36 and 37 would leave 258 off for good. The meeting ends, and movie 37 plays with 258 on, at the first of these: the hero leaves the sphere of radius 60 at (1804.5, 70.6, -143.9); the Assassin has more than 2 counted hits (a swing that lands counts 1, a shot that lands 2); the health of the selected hero is below 0.55 of its full value. Both save points lie outside the sphere. 258 changes talk, the journal, and the rules by which the Assassin fights in the glade later. A rewrite that saves anywhere should ask for 258, not for the movie.
- **Flag at the defeat, step at an exit.** Only the mines (864) have a save point in reach between the two. In 1122 the end of the fight loads the next world itself; in 1217 all flags come before the end scene and a later load leaves the way out open; in 1428 the ending follows at once; in 757 and 777 a repeated fight ends at once, because the dead stay dead; in 1247 the flags follow the necklace, the gate is shut until then and the pack has no save point. A rewrite that saves anywhere should test each of them with a save right after the defeat.
- **Flags against the order** set by a debug menu can open doors the wrong way. No play reaches this.

#### K6.3 Until a reload

Whinnies at the farm (1066), Miamice at the castle (1163: five placed, five needed, none can die), the clocktower (1324) and staircase (1299) of Faerieland, the plates, crates and levers of the Oubliette and the vault, the lever rooms of the caves: none keeps a half-done state, and each starts in a state that can be solved.

**Scenes and levers started by a shot.** The same fault as in 1411 (K5) can appear wherever a volume answers to a shot and the script then waits for a walk. Levers and chests in 986, 790, 1077 (played as 1129) and 1171 ask only for Square, not for the hero's body; it takes a shot in the volume and Square in the same moment (Low: hardly ever happens). The sinking floors, ambushes and boss scenes that a shot can start either move the hero to the right place themselves or shut nothing. Default: start scenes, levers and fights only by the hero's body, and give every waited walk a time limit.

**The ledge of the Knights' Keep (986) can hold Roberta for good** (High for the rule, Medium for the places: computed, not played).

- *How.* Trigger 6, a box 9 wide at (1060.9, 219.8, 266.0), starts a view scene, and a shot starts it as well as the body. From the plateau below (x 1046 to 1066, z 226 to 262, y 207.8) Roberta can aim up and shoot into it. The script then walks her to a point about 9 above her and waits, with no time limit. She stays against the wall under the ledge.
- *What the player sees.* Buttons do nothing; Start, Select and the change of hero are shut, so he can neither save nor load.
- *What ends it.* Only a hit that makes her flinch or throws her; Warriors 5 and 25 stand on the plateau. If they are dead, only a reset of the console. Earlier saves are not harmed.
- *Default.* Only the hero's body starts trigger 6. Nobody loses anything by that. More in SPEC-0071, part B, B8.6.

#### K6.4 Not real

- Groups of guards and raiders that must be beaten (757, 777, 842, 880, 886, 947, 956, 1122, 1217, 1371, 1397, 1398): counted from the kill memory, so a stored kill always counts.
- Cages, clogs and walls that must be broken (956, 1171, 837): each has its own flag, or is whole again at the next load.
- Quest items: taken only in the same tick in which the flag for them comes on; dropped ones are given to the party when they end. The Werelupe Fang Necklace (1247) has no save point near its fight, so it has no gap like the Crypt Keys.
- Money: Rory's 1,000 Neopoints can always be earned again.

#### K6.5 Side quests that can be closed for good

Not needed for the story: Douglas's fangs (a hand-in that jumps over the paying band), and every quest whose area is closed by a later act (SPEC-0068, the lists of each act).

**The Magic Skull (pack 1074, flags 481 and 482)** (High for the rule, Medium for how often it happens). In this crypt the pack's own Dumb Skeleton 3 and Wizard 1, the only one who carries the skull, share one kill mark. The skeleton is there on every visit, the Wizard only while 481 is on and 482 is off. A save at the crypt's save point (417.4, 114.3) after that skeleton fell and before the Wizard is dead writes the mark down. From then on the Wizard never comes, 482 never comes on, and the quest is lost for this game; that also goes for a save made before the quest was taken. The skeleton itself comes back in spite of the mark. Default: give the pack's own characters marks of their own; and at a load with 481 on, 482 off and the skull not held, bring the Wizard whatever his mark says. That heals old saves too. More in SPEC-0070, part F, F3.

### K7. Rules for a rewrite

1. Never let an attack, a physics fall or an automatic clean-up kill a Mortog, a Miamouse or a Whinny.
2. Mark placed mosaic pieces from what was obtained and is no longer held, and test for completion at the load too.
3. Forget the removal of the Harrises while 723 is off, and let only the hero's body start their arena.
4. Give the Crypt Keys at a load when their carrier is dead, 312 is off and the keys are not held. At a load of 864 with 293 on and 58 off, open the way to the exit (K6.1). Bring the Wizard of 1074 while his quest is open (K6.5).
5. If the rewrite saves automatically or lets the player save anywhere, points 2 to 4 and the defaults of K6.2 are required, not optional, because the original's save points are what keeps most players out of these traps.
6. A shot may start a scene, a lever or a fight only where the game means it as a target. End a waited scripted walk after a time limit.
7. After each load, run a self-check in test builds: for each step not yet done, are enough animals, blocks and items there? Report the step number if not.

### K8. Tests

| # | Setup | Action | Result in the original | Result with the defaults here |
| --- | --- | --- | --- | --- |
| 1 | 1411, 334 off, pieces 25 and 26 held | Walk onto the mosaic, save, load, place 27 | Line 63; exit stays shut | 334 on, block rises |
| 2 | Same, no save between | Fetch 27, walk on again | 334 on | Same |
| 3 | 1363, 692 off | Strike a Mortog from 2 units; shoot at it | No number, health 20, it only flees | Same |
| 4 | 1398, 721 on | Strike each Miamouse, then deliver four | Health 5; 722 on | Same |
| 5 | 1398, 721 on, Miamouse carried | Stand at the edge of a pool at (-72, 858), face it, let go | The Miamouse is back at its starting place on the next tick; still four in the area | Same |
| 6 | 1398, 723 on | Strike each Whinny, then pen four | Health 7; 724, 356 and 106 on | Same |
| 7 | 1398, three Harrises gone, forced load by a test key | Enter the arena | Three Harrises, 723 can never come on | Six Harrises, count 0 |
| 8 | 1398, one guard of three dead, save, load | Beat the other two | 721 on | Same |
| 9 | 1363, two Mortogs hold | Go 300 units away and return while they hold; make two hold again and repeat, three times in all | Count 6 with nobody holding; the gate stays shut; after a load of the pack, count 0 | Count 0 at each return |
| 10 | 685, carrier just killed, keys on the floor | Forced save by a test key, load | No keys, 312 off, gate shut | Keys held |
| 11 | 1411, save with 25, 26 and 27 obtained, none held, 334 off | Load | Exit stays shut for good | 334 on, block up |
| 12 | 1398, 722 on, 723 off, Roberta at (0, 980) facing north | One quick shot through the gate | Scene plays, gate falls, she is outside | Nothing starts |
| 13 | Same, original rules; she waits | Until all six have passed | 723 on, gate opens | Does not arise |
| 14 | Same, original rules; two have passed | Save at (0, -2.2, 741), load, enter the arena | Four Harrises, 723 can never come on | Six Harrises, count 0 |
| 15 | 1397, block 2 on the west edge of bridge 1 | Plate 10 fires | Block 2 in the pit at about y -60, plate 9 dead; whole again after a load | Same, or block 2 on the ground under its centre |
| 16 | 1394, leap past the last two levers | Go on to Kelland, leave | 104 and 353 on, the way out works | Same |
| 17 | 864, 293 on, 58 off, saved at (-899.5, 41.4, 2217) | Load, walk to the arena | Start scene without the Chieftain, walkway sinks, no way out | No scene; both blocks down; the exit scene can be reached and sets 58 |
| 18 | 986, Warriors 5 and 25 dead, Roberta on the plateau at y 207.8 | Aim up and shoot into the box at (1060.9, 219.8, 266.0) | She walks against the wall and stays; no button helps | Nothing starts |
| 19 | 1074, 481 off | Beat Dumb Skeleton 3, save at (417.4, 114.3), take the quest, come back | No Wizard, no skull | The Wizard is there |

### K9. Open points

- From which places in the Hall of Heroes a shot leaves the hero walking against a rail (K5, 1411). Default if unresolved: only the hero's body starts the scene.
- How long all six Harrises take to pass by themselves when Roberta is shut outside. Default if unresolved: the case does not arise with the two locks of K3.2.
- Whether any player ever uses up the last Mote in the temple. Default if unresolved: let the pedestal drop it again.
