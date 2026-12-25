# What changed in the specs, December 2026

Everything here was read from the exact game code and the disc. Nothing was watched in a running game.

## Newest: what was missing in Act 3 and Act 4

Every area of both acts was compared with the game a second time: what stands in it, what its script does, how a hero gets from the entry to the goal, and how its enemies fight. Ways, jumps and times are computed, not played.

**Places where a rewrite built from the old text got stuck or went wrong**

- **Cogham Steppes, step 3.35:** the lift stands 127 units above the entry. The guide named no ladder. The way over five ladders and three stones is written now (SPEC-0071, D3.3).
- **Crypt of the Fallen, step 3.24:** the gates need three movable blocks, not one (C5.3).
- **Market Town to the Black Keep:** not a walk, but three ladders over deadly ground (B7).
- **Cogham Steppes to the mines on foot:** there is no such way. Only the lift leads there.
- **More climbs the story needs in Act 3** and the guide did not name: a slide line and a climbing wall to the Shadowglen burrows (1184), a ladder each in 851, 717 and 713, four ladders in the vault tower (1096). The road between the two halves of 851 runs through the village 842.
- **Act 1, step 1.49, the way to the Ixi Chieftain:** the old text sent Tor straight from 851 to 800. No such way was found. He pulls a lever in 822, rides a board of the water wheel up, breaks a wall in 837 with three blows and climbs three ladders in 800 (SPEC-0070, C7.1). A second, separate check came to the same result.

**Enemies (SPEC-0069, shared rules and parts L and M; SPEC-0063 to 0065)**

- **They blocked and dodged too often.** One decision counts for Tor's whole linked combo, and it counts as a normal blow, not a quick one. A Grunt dodges 9 in 100 combos, not about half.
- **Ten checks to do while playing the arena** (shared rules, section 11): walk, dodge, rhythm, striking back, queue, start of a round, shield, look and sound.
- A Slorg, a plain Crokabek and a Death Knight stop when they charge into a raised shield; others run on.
- Enemies that knock out the played hero pose and hide, and have to notice the partner anew.
- Element of every kind, which shots a Mote in the shield throws back, and what each enemy drops with its odds.
- Warriors on patrol meet and talk in plain sight. That is no alarm.

**Whole places that were missing**

- **Dungeon Ruins (790)** in Act 3: 27 enemies, 6 chests, a gate with a plate, two levers.
- **The six shops of the occupied village** are open in Act 3.
- Act 3: the root cellar 947, the yard inside the village gate 797, the sinkhole hollows 1254. Act 1: the King's chambers 1122 and their stair, Meriload Mine 816, and four small places.
- All 191 areas of the disc now stand in one table that says in which act they can be entered (SPEC-0068).

**Things in the areas**

- **Motes and luck:** about half of the loose Motes of Act 3 and 22 of Act 4 are laid out only by a luck draw; with luck 0 they are never there.
- One table each for Rope Gun targets, chests, digs, breakables, readable books, movable blocks, deadly ground with or without return, music, lights, effects and door captions (SPEC-0071 part G, SPEC-0069 part J).
- Library in Faerieland: two floating books are a lift to the upper level. It is not unreachable.
- Camera at a scripted arrival: in most cases it stands in front of the hero.
- Act 4: a scripted door always shows a prompt and needs Square. Two roof routes, the Secret Sewers, the pots and sealed chests are described.
- Sewer Shrine: how each leg can be done in time, and where a fall does not catch the hero.

## Before that: enemies in the arena, and guides for Act 1 and Act 3

- **All enemies turned wrongly while walking.** The old specs gave 0.3 or 0.1 without saying clearly when. Right: 0.3 of the remaining angle per tick when the goal lies in the same triangle of the walk mesh; 0.1 twice in the tick (together 0.19) when it lies in another one, which is usual in the arena; 0.1 once in a few cases. SPEC-0038 has the rule, and every other spec now agrees.
- **Enemies do not walk round each other in a fight.** The old specs said they do. They walk straight on, and bodies push apart.
- **New in the Act 4 guide (SPEC-0069):** "Shared rules to test first when all enemies feel wrong" with 15 quick tests; part L with the enemies of the three waves; part M with the enemies of the arena master's rounds. Both have a card for each kind: clips, lengths, speed, turning, hit ticks, pauses.
- **New: SPEC-0070, the Act 1 build guide**, and **SPEC-0071, the Act 3 build guide**, made like the one for Act 4. Second reading for Act 1: 168 points, 76 right, 68 incomplete, missing or open, 24 wrong. For Act 3: 152 points, 50 right, 68 incomplete, missing or open, 34 wrong. What was found was repaired.
- **Killed enemies:** a save, a door or a scene that loads another area, and a new group in the same area keep them dead. Leaving on foot until the area unloads brings them back.
- **Scenes:** while a scripted camera shot runs, the hero is held and cannot be hit. The opening in Juppie's nest was wrong in this.
- **Places where the story stops if a rewrite leaves something out:** the two slide lines to the broken bridge and to the Sword Blade, the climb into the Mayor's yard in Cogham, the ladder after the Ixi Chieftain (all Act 1), the rope targets in the Ancient Sewers, and the arrival on top of the lift in Cogham Steppes (Act 3).
- **All 372 requests were checked again** (R-0001 to R-0393) against the game's code and the data on the disc: 316 right and complete, 53 incomplete, 3 wrong, none missing. What was incomplete or wrong is repaired. A few small details still rest on earlier work and were not looked up again; none is a known mistake. The wrong ones: the errand for the sword hilt in Meridell Village (its talker does appear; R-0029), an unblockable attack against a raised shield (the enemy finishes his attack; R-0017), and feeding the petpet (a food he eats must be the quick item; R-0094).
- **Circling and backing off:** an enemy does not simply look at the hero then. He turns by the point he walks to. In open space that looks the same; near a corner of the walk mesh he looks beside the hero, and the distance changes. SPEC-0038 Behavior 51 has the rule with test vectors.
- **Charges:** with a wind-up (Werelupe Basher and Elite, Slorgs, Crokabek) the enemy aims until its last tick; without one (Rogue, Ixi, Drackonack, Death Knight, Warrior) he aims once, at the choice.

## In short

- Every one of the 12,947 pieces of the game's own code was compared with the specs. 7,590 need a description, and all of them now have one. Before, 6,752 did (89 %).
- All 163 level modules were compared a second time as wholes, and so was the behaviour of all enemies, bosses, townsfolk and Petpets.
- After that, drawing, effects, camera, menus, sound, items, saving, loading of areas, dialogue and start-up got the same second review: 1101 comparisons, 662 (60 %) right, 299 incomplete or missing and 140 wrong. All but a few small points were repaired. Some behaviours were compared twice.
- There is a new spec for Act 4, SPEC-0069: a build guide in thirteen parts, from the arrival in the city to the credits. Each part was read a second time against the code: 197 points, 70 right, 91 incomplete or missing, 36 wrong. What was found was repaired.
- There is a new spec: SPEC-0068, the roadmap of all four acts, with 215 steps from New Game to the credits.

## What was added

- **Roadmap:** every story step, area, boss, item and side quest of each act, what can be missed, and a build order in milestones.
- **Enemies:** what they do while confused, stunned, burning or poisoned; how they turn during attacks; what happens after a blocked attack; what is kept when they unload and come back.
- **Summoned enemies:** the limit that often does not work, and the places where it does.
- **Haze:** the picture gets a coloured haze in the distance, clearly visible in 134 of 174 worlds.
- **Stop sounds:** 73 sounds have an ending that plays when they stop.
- **0 health:** when the hero gets up again instead of dying, and what he can then do.
- **Undead Draik's vault:** the boxes that shut the west doorway, and the breakables in the east room.
- **Platforms, blocks and ledges:** exact push times, grab spots and pull-up distances.
- **Act 4 (SPEC-0069):** every fight, puzzle, scene and enemy place, a table from symptom to cause, likely mistakes of a rewrite, and tests for each part.
- **Ways to get stuck:** a list for all four acts in the roadmap, each with a suggested fix.
- **Order of a tick and start of an area:** what runs first after a load, a door or a walk.
- **Pause:** one full list of what stops and what goes on. Breakable blasts, camera shake, the Rope Gun claw and some sounds go on.
- **Saving:** one full list of what is saved, what is kept until the area unloads, and what is never kept.
- **Loudness:** one rule from the volume setting to the real loudness, the same for effects, music and voices.
- **One picture, step by step:** what is drawn in play, dialogue, pause, menus, loading and movies.
- **Tattered Cloak:** a hero who wears it gets no protection from armour.
- **Story flags:** a full list of what sets and reads each one.

## What was corrected

- **Enemy guides:** the most mistakes were here. About a third of the points in the second reading were wrong, in timing, reach, turning and blocking. All are fixed, and the 21 corrections of wrong statements in the two big guides were decided a second time: all held.
- **Bosses:** Ixi Chieftain (attack pauses, way out of the lava arena), Juppie Monster (opening of the Act 3 fight), Black Knight (which knee glows), Shadow Gelert (how he dies), Darkest Faerie (when a lost fight ends).
- **Story:** 40 of 443 steps and goals. For example, the Wooden Shield is bought or won, not found; two of three crypts are optional; you cannot miss the Rope Gun.
- **Fighting:** a blocked shot costs almost nothing; fire burns an enemy five times, not three; Roberta's shots hit slightly different shapes than swords do.
- **Movement:** Roberta can cut a hard landing short; dropped food never disappears by age; a hanging hero stands up when his feet reach the ground.
- **Hit times:** an attack hits as soon as any layer of the animation says so. Tor's first swing hits from tick 4, not 8. Two spells of the Minion Wizard throw one shot per cast, not four, and one spell one, not five.
- **Sewers:** there is no sinking ceiling. A door comes down as a picture only; the 50 second clock counts.
- **Temple of Heroes Rest:** the middle is an open pit with a deadly floor. Six switches fill it ring by ring.
- **Flying enemies:** 36 in Act 4 have no map for flying. Shooters stand like turrets, Grunts sail away.
- **Mortogs, Miamice and Whinnies** cannot be hurt by the hero.
- **Act 1:** the broken bridge can be passed. After step 1.60, invisible walls shut three ways out of the dark village until Act 3.
- **Act 3:** the shops of Cogham open much later than the roadmap said; the guild jobs have a fixed order; the vermin job pays nothing.
- **Areas and doors:** the weakest part of the last review. In 21 of 30 interiors the exit door names the wrong place, and a script step moves the hero to the right one. The list of neighbouring areas needs 34 places; with the old size loading breaks in 7 areas.
- **Blast of breakables:** it grows with every drawn picture, normally twice as fast as the old text said.
- **Coins and money:** a coin can be picked up only once it falls, about 0.4 seconds after it pops out. Five of six examples of enemy money were wrong.
- **Hero switching:** Triangle does nothing during a switch, and the waiting hero can die in deep water or on deadly ground.
- **New Game:** the title stands still, then black, then the movies. The farm is not shown first.
- **R3:** the camera goes behind the last direction of the stick, not behind the hero's back.
- **Bushes and reeds:** a cut bush grows only while it is in view and near; far reeds stand on the ground.
- **"Leave this out" list:** six entries were wrong, among them the haze and the stop sounds. The rewrite needs them.

## Oddities of the original: copy or fix?

The specs describe these as they are, and the rewrite copies them unless you decide otherwise.

1. **The mosaic in Act 4.** Placing one or two of the three pieces, then saving and loading, shuts the exit forever. Three more permanent dead ends are known, all rarer: see 7, 8 and 9.
2. **A hero with 0 health.** Some knock-backs, and scenes that start within about a second of his death, put him back on his feet.
3. **Douglas's fangs in Act 1.** Handing in enough at once to jump from below 15 to 25 or more pays nothing and blocks his quest.
4. **Summoning limit.** Spore Monsters and fire Wizards often keep casting with nothing appearing.
5. **Black Knight's knees.** The broken knee glows, not the one that can still be hurt.
6. **Shadow Gelert** can survive an empty health bar if his next attack heals him.
7. **Evil Harrises in Act 4.** If Roberta shoots into their arena from outside, the gate shuts in front of her. Saving there, or leaving after one to five of them, blocks the story for good.
8. **Crypt Keys in Act 3.** Saving within a few seconds between the death of their carrier and getting the keys loses them for good. This is rare.
9. **The mines in Act 3.** After the Ixi Chieftain, two unusual leaps lead past the exit to a save point. A save made there blocks the story for good.
10. **Arena rounds.** Enemies killed in a lost round stay dead on the next try. If all six are dead, the round is won at once.
11. **Leaving the Coliseum over the middle platform** counts as winning the first arena round, prize included.
12. **Postmaster Tilbar** disappears before the hero can talk to him, so his seven deliveries cannot be played.
13. **Potion of Revival and the Tattered Cloak.** Used in a short moment while the cloak comes off, the potion revives the partner, but the hero cannot move until he dies or the game is reset.
14. **Rewards paid twice.** In 12 areas a well-timed press of Cross in the next talk pays a reward again. Tessa, Wisdar and Morag are the easiest.
15. **The chest of Cogham Steppes (pack 822)** can be opened again and again.
16. **Two chests with one mark.** One in the Treasure Vault and one in the King's chambers: only the first one opened pays. Nothing unique is lost.
17. **Quit question.** Cross and Triangle together on "Quit" bring the question up over the running game, and neither answer quits.
18. **Lost sound channels.** After about 44 finished music fades without a reset, new sounds stop. The specs already advise not to copy this.
19. **Climb of the Black Keep in Act 3.** If Roberta shoots up over the ledge from the plateau, a scene starts too early and she walks against the wall for ever. Only a hit by an enemy or a restart of the console helps; saves stay good.
20. **Magic Skull quest.** Saving in the crypt after the third skeleton fell, before the Wizard is dead, makes this side quest impossible.
21. **Movies** show only every second picture. Here the specs already advise showing all of them.

## What is still unknown

- **Looks:** how many effects, fades and camera cuts look on screen.
- **Routes:** jumps, climbs and long walks were calculated, not played.
- **Whole fights:** hit times and reach assume a hero who stands still.
- **Loading times** on a real console, and what is shown meanwhile.
- **The last digit** of some sums, which depends on the console's own rounding.
- **Small places:** whether the hero fits through the west doorway of the vault after the Draik is beaten; whether a jump gets past the rockfall before the Abandoned Mines in Act 1; whether he can drop past one area in Heroes Rest.
- **Why** something was built or cut.

A few mistakes will still be hidden. In spot checks of the first comparison, about 2 in 100 entries had an error or a gap, but the second reviews of whole behaviours found something to repair in about 3 of 10 enemy behaviours and nearly 4 of 10 in the other areas. A few parts, mostly open questions and made-up examples, were only read again.
