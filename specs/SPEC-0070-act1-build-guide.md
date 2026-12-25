# SPEC-0070: Act 1 build guide

- Answers: D1137 to D1165 (each part written from the game code and the disc by one reader and compared with them again by a second)
- Status: Draft
- Disc build: SCUS-97367 v1.00
- Confidence: per section

## 1. Summary and scope

This guide is the one place to read when building Act 1 (steps 1.1 to 1.66 of the roadmap, SPEC-0068). It has six parts. All but the last follow the places in the order of play; the last holds enemies, people, shops, music and light of the whole act. Each part has its own checklist of the route, tick tables, a list of what a rewrite most likely gets wrong, tests, and open points with a default. Positions are (x, y, z) in the pack named; flags and numbers are decimal; 60 ticks are one second.

What all acts share stands in SPEC-0069 and is only pointed to here: the engine rules in its part I, how enemies wake, notice and fight in its part H, and the tests for movement and attacks in its section "Shared rules to test first when all enemies feel wrong". Traps of the story of all acts are collected in SPEC-0068, "Ways to get stuck", and in SPEC-0069 part K.

If a part and an owning spec disagree about a detail of this act, the part holds: it was written later and compared twice.

| Part | What | Steps | Packs |
| --- | --- | --- | --- |
| A | New Game, the farm, the first fight | 1.1 to 1.13, 1.24, 1.27 | 909, 951, 691 |
| B | The road with the broken bridge, Meriwell, the theft, the chase, the sword parts, the village arena | 1.14 to 1.23, 1.28 | 1066, 696, 1023, 1131, 1133, 1148, 1150, 1176 |
| C | Shadowglen and the Juppie, Cogham with the raid, the Ixi Chieftain | 1.25, 1.26, 1.46 to 1.50 | 1184, 1217, 893, 851, 842, 800 |
| D | Meridell Castle: chores, lessons, sewers | 1.29 to 1.45, 1.51 to 1.54 | 1098, 1056, 1163, 1152, 1173, 1171 |
| E | Illusen's Glade, Gnarfas, darkness, the escape | 1.55 to 1.66 | 1023, 696, 1230, 706, 956, 985, 1098, 1174 |
| F | Enemies, people, shops, things, music and light | all | all |

## 2. Where to look first when something is wrong

| What you see | Read |
| --- | --- |
| The screen stays black after the opening | Part A, New Game (A2) |
| Tor stands still after the third Whinny | Part A, the round-up (A4) |
| The first fight never ends, or ends at once | Part A, the Farm Road (A7) |
| The bridge or the Sword Blade cannot be reached | Part B, B3 and B8: two slide lines |
| The thief is not there, or the chase does not go on | Part B, the chase (B7) |
| Tentacles never come, or count as dead | Part C, the Juppie fight (C4) |
| The raid on Cogham never ends | Part C, C8: the way into the Mayor's yard, and which seven count |
| A lesson is never passed | Part D, the courtyard (D5) |
| A step is done, but the next never comes | Part D, D1 (its last paragraph) and D10: flags 24, 26 and 28 come on only when a place loads |
| Nothing happens at the top of the lift, or after Gnarfas | Part E, E5 and E6 |
| The way out of the escape stays shut | Part E, E10: only the Sisters' balls open it |
| An enemy is missing, or one too many | Part F, F2 and F3 |
| Killed enemies are back, or stay away when they should not | Part F, F3, "After a death" |
| Every enemy moves, turns or strikes wrongly | SPEC-0069, "Shared rules to test first when all enemies feel wrong" |
| The hero stays frozen after a scene | SPEC-0069 part I; the tick table of the scene |

## 3. Suggested order of building

1. The engine rules of SPEC-0069 part I with their tests.
2. New Game, the farm and the first fight (part A): it uses talk, carrying, animals, interiors, scenes and one fight.
3. The road and the village (part B), then the castle with its lessons (part D). The lessons are the best test of the sword.
4. Shadowglen and Cogham (part C): the first two bosses.
5. The Glade, the way back through the dark, the escape (part E).
6. People, shops, music and light (part F) beside each place as it is built.

## Part A: New Game, the farm and the first fight (steps 1.1 to 1.13, 1.24 and 1.27)

### A0. Scope and how to read this

This part covers the Ellis Family Farm (pack 909), the farmhouse (pack 951) and the Farm Road (pack 691) from New Game to the end of the first fight, and the two later visits to the farm in this act.

- Positions are (x, y, z) in units. "Distance" is horizontal unless said otherwise. 60 ticks are one second. A wait may be 1 tick longer or shorter where two script steps meet.
- "Record n" is entry n of the pack's own entry list. "Object n", "trigger n", "camera n", "line n" and "entity n" are the pack's own numbers. "Set n" is character region number pack + 1 + n.
- "First contact" is the first tick of the hero's touch. The order of a pass, the start of a level, triggers, waits and the way out of an interior are in SPEC-0069 part I (I1, I2, I3, I5). How enemies wake, notice and fight is in SPEC-0069 part H (H1, H3 to H6).
- "Load of the farm" means that the pack is read from the disc again. "Return to the farm" means that it becomes the current world again. They are not the same: a visit to an interior is a return, not a load (A3.2).
- **Arrival camera, in all parts of this guide.** Where a part gives only a distance for the normal camera, the angle is 0, and angle 0 is the side the hero faces: the eye stands in front of him, at his feet point plus the distance times his facing, raised to 3.5 above his feet, nearer if a wall is in the way, and looks back at his face. The door he came by is behind him in the picture. The camera does not swing round by itself; the ordinary follow only brings the distance to its usual value (SPEC-0027, First-frame eye for the angle form). It is put behind him (half a turn) only in the glade fight 985 (part E) and in 1174 (3.0, and 6.0 at the arrival; SPEC-0044). High.
- Confidence is High unless a line says otherwise. Nothing here was watched in the running game.

**The raid of the farm does not belong to this act.** The dark farm with Minions needs flag 4, which is an Act 3 flag. In Act 1 the farm never holds a Minion. Two scenes of the farm script never appear: "Lucy is missing" (lines 170 to 174) is started by nothing, and "the bandits are beaten" is only a wait of 2.0 s and a camera return (A3.5).

### A1. The route as a checklist

| Step | Place | What the player does | What comes on |
| --- | --- | --- | --- |
| 1.1 | 909 | Watches movies 88 and 1 and Lucy's first line | 707, 1, 706, 107 |
| 1.2 | 909 | Drives three Whinnies into the pen | 108, 109, 110 |
| 1.3 | 909 | Talks to Mum, takes the Empty Bucket (either order) | 111 |
| 1.4 | 909 | Square at the pump with the bucket | 112 |
| 1.5 | 909 | Talks to Mum | 113 |
| 1.6 | 909 | Talks to Dad in the barn | 114, 115 |
| 1.7 | 909 | Crate, ladder, gap, ladder, roof: Pliers | (116 if Dad was asked again), 618 |
| 1.8 | 909 | Talks to Dad with the Pliers | 116, 117, 118, 119 |
| 1.9 | 951 | Enters the house | 120, chest key |
| 1.10 | 951 | Opens the chest upstairs | Wooden Sword |
| 1.11 | 951 | Talks to Dad | 121, 122, package |
| 1.12 | 909 | Leaves the house | 123, farm gate open |
| 1.13 | 691 | Road scene, fight, end scene | 124, 126, then 125; 100 Light Motes |
| 1.24 | 909 | Walks home with flag 2 on | 145, movie 5 |
| 1.27 | 909, 951 | Comes out of the burrow, enters the house | 148, movie 6, signed letter |

All these flags are permanent and saved, with one exception: 107 to 110 are cleared on a return to the farm while they are not all four on (A3.2).

**Saving.** Packs 909, 951, 950 and 955 have no save point. The first one is on the Farm Road at (-1706.4, 45.6, 1193.2), about 94 units before the edge of the fight trigger. The farm gate is shut until 122, so steps 1.1 to 1.12 are always done in one go, and the first save has 123 on. A game over before the first save leads to the title.

### A2. New Game

1. All story flags are cleared. Tor is selected and hero change is locked (mode 0). Flag 707 goes on.
2. Pack 691 is loaded as the transition and pack 909 as the exterior; 909 is current. Tor stands at record 0, (-1852.8, 1137.5) in x and z, in the middle of the farmyard.
3. The party holds Farmer's Clothes (item 119) once, Red Juppie (150) three times, Purple Juppie (149) three times. No money and no weapon. Tor has 150 health and 90 magic; Roberta has 120 and 150.

**The opening, in order.**

| Moment | What happens |
| --- | --- |
| Start routine of 909 | Flag 1 is off, so the picture goes black at once |
| Same time | The arrival step clears 107 to 110, finds no message, and starts the loading thread. It asks for set 0, then Lucy (set 4), Mum (10), Dad (16), one after the other |
| First Update | Flag 1 on, 706 off, movies 88 and 1 asked for, Act 1 started, black at once, camera 30, Lucy to record 69 and held there |
| End of that pass | Movie 88 (8.7 s) and movie 1 (86.2 s). Each can be skipped. Then the transition 691 is read again; the farm is not |
| Next Update | Flags 707 and 1 on, 706 off: black, camera 30 and Lucy's place once more. The end of a movie had cleared all three. This block runs once per load |
| When all sets are read | The loading thread sets 706, waits until nothing loads, fades in over 1.0 s and waits for it |
| Then | The help thread starts (A4.2). 107 comes on as soon as three Whinnies are counted, so its first talk follows at once: 1 tick, then line 181 |
| Line 181 closed | Normal camera. **Only now is Tor free.** Camera 30 is a still shot and holds him until then |
| Same tick | Line 182 (sticks and R1) opens. Nobody waits for it, but it holds Tor until the player closes it |

Set 706 only after the character sets are read. A build that sets it when the world becomes current loses it again to the first Update, or never shows the fade.

### A3. Pack 909: the place

#### A3.1 Ways, places, things

| Way | Where | Test | Leads to |
| --- | --- | --- | --- |
| House door | upright rectangle, middle about (-1892.0, 1171.7) | Square, no flag | 951 |
| Outbuilding door | middle about (-2018.9, 960.5) | Square, no flag | 955 |
| Cave | upright cylinder, base (-1952.2, 24.2, 1324.7), radius 4.2, height 4.0 | first contact, no button | 950 |
| Farm gate | near (-1760, 1205) | shut until 122 | 691, on foot |

| Return from | Message | Hero placed at record |
| --- | --- | --- |
| 951 | 10 | 2: (-1891.0, 41.0, 1172.3) |
| 950 | 30 | 1: (-1964.1, 34.9, 1333.0) |
| 955 | 40 | 3: (-2020.2, 45.6, 962.5) |
| 1217 (burrow) | 50 | 4: (-1790.2, 68.7, 884.5) |
| 691, on foot | none | not moved |

**Things on the ground**, laid out by the load of the pack; none waits for a flag:

- Empty Bucket at (-1905.8, 39.9, 1159.6) by the porch; Pliers at (-1934.1, 74.2, 1103.7) on the barn roof. Both can be taken before anybody asks for them. Each lies there only until it was obtained once; no later load brings it again (part F, F8).
- Leaf Mote (164) at (-1993.3, 34.4, 1345.9), at every load.
- Rock Mote (165) at (-1974.9, 71.6, 1034.2) and Light Mote (170) at (-1797.1, 44.4, 1141.0): behind the luck gate, so with luck 0 neither is ever there (part F, F8).
- Fyora's Potion (59), buried: it comes up at (-1985.4, 36.5, 1352.8) when Tor digs with Map 28 in the bag. The dig volume is trigger 6, a sphere of radius 4 at (-1984.8, 33.3, 1351.8). The common dig rule serves it, not the farm's script. Without the map nothing happens there.

**A volume that does nothing.** Trigger 4 (a box at the front of the house) is on the disc, but the script never switches it on.

#### A3.2 What a return does, and what a load does

**Every return** (every time the farm becomes current), in this order:

1. Unless 107, 108, 109 and 110 are **all** on, all four are cleared, and the talks for 108 and 109 may be shown again. The talk for 107 is not shown again in the same load.
2. The message is read and set back to -1. The hero is placed (table above) with the normal camera at distance 5. From the house, the word "came from the house" goes on. On foot it goes off. From the cave and the outbuilding it stays as it is.
3. The loading thread starts: animals, then the family, then the scenes of A3.5. The sets are read again, so everybody stands at his first place.

**Every load** also puts these back: crate, pump, things on the ground, "shown once" words of the help lines. The gate and the pen are set by flags 122 and 110. Nothing of the story is lost by it, but the crate is back at its start.

The farm is loaded again when the hero has been far enough along the road for another exterior to take its place, **and by the movies shown in the house** (A5.3).

#### A3.3 Who is there

The stage is the highest of flags 6 to 1 that is on.

**Animals**

| Stage | Set |
| --- | --- |
| 1, 110 off | 0: Whinnies 5, 6, 7 outside the pen, on walk mesh 1; five Flower Monsters 0 to 4 round (-1800, 915) |
| 1, 110 on | 1: Whinnies 11, 12, 13 in the pen; three Flower Monsters 8, 9, 10 at the same place |
| 2 | 2: Whinnies 14, 15, 16 in the pen; no Flower Monster |
| 3 (from step 1.28) | none |

**The Flower Monsters are real enemies from the first minute.** All are the spitter build with 16 health; how they fight is in SPEC-0064, "Flower Monster, spitter build (row 149)". They stand in the field in the south-east, about 230 units from the farmyard, and no step of this act leads there before Tor has his sword. The way to Lucy after 126 comes within 40 units of them.

| Entities | Places (x, z) | Start |
| --- | --- | --- |
| 0 to 4 | (-1789.4, 907.0), (-1794.8, 920.3), (-1807.8, 915.6), (-1800.3, 915.7), (-1799.5, 906.0) | wait in the ground pose, but can be seen and hit; wake when Tor is nearer than 15 times his gait factor (standing 10.5, walking 22.5, running 26.3); all five share alarm group 1, so one that wakes brings the others |
| 8 to 10 | (-1796.5, 906.4), (-1792.4, 921.3), (-1809.4, 919.1) | on guard; ordinary notice test, no group |

Before step 1.10 Tor has no weapon: he cannot hurt them and can only walk away. If he dies there, nothing has been saved, and the game goes to the title. They leave nothing behind.

**Family at stage 1.** The rows are asked from the top.

| Person | Test | Where |
| --- | --- | --- |
| Lucy | 126 | set 7, in the field (-1818.7, 957.6) |
| | 122 | set 6, porch |
| | otherwise | set 4, yard (-1860.4, 1131.5) |
| Mum | 122 | set 12, porch |
| | 121 | set 11, in front of the house |
| | otherwise | set 10, garden (-1937.5, 1170.6) |
| Dad | 122 | set 20, porch |
| | 119 | nobody |
| | 117 | set 16, barn (-1923.4, 1082.0) |
| | 114 | set 17, at the pump |
| | otherwise | set 16, barn |

If the hero came from the house, 119 is on and 121 is off, all three are taken away: they are in the house. The house exit is shut in that state, so this is met only by a hero who visited the house before 119 and the cave or the outbuilding after it. Mum's set 11 is never seen: 121 and 122 come on in the same tick.

**Stage 2:** 147 off: Mum (set 13) and Dad (set 21) in front of the house, no Lucy. 147 on and 148 off: nobody. Both on: Dad 16, Lucy 4, Mum 10. **Stage 3:** the same three.

#### A3.4 Talk

All talk is by Square near the person. Each talk turns the person to the hero and stops his idle routine until the box is closed. Lines in brackets take turns.

| Highest flag on | Mum | Dad | Lucy |
| --- | --- | --- | --- |
| none | 50, then (51, 52) | 109, then (110, 111) | (159, 160, 161) |
| 108 / 109 | as above | as above | 158 / 157 |
| 110 | **49, sets 111** | (106, 107, 108) | (153, 154, 155) |
| 111 | (46, 47, 48); after the first 46, once per load, 189: task list, right directional button | 105 | (150, 151, 152) |
| 112 | **45, sets 113, takes the Bucket of Water** | (102, 103, 104) | as 111 |
| 113 | (42, 43, 44) | **101, sets 114** | as 111 |
| 114 | as 113 | with Pliers: **97, sets 117 (and 116), takes the Pliers**; without: (98, 99, 100), 98 sets 116 | five lines, 145 to 149 |
| 117 | (39, 40, 41) | 96, sets 119 | as 114 |
| 119 | (36, 37, 38) | 95 | as 114 |
| 122 | (33, 34, 35) | (92, 93, 94) | (142, 143, 144) |
| 126 | (30, 31, 32) | (89, 90, 91) | (139, 140, 141) |
| 143 | (27, 28, 29) | (86, 87, 88) | as 126 |
| 147 | (24, 25, 26) | (83, 84, 85) | (136, 137, 138) |
| 150 | (21, 22, 23) | (80, 81, 82) | (133, 134, 135) |

Line 96 is hard to meet, because the scene after the Pliers sets 119 by itself.

#### A3.5 Scenes that the loading thread starts

After the sets are read, in this order:

| Test | What happens |
| --- | --- |
| Stage 1, 126 on | 2.0 s, then the normal camera. Nothing to see. It happens on every return between the fight and step 1.23 |
| Stage 1, 122 on, 123 off | 123 on, farewell scene (A6) |
| Stage 2, 147 off, 145 off | 145 on, movie 5 (A8) |

### A4. The round-up (step 1.2)

#### A4.1 The pen and the animals

- The three Whinnies start at (-1845.8, 1143.8), (-1865.5, 1135.0) and (-1853.8, 1144.0). They live on walk mesh 1.
- The **entrance** is mesh 5, a ramp of two triangles, x -1853.8 to -1836.6, z 1121.4 to 1140.1. It overlaps mesh 1 in a strip 2.2 to 2.7 wide. The **pen** is mesh 0, x -1856.1 to -1822.8, z 1096.1 to 1130.1. The goal is record 8, (-1840.4, 1125.2).
- A Whinny flees when Tor is nearer than 5 and stops when he is farther than 8. A **fleeing** Whinny that touches the entrance is led into the pen by itself. One that only wanders onto the entrance is not. It cannot be hit. Every step of its behaviour is in SPEC-0029, Behavior 5.
- Every tick on which exactly three Whinnies are counted, flag 107 + (number in the pen) goes on.

**Two in the same tick.** If two Whinnies become penned in the same tick, 108 or 109 is skipped. 110 still comes on and the visit goes on as usual, but the four flags are not all on, so **the next return to the farm clears 110 and puts the Whinnies out again**. Flags 111 and later stay. This needs exact timing and is rare (Medium that a player can meet it). What follows (High for each rule, Medium-High for the whole, which was not played):

| Situation | What happens |
| --- | --- |
| Same load of the farm | The pen gate stays shut and counts as shut. Whinnies do not collide with walls or gates, so they can still be driven in through it. 110 comes on again, without pen step and without talk. Mum's line 49 can be reached |
| New load, 117 off | Cannot happen in play: the first new load of the farm is the one after movie 2, and that needs 119 |
| New load, 117 on | Pen open, **no help thread**. Nothing in the story asks for the Whinnies now. A player who pens all three all the same starts the pen step, and Tor is held **for ever** (A4.2) |
| Step 1.24 (stage 2) | The three stand in the pen from the start, so 110 comes on by itself. If this was a new load, the pen step runs: Tor jumps from the gate to record 7. The end of movie 5 returns the camera, and he is free there |

So the story cannot be blocked by this alone; the one dead end is a second round-up that nobody asks for. A rewrite should set the lower flags together with the higher one; the player then never meets any of this.

#### A4.2 The help thread

It is started at the end of the first loading, runs until the last talk is shown or 123 is on, and does not start at all once 117 is on. Each talk is shown once per load, except as said in A3.2.

| Flag | Talk |
| --- | --- |
| 107 | 1 tick; Lucy line 181 (she does not turn to Tor); normal camera; line 182 without wait; 1 tick |
| 108 | Camera 30; Lucy to record 69, held; line 183; normal camera |
| 109 | The same with line 184 |
| 110 | After the pen step (below) and 60 more ticks: Lucy to record 69; camera 30; line 185; 1 tick; camera 31 (116 ticks, not waited); 15 ticks; line 186 (Mum calls); camera 30; line 187; normal camera; line 188 (map, left directional button) |

Lucy stays held at record 69 from the opening until 111 is on. Then she runs about the yard.

**The pen step**, in the first Update that sees 110:

| Tick | What |
| --- | --- |
| 0 | Tor to record 7 (-1862.0, 1141.4), camera 7 (76 ticks), sound 5, gate objects 10 (72 ticks) and 11 (64 ticks) turn |
| about 64 | Object 3 (open pen) away, object 2 (shut pen) shown |
| about 124 | Lucy's talk begins |
| line 187 closed | Tor is free |

Camera 7 stays on its last picture and holds Tor until the talk returns the camera. The pen step has no camera return of its own: if the help thread is not running, Tor stays held for ever. In a normal game the thread always runs here. A rewrite should let the pen step return the camera itself when the thread is not running.

### A5. Chores, barn and house (steps 1.3 to 1.11)

#### A5.1 Bucket, pump, Mum, Dad

- **111** comes from Mum's line 49, or by itself from the first Update in which 110 is on and the bucket is held. With the bucket already in the pack it comes on together with 110; Mum then never says line 49 and begins with 46.
- **Pump:** upright cylinder, base (-1949.4, 45.5, 1058.1), radius 2.7, height 4.5. The prompt is always shown. On Square, the first row that fits:

| Test | Result |
| --- | --- |
| Pump broken in this load | line 167 |
| 111 off, or 112 on | line 165 |
| Empty Bucket held | scene |
| Bucket of Water held | line 163 |
| otherwise | line 164 |

**Pump scene**

| Tick | What |
| --- | --- |
| 0 | Fade out asked for; Tor to record 29 beside the pump; Empty Bucket taken; object 9 (bucket under the pump) shown; camera 27; fade in 0.5 s asked for **in the same tick**, so the picture only comes up from black |
| 60 | Sound 9; objects 18, 20 and 17 move. The script waits for 17, which lasts **784 ticks** (13 s) |
| 844 | Object 20 away; object 19 (44 ticks) breaks off; effects 3 and 4 (water); sound 10; camera shake 1.0 s |
| 904 | Line 166 |
| closed | Bucket of Water given; 30 ticks; object 9 away; line 162 |
| closed | 112 on, "broken" on, normal camera, Tor free |

- **Dad at the pump** (114 on, 115 off): when the box is closed 115 goes on; fade out 0.5 s; set 17 read; entity 44 to record 15; fade in; camera 12; 30 ticks; he walks toward record 16; 240 ticks; fade out 0.5 s; normal camera (Tor free); fade in 0.5 s. About 330 ticks and one reading. Tor is still free during the first fade out and the reading; camera 12 is what holds him.
- **Dad mends the pump** (117 on, 118 off): when the box is closed 118 goes on.

| Tick | What |
| --- | --- |
| 0 | Fade out 0.5 s; "broken" off. Tor is still free until tick 30 |
| 30 | Tor to record 17; fade in; camera 12; entity 44 walks to record 16 and turns |
| 150 | Sound 12; his work animation, 84 ticks |
| 294 | Object 19 runs backward |
| 324 | Effects 3 and 4 off |
| 445 | He walks to record 15 |
| 625 | Fade out 0.5 s; set 16 read, then taken away for set 18 |
| then | 119 on; house door objects 8 and 7 away, 6 shown; entity 45 to record 21; 6 ticks; camera 15; fade in; he walks to record 23; 180 ticks; door opens (object 6, 96 ticks); fade out 0.5 s; Dad gone; normal camera, **Tor free**; fade in; object 8 back |

About 970 ticks and two readings in all. Camera 12 runs 1036 ticks; it is cut both times.

- **618** comes on in the first Update in which 116 is on and the Pliers are held. Nothing in the story waits for it.

#### A5.2 Crate and loft (step 1.7)

- **Crate:** the farm's only movable block, start centre (-1938.89, 1075.67), side 2.76. Its step is 1.379. It may stand on 7 by 8 places, 0 to 6 steps east and 2 south to 5 north of the start. The place under the ladder is **4 steps east and 2 north**: centre (-1933.37, 1078.43). 3 or 5 steps east in the same row also serve; other rows do not. Shortest way: hold the east face, two side moves north, four pulls east (three are enough). The west face cannot be held at the start, because the barn wall is too near. All rules and refusals: SPEC-0048, "Farm crate (pack 909)". No script watches the crate, no flag is set, and there is no fixed end place.
- **Help line 191** (push and pull): box x -1941.5 to -1936.4, z 1073.4 to 1078.3, on Tor's first contact, once per load. It is switched on only if 117 is off when the pack is loaded.
- **Climb:** stand on the crate, jump toward the ladder at x about -1934, z 1077.5 to 1079.1. The jump is needed: the top of the crate is 1.2 too low for a grab from standing, and the ladder is taken in the air. It leads to a shelf at height 58.7. From there on foot north and up to the loft floor, height 61.4.
- **Gap:** the loft floor ends at x about -1922 and is missing for 7 to 8 units on the line where one can cross. From about (-1923, 1052) run east along z 1051 to 1052.5, jump, and land at about (-1912, 1052). Farther north walls stand in the way. Then go round the east end of the wall (x -1911) to (-1912.5, 1058) and turn west to the second ladder, at (-1914.7, 1059.0), up to the roof, height 73.4. On the roof walk to the Pliers.
- **A fall** from the loft lands on the barn floor. The crate stays where it is, so he climbs again.
- **Loft cameras.** Four boxes: 0 (x -1933 to -1923, z 1045.5 to 1053.5, y 61.5 to 71.5), 1 (z 1056.4 to 1064.9, same x and y), 2 (barn floor by z 1051 to 1059) and 3 (barn floor by z 1097 to 1105). Box 0 and box 1 each leave a mark on first contact; boxes 2 and 3 wipe both marks. With both marks there:

| Last touched | What happens |
| --- | --- |
| 0 | Camera 5, waited (96 ticks); line 192 (jump), once per load and only in Act 1; normal camera; mark 1 wiped |
| 1 | Camera 6, waited (86 ticks); normal camera; mark 0 wiped |

One mark is always left. So walking to and fro plays a shot at every crossing.

#### A5.3 Pack 951, the farmhouse

**Way in** from the farm door; Tor stands at record 0 (15.3, 1.0, 16.7). **Way out:** the exit at (17.5, 22.5), Square. While 119 is on and 122 is off it only shows line 126. Otherwise it leaves message 10 and goes to the farm.

**Start routine.** Object 0 (the chest) stands open if 121 is on, else shut. Chest 0 is locked with item 15 and shows line 124 without the key.

**Loading thread, once per visit**

| Order | Test | What happens |
| --- | --- | --- |
| 1 | 119 on, 120 off | 120 on; movie 2 asked for; Hubert's Chest Key (15) given; fade in 2.0 s asked for |
| 2 | 2 on, 147 off | nobody |
| 3 | 147 on, 148 off | item 1 (letter) taken, item 0 (Signed Letter) given, 148 on, movie 6 asked for; **nobody is loaded** |
| 3 | 147 on, 148 on | nobody |
| 4 | 121 on, 123 off | set 1, all three there. In play this is not met, because 121 and 122 come together and the exit then leads to 123 |
| 5 | 119 on, 123 off | set 1 read, but only Dad (entity 5) brought in, at (-14.7, 0.1, -5.8) |
| 6 | otherwise | nobody |
| last | always | normal camera, distance 10 |

- Before 119 the house is empty and may be left freely.
- In the first Update in which 119 is on, 123 is off and the Wooden Sword is held, Mum (0, 3.0) and Lucy (31.2, -12.9) are brought in, once.
- **Chest:** sphere (-15.0, 13.5, -21.1), radius 3.7, upstairs, Square. The key is used up. The Wooden Sword (98) appears at (-15.0, 14.1, -23.9) and is taken by touching it.
- **Dad:** without the sword (60, 61, 62). With it: package (32), 121 and 122 on, line 59. After that 58. Mum: 4, then 3 after 122. Lucy: 123, then 122 after 122.

**The movies here read the farm again.** After movie 2 and after movie 6 the exterior is read from the disc while Tor stays in the house. The farm's start routine runs, but not its return step; that comes when he leaves. So after 1.9 the crate is back at its start, the pump is whole, and enemies killed on the farm since it was read are back. Nothing else changes for the player. The house itself is not read again.

### A6. The farewell (step 1.12)

Tor leaves the house with 122 on and 123 off. Tick 0 is the tick in which Lucy, Mum and Dad (sets 6, 12, 20) have been read; until then the picture is black.

| Tick | What |
| --- | --- |
| first Update after the return | Sound 5, objects 15 and 16 turn (the farm gate opens), object 4 away, 5 shown, 1.5 s. This runs on its own beside the scene |
| 0 | 123 on. House door object 8 away. Tor to record 13 (-1888.9, 1172.6). Camera 10 |
| about 4 | **The way out of the house ends:** normal camera, Tor free, fade in 0.3 s. Camera 10 is cut before it was seen (below) |
| 30 | Dad (47) line 168 |
| closed, + 30 | Mum (39) line 169 |
| closed, + 1 | They go to records 10, 11 and 9 and look at Tor. Camera 11 (still). Tor walks to record 14 (-1868.2, 1180.2); held from here |
| + 91 | Mum waves (143 ticks); 45 ticks later Lucy; 10 ticks later Dad |
| + 266 | Fade out 1.0 s, then 1.0 s black; Tor to record 14; 1.0 s |
| + 446 | Object 8 back, normal camera, **Tor free**, fade in 1.0 s |

**The cut shot.** SPEC-0069 part I, section I2.3 describes the rule: the job that leads out of an interior ends, 5 idle passes after the last loading, with a fade-in **and** the normal camera with release. Here a shipped scene starts inside that time. The order on the disc (road first, then the sets) makes the cut the usual case (Medium-High; it follows from the order of the steps and was not seen on the screen). A rewrite that keeps camera 10 shows what the script asks for and is the better choice if the way out is built differently. What must not happen: that the release also ends the walk to record 14 or the fade.

After the scene the family stands on the porch with lines 33, 92 and 142. The house is empty from now on.

### A7. Pack 691: the Farm Road and the first fight (step 1.13)

#### A7.1 The place at each story state

The first line that fits decides, once per load of the pack.

| Flags | Who is there |
| --- | --- |
| 149, 146 or 143 on | nobody. If 148 is on and 149 off, the start routine also sets 149 (so on the first load of the road after step 1.27); nothing visible hangs on it here |
| 126 on | set 3: Kell (9) at (-1596.1, 1093.0), line 0; second Drub (10) hidden at (-1572.5, 1105.6) |
| otherwise | set 0: Darrick (0), Sid (1), Drub (2), Kell (3), all held in an idle animation; scene trigger and save box switched on |

| Trigger | Place | Does |
| --- | --- | --- |
| 0 | box x -1740 to -1716, z 1175 to 1233 | line 23 (saving), first contact, once per load, only before 126 |
| 1 | sphere (-1622.8, 49.3, 1124.6), radius 14.4 | scene, first contact, while 124 is off |
| 2, 3 | at the two walls of the fight place | line 9, once each per load, only in the fight |
| 5, 6 | near (-848, 1066) and (-863, 1206) | line 20, the same; out of reach during this fight |
| 7 | sign at (-1747.9, 41.8, 1197.7) | Square: line 21 |

Coming from the farm, Tor walks through the save box, then past the save point, then into the scene. A Potion of Meerca Speed lies far down the road at (-828.3, 58.2, 1202.8), on a flat top some 15 above the ground. In Act 1 it is out of reach: only the Rope Gun of Act 3 leads up (guide to Act 3, part G, G8; Medium-High).

By the time he reaches the trigger, the exterior in memory is the farmer's fields (934), not the farm: the ground names 934 from about x -1645 on.

#### A7.2 The road scene

Tor is held from the first placement on. Every camera is asked for without wait; where the script does ask for a wait (cameras 14, 15 and 18), the shot is a still one and the wait ends at once.

| Part | Ticks | What |
| --- | --- | --- |
| Start | 0 | Sting; fade out 1.0 s. During it Tor is still free |
| | 61 | Waits until set 0 is read; black bars; Tor to record 19; 30 ticks |
| Shot 1 | 137 | Camera 17; fade in 1.8 s; fade out 1.0 s; 36 ticks black |
| Shot 2 | 137 | Camera 4 at half speed on Kell; fade out 0.8 s |
| Shot 3 | walks | Camera 11; Drub and Sid walk to records 23 and 22, 15 ticks later Darrick to 21; goes on when all three are within 0.4 of their goals |
| Shot 4 | 115 | Camera 12; Drub to record 27, animation |
| Shot 5 | 109 | Camera 16; Kell |
| Shot 6 | walk, 1, 40, 3, 40, 60 | Camera 5; Sid walks to record 26 and kicks twice |
| Shot 7 | walk, 115, 60 | Camera 8; Darrick walks to record 25 |
| Talk | by the player | Lines 3 to 8, cameras 13, 14, 15, 16, 6, 19, 14, 18. Nearly all lines run beside the shots; the script waits for a closed box at seven points (SPEC-0042, pack 678) |
| Laugh | 131 | All three; then they are let go |
| End | 42 | Fade out 0.7 s; bars away; **Tor to record 3** (-1600.6, 1105.3), sword drawn, normal camera; fade in 0.7 s; line 22 (attacking) |
| Line 22 closed | | Sid and Drub guard and hostile; 124 on; sting; fight |

Kell's animation in shots 2 and 5 has a number for which he has no movement. The original then plays his movement number 0. A missing movement must neither stop the scene nor make the wait endless.

#### A7.3 The fight

| Who | Health | Place at the start | Part he takes |
| --- | --- | --- | --- |
| Darrick the Blade (a Rogue) | 80 | record 25, about 10 from Tor | **Not made hostile.** He stands idle until he is hit |
| Sid the Vicious (a Bandit) | 60 | record 26, 7.5 from Tor | hostile, falls back to guard |
| Drub (a Thief) | 50 | record 27, 16 from Tor | hostile, falls back to guard |

- **Places and headings** (0 looks along +z, 90 along +x): Tor (-1600.6, 1105.3), 147; Darrick about (-1591.5, 1102.2), 185; Sid about (-1601.9, 1098.0), 119; Drub (-1588.0, 1096.1), 280. Later the second Drub (-1572.5, 1105.6), 263, about 22 from Tor.
- **First moment.** Line 22 closes in the same tick in which the two are made hostile. The closing box pauses them for a tick, and that throws away their alert animation. They search, and each must pass the notice test once before he attacks (SPEC-0030, row 115). With Tor standing where he was put, Sid is tested once in 62 ticks and passes about every second time; Drub is tested once in 32 ticks and passes about one time in five. Then each plays his alert animation (Sid 131 ticks, Drub 76) and only then fights. So a quiet moment of some 3 to 5 seconds is right (the chances Medium-High). A hit ends it at once.
- **Guard, not idle.** Their placement says "idle", which never looks for the hero. The script changes this to "guard" for the fight. Without it a robber who loses sight of Tor would stand still for good.
- **End.** The script adds up the health of all three on every tick. When at least **31** is missing from the 190 of the start, the fight is over: 30 is not enough. It does not matter who lost it. Nobody has to die. With the Wooden Sword (4 a stroke, 8 the third one, the first hit on an enemy who does not fight yet doubled) that is two full chains: 8 + 4 + 8 on an enemy who is not fighting yet, then 4 + 4 + 8, makes 36; two chains on one who fights already make 32. Each robber who does die leaves a Red Juppie, but the count nearly always ends first.
- **Darrick** wakes only when he himself is hit. Hitting Sid or Drub does not wake him. His first hit is doubled too.
- **Walls.** Two invisible walls, reaching about 15 above the road, close the road from the tick the fight starts: west from (-1660, 1143) to (-1631, 1161), east from (-1555, 1094) to (-1573, 1137). They go away 60 ticks after the end of the count. In those 60 ticks the robbers still fight.
- **Tor dies:** game over. He goes back to the last save or load of this session; without one, to the title. He cannot be stuck: the save point is outside the walls, so no save can hold 124 on with 126 off. A rewrite that saves anywhere must start the scene again while 126 is off.

#### A7.4 The end scene

| Tick | What |
| --- | --- |
| 0 | 31 health missing |
| 60 | Walls away; Tor held, sword away; fade out 1.0 s |
| 120 | Darrick, Sid, Drub to records 6, 11, 13; 30 ticks; Tor to record 7; bars; camera 20; Sid, Drub and Tor walk; fade in 1.0 s |
| 181 | Darrick, 143 ticks; 30 ticks; camera 21; Darrick, 68 ticks |
| 422 | Line 10 |
| closed | Darrick, 195 ticks; camera 22; 20 ticks; he walks off; fade out 2.0 s; Darrick gone |
| + 335 | **124 and 126 on**; movie 3 |
| after it | Set 0 out, set 3 read, second Drub (10) taken away again; fade in 1.0 s; Tor to record 45, camera 38, walks to record 46; 60 ticks; line 1 (Kell) |
| closed | 100 Light Motes (170); fade out 0.7 s; Kell gone; normal camera, **Tor free**; fade in 0.4 s |
| + 45 | Bars away over 1.0 s; 60 ticks |
| + 105 | Line 2 (how to put a Mote on the weapon) |
| closed | Drub (10) back; sting; animation of 56 ticks; then hostile, and this time he fights without a notice test |
| + 57 | 125 on |

- Camera 39 is asked for and replaced by the normal camera in the same tick. It is never seen.
- Drub's health is set to "25.0". The value is a fraction, so this is far above his full health and is cut to it: 50. It is not 25 percent. If he is killed he leaves a Red Juppie.
- The bars are still on when movie 3 starts and stay on after it, until the script takes them away.
- After movie 3 the exterior is read again. That is 934 here, so the farm is not touched.
- Drub need not be beaten. Tor can walk away.

**Later visits** (126 on, until 143): Kell stands there with line 0. Drub waits hidden and comes out when Tor is nearer than 10 (times the gait factor, SPEC-0069 part H, H3). If he was killed he stays away as long as the road is in memory, and after a load if the game was saved after his death. Once the road has been read again on foot, or after a visit to a house, he is there again. From 143 on the road is empty.

### A8. The two later visits

**Step 1.24, on foot with flags 2 and 143 on.** The farm becomes current at the gate. Whinnies, Mum and Dad are read, then 145 goes on and movie 5 plays at the end of that pass. After it the road is read again; the farm is not, and Tor stands where he stood. There is no fade by the script and no talk. Tor is free the whole time except in the movie. The way to the woods in 1066 tests 145, so a player who does not go home first is turned back there. Mum says 27 to 29 and Dad 86 to 88. The house is empty.

**Step 1.27, out of the burrow (1217) with 147 on.** This is a load of the farm. Tor lands at record 4, high above the field where the Flower Monsters stood; there are none now. Nobody is outdoors. At the house door:

1. House current. The letter (1) is taken, the Signed Letter (0) given, 148 on.
2. Movie 6. Then the farm is read again behind the house.
3. Tor stands in the empty house, free, normal camera.
4. Outside: Dad in the barn, Lucy in the yard, Mum in the garden, with the lines of 147.

If Tor walks to the village without entering the house, nothing is lost: the house waits. The letter is only signed there.

**After step 1.28 (flag 3 on)** the farm has no Whinnies and no Flower Monsters; the family stands as before.

### A9. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| Black screen for ever after the opening movies | 706 is set by the loading thread after the sets are read, not at the moment the world becomes current (A2) |
| The farm flashes up between movie and fade | The black, the camera and Lucy's place must be asked for again after the movie (A2) |
| Tor can walk during Lucy's first line | The still camera 30 holds him until line 181 is closed (A2) |
| Tor stands still for ever after the third Whinny | The pen step does not return the camera; the help thread does (A4.2) |
| Whinnies wander into the pen by themselves, or never go in | Only a fleeing Whinny is taken over at the entrance; the strip is narrow and must be tested on every flee tick (A4.1) |
| All Whinnies are out again after a look into the house | Right, as long as not all four flags are on (A3.2) |
| Whinnies out again later in Act 1 | 110 alone is not enough; 107, 108 and 109 must be on too (A4.1) |
| Whinnies pile up at the shut pen | They do not collide with walls or gates; only the walk mesh leads them (A4.1) |
| Tor dies in the south field before he has a sword | Right: the Flower Monsters are awake to him from the start (A3.3) |
| Mum repeats "fetch water" although the bucket is held | 111 also comes from holding the bucket (A5.1) |
| The pump scene seems to hang | Object 17 lasts 13 s and is waited for (A5.1) |
| Crate back at its start after the house | Right after movie 2; wrong after any other visit to an interior (A5.3) |
| No chest key, or two keys | 120 goes on first and guards the gift (A5.3) |
| Dad does not give the package | He asks for the sword in the pack, not for the open chest (A5.3) |
| Locked in the house | The exit needs 122 once 119 is on; 122 comes only from Dad (A5.3) |
| The farewell runs with a loose hero, or freezes | The end of the way out releases the camera about 4 ticks into the scene (A6) |
| The farewell plays again | 123 goes on before the scene, not after it (A6) |
| Robbers attack while the help box is open | They are made hostile after line 22 is closed (A7.3) |
| Sid and Drub never attack | They must be on guard, not idle, and pass a notice test (A7.3) |
| Sid and Drub attack in the very tick the box closes | Notice test, then the alert animation, then the fight (A7.3) |
| Darrick attacks at once | Nobody makes him hostile (A7.3) |
| The fight never ends, or ends only when all are dead | 31 health in sum (A7.3) |
| Tor locked in after the fight, or walks out of it | The walls stand from 124 until 60 ticks after the count (A7.3) |
| Second Drub has 12 health | 25.0 is a fraction (A7.4) |
| Movie 5 plays twice, or not on foot | It belongs to every return, by any way, and 145 guards it (A8) |

### A10. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | Title | New Game | Movies 88 and 1; farm fades up from black; line 181; Tor at (-1852.8, 1137.5); items 119 x1, 150 x3, 149 x3; flags 1, 706, 707, 107 |
| 2 | As 1, line 181 open | Move the stick | Tor does not move |
| 3 | One Whinny penned (108 on) | Into the house and out | 107 on again, 108 to 110 off; three Whinnies outside; line 181 not shown again |
| 4 | After 3 | Pen one | Line 183 again |
| 5 | Two penned | Pen the third | Gates turn 64 to 72 ticks; about 124 ticks after 110 lines 185 to 188; Tor free after 187 |
| 6 | Bucket taken before the third Whinny | Pen it, talk to Mum | 111 on with 110; line 46, not 49; then 189, 47, 48, 46 |
| 7 | 110 off | Square at the pump, bucket held | Line 165, bucket kept |
| 8 | 111 on, no bucket | Square at the pump | Line 164 |
| 9 | 111 on, bucket held | Square at the pump | Line 166 about 904 ticks later; Bucket of Water; 112 on after line 162 |
| 10 | After 9 | Square at the pump | Line 167 |
| 11 | 112 on | Talk to Mum | 113, line 45, no bucket in the pack |
| 12 | 113 on, Pliers already held | Talk to Dad, watch, talk again | Line 101, 114, scene, 115; then line 97, 116, 117, Pliers gone |
| 13 | After 12 | Close the box | 118 at once; 119 about 655 ticks later; Tor free after about 970 ticks and two readings |
| 14 | Crate 4 steps east, 2 north | Into 955 and out | Crate still there |
| 15 | As 14, 119 on | Into the house, out after 122 | Crate at its start |
| 16 | Loft, coming over the gap side | Touch boxes 1, 0, 1, 0 | Camera 5 with line 192; camera 6; camera 5 without a line |
| 17 | 119 off | House | Empty; exit opens |
| 18 | 119 on | House | Movie 2, key, Dad alone; exit shows line 126 |
| 19 | Sword taken | Look round | Mum and Lucy are there |
| 20 | Sword held | Talk to Dad, leave | Package, 121, 122; farewell; 123; farm gate open; Tor free 446 ticks after line 169 is closed |
| 21 | 122 off | Walk to the farm gate | Shut |
| 22 | First walk on the road | Pass the sign | Line 23 once; save point works |
| 23 | Robbers at 55, 55, 50 | - | Fight goes on |
| 24 | One more health lost | - | 60 ticks later the walls go and the end scene starts |
| 25 | Fight | Leave Darrick alone | He stands idle |
| 26 | Fight | Walk east and west | Invisible wall, line 9 once at each |
| 27 | Saved before the scene, Tor dies in the fight | Continue | At the save point; scene comes again |
| 28 | Never saved, Tor dies | - | Title |
| 29 | After the end scene | Look at the pack and flags | 100 Light Motes; 124, 125, 126; Drub with 50 health, hostile |
| 30 | After 29, Drub alive, saved and loaded | Walk (not run) to 16, then on to (-1572.5, 1105.6) | Nothing at 16; he comes out when Tor, walking, is nearer than 15 (standing: 7, running: 17.5) |
| 31 | 126 on, 143 off | Walk back to the farm | Family: Lucy in the field, parents on the porch; no scene to be seen |
| 32 | 2 and 143 on, 145 off | Walk home | Movie 5 once; 145; Tor where he was |
| 33 | 147 on | Out of the burrow by the farm side | Record 4; nobody outdoors; house: movie 6, Signed Letter, 148 |
| 34 | 148 on | Leave the house | Dad in the barn, Lucy in the yard, Mum in the garden |
| 35 | 110 off | Stand 12 from Flower Monster 1, then walk toward it | Nothing while he stands (10.5 is the limit); it wakes on the first tick of his walk (limit 22.5); the other four follow within about a second |
| 36 | 107 on | Force two Whinnies into the pen in one tick, then the third | 107, one of 108 and 109, and 110; pen step and talk as usual; after the next return 107 only, three Whinnies outside |
| 37 | After 36, same load | Drive the three in again | They pass the shut gate; 110 on; no pen step, no talk, Tor stays free |
| 38 | Fight, Tor hits only Sid | - | Darrick stays idle |

### A11. Order of building

1. New Game kit, the two packs in memory, opening without movies, black and fade-in, 706.
2. The return step and the loading thread with all sets by flag; the help thread.
3. Whinny behaviour, flags 107 to 110, pen step.
4. Talk by flag; pump; Dad's two scenes.
5. Crate, ladders, loft cameras, Pliers.
6. House: key, chest, sword, package, exit test; the farewell.
7. Road: scene, fight count, walls, end scene, second Drub.
8. Later visits and movies 5 and 6; what a movie reads again.

### A12. Open points

- **How much of camera 10 is seen in the farewell** (A6). By the order of steps, nothing. Default if unresolved: let the way out finish first (normal camera, fade-in), then go on with the scene; or keep camera 10. Both are playable.
- **What is on the screen between movie 3 and the fade-in while set 3 is read.** The end of a movie clears the fade, and the script does not make it black again. Default if unresolved: keep it black until the fade-in.
- **Whether two Whinnies can be penned in one tick by a player** (A4.1). The outcome is known and does not block the story; only how easily it happens is open. Default if unresolved: set 108 and 109 along with 110.
- **The length of the walks in the road scene.** It depends on the movement of each robber. Default if unresolved: go on when each is within 0.4 of his goal, and after 10 s at the latest.

## Part B: Meridell Outskirts and Village (steps 1.14 to 1.23 and 1.28)

### B0. Scope and how to read this

This part covers the way from Farm Road to the village (packs 1066 and 696), the village (1023) in every state it has in Act 1 before the darkness, the theft and the chase, the sword parts, the errands in the four interiors (1131 Armourer, 1133 Smithy, 1148 Recruitment Centre, 1150 Tavern) and the village arena (1176).

- Positions are (x, y, z) in units. "Distance" is horizontal unless said otherwise. A heading of 0 looks along +z, 90 along +x.
- 60 ticks are one second. A wait may be 1 tick longer or shorter than the tables where two script steps meet.
- "Record n" is entry n of the pack's own entry list. "Trigger n", "object n", "camera n" and "line n" are the pack's own numbers. "Set n" is character region number pack + 1 + n. "Entity n" is a character number of the pack.
- "First tick" is the first tick of the hero's touch of a trigger. The order of one pass, the start order of a level, the ways in and out of an interior, and the lengths of waits are engine rules: SPEC-0069, part I.
- A set loaded with "keep" streams by distance: its characters come within 280 units of the hero (at most 6 of a set at once) and are taken away beyond that. A set loaded without it stays, and only the script brings its characters in.
- Tor is alone in the whole part. There is no partner and no change of hero. A dead Tor means game over, except in the arena.
- Confidence is High unless a line says otherwise. Nothing here was watched in the running game.

### B1. The route as a checklist

| Step | Place | What the player does | What is tested | What comes on or changes |
| --- | --- | --- | --- | --- |
| 1.14 | 1066, 696 | Crosses the broken bridge, walks the road to the village | nothing | - |
| 1.14 | 1023 | Steps through the west gate | 127 off | 7; theft scene; parcel (item 32) gone; 127 |
| 1.15 | 1023 | Follows the thief past eight points to the ninth | 127 on, 136 off | 128 to 135 one by one, then 136; parcel back; movie 4 |
| 1.16 | 1131 or 1176 | Buys the Wooden Shield (item 106, 400 NP) or wins the first round | 136 for the shop; 127 off or 136 on for the arena | item 106; the win also sets 381 |
| 1.17 | 1148 | Talks to Kendrick | 137 off; item 106 | parcel gone, 137; with the shield also 138 and the Sponsorship Paper (item 39) |
| 1.18 | 1150 | Talks to Torak | 138 on, 139 off | 139 |
| 1.19 | 1023 | Picks up Sword Blade (40), Sword Guard (41), Sword Tip (43) | nothing | the three items |
| 1.20 | 1148 | Talks to Tark: 100 NP, or his sword in exchange | 139 on, 140 off | 140, 644, Sword Hilt (item 42) |
| 1.21 | 1133 | Talks to Rognus | 138 on, 141 off, items 40 to 43 | parts gone, Man-at-Arms Sword (item 60), 141 |
| 1.22 | 1150 | Talks to Torak | 139 on, item 60 | items 60 and 39 gone, 142, Signed Sponsorship Paper (item 38) |
| 1.23 | 1148 | Talks to Kendrick | 142 on, 143 off, item 38 | item 38 gone, 143, 17, 2 |
| 1.28 | 1148 | Talks to Kendrick | 143 on, 150 off, item 0 (signed letter) | item 0 gone, 150, 142, 3, 8, Regulation Chainmail (item 120) |

There is no timer anywhere in this route and nothing in it can be failed for good.

### B2. Which world lives when

1066 and 1023 are districts (exterior worlds), 696 is the land between them (a transition). The four errand houses are interiors. The arena is an exterior of its own.

- **On foot between 1066, 696 and 1023** the change is made where the ground of the world the hero is in ends. Places: 1066 to 696 near (-566, 42, 599); 696 to 1023 at the west gate near (-230, 33, 619), at the north gate near (-22, 27, 349) and at the south gate near (142, 38, 933).
- **A district stays in memory while the hero is in 696 or in one of its interiors.** Coming back, its scripts go on where they stood. Its start routine does not run again. When another district (1066, 1056, 1230) takes the place, the old one is dropped, and the next visit is a fresh load.
- **A fresh load of the village** happens on: the first visit; every arrival from another district; the return from the arena; a loaded game.
- **An interior is fresh on every entry**, with all its talk counters at 0.
- 696 is in three separate pieces as far as walking goes: the west piece (to 1066), the north piece and the south piece. They meet only through the village.

What is read only once per load of a pack, so that a flag set later shows only at the next load: the bridge and the character sets of 1066 (B3), the wall and the line in 696 (B4), the village's base set and the pose of the castle gate (B5).

### B3. Pack 1066, Meridell Outskirts

#### B3.1 Start routine

| Flag at load | Effect for the whole visit |
| --- | --- |
| 17 off | 16 is set. The broken bridge is drawn and solid |
| 17 on | The repaired bridge is drawn and solid |
| 414 off | An extra layer of scenery is shown as well |

Broken and repaired bridge are two layers of the same area. Floor, walls, ladder and drawing all go by the layer. A hero must never meet the walls of one with the picture of the other.

A control thread then loads the sets. The stage is the highest of flags 20, 19, 18, 17, 16. For Act 1:

| Set | Who | Stage 16 (first visit) | Stage 17 (after 1.23) |
| --- | --- | --- | --- |
| 0 | two Crokabeks, entities 0 and 1 | yes | yes |
| 3 | Brendel, entity 16, walks a path from (-674.7, 51.3, 670.8), on the village side of the river | yes | only while 145 is off |
| 5 | Prince Tourin, entity 18, at (-775.3, 52.5, 801.7) | while 414 is off | while 414 is off |
| 6 | Old Knight, entity 19, at (-650, 50.2, 680.4) | no | while 148 and 144 are both off |

Placed in the pack itself: four small wild Petpets (entities 20 to 23) and a wild Petpet walking a path (entity 24).

#### B3.2 Fights

Only the two Crokabeks: (-750.4, 55.8, 799.7) heading 283 and (-802.5, 62.2, 833.1) heading 201. Each flies its own patrol path. They have no wave, no gate and no flag, and no script waits for their death. A killed one stays dead as long as 1066 is in memory. A save writes the kill down, so after a load of that save he stays away; if 1066 has been thrown out of memory on foot without a save, he is back (part F, F3). How they notice and fight: SPEC-0069, part H. They are near the save point, so a hero who saved there without killing them can have both on him early after a load.

#### B3.3 Triggers

- Triggers 0, 1, 2: signposts. While the hero stands in one, the prompt shows; Square gives line 10, 11 or 12. Any number of times.
- Trigger 3: sphere of radius 26 round (-611.2, 42.2, 391.1), on the path to the woods. On each first tick while 145 is off: Tor is blocked; one of two lines is drawn at random (4 or 5; with 143 on, 6 or 7); after the box is closed he walks to record 75 (-632.7, 48.6, 429.6) and is free on arrival. Record 75 lies outside the sphere, so the next try gives a new first tick. The way opens when 145 comes on.
- Object 0 is an invisible wall with its top at 63.8, across the same path from (-628, 398) to (-613, 398), inside the sphere. It is there while flag 2 is off and goes on the tick after 2 is on (step 1.23). It stops a Tor who gets past the trigger.

#### B3.4 The broken bridge

The gap cannot be crossed on one level. The far end of the new ramp is 19 to 27 units away and a running jump carries 14 to 16. There are two ways over. Both go down to the low stone shelf on the village bank and up a ladder.

**Way 1, the slide line (wide margins).** A slide line belongs to the broken layer. It runs from (-697.6, 54.6, 747.6) down to (-641.0, 34.9, 751.8), over the river, to a small rock island (top 28.6, x -650 to -634, z 742 to 757).

1. From the farm side walk up the deck, top about 47. The corner round (-704, 747) is filled by a solid block about 8 units high; pass it on the side of larger z.
2. Running jump under the beginning of the line, for example from (-698, 753) toward the village and a little toward smaller z. The line hangs about 7.5 above the deck there, too high for a standing jump. A running jump catches it from nearly everywhere at x -702 to -686, z 750 to 762.
3. He slides 30 units a second for about 1.7 s. **Not to be let go before x -653**: deadly water lies below. At x about -647 a solid ball on top of two posts stops him, and he drops onto the island without a button. Square between x -653 and -647 lands him there too.
4. From the island's south-west side, for example (-648, 747), a running jump of about 15 units toward (-659, 738) lands on the shelf, top 28.3 to 28.7.

**Way 2, the long jump (narrow).** Full run off the deck corner near (-686, 47.5, 756) toward (-667, 739), stick held. The jump falls 18.8 and so carries up to 26 units; 24 to 26 are needed. It works only from the last 2 to 3 units of the deck and inside about 10 degrees. The other corner of the deck, near (-704, 743), looks nearer but lies inside the solid block.

**Then, for both:** ladder at (-666.7, 736.8), from 27.1 up to 48.1, onto the unfinished ramp, top 47.4. Down the ramp to the bank near (-652, 42, 685), and on to 696.

The river is deadly ground. The fall onto the shelf costs no health (no fall in this game does), and must not be shortened by a rule that ends a jump early.

**Way back:** a running jump from the ramp's end, for example from (-676, 47, 728) toward (-682, 751), lands on the low shelf of the farm bank, top 28.7. The ramp's corner round (-685, 720) is filled by a solid block. The bridge's pillar cuts the farm shelf in two; a jump of 10 to 14 units round its river side, from about (-698, 742) to (-709, 740), leads to the west half. From there up by (-743, 32.6, 758) and (-776, 39.7, 761). So the player is not shut in on the village side.

Take-off, let-go and landing points Medium: worked out from the ground, the solid volumes and the movement rules, not played. The line, the island, the ladder and the heights High.

After step 1.23 flag 17 is on. The bridge is whole at the next load of 1066, which the player meets by walking home.

#### B3.5 People

- **Brendel**: 143 on: lines 14, 15, 16 in turn. Else 127 on: 17, 18, 19 in turn. Else 20, 21, 22, then 21 and 22 in turn.
- **Tourin** (the lost rose, a side errand): the first talk shows line 35 and sets 409. With the rose (item 13) in the pack: 410 on, then line 31, whose text itself pays 350 NP. **Tor keeps the rose**: Tourin asks him to deliver it, and nothing takes it here. Otherwise lines 32 to 34.
- **Old Knight**: first talk sets 144. Lines 0, 1, 2, 3, then 1, 2, 3 in turn. Because 144 keeps his set away, he is missing from the next load on.

#### B3.6 Things and saving

Motes: Light (-547.3, 47.1, 740.8); Leaf (-674.6, 50.3, 621.9) and (-815.8, 45.7, 803.4); Fog (-641.8, 43.6, 459.9), (-668.9, 40.7, 701.6) and (-685.2, 29.3, 753.6). Only the last two Fog Motes are always there; the other four are behind the luck gate (part F, F8). A dig at (-710.9, 42.8, 807.7) needs its treasure map.

Save point: (-732.9, 47.0, 835.6), on the farm side. A game loaded there has the bridge still to cross.

### B4. Pack 696, the wilds by the village

- No character is ever loaded here in Act 1, no fight, no save point. One Leaf Mote at (-319.9, 45.9, 665.3).
- No area name is shown. Triggers 4 to 8 are large volumes that only choose the map picture.
- **While 137 is off at load**: object 0 is an invisible wall, 120 deep, across the side road, through (-321, 747), (-319, 751), (-277, 733) and (-280, 729). In front of it lies trigger 0, sphere radius 20 round (-297.7, 50.5, 745.6): on each first tick line 4.
- With 137 on at load, both are missing. 137 comes on in 1148 while 696 may still be in memory: then wall and line stay until 696 is loaded again. A builder who tests the flag every tick is kinder than the original; either is safe.
- Trigger 9 is a signpost near (-313.4, 47.9, 712.2): Square, line 3.
- The road the story needs, from (-566, 42, 599) to the west gate, has no test.

### B5. Pack 1023, the village: its states in Act 1

#### B5.1 The three states

| State | When | Base slot | Shop doors 1 to 8 | Arena | Theft trigger |
| --- | --- | --- | --- | --- | --- |
| A, before the theft | 127 off | set 2: six guards (Darol, Conely, Ulfric, Hector, Henkel, Wade; entities 2 to 7) | shut, line 5 | open | armed |
| B, chase | 127 on, 136 off | set 0: the thief Meerouladen (entity 0). **No guards** | shut, line 5 | shut, line 83 | does nothing |
| C, open village | 136 on | set 2: the six guards | open | open | does nothing |

State A is nearly never seen, because the only way in at that time is the west gate and the theft trigger fills the gate. Flags 137 to 150 change only talk, one zone set (B5.2) and the castle door inside state C. The village is friendly in all three states: no enemy is ever loaded.

The dark village begins with flag 10 and is not part of this section.

#### B5.2 Villagers: eight zones, two slots

Villagers come and go in two shared slots. Eight spheres load them. Four are "plain" (a set that stays until the hero leaves the sphere), four are "cycle" zones lying inside the plain ones (three small groups in turn that walk through).

| District | Plain sphere: centre (x, z), radius, set | Cycle sphere: centre (x, z), radius, sets |
| --- | --- | --- |
| Arena | (177.8, 349.2), 227.6, set 11 (Shanra the arena master, Gamzan of the wheel) | (176.4, 344.2), 154.2, sets 12, 13, 14 |
| South | (200.3, 959.4), 278.9, set 20 | (193.0, 901.1), 158.9, sets 21, 22, 23 |
| East | (492.9, 608.2), 247.9, set 15; **set 16 instead while 136 is on and 137 is off** | (446.5, 612.9), 132.2, sets 17, 18, 19 |
| West | (-108.7, 629.6), 238.1, set 7 | (-107.4, 629.6), 152.5, sets 8, 9, 10 |

Centres lie at y about 27.5; the spheres are full spheres.

- On a first tick a control thread takes the first free slot, or waits one tick at a time for one. The slot is taken **before** the set is read.
- A cycle zone draws its first group at random, loads it without "keep", brings its people in, waits 150 ticks and sends each along his own path. Who has arrived is taken away; when all have, the next group loads. It holds back while a text box is open.
- When the hero has left the sphere, the slot is emptied.
- The pack has 6 control places. A request made when all are taken is lost without a sign.
- Set 16 holds an Old Knight (entity 74) and Rory (75). The knight talks in lines 0, 1, 2, then 1, 2 in turn. He is there only between the catch and Kendrick's first talk. Rory sells treasure maps.
- **Small talk of the villagers** (Square; lines and base numbers: SPEC-0045, pack 1023, Proximity routines). Before the theft (7 off) they say nothing. With 7 on, each has three lines in turn; with 150 on, three others. From the second arena win on, a talk may be about the arena instead, with chance (wins - 1) in 6. Once five spins in a row were won at the wheel (flag 480), it may be about the wheel, one talk in three.
- While 138 is on and 141 is off, the guards Darol and Conely (entities 2 and 3) speak only about the sword, three lines in turn. The first of these lines also sets 644.

#### B5.3 Doors

Doors show the prompt and work by Square, refusals included; the castle door too, which shows "Enter" and says line 23 only after a press. After an entry through a door it is dead for 3.0 s; a refusal has no such pause, except at the sewer grate, which is dead for 3.0 s after every use.

| Door | Leads to | Test, else line | Hero comes back out at |
| --- | --- | --- | --- |
| 0 | castle (1098) | 150 on; else line 23 | record 16 |
| 1 | Tavern 1150 | 136 on, else line 5 | record 8 (-123.5, 29.4, 484.2) |
| 5 | Recruitment Centre 1148 | 136 on, else line 5 | record 11 (193.6, 32.2, 862.0) |
| 6 | Armourer 1131 | 136 on, else line 5 | record 10 (6.2, 28.6, 813.6) |
| 7 | Smithy 1133 | 136 on, else line 5 | record 9 (-131.8, 30.2, 738.4) |
| 2, 3, 4, 8 | the other four shops | 136 on, else line 5 | records 7, 13, 14, 15 |
| 9 | thieves' house | 13 on, else line 3 | record 12 |
| 10 | sewer grate | 35 on, else line 6 | record 17 |

- Doors 1 and 5 also refuse, with line 3, once flag 10 is on.
- The door test reads the flags when the button is pressed, so all shops open the moment the thief is caught.
- **Castle gate.** The gate is object 5. It stands in its end pose if 150 was on at the load of the village, else in its start pose. The start pose is down (closed); the end pose is raised by 14.1 (open, lower edge about 11 above the ground). 150 comes on inside 1148, and coming out of an interior is no load. So right after step 1.28 the gate still stands in its old pose. It is not solid, and the door behind it lets the hero in at once. Do not tie the door to the gate's pose.
- Out of every shop the camera is the normal one at distance 10.

#### B5.4 What else is there

- Signs: triggers 3, 4 and 6 to 16, Square, one line each, any number of times.
- The prize wheel: trigger 36, fee 15 NP, host Gamzan: SPEC-0059, section 2. Greetings by the arena master (sphere radius 15 round (176.6, 372.2), cleared by leaving radius 100) and by the wheel host (the same radii round (99.3, 366.5)): SPEC-0059, section 3.
- Motes: Smoke (388.4, 28.1, 554.2); Wind (-17.6, 47.3, 513.4); Light (444.9, 31.8, 553.5) and (412.3, 32.6, 779.2); Leaf (-129.0, 31.9, 527.8). All five are behind the luck gate: with luck 0 none of them is there (part F, F8).
- Save point: (-27.3, 25.4, 609.3), on the main square. It works in all three states, during the chase too.
- Triggers 0, 1, 2 (the blocked ways) stand at the gates in Act 1 as well but do nothing until flag 64.
- A comment by Tor about reaching a ledge (line 24, camera 5) exists on the disc. Nothing starts it. Leave it out.

### B6. The theft

#### B6.1 What starts it

Trigger 17 is a box across the west gate: x -230.3 to -207.0, y 21.8 to 76.0, z 562 to 657. On a first tick with 127 off, the scene runs. The gate is so narrow that nobody passes beside it.

The world change from 696 lies at x about -230, so on a first visit the hero stands in this box at the first contact pass. He also stands in both west spheres (B5.2) at that pass: no point of the box at street height is more than about 141 units from the two centres, against radii of 152.5 and 238.1. So in the same pass both villager slots are taken, the second one by a cycle zone. **The scene needs that.** It borrows the slot of the running cycle zone for the second thief.

#### B6.2 The cast

- Entity 0, Meerouladen, the runner. Set 0, loaded without "keep" into the base slot in place of the guards.
- Entity 1, Heermedjet, who bumps into Tor. Set 1, loaded with "keep" into the borrowed slot.
- Object 4, the parcel in flight.

If no cycle zone holds a slot when the swap runs, the original loads **neither** of them and the scene plays without actors, and the chase after it without a thief. In play this cannot happen, because of B6.1. A rewrite with other zone timing can get there; load both sets in any case. The scene does not wait for the two sets. Heermedjet is first needed at tick 1055 and Meerouladen at 1391; if a set is not read by then, his clips and walks are skipped without a wait and he is missing in the picture. Default: hold the scene in black at tick 62 until both are read.

The cycle zone's own routine is usually in its 150-tick wait when its slot is borrowed. It ends that wait, finds none of its people walking and takes away the first character of the slot, which is now Heermedjet. As his set is loaded with "keep", he is back on the next tick. That happens about 100 ticks into the picture of Tor walking, long before Heermedjet is shown. In a rewrite, stop the zone's routine while the slot is borrowed.

#### B6.3 Tick table

Tick 0 is the first tick in the trigger. "Cut to camera n" is: fade to black 0.7 s with wait (42 ticks), camera n, fade in 0.4 s without wait. Walks are at the slow walk, 5.0 units a second. Times from tick 271 on may be off by some ticks because Tor turns before he walks (Medium).

| Tick | What happens |
| --- | --- |
| 0 | Flag 7 on. Tor is held. |
| 1 | Fade to black, 1.0 s, with wait |
| 62 | The swap thread starts: Heermedjet's set, then the runner's set. Tor to record 488 (-222.8, 33.0, 603.9), weapon away. Fade in 1.0 s, not waited. Camera 8 (moving, 175 ticks). Tor walks toward record 489, 16.6 units away |
| 229 | (2.8 s are 167 ticks) Cut to camera 9, played at speed 0.3 |
| 271 | Tor to record 490 (-129.5, 27.5, 608.9), walks to record 491, 29.7 units, waited |
| about 625 | Tor's clip 158, waited (about 238 ticks) |
| 863 | Cut to camera 10 |
| 905 | Wait 2.5 s |
| 1055 | Camera 11: Heermedjet's clips 41 and 49, each waited (80 ticks each) |
| 1215 | Camera 12, waited (115 ticks), then 1.0 s |
| 1391 | Camera 13: Meerouladen's clips 49 and 41, each waited |
| 1551 | Cut to camera 14 |
| 1593 | Tor to record 492 (-67.6, 24.7, 603.1), walks to record 493 (-49.0, 24.7, 599.2), waited |
| about 1820 | Heermedjet set to fast run, runs to record 495 (-46.0, 24.7, 599.9); Tor's clip 109; 1.0 s |
| 1880 | Camera 15; one tick; white flash (3 ticks out, back at once); Tor's hurt clip 32; 0.3 s |
| 1904 | Camera 16. Heermedjet to record 496. **The parcel leaves the pack.** Object 4 on, played once at speed 0.45, waited (107 ticks) |
| 2011 | Sound 12. Tor back to record 493. Cut to camera 17. Object 4 to record 498, still, at its first pose. 1.0 s |
| 2113 | Cut to camera 19. Line 25 (Heermedjet), waits for the player. Camera 20, line 26, waits for the player |

From the closing of line 26 (tick 0 again):

| Tick | What happens |
| --- | --- |
| 0 | Cut to camera 18 |
| 42 | Meerouladen to record 499 (-33.1, 24.8, 626.6), fast run; 0.2 s |
| 54 | He runs to record 500 (-35.2, 24.7, 606.7); 0.6 s |
| 90 | White flash of 2 ticks. Object 4 off: he has the parcel. Camera 21, line 27, waits for the player |

From the closing of line 27 (tick 0 again):

| Tick | What happens |
| --- | --- |
| 1 | Heermedjet runs to record 499; 1.0 s |
| 61 | Camera 22. Meerouladen to record 501, walks toward record 502; 1.5 s |
| 151 | Fade to black 2.0 s, waited |
| 272 | Black bars off; one tick |
| 273 | Meerouladen to record 477, loops his clip 48. **Normal camera, Tor is free.** The swap thread gives the borrowed slot back to its villagers. Fade in 1.0 s, waited |
| 334 | Meerouladen set to fast run; every parcel left in the pack is removed; his walk mesh 6; **flag 127**; the chase thread starts |

Tor is free one second before 127 is on. Nothing can be done with that second: he stands on the main square.

The scene cannot be skipped. A save is not possible inside it, so 7 on with 127 off is never found in a saved game.

After the scene, the villagers of the borrowed slot are read again and at once replaced by the next group of their zone.

### B7. The chase

#### B7.1 The nine points

| k | Record | Point | Flag set when Tor is near | Straight distance to the next |
| --- | --- | --- | --- | --- |
| 0 | 477 | (-25.5, 29.0, 547.3) | 128 | 63 |
| 1 | 478 | (-4.5, 27.8, 487.6) | 129 | 72 |
| 2 | 479 | (30.2, 29.3, 424.7) | 130 | 80 |
| 3 | 480 | (104.7, 27.5, 395.7) | 131 | 66 |
| 4 | 481 | (164.9, 27.6, 423.4) | 132 | 102 |
| 5 | 482 | (257.3, 27.6, 380.8) | 133 | 104 |
| 6 | 483 | (353.3, 27.6, 421.2) | 134 | 156 |
| 7 | 484 | (359.7, 27.6, 577.0) | 135 | 93 |
| 8 | 485 | (441.3, 27.6, 621.8) | 136, the catch | - |

#### B7.2 The rule

Start at the first k whose flag is off (k = 8 if 128 to 135 are all on). Then for each k:

1. The thief walks to point k and turns to the point's heading. The script waits for the end of the walk (stop distance 1.1).
2. He is put on walk mesh 6 again. One of two taunts is drawn, clip 28 or 48, even chances.
3. While Tor is **more than 30.0 units from point k** (distance in three dimensions, from Tor to the point, not to the thief), the thief loops the taunt. The distance is measured once per tick. A Tor who is near already when the thief arrives costs no tick; otherwise the thief reacts one tick after the pass that found Tor near.
4. For k below 8: the flag of the point comes on, clip 44 starts, 0.2 s (12 ticks), next k. The walk cuts clip 44 off.
5. For k = 8: the catch.

- **There is no time limit, no failure and no way to lose him.** He always waits.
- He cannot be caught early. Touching, hitting or blocking him does nothing. Going straight to a later point does nothing either: the points count only in order, and only while he stands at the one in question. A Tor who waits near point 5 while the thief stands at point 2 must go back.
- He moves at **40 units a second**, twice Tor's run (19.3). Legs take about 1.5 to 4 seconds. His ordinary walk and his fast run have the same speed, so the missing "fast run" after a loaded game (B7.4) does not show.
- Tor keeps full control, camera included. Nothing is hostile. The deadly ground is the moat.

#### B7.3 The catch

| Tick | What happens |
| --- | --- |
| 0 | 136 on. Tor held in his idle clip |
| 1 | Fade to black 1.0 s, waited |
| 62 | The thief's set out, the six guards' set in (waited) |
| then | Parcel (item 32) given without a pop-up. If the plain East zone holds a slot, it is loaded again: 136 on and 137 off make it set 16 (Old Knight and Rory). At the ninth point Tor stands in that sphere, so it does |
| then | Movie 4 |
| after the movie | Tor is free; fade in 1.0 s |

#### B7.4 Leaving, saving, loading in the chase

- **Into 696 and back:** the chase thread stands still and goes on when Tor is back.
- **The shops and the arena** are shut, so no other way out of the village exists except by a gate.
- **Fresh load** (loaded game, or back from another district): the thief's set is loaded, this time **with "keep"**. When nothing loads any more he is placed on the first point whose flag is off, and the chase thread starts. No scene.
- **Saved at the square with five or more flags on:** the thief is placed more than 280 units from Tor and is taken away on the next pass. The script notices nothing: calls to someone who is not there do nothing and do not wait. He stands at his point again when Tor comes within 280 units, because he is brought back where he was taken away. The player sees nothing odd.
- **Fresh load through the south gate:** the gate lies 347 units from the place where the thief's set puts him, so he is not in play when he should be placed. The placement is lost. He appears on the main square at (-34.9, 29.4, 634.2) as soon as Tor is within 280 units of it. The points still work: each comes on when Tor is within 30 units of it, whether the thief is there or not. Points 0 to 3 lie within 280 units of that place, so on the way to one of them he comes into play, walks on to the next point, and the chase looks normal again. With only later points left to do, the chase can run to its end **without a visible thief**.
- **Fresh load through the north gate:** the same rule, but here it is close. Tor enters 285.5 units from the thief's place. The thief is in play only if Tor has walked about 6 units into the village (0.3 s of running) before the thief's set is read. A player who runs on normally sees him; one who stops at the gate loses the placement as at the south gate. High for the distance and the rule, Medium for the reading time.
- Default for a rewrite: place him on his point in every case.

The rule that saves this chase from every dead end is that the test looks at the **point** and not at the thief. Keep it.

### B8. The open village: shield, sword parts

#### B8.1 The Wooden Shield

Two ways. Tor may have no money at all, so both must work.

- **Armourer (1131):** the shield lies at (-5.4, 2.8, -6.1), 400 NP.
- **Arena:** the first won round gives it, if he holds neither a Wooden Shield nor the next better one (item 107); else 300 NP. See B10.

Kendrick asks only for **item 106**, worn or not. A better shield alone does not count.

#### B8.2 The three sword parts

They lie there from the first load, in every state, with no flag, each until it was picked up once; no later load brings it again. They may be picked up before the errand is given.

| Part | Place | How to get there |
| --- | --- | --- |
| Sword Tip (43) | (-8.5, 36.7, 550.0) | Ladder 1 at (21.7, 535.4), from the ground at 27.5 to a roof at 36.8. Go west over the roof to about (12, 535). Jump to the next roof, 12 units or less, about (-1, 530). Along it to (-9, 547) |
| Sword Guard (41) | (1.3, 45.6, 517.1) | From the second roof go to (1, 523). Ladder 2 at (-0.5, 520.8), from 36.5 to a top at 45.6. The part lies there |
| Sword Blade (40) | (-35.7, 36.7, 512.4) | On a wall top of its own, about x -39 to -33, z 507 to 513, height 36.6, 9 above the ground. Nothing else leads up: a jump with a ledge grab reaches about 7 above the street; the Guard's roof is 29 units away and a running jump with that fall carries about 21; there is no crate, ladder or double jump. **The slide line** leads there |

**The slide line** runs from (13.9, 52.5, 521.5) down to (-35.7, 46.6, 509.3), over the Guard's roof and ending above the Blade's wall. Only its first half (to about x -11) can be caught.

1. On the Guard's roof stand under the line, for example at (0, 45.6, 518). The line is about 5 above his feet and can be caught at 1.5 to 4.0 above them, up to about 1.4 to the side. So he has to **jump**; a standing jump is enough.
2. He hangs 3.5 below the line and slides west at 30 units a second.
3. **Pressing nothing is the safe way.** At the line's end, after about 1.2 s, he lets go by himself with his feet at 43.1 and lands on the wall top near (-36.4, 36.6, 509). He cannot fly past it: a house front stands on the wall's far side, up to about 53, and stops him.
4. Square lets him go earlier. He starts at 30 units a second and loses 1 unit a second in every tick, so with the stick centred he travels about 7 units while he falls.

| Let-go at x, stick centred | Let-go at x, stick held forward | Result |
| --- | --- | --- |
| east of -24.5 | east of -19.5 | Too short: he drops to the street, unhurt, and can climb again |
| -24.5 to -25.5 | -19.5 to -21.5 | He catches the wall's edge and pulls himself up |
| -25.5 to the end | -22 to the end | He lands on the top |

5. The landing is a hard one: he is held for 32 ticks and may be carried up to 4 units on; the house front stops that too. Then the Blade lies about 3 units away toward larger z. It is taken while he stands or walks, not during the landing.

High for the line, the wall, the house front and that no other way leads up; Medium for the single let-go points (worked out from the movement rules, not played; about half a unit either way).

The rule of the slide line: SPEC-0033, Behavior 9. Without slide lines the Blade cannot be reached and **the story stops here**. When luck brings it out, a Wind Mote lies at (-17.6, 47.3, 513.4), right under the line, and is taken on the way.

From all three places Tor can drop to the street, 9 units, or step down from roof to roof.

### B9. The four houses

In every house Tor lands on record 0, and the normal camera is set at distance 5.0. Talk is by Square. A talk holds Tor until its last box is closed. "In turn" counters start at the first line on every entry.

#### B9.1 Armourer Inga (1131)

- Exit door (1.5, 0, 17.5), leads to record 10 of the village.
- Greeting on every entry: in Act 1 before the chainmail line 9, with 150 on line 7. The greeting routine runs twice in the same moment, and the second run replaces the first one's line (8 or 6) before it can be read. Tor closes one box. A rewrite just shows the second.
- Talk: lines 32, 33, 34 in turn; with 150 on, 29, 30, 31.
- Stock: Wooden Shield; asked about it she says line 14, with 150 on line 13. The Knight's Plate appears only with 203 (lines 19 and 18).

#### B9.2 Rognus the Smithy (1133)

- Exit door (1.5, 0, 16.1), leads to record 9.
- He is loaded by a script set, so for some ticks after the entry he is missing while his greeting line already shows.
- Greeting, one line per entry: nothing yet: 12; 139 on: 10; 141 on: 8; 150 on: 6.
- Stock: Squire's Sword (item 99), 500 NP, at (5.4, 2.2, -11.5); asked about it he says line 18, with 150 on line 17.
- Talk, first match: 150: lines 28 to 30. 141: 31 to 33. **138**: he counts how many of items 40, 41, 42, 43 Tor holds. Four: all four gone, Man-at-Arms Sword given, 141, line 34. Three: line 35. Two: 36. One: 37. None: 38. Without 138: 39 to 41.
- The count needs 138, not 139. The hilt needs 139, so four parts are never there earlier.

#### B9.3 Officer Kendrick (1148)

He is entity 1 at (-0.1, 0, -34.9). First match from the top:

| Flags | Tor holds | What happens |
| --- | --- | --- |
| 150 on | - | Lines 15, 16, 17 in turn (12 to 14 with 151) |
| 143 on | signed letter (item 0) | 150 and 142 on, letter gone, 3 and 8 on, Regulation Chainmail given, line 18. This is step 1.28 |
| 143 on | not | Lines 19, 20, 21 in turn |
| 142 on | signed paper (item 38) | 143, 17 and 2 on, paper gone, line 22. This is step 1.23 |
| 142 on | not | Lines 23, 24, 25 in turn |
| 138 on | - | Lines 26, 27, 28 in turn |
| 137 on | Wooden Shield | 138 on, Sponsorship Paper (item 39) given, line 29 |
| 137 on | not | Lines 30, 31, 32 in turn |
| 137 off | Wooden Shield | Parcel gone, 137 and 138 on, Sponsorship Paper given, line 34 |
| 137 off | not | Parcel gone, 137 on, line 33 |

- He never takes the shield.
- Flags change and items are taken **before** the line is shown. Where a line's own text hands something over (for example the signed paper in Torak's line 4, Tourin's money in B3.5, the arena prizes in B10), it comes with that line. A player who switches off while the box is open has lost nothing but his save.
- One talk makes one step. With shield and nothing else done, one talk goes from nothing to 138.
- At step 1.23 the Letter of Consent exists only in the words of line 22 and as flag 143. No item is handed over in this room; item 0, the signed letter, comes at step 1.27 on the farm.

#### B9.4 Tark Gutterunner (1148)

He is entity 3 at (26, 1.9, -27.2).

| Flags | Lines and questions |
| --- | --- |
| 139 off | Lines 38, 39, 40 in turn |
| 139 on, 140 off | Line 41 (42 on later talks of the same visit), then the question of line 43: 100 NP for the hilt |
| - yes, 100 NP or more | 100 NP gone, Sword Hilt given, 140 and 644 on, line 44 |
| - yes, less | Line 45. The talk ends; the exchange is not offered. Tor has to talk again and answer no |
| - no | Question of line 46: his sword for the hilt |
| - - yes | The Wooden Sword (item 98) is taken, or if he has none the Squire's Sword (99). Hilt given, 140 and 644 on, line 47 |
| - - no | Line 48 |
| 140 on | Lines 35, 36, 37 in turn |

**The sword comes back.** At the end of every talk with Tark, when 140 is on, 143 is off and Tor holds neither item 98 nor item 99, this scene follows:

| Tick after the box closes | What happens |
| --- | --- |
| 0 | Line 60, waits for the player |
| then 0 | Tor walks to record 4 (13.2, 1.7, -16.0) and is held; Tark turns at his place; Yavik (entity 0) walks from (34.6, 1.9, -20.0) to record 6 (26.0, 1.9, -20.9), waited, about 265 ticks: he walks at 1.71 units a second |
| about 265 | Line 61, waits for the player |
| then | Yavik to record 5 (21.0, 1.7, -16.0), waited, about 210 ticks; line 62 |
| after line 62 | The traded sword is given back: item 98 or 99. Yavik goes home to record 7. Tor is free |

- Two quirks to keep. A yes to the exchange with neither sword still gives the hilt. And the scene also runs after a purchase with money if Tor holds neither of the two swords; he then gets a **Squire's Sword**, because that is the scene's starting value.
- So a Tor without money always gets the hilt, and never ends up without a sword.
- Yavik's own talk: line 59, with 139 line 58, with 150 lines 55 to 57 in turn.

#### B9.5 Master Torak (1150)

He is entity 4 at (-21.5, 1.1, 2.3), loaded while 142 is off at the entry. Exit door (6.5, 0, 6.8).

| Flags | Tor holds | What happens |
| --- | --- | --- |
| 138 off | - | Line 8 |
| 138 on, 139 off | - | 139 on, line 0. This is step 1.18 |
| 139 on | not the Man-at-Arms Sword | Lines 1, 2, 3 in turn |
| 139 on | Man-at-Arms Sword (item 60) | Items 60 and 39 gone, 142 on, Signed Sponsorship Paper given, line 4 |
| 142 on, same visit | - | Lines 5, 6, 7 in turn |

At the next entry he is gone. Pat, Bert, Dumpus and Tina are always there; they wander or loop idle clips: SPEC-0042, section 1150.

### B10. The village arena (1176)

The fighters, their thinking and the timing of their blows: SPEC-0063. Here is what joins it to the village.

- **Asking.** Shanra, entity 66, stands in the Arena district's plain set. With 385 on (all five rounds won) there is no question, only line 37 (44 right after the last win). Otherwise he asks: the highest of 384, 383, 382, 381, 380 that is on gives line 38, 39, 40, 41 or 42; none of them, line 43. As long as the village has not been loaded again since a fight, the question is 82 after a win and 45 after a loss.
  - No: lines 52 to 57 in the same order (384 first, none last). Nothing happens.
  - Yes: lines 46 to 51 in the same order. **Only then** is the chase tested: while it runs, line 83 and no load; else 1176 is loaded.
  - No flag is needed. Round = highest of 384, 383, 382, 381 that is on, else round 0.
- **Start.** Black at once. Three sets are read one after the other: six spectators; five spectators and the host; the one fighter, entity 12 + round at (205.6, 27.9, 322.5). The fighter is held as soon as he is read.
- **The watcher runs from the first pass**, when the fighter is not yet loaded. "Dead?" about someone who is not there must answer **no**, or the round is won before it starts.

| Tick after the last set is read | What happens |
| --- | --- |
| 0 | Tor held, on record 0 (177.7, 27.9, 311.1). Fade in 0.7 s. Camera 6, waited (357 ticks) |
| 358 | Cut (42 ticks). Fighter on record 2, camera 4, his entry clip, waited: 152, 224, 84, 144 or 172 ticks for rounds 0 to 4 |
| then | Cut. Camera 5, Tor's clip 182, waited (about 119 ticks) |
| then | Cut. Camera 7, line 53, 52, 51, 50 or 49 for rounds 0 to 4, waits for the player |
| 42 after the box | Fade in; in one step the fighter is let go, the normal camera is back and Tor is free |

- The fighter does nothing until Tor moves or comes near.
- **Won:** the kill counts one pass later; 1.0 s; Tor held, weapon away, cut, fighter gone, Tor on record 0, camera 5, clip 182, line 56 (55 with 150). Then result 1 is posted and the village loaded.
- **Lost:** Tor's death is caught by the pack. He loops the death clip, 41 ticks later the round is lost. No game over. 380 on, cut, both on their records, camera 5, Tor's sad clip, 3.0 s, cut, camera 4, the fighter's winning clip, a line 61 to 57 by round. Then result -1 is posted and the village loaded.
- **If both fall at nearly the same time, Tor wins.** His own death counts only 0.7 s (41 ticks) after he falls. If the fighter is found dead before that, the round is won. It is lost only if the fighter is still alive when the 41 ticks are over. If Tor falls inside the 1.0 s after a won count, the round stays won.
- The pack posts "back from the arena". No one can leave the ring, and there is no save point.

**Back in the village** (a fresh load): Tor gets **full** health, stands on record 6 (174.9, 29.1, 378.5), weapon away. After 2.5 s the result talk starts by itself:

| Result | Prize | Flag | Line |
| --- | --- | --- | --- |
| Round 0 won | Wooden Shield, or 300 NP if he has item 106 or 107 | 381 | 62 or 63 |
| Round 1 won | 500 NP | 382 | 61 |
| Round 2 won | 750 NP | 383 | 60 |
| Round 3 won | 1000 NP | 384 | 59 |
| Round 4 won | 2000 NP | 385 | 58 |
| Lost | - | 380 | 64 to 68 |

The script sets the flag; the prize is part of the line's own text and comes when the line is shown. The prize and the rank flag are given here, not in the arena. A rewrite that saves or quits between the two loses both.

### B11. What a saved game brings back

| Saved where, when | What a load gives |
| --- | --- |
| Outskirts, first visit | Farm side of the broken bridge. A Crokabek killed before the save stays dead; one left alive is at home with full health |
| Village, chase running | The main square; the thief at the first point not yet done (B7.4). Tor stands 62 units from point 0 and farther from the others, so nothing comes on by itself |
| Village, after 136 | Guards, all doors open. Sword parts already taken stay away |
| Village, after 150 | As before, and the castle gate now in its end pose |

Kept in the save: every flag and item named here. Not kept: talk counters, the arena greeting, which villagers were walking. The board with the arena result is not saved.

**Can the player get stuck?** No case found. The shield, the hilt and the bridge each have a way that costs nothing.

### B12. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| The bridge cannot be crossed | The slide line of the broken layer to the rock island, a jump to the low shelf, the ladder. Or the long jump **downward** to the shelf, where the longer fall gives the length (B3.4) |
| Tor slides past the island into the river | The ball on the posts is solid and stops a sliding hero (B3.4) |
| The bridge looks repaired but Tor falls through, or the other way round | One layer choice for drawing, floor and walls, made at load from flag 17 |
| The theft plays without the two Meercas | Their sets come 62 ticks into the scene, into the guards' slot and a borrowed villager slot. Load them in any case (B6.2) |
| Heermedjet vanishes in the scene | The zone routine whose slot was borrowed takes him away; stop it, or let him stream back |
| The theft does not start, or starts late | On the first contact pass Tor already stands in the box. "Standing in it at arrival" must count as a first tick |
| The theft starts again on a later visit | It is tied to 127, not to 7 |
| The thief runs on without waiting, or is lost | He waits at each point without limit; Tor must be within 30 units of the point |
| The thief stops for ever | The test looks at Tor and the point, never at the thief. A missing thief must not make the walk wait |
| The thief crawls at a villager's pace | 40 units a second, from his own walk clip |
| The chase starts from the beginning after a load | Resume at the first of 128 to 135 that is off |
| The Blade cannot be reached | The slide line over the Guard's roof (B8.2) |
| Tor flies over the Blade's wall at the end of the line | The house front behind the wall is solid, and his speed falls after the let-go (B8.2) |
| A Tor without money is stuck at Kendrick | The arena is free, open after the catch, and its first win gives the shield |
| Kendrick refuses a Tor who has shown the shield | Only the Wooden Shield counts, in the pack or worn |
| Tor stays without a sword after the exchange | The scene that gives it back runs at the end of the same talk |
| The shops stay shut after the catch | Test 136 when Square is pressed, not at the load |
| The castle stays shut after the chainmail | The door tests 150; the gate's pose follows only at the next load and is not solid |
| Arena won at once | "Dead?" for a fighter not yet loaded is no |
| Game over in the arena | The pack catches Tor's death; he goes home with full health |

### B13. Test list

1. Fresh 1066 with 17 off. Running jump from (-698, 753) under the line, then no button. Result: Tor slides, is stopped near x -647 and stands on the island at 28.6. A running jump from (-648, 747) toward (-659, 738) brings him to the shelf, the ladder to 47.4. The same with Square at x -670: he falls into the river and dies.
2. The same start, full running jump from the deck corner (-686, 756) toward (-667, 739), stick held. Result: Tor lands at height 28.7, alive. A jump from there straight at the ramp's end, height 47: he falls short.
3. 143 on, 145 off; walk into the sphere at (-611, 391). Result: line 6 or 7, Tor walks to (-632.7, 429.6), free. Walk in again: the same again.
4. 127 off, parcel in the pack; walk through the west gate. Result: the scene of B6.3; at its end 7 and 127 on, parcel gone, no guards, thief at (-25.5, 547.3).
5. 127 on, 128 to 135 off, thief at point 0. Tor stands 30.5 units from the point for a minute: nothing. He steps to 29.9: 128 comes on and the thief leaves 12 ticks later.
6. The same, Tor goes straight to point 3: nothing comes on.
7. All of 128 to 135 on, Tor reaches point 8. Result: 136, black, parcel back, movie 4, guards there, Tor free. The door of the Tavern opens; before the catch the same door gave line 5.
8. Load a save with 127 to 130 on and 131 off. Result: no scene; the thief stands at (104.7, 395.7).
9. Load a save on the square with 127 to 132 on. Result: no thief near; he stands at (257.3, 380.8) when Tor gets there; the chase goes on.
10. During the chase, no round fought yet, talk to Shanra: question 43; yes: line 51, then line 83, no load.
11. 0 NP, no shield, 136 on. Win round 0. Result: full health, record 6, after 2.5 s line 62, Wooden Shield, 381 on.
12. The same with a Wooden Shield: 300 NP and line 63.
13. First talk with Kendrick with the shield: parcel gone, 137 and 138 on, item 39, line 34. Without: 137 only, line 33; come back with the shield: line 29.
14. Better shield (item 107) only: lines 30 to 32, no 138.
15. Tark, 99 NP, yes: line 45, 140 stays off. Talk again, no, yes: hilt, line 47, then the scene; the same sword is back at its end.
16. Tark, 100 NP, yes, while Tor holds neither item 98 nor item 99: hilt, line 44, the scene, and a Squire's Sword.
17. Rognus with 138 and three of the parts: line 35, nothing taken. With four: line 34, sword, 141.
18. Torak with 139 and the sword: line 4; leave and come back: he is gone.
19. Hand in the signed letter: 150, 142, 3 and 8 on, chainmail. Walk to the castle without another load: the gate is in its old pose, the door opens.
20. In the arena stand still after the start: the Rogue does nothing. Die: no game over, 380 on, the village with full health, no prize.
21. From the Guard's roof jump on the spot at (0, 518) and press nothing more. Result: Tor hangs, slides west and stands on the Blade's wall top at 36.6, near (-36, 509); the Blade is about 3 units away.
22. The same with Square at x -20, stick centred: he drops to the street, unhurt. With Square at x -28: he lands on the wall top.
23. In the arena let Tor fall and the fighter die 20 ticks later. Result: the round is won. With the fighter alive 60 ticks later: lost, 380 on.
24. Tourin with the rose: 410 on, 350 NP more, the rose is still in the pack.

### B14. Open points

1. The single take-off and let-go points at the bridge and for the Blade come from reckoning, not from play. Medium. Default: let the jump, fall and slide rules decide, and run tests 1, 2, 21 and 22.
2. How often the thief is in play after a fresh load through the north gate during the chase: it depends on the reading time of the disc (B7.4). Default: place him on his point always.
3. Exact ticks of Tor's walks in the theft scene, some ticks either way. Default: run the walks and wait for their end.

## Part C: Shadowglen with the Juppie Monster, and Cogham with the Ixi Chieftain (steps 1.25, 1.26 and 1.46 to 1.50)

### C0. Scope and how to read this

This part covers two trips of Act 1:

- **Lucy.** Shadowglen Woods (pack 1184), the nest under it (1217) with the Juppie Monster, and the way out to the farm. The Farm Road pack 934 is only touched (C2.6).
- **Cogham.** Drackon Ridge (893) as the way there, the approach (851), the village (842), and the Steppes (800) with the Ixi Chieftain.

The two bosses have their own specs: SPEC-0015 (Juppie) and SPEC-0014 (Chieftain). Here stands how place, script, helpers and boss work together. Way points are in SPEC-0058 (goals 42 to 47 and 79 to 84), all talk lines of the villagers in SPEC-0045, pack 842.

- Positions are (x, y, z), y up, in the pack named. One tick is 1/60 s. A yaw of 0 looks along +z, 90 along +x.
- "Flag n" is a story flag and is saved. A "private word" belongs to a level script and starts afresh with every load of the pack. "Level state n" is a switch between a boss and his level script; it also starts afresh with the load.
- "Record n", "trigger n", "object n", "camera n", "line n" are the pack's own numbers. "Set n" is character set n of the pack (region pack + 1 + n). "Entity n" is a character number of the pack.
- "First tick" is the first tick of a new contact with a trigger; "each tick" is every tick inside (SPEC-0069 part I, I3.8).
- A **cut** to camera n is always: fade out 0.7 s, waited (42 ticks); camera n starts; fade in 0.4 s, not waited.
- Fades out that are waited for: 0.5 s goes on after 31 ticks, 0.6 s after 37, 0.7 s after 42, 1.0 s after 61, 1.5 s after 91. A wait may be 1 tick longer or shorter where two steps meet.
- "L" in a table is the time the player needs for a line. "R" is the time of a disc read.
- Confidence is High unless a line says otherwise: from the game code and the disc, not watched in play. Walking routes are Medium-High.

**Six rules that explain most of this part:**

1. **A running script camera holds the hero.** A still shot holds him on every tick, a moving shot as long as it moves. If a script puts him in the free state while a shot runs, he is held again on the next tick. He stays held until the normal camera is asked for with release, or another call frees him after the shot has ended (SPEC-0027). A held hero takes no hit.
2. **A fade does not hold him.** Several scenes here start with a fade and no hold. Until the first shot starts he can walk, fight and be hurt.
3. **A call on a character who is not there does nothing, and a wait on it is over at once.** Several scenes here rely on it.
4. **"Is he dead?" is answered by the kill mark.** It counts one pass after the death and stays, also when the body is long gone.
5. **A loaded game brings the kill marks back; a pack that is read again on foot has forgotten them.** A scripted way out that replaces the pack (the burrow, both exits of the nest) writes them down as a save does (part F, F3). Private words, level states and the health of the living are new in both cases.
6. **In all these steps the player is Tor alone.** Nobody can take over, so his death is game over: the page comes about 63 + 91 ticks later, and Continue goes back to the last save or load.

### C1. The route as a checklist

| Step | Pack | What the player does | Needs | Comes on |
| --- | --- | --- | --- | --- |
| 1.25 | 1184 | Walks from the crossing (696) through the woods to the burrow | 145 on | 661 at the first load of the pack; 645 with line 14 |
| 1.25 | 1184 | Walks into the burrow at (-846.8, -155.2) | 220 off | - |
| 1.26 | 1217 | Crosses the start line; beats three groups of Tentacles and the Juppie | 145 on, 82 off, 83 off | 81 at the load; 82 and 147 when it is beaten |
| 1.27 | 1217 to 909 | Leaves by the north side | - | (part A) |
| 1.46 | 893 | Crosses the bridge that Guardsman Oliver barred | 193 on | 46 at the load |
| 1.46 | 851, 842 | Walks up the road into the village | - | 197 at the load of 842, 53 at the south gate |
| 1.47 | 842 | Kills seven of the nine raiders | 54 off | 54, 198 |
| 1.48 | 842 | Goes to the Mayor | 54 on, 199 off | 199 |
| 1.49 | 851, 822, 837, 800 | Climbs to the camp: lever and water wheel in 822, the wall in 837 (C7.1) | 55 off | 621, 636 |
| 1.49 | 800 | Beats two Henchmen and the Chieftain | 55 off | 55, 200; eye patch |
| 1.50 | 842 | Comes in by the east gate | 55 on, 56 off | Red Negg, 56, 201 |

What the scripts do **not** ask for: the burrow asks for no flag of the story; the bridge asks only for 193, not for Torak's order (194); 842 never asks how the hero came in; 800 asks only for 55. So the Chieftain can be beaten before the raid (C10).

**Save points near:** 1184 at (-734.7, 321.3), (-893.0, -157.9), (-820.7, -315.3); 893 at (318.3, 1085.8), (775.0, 822.9), (777.2, 836.1); 851 at (173.2, 81.1, 1399.4), 48 before the south gate; 800 at (391.4, 2354.6) and (460.4, 2316.9). **None in 1217, none in 842.**

### C2. Pack 1184, Shadowglen Woods

#### C2.1 Ways

| Way | Where | What it does |
| --- | --- | --- |
| On foot | cells at the edges | 696 (the crossing) and 1225 (inner woods) |
| Burrow | trigger 11: upright cylinder, base (-846.8, 82.0, -155.2), radius 20, height 8 | first tick: leaves message kind 3 = 0 for 1217 and loads it. **No button, no flag asked** except 220 off |
| From 1217 | record 50 (-879.4, 90.8, -141.3), looking along -x | arrival with message kind 3 = 2 |

**On foot from 696 to the burrow is a climb, not a walk.** The burrow plain (y 80 to 84) lies about 35 above the woods of the crossing, and nothing joins the two directly. Points are (x, y, z): from (-706, 55, 318) by (-832, 47, 276) to (-898, 47, 228); two pull-ups onto the hill, (-904, 53, 222) and (-916, 61, 222); to its west edge (-1055, 62, 186). There a **slide line** crosses the deadly stream, from (-1052.7, 73.4, 191.5) to (-1093.1, 53.5, 122.2): jump under its first half, let go at the end. Then (-1096, 39, 36), (-1150, 44, 24), a pull-up to 51, (-1216, 52, -36), (-1246, 55, -72), a pull-up to 62. A **climbing wall**, middle (-1259.5, -83.0), 15.3 wide, leads from y 61.6 to 90.6. From its top east: (-1228, 91, -90), down to (-1210, 83, -78), a pull-up to (-1186, 91, -72), (-1132, 96, -54), (-1060, 82, -60), (-1012, 84, -90), (-916, 82, -144). Without the line or the wall Lucy cannot be reached. (High for the line, the wall and the ground; Medium-High for the way and for there being no other, computed.)

The burrow works before Lucy is missing and after she is free. (Before 145 the path in 1066 turns Tor back, so he does not get here.) The second save point is 46 from the middle of the entrance, 26 outside its edge: nobody who loads there falls in.

**Arrival from the nest.** The load names landing plane 2, which this pack does not have, so the hero first stands on record 0. The arrival step then waits 1 tick, puts him on record 50 facing (-0.997, 0, 0.076), free, sets the normal camera at distance 6 and clears the messages. A rewrite must not stop at the missing plane.

Triggers 7, 8 and 9 (Act 3 entrance, movie 40) are only switched on if 220 is on at the load. In Act 1 they must be dead: the save point near the burrow lies inside trigger 7.

#### C2.2 At every load

1. Two set places are made: one for the zone, one for the story.
2. **Story set**, once per load, by the first flag that is on: 84 set 30; 83 none; 82 set 15; else set 7. While 512 is on and 513 off (Elspeth's Growth Pod, asked for after 1.50) set 15 becomes 16 and zone set 13 becomes 14: the same enemies, some of them dropping a pod. Item 73 in the pack sets 513.
3. Triggers 2 to 6 (zones), trigger 11, the arrival step, trigger 0.
4. Flag 661, if it is off. This is a journal flag; it comes as soon as the pack is read, long before the hero is there.
5. Every tick: ground and walls of the entrance show their Act 1 form while 277 is off.

**Trigger 0**, an upright plane 60 wide and 30 high, centre (-779.4, 51.3, 229.1), on the path from 696. First tick, with 145 on and 645 off: 645 on, line 14. Once per game. Without 145 it does nothing and can still fire later.

#### C2.3 The zones

Only the enemies of **one** zone live at a time, plus the story set.

| Trigger | Place | Set before the win | Set after the win (82) |
| --- | --- | --- | --- |
| 5 | cylinder (-670.9, 157.6), radius 206 | 4: ten Flower Monsters | 12: ten |
| 3 | box round (-937, 297) | 1: three Flowers, Poison Flower (-980.4, 122.2), Spore Monster (-922.5, 218.1), Plant Gunner (-891.5, 298.4), five in reserve | 10: three |
| 2 | box round (-952, -218) | 0: three Flowers, Plant Gunner (-978.0, -158.9) | 9: three |
| 4 | box round (-1196, -79) | 3: twelve Flowers, Poison Flower, Plant Monster (-1179.6, 19.3) | 11: seven |
| 6 | cylinder (-1354, 180), radius 108 | 5: Flower, Spore Monster (-1275.9, 255.2), five in reserve | 13: two, five in reserve |

Story set 7: a Spore Monster on guard at (-916.3, -100.4), 88 from the burrow, with five in reserve. It lives whatever the zone is. Set 15 has the same and two Flowers more, at (-856.9, 298.7) and (-861.2, 330.1). Health: Flower 16 or 23, Poison Flower 25, Spore Monster and Plant Gunner 35, Plant Monster 50. How they hide, wake and call: SPEC-0064.

**The rule.** First tick of a zone trigger: wait until no zone is being read; then empty the zone place and read the set for this trigger.

- The triggers overlap. The zone that was **entered last** wins, not the one he stands in the middle of. Walking out of zone 2 into a zone in which he already stands loads nothing.
- Emptying takes away also the enemies that are chasing him. That is right.
- Coming back into a zone reads it again: the living are new at their places with full health, the killed stay away as long as the pack has stayed in memory.
- Every enemy must be able to die without anything happening. **Nothing here is counted, and no gate waits.** The whole walk can be done without a fight.
- The records in reserve lie at (0, 0, 0). They are for the Spore Monster's call and must never appear by themselves.

#### C2.4 First, later, after a load, after a death

| Case | What is there |
| --- | --- |
| First visit | sets 7 and the zone's |
| Later, on foot, pack still in memory | the killed stay away |
| Later, pack read again on foot | all are back |
| Out through the burrow, back out of the nest | the burrow has written the marks down: the killed of the same set stay away. After the win the sets are others, and all of them are new |
| Load at a save point here | the killed at the time of the save stay away. The first save point lies in zone 5, the second in zone 2: the zone fires on the first pass. The third (-820.7, -315.3) lies in no zone: only the story set lives until he walks into one |
| Game over in the nest | the last save. If it was here, the walk is short |
| After the win | sets 15 and 9 to 13: fewer and mostly the same kinds |

#### C2.5 Tick table: burrow

| Tick | What |
| --- | --- |
| 0 | First tick in the cylinder: message, load asked for |
| 0 to 7 | The old level goes on; Tor can still walk and be hurt |
| then | Black, 1217 is read, Tor stands on its record 0 |

#### C2.6 Pack 934 on the way

The direct way of 1.25 is 909, 691, 1066, 696, 1184; 934 is not on it, and the way home from the nest lands in 909. A player who goes through the fields finds them by the same flags: Lucy's set 3 is read while 2 is on and 145 off, set 2 after it, so **from 1.24 on Lucy must not stand in 934**. The plants (set 6, until 372) and the Crokabeks (set 4, until 378) are the errands of SPEC-0059 and SPEC-0050 and depend on nothing here. The hiding game goes on until 220. All of it: SPEC-0045, pack 934. Save point (-1537.2, 49.5, 1123.2).

### C3. Pack 1217, the nest: the place

A round bowl, x -25 to 25, z -37 to 38, floor near -0.6, with a tail to the south (from the woods) and a corridor to the north (to the farm). Walls, props, meshes and drums: SPEC-0015, "Arena build guide", items 1 to 3.

| Record | Place | Use |
| --- | --- | --- |
| 0 | (12.7, 0.1, -33.0) | arrival from the woods |
| 88, 89, 90 | (5.5, -22.6), (0, -2.5), (0, 6.3) | opening: start, end of the walk, place for the fight |
| 13 | (7.3, -6.8) | Tentacle of stage 1 |
| 14, 15 | (-7.0, -14.7), (-17.9, -2.4) | Tentacles of stage 2 |
| 16, 17, 18 | (16.2, 4.9), (11.5, -19.1), (-15.4, 9.5) | Tentacles of stage 3 |
| 93, 94 | (5.1, 8.8), (17.0, 11.5) | end scene: stand, walk to the cage |
| 91, 92, 95 | (1.5, 10.8), (-5.0, 10.8), (4.5, 35.4) | Lucy's place, Tor's place, Lucy's way out |

**Who is in it.** Entities 0 to 2 Tentacles (18 health), 3 Lucy on the ledge at (27.3, 9.0, 11.9), 4 to 6 the farm people of Act 3, 7 the Juppie (190 health) at (4.3, 1.9, 25.9).

**The fight is due** when 83 is off, 145 on and 82 off. 83 belongs to Act 3 (it comes on here at a load with 248 on). The question is asked once, at the load.

| | Fight due | Not due (before 145, or after the win) |
| --- | --- | --- |
| Characters that may appear by themselves | Lucy only. Tentacles, Juppie and the farm people are refused until the script asks for them by number | **none at all** |
| Start line | armed | not there |
| Vines, cage | hidden vines, Lucy's cage swaying, Lucy waving (clip 94, for ever) | not there: an object that no script has shown is neither drawn nor solid |
| Barriers | open | open |
| Both exits | open | open: the nest is a short way between woods and farm |

**Exits**, both on contact and without a button:

| Plane | Middle | To |
| --- | --- | --- |
| 0, north | (5.5, 50.7) | farm 909, message kind 2 = 50: record 4 (-1790.2, 68.7, 884.5) |
| 1, south | (16.7, -44.3) | woods 1184, record 50 (C2.1) |

**The start line** is an upright plane 54.3 wide and 16 high from (-20.9, -33.7) to (30.9, -17.4), right across the bowl. Tor stands about 10 before it when he arrives. Any contact sets the private word "begin". Until then he may turn round and go back. The two threads that build the scene start at the load, not at the line: the Juppie's set is already being read while he walks.

### C4. The Juppie fight through the script

#### C4.1 The words

The script keeps these private words; the boss reads and writes level states.

| Level state | Set by | Meaning |
| --- | --- | --- |
| 1, 5, 10 | script | stage 1, 2, 3 may begin: the boss comes up |
| 2; 6, 7; 11, 12, 13 | boss | the slam has hit the vine of this place: its trap breaks |
| 3, 8 | boss | health at or below 5/6 (158), at or below 1/2 (95): the stage is over |
| 4, 9 | script | the Tentacles of stage 2, 3 have been sent |
| 14 | boss | dead in stage 3 |
| 15, 16, 17 | boss | stage 1, 2, 3 used up without enough damage: a **set-back**. With it the boss himself clears the start state of that stage (1, 5 or 10); the script raises it again when the new Tentacles are dead |
| 18 | script | end pose |

**One step per tick.** Each tick the fight thread takes the first line that fits, and only that one:

1. Beaten (14 was seen): 82 on, 147 on, **then** the end scene.
2. A repeated stage is ready: its level state is raised at once, without a scene.
3. A first-time stage is ready: its scene (C4.4).
4. Otherwise the monitor:
   - 14: the private word "beaten" is set. Else 15, 16 or 17: send that stage's Tentacles again, clear that level state and the states of its vines, let the traps grow again.
   - Else, stage 1 not begun: is Tentacle 0 dead? Then stage 1 is ready.
   - Else, stage 2 not begun: break the trap of vine 0 when 2 comes on. When 3 is on, send two Tentacles; then wait until both are dead **and** the traps of vines 1 and 2 have closed.
   - Else, stage 3 not begun: break the traps of vines 1 and 2 when 6 and 7 come on. When 8 is on, send three and break the traps still left of stage 2; then wait until all are dead **and** the traps of vines 3, 4 and 5 have closed.
   - Else (stage 3 runs): break the traps whose states (11, 12, 13) come on.

Vines without a trap do not stay: vine 0 is taken away at once, without a clip, when the Tentacles of stage 2 are out; vines 1 and 2 when those of stage 3 are out.

A scene stops this thread. While a scene runs, nothing of the monitor happens.

#### C4.2 Sending a Tentacle

Three calls in one tick: bring entity n in by number; put it on its record, free; make it hostile.

- Bringing in by number **clears the kill mark**. That is why entity 0 can be used in every stage and in every set-back. A rewrite that brings them in by distance gets no second group.
- The hostile order does not start the fight. The Tentacle takes its hidden start state on its first own tick; it then comes up in 156 ticks (SPEC-0015, Tentacles).
- The mark is cleared only when the character really gets a place: at most six live at a time. In this fight that is always so. A dead Tentacle's body leaves about 293 ticks after its death, and the shortest way from its death to a set-back takes about 490 (the boss comes up 156, slams 139, lies stunned at least 120, gets up 71). So the old body can never be in the way, nor mark the new one as dead.
- They cannot leave the middle of the bowl.

#### C4.3 Counting

| Stage | What must be so | How long after the last death |
| --- | --- | --- |
| 1 | entity 0 dead | next pass |
| 2 | 0 and 1 dead; both traps shut | about 32 to 35 ticks: a trap begins to close when **its** Tentacle is dead, 0.4 s to the snap and 0.53 s for the clip, together |
| 3 | 0, 1, 2 dead; three traps shut | the same |

A closed trap is a solid drum. It is the thing the Juppie must hit with its head: 1, 2 or 3 drums per stage, on vines 0; 1, 2; 3, 4, 5. When a hit lands, the boss sets the vine's state and the script breaks the drum. How he aims and how long he lies stunned: SPEC-0015.

**The numbers that decide the stages** are 158, 95 and 0. A stage whose drums are used up above its number is set back: the Tentacles come again, the drums come again, his health stays. **There is no time limit and no limit of set-backs**, so the player can never run out of drums.

A slam that meets no unused drum costs nothing and counts for nothing: he only slams again. Each drum counts once. When all drums of the stage are used, or his health is at or below the number, he decides when he is next free: at or below it the stage is over; above it he raises the set-back and goes down. The fight cannot get stuck between the two.

#### C4.4 Scenes between the stages

They come only the first time each stage is reached.

| Tick | Stage 1 | Stages 2 and 3 |
| --- | --- | --- |
| 0 | Fade out 0.7 s; **Tor is still free** | the same |
| 42 | Camera 10 (still): held. Bars. Fade in 0.5 s | Camera 6. Bars. Fade in 0.5 s |
| 83 | Trap of vine 0 plays its hit clip, about 61 ticks | Line 8 (stage 2), line 9 (stage 3) |
| about 144 | The trap begins to close. Black 0.7 s, fade in 0.4 s | L: black 0.7 s, fade in 0.4 s |
| about 186 | Camera 6, line 7 | L + 42: bars off, normal camera: **free**; level state 5 or 10 |
| L | Black 0.7 s, fade in 0.4 s | - |
| L + 42 | Bars off, normal camera: **free**; level state 1 | - |

Tor stays where he stands; he is not moved. The Juppie comes up in 156 ticks from the level state on. In stage 1 the drum closes behind the cut and the line. In a repeated stage 1 the trap closes and the state comes in the same tick.

#### C4.5 Opening, tick by tick

| Tick | What |
| --- | --- |
| 0 | Line crossed. Next step of the thread: Tor held, fade out 0.5 s |
| 31 | Black. **Tor's health and magic full.** Wait until nothing is being read (normally over at once) |
| 31 | Juppie brought in; bars; Tor to record 88; weapon away; fade in 0.5 s, not waited. Both barriers begin to close: **solid at once**, full height after about 4 s. Camera 4 (197 ticks). The eleven vines grow one after the other, 10 to 20 ticks apart |
| 31 + W | Tor walks to record 89, 21 units (W about 90; Medium). Held again |
| + 30 | Camera 7 at half speed, 233 ticks, waited |
| + 42 | Cut to camera 10; 180 ticks |
| | Camera 8 at double speed, 99 ticks, waited; 60 ticks |
| + 42 | Cut to camera 6, line 6: L |
| L | Tor to record 90, facing +z; weapon out. Fade out 0.7 s |
| L + 42 | Camera 9, 30 ticks |
| L + 72 | Juppie comes up, clip 5, 156 ticks, waited; then its waiting clip |
| L + 228 | 60 ticks, then camera 12, 331 ticks, waited |
| L + 619 | Tor's clip 158, not waited; 120 ticks |
| L + 781 | Cut to camera 11 done; 60 ticks |
| L + 841 | Juppie goes down, clip 6, 132 ticks, waited; hidden clip 7; released |
| L + 973 | Tentacle 0 sent to record 13. Bars off over 1.0 s. Normal camera: **Tor free**. Word "opening done" |

From the line to control: about 13 s before line 6 and 16 s after it.

- **He cannot run about in it.** The placement on record 90 and the end of clip 158 leave him free in name, but a shot takes hold of him again on the next tick (rule 1), and he cannot be hit. There is **one** gap: the 42 ticks of the fade after line 6, and only if that line stood open for more than about 396 ticks (6.6 s), because camera 6 has then ended. He stands alone in the closed arena; nothing can hurt him. After clip 158 there is none: the clip is 236 ticks long, and camera 11 starts 162 ticks after its start, so the clip holds him until then.
- **No button skips it.** A skip routine is on the disc, but its test can never be true.
- It has no private memory: every new load plays it in full and heals Tor again.

#### C4.6 End scene, tick by tick

| Tick | What |
| --- | --- |
| 0 | Flags 82 and 147 on. Fade out 1.0 s; **Tor still free** |
| 61 | Bars; camera 14; Tor to record 93, held; fade in 0.5 s; 30 ticks |
| 91 | Juppie's death clip 0, waited (D) |
| 91 + D | Level state 18; 20 ticks; camera 10 |
| + 20 | The eleven vines go, one each 15 ticks (165; those already gone cost their 15 ticks too); then 120 ticks |
| + 305 | Juppie taken away. Camera 15; Tor walks to record 94, waited (12 units, about 53 ticks; Medium) |
| then | Lucy's cage begins to open. **The wait for it is over at once** (see below); 120 ticks |
| + 42 | Cut to camera 17. Tor to record 92, Lucy to record 91 |
| L | Line 10; camera 16, line 11; camera 17, lines 12 and 13 |
| | Lucy walks to record 95, not waited; 120 ticks |
| + 42 | Cut to camera 14. **North** barrier opens; 120 ticks |
| + 42 | Black. Lucy taken away. Normal camera: **Tor free** at (-5.0, 10.8). Bars off; fade in 0.5 s |

- The script asks "is the cage still opening?" in the same tick in which it gave the order. The order is taken over only at the cage's next own step, so the answer is no. The 120 ticks after it are what the player sees. A rewrite that really waits makes the scene longer by the cage's clip; harmless.
- **The traps of the five vines that had no part in the fight fall shut here too**, each about 92 ticks after its vine is told to go, and stay as solid drums (places: SPEC-0015, Arena build guide). So do unbroken drums of the last stage. One of the five, at (-5.6, 13.6), radius 2.54, stands close beside the place where Tor is set free, (-5.0, 10.8). They are gone at the next load. (High)
- The **south barrier stays shut** on this visit. Only the farm side is open. That is meant: the story goes on at the house.
- No movie, no item.

### C5. The nest: losing, leaving, saving

- **Leaving** in the fight is not possible: both barriers stand from tick 31 of the opening to the end.
- **Death** (rule 6). There is no death routine, no partner, no retry. Continue brings the last save; the way through the woods, the whole opening and all 190 health must be done again. Nearest save: (-893.0, -157.9) in 1184.
- **Death just before a scene.** A hero who has died less than about 63 ticks before a scene takes hold of him gets up with 0 health and goes on: at the end scene the win counts. The next hit kills him (SPEC-0055, 8B and 8C). Also a head slam that takes the last health only throws him: he stands up with 0 health. Keep both.
- **Flags 82 and 147 come before the end scene.** There is no save point here, so this only matters for the order: the farm sees 147 on the first pass.
- **Nothing is halfway.** With 82 off a load is the full fight, with 82 on an empty nest with both exits open. The player cannot get stuck here.
- After the win and a way back in: no Lucy, no Juppie, no barriers.

### C6. Pack 893, Drackon Ridge, as the way to Cogham

At every load flag 46 comes on. The bridge is the only thing of the main story here.

| | 193 off | 193 on |
| --- | --- | --- |
| Guardsman Oliver (entity 58), (308.7, 59.6, 1140.0) | stands there; talks | not read at all |
| Trigger 5, a box 64 by 18.5 and 30 high, centre (298.9, 65.6, 1172.3), across the bridge head | while Tor is inside and not busy: line 59, then he walks back to record 134 (306.6, 65.6, 1148.9), waited, then free | does nothing |

- Trigger 5 asks **not** for the first tick. That is why running on into it does not help: the routine starts again as long as he is inside. With the first tick only, a hero who got through once would be over.
- The set is chosen at the load and the trigger asks each time. 193 comes on in the castle, so the pack is always read again in between.
- Set 8 (Oliver) shares its place with set 4 (thieves, a bounty that never starts) and set 7 (16 Minions, read when 47 is on, so from the darkness at the end of Act 1, step 1.61; part F, F3). On this trip it is only 8 or nothing.
- Everything else on the ridge is free: Drackonacks by Douglas's count (394, 395), five Poison Spyders round (423, 67, 1112), Douglas himself at (756.4, 836.6). The mine door (trigger 1) needs 405. SPEC-0044, pack 893.
- To Cogham the hero walks over the cells into 851. No load screen.

### C7. Pack 851, the approach

A transition: no script steps, no triggers, no enemies, no items to pick up. Three sets, each with one wild Petpet, lie on the disc; **the level never loads them**. What matters:

- It is in memory together with 842 or 800, and with 893 or 822. The next pack is read while he walks here.
- The save point (173.2, 81.1, 1399.4) is the last one before the village and the first after it.
- A save here also stores the kill marks of the **other** pack in memory (rule 5). So who comes out of the village in the middle of the raid and saves here keeps his kills through a load. Who walks on until 842 has been thrown out of memory finds all nine raiders again.

#### C7.1 The road from Cogham to the Chieftain (851, 822, 837, 800)

**There is no direct way from 851 to the camp in 800.** The hero leaves Cogham by the east gate, climbs through 822, starts a water wheel there, crosses 837, where he breaks open a wall, and comes into 800 from the west. Points are (x, y, z):

| Leg | Pack | Way |
| --- | --- | --- |
| 1 | 851 | From the east gate (187, 99, 1686) down 13; (224, 89, 1718), (244, 89, 1790), (208, 96, 1822); ladder at (190.5, 1839.3), from 98.5 to 112.1; (80, 115, 1890), (80, 111, 1947) into 822 |
| 2 | 822 | Up to the terrace at y 202.5 and over the stones to the last one, (-466, 199.2, 2380): legs 1 to 4 of SPEC-0071, part D, D3.3 |
| 3 | 822 | From there a running leap down to the ledge at y 188.8: 15.5 from edge to edge at the shortest, from (-464.2, 2387.9) to (-451.8, 2397.2), and 10.4 lower. A running jump covers 21.3 before the feet are below that ledge, so it is safe; north up the ramp to (-444, 206, 2458); back south on the upper ramp to (-441, 212, 2411); pull-up to (-432, 218, 2402); east on foot (-376, 221, 2432), (-304, 226, 2444), (-242, 222, 2436); ladder at (-233.0, 2429.9), from 222.5 to 234.9 |
| 4 | 822 | **The lever**, trigger 8, at (-228.4, 233.1, 2428.5), radius 3.1: Square. 621 comes on; the water runs and the wheel turns, also after every later load while 57 is off |
| 5 | 822 | Back down west: a drop of 29 from (-428, 218, 2400) to y 188.8, a leap to (-458, 186.4, 2382) (gap 12.6, 2.5 lower; a running jump covers 16.3), the ladders (-459.5, 2374.9) and (-467.6, 2370.5) up to y 212; (-441, 208, 2318), (-285, 206, 2279), (-252, 207, 2318), a pull-up to the floor under the wheel, y 213.7. On its west side, at about (-228, 213.5, 2332), a ramp begins and rises east to its tip at (-211, 219.5, 2342) |
| 6 | 822 | **The water wheel** (objects 18 to 21, one turn in 8 s) at about (-206, 2342): board one of its two boards from the tip of the ramp, not from the floor; ride it up; jump east onto the plateau at y 236.9 (numbers below the table). The plateau is 23 above the floor, and there is no other way up |
| 7 | 822, 837 | Over the plateau to (-93, 237, 2353), over the narrow slanting bridge to (-59, 237, 2320); 837: (60, 240, 2226) |
| 8 | 837 | **The wall** at (182.3, 239.3, 2198.4) shuts the way while 636 is off. Beside the way, up a slope, the target at (82.7, 257.0, 2158.1): strike it three times. A scene follows, the cart breaks the wall, 636 comes on (SPEC-0037, 837) |
| 9 | 800 | (246, 238, 2238), (330, 242, 2244); ladder at (344.4, 2243.9), 244.2 to 257.8; (342, 257, 2286); ladder at (340.8, 2322.5), 257.0 to 270.6; two lips up to (354, 279, 2346); ladder at (344.9, 2350.6), 278.9 to 292.5; a running leap up to the next shelf, 5.1 higher, which ends in a hang and a pull-up: 10.1 from edge to edge at the shortest, from (342.8, 291.8, 2356.5) to (351.1, 296.9, 2362.2). The hang is caught up to a gap of 14.0 with a run and 11.6 from a walk; standing jumps are too short. A miss falls to y 279 without harm, and the ladder leads up again; (392, 299, 2374), (416, 303, 2366), the start box |

- The barrier of 822 at (-220, 222, 2230) stands in this act, so the lift is out of reach.
- On the way back he can drop from the ramp and from the plateau of 822. The east gate then needs the ladder of 851 at (197.6, 1696.8), from 86.3 to 100.0.
- With 55 on the lever only says line 8.
- 621 and 636 are saved, so both steps are done once. No scene and no area change of the game sets the hero down in 800 or 837, and the save points of 800 lie beyond this road: he can only come on foot.

**The water wheel of 822.**

- Parts: object 21 is the big wheel and object 18 a small drum beside it; both are only drawn, nothing collides with them. Objects 19 and 20 are the two boards. Each is solid ground 9.3 long (in the direction of travel) and 6.2 wide, with a wall 0.24 deep round its rim. It carries whoever stands on it. The hero cannot hang from a board or pull himself up on it.
- Motion: the axle is level and points along (0.93, 0, 0.36). The boards go round it in an upright ring with its centre at (-208.0, 228.7, 2341.5), radius 6.7 for object 19 and 7.2 for object 20. They always stay level and lie half a turn apart. A turn takes 480 ticks (8.0 s) at an even pace, plus one tick of rest where the clip starts again. At the bottom a board moves toward smaller z, at the top toward larger z.
- Start: with 621 off the wheel stands still, both boards at y 228.8. It starts from that pose when the lever has been pulled, and again at each load with 621 on and 57 off. It moves only while the hero is in one of the zones 0, 3, 5 or 12 to 21; these include the lever, the floor, the ramp, the plateau and the boards.
- Height of the walking surface at the middle of the board, by ticks since the start:

| Tick | Object 19 | Object 20 |
| --- | --- | --- |
| 0 | 228.8, rising | 228.8, sinking |
| 60 | 233.4 | 223.7 |
| 120 | 235.3, top | 221.6, bottom |
| 180 | 233.3 | 223.6 |
| 240 | 228.5 | 228.7 |
| 300 | 223.8 | 233.8 |
| 360 | 221.8, bottom | 235.9, top |
| 420 | 223.9 | 233.9 |

- Boarding: a board never comes lower than 7.9 above the floor, so it cannot be entered from there. From the tip of the ramp, for example from (-213.0, 219.2, 2341.5), a jump east with the stick held lands on a board that is sinking to its lowest point: ticks 64 to 121 for object 20, 309 to 359 for object 19, so about one second in every four. Whoever stands still at the outer edge of the tip, between (-212.0, 2343.5) and (-210.1, 2340.3) and not more than about 0.4 from the edge, is lifted onto the board as soon as its surface is 2.5 or less above his feet. One to two and a half units further in, the side of the board pushes him away.
- Getting off: even at its top a board is 0.9 (object 20) or 1.6 (object 19) lower than the plateau and about 5 away from it, so he must jump east. The edge of the plateau runs through (-192.0, 2327.6), (-200.4, 2344.4) and (-203.8, 2361.6). With a running jump he catches the edge when the board is at y 230.0 or higher, and lands on his feet from about 233.3. That gives about 3.5 s in each turn: ticks 15 to 222 on object 19, 254 to 467 on object 20.
- Missing it: he can stay on for any number of turns. A fall ends on the dry floor at y 213.7 without a death or a return to another place; he walks back to the ramp. North of the floor is deadly water at y 201.8 (return at (-344.3, 208.5, 2325.1), at most 5 health lost). The water in the canal by the lever (object 5, x -238 to -214, z 2365 to 2428) is deadly and names no return place, so falling into it ends the game.

(High for the ladders, the lever, the flags, the wall, the ground, and the size, path and pace of the boards. Medium-High for the legs, the leaps, the ticks for boarding and getting off, and the canal: computed from the disc and the rules of movement, not tried in the running game. Medium for being lifted while standing still. Default if unresolved: the boards are ordinary moving ground, and the jump is the way on.)

### C8. Pack 842, Cogham Village

#### C8.1 The stage

The village asks one question again and again: which is the highest flag on among 53 to 59? "None" and 53 are treated alike everywhere except at the south gate and the shop doors.

| Stage | Set | Who | Fires (group 0) | Object 0 | Shop doors |
| --- | --- | --- | --- | --- | --- |
| none | 0 | nine raiders, five villagers | burn | shown | **open** |
| 53 | 0 | the same | burn | shown | shut, line 194 |
| 54 | 1 | Tadd, Ruffie, Gershwin, Rose, Stanley, Giovanni, Mayor Jurgin | out | shown | open |
| 55 | 7 | Tadd alone, near the east gate | out | gone | shut, line 195 |
| 56 | 3 | seven villagers; talk | out | gone | open |

At every load, whatever the stage: 197 comes on if it is off; the watcher of the raid starts if 54 is off; **object 1** stands if 198 is off.

**Object 1** is an invisible ring of walls, 15 panels, tops at 116.6, across the way that leads from the east to the Mayor's yard: from (62, 1699) to (78, 1711) and (70, 1739). It is gone from the tick after 198 comes on.

**The yard** is the high ground at x -27 to 69, z 1697 to 1752, y about 103. Its ways:

| Way | While object 1 stands |
| --- | --- |
| From the east, past trigger 0 at (79.5, 1705.7) | shut. The walls are 14 higher than the ground; no jump clears them |
| From the west, over three stones (below) | **open**, and the **only** way in |
| Down from the yard to the square | open, by dropping |

**The climb in the west.** From the square he walks up the grass slope by (-15, 1657) and (-29, 1673) to about (-34, 1678), where the ground is 85.5.

| Stone | Flat top | Edges he can hang from | Above the ground at its foot | Rise the jump needs, of 3.20 |
| --- | --- | --- | --- | --- |
| 1 | 90.6 | (-32.6, 1680.5) to (-48.3, 1677.6) | 5.1 (4.1 further west, where the ground is 86.5: there he climbs straight up) | 1.35 |
| 2 | 96.35 | (-21.4, 1692.0) to (-36.9, 1688.4) to (-47.0, 1695.1) | 5.75 | 2.0 |
| 3 | 102.1 | (-27.0, 1691.9) to (-31.4, 1702.4) to (-40.4, 1718.2) | 5.8 | 2.0 |

- Stone 2 can be left out: a grass hill west of it leads on foot from (-45, 1691) over (-49, 1695) to its top at (-42, 1700).
- From stone 3 he walks into the yard, north of z 1710; a tall rock column stands at x -30 to -13, z 1675 to 1710.
- A jump and hold reaches a top up to 6.95 above the ground he jumps from (SPEC-0033, Behavior 51: hang class above 4.5). The highest needed is 5.8. Rule, edges and heights High; not played.
- With object 1 standing, no way on foot, by falling or by a running jump leads into the yard: every jump that would reach it crosses the ring.

#### C8.2 Triggers of Act 1

| Trigger | Place | When | What |
| --- | --- | --- | --- |
| 1, south gate | box, centre (181.5, 86.6, 1447.0), 51.5 wide, 17 deep, 10 high | first tick; stage none | 53, the fire scene (C8.3) |
| | | first tick; stage 54 | line 201; the routine then waits 5.0 s, so it cannot come again sooner. Tor is free in that time |
| 0 | box, centre (79.5, 111.4, 1705.7), 13.6 by 10.6 on the ground, y 103 to 120 | first tick; 54 off | Tor held, line 197, free. Every time |
| 3, the yard | sphere (45.6, 105.5, 1716.8), radius 29.8 | **any tick** inside; 54 on, 199 off | the briefing (C8.6) |
| 2, east gate | box, centre (187.4, 102.1, 1685.6), 7 by 23.5, 10 high | first tick; 55 on, 56 off | the thanks (C8.7) |
| 5 to 8 | signs | Square | lines 202, 204, 205, 203 |

Shop doors: Square. If open, the shop is loaded and the routine waits 3.0 s.

#### C8.3 The fire scene, from the south gate

| Tick | What |
| --- | --- |
| 0 | 53 on. Fires and object 0 set. Fade out to **white**, 1.0 s. **No hold: Tor can walk on** |
| 61 | White; 60 ticks |
| 121 | Fade in from white 2.0 s, bars over 1.5 s; camera 5 at half speed, 953 ticks, waited: held |
| 1074 | 120 ticks |
| 1194 | Fade out to black 1.0 s |
| 1255 | Normal camera: **free**. Bars off; fade in 0.5 s |

About 21 s. The raiders live during it, but a held hero takes no hit. Once per game. The hero is where he had walked to before tick 121.

Who enters from the Steppes side does not touch trigger 1. The raid works without it (C8.5).

#### C8.4 The raiders

| Entity | Kind, health | Place | Does | Must die |
| --- | --- | --- | --- | --- |
| 0 | Spearman, 50 | (3.7, 105.7, 1732.6), **in the yard** | wanders within 60 | yes |
| 1 | Spearman, 50 | (118.4, 1573.8) | wanders within 85 | yes |
| 2 | Archer, 65 | (114.5, 1546.0) | on guard | yes |
| 4 | Spearman, 50 | (203.1, 1559.4) | follows Rose (3) | yes |
| 6 | Spearman, 50 | (14.0, 1587.3) | follows Gershwin (5) | yes |
| 8 | Spearman, 50 | (67.5, 1656.1) | follows Giovanni (7) | yes |
| 9 | Archer, 65 | (39.7, 102.3, 1710.7), **in the yard** | on guard | yes |
| 12, 13 | Spearmen, 50 | (169.3, 1679.1), (173.9, 1671.9), east gate | on guard | **no** |

- **Two of the seven are in the yard**, on a walking mesh of their own (x -27 to 69, z 1697 to 1752) that the square does not share. They cannot come down, and Tor cannot walk in from the east. He climbs up in the west (C8.1). A rewrite must keep the stones there climbable, or the raid can never end.
- 12 and 13 live on in the end scene, which uses them. Killing them is allowed; then the scene plays without them.
- The villagers of set 0 are no enemies and are not counted. They can be talked to during the raid (lines 66, 102, 123, 181, 193). After the set is read the script tells Rose, Gershwin and Giovanni to run instead of walk. This reaches only those who are in play at that moment (at most six characters live at a time, the nearest within 280); the others walk. It also asks 4, 6 and 8 not to chat; no visible effect.
- Fourteen characters share six places. As the player moves, far ones leave without a mark and come back with full health; the killed stay dead.

#### C8.5 The watcher and the end of the raid

Every tick, while the stage is none or 53: are 4, 6, 8, 0, 1, 2 and 9 all dead? The order does not matter, and 53 is not needed. Then, once:

| Tick | What |
| --- | --- |
| 0 | Fade out 1.0 s. **Tor free** |
| 61 | 60 ticks, black, still free |
| 121 | Bars. 12 and 13 stop chatting |
| 122 | 12 to record 4, 13 to record 5; fade in 1.0 s; camera 4, 257 ticks, waited: **held** |
| 379 | Camera 7. 12 plays clip 3, 13 clip 14, waited |
| | Line 198. 12 plays 5, 13 plays 10, waited |
| | Line 199. 12 plays 10; 8 ticks; 13 plays 73, waited |
| E | Fade out 2.0 s, not waited. Both released. **12 is sent to record 6 and in the same tick to record 7**; he goes to 7. 13 gets no order |
| E + 120 | Bars off over 1.0 s. **54 and 198 on.** Set 0 emptied, set 1 read: R |
| E + 120 + R | Normal camera: **free**, where he stood when the camera took him. Fade in 1.0 s |

- If 12 or 13 is dead or too far away (six places!), all calls on him do nothing and the waits on him end at once. The lines come all the same.
- When the watcher sees 54 it puts the fires out, and ends.
- **Tor in the yard.** Raider 9 stands inside the sphere of trigger 3, raider 0 45 from its middle, so he often kills the last one there. Then trigger 3 fires on the first tick after 54 comes on, while this scene still reads set 1: the briefing begins inside it, and the two run side by side. If the read R takes less than 61 ticks, this scene's normal camera and fade in come first, then the briefing's black and its camera 16: all is well. If R takes longer, the normal camera comes after camera 16, and the picture stays on the normal camera until camera 17 starts after line 206. Order High, look Medium. A rewrite may let the briefing wait until this scene has ended; it must not lose it. It comes on every tick inside, not only on the first.

#### C8.6 The briefing

| Tick | What |
| --- | --- |
| 0 | Contact with the sphere. Fade out 1.0 s; Tor free |
| 61 | Bars; weapon away; Tor to record 13 (36.4, 1720.0); camera 16 (still): held; fade in 1.0 s, waited |
| 122 | 45 ticks |
| 167 | Talk with Mayor Jurgin (19): lines 206 to 212, cameras 16 and 17 in turn, 16 with the first and the last |
| L | Bars off over 1.0 s; normal camera: **free**; 199 on. **No fade at the end** |

199 is a journal flag. The Chieftain does not ask for it. Outside this scene the Mayor of set 1 never has anything to say, before 199 or after it: this copy of him has no talk.

#### C8.7 The thanks, at the east gate

Coming from 800 over 851, the hero passes trigger 2. At stage 55 the south gate does nothing.

| Step | What |
| --- | --- |
| 1 | Held. Fade out 1.0 s (61). Set 7 read again: Tadd. Tor to record 8 (180.2, 1682.9), held; weapon away; bars; 30 ticks |
| 2 | Fade in 1.0 s; camera 9; 60 ticks; Tadd's clip 31, waited; line 68 |
| 3 | Tadd walks to record 12; 72 ticks; Tor walks after him; fade out 1.0 s (61) |
| 4 | Set 2 read: the villagers in the square. Tor to record 9 (-2.6, 1632.5). Fade in 1.5 s; camera 20 (still, no wait) |
| 5 | Tor walks to record 10, waited; 30 ticks; camera 27 at 1.5, 318 ticks, waited |
| 6 | Camera 13, clip of 22, waited, 30 ticks; camera 14, clip of 24, waited; camera 15; the Mayor's clip 99; Tor walks to record 11, waited; 30 ticks |
| 7 | Tor's clip 182, waited. **One item 9 is taken if he has it.** Clip 138; 45 ticks |
| 8 | Camera 12; the Mayor's clips 90, 92, 36, each waited; line 168, whose text gives **one Red Negg** |
| 9 | Camera 15; the five others cheer, the last clip waited; all six walk off; fade out 1.5 s (91) |
| 10 | Set 3 read; bars off; fade in 1.0 s; **56 and 201 on**; 1 tick; normal camera: **free** at record 11 (8.6, 1625.8) |

- The scene asks for flags only, never for the eye patch. Without it nothing is taken and the Red Negg comes all the same.
- The Red Negg comes from the text of line 168, not from a script call. If the text rule is missing, the prize is missing.
- 56 is set within the scene, so it can never run twice.
- It runs also if 54 is off (C10).

### C9. Pack 800, Cogham Steppes: the Chieftain

#### C9.1 The place

| What | Where |
| --- | --- |
| Lower camp | round (320, 255, 2280): three Henchmen, entities 0 to 2 (65 health) |
| Ramp | from the west, x 362 to 463, y 299 to 305. Record 0 (420.0, 304.0, 2361.5) |
| Start box, trigger 1 | centre (445.6, 307.2, 2371.8), 13.7 by 27.5, 10 high, across the ramp |
| Basin | flat, y about 296.5, 59 by 63, middle about (488, 2394). **A pit**: the ramp ends above it, at 305.4. Tor is set down in it by the opening |
| Rim | about 10 higher; the Chieftain waits on it at (513.6, 306.9, 2411.9) |
| **Object 0, a ladder** | from the basin floor at (471, 296.6, 2364) up to 306.6, 1.8 wide, its face toward (0.54, 0, 0.84); its top is on the ledge beside the end of the ramp. **It is there only when 55 is on** (or at the end of scene D) |
| Exits of the pack | on foot: 837, by the three ladders below the ramp (C7.1). No script shuts it. The ground also touches 851 near (390, 2150), but no way up or down was found there (Medium) |

**Out of the basin.** After the fight: the ladder. Before that there is no way on foot, and nearly all of the edge is 8 to 10 high, more than a jump and hold can reach (6.95). Only where earth is banked against the cliff can he pull himself up: at the end of the ramp, about (462, 2369), ground 299 under an edge of 305.4 (rise needed about 2.7 of 3.2; a strip about 3 wide); and in the south at (475, 2428), ground 299.2 under 305.2, which leads only onto the archers' rim. Edges and heights High; that a player manages the first one Medium-High, not played. So during the fight he is in practice shut in. Down from the ramp he can always drop.

Trigger 0, a small sphere near (505, 2354), belongs to nothing.

**What is read at the load**

| Stage | Set | Who |
| --- | --- | --- |
| 55 to 58 off | 0, 5, 6 | the trio; the Chieftain (300 health), waiting; Henchmen 10 and 11 in the basin. The eye patch belongs to set 5 and must **not** lie there yet |
| 55 on | 1 | one wild creature; no fight ever again |
| 56 on | 2 | one other wild creature |

With 55 on, the ladder is there from the load on. It is one object: hidden, it can neither be seen nor climbed.

**Leaving the pack gives item 9** if he does not have it. This has no other condition: also before the fight, also after the thanks. A second eye patch after 1.50 is right.

#### C9.2 The chain

Four scenes, each with a private word so that it runs once per load. Each starts the watcher of the next.

| Scene | Starts when | Ends with |
| --- | --- | --- |
| A, opening | first tick in trigger 1, 55 off, not yet begun | 10 and 11 hostile |
| B, Chieftain comes | 10 **and** 11 dead (marks) | level state 0: he fights |
| C, archers | level state 1, set by him below half health (149 or less) | level state 2: he fights on |
| D, end | level state 3, set by him at 0 health | 55, 200 |

He cannot die before C has run: in the first half 0 health also only sets level state 1, and he waits for level state 2 (SPEC-0014).

**The helpers do not count.** Only 10 and 11 are asked for. The archers of C and the trio can live or die.

#### C9.3 Scene A

| Tick | What |
| --- | --- |
| 0 | Tor held; fade out 0.5 s |
| 31 | **Tor's health and magic full.** The trio is taken out of the pack, also if it is chasing him. 10 to record 25 (505.3, 2400.3), 11 to record 26 (499.5, 2410.9). Bars, fade in 0.3 s, camera 6 at 0.8 (296) |
| | Tor walks to record 13 (459.8, 2377.6), waited; 30 ticks |
| + 42 | Cut to camera 13 at 1.6 (148); 10 loops clip 8, 45 ticks later 11 does; 150 ticks |
| + 42 | Cut to camera 11: line 0 (speaker 10) |
| | Camera 10: line 1 (Chieftain). Camera 8, 78 ticks, waited: line 2 (11). Camera 9, 78, waited: line 3 (10). Camera 8, 78, waited: line 4 (11). Camera 10: line 5 (Chieftain). Camera 11: line 6 (10) |
| X | Camera 7. 10 plays clip 10; 15 ticks; 11 plays it, waited; 10 loops clip 44; 12 ticks; 11 loops it; 60 ticks |
| | Fade out 0.5 s |
| + 31 | Tor to record 14 (473.2, 296.3, 2386.6), in the basin; normal camera: **free**. 10 and 11 hostile, weapon out, bars off, fade in 0.7 s |

Each Henchman first swings once on the spot, about 57 ticks, then comes, wherever Tor is.

#### C9.4 Scene B

| Tick | What |
| --- | --- |
| 0 | Both dead, seen one pass after the second death. Fade out 0.5 s; **Tor free** |
| 31 | Bars; camera 10 (still): held; fade in 0.5 s; line 7 |
| L | Cut (42) to camera 14; line 8 |
| L | Cut (42) to camera 10; Chieftain's clip 4, 140 ticks, waited; he is free |
| L + 182 | **Level state 0**; fade out 0.5 s |
| L + 213 | Bars off; normal camera: **free**, where he stood; fade in 0.5 s |

The Chieftain has no path from the rim: he walks straight toward Tor, over the edge, falls 10 and lands behind the black picture (SPEC-0014, "What that means for phase 1"). A rewrite that keeps him on his mesh, or gives him walls, leaves him on the rim for ever: the fight then cannot be won.

The script empties a set place number 6 here, which does not exist. Nothing must happen.

#### C9.5 Scene C

| Tick | What |
| --- | --- |
| 0 | Fade out 0.6 s; Tor free |
| 37 | Tor to record 14, held; Chieftain to record 17 (501.5, 296.3, 2404.7); set 7 read: R |
| + R | Fade in 0.5 s; camera 17; line 9. No bars in this scene |
| L | Cut (42) to camera 15 at 1.5 (238). Archers walk in: 16 to record 20; 5 ticks; 15 to 21; 40 ticks; 14 to 22; 25 ticks; 13 to 23; 5 ticks; 12 to 24, **waited** |
| | Line 10 |
| L | All five made hostile; 60 ticks; fade out 0.5 s |
| + 91 | Normal camera: **free**; Chieftain released; fade in 0.5 s; **level state 2** |

- The order "hostile" is lost, because the text box is still up on that tick. Each archer must notice Tor for himself, after 1 to 4 seconds of searching. That is the original's behaviour (SPEC-0014, Minion AI).
- The archers stay on the rim, 10 above him. They shoot for the rest of the fight.

#### C9.6 Scene D

| Tick | What |
| --- | --- |
| 0 | Fade out 1.0 s; Tor free |
| 61 | Living archers loop their idle clip; Chieftain to record 17, Tor to record 14, held; the Chieftain loops clip 32; fade in 0.5 s; camera 13, 237 ticks, waited |
| 298 | Cut (42) to camera 17; line 11 |
| L | Cut (42) to camera 19; 60 ticks; the archers walk off, not waited; 90 ticks |
| + 192 | Cut (42) to camera 17; the archers are gone; line 12 |
| L | Chieftain's clip 2, not waited; 55 ticks; **the eye patch lies at (487.1, 297.2, 2392.6)** |
| L + 55 | Cut (42) to camera 20; the Chieftain is taken away; 90 ticks; fade out 1.0 s |
| L + 248 | Bars off; object 0, **the ladder, appears**; fade in 0.5 s; normal camera: **free**; **55 and 200 on** |

Tor is healed only at the opening, not here. The patch is picked up by touch, 15 from where he stands. Then the ladder is the way out: a rewrite without it leaves the player in the pit after his victory.

### C10. Cogham: leaving, losing, other orders

**Death** in 842 or 800: game over (rule 6). Continue: last save.

**Leaving the fight in 800.** No script holds him, but he stands in a pit: he must pull himself up at the end of the ramp (C9.1). Few players will. What follows is for one who does.

| How far | What he finds |
| --- | --- |
| Still in memory, never more than 280 from the enemies | everything as he left it. Trigger 1 does nothing |
| More than 280 away, pack still in memory | the Chieftain and living Henchmen are new, with full health. Scenes that have run do not come again. If level state 0 is on, the Chieftain (300 again, first half) fights at once, from where he was put |
| the same, lost before scene C | nothing special: scene C comes when he is below half |
| the same, lost after scene C | he must be beaten down from 300 again. Below half no scene comes: level state 2 is still on, so his second half starts on his next step. At 0 scene D comes as usual. The fight can be won |
| Pack read again on foot, without a save | all new: opening, full health, 10 and 11 alive |

**Saving in the middle of the fight.** Both save points of 800 lie on the approach, above the pit. Who pulls himself up between the scenes can reach them. The save keeps the kill marks of 10, 11 and the archers, but not the scenes, the Chieftain's health or level states (he gets no mark). After the load:

1. Trigger 1 plays scene A in full. A dead Henchman is not there; his lines come all the same. Tor is healed.
2. If both are dead, scene B follows on the next step of its watcher, without a fight.
3. The Chieftain has 300 health again.
4. In scene C dead archers stay away; if 12 is among them, line 10 comes about 75 ticks after the cut, without a longer wait.

Nothing hangs. A save after the end has 55: no fight, and the patch comes at the latest on leaving.

**Saving in the raid.** At 851 only (C7). After a load: 53 and the marks are kept if 842 was in memory at the save. The watcher counts the marks, so only the others must still be killed. If all seven are marked and 54 is off, the end scene comes as soon as 842 is current.

**The Chieftain before the raid.** The bridge is open from 193 on, and 851 leads straight to 800. Nothing there asks for 54.

| Then | What happens |
| --- | --- |
| 842 is next read with 55 on | set 7: Tadd alone, no raiders. Fires out |
| East gate | the thanks as usual: Red Negg, 56, 201. The main story goes on |
| 54, 198, 199 | **never come on**: their only writers need stage none or 53, or 54. The player loses the raid with its end scene, the Mayor's briefing, the talks of stage 54 and line 201. No later step needs the three. In the journal the row 197 to 198 stays open for ever; the rows that start with 198 and 199 are never listed. 200 and 201 come as usual |
| Object 1 | stands for ever; the yard is reached only over the western ledges |
| Trigger 0 | line 197 at every first contact, for ever |

That is the original. If the rewrite wants to be kinder: set 54, 198 and 199 together with 56. Say so in its own list of changes.

**Nobody gets stuck** on this trip, as far as the scripts and places show, if the stones of 842 can be climbed and the ladder of 800 appears: every flag that a later step needs (55, 56, 201) can be had from every save.

### C11. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| The woods are full: all zones live at once | One zone place; the last zone entered wins (C2.3) |
| Falls into the burrow at the save point, or movie 40 in Act 1 | Triggers 7 to 9 only exist with 220 on at the load (C2.1) |
| Tor stands at the wrong side of the woods after the nest | Plane 2 does not exist; the arrival step moves him to record 50 (C2.1) |
| Juppie or farm people stand in the nest before the fight | They are refused until the script asks by number (C3) |
| The nest after the win has a boss, or shut barriers | Not due: nobody, nothing shut (C3) |
| The second group of Tentacles never comes, or counts as dead at once | Bring in by number clears the mark (C4.2) |
| Stage 2 begins while a drum is still open, or never | Dead **and** trap shut, each trap with its own Tentacle (C4.3) |
| Fight cannot be won after a missed chance | Set-back: Tentacles and drums again, health stays (C4.3) |
| The lines 7, 8, 9 come again after a set-back | Scenes only the first time (C4.4) |
| Tor runs about in the opening | A running shot holds him again on the next tick (C4.5) |
| Tor hangs after a scene | The normal camera with release is what frees him (rule 1) |
| Way back to the woods open after the win | Only the north barrier opens (C4.6) |
| Fight goes on where it was after Continue | All private words and level states are new; the opening heals (C5) |
| Oliver can be passed by running | Trigger 5 works on every tick inside (C6) |
| Tor cannot leave the basin after beating the Chieftain | Object 0 is a ladder and appears at the end of scene D (C9.1, C9.6) |
| Tor strolls out of the basin in the fight, or uses the ladder before 55 | The ladder is hidden until then; the ramp ends 9 above the floor (C9.1) |
| The raid never ends | Two of the seven are in the yard; the western stones must be climbable (C8.1, C8.4). 12 and 13 are **not** asked for |
| The raid never ends for one who came from the Steppes | Stage none counts like 53 (C8.5) |
| Raiders dead, scene hangs | A clip on a missing 12 or 13 must not be waited for (C8.5) |
| Raider 12 walks to record 6 and then 7 | The second order replaces the first in the same tick (C8.5) |
| The Mayor does not speak to one who already stands in the yard | Trigger 3 works on any tick (C8.2) |
| The way to the Mayor stays shut after the raid | 198 takes object 1 away on the next tick, not at the next load (C8.1) |
| No Red Negg | It is in the text of line 168 (C8.7) |
| Thanks do not come without the eye patch | Only the flags count (C8.7) |
| The trio from the camp helps the Chieftain | It is taken out in the opening (C9.3) |
| The Chieftain stands on the rim | He walks over the edge and falls (C9.4) |
| The Chieftain dies in the first half | He waits for scene C (C9.2) |
| Archers must be killed to win | They do not count (C9.2) |
| Load in the middle of the fight hangs in the opening or in C | Waits on missing characters end at once (C10) |
| Eye patch lost for good when not picked up | Leaving the pack gives it (C9.1) |
| The wheel of 822 turns but nobody can get up | Its boards are solid and carry; they are boarded from the ramp, and left by a jump (C7.1) |
| The boards tip over as they go round | They stay level (C7.1) |

### C12. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 145 on, 645 off | Cross trigger 0 of 1184 twice | Line 14 once; 645 on |
| 2 | 1184, zone 5 | Kill two, walk into zone 3 and back into zone 5 | Zone 5's set is there without the two; nobody of zone 3 lives |
| 3 | 145 on, 82 off | Walk into the burrow without a button | 1217, Tor at (12.7, 0.1, -33.0); only Lucy to be seen; both exits open |
| 4 | same | Turn round before the line, leave south | 1184, record 50, camera at 6 |
| 5 | same, Tor at 10 health | Cross the line | After 31 ticks health and magic full; both barriers solid; no button skips |
| 6 | Opening, line 6 closed at once | Push the stick until the end | Tor does not move by the stick at any tick, from tick 31 until the normal camera at L + 973 |
| 7 | Stage 1 | Kill the Tentacle | Scene with line 7 once; Juppie up 156 ticks after its end |
| 8 | Stage 1, use the drum with little damage | Health stays above 158 | Tentacle again at (7.3, -6.8), new drum, no scene, his health kept |
| 9 | Stage 2 | Kill Tentacle 1, then 0 | Trap 2 shuts first, then trap 1; the scene starts about 35 ticks after the second death, line 8 comes 83 ticks later |
| 10 | Health at 95 with one drum left | - | That drum breaks when the three Tentacles come |
| 11 | Beat the Juppie | - | 82 and 147 on before the black; Tor free at (-5.0, 10.8); north open, south shut |
| 12 | After it | Go in again from the woods | Empty nest, no barriers, both ways open |
| 13 | Die in stage 3 | Continue from a save in 1184 | Full opening, 190 health, one Tentacle |
| 14 | Tor falls 20 ticks after the last hit on the Juppie, in the fade | - | He is placed for the scene within 63 ticks: no game over; he comes out with 0 health; 82 on |
| 15 | 193 off | Run on into the bridge box of 893 | Line 59 and the walk back each time |
| 16 | 193 on | The same | No Oliver, no line |
| 17 | First visit, from 851 | South gate | White fade; camera for 953 ticks; free at about tick 1255; 53 on |
| 18 | First visit, from the east side | Kill the seven, never touch the south gate | End scene comes, 54 and 198 on |
| 19 | Raid | Go to trigger 0 from the east | Line 197; no way past x 78 |
| 20 | Raid | Climb in the west: stone 1 at (-34, 1680), then 2 or the grass hill, then 3 | He reaches the yard; raiders 0 and 9 can be killed |
| 21 | Six of seven dead, 12 and 13 too | Kill the seventh far from the east gate | Lines 198 and 199 come, nothing hangs, 54 on |
| 22 | Kill the seventh while standing in the yard | - | The briefing comes without leaving the sphere; 199 on |
| 23 | Kill three, walk to 851, save, load | Go back | The three stay dead |
| 24 | 55 off, trio chasing | Walk into trigger 1 of 800 | Trio gone, Tor healed, seven lines, free at (473.2, 2386.6) |
| 25 | After A | Kill 10 only, get out (C9.1; or place him), save at (460.4, 2316.9), load, go in | Opening without 10; only 11 fights |
| 26 | After A; the save made in the ticks between the second kill and scene B is hard to reach by hand, so set the marks | Marks of 10 and 11 on, 55 off; load at that save point, go in | Opening, then scene B at once; Chieftain at 300 |
| 27 | Chieftain at 160 | A hit that takes 20 from him | Scene C; level state 2; he goes on with 140 |
| 28 | Chieftain at 0, all archers alive | - | Scene D; 55 and 200 on; patch at (487.1, 2392.6); the ladder at (471, 2364) can be climbed, before it could not |
| 29 | Leave without the patch | Walk away until 800 is out of memory | Item 9 in the pack |
| 30 | 55 on, 56 off, no item 9 | East gate of 842 | Whole scene, one Red Negg, 56 and 201 on, set 3, shops open |
| 31 | 54 off, 55 on | South gate, trigger 0, then east gate | Nothing; line 197; the thanks. 54, 198, 199 stay off |
| 32 | 822, 55 and 621 off | Look at the wheel, pull the lever, read the height of the two boards | Before: both still at 228.8. After the start: object 20 at 221.6 on tick 120 and 235.9 on tick 360, object 19 at 235.3 and 221.8 |
| 33 | 621 on, Tor on the floor under the wheel | Jump at the boards from the floor; then from (-213.0, 219.2, 2341.5) jump east, stick held, on tick 90 | From the floor never on a board; from the ramp he stands on object 20 and is carried |
| 34 | Tor stands on object 20 | Running jump east on tick 200, and in another try on tick 360 | On 200 he falls to the floor at y 213.7, health above 0; on 360 he stands on the plateau at y 236.9 |

### C13. Open points

- The climbs (C8.1, C9.1) are computed from the edges, the ground and the reach of a jump, not tried in the running game. The yard has more than 1.1 to spare at every stone: High. The pull-up out of the basin of 800 has about 0.5: Medium-High. Default: both work.
- The ride on the wheel of 822 (C7.1) is computed, not tried: the ticks for boarding may be off by a few. Default: take the path and the size of the boards as given and let the rules of movement decide.
- How the end of the raid and the briefing look when both run (C8.5): Medium. Default: let the briefing wait for the end of the other scene.
- Lengths of the walks W and of the clips of raiders, villagers and heroes that the scripts wait for: they come from the clip data; no script depends on a number. The scenes only ask "has it ended?".
- What object 0 of 842 looks like: one still drawing about 208 by 34 by 307 over the whole village, shown while the fires burn and at stage 54. It has no walls and no ground, so it has no effect on play. Default: draw it as it is on the disc.

## Part D: Meridell Castle, chores and lessons (steps 1.29 to 1.45 and 1.51 to 1.54)

### D0. Scope and how to read this

This part covers Meridell Castle (pack 1098), its courtyard (1056), the storeroom and kitchen (1163), the guardroom (1152), the sewer entrance (1173) and the Meridell Sewers (1171), as Tor knows them in Act 1. The dark castle of the end of the act (flags 30 and 31) is only marked where it changes a door or a set. The Cogham trip (1.46 to 1.50) is another part.

Positions are (x, y, z), y up, in the pack named. One tick is 1/60 s. "Flag n" is a story flag and is saved. A "private word" belongs to a level script: it starts at its disc value at every load of the pack and is never saved. "Record n" is entry record n of the pack. "Set n" is the n-th character set of the pack. "Line n" is line n of the pack's own text. "First tick" is the first tick of a new contact with a trigger; "each tick" means every tick inside. A fade out that is waited for takes one tick more than its length, and so does a fade in of more than 36 ticks (part I of SPEC-0069, I5).

Unless marked, statements are High (from the game code and the disc; not played). Walk routes are Medium-High.

Rules that hold everywhere here:

1. **All six packs are exterior worlds, loaded whole.** Nothing stays from the pack that was left. A door writes an arrival value for the next pack, asks for the load, and the next pack lands the hero on record 0; its arrival step then moves him to the record that belongs to the value (part I, I2.1). So the first trigger contacts of every visit are those of **record 0**, and the moved place comes one pass later.
2. **The only things kept** are flags, items, opened chests and the kill record. Miamice in the cage, a half-broken drain or nest, a lever in the sewers and every private word are lost with the load.
3. **The stage** in these packs is the highest flag that is on in the range 21 to 31. It is worked out when it is asked for.
4. **A scripted shot holds the hero** until the script returns to the normal camera (SPEC-0027).
5. **The player is Tor** in all of these steps. Every lesson test is false for Roberta.
6. Doors are Square doors: one press starts them, also the two side rooms of the castle and the doors that only answer with a line. The one way that works at the touch is the ladder top of the sewers (D2). Most of them hold their routine for 3.0 s after the request; the load comes long before that.

### D1. The route as a checklist

| Step | Pack | What the player does | Needs | Sets | Movie |
| --- | --- | --- | --- | --- | --- |
| 1.29 | 1098 | Comes in by the great door | - | 21 at the load, 151 at its end | none |
| 1.30 | 1098 | Talks to Torak, near the great door | 21 | 152 | none |
| 1.31 | 1098 | Square at the bed, south-east corner | 152 on, 22 off | 22, 642, 153 | 7 |
| 1.32 | 1056 | Chain lesson | 22 | 154, 155, 632 | none |
| 1.33 | 1163 | Talks to Faun; five Miamice into the cage in one visit | 632 | 156; then 158 and 23 | none |
| 1.34 | 1056 | Spin lesson | 23 | 160, 161, 633 | none |
| 1.35 | 1152 | Talks to Malcom | 23 and 633 | 162 | none |
| 1.36 | 1173 | Lever, then Square at the shaft | 162 on, 167 off | 630 | none |
| 1.37 | 1171 | Breaks five clogs | 630 | 637 to 641; 163 to 167; 33 | none |
| 1.38 | back to 1056 | Ladder, 1173, 1152, 1098, 1056 | 167 | 24 at the load of 1056 | none |
| 1.39 | 1056 | Mote lesson | 24 | 169 to 173, 658, 634 | none |
| 1.40 | 1098 | Talks to Lazlo, upper balcony | 24 and 634 | 174 | none |
| 1.41 | 1056 | Five nests | 174 | 625 to 629; 175 to 179 | none |
| 1.42 | 1098 | Talks to Lazlo | 179 | 180, 185; 26 at the next load of 1056 | none |
| 1.43 | 1056 | Shield lesson | 26 | 187 to 191 | none |
| 1.44 | 1098 | Bed | 191 on, 27 off | 27, 193 | none |
| 1.45 | 1098 | Walks up to Torak in the hall | 193 on, 194 off | 194 | none |
| - | 1163 | May talk to Harlag (D6.5) | 194 | 195 | none |
| 1.51 | 1098 | Walks to the throne room | 201 | 202 and 28 at the load; 622; 203 | 8 |
| 1.52 | 1098 | Turns round and walks back out through the doorway | 203 | 204 | 9 |
| 1.53 | 1098 | Bed | 204 on, 29 off | 29, 205, 63 | 10 |
| 1.54 | 1098 | Passes the Old Knight on the way out | 205 on, 206 off | 206 | none |

**Three flags of the stage are set by a load and not by the deed**: 24 (the courtyard sees 167), 26 (the courtyard sees 180 or 185) and 28 (the castle sees 201). Until that load the old stage holds.

### D2. How the six packs join

| Pack | Door | To | Arrival there |
| --- | --- | --- | --- |
| 1098 | Great door (0.1, -101.8) | the village, 1023 | - |
| 1098 | Guardroom (78.4, -54.6) | 1152 | record 0 (77.8, -43.2) facing +z |
| 1098 | Storeroom (-69.7, -54.6) | 1163 | record 0 (-71.4, -47.2) facing +z |
| 1098 | Courtyard, east (104.7, 78.7) | 1056 | record 4 (103.2, 426.7) |
| 1098 | Courtyard, south (43.8, 103.2) | 1056 | record 2 (149.4, 482.5) |
| 1098 | Library (88.1, -67.6), side room (-71.4, -67.3) | 1156, 1159 | interiors |
| 1098 | Upstairs (70.2, y -101.5, 32) | nowhere | always line 17 (locked) |
| 1056 | (104.2, 435.0) | 1098 | record 9 (98.5, 78.7) |
| 1056 | (140.3, 483.6) | 1098 | record 8 (43.7, 100.1) |
| 1056 | (140.3, 573.4) | 1163 | record 15 (-43.7, 100.4) facing -z |
| 1163 | (-70.0, -50.0) | 1098 | record 10 (-69.3, -58.1), camera set close (2; elsewhere 5) |
| 1163 | (-43.8, 103.2) | 1056 | record 3 (149.1, 575.9) |
| 1152 | (78.8, -50.1) | 1098 | record 1 (78.4, -56.2) |
| 1152 | (95.3, 38.0) | 1173 | record 0 (103.0, -125.4, 49.1) |
| 1173 | (104.0, 42.2) | 1152 | record 1 (96.4, 33.5) facing -z |
| 1173 | Shaft (28.9, -12.1), Square | 1171 | **record 0 (92.0, 9.0, -2.4) facing -x** |
| 1171 | Ladder top (107.4, -3.1), on contact | 1173 | record 2 (29.1, -145.6, -0.2) |

**The camera at these landings** stands in front of the hero and looks at his face (part A, A0): 5 in 1098 (2 from the storeroom), 10 in 1056, 1152 and 1163, 20 in 1173. **The courtyard 1056 is odd:** its script places the camera first and moves the hero after it. So the eye stands at the courtyard's entry record 0, about (51.9, 392.5), 62, 133 or 208 away from the hero at record 4, 2 or 3, and glides to him in about half a second, through walls. Keep the order for an exact copy (SPEC-0027, First-frame eye for the angle form; High for the order, Medium for the glide).

Coming from the village, or after the loss of the arrival value, the hero stays on record 0 of the castle, (0, -127.3, -98.9), facing +z.

At stage 30 the castle doors to 1152, 1056 (both) and the village answer with a line (16 or 17), and so do the two far courtyard doors (line 71) and the kitchen's courtyard door (line 13). In the steps of this part they all work.

**A save** puts the hero where he saved, in the same step as the landing, so the first contacts are those of the saved place and not of record 0. No arrival value is read.

| Save point | What a load there brings | Stuck? |
| --- | --- | --- |
| Castle (-15.3, -83.3) | He stands inside trigger 14 (people of the hall) and just outside trigger 10 (scenes of 1.45 and 1.54). The people come; the scenes wait until he walks | no |
| Courtyard (129.1, 23.6, 397.0) | He stands in no lesson volume. The lesson goes on from its flags | no; at flag 189 one talk is needed (D5.5) |

There is no save point in 1163, 1152, 1173 and 1171. **A death in the sewers goes back to the last save**, normally castle or courtyard, and all flags since then are lost, the lever and broken clogs too. There is no script for the hero's death in these steps.

### D3. The castle, pack 1098

#### D3.1 At every load

In this order: flag 21 is set; 182 gives 25 (never in play); **201 gives 202 and 28**; the doors and triggers are registered; the throne room doors are placed; the four routines that wait for loads are made; flag 151 is set if it is off.

**The throne room doors** are two leaves hung at x -9 and x 9, z 52.5, and a solid panel across the opening. The doors stand open and the panel is away only when 28 and 622 are on and 30 is off. In every other case they are shut with the panel in place. So the King cannot be reached before 1.51.

Four small placed effects of one kind belong to the first day (effect 792 of SPEC-0034): **a single white star glint, 2.5 in size, every 4 s or so, that lives 2 s** and is seen from up to 100 away. They are not lights. Three at the bed run while 642 is off: (103.3, -124.8, 105.1), (103.3, -123.4, 105.1) and (101.3, -127.2, 100.5). One by the door to the east courtyard, (102.9, -126.4, 78.8), runs while 642 is on and 632 is off. They mark the way: first to bed, then to the courtyard (the meaning is Medium).

Castle volume 1, on the upper floor in the west (middle (-70.2, 33.8), radius 5.2), gives line 51 on each first tick while nobody talks, in all steps of this part.

#### D3.2 Who is there, stage by stage

People come in sets. Five large volumes ask for them on the first tick of a contact (never at 30 or 31, which have sets of their own). Three places are used: **castle** (one set), **guest** (one set) and **guards** (once per load, everybody). A set that is already the remembered one is not asked for again; another one empties the place first and then loads.

| Volume | Place | Castle set | Guest set |
| --- | --- | --- | --- |
| 11, upper west | x -126.9 to -37.7 | Earwobble (-74.2, 67.6), Tailwag, Fatbat, Adelheit (-98.6, -37.3) | Gottard (-79.6, -22.5) |
| 12, upper east | x 37.2 to 126.5 | Eggbert (65.6, -34.9) | none |
| 13, ground east | x 37.3 to 119.9 | Grayson (78.7, 92.6), only at stage 21, 27, 28, 29; at 22 to 26 the place is left as it was | none |
| 14, centre, both floors | x -32.4 to 32.3, z -108.5 to 118.9 | the King's set (table below) | by stage (table below) |
| 15, ground west | x -110.7 to -38.0 | not touched | none |

**"None" empties the place.** On the first tick of volume 12, 13 or 15 the guest place is cleared: Torak, Lady Anabel or the Old Knight goes away, and volume 14 brings him or her back on its next first tick. "Not touched" and "left as it was" change nothing. While an earlier set is still loading, the next request waits for it.

Guards, from any of the five, all at once: Henry (46.0, 78.7), Korbin (0, 49.2) before the throne room, Oliver (63.7, 27.9) and Laertes (76.6, 27.9) upstairs, Eogan (-70.1, 31.0) upstairs, Leonarda (-9.0, -77.5) upstairs, and **Chamberlain Lazlo** (0, -107.9, -95.6) on the balcony above the great door.

Record 0 lies in volume 14. So **the people of the centre are asked for at every normal arrival**, also when the hero comes in by a side door. He is then moved, and one pass later the volume of the moved place makes its own request, which empties the guest place again in the east and on the ground in the west. When he walks to the hall, volume 14 has a new first tick and everybody of the table is there.

| Stage | How it comes | Centre: castle place | Centre: guest place | Also different |
| --- | --- | --- | --- | --- |
| 21 | first visit | King Skarl alone (0, 100.8), behind shut doors | **Torak (-4.5, -82.5)**, right of the way in | puffs at the bed; Grayson in the east hall |
| 22 | first rest | the same | Lady Anabel (3.9, 36.0) | Grayson gone (but see D3.3); puff at the courtyard door until 632 |
| 23 | five Miamice | the same | Anabel | guardroom has news (633) |
| 24 | courtyard after the sewers | the same | Anabel | Lazlo gives the nests |
| 25 | never in play | the same | none | - |
| 26 | courtyard after Lazlo's thanks | the same | Anabel | - |
| 27, 194 off | second rest | the same | **Torak (-4.5, -82.5)** | scene 1.45 |
| 27, 194 on | after 1.45 | the same | the Old Knight (1.1, -72.5) when 195 is on and 196 off, else Anabel | - |
| 28, 204 off | Cogham saved | King, Harlag (-9.1, 64.9), Rufus (-0.1, 68.0), Ebard (9.8, 65.8) | **Torak (6.0, 26.5)**, before the throne room | doors open once 622 is on |
| 28, 204 on | knighted | King alone | Torak (6.0, 26.5) | doors stay open |
| 29, 206 off | third rest | King alone | **Old Knight (1.1, -72.5)** | scene 1.54 |
| 29, 206 on | after it | King alone | Anabel | open castle until flag 30 |

Side people: Prunella stands in a set of her own for the charm quest (501 on, 503 and 504 off, no item 72). It has no part in the story.

#### D3.3 The remembered set is not told about scenes

The scenes empty and fill the places themselves and do not correct the remembered number. Rebuild this or avoid it; the player can see only the second:

- A rest of case A or B leaves Grayson in the castle place while the memory still names the last set asked for by a volume. After the second rest this is the King's set, when he came through the hall; volume 14 then does not load the King again until another set has been asked for. Nobody can see it: the King's doors are shut.
- After the first rest Grayson really stands in the east hall at stage 22, until a volume brings another set or the pack is left.
- After the knighting (1.52) the memory still names the set with the three knights; the next first tick of volume 14 asks for the King alone, which is the same set that is already there.

#### D3.4 Talks that move the story

A talk is a Square press in front of the person. Cycles give one line per talk and start again.

| Who | Test, first that fits | What happens |
| --- | --- | --- |
| Torak | 204 on | line 4 |
| | 203 on | line 5 |
| | 202 on | line 6 |
| | 28 on | sets 202, line 7 (not met in play: 202 is set together with 28, so his first line at 28 is line 6) |
| | 194 on | lines 8, 9, 10 in turn |
| | 193 on | the scene of 1.45, then 194 |
| | 152 on | lines 11, 12, 13 in turn |
| | else | **sets 152 and 151, then line 14** |
| Lazlo | 29 on | 63 to 65 in turn |
| | 28 on | line 66 |
| | 27 on | 67 to 69 in turn |
| | 24 and 634 on, 179 on | 70 to 72 in turn; **sets 180 and 185** |
| | 24 and 634 on, 174 on | 73 to 75 in turn |
| | 24 and 634 on | line 76; **sets 174** |
| | else | 77 to 79 in turn |
| Old Knight | 205 on, 206 off | sets 206, line 3 |
| | 196 on | 0 to 2 in turn |
| | else | his long tale, lines 30 to 41, then 196 |

Lazlo at (0, -107.9, -95.6) stands 20 above the arrival place. The way goes up either flight and round the gallery (goal 70 of SPEC-0058).

The four scripts of doors, lever plates and map pages that belong to other acts are in SPEC-0045.

### D4. The bed: both rests, and the third

The bed volume is a flat box at (105.7, -127.4, 105.4), 10 by 13.7, turned by 45 degrees. While the hero is in it the rest prompt (context 32) shows on each tick; a Square press starts the routine. There is no first-tick rule. **Resting always works**; the flags only choose what the night brings.

Common start: hold the selected hero; fade to black 1.5 s, waited; the **selected** hero's health to full (magic is not touched); hero to record 12, (99.6, 99.9), facing (-0.69, -0.72). Then the first case that fits:

| Case | Test | Story |
| --- | --- | --- |
| A, step 1.31 | 22 off and 152 on | movie 7, Grayson wakes him |
| B, step 1.44 | 27 off and 191 on | Grayson wakes him, no movie |
| C, step 1.53 | 29 off and 204 on | movie 10 |
| D | none | only sleep |

| Tick (from the press) | A | B |
| --- | --- | --- |
| 0 | hold, fade out starts | the same |
| 91 | heal, move | heal, move; **27 and 193 set now** |
| next | movie 7 (31.1 s, or until skipped) | no movie |
| then | castle place emptied; the set with Grayson at the bed (95.8, 95.5) loaded; shot 9 | the same |
| + load | fade in 0.5 s, waited 30 | the same |
| +30 | line 50, until closed (go to the courtyard) | line 376, until closed (Torak waits in the hall) |
| close | fade out 0.7 s, waited (42) | fade out **0.5 s**, waited (31) |
| then | castle place emptied; the set with Grayson in the hall loaded; normal camera; 2 ticks | the same |
| then | fade in 1.0 s, not waited | the same |
| then | **22, 642 and 153 set now**; hero free | hero free |

| Tick | C | D |
| --- | --- | --- |
| 0 to 91 | common start | common start |
| then | sets 29, 205 and 63; movie 10 (19.0 s); 1 tick | wait 1.0 s |
| then | fade in 1.5 s, waited (91) | the same |
| then | free | free |

- Case A sets its flags **last**, B and C set theirs **first**. Nothing can interrupt either, so it only matters to a rewrite that lets a load or a menu in between.
- **With 152 off the bed gives case D.** A player who goes to bed before he has talked to Torak sleeps, and nothing changes. The same holds for 191 off after 22, and for 204 off after 27.
- **A movie takes the black away** (SPEC-0052, "Fade across a movie"): the screen is clear when it ends, and the fade in that follows starts from black again. In case A the set with Grayson may still be loading then, so the room can show for a moment before the fade in. In case C only one tick lies between.
- Flag 63 mends the bridge to the Glade.
- At B Torak's set is asked for when the hero next touches volume 14 from outside. The bed is in volume 13, so walking to the hall does it.

### D5. The courtyard and its lessons, pack 1056

#### D5.1 At every load

158 sets 23; 167 sets 24; 180 or 185 sets 26. Then the set of people and props is chosen. The arrival record 0 is (51.9, 23.0, 382.5), facing +z; it touches no lesson volume.

The first test that fits, from the top:

| Test | Trainer | Pupils and targets | Others | Props shown |
| --- | --- | --- | --- | --- |
| 30 on | none | the minions of the dark castle | none | none |
| 191 on | none | none | Lawrence (74.4, 390.1), Cadmere (169.7, 698.6), Rufus (31.6, 675.9) and patrols, while 29 is off | 0 to 7 and 10 |
| 26 on | Torak (3.0, 428.6) | none; the shot comes from the wall | the same people | 0 to 7 and 10 |
| 24 on | Torak (-22.2, 34.3, 326.1) on the wall walk | Dummy (-26.5, 33.3, 317.2); Grayson (-30.5, 366.3); one Crokabek per open nest | while 174 is off, knights on the wall walk; after it the people as above | 0 to 7 |
| 23 on | Torak (-20.9, 370.0) | Dummies (-35.1, 388.9), (-35.1, 381.0), (-29.0, 385.0); Grayson | people | 0, 1, 5, 6, 7, 10 |
| 22 on | Torak (18.8, 342.0) | Dummy (30.2, 333.7); Grayson (56.0, 331.7) | people | 1 to 7 and 10 |
| none | none | none | people | 0 to 7 and 10 |

**Props 0, 2, 3, 4 and 10 are still targets** at the places of the living Dummies: (30.0, 333.9), (-34.0, 389.0), (-36.0, 381.0), (-29.3, 385.1) and (-26.5, 321.2). Each is shown when the living one of that place is absent, and hidden when it is there (what they look like is Medium; the places and the tests are High). Two targets in one spot mean the prop was not hidden.

Always present: Lady Prunella on patrol, Jarvesund (265.9, 41.2, 667.4), Jarvesald (267.7, 30.4, 659.6) and a Turtum that wanders in a square of 20 around (76.1, 26.1, 709.4).

Two hints, each once in the game and at any stage: x 54.7 to 80.7, z 706 to 716.6 (line 77, flag 653, the Turtum) and x 261 to 272.6, y 33 to 38.7, z 681.5 to 684.9 (line 78, flag 652, the vines). They show when the hero is free and not talking.

#### D5.2 How a lesson runs

Rules for all four:

- On each tick the five Dummies are made undamageable. They are hit and react, but lose no health and never die.
- While 191 is off, one lesson is run per tick, chosen in the order 26 shield, 24 Mote, 23 spin, 22 chain. **So a load that raises the stage ends the older lesson for good**, passed or not.
- Each lesson has a **talk volume** and an **area**. Only the opening talk needs the talk volume: it starts by itself on any tick with the hero in it, free and not talking. Every later talk starts by itself wherever he is.
- A talk that changes a flag does so before its line is shown.
- **"Has hit"** means that the Dummy is on the hit list of the present blow. The list is emptied at each new blow, so a chain counts by its third blow only.
- **A mistake** is remembered when it is made (one at a time, the first counts) and told on the first tick without a melee attack. Its three lines come in turn; another kind of mistake starts with its own first line. The hero is not turned to the trainer.
- Hitting a Dummy starts fight music as with an enemy (SPEC-0009).

| Lesson | Talk volume | Area |
| --- | --- | --- |
| Chain | x 13.4 to 24.6, z 336.9 to 347.5 | x 0.1 to 83.0, z 284.2 to 379.8 |
| Spin | x -25.7 to -17.5, z 366.3 to 375.4 | x -69.9 to 2.7, z 351.6 to 406.0 |
| Mote | x -29.3 to -5.3, z 310.7 to 343.6 | x -71.3 to 3.7, y 27.1 to 52.6, z 304.3 to 349.9 |
| Shield | x -1.8 to 6.6, z 424.7 to 432.1 | x -71.1 to 12.9, z 399.6 to 441.3 |

A talk that was lost (for example by a load between a flag and its words) is caught up with a Square talk to Torak: 155 without 632, 161 without 633, 173 without 634, 190 without 191.

Other Square talks with him: with 188 on and 189 off, line 4; with 174 on and 179 off, lines 61, 62, 63 in turn.

#### D5.3 Chain lesson (1.32) and spin lesson (1.34)

**Chain.** Opening talk: line 58, sets 154 (59 and 60 follow in later talks).

**Pass**, with 154 on: the hero is in his third swing, attack state 4, and the Dummy (30.2, 333.7) is on that blow's hit list. No area test. Sets 155 at once, then the talk (line 36, later 37 and 38), which sets 632.

The way there, from SPEC-0036 "Combo windows": the second press must come 20 to 33 ticks after the first swing began, the third 17 to 30 ticks after the second began. A press too early gives a jab, one too late ends the chain. Presses 25 ticks apart pass.

| Mistake, tested in this order | Where | Lines |
| --- | --- | --- |
| Third swing running and the Dummy not on its list | area | 42, 41, 40 |
| A jab that follows a jab (attack state 6 with its repeat count above 1) | area | 54, 53, 52 |
| Spin | area | 48, 47, 46 |
| Jump attack (state 12) | area | 51, 50, 49 |
| Lunge | area | 45, 44, 43 |
| Three single first swings within 3.0 s | anywhere | 57, 56, 55 |

- **The first row is true at the start of every third swing**, also of a good one, because the blade has not arrived yet. The mistake is noted and then thrown away when the hit lands: the pass clears it. A rewrite that tells the mistake at once scolds the player for doing it right.
- The last row counts blows that begin after a tick without a melee attack and stay a first swing. A second swing, a jab, a spin, a lunge or a jump attack empties the count and takes back a remembered mistake of this kind. The three times must all be no more than 3.0 s old. When the mistake has been told the count starts from nothing: three new swings are needed for the next line.

**Spin.** Opening talk: line 33, sets 160 (34 and 35 later).

**Pass**: during **one** spin (either direction) the three Dummies have each been on the hit list. Three private marks are kept while the spin runs and cleared on any tick without a spin. When all three are on: 161 at once; the routine waits until the spin has ended; the talk (line 14, later 15 and 16) sets 633.

In this lesson a spin takes the place of any mistake already remembered; "the first counts" holds for the others only.

The three stand in a triangle with sides of about 7 to 8, middle near (-33.1, 385.0). Standing in the middle works.

| Mistake | Where | Lines |
| --- | --- | --- |
| Any spin that ends without all three | **anywhere** | 22, 21, 20 |
| Third swing | area | 19, 18, 17 |
| Jab after a jab | area | 28, 27, 26 |
| Jump attack | area | 25, 24, 23 |
| Lunge | area | 31, 30, 29 |

#### D5.4 Mote lesson (1.39)

On the wall walk, 10 above the yard. All steps run from the lesson's one test per tick, highest flag first.

| State | Test | Then |
| --- | --- | --- |
| 169 off | in the talk volume, free, not talking | talk: line 13, sets 169 |
| 169 on | the first tick of a load in this state | the Fire Mote (item 160) appears at (-34.5, 35.2, 323.8), once per load |
| | hero holds item 160 | sets 170; line 12 (put it on the weapon) |
| 170 on | the weapon carries a fire Mote | sets 171; waits until he is free; line 11 (hit the Dummy) |
| 171 on, 172 off | any melee attack with the Dummy (-26.5, 317.2) on its hit list | sets 172; waits until the attack is over; line 10 (now charged) |
| 171 and 172 on | **the charged Mote swing** (attack state 10) with the Dummy on its list | sets 658; line 9 |
| 658 on | next tick of the lesson | sets 173; talk (line 6, later 7 and 8) sets 634 |

- **From 170 to 172, when the weapon has no fire Mote and he is not attacking, 171 is taken away.** If he also has no item 160 and stands in the area, he is given 100. So a spent Mote never blocks the lesson. With 172 on, equipping again sets 171 and gives line 10 at once.
- While he is in the area both heroes' magic is filled on each tick, until 173.
- The powered swing: hold attack for 50 ticks or more with a fire Mote on the weapon, then let go.
- A hero who already owns item 160 gets 170 on the tick after 169, and the pickup appears all the same.

#### D5.5 Shield lesson (1.43)

| State | Test | Then |
| --- | --- | --- |
| 188 off | in the talk volume, free, not talking | sets 187; gives 20 Fire Motes; sets 188; line 5, then line 4 |
| 188 on | the shield carries a fire Mote | sets 189; waits until Square is let go; line 3; **that talk switches the launcher on** |
| 189 on | a shot has been turned back | sets 190; launcher off; waits until he is free; talk (line 0, later 1 and 2) sets 191 |
| 189 on | the shield has no fire Mote | 189 off, launcher off |

- **The launcher** shoots from (-53.9, 37.1, 421.5) toward (-16.8, 20.2, 423.8): a fire shot at once and then every 3.0 s (180 ticks), speed 0.9 per tick, life 65 ticks, damage 3, radius 2. When the lesson itself opened the talk, the first shot comes after its box is closed; after a Square talk it comes while the box is still open. It is not aimed at the hero. He must stand in its line, near the lower point, face it (west) and hold the shield up.
- **The shot must be turned back, not only blocked** (SPEC-0029, Behavior 9, reflected shots). Only that sets 190. It is tested before the "no fire Mote" row, so a shot turned back with the last charge counts.
- In the area, with 188 on and 190 off, he is given 20 more when he has none.
- **After a load with 189 on the launcher is silent**, because the word that Torak has spoken is private. A Square talk with Torak (line 3) starts it. So does taking the fire Mote off the shield and putting it on again.
- After 191 no lesson runs again, and at the next load there is no trainer.

Flag 25 with a lunge lesson exists in the script (lines 65 to 67, flags 181, 182, 635), but nothing sets 25 in play and its volumes are not registered.

#### D5.6 The nests (1.41)

A nest is open when 174 is on, 179 is off and its own flag is off. **At a load all other nests are switched off** and not drawn: before Lazlo's order there is nothing to break, and a broken nest does not come back.

| Nest | Place | Flag | Crokabek |
| --- | --- | --- | --- |
| 0 | (-43.8, 50.2, 434.7) | 625 | (-61.2, 46.3, 417.5), sentry |
| 1 | (114.8, 41.0, 339.5) | 626 | (108.3, 43.1, 332.0), sentry |
| 2 | (140.6, 65.3, 501.0) | 627 | (141.8, 69.3, 532.2), sentry |
| 3 | (-24.1, 41.2, 626.5) | 628 | (-30.7, 45.7, 640.0), sentry |
| 4 | (264.9, 47.7, 689.7) | 629 | (266.0, 49.9, 688.8), hidden until he is within 5 |

- **Three blows each.** Every blow breaks one stage and shows the next, which cannot be hit for 0.4 s (24 ticks). One swing therefore counts once.
- The third blow sets the nest's flag and the next free one of 175 to 179, and shows line 72, 73, 74, 75 or 76 **by count**, not by nest.
- A nest that was begun and left is whole again after a load.
- **The birds do not matter for the goal.** They have 25 health, and come back at each load of the courtyard while their nest is open, also when killed. When the nest falls, its bird stays until the next load.
- Nothing Tor throws reaches a nest: he must climb. The ways are goal 71 of SPEC-0058; one goes over the Turtum's shell, one along ceiling vines, and the two hints of D5.1 stand there.
- With 179 on, Torak on the wall gives line 64 and sends him to Lazlo.

### D6. The kitchen, pack 1163

#### D6.1 At a load

The barrier at (-52.3, 78.7), across the way to the courtyard door, and its volume (x -55.8 to -48.8, z 73.8 to 83.5) exist only while 155 is off or 30 is on. In the volume Square gives line 12 (locked). So before the chain lesson is passed the kitchen and the courtyard are not joined here; Faun is reached from the castle side. The barrier is chosen at the load: a pass of the lesson opens it for the next visit.

People: Servant Faun (-65.6, 91.9), five Miamice, Cormac, Henry, Darius, Quintin; and Sir Harlag (-84.7, -28.8) while 29 is off.

**The catching rules are on only while a game runs.** At the arrival step: with 156 on and 158 off (and 30, 31 off) the game is started afresh with count 0. In every other case catching is switched off: the Miamice run about but cannot be picked up.

#### D6.2 Faun

First that fits: 160 on, lines 1 to 3 in turn; 158 on, line 4; 156 on, lines 5 to 7 in turn; **632 on: the game starts, 156 is set, line 8**; else lines 9 to 11 in turn.

#### D6.3 The Miamice

Starts: (-88.5, 63.6), (-79.9, 88.0), (-95.2, 91.2), (-70.1, 68.0), (-92.5, 74.9). The full behaviour is Behavior 28 of SPEC-0029. What this place needs of it:

| Rule | Value |
| --- | --- |
| Flees | from a **moving** hero within 10. Never from one who stands still, and not from one who sneaks outside the cone (1 radian) it looks into |
| Can be caught | closer than 4.0, the hero facing it (cosine above 0.5), and only while it stands or wanders, not while it flees |
| Catch, carry, drop | Square at the prompt; he walks with it in his hands; Square sets it down |
| The cage | x -70.91 to -65.49, z 55.30 to 60.45 |
| Set down in the cage | counts, and it stays there |
| Set down on the rim (the strip between the cage's edge at z 60.45 and the field's edge at z 61.0 to 61.2) | it goes back to its own start place |
| Set down elsewhere | it runs again |

#### D6.4 Counting

Each delivery steps the count. The kitchen's own routine looks once per tick:

| Count | Then |
| --- | --- |
| 1, 2, 3, 4 | line 43, 44, 45, 46, once each, in that order |
| 5 | sets 158 and **23**, stops the game, and Faun's line 4 follows at once, wherever the hero stands |

- **All five in one visit.** The count and the cage are private: leaving, loading or dying puts all five back. Flag 156 stays, so the game runs again by itself on return, without a talk.
- There is no clock and no way to lose. Flag 157 (failed) exists but nothing sets it.
- 23 is set here, so Torak stands at the spin lesson at the next load of the courtyard.

#### D6.5 Harlag

After 1.45 (194 on, 195 off) a talk with him plays a scene and then sets 195: fade out 0.5 s waited; letterbox; hero to record 27; Harlag loops his idle; fade in 0.5 s; hero walks to record 26; shot 4 at half speed, waited (233 ticks); 1.0 s; cut by fade to shot 6; lines 21 to 26 with shots 5 and 6 in turn, Harlag playing one clip before line 22; fade out 0.5 s waited; letterbox off; normal camera; fade in 0.5 s. Before 194: lines 87 to 89. After it: 84 to 86, and from flag 200 on 85 and 86. 195 only brings the Old Knight into the hall. No level script outside the castle and the kitchen asks for it, so the way to Cogham is open without this talk.

### D7. The guardroom, 1152, and the sewer entrance, 1173

**Malcom** (78.8, 26.0). First his later lines: 29 on, 1 to 3; 28 on, 4; 27 on, 5 to 7. Then, with 23 and 633 on: 167 on, lines 8 to 10; 162 on, lines 11 to 13; else sets 162 and gives line 14. Otherwise lines 15 to 17. So he sends nobody to the sewers before the spin lesson has had its last talk.

**The lever** of 1173: a volume of radius 2.7 at (21.7, 0.1), on the lower floor. Square with 162 on and 167 off works, else line 0.

| Tick | What |
| --- | --- |
| 0 | the hero walks to record 7, waited; his pulling clip starts (about 68 ticks, not waited) |
| then | the lever plays, 57 ticks, waited; it is changed for the pulled one |
| then | shot 4 on the gate; sound 11; the gate plays, 93 ticks, waited |
| then | 1.0 s; **flag 630**; normal camera; hero free |

The lever is up again at each load and can be pulled again while 167 is off; the gate is open at a load with 630 on.

**The shaft**: a volume of radius 7.5 round (28.9, -12.1). With 630 on, Square loads the sewers. The shaft's middle is a solid column: stand at its side, for example (29, -5). Valrigard (-26.1, 47.5) only talks (lines 4 to 8). No enemies.

### D8. The Meridell Sewers, pack 1171

#### D8.1 In and out

**The hero lands at the east end, (92.0, 9.0, -2.4), facing west, beside the ladder.** There is no arrival step; the value left by 1173 is not read. The camera starts normal.

- A volume at the ladder's foot, (107.4, -3.1), says on a first tick how many clogs are left, while 33 is off: line 0 with none cleared, to line 4 with four cleared.
- The ladder's top (feet at about y 14.8 or higher) loads 1173, on a first tick; this one load names door 0 as its landing place, and value 120 then moves the hero to record 2 beside the shaft. **It asks for no flag**: he may leave early and come back; 630 stays on, so the shaft is still open. Cleared drains stay cleared.

#### D8.2 The five clogs

| Drain | Place | Flag | Enemies near it |
| --- | --- | --- | --- |
| 0 | (-112.8, -0.9, 56.0) | 637 | one Slorg, waiting in sight |
| 1 | (5.7, -0.9, 72.7) | 638 | one Slorg, hidden |
| 2 | (-188.2, -18.6, 152.4), lower | 639 | three Tentacles, one Slorg |
| 3 | (-385.9, -1.3, 2.8) | 640 | two Tentacles |
| 4 | (-347.0, -1.3, -51.8) | 641 | one Slorg |

- Each clog is three breakables in one place, one behind the other. A blow breaks the outer one and shows the next.
- When the last one breaks, the next tick sets the drain's own flag, then counts: **the count of cleared drains sets 163, 164, 165, 166 and at five 167 and 33**, and shows line 5, 6, 7, 8 or 9. The order is free. The number of the flag 163 to 167 is the count and not the drain.
- **After a load** a cleared drain shows its two inner pieces again without the outer one. They can be broken; the last gives the line of the present count again and changes nothing. A drain that was begun and left is whole.
- From the landing the nearest is drain 1, then 0, 2, 3, 4. The three levers open short cuts only.

#### D8.3 Enemies

They belong to the pack itself, so **a kill lasts over loads** and is in the save. None is needed for the goal; there are no waves and no gates. There are **10 Tentacles and 8 Slorgs**. Tentacles have 60 health, Slorgs 75 (SPEC-0065).

| Tentacle | Comes out within | | Slorg | Way |
| --- | --- | --- | --- | --- |
| (-33.9, -3.1) | 16 | | (15.6, -82.4) | patrol |
| (-106.4, -2.9) | 40 | | (-347.0, -60.8) | patrol |
| (-354.1, 14.2) | 1, or woken by the next one | | (-157.0, 7.5) | patrol |
| (-370.5, 2.7) | 40, seen from the start | | (-183.0, 131.7) | patrol |
| (-256.7, 111.0) | 16 | | (-241.1, 131.2) | patrol |
| (-257.0, 157.8) | 5 | | (-346.1, 66.9) | hidden, comes out within 20 |
| (-234.1, 134.1), (-212.1, 133.2), (-188.8, 152.5), (-171.4, 135.4) | 16 each | | (7.1, 64.7) at drain 1 | hidden, comes out within 5 |
| | | | (-113.4, 55.7) at drain 0 | waits in place, seen from the start, comes within 15 |

**The distances are not fixed circles.** Each is multiplied by a factor for how the hero moves: 0.7 standing, 0.75 slow walk, 1.5 walk, 1.75 run (SPEC-0038, Behavior 40). So 16 is 11.2 for a hero who stands and 28 for one who runs; the Tentacle with 1 wakes only when he all but stands on it, or by its neighbour. Height does not count. The same holds for the bird of nest 4 (D5.6). A hidden enemy cannot be hit before it comes out; the two marked "seen from the start" are drawn and can be hit while they wait.

#### D8.4 Levers and floats

| Lever | Place | Opens |
| --- | --- | --- |
| 5 | (15.6, 57.9) | gate 2 |
| 6 | (-384.2, -63.9) | gate 0 |
| 7 | (-356.1, -38.7) | gate 1 |

Square, once per load, not saved. The hero walks to the lever's mark; it plays and is changed; fade out 0.5 s waited; fade in with a shot on the gate; sound; the gate plays, waited; 1.0 s; fade out 0.5 s waited; normal camera; fade in 0.5 s. At lever 6 the shot is waited for first.

Lengths: each lever 57 ticks. Lever 5: shot 44, gate 2 73 ticks. Lever 6: shot 344, then gate 0 97 ticks. Lever 7: shot 44, gate 1 73 ticks. A shot that ends before its gate rests on its last picture.

34 floating platforms each have a volume of their own: a platform sinks while the hero stands on it and rises when he has left. That is all; none of them breaks and nothing is counted.

Chests, by the middle of the place where the hero can open them: (-212.8, 115.5), closed by an element, (-430.8, -66.0) and (-101.9, 152.2).

### D9. The hall scenes of the castle

#### D9.1 Torak sends him to Cogham (1.45)

Volume 10: x -9.1 to 8.3, z -105.6 to -67.3, ground floor. **It acts on the fourth tick of an unbroken contact, and on no other tick.** Record 0 lies inside. A hero moved on by an arrival step has left it in time; one who comes from the village starts the scene four ticks after the landing. If the flags become right while he is inside, he must leave and come back. A talk with Torak plays the same scene.

| Tick | What |
| --- | --- |
| 0 | hold the hero; fade out 0.5 s, waited |
| 31 | weapon away; letterbox; hero to record 77 (4.8, -87.4), Torak to 75 (-4.0, -83.0); shot 15 (115 ticks, not waited; it then rests on its last picture); fade in 0.5 s, waited |
| 61 | hero walks to record 76 (1.3, -85.9) and turns, waited |
| then | line 19; shot 13, line 20; shot 16 for 1.0 s; shot 14, line 21; shot 13, line 22; shot 11, line 23 |
| +1 | Torak walks off to (-3.0, -76.3), not waited; fade out 1.2 s, waited (73) |
| then | Torak's set away; letterbox off; normal camera, which frees the hero; fade in 1.0 s, not waited; **then 194** |

After it the guest place stays empty: he already stands in volume 14, which asks for people only on a first tick. The Old Knight or Lady Anabel comes when he has left that volume and entered it again.

If the scene starts before Torak has been loaded, his placement does nothing; but his own place is within 0.8 of record 75, so he appears where he should. Load him early all the same.

#### D9.2 To the King (1.51)

The doors are three triggers one behind the other, on the line x 0, walking +z.

| Trigger | Where | Test | What |
| --- | --- | --- | --- |
| 9 | x -11.1 to 11.1, z 42.0 to 61.6 | first tick; stage 28, 202 on, 622 off | the doors open |
| 5 | x -5.7 to 5.7, z 87.3 to 105.4 | 203 off | the King's talk |
| 4 | x -7.2 to 6.2, z 53.2 to 60.4 | 203 on, 204 off | the knighting |

**Trigger 9.** Sets 622 first; hero to record 14 (0, 43.0); both leaves play at once, not waited (109 ticks the leaf at x -9, 97 the one at x 9); the panel goes; shot 6 (127 ticks, not waited); Korbin walks aside to (-4.7, 49.2), not waited; 30 ticks; hero walks to record 15 (0, 62.1), waited; the normal camera frees him. He now stands past trigger 4.

**Trigger 5**, the talk before the King:

| Order | What |
| --- | --- |
| 1 | hold; fade out 0.7 s, waited; weapon away; letterbox |
| 2 | King loops his clip; hero to record 82 (0, 84.2); Torak to 83 (5.7, 73.6); Korbin to 87 (5.0, 95.7) |
| 3 | fade in 0.5 s; shot 25, waited (235 ticks); cut by fade (0.7 s out, 0.4 s in) to shot 28; line 43 |
| 4 | shot 26; Torak is **placed** at (3.4, 82.6), he does not walk there; 1.5 s; shot 27; line 44 |
| 5 | cut by fade to shot 29; King to record 85 (0.2, 96.9), walks to (0.4, 88.9); 1.5 s; line 45 |
| 6 | fade 0.7 s out, 0.4 s in; Korbin to record 13; 1 tick |
| 7 | **203 and 151 set; movie 8** (44.0 s); letterbox off; normal camera; free |

He is free at (0, 84.2), just before trigger 5.

#### D9.3 The knighting (1.52)

**Trigger 4 lies behind him.** He must turn round and walk back to the doorway. After a load with 203 on and 204 off he meets it on the way in instead.

| Tick | What |
| --- | --- |
| 0 | hold the hero; fade out 1.0 s, waited (61) |
| then | weapon away; **204**; movie 9 (79.2 s); 1 tick; letterbox; fade in 0.5 s |
| 0' | hero to record 94 (7.4, 56.9); Harlag, Rufus, Ebard to (-4.6, 47.1), (-2.9, 42.5), (2.2, 42.5); Torak to (4.6, 47.1); 1 tick; shot 30 |
| 1' | the first knight walks to (-4.3, 30.3); 10 ticks |
| 11' | the other two walk to (-2.9, 26.9) and (2.2, 26.9); 8 ticks |
| 19' | Torak walks to (4.6, 30.3); 2.5 s |
| 169' | fade out 0.5 s, waited (31); castle place emptied, King's own set loaded; hero to record 95 (3.3, 56.7) facing out; 1 tick; normal camera; letterbox off; fade in 0.5 s; free |

#### D9.4 The Old Knight (1.54)

Volume 10 again, fourth tick, with 205 on and 206 off: shot 14; hero to record 80 (-3.0, -76.3); line 3; 206; normal camera. After the third rest he comes from the east hall, so he meets it on the way to the great door. A talk with the Old Knight sets 206 without the shot.

### D10. What is kept, what is new

| Thing | Another visit in the same game | After a load of a save |
| --- | --- | --- |
| Flags, items, opened chests | kept | as saved |
| Killed sewer enemies | stay dead | as saved |
| Killed Crokabeks with an open nest | back | back |
| Miamice in the cage | all five back | the same |
| Clog or nest begun, not finished | whole | whole |
| Sewer levers and gates | reset | reset |
| Gate of 1173 | open with 630 | open with 630 |
| Lesson step | from its flags | from its flags; at 189 talk to Torak |
| Turn of a person's lines | starts anew | starts anew |
| The Fire Mote of the lesson | appears again while 170 is off | the same |

### D11. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| Sewer enemies come out too early or too late | Their distance is scaled by standing, walking or running (D8.3) |
| Tentacles at the first two drains | Slorgs wait there (D8.2) |
| The bed does nothing for the story | 152 must be on: Torak first (D4) |
| Torak scolds after a good chain | The mistake is noted at once but told only after the attack, and the pass clears it (D5.3) |
| The chain never passes | The Dummy must be on the third blow's own list; it must stay hittable though it loses no health (D5.2) |
| Three separate spins add up to a pass | The marks are cleared when a spin ends (D5.3) |
| Two Dummies in one place | A still prop is shown only where the living one is absent (D5.1) |
| The Mote lesson is stuck without Motes | 171 falls back and 100 are given in the area (D5.4) |
| No shots after a load in the shield lesson | True to the original: a talk with Torak starts them. Do not leave Torak out (D5.5) |
| A plain block ends the shield lesson | Only a shot turned back does (D5.5) |
| Miamice cannot be caught, ever | They flee from movement only: stand still or sneak. Catching is on only with 156 on and 158 off (D6) |
| The count of Miamice is kept after leaving | Count and cage are private (D6.4) |
| Nests can be broken before Lazlo's order, or in one swing | Closed nests are switched off; 0.4 s between stages (D5.6) |
| The wrong flag of 163 to 167 or 175 to 179 | They count; the own flag of the drain or nest is another one (D5.6, D8.2) |
| The hero starts the sewers in the far west | He lands at record 0, in the east at the ladder (D8.1) |
| The next lesson does not come after the sewers or after Lazlo's thanks | 24 and 26 are set by the load of the courtyard (D1) |
| Scenes of the hall start for a hero from a side door | Fourth tick of unbroken contact (D9.1) |
| Nobody in the hall | The landing place is inside volume 14, and its first contact must count (D3.2) |
| The King's room is open too early, or shut after the knighting | Panel and leaves follow 28, 622 and 30 (D3.1) |
| Nothing happens after the King's talk | The knighting waits at the doorway behind the hero (D9.3) |

### D12. Order of building

1. Doors, arrival values and records of the six packs (D2).
2. Castle volumes 11 to 15 and the stage table (D3).
3. The bed (D4), first with case D.
4. The courtyard's choice of people and props, then the lessons in story order (D5).
5. The kitchen game (D6).
6. Lever, shaft, clogs and ladder (D7, D8); enemies last.
7. Nests (D5.6).
8. The hall scenes (D9).

### D13. Test list

| Nr | Setup | Action | Result |
| --- | --- | --- | --- |
| 1 | new in the castle, 152 off | Square at the bed | black, healed, 1.0 s, picture; no flag |
| 2 | 152 on | Square at the bed | movie 7, line 50, then 22, 642, 153; Grayson in the east hall |
| 3 | 22 on, chain talk done | swing, press 25 ticks later, press 25 ticks later, at the Dummy | 155 when the third blow lands, no scolding, then 632 |
| 4 | the same | three single swings within 3 s | after the third: line 57; again: 56 |
| 5 | the same | full chain into the air, in the area | after the swing: line 42 |
| 6 | 23 on, 160 on | spin that hits two Dummies | line 22; 161 stays off |
| 7 | the same | spin in the middle of the three | 161; talk after the spin; 633 |
| 8 | 632 on | talk to Faun, cage three, go out and in | game runs at once, five Miamice at their starts, count 0 |
| 9 | game runs | cage the fifth | 158 and 23, Faun's line 4 without a press |
| 10 | 156 off | run after a Miamouse | no catch prompt |
| 11 | 23 on, 633 off | talk to Malcom | line 15; 162 stays off |
| 12 | 630 on | Square at the shaft | the hero stands at (92.0, 9.0, -2.4) facing west |
| 13 | two drains cleared | break the last piece of drain 3 | 640 and 165, line 7 |
| 14 | after test 13 | climb out, come back | three drains without their outer piece; the ladder's foot gives line 3 (two left) |
| 15 | five cleared, straight from the sewers | look at the courtyard | 24 on, Torak on the wall walk |
| 16 | 170 on, last Fire Mote used, in the area | wait | 100 Fire Motes given |
| 17 | 174 on | three blows at nest 3, 24 ticks or more apart | 628 and 175, line 72 |
| 18 | the same | two blows, leave, come back | nest 3 whole |
| 19 | save with 189 on, load | stand in the line | no shot; talk to Torak; first shot; turn it back: 190, 191 |
| 20 | 193 on | come in by the guardroom door | no scene until he walks into volume 10 |
| 21 | the same | come in from the village | scene four ticks after the landing |
| 22 | 201 on | enter, walk to the King | 202 and 28; doors open (622); talk (203); movie 8 |
| 23 | after it | walk back to the doorway | 204, movie 9 |
| 24 | 204 on | bed | 29, 205, 63, movie 10; the Old Knight in the hall |

### D14. Open points

1. The looks of courtyard props 0 to 7 and 10 have not been seen; that five of them stand for absent Dummies follows from place and test. Props 1, 5, 6 and 7 are shown at every stage before 30. Medium. Default if unresolved: show them as the table says.
2. The lengths of shots, clips and movies come from the disc's own key and picture counts; shots without a length stand still. The time a set of people takes to load is not fixed. Default if unresolved: wait for the end of the load.
3. The four puffs of D3.1: place, look and test are High, that they are signposts is Medium. Default if unresolved: build them as placed effects with those tests.
4. None of these scenes has been compared with the running game. Default if unresolved: use the tables.

## Part E: Illusen's Glade, Gnarfas, and the escape (steps 1.55 to 1.66)

### E0. Scope and how to read this

This part covers the walk from the castle to the Glade (packs 1023, 696, 1230, 706), the Glade with its four caged knights and the lift (956), the fight with Gnarfas (985), the fall of darkness, the way back through the occupied country, the castle at night (1098) and the run from the Faerie Sisters (1174), up to the moment Act 2 starts. Gnarfas himself is SPEC-0020; the Sisters are SPEC-0011; the Darkest Faerie is SPEC-0054. Here is told how the places, the scripts and the enemies work together.

- Positions are (x, y, z) in units. "Distance" is horizontal unless said otherwise. A heading of 0 looks along +z, 90 along +x, 180 along -z.
- 60 ticks are one second. A wait may be 1 tick longer or shorter than the tables where two script steps meet.
- "Record n" is entry n of the pack's own entry list. "Object n", "trigger n", "camera n", "effect n" and "line n" are the pack's own numbers. "Set n" is character region number pack + 1 + n.
- "First contact" means the first tick of the hero's touch (part I of SPEC-0069, section I3.8). Standing in a trigger when a condition becomes true does nothing; he has to leave it and come in again. Where a trigger works differently, it is said.
- "While he touches" means the routine works on every tick of the contact.
- How enemies wake, notice, fight, die and are kept in memory is part H of SPEC-0069, sections H1 and H3 to H6. The two rules that matter most here: a streaming set keeps at most 6 characters alive at once and only within 280 of the hero; and Minions cannot be seen until they notice the hero.
- Only Tor is played. Roberta is not there, and changing hero is refused. If Tor dies, the game is over.
- Confidence is High unless a line says otherwise. Nothing here was watched in the running game.

### E1. The route as a checklist

| Step | Place | What the player does | What comes on |
| --- | --- | --- | --- |
| 1.55 | 1023, 696, 1230, 706, 956 | Walks from the castle to the Glade | 207 (slab at the bridge). 63 is already on; it came with 205 at the bed in 1098. (62 comes at the start of 706 only if none of 62 to 67 is on, so only on a visit made before that) |
| 1.56 | 956 | Four times, in any order: kills the guard, breaks the lock, Square at the cage | 208, 209, 210, 623; with the fourth also 211 |
| 1.57 | 956 | Rides the lift up and steps out of the small sphere at the top | 212 |
| 1.58 | 956 | Climbs round to the summit and walks into the slab | movie 11 |
| 1.59 | 985 | Beats Gnarfas | 213 (only if his second phase came), 214; movies 12 (same condition) and 13 |
| 1.60 | 985 | Walks straight ahead into the slab | 64; movie 14 |
| 1.61 | 956 | Watches the scene, then meets the first Minion Archer | 216, 10, 18, 30, 47 (and 64 again), 217 |
| 1.62 | 706, 1230, 696, 1023 | Walks back; enters the village from the north; Square at the castle door | - |
| 1.63 | 1098 | Goes up to the second floor and into the slab over the throne doors | 218; movie 15 |
| 1.64 | 1174 | Barrier falls, section 1, over the fallen pillar | - |
| 1.65 | 1174 | Section 2, over the fallen pillar 46, section 3 | - |
| 1.66 | 1174 | Pillar 53 falls, west strip, end rectangle | 219, 220, 221; movies 16, 89, 18 |

All these flags are permanent and saved. Which movies have played is saved too, and is put back by a load.

**Places where the game can be saved on this route.** 1023 (-27.3, 25.4, 609.3); 1230 (192.6, 30.7, -159.9); 706 (18.9, 55.8, -523.0); 956 at the bottom (-646.8, -7.5, -668.6) and at the top (-662.2, 122.6, -721.5); 1098 (-15.3, -127.3, -83.3). There is none in 696, 985 and 1174. E11 tells what each one brings back.

### E2. The way out: 1230 and 706 by day

**1230, Meridell Plains.** The start of the pack picks one character set, once per load. In Act 1 before the darkness that is set 0 (6 Crokabeks, 2 Thieves, 2 Bandits, 3 Dumb Skeletons on the ledge near (630, 22, 42)). Set 1 needs flag 52, which nothing in a normal game turns on. The skeletons stand outside every walk mesh.

The three signs near (252, 25, -257) show lines 18 to 20. The way to the Glade road crosses at about (260, 37.7, -361).

**706, the road.** Start of the pack, in order:

1. If none of the flags 62 to 67 is on, 62 comes on.
2. One slot is made and one set is loaded by a thread. The first flag that is on decides: 67 set 5, 66 set 4, 65 set 3, 64 set 2, 63 set 1, otherwise set 0. Set 0 is the bridge builder Brendel at (84.1, 55.3, -478.2), heading 344. Sets 1 and 2 hold one harmless ambient creature each. **There is no enemy on this road in Act 1, by day or by night.**
3. The bridge: with 205 on at this moment the whole bridge is there, to see and to walk on. Without 205 the broken one is there. The choice is made once per load.

| Trigger | Place | What it does |
| --- | --- | --- |
| 1 | slab, centre (37.1, 54.4, -489.1), 67.5 along the bridge line, 7.6 thick, 80 tall | first contact: 207 comes on if it was off. It does not ask who touches it |
| 2 | small box at the shop door (83.2, 52.9, -385.8) | sign, line 0, by the look prompt |
| door 0 | upright plane (77.4, 54.2, -388.4), 4.8 wide | "Enter", Square. With 64 on and 67 off only line 1 (nobody inside). Otherwise the Neggs shop (world 76) |

**On this route set 1 is the one that is loaded.** The bed scene in 1098 turns on 29, 205 and 63 together, so whenever the bridge is whole 63 is on too. Brendel and the broken bridge belong to visits before that scene. He says lines 4, 5, 6 in turn. His lines 7, 8, 9 ask for 63, but with 63 on he is not in the loaded set, so they are never heard.

The road joins 956 at about (-114, 50, -532). No load screen, no placement: the hero walks over.

### E3. Pack 956 by day: the start

**Order of the start routine.**

1. Arrival step and door 0 are set up.
2. With 214 off, objects 2 and 1 are switched on. (With 214 on and 283 off only object 2.)
3. Slots: two while 64 is off (one for the Werelupes, one for the cage zones), one when 64 is on.
4. The lift: object 17 (lever) and object 9 (platform) at their start poses, the lift counts as **down**.
5. Triggers of the lift, of the summit, and the four zones.
6. The cages (E4).
7. A thread loads the big set: 64 off set 7 (Werelupes), 64 on set 8 (Minions).
8. Placed effects 9 to 51 run while the stage is 62 or 63, and are stopped from 64 on. Object 0 is switched on in stages 62 to 65.

**Arrival.** On foot from 706 nothing is placed. Back from the shop the hero stands at record 45 (78.1, 55.2, -388.3), camera distance 5. After a load by movie (E7) he first stands at record 0 (-703.1, 12.1, -813.4), at the foot of the lift.

**Set 7, twenty Werelupes.** Bashers have 75 health, Bone Throwers 85. All are hostile and can be seen from the start. None belongs to an alarm group: each wakes alone.

| Entity | Kind | Home | Start |
| --- | --- | --- | --- |
| 7 | Thrower | (-252.0, 60.7, -825.9) | patrol, path 0 |
| 8 | Thrower | (-672.0, 95.7, -613.6) | wander 50 |
| 9 | Thrower | (-555.8, 68.1, -560.2) | wander 50 |
| 10 | Thrower | (-676.4, 68.9, -744.4) | wander 50 |
| 11 | Thrower | (-682.5, 80.6, -494.3) | wander 50 |
| 12 | Basher | (-712.3, -2.7, -555.9) | wander 50 |
| 13 | Basher | (-621.0, -11.3, -600.4) | wander 50 |
| 14 | Basher | (-540.4, 12.0, -954.5) | wander 50 |
| 15 | Basher | (-765.1, -8.3, -780.0) | wander 50 |
| 16 | Basher | (-405.2, 5.6, -931.1) | wander 50 |
| 17 | Basher | (-137.4, 31.3, -723.0) | wander 20 |
| 18 | Basher | (-340.3, 22.2, -789.3) | wander 50 |
| 19 | Basher | (-243.0, 27.1, -726.6) | wander 50 |
| 20 | Basher | (-204.3, 28.4, -628.4) | wander 50 |
| 21 | Basher | (-811.6, 67.5, -765.6) | patrol, path 1 |
| 22 | Basher | (-736.4, -2.7, -532.0) | patrol, path 2 |
| 23 | Basher, **guard** | (-669.8, -4.6, -748.9), heading 142 | waits, comes out at 20 |
| 24 | Basher, **guard** | (-504.2, -5.8, -684.3), heading 272 | waits, comes out at 20 |
| 25 | Basher, **guard** | (-549.8, 6.4, -517.3), heading 160 | waits, comes out at 20 |
| 26 | Basher, **guard** | (-658.5, 21.7, -409.7), heading 337 | waits, comes out at 20 |

**The four guards are part of set 7.** They live from the start of the pack like the other Werelupes. The zones of E4 bring only the knights. All twenty stand on a walk mesh. Kill marks last as long as the pack stays in memory. **A save writes them down**, so after a load of it the killed ones stay away, guards included. If the hero walks off into 706 without a save until 956 leaves memory, they are forgotten and all twenty are back (SPEC-0006, Kill memory).

**Things to pick up.** On every load: a Water Mote at (-624.2, 123.8, -571.9) and a Supernova Mote at (-208.7, 29.3, -697.9). Only when the luck draw at the start of the pack allows it (SPEC-0021, "Pickup dispatch and the luck gate"): Leaf Motes at (-565.0, -7.7, -509.8), (-547.5, -3.8, -696.4) and (-303.5, 45.0, -633.9), a Sun Mote at (-610.0, -8.1, -825.5) and a Fog Mote at (-708.0, -5.3, -620.1). The Water Mote lies on the summit just before the slab that starts the Gnarfas fight, and Water is what line 14 there asks for. There are also three chests, at (-649.0, 95.9, -629.4), (-251.5, 37.5, -580.3) and (-617.4, 0.2, -456.0), and one digging place, at record 47 (-836.0, -8.8, -756.2) (SPEC-0021).

### E4. The four knights

#### E4.1 What belongs together

| | Master Torak | Sir Ebard | Sir Lawrence | Sir Cadmere |
| --- | --- | --- | --- | --- |
| Knight (entity, set) | 5, set 5 | 4, set 4 | 3, set 3 | 2, set 2 |
| Zone trigger | 3 | 4 | 5 | 6 |
| Zone shape | box, see below | sphere (-550.9, -3.6, -697.4), radius 77.4 | sphere (-547.4, 8.7, -534.5), radius 72.2 | sphere (-676.2, 8.7, -413.1), radius 99.7 |
| Cage trigger, centre | 21, (-670.8, -2.2, -747.8) | 23, (-502.3, -3.5, -684.5) | 22, (-550.5, 8.8, -514.6) | 24, (-656.0, 24.2, -413.8) |
| Guard | 23 | 24 | 25 | 26 |
| Lock (breakable) | 3 | 5 | 4 | 6 |
| Cage door (object) | 18 | 20 | 19 | 21 |
| Hero is put at | 54 (-666.5, -2.7, -753.1) | 58 (-509.1, -3.9, -684.2) | 56 (-547.5, 8.4, -520.7) | 60 (-658.6, 23.8, -407.5) |
| Knight is put at | 55 (-669.5, -2.7, -749.4) | 59 (-504.4, -3.9, -684.4) | 57 (-549.6, 8.4, -516.4) | 61 (-656.8, 23.8, -411.9) |
| Camera | 26 | 27 | 28 | 25 |
| Line at the lock | 62 | 78 | 76 | 74 |
| Line when free | 61 | 77 | 75 | 73 |
| Flag | 208 | 209 | 210 | 623 |

- The zone box of trigger 3 is turned: centre (-704.9, -7.1, -859.7), 417.7 along (-0.615, 0, 0.789), 270.7 along (0.789, 0, 0.615), from y -40.1 to y 25.9. The lift's lower end lies inside it. No two zones overlap.
- Each cage trigger is a box 5.6 wide, 2.4 deep and 5.3 tall in front of its cage door.

#### E4.2 The zones: knights only while the hero is near

On first contact by the hero, with 214 and 248 off:

1. Which knight: triggers 4, 5 and 6 have one each. Trigger 3 means Torak in his cage while 208 is off, and **the lift operator** (set 6: Torak again, entity 6, at (-680.9, 8.3, -837.6), heading 309) once 208 is on.
2. If that knight's flag is on, nothing happens. For the operator the flag is 64.
3. If the zone slot is in use, the routine waits, tick by tick, until it is free.
4. A thread then empties the slot, marks it as used, loads the set, waits until the hero has left **that** zone, empties the slot again and marks it as free.

So a caged knight is not in the world until the hero enters his zone, and is gone when he leaves. The cage, its lock and the guard are there all the time.

#### E4.3 The cage trigger

At the start of the pack, with 211 off, each cage trigger is made, its door is shown shut and its lock is made **unbreakable**. This is done for all four, whatever 208, 209, 210 and 623 say. With 211 on the triggers are not made at all and the doors stand open.

While the hero touches the trigger, on every tick, the first case that fits:

| Case | What happens |
| --- | --- |
| Guard not dead | the button prompt (context 3) is shown; a press does nothing |
| Guard dead, lock whole, first time in this load | the lock becomes breakable and the knight's lock line is shown (the routine waits until it is closed) |
| Guard dead, lock whole, later | nothing; the lock can now be broken by an ordinary blow |
| Guard dead, lock broken, knight's flag off | prompt (context 6); Square starts the scene |
| Guard dead, lock broken, flag on | nothing |

- "Dead" is the guard's kill mark. It counts at once and stays when the body is gone.
- The lock cannot be broken before the hero has stood in the trigger once after the guard's death. Blows before that do nothing.
- The hero may already stand in the trigger when the guard dies: this trigger works on every tick.
- If 211 comes on while he stands in another cage's trigger nothing changes; a new first contact with 211 on ends the routine at once.

**The scene.** Tick 0 is the press.

| Tick | What happens |
| --- | --- |
| 0 | black fade-out over 1.0 s begins; the routine waits for it |
| 61 | the cage's still camera; door at once in its open pose (no swing is seen); the hero at his record, height as stored; the knight at his record, height from the ground |
| 91 | black fade-in over 1.0 s, waited |
| 152 | talk with the knight: the line of the table |
| L | the player closes the box; black fade-out over 0.5 s, waited |
| L + 31 | zone slot emptied: the knight is gone. For Torak a thread loads the operator (set 6) into the slot. The knight's flag comes on. If all four are on, 211 comes on in the same tick |
| L + 61 | normal camera; the hero is free; black fade-in over 0.5 s |
| L + 91 | full picture |

The hero is not held by a call of his own here; the camera shot and the talk hold him. During the first fade-out (ticks 0 to 60) he can still move and be hit (Medium-High). The scene can be started for any knight in any order.

**After Torak's scene** the hero still stands in zone 3. Its thread, which loaded the caged Torak, is still waiting and empties the slot when he leaves. So the operator stands at the lift until the hero leaves the zone, and comes back every time he enters it again, as long as 64 is off. The operator has nothing to say: the talk lines 55 to 60 are tied to the caged Torak (entity 5) and ask for 208, and with 208 on that Torak is never in the world. So they are never heard.

### E5. The lift and the climb

**Ready** means 64 off and 211 on (if the four knight flags are on without 211, 211 is set by this test).

#### E5.1 Riding

The volume that starts a ride moves with the platform (moving trigger 9). First contact:

| State | What happens |
| --- | --- |
| Not ready, 208 off | line 70 (somebody is needed at the lever) |
| Not ready, 208 on | by the number of flags off among 209, 210, 623: one line 66, two line 67, three line 68 |
| Ready | the ride |

| Tick | The ride up |
| --- | --- |
| 0 | the hero is blocked and starts to walk to record 43 (-703.7, 6.8, -824.6); nobody waits for the walk |
| 120 | he is put exactly there, on the platform; the platform (object 9) starts up: 62.4 up in 201 ticks; the lever (object 17) turns in a loop, the operator plays clip 64, sound 8 loops |
| 321 | the platform stops at the top; lever and sound stop; the hero is free |
| later | the routine ends only when he has left the platform's volume. Only then does a new contact start a ride |

Down is the same with record 44 (-703.7, 69.2, -824.6). The lever loops the other way round and there is no sound 8; the operator is asked for his clip too, but he is only there if the hero is in zone 3.

The script does not carry the hero. The platform has its own ground, and the hero must be carried by it while he is held (SPEC-0018, "The platform pointer").

The zone box of trigger 3 ends at y 25.9. On the way up the hero leaves it, so the operator disappears during the ride. That is right.

#### E5.2 Calling the platform

Two plain spheres: trigger 8 at the bottom, centre (-704.6, 4.4, -825.2), radius 24.1, and trigger 9 at the top, centre (-726.9, 68.2, -821.9), radius 32.5. While the hero touches one, on every tick: if the lift is ready, the platform is at rest and stands at the **other** end, it is moved here. No press, no line.

After every load the lift is down. A hero who loads at the upper save point and goes back to the lift calls it by walking into the upper sphere.

Once 64 is on the lift is dead for the rest of the game.

#### E5.3 The top

- **Trigger 16**, sphere (-702.1, 68.2, -824.9), radius 11.1. The lift's end lies inside. First contact with 212 off: the routine waits until the hero has left the sphere and **then** turns 212 on. The platform's arrival counts as the contact.
- **The climb** from there to the summit is about 1,170 units on foot, with some low edges to jump (way points: SPEC-0058, goal 96). Throwers 10, 9, 11 and 8 and Basher 21 live near it. The upper save point is not far from the way.
- **Trigger 15**, slab, centre (-641.5, 131.7, -576.3), 67.3 wide, 7.0 thick, 31.4 tall, normal (0.423, 0, 0.906). First contact by the hero with 212 on and 214 off: movie 11 is asked for, and in the same tick the load of pack 985; then the routine waits 3 s, in which the world is replaced. With 212 off nothing happens.
- **Trigger 14**, slab at (-596.0, 133.9, -511.7), would switch off objects 3 to 5 and show movie 13. In Act 1 it can never do so: it needs 214 on and 216 off, and that lasts only until the first Update of the pack.

### E6. Pack 985: Gnarfas

The fight itself, his numbers and his phases: SPEC-0020 ("Arena build guide", "Arena flow", "Phase hub"). This is the frame around it in Act 1.

**Start.** The world's own characters are filtered: only Illusen (5), Gnarfas (7) and the Werelupe King (8) are taken up. Arrival: hero at record 9 (-637.0, 122.7, -567.2), camera 3 **behind him** (half a turn, not the usual side), 212 on. With 214 off: the three level words are cleared, both walls are up (north-east and south-west), Tor gets full health and full second meter.

**The script's thread**, each tick, in this order:

1. Word 0 on and word 1 off → change of phase.
2. Word 2 on, not yet handled → victory.
3. 214 on → the end.
4. Otherwise, one tick after the arrival: Gnarfas is put at record 11 (-617.4, 123.3, -558.8) and the King is held still. On every tick Gnarfas is given walk mesh 1.

There is no scene before the fight. The hero is free and Gnarfas comes at once.

**Change of phase.** Word 0 comes on when Tor is below half of his health or has been struck three times. It may never come; the fight can be won without it.

| Tick | What happens |
| --- | --- |
| 0 | movie 12 asked for; hero at record 10 (-625.7, 122.7, -548.2); Gnarfas at record 12 (-647.1, 122.8, -526.5); normal camera, 3 behind the hero; 213 and word 1 on; at the end of the tick the movie plays |
| 1 | first tick after the movie: Gnarfas sees both words, goes to phase 2 and Tor is healed. He is free to attack |
| 30 | line 14 (Water Mote). While the box is open neither can hurt the other |

**Victory.** His death clip ends (41 ticks), then he sends word 2 on every tick.

| Tick | What happens |
| --- | --- |
| 0 | effects 7 to 12 stop; Gnarfas and the King are taken away; **214 on**; north-east wall off |
| 1 | movie 13 asked for, screen black at once; the movie plays at the end of the tick |
| 2 | hero at record 26 (-621.3, 122.7, -542.7), heading 39; the first Illusen is taken away, the second (entity 6, same place (-582.6, 121.5, -493.1)) appears and loops clip 3; normal camera, 10 behind the hero; black fade-in over 1.0 s; the hero is free |

**The end.** Nothing else happens until the hero walks on. Trigger 4 is a slab with centre (-596.0, 133.9, -511.7), 67.3 wide, 7.0 thick, about 36 ahead of him. On contact: 64 on, the world after the movie is set to 956, movie 14 plays. This trigger asks neither who touches it nor for the first tick; before the victory the closed wall keeps the hero 5.8 away from it.

**Death.** Game over. Continue brings back the last save, which is always from before the slab of trigger 15, with 214 off: movie 11 and the whole fight come again.

### E7. Darkness falls (956, step 1.61)

956 is loaded fresh by movie 14, with 64 and 214 on and 216 off. The start routine therefore makes one slot, no zones that do anything (214 is on), effects 9 to 51 off, and its thread already loads set 8. On the first Update of the pack this scene runs. All its fades are dark purple (62, 3, 73), not black. Every fade-out is waited for, no fade-in is.

| Tick | What happens |
| --- | --- |
| 0 | flags 216, 10, 18, 30, 47, 64 on, in this order; movie 14 only if it has not played yet (it has); 217 on; set 8 is loaded again by a thread |
| 1 | screen purple at once; letterbox on; fade-in over 1.8 s; camera 30, 115 ticks, waited |
| about 118 | weapon away; hero at record 2 (-592.2, 1.0, -505.1), held, height as stored; clip 137 (getting up, 81 ticks long) |
| +20 | the camera shakes, strength 0.6, for 0.5 s |
| +50 | clip 158 takes over before the first has ended; waited, about 237 ticks |
| about 405 | 30 ticks pause |
| about 435 | camera 31 starts and is not waited for; line 63 opens in the same tick |
| A | the player closes the box; fade-out 0.5 s |
| A + 31 | fade-in 0.5 s; camera 32 at speed 0.6, 291 ticks, waited |
| A + 322 | fade-out 0.5 s |
| A + 353 | Archer 28 is made visible; fade-in 0.5 s; he walks to record 46 (-610.6, 7.2, -516.7) with movement type 7, stops 1.5 before it, held; camera 33, 235 ticks, waited |
| A + 588 | 30 ticks pause |
| A + 618 | camera 34 (still); weapon out; wait 1.2 s |
| A + 690 | line 72 (he is of Fire, use a Fire Mote on the shield) |
| B | the player closes the box; fade-out 0.5 s |
| B + 31 | Archer 28 becomes hostile; letterbox goes over 1.0 s; normal camera, **the hero is free**; fade-in 0.5 s |

The Archer can shoot from the tick the hero is free, while the picture is still coming up.

**Set 8:** three Minion Archers, 40 health, each with a Fire Mote to drop: 27 at (-666.5, 2.6, -781.9), wander 50; 28 at (-565.8, 6.4, -523.2), wander 0, which means anywhere on his walk mesh; 29 at (-283.3, 40.7, -780.9), wander 50. Nothing depends on their deaths. Only 28 is made visible by the script; the other two stay unseen until they notice the hero.

**What stays of the day.** The Werelupes, knights and operator are gone. The cages stand open. The lift is dead, so the summit is out of reach. The shop says line 71.

### E8. The way back through the dark

What decides the character set is a flag **read at the start of a pack**. 1230 and 1023 are loaded fresh on this walk, so they come up dark.

#### E8.1 706
Set 2 is chosen (one ambient creature, no enemy). If the road is still in memory from the day, set 1 stays; it holds the same creature at the same place, so no difference is seen. The shop is shut (line 1), because the door asks for the flags at the press.

#### E8.2 1230
Set 2, because 18 is on. Grunts have 50 health, Archers 40. "Comes out" is a hidden start with the given distance.

| Entity | Kind | Home | Start | Alarm group |
| --- | --- | --- | --- | --- |
| 28 | Archer | (384.5, 48.1, -401.8) | comes out at 15 | 1 |
| 29 | Archer | (483.3, 52.2, -388.3) | comes out at 15 | 1 |
| 30 | Grunt | (336.8, 32.6, -348.9) | comes out at 15 | 1 |
| 31 | Grunt | (298.2, 34.2, -279.5) | stands sentry | 2 |
| 32 | Grunt | (206.2, 31.7, -143.1) | comes out at 10 | 2 |
| 33 | Archer | (242.4, 41.5, -61.7) | comes out at 10 | 2 |
| 34 | Grunt | (169.8, 36.3, 39.7) | wander 40 | 3 |
| 35 | Archer | (241.2, 47.4, 143.3) | comes out at 20 | 3 |
| 36 | Grunt | (191.9, 55.8, 122.6) | comes out at 20 | 3 |
| 37 | Grunt | (317.3, 61.5, 251.4) | comes out at 20 | 4 |
| 38 | Grunt | (524.8, 61.3, 258.9) | wander 32 | 4 |
| 39 | Grunt | (511.1, 45.2, -139.8) | wander 40, **no flying mesh** | - |
| 40 | Grunt | (33.3, 39.7, -209.5) | comes out at 25 | - |
| 41 | Grunt | (516.8, 51.5, 191.6) | wander 32 | - |
| 42 | Archer | (365.7, 31.9, 44.1) | wander 32 | - |
| 43 to 45 | Dumb Skeletons | the ledge near (630, 22, 42) | come out at 5, no mesh | 5 |

- Grunt 32 waits only 22 from the save point.
- **The wall to the valley (714).** With 64 on and 248 off, object 0 (an invisible wall) is switched on at the start, and trigger 5, a sphere at (558.4, 61.4, 273.1), radius 26, on first contact blocks the hero, shows line 21 (finish the quest first), waits for it, and gives him back. Update switches object 0 off as soon as 64 is off or 248 is on.
- The way back to 696 crosses at about (-130, 53.6, 12) or (-82, 53.4, 60).

#### E8.3 696
No character set is ever loaded here in this act: the spiders on the disc for this pack are used by nobody. No enemy. The sky and the music are dark (E8.5). The north part of this pack, where the hero comes in, does not join its west part.

#### E8.4 1023, the occupied village
**Three invisible walls.** With 64 on and 248 off they are switched on at the start of the pack. They have no picture. Update switches them off when 64 is off or 248 on. Each has a slab before it: first contact blocks the hero, shows line 22 (finish the quest first), waits for it, returns him to standing and frees him.

| Side | Wall (object) | Lies at | Slab (trigger), centre and size |
| --- | --- | --- | --- |
| West | 1 | x -230 to -218, z 578 to 640 | 0: (-222.3, 33.1, 609.1), 32 by 10, 20 tall |
| South | 2 | x 109 to 168, z 929 to 948 | 1: sphere (149.7, 37.8, 932.2), radius 25 |
| East | 3 | x 472 to 483, z 561 to 596 | 2: (471.9, 36.4, 573.8), 36 by 20, 20 tall |

**Only the north way is open**, about (-22, 27.3, 349), and that is where the hero comes in from 1230.

**Set 6**, because 10 is on and 11 off: 22 Minion Archers (40 health) and 4 Dark Knights (150 health). All but four wander in a small area (value 15 to 30). The four wait hidden: 46 and 52 come out at 30, 47 at 15, 49 at 1. All have a mesh. Nothing depends on their deaths. The village is not empty of its own people: three of its people boxes still work and bring one or two villagers each. Who and where: part F, F3.1.

| Part of the village | Archers | Dark Knights | Alarm group |
| --- | --- | --- | --- |
| North entrance | 54 (22, 396), 55 (75, 406), 56 (91, 375) | - | 1 |
| North-east | 51 (234, 379), 52 (253, 425) | 53 (210, 409) | 2 |
| East | 48 (365, 611), 49 (367, 509) | 50 (355, 565), on a height of 55 | 9 |
| South-east | 45 (368, 698), 46 (344, 739), 47 (351, 754) | - | 10 |
| South | 42 (362, 829), 43 (268, 877) | 44 (280, 806) | 8 |
| South-west | 39 (40, 791), 41 (80, 851) | 40 (147, 812) | 7 |
| West of the square | 36 (-68, 750), 37 (-22, 726), 38 (-32, 769) | - | 5 |
| West | 31 (-114, 583), 32 (-80, 610), 33 (-110, 637) | - | 4 |
| Beside the save point | 34 (-27, 581), 35 (-26, 631) | - | 3 for 34; 2 for 35 |

Numbers in brackets are x and z. Archer 35 shares group 2 with the three in the north-east, 230 units away; that is how the disc has it. Archers 34 and 35 stand 29 and 21 from the save point, on either side of it.

**The castle door** (door 0, upright plane centre (65.5, 32.4, 609.5), 22.7 wide). With 150 on and 11 off: "Enter", Square loads 1098. Line 23 (locked) comes only without those flags. The big gate picture (object 5) stands in its shut pose in this state, although the door works. The tavern and the recruitment house say line 3. The game wheel and its master are not there.

#### E8.5 Sky and music
The dark sky is a zone of each pack with a condition. In 956 it is on while 64 is on and 283 is off. In 1230, 696 and 1023 it is on while 10 is on and 322 is off. 706 has one zone of each kind. The sky of 956 is therefore already dark when the pack comes up for the scene of E7 (64 came on in 985); 10 comes on in the first tick of that scene, so every later pack is dark too. The music changes to its second piece only with 216 on as well, so from that same tick (SPEC-0009).

### E9. Pack 1098 at night (step 1.63)

**Start with 30 on and 31 off.** The throne doors (objects 10 and 11 with the wall 14) are shut and stay shut. The hall's own zones do nothing. A thread loads set 9 (the Darkest Faerie and King Skarl behind the shut doors, and four Warriors kept for a summoner that never calls) and then set 0. Arrival from the village: record 0 (0.0, -127.4, -98.9), heading 0.

**Set 0, six Dark Knights**, 150 health, wander 90, no drop. They are hostile, can be seen, and need no waking:

| Entity | Home | Floor |
| --- | --- | --- |
| 0 | (-61.5, -107.9, 8.9) | upper |
| 1 | (39.9, -107.9, -54.7) | upper |
| 2 | (-43.9, -107.9, -72.0) | upper |
| 3 | (-76.3, -128.3, -36.9) | lower |
| 4 | (2.3, -128.1, 45.5) | lower |
| 5 | (17.2, -128.1, -93.7), only 18 from the arrival | lower |

**None has to be killed.** No door and no flag asks for it.

| Thing | Behaviour now |
| --- | --- |
| Town door 6, beside the arrival | shut, line 16. The hero cannot go back to the village |
| Doors 2, 3 | shut, line 17 |
| Doors 4, 7 | shut, line 16 |
| Doors 0, 1, 5 | open, into packs 1159, 1156 and 1163 (SPEC-0045). All three show "Enter" and need Square. They lead back here only: the second door of 1163 stays shut (its line 13). After all three the killed knights stay dead: 1159 and 1156 leave the hall in memory, and the change of world to 1163 stores the kill marks. After 1163 the living ones stand at home again with full health. **Each side room holds one Minion Grunt while 30 is on** (50 health): in 1156 near (49.3, -93.4), wandering in a square of side 50; in 1159 at (-70.9, -98.3), idle and without a mesh. Part F, F2 |
| Bed, trigger 0, box centre (105.7, -127.4, 105.4) | Square: black fade 1.5 s, Tor at full health, record 12, 1 s, fade-in 1.5 s. As often as wanted |
| Lever 19, (-102.8, -107.9, 30.3), upper floor | works, and opens the panel (object 3) on the west gallery. Not needed: there is floor on both sides of the panel |

**The way:** either stair flight in the middle of the hall to the upper floor, then along the gallery to the +z end (way points: SPEC-0058, goal 102).

**Trigger 6**, slab, centre (-0.1, -98.5, 57.9), 67.0 wide, 7.0 thick, 18.5 tall, on the upper floor over the throne doors. First contact with 216 on and 218 off, all in one tick: 218 on; movie 15 asked for; the hero put at record 11 (0.0, -128.1, 56.9); load of 1174 asked for. The movie plays at the end of this tick.

**Death here.** The pack has its own routine for a dying hero at this stage: it asks for a new load of 1098 at once. It runs beside the ordinary death and heals nobody, so the player sees the castle come up again and then the game-over page (times: SPEC-0055, section 10A).

### E10. Pack 1174: the escape (steps 1.64 to 1.66)

The full inventory with object numbers is SPEC-0044, section 1174. This section tells the run in order.

#### E10.1 The idea
Tor cannot hurt anybody here and has no shot. The place opens only where **a ball of a Faerie Sister** strikes. Four obstacles must fall that way, in this order:

| Obstacle | Falls by | Aimed at on purpose? |
| --- | --- | --- |
| Barrier between sections 0 and 1 (trigger 5) | 2 counted balls | yes, from the start |
| Pillar 43, right of the hall | 1 ball | **no**, not while it is needed |
| Pillar 46 in section 2 | 1 ball | yes, while the sphere of trigger 16 is the current one |
| Pillar 53 in section 3 | 1 ball | **no** |

For 43 and 53 the player has to stand so that the pillar is between him and a Sister.

#### E10.2 Start
Level word 18 on (the Darkest Faerie uses her standing behaviour), 218 on, level word 0 on (the Sisters use their escape behaviour), end trigger ready, effects 9 to 14 off. Four threads run in this order each tick: scenes, objects, aim spheres, loading. The last loads set 0 **without** the keep word and then activates its four characters itself: a set loaded so brings nobody by itself.

| Character | Home |
| --- | --- |
| Malice (1) | (6.4, -125.2, 91.0) |
| Spite (2) | (0.0, -125.3, 84.8) |
| Vanity (3) | (-4.4, -125.3, 91.0) |
| Darkest Faerie (4) | (0.0, -126.3, 97.2) |

All look along -z. **King Skarl** is there too, as a character of the pack itself and not of set 0: at (-6.8, -126.4, 98.0), heading 178, 6.8 west of the Darkest Faerie. He stands still, is not hostile, and no scene or trigger uses him (Medium-High).

The set needs both level words **before** the characters take their first step, because the choice is made once.

**Arrival:** every pillar stands, the barrier is whole, all fires are out, the hero stands at record 0 (-17.2, -127.4, 62.9), heading 36. Then, in the scene thread: black at once; wait until nothing loads; Tor gets full health and second meter; weapon out; fade-in 0.5 s, waited; normal camera and the hero is free.

#### E10.3 What hurts
- **Balls:** 25 damage, 0.5 per tick, at most 240 ticks. From throw to throw a Sister needs 284 to 464 ticks (4.7 to 7.7 s, 6.2 s on average): the throw clip of 104 ticks, in which the ball leaves on tick 56, then a pause of twice a random 90 to 180 ticks. The first pause after the arrival is only 90 to 180 ticks (for Malice 150 to 300 on the first escape since the game was switched on). A Sister does not start a throw while her last ball still flies, and her pause does not run down while a scene makes her wait. Three Sisters together throw about one ball every 2 s.
- **Aim:** 2.0 above Tor's feet at the moment the ball leaves. 40 of 101 throws go at the current spot instead, where the current sphere has one. While Tor hangs from an edge, pulls himself up or climbs, a ball meant for him is off by a random amount, up to 8 up or down and up to 8 to the side. While he is within 5 of a Sister she runs away and does not throw (SPEC-0011, "Alternate-loop energy ball").
- **Where the Sisters are:** each goes to a random triangle centre of the walk mesh of the current section that is more than 10 from Tor, at 10 per second (20 when she flees), stays there 4 to 6 s and picks the next.
- **Fires:** 3 damage, at most once every 1.5 s for all fires together; none in the first 1.5 s after the fires of section 1 are lit. At z -3.9, x -25, z -102, z 17.6 and x -35 (this one up on the gallery) there is also a solid line that stands for the whole visit, burning or not. The doorway fire at z 52.5 and the one at z -21 have a solid wall only while they burn.
- **The Darkest Faerie:** throws Tor back when he comes within 10, at most every 3 s. No damage.
- **Pillars** do not hurt.
- A Sister cannot be hurt. The first blow that reaches one costs the scene thread one tick and nothing else.

#### E10.4 The aim spheres
Triggers 6 to 21, four per section. The one last touched **that belongs to the current section** becomes the current one, at most one change every 3.0 s; the first is immediate. It gives the Sisters the part of the floor they move on (by section) and, for some, a spot:

| Current sphere | Spot |
| --- | --- |
| 6 to 9 (section 0) | the barrier, record 1 (0.4, -119.0, 51.3) |
| 12, centre (23.6, -128.1, -0.1), radius 22 | pillar 42 |
| 13, centre (-23.0, -92.6, -1.0), radius 22 | pillar 43. It lies high over the floor, so it can only be touched when 43 is already down |
| 16, centre (0.8, -128.1, -36.6), radius 25 | pillar 46 |
| all others | none |

The hero starts inside sphere 6, so the Sisters aim at the barrier from the first throw.

#### E10.5 Section 0: the barrier
Trigger 5 is a box over the doorway: x -11.4 to 11.5, y -130.7 to -102.5, z 51.1 to 55.2. A ball counts only while the barrier is at rest. Hit 1: it wobbles 44 ticks; a ball in this time is wasted. Hit 2: it bursts and the way is free **at once**; the pieces lie 1.5 s, fade for 1.0 s and vanish. If the hero has not entered section 1 by then, line 0 (running is the only choice) is shown.

With three Sisters throwing, the barrier bursts after about 14 s on average, half of the time within 12 s, and in one run of ten only after 24 s (worked out from the throw rules above; Medium). The player has to stay alive that long and must keep moving: a hero who stands still is hit about every 3 to 4 s.

#### E10.6 Section 1: over the pillar
**Trigger 2**, upright plane at z 49.6, x -39.3 to 39.3. The next step of the scene thread lights three fires: at the doorway behind him (z 52.5, with a solid wall), across the hall at z -3.9, and at (-35, 26); the last one has no damage box. No scene; the hero is not held.

The hall is closed at z -3 by a solid block up to y -108.4. The only way on is over the block:

1. Pillar 43 stands at (8.9, 17.5). It falls when a ball enters its box (5.0 square; 35 tall in sections 0 and 1, 20 tall in sections 2 and 3).
   Nobody aims at it, so Tor has to stand close behind it, seen from most of the hall. Pressed against its north, south or east face he waits about 3 to 5 s on average, one time in ten more than 5 to 11 s; on the west face, near pillar 42, about 9 to 12 s; standing in the doorway about 20 s (Medium). A ball that meets another pillar first fells that one and is used up.
2. Tick 0: camera 6 shows it. **The camera holds the hero and the Sisters wait** until the normal camera comes back. Tick 104: pillar 42 falls too. Tick 156: the first piece of rail on the balcony goes. Tick 191: 43 lies. Tick 192: normal camera, the hero is free. Tick 193: the second piece of rail is gone.
3. Jump at the stump of 43 (5.1 high), pull up, walk west up the lying column, get over to the raised gallery on the west side, go along it toward -z past the block, and drop down.

Pillar 42 alone opens nothing.

#### E10.7 Section 2
**Trigger 3**, upright plane at z -23.8, x -13.6 to 13.4. Contact by the hero.

| Tick | Scene |
| --- | --- |
| 0 | the Sisters are told to wait; the two gates of section 3 are asked to open; black at once; the three old fires go out; letterbox; hero at record 3 (0.0, -125.8, -51.7); camera 7; fade-in 0.5 s, not waited; he runs to record 4 (0.0, -126.4, -86.8), 35 units, waited |
| R, about 110 | arrival (35 units at his run speed of 0.32 per tick; Medium-High): fire at z -102 on; he is held, clip 32; 2.0 s |
| R + 120 | Sisters 1, 2, 3 at records 41 (3.3, -49.3), 42 (0.0, -56.8), 43 (-4.4, -49.3); fires at z -21 (with a solid wall) and at x -25 on; camera 8; clip 7 for Sister 1 |
| R + 132 | clip 4 for Sister 3 |
| R + 150 | clip 5 for Sister 2 |
| R + 270 | letterbox off over 0.5 s; hero at record 4; normal camera, **the hero is free**; the Sisters are free |

Then pillar 46 at (-8.8, -70.0) must fall. Touch sphere 16 (walk from record 4 toward +z, to about z -62; the touch begins at z -62.8 in the middle of the floor and at z -61 beside the pillar), so that the Sisters aim at it. It lies 1.5 s after a ball strikes it; there is no camera. Jump and pull up on the stump, walk up toward -x, jump over the low wall at x -25.1 and drop down. There is no way on the floor.

#### E10.8 Section 3
**Trigger 4**, upright plane at x -59.7, z -73.2 to -50.8. Contact by the hero.

| Tick | Scene |
| --- | --- |
| 0 | letterbox 0.2 s; the Sisters wait; camera 10 |
| 18 | hero held, at record 5 (-70.5, -124.6, -58.7), starts to run to record 2 (-75.8, -126.9, -39.4), not waited; effects 9 to 14 |
| 48 | Sisters at records 53 (-47.8, -1.4), 54 (-74.9, 6.7), 55 (-87.7, 1.7) |
| 108 | fire at z 17.6 (x -46) on; the two gates behind him start to close; all other fires out; he is sent to record 2 again; clip 32, waited, about 37 ticks |
| about 145 | he loops clip 5; all Sisters play clip 4; 0.5 s, then 4.5 s |
| about 445 | normal camera; letterbox off; the Sisters are free; **the hero is free** |

The gates are shut 176 and 236 ticks after they were asked to close.

An invisible box (x -96.7 to -87.3, z 17.8 to 19.0) fills the gap to the west strip. It goes in the tick after pillar 53 at (-93.0, 0.0) is struck. Nobody aims at it. Stand on the far side of it, seen from the Sisters: pressed against its north or west face Tor waits about 4 s on average, a few steps behind it about 6 s, on the south face about 15 s, in the middle of the hall about 50 s (Medium). Then run north along the strip.

#### E10.9 The end
**Trigger 1**, upright plane at z 68.9, x -52.7 to -35.4, y -129.7 to -107.9. It tests no flag, no section and not who touches it. It cannot be reached from section 0, because a wall lies between.

| Tick | What happens |
| --- | --- |
| 0 | black fade-out 0.3 s, waited |
| 19 | in one tick: 219 and 220 on; movie 16 asked for; the start of Act 2 is applied (both heroes set up and healed, Roberta selected); movie 89 asked for; 221 on; the next world is 1300; movie 18 asked for |
| end of 19 | the three movies play one after the other; then 1300 is loaded |

From here on: SPEC-0067.

#### E10.10 Death and Continue
There is no save, no restart point and no own death routine. Every death is game over. Continue loads the last save, normally from the castle, with 218 **off**. The hero goes up to the slab again, movie 15 plays again, and every pillar stands again.

### E11. What a load brings back

| Saved at | State after the load | Can the player go on? |
| --- | --- | --- |
| 956 bottom, some knights free | the flags of the freed stay. **All four cages are shown shut and locked again. The guards killed before the save stay dead**, the others live. The freed knights do not come back; at the cage of each the lock line comes again at the first step into the trigger, the lock can be broken again, and nothing more. A cage whose guard was dead but whose knight was not yet free: the lock line comes again, then break the lock and press Square as before | yes: only the missing ones count |
| 956, all four free | doors open. The locks may still hang there, because the call that breaks them works on the world that is current during the load. No cage trigger | yes |
| 956 top, before the fight | lift down, 212 on | yes: the slab works; the lift can be called |
| 956, after the scene of E7 | set 8, no scene | yes |
| 706, 1230, 1023 | set by flags; the enemies killed before the save stay dead, the others stand at home | yes |
| 1098 | of the six knights the killed ones stay dead, the others stand at home; lever back | yes: 218 is off in every save made here, because it comes on in the tick that leaves the pack |

No save can hold 214 on with 216 off: 985 has no save point, and 956 turns 216 on in its first Update. No way to get stuck was found on this route.

### E12. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| A guard is missing until the hero is close, or comes back each time he enters the zone | Guards belong to set 7, which stays loaded. The zones bring the knights only |
| The cage says "guard alive" for ever after the guard's body is gone | Ask for the kill mark, not for a living body |
| The lock breaks before the guard is dead, or never | Unbreakable at the start; made breakable by the cage trigger, once, after the guard's death |
| Nothing happens when the guard dies while the hero stands at the cage | The cage trigger works on every tick of contact |
| A fifth knight is asked for, or 211 never comes | 211 needs 208, 209, 210 and 623. 623 is easy to miss |
| The operator is missing after Torak is free, or stands there for ever | Set 6 is loaded by the scene, emptied when the zone is left, loaded again on each entry while 64 is off |
| The second zone brings no knight | One slot; the second waits until the first is empty |
| The hero falls through the lift or stays below | He is held, but the platform's ground must still carry him |
| The lift starts again at once at the top | One contact, one ride. He has to leave the platform first |
| The summit slab does nothing | 212 comes on when he **leaves** the small sphere at the lift's top, not when he enters it |
| Gnarfas does not start, or a scene is missing | There is no scene. Movie 12 may never come, and that is right |
| After Gnarfas nothing happens | The player must walk on, 36 straight ahead, into the slab |
| The dark scene runs twice or never | It runs in Update, once, when 214 is on and 216 off. Movie 14 has already played in 985 and is not shown again |
| Black flashes in the dark scene | Its fades are purple |
| The plains or the village are still friendly | Sets are chosen at the start of the pack from 18 and 10. Load the packs fresh after the scene |
| Minions stand around visibly | They are unseen until they notice the hero. Only Archer 28 is shown by the script |
| The hero can leave the village by the west, south or east | Three walls without a picture, from 64 to 248 |
| The castle door says "locked" | It needs 150 on and 11 off, whatever the gate looks like |
| The game waits for six dead Dark Knights | Nobody asks for them |
| The Sisters use their boss behaviour, or stand still | Level word 0 before their first step; the set without the keep word must be activated by the script |
| The barrier never breaks | Only the Sisters' balls count, two of them, not during the wobble; and they must aim at it 40 times in 101 |
| The barrier falls to Tor's sword, or a pillar to a Fire Mote | No act of Tor's fires these boxes |
| The hero is stuck in the hall of section 1 or behind section 2 | The way leads over the fallen pillars. They need ground and edges that can be grabbed |
| The end can be reached at once | Pillar 53 removes the invisible box; the plane is 17.3 wide and lies behind the wall |

### E13. Test list

| # | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 63 and 205 on, 62 and 64 to 67 off | load 706 | 62 stays off; whole bridge; no Brendel; one harmless creature; no enemy |
| 2 | as 1 | walk over the slab at x 37 | 207 on |
| 3 | 956, new load, hero at the bridge from 706 | look at entity 23 | it belongs to a loaded set though no zone was entered |
| 4 | as 3 | enter zone 4, leave, enter | Ebard there, gone, there |
| 5 | guard 24 alive | strike lock 5 | it stays whole |
| 6 | guard 24 dead, hero never at the cage since | strike lock 5 | it stays whole |
| 7 | guard 24 dead | step to the cage | line 78, once; now one blow breaks the lock |
| 8 | lock broken | Square | hero at (-509.1, -684.2) on tick 61; line 77 on about tick 152; 209 on 31 ticks after the box is closed |
| 9 | 208, 209, 210 on, 623 off | step on the platform | line 66 |
| 10 | only 208 off | step on the platform | line 70 |
| 11 | 209, 210, 623 on | free Torak | 208 and 211 in the same tick; operator at the lift |
| 12 | 211 on | step on the platform | on tick 120 it starts; on tick 321 the hero is free, 62.4 higher |
| 13 | as 12, at the top | stand still | 212 off. Walk 13 away: 212 on |
| 14 | 212 off, hero placed on the summit | touch the slab | nothing |
| 15 | 212 on | touch the slab | movie 11; 985; hero at (-637.0, -567.2) with full health |
| 16 | 985, Tor never struck three times and over half | beat Gnarfas | 214 on, 213 off, no movie 12, movie 13 |
| 17 | 985 after movie 13 | wait a minute | nothing. Walk ahead: 64 on, movie 14 |
| 18 | 956 after 17 | watch | movie 14 not again; line 63; line 72; then free, Archer 28 hostile |
| 19 | save, load in 956 after 18 | - | no scene; three Archers; lift dead |
| 20 | 64 on, 1230 loaded | walk into the sphere at (558, 273) | line 21; cannot pass |
| 21 | 1023 dark | go to the west, south and east ends | line 22 each time; cannot pass |
| 22 | 1023 dark | Square at the castle door | 1098, at (0.0, -98.9) |
| 23 | 1098 dark | run up without a fight, into the slab | 218, movie 15, 1174 |
| 24 | 1098 dark | Square at the town door | line 16 |
| 25 | 1174, section 0, damage to Tor switched off for the test | stand still and wait | after two counted balls the barrier bursts, over many runs after about 14 s on average; about 2.5 s later line 0 |
| 26 | barrier hit once, second ball 20 ticks later | - | the second does not count |
| 27 | section 1, only pillar 42 down | try to pass z -3 | not possible |
| 28 | pillar 43 struck | - | 42 falls 104 ticks later; camera back on tick 192 |
| 29 | section 3, pillar 53 standing | run to the west strip | stopped at z 17.8 |
| 30 | end rectangle | touch | 219, 220 on 19 ticks later; movies 16, 89, 18; pack 1300 with Roberta |
| 31 | die in 1174 after a save in 1098 | Continue | 1098 at the saved place, 218 off |
| 32 | save in 956 with 209 on | load, enter zone 4 | no Ebard; his cage shut; guard 24 not there. Step to the cage: line 78, once. One blow breaks the lock; then no prompt |
| 33 | 1098 dark, knights 4 and 5 killed | go into 1163 and back; then save and load | both times 4 and 5 are not there, the other four are |

### E14. Open points

- The waiting times for the barrier and for pillars 43 and 53 (E10.5, E10.6, E10.8) are worked out from the throw, aim and walk rules, with Tor standing still and no wreckage in the way of a ball. Medium. Nothing in the script limits them. Default if unresolved: build the rules, not the times.
- The run of about 110 ticks in the scene of section 2 is distance over speed; the first and last steps may add a few ticks. Default if unresolved: wait for the end of the run.
- The exact tick of each step may differ by 1 where a fade is waited for (part I of SPEC-0069, section I5). Medium-High.
- The locks that still hang on open cages after a load with 211 on are a small fault of the original. Default if unresolved: break them; nothing depends on it.

## Part F: enemies, people, shops, things, music and light of Act 1

### F0. Scope and how to read this

This part is the furniture list of Act 1 in all its packs, by story state: every enemy with place and start (F2), which set the script loads when (F3), waking and noticing (F4), enemies without a walk mesh and alarm groups (F5), people and what they say (F6), shops (F7), chests, digs and loose things (F8), journal (F9), music and placed sounds (F10), tint (F11), captions and movies (F12), tick table (F13), mistakes to expect (F14), tests (F15), open points (F16).

It does not repeat:

- step by step play, scenes, doors, fights and puzzles of single places: the other parts of this spec; the step table: SPEC-0068; way points: SPEC-0058;
- how enemies wake, notice, fight, die and come back in general: SPEC-0069, part H, sections H1 and H3 to H6; the kinds: SPEC-0064 and SPEC-0065; the bosses: their own specs;
- order of a tick, start of a level, triggers, waits: SPEC-0069, part I.

**Conventions.** 60 ticks are one second. Places are (x, z) or (x, y, z). Yaw and facing are in degrees: 0 looks along +z, 90 along +x. "Set n" is character region pack + 1 + n; "pack" means the characters come with the pack itself. "Line n" is entry n of the pack's own message list. "A, B, C in turn" is one line per talk, then A again. "300 on" speaks of story flag 300. "Highest of 5 to 1" means: ask 5 first, then 4, and so on; the first that is on decides. Confidence is High from code and disc unless a line says otherwise; nothing here was watched in the running game.

**The hero is Tor alone in the whole act.** No partner stands beside him, and switching is refused.

**Packs.** On the route: 909, 951, 691, 1066, 696, 1023, 1131, 1148, 1150, 1133, 1184, 1217, 1098, 1056, 1163, 1152, 1173, 1171, 893, 851, 842, 822, 837, 800, 1230, 706, 956, 985, 1174. Beside it: 934, 947, 950, 955, 1176, 1172, 1143, 1136, 1140, 1156, 1159, 1083, 714, 1074, 1225, 859, 855 to 858, 984, 809, 816, 699 (west bank), 719, 1121, 1122.

**Packs without any enemy in Act 1:** 699, 719, 816, 1121, 951, 950, 955, 696, 851, 837, 706, 1173, 1163, 1152, all shops and houses, and the arena 1176 outside its bouts. The two side rooms of the castle, 1156 and 1159, are empty of enemies by day, but hold one Grunt each in the night of the escape (30 on). 1152 has a set of two Grunts for that night too, but its door is shut then (part D, D2), so it is never seen. Three of these are traps, because the disc holds enemies for 696 (12 Poison Spyders in two sets), 837 (four Ixi Spearmen in four sets) and 851 (a wild petpet in each of three sets), but **no script of these packs ever loads a set**. An empty place is right there.

### F1. What each story flag changes round about

| Flag comes on | Where it is set | People and enemies | Doors and things | Tint and music |
| --- | --- | --- | --- | --- |
| 1 | New Game, 909 | family and three loose Whinnies, five Flower Monsters | - | bright |
| 110 | last Whinny in the pen | Whinnies penned, three other Flower Monsters | - | - |
| 122 | package, 951 | family on the porch | - | - |
| 126 | first fight, 691 | Kell alone on the road | - | - |
| 127 | thief scene, 1023 | the thief instead of the guardsmen until 136 | shop doors of the village still answer line 5 | - |
| 136 | thief caught, 1023 | guardsmen back; Old Knight and Rory (set 16) until 137 | eight doors of the village open | - |
| 145 | second farm stage, 909 | Lucy missing; Mum and Dad outside | woods open from the plains | - |
| 82, 147 | first Juppie fight won, 1217 | woods get sets 9 to 13 and 15; side valley gets set 1 | - | - |
| 148 | signed letter, 951 | family back; Kell gone from 691 | - | - |
| 150 | recruiting officer, 1148 | - | castle door opens | - |
| 21 | first load of the castle | castle people | - | - |
| 22 to 29 | castle, by the squire's days | castle and courtyard sets change, F3 | - | - |
| 53 | trigger 1 of the village, 842 | none: the raiders are there from the load, with or without it | - | - |
| 54 | last of the seven raiders | villagers, set 1, at once | village shops open, the fires go out in the same moment | - |
| 55 | Ixi Chieftain beaten, 800 | Raiders leave the camp; steppes get their second sets | village shops shut (line 195) | - |
| 56 | reward scene, 842 | villagers, set 3; petpet in the camp | village shops open | - |
| 62 | first load of 706 | - | - | - |
| 63 | castle, 1098 | Brendel leaves the bridge of 706 | - | - |
| 208 to 211, 623 | glade, 956 | trainer and three knights freed | lift works from 211 | - |
| **64, 10, 18, 30, 47, 216** | one tick of the glade after Gnarfas (64 already in 985) | **every village, road, castle and ridge set turns hostile**, F3 | castle people gone; ridge, glade and plains close; side ways walled off | dark tint and dark tunes in the keys of F10 and F11 |
| 217 | same scene | - | - | - |
| 218 | castle at night | escape begins | - | - |
| 220 | end of the escape | Act 2 begins with Roberta | - | - |

A flag changes the people only when the pack is loaded, not in the tick of the flag, except where F3 says "at once". Tint and music follow the flag at once. The tables of F3 use the highest flag that is on, so a set-up that asks only "is 54 on?" goes wrong as soon as 55 comes.

**Flag 52 is never set in play.** Two sets wait for it: set 1 of 1230 and set 2 of 1083. They never appear and are left out below.

### F2. Every enemy placement of Act 1

460 enemies in 23 packs. Only the sets that Act 1 can load are listed (F3 says when). These are the places on the disc, not the number in play: of every loaded set, and of the pack's own characters, **at most six are in play at once**, the nearest ones within 280 of the hero (SPEC-0069, part H, H1, rule 2). A bigger set fills up again from its list as enemies fall.

Columns: entity id for script calls; kind and row of the monster table; hit points; home; facing; start; alarm group; drop ordinal (SPEC-0021, Drop placements); Mesh: does a walk mesh **of the enemy's own kind** (ground or flying) lie over its home. "None, d off" gives the distance to the nearest one.

Starts:

- **hide w**: hidden or still at home, comes out when the hero is nearer than w times the gait factor;
- **wander R**: random points in a square of side R; **patrol n**: path n of the pack; **sentry**: stands and looks; **idle**: stands for ever;
- **follows entity n**: goes after that character of its own set and stays near it (SPEC-0038, Behavior 40);
- **reserved**: waits in store without a place of its own, and is never brought by nearness. A summoning enemy calls it, or an object that is broken: 947 and 1074 have such objects, listed below their tables.

**What the drop ordinals give.** An enemy pays once, at its death; a skeleton that rises again pays at each death. Who has no ordinal, or an ordinal that is not in the second table, leaves nothing. Odds in 100 (rolls: SPEC-0021, Drop and money flow):

| Sign | Odds |
| --- | --- |
| G0 | 50: 25 to 75 NP. 20: one food or small Negg (Chokato, Starberry, Speckled Negg, Peachpa, Ergyfruit, Striped Negg). 30: one Bubble, Leaf, Fog, Fire, Smoke or Light Mote |
| G1 | 40: 300 to 800 NP. 25: one Water, Rock, Wind, Lava, Shadow or Sun Mote. 20: a Silver Negg. 15: a Nova Mote (3 in 4) or a Supernova Mote |
| G2 | 40: 10 to 40 NP. 20: one food, mostly a Red or Purple Juppie. 10: a Mote as in G0. 30: nothing |
| G5 | 50: 1 to 5 NP. 50: nothing |
| G6 | 25: 1 to 5 NP. 50: a Red or a Purple Juppie. 25: nothing |
| G0 + 25 | the money of G0 in 50 of 100; else 25 NP, and never an item |
| an amount or an item | always |

Entity numbers; those of the pack itself stand without a set. High (disc and code; not played).

| Pack | What they leave |
| --- | --- |
| 691 | Sets 0 and 3: 0, 1, 2, 10 Red Juppie |
| 1066 | Set 1: 2 to 6 G2 |
| 1184 | G2: 0, 1, 2, 4, 5, 6, 15, 16, 17, 27 to 32, 38, 39, 40, 42, 45, 47, 48, 49, 76 to 86, 88, 89, 91, 94, 96, 97, 98. G0: 3, 7, 8, 18, 26, 33, 34, 35, 37, 41, 43, 44, 46, 50, 51, 57, 64, 87, 90, 92, 93, 95, 99, 100, 106, 113, 119, 120, 127, 128. **Growth Pod**: 19 (set 2), 58 (set 6), 70 (set 8), 107 (set 14), 121 (set 16) |
| 1225 | Sets 0 and 1: 0 to 5 G2 |
| 1171 | 3 50 NP; 7 G0; 1, 2, 10, 11, 12, 15 G2; 4, 5, 8 G5; 0, 9, 13, 14, 17 G6 |
| 893 | Sets 1, 2 and 3: every one with an ordinal a **Drackonack Fang**. Set 9: 60 to 64 **Venom Vial** |
| 800 | Set 0: 0 Red Juppie; 1, 2 G0. Set 6: 10, 11 Red Juppie |
| 822 | Set 0: 0, 1 G0 + 25; 2 G2 + 5; 4 G2 + 10; 3, 6 G2. Sets 1 and 2: 10, 13 G0 + 20; 11, 14 G0 + 25. Set 4: 27 G2; 28, 29 G2 + 3. Set 8: 37 G0; 46 G2 + 10; 39, 40, 41, 43, 44, 45, 47 G2. Sets 9 and 10: 48, 49 G0 |
| 1230 | Set 0: 1 to 6 G2; 7 to 10 G0; 11, 12, 13 50 NP. Set 2: 28 Wind Mote; 33 Shadow Mote; 34 Rock Mote; 39 Water Mote; 29 to 32, 35 to 38, 40, 41, 42 G0; 43, 44, 45 50 NP |
| 956 | Set 7: 7 to 26 G0. Set 8: 27, 28, 29 Fire Mote |
| 1023 | Set 6: 40, 44, 50, 53 G1; 31, 32, 33, 37, 38, 42, 45, 46, 48, 51, 52, 54, 56 Fire Mote; 34, 35, 36, 39, 41, 43, 47, 49, 55 Smoke Mote |
| 1083 | Set 0: 0, 1, 2 10 NP. Set 1: 3 Red Juppie; 4, 5 G0; 8, 11 G5; 6 25 NP; 7 5 NP; 9 10 NP; 10 20 NP; 12 3 NP; 14 15 NP |
| 1074 | 5, 8, 18, 19 G0; 2, 3, 4, 6, 7, 9 to 17, 20, 21 G2. Set 1: 1 **Magic Skull** |
| 934 | Set 4: 6, 7, 8 Chokato. Set 6: 10, 11, 17 to 20 G2 |
| 947 | 0, 1 G2; 2 Bagguss; 3 Fog Mote |

#### Pack 909, Ellis Family Farm

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Flower Monster (149) | 16 | -1789.4, 57.3, 907.0 | 335 | hide 15 | 1 | - | yes |
| 0 | 1 | Flower Monster (149) | 16 | -1794.8, 61.8, 920.3 | 294 | hide 15 | 1 | - | yes |
| 0 | 2 | Flower Monster (149) | 16 | -1807.8, 57.3, 915.6 | 6 | hide 15 | 1 | - | yes |
| 0 | 3 | Flower Monster (149) | 16 | -1800.3, 57.3, 915.7 | 343 | hide 15 | 1 | - | yes |
| 0 | 4 | Flower Monster (149) | 16 | -1799.5, 57.3, 906.0 | 20 | hide 15 | 1 | - | yes |
| 1 | 8 | Flower Monster (149) | 16 | -1796.5, 49.4, 906.4 | 335 | sentry | - | - | yes |
| 1 | 9 | Flower Monster (149) | 16 | -1792.4, 49.4, 921.3 | 294 | sentry | - | - | yes |
| 1 | 10 | Flower Monster (149) | 16 | -1809.4, 49.4, 919.1 | 15 | sentry | - | - | **none**, 0.4 off |

#### Pack 691, Farm Road, first fight

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Darrick the Blade (153) | 80 | -1573.3, 49.3, 1114.5 | 229 | idle | 1 | 0 | yes |
| 0 | 1 | Sid the Vicious (151) | 60 | -1609.9, 49.3, 1106.6 | 132 | idle | - | 1 | yes |
| 0 | 2 | Drub (152) | 50 | -1564.6, 49.3, 1103.3 | 239 | idle | - | 2 | yes |
| 3 | 10 | Drub (152) | 50 | -1572.5, 49.3, 1105.6 | 263 | hide 10 | - | 0 | yes |

#### Pack 1066, Meridell Outskirts

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Crokabek (136) | 25 | -750.4, 55.8, 799.7 | 283 | patrol 0 | - | - | yes |
| 0 | 1 | Crokabek (136) | 25 | -802.5, 62.2, 833.1 | 201 | patrol 1 | - | - | yes |
| 1 | 2 | Grunt (183) | 50 | -643.9, 50.6, 430.6 | 8 | wander 200 | - | 0 | yes |
| 1 | 3 | Archer (194) | 40 | -625.9, 57.4, 635.2 | 8 | wander 50 | 1 | 1 | yes |
| 1 | 4 | Archer (192) | 40 | -576.5, 57.4, 707.6 | 161 | wander 50 | 1 | 2 | yes |
| 1 | 5 | Artillery (163) | 300 | -723.8, 78.6, 799.3 | 151 | sentry | 1 | 3 | yes |
| 1 | 6 | Archer (191) | 40 | -771.7, 57.4, 811.7 | 161 | wander 50 | 2 | 4 | yes |

#### Pack 1184, Shadowglen Woods

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Flower Monster (149) | 16 | -920.8, 91.3, -271.6 | 300 | hide 50 | - | 0 | yes |
| 0 | 1 | Flower Monster (149) | 16 | -1004.7, 86.8, -125.7 | 0 | hide 40 | - | 1 | yes |
| 0 | 2 | Flower Monster (149) | 16 | -1037.5, 85.9, -212.3 | 27 | hide 60 | - | 2 | **none**, 12.5 off |
| 0 | 3 | Plant Gunner (220) | 35 | -978.0, 84.0, -158.9 | 0 | patrol 0 | - | 3 | yes |
| 1 | 4 | Flower Monster (149) | 16 | -916.8, 48.6, 320.0 | 129 | hide 40 | 7 | 0 | yes |
| 1 | 5 | Flower Monster (149) | 16 | -1032.0, 63.9, 195.1 | 94 | hide 40 | - | 1 | yes |
| 1 | 6 | Flower Monster (149) | 16 | -1022.7, 67.7, 188.8 | 84 | hide 40 | - | 2 | yes |
| 1 | 7 | Poison Flower Monster (148) | 25 | -980.4, 54.4, 122.2 | 267 | hide 10 | - | 3 | yes |
| 1 | 8 | Spore Monster (221) | 35 | -922.5, 64.1, 218.1 | 47 | sentry | - | 4 | yes |
| 1 | 9 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 1 | 10 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 1 | 11 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 1 | 12 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 1 | 13 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 1 | 14 | Plant Gunner (220) | 35 | -891.5, 72.4, 298.4 | 174 | patrol 2 | - | - | yes |
| 2 | 15 | Flower Monster (149) | 16 | -916.8, 48.6, 320.0 | 129 | hide 40 | 7 | 0 | yes |
| 2 | 16 | Flower Monster (149) | 16 | -1032.0, 63.9, 195.1 | 94 | hide 40 | - | 1 | yes |
| 2 | 17 | Flower Monster (149) | 16 | -1022.7, 67.7, 188.8 | 84 | hide 40 | - | 2 | yes |
| 2 | 18 | Poison Flower Monster (148) | 25 | -980.4, 54.4, 122.2 | 267 | hide 10 | - | 3 | yes |
| 2 | 19 | Spore Monster (221) | 35 | -922.5, 64.1, 218.1 | 47 | sentry | - | 4 | yes |
| 2 | 20 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 2 | 21 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 2 | 22 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 2 | 23 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 2 | 24 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 2 | 25 | Plant Gunner (220) | 35 | -891.5, 72.4, 298.4 | 174 | patrol 4 | - | - | yes |
| 3 | 26 | Poison Flower Monster (148) | 25 | -1127.3, 118.7, -77.7 | 209 | hide 10 | - | 0 | yes |
| 3 | 27 | Flower Monster (149) | 16 | -1256.8, 65.6, -76.9 | 29 | hide 70 | - | 1 | **none**, 8.4 off |
| 3 | 28 | Flower Monster (149) | 16 | -1330.6, 95.3, -128.8 | 65 | hide 50 | - | 2 | yes |
| 3 | 29 | Flower Monster (149) | 16 | -1127.5, 41.8, 76.0 | 90 | hide 15 | 2 | 3 | yes |
| 3 | 30 | Flower Monster (149) | 16 | -1090.0, 42.4, 67.7 | 302 | hide 15 | 2 | 4 | yes |
| 3 | 31 | Flower Monster (149) | 16 | -1184.7, 54.9, 65.0 | 176 | hide 20 | - | 5 | yes |
| 3 | 32 | Flower Monster (149) | 16 | -1171.6, 57.8, -30.6 | 357 | hide 20 | - | 6 | yes |
| 3 | 33 | Flower Monster (149) | 16 | -1134.0, 120.6, -105.4 | 227 | hide 60 | 3 | 8 | yes |
| 3 | 34 | Flower Monster (147) | 23 | -1114.4, 42.7, 18.7 | 45 | wander 128 | - | 9 | yes |
| 3 | 35 | Flower Monster (147) | 23 | -1112.0, 40.0, 64.3 | 37 | hide 15 | - | 10 | yes |
| 3 | 36 | Flower Monster (149) | 16 | -1035.2, 42.3, 44.1 | 327 | hide 40 | - | - | yes |
| 3 | 37 | Plant Monster (219) | 50 | -1179.6, 54.3, 19.3 | 48 | patrol 6 | - | 11 | yes |
| 3 | 38 | Flower Monster (149) | 16 | -1201.6, 51.3, -4.1 | 80 | hide 20 | - | 12 | yes |
| 3 | 39 | Flower Monster (149) | 16 | -1142.9, 120.6, -99.0 | 206 | hide 60 | 3 | 13 | yes |
| 4 | 40 | Flower Monster (149) | 16 | -712.0, 40.2, 198.4 | 244 | hide 50 | - | 0 | yes |
| 4 | 41 | Flower Monster (147) | 23 | -775.9, 27.5, 60.8 | 25 | hide 20 | - | 1 | yes |
| 4 | 42 | Flower Monster (149) | 16 | -822.5, 35.3, 155.6 | 159 | hide 40 | - | 2 | yes |
| 4 | 43 | Flower Monster (147) | 23 | -770.0, 33.0, 107.4 | 10 | hide 20 | 1 | 3 | yes |
| 4 | 44 | Flower Monster (147) | 23 | -749.1, 27.4, 95.9 | 352 | hide 20 | 1 | 4 | yes |
| 4 | 45 | Flower Monster (149) | 16 | -835.4, 35.3, 149.3 | 114 | hide 50 | - | 5 | yes |
| 4 | 46 | Flower Monster (147) | 23 | -805.3, 28.1, 19.2 | 30 | hide 20 | - | 6 | yes |
| 4 | 47 | Flower Monster (149) | 16 | -895.4, 32.6, 87.5 | 316 | hide 20 | - | 7 | yes |
| 4 | 48 | Flower Monster (149) | 16 | -843.2, 27.4, 44.8 | 75 | hide 15 | - | 9 | yes |
| 4 | 49 | Flower Monster (149) | 16 | -727.2, 43.4, 214.8 | 212 | hide 15 | - | 10 | yes |
| 5 | 50 | Flower Monster (147) | 23 | -1324.3, 61.3, 116.2 | 142 | hide 45 | - | 0 | yes |
| 5 | 51 | Spore Monster (221) | 35 | -1275.9, 34.5, 255.2 | 188 | patrol 8 | - | 2 | yes |
| 5 | 52 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 5 | 53 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 5 | 54 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 5 | 55 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 5 | 56 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 57 | Flower Monster (147) | 23 | -1324.3, 61.3, 116.2 | 142 | hide 45 | - | 0 | yes |
| 6 | 58 | Spore Monster (221) | 35 | -1275.9, 34.5, 255.2 | 188 | patrol 8 | - | 1 | yes |
| 6 | 59 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 60 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 61 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 62 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 63 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 7 | 64 | Spore Monster (221) | 35 | -916.3, 50.9, -100.4 | 91 | sentry | - | 0 | yes |
| 7 | 65 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 7 | 66 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 7 | 67 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 7 | 68 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 7 | 69 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 8 | 70 | Spore Monster (221) | 35 | -916.3, 50.9, -100.4 | 91 | sentry | - | 0 | yes |
| 8 | 71 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 8 | 72 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 8 | 73 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 8 | 74 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 8 | 75 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 9 | 76 | Flower Monster (149) | 16 | -920.8, 91.3, -271.6 | 300 | hide 50 | - | 0 | yes |
| 9 | 77 | Flower Monster (149) | 16 | -1004.7, 86.8, -125.7 | 0 | hide 40 | - | 1 | yes |
| 9 | 78 | Flower Monster (149) | 16 | -1037.5, 85.9, -212.3 | 27 | hide 60 | - | 2 | **none**, 12.5 off |
| 10 | 79 | Flower Monster (149) | 16 | -916.8, 48.6, 320.0 | 129 | hide 40 | 7 | 0 | yes |
| 10 | 80 | Flower Monster (149) | 16 | -1032.0, 63.9, 195.1 | 94 | hide 40 | - | 1 | yes |
| 10 | 81 | Flower Monster (149) | 16 | -1022.7, 67.7, 188.8 | 84 | hide 40 | - | 2 | yes |
| 11 | 82 | Flower Monster (149) | 16 | -1330.6, 95.3, -128.8 | 65 | hide 50 | - | 0 | yes |
| 11 | 83 | Flower Monster (149) | 16 | -1127.5, 41.8, 76.0 | 90 | hide 15 | 2 | 1 | yes |
| 11 | 84 | Flower Monster (149) | 16 | -1184.7, 54.9, 65.0 | 176 | hide 20 | - | 2 | yes |
| 11 | 85 | Flower Monster (149) | 16 | -1171.6, 57.8, -30.6 | 357 | hide 20 | - | 3 | yes |
| 11 | 86 | Flower Monster (149) | 16 | -1134.0, 120.6, -105.4 | 227 | hide 60 | 3 | 4 | yes |
| 11 | 87 | Flower Monster (147) | 23 | -1114.4, 42.7, 18.7 | 45 | wander 128 | - | 5 | yes |
| 11 | 88 | Flower Monster (149) | 16 | -1142.9, 120.6, -99.0 | 206 | hide 60 | 3 | 6 | yes |
| 12 | 89 | Flower Monster (149) | 16 | -712.0, 40.2, 198.4 | 244 | hide 50 | - | 0 | yes |
| 12 | 90 | Flower Monster (147) | 23 | -775.9, 27.5, 60.8 | 25 | hide 20 | - | 1 | yes |
| 12 | 91 | Flower Monster (149) | 16 | -822.5, 35.3, 155.6 | 159 | hide 40 | - | 2 | yes |
| 12 | 92 | Flower Monster (147) | 23 | -770.0, 33.0, 107.4 | 10 | hide 20 | 1 | 3 | yes |
| 12 | 93 | Flower Monster (147) | 23 | -749.1, 27.4, 95.9 | 352 | hide 20 | 1 | 4 | yes |
| 12 | 94 | Flower Monster (149) | 16 | -835.4, 35.3, 149.3 | 114 | hide 50 | - | 5 | yes |
| 12 | 95 | Flower Monster (147) | 23 | -805.3, 28.1, 19.2 | 30 | hide 20 | - | 6 | yes |
| 12 | 96 | Flower Monster (149) | 16 | -895.4, 32.6, 87.5 | 316 | hide 20 | - | 7 | yes |
| 12 | 97 | Flower Monster (149) | 16 | -843.2, 27.4, 44.8 | 75 | hide 15 | - | 8 | yes |
| 12 | 98 | Flower Monster (149) | 16 | -727.2, 43.4, 214.8 | 212 | hide 15 | - | 9 | yes |
| 13 | 99 | Flower Monster (147) | 23 | -1324.3, 61.3, 116.2 | 142 | hide 45 | - | 0 | yes |
| 13 | 100 | Spore Monster (221) | 35 | -1275.9, 34.5, 255.2 | 188 | patrol 19 | - | 1 | yes |
| 13 | 101 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 13 | 102 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 13 | 103 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 13 | 104 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 13 | 105 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 14 | 106 | Flower Monster (147) | 23 | -1324.3, 61.3, 116.2 | 142 | hide 45 | - | 0 | yes |
| 14 | 107 | Spore Monster (221) | 35 | -1275.9, 34.5, 255.2 | 188 | patrol 19 | - | 1 | yes |
| 14 | 108 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 14 | 109 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 14 | 110 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 14 | 111 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 14 | 112 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 15 | 113 | Spore Monster (221) | 35 | -916.3, 50.9, -100.4 | 91 | sentry | - | 0 | yes |
| 15 | 114 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 15 | 115 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 15 | 116 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 15 | 117 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 15 | 118 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 15 | 119 | Flower Monster (149) | 16 | -856.9, 65.3, 298.7 | 277 | hide 15 | 7 | 1 | yes |
| 15 | 120 | Flower Monster (149) | 16 | -861.2, 53.7, 330.1 | 225 | hide 15 | 7 | 2 | yes |
| 16 | 121 | Spore Monster (221) | 35 | -916.3, 50.9, -100.4 | 91 | sentry | - | 0 | yes |
| 16 | 122 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 16 | 123 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 16 | 124 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 16 | 125 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 16 | 126 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 16 | 127 | Flower Monster (149) | 16 | -856.9, 65.3, 298.7 | 277 | hide 15 | 7 | 1 | yes |
| 16 | 128 | Flower Monster (149) | 16 | -861.2, 53.7, 330.1 | 225 | hide 15 | 7 | 2 | yes |

#### Pack 1217, Juppie Monster

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Tentacle (239) | 18 | -0.4, 3.6, 4.2 | 186 | hide 200 | - | - | yes |
| pack | 1 | Tentacle (239) | 18 | -18.1, -0.6, -3.9 | 81 | hide 200 | 2 | - | yes |
| pack | 2 | Tentacle (239) | 18 | 14.5, 2.2, -12.6 | 339 | hide 200 | 2 | - | yes |

#### Pack 1225, Shadowglen, side valley

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Flower Monster (147) | 23 | -1040.4, 52.2, -196.1 | 8 | hide 10 | 3 | 0 | yes |
| 0 | 1 | Flower Monster (147) | 23 | -1017.7, 52.2, -199.1 | 8 | hide 10 | 3 | 1 | yes |
| 1 | 2 | Flower Monster (147) | 23 | -1356.9, 100.2, -206.9 | 271 | patrol 0 | - | 0 | yes |
| 1 | 3 | Flower Monster (147) | 23 | -1356.9, 100.2, -247.1 | 69 | patrol 1 | - | 1 | yes |
| 1 | 4 | Flower Monster (147) | 23 | -1368.4, 100.2, -213.2 | 166 | patrol 2 | - | 2 | yes |
| 1 | 5 | Flower Monster (147) | 23 | -1342.7, 100.2, -220.8 | 319 | patrol 3 | - | 3 | yes |

#### Pack 1171, Castle Sewers

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Tentacle (237) | 60 | -33.9, 3.7, -3.1 | 82 | hide 16 | - | 0 | yes |
| pack | 1 | Slorg (229) | 75 | 15.6, 1.7, -82.4 | 354 | patrol 0 | - | 1 | yes |
| pack | 2 | Slorg (229) | 75 | -347.0, 1.2, -60.8 | 180 | patrol 1 | - | 2 | yes |
| pack | 3 | Slorg (229) | 75 | -157.0, 4.7, 7.5 | 93 | patrol 2 | - | 3 | yes |
| pack | 4 | Slorg (229) | 75 | -346.0, -5.2, 66.9 | 180 | hide 20 | - | 4 | yes |
| pack | 5 | Tentacle (237) | 60 | -106.4, 4.3, -2.9 | 79 | hide 40 | - | 5 | yes |
| pack | 6 | Tentacle (237) | 60 | -354.1, -2.4, 14.2 | 114 | hide 1 | 2 | 6 | yes |
| pack | 7 | Tentacle (237) | 60 | -370.5, -6.9, 2.7 | 89 | hide 40 | 2 | 7 | yes |
| pack | 8 | Tentacle (237) | 60 | -256.7, -5.3, 111.0 | 302 | hide 16 | - | 8 | yes |
| pack | 9 | Tentacle (237) | 60 | -257.0, -5.3, 157.8 | 222 | hide 5 | 3 | 9 | yes |
| pack | 10 | Tentacle (237) | 60 | -234.1, -5.3, 134.1 | 246 | hide 16 | - | 10 | yes |
| pack | 11 | Slorg (229) | 75 | -183.0, -14.9, 131.7 | 62 | patrol 3 | - | 11 | yes |
| pack | 12 | Slorg (229) | 75 | -241.1, -5.3, 131.2 | 338 | patrol 4 | - | 12 | yes |
| pack | 13 | Tentacle (237) | 60 | -212.1, -15.6, 133.2 | 62 | hide 16 | - | 13 | yes |
| pack | 14 | Tentacle (237) | 60 | -188.8, -16.6, 152.5 | 183 | hide 16 | - | 14 | yes |
| pack | 15 | Tentacle (237) | 60 | -171.4, -12.9, 135.4 | 287 | hide 16 | - | 15 | yes |
| pack | 16 | Slorg (229) | 75 | 7.1, 1.4, 64.7 | 0 | hide 5 | - | - | yes |
| pack | 17 | Slorg (229) | 75 | -113.4, 0.7, 55.7 | 269 | hide 15 | - | 16 | **none**, 45.2 off |

#### Pack 1056, Castle Courtyard

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 15 | Crokabek (136) | 25 | -61.2, 46.3, 417.5 | 168 | sentry | - | - | yes |
| 2 | 16 | Crokabek (136) | 25 | 108.3, 43.1, 332.0 | 11 | sentry | - | - | yes |
| 2 | 17 | Crokabek (136) | 25 | 141.8, 69.3, 532.2 | 349 | sentry | - | - | yes |
| 2 | 18 | Crokabek (136) | 25 | -30.7, 45.7, 640.0 | 352 | sentry | - | - | yes |
| 2 | 19 | Crokabek (136) | 25 | 266.0, 49.9, 688.8 | 1 | hide 5 | - | - | yes |
| 6 | 30 | Grunt (184) | 50 | 222.0, 21.3, 528.7 | 11 | wander 0 | - | - | **none**, 76.8 off |
| 6 | 31 | Grunt (183) | 50 | 157.6, 21.0, 551.0 | 11 | wander 0 | - | - | **none**, 18.4 off |
| 6 | 32 | Grunt (186) | 50 | 168.1, 21.3, 384.7 | 11 | wander 0 | - | - | **none**, 65.1 off |
| 6 | 33 | Grunt (184) | 50 | 171.7, 20.9, 674.8 | 11 | wander 0 | - | - | **none**, 90.7 off |
| 6 | 34 | Archer (190) | 40 | 244.8, 21.0, 706.0 | 96 | wander 0 | - | - | **none**, 19.1 off |
| 6 | 35 | Archer (196) | 40 | 244.1, 20.9, 374.1 | 168 | wander 0 | - | - | **none**, 129.7 off |
| 6 | 36 | Archer (195) | 40 | 52.5, 23.0, 380.0 | 83 | wander 0 | - | - | **none**, 48.7 off |
| 6 | 37 | Archer (192) | 40 | 168.7, 20.9, 452.3 | 196 | wander 0 | - | - | **none**, 75.1 off |

#### Pack 1098, Meridell Castle

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Dark Knight (139) | 150 | -61.5, -107.9, 8.9 | 2 | wander 90 | - | - | yes |
| 0 | 1 | Dark Knight (139) | 150 | 39.9, -107.9, -54.7 | 2 | wander 90 | - | - | yes |
| 0 | 2 | Dark Knight (139) | 150 | -43.9, -107.9, -72.0 | 272 | wander 90 | - | - | yes |
| 0 | 3 | Dark Knight (139) | 150 | -76.3, -128.3, -36.9 | 181 | wander 90 | - | - | yes |
| 0 | 4 | Dark Knight (139) | 150 | 2.3, -128.1, 45.5 | 181 | wander 90 | - | - | yes |
| 0 | 5 | Dark Knight (139) | 150 | 17.2, -128.1, -93.7 | 1 | wander 90 | - | - | yes |
| 9 | 27 | Warrior (204) | 100 | - | 90 | reserved | - | - | no home |
| 9 | 28 | Warrior (204) | 100 | - | 90 | reserved | - | - | no home |
| 9 | 29 | Warrior (204) | 100 | - | 90 | reserved | - | - | no home |
| 9 | 30 | Warrior (204) | 100 | - | 90 | reserved | - | - | no home |

#### Pack 893, Drackon Ridge

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 6 | Drackonack (144) | 55 | 963.4, 81.9, 873.6 | 346 | wander 32 | - | 0 | yes |
| 1 | 7 | Drackonack (144) | 55 | 597.4, 62.9, 1009.4 | 283 | wander 32 | - | 1 | yes |
| 1 | 8 | Giant Drackonack (145) | 300 | 676.0, 62.9, 1005.5 | 283 | wander 60 | - | 2 | yes |
| 1 | 9 | Drackonack (144) | 55 | 707.8, 62.9, 1021.9 | 252 | wander 32 | - | 3 | yes |
| 1 | 10 | Giant Drackonack (145) | 300 | 928.0, 86.7, 990.7 | 282 | wander 80 | - | 4 | yes |
| 1 | 11 | Drackonack (144) | 55 | 924.3, 81.9, 535.2 | 278 | wander 32 | - | 5 | yes |
| 1 | 12 | Drackonack (144) | 55 | 904.5, 81.9, 562.7 | 256 | wander 32 | - | 6 | yes |
| 1 | 13 | Giant Drackonack (145) | 300 | 929.0, 81.9, 749.1 | 42 | wander 32 | - | 7 | yes |
| 1 | 14 | Drackonack (144) | 55 | 939.5, 81.9, 698.0 | 346 | wander 32 | - | 8 | yes |
| 1 | 15 | Drackonack (144) | 55 | 408.7, 58.2, 934.9 | 26 | sentry | - | 9 | yes |
| 1 | 16 | Drackonack (144) | 55 | 484.1, 93.2, 966.9 | 264 | sentry | - | - | yes |
| 1 | 17 | Giant Drackonack (145) | 300 | 455.3, 70.6, 903.1 | 44 | sentry | - | - | yes |
| 1 | 18 | Drackonack (144) | 55 | 273.0, 78.6, 952.5 | 132 | sentry | 2 | 10 | yes |
| 1 | 19 | Giant Drackonack (145) | 300 | 200.0, 72.5, 977.1 | 187 | hide 10 | - | - | yes |
| 1 | 20 | Giant Drackonack (145) | 300 | 202.0, 75.7, 1097.8 | 284 | hide 10 | - | 11 | yes |
| 1 | 21 | Drackonack (144) | 55 | 289.7, 68.8, 882.4 | 87 | patrol 5 | - | 12 | yes |
| 1 | 22 | Drackonack (144) | 55 | 261.1, 73.2, 946.4 | 201 | patrol 6 | 2 | 13 | yes |
| 1 | 23 | Giant Drackonack (145) | 300 | 161.3, 43.3, 1039.8 | 190 | patrol 7 | - | 14 | yes |
| 2 | 24 | Drackonack (144) | 55 | 963.4, 81.9, 873.6 | 0 | wander 40 | - | 0 | yes |
| 2 | 25 | Drackonack (144) | 55 | 597.4, 62.9, 1009.4 | 283 | wander 32 | - | 1 | yes |
| 2 | 26 | Giant Drackonack (145) | 300 | 925.2, 81.9, 971.7 | 282 | patrol 10 | - | 2 | yes |
| 2 | 27 | Giant Drackonack (145) | 300 | 928.4, 81.9, 758.0 | 42 | wander 32 | - | 3 | yes |
| 2 | 28 | Drackonack (144) | 55 | 904.5, 58.6, 562.7 | 256 | patrol 12 | - | 4 | yes |
| 2 | 29 | Giant Drackonack (145) | 300 | 273.0, 81.8, 952.5 | 132 | sentry | 2 | - | yes |
| 2 | 30 | Giant Drackonack (145) | 300 | 194.4, 75.7, 1097.8 | 284 | sentry | - | 5 | yes |
| 2 | 31 | Drackonack (144) | 55 | 289.7, 68.8, 882.4 | 87 | patrol 14 | - | 6 | yes |
| 2 | 32 | Drackonack (144) | 55 | 258.5, 73.8, 946.4 | 166 | patrol 15 | 2 | 7 | yes |
| 3 | 33 | Giant Drackonack (145) | 300 | 261.1, 81.8, 946.4 | 201 | wander 40 | - | 0 | yes |
| 3 | 34 | Giant Drackonack (145) | 300 | 193.8, 75.9, 1097.4 | 132 | wander 30 | - | 1 | yes |
| 3 | 35 | Giant Drackonack (145) | 300 | 471.1, 89.7, 964.3 | 258 | sentry | - | 2 | yes |
| 7 | 42 | Grunt (183) | 50 | 963.4, 81.9, 873.6 | 346 | wander 32 | - | - | yes |
| 7 | 43 | Archer (192) | 40 | 676.0, 62.9, 1005.5 | 283 | wander 50 | - | - | yes |
| 7 | 44 | Archer (192) | 40 | 484.1, 93.2, 966.9 | 264 | sentry | - | - | **none**, 26.0 off |
| 7 | 45 | Archer (192) | 40 | 904.5, 81.9, 562.7 | 256 | wander 50 | - | - | yes |
| 7 | 46 | Grunt (183) | 50 | 925.2, 81.9, 971.7 | 282 | wander 50 | - | - | yes |
| 7 | 47 | Grunt (183) | 50 | 707.8, 62.9, 1021.9 | 252 | wander 50 | - | - | yes |
| 7 | 48 | Grunt (183) | 50 | 924.3, 81.9, 535.2 | 278 | wander 32 | - | - | yes |
| 7 | 49 | Brute (172) | 300 | 923.6, 81.9, 749.1 | 42 | wander 50 | - | - | yes |
| 7 | 50 | Brute (172) | 300 | 939.5, 81.9, 698.0 | 346 | wander 50 | - | - | yes |
| 7 | 51 | Brute (172) | 300 | 408.7, 68.8, 934.9 | 26 | sentry | - | - | yes |
| 7 | 52 | Brute (172) | 300 | 289.7, 68.8, 882.4 | 87 | sentry | - | - | yes |
| 7 | 53 | Grunt (183) | 50 | 261.1, 81.8, 946.4 | 201 | sentry | - | - | **none**, 73.4 off |
| 7 | 54 | Grunt (183) | 50 | 455.3, 70.6, 903.1 | 44 | sentry | - | - | **none**, 72.1 off |
| 7 | 55 | Brute (172) | 300 | 273.0, 81.8, 952.5 | 132 | sentry | - | - | yes |
| 7 | 56 | Grunt (183) | 50 | 200.0, 72.5, 977.1 | 187 | sentry | - | - | **none**, 40.1 off |
| 7 | 57 | Grunt (183) | 50 | 206.8, 75.7, 1097.8 | 284 | sentry | - | - | **none**, 21.8 off |
| 9 | 60 | Poison Spyder (235) | 16 | 423.2, 67.4, 1112.0 | 337 | wander 5 | 6 | 0 | yes |
| 9 | 61 | Poison Spyder (235) | 16 | 432.6, 67.4, 1106.7 | 253 | hide 2 | 6 | 1 | yes |
| 9 | 62 | Poison Spyder (235) | 16 | 428.5, 67.4, 1111.5 | 232 | hide 2 | 6 | 2 | yes |
| 9 | 63 | Poison Spyder (235) | 16 | 425.6, 67.4, 1114.4 | 223 | hide 2 | 6 | 3 | yes |
| 9 | 64 | Poison Spyder (235) | 16 | 414.5, 67.4, 1116.4 | 177 | hide 2 | 6 | 4 | yes |
| 10 | 65 | Poison Spyder (235) | 16 | 423.2, 67.4, 1112.0 | 337 | wander 5 | 6 | - | yes |
| 10 | 66 | Poison Spyder (235) | 16 | 432.6, 67.4, 1106.7 | 253 | hide 2 | 6 | - | yes |
| 10 | 67 | Poison Spyder (235) | 16 | 428.5, 67.4, 1111.5 | 232 | hide 2 | 6 | - | yes |
| 10 | 68 | Poison Spyder (235) | 16 | 425.6, 67.4, 1114.4 | 223 | hide 2 | 6 | - | yes |
| 10 | 69 | Poison Spyder (235) | 16 | 414.5, 67.4, 1116.4 | 177 | hide 2 | 6 | - | yes |

#### Pack 842, Cogham Village

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Ixi Spearman (159) | 50 | 3.7, 105.7, 1732.6 | 236 | wander 60 | - | - | yes |
| 0 | 1 | Ixi Spearman (159) | 50 | 118.4, 76.4, 1573.8 | 117 | wander 85 | - | - | yes |
| 0 | 2 | Ixi Archer (156) | 65 | 114.5, 81.0, 1546.0 | 47 | sentry | - | - | yes |
| 0 | 4 | Ixi Spearman (159) | 50 | 203.1, 77.3, 1559.4 | 24 | follows entity 3 | 1 | - | yes |
| 0 | 6 | Ixi Spearman (159) | 50 | 14.0, 79.0, 1587.3 | 177 | follows entity 5 | 1 | - | yes |
| 0 | 8 | Ixi Spearman (159) | 50 | 67.5, 79.1, 1656.1 | 111 | follows entity 7 | 1 | - | yes |
| 0 | 9 | Ixi Archer (156) | 65 | 39.7, 102.3, 1710.7 | 241 | sentry | 1 | - | yes |
| 0 | 12 | Ixi Spearman (159) | 50 | 169.3, 99.5, 1679.1 | 236 | sentry | 0 | - | yes |
| 0 | 13 | Ixi Spearman (159) | 50 | 173.9, 99.0, 1671.9 | 236 | sentry | 0 | - | yes |

#### Pack 800, Ixi camp

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Ixi Henchman (160) | 65 | 347.0, 258.4, 2267.1 | 177 | wander 15 | - | 0 | yes |
| 0 | 1 | Ixi Henchman (157) | 65 | 323.0, 258.0, 2309.9 | 235 | patrol 0 | - | 1 | yes |
| 0 | 2 | Ixi Henchman (160) | 65 | 290.4, 249.3, 2251.8 | 258 | patrol 1 | - | 2 | yes |
| 6 | 10 | Ixi Henchman (160) | 65 | 505.5, 296.0, 2400.3 | 245 | sentry | 1 | 0 | yes |
| 6 | 11 | Ixi Henchman (160) | 65 | 499.6, 296.3, 2410.9 | 232 | sentry | 1 | 1 | yes |
| 7 | 12 | Ixi Henchman (157) | 65 | 467.0, 306.8, 2430.6 | 148 | sentry | - | - | yes |
| 7 | 13 | Ixi Henchman (157) | 65 | 498.4, 306.8, 2435.1 | 205 | sentry | - | - | yes |
| 7 | 14 | Ixi Henchman (157) | 65 | 522.8, 306.8, 2415.8 | 245 | sentry | - | - | yes |
| 7 | 15 | Ixi Henchman (157) | 65 | 525.8, 306.6, 2383.8 | 277 | sentry | - | - | yes |
| 7 | 16 | Ixi Henchman (157) | 65 | 510.3, 305.6, 2352.3 | 328 | sentry | - | - | yes |

#### Pack 822, Cogham Steppes

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Mountain Crokabek (137) | 55 | -529.8, 221.2, 2376.5 | 360 | patrol 0 | - | 0 | yes |
| 0 | 1 | Mountain Crokabek (137) | 55 | -475.0, 218.1, 2408.2 | 324 | patrol 1 | - | 1 | yes |
| 0 | 2 | Ixi Archer (156) | 65 | -463.8, 220.0, 2361.3 | 155 | patrol 2 | - | 2 | yes |
| 0 | 3 | Ixi Spearman (159) | 50 | -435.6, 210.0, 2313.4 | 60 | sentry | - | 3 | yes |
| 0 | 4 | Ixi Spearman (159) | 50 | -402.8, 210.0, 2326.1 | 161 | sentry | 7 | 4 | yes |
| 0 | 5 | Ixi Archer (156) | 65 | -383.0, 210.0, 2308.8 | 292 | patrol 3 | 7 | 5 | yes |
| 0 | 6 | Ixi Archer (156) | 65 | -345.1, 235.9, 2435.6 | 340 | sentry | 8 | 6 | yes |
| 0 | 7 | Ixi Spearman (159) | 50 | -346.9, 225.0, 2446.2 | 256 | patrol 4 | 8 | 7 | yes |
| 0 | 8 | Ixi Archer (156) | 65 | -326.5, 234.8, 2449.7 | 273 | wander 30 | - | - | yes |
| 1 | 10 | Mountain Crokabek (137) | 55 | -476.2, 218.1, 2408.2 | 333 | patrol 5 | - | 0 | yes |
| 1 | 11 | Mountain Crokabek (137) | 55 | -529.8, 221.2, 2375.3 | 360 | patrol 6 | - | 1 | yes |
| 2 | 13 | Mountain Crokabek (137) | 55 | -476.2, 218.1, 2408.2 | 333 | patrol 8 | - | 0 | yes |
| 2 | 14 | Mountain Crokabek (137) | 55 | -529.8, 221.2, 2375.3 | 360 | patrol 9 | - | 1 | yes |
| 2 | 16 | Drackonack (144) | 55 | -326.5, 234.8, 2449.7 | 273 | wander 30 | - | - | yes |
| 4 | 27 | Ixi Spearman (159) | 50 | -574.9, 145.0, 2278.0 | 98 | patrol 14 | 5 | 0 | yes |
| 4 | 28 | Ixi Spearman (159) | 50 | -629.7, 150.4, 2327.5 | 270 | sentry | 5 | 1 | yes |
| 4 | 29 | Ixi Archer (156) | 65 | -653.1, 153.6, 2330.7 | 145 | wander 50 | 5 | 2 | yes |
| 5 | 30 | Drackonack (144) | 55 | -642.9, 146.7, 2311.9 | 360 | wander 30 | - | - | yes |
| 5 | 31 | Drackonack (144) | 55 | -491.3, 146.7, 2249.5 | 360 | wander 30 | - | - | yes |
| 6 | 32 | Drackonack (144) | 55 | -642.9, 146.7, 2311.9 | 360 | wander 30 | - | - | yes |
| 6 | 33 | Drackonack (144) | 55 | -491.3, 146.7, 2249.5 | 360 | wander 20 | - | - | yes |
| 8 | 37 | Mountain Crokabek (137) | 55 | 7.6, 121.3, 1944.4 | 308 | patrol 19 | - | 0 | yes |
| 8 | 38 | Ixi Archer (156) | 65 | -33.4, 121.8, 1990.3 | 114 | sentry | 1 | 1 | yes |
| 8 | 39 | Ixi Spearman (159) | 50 | -78.1, 125.6, 1986.6 | 104 | patrol 20 | - | 2 | yes |
| 8 | 40 | Ixi Spearman (159) | 50 | -144.9, 135.0, 2063.0 | 95 | patrol 21 | 2 | 3 | yes |
| 8 | 41 | Ixi Archer (156) | 65 | -221.9, 147.1, 2082.5 | 97 | sentry | 2 | 4 | yes |
| 8 | 42 | Ixi Spearman (159) | 50 | -220.6, 140.0, 2136.2 | 175 | patrol 22 | 2 | 5 | yes |
| 8 | 43 | Ixi Spearman (159) | 50 | -259.8, 140.7, 2162.3 | 123 | patrol 23 | 2 | 6 | yes |
| 8 | 44 | Ixi Archer (156) | 65 | -356.5, 116.3, 2203.8 | 41 | patrol 24 | 3 | 7 | yes |
| 8 | 45 | Ixi Archer (156) | 65 | -371.3, 114.2, 2254.2 | 155 | sentry | 3 | 8 | yes |
| 8 | 46 | Ixi Spearman (159) | 50 | -416.0, 122.5, 2261.3 | 39 | patrol 25 | 4 | 9 | yes |
| 8 | 47 | Ixi Archer (156) | 65 | -443.3, 128.6, 2222.5 | 34 | sentry | 4 | 10 | yes |
| 9 | 48 | Mountain Crokabek (137) | 55 | 4.9, 121.3, 1942.6 | 313 | patrol 42 | - | 0 | yes |
| 10 | 49 | Mountain Crokabek (137) | 55 | 4.9, 121.3, 1942.6 | 313 | patrol 42 | - | 0 | yes |

#### Pack 809, Cogham Steppes, west

One Giant Drackonack (row 145, 300 HP) at (-764.4, 202.6, 2462.7), facing 137, wander 100, drops a Drackonack Fang. The three sets 0, 1 and 2 (entities 0, 1, 2) hold the same one.

#### Pack 1122, King's chambers, only with 30 on

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 4 | Dark Knight (139) | 150 | -44.7, -65.9, -114.2 | 90 | patrol 0 | - | - | 4 |
| 1 | 5 | Warrior (205) | 100 | 22.6, -65.9, -170.5 | 187 | wander 32 | - | - | 3 |
| 1 | 6 | Warrior (209) | 100 | -19.8, -65.9, -167.6 | 258 | wander 32 | - | - | 2 |

All three stand on the lowest floor. The script gives each the mesh named here on every tick. By day there is no enemy, only people (F6.4).

#### Pack 1230, Lightwater

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | Crokabek (136) | 25 | 70.8, 71.4, 33.4 | 83 | patrol 0 | - | 0 | yes |
| 0 | 2 | Crokabek (136) | 25 | 223.8, 74.3, -90.8 | 181 | patrol 1 | - | 1 | yes |
| 0 | 3 | Crokabek (136) | 25 | 190.5, 69.7, 12.5 | 178 | wander 100 | - | 2 | yes |
| 0 | 4 | Crokabek (136) | 25 | 493.8, 92.2, -371.5 | 77 | wander 100 | - | 3 | yes |
| 0 | 5 | Crokabek (136) | 25 | -24.0, 82.5, -82.3 | 0 | hide 20 | - | 4 | yes |
| 0 | 6 | Crokabek (136) | 25 | 275.4, 66.1, -213.5 | 253 | hide 20 | - | 5 | yes |
| 0 | 7 | Thief (152) | 50 | 386.4, 44.2, -363.0 | 164 | hide 15 | 2 | 6 | yes |
| 0 | 8 | Bandit (151) | 60 | 351.1, 46.3, -373.8 | 5 | hide 15 | 2 | 7 | yes |
| 0 | 9 | Thief (152) | 50 | 267.2, 31.7, -108.8 | 263 | hide 15 | - | 8 | yes |
| 0 | 10 | Bandit (151) | 60 | 90.4, 35.9, -134.4 | 55 | hide 15 | - | 9 | yes |
| 0 | 11 | Dumb Skeleton (226) | 50 | 587.5, 21.8, 56.7 | 120 | hide 5 | 5 | 10 | **none**, 129.2 off |
| 0 | 12 | Dumb Skeleton (226) | 50 | 665.9, 21.8, 38.4 | 350 | hide 5 | 5 | 11 | **none**, 185.5 off |
| 0 | 13 | Dumb Skeleton (226) | 50 | 633.9, 21.8, 30.2 | 42 | hide 5 | 5 | 12 | **none**, 163.0 off |
| 2 | 28 | Archer (194) | 40 | 384.5, 48.1, -401.8 | 308 | hide 15 | 1 | 0 | yes |
| 2 | 29 | Archer (194) | 40 | 483.3, 52.2, -388.3 | 263 | hide 15 | 1 | 1 | yes |
| 2 | 30 | Grunt (187) | 50 | 336.8, 32.6, -348.9 | 301 | hide 15 | 1 | 2 | yes |
| 2 | 31 | Grunt (188) | 50 | 298.2, 34.2, -279.5 | 164 | sentry | 2 | 3 | yes |
| 2 | 32 | Grunt (188) | 50 | 206.2, 31.7, -143.1 | 135 | hide 10 | 2 | 4 | yes |
| 2 | 33 | Archer (195) | 40 | 242.4, 41.5, -61.7 | 180 | hide 10 | 2 | 5 | yes |
| 2 | 34 | Grunt (184) | 50 | 169.8, 36.3, 39.7 | 86 | wander 40 | 3 | 6 | yes |
| 2 | 35 | Archer (191) | 40 | 241.2, 47.4, 143.3 | 291 | hide 20 | 3 | 7 | yes |
| 2 | 36 | Grunt (184) | 50 | 191.9, 55.8, 122.6 | 173 | hide 20 | 3 | 8 | yes |
| 2 | 37 | Grunt (185) | 50 | 317.3, 61.5, 251.4 | 291 | hide 20 | 4 | 9 | yes |
| 2 | 38 | Grunt (185) | 50 | 524.8, 61.3, 258.9 | 291 | wander 32 | 4 | 10 | yes |
| 2 | 39 | Grunt (186) | 50 | 511.1, 45.2, -139.8 | 291 | wander 40 | - | 11 | **none**, 28.8 off |
| 2 | 40 | Grunt (186) | 50 | 33.3, 39.7, -209.5 | 323 | hide 25 | - | 12 | yes |
| 2 | 41 | Grunt (187) | 50 | 516.8, 51.5, 191.6 | 289 | wander 32 | - | 13 | yes |
| 2 | 42 | Archer (194) | 40 | 365.7, 31.9, 44.1 | 291 | wander 32 | - | 14 | yes |
| 2 | 43 | Dumb Skeleton (226) | 50 | 587.5, 21.8, 56.7 | 120 | hide 5 | 5 | 15 | **none**, 129.2 off |
| 2 | 44 | Dumb Skeleton (226) | 50 | 665.9, 21.8, 38.4 | 350 | hide 5 | 5 | 16 | **none**, 185.5 off |
| 2 | 45 | Dumb Skeleton (226) | 50 | 633.9, 21.8, 30.2 | 42 | hide 5 | 5 | 17 | **none**, 163.0 off |

#### Pack 956, Illusen's Glade

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 7 | 7 | Werelupe Bone Thrower (241) | 85 | -252.0, 60.7, -825.9 | 40 | patrol 0 | - | 0 | yes |
| 7 | 8 | Werelupe Bone Thrower (241) | 85 | -672.0, 95.7, -613.6 | 321 | wander 50 | - | 1 | yes |
| 7 | 9 | Werelupe Bone Thrower (241) | 85 | -555.8, 68.1, -560.2 | 176 | wander 50 | - | 2 | yes |
| 7 | 10 | Werelupe Bone Thrower (241) | 85 | -676.4, 68.9, -744.4 | 273 | wander 50 | - | 3 | yes |
| 7 | 11 | Werelupe Bone Thrower (241) | 85 | -682.5, 80.6, -494.3 | 273 | wander 50 | - | 4 | yes |
| 7 | 12 | Werelupe Basher (240) | 75 | -712.3, -2.7, -555.9 | 100 | wander 50 | - | 5 | yes |
| 7 | 13 | Werelupe Basher (240) | 75 | -621.0, -11.3, -600.4 | 273 | wander 50 | - | 6 | yes |
| 7 | 14 | Werelupe Basher (240) | 75 | -540.4, 12.0, -954.5 | 2 | wander 50 | - | 7 | yes |
| 7 | 15 | Werelupe Basher (240) | 75 | -765.1, -8.3, -780.0 | 321 | wander 50 | - | 8 | yes |
| 7 | 16 | Werelupe Basher (240) | 75 | -405.2, 5.6, -931.1 | 80 | wander 50 | - | 9 | yes |
| 7 | 17 | Werelupe Basher (240) | 75 | -137.4, 31.3, -723.0 | 80 | wander 20 | - | 10 | yes |
| 7 | 18 | Werelupe Basher (240) | 75 | -340.3, 22.2, -789.3 | 80 | wander 50 | - | 11 | yes |
| 7 | 19 | Werelupe Basher (240) | 75 | -243.0, 27.1, -726.6 | 2 | wander 50 | - | 12 | yes |
| 7 | 20 | Werelupe Basher (240) | 75 | -204.3, 28.4, -628.4 | 2 | wander 50 | - | 13 | yes |
| 7 | 21 | Werelupe Basher (240) | 75 | -811.6, 67.5, -765.6 | 201 | patrol 1 | - | 14 | yes |
| 7 | 22 | Werelupe Basher (240) | 75 | -736.4, -2.7, -532.0 | 300 | patrol 2 | - | 15 | yes |
| 7 | 23 | Werelupe Basher (240) | 75 | -669.8, -4.6, -748.9 | 142 | hide 20 | - | 16 | yes |
| 7 | 24 | Werelupe Basher (240) | 75 | -504.2, -5.8, -684.3 | 272 | hide 20 | - | 17 | yes |
| 7 | 25 | Werelupe Basher (240) | 75 | -549.8, 6.4, -517.3 | 160 | hide 20 | - | 18 | yes |
| 7 | 26 | Werelupe Basher (240) | 75 | -658.5, 21.7, -409.7 | 337 | hide 20 | - | 19 | yes |
| 8 | 27 | Archer (190) | 40 | -666.5, 2.6, -781.9 | 2 | wander 50 | - | 0 | yes |
| 8 | 28 | Archer (190) | 40 | -565.8, 6.4, -523.2 | 160 | wander 0 | - | 1 | yes |
| 8 | 29 | Archer (190) | 40 | -283.3, 40.7, -780.9 | 270 | wander 50 | - | 2 | yes |

#### Pack 1023, Meridell Village

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 6 | 31 | Archer (190) | 40 | -113.7, 28.0, 582.7 | 352 | wander 15 | 4 | 0 | yes |
| 6 | 32 | Archer (190) | 40 | -79.8, 30.3, 610.3 | 155 | wander 15 | 4 | 1 | yes |
| 6 | 33 | Archer (190) | 40 | -110.2, 30.3, 637.4 | 155 | wander 15 | 4 | 2 | yes |
| 6 | 34 | Archer (195) | 40 | -27.1, 27.9, 580.8 | 108 | wander 15 | 3 | 3 | yes |
| 6 | 35 | Archer (195) | 40 | -26.4, 27.5, 630.5 | 264 | wander 15 | 2 | 4 | yes |
| 6 | 36 | Archer (195) | 40 | -68.0, 27.8, 750.0 | 155 | wander 15 | 5 | 5 | yes |
| 6 | 37 | Archer (190) | 40 | -22.2, 33.1, 725.8 | 155 | wander 15 | 5 | 6 | yes |
| 6 | 38 | Archer (190) | 40 | -32.2, 27.5, 768.6 | 155 | wander 15 | 5 | 7 | yes |
| 6 | 39 | Archer (195) | 40 | 39.9, 27.5, 790.7 | 155 | wander 15 | 7 | 8 | yes |
| 6 | 40 | Dark Knight (139) | 150 | 147.0, 27.5, 812.3 | 155 | wander 15 | 7 | 9 | yes |
| 6 | 41 | Archer (195) | 40 | 80.1, 27.8, 850.5 | 155 | wander 15 | 7 | 10 | yes |
| 6 | 42 | Archer (190) | 40 | 362.1, 27.9, 828.6 | 179 | wander 20 | 8 | 11 | yes |
| 6 | 43 | Archer (195) | 40 | 268.2, 27.7, 877.2 | 138 | wander 15 | 8 | 12 | yes |
| 6 | 44 | Dark Knight (139) | 150 | 280.1, 27.5, 806.2 | 263 | wander 20 | 8 | 13 | yes |
| 6 | 45 | Archer (190) | 40 | 367.9, 27.7, 697.9 | 83 | wander 15 | 10 | 14 | yes |
| 6 | 46 | Archer (190) | 40 | 344.1, 27.7, 738.9 | 293 | hide 30 | 10 | 15 | yes |
| 6 | 47 | Archer (195) | 40 | 350.8, 27.5, 753.8 | 341 | hide 15 | 10 | 16 | yes |
| 6 | 48 | Archer (190) | 40 | 364.5, 27.5, 611.2 | 181 | wander 15 | 9 | 17 | yes |
| 6 | 49 | Archer (195) | 40 | 367.3, 27.5, 508.8 | 271 | hide 1 | 9 | 18 | yes |
| 6 | 50 | Dark Knight (139) | 150 | 355.0, 55.3, 564.5 | 155 | wander 15 | 9 | 19 | yes |
| 6 | 51 | Archer (190) | 40 | 234.0, 27.8, 379.1 | 1 | wander 30 | 2 | 20 | yes |
| 6 | 52 | Archer (190) | 40 | 252.8, 27.8, 425.0 | 181 | hide 30 | 2 | 21 | yes |
| 6 | 53 | Dark Knight (139) | 150 | 209.8, 27.6, 409.0 | 269 | wander 20 | 2 | 22 | yes |
| 6 | 54 | Archer (190) | 40 | 22.1, 27.5, 395.9 | 155 | wander 15 | 1 | 23 | yes |
| 6 | 55 | Archer (195) | 40 | 74.6, 27.7, 405.7 | 205 | wander 15 | 1 | 24 | yes |
| 6 | 56 | Archer (190) | 40 | 90.6, 27.9, 375.3 | 155 | wander 15 | 1 | 25 | yes |

#### Pack 1083, Highwaymen cave

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Thief (152) | 50 | -644.2, 21.7, 1010.2 | 50 | hide 120 | 3 | 0 | yes |
| 0 | 1 | Bandit (151) | 60 | -656.9, 21.7, 1041.2 | 53 | hide 120 | 3 | 1 | yes |
| 0 | 2 | Thief (152) | 50 | -649.3, 21.7, 1068.3 | 107 | hide 120 | 3 | 2 | yes |
| 1 | 3 | Drackonack (144) | 55 | -471.4, 3.3, 1066.8 | 338 | hide 15 | 1 | 0 | yes |
| 1 | 4 | Drackonack (144) | 55 | -430.7, 3.3, 1067.5 | 338 | hide 15 | 1 | 1 | yes |
| 1 | 5 | Drackonack (144) | 55 | -475.3, 3.3, 1108.9 | 110 | hide 10 | 1 | 2 | yes |
| 1 | 6 | Thief (152) | 50 | -492.1, 22.1, 1086.6 | 67 | sentry | - | 3 | yes |
| 1 | 7 | Thief (152) | 50 | -474.8, 21.9, 1158.3 | 253 | sentry | 6 | 4 | yes |
| 1 | 8 | Thief (152) | 50 | -540.4, 21.9, 1155.4 | 91 | wander 40 | 6 | 5 | yes |
| 1 | 9 | Thief (152) | 50 | -526.5, 21.9, 1116.1 | 69 | wander 60 | 6 | 6 | yes |
| 1 | 10 | Thief (152) | 50 | -492.8, 39.4, 1151.2 | 242 | hide 40 | - | 7 | yes |
| 1 | 11 | Thief (152) | 50 | -533.2, 21.7, 1047.7 | 338 | wander 40 | 5 | 8 | yes |
| 1 | 12 | Bandit (151) | 60 | -547.0, 21.7, 1046.8 | 338 | patrol 0 | 5 | 9 | yes |
| 1 | 13 | Bandit (151) | 60 | -585.5, 24.2, 1083.4 | 274 | patrol 0 | 4 | - | yes |
| 1 | 14 | Bandit (151) | 60 | -565.8, 21.7, 1115.6 | 236 | wander 60 | 4 | 10 | yes |

#### Pack 714, Drackonack valley

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Drackonack (144) | 55 | 890.6, 84.7, 421.3 | 0 | wander 20 | - | - | yes |
| 0 | 1 | Drackonack (144) | 55 | 784.1, 84.7, 451.0 | 0 | wander 20 | - | - | yes |
| 0 | 2 | Giant Drackonack (145) | 300 | 857.7, 84.7, 371.8 | 0 | wander 30 | - | - | **none**, 3.4 off |
| 0 | 3 | Giant Drackonack (145) | 300 | 820.6, 84.7, 476.6 | 0 | wander 30 | - | - | yes |
| 0 | 4 | Giant Drackonack (145) | 300 | 751.0, 84.7, 488.6 | 0 | wander 30 | - | - | yes |
| 0 | 5 | Drackonack (144) | 55 | 651.8, 84.7, 474.7 | 0 | wander 50 | - | - | yes |
| 0 | 6 | Drackonack (144) | 55 | 536.9, 84.7, 572.7 | 0 | wander 50 | - | - | yes |
| 0 | 7 | Drackonack (144) | 55 | 727.1, 84.7, 636.7 | 0 | wander 50 | - | - | yes |
| 1 | 8 | Drackonack (144) | 55 | 890.6, 84.7, 421.3 | 0 | wander 20 | - | - | yes |
| 1 | 9 | Drackonack (144) | 55 | 784.1, 84.7, 451.0 | 0 | wander 20 | - | - | yes |
| 1 | 10 | Giant Drackonack (145) | 300 | 857.7, 84.7, 371.8 | 0 | wander 30 | - | - | **none**, 3.4 off |
| 1 | 11 | Giant Drackonack (145) | 300 | 820.6, 84.7, 476.6 | 0 | wander 30 | - | - | yes |
| 1 | 12 | Giant Drackonack (145) | 300 | 751.0, 84.7, 488.6 | 0 | wander 30 | - | - | yes |

#### Pack 1074, Magic Skull crypt

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 2 | Dumb Skeleton (226) | 50 | 614.6, -42.2, 203.2 | 220 | hide 15 | 1 | 3 | yes |
| pack | 3 | Dumb Skeleton (226) | 50 | 599.1, -42.2, 221.4 | 176 | hide 15 | 1 | 4 | yes |
| pack | 4 | Dumb Skeleton (226) | 50 | 629.8, -42.2, 182.8 | 255 | hide 15 | 1 | 5 | yes |
| pack | 5 | Skeleton Fighter (227) | 75 | 688.1, -38.8, 306.9 | 220 | wander 40 | - | 6 | yes |
| pack | 6 | Dumb Skeleton (226) | 50 | 795.0, -34.1, 278.8 | 224 | hide 15 | - | 7 | yes |
| pack | 7 | Dumb Skeleton (226) | 50 | 770.2, -34.1, 384.4 | 224 | wander 10 | 8 | 8 | yes |
| pack | 8 | Skeleton Fighter (227) | 75 | 389.3, -26.4, 365.4 | 128 | hide 10 | - | 9 | yes |
| pack | 9 | Dumb Skeleton (226) | 50 | 475.3, -39.5, 300.1 | 41 | patrol 0 | - | 10 | yes |
| pack | 10 | Skeleton Fighter (227) | 75 | 678.4, -30.3, 404.8 | 131 | patrol 1 | - | 11 | yes |
| pack | 11 | Dumb Skeleton (226) | 50 | 607.2, -39.5, 450.9 | 98 | follows entity 10 | 0 | 12 | yes |
| pack | 12 | Dumb Skeleton (226) | 50 | 538.9, -35.4, 406.1 | 71 | follows entity 10 | 0 | 13 | yes |
| pack | 13 | Dumb Skeleton (226) | 50 | 734.4, -26.1, 346.4 | 45 | hide 1 | 8 | 14 | yes |
| pack | 14 | Dumb Skeleton (226) | 50 | - | 168 | reserved | - | 31 | no home |
| pack | 15 | Dumb Skeleton (226) | 50 | - | 224 | reserved | - | 32 | no home |
| pack | 16 | Dumb Skeleton (226) | 50 | - | 221 | reserved | 2 | 33 | no home |
| pack | 17 | Dumb Skeleton (226) | 50 | - | 36 | reserved | 2 | 34 | no home |
| pack | 18 | Skeleton Fighter (227) | 75 | - | 309 | reserved | 3 | 35 | no home |
| pack | 19 | Skeleton Fighter (227) | 75 | - | 77 | reserved | 3 | 36 | no home |
| pack | 20 | Dumb Skeleton (226) | 50 | - | 220 | reserved | 10 | 37 | no home |
| pack | 21 | Dumb Skeleton (226) | 50 | - | 224 | reserved | - | 38 | no home |
| 0 | 0 | Skeleton Wizard (225) | 100 | 595.3, -39.5, 313.9 | 141 | sentry | - | - | yes |
| 1 | 1 | Skeleton Wizard (225) | 100 | 595.3, -39.5, 313.9 | 140 | sentry | - | 0 | yes |

**Eight objects hold the eight reserved skeletons.** Breaking one brings a skeleton at its place, facing as the object faces. Six give a Dumb Skeleton: (438.7, 190.6), (543.6, 86.5), (768.2, 270.1), (733.0, 252.4), (718.8, 387.3), (365.9, 364.4); two a Skeleton Fighter: (790.2, 384.8), (753.1, 387.3). Which record comes depends on the order of breaking, not on the place: always the first of its kind that is still in store (SPEC-0029, Behavior 31). With six of the pack's own already in play, nothing comes out, and that chance is lost.

#### Pack 934, Farm Road, the fields

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4 | 6 | Crokabek (136) | 25 | -1081.8, 58.5, 1211.5 | 195 | hide 50 | - | 0 | yes |
| 4 | 7 | Crokabek (136) | 25 | -1067.5, 58.5, 1179.7 | 17 | hide 50 | - | 1 | yes |
| 4 | 8 | Crokabek (136) | 25 | -1048.7, 60.9, 1186.6 | 293 | wander 0 | - | 2 | yes |
| 6 | 10 | Flower Monster (149) | 16 | -1231.4, 58.6, 959.1 | 346 | hide 70 | - | 0 | yes |
| 6 | 11 | Spore Monster (221) | 35 | -1269.2, 49.3, 964.3 | 20 | sentry | - | 1 | yes |
| 6 | 12 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 13 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 14 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 15 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 16 | Flower Monster (149) | 16 | - | 90 | reserved | - | - | no home |
| 6 | 17 | Flower Monster (149) | 16 | -1228.8, 60.3, 1007.8 | 356 | wander 50 | - | 2 | yes |
| 6 | 18 | Flower Monster (149) | 16 | -1210.2, 58.6, 1006.0 | 311 | hide 60 | - | 3 | yes |
| 6 | 19 | Flower Monster (149) | 16 | -1226.2, 58.6, 988.9 | 330 | hide 60 | - | 4 | yes |
| 6 | 20 | Flower Monster (149) | 16 | -1243.7, 53.2, 954.7 | 2 | hide 70 | - | 5 | yes |

#### Pack 947, Root cellar

| Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Spyder (234) | 25 | 14.0, 3.9, 9.5 | 95 | wander 26 | - | 0 | yes |
| 0 | 1 | Spyder (234) | 25 | -38.8, 2.4, 74.9 | 176 | sentry | - | 1 | yes |
| 0 | 2 | Poison Spyder (235) | 16 | -70.9, 3.0, 49.2 | 146 | wander 15 | - | 2 | yes |
| 0 | 3 | Giant Spyder (236) | 150 | -51.3, -0.1, 78.7 | 228 | sentry | - | 3 | yes |
| pack | 9 | Spyder (234) | 25 | - | 125 | reserved | - | - | no home |
| pack | 10 | Spyder (234) | 25 | - | 125 | reserved | - | - | no home |
| pack | 11 | Spyder (234) | 25 | - | 359 | reserved | - | - | no home |

**Two objects of the cellar each let out one Spyder when they are broken:** at (-5.4, -28.7) and (-31.4, -108.8). The third reserved Spyder stays in store. They are there also after 375, when set 0 is no longer loaded.

#### Packs 1156 and 1159, side rooms of the castle, only with 30 on

| Pack | Set | Entity | Kind (row) | HP | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1156 | 0 | 0 | Grunt (183) | 50 | 49.3, -114.4, -93.4 | 0 | wander 50 | - | - | yes |
| 1159 | 1 | 1 | Grunt (187) | 50 | -70.9, -128.1, -98.3 | 0 | idle | - | - | **none**, the pack has no flying mesh |

**Arena casts.** 1176 has five fighter records, entities 12 to 16, all at (205.6, 27.9, 322.5), yaw 249, hide 40. One bout uses one of them: SPEC-0059, section 8, and SPEC-0063. **Bosses and scene figures** are not in the tables: Juppie Monster (1217, entity 7, at (4.3, 25.9); a second record of him, entity 8, belongs to Act 3), Ixi Chieftain (800, entity 9, at (513.6, 2411.9)), Gnarfas and the five Gelert Assassins (985), the Darkest Faerie and her guard (1098 set 9, 1174).

**Harmless creatures that carry the "hostile" mark on the disc.** They have a hostile class but no attack, and must not be counted, targeted by an alarm or given a health bar fight:

| Pack | Set, entity | What |
| --- | --- | --- |
| 909 | sets 0, 1, 2: 5 to 7, 11 to 13, 14 to 16 | Whinnies |
| 1066 | pack: four small creatures and petpet 24 | life of the plain |
| 1163 | set 0: 1 to 5 | Miamice |
| 1056 | pack: 3; dummies 4, 7, 8, 9, 14 | creature; training dummies, which cannot be damaged |
| 934 | pack: 45 | petpet |
| 706 | sets 1, 2: one each | petpet |
| 800 | set 1: creature; set 2: 4 | creature, petpet |
| 822 | sets 0, 1, 2: 9, 12, 15, at (-156.4, 2364.4) | petpet |
| 1230 | pack: 0 | petpet |
| 714 | pack: one | creature |

### F3. Which set, when

One slot holds one set; loading another set into it takes the first away. "Else" is the last row. All these tests run once, in a thread that starts with the pack, so enemies come some ticks after the picture. "At once" marks a set that the script loads later, in play. Loading a set does not mean that all of it stands there: at most six of one set are in play (F2). Exception: set 2 of 1056 is loaded without that rule, and its characters come only when the script calls them.

| Pack | Test, first that fits | Set |
| --- | --- | --- |
| 909 | Whinnies and flowers: SPEC-0070, part A, A3.3 | 0, 1 or 2 |
| 691 | 149, 148, 146 or 143 on: nobody (148 also sets 149); 126 on | 3 |
| | else, with the road scene | 0 |
| 1066 | 18 on | 1, nobody else |
| | 17 on | 0 and 5; 3 while 145 is off; 6 while 148 and 144 are off |
| | else (16) | 0, 3, 5 |
| 1184 | five boxes, one per region: before 82 | 0, 1, 3, 4, 5 |
| | with 82 on, before 83 | 9, 10, 11, 12, 13 |
| | while 512 on and 513 off: 2 for 1, 6 for 5, 14 for 13 | 2, 6, 14 |
| | always as well: before 82 set 7, or 8 with 512 on and 513 off; after it 15, or 16 | 7, 8, 15, 16 |
| 1225 | 82 on | 1 |
| | 81 on (set by the first load of 1217) | 0 |
| | else | nobody |
| 1217 | with the pack; the Juppie's set only while the fight is due (145 on, 82 off), read from the load on | pack, 0 |
| 1171, 1173 | with the pack | pack |
| 1023 | 10 on | 6 |
| | 127 on and 136 off | 0, the thief alone |
| | else | 2, six guardsmen |
| 1098 | 30 on | 9 and 0: a throne room scene and six Dark Knights |
| | else | people, F6 |
| 1056 | 30 on; not reached in play (F5) | 6, and the four of the pack are refused |
| | 191 on | 7 while 29 is off |
| | 26 on | 4 and 7 |
| | 24 on | 2, with 8 while 174 is off, else 7 |
| | 23 on | 1 and 7 |
| | else | 7, and 0 once 22 is on |
| 1163 | 31 or 11 on (Act 3) | 2 |
| | 30 on | 1, Faun alone |
| | else | 0, and 5 (Harlag) while 29 is off |
| 1152 | before 30 | 0, Malcom |
| 1156 | 30 on | 0, one Grunt |
| | else | nobody |
| 1159 | 30 on | 1, one Grunt |
| | else | 0, Kyle |
| 893 | 47 on (from the darkness) | 7: 16 Minions, and no Poison Spyder |
| | 490 on, 491 and 64 off | 9: five Poison Spyders with vials |
| | else | 10: five without |
| | Drackonacks, all the time, 47 or not: 394 and 395 off | 1 |
| | only 394 on | 2 |
| | both on | 3 |
| | only 395 on | **nobody**, see F14 |
| | Oliver while 193 is off | 8 |
| 842 | highest of 59 to 53: none or 53 | 0, the raid |
| | 54 | 1 |
| | 55 | 7, one child |
| | 56 | 3 |
| 800 | 56 on | 2 |
| | 55 on | 1 |
| | else | 0, 5 and 6 |
| 822 | upper, middle, lower box; before 55 | 0, 4, 8 |
| | 55 on | 1, 5, 9 |
| | 56 on | 2, 6, 10 |
| | at the start of the pack, before he has touched a box | the lower set (8, 9 or 10); the box he then touches replaces it |
| 809 | 54 on; 55 on; 56 on | 0; 1; 2 |
| | 54 off | nobody |
| 1122 | 30 on | 1 |
| | else | 2, four people |
| 1230 | 18 on | 2 |
| | else | 0 |
| 706 | 64 on | 2 |
| | 63 on | 1 |
| | else | 0, Brendel |
| 956 | 64 on | 8, three Archers |
| | else | 7: 5 Bone Throwers, 15 Bashers |
| | knights, at once by box: F6 | 5, 4, 3, 2; then 6 |
| 985, 1174 | with the pack, 1174 also set 0 | pack, 0 |
| 1083 | 0 by its three trapdoors; 1 always | 0, 1 |
| 714 | 394 and 395 off | 0 |
| | only 394 on | 1 |
| | 395 on | nobody |
| 1074 | with the pack; 481 on and 482 off | 1 |
| | else | 0 |
| 934 | flowers while 372 is off | 6 |
| | Crokabeks while 378 is off | 4 |
| 947 | 375 off | 0 |

**Enemies a fight of its own brings:**

- 800, at once: set 7, five Henchmen, when the Chieftain is at half health; all are emptied at his end.
- 1056, set 2: a Crokabek is called only with 174 on, 179 off and the flag of its own nest (625 to 629) off. Before that the five are there on the disc but refused.
- 1083, set 0: each of the three trapdoor triggers brings one of the three thieves. Nothing else does.
- 691: Sid and Drub are idle until the scene hands them over (part A, A7).

**What counts for the story**

| Pack | Who must die | What does not count |
| --- | --- | --- |
| 842 | seven: entities 0, 1, 2, 4, 6, 8, 9 | Spearmen 12 and 13 |
| 800 | Henchmen 10 and 11, then the Chieftain | the three of set 0, the five of set 7 |
| 947 | the Giant Spyder, entity 3 | the three small ones |
| 934, set 6 | the five placed Flower Monsters and the Spore Monster, and at that moment no flower called by it alive | - |
| 934, set 4 | all three Crokabeks | - |
| 956 | per cage its one guard (23, 24, 25, 26) and the lock | all others |
| 893 | nobody; only the fangs matter, dropped by 15 of the 18 Drackonacks of set 1 (not 16, 17, 19), by 8 of the 9 of set 2 (not 29) and by all three of set 3 | - |
| 714 | nobody; its Drackonacks drop no fangs and nothing else | - |
| everywhere else | nobody | - |

**After a death (High).** A kill leaves a mark, and a marked enemy is not brought again:

- **During the visit** the mark holds, also when its set is loaded anew. So an enemy killed in a region box of 1184 or 822 stays dead when the hero leaves the box and comes back; the ones he left alive stand at home again with full health.
- **After the visit** it depends on how the pack is left. A way out that replaces the whole load (the castle doors, the burrow and the nest, a scene) stores the marks of the packs in memory, and so does a save. Walking over into the next pack does not: once the pack has been thrown out of memory, all are alive again at the next visit.
- **A house, a shop or a side room of the castle** entered by its door leaves the place outside in memory with its marks: who was killed there is still dead when the hero comes out. Only the land between two places that was still in memory (such as 691) and the house itself are read again, and their marks are forgotten. Rule: SPEC-0006, Kill memory.
- **A mark belongs to one entity, not to a place.** Another set has its own entities and so its own marks. In 1184 the pick-up of a Growth Pod (513) and in 893 a new stage of the hunter (394, 395) change the sets, and all of the new set are alive, also where the hero has just killed.
- In 1184 only entering a box loads a set. Leaving one changes nothing by itself; entering the same box again loads its set anew.
- A movie that loads the pack anew in the middle of a visit forgets the kills made since the last time the marks were stored.
- The three skeleton rows rise whatever the mark says (SPEC-0038).
- A script's call for one enemy brings him back in spite of the mark: the trapdoor thieves of 1083 and the Crokabeks of the nests.

**Shared marks: a fault of the original that can cost the Magic Skull quest (High for the rule, Medium for how often it happens).** In six packs with characters of their own (1066, 893, 714, 934, 947, 1074) the mark of the pack's own characters is counted from 0, while the entity ids of the sets also begin at 0 (SPEC-0006, embedded entries). So a pack character and a set character share one mark. It matters in one place. In 1074 the Dumb Skeleton 2 shares the mark of the Wizard 0, and the Dumb Skeleton 3 the mark of the **Wizard 1, who alone drops the Magic Skull**. A skeleton sets its mark each time it falls, although it rises again. A Wizard who is already in play is not touched by that, but once he is let go beyond 280 (the entrance is 288 from him) he does not come back in this visit. And if the hero has felled Skeleton 3 and then **saves at the save point of the crypt**, the mark is kept, and at every later load Wizard 1 stays away: 482 can never come. This can happen before Morag's quest as well as during it. An exact copy keeps it; a kinder one gives the pack's own characters marks of their own.

#### F3.1 The village in the dark still has a few people

With 10 on, 1023 has set 6 (22 Archers and four Dark Knights) **and** three of its eight people boxes still work, with one slot instead of two:

| Box | Centre, radius | Who, in turn |
| --- | --- | --- |
| 32 | (193.0, 901.1), 159 | Tristan 91, Jervis 92, Corthos 93 |
| 33 | (446.5, 612.9), 132 | Rory 94, one fixed set |
| 34 | (-107.4, 629.6), 152 | Grizwuld 95, Wymond 96 |

They walk their rounds among the Archers, who ignore them, and they can be spoken to. Because there is one slot, a second box waits until the hero has left the first. The save point (-27.3, 609.3) lies in box 34, so Grizwuld or Wymond is met near it.

### F4. Waking and noticing

The rules are in SPEC-0069, part H, H3 and H4. Special in Act 1:

1. **Most enemies here are shown kinds.** Animals, plants, bandits, Ixi, Werelupes, skeletons, Spyders, Slorgs, Tentacles and Dark Knights are drawn and can be hit from the first tick, also while they "hide". For a flower or a skeleton, "hide w" only means: still, until the hero is nearer than w times the gait factor.
2. **Hidden kinds appear only from the darkness on:** Grunt, Archer, Brute, Artillery, in packs 1066, 1056, 893, 1230, 1023, 956, 1156 and 1159. Until then nothing in the act turns visible out of the air. (The spore and flower monsters come out of the ground, but are drawn.)
3. **Distances are flat** for "hide", in x and z only. A hero on a ledge above wakes them.
4. No enemy of the act has "hide 0": nobody depends on an alarm alone.
5. The gait factor is 0.7 for a standing hero, 0.75 for a slow walk, 1.5 for a walk and 1.75 for a run; so a running hero is seen from 1.75 times the distances of the first column.
6. Skeletons rise again: SPEC-0065. Their first death is no death for a counter.

| Kind (rows) | Attention | Near to far (edge x 1.0) | The same, hero standing (x 0.7) | Chance near, far | Half view angle | Through walls |
| --- | --- | --- | --- | --- | --- | --- |
| Crokabek, Mountain Crokabek (136, 137) | 50 | 10 to 60 | 7 to 42 | 80, 10 | 45 | no |
| Dark Knight (139) | 100 | 10 to 50 | 7 to 35 | 50, 40 | 22.5 | no |
| Drackonack, Giant (144, 145) | 75 | 3 to 50 | 2.1 to 35 | 65, 10 | 22.5 | no |
| Flower Monster (147), Poison (148) | 75 | 3.5 to 50 | 2.45 to 35 | 70, 10 | 45 | no |
| Flower Monster of the farm and fields (149) | 100 | 1 to 10 | 0.7 to 7 | 90, 10 | 45 | yes |
| Bandit, Sid (151) | 90 | 1 to 30 | 0.7 to 21 | 70, 5 | 45 | no |
| Thief, Drub (152) | 60 | 3 to 30 | 2.1 to 21 | 60, 10 | 22.5 | no |
| Darrick (153) | 75 | 10 to 60 | 7 to 42 | 75, 10 | 22.5 | no |
| Ixi Archer (156) | 100 | 5 to 60 | 3.5 to 42 | 80, 30 | 22.5 | yes |
| Ixi Henchman with a bow (157) | 100 | 5 to 100 | 3.5 to 70 | 90, 60 | 22.5 | no |
| Ixi Spearman (159) | 75 | 5 to 30 | 3.5 to 21 | 50, 10 | 45 | no |
| Ixi Henchman (160) | 85 | 5 to 40 | 3.5 to 28 | 70, 10 | 45 | no |
| Artillery (163) | 75 | 3.5 to 200 | 2.45 to 140 | 80, 30 | 22.5 | no |
| Brute (172) | 80 | 5 to 20 | 3.5 to 14 | 90, 10 | 22.5 | no |
| Grunt (183 to 188) | 90 | 0 to 20 | 0 to 14 | 98, 50 | 60 | no |
| Archer (190) | 90 | 5 to 80 | 3.5 to 56 | 98, 50 | 60 | yes |
| Archer (191 to 196) | 90 | 10 to 100 | 7 to 70 | 98, 50 | 60 | yes |
| Plant Monster (219) | 100 | 5 to 100 | 3.5 to 70 | 70, 25 | 22.5 | no |
| Plant Gunner (220) | 100 | 5 to 100 | 3.5 to 70 | 70, 25 | 22.5 | no |
| Spore Monster (221) | 100 | 5 to 120 | 3.5 to 84 | 70, 25 | 22.5 | no |
| Skeleton Wizard (225) | 100 | 10 to 120 | 7 to 84 | 50, 100 | 90 | no |
| Dumb Skeleton (226) | 65 | 3 to 5 | 2.1 to 3.5 | 50, 1 | 22.5 | no |
| Skeleton Fighter (227) | 80 | 3 to 5 | 2.1 to 3.5 | 75, 1 | 22.5 | no |
| Slorg (229) | 60 | 3 to 40 | 2.1 to 28 | 75, 10 | 45 | no |
| Spyder, Poison Spyder (234, 235) | 100 | 5 to 30 | 3.5 to 21 | 75, 25 | 45 | no |
| Giant Spyder (236) | 100 | 5 to 30 | 3.5 to 21 | 95, 40 | 45 | no |
| Tentacle (237, 239) | 100 | 5 to 40 | 3.5 to 28 | 90, 25 | 90 | no |
| Werelupe Basher (240) | 75 | 1 to 100 | 0.7 to 70 | 70, 10 | 22.5 | no |
| Bone Thrower (241) | 80 | 1 to 100 | 0.7 to 70 | 80, 30 | 22.5 | no |

A Dumb Skeleton that wanders sees the hero only at arm's length. Those of 1074 that "hide 15" come out at 15 without any roll.

### F5. Enemies without a mesh, and alarm groups

28 placed enemies have no walk mesh of their kind over their home. They keep this for life, because the mesh is chosen once, seen from above, and never again. What it means is in SPEC-0069, part H, H5: they have no route; a melee kind that starts to fight takes its steps toward negative x and negative z, an Archer stands and shoots.

| Pack | Set | Entities without a mesh | Kind | Nearest mesh edge |
| --- | --- | --- | --- | --- |
| 909 | 1 | 10 | Flower Monster | 0.4 |
| 1184 | 0 | 2 | Flower Monster | 12.5 |
| 1184 | 3 | 27 | Flower Monster | 8.4 |
| 1184 | 9 | 78 | Flower Monster | 12.5 |
| 1171 | pack | 17 | Slorg | 45.2 |
| 1056 | 6 | 30, 31, 32, 33 | Grunt | 18.4 to 90.7 |
| 1056 | 6 | 34, 35, 36, 37 | Archer | 19.1 to 129.7 |
| 893 | 7 | 44 | Archer | 26.0 |
| 893 | 7 | 53, 54, 56, 57 | Grunt | 21.8 to 73.4 |
| 1230 | 0 | 11, 12, 13 | Dumb Skeleton | 129.2 to 185.5 |
| 1230 | 2 | 39 | Grunt | 28.8 |
| 1230 | 2 | 43, 44, 45 | Dumb Skeleton | 129.2 to 185.5 |
| 714 | 0 | 2 | Giant Drackonack | 3.4 |
| 714 | 1 | 10 | Giant Drackonack | 3.4 |
| 1159 | 1 | 1 | Grunt | no flying mesh in the pack |

- **The Grunt of 1159** starts idle: it starts no fight by itself, and at rest a Grunt is not drawn. The room looks empty (Medium).
- **The courtyard at night (1056, set 6)** is the extreme case: all eight Minions are flyers and none of the flying meshes of the pack, which belong to the nests, lies over them. The four Archers shoot from the spot; the four Grunts drift away. **In play nobody meets them:** from 30 on both castle doors to the courtyard and the kitchen's door to it stay shut (part D, D2). Only a test start gets there.
- **Flower Monster 10 of the farm** stands 0.4 outside its mesh. It fights when the hero comes near, but does not follow.
- **The three Dumb Skeletons of 1230** stand on a ledge near (630, 42), far from every ground mesh. They come out at 5 and swing, and do not follow. When they take a step at all, it goes toward negative x and z (next line).
- The Giant Drackonack of the valley (714) is 3.4 outside.
- **For walkers as for flyers:** a walking step without a mesh goes toward negative x and negative z at 45 degrees, wherever the hero stands (SPEC-0069, part H, H5).

**Alarm groups.** A member that enters the fight calls every other member that is in play. A "hide" member comes out; any other must still pass the notice test itself (SPEC-0069, part H, H3, Path C). Groups with one member have no effect. The members of a group of 1230, set 2, and of 1023, set 6, can lie far apart; the distance does not matter, only that both are in play (among the nearest six of their set and within 280 of the hero).

| Pack | Set | Group | Members |
| --- | --- | --- | --- |
| 909 | 0 | 1 | Flower Monster 0 (hide 15), Flower Monster 1 (hide 15), Flower Monster 2 (hide 15), Flower Monster 3 (hide 15), Flower Monster 4 (hide 15) |
| 691 | 0 | 1 | Darrick the Blade 0 |
| 1066 | 1 | 1 | Archer 3, Archer 4, Artillery 5 |
| 1066 | 1 | 2 | Archer 6 |
| 1184 | 1 | 7 | Flower Monster 4 (hide 40) |
| 1184 | 2 | 7 | Flower Monster 15 (hide 40) |
| 1184 | 3 | 2 | Flower Monster 29 (hide 15), Flower Monster 30 (hide 15) |
| 1184 | 3 | 3 | Flower Monster 33 (hide 60), Flower Monster 39 (hide 60) |
| 1184 | 4 | 1 | Flower Monster 43 (hide 20), Flower Monster 44 (hide 20) |
| 1184 | 10 | 7 | Flower Monster 79 (hide 40) |
| 1184 | 11 | 2 | Flower Monster 83 (hide 15) |
| 1184 | 11 | 3 | Flower Monster 86 (hide 60), Flower Monster 88 (hide 60) |
| 1184 | 12 | 1 | Flower Monster 92 (hide 20), Flower Monster 93 (hide 20) |
| 1184 | 15 | 7 | Flower Monster 119 (hide 15), Flower Monster 120 (hide 15) |
| 1184 | 16 | 7 | Flower Monster 127 (hide 15), Flower Monster 128 (hide 15) |
| 1217 | pack | 2 | Tentacle 1 (hide 200), Tentacle 2 (hide 200) |
| 1225 | 0 | 3 | Flower Monster 0 (hide 10), Flower Monster 1 (hide 10) |
| 1171 | pack | 2 | Tentacle 6 (hide 1), Tentacle 7 (hide 40) |
| 1171 | pack | 3 | Tentacle 9 (hide 5) |
| 893 | 1 | 2 | Drackonack 18, Drackonack 22 |
| 893 | 2 | 2 | Giant Drackonack 29, Drackonack 32 |
| 893 | 9 | 6 | Poison Spyder 60, Poison Spyder 61 (hide 2), Poison Spyder 62 (hide 2), Poison Spyder 63 (hide 2), Poison Spyder 64 (hide 2) |
| 893 | 10 | 6 | Poison Spyder 65, Poison Spyder 66 (hide 2), Poison Spyder 67 (hide 2), Poison Spyder 68 (hide 2), Poison Spyder 69 (hide 2) |
| 842 | 0 | 1 | Ixi Spearman 4, Ixi Spearman 6, Ixi Spearman 8, Ixi Archer 9 |
| 842 | 0 | 0 | Ixi Spearman 12, Ixi Spearman 13 |
| 800 | 6 | 1 | Ixi Henchman 10, Ixi Henchman 11 |
| 822 | 0 | 7 | Ixi Spearman 4, Ixi Archer 5 |
| 822 | 0 | 8 | Ixi Archer 6, Ixi Spearman 7 |
| 822 | 4 | 5 | Ixi Spearman 27, Ixi Spearman 28, Ixi Archer 29 |
| 822 | 8 | 1 | Ixi Archer 38 |
| 822 | 8 | 2 | Ixi Spearman 40, Ixi Archer 41, Ixi Spearman 42, Ixi Spearman 43 |
| 822 | 8 | 3 | Ixi Archer 44, Ixi Archer 45 |
| 822 | 8 | 4 | Ixi Spearman 46, Ixi Archer 47 |
| 1230 | 0 | 2 | Thief 7 (hide 15), Bandit 8 (hide 15) |
| 1230 | 0 | 5 | Dumb Skeleton 11 (hide 5), Dumb Skeleton 12 (hide 5), Dumb Skeleton 13 (hide 5) |
| 1230 | 2 | 1 | Archer 28 (hide 15), Archer 29 (hide 15), Grunt 30 (hide 15) |
| 1230 | 2 | 2 | Grunt 31, Grunt 32 (hide 10), Archer 33 (hide 10) |
| 1230 | 2 | 3 | Grunt 34, Archer 35 (hide 20), Grunt 36 (hide 20) |
| 1230 | 2 | 4 | Grunt 37 (hide 20), Grunt 38 |
| 1230 | 2 | 5 | Dumb Skeleton 43 (hide 5), Dumb Skeleton 44 (hide 5), Dumb Skeleton 45 (hide 5) |
| 1023 | 6 | 4 | Archer 31, Archer 32, Archer 33 |
| 1023 | 6 | 3 | Archer 34 |
| 1023 | 6 | 2 | Archer 35, Archer 51, Archer 52 (hide 30), Dark Knight 53 |
| 1023 | 6 | 5 | Archer 36, Archer 37, Archer 38 |
| 1023 | 6 | 7 | Archer 39, Dark Knight 40, Archer 41 |
| 1023 | 6 | 8 | Archer 42, Archer 43, Dark Knight 44 |
| 1023 | 6 | 10 | Archer 45, Archer 46 (hide 30), Archer 47 (hide 15) |
| 1023 | 6 | 9 | Archer 48, Archer 49 (hide 1), Dark Knight 50 |
| 1023 | 6 | 1 | Archer 54, Archer 55, Archer 56 |
| 1083 | 0 | 3 | Thief 0 (hide 120), Bandit 1 (hide 120), Thief 2 (hide 120) |
| 1083 | 1 | 1 | Drackonack 3 (hide 15), Drackonack 4 (hide 15), Drackonack 5 (hide 10) |
| 1083 | 1 | 6 | Thief 7, Thief 8, Thief 9 |
| 1083 | 1 | 5 | Thief 11, Bandit 12 |
| 1083 | 1 | 4 | Bandit 13, Bandit 14 |
| 1074 | pack | 1 | Dumb Skeleton 2 (hide 15), Dumb Skeleton 3 (hide 15), Dumb Skeleton 4 (hide 15) |
| 1074 | pack | 8 | Dumb Skeleton 7, Dumb Skeleton 13 (hide 1) |
| 1074 | pack | 0 | Dumb Skeleton 11, Dumb Skeleton 12 |
| 1074 | pack | 2 | Dumb Skeleton 16 (reserved), Dumb Skeleton 17 (reserved) |
| 1074 | pack | 3 | Skeleton Fighter 18 (reserved), Skeleton Fighter 19 (reserved) |
| 1074 | pack | 10 | Dumb Skeleton 20 (reserved) |

### F6. People and what they say

Talk rules: SPEC-0022, Conversations (talk start and end), and Speaker name and colour. All talk here is by Square near the person, unless "by itself" is said. Counters for "in turn" start afresh at every load of the pack. Some lines give an item or coins by themselves, without a word about it here: Peter's first line in 934 a Bagguss, Boggs' line 157 a Chokato, Tessa's line 185 a Four-Leaf Clover, Tourin's line 31 350 NP, Gamon's line 28 a Spyder Juice Elixir and 500 NP. The full list is in SPEC-0021, "Other gifts in shown lines".

#### F6.1 Farm, road and plains

**909, 951, 691:** part A, sections A3.3, A3.4, A5.3 and A7. For later visits: with 150 on Lucy says 133 to 135, with 193 Mum 18 to 20, Dad 77 to 79 and Lucy 130 to 132, with 202 Mum 15 to 17, Dad 74 to 76, Lucy 127 to 129, and with 216 Mum 12 to 14, Dad 71 to 73, Lucy 124 to 126, each in turn.

**1066, Meridell Outskirts**

| Person | Place, start | Test | Lines |
| --- | --- | --- | --- |
| Brendel 16, set 3 | (-674.7, 670.8), walks path 4 | 143 on | 14, 15, 16 in turn |
| | | 127 on | 17, 18, 19 in turn |
| | | else | 20, then 21 and 22 in turn |
| Tourin 18, set 5 | (-775.3, 801.7), walks path 6 | 414 on | 26 |
| | | 410 on, love letters (item 21) held | 27, takes them, sets 414 |
| | | 410 on | 28, 29, 30 in turn |
| | | 409 on, Golden Rose (item 13) held | 31, sets 410; **he does not take the rose**, it stays in the bag |
| | | 409 on | 32, 33, 34 in turn |
| | | else | 35, sets 409 |
| Old Knight 19, set 6 | (-650.0, 680.4), yaw 150, stands | - | 0, then 1, 2, 3 in turn; the first sets 144 |

By itself: while 145 is off, trigger 3 before the woods says 4 or 5 by chance (6 or 7 once 143 is on) and walks the hero back. Signs, "Examine": 10, 11, 12.

**696:** sign line 3; line 4 by itself at trigger 0 while 137 is off.

**934, side quests.** Boxes bring the people: 0 Tessa (-1309.9, 1099.6) and Luke (-1258.0, 1108.9); 1 Addison (-1224.2, 1390.2) and Peter (-1241.5, 1355.7); 2 Boggs near (-1084.0, 1256.7), or near (-1093.2, 1323.7) while 2 is on and 145 off. Claire is always there, near (-1402.5, 1302.5).

| Person | First talk, sets | While it runs | Done, sets | After |
| --- | --- | --- | --- | --- |
| Tessa | 181, 371 | 182 to 184 | 185, 373 (372: F3) | 186 to 188, with 137 on 189 to 191 |
| Addison | 126, 374 | 127 to 129 | 130, 376 (375 is set in the cellar) | 131, 132, with 137 on 133 to 135 |
| Boggs | 153, 377 | 154 to 156 | 157, 379 (378 is set by the last Crokabek) | 158 to 160, with 137 on 161 |

From flag 2 on the quests are no longer spoken of; the lines follow the story, the highest stage that is on, each in turn:

| Person | 2 | 145 | 147 | 3 | 193 | 202 |
| --- | --- | --- | --- | --- | --- | --- |
| Tessa | 192, 193 | - | 194 to 196 | 197 to 199 | 200, 201 | 202, 203 |
| Addison | 136 to 138 | - | 139 to 141 | 142, 143 | 144, 145 | 146, 147 |
| Boggs | 162 to 164 | 165 to 167 | 168, 169 | 170 to 172 | 173, 174 | 175, 176 |

Luke speaks 62 to 81, Peter 92 to 114, Claire 0 to 17; her hiding game: SPEC-0059, section 6. Signs 208 to 210; the cellar door says 207 while 374 is off; once per load line 214 below 20 percent health.

#### F6.2 Meridell Village by day, 1023

**Guardsmen, set 2:** Darol (18.9, 603.1) and Conely (18.4, 615.3) stand on either side of the castle door; Ulfric, Hector, Henkel and Wade walk paths 0 to 3. They have three lines per stage (202, 193, 150, 7) like the villagers.

**Villagers come by box.** Two slots, so at most two boxes are filled at once; a box gives its slot back when the hero leaves it. A box with several sets shows them one after the other: it starts with a random one, all of the set walk their path once, are taken away one by one at its end, and then the next set comes, but never while a talk is open.

| Box | Centre, radius | Sets |
| --- | --- | --- |
| 27 | (177.8, 349.2), 228 | 11: Hawker Gamzan (99.3, 366.5) and Shanra (176.6, 372.2), who stand |
| 28 | (200.3, 959.4), 279 | 20: Sir Ignatius, Sir Ebard, who walk |
| 29 | (492.9, 608.2), 248 | 15: Rory (392.4, 697.7) and Vonkar. While 136 is on and 137 off instead 16: Old Knight (370.6, 591.1) and Rory |
| 30 | (-108.7, 629.6), 238 | 7: Sir Aldwin, Sir Luthor, who walk |
| 31 | (176.4, 344.2), 154 | in turn 12 Miriam, Master Gryth; 13 Ella, Gram; 14 Sammy |
| 32 | (193.0, 901.1), 159 | in turn 21 Tristan, Jervis; 22 Kendel, Isolde; 23 Tristan, Corthos |
| 33 | (446.5, 612.9), 132 | in turn 17 Estrid, Guntur; 18 Estrid, Otho; 19 Guff, Paunch |
| 34 | (-107.4, 629.6), 152 | in turn 8 Wymond, Bermund; 9 Bermund, Grizwuld; 10 Alexandra, Sally |

**What a villager says.** Asked in this order: (1) a roll of 1 to 6 below the number of arena flags (381 to 385) that are on: the arena line of the highest one; (2) with 480 on, 1 in 3: a line about the wheel; (3) by the highest of 202, 193, 150, 7: three lines in turn. **Before 7 most have nothing to say:** the talk starts no box.

First line of each block of lines: Miriam 217, Master Gryth 702, Ella 84, Gram 107, Sammy 246, Guff 130, Paunch 188, Kendel 159, Darol 336, Conely 310, Ulfric 408, Hector 362, Henkel 385, Wade 431, Sir Aldwin 454, Sir Luthor 523, Sir Ignatius 500, Sir Ebard 477, Alexandra 546, Bermund 569, Corthos 598, Estrid 650, Grizwuld 673, Guntur 725, Isolde 748, Jervis 800, Otho 858, Tristan 929, Vonkar 958, Wymond 987. 

All blocks are built alike. Counted from the first line F of the person:

| When | Lines |
| --- | --- |
| arena, highest win 1, 2, 3 | F, F + 1, F + 2. F itself is never heard: with one win the roll cannot succeed |
| arena, highest win 4; 5 | F + 3, F + 4 in turn; F + 5 to F + 7 in turn |
| wheel | F + 8 to F + 10 in turn |
| stage 7; 150; 193; 202 | three in turn from F + 11; F + 14; F + 17; F + 20 |
| the same for Darol and Conely | from F + 11; F + 17; F + 20; F + 23 |

**Two guardsmen speak of the sword.** While 138 is on and 141 off, Darol says 350 to 352 and Conely 324 to 326 in turn, whatever the arena or the wheel would give. The first line of either sets 644.

**In the dark** (216 on) the villagers of F3.1 have three lines of their own in turn, asked before the stages: Tristan 952 to 954, Jervis 823 to 825, Corthos 621 to 623, Grizwuld 696 to 698, Wymond 1010 to 1012, Rory 887 to 889.

Sowter's street record (entity 90, set 24) is on the disc with lines 272 to 300, but nothing loads it: he is met only in his shop.

**Special people**

| Person | Lines |
| --- | --- |
| Old Knight 74 | 0, 1, 2 in turn |
| Rory, maps | with 216 on 887 to 889; else he offers the first map not held of 13, 14, 24, 28, 46 (200 NP each) and 16 (300): bought 897, not enough 898, refused 899, nothing left 896 |
| Gamzan, wheel | greets 1016 to 1021, talk 1023 to 1025; wheel at trigger 36: 15 NP, question 1026, too poor 1042, prizes 20, 40, 60, 80, 160; again 1027 to 1030, fifth win 1031, cash out 1033 to 1036, lost 1037 to 1041 (SPEC-0059, section 2) |
| Shanra, arena | asks 37 to 43, yes 46 to 51, no 52 to 57, won 58 to 63 (sets 381 to 385), lost 64 to 68 (sets 380) (SPEC-0059, section 8). While the chase runs (127 on, 136 off) she asks as usual, but after a yes line 83 follows and no bout |

Wheel and arena greeting exist only while 64 and 11 are off.

**Doors.** Food, potion, curio, armour, smith and magic house: line 5 before 136, then "Enter"; they test nothing else, so they open in the dark village too. Recruiting house and tavern: line 5 before 136, line 3 with 10 on. Thieves' Guild: "Enter", but line 3 all through Act 1. Castle: "Enter"; a press opens it with 150 on and 11 off, else line 23. All of them need Square, also for a refusal.

#### F6.3 The village shops and houses

Greeting by itself, once per load; then talk by Square. Each greeting has a pair of lines, but the counter starts afresh at every load, so **only the first of the pair is ever heard**; with Inga only the second, because her greeting runs twice at once (part B, B9.1). Rows are asked from the left.

| Pack, keeper | Greeting pair by flag | Talk by flag |
| --- | --- | --- |
| 1131 Inga | 216: 2, 3; 202: 4, 5; 150: 6, 7; else 8, 9 | 216: 23 to 25; 202: 26 to 28; 150: 29 to 31; else 32 to 34 |
| 1133 Rognus | 216: 2, 3; 202: 4, 5; 150: 6, 7; 141: 8, 9; 139: 10, 11; else 12, 13 | 216: 22 to 24; 202: 25 to 27; 150: 28 to 30; 141: 31 to 33; 138: below; else 39 to 41 |
| 1136 Gamon | 216: 2, 3; 491 on, 492 off: 4; 490 on, 491 off: 5, 6; 202: 7, 8; 150: 9, 10; 7: 11, 12 | 216: 16 to 18; 492: 19 to 21 by 202, 22 to 24 by 150, 25 to 27 by 7; 491 on: 28, takes five vials (item 70), sets 492; 490: 29 to 31; else 32, sets 490 |
| 1140 Morag | 216: 1, 2; 481 on, 483 off: 3, 4; 202: 5, 6; 150: 7, 8; 7: 9, 10 | 499: 16 to 18; 216: 19 to 21; 483: 22 to 24, 25 to 27, 28 to 30 by stage; 481 with the skull (item 69): 31, sets 483; 481: 32 to 34; else 35, sets 481 |
| 1143 Angus | 216: 2, 3; 386 on, 387 off: 4, 5; 202: 6, 7; 150: 8, 9; 7: 10, 11 | 216: 15 to 17; 387: 18 to 20, 21 to 23, 24 to 26 by stage; 386 with the flower (item 2): 27, sets 387; 386: 28 to 30; else 31, sets 386 |
| 1172 Sowter | 216: 2, 3; 202: 4, 5; 150: 6, 7; 7: 8, 9 | 216: 13 to 15; 136 on: 202: 16 to 18, 193: 19 to 21, 150: 22 to 24, else 25 to 27; 136 off: 28 |

**Rognus and the sword** (138 on, 141 off): he counts items 40 to 43. Four: line 34, gives the sword (item 60), sets 141. Three: 35. Two: 36. One: 37. None: 38.

**Morag is mute in the dark.** With 10 on, the pack loads a second record of her, but the talk is tied to the first one. She stands there, sells, and does not answer.

**1148, recruiting house** (Yavik entity 0, Kendrick 1, Tark 3; Korvin 2 in set 0 waits for flag 496, which nothing in the game sets, so he never comes)

| Person | Test, first that fits | Lines and effects |
| --- | --- | --- |
| Kendrick | 202; 151; 150 | 8 to 10; 12 to 14; 15 to 17 |
| | 143, signed letter (item 0) held | 18; 150, 142, 3 and 8 on, takes it, gives the Regulation Chainmail (120) |
| | 143 | 19 to 21 |
| | 142, Signed Sponsorship Paper (38) held | 22; 143, 17 and 2 on |
| | 142 | 23 to 25 |
| | 138 | 26 to 28 |
| | 137, Wooden Shield (106) held | 29; 138 on, gives the unsigned Sponsorship Paper (39) |
| | 137 | 30 to 32 |
| | else, shield held already | 34; 137 and 138 on, gives 39, takes the package (32) |
| | else | 33; 137 on, takes the package |
| Yavik | 202; 150; 139 | 49 to 51; 55 to 57; 58 |
| | else | 59 |
| Tark | 140 on | 35 to 37 |
| | 139 off | 38 to 40 |
| | first talk after it, later ones | 41; 42 |
| | question 43: Yes with 100 NP | 44, takes 100, gives the hilt (42), 140 and 644 on |
| | Yes with less | 45 |
| | No, then question 46: Yes | 47, takes the sword worn (98 or 99), gives the hilt, 140 and 644 on; then Yavik says 60, 61, 62 and gives the same sword back |
| | No again | 48 |

**1150, tavern** (Pat 0, Bert 1, Dumpus 2, Tina 3; Torak 4 in set 0 until 142, chosen at the load only)

- Torak: 8 before 138; first talk with it 0, sets 139; then 1 to 3; with the Man-at-Arms Sword (60) 4, takes 60 and 39, gives the Signed Sponsorship Paper (38), sets 142; after it 5 to 7. He stays until the hero leaves the house.
- The four guests have six blocks of three lines each, chosen by none, 138, 142, 150, 193, 202: Pat from 20, Bert from 49, Dumpus from 78, Tina from 107. Before the block: the arena roll and the 1 in 3 wheel line of F6.2.

#### F6.4 Meridell Castle

Stages are the highest of 31 to 21. 21 comes with the first load of 1098, which also sets 151.

**1098. Five boxes choose the sets** for the hall, the guests and the guards. Guards, set 19, are always there: Henry (46.0, 78.7) on path 13, Korbin (0, 49.2), Oliver (63.7, 27.9), Laertes (76.6, 27.9), Eogan (-70.1, 31.0), Lady Leonarda, who wanders, and Chamberlain Lazlo (0, -95.6) on the balcony. Who stands there at which stage is told step by step in part D, D3.2.

| Box | Hall set | Guest set |
| --- | --- | --- |
| 13 | 4, Squire Grayson, at stages 21, 27, 28, 29 | nobody |
| 11 | 2: Earwobble, Tailwag, Fatbat, Adelheit | 13, Gottard |
| 12 | 3, Eggbert | nobody |
| 14 | 6, King Skarl; at stage 28 before 204 set 8: Skarl, Harlag, Rufus, Ebard | first that fits: 15 the Old Knight (1.1, -72.5) (205 on and 206 off; or stage 27, 195 on, 196 off); 12 Torak at stage 28; 11 Torak at stage 21 or stage 27 before 194; else 16 Lady Anabel; nobody at stage 25 |
| 15 | left as it is | nobody |

At night (30 on) none of these: set 0, set 9 and death that leads back to the castle. Set 21, Lady Prunella's charm at (-105, -105), is there only when the pack is loaded with 501 on, the charm not held, 503 and 504 off and 30 and 31 off.

| Person | Lines |
| --- | --- |
| Torak 35, 36 | 14 first, sets 152 and 151; then 11 to 13; with 193: scene 19 to 23, sets 194; then 8 to 10; stage 28: 7, sets 202; then 6, 5, 4 |
| Harlag 23, 33 | 200 on: 202 to 204; 195: 196 to 198; 194: scene 24 to 29, sets 195; else 199 to 201 |
| Old Knight 39 | scene 30 to 41, sets 196; then 0 to 2; with 205 on and 206 off line 3, sets 206 |
| Lazlo 49 | 29: 63 to 65; 28: 66; 27: 67 to 69; 24 with 634: 179 on 70 to 72, sets 180 and 185; 174 on 73 to 75; else 76, sets 174; else 77 to 79 |
| Chef Henry 34 | 29: 80 to 82; 28: 83; 27: 84 to 86; else 87 to 89 (90 to 96 need stage 25, which never comes) |
| Knights | Cadmere 21: 204 on 52 (with 503) or 53; 203 on 54; else 55. Lawrence 20: 56 (with 504) or 57; 58; 59. Rufus 24: 204 on 60; 203 on 61; else 62. Ebard 25: 385 while 203 is off |
| Others, by stage 29: three, 28: one, 27: three, 26 to 23: with 153 on 1 in 3 one line for the stage, else three in turn | Korbin from 97, Eogan 115, Henry 133, Laertes 151, Oliver 169, Adelheit 205, Anabel 223, Cormac 241, Darius 259, Leonarda 277, Eggbert 295, Gottard 313, Quintin 349, Grayson 367 to 382, Skarl 187 to 195 |

Line 51 at trigger 1, line 18 at levers that do not work yet.

**1121 and 1122, the stair and the King's chambers.** Tor can walk up here from his first visit to the castle on, as long as the castle is open. No flag, door or wall stops him (High for the script; Medium-High for the way, computed). From the upper floor of the hall he goes to the foot of the long stair at (-43.8, -107.9, 22), facing -z; 1121 is one ramp without a script, up to (-42, -68, -91), and there 1122 begins on foot. Past z -38 on the ramp 1122 takes the place of the hall in memory, so the hall starts anew when he comes down. The place itself: three floors, stairs and doors as in the Act 3 guide (SPEC-0071, part F, F4). In this act:

- **Both inner doors are shut for the whole act**, the north door of the middle hall (object 1) and the west door (object 4), each at its start pose. So he sees the low floor and the hall of the middle floor (y -47.6), but not the guard room and not the top floor. The King's key and a flag for opening the door exist on the disc, but nothing asks for them.
- By day (30 off) set 2 stands there, four people, each with a talk. With 30 on they are gone and three enemies walk the low floor (F2).

| Person | Place, facing | 29 on, in turn | 28 on | 27 on, in turn | 24 on, in turn | else, in turn |
| --- | --- | --- | --- | --- | --- | --- |
| Sir Njall 10, guards the north door | (0.2, -45.4, -118.3), 0, stands | 1 to 3 | 4 | 5 to 7 | as "else" | 8 to 10 |
| Lady Caitriona 7 | from (-8.0, -169.5) on path 2, low floor | 11 to 13 | 14 | as 24 | 15 to 17 | 18 to 20 |
| Lord Edric 8 | from (16.8, -175.9) on path 3, low floor | 21 to 23 | 24 | as 24 | 25 to 27 | 28 to 30 |
| Servant Kolfinna 9 | from (-11.2, -203.3) on path 4, low floor | 31 to 33 | 34 | as 24 | 35 to 37 | 38 to 40 |

The first that fits from left to right decides; a change of column starts again at its first line. The lady and the lord quarrel through the wall at first and are in love by 29. Njall never lets Tor in. No talk sets a flag. Meshes on every tick: 7 has 2, 8 has 3, 9 has 4; Njall has none given. Two chests stand open to him here (F8), one of them with Map 20. No save point.

**1056, courtyard**

| Person | Lines |
| --- | --- |
| Lady Prunella 0, path 0 | 204 on: by who has the charm 143, 144, 145; 503: 146 to 148; 504: 149 to 151; 501: 152 to 154; 179: 155, sets 501; 174: 156 to 158; else 159 to 161 |
| Jarvesund 1, Jarvesald 2 | 162 to 173 and 174 to 185 |
| Lawrence 38, 41 | 104 to 128; takes the charm: 503 and 505 |
| Cadmere 39, 42 | 79 to 103; takes the charm: 504 and 505 |
| Rufus 40, 43 | 129 to 142 |
| Torak and Grayson | lessons: part D, D5 |

The five nests are cleaned by breaking them; each sets one of 175 to 179 in order and says 72 to 76. Once each: 77 at trigger 0, 78 at trigger 1.

**1163, kitchen and storeroom.** Faun: stage 30: 0; 160: 1 to 3; 158: 4; 156: 5 to 7; with 632 on 8, starts the hunt, sets 156; else 9 to 11. A caught Miamouse says 43 to 46 by the number left, the fifth sets 158 and 23. The hunt starts again on a return with 156 on and 158 off. Harlag 15 (set 5, gone at stage 29), first that fits: 200: 85, 86 in turn; 195: 84 to 86; 194: scene 21 to 26, sets 195; else 87 to 89.

| Others of 1163 | 29, in turn | 28 | 27, in turn | 26 / 24 / 23 / 22 and 21, 1 in 3 with 153 on | else with 153 on | 153 off |
| --- | --- | --- | --- | --- | --- | --- |
| Lord Cormac 6 | 111 to 113 | 114 | 115 to 117 | 118 / 119 / 120 / 121 | 122 to 124 | 125 to 127 |
| Chef Henry 7 | 49 to 51 | 52 | 53 to 55 | - | 56 to 58 | 56 to 58 |
| Lord Darius 8 | 129 to 131 | 132 | 133 to 135 | 136 / 137 / 138 / 139 | 140 to 142 | 143 to 145 |
| Servant Quintin 9 | 147 to 149 | 150 | 151 to 153 | 154 / 155 / 156 / 157 | 158 to 160 | 161 to 163 |

**1152, Malcom:** stage 29: 1 to 3; 28: 4; 27: 5 to 7; 23 with 633: 14, sets 162, then 11 to 13, after 167 8 to 10; else 15 to 17. **1173, Valrigard:** 4 to 8 in turn; the lever answers 0 unless 162 is on and 167 off. **1171:** no person; lines 0 to 4 on entering count the clogs left, 5 to 9 when one is cleared. **1159, Kyle** stands there without talk; from 30 on he is gone and one Grunt is there. **1156** has nobody by day and one Grunt from 30 on (F2).

#### F6.5 Ridge, Cogham, camp

**893.** Douglas (756.4, 836.6): first 22, sets 389; then 19 to 21. With fangs (item 8) he takes all and adds them to a total of at most 40; the reward counts the fangs given now. **Each fang picked up counts two in the bag** (F8), so five felled Drackonacks already make 10:

| New total | Lines, flag | Reward |
| --- | --- | --- |
| below 10 | 10, 11; 390 | 100 NP a fang |
| 10 to 14 | 9, 13; 391 | 100 NP a fang |
| 15 to 24 | 8, 12; 392 | 50 NP a fang (two of 25) |
| 25 to 39 | 7, 14; 394 | none; fewer Drackonacks at once |
| 40 | 6, 15; 395 | none; fewer again at once |

Afterwards 24 with 392, 16 to 18 with 394 or 395. Oliver (308.7, 1140.0), while 193 is off: 62 to 64, with 150 on 65 to 67; behind him trigger 5 says 59 and walks the hero back. Signs 60, 61. The shut door at trigger 1: "Open", line 58 while 405 is off.

**842, Cogham**

| State | Who | Lines |
| --- | --- | --- |
| raid (none, 53) | set 0; Rose 3, Gershwin 5 and Giovanni 7 run their paths with a Spearman behind each; Stanley 10, Tadd 11 | each has one line, below |
| after the last raider | scene 198, 199; sets 54 and 198; set 1 at once | - |
| 54 | set 1: Tadd 14, Ruffie 15 behind him, Gershwin 16, Rose 17, Stanley 18, Mayor Jurgin 19 at (40.9, 1724.2), Giovanni 20 | trigger 3 by the Mayor's house starts the briefing 206 to 212 once (the first line 45 ticks after the fade-in has ended), sets 199. **This Mayor has no talk of his own**, before 199 or after it; his lines 157 to 159 are never heard |
| 55 | set 7: Tadd 48 at (174.8, 1679.0) | trigger 2 starts the reward scene |
| 56 | set 3 at once: seven villagers, without Gershwin | three lines each, below; Rose (30) and a boy who looks like Tadd (31) have no talk |

| Person (entities) | Raid | 54 | 55 | 56 |
| --- | --- | --- | --- | --- |
| Tadd (11, 14, 27; 48 at 55) | 66 | 63 to 65 | 62 | 59 to 61 |
| Ruffie (15, 28) | not there; 54 is never heard | 51 to 53 | 50 | 47 to 49 |
| Rose (3, 17, 30) | 181 | 178 to 180 | 177 | silent; 174 to 176 are never heard |
| Stanley (10, 18, 33) | 193 | 190 to 192 | 189 | 186 to 188 |
| Gershwin (5, 16) | 102 | 99 to 101 | 97 | not there; 94 to 96 are never heard |
| Giovanni (7, 20, 29) | 123 | 120 to 122 | 118 | 115 to 117 |
| Mayor Jurgin (19, 32) | - | none | 156 | 153 to 155 |

The column 55 is heard from Tadd alone; the other six are not in the village then, and their lines stay unused.

With 510 on (Act 3 quest) the first line of Gershwin at 54 is 98, of Giovanni 119 at 54 and 114 at 56.

By itself: 197 at trigger 0 while 54 is off (the way on is blocked); 201 at trigger 1 with 54 on. Shop doors: 53: line 194; 55: line 195; at 54, 56 and before 53 open. Signs 202 to 205. The reward scene takes the eye patch (item 9), gives a Red Negg, sets 201 and 56.

**800.** No person to talk to. The eye patch lies at (487.1, 2392.6). It is laid out by the end scene of the Chieftain's fight, not before, and stays there when his set is emptied. **Whenever the hero leaves the pack without it in the bag, he is given one**; no flag is asked. So he has it even when he turned back before the fight, and gets a new one when he visits the camp after the reward (High). That one has no use.
**822.** Signs line 9; the lever at trigger 8 sets 621 while 55 is off; with 55 on it says 8.

**Cogham shops** (greeting and talk change with 56 only)

| Pack, keeper | Greeting 56 / else | Talk 56 / else | Special |
| --- | --- | --- | --- |
| 855 Ingmar | 6, 7 / 8, 9 | 18 to 20 / 21 to 23 | - |
| 856 Brennan | 2, 3 / 4, 5 | 13 to 15 / 16 to 18 | - |
| 857 Serene | 2, 3 / 4, 5 | 9 to 11 / 12 to 14 | - |
| 858 Elspeth | 2, 3 / 4, 5 | 11 to 13 / 14 to 16 | with 56: 6, sets 512; with the Growth Pod (item 73): 7, sets 513 and 514, takes it. This comes before the ordinary talk |
| 859 Motara | by flag instead: 47: 2, 3; 507: 4, 5; 506: 6, 7; else 8, 9 | 47: 10 to 12; 507: 27 to 29; 506: 30 to 32; else 33, sets 506 | all twelve Motes (160 to 171) held: 13, sets 507, Nova Mote on sale |

#### F6.6 Lightwater and the glade

**1230.** Signs 18, 19, 20. From 64 on, trigger 5 says 21 at the invisible wall. No person in Act 1.
**706.** Brendel (84.1, -478.2) before 63: 4, 5, 6 in turn. Sign line 0. Trigger 1 sets 207. The bridge is whole only when the pack is loaded with 205 on. Negg shop door: line 1 while 64 is on and 67 off; at other times it shows "Enter", but a press does nothing. The shop (984) is entered from 956.
**984, Florindil** (-9.0, -3.7): greets 202: 2, 3; 150: 4, 5; else 6, 7; talks 202: 15 to 17; 150: 18 to 20; else 21 to 23.

**956, the four captives.** Each is there only while the hero is inside the box of his cage:

| Box | Captive | Guard | Free sets | Lines |
| --- | --- | --- | --- | --- |
| 3 | Master Torak (-672.6, -745.6), set 5 | 23 | 208 | 61; locked 62 |
| 4 | Sir Ebard (-499.5, -684.6), set 4 | 24 | 209 | 77, 78 |
| 5 | Sir Lawrence (-551.8, -512.1), set 3 | 25 | 210 | 75, 76 |
| 6 | Sir Cadmere (-654.9, -416.5), set 2 | 26 | 623 | 73, 74 |

A cage opens when its guard is dead and its lock is broken. With 208 on, box 3 brings Torak at the lift instead (set 6, (-680.9, -837.6)). He has no talk; lines 55 to 60 are never heard (part E, E4.3). 211 comes with the fourth. The lift says 70 while Torak is missing, then 66, 67 or 68 for one, two or three knights missing.

After Gnarfas: part E, E7. The Negg shop door says 71 with 64 on.

### F7. Shops

The buy question, prices and refusals: SPEC-0022, G8, and SPEC-0050. The goods of a pack are spawned at every load; a good bought once is there again after a reload unless its carry limit stops it. Prices are fixed; nothing is dearer in the dark.

| Pack | Keeper, place, yaw | Goods and prices in NP |
| --- | --- | --- |
| 1131 Armour | Inga (0.2, -7.8), 0 | Wooden Shield 400; with 203 on, Knight's Plate 2500 |
| 1133 Smith | Rognus (0.2, -13.9), 0 | Squire's Sword 500 |
| 1136 Curios | Gamon (-1.1, 16.6), 180 | Ointment of Quickness 125, Speckled Negg 70, Map 19 200, Dispelling Potion 125 |
| 1140 Magic | Morag (3.5, -16.9), 0 | Leaf 90, Bubble 80, Smoke 120, Light 130, Fire 110 Motes; Sorcerer's Wand 7000 |
| 1143 Potions | Angus (3.2, -17.0), 0 | Spyder Juice Elixir 125, Potion of Power 400, Potion of Meerca Speed 500 |
| 1172 Food | Sowter (-10.3, -8.9), 47 | Red Juppie 22, Purple Juppie 20, Chokato 50, Bagguss 40, Starberry 40 |
| 855 Cogham armour | Ingmar (-1.2, -30.1) | Iron Shield 800 |
| 856 Cogham smith | Brennan (-0.2, -31.7) | Knight's Sword 1500, Enchanter's Wand 2000 |
| 857 Cogham potions | Serene (-0.3, -19.2) | Map 22 225, Map 29 260, Starry Negg 800, Potion of Revival 100, Starlight Potion 300 |
| 858 Cogham food | Elspeth (-0.8, -17.8) | Red Juppie 25, Purple Juppie 20, Peachpa 150 |
| 859 Motes | Motara (1.1, -19.7), 0 | Rock 230, Wind 250, Shadow 240, Sun 280, Lava 260 Motes; Wizard's Gown 6000; with 507 on, Nova Mote 400 |
| 984 Neggs | Florindil (-9.0, -3.7), 83 | Silver Negg 600, Golden Negg 2000, Striped Negg 250, Speckled Negg 75 |

**Three wares are refused to Tor**, however rich he is, until 220 is on: Sorcerer's Wand (1140, line 0), Enchanter's Wand (856, line 19), Wizard's Gown (859, line 34). They are Roberta's. The Knight's Plate is a different case: it is not on the shelf before 203.

The three goods of 1143 each lie twice at the same spot on the disc: show one, or a purchase seems not to empty the shelf.

**No keeper answers a question about a ware.** The disc holds such lines and the scripts ask for them, but the original never finds the item they name, so no caption and no line ever comes (SPEC-0030, Item ask-about; High). Before a ware there is only the prompt to buy it. Do not show these lines: 1131 lines 10 to 14 (Wooden Shield), 15 to 19 (Knight's Plate); 1133 lines 14 to 18 (Squire's Sword); 1140 lines 12 to 15 (wand); 856 line 6 (Knight's Sword), 7 (Iron Shield, shown by a hero who carries it), 8 (Enchanter's Wand); 984 line 8 (Speckled), 9 (Striped), 10 (Silver), 11 (Golden Negg).

### F8. Chests, digs and loose things

The Wooden Sword and the other named things are given directly; no money roll runs for them. Chests open once for ever (row = key in the collected list): SPEC-0048, Lock chests. The place given is the spot before the chest. "Common" is drop group 3 (30 in 100: 400 to 1000 NP, else one item of its list), "good" is drop group 4 (35 in 100: 100 to 300 NP, else one item): SPEC-0021, Drop and money flow.

| Pack | Chest at | Content |
| --- | --- | --- |
| 951 | (-15, -21), key 43 | Wooden Sword; needs the Chest Key (step 1.9) |
| 950 | (-14.3, -6.1), key 44 | 200 NP; 35 in 100 instead 100 to 300 |
| 955 | (-2.2, -3.3), key 107 | 103 NP |
| 947 | (-64.2, 92.6) | Potion of Power |
| 1074 | (582.5, 311.1), (808.8, 289.9), (418.3, 335.2) | good, each |
| | (518.6, 327.4) | Red Negg |
| 1083 | (-498.7, 1123.8) | good |
| | (-517.0, 1052.3) | Golden Rose (item 13) |
| | (-505.7, 1084.3) | Speckled Negg |
| 1171 | (-430.7, -66.1) | good |
| | (-101.9, 152.1) | Potion of Revival |
| 800 | (505.3, 2354.3) | common |
| 822 | (-196.7, 2130.8), key 0 | common; its key is 0, which is never remembered, so **this chest is shut and full again at every load** (SPEC-0048) |
| 893 | (501.2, 964.2) | Potion of Revival |
| | (205.2, 1005.6) | Potion of Power |
| | (217.0, 1093.2) | Ointment of Quickness |
| 956 | (-649.0, -629.4), (-251.5, -580.3), (-617.4, -456.0) | good, each |
| 1122 | (22.0, -164.6), key 183, low floor | **Treasure Map 20** |
| | (-17.0, -164.8), key 184, low floor | Potion of Revival |
| | (52.4, -196.8), key 185, behind the shut north door | not to be had in this act |

**Sealed chests** (a weapon Mote of the right element, "Need To Equip Proper Mote"): 934 (-1193.6, 1115.9); 947 (-70.1, 40.3) with Map 23; 1074 (773.6, 391.9); 1083 (-509.5, 1073.2); 1171 (-212.0, 116.6); 1225 (-1031.1, -191.7); 1230 (526.8, -72.3); 893 (900.6, 724.6) with a Fire Mote (160); 816 (-669.4, 2395.5), key 119, breaks to a Fog or Wind Mote. Those without a named content give one common roll.

**Digs.** The map must be held; without it nothing happens at the place (SPEC-0051, section 10). A map is not used up.

| Map | Source in Act 1 | Dig: pack, place | Reward |
| --- | --- | --- | --- |
| 13 | Rory 200 | 893 (233.9, 1094.6) | Kauvara's Potion |
| 14 | Rory 200 | 893 (1075.6, 1002.7) | Four-Leaf Clover |
| 16 | Rory 300 | 956 (-836.0, -756.2) | 1312 NP |
| 18 | not in Act 1 | 1066 (-710.9, 807.7) | 1853 NP |
| 19 | Gamon 200 | 1056 (126.2, 336.7) | 798 NP |
| 20 | chest of 1122 | 1056 (-8.0, 642.1) | Supernova Mote |
| 21 | not in Act 1 | 1225 (-1367.1, -203.4) | 945 NP |
| 22 | Serene 225 | 1225 (-693.9, -433.0) | 1116 NP |
| 23 | sealed chest of 947 | 1225 (-1227.5, 365.8) | Four-Leaf Clover |
| 24 | Rory 200 | 1230 (537.6, 223.0) | 1214 NP |
| 25 | not in Act 1 | 1230 (52.5, -255.7) | Starry Negg |
| 28 | Rory 200 | 909 (-1984.2, 1350.6) | Fyora's Potion |
| 29 | Serene 260 | 934 (-1007.2, 1184.5) | Red Negg |
| 30 | not in Act 1 | 934 (-1334.8, 1304.9) | 1057 NP |
| 46 | Rory 200 | 714 (645.2, 456.9) | 2580 NP |

One more dig, 1230 (644.1, 52.9) with key 247, would need a map 47 that does not exist: it can never be used.

**Loose things of the story and side quests:**

| Thing | Pack, place | When |
| --- | --- | --- |
| Bucket (step 1.3) | 909 (-1905.8, 1159.6) | part A, A5 |
| Pliers | 909 (-1934.1, 1103.7) | part A, A5 |
| Sword Blade (40) | 1023 (-35.7, 36.7, 512.4) | at every load until taken once; no flag is asked |
| Sword Guard (41) | 1023 (1.3, 45.6, 517.1) | same |
| Sword Tip (43) | 1023 (-8.5, 36.7, 550.0) | same |
| Arbendus Flower | 1184 (-894.4, 85.1) | same |
| Twelve-Leaf Clovers | 706 (93.6, -570.1); 1184 (-1404.9, 166.1) | once each |
| Growth Pod (73) | 822 (22.1, 120.3, 2003.6) | lies there free at every load until one was obtained, asked for or not |
| | dropped by one enemy each of sets 2, 6, 8, 14 and 16 of 1184 | only while 512 is on and 513 off, and only if none was obtained before |
| Drackonack fangs (8) | drops of 893 (F3) | always. **One pick-up puts two into the bag** |
| Spyder vials (70) | drops of set 9, 893 | only while 490 is on, 491 off, before 64. One pick-up counts two, up to the limit of five: the bag shows 2, 4, 5. More than four set 491, so **three vials picked up are enough** |
| Magic skull (69) | drop of set 1, 1074 | only while 481 is on, 482 off |

**Free things lying about.** Motes, food, potions and coins are there again at every load of their pack or set, taken or not (SPEC-0025). Clovers and Neggs come once per area. **A thing with a carry limit is laid out only until the hero has once obtained as many as the limit allows**; the count of things obtained never falls and is saved. The limit is 1 for the Empty Bucket, the Pliers, the three sword parts, the Arbendus Flower, the Growth Pod, the Charm and the eye patch. So none of these lies there a second time, also after it was handed in, and a second one is not dropped by an enemy. A script's gift does not ask the count. A star marks things behind the luck gate, all of them Motes: with luck 0 they are never there, with luck n in trunc(4.1667 n) of 101 loads, each by its own draw (SPEC-0021, Pickup dispatch and the luck gate).

| Pack | Things |
| --- | --- |
| 909 | Rock Mote (-1974.9, 1034.2)*; Light Mote (-1797.1, 1141.0)*; Empty Bucket (-1905.8, 1159.6); Pliers (-1934.1, 1103.7); Leaf Mote (-1993.3, 1345.9) |
| 951 | Fire Mote (-22.3, 0.2) |
| 691 | Potion of Meerca Speed (-828.3, 1202.8) |
| 1066 | Leaf Mote (-674.6, 621.9)*, (-815.8, 803.4)*; Light Mote (-547.3, 740.8)*; Fog Mote (-641.8, 459.9)*, (-668.9, 701.6), (-685.2, 753.6) |
| 696 | Leaf Mote (-319.9, 665.3) |
| 1023 | Smoke Mote (388.4, 554.2)*; Wind Mote (-17.6, 513.4)*; Light Mote (444.9, 553.5)*, (412.3, 779.2)*; Leaf Mote (-129.0, 527.8)*; Sword Blade (-35.7, 512.4); Sword Guard (1.3, 517.1); Sword Tip (-8.5, 550.0) |
| 1184 | Arbendus Flower (-894.4, 85.1); Light Mote (-856.0, 67.8); Leaf Mote (-953.8, 128.1); Twelve-Leaf Clover (-1404.9, 166.1); Fog Mote (-971.9, -291.7), (-941.4, -119.3); Bubble Mote (-954.9, -170.9) |
| 1098 | Lady Prunella's Charm (set 21) (-105.0, -105.0) |
| 1056 | Fire Mote (set 2) (-34.5, 323.8) |
| 1171 | one coin of 1 NP each at (-110.6, 55.7) and (-274.2, 60.9); Water Mote (-347.2, -51.5); Red Juppie (-188.3, 101.6), (-140.2, 166.0), (37.9, 133.8), (-393.2, -117.9); Bubble Mote (6.7, -101.5), (-431.0, -117.6); Shadow Mote (4.7, 50.6), (-255.8, 166.3), (-245.2, 32.8), (-430.2, -7.3); Fog Mote (102.4, 14.2), (-205.1, 29.8), (-174.9, -33.6) |
| 893 | Nova Mote (265.9, 1064.6); Rock Mote (946.0, 554.5)*, (737.6, 1059.0)*; Wind Mote (1073.2, 1014.5)*, (417.9, 1121.1)* |
| 842 | Water Mote (-17.4, 1554.1)*; Rock Mote (33.7, 1529.4)*; Wind Mote (34.7, 1687.3)*; Shadow Mote (195.8, 1681.6)* |
| 800 | Rock Mote (481.1, 2433.5); Leaf Mote (308.1, 2282.6)*; Wind Mote (341.3, 2334.0)*; Sun Mote (set 0) (340.3, 2305.3); Raider Boss Eye Patch (487.1, 2392.6), laid out only by the end scene of the fight |
| 1230 | Water Mote (105.9, -262.1), (54.9, -308.5), (280.1, -193.7); 16 coins, 1 NP each (a loose coin always pays 1, whatever count its record holds), from (122.1, -259.4) to (272.3, -196.2); Leaf Mote (92.7, -132.7)*, (484.5, -186.8)*; Light Mote (55.5, 21.6)*, (474.1, -302.5)* |
| 706 | Twelve-Leaf Clover (93.6, -570.1) |
| 956 | Water Mote (-624.2, -571.9); Leaf Mote (-565.0, -509.8)*, (-547.5, -696.4)*, (-303.5, -633.9)*; Sun Mote (-610.0, -825.5)*; Fog Mote (-708.0, -620.1)*; Supernova Mote (-208.7, -697.9) |
| 934 | Leaf Mote (-1338.6, 1067.0)*, (-1234.3, 935.4)*, (-961.1, 1145.0)*; Fog Mote (-1468.3, 1270.0)*, (-1121.2, 966.9)*; Water Mote (-1336.8, 1217.8)*, (-1423.7, 1221.4)* |
| 1083 | Sun Mote (-533.2, 1159.7) |
| 1074 | Smoke Mote (607.5, 233.9), (700.3, 257.8) |
| 1225 | Nova Mote (-1224.0, 343.8) |
| 822 | Supernova Mote (-423.2, 2199.0); Nova Mote (-375.7, 2177.1); Rock Mote (-189.7, 2388.7), (-44.7, 2025.0); Wind Mote (-507.5, 2399.7); Growth Pod (22.1, 2003.6) |
| 837 | Shadow Mote (172.3, 2195.4); Rock Mote (-81.0, 2277.2) |
| 816 | Supernova Mote (-659.7, 2379.4) |
| 809 | Lava Mote (-793.9, 210.5, 2478.2), over the lava |

**Things that break and what they hold.** They stand whole again at every load and give again. The full table is in the Act 3 guide (SPEC-0071, G8, Breakable things); the contents are the same in both acts, because no act changes them, except the thing at (-706.7, 149.3, 2429.3) in 816, which holds the White Crystal only during an errand of Act 3 and now gives nothing. For Act 1 that is: 816, 893, 1056, 1074, 1083, 1098, 1171, 1173, 1184 and 1225; those of 951, 956, 1174 and 1217 give nothing. Only here: the **root cellar 947** has 33: Red Juppie at (39, -40), (55, 15), (20, 30), (14, 32), (14, -8) and (-23, -111); Purple Juppie (-42, -109); Bagguss (17, 32); Rock Mote (-46, -104); 1 NP (-48, -49); the two with a Spyder at (-5, -29) and (-31, -109); 21 give nothing (High).

**Movable blocks** (SPEC-0048): the farm crate (A5.2); one in the root cellar 947 at (-27.6, -87.2) and the one of the arena 1176 at (16.4, 535.3), which no goal needs; one in 1056 at (0, 0), which cannot be moved at all.

**Save points:** 691 (-1706.4, 1193.2); 1066 (-732.9, 835.6); 934 (-1537.2, 1123.2); 1023 (-27.3, 609.3); 1098 (-15.3, -83.3); 1056 (129.1, 397.0); 1184 (-734.7, 321.3), (-893.0, -157.9), (-820.7, -315.3); 893 (318.3, 1085.8), (775.0, 822.9), (777.2, 836.1); 851 (173.2, 1399.4); 800 (391.4, 2354.6), (460.4, 2316.9); 822 (-660.3, 2331.8); 1230 (192.6, -159.9); 706 (18.9, -523.0); 956 (-646.8, -668.6), (-662.2, -721.5); 1074 (417.4, 114.3); 699 (642.4, -540.0). No others. None in 909: the first save is on the road after the first fight.

**Side places that no step names.** Each can be entered on foot in this act; how each looks and sounds is in the Act 3 guide (SPEC-0071, part G).

| Pack | Way in, from when | What is there now |
| --- | --- | --- |
| 699, west bank of the broken bridge | from 1230 over the open border near (524, 57, -475), from 1.14 to the end of the open land | No enemy, no person. The save point above. The first step into the ball round (709, 45, -541), radius 99.6, sets **259**, which opens the journal row "Repair Brightvale Bridge" (find Brendel) two acts early; 260 closes it in Act 3. The deck has a hole of 24 at z -580, too wide to jump. A fall into the river costs 5 health and puts him back at (642.4, 64.1, -558.1) on this bank. The east bank is out of reach |
| 719, road to the tombs | from 1230 to 1074 | nothing but the way |
| 1121, 1122 | upper floor of 1098, from 1.28 | F6.4 |
| 816, Meriload Mine | from 822 at the level of the save point (-660, 148, 2331), from 1.44 to 1.60 | No enemy. 36 things that break, 13 of them burst in a chain (radius 10); one sealed chest; a Supernova Mote. Map 8 for its dig is sold only in Act 3 |
| 809, west end of the Steppes | from 822, up the four ladders to the terrace at y 202.5 and by a jump over the gap at its west end, about (-657, 2370) (the jump: Medium), 1.44 to 1.60 | a Giant Drackonack once 54 is on; a Lava Mote; the lava kills (SPEC-0071, G17) |

Not to be entered in this act, though the ground beside them names them: 908 and 906 (the mine door asks for 405), 861 (only by the lift of 822, and the barrier at (-220, 222, 2230) stands before it while 57 is off), 1220 (its trigger in 1184 needs 220), 718, 721 (scenery, no ground joins them). High for the flags; Medium-High for the ways, computed.

### F9. Journal

How rows show: SPEC-0049, Quest rows. A row is open from the tick its first flag comes on until its second one is on. "None" as marker: the row names the area but puts no arrow.

**Story rows of Act 1**

| Title | Starts, done | Marker (x, z), area |
| --- | --- | --- |
| Herding Whinnies | 107, 108 | (-1840, 1115); Ellis Family Farm |
| Herding Whinnies | 108, 109 | (-1840, 1115); Ellis Family Farm |
| Herding Whinnies | 109, 110 | (-1840, 1115); Ellis Family Farm |
| Talk to Mum | 110, 111 | (-1938, 1163); Ellis Family Farm |
| Drawing Water | 111, 112 | (-1952, 1061); Ellis Family Farm |
| Drawing Water | 112, 113 | (-1938, 1163); Ellis Family Farm |
| Fixing the Water Pump | 113, 114 | (-1925, 1084); Ellis Family Farm |
| Fixing the Water Pump | 114, 116 | (-1952, 1061); Ellis Family Farm |
| Fixing the Water Pump | 116, 117 | (-1934, 1099); Ellis Family Farm |
| A Job from Dad? | 118, 119 | (-1925, 1084); Ellis Family Farm |
| A Job from Dad? | 119, 120 | (-1891, 1171); Ellis Family Farm |
| A Job from Dad? | 120, 121 | (-1891, 1171); Ellis Family Farm |
| A Job from Dad? | 121, 122 | (-1891, 1171); Ellis Family Farm |
| Deliver Package | 122, 127 | (191, 862); Meridell Village |
| Deliver Package | 127, 136 | none; Meridell Village |
| Deliver Package | 136, 137 | (191, 862); Meridell Village |
| Becoming A Squire | 142, 143 | none; none |
| Becoming A Knight | 150, 151 | (62, 610); Meridell Village |
| Becoming A Knight | 152, 642 | (99, 100); Meridell Castle 1st Floor |
| Need a Shield | 137, 138 | (6, 813); Meridell Village |
| Need a Sponsor | 138, 139 | (-124, 484); Meridell Village |
| Need a Sponsor | 139, 644 | none; Meridell Village |
| Need a Sponsor | 644, 142 | none; Meridell Village |
| Need Parent's Permission | 143, 148 | (-1891, 1171); Ellis Family Farm |
| Need Parent's Permission | 148, 150 | (191, 862); Meridell Village |
| Find Your Sister! | 145, 661 | (-623, 413); Meridell Outskirts |
| Find Your Sister! | 661, 147 | none; Shadowglen Woods |
| Squire Chores | 153, 191 | none; none |
| Squire Chores Over | 191, 193 | (99, 100); Meridell Castle 1st Floor |
| Weapon Training | 154, 155 | (44, 333); Meridell Castle Courtyard |
| Chores | 155, 156 | (-47, 77); Meridell Castle 1st Floor |
| Catch the Miamice | 156, 158 | (-47, 77); Meridell Castle 1st Floor |
| More Weapon Training | 160, 161 | (-38, 385); Meridell Castle Courtyard |
| Clog Duty? | 161, 162 | (79, -56); Meridell Castle 1st Floor |
| Clog Duty | 162, 163 | none; Meridell Sewers |
| Clog Duty | 163, 164 | none; Meridell Sewers |
| Clog Duty | 164, 165 | none; Meridell Sewers |
| Clog Duty | 165, 166 | none; Meridell Sewers |
| Clog Duty | 166, 167 | none; Meridell Sewers |
| Mote Training | 169, 173 | (-23, 332); Meridell Castle Courtyard |
| Chores | 173, 174 | (0, -71); Meridell Castle 2nd Floor |
| Crokabek Nests | 174, 179 | none; Meridell Castle Courtyard |
| Crokabek Nests | 174, 625 | (-46, 433); Meridell Castle Courtyard |
| Crokabek Nests | 174, 626 | (110, 331); Meridell Castle Courtyard |
| Crokabek Nests | 174, 627 | (145, 534); Meridell Castle Courtyard |
| Crokabek Nests | 174, 628 | (-37, 636); Meridell Castle Courtyard |
| Crokabek Nests | 174, 629 | (266, 681); Meridell Castle Courtyard |
| Crokabek Nests | 179, 180 | (0, -71); Meridell Castle 2nd Floor |
| Even More Training | 181, 182 | (49, 411); Meridell Castle Courtyard |
| Chores | 182, 183 | (-45, -45); Meridell Castle 1st Floor |
| Hungry Castle Guests | 183, 185 | (-70, -13); Meridell Castle 1st Floor |
| Advanced Mote Training | 187, 190 | (-25, 422); Meridell Castle Courtyard |
| A Mission? | 193, 194 | (-5, -80); Meridell Castle 1st Floor |
| Mission to Cogham | 194, 195 | (-70, -13); Meridell Castle 1st Floor |
| Mission to Cogham | 195, 197 | none; Cogham Village |
| Ixi Raiders | 197, 198 | none; Cogham Village |
| Ixi Raiders | 198, 199 | (40, 1725); Cogham Village |
| Ixi Raiders | 199, 200 | none; Cogham Steppes |
| Ixi Raiders | 200, 201 | (30, 1610); Cogham Village |
| Mission Successful | 201, 202 | (53, 614); Meridell Village |
| Audience with the King | 202, 203 | (10, 95); Meridell Castle 1st Floor |
| Left Behind | 29, 206 | none; Meridell Castle 1st Floor |
| Audience with the King | 203, 205 | (104, 104); Meridell Castle 1st Floor |
| Illusen's Glade | 206, 208 | none; Illusen's Glade |
| Illusen's Glade | 211, 214 | (-583, -495); Illusen's Glade |
| Rescue the Knights! | 208, 209 | none; Illusen's Glade |
| Rescue the Knights! | 208, 210 | none; Illusen's Glade |
| Rescue the Knights! | 208, 623 | none; Illusen's Glade |
| Inform the King | 217, 218 | (-98, 29); Meridell Castle 2nd Floor |
| Escape the Castle | 218, 219 | (-64, 80); Meridell Castle 1st Floor |

Rows that overlap are right: from 174 on the row for the nests and five rows for single nests stand together; from 208 on three knights; from 145 on the search for Lucy.

**Side rows that can open in Act 1**

| Title | Starts, done | Marker (x, z), area |
| --- | --- | --- |
| Dangerous Weeds | 371, 372 | (-1254, 978); Farm Road |
| Noises in the Root Cellar | 374, 375 | (-1231, 1402); Farm Road |
| Protect Boggs' Field | 377, 378 | (-1069, 1194); Farm Road |
| The Arbendus Flower | 386, 387 | (383, 533); Meridell Village |
| Courting Lady Prunella | 501, 502 | none; none |
| Courting Lady Prunella | 502, 505 | none; none |
| Hunting Drackonacks | 389, 392 | (751, 817); Drackon Ridge |
| The Kreludan Sword | 405, 406 | (322, 873); Drackon Ridge |
| Repair Brightvale Bridge (a story row of Act 3; opens early at 699, F8) | 259, 260 | as in SPEC-0071, part G |
| The Gelert Prince | 409, 410 | none; none |
| The Golden Rose | 410, 412 | none; none |
| The Love Letters | 412, 414 | none; none |
| A Magic Skull | 481, 482 | none; none |
| A Magic Skull | 482, 483 | (-27, 391); Meridell Village |
| Spyder Venom | 490, 491 | none; none |
| Spyder Venom | 491, 492 | (387, 853); Meridell Village |
| A Growth Pod | 512, 513 | none; none |
| A Growth Pod | 513, 514 | (20, 1638); Cogham Village |
| Mote Quest | 506, 507 | none; Drackon Ridge |

The area of Mote Quest is what the disc says, though Motara lives in Cogham. **Hunting Drackonacks can stay open for ever:** it ends with 392 alone, and a hand-in that takes the total from below 15 to 25 or more never sets 392.

### F10. Music and sound

Each pack has a row of three numbers: stream, bank and sound block. Resources: stream + 146, bank + 10, block + 395. In the dark version stream gets + 55 and bank + 67; the block never changes. The dark version plays while **216 is on** and the row's key passes.

| Key | Passes while |
| --- | --- |
| 1 | 83 on, 5 off (never in Act 1) |
| 2 | 10 on, 322 off (from the darkness) |
| 3 | 64 on, 283 off (from the darkness) |
| 4 | 57 on, 58 off (never in Act 1) |

| Packs | Stream, bank, block | Key | Dark in Act 1 |
| --- | --- | --- | --- |
| 909, 951, 955 | 45, 56, 48 | 1 | no |
| 950 | 0, 56, 48 | 1 | no |
| 691, 934 | 14, 18, 16 | 1 | no |
| 947 | 0, 14, 0 | 1 | no |
| 1184, 1225 | 34, 43, 36 | 1 | no |
| 1217 | 34, 41, 36 | 1 | no |
| 1066, 696 | 29, 37, 31 | 2 | yes |
| 1023, the village shops, 714 | 28, 36, 30 | 2 | yes |
| 1098, 1121, 1122 | 27, 35, 29 | 2 | yes |
| 699 | 54, 66, 57 | 6 | no |
| 719 | 46, 57, 49 | 0, always bright | no |
| 809, 816 | 19, 26, 21 | 4 | no |
| 1163, 1152, 1156, 1159, 1173 | 27, 35, 29 | 2 | yes |
| 1056 | 26, 34, 28 | 2 | yes |
| 1171, 1176 | 31, 39, 33 | 2 | yes |
| 1174 | 27, 20, 29 | 2 | yes |
| 893 | 10, 12, 11 | 2 | yes |
| 1074 | 8, 9, 9 | 2 | yes |
| 1083 | 0, 0, 0 | 2 | yes |
| 1230 | 29, 37, 31 | 3 | yes |
| 706, 956, 984 | 17, 23, 19 | 3 | yes |
| 985 | 17, 21, 19 | 3 | yes |
| 842, 855 to 859 | 7, 7, 8 | 4 | no |
| 851 | 9, 7, 8 | 4 | no |
| 800, 822, 837 | 9, 10, 10 | 4 | no |

**0 is a number like any other, not "nothing":** 1083 plays stream 146 and bank 10 with sound block 395 (dark: stream 201, bank 77). Only negative numbers mean keep or stop (SPEC-0009, Per-tick controller), and no pack of the act has one.

The farm, its road, the woods and Cogham stay bright in sound even when the hero returns there after the darkness. The key looks at 216 as well, so 64, which comes on in 985 a little earlier, does not change the tune before the scene of 956 has set 216.

#### F10.1 Placed ambient sounds

How they work: SPEC-0031, "Placed sound emitters" and "Positional volume and pan, keep-alive and loop voices"; a short form is in SPEC-0069, part J, J9.1. R is the outer, r the inner radius. A place (0, 0, 0) in 822 is a loop that no one reaches.

**Everything that can be heard:**

| Pack | Sound, cue | Cue volume | Number | Places (x, y, z), R and r |
| --- | --- | --- | --- | --- |
| 951 | fireplace, 8 | 95 | 1 | (-23.5, 1.1, -0.1) 21, 7 |
| 934 | insects, 4 | 80 | 7 | (-1283.5, 44.4, 1321.8) 18, 12; (-1240.6, 44.5, 1328) 18, 12; (-1267.4, 44.2, 1388.4) 18, 12; (-1341.3, 41.3, 1109.1) 18, 12; (-1048.8, 57.6, 1188) 20, 12; (-1085.4, 57.6, 1198.8) 20, 12; (-1246.1, 43, 1005) 80, 65 |
| 934 | barn animals, 5 | 120 | 3 | (-1232.8, 42.7, 1115.2) 35, 25; (-1324.4, 45.7, 1337.4) 35, 25; (-1035, 60.3, 1248.2) 35, 25 |
| 947 | bonfire, 6 | 120 | 4 | (-48.1, -1.9, -23.4) 20, 2; (-64.4, -1.9, 103.5) 35, 2; (58, 4.4, 19.7) 35, 5; (-19.5, -1.7, -108.7) 60, 10 |
| 1083 | bonfire, 6 | 120 | 3 | (-595.8, 23.8, 963.6) 25, 7; (-569.1, 23.4, 1107.8) 29, 6; (-536.9, 23.4, 1024.7) 30, 6 |
| 1066 | howling wind, 7 | 55 | 5 | (-709, 25.3, 771.9) 40, 20; (-686.4, 27.4, 739.8) 40, 20; (-668, 23.8, 708.7) 40, 20; (-619.2, 27.4, 787.7) 110, 70; (-727.7, 28.5, 696.2) 80, 55 |
| 696 | river, 4 | 80 | 4 | (-664.8, 30.1, 793.4) 65, 20; (-306.3, 28.2, 841.6) 125, 75; (-363.6, 45.3, 532.5) 100, 5; (-247.1, 50.2, 60.5) 150, 100 |
| 1184 | waterfall, 3 | 100 | 9 | (-779.4, 34.2, -63.1) 100, 40; (-980.7, 79.8, -308.7) 120, 30; (-938.8, 48.8, -129.6) 60, 20; (-670.5, 49.6, -163.8) 100, 40; (-778.4, 53.2, -58.6) 60, 20; (-935.7, 42.1, -74.5) 40, 20; (-939.7, 58, -129.5) 40, 10; (-971.3, 80.8, -299.8) 60, 20; (-674.1, 63.1, -158) 50, 20 |
| 1184 | river, 4 | 80 | 7 | (-827, 31.4, -28.7) 40, 20; (-729.8, 67.1, -109) 40, 20; (-960.8, 79, -250.7) 40, 20; (-947, 82, -171) 40, 20; (-941.5, 4.7, -11.7) 80, 40; (-901.3, 24.3, 120.6) 60, 20; (-1095.8, 25.2, 177.8) 60, 20 |
| 1184 | vines creep, 6 | 120 | 12 | (-1036.2, 39.1, 57.4) 20, 5; (-1046, 82.9, -81.4) 20, 5; (-1034.5, 83.7, -236.2) 20, 5; (-874.8, 40.4, -113.4) 40, 10; (-738.2, 26.9, -7.5) 25, 10; (-820, 39.9, 189.5) 30, 5; (-935.6, 48.3, 276.4) 20, 5; (-1001.4, 63.9, 156.8) 20, 5; (-1236.6, 52.5, -6.1) 20, 5; (-1258.7, 76, -83.8) 20, 5; (-1320.4, 93.8, -161.1) 20, 5; (-1191.7, 123.7, -176.6) 20, 5 |
| 1225 | waterfall, 3 | 100 | 2 | (-1202.4, 57.7, 342.3) 30, 5; (-997.7, 54, -170.9) 20, 10 |
| 1217 | vines creep, 6 | 120 | 5 | (12.7, -1.1, -35.6) 20, 10; (4.6, -1.1, 41.2) 20, 10; (-27.5, -0.4, -2.4) 15, 5; (26.6, -1.9, 7.2) 10, 5; (0, 0, 0) 20, 5 |
| 1172 | lamp, 6 | 120 | 1 | (0, 2.4, -19.8) 30, 9 |
| 1176 | fire bowl, 5 | 55 | 4 | (190.4, 36.7, 346.1) 8, 3; (169.3, 36.7, 337.5) 8, 3; (190.6, 37.2, 285.4) 8, 3; (211.7, 37.2, 294.2) 8, 3 |
| 1098 | torch, 0 | 55 | 78 | R 9.0 or 12.0; r 2.0 or 3.5 |
| 1163 | torch, 0 | 55 | 17 | R 12.0 or 13.0 or 14.0; r 3.0 or 4.0 or 5.5 |
| 1056 | fountain, 4 | 55 | 1 | (205.9, 21.7, 529.2) 26, 5 |
| 1056 | well, 6 | 20 | 2 | (122.4, 25.3, 705.1) 10, 3; (121.7, 24.8, 360) 10, 3 |
| 1152 | torch, 0 | 55 | 2 | (106.5, -121.7, -26.3) 15, 4; (106.5, -121.7, 26.2) 15, 4 |
| 1156 | torch, 0 | 55 | 6 | (103.1, -119.9, -94.8) 12, 3; (94.5, -119.9, -101.5) 12, 3; (68.6, -120, -87.4) 12, 3; (62.8, -120, -87.4) 12, 3; (28.8, -112.1, -73.9) 12, 3; (70.5, -112.1, -73.9) 12, 3 |
| 1159 | torch, 0 | 55 | 4 | (-70.1, -121.6, -104.3) 17, 5; (-35.1, -121.6, -104.2) 17, 5; (-60.5, -119.6, -73) 16, 4; (-78.1, -119.6, -73) 16, 4 |
| 1173 | torch, 0 | 55 | 23 | R 12.0; r 3.5 |
| 1171 | waterfall, 3 | 95 | 18 | R 15.0 to 40.0; r 5.0 or 15.0 |
| 893 | howling wind, 5 | 55 | 7 | (933.3, 76.2, 836.8) 40, 20; (784.2, 66.8, 1034.3) 40, 20; (552.1, 73.4, 916.2) 40, 20; (735.4, 52.2, 851.2) 40, 20; (735.1, 52.3, 776.1) 40, 20; (857, 56.3, 496.5) 40, 20; (984.3, 44.8, 669.3) 40, 20 |
| 714 | river, 7 | 80 | 1 | (639, 27.1, 375.5) 150, 75 |
| 1230 | river, 4 | 80 | 3 | (-147.6, 40.2, -32.3) 60, 20; (-73.3, 36.5, -131.3) 60, 20; (-8.6, 43.6, -233.6) 60, 20 |
| 1230 | howling wind, 7 | 55 | 3 | (446.3, 68.1, -293.8) 50, 20; (269, 50.1, 99.4) 40, 10; (344.5, 36.3, -357.6) 30, 5 |
| 800 | howling wind, 4 | 55 | 7 | (229.9, 239.5, 2230.5) 40, 5; (440.6, 305.1, 2370.1) 20, 5; (523.3, 308.7, 2384.9) 20, 10; (479.3, 308.1, 2348.8) 20, 10; (498.5, 306.8, 2431.9) 20, 10; (337.3, 299.5, 2320.4) 20, 10; (390.7, 260.7, 2166.7) 30, 10 |
| 800 | far waterfall, 12 | 100 | 2 | (470.7, 288.2, 2254.8) 70, 30; (328, 246.9, 2117.3) 60, 20 |
| 800 | waterfall, 0 | 125 | 1 | (490.5, 296.9, 2392.7) 150, 50 |
| 822 | waterfall, 0 | 125 | 2 | (-506.1, 198.3, 2464.2) 90, 40; (0, 0, 0) 20, 5 |
| 822 | howling wind, 4 | 55 | 13 | (-625.6, 202.5, 2363) 30, 10; (-499.6, 201.7, 2404.3) 30, 15; (-331, 233.5, 2412.9) 35, 15; (-178.3, 257.3, 2389) 20, 10; (-356, 207.4, 2308.9) 40, 20; (-272, 213.8, 2243.7) 20, 5; (-189.2, 237.6, 2143.8) 30, 10; (-335.6, 171.5, 2123.1) 40, 15; (-380.1, 174.4, 2194.4) 30, 15; (-196.1, 165.3, 2134.8) 20, 10; (-256.5, 139.6, 2137) 20, 10; (-423.5, 161.7, 2214.6) 20, 10; (-676.6, 187.8, 2365.3) 20, 5 |
| 822 | river, 6 | 80 | 12 | (-506.5, 190, 2405.9) 80, 40; (-212.9, 236.7, 2419.5) 40, 20; (-256.7, 219.1, 2381.2) 25, 15; (-306.3, 219.2, 2378.2) 25, 15; (-356.8, 204.5, 2337.3) 40, 20; (-332, 112.8, 2214.4) 20, 10; (-382.3, 114.9, 2239.1) 20, 10; (-435.9, 125.6, 2235.4) 20, 10; (-204.3, 137.2, 2059.6) 80, 20; (-285.8, 137.7, 2168.6) 40, 15; (-21.7, 113.7, 1976.7) 60, 20; (-107.9, 124.8, 1997.9) 25, 15 |
| 822 | canyon waterfall, 8 | 125 | 2 | (-534.4, 147.5, 2270.4) 50, 20; (-421.6, 185.9, 2381.4) 40, 10 |
| 822 | cave waterfall, 9 | 125 | 2 | (-174.5, 250.6, 2436.8) 30, 10; (-127.4, 134.4, 2062.7) 50, 20 |
| 822 | ditch, 10 | 85 | 2 | (-219.7, 229.2, 2367.2) 20, 5; (-537.8, 146.6, 2256.4) 30, 10 |
| 822 | far waterfall, 12 | 100 | 2 | (-625.7, 135.4, 2251) 30, 15; (-538.3, 154.2, 2253.9) 30, 15 |
| 822 | waterfall, 0 | 125 | 4 | (-143.1, 238, 2166.3) 70, 50; (-189, 227.9, 2204) 70, 30; (-618.7, 188, 2332.8) 300, 70; (-178.1, 237, 2395.3) 200, 70 |
| 842 | waterfall, 3 | 125 | 1 | (116.2, 98.3, 1771.2) 85, 20 |
| 842 | burning house, 4 | 127 | 11 | (221.8, 82.9, 1547) 25, 15; (204.7, 87.2, 1597.1) 25, 15; (150.7, 86.6, 1620.3) 25, 15; (106.9, 91, 1537.4) 25, 15; (42.2, 86.1, 1531.6) 25, 15; (43.6, 85.9, 1589.4) 25, 15; (66.4, 84.6, 1633.6) 25, 15; (-62.8, 85.3, 1614.9) 25, 15; (-0.6, 79.9, 1604.2) 22, 15; (16.7, 80.3, 1646.7) 20, 10; (52.1, 109.1, 1728.5) 25, 15 |
| 842 | brook, 5 | 75 | 4 | (34.1, 78.5, 1620) 18, 10; (49.4, 76.4, 1664.3) 18, 10; (76, 99.5, 1707.1) 25, 10; (84.7, 76, 1666.6) 15, 10 |
| 851 | waterfall, 3 | 125 | 4 | (148.4, 122.7, 1894.6) 55, 20; (177.3, 192.3, 1990.9) 55, 20; (226, 227.7, 2077.6) 50, 20; (224.9, 91.4, 1754.4) 40, 15 |
| 851 | brook, 5 | 75 | 7 | (278.7, 234.3, 2116) 50, 20; (200.1, 210.5, 2047.6) 30, 10; (159.5, 143.3, 1941.8) 40, 10; (81.2, 115.8, 1903.4) 30, 10; (125.4, 116.1, 1851.3) 20, 10; (222.5, 96, 1808.2) 30, 10; (221.1, 89, 1716.1) 20, 10 |
| 855 | fireplace, 6 | 120 | 1 | (0, 1.1, -31.8) 20, 5 |
| 856 | fireplace, 6 | 120 | 1 | (0, 1.1, -31.8) 20, 5 |
| 857 | fireplace, 6 | 120 | 1 | (0, 1.1, -24.1) 20, 5 |
| 858 | fireplace, 6 | 120 | 1 | (0, 1.1, -19.2) 20, 5 |
| 706 | waterfall, 3 | 50 | 2 | (56.8, 48.9, -487.8) 50, 25; (79.8, 54.3, -613) 100, 50 |
| 706 | river, 5 | 100 | 2 | (-19.7, 56.7, -536.1) 60, 15; (182.6, 40.2, -484.5) 65, 20 |
| 984 | river, 5 | 100 | 1 | (12.4, -5.4, 22) 40, 5 |
| 956 | torch, 0 | 120 | 1 | (-655, 21.9, -416.4) 20, 10 |
| 956 | waterfall, 3 | 50 | 2 | (-434.6, 4.1, -965.2) 202.8, 151.8; (-852.2, 11.2, -698.4) 283.2, 181 |
| 956 | river, 5 | 100 | 2 | (-440.6, 1.6, -973.2) 114.2, 70; (-579.7, -8.5, -846.7) 60.4, 45.4 |
| 956 | torch, 0 | 120 | 6 | (-551.7, 9, -512.1) 25, 10; (-499.6, -4, -684.6) 25, 10; (-672.5, -2, -745.7) 20, 10; (-212, 107, -674) 100, 40; (-624, 154, -545) 100, 75; (-704, 7, -826.2) 40, 15 |

**Everything else is silent in the original**, because the cue has no sound in the block of the pack, or volume 0 (the insects of the farm and of its two outbuildings). Number of such loops: 909 (12), 951 (1), 950 (1), 955 (2), 934 (5), 1066 (6), 691 (2), 696 (7), 1184 (20), 1225 (15), 1217 (3), 1023 (23), 1131 (1), 1133 (1), 1140 (3), 1143 (1), 1148 (2), 1056 (1), 1171 (6), 893 (15), 1083 (6), 714 (1), 1074 (3), 1230 (54), 800 (13), 822 (51), 837 (2), 842 (10), 851 (1), 706 (2), 956 (15), 985 (6). So many torches and brooks that are seen make no noise, among them all placed loops of the village. Packs in neither list have no placed loop.

The eleven burning houses of Cogham are plain placed loops: no script switches them off, so the fire is heard in 842 in every state, also after the raid, when no flame is drawn (High: a placed loop has no tie to any effect, and no call of a script reaches it; SPEC-0031, Placed sound emitters).

**Sounds of the scripts**, all at full area volume and without a place: 909 the pen's gate (5), the pump (9 and 10); 1023 the wheel (10, 11) and the falling parcel (12); 1173 the hatch (11); 822 the water wheel (14); 837 the cart (13); 956 the lift (8); 934 the cellar door (9). The scenes of 1217 and 1174 place theirs: their parts.

### F11. Tint and haze

Colours are red, green, blue, 0 to 255; strength and alpha are out of 128. How they are drawn: SPEC-0028, section 11. "Dark" is haze 19, 0, 51 with strength 80 and overlay 35, 0, 55. Its alpha stands as 75 on the disc, but the loader sets the alpha of every zone that waits for a key to **28**.

| Packs | Always | Dark, key |
| --- | --- | --- |
| 909 | haze 234, 255, 255; 40, no overlay | whole pack, key 1 |
| 691, 934 | default | whole pack, key 1 |
| 1066 | default | circle (-713, 688) radius 379, key 2; circle (-774, 1054) radius 178, key 1 |
| 696 | default | circle (-3, 506) radius 808, key 2; circle (-658, 299) radius 131, key 1, with strength 60 |
| 1023, 1056 | haze 234, 255, 255; 40, overlay 255, 214, 128; 10 | whole pack, key 2 |
| 1230, 714 | default | whole pack, key 2 |
| 706 | default | circle (-331, -1008) radius 939, key 3; circle (212, -256) radius 146, key 2 |
| 956, 985 | haze 155, 138, 43; 40 | whole pack, key 3 |
| 893 | haze 255, 255, 191; 38, overlay 255, 255, 210; 3 | whole pack, key 2 |
| 851 | haze 159, 123, 70; 30, overlay 192, 167, 133; 15 | circle (273, 1214) radius 183, key 2; two circles, key 4 |
| 842, 800, 822, 837 | same as 851 | whole pack, key 4 |
| 1184 | haze 20, 92, 78; 50, no overlay | second zone with key 1: same haze, overlay 0, 57, 70 |
| 1225 | haze 20, 92, 78; 50, overlay 0, 57, 70; 8 | - |
| 1217 | haze 22, 31, 22; 50, overlay 56, 80, 56; 16 | - |
| 1171 | haze 19, 40, 39; 86 | - |
| 1173 | haze 32, 71, 83; 32, overlay 88, 167, 151; 8 | - |
| 1074 | haze 27, 31, 37; 60, overlay 255, 245, 193; 8 | - |
| 1083 | haze 43, 68, 68; 25 | - |
| 947 | haze 32, 35, 60; 62, overlay 109, 107, 148; 6 | - |
| 950 | haze 100, 140, 155; 18, overlay same colour; 8 | - |
| 857, 858, 859, 1131, 1133, 1136, 1140, 1143, 1148, 1150, 1172 | haze 128, 128, 128; 128, overlay 255, 204, 0; 6 | - |
| 855, 856 | same with haze strength 0 | - |
| 951, 955, 1098, 1163, 1152, 1156, 1159, 1176, 984, 1174 | default | - |

"Default" is the built-in haze 206, 233, 255 with strength 16 and no overlay. Keys as in F10, but **the tint does not ask for 216**: key 3 packs turn dark the moment 64 comes on, which is while the hero is still in 985. In Act 1 the castle inside is never tinted, day or night. The shops and houses of both villages keep their own light by day and by night.

### F12. Captions and movies

| Number | Text | Where in Act 1 |
| --- | --- | --- |
| 3 | Examine | signs of 691, 1066, 696, 1023, 893, 842, 822, 1230, 706, 956, 934, 714 |
| 4 | Use | pump (909), grate and wheel side (1023), levers (1098, 1173, 822) |
| 5 | Spin Wheel | 1023 |
| 6 | Open | clogs (1171), cages (956), the shut door (893) |
| 8 | Talk | people |
| 12 | Fill water bucket | pump |
| 13 | Enter | doors that a script opens: 1023, 1098, 1163, 1173, 842, 706, 956 |
| 25 | Save Game | save points |
| 26 | Exit | shops and houses, 1098, 1163 |
| 27, 28 | Catch Miamouse, Drop Miamouse | 1163 |
| 29, 30 | Need To Equip Proper Mote, Hit Chest To Open | sealed chest |
| 31, 32 | Read Book, Sleep | 1098 |
| 33, 34 | Yes, No | questions |

| Movie | Pack | When |
| --- | --- | --- |
| 88, 1 | 909 | New Game |
| 2 | 951 | first entry of the house with 119 on and 120 off, before Dad speaks |
| 3 | 691 | end of the first fight |
| 4 | 1023 | thief caught |
| 5 | 909 | Lucy missing |
| 6 | 951 | letter signed |
| 7 | 1098 | first rest, with 22; the second rest has no movie |
| 8, 9, 10 | 1098 | audience, knighthood, dream after it |
| 11 | 956 | arrival at the top, with 212 on and 214 off; then 985 is loaded |
| 12 | 985 | the start of Gnarfas's second phase; not shown when he is beaten before it comes |
| 13 | 985 | Gnarfas beaten |
| 14 | 985 | darkness, once; 956 shows it only if it has not been shown |
| 15, 89, 16, 18 | 1098, 1174 | escape |

Movies 40, 43, 44 and 48 also stand in packs of this act, but belong to Act 3.

### F13. Ticks that belong to people and sets

| Event | Ticks |
| --- | --- |
| Box entered, both slots taken | the thread looks for a free slot every tick, without limit |
| Set of a walking box shown | 150 ticks after its load the walkers start; until then they stand |
| Walker at the end of his path | taken away on the next tick; the next set comes when the last one is gone |
| Talk open when the set should change | the change waits, tick by tick |
| 1230 and 1023 walls: first contact | hero held in that tick, freed after the box is closed |
| 893, the bridge head (trigger 5) | works on every tick inside, not only the first: line, then he is walked back (part C, C6) |
| 842, trigger 3 | works on any tick inside; fade out first, with the hero still free for 61 ticks, then he is taken; the first line comes 45 ticks after the fade-in has ended (part C, C8.6) |
| Idle people | a gesture after a random time between two bounds of each person, mostly 3 to 8 s |

### F14. What a rewrite most likely gets wrong here

1. **"Enemies stand in 696, 837 or 851 that nobody remembers."** The sets on the disc were loaded because they exist. Rule: a set lives only when the pack's script loads it.
2. **"The village is full of soldiers and has no people."** With 10 on, three boxes still bring villagers, one at a time (F3.1).
3. **"The hero walks into the courtyard at night."** From 30 on its doors stay shut (part D, D2). The set of eight Minions on the disc is never met.
4. **"All Drackonacks are gone, and none come back."** The hunter's total jumped from below 25 to 40 in one hand-in: then 395 is on without 394, and no set fits, neither in 893 nor in 714 (High). That is the original's own trap. For an exact copy keep it; a kinder rewrite also sets 394. He needs at least 16 fangs in one hand-in for it, which are **only eight pick-ups**, so it happens in ordinary play. What is lost for good: the Drackonacks of 893 and 714, and with them every further fang; when 392 was not on before, the journal row of the hunt stays open. No reward and no other quest hangs on 394, so nothing else is lost. Every later hand-in says lines 6 and 15 again and pays nothing.
5. **"The Mayor does not answer after the raid."** Right: he has no talk until the village is saved (56). The briefing starts by walking to his house.
6. **"The camp or the raid never ends."** Count only the named entities: in 842 the Spearmen 12 and 13 do not count; in 800 the three men at the gate do not.
7. **"Three goods of the potion shop are there twice."** Same spot, two records.
8. **"Morag says nothing."** In the dark village that is right.
9. **"Killed enemies are back as soon as the hero crosses a box border in the woods."** The set is loaded anew, but the kill marks hold for the whole visit (F3). Only those left alive are there again.
10. **"The villagers all speak from the first visit."** Before flag 7 most have no line, and the box must not open empty.
11. **"People jump when the hero crosses the market."** Slots were freed on entering the next box. Rule: a slot is freed when the hero **leaves** its own box.
12. **"The glade turns dark in the middle of the boss fight's end, the tune only later."** Right: tint asks 64, music asks 64 and 216.
13. **"A raider follows a villager through walls or stops."** Spearmen 4, 6 and 8 keep a distance of about 5 to their villager; they become fighters by the notice test or by alarm of group 1.
14. **Dark overlay with alpha 75** instead of 28: much too dark.
15. **Dig 247 and map 47:** a "missing" map is no bug.
16. **"Motes lie everywhere in the village."** The luck gate was left out: with luck 0 none of the starred things of F8 is there.
17. **"The reward for the weeds comes too early or never."** The Spore Monster calls flowers from a stock of five. A stock flower that is not on the field counts as dead, one that is on the field counts as alive.
18. **"Too many enemies at once."** All members of a set were put on the field. Rule: at most six of a set in play, the nearest within 280 (F2).
19. **"The sword part is there again."** The count of things obtained was left out (F8).
20. **"The Magic Skull cannot be got."** Shared kill marks in the crypt (F3): the original's own fault, not the builder's.
21. **"Packs 947 and 1083 are silent."** Number 0 was taken for "none" (F10).

### F15. Test list

| No | Setup | Do | Exact result |
| --- | --- | --- | --- |
| 1 | any Act 1 state | walk all of 696, 837, 851 | no enemy, no petpet of a set |
| 2 | 909, new game | count | 5 Flower Monsters at (-1800, 915), 3 Whinnies loose |
| 3 | 909, 110 on, reload | lure Flower Monster 10 | it fights near its place and does not follow |
| 4 | 1066, 16 on | count | 2 Crokabeks, Brendel, Tourin |
| 5 | 1066, 18 on | list the loaded set | 5 Minions, no person |
| 6 | 1184, 82 off | enter box 3, kill two of set 1, leave the box, come back | the two are missing, the others stand at home at full health |
| 7 | 1184, 512 on, 513 off | enter the same box | set 2 instead of set 1; one enemy drops the Growth Pod, if none was ever obtained |
| 8 | 1225 before 1217 was ever loaded | walk in | nobody |
| 9 | 1023, 136 off | press at the food house | line 5 |
| 10 | 1023, 136 on, 137 off | walk to (390, 690) | Old Knight and Rory; from 137 on Rory and Vonkar |
| 11 | 1023 by day | stand in box 31 for three rounds | three sets in fixed order from a random start |
| 12 | 1023, 10 on | wait by the save point | Grizwuld or Wymond walks by; Archers do not harm him |
| 13 | 1140, 10 on | talk to Morag | nothing; buying works |
| 14 | 1140, 10,000 NP | buy the Sorcerer's Wand | line 0, no money taken |
| 15 | 1131, 203 off, on | look at the shelf | shield alone; shield and Knight's Plate |
| 16 | 893, 389 on, total 24, 394 off, 16 fangs in the bag | talk to Douglas | lines 6 and 15, 395 on, 394 off; **no Drackonack in 893 and 714 from then on** |
| 17 | 893, 389 on, total 24, 394 and 395 off, one fang | talk | lines 7 and 14, 394 on; in the same moment set 2 with nine places replaces set 1 with 18; of either at most six are in play |
| 18 | 893, 490 on, 491 off, 64 off, no vial ever obtained, reload | kill Poison Spyders and pick up their vials | the bag shows 2, 4, 5; with the third pick-up 491 comes on |
| 19 | 893, 193 off | walk to trigger 5 | line 59, walked back |
| 20 | 842, 54 off | kill 0, 1, 2, 4, 6, 8, 9, leave 12 and 13 alive | the scene with 198, 199 starts |
| 21 | 842, 54 on, 199 off | press Square at the Mayor | no line and no prompt; walking into trigger 3 gives 206 to 212; after it he is silent again |
| 22 | 842, 55 on | press at a shop door | line 195 |
| 23 | 800, 55 off | bring the Chieftain to half health | five Henchmen with bows on the rim; each starts to shoot only when he has noticed Tor himself (part C, C9.5) |
| 24 | 1056, 30 on, by a test start (no door leads there) | stand in the middle | Archers shoot from their places, Grunts leave toward negative x and z |
| 25 | 1056, 24 on, 174 off | look at the nests | no Crokabek |
| 26 | 1098, 27 on, 194 off | go into box 14 | Skarl and Torak 35 |
| 27 | 956, 64 off | stand between the cages | no captive; step into box 4: Ebard |
| 28 | 985, Gnarfas beaten, 64 just on | look and listen | dark tint, still the bright row's tune until 216 |
| 29 | 909 after the darkness (216 on) | look and listen | bright, bright tune |
| 30 | Map 28 held | step to (-1984.2, 1350.6) in 909 | Fyora's Potion; without the map nothing |
| 31 | 1230, any map held | step to (644.1, 52.9) | nothing |
| 32 | 934, listener at (-1246, 1005) | listen | insects at full volume up to 65, silent at 80 |
| 33 | 934, 371 on | kill the five placed flowers and the Spore Monster while one called flower lives | 372 stays off until that one is dead |
| 34 | 1023, luck 0 | search (388.4, 554.2) | no Smoke Mote |
| 35 | 800, 55 off, no eye patch | walk in and out again | the eye patch is in the bag |
| 36 | 893, set 1 | walk about, count at every tick | never more than six Drackonacks in play; when one falls, the next nearest within 280 comes |
| 37 | 893, no fang held | pick up one fang | two in the bag |
| 38 | 1023, sword parts taken, load the pack again | go to the three places | nothing lies there |
| 39 | 1159 and 1156, 30 on | list the characters | one Grunt each, no Kyle |
| 40 | 1074 | break the object at (438.7, 190.6), fewer than six skeletons in play | one Dumb Skeleton at that place |
| 41 | 1074, 481 on, 482 off, Dumb Skeleton 3 felled, then saved in the crypt and loaded | go to (595.3, 313.9) | exact copy: no Wizard, no skull |
| 42 | 1083, listener at (-569.1, 23.4, 1107.8) | listen | a bonfire at full cue volume up to 6, silent at 29; music plays |
| 43 | 1023, 138 on, 141 off | talk to Darol, on another load to Conely | 350; 324; the first of them sets 644 |

### F16. Open points

| Question | Default if unresolved |
| --- | --- |
| How far a walker without a mesh gets on his way toward negative x and z before a wall or a drop stops him (the direction is High) | let walls and drops stop him |
| Whether the idle Grunt of 1159 is ever seen (Medium) | leave him undrawn; he belongs to no alarm group |

Settled: 395 comes on without 394 after eight ordinary pick-ups (F14, 4). The fires of Cogham sound also after the raid (F10.1). An Archer of the dark village cannot hit a villager: enemies aim at the hero alone, and people are left out of every hit test (High; SPEC-0038).
