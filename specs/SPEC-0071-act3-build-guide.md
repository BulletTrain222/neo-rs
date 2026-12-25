# SPEC-0071: Act 3 build guide

- Answers: D1143 to D1167 (each part written from the game code and the disc by one reader and compared with them again by a second)
- Status: Draft
- Disc build: SCUS-97367 v1.00
- Confidence: per section

## 1. Summary and scope

This guide is the one place to read when building Act 3 (steps 3.1 to 3.72 of the roadmap, SPEC-0068). It has seven parts. All but the last follow the places in the order of play; the last holds enemies, people, shops, music and light of the whole act. Each part has its own checklist of the route, tick tables, a list of what a rewrite most likely gets wrong, tests, and open points with a default. Positions are (x, y, z) in the pack named; flags and numbers are decimal; 60 ticks are one second.

What all acts share stands in SPEC-0069 and is only pointed to here: the engine rules in its part I, how enemies wake, notice and fight in its part H, and the tests for movement and attacks in its section "Shared rules to test first when all enemies feel wrong". Traps of the story of all acts are collected in SPEC-0068, "Ways to get stuck", and in SPEC-0069 part K.

If a part and an owning spec disagree about a detail of this act, the part holds: it was written later and compared twice.

| Part | What | Steps | Packs |
| --- | --- | --- | --- |
| A | The landing, Brightvale, the library | 3.1 to 3.11 | 886, 704, 880, 702, 753, 758, 777 |
| B | Bogshot Swamp, the bridge, Market Town, the Black Keep and its Knight | 3.12 to 3.22 | 735, 722, 745, 752, 699, 1230, 880, 991, 986, 989, 1017 |
| C | Werelupe Woods, the crypt, the burrows, the Werelupe King, Juppie's nest | 3.23 to 3.34 | 1250, 1257, 1247, 1244, 1255, 1245, 1246, 1184, 1220, 1217, 909 |
| D | The Abandoned Mines, Cogham, the Glade, the thieves' den | 3.35 to 3.46 | 893, 851, 822, 861, 864, 874, 842, 706, 956, 985, 1023, 1139 |
| E | Ancient Sewers, Oubliette, crypts, the Treasure Vault | 3.47 to 3.60 | 1129, 1130, 1080, 685, 1078, 1079, 1081, 1096 |
| F | The King's chambers, dark Faerieland, the trap of the tower | 3.61 to 3.72 | 1152, 1098, 1121, 1122, 1300, 1327, 1299, 1335, 1344, 1428 |
| G | Enemies, people, shops, things, music and light | all | all |

## 2. Where to look first when something is wrong

| What you see | Read |
| --- | --- |
| The player is shut in the throne room, or the books do not answer | Part A, A7 to A9 |
| The Gelert Assassin on the road stands still, or must be beaten | Part A, A10 |
| The bridge stays broken | Part B, B4 |
| Roberta walks against a wall for ever in the climb of the keep | Part B, B8: only her body may start that scene |
| A plate or a gate in the crypt does not hold | Part C, C5 |
| Nothing happens after the Werelupe King falls | Part C, C9: the pit |
| The way out stays shut after the Ixi Chieftain | Part D, D4, with the trap of the save |
| Guards still find a hero with the Tattered Cloak | Part D, D6 and D9 |
| No way across in the sewers | Part E, E3 and E5: rope targets |
| The gears do not turn, or cannot be solved | Part E, E4 |
| A wave of guards in the chambers never ends | Part F, F5: the hidden third Brute |
| The switches or the exit of the last hall do not answer | Part F, F11 |
| An enemy is missing, visible too early, or chases though it should stand | Part G, G2 to G5 |
| The hero stays frozen after a scene | SPEC-0069 part I; the tick table of the scene |

## 3. Suggested order of building

1. The engine rules of SPEC-0069 part I and the shared rules of enemies, with their tests.
2. The landing, Brightvale and the library (part A).
3. The swamp, the bridge and the keep (part B).
4. The woods and the burrows (part C), with the change between two separated heroes.
5. The mines, Cogham, the Glade and the den (part D), with the Cloak.
6. The sewers and the vault (part E): moving water, rope targets, gears.
7. The chambers and the tower (part F).
8. People, shops, music and light (part G) beside each place as it is built.

## Part A: the landing, Brightvale and the library (steps 3.1 to 3.11)

### A0. Scope and how to read this

This part goes from the start of Act 3 to the meeting with the Gelert Assassin on the road: the landing (pack 886), the road (704, 880, 702), the Outskirts (753), Brightvale Village (758) and Brightvale Castle with its library (777).

- Positions are (x, y, z) in units. "Distance" is horizontal unless said otherwise. 60 ticks are one second. A wait may be 1 tick longer or shorter than the tables where two script steps meet.
- "Record n" is entry n of the pack's own entry list. "Object n", "trigger n", "camera n", "effect n" and "line n" are the pack's own numbers. "Set n" is character region number pack + 1 + n.
- "First contact" means the first tick of the hero's touch: standing in a trigger when a condition becomes true does nothing (SPEC-0069, part I, section I3.8). "Every contact tick" means again on each tick of the touch.
- A message is a value left for the next level (which door he came through). It is not saved.
- How enemies wake and fight: SPEC-0069, part H, sections H1 and H3 to H6. The Gelert Assassin: SPEC-0013. Heroes, swap and death: SPEC-0053 and SPEC-0055. Shops, signs and side people: SPEC-0045 and SPEC-0059.
- **Arrival camera, in all parts of this guide.** Where a part gives only a distance for the normal camera, the angle is 0, and angle 0 is the side the hero faces: the eye stands in front of him, at his feet point plus the distance times his facing, raised to 3.5 above his feet, nearer if a wall is in the way, and looks back at his face. The camera does not swing round by itself; the ordinary follow only brings the distance to its usual value (SPEC-0027, First-frame eye for the angle form). Where it is put behind him, the part says so. High.
- Of every pack of this part, part G lists: sounds (G10.2), places where the music swells (G10.3), tint (G11), books (G12), fires, falls and other effects (G16), deadly ground, water and bounce pads (G17), captions of doors (G18), chests with their element (G8).
- Confidence is High unless a line says otherwise. Nothing here was watched in the running game.

### A1. The route as a checklist

| Step | Place | What the player does | What comes on |
| --- | --- | --- | --- |
| start | 1327 | Square at the landing door, with 240 on and 245 off | 245, 246, 247, 248; both heroes, free swapping |
| 3.1 | 886 | Kills 2 Archers and 1 Brute | 250, movie 32, the road opens |
| 3.2 | 704, 880, 702, 753 | Walks to the castle gate, Square | movie 33; 68 and 251 when 758 starts |
| 3.3 | 758 | Crosses the village, Square at the castle door | - |
| 3.4 | 777 | Walks up to the throne doors | movie 34; he then stands inside, before the king |
| 3.5 | 777 | Walks back to the throne doors from the inside | movie 35; 252 and 69; he stands outside, library open |
| 3.6 | 777 | Steps on the plate in the library | way to book 1 (no flag) |
| 3.7 to 3.10 | 777 | Reads books 1, 2, 3, 4 | 253, 254, 255, 256 |
| 3.11 | 777, 758, 753 | Leaves; meets the Assassin on the road | movie 36, a short fight, movie 37, 258 |

All these flags are saved and never go off again. Only one thing on this route is not saved and matters: the bookcases (A9.6).

### A2. The start of Act 3

It happens in pack 1327, at the landing door, on Square, when 240 is on and 245 is off. In this order:

1. A message for the map screen is left. Flags 245, 246 and 247 come on; 400, 223 and 397 come on if they are off.
2. Movies 27 and 29 are queued.
3. The Act 3 start rule runs:
   - Swapping becomes free and flag 248 comes on.
   - The stash is merged into the bag. For each hero, an **empty** weapon, body, cloak or shield place takes the stash item; a filled place stays as it is. All counted general, quest and charm items are added, each up to its carry limit. The two purses are added. The stash is then empty.
   - Tor is loaded again and becomes the selected hero. Fights, effects and the petpet end.
   - Both heroes get full health and full magic and lose every status.
4. The Act 2 dark flags 74, 57, 49, 93, 85, 31, 19, 11, 83 and 4 come on, which make the Act 3 enemies appear.
5. Movies 90 and 30 are queued, and pack 886 is set to load after them.

The player sees 27, 29, 90, 30, then the landing. Base values are 150 health and 90 magic for Tor, 120 and 150 for Roberta, plus what each has earned. Example: Tor's sword was stashed and Roberta holds a wand; afterwards each holds the own weapon. With 40 Neopoints stashed and 1,240 in the purse there are 1,280.

If a hero dies while the other lives, the other takes over on the spot and the fight goes on. The game is over only when both are down (SPEC-0053, SPEC-0055).

### A3. Pack 886: the landing (3.1)

#### A3.1 Arrival and place

- The hero stands at record 0 (1028.9, 46.7, -589.0), looking along -z. He is free at once. No script fade and no line of welcome. Tor is selected.
- The lake is behind him, toward higher z (x 830 to 1201, z -662 to -357, bed near y 42.9). Deep water kills both heroes at once and there is no respawn: game over.
- One save point, (1094.0, 49.7, -646.7).
- Object 3 is the barrier on the road, near (996 to 1016, z -657 to -675), top at 69.5. It is there and solid while 250 is off.
- While 252 is off, side walls close the way into the Werelupe Woods. They belong to wall mask 1, as on the whole road.

#### A3.2 Who stands here

One set is picked at each load. The first true row counts.

| Flag | Set |
| --- | --- |
| 52 on | 3 |
| 51 on | 2 |
| 50 on | 1 |
| 251 on | 0: Minion Warriors, Magician, Grunts, Wizard |
| 250 on | 4: one Minion Magician |
| none | 5: the three guards |

So the guards are there only before 250, and after the first entry into Brightvale Village (251) the landing holds a new, mixed group.

#### A3.3 The fight

| Guard | Place | Health |
| --- | --- | --- |
| Minion Archer 16 (flies) | (1037.4, 60.3, -623.5) | 40 |
| Minion Archer 17 (flies) | (1047.5, 60.3, -624.0) | 40 |
| Minion Brute 18 (keeps his post) | (1039.4, 60.3, -637.8) | 300 |

- They stand on a terrace 13.6 above the hero, 35 to 50 away, and look toward him. They are visible from the start. The script makes the two Archers visible and then hostile as soon as they are loaded: they take the hero's place at that moment, play their alert and fight, without a notice roll (SPEC-0069, part H, H3, path D). The Brute is only made visible; he wakes by the normal rule.
- The fight has no start scene, no closed gate behind the hero and no waves. Only the barrier keeps him from leaving by the road.
- **A guard counts as dead by the kill memory of the pack** (SPEC-0006). Any hero, any weapon, any order. A guard already killed stays dead after a save and load, so nobody gets stuck.

Two helpers run together on every tick while 250 is off:

| Helper | When | What |
| --- | --- | --- |
| Hint 1 | once, 300 ticks after the start | if Roberta is **not** selected: line 1 (swap to Roberta and shoot the flyers). If she is selected, the hint is used up without a line |
| Hint 2 | once, after hint 1 is used up (so never in the first 300 ticks), when Roberta is selected, both Archers are dead and the Brute lives | wait 2.0 s, then line 3 (swap to Tor), also when the Brute has died in those 2 s |
| End | when all three are dead | see below |

They share one routine. While a hint is open or its 2 s wait runs, the end test waits too. A player who kills all three within the first 300 ticks sees no hint. A guard whose set is still being read counts as not dead.

#### A3.4 The end

| Ticks | What |
| --- | --- |
| 0 | the barrier goes; 250 on |
| 0 to 360 | nothing; the hero is free |
| 360 to 421 | fade to black, 1.0 s |
| then | movie 32 |
| +1 | one clear picture, then black at once and a fade in of 1.0 s (the movie wipes the first fade; the script asks for this one a tick later); the hero is already free |

The pack is **not** loaded again after the movie. The hero stands where he was. A save made in the 6 seconds loses only movie 32; the road stays open.

#### A3.5 Other triggers

- Trigger 5, a box at the barrier, centre (1009.0, 63.9, -663.7), about 32 long, 12 deep and 10 high, turned with the road: first contact with 250 off shows line 6 (cannot leave while the creature flies).
- Trigger 2, the sign near (897.7, 65.4, -1025.4): "Examine" prompt, Square, line 7 (Werelupe Woods).
- Trigger 0, a turned box, centre (904.5, 71.3, -1066.3), 25.8 high; it lies within x 878.1 to 931.0, z -1077.4 to -1055.2: first contact with 252 off shows line 8 (this is not the way).
- The pack holds lines and a camera for a scene with a fleeing magic creature. Nothing starts it. Do not build it.

### A4. The road: packs 704, 880 and 702 (3.2)

These load by walking, one next to the other. No door, no fade, no movie.

**704.** Only land and one Wind Mote at (1400, 125.6, -1014.9). No script.

**880, the Crossroads.**
- Enemies at this time: a Minion Wizard, a Brute, three Archers and a Magician. None has to be killed.
- Gord the Merchant stands at (1824.8, 164.7, -937.7) and sells maps (A4.1).
- Three signs with Square: lines 21 (Meridell), 22 (Market Town), 24 (Bogshot Swamp).
- First contact near (1570.2, 156.4, -864.7) with 252 off: line 25, this is not the way.
- The town door at (1346.6, 83, -385.9) and its three Dark Knights: A4.2. Not part of the route; on the first visit the walls keep the hero away from it.
- One save point, (1666.7, 160.0, -927.6).

**702.** A sign near (1843.3, 161.1, -869.3), Square, line 3 (Brightvale Castle). If 252 was off at the load, first contact near (1981.7, 164.3, -972.5) shows line 5. No enemies.

**Side roads.** While 252 is off, wall mask 1 is on in 886, 880, 702 and 753 and closes every way that is not the road to the castle. It is decided when a pack loads. After 252 all of them are open.

#### A4.1 Gord's stall in 880

**He calls out.** Two spheres stand on one centre, (1815.6, 166.2, -933.3): radius 20 and radius 75. First contact with the small one makes him speak once. He may speak again only after the hero has newly entered the large one, so the player must first go farther than 75 away. Lines in turn: 3, 4, 5, 4, 5 and so on with 67 off; 0, 1, 2, 1, 2 and so on with 67 on. The first line of each group is said once per load. The call is made in the name of the Gord of set 0. With 50, 51 or 52 on another copy of him stands there: the line still opens by itself, but it has no talk partner, so neither he nor the hero turns, and the box shows the name stored with the line.

**He sells maps.** A talk offers the first map of this list that the hero does not have:

| Order | Map | Price | Question |
| --- | --- | --- | --- |
| 1 | 1 | 250 | line 6 |
| 2 | 8 | 250 | line 7 |
| 3 | 30 | 250 | line 8 |
| 4 | 27 | 300 | line 9 |
| 5 | 18 | 400 | line 10 |
| 6 | 3 | 300 | line 17 |
| 7 | 6 | 300 | line 18 |
| 8 | 11 | 400 | line 19 |

| Answer | Result |
| --- | --- |
| no | line 16 |
| yes, too little money | line 15; nothing changes |
| yes, enough money (the exact price is enough) | the map is given, the price is taken, line 14 |
| all eight owned | no question; lines 11, 12, 13, 12, 13 and so on |

All eight together cost 2,450. Gord stands there in every set of 880. **With 51 or 52 on he has no talk**, so no maps can be bought from him then.

Goods with their own price also lie on the stall (SPEC-0050): they are bought at the goods, not by talking.

#### A4.2 The road to the town door in 880

Two volumes act as one: a sphere at (1432.4, 77.7, -571.5), radius 77, and a box over the last part of the road, centre (1389.0, 86.7, -459.6), 46.8 wide and 171.1 long. It starts on the first contact with either and ends when the hero is out of both.

| Flag 296 | On entering | On leaving both |
| --- | --- | --- |
| off | the whole normal set goes, Gord too; three Dark Knights come at (1353.5, -384.8), (1341.6, -391.7), (1405.6, -489.1) | the Dark Knights go; the normal set is read again |
| on | nothing | the normal set is read again |

When all three Dark Knights are dead, in any order, 296 comes on, in the pass after the last blow. One killed earlier stays dead while 880 is in memory and after a save; if the hero walks so far that 880 is given up, all three stand there again (part B, B6.2). The door then loads pack 991. With 296 off it shows line 20. The full rules of the fight and of the gate, with its pauses after a press, are in part B, B6.2 and B6.3.

### A5. Pack 753: the Outskirts and the gate (3.2)

- Enemies: three weak Skeletons far from the gate, at (2064.8, -538.7), (2087.4, -498.5) and (2034.6, -507.5). Two guards stand at the gate, Marrok (1768.7, -25.4) and Dubric (1790.8, -33.3). They have lines for Tor and lines for Roberta. Before the castle: Tor hears three lines in turn from each, Roberta one line from each (33 and 16).
- With 252 off at the load, first contact near (2022.4, 86.7, -255.5) shows line 36.
- Two save points, (2095.0, 80.2, -577.6) and (1739.7, 79.3, -266.0). Both lie outside the circle of A10.
- **The gate** at (1780.5, 80.2, -16.1): prompt "Enter", Square. No flag shuts it. With 68 off, movie 33 plays and then 758 loads. With 68 on, 758 loads directly, and the gate takes no second press for 3 s.
- A character set for flags 427 and 428 exists. Nothing turns 427 on: do not build it.

### A6. Pack 758: Brightvale Village (3.3)

- **Every** start of the pack turns 68 and 251 on. No talk or movie is needed. So the landing already changes its enemies from here on (A3.2).
- The hero arrives at record 13 (1782.8, 83.7, -2.2) from the gate, and at record 12 (2077.8, 83.2, 499.7) from the castle.
- The castle door is at (2085.3, 81.3, 510.2), 21.4 wide: "Enter", Square, no flag. The road there is open; nothing hostile stands in the village.
- The gate at (1776.8, z -14.1) leads back to 753.
- **The yard inside the gate is a piece of its own, pack 797** ("Brightvale Outskirts"), x 1731 to 1860, z -45 to 44, height 82. It is in memory with the village. The arrival place itself has village ground, so the hero starts in 758; where the village has no ground, for example at (1740, 82, 0), 797 becomes the current pack, without a load screen, and 758 again when he walks back. While 797 is current the original still runs the people of 758 but **does not draw the village** (SPEC-0006, block pairs). 797 has no person, enemy, thing to take, door or save point; its scene script is never started. Music: stream 5, the bank that plays, block 6, no dark version (High for the data and the rule; Medium-High for where he steps over, computed).
- One save point, (1857.7, 83.1, 228.8). **It is the last one before the library**: 777 and 793 have none.
- Nothing below is needed for the route. Full rules: SPEC-0045 (pack 758), SPEC-0059 (sections 2 and 5), SPEC-0006 (zone loads).

#### A6.1 Who stands in the village

Always there: five guards (Wallace, Kris, Lisle, Piero, Jack), and one Miamouse, picked at random from ten places at each load.

All others come by zone. First contact with a zone's volume loads its people; they go when the hero leaves that volume. **Only two zones can be filled at a time.** A third one waits until one of the two is left, and then loads. Nothing about the people is remembered.

| Zone | Volume | People |
| --- | --- | --- |
| 0 | group member 1 | Harry, Lady Margo |
| 1 | group member 0 | Lord Cedrick, Sir Caradoc |
| 2 | group member 2 | Velhar (wheel game), Lady Deborah |
| 3 | group member 3 | walkers: Lilly and Corwill, or Minerva and Flaebert |
| 4 | trigger 11 | Gillian, Toby |
| 5 | trigger 12 | Syd (obstacle course), Cinthia; with 540 on their other set, with her petpet |
| 6 | group member 4 | Sir Drew |

**The walkers of zone 3.** The first pair is Lilly and Corwill in two loads out of three. Each round: the pair is loaded, stands for 150 ticks, then both walk their paths. Each one vanishes at the end of the own path. When both are gone the other pair comes. This goes on until the hero leaves the zone.

A flag that changes a zone's people (540) shows only when the zone is loaded the next time.

#### A6.2 The wheel game (Velhar)

- The place to stand is a box, centre (2102.0, 92.1, 228.7), with a Square prompt. The fee is 25 Neopoints (line 319 asks; line 335 if he has less).
- Eight fields, five lit, three dark. The wheel speeds up; from its full speed on, Square stops it at once.
- The field that counts is the one **at the bottom**, although the needle is at the top.
- Lit: the player wins and that field goes dark. Dark: all is lost.

| Wins in a row | Paid if he stops here | Question | Line on stopping |
| --- | --- | --- | --- |
| 1 | 45 | 320 | 326 |
| 2 | 65 | 321 | 327 |
| 3 | 105 | 322 | 328 |
| 4 | 175 | 323 | 329 |
| 5 | 325, paid at once | none | 324 |

- The payment is one sum, not added up over the wins. Flags: 536 after a loss, 537 after stopping, 538 after five wins. They change only what Velhar calls out.
- His call: spheres of radius 20 and 100 on (2105.1, 88.6, 236.7), same rule as Gord's (A4.1), but he has only two calls per load and is silent afterwards.

#### A6.3 The obstacle course (Syd)

- Talking to Syd offers a run. It costs nothing, although his calls name a price.
- On "yes": fade, the hero is put at (2016.0, 88.3, 157.1), "Begin!" (line 157). The clock starts when that line is closed and counts up, at most to 600 s.
- Four plates each break one wall, the first time they are touched. They also work without a run.
- The finish is a flat box, centre (2003.4, 86.2, 156.5). Its gate first plays for 21 ticks, and only then does the clock stop: those ticks count.
- The result comes at Syd's box, centre (2017.0, 93.5, 166.5), on first contact after a finished run. The time is cut to whole seconds.

| Step | Needed | Goal | Flag | Paid once | Won / lost line |
| --- | --- | --- | --- | --- | --- |
| 1 | - | 180 s or less | 431 | 500 | 153 / 156 |
| 2 | 431 | 90 s or less | 433 | 1,000 | 152 / 155 |
| 3 | 433 | 45 s or less | 435 | 2,000 | 151 / 154 |

One run gives one step only: a first run of 40 s turns on 431, not 435. With 435 on Syd offers no more runs (line 147).

#### A6.4 Signs and doors

Ten signs with Square: the armoury 340, fruit shop 341, motery 342, map shop 343, potionry 345, the course 346, and four inside the course, 336 to 339. The sign of the Petpet Bookshop **does nothing** in the original: its place is taken by a hidden switch that lets Syd call out again.

Besides the gate and the castle there are six doors into shops. They have no flag. Each door takes no second Square for 3 s.

### A7. Pack 777: the castle, first visit (3.4 and 3.5)

#### A7.1 The place

- The entrance hall is at z near 0. The throne room lies straight ahead at the far end (z -161 to -216, floor 36 to 38). The library lies on the side of lower x (x -63 to -220, floor 30). A gallery at y 58 leads to the princess's rooms, pack 793.
- The hero arrives at record 0 (1.2, 32.6, -0.7), looking along -z, camera distance 15.
- Two throne doors stand at z -160.2. Two pairs of library doors stand at x -26 and x -54, z -56.
- **With 252 off all six doors are shut and solid.** With 252 on at the load all six are open. The later hall fight (592 on, 593 off) is an exception and belongs to a side quest.
- With the doors shut there is no way into the library, also not from the gallery, and no way into the throne room.

People on the first visit:

| Who | Place |
| --- | --- |
| Herald Johfrit | hall, (1.3, 30.1, -91.8) |
| Guards Burhold and Chester | before the throne doors, (6.5, 35.9, -156.0) and (-4.1, 35.9, -156.1) |
| King Hagen | throne room, (1.4, 37.9, -199.4) |
| Sir Drysdan | throne room, (15.0, 36.0, -174.5) |
| Sir Kaherdin | throne room, (-8.0, 38.0, -195.7), as long as 591 is off; lines 226 to 228 for Tor, 229 to 231 for Roberta |
| Lore the Librarian, Lady Bovonova, Lord Sydney | library, (-111.8, -57.5), (-147.1, -18.5), (-144.7, -95.7) |

#### A7.2 The two scenes at the throne doors

Trigger 0 is one box: x -6.7 to 9.6, y 35.6 to 49.1, z -167.2 to -152.6. The shut doors stand in its middle, so it can be touched **from both sides**. It works on first contact with 252 off. Which movie plays depends only on whether 34 has played in this visit.

| | First time (from the hall) | Second time (from the throne room) |
| --- | --- | --- |
| 1 | fade to black, 31 ticks | fade to black, 31 ticks |
| 2, in one tick | movie 34 asked for; hero to record 2 (0, 38.8, -192.2), looking +z: **inside**, behind the shut doors; the visit is marked; a fade in asked for | movie 35 asked for; hero to record 3 (1.4, 37.5, -145.7), looking +z: **outside**, in the hall; 252 and 69 on; a fade in asked for; the four library doors start |
| 3 | the movie plays at the end of that pass; the game stands still | the same |
| 4 | the picture is clear **at once**, the hero idle and free, the camera level with him, 10 behind | the same; the library doors now swing open, about 117 ticks |

**There is no fade in after these movies**, though the script asks for one: the end of a movie wipes the fade (SPEC-0026, Playback and handoff). The castle always has a joining piece in memory, 793, which is read again behind the movie; that places the camera (SPEC-0026, The common case).

The script does not hold the hero during the fade to black either: he can still walk in those 31 ticks, and it changes nothing. The box takes no new contact until its running scene has ended.

Between the movies he is shut in with the king, Drysdan and Kaherdin. He may talk to them. Then he walks toward the doors, touches the box from the inside, and movie 35 plays. There is no other way out and no hint line.

After movie 35:
- The throne doors stay shut for the rest of this visit. The king can be reached again only after leaving and coming back.
- The castle exit is now refused until all four books are read (A9.5).

Leaving is possible before movie 34. Nothing is remembered in the pack: a new visit starts with 34 again.

#### A7.3 The king's talks

Three lines per talk, taken in turn, except where a number is given. The first true row counts.

| Flag | Lines | About |
| --- | --- | --- |
| 319 | 61 to 63 | the wand is back |
| 305 | 64 to 66 | a way into the dungeons |
| 304 | 67 to 69 | later Act 3 |
| 303 | 70 to 72 | later Act 3 |
| 302 | 73 to 75 | later Act 3 |
| 284 | 76 to 78 | later Act 3 |
| 274 | 79 to 81 | later Act 3 |
| 267 | 82 to 84 | later Act 3 |
| 279 | 85 to 87 | later Act 3 |
| 301 | 88 to 90 | later Act 3 |
| 76 | 91 to 93 | Bogshot is free |
| 258 | 94 to 98 (five) | the assassin; get the bridge builder from Bogshot |
| 256 | 99 to 101 | the Darkest Faerie, Fyora's Rod, Altador |
| none | 102 to 104 | the purple clouds; heard between movies 34 and 35 |

The talks turn no flag on. The order of the rows is not the order of the story: keep it as it is.

Drysdan has his own lines, with a set for Tor (121 to 123) and one for Roberta (124 to 126) before 258. The guards at the doors, the herald and the three readers also change with 252, 253 to 256 and later flags (SPEC-0045, pack 777).

### A8. The library: what is there

- Floor 30.0, bookcase tops 44.3, pedestal tops 50.0. Three ladders lead up to the bookcase tops (A9.4).
- Four books lie on pedestals. A bookcase must slide before the next book can be reached. The order is forced **only by the solid bookcases**, not by flags.
- Objects 8 to 15 are bookcases (205 ticks of movement; object 12 only 65). Object 12 carries a ladder which must move 1.6 units with it.
- Objects 14 and 15 are **one** bookcase in two parts of its way: 14 is shown first, 15 is hidden and must not block until book 2.

At each load, by flags. "Start" and "moved" are the two ends of the way of each object:

| Flag | Off | On |
| --- | --- | --- |
| 252 | plate 7 and bookcases 8, 9 at their start | plate down, 8 and 9 moved: **the way to book 1 is open without the plate** |
| 253 | 10, 11, 12 at their start; glows as placed | 10, 11, 12 moved; glows 12 and 13 off; no hint scene |
| 254 | 13 and 14 at their start | 13 moved; 14 moved, but only while 255 is off; glow 14 off |
| 255 | 15 is not touched: hidden and not solid | 15 moved, shown and solid; 14 hidden; glow 15 off |
| 256 | - | glow 16 off |

In the original only the first load (all off) and the later loads (all on) occur, see A9.6.

Exact places are in SPEC-0028, section 7.2, and SPEC-0045, pack 777.

### A9. The library puzzle (3.6 to 3.10)

#### A9.1 The hint

Trigger 1 is a thin box in the corridor between the two pairs of doors, x -40.7 to -40.0, z -62.1 to -48.9. First contact with 253 off, once per load:

| Ticks | What |
| --- | --- |
| 31 | fade to black |
| 655 | camera 4 flies through the library; the fade in runs during its start |
| 31 | fade to black, normal camera |
| 0 | line 241 (the books on the upper shelves), while the picture fades in |

The hero is held by the camera and then by the line. The scene takes about 12 s before the line.

#### A9.2 The plate

Trigger 4, x -62.5 to -58.4, z -87.6 to -83.8, floor y 30.5. No button. It works once per load, only with 253 off.

| Ticks | What |
| --- | --- |
| 0 | sound 8; the plate goes down, 17 ticks |
| 17 | its glow (effect 12) ends; bookcases 8 and 9 start to slide |
| 18 | sound 9; camera 5, 255 ticks, hero held |
| 273 | normal camera, sound 9 stops, hero free |

No line. It also turns 252 on, which is already on here. The two bookcases now join the ladder at (-74.5, -114.9) to the pedestal of book 1.

#### A9.3 The books

Each book has a box in front of its pedestal top. The hero must press Square while he touches it. The test is made on every contact tick, so he can walk in first and press later. It needs the own flag off and 256 off.

**The level script shows no prompt, but the book itself does.** On each of the four pedestal tops stands also an ordinary readable book (part G, G12), a small upright cylinder of radius 1 and height 3 in the middle of the box: value 53 at book 1, 54 at book 2, 55 at book 3 and 56 at book 4. So while the hero stands close to the middle the caption is "Read Book", and one press of Square does two things: the book reader opens with that text and the world stands still, and the steps below go on when the reader is closed with Cross. At the ends of the box, more than about 2 from its middle, Square does only the second. These books can be read again at any time, also after 256. Both tests look at the same new press of the same controller in the same tick: first the hero's own step takes the book, then the script starts its steps and waits one tick; before that tick comes, the reader has opened and the world stands still. So one press always does both when the caption shows. Only on the first tick in the book's cylinder, before the caption, does a press do the steps alone. High for the places, both rules and their meeting in one press (from the code, not played).

| Book | Trigger box (x; z), near y 50 | Bookcases | Camera | Glow off | Flag | Line, spoken by Roberta |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | -141 to -136; -125.8 to -124.5 | 10, 11, 12 | 6 | 13 | 253 | 237: Altador |
| 2 | -141.2 to -136.2; 11.8 to 13.1 | 13, 14 | 7 | 14 | 254 | 238: Queen Fyora and the rod |
| 3 | -218.3 to -217.0; -57.7 to -52.7 | 15 | 8 | 15 | 255 | 239: the rod is in Meridell |
| 4 | -137.0 to -135.8; -58.1 to -53.2 | none | none | 16 | 256 | 240: the vault under the castle |

Order inside books 1 to 3: wait 1 tick, wait until no line is open, glow off, bookcases start, wait 1 tick, sound 9, camera (255 ticks, hero held), normal camera, sound off, **flag on**, line. The bookcases take 205 ticks, so they stand still before the hero is free. After the camera of book 2, object 15 appears where object 14 has stopped, and 14 goes; the player must see no change.

Book 4 has no camera. The flag comes on after about 1 tick, then the line shows.

The lines are Roberta's, whichever hero is selected.

#### A9.4 The ways

The corner points were computed from the floor, wall and ladder data (Medium-High). "Hang" means: jump at the pedestal, catch the edge, pull up.

| To | Way (x, z) |
| --- | --- |
| Book 1 | ladder (-74.5, -114.9); walk (-98, -109); jump (-98, -95); (-110, -95); jump (-120, -105); (-124, -117); hang (-136, -123) |
| Book 2 | ladder (-74.5, -22.7); walk (-77, -24), (-97, -22); jump (-97, -8); (-109, -4); jump (-121, 0); (-125, 4); hang (-137, 10) |
| Book 3 | ladder (-198.3, -109.2); walk (-194, -106), (-194, -88); jump (-180, -88); (-180, -76); jump (-184, -62); (-202, -58); hang (-216, -58) |
| Book 4 | the ladder and way of book 3 as far as (-184, -62); then along bookcase 15 to (-154, -58); hang (-142, -52) |

Before its bookcase has moved, each book is out of reach by every walk, jump and hang; afterwards it is in reach.

**Wrong moves.** There are none that lock the puzzle. A fall from 44 to 30 or from 50 to 30 lands on the floor, and he climbs again. Either hero can do all of it.

#### A9.5 The exit

The castle door at (1.4, 29.7, 7.9), 21.5 wide, Square:

| Test, in order | Result |
| --- | --- |
| 252 on and any of 253 to 256 off | line 235 (the books must be read first); no load |
| 592 on and 593 off | line 236 (save the king); no load |
| else | 758 loads |

After any of the three it ignores Square for 3 s.

#### A9.6 What is kept

- The books are kept by their flags. A load of the pack shows the bookcases as in A8.
- The plate is kept by 252: after a new load it is down and its two bookcases are moved.
- There is no save point in 777 or 793, and the exit is shut between 252 and 256. So a save holds **either none or all** of 252 to 256. A rewrite that saves anywhere must handle each middle state. With 252 on and 253 off the way to book 1 is open after a load. With 254 on and 255 off the original's rule would show object 14 moved and leave 15 hidden, and book 3 then moves the hidden one; such a rewrite should show 15 at its start and hide 14, as directly after book 2.

### A10. The road outside the gate (3.11)

#### A10.1 This is a fight, not only a scene

Between movies 36 and 37 the player has control and the Gelert Assassin **really attacks**. The meeting is short because it ends by itself very early. SPEC-0013 calls the rules in force here "script control clear" (flag 258 off when he is created). This meeting is the place where that branch plays on the normal route. The later glade fight uses the other branch.

#### A10.2 Arrival

Leaving the castle and the village leads to 753 at record 0 (1780.8, 83.2, -29.2), looking along -z. Camera distance 5. After 30 ticks, once in the game, lines 34 (Tor: follow the Meridell crests) and 35 (Roberta: the bridge) show, and 660 comes on. They test only 660: a player who walks out of the village **before** the castle hears them then, and not again after the library.

The meeting is armed when 753 **loads** with 256 on and 258 off. Then the Assassin is loaded but not active: not seen, not hittable.

#### A10.3 Start

Trigger 1 is a sphere at (1804.5, 70.6, -143.9), radius 60. It covers the road just outside the gate. On any contact tick, if movie 36 has not played, all on one tick and before the first picture:

1. Movie 36 is queued.
2. The hero goes to record 3 (1798.5, 81.6, -127.6), looking along (0.33, -0.94), toward the Assassin. Camera distance 5, behind him.
3. The Assassin becomes active at (1806.6, 83.4, -150.8), 24.5 away.
4. A ring of 34 fire effects (15 to 48) starts, 53 to 57 from the centre of the sphere.

After the movie the hero is free at once. No boss music call, no closed gate, no refill of health.

#### A10.4 The fight

- The Assassin has 800 health and uses his first pattern. He walks up from more than 20 away, then throws daggers, lunges, swings, dodges and deflects as in SPEC-0013. His slip timer starts no slip in this branch; a slip can come only after a dodge, after a blocked sword, or after he was pushed at the edge of his ground.
- He does **not** wait for a script. The wait pose of the glade fight does not occur.
- The fire ring is only drawn. It does not hurt and does not stop anybody (Medium-High: no script or volume belongs to it).

**It ends on the first of these:**

| End | Exact test |
| --- | --- |
| He was hit enough | his hit count is **above 2**. A melee hit that lands counts 1. A shot that lands counts 2 (1 for the shot, 1 for the flinch). So 3 melee hits, or 2 shots, or 1 shot and 1 melee hit |
| The hero is hurt | the **selected** hero has less than 0.55 of full health: with base values Tor at 82 or less of 150, Roberta at 65 or less of 120 |
| The hero leaves | he no longer touches the sphere: at road height about 60.5 or more from its centre |

Notes:
- Hits he dodges, blocks or deflects do not count. **A sword swing is almost always dodged**: while he stands, circles or throws, a swing begun within 12 units and facing him is dodged about 100 times in 101. Melee hits land when he is busy: in his lunge, after a blocked sword, in his laugh. So in practice the meeting mostly ends by shots, by a hurt hero, or by walking away.
- One swing counts once. While he flinches he cannot be hit again.
- A shot that only breaks off his healing or starts a slip counts 1, not 2.
- Damage done to him does not matter; he cannot be killed first with normal weapons.
- The health test is made on every tick, from the first tick he acts. A hero who arrives with less than 0.55 health sees movie 37 almost directly after movie 36. The same happens when the player swaps to a hero that is hurt.
- The largest single hit is far below 0.55 of full health, so a hero with base health does not die here.
- Both ends by fighting work through the pack's script value 0: the Assassin turns it on, the pack's watch routine sees it.

#### A10.5 End

On one tick: movie 37 is queued, the Assassin goes, 258 comes on, the fire ring stops. After the movie the hero stands where he was and is free. No reward.

258 changes talk (guards, king) and the journal, and it decides which rules the Assassin follows in the glade.

#### A10.6 The watch routine, per tick

It runs while 258 is off and the meeting has started.

1. If script value 0 is on: end.
2. Else, if script value 2 is off: the hero is outside; turn 0 on and end.
3. Else turn 2 off. The sphere turns it on again on each contact tick.

### A11. Afterwards

- 777 again: all doors open, exit open, king and Drysdan in reach. The books do not answer any more.
- 753 again: the ring, the sphere and the Assassin are gone. The two guards speak of the assassin (256 on: "I heard something"; 258 on: "we keep an eye out").
- 886, 880, 702, 753: side roads open. 886 holds set 0.
- Next is the bridge and Bogshot (step 3.12).

#### A11.1 Optional: the Dungeon Ruins (pack 790)

A ruin with undead and six chests, open as soon as the side roads are (3.5). It has no journal row, no people, no save point, no loose Motes, and no flag of its own. Everything here is High unless marked. Enemies: part G, G2; sets: G3; chests and jars: G8.

- **Way in.** On foot from the coast road (703), at its north edge near x 2078, z -683, height 77. The ground is one with the road: no door, no button, no load screen. The ground cells of 703 between x 2022 and 2172 and z -704 and -629 name the ruins as the pack to keep in memory. The same way leads out. The name of the area is "Dungeon Ruins".
- **View on the first entry.** Trigger 0, a ball of radius 9.8 round (2252.1, 63.3, -855.2) on the raised middle, once per load of the pack: fade to black in 0.5 s, 3 ticks of black, black bars at once, fade in 0.5 s, the hero walks to record 6 (2241.5, 53.7, -855.0) while camera 4 plays; when the camera has ended, the bars go in 1 s and the normal camera returns.
- **Plate and first gate.** Trigger 1, a plate at (2138.9, 44.9, -933.5), about 3.5 wide. Only a body counts, not a shot or a blow. The plate sinks (object 3, 21 ticks). If the hero has left it by then, it only comes up again (object 4, 21 ticks) and can be tried again. If he still stands on it, the gate at (2267, 45, -980) (object 0) rises by 9.0 in 61 ticks while camera 5 shows it; the gate then stays open, and the plate comes up when he steps off.
- **Two levers.** Prompt "Open", Square; Square already held down also counts. The hero walks to the lever and pulls it (clip 140), the lever turns (57 ticks), a camera shows the gate, the gate rises in 61 ticks.

| Lever | Hero stands at | Cameras | Gate that rises |
| --- | --- | --- | --- |
| trigger 14, an upright cylinder of radius 3.1 and height 5.4 at (2310.4, 44.8, -1019.9) | record 48 | 9 during the walk, 6 on the gate | object 1 at (2407, 45, -941), by 10.0 |
| trigger 15, the same size at (2125.3, 44.9, -857.3) | record 49 | normal during the walk, 7 on the gate | object 2 at (2108, 45, -860), by 9.0 |

- **What the gates hold back.** Behind the first gate lie, in one room (x 2267 to 2404, z -1026 to -934, floor 45), the first lever, chest 105 in the east and the sealed chest 117 at the north wall, (2312.9, 44.7, -943.7); nothing else is known to need a gate: from the road the hero can walk to chests 102, 103, 104 and 106, to the plate and to the second lever with all gates shut. The two lever gates only open shorter ways between the rooms, and with the lever at trigger 14 the way out of the first room to the east. So the way to both chests is the plate. Medium (worked out from the ground, not walked).
- **One of two sets at a time.** At the load neither set is there. Set 1 (22 enemies, the upper ruins) comes when the hero enters trigger 16, the box over the way in (x 2030 to 2120, z -727 to -658), or trigger 17, the box at the top of the way to the lower hall (x 2203 to 2232, y 17 to 116, z -777 to -766). Set 0 (5 enemies, the lower hall with its two chests at height 37) comes in trigger 8 (x 2176 to 2263, y 13 to 110, z -765 to -715). Each takes the place of the other; entering the same side twice does nothing. A change that is asked for while the last one is still loading brings nothing, and the side then counts as loaded.
- **What a load forgets.** Gates, plate, levers and the view start afresh at every load of the pack; only the chest marks 102 to 106 and 117 are kept. Nobody can be shut in for good, as each lever can be pulled again.

### A12. After a load of a save

| Save made | What the load brings back |
| --- | --- |
| 886, before the end | the guards killed so far stay dead; the others are back at their posts, full health; the 300-tick hint can come again |
| 886, all three dead but no movie yet | 250 is on, barrier gone, set 4; movie 32 is lost |
| 880 or 753, before the castle | road enemies by the general kill rule; side roads shut |
| 758, first time | 68 and 251 on. 777 starts from movie 34 |
| 758, after the library | 252 to 256 on; the meeting is armed at the next load of 753 |
| 753, after the library, before the sphere | the meeting is still armed; also after a game over in the fight, because the movies seen are part of the save |
| 753, after movie 37 | nothing left to do |

No save point lies in the sphere, so the original can never be loaded between movies 36 and 37. **If a rewrite can save there**, arm and start the meeting by flag 258, not by "movie 36 has played". Otherwise 258 stays off for good and the glade fight takes the wrong rules.

Both heroes down anywhere: game over; Continue goes back to the last save. For 777 that is the village at the latest, so all books are read again.

### A13. What a rewrite most likely gets wrong here

1. **The Assassin stands still, or only a movie plays.** He fights with 258 off, and the fight ends by hit count, by hero health, or by leaving.
2. **The Assassin must be beaten, or the fight never ends.** Three melee hits or two shots are enough.
3. **The player is stuck behind the throne doors.** After movie 34 he is inside. The box must work from the inside.
4. **Movie 35 never plays.** The box was made one-sided, placed before the doors, or movie 34 did not mark the visit.
5. **The library is open too early.** The four doors must be solid while 252 is off. Otherwise the plate turns 252 on, movie 35 is skipped and 69 stays off.
6. **The books can be read in any order, or not at all.** Bookcases, their sides and tops must be solid and move with their picture. The ladder on object 12 moves too. Object 15 must not block before book 2.
7. **A book gives no answer, or no text.** The caption "Read Book" and the page come from the readable book on the pedestal, not from the level script (A9.3). Square must be tested on every contact tick, not only on the first.
8. **The road stays shut after the three guards.** The end test must accept any order and any killer, and guards killed before a load.
9. **Movie 32 comes at once.** 6 seconds of free play come first.
10. **A reload after movie 32** puts the hero back to the lake. There is none.
11. **Tor has no sword at the landing.** The stash is merged at the Act 3 start, before pack 886.
12. **Side roads open too early or never.** They follow 252 at the load of each pack.
13. **The exit of the castle traps the player** before the king's scene. It is refused only with 252 on.
14. **Lines 34 and 35 again on each visit.** 660 stops them.
15. **After a game over on the road the Assassin never comes again.** The list of movies seen was kept from the lost game. It must go back to what the save holds.
16. **Gord calls out all the time.** He may speak again only after the hero has been farther than 75 away.
17. **The Dark Knights at the town door are back after each visit.** Their deaths must be kept, and 296 must be saved.
18. **Village people pop in and out, or all stand there at once.** They follow the zone volumes, two zones at most.
19. **The wheel pays for the wrong field.** The bottom field counts, not the one at the needle.
20. **The course pays all three prizes for one fast run.** One run gives one step.

### A14. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | stash: Tor's sword, 40 Neopoints; bag: wand, 1,240 | start Act 3 | movies 27, 29, 90, 30; pack 886; Tor selected with sword; 1,280; stash empty; both at full health and magic |
| 2 | 886, 250 off, Tor selected | wait 300 ticks | line 1, once |
| 3 | same, Roberta selected at tick 300 | swap to Tor later | no line 1 |
| 4 | same | walk to the barrier | line 6; cannot pass |
| 5 | same | kill Brute, Archer, Archer | 250 on and barrier gone at once; 360 ticks later the fade; movie 32; no load |
| 6 | same | kill both Archers, save, load, kill the Brute | the end runs |
| 7 | 250 on, 252 off | walk 704, 880, 702, 753 | wrong ways are walled; lines 25, 5, 36 near them |
| 8 | 68 off | Square at the gate | movie 33, then 758; 68 and 251 on |
| 9 | 68 on | same | 758 without a movie |
| 10 | 777, 252 off | walk to the library doors | shut, solid |
| 11 | same | walk to the throne doors | movie 34; hero at (0, 38.8, -192.2), doors shut |
| 12 | after 11 | talk to the king three times | lines 102, 103, 104 |
| 13 | after 11 | walk toward the doors | movie 35; hero at (1.4, 37.5, -145.7); 252 and 69 on; library doors open |
| 14 | after 11 | load the village save, enter again, walk to the throne doors | movie 34 again |
| 15 | 252 on, 253 off | Square at the exit | line 235, no load |
| 16 | same, first visit | step on the plate twice | bookcases move once |
| 17 | plate not touched | try to reach book 1 | not possible |
| 18 | plate used | walk into the box of book 1, wait 60 ticks, Square | bookcases slide, 253, line 237 |
| 19 | 253 on | reach book 2, Square | 254; bookcase 15 stands where 14 stopped, solid |
| 20 | 255 on | book 4, Square | no camera; 256; line 240 |
| 21 | 256 on | Square at the exit | 758 loads |
| 22 | 256 on, 258 off, 753 loaded | come from the village | lines 34, 35, once in the game |
| 23 | same | walk down the road into the sphere | movie 36; hero at (1798.5, 81.6, -127.6); Assassin 24.5 away; ring of fire |
| 24 | after 23, both at full health | land 3 melee hits | movie 37 on the third; 258 on; Assassin and fire gone |
| 25 | after 23 | land 2 shots | movie 37 on the second |
| 26 | after 23 | let him hit Tor from 150 down | movie 37 at the first value of 82 or less |
| 27 | Tor at 70 of 150 | walk into the sphere | movie 36, then movie 37 with almost no play between |
| 28 | after 23 | run 62 away from the centre | movie 37; 258 on |
| 29 | after 23, Tor full, Roberta at 50 of 120 | swap to Roberta | movie 37 |
| 30 | 258 on | walk through the sphere | nothing |
| 31 | 886, 250 off, Roberta selected | kill all three guards within 290 ticks | no hint; the end runs |
| 32 | after 11 | look round the throne room | the king, Drysdan and Kaherdin stand there |
| 33 | game saved in 753 after the library, then 23 | lose with both heroes down, Continue, walk into the sphere again | movie 36 again, then the fight |
| 34 | 880, no maps, 600 Neopoints | buy twice | maps 1 and 8; 100 left |
| 35 | after 34 | ask for the third, "yes" | line 15; still 100 |
| 36 | 880, 252 on, 296 off | walk down to the town door | Gord and his set are gone; three Dark Knights |
| 37 | after 36 | kill two, leave both volumes, come back at once, kill the third | only one stands there; 296 on one pass after his death; the door loads 991 |
| 38 | 758, 100 Neopoints | wheel: win once, stop | 120 Neopoints; 537 |
| 39 | same | win five times | 400 Neopoints; 538 |
| 40 | 758, 431 off | run the course in 40 s | 500 Neopoints; 431 on; 433 and 435 off |
| 41 | 758, 431 on, 433 off | finish with 90.9 s on the clock | counts as 90: 1,000 Neopoints; 433 on |
| 42 | same | finish with 91.0 s | line 155; nothing paid |

### A15. Open points

1. **Does the fire ring hold or hurt the hero?** Nothing in the pack's script or volumes says so. Default if unresolved: it is only drawn.
2. **Ticks between movie 36 and 37 for a hurt hero.** One to three ticks, by the order of updates; not measured. Default if unresolved: queue movie 37 on the first tick the test is true.
3. **Exact landing spots of the library jumps.** Computed, not played. Default if unresolved: build the bookcases from the pack's own solids and check that each book is reachable only after its move.
4. **The Assassin's stances if the player first takes a quarter of his health.** The meeting ends at the third counted hit, so this does not happen with normal weapons. Default if unresolved: as in SPEC-0013, script control clear.

## Part B: Bogshot Swamp, the bridge, Market Town and the Black Knight (steps 3.12 to 3.22)

### B0. Scope and how to read this

This part covers the swamp (pack 735) with its ambush, its berries and the Plague Serpent, the village (722) with the apothecary (745) and the bridge builder (752), the bridge (699), the first occupied visit to Meridell Plains (1230) and the cloud walls, the Crossroads (880), Market Town (991), the climb of the Black Keep (986), the Black Knight (989) and the Trader's Guild (1017).

- Positions are (x, y, z) in units. A heading of 0 looks along +z, 90 along +x.
- 60 ticks are one second. A wait may be 1 tick longer or shorter where two script steps meet.
- "Record n", "object n", "trigger n", "camera n" and "line n" are the pack's own numbers. "Set n" is character region pack + 1 + n.
- "First contact" is the first tick of a touch (SPEC-0069, part I, section I3.8). "Place" (for characters) is a control place that holds one loaded set; loading into it drops what was there.
- "Needs the hero's body" means that only the selected hero walking into the trigger counts. "A shot fires it" means that one of the hero's shots through the volume starts the routine too, wherever the hero stands. B12 has the full list.
- Values on the message board (where the hero comes from) are not saved.
- A normal camera given only by its distance stands in front of the hero and looks at his face (part A, A0).
- Engine rules are in SPEC-0069, part I. How enemies wake, notice and fight is in part H, sections H1 and H3 to H6. The bosses are in SPEC-0016 (serpent) and SPEC-0012 (knight). The step table is SPEC-0068, the way points are in SPEC-0058.
- Of every pack of this part, part G lists: sounds (G10.2), places where the music swells (G10.3), tint (G11), books (G12), fires, falls and other effects (G16), deadly ground, water and bounce pads (G17), captions of doors (G18), chests with their element (G8).
- Confidence is High unless a line says otherwise. Nothing here was watched in the running game.

### B1. The route as a checklist

| Step | Place | What the player does | What comes on |
| --- | --- | --- | --- |
| on the way | 735 | Walks through the middle of the swamp: ambush by a Gelert Assassin | 261 |
| 3.12 | 735 | Picks up the White Bogberries (item 5) at the north end | item 5 |
| 3.13 | 735 | Picks up the Red Bogberries (item 4) at the west side | item 4 |
| 3.14 | 735 | Jumps to the ring in the pit, beats the Plague Serpent | 263, 75, 50, 70, movie 38 |
| 3.15 | 735 | Picks up the Black Bogberries (item 3) on the islet | item 3 |
| 3.16 | 745 | Walks in with all three berries | 264, 76; berries gone |
| 3.17 | 752 | Talks to Brendel | 265 |
| 3.18 | 699 | Comes to the bridge: it is mended | 266 |
| 3.19 | 880 | Kills three Dark Knights before the town gate | 296 |
| 3.20 | 991, 986 | Walks through the town, climbs the keep | 85; 89, 88, 87 (climb) |
| (first visit) | 1017 | Sees the guild people quarrel | 297 |
| 3.21 | 989 | Beats the Black Knight | 51, 298, 86, movies 46 and 47 |
| 3.22 | 1017 | Sees the guild go back to work, talks to Marl | 300, then 299, item 23 |

**What must be in order.** Berries and serpent before 3.16, 3.16 before 3.17, 3.17 before the bridge. The three berries may be picked in any order, but the black ones can only be reached through the serpent's pit. The Crossroads (3.19) and all that follows can be done before the swamp: no script there tests a swamp flag. The first visit to the guild (297) is optional; without it 3.22 behaves as in B10.4.

**Neighbours on foot.** 722 borders only 713. 735 borders 713, and 732 lies under it, reached only through the holes (B2.8). 713 borders 1238, 722 and 735. **Its ladder at (2271.5, -1146.6), from y 131.2 to 146.7, its face toward +x, is the only way back west:** going to the village he drops 14 there, near (2270, -1146); on the return (steps 3.17 to 3.18) he must climb it, then goes (2260, 146, -1150), (2230, 146, -1115), (2204, 149, -1061) into 1238. Without the ladder the way back to the bridge is shut (High for the ladder; Medium-High for there being no other way, computed). 1238 borders 702 and 713. 702 borders 880, 753 and 1238. 880 borders 704 and 702. (Some ground cells of 880 also name 699, but 699 does not name 880 back, and no place to cross is known. The way from the Crossroads to the bridge is 880, 704, 886, 699.) 699 borders 886 and 1230. 991 borders 705, and 705 borders 991 and 986. Packs 713 and 705 have no level script and no characters of their own in play. Between 880 and 991 there is no walk, only the gate (B6.3).

### B2. Bogshot Swamp (pack 735)

#### B2.1 What the script sets up at each load

1. The arrival step (B2.8), the hero-death routine (B2.7) and the triggers are registered.
2. Breakables 4 to 31 get a routine that does nothing: no blow breaks them. They are the feet of the pillars in the pit and only the fight breaks them.
3. The two places for characters are made: place A for the swamp people, place B for the fight and the ambush.
4. The serpent (entity 73) is taken off the automatic take-up: it appears only when the script calls it.
5. 262 is set.
6. With 263 off: the boss watcher starts and trigger 23 (the pit) is registered. Breakable 0 (the bridge pad) is switched off.
7. With 263 on: the arena starts in its finished state, B2.6.
8. A thread loads one swamp set into place A.

**Which swamp set.** Chosen once, at the load:

| Flags at the load | Set | Who |
| --- | --- | --- |
| 75 or 76 on | 0 | 10 Swamp Tentacles, 3 Crokabeks, Sludgy 12 at (3437.8, 133.7, -844.7), Sludgy 13 at (3106.6, 121.7, -541.1) |
| neither | 2 | 10 Swamp Tentacles, 7 Minion Archers, Sludgies 50, 51 and 52 |

Sets 1 and 3 are in the pack but no state of play loads them. Beating the serpent does not change the set at once: set 2 stays until the pack is loaded again.

**The Archers of set 2** all start as "hide" (SPEC-0069, part H, H3, path A): 42 at (3242.9, 114.9, -137.0), 43 at (3108.8, 114.9, -157.3) and 44 at (3167.3, 114.9, -133.0) stand round the white berries; 45 at (3156.4, 124.6, -566.1), 46 at (3145.1, 124.6, -521.9), 47 at (3200.1, 124.4, -432.6) and 49 at (2953.8, 124.4, -498.4) stand on the banks.

**The three Sludgies of set 2** stand: 50 at (3253.0, 119.2, -537.5), 51 at (3281.2, 119.3, -519.8), 52 at (3300.9, 119.1, -542.7). They are drawn from the start. All three start **idle** and share alarm group 1. An idle enemy never looks for the hero, however near he comes. It wakes when it is hit, when the script orders it, or when a member of its group starts to fight (SPEC-0069, part H, H3, path C).

Sets 1 and 3 belong to a side errand that needs 530, and nothing in play sets 530.

**The five rocking stones on the way to the ring** (objects 50 to 54) tilt after the hero while he goes through the rows of triggers 38 to 64. They are pictures without ground or walls; the rule is in SPEC-0044, "Rocking pieces" of pack 735.

**No enemy of the swamp is counted by anything.** All of them can be passed.

#### B2.2 The ambush

Trigger 21: a slab with centre (3233.4, 109.3, -557.7), x 3222.4 to 3244.4, z -600.8 to -514.6, y 84.9 to 133.6. It lies across the middle way.

**Condition:** first contact, 261 off, the hero's body. It works for both heroes and does not ask for the partner.

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | 261 is set. Everything after this is lost if the player leaves the game here, but the scene does not come again | 0 |
| 2 | White fade out 0.7 s, waited | 42 |
| 3 | Set 5 (Gelert Assassin, entity 74, at (3248.4, 115.6, -527.8)) is loaded into place B without the keep word; wait until read | varies |
| 4 | Letterbox on. Hero to record 21 (3243.2, 114.8, -544.2), held. White fade in 0.7 s, not waited. Camera 6 | 1 |
| 5 | Hero walks to record 22 (3276.5, 114.8, -540.7), waited, **no time limit** | about 33 units of walk |
| 6 | The assassin is called into play and stands (clip 112). Camera 7. The hero turns on the spot to record 23, not waited | 0 |
| 7 | Assassin clip 103, waited; then clip 112 again | 68 |
| 8 | Camera 8, line 0, waited until closed | player |
| 9 | Camera 9, then 60 ticks, then clip 102, waited, then 1.0 s | 60 + 96 + 60 |
| 10 | Camera 10. The script sets off five gas pods by number, 10 ticks apart; **only the first two calls do anything** (see below); then 1.0 s | 40 + 60 |
| 11 | Camera 8, line 1, waited; 30 ticks | player + 30 |
| 12 | Clip 104 (he goes), waited; he is taken away | 48 |
| 13 | The script orders "make hostile" for entities 12, 51 and 50 | 0 |
| 14 | Black fade out 1.0 s, waited | 61 |
| 15 | Letterbox off, the normal camera **frees the hero**, fade in 0.5 s not waited, place B is emptied, 261 is set again | 0 |

- The assassin is never fought and never hit. He is no enemy in this scene.
- **Who is roused at step 13.** With set 2 loaded, **all three Sludgies end up fighting**, but not at the same time:
  - The script orders only 50 and 51 (21 to 24 from the hero). Each plays its alert (clip 18, about 218 ticks) and then fights. It needs no look at the hero. The hero is free about 61 ticks after the order, so he has about 2.6 s before the first two move.
  - 52 gets no order. When 50 or 51 starts to fight, it raises the alarm of group 1. 52 answers 0 to 46 ticks later, plays the same alert and fights: about 436 to 482 ticks after the order.
  - If 50 and 51 are killed during their alert, no alarm is raised and 52 stays idle until it is hit.
  - Entity 12 belongs to set 0 and is not there, so the order for him does nothing.
- If the ambush is met with set 0 loaded (serpent beaten and the pack loaded again, 261 still off), 50 and 51 are not there and 12 is about 300 away, beyond the 280 of the take-up. Nobody is roused. The scene plays all the same.
- The enemies of the swamp are not held during the scene. An Archer or a Sludgy that is already in the fight goes on.
- **The gas pods.** Five stand in a ring round the spot where the hero is put, at records 16 to 20: (3277, -514), (3262, -531), (3260, -553), (3281, -553) and (3297, -538). They are the pack's five working proximity fuses (SPEC-0048, "Proximity fuse"), there from the load on and armed also without the scene.
  - The script counts them wrongly. Its first call hits the pod at record 19, the second, 10 ticks later, the one at record 20. The third call hits a pod that has no place in the world, and the last two name pods that do not exist. So **two burst, three stay whole and armed**.
  - A burst pod gives a growing ring of gas (radius 2, then 1.8 more per second, at most about 20) that poisons the hero once. The rings do not reach the next pod (21 or more away), so no chain follows.
  - The hero stands 13.3 from the pod at record 19. The gas reaches the edge of his body **5.6 s (about 337 ticks) after the burst**, whether he is held, talking or free. A player who closes line 1 within about 1.5 s is free before that and can walk away; one who reads longer is poisoned while he is held. The gas of the pod at record 20 needs about 9.7 s and reaches him only if he still stands there. (High for the rule, Medium for the times.)
  - **The pod at record 19 can also burst by itself.** A pod counts while the hero is within 13.4 of it and is not standing, walking slowly or sneaking. A scripted walk or a talk is none of these, and he ends his walk just inside that distance. So the pod starts to shake as he arrives and bursts 430 ticks later, also under a text box. The script's own call comes 284 ticks after his arrival plus the time line 0 stays open. If line 0 is open longer than about 146 ticks (2.4 s), the pod goes first. The script's call then still acts on it: burst, sound and dropped item come a second time, and the gas that already grows goes on. (Medium: the margin in distance is only about 0.1.)
  - Each burst drops one item 145 at the pod. On his walk he also passes the pods at records 17 and 18; they shake and calm down again when he is more than 13.4 away.
  - The three whole pods work by their own rule when he runs past them later.
  - Triggers 11 to 20, two spheres round each pod (radius 20 and 2), have no routine and do nothing.

#### B2.3 The white and the red berries

| | White, item 5 | Red, item 4 |
| --- | --- | --- |
| Lies at | (3166.65, 112.63, -185.21) | (3480.16, 111.99, -934.15) |
| Trigger | 4: cylinder, base (3167.6, 111.2, -190.1), radius 12.07, height 4.54 | 5: cylinder, base (3480.2, 112.1, -934.1), radius 12.72, height 9.54 |

The berries are ordinary items on the ground; touching one takes it by the normal pick-up rule and its box. The scene afterwards belongs to the trigger, not to the item.

**Condition of the scene:** any tick of the hero's body in the trigger, 263 off, that berry held, and not yet played in this load. The mark is kept in the running level only. So the scene **plays again after every load** when the hero steps there with the berry and 263 is still off. That is the original's behaviour.

**Both begin so:** wait until no text box is open; 5 ticks; the hero is held; hero clip 0, waited; then the scene.

| White scene (a view of the poisoned water) | Ticks |
| --- | --- |
| White fade out 0.5 s, waited | 31 |
| Letterbox on; hero to record 6 (3173.7, 112.3, -185.2); objects 3 and 4 shown; fade in; camera 11 (356 ticks) | 0 |
| Object 3 plays (360), effect 2 on, object 4 plays (360), object 2 plays (332) | 0 |
| Wait 180 ticks; effect off; wait 1.0 s | 240 |
| Objects off; letterbox off over 1.0 s; the normal camera frees the hero | 0 |

| Red scene | Ticks |
| --- | --- |
| White fade out 0.5 s, waited | 31 |
| Letterbox on; object 1 shown; fade in; camera 12 (76); object 1 plays at speed 1.3. The hero is not moved | 0 |
| Wait 80 ticks; effect 1 on; camera 13; wait 2.5 s | 230 |
| Effect off; wait 2.0 s | 120 |
| Object off; letterbox off over 1.0 s; the normal camera frees the hero | 0 |

The white scene ends while camera 11 has about 116 ticks left: the normal camera cuts it off. That is right.

#### B2.4 The way into the pit

The ring stands in a pit of poison. The save point beside it is at (3628.95, 116.21, -687.66). The hero jumps to the ring; SPEC-0058, goals 326 to 329, has the way points.

Trigger 23: turned box with centre (3762.8, 115.7, -619.4), 32.3 by 125.8. It needs the hero's body and 263 off. It has no "first contact" test. **A shot from the bank does not start the fight.**

#### B2.5 The fight as the script sees it

The boss watcher is one loop that looks at one state word each pass.

| State | Who writes it | Meaning |
| --- | --- | --- |
| 8 | trigger 23 | start the opening |
| 13 | opening; also a load with 263 on | arena broken open |
| 9 | end of the opening | fight runs |
| 11 | the watcher, when the serpent is dead | win step next pass |
| 12 | win step | over |

**Opening.** T0 is the moment the picture comes back.

| When | What happens |
| --- | --- |
| before T0 | Hero blocked. White fade out 1.0 s. Set 4 (serpent) into place B without the keep word, waited. Letterbox. Serpent called into play. Camera 22. **Both heroes are filled up, a dead partner is brought back.** Fade in 0.5 s |
| T0 + 120 | Serpent to record 28, clip 3 (90 ticks). Objects 54 and 12 are taken away. State 13. Breakable 0 is switched on and broken: the pad behind the hero is gone |
| T0 + 180 | Serpent clip 4 |
| T0 + 240 | Camera 23 (236 ticks), waited |
| T0 + 478 | Letterbox off over 1.0 s. The normal camera frees the hero. The serpent is let go. State 9. The script stores both hit point values for the hint |

**During the fight** the script does three things:

- **Hint.** Line 3 comes once per load when the hero has been hurt, the serpent has not, and more than 5.0 s have passed since.
- **Break scenes.** When the serpent asks for it, camera 21 plays, one clump of breakables goes, the pillar falls (40 ticks), the platform comes at 0.7 speed, 30 ticks later the scene ends; about 70 ticks in all. The order of the clumps and what each does to the serpent is in SPEC-0016, "Arena build guide" and section 11A.
- **The floor beside the ring kills** both heroes at once: no way back to an entry point, game over after 1.5 s.

**Win.** The script sees the serpent dead in the same pass as the last blow and writes state 11. It does not wait for a death clip. In the next pass:

| Order | What happens |
| --- | --- |
| 1 | 263, 75, 50 and 70 are set, all at once |
| 2 | Hero to record 5. Movie 38 is asked for; it plays at the end of this pass |
| 3 | Place B is emptied: the serpent is gone when the movie ends |
| 4 | Object 0 (the walkway) plays, object 13 is shown |
| 5 | Next tick: camera 4 (46 ticks), waited; line 2; 2.0 s; normal camera; state 12 |

From here the script keeps "has not yet left the pit". While that is so, a hero who dies is put back at record 5. Trigger 2, a box at the end of the walkway (x 3658 to 3676, z -699 to -657), ends it. With 263 on, any touch of trigger 2 counts, also a shot. Nothing visible depends on that.

**The black berries** (item 3) lie at (3780.64, 111.59, -614.61) on the islet. They have no scene and no trigger. They are there before the fight too, but the pit's trigger lies before them.

#### B2.6 The pit after the serpent

Every later load with 263 on: objects 54 and 12 off, objects 0 and 13 shown, no watcher, no trigger 23, no berry scenes. The walkway is solid from the start. The black berries still lie there if they were not taken, so leaving without them does no harm.

What is visible and solid then: the seven pillars stand whole again, and the platforms that their fall made are gone; both changes come only with a new load. Neither is needed any more. The ring, the walkway (object 0) and the step at the pit's edge (object 13, top 110.9 to 111.3) carry the hero. The step ends 3.2 to 4 short of the islet, so the last bit is a small jump; everything between is poison.

#### B2.7 Death

- Before the pit: the normal death (partner takes over; both dead is game over).
- In the pit during the fight: both heroes have fallen, or the floor killed them: game over. The game comes back from the last save. 263 is off, the fight starts from the opening, with both heroes full.
- After the win and before trigger 2: back to record 5.

#### B2.8 The five holes

Triggers 6 to 10 lead down into pack 732, without a button. Each works on any contact tick of the hero's body.

| Trigger | Near (x, z) | Value left | Record of 732 | Camera of 732 |
| --- | --- | --- | --- | --- |
| 6 | (3377.6, -706.5) | 40 | 4 (3853.3, 19.6, -55.5) | 5 |
| 7 | (3632.1, -769.2) | 60 | 5 (4119.4, 19.6, -105.2) | 4 |
| 8 | (3200.3, -755.6) | 10 | 1 (3672.5, 18.7, -105.8) | 8 |
| 9 | (3376.5, -304.5) | 20 | 2 (3854.2, 18.7, 350.7) | 7 |
| 10 | (3503.8, -879.9) | 30 | 3 (4049.4, 18.7, -133.6) | 6 |

**Going down.**
1. In 735: the value is left; black fade out 0.5 s, not waited; the hero's falling clip 174, waited (188 ticks); then he is put at record 3 **of 735**, (3826.0, 6.7, 27.3). That point has no ground of 735. It lies over the ground of 732, so 732 becomes the current pack. There is no load call: 732 is read while the hero is still near the hole, as every walking neighbour is.
2. In 732: he is put at the record of the table, at its own height; black fade in 0.5 s; the long fall; the camera of the table follows him; 1.5 s later the normal camera, distance 5.

**Coming back up.** 732 has three ways out, each on contact and without a button: black fade out 0.5 s, waited, then the hero is put on the ground of 735, which becomes the current pack.

| Way out of 732, near | Value left | Record of 735 |
| --- | --- | --- |
| (3902.7, 49.5, 97.4) | 70 | 7 (3408.9, 136.8, -564.7) |
| (4123.9, 27.2, -107.3), over the fall from trigger 7 | 60 | 9 (3632.8, 115.5, -753.1) |
| (3854.2, 27.3, -54.5), over the fall from trigger 6 | 40 | 8 (3386.2, 115.5, -716.7) |

735 then shows him at that record with the normal camera at distance 5 and a black fade in of 0.5 s. Value 80 is left by the Mountain Passage (796): record 4 (2930.4, 136.4, -281.1), at its own height, with a long fall and the same fade in. 735 also knows 10, 20 and 30 (records 10, 12 and 14), but no pack leaves them: nobody climbs out through the three narrow holes. Any other value leaves the hero where the normal arrival put him.

#### B2.9 Saving in 735

| Saved at | What a load brings |
| --- | --- |
| (3628.95, 116.21, -687.66), the ring | Everything as the flags say. Before the fight: jump again. After the fight: the walkway stands |
| (3187.69, 117.45, -535.05), the middle | About 45 units west of the middle of the ambush slab. With 261 on: no assassin. The three Sludgies are back at their posts unless they were killed before the save |

There is no save that locks the player in.

### B3. The village: 722, 745, 752

#### B3.1 Bogshot Village (722)

Five doors, each by Square:

| Door | Leads to | Centre (x, z) | Coming back |
| --- | --- | --- | --- |
| 0 | 748 | (2585.7, -1063.4) | value 20, record 109 (2584.5, 116.5, -1059.4) |
| 1 | 752, bridge builder | (2625.6, -1015.1) | value 30, record 108 (2621.1, 116.0, -1014.8) |
| 2 | 749 | (2567.1, -966.8) | value 40, record 107 (2567.4, 114.5, -970.3) |
| 3 | 745, apothecary | (2536.4, -990.8) | value 10, record 110 (2540.8, 116.8, -992.6) |
| 4 | 750 | (2548.1, -1053.3) | value 50, record 106 (2550.8, 117.0, -1049.9) |

The numbers do not run in the order of the doors. Copy the pairs.

The save point is at (2439.31, 120.32, -1069.4).

**Who is in the village**, chosen once when 722 is loaded:

| Flags at the load | Sets |
| --- | --- |
| 76 on | 3 (healthy people); with 562 also 4 and 0; with 569 also 5 |
| 75 on, 76 off | 2 (sick people) and 7 |
| neither | 1 (sick people) and 7 |

Set 7 is four Swamp Tentacles near (2521, -1076), (2535, -965), (2589, -947) and (2630, -1046), and two Red Juppies.

**The village does not recover before the player's eyes.** An interior keeps the outdoor world in memory (SPEC-0069, part I, I2.2). The hero sets 76 in the apothecary's shop, comes out, and the same sick people and the same Tentacles are there. Only their **words** change at once, because talks read the flag when they start. The healthy set comes when 722 is loaded afresh: after walking so far that it is replaced, or after saving and loading. From the coming-out step on, sick idle poses are no longer added, because that step does read 76.

#### B3.2 The apothecary (745)

**On entering**, one tick after the start, the first row that fits:

| Condition | What happens |
| --- | --- |
| 75 on; 264, 76, 567 and 569 off; items 3, 4 and 5 all held | Line 16, waited. One each of items 3, 5 and 4 is taken. 260 is set if it was off, then 76, then 264. **No talk and no button needed** |
| the same, but a berry is missing | nothing is shown |
| 569 on | line 0 |
| 567 on | line 2 |
| 76 on | line 4 |
| else | line 6 |

**Talking to Fautt** (entity 3): with 75 on and the three berries held the talk does the same exchange. With 75 on and only one or two of the berries held he goes through lines 17, 18, 19; with none held, lines 20, 21, 22. Before 75 he gives line 23 and sets 260. The other branches (side quest 567 to 569) are in SPEC-0044.

Fautt walks between records 8, 9 and 7 while 264 is off. When 264 comes on, he and the others in the room get no new idle play or walk. On later visits with 76 on, Arken (0) and Eleanor (1) are gone; Hank (2) stays until 569. He sells item 51 for 150 NP and item 50 for 100 NP. The way out is the plane at x 18.42.

There is no save point inside. Leaving in the middle is not possible: line 16 is a text box and the rest follows in the same pass after it closes.

#### B3.3 The bridge builder (752)

Nobody speaks on entering. Brendel (entity 0) starts at (-7.8, 1.1, 3.8) and walks through records 2, 3, 4 and 1. The first row that fits:

| Condition when he is spoken to | Lines | Sets |
| --- | --- | --- |
| 266 on | 0 to 2 | - |
| 265 on | 3 to 5 | - |
| 76 on | 6 | **265** |
| else | 7 to 9 | - |

He is at home from the start. Going to him before 76 does no harm and sets nothing. After line 6 the bridge is "done" at once as far as the flags go.

### B4. The bridge (pack 699)

All that the bridge does happens in the start step of the pack. Nothing is animated and nobody is seen building.

| At the load | Display | Solid | Flag |
| --- | --- | --- | --- |
| 265 off | broken deck (value 1) | a hole in the deck (value 1): along z -580 there is no planking from about x 702 to 726 | - |
| 265 on | whole deck (value 2) | whole deck (value 2) | 266 set |

To the "solid" value 4 is added while 220 is off, and 8 while 220 is on (Act 2 has begun; so 8 in Act 3). The new piece lies at x 670 to 766, z -609 to -555.

**Falling through the hole.** The gap is 24 wide or more, a running jump covers about 14, so nobody crosses. Below lies the river at 42.9, about 21 under the deck, deadly ground with a place to come back (SPEC-0055, section 8A): 1.5 s after the death the same hero stands up again with 5 health less, never below 1. No game over. The river exists twice, and the added value chooses one: with 4 he comes back at record 0 (642.4, 64.1, -558.1) on the west bank, with **8, so in Act 3, at record 1 (763.8, 64.1, -598.8) on the east bank**, the side of the lake road (886), whichever side he fell from. A rewrite that uses record 0 in Act 3 carries him over the broken bridge into Meridell, and the bridge builder can be skipped.

**Is the change ever missed?** No. 699 is a passage between areas; while the hero is in Bogshot it is not in memory, so 265 is always set before the next load of 699.

| Trigger | Shape | Rule |
| --- | --- | --- |
| 0 | sphere (709, 45.4, -540.6), radius 99.6 | first contact of the hero's body: sets 259 if it is off; then, with 220 on and 258 off, line 6. Line 6 comes at **every** such contact, not only the first time |
| 1 | sphere (823.4, 73.9, -694.6), radius 34.3 | first contact of the hero's body, 659 off: line 5, then 659 is set. Once in the game |

Save points at (642.36, 60.79, -539.96) and (785.19, 63.05, -598.79), one on each side of the gap. A save on the far side with the bridge whole stays usable, because 265 is saved.

### B5. The first visit to occupied Meridell (1230) and the cloud walls

The way over the bridge ends in 1230 near (524, 56.9, -475). The road to Farm Road and on belongs to part C.

**What the start step does with 248 on** (it is on from the start of Act 3 until Meridell is free): display and solid value 1 for the pack; the merchant's extra set 6 (his seven wares near (143, 33, -105)); object 0 is taken away. The signs 0, 2 and 1 (lines 18, 19, 20) work always, with 248 on or off.

| Base set | When | Who |
| --- | --- | --- |
| 3 | 19 on, 20 off (Act 3 before the freeing) | merchant 46 at (133.9, 32.5, -102.0); Minions 47 to 77: Wizards, Artillery and Warriors, with Grunts and Archers that are only called in |
| 4 | 20 on | six Crokabeks, merchant 84 |

- The set is chosen once per load.
- The Minions are hidden kinds. **An empty plain on the first look is right.** At most six are in play at once.
- Triggers 3 (radius 25) and 4 (radius 80) round (143.4, 34.8, -105.4) are the merchant's greeting. It works like Gord's call in 880 with the same line numbers (part A, A4.1). He turns to the hero for it in set 3; in set 4 the line opens without a talk partner.
- He sells maps for 250, 250, 250, 300, 500 and 300 NP.
- Save point at (192.56, 30.71, -159.85), beside the merchant.
- Nothing in 1230 must be killed.

**The cloud walls** stand in 696 (three rings) and 714 (one ring), not in 1230. In both packs a step in every pass sets solid value 4 and display value 15 while 220 is on and 284 is off.

| Ring | Trigger |
| --- | --- |
| 696, first | 1: (-9, 54.3, 188.4), radius 30 |
| 696, second | 2: (-256.3, 44.1, 648.2), radius 40 |
| 696, third | 3: (128.3, 35.5, 923.4), radius 40 |
| 714 | 2: (509.3, 28.1, 573.7), radius 20 |

First contact with 301 off: 301 is set, movie 48 plays, a line (5 in 696, 1 in 714), and while flag 5 is off, 30 ticks after that box closes, a second line (6 in 696, 2 in 714). It happens once in the whole game, at whichever wall is touched first. The triggers are set up only when 220 is on and 301 is off at the load.

The walls stay solid afterwards. 284 comes on at step 3.41. From then on the step only stops writing: a pack that is still in memory keeps both its walls and its clouds. **Walls and clouds go together, at the next load of the pack.**

### B6. The Crossroads (pack 880)

#### B6.1 The place

The save point is at (1666.66, 160.02, -927.58), above the way down to the town road. Which people stand here is chosen once at the load: 52 on: set 3 (never in play, nothing sets 52); else 51 on: set 2 (after the Black Knight); else 50 on: set 1 (after the serpent: merchant 7, birds and small creatures); else set 0 (1 Wizard, 1 Brute, 3 Archers, 1 Magician, merchant 3). A player who goes to the town before the swamp meets set 0.

Trigger 2, a box across the road at (1570, 156, -865), shows line 25 and a wall stands there while 252 is off. 252 comes with the visit to King Hagen, long before this step.

#### B6.2 The three guards

Two volumes act as **one** trigger (group 2):

- a box: ground centre (1389.0, -459.6), sides 46.8 by 171, turned, y 73 to 100.5; it covers the last stretch of the road and the gate itself;
- a sphere at (1432.4, 77.7, -571.5), radius 77, before it.

**On contact:**

| Order | What happens | With 296 on |
| --- | --- | --- |
| 1 | The place with the villagers or Minions is emptied | left out |
| 2 | Set 4 is loaded into a second place: three Dark Knights | left out |
| 3 | The routine waits until the hero is out of **both** volumes | the same |
| 4 | The knights' place is emptied, the villagers' set is chosen and loaded again | the same: the villagers are loaded anew and stand at their first places again |

| Knight | Stands at | Start |
| --- | --- | --- |
| 21 | (1353.5, 78.7, -384.8) | sentry beside the gate |
| 22 | (1341.6, 78.7, -391.7) | sentry beside the gate |
| 23 | (1405.6, 78.7, -489.1) | on patrol |

They are a shown kind with 150 health: drawn and hittable from the first tick. They come into being about 100 to 190 in front of the hero, in sight.

**What counts.** In every pass the script asks whether the kill marks of 21, 22 and 23 are all set. If so, 296 is set. It is seen in the pass after the last blow. The order of kills, the hero and the kind of blow do not matter.

**Running away.**
- Walking back out of the volumes makes the living knights vanish. On coming in again they stand at their posts with full health.
- **A killed knight stays killed**, because the kill mark belongs to the pack and not to the set. The player may kill them one at a time.
- Walking so far away that 880 is given up forgets the marks: three knights again. Saving keeps the marks.

**A shot.** This trigger does not ask for the hero's body. A shot into it from outside loads the knights and drops them again as soon as the contact is seen to end, a few ticks later. It costs the villagers a reload and nothing else.

#### B6.3 The gate

Door 0, an upright plane at (1346.6, 83.0, -385.9), by Square.

| 296 | What happens |
| --- | --- |
| off | line 20 waited, the hero is free again; 30 ticks and 3.0 s more pass before the gate answers another press |
| on | value 80 is left for the town, pack 991 is asked for, then 3.0 s of nothing (the level is gone before) |

The gate itself never opens as a picture. Coming back from the town with value 80, the hero stands at record 2 (1349.4, 80.2, -390.6), inside the box of group 2; no knights come, because 296 is on. When he leaves the volumes the villagers are loaded anew (B6.2). If 51 came on in the meantime, the pack has been loaded afresh anyway and shows set 2.

### B7. Market Town (pack 991)

**At each load:** 85 is set. Eight doors, six signs, the talks and the crowd zones are set up. No door tests a story flag.

| 86 | Fixed set | Crowd zones |
| --- | --- | --- |
| off | 8: 11 Dark Knights, 8 Minion Magicians | set 9 (Sir Jaceus, 40) at trigger 4; set 10 (Lady Marissa 41, Steen 42) at trigger 5; none at group 0 |
| on | 3: Guardsmen 4 to 8 | set 4 (5 with 299 and 414 on and 417 off) at trigger 4; 6 at trigger 5; 7 at group 0 |

- Zones: trigger 4 centre (1330, -413.9), trigger 5 centre (1199.9, -333.8), group 0 = triggers 10 (1211.5, -180) and 11 (1356.9, -173.9) as one; y 35.6 to 96.5. All four are boxes turned the same way. Length along (0.895, 0.445) in x and z, by width across it: trigger 4 is 375.5 by 128.9, 5 is 318.7 by 124.9, 10 is 375.5 by 128.9, 11 is 99.6 by 184.7.
- Signs: Examine (Square, held counts) in a box 2 by 2 and 3 high at one of these centres, first the line and then the place: 0 (1391.2, 43.1, -383.2), 1 (1186.3, 53.5, -306.8), 2 (1220.0, 53.5, -296.6), 3 (1159.3, 59.4, -246.6), 4 (1283.9, 41.0, -380.7), 5 (1350.9, 68.0, -233.3).
- There is **one** place for the zone people. A second zone waits until the first has been left and emptied. It then loads even if the hero has already left it, and empties itself again.
- **No kill in this town is counted.** The player may run through. At most six of the nineteen are in play at once, nearest first. The Dark Knights are seen from far; the Magicians are hidden until they attack.
- Clearing the town for good happens only by beating the Black Knight (86). Until then all nineteen are back whenever the kill marks are forgotten. The marks survive a visit to a shop, to the guild and through the gate to 880, and they are saved. They are lost when the hero walks so far toward the keep that the town is given up.

| Door | To | At |
| --- | --- | --- |
| 0 to 3 | shops 1005, 1008, 1011, 1014 | (1357, 68.7, -239.4), (1153, 60.5, -244.2), (1185.1, 54.7, -311.8), (1231.4, 55.3, -277.4) |
| 4, 5 | Trader's Guild 1017, its two doors | (1293.1, 43.3, -375.5), (1275.8, 67.2, -342.6) |
| 6 | shop 1020 | (1394.8, 44.3, -384.3) |
| 7 | Crossroads 880 | (1332, 42.8, -454.5) |

Values on coming back: 10 to record 3, 20 to 4, 30 to 5, 40 to 6, 50 to 7, 60 to 8, 70 to 9, 80 to record 10 (1329.8, 38.1, -448.8).

The five shops charge four times the price while 298 is off (SPEC-0050, section 5).

**The way to the keep** needs no door and no button: from 991 into 705 near (1182, 78.4, -119), from 705 into 986 near (1104, 100.9, -18). Nothing bars it. **But 705 cannot be crossed by walking: three ladders lie on the way**, with ledges between them. Points are (x, height, z):

| Piece | Where |
| --- | --- |
| Upper bank, town side | (1182, 78.4, -119) to (1168, 77, -95) |
| Ladder 1, **down** | at (1164.6, -91.3), from 77.0 to 66.0 |
| Ledges | (1163, 65, -89), (1154, 63.6, -87), a step down of about 4 to (1145, 59.2, -86), (1136, 58.7, -85), a hop up of about 2 to (1127, 60.8, -76), (1118, 63.5, -67), a small step down to (1117, 62.6, -58), (1118, 63.4, -49) |
| Ladder 2, up | at (1118.2, -46.0), from 63.5 to 76.6; its face looks toward the town |
| Ledge | (1118, 76.6, -43), (1121, 76.9, -31), (1127, 77.5, -23), (1135, 77.7, -15) |
| Ladder 3, up | at (1135.0, -9.9), from 78.5 to 99.6 |
| Bank of the keep | (1133, 99, -8) to (1104, 100.9, -18) |

Under all of it, at height 38.8, lies deadly ground with a return place: the fallen hero comes back on the middle ledges, at record 1 of 705, (1133.1, 61.9, -94.1) (SPEC-0055, section 8A). The way back to the town is the same in reverse. A build without ladders ends the story here. High for the ladders, the ledges and the deadly ground; Medium-High that there is no other way (searched on the ground with all walls, hops and drops, not played).

Dark Knights 38 and 39 of the town's set 8 stand where this way leaves 991, at (1187, -127) and (1163, -144).

**The save point** is at (1304.33, 37.79, -399.0), near the gate. Save here: the next one is at the foot of the keep.

### B8. The climb of the Black Keep (pack 986)

#### B8.1 Start and enemies

The hero comes in on foot from 705 near (1094, 101.7, -1). A load that places him uses record 0 (1094.1, 114.7, 0.6).

With 86 off, set 0 is loaded: 10 Dark Knights, 4 Magicians, 13 Warriors. With 86 on, nobody. **No kill in the keep opens anything.** They stand on many levels, so the script looks up a walk mesh for each of them: of the meshes that contain his point, the one nearest in height. It asks in every pass until one is found. After that it keeps the answer for the rest of the load and gives the same mesh again in every pass, also to a character that was taken up anew. Two have none where they stand. Warrior 25 at (1074, 208.7, 228) gets one when he fights and has drifted about 22 units. Magician 9 never comes over a flying mesh (Medium for the distances). A rewrite needs that or an equal rule, or knights on upper floors walk on the mesh of the yard.

#### B8.2 The way in seven stages

The way points with heights are in SPEC-0058, goal 342, legs (a) to (h). The order is fixed, because the prison yard is shut from the outside.

| Stage | What the player does | What changes |
| --- | --- | --- |
| 1 | Ledges and a ladder to the roof with the flagpole | - |
| 2 | Strikes the pole | slide line, 89 |
| 3 | Jumps at the line, slides to the second roof | - |
| 4 | Goes along the south wall, over ladders, to the round tower | - |
| 5 | Steps on the tower floor, falls in | 88 |
| 6 | Prison yard: lever (optional), ladders, west side, climbing panels to the plateau at y 207.8 | 87 (lever) |
| 7 | Pushes the block under the ledge, climbs, goes over panels to the top at y 310, door | - |

**A slow beam in stage 6.** On the west side, after the ladder at (876, 137.4), the way north goes over a narrow beam, about 3 to 5 wide and 46 long: from about (889, 137, 173) over (888, 139, 190) and (896, 140, 200) to (884, 142, 216). Its ground is of kind 6: the hero walks at about 3.4 units a second whatever the stick says, and at its edge he lowers himself into a hang and does not leap (SPEC-0033, Behaviors 4A.1 and 5.3). It takes about 15 seconds; Cross still jumps as usual. A fall ends 30 lower, on the closed floor from which the ladder at (886.8, 130.9) leads back up. A second slow piece, kind 1, is the narrow wall top at height 257 from (989, 257) to (1019, 281) in stage 7; the told way goes beside it, 4.5 lower. High for shapes and kind.

#### B8.3 The flagpole

Trigger 1, a cylinder at (1119.7, 136.2, 10.4), radius 1.85, height 5.1. It counts only a tick in which the selected hero's **body is in the cylinder and his swing is in its hitting part**. A shot does nothing; Roberta must swing at it too. 89 must have been off when the pack was loaded.

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | Camera 5 (156) starts; hero clip 12, not waited; the standing pole (object 2) goes, the falling pole (object 1) comes and plays, waited | 136 |
| 2 | The pack's solid and display values go from 0 to 1: the slide line exists | 0 |
| 3 | Normal camera, 89 is set | 0 |

The line runs from (1118.7, 141.9, 9.5) to (1079.0, 139.6, -22.8), radius 0.425. It is a grab line, not a floor. On a load with 89 on, the pole lies and the line is there at once.

#### B8.4 The tower floor

Triggers 2 and 3, two flat boxes round (910, -13), y 142.4 to 144.0 (small) and 140.0 to 141.3 (wide). Any contact counts:

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | Camera 7 at half speed; wait 10 | 10 |
| 2 | The first time in this load: the floor breaks; object 7 is taken away | 0 |
| 3 | The hero plays the falling clip 136; wait 2.0 s | 120 |
| 4 | Hero to record 11 (911.8, 104.4, -11.2), 1 tick, long fall | 1 + the fall |
| 5 | Normal camera, 88 is set | 0 |

Both triggers share one "falling now" mark, so they never run together. The routine **works again each time**: the hole stays a way down. With 88 on at a load the floor is gone from the start. The hero takes no damage from this fall.

These boxes do not ask for the hero's body. A shot of Roberta into the tower mouth from a neighbouring roof starts the same routine and moves her into the tower. (High for the rule, Medium that a player can place such a shot.)

#### B8.5 The lever

Trigger 7, a cylinder at (934.4, 101.9, 43.2), radius 3.1. While 87 is off the prompt is shown; Square works also when it is already held.

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | Hero walks to record 96 and turns, waited, no time limit | walk |
| 2 | Hero clip 140 starts and object 8 (the lever) moves at the same time; only the lever is waited for | 56 |
| 3 | Wall 5 goes, 6 comes; gate wings 3 and 4 open (64 and 60), not waited | 0 |
| 4 | Camera 6, waited | 156 |
| 5 | Normal camera frees the hero; 87 is set | 0 |

The gate at x 943 is then open for good. It is a short cut for a second try, not needed for the climb.

#### B8.6 The block and the ledge

The block stands at (1050.82, 207.78, 258.82) on the plateau. It is pushed three times toward +x to x 1056.80. **Its place is not saved**: every load puts it back at the start, so the puzzle can always be done again.

Trigger 6, a box at (1060.9, 219.8, 266.0), 9 wide: once per load, the hero walks to record 13 (1060.5, 216.8, 264.6), waited, no time limit; camera 9 shows the way up (342 ticks), waited; normal camera at record 14. He is held for about 6 seconds in all. It comes again after each load.

**A shot into trigger 6 can hold the hero for good.** Trigger 6 does not ask for the hero's body, so a shot of Roberta starts the walk wherever she stands.

- **From where.** From the plateau below (y 207.8), in the aiming view, upward over the edge of the ledge. A clear line exists from the strip x 1046 to 1066, z 226 to 262, about a quarter of the plateau. No clear line was found from the levels at y 180 and y 257 or from the yard. A plain shot without aiming flies too level to reach it.
- **What happens.** The walk counts only the flat distance and must come within 0.25 of record 13, which is about 9 higher. She walks against the wall under the ledge and stays there: 4.7 short of the point with the block at its first place, 7.1 short with the block pushed up. From the ledge itself the same walk arrives in 20 to 140 ticks.
- **What does not end it.** There is no time limit. Buttons do nothing, the hero cannot be changed, and Start and Select are shut during a scripted walk, so the player can neither save nor load.
- **What ends it.** Only a hit that makes her flinch or throws her: then the wait ends, camera 9 plays and the normal camera frees her. Warriors 5 and 25 stand on the plateau and can do that. If they are dead, only a reset of the console helps.
- **Does a save help?** Yes. Nothing of this is saved. Any earlier save loads cleanly, with trigger 6 unused and the block at its first place.
- **For a rewrite:** let only the hero's body start trigger 6. No player loses anything by it. If you copy the original here, this trap comes with it.

(High for the trigger, the walk and its missing limit. Medium for the exact resting places and the strip, which are computed.)

#### B8.7 The door at the top

Trigger 0: box at (1021.8, 315, 203.7), 3 by 9.8, needs the hero's body, Square. With 298 off pack 989 is asked for. With 298 on: line 1.

Trigger 4: cylinder at (977, 123, 222), radius 5.8, Square. With 298 on: pack 990, the dungeon. With 298 off: line 0.

The pack has two more door records, 0 and 1, and a leaning sheet that also carries trigger number 0. All three do nothing.

#### B8.8 Saving in the keep

| Saved at | What a load brings |
| --- | --- |
| (1111.38, 103.04, 25.23), the foot | everything open that 87, 88 and 89 opened |
| (1075.99, 208.65, 226.36), the plateau | block back at its start, trigger 6 plays again |
| (991.46, 271.34, 238.62), near the top | the last panels and the door remain |

Kill marks are saved. None of the three can lock the player in, and each also cures the trap of B8.6. The last one is the retry point for the Black Knight.

### B9. The Black Knight (pack 989)

The fight is SPEC-0012, with its arena guide A1 to A11. Here only the frame.

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | Load. Hero at (0, 0, -49.1), knight at (0, 0, 4.14) | - |
| 2 | State 2: movie 46 is asked for. In the same pass **both heroes are filled up, a dead partner is brought back**, and states 3 and 4 are set | 0 |
| 3 | The movie plays at the end of that pass | movie, 31 s |
| 4 | Next pass: states 5 and 1. The hero is free at once and the fight runs. There is no camera scene: the pack holds a camera 5 of 258 ticks, but nothing plays it | 1 |
| 5 | The knight's own controller finds all six weak points at 0 and writes state 0 | - |
| 6 | State 6: black fade 0.1 s, value 2 for the keep, the knight is taken away, **51, 298, 86** in this order | about 9 |
| 7 | Movie 47 (32.6 s) | movie |
| 8 | Pack 986 loads. Value 2: hero at record 10 (970, 125.4, 216.3), near the dungeon door | - |

- The end does not test the knight's health bar or a kill mark. The six weak points decide.
- State 10 is on while the knight is stunned after his enraged high swing. The script answers with the hanging ring of eight flames (object 2): it starts to turn and gains speed over 10 ticks, and when the state goes off it slows down over 50 ticks and stops where it is. This is show only.
- There is no save point and no way out. If one hero dies the other goes on. If both die the last save comes back: usually near the top of the keep. The next try starts from movie 46 with fresh heroes.
- The keep is empty on the return, because 86 was set before it loaded. The top door shows line 1. The way back down starts at record 10, not at the top.

### B10. The Trader's Guild (pack 1017)

#### B10.1 Doors and people

Doors by Square: 1 at (-33.3, 2.95, -0.2) leaves value 50, 0 at (31.6, 16.75, -0.2) leaves 60. The hero comes in at record 2 (value 50) or record 3 (value 60).

| 86 at the load | Set | Marl | The others |
| --- | --- | --- | --- |
| off | 0 | entity 0 | Guinoch 1, Fearghas 2, Griselda 3 |
| on | 1 | entity 4 | 5, 6, 7 in the same order |

The start step makes **two separate tests, one after the other**: 297 off starts the arrival scene (and sets 297 at once); 298 on and 300 off starts the back-to-work scene. Neither looks at the other.

#### B10.2 The arrival scene (297 off)

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | White fade out 0.7 s, waited; letterbox; camera 4 at speed 0.7; fade in 0.7 s, not waited | 42 |
| 2 | 2.5 s; entity 3 walks to record 7; 10; entity 2 to 6; 10; entity 1 to 4; 2.0 s | 150 + 20 + 120 |
| 3 | Camera 5; Marl clip 82, waited; 0.5 s | 72 + 30 |
| 4 | Camera 7; hero walks to record 8, held; Marl clip 82 and Guinoch clip 55, not waited; Fearghas clip 54, waited; then Griselda clip 55, waited; 0.5 s | 54 + 34 + 30 |
| 5 | Lines 0 to 7, each waited; before each its fixed camera: 8, 9, 10, 6, 8, 9, 10, 6 | player |
| 6 | Entity 1 walks to 5; letterbox off 1.0 s; the normal camera frees the hero; entities 1 to 3 are let go | 0 |

Marl is not let go: he stays in his pose until the pack is left. He can be talked to all the same.

#### B10.3 The back-to-work scene (298 on, 300 off)

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | White fade out 1.0 s, waited; letterbox; fade in 0.7 s, not waited; all four idle; 1 tick | 61 + 1 |
| 2 | Camera 7 and work clips; the waits are 117 and 143 | 260 |
| 3 | Camera 5, Marl clip, waited | 143 |
| 4 | Camera 6, two Marl clips, waited | 66 + 54 |
| 5 | Black fade out 0.5 s; normal camera; letterbox off; Guinoch to record 5; hero to record 4, held; 1 tick; fade in 0.5 s | 31 + 1 |
| 6 | Hero walks to record 9 (-5.4, 1.0, -27.3), waited, freed; 1.0 s; the others are let go; **300** | walk + 60 |

Then Marl, facing him, Square: line 98 sets **299** and gives the Golden Trove of Riches (item 23). The job chain (585 to 590, SPEC-0044) then starts with **Guinoch**, not with Marl: his next talk sets 585.

#### B10.4 Both scenes at once

This happens to every player who never went into the guild before the Black Knight. 297 is off, 298 is on, 300 is off: **both start in the same pass and run side by side.** Only set 1 is loaded, so entities 0 to 3 of the arrival scene are not there. Its orders to them do nothing and its waits on them end at once.

| Tick, about | Arrival scene | Back-to-work scene |
| --- | --- | --- |
| 0 | orders a fade of 0.7 s | orders a fade of 1.0 s, which replaces it |
| 60 | camera 4 | one tick later camera 7 replaces it |
| 180, 320 | - | first two waits end, camera 5 |
| 350 | camera 5 | - |
| 380 | camera 7, hero walks to 8 | - |
| 410 | camera 8, **line 0 opens** | - |
| 465 | waiting for the player | camera 6 |
| 585 | waiting | black fade |
| 615 | waiting | normal camera, letterbox off, hero to record 4 and on to 9, 300 a second later |
| player | lines 1 to 7 under the fixed cameras, then normal camera and free hero | over |

So the box with line 0 stays open while the picture fades and the hero is moved behind it. A player who closes boxes quickly sees some of the eight lines before the black fade, the others after it; the bars are off from tick 615. All eight lines must be closed. Nothing hangs: no wait of either scene depends on the other. **The right end state is: 297 and 300 on, hero free, Marl ready to talk.** (Medium for the ticks.)

A rewrite that "fixes" this by dropping one scene must still set both flags.

### B11. What a load keeps

| Kept by flags | Not kept |
| --- | --- |
| ambush done (261), serpent beaten (263), cure (76, 264), bridge (265, 266), guards (296), guild scenes (297, 300), knight (298, 86, 51), flagpole 89, tower floor 88, prison gate 87, movie 48 (301) | "berry scene seen in this load", "hint line seen", "trigger 6 of the keep done", the block's place, the three knights of 880 as living characters, value of where the hero came from |

- Kill marks are saved too. With two of the three guards dead and a save at (1666.66, 160.02, -927.58), only the third one stands there after the load.
- An odd state that a save can bring: berries held and 263 off (scenes repeat); 75 on and 76 off (village sick, swamp set 0); 76 on and 265 off (bridge still broken, Brendel waits); 296 on and 297 off; 298 on and 299 off. **Each can be finished.** No save point of this part leads to a place without a way on.
- 299 and the prize are not needed for the next step of the main road. A player who leaves without Marl's talk can come back.

### B12. Triggers and the hero's shots

A shot starts a trigger's routine with the mark "not the hero's body". Other characters never start a trigger here.

| Needs the hero's body (a shot does nothing) | Does not ask (a shot starts it) |
| --- | --- |
| 735: 4, 5 (berries), 21 (ambush), 23 (serpent) | 735: 2 (end of the walkway), harmless |
| 880: 0, 1, 2 | 880: group 2 (guards), loads and drops them |
| 986: 0, 4 (doors), 1 (flagpole, and only a swing) | 986: 2, 3 (tower floor), 6 (ledge: **can hold the hero for good**, B8.6), 7 (lever: a shot alone does nothing, Square must be down in those ticks) |
| 991: the crowd zones and the signs | - |

If your engine starts triggers with a shot, copy both columns, but leave out trigger 6 of 986. If it does not, the right column loses nothing that a player needs.

### B13. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| The player stands at the bridge and it is still broken | The deck is chosen in the start step of 699 from 265. 265 comes from Brendel, not from the apothecary. 266 is set by the bridge itself and must not be the test |
| After the cure the village is still full of sick people | Right until 722 is loaded afresh (B3.1). Do not swap people behind the hero's back; do not test 76 only at the start of the game either |
| The apothecary takes the berries only by a talk | Entering with all three is enough. The exchange needs 75, so with the berries but without the serpent nothing happens. That cannot occur by play, since the black ones lie behind the serpent |
| The guards never count as dead | Dropping and loading their set must not clear the kill marks. Count marks, not living characters |
| The guards count as dead at once | Before the set is loaded, or while it is dropped, "not there" is not "dead". Test the mark, not the absence |
| 296 comes but the gate stays shut | The gate tests 296 at the press; it needs no opening scene |
| The guards respawn while the player fights them | The routine must wait for **both** volumes to be left. The hero walks from the sphere into the box without a break |
| The ambush leaves the hero frozen | The walk to record 22 has no time limit. The ground from record 21 to 22 must be free, and characters must not stand on record 22 |
| After the ambush only two Sludgies attack, the third stands idle for ever | 52 gets no order, but it must answer the alarm of its group (B2.2). Check that an idle enemy hears alarms and that "make hostile" leads to one |
| The Sludgies attack before the ambush | They start idle; an idle enemy makes no notice test |
| All five gas pods burst in the ambush | The script bursts only two (B2.2) |
| Roberta walks against the wall under the ledge of the keep and nothing works any more | A shot started trigger 6 from the plateau (B8.6). Accept only the hero's body |
| Berry scenes play once and never again, or in an endless loop | One mark per load, not saved. It is set at the end of the scene; the trigger's routine cannot start a second time while the first run lasts |
| The serpent fight starts on the bank | Trigger 23 needs the hero's body |
| The serpent is still in the pit after the movie | The win step empties place B in the same pass that asks for the movie |
| Partner dead before the serpent or the knight, dead after | Both openings fill up both heroes and bring back a dead one |
| Knights of the keep walk through the air or stand still | Each needs the mesh of his own floor, looked up once and given again in every pass (B8.1) |
| The keep's gate cannot be reached | The way in is the tower floor, not the gate. The lever is inside |
| Nothing happens on striking the pole | Body in the small cylinder **and** a hitting swing in the same tick; 89 off at the load |
| The block puzzle cannot be done after a load | The block starts at its first place on every load |
| After the knight the hero stands at the top door | Value 2 puts him at record 10 near the dungeon door |
| The Black Knight does not die | The end tests six weak points, not the health |
| The guild shows two scenes on top of each other | Right for a player who never came before (B10.4) |
| The guild scene never comes | 297 is set by the arrival scene's start and 300 by the end of the other. Neither may wait for the other |
| An empty Meridell | Hidden kinds, B5 |
| Movie 48 plays at each cloud ring | One flag, 301, for all four rings; it is set before the movie |

### B14. Order of building

1. Flags, load-time choice of sets, coming-back values and records for all eleven packs.
2. 699 with its two decks; 722 with its doors; 745 and 752 as pure talks. Now 3.16 to 3.18 can be played with flags and items given by hand.
3. 735 without fight: holes, berries with scenes, ambush.
4. The pit: opening, serpent (SPEC-0016), break scenes, win.
5. 880: group trigger, set swap, kill marks, gate.
6. 991 with knights and one crowd place, then 705 with its three ladders and its deadly ground (B7).
7. 986: line, floor, lever, block, doors. First without enemies.
8. 989 (SPEC-0012), then 1017 with each scene alone, then both.
9. 1230 and the cloud walls.

### B15. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 261 off, set 2 | walk through trigger 21, close line 0 within 1 s, stay near and leave the Sludgies alone | scene B2.2; 261 on; 50 and 51 fight about 218 ticks after the order, 52 about 436 to 482 ticks after it; the pods at records 19 and 20 burst, those at 16, 17 and 18 stay |
| 1a | as 1 | leave line 0 open for 10 s | the pod at record 19 bursts under the box, 430 ticks after the hero arrives; he is poisoned about 337 ticks later |
| 2 | as 1 | shoot through trigger 21 | nothing |
| 3 | 261 on | walk through | nothing |
| 4 | item 5 held, 263 off | step into trigger 4 twice | one scene |
| 5 | as 4, save, load | step in again | the scene plays again |
| 6 | item 5 held, 263 on | step in | nothing |
| 7 | 263 off, partner dead | touch trigger 23 | opening; both heroes full; hero free about 478 ticks after the fade in |
| 8 | serpent's last blow | - | next pass 263, 75, 50, 70; movie 38; hero at record 5; no body in the pit |
| 9 | 263 on, trigger 2 not touched | die | hero at record 5 |
| 10 | 263 on, load at the ring | look | walkway stands, no fight |
| 11 | 75 on, all berries | enter 745 | line 16; items gone; 76 and 264 on without a button |
| 12 | 75 on, two berries | enter, then talk | nothing on entering; lines 17 to 19 |
| 13 | after 11 | leave to 722 | same sick people, new words; after a save and load healthy people, no Tentacles |
| 14 | 76 on | talk to Brendel twice | line 6 and 265; then line 3 |
| 15 | 265 on | walk to 699 | whole deck, 266 on |
| 16 | 265 off | walk to 699 | broken deck, no way over |
| 17 | 296 off | go into the sphere, kill 21, leave, come back | 22 and 23 with full health, 21 absent |
| 18 | after 17 | kill 22 and 23 | 296 in the next pass; Square at the gate loads 991 |
| 19 | 296 off | Square at the gate | line 20 |
| 20 | 296 off | shoot into the volume from outside | set 4 is there for a few ticks, then the villagers again |
| 21 | 86 off | run through 991 without a kill | the way to 705 is free |
| 21a | 86 off | cross 705 from the town | down ladder 1, over the ledges, up ladders 2 and 3; the hero stands in 986 near (1104, 100.9, -18) |
| 21b | in 705, any hero | step off a ledge | death on the deadly ground, then the same hero at (1133.1, 61.9, -94.1), up to 5 hit points less, no game over |
| 22 | 89 off | shoot the flagpole; then strike it with the sword | nothing; then the pole falls in 136 ticks, line usable, 89 on |
| 23 | 88 on, load | step on the tower mouth | fall scene without breaking, record 11 |
| 24 | block pushed once, save on the plateau, load | look | block at (1050.82, 207.78, 258.82) |
| 24a | Roberta on the plateau at (1054, 207.8, 250), Warriors 5 and 25 dead, trigger 6 unused | aim up over the ledge and shoot into the box of trigger 6 | original: she walks to the wall and is held for good, Start and Select dead. Rewrite: nothing |
| 25 | 298 off | Square at trigger 4 | line 0 |
| 26 | knight's six weak points at 0 | - | 51, 298, 86 on, movie 47, hero at (970, 125.4, 216.3), empty keep |
| 27 | both heroes die in 989, last save near the top | go in again | movie 46 again, both full, weak points full |
| 28 | 297 off, 298 off | enter 1017 | arrival scene only; 297 on |
| 29 | 297 on, 298 on, 300 off | enter | back-to-work scene only; 300 on |
| 30 | 297 off, 298 on, 300 off | enter, leave line 0 open for 20 s | 300 comes on behind the open box; after eight lines the hero is free |
| 31 | after 29 or 30 | talk to Marl twice | line 98, 299, item 23; no second item |
| 32 | 220 on, 284 and 301 off | touch any cloud ring, then another | movie 48 once; both rings solid |
| 33 | 248 on, 19 on, 20 off | arrive in 1230 from 699 | no enemy drawn until one notices |

### B16. Open points

- **The trap at trigger 6 of the keep** (B8.6) is computed from the walls, the walk rule and the shot's line, not seen in the running game. Medium for the resting place. Default if unresolved: accept only the hero's body for trigger 6.
- **A shot into the tower mouth** (B8.4): the rule is sure, whether a player finds a place for it is not. Default if unresolved: accept the shot as in the original.
- **Length of the fall into the tower** (B8.4). Medium. Default if unresolved: let gravity and the landing clip decide.
- **Whether the pod at record 19 starts by itself in the ambush** (B2.2). The hero stops 13.3 from it and the limit is 13.4. Medium. Default if unresolved: let pod and gas run by their own rules during the scene and the text box.
- **Ticks of the double scene** (B10.4) are computed from clip and camera lengths. Medium. Default if unresolved: let both run and take the end state.

## Part C: Werelupe Woods, the crypt, the burrows and Juppie's nest (steps 3.23 to 3.34)

### C0. Scope and how to read this

This part covers, in the order of play: Werelupe Woods (pack 1250) and the Werelupe Graveyard (1257), the Crypt of the Fallen (1247), the grave with the skull (1250), the Werelupe Burrows (1244 upper, 1255 the joining piece, 1245 middle, 1246 lower, with the lair), Shadowglen Woods (1184) with its sinkhole (1220), the nest (1217), and the arrival on the farm (909) as far as the Rope Gun.

It tells how place, script, enemies and bosses work together. Not repeated here:

| Subject | Where |
| --- | --- |
| Step list, items, what opens what | SPEC-0068, rows 3.23 to 3.34 |
| Way points of every walk | SPEC-0058, goals 348 to 354 and 368 to 392 |
| Order of a pass, start of a level, trigger states, waits, script calls and the dead | SPEC-0069 part I, I1 to I5 |
| How an enemy is taken up, wakes, notices, fights, dies, comes back | SPEC-0069 part H, H1 and H3 to H6 |
| The Werelupe King and his lair | SPEC-0019, Arena build guide (pack 1246) |
| Juppie and his arena | SPEC-0015, Arena build guide |
| Death Knight, Restless Spirit, Werelupes | SPEC-0065 |
| Sounds, places where the music swells, tint, books, placed effects, deadly ground and water, captions of doors, chests with their element | part G: G10.2, G10.3, G11, G12, G16, G17, G18, G8 |
| Skeletons, Spyders, Sludgies, Crokabeks | SPEC-0064 |
| Call lists of the level scripts | SPEC-0039 (1244, 1246, 1257), SPEC-0041 (1247), SPEC-0042 (1184, 1250), SPEC-0037 (1220), SPEC-0032 (1245, 1255), SPEC-0045 (1217, 909) |

Positions are (x, y, z), y up, in the pack named. One tick is 1/60 s. "Flag n" is a story flag and is saved. A "level state" belongs to one load of a pack and is never saved. "Record n" is entry record n, "object n" a placed object, "camera n" a camera track, "line n" a line of the pack's text. "First tick" is the first tick of a new contact with a trigger. "Set n" is the character set that is region pack + 1 + n.

Unless marked, statements are High (from the game code and the disc; not played). Walk routes are computed and are Medium-High. Scene lengths are sums of the waits and are right to about 3 ticks; the time a player takes to close a line comes on top.

Rules that hold everywhere here:

1. **A scripted camera shot holds the hero while it poses the picture**, also when the script never blocks him. On every such tick a hero who is free is put in the hold, and in the hold he cannot be hit. Only a hero in a long fall, in a scripted walk or clip, in talk, or pushing or hanging on a block is left alone; a dying one is taken out of his death (SPEC-0052, Camera track playback). A shot without movement poses for ever. A moving one stops posing at its end: a hero already held stays held until the script frees him, but a hero who is freed **after** the end (a walk, clip or placement that gives control back) stays free until the next shot or call.
2. **An object clip that is waited for holds nobody.** Where a scene begins with a plate or gate clip and has no shot yet, the hero walks freely during that clip.
3. **Every fade below is black**, but for the graveyard scene, which is white.
4. **Every load forgets the level states. Kills are another matter** (part G, G6, "What keeps a kill"). A save keeps the kills of the packs in memory, and a load that a script asks for keeps those of the pack it replaces; here that is every crypt door, the fall through the grave, and both ways out of the nest. A pack that is given up on foot forgets them. Dumb Skeletons, Skeleton Archers and Skeleton Fighters come back at every load, killed or not.
5. **Enemies do not fire the triggers of these packs.** The spheres, cylinders and boxes named below answer to the selected hero's body, to his shots and to a pushed block. What a routine then does with a shot or a block is told in its place.
6. **A hero change made by a script takes time.** Without flash and sound it lasts 66 ticks from the request; the new hero stands in the picture from tick 23, or from the end of a fade that is still running, if that is later. Trigger routines stand still until the change is over, so a wait written after it starts then.

### C1. The route as a checklist

| Step | Pack | What the player does | Needs | Sets | Movie |
| --- | --- | --- | --- | --- | --- |
| 3.23a | 1250 | Enters the woods from 717 | - | 267 (at every load) | none |
| 3.23b | 1257 | Walks into the graveyard; scene with the Gelert Assassin; three skeletons. Can be passed by (C4) | 676 off | 676, at the scene's last call | none |
| 3.24a | 1257 to 1247 | Door of the first crypt, Square | - | value 10 for the return | none |
| 3.24b | 1247 | Steps on the first plate: the first gate opens for this load | 78 off | level state 0 | none |
| 3.24c | 1247 | The puzzle of three blocks (C5.3): block 0 on plate 5, block 1 on plate 6, block 0 over to plate 1, block 2 on plate 2, and leaves them there | 78 off | nothing | none |
| 3.25 | 1247 | Walks to the altar; the gate shuts; kills the Death Knight; takes the necklace | no item 29 | 78, 269, 270 | none |
| 3.26 | 1250 | Walks to the grave with the necklace | item 29, 77 off | 77; item 29 gone; the way down is open | none |
| 3.27 | 1255 to 1244 | Walks down into the upper burrows; the heroes part | swaps free, 272 and 273 off | 271 (at every load); locked to Roberta | none |
| 3.28 | 1244 | Roberta goes west; scene; she steps on the end floor; scene | 272 off | 272; locked to Tor | none |
| 3.29 | 1244, 1255, 1245, 1255, 1246 | Tor walks down | - | nothing | 41, at the lair |
| 3.30 | 1246 | Tor beats the King and is inside the pit | movie 41 seen | 273; item 14; swaps free | 42 |
| 3.30x | back up to 1250 | Walks into the grave sphere again (optional) | 273 on, 275 off | 275; the burrows are shut for good | none |
| 3.31 | 1184 | Walks up to the burrow entrance | 220 on, 277 off | 277 | 40 |
| 3.32a | 1220 | Falls into the sinkhole and walks through it | 277 on | nothing | none |
| 3.32b | 1184, upper part, to 1217 | Lands above, walks into the hole | - | 81, 83 at the load of 1217 | none |
| 3.33 | 1217 | Beats Juppie, second form | 278 off | 278, 84, 5, 6 | none |
| 3.34 | 1217 to 909 | Leaves by the north exit; the family thanks him | 6 on, no item 36 | item 36; 279 | none |

The two halves (3.23 to 3.30 and 3.31 to 3.34) do not test each other's flags. Neither script stops the player from doing the second half first.

### C2. What is in memory, and how the places join

| From | To | How | Where he stands |
| --- | --- | --- | --- |
| 717 | 1250 | on foot | where he walks |
| 1250 | 1256 to 1257 | on foot; 1256 is an empty joining piece without script, enemies or save | where he walks |
| 1250 | 1251 (the witch's hut) | door 0 | part of the side quests |
| 1250 | 1253 | contact with one of three sinkholes, no button; value 10, 20 or 30 for 1253 | see C3 |
| 1257 | 1247, 1248, 1249 | doors 0, 2, 1 with prompt 13 and Square; value 10, 20, 30 for the return to 1257 | record 0 of the crypt |
| 1247 | 1257 | door 0 with prompt 13 and Square | record 0 of 1257: (1749.5, 147.1, -1793.8) |
| 1250 | 1255 to 1244 | on foot, only when the grave is open (object 0 absent) | where he walks |
| 1244 | 1255 to 1245 to 1255 to 1246 | on foot; 1255 is crossed twice, at two places that do not touch | where he walks |
| 1184 | 1220 | movie 40 and its return, or trigger 8 | record 25 of 1220, high up |
| 1220 | 1184 | its trigger 0, no load request: the hero is moved to a place whose ground is in 1184 | record 45 of 1184 |
| 1184 | 1217 | trigger 9, no button, no fade | record 0 of 1217: (12.7, 0.1, -33.0) |
| 1217 | 909 | door 0, contact; value 50 | record 28 of 909: (-1822.1, 50.0, 1190.4) |
| 1217 | 1184 | door 1, contact; value 2; **shut off by vines all through Act 3** | record 50 of 1184: (-879.4, 90.8, -141.3) |

No script loads 1217 from the farm. The nest can be entered from Shadowglen only.

Walking from one pack to the next keeps both in memory for a while, so a script routine of 1244 can still run when the hero is in 1255. Going far enough away and coming back is a new load: enemies are back at full health, objects are in the start state that the flags give.

#### C2.1 The roads between the places

All on foot except the lift of 822 and some ladders, no gate, no scene but movie 48. The numbers are the places where the floor passes from one pack to the next (x, z).

| Walk | Packs in order |
| --- | --- |
| Market Town to the woods (3.22 to 3.23) | 991 by its gate to 880, 704 at (1289, -731), 886, 717 at (1053, -1180), 1250 at (1223, -1277) |
| The woods to Shadowglen (3.30 to 3.31) | 1250, 717, 886, 699, 1230 at (524, -475), 696 at (-130, 12), 1184 at (-706, 318) |
| The farm to the mines (3.34 to 3.35) | 909, 691, 1066 at (-832, 1092), 696 at (-566, 599), 893 at (-125, 1037), 851 at (298, 1188), through the village 842 and out by its east gate into 851 again (part D, D2.4), 822 at (80, 1947); there up the ladders to the lift, which loads 864 (part D, D3.3); from the shaft foot at (-121, 2143) on foot through 861 to the mines proper at (-605, 1869) |
| Side trip, not needed | 691 to Farm Road 934 at (-1622, 1196) or (-1046, 1328) |

- **717 has a ladder, and the way into the Woods needs it.** From 886 (1053, 83, -1180) the hero walks (1132, 83, -1152), (1204, 92, -1176), (1216, 104, -1248), (1172, 103, -1256); there the ladder at (1178.7, -1249.4), 2.0 wide, from 103.0 to 121.5, and (1216, 121, -1276) into 1250. On the way out he can simply drop from (1220, 120, -1252). No other way up was found on the pack's ground (High for the ladder, Medium-High for the rest, computed). This comes at 3.23, and without the ladder the act stops there.
- **Who stands there.** 717, 691 and 696 are empty joining pieces: no fighter, no person. 1230 has its Minions (part B, B5). 1066 has set 2, Minions that are hidden until they notice, and Prince Tourin unless 414 is on. 893 is in part D, D2.1. No fight has to be won on any of these roads.
- **Movie 48** comes at the first touch of a cloud wall in 696, on the second or third walk, with its one or two lines (part B, B5).
- **Farm Road.** While 5 is off, 934 holds only Minions (set 7) and no farmer. The first load of 934 in this act sets 276, which opens the journal entry "Missing Farmers"; the victory in the nest closes it. The way to Shadowglen does not touch 934, so a player who never goes there sees no such entry before the nest. Nothing waits for 276.
- **The root cellar (947), a side place on Farm Road.** Its door is door 0 of 934, at (-1234, 45, 1405): "Enter", Square. It asks only for 374, which Addison sets in Act 1. **374 on:** the first time after a load of 934 a short scene opens the two leaves (camera 4, the hero on record 2, his clip 162, sound 9, 1.5 s), then the cellar loads. **374 off:** line 207, and it stays shut for the whole act, because Addison cannot be spoken to now. Inside, the four Spyders stand only while 375 is off; the big one's death sets 375 with lines 1 and 2, as in Act 1. With 375 on nobody stands there, but two of the things that break still let out one Spyder each. Chest, sealed chest with Map 23, enemies and places: Act 1 guide, part F (F2, F3, F8). The way out leads back to 934. No save point (High).
- **Save points on the way:** 1230 (192.6, 30.7, -159.9), 1066 (-732.9, 47.0, 835.6), 691 (-1706.4, 45.6, 1193.3), and the two of 699 beside the bridge.

### C3. Werelupe Woods (1250)

**At every load, in this order.** Flag 267 is set (it is never asked for again on this route). The grave is set up from the flags:

| Flags | Object 0 (the plug, closes the way down) | Object 7 (skull at rest) | Object 8 (skull, moving, the open grave) |
| --- | --- | --- | --- |
| 77 off | shown, solid | shown | absent |
| 77 on, 275 off | absent | absent | shown |
| 275 on | shown, solid | shown | absent |

Then the three sinkhole triggers and the grave trigger are registered and effects 0 to 9 are stopped. When the pack becomes the current one, an arrival value of 40 (from 1253) puts the hero at record 26 (1382.3, 131.5, -1598.9), free; any value other than -1 asks for the normal camera at distance 10; the value is set back to -1.

**Enemies.** 29 fighters and one harmless animal with a Spyder at its heels. Nothing in the script asks for a kill; nobody has an alarm group; nobody is behind a gate. What is special:

- The seven Poison Spyders, seven of the eight Sludgies lie **hidden** (not drawn, not hit) with wake distances 10 and 16. The eighth Sludgy patrols and is seen.
- The five Swamp Crokabeks, one Bone Thrower and one Basher also start as "hide" but are **shown** and can be hit asleep; wake distances 12, 18 and 12.
- Three Bashers patrol their paths back and forth, two wander on the hill by the grave over a square of side 500, and two stand as sentries, one Bone Thrower among them.
- Every kind here has the mesh it needs.

**The gas pods.** Five working proximity fuses stand here from the load on, on the ground at (1341.6, -1355.5), (1200, -1598), (1075, -1730), (1125, -1582) and (1280, -1495) (x, z). No script touches them. A hero who comes within 13.4 while he walks fast or runs starts one; it swells for about 7 s, or bursts at once when he is nearer than 2.6, and the growing yellow-green ring poisons him. It leaves a Bagguss. A hero who stands, walks slowly or sneaks does not start it. Rules and pictures: SPEC-0048, Proximity fuse (High).

**Sinkholes.** Triggers 17, 18, 19: value 10, 20 or 30 for 1253, a fade out of 0.5 s that is not waited for, the hero's falling clip 174 (waited for), then the load. The clip lasts 188 ticks for either hero, so the fade (30) is long over before the load is asked for. They answer on a first tick.

**The side caves (1253, not on the route).** One pack for all three holes. Value 10 (or any other value than 20 and 30) puts the hero at record 0 with shot 5, value 20 at record 1 with shot 6, value 30 at record 2 with shot 7; in each case fade in 0.5 s, a long fall, the shot waited for, 1.5 s, normal camera, free; the value goes back to -1. Inside: a Giant Slorg (health 250) and six Sludgies that wander, four Spyders hidden (wake 25), no save point, no gate. The only way out is its trigger 0, first tick: value 40 for 1250, which ends at record 26 whichever hole he fell through. The way to it leads up the pack's one climbing wall, at (39.0, -206.8), 21.6 wide, from y 15.8 to 44.8, reached from the floor by pull-ups at (22, 8, -205) and (28, 12, -205); no other way up was seen (High for the wall, Medium for the rest). A rewrite without climbing walls traps the hero here. No story flag is touched. What the caves are for: the wartroot errand of the swamp witch in 1251 (SPEC-0068, the row Swamp witch; calls in SPEC-0037, 1253). The hut, 1251, is behind door 0 of 1250.

**The hollows round the sinkholes are a piece of their own, pack 1254** ("Werelupe Sinkholes"), x 1166 to 1463, z -1702 to -1366, floor 103 to 113. 1250 has holes in its ground there, and 1254 fills them: the hero walks on, 1254 becomes the current pack without a load screen, and 1250 again at the other side. Both are drawn. A rewrite without 1254 lets him fall through the wood's floor. 1254 has no person, enemy, thing to take, door or save point; its scene script is never started. Music: stream 49, bank 60, block 52, no dark version (High for the data; Medium-High for the crossings, computed).

**Hint at the grave.** See C6.

**Save points.** (1259.0, 123.2, -1326.7) near the 717 side and (1079.8, 151.8, -2033.7) at the grave.

### C4. The graveyard (1257)

**At load.** One slot is made and set 0, the Gelert Assassin alone, is read into it **without** showing him. Nobody sees him until the scene shows him. The triggers are registered whatever the flags say.

**On arrival from a crypt** the value names the door: 10 record 0, 20 record 2 (1649.4, 151.4, -1618.3), 30 record 1 (1603.5, 154.1, -1771.0); the hero is free, the camera stands 15 **in front of him** and looks back at his face (angle 0; SPEC-0027, First-frame eye for the angle form), the value goes back to -1. On foot from 1256 the value is -1 and nothing is done.

**Enemies.**

| Entities | Kind | State | Alarm group |
| --- | --- | --- | --- |
| 1, 2, 3 | Dumb Skeleton at (1705.1, -1773.0), (1692.1, -1769.2), (1704.2, -1787.7) | hidden, not drawn, wake 6 | 1 |
| 4 to 9 | Dumb Skeleton | hidden, not drawn, wake 6 | none |
| 10 | Restless Spirit | wanders over a square of side 32; has its flying mesh | none |
| 11 to 14 | Poison Spyder | hidden, wake 16, the last one 32 | none |
| 15 | a small animal | wanders, harmless | none |
| 0 (set 0) | Gelert Assassin | only through the scene; never fights here | none |

**The scene (trigger 0).** An upright box north of the entrance, 31.5 long and 7 deep, y 131.6 to 148.9. Its long side runs from (1651.1, -1832.1) to (1629.9, -1808.7), its depth to the north-east, so it covers x 1630 to 1656 and z -1832 to -1804. It runs on a first tick with 676 off.

**It does not shut the graveyard.** The ground goes on east of it. The straight way from the entrance to the door of the first crypt, (1638, -1847), (1659, -1838), (1703, -1841), (1736, -1831), (1745, -1798), about 155 units, does not touch the box at all, and the three skeletons can be reached round its east end with a detour of about 10 units. So a player can miss the scene, do the crypt first and meet it later, or never. Nothing else asks for 676. A rewrite must not make the box wider or tie the crypt to the flag.

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | The hero is held. White fade out, waited for | 1 + 61 |
| 2 | Bars at once; hero to record 4 (1663.8, 133.9, -1807.9), still held; white fade in of 0.7 s, not waited for; the assassin is shown at his place | 0 |
| 3 | After 2 ticks he stands in clip 112, looped; camera 4 (236 ticks, not waited for); the hero **walks** to record 5 (1683.6, 133.9, -1789.4), waited for | about 325 |
| 4 | 30 ticks; line 17; 30 ticks; camera 5; line 18, spoken by the assassin | 60 + 2 lines |
| 5 | Camera 6, then camera 8, both waited for | 117 + 97 |
| 6 | Skeleton 2 rises (clip 10), waited for, and then stands idle under script | 180 |
| 7 | Camera 7; the hero draws his weapon; the assassin starts to walk to record 6 (1710.1, 133.9, -1779.2); at the same time skeleton 3 rises, waited for, and is made hostile | 180 |
| 8 | Camera 5; line 19 in the same tick, spoken by the assassin | 1 line |
| 9 | His clip 104, waited for; camera 7; he is taken away | 49 |
| 10 | In one tick: skeleton 1 starts to rise, skeletons 1 and 2 are made hostile, bars off over 1.0 s, normal camera with release, **676 on** | 0 |

About 1,070 ticks without the lines, 325 of them the walk. The hero cannot be hit until step 10.

- The flag is the last call. A hero who is somehow taken out of the scene before it (there is no way in play) would see it again.
- Skeleton 1 is made hostile in the tick his rising clip begins, so he fights without finishing it. The three share an alarm group as well; each of them brings the others in even if one of the script's orders fails.
- The player can wake or kill the three before the scene, by walking round the box. Then the calls for one who is gone do nothing and take no time: the rising clip of 180 ticks is left out for skeletons 2 and 3. For one who is awake, the clip plays on him where he stands. No wait hangs, the scene goes on to its end, and the hero cannot be hit meanwhile (Medium-High for a skeleton caught while he is dying).
- The skeletons need not be killed. They do not shut anything.

**Other triggers.** A sphere at (1651.4, 129.6, -1814.3), radius 16.2, shows line 0 when 459 is on, 77 is off and the hero has no necklace, once per load. In the usual order of play the player has the necklace before he hears of 459, and never sees the line. Thirteen grave stones show their line on Square with prompt 3 as long as the hero stands in the trigger. Each of the three doors waits 3.0 s after its request; the wait never ends (SPEC-0069, part I, I3.6).

**Doors.** All three crypts open at all times. Crypts 1248 and 1249 are not needed.

**Save point.** (1638.2, 134.7, -1846.9), just inside the entrance and about 17 from the nearest corner of the box. After a load there with 676 off the scene is still to come.

### C5. The Crypt of the Fallen (1247)

#### C5.1 Start state

With **78 off**: all plates are up, all gates are shut but two: the altar gate stands open (object 5, at the end of its clip) and gate 21 is always open. All seven triggers are registered. With **78 on**: all gates are open, the altar gate too, and **no** trigger is registered; plates 1, 2, 3, 5 and 6 are shown pressed down and do nothing.

Both are decided once, at the load. When 78 comes on during the visit, nothing changes by itself: the triggers go on working and the gates stay as they are. That is why block 2 must go on holding plate 2 on the way back.

The arrival value 10 puts the hero at record 0 (-79.6, 10.5, 210.6), free, camera 15 in front of him, looking back at his face (angle 0, as in C4). There is **no save point** in the crypt.

#### C5.2 The plates

A plate reacts to the selected hero and to the block. A shot or a blow alone does not press it, and a skeleton that walks over it does not either (C0, rule 5).

| Plate (trigger) | Place | Opens | Shuts again | Needed |
| --- | --- | --- | --- | --- |
| 0 | (-93.4, 8.0, 189.0), 5 by 5 | gate 3, at z about 171 | never in this load | yes |
| 1 | (32.3, -1.2, 34.4) | gates **8**, 10 | yes | **yes** (gate 8 is the way east) |
| 2 | (141.9, 0.9, -70.3) | gates 24, **26**, 29 | yes | **yes** (gate 26, at x about -44, z 2 to 14) |
| 3 | (150.7, 8.2, -35.3) | gates 34, 32 | yes | no |
| 5 | (-12.1, -1.1, 34.1) | gates **16**, 18 | yes, when 6 is free too | **yes**, for a time (gate 16 is the way to block 1) |
| 6 | (-110.9, 0.8, 83.6) | gates 16, **18** | yes, when 5 is free too | **yes** (gate 18 is the way to plate 2) |

**Plate 0** asks for the hero himself, on a first tick, once per load. The plate goes down (37 ticks, the hero walks freely), then camera 4 shows the gate rising (69 ticks, held), then the normal camera frees him.

**Plates 1, 2, 3, 5, 6**, on a first tick:

1. The plate goes down: 21 ticks. The hero is free. A single puff of brown dust, 2 s long, comes up at each corner (plate 0 too); plate 1 leaves out one corner, and plate 6 pressed alone makes the dust at plate 5. Nothing goes on after the 2 s.
2. If the plate has been left in the meantime (the trigger state says "released"), the plate comes up again and that is all. A hero who stays in contact 20 ticks or more gets the scene. This test is made once.
3. Otherwise the hero is put to his idle stand and the gates open one after the other, each with its shot:

| Plate | Shots and gates | Held, in ticks |
| --- | --- | --- |
| 1 | gate 8 (61), gate 10 (61) | 122 |
| 2 | gate 24 with camera 25 at speed 0.8 (261); gate 26 with camera 24 at 0.6 (61); camera 23 at 0.5, waited for to its end (about 592); gate 29 (93) | about 1,007 |
| 3 | gates 34 and 32 together with camera 10 (441, the length of 32) | 441 |
| 5 or 6 | gate 16 with camera 9 (61); camera 6, waited for (177); gate 18 (61) | 299 |

4. Normal camera, hero free.
5. The routine then waits, tick by tick, until the trigger state is 0. That is 3 ticks after the last contact. Then all its gates shut together (60 ticks each, no shot), the plate comes up and the normal camera is asked for once more.

A new contact during step 5 before the state has reached 0 keeps the plate down. A new contact after it is a new first tick and gives the whole scene again, all 17 seconds of it for plate 2.

**Plates 5 and 6 share two gates.** The one pressed second, while the other is held, only goes down and up; gates and shot stay as they are. When one is released, the gates shut only if the other's state is 0.

#### C5.3 The blocks

The crypt has **four** movable blocks, all alike (2.5 wide, 12.4 tall, one push moves 1.25; High):

| Block | Starts at | Near plate | From the block to the plate, x and z |
| --- | --- | --- | --- |
| 0 | (16.5, -1.0, 52.6) | 1 (and 5) | 15.8, -18.2 (to plate 5: -28.6, -18.5) |
| 1 | (-137.5, 1.2, 83.3) | 6 | 26.6, 0.3 |
| 2 | (114.8, 1.2, -84.6) | 2 | 27.1, 14.3 |
| 3 | (137.9, 8.9, 1.8) | 3 | 12.8, -37.1 |

Any block works on any plate it can be brought to, but each is held to its own piece of floor: block 0 can reach plates 1 and 5, block 1 only plate 6, block 2 only plate 2, block 3 only plate 3 (High; SPEC-0048, Push limits on disc). Pushing rules: SPEC-0033.

**Blocks 0, 1 and 2 are all needed for the story; only block 3 is optional.** Plate 2 lies behind gates 8 **and** 18, and those hang on different plates. A build in which the hero walks straight to block 2 has a hole in its walls or gates. What lies behind each gate:

| Gate | Stands at (x, z) | Plate | Behind it |
| --- | --- | --- | --- |
| 10 | (62, 50) | 1 | a side room: chest (99, 49) with 110 NP, two skeletons. Nothing else |
| 8 | (62, 2) | 1 | the way east, to gates 18 and 24 |
| 16 | (-44, 43) | 5 or 6 | the north-west part: block 1, plate 6, and gate 29 |
| 18 | (123, -37) | 5 or 6 | the east end: blocks 2 and 3, plates 2 and 3, the sealed chest (94, -94), gates 32 and 34 |
| 24 | (94, -24) | 2 | a side room behind gate 8: chest (74, -21) with the Spyder Juice Elixir, two skeletons |
| 26 | (-44, 8) | 2 | the west: chest (-89, -29) with the Water Mote, and the altar |
| 29 | (-151, 71) | 2 | a side room behind gate 16: chest (-173, 79), the Restless Spirit |
| 34 | (154, 107) | 3 | a side room: chest (162, 82), the three skeletons of the north-east room |
| 32 | (122, 107) | 3 | a side room without a chest |

**The solution** (the only order that works; the counts are single pushes of 1.25, the fewest possible):

1. Step on plate 0: gate 3 opens for good. The hall behind it holds block 0 and plates 1 and 5.
2. Bring **block 0 onto plate 5**: 36 pushes, for example 3 toward -z, 18 toward -x, 11 toward -z, 4 toward -x. Gates 16 and 18 open and stay open.
3. Go through gate 16 and push **block 1 onto plate 6**: 20 pushes straight toward +x. Plate 5 is still held, so the plate only goes down; no gate moves and there is no shot.
4. Go back and bring **block 0 from plate 5 onto plate 1**: 54 pushes, for example 10 toward +z, 34 toward +x, 10 toward -z. Plate 5 comes up; gates 16 and 18 stay open, because plate 6 is held. On plate 1 the block opens gates 8 and 10.
5. Go through gates 8 and 18 and bring **block 2 onto plate 2**: 31 pushes, 10 toward +z and 21 toward +x. Gates 24, 26 and 29 open.
6. Go back through 18 and 8 and west through gate 26 to the altar. Every gate but 32 and 34 is open now, so all side rooms but two can be visited. For those two push block 3 onto plate 3 (38 pushes: 6 toward +x, 13 toward -z, 3 toward +x, 16 toward -z).

The hero alone cannot do it: a gate starts to fall 3 ticks after he leaves the plate and is down 60 ticks later, while plate 5 is 33 units from gate 16 and plate 1 is 43 from gate 8. Confidence: High for the floors, the pushes and what each plate opens; Medium-High for what lies behind each gate (a walk search over ground, walls and shut gates, the same result with steps of 1.6, 4 and 8 high; not played).

**A block at rest keeps its plate down wherever the hero is.** It repeats its last contact on every tick (SPEC-0048, Trigger volumes). So gates 8, 16, 18 and 26 stay open for the rest of the load.

- The scene starts when the **block** touches the plate, and it holds the hero although he is not on it. He is still pushing then, and a shot does not hold a pushing hero; this is why the script puts him to his idle stand first (step 3). A rewrite without that call lets him push on through the 17 seconds.
- The hero standing on plate 2 also opens gate 26, but nobody else can keep it open: it shuts 3 ticks after he steps off.
- A block on a plate it is not needed for does no harm. It can be pushed off again.
- A block pushed to a place from which it cannot be moved is repaired only by leaving the crypt and coming back: everything is as at the start, gate 3 included. The exit is reachable from the arrival side at all times once gate 3 is open.

#### C5.4 Enemies

| Entities | Kind | State | Group |
| --- | --- | --- | --- |
| 0 to 5, 9 | Skeleton Fighter | hidden, wake 4 | none |
| 6, 7, 8 | Skeleton Fighter in the north-east room | hidden, wake 6, 4, 4 | 1 |
| 11 | Restless Spirit behind gate 29 | hidden, wake 4 | none |
| 12 | Restless Spirit | not there at first; the breaking object at (-172, 13, -37) brings it (part G, G5.4) | none |
| 10 | Death Knight at (-135.1, 19.4, -139.7) | hidden, wake 4 | none |

All are **not drawn and cannot be hit** until they wake. A wake distance of 4 means 2.8 for a standing hero, 6 for a walking and 7 for a running one, measured flat. A player who tiptoes round a corner may never see them. Both flying kinds have their flying mesh. No kill opens a plate gate.

#### C5.5 The altar

Trigger 4 is a plane across the way to the altar, at z -106.5, x -194.8 to -74.8, y 13.1 to 39.1. Its routine:

1. **Necklace already held:** 78, 269 and 270 come on at once; nothing else.
2. **Necklace not held, first tick, and it is the hero himself:** the altar gate shuts behind him (object 5 off, object 4 on, camera 8): 93 ticks held, then normal camera, free.
3. If the knight is already dead, he is told to be hostile. That does nothing; it is in the original and may be left out.
4. The routine waits, every tick, until the necklace is in the bag.
5. 1.8 s (107 ticks), the hero is free.
6. Object 4 off, object 5 on, camera 8: the gate opens, 61 ticks held.
7. **78, 269, 270 on**, normal camera, free.

**The knight is not woken by the script.** He waits hidden at his place, 33 behind the plane, and comes out only when the hero is nearer than 4 times the factor of his gait. The gate shuts first, the player finds an empty room, and has to walk up to the altar. That is right. He is a ghost that flies; how he wakes, fades and dodges is in SPEC-0065, Death Knight.

**The necklace** is the knight's drop. It lies on the ground after his death and has to be picked up; the kill alone opens nothing.

**A shot can fire this trigger** (Roberta's, or Tor's thrown weapons). Then step 2 is left out, because no hero is in contact, but the routine is running and waits in step 4. While it waits, the hero's own contact starts nothing. So the gate does not shut, the player can walk in and out, and the end comes as usual with the opening shot of a gate that was open. Harmless; reproduce it.

**Leaving without the necklace** is possible only in that case. If the knight still lives, everything is as at the start at the next visit. If he is dead, he stays dead, because the door is a load that keeps the kill; a necklace left on the ground is given to the party when the crypt is released (SPEC-0021), so the next touch of the plane runs step 1. Nobody gets stuck.

**Death in here.** The usual rules. Nothing of the crypt is in a save made before.

#### C5.6 The way out

Gate 26 is held by block 2, gate 8 by block 0 and gate 18 by block 1; gate 3 stays open. At door 0 (-79.6, 6.7, 213.4) prompt 13, Square, load of 1257. The door posts nothing: the value 10 that the entrance posted is still there and names the landing place. A rewrite that clears the value when it is read in 1247 lands the hero at the wrong place. The script of 1247 reads it and leaves it.

### C6. The grave (1250, trigger 0)

A sphere at (1016.4, 156.0, -1998.4), radius 25.1. The routine starts on every contact, not only on a first tick, and has two blocks one after the other.

**Block 1** runs on a first tick with 77 off and object 7 shown.

Without the necklace, a hint line and nothing else:

| 459 | 468 | 469 | Line | Sets |
| --- | --- | --- | --- | --- |
| on | - | - | 4 | - |
| off | - | on | 3 | - |
| off | on | off | 2 | 469 |
| off | off | off | 1 | 468 |

After the line the normal camera with release, then 120 ticks in which the routine is still busy.

With the necklace:

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | Bars over 0.5 s; hero to record 4 (1029.1, 149.9, -2007.1); the picture shakes for 5.0 s; the skull (object 7) opens its mouth, 285 ticks, not waited for; camera 6, waited for | 77 |
| 2 | Effects 0 to 3 in 3 ticks; camera 7, waited for | 3 + 79 |
| 3 | Those stop, effects 4 to 7 start in 3 ticks; camera 8, waited for | 3 + 237 |
| 4 | Object 7 off, object 8 on (looping); **the necklace is taken** (all copies); line 6 | the line |
| 5 | **77 on**, object 0 off: the ground is open; 1 tick; bars off over 0.5 s, **waited for**; normal camera, free | 1 + 30 |

About 430 ticks and one line. Effects 8 and 9 are started and stopped in the same tick; nothing is seen of them.

The necklace goes before the line and the flag comes after it. No save can be made in between, so nothing can be lost.

**Block 2** is asked on **every** tick of contact, first or not: 273 on and 275 off. It is the closing of the burrows: 275 on **first**; object 8 off, object 7 on; hero to record 4; object 0 on, solid again; shake 5.0 s; object 7 plays **backwards**; camera 6 waited for (77); the rest of the object's clip (in all 285); 60 ticks; normal camera 15 **behind him** (half a turn). 346 ticks, no bars, no line.

- Block 2 fires when the hero comes up from the burrows into the sphere. He is moved to record 4 before the plug is solid, so he cannot be shut in.
- After it the burrows cannot be entered again in this game. Everything left down there is lost. Nothing the story needs is there: the charm is given by script.
- 275 changes nothing else on this route. A player who loads a save elsewhere and never walks into the sphere keeps the burrows open.

### C7. The upper burrows (1244): the heroes part

#### C7.1 At load

271 is set, always. With **273 off** objects 5, 0, 1 and 4 (the weak floor at the west end and what holds it) are shown and triggers 0 to 4 are registered. With **273 on** neither: no trigger, no turning back, the west end is open from the start (object 6 is not shown either).

#### C7.2 The shelf

The way in from 1255 comes down at about (853, 125, -1923) on a shelf that has an east side (the way down) and a west side (Roberta's way). Three triggers lie on it:

| Trigger | Volume | When | What |
| --- | --- | --- | --- |
| 0 | sphere (859.2, 133.3, -1963.2), radius 23.9 | first tick, 272 off, swaps **free** (exactly mode 2) | the parting |
| 1 | upright box between (852.6, -2009.8) and (877, -1937), 18 tall | contact, any tick, 273 off | line 13, then the hero walks to record 13 (872, 124.4, -1980.6), the east side |
| 2 | upright box x 826.6 to 832, z -2008 to -1931.5 | contact, any tick, 273 off | line 12, then the hero walks to record 14 (816.2, 126.0, -1960.9), the west side |

Triggers 1 and 2 do not test who is selected and do not test 272. They work as walls: Tor, east, cannot go up; Roberta, west, cannot go down. The walk frees the hero at its end. During the line he is in the talk state.

**The parting cannot be walked round.** The sphere fills the whole mouth of the shelf. A hero coming down from 1255 reaches neither side, nor the boxes 1 and 2, without entering it (Medium-High, computed on the ground of the pack).

#### C7.3 The parting (trigger 0)

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | A dead hero, either one, is brought back to life. The hero is held, weapon away, fade out 1.0 s waited for | 1 + 61 |
| 2 | Hero to record 16 (853.4, 125.0, -1954.3); Roberta becomes the selected hero there; 30 ticks after the change is over | 66 + 30 (30 alone if she was selected already) |
| 3 | Fade in 1.0 s, not waited for; bars at once; camera 4 at speed 0.3, waited for | about 714 |
| 4 | Lines 0 to 10, one after the other | 11 lines |
| 5 | Roberta to record 14, held; camera 11; line 11 | 2 + 1 line |
| 6 | Bars off; normal camera from record 19, **free**; one tick later swaps **locked to Roberta** | 2 |

About 876 ticks (14.6 s) and 12 lines when Tor comes in, 810 when Roberta does. The picture goes dark over the first 62 ticks and stays black for 96 more (30 without a change), then the slow shot runs almost 12 s before the first line. **No flag is set.** After a load the state is known only from the saved swap mode.

If the swaps are not free, the scene does not run. In play this happens only after it has run.

#### C7.4 Roberta's way

15 of the pack's 17 enemies stand on her side: three Bashers, one more asleep but shown (wake 6), five Bone Throwers (four sentries on high places, one asleep and shown), five Poison Spyders hidden (wake 20) and one Swamp Tentacle hidden (wake 18). No alarm group. No kill is asked for. The two on the other side (Bashers 4 and 5, group 1) are Tor's.

**The hall before the end (trigger 4)**, a box about 50 wide and 7 deep at (655.7, 144.9, -2118.4): first tick, 272 off, once per load. Roberta is held; bars; she walks to record 20 while camera 12 runs (237, waited for); line 14; camera 13; 10 ticks; line 15; camera 16; she walks to record 21; 10 ticks; line 16; bars off; normal camera, free. 257 ticks and three lines. The first walk is not waited for and goes at 0.0835 a tick; from more than about 20 units away it lasts longer than camera 12, and she then ends it, free, under the open box of line 14, until camera 13 holds her again (Medium: from the rules, not measured).

**The floor breaks (trigger 3)**, a flat cylinder of radius 1.3 at (628.3, 142.4, -2125.9) on top of object 5: first tick, 272 off.

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | Bars; Roberta to record 22 (627.0, 143.2, -2124.5), held; weapon away; line 17 | 1 + 1 line |
| 2 | Camera 14, waited for | 141 |
| 3 | Camera 16; creaking sound; object 5, a round cage on a chain (radius 4.7, its cage part about 8 high) that hung 11.8 above the floor round her place, comes down over her, waited for. It is only a picture; the script holds her. The floor under her (object 4, top 142.7) stays | 97 |
| 4 | Shake 0.5 s, crash; breakables 17 to 24 break in one tick; 20 ticks | 20 |
| 5 | Camera 17; Roberta's clip 125, waited for; held again; 10 ticks | 38 + 11 |
| 6 | Camera 16, her voice, line 18 | 1 line |
| 7 | Objects 5, 4, 1 off, object 6 on, its clip waited for; line 19. Object 6 is the floor with the cage on it, and it carries her: its top starts at the same 142.7 and goes down with her to 130.6. If the old floor goes one tick before the new one is there, she drops | 241 + 1 line |
| 8 | Fade out 1.0 s, waited for | 1 + 61 |
| 9 | In one tick: hero to record 12 (902.4, 105.0, -1966.3), camera 5, fade in 0.5 s, swaps **locked to Tor**, change to Tor asked for, line 20 opened | 0 |
| 10 | The change runs behind the line. It waits for the fade in, so **Roberta is seen at record 12** while the picture lights up, and Tor stands in her place about half a second later. Then line 21 | about 75 at least, 2 lines |
| 11 | **272 on**; fade out 0.7 s, waited for; bars off, 1 tick; normal camera, free | 42 |
| 12 | 30 ticks **free in the dark**, then fade in 0.7 s | 30 + 42 |

About 655 ticks to the release besides the five lines (or 730 if line 20 is closed at once, because the routine cannot go on before the change is over), and 72 more until the picture is light.

**Clip 125 has no body movement on the disc for Roberta**, only a face. The rule for a missing clip then takes the first body clip of her bank (10 keys, 37 ticks, the one that is also her action 12), and its end ends the wait. She does not stand still in it. A rewrite that waits on the face clip alone (20 keys, 79 ticks) is 41 ticks too long; one that waits for a clip that does not exist may hang. In step 12 Tor can already walk before he sees anything. The two Bashers of his side stand 100 units away.

**The order in step 9 matters.** The mode is written before the hero change is asked for, in the same tick; the change is accepted all the same, because the script's own change does not ask the mode. Tor keeps the health he had at the parting.

#### C7.5 If a hero dies here

The swaps are locked, so nobody takes over: game over. Continue brings back the last save. Between the parting and 272 the dead one is always Roberta, after it always Tor.

#### C7.6 Save points

There are two, one on each side: (811.4, 125.9, -1935.8) west and (913.3, 105.9, -1970.1) east.

| Saved | What a load gives | Stuck? |
| --- | --- | --- |
| West, Roberta, 272 off | Roberta selected, locked to her. The parting does not come again (swaps are not free). Triggers 4 and 3 are ready, the scene in the hall plays again | no |
| East, Tor, 272 on, 273 off | Tor selected, locked to him. Trigger 1 turns him back. The floor in the west looks whole again; nobody can see it. The way down is free | no |
| Either, 273 on | swaps free, all open | no |

#### C7.7 Two narrow logs on the way in (1255)

Between the grave and the upper burrows both heroes, and on the way back Tor again, cross a cave of 1255 on two narrow logs, about 2.5 to 3 wide. In (x, height, z):

| Log | From | To | Length |
| --- | --- | --- | --- |
| upper | (957, 139.8, -1882) | (935, 138, -1857) | about 35 |
| lower | (927, 138, -1853) | (908, 138, -1861) | about 20 |

A small rock at height 138 lies between them, and rock at both ends. **Their ground is of kind 6: the hero walks at about 3.4 units a second whatever the stick or the run button says,** and at the edge he lowers himself into a hang and does not leap (SPEC-0033, Behaviors 4A.1 and 5.3). Both logs together take about 16 seconds. Cross still jumps as usual, so a player may leap along them.

Beside the logs the cave floor lies at 128.8, about 9 to 11 lower. It is ordinary ground, so a fall costs only time. The way back up is on the north side of the small rock: a step at height 133.3 near (932, -1849), then its top at 138, each a jump, a hang and a pull-up. High for shapes, kind and heights; Medium-High for the climb (computed, not played).

### C8. The way down (1244 east, 1255, 1245, 1255, 1246)

1245 and the upper part of 1246 have **no script that acts in play**. 1255 has two small duties: it names the map page for the place, and at a load with 273 on and 274 off it sets 274, for King Hagen's talk in 777 (C10). There is no gate, no lever and no kill to make. Everything on the way down can be walked, stepped down or climbed; the two narrow logs before 1244 are in C7.7; the ledges in the east part of 1255 have to be jumped and pulled up on the way back (SPEC-0058, goals 387 and 392).

| Place | Enemies on or near Tor's way |
| --- | --- |
| 1244 east | Bashers 4 and 5, sentries, group 1 |
| 1255 | one Spyder near the top, hidden, wake 15 |
| 1245 | ten Bashers, four Bone Throwers, two hidden Poison Spyders |
| 1246 above the lair | eleven Elites, two Bone Throwers, four hidden Swamp Tentacles |
| 1246, the lair | the King and eight Bashers on pads round the pit |

That is 29 Werelupes before the lair and 8 round it; the lower burrows alone hold 21.

**Who wakes whom.** 1245: group 1 is Bashers 0 and 2; group 2 is Bashers 1, 3, 4, 5 and Bone Thrower 11. 1246: group 1 is Elites 6, 10, 11; group 2 is Elites 8, 9; group 3 is Elites 1, 25. Members hear the alarm only while they are taken up, and at most six are at a time. So a fight on the first bridge of 1245 normally brings two or three, not all.

**Asleep and shown.** The sleeping Bashers of 1245 (wake 5) and the ten sleeping Elites (wake 12) are drawn and can be hit before they wake. The Spyders and Tentacles are not.

**Two in one place.** In 1246 Elite 3 and Bone Thrower 4 have the same start place, (957.5, 32.6, -2135.1). Both come. **Elite 25** is set to patrol but has no path; he stands at his place.

**Save points on the way.** 1245 (536.3, 63.1, -2107.4) and 1246 (1030.0, 39.5, -2091.0), the last one before the King. A save keeps the kills of the two packs in memory. A load at either gives Tor, locked, and the way both down and back up to trigger 1 of 1244.

**Coming back up.** Before 273 there is no other exit than the shelf, and trigger 1 shuts it. This is meant.

### C9. The lair and the King (1246)

The fight itself, the fence, the phase scenes and the pads are in SPEC-0019, Arena build guide. Here is what the script needs in order.

1. **Entrance sphere** (trigger 1): (868.0, 5.6, -2146.5), radius 20.8, contact, once per load (level state 0). The hero starts to walk; fade out 1.0 s waited for; placed at record 11 (752.0, -2135.3), which lies **inside** the pit sphere; one tick; both heroes refilled; movie 41 if it has not been seen. With swaps locked, a dead partner is not revived by this.
2. **Pit sphere** (trigger 0): (736.3, 0.3, -2126.6), radius 35.8. Its routine is one ladder that is started again and again while the hero is in contact, and asks level states from the highest down. It starts only after movie 41 has been seen. The King and the Bashers do not fire it, though they stand in it; the hero's body and his shots do.

| Asked first to last | Then |
| --- | --- |
| level state 8 | take the King and the pads' Bashers away again, 273 on, 60 ticks |
| flag 273 | the victory (below) |
| 7 | nothing, 1 tick |
| 6 (set by the King below 37 percent) | third-phase scene, sets 7 |
| 5 | nothing, 1 tick |
| 4 (set by the King below 75 percent) | second-phase scene with line 0, sets 5 |
| 3 | nothing, 1 tick |
| 2 | the opening: fence up, King shown, about 357 ticks, sets 3 |
| none, movie 41 seen | sets 2 |

3. **The King is not free before the opening ends.** The opening releases him; the number of enemies that may fight at once goes up to 12 there.
4. **Victory.** The King's own death sets 273, on the next pass. The script finds it at its next start, which needs **the hero in the pit sphere** (or a shot of his that crosses it). The King pants in clip 27, looped and held; the hero is free and the Bashers fight on for 1.3 s (77 ticks), then fade out 61, movie 42 if not seen, King and Bashers away, **swaps free**, fence away, object 2 on, hero to record 9 on the west rim (outside the pit sphere), normal camera, fade in of 1.0 s asked for (all in one tick, and the movie plays after it and wipes the fade: the rim is clear at once; only without the movie is the fade in seen), 30 ticks, one Illusen's Charm (item 14) without a pick-up picture, line 1, level state 8.

**What hangs on the hero's stay in the sphere.** Swaps free, the charm, the opened fence and movie 42 all come from the routine, not from the kill. The fence keeps him inside, so in play he is there. A rewrite that knocks him out of the sphere, or gives the charm at the kill, changes the order.

**If Tor dies in the 138 ticks after the kill**, the placement at record 9 lifts him out of the dying state with 0 health and the victory holds, unless his death clip had already ended (SPEC-0055, section 8C).

**Later loads with 273 on.** The King and the Bashers are read again; one whose kill was kept by a save does not appear. Walking into the entrance sphere still blackens the picture and moves the hero into the pit. The pit routine then plays the victory at once: no fight, no movie, the charm again. Item 14 has a limit of one, so nothing is gained. The picture comes back with the victory's own fade in. A rewrite that skips the victory for 273 but keeps the entrance sphere leaves the player in the dark.

### C10. Back up, and the heroes together

There is no scene in which the two meet. Roberta is simply available again from the moment the swaps are free, with the health she had when the floor broke. After the climb the grave closes behind them (C6, block 2). A player who loads a save in 1244 with 273 on finds no triggers there.

**274 comes on with movie 42.** It is set by the start of 1255 with 273 on. A movie played outdoors throws the joining piece out of memory and reads it again behind the movie (SPEC-0026, Movies). At movie 42 the pack in play is 1246, its joining piece is 1255 and 273 is on, so 1255 starts anew at the end of the movie and sets 274 there. The climb adds nothing: 1246, 1245 and 1244 name only 1255 as their neighbour, so it stays in memory all the way up. Only when movie 42 is not played, because it was seen in an earlier visit, does 274 wait for a later load of 1255, a loaded save included.

By the same rule movie 41 reads 1255 again: its Spyder is back after it.

### C11. Shadowglen Woods and the sinkhole (1184, 1220)

#### C11.1 What the woods hold in Act 3

83 is on from the start of Act 3, so the woods are in their third state: no fixed set of its own, and one of five sets by region, read on each first contact with triggers 2 to 6 (the old one is thrown away first):

| Trigger | Part of the woods | Set | Who |
| --- | --- | --- | --- |
| 2 | round the burrow entrance | 17 | three Tentacles, two Flower Monsters, a Plant Gunner |
| 3 | north | 18 | two Tentacles |
| 4 | west | 19 | three Minion Wizards, three Minion Grunts and four Grunts kept for the Wizards |
| 5 | east | 20 | six Flower Monsters, one Minion Wizard |
| 6 | far west | 21 | flowers, one Spore Monster; five of the flowers are kept for him |

Killed ones do not come back when a trigger reads their set again, nor after a save: the kill belongs to the pack, not to the set. They are all back when the woods were given up on foot since (part G, G6). Minions are hidden kinds. After the victory in the nest (84 on) the woods are in the fourth state at the next load.

**The gas pods.** Eight proximity fuses, the same as in 1250 (C3), stand in two clumps of four at the middle of the woods, in every state: (-891, 95), (-886, 80), (-898, 79), (-901, 88) and, a little higher, (-917, 112), (-926, 103), (-926, 119), (-935, 109) (x, z). In a clump the first one that bursts sets off the others when its ring reaches them (High).

**Plants that break.** 80 small ones give a coin or a Juppie; four large ones take three blows and give nothing (part G, G8).

#### C11.2 The entrance

**The way to it is a round trip through the west of the woods, with one slide line and one climbing wall.** The entrance lies on a plain at y 80 to 84, about 35 above the woods the hero comes in by; nothing joins the two directly. The way is the same in Act 1. Points are (x, y, z):

| Leg | Way |
| --- | --- |
| 1 | In from 696 at (-706, 55, 318): (-760, 52, 324), (-832, 47, 276), (-898, 47, 228); two pull-ups, (-904, 53, 222) and (-916, 61, 222), onto the hill; west to its edge (-1055, 62, 186) |
| 2 | **Slide line** over the deadly stream, from (-1052.7, 73.4, 191.5) to (-1093.1, 53.5, 122.2). Jump under it, pushing south-west along it; only its first half can be caught. Do not let go before the bank: he drops at the end, to (-1096, 39, 114) |
| 3 | South and west: (-1096, 39, 36), (-1150, 44, 24), pull-up to (-1156, 51, 18), (-1216, 52, -36), (-1246, 55, -72), pull-up to (-1252, 62, -78) |
| 4 | **Climbing wall**, middle (-1259.5, -83.0), 15.3 wide, from y 61.6 to 90.6, its face toward +z: up it, to (-1252, 91, -90) |
| 5 | East: (-1228, 91, -90), down 8 to (-1210, 83, -78), (-1192, 84, -66), pull-up to (-1186, 91, -72), (-1132, 96, -54), (-1060, 82, -60), (-1012, 84, -90), (-964, 82, -126), (-916, 82, -144) |

Three more slide lines are short cuts and not needed: (-1114.6, 128.8, -64.1) to (-1038.1, 98.4, -56.8) above leg 5; (-955.5, 59.5, -100.5) to (-1014.6, 50.1, 17.2), back to the bank of leg 3; (-994.2, 48.8, 41.6) to (-862.8, 39.4, 32.6), from there back to the first woods. (High for the lines, the wall and the ground. Medium-High for the way and for there being no other: computed over the whole pack and its neighbour 1225, with the line left out and with the wall left out; neither try reached the plain.)

The world has two forms of the ground at the entrance. Every tick the script chooses: 277 off, the closed one; 277 on, the open one.

**Trigger 7**, cylinder at (-907.7, 84.3, -159.7), radius 20, height 8, first tick, 277 off, registered only with 220 on: 277 on **first**; fade out 0.25 s (16 ticks, waited for); movie 40, with 1220 named as the world to be read behind the movie; value 1 for 1220; the hero is moved to record 44, which lies over 1220. He was free up to the movie.

**1220 becomes current** and finds the value 1: picture black; 1.0 s; fade in 0.5 s not waited for; hero to record 25 (-854.5, 79.9, -756.8) and into the long fall; camera 4 at half speed, waited for (69); 0.5 s; normal camera, free. In all about 160 ticks from the arrival. During the fall the fall itself holds him; after the landing the shot does. No damage.

**The value is not set back.** The script writes the "used" mark under the wrong world (1225). So 1220 plays the fall again every time it becomes current while the game runs. Reproduce it: in play the only ways in are the ones that want the fall.

**In the sinkhole** 15 Flower Monsters of the stronger kind (health 23): nine shown asleep, wake 10, one of them 30; six on patrol. Most are in alarm group 10. No gate, no kill to make, no save point.

**The way out**, trigger 0, cylinder at (-910.5, 94.8, -1005.3), radius 22, height 10: first tick; camera 5; the hero walks to record 26; fade out 1.0 s, waited for; hero to record 29, value 1 for 1184. His new place has its ground in 1184, so 1184 becomes current: hero to record 45 (-885.0, 139.3, -352.3), fade in 0.5 s, camera 10 at speed 0.65, he walks to record 46 (-874.3, 135.3, -339.1), waited for, normal camera, free. This value **is** set back to -1.

He now stands on the upper part, behind the entrance.

**Trigger 9**, cylinder at (-831.7, 134.6, -277.1), radius 8, height 2, first tick: value 1, load of 1217 without a fade. It asks no flag.

**Trigger 8**, at (-885.3, 78.7, -144.1), radius 6, only with 277 on: the way into the sinkhole for a hero who comes back later. Value 1, fade out 16, hero to record 44, and the read of 1220 is asked for on every tick until it has begun and then until it has ended; then record 44 once more. With 1220 still in memory that read would never begin. **A player cannot get there in that state** (High for the rules, Medium-High for the way):

- Only the ground of the upper part names 1220 as the pack beside it. All the ground round trigger 8 names another one, 1225, and the read of that one starts at the first step on such ground and throws 1220 out.
- The shortest way from the upper part to the trigger without going through the nest is a drop of about 47 near (-928, -281) and then some 140 units of walking, all over ground that names 1225. That is 7 s at a run or more; the read takes far less.
- The save at the entrance stands on the same kind of ground, and the return from the nest (record 50) lies just outside the trigger.

And if a tool forces it, the picture does not stay dark: the hero moved to record 44 stands on 1220's ground, 1220 becomes the current pack, finds the value 1 and plays its fall. Only the routine of the woods is left waiting; on his return it goes on asking for 1220, until the woods are loaded anew. A rewrite does best to end the first wait when 1220 is already there.

#### C11.3 Return from the nest

The script has an arrival for door 1 of 1217 (value 2: one tick; record 50 at (-879.4, 90.8, -141.3); normal camera at distance 6; the value goes back to -1). In Act 3 nobody uses it: the woods-side vines of the nest stand during the fight, after it and at every later visit (C12.6). It works on visits between the first victory and Act 3.

#### C11.4 Save points

(-734.7, 56.0, 321.3) in the north-east, (-893.0, 83.3, -157.9) at the entrance, (-820.7, 135.9, -315.3) on the upper part. The second lies **inside** trigger 7: a game loaded there with 220 on and 277 off gets the first tick at once, and movie 40 plays right after the load. It can be saved so only before Act 2 begins, and by then the story has other loads in between. With 277 on nothing happens there. At the third a load gives the upper part and the hole beside it.

### C12. The nest (1217)

#### C12.1 Load and start

81 is set at every load; 83 when Act 3 has begun. The second fight is due when 83 is on and 278 off. Then: Luke (4), Peter (5) and Tessa (6) sit in their cages; Lucy (3) and the three Tentacles (0 to 2) are refused by a filter each time the engine wants to take them up, so **the Tentacles exist only when the script brings them**; the boss is read as set 1 and is not shown until the scene shows him; both exits are shut by vines that stand from the first tick. There is no start line to cross: the scene starts when the pack becomes current.

#### C12.2 The opening

| Order | What happens | Ticks from the start |
| --- | --- | --- |
| 1 | Hold; black at once; wait until the boss is read; boss shown to the script; vines and cages to their idle state | 2 + reading |
| 2 | 1.0 s, 3 ticks; camera 18; bars; both heroes refilled for this fight; hero to record 1 (2.3, 24.5, -0.2) and into the long fall; fade in 0.5 s not waited for; camera 8 follows him | 63 |
| 3 | 1.5 s, then camera 18 again | 153 |
| 4 | Boss clips 21 (61) and 6 (132), waited for; the hero draws his weapon between them; the boss goes down and is given free | 346 |
| 5 | 60 ticks; **the first Tentacle appears** at record 13 and is hostile | 406 |
| 6 | Cameras 19, 20, 21, one cage each, 1.5 s each | 676 |
| 7 | Fade out 0.7 s waited for; bars off; normal camera, free; fade in 0.5 s | 718 |

**The hero is held from his landing to step 7.** The placement in step 2 leaves him free and the fall ends in the free state, but the shot that is running puts him in the hold on the next tick (C0, rule 1). He cannot walk, and the Tentacle, which is awake for 312 ticks before the picture comes back, cannot hurt him: a held hero takes no hit. At the release it may be in the middle of a blow beside him. The first opening, in Act 1, follows the same rule: Tor is held by its shots, or is in a scripted walk or clip, from the start to the return of the normal camera. The one gap is the 42-tick fade after line 6, and only if the player left that line open for more than about 396 ticks, the length of the shot behind it. His clip before the last shot lasts 236 ticks, longer than the 162 to the cut, so it leaves no gap. No enemy is free to act in that gap.

The scene cannot be skipped. It comes again after every new load of the pack with 278 off.

#### C12.3 The fight as the script sees it

The boss tells the script by level states when he wants the next group; the script tells him by level states when they are dead.

| Stage | Who comes | Records | Opens the stage | What the script does when all are dead |
| --- | --- | --- | --- | --- |
| 1 | Tentacle 0 | 13 | the opening | trap 0 is hit (about 1.0 s, waited for), then starts to close; in the same tick level state 1: the boss rises |
| 2 | Tentacles 0, 1 | 14, 15 | level state 3, from the boss | traps 1 and 2 close; then level state 5 |
| 3 | Tentacles 0, 1, 2 | 16, 17, 18 | level state 8, from the boss | traps 3, 4, 5 close; then level state 10 |

- **What "closes" looks like.** The big flower head at the top of the vine drops to the floor in 32 ticks and stays as a solid drum, radius 2.54, top 3.0 above the floor; the hero can pull himself up and stand on it. The vines themselves are only pictures. The boss breaks a drum when he strikes it with his head (SPEC-0015, Arena build guide).
- In this fight there are **no scenes and no lines between the stages** (Act 1 had them).
- The Tentacles are the same three entries each time. "Bring" means activate, place at the record, make hostile. A kill mark from the stage before is cleared by the activation; a rewrite that asks "is it dead?" before the new one is in would pass the stage at once.
- **Set-back.** When the boss's open time ends without the damage he needs (level states 15, 16 or 17), the script brings the same group again and lets the traps grow again. The stage does not move on and health already lost stays lost.
- **Killing Tentacles does not hurt the boss.** Only Roberta's shots at the open mouth do, and he has 400 health. Tor cannot win alone.
- One rule out of the ladder is handled in each tick, in the order: boss dead, set-backs 1, 2, 3, stage 1, stage 2, stage 3.

#### C12.4 Losing

Asked every tick of the fight: is Roberta dead, and is there no Potion of Revival (item 50)?

- She is the selected hero: the swaps are locked to her, so Tor does not take over, and the usual game over follows her death clip.
- Tor is the selected hero: game over at once.

With a potion in the bag nothing happens and Tor may bring her back. Tor's death alone is no defeat: Roberta takes over. During the opening and the ending the question is not asked.

#### C12.5 The ending

When the boss is dead: 278, 84, 5 and 6 come on **before** the scene, in one tick. Then:

| Order | What happens | Ticks |
| --- | --- | --- |
| 1 | Fade out 1.0 s waited for; until its end the hero is free and can still be hurt; bars; camera 14; held; fade in; 0.5 s | 61 + 30 |
| 2 | Boss clip 0, waited for; level state 18; 20 ticks | 93 + 20 |
| 3 | Camera 10; the eleven vines go, one every 15 ticks; 2.0 s; the boss is taken away | 165 + 120 |
| 4 | Three times: the cage is told to open, camera 19, 20 or 21 on it, 60 ticks. The script means to wait for the cage as well, but asks before the order has been taken up, and passes at once | 180 |
| 5 | Fade out 0.7 s, camera 14, fade in; the vines of the **farm side** (barrier 1) go; 3.0 s | 42 + 180 |
| 6 | Fade out 0.7 s; hero to record 92, held; Luke, Tessa and Peter placed on the floor before him; fade in 0.5 s waited for; camera 22 | 42 + 30 |
| 7 | Lines 0 (Luke), 1 (Peter), 4 (Tessa) | 3 lines |
| 8 | Fade out 0.7 s; the three are taken away; normal camera, free; weapon away; fade in | 42 |

About 1,010 ticks and three lines.

**The traps stay on the floor.** In step 3 the heads of the five vines that had no part in the fight fall too: each is shaken for 60 ticks, drops in 32 and becomes a solid drum like those of the fight, while its vine draws back into the ground piece by piece (the longest pieces need 600 ticks, so some still move when the hero is free again). The drums stand at (16.1, -11.4), (-10.7, -15.3), (-5.6, 13.6), (13.2, 14.0) and (2.9, -18.5), and any drum of the last stage that was not broken stands there still (its head plays the fall once more). They remain for the rest of the visit and are gone at the next load. The six vines of the fight, whose traps are shut or broken, vanish in one tick, without drawing back. None of the drums blocks the corridor to the farm. (High for the script and the solids.)

The vines of the woods side (barrier 0) are not told to go. There is no save point in the nest. A death in step 1 is undone by the shot and the hold (SPEC-0069, part I, I3.2).

#### C12.6 Exits and later visits

Door 1, (16.7, -44.3), 26.8 wide: to 1184, value 2. Door 0, (5.5, 50.8): to 909, value 50. Both act on contact and ask no flag; the vines are the only lock.

| When | Woods side (door 1) | Farm side (door 0) |
| --- | --- | --- |
| Fight of Act 3, from the first tick | shut | shut |
| After the ending | **shut** | open |
| Later visits, 278 on | **shut** | open |

So the winner always leaves to the farm and always meets the family at once.

After 278 a new load of 1217 brings neither boss nor Tentacles nor people. The hero falls in again from record 1 (90 ticks, held by the fall and the shots) and walks out to the farm.

### C13. The farm (909)

Any arrival in 909 with 6 on and no Rope Gun (item 36) starts the thanks of the family. The script does not ask which way the hero came, though in play the nest's north exit is the only way he can come the first time (C12.6). From the nest (value 50) the hero stands at record 28 (-1822.1, 50.0, 1190.4), held; the scene puts him there from any other arrival too. With the Rope Gun in the bag the same value ends at record 4, free, without a scene. In the scene he walks to record 27 first. Papa Hubert (line 175), Patricia (176), Hubert (177); the Rope Gun is given with a clip; lines 178 and 179 (Tor); fade out 1.0 s, the family is read again in its everyday state, fade in. The call list is in SPEC-0045, 909.

279 is not set by the scene. The farm sets it on any tick on which 278 is on. The scene does not test 279, it tests the item: a rewrite that tests 279 shows no scene, because 279 is already on in the first tick.

The Rope Gun is needed for the climbs of 3.40 and 3.59 and for the crossing of 3.47 (pack 1129).

### C14. Tick table of all scenes

| Scene | From | To | Ticks without lines | Lines | Hero can be hurt meanwhile |
| --- | --- | --- | --- | --- | --- |
| Assassin, 1257 | first tick in the box | release | about 1,070 | 3 | no |
| Plate 0, 1247 | first tick | release | 106 | 0 | in the first 37 |
| Plate 1 | first tick | release | 143 | 0 | in the first 21 |
| Plate 2 | first tick, of the block too | release | about 1,028 | 0 | in the first 21 |
| Plate 3 | first tick | release | 462 | 0 | in the first 21 |
| Plate 5 or 6 | first tick | release | 320 | 0 | in the first 21 |
| Altar gate shuts | first tick | release | 93 | 0 | no |
| Altar gate opens | necklace in the bag | release | 107 + 61 | 0 | in the first 107 |
| Grave opens, 1250 | first tick | release | about 430 | 1 | no |
| Grave closes | first tick in the sphere with 273 | release | 346 | 0 | no |
| Parting, 1244 | first tick | release | about 876 from Tor, 810 from Roberta | 12 | no enemy is near |
| Hall, 1244 | first tick | release | 257 | 3 | only at the end of a long first walk (C7.4) |
| Floor breaks, 1244 | first tick | release (still dark for 30) | about 655, or 730 if line 20 is closed at once | 5 | no enemy is near |
| Lair, entrance | contact | movie 41 | 62 | 0 | no (scripted walk) |
| King, opening | after the movie | release | about 357 | 0 | see SPEC-0019 |
| King, victory | kill | free on the rim | about 140 | 1 | in the first 138 |
| Entrance, 1184 | first tick | movie 40 | 16 | 0 | yes |
| Fall into 1220 | arrival | release | about 160 | 0 | no |
| Out of 1220 | first tick | dark | 61 | 0 | no |
| Opening, 1217 | arrival | release | about 718 | 0 | no |
| Ending, 1217 | boss dead | release | about 1,010 | 3 | in the first 61 |

### C15. After a load of a save

| Save made at | State after the load |
| --- | --- |
| 1250, either point | as the flags say (C3). With the necklace in the bag and 77 off: the grave is ready |
| 1257 | 676 off: scene to come. 676 on: the three skeletons lie hidden at their places again, unless they were dead at the save |
| 1244 west | C7.6: Roberta, hall scene again, floor whole |
| 1244 east, 1245, 1246, 272 on | Tor, locked; the way down open |
| 1246 with 273 on | swaps free; the first walk into the lair plays the victory once more without movie |
| 1184, 277 on, 278 off | entrance open; trigger 8 leads to the sinkhole, trigger 9 to the nest; the whole fight from its opening |

No save point on this route leaves the player stuck by the script. No wait on this route hangs in play; the one that could, at trigger 8 of 1184, cannot be met (C11.2).

### C16. What a rewrite most likely gets wrong here

| # | What is seen | The rule |
| --- | --- | --- |
| 1 | The way to the altar shuts behind the player, or on his way back | Gate 26 is open only while something stands on plate 2. The block must keep refreshing the contact every tick, and 78 opens nothing until the next load |
| 2 | Plate 2 does nothing when the block arrives, or the hero walks about during the shots | A block counts like the hero; the shots hold the hero wherever he is |
| 3 | A plate opens all when brushed | The test after 21 ticks: contact lost, no gates |
| 4 | Gates 16 and 18 shut although the other plate is held | Ask the other plate's trigger state |
| 5 | The Death Knight is seen or fights as soon as the gate shuts | He is hidden and wakes by distance only |
| 6 | The altar gate opens at the kill | It waits for the necklace in the bag, then 107 ticks |
| 7 | After the crypt the hero stands at the wrong crypt door | The value 10 was posted on the way **in** and must survive the visit |
| 8 | The Gelert Assassin stands in the graveyard, or the skeletons are visible before the scene | His set is read but not shown; the skeletons are a hidden kind of placement |
| 9 | The grave stays shut, or shuts at once after opening | Block 2 needs 273; objects 0, 7 and 8 follow the table in C3 at a load |
| 10 | The burrows never close | Block 2 is asked on every tick of contact, not only the first |
| 11 | The heroes do not part | The trigger needs swaps free. A lock left over from an earlier scene kills it |
| 12 | Wrong hero selected after the floor breaks, or the change is refused | Mode first, change second, same tick; the script's change ignores the lock |
| 13 | Tor walks out of the burrows, or Roberta walks down | Triggers 1 and 2 act on every contact while 273 is off, whoever comes |
| 14 | No victory, no charm, swaps still locked after the King's death | The routine of the pit sphere has to be started again after 273, with the hero in it |
| 15 | Black picture for good on a later visit to the lair | The entrance darkens it, the victory lights it again: keep both or neither |
| 16 | After movie 40 the hero stands in the woods, or falls through the ground | 1220 has to be read behind the movie, and the hero put over it |
| 17 | The walk from the sinkhole ends at the old entrance | Value 1 for 1184 means record 45, on the upper part |
| 18 | The hero walks and is hit during the nest's opening | Shots hold him on every tick, after the fall too |
| 19 | The first Tentacle is there before the scene, or two of them | The filter refuses entries 0 to 3; only the script brings them |
| 20 | A stage is passed without a fight | Bringing a Tentacle has to clear its kill mark in the same tick |
| 21 | Tor's death ends the fight, or Roberta's does not | C12.4 |
| 22 | No Rope Gun | The farm asks for the item, not for 279, and on every kind of arrival |
| 23 | After Juppie the hero walks out into the woods | Only the farm-side vines go; the woods side stays shut for good in Act 3 |
| 24 | The hero pushes the block on during the shots of plate 2 | Idle stand first, then the shot |
| 25 | The crypt cannot be entered before the graveyard scene, or the scene fires at the entrance | The box is only 31.5 long and stands north of the way to the first crypt (C4) |
| 26 | The scene of the breaking floor hangs or drags at Roberta's fright | Her clip 125 has no body part: first body clip of her bank instead, 37 ticks (C7.4) |
| 27 | Skeletons press plates and gates open by themselves | Only the selected hero and the block count (C5.2) |
| 28 | King Hagen (777) does not know that the King is beaten | 274 comes from the new start of 1255 behind movie 42 (C10) |
| 29 | In the crypt the hero walks straight to plate 2, or can never get there | Gates 8 and 18 shut the way. Three blocks on plates 1, 6 and 2 are needed, in the order of C5.3 |

### C17. Test list

| # | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | New visit, 77 off | Load 1250 | 267 on; plug and skull shown; the way to 1255 shut |
| 2 | 676 off | Walk into the graveyard box | White fade; scene; at the release three skeletons hostile, 676 on, no assassin |
| 3 | 676 on, new load | Same | Nothing. The three skeletons rise only when he comes within 4.2 standing, 9 walking, 10.5 running |
| 4 | 78 off | Enter 1247, look round | Gate at z 171 shut, altar gate open, no enemy drawn |
| 5 | 78 off | Step on plate 0 and run off at once | The gate still opens; 106 ticks |
| 6 | Test 7b done | Cross plate 2 in 15 ticks | Plate goes down and up, no gate moves |
| 7 | Test 7b done | Stand on plate 2 until free, step off | Gates 24, 26, 29 open; shut 3 ticks after the last contact |
| 7a | 78 off, plate 0 done | Try to walk to plate 2 with no block moved | Not possible: gates 8 and 18 are shut |
| 7b | Same | Block 0 on plate 5, block 1 on plate 6, block 0 over to plate 1 (C5.3) | 16 and 18 open at the first, no gate moves at the second, 8 and 10 open at the third and 16 and 18 stay open |
| 8 | Test 7b done | Push block 2 on plate 2 | Gates 24, 26, 29; gate 26 stays open |
| 9 | Test 8 done | Walk to the altar | Gate shuts, 93 ticks, no knight to be seen; he appears when the hero comes near |
| 10 | Knight dead, necklace on the ground | Wait a minute | Gate stays shut, 78 off |
| 11 | Same | Pick up the necklace | 107 ticks later the gate opens, 61 ticks; 78, 269, 270 on |
| 12 | 78 off, no necklace | Shoot through the altar plane from outside | Gate does not shut; the end comes as in test 11 |
| 13 | Test 11 done | Go back to the exit | Possible with block 2 on plate 2; land at (1749.5, -1793.8) in 1257 |
| 14 | 78 on | Load 1247 | All gates open; plates dead; the knight stays away if he was killed and the hero left by the door |
| 15 | 77 off, no necklace, 459, 468, 469 off | Into the grave sphere three times | Lines 1, 2, 3; then 3 each time |
| 16 | Necklace | Into the sphere | Scene; necklace gone; 77 on; the ground is open |
| 17 | Swaps free, Tor dead, Roberta selected | Into the sphere of trigger 0 in 1244 | Tor alive again; Roberta at record 16; after 12 lines locked to her |
| 18 | Roberta, after the parting | Walk east | Line 12, she walks back to (816, -1961) |
| 19 | Same | Save west, load | Roberta, locked, no parting scene; hall scene plays |
| 20 | Same | Go to the west end | Hall scene, floor scene; Tor at (902.4, -1966.3), locked to him, 272 on; he can walk 30 ticks before the light |
| 21 | 272 on, 273 off | Walk Tor to the shelf | Line 13, he walks back to (872, -1981) |
| 22 | Tor, locked | Die anywhere below | Game over, no take-over |
| 23 | King at 1 health, hero in the pit | Hit him | 273 next pass; 77 ticks free; dark; movie 42; hero at (696.3, -2122.4); swaps free; one charm; line 1 |
| 24 | 273 on, new load | Walk into the lair | Dark; victory without movie; still one charm |
| 25 | 273 on, 275 off | Come up into the grave sphere | 275 on; hero at record 4; plug solid after it |
| 26 | 275 on | Load 1250 | As test 1; the sphere does nothing |
| 26a | From 886, on foot | Go to 1250 | Up the ladder of 717 (C2.1) |
| 27 | 220 on, 277 off | Go from 696 to the entrance in 1184 by the slide line and the climbing wall (C11.2) | 277 on; movie 40; fall into 1220; free about 160 ticks after arrival |
| 28 | In 1220 | Walk to the end | Dark; 1184, upper part; walks to (-874, -339) |
| 29 | There | Into the hole | 1217 without a fade |
| 30 | 277 on, on the upper part of 1184 | Drop down near (-928, -281), run to trigger 8 | The sinkhole is read and the hero falls into it as usual; no wait without end |
| 31 | 278 off | Enter 1217, push the stick all the time | The hero does not move from the landing to the release; health unchanged |
| 32 | Same | Kill the first Tentacle | No scene; the boss rises |
| 33 | Stage 2 | Kill both, do no damage to the boss | Both come again; stage stays |
| 34 | No potion, Tor selected, Roberta dead | - | Game over at once |
| 35 | Potion held, same | - | The fight goes on |
| 36 | No potion, Roberta selected | She dies | Swaps locked to her, game over after her clip |
| 37 | Boss dead | - | 278, 84, 5, 6 on before the fade; three lines; free; the way to the farm open, the one to the woods still shut |
| 38 | 278 on | Load 1217 | Fall, empty nest, free after about 90 ticks; only the farm side is open |
| 39 | 6 on, no Rope Gun (flags set by hand) | Reach 909 by road | Scene; Rope Gun; 279 on from the first tick |
| 40 | Rope Gun held | Reach 909 | No scene |
| 41 | 676 off | From the save point of 1257 walk (1659, -1838), (1703, -1841), (1736, -1831) to the first crypt door | No scene, 676 still off; the crypt opens |
| 42 | 676 off, skeletons 2 and 3 killed first | Into the box | The scene runs to its end, about 360 ticks shorter; 676 on |
| 43 | 273 off, movie 42 not seen | Beat the King | 274 on right after the movie |
| 44 | 78 off | Lure a skeleton over a plate, hero off it | Nothing moves |

### C18. Open points

| # | Question | Default |
| --- | --- | --- |
| 1 | How long is Roberta's first walk in the hall of 1244 in play, and is she seen free under line 14? | keep the calls as told; the effect is small |
| 2 | What does a skeleton of 1257 do that is dying in the tick the scene plays the rising clip on him? | let the clip play, then let him die |

## Part D: the Abandoned Mines, Cogham, the Glade and the thieves' den (steps 3.35 to 3.46)

### D0. Scope and how to read this

This part covers the road into the mines (packs 893, 851, 822, 861, 864 and the side cell 874), the freeing of Cogham (842) with the Tattered Cloak, Illusen's Glade (706, 956) with the Rope Gun shaft, the Glade top (985) with the Gelert Assassin, Meridell Village under occupation (1023) and the thieves' den (1139). It ends with the drop into the sewers.

- Positions are (x, y, z) in units, y up. "Distance" is horizontal unless said otherwise. A heading of 0 looks along +z, 90 along +x, 180 along -z.
- 60 ticks are one second. A wait of s seconds is 60 s cut down to a whole number: 0.3 s = 18, 0.5 s = 30, 0.7 s = 41, 1.5 s = 90, 3.0 s = 180. A fade out that is waited for takes one tick more: 1.0 s = 61, 0.7 s = 42. A wait may be 1 tick longer or shorter where two script steps meet.
- "Record n" is entry n of the pack's own entry list. "Object n", "trigger n", "camera n", "door n" and "line n" are the pack's own numbers. "Set n" is character region number pack + 1 + n. "Entity n" is the character number inside the pack.
- A normal camera given only by its distance stands in front of the hero and looks at his face (part A, A0).
- "First contact" is the first tick of the hero's touch. Standing in a trigger when a condition becomes true does nothing; he has to leave it and come in again (SPEC-0069, section I3.8).
- "Message a = b" is a value left on the message board for the next level. The board is not saved, and a loaded game empties it.
- Enemies: when they are loaded, wake, notice, fight and give up is told in SPEC-0069, sections H1 and H3 to H6; the Minion kinds and Drackonacks in H7. This part gives only what differs here.
- Order of a level start, script waits after a load request and calls on dead or absent characters: SPEC-0069, sections I2 and I3.
- Of every pack of this part, part G lists: sounds (G10.2), places where the music swells (G10.3), tint (G11), books (G12), fires, falls and other effects (G16), deadly ground, water and bounce pads (G17), captions of doors (G18), chests with their element (G8).
- Confidence is High unless a line says otherwise. Nothing here was watched in the running game.

**Flags that hold for the whole part.** 64 is on (Act 3 has begun; 65 follows at the first load of 956 in this act, D7.1), 248 is on (both heroes are in play, and the hero may be changed), 57 is on (the Dark Ixi hold Cogham), 47 is on, 11 is on (the village is occupied).

### D1. The route as a checklist

| Step | Place | What the player does | What comes on |
| --- | --- | --- | --- |
| 3.35 | 893, 851, 842, 851, 822 | Walks over Drackon Ridge and through the silent village to the Steppes (D2.4), climbs to the lift past its two guards, rides down, walks through 861 into the mines (D3.3) | 287 and 60 on entering 864 |
| 3.35 | 864, 874 | Frees Brennan, Giovanni, Stanley; in the cell Otto and Elspeth (all optional) | 288, 289, 292, 291, 290 |
| 3.36 | 864 | Leaps to the furnace floor, beats the Ixi Chieftain | 293 (and 668) |
| 3.37 | 864 | Walks into the exit scene **before he saves** | 58, and 288 to 292 whatever was freed; he stands in 822 |
| 3.38 | 842 | Walks into Cogham Village | item 126, the Tattered Cloak; then 59 |
| 3.39 | 706, 956 | Goes to the foot of the broken lift | 281, 66, movie 43 |
| 3.40 | 956 | Three Rope Gun shots up the shaft | 282 |
| 3.41 | 985 | Beats the Gelert Assassin | 284, 301 |
| 3.42 | 985 | Walks through the opened wall | item 30, then 67, 283, 302, movie 44; he stands in 956 |
| 3.43 | 1023 | Wears the Cloak, pays Rory 1,000 Neopoints | 303, then 13 |
| 3.44 | 1139 | Goes in by door 9 of the town | 304 |
| 3.45 | 1139 | Talks to Heermedjet | 678 |
| 3.46 | 1139 | Talks to him again with item 23 | item 23 gone, movie 49, the sewers |

Tied order: 58 before the Cloak; 281 before 282 and before the assassin; the Cloak before Rory; 13 before the den. The Rope Gun (item 36) comes from the farm; in this part only 3.40 needs it (later 3.47 and 3.59 need it too). The Mines and the Glade do not test each other, but the village needs the Cloak from the first. The cloud walls round the town are ended by flag 284, from the next load of 696 or 714 on (part B, B5).

### D2. The road: packs 893, 851, 861

The whole walk from the farm to the mines, with its crossings, is in part C, C2.1. The later walks of this part, all on foot, places as x, z:

| Walk | Packs in order |
| --- | --- |
| The mines' win to the village (3.37 to 3.38) | 822, 851 at (80, 1947), up its ladder at (197.6, 1696.8) to the east gate, 842 (D2.4) |
| The village to the Glade (3.38 to 3.39) | 842, 851, 893 at (298, 1188), 696 at (-125, 1037), 1230 at (-130, 12), 706 at (260, -361), 956 at (-114, -532) |
| The Glade to the town (3.42 to 3.43) | 956, 706, 1230, 696, 1023 by its west side (-230, 619), north side (-22, 349) or south side (142, 933) |

#### D2.1 Drackon Ridge (893)

**The hostile set follows the story, and two sets are in at once.** With 47 on the script fills one place with Minions (set 7) and another with the ridge's own Drackonacks:

| Flags | Drackonack set |
| --- | --- |
| 394 off and 395 off | set 1: 11 Drackonacks, 7 Giants |
| 394 on, 395 off | set 2: 5 Drackonacks, 4 Giants |
| both on | set 3: 3 Giants |
| only 395 on | none |

The two sets are not allies and not foes of each other: both fight only the hero. Each block holds at most 6 characters at a time, nearest first, within 280, so up to 12 can be near him.

**Set 7** (nobody has an alarm group, nobody drops anything, all are hidden until they notice):

| Entity | Kind | Place | Start |
| --- | --- | --- | --- |
| 42 | Grunt | (963, 82, 874) | wander 32 |
| 43 | Archer | (676, 63, 1006) | wander 50 |
| 44 | Archer, **no walk mesh** | (484, 93, 967) | sentry |
| 45 | Archer | (905, 82, 563) | wander 50 |
| 46 | Grunt | (925, 82, 972) | wander 50 |
| 47 | Grunt | (708, 63, 1022) | wander 50 |
| 48 | Grunt | (924, 82, 535) | wander 32 |
| 49 | Brute | (924, 82, 749) | wander 50 |
| 50 | Brute | (940, 82, 698) | wander 50 |
| 51 | Brute | (409, 69, 935) | sentry |
| 52 | Brute | (290, 69, 882) | sentry |
| 53 | Grunt, **no walk mesh** | (261, 82, 946) | sentry |
| 54 | Grunt, **no walk mesh** | (455, 71, 903) | sentry |
| 55 | Brute | (273, 82, 953) | sentry |
| 56 | Grunt, **no walk mesh** | (200, 73, 977) | sentry |
| 57 | Grunt, **no walk mesh** | (207, 76, 1098) | sentry |

Grunts 50 health, Archers 40, Brutes 300. The four Grunts without a mesh fly off toward negative x and z when they fight; the Archer without one shoots from his post (SPEC-0069, section H5, "Enemies with no mesh").

**Three chests stand high, two of them behind ladders** (places as x, height, z; High for ladders and ground, Medium-High for the ways, which were computed and not played):

| Chest | Way |
| --- | --- |
| (501, 88, 964), Potion of Revival | ladder at (446.6, 907.9), from 69.9 to 84.6; then over the roof (439, 88, 925), (462, 87.6, 954) |
| (217, 76, 1093), Ointment of Quickness | ladder at (173.7, 1087.9), from 47.4 to 68.7; ladder at (164.0, 1091.8), from 67.5 to 82.4; from that roof (81) a leap east over about 10 down to the next roof (76) |
| (205, 68, 1006), Potion of Power | on foot from (234, 62, 913) by (200, 58.7, 924) and (200, 67.5, 964) |

A fourth ladder, at (256.7, 931.7), from 65.2 to 74.6, joins two levels there and is not needed for a chest.

**Nothing here is a gate.** No flag needs a kill. The mine door at (320, 61, 872) leads to the Kreludan mine and is not the way to the Abandoned Mines. The hero walks from the ridge into 851 without a door. Save points: (318.3, 58.5, 1085.8), (775.0, 55.6, 822.9), (777.2, 45.1, 836.1).

#### D2.2 Pack 851 and pack 861

Neither has a script that does anything. **Nobody stands in them.** 861 has two sets on the disc (four Drackonacks and a Giant Drackonack; three Dark Ixi Spearmen and two Drackonacks) and 851 two with a wild petpet, but nothing loads them. A rewrite that loads every set it finds puts enemies here that the original never shows. 851 joins 893, 842 and 822, all on foot; it has a save point at (173.2, 81.1, 1399.4). 861 is the low way from the foot of the lift shaft to the mines; it joins 864 on foot at both ends, and nothing leads from it up into 822 but the lift (D3.3); save points (-240.7, 71.2, 2135.9) and (-533.8, 51.1, 1922.8). The hammer (item 22) for a later errand lies in 861 from the start.

#### D2.3 Signs of 893, 706, 842 and 1023, and the mine door of 893

All answer to the hero's body with the prompt "Examine" (3), and Square shows the line. They read the same in every act and ask no flag:

| Pack | Places (x, y, z) and lines |
| --- | --- |
| 893 | (362.8, 59.7, 1007.4) line 60; (21.7, 55.3, 1112.2) line 61. The mine door has its own prompt (6): line 58 while 405 is off, else the Kreludan mine loads |
| 706 | (83.2, 52.9, -385.8) line 0, the Negg shop |
| 842 | (30.0, 78.9, 1598.7) line 202; (11.3, 78.9, 1616.2) line 204; (14.8, 78.9, 1631.6) line 205; (56.8, 78.9, 1618.8) line 203 |
| 1023 | in (x, z): (87, 366) line 9; (157, 364) 10; (212, 843) 14; (-104, 495) 7; (-11, 392) 8; (371, 541) 12; (356, 851) 13; (334, 398) 11; (-5, 800) 15; (-110, 707) 16; (114, 905) 17; (3, 367) 19; (445, 563) 18 |

#### D2.4 The road from 893 to 822

**It goes through Cogham.** 851 is two pieces of ground, and only the village (842) joins them. Points are (x, y, z):

| Piece | Way |
| --- | --- |
| 851, south | (298, 60, 1188), (252, 68, 1246) by a lip, (168, 74, 1338), a lip up to (172, 80, 1342), save point, (180, 82, 1420) |
| 842 | in by the south gate (181, 83, 1447), street (177, 75, 1550), lips up at (177, 81, 1591) and (171, 99, 1651), out by the east gate (187, 99, 1686) |
| 851, east | from the gate **down** 13 at (197.6, 1696.8), by the ladder or a drop; (224, 89, 1718), (244, 89, 1790), (208, 96, 1822); **ladder up** at (190.5, 1839.3), from 98.5 to 112.1; (128, 115, 1846), (80, 115, 1890), (80, 111, 1947) |

- On the way back the second ladder is a drop, and the ladder at the gate, from 86.3 to 100.0, is **the only way up**: without it the hero never reaches the box of the Cloak scene (D5), and the story stops at 3.38.
- At 3.35 the village has no enemy, and the gates do nothing (57 on, 58 off). Gershwin's scene (trigger 4) lies off this way.

(High for the ladders and the two pieces; Medium-High for the way, computed with and without the ladders.)

### D3. Cogham Steppes (822)

#### D3.1 Who is there

The story decides it once per load of a set: 58 on is freed, otherwise 57 on is hostile. The hostile people are split into three places, and three invisible boxes swap them:

| Zone | Trigger | When the hero is in it | Hostile set |
| --- | --- | --- | --- |
| upper | 5 | above y 197.3 | set 3 |
| middle | 6 | y 78.9 to 191.1, north-west of the line below | set 7 |
| lower | 7 | y 78.9 to 191.1, south-east of the line; also the choice before any box was touched | set 11 |

- **Middle and lower lie side by side at the same height.** The line between them runs on the ground from about (-680, 1985) to (-190, 2572) (x, z). A rewrite that splits them by height never shows set 7.
- Between y 191.1 and 197.3 no box holds the hero, and the last set stays.

- The first box touched after a load always empties the place and loads its set, also when it is the same set.
- A swap brings everybody of the new set back except those killed. Those killed stay gone.
- With 58 on set 12 is loaded in every zone (three Mountain Crokabeks and a Drackonack, far from the roads). Set 13, with the same kinds at the same places, is **never loaded**: it asks for 531, which needs 530, which needs 529, and nothing in play sets 529 (the feather errand, SPEC-0049). Nobody of Cogham talks here in Act 3.
- Trigger 1, a small box at (-281.1, 208.4, 2280.3), is a sign: a prompt, and Square shows line 9. The water of the canal stands still in Act 3.

**Upper set 3.** Archers have 200 health, Spearmen 170. All Dark Ixi are drawn from the start; they are not a hidden kind.

| Entity | Kind | Place | Start | Alarm group |
| --- | --- | --- | --- | --- |
| 17 | Archer | (-466, 220, 2361) | patrol | 6 |
| 18, 19 | Spearmen | (-438, 210, 2313), (-403, 210, 2326) | sentry | - |
| 20 | Archer | (-385, 210, 2314) | wander 32 | - |
| 21 | Archer | (-345, 236, 2433) | sentry | 8 |
| 22 | Spearman | (-344, 225, 2446) | patrol | 8 |
| 23 | Archer | (-327, 235, 2450) | wander 30 | - |
| 24, 25 | Spearmen, **the lift guards** | (-198.4, 229.2, 2203.4), (-194.0, 229.7, 2210.9) | idle, held by the scene D3.2 | - |
| 26 | Otto the Old Miner | (-281.6, 206.4, 2276.3) | one clip in a loop, no talk | - |

**Middle set 7:** Spearmen 34 (-573, 145, 2278) patrol, 35 (-629, 150, 2328) sentry, 36 (-633, 153, 2305) patrol; all in group 5.

**Lower set 11:** Archers 50 (-33, 122, 1990) sentry, 53 (-225, 147, 2083) sentry, 56 (-352, 116, 2204) patrol, 57 (-371, 120, 2250) sentry, 59 (-443, 129, 2224) sentry; Spearmen 51 (-76, 126, 1987) patrol, 52 (-142, 135, 2063) patrol, 54 (-221, 140, 2135) patrol, 55 (-261, 140, 2163) patrol, 58 (-416, 123, 2261) wander 32. Groups: 50 in 1; 52 to 56 in 2; 57 in 3; 58 and 59 in 4; 51 in none.

#### D3.2 The guards' scene

Trigger 4 is a box at (-265.2, 213.9, 2242.5), 17.4 by 4.6 on the ground (the long side runs from (-1, +1) to (+1, -1) in x and z) and 10 high (y 208.9 to 218.9). First contact by the hero's body, 57 on, 58 off, and not yet seen since this load of the pack. The upper set must be in; whoever walks up passes the upper box first.

| Step | Ticks | What happens |
| --- | --- | --- |
| 1 | 0 | black bars come in over 1.0 s, hero held, camera 8 |
| 2 | 236 | camera 8 has ended; one tick more |
| 3 | - | camera 9; line 6 (guard 24), waits for the player |
| 4 | - | line 7 (guard 25), waits for the player |
| 5 | 12 | guard 24 plays clip 10; 12 ticks later guard 25 plays it, and the script waits for his |
| 6 | - | camera 10 starts (156 ticks, not waited for); 24 walks to (-224.3, 220.1, 2225.4), 25 to (-219.0, 220.1, 2231.6); the script waits for 25 |
| 7 | - | normal camera, hero free, both guards hostile, bars off |

"Seen" is per load and not saved. It is marked at the end of the scene, and also when the hero arrives with message 50 (by the lift or from the exit scene). **A hero who leaves 822 by 851 far enough that the pack is given up, and comes back that way, has no message, so for him the scene plays again**, as long as 58 is off. Until the scene the two guards stand in the idle start state: they never notice the hero, but a hit makes them fight.

#### D3.3 The way up, the lift and the way through 861

**The way up is a climb of 127 units, and it needs the ladders.** The hero comes in at (80, 111, 1947); the lift stands at y 238. Nothing but the ladders joins the paths at y 110 to 147 with the terraces at y 200 and more. Positions are (x, y, z). Every ladder is 1.8 wide; the place is its middle.

| Leg | Way |
| --- | --- |
| 1 | West along the path: (20, 112, 1982), low lips up to (-60, 125, 1988), (-124, 133, 2056), (-190, 138, 2086), (-228, 139, 2124), (-268, 138, 2172); down to (-288, 117, 2204) and on to (-400, 110, 2200). Lower set 11 stands along it |
| 2 | North-west by lips: (-403, 114, 2255), (-451, 127, 2231), (-451, 137, 2254), (-500, 143, 2255), (-556, 145, 2266), (-598, 144, 2275). Middle set 7 comes in. The save point (-660.3, 147.8, 2331.8) lies on this level |
| 3 | Four ladders one above the other: (-625.3, 2328.4) from 147.7 to 161.4; (-617.7, 2325.1) from 160.8 to 174.8, then a lip to 177.4; (-621.9, 2346.0) from 177.4 to 191.2; (-627.9, 2352.4) from 189.6 to 203.2. Here the upper set comes in |
| 4 | East over the terrace at y 202.5 to its edge (-555, 2394); stones: (-536, 206.8, 2400), gap 9 and a pull-up; (-500, 201.7, 2404), gap 15 downward; (-470, 199.2, 2376), gap 18.3, 2.5 lower: a running leap from (-491, 2396) toward (-478, 2383) that catches the edge |
| 5 | Ladder (-467.6, 2370.5) from 199.1 to 212.7. From there all is walking: (-441, 208, 2318), (-363, 208, 2300), (-285, 206, 2279), a lip up to (-267, 214, 2249) with the guards' scene (D3.2), (-222, 220, 2227), (-198, 229, 2203), (-172, 237, 2191), the lift |

**The leap of 18.3 can be done by either hero.** Both jump alike, there is no double jump, and a run-up adds nothing (SPEC-0033, Behavior 50). With the stick held fully he is 14.1 out at his own height, about 17 out when 2.75 lower, and 19.5 out when 6.25 lower. The body meets the edge 1.2 before the face, so he needs 17.1; he can hang on as long as his feet are not more than 3.5 below the top, which is 6.0 below the take-off. That leaves about 2 units for a jump pressed too early. He must face the stone, and the stick must stay pushed. A rewrite whose jump is shorter, or which has no catch in the air, stops here.

(High for the ladders and the ground; Medium-High for the way and the leaps, computed.) A fall costs no health, only the climb, unless it ends in the deadly ground of the canyon at y 65 to 86, or in the stream under the stones of leg 4: its bed there, y 170.5, is deadly too, and the hero comes back on the terrace before the first stone, at (-567, 216, 2397), with up to 5 hit points less (part G, G17; High). The upright barrier at about (-220, 222, 2230), object 6, stands only while 57 is off, so in this act the last leg is open. The way back down is shorter: from (-272, 214, 2224) he can drop to the path at (-280, 117, 2216) and walk out by leg 1. Two slide lines make it quicker still: from the edge of the lift terrace, (-197.5, 244.3, 2148.7) to (-345.7, 187.9, 2108.9), and from the ledge at y 174 below its end, (-359.4, 183.0, 2169.2) to (-226.3, 159.2, 2082.2), above the path of leg 1 (y 139). No line leads up.

- **Lift.** Trigger 2 is an upright cylinder with its base at (-120.3, 238.4, 2140.5), radius 6.5, height 6.5. On contact the lift stand is shown, the hero walks to record 6 and turns, the lift clip starts, 0.5 s, message 50 for world 864, and 864 loads. He comes out at the shaft foot in 864.
- **From the shaft foot he walks.** The mines proper begin about 690 units farther on. The way leads through 861, with no trigger and no message: (-121, 74, 2143), (-196, 71, 2140), (-228, 71, 2092), (-248, 70, 2020), along z 2004 to (-512, 50, 2008), (-540, 49, 1968), (-540, 49, 1920), (-605, 53, 1869). Both save points of 861 lie beside it.
- **There is no way round the lift.** The floor of the shaft at y 73.8 belongs to this low way, not to the paths of 822 above; no path, ladder or ledge leads from one to the other. 861 names only 864 as its neighbour, and 822 asks for 861 only by the lift (x from -140 to 360, z from 2022 to 2397). So 822 and 864 are joined by the two loads alone, the lift and the exit scene (High for the neighbour lists; Medium-High for the ground, computed).
- The lever (trigger 8) shows a prompt for one tick or line 8 in this act and does nothing else.
- Trigger 0, a sphere at (-121, 215.2, 2139.9), asks for pack 861 to be made ready. The request is refused by its number and has no effect.

**Arrival in 822.** From the mines, both by the lift and by the exit scene, message 50 is on the board: hero to record 6 (-120.3, 240.3, 2140.5) at the lift, then he walks to record 8 (-130.0, 2153.7), and the script waits for it. (A second value, which would put him at record 2, (-151.8, 237.4, 2170.5), is left by nobody on this road.) On foot from 851 there is no message and he stays where he walks. The lift trigger is locked from the load of the pack until this arrival step has run, on every way in; after an arrival by the lift that is the end of the walk. Without this lock the lift takes him straight back.

**He stands on the lift's top, not on the shaft floor.** In order:

1. While the pack loads, all objects are hidden first. Then the start routine shows the lift at the first frame of its clip, which is the top. From that moment its floor counts as ground. The lift does not run on this arrival.
2. The hero is placed by the load, and the pack becomes the current one. In the next pass the arrival step runs before the triggers. It puts him at record 6, facing +z. The ground is searched from 4.0 above the record, so from y 244.3 down. Two grounds lie there: the lift's top at y 239.8 and the shaft floor at y 73.8. The higher one is taken: **y 239.8**.
3. In the same step he starts to walk to record 8, 16.4 units away. The lift's top falls gently to y 239.3. After 10.9 units he steps down 1.2 to the ledge at y 238.1. The walk ends on the ledge at **(-130.0, 238.3, 2153.7)**.
4. Now the player has control. He need not do anything special: he walks off along the ledge, or steps back on the lift to go down again. The end of the walk is outside the lift trigger.

**A trap for a rewrite.** The z of record 6 is, to the last bit, the z of two corners of the lift's outline. An inside test that leaves out both ends of a rising side and counts both ends of a falling side finds two sides here. It then refuses the lift, and the hero falls into a closed pocket at y 73.8 with no way out. The original does not run into this. Each time an object is posed, it writes the outline of its floor again, and the console's arithmetic moves these corners down by one last bit. So the point no longer meets a corner, and one side counts. Do not copy the last bits. For the floors of objects, let each side count from its lower z (included) to its upper z (left out). That gives the original's answer here and at every other script point that lies over an object's floor. (High for the order, the new outline and the heights; Medium-High for the last bit, which is a property of the processor; not watched in the running game.)

The same step serves Act 1, whenever the hero comes up from 864 by the lift. Nowhere else in the game does a script point meet a corner of an object's floor.

Save point: (-660.3, 147.8, 2331.8).

### D4. The Abandoned Mines (864) and the cell (874)

The fight itself is in SPEC-0014 ("Pack 864: the Abandoned Mines furnace floor (mode 1)"), the full script in SPEC-0044, "864". Here is the order in which it has to work.

#### D4.1 Start and zones

At the start 287 and 60 come on and **level state 3 is set**: this holds the Chieftain, and only the end of his opening scene clears it. The main place gets set 1 (58 off) or set 0 (58 on). Then zones swap sets:

| Zone (script group) | Main set | Captive, if his flag is off |
| --- | --- | --- |
| 2, the east | 1 | Smithy Brennan, entity 45, at (-362.4, 46.0, 1709.9), flag 288 |
| 5, the middle | 1 | Giovanni, entity 47, at (-741.4, 54.4, 1673.7), flag 289 |
| 3, the west | 1 | Stanley, entity 48, at (-1075.1, 33.8, 2067.7), flag 292 |
| 4, the furnace | 4: only the Ixi Chieftain, entity 44, at (-798.6, 45.3, 2283.7) | Mayor Jurgin, entity 43, flag 58 |

- So the archers and Drackonacks of set 1 vanish as soon as the hero is in the furnace zone, and come back (without the killed ones) when he enters another zone.
- A place is loaded again only when the wanted set differs from the one the zones last asked for there. The set given at the start does not count as asked for, so **the first zone touched after a load always empties the main place and loads its set, also when it is set 1 again.**
- **The west and the furnace zone overlap.** On the floor between about x -1029 and -959, z 2006 and 2052 (floor 37 to 44 high), on the way from the west part to the ledges before the furnace, the hero is in both. A zone asks again on every tick of contact, not only at the entry, so there the two ask in turn: set 1 and set 4, Stanley and the Mayor are thrown out and loaded again as long as he stays in the strip, and the archers and Drackonacks near it come and go. It ends when he leaves the strip: the zone he is then in has the last word. (High for the volumes and the rule, not watched.) A rewrite may let the last zone keep its sets until he has left it; nothing in the story depends on it.
- The zones test no hero's body: a shot that flies into another zone asks for that zone's sets too, and the hero's own zone puts it right on the next tick.
- Set 0 has only beasts: Drackonacks, Spyders and Giants. With 58 on, the first zone he enters other than the furnace brings set 1 back in place of set 0. That is how the original behaves, though the mines are "freed".
- The furnace zone is several volumes; one of them, a cylinder of radius 187 round (-918, 2290), also holds the exit platform. So the Mayor, who stands on that platform at (-896.9, 2154.6), is there both before and after the fight.

**Set 1:** Dark Ixi Archers (200 health) 19 (-698, 55, 1876) patrol, 24 (-321, 41, 1803) patrol, 25 (-778, 57, 1873) sentry, 26 (-776, 55, 1884) patrol, 27 (-394, 38, 1740) patrol, 31 (-958, 42, 1742), 32 (-911, 42, 1735), 33 (-914, 52, 1684) sentries, 35 (-657, 59, 1683) hides, wakes at 80, 41 (-1157, 42, 1910) patrol. Drackonacks 20, 21, 22 round (-420, 42, 1885) hide 5, group 2; 23 (-253, 51, 1837) hides 100; 28 (-1106, 49, 1890), 29 (-1050, 42, 1902), 30 (-1036, 31, 1972), 34 (-730, 46, 2022) hide 5; 38, 39, 40 round (-850, 33, 1794) hide 15, group 4. Giants 36 (-737, 58, 1591) sentry and 37 (-817, 42, 1586) patrol, group 3. Archers 25 and 26 are group 6.

**Dangers all the time:** carts take 10 health when one passes within 2 units, then nothing for 0.3 s; lava bubbles 50, then nothing for 100 ticks.

#### D4.2 The captives

All are optional: the exit scene sets all five flags. Each talk works in the captive's zone and tests nothing but that he is there.

| Who | Line | Then | Flag |
| --- | --- | --- | --- |
| Brennan | 0 | camera, hero placed beside him, clip, he walks off, fade out 1.0 s (61), flag on, he is gone, fade in 0.7 s | 288 |
| Giovanni | 1 | the same | 289 |
| Stanley | 5 | the same | 292 |
| Mayor | 3 | he is simply gone after the line; no scene, no flag. If the hero then enters another zone and comes back while 58 is off, the Mayor is there again | - |

**The cell (874)** is entered on foot from 864. Otto stands at (-1044.8, 46.6, 1826.7), Elspeth at (-1085.6, 33.4, 1823.9). Their talks set 291 and 290. Three Dark Ixi Archers stand idle there (they notice nobody and fight only when hit) at (-1193, 32, 1749), (-1149, 36, 1838), (-1190, 50, 1852); with 58 on three plain Ixi Archers (65 health) take their places. 864 itself asks for Otto and Elspeth too, but into a place that was never made, so they never appear in 864.

#### D4.3 Into the furnace

**The way there from the east end is all walking, with one drop** (x, y, z): (-605, 53, 1869), (-705, 51, 1875), (-765, 54, 1810), (-885, 54, 1785), down 9 at (-908, 45, 1761), (-1004, 36, 1744), (-1012, 36, 1864), (-1040, 40, 1892), (-1112, 50, 1900), (-1156, 45, 1944), (-1108, 44, 2020) with Stanley just east of it, (-1112, 47, 2100), (-1076, 50, 2156), (-1004, 50, 2172), (-944, 50, 2120). The way back up at the drop is the pack's only ladder, at (-932.2, 1685.2), from 41.6 to 55.2, beside the save point (-963.2, 42.5, 1699.9). The story does not need it. (Medium-High, computed.)

1. From the miners' ledges: (-945, 50, 2120), (-922, 50, 2157), (-927, 50, 2180), (-934, 49, 2212).
2. A running jump from (-936, 48.9, 2222) east to (-918, 40.6, 2226). **There is no way back up from here.** Before the fight the way on leads over the slabs. A hero who drops down here again between the defeat and the exit scene (293 on, 58 off) cannot leave any more; if he saves here, that save is lost for good (D4.6). Once 58 is on there is no trap: every load then shows the 23 slabs up and both stone blocks fallen, so the way to the exit platform is open. (High for the objects, Medium for the jumps.)
3. Save point (-899.5, 41.4, 2217).
4. Over the 23 slabs from (-888, 39.6, 2239) to (-850, 39.7, 2274).
5. Trigger 1: upright cylinder at (-828.5, 40.6, 2292.5), radius 19.1. It is set up only while 58 is off, and asks only whether the hero is inside, not for a first contact.

#### D4.4 Tick table of the opening scene

| Tick | What happens |
| --- | --- |
| 0 | hero held; fade out to orange (255, 64, 32) over 1.0 s |
| 61 | bars on; hero to record 45 (-839.1, 40.6, 2282.7); Chieftain to record 46; weapon in hand; **both heroes are filled up to full health**; fade in 1.0 s; camera 8; line 6, waits for the player (its end is C) |
| C | camera 10 |
| C + 30 | the Chieftain's clip starts, and is waited for |
| C + 158 | he is let go by the script (level state 3 still holds him); the ground shakes for 3.0 s; camera 11; first of six stones drops, one every 20 ticks |
| C + 396 | camera 11 has ended |
| C + 426 | camera 7; the slabs begin to move |
| C + 456 to C + 588 | the 23 slabs sink one after the other, one every 6 ticks |
| C + 677 | the last slab is down; normal camera; **hero free, level state 3 clear, Chieftain free** |

The way back is now lava; the ground below y 28 kills.

**The win.** At 0 health the Chieftain posts level state 0. The script then sets 293, and one tick later the end scene starts (E = the tick it starts):

| Tick | What happens |
| --- | --- |
| E | level state 3 set again; fade out 1.0 s. **The hero is not held yet and can still move** |
| E + 61 | black; hero held and put at record 47, Chieftain to record 46; fade in; camera 10 |
| E + 91, E + 219 | his two clips, each waited for; a shake with the second |
| E + 327 | 668 on; stone block 15 falls, camera 5 |
| E + 376 | stone block 16 falls, camera 6 |
| E + 605 | after 3.0 s: the Chieftain is gone, level state 3 clear, camera 15 |
| E + 973 | normal camera, hero free |

The two blocks are the way out to the exit platform.

#### D4.5 The exit scene

Trigger 22 is a sphere at (-898.8, 47.4, 2159.2), radius 6.3. It needs the hero's body and 293, and plays once per load.

Hero held, bars in, hero to record 55, weapon away, objects 94 and 93 play; camera 16, waited for; 20 ticks; the Mayor walks to record 54, waited for; camera 17; line 3; his clip, waited for; 1 tick; he walks to record 56, not waited for; fade out 1.0 s (61); the Mayor is gone; bars off, normal camera, fade in begins; **58, 292, 291, 290, 289, 288 on in this order**; message 50; 822 loads. The hero arrives by D3.3.

- If the player has talked to the Mayor and has not been in another zone since, he is not there. The walk and the clip then take no time, and line 3 still appears.
- **What moves is a small lift** (object 94): a square platform, 10 by 10, that hangs over the Mayor's place, centre (-897.6, 2154.6), its top at 64.9, 17.5 above the floor of the exit platform. In 360 ticks it comes down 16.4 and stops with its top at 48.5, one step above that floor. Object 93, a part beside it, comes down with it and swings aside (460 ticks). Until the scene it hangs up there, solid and out of reach; after a load with 58 on it stands down. Nobody rides it: the load comes first.
- Otto, Elspeth and the other miners are not in this scene.
- The plain exit, trigger 24 at (-120.3, 73.8, 2140.5), radius 6.5, is the lift foot back to 822. It is always there and is locked during an arrival by the lift.

#### D4.6 The save trap

The defeat stores 293 and marks the Chieftain killed; 58 comes only with the exit scene. Between the two the hero can still reach the save point (-899.5, 41.4, 2217): the exit sphere leaves a free strip of 2.9 to 6.4 units round it on its platform, from the west rim a leap of about 10 leads to the mines side, and from there he can drop to the save platform as in D4.3.

| Save made | After loading it |
| --- | --- |
| before the fight | the whole fight again, Chieftain at full health |
| after the exit scene (58 on), at any point, this one too | nothing special: slabs up, both blocks down, no trigger 1; the way is open |
| after the defeat, before the exit, at (-899.5, 41.4, 2217) | **cannot be finished.** The Chieftain is not there. Trigger 1 plays the opening scene without him, the slabs sink, nothing follows. The two blocks stand high again, so there is no way to the exit |
| the same, at one of the other three save points: (-985.2, 33.6, 1976.4), (-1226.0, 55.4, 2131.3), (-963.2, 42.5, 1699.9) | can be finished: a running jump from (-922, 50.2, 2157) east to (-908, 47.4, 2158) lands on the exit platform |

What decides is 58 alone: it is the only flag by which a load chooses where the blocks stand and whether trigger 1 is set up. Being on the save platform between the two steps is a dead end in every visit, also when he left the mines meanwhile and came back; without a save there only the way since the last save is lost.

Default for a rewrite: when 864 loads with 293 on and 58 off, do not set up trigger 1, leave the 23 slabs up, put both blocks in their fallen place, and keep the exit scene armed. Do not try to repair it by playing the end scene when he falls again: he never does. (High for the script, Medium for the ways.) See also SPEC-0068, "Ways to get stuck".

### D5. Cogham Village (842): the Tattered Cloak

No enemy stands here in this step. People follow the flags, read when the pack loads: with 57 on and 58 off set 4, which is **Gershwin alone** (entity 34, idle at (-11.9, 78.4, 1637.3), can be talked to); with 58 on and 59 off set 7, which is Tadd alone (entity 48; the scene brings its own people); with 59 on set 6. The house doors refuse with line 196 until 58.

Trigger 2 is a box at (187.4, 102.1, 1685.7), 7 by 23.5 on the ground, 10 high. First contact by the body, 58 on, 59 off, and 56 on (it is, after Act 1; with 55 on and 56 off the same box plays a scene of Act 1).

| Step | Ticks | What happens |
| --- | --- | --- |
| 1 | 61 | hero and weapon held; fade out 1.0 s |
| 2 | 30 | set 7 in: Tadd at (174.8, 98.8, 1679); hero to record 8 (180.2, 99.0, 1682.9), weapon away, bars on |
| 3 | 61 | fade in 1.0 s starts and camera 9 with it; 1.0 s and one tick |
| 4 | - | line 69 (Tadd), waits for the player |
| 5 | 72 | Tadd walks to (159.8, 99.0, 1673.5), not waited for; 1.2 s; then the hero starts to walk after him |
| 6 | 61 | the fade out of 1.0 s starts in the same tick as the hero's walk |
| 7 | - | set 2 in: Mayor 21, Rose 22, Giovanni 23, Ingmar 24, Serene 25, Ruffie 26, round (6, 77, 1629); hero to record 9 (-2.6, 78.6, 1632.5) |
| 8 | - | fade in starts and in the same tick the hero is moved to record 15 (-7.3, 78.6, 1635.1) and the fade starts anew, 1.0 s; camera 22 at one third speed |
| 9 | about 75 | the hero walks 16.4 units to record 16 (7.2, 78.6, 1627.2). **Only this walk is waited for.** Camera 22 would run about 348 ticks and is cut off by the next one |
| 10 | 356 | camera 23, waited |
| 11 | 61 | four short waits: 20, 5, 12, 24 |
| 12 | - | line 164; camera 24; the hero asks for clip 122 and stands so for 2.0 s (120), then idle; camera 25; line 165 |
| 13 | - | **item 126 is given**, without a box |
| 14 | about 178 | camera 24; hero clip 163, waited for (88); then clip 126 for 1.5 s (90) |
| 15 | - | camera 25, line 166; camera 24, line 200; hero clip 182, waited for (about 117) |
| 16 | 42 | waits 22, 3, 14, 2 with cheers; the last cheer; one tick |
| 17 | 61 | fade out 1.0 s |
| 18 | 0 | all in one tick: bars off; set 6 in; normal camera, **hero free**; fade in of 1.0 s starts, not waited for; **59 on** |

- **59 comes last, in the tick in which the fade in starts.** Nothing can be saved between step 13 and step 18, so a half-done state cannot arise.
- The lengths are the same for Tor and Roberta (163: 22 keys, 182: 30 keys, both at 4 ticks a key). Clips 122 and 126 have no body clip in either hero's own table, only a face; the body then falls back by the rule in SPEC-0005, "Lookup miss".
- The hero is held by the script cameras, the lines and the walks. In the 30 black ticks of step 2 no camera runs yet and he is free, but cannot see.
- The scene also gives orders to characters 35 to 40. These belong to set 5, which nothing loads. **Orders to absent people do nothing and take no time.** A rewrite that waits for them hangs here.
- Trigger 4, a sphere at (-16, 76.6, 1639.9), radius 34.9: first contact by the body, 286 off, 57 on. Fade out 1.0 s (61); hero to record 14 (-7.4, 78.7, 1634.9); 30 ticks; fade in 1.0 s, waited for (61); 1 tick; line 90, spoken by Gershwin; 286 on. The script does not hold the hero. It needs no victory. After 58 Gershwin is not there, and the line still appears.
- With 59 on set 6 stands about: Tadd 41, Ruffie 42, Gershwin 43, Rose 44, Stanley 45, Mayor 46, Giovanni 47. Their talks: SPEC-0045, "842".
- There is no save point in the village. The nearest is in 851. The four signs: D2.3.

### D6. The Tattered Cloak: the rules this part needs

The full rules are in SPEC-0021, "Tattered Cloak (item 126)". In short:

| Question | Answer |
| --- | --- |
| Who has it | both heroes, each in the own cloak place. Owning is not wearing |
| Put on, take off | item screen, Items page, Square, for the active hero; the outfit and the cloak change places |
| What takes it off | any attack step; **any hit that is handled, also one of 0 damage**; getting a new outfit while it is worn |
| How it comes off | a white flash of about 40 ticks in which the hero cannot act; then the old outfit |
| Loading a save | Tor, when he is the selected hero, comes back without it; Roberta keeps hers. (Quirk of the original.) |
| Changing hero | each hero wears his or her own; the test is always for the active one |
| While worn | no weapon in hand, no shield, no attack. Hidden enemies can be seen |

**What it does to enemies.** It is not invisibility.

| Test of an enemy | With the Cloak |
| --- | --- |
| wall between them | never notices |
| clear sight, nearer than the near edge of its range | **notices at once, as always** |
| clear sight, between near and far edge | half the chance |
| an enemy that waits hidden for a distance ("hide n") | **comes out all the same** |
| alarm from its group | comes out all the same |
| an enemy already fighting | goes on |
| a boss | **no difference at all** (High): no boss controller asks for the Cloak or makes a notice test. He starts, chases and hits as always. His ordinary helpers (Bashers, Spyders) follow the rows above |

**The Cloak in a boss fight** only harms the player. It gives no armour and no block, and the first attack or hit costs the 40 ticks or so of the white flash, in which he can be hit again. One exception: a hit takes the Cloak off only while no weapon is marked as drawn. The scenes that ready the weapon (the Chieftain in 864, the Assassin in 985, Juppie in 1217, the Sisters in 1122, the skeletons in 1257) set that mark also for a hero in the Cloak; from then on hits leave it on, and only his own attack takes it off (Medium-High: from the rules, not played). Where the mark is not set, a killing hit in the Cloak does not kill: he stands up at 0 health, and the next hit does (SPEC-0055, Edge cases).

**The guards of the town have no test of their own for the Cloak.** All 22 are of the "hide 100" sort, so they would come out for a hero in the Cloak too. The Cloak works in town because the script takes the guards out of the world while it is worn (D9). Build it that way.

### D7. The Glade

#### D7.1 Pack 706, the approach

- The barrier stands only if, when the pack loads, 248 is on and item 14 (Illusen's Charm) is missing. Then object 0 blocks the way and trigger 0 shows lines 2 and 3. The script does not push the hero back; the solid object holds him. The Charm is not used up.
- The people and enemies follow the highest flag that is on among 63 to 67. On the first way up 65 is still off (956 sets it when it loads), and nobody hostile stands here. From the next load on, with 65 on, 66 off: two hidden Grunts at (-29.8, 51.1, -506.6) and (-106.0, 50.9, -458.1), each wandering 50. With 66 on, 67 off: two Grunts at the same places, as another set, so kills of the first pair do not count for the second.
- The Negg shop is shut with line 1 while 64 is on and 67 off. Its sign: D2.3.
- Save point (18.9, 55.8, -523.0).

#### D7.2 Pack 956 while 67 is off

**Enemies, set 9, all of them in at once** (up to six near the hero):

| Entity | Kind | Place | Start |
| --- | --- | --- | --- |
| 30 | Warrior | (-285, 101, -783) | wander 50 |
| 31 | Warrior, **no walk mesh** | (-701, 63, -780) | wander 50, group 1 |
| 32, 35 | Warriors | (-689, 125, -711), (-689, 71, -711) | patrol |
| 33 | Warrior | (-573, 71, -700) | patrol |
| 34, 36 | Warriors | (-704, 83, -484), (-675, 40, -484) | patrol |
| 37, 41 | Wizards, **no walk mesh** | both (-663, 100, -603) | patrol |
| 38 | Wizard, **no walk mesh** | (-744, 77, -645) | sentry, group 1 |
| 39 | Wizard | (-788, 114, -743) | wander 50, group 1 |
| 40 | Wizard | (-643, 56, -665) | wander 50, group 1 |
| 42 | Wizard | (-153, 114, -697) | wander 50 |
| 43 | Wizard | (-640, 63, -538) | wander 50 |
| 44 | Wizard | (-590, 48, -877) | hides, wakes at 30 |

Warriors 100 health, Wizards 200. No flag needs a kill. Those without a mesh do not hold their ground when they fight (SPEC-0069, section H5). But the script of 956 asks in every pass, for each of the entities 0 to 51 that has no mesh yet, for the mesh of his kind that contains his present place and is nearest in height. The first one found stays his for the rest of the load. So **Warrior 31** walks off toward negative x and z, comes over a walk mesh after about 25 units (some 2 s) and from then on chases like the others. The three **Wizards** shoot one to three times and vanish. 37 and 41 would meet a flying mesh only after about 90 units, 38 never. (High for the rule, Medium for the distances.)

**Friends** come only if 67 is on when the pack loads: three zones then swap them (Celestia and Killian in the low east; Galvin, Myrtle and Caleb in the low west; Illusen and Random on the plateau).

**The Negg house, door 0:** line 71 while 64 is on and 67 off.

**The lift never runs in Act 3.** Object 9 is the lift while 66 is off, object 10 the broken one with 66 on.

Save points: low (-646.8, -7.5, -668.6) and high (-662.2, 122.6, -721.5), on the way to the ledge of D7.4.

#### D7.3 The foot of the lift

Trigger 10 is a sphere at (-720.6, 4.4, -833.7), radius 34.2. First contact by the body, 248 on, 281 off. In this order: 281 on; 66 on; object 9 off, object 10 on; movie 43; 2 ticks; if item 36 is missing, line 65 with Roberta active or line 64 with Tor; the three rope targets are switched on. The hero is not held, apart from the line box.

- The movie plays at the end of the pass in which it is asked for.
- **The targets also get their state on the first update after every load:** on if 281 is on, off if not. So a game saved after movie 43 has them. A rewrite that switches them on only in this scene blocks the story after a load.
- Without the Rope Gun the scene plays all the same. The hero walks out, fetches the gun at the farm and comes back; no second scene is needed.

The surest way to the sphere: from the basin at (-775, -8.8, -818) jump to the wall, pull up onto the terrace (y -2.2), again onto the dais (y 4.4), then walk east (Medium).

#### D7.4 The shaft: three shots

What each shot needs: item 36 held; the hero standing idle; the right stick up or down starts aiming; the target nearer than 110 to the **camera's eye** and within 0.998 (cosine, about 3.6 degrees) of the camera's direction, with nothing between; then R2. Tor holds R2; Roberta needs R2 as her chosen attack. Either hero can do it. Aiming does not start from the rope or from a hang. Rules of the pull: SPEC-0033, "State 27 (rope gun)".

| Shot | Target | From where | Lands on (after letting go) |
| --- | --- | --- | --- |
| 1 | target 2, (-720.7, 34.7, -838.2) | the dais, y 4.4 | pad y 27.3 to 28.0, x -724 to -717, z -842 to -835 |
| 2 | target 1, (-673.3, 53.9, -827.6) | that pad | pad y 46.4 to 47.3, x -677 to -670, z -831 to -824 |
| 3 | target 0, (-712.1, 79.3, -832.0) | that pad | top plate y 67.8 to 68.7, x -716 to -709, z -836 to -829 |

- The pull goes 0.8 unit a tick and ends with the hero hanging just below the target. **Square lets go**, and he falls straight down 6.7, 6.7 and 10.6 onto the pad under it. The pads lie under the targets; that is the whole trick of the puzzle.
- **There is no wrong order that locks anything.** Falling off means starting from the dais. Nothing is timed. Nothing is saved but 282.
- Touching something solid during the pull lets go, and so do a hit that counts and Square while he hangs. The Cloak does too: put on, it ends the rope. It must be off to shoot.
- Trigger 11, a sphere at (-702.1, 68.2, -824.9), radius 11.1: first contact, 281 on, 282 off: 282 on. Nothing is shown. **Nothing on this road tests 282**, so missing this sphere does not stop the player.

**On to the assassin.** Trigger 15 is a slab at (-641.5, 131.7, -576.3), 67.3 wide, 7 deep. First contact by the body, 66 on, 283 off: fade out 1.0 s (61), load of 985 requested, 3.0 s (180), fade in 2.0 s. The hero is **not** held, but the picture is black.

Trigger 12, farther on at (-596.0, 133.9, -511.7), is an old ending without a fight (282 on, 284 off: 284, 67, 20, 302, movie 44, Charm taken, Globe given). It lies behind trigger 15 and cannot be reached first (Medium). Default: build it, or leave it out; do not place it where a hero can reach it.

### D8. The Glade top (985): the Gelert Assassin and his doubles

The fight is told in full in SPEC-0013: "Fight AI build guide" (G1 to G15) and "Arena build guide". This section gives only the frame of the level script.

**Start.** The pack is shared with a fight of Act 1. **281 on chooses the assassin.** Characters 5, 7 and 8 are refused. 0 is the assassin and 1 to 4 are his doubles, all five at (-623.7, 121.9, -542.2) with 800 health each; 6 is Illusen, in view behind the wall. Both sealing walls are on. The hero is put at record 9 (-637.0, 122.7, -567.2), camera 3 **behind him** (half a turn).

**Level states as the clock of the fight:**

| State | Set by | Meaning |
| --- | --- | --- |
| 0 | script, last act of the opening | fight on |
| 1, 3, 5 | the boss, at 599, 399, 199 health or less | asks for the scene |
| 2, 4, 6 | script, at the end of that scene | fight goes on |
| 7 | the boss at 0 health | asks for the end scene |
| 8 | script | end scene done |

**Opening** (a tick more or less at each camera; every line waits for the player):

| Ticks | What happens |
| --- | --- |
| 1 | bars at once; hero held at record 9 |
| 117 | **both heroes are filled up to full health**; fade in 1.0 s; camera 25; 30 ticks after its start the boss's clip 25 (77); the script waits for the end of the camera |
| 30 | the last picture stands |
| 30 | camera 26 |
| - | boss loop 1; line 0; camera 27, line 1; camera 26 |
| 20 | - |
| - | boss loop 3; lines 2 and 3 |
| 1 | boss clip 4 starts and is cut off by the next one |
| 149 | camera 30; boss clip 2, waited for |
| - | camera 33, line 4; camera 28, line 5 |
| 237 | camera 29, waited for. **At its end the hero is free** and the picture goes back to the normal camera |
| 30 | weapon in hand; 0.5 s |
| 0 | bars go out over 1.0 s; boss let go; **level state 0** |

Without the player's reading time this is about 615 ticks. For half a second the hero can move while the boss is still held.

**The three scenes.** Hero held; fade out 1.0 s (61); bars at once; boss to record 27 (-624.3, -545.8), hero to record 28 (-634.8, -561.1); fade in 0.7 s; boss clip 25; camera 31 (117), waited for; then

| Scene | Boss | Lines | Ticks before the first line |
| --- | --- | --- | --- |
| 1 (state 1) | clip 4 (97), waited for; 30 ticks | 8; then clip 23 starts | 305 |
| 2 (state 3) | crouch loop 5; 30 ticks | 9; then clip 22 starts | 208 |
| 3 (state 5) | crouch loop 6; 30 ticks | 10; camera 32, line 11; camera 26, line 12 | 208 |

then bars off, camera 29 (237) waited for, and in the tick of its end hero free, boss let go, level state 2, 4 or 6. No call for the normal camera follows: **camera 29 is played in the way that frees the hero and gives the picture back at its end** (SPEC-0027, "Scripted cameras", end mode 2). A rewrite that lets every camera stay on its last picture leaves the hero held for good here. A blow that takes him through two limits at once plays the scenes one after the other.

**The doubles.**
- They are true fighters, not pictures: they have health, can hit and be hit.
- They are parked at the start: not drawn, not hittable, no AI. The boss's mirror attack wakes them. On the first one they appear at the common home place.
- **Any hit parks a double again.** It is never killed for good, and hurting it takes nothing from the boss.
- During the three scenes only the boss is held. The clocks of doubles that are awake run on.
- They all go at the boss's death. No count of them matters; only the boss's own health does.

**End scene (state 7).** Hero held; fade out 1.0 s; bars; places as above; fade in 0.7 s; boss clip 25; camera 31 waited for; loop 7; 30 ticks; line 13; clip 24; 18 ticks; fade out 0.7 s (42); normal camera; **284 and 301 on**; the north-east wall off; all five gone; its glow effects off; fade in 0.7 s; level state 8. The south-west wall stays.

**The reward is a second step.** Trigger 4 is a slab at (-596.0, 133.9, -511.7) behind the opened wall. It asks only for the body. With 284 on: one tick after the touch the script marks it, in the tick after that it gives item 30 without a box, sets 67, 283 and 302 and plays movie 44. The hero then stands in 956 at record 0 (-703.1, 12.1, -813.4), at the foot of the lift, in the freed Glade. He keeps the Charm. Flag 20 stays off.

- 301 keeps movie 48 from playing. It does not end the cloud walls round the town: 284 does, at the next load of 696 or 714 (part B, B5).
- 984, the Negg house, opens with 67.

**Dying.** One hero falls: the partner takes his place and the fight goes on with nothing reset. Both fall: game over; Continue loads the last save. The pack has no save point and its only exit is the reward, so "284 on, 283 off" can never be saved.

### D9. Meridell Village under occupation (1023)

With 11 on the town is dark. The friendly people of the other times are not there. There is one save point, (-27.3, 25.4, 609.3).

#### D9.1 The watcher

Two parts share one word, "the town is in its Cloak state" (W). It is not saved.

**At the start of the pack:**
- Cloak worn: W = on. No scene, no guards.
- Cloak not worn: W = off, wait 5.0 s (300 ticks). If it is still off, the **guard scene** plays with line 20, and the guards are there afterwards.

**Each tick, while no scene runs:**

| Now | What happens |
| --- | --- |
| the active hero wears the Cloak | 303 on at once |
| Cloak on, W off | wait 5.0 s; if still on: the scene with line 21, both guard places emptied, W on |
| Cloak off, W on | wait 5.0 s; if still off: the scene with line 20, guards in, W off |

If it changed back within the 5 s, nothing happens. The two parts count their 5 s separately: a hero who puts the Cloak on while the start still waits stops the start's scene, and the watcher's own 5 s begin at that moment.

**The scene:**

| Step | Ticks | What happens |
| --- | --- | --- |
| 1 | 61 | fade out 1.0 s; both guard places emptied |
| 2 | - | set 5 in: the Dark Knight at (65.7, 111.2, 607.7); camera 6 on him |
| 3 | 61 | fade in 1.0 s, waited for |
| 4 | - | line 20 or 21, waits for the player |
| 5 | 61 | fade out 1.0 s; the Dark Knight gone; normal camera |
| 6 | 61 | line 20 only: sets 4 and 3, the guards, in; then in both cases fade in 1.0 s, waited for; **W changes only now** |

**Who holds the hero:** nobody during step 1, so he can walk on while it gets dark. From step 2 to the end of step 5 camera 6 holds him, as every script camera does (SPEC-0069, section I3.7). The normal camera frees him, and in step 6 he can move while the picture comes back. With line 20 the guards are already there in these 61 ticks.

#### D9.2 The guards

22 in all; every one hides and comes out when the hero is within 100 (times the gait factor: 70 standing, 150 walking, 175 running). No alarm group: one that comes out calls nobody. They stand at y 27.5, two Brutes higher: (-120, 727) at 28.6 and (303, 862) at 32.6. Places as (x, z):

- **11 Brutes** (300 health): (-102, 529), (376, 652), (292, 791), (26, 426), (346, 418), (-21, 658), (350, 537), (53, 783), (-120, 727), (303, 862), (182, 425).
- **11 Wizards** (200 health): (122, 405), (-46, 770), (369, 590), (358, 749), (253, 829), (97, 806), (-111, 664), (-21, 514), (19, 388), (257, 428), (-47, 608).

At most six of each set are present at a time, the nearest. All have a walk mesh. Killing them opens nothing. The killed stay gone when the guards come back later.

A hit takes the Cloak off. **Five seconds later the guards are back**, all round the hero, after a scene in which he could not see. The player's answer: put it on again; five seconds later they are gone.

#### D9.3 Rory and the price

Rory the Shady Guy (entity 94) is at (392.4, 27.5, 697.7) and wanders 10. He is loaded by trigger 33, a sphere at (446.5, 612.9), radius 132.2, and stays until the hero leaves it. The other two zones bring a few townsfolk in turn, one set at each visit: trigger 32 at (193, 901), radius 159, sets 25, 26 and 27; trigger 34 at (-107, 630), radius 153, sets 29 and 30.

The talk with the Cloak worn and 304 off:

| Step | What happens |
| --- | --- |
| question | line 881 the first time; then 882 and 883 in turn; yes or no |
| yes, at least 1,000 Neopoints | 1,000 taken, **13 on**, line 884 |
| yes, less | line 885 |
| no | line 886 |

- **He takes the money again** if asked again before the hero has been in the den: he tests 304, not 13. Default: as the original; a kind rewrite may test 13.
- Without the Cloak, or with 304 on, he only says lines 887, 888 and 889 in turn. **He sells no treasure maps in Act 3**: he does that only while 216 is off, and 216 comes on at the end of Act 1 and stays on.
- Talking does not take the Cloak off.

#### D9.4 Doors

| Door | Place | Rule |
| --- | --- | --- |
| 9, the den | (433.8, 30.1, 649.4) | 13 off: line 3. 13 on: 1139 loads; 3.0 s |
| 10, the grate | (404.8, 29.7, 659.2) | 35 off: line 6. 35 on: message 20, the sewers load. Waits 3.0 s either way |
| 0, the castle | gate object 5 | 15 off: line 23 |
| 1 and 5 | tavern, recruitment | 10 on (it is, since the end of Act 1): line 3 |
| 2, 3, 4, 6, 7, 8 | food (1172), potions (1143), curios (1136), armour (1131), smithy (1133), magic (1140) | **open**: they ask only for 136, on since Act 1. Square, the house loads; 3.0 s. All six sell: part G, G7.12 and G8 |

The thirteen signs of the town: D2.3. The den's door does not test the Cloak. Coming back from the den the hero stands at record 12 (436, 28.1, 649.5), heading 90; from the grate at record 17 (401, 29.3, 659.2).

Leaving the town and coming in again is a new start: 5.0 s after it the scene plays again unless the Cloak is worn.

### D10. The thieves' den (1139)

A room with no enemies that start a fight, no save point, and no name on the screen.

**Start:** if 304 is off, 304 and 13 come on. The trapdoor (object 0) stands open if 35 is on. It is a solid lid, 3 by 4 and 1.9 high, centre (26.1, -2.8) when shut; open, it lies 4.3 further toward -x. The floor under it has no hole: nobody falls in by walking, only by the Square at door 1. The hero arrives at record 0 (47.6, 0.9, -40.6) from the town, or at record 1 (40.6, 0.9, 10.0) with message 10 from the sewers; camera at distance 5.

**Doors.** Door 0 at (47.3, 2, -41.9): back to the town. Door 1 at (26.1, 0, -3.0): 35 off: line 0; 35 on: message 10, the sewers load, he falls in.

**Heermedjet** (entity 0, (48.5, 0, -36.9), right beside the way in). The first row that fits counts:

| Test | What happens |
| --- | --- |
| 319 on | lines 33 to 35 in turn |
| 305 on | lines 30 to 32 in turn |
| 678 off | **678 on, line 36; also when the treasure is already in the bag** |
| item 23 held | all of item 23 taken, message 10, movie 49, then the sewers (1129). No line |
| else | lines 27 to 29 in turn |

So the handing over always takes two talks. The trapdoor is not used the first time: the movie shows the fall.

**In the sewers** the pack's start sets 35, and the arrival with message 10 sets 305, drops the hero from record 1 with a long fall and shows camera 4. Neither flag is set in the den. If a rewrite sets 305 in the den and the load fails or is skipped, he only hears lines 30 to 32 from then on.

**The others:**

| Who | Place | What |
| --- | --- | --- |
| Meerouladen (1) | (29.8, 0, -20.8) | talk only |
| Gil the Fence (2) | (40.8, 0, 8.4) | offers **one** thing per visit, drawn at random from items 50, 152, 54, 55 and 56, for 500 Neopoints. Bought: line 15; too poor: 17; no: 16. After the offer, whatever the answer, only talk until the room is loaded again |
| Drool (3), Lump (4) | (36.0, 0, -36.6), (51.5, 0.1, -15.3) | talk only |

2 to 4 are of a fighting kind. They stand idle and fight only if the hero hits them.

If item 23 (Golden Trove of Riches) is missing, it has to be fetched first (SPEC-0058, goal 347). There is no other way on.

### D11. Leaving, dying, loading

| Moment | After it |
| --- | --- |
| Leaves 822 or 864 and comes back | sets by the flags of that moment. By the lift or the exit scene, which are loads, killed ones stay gone; on foot by 851, far enough that the pack is given up, those of 822 are back (part G, G6). The guards' scene can play again if 58 is off |
| Dies in the mines before 293 | last save; Chieftain at full health, opening scene again, freed captives as in the save |
| Save in the mines after 293 | D4.6 |
| Dies or saves between the exit scene of the mines and 842 | a save with 58 on and 59 off is safe, the Cloak scene waits; without such a save the mines have to be done again from the last one |
| Saves in 956 after movie 43 | targets on, broken lift, no second movie |
| Saves at the high point of 956 | walks straight to the slab of D7.4 |
| Dies against the assassin (both heroes) | last save, whole fight and opening again |
| Loads a save in the town | W starts anew: Tor's Cloak is off (D6), so guards come after 5 s; Roberta's stays on |
| Saves after paying Rory | 13 is kept |
| Leaves the den before the second talk | 678, 304, 13 are kept; the door stays open to him |

### D12. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| Chieftain beaten, saved at the furnace before the exit scene, loaded: stuck for good | D4.6. Repair it on loading; it is a fault of the original |
| The Chieftain stands still for ever | level state 3 holds him until the end of the opening scene; or his set never loaded, because the furnace zone was not touched |
| The Chieftain attacks during his opening scene | he is let go by the scene early, but the level state holds him until C + 677 |
| The Cloak scene in 842 hangs | orders to absent people must end at once |
| After the mines the hero stands in a closed pit at y 73.8 | D3.3: the point lies exactly on a corner line of the lift's outline; count each side from its lower z, included, to its upper z, left out; and show the lift before the hero is placed |
| The lift throws the hero back and forth | lock the exit trigger during the arrival walk, in both packs |
| Enemies in 861 | nothing loads its sets |
| The archers in the mines never come back, or stand round the Chieftain | one main place, swapped by zone |
| Rope targets dead after a load | set them from 281 at the first update |
| Rope Gun does not find the target | measure from the camera's eye, not from the hero |
| The hero hangs on the rope for ever | Square lets go; he must fall onto the pad |
| Wizards of the Glade fight on and chase | three of them have no mesh where they stand (D7.2) |
| Warrior 31 of the Glade walks away for ever | the script looks for a mesh under him in every pass and gives him the first one he comes over |
| The assassin's opening does not play | 281 must choose the branch at the start, and the arrival step must mark "entered" |
| Doubles have to be killed, or their death ends the fight | only the boss's health counts; a hit parks a double |
| The Globe comes at the death | it comes behind the wall, on a touch |
| Guards run after a hero in the Cloak | the script must take them away; the Cloak alone does not stop a distance wake |
| The Cloak makes the hero invisible everywhere | it only halves the chance; near ones notice, walls help |
| Flickering guards when the Cloak is changed quickly | 5.0 s wait, then a second test |
| 303 on but no scene, or the scene before 303 | 303 is at once; the scene after 5 s |
| Rory is not there | only while the hero is inside trigger 33's sphere |
| Rory only talks and asks for no money | the Cloak is off (a hit, or the load of a save with Tor), or 304 is on |
| Rory sells treasure maps | 216 must be on in Act 3; he sells them only before |
| The middle Spearmen of 822 never appear | middle and lower lie side by side, not one above the other (D3.1) |
| The hero stays held after a scene with the assassin | camera 29 must free him at its end (D8) |
| Heermedjet takes the treasure at the first talk | first 678 and line 36; the second talk takes it |
| The hero falls into the sewers, but 305 and 35 are off | the sewers set them, on arrival and at the start |

### D13. Order of building

1. Sets by flag and by zone (822, 864), with the kill memory. *Tests 1, 2, 4, 35.*
2. The climb to the lift, the lift both ways with its lock, and the walk through 861. *Tests 3, 3a, 3b.*
3. The furnace: opening, fight, end, exit, and the repair of D4.6. *Tests 5 to 9.*
4. 842 with a script that does not wait for absent people. *Tests 10, 11, 36.*
5. The Cloak: on, off by attack and by hit, notice test. *Tests 12 to 14.*
6. 706 with its barrier, then 956: movie, targets, three shots, the slab. *Tests 15 to 19, 39.*
7. 985: the level states first with a boss that only loses health, then the boss, then the doubles. *Tests 20 to 24, 37.*
8. The watcher of 1023, then Rory, then the door. *Tests 25 to 30, 38.*
9. The den. *Tests 31 to 34.*

### D14. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 47 on, 394 and 395 off | enter 893 | Minions of set 7 and Drackonacks of set 1 both in; at most 6 of each near the hero |
| 2 | 57 on, 58 off | walk through 851 and 861 | no enemy at all |
| 3 | the same | step on the lift in 822 | 864 loads; hero walks out at the shaft foot; the exit there does not fire until he has left it and come back |
| 3a | the same, at (-628, 147, 2329) in 822 | climb legs 3 to 5 of D3.3 | y 203 after the fourth ladder, 212 after the fifth; then on foot to the lift |
| 2a | the same | walk from 893 to 822 | through 842 by its south and east gates; up the ladder at (190.5, 1839.3) |
| 2b | 58 on, 59 off, from 822 | walk to Cogham | up the ladder at (197.6, 1696.8), then the Cloak scene |
| 3b | 57 on, 58 off, at the shaft foot | walk west | 861, then the mines at (-605, 53, 1869), about 690 units, no load |
| 4 | the same | touch trigger 4 in 822 twice | scene once; guards hostile after it; again after a new load of the pack |
| 5 | 864, 58 off | enter the furnace zone | set 1 gone, Chieftain and Mayor there, Chieftain still |
| 6 | the same | enter trigger 1, press through line 6 | hero and Chieftain free 677 ticks after the line; slabs gone |
| 7 | Chieftain at 0 health | wait | 293 on; hero free 973 ticks after the scene starts; 58 still off |
| 8 | then | walk into trigger 22 | 58, 288 to 292 on; hero in 822 on the lift's top at (-120.3, 239.8, 2140.5), then walks to (-130.0, 238.3, 2153.7). He is never at y 73.8 (D3.3) |
| 9 | 293 on, 58 off, load at (-899.5, 41.4, 2217) | walk on | with the repair: no scene at trigger 1, the way to the exit is open. Original: stuck |
| 10 | 58, 56 on, 59 off | walk into trigger 2 of 842 | whole scene ends; item 126 for both heroes, 59 on |
| 11 | 58 off | the same | nothing |
| 12 | Cloak worn | press an attack | white flash; no Cloak after about 40 ticks |
| 13 | Cloak worn | take a hit of 0 damage | the same |
| 14 | Cloak worn by Tor, Tor selected, save, load | look | Tor in his outfit; the Cloak still owned |
| 15 | 248 on, item 14 missing | enter 706 | barrier; lines 2, 3 |
| 16 | 281 off, item 36 missing, Tor | touch trigger 10 in 956 | 281, 66 on; movie 43; line 64; targets on |
| 17 | save after test 16, load | aim at target 2 with the gun | target can be chosen |
| 18 | on the dais with the gun | shots at targets 2, 1, 0, Square after each | pads at y 27, 47, 68; 282 on at trigger 11 |
| 19 | 66 on, 283 off | touch trigger 15 | black after 61 ticks; hero in 985 at record 9 |
| 20 | 281 on, both heroes at 1 health | enter 985 | both at full health before the fight |
| 21 | boss at 601 health | hit for 5 | scene 1 with line 8; then the fight goes on |
| 22 | a double awake | hit it once | it is gone; boss health unchanged |
| 23 | boss at 0 | wait | 284, 301 on; wall open; item 30 not held |
| 24 | then | touch trigger 4 | item 30; 67, 283, 302 on; movie 44; hero in 956 at record 0; item 14 still held |
| 25 | 11 on, Cloak off | enter 1023 and wait | the scene starts after 300 ticks, line 20 comes 122 ticks later; then guards |
| 26 | the same | put the Cloak on after 200 ticks | 303 on at once; no line 20; 300 ticks later the scene with line 21 starts (the line itself 122 ticks after that) |
| 27 | guards in | put the Cloak on and off within 5 s | no scene, guards stay |
| 28 | Cloak worn, 304 off, 1,500 Neopoints | Rory, yes, then again yes | 500 left, 13 on, line 884; then line 885 |
| 29 | 13 off | door 9 | line 3 |
| 30 | 13 on, Cloak off | door 9 | 1139 loads |
| 31 | 304 off | enter 1139 | 304 and 13 on |
| 32 | 678 off, item 23 held | talk to Heermedjet once | 678 on, line 36, item 23 still held |
| 33 | then | talk again | item 23 gone, movie 49, hero falls into 1129; 305 and 35 on |
| 34 | 400 Neopoints | Gil: yes, then talk again | line 17; then only talk |
| 35 | 57 on, 58 off, 822 | walk along y 150 from (-633, 2305) to (-225, 2083) | set 7 near the first place, set 11 near the second |
| 36 | 57 on, 58 and 286 off | enter 842 and walk to (-16, 1640) | Gershwin stands there; fade, line 90, 286 on |
| 37 | boss at 399 health or less, state 4 off | press through line 9 | 237 ticks later the hero is free with the normal camera, and level state 4 is on |
| 38 | Cloak off, 304 off, in Act 3 | talk to Rory three times | lines 887, 888, 889; no price |
| 39 | 64 on, 65 off, item 14 held | walk through 706 to 956, save there, load, walk back into 706 after it was given up | first way: no enemy in 706; after it: two Grunts |

### D15. Open points

| Point | Default if unresolved |
| --- | --- |
| The arrival on the lift's top in 822 is worked out from the code and the processor's arithmetic, not watched (Medium-High) | as D3.3: on the lift at y 239.8 |
| The jumps of D4.3 and D4.6 and the ways in the Glade are computed, not played (Medium) | test them with the finished movement rules; keep the four points of D4.3 |
| How the enemies without a mesh look in play (893: 44, 53, 54, 56, 57; 956: 31, 37, 38, 41) | SPEC-0069, section H5 |
| Whether Rory should take the money twice | as the original |
| Lengths of the clips and walks that the scenes wait for in 842 and 985 are computed from the clips and the walk speed, 1 or 2 ticks loose (High for the clips, Medium for the walk of 75) | wait for the clip or walk itself, not for a number |

## Part E: Ancient Sewers, Oubliette, crypts and the vault (steps 3.47 to 3.60)

### E0. Scope and how to read this

This part is a build guide for the last stretch of the way to Fyora's Rod: packs 1129 (Ancient Sewers), 1130 (its gear room), 1080 (Ruined Caves), 685 (corridor and sunken channel), 1078 (Oubliette), 1079 (gate passage), 1081 (Knights Crypts) and 1096 (Meridell Treasure Vault with its tower). Pack 1077 is an unused twin of 1129 with the same script and is never loaded.

- Units are the game's own; y is up. A **tick** is 1/60 s. Tick numbers are nominal and can be off by one or two where a clip is waited for. A clip of n ticks that is waited for costs about n + 1.
- "Flag n" is a saved game flag. A "word" is private to the level script: it is forgotten at every load of that pack. "Record n" is a placement record of the pack, "object n" a placed object, "trigger n" a script trigger.
- "First tick" means a trigger answers only when the hero enters it; "each tick" means it answers as long as he stands in it.
- Where the angle of the normal camera is not told, it stands in front of the hero and looks at his face (part A, A0).
- Of every pack of this part, part G lists: sounds (G10.2), places where the music swells (G10.3), tint (G11), books (G12), fires, falls and other effects (G16), deadly ground and water (G17), captions of doors (G18), chests with their element (G8).
- Confidence is High unless marked. Nothing here was played; it is computed from the game's data and rules.
- Not repeated here: engine rules of a level start, waits and scenes (SPEC-0069, part I, sections I2, I3 and I5), waking, noticing and fighting (SPEC-0069, part H, sections H1 and H3 to H6), the kinds themselves (SPEC-0065; Dumb Skeleton and Skeleton Archer in SPEC-0064, Skeleton Legion), way points (SPEC-0058, goals 409 to 440), and the Undead Draik's fight (SPEC-0029, section 6).

Two general rules matter all through this part.

1. **A scripted shot holds the hero.** While a script camera poses the view, a free hero is put into the held state on every tick, and he cannot be hit. He is free again only when the script returns to the normal camera with release (SPEC-0027, Scripted cameras; SPEC-0052, Control locks). This is so even where the script never holds him itself.
2. **A clip that is at its end does not start again.** Asking an object to play forward when it already stands at the end of its clip finishes at once (SPEC-0030). The lifts of E8 depend on it.

### E1. Route checklist

| Step | Pack | Player does | Needs | Sets | Movie |
| --- | --- | --- | --- | --- | --- |
| 3.47 | 1129 | Crosses to the east hall; pulls the gate lever (trigger 21), then the water lever (22); the west lever (2) opens a short cut to the town | Rope Gun; way in from pack 1139 or the town | 35 and 305 on arrival; 36, 307; 38, 308; 306 | - |
| 3.48 | 1130 | Sets three gear levers and throws the main switch | 675 off | 675 | 50, once |
| 3.49 | 1080, 685, 1078 | Walks through the caves and the corridor into the Oubliette | 675; Rope Gun, or the slabs in 685 | 39, 309, 310 | - |
| 3.50 | 1078 | Pushes the first crate onto plate 7 | - | Nothing saved | - |
| 3.51 | 685 | Kills the third Restless Spirit; pulls lever 26 on the way | - | Item 18, Crypt Keys | - |
| 3.52 | 1078 | Lever 26 | - | 670, then 40 | - |
| 3.53 | 1078 | Opens the fallen gate | Keys or 312 | 311, 312 | - |
| 3.54 | 1079 | Opens two gates with the keys | Item 18 (kept) | 311 only without the keys | - |
| 3.55 | 1081 | Survives the closed room | 41 off | 313, 41; item 103 | - |
| 3.56 | 1081 | Walks to the vault trigger | Nothing tested | 314, 315; 44 in 1096 | 51 |
| 3.57 | 1096 | Beats the Undead Draik | A shield, Water and Lava Motes | 45, 316 | - |
| 3.58 | 1096 | Takes Fyora's Rod | 45 | Item 117; 317 | - |
| 3.59 | 1096 | Climbs the tower | 317, Rope Gun | 318 | - |
| 3.60 | 1096 | Leaves at the top | - | 319 (set in 1173) | - |

Steps 3.50 to 3.52 are one round trip: crate, down to the channel, lever 26, the spirit, back up through the door that lever 26 opened.

### E2. What is in memory, seams and save points

Worlds: 1129, 1080, 1078, 1081, 1096. Passages: 1130, 685, 1079. One world and one passage are in memory at a time. A pack that is dropped and read again starts anew: its script words are forgotten, its flags are not. Killed enemies are back after a pack was given up on foot. They stay dead after a save, and those of 1081 also after the door to 1096, which is a load (part G, G6). Skeletons rise again in any case.

| Standing in | Place | Other pack wanted |
| --- | --- | --- |
| 1129 | Anywhere | 1130 |
| 1130 | North part, z above about 340 to 350 | 1129 |
| 1130 | The rest | 1080 |
| 1080 | Entrance rooms, x -670 to -513, z 132 to 246 | 1130 |
| 1080 | West and middle, x -698 to -187 | 1079 |
| 1080 | South, x -513 to -286, z -166 to 4; the east part | 685 |
| 685 | z -243 to -107 | 1080 |
| 685 | z below -261 | 1078 |
| 1078 | Anywhere | 685 |
| 1079 | x below about -570 | 1081 |
| 1079 | x above about -565 | 1080 |
| 1081 | Anywhere | 1079 |

Seams with shared ground: 1129 and 1130 at x -603 to -567, z 420 to 456, y -3.7; 1130 and 1080 at x -599 to -567, z 224 to 240, y 0; 1080 and 685 at x -406 to -314, z -172 to -116; 685 and 1078 at x -538 to -318, z -672 to -364; 1079 and 1081 at x -635 to -591, z 56 to 176, y -46.6. The seam changes place only by walking; nothing fades. The vault is reached and left by loads.

Save points:

| Pack | Place | What a load there brings |
| --- | --- | --- |
| 1129 | (-1244.1, 12.0, 503.0), west | Water starts high (E3.2); no harm at the point itself |
| 1129 | (-578.4, 5.9, 510.5), east | Same |
| 1080 | (-578.3, 0.8, 146.3) | 1130 is read anew: with 675 on its door is open |
| 1080 | (-374.4, 0.9, -145.5) | Nothing special |
| 1078 | (-377.0, 1.7, -434.0) | Gate shut when 310 is on; all crates and plate doors as at the start; the Crypt Keys trap (E6.6), real but rare |
| 1078 | (-395.0, 1.7, -698.0) | Same; not reachable in time for the trap |
| 1079 | (-614.0, -45.8, 106.1), between the two gates | Both gates shut; the keys open them; no trap |
| 1081 | (-490.0, -45.7, -132.0), beyond the closed room | Only reachable with 41 on |
| 1130, 685, 1096 | None | - |

There is no save point in the vault. After a game over in the Draik fight or on the tower the player is back at the last save, normally the one in 1081.

### E3. Pack 1129, Ancient Sewers

#### E3.1 Start and arrival

At every load: flag 35 on, music of the pack, then the object states:

| Flag | Off | On |
| --- | --- | --- |
| 38 (water stopped) | Water cycle runs; water starts high; its lever stands up | Water stays low for good; lever down |
| 36 (east gate) | Block 27 solid, gate 28 down, lever up | Block 27 gone, gate up, lever down |
| 306 (short cut) | Block 26 solid, gate 25 down, lever up | Block 26 gone, gate up, lever down |

Arrival when 1129 becomes the current world by a load:

- From pack 1139 (arrival value 10): the hero is put at record 1 (-1270.3, 32.9, 515.2), falls down the shaft under a following shot that is waited for (177 ticks), then flag 305 and the normal camera in the same tick. The fall does no harm.
- From the town 1023 (value 20): record 0 (-1268.0, 23.3, 391.5), normal camera.
- In both cases the camera is 10 away, **behind the hero and to one side** (original quirk): the script passes 180 where the angle is counted in radians, so it is not half a turn. The eye is 5.98 behind him and 8.01 to the side; from the town, where he faces +z, at about (-1276.1, 385.5) in x and z (SPEC-0027, Arrivals outside the table; High).
- After a load of a save, or on foot from 1130: he is not moved.

The only door is trigger 0, a box x -1273.8 to -1266.8, y 33.7 to 43.7, z 387.7 to 394.7, over the ladder of the town room: first tick, no button, no flag: loads 1023. It fires while he is still climbing.

The Marius lines in this pack's text are never shown.

#### E3.2 The water

The moving object of this pack is the **water level**. It is not a platform and not a press.

- The script posts the height of the water every tick, for a hero who stands on ground of kind 7: the whole west hall floor (x -1129 to -651, z 400 to 553, y -9.74), the whole east hall floor (x -622 to -536, z 438 to 725, y -9.74) and the bed of the corridor between them (y -9.63). The posted height runs from **-8.97 (low)** to **-5.27 (high)**.
- **Deep water kills.** Water more than 2.3 above the hero's feet kills both heroes at once: game over (SPEC-0057, 7A; SPEC-0055, 8A). On the hall floors this is so while the posted height is above **-7.44**. High for the two rules, Medium-High for their meeting here.

One cycle, from low water:

| Tick | Water |
| --- | --- |
| 0 | Starts to rise; slow at first, faster in the middle |
| about 256 | Deadly on the hall floors |
| 560 | High; turns at once |
| about 660 | Harmless again |
| 748 | Low; rests 300 ticks |
| 1048 | Next cycle |

So the floor is safe for about 640 ticks in a row and deadly for about 405. After every load the cycle begins at **high** water and falls, so the floors are deadly for about the first 101 ticks.

Two floating platforms go up and down with the water: object 32 at (-708, 517), top -7.9 at low water and -4.2 at high; object 33 at (-670, 506), top -7.3 and -3.6. They rock under the hero: each has a middle and four sides, and when he steps onto another one of these the platform leans by about 1 or 2 degrees (at the middle it dips by about 0.13), then bobs very gently (SPEC-0042, pack 1077, Rocking platforms). Two fixed pillars with tops at y -1.3 stand at (-688, 514) and (-892, 514). On any of these, and on every ledge, the water does nothing.

**Streams on the hall walls.** Twenty-four green ribbons, each about 9 wide, reach down the walls from y 24 to the floor. They are two sets of twelve (objects 0 to 11 and 12 to 23) and change with the water; none of them touches the hero:

- At the load neither set is shown, except that object 12 shows while 38 is off.
- When the water begins to fall: the first set goes, the second set is shown, plays its clip once at speed 0.3 (134 ticks) and goes.
- When the water is low: the first set is shown, plays its clip once at speed 0.1 (401 ticks) and stays until the next fall.
- With 38 on at the load neither set ever shows.

High for sets and times, Medium that they are meant as running water.

#### E3.3 The corridor between the halls

The corridor (x -655 to -596, z 501 to 527) has a sill at y 4.4 at each end. Over its bed lies a sheet of deadly ground at y -2.4: whoever falls in from a sill dies. No ledge and no ladder runs along it. The way over is the **Rope Gun**. The pack has four rope targets:

| Target | Place | Use |
| --- | --- | --- |
| 2 | (-656.8, 12.6, 513.6) | Over the west sill; from the west hall floor up to the sill, or back from the east |
| 0 | (-578.2, 14.1, 510.3) | Over the east landing beside the save point; from the west sill, about 80 away |
| 1 | (-909.3, 19.5, 530.2) | West hall, high ledges |
| 3 | (-858.5, 19.5, 537.1) | West hall, high ledges; the Potion of Revival chest |

A target can be chosen when it is less than 110 from the camera and nothing solid stands between (SPEC-0033, State 27, rope gun). All four are on from the start; the script never touches them. High.

The crossing, with the free line, the pull and the ground under the end of the rope computed (Medium-High; not played):

1. **Hall floor to west sill, target 2.** It can be aimed at from the floor (y -9.7) between x about -718 and -658, z 484 to 540, and also from floating platform 33. The pull takes up to about 75 ticks. He hangs over the sill; Square lets go and he lands on it at y 4.4. Two places fail: close under the sill (nearer than about 5) he bumps against its edge and drops back to the floor, and from the strip west of the pillar at (-688, 514) the pillar stops him or hides the target.
2. **West sill to east landing, target 0.** It can be aimed at from anywhere on the sill. The pull takes about 92 ticks, over the deadly sheet. He lands on the ground of the save point, y about 5.9. Only from the south end of the sill (z below about 507) does he bump against a column and fall; aim from the middle.
3. **Back.** From the east sill (y 4.4, x -597 to -594) target 2 brings him to the inner lip of the west sill. In the numbers he can come down on the lip or on the strip of bed, 2 wide, between it and the sheet, from which no way leads on (Medium-Low). Let him land on the sill.

**There is no other way over.** The sheet is about 57 wide and a running leap covers 14. No walk, leap, grab or ladder joins the two sills (Medium-High, computed). So the Rope Gun is needed here, and the hero always has it since step 3.34.

**Nobody can wade under the sheet.** The four edges of the sheet are upright walls that reach from its height down past the bed. A hero on either hall floor is stopped at x -653.1 and at x -595.7, at low water too (High for the walls). They must not stop a hero who hangs on the rope above.

#### E3.4 The three levers

Caption "Use" while the lever is not used; a new press of Square.

| Trigger | Place | Test | Flags at the press | Effect |
| --- | --- | --- | --- | --- |
| 21 | (-546.6, 2.0, 637.7) | 307 off | 36, 307 | Block 27 goes at once, gate 28 rises 10.8 |
| 22 | (-548.3, 2.0, 504.1) | Water word on | 38, 308 | Water falls and stays low |
| 2 | (-1236.1, 10.9, 444.7) | 306 off | 306 | Gate 25 rises 13.2; block 26 goes at the end of the shot |

The script accepts any order. The place does not: while block 27 stands, lever 22 cannot be reached, so **21 comes before 22** (Medium-High, computed twice from ground and walls: with the block the nearest place is 9 short of the lever, without it the way is a plain walk and one climb). Lever 2 needs neither. It only joins the hall to the town room with record 0, the ladder and chest 1; it is not needed for the way on, but without it a hero who arrives from the town cannot leave that room except back up the ladder. No lever is needed for the way from the east save point to 1130.

Scenes, counted from the end of the short walk to the lever:

| Lever 21 | Lever 22 | Lever 2 |
| --- | --- | --- |
| 0 lever pulled | 0 lever pulled | 0 lever pulled, waited 56 |
| 36 sound | 36 sound | 57 fade out 31 |
| 72 fade out 31 | 72 fade out 31 | 88 gate rises (84), shot 5 |
| 103 block off, gate rises (76), shot 6 | 103 water set high, falls for 560; slow shot 7 | 173 wait 60 |
| 179 wait 60 | about 575 wait 60 | 233 block 26 off, fade out 31 |
| 239 fade out 31 | about 635 fade out 31 | 264 normal camera, free |
| 270 normal camera, free | about 666 normal camera, free | |

A fade in of 30 ticks follows each time while the hero is already free. The flags are on from the press, so a save after the scene, or a load, never needs the scene again. A used lever shows no prompt and does nothing.

#### E3.5 Characters and chests

| Kind | Places (x, z; y where it matters) |
| --- | --- |
| Tentacle | 0 (-604.5, 632.4), 1 (-582.2, 669.1), 2 (-560.6, 660.2), 3 (-569.5, 636.1), 6 (-1109.4, 532.3), 7 (-1100.6, 496.2), 8 (-1080.5, 530.6), 13 (-1255.5, 16.1, 407.3) |
| Slorg | 4 (-1001.2, 507.4), 5 (-958.5, 521.4), 10 (-613, 608.2), 11 (-552.8, 609.9), 12 (-552.8, 666.5), 14 (-875.2, 512.7) on a patrol |
| Giant Slorg | 9 (-583.1, 463.9) on a patrol, near the way to 1130 |

Tentacle 0 drops a Water Mote. No kill is needed. Chests: element seal (-1236.5, 11.0, 381.7) in the town room, Unguent (-1070.3, 9.6, 485.9), 250 Neopoints (-608.6, 9.8, 667.6), Potion of Revival (-865.7, 9.3, 540.5), Starlight Potion (-922.5, 2.0, 424.6). Two of them need a ladder from the hall floor: the Starlight Potion by the one at (-866.7, 421.2), from -13.6 to 4.0, then west along the bank at 2.0; the Unguent by the one at (-1070.5, 489.3), from -6.6 to 11.0. The Revival chest stands on a stone 7 and more above everything round it: rope target 3 (E3.3). High for the ladders, Medium-High for the ways (computed).

### E4. Pack 1130, the gear room

#### E4.1 What it is

The puzzle is a **gear lock that opens the main door**. There is no water to steer. The heroes' own lines speak of gears.

At load with 675 off: door (object 1, at (-583.2, 7.5, 248.9)) shut, an invisible wall in front of it (z 246 to 249), all three gears in their start pose, all triggers live. At load with 675 on: door open, no wall, no triggers.

Movie 50 plays on the first tick in box x -614.2 to -553.4, z 298.4 to 313.6, once ever, after the hero is no longer busy. It is started only while 675 was off at load. Two more boxes give lines and nothing else: one at the crumbling wall (x -561.5 to -554.5, z 253.8 to 260.8) once per load, one when that wall is broken, once per load.

Behind the door lies a box (x -596.9 to -570.8, z 236.8 to 243.8) that would set 675 and slam the door shut behind the hero while 675 is off. Nobody can stand there in normal play.

| Lever | Place |
| --- | --- |
| 7 | (-619.0, -3.4, 278.7) |
| 6 | (-552.1, -3.5, 284.4) |
| 5 | (-565.5, -3.4, 319.7) |
| Main switch (trigger 4) | (-583.0, -3.4, 273.4) |

#### E4.2 The rules

Three gears. Gear 1 is at a or b, gear 2 at a or b, gear 3 at rest, c or d. Start: a, a, rest. Each lever is pushed or pulled; Square turns it over. Levers 5, 6 and 7 accept a **held** Square, so holding it turns the lever over again when the scene ends. The main switch needs a new press.

| Lever | Move | When | Result |
| --- | --- | --- | --- |
| 5 | Pull | Gear 3 at c | Blocked: gear jerks and springs back (88 ticks), lever returns (48) |
| 5 | Pull | Otherwise | Gear 1 to b (60) |
| 5 | Push | Always | Gear 1 to a (60) |
| 6 | Pull | Gear 3 at rest | Blocked (80), lever returns (48) |
| 6 | Pull | Otherwise | Gear 2 to b (60) |
| 6 | Push | Always | Gear 2 to a (60) |
| 7 | Pull | Gear 3 at rest, gear 1 at b | Blocked (64), lever returns (48) |
| 7 | Pull | Gear 3 at rest, gear 1 at a | Gear 3 to c (80) |
| 7 | Pull | Gear 3 at d | Only the lever moves; it stays pulled. The gear keeps its place d but its picture vanishes until the switch is thrown; pushing lever 7 back does not bring it back. A fault of the original: draw it at d |
| 7 | Push | Gear 3 at c, gear 2 at b | Gear 3 to d (60) |
| 7 | Push | Gear 3 at c, gear 2 at a | Gear 3 to rest (80) |
| 7 | Push | Gear 3 at rest or d | Only the lever moves |

The main switch is right exactly when gear 1 is at b, gear 2 at b and gear 3 at d.

#### E4.3 The solution

A full search of the rules gives:

- **Shortest: 7, 6, 7, 5, main switch.** It is the only one of that length. Gears after each move: (a, a, c), (a, b, c), (a, b, d), (b, b, d).
- Six solutions are one move longer. A player who starts with lever 5 can go on with 7 (blocked), so he must turn 5 back first: 5, 5, then the four moves; the search counts this as six lever moves.
- Twelve states can be reached. **None is a dead end**; every one can be solved without a failed try of the switch.
- d is left only by a failed try of the switch.
- With gear 3 at c lever 7 is always pulled already, so a pull at c cannot happen.

#### E4.4 The main switch

The first touch of the switch in each load gives a line; the player closes it and then presses Square anew.

Right: flag 675 is set about 41 ticks after the walk to the switch; the door rises 19.6 in 296 ticks under shot 4, which is waited for (297); then the wall goes, normal camera, hero free. The triggers of the room are dead from then on.

Wrong: the gears turn and jam. The clip is about 150 ticks, or 300 when gear 2 is at b and gear 3 at d but gear 1 at a. At its end the normal camera returns and **the hero is free at once**. Then, behind his back: the switch returns (36 ticks waited), a line comes the first time per load, the gears turn back, and each pulled lever returns in the order 5, 6, 7, one after the other, 48 ticks each. For the rules all gears are at the start as soon as the line is closed. Nothing worse happens and there is no limit on tries.

Nothing of an unsolved lock is saved. When 1130 is read again, it starts anew. The Potion of Revival chest stands at (-556.5, -3.6, 290.2), a wild petpet at (-553.8, -3.3, 286.4). There are no enemies.

### E5. Packs 1080 and 685

#### E5.1 Pack 1080, Ruined Caves

Flag 39 on at every load. There is no puzzle and no gate. The way to the Oubliette runs from the hall in the north-west to the south exit (goal 420); the way to 1079 leaves in the west (goal 428).

- Trigger 2, a flat cylinder at (-478.4, -0.9, -18.5), radius 9.95, height 0.6: first tick, body only, again at every entry. After 15 ticks the script asks for a shot into the hole, a startled clip of the hero, a shake of 0.3 s and the normal camera, all without a wait between them. So the shot and the clip last about one tick and only the short shake is seen; he is not held for any time that can be felt. This looks like an unfinished scene (High for the order, Medium for what is seen).
- 40 characters. Characters 0 to 6 are held back; each waits for its egg, web or breakable thing (SPEC-0048, Script groups, and SPEC-0028 for the breakables) and must not be seen or hit before. The others live from the load: Spyders and Poison Spyders all over, Giant Spyders, Restless Spirits 32 (-538.8, -43.3; patrol), 38 (-435.3, -56.3) and 39 (-657.4, 165.3), Skull Spirits 23 and 33 to 37. Four Skull Spirits (34 to 37) start in the same place, (-520.0, 13.4, 149.5), and wake together: at 14 from a standing hero, 30 from a walking one, 35 from a running one (SPEC-0065, the wake rule). The first save point is 58 away, so he is safe there.
- Lava Motes (-276.1, -4.1, 124.6), (-351.9, -15.6, 78.8), (-491.8, -19.8, 52.8), a Water Mote (-244.4, 5.4, -126.7). The Draik fight uses both kinds, but the vault gives its own.

#### E5.2 Pack 685: corridor and sunken channel

The script only names the two halves for the map. The pack has two parts that do not touch: the corridor from 1080 to 1078 (z -87 to -390) and the channel under the Oubliette (z -517 to -737).

**The corridor** has two gaps, z -218.9 to -211.8 and z -306.6 to -286.4, over a pit whose floor (y -33.4) is deadly: game over, no return to the edge. The first gap can be leapt. The second cannot (20 wide, far edge 3.75 higher). Ways over it:

- **Rope targets** hang over the corridor: 0 at (-374.7, 21.3, -321.0), beyond the second gap, for the way in, and 1 at (-374.7, 17.6, -273.4), before it, for the way back. Free line, pull and landing were computed (Medium-High; not played):
  - *Way in, target 0:* from every place of the path between the gaps (z -219 to -286, y -9 to -14). The pull takes up to about 106 ticks and touches nothing. Let go, he falls about 21 without harm onto the path beyond the gap, at about (-375, -7.4, -320). From before the first gap target 0 is out of range.
  - *Way back, target 1:* from the path beyond the second gap (z -306 to -368). He lands at about (-375, -13.9, -275). On the platform at the far end keep to the middle: the rails and posts beside the path catch the hero.
  - *Target 1 also from before the first gap* (z about -210 to -170, in the middle): it carries him over the first gap too.
- The slabs along both side rails, with one short leap (goal 420), Medium.

Skeleton Archers 0 (-412.4, 11.7, -359.7), 1 (-375.7, 11.7, -363.0) and 2 (-342.7, 11.7, -359.8) stand at the far end. They notice a standing hero from up to 84 away, a walking one from 180, a running one from 210 (part G, G4), so they can shoot at a hero who is still before the gaps. Archer 0 drops a Wild Wartroot.

**The channel** holds five Restless Spirits: 3 (-335.2, -684.8), 4 (-420.1, -720.5), 5 (-349.1, -706.3), 6 (-418.0, -660.4), 7 (-337.9, -633.5), all near y -12.2. **Only spirit 5 drops the Crypt Keys (item 18)**, always the same one, not the last one killed. Shadow Motes lie at (-331.2, -13.7, -661.1) and (-420.5, -13.7, -635.5).

685 stays in memory while the hero is anywhere in 1078.

### E6. Pack 1078, the Oubliette

#### E6.1 Start and each tick

At load: flag 309 on. With 310 off, the gate (object 1) hangs open. With 310 on, it is shut, **also when 312 is on**. All plate doors are shut except those whose lever flag is on. The three crates stand at their start.

Each tick: if 312 is off and the party holds the keys, 311 and 312 come on. If 670 is on, 40 comes on.

#### E6.2 The falling gate

| Trigger | Place | Test |
| --- | --- | --- |
| 1, the trap | x -389.6 to -363.2, y 8.0 to 22.5, z -397.3 to -387.9 | Each tick, body, 310 off |
| 0, the gate prompt | x -382.2 to -370.5, y 7.4 to 21.7, z -378.0 to -373.8 | 310 on, gate shut |

Trap, tick by tick: 0 flag 310, shot 4; 60 the gate falls 11.0 in 28; 78 the picture shakes for 0.5 s and dust rises at the gate; 138 normal camera, hero free. He is held from the first camera tick on, and the gate falls behind him.

Prompt, new press of Square:

- 312 off (no keys yet): 311 on and a line. Nothing opens.
- 312 on: shot 4; 60 the gate rises (52); 113 wait 60; about 173 normal camera, free. No key is used up. The keys stay for pack 1079.

After a load the gate is shut again, and with 312 on it opens again without the keys. The trap never comes twice.

#### E6.3 Plates, levers and doors

| Record | Plate | Plate centre | Lever | Lever place | Lever flag |
| --- | --- | --- | --- | --- | --- |
| 0 | 7 | (-539.7, -420.7) | 29 | (-598.6, 2.3, -398.7) | 669 |
| 1 | 8 | (-554.3, -420.7) | 27 | (-560.3, 2.3, -728.8) | 672 |
| 2 | 5 | (-275.2, -651.6) | 28 | (-491.0, 2.3, -728.9) | 673 |
| 3 | 6 | (-527.2, -420.7) | 30 | (-181.9, 5.3, -439.2) | 671 |
| 4 | 3 | (-415.5, -665.7) | None | - | 674, never set |
| 5 | 4 | (-374.5, -665.7) | 26 | (-331.9, -12.3, -661.1) | 670 |

Plates are 7 by 7 and lie on the upper floor. Rules:

1. A plate answers on the first tick of contact, while its flag is off. A shot or a blow does not count. **A crate does.**
2. The plate goes down (8 ticks) and its first door starts to open (72) **in the same tick**; nothing waits for the plate. If the plate is still coming up from the last use, all of this waits for the end of that clip. Until the first closing of the load has been shown, each door is shown by a shot of 90 ticks (record 5 has two shots; its second door starts only after the first 90, and so does the second door of record 2, which has no shot of its own). A free hero is held during the shots. **A hero who is pushing the crate is not**: unlike in the crypt 1247 (part C, C5.3), this script does not put him to his idle stand, so he can push on, blind, while the picture shows the door. Then the normal camera.
3. The doors stay open as long as something rests on the plate. When it leaves, the doors shut (80, some 60), the plate comes up. If the shots were just shown, the closing is shown too, once.
4. A lever sets its flag at the press; the hero walks to it and pulls; after 56 ticks its doors open for good. No shot. The plate of that record is dead from then on.
5. A plate left while its doors still open: the closing begins only after the opening is done.
6. The parked second hero cannot hold a plate; he is not in the world.

#### E6.4 The crate

Crate 0 starts at (-526.83, 0.93, -433.20); a push moves it 1.026 (SPEC-0048, Movable blocks). Push it west 10 times, then north 10 times, onto plate 7. The least is 8 west and 8 north. North first runs over plate 6 and shows the wrong doors, without harm. The crate rests on plate 7 and holds record 0 open: that is the way to the hall flank above the ramp, and so to the channel.

Crates 1 (-276.49, 0.93, -644.14) and 2 (-397.27, 1.03, -668.08) serve records 2, 4 and 5 and are not needed. Crates are not saved: after a load, or after the hero comes back from beyond 685, crate 0 stands at the start again and must be pushed again unless lever 29 was pulled.

#### E6.5 The way

Crate on plate 7; through the west gates to the hall flank; fall about 12 to the ramp (no damage); down to the channel; **lever 26** (670); spirit 5; up the ramp and through the door that lever 26 opened (goals 421, 425, 426). Without lever 26 there is no way back up: the ramp ends at a shut door. Lever 26 stands in the channel itself, so the hero is never without it. Lever 29 (669) lies behind the first door and makes the crate needless for later visits.

31 characters: Dumb Skeletons 0 to 14 and 23 to 30, Skeleton Archers 15 to 22. None is tied to a door or a flag. Fifteen chests stand in the cells. A Supernova Mote lies at (-342.0, 0.9, -752.5).

#### E6.6 The narrow save trap with the Crypt Keys

The keys lie where spirit 5 died until the hero picks them up, or until they are given to the party about 11.2 s after the kill (from 4.5 s on they are drawn in within 25 units). A save in that time holds a dead spirit and no keys. After a load of it 312 can never come on, the gate stays shut, and the save is lost.

The save point (-377.0, 1.7, -434.0) can be reached in time only if the spirit is lured to the foot of the stair and killed there: about 182 units, 9.4 s at a run. **The spirit does follow that far** (Medium-High, from its movement area and the chase rules; not played): the area it may fly over covers the whole channel, x -449 to -309, z -745 to -606, and so the foot of the stair (z -621). As long as the hero stands over that area the spirit has a way to him and never gives up; the change of the current pack does not stop it, because the characters of both packs in memory go on. On the stair above z -606 the hero is off its area: it has no way to him there and gives up after 3 s once it is 15 or more away. So the trap is real, though a player must fight at just this place and run and save at once. The other save point cannot be reached, and no shot from the upper floor hits the channel. **Rule for a rewrite:** at a load with spirit 5 dead, 312 off and the keys not held, give the keys. This also heals old saves. A rewrite that can save anywhere must have it. See SPEC-0069, part K, K6.1.

### E7. Packs 1079 and 1081

#### E7.1 Pack 1079, two gates

No enemies. Two gate boxes, x -620.6 to -606.5: one at z 80.6 to 87.6, one at z 126.2 to 133.2. The save point stands between them. Each gate is worked from both sides, any number of times.

A new press of Square in the box:

| Tick | With the keys | Without |
| --- | --- | --- |
| 0 | If the gate is still falling, wait for its end. Then it rises 14.4 in **260 ticks** | A line, 311 on |
| 90 | The gate's wall goes: the hero may pass under it | |
| 260 | Gate up; the script waits until the hero has left the box | |
| Left + 90 | If he stands in the box again, the script waits until he is out. Then at once: wall back, gate falls (60) | |
| + 30 | Shake 0.5 s, dust at the gate | |

There is no shot and no hold; the hero walks freely all the time. The keys are not used up. A hero who stays in the box keeps the gate up. The hero can pass both gates in one go; each has its own run of the table.

#### E7.2 Pack 1081: characters

| Kind | Places (x, z) |
| --- | --- |
| Spirit Sword | 0 (-613.6, 193.0), 1 (-552.9, 18.7), 2 (-710.5, 22.7), 3 (-607.6, -41.6), 4 (-670.3, -99.6), 6 (-718.8, 22.4), 8 (-610.2, 225.2), 9 (-615.0, 237.8), 11 (-614.7, -76.4) |
| Restless Spirit | 5 (-555.4, 22.4), 7 (-612.8, 193.6), 10 (-676.1, -99.3) |
| Death Knight | 12 (-511.1, -38.2, -53.6), 13 (-492.0, -37.6, -72.8), 14 (-471.9, -38.2, -52.7) |

**Spirits 5, 7 and 10 and Swords 8, 9 and 11 never come out**: their wake distance is 0 and they have no alarm group (part G, G5.1). The hero meets Swords 0 to 4 and 6 and the three knights.

One Death Knight drops a Potion of Revival. A Light Mote lies at (-550.9, -45.0, 249.3).

#### E7.3 The closed room

At load with 41 off: the entry gate (object 6) is up, the far gate (object 8) is down and its **far wall (object 7) stands already**, the near wall (object 4) is off, the sword hangs in its stone (breakable 0), and that stone ignores every blow. With 41 on: both gates open, no walls, no sword, no trigger.

Trigger 2: box x -498.6 to -483.1, y -46.8 to -26.3, z -13.3 to -6.3; first tick, body only, 41 off.

| Tick | Event |
| --- | --- |
| 0 | Hero put at record 2, inside the room; the entry gate falls (44); shot 5 (76, not waited for) |
| 30 | Shake 0.5 s; 2 ticks later dust |
| about 92 | Shot 4: the knights; waited for (157) |
| about 249 | A further wait of 120 on its last picture |
| about 369 | Fade out 31 |
| about 400 | Normal camera (distance 5): **hero free**; the near wall stands from here; fade in 30 |
| from then on | Each tick: every knight still in play who is not hostile is alerted |

The knights are alerted by the script, so distance and hiding do not matter. They can already wake by themselves before; the hero is held and cannot be hit until the normal camera.

The fight ends when none of the three is **in play**. A beaten knight still counts while his body lies there; the end comes when the last body is gone. There is no time limit, no wave and no way out: walls on both sides. If the current hero falls, the ordinary rule applies (partner alive: change of hero; else game over). A game over brings back the last save, before the room, with the room as at the start.

If the three are already dead in the kill memory and 41 is off, the scene runs straight through to its end. This needs a load between the last kill and 41, which the walls prevent.

The end scene:

| Step | Length |
| --- | --- |
| Fade out, **hero still free**; then he is put at record 3; fade in; shot 8 holds him from here | 31 |
| Shake 2 s, the stone breaks, the sword falls | 72 |
| Wait | 120 |
| Walk to record 4, takes the sword | walk + 37 |
| Shot 9; **item 103, Sword of the Ancients**, given and 313; equipped; the hero shows it | 148 for Tor, 236 for Roberta |
| Wait | 60 |
| Shot 7; the far gate rises, waited; the near gate opens too | 260 |
| Both walls off; fade out | 31 |
| Normal camera, free; fade in, waited | 30 |
| **Flag 41**, last | - |

The scene does not ask who is current; both heroes can play it. The item is given before 41, but no save is in reach between them. A rewrite that saves anywhere must set both together, or the sword is given twice.

#### E7.4 The way to the vault

Trigger 0: box x -498.7 to -482.7, y -46.0 to -36.0, z -195.1 to -179.1, first tick, once per load. Fade out of 1 s, flags 314 and 315, load of 1096. It does not test 41; the far wall does that work. A rewrite that drops the wall lets the hero skip the sword.

### E8. Pack 1096, the Treasure Vault and its tower

#### E8.1 Arrival

The screen is black at once. Flags 315 and 44 on. Then:

- **45 off:** movie 51 (every time, not only once), hero to record 10, normal camera 5 **behind him** (half a turn), the east block and the doorway block solid, rope target 1 off, all tower doors shut, the Draik put into play, a fade in of 2 s asked for. All this is one tick, and the movie comes after it: the end of the movie wipes the fade, so **the 2 s fade in is never seen; the arena is clear at once** with both of them standing there (SPEC-0026, Playback and handoff). The Draik begins on the first tick after the movie (SPEC-0029, 6.12). The two Mote dispensers start: Water Motes at one of six places, drawn at random and never the same twice running; Lava Motes always at (341.0, -1610.1, -589.5). A new one comes only after the last was picked up, and then at once when none is held, or 30 s after the pickup. One that lies there is not replaced (SPEC-0029, 6.12, Dispensers).
- **45 on:** no movie, no Draik, no dispensers. The black screen is cleared by the fade in of the load itself. Of the pack's doors only the tower door (object 1) stands open at the arrival, and rope target 1 is on. This case comes only with a save made later, or when a rewrite adds a save here.

The water around the floor and the lava are deadly ground: game over.

#### E8.2 The Undead Draik through the level script

The fight itself is SPEC-0029, section 6: 200 health, 5 per blow that counts, breath thrown back with a shield and a matching Mote. The level script and the boss talk through one number, the level state. **During the fight nothing visible hangs on it:** the script answers the requests 0, 3, 6 and 9 with the next two numbers in the same tick, without a shot, clip or wait, and in play the boss posts only 0 and, at the end, 12 (SPEC-0029, 6.12). There is no shot in the fight; the normal camera (5 behind him, E8.1) stays from the arrival on. Only request 12 starts a scene. A rewrite needs just that one call.

When the last part is broken the boss posts state 12. The script then:

| Tick | Event |
| --- | --- |
| 0 | State 13; still shot 5; shake 3 s; **the Draik and the east block are taken away** |
| 60 | Sound; four pieces of the wall fall (objects 2 to 5) |
| 300 | Flags 45 and 316; normal camera; state 14 |

**The hero is held from the first camera tick to tick 300** and cannot be hit. The way into the south-east corridor is open from tick 0. The block in the west doorway stays; that doorway never opens in this visit.

If the current hero falls in the fight and the partner is alive, he takes over and the Draik goes on. If both fall, game over, last save, whole fight again with movie 51.

#### E8.3 The rod

Item 117 lies at (634.3, -1603.9, -605.6). It can be seen early but is reached only through the opened block. On the pickup: state 15; when no talk is open: wait 41, **hero still free**; shot 4 (he is held from here); the tower door (object 1, at (386.1, -1562.5, -588.9)) opens in 225 ticks; 240 after its start shot 6 (147) and 60 more; shot 7 (147) and 60 more; then state 16, flag 317, normal camera (5 behind him), **rope target 1 on**, hero free. About 700 ticks in all, of which he is held for about 655. The script needs 45 and state 15 without 16, so it runs once.

#### E8.4 The tower

Everything in the tower goes back to the start at every load of the pack. Only 317, 318 and 319 are kept.

| Order | Player does | Test | Effect |
| --- | --- | --- | --- |
| 1 | Rope to target 1 (404.6, -1542.6, -583.9), from the arena floor to the tower foot | 317 | - |
| 2 | Walks through the upright sheet at (445, -1559.4, -607.1) | None | 318 |
| 3 | Lever 13 (458.7, -1556.8, -615.2) | Once | Shaft gate shuts (72), lift A comes down (356), gate opens (72); first lift word set |
| 4 | Lift trigger 0 (393.4, -1556.8, -578.0) | First lift word | Lift A up 80.1 in about 288 |
| 5 | Lever 14 (377.2, -1433.6, -654.9) | Once | Gate opens (72) |
| 6 | Lift trigger 1 (392.0, -1431.8, -577.2) | None | Lift B up 33.6 in about 179 |
| 7 | Leaves the lift through box x 309 to 365, y -1401 to -1378, z -603 to -564 | None | Second lift word set |
| 8 | Back on lift B: trigger 2 (392.0, -1399.2, -577.2) | Second lift word | Lift B up 46.3 more in about 213 |
| 9 | Rope to target 0 (449.9, -1324.5, -624.4) in the round room | - | - |
| 10 | Lever 15 (374.9, -1310.2, -654.9) | Once | Gate opens (72) |
| 11 | Lift trigger 4 (391.2, -1308.7, -577.6) | None | Lift C up 76.4 in about 356 |
| 12 | Trigger 5, near (338.6, -1236.5, -585.0) | Once | A gate falls behind him |
| 13 | Trigger 6: x 310.7 to 337.8, y -1216.4 to -1189.0, z -599.4 to -572.3, first tick | None | Arrival value 130, loads 1173 |

**The tower also has four ladders, all needed** (x, z; y from and to): (451.3, -621.6), -1476.8 to -1461.6, and (394.1, -648.3), -1463.1 to -1433.0, both between orders 4 and 5; (394.1, -648.3), -1339.7 to -1309.6, between orders 9 and 10; (315.9, -586.2), -1232.5 to -1202.4, between orders 12 and 13, up into the exit box (High for the ladders; the way in full is goal 439 of SPEC-0058).

Lift triggers are upright cylinders, radius 4.94, height 10.45, first tick; levers have radius 3.12. A lift trigger waits until the hero is not busy, sets the normal camera at a distance of 3 in front of him, looking at his face, holds him, starts the lift after 18 ticks, and frees him **when the lift has arrived**. He is carried as on any moving platform. Lever 13 counts from the press, before lift A is down; the shaft gate keeps him out until then.

Lift rules:

1. Each ride happens once per load. **No lift comes back down.** The trigger of a ride stays on the floor where the ride began, and no way leads back to that floor, so in play it is never touched twice. (If it were, the hero would be held for 18 ticks and nothing would move.)
2. Trigger 2 does nothing before box 7 was crossed. Without that test the lift would go on without the hero's having seen the third floor.
3. No floor above has an edge from which he can fall back to a floor whose lift has left (computed for all levels). So the lifts cannot trap him, except in one rare case: the trigger fires, then waits while he is busy (struck, or in a leap); if he has left the lift when that wait ends, it leaves without him. There is no save point, so a reload means the Draik again. Medium-Low. Rule for a rewrite: start a lift only while the hero stands on it.

Tower characters: Slorgs 1 (433.4, -1553.7, -595.2), 3 (429.0, -1553.7, -603.2), 4 (419.9, -1553.7, -592.9), 9 (426.9, -1348.1, -596.2); Sludgies 2, 5, 6, 7. Sludgies 12 to 16 are held back: **each jumps out when a breakable thing is broken**, one Sludgy for each of the five things at (413.5, -1461.8, -656.2), (417.4, -1461.8, -647.7), (448.1, -1352.8, -604.8), (378.2, -1309.6, -632.6) and (386.1, -1309.7, -633.0) (SPEC-0029, Behavior 31); Giant Slorgs 8 (350.0, -1398.0, -582.4), 10 (445.6, -1336.8, -635.0), 11 (405.0, -1336.8, -649.1). None has to die.

The chest at (324.8, -1399.1, -587.7) shares its "opened" mark with a chest of pack 1122: opening one empties the other. It can be reached only between the two rides of lift B. No Neopoints lie loose in the tower: 1000 and 2500 come out of two of the things to break (E8.5).

Flag 319 is not set here; pack 1173 sets it on arrival.

#### E8.5 Things to break and loose goods in these packs

Things to break stand whole again at every load of their pack and give their content again (SPEC-0048; the drop groups are in SPEC-0021, Money roll). Chests are not counted here; their contents are in part G, G8.

| Pack | Things to break | Content |
| --- | --- | --- |
| 1129 | 21: 17 on the hall floors, 4 in the west rooms | Drop group 5: half the time 1 to 5 Neopoints, else nothing |
| 1080 | 13 in the west half | See below |
| 1078 | 33: 29 in the halls and cells, 4 by lever 30 near (-185, 4, -418) | Drop group 5 |
| 1081 | 30: 12 in the side chambers, 18 in and round the closed room | The 12: drop group 5. The 18: nothing |
| 1096, floor | 6 round the Draik's arena, 5 in the east room | See below |
| 1096, tower | 16 | Five bring a Sludgy (E8.4); two give 1000 and 2500; the other nine drop group 5 |

Named contents (x, z):

- **1080:** Potion of Power (-520, 165) and (-544, 151); Potion of Revival (-657, 48); Fire Mote (-439, -66); 100 Neopoints (-547, 146), (-410, -10) and (-441, -52); 300 (-378, -24); 50 (-429, -11); drop group 0 (-447, -66). The one at (-413, -26) brings one of the held-back characters. Those at (-657, 165) and (-396, -26) are empty.
- **1096, arena:** drop group 4 at (389, -447), (457, -418) and (387, -415); a Chokato at (383, -474), (408, -474) and (417, -451).
- **1096, east room:** a Chokato at (614, -565); a Purple Juppie at (628, -588), (616, -626) and (603, -631); drop group 3 at (611, -586).
- **1096, tower:** 1000 Neopoints at the tower foot, (440.4, -1556.5, -600.3); 2500 on the floor above the second ride of lift B, (443.6, -1352.8, -610.3).

Loose goods lie there from the load (places in part G, G8): 28 coins of 1 Neopoint on the west hall floor of 1129, x -1041 to -738, so they can be fetched only at low water; and eight potions round the arena of 1096 (one Fyora's, one Kauvara's, two each of Revival, Meerca Speed and Starlight), which can be picked up during the Draik's fight.

Confidence: High for places and contents. All eight potions lie on ground that the hero can walk to from the entry of 1096 (computed from ground and walls, not played: Medium-High).

### E9. After a load of a save

| Save | State after the load |
| --- | --- |
| 1129, 38 off | Water high and falling; the floors are deadly for about 101 ticks |
| 1129, 38 on | Water low for good, floating platforms low |
| 1080, 675 on | The gear room door is open for good |
| 1078, 310 on, 312 off | Gate shut; crate at its start; done levers stay done |
| 1078, 312 on | Gate shut again; Square opens it without the keys |
| 1079 | Both gates shut, keys held |
| 1081, 41 on | Room open; sword stone gone; the vault trigger is live again |
| 1081, after leaving a lost Draik fight | 314, 315 on (or off, if the save is older); the vault starts from the movie |

A save made in 1081 is the last one before the Draik; the next save point comes after the tower.

### E10. What a rewrite most likely gets wrong here

1. **The sewer hall floor is harmless, or always deadly.** The water rises and falls; it kills only while more than 2.3 above the feet (E3.2).
2. **A platform goes up and down where the water should.** The moving object is the water level; the two floating platforms follow it.
3. **The hero cannot cross between the halls.** The four rope targets are missing, or need a flag, or a wall test meant for walking stops the hero on the rope. They are on from the start, and the crossing takes two shots (E3.3).
4. **The gear puzzle cannot be solved, or every order works.** The blocked moves are missing, or gear 3's second push does not look at gear 2 (E4.2).
5. **A failed switch leaves the gears as they are.** It must reset all.
6. **A lever turns twice.** Held Square counts for levers 5, 6 and 7 in 1130; in all other places of this part a new press is needed.
7. **The Oubliette gate is open after a load.** With 310 on it is always shut.
8. **The crate does nothing on the plate.** The plate asks for contact, not for a hero.
9. **A plate door shuts while the crate still rests there.** The crate must give contact on every tick.
10. **The wrong spirit drops the keys**, or the last one. It is always spirit 5.
11. **The keys are used up at the gate.** Then pack 1079 cannot be passed.
12. **The save trap of E6.6.**
13. **The 1079 gate is timed at 1 s.** It takes 260 ticks; the hero may pass after 90.
14. **The closed room ends too early or never.** The end needs all three knights out of play, not at zero health, and each must be alerted by the script again and again.
15. **The hero walks round the closed room to the save point.** The far wall must stand from the load.
16. **The hero runs about and is hit during the Draik's last scene or the shots of the rod scene.** He is held.
17. **The screen stays black on a later visit to the vault.** The script blackens it; with 45 on the load's own fade in must clear it.
18. **Movie 51 is skipped the second time.** It plays on every arrival with 45 off.
19. **A lift comes down again, or runs again, with the hero elsewhere.** Each ride happens once.
20. **Lift B goes past the third floor at once.** Trigger 2 needs box 7 first.
21. **The first rope target hangs there before the rod is taken**, or not at all after it.
22. **Five Sludgies of the tower are missing, or stand there from the start.** Each comes out of one of five things to break (E8.4).

### E11. Test list

| # | Setup | Action | Result |
| --- | --- | --- | --- |
| 1 | 1129, 38 off, hero on the west hall floor | Stand still from low water | Alive until about tick 256 of the rise, then game over |
| 2 | Same, on a floating platform | Stand through two cycles | Alive; rises about 3.7 |
| 3 | 1129, fresh load at a save point | Read the water height | -5.27, falling |
| 4 | 1129, 38 on | Stand on the floor for 1200 ticks | Alive |
| 5 | 1129, Rope Gun, hall floor at (-700, -9.7, 485), low water | Rope to target 2, let go; from the middle of the sill rope to target 0, let go | On the west sill, y 4.4; then by the east save point, y about 5.9 |
| 5a | 1129, 38 on, west hall floor at z 514 | Walk east under the sill | Stopped before x -653.1; alive |
| 5b | 685, Rope Gun, on the path at (-375, -13.8, -280) | Rope to target 0, let go | On the path beyond the gap, about (-375, -7.4, -320), unhurt |
| 6 | 1129, 36 off | Try to reach lever 22 | Not possible; after lever 21 it is |
| 7 | 1129, 306 off, arrive from the town | Walk west room | Closed by gate and block; only the ladder leads out |
| 8 | 1130, fresh | 7, 6, 7, 5, switch | 675 on, door opens |
| 9 | 1130, fresh | 6 first | Blocked, lever springs back, gears a, a, rest |
| 10 | 1130, fresh | 5, then 7 | 7 blocked |
| 11 | 1130, fresh | 7, 6, 7, switch | Fails after about 300 ticks; all back to the start |
| 12 | 1130, after 7, 6 | Leave until 1130 is dropped, come back | Gears at the start |
| 13 | 1130, 675 on, load | Look at the door | Open; no movie, no prompts |
| 14 | 1078, 310 off | Walk through the gate | Gate falls behind him; free after about 138 ticks |
| 15 | 1078, 310 on, no keys | Square at the gate | Line, 311 on, shut |
| 16 | 1078 | Crate 0: 10 west, 10 north | Record 0 opens and stays open |
| 17 | Same | Save, load | Doors shut, crate at the start |
| 18 | 1078 | Step on plate 6 and off | Doors open, then shut |
| 19 | 685 | Kill spirits 3, 4, 6, 7 | No keys |
| 20 | 685 | Kill spirit 5, wait 12 s far away | Keys held; 311 and 312 on as soon as 1078 is the current world again |
| 21 | 685, spirit 5 dead, keys on the floor | Save at (-377.0, 1.7, -434.0), load | Original: stuck. With the rule of E6.6: keys held, 312 on |
| 22 | 1078, 312 on, load | Square at the gate | Opens |
| 23 | 1079, keys | Square, walk on at once | Stopped by the wall until tick 90, then through |
| 24 | 1079 | Stay in the box for 600 ticks | Gate stays up; falls 90 ticks after leaving, or later if he is back in the box by then |
| 25 | 1081, 41 off | Enter the room | Free after about 400 ticks; all three knights hostile |
| 26 | Same | Beat two knights, wait | Nothing opens |
| 27 | Same | Beat the third | End scene when his body is gone; item 103, 313, then 41 |
| 28 | Same, as Roberta | - | Same, sword clip 236 ticks instead of 148 |
| 29 | 1081, 41 on, load | Enter the room | No scene |
| 30 | 1096, 45 off | Arrive twice (game over between) | Movie 51 both times |
| 31 | 1096, Draik's last part broken | Push the stick for 300 ticks | Hero does not move; then free, 45 and 316 on |
| 32 | 1096, rod taken | Push the stick all the time | He walks for about 41 ticks, then stands; about 700 ticks after the pickup he is free, 317 on, target 1 can be chosen |
| 33 | 1096, before the rod | Aim at target 1 | Cannot be chosen |
| 34 | 1096, tower | Enter the shaft of lift A before lever 13 | Nothing |
| 35 | Same, after ride A | Step off and on again at the upper floor | Nothing; the hero is not held |
| 35a | 1096, tower | Break the thing at (413.5, -1461.8, -656.2) | One Sludgy appears there |
| 36 | Same, third floor reached | Step on lift B again without crossing box 7 | No ride |
| 37 | 1096, top | Enter trigger 6 | 1173 loads, 319 on there |

### E12. Open points

- The rope ways of 1129 and 685 are computed, not played; the exact height of the hand on the rope was varied by 2 units without a change in the two ways in. Open is only the landing on the way back in 1129. Default: he lands on the sill.
- The side slabs over the second gap of 685: whether a hero can stand on such thin plates. Default: keep them solid and let him stand; the rope does not need them.
- The lift that leaves without the hero. Default: a lift starts only while the hero stands on it.

## Part F: the King's chambers, dark Faerieland and Fyora's Tower (steps 3.61 to 3.72)

### F0. Scope and how to read this

This part covers the end of Act 3: the way up through Meridell Castle (1173, 1152, 1098, 1121), the King's chambers with the three waves and the Faerie Sisters (1122), the second walk through Faerieland (1300, 1327, 1299, 1335, 1344) and the trap of the Queen's chambers (1428), up to the load of Altador (1411).

Told elsewhere and not repeated here:

| What | Where |
| --- | --- |
| Order of one pass, start order of a level, waits, first tick of a contact, script calls on the dead | SPEC-0069 part I |
| Life of an ordinary enemy: hidden kinds, notice test, budget, death | SPEC-0069 part H, sections H1 and H3 to H6 |
| The Faerie Sisters as fighters, and their room in detail | SPEC-0011 |
| Queen Fyora and the Darkest Faerie as fighters, and the round hall in detail | SPEC-0054, section A9 and "Queen Fyora chamber" |
| The step table; way points and goals | SPEC-0068; SPEC-0058 goals 441 to 450 and 500 to 514 |
| The loop of the stairs as a rule of the engine | SPEC-0028 "Pack 1299 looping-door puzzle" |
| Item, chest and text lists | SPEC-0021, SPEC-0022, SPEC-0048 |
| Sounds, places where the music swells, tint, books, placed effects, captions of doors, chests | part G: G10.2, G10.3, G11, G12, G16, G18, G8 |

Positions are (x, y, z), y up, in the pack named. One tick is 1/60 s. "Flag n" is a story flag and is saved. A "private word" belongs to a level script: it starts at its disc value at every load of the pack and is never saved. "Record n" is entry record n of a pack, "object n" placed object n, "set n" the character region pack + 1 + n. "First tick" means the first tick of a new contact. Facing: 0 looks along +z, 90 along +x. A waited clip or fade may end one tick earlier or later than the table says; that is not seen in play.

Unless marked, statements are High (from the game code and the disc; not played). Walk routes are computed from floors and walls and are Medium-High.

Rules that hold everywhere here:

1. **A scripted camera shot holds the hero** until the script returns to the normal camera, also when the script has placed him "with control" (SPEC-0027).
2. **A movie call only puts the movie into a queue.** The movie is shown at the end of that pass. When it ends, every fade is cleared. A script that waits for a fade at that moment goes on in the next pass.
3. **All minions here are hidden kinds**: not drawn and not to be hit until they notice the hero (SPEC-0069, part H, H3). One that wanders, patrols or keeps sentry first plays its vanishing animation each time it is taken up, 37 to 93 ticks by kind, and is seen and can be hit in that time. One whose start state is idle never notices at all (F9). Dark Knights, Evil Harris, the Sisters and the two faeries of the last hall are drawn from the start.
4. **Both heroes are free to swap** through the whole part. The only locks are the two death rules of F5.6 and F11.6.
5. **At a landing from a door or chute the camera looks the hero in the face.** Every landing of 1173, 1152, 1098, 1300, 1327, 1299 and 1335 that gives a camera distance uses angle 0. That is the side the hero faces: the eye stands at his feet point plus the distance times his facing, raised to 3.5 above his feet, nearer if a wall is in the way, and looks back at him. It does not swing round by itself (SPEC-0027, First-frame eye for the angle form). Only the two boss halls, 1122 and 1428, use angle pi, behind him. High.

### F1. The route as a checklist

| Step | Pack | What the player does | Needs | Sets | Movie |
| --- | --- | --- | --- | --- | --- |
| 3.61a | 1173, 1152 | Out of the food chute: up the stair, Square at the door. Through the ground floor; Square at the far door | - | 319, at the landing | none |
| 3.61b | 1098 | Save. Up to the upper floor and to the foot of the long stair | - | nothing | none |
| 3.61c | 1121 | Up the ramp | - | nothing | none |
| 3.62a | 1122 | East stair to the middle floor, through the north door of the guard room | 320 off | private word | none |
| 3.62b | 1122 | Defeats waves of 3, 3 and 2 | - | 320, west door opens | none |
| 3.63 | 1122 | West ramp to the top floor, east into the hall | 31, 320 | private words; both heroes healed | 52 |
| 3.64 | 1122 | One shot of Roberta at a sister, then all three | - | 321, 93, 322 | 53, 54 |
| 3.65 | 1300 | Through the gardens to the library door; Square | 222 on, 94 off | nothing | none |
| 3.66 | 1327 | Along the west wall to the inner door; Square | 93 on, 94 off | nothing | none |
| 3.67 | 1299 | Five crossings: lower, upper, lower, lower, upper line; then the door at the foot; Square | 248 | private state | none |
| 3.68 | 1335, 1344 | West through the palace, north through two double doors | 322 | nothing | none |
| 3.69 | 1428 | Save. Walks into the hall | 322 | 326; Fyora's Rod becomes the Sorcerer's Wand | 55 |
| 3.70 | 1428 | Roberta at the east side: ten hits on the target within 10 s | 326 | 327, then 328 | none |
| 3.71 | 1428 | West bay: first switch twice, third switch once | 328 | 329, then 330 | none |
| 3.72 | 1428 | East bay | 330 | 331, 332, 333 | 56, 91, 57, 58 |

**Save points on the way:** 1098 (-15.3, -127.3, -83.3); 1300 (15.4, 1514.5, 101.3); 1327 (-61.6, 8.8, -35.8); 1335 (-212.2, 18.5, -192.7) and (190.2, 19.1, 115.9); 1428 (-11.2, 8.3, -257.9). None in 1173, 1152, 1121, 1122, 1299 and 1344.

**No way back.** After movie 54 the heroes stand in the gardens and nothing leads out of Faerieland. Whatever was left undone in Meridell and Brightvale stays undone for this act.

### F2. What is in memory, and how the packs join

| From, to | Kind | What a rewrite must do |
| --- | --- | --- |
| 1173 to 1152 | door with Square, fresh load | value 110 posted for 1152 (F3.0) |
| 1152 to 1098 | door with Square, fresh load | value 90 posted for 1098 |
| 1098, 1121, 1122 | on foot; 1121 is a transition without a level script | the lower half of the ramp names 1098, the upper half (z at or below about -38) names 1122. So 1122 replaces 1098 half way up. Walking down past that line throws 1122 away |
| 1122 to 1300 | movie with a return world | no fade by the engine; the garden is seen at once |
| 1300, 1327, 1299, 1335 | doors with Square, fresh loads | values in F6 to F9 |
| 1335, 1344, 1428 | on foot; 1344 is a transition **with** a level script | change to 1344 at z about -75, to 1428 at z about -245, both on the flat floor at 7.4. From z about -199 in 1344 the cells name 1428, which then replaces 1335 |
| 1428 to 1411 | movies with a return world | F11.7 |

- 1300 names 1344 in many cells, but the garden's ground never meets it. Nothing can be entered there on foot.
- A movie played in a world on foot throws the neighbour away and loads it again. In 1122 this is 1121, in 1428 it is 1344. The current pack, its script words and its objects are untouched.
- 1122 and 1428 lie at the end of a walk. Their load runs in the background; it must be complete before the hero reaches the seam.
- **What a load of 1122 forgets:** the waves of a visit in which 320 was not reached, the entry of the Sisters' fight, every private word. What it keeps: 320.
- **What a load of 1428 forgets:** everything private. Its flags 326 to 330 would stay, but no save point can be reached while they are set (F12).

### F3. The way up: 1173, 1152, 1098, 1121 (3.61)

#### F3.0 Pack 1173, the food chute

The first place after the vault tower (part E). It is the sewer entrance of Act 1, now entered from the other end.

| Value | From | Hero stands at |
| --- | --- | --- |
| 130 | top of the tower, 1096 | record 1, (-26.9, floor -148.4, -17.1), facing +z; **flag 319 comes on** |
| 110, and 90 from 1152 | the door to 1152 | record 0, (103.0, floor -128.1, 49.1), facing -x |
| 120 | the sewers, 1171 | record 2, (29.1, floor -148.4, -0.2), facing +z |

The value is wiped after use. The normal camera starts 20 in front of him (F0, rule 5). No scene, no line, no movie, no save point, **no enemy**. Nothing has to be done here.

**Way out** (about 170 units): from the landing north-east over the low floor by (-12, 4), (6, 7) and (35, 37) to the foot of the stair at (39, 43), up the stair along z 43 to the upper floor at (92, -128.1, 43), then to the door with centre (104.0, -128.1, 42.2). Square; no flag is asked. It loads 1152 with value 110.

What else answers in Act 3:

- **Valrigard**, (-26.1, -147.3, 47.5), says lines 1, 2 and 3 in turn. He is a prisoner and not needed.
- **The lever** at (21.7, 0.1) shows its prompt, and Square gives line 0, as flag 167 is on.
- **The shaft** at (28.9, -12.1), radius 7.5: with 630 on, its grate stands open and Square leads down to the sewers with value 120. A detour; the way back is the same shaft.

#### F3.1 Pack 1152

The landing from the food chute is record 1, (96.4, -128.0, 33.5), facing -z (value 110). Every other value, also none, gives record 0, (77.8, -128.0, -43.2), facing +z. The normal camera stands 10 in front of him (F0, rule 5).

With flag 31 on a thread loads set 2: three Grunts (row 189, 50 health), wandering within a square of 50 round (71.0, -122.8, -20.7), (65.6, -123.5, 0.0) and (65.6, -123.5, 26.2). No townspeople.

Two doors, both with Square, both without a flag test: the far one, centre (78.7, -128.3, -50.1), to 1098 with value 90; the near one, centre (95.3, -128.3, 38.0), back to 1173 with value 90.

#### F3.2 Pack 1098 in Act 3

| What | In Act 3 |
| --- | --- |
| Landing from 1152 | value 90: record 1, (78.4, -123.4, -56.2), facing -z, camera 5 in front of him (F0, rule 5) |
| Characters | set 1 only: six Dark Knights (row 139, 150 health), wandering within 90: (17.2, -128.1, -93.6), (2.3, -128.1, 45.5), (-76.3, -128.3, -36.9), (-46.2, -107.9, -78.6), (39.9, -107.9, -54.7), (-61.5, -107.9, 8.9). No court, no guards, no King |
| Room boxes that load people in Act 1 | do nothing |
| Hero death | the ordinary rules. The special death of Act 2 in this pack is not set up |
| Music | the hostile half, from the start at every load |

Things that work:

- **The bed is a free heal.** Box round (105.7, -127.4, 105.4), Square: hero held, black fade 1.5 s, the **selected hero** to full health (magic unchanged), placed on record 12, 1.0 s, fade in 1.5 s, free. No flag, no limit.
- **Lever at (17.1, -128.1, -100.4)** (Square): the hero walks to it and plays his clip, the lever plays 56 ticks. It sets flag 15 and unlocks the south main door **for this load only**; the lock is a private word. Before that the door shows line 16. Unlocked, a Square at it ("Exit") loads the occupied town, 1023 (part D, D9), without an arrival value.
- **Lever at (-110.5, -107.7, 110.1)** on the upper floor: a shot of 56 ticks, two objects play (44 and 84 ticks), 60 ticks, normal camera. Not needed for the route.
- **Shut and solid in Act 3, at every load:** the double door of the throne room in the lower hall (x -9 to 9, z 52.5) and the two gates of the upper floor (x 23 to 34 and -34 to -23, z 54). No lever opens them now. The way to the stair passes none of them.
- The other two levers show line 18 or nothing.
- Doors to the courtyard 1056 and to the store room are open, also the door back to 1152 (value 90) and the two doors into the castle's inner rooms 1159 and 1156. The door that shows line 17 stays shut.
- **Eight readable books** (caption "Read Book") stand in the pack, eleven more in the castle library 1156: places in part G, G12.
- **Nobody can be talked to.** The talk routines of the court ask nothing about Act 3, but their speakers are never loaded.
- **A leftover of Act 1 can still play.** The box behind the south main door, x -9.1 to 7.9, z -105.6 to -67.5, does not ask for the act. If flag 205 is on and 206 is still off, the fourth tick in it gives shot 14, the hero on record 80, line 3, flag 206 and the normal camera, with no Old Knight there. A player who met him in Act 1 has 206 and sees nothing.

Nothing here is needed for the story. The way on is the stair at the upper floor, foot at about (-43.8, -107.9, 22.0), facing -z (SPEC-0058, goal 443).

**Save here.** This is the last save point before the Sisters.

#### F3.3 Pack 1121

One ramp, no script, no enemy, no door. It rises to y -68 at z about -91 and ends on the lowest floor of 1122.

### F4. Pack 1122: the place

Three flat floors above each other: low (y -68.1), middle (y -47.6), top (y -27.4).

| Way | Where | Closed by |
| --- | --- | --- |
| 1121 to the low floor | (-42, -68, -91) | nothing |
| Low to middle | stair at the east wall, x 45 to 50, from z -197 north to z -120 | nothing |
| Middle hall to guard room | north door, x -5 to 5, z -124 to -121 | objects 0, 1, 2 |
| Guard room to the west ramp | west door, x -48.5 to -37.6, z -193 | objects 4, 5 |
| West ramp to the top hall | x about -39, from z -193 north to z -121 | nothing |
| Top hall to the Sisters' room | doorway, x 1.6 to 13.6, z -125.2 to -121.9 | object 3 |

**The west ramp is the only way to the top, and the guard room is the only way to the west ramp.** With the west door shut a hero cannot reach the top floor at all; so the Sisters' fight cannot start before the waves are won (worked out over floors and walls, Medium-High).

Route in: from (-42, -92) south along x -39.5 to z -196, east along z -197 to x 45, up the east stair along x 50 to z -120, west along z -117 to x 1, south through the north door. About 340 units.
Route on: from (0.7, -162.7) west and south over (-13, -173), (-13, -185), (-30, -192) to (-37, -197), through the west door at (-40, -193), up the ramp along x -39 to z -121, east along z -117. About 190 units to the entry sheet.

**Doors.** Each door is two objects, one for opening and one for shutting, that take turns.

| Object | What | Clip |
| --- | --- | --- |
| 1 | north door, starts shut, ends open | 76 ticks |
| 2 | north door, starts open, ends shut | 44 ticks |
| 0 | solid slab in the north doorway | none |
| 4 | west door, starts shut, ends open | 76 ticks |
| 5 | west door, starts open, ends shut | 44 ticks |
| 3 | gate of the Sisters' room | none |

| State at a load, flag 31 on | North door | West door |
| --- | --- | --- |
| 320 off | object 2 at its start: open | object 4 at its start: shut |
| 320 on | object 2 at its start: open | object 4 at its **end**: open |

All others are off.

**Who is there.** With 31 on a thread loads set 0: King Skarl and the three Sisters, all on the top floor. No people, and no enemy on the way to the guard room.

**Meshes.** Every tick the script gives the King and the Sisters mesh 0 (top floor) and the eight guards mesh 1 (guard room). This is not decoration: several meshes lie over each other here, and by the ordinary rule "first mesh that lies over or under the place" the guards of the middle floor would take the wrong one.

**Other triggers.** One low box at the foot of the pack (x -37 to -20, z -122 to -105) gives a "show the transition" order, which acts only on a loaded interior; none is loaded here, so it does nothing. Three register the names of the floors. The King's key and its door of Act 1 answer to nothing.

Chest, items and breakables: SPEC-0048 and SPEC-0021. The chest on the middle floor shares its mark with the one on the vault tower's ledge.

### F5. The three waves and the Faerie Sisters (3.62 to 3.64)

#### F5.1 The trap shuts

Trigger 5: box x -8.5 to 9.0, y -47.9 to -37.9, z -131.9 to -124.9, just inside the north door. It runs when all hold: the selected hero's **body**, first tick, 320 off, not yet run in this load. It does not ask for flag 31.

| Tick, about | What happens | Hero |
| --- | --- | --- |
| 0 | shot 4 (still, on the north door); hero to record 25, (0.3, -47.6, -137.5), facing +x; object 2 at its start | held |
| 30 | object 2 plays: the north door shuts | held |
| 75 | shut | held |
| 135 | object 0 on (slab); object 4 off, object 5 on; shot 5 (still, on the west door) | held |
| 165 | object 5 plays: the west door shuts | held |
| 210 | shut | held |
| 270 | normal camera; object 4 on; wave 1 asked for | **free** |
| 270 + load time | wave 1 stands in the room | free |

- The west door was shut before. The scene shows it open and lets it fall again. This is the original's own slip; keep it, or leave the second half out as a choice.
- After the scene objects 4 and 5 are both on, both shut, until flag 320 comes.
- From tick 135 to the end of the last wave the room is sealed on both sides.

#### F5.2 The waves

All in the guard room, sentries, facing 329 to 338 degrees. They drop nothing special.

| Wave | Set | Who | Places (x, z), y -45.6 |
| --- | --- | --- | --- |
| 1 | 3 | three Warriors (row 204, 100 health), entities 11, 12, 13 | (5.4, -174.7), (-7.6, -159.3), (23.7, -157.3) |
| 2 | 4 | three Brutes (row 174, 300 health), entities 14, 15, 16 | (24.1, -158.7), (-8.4, -174.6), (19.9, -171.1) |
| 3 | 5 | two Artillery (row 163, 300 health), entities 17, 18 | (15.0, -156.6), (-10.2, -157.1) |

For each wave the script loads the set, waits until it is there, and at once orders for each enemy "hostile" and then "visible".

- **The order does not make them fight.** "Hostile" comes before "visible", so the enemy only becomes alert (SPEC-0069, part H, H3, path D). It is drawn and can be hit from then on, for the rest of its life. The order does not tell it where the hero is. Farthest distance at which one can notice (SPEC-0069, part H, H4):

| Kind | Hero stands | Hero walks | Hero runs | One chance every |
| --- | --- | --- | --- | --- |
| Warrior | 21 | 45 | 52.5 | 32 ticks |
| Brute | 14 | 30 | 35 | 62 ticks |
| Artillery | 140 | 300 | 350 | 62 ticks |

- **What an ordered guard does, step by step:**
  1. Next tick: he starts to look about, and at once goes on to the "lost interest" animation (Warrior 69 ticks, Brute 256). In it he turns toward (0, 0, 0) of the pack, so roughly north to the door, and **not** toward the hero. The notice chances run on meanwhile.
  2. A chance passed twice in the same tick (two sets of rolls): appearing animation (Warrior and Brute 77 ticks, Artillery 93), then he fights.
  3. No pass by the end: vanishing animation (Warrior 77, Brute 93, Artillery 37; no chances in it). He **stays drawn** all the same, because "visible" holds. Then he keeps sentry at his place. If he notices from there he acts like a shown kind: looks toward the hero, plays his alert, fights.
  4. Any hit before he fights does double damage and starts his fight at once.
- At record 25 the hero stands 23 to 38 units from the three Warriors, outside their standing range. A player who does not move at all is not attacked by them.
- **The third Brute gets no order.** In wave 2 the script names 14, 15 and 13. 13 belongs to the first wave, which has been thrown out, so that order finds nobody. Brute 16 at (19.9, -171.1) is an ordinary sentry of a hidden kind:
  1. When he is taken up he plays the vanishing animation, 93 ticks: he is seen beside the other two and can be hit. A hit then does double damage and wakes him; the fight is an ordinary one from there.
  2. After that he is not drawn and cannot be hit, aimed at or bumped into.
  3. **He counts.** The script asks all three records of the set, and his is the third.
  4. He has one chance to notice every 62 ticks. Within 3.5 units of a standing hero (7.5 walking, 8.75 running) it passes 64 times in 100, whatever way he faces; up to 14, 30 or 35 it is smaller. So a hero who stands on his place or walks round it brings him out in a few seconds: appearing animation 77 ticks, then he fights. The Tattered Cloak shows him.
  5. A half passed chance makes him flash up for 93 ticks and vanish again. That is right.
  6. He cannot get out of reach: the floor round him can be walked, he lies on the mesh the script gives him, nobody else crowds him out (three in the set, six may be in play, the room is far smaller than 280 units), and the room is sealed. A player who beats two Brutes and sees an empty room is not stuck.
- **When a wave is over.** The script looks at all characters of the set, the first time at once and then every 5 ticks. A wave is over when each is dead (the kill mark, or the body still lying). Then 180 ticks, the old set is thrown out with its bodies, and the next one is loaded. There is no time limit.
- The hero is free all the time. Nobody is healed between waves.
- **Death in the waves** follows the ordinary rules: the partner takes over; both down is game over. The guard whose **blow** killed the hero leaves the fight: victory pose (Warrior 116 ticks, Brute 230, Artillery 176), vanishing clip, then sentry again. He must notice the partner anew, and until then a hit does double damage and brings him back. The others fight on (SPEC-0038, 44; Medium-High for this room).
- **Elements** (part G, G4.1): the Warriors are fire (Water or Bubble Mote in the weapon), the Brutes dark (Sun or Light), the Artillery earth (Wind or Fog). A Nova or Supernova Mote fits all three.
- **Leaving** is impossible, so the waves are fought in one go. After a game over the last save counts; with 320 off there all three waves come again.

#### F5.3 The doors open

| Tick, about | What happens | Hero |
| --- | --- | --- |
| 0 | last enemy of wave 3 seen dead | free |
| 5 + 180 | **flag 320 on**; hero to record 24, (0.7, -46.7, -162.7), facing -z; object 5 off, object 4 on at its start; shot 5 | held |
| + 30 | object 4 plays: the west door opens | held |
| + 107 | open | held |
| + 167 | object 2 off, object 1 on; shot 4 | held |
| + 197 | object 1 plays: the north door opens | held |
| + 274 | object 0 off; normal camera | **free** |

A hero who died in the 180 ticks before the placement stands up with 0 health (SPEC-0069, part I, I3.2).

From the tick 320 is on, the arena thread takes entities 4 to 18 out of play on every pass. So the bodies of the third wave vanish at once.

The hero can now walk down and save in 1098. That save holds 320. Coming back, 1122 is loaded afresh with both doors open and no waves.

#### F5.4 The entry of the Sisters' fight

The arena thread, the entry trigger and the hold of the Sisters are set up only when 31 is on at the load. On arrival in the pack level state 4 is set: the Sisters stand and do nothing.

Trigger 6: upright sheet at x -10.9, z -123.2 to -103.4, y -27.5 to -10.4, across the top hall. Only the hero's body counts. A touch is remembered in a private word that nothing clears; the thread acts on it when 320 is on.

| Tick, about | What happens | Hero |
| --- | --- | --- |
| 0 | touch | free |
| 1 | black fade out 0.1 s | free, can walk on |
| 8 | movie 52 asked for; picture covered; movie plays at the end of the pass (21.7 s) | the game stands still |
| 9 | the pass after the movie: both heroes to full health and magic, a dead partner stands up; hero to record 26, (7.6, -25.3, -134.6), facing -z; camera 8 behind him; object 3 on: the doorway is shut; weapon ready; fade in 0.5 s starts from black | free |
| 39 | picture clear; 30 ticks of waiting | free |
| 69 | level state 4 off: **the Sisters begin** | free |

The hero is not held between tick 9 and tick 69. He can walk and shoot; the hold of the Sisters stops their choices, not their hit test, so a shot of Roberta that touches one in this time breaks the shield as usual, and movie 53 follows after tick 69 (Medium-High).

#### F5.5 The course of the fight

1. The three share one shield. It falls to the first touching shot of Roberta. The level sees level state 1 and plays **movie 53** once (16.0 s), one pass later. Nobody is moved, healed or held.
2. Each sister has 400 health. When all three are down, level state 2 comes on.
3. One pass later: black fade out 0.3 s, waited. Then in one tick: flags 321, 93 and 322 on, value 50 posted for 1300, return world 1300, movie 54 (130.4 s). The next thing seen is the garden.

King Skarl stands at (18.6, -25.3, -197.1) and takes no part.

#### F5.6 Death in the Sisters' fight

| When | Who falls | What happens |
| --- | --- | --- |
| From tick 69 until movie 53 has played | Roberta, no Potion of Revival held | she is selected: the swap is locked and the ordinary death ends in game over. Tor is selected: game over at once |
| same | Roberta, a potion is held | ordinary rules |
| same | Tor | ordinary rules; Roberta takes over |
| After movie 53 | anybody | ordinary rules |

Before the fight starts Roberta may be dead: the refill of the entry stands her up. A game over brings back the last save, at best in 1098. The hero cannot leave: object 3 stays on for the rest of the load.

If a hero comes back to a finished 1122 by a test tool, the whole fight can be started again. In play this cannot happen.

### F6. Pack 1300: the dark gardens (3.65)

#### F6.1 Landing

| Value | From | Record |
| --- | --- | --- |
| 50 | movie 54 | 1, (0.0, 1528.4, 212.3), south end, facing -z |
| 30 | library | 8, (160.6, 1536.8, -80.9) |
| 20 | palace, west door | 7, (-130.7, 1539.5, -128.9) |
| 60 | Vorsh's tower | 6, (-197.9, 1533.3, -11.2) |

Camera 15 in front of him (F0, rule 5), for 60 the normal camera as it is. No scene, no line, no fade in after the movie.

#### F6.2 Who is there

With 93 on and 94 off a thread loads set 16 and set 2. **No townsperson, no stall keeper, no Howell.** Set 2 is the wild petpets.

Set 16: 14 minions, wandering within a square of 10, facing 344 degrees.

| Kind | Entities and places (x, z) |
| --- | --- |
| Warrior (row 209, 100) | 41 (-73.6, 48.3), 42 (-43.9, 98.5), 43 (44.3, 4.0), 44 (58.8, 111.6) on the lower terrace; 45 (-140.1, -80.7), 46 (86.2, -51.7) above |
| Magician (row 202, 80) | 47 (-0.2, 86.9); 48 (-185.1, -30.1), 49 (-114.1, -2.7), 50 (141.0, -24.3), 51 (178.8, -37.4) |
| Brute (row 174, 300) | 52 (1.8, 41.2); 53 (-111.4, -57.2), 54 (96.7, -113.7) |

At most six are in play at once, the nearest first, within 280 units. None must be killed.

#### F6.3 Doors

| Door | Place | In Act 3 |
| --- | --- | --- |
| to the palace | (-135.1, 1544, -132.9) | locked for good: it wants flag 92 off. Square shows line 176 |
| to the library | (162.3, 1541.8, -83.0) | Square: 1327 with value 30 |
| Vorsh's tower | (-211, 1541, -2) | Square: Vorsh's shop. The door answers also when the tower is not shown |

The story scenes of Act 2 are done: flags 222, 227 and 397 are on. Others wait for the end of the game. The petpet ritual at (-186.7, 1531.1, -19.0), radius 19.7, still works with 594 off and a live Meowclops beside the hero.

### F7. Pack 1327: the dark library (3.66)

**Landing.** Value 30: record 28, (-71.2, 16.9, 121.6); value 80: record 27, (-89.3, 14.8, -51.8). Camera 10 in front of him (F0, rule 5).

**Look.** With 92 on the stair to the upper level is the broken one and one group of effects is off. Seradar, the staff and the herald are not there, and no lesson runs.

**Set 4, 14 minions:**

| Kind | Entities and places (x, y, z) | Start |
| --- | --- | --- |
| Magician | 29 (78.7, 25.4, -32.5), 32 (46.2, 39.5, 68.6), 33 (16.4, 23.9, 80.5), 34 (1.5, 40.0, 85.0) | sentry |
| Warrior | 30 (82.6, 40.7, -18.7), 31 (57.7, 23.2, 58.3) | sentry |
| Brute | 35 (-41.3, 10.7, 71.0) | sentry |
| Brute | 41 (0, 13.8, -57.6), 42 (0, 49.9, 57.0) | patrol on paths 3 and 4 |
| Grunt | 36 (-90.1, 10.7, 50.3) | hides, wake distance 10 |
| Grunt | 37 (-101.9, 10.1, -8.8), 38 (-45.7, 10.1, -90.8), 39 (69.5, 22.2, 76.7), 40 (10.8, 10.5, 102.6) | hide, wake distance 15 |

The straight way along the west wall passes Grunts 36 and 37 only. No fight is needed.

**Two floating books are the lift to the upper level (optional).** Twelve great books bob in pairs, each a solid platform of about 8 by 26. In daylight none comes low enough. With 92 on, the pair in the south-west works as two lifts (the stair is broken then):

| Book | Centre (x, z) | Top, lowest to highest |
| --- | --- | --- |
| First | (-43.7, -71.5) | 12.2 to 34.2 |
| Second | (-31.0, -78.2) | 34.2 to 52.2 |

- The way: up the small ramp from the floor (8.0) to 12.2 at (-36.5, -58.5), onto the first book, up, one step to the balcony (34.8, about (-29, -58)), round the end of the bookcase to the second book, up, and with a jump onto the upper deck (52.8).
- Each way takes 200 ticks, with slow start and end, and 100 ticks of rest follow. The first is up while the second is down, so they meet at the balcony. At the load both hang at 12.2 for the same random 0 to 300 ticks; then the first rises, and the second jumps to its top and comes down.
- On the deck lie the Sun Mote (-2.5, 56.0, -56.4), the Nova Mote (-2.5, 56.0, 56.4) and the Book of Shields (-31.5, 54.9, -38.8).
- High for script, heights and gaps; Medium for the ride, which is computed and not played.

**Books.** The 13 readable books of the library work also now, with the minions about: "Read Book", Square, and the world stands still while the page is open. Places in part G, G12.

**Doors.** Door 0 stands beside the landing and leads back to the gardens (value 30). Door 1, centre (-92.6, 14.8, -53.8), wants 93 on and 94 off: Square loads 1299 with value 80. Otherwise it shows line 76.

### F8. Pack 1299: the looping stairs (3.67)

#### F8.1 The place

The hero lands at entry 0, (-106.3, 62.3, -51.5), at the top; the script does not move him, it only sets the camera 10 in front of him (F0, rule 5). The stair winds down round an upright axis at (-128.0, -76.4). One lap falls 17 to 18 units. On the measuring line the floors lie at 53.45, 35.45 and 18.25; the foot is at 8.4.

| Door | Place | With 248 on (always in Act 3) |
| --- | --- | --- |
| 0, beside the landing | (-103.6, 69.9, -48.8) | Square: back to 1327, value 80 |
| 1, at the foot | (-111.4, 14.0, -78.6) | Square: 1335, value 80 |

Three Evil Harris (row 150, 75 health, wandering within 100) stand on the lap between the two lines: (-114.9, 27.1, -73.3), (-125.4, 29.3, -59.6), (-141.5, 34.4, -74.8). Each new contact with the sphere at (-117.8, 31.4, -65.0), radius 6.6, plays a sting, unless one still sounds.

#### F8.2 The loop

Two upright sheets stand on the same line across the ramp, one lap apart: the **upper** line on the floor at 35.45, the **lower** line on the floor at 18.25. They are places where the ramp seems to go on but the hero is set on the other lap. The state s counts from 0 to 5 and starts at 0 at every load.

- The lower line works only for a hero who comes down over it: it lifts him by 16.83.
- The upper line works only for a hero who goes back up over it: it lowers him by 17.20. It is also passed on the way down at the start; then nothing happens.
- Place on the plane, facing and speed stay. The camera moves with him. Nothing is said or heard.

| s before | Line that is right | Right touch | Wrong touch |
| --- | --- | --- | --- |
| 0 | lower | lifted, s 1 | upper line: nothing happens |
| 1 | upper | lowered, s 2 | lower: lifted, s 0 |
| 2 | lower | lifted, s 3 | upper: lowered, s 1 |
| 3 | lower | lifted, s 4 | upper: lowered, s 2 |
| 4 | upper | lowered, s 5 | lower: lifted, s 3 |
| 5 | - | - | lower: **nothing happens, he walks on down**; upper: lowered, s 4 |

**Solution, as moves:**

1. Walk down past the upper line, one full lap, over the lower line: lifted, s 1.
2. Turn round and step back over the line: lowered, s 2.
3. Turn and step down over it: lifted, s 3.
4. Do **not** step back. Walk one full lap down and over the lower line: lifted, s 4.
5. Step back: lowered, s 5.
6. Step down over the line: nothing happens. Walk on to the door at the foot.

A wrong touch never shuts the way; the player can always go on until the order is right. The door at the top can be reached only while s is 0: at every other state the upper line lowers a hero who climbs.

A crossing also shifts characters: one that lowers the hero takes every Harris above y 24.15 down with it, one that lifts him takes every Harris below 24.15 up with it. Harris of the middle lap can so arrive on the lower one. The shells of stars and mist round the stair move with the hero's height and keep that shift between visits; this is only a picture (SPEC-0028).

There is no save point, and no way back from 1335: its east door shows line 34.

### F9. Pack 1335: the palace (3.68)

**Landing.** Value 80: record 2, (305.2, 22.1, 232.4), inside the east door. Camera 10 in front of him (F0, rule 5).

**Who is there.** With 93 on only set 2 is loaded: Warrior 28 (row 204), Grunt 29 (row 183) and Artillery 30 (row 162, 300 health), **all three at (0, 0, 0)**, in the middle of the hall, start state idle, no alarm group. **They never do anything.** An idle enemy makes no notice test, and these three hear no alarm and get no order from the script. So they stay at (0, 0, 0), not drawn and not to be hit, for the whole visit; the hero can walk through the place. Only while the selected hero wears the Tattered Cloak are they drawn and hittable, one inside the other; a hit then wakes the one that is hit and he fights. The way north passes about 47 units from them. **The palace of Act 3 is empty for the player**, and that is right; Kekou and the townspeople are gone too.

**Way.** From the landing down to (180, 100), (90, 4), (42, -42), (8, -56) and (0, -74): 448 units, to the walkway north (SPEC-0058, goal 501).

**Doors.**

| Door | In Act 3 |
| --- | --- |
| East (the way in) | line 34 |
| South, (0.1, 7.9, 76.0) | line 33 |
| West, (-433.7, -33.8, 303.6) | open: Square loads 1300 with value 20. **A detour**: the garden's own palace door is locked, so the way back leads through library and stairs again |

**Triggers.** The bed at (-208.5, 20.3, -170.9) still offers Square: fade out 1.0 s, 1.0 s, fade in 1.0 s. **It heals nothing.** Hall scene, west stair and room boxes are done; of the west stair the smashed form (object 0) is shown, not the whole one (object 1). One readable book stands at (121, 43) (part G, G12). The two cylinders near the bed ((-118.5, -184.2) radius 29.2, then (-125.6, -207.4) radius 5.4) ask only flags 236, 402 and 403: with 236 on the wide one sets 402, and with 402 on the narrow one sets 403 and plays the movie. They do not ask for the hero's body or a first tick, so a shot sets them off as well. A player who never went there in Act 2 can still set 402 and start **movie 21** now. It needs a guard or a decision: default, as in the original, it plays.

### F10. Pack 1344: the north wing (3.68)

The hero walks in at (0, 7.4, -75). With 93 on the thread loads set 1 when 1344 first becomes the current world:

| Kind | Places |
| --- | --- |
| Warrior | 13 (0.0, 7.4, -100.5), **on the way**; 12 (15.5, 25.8, -185.0) |
| Grunt | 9 (151.1, 18.3, -108.8), 10 (110.3, 18.3, -245.0), 11 (144.3, 18.3, -176.9) |
| Archer (row 194) | 14 (144.3, 18.3, -183.7), 15 (198.7, 18.3, -136.1), 16 (110.3, 18.3, -81.6), 17 (72.3, 51.7, -186.1) |

All wander; with their zero square they walk over their whole mesh. Archer 17 lies over no mesh of his kind: he stands and shoots (SPEC-0069, part H, H5). At most six are in play.

**The two double doors.** Both want flag 322, the hero's body and the first tick.

| Trigger | Box (x -12.5 to 11.6, y 3.6 to 36.7) | Leaves at | Clips |
| --- | --- | --- | --- |
| 4 | z -153.9 to -128.7 | z -141.6 | 56 and 48 ticks |
| 3 | z -241.0 to -215.8 | z -229.6 | 52 and 48 ticks |

On the first tick: busy word set; wait until the leaves are still; both play open, waited; wait until the hero has left the box; both play back, not waited; busy word clear. The box begins 13 units before the leaves, so a running hero has to stop for a moment. If he comes back while they shut, they finish shutting and open again.

A door that shuts on the hero cannot happen: the box reaches 12 units beyond the leaves.

The pair of leaves on the west side at (-9.5, 7.4, -109.5) stays shut. The scenes of Act 2 are done (238, 239, 240 on).

### F11. Pack 1428: the trap of the Queen's chambers (3.69 to 3.72)

#### F11.1 The start routine

All depends on flag 322 **at the load**.

| 322 | What |
| --- | --- |
| on | effects 0 to 20 and 24 to 26 off; objects 0 to 2 (the switches) shown at their start; nine triggers, one thread, an Update; every character may come in by itself except the Darkest Faerie |
| off | nobody comes in, no trigger, no thread |

Queen Fyora therefore stands in the hall from the start, the Faerie does not. The north gate (object 3) is off. Until the entry sheet is touched the **thread** does nothing: no intro, no taunt, no death rule. The volumes and the meter work every tick from the load on.

**Save point:** (-11.2, 8.3, -257.9), in the corridor before the hall. It is the last one of the act.

#### F11.2 The volumes

| Trigger | Shape | Answers to | Does |
| --- | --- | --- | --- |
| 4 | sheet at z -277.3, x -10.2 to 10.2 | hero's body, any tick | starts the intro, once |
| 2 | sphere (48.0, 7.4, -338.1), radius 31 | body, 327 off | flag 327, meter armed |
| 3 | sphere (31.4, 7.4, -343.2), radius 21.1 | body, every tick, 327 on, 328 off | the next shot flies at the target, wherever the hero looks |
| 5 | sphere (28.6, 11.2, -341.9), radius 2.05 | a hero's **shot**, first tick | one hit |
| 1 | sphere (-51.5, 7.4, -325.4), radius 21.3 | body, every tick | flag 329; later: no summons |
| 6, 7, 8 | boxes x -46.9 to -42.9, z -321.8 to -318.8, -326.9 to -323.9, -331.9 to -328.9 | body and Square, every tick | the three switches |
| 0 | sphere (43.5, 7.4, -327.0), radius 20 | body, every tick, 330 on | the end |

Triggers 0, 1, 2 and 4 test no "first tick". A hero who already stands in the sphere when its flag comes on fires it at once.

#### F11.3 The intro (3.69)

| Tick, about | What happens | Hero |
| --- | --- | --- |
| 0 | sheet touched; black fade out 0.5 s | free, can walk on |
| 31 | in **one** tick: movie 55 asked for; flag 326; the Darkest Faerie comes in; one Fyora's Rod taken, one Sorcerer's Wand given without a popup; Fyora to (0.8, 8.4, -303.4), facing -z; the Faerie to (0.0, 8.4, -359.4), facing +z; hero to (17.9, 10.7, -308.4), facing (-0.5, -0.87); camera 10 behind; both heroes to full health and magic; fade in asked for | movie 55, 57.5 s |
| 32 | the picture is clear at once, the movie has wiped the fade; object 3 on: the hall is shut; effects 24 to 26 | **free** |
| 62 | first taunt | line on screen |

If no Rod is held, nothing is taken; the Wand is given all the same.

From now on nobody can leave the hall. The two faeries fight each other and cannot be hurt. What hurts the hero: stray orbs, their shove within 15 units, and one Warrior at a time, called by the Darkest Faerie to the hero's own place. The next is called only after the last is dead (SPEC-0054).

#### F11.4 The ten-hit target (3.70)

1. **Arming.** Entering the sphere of trigger 2 sets 327 and arms the meter. Effect 1 marks the target.
2. **A hit** is a new contact of a hero's shot with the target. Only Roberta shoots. Two shots that touch it in the same tick, or one that comes in while the last is still inside, count once. A hit made **before** 327 is on is remembered (one, however many there were) and lights the first lamp on the tick the meter is armed.
3. **The meter** keeps the times of the last hits. Each lights one lamp (effects 11 to 20). Every tick: a new hit is added; are there ten, the stage is done; if not, every time that is **more than 10.0 s** old is dropped. So the tenth hit is counted before anything is dropped.
4. The meter never fails. It just empties. Standing at about (36, 7.4, -340) the hero is in both spheres, 2 and 3.
5. **Ten hits:** flag 328. On the next tick effect 1 goes out and the switches get their start states. The ten lamps stay lit.

Example: hits at 0, 1, 2 to 8 s and one at 9.5 s: done. The last at 10.5 s: nine lamps, not done.

Shots cost magic; a meter that needs ten hits in 10 s wants a well filled bar. Let it refill before a second try.

#### F11.5 The three switches (3.71)

**Going there.** The first touch of the west sphere with 328 on sets 329. Before that the switches show no prompt.

**States.** Each switch has three states, shown by its own three effects. Start: switch 0 in state 1, switch 1 in state 2, switch 2 in state 3. Pressing one moves it **and the next one** (0 and 1, 1 and 2, 2 and 0) one state on: 1, 2, 3, 1. Goal: all three in state 1.

| Press | Switch 0 | Switch 1 | Switch 2 |
| --- | --- | --- | --- |
| start | 1 | 2 | 3 |
| 0 | 2 | 3 | 3 |
| 0 | 3 | 1 | 3 |
| 2 | **1** | **1** | **1** |

Switch 0 twice and switch 2 once, in any order. Any other press can be mended by going on: three presses of the same switch change nothing. No timer, no reset.

**One press:**

| Tick, about | What happens | Hero |
| --- | --- | --- |
| 0 | Square in the box: noted by the trigger; the thread takes it in the same pass | - |
| 0 to 60 | shot 4, still, waited | held |
| 60 | hero placed at the switch, (-44.0, 9.5, z of its box), facing -x; he is **not** walked | held |
| 78 | his clip 141 starts | held |
| 84 | the switch plays (56 ticks) | held |
| 102 | states change, effects change | held |
| 140 | clip ended | held |
| 170 | switch back at its start pose; normal camera | **free** |

Enemies go on during the press. A Warrior beside the hero can strike as soon as he is free.

While the hero stands in the west sphere with 329 on and 330 off, the Darkest Faerie calls no Warrior. A living one stays.

**Solved:** on the first tick of the thread after the press that brings (1, 1, 1): flag 330, effect 0 marks the way out.

#### F11.6 Hints and death

The Faerie taunts. The group of three lines follows the last flag: none 12 to 14, 327 on 9 to 11, 328 on 6 to 8, 329 on 3 to 5, 330 on 0 to 2; the first line of a group once, then the other two in turn. The first comes 0.5 s after a new flag, the next three after 20 s each, later ones after 60 s. No taunt starts while the hero is busy, swapping or dead.

- **A taunt is an ordinary text box.** The hero stands in talk until the player closes it, and the thread waits with him: meanwhile no press of a switch is carried out, the "all three in state 1" test does not run, the way out does not act and the death rule is not asked. All of these follow as soon as the box is closed. The waits of 20 and 60 s run from the closing.
- **During the target** each counted hit stops the running wait, and a new wait starts only when every lamp is out again. So a player who keeps hitting is not interrupted.
- **During the switches** the wait starts again at 20 s on every tick in the west sphere within 5 s after a press began. When the hero has been out of the sphere for more than 1.0 s, the wait becomes 0.5 s once, or 5 s if the last taunt was less than 3 s ago.

| When | Who falls | What happens |
| --- | --- | --- |
| After the intro, 328 off | Roberta, no Potion of Revival held | she is selected: swap locked, then game over. Tor is selected: game over at once |
| 328 on | anybody | ordinary rules; Tor alone can finish |

A game over brings back the last save, usually the corridor: the whole trap again, with the Rod in the bag. A hero who dies less than about a second before the placement of a press stands up with 0 health.

#### F11.7 The end (3.72)

| Tick, about | What happens |
| --- | --- |
| 0 | body in the east sphere with 330 on; the thread sets 331 and takes both faeries away |
| 1 | movie 56 asked for; Act 4 begins: flag 332, swap free, both heroes to full health and magic; movie 91; flag 333; movie 57; return world 1411; movie 58 |
| end of tick 1 | the four movies play one after the other: 56, 91, 57, 58. No fade |
| then | pack 1411 is loaded; part C of SPEC-0069 goes on |

All flags are set before the first movie is seen. A Warrior who is still alive changes nothing.

### F12. Saves, loads and ways to get stuck

| Saved at | State | After the load |
| --- | --- | --- |
| 1098, 320 off | - | the Dark Knights who were not killed yet are there (which kills a save keeps: SPEC-0006); the waves come |
| 1098, 320 on | hero walked back down | both doors of 1122 open, no waves; the Sisters wait |
| 1300, 1327, 1335 | dark Faerieland | the pack's Act 3 set; every door as described. The hero stands where he saved; no arrival value is kept |
| 1428 corridor | 326 off | the trap from its start |

- **1122, waves:** no way out, no limit. The only thing that can look like a fault is Brute 16 (F5.2). He can always be brought out by standing on or beside (19.9, -171.1). A rewrite is stuck here only if its hidden sentries make no notice test, or if it does not take him up. Remedy as a choice: give him the two orders as well; he then stays drawn, and nothing else changes.
- **1122, Sisters:** needs Roberta for one shot. If she is dead and a potion is held, the potion must be used; without one the game is over.
- **1299:** the loop can always be solved, in every state.
- **1335, west door:** a detour, not a dead end.
- **1428, armed word.** The meter is armed only at the moment 327 comes on. A save made with 327 on and 328 off would load into a hall that can never be finished. The original has no save point inside. **A rewrite that saves anywhere, or by itself, must arm the meter at the load when 327 is on and 328 is off**, and in the same way give the switches their start states when 328 is on, bring the Faerie in when 326 is on, and shut object 3. Simplest default: no save inside the hall.
- The same care holds for 1122: no save between the first tick of trigger 5 and flag 320, nor after the entry of the Sisters' fight.

### F13. What a rewrite most likely gets wrong here

| Symptom | Rule |
| --- | --- |
| The second wave never ends | Brute 16 is hidden and counts. His notice test must run while he is hidden: one chance every 62 ticks, sure to come within a few seconds beside him (F5.2) |
| The third Brute is seen for a second and a half and is gone | right: the vanishing animation of a sentry just taken up (F5.2) |
| All guards charge at once when they appear | "hostile" before "visible" gives an alert only (F5.2) |
| The guards turn away from the hero after the scene | right: an alert without a known hero place turns them toward (0, 0, 0) (F5.2) |
| Ordered guards become invisible again after a while | "visible" holds for the rest of their life, also after the vanishing animation (F5.2) |
| Guards stand on the wrong floor or do not move | the script gives mesh 1 every tick (F4) |
| The Sisters attack through the floor, or at the first step into the pack | level state 4 must be set when the pack becomes current and cleared only at tick 69 of the entry (F5.4) |
| The hero walks past the waves | the west door must be solid at the load with 320 off (F4) |
| After a load with 320 on the west door is shut | object 4 must stand at its end pose (F4) |
| Movie 52 starts from a shot | the sheet asks for the hero's body (F5.4) |
| The hero is seen jumping before movie 52, or the hall flashes after it | the placement comes in the pass after the movie, before that pass is drawn (F5.4) |
| Game over does not come when Roberta falls before the shield is broken | F5.6; it is a rule of the level, not of the engine |
| Movie 53 plays twice or never | once per load, on level state 1 |
| Gardens and library full of townspeople | flag 93 is asked before 92 (F6.2, F7) |
| The palace door of the gardens opens | it wants 92 **off** (F6.3) |
| The stairs never end, or end at once | s starts at 0; at s 0 the upper line and at s 5 the lower line do nothing at all (F8.2) |
| The loop is solved after a reload | s is not saved |
| Three enemies fight, or stand one inside the other, in the palace hall | they are on the disc at one place, but idle and hidden for ever; nobody is seen there without the Tattered Cloak (F9) |
| The doors of 1344 stay shut | flag 322 from the Sisters' end (F10) |
| The doors shut while the hero stands between them | the script waits until he has left the box (F10) |
| Nobody in the tower | 322 is read at the load (F11.1) |
| The Darkest Faerie stands there before movie 55 | the script refuses her until the intro (F11.1) |
| A second fade after movie 55 | the movie wipes the fade (F11.3) |
| The tenth hit does not count | add first, test for ten, then drop old times (F11.4) |
| Hits count twice | first tick of a shot's contact, one a tick (F11.4) |
| Roberta must aim by hand and misses | trigger 3 turns the next shot to the target every tick (F11.4) |
| The switches answer before the target is done | they need 329 and that needs 328 (F11.5) |
| The switches start in one state | 1, 2, 3 (F11.5) |
| The exit does nothing for a hero who already stands there | no first tick is asked (F11.2) |
| A press of Square at a switch seems lost, or the exit answers late | a taunt is open; the thread goes on when it is closed (F11.6) |
| Act 4 starts with dead or wounded heroes | the act start heals both (F11.7) |

### F14. Test list

| # | Setup | Do | Must happen |
| --- | --- | --- | --- |
| 1 | 1098, 31 on | look round, use the bed with 10 health | six Dark Knights, nobody else; health full, magic unchanged |
| 2 | 1098, 31 on | south main door; lever; door again; leave, come back, door | line 16; opens; line 16 again |
| 3 | 1122, 31 on, 320 off | walk to the west door through a test placement in the guard room | solid |
| 4 | same | enter the guard room from the north | scene of F5.1; free after about 270 ticks; three Warriors drawn |
| 5 | same | do not move from record 25 | the three turn roughly north, vanishing animation at the end, but stay drawn at their places; no attack for a minute |
| 5a | same | hit one of them with one blow before he fights | double damage; he fights at once |
| 6 | wave 2 | kill entities 14 and 15 only; then stand on (19.9, -171.1) for 20 s | Brute 16 drawn for the first 93 ticks after he is taken up, then not; no third wave; he comes out (19 chances of 0.64 each, so practically always), 77 ticks, fights; 180 to 185 ticks after his death wave 3 is asked for |
| 6a | wave 2, only Brute 16 left and hidden | stand still 15 units or more from him for one minute | he does not come out |
| 7 | wave 3 | kill both | 320 on 180 to 185 ticks later; hero at record 24; west, then north door opens; free 274 ticks after 320 |
| 8 | after 7 | go down, save in 1098, load, come back | no waves, both doors open |
| 9 | 320 on | touch the sheet with a shot only | nothing |
| 10 | 320 on, Roberta dead | walk through the sheet with Tor | movie 52; both at full health; Sisters still for about 60 ticks after the movie |
| 11 | after 10, no potion, shield up, Tor selected | let Roberta be dead (tool) | game over at once |
| 12 | same with one potion | same | no game over |
| 13 | after 10 | one shot of Roberta at a sister | shield down, no health lost, movie 53 once |
| 14 | all three dead | - | 321, 93, 322; movie 54; hero in 1300 at (0, 1528.4, 212.3) |
| 15 | 1300 | Square at the palace door; at the library door | line 176; library |
| 16 | 1299 | crossings lower, upper, lower, lower, upper, lower | after five changes of lap the sixth does nothing; the foot is reached |
| 17 | 1299, s 3 | step back over the upper line | lowered, s 2; the next two lower crossings give 3 and 4 |
| 18 | 1299, s 1 to 5 | climb over the upper line | always lowered; the top door is out of reach until s is 0 |
| 18a | 1299, s 4 | load the pack again (tool) | s 0 |
| 19 | 1335 | west door | gardens, record 7; the palace door there shows line 176 |
| 20 | 1335 | bed | fades, no heal |
| 20a | 1335, no Cloak | walk to (0, 0, 0) and wait one minute | nobody appears, nothing blocks the way |
| 21 | 1344, 322 on | run north along x 0 | both doors open before him and shut behind him |
| 22 | 1344, 322 off (tool) | same | shut |
| 23 | 1428 | cross the sheet | movie 55; 326; Rod gone, Wand held; gate shut; taunt from group 12 to 14 |
| 24 | 1428, 327 on | hits at 0, 1, 2, 3, 4, 5, 6, 7, 8 and 10.5 s | nine lamps, 328 off |
| 25 | same | hits at 0 to 8 s and 9.5 s | 328 on; the switches show 1, 2, 3 |
| 25a | 326 on, 327 off | let a shot touch the target (tool), then enter the sphere of trigger 2 | the first lamp is lit at once |
| 25b | 330 on, a taunt open | hero placed in the east sphere (tool), box left open 5 s, then closed | nothing for 5 s; then 331 and the movies |
| 26 | 328 off | Square at a switch | no prompt |
| 27 | 329 on | switch 2, switch 0, switch 0 | 330 on |
| 28 | 329 on | switch 1 three times | the states are as before |
| 29 | 328 on, Roberta dead, no potion | go on with Tor | no game over; Tor can finish |
| 30 | 330 on | walk into the east sphere | 331, 332, 333; four movies in the order 56, 91, 57, 58; pack 1411; both heroes at full health |

### F15. Open points

1. **How the guards behave right after the two orders** (F5.2) follows from the exact rules and was not watched. Open is only the length of the "lost interest" animation of the Artillery. Default: the length of its own clip.
2. **Which mesh the three enemies of 1335 take** at (0, 0, 0): matters only when the Tattered Cloak lets the hero wake one. A ground mesh and a flying mesh both lie there (Medium). Default: first mesh of the right kind.
3. **Length of the still shot of a press** (about 60 ticks): Medium-High. Default 60.
4. **Movie 21 in Act 3** (F9): the flags allow it; whether the makers wanted it is not known. Default: allow it.
5. **The west door that shuts twice** (F5.1): follows from the object states; not watched. Default: as in the original.

## Part G: enemies, people, shops, music and light of Act 3

### G0. Scope and how to read this

This part is the register of Act 3: who and what stands in every pack at each stage of the story. The other parts tell how the single places are played.

| Wanted | Go to |
| --- | --- |
| Landing, road, Brightvale, library | part A |
| Bogshot, bridge, Market Town, Black Keep | part B |
| Werelupe Woods, crypt, burrows, nest | part C |
| Ridge, Cogham, mines, Glade, occupied town, den | part D |
| Sewers, caves, Oubliette, crypts, vault | part E |
| Castle, King's chambers, Faerieland, tower | part F |
| How any enemy wakes, notices, fights and dies | SPEC-0069 part H, sections H1 and H3 to H6 |
| Start of a level, order of one pass, script waits | SPEC-0069 part I |
| Kinds in full | SPEC-0064, SPEC-0065 |

**Where in this part.** G1 what a flag changes; G2 every enemy and what he drops; G3 which set is loaded; G4 wake, notice, elements; G5 sleepers, followers, enemies without a mesh, called helpers; G6 script orders and what keeps a kill; G7 people, lines, animals; G8 shops, chests, digs, loose things, things to break, blocks, Motes, rope targets, save points; G9 journal and map page; G10 tunes, placed sounds, places where the music swells; G11 tint and haze; G12 captions, books, movies; G13 likely faults; G14 tests; G15 open points; G16 placed effects; G17 deadly and hurting ground, deep water, bounce pads; G18 captions of the doors.

**Conventions.** 60 ticks are one second. Places are (x, y, z), y up, or (x, z). Facing is in degrees: 0 looks along +z, 90 along +x. "Set n" is the character region pack + 1 + n; "pack" in a set column means the characters come with the pack itself. "Line n" is entry n of the pack's own message list. "A, B, C in turn" means one line per talk, then A again. A bare number such as 76 in a condition is a story flag.

**Confidence.** High, from the game code and the disc data, unless a line says otherwise. Nothing here was watched in the running game.

**Shared rules to build before any fight of this act.** They hold for every kind of G4 and are written once, in SPEC-0069, "Shared rules to test first when all enemies feel wrong" (below: SR with its section).

| Rule | In one line | Where |
| --- | --- | --- |
| Defence | One roll for a whole linked chain of blows; the chain counts as *normal* | SR 5; SPEC-0038, 44 |
| Blocking | The enemy goes on turning to the hero while it blocks; the block ends with the swing | SR 5; SPEC-0038, 44 |
| It has killed the hero | Only after a blow, not after a shot: it plays its victory pose if it has one, a hidden kind then vanishes, and it goes back to its start (hide, sentry, wander). A hit in this time does double damage and brings it back at once. For the partner it must wake or notice anew | SPEC-0038, 44 |
| Elements and Motes | The right greater Mote 2.5 times the damage, any other greater one 1.25; which element each kind has: G4.1 | SR 5; SPEC-0036 |
| Shots against the shield | A straight shot flies back at the shooter when the Mote in the shield fits; which kinds: G4.1 | SR 5; SPEC-0029, 9 |
| Turning | A share of the rest per tick; other shares for walking, circling and backing off | SR 2 |
| Slides and dodges | Length of a clip's way: half of the last key or all of it | SR 3 |
| Called helpers | Where they appear and when they can be hit: G5.4 | SPEC-0029, 31 |
| Charge into the shield | Most charges run on. Slorgs, the plain Crokabek and the Death Knight do not: G4.1 | SR 5; SPEC-0038, 13 |

### G1. What each story flag changes round about

On from the first load of the act (65 only from the first load of 956 in this act): 4, 11, 19, 31, 49, 57, 74, 83, 85, 93, 248 and, from earlier acts, 10, 18, 30, 47, 64, 92, 200, 216, 220. Flags 12, 48, 52, 294, 427, 529 and 667 are never set in play; every branch for them is dead. Because 529 never comes, 530, 531 and 532 never come either.

| Flag comes on | Where | People and enemies | Things and shops | Tint | Music |
| --- | --- | --- | --- | --- | --- |
| 250 | 886, guards dead | the three guards are gone | - | - | - |
| 251, 252 | 886; 777 | 252: throne-room people are free to talk | 252: side roads open | - | - |
| 256 | 777 | gate guards and castle people speak of the attack; the assassin waits in 753 | - | - | - |
| 258 | 753 | he is gone; new lines | - | - | - |
| 263 (with 50, 70, 75) | 735 | swamp set without Minion Archers; minions of 880, 886 and 1238 give way to a Crokabek, brigands, and Drackonacks with plants | - | Bogshot group ends (key 5) | same (key 5) |
| 76 | 745 | 722 healthy; 735 set for good; lines in 748, 749, 750, 752 | quests of Grimnar and Tallwick open | - | - |
| 296 | 880 | the three knights are gone | Market Town opens | - | - |
| 298 (with 51, 86) | 989 | Market Town friendly, keep empty of enemies; 880 without enemies, 886 with two brigands | shop prices fall to a quarter; keep dungeon opens | Market group ends (key 6) | same (key 6) |
| 273 | 1246 | Sophie's lines | grave stage | - | - |
| 278 (with 5) | 1217 | farm family home, 934 friendly | - | farm and woods group ends (key 1) | same (key 1) |
| 279 | 909 | farm family goes back to its evening places | Rope Gun | - | - |
| 58 | 864 | Cogham free: miners' set gone, villagers in 842 | four Cogham shops open | Cogham group ends (key 4) | same (key 4) |
| 59 | 842 | cloak; townspeople in 842 have quests | - | - | - |
| 67, 283, 302 | 985 | Glade friendly | - | Glade group ends (key 3) | same (key 3) |
| 304 | 1139 | Rory's place is empty of offers | - | - | - |
| 322 | 1122 | everything of Meridell is behind the hero | - | Meridell group ends (key 2), never seen again in this act | same |

**Faerieland** needs no flag of this act. 92 (the attack in Act 2) and 93 (the flight out of the palace, and set again at the end of 1122) are on all the time, so 1300, 1327, 1335 and 1344 are hostile and play their dark tunes (key 7) from the first step.

Which set of characters stands in a pack is decided when the pack loads (G3). Scripts that load again at once are named there (893 after a fang count, 1023 for the cloak, 909 after the Rope Gun, 880 at its trigger). Lines, tint and music follow a flag at once. So after the cure the same sick people stand in Bogshot Village until it is loaded afresh, but they already speak the new lines.

### G2. Every enemy placement

From the disc, for every set that this act can load: 1,142 records, 85 of them reserved. Harmless creatures that carry the hostile mark on the disc (Mortogs, wild petpets) are left out and stand in G7.17.

Columns: set, entity id for script calls, kind and row of the monster table, home, facing, start, alarm group (- is none), drop ordinal (- is none; what it gives: SPEC-0021, Drop placements), mesh.

- **Start.** *hide w*: hidden or lying at home, comes out when the hero is nearer than w times his gait factor; *hide 0*: never by distance. *wander R*: random points in a square of side R, R 0 the whole mesh. *sentry*, *patrol n* (path n of the pack). *idle*: stands, never notices; only a hit, its alarm group or a script starts it. *follow n*: walks after another character, stays n away.
- **Reserved** enemies have no life of their own. A summoner or a breaking object brings them (G5.4).
- **Mesh.** *yes*: a walk mesh of its own kind (ground or flying) lies over or under its home. *no*: none does; *none in pack*: the pack has no mesh of that kind at all. What follows: G5.3.
- Health, notice and wake values go by row: G4.

**What the drop ordinals give.** An enemy pays once, at its death; a skeleton that rises again pays at each death. Who has no ordinal, or an ordinal that is not in the table below, leaves nothing. Odds in 100 (rolls: SPEC-0021, Drop and money flow):

| Sign | Odds |
| --- | --- |
| G0 | 50: 25 to 75 NP. 20: one food or small Negg (Chokato, Starberry, Speckled Negg, Peachpa, Ergyfruit, Striped Negg). 30: one Bubble, Leaf, Fog, Fire, Smoke or Light Mote |
| G1 | 40: 300 to 800 NP. 25: one Water, Rock, Wind, Lava, Shadow or Sun Mote. 20: a Silver Negg. 15: a Nova Mote (3 in 4) or a Supernova Mote |
| G2 | 40: 10 to 40 NP. 20: one food, mostly a Red or Purple Juppie. 10: a Mote as in G0. 30: nothing |
| G5 | 50: 1 to 5 NP. 50: nothing |
| G6 | 25: 1 to 5 NP. 50: a Red or a Purple Juppie. 25: nothing |
| G2 + 25 | the money of G2 in 40 of 100; else 25 NP, and never an item |
| an amount or an item | always |

The table gives the entity numbers; those of the pack itself stand without a set. High (disc and code; not played).

| Pack | What they leave |
| --- | --- |
| 685 | 0: Wild Wartroot. 5: **Knight's Crypt Keys** |
| 722 | Set 7: 20 G0; 21 150 NP; 22, 23 Red Juppie |
| 732 | Set 0: 0 Starry Negg. Set 1: 2, 5 G0; 3, 4 G2; 6 1,000 NP |
| 735 | Set 0: 4, 5 G1; 0 to 3 and 6 to 14 G0. Set 2: 37, 38 G1; 33 to 36 and 39 to 52 G0 |
| 753 | Set 0: 0 Chokato; 2 20 NP |
| 757 | 0, 1, 10 to 18 G0; 5, 8 G0 + 250; 2, 3, 4, 6, 7, 9 G2 + 250; 19 G2 |
| 772 | 3 G1; 4, 5 G0; 6, 7 G2 |
| 790 | Set 0: 0, 1 20 NP. Set 1: 7, 19, 25 Red Juppie; 20 Chokato; 14, 17 20 NP; 21 nothing |
| 796 | 1, 7 Purple Juppie; 29 Red Juppie; 20 Chokato; 3, 10, 13, 15, 16, 30 20 NP |
| 800 | Set 3: 5 Red Juppie; 6, 7 G0. Set 4: 8 G0 |
| 809 | Set 3: 3, and set 4: 4 **Drackonack Fang** |
| 822 | Set 3: 17 G2 + 5; 19 G2 + 10; 18, 21, 24, 25 G2. Set 7: 34, 36 G2; 35 G2 + 3. Set 11: 51, 52, 53, 55, 56, 57, 59 G2; 58 G2 + 10. Set 12: 60 G0 + 20; 61 G0 + 25; 62 G0 |
| 864 | Set 0: 5 Rock Mote; 14 G1; 0 to 3, 13 G2; 4, 6 to 12, 15 to 18 G0. Set 1: 27 Rock Mote; 37 G1; 20 to 23, 34, 36 G2; 19, 24, 25, 26, 28 to 33, 35, 38 to 41 G0 |
| 880 | Set 0: 0, 1, 2, 4, 5, 6 G0. Set 4: 21, 23 G1; 22 G0 |
| 886 | Set 0: 6 G1; 3 Red Juppie; 1, 2, 4, 5 G0. Set 1: 9 G0 + 150; 10 299 NP; 11 100 NP. Set 2: 12 199 NP; 13 200 NP |
| 893 | Sets 1, 2 and 3: every one with an ordinal a **Drackonack Fang** |
| 906 | 1 150 NP; 8 100 NP; 4 Red Juppie; 5 Light Mote; 11 Nova Mote; 15 Fog Mote |
| 934 | Set 8: 32 to 39 G0 |
| 956 | Set 9: 33 G2; 31, 32, 34 to 37, 40, 41 G0 |
| 986 | Set 0: 24 Lava Mote; 14, 15, 16, 18, 20, 21, 22 G1; 0 to 13, 17, 19, 23, 25, 26 G0 |
| 990 | 7 Red Juppie; 10 Leaf Mote; 16 Chokato; 13, 15 40 NP; 22 item 148 |
| 991 | Set 8: 27, 29 G0; 22, 23, 24, 32, 34, 36, 38, 39 G1; 21, 25, 26, 28, 30, 31, 33, 35, 37 G2 |
| 1066 | Set 2: 7 to 15 G1 |
| 1074 | 5, 8 G0; 2, 3, 4, 6, 7, 9 to 13 G2. Set 1: 1 **Magic Skull** |
| 1078 | 3 to 13 and 15 to 22 G2 |
| 1080 | 13 G1; 32 321 NP; 12, 15, 16, 18, 33 to 39 G0; 7 to 11, 14, 17, 19 to 22, 24 to 31 G2 |
| 1081 | 12, 13, 14 Potion of Revival; 2, 6 G0; 0, 1, 3, 4, 5, 7 to 11 G2 |
| 1083 | Set 0: 0, 1, 2 10 NP. Set 4: 55 G2 + 25 |
| 1096 | 11 G1; 6 to 10 G0 |
| 1129 | 0 Water Mote; 1, 2, 3 G0; 4 to 8, 13, 14 G2 |
| 1171 | 3 50 NP; 7 G0; 1, 2, 10, 11, 12, 15 G2; 4, 5, 8 G5; 0, 9, 13, 14, 17 G6 |
| 1184 | G2: 129, 131, 133 to 135, 142 to 144, 147, 148, 152, 153, 168 to 173, 181 to 183, 191 to 197, 200 to 207. G0: 132, 136, 137, 145, 146, 149 to 151, 154, 155, 161, 174, 198, 208. **Growth Pod**: 162 (set 22), 184 (set 25), 214 (set 29) |
| 1220 | Sets 2 and 3: 2 to 31 G2 |
| 1225 | Sets 2 and 3: 6 to 9 G2 |
| 1230 | Set 3: 47, 61 G1; 52 to 56, 64 to 72, 77 G0 |
| 1238 | Set 0: 2, 3, 4 G1; 5, 6, 8, 10 G0; 7, 9, 11, 12 G2. Set 1: 13 to 17 **Poison Seed**. Set 3: 25 G1; 23, 24, 27 to 33 G2 |
| 1244 | 16 G1; 0 to 10 G0; 11 to 15 G2 |
| 1245 | 0, 1, 3, 5, 7, 9, 11, 13 G0; 14, 15 G2 |
| 1246 | 2, 3, 6 to 9, 11 G1; 13 G1 + 10; 4, 5 G0; 0, 1 27 NP; 10 100 NP; 25 50 NP; 12 Bagguss; 14, 15 Purple Juppie |
| 1247 | 10 **Werelupe Fang Necklace**; 11 G2; 0 10 NP; 1 19 NP; 2 72 NP; 3, 4 25 NP; 5 to 8 17 NP; 9 50 NP |
| 1248 | 2 G2 + 27; 3 G2 + 100; 6 G2; 7, 8 G0; 1 50 NP; 4 30 NP; 5 100 NP |
| 1249 | 10, 11 G0; 0, 1, 2, 6, 15 to 18 G2 |
| 1250 | 2 to 10 G0; 11 to 30 G2 |
| 1257 | 1 to 9 Red Juppie; 11 to 14 Bagguss; 10 item 148 |
| 1335 | Set 2: 28, 29, 30 G2 |

Item 148 is a left-over food without a name, a use, a sound or a place in the bag's text: the enemy drops it, but it does nothing for the hero (High). Whether a model of it can be seen is open; a rewrite may leave it out.

#### Pack 685, Dungeon corridor

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Skeleton Archer (224) | -412.4, 11.7, -359.7 | 0 | sentry | - | 2 | yes |
| pack | 1 | Skeleton Archer (224) | -375.7, 11.7, -363.0 | 0 | sentry | - | 3 | yes |
| pack | 2 | Skeleton Archer (224) | -342.7, 11.7, -359.8 | 0 | sentry | - | 4 | yes |
| pack | 3 | Restless Spirit (222) | -335.2, -12.2, -684.8 | 309 | hide 9 | - | - | yes |
| pack | 4 | Restless Spirit (222) | -420.1, -12.2, -720.5 | 25 | hide 9 | - | - | yes |
| pack | 5 | Restless Spirit (222) | -349.1, -12.2, -706.3 | 6 | hide 7 | - | 5 | yes |
| pack | 6 | Restless Spirit (222) | -418.0, -12.2, -660.4 | 65 | hide 7 | - | - | yes |
| pack | 7 | Restless Spirit (222) | -337.9, -12.2, -633.5 | 65 | hide 7 | - | - | yes |

#### Pack 706, Illusen's Glade, approach

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 3 | Grunt (183) | -29.8, 51.1, -506.6 | 43 | wander 50 | - | - | yes |
| 3 | 4 | Grunt (183) | -106.0, 50.9, -458.1 | 127 | wander 50 | - | - | yes |
| 4 | 5 | Grunt (183) | -29.8, 51.1, -506.6 | 43 | wander 50 | - | - | yes |
| 4 | 6 | Grunt (183) | -106.0, 50.9, -458.1 | 127 | wander 50 | - | - | yes |

#### Pack 714, Drackon Ridge, lower road

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Drackonack (144) | 890.6, 84.7, 421.3 | 0 | wander 20 | - | - | yes |
| 0 | 1 | Drackonack (144) | 784.1, 84.7, 451.0 | 0 | wander 20 | - | - | yes |
| 0 | 2 | Giant Drackonack (145) | 857.7, 84.7, 371.8 | 0 | wander 30 | - | - | no |
| 0 | 3 | Giant Drackonack (145) | 820.6, 84.7, 476.6 | 0 | wander 30 | - | - | yes |
| 0 | 4 | Giant Drackonack (145) | 751.0, 84.7, 488.6 | 0 | wander 30 | - | - | yes |
| 0 | 5 | Drackonack (144) | 651.8, 84.7, 474.7 | 0 | wander 50 | - | - | yes |
| 0 | 6 | Drackonack (144) | 536.9, 84.7, 572.7 | 0 | wander 50 | - | - | yes |
| 0 | 7 | Drackonack (144) | 727.1, 84.7, 636.7 | 0 | wander 50 | - | - | yes |
| 1 | 8 | Drackonack (144) | 890.6, 84.7, 421.3 | 0 | wander 20 | - | - | yes |
| 1 | 9 | Drackonack (144) | 784.1, 84.7, 451.0 | 0 | wander 20 | - | - | yes |
| 1 | 10 | Giant Drackonack (145) | 857.7, 84.7, 371.8 | 0 | wander 30 | - | - | no |
| 1 | 11 | Giant Drackonack (145) | 820.6, 84.7, 476.6 | 0 | wander 30 | - | - | yes |
| 1 | 12 | Giant Drackonack (145) | 751.0, 84.7, 488.6 | 0 | wander 30 | - | - | yes |

#### Pack 722, Bogshot Village

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 7 | 20 | Swamp Tentacle (238) | 2521.0, 115.0, -1075.7 | 0 | hide 10 | - | 0 | yes |
| 7 | 21 | Swamp Tentacle (238) | 2535.3, 115.0, -964.6 | 136 | hide 10 | - | 1 | yes |
| 7 | 22 | Swamp Tentacle (238) | 2588.6, 111.5, -946.6 | 106 | hide 10 | - | 2 | yes |
| 7 | 23 | Swamp Tentacle (238) | 2630.0, 111.8, -1046.3 | 0 | hide 10 | - | 3 | yes |

#### Pack 732, Finn's cellar

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Giant Slorg (230) | 3830.2, -3.8, 28.6 | 197 | wander 15 | - | 0 | yes |
| 1 | 2 | Sludgy (231) | 3931.2, 19.7, 93.4 | 265 | sentry | - | 0 | yes |
| 1 | 3 | Sludgy (231) | 3870.5, 0.2, 272.3 | 352 | wander 20 | 3 | 1 | yes |
| 1 | 4 | Sludgy (231) | 3844.3, -1.4, 223.8 | 342 | wander 20 | 3 | 2 | yes |
| 1 | 5 | Sludgy (231) | 3914.2, 18.1, 93.1 | 227 | sentry | - | 3 | yes |
| 1 | 6 | Sludgy (231) | 3798.5, -0.4, -144.5 | 264 | wander 20 | 1 | 4 | yes |
| pack | 7, 8 | Sludgy (231) | none | - | reserved | - | - | - |

#### Pack 735, Bogshot Swamp

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Swamp Tentacle (238) | 2936.5, 114.3, -579.8 | 181 | hide 5 | - | 0 | yes |
| 0 | 1 | Swamp Tentacle (238) | 3002.2, 113.7, -527.6 | 114 | hide 5 | - | 1 | yes |
| 0 | 2 | Swamp Tentacle (238) | 3415.9, 113.3, -322.8 | 105 | hide 6 | - | 2 | yes |
| 0 | 3 | Swamp Tentacle (238) | 3479.9, 178.8, -276.0 | 231 | hide 16 | - | 3 | yes |
| 0 | 4 | Swamp Tentacle (238) | 2908.8, 118.6, -305.7 | 75 | hide 4 | 1 | 4 | no |
| 0 | 5 | Swamp Tentacle (238) | 2943.8, 118.6, -307.8 | 246 | hide 3 | 1 | 5 | no |
| 0 | 6 | Swamp Tentacle (238) | 3164.7, 112.4, -728.4 | 294 | hide 5 | 2 | 6 | yes |
| 0 | 7 | Swamp Tentacle (238) | 3150.3, 112.4, -744.9 | 70 | hide 5 | 2 | 7 | yes |
| 0 | 8 | Swamp Tentacle (238) | 2955.7, 116.5, -625.8 | 284 | hide 5 | - | 8 | yes |
| 0 | 9 | Swamp Crokabek (138) | 2895.8, 112.8, -637.0 | 233 | hide 10 | - | 9 | yes |
| 0 | 10 | Swamp Crokabek (138) | 3402.3, 119.7, -608.6 | 296 | wander 85 | - | 10 | no |
| 0 | 11 | Swamp Crokabek (138) | 3054.2, 120.3, -518.0 | 227 | hide 10 | - | 11 | yes |
| 0 | 12 | Sludgy (231) | 3437.8, 133.7, -844.7 | 0 | wander 0 | - | 12 | no |
| 0 | 13 | Sludgy (231) | 3106.6, 121.7, -541.1 | 0 | wander 0 | - | 13 | no |
| 0 | 14 | Swamp Tentacle (238) | 3528.1, 113.5, -774.4 | 303 | hide 5 | - | 14 | yes |
| 2 | 33 | Swamp Tentacle (238) | 2950.4, 114.3, -579.8 | 181 | hide 12 | - | 0 | yes |
| 2 | 34 | Swamp Tentacle (238) | 3002.2, 113.7, -527.6 | 114 | hide 12 | - | 1 | yes |
| 2 | 35 | Swamp Tentacle (238) | 3415.9, 113.3, -322.8 | 105 | hide 12 | - | 2 | yes |
| 2 | 36 | Swamp Tentacle (238) | 3479.9, 124.0, -276.0 | 231 | hide 16 | - | 3 | yes |
| 2 | 37 | Swamp Tentacle (238) | 2908.8, 118.6, -305.7 | 75 | hide 12 | 5 | 4 | no |
| 2 | 38 | Swamp Tentacle (238) | 2943.8, 118.6, -307.8 | 246 | hide 12 | 5 | 5 | no |
| 2 | 39 | Swamp Tentacle (238) | 3164.7, 112.4, -728.4 | 294 | hide 20 | 2 | 6 | yes |
| 2 | 40 | Swamp Tentacle (238) | 3150.3, 112.4, -744.9 | 70 | hide 10 | 2 | 7 | yes |
| 2 | 41 | Swamp Tentacle (238) | 2955.7, 116.5, -625.8 | 284 | hide 12 | - | 8 | yes |
| 2 | 42 | Archer (191) | 3242.9, 114.9, -137.0 | 219 | hide 12 | 3 | 9 | yes |
| 2 | 43 | Archer (191) | 3108.8, 114.9, -157.3 | 139 | hide 10 | 3 | 10 | yes |
| 2 | 44 | Archer (191) | 3167.3, 114.9, -133.0 | 178 | hide 10 | 3 | 11 | yes |
| 2 | 45 | Archer (195) | 3156.4, 124.6, -566.1 | 259 | hide 20 | 4 | 12 | yes |
| 2 | 46 | Archer (195) | 3145.1, 124.6, -521.9 | 254 | hide 20 | 4 | 13 | yes |
| 2 | 47 | Archer (191) | 3200.1, 124.4, -432.6 | 187 | hide 25 | - | 14 | yes |
| 2 | 48 | Swamp Tentacle (238) | 3528.1, 113.5, -774.4 | 303 | hide 5 | - | 15 | yes |
| 2 | 49 | Archer (191) | 2953.8, 124.4, -498.4 | 187 | hide 25 | - | 16 | yes |
| 2 | 50 | Sludgy (231) | 3253.0, 119.2, -537.5 | 82 | idle | 1 | 17 | yes |
| 2 | 51 | Sludgy (231) | 3281.2, 119.3, -519.8 | 189 | idle | 1 | 18 | yes |
| 2 | 52 | Sludgy (231) | 3300.9, 119.1, -542.7 | 291 | idle | 1 | 19 | yes |

Sets 1 (18 enemies: set 0 with three more Swamp Crokabeks near (2968, -572)) and 3 (set 2 again, every entity id 20 higher) are never loaded (G3).

#### Pack 753, Brightvale Outskirts

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Dumb Skeleton (226) | 2064.8, 92.3, -538.7 | 345 | hide 10 | - | 0 | yes |
| 0 | 1 | Dumb Skeleton (226) | 2087.4, 92.3, -498.5 | 345 | wander 50 | - | - | yes |
| 0 | 2 | Dumb Skeleton (226) | 2034.6, 92.3, -507.5 | 56 | hide 10 | - | 1 | yes |

Set 2 (two Mountain Crokabeks that follow two Whinnies) is never loaded (G3).

#### Pack 757, Rathbone Family Crypts

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Skeleton Archer (224) | 42.3, -4.8, -45.0 | 95 | hide 20 | - | 67 | yes |
| pack | 1 | Dumb Skeleton (226) | 21.4, 6.9, -67.5 | 17 | hide 20 | - | 68 | yes |
| pack | 2 | Biting Spellbook (134) | 190.5, -4.7, -109.0 | 90 | hide 8 | - | 69 | yes |
| pack | 3 | Biting Spellbook (134) | 190.5, -4.8, -52.3 | 90 | hide 8 | - | 70 | yes |
| pack | 4 | Biting Spellbook (134) | 153.7, 4.2, -155.9 | 137 | hide 8 | - | 71 | yes |
| pack | 5 | Biting Spellbook (134) | 181.3, 4.2, -97.4 | 90 | hide 8 | - | 72 | yes |
| pack | 6 | Biting Spellbook (134) | 181.2, 4.2, -31.3 | 90 | hide 8 | - | 73 | yes |
| pack | 7 | Biting Spellbook (134) | 172.0, 13.0, -60.6 | 90 | hide 8 | - | 74 | yes |
| pack | 8 | Biting Spellbook (134) | 161.9, 13.0, -134.4 | 136 | hide 8 | - | 75 | yes |
| pack | 9 | Biting Spellbook (134) | 172.0, 13.0, -82.0 | 90 | hide 8 | - | 76 | yes |
| pack | 10 | Slorg (229) | 42.0, 2.5, -143.3 | 53 | wander 10 | - | 77 | yes |
| pack | 11 | Slorg (229) | 2.0, 3.1, -244.2 | 53 | wander 10 | - | 78 | yes |
| pack | 12 | Skeleton Fighter (227) | 113.1, 0.8, -106.5 | 319 | hide 10 | 3 | 79 | yes |
| pack | 13 | Skeleton Fighter (227) | 87.6, -3.1, -99.2 | 343 | hide 15 | 3 | 80 | yes |
| pack | 14 | Dumb Skeleton (226) | 28.9, -3.0, -176.6 | 265 | hide 20 | - | 81 | yes |
| pack | 15 | Dumb Skeleton (226) | 49.1, -3.0, -181.3 | 265 | hide 15 | - | 82 | yes |
| pack | 16 | Skeleton Archer (224) | 23.7, -1.1, -217.9 | 305 | hide 20 | - | 83 | yes |
| pack | 17 | Dumb Skeleton (226) | 92.8, -7.1, 95.2 | 0 | hide 20 | - | 84 | yes |
| pack | 18 | Dumb Skeleton (226) | 41.0, -7.1, 102.6 | 0 | hide 20 | - | 85 | yes |
| pack | 19 | Slorg (229) | 79.9, 0.0, 14.0 | 349 | patrol 0 | - | 86 | yes |

#### Pack 772, Brightvale Coast

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 3 | Thug (154) | 2998.7, 113.5, 131.1 | 253 | patrol 2 | 1 | 2 | yes |
| pack | 4 | Bandit (151) | 2829.7, 109.4, 71.9 | 255 | sentry | 1 | 3 | yes |
| pack | 5 | Bandit (151) | 2825.4, 108.2, 60.1 | 263 | sentry | 1 | 4 | yes |
| pack | 6 | Crokabek (136) | 2370.3, 70.5, 138.0 | 251 | hide 5 | 9 | 5 | yes |
| pack | 7 | Crokabek (136) | 2368.3, 70.5, 127.4 | 311 | hide 5 | 9 | 6 | yes |
| pack | 8 | Crokabek (136) | 2355.7, 80.0, 190.3 | 283 | patrol 3 | - | 7 | yes |
| 1 | 9 | Thief (152) | 2190.4, 81.7, 311.6 | 65 | sentry | 5 | - | yes |
| 1 | 10 | Bandit (151) | 2191.5, 81.4, 304.7 | 71 | sentry | 5 | - | yes |
| 1 | 11 | Thief (152) | 2195.0, 81.1, 298.7 | 50 | sentry | 5 | - | yes |
| 1 | 12 | Bandit (151) | 2201.5, 82.3, 296.3 | 37 | sentry | 5 | - | yes |
| 1 | 13 | Thief (152) | 2209.6, 80.3, 295.5 | 6 | sentry | 5 | - | yes |

#### Pack 777, Brightvale Castle

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 6 | Thug (154) | -2.8, 30.1, -80.5 | 180 | idle | 3 | - | yes |
| 2 | 7 | Thug (154) | 12.9, 30.0, -57.8 | 180 | hide 40 | 3 | - | yes |
| 2 | 8 | Thug (154) | 1.3, 30.1, -91.8 | 180 | idle | 3 | - | yes |
| 2 | 9 | Rogue (153) | 5.3, 30.1, -80.5 | 180 | idle | 3 | - | yes |
| 2 | 10 | Rogue (153) | -8.8, 30.1, -69.2 | 180 | idle | 3 | - | yes |

#### Pack 784, lighthouse

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Red Jack (153) | 8.9, 0.0, -6.0 | 340 | idle | - | - | none in pack |

#### Pack 790, Dungeon Ruins

Only one of the two sets is there at a time (part A, A11.1).

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Skeleton Fighter (227) | 2134.6, 49.6, -729.6 | 182 | hide 4 | - | 0 | yes |
| 0 | 1 | Restless Spirit (222) | 2164.2, 49.6, -735.7 | 182 | hide 2 | - | 1 | yes |
| 0 | 2 | Skeleton Fighter (227) | 2197.8, 36.7, -735.4 | 182 | hide 4 | - | - | yes |
| 0 | 3 | Restless Spirit (222) | 2252.5, 49.6, -721.7 | 182 | hide 2 | - | - | yes |
| 0 | 4 | Spirit Sword (141) | 2317.9, 49.6, -719.1 | 182 | hide 4 | - | - | no |
| 1 | 5 | Skeleton Wizard (225) | 2205.3, 66.6, -851.0 | 112 | hide 10 | - | - | yes |
| 1 | 6 | Restless Spirit (222) | 2419.1, 57.2, -936.7 | 2 | patrol 0 | - | - | yes |
| 1 | 7 | Restless Spirit (222) | 2397.5, 57.2, -981.5 | 269 | patrol 1 | - | 0 | yes |
| 1 | 8 | Restless Spirit (222) | 2320.9, 57.2, -999.7 | 315 | patrol 2 | - | - | yes |
| 1 | 9 | Restless Spirit (222) | 2077.8, 57.2, -916.5 | 0 | patrol 3 | - | - | yes |
| 1 | 10 | Restless Spirit (222) | 2354.0, 57.2, -884.7 | 91 | wander 60 | - | - | yes |
| 1 | 11 | Skeleton Archer (224) | 2237.0, 54.4, -941.1 | 270 | patrol 4 | - | - | yes |
| 1 | 12 | Skeleton Archer (224) | 2328.1, 57.2, -904.6 | 44 | hide 12 | - | - | yes |
| 1 | 13 | Skeleton Archer (224) | 2395.1, 57.2, -1023.7 | 269 | hide 16 | - | - | yes |
| 1 | 14 | Skeleton Archer (224) | 2117.5, 57.2, -1001.1 | 0 | sentry | - | 1 | yes |
| 1 | 15 | Skeleton Archer (224) | 2256.2, 57.2, -998.4 | 270 | sentry | - | - | yes |
| 1 | 16 | Skeleton Archer (224) | 2256.2, 57.2, -964.0 | 270 | sentry | - | - | yes |
| 1 | 17 | Skeleton Archer (224) | 2318.6, 57.2, -1019.2 | 31 | sentry | - | 2 | yes |
| 1 | 18 | Skeleton Archer (224) | 2213.3, 65.2, -920.8 | 270 | hide 10 | - | - | yes |
| 1 | 19 | Skeleton Archer (224) | 2245.2, 66.6, -856.3 | 85 | hide 5 | - | 3 | no |
| 1 | 20 | Skeleton Fighter (227) | 2236.8, 54.4, -1020.4 | 270 | patrol 5 | - | 4 | yes |
| 1 | 21 | Skeleton Fighter (227) | 2221.8, 66.6, -856.2 | 85 | hide 6 | - | 5 | yes |
| 1 | 22 | Skeleton Fighter (227) | 2317.9, 57.2, -1013.5 | 31 | hide 6 | - | - | yes |
| 1 | 23 | Dumb Skeleton (226) | 2234.1, 66.6, -847.7 | 96 | hide 6 | - | - | yes |
| 1 | 24 | Dumb Skeleton (226) | 2234.1, 66.6, -862.6 | 58 | hide 6 | - | - | yes |
| 1 | 25 | Dumb Skeleton (226) | 2074.1, 57.2, -861.0 | 0 | hide 6 | - | 6 | yes |
| 1 | 26 | Dumb Skeleton (226) | 2084.3, 57.2, -861.5 | 0 | hide 6 | - | - | yes |

#### Pack 796, Mountain Passage

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 1 | Giant Spyder (236) | 2254.7, 82.4, -386.4 | 134 | patrol 0 | 0 | 13 | yes |
| pack | 2 | Spyder (234) | 2269.6, 82.3, -378.9 | 302 | hide 0 | 0 | - | yes |
| pack | 3 | Spyder (234) | 2271.8, 82.3, -390.5 | 84 | hide 0 | 0 | 14 | yes |
| pack | 4 | Poison Spyder (235) | 2297.5, 78.5, -394.8 | 78 | hide 10 | - | - | yes |
| pack | 5 | Giant Spyder (236) | 2297.5, 78.5, -443.4 | 244 | patrol 1 | 1 | - | yes |
| pack | 6 | Spyder (234) | 2310.0, 78.5, -457.5 | 0 | hide 10 | 1 | - | yes |
| pack | 7 | Giant Spyder (236) | 2499.7, 81.2, -464.4 | 310 | patrol 2 | - | 15 | no |
| pack | 8 | Poison Spyder (235) | 2310.5, 78.5, -475.6 | 0 | hide 10 | - | - | yes |
| pack | 9 | Giant Spyder (236) | 2612.8, 81.5, -379.3 | 244 | sentry | 3 | - | yes |
| pack | 10 | Poison Spyder (235) | 2601.6, 81.5, -395.3 | 0 | hide 10 | 3 | 16 | yes |
| pack | 11 | Giant Spyder (236) | 2831.6, 86.5, -280.2 | 244 | sentry | - | - | yes |
| pack | 12 | Giant Spyder (236) | 2822.5, 88.2, -319.9 | 141 | sentry | - | - | yes |
| pack | 13 | Giant Spyder (236) | 2900.8, 87.7, -412.5 | 34 | sentry | - | 17 | yes |
| pack | 14 | Giant Spyder (236) | 3053.4, 95.7, -589.5 | 162 | sentry | 10 | - | yes |
| pack | 15 | Poison Spyder (235) | 2460.3, 81.2, -474.9 | 0 | hide 15 | - | 18 | yes |
| pack | 16 | Poison Spyder (235) | 2806.3, 84.0, -280.1 | 175 | hide 20 | - | 19 | yes |
| pack | 17 | Poison Spyder (235) | 2906.0, 86.3, -391.8 | 26 | hide 10 | - | - | yes |
| pack | 18 | Poison Spyder (235) | 2905.3, 86.9, -397.6 | 318 | hide 10 | - | - | yes |
| pack | 19 | Poison Spyder (235) | 2855.6, 90.8, -519.4 | 318 | hide 10 | - | - | yes |
| pack | 20 | Poison Spyder (235) | 2950.1, 87.1, -628.0 | 318 | hide 10 | - | 20 | yes |
| pack | 21 | Poison Spyder (235) | 3058.0, 95.7, -598.9 | 192 | hide 10 | 10 | - | yes |
| pack | 22 | Poison Spyder (235) | 3046.3, 95.7, -598.8 | 120 | hide 10 | 10 | - | yes |
| pack | 23 | Spyder (234) | 2452.2, 78.5, -488.6 | 263 | hide 10 | - | - | yes |
| pack | 24 | Spyder (234) | 2506.5, 81.2, -446.1 | 203 | hide 20 | - | 21 | no |
| pack | 25 | Spyder (234) | 2521.0, 78.5, -432.7 | 329 | hide 10 | - | - | yes |
| pack | 26 | Spyder (234) | 2564.3, 80.3, -421.9 | 270 | hide 0 | 2 | - | yes |
| pack | 27 | Spyder (234) | 2575.7, 80.3, -416.6 | 270 | hide 10 | 2 | - | yes |
| pack | 28 | Spyder (234) | 2764.7, 83.0, -439.2 | 270 | hide 10 | - | - | no |
| pack | 29 | Spyder (234) | 2785.8, 83.0, -312.3 | 211 | hide 0 | 4 | 22 | yes |
| pack | 30 | Spyder (234) | 2799.6, 83.5, -302.9 | 301 | hide 10 | 4 | 23 | yes |
| pack | 31 | Spyder (234) | 2848.5, 88.8, -324.9 | 351 | hide 15 | - | - | yes |
| pack | 32 | Spyder (234) | 2893.7, 85.1, -376.2 | 255 | hide 10 | - | - | yes |
| pack | 33 | Spyder (234) | 2824.2, 82.8, -500.5 | 309 | hide 10 | - | 24 | yes |
| pack | 34 | Spyder (234) | 2831.9, 82.8, -502.0 | 6 | hide 10 | - | - | yes |
| pack | 35 | Spyder (234) | 2826.2, 89.0, -324.8 | 13 | hide 10 | - | - | yes |
| pack | 36 | Giant Spyder (236) | 3119.6, 76.3, -721.5 | 13 | patrol 2 | - | - | yes |

#### Pack 800, Cogham Steppes, east

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 5 | Dark Ixi Spearman (161) | 347.0, 258.4, 2267.1 | 177 | wander 15 | - | 0 | yes |
| 3 | 6 | Dark Ixi Archer (158) | 323.0, 258.0, 2309.9 | 235 | patrol 2 | - | 1 | yes |
| 3 | 7 | Dark Ixi Spearman (161) | 290.4, 249.3, 2251.8 | 258 | patrol 3 | - | 2 | yes |
| 4 | 8 | Dark Ixi Spearman (161) | 290.4, 249.3, 2251.8 | 258 | patrol 4 | - | 0 | yes |

#### Pack 809, Cogham Steppes, west

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 3 | Giant Drackonack (145) | -764.4, 202.6, 2462.7 | 137 | wander 100 | - | 0 | yes |
| 4 | 4 | Giant Drackonack (145) | -764.4, 202.6, 2462.7 | 137 | wander 100 | - | 0 | yes |

#### Pack 822, Cogham Steppes

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 17 | Dark Ixi Archer (158) | -465.9, 220.0, 2361.3 | 315 | patrol 11 | 6 | 0 | yes |
| 3 | 18 | Dark Ixi Spearman (161) | -437.5, 210.0, 2313.4 | 62 | sentry | - | 1 | yes |
| 3 | 19 | Dark Ixi Spearman (161) | -402.8, 210.0, 2326.3 | 162 | sentry | - | 2 | yes |
| 3 | 20 | Dark Ixi Archer (158) | -384.7, 210.0, 2314.2 | 288 | wander 32 | - | 3 | yes |
| 3 | 21 | Dark Ixi Archer (158) | -345.1, 235.9, 2433.4 | 307 | sentry | 8 | 4 | yes |
| 3 | 22 | Dark Ixi Spearman (161) | -344.4, 225.0, 2446.2 | 258 | patrol 13 | 8 | 5 | yes |
| 3 | 23 | Dark Ixi Archer (158) | -326.5, 234.8, 2449.7 | 273 | wander 30 | - | - | yes |
| 3 | 24 | Dark Ixi Spearman (161) | -198.4, 229.2, 2203.4 | 310 | idle | - | 6 | yes |
| 3 | 25 | Dark Ixi Spearman (161) | -194.0, 229.7, 2210.9 | 300 | idle | - | 7 | yes |
| 7 | 34 | Dark Ixi Spearman (161) | -573.0, 145.0, 2278.0 | 110 | patrol 16 | 5 | 0 | yes |
| 7 | 35 | Dark Ixi Spearman (161) | -628.7, 150.4, 2327.8 | 264 | sentry | 5 | 1 | yes |
| 7 | 36 | Dark Ixi Spearman (161) | -632.8, 152.9, 2304.5 | 134 | patrol 17 | 5 | 2 | yes |
| 11 | 50 | Dark Ixi Archer (158) | -33.4, 121.8, 1990.3 | 114 | sentry | 1 | 0 | yes |
| 11 | 51 | Dark Ixi Spearman (161) | -75.9, 125.6, 1986.6 | 117 | patrol 27 | - | 1 | yes |
| 11 | 52 | Dark Ixi Spearman (161) | -142.3, 135.0, 2063.0 | 119 | patrol 28 | 2 | 2 | yes |
| 11 | 53 | Dark Ixi Archer (158) | -225.1, 147.1, 2083.2 | 112 | sentry | 2 | 3 | yes |
| 11 | 54 | Dark Ixi Spearman (161) | -220.6, 140.0, 2135.0 | 166 | patrol 29 | 2 | 4 | yes |
| 11 | 55 | Dark Ixi Spearman (161) | -260.9, 140.0, 2162.9 | 131 | patrol 30 | 2 | 5 | yes |
| 11 | 56 | Dark Ixi Archer (158) | -351.6, 115.8, 2203.8 | 55 | patrol 31 | 2 | 6 | yes |
| 11 | 57 | Dark Ixi Archer (158) | -371.3, 120.2, 2250.0 | 152 | sentry | 3 | 7 | yes |
| 11 | 58 | Dark Ixi Spearman (161) | -416.0, 122.5, 2261.3 | 75 | wander 32 | 4 | 8 | yes |
| 11 | 59 | Dark Ixi Archer (158) | -443.4, 129.2, 2224.2 | 33 | sentry | 4 | 9 | yes |
| 12 | 60 | Mountain Crokabek (137) | -476.2, 218.1, 2408.2 | 333 | patrol 34 | - | 0 | yes |
| 12 | 61 | Mountain Crokabek (137) | -529.8, 221.2, 2375.3 | 0 | patrol 35 | - | 1 | yes |
| 12 | 62 | Mountain Crokabek (137) | 4.9, 121.3, 1942.6 | 313 | patrol 37 | - | 2 | yes |
| 12 | 63 | Drackonack (144) | 2394.4, 227.6, -649.1 | 26 | patrol 36 | - | - | yes |

Drackonack 63 stands more than 3,500 from the rest of the pack: nobody ever meets him. Set 13 (set 12 again, ids 64 to 67, paths 38, 39, 41, 40) is never loaded (G3).

#### Pack 837, Cogham Steppes, south

Nobody. The disc has sets with one Ixi Spearman each, but the script never starts to load them.

#### Pack 864, Abandoned Mines

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Drackonack (144) | -411.4, 41.8, 1866.4 | 184 | hide 5 | 2 | 0 | yes |
| 0 | 1 | Drackonack (144) | -409.0, 41.9, 1900.2 | 180 | hide 5 | 2 | 1 | yes |
| 0 | 2 | Drackonack (144) | -436.5, 45.6, 1883.6 | 133 | hide 5 | 2 | 2 | yes |
| 0 | 3 | Drackonack (144) | -253.3, 50.9, 1837.3 | 228 | hide 60 | - | 3 | yes |
| 0 | 4 | Giant Spyder (236) | -320.7, 41.0, 1803.2 | 280 | patrol 0 | - | 4 | yes |
| 0 | 5 | Giant Spyder (236) | -394.2, 38.1, 1739.5 | 37 | patrol 1 | - | 5 | yes |
| 0 | 6 | Drackonack (144) | -1106.1, 49.1, 1890.0 | 40 | hide 5 | 5 | 6 | yes |
| 0 | 7 | Drackonack (144) | -1050.4, 42.2, 1901.6 | 121 | hide 5 | - | 7 | yes |
| 0 | 8 | Drackonack (144) | -1035.9, 31.0, 1972.2 | 77 | hide 5 | - | 8 | yes |
| 0 | 9 | Poison Spyder (235) | -957.6, 41.5, 1742.0 | 123 | sentry | - | 9 | yes |
| 0 | 10 | Poison Spyder (235) | -910.7, 41.5, 1735.0 | 205 | sentry | - | 10 | yes |
| 0 | 11 | Giant Spyder (236) | -913.7, 52.4, 1684.4 | 313 | sentry | - | 11 | yes |
| 0 | 12 | Poison Spyder (235) | -657.2, 59.2, 1683.1 | 236 | hide 80 | - | 12 | yes |
| 0 | 13 | Giant Drackonack (145) | -736.8, 58.3, 1590.9 | 243 | sentry | 3 | 13 | yes |
| 0 | 14 | Giant Drackonack (145) | -817.1, 41.9, 1586.2 | 300 | patrol 3 | 3 | 14 | yes |
| 0 | 15 | Drackonack (144) | -863.0, 33.7, 1786.4 | 9 | hide 15 | 4 | 15 | yes |
| 0 | 16 | Drackonack (144) | -854.8, 33.3, 1798.1 | 116 | hide 15 | 4 | 16 | yes |
| 0 | 17 | Drackonack (144) | -834.1, 33.3, 1798.1 | 203 | hide 15 | 4 | 17 | yes |
| 0 | 18 | Giant Spyder (236) | -1156.5, 42.0, 1910.4 | 283 | patrol 4 | - | 18 | yes |
| 1 | 19 | Dark Ixi Archer (158) | -698.3, 55.4, 1876.1 | 269 | patrol 10 | - | 0 | yes |
| 1 | 20 | Drackonack (144) | -411.4, 41.8, 1866.4 | 184 | hide 5 | 2 | 1 | yes |
| 1 | 21 | Drackonack (144) | -409.0, 41.9, 1900.2 | 180 | hide 5 | 2 | 2 | yes |
| 1 | 22 | Drackonack (144) | -436.5, 45.6, 1883.6 | 133 | hide 5 | 2 | 3 | yes |
| 1 | 23 | Drackonack (144) | -253.3, 50.9, 1837.3 | 228 | hide 100 | - | 4 | yes |
| 1 | 24 | Dark Ixi Archer (158) | -320.7, 41.0, 1803.2 | 280 | patrol 7 | - | 5 | yes |
| 1 | 25 | Dark Ixi Archer (158) | -778.1, 56.5, 1872.6 | 86 | sentry | 6 | 6 | yes |
| 1 | 26 | Dark Ixi Archer (158) | -776.0, 55.4, 1883.7 | 101 | patrol 8 | 6 | 7 | yes |
| 1 | 27 | Dark Ixi Archer (158) | -394.2, 38.1, 1739.5 | 37 | patrol 9 | - | 8 | yes |
| 1 | 28 | Drackonack (144) | -1106.1, 49.1, 1890.0 | 40 | hide 5 | 5 | 9 | yes |
| 1 | 29 | Drackonack (144) | -1050.4, 42.2, 1901.6 | 121 | hide 5 | - | 10 | yes |
| 1 | 30 | Drackonack (144) | -1035.9, 31.0, 1972.2 | 77 | hide 5 | - | 11 | yes |
| 1 | 31 | Dark Ixi Archer (158) | -957.6, 41.5, 1742.0 | 123 | sentry | - | 12 | yes |
| 1 | 32 | Dark Ixi Archer (158) | -910.7, 41.5, 1735.0 | 205 | sentry | - | 13 | yes |
| 1 | 33 | Dark Ixi Archer (158) | -913.7, 52.4, 1684.4 | 313 | sentry | - | 14 | yes |
| 1 | 34 | Drackonack (144) | -729.5, 45.8, 2021.9 | 191 | hide 5 | - | 15 | yes |
| 1 | 35 | Dark Ixi Archer (158) | -657.2, 59.2, 1683.1 | 236 | hide 80 | - | 16 | yes |
| 1 | 36 | Giant Drackonack (145) | -736.8, 58.3, 1590.9 | 243 | sentry | 3 | 17 | yes |
| 1 | 37 | Giant Drackonack (145) | -817.1, 41.9, 1586.2 | 300 | patrol 11 | 3 | 18 | yes |
| 1 | 38 | Drackonack (144) | -863.0, 33.7, 1786.4 | 9 | hide 15 | 4 | 19 | yes |
| 1 | 39 | Drackonack (144) | -854.8, 33.3, 1798.1 | 116 | hide 15 | 4 | 20 | yes |
| 1 | 40 | Drackonack (144) | -834.1, 33.3, 1798.1 | 203 | hide 15 | 4 | 21 | yes |
| 1 | 41 | Dark Ixi Archer (158) | -1156.5, 42.0, 1910.4 | 283 | patrol 12 | - | 22 | yes |

#### Pack 874, Abandoned Mines, cell

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Dark Ixi Archer (158) | -1193.3, 31.6, 1748.9 | 123 | idle | - | - | yes |
| 0 | 1 | Dark Ixi Archer (158) | -1149.3, 35.8, 1838.3 | 123 | idle | - | - | yes |
| 0 | 2 | Dark Ixi Archer (158) | -1190.3, 50.0, 1852.1 | 123 | idle | - | - | yes |
| 1 | 3 | Ixi Archer (156) | -1193.3, 31.6, 1748.9 | 123 | idle | - | - | yes |
| 1 | 4 | Ixi Archer (156) | -1149.3, 35.8, 1838.3 | 123 | idle | - | - | yes |
| 1 | 5 | Ixi Archer (156) | -1190.3, 50.0, 1852.1 | 123 | idle | - | - | yes |

#### Pack 880, Crossroads

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Wizard (214) | 1837.2, 160.1, -1054.3 | 334 | hide 10 | 1 | 0 | yes |
| 0 | 1 | Brute (170) | 1823.2, 161.5, -1024.8 | 248 | sentry | 1 | 1 | yes |
| 0 | 2 | Archer (193) | 1790.0, 161.3, -1096.8 | 350 | hide 1 | 1 | 2 | yes |
| 0 | 4 | Magician (199) | 1765.9, 164.5, -886.9 | 84 | patrol 1 | 2 | 3 | yes |
| 0 | 5 | Archer (194) | 1744.4, 172.2, -929.9 | 287 | wander 40 | 2 | 4 | yes |
| 0 | 6 | Archer (194) | 1729.7, 164.3, -875.7 | 151 | hide 15 | 2 | 5 | yes |
| 1 | 17 | Mountain Crokabek (137) | 1402.1, 225.5, -733.5 | 0 | follow 30 | 10 | - | yes |
| 4 | 21 | Dark Knight (139) | 1353.5, 78.7, -384.8 | 150 | sentry | 5 | 0 | yes |
| 4 | 22 | Dark Knight (139) | 1341.6, 78.7, -391.7 | 150 | sentry | 5 | 1 | yes |
| 4 | 23 | Dark Knight (139) | 1405.6, 78.7, -489.1 | 150 | patrol 9 | - | 2 | yes |

#### Pack 886, Western Brightvale, landing

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1 | Warrior (204) | 1112.4, 82.6, -872.6 | 246 | hide 40 | 1 | 0 | yes |
| 0 | 2 | Warrior (210) | 1104.7, 82.6, -898.1 | 31 | wander 20 | 1 | 1 | yes |
| 0 | 3 | Magician (197) | 1159.1, 82.6, -820.9 | 194 | hide 40 | 1 | 2 | yes |
| 0 | 4 | Grunt (187) | 938.9, 59.9, -994.8 | 49 | wander 20 | 2 | 3 | yes |
| 0 | 5 | Grunt (187) | 894.0, 62.9, -1029.1 | 0 | wander 20 | 2 | 4 | yes |
| 0 | 6 | Wizard (213) | 865.2, 68.9, -994.9 | 0 | wander 20 | 2 | 5 | yes |
| 1 | 9 | Rogue (153) | 1121.2, 83.6, -871.3 | 33 | sentry | 3 | 0 | yes |
| 1 | 10 | Thug (154) | 1105.0, 225.5, -849.4 | 127 | sentry | 3 | 1 | yes |
| 1 | 11 | Thug (154) | 1129.9, 225.5, -889.9 | 341 | hide 0 | 3 | 2 | no |
| 2 | 12 | Bandit (151) | 834.9, 74.7, -965.9 | 203 | hide 30 | 4 | 0 | yes |
| 2 | 13 | Rogue (153) | 794.5, 83.3, -926.8 | 161 | hide 10 | 4 | 1 | yes |
| 4 | 15 | Magician (201) | 992.1, 75.5, -682.1 | 55 | sentry | - | - | yes |
| 5 | 16 | Archer (190) | 1037.4, 60.3, -623.5 | 0 | sentry | - | - | yes |
| 5 | 17 | Archer (190) | 1047.5, 60.3, -624.0 | 0 | sentry | - | - | yes |
| 5 | 18 | Brute (169) | 1039.4, 60.3, -637.8 | 0 | sentry | - | - | yes |

#### Pack 893, Drackon Ridge

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 6 | Drackonack (144) | 963.4, 81.9, 873.6 | 346 | wander 32 | - | 0 | yes |
| 1 | 7 | Drackonack (144) | 597.4, 62.9, 1009.4 | 283 | wander 32 | - | 1 | yes |
| 1 | 8 | Giant Drackonack (145) | 676.0, 62.9, 1005.5 | 283 | wander 60 | - | 2 | yes |
| 1 | 9 | Drackonack (144) | 707.8, 62.9, 1021.9 | 252 | wander 32 | - | 3 | yes |
| 1 | 10 | Giant Drackonack (145) | 928.0, 86.7, 990.7 | 282 | wander 80 | - | 4 | yes |
| 1 | 11 | Drackonack (144) | 924.3, 81.9, 535.2 | 278 | wander 32 | - | 5 | yes |
| 1 | 12 | Drackonack (144) | 904.5, 81.9, 562.7 | 256 | wander 32 | - | 6 | yes |
| 1 | 13 | Giant Drackonack (145) | 929.0, 81.9, 749.1 | 42 | wander 32 | - | 7 | yes |
| 1 | 14 | Drackonack (144) | 939.5, 81.9, 698.0 | 346 | wander 32 | - | 8 | yes |
| 1 | 15 | Drackonack (144) | 408.7, 58.2, 934.9 | 26 | sentry | - | 9 | yes |
| 1 | 16 | Drackonack (144) | 484.1, 93.2, 966.9 | 264 | sentry | - | - | yes |
| 1 | 17 | Giant Drackonack (145) | 455.3, 70.6, 903.1 | 44 | sentry | - | - | yes |
| 1 | 18 | Drackonack (144) | 273.0, 78.6, 952.5 | 132 | sentry | 2 | 10 | yes |
| 1 | 19 | Giant Drackonack (145) | 200.0, 72.5, 977.1 | 187 | hide 10 | - | - | yes |
| 1 | 20 | Giant Drackonack (145) | 202.0, 75.7, 1097.8 | 284 | hide 10 | - | 11 | yes |
| 1 | 21 | Drackonack (144) | 289.7, 68.8, 882.4 | 87 | patrol 5 | - | 12 | yes |
| 1 | 22 | Drackonack (144) | 261.1, 73.2, 946.4 | 201 | patrol 6 | 2 | 13 | yes |
| 1 | 23 | Giant Drackonack (145) | 161.3, 43.3, 1039.8 | 190 | patrol 7 | - | 14 | yes |
| 2 | 24 | Drackonack (144) | 963.4, 81.9, 873.6 | 0 | wander 40 | - | 0 | yes |
| 2 | 25 | Drackonack (144) | 597.4, 62.9, 1009.4 | 283 | wander 32 | - | 1 | yes |
| 2 | 26 | Giant Drackonack (145) | 925.2, 81.9, 971.7 | 282 | patrol 10 | - | 2 | yes |
| 2 | 27 | Giant Drackonack (145) | 928.4, 81.9, 758.0 | 42 | wander 32 | - | 3 | yes |
| 2 | 28 | Drackonack (144) | 904.5, 58.6, 562.7 | 256 | patrol 12 | - | 4 | yes |
| 2 | 29 | Giant Drackonack (145) | 273.0, 81.8, 952.5 | 132 | sentry | 2 | - | yes |
| 2 | 30 | Giant Drackonack (145) | 194.4, 75.7, 1097.8 | 284 | sentry | - | 5 | yes |
| 2 | 31 | Drackonack (144) | 289.7, 68.8, 882.4 | 87 | patrol 14 | - | 6 | yes |
| 2 | 32 | Drackonack (144) | 258.5, 73.8, 946.4 | 166 | patrol 15 | 2 | 7 | yes |
| 3 | 33 | Giant Drackonack (145) | 261.1, 81.8, 946.4 | 201 | wander 40 | - | 0 | yes |
| 3 | 34 | Giant Drackonack (145) | 193.8, 75.9, 1097.4 | 132 | wander 30 | - | 1 | yes |
| 3 | 35 | Giant Drackonack (145) | 471.1, 89.7, 964.3 | 258 | sentry | - | 2 | yes |
| 7 | 42 | Grunt (183) | 963.4, 81.9, 873.6 | 346 | wander 32 | - | - | yes |
| 7 | 43 | Archer (192) | 676.0, 62.9, 1005.5 | 283 | wander 50 | - | - | yes |
| 7 | 44 | Archer (192) | 484.1, 93.2, 966.9 | 264 | sentry | - | - | no |
| 7 | 45 | Archer (192) | 904.5, 81.9, 562.7 | 256 | wander 50 | - | - | yes |
| 7 | 46 | Grunt (183) | 925.2, 81.9, 971.7 | 282 | wander 50 | - | - | yes |
| 7 | 47 | Grunt (183) | 707.8, 62.9, 1021.9 | 252 | wander 50 | - | - | yes |
| 7 | 48 | Grunt (183) | 924.3, 81.9, 535.2 | 278 | wander 32 | - | - | yes |
| 7 | 49 | Brute (172) | 923.6, 81.9, 749.1 | 42 | wander 50 | - | - | yes |
| 7 | 50 | Brute (172) | 939.5, 81.9, 698.0 | 346 | wander 50 | - | - | yes |
| 7 | 51 | Brute (172) | 408.7, 68.8, 934.9 | 26 | sentry | - | - | yes |
| 7 | 52 | Brute (172) | 289.7, 68.8, 882.4 | 87 | sentry | - | - | yes |
| 7 | 53 | Grunt (183) | 261.1, 81.8, 946.4 | 201 | sentry | - | - | no |
| 7 | 54 | Grunt (183) | 455.3, 70.6, 903.1 | 44 | sentry | - | - | no |
| 7 | 55 | Brute (172) | 273.0, 81.8, 952.5 | 132 | sentry | - | - | yes |
| 7 | 56 | Grunt (183) | 200.0, 72.5, 977.1 | 187 | sentry | - | - | no |
| 7 | 57 | Grunt (183) | 206.8, 75.7, 1097.8 | 284 | sentry | - | - | no |

#### Pack 906, Old Mine

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Dumb Skeleton (226) | 332.5, 73.9, 815.0 | 2 | wander 32 | - | - | yes |
| pack | 1 | Dumb Skeleton (226) | 339.4, 73.9, 739.0 | 2 | hide 20 | - | 0 | yes |
| pack | 2 | Skeleton Fighter (227) | 300.1, 73.9, 767.5 | 82 | hide 0 | - | - | yes |
| pack | 3 | Skeleton Fighter (227) | 311.5, 73.9, 701.3 | 72 | hide 20 | - | - | yes |
| pack | 4 | Skeleton Fighter (227) | 239.5, 73.9, 699.5 | 85 | wander 32 | - | 1 | yes |
| pack | 5 | Dumb Skeleton (226) | 223.0, 73.9, 805.4 | 90 | hide 20 | - | 2 | yes |
| pack | 6 | Dumb Skeleton (226) | 211.3, 43.2, 716.0 | 159 | wander 32 | - | - | yes |
| pack | 7 | Skeleton Fighter (227) | 229.7, 43.2, 755.2 | 172 | hide 20 | - | - | yes |
| pack | 8 | Skeleton Archer (224) | 237.1, 43.2, 801.7 | 272 | wander 20 | - | 3 | yes |
| pack | 9 | Dumb Skeleton (226) | 320.9, 43.2, 805.3 | 282 | hide 20 | - | - | yes |
| pack | 10 | Dumb Skeleton (226) | 353.3, 43.2, 809.0 | 265 | hide 20 | - | - | yes |
| pack | 11 | Skeleton Fighter (227) | 343.8, 43.2, 761.9 | 359 | wander 20 | - | 4 | yes |
| pack | 12 | Skeleton Archer (224) | 325.6, 43.2, 714.9 | 86 | wander 32 | - | - | yes |
| pack | 13 | Skeleton Fighter (227) | 288.9, 43.2, 758.3 | 104 | hide 15 | - | - | yes |
| pack | 14 | Skeleton Archer (224) | 263.6, 43.2, 692.6 | 317 | wander 20 | - | - | yes |
| pack | 15 | Skeleton Wizard (225) | 300.8, 43.2, 680.9 | 285 | sentry | - | 5 | yes |
| pack | 16 | Skeleton Wizard (225) | 390.5, 43.2, 808.9 | 268 | sentry | - | - | yes |
| pack | 17 | Skeleton Wizard (225) | 284.1, 43.2, 775.0 | 172 | sentry | - | - | yes |

#### Pack 909, Ellis Family Farm

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 17 | Grunt (184) | -1820.8, 49.4, 1163.1 | 80 | wander 0 | 1 | - | none in pack |
| 3 | 18 | Grunt (184) | -1817.1, 49.4, 1205.2 | 80 | wander 0 | 1 | - | none in pack |
| 3 | 19 | Brute (173) | -1823.3, 49.4, 1192.2 | 89 | wander 0 | 1 | - | yes |
| 3 | 20 | Archer (192) | -1937.3, 49.4, 1302.3 | 89 | wander 0 | 2 | - | none in pack |
| 3 | 21 | Archer (190) | -1950.2, 49.4, 1328.0 | 178 | wander 0 | 2 | - | none in pack |
| 3 | 22 | Archer (195) | -1971.6, 49.4, 1302.3 | 89 | wander 0 | 2 | - | none in pack |
| 3 | 23 | Wizard (211) | -2039.3, 49.4, 1007.0 | 4 | wander 30 | 3 | - | none in pack |
| 3 | 24, 25, 26, 27 | Grunt (183) | none | - | reserved | - | - | - |

#### Pack 934, Farm Road, the farms

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 7 | 21 | Artillery (163) | -1183.5, 78.6, 1188.7 | 50 | hide 100 | 1 | - | yes |
| 7 | 22 | Wizard (211) | -1144.6, 54.8, 1150.6 | 0 | wander 0 | - | - | no |
| 7 | 27 | Grunt (186) | -961.4, 54.8, 1150.3 | 0 | hide 16 | - | - | yes |
| 7 | 28 | Grunt (186) | -1189.5, 46.1, 1400.7 | 160 | hide 16 | - | - | no |
| 7 | 29 | Grunt (186) | -1477.2, 42.7, 1253.2 | 160 | hide 16 | - | - | no |
| 7 | 30 | Archer (194) | -1123.5, 59.4, 973.4 | 0 | hide 16 | - | - | no |
| 7 | 31 | Grunt (186) | -1344.9, 42.3, 1056.5 | 0 | hide 16 | - | - | no |
| 8 | 32 | Thief (152) | -1263.0, 74.2, 1208.6 | 291 | hide 30 | 1 | 0 | yes |
| 8 | 33 | Bandit (151) | -1268.0, 74.2, 1231.9 | 124 | hide 10 | 1 | 1 | yes |
| 8 | 34 | Thief (152) | -961.4, 54.8, 1198.0 | 0 | hide 20 | - | 2 | yes |
| 8 | 35 | Thief (152) | -1300.6, 45.3, 1385.9 | 249 | hide 30 | - | 3 | yes |
| 8 | 36 | Thief (152) | -1468.7, 42.7, 1254.3 | 153 | hide 30 | - | 4 | yes |
| 8 | 37 | Bandit (151) | -1117.4, 65.4, 968.8 | 304 | hide 20 | - | 5 | yes |
| 8 | 38 | Bandit (151) | -1342.9, 42.3, 1055.6 | 30 | hide 20 | 2 | 6 | yes |
| 8 | 39 | Bandit (151) | -1342.9, 42.3, 1081.2 | 198 | hide 20 | 2 | 7 | yes |
| 7 | 23, 24, 25, 26 | Grunt (183) | none | - | reserved | - | - | - |

#### Pack 956, Illusen's Glade

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 9 | 30 | Warrior (209) | -285.3, 101.1, -783.2 | 270 | wander 50 | - | 0 | yes |
| 9 | 31 | Warrior (209) | -700.6, 63.0, -780.0 | 2 | wander 50 | 1 | 1 | no |
| 9 | 32 | Warrior (209) | -689.1, 125.0, -711.0 | 270 | patrol 4 | - | 2 | yes |
| 9 | 33 | Warrior (209) | -573.0, 71.0, -700.0 | 172 | patrol 4 | - | 3 | yes |
| 9 | 34 | Warrior (204) | -704.0, 83.0, -484.0 | 270 | patrol 4 | - | 4 | yes |
| 9 | 35 | Warrior (204) | -689.1, 71.0, -711.0 | 270 | patrol 4 | - | 5 | yes |
| 9 | 36 | Warrior (204) | -675.0, 40.0, -484.0 | 270 | patrol 4 | - | 6 | yes |
| 9 | 37 | Wizard (216) | -663.1, 100.0, -603.0 | 270 | patrol 4 | - | 7 | no |
| 9 | 38 | Wizard (216) | -744.0, 77.0, -645.0 | 304 | sentry | 1 | 8 | no |
| 9 | 39 | Wizard (216) | -788.3, 113.8, -742.9 | 304 | wander 50 | 1 | 9 | yes |
| 9 | 40 | Wizard (216) | -642.8, 55.9, -664.5 | 80 | wander 50 | 1 | 10 | yes |
| 9 | 41 | Wizard (213) | -663.1, 100.0, -603.0 | 270 | patrol 4 | - | 11 | no |
| 9 | 42 | Wizard (213) | -152.9, 113.8, -697.4 | 304 | wander 50 | - | 12 | yes |
| 9 | 43 | Wizard (213) | -640.0, 62.8, -538.0 | 152 | wander 50 | - | 13 | yes |
| 9 | 44 | Wizard (213) | -589.6, 48.0, -877.0 | 152 | hide 30 | - | 14 | yes |

#### Pack 986, Black Keep

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Warrior (208) | 1022.1, 272.0, 231.9 | 54 | hide 20 | - | 0 | yes |
| 0 | 1 | Warrior (204) | 1010.4, 273.4, 247.6 | 54 | hide 20 | - | 1 | yes |
| 0 | 2 | Warrior (205) | 1031.6, 272.4, 264.7 | 54 | hide 20 | - | 2 | yes |
| 0 | 3 | Warrior (208) | 1037.7, 272.1, 212.2 | 325 | hide 20 | - | 3 | yes |
| 0 | 4 | Dark Knight (139) | 1021.4, 258.1, 280.6 | 28 | patrol 0 | - | 4 | yes |
| 0 | 5 | Warrior (206) | 1058.6, 208.7, 249.8 | 141 | hide 15 | - | 5 | yes |
| 0 | 6 | Warrior (206) | 1017.5, 180.1, 250.5 | 323 | sentry | - | 6 | yes |
| 0 | 7 | Dark Knight (139) | 1053.0, 180.6, 204.6 | 207 | sentry | - | 7 | yes |
| 0 | 8 | Warrior (208) | 897.8, 121.4, 52.4 | 105 | sentry | 1 | 8 | yes |
| 0 | 9 | Magician (200) | 885.5, 121.4, 39.5 | 54 | hide 1 | 1 | 9 | no |
| 0 | 10 | Warrior (205) | 900.0, 121.4, 42.2 | 54 | hide 10 | 1 | 10 | yes |
| 0 | 11 | Warrior (204) | 934.7, 105.7, 40.8 | 190 | sentry | 2 | 11 | yes |
| 0 | 12 | Warrior (205) | 918.2, 105.4, 31.6 | 116 | sentry | 2 | 12 | yes |
| 0 | 13 | Magician (199) | 914.6, 104.9, 54.5 | 151 | sentry | 2 | 13 | yes |
| 0 | 14 | Dark Knight (139) | 1079.5, 125.3, 167.6 | 296 | patrol 2 | - | 14 | yes |
| 0 | 15 | Dark Knight (139) | 1043.7, 110.2, 126.9 | 296 | patrol 3 | - | 15 | yes |
| 0 | 16 | Dark Knight (139) | 897.5, 101.9, 89.4 | 175 | wander 40 | - | 16 | yes |
| 0 | 17 | Warrior (206) | 942.3, 145.3, 240.7 | 268 | sentry | - | 17 | yes |
| 0 | 18 | Magician (202) | 903.4, 106.0, 26.4 | 342 | sentry | - | 18 | yes |
| 0 | 19 | Magician (199) | 941.9, 128.5, -54.0 | 93 | sentry | - | 19 | yes |
| 0 | 20 | Dark Knight (139) | 1041.0, 105.2, 93.3 | 273 | wander 40 | - | 20 | yes |
| 0 | 21 | Dark Knight (139) | 984.5, 101.5, 4.5 | 125 | sentry | - | 21 | yes |
| 0 | 22 | Dark Knight (139) | 1075.4, 101.5, 85.0 | 175 | patrol 4 | - | 22 | yes |
| 0 | 23 | Dark Knight (139) | 981.6, 101.5, 18.4 | 357 | patrol 5 | - | 23 | yes |
| 0 | 24 | Warrior (205) | 869.3, 135.4, 68.2 | 147 | wander 16 | - | 24 | yes |
| 0 | 25 | Warrior (209) | 1074.4, 208.7, 227.8 | 323 | hide 15 | - | 25 | no |
| 0 | 26 | Dark Knight (139) | 1054.0, 181.0, 232.1 | 55 | sentry | - | 26 | yes |

#### Pack 990, Black Keep Dungeon

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 1 | Restless Spirit (222) | -102.1, 10.0, -72.4 | 0 | hide 10 | - | 7 | yes |
| pack | 2 | Restless Spirit (222) | 99.7, 10.0, 22.9 | 294 | hide 10 | - | - | yes |
| pack | 3 | Restless Spirit (222) | 118.8, 10.0, -59.6 | 65 | hide 10 | 10 | - | yes |
| pack | 4 | Restless Spirit (222) | 112.9, 10.0, -65.4 | 56 | hide 10 | 10 | - | yes |
| pack | 5 | Dumb Skeleton (226) | -127.5, 10.3, 24.6 | 31 | wander 20 | 15 | - | yes |
| pack | 6 | Dumb Skeleton (226) | -119.6, 10.0, 21.5 | 63 | sentry | 15 | - | yes |
| pack | 7 | Skeleton Archer (224) | -116.2, 10.3, 31.8 | 77 | hide 10 | 15 | 8 | yes |
| pack | 8 | Skeleton Archer (224) | -109.7, 10.3, 23.2 | 77 | hide 10 | 15 | - | yes |
| pack | 9 | Giant Slorg (230) | -90.0, -0.1, 52.3 | 131 | wander 20 | - | - | yes |
| pack | 10 | Slorg (229) | -51.4, -0.1, 63.9 | 49 | wander 20 | - | 9 | yes |
| pack | 11 | Slorg (229) | 70.9, -0.1, 58.9 | 301 | wander 20 | - | - | yes |
| pack | 12 | Slorg (229) | 110.1, -0.1, 43.8 | 301 | hide 10 | - | - | yes |
| pack | 13 | Slorg (229) | 110.1, -0.1, -39.4 | 2 | hide 10 | - | 10 | yes |
| pack | 14 | Giant Slorg (230) | 100.6, -0.1, -103.7 | 2 | wander 20 | - | - | yes |
| pack | 15 | Slorg (229) | -4.2, -0.1, -103.7 | 180 | hide 10 | - | 11 | yes |
| pack | 16 | Dumb Skeleton (226) | 35.7, 3.0, -65.5 | 227 | wander 20 | - | 12 | yes |
| pack | 17 | Dumb Skeleton (226) | 45.0, 4.4, -34.4 | 176 | hide 10 | - | - | yes |
| pack | 18 | Skeleton Archer (224) | 34.4, 6.7, -1.8 | 145 | hide 10 | - | - | yes |
| pack | 19 | Skeleton Archer (224) | 18.6, 8.6, -31.1 | 239 | hide 10 | 20 | 13 | yes |
| pack | 20 | Dumb Skeleton (226) | 1.4, 8.6, -36.8 | 210 | hide 10 | 20 | - | yes |
| pack | 21 | Dumb Skeleton (226) | -7.0, 8.6, -40.8 | 210 | hide 10 | 20 | - | yes |
| pack | 22 | Skeleton Archer (224) | -7.0, 8.6, -31.1 | 192 | hide 10 | 20 | 14 | yes |
| pack | 23 | Skeleton Wizard (225) | 0.3, 8.6, -20.5 | 187 | hide 10 | 20 | - | yes |

#### Pack 991, Market Town

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 8 | 21 | Magician (200) | 1179.6, 58.4, -457.8 | 59 | hide 40 | 1 | 0 | no |
| 8 | 22 | Dark Knight (139) | 1188.5, 45.8, -451.3 | 59 | patrol 9 | 1 | 1 | yes |
| 8 | 23 | Dark Knight (139) | 1159.7, 45.8, -394.6 | 153 | patrol 10 | 2 | 2 | yes |
| 8 | 24 | Dark Knight (139) | 1210.9, 52.1, -368.7 | 63 | patrol 11 | 2 | 3 | yes |
| 8 | 25 | Magician (202) | 1203.9, 65.0, -344.3 | 59 | sentry | 3 | 4 | yes |
| 8 | 26 | Magician (197) | 1184.0, 66.0, -311.0 | 59 | sentry | 3 | 5 | no |
| 8 | 27 | Dark Knight (139) | 1231.7, 52.1, -323.5 | 63 | patrol 12 | 3 | 6 | yes |
| 8 | 28 | Magician (200) | 1273.5, 64.8, -339.4 | 336 | sentry | - | 7 | yes |
| 8 | 29 | Dark Knight (139) | 1166.5, 57.8, -252.8 | 243 | patrol 13 | 6 | 8 | yes |
| 8 | 30 | Magician (198) | 1151.1, 75.4, -241.0 | 157 | sentry | 6 | 9 | yes |
| 8 | 31 | Magician (199) | 1102.1, 75.4, -291.2 | 63 | sentry | 7 | 10 | yes |
| 8 | 32 | Dark Knight (139) | 1100.4, 63.6, -268.9 | 333 | patrol 14 | 7 | 11 | yes |
| 8 | 33 | Magician (201) | 1280.0, 64.0, -279.2 | 243 | sentry | 8 | 12 | yes |
| 8 | 34 | Dark Knight (139) | 1239.4, 52.1, -299.9 | 153 | sentry | 8 | 13 | yes |
| 8 | 35 | Magician (202) | 1324.6, 84.8, -164.1 | 243 | sentry | 9 | 14 | yes |
| 8 | 36 | Dark Knight (139) | 1286.6, 72.7, -192.3 | 63 | patrol 15 | 9 | 15 | yes |
| 8 | 37 | Dark Knight (139) | 1231.3, 48.7, -219.9 | 243 | patrol 16 | 10 | 16 | yes |
| 8 | 38 | Dark Knight (139) | 1187.4, 78.2, -126.7 | 153 | patrol 17 | 11 | 17 | yes |
| 8 | 39 | Dark Knight (139) | 1163.0, 78.2, -144.3 | 153 | patrol 18 | 11 | 18 | yes |

#### Pack 1023, Meridell Village

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 8 | Wizard (216) | 122.1, 27.5, 404.7 | 272 | hide 100 | - | - | yes |
| 3 | 9 | Wizard (216) | -46.4, 27.5, 770.2 | 272 | hide 100 | - | - | yes |
| 3 | 10 | Wizard (216) | 369.4, 27.5, 590.2 | 272 | hide 100 | - | - | yes |
| 3 | 11 | Wizard (216) | 357.9, 27.5, 749.4 | 272 | hide 100 | - | - | yes |
| 3 | 12 | Wizard (216) | 253.0, 27.5, 829.4 | 272 | hide 100 | - | - | yes |
| 3 | 13 | Wizard (216) | 96.8, 27.5, 806.0 | 272 | hide 100 | - | - | yes |
| 3 | 14 | Wizard (216) | -111.1, 27.5, 664.1 | 272 | hide 100 | - | - | yes |
| 3 | 15 | Wizard (216) | -21.2, 27.5, 514.1 | 272 | hide 100 | - | - | yes |
| 3 | 16 | Wizard (216) | 18.6, 27.5, 387.8 | 272 | hide 100 | - | - | yes |
| 3 | 17 | Wizard (216) | 257.0, 27.5, 428.0 | 272 | hide 100 | - | - | yes |
| 3 | 18 | Wizard (216) | -46.6, 27.5, 608.0 | 272 | hide 100 | - | - | yes |
| 4 | 19 | Brute (170) | -101.8, 27.5, 528.6 | 346 | hide 100 | - | - | yes |
| 4 | 20 | Brute (170) | 376.4, 27.5, 651.8 | 319 | hide 100 | - | - | yes |
| 4 | 21 | Brute (170) | 292.0, 27.5, 790.7 | 353 | hide 100 | - | - | yes |
| 4 | 22 | Brute (170) | 26.4, 27.5, 425.6 | 267 | hide 100 | - | - | yes |
| 4 | 23 | Brute (170) | 346.3, 27.5, 418.1 | 267 | hide 100 | - | - | yes |
| 4 | 24 | Brute (170) | -21.4, 27.5, 658.1 | 0 | hide 100 | - | - | yes |
| 4 | 25 | Brute (170) | 350.4, 27.5, 536.5 | 162 | hide 100 | - | - | yes |
| 4 | 26 | Brute (170) | 53.4, 27.5, 782.6 | 281 | hide 100 | - | - | yes |
| 4 | 27 | Brute (170) | -120.0, 28.6, 727.0 | 118 | hide 100 | - | - | yes |
| 4 | 28 | Brute (170) | 302.6, 32.6, 861.6 | 281 | hide 100 | - | - | yes |
| 4 | 29 | Brute (170) | 182.1, 27.5, 424.9 | 272 | hide 100 | - | - | yes |
| 5 | 30 | Dark Knight (139) | 65.7, 111.2, 607.7 | 271 | idle | - | - | no |

#### Pack 1056, Castle Courtyard

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 6 | 30 | Grunt (184) | 222.0, 21.3, 528.7 | 11 | wander 0 | - | - | no |
| 6 | 31 | Grunt (183) | 157.6, 21.0, 551.0 | 11 | wander 0 | - | - | no |
| 6 | 32 | Grunt (186) | 168.1, 21.3, 384.7 | 11 | wander 0 | - | - | no |
| 6 | 33 | Grunt (184) | 171.7, 20.9, 674.8 | 11 | wander 0 | - | - | no |
| 6 | 34 | Archer (190) | 244.8, 21.0, 706.0 | 96 | wander 0 | - | - | no |
| 6 | 35 | Archer (196) | 244.1, 20.9, 374.1 | 168 | wander 0 | - | - | no |
| 6 | 36 | Archer (195) | 52.5, 23.0, 380.0 | 83 | wander 0 | - | - | no |
| 6 | 37 | Archer (192) | 168.7, 20.9, 452.3 | 196 | wander 0 | - | - | no |

#### Pack 1066, Meridell Outskirts

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 7 | Brute (170) | -622.8, 45.8, 411.5 | 343 | hide 45 | 1 | 0 | yes |
| 2 | 8 | Magician (199) | -624.6, 43.7, 487.1 | 204 | hide 20 | 1 | 1 | yes |
| 2 | 9 | Archer (194) | -625.9, 57.4, 635.2 | 8 | wander 100 | 2 | 2 | yes |
| 2 | 10 | Artillery (162) | -576.5, 57.4, 707.6 | 161 | wander 100 | 2 | 3 | yes |
| 2 | 11 | Magician (199) | -652.0, 57.4, 665.4 | 161 | wander 100 | 2 | 4 | yes |
| 2 | 12 | Artillery (163) | -723.8, 78.6, 799.3 | 151 | hide 100 | 3 | 5 | yes |
| 2 | 13 | Magician (201) | -771.7, 57.4, 811.7 | 161 | wander 100 | 3 | 6 | yes |
| 2 | 14 | Artillery (163) | -757.2, 35.3, 982.1 | 242 | hide 200 | 4 | 7 | yes |
| 2 | 15 | Artillery (163) | -761.2, 35.3, 990.0 | 242 | wander 0 | 4 | 8 | yes |

#### Pack 1074, Haunted Tombs

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 2 | Dumb Skeleton (226) | 614.6, -42.2, 203.2 | 220 | hide 15 | 1 | 3 | yes |
| pack | 3 | Dumb Skeleton (226) | 599.1, -42.2, 221.4 | 176 | hide 15 | 1 | 4 | yes |
| pack | 4 | Dumb Skeleton (226) | 629.8, -42.2, 182.8 | 255 | hide 15 | 1 | 5 | yes |
| pack | 5 | Skeleton Fighter (227) | 688.1, -38.8, 306.9 | 220 | wander 40 | - | 6 | yes |
| pack | 6 | Dumb Skeleton (226) | 795.0, -34.1, 278.8 | 224 | hide 15 | - | 7 | yes |
| pack | 7 | Dumb Skeleton (226) | 770.2, -34.1, 384.4 | 224 | wander 10 | 8 | 8 | yes |
| pack | 8 | Skeleton Fighter (227) | 389.3, -26.4, 365.4 | 128 | hide 10 | - | 9 | yes |
| pack | 9 | Dumb Skeleton (226) | 475.3, -39.5, 300.1 | 41 | patrol 0 | - | 10 | yes |
| pack | 10 | Skeleton Fighter (227) | 678.4, -30.3, 404.8 | 131 | patrol 1 | - | 11 | yes |
| pack | 11 | Dumb Skeleton (226) | 607.2, -39.5, 450.9 | 98 | follow 5 | 0 | 12 | yes |
| pack | 12 | Dumb Skeleton (226) | 538.9, -35.4, 406.1 | 71 | follow 10 | 0 | 13 | yes |
| pack | 13 | Dumb Skeleton (226) | 734.4, -26.1, 346.4 | 45 | hide 1 | 8 | 14 | yes |
| 0 | 0 | Skeleton Wizard (225) | 595.3, -39.5, 313.9 | 141 | sentry | - | - | yes |
| 1 | 1 | Skeleton Wizard (225) | 595.3, -39.5, 313.9 | 140 | sentry | - | 0 | yes |
| pack | 14, 15, 16, 17, 20, 21 | Dumb Skeleton (226) | none | - | reserved | - | - | - |
| pack | 18, 19 | Skeleton Fighter (227) | none | - | reserved | - | - | - |

#### Pack 1078, Oubliette

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Dumb Skeleton (226) | -529.3, 0.9, -435.6 | 87 | hide 20 | - | - | yes |
| pack | 1 | Dumb Skeleton (226) | -336.4, 0.9, -741.1 | 232 | hide 20 | - | - | yes |
| pack | 2 | Dumb Skeleton (226) | -266.6, 0.9, -640.4 | 87 | hide 20 | - | - | no |
| pack | 3 | Dumb Skeleton (226) | -482.9, 0.9, -404.1 | 181 | wander 50 | - | 17 | yes |
| pack | 4 | Dumb Skeleton (226) | -482.9, 0.9, -462.7 | 1 | wander 50 | - | 18 | yes |
| pack | 5 | Dumb Skeleton (226) | -637.5, 0.9, -449.9 | 87 | wander 50 | - | 19 | yes |
| pack | 6 | Dumb Skeleton (226) | -637.5, 0.9, -490.7 | 87 | wander 50 | - | 20 | yes |
| pack | 7 | Dumb Skeleton (226) | -567.9, 0.9, -502.5 | 272 | wander 50 | - | 21 | yes |
| pack | 8 | Dumb Skeleton (226) | -630.3, 0.9, -611.9 | 87 | wander 50 | - | 22 | yes |
| pack | 9 | Dumb Skeleton (226) | -630.3, 0.9, -654.9 | 87 | wander 50 | - | 23 | yes |
| pack | 10 | Dumb Skeleton (226) | -567.2, 0.9, -667.7 | 307 | wander 50 | - | 24 | yes |
| pack | 11 | Dumb Skeleton (226) | -513.2, 0.9, -728.9 | 95 | wander 50 | - | 25 | yes |
| pack | 12 | Dumb Skeleton (226) | -494.3, 0.9, -605.9 | 133 | wander 50 | - | 26 | yes |
| pack | 13 | Dumb Skeleton (226) | -534.9, 0.9, -721.1 | 307 | wander 50 | - | 27 | yes |
| pack | 14 | Dumb Skeleton (226) | -552.0, 0.9, -735.9 | 121 | wander 50 | - | - | yes |
| pack | 15 | Skeleton Archer (224) | -597.2, 0.9, -410.5 | 176 | wander 50 | - | 28 | yes |
| pack | 16 | Skeleton Archer (224) | -566.4, 0.9, -611.9 | 268 | wander 50 | - | 29 | yes |
| pack | 17 | Skeleton Archer (224) | -436.6, 12.6, -530.0 | 245 | wander 50 | - | 30 | yes |
| pack | 18 | Skeleton Archer (224) | -435.0, 12.6, -537.8 | 299 | wander 50 | - | 31 | yes |
| pack | 19 | Skeleton Archer (224) | -192.1, 3.7, -519.4 | 280 | wander 50 | 3 | 32 | yes |
| pack | 20 | Skeleton Archer (224) | -196.9, 3.7, -455.2 | 280 | hide 10 | 3 | 33 | yes |
| pack | 21 | Skeleton Archer (224) | -227.4, 3.7, -529.6 | 280 | wander 50 | 3 | 34 | yes |
| pack | 22 | Skeleton Archer (224) | -600.9, 0.9, -794.8 | 2 | wander 50 | - | 35 | yes |
| pack | 23 | Dumb Skeleton (226) | -505.7, 0.9, -758.2 | 91 | wander 50 | - | - | no |
| pack | 24 | Dumb Skeleton (226) | -400.9, 0.9, -797.9 | 0 | wander 50 | - | - | yes |
| pack | 25 | Dumb Skeleton (226) | -400.9, 0.9, -781.3 | 0 | wander 50 | - | - | yes |
| pack | 26 | Dumb Skeleton (226) | -330.0, 12.6, -510.7 | 245 | wander 50 | - | - | yes |
| pack | 27 | Dumb Skeleton (226) | -277.5, 0.9, -486.7 | 0 | wander 50 | - | - | yes |
| pack | 28 | Dumb Skeleton (226) | -190.3, 3.7, -479.7 | 280 | wander 50 | - | - | no |
| pack | 29 | Dumb Skeleton (226) | -357.7, 0.9, -699.5 | 271 | wander 50 | - | - | yes |
| pack | 30 | Dumb Skeleton (226) | -505.1, 0.9, -680.1 | 0 | wander 50 | - | - | no |

#### Pack 1080, Ruined Caves

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 7 | Spyder (234) | -277.5, 6.6, -106.8 | 107 | hide 10 | - | 21 | yes |
| pack | 8 | Spyder (234) | -229.9, 6.0, -86.5 | 42 | hide 12 | - | 22 | yes |
| pack | 9 | Spyder (234) | -157.1, 7.8, -18.4 | 16 | hide 12 | - | 23 | yes |
| pack | 10 | Spyder (234) | -163.3, 6.8, 3.2 | 16 | hide 15 | - | 24 | yes |
| pack | 11 | Spyder (234) | -157.4, 0.0, 87.7 | 185 | wander 50 | - | 25 | yes |
| pack | 12 | Giant Spyder (236) | -157.4, 0.0, 34.6 | 21 | wander 15 | - | 26 | yes |
| pack | 13 | Giant Spyder (236) | 91.3, -8.0, 71.8 | 220 | sentry | - | 27 | yes |
| pack | 14 | Poison Spyder (235) | -4.7, 6.0, 30.2 | 273 | hide 15 | - | 28 | yes |
| pack | 15 | Poison Spyder (235) | 34.0, 3.0, 81.5 | 195 | wander 50 | - | 29 | yes |
| pack | 16 | Poison Spyder (235) | 33.9, 6.3, 127.1 | 195 | hide 15 | - | 30 | yes |
| pack | 17 | Poison Spyder (235) | -216.0, 8.0, -127.0 | 19 | idle | - | 31 | yes |
| pack | 18 | Poison Spyder (235) | -244.4, 10.7, -127.2 | 77 | hide 10 | - | 32 | yes |
| pack | 19 | Spyder (234) | 144.0, 5.9, 133.3 | 334 | hide 10 | - | 33 | yes |
| pack | 20 | Spyder (234) | 127.7, 0.0, 150.0 | 287 | patrol 0 | - | 34 | yes |
| pack | 21 | Spyder (234) | 174.7, 0.0, 57.5 | 30 | idle | - | 35 | yes |
| pack | 22 | Giant Spyder (236) | 198.7, 7.0, 129.7 | 124 | idle | - | 36 | yes |
| pack | 23 | Skull Spirit (228) | -285.1, -8.2, 69.6 | 263 | hide 10 | - | 37 | yes |
| pack | 24 | Poison Spyder (235) | -241.6, 10.1, -123.6 | 70 | hide 10 | - | 38 | yes |
| pack | 25 | Poison Spyder (235) | -295.8, 6.5, -135.7 | 313 | hide 10 | - | 39 | yes |
| pack | 26 | Poison Spyder (235) | -344.7, 8.4, -120.1 | 226 | hide 10 | - | 40 | yes |
| pack | 27 | Poison Spyder (235) | -428.7, 6.6, -128.0 | 263 | wander 20 | 5 | 41 | yes |
| pack | 28 | Spyder (234) | -415.8, 6.0, -139.5 | 107 | hide 10 | 5 | 42 | yes |
| pack | 29 | Giant Spyder (236) | -375.0, 6.6, -146.0 | 12 | sentry | 6 | 43 | yes |
| pack | 30 | Poison Spyder (235) | -385.7, 10.6, -150.7 | 85 | hide 5 | 6 | 44 | yes |
| pack | 31 | Poison Spyder (235) | -364.6, 10.6, -150.2 | 271 | hide 5 | 6 | 45 | yes |
| pack | 32 | Restless Spirit (222) | -538.8, 0.0, -43.3 | 0 | patrol 2 | - | 46 | yes |
| pack | 33 | Skull Spirit (228) | -657.1, 13.4, 72.9 | 271 | patrol 3 | - | 47 | yes |
| pack | 34 | Skull Spirit (228) | -520.0, 13.4, 149.5 | 271 | hide 20 | - | 48 | yes |
| pack | 35 | Skull Spirit (228) | -520.0, 13.4, 149.5 | 271 | hide 20 | - | 49 | yes |
| pack | 36 | Skull Spirit (228) | -520.0, 13.4, 149.5 | 271 | hide 20 | - | 50 | yes |
| pack | 37 | Skull Spirit (228) | -520.0, 13.4, 149.5 | 271 | hide 20 | - | 51 | yes |
| pack | 38 | Restless Spirit (222) | -435.3, 0.2, -56.3 | 235 | hide 15 | - | 52 | yes |
| pack | 39 | Restless Spirit (222) | -657.4, 4.3, 165.3 | 0 | hide 40 | - | 53 | yes |
| pack | 0 | Poison Spyder (235) | none | - | reserved | - | - | - |
| pack | 1, 2, 4, 5 | Spyder (234) | none | - | reserved | - | - | - |
| pack | 3 | Giant Spyder (236) | none | - | reserved | - | - | - |
| pack | 6 | Restless Spirit (222) | none | - | reserved | - | - | - |

#### Pack 1081, Knights Crypts

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Spirit Sword (140) | -613.6, -45.0, 193.0 | 182 | sentry | - | 13 | yes |
| pack | 1 | Spirit Sword (140) | -552.9, -45.0, 18.7 | 282 | sentry | - | 14 | yes |
| pack | 2 | Spirit Sword (141) | -710.5, -45.0, 22.7 | 86 | hide 10 | - | 15 | yes |
| pack | 3 | Spirit Sword (140) | -607.6, -45.0, -41.6 | 349 | sentry | - | 16 | yes |
| pack | 4 | Spirit Sword (140) | -670.3, -45.0, -99.6 | 90 | sentry | - | 17 | yes |
| pack | 5 | Restless Spirit (222) | -555.4, -46.6, 22.4 | 264 | hide 0 | - | 18 | yes |
| pack | 6 | Spirit Sword (141) | -718.8, -46.6, 22.4 | 90 | sentry | - | 19 | yes |
| pack | 7 | Restless Spirit (222) | -612.8, -46.6, 193.6 | 188 | hide 0 | - | 20 | yes |
| pack | 8 | Spirit Sword (140) | -610.2, -46.6, 225.2 | 188 | hide 0 | - | 21 | yes |
| pack | 9 | Spirit Sword (141) | -615.0, -46.6, 237.8 | 188 | hide 0 | - | 22 | yes |
| pack | 10 | Restless Spirit (222) | -676.1, -44.9, -99.3 | 89 | hide 0 | - | 23 | yes |
| pack | 11 | Spirit Sword (140) | -614.7, -44.9, -76.4 | 1 | hide 0 | - | 24 | yes |
| pack | 12 | Death Knight (143) | -511.1, -38.2, -53.6 | 134 | hide 1 | 1 | 25 | yes |
| pack | 13 | Death Knight (143) | -492.0, -37.6, -72.8 | 34 | hide 10 | 1 | 26 | yes |
| pack | 14 | Death Knight (143) | -471.9, -38.2, -52.7 | 195 | hide 1 | 1 | 27 | yes |

#### Pack 1083, Bandit Caves

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | Thief (152) | -644.2, 21.7, 1010.2 | 50 | hide 120 | 3 | 0 | yes |
| 0 | 1 | Bandit (151) | -656.9, 21.7, 1041.2 | 53 | hide 120 | 3 | 1 | yes |
| 0 | 2 | Thief (152) | -649.3, 21.7, 1068.3 | 107 | hide 120 | 3 | 2 | yes |
| 4 | 42 | Drackonack (144) | -471.4, 3.3, 1066.8 | 338 | wander 200 | - | - | yes |
| 4 | 43 | Drackonack (144) | -456.5, 3.3, 1100.3 | 338 | wander 200 | - | - | yes |
| 4 | 44 | Drackonack (144) | -430.7, 3.3, 1067.5 | 338 | wander 200 | - | - | yes |
| 4 | 45 | Drackonack (144) | -476.7, 3.3, 1108.9 | 198 | wander 200 | - | - | yes |
| 4 | 46 | Thug (154) | -474.8, 21.9, 1158.3 | 253 | sentry | - | - | yes |
| 4 | 47 | Thug (154) | -492.1, 21.9, 1084.1 | 67 | sentry | - | - | yes |
| 4 | 48 | Rogue (153) | -525.7, 21.7, 1047.7 | 338 | wander 18 | - | - | yes |
| 4 | 49 | Rogue (153) | -542.4, 21.9, 1152.3 | 91 | wander 30 | - | - | yes |
| 4 | 50 | Rogue (153) | -526.5, 21.9, 1116.1 | 69 | wander 30 | - | - | yes |
| 4 | 51 | Bandit (151) | -582.4, 21.7, 1081.3 | 285 | wander 200 | - | - | yes |
| 4 | 52 | Bandit (151) | -565.8, 21.7, 1115.6 | 236 | wander 200 | - | - | yes |
| 4 | 53 | Bandit (151) | -547.0, 21.7, 1046.8 | 338 | sentry | - | - | yes |
| 4 | 54 | Thief (152) | -529.2, 38.6, 1151.7 | 155 | sentry | - | - | yes |
| 4 | 55 | Darrick the Blade (153) | -601.7, 21.7, 974.1 | 212 | sentry | - | 0 | yes |

#### Pack 1090, Ancient Castle Spires

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Death Knight (143) | -435.5, -57.2, -377.2 | 258 | sentry | - | - | yes |
| pack | 1 | Restless Spirit (222) | -206.9, -82.6, -478.8 | 82 | patrol 0 | - | - | yes |
| pack | 2 | Death Knight (143) | -435.5, -57.2, -377.2 | 258 | sentry | - | - | yes |
| pack | 3 | Restless Spirit (222) | -206.9, -82.6, -478.8 | 82 | patrol 2 | - | - | yes |
| pack | 4 | Restless Spirit (222) | -204.6, 129.8, -632.5 | 90 | hide 20 | - | - | no |
| pack | 5 | Restless Spirit (222) | -309.0, 129.8, -654.5 | 235 | hide 20 | - | - | no |
| pack | 6 | Restless Spirit (222) | -144.3, 129.8, -851.2 | 305 | hide 20 | - | - | no |
| pack | 7 | Spirit Sword (140) | -17.3, -79.5, -693.1 | 319 | hide 20 | - | - | yes |
| pack | 8 | Spirit Sword (140) | -457.2, -55.5, -382.7 | 261 | hide 20 | - | - | yes |

#### Pack 1091, Spires, upper

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 23 | Skull Spirit (228) | 236.7, -12.5, -427.1 | 0 | wander 1000 | - | - | yes |
| pack | 24 | Skull Spirit (228) | 243.8, -45.6, -585.5 | 30 | wander 1000 | - | - | yes |
| pack | 25 | Skull Spirit (228) | 221.8, -45.6, -659.1 | 30 | wander 1000 | - | - | yes |
| pack | 26 | Skull Spirit (228) | 409.0, -50.3, -434.5 | 30 | wander 1000 | - | - | yes |
| pack | 27 | Skeleton Archer (224) | 237.8, -30.8, -679.1 | 346 | wander 1000 | - | - | yes |
| pack | 28 | Skeleton Archer (224) | 253.5, -30.8, -680.6 | 9 | wander 1000 | - | - | yes |
| pack | 29 | Skeleton Archer (224) | 270.5, -30.8, -678.8 | 340 | wander 1000 | - | - | yes |
| pack | 30 | Skeleton Archer (224) | 291.9, -30.8, -668.0 | 311 | wander 1000 | - | - | yes |
| pack | 31 | Skeleton Archer (224) | 317.6, -16.9, -534.1 | 303 | wander 1000 | - | - | yes |
| pack | 32 | Skeleton Archer (224) | 340.1, -16.9, -499.5 | 307 | wander 1000 | - | - | yes |
| pack | 33 | Skeleton Fighter (227) | 352.9, -30.8, -735.8 | 311 | wander 1000 | - | - | yes |
| pack | 34 | Skeleton Wizard (225) | 285.6, -50.3, -525.9 | 324 | wander 100 | - | - | yes |
| pack | 35 | Skeleton Wizard (225) | 267.5, -50.3, -538.1 | 293 | wander 100 | - | - | yes |
| pack | 36 | Skeleton Wizard (225) | 298.1, -50.3, -494.0 | 114 | wander 100 | - | - | yes |
| 0 | 0 | Restless Spirit (222) | 452.5, -61.9, -513.5 | 133 | sentry | - | - | none in pack |
| 0 | 1 | Restless Spirit (222) | 503.5, -83.7, -608.9 | 34 | sentry | - | - | none in pack |
| 1 | 2 | Restless Spirit (222) | 386.0, -83.9, -582.7 | 124 | sentry | - | - | none in pack |
| 1 | 3 | Restless Spirit (222) | 453.2, -83.7, -513.7 | 124 | sentry | - | - | none in pack |
| 1 | 4 | Restless Spirit (222) | 417.6, -83.7, -566.6 | 124 | sentry | - | - | none in pack |
| 1 | 5 | Restless Spirit (222) | 482.2, -83.7, -553.7 | 217 | sentry | - | - | none in pack |
| 1 | 6 | Restless Spirit (222) | 476.0, -58.9, -645.4 | 305 | sentry | - | - | none in pack |
| 1 | 7 | Restless Spirit (222) | 530.7, -83.7, -569.3 | 216 | sentry | - | - | none in pack |
| 2 | 8 | Restless Spirit (222) | 386.2, -83.9, -582.8 | 125 | sentry | - | - | none in pack |
| 2 | 9 | Restless Spirit (222) | 426.4, -83.9, -552.9 | 125 | sentry | - | - | none in pack |
| 2 | 10 | Restless Spirit (222) | 411.9, -69.9, -601.2 | 216 | sentry | - | - | none in pack |
| 2 | 11 | Restless Spirit (222) | 468.4, -60.9, -602.0 | 125 | sentry | - | - | none in pack |
| 2 | 12 | Restless Spirit (222) | 484.9, -83.9, -633.6 | 216 | sentry | - | - | none in pack |
| 3 | 13 | Restless Spirit (222) | 403.4, -83.7, -556.3 | 124 | hide 15 | - | - | none in pack |
| 3 | 14 | Restless Spirit (222) | 444.1, -83.7, -526.7 | 183 | hide 15 | - | - | none in pack |
| 3 | 15 | Restless Spirit (222) | 402.8, -83.7, -614.1 | 37 | hide 15 | - | - | none in pack |
| 3 | 16 | Restless Spirit (222) | 452.5, -83.7, -595.7 | 344 | hide 15 | - | - | none in pack |
| 3 | 17 | Restless Spirit (222) | 438.7, -83.7, -609.0 | 318 | hide 15 | - | - | none in pack |
| 3 | 18 | Restless Spirit (222) | 471.1, -83.7, -599.2 | 37 | hide 15 | - | - | none in pack |
| 3 | 19 | Restless Spirit (222) | 477.9, -83.7, -612.2 | 81 | hide 15 | - | - | none in pack |
| 3 | 20 | Restless Spirit (222) | 478.3, -83.7, -626.1 | 125 | hide 15 | - | - | none in pack |
| 3 | 21 | Restless Spirit (222) | 456.5, -83.7, -638.8 | 335 | hide 15 | - | - | none in pack |
| 3 | 22 | Restless Spirit (222) | 522.6, -83.7, -581.6 | 300 | hide 15 | - | - | none in pack |

"None in pack" is what the disc gives. The script hands sets 0 to 2 a ground mesh (G5.3).

#### Pack 1096, Treasure Vault

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 1 | Slorg (229) | 433.4, -1553.7, -595.2 | 299 | hide 1 | 1 | 24 | yes |
| pack | 2 | Sludgy (231) | 454.9, -1474.0, -607.6 | 297 | hide 25 | - | 25 | yes |
| pack | 3 | Slorg (229) | 429.0, -1553.7, -603.2 | 299 | hide 1 | 1 | 26 | yes |
| pack | 4 | Slorg (229) | 419.9, -1553.7, -592.9 | 299 | wander 10 | - | 27 | yes |
| pack | 5 | Sludgy (231) | 451.2, -1474.4, -614.1 | 284 | wander 20 | 2 | 28 | yes |
| pack | 6 | Sludgy (231) | 446.3, -1461.0, -632.5 | 138 | wander 20 | 2 | 29 | yes |
| pack | 7 | Sludgy (231) | 385.5, -1430.1, -605.0 | 138 | wander 20 | 2 | 30 | yes |
| pack | 8 | Giant Slorg (230) | 350.0, -1398.0, -582.4 | 95 | wander 10 | - | 31 | yes |
| pack | 9 | Slorg (229) | 426.9, -1348.1, -596.2 | 299 | wander 10 | - | 32 | yes |
| pack | 10 | Giant Slorg (230) | 445.6, -1336.8, -635.0 | 44 | sentry | - | 33 | yes |
| pack | 11 | Giant Slorg (230) | 405.0, -1336.8, -649.1 | 108 | sentry | - | 34 | yes |
| pack | 12, 13, 14, 15, 16 | Sludgy (231) | none | - | reserved | - | - | - |

#### Pack 1098, Meridell Castle, hall

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 6 | Dark Knight (139) | 17.2, -128.1, -93.6 | 1 | wander 90 | - | - | yes |
| 1 | 7 | Dark Knight (139) | 2.3, -128.1, 45.5 | 181 | wander 90 | - | - | yes |
| 1 | 8 | Dark Knight (139) | -76.3, -128.3, -36.9 | 181 | wander 90 | - | - | yes |
| 1 | 9 | Dark Knight (139) | -46.2, -107.9, -78.6 | 272 | wander 90 | - | - | yes |
| 1 | 10 | Dark Knight (139) | 39.9, -107.9, -54.7 | 2 | wander 90 | - | - | yes |
| 1 | 11 | Dark Knight (139) | -61.5, -107.9, 8.9 | 2 | wander 90 | - | - | yes |

#### Pack 1122, King's chambers

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 11 | Warrior (204) | 5.4, -45.6, -174.7 | 338 | sentry | - | - | yes |
| 3 | 12 | Warrior (204) | -7.6, -45.6, -159.3 | 337 | sentry | - | - | yes |
| 3 | 13 | Warrior (204) | 23.7, -45.6, -157.3 | 329 | sentry | - | - | yes |
| 4 | 14 | Brute (174) | 24.1, -45.6, -158.7 | 338 | sentry | - | - | yes |
| 4 | 15 | Brute (174) | -8.4, -45.6, -174.6 | 337 | sentry | - | - | yes |
| 4 | 16 | Brute (174) | 19.9, -45.6, -171.1 | 329 | sentry | - | - | yes |
| 5 | 17 | Artillery (163) | 15.0, -45.6, -156.6 | 338 | sentry | - | - | yes |
| 5 | 18 | Artillery (163) | -10.2, -45.6, -157.1 | 337 | sentry | - | - | yes |

#### Pack 1129, Ancient Sewers

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Tentacle (237) | -604.5, -4.7, 632.4 | 165 | hide 1 | 3 | 1 | yes |
| pack | 1 | Tentacle (237) | -582.2, -4.7, 669.1 | 182 | hide 5 | 3 | 2 | yes |
| pack | 2 | Tentacle (237) | -560.6, -4.7, 660.2 | 300 | hide 1 | 3 | 3 | yes |
| pack | 3 | Tentacle (237) | -569.5, -4.7, 636.1 | 300 | hide 1 | - | 4 | yes |
| pack | 4 | Slorg (229) | -1001.2, 1.5, 507.4 | 280 | sentry | - | 5 | yes |
| pack | 5 | Slorg (229) | -958.5, 1.3, 521.4 | 224 | sentry | - | 6 | yes |
| pack | 6 | Tentacle (237) | -1109.4, -4.7, 532.3 | 300 | hide 3 | - | 7 | yes |
| pack | 7 | Tentacle (237) | -1100.6, -4.7, 496.2 | 300 | hide 3 | - | 8 | yes |
| pack | 8 | Tentacle (237) | -1080.5, -4.7, 530.6 | 308 | hide 1 | - | 9 | yes |
| pack | 9 | Giant Slorg (230) | -583.1, -4.7, 463.9 | 1 | patrol 0 | - | 10 | no |
| pack | 10 | Slorg (229) | -613.0, 11.2, 608.2 | 17 | wander 20 | - | 11 | yes |
| pack | 11 | Slorg (229) | -552.8, 10.3, 609.9 | 17 | wander 30 | - | 12 | yes |
| pack | 12 | Slorg (229) | -552.8, 10.3, 666.5 | 333 | wander 30 | - | 13 | yes |
| pack | 13 | Tentacle (237) | -1255.5, 16.1, 407.3 | 300 | hide 3 | - | 14 | yes |
| pack | 14 | Slorg (229) | -875.2, 6.4, 512.7 | 338 | patrol 1 | - | 15 | yes |

#### Pack 1139, thieves' den

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 2 | Gil the Fence (152) | 40.8, 0.0, 8.4 | 200 | idle | - | - | yes |
| pack | 3 | Drool (152) | 36.0, 0.0, -36.6 | 27 | idle | - | - | yes |
| pack | 4 | Lump (151) | 51.5, 0.1, -15.3 | 237 | idle | - | - | yes |

#### Pack 1152, Meridell Castle, kitchen side

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 3 | Grunt (189) | 71.0, -122.8, -20.7 | 0 | wander 50 | - | - | yes |
| 2 | 4 | Grunt (189) | 65.6, -123.5, 0.0 | 0 | wander 50 | - | - | yes |
| 2 | 5 | Grunt (189) | 65.6, -123.5, 26.2 | 0 | wander 50 | - | - | yes |

#### Pack 1156, castle room

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | Grunt (187) | 91.8, -110.4, -84.7 | 0 | wander 50 | - | - | yes |
| 1 | 2 | Grunt (185) | 79.0, -109.7, -92.4 | 0 | wander 50 | - | - | yes |
| 1 | 3 | Grunt (184) | 39.6, -115.3, -94.7 | 0 | wander 50 | - | - | yes |

#### Pack 1159, castle room

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 2 | Grunt (184) | -40.5, -128.1, -77.3 | 0 | idle | - | - | none in pack |
| 2 | 3 | Grunt (183) | -81.9, -128.1, -85.1 | 0 | idle | - | - | none in pack |

#### Pack 1163, castle room of Harlag

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 11 | Warrior (204) | -65.6, -128.1, 91.9 | 0 | hide 10 | - | - | yes |
| 2 | 12 | Warrior (204) | -84.1, -122.8, 90.4 | 0 | hide 10 | - | - | yes |

#### Pack 1171, Meridell Sewers

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Tentacle (237) | -33.9, 3.7, -3.1 | 82 | hide 16 | - | 0 | yes |
| pack | 1 | Slorg (229) | 15.6, 1.7, -82.4 | 354 | patrol 0 | - | 1 | yes |
| pack | 2 | Slorg (229) | -347.0, 1.2, -60.8 | 180 | patrol 1 | - | 2 | yes |
| pack | 3 | Slorg (229) | -157.0, 4.7, 7.5 | 93 | patrol 2 | - | 3 | yes |
| pack | 4 | Slorg (229) | -346.0, -5.2, 66.9 | 180 | hide 20 | - | 4 | yes |
| pack | 5 | Tentacle (237) | -106.4, 4.3, -2.9 | 79 | hide 40 | - | 5 | yes |
| pack | 6 | Tentacle (237) | -354.1, -2.4, 14.2 | 114 | hide 1 | 2 | 6 | yes |
| pack | 7 | Tentacle (237) | -370.5, -6.9, 2.7 | 89 | hide 40 | 2 | 7 | yes |
| pack | 8 | Tentacle (237) | -256.7, -5.3, 111.0 | 302 | hide 16 | - | 8 | yes |
| pack | 9 | Tentacle (237) | -257.0, -5.3, 157.8 | 222 | hide 5 | 3 | 9 | yes |
| pack | 10 | Tentacle (237) | -234.1, -5.3, 134.1 | 246 | hide 16 | - | 10 | yes |
| pack | 11 | Slorg (229) | -183.0, -14.9, 131.7 | 62 | patrol 3 | - | 11 | yes |
| pack | 12 | Slorg (229) | -241.1, -5.3, 131.2 | 338 | patrol 4 | - | 12 | yes |
| pack | 13 | Tentacle (237) | -212.1, -15.6, 133.2 | 62 | hide 16 | - | 13 | yes |
| pack | 14 | Tentacle (237) | -188.8, -16.6, 152.5 | 183 | hide 16 | - | 14 | yes |
| pack | 15 | Tentacle (237) | -171.4, -12.9, 135.4 | 287 | hide 16 | - | 15 | yes |
| pack | 16 | Slorg (229) | 7.1, 1.4, 64.7 | 0 | hide 5 | - | - | yes |
| pack | 17 | Slorg (229) | -113.4, 0.7, 55.7 | 269 | hide 15 | - | 16 | no |

#### Pack 1184, Shadowglen Woods

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 17 | 129 | Tentacle (239) | -936.5, 83.7, -252.6 | 300 | hide 50 | - | 0 | yes |
| 17 | 130 | Flower Monster (149) | -1004.7, 86.8, -125.7 | 0 | hide 40 | - | - | yes |
| 17 | 131 | Flower Monster (149) | -1037.5, 85.9, -212.3 | 27 | hide 60 | - | 1 | no |
| 17 | 132 | Plant Gunner (220) | -978.0, 84.0, -158.9 | 0 | patrol 9 | - | 2 | yes |
| 17 | 133 | Tentacle (239) | -998.9, 90.4, -183.8 | 300 | hide 20 | - | 3 | yes |
| 17 | 134 | Tentacle (239) | -991.3, 90.4, -228.6 | 300 | hide 30 | - | 4 | yes |
| 18 | 135 | Tentacle (239) | -996.7, 67.7, 202.6 | 84 | hide 30 | 3 | 0 | yes |
| 18 | 136 | Tentacle (239) | -980.4, 63.8, 151.6 | 267 | hide 15 | 3 | 1 | yes |
| 19 | 137 | Wizard (211) | -1127.3, 120.6, -77.7 | 209 | sentry | - | 0 | no |
| 19 | 142 | Grunt (183) | -1251.5, 57.0, -69.9 | 325 | hide 15 | - | 1 | yes |
| 19 | 143 | Grunt (184) | -1330.6, 97.6, -128.8 | 65 | wander 30 | - | 2 | no |
| 19 | 144 | Wizard (213) | -1127.5, 41.8, 76.0 | 90 | hide 15 | 2 | 3 | no |
| 19 | 145 | Grunt (187) | -1114.4, 42.7, 18.7 | 45 | wander 60 | - | 4 | yes |
| 19 | 146 | Wizard (212) | -1179.6, 54.3, 19.3 | 48 | patrol 11 | - | 5 | yes |
| 20 | 147 | Flower Monster (149) | -712.0, 40.2, 198.4 | 244 | hide 50 | - | 0 | yes |
| 20 | 148 | Flower Monster (149) | -822.5, 35.3, 155.6 | 159 | hide 40 | - | 1 | yes |
| 20 | 149 | Wizard (216) | -775.9, 27.5, 60.8 | 25 | hide 20 | 7 | 2 | yes |
| 20 | 150 | Flower Monster (147) | -749.1, 27.4, 95.9 | 352 | hide 20 | 7 | 3 | yes |
| 20 | 151 | Flower Monster (147) | -829.0, 31.9, -31.5 | 30 | hide 20 | 7 | 4 | yes |
| 20 | 152 | Flower Monster (149) | -835.4, 35.3, 149.3 | 114 | hide 50 | - | 5 | yes |
| 20 | 153 | Flower Monster (149) | -895.4, 32.6, 87.5 | 316 | hide 20 | - | 6 | yes |
| 21 | 154 | Flower Monster (147) | -1324.3, 61.3, 116.2 | 142 | hide 45 | - | 0 | yes |
| 21 | 155 | Spore Monster (221) | -1275.9, 34.5, 255.2 | 188 | patrol 13 | - | 2 | yes |
| 22 | 161 | Flower Monster (147) | -1324.3, 61.3, 116.2 | 142 | hide 45 | - | 0 | yes |
| 22 | 162 | Spore Monster (221) | -1275.9, 34.5, 255.2 | 188 | patrol 13 | - | 1 | yes |
| 23 | 168 | Flower Monster (149) | -920.8, 91.3, -271.6 | 300 | hide 50 | - | 0 | yes |
| 23 | 169 | Flower Monster (149) | -1004.7, 86.8, -125.7 | 0 | hide 40 | - | 1 | yes |
| 23 | 170 | Flower Monster (149) | -1037.5, 85.9, -212.3 | 27 | hide 60 | - | 2 | no |
| 24 | 171 | Flower Monster (149) | -916.8, 48.6, 320.0 | 129 | hide 40 | 7 | 0 | yes |
| 24 | 172 | Flower Monster (149) | -1032.0, 63.9, 195.1 | 94 | hide 40 | - | 1 | yes |
| 24 | 173 | Flower Monster (149) | -1022.7, 67.7, 188.8 | 84 | hide 40 | - | 2 | yes |
| 24 | 174 | Spore Monster (221) | -922.5, 64.1, 218.1 | 47 | sentry | - | 3 | yes |
| 24 | 180 | Plant Gunner (220) | -891.5, 72.4, 298.4 | 174 | patrol 14 | - | - | yes |
| 25 | 181 | Flower Monster (149) | -916.8, 48.6, 320.0 | 129 | hide 40 | 7 | 0 | yes |
| 25 | 182 | Flower Monster (149) | -1032.0, 63.9, 195.1 | 94 | hide 40 | - | 1 | yes |
| 25 | 183 | Flower Monster (149) | -1022.7, 67.7, 188.8 | 84 | hide 40 | - | 2 | yes |
| 25 | 184 | Spore Monster (221) | -922.5, 64.1, 218.1 | 47 | sentry | - | 3 | yes |
| 25 | 190 | Plant Gunner (220) | -891.5, 72.4, 298.4 | 174 | patrol 16 | - | - | yes |
| 26 | 191 | Flower Monster (149) | -1256.8, 65.6, -76.9 | 29 | hide 70 | - | 0 | no |
| 26 | 192 | Flower Monster (149) | -1251.5, 57.0, -69.9 | 325 | hide 15 | - | 1 | no |
| 26 | 193 | Flower Monster (149) | -1330.6, 95.3, -128.8 | 65 | hide 50 | - | 2 | yes |
| 26 | 194 | Flower Monster (149) | -1127.5, 41.8, 76.0 | 90 | hide 15 | 2 | 3 | yes |
| 26 | 195 | Flower Monster (149) | -1090.0, 42.4, 67.7 | 302 | hide 15 | 2 | 4 | yes |
| 26 | 196 | Flower Monster (149) | -1184.7, 54.9, 65.0 | 176 | hide 20 | - | 5 | yes |
| 26 | 197 | Flower Monster (149) | -1171.6, 57.8, -30.6 | 357 | hide 20 | - | 6 | yes |
| 26 | 198 | Flower Monster (149) | -1134.0, 120.6, -105.4 | 227 | hide 60 | 3 | 8 | yes |
| 26 | 199 | Flower Monster (149) | -1035.2, 42.3, 44.1 | 327 | hide 40 | - | - | yes |
| 26 | 200 | Flower Monster (149) | -1201.6, 51.3, -4.1 | 80 | hide 20 | - | 9 | yes |
| 26 | 201 | Flower Monster (149) | -1142.9, 120.6, -99.0 | 206 | hide 60 | 3 | 10 | yes |
| 27 | 202 | Flower Monster (149) | -712.0, 40.2, 198.4 | 244 | hide 50 | - | 0 | yes |
| 27 | 203 | Flower Monster (149) | -822.5, 35.3, 155.6 | 159 | hide 40 | - | 1 | yes |
| 27 | 204 | Flower Monster (149) | -835.4, 35.3, 149.3 | 114 | hide 50 | - | 2 | yes |
| 27 | 205 | Flower Monster (149) | -895.4, 32.6, 87.5 | 316 | hide 20 | - | 3 | yes |
| 27 | 206 | Flower Monster (149) | -843.2, 27.4, 44.8 | 75 | hide 15 | - | 5 | yes |
| 27 | 207 | Flower Monster (149) | -727.2, 43.4, 214.8 | 212 | hide 15 | - | 6 | yes |
| 28 | 208 | Spore Monster (221) | -1275.9, 34.5, 255.2 | 188 | wander 10 | - | 0 | yes |
| 29 | 214 | Spore Monster (221) | -1275.9, 34.5, 255.2 | 188 | wander 10 | - | 0 | yes |
| 19 | 138, 139, 140, 141 | Grunt (183) | none | - | reserved | - | - | - |
| 21 | 156, 157, 158, 159, 160 | Flower Monster (149) | none | - | reserved | - | - | - |
| 22 | 163, 164, 165, 166, 167 | Flower Monster (149) | none | - | reserved | - | - | - |
| 24 | 175, 176, 177, 178, 179 | Flower Monster (149) | none | - | reserved | - | - | - |
| 25 | 185, 186, 187, 188, 189 | Flower Monster (149) | none | - | reserved | - | - | - |
| 28 | 209, 210, 211, 212, 213 | Flower Monster (149) | none | - | reserved | - | - | - |
| 29 | 215, 216, 217, 218, 219 | Flower Monster (149) | none | - | reserved | - | - | - |

#### Pack 1217, the nest

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Tentacle (239) | -0.4, 3.6, 4.2 | 186 | hide 200 | - | - | yes |
| pack | 1 | Tentacle (239) | -18.1, -0.6, -3.9 | 81 | hide 200 | 2 | - | yes |
| pack | 2 | Tentacle (239) | 14.5, 2.2, -12.6 | 339 | hide 200 | 2 | - | yes |

#### Pack 1220, Shadowglen Burrows

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 2 | Flower Monster (147) | -884.7, 62.8, -798.9 | 8 | hide 10 | 10 | 0 | yes |
| 2 | 3 | Flower Monster (147) | -858.7, 62.8, -776.8 | 8 | hide 10 | 10 | 1 | yes |
| 2 | 4 | Flower Monster (147) | -852.2, 62.8, -739.3 | 8 | hide 30 | 10 | 2 | yes |
| 2 | 5 | Flower Monster (147) | -1067.4, 83.4, -894.0 | 8 | hide 10 | 10 | 3 | yes |
| 2 | 6 | Flower Monster (147) | -1093.8, 83.4, -855.2 | 8 | hide 10 | 0 | 4 | yes |
| 2 | 7 | Flower Monster (147) | -1129.9, 83.4, -897.8 | 8 | hide 10 | 11 | 5 | yes |
| 2 | 8 | Flower Monster (147) | -1050.5, 98.1, -1036.6 | 8 | hide 10 | 0 | 6 | yes |
| 2 | 9 | Flower Monster (147) | -1057.7, 98.1, -1068.5 | 8 | hide 10 | 0 | 7 | yes |
| 2 | 10 | Flower Monster (147) | -1073.5, 98.1, -1080.5 | 8 | hide 10 | 12 | 8 | yes |
| 2 | 11 | Flower Monster (147) | -901.4, 77.5, -839.6 | 8 | patrol 0 | 10 | 9 | yes |
| 2 | 12 | Flower Monster (147) | -969.9, 98.9, -851.0 | 8 | patrol 0 | 10 | 10 | yes |
| 2 | 13 | Flower Monster (147) | -1020.1, 98.9, -920.0 | 8 | patrol 0 | 10 | 11 | yes |
| 2 | 14 | Flower Monster (147) | -1016.4, 98.9, -982.6 | 8 | patrol 0 | 10 | 12 | yes |
| 2 | 15 | Flower Monster (147) | -1009.8, 98.9, -933.9 | 8 | patrol 0 | 10 | 13 | yes |
| 2 | 16 | Flower Monster (147) | -991.4, 98.9, -874.0 | 8 | patrol 0 | 10 | 14 | yes |
| 3 | 17 | Flower Monster (147) | -884.7, 62.8, -798.9 | 8 | hide 10 | 10 | 0 | yes |
| 3 | 18 | Flower Monster (147) | -859.2, 62.8, -776.4 | 8 | hide 10 | 10 | 1 | yes |
| 3 | 19 | Flower Monster (147) | -852.2, 62.8, -739.3 | 8 | hide 30 | 10 | 2 | yes |
| 3 | 20 | Flower Monster (147) | -1067.4, 83.4, -894.0 | 8 | hide 10 | 10 | 3 | yes |
| 3 | 21 | Flower Monster (147) | -1093.8, 83.4, -855.2 | 8 | hide 10 | 0 | 4 | yes |
| 3 | 22 | Flower Monster (147) | -1129.9, 83.4, -897.8 | 8 | hide 10 | 11 | 5 | yes |
| 3 | 23 | Flower Monster (147) | -1050.5, 98.1, -1036.6 | 8 | hide 10 | 0 | 6 | yes |
| 3 | 24 | Flower Monster (147) | -1057.7, 98.1, -1068.5 | 8 | hide 10 | 0 | 7 | yes |
| 3 | 25 | Flower Monster (147) | -1073.5, 98.1, -1080.5 | 8 | hide 10 | 12 | 8 | yes |
| 3 | 26 | Flower Monster (147) | -901.4, 77.5, -839.6 | 8 | patrol 1 | 10 | 9 | yes |
| 3 | 27 | Flower Monster (147) | -969.9, 98.9, -851.0 | 8 | patrol 1 | 10 | 10 | yes |
| 3 | 28 | Flower Monster (147) | -1020.1, 98.9, -920.0 | 8 | patrol 1 | 10 | 11 | yes |
| 3 | 29 | Flower Monster (147) | -1016.4, 98.9, -982.6 | 8 | patrol 1 | 10 | 12 | yes |
| 3 | 30 | Flower Monster (147) | -1009.8, 98.9, -933.9 | 8 | patrol 1 | 10 | 13 | yes |
| 3 | 31 | Flower Monster (147) | -991.4, 98.9, -874.0 | 8 | patrol 1 | 10 | 14 | yes |

#### Pack 1225, Shadowglen, second part

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 6 | Flower Monster (147) | -1040.4, 52.2, -196.1 | 8 | hide 10 | 3 | 0 | yes |
| 2 | 7 | Flower Monster (147) | -1017.7, 52.2, -199.1 | 8 | hide 10 | 3 | 1 | yes |
| 3 | 8 | Flower Monster (147) | -1040.4, 52.2, -196.1 | 8 | hide 10 | 3 | 0 | yes |
| 3 | 9 | Flower Monster (147) | -1017.7, 52.2, -199.1 | 8 | hide 10 | 3 | 1 | yes |

#### Pack 1230, Meridell Plains

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 47 | Wizard (211) | 418.8, 114.1, -363.1 | 114 | hide 15 | 1 | 0 | yes |
| 3 | 52 | Warrior (207) | 494.1, 126.9, -396.5 | 316 | hide 15 | 1 | 1 | yes |
| 3 | 53 | Wizard (213) | 366.4, 109.7, 43.5 | 128 | wander 100 | 2 | 2 | yes |
| 3 | 54 | Warrior (204) | 517.7, 120.5, -155.1 | 291 | wander 30 | 2 | 3 | yes |
| 3 | 55 | Artillery (162) | 226.5, 97.1, -182.6 | 323 | sentry | 3 | 4 | yes |
| 3 | 56 | Wizard (211) | 237.7, 97.1, -156.6 | 170 | hide 15 | 3 | 5 | yes |
| 3 | 61 | Wizard (215) | 232.1, 108.2, -38.6 | 11 | patrol 7 | 4 | 6 | yes |
| 3 | 64 | Warrior (204) | 178.6, 111.5, 39.7 | 170 | wander 100 | 4 | 7 | yes |
| 3 | 65 | Warrior (209) | 61.3, 114.9, -151.9 | 323 | hide 20 | 5 | 8 | yes |
| 3 | 66 | Warrior (206) | 55.5, 117.8, -195.5 | 239 | patrol 8 | 5 | 9 | yes |
| 3 | 67 | Wizard (213) | 8.6, 116.7, -61.7 | 291 | wander 100 | 6 | 10 | yes |
| 3 | 68 | Artillery (163) | -81.8, 75.3, -7.6 | 102 | sentry | 6 | 11 | yes |
| 3 | 69 | Artillery (162) | 260.8, 122.6, 158.6 | 291 | hide 30 | 7 | 12 | yes |
| 3 | 70 | Warrior (209) | 317.3, 136.8, 246.0 | 291 | wander 20 | 7 | 13 | yes |
| 3 | 71 | Warrior (208) | 533.7, 126.8, 191.6 | 289 | hide 15 | 8 | 14 | yes |
| 3 | 72 | Wizard (211) | 524.8, 136.5, 258.9 | 291 | wander 50 | 8 | 15 | yes |
| 3 | 77 | Warrior (204) | 411.7, 132.2, 154.6 | 229 | wander 40 | - | 16 | yes |
| 3 | 48, 49, 50, 51, 57, 58, 59, 60, 73, 74, 75, 76 | Grunt (183) | none | - | reserved | - | - | - |
| 3 | 62, 63 | Archer (193) | none | - | reserved | - | - | - |

#### Pack 1238, Steppe Plateau

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 2 | Artillery (165) | 1991.4, 205.9, -1254.2 | 150 | sentry | - | 0 | yes |
| 0 | 3 | Artillery (165) | 2037.0, 194.3, -1272.6 | 128 | sentry | - | 1 | yes |
| 0 | 4 | Artillery (165) | 2010.3, 200.0, -1313.0 | 128 | sentry | - | 2 | yes |
| 0 | 5 | Warrior (206) | 2019.4, 201.6, -1267.0 | 110 | hide 15 | - | 3 | yes |
| 0 | 6 | Warrior (206) | 2019.4, 211.7, -1174.3 | 196 | wander 40 | 6 | 4 | yes |
| 0 | 7 | Warrior (209) | 1960.4, 211.3, -1200.4 | 157 | wander 50 | 6 | 5 | yes |
| 0 | 8 | Artillery (165) | 2156.9, 156.5, -1204.4 | 308 | sentry | - | 6 | yes |
| 0 | 9 | Archer (194) | 2183.6, 175.0, -1307.7 | 141 | sentry | 7 | 7 | none in pack |
| 0 | 10 | Warrior (206) | 2219.2, 166.9, -1225.2 | 156 | hide 1 | 7 | 8 | no |
| 0 | 11 | Archer (192) | 2209.6, 175.0, -1362.9 | 49 | sentry | 7 | 9 | none in pack |
| 0 | 12 | Archer (194) | 2072.0, 223.3, -1293.3 | 66 | wander 100 | - | 10 | none in pack |
| 1 | 13 | Flower Monster (149) | 2015.8, 211.7, -1208.7 | 293 | hide 15 | 1 | 0 | yes |
| 1 | 14 | Flower Monster (149) | 1996.9, 211.7, -1149.6 | 151 | hide 15 | 1 | 1 | yes |
| 1 | 15 | Flower Monster (149) | 1952.6, 211.7, -1218.7 | 0 | hide 10 | 1 | 2 | yes |
| 1 | 16 | Flower Monster (149) | 1978.1, 213.7, -1165.1 | 120 | hide 15 | 1 | 3 | yes |
| 1 | 17 | Flower Monster (149) | 1973.9, 213.5, -1216.6 | 120 | hide 15 | 1 | 4 | yes |
| 2 | 18 | Flower Monster (149) | 2015.8, 211.7, -1208.7 | 293 | hide 15 | 1 | - | yes |
| 2 | 19 | Flower Monster (149) | 1996.9, 211.7, -1149.6 | 151 | hide 15 | 1 | - | yes |
| 2 | 20 | Flower Monster (149) | 1952.6, 211.7, -1218.7 | 0 | hide 10 | 1 | - | yes |
| 2 | 21 | Flower Monster (149) | 1978.1, 213.7, -1165.1 | 120 | hide 15 | 1 | - | yes |
| 2 | 22 | Flower Monster (149) | 1973.9, 213.5, -1216.6 | 120 | hide 15 | 1 | - | yes |
| 3 | 23 | Drackonack (144) | 2057.1, 156.3, -1109.4 | 0 | patrol 0 | - | 0 | yes |
| 3 | 24 | Drackonack (144) | 2112.6, 156.3, -1167.2 | 0 | wander 40 | - | 1 | yes |
| 3 | 25 | Mountain Crokabek (137) | 2063.9, 172.4, -1108.8 | 0 | wander 0 | - | 2 | none in pack |
| 3 | 26 | Drackonack (144) | 2141.1, 155.1, -1191.5 | 0 | patrol 0 | - | - | yes |
| 3 | 27 | Drackonack (144) | 2271.8, -65.3, -1259.3 | 0 | patrol 2 | - | 3 | yes |
| 3 | 28 | Mountain Crokabek (137) | 2182.7, 184.2, -1222.7 | 0 | patrol 1 | - | 4 | none in pack |
| 3 | 29 | Drackonack (144) | 2104.3, 170.5, -1342.2 | 235 | wander 120 | - | 5 | yes |
| 3 | 30 | Drackonack (144) | 2038.2, 187.7, -1333.7 | 0 | wander 100 | - | 6 | yes |
| 3 | 31 | Drackonack (144) | 2002.9, 202.5, -1277.7 | 0 | wander 100 | - | 7 | yes |
| 3 | 32 | Flower Monster (149) | 2042.1, 194.0, -1268.7 | 120 | hide 15 | 4 | 8 | yes |
| 3 | 33 | Flower Monster (149) | 2040.9, 194.0, -1277.0 | 120 | hide 30 | 4 | 9 | yes |

#### Pack 1244, Werelupe Burrows Upper

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Werelupe Basher (240) | 767.7, 126.0, -1965.9 | 0 | wander 50 | - | 0 | yes |
| pack | 1 | Werelupe Basher (240) | 791.4, 125.6, -2039.5 | 0 | wander 50 | - | 1 | yes |
| pack | 2 | Werelupe Basher (240) | 774.3, 125.4, -2123.5 | 0 | patrol 1 | - | 2 | yes |
| pack | 3 | Werelupe Basher (240) | 681.2, 146.5, -2282.3 | 0 | hide 6 | - | 3 | yes |
| pack | 4 | Werelupe Basher (240) | 970.9, 95.7, -2075.5 | 0 | sentry | 1 | 4 | yes |
| pack | 5 | Werelupe Basher (240) | 949.4, 96.4, -2055.9 | 0 | sentry | 1 | 5 | yes |
| pack | 6 | Werelupe Bone Thrower (241) | 832.0, 146.3, -2140.9 | 0 | sentry | - | 6 | yes |
| pack | 7 | Werelupe Bone Thrower (241) | 663.9, 143.0, -2004.5 | 0 | sentry | - | 7 | yes |
| pack | 8 | Werelupe Bone Thrower (241) | 746.4, 146.8, -2173.2 | 0 | sentry | - | 8 | yes |
| pack | 9 | Werelupe Bone Thrower (241) | 671.5, 146.8, -2114.2 | 0 | sentry | - | 9 | yes |
| pack | 10 | Werelupe Bone Thrower (241) | 734.5, 154.7, -2271.0 | 0 | hide 6 | - | 10 | yes |
| pack | 11 | Poison Spyder (235) | 651.9, 145.3, -2247.0 | 118 | hide 20 | - | 11 | yes |
| pack | 12 | Poison Spyder (235) | 622.5, 145.0, -2181.2 | 54 | hide 20 | - | 12 | yes |
| pack | 13 | Poison Spyder (235) | 599.9, 145.3, -2213.3 | 27 | hide 20 | - | 13 | yes |
| pack | 14 | Poison Spyder (235) | 560.9, 145.0, -2175.6 | 134 | hide 20 | - | 14 | yes |
| pack | 15 | Poison Spyder (235) | 601.4, 135.4, -2332.0 | 46 | hide 20 | - | 15 | yes |
| pack | 16 | Swamp Tentacle (238) | 597.3, 136.7, -2124.4 | 0 | hide 18 | - | 16 | yes |

#### Pack 1245, Werelupe Burrows Middle

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Werelupe Basher (240) | 627.6, 72.5, -2263.9 | 159 | patrol 0 | 1 | 0 | yes |
| pack | 1 | Werelupe Basher (240) | 755.6, 72.1, -2201.9 | 131 | hide 5 | 2 | 1 | yes |
| pack | 2 | Werelupe Basher (240) | 750.4, 72.1, -2250.3 | 54 | hide 5 | 1 | 2 | yes |
| pack | 3 | Werelupe Basher (240) | 795.5, 72.7, -2275.9 | 341 | hide 5 | 2 | 3 | yes |
| pack | 4 | Werelupe Basher (240) | 624.4, 72.5, -2237.5 | 177 | sentry | 2 | 4 | yes |
| pack | 5 | Werelupe Basher (240) | 548.5, 62.3, -2190.3 | 327 | wander 200 | 2 | 5 | yes |
| pack | 6 | Werelupe Basher (240) | 525.6, 63.2, -2091.2 | 193 | wander 200 | - | 6 | yes |
| pack | 7 | Werelupe Basher (240) | 588.5, 67.2, -2010.1 | 193 | wander 200 | - | 7 | yes |
| pack | 8 | Werelupe Basher (240) | 638.9, 68.9, -2009.8 | 263 | wander 200 | - | 8 | yes |
| pack | 9 | Werelupe Basher (240) | 704.9, 67.2, -2032.2 | 150 | wander 200 | - | 9 | yes |
| pack | 10 | Werelupe Bone Thrower (241) | 683.8, 80.6, -2175.0 | 178 | sentry | - | 10 | yes |
| pack | 11 | Werelupe Bone Thrower (241) | 543.0, 80.6, -2210.9 | 115 | sentry | 2 | 11 | yes |
| pack | 12 | Werelupe Bone Thrower (241) | 561.6, 80.6, -2083.4 | 43 | wander 80 | - | 12 | yes |
| pack | 13 | Werelupe Bone Thrower (241) | 607.2, 80.6, -2001.1 | 218 | wander 80 | - | 13 | yes |
| pack | 14 | Poison Spyder (235) | 676.6, 62.0, -2077.1 | 0 | hide 6 | - | 14 | yes |
| pack | 15 | Poison Spyder (235) | 573.4, 62.0, -2099.5 | 181 | hide 6 | - | 15 | yes |

#### Pack 1246, Werelupe Burrows Lower

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Werelupe Elite (242) | 1065.1, 30.7, -1889.6 | 211 | hide 12 | - | 21 | yes |
| pack | 1 | Werelupe Elite (242) | 1188.6, 35.2, -2099.0 | 29 | hide 12 | 3 | 22 | yes |
| pack | 2 | Werelupe Elite (242) | 982.7, 31.9, -2168.2 | 39 | hide 12 | - | 23 | yes |
| pack | 3 | Werelupe Elite (242) | 957.5, 32.6, -2135.1 | 165 | hide 12 | - | 24 | yes |
| pack | 4 | Werelupe Bone Thrower (241) | 957.5, 32.6, -2135.1 | 165 | sentry | - | 25 | yes |
| pack | 5 | Werelupe Bone Thrower (241) | 908.2, 25.6, -1870.4 | 233 | sentry | - | 26 | yes |
| pack | 6 | Werelupe Elite (242) | 1044.3, 25.9, -2046.4 | 338 | hide 12 | 1 | 27 | yes |
| pack | 7 | Werelupe Elite (242) | 1164.0, 27.4, -1985.8 | 265 | hide 12 | - | 28 | yes |
| pack | 8 | Werelupe Elite (242) | 1081.6, 25.9, -2004.9 | 209 | hide 12 | 2 | 29 | yes |
| pack | 9 | Werelupe Elite (242) | 1083.0, 25.9, -2048.2 | 338 | hide 12 | 2 | 30 | yes |
| pack | 10 | Werelupe Elite (242) | 1041.2, 25.9, -1989.5 | 271 | hide 12 | 1 | 31 | yes |
| pack | 11 | Werelupe Elite (242) | 999.3, 25.9, -2034.2 | 11 | hide 12 | 1 | 32 | yes |
| pack | 12 | Swamp Tentacle (238) | 909.4, 5.4, -2056.7 | 0 | hide 18 | - | 33 | yes |
| pack | 13 | Swamp Tentacle (238) | 864.9, 5.4, -2070.0 | 0 | hide 18 | - | 34 | yes |
| pack | 14 | Swamp Tentacle (238) | 827.2, 5.4, -2067.7 | 0 | hide 18 | - | 35 | yes |
| pack | 15 | Swamp Tentacle (238) | 847.2, 5.4, -2111.6 | 0 | hide 18 | - | 36 | yes |
| pack | 17 | Werelupe Basher (240) | 749.2, 4.9, -2155.5 | 334 | sentry | - | - | yes |
| pack | 18 | Werelupe Basher (240) | 724.6, 4.9, -2157.5 | 7 | sentry | - | - | yes |
| pack | 19 | Werelupe Basher (240) | 706.9, 4.9, -2144.8 | 60 | sentry | - | - | yes |
| pack | 20 | Werelupe Basher (240) | 762.7, 4.9, -2109.6 | 236 | sentry | - | - | yes |
| pack | 21 | Werelupe Basher (240) | 766.0, 4.9, -2135.8 | 279 | sentry | - | - | yes |
| pack | 22 | Werelupe Basher (240) | 740.3, 4.9, -2095.8 | 189 | sentry | - | - | yes |
| pack | 23 | Werelupe Basher (240) | 714.5, 4.9, -2102.6 | 140 | sentry | - | - | yes |
| pack | 24 | Werelupe Basher (240) | 702.9, 4.9, -2120.0 | 99 | sentry | - | - | yes |
| pack | 25 | Werelupe Elite (242) | 1203.6, 35.2, -2080.5 | 353 | patrol -1 | 3 | 37 | yes |

#### Pack 1247, Crypt of the Fallen

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Skeleton Fighter (227) | -113.5, 10.8, 6.5 | 80 | hide 4 | - | 22 | yes |
| pack | 1 | Skeleton Fighter (227) | 75.0, 8.7, -20.5 | 73 | hide 4 | - | 23 | yes |
| pack | 2 | Skeleton Fighter (227) | 72.8, 8.7, -34.8 | 36 | hide 4 | - | 24 | yes |
| pack | 3 | Skeleton Fighter (227) | 145.6, 8.7, 71.4 | 183 | hide 4 | - | 25 | yes |
| pack | 4 | Skeleton Fighter (227) | 83.7, 1.1, 54.6 | 258 | hide 4 | - | 26 | yes |
| pack | 5 | Skeleton Fighter (227) | 96.0, 1.1, 44.6 | 275 | hide 4 | - | 27 | yes |
| pack | 6 | Skeleton Fighter (227) | 172.6, 8.7, 86.8 | 0 | hide 6 | 1 | 28 | yes |
| pack | 7 | Skeleton Fighter (227) | 181.2, 8.7, 86.6 | 310 | hide 4 | 1 | 29 | yes |
| pack | 8 | Skeleton Fighter (227) | 183.4, 8.7, 101.0 | 267 | hide 4 | 1 | 30 | yes |
| pack | 9 | Skeleton Fighter (227) | 137.8, 8.7, -3.2 | 174 | hide 4 | - | 31 | yes |
| pack | 10 | Death Knight (143) | -135.1, 19.4, -139.7 | 0 | hide 4 | - | 32 | yes |
| pack | 11 | Restless Spirit (222) | -176.6, 1.0, 70.8 | 91 | hide 4 | - | 33 | yes |
| pack | 12 | Restless Spirit (222) | none | - | reserved | - | - | - |

#### Pack 1248, Crypt of the Sentries

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 1 | Skull Spirit (228) | 50.7, 0.0, -3.0 | 85 | hide 20 | - | 9 | yes |
| pack | 2 | Skull Spirit (228) | -59.7, 0.0, -49.5 | 182 | hide 16 | - | 10 | yes |
| pack | 3 | Spirit Sword (140) | -33.5, 0.0, 152.1 | 91 | hide 5 | - | 11 | yes |
| pack | 4 | Spirit Sword (140) | -33.5, 0.0, 107.3 | 94 | hide 5 | - | 12 | yes |
| pack | 5 | Spirit Sword (140) | 111.6, 0.0, -58.4 | 275 | hide 8 | - | 13 | yes |
| pack | 6 | Spirit Sword (140) | 8.5, 0.0, -78.3 | 180 | hide 8 | - | 14 | yes |
| pack | 7 | Restless Spirit (222) | -81.6, -10.8, 127.6 | 83 | wander 40 | - | 15 | yes |
| pack | 8 | Restless Spirit (222) | -59.1, -7.8, 64.6 | 273 | hide 15 | - | 16 | yes |
| pack | 0, 9 | Restless Spirit (222) | none | - | reserved | - | - | - |

#### Pack 1249, Crypt of the Exiled

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Skeleton Fighter (227) | 129.3, -28.3, -56.6 | 58 | hide 18 | 3 | 0 | yes |
| pack | 1 | Skeleton Fighter (227) | 150.0, -29.8, -67.3 | 351 | hide 0 | 3 | 1 | yes |
| pack | 2 | Skeleton Archer (224) | 332.8, -20.3, 119.2 | 21 | hide 7 | 1 | 2 | yes |
| pack | 3 | Skeleton Archer (224) | 305.9, -20.3, 91.1 | 8 | hide 4 | 1 | - | yes |
| pack | 4 | Skeleton Archer (224) | 289.3, -20.3, 107.5 | 87 | hide 4 | 1 | - | yes |
| pack | 5 | Skeleton Archer (224) | 316.8, -20.3, 135.0 | 97 | hide 7 | 1 | - | yes |
| pack | 6 | Skeleton Archer (224) | 175.9, -2.8, -251.8 | 53 | sentry | 4 | 3 | yes |
| pack | 7 | Skeleton Archer (224) | 175.9, -2.8, -214.3 | 83 | hide 10 | 4 | - | yes |
| pack | 8 | Skeleton Archer (224) | 244.0, -2.8, -214.3 | 279 | hide 10 | 4 | - | yes |
| pack | 9 | Skeleton Archer (224) | 244.0, -2.8, -251.8 | 303 | sentry | 4 | - | yes |
| pack | 10 | Skeleton Wizard (225) | 210.7, -0.7, -251.6 | 5 | sentry | 4 | 4 | yes |
| pack | 11 | Skeleton Wizard (225) | 288.1, -29.6, -73.8 | 333 | wander 64 | 2 | 5 | yes |
| pack | 12 | Dumb Skeleton (226) | 281.4, -29.8, -91.7 | 333 | hide 4 | 2 | - | yes |
| pack | 13 | Dumb Skeleton (226) | 264.3, -29.8, -74.0 | 48 | hide 4 | 2 | - | yes |
| pack | 14 | Dumb Skeleton (226) | 301.5, -29.8, -38.0 | 233 | hide 4 | 2 | - | yes |
| pack | 15 | Dumb Skeleton (226) | 143.8, -29.8, -97.3 | 6 | hide 5 | - | 6 | yes |
| pack | 16 | Skeleton Fighter (227) | 361.7, 0.0, 144.3 | 285 | sentry | 6 | 32 | yes |
| pack | 17 | Skeleton Fighter (227) | 362.0, 0.0, 171.9 | 262 | hide 0 | 6 | 33 | yes |
| pack | 18 | Skeleton Archer (224) | 92.3, 14.0, 176.9 | 120 | sentry | - | 34 | yes |
| pack | 19 | Dumb Skeleton (226) | 256.5, 0.0, 150.8 | 279 | hide 4 | - | - | yes |
| pack | 20 | Dumb Skeleton (226) | 297.8, 0.0, 165.1 | 245 | hide 4 | - | - | yes |
| pack | 21 | Skeleton Archer (224) | 384.7, 11.2, 158.4 | 274 | sentry | 6 | - | yes |

#### Pack 1250, Werelupe Woods

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 1 | Poison Spyder (235) | 1336.4, 128.9, -1442.0 | 158 | follow 3 | - | - | yes |
| pack | 2 | Werelupe Basher (240) | 1311.7, 116.6, -1735.4 | 53 | patrol 0 | - | 8 | yes |
| pack | 3 | Werelupe Basher (240) | 1294.3, 116.6, -1508.0 | 236 | patrol 1 | - | 9 | yes |
| pack | 4 | Werelupe Basher (240) | 1088.2, 142.1, -1798.4 | 53 | patrol 3 | - | 10 | yes |
| pack | 5 | Werelupe Bone Thrower (241) | 1056.1, 114.4, -1517.6 | 72 | hide 18 | - | 11 | yes |
| pack | 6 | Werelupe Basher (240) | 1045.9, 120.0, -1543.7 | 34 | hide 12 | - | 12 | yes |
| pack | 7 | Werelupe Basher (240) | 1181.1, 116.6, -1373.6 | 34 | sentry | - | 13 | yes |
| pack | 8 | Werelupe Basher (240) | 1170.6, 166.6, -1928.2 | 323 | wander 500 | - | 14 | yes |
| pack | 9 | Werelupe Basher (240) | 1170.3, 167.9, -1940.5 | 323 | wander 500 | - | 15 | yes |
| pack | 10 | Werelupe Bone Thrower (241) | 1228.6, 190.6, -2007.4 | 7 | sentry | - | 16 | yes |
| pack | 11 | Poison Spyder (235) | 1306.1, 124.0, -1417.0 | 0 | hide 10 | - | 17 | yes |
| pack | 12 | Poison Spyder (235) | 1290.2, 126.1, -1380.3 | 0 | hide 10 | - | 18 | yes |
| pack | 13 | Poison Spyder (235) | 1224.8, 124.0, -1381.8 | 0 | hide 10 | - | 19 | yes |
| pack | 14 | Poison Spyder (235) | 1255.2, 124.0, -1371.3 | 0 | hide 10 | - | 20 | yes |
| pack | 15 | Poison Spyder (235) | 1229.5, 124.0, -1435.4 | 0 | hide 10 | - | 21 | yes |
| pack | 16 | Poison Spyder (235) | 1199.0, 122.3, -1742.2 | 0 | hide 10 | - | 22 | yes |
| pack | 17 | Poison Spyder (235) | 1179.6, 147.6, -1694.7 | 0 | hide 10 | - | 23 | yes |
| pack | 18 | Sludgy (231) | 1149.2, 113.7, -1411.0 | 0 | hide 16 | - | 24 | yes |
| pack | 19 | Sludgy (231) | 1144.5, 112.0, -1437.5 | 52 | hide 16 | - | 25 | yes |
| pack | 20 | Sludgy (231) | 1179.5, 112.6, -1638.9 | 349 | hide 16 | - | 26 | yes |
| pack | 21 | Sludgy (231) | 1259.0, 111.7, -1687.5 | 61 | patrol 2 | - | 27 | yes |
| pack | 22 | Sludgy (231) | 1335.4, 113.7, -1349.7 | 250 | hide 16 | - | 28 | yes |
| pack | 23 | Sludgy (231) | 1362.5, 107.9, -1397.8 | 288 | hide 16 | - | 29 | yes |
| pack | 24 | Sludgy (231) | 1344.2, 108.8, -1555.4 | 9 | hide 16 | - | 30 | yes |
| pack | 25 | Sludgy (231) | 1319.8, 109.6, -1644.6 | 131 | hide 16 | - | 31 | yes |
| pack | 26 | Swamp Crokabek (138) | 1182.7, 145.7, -1492.2 | 346 | hide 12 | - | 32 | yes |
| pack | 27 | Swamp Crokabek (138) | 1105.1, 147.0, -1726.1 | 0 | hide 12 | - | 33 | yes |
| pack | 28 | Swamp Crokabek (138) | 1144.4, 131.3, -1678.7 | 313 | hide 12 | - | 34 | yes |
| pack | 29 | Swamp Crokabek (138) | 1421.7, 143.9, -1740.9 | 270 | hide 12 | - | 35 | yes |
| pack | 30 | Swamp Crokabek (138) | 1487.7, 137.0, -1741.5 | 292 | hide 12 | - | 36 | yes |

#### Pack 1253, Werelupe Sinkholes

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Giant Slorg (230) | 178.5, 60.0, -77.5 | 279 | wander 20 | - | - | yes |
| pack | 1 | Sludgy (231) | -64.3, 60.0, -91.1 | 56 | wander 35 | - | - | yes |
| pack | 2 | Sludgy (231) | -54.3, 60.0, -57.3 | 75 | wander 30 | - | - | yes |
| pack | 3 | Sludgy (231) | -57.3, 60.0, -29.0 | 108 | wander 20 | - | - | yes |
| pack | 4 | Sludgy (231) | -2.7, 60.0, -78.0 | 327 | wander 50 | - | - | yes |
| pack | 5 | Sludgy (231) | -5.5, 60.0, -8.9 | 234 | wander 25 | - | - | yes |
| pack | 6 | Sludgy (231) | 125.9, 60.0, -131.3 | 348 | wander 30 | - | - | yes |
| pack | 7 | Spyder (234) | 92.6, 60.0, -48.4 | 203 | hide 25 | - | - | yes |
| pack | 8 | Spyder (234) | 55.6, 60.0, -154.9 | 37 | hide 25 | - | - | yes |
| pack | 9 | Spyder (234) | -32.9, 60.0, -173.5 | 58 | hide 25 | - | - | yes |
| pack | 10 | Spyder (234) | 104.4, 60.0, -29.8 | 203 | hide 25 | - | - | yes |

#### Pack 1255, burrow passages

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Spyder (234) | 927.6, 138.0, -1853.7 | 92 | hide 15 | - | - | yes |

#### Pack 1257, Werelupe Graveyard

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 1 | Dumb Skeleton (226) | 1705.1, 134.0, -1773.0 | 217 | hide 6 | 1 | 2 | yes |
| pack | 2 | Dumb Skeleton (226) | 1692.1, 134.0, -1769.2 | 217 | hide 6 | 1 | 3 | yes |
| pack | 3 | Dumb Skeleton (226) | 1704.2, 134.0, -1787.7 | 246 | hide 6 | 1 | 4 | yes |
| pack | 4 | Dumb Skeleton (226) | 1679.1, 134.0, -1854.3 | 0 | hide 6 | - | 5 | yes |
| pack | 5 | Dumb Skeleton (226) | 1764.7, 134.0, -1840.1 | 288 | hide 6 | - | 6 | yes |
| pack | 6 | Dumb Skeleton (226) | 1627.8, 134.3, -1738.5 | 29 | hide 6 | - | 7 | yes |
| pack | 7 | Dumb Skeleton (226) | 1666.1, 134.3, -1695.5 | 261 | hide 6 | - | 8 | yes |
| pack | 8 | Dumb Skeleton (226) | 1574.0, 141.1, -1720.2 | 343 | hide 6 | - | 9 | yes |
| pack | 9 | Dumb Skeleton (226) | 1735.8, 134.2, -1733.9 | 273 | hide 6 | - | 10 | yes |
| pack | 10 | Restless Spirit (222) | 1695.2, 141.5, -1636.9 | 151 | wander 32 | - | 11 | yes |
| pack | 11 | Poison Spyder (235) | 1591.3, 152.4, -1785.0 | 43 | hide 16 | - | 12 | yes |
| pack | 12 | Poison Spyder (235) | 1611.1, 153.0, -1807.5 | 335 | hide 16 | - | 13 | yes |
| pack | 13 | Poison Spyder (235) | 1618.7, 150.7, -1634.7 | 70 | hide 16 | - | 14 | yes |
| pack | 14 | Poison Spyder (235) | 1771.1, 150.7, -1787.9 | 180 | hide 32 | - | 15 | yes |

#### Pack 1299, Endless Staircase

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 0 | Evil Harris (150) | -114.9, 27.1, -73.3 | 0 | wander 100 | - | - | yes |
| pack | 1 | Evil Harris (150) | -125.4, 29.3, -59.6 | 273 | wander 100 | - | - | yes |
| pack | 2 | Evil Harris (150) | -141.5, 34.4, -74.8 | 165 | wander 100 | - | - | yes |

#### Pack 1300, Palace Gardens

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 16 | 41 | Warrior (209) | -73.6, 1513.6, 48.3 | 344 | wander 10 | - | - | yes |
| 16 | 42 | Warrior (209) | -43.9, 1513.6, 98.5 | 344 | wander 10 | - | - | yes |
| 16 | 43 | Warrior (209) | 44.3, 1513.6, 4.0 | 344 | wander 10 | - | - | yes |
| 16 | 44 | Warrior (209) | 58.8, 1513.6, 111.6 | 344 | wander 10 | - | - | yes |
| 16 | 45 | Warrior (209) | -140.1, 1531.0, -80.7 | 344 | wander 10 | - | - | yes |
| 16 | 46 | Warrior (209) | 86.2, 1530.5, -51.7 | 344 | wander 10 | - | - | yes |
| 16 | 47 | Magician (202) | -0.2, 1514.1, 86.9 | 344 | wander 10 | - | - | none in pack |
| 16 | 48 | Magician (202) | -185.1, 1531.1, -30.1 | 344 | wander 10 | - | - | none in pack |
| 16 | 49 | Magician (202) | -114.1, 1531.0, -2.7 | 344 | wander 10 | - | - | none in pack |
| 16 | 50 | Magician (202) | 141.0, 1531.0, -24.3 | 344 | wander 10 | - | - | none in pack |
| 16 | 51 | Magician (202) | 178.8, 1531.0, -37.4 | 344 | wander 10 | - | - | none in pack |
| 16 | 52 | Brute (174) | 1.8, 1513.6, 41.2 | 344 | wander 10 | - | - | yes |
| 16 | 53 | Brute (174) | -111.4, 1532.8, -57.2 | 344 | wander 10 | - | - | yes |
| 16 | 54 | Brute (174) | 96.7, 1531.0, -113.7 | 344 | wander 10 | - | - | yes |

#### Pack 1327, Fyora's Library

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4 | 29 | Magician (200) | 78.7, 25.4, -32.5 | 195 | sentry | - | 0 | yes |
| 4 | 30 | Warrior (208) | 82.6, 40.7, -18.7 | 19 | sentry | - | 1 | yes |
| 4 | 31 | Warrior (209) | 57.7, 23.2, 58.3 | 137 | sentry | - | 2 | yes |
| 4 | 32 | Magician (198) | 46.2, 39.5, 68.6 | 311 | sentry | - | 3 | yes |
| 4 | 33 | Magician (197) | 16.4, 23.9, 80.5 | 104 | sentry | - | 4 | yes |
| 4 | 34 | Magician (199) | 1.5, 40.0, 85.0 | 273 | sentry | - | 5 | yes |
| 4 | 35 | Brute (173) | -41.3, 10.7, 71.0 | 338 | sentry | - | 6 | yes |
| 4 | 36 | Grunt (187) | -90.1, 10.7, 50.3 | 29 | hide 10 | - | 7 | yes |
| 4 | 37 | Grunt (184) | -101.9, 10.1, -8.8 | 29 | hide 15 | - | 8 | yes |
| 4 | 38 | Grunt (188) | -45.7, 10.1, -90.8 | 29 | hide 15 | - | 9 | yes |
| 4 | 39 | Grunt (185) | 69.5, 22.2, 76.7 | 314 | hide 15 | - | 10 | yes |
| 4 | 40 | Grunt (183) | 10.8, 10.5, 102.6 | 272 | hide 15 | - | 11 | yes |
| 4 | 41 | Brute (173) | 0.0, 13.8, -57.6 | 276 | patrol 3 | - | 12 | yes |
| 4 | 42 | Brute (171) | 0.0, 49.9, 57.0 | 276 | patrol 4 | - | 13 | yes |

#### Pack 1335, Fyora's Palace

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 28 | Warrior (204) | 0.0, 0.0, 0.0 | 0 | idle | - | 0 | yes |
| 2 | 29 | Grunt (183) | 0.0, 0.0, 0.0 | 0 | idle | - | 1 | yes |
| 2 | 30 | Artillery (162) | 0.0, 0.0, 0.0 | 0 | idle | - | 2 | yes |

#### Pack 1344, Palace, north wing

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 9 | Grunt (185) | 151.1, 18.3, -108.8 | 0 | wander 0 | - | - | yes |
| 1 | 10 | Grunt (189) | 110.3, 18.3, -245.0 | 0 | wander 0 | - | - | yes |
| 1 | 11 | Grunt (188) | 144.3, 18.3, -176.9 | 0 | wander 0 | - | - | yes |
| 1 | 12 | Warrior (209) | 15.5, 25.8, -185.0 | 0 | wander 0 | - | - | yes |
| 1 | 13 | Warrior (208) | 0.0, 7.4, -100.5 | 0 | wander 0 | - | - | yes |
| 1 | 14 | Archer (194) | 144.3, 18.3, -183.7 | 0 | wander 0 | - | - | yes |
| 1 | 15 | Archer (194) | 198.7, 18.3, -136.1 | 0 | wander 0 | - | - | yes |
| 1 | 16 | Archer (194) | 110.3, 18.3, -81.6 | 0 | wander 0 | - | - | yes |
| 1 | 17 | Archer (194) | 72.3, 51.7, -186.1 | 0 | wander 0 | - | - | no |

#### Pack 1428, Fyora's Tower

| Set | Entity | Kind (row) | Home | Facing | Start | Group | Drop | Mesh |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pack | 2, 3, 4, 5 | Warrior (204) | none | - | reserved | - | - | - |

### G3. Which script loads which set

A set stands in for the whole visit unless a line says otherwise. "Without keep" means the set is loaded but nobody in it is taken up by himself; the script brings each one.

| Pack | Test at the load | Sets |
| --- | --- | --- |
| 706 | 65 off; 65 on; 66 on; 67 on | 2; 3; 4; 5 |
| 714 | flags of the Drackonack hunt: neither 394 nor 395; only 394; both | 0; 1; none |
| 722 | 76 on: 3, and 4 with 562, 5 with 569. Only 75 on: 2. Neither: 1 | 7 (Tentacles) with 1 and 2. Set 6 (Eleanor) is loaded by nothing |
| 732 | 561 on and 562 off: 0, whose Giant Slorg sets 562 when it dies; else 1 | 0 or 1 |
| 735 | 75 or 76 on: 0. Before: 2. (Sets 1 and 3 ask for 530, which never comes) | scene sets 4 (serpent) and 5 (assassin) by script |
| 745 | 76 off: 0. 76 and 569 not both on: 1 | Fautt himself is in the pack |
| 750 | 76 off: 0 | three women in the pack |
| 753 | always 0 (2 asks for 427, which never comes) | 1 (assassin), without keep, while 256 on and 258 off |
| 758 | set 0 (ten Miamice) without keep, one of them at random; 12 (guards); zone places below | 1 to 11 |
| 772 | 591 on and 592 off: 2 (Kaherdin). Set 1 (five attackers) comes in his talk | set 0 (Prince Tourin) is loaded by nothing |
| 777 | 592 on and 593 off: 0 and 2. Else 1 and 4 | 3 (Kaherdin) when 591 is off, or during the fight visit |
| 784 | 590 on and 591 off | 0 (Red Jack) |
| 790 | nothing at the load | 1 at the way in and at the top of the lower hall, 0 in the lower hall; each replaces the other (part A, A11.1) |
| 793 | 417 on: 0. Else 1 | - |
| 800, 809 | 58 on: 4. Else 3 | - |
| 822 | 58 on: 12 (13 asks for 531, which never comes). Before: 3, 7 or 11 by the trigger stood in (upper, middle, lower) | one at a time |
| 837, 851 | nothing: the sets are on the disc, but no script starts to load them | - |
| 842 | 59 on: 6. 58 on: 7. Else 4 (Gershwin alone) | 2: the six villagers of the cloak scene |
| 859 | only after the finished Mote quest | 0, one more Mote on sale |
| 864 | 58 on: 0. Else 1, and a captive's set 2 to 8 near him | see part D, D4.2 |
| 874 | 58 on: 1. Else 0 | 2 while 291 off, 3 while 290 off |
| 880 | 51 on: 2 (Gord alone). 50 on: 1 (a Crokabek, Mortogs, a Whinny, Gord). Else 0 (six minions, Gord). So 0 to the serpent, 1 to the Black Knight, then 2 | 4 (three Dark Knights) by trigger while 296 off: the base set is emptied first. On leaving the volume 4 is emptied and the base set loaded anew, always, also with 296 on |
| 886 | first that holds: 51 on: 2 (brigands); 50 on: 1 (brigands, two Mortogs); 251 on: 0 (six minions); 250 on: 4; none: 5, the three guards | - |
| 893 | 7 (minions); 1 with neither 394 nor 395, 2 with 394 only, 3 with both | 6 Gershwin (525 on, 526 off); 11 Lodestone (524 on, 525 off, none held) |
| 906 | 405 on, 406 off, metal not held | 0, without keep, holds only the metal |
| 909 | 5 off: 3, 8, 14, 22. 5 on without the Rope Gun: 9, 15, 23. With it: 4, 10, 16 | 2 (three Whinnies) once, at the end of the thanks scene that gives the Rope Gun; on later loads they are gone |
| 934 | 5 off: 7. On: 8, and 2, 9, 10 by trigger, and 11 without keep (three brought) | - |
| 956 | 67 off: 9. On: 1, and 10, 11, 12 by trigger | - |
| 986 | 86 off: 0. On: none | - |
| 991 | 86 off: 8, and 9, 10 by trigger. On: 3, and 4, 6, 7 by trigger; 5 instead of 4 while 299 and 414 on and 417 off. Sets 0, 1 and 2 (Vernan, Luger, Zippy) are loaded by nothing | - |
| 1005, 1008, 1011, 1014, 1017, 1020 | 86 on: 1. Else 0 | - |
| 1023 | arrival without the cloak on: 5 s later the scene with 5 (Dark Knight), then 4 (Brutes) and 3 (Wizards). Arrival with the cloak on: no guard at all. 25 to 30 by trigger | cloak put on or taken off inside: 5 s later the scene again, then the guards are gone, or back |
| 1056 | 30 on: 6 | - |
| 1066 | 19 on: 2, and 4 (Prince) unless 414 | - |
| 1074 | 481 on and 482 off: 1. Else 0 | - |
| 1083 | 4; set 0 (three brigands) without keep, one by each of three trapdoors | - |
| 1091 | the state of the Spires room: 3 at every start, then 0 to 3 by the button pressed. The old set goes at the press, the new one comes when the pillars are at rest | exactly one of 0 to 3 |
| 1096 | 45 off: 0 (the Draik with loose Motes) for his fight | - |
| 1098 | 1 | - |
| 1122 | 0; then 3, 4, 5, one wave after another (part F, F5.2) | - |
| 1131 | 203 on: 0, which holds only the Knight's Plate for sale | Inga herself is in the pack |
| 1133, 1136, 1140, 1143 | 10 on: 1, so always in this act (the keepers, G7.12) | - |
| 1152, 1156, 1159, 1163 | 2; 1; 2; 2 and, while 29 off, 5 (Harlag) | - |
| 1184 | before 84: 17 to 21 by trigger, 22 instead of 21 while 512 on and 513 off. After: 23, 24, 26, 27, 28, with 25 and 29 as the same variants | 30 (petpet) after 84 |
| 1217 | 83 on: 1 (Juppie) | - |
| 1220, 1225 | 84 on: 3. Else 2 | - |
| 1230 | 3; and 6 (stall goods) | - |
| 1238 | 50 on: 3, and 1 while 567 on and 568 off, else 2. Off: 0 | 4 (Posies) while 578 on, 579 off |
| 1251 | 0 (wand at one of two prices) | - |
| 1257 | 0 (assassin) without keep, for the scene | - |
| 1300, 1327, 1335, 1344 | 16 and 2; 4; 2; 1 | - |

**Places by trigger (758, 991, 1023).** On the first tick of the contact a script thread waits until a character place is free, then loads the group. Leaving the volume empties the place. Some volumes own several groups: they begin with a random one, load it without keep, wait 150 ticks, and go on to the next when all its people have finished their walk. So a crowd changes when the player leaves and returns, and two quick changes of volume can leave a square empty for a moment.

**Enemies the script refuses.** These stand in the data but are not taken up by walking near: the Plague Serpent (735, entity 73), the Undead Draik (1096, entity 0) until its fight, the three Tentacles and the first captive of the nest (1217, entities 0 to 3) while 83 is on, until the fight's own script brings them (part C, C12), and the three people of the Castle Courtyard (1056, entities 0 to 2) with the Mortog beside them while 30 is on.

### G4. Wake and notice values

How the numbers are used: SPEC-0069, part H, "H4. The notice test, exactly". In short: attention roll; the edges times the gait factor (0.7 standing, 1.5 walking, 1.75 running); nearer than the near edge is always seen; between the edges the chance runs in a straight line; half outside the view cone; a wall counts unless the last column says yes.

"Shown" kinds are drawn and can be hit at their post. "Hidden" kinds are not drawn, cannot be hit and are walked through until they notice. "Flies" means that the kind uses the flying mesh.

| Kind (row) | Health | Type | Attention | Near to far | Chance near, far | Half view angle | Through walls | Search ticks |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Biting Spellbook (134) | 35 | shown, flies | 50 | 10 to 40 | 80, 10 | 45 | no | 0 |
| Crokabek (136) | 25 | shown, flies | 50 | 10 to 60 | 80, 10 | 45 | no | 120 |
| Mountain Crokabek (137) | 55 | shown, flies | 50 | 10 to 60 | 80, 10 | 45 | no | 120 |
| Swamp Crokabek (138) | 35 | shown, flies | 50 | 10 to 60 | 80, 10 | 45 | no | 120 |
| Dark Knight (139) | 150 | shown | 100 | 10 to 50 | 50, 40 | 22.5 | no | 180 to 300 |
| Spirit Sword (140) | 50 | shown | 100 | 10 to 50 | 50, 40 | 22.5 | no | 180 to 300 |
| Spirit Sword (141) | 65 | shown | 100 | 10 to 50 | 50, 40 | 22.5 | no | 180 to 300 |
| Death Knight (143) | 200 | shown, flies | 90 | 1 to 10 | 1, 90 | 45 | yes | 60 to 240 |
| Drackonack (144) | 55 | shown | 75 | 3 to 50 | 65, 10 | 22.5 | no | 60 to 240 |
| Giant Drackonack (145) | 300 | shown | 75 | 3 to 50 | 65, 10 | 22.5 | no | 60 to 240 |
| Flower Monster (147) | 23 | shown | 75 | 3.5 to 50 | 70, 10 | 45 | no | 0 |
| Flower Monster (149) | 16 | shown | 100 | 1 to 10 | 90, 10 | 45 | yes | 0 |
| Evil Harris (150) | 75 | shown | 100 | 1 to 30 | 75, 5 | 22.5 | no | 30 to 60 |
| Bandit (151) | 60 | shown | 90 | 1 to 30 | 70, 5 | 45 | no | 60 to 240 |
| Thief (152) | 50 | shown | 60 | 3 to 30 | 60, 10 | 22.5 | no | 60 to 240 |
| Rogue, also Red Jack and Darrick (153) | 80 | shown | 75 | 10 to 60 | 75, 10 | 22.5 | no | 60 to 240 |
| Thug (154) | 120 | shown | 100 | 5 to 40 | 90, 10 | 45 | no | 60 to 240 |
| Ixi Archer (156) | 65 | shown | 100 | 5 to 60 | 80, 30 | 22.5 | yes | 60 to 240 |
| Dark Ixi Archer (158) | 200 | shown | 75 | 5 to 70 | 80, 30 | 22.5 | no | 60 to 240 |
| Ixi Spearman (159) | 50 | shown | 75 | 5 to 30 | 50, 10 | 45 | no | 60 to 240 |
| Dark Ixi Spearman (161) | 170 | shown | 100 | 5 to 70 | 90, 10 | 45 | no | 60 to 240 |
| Artillery (162, 163, 165) | 300 | hidden | 75 | 3.5 to 200 | 80, 30 | 22.5 | no | 60 to 240 |
| Brute (169 to 174) | 300 | hidden | 80 | 5 to 20 | 90, 10 | 22.5 | no | 15 to 45 |
| Grunt (183 to 189) | 50 | hidden, flies | 90 | 0 to 20 | 98, 50 | 60 | no | 60 to 240 |
| Archer (190) | 40 | hidden, flies | 90 | 5 to 80 | 98, 50 | 60 | yes | 30 to 120 |
| Archer (191 to 196) | 40 | hidden, flies | 90 | 10 to 100 | 98, 50 | 60 | yes | 30 to 120 |
| Magician (197 to 202) | 80 | hidden, flies | 90 | 3.5 to 50 | 70, 50 | 45 | yes | 60 to 240 |
| Warrior (204 to 210) | 100 | hidden | 80 | 10 to 30 | 90, 30 | 22.5 | no | 120 to 240 |
| Wizard (211, 213 to 216) | 200 | hidden, flies | 100 | 10 to 20 | 50, 100 | 22.5 | no | 60 to 240 |
| Wizard (212) | 200 | hidden, flies | 100 | 10 to 20 | 50, 90 | 22.5 | no | 60 to 240 |
| Plant Gunner (220) | 35 | shown | 100 | 5 to 100 | 70, 25 | 22.5 | no | 60 to 240 |
| Spore Monster (221) | 35 | shown | 100 | 5 to 120 | 70, 25 | 22.5 | no | 60 to 240 |
| Restless Spirit (222) | 75 | shown, flies | 100 | 3.5 to 50 | 70, 50 | 90 | yes | 30 to 120 |
| Skeleton Archer (224) | 50 | shown | 65 | 10 to 120 | 50, 100 | 90 | no | 60 to 120 |
| Skeleton Wizard (225) | 100 | shown | 100 | 10 to 120 | 50, 100 | 90 | no | 60 to 180 |
| Dumb Skeleton (226) | 50 | shown | 65 | 3 to 5 | 50, 1 | 22.5 | no | 60 to 120 |
| Skeleton Fighter (227) | 75 | shown | 80 | 3 to 5 | 75, 1 | 22.5 | no | 60 to 120 |
| Skull Spirit (228) | 300 | shown | 75 | 3.5 to 50 | 70, 10 | 22.5 | no | 60 to 240 |
| Slorg (229) | 75 | shown | 60 | 3 to 40 | 75, 10 | 45 | no | 30 to 120 |
| Giant Slorg (230) | 250 | shown | 100 | 5 to 70 | 99, 20 | 90 | no | 30 to 120 |
| Sludgy (231) | 80 | shown | 100 | 4 to 17 | 100, 50 | 45 | no | 30 to 120 |
| Spyder (234) | 25 | shown | 100 | 5 to 30 | 75, 25 | 45 | no | 60 to 120 |
| Poison Spyder (235) | 16 | shown | 100 | 5 to 30 | 75, 25 | 45 | no | 60 to 120 |
| Giant Spyder (236) | 150 | shown | 100 | 5 to 30 | 95, 40 | 45 | no | 60 to 120 |
| Tentacle (237) | 60 | shown | 100 | 5 to 40 | 90, 25 | 90 | no | 15 to 60 |
| Swamp Tentacle (238) | 75 | shown | 100 | 10 to 40 | 75, 25 | 90 | no | 60 to 240 |
| Tentacle (239) | 18 | shown | 100 | 5 to 40 | 90, 25 | 90 | no | 15 to 60 |
| Werelupe Basher (240) | 75 | shown | 75 | 1 to 100 | 70, 10 | 22.5 | no | 60 to 240 |
| Werelupe Bone Thrower (241) | 85 | shown | 80 | 1 to 100 | 80, 30 | 22.5 | no | 60 to 240 |
| Werelupe Elite (242) | 110 | shown | 100 | 1 to 100 | 90, 30 | 45 | no | 120 to 240 |

- **Spyders, Tentacles and burrowers** lie out of sight in the start "hide" although their row says shown. They come out by the wake distance of G2, not by the notice test.
- Wake distances are multiplied by the gait factor too: "hide 10" is 7 for a standing hero, 15 walking, 17.5 running, measured flat.
- With the Tattered Cloak on, nobody passes the wall test and the chances are halved (part D, D6). Wake by distance (hide) is not stopped by the cloak.
- The test passes on one tick of a cycle only, so an enemy a hero runs past in half a second may never react.

#### G4.1 Elements, shots that fly back, charges into the shield

From the disc (High). What an element does, with the Motes for each: SR 5. Six rows of a minion family are the six elements in order.

| Element | Kinds (rows) |
| --- | --- |
| none | Bandit, Thief, Rogue, Thug, Ixi Archer (156), Ixi Spearman (159), all Skeletons (224 to 227) |
| 1, fire | Drackonack, Giant Drackonack, Werelupe Basher, Bone Thrower and Elite; Artillery 162, Brute 169, Grunt 183, Archer 190, Magician 197, Warrior 204, Wizard 211 |
| 2, earth | Flower Monster 149, Plant Gunner, Spore Monster, Sludgy, Spyder, Poison Spyder, Giant Spyder, Tentacle (237, 239); Artillery 163, Brute 170, Grunt 184, Archer 191, Magician 198, Warrior 205, Wizard 212 |
| 3, light | Spirit Sword (140, 141), Evil Harris; Brute 171, Grunt 185, Archer 192, Magician 199, Warrior 206, Wizard 213 |
| 4, water | Flower Monster 147, Slorg, Giant Slorg, Swamp Tentacle; Artillery 165, Brute 172, Grunt 186, Archer 193, Magician 200, Warrior 207, Wizard 214 |
| 5, air | Biting Spellbook, all Crokabeks, Skull Spirit; Brute 173, Grunt 187, Archer 194, Magician 201, Warrior 208, Wizard 215 |
| 6, dark | Dark Knight, Death Knight, Dark Ixi Archer (158), Dark Ixi Spearman (161), Restless Spirit; Brute 174, Grunts 188 and 189, Archers 195 and 196, Magician 202, Warrior 209, Wizard 216 |
| 7 | Warrior 210 only (one, in 886): just Nova and Supernova hurt him more |

**Shots that fly back** when the hero guards toward them with a fitting Mote in the shield. The damage is before shield and armour, and is also what the shooter takes:

| Mote in the shield | Shooter, damage of the shot, his health |
| --- | --- |
| any | Thief 7 of 50; Ixi Archer 5 of 65; Skeleton Archer 50 of 50, so **his own arrow kills him**; Skeleton Wizard 50 of 100 |
| the shooter's own element, or Nova, Supernova | every Minion Archer 10 of 40; Magicians 197 to 199, 201 and 202 25 of 80; Artillery 4 of 300 for each shell; Wizards 212, 214 and 216 at most 10 of 200; Plant Gunner 16 of 35; Skull Spirit 30 or 40 of 300; Slorg 15 of 75; Giant Slorg 25 of 250; Bone Thrower 25 of 85 |
| none, never | the lobs of Sludgy, Flower Monster 149, Dark Ixi Archer, Spore Monster and Wizards 211 and 215; the seeker of Wizard 213 |

**A charge stopped by the shield.** The rule of SR 5, that a charge runs on, holds for all kinds but these:

| Kind | What it does when the hero's guard stops its charge |
| --- | --- |
| Slorg, Giant Slorg | stands still and **staggers for about 122 ticks**: the best moment to strike |
| Crokabek (136), the stealing swoop | plays its recoil clip and flies on until its way is used up; it steals nothing |
| Death Knight (143) | plays his "stopped" clip, then glides on to the end of his way |

### G5. Sleepers, idlers, and enemies without a mesh

#### G5.1 Enemies that only an alarm or a script can wake

| Pack, set | Entity | Home (x, z) | Who wakes it |
| --- | --- | --- | --- |
| 796 | Spyders 2, 3 | (2270, -379), (2272, -390) | Giant Spyder 1, a patrol, group 0 |
| 796 | Spyder 26 | (2564, -422) | Spyder 27 (hide 10), group 2 |
| 796 | Spyder 29 | (2786, -312) | Spyder 30 (hide 10), group 4 |
| 886, set 1 | Thug 11, hide 0 | (1130, -890) | Rogue 9 or Thug 10, sentries, group 3 |
| 1023, set 5 | Dark Knight 30 idle | (66, 608) | only there for the scene |
| 1249 | Skeleton Fighter 1 | (150, -67) | Skeleton Fighter 0 (hide 18), group 3 |
| 1249 | Skeleton Fighter 17 | (362, 172) | Fighter 16 or Archer 21, sentries, group 6 |
| 735, set 2 | Sludgies 50, 51, 52 idle | (3253, -537), (3281, -520), (3301, -543) | the script wakes the first two; the third hears their alarm, group 1 |
| 777, set 2 | Thugs 6, 8 and Rogues 9, 10 idle | the throne steps | Thug 7 (hide 40), group 3 |
| 906 | Skeleton Fighter 2, hide 0 | (300, 768) | nobody: no group, no script order. Inert for good |
| 1081 | Restless Spirits 5, 7, 10; Spirit Swords 8, 9, 11; all hide 0 | the crypt's side rooms | nobody: no group and no script order. They stay away for good; the ones a player meets there are 0 to 4 and 6 |
| 874 | Archers 0 to 2, or 3 to 5, idle | the cell | a hit |
| 1080 | Poison Spyder 17, Spyder 21, Giant Spyder 22, idle | (-216, -127), (175, 57), (199, 130) | a hit |
| 1139 | Gil, Drool, Lump | the den | a hit; they are talkers |
| 1159, set 2 | Grunts 2, 3 idle | (-40, -77), (-82, -85) | a hit cannot reach them while hidden: they stay out of sight for good |
| 822, set 3 | Spearmen 24, 25 idle | the lift | the guards' scene makes them hostile |
| 1335, set 2 | Warrior 28, Grunt 29, Artillery 30 idle | (0, 0) | nobody: hidden, idle, no group. Never seen |

An idle member of a group answers an alarm like a sentry of a shown kind: it plays its alert and fights, with no notice roll, 0 to 46 ticks after the post. **So all three Sludgies of the ambush in 735 end up fighting**, although the script names only two: 50 and 51 play their alert first and fight about 218 ticks after the order, 52 about 436 to 482 ticks after it (part B, B2.2).

**Groups also hold each other back.** A hidden kind that has an alarm group does not notice the hero while a hidden kind of a different group fights or searches (SPEC-0069, part H, H4, step 1). It hears its own group's alarm all the same, and those with the start "hide" come out as always. In this act it matters for the grouped sentries, wanderers and patrols of 880 set 0, 886 set 0, 909 set 3, 986, 991 set 8, 1066, 1230 and 1238 set 0. Without this rule all groups of a place attack at once.

#### G5.2 Followers

| Pack, set | Who | Follows |
| --- | --- | --- |
| 1074 | Dumb Skeletons 11 and 12 | another skeleton of the pack, 5 and 10 behind |
| 1250 | Poison Spyder 1 | the wild petpet of the pack, 3 behind |
| 880, set 1 | Mountain Crokabek 17 | an animal of the set, 30 behind |

A follower notices like a wanderer but **ignores alarms**. When its leader is gone, or when it was let go and taken up again, it wanders.

#### G5.3 Enemies with no mesh at home

"None in pack": the pack has no mesh of that kind at all.

| Pack | Set | Flyers | Walkers |
| --- | --- | --- | --- |
| 714 | 0 | - | Giant Drackonack 2 |
| 714 | 1 | - | Giant Drackonack 10 |
| 735 | 0 | Swamp Crokabek 10 | Swamp Tentacle 4, 5; Sludgy 12, 13 |
| 735 | 2 | - | Swamp Tentacle 37, 38 |
| 784 | 0 | - | Red Jack (none in pack) 0; he only talks |
| 790 | 0 | Spirit Sword 4 | - |
| 790 | 1 | - | Skeleton Archer 19 |
| 796 | pack | - | Giant Spyder 7; Spyder 24, 28 |
| 886 | 1 | - | Thug 11 |
| 893 | 7 | Archer 44; Grunt 53, 54, 56, 57 | - |
| 909 | 3 | Grunt (none in pack) 17, 18; Archer (none in pack) 20, 21, 22; Wizard (none in pack) 23 | - |
| 934 | 7 | Wizard 22; Grunt 28, 29, 31; Archer 30 | - |
| 956 | 9 | Wizard 37, 38, 41 | Warrior 31 |
| 986 | 0 | Magician 9 | Warrior 25 |
| 991 | 8 | Magician 21, 26 | - |
| 1023 | 5 | - | Dark Knight 30 |
| 1056 | 6 | Grunt 30, 31, 32, 33; Archer 34, 35, 36, 37 | - |
| 1078 | pack | - | Dumb Skeleton 2, 23, 28, 30 |
| 1090 | pack | Restless Spirit 4, 5, 6 | - |
| 1091 | 3 | Restless Spirit (none in pack) 13 to 22 | - |
| 1129 | pack | - | Giant Slorg 9 |
| 1159 | 2 | Grunt (none in pack) 2, 3 | - |
| 1171 | pack | - | Slorg 17 |
| 1184 | 17 | - | Flower Monster 131 |
| 1184 | 19 | Wizard 137, 144; Grunt 143 | - |
| 1184 | 23 | - | Flower Monster 170 |
| 1184 | 26 | - | Flower Monster 191, 192 |
| 1238 | 0 | Archer (none in pack) 9, 11, 12 | Warrior 10 |
| 1238 | 3 | Mountain Crokabek (none in pack) 25, 28 | - |
| 1300 | 16 | Magician (none in pack) 47, 48, 49, 50, 51 | - |
| 1344 | 1 | Archer 17 | - |

- **Flyers without a mesh** have none for their whole life, except where a script gives one (below). Archers, Wizards and Magicians stand and shoot, and vanish again after about 3 seconds when the hero is out of their band. Grunts fly off toward negative x and z. Rules: SPEC-0069, part H, "H5. In the fight".
- **Walkers without a mesh** (Brutes, Warriors, Skeletons, Drackonacks, Tentacles) stand a little beside the walk mesh. They fight what comes to them; a step has no route and goes toward negative x and z.
- **Where a script gives the mesh.** The table holds for the moment of arrival. Three places change it:
  - 822, 906, 956, 986 and 1098: on every tick the script asks again for each entity (ids 0 to 51 in 956) that still has no mesh. It takes, of the meshes of its kind over or under the spot where it is now, the one nearest in height, and keeps it for the rest of the visit. So **Warrior 31 of 956** walks off when he fights, comes over a walk mesh after 25 units, about 2 seconds, and from then on chases like any other. **Warrior 25 of 986** does so after 22 units. Wizards 37 and 41 of 956 drift from the start, because their patrol has no route either, and would reach a flying mesh after about 90 units. Wizard 38 and Magician 9 never come over one. (High for the rule, Medium for the distances.)
  - 1091, sets 0 to 2: the script hands each Spirit a **ground** mesh of the raised floor it haunts: set 0: 8, 9; set 1: 11, 10, 10, 10, 12, 10; set 2: 13, 13, 14, 15, 13, in the order of the ids. These thirteen chase and keep to their floor. For the ten of set 3 the script counts the set before it is loaded, gets 0, and gives nothing: they have no mesh.
  - 1122: mesh 0 for the King and the Sisters, 1 for the eight guards (part F, F4).
- 822: Dark Ixi Archer 57 (set 11) and Drackonack 63 (set 12) count as "yes" only because one triangle of mesh 17 is a single point, and such a triangle takes every place (SPEC-0018, edge cases). Without that quirk the Archer has no mesh. How he moves with it: Medium.
- Do not give the enemies of this table any other mesh "to repair" them. That makes them stronger than in the original.

#### G5.4 Reserved enemies and what brings them

| Pack | Reserved | Brought by |
| --- | --- | --- |
| 732 | 2 Sludgies | an object that breaks |
| 909, 934, 1184 set 19 | 4 Grunts each | Wizard of row 211, his thrown shot |
| 1230 | 12 Grunts | three Wizards of row 211 |
| 1230 | 2 Archers | **nobody: they never come.** The call of the Wizard of row 215 is switched off in his data; he only lobs |
| 1074 | 6 Dumb Skeletons, 2 Skeleton Fighters | eight breaking objects |
| 1080 | 4 Spyders, Poison Spyder, Giant Spyder, Restless Spirit | breaking objects |
| 1096 | 5 Sludgies | breaking objects |
| 1247 | 1 Restless Spirit | the breaking object at (-172, 13, -37) |
| 1248 | 2 Restless Spirits, one key | the breaking object at (-90, -12, 5) and the chest at (-59, 0, 104), mark 16, which lets one out together with its reward |
| 1184, sets 21, 22, 24, 25, 28, 29 | 5 Flower Monsters each | the Spore Monster's thrown seed |
| 1428 | 4 Warriors | the Darkest Faerie |

**Shared kill marks.** In 714, 732, 772, 893, 934, 1066, 1074, 1091 and 1257 the kill mark of a character that comes with the pack is also the mark of a set character (SPEC-0006, "Embedded ids that collide"). Two cases can be noticed (High for the rule, not watched):

- **732.** The first Sludgy out of the breaking object shares the mark of the Giant Slorg. Killing that Sludgy makes the Slorg count as dead: with 561 on, 562 comes at once, though the Slorg still fights. If the Sludgy was killed on an earlier visit whose marks were kept, the Slorg never appears and 562 comes at the load.
- **1091.** A killed Skull Spirit or Skeleton Wizard of the pack takes one Restless Spirit of a set with it, and the other way round: 23, 24, 25, 26 with 0, 1, 2, 3; 34, 35, 36 with 11, 12, 13. The Skeleton Archers and the Fighter share marks too, but they rise again whatever the mark says.

**Where and how they come (High).**

| Called by | Place | Start |
| --- | --- | --- |
| Wizard 211 | where his thrown shot touches the ground or a wall: he aims at the hero's feet, and it comes down 1.0 to 1.5 short. A shot that ends in the air brings nobody | plays the appearing animation (Grunt 65 ticks); can be hit in it; fights after it |
| Spore Monster | the same, where the seed lands | the plant fights at once |
| breaking object | at the object, looking its way | appearing animation if it has one, then fights |
| chest of 1248 | where the reward falls, facing against the opening direction (SPEC-0048, Lock chests, step 6) | the same |
| the Darkest Faerie in 1428 | at the hero's own place when her calling orb reaches him, facing against his look; no more once level state 2 is on | the Warrior plays the appearing animation (77 ticks) and can be hit in it |

None of them needs a notice test. A reserved one can be used again as soon as its body is gone. A breaking object with no free one left brings nobody. Rules: SPEC-0029, "31. Spawn by key (summons)".

### G6. Which scripts give orders to enemies

| Pack | When | Order | Ends when |
| --- | --- | --- | --- |
| 886 | first load | Archers 16 and 17 and Brute 18 made visible, then 16 and 17 hostile. 18 gets no hostile order | all three killed: 250 |
| 735 | end of the assassin's scene | hostile: 12, 51, 50. 12 is not loaded then, so that order does nothing | no test |
| 757 | trigger 1, once (664) | 14, 15, 16 hostile, doors shut | all three killed |
| 757 | triggers 4 to 11 | one each: 2 to 9 hostile | - |
| 772 | Kaherdin's talk (592) | attackers 9 to 13 held for the walk in, then hostile | no test |
| 777 | visit with 592 on, 593 off | none; Thug 7 wakes by distance and the rest by alarm | 6 to 10 all killed: 593 |
| 822 | trigger 4 of the upper part, once | 24 and 25 hostile after their talk | - |
| 880 | trigger while 296 off | base set emptied, set 4 loaded; no hostile order (part B, B6.2) | 21, 22 and 23 killed: 296 |
| 1081 | trigger 2 | Death Knights 12, 13, 14 hostile on every tick on which they are not yet fighting | all three no longer in play: 313, 41 |
| 1083 | three trapdoor triggers | one brigand each | - |
| 1122 | the trap | each wave: hostile, then visible. Hostile before visible gives only an alert to these hidden kinds, so each still needs a notice pass. The orders of the second wave name 14, 15 and once more 13, which is gone; **Brute 16 gets none** and comes by his own notice (part F, F5.2) | wave killed, tested every 5 ticks; 3.0 s between waves |
| 1247 | trigger 4 | none in effect: the script orders Death Knight 10 only when he already counts as dead. He comes by distance (hide 4) | item 29 held |
| 1257 | trigger 0 | Skeleton 3 hostile during the scene, 1 and 2 at its end; 676 | no test |
| 1335 | per tick | the Kekou's walk; no enemy | - |

No other script of the act orders an enemy. In every other pack an enemy wakes by its own rules, and **no door, flag or journal row waits for it**, except: Giant Slorg of 732 (562) and the kill drops that are keys of the story (part E).

**Kills that count** are the kill marks of the set: an enemy let go alive beyond 280 has none. Leaving a wave fight alive is impossible in 1122; in 886 a guard can be let go and is back at full health.

**What keeps a kill.** The full rule stands in SPEC-0069, part C, section C11, "Killed minions". For this act (High):

| How the pack is left | Its killed enemies at the next visit |
| --- | --- |
| It stays in memory: the hero is next door, or in a house | stay dead |
| Its set is thrown out and read again, by a trigger or a flag | stay dead: the mark belongs to the pack |
| A save, then a load of it | stay dead, for every pack that was in memory at the save |
| A load that a script asks for (town doors, crypts, mine lift, nest, vault) | stay dead in the outdoor pack that is replaced |
| On foot, until another pack takes its place | all back |
| Out of a house, or out of a passage that is replaced | all back in the house or passage |
| By a movie that brings back a pack | all back in the pack that is read again |

Dumb Skeletons (226), Skeleton Archers (224) and Skeleton Fighters (227) are back at every load, killed or not.

### G7. People and what they say

Rules of a talk: SPEC-0022, "Conversations" and "Line rotation patterns". Every person keeps one step counter; it starts again when his set of lines changes and at every load. Tables read from left to right: the first condition that holds is used.

| Pack | Set | Entity | Who | Place | Facing | Start |
| --- | --- | --- | --- | --- | --- | --- |
| 722 | 1 | 3 | Oscar | 2463.6, 115.9, -1063.8 | 0 | walks path 0 |
| 722 | 1 | 4 | Calyn | 2504.8, 114.1, -1092.1 | 0 | walks path 1 |
| 722 | 1 | 5 | Olga | 2594.9, 120.0, -1014.3 | 0 | walks path 2 |
| 722 | 1 | 6 | Finn | 2600.8, 120.0, -868.6 | 0 | walks path 2 |
| 722 | 2 | 7 | Oscar | 2463.6, 115.9, -1063.8 | 0 | walks path 4 |
| 722 | 2 | 8 | Calyn | 2504.8, 114.1, -1092.1 | 0 | walks path 5 |
| 722 | 2 | 9 | Olga | 2594.9, 120.0, -1014.3 | 0 | walks path 6 |
| 722 | 2 | 10 | Finn | 2600.8, 120.0, -868.6 | 0 | walks path 6 |
| 722 | 3 | 11 | Oscar | 2525.6, 114.2, -909.8 | 178 | stands |
| 722 | 3 | 12 | Arken | 2588.6, 120.0, -1024.6 | 269 | stands |
| 722 | 3 | 13 | Finn | 2608.1, 120.0, -873.8 | 0 | roams 10 |
| 722 | 3 | 14 | Chelsie | 2604.0, 120.0, -872.5 | 0 | roams 10 |
| 722 | 3 | 15 | Calyn | 2504.8, 114.1, -1092.1 | 0 | walks path 8 |
| 722 | 3 | 16 | Olga | 2594.9, 120.0, -1014.3 | 0 | walks path 9 |
| 722 | 4 | 17 | Haplo | 2532.4, 114.2, -918.2 | 0 | stands |
| 722 | 5 | 18 | Hank | 2562.1, 120.0, -994.9 | 0 | roams 10 |
| 722 | 6, never loaded | 19 | Eleanor | 2556.2, 120.0, -1023.9 | 0 | roams 10 |
| 732 | 0 | 1 | Haplo | 3842.7, -2.6, 3.1 | 0 | stands |
| 735 | 4 | 73 | Plague Serpent | 2158.3, 111.6, -3161.6 | 90 | stands |
| 735 | 5 | 74 | Gelert Assassin | 3248.4, 115.6, -527.8 | 155 | stands |
| 745 | pack | 3 | Apothecary Fautt | -1.8, 1.1, 4.9 | 92 | walks path 0 |
| 745 | 0 | 0 | Arken | -11.1, 2.3, 11.7 | 44 | pose |
| 745 | 0 | 1 | Eleanor | 8.6, 1.0, 7.3 | 217 | stands |
| 745 | 1 | 2 | Hank | 0.1, 2.0, 15.8 | 92 | pose |
| 748 | pack | 0 | Grimnar | -6.9, 1.5, 6.6 | 78 | stands |
| 749 | pack | 0 | Brigson | 3.7, 0.9, -10.0 | 0 | walks path 0 |
| 750 | pack | 0 | Whitney | 5.3, 0.0, 8.1 | 190 | roams 32 |
| 750 | pack | 1 | Lexa | -1.2, 0.0, -4.0 | 125 | walks path 0 |
| 750 | pack | 2 | Primrose | -4.7, 0.0, 6.2 | 125 | walks path 1 |
| 750 | 0 | 3 | Chelsie | 10.7, 0.0, 4.9 | 144 | walks path 2 |
| 752 | pack | 0 | Bridge Builder Brendel | -7.8, 1.1, 3.8 | 113 | walks path 0 |
| 753 | 0 | 5 | Guardsman Marrok | 1768.7, 92.3, -25.4 | 174 | stands guard |
| 753 | 0 | 6 | Guardsman Dubric | 1790.8, 92.3, -33.3 | 206 | stands guard |
| 753 | 1 | 8 | Gelert Assassin | 1806.6, 83.4, -150.8 | 347 | stands |
| 753 | 2 | 13 | Guardsman Dubric | 1790.8, 92.3, -33.3 | 206 | stands guard |
| 753 | 2 | 14 | Guardsman Marrok | 1768.7, 92.3, -25.4 | 174 | stands guard |
| 758 | 1 | 10 | Harry | 1881.4, 82.2, 235.2 | 172 | walks path 0 |
| 758 | 1 | 11 | Lady Margo | 1800.2, 82.2, 128.3 | 96 | roams 10 |
| 758 | 2 | 12 | Harry | 1881.4, 82.2, 235.2 | 172 | stands |
| 758 | 2 | 13 | Lady Margo | 1859.8, 84.9, 126.3 | 235 | stands |
| 758 | 3 | 14 | Lilly | 1857.1, 82.2, 183.0 | 0 | walks path 4 |
| 758 | 3 | 15 | Corwill | 1779.4, 82.2, 56.2 | 96 | walks path 5 |
| 758 | 4 | 16 | Minerva | 1823.5, 82.2, 214.0 | 68 | stands |
| 758 | 4 | 17 | Flaebert | 1909.0, 87.0, 94.1 | 268 | roams 10 |
| 758 | 5 | 18 | Lord Cedrick | 2006.8, 82.2, 377.2 | 332 | walks path 11 |
| 758 | 5 | 19 | Sir Caradoc | 1820.4, 82.1, 388.4 | 297 | stands |
| 758 | 6 | 20 | Gillian | 1923.9, 82.1, 327.3 | 161 | walks path 13 |
| 758 | 6 | 21 | Toby | 1957.3, 82.1, 336.3 | 339 | walks path 14 |
| 758 | 7 | 22 | Velhar | 2105.1, 88.6, 236.7 | 318 | stands |
| 758 | 7 | 23 | Lady Deborah | 2078.6, 89.4, 230.1 | 96 | roams 10 |
| 758 | 8 | 24 | Velhar | 2105.1, 88.6, 236.7 | 318 | stands |
| 758 | 8 | 25 | Lady Deborah | 2003.0, 90.7, 32.6 | 14 | stands |
| 758 | 9 | 26 | Syd | 2023.7, 88.1, 174.3 | 301 | stands |
| 758 | 9 | 27 | Cinthia | 2073.2, 92.0, 195.1 | 301 | roams 10 |
| 758 | 10 | 28 | Syd | 2023.7, 88.1, 174.3 | 301 | stands |
| 758 | 10 | 30 | Cinthia | 2073.2, 92.0, 195.1 | 301 | follows |
| 758 | 11 | 31 | Sir Drew | 1694.1, 86.6, 155.3 | 0 | walks path 17 |
| 758 | 12 | 32 | Guardsman Wallace | 1765.4, 82.2, 0.5 | 54 | stands |
| 758 | 12 | 33 | Guardsman Kris | 1797.8, 82.2, -13.6 | 0 | stands |
| 758 | 12 | 34 | Guardsman Lisle | 2023.8, 82.1, 429.5 | 209 | stands guard |
| 758 | 12 | 35 | Guardsman Piero | 1804.9, 82.2, 139.0 | 0 | walks path 19 |
| 758 | 12 | 36 | Guardsman Jack | 2017.6, 82.2, 416.7 | 0 | walks path 20 |
| 772 | pack | 2 | Lightkeeper Isaac | 3000.4, 113.1, 341.4 | 152 | walks path 1 |
| 772 | 0 | 1 | Prince Tourin | 2209.2, 84.1, 122.4 | 0 | walks path 0 |
| 772 | 2 | 14 | Sir Kaherdin | 2211.8, 79.2, 312.6 | 39 | stands |
| 776 | pack | 0 | Euseden | 0.0, 0.0, -9.7 | 0 | stands |
| 777 | 0 | 0 | Guardsman Burhold | -2.7, 31.2, -100.7 | 0 | stands |
| 777 | 0 | 1 | Herald Johfrit | 1.4, 31.1, -100.7 | 1 | stands |
| 777 | 0 | 2 | Guardsman Chester | 5.4, 31.2, -100.7 | 0 | stands |
| 777 | 1 | 3 | Herald Johfrit | 1.3, 30.1, -91.8 | 1 | walks path 0 |
| 777 | 1 | 4 | Guardsman Burhold | 6.5, 35.9, -156.0 | 325 | stands |
| 777 | 1 | 5 | Guardsman Chester | -4.1, 35.9, -156.1 | 26 | stands |
| 777 | 3 | 11 | Sir Kaherdin | -8.0, 38.0, -195.7 | 47 | stands |
| 777 | 4 | 12 | King Hagen the Wise | 1.4, 37.9, -199.4 | 0 | stands |
| 777 | 4 | 13 | Sir Drysdan | 15.0, 36.0, -174.5 | 269 | stands |
| 777 | 4 | 14 | Lore the Librarian | -111.8, 30.0, -57.5 | 76 | roams 100 |
| 777 | 4 | 15 | Lady Bovonova | -147.1, 30.0, -18.5 | 76 | roams 100 |
| 777 | 4 | 16 | Lord Sydney | -144.7, 30.0, -95.7 | 76 | roams 100 |
| 783 | pack | 0 | Mistress Marion | 15.6, 0.0, 2.9 | 158 | stands |
| 786 | pack | 0 | Sir Tallwick | -2.1, 0.0, -8.7 | 338 | stands |
| 787 | pack | 0 | Matkin | -7.5, 0.0, 2.1 | 111 | stands |
| 788 | pack | 0 | Sillin | -0.1, 0.0, -7.6 | 0 | stands |
| 789 | pack | 0 | Master Gerwuld | 21.3, 0.0, 0.0 | 272 | stands |
| 793 | 0 | 0 | Prince Tourin | 80.5, 58.3, -79.8 | 318 | stands |
| 793 | 0 | 1 | Princess Dona | 78.3, 58.5, -77.2 | 132 | stands |
| 793 | 1 | 2 | Princess Dona | 91.5, 58.4, -93.7 | 210 | stands |
| 822 | 3 | 26 | Otto the Old Miner | -281.6, 206.4, 2276.3 | 90 | stands |
| 842 | 2 | 21 | Mayor Jurgin | 12.8, 77.1, 1624.4 | 301 | stands guard |
| 842 | 2 | 22 | Rose | 5.7, 77.1, 1624.4 | 33 | stands guard |
| 842 | 2 | 23 | Giovanni the Explorer | 0.2, 77.1, 1628.1 | 46 | stands guard |
| 842 | 2 | 24 | Ingmar Anvilmaster | 12.4, 77.1, 1629.7 | 234 | stands guard |
| 842 | 2 | 25 | Serene | 7.1, 77.1, 1632.7 | 197 | stands guard |
| 842 | 2 | 26 | Ruffie | 3.5, 77.1, 1633.5 | 185 | stands guard |
| 842 | 4 | 34 | Gershwin | -11.9, 78.4, 1637.3 | 129 | stands |
| 842 | 6 | 41 | Tadd | 61.8, 77.1, 1612.1 | 254 | walks path 15 |
| 842 | 6 | 42 | Ruffie | 76.4, 77.1, 1617.6 | 244 | follows |
| 842 | 6 | 43 | Gershwin | 165.9, 99.3, 1664.0 | 325 | walks path 16 |
| 842 | 6 | 44 | Rose | 200.1, 77.1, 1559.4 | 300 | walks path 17 |
| 842 | 6 | 45 | Stanley | 105.3, 99.3, 1675.9 | 347 | roams 15 |
| 842 | 6 | 46 | Mayor Jurgin | 41.7, 99.3, 1724.6 | 240 | stands guard |
| 842 | 6 | 47 | Giovanni the Explorer | 177.6, 77.1, 1610.0 | 195 | roams 10 |
| 842 | 7 | 48 | Tadd | 174.8, 98.8, 1679.0 | 69 | stands |
| 855 | pack | 0 | Ingmar the Armourer | -1.2, -0.2, -30.1 | 0 | walks path 0 |
| 856 | pack | 0 | Brennan the Blacksmith | -0.2, 0.0, -31.7 | 0 | walks path 0 |
| 857 | pack | 0 | Serene | -0.3, -0.2, -19.2 | 0 | stands |
| 858 | pack | 0 | Elspeth the Food Shop Owner | -0.8, 0.0, -17.8 | 0 | stands guard |
| 859 | pack | 0 | Motara the Mote Merchant | 1.1, 0.1, -19.7 | 0 | stands |
| 864 | 2 | 42 | Otto the Old Miner | -977.0, 43.0, 2071.8 | 152 | stands guard |
| 864 | 3 | 43 | Mayor Jurgin | -896.9, 65.4, 2154.6 | 337 | stands guard |
| 864 | 4 | 44 | Ixi Chieftan | -798.6, 45.3, 2283.7 | 268 | stands |
| 864 | 5 | 45 | Smithy Brennan | -362.4, 46.0, 1709.9 | 296 | stands guard |
| 864 | 6 | 46 | Elspeth | -309.7, 44.4, 1846.3 | 201 | stands guard |
| 864 | 7 | 47 | Giovanni the Explorer | -741.4, 54.4, 1673.7 | 115 | stands guard |
| 864 | 8 | 48 | Stanley | -1075.1, 33.8, 2067.7 | 140 | stands guard |
| 874 | 2 | 6 | Otto the Old Miner | -1044.8, 46.6, 1826.7 | 93 | stands |
| 874 | 3 | 7 | Elspeth | -1085.6, 33.4, 1823.9 | 269 | stands |
| 880 | 0 | 3 | Gord the Merchant | 1824.8, 164.7, -937.7 | 0 | walks path 0 |
| 880 | 1 | 7 | Gord the Merchant | 1824.8, 164.7, -937.7 | 0 | walks path 3 |
| 880 | 2 | 19 | Gord the Merchant | 1824.8, 164.7, -937.7 | 0 | walks path 5 |
| 893 | pack | 59 | Douglas the Drackonack Hunter | 756.4, 57.3, 836.6 | 184 | stands guard |
| 893 | 6 | 41 | Gershwin | 497.0, 89.7, 967.0 | 163 | stands |
| 909 | 4 | 31 | Lucy | -1860.4, 45.5, 1131.5 | 346 | stands |
| 909 | 8 | 35 | Lucy | -1840.5, 50.0, 1116.9 | 0 | follows |
| 909 | 9 | 36 | Lucy | -1835.2, 50.0, 1182.7 | 21 | stands |
| 909 | 10 | 37 | Patricia | -1937.5, 50.0, 1170.6 | 0 | stands |
| 909 | 14 | 41 | Patricia | -1938.2, 50.0, 1165.3 | 231 | walks path 8 |
| 909 | 15 | 42 | Patricia | -1835.7, 50.0, 1186.5 | 56 | stands |
| 909 | 16 | 43 | Hubert | -1923.4, 50.0, 1082.0 | 346 | stands |
| 909 | 22 | 49 | Hubert | -1932.6, 50.0, 1094.2 | 273 | walks path 15 |
| 909 | 23 | 50 | Hubert | -1836.7, 50.0, 1188.4 | 79 | stands |
| 934 | 2 | 4 | Old Man Boggs | -1084.0, 65.4, 1256.7 | 302 | roams 100 |
| 934 | 9 | 40 | Farmer Tessa | -1309.9, 40.3, 1099.6 | 63 | stands |
| 934 | 10 | 41 | Farmer Addison | -1224.2, 45.7, 1390.2 | 269 | stands |
| 934 | 11 | 42 | Claire | -1402.5, 41.1, 1302.5 | 146 | roams 100 |
| 934 | 11 | 43 | Luke | -1399.4, 42.9, 1304.0 | 146 | roams 100 |
| 934 | 11 | 44 | Peter | -1406.4, 42.6, 1303.1 | 146 | roams 100 |
| 956 | 1 | 1 | Illusen the Earth Faerie | -582.6, 121.5, -493.1 | 217 | stands guard |
| 956 | 10 | 45 | Hat-Maker Celestia | -124.6, 35.1, -736.5 | 327 | stands guard |
| 956 | 10 | 46 | Killian | -348.3, 37.7, -724.4 | 128 | roams 10 |
| 956 | 11 | 47 | Illusen the Earth Faerie | -582.6, 121.5, -493.1 | 217 | stands guard |
| 956 | 11 | 48 | Random | -650.2, 67.3, -607.4 | 64 | roams 10 |
| 956 | 12 | 49 | Farmer Galvin | -634.9, 0.2, -452.0 | 191 | roams 10 |
| 956 | 12 | 50 | Myrtle | -543.3, 10.8, -961.7 | 62 | roams 10 |
| 956 | 12 | 51 | Caleb | -560.8, -4.9, -709.4 | 311 | roams 10 |
| 984 | pack | 0 | Florindil | -9.0, 0.0, -3.7 | 83 | stands |
| 989 | pack | 0 | Black Knight | 0.0, 0.0, 4.1 | 180 | stands |
| 991 | 0, never loaded | 1 | Vernan | 1380.2, 41.7, -308.9 | 243 | stands guard |
| 991 | 1, never loaded | 2 | Luger the Swift | 1380.2, 41.7, -308.9 | 243 | stands guard |
| 991 | 2, never loaded | 3 | Zippy | 1380.2, 41.7, -308.9 | 243 | stands guard |
| 991 | 3 | 4 | Guardsman Melyn | 1287.5, 36.9, -399.1 | 153 | stands guard |
| 991 | 3 | 5 | Guardsman Kaethor | 1315.0, 36.9, -385.2 | 153 | stands |
| 991 | 3 | 6 | Guardsman Tonkin | 1143.8, 78.2, -149.6 | 153 | stands |
| 991 | 3 | 7 | Guardsman Palk | 1286.9, 52.1, -295.6 | 63 | walks path 1 |
| 991 | 3 | 8 | Guardsman Alfred | 1340.9, 36.9, -447.5 | 333 | stands |
| 991 | 4 | 9 | Sir Jaceus | 1304.8, 36.9, -416.3 | 153 | roams 15 |
| 991 | 4 | 10 | Ironscale | 1342.7, 36.9, -405.8 | 153 | roams 15 |
| 991 | 4 | 11 | Lord Ulaf | 1391.8, 41.7, -378.4 | 153 | walks path 3 |
| 991 | 5 | 12 | Sir Jaceus | 1304.8, 36.9, -416.3 | 153 | roams 2 |
| 991 | 5 | 13 | Ironscale | 1342.7, 36.9, -405.8 | 153 | roams 15 |
| 991 | 5 | 14 | Prince Tourin | 1311.6, 36.9, -395.6 | 153 | stands |
| 991 | 6 | 15 | Steen | 1256.6, 52.4, -286.8 | 171 | stands |
| 991 | 6 | 16 | Lady Marissa | 1231.5, 52.4, -351.6 | 290 | stands |
| 991 | 6 | 17 | Monty | 1280.1, 62.5, -279.1 | 243 | stands |
| 991 | 7 | 18 | Warren | 1244.8, 78.2, -129.5 | 236 | roams 15 |
| 991 | 7 | 19 | Hiergard | 1367.6, 66.5, -209.7 | 63 | walks path 5 |
| 991 | 7 | 20 | Lord Sorguld the Humble | 1140.7, 78.2, -162.7 | 65 | walks path 6 |
| 991 | 9 | 40 | Sir Jaceus | 1304.7, 36.9, -399.1 | 153 | walks path 20 |
| 991 | 10 | 41 | Lady Marissa | 1266.4, 52.1, -333.2 | 313 | roams 20 |
| 991 | 10 | 42 | Steen | 1263.5, 52.1, -278.0 | 333 | walks path 22 |
| 1005 | 0 | 0 | Danthar | 2.1, 0.8, -0.6 | 270 | walks path 0 |
| 1005 | 1 | 1 | Danthar | 8.1, 0.8, -0.6 | 270 | walks path 2 |
| 1008 | 0 | 0 | Wilfred | 0.0, 0.6, 0.0 | 0 | walks path 0 |
| 1008 | 1 | 1 | Wilfred | 0.0, 0.6, 0.0 | 0 | walks path 2 |
| 1011 | 0 | 0 | Nisha | 6.0, 0.7, 0.0 | 0 | walks path 0 |
| 1011 | 1 | 1 | Nisha | 11.9, 0.7, 8.5 | 270 | walks path 2 |
| 1014 | 0 | 0 | Nina | -3.6, 1.2, -8.5 | 0 | walks path 0 |
| 1014 | 0 | 1 | Josh | 7.7, 1.2, 8.3 | 0 | walks path 1 |
| 1014 | 1 | 2 | Nina | -3.6, 1.2, -8.5 | 0 | walks path 3 |
| 1014 | 1 | 3 | Josh | 0.0, 1.2, 14.9 | 180 | walks path 4 |
| 1017 | 0 | 0 | Guildmaster Marl | -2.9, 0.5, -30.2 | 0 | stands |
| 1017 | 0 | 1 | Guildsman Guinoch | -16.8, 0.5, -15.9 | 146 | stands |
| 1017 | 0 | 2 | Guildsman Fearghas | 5.3, 0.5, -19.1 | 209 | stands |
| 1017 | 0 | 3 | Guildsman Griselda | 8.0, 0.5, -23.1 | 235 | stands |
| 1017 | 1 | 4 | Guildmaster Marl | -2.9, 2.9, -30.2 | 0 | stands |
| 1017 | 1 | 5 | Guildsman Guinoch | -12.6, 2.9, -21.9 | 134 | stands |
| 1017 | 1 | 6 | Guildsman Fearghas | 2.4, 2.9, -20.4 | 212 | stands |
| 1017 | 1 | 7 | Guildsman Griselda | 4.9, 2.9, -25.6 | 240 | stands |
| 1020 | 0 | 0 | Alchemist Joku | 7.6, 2.6, 12.6 | 230 | walks path 0 |
| 1020 | 1 | 1 | Alchemist Joku | 3.1, 2.6, 2.3 | 230 | stands |
| 1023 | 25 | 91 | Tristan | 229.0, 27.5, 805.4 | 8 | stands |
| 1023 | 26 | 92 | Jervis | 193.4, 30.7, 864.2 | 188 | stands |
| 1023 | 27 | 93 | Corthos | 194.9, 27.5, 807.3 | 359 | stands |
| 1023 | 28 | 94 | Rory the Shady Guy | 392.4, 27.5, 697.7 | 260 | roams 10 |
| 1023 | 29 | 95 | Grizwuld | -92.4, 27.5, 657.1 | 269 | stands |
| 1023 | 30 | 96 | Wymond | -8.6, 27.5, 655.1 | 271 | stands |
| 1056 | pack | 0 | Lady Prunella | 205.9, 31.3, 596.6 | 182 | walks path 0 |
| 1056 | pack | 1 | Jarvesund | 265.9, 41.2, 667.4 | 67 | stands |
| 1056 | pack | 2 | Jarvesald | 267.7, 30.4, 659.6 | 214 | stands |
| 1066 | 4 | 17 | Prince Tourin | -809.7, 71.2, 827.7 | 113 | walks path 5 |
| 1096 | pack | 0 | Undead Draik | 390.5, -1605.3, -509.0 | 309 | stands guard |
| 1122 | 0 | 0 | King Skarl | 18.6, -25.3, -197.1 | 76 | stands |
| 1122 | 0 | 1 | Vanity | 4.4, -25.3, -175.1 | 0 | stands |
| 1122 | 0 | 2 | Spite | 9.5, -25.3, -183.5 | 0 | stands |
| 1122 | 0 | 3 | Malice | 14.9, -25.3, -180.2 | 0 | stands |
| 1139 | pack | 0 | Heermedjet | 48.5, 0.0, -36.9 | 342 | stands |
| 1139 | pack | 1 | Meerouladen | 29.8, 0.0, -20.8 | 74 | stands |
| 1163 | 5 | 15 | Sir Harlag | -84.7, -126.6, -28.8 | 0 | stands |
| 1173 | pack | 0 | Valrigard | -26.1, -147.3, 47.5 | 180 | stands |
| 1217 | pack | 3 | Lucy | 27.3, 9.0, 11.9 | 255 | stands guard |
| 1217 | pack | 4 | Luke | -27.3, 10.5, 11.8 | 95 | stands guard |
| 1217 | pack | 5 | Peter | -3.4, 6.3, -33.1 | 4 | stands guard |
| 1217 | pack | 6 | Farmer Tessa | 18.8, 6.7, -21.9 | 299 | stands guard |
| 1217 | 1 | 8 | Juppie Monster | 4.3, 1.9, 25.9 | 184 | stands |
| 1230 | 3 | 46 | Gord the Merchant | 133.9, 32.5, -101.9 | 0 | walks path 6 |
| 1246 | pack | 16 | Werelupe King | 731.1, 5.3, -2124.9 | 118 | stands |
| 1251 | pack | 0 | Sophie the Swamp Witch | -22.3, 0.0, 5.6 | 102 | stands |
| 1257 | 0 | 0 | Gelert Assassin | 1707.4, 134.2, -1773.0 | 229 | stands |
| 1428 | pack | 1 | Darkest Faerie | -23.0, 8.4, -314.8 | 90 | stands |
| 1433 | pack | 0 | Vorsh | 11.9, 0.0, -0.1 | 274 | stands |

#### G7.1 Brightvale Outskirts and Village (753, 758)

Velhar of set 8 (entity 24) cannot be spoken to; the other Velhar can.

| Who | Lines |
| --- | --- |
| Marrok, gate guard | 86: 0 to 2; 76: 3 to 5; 258: Tor 6 to 8, Roberta 9 to 11; 256: 12; else Tor 13 to 15, Roberta 16 |
| Dubric, gate guard | the same with 17 added |
| Village people | four trios in a row from the person's base line b: 86 on: b to b + 2; else 76 on: b + 3 to b + 5; else b + 6 to b + 8. With Roberta, 1 talk in 3 takes b + 9 to b + 11 instead. Bases: Gillian 21, Toby 33, Jack 45, Kris 57, Lisle 69, Piero 81, Wallace 93, Flaebert 237, Harry 249, Lilly 261, Minerva 298. Corwill has base 201 and says only the first line of each trio |
| Caradoc 105, Drew 123, Cedrick 183, Deborah 219, Margo 280 | six trios from the base b. Roberta: 417 on: b to b + 2, always; else 414 on: b + 3 to b + 5, always; else as Tor, but 1 talk in 3 takes b + 15 to b + 17. Tor: 86: b + 6 to b + 8; 76: b + 9 to b + 11; else b + 12 to b + 14 |
| Syd, time trial | question 150 at first, 149 after 431, 148 after 433, 147 after 435; yes 159, no 158. Rules: SPEC-0059 |
| Cinthia | 539 and 540 pick her lines 0 to 12, by the kind of petpet at the hero's side |

The party errand of Lady Felina and the job of the vermin catcher have lines here that no talk reaches (SPEC-0049, "Side-quest steps").

#### G7.2 Brightvale Castle (777, 793)

Every person has one trio per stage of the story. The table names the flag and the first line of its trio; the first flag that is on decides, from left to right. T is Tor, R Roberta.

| Who | Flag: first line |
| --- | --- |
| King Hagen | 319: 61; 305: 64; 304: 67; 303: 70; 302: 73; 284: 76; 274: 79; 267: 82; 279: 85; 301: 88; 76: 91; 258: 94 (five lines, 94 to 98); 256: 99; else 102 |
| Drysdan | 593: 106; 590: 109; 86: 112; 76: 115; 258: 118; else T 121, R 124 |
| Kaherdin | 593: 232; 86: 217; 76: 220; 258: 223; else T 226, R 229 |
| Lore | 593: 127; 256: 130; 255: 133; 254: 136; 253: 139; else 142 |
| Bovonova | the same order: 145, 148, 151, 154, 157, 160 |
| Sydney | the same order: 199, 202, 205, 208, 211, 214 |
| Burhold, guard | 593: 0; 592: 3; 252: T 6, R 9; else one line, T 12, R 13 |
| Chester, guard | the same order: 14; 17; T 21, R 24; else one line, T 27, R 28 |
| Herald Johfrit | 593: 29; 592: 32; 590: 35; 86: 38; 76: 41; 258: 44; 256: T 51, R 48; 252: 47, one line; else T 57, R 54 |

| Who | Lines |
| --- | --- |
| Princess Dona, 793 | 417: 0 to 2; 416: 3 to 5; 414: 6 to 8; 412: 9 to 11; 410 with the rose: 12, takes it, 412; else 13 to 15 |
| Prince Tourin, 793 (after 417) | 16 to 18 |

#### G7.3 Houses and shops of Brightvale

| Who, pack | Lines |
| --- | --- |
| Euseden, 776 | always one line: 8 with flag 68 on, else 11; Roberta 1 in 3: 14 to 16 |
| Marion, 783 | 421: 9 to 11; 420: 12, sets 421; 419: 13 to 15; else 16, sets 419 |
| Tallwick, 786 | 425: 10 to 12; 424: 13, sets 425; 423: 14 to 16; 76: 17, sets 423; else 18 to 21 |
| Matkin, 787 | 5 to 10; his stationery (lines 3, 4) waits for 447, which nothing sets |
| Sillin, 788 | 4 to 6 only; the Whinny job is never offered |
| Gerwuld, 789 | always one line: 86: 4, else 7; Roberta 1 in 3: 10 to 12 |

#### G7.4 The coast (772, 784)

| Who | Lines |
| --- | --- |
| Isaac | 590 on, 591 off: 9; 591 on, 592 off: 10; 544: 11 to 13; 543: 14, sets 544; 542: 15, 16; else 17, sets 542 |
| Red Jack, 784 | 3, sets 591 and gives the plans; then 0 to 2. He carries the hostile mark but cannot be hurt |
| Kaherdin, 772 | 18, the attackers walk in, 19, black, he is gone, they fight. Sets 592 |

#### G7.5 Bogshot (722, 732, 745 to 752)

Before 76 the villagers speak their sick trio; after it the healthy one.

| Who, pack | Sick | Healthy |
| --- | --- | --- |
| Chelsie, 722 | not there | 562: 0 to 2; else 6 to 8 |
| Chelsie, Lexa, Whitney, 750 | 6, 15, 24 | 420: 0, 9, 18; else 3, 12, 21 (each starts a trio); Chelsie is there only before 76 |
| Finn, 722 | 19 to 21 | 562: 9 to 11; 561: 15 to 17; else 18, sets 561 |
| Calyn, 722 | 37 to 39 | 34 to 36 |
| Olga, 722 | 53 to 55 | 50 to 52 |
| Oscar, 722 | 59 to 61 | 56 to 58 |
| Arken, 722 | - | 31 to 33 |
| Haplo, 722 (562) | - | 22 to 24, and the Mortog races (SPEC-0059) |
| Hank, 722 (569) | - | 47 to 49 |
| Haplo, 732 | 562: 0 to 2; else 4 | same |
| Grimnar, 748 | 16 to 18 | 407: 8 to 10; metal held: 11, sets 407; 405: 12 to 14; else 15, sets 405 |
| Brigson, 749 | 9 to 11 | 6 to 8 |
| Primrose, 750 | 42 to 44 | 420: 35 to 37; 419: 38, sets 420; else 39 to 41. Her 419 line comes before the cure too |
| Brendel, 752 | 7 to 9 | 266: 0 to 2; 265: 3 to 5; else 6, sets 265 |

**Greetings.** In these houses the owner speaks once by himself when the hero comes in. A pair means one line per visit, in turn within a load, so in practice the first of the two:

| Who | Lines |
| --- | --- |
| Fautt, 745 | 569: 0, 1; 567: 2, 3; 76: 4, 5; 75 with 264 off: silent, but with all three berries held the cure starts at once (16, as below); else 6, 7 |
| Grimnar, 748 | 406 or 407: 0, 1; 405: 2, 3; 76: 4, 5; else 6, 7 |
| Brigson, 749 | 76: 0, 1; else 2, 3. He says nothing special at any ware: lines 4 and 5 are never shown |
| Primrose, 750 | 421: 27, 28; 420: 29, 30; 76: 31, 32; else 33, 34 |
| Danthar, Wilfred, Nisha, Joku; Josh, 1014 | 86: 0 to 2, else 3 to 5; Josh 86: 16 to 18, else 19 to 21. Nina does not greet. No keeper says anything special at a ware |
| Sophie, 1251 | 460: 18 with 273, else 19; 457: 20 with a wartroot held, else 21; earlier: 22 with one, 23 without |

**Fautt, 745**, first that holds: 569: 8 to 10; 568: 11, 750 NP, 569; 567: 12 to 14; 76: 15, sets 567; 75 with all three berries: 16, takes them, 76; 75 with one or two of them: 17 to 19; 75 with none: 20 to 22; else (the serpent not yet beaten, whatever berries he holds and whether 260 is on or off): 23 at every talk, sets 260. The patients: Arken 76: 24 to 26, else 27 to 29; Eleanor 76: 30 to 32, else 33 to 35; Hank 569: 36 to 38, 76: 39 to 41, else 42 to 44.

#### G7.6 The Crossroads and the plains (880, 1230)

Gord sells maps, in a fixed order, skipping maps already held. The question names the first map of the list the hero lacks; the same one comes again until he buys it.

| Pack | Maps and prices (NP) | Lines |
| --- | --- | --- |
| 880 | 1, 8, 30 at 250; 27 at 300; 18 at 400; 3 and 6 at 300; 11 at 400 | questions 6 to 10 and 17 to 19; bought 14; too poor 15; refused 16; all held 11 once, then 12, 13 |
| 1230 | 1, 8, 30 at 250; 27 at 300; 18 at 500; 10 at 300 | the same pattern |

Map 18 costs 400 in one place and 500 in the other.

#### G7.7 Drackon Ridge (893)

**Douglas**, first that holds: 588 on, 589 off: 5, takes the spyglass, 2,000 NP, 589. Fangs held: he takes all and pays by the total handed over so far, these included. He says both lines, one after the other, in one talk:

| Total | Lines | Pay for one fang |
| --- | --- | --- |
| under 10 | 10 and 11 | 100 NP |
| 10 to 14 | 9 and 13 | 100 NP |
| 15 to 24 | 8 and 12 | 50 NP |
| 25 to 39 | 7 and 14, sets 394 | nothing |
| 40 and more | 6 and 15, sets 395 | nothing |

Without fangs: 395 or 394: 16 to 18, hunt done: 24, begun: 19 to 21, first talk: 22. When 394 or 395 comes on, the Drackonacks of the ridge are loaded anew at once with the smaller set. **Gershwin** (entity 41, loaded when the Lodestone is picked up, 525 on and 526 off): lines 1 and 0, sets 526, black fade, he is gone.

#### G7.8 Cogham (842, 855 to 859, 864, 874)

While 57 holds and 58 is off the village is empty but for Gershwin: 89, or 90 after 510, then 91 and 92 in turn.

| Who, 842 | Lines with 59 on |
| --- | --- |
| Mayor Jurgin | 519: 141 to 143; 518: 144, sets 519, gives the reward; 517: 145 to 147; 516: 148, then two silent talks, then 148 again; else 151, sets 516 and gives the watch |
| Giovanni | 527: 103 to 105; 524, 525 and 526: 106, takes the Lodestone, 527, 1,600 NP; 524 and 525: 107; 524: 109 to 111; else 112, sets 524 |
| Rose | 170 to 172 (58 without 59: 173) |
| Stanley | 182 to 184 |
| Tadd | 55 to 57 (58 without 59: 58) |
| Ruffie | 43 to 45 |
| Gershwin | 527: 85 to 87; else 88 |

| Shop | Greeting | Talk |
| --- | --- | --- |
| 855 Ingmar | 463: 0, 1; 462: 2, or 3 and 4; 59: 5; else 6, 7 | 463: 10 to 12; 462 with the hammer: 13, armour, 463; 462: 14 to 16; else 17, sets 462 |
| 856 Brennan | 0, 1 | 10 to 12 |
| 857 Serene | 0, 1 | 6 to 8 |
| 858 Elspeth | 0, 1 | asked in Act 1 already (512) with the pod held: 7, sets 513 and 514; 512 off: 6, sets 512; else 8 to 10 |
| 859 Motara | 2, 3 | 423 on and 424 off: 14, sets 424; else 10 to 12; her errands: SPEC-0049, "Side-quest steps" |

Captives, each one line and then a walk to the exit: Brennan 0 (288), Giovanni 1 (289), Mayor 3, Stanley 5 (292) in 864; Otto 1 (291) and Elspeth 0 (290) in 874.

#### G7.9 The farm and Farm Road (909, 934)

| Who | 302 on | 278 on | before |
| --- | --- | --- | --- |
| Patricia | Tor 0, 2, 4; Roberta 1, 3, 5 | Tor 6, 8, 10; Roberta 7, 9, 11 | 12 to 14 |
| Hubert | Tor 59, 61, 63; Roberta 60, 62, 64 | Tor 65, 67, 69; Roberta 66, 68, 70 | 71 to 73 |
| Lucy | Tor 112 to 114; Roberta 115 to 117 | Tor 118 to 120; Roberta 121 to 123 | 124 to 126 |

Errands come before these: Hubert with the spare parts (587 on, 588 off): Tor 53, Roberta 54, he gives the spyglass, 588. Hubert with the watch errand open (516 on, 518 off): with the crystal Tor 55, Roberta 56, 518; without it Tor 57, Roberta 58.

Farm Road after 6: Tessa 204 (205 with 284 and 299); Claire 21 to 23, or 24 to 26 with 284 and 299; Luke 82 to 84, with both 85 and 86 once each and then silence; Peter 115, 116, with both 117, 118; Boggs 177, 178, with both 179. "Both" is 284 and 299. Addison stands there but cannot be spoken to in this act. After the find game has been opened (474) Luke says 88 to 91 and Peter 121 to 124, by 475, 476 and 477.

#### G7.10 Illusen's Glade (956, after 67)

Illusen, Galvin, Caleb, Killian, Myrtle and Random draw for each talk: two rolls of 1 or 2.

| First roll | Second roll | Line |
| --- | --- | --- |
| 1 | 1, and 59 off | the person's cloak line |
| 1 | 2, and 86 off | the person's Black Knight line |
| anything else | | the ordinary trio, in turn |

| Person | Cloak | Black Knight | Trio |
| --- | --- | --- | --- |
| Illusen | 0 | 1 | 2 to 4 |
| Galvin | 6 | 7 | 8 to 10 |
| Caleb | 31 | 32 | 33 to 35 |
| Killian | 37 | 38 | 39 to 41 |
| Myrtle | 43 | 44 | 45 to 47 |
| Random | 49 | 50 | 51 to 53 |

59 is always on by the normal route here (the cloak is needed to reach 67), so the first column is heard only out of order. Celestia: 28 to 30; her feather errand is never offered.

**The Negg house, 984** (doors in 706 and 956; shut with a line while 64 is on and 67 off, D7). Its keeper Florindil stands at (-9.0, -3.7), yaw 83. With 67 on: greeting 0, 1 in turn; talks 12, 13, 14 in turn. Lines 8 to 11, about the Neggs, are never shown, and so it is in every shop of the act: **no keeper answers a question about a ware** (SPEC-0030, Item ask-about).

#### G7.11 Market Town (991, 1005 to 1020)

Dark (86 off) three people hide in the streets: Jaceus 53 to 55, Marissa 80 to 82, Steen 110 to 112. Free:

| Who | Tor from | Roberta from |
| --- | --- | --- |
| Melyn, Kaethor, Tonkin | 23, 17, 35 | 26, 20, 38 |
| Palk, Alfred, Ulaf | 29, 11, 119 | 32, 14, 122 |
| Warren, Hiergard, Sorguld | 143, 41, 104 | 146, 44, 107 |
| Jaceus, Ironscale | 56, 47 | 59, 50 |
| Steen, Marissa | 113, 83 | 116, 86 |

Each number starts a trio. **Prince Tourin** (299 and 414 on, 417 off): 10, sets 416 and gives the crypt key; 8, 9; with the family tree 7, takes it, 417; then 6 until the hero leaves his zone (the next entry brings the ordinary people). **Monty**: 89 first, then maps 21 (300), 17 (350), 35 (400) by questions 90 to 92; bought 97 to 99, refused 100 to 102, too poor 103, each in the order of the maps; after a refusal or too little money the next talk asks for the next map he can sell; all held or all asked, 93.

**Vernan, Luger and Zippy are never in the town.** The pack holds the three racers (sets 0, 1 and 2) and talks for them, but the script never loads these sets. There is no race and no ride in Market Town, and the spot at (1380, -309) stays empty. Lines 62 to 79, 125 to 142 and 149 to 166 are never shown. Do not build them.

| Shop | Dark / free |
| --- | --- |
| 1005 Danthar | 13 to 15 / 10 to 12 |
| 1008 Wilfred | 15 to 17 / 12 to 14 |
| 1011 Nisha | 13 to 15 / 10 once, then 11, 12 |
| 1020 Joku | 13 to 15 / 10 to 12 |
| 1014 Nina | 10, 12, 11 / 580: 1, 0, 2; posies held: 3, sets 580; 578: 4, 6, 5; else 7, 9, 8 |
| 1014 Josh | 29 to 31 / 580: 22 to 24; 578: 25 to 27; else 28, sets 578 |

**The guild, 1017**, newest first. Marl: 593: 77 to 79; 590: 80; 589: 83; 587: 86; 586: 89; 585: 92; 299: 95 (each a trio); 298: 98, gives the treasure, 299; 297: 99 to 101; else 102, sets 297. Guinoch 54 to 76, with 299 line 72, gives the package, 585. Fearghas 8 to 30, with 586 line 20, parts, 587. Griselda 31 to 53, with 589 line 37, 590. With 298 as the newest flag Guinoch, Fearghas and Griselda have one line each: 73, 27, 50. All trios: SPEC-0044, pack 1017.

#### G7.12 Occupied Meridell Village (1023) and the den (1139)

Only six people, in the volumes of sets 25 to 30: Tristan, Jervis or Corthos by turns in one square, Rory in his corner, Grizwuld or Wymond by turns in the other.

The five gossips draw 1 to 6 for each talk. Below the number of flags 381 to 385 that are on (arena wins): a line about the arena. Else after 480 1 talk in 3 is about the wheel. Else after 301 the newer trio, before it the older.

| Who | After 301 | Before | Wheel | Arena |
| --- | --- | --- | --- | --- |
| Wymond | 1013 to 1015 | 1010 to 1012 | 995 to 997 | 987 to 994 |
| Grizwuld | 699 to 701 | 696 to 698 | 681 to 683 | 673 to 680 |
| Tristan | 955 to 957 | 952 to 954 | 937 to 939 | 929 to 936 |
| Jervis | 826 to 828 | 823 to 825 | 808 to 810 | 800 to 807 |
| Corthos | 624 to 626 | 621 to 623 | 606 to 608 | 598 to 605 |

**Rory**: with the cloak worn and 304 off he asks, 881 the first time, then 882 and 883. Yes with 1,000 NP: 884, he takes the money, 13. Yes without: 885. No: 886. He asks and takes again on every later talk until 304. Else 887 to 889. His maps are never sold in this act.

| Who, 1139 | Lines |
| --- | --- |
| Heermedjet | 305 off: first 36, sets 678; without the treasure 27 to 29; with it movie 49. Then 305: 30 to 32; 319: 33 to 35 |
| Meerouladen | 55 until 678 (the first talk with Heermedjet), then 46 to 48; 305: 49 to 51; 319: 52 to 54 |
| Drool | 1 to 3; 4 to 6; 7 to 9 |
| Lump | 37 to 39; 40 to 42; 43 to 45 |
| Gil | **one offer at each load**, on the first talk: a draw of 1 to 5 picks item 50, 152 (Silver Negg), 54, 55 or 56 at 500 NP with question 10, 11, 12, 13 or 14. Bought 15, refused 16, too poor 17. All later talks of the visit: 18 to 20; 305: 21 to 23; 319: 24 to 26 |

**The six shops of the town are open** (doors: part D, D9.4). Each keeper stands where he stood in Act 1; Rognus, Gamon, Morag and Angus come with set 1 instead of set 0, because 10 is on. Camera at distance 5, angle 0. The greeting comes by itself, once per load; the talks go round in threes. High.

| Pack, keeper | Greeting before 301; after | Talks before 301; after |
| --- | --- | --- |
| 1131 Inga | 3; 1. With the outfit item 124 held: 35 | 23 to 25; 20 to 22. With item 124 held: 36 |
| 1133 Rognus | 2; 0 | 22 to 24; 19 to 21 |
| 1136 Gamon | 2; 0 | 16 to 18; 13 to 15 |
| 1140 Morag | 1; 36 | none: her talk is tied to the record of set 0, so she stands there, sells and does not answer |
| 1143 Angus | 2; 0 | 15 to 17; 12 to 14 |
| 1172 Sowter | 2; 0 | 13 to 15; 10 to 12 |

The errands of Gamon (490 to 492), Morag (481, 483) and Angus (386, 387) cannot be begun or ended in this act: the act's own lines come first, whatever the hero carries.

#### G7.13 Castle, courtyard, Outskirts (1056, 1066, 1163, 1173)

- **1056**: with 30 on nobody can be spoken to. In this act 30 is on throughout, so Prunella, Jarvesald and Jarvesund stand in the data only.
- **1066 Tourin**, first that holds: 6 off: 23 to 25; 414: 26; 410 with the letters: 27, takes them, 414, 1,019 NP; 410: 28 to 30; 409 with the rose: 31, sets 410, 350 NP and one rose; 409: 32 to 34; else 35, sets 409. Flag 6 comes with the farm (part C).
- **1163 Harlag**: 85, 86 in turn. **1173 Valrigard**: 1 to 3.

#### G7.14 The witch (1251)

Sophie, first that holds: 585 on, 586 off: 28, takes the package, 400 NP, 586. 460: 29 with 273, 30 with 270, else 31, 32. 457 with a wartroot held: 33 with 270, else 34, takes all, 460. 457 without: 35 to 37. Else the first talk, which only opens the errand: 38 with 273, 39 with 270, else 40; sets 457.

#### G7.15 Faerieland and the tower (1300, 1327, 1335, 1344, 1428, 1433)

No talker in the first four. Queen Fyora and the Darkest Faerie in 1428 speak only in the scenes (part F, F11). Vorsh keeps shop in 1433.

**Vorsh's shop, 1433**, an interior behind the tower door of the gardens, open in Act 3 from step 3.64 while 94 is off. The hero stands at (0, 0, 0) and looks along +z; the camera is set once at distance 5, angle 0, so it looks him in the face. On the first tick Vorsh greets him with line 0 without being asked (93 is on), at every entry anew. Talks: 11, 12, 13 by turns (322 is on), from 11 again at each entry. **The Golden Shield can now be bought:** the refusal with line 20 is only for the time before Act 3 (248 off). Goods, on the counters:

| Goods | Place (x, height, z) |
| --- | --- |
| Golden Shield | 2.8, 2.2, -8.1 |
| Sorcerer's Wand | -2.9, 2.2, -8.2 |
| Faerie Dress | -6.0, 2.2, -13.0 |
| Silver Negg | 6.2, 2.2, -12.7 |
| Golden Negg | -14.1, 2.3, 0.9 |
| Fyora's Potion | -12.7, 2.3, 5.3 |
| Kauvara's Potion | -9.7, 2.3, 11.1 |

A Sun Mote, if luck lets it exist (G8), lies on the raised deck at (13.4, 9.8, 10.1): up the ladder at (-9.5, 8.6) to the west deck, then a running jump. The way out is the door ahead, at z 17.6, with Square; he comes back to the gardens at (-197.9, 1533.3, -11.2). No fight, no save point and no map page here. High; the jump Medium.

#### G7.16 Scene people

The assassin, the serpent, the Black Knight, the Werelupe King, the Juppie, the Ixi Chieftain, the Draik, the Sisters: their own specs. 985 holds five Gelert Assassins, two Illusens, Gnarfas and a Werelupe King; on the first visit only the assassins and Illusen are brought (part D, D8).

#### G7.17 Animals

| Pack | Animals (set, place x, z) |
| --- | --- |
| 706 | petpet, set 2: (76, -423); petpet, set 5: (76, -423) |
| 714 | petpet, pack: (745, 439) |
| 722 | Mortog, set 0: (2526, -925) (2524, -924) (2522, -923) |
| 753 | Whinny, set 0: (1964, -251) (2109, -295); petpet, set 0: (1814, -70) |
| 758 | petpet, pack: (1941, 193); Miamouse, set 0: (1679, 301) (1799, 60) (1978, 177) (1921, 235) (1973, 322) (2057, 390) (1858, 432) (1783, 321) (1828, 168) (1728, 185); petpet, set 10: (2073, 210) |
| 772 | petpet, pack: (2453, 75) |
| 796 | petpet, pack: (2995, -660) |
| 880 | Mortog, set 1: (1562, -807) (1479, -670) (1756, -918) (1749, -958) (1780, -981) (1812, -995) (1866, -965) (1869, -939); Whinny, set 1: (1359, -700) |
| 886 | petpet, pack: (1042, -925); Mortog, set 1: (820, -801) (808, -779) |
| 909 | Whinny, set 3: (-1836, 1113) (-1847, 1116) (-1838, 1122); Whinny, set 2: (-1838, 1114) (-1847, 1116) (-1838, 1122), only on the visit of the Rope Gun |
| 934 | petpet, pack: (-1169, 1211) |
| 990 | petpet, pack: (0, -41) |
| 991 | petpet, pack: (1370, -226) |
| 1056 | petpet, pack: (76, 709) |
| 1066 | Mortog, pack: (-671, 504) (-648, 540) (-608, 496) (-641, 747); petpet, pack: (-763, 553) |
| 1130 | petpet, pack: (-554, 286) |
| 1184 | petpet, set 30: (-901, 293) |
| 1230 | petpet, pack: (164, -137) |
| 1238 | petpet, pack: (2048, -1364) (2059, -1273) |
| 1250 | petpet, pack: (1342, -1455) |
| 1257 | petpet, pack: (1700, -1829) |
| 1300 | petpet, set 2: (-31, 13) |

Kinds of the wild petpets (what each does for the hero: SPEC-0047). Kind 0: 706, 758 (of the pack), 1066. Kind 1: 753, 934, 1130. Kind 3: 1230, 1257, 1300. Kind 6: 772, 796, 1250 and 758, set 10. Kind 7: 990, 991, 1184. Those of 714, 886, 1056 and 1238 are of kind 8: they look like kind 7 but **cannot be won by feeding**. Cinthia in 758 wants a live petpet of kind 6, so one from 772, 796 or 1250 will do. High.

Feeding a wild petpet: SPEC-0047. None of them can be hurt.

### G8. Shops, chests, digs and loose things

Buying: SPEC-0022, "Conversations", and SPEC-0050. In Market Town all prices of the five shops are **four times** the table while 298 is off; the guild sells nothing.

| Pack | Shop | Goods with | Goods and prices (NP) |
| --- | --- | --- | --- |
| 745 | apothecary | pack | Spyder Juice Elixir 150, Potion of Revival 100 |
| 749 | Bogshot house | pack | Treasure Map 33 200, Starlight Potion 300, Red Negg 1000, Tome of Warding 2500, Treasure Map 25 375 |
| 750 | Bogshot house of Primrose | pack | Bagguss 25, Speckled Negg 100, Ergyfruit 125, Purple Juppie 22, Red Juppie 28 |
| 776 | Brightvale armour shop | pack | Magic Robes 2000, Knight's Shield 1500 |
| 783 | food shop | pack | Starberry 40, Bagguss 50, Chokato 60, Purple Juppie 20, Red Juppie 25 |
| 786 | Mote shop | pack | Leaf Mote 90, Wind Mote 80, Smoke Mote 120, Fire Mote 110, Light Mote 130, Nova Mote 400 |
| 787 | map shop | pack | Treasure Map 32 300, Treasure Map 12 280, Treasure Map 9 230, Treasure Map 4 200, Treasure Map 2 220 |
| 789 | potion shop | pack | Spyder Juice Elixir 150, Potion of Power 400, Potion of Meerca Speed 500 |
| 855 | armourer | pack | Iron Shield 800 |
| 856 | smithy | pack | Knight's Sword 1500, Enchanter's Wand 2000 |
| 857 | Negg and map shop | pack | Treasure Map 22 225, Starry Negg 800, Potion of Revival 100, Starlight Potion 300, Treasure Map 29 260 |
| 858 | food shop | pack | Red Juppie 25, Purple Juppie 20, Peachpa 150 |
| 859 | Mote shop | pack | Rock Mote 230, Wind Mote 250, Shadow Mote 240, Sun Mote 280, Wizard's Gown 6000, Lava Mote 260 |
| 859 | Mote shop | set 0 | Nova Mote 400 |
| 880 | Crossroads | pack | Starberry 50, Striped Negg 300, Bagguss 60, Treasure Map 1 200, Starlight Potion 400, Potion of Revival 150, Chokato 75, Four-Leaf Clover 500 |
| 984 | Negg house of the Glade, open from 67 on | pack | Silver Negg 600, Golden Negg 2000, Striped Negg 250, Speckled Negg 75 |
| 1005 | armour shop | pack | Noble Dress 6500, Royal Armour 4500, Golden Shield 2000 |
| 1008 | weapon shop | pack | Magician's Wand 4000, Battle Blade 4000 |
| 1011 | Negg shop | pack | Red Negg 1250, Starry Negg 1000, Treasure Map 26 350, Treasure Map 5 325, Treasure Map 31 425 |
| 1014 | food shop | pack | Striped Negg 275, Ergyfruit 125, Peachpa 175 |
| 1020 | potion shop | pack | Unguent of Curing 350, Potion of Meerca Speed 500, Fyora's Potion 600, Kauvara's Potion 800, Starlight Potion 350 |
| 1131 | Meridell armour shop | pack; set 0 | Wooden Shield 400; with 203 on (since Act 1) Knight's Plate 2500 |
| 1133 | Meridell smithy | pack | Squire's Sword 500 |
| 1136 | Meridell curio shop | pack | Ointment of Quickness 125, Speckled Negg 70, Treasure Map 19 200, Dispelling Potion 125 |
| 1140 | Meridell magic shop | pack | Sorcerer's Wand 7000, Leaf Mote 90, Bubble Mote 80, Smoke Mote 120, Light Mote 130, Fire Mote 110 |
| 1143 | Meridell potion shop | pack | Spyder Juice Elixir 125, Potion of Power 400, Potion of Meerca Speed 500 (each lies twice at one spot: show one) |
| 1172 | Meridell food shop | pack | Red Juppie 22, Purple Juppie 20, Chokato 50, Bagguss 40, Starberry 40 |
| 1230 | Meridell Plains | set 6 | Starberry 50, Chokato 75, Bagguss 60, Four-Leaf Clover 500, Striped Negg 300, Starlight Potion 400, Potion of Revival 150 |
| 1251 | witch's hut | pack | Fire Mote 120, Smoke Mote 100, Lava Mote 250, Starry Negg 800, Shadow Mote 240 |
| 1251 | witch's hut | set 0 | Witch's Wand 3000, Witch's Wand 10000 |
| 1300 | Palace Gardens | pack | Potion of Meerca Speed 500, Dispelling Potion 150, Spyder Juice Elixir 150, Red Juppie 25, Chokato 60, Purple Juppie 20, Starberry 40, Speckled Negg 75 |
| 1433 | Vorsh's shop | pack | Golden Shield 4000, Sorcerer's Wand 7000, Faerie Dress 8000, Silver Negg 1500, Golden Negg 5000, Fyora's Potion 1500, Kauvara's Potion 2000 |

"Set" goods lie there only with that set (G3): 859 set 0 needs the finished Mote quest; 1251 set 0 shows the Witch's Wand once, at 10,000 before 460 and 3,000 after.

**Chests, sealed chests and digs.** Marks are saved: a thing with a mark pays once in the whole game, so those opened in earlier acts stay open. "Money" is drop group 3 (30 in 100: 400 to 1,000 NP, else one item of its list) and "random" is drop group 4 (35 in 100: 100 to 300 NP, else one item of its list): SPEC-0021, Drop and money flow. "Else n NP" means that a missed money roll pays n NP and never an item. **A placement that names an item gives that item, whatever group stands beside it.** Mark 0 (822) is never kept: that chest is shut and full again at every load. A sealed chest opens only to the right Mote (SPEC-0048). A dig needs its map held; the map is not used up (SPEC-0051).

| Pack | Kind | Place | Mark | Holds |
| --- | --- | --- | --- | --- |
| 699 | dig, map 10 | 923, 61, -692 | 210 | 4118 NP |
| 714 | dig, map 46 | 645, 28, 457 | 246 | 2580 NP |
| 732 | dig, map 3 | 4045, 8, -137 | 203 | money, else 873 NP |
| 732 | sealed chest | 3837, 6, 345 | 112 | money |
| 735 | dig, map 1 | 3261, 115, -117 | 201 | Supernova Mote |
| 735 | dig, map 2 | 2916, 115, -495 | 202 | Supernova Mote |
| 735 | sealed chest | 3191, 117, -550 | 111 | money |
| 753 | dig, map 4 | 2126, 79, -455 | 204 | 653 NP |
| 757 | sealed chest | 112, 16, 3 | 116 | money |
| 757 | chest | 150, 19, -44 | 91 | Rathbone Family Tree |
| 757 | chest | 112, -3, -104 | 90 | money |
| 772 | dig, map 6 | 2381, 72, -17 | 206 | Supernova Mote |
| 772 | dig, map 5 | 2740, 96, 84 | 205 | 1327 NP |
| 784 | chest | 7, 18, 11 | 95 | Four-Leaf Clover |
| 790 | chest | 2199, 54, -838 | 102 | Red Negg |
| 790 | chest | 2138, 37, -720 | 103 | money |
| 790 | chest | 2318, 37, -720 | 104 | money |
| 790 | chest | 2401, 45, -1019 | 105 | random |
| 790 | chest | 2243, 43, -1019 | 106 | random |
| 790 | sealed chest (Lava) | 2311, 45, -945 | 117 | money |
| 793 | chest | 104, 58, -80 | 94 | Red Negg |
| 793 | chest | 91, 58, -34 | 92 | Apprentice Wand |
| 793 | chest | 129, 58, -37 | 93 | Nova Mote |
| 793 | sealed chest | 150, 58, -38 | 113 | money |
| 796 | chest | 2297, 80, -453 | 96 | random |
| 796 | chest | 2516, 81, -461 | 97 | random |
| 796 | chest | 3071, 96, -596 | 98 | random |
| 796 | chest | 3046, 96, -588 | 99 | random |
| 796 | chest | 3115, 76, -735 | 100 | Golden Negg |
| 796 | chest | 2245, 83, -388 | 101 | random, else 542 NP |
| 796 | sealed chest | 2870, 84, -434 | 115 | money |
| 800 | chest | 505, 306, 2354 | 118 | money |
| 816 | dig, map 8 | -690, 147, 2364 | 208 | Codex of Protection |
| 816 | sealed chest | -669, 131, 2396 | 119 | money |
| 822 | chest | -197, 165, 2131 | 0 | money |
| 864 | chest | -410, 52, 1932 | 172 | random |
| 864 | sealed chest | -970, 43, 2075 | 120 | money |
| 880 | dig, map 12 | 1460, 78, -535 | 212 | Supernova Mote |
| 880 | dig, map 11 | 1856, 159, -1042 | 211 | Kauvara's Potion |
| 886 | dig, map 9 | 857, 70, -992 | 209 | 4118 NP |
| 893 | dig, map 13 | 234, 57, 1095 | 213 | Kauvara's Potion |
| 893 | dig, map 14 | 1076, 62, 1003 | 214 | Four-Leaf Clover |
| 893 | sealed chest | 901, 56, 725 | 194 | Fire Mote |
| 893 | chest | 501, 88, 964 | 87 | Potion of Revival |
| 893 | chest | 205, 68, 1006 | 89 | Potion of Power |
| 893 | chest | 217, 76, 1093 | 88 | Ointment of Quickness |
| 906 | sealed chest | 340, 55, 729 | 192 | money |
| 906 | chest | 306, 39, 680 | 83 | random |
| 906 | chest | 284, 38, 781 | 85 | random |
| 906 | chest | 396, 39, 809 | 84 | random |
| 906 | chest | 261, 55, 755 | 86 | random |
| 909 | dig, map 28 | -1984, 33, 1351 | 228 | Fyora's Potion |
| 934 | dig, map 29 | -1007, 57, 1184 | 229 | Red Negg |
| 934 | dig, map 30 | -1335, 43, 1305 | 230 | 1057 NP |
| 934 | sealed chest | -1194, 40, 1116 | 167 | money |
| 950 | chest | -14, -12, -6 | 44 | random, else 200 NP |
| 951 | chest | -15, 12, -21 | 43 | Wooden Sword |
| 955 | chest | -2, 0, -3 | 107 | 103 NP |
| 956 | dig, map 16 | -836, -9, -756 | 216 | 1312 NP |
| 956 | chest | -649, 96, -629 | 82 | random |
| 956 | chest | -252, 38, -580 | 81 | random |
| 956 | chest | -617, 0, -456 | 80 | random |
| 986 | chest | 926, 102, 48 | 179 | random |
| 986 | chest | 934, 118, 34 | 180 | random |
| 986 | chest | 1003, 257, 226 | 181 | Potion of Revival |
| 986 | chest | 1023, 180, 256 | 182 | random |
| 986 | dig, map 17 | 962, 102, -38 | 217 | 1024 NP |
| 986 | sealed chest | 1048, 107, 126 | 125 | money |
| 990 | sealed chest | 57, 0, -71 | 124 | money |
| 990 | chest | -131, 10, 11 | 79 | random |
| 990 | chest | -92, 0, -94 | 78 | Supernova Mote |
| 990 | chest | -46, 10, -168 | 77 | Nova Mote |
| 990 | chest | 130, 10, -99 | 76 | random |
| 990 | chest | 130, 10, -78 | 75 | random |
| 990 | chest | 67, 0, -25 | 74 | random |
| 1056 | dig, map 19 | 126, 23, 337 | 219 | 798 NP |
| 1056 | dig, map 20 | -8, 23, 642 | 220 | Supernova Mote |
| 1066 | dig, map 18 | -711, 43, 808 | 218 | 1853 NP |
| 1074 | sealed chest | 774, -34, 392 | 127 | money |
| 1074 | chest | 582, -42, 311 | 168 | random |
| 1074 | chest | 809, -34, 290 | 169 | random |
| 1074 | chest | 418, -29, 335 | 109 | random |
| 1074 | chest | 519, -40, 327 | 176 | Red Negg |
| 1078 | sealed chest | -354, 1, -704 | 131 | money |
| 1078 | chest | -610, 1, -418 | 149 | random |
| 1078 | chest | -464, 1, -664 | 150 | random |
| 1078 | chest | -481, 1, -594 | 151 | random |
| 1078 | chest | -411, 1, -607 | 152 | random |
| 1078 | chest | -425, 1, -477 | 153 | money |
| 1078 | chest | -557, 1, -500 | 154 | money |
| 1078 | chest | -569, 1, -600 | 155 | random |
| 1078 | chest | -569, 1, -621 | 156 | money |
| 1078 | chest | -567, 1, -671 | 157 | random |
| 1078 | chest | -640, 1, -610 | 158 | random |
| 1078 | chest | -640, 1, -666 | 159 | money |
| 1078 | chest | -640, 1, -728 | 160 | money |
| 1078 | chest | -506, 1, -800 | 161 | money |
| 1078 | chest | -601, 1, -800 | 162 | random |
| 1080 | sealed chest | 254, 5, -41 | 170 | money |
| 1080 | chest | 174, 0, 149 | 187 | random |
| 1080 | chest | -362, -11, 70 | 188 | random |
| 1080 | chest | -188, -1, 215 | 72 | Sun Mote |
| 1083 | chest | -499, 20, 1124 | 55 | random |
| 1083 | chest | -517, 21, 1052 | 54 | Golden Rose |
| 1083 | chest | -506, 21, 1084 | 53 | Speckled Negg |
| 1083 | sealed chest | -510, 21, 1073 | 128 | money |
| 1090 | sealed chest | -192, -44, -812 | 132 | money |
| 1090 | chest | -185, 130, -651 | 63 | random |
| 1090 | chest | -299, 130, -680 | 62 | random |
| 1090 | chest | -89, 130, -926 | 61 | random |
| 1091 | sealed chest | 314, -17, -547 | 163 | nothing |
| 1091 | chest | 511, -58, -664 | 164 | money |
| 1091 | dig, no map | 311, -31, -716 | 165 | nothing |
| 1091 | chest | 443, -57, -507 | 71 | random |
| 1091 | chest | 418, -84, -620 | 70 | random |
| 1091 | chest | 407, -58, -554 | 69 | random |
| 1091 | chest | 423, -53, -585 | 68 | random |
| 1091 | chest | 454, -84, -630 | 67 | random |
| 1091 | chest | 485, -84, -613 | 66 | random |
| 1091 | chest | 470, -58, -656 | 65 | random |
| 1091 | chest | 489, -61, -601 | 64 | random |
| 1096 | chest | 400, -1608, -428 | 175 | Gilded Plate |
| 1096 | chest | 455, -1610, -432 | 186 | 6000 NP |
| 1096 | chest | 617, -1609, -610 | 190 | 25000 NP |
| 1096 | chest | 325, -1399, -588 | 185 | money |
| 1122 | chest | 22, -68, -165 | 183 | Treasure Map 20 |
| 1122 | chest | -17, -68, -165 | 184 | Potion of Revival |
| 1122 | chest | 52, -48, -197 | 185 | random, else 400 NP |
| 1129 | sealed chest | -1236, 11, 382 | 129 | money |
| 1129 | chest | -1070, 10, 486 | 50 | Unguent of Curing |
| 1129 | chest | -609, 10, 668 | 49 | 250 NP |
| 1129 | chest | -866, 9, 540 | 52 | Potion of Revival |
| 1129 | chest | -922, 2, 425 | 51 | Starlight Potion |
| 1130 | chest | -556, -4, 290 | 108 | Potion of Revival |
| 1171 | sealed chest | -212, -17, 117 | 130 | money |
| 1171 | chest | -431, 0, -66 | 173 | random |
| 1171 | chest | -102, -9, 152 | 174 | Potion of Revival |
| 1225 | sealed chest | -1031, 51, -192 | 133 | money |
| 1225 | dig, map 21 | -1367, 96, -203 | 221 | 945 NP |
| 1225 | dig, map 22 | -694, 133, -433 | 222 | 1116 NP |
| 1225 | dig, map 23 | -1228, 32, 366 | 223 | Four-Leaf Clover |
| 1230 | dig, no map | 644, 22, 53 | 247 | Red Negg |
| 1230 | dig, map 24 | 538, 49, 223 | 224 | 1214 NP |
| 1230 | dig, map 25 | 52, 39, -256 | 225 | Starry Negg |
| 1230 | sealed chest | 527, 22, -72 | 193 | money |
| 1238 | dig, map 26 | 2016, 210, -1207 | 226 | 1643 NP |
| 1238 | dig, map 27 | 2054, 153, -1083 | 227 | Fyora's Potion |
| 1238 | sealed chest | 2276, 172, -1335 | 191 | money |
| 1244 | chest | 730, 153, -2282 | 31 | Lava Mote |
| 1244 | chest | 601, 135, -2331 | 25 | Water Mote |
| 1244 | chest | 924, 100, -2070 | 26 | money |
| 1244 | chest | 916, 105, -1983 | 27 | Potion of Power |
| 1244 | chest | 756, 125, -1926 | 28 | money |
| 1244 | chest | 708, 145, -2100 | 29 | 500 NP |
| 1244 | chest | 833, 145, -2138 | 30 | 500 NP |
| 1245 | sealed chest | 639, 62, -2218 | 144 | money |
| 1245 | chest | 842, 72, -2378 | 34 | money |
| 1245 | chest | 556, 80, -2113 | 32 | money, else 100 NP |
| 1245 | chest | 648, 57, -2046 | 33 | money |
| 1246 | chest | 989, 31, -1797 | 39 | money |
| 1246 | chest | 981, 34, -2079 | 38 | money |
| 1246 | chest | 913, 8, -2007 | 40 | money |
| 1246 | chest | 927, 8, -2041 | 35 | Lava Mote |
| 1246 | chest | 868, -2, -2103 | 36 | money |
| 1246 | chest | 819, -2, -2064 | 37 | money |
| 1247 | chest | -173, 1, 79 | 8 | random, else 250 NP |
| 1247 | chest | 74, 9, -21 | 7 | Spyder Juice Elixir |
| 1247 | chest | 162, 9, 82 | 6 | random, else 250 NP |
| 1247 | chest | 99, 1, 49 | 5 | 110 NP |
| 1247 | chest | -89, 13, -29 | 4 | Water Mote |
| 1247 | sealed chest | 94, 1, -94 | 145 | Treasure Map 34 (its dig is in 1257) |
| 1248 | chest | -59, 0, 104 | 16 | a pick of group 0 |
| 1248 | chest | -10, 0, -19 | 14 | money |
| 1248 | chest | -9, 0, 17 | 12 | Light Mote |
| 1248 | chest | -59, 0, 155 | 9 | Light Mote |
| 1248 | chest | -90, -12, 155 | 10 | 500 NP |
| 1248 | chest | -112, -12, 22 | 15 | random |
| 1248 | chest | -84, -12, 10 | 11 | random |
| 1248 | chest | 38, 0, 0 | 13 | money |
| 1248 | sealed chest | 12, 0, -3 | 147 | money |
| 1249 | chest | 92, 11, 143 | 18 | Potion of Revival |
| 1249 | chest | 165, -30, 104 | 24 | random, else 58 NP |
| 1249 | chest | 113, -30, 96 | 20 | Shadow Mote |
| 1249 | chest | 167, -30, -76 | 21 | random, else 50 NP |
| 1249 | chest | 314, -30, -62 | 22 | money |
| 1249 | chest | 209, -1, -270 | 17 | Red Negg |
| 1249 | sealed chest | 123, -30, -30 | 148 | money |
| 1249 | chest | 196, 9, 314 | 23 | random |
| 1249 | chest | 219, 9, 314 | 19 | random |
| 1250 | dig, map 31 | 1384, 122, -1491 | 231 | Starry Negg |
| 1250 | dig, map 32 | 1038, 116, -1512 | 232 | Red Negg |
| 1253 | dig, map 35 | 169, 6, -16 | 235 | Starry Negg |
| 1253 | sealed chest | 155, 8, -166 | 146 | money |
| 1253 | chest | -41, 15, -126 | 41 | money |
| 1253 | chest | 64, 8, -129 | 42 | random |
| 1257 | dig, map 33 | 1636, 152, -1784 | 233 | Supernova Mote |
| 1257 | dig, map 34 | 1671, 133, -1706 | 234 | Supernova Mote |

- Mark 185 stands on two chests, one in 1096 and one in 1122: only the first one opened pays.
- **Chests behind a climb** (x, z; y from and to; High for ladder and wall, Medium for the need of them): 1080 (254, 5, -41), climbing wall at (264.3, -52.7), 8.8 to 20.0; 1080 (-362, -11, 70), climbing wall at (-352.5, 69.9), -12.6 to 2.3; 1230 (527, 22, -72), which lies at the foot of the ladder at (512.2, -64.4), 22 to 42: the ladder is the way back up. For 893 see part D, D2.1.
- The dig in 1230 with mark 247 and the one in 1091 with mark 165 belong to no map. Nobody can ever dig there.
- **Element of each sealed chest** (High). The seal breaks only under a hit with a Mote of its element in the weapon; Nova and Supernova break every one (SPEC-0048, Element gate). Soft star glints in the colour of the element rise from the seal until it is broken:

| Element, Motes | Glints | Chests of |
| --- | --- | --- |
| Fire: Fire, Lava | red and orange | 735, 906, 1091, 1129, 1248 |
| Earth: Leaf, Rock | green | 1090, 1230, 1238, 1245 |
| Light: Light, Sun | yellow | 757, 864, 1083, 1253 |
| Water: Bubble, Water | pale blue | 732, 934, 990, 1171, 1249 |
| Air: Fog, Wind | grey-blue | 793, 816, 986, 1078, 1080 |
| Dark: Smoke, Shadow | violet | 796, 893, 1074, 1225, 1247 |

**Loose things** (with coins as groups):

| Pack | With | What | Number and places (x, z) |
| --- | --- | --- | --- |
| 691 | pack | Potion of Meerca Speed | 1: (-828, 1203) |
| 706 | pack | Twelve-Leaf Clover | 1: (94, -570) |
| 735 | pack | Black Bogberries | 1: (3781, -615) |
| 735 | pack | White Bogberries | 1: (3167, -185) |
| 735 | pack | Red Bogberries | 1: (3480, -934) |
| 757 | pack | 1 NP | 17: (8, -252) (-5, -248) (-1, -243) (5, -247) (12, -244) (6, -240) (58, -256) (71, -248) and more in the same rows |
| 822 | pack | Growth Pod | 1: (22, 2004) |
| 861 | pack | Hammer of Thunder | 1: (-221, 2142) |
| 893 | set 11 | Lodestone | 1: (207, 906) |
| 906 | set 0 | Kreludan Metal | 1: (269, 732) |
| 909 | pack | Empty Bucket | 1: (-1906, 1160) |
| 909 | pack | Pliers | 1: (-1934, 1104) |
| 1023 | pack | Sword Blade | 1: (-36, 512) |
| 1023 | pack | Sword Guard | 1: (1, 517) |
| 1023 | pack | Sword Tip | 1: (-8, 550) |
| 1096 | pack | Fyora's Potion | 1: (391, -457) |
| 1096 | pack | Kauvara's Potion | 1: (401, -460) |
| 1096 | pack | Potion of Revival | 2: (393, -408) (383, -445) |
| 1096 | pack | Potion of Meerca Speed | 2: (454, -425) (414, -455) |
| 1096 | pack | Starlight Potion | 2: (452, -403) (377, -476) |
| 1096 | pack | Fyora's Rod | 1: (634, -606) |
| 1129 | pack | 1 NP | 28: (-842, 509) (-827, 509) (-812, 509) (-797, 509) (-782, 509) (-768, 509) (-753, 509) (-738, 509) and more in the same rows |
| 1171 | pack | 1 NP | 2: (-111, 56) (-274, 61) |
| 1171 | pack | Red Juppie | 4: (-188, 102) (-140, 166) (38, 134) (-393, -118) |
| 1184 | pack | Arbendus Flower | 1: (-894, 85) |
| 1184 | pack | Twelve-Leaf Clover | 1: (-1405, 166) |
| 1230 | pack | 1 NP | 16: (122, -259) (130, -249) (131, -237) (138, -227) (150, -219) (161, -211) (174, -205) (186, -203) and more in the same rows |
| 1238 | set 4 | Pink Posies | 1: (2006, -1309) |
| 1250 | pack | Four-Leaf Clover | 1: (1036, -1575) |
| 1253 | pack | Bagguss | 7: (-4, -58) (-46, -47) (-17, -38) (146, -26) (82, -113) (179, -131) (187, -64) |
| 1253 | pack | Ergyfruit | 1: (-52, -9) |
| 1253 | pack | Wild Wartroot | 1: (3, 29) |
| 1300 | pack | Stone of Illumination | 1: (40, -16) |
| 1300 | pack | Faeriewood Stick | 1: (-108, -64) |
| 1327 | pack | Book of Shields | 1: (-32, -39), on the upper level: way over the two floating books, part F, F7 |
| 1335 | pack | Speckled Negg | 1: (169, 6) |

The disc also holds loose records that name no item, only a sum or a drop group: 19 in 934, 3 in 1089, 6 in 947, 4 in 1171, 1 in 1230, 1 in 1163. The load refuses them, so **nothing lies at those places** (SPEC-0021, Edge cases; High). Do not lay out coins there.

Things that lie there only while asked for: Lodestone, Kreludan metal, Posies, poison seeds, the growth pod of 1184 (G3).

**Breakable things** (jars, crates, plants and the like; the shell of a chest is not counted). A hit breaks them and they give what their entry names (SPEC-0048, Break routes and Placed drops on break; the odds of the groups are in SPEC-0021: group 5 is a coin sum of 1 to 5 NP in half the cases; group 6 is 1 to 5 NP in a quarter and a Red or Purple Juppie in half). They are how the player finds coins and food between the chests. High.

| Pack | How many | What they give, with (x, z) where it is worth naming |
| --- | --- | --- |
| 732 | 35 | group 5 in 30; group 0 at (3808, 97): half the time 25 to 75 NP, else an item; group 6 at (3726, -134); a Sludgy jumps out at (3822, 50) and at (3867, 260); (3732, -133) nothing |
| 757 | 46, and one that takes three blows | **Lava Mote** (112, 95); **Light Mote** (119, 25); 50 NP (161, -6); 25 NP (34, -33) (98, -5) (61, -13) (129, -174); 7, 5 and 3 NP in one each; Chokato (-12, -118) (-16, -116) (24, -164); Red Juppie (-23, -80) (195, -183) (164, -77) (123, 24); Purple Juppie in eight; 1 NP in 21. The one of three blows, at (71, 51), gives nothing |
| 758 | 21 | 1 NP in 15; Fire Mote; Smoke Mote; four nothing |
| 777 | 6 | 25 NP each: (-58, -127) (-133, 11) (-144, 11) (-45, 16) (46, 4) (46, -114) |
| 784 | 17 | group 6 each |
| 790 | 21 | 30 NP (2282, -843); 12 NP (2171, -721) (2287, -845); 10 NP (2304, -721); 8 NP (2284, -721); 6 NP (2132, -721) (2164, -739) (2215, -721); 4 NP (2131, -739) (2323, -719); 2 NP (2143, -721); ten nothing |
| 793 | 11 | 25 NP in eight: (164, -58) (164, -54) (121, -46) (121, -33) (106, -39) (96, -71) (114, -48) (114, -64); three nothing |
| 796 | 9 | group 5 each |
| 816 | 36 | 13 blow up with radius 10: eleven give 15 NP, one the White Crystal; of the rest eight give group 4, two 25 NP, one 50 NP, one a Peachpa, eleven nothing |
| 861 | 11 | all blow up, radius 30: nine give 2 NP, two are money chances of group 3, one of them at (-256, 2119) |
| 864 | 35 | all blow up, radius 30: 28 give 2 NP, seven group 3: (-1002, 2061) (-911, 1678) (-835, 2121) (-675, 2066) (-646, 2076) (-705, 2026) (-363, 1702) |
| 874 | 42 | 36 blow up with radius 30: 34 give 2 NP, two group 3, one of them at (-1144, 1844); three, at (-1123, 1826), (-1207, 1791) and (-1206, 1883), blow up with radius 20 and give nothing; three more without pieces stand in the same places |
| 893 | 7 | 30 NP each: (376, 903) (274, 956) (252, 940) (213, 987) (168, 1084) (187, 1090) (433, 899) |
| 906 | 12 | 25 NP each: (307, 698) (298, 693) (345, 738) (292, 778) (256, 757) (284, 810) (295, 796) (267, 720) (279, 700) (309, 713) (324, 741) (299, 765) |
| 909 | 6 | nothing |
| 986 | 16 | group 6 in 15, in four clumps near (988, 220), (1036, 289), (1052, 212) and (1058, 249); (1036, 285) nothing |
| 990 | 30 | group 5 in 27; group 6 at (-132, 24) (-46, -162) (136, -77) |
| 991 | 19 | group 5 each |
| 1056 | 22 | Purple Juppie (44, 349); Red Juppie (42, 403); 1 to 10 NP in 17; three nothing. The five vermin nests are taken away at every load, because their job never starts in this act |
| 1074 | 30 | two **Smoke Motes** (403, 142); group 2 at (681, 339): 40 in 100 for 10 to 40 NP, else perhaps an item; group 6 in nine; eight bring a skeleton (G5.4); ten nothing |
| 1078, 1080, 1081, 1129 | 33, 13, 30, 21 | part E, E8.5 |
| 1083 | 37 | Red Juppie in six: (-582, 1104) (-590, 1092) (-555, 1046) (-519, 1160) (-524, 1110) (-465, 1120); 1 NP in nine; group 5 in eleven; group 6 in seven; four nothing |
| 1090 | 27 | group 6 each, in clumps of three |
| 1091 | 41 | group 6 each |
| 1096 | 27, and the nine parts of the Draik that break off him | Chokato 4; Purple Juppie 3; group 5 nine; group 4 three; group 3 one; **1,000 NP** in one and **2,500 NP** in another; five bring a Sludgy; places in part E, E8.5 |
| 1098 | 18 on the upper floor (y -108) | group 5 each |
| 1171 | 19, and the five drain plugs, of three blows each | group 5 each; the plugs nothing |
| 1173 | 15 | group 6 each |
| 1184 | 80 plants, and four that take three blows | the 80: group 6 each. The four give nothing: (-1265, 276) (-1321, -162) (-708, -373) (-836, -286); their three stages stand on one spot and break one after the other |
| 1220 | 21 plants | group 6 each |
| 1225 | 23, and one that takes two blows | group 6 each; the one of two blows, at (-968, -119), gives nothing, and what is left of it stays |
| 1244 | 10, and the eight pieces of the floor that the script breaks (part C, C7) | Red Juppie (653, -2301) (941, -2048) (962, -2095) (735, -2047); Purple Juppie (728, -1906) (821, -2132); 50 NP (767, -2013); 30 NP (706, -2119); two nothing |
| 1245 | 15 | **Hubert's Chest Key** (696, -2312); 100 NP (627, -2223); 50 NP (553, -2204); 25 NP (802, -2242) (772, -2266) (529, -2178); 15 NP (752, -2230) (780, -2340); Red Juppie (642, -2127); 1 NP in the other six |
| 1246 | 15 | **271 NP** (1156, -2000); 42 NP (1184, -1971); 15 NP (992, -1938); 13 NP (1133, -1979); Red Juppie (1163, -2093); six 3 to 7 NP; 1 NP in four |
| 1247 | 32 | **Lava Mote** (-168, 65); Peachpa (-169, -25); Red Juppie (93, 74) (91, 96) (-98, -21) (-102, -21); Purple Juppie (86, -82) (-138, 103) (-97, -37) (-102, -37); 33 NP (-65, 194); the one at (-172, -37) gives 5 NP and brings the Restless Spirit; three others 5 NP, one 6 NP; six 1 NP; the rest nothing |
| 1248 | 34 | Purple Juppie (67, 241) (-115, 15); Red Juppie (46, -146); Chokato (2, -25); 100 NP (-1, -25); 3 to 7 NP in seven; the one at (-90, 5) brings a Restless Spirit; the rest nothing |
| 1249 | 35 | Red Juppie (200, 306) (145, -101) (152, 127); Purple Juppie (303, -65) (101, 5); Chokato (89, 145); Starberry (383, 154); 12 NP (207, 325); 3 to 7 NP in nine; the rest nothing |
| 1253 | 22 | group 5 each |

- "Blow up" is the blast of SPEC-0048 (Break effect, step 5): it takes 5 health from a hero it reaches and sets off every other blasting thing inside its radius, so a row of them goes up one after another. In the mines (861, 864, 874) every such thing does it, and the hero had better break them from a distance.
- A thing broken stays broken until the pack is loaded again. Then it stands whole once more and gives its drop again, the Lava Mote and the 271 NP too (SPEC-0048, Start mode and reset).
- **A placed coin of 1 NP is worth 1, whatever number stands beside it on the disc.** Some of these things, and some coins lying loose, name the coin itself and carry a number from 3 to 75. The pick-up always adds one of the item, so the number is without effect. Only an entry that names no item pays its number (SPEC-0021, Drop and money flow; High).
- A few of the things counted stand at (0, 0, 0) of their pack, far from any way (two in 861, two in 874, the nine empty ones of 1096).
- The Chest Key of 1245 is a second copy of the key the family gave Tor in Act 1. If the chest in 951 is already open it has no use.
- Things that can be broken but never give anything: 29 in 735, 103 in 989, 28 in 951, 4 in 956, 14 in 1217, one each at (-559, 253) in 1130, (1060, -1541) in 1250 and (182, 2198) in 837, and one of three blows at (83, 2158) in 837. For the root cellar 947 see Act 1, F8.

**Movable blocks of the places of Act 3** (rules, start points and the number of pushes each way: SPEC-0048, Movable blocks and Push limits on disc; no block's place is saved, so every load puts it back; High):

| Pack | Blocks | What they are for |
| --- | --- | --- |
| 758 | one, 3.2 high, at (1978.8, 97.5) | no script asks about it; low enough to climb on from the ground |
| 784 | four at (-10.0, -15.8), (-10.0, -22.2), (-3.6, -15.8) and (2.9, -28.7) | no script asks about them; the first cannot be moved until the others have made room |
| 909 | the farm crate at (-1938.9, 1075.7) | the way to the loft in Act 1 |
| 947 | one at (-27.6, -87.2) | no script asks about it |
| 986 | one at (1050.8, 258.8) | the stair to the ledge (part B, B8.6) |
| 1056 | one at (0, 0) | it cannot be moved in any direction |
| 1078 | three | plates (part E, E6.4) |
| 1090 | one at (-233.1, -581.3) low down, one at (-293.0, -630.6) up at height 130 | no script asks about them |
| 1247 | four | plates; **three of the four are needed for the story**, in a fixed order (part C, C5.3) |
| 1249 | one at (209.9, 14.4), in the middle between four plates at (194.4, -0.6), (220.6, -0.6), (220.6, 25.1) and (194.8, 25.2) | each plate opens its gate for as long as the hero or the block is on it, so the block holds one gate open while he goes through (SPEC-0041, 1249) |

**Loose Motes** (place x, z; one Mote each, height is that of the ground there). Many of them are there only by luck: see the table after this one.

| Pack | Motes |
| --- | --- |
| 685 | Shadow (-331, -661) (-421, -636) |
| 696 | Leaf (-320, 665) |
| 704 | Wind (1400, -1015) |
| 722 | Bubble (2513, -1002) (2556, -1079) (2665, -966) (2650, -859) (2646, -1073); Fire (2581, -1019) (2567, -1015); Fog (2550, -833); Rock (2465, -968); Shadow (2658, -1002); Water (2633, -1095) |
| 732 | Rock (3829, 203); Shadow (4107, -54); Sun (3831, 27) (4045, -148); Water (3810, -142); Wind (3908, 114) |
| 735 | Bubble (3513, -271); Leaf (3190, -789); Light (3135, -712) (3449, -877); Nova (3379, -691); Rock (3200, -515); Shadow (3614, -725); Water (3181, -305) |
| 753 | Leaf (1755, -293) (1930, -274); Rock (1746, -80) (2134, -369); Shadow (1979, -486) |
| 757 | Water (-3, -258) (93, -27) |
| 758 | Leaf (1755, 387); Light (1969, 2); Rock (2063, 97); Shadow (2122, 226) |
| 772 | Water (2193, 317) (2552, 276) |
| 796 | Nova (2999, -624); Rock (2803, -278); Shadow (2812, -391); Smoke (3039, -601); Water (2705, -397); Wind (2386, -488) |
| 800 | Leaf (308, 2283); Rock (481, 2433); Wind (341, 2334) |
| 809 | Lava (-794, 2478) |
| 816 | Supernova (-660, 2379) |
| 822 | Nova (-376, 2177); Rock (-190, 2389) (-45, 2025); Supernova (-423, 2199); Wind (-507, 2400) |
| 837 | Rock (-81, 2277); Shadow (172, 2195) |
| 842 | Rock (34, 1529); Shadow (196, 1682); Water (-17, 1554); Wind (35, 1687) |
| 861 | Shadow (-237, 2183); Smoke (-354, 1998) |
| 864 | Nova (-933, 1561) |
| 880 | Leaf (1329, -719) (1837, -1054); Rock (1536, -833); Water (1853, -963) (1761, -945) (1481, -680) |
| 886 | Leaf (1038, -946) (933, -1098); Rock (817, -888); Water (804, -777) (1084, -589) (973, -1009) |
| 893 | Nova (266, 1065); Rock (946, 554) (738, 1059); Wind (1073, 1015) (418, 1121) |
| 909 | Leaf (-1993, 1346); Light (-1797, 1141); Rock (-1975, 1034) |
| 934 | Fog (-1468, 1270) (-1121, 967); Leaf (-1339, 1067) (-1234, 935) (-961, 1145); Water (-1337, 1218) (-1424, 1221) |
| 951 | Fire (-22, 0) |
| 956 | Fog (-708, -620); Leaf (-565, -510) (-547, -696) (-303, -634); Sun (-610, -825); Supernova (-209, -698); Water (-624, -572) |
| 986 | Fire (958, 5) (920, 69) (1006, 198); Rock (1002, 36) (1056, 224) (1140, 69); Shadow (908, -21) (1018, 191); Sun (1035, 184); Wind (1040, 287) |
| 991 | Bubble (1254, -315); Rock (1253, -102); Shadow (1201, -280); Supernova (1184, -334); Water (1244, -309) (1247, -323); Wind (1268, -273) (1192, -313) |
| 1023 | Leaf (-129, 528); Light (445, 553) (412, 779); Smoke (388, 554); Wind (-18, 513) |
| 1066 | Fog (-642, 460) (-669, 702) (-685, 754); Leaf (-675, 622) (-816, 803); Light (-547, 741) |
| 1074 | Smoke (607, 234) (700, 258) |
| 1078 | Supernova (-342, -753) |
| 1080 | Lava (-276, 125) (-352, 79) (-492, 53); Water (-244, -127) |
| 1081 | Light (-551, 249) |
| 1083 | Sun (-533, 1160) |
| 1171 | Bubble (7, -101) (-431, -118); Fog (102, 14) (-205, 30) (-175, -34); Shadow (5, 51) (-256, 166) (-245, 33) (-430, -7); Water (-347, -52) |
| 1184 | Bubble (-955, -171); Fog (-972, -292) (-941, -119); Leaf (-954, 128); Light (-856, 68) |
| 1225 | Nova (-1224, 344) |
| 1230 | Leaf (93, -133) (485, -187); Light (56, 22) (474, -302); Water (106, -262) (55, -308) (280, -194) |
| 1238 | Rock (2266, -1350) (2049, -1133); Wind (1949, -1216) |
| 1250 | Fire (1343, -1750); Fog (1140, -1679); Leaf (1401, -1566); Rock (1387, -1595); Shadow (1075, -1584); Water (1246, -2026) (1381, -1399) |
| 1253 | Bubble (121, -105); Rock (55, -160); Smoke (-76, -90); Wind (28, -97) |
| 1257 | Leaf (1613, -1811); Shadow (1771, -1768) |
| 1300 | Bubble (-10, -162) (-9, -152) (9, -152) (8, -172) (10, -161) (-9, -171); Fog (1, 65) (1, 58) (-4, 62) (-118, -41); Light (92, -79) (-63, -105); Nova (56, 132); Wind (196, -50) (-182, -47) |
| 1327 | Nova (-2, 56) and Sun (-2, -56), both on the upper level (part F, F7); Smoke (59, -58) |
| 1335 | Wind (-213, -199) |
| 1433 | Sun (13, 10) |

Set 0 of 1096 brings seven Lava and six Water Motes for the Draik's fight as well. A few records of 1163, 1184 and 1230 stand at (0, 0, 0); nobody finds them.

**Motes behind the luck gate.** These are laid out only when a luck draw at the load of the pack allows it (SPEC-0021, "Pickup dispatch and the luck gate"): with luck 0 **never**, with luck n in trunc(4.1667 n) of 101 loads, each Mote by its own draw. All other Motes of the table above are there at every load, and none of the other loose things of this section has the gate. High (disc and code).

| Pack | Only by luck |
| --- | --- |
| 732, 753, 758, 842, 934, 1023, 1238, 1253, 1433 | every Mote of the pack |
| 722, 735 | all but the Bubbles; in 735 the Leaf and the Nova are sure too |
| 796 | all but the Nova |
| 800 | Leaf, Wind |
| 880 | all but the Leaf at (1837, -1054) |
| 886 | all but the Water at (973, -1009) |
| 893 | all but the Nova |
| 909 | Light, Rock |
| 956 | Fog, the three Leaf, Sun |
| 986 | Fire (1006, 198); Rock (1140, 69); Shadow (908, -21); Wind |
| 991 | all but the Bubble and the Water at (1244, -309) |
| 1066 | all but the Fog at (-669, 702) and (-685, 754) |
| 1230 | the Leaf and Light, not the Water |
| 1250 | Fire, Fog, Leaf, Shadow |
| 1300 | Fog (-118, -41); Nova; both Wind |

**Where the Rope Gun is of use** (from step 3.34 on). All aim targets of the packs a hero can stand in, x, y, z. They are on from the load unless the table says otherwise. Places and switching High; "leads to" is from the ground and item data (Medium-High).

| Pack | Targets | Leads to | Needed for the story |
| --- | --- | --- | --- |
| 685 | (-374.7, 21.3, -321.0), (-374.7, 17.6, -273.4) | over the second gap, there and back (part E, E5.2) | no, if the side slabs carry the hero |
| 691 | (-833.1, 67.3, 1201.0) | the flat top at height 56.8 beside the road, about 35 by 54, with the Potion of Meerca Speed (-828.3, 1202.8). No walk, ledge or jump was found that leads up, so in Act 1 the potion can be seen but not taken | no |
| 758 | (2021.6, 121.6, 107.5) | a narrow roof ridge at height 112 to 115; nothing lies there | no |
| 956 | three | the shaft (part D) | **yes**, 3.40 |
| 1080 | (100.5, 9.4, 157.0) and (65.0, 8.9, 160.3); (-175.7, 8.7, 203.7) and (-155.1, 8.7, 188.7); (-248.0, 2.9, 127.9) | the first two pairs hang over two hollows of the cave floor; the last over the edge of the lava where the Lava Mote (-276, 125) lies | no |
| 1091 | (406.5, 31.2, -503.7), always on; (404.4, -48.6, -556.9), (439.3, -48.6, -562.0) and (474.6, -48.6, -644.6) only with set 1; (453.5, -48.6, -514.2) and (492.4, -48.6, -541.1) only with set 0; (403.2, -48.6, -613.2) only with set 2 | the pillar field and its chests | no |
| 1096 | two | foot and round room of the tower (part E) | **yes**, 3.59 |
| 1129 | four | over the corridor, and high ledges with a chest (part E, E3.3) | **yes**, 3.47 |
| 1350, 1353 | two and one | a Nova and a Supernova Mote in Act 4 (guide to Act 4, C14) | no |
| 1433 | (11.4, 46.5, -11.4), (-11.0, 46.5, -11.0), (11.4, 46.5, 11.4), (-11.3, 46.5, 11.3) | under the ceiling of Vorsh's shop; nothing lies up there | no |

**Loose things that are not on the way.** Computed from the ground data, with every placed object in its first pose; not played (Medium). Walls were counted for walking and pull-ups but not for jumps. The other loose Motes were found within walking, or an ordinary pull-up or jump, of the ground round them, except four for which no ground was found close below: 685 (-331, -661), 934 (-961, 1145), 1171 (-430, -7), and the Neopoint of 1171 at (-274, 61). Whether those four can be had is open.

| Pack | Thing | How |
| --- | --- | --- |
| 706 | Twelve-Leaf Clover (93.6, 54.0, -570.1) | from the south at (97, 51.9, -603), one jump |
| 800 | Rock Mote (481.1, 305.7, 2433.5) | pull-up of 6.6 at (477, 2428), from height 298.6 to 305.2 |
| 986 | Rock Mote (1140.4, 116.0, 68.9) | two pull-ups, at (1133, 27) and (1139, 49); the second is 6.5 high |
| 1300 | Faeriewood Stick | a branch, 25 above the terrace (SPEC-0058, goal 117) |
| 1080 | Lava Motes (-276.1, -4.1, 124.6) and (-351.9, -15.6, 78.8) | they hang over **deadly lava** at height -15.5. Round solid stones lie in it; one, top at -10.9, is right under the first. Whether a hero can stand on them is open |
| 822 | Wind Mote (-507.5, 205.6, 2399.7) | on the second stone of the story's own way to the lift (part D, D3.3, leg 4): top 201.7; from the first stone (top 206.8) a running leap over 15, downward |
| 986 | Rock Mote (1001.9, 117.1, 35.6) | on a post about 4 across, top 117.0, 14 above the ground. Two of its sides are climbing walls, from 103.3 to 117.1: one facing +x at (1003.7, 37.3), 2.6 wide, one facing +z at (999.9, 36.8), 3.8 wide. Climb either to the top (High for the walls) |
| 991 | Shadow Mote (1201.2, 67.7, -279.6) | over the bounce pad beside it, the slanting patch x 1181 to 1194, z -294 to -279, height 65 to 66: from the roof to the west (height 79 to 83, near (1168, -290)) leap down onto the pad and bounce east (Medium, worked out from the pad rule of SPEC-0033) |

None of these is needed for the story. Default for the open ones: leave them where they are, and do not add a way. The Sun Mote of 800 at (340, 2305) belongs to a set of Act 1 and is not there in this act.

**Save points of the act:**

| Pack | Places |
| --- | --- |
| 691 | -1706.44, 45.56, 1193.25 |
| 699 | 642.36, 60.79, -539.96; 785.19, 63.05, -598.79 |
| 706 | 18.86, 55.77, -522.99 |
| 722 | 2439.31, 120.32, -1069.4 |
| 735 | 3628.95, 116.21, -687.66; 3187.69, 117.45, -535.05 |
| 753 | 2094.96, 80.23, -577.59; 1739.73, 79.33, -266.0 |
| 758 | 1857.66, 83.13, 228.84 |
| 796 | 2462.42, 72.79, -457.6; 2334.75, 79.31, -211.61; 2881.21, 95.53, -520.67 |
| 800 | 391.38, 297.69, 2354.57; 460.41, 305.01, 2316.85 |
| 822 | -660.33, 147.81, 2331.76 |
| 851 | 173.24, 81.08, 1399.4 |
| 861 | -240.74, 71.17, 2135.87; -533.75, 51.09, 1922.84 |
| 864 | -899.5, 41.38, 2216.98; -985.16, 33.64, 1976.38; -1226.01, 55.37, 2131.28; -963.23, 42.46, 1699.9 |
| 880 | 1666.66, 160.02, -927.58 |
| 886 | 1093.99, 49.7, -646.68 |
| 893 | 318.31, 58.49, 1085.83; 774.95, 55.59, 822.85; 777.24, 45.11, 836.11 |
| 934 | -1537.2, 49.46, 1123.2 |
| 956 | -646.78, -7.5, -668.57; -662.17, 122.56, -721.45 |
| 986 | 1075.99, 208.65, 226.36; 991.46, 271.34, 238.62; 1111.38, 103.04, 25.23 |
| 990 | -3.95, 28.57, 120.98 |
| 991 | 1304.33, 37.79, -399.0 |
| 1023 | -27.31, 25.43, 609.27 |
| 1056 | 129.07, 23.63, 396.96 |
| 1066 | -732.92, 47.04, 835.55 |
| 1074 | 417.4, -28.75, 114.27 |
| 1078 | -377.0, 1.68, -434.0; -395.0, 1.68, -698.0 |
| 1079 | -613.97, -45.77, 106.14 |
| 1080 | -578.25, 0.78, 146.29; -374.35, 0.9, -145.52 |
| 1081 | -490.0, -45.73, -132.0 |
| 1091 | 560.98, -63.34, -567.87 |
| 1098 | -15.31, -127.28, -83.3 |
| 1129 | -1244.06, 12.02, 503.01; -578.44, 5.89, 510.5 |
| 1184 | -734.67, 55.97, 321.28; -892.97, 83.31, -157.86; -820.7, 135.87, -315.25 |
| 1230 | 192.56, 30.71, -159.85 |
| 1238 | 2075.75, 161.25, -951.15 |
| 1244 | 913.33, 105.9, -1970.13; 811.43, 125.89, -1935.78 |
| 1245 | 536.26, 63.06, -2107.44 |
| 1246 | 1030.0, 39.48, -2091.0 |
| 1250 | 1258.97, 123.18, -1326.69; 1079.78, 151.77, -2033.71 |
| 1257 | 1638.19, 134.65, -1846.95 |
| 1300 | 15.43, 1514.5, 101.27 |
| 1327 | -61.63, 8.75, -35.77 |
| 1335 | -212.15, 18.52, -192.74; 190.16, 19.14, 115.9 |
| 1428 | -11.16, 8.25, -257.92 |

### G9. Journal

A row appears with its first flag and is ticked off with its second. Story rows of the act, in the order of the list:

| Row | Opens | Ticked off | Title | Task in short |
| --- | --- | --- | --- | --- |
| 90 | 250 | 251 | Brightvale | reach Brightvale |
| 91 | 251 | 252 | Audience with the King | speak to the king |
| 92 | 252 | 253 | (the library rows) | first book |
| 93 | 253 | 254 | (the library rows) | second book |
| 94 | 254 | 255 | (the library rows) | third book |
| 95 | 255 | 256 | (the library rows) | fourth book |
| 96 | 256 | 305 | The Darkest Faerie | the dungeons and the rod |
| 97 | 76 | 273 | Get Illusen's Charm | win back the charm |
| 98 | 76 | 86 | Free Market Town | beat the Black Knight |
| 99 | 76 | 6 | Free Tor's Farm | clear the nest |
| 100 | 76 | 59 | Free Cogham Village | free the miners |
| 101 | 76 | 67 | Free Illusen's Village | wake Illusen |
| 102 | 301 | 302 | Into Meridell | a way through the cloud wall |
| 103 | 302 | 284 | Into Meridell | use the globe |
| 104 | 284 | 303 | Into Meridell | hide from the minions |
| 105 | 303 | 304 | Into Meridell | a way into the dungeons |
| 106 | 304 | 305 | Into Meridell | treasure to the thieves |
| 107 | 305 | 675 | Fyora's Rod | through the sewers |
| 108 | 675 | 311 | Fyora's Rod | through the upper dungeons |
| 109 | 311 | 312 | Fyora's Rod | keys |
| 110 | 312 | 314 | Fyora's Rod | back to the caves |
| 111 | 314 | 315 | Fyora's Rod | into the vault |
| 112 | 315 | 317 | Fyora's Rod | take the rod |
| 113 | 317 | 318 | Save King Skarl | out of the dungeons |
| 114 | 318 | 319 | Save King Skarl | out of the chute |
| 115 | 319 | 321 | Save King Skarl | to the king's chambers |
| 116 | 322 | 332 | Save Queen Fyora | to the Queen's chambers |
| 117 | 323 | 324 | Save Queen Fyora | open her doors |
| 118 | 324 | 326 | Save Queen Fyora | reach her |
| 119 | 326 | 331 | It's a Trap! | follow her orders |
| 120 | 331 | 338 | Find Jerdana's Orb | the orb |
| 121 | 281 | 279 | Mechanical Fruit Picker | ask the father for a tool |
| 122 | 301 | 281 | Illusen the Earth Faerie | find Illusen |
| 123 | 281 | 282 | Illusen the Earth Faerie | the charm and a way up |
| 124 | 282 | 284 | Illusen the Earth Faerie | wake her |
| 125 | 259 | 260 | Repair Brightvale Bridge | find Brendel |
| 126 | 260 | 265 | Repair Brightvale Bridge | help Fautt |
| 127 | 260 | 264 | Bogberry Cure | three berries |
| 128 | 460 | 269 | Fang Necklace | the necklace |
| 129 | 268 | 269 | The Werelupe Burrows | past the skull |
| 130 | 269 | 270 | The Werelupe Burrows | use the necklace |
| 131 | 276 | 278 | Missing Farmers | find the farmers |
| 132 | 286 | 287 | Missing Miners | find the mine |
| 133 | 287 | 288 | Missing Miners | Brennan |
| 134 | 287 | 289 | Missing Miners | Giovanni |
| 135 | 287 | 290 | Missing Miners | Elspeth |
| 136 | 287 | 291 | Missing Miners | Otto |
| 137 | 287 | 292 | Missing Miners | Stanley |
| 138 | 287 | 293 | Missing Miners | the mayor |
| 139 | 296 | 297 | Market Town | what befell the town |
| 140 | 297 | 298 | The Black Knight | beat him |
| 141 | 298 | 299 | The Black Knight | the reward |

- Rows whose second flag comes before the first are listed as done at once.
- Two rows can be open side by side in groups A to E of the story. That is right.
- **Never listed** in this act because nothing sets their first flag: Wild Whinnies, the vermin catcher, Lady Felina's party, crimson Ergyfruit, bounty hunt, missing explorer, angry Mozitos, hat feathers, signet ring, Mortog races.
- Side quests left open from Act 1 (Arbendus flower, Spyder venom, magic skull) stay open for good. All others: SPEC-0049, "Side-quest steps".

**On the map page** (rules: SPEC-0051). An open row puts its icon at its marker (x, z) on the page of its area. High (disc and code; not played).

| Story row | Marker; page |
| --- | --- |
| 90 | (1, -147); Brightvale Castle |
| 92, 93, 94, 95 | (-134, -55); Brightvale Castle |
| 105, 106 | (434, 649); Meridell Village |
| 107 | (580, 259); Ancient Sewers |
| 116 | (0, -224); Fyora's Palace |
| 123 | (1013, -1147); Western Brightvale |
| 126 | (2541, -993); Bogshot Village |
| 129, 130 | (1016, -1999); Werelupe Woods |
| 132 | (-131, 2144); Cogham Steppes |
| 133 to 138 | (-363, 1713), (-741, 1674), (-1086, 1827), (-1042, 1825), (-1075, 2068), (-900, 2167); Abandoned Mines |
| 139, 141 | (1277, -384); Market Town |
| 140 | (1010, 238); Black Keep Grounds |

These rows name a page but put no icon on it: 97 Werelupe Woods; 108 Ruined Caves; 109 Oubliette; 110 Knights Crypts; 111 Ancient Castle Spires; 112, 113 Meridell Treasure Vault; 114 Food Chute; 115 Meridell Castle 4th Floor; 117 to 120 Fyora's Palace; 122, 124 Illusen's Glade; 125 Bogshot Village; 127 Bogshot Swamp; 128 Werelupe Graveyard; 131 Shadowglen Woods. The rest (91, 96, 98 to 104, 121) name none, so Cross does nothing on them.

| Side row (open, done) | Marker; page |
| --- | --- |
| The Arbendus Flower (386, 387) | (383, 533); Meridell Village |
| Hunting Drackonacks (389, 392) | (751, 817); Drackon Ridge |
| The Kreludan Sword (405, 406), then (406, 407) | (322, 873); Drackon Ridge, then (2577, -1067); Bogshot Village |
| The Gelert Family Crypts (416, 417) | (2612, 300); Brightvale Coast |
| Worried Sister (419, 420), then (420, 421) | (2547, -1052); Bogshot Village, then (1767, 257); Brightvale Village |
| Motara the Mote-Keeper (423, 424), then (424, 425) | (31, 1106); Drackon Ridge, then (1818, 277); Brightvale Village |
| The Thunderhammer (462, 463) | (516, 2413); Cogham Steppes |
| A Magic Skull (482, 483) | (-27, 391); Meridell Village |
| Spyder Venom (491, 492) | (387, 853); Meridell Village |
| A Growth Pod (513, 514) | (20, 1638); Cogham Village |
| Mayor's Broken Watch (518, 519) | (39, 1723); Cogham Village |
| Lodestone (524, 525) and (525, 526), then (526, 527) | (376, 998); Drackon Ridge, then (175, 1605); Cogham Village |
| Cynthia's Noil (539, 540) | (2011, 198); Brightvale Village |
| Lighthouse (542, 543), then (543, 544) | (2965, 405), then (3012, 313); Brightvale Coast |
| Poison Seeds (568, 569) | (2549, -992); Bogshot Village |
| Pink Posies (579, 580) | (1216, -296); Market Town |
| Guild jobs (585, 586), (587, 588), (588, 589) | (1241, -1608); Werelupe Woods; (-1926, 1080); Ellis Family Farm; (753, 789); Drackon Ridge |
| Guild jobs (590, 591), (591, 592), (592, 593) | (2965, 405); Brightvale Coast; (2179, 259); Brightvale Coast; (2052, 458); Brightvale Village |

First steps not in the table (Magic Skull, Spyder Venom, Growth Pod, Posies and so on) have no icon. The icon of a side quest left open stays on its page.

**"Treasures: n of m".** n and m count chests, sealed chests and digs by their mark (G8), not by the pack they stand in. The m of each page:

- Brightvale: Castle 4, Mountain Passage 7, Dungeon Ruins 6, Outskirts 1, Coast 3 (one is in the lighthouse, 784), Western Brightvale 2, Crossroads 2, Steppe Plateau 3; the village has no line.
- Bogshot: Sinkholes 2, Swamp 3, village none. Rathbone Crypts 3.
- Werelupes: Woods 2, Graveyard 2, Burrows Upper 6, Middle 4, Lower 6, Sinkholes 4 (mark 148 is in 1249), Crypt of the Fallen 7 (146 is in 1253), of the Sentries 9, of the Exiled 9 (25 is in 1244).
- Farm Road 3, Ellis Family Farm 4 (three are not in 909 itself but in 950, 951 and 955), Root Cellar 2, Drackon Ridge 7, Old Mine 9 (127, 168, 169 and 176 are in 1074), Haunted Tombs 1.
- Shadowglen Woods 4, Illusen's Glade 4, Meriload Mine 2, Abandoned Mines 2, Cogham Steppes 1; Shadowglen Burrows and Cogham Village none.
- Market Town none, Black Keep Grounds 2, Black Keep Dungeon 11 (179 to 182 are outside, in 986).
- Meridell: Plains 3, Outskirts 1, Courtyard 2, Sewers 3, Ancient Sewers 6, Bandit Caves 4, Ruined Caves 19 (131 and 149 to 162 are in the Oubliette, 1078, whose own page has no line), Ancient Castle Spires 15, Treasure Vault 8, Castle 3rd Floor 2, 4th Floor 1. No line: the village, the Knights Crypts, the Food Chute, Castle 1st, 2nd and 5th Floor.
- Faerieland: no page has a line.
- The chest of 800 (mark 118), the one of 822 (mark 0) and the dig of 1230 with mark 247 count on no page.

**Four of these can never be filled**, and that is right: Ancient Castle Spires ends at 14 of 15 (the dig with mark 165 cannot be dug), the Treasure Vault at 4 of 8 (57 to 60 lie in 1170, which cannot be entered), Castle 4th Floor and Cogham Steppes at 0 of 1 (no chest or dig has their marks, 189 and 178).

**Packs without an area of their own**: 685, 696, 718, 720, 721, 984, 989, 1098, 1122, 1173, 1217, 1251, 1255, 1433 and the shops, houses and small interiors. There the map opens only while an area is lent by a script. Touching a trigger of one of these packs lends it: 685 the Oubliette or the Ruined Caves; 696 Shadowglen Woods, Meridell Outskirts, Drackon Ridge or Meridell Plains, by the side the hero is on; 1098 Castle 1st or 2nd Floor; 1122 the 3rd, 4th or 5th Floor; 1255 Werelupe Burrows Upper or Lower. Each load of a transition world takes the lent area away again. In all other cases the map does not open.

### G10. Music and sound

#### G10.1 The tunes

Each pack names a stream, a bank and a sound block. Resources: stream + 146, bank + 10, block + 395. While flag 216 is on (always here) and the pack's key passes, the **dark version** plays: stream + 55, bank + 67, same block. A pack with key 0 never turns dark.

| Key | Passes while | In Act 3 it ends at |
| --- | --- | --- |
| 1 | 83 on, 5 off | the nest, 1217 |
| 2 | 10 on, 322 off | the Sisters, 1122 |
| 3 | 64 on, 283 off | the Glade top, 985 |
| 4 | 57 on, 58 off | the mines, 864 |
| 5 | 74 on, 263 off | the serpent, 735 |
| 6 | 85 on, 298 off | the Black Knight, 989 |
| 7 | 92 on, 94 off | not in this act; it passes all through it |
| 8 | 248 on | never |

| Stream, bank, block | Key | Packs |
| --- | --- | --- |
| 47, 58, 50 | 2 | 685, 1079, 1080 |
| 14, 18, 16 | 1 | 691, 934 |
| 29, 37, 31 | 2 | 696, 1066 |
| 54, 66, 57 | 6 | 699, 702, 704, 717 |
| 5, 5, 6 | 6 | 703 |
| 20, 27, 22 | 6 | 705 |
| 17, 23, 19 | 3 | 706, 956, 984 |
| 2, 2, 2 | 5 | 713, 735 |
| 28, 36, 30 | 2 | 714, 1023, 1131, 1133, 1136, 1139, 1140, 1143, 1172 |
| 46, 57, 49 | 0, never dark | 719 |
| 1, 1, 1 | 5 | 722, 745, 748, 749, 750, 752 |
| 2, 6, 2 | 5 | 732 |
| 5, 5, 6 | 0, never dark | 753, 772 |
| 8, 9, 9 | 0, never dark | 757 |
| 3, 3, 3 | 0, never dark | 758, 776, 783, 784, 786, 787, 788, 789 |
| 4, 4, 5 | 0, never dark | 777 |
| 4, 4, 4 | 0, never dark | 793 |
| 33, 14, 12 | 0, never dark | 790 |
| 6, 6, 7 | 0, never dark | 796 |
| 16, keep, keep | 0, never dark | 799 |
| 9, 10, 10 | 4 | 800, 822, 837 |
| 19, 26, 21 | 4 | 809, 816, 861, 864, 874 |
| 7, 7, 8 | 4 | 842, 855, 856, 857, 858, 859 |
| 9, 7, 8 | 4 | 851 |
| 54, 66, 57 | 5 | 880, 886, 1238 |
| 10, 12, 11 | 2 | 893 |
| 11, 6, 11 | 2 | 906, 908 |
| 45, 56, 48 | 1 | 909, 951, 955 |
| 0, 56, 48 | 1 | 950 |
| 17, 21, 19 | 3 | 985 |
| 33, 27, 22 | 6 | 986 |
| 20, 29, 22 | 6 | 989 |
| 21, 28, 23 | 6 | 990 |
| 30, 38, 32 | 6 | 991, 1005, 1008, 1011, 1014, 1017, 1020 |
| 26, 34, 28 | 2 | 1056 |
| 8, 9, 9 | 2 | 1074 |
| 48, 59, 51 | 2 | 1078, 1081 |
| 0, 0, 0 | 2 | 1083 |
| 22, keep, 24 | 2 | 1089 |
| 22, 30, 24 | 2 | 1090 |
| 23, 31, 25 | 2 | 1091 |
| 24, 13, 26 | 2 | 1096 |
| 27, 35, 29 | 2 | 1098, 1121, 1122, 1152, 1156, 1159, 1163, 1173 |
| 31, 39, 33 | 2 | 1129, 1130, 1171 |
| 34, 43, 36 | 1 | 1184, 1220, 1225 |
| 34, 41, 36 | 1 | 1217 |
| 29, 37, 31 | 3 | 1230 |
| 50, 61, 53 | 0, never dark | 1244, 1245, 1246 |
| 8, 62, 54 | 0, never dark | 1247, 1248, 1249 |
| 53, 65, 56 | 0, never dark | 1250, 1251 |
| 49, 60, 52 | 0, never dark | 1253 |
| 50, 60, 52 | 0, never dark | 1255, 1256 |
| 52, 63, 55 | 0, never dark | 1257 |
| 12, 45, 14 | 7 | 1299 |
| 12, 16, 14 | 7 | 1300 |
| 15, 15, 14 | 7 | 1327 |
| 15, 17, 14 | 7 | 1335, 1344 |
| 27, 20, none | 0, never dark | 1428, 1433 |

"-3600" on the disc means "leave what is there": such packs show "keep".

**Music key and tint key are two things**, and the original has it so. In these packs they differ:

| Pack | Music key | Tint keys |
| --- | --- | --- |
| 696 Crossing round the town | 2 | 1, 2 |
| 699 Western Brightvale, bridge | 6 | 2, 6 |
| 702 Crossroads, south | 6 | 5 |
| 706 Illusen's Glade, approach | 3 | 2, 3 |
| 719 road to the Haunted Tombs | 0 | 2 |
| 851 Cogham, road | 4 | 2, 4 |
| 880 Crossroads | 5 | 5, 6 |
| 886 Western Brightvale, landing | 5 | 6 |
| 1066 Meridell Outskirts | 2 | 1, 2 |
| 1230 Meridell Plains | 3 | 2 |

These packs have a music key but no zone with a key: the dark tune plays and the picture **never turns purple**. That is every pack of the tune table with a key from 1 to 7 that is neither in the table above nor in this list: 691, 704, 705, 713, 714, 722, 732, 735, 800, 809, 816, 822, 837, 842, 893, 909, 934, 956, 985, 986, 991, 1023, 1056, 1184, 1238. In the packs of this list the two keys are the same. The six shops of the town (1131, 1133, 1136, 1140, 1143, 1172) have the dark tune and never turn purple.

#### G10.2 Placed sounds that can be heard

Rules: SPEC-0031, placed sound emitters. R is where a loop falls silent, r where it is full. All others in the packs are silent, because their cue is empty in the pack's block: do not add torches to the Rathbone crypt (757) or any loop to occupied Meridell Village.

| Pack | Sound, cue | Cue volume | Number | R; r | Places (x, y, z), up to six |
| --- | --- | --- | --- | --- | --- |
| 696 | river, 4 | 80 | 4 | 65 to 150; 5 to 100 | (-665, 30, 793) (-306, 28, 842) (-364, 45, 532) (-247, 50, 61) |
| 699 | waterfall, 3 | 100 | 1 | 100; 50 | (693, 46, -645) |
| 699 | river, 5 | 80 | 1 | 90; 60 | (716, 46, -578) |
| 702 | waterfall, 3 | 100 | 2 | 25 to 75; 10 to 25 | (1842, 145, -746) (1754, 131, -700) |
| 704 | waterfall, 3 | 100 | 2 | 75 to 100; 25 to 30 | (1224, 81, -865) (1392, 133, -1008) |
| 706 | waterfall, 3 | 50 | 2 | 50 to 100; 25 to 50 | (57, 49, -488) (80, 54, -613) |
| 706 | river, 5 | 100 | 2 | 60 to 65; 15 to 20 | (-20, 57, -536) (183, 40, -484) |
| 714 | river, 7 | 80 | 1 | 150; 75 | (639, 27, 375) |
| 722 | creaking wood, 4 | 85 | 9 | 20 to 40; 10 to 30 | (2540, 120, -856) (2557, 116, -893) (2621, 114, -985) (2527, 112, -1085) (2536, 116, -953) (2614, 131, -817) and others |
| 722 | camp fire, 6 | 120 | 2 | 20 to 40; 5 to 20 | (2575, 116, -1016) (2575, 119, -1016) |
| 735 | lamp, 4 | 120 | 28 | 8; 2.5 | (2770, 116, -732) (2923, 118, -646) (2976, 118, -348) (2952, 118, -364) (3056, 116, -501) (3068, 116, -519) and others |
| 745 | creaking wood, 4 | 85 | 1 | 20; 5 | at the centre |
| 745 | camp fire, 6 | 120 | 1 | 20; 5 | (28, 0, -2) |
| 748 | creaking wood, 4 | 85 | 1 | 20; 5 | at the centre |
| 748 | camp fire, 6 | 120 | 1 | 30; 5 | (26, 0, 0) |
| 749 | creaking wood, 4 | 85 | 1 | 20; 5 | at the centre |
| 749 | camp fire, 6 | 120 | 1 | 30; 5 | (26, 0, 0) |
| 750 | creaking wood, 4 | 85 | 1 | 20; 5 | at the centre |
| 750 | camp fire, 6 | 120 | 1 | 30; 5 | (26, 0, 0) |
| 752 | camp fire, 6 | 120 | 1 | 30; 5 | (26, 0, 0) |
| 753 | waterfall, 3 | 100 | 2 | 40; 10 | (1777, 78, -252) (1754, 83, -329) |
| 758 | forge, 4 | 120 | 1 | 35; 15 | (1872, 82, 178) |
| 758 | fountain, 5 | 55 | 1 | 35; 18 | (1941, 89, 332) |
| 772 | waterfall, 3 | 100 | 2 | 60 to 80; 20 | (2338, 60, 79) (2915, 102, 31) |
| 790 | a loop of the pack's own block (which sound: not named), 6 | 55 | 11 | 20 to 25; 10 | (2071, 44, -941) (2132, 45, -783) (2192, 37, -764) (2244, 37, -764) (2285, 45, -839) (2296, 45, -908) and others |
| 800 | howling wind, 4 | 55 | 7 | 20 to 40; 5 to 10 | (230, 239, 2231) (441, 305, 2370) (523, 309, 2385) (479, 308, 2349) (499, 307, 2432) (337, 300, 2320) and others |
| 800 | far waterfall, 12 | 100 | 2 | 60 to 70; 20 to 30 | (471, 288, 2255) (328, 247, 2117) |
| 809 | boiling lava, 8 | 120 | 1 | 30; 10 | (-790, 199, 2481) |
| 809 | lava steam, 9 | 120 | 1 | 20; 5 | (-799, 203, 2480) |
| 816 | chain, 5 | 120 | 5 | 10; 5 | (-642, 140, 2293) (-667, 139, 2327) (-651, 143, 2380) (-660, 163, 2379) (-699, 159, 2424) |
| 822 | waterfall, 0 | 125 | 1 | 90; 40 | (-506, 198, 2464); a second one lies at the origin, where nobody comes |
| 822 | howling wind, 4 | 55 | 13 | 20 to 40; 5 to 20 | (-626, 202, 2363) (-500, 202, 2404) (-331, 234, 2413) (-178, 257, 2389) (-356, 207, 2309) (-272, 214, 2244) and others |
| 822 | river, 6 | 80 | 12 | 20 to 80; 10 to 40 | (-506, 190, 2406) (-213, 237, 2419) (-257, 219, 2381) (-306, 219, 2378) (-357, 205, 2337) (-332, 113, 2214) and others |
| 822 | waterfall in the canyon, 8 | 125 | 2 | 40 to 50; 10 to 20 | (-534, 147, 2270) (-422, 186, 2381) |
| 822 | waterfall in the cave, 9 | 125 | 2 | 30 to 50; 10 to 20 | (-175, 251, 2437) (-127, 134, 2063) |
| 822 | ditch, 10 | 85 | 2 | 20 to 30; 5 to 10 | (-220, 229, 2367) (-538, 147, 2256) |
| 822 | far waterfall, 12 | 100 | 2 | 30; 15 | (-626, 135, 2251) (-538, 154, 2254) |
| 842 | waterfall, 3 | 125 | 1 | 85; 20 | (116, 98, 1771) |
| 842 | burning house, 4 | 127 | 11 | 20 to 25; 10 to 15 | (222, 83, 1547) (205, 87, 1597) (151, 87, 1620) (107, 91, 1537) (42, 86, 1532) (44, 86, 1589) and others |
| 842 | brook, 5 | 75 | 4 | 15 to 25; 10 | (34, 78, 1620) (49, 76, 1664) (76, 100, 1707) (85, 76, 1667) |
| 851 | waterfall, 3 | 125 | 4 | 40 to 55; 15 to 20 | (148, 123, 1895) (177, 192, 1991) (226, 228, 2078) (225, 91, 1754) |
| 851 | brook, 5 | 75 | 7 | 20 to 50; 10 to 20 | (279, 234, 2116) (200, 211, 2048) (159, 143, 1942) (81, 116, 1903) (125, 116, 1851) (223, 96, 1808) and others |
| 855 | fireplace, 6 | 120 | 1 | 20; 5 | (0, 1, -32) |
| 856 | fireplace, 6 | 120 | 1 | 20; 5 | (0, 1, -32) |
| 857 | fireplace, 6 | 120 | 1 | 20; 5 | (0, 1, -24) |
| 858 | fireplace, 6 | 120 | 1 | 20; 5 | (0, 1, -19) |
| 861 | chain, 5 | 120 | 5 | 25 to 35; 5 to 7 | (-365, 81, 2067) (-303, 82, 1998) (-166, 88, 2141) (-415, 77, 2003) (-497, 67, 2008) |
| 864 | flowing lava, 7 | 120 | 1 | 65; 20 | (-795, 32, 2336) |
| 864 | boiling lava, 8 | 120 | 10 | 10 to 45; 5 to 15 | (-930, 28, 2208) (-997, 28, 2150) (-924, 28, 2076) (-853, 30, 2309) (-1049, 30, 2299) (-969, 30, 1965) and others |
| 864 | lava steam, 9 | 120 | 13 | 10 to 45; 5 to 15 | (-1115, 36, 2010) (-853, 30, 2252) (-991, 28, 2263) (-913, 28, 2142) (-800, 28, 2146) (-1059, 30, 1998) and others |
| 864 | oven, 12 | 120 | 1 | 20; 10 | (-942, 44, 1726) |
| 880 | waterfall, 3 | 100 | 3 | 30 to 50; 10 | (1790, 157, -1097) (1790, 158, -1097) (1887, 157, -874) |
| 880 | river, 5 | 80 | 1 | 95; 20 | (1804, 157, -976) |
| 886 | waterfall, 3 | 100 | 1 | 75; 35 | (961, 133, -1010) |
| 886 | river, 5 | 80 | 1 | 175; 125 | (1075, 47, -569) |
| 893 | howling wind, 5 | 55 | 7 | 40; 20 | (933, 76, 837) (784, 67, 1034) (552, 73, 916) (735, 52, 851) (735, 52, 776) (857, 56, 497) and others |
| 934 | insects, 4 | 80 | 7 | 18 to 80; 12 to 65 | (-1283, 44, 1322) (-1241, 44, 1328) (-1267, 44, 1388) (-1341, 41, 1109) (-1049, 58, 1188) (-1085, 58, 1199) and others |
| 934 | barn, 5 | 120 | 3 | 35; 25 | (-1233, 43, 1115) (-1324, 46, 1337) (-1035, 60, 1248) |
| 951 | fireplace, 8 | 95 | 1 | 21; 7 | (-23, 1, 0) |
| 956 | torch, 0 | 120 | 1 | 20; 10 | (-655, 22, -416) |
| 956 | waterfall, 3 | 50 | 2 | 202.8 to 283.2; 151.8 to 181 | (-435, 4, -965) (-852, 11, -698) |
| 956 | river, 5 | 100 | 2 | 60.4 to 114.2; 45.4 to 70 | (-441, 2, -973) (-580, -9, -847) |
| 984 | river, 5 | 100 | 1 | 40; 5 | (12, -5, 22) |
| 990 | torch, 0 | 55 | 1 | 35; 15 | (-95, 13, 59) |
| 990 | switch, 4 | 120 | 1 | 45; 15 | (125, 18, -8) |
| 991 | fountain, 4 | 55 | 1 | 40; 15 | (1315, 40, -419) |
| 991 | large fountain, 5 | 75 | 1 | 50; 15 | (1247, 54, -315) |
| 1056 | fountain, 4 | 55 | 1 | 26; 5 | (206, 22, 529) |
| 1066 | howling wind, 7 | 55 | 5 | 40 to 110; 20 to 70 | (-709, 25, 772) (-686, 27, 740) (-668, 24, 709) (-619, 27, 788) (-728, 28, 696) |
| 1078 | torch, 0 | 55 | 86 | 12; 3 to 3.5 | (-423, 7, -386) (-480, 7, -386) (-480, 7, -485) (-419, 7, -485) (-587, 7, -392) (-610, 7, -392) and others |
| 1078 | fire bowl, 4 | 55 | 75 | 5 to 15; 3 to 5 | (-241, 7, -642) (-361, 7, -627) (-394, 7, -627) (-484, 7, -643) (-517, 7, -551) (-481, 7, -588) and others |
| 1080 | flowing lava, 4 | 120 | 3 | 25 to 45; 10 to 12 | (-422, -13, -6) (-349, -11, 95) (-285, -12, 152) |
| 1081 | torch, 0 | 55 | 2 | 12; 3.5 | (-485, -31, -77) (-498, -31, -77); four more lie at the origin |
| 1081 | fire bowl, 4 | 55 | 20 | 9 to 12; 3 to 3.5 | (-499, -31, -78) (-485, -31, -77) (-736, -34, -34) (-736, -34, 22) (-676, -34, 23) (-614, -34, 23) and others |
| 1083 | bonfire, 6 | 120 | 3 | 25 to 30; 6 to 7 | (-596, 24, 964) (-569, 23, 1108) (-537, 23, 1025) |
| 1090 | waterfall, 3 | 100 | 2 | 70; 20 | (-431, -53, -341) (-307, -85, -346) |
| 1091 | torch, 0 | 55 | 7 | 16; 4 | (419, 6, -518) (390, 6, -498) (347, 6, -519) (324, 6, -551) (312, 6, -640) (348, 6, -665) and others |
| 1096 | waterfall, 3 | 100 | 37 | 15 to 55; 3 to 20 | (598, -1615, -610) (465, -1613, -505) (403, -1614, -583) (423, -1615, -394) (475, -1614, -487) (450, -1615, -513) and others |
| 1098 | torch, 0 | 55 | 78 | 9 to 12; 2 to 3.5 | (-106, -122, -61) (-79, -119, -55) (-80, -119, -68) (-61, -119, -55) (-63, -119, -68) (-18, -122, -104) and others |
| 1121 | torch, 0 | 55 | 6 | 12; 3.5 | (-51, -94, -1) (-37, -94, -1) (-51, -82, -31) (-37, -82, -31) (-51, -70, -65) (-37, -70, -65) |
| 1122 | torch, 0 | 55 | 16 | 12 to 20; 3 to 5 | (-9, -19, -187) (-15, -19, -187) (24, -19, -187) (30, -19, -187) (30, -19, -142) (27, -19, -140) and others |
| 1129 | waterfall, 3 | 95 | 14 | 27 to 45; 11 to 16 | (-1274, 18, 364) (-1275, 20, 542) (-1123, 1, 485) (-1123, 1, 544) (-1064, 1, 544) (-1020, -5, 525) and others |
| 1129 | pyre, 4 | 100 | 7 | 23; 6 | (-1224, 15, 374) (-1225, 15, 415) (-1253, 14, 456) (-1269, 13, 500) (-1215, 13, 499) (-1225, 14, 540) and others |
| 1130 | pyre, 4 | 100 | 1 | 28; 10 | (-591, 0, 423) |
| 1152 | torch, 0 | 55 | 2 | 15; 4 | (106, -122, -26) (106, -122, 26) |
| 1156 | torch, 0 | 55 | 6 | 12; 3 | (103, -120, -95) (95, -120, -102) (69, -120, -87) (63, -120, -87) (29, -112, -74) (71, -112, -74) |
| 1159 | torch, 0 | 55 | 4 | 16 to 17; 4 to 5 | (-70, -122, -104) (-35, -122, -104) (-60, -120, -73) (-78, -120, -73) |
| 1163 | torch, 0 | 55 | 17 | 12 to 14; 3 to 5.5 | (-62, -127, 49) (-80, -127, 49) (-96, -127, 49) (-36, -122, -45) (-36, -122, -18) (-36, -122, 7) and others |
| 1171 | waterfall, 3 | 95 | 18 | 15 to 40; 5 to 15 | (37, 4, -2) (7, 0, -105) (6, -5, 101) (-157, -14, 134) (-220, -14, 133) (-256, -10, 102) and others |
| 1173 | torch, 0 | 55 | 23 | 12; 3.5 | (-8, -141, 31) (-8, -141, 25) (-8, -141, 15) (-8, -141, 9) (13, -142, 1) (-13, -142, 1) and others |
| 1184 | waterfall, 3 | 100 | 9 | 40 to 120; 10 to 40 | (-779, 34, -63) (-981, 80, -309) (-939, 49, -130) (-670, 50, -164) (-778, 53, -59) (-936, 42, -75) and others |
| 1184 | river, 4 | 80 | 7 | 40 to 80; 20 to 40 | (-827, 31, -29) (-730, 67, -109) (-961, 79, -251) (-947, 82, -171) (-941, 5, -12) (-901, 24, 121) and others |
| 1184 | creeping vines, 6 | 120 | 12 | 20 to 40; 5 to 10 | (-1036, 39, 57) (-1046, 83, -81) (-1034, 84, -236) (-875, 40, -113) (-738, 27, -7) (-820, 40, 190) and others |
| 1217 | creeping vines, 6 | 120 | 5 | 10 to 20; 5 to 10 | (13, -1, -36) (5, -1, 41) (-27, 0, -2) (27, -2, 7) |
| 1225 | waterfall, 3 | 100 | 2 | 20 to 30; 5 to 10 | (-1202, 58, 342) (-998, 54, -171) |
| 1230 | river, 4 | 80 | 3 | 60; 20 | (-148, 40, -32) (-73, 36, -131) (-9, 44, -234) |
| 1230 | howling wind, 7 | 55 | 3 | 30 to 50; 5 to 20 | (446, 68, -294) (269, 50, 99) (344, 36, -358) |
| 1238 | waterfall, 3 | 100 | 1 | 70; 20 | (2174, 155, -1294) |
| 1238 | river, 5 | 80 | 1 | 60; 30 | (2155, 150, -1203) |
| 1244 | waterfall, 3 | 100 | 2 | 30; 10 | (734, 124, -2119) (723, 124, -2057) |
| 1245 | waterfall, 3 | 100 | 1 | 80; 30 | (670, 71, -2156) |
| 1246 | waterfall, 3 | 100 | 12 | 20; 5 | (1154, 28, -1970) (882, 6, -2070) (943, 34, -2101) (835, 0, -2083) (900, 2, -2027) (1009, 31, -1859) and others |
| 1247 | fire bowl, 4 | 55 | 41 | 6 to 12; 2 to 5 | (-120, 23, -144) (-151, 22, -145) (-192, 23, -96) (-147, 20, 6) (-82, 19, -13) (-83, 19, -43) and others |
| 1248 | fire bowl, 4 | 55 | 29 | 8 to 11; 3 | (-68, 7, -94) (-50, 10, -37) (-70, 10, -37) (14, 6, 28) (-11, 6, 27) (-11, 6, -33) and others |
| 1249 | fire bowl, 4 | 55 | 37 | 9 to 11; 3 | (227, 3, -263) (194, 3, -263) (260, 8, -235) (160, 8, -236) (92, -24, -48) (116, -24, -23) and others |
| 1250 | bonfire, 5 | 127 | 1 | 30; 8 | (1065, 120, -1539) |
| 1250 | fire bowl, 6 | 85 | 15 | 6; 2 | (1284, 121, -1626) (1275, 124, -1644) (1258, 125, -1656) (1240, 127, -1661) (1223, 128, -1654) (1209, 129, -1638) and others |
| 1251 | fire bowl, 6 | 85 | 1 | 27; 13 | (-38, 2, 0) |
| 1253 | mud fall, 4 | 120 | 1 | 35; 15 | (-32, 0, -86) |
| 1300 | fountain, 5 | 55 | 1 | 75; 25 | (0, 1537, -161) |
| 1327 | large fountain, 6 | 75 | 3 | 20; 10 | (15, 16, 83) (-48, 53, 16) (59, 7, -81) |

The insects of 909, 950 and 955 have a sound but volume 0. They are never heard; those of 934 are.

**The burning houses of 842 are heard though nothing burns there in this act** (G16): a placed sound has no tie to any effect, and no script switches these eleven off. That is right (High).

#### G10.3 Places where the music swells

These spheres make **no sound of their own**, though some name a cue. Near them an extra layer of the running tune is heard without any enemy. The rule, with its fall between the inner and the outer radius: SPEC-0009, "Adventure zones". Where the inner radius is the larger one the layer is at full strength in the whole sphere. High for the places. Centre, then outer and inner radius:

| Pack | Spheres |
| --- | --- |
| 722 | (2587, 116, -1073) 30, 10; (2543, 117, -1060), (2634, 117, -1016), (2566, 118, -959), (2528, 117, -987) 25, 10 each; (2743, 112, -908) 130, 40 |
| 732 | (3829, -10, 26) 150, 35 |
| 735 | (3167, 112, -185) 250, 50 |
| 758 | (1857, 82, 222) 150, 50; (2090, 86, 516) 200, 50 |
| 772 | (2994, 121, 380) 150, 30; (2615, 86, 243) 250, 80 |
| 800 | (490, 297, 2393) 150, 50 |
| 822 | (-143, 238, 2166) 70, 50; (-189, 228, 2204) 70, 30; (-619, 188, 2333) 300, 70; (-178, 237, 2395) 200, 70 |
| 842 | (35, 83, 1619) 70, 30 |
| 861 | (-449, 82, 1977) 220, 100 |
| 864 | (-831, 51, 2262) 200, 100; (-977, 43, 2072) 80, 10; (-359, 47, 1711) 40, 10; (-310, 44, 1846), (-1070, 34, 2066), (-722, 54, 1694) 30, 10 each; (-683, 55, 1875) 150, 50 |
| 880 | (1348, 84, -388) 170, 100; (1781, 183, -967) 130, 50 |
| 893 | (220, 74, 910) 130, 100; (387, 57, 926) 140, 80; (1036, 56, 1002) 200, 100; (759, 59, 843) 120, 30 |
| 909 | (-1928, 78, 1080) 50, 25; (-1761, 45, 1204) 100, 50; (-1787, 54, 906) 110, 60; (-2019, 50, 960) 100, 50 |
| 934 | (-1068, 55, 1192) 120, 30; (-1235, 45, 1401) 120, 10; (-1251, 40, 978) 140, 60 |
| 951 | (-15, 18, -29) 25, 10 |
| 956 | (-552, 9, -512), (-500, -4, -685) 25, 10 each; (-672, -2, -746) 20, 10; (-212, 107, -674) 100, 40; (-624, 154, -545) 100, 75; (-704, 7, -826) 40, 15 |
| 986 | (964, 158, 241) 50, 20; (984, 124, 226) 50, 10; (923, 102, 32) 20, 10; (910, 104, -12) 40, 15; (924, 118, 17) 40, 30; (1028, 311, 226) 200, 40 |
| 991 | (1165, 78, -130) 150, 50; (1291, 42, -370) 40, 15; (1355, 67, -235) 25, 10; (1396, 49, -383) 20, 5 |
| 1023 | (54, 28, 610) 60, 25; (-122, 33, 480) 65, 25; (-133, 59, 737) 80, 30; (190, 28, 332), (82, 29, 901) 110, 60 each; (531, 28, 564) 100, 65; (446, 28, 567) 30, 30; (410, 28, 567) 40, 10; (-14, 57, 349) 90, 20; (-10, 53, 370) 30, 15 |
| 1056 | (-40, 18, 714) 100, 25; the two wells (122, 25, 705), (122, 25, 360) 10, 3 each |
| 1066 | (-742, 27, 803) 150, 70; (-636, 37, 419) 200, 70 |
| 1074 | (637, -4, 262) 130, 70; (771, -29, 391) 40, 20; (370, -25, 382) 120, 30 |
| 1080 | (-478, 0, -19) 10, 8; (-478, -28, -19) 150, 40; (-380, 4, -19) 40, 15; (-405, -14, 28), (-346, 7, 73) 50, 40 each; (-284, 5, 101) 60, 45; (-181, 15, 213) 60, 20; (-657, 11, 57), (172, 2, 148) 20, 5 each |
| 1081 | (-491, -16, -64) 150, 60 |
| 1083 | (-517, 28, 1067) 60, 30 |
| 1129 | (-569, -2, 502) 500, 200 |
| 1184 | (-886, 40, 307) 100, 25; (-860, 100, -159), (-751, 76, -188) 100, 40 each; (-712, 130, -372) 250, 50; (-1326, 29, 278) 260, 100; (-926, 43, 36) 90, 40; (-1075, 110, -61) 50, 30; (-980, 55, -35) 60, 30; (-967, 54, -123) 80, 30 |
| 1220 | (-874, 49, -748) 120, 30; (-1109, 94, -881) 20, 100; (-1071, 87, -1060) 30, 100 |
| 1225 | (-1026, 51, -172), (-1358, 99, -224), (-1226, 32, 336), (-672, 131, -430) 150, 30 each; and the three of 1220 |
| 1230 | eight of 40, 20 along the bank: (412, 70, -143) (383, 70, -27) (377, 70, 7) (404, 70, -107) (395, 70, -68) (443, 73, -272) (431, 65, -225) (421, 65, -180); (504, 95, 258) 200, 100; (534, 56, -451), (357, 30, 70) 150, 50 each; (209, 23, -356), (240, 35, -437) 100, 50 each; (198, 39, -286) 70, 50 |
| 1244 | (627, 164, -2115) 150, 50 |
| 1245 | (839, 74, -2375), (649, 58, -2041) 50, 10 each; (575, 81, -2091) 30, 15 |
| 1246 | (1082, 37, -2008) 130, 20; (1017, 30, -1800) 80, 20; (737, 5, -2128) 90, 20 |
| 1250 | (1241, 148, -1621) 60, 25; (1017, 157, -2001) 140, 50 |
| 1257 | (1754, 145, -1782), (1608, 160, -1776), (1641, 158, -1618) 80, 20 each |
| 1300 | as in Act 4 (SPEC-0069, J9.2) |
| 1327 | (0, 12, 2) 100, 30; (-94, 12, -54) 50, 20; (-74, 8, 127) 60, 30; (39, 56, -33) 40, 10 |
| 1335 | (-250, 69, 134) 100, 30; (-202, 17, -185) 60, 25 |

1023 has an eleventh at the origin and 1080 a tenth without outer radius; nobody meets them.

### G11. Tint and haze

"Haze" is the colour far things fade to, with strength out of 128. "Overlay" is a flat colour over the picture with an alpha out of 128. Drawing: SPEC-0028, section 11. Zones: SPEC-0006, Zone records.

A zone with a key counts only while its key passes (the table of G10.1); it then replaces the bright zone of the pack. **The loader sets the overlay alpha of every zone with a key to 28**, whatever the disc says (75, 70, 60 or 30). A zone with a place is **not a circle**: the circle in the table only bounds it. The zone is the outline below; it works fully inside the outline and fades to nothing over the 49 units outside its edge.

| Pack | Key | Haze; strength | Overlay; alpha | Depth | Where |
| --- | --- | --- | --- | --- | --- |
| 685, 1078 | 0, always | 15, 16, 17; 90 | none | 96,000 | whole pack |
| 691, 909, 934 | 1 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | whole pack |
| 696 | 2 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (-3, 506), radius 808 |
| 696 | 1 | 19, 0, 51; 60 | 35, 0, 55; 28 | 100,000 | circle round (-658, 299), radius 131 |
| 699 | 2 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (519, -467), radius 140 |
| 699 | 6 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (890, -669), radius 206 |
| 702, 753, 772, 886, 909 | 0, always | 234, 255, 255; 40 | none | 300,000 | whole pack |
| 702 | 5 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (1890, -987), radius 381 |
| 704 | 6 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | whole pack |
| 705 | 0, always | 206, 219, 234; 128 | 206, 219, 234; 16 | 50,000 | whole pack |
| 705, 986, 991 | 6 | 73, 0, 113; 128 | 37, 0, 60; 28 | 60,000 | whole pack |
| 706 | 3 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (-331, -1008), radius 939 |
| 706 | 2 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (212, -256), radius 146 |
| 713, 722, 735 | 0, always | 60, 67, 46; 50 | none | 100,000 | whole pack |
| 713 | 0, always | 60, 67, 46; 50 | none | 50,000 | whole pack |
| 713, 722, 732, 735 | 5 | 19, 0, 51; 70 | 35, 0, 55; 28 | 100,000 | whole pack |
| 714, 893, 1023, 1056, 1230 | 2 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | whole pack |
| 717, 1244, 1245, 1246, 1255 | 0, always | 0, 54, 64; 80 | none | 100,000 | whole pack |
| 719 | 0, always | 27, 31, 37; 75 | none | 20,000 | whole pack |
| 719 | 2 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (373, 99), radius 28 |
| 732 | 0, always | 2, 19, 11; 128 | 255, 128, 0; 8 | 50,000 | whole pack |
| 757, 799 | 0, always | 31, 40, 75; 25 | none | 40,000 | whole pack |
| 776, 783, 786, 787, 788, 789, 857, 858, 859, 1005, 1008, 1011, 1014, 1017, 1020, 1131, 1133, 1136, 1140, 1143, 1172 | 0, always | 128, 128, 128; 128 | 255, 204, 0; 6 | 1,048,576 | whole pack |
| 777, 793 | 0, always | 247, 193, 9; 10 | 172, 150, 80; 8 | 100,000 | whole pack |
| 790 | 0, always | 10, 41, 40; 41 | 87, 117, 111; 8 | 99,900 | whole pack |
| 796 | 0, always | 0, 0, 0; 60 | 128, 128, 128; 3 | 150,000 | whole pack |
| 800, 809, 822, 837, 842, 851 | 0, always | 159, 123, 70; 30 | 192, 167, 133; 15 | 220,000 | whole pack |
| 800, 809, 822, 837, 842 | 4 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | whole pack |
| 816 | 0, always | 95, 75, 37; 60 | 98, 82, 34; 24 | 1,048,576 | whole pack |
| 816 | 4 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (-620, 2254), radius 80 |
| 851 | 2 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (273, 1214), radius 183 |
| 851 | 4 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (139, 1345), radius 194 |
| 851 | 4 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (233, 1940), radius 420 |
| 855, 856 | 0, always | 128, 128, 128; 0 | 255, 204, 0; 6 | 1,048,576 | whole pack |
| 861, 864, 874 | 0, always | 45, 45, 83; 40 | none | 40,000 | whole pack |
| 880 | 5 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (1912, -969), radius 386 |
| 880 | 6 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (1504, -745), radius 628 |
| 886 | 6 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (1066, -783), radius 628 |
| 893 | 0, always | 255, 255, 191; 38 | 255, 255, 210; 3 | 225,000 | whole pack |
| 906 | 0, always | 0, 170, 0; 16 | none | 75,000 | whole pack |
| 950 | 0, always | 100, 140, 155; 18 | 100, 140, 155; 8 | 1,048,576 | whole pack |
| 956, 985 | 0, always | 155, 138, 43; 40 | none | 150,000 | whole pack |
| 956, 985 | 3 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | whole pack |
| 986 | 0, always | 106, 114, 107; 128 | 206, 219, 234; 24 | 100,000 | whole pack |
| 989 | 0, always | 85, 103, 121; 128 | 191, 198, 210; 10 | 1,048,576 | whole pack |
| 990 | 0, always | 21, 33, 34; 32 | none | 50,000 | whole pack |
| 991 | 0, always | 206, 219, 234; 70 | 206, 219, 234; 16 | 100,000 | whole pack |
| 1023, 1056 | 0, always | 234, 255, 255; 40 | 255, 214, 128; 10 | 300,000 | whole pack |
| 1066 | 2 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (-713, 688), radius 379 |
| 1066 | 1 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | circle round (-774, 1054), radius 178 |
| 1074 | 0, always | 27, 31, 37; 60 | 255, 245, 193; 8 | 80,000 | whole pack |
| 1079, 1080, 1081 | 0, always | 60, 71, 72; 70 | 128, 128, 128; 1 | 55,000 | whole pack |
| 1083 | 0, always | 43, 68, 68; 25 | none | 60,000 | whole pack |
| 1089, 1090, 1091 | 0, always | 20, 22, 35; 110 | none | 150,000 | whole pack |
| 1096 | 0, always | 18, 28, 37; 80 | none | 100,000 | whole pack |
| 1129 | 0, always | 36, 41, 54; 56 | 60, 81, 63; 7 | 40,300 | whole pack |
| 1139 | 0, always | 128, 128, 128; 128 | 129, 91, 3; 8 | 1,048,576 | whole pack |
| 1171 | 0, always | 19, 40, 39; 86 | none | 40,000 | whole pack |
| 1173 | 0, always | 32, 71, 83; 32 | 88, 167, 151; 8 | 50,000 | whole pack |
| 1184 | 0, always | 20, 92, 78; 50 | none | 100,000 | whole pack |
| 1184 | 1 | 20, 92, 78; 50 | 0, 57, 70; 28 | 100,000 | whole pack |
| 1217 | 0, always | 22, 31, 22; 50 | 56, 80, 56; 16 | 36,000 | whole pack |
| 1220, 1225 | 0, always | 20, 92, 78; 50 | 0, 57, 70; 8 | 100,000 | whole pack |
| 1238 | 0, always | 234, 255, 255; 60 | none | 300,000 | whole pack |
| 1238 | 5 | 19, 0, 51; 80 | 35, 0, 55; 28 | 100,000 | whole pack |
| 1247 | 0, always | 50, 50, 50; 75 | none | 40,000 | whole pack |
| 1248 | 0, always | 71, 47, 46; 70 | none | 86,000 | whole pack |
| 1249 | 0, always | 49, 49, 49; 96 | none | 86,000 | whole pack |
| 1250, 1256, 1257 | 0, always | 44, 54, 67; 90 | none | 30,000 | whole pack |
| 1253 | 0, always | 46, 64, 90; 32 | 85, 115, 83; 12 | 42,800 | whole pack |
| 1300 | 0, always | 197, 197, 197; 15 | none | 100,000 | whole pack |
| 1327 | 0, always | 114, 84, 97; 40 | 151, 82, 177; 20 | 90,000 | whole pack |
| 1335, 1344, 1428 | 0, always | 138, 131, 203; 80 | 160, 84, 171; 16 | 100,000 | whole pack |

Packs not in the table have no zone: haze (206, 233, 255), strength 16, depth 225,000, no overlay.

**Outlines of the zones with a place** (corners x, z in order; height does not count; High):

| Pack, key | Corners |
| --- | --- |
| 696, 2 | (-537, 173) (-663, 384) (-743, 830) (-554, 910) (218, 1143) (87, -128) (-539, 172) |
| 696, 1 | (-588, 295) (-555, 248) (-713, 180) (-749, 377) |
| 699, 2 | (643, -466) (502, -565) (385, -488) (576, -339) |
| 699, 6 | (1091, -625) (884, -843) (689, -713) (880, -563) |
| 702, 5 | (2199, -1199) (1636, -1198) (1591, -819) (1813, -614) (2199, -804) |
| 706, 3 | (542, -1088) (-1071, -1086) (-1060, -434) (116, -293) (181, -384) (288, -354) (540, -655) |
| 706, 2 | (303, -370) (201, -396) (78, -198) (220, -111) (302, -371) |
| 719, 2 | (379, 74) (346, 101) (366, 125) (401, 97) |
| 816, 4 | (-542, 2263) (-699, 2245) (-656, 2312) (-583, 2325) |
| 851, 2 | (438, 1135) (213, 1094) (189, 1235) (256, 1372) |
| 851, 4, south | (29, 1504) (314, 1407) (185, 1209) (-21, 1263) |
| 851, 4, north | (182, 2322) (518, 2086) (366, 1595) (-148, 1762) |
| 880, 5 | (2119, -1295) (1647, -1160) (1678, -740) (2121, -690) |
| 880, 6 | (1032, -331) (1735, -331) (1717, -1196) (1447, -1313) (1031, -981) |
| 886, 6 | (808, -1296) (532, -452) (1420, -328) (1420, -976) (1012, -1080) |
| 1066, 2 | (-558, 343) (-774, 457) (-924, 886) (-868, 1034) (-488, 727) |
| 1066, 1 | (-616, 973) (-773, 944) (-876, 1027) (-851, 1203) |

**Light.** The level itself is lit by the same four default lights in every pack. The light sets that lie in many packs change only the look of the characters who stand near them (SPEC-0046, Character lights; SPEC-0028, section 2).

Two looks cover the act: the **purple dark** (haze 19, 0, 51; 80; overlay 35, 0, 55) of Meridell, and the **deep dark** (haze 73, 0, 113; 128; overlay 37, 0, 60; depth 60,000) of Market Town and the Black Keep.

### G12. Captions, movies

| Number | Text | In Act 3 |
| --- | --- | --- |
| 1 | Turn On | 990 |
| 3 | Examine | signs and locked things in 696, 702, 706, 714, 722, 758, 772, 822, 842, 880, 886, 893, 934, 956, 991, 1023, 1066, 1230, 1257; doors of 1023 and 1139 |
| 4 | Use | levers and switches in 722, 784, 796, 822, 909, 986, 990, 1078, 1089, 1091, 1096, 1098, 1129, 1130, 1173, 1428 |
| 5 | Spin Wheel | 758, Velhar's wheel (while it turns at full speed the caption is 4, Use); 1023, never offered in the occupied town |
| 6 | Open | 790 (its two levers), 799, 893, 906, 956, 986, 1078, 1079, 1171 |
| 8 | Talk | people |
| 13 | Enter | nearly all doors |
| 26 | Exit | doors of 951, 1098, 1163 and the plain doors of the inner rooms (G18) |
| 24 | Use Rope Gun | rope anchors |
| 25 | Save Game | save points |
| 29, 30 | Need To Equip Proper Mote; Hit Chest To Open | sealed chests |
| 31 | Read Book | the readable books, in the table below |
| 32 | Sleep | 1098, 1335 |
| 33, 34 | Yes, No | questions |

The way out of the nest (1217) has no caption. In 1249 the prompt text comes from the script's own message.

**Readable books.** 134 books stand in 27 packs. Each is an upright cylinder; its radius and height are the pack's own. While the hero's body touches it the caption is "Read Book", and a fresh Square opens the reader while the world stands still; Cross closes it (SPEC-0035, section 6.1). No flag is asked, and a book can be read as often as he likes. The number is the book value; the text is the book record at the number minus 1 (SPEC-0024). High for places and rule. **Every one of them outside 1414 stands where the hero can walk** (computed from ground and walls, furniture not counted, not played: Medium-High). Three groups need more than a walk: the four on the pedestals of 777 (part A, A9.4), the one of 1156 at (73, -73), which stands on the gallery at y -119.6 and needs the ladder at (31.7, -91), and those of the crypt 757, which lie in two parts of it that a walk alone does not join.

| Pack | Books: value (x, z) |
| --- | --- |
| 745 | 66 (3, -13); 85 (11, 9) |
| 749 | 4 (8, 9); 5 (-2, 14); 6 (-10, -4); 25 (0, -14) |
| 757 | 9 (161, -135); 10 (149, -159); 40 (180, -118); 82 (190, -49) |
| 777, library floor | 7 (-150, -84); 36 (-142, -106); 37 (-138, -13); 38 (-154, -10); 39 (-151, -21); 58 (-121, -59); 59 (-179, -17); 61 (-199, -117); 65 (-199, -11); 66 (-199, -16); 67 (-135, -88); 80 (-154, -102); 82 (-142, -6) |
| 777, on the pedestals | 53, 54, 55, 56: the four story books (part A, A9.3) |
| 786 | 24 (-10, 5); 34 (7, 7); 87 (-7, 7) |
| 787 | 76 (6, -5); 77 (8, -1); 80 (6, 6); 86 (0, -10) |
| 788 | 11 (-9, 0); 12 (-7, -7); 13 (-5, -5); 14 (5, -6); 15 (7, -8); 16 (9, -1) |
| 857 | 2 (6, -22); 3 (4, -15); 8 (-7, -12); 63 (-5, -4) |
| 858 | 19 (8, -7) |
| 859 | 21 (-8, -8); 27 (9, -8); 29 (9, -14); 30 (9, -24); 31 (-8, -13); 32 (-7, -23) |
| 909 | 75 (-1935, 1093) |
| 951 | 14 (34, -12); 17 (-5, -20); 57 (20, -8); 60 (33, -1); 71 (-17, -2) |
| 984 | 22 (4, -15); 23 (-5, -13) |
| 1017 | 67 (-1, 17); 82 (20, -28) |
| 1083 | 73 (-553, 1109); 83 (-519, 1079) |
| 1098 | 35 (-81, -38); 36 (-92, -34); 37 (-83, -48); 65 (-77, -48); 68 (-84, -34); 84 (-87, -37); 71 (80, 101); 87 (79, 57) |
| 1136 | 1 (-4, -5); 3 (-9, -10); 15 (-10, 0) |
| 1139 | 83 (34, 5) |
| 1140 | 9 (-17, 3); 10 (-17, 16); 24 (-28, -18); 26 (-14, 21); 28 (12, 16); 33 (19, -7) |
| 1143 | 64 (17, 11); 74 (-18, 10) |
| 1148 | 2 (15, -1); 37 (15, 11); 57 (-15, 11); 72 (6, -30); 86 (-15, -1) |
| 1156 | 5 (83, -99); 6 (75, -92); 8 (72, -83); 57 (49, -89); 58 (53, -83); 59 (49, -81); 60 (43, -81); 61 (105, -105); 62 (39, -87); 63 (73, -73); 64 (92, -100) |
| 1172 | 11 (19, 17); 17 (8, -1); 18 (-8, 9); 20 (-13, -1) |
| 1251 | 4 (-22, -10); 7 (-29, -4); 25 (-29, 4) |
| 1327 | 26 (-10, -1); 27 (1, 11); 35 (54, -44); 36 (53, -59); 38 (59, -63); 39 (71, -64); 40 (70, -74); 58 (31, -94); 59 (19, -82); 73 (16, -76); 79 (9, -3); 80 (24, -58); 81 (7, -62) |
| 1335 | 73 (121, 43) |
| 1414 | 14 books: act 4, part E, E4 |

| Movies | Pack |
| --- | --- |
| 32 | 886, landing |
| 33, 36, 37 | 753, gate and assassin |
| 34, 35 | 777, king and library |
| 38 | 735, serpent |
| 40 | 1184, entrance of the burrow |
| 41, 42 | 1246, before and after the Werelupe King |
| 43 | 956, the lift |
| 44 | 985, Illusen; also at an old trigger of 956 that play does not reach first (part D) |
| 46, 47 | 989, the Black Knight |
| 48 | 696 or 714, the cloud wall |
| 49 | 1139, the den |
| 50 | 1130, the gear room |
| 51 | 1096, the vault |
| 52, 53, 54 | 1122, the king's chambers |
| 55, 56, 91, 57, 58 | 1428, the trap and the way to Altador |

The other movies of the act belong to the bosses and are told in parts A to F.

### G13. What a rewrite most likely gets wrong here

| What the player sees | The rule that was missed |
| --- | --- |
| Minions stand visible in every street | They are hidden kinds: not drawn, not hit, walked through (G4) |
| All minions of a street, the farm or the plains attack at the same time | A hidden kind of one alarm group does not notice while another group fights (G5.1) |
| Wizards 37, 38 and 41 of the Glade, or the Archers of the farm, chase the hero from their post | They have no flying mesh at home (G5.3); they stand and shoot |
| Warrior 31 of the Glade or Warrior 25 of the keep drifts away for ever | The script goes on asking for a mesh and gives one as soon as he is over it (G5.3) |
| Motes are missing from the ground | They are loose things like any other (G8) |
| Too many Motes on the ground | About half of them stand behind the luck gate and are never there with luck 0 (G8) |
| Only two Sludgies attack after the swamp ambush | The third is an idle member of the same alarm group and must answer it (G5.1) |
| Some Spyders of the passage never come out, or come out by distance | Wake distance 0 means alarm only (G5.1) |
| Two Thugs and two Rogues in 777 stand like dolls | They are idle and wait for the alarm of Thug 7, who wakes at 40 |
| Skeletons and spirits appear in the open in 1074, 1080, 1247 | They are reserved; a breaking object brings them (G5.4) |
| Two enemies from one breaking object, or the same one for ever | One free reserved enemy for each request; none free, none comes |
| Bogshot turns healthy in front of the player | The set is chosen at the load; only lines, tint and music change at once (G1) |
| Dark places nearly black | Overlay alpha 28, not the disc's 75 (G11) |
| Tint and music change together everywhere | They have separate keys (G10.1) |
| Torches and fountains sound everywhere | Most placed sounds have an empty cue (G10.2) |
| Market Town shops cheap in the dark | Four times the price until 298 |
| Prunella and her suitors can be met in the courtyard | Refused by the script while 30 is on, which is the whole act |
| Every inner door says "Exit" | The scripts of this act give Exit to doors of 951, 1098 and 1163 only; the shops of Brightvale and Market Town say Enter on the way out too. Doors that no script serves say Exit in the inner rooms (G18) |
| A torch or a waterfall roars where nothing burns or falls | Some spheres that carry a cue make no sound; they only raise the music (G10.3). The one place where it is right is 842 with its burning houses (G10.2) |
| Jurgin falls silent while his errand is open | 148 and then two silent talks is the original |
| Rory sells maps, or asks for money only once | No maps in this act; he asks and charges again until 304 |
| The Whinny job, Felina's party or the vermin job start | Nothing sets their first flags |
| The dig at the plains camp cannot be used | Right: no map belongs to it |
| All villagers stand in the streets at once | A volume holds one group; the next comes only when the first has finished |
| Enemies in 991 or 986 after the Black Knight | Their sets need 86 off |

### G14. Test list

| No. | Setup | Action | Exact result |
| --- | --- | --- | --- |
| 1 | 886, first load | wait for the fight, do nothing | Archers 16 and 17 fight; Brute 18 is drawn but fights only after his own notice |
| 2 | 735 with 75 off | let the ambush scene end, stay near | 50 and 51 play their alert and fight about 218 ticks after the order; 52 plays his after theirs and fights about 436 to 482 ticks after the order |
| 3 | 796, stand 10 from Spyder 26, on the side away from Spyder 27 (they are 12.6 apart) | nothing for 60 s | it does not come |
| 4 | the same, walk to 14 from Spyder 27 | - | 27 comes out; 26 follows at most 46 ticks later |
| 5 | 777 with 592 on, 593 off | walk to 59 from Thug 7 | he wakes (40 x 1.5 = 60); the other four follow by alarm |
| 6 | 263 on, 298 off | load 880, 886 and 1238 | no minion in any of them. 880: one Mountain Crokabek. 886: a Rogue and two Thugs. 1238: seven Drackonacks, two Mountain Crokabeks, seven Flower Monsters |
| 7 | 1074, break the first key object | - | one Dumb Skeleton rises there, already fighting |
| 8 | 1159 | search the room | nobody is seen, nobody attacks |
| 9 | 874 with 58 off | walk through the cell without a hit | the three Dark Ixi Archers stand still |
| 10 | 874 | hit one | only that one fights |
| 11 | 956 set 9, Warrior 31 | wake him | he walks off toward negative x and z for about 25 units (2 s), then gets a mesh and chases the hero |
| 12 | 722, sick set, set 76 in the shop | come out, talk to Olga | same sick people; line 50, not 53 |
| 13 | after 12 | leave 722 and load it afresh | set 3, no Tentacles |
| 14 | 758, any person, Roberta, 300 talks | count | about 100 from her own trio |
| 15 | 842 with 516 on, 517 off | four talks to Jurgin | 148, nothing, nothing, 148 |
| 16 | 893, 14 fangs handed over so far, 1 more held | talk to Douglas | total 15: lines 8 and 12, 50 NP |
| 17 | 893, total 25 | talk | 394 on, no money |
| 18 | 880, maps 1 and 8 held, 250 NP | talk to Gord, Yes | map 30, line 14 |
| 19 | 880, nothing held, 200 NP | Yes | line 15, no map |
| 20 | 1011 with 298 off | look at the Red Negg | 5,000 NP; after 298: 1,250 |
| 21 | 1023, cloak on, 304 off, 2,500 NP | talk to Rory three times, always Yes | -1,000, -1,000, then line 885 |
| 22 | 956 with 67 and 86 and 59 on | talk to Galvin 40 times | only 8, 9, 10 |
| 23 | 1056 in this act | walk to (206, 597) | nobody |
| 24 | 909 with 302 on, Roberta selected | talk to Patricia three times | 1, 3, 5 |
| 25 | 263 off, then on, 735 | look and listen on the same visit | tint and tune turn bright at once |
| 26 | 893 with 57 on, 58 off | look and listen | purple dark and dark tune by key 2, unchanged by 58 |
| 27 | 1129 | look and listen | dark tune (key 2), haze 36, 41, 54 with overlay alpha 7: no purple |
| 28 | first picture of 1230 | read the overlay | (35, 0, 55), alpha 28 |
| 29 | 757, stand beside a torch | listen | no placed sound |
| 30 | open the chest of mark 185 in 1096, then the one in 1122 | - | the second is open and empty |
| 31 | 1230, all maps held | walk over the dig with mark 247 | nothing |
| 32 | 991 with 86 on, load ten times | look at (1380, -309) | nobody stands there, at any load |
| 33 | 1163, 951, 1098 doors | stand in them | caption Exit; in 1156 Enter |
| 34 | 772 with 591 on, 592 off | talk to Kaherdin | 18, five brigands walk in, 19, black, he is gone, all five fight |
| 35 | 909 set 3 (5 off): let Brute 19 (group 1) fight the hero | walk past Archer 20 (group 2) in plain sight | the Archer does not notice while the Brute fights or searches; soon after that has ended, he does |
| 36 | 1091 | press the button of set 1, then lead entity 2 about | he stays on the raised floor of his mesh and chases there; the ten Spirits at the start have no mesh |
| 37 | 1139, no flag 305 | talk to Gil four times | one offer at the first talk, then 18, 19, 20 |
| 38 | 991 with 86 on, no map 21, 200 NP | talk to Monty twice, answer Yes | line 89; then question 90 and line 103, nothing taken; the next talk asks for map 17 |
| 39 | 732 with 561 on, 562 off, no kill mark | break the object that brings a Sludgy and kill the first one, leave the Slorg alone | 562 comes on while the Slorg is alive |
| 40 | 753, luck 0, five fresh loads | look at the five places of its Motes (G8) | no Mote at any load |

### G15. Open points

| Question | Default if unresolved |
| --- | --- |
| Whether the two idle Grunts of 1159 were meant to be reached by an area hit (Medium: hidden kinds are no target) | leave them out of sight and harmless |
| How long a square stays empty after two quick changes of volume, on a real disc | build as told: wait for a free place, then load |
| Whether the shared kill marks of 732 and 1091 are wanted in the rewrite | build them as told; giving each character a mark of its own is a repair, and then a choice |
| How the enemies without a mesh look in play | SPEC-0069, part H, section H5 |
| Loudness of the placed sounds against each other in play | the cue volumes of G10.2 |

### G16. Placed effects

A placed effect runs from the load on, for as long as its zone is seen and the camera is near enough, unless the table names something that switches it (rules: SPEC-0028, section 9). None makes a sound by itself (G10.2). Definitions, sizes and rates: SPEC-0034. High for kinds, counts, places and switches; Medium for the words on the look. The number in brackets is the effect kind; "near" is the distance up to which it is seen.

| Kind | Look | Near |
| --- | --- | --- |
| 101; 102, 103; 106 | wall torch flame with a halo; candle flames; lamp flame | 35 for 101 |
| 104, 105, 118 | larger torches; brazier with a yellow flame | 35 for 118 |
| 107; 108, 109 | big fire with a wide halo; hearth and small fire | 75 for 107 |
| 110, 112; 111, 142; 117 | white smoke; dark smoke, thick in 142; thin wisps of steam | 75; 35 for 117 |
| 113 | yellow-white sparks that rise | - |
| 120, 121 | green bubbles | - |
| 122; 125; 130, 131, 189; 137; 123 | fountain jet; drops of a fall; mist where water falls; surf; low mist | 150 for 125, 130, 131 |
| 137 and 189 are the far picture | seen only from **more** than 100 and 40 away | - |
| 140, 141 | falling drops and the rings they make | 70 |
| 127, 129; 708; 4031 | lava that spits; fast sparks; lava flame | - |
| 136, 793 | green vapour and fog | 80 |
| 185 | glints on treasure | - |
| 186, 482; 697; 698; 707 | butterflies, green and yellow; pale green fireflies; dark flies; falling green leaves | 100 |
| 187, 4010 | jet of steam, white and dirty | 70 for 4010 |
| 700, 701 | sparkles that sink slowly | 60; 500 |
| 750 to 758 | soft glow that stands still: 750 blue, 751 and 753 green, 752 pale blue, 755 pink, 757 red, 758 yellow | 100 |
| 792 | one white star glint about every 4 s | 100 |
| 4000; 4006 | brown dust haze; puffs of dust | 120 for 4000 |
| 4013; 4014 | burning house; spout of brown water | 130 for 4014 |
| 4019; 4035 | purple cloud wall; shimmering pink-white barrier | 200; - |

**Three kinds follow the player's progress in every pack:** the orange star sparks at a dig (399) run only while its map is held and the dig is not yet done (places in G8, SPEC-0051, section 10); the glints of a sealed chest (970 to 976) run until its seal is broken (G8); a dust puff or spark of the right column runs while its gate or machine moves.

| Pack | Always, count and first places | Switched |
| --- | --- | --- |
| 685 | 10 wall torches, 14 torches, 3 pale blue glows (-381, 6, -119), steam (-432, -6, -687) | - |
| 696 | - | 17 purple clouds (4019) at the three rings, from (-12, 67, 204) to (123, 54, 950): off in this act once 284 is on |
| 699 | fall (678, 117, -714), 7 drops and 3 mists; 6 surf | - |
| 702, 704 | falls: 10 and 11 drops, 3 and 9 mists | - |
| 703, 713, 719 | torches: 1, 2, 3 | - |
| 706 | falls: 6 drops, 10 mists, 2 far mists | - |
| 714 | fall (767, 47, 435): 5 drops, 4 mists | 7 purple clouds round (491, 34, 566): off once 284 is on |
| 722 | camp: 14 torches; big fire, sparks and smoke (2575, 116, -1016); 12 dark smokes over the place, from (2669, 131, -1063) to (2433, 135, -978) | - |
| 732 | 3 drips; 3 swarms of flies | - |
| 735 | 33 torches; 16 bubbles; 13 vapours (3694, 111, -628) and on | fog (793) and water ring (1431): only in the serpent's scenes; the burst at a wall runs for 30 ticks when that wall is broken |
| 745, 748 to 752 | 3 or 4 wall torches each; wisps in 745, 748, 752; hearth in 748 | - |
| 753 | falls: 9 drops, 6 mists | barrier (4035), 34 pieces in a ring from (1833, 79, -95): only from movie 36 to 258 (the fight with the assassin) |
| 757 | 14 torches; 4 mists | - |
| 758 | 10 torches; 2 big fires with sparks at the forge (2021, 91, 436); fountain (1941, 89, 332) | - |
| 772 | 2 falls: 10 drops, 8 mists; 20 surf along the beach | - |
| 776, 783, 786, 789 | 2 and 1 larger torches; 16 candles at (9, 4, 8); 7 hearth fires and 2 vapours | - |
| 777 | 12 candle flames | 5 star glints: over the plate (-60, 31, -86) and book 1 (-139, 51, -123) until 253, book 2 (-138, 51, 10) until 254, book 3 (-216, 51, -55) until 255, book 4 (-134, 51, -55) until 256 |
| 793, 984, 991 | fountain jet in 793 (105, 39, -158) and 991 (1315, 42, -419); 5 torches and 3 small fires in 984 | - |
| 796 | 3 drips; 2 steam jets (2850, 100, -448); 11 pale blue glows | - |
| 799 | 9 torches | - |
| 800, 837, 851 | falls: 5, 6 and 8 drops, 6, 6 and 12 mists | - |
| 816 | 13 lamps; 26 pale blue glows; 7 star glints (-707, 152, 2431) | - |
| 822 | falls: 18 drops, 20 mists; 23 dust hazes | the 6 of the released water: off while 57 is on |
| 842 | fall (144, 141, 1790) | 35 fires and 14 smokes of the burning houses: not in this act |
| 855, 856, 857 | hearth: 1, 1, 3 larger torches | - |
| 861, 874 | 10 and 7 big fires; 18 and 68 pale blue, 4 and 4 pink glows | - |
| 864 | 30 big fires of a third size; 56 pale blue and 14 pink glows; 33 lava spouts; smoke, steam (-940, 56, 1731), fireflies (-477, 56, 1814); 27 lava flames ride on the thrown lava | sparks and torches ride on the carts; 6 explosions when a vent bursts; star glint (-899, 49, 2159) after the fight until the captives come out |
| 880 | 2 falls: 8 drops, 5 mists; flies; falling leaves in 4 trees round (1766, 202, -1021) | - |
| 886 | fall (977, 85, -1016) | - |
| 893, 989 | none in 893 but the seal | 989: 8 candle flames that ride on the moving stand |
| 906 | 10 candles; 86 green glows | - |
| 909 | flies (-1941, 46, 1165); 2 dark smokes (-1905, 60, 1183) | 2 more smokes (-1950, 47, 1065): only while the pump is broken in Act 1, not in this act |
| 934 | 2 swarms of flies | - |
| 950, 951 | 3 drips and fireflies; 7 candles and 3 hearth fires | - |
| 956 | falls: 8 mists; leaves (-50, 96, -486) | 24 fires and 19 smokes of the burning Glade: not in this act (they need 62 or 63 with 64 off) |
| 985 | leaves (-50, 96, -486); 6 barrier pieces (-635, 123, -578) | 6 barrier pieces (-597, 123, -523): until Gnarfas is beaten |
| 986 | 48 larger torches | - |
| 990 | 32 larger torches; 6 coloured glows of half size: blue (-16, 15, 25) (34, 15, -85) (-97, 15, -74), green (-129, 15, 33), red (-54, 5, -161), yellow (141, 15, -80); 4 steam jets; 12 brown spouts at (-98, 18, 66) and (141, 18, -7) | - |
| 1005 to 1020 | shop fires: small fire and sparks 1005; hearth and sparks 1008; candles 1014, 1017; torch, bubble and vapour 1020 | - |
| 1023 | 23 larger torches, 6 candles | - |
| 1056, 1066 | falling leaves in 4 and 3 trees; 1066 also 19 mists on the stream and 6 swarms of flies | - |
| 1074 | 34 torches | - |
| 1078 | 82 torches; 5 steam jets | 26 dust puffs (4006) while a gate moves |
| 1079 | 6 big fires | 12 dust puffs while a gate moves |
| 1080 | 19 big fires; 43 lava spouts; 32 drips with a pale blue glow at each | - |
| 1081 | 21 big fires | 12 dust puffs with the gates; burst of rubble (-493, -29, -75) when the wall falls |
| 1083 | 9 candles, 5 torches and 3 bonfires with sparks and smoke; 2 drips; glints on treasure (-517, 24, 1088) | - |
| 1089 | 40 torches; 6 lava spouts far below (y -1692) | 8 sparks that ride on the moving machines |
| 1090 | 49 torches; 50 candles each with a yellow glow; 21 braziers; 12 mists | - |
| 1091 | 73 torches; 7 braziers | - |
| 1096 | 52 torches; falls in the tower: 18 drops, 38 mists, 4 low mists; 33 drips; 5 lava spouts; 29 glints on the treasure of the arena | - |
| 1098 | 70 torches, 49 candles, 8 lamps; bubbles in the kitchen (76, -105, -91), (91, -105, -95) and a wisp (83, -100, -68) | 6 star glints of Acts 1 and 2: all off in this act |
| 1121, 1122 | 6 torches; 14 torches, 21 candles, 2 larger torches | - |
| 1129 | 7 pyres with sparks; 4 drips; 2 bubbles; 6 swarms of flies | - |
| 1130 | 8 big fires, sparks; brown dust (-594, -3, 249) | - |
| 1139, 1152, 1156, 1159 | candles 2; 2 torches and 2 candles; 6 torches; 4 torches | - |
| 1163, 1173 | 21 torches, 10 candles, 3 larger; star glint (-68, -125, 58) in 1163; 24 torches in 1173 | - |
| 1171 | 35 big fires; 19 bubbles; 3 vapours; 5 fireflies; 2 flies | - |
| 1184 | 16 mists; butterflies (-892, 51, 89), (-742, 86, -67) | - |
| 1217 | 4 drips; 2 swarms of flies | 14 bursts of the fight: by its script |
| 1220, 1225 | 5 and 2 spouts of brown water; 4 mists in 1225 | - |
| 1230 | falls: 7 mists; 8 surf on the shore | - |
| 1238 | fall (2165, 159, -1284): 7 drops, 3 mists | - |
| 1244, 1245, 1246 | 30, 27, 36 braziers; 7, 6, 4 drips | - |
| 1247, 1248, 1249 | 45, 31, 39 braziers, of which 25, 21, 22 with sparks; 2 steam jets in 1248 (45, 8, 193), (58, 8, 116) | 24 dust puffs in 1247, 16 in 1249, while a gate or machine moves |
| 1250 | 15 braziers; bonfire with sparks and white smoke (1066, 119, -1541) | 10 bursts of earth from (1026, 158, -2000): once, in the digging shot |
| 1251 | 2 braziers; vapour (-35, 5, 0); 2 fires (-33, 0, -2) under the cauldron | - |
| 1255, 1257 | 15 and 14 braziers; big fire and 4 drips in 1255 | - |
| 1300 | as in Act 4 (SPEC-0069, J10.2); the second violet dots are off (227 is on) | - |
| 1327 | 3 sinking sparkles on the middle axis | 6 barrier pieces (70, 10, 12): off while 92 is on, so off in this act |
| 1335 | 112 candles; 6 mists; 6 fireflies; 2 yellow butterflies; 34 sinking sparkles | - |
| 1428 | 3 sinking sparkles (-51, 27, -326) and on | the rest by the fight's script (part F; SPEC-0034) |
| 1433 | one orange sparkle (772) at the origin | - |

### G17. Ground that kills, hurts or throws

Rules: SPEC-0057, section 7A; SPEC-0055, section 8A; bounce: SPEC-0033, Behavior 10. **Deadly ground** kills the hero who touches it. Where it names a place to come back, he stands there again after 1.5 s with 5 health less, never below 1; where it names none, **both heroes die: game over**. High for places and heights (x and z are the extents of the sheet, so its corners may be free). Ground that belongs to moving objects is not in this list; the parts tell it.

| Pack | Deadly ground | Comes back at |
| --- | --- | --- |
| 685 | pit floor y -33, x -472 to -280, z -363 to -185 | game over |
| 696 | river y 25, x -344 to -238, z 758 to 921 | (-245, 45, 823) |
| 699 | river under the bridge y 43, x 626 to 813, z -687 to -478; lake, x 830 to 1201, z -662 to -357 | (642, 64, -558) or (764, 64, -599), by the side; lake: game over |
| 704 | water y 86, x 1316 to 1517, z -1058 to -834 | (1448, 113, -874) |
| 705 | water y 39, x 1010 to 1260, z -168 to 73 | (1133, 62, -94) |
| 706 | stream y 28 to 47, x -119 to 210, z -646 to -173 | (178, 42, -462); in the lower west part (70, 59, -449) |
| 714 | river y 20, x 452 to 921, z 139 to 450 | (645, 32, 379) |
| 717 | y 21, x 1114 to 1320, z -1280 to -1029 | game over |
| 735 | the whole swamp y 107, x 2792 to 3693, z -1043 to -88; water round the arena, x 3625 to 3910, z -748 to -406 | (3188, 125, -535); arena: game over |
| 772 | the sea y 38.5 | game over |
| 796 | pools y 68, x 2431 to 2536, z -457 to -332; pits y 54, x 2285 to 2438, z -517 to -212 and x 2856 to 3023, z -674 to -476 | (2455, 74, -448); (2339, 78, -216); (2868, 93, -522) |
| 800 | gorge y 235 to 276, x 296 to 489, z 2094 to 2293 | (410, 284, 2210) |
| 809 | lava y 199, x -816 to -762, z 2458 to 2514 | game over |
| 822 | river y 65, x -467 to 67, z 1888 to 2316; y 86, x -696 to -450, z 1981 to 2321; stream above, y 165 to 234, from (-573, 2306) to (-157, 2460) | (73, 114, 1945); (-503, 143, 2255); (-567, 216, 2397), (-344, 209, 2325) or (-200, 255, 2400), by the place |
| 837 | y 193, x -177 to 14, z 2149 to 2358 | (-83, 237, 2288) |
| 842 | stream y 90 to 96, x 52 to 161, z 1682 to 1843 | (48, 102, 1711) |
| 851 | brook and falls y 54 to 235, x 35 to 325, z 1823 to 2156; pool y 78, x 123 to 302, z 1675 to 1853 | (109, 117, 1872); pool: game over |
| 864 | all lava, y 28 to 37 | game over |
| 886 | lake y 43, x 830 to 1201, z -662 to -357 | game over |
| 893 | river y 43, x -417 to 617, z 1076 to 1262; pit y 41, x 1054 to 1364, z 890 to 1200; small hole x 339 to 372, z 921 to 953 | (-10, 54, 1108); (1077, 61, 1042); hole: game over |
| 956 | y 0, x -498 to -354, z -1031 to -915; the lake y -17 | (-371, 10, -932); (-649, -8, -677) |
| 985 | the ground far below, y -20 | game over |
| 986 | moat y 38; gaps in the keep, y 173 to 174 and y 204 | (1094, 115, 1); (978, 181, 240); (1075, 184, 249) |
| 1023 | canal y 20 to 23, x -139 to 456, z 393 to 623; x 29 to 330, z 618 to 781 | (165, 29, 434); (165, 29, 449) |
| 1066 | stream y 25 to 39, x -788 to -365, z 379 to 878 | (-700, 40, 479), (-645, 43, 609) or (-692, 37, 788), by the place |
| 1074 | pit floor y -84, x 506 to 755, z 141 to 391 | game over |
| 1080 | lava: y -15 in the west (-23 in its westernmost pool, x below -464), x -508 to -246, z -6 to 152; y -15 to 0 in the east | west (-469, -23, -9); middle and east (-155, 0, 35) or (-215, -15, 72); one double sheet, x -206 to -142, z 185 to 233: the lower one is game over |
| 1089 | lava at the bottom of the shaft, y -1692 | (128, -11, -503) |
| 1090, 1091 | water y -113 to -66 in the whole of 1090; bottom y -220 of 1091, x 116 to 506, z -469 to -90 | game over |
| 1096 | lava pool y -1615, x 322 to 372, z -628 to -558; the water far below all round the arena, y -1697 | game over |
| 1129 | sheet of the corridor y -2.4, x -653 to -596, z 496 to 535 (part E, E3.3) | game over |
| 1184 | stream y 15 to 28, x -1150 to -747, z -102 to 380 | (-841, 33, 110) |
| 1230 | rivers y 35, x -376 to 114, z -519 to 416; y 18, x 119 to 977, z -359 to 358 | (73, 46, -283); (324, 23, -245) or (547, 26, -18) |
| 1238 | water y 132, x 1811 to 2373, z -1556 to -973 | game over |
| 1244 | y 114, x 677 to 795, z -2127 to -2009 | (738, 128, -2028) |
| 1245 | y 47, x 531 to 704, z -2249 to -2075; pool y 53, x 657 to 809, z -2192 to -2048; water y 53, x 494 to 677, z -2174 to -1961 | (617, 62, -2217); (689, 80, -2185); third: game over |
| 1246 | y -8, x 753 to 942, z -1986 to -1750 | (831, 26, -1917) |
| 1253 | mud y -5 to -6.5, x -88 to 44, z -178 to -57 | the upper sheet, y -4.9: game over; the lower names (16, 17, -75) |

**Ground that hurts:** 10 health at once every 2.5 s of the game clock, while his feet are on it. 864: two patches, x -1354 to -1269, z 2031 to 2115 (y 32) and x -1198 to -1113, z 2121 to 2206 (y 31). 1080: the rims of the lava, among them x -509 to -446, z 1 to 52; x -325 to -251, z 44 to 90; x -257 to -229, z 96 to 151; x 51 to 99, z 136 to 193.

**Deep water** kills both heroes, game over, where it is more than 2.3 above the feet. In 735 it is a narrow edge beside the deadly swamp; in 886 a strip of the lake shore, z about -590 to -535; in 1129 the pool and both halls while the water is high (part E, E3.2). 702 has two small spots, (1734, -676) and (1847, -748), 714 one, (721, 392). All other water is shallow: he wades and nothing happens.

**Bounce pads** (a hero who lands on one is thrown up again; no button, no mark): 796 at (2829, 77, -371), (2328, 78, -481) and (2349, 79, -229); 991 on five heaps at (1188, 65, -286), (1085, 77, -251), (1095, 77, -246), (1093, 76, -265) and (1104, 76, -260); 1056 on the leafy tops at (68, 730), (27, 334) and (63, 334), y 36 to 52. No other pack of the act has one.

**Save points:** the table at the end of G8.

### G18. Doors with a prompt and without

- **Nearly every door waits for Square** and shows a caption while the hero stands in it. This is so for the doors a script serves and for the plain doors, which no script serves (SPEC-0006, Doors).
- **"Enter"** is on all doors with a script except those below, also on the way out of the shops of Brightvale and Market Town, and on the plain doors of 772, 893, 986, 989, 990, 1078 and 1250.
- **"Exit"** is on the scripted doors 0 of 951, 4, 6 and 7 of 1098 and 0 of 1163, and on the plain doors of the inner rooms: 745, 748, 749, 750, 752, 784, 799, 855 to 859, 950, 984, 1251 and 1433.
- **"Examine"** is on door 10 of 1023 (the grate) and door 1 of 1139 (the hole) while 35 is off; with 35 on they say "Enter".
- **No caption and no button, he passes at a touch:** doors 0 and 1 of the nest 1217, and nothing else among the doors. The ways that load by a trigger sphere or a step on a lift are told in the parts.
- **"Enter" with nothing behind it:** door 1 of 986 at its two ends, and door 0 of 989 (SPEC-0006). The press does nothing.

**Doors that refuse in this act.** Every door of the act that a script serves is counted here; a door that is not in the table opens whenever he presses.

| Pack, door | Leads to | Refuses | Shows |
| --- | --- | --- | --- |
| 777, 0 | the village | from the talk that asks for the books until the last book is done; also while 592 is on and 593 off | line 235; line 236 |
| 880, 0 | Market Town | while 296 is off | line 20 |
| 986, trigger 0, top door | the Black Knight, 989 | once 298 is on, for good | line 1 |
| 986, trigger 4 | the dungeon, 990 | while 298 is off | line 0 |
| 893, trigger 1, mine door | the Old Mine | while 405 is off | line 58 |
| 934, 0 | the root cellar, 947 | while 374 is off, then for good | line 207 |
| 842, 0 to 3 | the four shops | while 57 is on and 58 off | line 196 |
| 706, 0 and 956, 0 | the Negg shop, 984 | while 64 is on and 67 off | line 1; line 71 |
| 1023, 0 | the castle | while 15 is off | line 23, at the touch, no caption |
| 1023, 1 and 5 | tavern, recruitment | **always** | line 3 |
| 1023, 9 | the den, 1139 | while 13 is off | line 3 |
| 1023, 10 and 1139, 1 | the sewers | while 35 is off | line 6; line 0 |
| 1098, 3 | an upper room that is never used | **always** | line 17 |
| 1098, 6 | the town | until the south lever is pulled in this load | line 16 |
| 1056, 0 and 1 | the castle hall; the kitchen, 1163 | **always**: 30 stays on in this act | line 71 |
| 1300, 1 | the palace | **always** | line 176 |
| 1335, 1 and 2 | back east; the staircase | **always** | line 34; line 33 |

So the courtyard 1056 can be entered from the hall and from the kitchen, but left only by its door 2, at (114, 22, 435), which goes to the hall.

High for all of G18.
